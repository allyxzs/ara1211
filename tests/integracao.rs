
use ara1211::grafico::chart_svg;
use ara1211::json::parse_zones;
use ara1211::nucleo::{demo_zones, diagnose, summary_json, Zone};
use ara1211::web::PAGE;

#[test]
fn demo_bottleneck_is_picking() {
    let s = diagnose(&demo_zones()).unwrap();
    assert_eq!(s.ranking.len(), 5);
    assert_eq!(s.bottleneck, "Picking");
    assert_eq!(s.flow_per_day, 820.0);
    assert_eq!(s.ranking[0].status, "bottleneck");
    assert!(s.ranking[0].fixes.iter().any(|f| f == "add_capacity"));
}
#[test]
fn ranking_sorted_by_score_and_fixes() {
    let s = diagnose(&demo_zones()).unwrap();
    for w in s.ranking.windows(2) { assert!(w[0].score >= w[1].score); }
    let picking = &s.ranking[0];
    assert!(picking.backlog_days > 2.0);
    assert!(picking.fixes.iter().any(|f| f == "quality_at_source"));
}
#[test]
fn validation_and_parse() {
    assert!(diagnose(&[]).is_err());
    let bad = vec![Zone { name: "X".into(), demand_per_day: 10.0, capacity_per_day: 0.0,
        queue_units: 0.0, staff: 1.0, error_rate_pct: 0.0, lead_hours: 0.0 }];
    assert!(diagnose(&bad).is_err());
    let zones = parse_zones(r#"{"zones":[{"name":"Picking","demandPerDay":970,"capacityPerDay":820,"queueUnits":2400,"staff":9,"errorRatePct":2.6}]}"#).unwrap();
    assert_eq!(zones.len(), 1);
    assert_eq!(zones[0].name, "Picking");
}
#[test]
fn json_and_chart_deterministic() {
    let s = diagnose(&demo_zones()).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"bottleneck\":\"Picking\"") && j.contains("\"rows\""));
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("Picking"));
}
#[test]
fn trilingual_page() {
    // Every i18n key appears once per dictionary (en/pt/es).
    let keys = ["demo", "reload", "rows", "note", "colName", "colValue", "colDetail", "colStatus", "st_ok", "st_warn", "st_critical", "st_excess", "st_reorder", "st_unstable", "st_stable", "st_bottleneck", "st_dead", "lang", "loading", "title", "subtitle", "heroTitle", "heroHint", "k1", "k2", "k3", "k4"];
    for k in keys {
        let pat = format!("\"{}\":", k);
        assert_eq!(PAGE.matches(&pat).count(), 3, "key {} not in all 3 dictionaries", k);
    }
    for frag in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                 "localStorage.getItem(\"ara1211-lang\")",
                 "localStorage.setItem(\"ara1211-lang\"", "||\"en\"",
                 "document.documentElement.lang", "Inventory Consultant",
                 "Consultor de Estoque", "Consultor de Inventario"] {
        assert!(PAGE.contains(frag), "missing {}", frag);
    }
}
#[test]
fn readmes_link_each_other() {
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md",
                      "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(text.contains(other), "{} missing {}", name, other);
        }
    }
}
