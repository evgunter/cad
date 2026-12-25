//! Does the placing of a piece by its corners ever put a piece in a face that it only skirts? Held to plane geometry.
use super::*;
use crate::test_support_fixtures as fx;
use geom_core::{Tol, Vec3};
struct R(u64);
impl R { fn f(&mut self, a: f64, b: f64) -> f64 {
    self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    a + (b - a) * ((x >> 11) as f64 / (1u64 << 53) as f64) } }
/// How far inside the polygon `q` is, negative outside.
fn depth(poly: &[(f64, f64)], q: (f64, f64)) -> f64 {
    let (mut near, mut inside) = (f64::INFINITY, false);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        near = near.min((q.0 - a.0 - t * dx).hypot(q.1 - a.1 - t * dy));
        if (a.1 > q.1) != (b.1 > q.1) && q.0 < (b.0 - a.0) * (q.1 - a.1) / (b.1 - a.1) + a.0 { inside = !inside; }
    }
    if inside { near } else { -near }
}
#[test]
fn rv6_skirt() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let z = band.zero();
    let n = std::env::var("RV_N").map_or(6000, |s| s.parse::<usize>().unwrap());
    let mut r = R(std::env::var("RV_SEED").map_or(1, |s| s.parse::<u64>().unwrap()) * 7919);
    let poses: Vec<[f64; 16]> = (0..n).map(|_| core::array::from_fn(|_| r.f(0.0, 1.0))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(p) = poses.get(i) else { break };
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| one(i, p, z, band, tol))).is_err() { println!("SKI {i} fixture"); }
    }); });
}
fn one(i: usize, p: &[f64; 16], z: f64, band: Band, tol: Tol) {
    let l = |k: usize, a: f64, b: f64| a + (b - a) * p[k];
    let far = 0.4 / z;
    let turn = l(0, -3.1, 3.1);
    let m = |x: f64, y: f64| (x * turn.cos() - y * turn.sin(), x * turn.sin() + y * turn.cos());
    let at = |t: f64, q: f64| (q * t.cos(), q * t.sin());
    let kind = ["wedge", "slab", "quad", "ell", "notch", "near-parallel"][i % 6];
    // In zero bands; the corner of interest at the origin.
    let poly: Vec<(f64, f64)> = match kind {
        "wedge" => { let w = l(1, 0.15, 2.95); vec![(0.0, 0.0), at(turn, far), at(turn + w, far)] }
        "slab" => { let w = l(1, 11.0, 45.0); vec![m(-w / 2.0, -far), m(w / 2.0, -far), m(w / 2.0, far), m(-w / 2.0, far)] }
        "quad" => (0..4).map(|k| at(turn + f64::from(k) * 1.57 + l(1 + k as usize, -0.5, 0.5), l(5, 12.0, 90.0))).collect(),
        // a reflex corner at the origin
        "ell" => vec![m(0.0, 0.0), m(far, 0.0), m(far, far), m(-far, far), m(-far, -far), m(0.0, -far)],
        "notch" => { let w = l(1, 11.0, 45.0); vec![m(-far, -far), m(far, -far), m(far, far), m(w, far), m(w, 0.0), m(0.0, 0.0), m(0.0, far), m(-far, far)] }
        _ => vec![m(0.0, 0.0), m(far, 0.0), m(far, far), m(0.0, far)],
    };
    let face = fx::prism_z::<f64>(&poly.iter().map(|q| (q.0 * z, q.1 * z)).collect::<Vec<_>>(), 0.0, 1.0, tol).body;
    // The edge: past the corner at `off`, any way, or a slight angle to a side.
    let th = if kind == "near-parallel" || p[6] < 0.35 { turn + [0.0, 1.5707963267948966, 3.141592653589793][(p[7] * 2.999) as usize] + l(8, -1.0, 1.0) * 10f64.powf(l(9, -3.5, -0.5)) } else { l(7, -3.1, 3.1) };
    let len = if p[10] < 0.75 { 15.0 * 30f64.powf(p[11]) } else { 0.2 / z };
    let (off, along) = (if std::env::var("RV_NEAR").is_ok() { l(12, -3.0, 3.0) } else { l(12, -22.0, 22.0) }, l(13, 0.0, 1.0) * len.min(400.0));
    let (e0, side) = ((th.cos(), th.sin()), (-th.sin(), th.cos()));
    let a = (side.0 * off - e0.0 * along, side.1 * off - e0.1 * along);
    let b = (a.0 + e0.0 * len, a.1 + e0.1 * len);
    let (h0, h1) = (l(14, -0.9, 0.9), if std::env::var("RV_TILT").is_ok() { (if p[15] < 0.8 { 1.0 } else { -1.0 }) * 11.0 * 40f64.powf(p[2]) } else { l(15, -0.9, 0.9) });
    let v = |q: (f64, f64), h: f64| Vec3::new(q.0 * z, q.1 * z, 1.0 + h * z);
    let (s, t) = (v(a, h0), v(b, h1));
    let e = (t - s).normalize();
    let level = Vec3::new(0.0, 0.0, 1.0).cross(e).normalize();
    let up = e.cross(level);
    let mut bar = Body::<f64>::new();
    fx::prism_ops(&mut bar, &[(0.0, 0.0), (0.1, 0.15), (-0.1, 0.15)], (0.0, (t - s).norm()), |x, y, w| Point3::origin() + (s + level * x + up * y + e * w), fx::FaceGeometry::Certified, tol);
    let top = fx::face_facing(&face, 1.0);
    let mut body = face;
    crate::graft_disjoint_all_keyed(&mut body, &bar).unwrap();
    let geo = snapshot(&body);
    let near = |q: Point3<f64>, w: Vec3<f64>| (q - (Point3::origin() + w)).norm() < 1e-3 * z;
    let ridge = geo.edges.iter().find(|g| near(g.p0, s) && near(g.p1, t) || near(g.p0, t) && near(g.p1, s)).expect("ridge");
    let plane = planar_face(&geo, top).expect("plane");
    if std::env::var("RV_TILT").is_ok() {
        let meets = RecordConfirm::of(&body, band, <f64 as crate::props::AtRestPolicy>::region_lane()).edge_face_meets((ridge.key, top), &TouchingFaces::default());
        let mut most = f64::NEG_INFINITY;
        // Where the edge is within the zero of the plane, and of that what is within 2000 of the corner, finely.
        let on = |g: f64| ((g - h0) / (h1 - h0) * len).clamp(0.0, len);
        let (lo, hi) = (on(-1.0).min(on(1.0)), on(-1.0).max(on(1.0)));
        let (mut inside_len, mut under) = (0.0, false);
        let at = |w: f64| { let q = (a.0 + e0.0 * w, a.1 + e0.1 * w); depth(&poly, q) };
        let steps = 40_000;
        let reach = hi.min(along + 2000.0) - lo;
        for k in 0..=steps { let w = lo + reach * f64::from(k) / f64::from(steps); let d = at(w); most = most.max(d); if d > 0.0 { inside_len += reach / f64::from(steps); } }
        if hi > along + 2000.0 { for k in 0..=2000 { let w = along + 2000.0 + (hi - along - 2000.0) * f64::from(k) / 2000.0; let d = at(w); most = most.max(d); if d > 0.0 { inside_len += (hi - along) / 2000.0; } } }
        // Beneath the plane by more than the zero and still over the face, near the run.
        for k in 0..=steps { let w = (len.min(along + 2000.0)) * f64::from(k) / f64::from(steps); if h0 + (h1 - h0) * w / len < -1.0 && at(w) > 0.0 { under = true; } }
        let said = match meets { Ok(true) if most < 0.0 => "HELD-OUT", Ok(true) => "held", Ok(false) if inside_len > 10.5 && most > 1.0 && h1 > 0.0 => "STALE-IN", Ok(false) => "stale", Err(_) => "unread" };
        println!("SKI {i} {kind} {said} | under={under} run=({lo:.0},{hi:.0}) inside={inside_len:.1} most={most:.2} h0={h0:.2} h1={h1:.1} th={:.4} off={off:.2} len={len:.0} along={along:.0}", th - turn);
        return;
    }
    let mut errors = Vec::new();
    let read = ef_overlap_cells(&body, ridge, plane, &geo, band, &mut errors);
    let deep = |q: Point3<f64>| depth(&poly, (q.x / z, q.y / z));
    // What of the edge is truly in the face by more than `10ε`, and whether the reading, unrefused, lost it.
    let mut most = f64::NEG_INFINITY;
    for k in 0..=400 { let q = s + (t - s) * (f64::from(k) / 400.0); most = most.max(depth(&poly, (q.x / z, q.y / z))); }
    let mut said = Vec::new();
    for c in &read.cells {
        let mut none = Vec::new();
        let by_middle = contain(&body, plane.plane(), c.mid, band, &mut none).is_some();
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for k in 0..=200 { let q = ridge.p0 + ridge.dir.get() * (c.lo.s + (c.hi.s - c.lo.s) * f64::from(k) / 200.0); low = low.min(deep(q)); high = high.max(deep(q)); }
        let v = if deep(c.mid) < 0.0 { "MIDDLE-OUT" } else if low < -1.05 { "PARTLY-OUT" } else { "in" };
        said.push(format!("{}:{v}(mid {:.2} low {low:.2} high {high:.2})", if by_middle { "middle" } else { "CORNERS" }, deep(c.mid)));
    }
    let what = if !read.cells.is_empty() { said.join(" ") } else if read.unread { "unread".into() } else if most > 10.5 { format!("LOST(most {most:.1})") } else { "none".into() };
    println!("SKI {i} {kind} {what} | th={:.4} off={off:.2} len={len:.0} along={along:.0}", th - turn);
}
