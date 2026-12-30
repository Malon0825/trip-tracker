//! Offline place list from OpenStreetMap, downloaded once around a rounded centre.
use crate::db::{e, App, R};
use od_core::{day::Place, geo::dist};
use rusqlite::params;
use serde_json::{json, Value};

pub const RADIUS_M: i64 = 25_000;
fn kind(t: &Value) -> Option<&'static str> {
    let g = |k: &str| t[k].as_str().unwrap_or("");
    Some(match (g("amenity"), g("shop"), g("leisure"), g("tourism")) {
        ("restaurant" | "fast_food" | "food_court", ..) => "restaurant", ("cafe" | "ice_cream", ..) => "cafe", ("bar" | "pub", ..) => "bar", ("cinema" | "theatre", ..) => "fun", ("hospital" | "clinic" | "pharmacy", ..) => "health", ("place_of_worship", ..) => "worship", ("fuel", ..) => "fuel", ("school" | "university" | "college", ..) => "school", ("marketplace", ..) => "grocery",
        (_, "mall" | "department_store", ..) => "mall", (_, "supermarket" | "convenience" | "greengrocer" | "bakery", ..) => "grocery", (_, "coffee", ..) => "cafe", (_, s, ..) if !s.is_empty() => "shop",
        (_, _, "park" | "garden" | "nature_reserve", _) => "park", (_, _, "fitness_centre" | "sports_centre" | "swimming_pool", _) => "gym", (.., "attraction" | "museum" | "viewpoint" | "zoo" | "gallery" | "theme_park") => "sight", (.., "hotel" | "hostel" | "guest_house") => "hotel",
        _ => return None,
    })
}
/// About 5 km, so the request never says where home is.
pub fn rounded(ll: (f64, f64)) -> (f64, f64) { let r = |x: f64| (x / 0.05).round() * 0.05; (r(ll.0), r(ll.1)) }

impl App {
    pub fn places_offer(&self) -> Value {
        let n: i64 = self.db.query_row("SELECT COUNT(*) FROM osm", [], |r| r.get(0)).unwrap_or(0);
        json!({"count": n, "ready": self.area().is_some(), "asked": self.get("places_asked").is_some()})
    }
    fn area(&self) -> Option<(f64, f64)> {
        self.all::<Place>("place").into_iter().find(|p| p.kind == "home").map(|p| (p.lat, p.lng))
            .or_else(|| self.points(&self.me(), self.now() - 7 * 86400, i64::MAX).last().map(|p| p.ll()))
    }
    pub fn places_download(&mut self) -> R<Value> {
        let c = rounded(self.area().ok_or("The app needs to know your home area first")?);
        let url = self.get_or("overpass", "https://overpass-api.de/api/interpreter");
        let a = format!("(around:{RADIUS_M},{:.2},{:.2})", c.0, c.1);
        let q = format!("[out:json][timeout:120][maxsize:268435456];(nwr[amenity~\"^(restaurant|fast_food|food_court|cafe|ice_cream|bar|pub|cinema|theatre|hospital|clinic|pharmacy|place_of_worship|fuel|school|university|college|marketplace)$\"][name]{a};nwr[shop][name]{a};nwr[leisure~\"^(park|garden|nature_reserve|fitness_centre|sports_centre|swimming_pool)$\"][name]{a};nwr[tourism~\"^(attraction|museum|viewpoint|zoo|gallery|theme_park|hotel|hostel|guest_house)$\"][name]{a};);out center tags qt;");
        let t = std::time::Instant::now();
        let mut r = crate::sync::agent(150).post(&url).header("User-Agent", "OurDays/1").send_form([("data", q.as_str())]).map_err(|x| format!("The place list could not be downloaded: {x}"))?;
        let v: Value = r.body_mut().with_config().limit(120 * 1024 * 1024).read_json().map_err(e)?;
        let n = self.places_save(&v)?;
        self.log("info", "places_download", json!({"count": n, "ms": t.elapsed().as_millis() as i64}), None);
        if n == 0 { return Err("No places came back. Try again later.".into()) }
        Ok(json!({"count": n}))
    }
    pub fn places_save(&mut self, v: &Value) -> R<usize> {
        let els = v["elements"].as_array().ok_or("The place list was not readable")?.clone();
        self.atomic(|s| {
            let mut n = 0;
            for x in &els {
                let (Some(k), Some(name)) = (kind(&x["tags"]), x["tags"]["name"].as_str()) else { continue };
                let c = if x["lat"].is_number() { x } else { &x["center"] };
                let (Some(la), Some(ln)) = (c["lat"].as_f64(), c["lon"].as_f64()) else { continue };
                n += s.db.prepare_cached("INSERT OR REPLACE INTO osm VALUES(?,?,?,?,?)").map_err(e)?.execute(params![format!("{}{}", x["type"].as_str().unwrap_or("n").chars().next().unwrap_or('n'), x["id"]), name, k, la, ln]).map_err(e)?;
            }
            s.set("places_asked", 1)?; s.touch_all()?; Ok(n)
        })
    }
    pub fn places_near(&self, ll: (f64, f64)) -> Vec<Value> {
        let mut v: Vec<(f64, Place)> = self.osm_near(ll, 0.003).into_iter().map(|p| (dist(ll, (p.lat, p.lng)), p)).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0)); v.into_iter().take(8).map(|(d, p)| json!({"name": p.name, "type": p.kind, "m": d.round()})).collect()
    }
}
