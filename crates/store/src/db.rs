use od_core::{day::*, segment::*, time, RULES_VERSION};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, path::{Path, PathBuf}};

pub type R<T> = Result<T, String>;
pub fn e<E: std::fmt::Display>(x: E) -> String { x.to_string() }

pub struct App {
    pub dir: PathBuf, pub db: Connection,
    /// Kept by Android's Keystore, never in the database: `ai_key`, `sync_key`.
    pub secrets: BTreeMap<String, String>, pub secrets_changed: bool,
    pub clock: Option<i64>,
}
const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS rec(kind TEXT, id TEXT, owner TEXT, updated INTEGER, deleted INTEGER DEFAULT 0, dirty INTEGER DEFAULT 0, data TEXT, PRIMARY KEY(kind,id)) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS rec_dirty ON rec(dirty) WHERE dirty=1;
CREATE TABLE IF NOT EXISTS pt(owner TEXT, t INTEGER, lat REAL, lng REAL, acc REAL, spd REAL, src TEXT, tz INTEGER, PRIMARY KEY(owner,t)) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS sum(n INTEGER PRIMARY KEY, dirty INTEGER, rules INTEGER, data TEXT);
CREATE TABLE IF NOT EXISTS edit(id INTEGER PRIMARY KEY, grp INTEGER, at INTEGER, kind TEXT, rid TEXT, before TEXT, undone INTEGER DEFAULT 0);
CREATE TABLE IF NOT EXISTS kv(k TEXT PRIMARY KEY, v TEXT) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS osm(id TEXT PRIMARY KEY, name TEXT, kind TEXT, lat REAL, lng REAL) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS osm_ll ON osm(lat,lng);";
/// Each entry upgrades a database by one version. Only ever add to the end.
const MIGRATIONS: &[&str] = &[SCHEMA];

