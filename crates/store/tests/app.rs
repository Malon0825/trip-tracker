use od_core::{samples::*, segment::Src, sim::*, time};
use od_store::{ai::*, App};
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Mutex};

fn dir(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("ourdays-test-{}-{n}", std::process::id())); let _ = std::fs::remove_dir_all(&d); d }
fn app(name: &str, who: &str, now: i64) -> App {
    let mut a = App::open(&dir(name)).unwrap(); a.clock = Some(now);
    a.set("tz", TZ).unwrap(); a.set("theme", who).unwrap(); a.set("nick", if who == "red" { "Sam" } else { "Mia" }).unwrap(); a.set("setup", 1).unwrap(); a
}
fn load(a: &mut App, i: usize) -> i64 {
    let s = sample(i, date(i)); let w = (a.me() == "pink") as usize;
    a.add_points(&a.me(), &s.pts[w], true).unwrap();
    let me = a.me(); for p in s.photos.iter().filter(|p| p.who == me) { a.api("photos_add", &json!({"photos": [{"id": p.id, "t": p.t}]})).unwrap(); }
    if a.all::<Value>("place").is_empty() && w == 0 { for p in places() { a.put("place", &p.id, "red", &p, true).unwrap(); } }
    a.touch_all().unwrap(); a.refresh().unwrap(); s.n
}
fn end(i: usize) -> i64 { time::day_start(date(i) + 1, TZ) - 3600 }
fn day(a: &mut App, n: i64) -> Value { a.api("day", &json!({"date": time::date_str(n)})).unwrap() }
fn stop<'a>(v: &'a Value, name: &str) -> &'a Value { v["day"]["rows"].as_array().unwrap().iter().find(|r| r["name"] == name && r["kind"] == "stop").unwrap_or_else(|| panic!("{name} in {:#}", v["day"]["rows"])) }

