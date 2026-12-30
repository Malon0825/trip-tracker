//! Technical log. One JSON object per line, one file per day, shared with the Kotlin recorder.
use crate::{db::{e, App, R}};
use od_core::{segment::Pt, time};
use serde_json::{json, Value};
use std::io::Write;

const KEEP_DAYS: i64 = 30;
const KEEP_BYTES: u64 = 50 * 1024 * 1024;
/// Never written, whatever the caller passes in.
const BANNED: [&str; 12] = ["key", "code", "note", "cents", "amount", "secret", "password", "photo", "title", "brief", "nick", "token"];
/// Only in an export with routes.
const PLACE_KEYS: [&str; 9] = ["lat", "lng", "place", "name", "from_name", "to_name", "chosen", "changed_to", "guess"];

fn strip(v: &Value, ban: &[&str]) -> Value {
    match v {
        Value::Object(o) => Value::Object(o.iter().filter(|(k, _)| !ban.contains(&k.as_str())).map(|(k, x)| (k.clone(), strip(x, ban))).collect()),
        Value::Array(a) => Value::Array(a.iter().map(|x| strip(x, ban)).collect()),
        x => x.clone(),
    }
}
impl App {
    pub fn log(&self, level: &str, event: &str, data: Value, day: Option<i64>) { self.log_from("rust", level, event, data, day.map(|n| json!(time::date_str(n))).unwrap_or(Value::Null)) }
    pub fn log_from(&self, source: &str, level: &str, event: &str, data: Value, id: Value) {
        let dir = self.dir.join("logs"); let _ = std::fs::create_dir_all(&dir);
        let line = format!("{}\n", json!({"time": self.now_ms(), "uptime": uptime(), "source": source, "level": level, "event": event, "trip_or_day_id": id, "data": strip(&data, &BANNED)}));
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join(format!("{}.jsonl", time::date_str(self.now().div_euclid(time::DAY))))) { let _ = f.write_all(line.as_bytes()); }
    }
    fn log_files(&self) -> Vec<std::path::PathBuf> {
        let mut v: Vec<_> = std::fs::read_dir(self.dir.join("logs")).map(|d| d.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|x| x == "jsonl")).collect()).unwrap_or_default();
        v.sort(); v
    }
    pub fn log_trim(&self) {
        let old = time::date_str(self.now().div_euclid(time::DAY) - KEEP_DAYS); let mut total = 0;
        for f in self.log_files().into_iter().rev() {
            total += f.metadata().map(|m| m.len()).unwrap_or(0);
            if f.file_stem().is_some_and(|s| s.to_string_lossy().as_ref() < old.as_str()) || total > KEEP_BYTES { let _ = std::fs::remove_file(f); }
        }
    }
    pub fn log_size(&self) -> u64 { self.log_files().iter().filter_map(|f| f.metadata().ok()).map(|m| m.len()).sum() }
    pub fn log_clear(&self) { for f in self.log_files() { let _ = std::fs::remove_file(f); } }

    /// Writes the zip. `routes` adds GPS points and place names, which show home and work.
    pub fn log_export(&self, routes: bool, device: &Value) -> R<std::path::PathBuf> {
        let dir = self.dir.join("export"); std::fs::create_dir_all(&dir).map_err(e)?;
        let out = dir.join(format!("ourdays-log-{}{}.zip", time::date_str(self.today()), if routes { "-routes" } else { "" }));
        let mut z = zip::ZipWriter::new(std::fs::File::create(&out).map_err(e)?); let o = zip::write::SimpleFileOptions::default();
        let mut put = |n: &str, b: &[u8]| -> R<()> { z.start_file(n, o).map_err(e)?; z.write_all(b).map_err(e) };
        let mut dev = device.clone(); if !dev.is_object() { dev = json!({}); }
        dev["format"] = json!(1); dev["app"] = json!(env!("CARGO_PKG_VERSION")); dev["rules"] = json!(od_core::RULES_VERSION); dev["routes"] = json!(routes); dev["me"] = json!(self.me()); dev["tz"] = json!(self.tz()); dev["paired"] = json!(self.paired());
        put("device.json", serde_json::to_string_pretty(&strip(&dev, &BANNED)).map_err(e)?.as_bytes())?;
        put("README.txt", README.as_bytes())?;
        for f in self.log_files() {
            let mut b = String::new();
            for l in std::fs::read_to_string(&f).unwrap_or_default().lines() {
                // a line cut by a crash is kept as text, without its content
                match serde_json::from_str::<Value>(l) { Ok(mut v) => { let d = strip(&v["data"], &BANNED); v["data"] = if routes { d } else { strip(&d, &PLACE_KEYS) }; b += &v.to_string(); } Err(_) => b += "{\"event\":\"broken_line\"}" }
                b.push('\n');
            }
            put(&format!("log/{}", f.file_name().unwrap_or_default().to_string_lossy()), b.as_bytes())?;
        }
        if routes {
            let me = self.me(); let from = self.now() - KEEP_DAYS * time::DAY; let mut b = String::new();
            for p in self.points(&me, from, i64::MAX) { b += &serde_json::to_string(&p).map_err(e)?; b.push('\n'); }
            put("points.jsonl", b.as_bytes())?;
            let hist = self.history(); let mut l = vec![]; let mut days = vec![];
            for h in hist.iter().filter(|h| h.n >= from / time::DAY) {
                let mut d = self.compute(h.n, &hist, &mut l).0;
                d.rows.retain(|r| r.who == me || r.who == "both"); d.spend = [0; 2];
                days.push(json!({"n": d.n, "date": d.date, "rows": d.rows.iter().map(|r| json!({"kind": r.kind, "t": r.t, "end": r.end, "lat": r.lat, "lng": r.lng, "place": r.name, "known": r.known, "leg_m": r.leg.as_ref().map(|l| l.m)})).collect::<Vec<_>>()}));
            }
            put("days.json", serde_json::to_string(&days).map_err(e)?.as_bytes())?;
            put("places.json", serde_json::to_string(&self.all::<od_core::day::Place>("place")).map_err(e)?.as_bytes())?;
        }
        z.finish().map_err(e)?; Ok(out)
    }
}
pub fn read_points(s: &str) -> Vec<Pt> { s.lines().filter_map(|l| serde_json::from_str(l).ok()).collect() }
fn uptime() -> i64 { static T: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new(); T.get_or_init(std::time::Instant::now).elapsed().as_millis() as i64 }

const README: &str = "Our Days log, format 1

device.json   phone model, Android version, app version, permissions, battery setting
log/*.jsonl   one JSON object per line: time (ms, UTC), uptime (ms), source (kotlin, rust, ui),
              level, event, trip_or_day_id, data
points.jsonl  GPS points, only in a \"With routes\" export. It shows home and work.
days.json     what the app made of those points, only with routes
places.json   named places, only with routes

Never included: photos, notes, amounts, the AI key, pairing codes, encryption keys.
On the PC: daytool import-log <this file>
";
