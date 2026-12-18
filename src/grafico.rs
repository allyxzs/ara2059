//! Deterministic SVG chart: energy mix ribbons per demo scenario.
use crate::nucleo::{assess, demo_scenarios};

pub fn chart_svg() -> String {
    let s = assess(&demo_scenarios()).unwrap();
    let segs: [(&str, &str); 5] = [("solar", "#f59e0b"), ("wind", "#38bdf8"),
        ("hydro", "#34d399"), ("other clean", "#a78bfa"), ("fossil", "#64748b")];
    let mut out = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 960 420\" font-family=\"system-ui,sans-serif\">\n");
    out.push_str("<rect width=\"960\" height=\"420\" fill=\"#120a02\"/>\n");
    out.push_str("<text x=\"40\" y=\"48\" font-size=\"26\" font-weight=\"700\" fill=\"#f8fafc\">ARA 2059 — Energy mix ribbons</text>\n");
    for (i, a) in s.ranking.iter().enumerate() {
        let y = 84 + i * 72;
        out.push_str(&format!("<text x=\"40\" y=\"{}\" font-size=\"16\" fill=\"#e2e8f0\">{} · clean {:.0}% · score {:.1}</text>\n",
            y, a.name, a.clean_pct, a.score));
        let vals = [a.solar_pct, a.wind_pct, a.hydro_pct, a.other_clean_pct, a.fossil_pct];
        let mut x = 40.0f64;
        for (v, (_, color)) in vals.iter().zip(segs.iter()) {
            let w = v * 8.8;
            if w > 0.5 {
                out.push_str(&format!("<rect x=\"{:.1}\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"7\" fill=\"{}\"/>\n",
                    x, y + 10, w, color));
            }
            x += w + 3.0;
        }
    }
    let mut lx = 40;
    for (label, color) in segs {
        out.push_str(&format!("<rect x=\"{}\" y=\"384\" width=\"16\" height=\"16\" rx=\"4\" fill=\"{}\"/><text x=\"{}\" y=\"397\" font-size=\"14\" fill=\"#cbd5e1\">{}</text>\n",
            lx, color, lx + 22, label));
        lx += 150;
    }
    out.push_str("</svg>\n");
    out
}
