use crate::db::{e, App, R};
use od_core::{day::*, habits, time};
use rusqlite::OptionalExtension;
use serde_json::{json, Value};

/// Settings the screens may change, with the values they accept.
const SETTINGS: &[(&str, &str)] = &[("nick", "text"), ("currency", "text"), ("ai_on", "bool"), ("ai_model", "text"), ("ai_cap", "num"), ("ai_base", "text"), ("photos_wifi", "bool"), ("lens", "text"), ("tiles", "text"), ("overpass", "text"), ("mode", "text"), ("setup", "num"), ("relay", "text"), ("places_asked", "num"), ("recording", "bool")];

fn s<'a>(a: &'a Value, k: &str) -> R<&'a str> { a[k].as_str().ok_or(format!("missing {k}")) }
fn n(a: &Value, k: &str) -> R<i64> { a[k].as_i64().ok_or(format!("missing {k}")) }
fn day(a: &Value) -> R<i64> { time::parse(s(a, "date")?).ok_or("That is not a date".into()) }

impl App {
    pub fn api(&mut self, cmd: &str, a: &Value) -> R<Value> {
        let t = std::time::Instant::now();
        let r = self.run(cmd, a);
        let ms = t.elapsed().as_millis() as i64;
        if ms > 250 && !matches!(cmd, "sync" | "ai_test" | "places_download" | "backup" | "restore" | "prepare" | "pair_create" | "pair_join" | "export_all" | "log_export") { self.log("warn", "slow", json!({"command": cmd, "ms": ms}), None); }
        if r.is_err() { self.log("warn", "failed", json!({"command": cmd}), None); }
        r
    }
    fn run(&mut self, cmd: &str, a: &Value) -> R<Value> {
        let ok = json!({"ok": true});
        Ok(match cmd {
            "boot" => { if let Some(z) = a["tz"].as_i64() { self.set("tz", z)?; } self.import_recorder()?; self.refresh()?; self.log_trim(); self.boot() }
            "state" => self.boot(),
            // what the background job does with no screen open
            "prepare" => {
                if let Some(z) = a["tz"].as_i64() { self.set("tz", z)?; }
                let t = std::time::Instant::now(); let i = self.import_recorder()?; let d = self.refresh()?; let ms = t.elapsed().as_millis() as i64;
                let s1 = if self.paired() { self.sync_all(a["wifi"] == true)? } else { json!({"state": "off"}) };
                let w = self.write_days()?; if w > 0 && self.paired() { self.sync(a["wifi"] == true)?; }
                self.log("info", "prepare", json!({"points": i["points"], "days": d.len(), "db_ms": ms, "sync": s1["state"], "written": w}), None); self.log_trim();
                json!({"points": i["points"], "sync": s1["state"], "written": w})
            }
            "day" => { let n = match a["date"].as_str() { Some(d) => time::parse(d).ok_or("That is not a date")?, None => self.landing() }; self.day_view(n)? }
            "spend" => {
                let (at, cents, id) = (n(a, "at")?, n(a, "cents")?, s(a, "row")?); if !(0..=99_999_999_999).contains(&cents) { return Err("That amount is too large".into()) }
                let d = day(a)?; let (v, _) = self.compute(d, &self.history(), &mut vec![]); let me = self.me();
                // every amount of mine that sits on this stop becomes the one typed now
                let r = v.rows.iter().find(|r| r.id == id); let g = self.grp();
                let mine: Vec<Spend> = self.all::<Spend>("spend").into_iter().filter(|x| x.who == me && r.is_some_and(|r| x.at >= r.t.min(at) && x.at <= r.end.max(at)) || (x.who == me && x.at == at)).filter(|x| x.at >= v.from && x.at < v.to).collect();
                self.atomic(|s| {
                    for x in &mine { s.keep(g, "spend", &x.id)?; s.del("spend", &x.id)?; }
                    if cents > 0 { let id = mine.first().map(|m| m.id.clone()).unwrap_or_else(|| s.new_id()); if mine.is_empty() { s.keep(g, "spend", &id)?; } s.put("spend", &id, &me, &Spend { id: id.clone(), who: me.clone(), at: mine.first().map_or(at, |m| m.at), cents }, true)?; }
                    s.touch(d)
                })?; self.refresh()?; json!({"undo": g})
            }
            "text" => { let d = s(a, "date")?; day(a)?; let g = self.grp(); self.keep(g, "text", d)?; let (t, b) = (s(a, "title")?.trim(), s(a, "brief")?.trim()); if t.chars().count() > 80 || b.chars().count() > 600 { return Err("That text is too long".into()) }
                let was = self.one::<Value>("text", d); self.put("text", d, &self.me(), &json!({"title": t, "brief": b, "by": "you"}), true)?; self.log("info", "correction", json!({"what": "text", "was": was.map(|w| w["by"].clone()).unwrap_or(json!("template"))}), Some(day(a)?)); json!({"undo": g}) }
            "note" => { let d = s(a, "date")?; day(a)?; let me = self.me(); let id = format!("{d}:{me}"); let g = self.grp(); self.keep(g, "note", &id)?; let t: String = s(a, "text")?.chars().take(1000).collect(); self.put("note", &id, &me, &json!({"text": t, "who": me}), true)?; json!({"undo": g}) }
            "place" => {
                let g = self.grp(); let (la, ln) = (a["lat"].as_f64().ok_or("missing lat")?, a["lng"].as_f64().ok_or("missing lng")?); let name = s(a, "name")?.trim().to_string();
                if name.is_empty() || name.chars().count() > 60 { return Err("Type a name of up to 60 letters".into()) }
                let list = self.all::<Place>("place"); let old = name_at((la, ln), &list, &[]).0;
                let mut p = old.clone().unwrap_or(Place { id: self.new_id(), lat: la, lng: ln, radius: 100.0, ..Default::default() });
                let was = if let Some(o) = &old { o.name.clone() } else { a["was"].as_str().unwrap_or("").into() };
                self.keep(g, "place", &p.id)?; p.name = name; p.src = "user".into(); if let Some(k) = a["type"].as_str() { p.kind = k.into() } p.owner = a["owner"].as_str().unwrap_or(&p.owner).into();
                if p.kind != "work" { p.owner.clear() }
                self.put("place", &p.id, &self.me(), &p, true)?;
                self.log("info", "correction", json!({"what": "place", "chosen": was, "changed_to": p.name, "same": was == p.name, "type": p.kind, "asked": a["asked"] == true}), a["date"].as_str().and_then(time::parse));
                if a["asked"] == true { self.set(&format!("asked:{}", day(a)?), 1)?; }
                self.touch_all()?; self.refresh()?; json!({"undo": g})
            }
            "place_del" => { let g = self.grp(); let id = s(a, "id")?; self.keep(g, "place", id)?; self.del("place", id)?; self.touch_all()?; self.refresh()?; json!({"undo": g}) }
            "places" => json!({"places": self.all::<Place>("place"), "offline": self.places_offer()}),
            "near" => json!(self.places_near((a["lat"].as_f64().unwrap_or(0.0), a["lng"].as_f64().unwrap_or(0.0)))),
            "skip_question" => { self.set(&format!("asked:{}", day(a)?), 1)?; ok }
            "fix" => {
                // a time or a hidden stop, tied to a moment inside the stop
                let at = n(a, "at")?; let g = self.grp(); let who = a["who"].as_str().unwrap_or(""); let who = if who == "both" { "" } else { who };
                let used = a["fix"].as_str().unwrap_or(""); let old = self.all::<Fix>("fix").into_iter().find(|f| if used.is_empty() { f.at == at && f.who == who } else { f.id == used }); let id = old.as_ref().filter(|f| f.who == who).map(|f| f.id.clone()).unwrap_or_else(|| self.new_id());
                let mut f = old.unwrap_or(Fix { id: id.clone(), who: who.into(), at, ..Default::default() }); f.id = id.clone(); f.who = who.into(); f.n = self.now_ms(); self.keep(g, "fix", &id)?;
                if let Some(x) = a["arrive"].as_i64() { f.a = Some(x) } if let Some(x) = a["leave"].as_i64() { f.b = Some(x) } if a["hide"] == true { f.hide = true }
                if let (Some(x), Some(y)) = (f.a, f.b) { if y < x { return Err("Leaving must be after arriving".into()) } }
                self.put("fix", &id, &self.me(), &f, true)?;
                self.log("info", "correction", json!({"what": if f.hide { "removed_stop" } else { "time" }, "was_arrive": a["was_arrive"], "was_leave": a["was_leave"], "arrive": f.a, "leave": f.b}), Some(time::day_of(at, self.tz())));
                self.touch(time::day_of(at, self.tz()))?; self.refresh()?; json!({"undo": g})
            }
            "undo" => {
                let g = match a["id"].as_i64() { Some(g) => g, None => self.db.query_row("SELECT MAX(grp) FROM edit WHERE undone=0 AND grp>0", [], |r| r.get::<_, Option<i64>>(0)).map_err(e)?.ok_or("Nothing to undo")? };
                let v: Vec<(String, String, String)> = { let mut q = self.db.prepare("SELECT kind,rid,before FROM edit WHERE grp=? AND undone=0 ORDER BY id DESC").map_err(e)?; let v = q.query_map([g], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(e)?.flatten().collect(); v };
                if v.is_empty() { return Err("Nothing to undo".into()) }
                let me = self.me();
                self.atomic(|s| { for (k, id, b) in &v { let shared = |v: &Value| matches!(v["share"].as_str(), Some("yes" | "together")); let was = k == "photo" && s.raw(k, id).is_some_and(|x| shared(&x.0)); let b: Value = serde_json::from_str(b).unwrap_or(Value::Null); if b.is_null() { s.del(k, id)? } else { s.put(k, id, &me, &b, true)? } if was && !shared(&b) { s.withdraw(id)?; } } s.db.execute("UPDATE edit SET undone=1 WHERE grp=?", [g]).map_err(e)?; s.touch_all() })?;
                self.refresh()?; ok
            }
            "delete_day" => { self.import_recorder()?; let d = day(a)?; let upto = self.now().min(time::day_start(d + 1, self.tz())); self.atomic(|s| { s.purge_day(d, upto)?; let me = s.me(); s.put("daydel", &time::date_str(d), &me, &json!({"upto": upto}), true) })?; self.log("info", "day_deleted", json!({}), None); self.refresh()?; ok }
            // photos
            "photos_known" => { let ids: Vec<String> = { let mut q = self.db.prepare("SELECT id FROM rec WHERE kind='photo'").map_err(e)?; let v = q.query_map([], |r| r.get(0)).map_err(e)?.flatten().collect(); v }; json!(ids) }
            "photos_add" => {
                let me = self.me(); let mut k = 0; let list = a["photos"].as_array().cloned().unwrap_or_default();
                self.atomic(|s| { for p in &list { let id = format!("{me}-{}", p["id"].as_str().unwrap_or("")); if s.raw("photo", &id).is_some() { continue }
                    // the phone may still have used the other colour in the file name
                    if let Some(f) = p["file"].as_str().filter(|f| *f != format!("{id}.jpg") && !f.contains(['/', '\\'])) { let d = s.dir.join("photos"); let _ = std::fs::rename(d.join(f), d.join(format!("{id}.jpg"))); }
                    let t = p["t"].as_i64().unwrap_or(0); s.put("photo", &id, &me, &Photo { id: id.clone(), who: me.clone(), t, lat: p["lat"].as_f64(), lng: p["lng"].as_f64(), share: "auto".into(), file: format!("{id}.jpg"), ..Default::default() }, false)?; s.touch(time::day_of(t, s.tz()))?; k += 1 } Ok(()) })?;
                if k > 0 { self.log("info", "photos_found", json!({"count": k, "with_position": list.iter().filter(|p| p["lat"].is_number()).count()}), None); self.refresh()?; } json!({"added": k})
            }
            "photo" => {
                let id = s(a, "id")?; let mut p: Photo = self.one("photo", id).ok_or("That photo is gone")?; let g = self.grp(); self.keep(g, "photo", id)?;
                if p.who != self.me() && a["at"].is_null() { return Err("Only the person who took it can change that".into()) }
                let mut sync = p.share == "yes" || p.share == "together";
                if let Some(x) = a["share"].as_bool() { if x { p.share = "yes".into(); sync = true } else { p.share = "no".into(); } }
                if let Some(x) = a["at"].as_i64() { p.at = Some(x); self.log("info", "correction", json!({"what": "moved_picture"}), Some(time::day_of(p.t, self.tz()))); }
                if a["hide"] == true { p.hidden = true }
                self.put("photo", id, &p.who.clone(), &p, sync && p.share != "no")?;
                if p.share == "no" && sync { self.withdraw(id)?; } if p.hidden { self.forget_blob(id); }
                self.touch(time::day_of(p.t, self.tz()))?; self.refresh()?; json!({"undo": g})
            }
            // habits and memories
            "habits" => {
                let h = self.history(); let t = self.today(); let home = self.all::<Place>("place").into_iter().find(|p| p.kind == "home");
                let osm = home.as_ref().map(|p| self.osm_near((p.lat, p.lng), 0.075)).unwrap_or_default();
                let month: Vec<Summary> = h.iter().filter(|x| x.n > t - 28).cloned().collect();
                json!({"routes": habits::routes(&h.iter().filter(|x| x.n > t - 120).cloned().collect::<Vec<_>>(), &self.me()), "spending": habits::spending(&h, t), "evenings": habits::evenings(&month), "idea": habits::idea(&h, &osm, home.as_ref(), t), "days": h.len()})
            }
            "month" => self.month(s(a, "month")?)?,
            "search" => self.search(s(a, "q")?)?,
            "specials" => json!(self.all::<Value>("special")),
            "special_add" => { let (m, d) = (n(a, "month")?, n(a, "day")?); if !(1..=12).contains(&m) || !(1..=31).contains(&d) { return Err("Pick a date".into()) } let nm = s(a, "name")?.trim(); if nm.is_empty() || nm.chars().count() > 40 { return Err("Type a name of up to 40 letters".into()) } let id = self.new_id(); self.put("special", &id, &self.me(), &json!({"id": id, "name": nm, "month": m, "day": d}), true)?; ok }
            "special_del" => { self.del("special", s(a, "id")?)?; ok }
            // settings
            "set" => {
                let (k, v) = (s(a, "k")?, &a["v"]); let t = SETTINGS.iter().find(|x| x.0 == k).ok_or("Unknown setting")?.1;
                let v = match t { "bool" => if v == true || v == "1" || v == 1 { "1".into() } else { "0".to_string() }, "num" => v.as_i64().ok_or("That needs a number")?.max(0).to_string(), _ => v.as_str().ok_or("That needs text")?.trim().chars().take(300).collect() };
                if matches!(k, "tiles" | "overpass" | "ai_base") && !v.is_empty() { crate::sync::check_url(&v)?; }
                if v.is_empty() && matches!(k, "tiles" | "overpass" | "ai_base" | "ai_model" | "relay") { self.unset(k)?; } else { if k == "relay" { crate::sync::check_url(&v)?; } self.set(k, &v)?; }
                if k == "nick" { self.save_profile()?; self.touch_all()?; } self.boot()
            }
            "theme" => { let t = s(a, "theme")?; if !WHO.contains(&t) { return Err("Pick red or pink".into()) } let old = self.me(); if t != old { if self.paired() { return Err("Unpair before changing your colour".into()) } let t = t.to_string(); self.atomic(|s| s.rename_me(&old, &t))?; self.refresh()?; } else { self.set("theme", t)?; } self.boot() }
            "ai_key" => { let k = s(a, "key")?.trim().to_string(); if k.contains(char::is_whitespace) || k.len() > 300 { return Err("That does not look like a key".into()) } self.secret("ai_key", (!k.is_empty()).then_some(k)); self.boot() }
            "ai_test" => self.ai_test()?,
            "pair_create" => { let u = a["relay"].as_str().unwrap_or("").to_string(); self.pair_create(&u)? }
            "pair_join" => { let c = s(a, "code")?.to_string(); let r = self.pair_join(&c)?; self.sync(true)?; self.refresh()?; r }
            "pair_code" => self.pair_code()?,
            "unpair" => self.unpair()?,
            "sync" => { self.import_recorder()?; self.refresh()?; self.sync_all(a["wifi"] == true)? }
            "places_download" => { let r = self.places_download()?; self.refresh()?; r }
            // data
            "backup" => { let p = s(a, "password")?.to_string(); json!({"file": self.backup(&p)?}) }
            "restore" => { let (f, p) = (s(a, "file")?.to_string(), s(a, "password")?.to_string()); let r = self.restore(std::path::Path::new(&f), &p)?; self.refresh()?; r }
            "export_all" => json!({"file": self.export_all()?}),
            // log recorder
            "log_export" => json!({"file": self.log_export(a["routes"] == true, &a["device"])?}),
            "log_info" => json!({"bytes": self.log_size()}),
            "log_clear" => { self.log_clear(); ok }
            "log" => { self.log_from("ui", a["level"].as_str().unwrap_or("info"), a["event"].as_str().unwrap_or("ui"), a["data"].clone(), Value::Null); ok }
            "report" => { let k = s(a, "kind")?; if !["missed trip", "wrong place", "wrong time", "battery", "other"].contains(&k) { return Err("Pick one".into()) }
                // the words you type are kept only in the export you choose to send
                self.log("warn", "problem_reported", json!({"kind": k, "words": a["text"].as_str().map(|t| t.chars().take(500).collect::<String>())}), a["date"].as_str().and_then(time::parse)); ok }
            "pause" => { self.pause_event(a["on"] == true, self.now())?; self.boot() }
            _ => return Err(format!("unknown command {cmd}")),
        })
    }
    /// What just arrived can make photos shared, so those go out in the same round.
    fn sync_all(&mut self, wifi: bool) -> R<Value> {
        let r = self.sync(wifi)?; self.refresh()?;
        let more = r["state"] == "ok" && self.db.query_row("SELECT EXISTS(SELECT 1 FROM rec WHERE dirty=1)", [], |r| r.get::<_, bool>(0)).unwrap_or(false);
        if more { self.sync(wifi)?; } Ok(r)
    }
    fn grp(&self) -> i64 { self.db.query_row("SELECT IFNULL(MAX(grp),0)+1 FROM edit", [], |r| r.get::<_, i64>(0)).unwrap_or(1).max(1) }
    /// Tells the other phone to forget a photo that is private again.
    fn withdraw(&mut self, id: &str) -> R<()> {
        self.forget_blob(id);
        if let Some(p) = self.one::<Photo>("photo", id) { let mut h = p.clone(); h.hidden = true; h.lat = None; h.lng = None; let _ = self.send_hidden(&h); }
        Ok(())
    }
    fn send_hidden(&mut self, p: &Photo) -> R<()> {
        // a tombstone under a separate id, so the private copy here stays as it is
        self.put("gone", &p.id, &p.who, &json!({"photo": p.id}), true)
    }
    fn boot(&self) -> Value {
        let g = |k: &str, d: &str| self.get_or(k, d); let me = self.me(); let paused = |w: &str| self.all::<Value>("pause").iter().any(|p| p["who"] == w && p["b"].is_null());
        let undo = self.db.query_row("SELECT EXISTS(SELECT 1 FROM edit WHERE undone=0 AND grp>0)", [], |r| r.get::<_, bool>(0)).unwrap_or(false);
        json!({"setup": self.int("setup", 0) == 1, "theme": me, "themed": self.get("theme").is_some(), "nick": g("nick", ""), "partner": self.one::<Value>("profile", self.other()).map(|p| p["nick"].clone()), "paired": self.paired(), "relay": self.get("relay").filter(|r| r != crate::sync::RELAY).unwrap_or_default(),
            "today": time::date_str(self.today()), "currency": g("currency", ""), "ai": {"on": g("ai_on", "1") == "1", "has_key": self.secrets.contains_key("ai_key"), "model": g("ai_model", "claude-haiku-5-5"), "cap": self.int("ai_cap", 500_000), "cost": self.ai_cost()},
            "photos_wifi": g("photos_wifi", "1") == "1", "lens": g("lens", "auto"), "tiles": g("tiles", "https://tiles.openfreemap.org"), "mode": g("mode", "auto"),
            "paused": paused(&me), "partner_paused": paused(self.other()), "synced": self.int("synced", 0), "sync_error": self.get("sync_error").map(|x| x.replace("offline: ", "")), "unpaired_by": self.get("unpaired_by"), "partner_seen": self.int("partner_seen", 0),
            "places": self.places_offer(), "home": self.all::<Place>("place").iter().any(|p| p.kind == "home"), "undo": undo, "version": env!("CARGO_PKG_VERSION")})
    }
    /// Today, or the last recorded day when today is still empty.
    fn landing(&self) -> i64 {
        let t = self.today();
        let live = self.db.query_row("SELECT data FROM sum WHERE n=?", [t], |r| r.get::<_, String>(0)).optional().ok().flatten().and_then(|d| serde_json::from_str::<Summary>(&d).ok());
        if live.is_some_and(|x| !x.trips.is_empty() || x.stops.iter().any(|s| s.ptype != "home")) { return t }
        self.db.query_row("SELECT MAX(n) FROM sum WHERE data<>'null' AND n<=?", [t], |r| r.get::<_, Option<i64>>(0)).ok().flatten().filter(|m| *m < t).unwrap_or(t)
    }
    fn day_view(&mut self, n: i64) -> R<Value> {
        let h = self.history(); let (d, _) = self.compute(n, &h, &mut vec![]);
        let near = |q: &str| self.db.query_row(q, [n], |r| r.get::<_, Option<i64>>(0)).ok().flatten().map(time::date_str);
        let next = near("SELECT MIN(n) FROM sum WHERE data<>'null' AND n>?").filter(|x| *x <= time::date_str(self.today()));
        let notes = json!({"mine": self.one::<Value>("note", &format!("{}:{}", d.date, self.me())).map(|x| x["text"].clone()), "theirs": self.one::<Value>("note", &format!("{}:{}", d.date, self.other())).map(|x| x["text"].clone())});
        let empty = d.rows.is_empty();
        let edited: Vec<i64> = self.all::<Fix>("fix").iter().filter(|f| f.at >= d.from && f.at < d.to).map(|f| f.at).collect();
        Ok(json!({"text": self.text_for(&d), "empty": empty, "first": h.iter().all(|x| x.stops.is_empty() && x.trips.is_empty()), "prev": near("SELECT MAX(n) FROM sum WHERE data<>'null' AND n<?"), "next": next, "notes": notes, "edited": edited, "day": d}))
    }
    fn month(&self, m: &str) -> R<Value> {
        let first = time::parse(&format!("{m}-01")).ok_or("That is not a month")?; let (y, mo, _) = time::civil(first);
        let end = if mo == 12 { time::days_from(y + 1, 1, 1) } else { time::days_from(y, mo + 1, 1) };
        let h = self.history(); let mut days = vec![]; let photos = self.all::<Photo>("photo"); let mut kinds: Vec<(String, i64)> = vec![];
        for s in h.iter().filter(|s| s.n >= first && s.n < end) {
            let (a, b) = (time::day_start(s.n, self.tz()), time::day_start(s.n + 1, self.tz())); let p = photos.iter().filter(|p| !p.hidden && p.t >= a && p.t < b).max_by_key(|p| (p.share == "yes" || p.share == "together", p.t));
            let mut t: Vec<String> = s.stops.iter().filter(|x| !matches!(x.ptype.as_str(), "home" | "work" | "")).map(|x| x.ptype.clone()).collect(); t.sort(); t.dedup();
            for k in &t { match kinds.iter_mut().find(|x| x.0 == *k) { Some(x) => x.1 += 1, None => kinds.push((k.clone(), 1)) } }
            let mut names: Vec<&str> = s.stops.iter().filter(|x| x.ptype != "home" && !x.name.is_empty()).map(|x| x.name.as_str()).collect(); names.dedup();
            days.push(json!({"date": time::date_str(s.n), "spend": s.spend[0] + s.spend[1], "photo": p.map(|p| p.file.clone()), "photos": s.photos, "types": t, "places": names, "out": s.out, "title": self.text_for(&self.compute(s.n, &h, &mut vec![]).0)["title"]}));
        }
        kinds.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let (ty, tm, td) = time::civil(self.today()); let ago = time::days_from(ty - 1, tm, td); let last = h.iter().find(|s| s.n == ago).map(|_| json!({"date": time::date_str(ago), "title": self.text_for(&self.compute(ago, &h, &mut vec![]).0)["title"]}));
        Ok(json!({"month": m, "first_weekday": time::weekday(first), "length": end - first, "days": days, "types": kinds.into_iter().take(5).map(|k| k.0).collect::<Vec<_>>(), "last_year": last, "earliest": h.first().map(|s| time::date_str(s.n))}))
    }
    fn search(&self, q: &str) -> R<Value> {
        let q = q.trim().to_lowercase(); if q.is_empty() { return Ok(json!([])) } let h = self.history(); let mut out = vec![];
        for s in h.iter().rev() {
            let place = s.stops.iter().find(|x| x.name.to_lowercase().contains(&q) || x.ptype.contains(&q)).map(|x| x.name.clone());
            let t = self.text_for(&self.compute(s.n, &h, &mut vec![]).0); let hit = |k: &str| t[k].as_str().is_some_and(|x| x.to_lowercase().contains(&q));
            if place.is_some() || hit("title") || hit("brief") { out.push(json!({"date": time::date_str(s.n), "title": t["title"], "place": place})); if out.len() >= 30 { break } }
        }
        Ok(json!(out))
    }
}
