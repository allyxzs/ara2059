use ara2059::grafico::chart_svg;
use ara2059::json::parse_scenarios;
use ara2059::nucleo::{assess, demo_scenarios, summary_json, Summary};
use ara2059::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 2059 — Planejador de Cenários de Transição Energética (demo, 2026-12-18)",
        "es" => "ARA 2059 — Planificador de Escenarios de Transición Energética (demo, 2026-12-18)",
        _ => "ARA 2059 — Energy Transition Scenario Planner (demo, 2026-12-18)",
    };
    println!("{}", title);
    for a in &s.ranking {
        println!("- {:<20} score {:>5.1} {:<13} clean {:.0}% fossil {:.0}% emissions {:.2} Mt storage {:.2} h curtailment {:.0}% -> {}",
            a.name, a.score, a.level, a.clean_pct, a.fossil_pct, a.emissions_mt,
            a.storage_hours, a.curtailment_risk_pct, a.actions.join(", "));
    }
    println!("{} scenarios · mean score {:.1} · best {} · lowest emissions {} ({:.2} Mt) · max clean {:.0}%",
        s.count, s.mean_score, s.best, s.lowest_emissions, s.lowest_emissions_mt, s.max_clean_pct);
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:20590").expect("bind 127.0.0.1:20590");
    println!("ARA 2059 Energy Transition Scenario Planner at http://127.0.0.1:20590");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara2059\",\"porta\":20590}");
        } else if first.starts_with("GET /api/demo") {
            let s = assess(&demo_scenarios()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/plan") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_scenarios(body).and_then(|r| assess(&r)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e.replace('"', "'"))),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara2059 1.0.0"),
        "demo" => show(&assess(&demo_scenarios()).unwrap(), lang),
        "plan" | "planejar" => {
            let path = args.get(1).expect("usage: ara2059 plan exemplo/cenarios.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let scenarios = parse_scenarios(&raw).expect("parse scenarios");
            show(&assess(&scenarios).expect("assess"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | plan <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
