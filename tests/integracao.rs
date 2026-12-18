use ara2059::grafico::chart_svg;
use ara2059::json::parse_scenarios;
use ara2059::nucleo::{assess, assess_one, demo_scenarios, summary_json, Scenario};
use ara2059::web::PAGE;
use std::collections::BTreeSet;

fn scen(name: &str, fossil: f64, storage: f64) -> Scenario {
    Scenario { name: name.into(), demand_twh: 100.0, solar_pct: 40.0, wind_pct: 30.0,
        hydro_pct: 10.0, other_clean_pct: 5.0, fossil_pct: fossil,
        storage_gwh: storage, efficiency_pct: 10.0 }
}

#[test]
fn demo_ranks_and_legacy_last() {
    let s = assess(&demo_scenarios()).unwrap();
    assert_eq!(s.count, 4);
    assert_eq!(s.ranking.last().unwrap().name, "Legacy Mix 2026");
    assert!(s.ranking[0].score > s.ranking[3].score);
    assert!(s.max_clean_pct >= 90.0);
}

#[test]
fn clean_and_emissions_math() {
    let a = assess_one(&scen("X", 15.0, 500.0)).unwrap();
    assert!((a.clean_pct - 85.0).abs() < 1e-9);
    assert!((a.effective_demand_twh - 90.0).abs() < 1e-9);
    assert!((a.fossil_twh - 13.5).abs() < 1e-9);
    assert!((a.emissions_mt - 13.5 * 0.45).abs() < 1e-9);
}

#[test]
fn storage_hours_against_average_load() {
    // 90 TWh effective -> avg ~10.27 GW; 102.7 GWh ~ 10 h
    let a = assess_one(&scen("X", 15.0, 102.74)).unwrap();
    assert!((a.storage_hours - 10.0).abs() < 0.05, "{}", a.storage_hours);
}

#[test]
fn more_storage_cuts_curtailment() {
    let low = assess_one(&scen("X", 15.0, 10.0)).unwrap();
    let high = assess_one(&scen("X", 15.0, 900.0)).unwrap();
    assert!(high.curtailment_risk_pct < low.curtailment_risk_pct);
    assert!(high.score > low.score);
}

#[test]
fn validation_rejects_bad_mix_and_demand() {
    let mut bad = scen("X", 90.0, 0.0); // sums > 100
    assert!(assess_one(&bad).is_err());
    bad = scen("X", 15.0, 0.0); bad.demand_twh = 0.0;
    assert!(assess_one(&bad).is_err());
    bad = scen("X", 15.0, -1.0);
    assert!(assess_one(&bad).is_err());
    assert!(assess(&[]).is_err());
}

#[test]
fn actions_follow_thresholds() {
    let legacy = assess(&demo_scenarios()).unwrap().ranking.pop().unwrap();
    assert!(legacy.actions.contains(&"retire_fossil"));
    assert!(legacy.actions.contains(&"expand_renewables"));
    assert!(legacy.actions.len() <= 4);
}

#[test]
fn json_parse_roundtrip_and_errors() {
    let raw = r#"{"scenarios":[{"name":"Açude Grid","demand_twh":50,"solar_pct":50,"wind_pct":20,"hydro_pct":20,"other_clean_pct":5,"fossil_pct":5,"storage_gwh":300,"efficiency_pct":12}]}"#;
    let v = parse_scenarios(raw).unwrap();
    assert_eq!(v[0].name, "Açude Grid");
    assert!(parse_scenarios("{}").is_err());
    assert!(parse_scenarios("not json").is_err());
    assert!(parse_scenarios(r#"{"scenarios":[{"name":"A"}]}"#).is_err());
}

#[test]
fn summary_json_shape() {
    let j = summary_json(&assess(&demo_scenarios()).unwrap());
    assert!(j.contains("\"best\":"));
    assert!(j.contains("\"emissions_mt\":"));
    assert!(j.contains("\"actions\":["));
}

#[test]
fn chart_is_deterministic_svg() {
    let a = chart_svg(); let b = chart_svg();
    assert_eq!(a, b);
    assert!(a.starts_with("<svg"));
    assert!(a.contains("Solar Belt 2040") || a.contains("Wind Corridor 2040"));
}

fn dict_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find(&format!("\"{}\": {{", lang)).unwrap() + lang.len() + 5;
    let rest = &PAGE[start..];
    let end = if lang == "es" { rest.find("}};").unwrap_or(rest.len()) } else { rest.find("}, \"").unwrap_or(rest.len()) };
    let seg = &rest[..end];
    let mut keys = BTreeSet::new();
    let bytes = seg.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            if let Some(close) = seg[i + 1..].find('"') {
                let word = &seg[i + 1..i + 1 + close];
                if seg[i + 1 + close..].starts_with("\":") {
                    keys.insert(word.to_string());
                }
                i += close + 2; continue;
            }
        }
        i += 1;
    }
    keys
}

#[test]
fn trilingual_page_keys_equivalent() {
    let en = dict_keys("en"); let pt = dict_keys("pt"); let es = dict_keys("es");
    assert!(en.len() >= 25, "only {} keys", en.len());
    assert_eq!(en, pt);
    assert_eq!(en, es);
    assert!(PAGE.contains("data-lang=\"en\""));
    assert!(PAGE.contains("localStorage"));
    assert!(PAGE.contains("ara2059-lang"));
}

#[test]
fn readmes_exist_and_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap_or_else(|_| panic!("missing {}", f));
        assert!(txt.contains("README.pt-BR.md"), "{}", f);
        assert!(txt.contains("README.es.md"), "{}", f);
        assert!(txt.contains("assets/demo.gif"), "{}", f);
    }
}
