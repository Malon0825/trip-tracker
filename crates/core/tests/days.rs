use od_core::{day::*, facts, samples::*, segment::*, sim::*, time};

fn rows(d: &Day) -> Vec<String> { d.rows.iter().map(|r| format!("{} {} {}", r.kind, r.who, if r.name.is_empty() { "?" } else { &r.name })).collect() }
fn pick(d: &Day) -> &Together { d.together.iter().find(|t| t.pickup.is_some()).expect("pickup") }
fn near(a: i64, b: i64, tol: i64) -> bool { (a - b).abs() <= tol }
fn go(i: usize) -> Day { let s = sample(i, date(i)); let (a, _, _) = run(&s, &[]); let (b, _, _) = run(&s, &[]); assert_eq!(a, b, "same input, same day"); a }
fn build1(pts: [Vec<Pt>; 2], n: i64, now: i64, places: &[Place], osm: &[Place]) -> Day {
    let mut l = vec![]; let segs = [segment(&pts[0], now, &mut l), segment(&pts[1], now, &mut l)];
    build(Input { n, tz: TZ, now, segs, places, osm, fixes: &[], spend: &[], photos: &[], history: &[], asked: false, paused: [vec![], vec![]] }, &mut l).0
}

#[test] fn normal_pickup() {
    let d = go(0);
    assert_eq!(rows(&d), ["start pink Home", "stop pink Brightwater Tower", "start red Home", "pickup both Brightwater Tower", "stop both Riverside Mall", "stop both Home"], "{:#?}", d.rows);
    assert_eq!(pick(&d).pickup.as_deref(), Some("red"));
    let p = &d.rows[3]; let s = sample(0, date(0));
    // red reaches the office before the three-minute wait
    let arrive = s.pts[0].iter().find(|x| od_core::geo::dist((x.lat, x.lng), OFFICE) < 100.0).unwrap().t;
    assert!(near(p.t, arrive, 60), "pickup {} arrive {}", p.t, arrive);
    let mall = &d.rows[4]; assert!(near(mall.minutes, 48, 3), "{}", mall.minutes);
    assert_eq!(mall.spend, [62050, 24000]); assert_eq!(d.spend, [62050, 24000]);
    assert_eq!(mall.photos.len(), 1); assert_eq!(mall.photos[0].share, "together");
    let leg = mall.leg.as_ref().unwrap(); assert!((leg.m - 3300.0).abs() < 500.0, "{}", leg.m);
}
#[test] fn late_pickup() { let d = go(1); assert!(rows(&d).contains(&"pickup both Brightwater Tower".to_string()), "{:?}", rows(&d)); assert!(time::minute(pick(&d).a, TZ) > 18 * 60 + 5); }
#[test] fn groceries() { let d = go(2); assert!(rows(&d).contains(&"stop both Corner Grocer".to_string()), "{:?}", rows(&d)); }
#[test] fn first_visit() {
    let hist: Vec<Summary> = (0..5).map(|k| run(&sample(0, date(3) - 7 + k), &[]).1).collect();
    let s = sample(3, date(3)); let (d, _, _) = run(&s, &hist);
    let r: Vec<_> = d.rows.iter().filter(|r| r.kind == "stop" && r.who == "both").map(|r| (r.name.as_str(), r.visits)).collect();
    assert_eq!(r, [("Riverside Mall", 6), ("Noodle House", 1), ("Home", 6)]);
    let f = facts::build(&d, &hist, &extra()); assert_eq!(f["highlights"][0]["text"], "First visit to Noodle House");
    assert!(d.rows.iter().find(|r| r.kind == "pickup").unwrap().usual_min.is_some());
}
#[test] fn anniversary() { let d = go(4); let mut x = extra(); x.special.push("Anniversary".into()); assert_eq!(facts::template(&facts::build(&d, &[], &x)).title, "Anniversary"); }
#[test] fn weekend_trip() { let d = go(5); assert_eq!(rows(&d), ["start both Home", "stop both Mirror Lake", "stop both Home"]); assert!(d.together.iter().all(|t| t.pickup.is_none())); assert!(d.m[0] > 150_000.0); assert_eq!(d.rows[1].photos.len(), 2); }
#[test] fn solo() { let d = go(6); assert_eq!(rows(&d).iter().filter(|r| r.contains("Olive Park")).count(), 1); assert!(d.rows.iter().any(|r| r.who == "red" && r.name == "Olive Park")); }
#[test] fn stayed_home() { let d = go(7); assert_eq!(rows(&d), ["start both Home"]); assert_eq!(d.out, [0, 0]); assert_eq!(d.m, [0.0, 0.0]); assert_eq!(d.together_min, 0); }
#[test] fn missing_gps() { let d = go(8); assert!(!d.gaps.is_empty()); assert!(rows(&d).contains(&"pickup both Brightwater Tower".to_string()), "{:?}", rows(&d)); }
#[test] fn paused() { let d = go(9); assert!(rows(&d).iter().any(|r| r == "stop pink Home"), "{:?}", rows(&d)); }
#[test] fn surprise_photo_waits() { let d = go(10); let p: Vec<_> = d.rows.iter().flat_map(|r| &r.photos).collect(); assert_eq!(p[0].share, "wait"); let f = facts::build(&d, &[], &extra()); assert_eq!(f["photos"].as_array().unwrap().len(), 0); assert!(!f.to_string().contains("photos\":1")); }
#[test] fn busy() { let d = go(11); let r = rows(&d); assert_eq!(r[3..], ["pickup both Brightwater Tower", "stop both Corner Grocer", "stop both Olive Park", "stop both Riverside Mall", "stop both Noodle House", "stop both Home"]); }