#[test] fn spending_is_exact_and_survives_edits() {
    let mut a = app("spend", "red", end(0)); let n = load(&mut a, 0); let d = time::date_str(n);
    let set = |a: &mut App, place: &str, c: i64| { let v = day(a, n); let r = stop(&v, place).clone(); a.api("spend", &json!({"date": d, "row": r["id"], "at": r["at"], "cents": c})).unwrap() };
    set(&mut a, "Riverside Mall", 10); set(&mut a, "Home", 20); set(&mut a, "Riverside Mall", 1_999_999_999); let v = day(&mut a, n);
    assert_eq!(v["day"]["spend"], json!([2_000_000_019i64, 0])); assert_eq!(stop(&v, "Riverside Mall")["spend"][0], 1_999_999_999i64);
    let u = set(&mut a, "Riverside Mall", 0); assert_eq!(day(&mut a, n)["day"]["spend"][0], 20);
    a.api("undo", &json!({"id": u["undo"]})).unwrap(); assert_eq!(day(&mut a, n)["day"]["spend"][0], 2_000_000_019i64);
    // moving the stop's time keeps its amount
    let r = stop(&day(&mut a, n), "Riverside Mall").clone();
    a.api("fix", &json!({"at": r["at"], "who": r["who"], "arrive": r["t"].as_i64().unwrap() + 600})).unwrap();
    let v = day(&mut a, n); assert_eq!(stop(&v, "Riverside Mall")["spend"][0], 1_999_999_999i64); assert_eq!(stop(&v, "Riverside Mall")["t"], r["t"].as_i64().unwrap() + 600);
    assert!(a.api("spend", &json!({"date": d, "row": "x", "at": 1, "cents": -5})).is_err());
}
#[test] fn edits_undo_and_delete() {
    let mut a = app("edit", "red", end(3)); let n = load(&mut a, 3); let d = time::date_str(n);
    assert_eq!(day(&mut a, n)["text"]["by"], "template");
    let u = a.api("text", &json!({"date": d, "title": "Ours", "brief": "A good one."})).unwrap(); assert_eq!(day(&mut a, n)["text"]["title"], "Ours");
    a.api("undo", &json!({"id": u["undo"]})).unwrap(); assert_eq!(day(&mut a, n)["text"]["by"], "template");
    let r = stop(&day(&mut a, n), "Noodle House").clone();
    let u = a.api("place", &json!({"date": d, "lat": r["lat"], "lng": r["lng"], "name": "Soup Place", "type": "cafe"})).unwrap(); stop(&day(&mut a, n), "Soup Place");
    a.api("undo", &u).unwrap_or_default(); a.api("undo", &json!({"id": u["undo"]})).ok(); stop(&day(&mut a, n), "Noodle House");
    a.api("fix", &json!({"at": r["at"], "who": "both", "hide": true})).unwrap(); assert!(!day(&mut a, n)["day"]["rows"].to_string().contains("Noodle House"));
    a.api("note", &json!({"date": d, "text": "hello"})).unwrap(); assert_eq!(day(&mut a, n)["notes"]["mine"], "hello");
    a.api("delete_day", &json!({"date": d})).unwrap(); let v = day(&mut a, n); assert_eq!(v["empty"], true, "{v:#}"); assert_eq!(v["notes"]["mine"], Value::Null);
}
#[test] fn home_is_found_and_question_asked_once() {
    let mut a = app("home", "red", end(6)); let s = sample(6, date(6)); a.add_points("red", &s.pts[0], true).unwrap(); a.refresh().unwrap(); a.refresh().unwrap();
    let v = day(&mut a, s.n); assert!(v["day"]["rows"].to_string().contains("\"type\":\"home\""), "{:#}", v["day"]["rows"]);
    let q = v["day"]["question"].as_str().unwrap().to_string(); let r = v["day"]["rows"].as_array().unwrap().iter().find(|r| r["id"] == q.as_str()).unwrap().clone();
    a.api("place", &json!({"date": time::date_str(s.n), "asked": true, "lat": r["lat"], "lng": r["lng"], "name": "Olive Park", "type": "park"})).unwrap();
    let v = day(&mut a, s.n); assert!(v["day"]["question"].is_null()); stop(&v, "Olive Park");
}
#[test] fn backup_wipe_restore() {
    let mut a = app("bk1", "red", end(0)); let n = load(&mut a, 0); a.secret("ai_key", Some("sk-test-ai".into()));
    std::fs::write(a.dir.join("photos/red-a1.jpg"), b"jpegdata").unwrap(); let want = day(&mut a, n);
    let f = a.api("backup", &json!({"password": "correct horse"})).unwrap()["file"].as_str().unwrap().to_string();
    let raw = std::fs::read(&f).unwrap(); assert!(!raw.windows(7).any(|w| w == b"Riversi")); assert!(!raw.windows(6).any(|w| w == b"SQLite"));
    let mut b = App::open(&dir("bk2")).unwrap(); b.clock = a.clock;
    assert!(b.api("restore", &json!({"file": f, "password": "wrong password"})).unwrap_err().contains("password"));
    b.api("restore", &json!({"file": f, "password": "correct horse"})).unwrap();
    assert_eq!(day(&mut b, n), want); assert_eq!(std::fs::read(b.dir.join("photos/red-a1.jpg")).unwrap(), b"jpegdata"); assert!(!b.secrets.contains_key("ai_key"));
    let z = b.api("export_all", &json!({})).unwrap()["file"].as_str().unwrap().to_string(); assert!(std::fs::metadata(z).unwrap().len() > 500);
}
fn unzip(f: &str) -> String { let mut z = zip::ZipArchive::new(std::fs::File::open(f).unwrap()).unwrap(); let mut o = String::new(); for i in 0..z.len() { use std::io::Read; let mut e = z.by_index(i).unwrap(); o += &format!("\n== {}\n", e.name()); let mut b = vec![]; e.read_to_end(&mut b).unwrap(); o += &String::from_utf8_lossy(&b); } o }
#[test] fn log_export_is_private() {
    let mut a = app("log", "red", end(3)); a.secret("ai_key", Some("sk-SECRETKEY".into())); a.secret("sync_key", Some("SYNCSECRET".into())); let n = load(&mut a, 3); let d = time::date_str(n);
    let r = stop(&day(&mut a, n), "Noodle House").clone();
    a.api("note", &json!({"date": d, "text": "PRIVATENOTE"})).unwrap(); a.api("spend", &json!({"date": d, "row": r["id"], "at": r["at"], "cents": 7654321})).unwrap();
    a.api("place", &json!({"date": d, "lat": r["lat"], "lng": r["lng"], "name": "SECRETPLACE"})).unwrap(); a.api("text", &json!({"date": d, "title": "MYTITLE", "brief": "MYBRIEF"})).unwrap();
    a.api("log", &json!({"event": "x", "data": {"key": "sk-SECRETKEY", "lat": 10.018, "deep": [{"lng": 20.042, "note": "PRIVATENOTE"}]}})).unwrap();
    { use std::io::Write; let f = std::fs::read_dir(a.dir.join("logs")).unwrap().next().unwrap().unwrap().path(); std::fs::OpenOptions::new().append(true).open(f).unwrap().write_all(b"{\"time\":1,\"data\":{\"lat\":10.0").unwrap(); }
    for routes in [false, true] {
        let f = a.api("log_export", &json!({"routes": routes, "device": {"model": "Test", "ai_key": "zz"}})).unwrap()["file"].as_str().unwrap().to_string(); let t = unzip(&f);
        for bad in ["SECRETKEY", "SYNCSECRET", "PRIVATENOTE", "7654321", "76543", "MYTITLE", "MYBRIEF", "JFIF", "Sam"] { assert!(!t.contains(bad), "routes={routes} has {bad}"); }
        assert_eq!(t.contains("SECRETPLACE"), routes); assert_eq!(t.contains("points.jsonl\n"), routes); assert!(t.contains("\"correction\"")); assert!(t.contains("\"rule\":\"stop\"")); assert!(t.contains("== device.json")); assert!(t.contains("== README.txt"));
        if !routes { for bad in ["\"lat\"", "\"lng\"", "10.0", "20.0", "Noodle", "Riverside", "Brightwater"] { assert!(!t.replace("10.0.", "").contains(bad), "without locations has {bad}"); } }
    }
}

