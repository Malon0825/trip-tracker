//! Usual routes, weekday spending and one idea a week. Every number comes from real trips or typed amounts.
use crate::day::{Place, Summary};
use crate::geo::dist;
use crate::time;
use serde_json::{json, Value};

struct Route<'a> { sig: &'a [(f64, f64)], mins: Vec<i64>, m: f64, last: i64 }

fn median(v: &[i64]) -> i64 { let mut v = v.to_vec(); v.sort_unstable(); if v.is_empty() { 0 } else { v[v.len() / 2] } }

/// `who` is the person looking. Needs three trips per route before it compares anything.
pub fn routes(h: &[Summary], who: &str) -> Value {
    let mut pairs: Vec<(((f64, f64), (f64, f64)), String, String, Vec<(i64, &crate::day::SumTrip)>)> = vec![];
    for d in h { for t in d.trips.iter().filter(|t| t.who == who && !t.est && t.sig.len() == 16 && dist(t.from, t.to) > 300.0) {
        match pairs.iter_mut().find(|p| dist(p.0 .0, t.from) <= 150.0 && dist(p.0 .1, t.to) <= 150.0) {
            Some(p) => { if !t.from_name.is_empty() { p.1 = t.from_name.clone() } if !t.to_name.is_empty() { p.2 = t.to_name.clone() } p.3.push((d.n, t)) }
            None => pairs.push(((t.from, t.to), t.from_name.clone(), t.to_name.clone(), vec![(d.n, t)])),
        }
    } }
    pairs.retain(|p| p.3.len() >= 3 && !p.1.is_empty() && !p.2.is_empty());
    pairs.sort_by(|a, b| b.3.len().cmp(&a.3.len()).then(a.2.cmp(&b.2)));
    let out: Vec<Value> = pairs.iter().take(4).map(|p| {
        let mut rs: Vec<Route> = vec![];
        for (n, t) in &p.3 {
            let close = |r: &&mut Route| r.sig.iter().zip(&t.sig).map(|(a, b)| dist(*a, *b)).sum::<f64>() / 16.0 < 200.0;
            match rs.iter_mut().find(close) { Some(r) => { r.mins.push(t.minutes); r.last = *n } None => rs.push(Route { sig: &t.sig, mins: vec![t.minutes], m: t.m, last: *n }) }
        }
        rs.sort_by(|a, b| b.mins.len().cmp(&a.mins.len()).then(a.m.total_cmp(&b.m)));
        let arrive = median(&p.3.iter().map(|x| x.1.start + x.1.minutes).collect::<Vec<_>>());
        let usual = median(&rs[0].mins);
        let best = rs.iter().enumerate().skip(1).filter(|(_, r)| r.mins.len() >= 3 && rs[0].mins.len() >= 3 && usual - median(&r.mins) >= 2).min_by_key(|(_, r)| median(&r.mins));
        json!({"from": p.1, "to": p.2, "trips": p.3.len(), "arrive": arrive, "suggest": best.map(|(i, r)| json!({"route": i, "saves": usual - median(&r.mins)})),
            "routes": rs.iter().take(4).enumerate().map(|(i, r)| json!({"name": (["Usual way", "Second way", "Third way", "Fourth way"][i]), "minutes": median(&r.mins), "trips": r.mins.len(), "m": r.m, "last": time::date_str(r.last), "path": r.sig})).collect::<Vec<_>>()})
    }).collect();
    json!(out)
}

/// Average per weekday since spending began. Days with nothing count as zero.
pub fn spending(h: &[Summary], today: i64) -> Value {
    let Some(first) = h.iter().filter(|d| d.spend[0] + d.spend[1] > 0).map(|d| d.n).min() else { return json!({"state": "none"}) };
    let last = today;
    if last - first + 1 < 14 { return json!({"state": "early", "since": time::date_str(first), "days_left": 14 - (last - first + 1)}) }
    let (mut tot, mut cnt, mut sum) = ([0i64; 7], [0i64; 7], 0);
    for n in first..=last { cnt[time::weekday(n)] += 1 }
    for d in h.iter().filter(|d| d.n >= first && d.n <= last) { let c = d.spend[0] + d.spend[1]; tot[time::weekday(d.n)] += c; sum += c }
    let avg: Vec<i64> = (0..7).map(|i| (tot[i] + cnt[i] / 2) / cnt[i].max(1)).collect();
    let hi = (0..7).max_by_key(|i| (avg[*i], -(*i as i64))).unwrap_or(0);
    let lo = (0..7).min_by_key(|i| (avg[*i], *i)).unwrap_or(0);
    json!({"state": "ready", "avg": avg, "hi": time::WEEKDAYS[hi], "lo": time::WEEKDAYS[lo], "hi_i": hi, "total": sum, "since": time::date_str(first), "days": last - first + 1})
}

/// Where evenings (after 17:00) went, by kind of place.
pub fn evenings(h: &[Summary]) -> Value {
    let mut v: Vec<(String, i64)> = vec![];
    for d in h { for s in d.stops.iter().filter(|s| s.start >= 17 * 60 && !matches!(s.ptype.as_str(), "home" | "work" | "")) {
        match v.iter_mut().find(|x| x.0 == s.ptype) { Some(x) => x.1 += 1, None => v.push((s.ptype.clone(), 1)) }
    } }
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    json!(v.into_iter().take(4).map(|x| json!({"type": x.0, "count": x.1})).collect::<Vec<_>>())
}

/// One place from the offline list, near home, that was never visited. Changes once a week.
pub fn idea(h: &[Summary], osm: &[Place], home: Option<&Place>, today: i64) -> Value {
    let Some(home) = home else { return Value::Null };
    let hl = (home.lat, home.lng);
    let mut c: Vec<&Place> = osm.iter().filter(|p| matches!(p.kind.as_str(), "park" | "cafe" | "restaurant" | "sight") && !p.name.is_empty())
        .filter(|p| { let d = dist(hl, (p.lat, p.lng)); d > 400.0 && d < 8000.0 })
        .filter(|p| !h.iter().any(|d| d.stops.iter().any(|s| dist((s.lat, s.lng), (p.lat, p.lng)) < 120.0))).collect();
    c.sort_by(|a, b| (a.kind != "park" && a.kind != "sight").cmp(&(b.kind != "park" && b.kind != "sight")).then(a.id.cmp(&b.id)));
    if c.is_empty() { return Value::Null }
    let good = c.iter().filter(|p| p.kind == "park" || p.kind == "sight").count();
    let p = c[((today + 3).div_euclid(7) as usize) % if good > 0 { good } else { c.len() }];
    json!({"name": p.name, "type": p.kind, "lat": p.lat, "lng": p.lng, "m": dist(hl, (p.lat, p.lng)).round()})
}
