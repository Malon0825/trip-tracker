//! Made-up routes for tests and sample days. Places and names are invented.
use crate::geo::{dist, lerp};
use crate::segment::{Pt, Src};

pub const HOME: (f64, f64) = (10.0000, 20.0000);
pub const OFFICE: (f64, f64) = (10.0400, 20.0350);
pub const MALL: (f64, f64) = (10.0250, 20.0500);
pub const NOODLES: (f64, f64) = (10.0180, 20.0420);
pub const PARK: (f64, f64) = (10.0080, 20.0120);
pub const GROCERY: (f64, f64) = (10.0060, 20.0050);
pub const LAKE: (f64, f64) = (10.6000, 20.5000);

pub struct Sim { pub t: i64, pub tz: i32, pub pos: (f64, f64), pub out: Vec<Pt>, seed: u64 }
impl Sim {
    pub fn new(t: i64, tz: i32, pos: (f64, f64)) -> Self { let mut s = Sim { t, tz, pos, out: vec![], seed: 7 }; s.push(Src::Still, 12.0); s }
    fn rnd(&mut self) -> f64 { self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); ((self.seed >> 33) as f64 / (1u64 << 31) as f64) - 0.5 }
    pub fn push(&mut self, src: Src, acc: f64) {
        let (a, b) = (self.rnd() * 0.00012, self.rnd() * 0.00012);
        self.out.push(Pt { t: self.t, lat: self.pos.0 + a, lng: self.pos.1 + b, acc, spd: 0.0, src, tz: self.tz });
    }
    /// Time passes with GPS off.
    pub fn wait_until(&mut self, t: i64) -> &mut Self { self.t = t; self }
    /// Drives through the points at `ms` metres a second, one point every 10 seconds. The first `late` seconds are missing.
    pub fn go(&mut self, via: &[(f64, f64)], ms: f64, late: i64) -> &mut Self {
        let t0 = self.t;
        for &to in via {
            let from = self.pos; let secs = (dist(from, to) / ms).max(10.0) as i64; let mut k = 10;
            while k <= secs {
                self.t += 10; self.pos = lerp(from, to, k as f64 / secs as f64);
                if self.t - t0 >= late { let s = if self.t - t0 < late + 10 { Src::Wake } else { Src::Gps }; self.push(s, 8.0); }
                k += 10;
            }
            self.pos = to;
        }
        self
    }
    /// Arrives: the recorder keeps looking for ten minutes, then turns GPS off.
    pub fn stop(&mut self) -> &mut Self { for _ in 0..60 { self.t += 10; self.push(Src::Gps, 15.0); } self.push_still(); self }
    fn push_still(&mut self) { self.t += 1; self.push(Src::Still, 15.0); }
    /// A short halt with GPS still on.
    pub fn halt(&mut self, secs: i64) -> &mut Self { for _ in 0..secs / 10 { self.t += 10; self.push(Src::Gps, 10.0); } self }
}