struct Fake(Mutex<Vec<Result<Reply, Fail>>>);
impl DayWriter for Fake { fn model(&self) -> &str { "fake" } fn write(&self, _: &Value, _: Option<&str>) -> Result<Reply, Fail> { self.0.lock().unwrap().remove(0) } }
fn rep(t: &str, b: &str) -> Result<Reply, Fail> { Ok(Reply { text: od_core::facts::Text { title: t.into(), brief: b.into(), facts_used: vec!["p1".into()] }, tokens_in: 2000, tokens_out: 1000 }) }
#[test] fn fake_ai_replies() {
    let good = || rep("Mall and noodles", "After Riverside Mall, you both went to Noodle House.");
    let bad = || rep("Late", "Sam picked Mia up at 3:12."); let place = || rep("Lake", "You both went to Mirror Lake.");
    let cases: Vec<(&str, Vec<Result<Reply, Fail>>, bool)> = vec![
        ("good", vec![good()], true), ("wrong time twice", vec![bad(), bad()], false), ("wrong time then good", vec![bad(), good()], true), ("wrong place", vec![place(), place()], false),
        ("broken json", vec![Err(Fail::Bad("json".into(), 10, 10)), Err(Fail::Bad("json".into(), 10, 10))], false), ("refusal", vec![Err(Fail::Stop("refused".into(), 10, 0))], false), ("timeout", vec![Err(Fail::Stop("offline: timeout".into(), 0, 0))], false)];
    for (i, (name, r, want)) in cases.into_iter().enumerate() {
        let mut a = app(&format!("ai{i}"), "red", end(3)); let n = load(&mut a, 3); let mut p = app(&format!("aip{i}"), "pink", end(3)); load(&mut p, 3); a.add_points("pink", &p.points("pink", 0, i64::MAX), false).unwrap(); a.set("partner_seen", end(3)).unwrap(); a.refresh().unwrap();
        a.put("profile", "pink", "pink", &json!({"nick": "Mia"}), false).unwrap();
        let (d, _) = a.compute(n, &a.history(), &mut vec![]); let got = a.write_day(&d, &Fake(Mutex::new(r))).unwrap();
        assert_eq!(got, want, "{name}"); let v = day(&mut a, n); assert_eq!(v["text"]["by"], if want { "ai" } else { "template" }, "{name}"); assert!(!v["text"]["title"].as_str().unwrap().is_empty());
        if want { assert!(a.ai_cost() > 0); // your own words are never replaced
            a.api("text", &json!({"date": time::date_str(n), "title": "Mine", "brief": "Mine."})).unwrap(); assert!(!a.write_day(&d, &Fake(Mutex::new(vec![good()]))).unwrap()); }
    }
    let mut a = app("aicap", "red", end(3)); let n = load(&mut a, 3); a.set("ai_cap", 100).unwrap(); let k = format!("ai_cost:{}", &time::date_str(a.today())[..7]); a.set(&k, 100).unwrap();
    let (d, _) = a.compute(n, &[], &mut vec![]); assert!(!a.write_day(&d, &Fake(Mutex::new(vec![]))).unwrap(), "cap reached means no call");
}
#[test] fn claude_request_over_http() {
    use std::io::{Read, Write}; let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap(); let port = l.local_addr().unwrap().port();
    let h = std::thread::spawn(move || { let mut seen = String::new(); for body in [r#"{"stop_reason":"end_turn","usage":{"input_tokens":5,"output_tokens":6},"content":[{"type":"thinking","thinking":""},{"type":"text","text":"{\"title\":\"T\",\"brief\":\"B.\",\"facts_used\":[\"p1\"]}"}]}"#, r#"{"stop_reason":"refusal","usage":{"input_tokens":5,"output_tokens":0},"content":[]}"#] { let (mut s, _) = l.accept().unwrap(); let mut b = vec![0u8; 65536]; let mut t = String::new(); loop { let n = s.read(&mut b).unwrap(); t += &String::from_utf8_lossy(&b[..n]); if n == 0 || (t.contains("\r\n\r\n") && t.trim_end().ends_with('}')) || t.ends_with("\r\n0\r\n\r\n") { break } } seen = t; write!(s, "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len()).unwrap(); } seen });
    let w = ClaudeWriter { key: "k".into(), model: "claude-haiku-5-5".into(), base: format!("http://127.0.0.1:{port}") };
    let r = w.write(&json!({"a": 1}), None).ok().unwrap(); assert_eq!((r.text.title.as_str(), r.tokens_out), ("T", 6));
    assert!(matches!(w.write(&json!({}), Some("x")), Err(Fail::Stop(s, 5, 0)) if s == "refused"));
    let seen: String = h.join().unwrap().split_whitespace().collect(); assert!(!seen.is_empty()); assert!(seen.contains("json_schema") && seen.contains("\"effort\":\"low\"") && !seen.contains("temperature"), "{seen}");
}
#[test] fn relay_address_rules() {
    use od_store::sync::check_url as c;
    for ok in ["https://a.example.workers.dev", "http://192.168.1.5:8787", "http://10.0.2.2:8787/", "http://172.20.1.1", "http://localhost:1"] { assert!(c(ok).is_ok(), "{ok}"); }
    for bad in ["http://example.com", "http://192.168.1.5.evil.com", "http://172.40.1.1", "ftp://x", "", "https://", "http://10.0.0.1@evil.com", "http://10.evil.com"] { assert!(c(bad).is_err(), "{bad}"); }
}
#[test] fn recorder_import_and_pause() {
    let mut a = app("imp", "red", end(0)); let s = sample(0, date(0));
    use std::io::Write; let dir = a.dir.join("rec"); std::fs::create_dir_all(&dir).unwrap(); let file = dir.join("100.csv"); let half = s.pts[0].len() / 2;
    let write = |t: &str| std::fs::OpenOptions::new().create(true).append(true).open(&file).unwrap().write_all(t.as_bytes()).unwrap();
    let line = |p: &od_core::segment::Pt| format!("p,{},{},{},{},{},{},{}\n", p.t, p.lat, p.lng, p.acc, p.spd, match p.src { Src::Still => "still", Src::Wake => "wake", _ => "gps" }, p.tz);
    for p in &s.pts[0][..half] { write(&line(p)); } let next = line(&s.pts[0][half]); write(&next[..12]); // a line cut in the middle of being written
    assert_eq!(a.api("prepare", &json!({"tz": TZ})).unwrap()["points"], half);
    write(&next[12..]); for p in &s.pts[0][half + 1..] { write(&line(p)); } write(&format!("e,{},pause\nrubbish,1\n", end(0) - 60));
    assert_eq!(a.api("prepare", &json!({})).unwrap()["points"], s.pts[0].len() - half); assert_eq!(a.api("boot", &json!({})).unwrap()["paused"], true);
    // resumed and read again: the old pause line must not come back
    a.api("pause", &json!({"on": false})).unwrap(); assert_eq!(a.api("prepare", &json!({})).unwrap()["points"], 0); assert_eq!(a.api("state", &json!({})).unwrap()["paused"], false); assert!(file.exists());
    // an old, fully read file is cleared away
    std::fs::File::options().write(true).open(&file).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(3600)).unwrap(); a.api("prepare", &json!({})).unwrap(); assert!(!file.exists());
}
#[test] fn places_from_openstreetmap_reply() {
    let mut a = app("osm", "red", end(3)); load(&mut a, 3); for p in places().iter().skip(1) { a.del("place", &p.id).unwrap(); }
    a.places_save(&json!({"elements": [{"type": "node", "id": 1, "lat": NOODLES.0, "lon": NOODLES.1, "tags": {"name": "Real Noodles", "amenity": "restaurant"}}, {"type": "way", "id": 2, "center": {"lat": MALL.0, "lon": MALL.1}, "tags": {"name": "Big Mall", "shop": "mall"}}, {"type": "node", "id": 3, "lat": 1, "lon": 1, "tags": {"name": "Bench", "amenity": "bench"}}]})).unwrap();
    a.refresh().unwrap(); let v = day(&mut a, date(3)); stop(&v, "Real Noodles"); stop(&v, "Big Mall");
    assert_eq!(od_store::places::rounded((10.0213, 20.0391)), (10.0, 20.05));
}

