//! Trilingual page for ARA 2059 (EN default, PT, ES): energy mix ribbons.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 2059 — Energy Transition Scenario Planner</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,-apple-system,Segoe UI,sans-serif;background:radial-gradient(900px 500px at 12% -10%,#451a03,transparent),radial-gradient(800px 500px at 110% 110%,#1c1005,transparent),#120a02;color:#f8fafc;min-height:100vh}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#e2e8f0;font-weight:700;cursor:pointer}
.pill button.on{background:#f59e0b;color:#0b1120}
h1{font-size:clamp(30px,5vw,54px);margin:20px 0 4px;line-height:1.05}
.sub{color:#cbd5e1;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:14px}
.stat{border-radius:20px;padding:16px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.1)}
.stat small{color:#94a3b8;text-transform:uppercase;letter-spacing:.08em}
.stat b{font-size:clamp(26px,4vw,40px);display:block;margin-top:6px;color:#f59e0b}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;align-items:center;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;cursor:pointer;border:1px solid transparent}
.row.sel{border-color:#f59e0b;background:rgba(255,255,255,.1)}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:rgba(2,6,23,.7);color:#f8fafc;padding:14px;font-family:ui-monospace,monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:#f59e0b;color:#0b1120;cursor:pointer;margin-top:12px}
.note{color:#94a3b8;font-size:14px;line-height:1.55;margin-top:16px}
.legend{display:flex;flex-wrap:wrap;gap:14px;margin-top:12px;color:#cbd5e1;font-size:14px}
.legend i{width:14px;height:14px;border-radius:4px;display:inline-block;margin-right:6px;vertical-align:-2px}
.ribbon{display:flex;height:44px;border-radius:14px;overflow:hidden;margin:8px 0 4px;gap:3px}
.ribbon i{display:block;height:100%;border-radius:6px;transition:width .4s}
.ribbonlbl{display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px;color:#cbd5e1}
.scen{margin-top:16px;cursor:pointer;border:1px solid transparent;border-radius:18px;padding:12px}
.scen.sel{border-color:#f59e0b;background:rgba(255,255,255,.05)}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 12px">ARA 2059</strong></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="hero"></h2><div id="ribbons"></div>
<div class="legend" id="legend"></div></section>
<section class="card"><h2 id="selname">–</h2><div class="grid" id="stats"></div>
<h3 data-i18n="plan"></h3><ul id="actions"></ul></section>
<section class="card"><h2 data-i18n="ranking"></h2><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input" aria-label="JSON"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={"en": {"title": "Energy Transition Scenario Planner", "subtitle": "Energy mix ribbons for renewables, storage and demand: compare transition scenarios, emissions, storage hours and curtailment risk — private and offline.", "hero": "Energy mix ribbons", "ranking": "Scenario ranking", "plan": "Transition moves", "try": "Plan your scenarios", "tryhint": "Paste JSON like the example ({\"scenarios\":[...]}) with demand in TWh, mix in % and storage in GWh.", "analyze": "Plan scenarios", "limits": "Honest limits: a local scenario organizer with simplified factors (0.45 t CO2/MWh for fossil generation, annual averages). It does not replace grid operators, regulators or official energy planning; real transitions need hourly modeling, network studies and public policy.", "solar": "Solar", "wind": "Wind", "hydro": "Hydro", "other_clean": "Other clean", "fossil": "Fossil", "clean": "Clean share", "score": "Transition score", "emissions": "Emissions Mt/yr", "storage_h": "Storage hours", "curtail": "Curtailment risk", "leading": "leading", "advancing": "advancing", "emerging": "emerging", "fossil_locked": "fossil-locked", "add_storage": "Add storage / long-duration backup", "expand_renewables": "Expand solar and wind", "retire_fossil": "Retire fossil generation", "efficiency_program": "Run demand-efficiency programs", "grid_flexibility": "Add grid flexibility and interconnection", "protect_hydro": "Protect hydro and other clean sources", "ok": "Scenarios updated.", "err": "Invalid JSON or values."}, "pt": {"title": "Planejador de Cenários de Transição Energética", "subtitle": "Fitas da matriz energética para renováveis, armazenamento e demanda: compare cenários de transição, emissões, horas de armazenamento e risco de corte — privado e offline.", "hero": "Fitas da matriz energética", "ranking": "Ranking de cenários", "plan": "Movimentos da transição", "try": "Planeje seus cenários", "tryhint": "Cole JSON como o exemplo ({\"scenarios\":[...]}) com demanda em TWh, matriz em % e armazenamento em GWh.", "analyze": "Planejar cenários", "limits": "Limites honestos: organizador local de cenários com fatores simplificados (0,45 t CO2/MWh para geração fóssil, médias anuais). Não substitui operadores de rede, reguladores nem o planejamento energético oficial; transições reais exigem modelagem horária, estudos de rede e política pública.", "solar": "Solar", "wind": "Eólica", "hydro": "Hidro", "other_clean": "Outras limpas", "fossil": "Fóssil", "clean": "Parcela limpa", "score": "Nota de transição", "emissions": "Emissões Mt/ano", "storage_h": "Horas de armazenamento", "curtail": "Risco de corte", "leading": "líder", "advancing": "avançando", "emerging": "emergente", "fossil_locked": "preso ao fóssil", "add_storage": "Adicionar armazenamento / reserva longa", "expand_renewables": "Expandir solar e eólica", "retire_fossil": "Aposentar geração fóssil", "efficiency_program": "Programas de eficiência da demanda", "grid_flexibility": "Flexibilidade de rede e interconexão", "protect_hydro": "Proteger hidro e outras limpas", "ok": "Cenários atualizados.", "err": "JSON ou valores inválidos."}, "es": {"title": "Planificador de Escenarios de Transición Energética", "subtitle": "Cintas de la matriz energética para renovables, almacenamiento y demanda: compara escenarios de transición, emisiones, horas de almacenamiento y riesgo de recorte — privado y sin conexión.", "hero": "Cintas de la matriz energética", "ranking": "Ranking de escenarios", "plan": "Movimientos de la transición", "try": "Planifica tus escenarios", "tryhint": "Pega JSON como el ejemplo ({\"scenarios\":[...]}) con demanda en TWh, matriz en % y almacenamiento en GWh.", "analyze": "Planificar escenarios", "limits": "Límites honestos: organizador local de escenarios con factores simplificados (0,45 t CO2/MWh para generación fósil, promedios anuales). No sustituye a operadores de red, reguladores ni a la planificación energética oficial; las transiciones reales exigen modelado horario, estudios de red y política pública.", "solar": "Solar", "wind": "Eólica", "hydro": "Hidro", "other_clean": "Otras limpias", "fossil": "Fósil", "clean": "Parte limpia", "score": "Nota de transición", "emissions": "Emisiones Mt/año", "storage_h": "Horas de almacenamiento", "curtail": "Riesgo de recorte", "leading": "líder", "advancing": "avanzando", "emerging": "emergente", "fossil_locked": "atado al fósil", "add_storage": "Añadir almacenamiento / reserva larga", "expand_renewables": "Expandir solar y eólica", "retire_fossil": "Retirar generación fósil", "efficiency_program": "Programas de eficiencia de la demanda", "grid_flexibility": "Flexibilidad de red e interconexión", "protect_hydro": "Proteger hidro y otras limpias", "ok": "Escenarios actualizados.", "err": "JSON o valores no válidos."}};
let lang=localStorage.getItem("ara2059-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
const SEGS=[["solar_pct","solar","#f59e0b"],["wind_pct","wind","#38bdf8"],["hydro_pct","hydro","#34d399"],["other_clean_pct","other_clean","#a78bfa"],["fossil_pct","fossil","#64748b"]];
function render(){const t=I18N[lang],a=data.ranking[sel];
 document.getElementById("legend").innerHTML=SEGS.map(s=>'<span><i style="background:'+s[2]+'"></i>'+t[s[1]]+'</span>').join("");
 document.getElementById("ribbons").innerHTML=data.ranking.map((r,i)=>
  '<div class="scen'+(i===sel?" sel":"")+'" data-i="'+i+'"><div class="ribbonlbl"><strong>'+r.name+'</strong><span>'+t.clean+' '+r.clean_pct.toFixed(0)+'% · '+t.score+' '+r.score.toFixed(1)+'</span></div><div class="ribbon">'+
  SEGS.map(s=>'<i title="'+t[s[1]]+' '+r[s[0]].toFixed(0)+'%" style="width:'+r[s[0]]+'%;background:'+s[2]+'"></i>').join("")+'</div></div>').join("");
 document.getElementById("selname").textContent=a.name+" · "+t[a.level];
 document.getElementById("stats").innerHTML=[["score",a.score.toFixed(1)],["clean",a.clean_pct.toFixed(1)+"%"],["emissions",a.emissions_mt.toFixed(2)],["storage_h",a.storage_hours.toFixed(2)+" h"],["curtail",a.curtailment_risk_pct.toFixed(0)+"%"]].map(x=>'<div class="stat"><small>'+t[x[0]]+'</small><b>'+x[1]+'</b></div>').join("");
 document.getElementById("actions").innerHTML=a.actions.map(x=>"<li>"+t[x]+"</li>").join("");
 document.getElementById("rows").innerHTML=data.ranking.map((r,i)=>'<div class="row'+(i===sel?" sel":"")+'" data-i="'+i+'"><strong>'+r.name+'</strong><span>'+t.score+' '+r.score.toFixed(1)+' · '+t[r.level]+' · '+r.emissions_mt.toFixed(2)+' Mt</span></div>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara2059-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/plan",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value=JSON.stringify({"scenarios": [{"name": "Coastal Grid 2030", "demand_twh": 120, "solar_pct": 30, "wind_pct": 26, "hydro_pct": 16, "other_clean_pct": 6, "fossil_pct": 22, "storage_gwh": 45, "efficiency_pct": 10}, {"name": "Solar Belt 2040", "demand_twh": 150, "solar_pct": 52, "wind_pct": 20, "hydro_pct": 10, "other_clean_pct": 8, "fossil_pct": 10, "storage_gwh": 140, "efficiency_pct": 18}]},null,2);
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
apply();
</script></body></html>
"##;
