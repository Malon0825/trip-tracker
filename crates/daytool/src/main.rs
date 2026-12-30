//! Development tool: replays days, runs the AI on samples, reads exported logs, serves the screens on the PC.
use od_core::{day::*, facts, samples, segment::*, time};
use od_store::{ai, App};
use serde_json::{json, Value};
use std::{io::Read, path::Path};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let g = |i: usize| a.get(i).map(String::as_str).unwrap_or("");
    let r = match g(0) { "replay" => replay(), "ai" => run_ai(if g(1).is_empty() { "lfm3:1.7b" } else { g(1) }), "import-log" => import_log(Path::new(g(1))), "serve" => serve(g(1), g(2), g(3)), "gpx" => { gpx(g(1)); Ok(()) }
        _ => Err("daytool replay | ai [model] | import-log <zip> | serve <folder> <red|pink> <port> | gpx <sample>".into()) };
    if let Err(e) = r { eprintln!("{e}"); std::process::exit(1) }
}
fn show(d: &Day) { for r in &d.rows { println!("  {} {:<7} {:<5} {:<20} {:>4} min  {}", time::hm(r.t, r.tz), r.kind, r.who, if r.name.is_empty() { "(new place)" } else { &r.name }, r.minutes, r.leg.as_ref().map(|l| format!("{} min, {:.1} km{}", l.minutes, l.m / 1000.0, if l.est { ", part estimated" } else { "" })).unwrap_or_default()); } }
fn extra() -> facts::Extra { facts::Extra { nicks: samples::NICKS.map(String::from), paired: true, ..Default::default() } }

fn replay() -> Result<(), String> {
    let mut hist = vec![];
    for i in 0..12 { let s = samples::sample(i, samples::date(i)); let (d, x, _) = samples::run(&s, &hist); let t = facts::template(&facts::build(&d, &hist, &extra())); println!("\n{} {} | {}\n  {}", d.date, s.name, t.title, t.brief); show(&d); hist.push(x); }
    Ok(())
}
fn run_ai(model: &str) -> Result<(), String> {
    let w = ai::OllamaWriter { model: model.into(), base: "http://127.0.0.1:11434".into() }; let (mut hist, mut ok, mut out) = (vec![], 0, vec![]);
    for i in 0..12 {
        let s = samples::sample(i, samples::date(i)); let (d, x, _) = samples::run(&s, &hist); let mut e = extra(); e.special = s.special.clone(); let f = facts::build(&d, &hist, &e);
        let t = std::time::Instant::now(); let others: Vec<String> = samples::places().into_iter().filter(|p| !d.rows.iter().any(|r| r.name == p.name)).map(|p| p.name).collect(); let o = ai::attempt(&w, &f, &others); let tp = facts::template(&f);
        let good = o.text.is_some(); ok += good as i32; let shown = o.text.clone().unwrap_or(tp);
        println!("{:<16} {} {:>5.1}s  {} | {}{}", s.name, if good { "AI      " } else { "template" }, t.elapsed().as_secs_f32(), shown.title, shown.brief, if o.why.is_empty() { String::new() } else { format!("   [rejected: {}]", o.why.join("; ")) });
        out.push(json!({"day": s.name, "ai": good, "shown": shown, "rejected": o.why, "tokens_in": o.tokens_in, "tokens_out": o.tokens_out})); hist.push(x);
    }
    println!("{ok} of 12 passed the checks; the rest show the template"); std::fs::create_dir_all("test-out").ok(); std::fs::write("test-out/ai.json", serde_json::to_string_pretty(&out).unwrap()).map_err(|e| e.to_string())
}
fn import_log(f: &Path) -> Result<(), String> {
    let e = |x: &dyn std::fmt::Display| x.to_string();
    let mut z = zip::ZipArchive::new(std::fs::File::open(f).map_err(|x| e(&x))?).map_err(|x| e(&x))?; let names: Vec<String> = z.file_names().map(String::from).collect();
    let mut read = |n: &str| -> String { let mut s = String::new(); if let Ok(mut f) = z.by_name(n) { let _ = f.read_to_string(&mut s); } s };
    let dev: Value = serde_json::from_str(&read("device.json")).map_err(|x| e(&x))?; println!("{dev:#}");
    let mut count: std::collections::BTreeMap<String, i64> = Default::default(); let mut notable = vec![]; let mut lines = 0;
    let mut logs: Vec<&String> = names.iter().filter(|n| n.starts_with("log/")).collect(); logs.sort();
    for n in logs { for l in read(n).lines() { let Ok(v) = serde_json::from_str::<Value>(l) else { continue }; lines += 1; let ev = v["event"].as_str().unwrap_or("?").to_string(); *count.entry(format!("{} {ev}", v["source"].as_str().unwrap_or("-"))).or_default() += 1;
        if matches!(ev.as_str(), "correction" | "problem_reported" | "start_refused" | "last_exit" | "crash" | "wake" | "still" | "service_start" | "service_stop" | "gap_start" | "phone_location_off" | "battery_use") { notable.push(format!("{} {ev} {}", time::hm(v["time"].as_i64().unwrap_or(0) / 1000, dev["tz"].as_i64().unwrap_or(0) as i32), v["data"])); } } }
    println!("\n{lines} log lines"); for (k, v) in &count { println!("  {v:>5}  {k}"); } println!("\nWhat happened:"); for n in notable.iter().rev().take(80).rev() { println!("  {n}"); }
    if dev["routes"] != true { println!("\nNo routes in this export, so days can't be replayed."); return Ok(()) }
    let pts = od_store::logs::read_points(&read("points.jsonl")); let places: Vec<Place> = serde_json::from_str(&read("places.json")).unwrap_or_default(); let days: Vec<Value> = serde_json::from_str(&read("days.json")).unwrap_or_default();
    let me = (dev["me"] == "pink") as usize; let tz = dev["tz"].as_i64().unwrap_or(0) as i32; println!("\n{} points, {} days", pts.len(), days.len()); let mut diff = 0;
    for d in &days {
        let n = d["n"].as_i64().unwrap_or(0); let now = pts.last().map_or(0, |p| p.t); let mut log = vec![]; let mut segs = [vec![], vec![]]; let p: Vec<Pt> = pts.iter().copied().filter(|p| p.t >= time::day_start(n, tz) - time::DAY && p.t < time::day_start(n + 1, tz) + time::DAY).collect(); segs[me] = segment(&p, now, &mut log);
        let (x, _) = build(Input { n, tz, now: now.max(time::day_start(n, tz) + 1), segs, places: &places, osm: &[], fixes: &[], spend: &[], photos: &[], history: &[], asked: true, paused: [vec![], vec![]] }, &mut log);
        let old = d["rows"].as_array().cloned().unwrap_or_default(); let app: Vec<&Value> = old.iter().filter(|r| r["kind"] != "pickup").collect();
        println!("\n{}  the app showed {} stops, these rules give {}", d["date"].as_str().unwrap_or(""), app.len(), x.rows.len()); show(&x);
        for r in &app { let t = r["t"].as_i64().unwrap_or(0); if !x.rows.iter().any(|q| (q.t - t).abs() <= 120) { diff += 1; println!("  differs: the app had {} at {}", r["place"].as_str().unwrap_or("a stop"), time::hm(t, tz)); } }
    }
    println!("\n{diff} differences"); Ok(())
}
/// Points of a sample as "seconds lat lng", for feeding the emulator.
fn gpx(i: &str) { let i: usize = i.parse().unwrap_or(0); for p in &samples::sample(i.min(11), samples::date(i.min(11))).pts[0] { println!("{} {:.6} {:.6} {:?}", p.t, p.lat, p.lng, p.src); } }