/// Needs the local relay: RELAY=http://127.0.0.1:8787 cargo test -p od-store -- --ignored
#[test] #[ignore] fn two_phones_through_the_relay() {
    let relay = std::env::var("RELAY").expect("RELAY"); let now = end(0);
    let mut a = app("syncA", "red", now); let mut b = app("syncB", "red", now); b.set("nick", "Mia").unwrap(); // both picked red at first
    let code = a.api("pair_create", &json!({"relay": relay})).unwrap(); let c = code["code"].as_str().unwrap();
    assert!(b.api("pair_join", &json!({"code": "nonsense"})).is_err());
    assert_eq!(b.api("pair_join", &json!({"code": c})).unwrap()["theme"], "pink"); let n = load(&mut a, 0); load(&mut b, 0);
    let s = |x: &mut App| { let r = x.api("sync", &json!({"wifi": true})).unwrap(); assert_eq!(r["state"], "ok", "{r}"); };
    std::fs::write(a.dir.join("photos/red-a1.jpg"), b"picture bytes").unwrap();
    s(&mut a); s(&mut b); s(&mut a); s(&mut b);
    let (va, vb) = (day(&mut a, n), day(&mut b, n)); for (k, x) in va["day"].as_object().unwrap() { if k != "rows" { assert_eq!(x, &vb["day"][k], "{k}"); } }
    for (x, y) in va["day"]["rows"].as_array().unwrap().iter().zip(vb["day"]["rows"].as_array().unwrap()) { for (k, v) in x.as_object().unwrap() { if k != "photos" { assert_eq!(v, &y[k], "{k}"); } } } assert_eq!(va["day"]["rows"].as_array().unwrap().len(), vb["day"]["rows"].as_array().unwrap().len());
    assert!(va["day"]["rows"].to_string().contains("\"pickup\"")); assert_eq!(stop(&vb, "Riverside Mall")["photos"].as_array().unwrap().len(), 1); assert_eq!(std::fs::read(b.dir.join("photos/red-a1.jpg")).unwrap(), b"picture bytes");
    // both type an amount, one phone is offline for three days, both edit the title, and one clock is wrong
    let r = stop(&va, "Riverside Mall").clone(); let d = time::date_str(n);
    a.api("spend", &json!({"date": d, "row": r["id"], "at": r["at"], "cents": 62050})).unwrap(); b.clock = Some(now - 5 * 86400); b.api("spend", &json!({"date": d, "row": r["id"], "at": r["at"], "cents": 24000})).unwrap(); b.clock = Some(now);
    a.api("text", &json!({"date": d, "title": "From A", "brief": "x"})).unwrap(); b.clock = Some(now + 3 * 86400); b.api("text", &json!({"date": d, "title": "From B", "brief": "y"})).unwrap();
    s(&mut a); s(&mut b); s(&mut a); s(&mut a);
    for x in [&mut a, &mut b] { let v = day(x, n); assert_eq!(v["day"]["spend"], json!([62050, 24000])); assert_eq!(v["text"]["title"], "From B"); }
    // a photo made private again disappears from the other phone
    a.api("photo", &json!({"id": "red-a1", "share": false})).unwrap(); s(&mut a); s(&mut b); assert_eq!(stop(&day(&mut b, n), "Riverside Mall")["photos"].as_array().unwrap().len(), 0); assert!(!b.dir.join("photos/red-a1.jpg").exists());
    // pause is seen by the other phone, solo photos are not
    a.api("photos_add", &json!({"photos": [{"id": "gift", "t": time::day_start(n, TZ) + 8 * 3600}]})).unwrap(); a.api("pause", &json!({"on": true})).unwrap(); s(&mut a); s(&mut b);
    assert_eq!(b.api("state", &json!({})).unwrap()["partner_paused"], true); assert!(!day(&mut b, n).to_string().contains("gift")); a.api("pause", &json!({"on": false})).unwrap();
    // a lost phone comes back from the recovery code
    s(&mut a); let rec = a.api("pair_code", &json!({})).unwrap()["recovery"].as_str().unwrap().to_string(); let mut z = App::open(&dir("syncZ")).unwrap(); z.clock = Some(now + 3 * 86400); z.set("tz", TZ).unwrap();
    assert_eq!(z.api("pair_join", &json!({"code": rec})).unwrap()["theme"], "red"); assert_eq!(day(&mut z, n)["day"]["spend"], json!([62050, 24000])); stop(&day(&mut z, n), "Riverside Mall");
    // deleting a day removes it on both
    b.api("delete_day", &json!({"date": d})).unwrap(); s(&mut b); s(&mut a); assert_eq!(day(&mut a, n)["empty"], true, "{:#}", day(&mut a, n)["day"]["rows"]);
    b.api("unpair", &json!({})).unwrap(); assert_eq!(a.api("sync", &json!({})).unwrap()["state"], "unpaired"); assert_eq!(a.api("state", &json!({})).unwrap()["paired"], false);
    assert!(App::open(&dir("syncQ")).unwrap().api("pair_join", &json!({"code": c})).unwrap_err().contains("ended"));
}