#[test] fn after_midnight_belongs_to_the_day_it_began() {
    let n = date(0); let d0 = time::day_start(n, TZ);
    let mut s = Sim::new(d0 + 30, TZ, HOME); s.wait_until(d0 + 19 * 3600).go(&[NOODLES], 9.0, 0).stop().wait_until(d0 + 21 * 3600 + 1800).go(&[HOME], 9.0, 0).stop();
    let d = build1([s.out.clone(), vec![]], n, d0 + 30 * 3600, &places(), &[]);
    assert_eq!(rows(&d), ["start red Home", "stop red Noodle House", "stop red Home"]);
    let next = build1([s.out, vec![]], n + 1, d0 + 30 * 3600, &places(), &[]);
    assert_eq!(rows(&next), ["start red Home"]); assert_eq!(next.m[0], 0.0);
}
#[test] fn time_zone_change() {
    let n = date(0); let d0 = time::day_start(n, 480);
    let mut s = Sim::new(d0 + 30, 480, HOME); s.wait_until(d0 + 4 * 3600).go(&[OFFICE], 9.0, 0); s.tz = 540; s.stop();
    let d = build1([s.out, vec![]], n, d0 + 10 * 3600, &places(), &[]);
    assert_eq!(d.rows.len(), 2); assert_eq!(d.rows[1].tz, 540); assert_eq!(d.rows[0].tz, 480);
}
#[test] fn poor_gps() {
    let n = date(0); let d0 = time::day_start(n, TZ);
    let mut s = Sim::new(d0 + 30, TZ, HOME); s.wait_until(d0 + 4 * 3600).go(&[MALL], 9.0, 0).stop();
    let good = build1([s.out.clone(), vec![]], n, d0 + 8 * 3600, &places(), &[]);
    let k = s.out.len();
    for i in (5..k - 5).step_by(7) { let mut p = s.out[i]; p.t += 3; p.lat += 0.02; p.acc = 900.0; s.out.push(p); let mut j = s.out[i + 1]; j.t += 4; j.lat += 0.5; s.out.push(j); }
    let bad = build1([s.out, vec![]], n, d0 + 8 * 3600, &places(), &[]);
    assert_eq!(rows(&good), rows(&bad)); assert!((good.m[0] - bad.m[0]).abs() < 100.0, "{} {}", good.m[0], bad.m[0]);
}
#[test] fn two_nearby_shops_ask_once() {
    let n = date(0); let d0 = time::day_start(n, TZ);
    let mut s = Sim::new(d0 + 30, TZ, HOME); s.wait_until(d0 + 4 * 3600).go(&[MALL], 9.0, 0).stop().wait_until(d0 + 5 * 3600).go(&[HOME], 9.0, 0).stop();
    let shop = |id: &str, off: f64| Place { id: id.into(), name: id.into(), kind: "shop".into(), lat: MALL.0 + off, lng: MALL.1, src: "osm".into(), ..Default::default() };
    let home = &places()[..1];
    let d = build1([s.out.clone(), vec![]], n, d0 + 9 * 3600, home, &[shop("Shop A", 0.00015), shop("Shop B", -0.0002)]);
    let r = &d.rows[1]; assert!(!r.known); assert_eq!(r.guess, "Shop A"); assert_eq!(d.question.as_ref(), Some(&r.id));
    let one = build1([s.out, vec![]], n, d0 + 9 * 3600, home, &[shop("Shop A", 0.00015)]);
    assert!(one.rows[1].known); assert_eq!(one.rows[1].name, "Shop A"); assert!(one.question.is_none());
}
#[test] fn no_trips_and_short_move() {
    let n = date(0); let d0 = time::day_start(n, TZ);
    let e = build1([vec![], vec![]], n, d0 + 9 * 3600, &[], &[]); assert!(e.rows.is_empty()); assert_eq!(facts::template(&facts::build(&e, &[], &extra())).title, "Nothing recorded");
    let mut s = Sim::new(d0 + 30, TZ, HOME); s.wait_until(d0 + 4 * 3600).go(&[(HOME.0 + 0.0018, HOME.1)], 1.4, 0); s.halt(60).go(&[HOME], 1.4, 0).stop();
    let d = build1([s.out, vec![]], n, d0 + 9 * 3600, &places(), &[]); assert_eq!(rows(&d), ["start red Home"], "{:?}", d.rows);
}
#[test] fn very_long_day_is_fast() {
    let n = date(0); let d0 = time::day_start(n, TZ); let mut s = Sim::new(d0 + 30, TZ, HOME);
    for _ in 0..12 { s.go(&[MALL], 9.0, 0).stop().go(&[HOME], 9.0, 0).stop(); }
    let t = std::time::Instant::now(); let d = build1([s.out.clone(), s.out], n, d0 + 86400, &places(), &[]);
    assert!(d.rows.len() >= 20, "{}", d.rows.len()); assert!(t.elapsed().as_secs() < 5);
}
#[test] fn missing_start_is_estimated_from_last_place() {
    let n = date(0); let d0 = time::day_start(n, TZ); let mut s = Sim::new(d0 + 30, TZ, HOME);
    s.wait_until(d0 + 4 * 3600).go(&[(10.0, 20.03), MALL], 9.0, 240).stop();
    let d = build1([s.out, vec![]], n, d0 + 7 * 3600, &places(), &[]);
    let l = d.rows[1].leg.as_ref().unwrap(); assert!(l.est); assert!(near(l.a, d0 + 4 * 3600, 90), "{}", l.a - d0 - 4 * 3600);
}
fn extra() -> facts::Extra { facts::Extra { nicks: NICKS.map(String::from), paired: true, ..Default::default() } }

