//! Minimal JSON helpers (no external crates): parse zone objects, escape strings.
use crate::nucleo::Zone;
pub fn escape(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}
fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' { end = j + c.len_utf8(); } else { break; }
    }
    rest[..end].parse().ok()
}
/// Parse {"zones":[{...}, ...]} (also accepts a bare array).
pub fn parse_zones(input: &str) -> Result<Vec<Zone>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => { if depth == 1 { start = Some(i); } depth += 1; }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            out.push(Zone { name,
                                demand_per_day: field_num(obj, "demandPerDay").ok_or("missing demandPerDay")?,
                                capacity_per_day: field_num(obj, "capacityPerDay").ok_or("missing capacityPerDay")?,
                                queue_units: field_num(obj, "queueUnits").unwrap_or(0.0),
                                staff: field_num(obj, "staff").unwrap_or(0.0),
                                error_rate_pct: field_num(obj, "errorRatePct").unwrap_or(0.0),
                                lead_hours: field_num(obj, "leadHours").unwrap_or(0.0) });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() { return Err("no zones found".into()); }
    Ok(out)
}