#[test] fn still_marker_wins_over_a_fix_in_the_same_second() {
    let a = app("still", "red", end(0)); let s = sample(0, date(0)); let p = s.pts[0].iter().find(|p| p.src == Src::Gps).unwrap().clone();
    a.add_points("red", &[p.clone(), od_core::segment::Pt { src: Src::Still, ..p.clone() }], false).unwrap();
    assert_eq!(a.points("red", p.t, p.t + 1)[0].src, Src::Still);
    a.add_points("red", &[p.clone()], false).unwrap(); assert_eq!(a.points("red", p.t, p.t + 1)[0].src, Src::Still);
}
#[test] fn a_second_correction_replaces_the_first() {
    let mut a = app("fix2", "red", end(0)); let n = load(&mut a, 0); let r = stop(&day(&mut a, n), "Riverside Mall").clone();
    let fix = |a: &mut App, r: &Value, x: Value| { let mut q = json!({"at": r["at"], "who": r["who"], "fix": r["fix"]}); for (k, v) in x.as_object().unwrap() { q[k] = v.clone(); } a.api("fix", &q).unwrap() };
    fix(&mut a, &r, json!({"leave": r["end"].as_i64().unwrap() + 7200})); let r2 = stop(&day(&mut a, n), "Riverside Mall").clone(); assert_ne!(r2["at"], 0);
    let u = fix(&mut a, &r2, json!({"leave": r["end"].as_i64().unwrap() + 600})); let v = day(&mut a, n); let r3 = stop(&v, "Riverside Mall").clone();
    assert_eq!(r3["end"], r["end"].as_i64().unwrap() + 600); assert_eq!(a.all::<Value>("fix").len(), 1);
    fix(&mut a, &r3, json!({"hide": true})); assert!(!day(&mut a, n)["day"]["rows"].as_array().unwrap().iter().any(|x| x["name"] == "Riverside Mall" && x["id"] == r3["id"]));
    let _ = u;
}
#[test] fn undoing_a_share_takes_the_photo_back() {
    let mut a = app("unshare", "red", end(0)); let n = load(&mut a, 0); a.api("photos_add", &json!({"photos": [{"id": "z9", "t": time::day_start(n, TZ) + 3600 * 5, "file": "pink-z9.jpg"}]})).unwrap();
    assert!(!a.dir.join("photos/red-z9.jpg").exists());
    std::fs::write(a.dir.join("photos/pink-z8.jpg"), b"x").unwrap(); a.api("photos_add", &json!({"photos": [{"id": "z8", "t": time::day_start(n, TZ) + 3600 * 5, "file": "pink-z8.jpg"}]})).unwrap(); assert!(a.dir.join("photos/red-z8.jpg").exists());
    let u = a.api("photo", &json!({"id": "red-z8", "share": true})).unwrap(); a.set("up:red-z8", 1).unwrap();
    a.api("undo", &json!({"id": u["undo"]})).unwrap();
    assert!(a.raw("gone", "red-z8").is_some()); assert!(a.get("drop:red-z8").is_some() && a.get("up:red-z8").is_none()); assert_eq!(a.one::<Value>("photo", "red-z8").unwrap()["share"], "auto");
    // deleting the day also queues the relay's copy for deletion
    a.set("up:red-z8", 1).unwrap(); a.unset("drop:red-z8").unwrap(); a.api("delete_day", &json!({"date": time::date_str(n)})).unwrap(); assert!(a.get("drop:red-z8").is_some());
}
#[test] fn big_backup_in_pieces_and_damage_is_noticed() {
    let mut a = app("big1", "red", end(0)); let n = load(&mut a, 0); let big: Vec<u8> = { let mut x = 1u32; (0..5_300_000).map(|_| { x = x.wrapping_mul(1664525).wrapping_add(1013904223); (x >> 24) as u8 }).collect() };
    std::fs::write(a.dir.join("photos/red-big.jpg"), &big).unwrap(); let f = a.api("backup", &json!({"password": "correct horse"})).unwrap()["file"].as_str().unwrap().to_string();
    assert!(!a.dir.join("export/backup.tmp").exists()); let raw = std::fs::read(&f).unwrap(); assert!(raw.len() > 5_300_000); let want = day(&mut a, n);
    let mut b = App::open(&dir("big2")).unwrap(); b.clock = a.clock; let bad = b.dir.join("bad.odb");
    let mut flip = raw.clone(); let m = flip.len() / 2; flip[m] ^= 1;
    for d in [&raw[..raw.len() - 1000], &raw[..24 + (4 + (1 << 20) + 40)], &flip[..], b"hello"] { std::fs::write(&bad, d).unwrap(); assert!(b.api("restore", &json!({"file": bad.to_string_lossy(), "password": "correct horse"})).is_err()); }
    assert!(!b.dir.join("export/restore.zip").exists());
    b.api("restore", &json!({"file": f, "password": "correct horse"})).unwrap(); assert_eq!(std::fs::read(b.dir.join("photos/red-big.jpg")).unwrap(), big); assert_eq!(day(&mut b, n), want);
}
/// The screen and the background job each have their own connection.
#[test] fn two_connections_share_one_diary() {
    let mut a = app("two", "red", end(0)); let mut b = App::open(&a.dir.clone()).unwrap(); b.clock = a.clock; let s = sample(0, date(0)); let d = a.dir.join("rec"); std::fs::create_dir_all(&d).unwrap();
    let t: String = s.pts[0].iter().map(|p| format!("p,{},{},{},{},{},{},{}\n", p.t, p.lat, p.lng, p.acc, p.spd, match p.src { Src::Still => "still", Src::Wake => "wake", _ => "gps" }, p.tz)).collect(); std::fs::write(d.join("1.csv"), t).unwrap();
    let h = std::thread::spawn(move || { for _ in 0..10 { b.api("prepare", &json!({"tz": TZ})).unwrap(); } b }); for _ in 0..10 { a.api("boot", &json!({"tz": TZ})).unwrap(); } let mut b = h.join().unwrap();
    assert_eq!(a.points("red", 0, i64::MAX).len(), s.pts[0].len()); let (x, y) = (day(&mut a, s.n), day(&mut b, s.n)); assert_eq!(x["day"]["rows"], y["day"]["rows"]); assert!(x["day"]["rows"].as_array().unwrap().len() > 2);
}
