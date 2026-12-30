//! Raw points of one person become stays and trips.
use crate::geo::{dist, length};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const STOP_M: f64 = 100.0;
pub const STOP_S: i64 = 8 * 60;
pub const TRIP_M: f64 = 500.0;
pub const NEAR_GAP_M: f64 = 250.0;
pub const MAX_ACC: f64 = 100.0;
/// About 250 km/h. Anything faster is a bad fix.
const MAX_SPEED: f64 = 70.0;
/// Guess for a missing start of a drive: 9 m/s in a straight line.
const GUESS_SPEED: f64 = 9.0;

/// Where a point came from. `Still` means the recorder turned GPS off there on purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Src { Gps, Still, Wake }

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pt { pub t: i64, pub lat: f64, pub lng: f64, pub acc: f64, pub spd: f64, pub src: Src, pub tz: i32 }
impl Pt { pub fn ll(&self) -> (f64, f64) { (self.lat, self.lng) } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stay { pub a: i64, pub b: i64, pub lat: f64, pub lng: f64, pub est: bool, pub open: bool, pub tz: i32 }
impl Stay { pub fn ll(&self) -> (f64, f64) { (self.lat, self.lng) } }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trip { pub a: i64, pub b: i64, pub m: f64, pub est_m: f64, pub path: Vec<(i64, f64, f64)>, pub open: bool, pub tz: i32 }

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Seg { Stay(Stay), Trip(Trip) }
impl Seg {
    pub fn a(&self) -> i64 { match self { Seg::Stay(s) => s.a, Seg::Trip(t) => t.a } }
    pub fn b(&self) -> i64 { match self { Seg::Stay(s) => s.b, Seg::Trip(t) => t.b } }
}

/// Drops poor accuracy, impossible jumps and duplicates.
pub fn clean(points: &[Pt], log: &mut Vec<Value>) -> Vec<Pt> {
    let mut p: Vec<Pt> = points.iter().copied()
        .filter(|p| p.lat.is_finite() && p.lng.is_finite() && p.lat.abs() <= 90.0 && p.lng.abs() <= 180.0 && !(p.lat == 0.0 && p.lng == 0.0)).collect();
    p.sort_by_key(|p| p.t);
    p.dedup_by_key(|p| p.t);
    let n = p.len();
    p.retain(|p| p.acc <= MAX_ACC || p.src == Src::Still);
    let poor = n - p.len();
    let mut out: Vec<Pt> = Vec::with_capacity(p.len());
    let mut jumps = 0;
    let fast = |a: &Pt, b: &Pt| dist(a.ll(), b.ll()) > 200.0 && dist(a.ll(), b.ll()) / ((b.t - a.t).max(1) as f64) > MAX_SPEED;
    for i in 0..p.len() {
        if let Some(l) = out.last() {
            // a jump is dropped only when the next point agrees with the old position
            if fast(l, &p[i]) && p.get(i + 1).is_none_or(|x| !fast(l, x) || fast(&p[i], x)) { jumps += 1; continue; }
        } else if p.len() > 2 && fast(&p[0], &p[1]) && !fast(&p[1], &p[2]) && i == 0 { jumps += 1; continue; }
        out.push(p[i]);
    }
    if poor + jumps > 0 { log.push(json!({"rule": "clean", "poor_accuracy": poor, "jumps": jumps, "kept": out.len()})); }
    out
}

/// `now` closes the last stay. Points must be from one person.
pub fn segment(points: &[Pt], now: i64, log: &mut Vec<Value>) -> Vec<Seg> {
    let p = clean(points, log);
    let n = p.len();
    if n == 0 { return vec![]; }
    struct S { i: usize, j: usize, a: i64, b: i64, c: (f64, f64), est: bool, open: bool }
    let mut stays: Vec<S> = vec![];
    let mut i = 0;
    while i < n {
        let (mut c, mut cnt) = (p[i].ll(), 1.0);
        let (mut k, mut last) = (i + 1, i);
        let mut end = None;
        while k < n {
            let gap = p[k].t - p[k - 1].t;
            let d = dist(c, p[k].ll());
            if d <= STOP_M {
                c = (c.0 + (p[k].lat - c.0) / (cnt + 1.0), c.1 + (p[k].lng - c.1) / (cnt + 1.0));
                cnt += 1.0; last = k; k += 1; continue;
            }
            // drift: outside for a moment, then back
            if gap < STOP_S && d <= 300.0 {
                if let Some(m) = (k + 1..n).take_while(|m| p[*m].t - p[k].t <= 180).find(|m| dist(c, p[*m].ll()) <= STOP_M * 0.7) { k = m; continue; }
            }
            let l = &p[last];
            end = Some(if l.src == Src::Still || (p[k].t - l.t >= STOP_S && d <= NEAR_GAP_M) {
                let leave = p[k].t - (d / GUESS_SPEED) as i64;
                (leave.max(l.t), d > NEAR_GAP_M)
            } else { (l.t, false) });
            break;
        }
        let (b, est, open) = match end {
            Some((b, e)) => (b, e, false),
            None if p[last].src == Src::Still || now - p[last].t >= STOP_S => (now.max(p[last].t), false, true),
            None => (p[last].t, false, true),
        };
        if b - p[i].t >= STOP_S {
            stays.push(S { i, j: last, a: p[i].t, b, c, est, open });
            i = last + 1;
        } else { i += 1; }
    }
    // join stays that are really one place
    let path_m = |a: usize, b: usize| length(&p[a..=b].iter().map(|x| x.ll()).collect::<Vec<_>>());
    let mut m: Vec<S> = vec![];
    for s in stays {
        if let Some(l) = m.last_mut() {
            if dist(l.c, s.c) <= STOP_M * 1.2 && path_m(l.j, s.i) < TRIP_M {
                log.push(json!({"rule": "join_stay", "gap_m": dist(l.c, s.c).round(), "at": s.a}));
                l.j = s.j; l.b = s.b; l.open = s.open; l.est = s.est; continue;
            }
        }
        m.push(s);
    }
    let trip = |from: Option<&S>, to: Option<&S>, log: &mut Vec<Value>| -> Option<Trip> {
        let (i0, i1) = (from.map_or(0, |s| s.j + 1), to.map_or(n, |s| s.i));
        let mut path: Vec<(i64, f64, f64)> = vec![];
        if let Some(s) = from { path.push((s.b, s.c.0, s.c.1)); }
        path.extend(p[i0..i1.max(i0)].iter().map(|x| (x.t, x.lat, x.lng)));
        if let Some(s) = to { path.push((s.a, s.c.0, s.c.1)); }
        if path.len() < 2 { return None; }
        let (mut len, mut est) = (0.0, 0.0);
        for w in path.windows(2) {
            let d = dist((w[0].1, w[0].2), (w[1].1, w[1].2));
            len += d;
            if d > 300.0 && w[1].0 - w[0].0 > 60 { est += d; }
        }
        let (a, b) = (path[0].0, path[path.len() - 1].0);
        // drift around one place can add up, so distance from the start matters too
        let far = path.iter().map(|x| dist((path[0].1, path[0].2), (x.1, x.2))).fold(0.0, f64::max);
        let keep = len >= TRIP_M && far >= TRIP_M * 0.4;
        log.push(json!({"rule": "trip", "kept": keep, "m": len.round(), "far_m": far.round(), "est_m": est.round(), "a": a, "b": b}));
        let tz = p[i0.min(n - 1)].tz;
        keep.then_some(Trip { a, b, m: len, est_m: est, path, open: to.is_none(), tz })
    };
    let mut out = vec![];
    if m.is_empty() { return trip(None, None, log).map(Seg::Trip).into_iter().collect(); }
    if let Some(t) = trip(None, Some(&m[0]), log) { out.push(Seg::Trip(t)); }
    for x in 0..m.len() {
        let s = &m[x];
        log.push(json!({"rule": "stop", "kept": true, "a": s.a, "b": s.b, "minutes": (s.b - s.a) / 60, "points": s.j - s.i + 1, "est": s.est}));
        out.push(Seg::Stay(Stay { a: s.a, b: s.b, lat: s.c.0, lng: s.c.1, est: s.est, open: s.open, tz: p[s.j].tz }));
        if let Some(t) = trip(Some(s), m.get(x + 1), log) { out.push(Seg::Trip(t)); }
    }
    out
}

/// Position at a moment, and whether the person is moving.
pub fn at(segs: &[Seg], t: i64) -> Option<((f64, f64), bool)> {
    let i = segs.partition_point(|s| s.a() <= t).checked_sub(1)?;
    match &segs[i] {
        Seg::Stay(s) if t <= s.b => Some((s.ll(), false)),
        Seg::Trip(r) if t <= r.b => {
            let k = r.path.partition_point(|x| x.0 <= t);
            if k == 0 || k >= r.path.len() { let e = r.path[k.min(r.path.len() - 1)]; return Some(((e.1, e.2), true)); }
            let (x, y) = (r.path[k - 1], r.path[k]);
            Some((crate::geo::lerp((x.1, x.2), (y.1, y.2), (t - x.0) as f64 / (y.0 - x.0).max(1) as f64), true))
        }
        // short move between two stays
        Seg::Stay(s) => segs.get(i + 1).and_then(|n| match n { Seg::Stay(q) => Some((if t - s.b < q.a - t { s.ll() } else { q.ll() }, false)), _ => None }),
        _ => None,
    }
}
