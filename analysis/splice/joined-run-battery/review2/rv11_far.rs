//! An edge with one end on a face's plane and the other far off it, at any slope a person draws: does a side it has nothing to do with leave the pair unread?
use super::*;
use crate::test_support_fixtures as fx;
use geom_core::{Tol, Vec3};
struct R(u64);
impl R { fn f(&mut self, a: f64, b: f64) -> f64 {
    self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    a + (b - a) * ((x >> 11) as f64 / (1u64 << 53) as f64) } }
#[test]
fn rv11_far() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let z = band.zero();
    let n = std::env::var("RV_N").map_or(12000, |s| s.parse::<usize>().unwrap());
    let mut r = R(std::env::var("RV_SEED").map_or(1, |s| s.parse::<u64>().unwrap()) * 86028121);
    let poses: Vec<[f64; 14]> = (0..n).map(|_| core::array::from_fn(|_| r.f(0.0, 1.0))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let Some(p) = poses.get(i) else { break };
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| one(i, p, z, band, tol))).is_err() { println!("FAR {i} fixture"); }
    }); });
}
fn one(i: usize, p: &[f64; 14], z: f64, band: Band, tol: Tol) {
    let kind = ["lines", "cubics", "seamed", "round", "ell"][i % 5];
    let round = kind == "seamed" || kind == "round";
    let ell = [(0.0, 0.0), (1.0, 0.0), (1.0, 0.45), (0.4, 0.45), (0.4, 1.0), (0.0, 1.0)];
    let mut body = match kind {
        "seamed" => fx::seamed_drum::<f64>(0.5, 1.0, tol),
        "round" => fx::seamless_drum::<f64>(0.5, 1.0, tol),
        "ell" => fx::prism_z::<f64>(&ell, 0.0, 1.0, tol).body,
        _ => fx::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
    };
    if kind == "cubics" { for e in [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)] { crate::boolean::rv7_cubics4(&mut body, e, tol); } }
    let poly: Vec<(f64, f64)> = if kind == "ell" { ell.to_vec() } else { vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] };
    let away = |q: (f64, f64)| if round { (q.0.hypot(q.1) - 0.5).abs() } else {
        (0..poly.len()).map(|k| { let (a, b) = (poly[k], poly[(k + 1) % poly.len()]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); let t = (((q.0 - a.0) * dx + (q.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0); (q.0 - a.0 - t * dx).hypot(q.1 - a.1 - t * dy) }).fold(f64::INFINITY, f64::min) };
    // The foot: in the face, on a side, at a corner, beside a side by some bands, or outside.
    let k = ((p[0] * poly.len() as f64) as usize).min(poly.len() - 1);
    let (side, next) = (poly[k], poly[(k + 1) % poly.len()]);
    let turn = p[0] * 6.28;
    let (on, along) = if round { ((0.5 * turn.cos(), 0.5 * turn.sin()), turn + std::f64::consts::FRAC_PI_2) } else { let t = p[1]; ((side.0 + (next.0 - side.0) * t, side.1 + (next.1 - side.1) * t), (next.1 - side.1).atan2(next.0 - side.0)) };
    let out = (along.sin(), -along.cos());
    let foot = match (p[2] * 5.0) as usize { 0 => (p[0] * 0.8 - if round { 0.4 } else { -0.1 }, p[1] * 0.8 - if round { 0.4 } else { -0.1 }), 1 | 2 => on, 3 if !round => side, _ => { let d = (p[3] - 0.5) * if p[4] < 0.5 { 0.3 } else { 40.0 * z }; (on.0 + out.0 * d, on.1 + out.1 * d) } };
    let near_along = 10f64.powf(-1.0 - 9.0 * p[5]) * if p[6] < 0.5 { 1.0 } else { -1.0 };
    let th = if p[7] < 0.35 { p[8] * 6.28 } else if p[7] < 0.55 { along } else if p[7] < 0.9 { along + near_along } else { along + 3.141592653589793 + near_along };
    let sine = if p[9] < 0.1 { 1.0 } else { 10f64.powf(-3.0 * p[10]) } * if p[11] < 0.3 { -1.0 } else { 1.0 };
    let len = 0.05 * 40f64.powf(p[12]);
    let e0 = Vec3::new(th.cos() * (1.0 - sine * sine as f64).max(0.0).sqrt(), th.sin() * f64::sqrt((1.0 - sine * sine).max(0.0)), sine);
    // It starts on the plane, half a band off it, or goes through it.
    let (h, back) = if p[13] < 0.5 { (0.0, 0.0) } else if p[13] < 0.75 { (1.8 * (p[3] - 0.5) * z, 0.0) } else { (0.0, 0.3 * len) };
    let s = Vec3::new(foot.0, foot.1, 1.0 + h) - e0 * back;
    let t = s + e0 * len;
    let level = (if e0.z.abs() < 0.9 { Vec3::new(0.0, 0.0, 1.0) } else { Vec3::new(1.0, 0.0, 0.0) }).cross(e0).normalize();
    let up = e0.cross(level);
    let mut bar = Body::<f64>::new();
    fx::prism_ops(&mut bar, &[(0.0, 0.0), (0.02, 0.03), (-0.02, 0.03)], (0.0, len), |x, y, w| Point3::origin() + (s + level * x + up * y + e0 * w), fx::FaceGeometry::Certified, tol);
    let top = fx::face_facing(&body, 1.0);
    crate::graft_disjoint_all_keyed(&mut body, &bar).unwrap();
    let geo = snapshot(&body);
    let near = |q: Point3<f64>, w: Vec3<f64>| (q - (Point3::origin() + w)).norm() < 0.05 * z;
    let Some(ridge) = geo.edges.iter().find(|g| near(g.p0, s) && near(g.p1, t) || near(g.p0, t) && near(g.p1, s)) else { println!("FAR {i} fixture"); return };
    let read = RecordConfirm::of(&body, band, <f64 as crate::props::AtRestPolicy>::region_lane()).edge_face_meets((ridge.key, top), &TouchingFaces::default());
    let said = match &read { Ok(true) => "held", Ok(false) => "stale", Err(_) => "refused" };
    // Where the edge is `0.9` to `11ε` off the plane, how near is a side?
    let mut close = f64::INFINITY;
    for a in 0..=60 { for sg in [-1.0, 1.0] { let g = sg * (0.9 + 10.1 * f64::from(a) / 60.0) * z; let w = (g - (s.z - 1.0)) / e0.z; if w >= 0.0 && w <= len { let q = s + e0 * w; close = close.min(away((q.x, q.y)) / z); } } }
    println!("FAR {i} {kind} {said} close={} | foot={:?} near_along={:.1e} th-along={:.2e} sine={sine:.4} len={len:.2} h={:.2} back={back:.2} | {}", if close < 12.0 { "near-miss" } else { "clear" }, foot, near_along, th - along, h / z, format!("{:?}", read.err()).chars().take(260).collect::<String>());
}