impl App {
    pub fn open(dir: &Path) -> R<App> {
        std::fs::create_dir_all(dir.join("photos")).map_err(e)?;
        let db = Connection::open(dir.join("days.db")).map_err(e)?;
        db.busy_timeout(std::time::Duration::from_secs(15)).map_err(e)?;
        let _: String = db.query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0)).map_err(e)?;
        db.execute_batch("PRAGMA synchronous=NORMAL;").map_err(e)?;
        let v: usize = db.query_row("PRAGMA user_version", [], |r| r.get(0)).map_err(e)?;
        if v > MIGRATIONS.len() { return Err("This data was made by a newer version of the app. Please update.".into()) }
        for (i, m) in MIGRATIONS.iter().enumerate().skip(v) { db.execute_batch(&format!("BEGIN IMMEDIATE;{m}PRAGMA user_version={};COMMIT;", i + 1)).map_err(e)?; }
        Ok(App { dir: dir.into(), db, secrets: BTreeMap::new(), secrets_changed: false, clock: None })
    }
    pub fn now_ms(&self) -> i64 { self.clock.map(|c| c * 1000).unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)) }
    pub fn now(&self) -> i64 { self.now_ms() / 1000 }

    // settings on this phone only
    pub fn get(&self, k: &str) -> Option<String> { self.db.query_row("SELECT v FROM kv WHERE k=?", [k], |r| r.get(0)).optional().ok().flatten() }
    pub fn get_or(&self, k: &str, d: &str) -> String { self.get(k).unwrap_or_else(|| d.into()) }
    pub fn int(&self, k: &str, d: i64) -> i64 { self.get(k).and_then(|v| v.parse().ok()).unwrap_or(d) }
    pub fn set(&self, k: &str, v: impl ToString) -> R<()> { self.db.execute("INSERT INTO kv VALUES(?,?) ON CONFLICT(k) DO UPDATE SET v=excluded.v", params![k, v.to_string()]).map(|_| ()).map_err(e) }
    pub fn unset(&self, k: &str) -> R<()> { self.db.execute("DELETE FROM kv WHERE k=?", [k]).map(|_| ()).map_err(e) }
    pub fn secret(&mut self, k: &str, v: Option<String>) { match v { Some(v) => { self.secrets.insert(k.into(), v); } None => { self.secrets.remove(k); } } self.secrets_changed = true; }
    pub fn me(&self) -> String { self.get_or("theme", "red") }
    pub fn other(&self) -> &'static str { if self.me() == "red" { "pink" } else { "red" } }
    pub fn tz(&self) -> i32 { self.int("tz", 0) as i32 }
    pub fn today(&self) -> i64 { time::day_of(self.now(), self.tz()) }
    pub fn paired(&self) -> bool { self.secrets.contains_key("sync_key") }

    /// Runs `f` in one transaction, so a crash never leaves half a change.
    pub fn atomic<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        if !self.db.is_autocommit() { return f(self) }
        self.db.execute_batch("BEGIN IMMEDIATE").map_err(e)?;
        match f(self) { Ok(v) => { self.db.execute_batch("COMMIT").map_err(e)?; Ok(v) } Err(x) => { let _ = self.db.execute_batch("ROLLBACK"); Err(x) } }
    }

    // records
    /// A clock that never goes backwards, so a wrong phone clock can't hide a later edit.
    pub fn stamp(&self) -> R<i64> { let t = self.now_ms().max(self.int("hlc", 0) + 1); self.set("hlc", t)?; Ok(t) }
    pub fn raw(&self, kind: &str, id: &str) -> Option<(Value, bool)> { self.db.query_row("SELECT data,deleted FROM rec WHERE kind=? AND id=?", [kind, id], |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, bool>(1)?))).optional().ok().flatten().map(|(d, x)| (d.and_then(|d| serde_json::from_str(&d).ok()).unwrap_or(Value::Null), x)) }
    pub fn one<T: DeserializeOwned>(&self, kind: &str, id: &str) -> Option<T> { self.raw(kind, id).filter(|x| !x.1).and_then(|x| serde_json::from_value(x.0).ok()) }
    pub fn all<T: DeserializeOwned>(&self, kind: &str) -> Vec<T> {
        let Ok(mut q) = self.db.prepare_cached("SELECT data FROM rec WHERE kind=? AND deleted=0 ORDER BY id") else { return vec![] };
        q.query_map([kind], |r| r.get::<_, String>(0)).map(|i| i.flatten().filter_map(|d| serde_json::from_str(&d).ok()).collect()).unwrap_or_default()
    }
    pub fn put(&self, kind: &str, id: &str, owner: &str, data: &impl Serialize, sync: bool) -> R<()> {
        let t = self.stamp()?;
        self.db.execute("INSERT INTO rec(kind,id,owner,updated,deleted,dirty,data) VALUES(?,?,?,?,0,?,?) ON CONFLICT(kind,id) DO UPDATE SET owner=excluded.owner,updated=excluded.updated,deleted=0,dirty=excluded.dirty,data=excluded.data",
            params![kind, id, owner, t, sync, serde_json::to_string(data).map_err(e)?]).map(|_| ()).map_err(e)
    }
    pub fn del(&self, kind: &str, id: &str) -> R<()> { let t = self.stamp()?; self.db.execute("UPDATE rec SET deleted=1,dirty=1,updated=?,data='null' WHERE kind=? AND id=?", params![t, kind, id]).map(|_| ()).map_err(e) }
    /// Remembers how a record was before a change made by hand.
    pub fn keep(&self, grp: i64, kind: &str, id: &str) -> R<()> {
        let b = self.raw(kind, id).filter(|x| !x.1).map(|x| x.0).unwrap_or(Value::Null);
        self.db.execute("INSERT INTO edit(grp,at,kind,rid,before) VALUES(?,?,?,?,?)", params![grp, self.now(), kind, id, b.to_string()]).map(|_| ()).map_err(e)
    }

    // points
    pub fn add_points(&self, owner: &str, pts: &[Pt], sync: bool) -> R<usize> {
        let mut k = 0; let (mut hours, mut days) = (vec![], vec![]);
        for p in pts {
            // both phones must work from the very same numbers
            let r = |x: f64, k: f64| (x * k).round() / k; let p = &Pt { lat: r(p.lat, 1e6), lng: r(p.lng, 1e6), acc: p.acc.round(), spd: r(p.spd, 10.0), ..*p };
            let src = serde_json::to_value(p.src).map_err(e)?;
            k += self.db.prepare_cached("INSERT INTO pt VALUES(?,?,?,?,?,?,?,?) ON CONFLICT(owner,t) DO UPDATE SET src='still' WHERE excluded.src='still' AND pt.src<>'still'").map_err(e)?.execute(params![owner, p.t, p.lat, p.lng, p.acc, p.spd, src.as_str(), p.tz]).map_err(e)?;
            let (h, d) = (p.t.div_euclid(3600), time::day_of(p.t, p.tz)); if !hours.contains(&h) { hours.push(h) } if !days.contains(&d) { days.push(d) }
        }
        if sync { for h in hours { self.put("pts", &format!("{owner}:{h}"), owner, &Value::Null, true)?; } }
        for d in days { for n in [d - 1, d, d + 1] { self.touch(n)?; } }
        Ok(k)
    }
    pub fn points(&self, owner: &str, a: i64, b: i64) -> Vec<Pt> {
        let Ok(mut q) = self.db.prepare_cached("SELECT t,lat,lng,acc,spd,src,tz FROM pt WHERE owner=?1 AND t>=IFNULL((SELECT MAX(t) FROM pt WHERE owner=?1 AND t<?2),?2) AND t<?3 ORDER BY t") else { return vec![] };
        q.query_map(params![owner, a, b], |r| Ok(Pt { t: r.get(0)?, lat: r.get(1)?, lng: r.get(2)?, acc: r.get(3)?, spd: r.get(4)?, src: match r.get::<_, String>(5)?.as_str() { "still" => Src::Still, "wake" => Src::Wake, _ => Src::Gps }, tz: r.get(6)? })).map(|i| i.flatten().collect()).unwrap_or_default()
    }
    /// Marks a day to be worked out again.
    pub fn touch(&self, n: i64) -> R<()> { self.db.execute("INSERT INTO sum VALUES(?,1,?,'null') ON CONFLICT(n) DO UPDATE SET dirty=1", params![n, RULES_VERSION]).map(|_| ()).map_err(e) }

    /// Takes new points and events from the Kotlin recorder, which works without this code.
    /// Takes the lines the phone's recorder has written since last time. Files are only added to, so how far we read is enough.
    pub fn import_recorder(&mut self) -> R<Value> {
        // one transaction, so the screen and the background job never take the same lines twice
        let (v, read) = self.atomic(|s| s.import_files())?;
        for f in read { std::fs::remove_file(&f.1).map_err(e)?; self.unset(&f.0)?; }
        Ok(v)
    }
    fn import_files(&mut self) -> R<(Value, Vec<(String, std::path::PathBuf)>)> {
        let mut read = vec![];
        let Ok(l) = std::fs::read_dir(self.dir.join("rec")) else { return Ok((json!({"points": 0}), read)) };
        let mut files: Vec<_> = l.flatten().map(|x| x.path()).filter(|p| p.extension().is_some_and(|x| x == "csv")).collect(); files.sort();
        let (me, mut k, mut events, mut bad) = (self.me(), 0, 0, 0);
        for f in files {
            let key = format!("rec:{}", f.file_name().unwrap_or_default().to_string_lossy());
            let age = std::fs::metadata(&f).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map(|d| d.as_secs()).unwrap_or(0);
            let Ok(all) = std::fs::read(&f) else { continue }; let from = (self.int(&key, 0) as usize).min(all.len());
            // a line still being written waits for next time
            let to = all[from..].iter().rposition(|b| *b == b'\n').map(|i| from + i + 1).unwrap_or(from);
            if to > from {
                let (mut pts, mut ev) = (vec![], vec![]);
                for line in String::from_utf8_lossy(&all[from..to]).lines() {
                    let c: Vec<&str> = line.split(',').collect(); let g = |i: usize| c.get(i).and_then(|x| x.parse::<f64>().ok()).filter(|x| x.is_finite());
                    match (c[0], g(1), g(2), g(3), g(4), g(5), g(7)) {
                        ("p", Some(t), Some(lat), Some(lng), Some(acc), Some(spd), Some(tz)) if lat.abs() <= 90.0 && lng.abs() <= 180.0 => pts.push(Pt { t: t as i64, lat, lng, acc, spd, src: match c[6] { "still" => Src::Still, "wake" => Src::Wake, _ => Src::Gps }, tz: tz as i32 }),
                        ("e", Some(t), ..) if matches!(c.get(2), Some(&"pause" | &"resume")) => ev.push((t as i64, c[2] == "pause")),
                        _ => bad += 1,
                    }
                }
                k += self.atomic(|s| { let k = s.add_points(&me, &pts, true)?; for (t, on) in &ev { s.pause_event(*on, *t)?; } s.set(&key, to)?; Ok(k) })?; events += ev.len();
            }
            if to == all.len() && age > 900 { read.push((key, f)); }
        }
        if bad > 0 { self.log("warn", "bad_lines", json!({"count": bad}), None); }
        Ok((json!({"points": k, "events": events}), read))
    }
    pub fn pause_event(&self, on: bool, t: i64) -> R<()> {
        let me = self.me(); let open = self.all::<Value>("pause").into_iter().find(|p| p["who"] == me.as_str() && p["b"].is_null());
        match (on, open) {
            (true, None) => self.put("pause", &format!("{me}:{t}"), &me, &json!({"who": me, "a": t, "b": null}), true)?,
            (false, Some(p)) => self.put("pause", &format!("{me}:{}", p["a"]), &me, &json!({"who": me, "a": p["a"], "b": t}), true)?,
            _ => {}
        }
        self.touch(time::day_of(t, self.tz()))
    }
    pub fn pauses(&self) -> [Vec<(i64, i64)>; 2] {
        let mut o = [vec![], vec![]];
        for p in self.all::<Value>("pause") { o[(p["who"] == "pink") as usize].push((p["a"].as_i64().unwrap_or(0), p["b"].as_i64().unwrap_or(i64::MAX / 4))); }
        o
    }

    // days
    pub fn history(&self) -> Vec<Summary> {
        let Ok(mut q) = self.db.prepare_cached("SELECT data FROM sum WHERE data<>'null' ORDER BY n") else { return vec![] };
        q.query_map([], |r| r.get::<_, String>(0)).map(|i| i.flatten().filter_map(|d| serde_json::from_str(&d).ok()).collect()).unwrap_or_default()
    }
    pub fn osm_near(&self, ll: (f64, f64), deg: f64) -> Vec<Place> {
        let Ok(mut q) = self.db.prepare_cached("SELECT id,name,kind,lat,lng FROM osm WHERE lat BETWEEN ? AND ? AND lng BETWEEN ? AND ?") else { return vec![] };
        let dl = deg / ll.0.to_radians().cos().abs().max(0.1);
        q.query_map(params![ll.0 - deg, ll.0 + deg, ll.1 - dl, ll.1 + dl], |r| Ok(Place { id: r.get(0)?, name: r.get(1)?, kind: r.get(2)?, lat: r.get(3)?, lng: r.get(4)?, src: "osm".into(), ..Default::default() })).map(|i| i.flatten().collect()).unwrap_or_default()
    }
    pub fn compute(&self, n: i64, history: &[Summary], log: &mut Vec<Value>) -> (Day, Summary) {
        let now = self.now();
        let mut tz = self.tz();
        let (a, b) = (time::day_start(n, tz) - time::DAY, time::day_start(n + 1, tz) + time::DAY);
        let me = self.me();
        let mut segs: [Vec<Seg>; 2] = [vec![], vec![]]; let mut osm: Vec<Place> = vec![];
        for (w, who) in WHO.iter().enumerate() {
            let p = self.points(who, a, b);
            if *who == me { if let Some(l) = p.iter().rfind(|p| p.t >= time::day_start(n, p.tz) && p.t < time::day_start(n + 1, p.tz)) { tz = l.tz; } }
            // the other phone is only known up to its last sync
            let seen = if *who == me { now } else { now.min(self.int("partner_seen", 0).max(p.last().map_or(0, |p| p.t))) };
            segs[w] = segment(&p, seen, log);
            for s in &segs[w] { if let Seg::Stay(s) = s { for o in self.osm_near(s.ll(), 0.0012) { if !osm.iter().any(|x| x.id == o.id) { osm.push(o) } } } }
        }
        let (d0, d1) = (time::day_start(n, tz), time::day_start(n + 1, tz));
        let day = |t: i64| t >= d0 && t < d1;
        let spend: Vec<Spend> = self.all::<Spend>("spend").into_iter().filter(|s| day(s.at)).collect();
        let photos: Vec<Photo> = self.all::<Photo>("photo").into_iter().filter(|s| day(s.t)).collect();
        let fixes: Vec<Fix> = self.all::<Fix>("fix").into_iter().filter(|s| day(s.at)).collect();
        build(Input { n, tz, now, segs, places: &self.all::<Place>("place"), osm: &osm, fixes: &fixes, spend: &spend, photos: &photos, history, asked: self.get(&format!("asked:{n}")).is_some(), paused: self.pauses() }, log)
    }
    /// Works out every changed day. Returns the days that changed.
    pub fn refresh(&mut self) -> R<Vec<i64>> { self.atomic(|s| s.refresh_days()) }
    /// A crash in the middle of a change must not leave it half open.
    pub fn recover(&self) { if !self.db.is_autocommit() { let _ = self.db.execute_batch("ROLLBACK"); } }
    fn refresh_days(&mut self) -> R<Vec<i64>> {
        self.touch_live()?;
        let mut done = vec![];
        let list: Vec<i64> = { let mut q = self.db.prepare("SELECT n FROM sum WHERE dirty=1 OR rules<>? ORDER BY n").map_err(e)?; let v = q.query_map([RULES_VERSION], |r| r.get(0)).map_err(e)?.flatten().collect(); v };
        for n in list {
            let hist = self.history(); let mut log = vec![];
            let (d, s) = self.compute(n, &hist, &mut log);
            let empty = d.rows.is_empty() && d.loose_photos.is_empty();
            // a photo taken together is shared by itself; one taken alone waits for a tap
            for p in d.rows.iter().flat_map(|r| &r.photos).filter(|p| p.share == "together" && p.who == self.me()) {
                if let Some(mut o) = self.one::<Photo>("photo", &p.id) { if o.share == "auto" { o.share = "together".into(); self.put("photo", &o.id, &o.who, &o, true)?; self.log("info", "photo_shared", json!({"why": "taken together"}), Some(n)); } }
            }
            if let Some(h) = d.rows.iter().find(|r| r.ptype.is_empty() && !r.known && self.overnight(r)) { self.auto_home(h)?; }
            let old: Option<String> = self.db.query_row("SELECT data FROM sum WHERE n=?", [n], |r| r.get(0)).optional().map_err(e)?;
            let new = if empty { "null".to_string() } else { serde_json::to_string(&s).map_err(e)? };
            if old.as_deref() != Some(&new) { for l in &log { self.log("debug", "decision", l.clone(), Some(n)); } }
            self.db.execute("UPDATE sum SET dirty=0,rules=?,data=? WHERE n=?", params![RULES_VERSION, new, n]).map_err(e)?;
            done.push(n);
        }
        Ok(done)
    }
    fn touch_live(&self) -> R<()> { let t = self.today(); let any: bool = self.db.query_row("SELECT EXISTS(SELECT 1 FROM pt)", [], |r| r.get(0)).map_err(e)?; if any { self.touch(t)?; } Ok(()) }
    fn overnight(&self, r: &Row) -> bool { r.end - r.t >= 3 * 3600 && { let m = time::minute(r.end, r.tz); (4 * 60 - 5..=11 * 60).contains(&m) || r.end - r.t > 18 * 3600 } && (r.who == self.me() || r.who == "both") }
    fn auto_home(&self, r: &Row) -> R<()> {
        if self.all::<Place>("place").iter().any(|p| p.kind == "home") { return Ok(()) }
        self.log("info", "home_found", json!({"minutes": r.minutes}), None);
        let id = self.new_id();
        self.put("place", &id, &self.me(), &Place { id: id.clone(), name: "Home".into(), kind: "home".into(), lat: r.lat, lng: r.lng, radius: 120.0, src: "auto".into(), ..Default::default() }, true)?;
        self.touch_all()
    }
    pub fn touch_all(&self) -> R<()> { self.db.execute("UPDATE sum SET dirty=1", []).map(|_| ()).map_err(e) }
    pub fn new_id(&self) -> String { let mut b = [0u8; 9]; let _ = getrandom::fill(&mut b); use base64::Engine; base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b) }
    pub fn nicks(&self) -> [String; 2] {
        let me = self.get_or("nick", "Me"); let o = self.one::<Value>("profile", self.other()).and_then(|p| p["nick"].as_str().map(String::from)).filter(|s| !s.is_empty()).unwrap_or_else(|| "Your love".into());
        if self.me() == "red" { [me, o] } else { [o, me] }
    }
}
