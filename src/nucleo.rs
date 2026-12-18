//! Core of ARA 2059: energy transition scenarios (renewables, storage, demand).
//! Simplified, honest factors: fossil generation emits 0.45 t CO2/MWh and
//! storage hours are measured against average load over 8760 hours.

#[derive(Debug, Clone)]
pub struct Scenario {
    pub name: String,
    pub demand_twh: f64,
    pub solar_pct: f64,
    pub wind_pct: f64,
    pub hydro_pct: f64,
    pub other_clean_pct: f64,
    pub fossil_pct: f64,
    pub storage_gwh: f64,
    pub efficiency_pct: f64,
}

#[derive(Debug, Clone)]
pub struct Assessment {
    pub name: String,
    pub solar_pct: f64,
    pub wind_pct: f64,
    pub hydro_pct: f64,
    pub other_clean_pct: f64,
    pub fossil_pct: f64,
    pub clean_pct: f64,
    pub variable_pct: f64,
    pub effective_demand_twh: f64,
    pub clean_twh: f64,
    pub fossil_twh: f64,
    pub emissions_mt: f64,
    pub storage_hours: f64,
    pub curtailment_risk_pct: f64,
    pub score: f64,
    pub level: &'static str,
    pub actions: Vec<&'static str>,
}

#[derive(Debug, Clone)]
pub struct Summary {
    pub count: usize,
    pub mean_score: f64,
    pub best: String,
    pub lowest_emissions: String,
    pub lowest_emissions_mt: f64,
    pub max_clean_pct: f64,
    pub ranking: Vec<Assessment>,
}

pub const FOSSIL_T_PER_MWH: f64 = 0.45;

fn clamp(v: f64, lo: f64, hi: f64) -> f64 { v.max(lo).min(hi) }

pub fn validate(s: &Scenario) -> Result<(), String> {
    if s.name.trim().is_empty() { return Err("scenario name is empty".into()); }
    if !(s.demand_twh > 0.0) || s.demand_twh > 100_000.0 {
        return Err(format!("{}: demand_twh out of range", s.name));
    }
    for (label, v) in [("solar_pct", s.solar_pct), ("wind_pct", s.wind_pct),
        ("hydro_pct", s.hydro_pct), ("other_clean_pct", s.other_clean_pct),
        ("fossil_pct", s.fossil_pct)] {
        if !(0.0..=100.0).contains(&v) {
            return Err(format!("{}: {} must be 0..100", s.name, label));
        }
    }
    let total = s.solar_pct + s.wind_pct + s.hydro_pct + s.other_clean_pct + s.fossil_pct;
    if total > 100.5 {
        return Err(format!("{}: mix sums to {:.1}% (>100)", s.name, total));
    }
    if s.storage_gwh < 0.0 { return Err(format!("{}: storage_gwh negative", s.name)); }
    if !(0.0..=60.0).contains(&s.efficiency_pct) {
        return Err(format!("{}: efficiency_pct must be 0..60", s.name));
    }
    Ok(())
}

pub fn assess_one(s: &Scenario) -> Result<Assessment, String> {
    validate(s)?;
    let clean_pct = s.solar_pct + s.wind_pct + s.hydro_pct + s.other_clean_pct;
    let variable_pct = s.solar_pct + s.wind_pct;
    let effective = s.demand_twh * (1.0 - s.efficiency_pct / 100.0);
    let clean_twh = effective * clean_pct / 100.0;
    let fossil_twh = effective * s.fossil_pct / 100.0;
    let emissions_mt = fossil_twh * FOSSIL_T_PER_MWH; // TWh * t/MWh = Mt
    let avg_gw = effective * 1000.0 / 8760.0;
    let storage_hours = if avg_gw > 0.0 { s.storage_gwh / avg_gw } else { 0.0 };
    let curtailment = clamp(variable_pct - storage_hours * 10.0, 0.0, 95.0);
    let score = clamp(
        clean_pct * 0.60
            + (storage_hours.min(10.0) / 10.0) * 25.0
            + (s.efficiency_pct / 60.0) * 15.0
            - curtailment * 0.10,
        0.0, 100.0);
    let level = if score >= 75.0 { "leading" }
        else if score >= 55.0 { "advancing" }
        else if score >= 35.0 { "emerging" }
        else { "fossil_locked" };
    let mut actions: Vec<&'static str> = Vec::new();
    if curtailment >= 15.0 || storage_hours < 2.0 { actions.push("add_storage"); }
    if s.fossil_pct >= 25.0 { actions.push("retire_fossil"); }
    if clean_pct < 70.0 { actions.push("expand_renewables"); }
    if s.efficiency_pct < 10.0 { actions.push("efficiency_program"); }
    if variable_pct >= 50.0 { actions.push("grid_flexibility"); }
    if s.hydro_pct + s.other_clean_pct >= 15.0 { actions.push("protect_hydro"); }
    if actions.is_empty() { actions.push("grid_flexibility"); }
    actions.truncate(4);
    Ok(Assessment {
        name: s.name.clone(), solar_pct: s.solar_pct, wind_pct: s.wind_pct,
        hydro_pct: s.hydro_pct, other_clean_pct: s.other_clean_pct,
        fossil_pct: s.fossil_pct, clean_pct, variable_pct,
        effective_demand_twh: effective, clean_twh, fossil_twh, emissions_mt,
        storage_hours, curtailment_risk_pct: curtailment, score, level, actions,
    })
}

