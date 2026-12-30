//! Two phones, one relay that can't read anything.
use crate::{crypt::*, db::{e, App, R}};
use base64::{engine::general_purpose::STANDARD, Engine};
use od_core::{day::Photo, segment::Pt, time};
use rusqlite::params;
use serde_json::{json, Value};
use std::time::Duration;

const PAGE: usize = 150;
/// The relay pairs use unless they choose their own. It can't read what passes through.
pub const RELAY: &str = "https://our-days-sync.pages.dev";
const DAY_USED: &str = "offline: your phones shared as much as the relay takes in one day. The rest follows tomorrow.";
pub fn agent(secs: u64) -> ureq::Agent { ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(secs))).timeout_connect(Some(Duration::from_secs(10))).http_status_as_error(false).build().into() }

/// Plain http is allowed only inside a home network. Everything sent is encrypted either way.
pub fn check_url(u: &str) -> R<String> {
    let u = u.trim().trim_end_matches('/').to_string();
    if let Some(r) = u.strip_prefix("https://") { return if r.is_empty() || r.starts_with('/') || r.contains(['@', ' ']) { Err("That address is not complete".into()) } else { Ok(u) } }
    let Some(r) = u.strip_prefix("http://") else { return Err("The address must start with https://".into()) };
    if r.contains(['@', ' ']) { return Err("That address is not valid".into()) }
    let host = r.split(['/', ':']).next().unwrap_or("");
    let ip: Option<Vec<u8>> = { let v: Vec<_> = host.split('.').map(|x| x.parse::<u8>()).collect(); if v.len() == 4 { v.into_iter().collect::<Result<_, _>>().ok() } else { None } };
    let private = host == "localhost" || ip.is_some_and(|i| i[0] == 10 || i[0] == 127 || (i[0] == 192 && i[1] == 168) || (i[0] == 172 && (16..32).contains(&i[1])));
    if private { Ok(u) } else { Err("Use https:// for an address outside your home network".into()) }
}

/// The relay answered, but had no room or time. Anything else means it could not be reached.
fn unreached(x: &str) -> String { let t = x.trim_start_matches("offline: "); if t.starts_with("Every place") || t.starts_with("the relay is busy") || x == DAY_USED { let mut c = t.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() } else { x.replace("offline: ", "Could not reach the relay. ") } }

struct Net { url: String, keys: Keys, a: ureq::Agent }
impl Net {
    fn call(&self, method: &str, path: &str, body: Option<Vec<u8>>, kind: &str) -> R<(u16, Vec<u8>)> {
        let b = ureq::http::Request::builder().method(method).uri(format!("{}{path}", self.url)).header("x-space", &self.keys.space).header("authorization", format!("Bearer {}", self.keys.auth)).header("content-type", kind);
        let mut r = match body { Some(x) => self.a.run(b.body(x).map_err(e)?), None => self.a.run(b.body(()).map_err(e)?) }.map_err(|x| format!("offline: {x}"))?;
        let s = r.status().as_u16(); let v = r.body_mut().with_config().limit(16 * 1024 * 1024).read_to_vec().map_err(|x| format!("offline: {x}"))?;
        Ok((s, v))
    }
    fn json(&self, method: &str, path: &str, body: Option<Value>) -> R<Value> {
        let (s, v) = self.call(method, path, body.map(|b| b.to_string().into_bytes()), "application/json")?;
        match s { 200 => serde_json::from_slice(&v).map_err(e), 410 => Err("gone".into()), 401 | 403 | 404 => Err("The relay does not know this pair".into()), 409 => Err("offline: Every place on the shared relay is taken right now. Try again in a few days, or use your own relay.".into()), 429 => Err(if v.windows(7).any(|w| w == b"\"today\"") { DAY_USED } else { "offline: the relay is busy. Try again in a while." }.into()), _ => Err(format!("offline: relay error {s}")) }
    }
}

impl App {
    fn net(&self) -> R<Net> { let k = self.secrets.get("sync_key").ok_or("Not paired")?; Ok(Net { url: check_url(&self.get_or("relay", ""))?, keys: Keys::new(k)?, a: agent(60) }) }

