//! Two people's stays and trips become one day.
use crate::geo::{dist, resample};
use crate::segment::{at, Seg, Stay, Trip, STOP_M};
use crate::time;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const TOGETHER_M: f64 = 75.0;
pub const TOGETHER_S: i64 = 180;
pub const WHO: [&str; 2] = ["red", "pink"];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    pub id: String, pub name: String, #[serde(rename = "type")] pub kind: String,
    pub lat: f64, pub lng: f64, pub radius: f64,
    /// Whose office or home this is, when that matters.
    pub owner: String,
    /// "user", "osm" or "auto"
    pub src: String,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Fix { pub id: String, pub who: String, pub at: i64, pub a: Option<i64>, pub b: Option<i64>, pub hide: bool, pub n: i64 }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spend { pub id: String, pub who: String, pub at: i64, pub cents: i64 }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Photo {
    pub id: String, pub who: String, pub t: i64, pub lat: Option<f64>, pub lng: Option<f64>,
    /// "auto" follows the rule, "yes" was shared by a tap, "no" is kept private
    pub share: String,
    /// A moment inside the stop it was moved to by hand.
    pub at: Option<i64>, pub file: String, pub hidden: bool,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Together { pub a: i64, pub b: i64, pub lat: f64, pub lng: f64, pub pickup: Option<String> }

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Leg { pub a: i64, pub b: i64, pub minutes: i64, pub m: f64, pub est: bool, pub walk: bool }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    pub id: String,
    /// "start", "stop" or "pickup"
    pub kind: String,
    /// "red", "pink" or "both"
    pub who: String,
    pub t: i64, pub end: i64, pub at: i64, pub tz: i32, pub lat: f64, pub lng: f64,
    pub minutes: i64, pub open: bool, pub est: bool, pub leg: Option<Leg>,
    pub place: String, pub name: String, #[serde(rename = "type")] pub ptype: String, pub owner: String,
    pub known: bool, pub guess: String,
    pub visits_month: i64, pub visits: i64, pub usual_min: Option<i64>, pub last_stays: Vec<(i64, i64)>, pub last_seen: Option<i64>,
    pub spend: [i64; 2], pub photos: Vec<Photo>,
    /// The correction in use, so the next one replaces it
    pub fix: String,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SumStop { pub who: String, pub lat: f64, pub lng: f64, pub name: String, #[serde(rename = "type")] pub ptype: String, pub start: i64, pub minutes: i64, pub cents: i64 }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SumTrip { pub who: String, pub from: (f64, f64), pub to: (f64, f64), pub from_name: String, pub to_name: String, pub start: i64, pub minutes: i64, pub m: f64, pub est: bool, pub sig: Vec<(f64, f64)> }
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Summary {
    pub n: i64, pub stops: Vec<SumStop>, pub trips: Vec<SumTrip>, pub pickup: Option<i64>,
    pub out: [i64; 2], pub m: [f64; 2], pub together: i64, pub spend: [i64; 2], pub photos: i64,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Day {
    pub n: i64, pub date: String, pub weekday: String, pub tz: i32, pub from: i64, pub to: i64,
    pub rows: Vec<Row>, pub tracks: [Vec<(i64, f64, f64)>; 2], pub est: [Vec<(i64, i64)>; 2],
    pub together: Vec<Together>, pub together_min: i64, pub out: [i64; 2], pub m: [f64; 2], pub spend: [i64; 2],
    pub question: Option<String>, pub live: bool, pub gaps: Vec<String>, pub loose_photos: Vec<Photo>,
}
pub struct Input<'a> {
    pub n: i64, pub tz: i32, pub now: i64, pub segs: [Vec<Seg>; 2], pub places: &'a [Place], pub osm: &'a [Place],
    pub fixes: &'a [Fix], pub spend: &'a [Spend], pub photos: &'a [Photo], pub history: &'a [Summary],
    pub asked: bool, pub paused: [Vec<(i64, i64)>; 2],
}

/// Best name for a position: saved places first, then the offline list as a guess.
pub fn name_at(ll: (f64, f64), places: &[Place], osm: &[Place]) -> (Option<Place>, Option<Place>, bool) {
    let near = |l: &[Place], cap: f64| {
        let mut v: Vec<(f64, &Place)> = l.iter().map(|p| (dist(ll, (p.lat, p.lng)), p)).filter(|(d, p)| *d <= if p.radius > 0.0 { p.radius.max(40.0) } else { cap }).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)));
        v.into_iter().map(|(d, p)| (d, p.clone())).collect::<Vec<_>>()
    };
    let saved = near(places, STOP_M);
    let list = near(osm, 80.0);
    let unsure = saved.is_empty() && (list.is_empty() || list.len() > 1 && list[1].0 - list[0].0 < 40.0 || list[0].0 > 50.0);
    (saved.into_iter().next().map(|x| x.1), list.into_iter().next().map(|x| x.1), unsure)
}

