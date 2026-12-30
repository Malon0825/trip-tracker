//! The 12 made-up days. All names and places are invented.
use crate::day::*;
use crate::segment::{segment, Pt};
use crate::sim::*;
use crate::time;

pub const TZ: i32 = 480;
pub const NICKS: [&str; 2] = ["Sam", "Mia"];
pub const NAMES: [&str; 12] = ["normal pickup", "late pickup", "groceries only", "first visit", "anniversary", "weekend trip", "solo day", "stayed home", "missing gps", "paused part", "surprise photo", "very busy day"];

pub struct Sample { pub name: &'static str, pub n: i64, pub pts: [Vec<Pt>; 2], pub photos: Vec<Photo>, pub spend: Vec<Spend>, pub special: Vec<String>, pub paused: [Vec<(i64, i64)>; 2] }

pub fn places() -> Vec<Place> {
    let p = |id: &str, name: &str, kind: &str, ll: (f64, f64), owner: &str| Place { id: id.into(), name: name.into(), kind: kind.into(), lat: ll.0, lng: ll.1, radius: 120.0, owner: owner.into(), src: "user".into() };
    vec![p("home", "Home", "home", HOME, ""), p("office", "Brightwater Tower", "work", OFFICE, "pink"), p("mall", "Riverside Mall", "mall", MALL, ""), p("noodles", "Noodle House", "restaurant", NOODLES, ""),
         p("park", "Olive Park", "park", PARK, ""), p("grocery", "Corner Grocer", "grocery", GROCERY, ""), p("lake", "Mirror Lake", "sight", LAKE, "")]
}
fn photo(id: &str, who: &str, t: i64) -> Photo { Photo { id: id.into(), who: who.into(), t, share: "auto".into(), ..Default::default() } }

/// Pink goes to the office in the morning and waits there until `leave`.
fn office_day(d: i64) -> Sim { let mut s = Sim::new(d + 60, TZ, HOME); s.wait_until(d + 4 * 3600).go(&[(10.02, 20.0), OFFICE], 9.0, 60).stop(); s }
/// Both ride `via` from the current place; pink's phone wakes three minutes late.
fn ride(r: &mut Sim, p: &mut Sim, via: &[(f64, f64)], late: i64) { let t = r.t.max(p.t); r.wait_until(t); p.wait_until(t); p.pos = r.pos; r.go(via, 9.0, 0); p.go(via, 9.0, late); }

pub fn sample(i: usize, n: i64) -> Sample {
    let d = time::day_start(n, TZ); let at = |h: i64, m: i64| d + (h - 4) * 3600 + m * 60;
    let mut s = Sample { name: NAMES[i], n, pts: [vec![], vec![]], photos: vec![], spend: vec![], special: vec![], paused: [vec![], vec![]] };
    let evening = |start: i64, stops: &[((f64, f64), i64)], late: i64| -> (Sim, Sim) {
        let mut p = office_day(d); let mut r = Sim::new(d + 30, TZ, HOME);
        r.wait_until(start).go(&[(10.0, 20.02), (10.04, 20.02), OFFICE], 9.0, 90).halt(180);
        p.wait_until(r.t);
        for (ll, stay) in stops { let y = r.pos.1; ride(&mut r, &mut p, &[(ll.0, y), *ll], late); r.stop(); p.stop(); let t = r.t.max(p.t) + stay * 60 - 600; r.wait_until(t); p.wait_until(t); }
        let y = r.pos.1; ride(&mut r, &mut p, &[(HOME.0, y), HOME], late); r.stop(); p.stop(); (r, p)
    };
    match i {
        0 | 2 | 3 | 4 | 10 => {
            let (r, p) = match i { 2 => evening(at(17, 10), &[(GROCERY, 25)], 180), 3 => evening(at(17, 10), &[(MALL, 68), (NOODLES, 50)], 180), 4 => evening(at(17, 10), &[(NOODLES, 90)], 180), _ => evening(at(17, 10), &[(MALL, 48)], 180) };
            if i == 0 || i == 3 { s.photos.push(photo("a1", "red", at(18, 25))); s.spend.push(Spend { id: "x1".into(), who: "red".into(), at: at(18, 20), cents: 62050 }); s.spend.push(Spend { id: "x2".into(), who: "pink".into(), at: at(18, 21), cents: 24000 }); }
            if i == 4 { s.special.push("Anniversary".into()); }
            if i == 10 { s.photos.push(photo("gift", "red", at(12, 0))); }
            s.pts = [r.out, p.out];
        }
        1 => { let (r, p) = evening(at(18, 5), &[(MALL, 30)], 240); s.pts = [r.out, p.out]; }
        5 => { let mut r = Sim::new(d + 30, TZ, HOME); let mut p = Sim::new(d + 45, TZ, HOME); r.wait_until(at(8, 0)); p.wait_until(at(8, 0)); ride(&mut r, &mut p, &[(10.3, 20.1), LAKE], 60); r.stop(); p.stop(); let t = at(16, 0); r.wait_until(t); p.wait_until(t); ride(&mut r, &mut p, &[(10.3, 20.1), HOME], 120); r.stop(); p.stop(); s.photos.push(photo("l1", "pink", at(13, 0))); s.photos.push(photo("l2", "red", at(13, 5))); s.pts = [r.out, p.out]; }
        6 => { let mut r = Sim::new(d + 30, TZ, HOME); r.wait_until(at(10, 0)).go(&[PARK], 5.0, 60).stop().wait_until(at(11, 30)).go(&[HOME], 5.0, 60).stop(); let p = Sim::new(d + 45, TZ, HOME); s.pts = [r.out, p.out]; }
        7 => { s.pts = [Sim::new(d + 30, TZ, HOME).out, Sim::new(d + 45, TZ, HOME).out]; }
        8 => { let (mut r, p) = evening(at(17, 10), &[(MALL, 48)], 180); let (a, b) = (at(17, 14), at(17, 20)); r.out.retain(|p| p.t < a || p.t > b); s.pts = [r.out, p.out]; }
        9 => { let (mut r, p) = evening(at(17, 10), &[(MALL, 48)], 180); let (a, b) = (at(18, 0), d + time::DAY); r.out.retain(|p| p.t < a); s.paused[0].push((a, b)); s.pts = [r.out, p.out]; }
        _ => { let (r, p) = evening(at(16, 30), &[(GROCERY, 20), (PARK, 30), (MALL, 60), (NOODLES, 45)], 180); s.photos.extend([photo("b1", "red", at(18, 40)), photo("b2", "pink", at(18, 50))]); s.pts = [r.out, p.out]; }
    }
    s
}
pub fn run(s: &Sample, history: &[Summary]) -> (Day, Summary, Vec<serde_json::Value>) {
    let mut log = vec![]; let now = time::day_start(s.n + 1, TZ) + 3600;
    let segs = [segment(&s.pts[0], now, &mut log), segment(&s.pts[1], now, &mut log)];
    let p = places();
    let (d, x) = build(Input { n: s.n, tz: TZ, now, segs, places: &p, osm: &[], fixes: &[], spend: &s.spend, photos: &s.photos, history, asked: false, paused: s.paused.clone() }, &mut log);
    (d, x, log)
}
pub fn date(i: usize) -> i64 { [ "2026-11-04", "2026-11-05", "2026-11-06", "2026-11-09", "2026-11-10", "2026-11-14", "2026-11-15", "2026-11-22", "2026-11-23", "2026-11-24", "2026-11-25", "2026-11-26"].get(i).and_then(|s| time::parse(s)).unwrap_or(20000) }