#[test] fn facts_hold_nothing_private_and_template_passes_checks() {
    for i in 0..12 {
        let s = sample(i, date(i)); let (d, _, _) = run(&s, &[]); let f = facts::build(&d, &[], &extra()); let j = f.to_string();
        for bad in ["lat", "lng", "10.0", "20.0", "Brightwater", "62050", "620.5", "240", "cents", "spend", "paused", "gift"] { assert!(!j.contains(bad), "{} has {bad}: {j}", s.name); }
        let t = facts::template(&f); assert_eq!(facts::check(&t, &f, &["Secret Bar".into()]), Ok(()), "{}: {t:?}\n{f:#}", s.name);
    }
}
#[test] fn checks_catch_wrong_text() {
    let (d, _, _) = run(&sample(3, date(3)), &[]); let f = facts::build(&d, &[], &extra()); let ok = facts::template(&f);
    let t = |brief: &str| facts::Text { title: "Mall and noodles".into(), brief: brief.into(), facts_used: vec!["p1".into()] };
    let other = ["Mirror Lake".to_string()];
    assert!(facts::check(&t("Sam picked Mia up at 3:12."), &f, &other).unwrap_err().contains("3:12"));
    assert!(facts::check(&t("You both went to Mirror Lake."), &f, &other).unwrap_err().contains("mirror lake"));
    assert!(facts::check(&t("You both saw Angela."), &f, &other).unwrap_err().contains("Angela"));
    assert!(facts::check(&t("You both spent five hours at Riverside Mall."), &f, &other).is_err());
    assert!(facts::check(&t("After an hour at Riverside Mall, you both had 97 bowls."), &f, &other).is_err());
    assert_eq!(facts::check(&t("After about an hour at Riverside Mall, you both tried Noodle House."), &f, &other), Ok(()));
    assert!(facts::check(&facts::Text { facts_used: vec!["zz".into()], ..ok.clone() }, &f, &other).is_err());
    assert!(facts::check(&facts::Text { title: "x".repeat(41), ..ok.clone() }, &f, &other).is_err());
    let mut g = f.clone(); g["before"]["recent_titles"] = serde_json::json!([ok.title]); assert!(facts::check(&ok, &g, &other).is_err());
}
/// The recorder turned GPS off, then the person left four minutes later: the stop lasts until they left.
#[test] fn stop_lasts_until_leaving_soon_after() {
    let n = date(0); let d = time::day_start(n, TZ); let mut s = Sim::new(d + 60, TZ, HOME);
    s.wait_until(d + 9 * 3600).go(&[(10.02, 20.0), OFFICE], 9.0, 30).stop();
    let off = s.t; s.wait_until(off + 240).go(&[(10.02, 20.0), HOME], 9.0, 20).stop();
    let day = build1([s.out, vec![]], n, off + 7200, &[], &[]);
    let stop = day.rows.iter().find(|r| r.kind == "stop").expect("a stop");
    assert!(near(stop.end, off + 240, 45), "ends {} s after GPS went off, wanted about 240", stop.end - off);
}
/// Both drive to the same place on their own, stay, leave by different roads and join up again on the way home.
/// Joining up again must not be read as one of them having been picked up back there.
#[test] fn arriving_together_is_not_a_pickup() {
    let n = date(0); let d = time::day_start(n, TZ); let t = d + 9 * 3600;
    let mut r = Sim::new(d + 60, TZ, HOME); let mut p = Sim::new(d + 60, TZ, OFFICE);
    r.wait_until(t).go(&[(10.0, 20.02), MALL], 9.0, 30); p.wait_until(t).go(&[(10.02, 20.02), MALL], 9.0, 30);
    let gap = (r.t - p.t).abs(); assert!(gap < 540, "arrive close together, got {gap}");
    r.stop(); p.stop(); let go = r.t.max(p.t) + 120; let join = (MALL.0 - 0.03, MALL.1);
    for (x, side) in [(&mut r, 0.02), (&mut p, -0.02)] { x.wait_until(go).go(&[(MALL.0 - 0.015, MALL.1 + side), join, (join.0 - 0.03, join.1)], 9.0, 20).stop(); }
    let end = r.t.max(p.t) + 60; let mut l = vec![]; let segs = [segment(&r.out, end, &mut l), segment(&p.out, end, &mut l)]; l.clear();
    let (day, _) = build(Input { n, tz: TZ, now: end, segs, places: &[], osm: &[], fixes: &[], spend: &[], photos: &[], history: &[], asked: false, paused: [vec![], vec![]] }, &mut l);
    assert_eq!(day.together.len(), 2, "apart once in between: {:?}", rows(&day));
    assert!(day.together.iter().all(|t| t.pickup.is_none()), "no pickup: {:?}", rows(&day));
    assert!(l.iter().any(|v| v["why"] == "arrived together"), "for the right reason: {l:?}");
}
/// One waits at the mall and the other comes later: "you both" may only count the time they shared.
#[test] fn brief_counts_only_shared_minutes() {
    let n = date(0); let t = time::day_start(n, TZ) + 9 * 3600;
    let mut p = Sim::new(t - 3600, TZ, HOME); let mut r = Sim::new(t - 3600, TZ, OFFICE);
    p.wait_until(t).go(&[MALL], 9.0, 30); let came = p.t; p.stop(); r.wait_until(came + 1000).go(&[MALL], 9.0, 30); let both = r.t; r.stop();
    let leave = both + 1500; for x in [&mut p, &mut r] { x.wait_until(leave).go(&[HOME], 9.0, 30).stop(); }
    let end = r.t.max(p.t) + 60; let day = build1([r.out.clone(), p.out.clone()], n, end, &[], &[]);
    let stay = day.rows.iter().filter(|r| r.kind == "stop" && r.who == "both" && r.ptype != "home").map(|r| r.minutes).max().unwrap();
    let shared = (leave - both) / 60; assert!(stay >= shared + 10, "one stayed much longer: {:?}", rows(&day));
    let f = facts::build(&day, &[], &facts::Extra { nicks: ["Sam".into(), "Mia".into()], paired: true, ..Default::default() });
    let x = facts::template(&f); let said: i64 = x.brief.split("You both spent ").nth(1).and_then(|s| s.split(' ').next()).and_then(|s| s.parse().ok()).unwrap_or_else(|| panic!("{}", x.brief));
    assert!(near(said, shared, 2), "shared {shared}: {}", x.brief); facts::check(&x, &f, &[]).unwrap();
}