/// The real core behind the real screens, on the PC. An empty folder name or a new folder starts with sample days.
fn serve(dir: &str, who: &str, port: &str) -> Result<(), String> {
    let new = !Path::new(dir).join("days.db").exists(); let mut a = App::open(Path::new(dir))?;
    let last = samples::date(11); a.clock = Some(time::day_start(last, samples::TZ) + 18 * 3600 + 30 * 60 + 3600);
    if new && who != "empty" {
        a.set("tz", samples::TZ)?; a.set("theme", who)?; a.set("setup", 1)?; a.set("nick", if who == "red" { "Sam" } else { "Mia" })?; a.set("currency", "PHP")?;
        a.put("profile", if who == "red" { "pink" } else { "red" }, "x", &json!({"nick": if who == "red" { "Mia" } else { "Sam" }}), false)?; a.set("partner_seen", last * 86400 + 86400)?;
        for p in samples::places().iter().filter(|p| p.id != "park") { a.put("place", &p.id, "red", p, false)?; }
        a.db.execute("INSERT INTO osm VALUES('n1','Hill Garden','park',10.03,20.01),('n2','Olive Park','park',10.008,20.012),('n3','Olive Cafe','cafe',10.0082,20.0121)", []).map_err(|e| e.to_string())?;
        let mut days: Vec<(usize, i64)> = (0..12).map(|i| (i, samples::date(i))).collect(); for k in 1..=24 { let n = samples::date(0) - k; days.push((if time::weekday(n) < 5 { [0, 2, 0, 1, 3][k as usize % 5] } else { [7, 6, 5][k as usize % 3] }, n)); }
        for (i, n) in days { let s = samples::sample(i, n); for w in 0..2 { a.add_points(WHO[w], &s.pts[w], false)?; }
            for (j, x) in s.spend.iter().enumerate() { let id = format!("{n}-{j}"); a.put("spend", &id, &x.who, &Spend { id: id.clone(), cents: x.cents + (n % 7) * 1550, ..x.clone() }, false)?; }
            for p in &s.photos { let id = format!("{}-{n}{}", p.who, p.id); a.put("photo", &id, &p.who, &Photo { id: id.clone(), file: format!("{}.svg", ["noodles", "river", "mall"][(n % 3) as usize]), ..p.clone() }, false)?; } }
        a.set("photos_wifi", 1)?; a.refresh()?;
    } else if new { a.set("tz", samples::TZ)?; }
    let s = tiny_http::Server::http(format!("127.0.0.1:{port}")).map_err(|e| e.to_string())?; println!("ready on {port}");
    for mut r in s.incoming_requests() {
        let url = r.url().to_string();
        if let Some(f) = url.strip_prefix("/photos/") { let p = Path::new("app/samples").join(Path::new(f).file_name().unwrap_or_default()); let b = std::fs::read(p).unwrap_or_default(); let _ = r.respond(tiny_http::Response::from_data(b).with_header("content-type: image/svg+xml".parse::<tiny_http::Header>().unwrap())); continue }
        let mut b = String::new(); let _ = r.as_reader().read_to_string(&mut b); let v: Value = serde_json::from_str(&b).unwrap_or(Value::Null);
        let x = match a.api(v["cmd"].as_str().unwrap_or(""), &v["args"]) { Ok(o) => json!({"ok": o}), Err(e) => json!({"error": e}) };
        let _ = r.respond(tiny_http::Response::from_string(x.to_string()).with_header("content-type: application/json".parse::<tiny_http::Header>().unwrap()));
    }
    Ok(())
}