    pub fn pair_create(&mut self, url: &str) -> R<Value> {
        let url = check_url(if url.trim().is_empty() { RELAY } else { url })?; if self.paired() { return Err("Already paired. Unpair first.".into()) }
        let k = b64(&random::<32>()?); self.set("relay", &url)?; self.secrets.insert("sync_key".into(), k);
        if let Err(x) = self.net().and_then(|n| n.json("POST", "/v1/space", Some(json!({})))) { self.secrets.remove("sync_key"); return Err(if x.contains("does not know") { "The relay did not accept this address. Check every letter, or paste it.".into() } else { unreached(&x) }) }
        self.secrets_changed = true; self.begin_sharing()?;
        self.log("info", "pair_created", json!({}), None); self.pair_code()
    }
    pub fn pair_code(&self) -> R<Value> { let k = self.secrets.get("sync_key").ok_or("Not paired")?; let (m, u) = (self.me(), self.get_or("relay", "")); Ok(json!({"code": format!("ourdays:1:{k}:{m}:{u}"), "recovery": format!("ourdays-restore:1:{k}:{m}:{u}")})) }
    /// Reads a pairing code or a recovery code.
    pub fn pair_join(&mut self, code: &str) -> R<Value> {
        if self.paired() { return Err("Already paired. Unpair first.".into()) }
        let p: Vec<&str> = code.trim().splitn(5, ':').collect();
        if p.len() != 5 || p[1] != "1" || !matches!(p[0], "ourdays" | "ourdays-restore") || !matches!(p[3], "red" | "pink") { return Err("That is not an Our Days code".into()) }
        let restore = p[0] == "ourdays-restore"; Keys::new(p[2])?; let url = check_url(p[4])?;
        let mine = if restore { p[3] } else if p[3] == "red" { "pink" } else { "red" };
        let before = self.get("relay"); self.set("relay", &url)?; self.secrets.insert("sync_key".into(), p[2].into());
        if let Err(x) = self.net().and_then(|n| n.json("GET", "/v1/pull?since=0&limit=1", None)) { self.secrets.remove("sync_key"); if let Some(b) = before { self.set("relay", b)?; } return Err(if x == "gone" { "That pair was ended. Make a new code.".into() } else { unreached(&x) }) }
        self.secrets_changed = true;
        let old = self.me(); if old != mine { self.atomic(|s| s.rename_me(&old, mine))?; }
        self.begin_sharing()?; self.set("pull", 0)?; if restore { self.set("setup", 1)?; self.set("restoring", 1)?; }
        self.log("info", "pair_joined", json!({"restore": restore}), None); Ok(json!({"theme": mine}))
    }
    fn begin_sharing(&mut self) -> R<()> {
        self.set("share_from", time::day_start(self.today(), self.tz()))?; self.set("pull", 0)?; self.unset("partner_seen")?; self.unset("unpaired_by")?;
        self.db.execute("UPDATE rec SET dirty=1 WHERE kind<>'photo'", []).map_err(e)?;
        for p in self.all::<Photo>("photo") { if matches!(p.share.as_str(), "yes" | "together") { self.db.execute("UPDATE rec SET dirty=1 WHERE kind='photo' AND id=?", [&p.id]).map_err(e)?; } }
        self.save_profile()
    }
    pub fn save_profile(&self) -> R<()> { let me = self.me(); self.put("profile", &me, &me, &json!({"nick": self.get_or("nick", "")}), true) }
    /// The colour also says whose data it is, so changing it before pairing renames everything.
    pub fn rename_me(&mut self, old: &str, new: &str) -> R<()> {
        self.db.execute("DELETE FROM rec WHERE owner=?", [new]).map_err(e)?; self.db.execute("DELETE FROM pt WHERE owner=?", [new]).map_err(e)?;
        self.db.execute("UPDATE pt SET owner=? WHERE owner=?", [new, old]).map_err(e)?;
        let rows: Vec<(String, String, String, String)> = { let mut q = self.db.prepare("SELECT kind,id,owner,data FROM rec").map_err(e)?; let v = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(e)?.flatten().collect(); v };
        for (k, id, owner, data) in rows {
            let mut d: Value = serde_json::from_str(&data).unwrap_or(Value::Null);
            for f in ["who", "owner"] { if d[f] == old { d[f] = json!(new) } }
            let nid = if id == old { new.to_string() } else { id.replacen(&format!("{old}:"), &format!("{new}:"), 1).replacen(&format!(":{old}"), &format!(":{new}"), 1) };
            self.db.execute("UPDATE rec SET id=?,owner=?,data=? WHERE kind=? AND id=?", params![nid, if owner == old { new } else { &owner }, d.to_string(), k, id]).map_err(e)?;
        }
        self.db.execute("DELETE FROM edit", []).map_err(e)?; self.set("theme", new)?; self.touch_all()
    }
    pub fn unpair(&mut self) -> R<Value> {
        let told = self.net().and_then(|n| n.json("DELETE", "/v1/space", None)).map(|_| true).or_else(|x| if x == "gone" { Ok(true) } else if x.starts_with("offline") { Ok(false) } else { Err(x) })?;
        if !told { return Err("The relay can't be reached, so your love's phone would not be told. Try again when online.".into()) }
        self.drop_pair("me")?; Ok(json!({"ok": true}))
    }
    fn drop_pair(&mut self, by: &str) -> R<()> { self.secret("sync_key", None); self.set("unpaired_by", by)?; self.db.execute("UPDATE rec SET dirty=0", []).map_err(e)?; self.db.execute("DELETE FROM kv WHERE k LIKE 'up:%' OR k LIKE 'drop:%' OR k LIKE 'miss:%'", []).map_err(e)?; self.log("info", "unpaired", json!({"by": by}), None); Ok(()) }

