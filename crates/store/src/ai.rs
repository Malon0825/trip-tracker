//! Words for a finished day. Rules made the facts; a model only words them, and Rust checks the answer.
use crate::{db::{App, R}, sync::agent};
use od_core::{day::Day, facts::{self, Extra, Text}, time};
use serde_json::{json, Value};

pub struct Reply { pub text: Text, pub tokens_in: i64, pub tokens_out: i64 }
#[derive(Debug)]
pub enum Fail { /// Worth one more try
    Bad(String, i64, i64), /// Use the template now
    Stop(String, i64, i64) }
pub trait DayWriter { fn write(&self, facts: &Value, problem: Option<&str>) -> Result<Reply, Fail>; fn model(&self) -> &str; }

fn prompt(f: &Value, problem: Option<&str>) -> String {
    let mut s = format!("Facts for the day:\n{f}"); if let Some(p) = problem { s += &format!("\n\nYour last answer was not accepted: {p}. Write it again and follow the rules."); } s
}
fn parse(s: &str, i: i64, o: i64) -> Result<Reply, Fail> { serde_json::from_str::<Text>(s.trim()).map(|text| Reply { text, tokens_in: i, tokens_out: o }).map_err(|_| Fail::Bad("the answer was not valid JSON".into(), i, o)) }

pub struct ClaudeWriter { pub key: String, pub model: String, pub base: String }
impl DayWriter for ClaudeWriter {
    fn model(&self) -> &str { &self.model }
    fn write(&self, f: &Value, problem: Option<&str>) -> Result<Reply, Fail> {
        let stop = |s: String| Fail::Stop(s, 0, 0);
        let body = json!({"model": self.model, "max_tokens": 4000, "system": facts::INSTRUCTIONS, "messages": [{"role": "user", "content": prompt(f, problem)}],
            "output_config": {"effort": "low", "format": {"type": "json_schema", "schema": facts::schema()}}});
        let mut r = agent(60).post(format!("{}/v1/messages", self.base)).header("x-api-key", &self.key).header("anthropic-version", "2023-06-01").send_json(&body).map_err(|x| stop(format!("offline: {x}")))?;
        let s = r.status().as_u16(); let v: Value = r.body_mut().read_json().map_err(|_| stop(format!("unreadable reply, status {s}")))?;
        if s != 200 { return Err(stop(match s { 401 | 403 => "The key was not accepted".into(), 404 => "The model name was not found".into(), 429 => "Too many requests".into(), _ => format!("The AI service answered {s}: {}", v["error"]["type"].as_str().unwrap_or("error")) })) }
        let (i, o) = (v["usage"]["input_tokens"].as_i64().unwrap_or(0), v["usage"]["output_tokens"].as_i64().unwrap_or(0));
        match v["stop_reason"].as_str() { Some("refusal") => return Err(Fail::Stop("refused".into(), i, o)), Some("max_tokens") => return Err(Fail::Bad("the answer was cut off".into(), i, o)), _ => {} }
        let t = v["content"].as_array().and_then(|c| c.iter().find(|b| b["type"] == "text")).and_then(|b| b["text"].as_str()).unwrap_or("");
        parse(t, i, o)
    }
}
/// Development only. The release build refuses this feature.
#[cfg(feature = "dev-ai")]
pub struct OllamaWriter { pub model: String, pub base: String }
#[cfg(feature = "dev-ai")]
impl DayWriter for OllamaWriter {
    fn model(&self) -> &str { &self.model }
    fn write(&self, f: &Value, problem: Option<&str>) -> Result<Reply, Fail> {
        let stop = |s: String| Fail::Stop(s, 0, 0);
        let body = json!({"model": self.model, "stream": false, "think": false, "format": facts::schema(), "options": {"num_ctx": 8192, "temperature": 0, "seed": 7, "num_predict": 600},
            "messages": [{"role": "system", "content": facts::INSTRUCTIONS}, {"role": "user", "content": prompt(f, problem)}]});
        let mut r = agent(180).post(format!("{}/api/chat", self.base)).send_json(&body).map_err(|x| stop(format!("offline: {x}")))?;
        let v: Value = r.body_mut().read_json().map_err(|x| stop(x.to_string()))?; if let Some(x) = v["error"].as_str() { return Err(stop(x.into())) }
        parse(v["message"]["content"].as_str().unwrap_or(""), v["prompt_eval_count"].as_i64().unwrap_or(0), v["eval_count"].as_i64().unwrap_or(0))
    }
}