pub fn assess(scenarios: &[Scenario]) -> Result<Summary, String> {
    if scenarios.is_empty() { return Err("no scenarios".into()); }
    let mut ranking: Vec<Assessment> = scenarios.iter()
        .map(assess_one).collect::<Result<_, _>>()?;
    ranking.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap()
        .then(a.name.cmp(&b.name)));
    let mean_score = ranking.iter().map(|a| a.score).sum::<f64>() / ranking.len() as f64;
    let lowest = ranking.iter()
        .min_by(|a, b| a.emissions_mt.partial_cmp(&b.emissions_mt).unwrap()).unwrap();
    Ok(Summary {
        count: ranking.len(), mean_score, best: ranking[0].name.clone(),
        lowest_emissions: lowest.name.clone(), lowest_emissions_mt: lowest.emissions_mt,
        max_clean_pct: ranking.iter().map(|a| a.clean_pct).fold(0.0, f64::max),
        ranking,
    })
}

pub fn demo_scenarios() -> Vec<Scenario> {
    let mk = |name: &str, d: f64, so: f64, w: f64, h: f64, o: f64, f: f64, st: f64, e: f64| Scenario {
        name: name.into(), demand_twh: d, solar_pct: so, wind_pct: w, hydro_pct: h,
        other_clean_pct: o, fossil_pct: f, storage_gwh: st, efficiency_pct: e };
    vec![
        mk("Coastal Grid 2030", 120.0, 30.0, 26.0, 16.0, 6.0, 22.0, 45.0, 10.0),
        mk("Solar Belt 2040", 150.0, 52.0, 20.0, 10.0, 8.0, 10.0, 140.0, 18.0),
        mk("Wind Corridor 2040", 140.0, 16.0, 54.0, 14.0, 6.0, 10.0, 200.0, 15.0),
        mk("Legacy Mix 2026", 110.0, 6.0, 8.0, 22.0, 4.0, 60.0, 8.0, 2.0),
    ]
}

fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }

pub fn summary_json(s: &Summary) -> String {
    let rows: Vec<String> = s.ranking.iter().map(|a| format!(
        "{{\"name\":\"{}\",\"solar_pct\":{:.2},\"wind_pct\":{:.2},\"hydro_pct\":{:.2},\"other_clean_pct\":{:.2},\"fossil_pct\":{:.2},\"clean_pct\":{:.2},\"variable_pct\":{:.2},\"effective_demand_twh\":{:.2},\"clean_twh\":{:.2},\"fossil_twh\":{:.2},\"emissions_mt\":{:.4},\"storage_hours\":{:.4},\"curtailment_risk_pct\":{:.2},\"score\":{:.2},\"level\":\"{}\",\"actions\":[{}]}}",
        esc(&a.name), a.solar_pct, a.wind_pct, a.hydro_pct, a.other_clean_pct,
        a.fossil_pct, a.clean_pct, a.variable_pct, a.effective_demand_twh,
        a.clean_twh, a.fossil_twh, a.emissions_mt, a.storage_hours,
        a.curtailment_risk_pct, a.score, a.level,
        a.actions.iter().map(|x| format!("\"{}\"", x)).collect::<Vec<_>>().join(",")))
        .collect();
    format!("{{\"count\":{},\"mean_score\":{:.2},\"best\":\"{}\",\"lowest_emissions\":\"{}\",\"lowest_emissions_mt\":{:.4},\"max_clean_pct\":{:.2},\"ranking\":[{}]}}",
        s.count, s.mean_score, esc(&s.best), esc(&s.lowest_emissions),
        s.lowest_emissions_mt, s.max_clean_pct, rows.join(","))
}
