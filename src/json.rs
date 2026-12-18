//! Minimal JSON reader for scenario files (std only, no crates).
use crate::nucleo::Scenario;

#[derive(Debug, Clone)]
enum Val { Num(f64), Str(String), Arr(Vec<Val>), Obj(Vec<(String, Val)>), Other }

struct P<'a> { b: &'a [u8], i: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.i < self.b.len() && self.b[self.i].is_ascii_whitespace() { self.i += 1; } }
    fn peek(&mut self) -> Result<u8, String> {
        self.ws(); self.b.get(self.i).copied().ok_or_else(|| "unexpected end of JSON".to_string())
    }
    fn val(&mut self) -> Result<Val, String> {
        match self.peek()? {
            b'{' => { self.i += 1; let mut out = Vec::new();
                if self.peek()? == b'}' { self.i += 1; return Ok(Val::Obj(out)); }
                loop { let k = match self.val()? { Val::Str(s) => s, _ => return Err("object key must be string".into()) };
                    if self.peek()? != b':' { return Err("expected :".into()); } self.i += 1;
                    let v = self.val()?; out.push((k, v));
                    match self.peek()? { b',' => { self.i += 1; } b'}' => { self.i += 1; break; }
                        c => return Err(format!("expected , or }} got {}", c as char)) } }
                Ok(Val::Obj(out)) }
            b'[' => { self.i += 1; let mut out = Vec::new();
                if self.peek()? == b']' { self.i += 1; return Ok(Val::Arr(out)); }
                loop { out.push(self.val()?);
                    match self.peek()? { b',' => { self.i += 1; } b']' => { self.i += 1; break; }
                        c => return Err(format!("expected , or ] got {}", c as char)) } }
                Ok(Val::Arr(out)) }
            b'"' => { self.i += 1; let mut s = String::new();
                loop { let c = *self.b.get(self.i).ok_or("unterminated string")?; self.i += 1;
                    match c { b'"' => break,
                        b'\\' => { let e = *self.b.get(self.i).ok_or("bad escape")?; self.i += 1;
                            match e { b'n' => s.push('\n'), b't' => s.push('\t'),
                                b'u' => { let hex = std::str::from_utf8(
                                        self.b.get(self.i..self.i + 4).ok_or("bad \\u")?)
                                        .map_err(|_| "bad \\u")?;
                                    let n = u32::from_str_radix(hex, 16).map_err(|_| "bad \\u")?;
                                    s.push(char::from_u32(n).unwrap_or('?')); self.i += 4; }
                                other => s.push(other as char) } }
                        _ => { // copy full UTF-8 sequence
                            let start = self.i - 1;
                            while self.i < self.b.len() && (self.b[self.i] & 0xC0) == 0x80 { self.i += 1; }
                            s.push_str(std::str::from_utf8(&self.b[start..self.i]).unwrap_or("?")); } } }
                Ok(Val::Str(s)) }
            b't' | b'f' | b'n' => { while self.i < self.b.len() && self.b[self.i].is_ascii_alphabetic() { self.i += 1; } Ok(Val::Other) }
            _ => { let start = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
                let txt = std::str::from_utf8(&self.b[start..self.i]).map_err(|_| "bad number")?;
                txt.parse::<f64>().map(Val::Num).map_err(|_| format!("bad number {}", txt)) }
        }
    }
}

fn get<'a>(obj: &'a [(String, Val)], key: &str) -> Option<&'a Val> {
    obj.iter().find(|(k, _)| k == key).map(|(_, v)| v)
}
fn num(obj: &[(String, Val)], key: &str) -> Result<f64, String> {
    match get(obj, key) { Some(Val::Num(n)) => Ok(*n),
        _ => Err(format!("missing numeric field {}", key)) }
}

pub fn parse_scenarios(raw: &str) -> Result<Vec<Scenario>, String> {
    let mut p = P { b: raw.as_bytes(), i: 0 };
    let root = p.val()?;
    let items = match &root {
        Val::Obj(o) => match get(o, "scenarios") {
            Some(Val::Arr(a)) => a.clone(),
            _ => return Err("expected {\"scenarios\":[...]}".into()) },
        Val::Arr(a) => a.clone(),
        _ => return Err("expected object or array".into()),
    };
    let mut out = Vec::new();
    for it in &items {
        let o = match it { Val::Obj(o) => o, _ => return Err("scenario must be object".into()) };
        let name = match get(o, "name") { Some(Val::Str(s)) => s.clone(),
            _ => return Err("missing name".into()) };
        out.push(Scenario { name,
            demand_twh: num(o, "demand_twh")?, solar_pct: num(o, "solar_pct")?,
            wind_pct: num(o, "wind_pct")?, hydro_pct: num(o, "hydro_pct")?,
            other_clean_pct: num(o, "other_clean_pct")?, fossil_pct: num(o, "fossil_pct")?,
            storage_gwh: num(o, "storage_gwh")?, efficiency_pct: num(o, "efficiency_pct")? });
    }
    if out.is_empty() { return Err("no scenarios".into()); }
    Ok(out)
}