pub struct Outcome { pub text: Option<Text>, pub why: Vec<String>, pub tokens_in: i64, pub tokens_out: i64 }
/// One try, one retry that names the problem, then nothing (the template stays).
pub fn attempt(w: &dyn DayWriter, f: &Value, others: &[String]) -> Outcome {
    let mut o = Outcome { text: None, why: vec![], tokens_in: 0, tokens_out: 0 };
    for _ in 0..2 {
        let p = o.why.last().cloned();
        match w.write(f, p.as_deref()) {
            Ok(r) => { o.tokens_in += r.tokens_in; o.tokens_out += r.tokens_out; match facts::check(&r.text, f, others) { Ok(()) => { o.text = Some(r.text); return o } Err(x) => o.why.push(x) } }
            Err(Fail::Bad(x, i, t)) => { o.tokens_in += i; o.tokens_out += t; o.why.push(x) }
            Err(Fail::Stop(x, i, t)) => { o.tokens_in += i; o.tokens_out += t; o.why.push(x); return o }
        }
    }
    o
}

impl App {
    pub fn extra(&self, n: i64) -> Extra {
        let title = |k: i64| self.one::<Value>("text", &time::date_str(k)).and_then(|t| t["title"].as_str().map(String::from));
        let (y, m, d) = time::civil(n);
        let special = self.all::<Value>("special").iter().filter(|s| s["month"] == m && s["day"] == d).filter_map(|s| s["name"].as_str().map(String::from)).collect();
        let notes = ["red", "pink"].iter().filter_map(|w| self.one::<Value>("note", &format!("{}:{w}", time::date_str(n)))).filter_map(|v| v["text"].as_str().map(String::from)).filter(|s| !s.is_empty()).collect();
        let style = self.all::<Value>("text").iter().rev().filter(|t| t["by"] == "you").filter_map(|t| t["title"].as_str().map(String::from)).take(5).collect();
        Extra { nicks: self.nicks(), special, notes, recent_titles: (1..=7).filter_map(|k| title(n - k)).collect(), style, last_year: title(time::days_from(y - 1, m, d)), paired: self.one::<Value>("profile", self.other()).is_some() }
    }
    pub fn facts(&self, d: &Day) -> Value {
        let hist = self.history(); let mut x = self.extra(d.n);
        // the real name of an office never leaves the phone, not even inside a note
        let nicks = self.nicks();
        for p in self.all::<od_core::day::Place>("place").iter().filter(|p| p.kind == "work" && p.name.chars().count() >= 3) {
            let l = match p.owner.as_str() { "red" => format!("{}'s office", nicks[0]), "pink" => format!("{}'s office", nicks[1]), _ => "the office".into() };
            for s in x.notes.iter_mut().chain(x.recent_titles.iter_mut()).chain(x.style.iter_mut()).chain(x.last_year.iter_mut()) { *s = replace_ci(s, &p.name, &l); }
        }
        facts::build(d, &hist, &x)
    }
    /// The words to show now: yours first, then AI text that still fits the facts, then the template.
    pub fn text_for(&self, d: &Day) -> Value {
        let f = self.facts(d); let t = facts::template(&f); let fp = facts::fingerprint(&f);
        match self.one::<Value>("text", &d.date) {
            Some(s) if s["by"] == "you" => json!({"title": s["title"].as_str().filter(|x| !x.is_empty()).unwrap_or(&t.title), "brief": s["brief"].as_str().unwrap_or(&t.brief), "by": "you"}),
            Some(s) if s["by"] == "ai" && s["fp"] == fp.as_str() => json!({"title": s["title"], "brief": s["brief"], "by": "ai"}),
            _ => json!({"title": t.title, "brief": t.brief, "by": "template"}),
        }
    }
    fn cost_key(&self) -> String { format!("ai_cost:{}", &time::date_str(self.today())[..7]) }
    /// Millionths of a dollar this month.
    pub fn ai_cost(&self) -> i64 { self.int(&self.cost_key(), 0) }
    pub fn claude(&self) -> Option<ClaudeWriter> { Some(ClaudeWriter { key: self.secrets.get("ai_key")?.clone(), model: self.get_or("ai_model", "claude-haiku-5-5"), base: self.get_or("ai_base", "https://api.anthropic.com") }) }
    /// Writes recent finished days. At most three calls a day for each day.
    pub fn write_days(&mut self) -> R<usize> {
        if self.get_or("ai_on", "1") != "1" { return Ok(0) } let Some(w) = self.claude() else { return Ok(0) };
        let today = self.today(); let mut k = 0;
        for n in [today - 1, today] {
            let (d, _) = self.compute(n, &self.history(), &mut vec![]);
            // a day without a trip has nothing to tell, and a model would make something up
            if !d.rows.iter().any(|r| r.kind != "start") || !self.settled(&d) { continue }
            k += self.write_day(&d, &w)? as usize;
        }
        Ok(k)
    }
    /// Both of you home or still for 30 minutes and both phones synced, or 11:30 PM.
    fn settled(&self, d: &Day) -> bool {
        if !d.live { return true } let now = self.now();
        if time::minute(now, d.tz) >= 23 * 60 + 30 || time::minute(now, d.tz) < 240 { return true }
        if !d.rows.iter().any(|r| r.kind != "start") { return false }
        let home = |w: &str| d.rows.iter().any(|r| r.open && r.ptype == "home" && now - r.t >= 1800 && (r.who == w || r.who == "both"));
        home(&self.me()) && (!self.paired() || (home(self.other()) && now - self.int("partner_seen", 0) < 1800))
    }
    pub fn write_day(&mut self, d: &Day, w: &dyn DayWriter) -> R<bool> {
        let f = self.facts(d); let fp = facts::fingerprint(&f);
        if let Some(t) = self.one::<Value>("text", &d.date) { if t["by"] == "you" || t["fp"] == fp.as_str() { return Ok(false) } }
        let cap = self.int("ai_cap", 500_000); if self.ai_cost() >= cap { self.log("info", "ai_cap", json!({}), Some(d.n)); return Ok(false) }
        let tries = format!("ai_try:{}", d.date); let (tn, tf) = { let v = self.get_or(&tries, "0:"); let (a, b) = v.split_once(':').map(|(a, b)| (a.parse::<i64>().unwrap_or(0), b.to_string())).unwrap_or((0, String::new())); (a, b) };
        // `tn` counts calls; offline tries don't use one up
        if tn >= 3 || tf == fp { return Ok(false) }
        let here: Vec<&str> = d.rows.iter().map(|r| r.name.as_str()).collect();
        let others: Vec<String> = self.all::<od_core::day::Place>("place").into_iter().filter(|p| p.kind == "work" || !here.contains(&p.name.as_str())).filter(|p| p.kind != "home").map(|p| p.name).collect();
        let o = attempt(w, &f, &others);
        let cost = (o.tokens_in + o.tokens_out * 5 + 5) / 10; self.set(&self.cost_key(), self.ai_cost() + cost)?;
        let offline = o.text.is_none() && o.tokens_in == 0;
        if !offline { self.set(&tries, format!("{}:{}", tn + 1, if o.text.is_none() { fp.as_str() } else { "" }))?; }
        self.log(if o.text.is_some() { "info" } else { "warn" }, "ai_write", json!({"ok": o.text.is_some(), "failed_checks": o.why.len(), "tokens_in": o.tokens_in, "tokens_out": o.tokens_out, "offline": offline}), Some(d.n));
        let Some(t) = o.text else { return Ok(false) };
        self.put("text", &d.date, &self.me(), &json!({"title": t.title.trim(), "brief": t.brief.trim(), "by": "ai", "fp": fp, "model": w.model(), "in": o.tokens_in, "out": o.tokens_out, "cost": cost}), true).map(|_| true)
    }
    pub fn ai_test(&mut self) -> R<Value> {
        let w = self.claude().ok_or("Add a key first")?;
        if self.ai_cost() >= self.int("ai_cap", 500_000) { return Err("This month's limit is used up".into()) }
        let (d, _, _) = { let s = od_core::samples::sample(3, od_core::samples::date(3)); od_core::samples::run(&s, &[]) };
        let f = facts::build(&d, &[], &Extra { nicks: ["Sam".into(), "Mia".into()], paired: true, ..Default::default() });
        let o = attempt(&w, &f, &[]); let cost = (o.tokens_in + o.tokens_out * 5 + 5) / 10; self.set(&self.cost_key(), self.ai_cost() + cost)?;
        match o.text { Some(t) => Ok(json!({"title": t.title, "brief": t.brief, "cost": cost})), None => Err(o.why.last().cloned().map(|w| if w.starts_with("offline") { "Could not reach the AI service. Check your internet.".into() } else { w }).unwrap_or_default()) }
    }
}
fn replace_ci(s: &str, from: &str, to: &str) -> String {
    let (l, f) = (s.to_lowercase(), from.to_lowercase()); if l.len() != s.len() { return if l.contains(&f) { String::new() } else { s.into() } }
    let mut o = String::new(); let mut i = 0; while let Some(k) = l[i..].find(&f) { o += &s[i..i + k]; o += to; i += k + f.len(); } o += &s[i..]; o
}