    pub fn sync(&mut self, wifi: bool) -> R<Value> {
        if !self.paired() { return Ok(json!({"state": "off"})) }
        let t = std::time::Instant::now();
        let r = self.sync_inner(wifi);
        let ms = t.elapsed().as_millis() as i64;
        match &r {
            Ok((up, down, ph)) => { self.set("synced", self.now())?; self.unset("sync_error")?; self.log("info", "sync", json!({"ok": true, "up": up, "down": down, "blobs": ph, "ms": ms}), None); Ok(json!({"state": "ok", "up": up, "down": down})) }
            Err(x) if x == "gone" => { self.drop_pair("other")?; Ok(json!({"state": "unpaired"})) }
            Err(x) => { self.set("sync_error", x)?; self.log("warn", "sync", json!({"ok": false, "why": x, "ms": ms}), None); Ok(json!({"state": "error", "why": x})) }
        }
    }
    fn sync_inner(&mut self, wifi: bool) -> R<(usize, usize, usize)> {
        let net = self.net()?; let me = self.me(); let from = self.int("share_from", 0);
        // pull first, so an older local change never hides a newer one
        let mut down = 0;
        loop {
            let since = self.int("pull", 0);
            let v = net.json("GET", &format!("/v1/pull?since={since}&limit={PAGE}"), None)?;
            let recs = v["records"].as_array().cloned().unwrap_or_default(); let n = recs.len();
            self.atomic(|s| {
                for r in &recs {
                    match s.apply(&net.keys, r) { Ok(x) => down += x as usize, Err(x) => s.log("warn", "sync_bad_record", json!({"why": x}), None) }
                    if let Some(q) = r["seq"].as_i64() { s.set("pull", q)?; }
                }
                Ok(())
            })?;
            if n < PAGE { break }
        }
        if self.get("restoring").is_some() { self.unset("restoring")?; }
        self.put("status", &me, &me, &json!({"seen": self.now()}), true)?;
        let mut up = 0;
        loop {
            type Row = (String, String, String, i64, bool, String);
            let rows: Vec<Row> = { let mut q = self.db.prepare("SELECT kind,id,owner,updated,deleted,data FROM rec WHERE dirty=1 ORDER BY updated LIMIT ?").map_err(e)?; let v = q.query_map([PAGE], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))).map_err(e)?.flatten().collect(); v };
            if rows.is_empty() { break }
            let mut out = vec![];
            for (kind, id, owner, updated, deleted, data) in &rows {
                let mut d: Value = serde_json::from_str(data).unwrap_or(Value::Null);
                let when = match kind.as_str() { "pts" => id.rsplit(':').next().and_then(|h| h.parse::<i64>().ok()).map(|h| h * 3600 + 3599), "spend" | "fix" => d["at"].as_i64(), "photo" => d["t"].as_i64(), "text" | "note" => time::parse(&id[..id.len().min(10)]).map(|n| time::day_start(n + 1, self.tz()) - 1), _ => None };
                if !deleted && when.is_some_and(|w| w < from) && *owner == me { continue } // from before pairing
                if kind == "photo" && !deleted { if !matches!(d["share"].as_str(), Some("yes" | "together")) { continue } if let Some(o) = d.as_object_mut() { o.remove("lat"); o.remove("lng"); } }
                if kind == "pts" && !deleted { let h = id.rsplit(':').next().and_then(|h| h.parse::<i64>().ok()).unwrap_or(0); let p: Vec<Pt> = self.points(owner, h * 3600, h * 3600 + 3600).into_iter().filter(|p| p.t >= (h * 3600).max(from)).collect(); d = json!(p.iter().map(|p| json!([p.t, (p.lat * 1e6).round() / 1e6, (p.lng * 1e6).round() / 1e6, p.acc.round(), (p.spd * 10.0).round() / 10.0, p.src, p.tz])).collect::<Vec<_>>()); }
                let name = net.keys.opaque(kind, id);
                let body = json!({"k": kind, "i": id, "o": owner, "u": updated, "x": deleted, "d": d}).to_string();
                out.push(json!({"id": name, "data": STANDARD.encode(net.keys.seal(&name, body.as_bytes())?)}));
            }
            if !out.is_empty() { net.json("POST", "/v1/push", Some(json!({"records": out})))?; }
            up += out.len();
            for (kind, id, _, updated, ..) in &rows { self.db.execute("UPDATE rec SET dirty=0 WHERE kind=? AND id=? AND updated=?", params![kind, id, updated]).map_err(e)?; }
        }
        self.drop_blobs(&net)?;
        let mut ph = 0; let mut wait = false; let now = self.now();
        if wifi || self.get_or("photos_wifi", "1") == "0" {
            for p in self.all::<Photo>("photo") {
                let f = self.dir.join("photos").join(format!("{}.jpg", p.id)); let name = net.keys.opaque("blob", &p.id); let flag = format!("up:{}", p.id);
                if p.who == me && !p.hidden && p.t >= from && matches!(p.share.as_str(), "yes" | "together") && f.exists() && self.get(&flag).is_none() {
                    if wait { continue }
                    let (s, _) = net.call("PUT", &format!("/v1/blob/{name}"), Some(net.keys.seal(&name, &std::fs::read(&f).map_err(e)?)?), "application/octet-stream")?;
                    if s == 429 { wait = true; self.log("info", "photos_wait", json!({"for": "relay"}), None); continue } // the rest goes with a later sync
                    if s == 413 { self.log("warn", "photo_too_big", json!({}), None); self.set(&flag, 1)?; continue }
                    if s != 200 { return Err(format!("offline: photo upload {s}")) } self.set(&flag, 1)?; ph += 1;
                } else if !f.exists() && !p.hidden {
                    // a photo that isn't there yet is looked for often at first, then seldom: the relay may have let an old one go
                    let miss = format!("miss:{}", p.id); let age = now - p.t; let again = if age < 3 * 86400 { 0 } else if age < 30 * 86400 { 86400 } else { 30 * 86400 };
                    if now - self.int(&miss, 0) < again { continue }
                    let (s, b) = net.call("GET", &format!("/v1/blob/{name}"), None, "application/octet-stream")?;
                    if s == 200 { let t = f.with_extension("tmp"); std::fs::write(&t, net.keys.open(&name, &b)?).map_err(e)?; std::fs::rename(&t, &f).map_err(e)?; self.unset(&miss)?; ph += 1; } else if s == 404 { self.set(&miss, now)?; }
                }
            }
        }
        Ok((up, down, ph))
    }
    /// The relay's copy goes with the next sync, also when the phone is offline now.
    pub fn forget_blob(&self, id: &str) { if self.get(&format!("up:{id}")).is_some() { let _ = self.set(&format!("drop:{id}"), 1); let _ = self.unset(&format!("up:{id}")); } }
    fn drop_blobs(&self, net: &Net) -> R<()> {
        let l: Vec<String> = { let mut q = self.db.prepare("SELECT k FROM kv WHERE k LIKE 'drop:%'").map_err(e)?; let v = q.query_map([], |r| r.get(0)).map_err(e)?.flatten().collect(); v };
        for k in l { let (s, _) = net.call("DELETE", &format!("/v1/blob/{}", net.keys.opaque("blob", &k[5..])), None, "application/json")?; if s >= 500 { return Err(format!("offline: photo delete {s}")) } self.unset(&k)?; }
        Ok(())
    }

    /// Later edit wins. The one it replaces stays in `edit`.
    fn apply(&mut self, keys: &Keys, r: &Value) -> R<bool> {
        let name = r["id"].as_str().ok_or("no id")?; let raw = keys.open(name, &STANDARD.decode(r["data"].as_str().unwrap_or("")).map_err(e)?)?;
        let v: Value = serde_json::from_slice(&raw).map_err(e)?;
        let g = |k: &str| v[k].as_str().map(String::from).ok_or("bad record"); let (kind, id, owner) = (g("k")?, g("i")?, g("o")?);
        if keys.opaque(&kind, &id) != name { return Err("record name does not match".into()) }
        let (up, del, d) = (v["u"].as_i64().unwrap_or(0), v["x"] == true, v["d"].to_string());
        let old: Option<(i64, String, bool, bool)> = self.db.query_row("SELECT updated,data,dirty,deleted FROM rec WHERE kind=? AND id=?", params![kind, id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).ok();
        if let Some((u, od, dirty, odel)) = &old { if *u > up || (*u == up && (*od >= d || kind == "pts")) { return Ok(false) } if *dirty && !*odel && kind != "pts" && *od != d { self.keep(-1, &kind, &id)?; } }
        self.set("hlc", self.int("hlc", 0).max(up.min(self.now_ms() + 86_400_000)))?;
        let stored = if kind == "pts" { "null".to_string() } else { d };
        self.db.execute("INSERT INTO rec(kind,id,owner,updated,deleted,dirty,data) VALUES(?,?,?,?,?,0,?) ON CONFLICT(kind,id) DO UPDATE SET owner=excluded.owner,updated=excluded.updated,deleted=excluded.deleted,dirty=0,data=excluded.data", params![kind, id, owner, up, del, stored]).map_err(e)?;
        let d = &v["d"]; let tz = self.tz(); let me = self.me();
        match kind.as_str() {
            "pts" => {
                let h: i64 = id.rsplit(':').next().and_then(|h| h.parse().ok()).unwrap_or(0);
                if owner != me || del { self.db.execute("DELETE FROM pt WHERE owner=? AND t>=? AND t<?", params![owner, h * 3600, h * 3600 + 3600]).map_err(e)?; }
                let p: Vec<Pt> = d.as_array().map(|a| a.iter().filter_map(|x| serde_json::from_value(json!({"t": x[0], "lat": x[1], "lng": x[2], "acc": x[3], "spd": x[4], "src": x[5], "tz": x[6]})).ok()).collect()).unwrap_or_default();
                self.add_points(&owner, &p, false)?; for n in 0..2 { self.touch(time::day_of(h * 3600, tz) + n)?; }
            }
            "status" if owner != me => self.set("partner_seen", d["seen"].as_i64().unwrap_or(0))?,
            "daydel" if !del => if let Some(n) = time::parse(&id) { self.purge_day(n, d["upto"].as_i64().unwrap_or(0))?; },
            "gone" if owner != me && !del => { self.db.execute("UPDATE rec SET deleted=1,data='null' WHERE kind='photo' AND id=? AND owner<>?", params![id, me]).map_err(e)?; let _ = std::fs::remove_file(self.dir.join("photos").join(format!("{id}.jpg"))); self.db.execute("UPDATE sum SET dirty=1 WHERE n>?", [self.today() - 60]).map_err(e)?; }
            "place" | "pause" | "profile" => self.touch_all()?,
            _ => {}
        }
        if let Some(t) = d["at"].as_i64().or(d["t"].as_i64()) { self.touch(time::day_of(t, tz))?; }
        if del && kind == "photo" { let _ = std::fs::remove_file(self.dir.join("photos").join(format!("{id}.jpg"))); }
        if del && matches!(kind.as_str(), "spend" | "photo" | "fix") { self.db.execute("UPDATE sum SET dirty=1 WHERE n>?", [self.today() - 60]).map_err(e)?; }
        Ok(true)
    }
    /// Removes everything saved for a day, on this phone, up to a moment.
    pub fn purge_day(&mut self, n: i64, upto: i64) -> R<()> {
        let (a, b) = (time::day_start(n, self.tz()), time::day_start(n + 1, self.tz()).min(upto + 1));
        self.db.execute("DELETE FROM pt WHERE t>=? AND t<?", [a, b]).map_err(e)?;
        self.db.execute("DELETE FROM rec WHERE kind='pts' AND CAST(substr(id,instr(id,':')+1) AS INTEGER)*3600>=? AND CAST(substr(id,instr(id,':')+1) AS INTEGER)*3600+3600<=?", [a, b]).map_err(e)?;
        for k in ["spend", "fix", "photo"] { for v in self.all::<Value>(k) { let t = v["at"].as_i64().or(v["t"].as_i64()).unwrap_or(0); let t = if k == "photo" { v["t"].as_i64().unwrap_or(t) } else { t }; if t >= a && t < b { let id = v["id"].as_str().unwrap_or(""); self.db.execute("DELETE FROM edit WHERE kind=? AND rid=?", [k, id]).map_err(e)?; self.del(k, id)?; if k == "photo" { self.forget_blob(id); let _ = std::fs::remove_file(self.dir.join("photos").join(format!("{id}.jpg"))); } } } }
        let d = time::date_str(n);
        for (k, id) in [("text", d.clone()), ("note", format!("{d}:red")), ("note", format!("{d}:pink"))] { self.db.execute("DELETE FROM edit WHERE kind=? AND rid=?", [k, &id]).map_err(e)?; if self.raw(k, &id).is_some_and(|x| !x.1) { self.del(k, &id)?; } }
        self.touch(n)
    }
}
