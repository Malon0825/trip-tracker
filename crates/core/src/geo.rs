pub fn dist(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (p1, p2) = (a.0.to_radians(), b.0.to_radians());
    let (dp, dl) = (p2 - p1, (b.1 - a.1).to_radians());
    let h = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * 6_371_000.0 * h.sqrt().min(1.0).asin()
}
pub fn lerp(a: (f64, f64), b: (f64, f64), f: f64) -> (f64, f64) {
    (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
}
pub fn length(p: &[(f64, f64)]) -> f64 {
    p.windows(2).map(|w| dist(w[0], w[1])).sum()
}
/// `n` evenly spaced points along a path.
pub fn resample(p: &[(f64, f64)], n: usize) -> Vec<(f64, f64)> {
    let total = length(p);
    if p.len() < 2 || total < 1.0 || n < 2 {
        return p.first().map(|x| vec![*x; n]).unwrap_or_default();
    }
    let step = total / (n - 1) as f64;
    let (mut out, mut done, mut i) = (vec![p[0]], 0.0, 0);
    while out.len() < n - 1 {
        let want = step * out.len() as f64;
        while i + 2 < p.len() && done + dist(p[i], p[i + 1]) < want {
            done += dist(p[i], p[i + 1]);
            i += 1;
        }
        let d = dist(p[i], p[i + 1]).max(0.001);
        out.push(lerp(p[i], p[i + 1], ((want - done) / d).clamp(0.0, 1.0)));
    }
    out.push(p[p.len() - 1]);
    out
}
