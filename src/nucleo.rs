//! Core: warehouse bottleneck diagnosis per zone.
#[derive(Clone, Debug)]
pub struct Zone {
    pub name: String,
    pub demand_per_day: f64,
    pub capacity_per_day: f64,
    pub queue_units: f64,
    pub staff: f64,
    pub error_rate_pct: f64,
    pub lead_hours: f64,
}
#[derive(Clone, Debug)]
pub struct Diagnosis {
    pub name: String,
    pub utilization_pct: f64,
    pub backlog_days: f64,
    pub score: f64,
    pub status: String,
    pub fixes: Vec<String>,
    pub error_rate_pct: f64,
    pub capacity_per_day: f64,
}
#[derive(Clone, Debug)]
pub struct Summary {
    pub ranking: Vec<Diagnosis>,
    pub bottleneck: String,
    pub flow_per_day: f64,
    pub weighted_error_pct: f64,
}
fn r2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }

pub fn diagnose(zones: &[Zone]) -> Result<Summary, String> {
    if zones.is_empty() { return Err("no zones: expected {\"zones\":[...]}".into()); }
    let mut ranking = Vec::new();
    for z in zones {
        if z.name.is_empty() || z.capacity_per_day <= 0.0 || z.demand_per_day < 0.0
            || z.queue_units < 0.0 || z.error_rate_pct < 0.0 {
            return Err(format!("{}: capacity>0 and non-negative demand/queue/error required", z.name));
        }
        let util = z.demand_per_day / z.capacity_per_day * 100.0;
        let backlog = z.queue_units / z.capacity_per_day;
        // Transparent heuristic: utilization dominates, backlog and errors add.
        let score = r2((util.min(130.0) / 130.0 * 60.0)
            + (backlog.min(5.0) / 5.0 * 25.0)
            + (z.error_rate_pct.min(5.0) / 5.0 * 15.0));
        let mut fixes = Vec::new();
        if util >= 100.0 { fixes.push("add_capacity".to_string()); }
        if util >= 85.0 && util < 100.0 { fixes.push("rebalance_staff".to_string()); }
        if backlog >= 1.0 { fixes.push("smooth_arrivals".to_string()); }
        if z.error_rate_pct >= 2.0 { fixes.push("quality_at_source".to_string()); }
        if fixes.is_empty() { fixes.push("monitor".to_string()); }
        let status = if util >= 100.0 { "bottleneck" }
            else if util >= 85.0 || backlog >= 1.0 { "warn" } else { "ok" }.to_string();
        ranking.push(Diagnosis { name: z.name.clone(), utilization_pct: r2(util),
            backlog_days: r2(backlog), score, status, fixes,
            error_rate_pct: z.error_rate_pct, capacity_per_day: z.capacity_per_day });
    }
    ranking.sort_by(|x, y| y.score.partial_cmp(&x.score).unwrap());
    let flow = zones.iter().map(|z| z.capacity_per_day).fold(f64::INFINITY, f64::min);
    let demand_total: f64 = zones.iter().map(|z| z.demand_per_day).sum();
    let weighted_error = if demand_total > 0.0 {
        zones.iter().map(|z| z.error_rate_pct * z.demand_per_day).sum::<f64>() / demand_total
    } else { 0.0 };
    Ok(Summary { bottleneck: ranking[0].name.clone(), ranking,
        flow_per_day: flow, weighted_error_pct: r2(weighted_error) })
}

pub fn demo_zones() -> Vec<Zone> {
    let z = |name: &str, d: f64, c: f64, q: f64, s: f64, e: f64, l: f64| Zone {
        name: name.into(), demand_per_day: d, capacity_per_day: c, queue_units: q,
        staff: s, error_rate_pct: e, lead_hours: l };
    vec![
        z("Receiving", 900.0, 1250.0, 300.0, 6.0, 1.2, 4.0),
        z("Put-away", 880.0, 1050.0, 620.0, 5.0, 0.8, 8.0),
        z("Picking", 970.0, 820.0, 2400.0, 9.0, 2.6, 12.0),
        z("Packing", 840.0, 875.0, 700.0, 7.0, 1.9, 6.0),
        z("Shipping", 800.0, 1270.0, 150.0, 4.0, 0.5, 3.0),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let zones: Vec<String> = s.ranking.iter().map(|d| format!(
        "{{\"name\":\"{}\",\"utilizationPct\":{},\"backlogDays\":{},\"score\":{},\"status\":\"{}\",\"errorRatePct\":{},\"fixes\":[{}]}}",
        crate::json::escape(&d.name), d.utilization_pct, d.backlog_days, d.score,
        d.status, d.error_rate_pct,
        d.fixes.iter().map(|f| format!("\"{}\"", f)).collect::<Vec<_>>().join(","))).collect();
    let rows: Vec<String> = s.ranking.iter().map(|d| format!(
        "{{\"name\":\"{}\",\"value\":\"{:.0}%\",\"detail\":\"score {:.1} · backlog {:.1} d · error {:.1}% · {}\",\"status\":\"{}\",\"fill\":{}}}",
        crate::json::escape(&d.name), d.utilization_pct, d.score, d.backlog_days,
        d.error_rate_pct, d.fixes.join(", "), d.status, d.utilization_pct.min(100.0))).collect();
    format!("{{\"date\":\"2026-12-17\",\"zones\":[{}],\"bottleneck\":\"{}\",\"flowPerDay\":{},\"weightedErrorPct\":{},\"kpis\":[{{\"k\":\"k1\",\"v\":\"{}\"}},{{\"k\":\"k2\",\"v\":\"{}\"}},{{\"k\":\"k3\",\"v\":\"{:.0}/day\"}},{{\"k\":\"k4\",\"v\":\"{:.1}%\"}}],\"rows\":[{}]}}",
        zones.join(","), crate::json::escape(&s.bottleneck), s.flow_per_day,
        s.weighted_error_pct, s.ranking.len(), crate::json::escape(&s.bottleneck),
        s.flow_per_day, s.weighted_error_pct, rows.join(","))
}
