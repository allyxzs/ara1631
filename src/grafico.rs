use crate::nucleo::{demo, SCORE_UNIT};

pub fn chart_svg() -> String {
    let res = demo();
    let mx = res.items.iter().map(|i| i.score.abs()).fold(1.0f64, f64::max);
    let h = 90 + res.items.len() * 56;
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"860\" height=\"{}\" viewBox=\"0 0 860 {}\">", h, h);
    out += &format!("<rect width=\"860\" height=\"{}\" fill=\"#0a1120\"/>", h);
    out += "<text x=\"24\" y=\"42\" fill=\"#ffffff\" font-size=\"24\" font-weight=\"bold\" font-family=\"sans-serif\">ARA 1631 — Water Quality Lab</text>";
    out += "<text x=\"560\" y=\"42\" fill=\"#38bdf8\" font-size=\"17\" font-family=\"sans-serif\">Quality index</text>";
    for (i, it) in res.items.iter().enumerate() {
        let w = (it.score.abs() / mx * 520.0).max(8.0);
        let y = 70 + i * 56;
        let color = if i % 2 == 0 { "#38bdf8" } else { "#34d399" };
        out += &format!("<text x=\"24\" y=\"{}\" fill=\"#dbe7ff\" font-size=\"17\" font-family=\"sans-serif\">{}</text>", y + 22, it.name);
        out += &format!("<rect x=\"230\" y=\"{}\" width=\"{:.1}\" height=\"30\" rx=\"15\" fill=\"{}\"/>", y, w, color);
        out += &format!("<text x=\"{}\" y=\"{}\" fill=\"#ffffff\" font-size=\"16\" font-family=\"sans-serif\">{:.2} {}</text>",
            (242.0 + w).round() as i64, y + 22, it.score, SCORE_UNIT);
    }
    out += "</svg>\n";
    out
}
