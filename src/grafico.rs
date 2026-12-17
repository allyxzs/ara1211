//! Deterministic SVG chart: utilization by zone (demo data).
use crate::nucleo::{demo_zones, diagnose};
pub fn chart_svg() -> String {
    let s = diagnose(&demo_zones()).unwrap();
    let mut bars = String::new();
    for (i, d) in s.ranking.iter().enumerate() {
        let w = (500.0 * d.utilization_pct.min(130.0) / 130.0).round() as i64;
        let color = if d.utilization_pct >= 100.0 { "#f43f5e" } else { "#e08a4c" };
        bars.push_str(&format!(
            "<text x=\"24\" y=\"{}\" fill=\"#f4f6fb\" font-size=\"16\">{}</text><rect x=\"160\" y=\"{}\" width=\"{}\" height=\"24\" rx=\"8\" fill=\"{}\"/><text x=\"{}\" y=\"{}\" fill=\"#e08a4c\" font-size=\"15\">{:.0}%</text>\n",
            86 + i * 48, d.name, 68 + i * 48, w, color, 172 + w, 86 + i * 48, d.utilization_pct));
    }
    let h = 110 + s.ranking.len() * 48;
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"760\" height=\"{h}\" viewBox=\"0 0 760 {h}\">\n<rect width=\"760\" height=\"{h}\" fill=\"#160d07\"/>\n<text x=\"24\" y=\"40\" fill=\"#e08a4c\" font-size=\"22\" font-weight=\"bold\">ARA 1211 · utilization by zone (%)</text>\n{bars}</svg>\n")
}