fn others(w: usize) -> usize { 1 - w }

/// When both were close for at least three minutes. Backdates a pickup to when the car reached the other person.
pub fn find_together(segs: &mut [Vec<Seg>; 2], from: i64, to: i64, log: &mut Vec<Value>) -> Vec<Together> {
    let step = 30;
    let near = |s: &[Vec<Seg>; 2], t: i64| -> Option<((f64, f64), bool)> {
        let (a, b) = (at(&s[0], t)?, at(&s[1], t)?);
        let cap = if a.1 || b.1 { TOGETHER_M * 1.35 } else { TOGETHER_M * 1.6 };
        (dist(a.0, b.0) <= cap).then_some((a.0, a.1 && b.1))
    };
    let mut runs: Vec<(i64, i64)> = vec![];
    let mut t = from;
    while t < to {
        if near(segs, t).is_some() {
            match runs.last_mut() { Some(r) if t - r.1 <= 300 => r.1 = t, _ => runs.push((t, t)) }
        }
        t += step;
    }
    runs.retain(|r| { let ok = r.1 - r.0 >= TOGETHER_S; log.push(json!({"rule": "together", "kept": ok, "a": r.0, "seconds": r.1 - r.0})); ok });
    let mut out = vec![];
    for (mut a, b) in runs {
        let mut pickup = None;
        for x in 0..2 {
            let y = others(x);
            // x waited in one place, y arrived there and they left together
            let Some(si) = segs[x].iter().rposition(|s| matches!(s, Seg::Stay(s) if s.a <= a - 900 && s.b >= a - 1500)) else { continue };
            let Seg::Stay(stay) = segs[x][si].clone() else { continue };
            if !matches!(segs[x].get(si + 1), Some(Seg::Trip(_))) || segs[x][si + 1].a() > b { continue }
            let mut meet = None;
            let mut q = a + 60;
            while q >= a - 1500 {
                if at(&segs[y], q).is_some_and(|p| dist(p.0, stay.ll()) <= 150.0) { meet = Some(q); } else if meet.is_some() { break; }
                q -= step;
            }
            let Some(m) = meet else { log.push(json!({"rule": "pickup", "kept": false, "why": "never close", "a": a})); continue };
            // already there for a long time means they left together, not a pickup
            if at(&segs[y], m - 1800).is_some_and(|p| dist(p.0, stay.ll()) <= 150.0) { log.push(json!({"rule": "pickup", "kept": false, "why": "was already there", "a": m})); continue }
            // both arrived at about the same time: that is meeting there, not a pickup
            if stay.a > m - 600 { log.push(json!({"rule": "pickup", "kept": false, "why": "arrived together", "a": m})); continue }
            // moving together soon after
            let rode = (0..20).any(|k| near(segs, a + k * 60).is_some_and(|r| r.1));
            if !rode { log.push(json!({"rule": "pickup", "kept": false, "why": "did not leave together", "a": m})); continue }
            // the waiting phone wakes late: borrow the missing start of the drive from the other one
            let left = { let mut q = m; while q < b && at(&segs[y], q).is_some_and(|p| dist(p.0, stay.ll()) <= 150.0) { q += step } q };
            let lead: Vec<(i64, f64, f64)> = segs[y].iter().filter_map(|s| match s { Seg::Trip(t) => Some(t.path.iter().copied()), _ => None }).flatten().filter(|p| p.0 >= left).collect();
            let mut set = None;
            if let Some(Seg::Trip(t)) = segs[x].get_mut(si + 1) {
                if let Some(first) = t.path.get(1).copied() {
                    if first.0 > left {
                        let mut path = vec![(left, stay.lat, stay.lng)];
                        path.extend(lead.into_iter().filter(|p| p.0 < first.0));
                        path.extend(t.path.iter().skip(1).copied());
                        path.dedup_by_key(|p| p.0);
                        t.m = crate::geo::length(&path.iter().map(|p| (p.1, p.2)).collect::<Vec<_>>());
                        t.a = left; t.path = path; t.est_m = 0.0; set = Some(left);
                    }
                }
            }
            if let (Some(l), Seg::Stay(s)) = (set, &mut segs[x][si]) { s.b = l; s.est = false; }
            log.push(json!({"rule": "pickup", "kept": true, "who": WHO[y], "at": m, "was": a}));
            a = a.min(m); pickup = Some(WHO[y].to_string());
            break;
        }
        let p = at(&segs[0], a).or_else(|| at(&segs[1], a)).map(|p| p.0).unwrap_or((0.0, 0.0));
        out.push(Together { a, b, lat: p.0, lng: p.1, pickup });
    }
    out
}

fn overlap(a: (i64, i64), b: (i64, i64)) -> i64 { (a.1.min(b.1) - a.0.max(b.0)).max(0) }

pub fn build(mut inp: Input, log: &mut Vec<Value>) -> (Day, Summary) {
    let (from, to) = (time::day_start(inp.n, inp.tz), time::day_start(inp.n + 1, inp.tz));
    let live = inp.now >= from && inp.now < to;
    let end = to.min(inp.now);
    let mut day = Day { n: inp.n, date: time::date_str(inp.n), weekday: time::WEEKDAYS[time::weekday(inp.n)].into(), tz: inp.tz, from, to, live, ..Default::default() };
    if end <= from { return (day, Summary { n: inp.n, ..Default::default() }); }
    let mut segs = std::mem::take(&mut inp.segs);
    for w in 0..2 { segs[w] = cut_pauses(std::mem::take(&mut segs[w]), &inp.paused[w]); }
    let tog = find_together(&mut segs, from, end, log);
    let with = |a: i64, b: i64| tog.iter().map(|t| overlap((a, b), (t.a, t.b))).sum::<i64>();

    let home = |p: &Option<Place>| p.as_ref().is_some_and(|p| p.kind == "home");
    let mut rows: Vec<Row> = vec![];
    let mut sum = Summary { n: inp.n, ..Default::default() };
    for w in 0..2 {
        let s: Vec<&Seg> = segs[w].iter().filter(|s| s.b() > from && s.a() < end).collect();
        let label = |st: &Stay| { let (p, g, _) = name_at(st.ll(), inp.places, inp.osm); p.or(g).map(|p| p.name).unwrap_or_default() };
        for (i, g) in s.iter().enumerate() {
            let (a, b) = (g.a().max(from), g.b().min(end));
            match g {
                Seg::Trip(t) => {
                    let part: Vec<_> = t.path.iter().copied().filter(|p| p.0 >= from && p.0 < to).collect();
                    let m = if part.len() == t.path.len() { t.m } else { crate::geo::length(&part.iter().map(|p| (p.1, p.2)).collect::<Vec<_>>()) };
                    day.m[w] += m; day.out[w] += b - a;
                    if t.est_m > 0.0 { for q in t.path.windows(2) { if q[1].0 - q[0].0 > 60 && dist((q[0].1, q[0].2), (q[1].1, q[1].2)) > 300.0 { day.est[w].push((q[0].0, q[1].0)); } } }
                    day.tracks[w].extend(part);
                    let (f, l) = (t.path[0], t.path[t.path.len() - 1]);
                    let stay = |x: Option<&&Seg>| match x { Some(Seg::Stay(s)) => label(s), _ => String::new() };
                    // counted on the day it started
                    if !t.open && t.a >= from {
                        sum.trips.push(SumTrip { who: WHO[w].into(), from: (f.1, f.2), to: (l.1, l.2), from_name: stay(i.checked_sub(1).and_then(|k| s.get(k))), to_name: stay(s.get(i + 1)), start: time::minute(t.a, t.tz), minutes: (t.b - t.a) / 60, m: t.m.round(), est: t.est_m > t.m * 0.3, sig: resample(&t.path.iter().map(|p| (p.1, p.2)).collect::<Vec<_>>(), 16) });
                    }
                }
                Seg::Stay(st) => {
                    day.tracks[w].push((a, st.lat, st.lng)); day.tracks[w].push((b, st.lat, st.lng));
                    let (saved, guess, unsure) = name_at(st.ll(), inp.places, inp.osm);
                    if !home(&saved) { day.out[w] += b - a; }
                    let trip = |x: Option<&&Seg>| -> Option<Leg> { match x { Some(Seg::Trip(t)) => Some(leg(t)), _ => None } };
                    let start = i == 0;
                    let l = if start { trip(s.get(1)) } else { i.checked_sub(1).and_then(|k| trip(s.get(k))) };
                    let p = saved.clone().or(guess.clone());
                    let known = saved.is_some() || (guess.is_some() && !unsure);
                    let mut r = Row { id: format!("{}{}", &WHO[w][..1], a), kind: if start { "start" } else { "stop" }.into(), who: WHO[w].into(), t: a, end: b, at: (a + b) / 2, tz: st.tz, lat: st.lat, lng: st.lng, minutes: (b - a + 30) / 60, open: st.open && live, est: st.est, leg: l, known, ..Default::default() };
                    if let Some(p) = p { if known { r.name = p.name.clone(); r.place = p.id.clone(); } else { r.guess = p.name.clone(); } r.ptype = p.kind; r.owner = p.owner; }
                    if let Some(f) = inp.fixes.iter().filter(|f| f.who == r.who || f.who.is_empty()).filter(|f| f.at >= a - 60 && f.at <= b + 60).max_by_key(|f| f.n) {
                        r.fix = f.id.clone();
                        if f.hide { log.push(json!({"rule": "fix", "hide": true, "a": a})); continue }
                        if let Some(x) = f.a { r.t = x } if let Some(x) = f.b { r.end = x }
                        r.minutes = ((r.end - r.t).max(0) + 30) / 60;
                    }
                    if !start && with(a, b) * 2 >= b - a && b > a { r.who = "both".into(); }
                    rows.push(r);
                }
            }
        }
        day.out[w] /= 60;
        day.m[w] = day.m[w].round();
    }
    // the same stop seen by both phones is one row
    rows.sort_by(|a, b| a.t.cmp(&b.t).then(a.id.cmp(&b.id)));
    let mut merged: Vec<Row> = vec![];
    for r in rows {
        let same = merged.iter_mut().rev().find(|x| x.id.as_bytes()[0] != r.id.as_bytes()[0] && dist((x.lat, x.lng), (r.lat, r.lng)) <= STOP_M * 1.6
            && (x.kind == r.kind) && if r.kind == "start" { (x.end - r.end).abs() <= 600 } else { (x.t - r.t).abs() <= 600 && with(x.t.max(r.t), x.end.min(r.end)) > 0 });
        if let Some(x) = same {
            x.who = "both".into(); x.at = (x.t.max(r.t) + x.end.min(r.end)) / 2; x.end = x.end.max(r.end); x.minutes = (x.end - x.t + 30) / 60; if x.fix.is_empty() { x.fix = r.fix.clone() } x.open |= r.open;
            if x.leg.is_none() { x.leg = r.leg }
            if !x.known && r.known { x.name = r.name; x.place = r.place; x.ptype = r.ptype; x.owner = r.owner; x.known = true; }
            continue;
        }
        merged.push(r);
    }
    for t in &tog {
        let Some(who) = &t.pickup else { continue };
        // the driver's own short wait there is the pickup itself
        let wait = merged.iter().position(|r| r.id.starts_with(&who[..1]) && r.kind == "stop" && dist((r.lat, r.lng), (t.lat, t.lng)) <= 200.0 && r.t <= t.a + 300 && r.end >= t.a - 60);
        let w = wait.map(|i| merged.remove(i));
        let base = merged.iter().find(|r| !r.id.starts_with(&who[..1]) && dist((r.lat, r.lng), (t.lat, t.lng)) <= 250.0 && r.t <= t.a).cloned();
        let leg = w.as_ref().and_then(|w| w.leg.clone()).or_else(|| segs[if who == "red" { 0 } else { 1 }].iter().find_map(|s| match s { Seg::Trip(r) if r.a <= t.a && r.b >= t.a => { let mut l = leg(r); l.minutes = (t.a - r.a) / 60; l.m = crate::geo::length(&r.path.iter().filter(|p| p.0 <= t.a).map(|p| (p.1, p.2)).collect::<Vec<_>>()).round(); l.b = t.a; Some(l) } _ => None }));
        let b = base.unwrap_or_default();
        merged.push(Row { id: format!("p{}", t.a), kind: "pickup".into(), who: "both".into(), t: t.a, end: w.as_ref().map_or(t.a, |w| w.end), at: t.a, tz: if b.tz != 0 { b.tz } else { inp.tz }, lat: t.lat, lng: t.lng, leg, place: b.place, name: b.name, ptype: b.ptype, owner: b.owner, known: b.known, guess: b.guess, ..Default::default() });
    }
    merged.sort_by(|a, b| (if a.kind == "start" { a.end } else { a.t }).cmp(&(if b.kind == "start" { b.end } else { b.t })).then(a.id.cmp(&b.id)));

    // visits and usual stays, from earlier days only
    let month = time::civil(inp.n);
    for r in merged.iter_mut() {
        let ll = (r.lat, r.lng);
        let here = |s: &&SumStop| dist((s.lat, s.lng), ll) <= STOP_M && (r.who == "both" || s.who == "both" || s.who == r.who);
        let mut past: Vec<(i64, i64)> = vec![];
        for h in inp.history.iter().filter(|h| h.n < inp.n) { for s in h.stops.iter().filter(here) { past.push((h.n, s.minutes)); } }
        r.visits = past.len() as i64 + 1;
        r.visits_month = past.iter().filter(|x| { let c = time::civil(x.0); (c.0, c.1) == (month.0, month.1) }).count() as i64 + 1;
        r.last_seen = past.iter().map(|x| x.0).max();
        if past.len() >= 3 { let mut m: Vec<i64> = past.iter().map(|x| x.1).collect(); m.sort_unstable(); r.usual_min = Some(m[m.len() / 2]); }
        past.sort(); r.last_stays = past.iter().rev().take(4).rev().copied().collect(); r.last_stays.push((inp.n, r.minutes));
        if r.kind == "pickup" {
            let mut v: Vec<i64> = inp.history.iter().filter(|h| h.n < inp.n).filter_map(|h| h.pickup).collect(); v.sort_unstable();
            r.visits_month = inp.history.iter().filter(|h| h.n < inp.n && h.pickup.is_some()).filter(|h| { let c = time::civil(h.n); (c.0, c.1) == (month.0, month.1) }).count() as i64 + 1;
            r.usual_min = (v.len() >= 3).then(|| v[v.len() / 2]);
            r.last_stays.clear();
        }
    }
    // spending and photos hang on a moment, so they survive when the rules move a stop
    let pick = |rows: &[Row], who: &str, t: i64| -> Option<usize> {
        let ok = |r: &Row| r.who == "both" || r.who == who;
        let stop = |r: &Row| r.kind == "stop" || r.kind == "start";
        rows.iter().position(|r| ok(r) && stop(r) && r.t <= t && t <= r.end)
            .or_else(|| rows.iter().position(|r| r.kind == "pickup" && (r.t - t).abs() <= 60))
            .or_else(|| rows.iter().enumerate().filter(|(_, r)| ok(r)).min_by_key(|(_, r)| (if t < r.t { r.t - t } else { t - r.end }).max(0)).map(|x| x.0))
            .or(if rows.is_empty() { None } else { Some(0) })
    };
    for s in inp.spend.iter().filter(|s| s.at >= from && s.at < to) {
        let w = (s.who == "pink") as usize;
        day.spend[w] += s.cents;
        if let Some(i) = pick(&merged, &s.who, s.at) { merged[i].spend[w] += s.cents; }
    }
    for p in inp.photos.iter().filter(|p| !p.hidden && p.t >= from && p.t < to) {
        let t = p.at.unwrap_or(p.t);
        // time first; the position in the photo is a second check
        let mut i = pick(&merged, &p.who, t);
        if let (None, Some(la), Some(ln)) = (p.at, p.lat, p.lng) {
            let far = i.is_none_or(|i| dist((merged[i].lat, merged[i].lng), (la, ln)) > 400.0);
            if far { if let Some(k) = merged.iter().position(|r| (r.t - 900..=r.end + 900).contains(&t) && dist((r.lat, r.lng), (la, ln)) <= 200.0) { log.push(json!({"rule": "photo", "by": "gps"})); i = Some(k); } }
        }
        let mut p = p.clone();
        if p.share == "auto" || p.share.is_empty() { p.share = if tog.iter().any(|g| g.a - 120 <= p.t && p.t <= g.b + 120) { "together" } else { "wait" }.into(); }
        match i { Some(i) => merged[i].photos.push(p), None => day.loose_photos.push(p) }
    }
    for r in merged.iter_mut() { r.photos.sort_by(|a, b| a.t.cmp(&b.t).then(a.id.cmp(&b.id))); }
    if !inp.asked {
        day.question = merged.iter().filter(|r| !r.known && r.kind == "stop" && !r.open).max_by_key(|r| (r.minutes, -r.t)).map(|r| r.id.clone());
    }
    day.together_min = tog.iter().map(|t| {
        // time at home does not count as time out together
        let homes: i64 = merged.iter().filter(|r| r.ptype == "home" && r.who == "both").map(|r| overlap((r.t, r.end), (t.a, t.b))).sum();
        (t.b - t.a - homes).max(0)
    }).sum::<i64>() / 60;
    for (w, name) in WHO.iter().enumerate() {
        for e in &day.est[w] { day.gaps.push(format!("{} {}-{}: route estimated", name, time::hm(e.0, inp.tz), time::hm(e.1, inp.tz))); }
        for p in &inp.paused[w] { if p.0 < end && p.1 > from { log.push(json!({"rule": "paused", "who": name, "a": p.0, "b": p.1})); } }
    }
    sum.stops = merged.iter().filter(|r| r.kind == "stop").map(|r| SumStop { who: r.who.clone(), lat: r.lat, lng: r.lng, name: r.name.clone(), ptype: r.ptype.clone(), start: time::minute(r.t, r.tz), minutes: r.minutes, cents: r.spend[0] + r.spend[1] }).collect();
    sum.pickup = tog.iter().find(|t| t.pickup.is_some()).map(|t| time::minute(t.a, inp.tz));
    sum.out = day.out; sum.m = day.m; sum.together = day.together_min; sum.spend = day.spend;
    sum.photos = merged.iter().map(|r| r.photos.iter().filter(|p| p.share != "wait" && p.share != "no").count() as i64).sum();
    day.rows = merged; day.together = tog;
    (day, sum)
}
/// Nothing is known while someone has paused, so nothing is shown for that time.
fn cut_pauses(segs: Vec<Seg>, paused: &[(i64, i64)]) -> Vec<Seg> {
    let mut v = segs;
    for &(a, b) in paused {
        let mut out = vec![];
        for s in v {
            if s.b() <= a || s.a() >= b { out.push(s); continue }
            match s {
                Seg::Stay(s) => {
                    if a - s.a >= 60 { out.push(Seg::Stay(Stay { b: a, open: false, ..s.clone() })); }
                    if s.b - b >= 60 { out.push(Seg::Stay(Stay { a: b, ..s })); }
                }
                Seg::Trip(t) => for side in 0..2 {
                    let path: Vec<_> = t.path.iter().copied().filter(|p| if side == 0 { p.0 <= a } else { p.0 >= b }).collect();
                    if path.len() < 3 { continue }
                    let m = crate::geo::length(&path.iter().map(|p| (p.1, p.2)).collect::<Vec<_>>());
                    if m >= crate::segment::TRIP_M { out.push(Seg::Trip(Trip { a: path[0].0, b: path[path.len() - 1].0, m, est_m: 0.0, open: t.open || side == 0, path, tz: t.tz })); }
                },
            }
        }
        v = out;
    }
    v
}
fn leg(t: &Trip) -> Leg {
    let min = (t.b - t.a + 30) / 60;
    Leg { a: t.a, b: t.b, minutes: min, m: t.m.round(), est: t.est_m > 0.0, walk: t.m / ((t.b - t.a).max(1) as f64) < 2.2 }
}
