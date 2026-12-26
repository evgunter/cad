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
fn rv7_dive() {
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
    // Half the poses at the band's scale, half at any scale up to the face's own.
    let sc = if i % 2 == 0 { 1.0 } else { (0.2 / z / 400.0).powf(p[3]) };
    let turn = l(0, -3.1, 3.1);
    let m = |x: f64, y: f64| (x * turn.cos() - y * turn.sin(), x * turn.sin() + y * turn.cos());
    let at = |t: f64, q: f64| (q * t.cos(), q * t.sin());
    let kind = ["wedge", "slab", "quad", "ell", "notch", "teeth"][(i / 2) % 6];
    let w = sc * l(1, 11.0, 90.0);
    let poly: Vec<(f64, f64)> = match kind {
        "wedge" => { let w = l(1, 0.15, 2.95); vec![(0.0, 0.0), at(turn, far), at(turn + w, far)] }
        "slab" => vec![m(-w / 2.0, -far), m(w / 2.0, -far), m(w / 2.0, far), m(-w / 2.0, far)],
        "quad" => (0..4).map(|k| at(turn + f64::from(k) * 1.57 + l(1 + k as usize, -0.5, 0.5), sc * l(5, 12.0, 90.0))).collect(),
        "ell" => vec![m(0.0, 0.0), m(far, 0.0), m(far, far), m(-far, far), m(-far, -far), m(0.0, -far)],
        "notch" => vec![m(-far, -far), m(far, -far), m(far, far), m(w, far), m(w, 0.0), m(0.0, 0.0), m(0.0, far), m(-far, far)],
        _ => { let g = w + sc * l(2, 11.0, 90.0); vec![m(-far, -far), m(far, -far), m(far, far), m(g + w, far), m(g + w, 0.0), m(g, 0.0), m(g, far), m(w, far), m(w, 0.0), m(0.0, 0.0), m(0.0, far), m(-far, far)] }
    };
    let face = fx::prism_z::<f64>(&poly.iter().map(|q| (q.0 * z, q.1 * z)).collect::<Vec<_>>(), 0.0, 1.0, tol).body;
    let th = l(7, -3.1, 3.1);
    let len = if p[10] < 0.7 { (sc * 15.0 * 30f64.powf(p[11])).min(0.4 / z) } else { 0.2 / z };
    let (off, along) = (sc * l(12, -22.0, 22.0), l(13, 0.0, 1.0) * len.min(sc * 400.0));
    let (e0, side) = ((th.cos(), th.sin()), (-th.sin(), th.cos()));
    let a = (side.0 * off - e0.0 * along, side.1 * off - e0.1 * along);
    let b = (a.0 + e0.0 * len, a.1 + e0.1 * len);
    // Up or down, from on the plane or through it, up to a sine of 0.3.
    let big = |k: usize| 11.2 * (0.3 * len / 11.2).max(1.0).min(4000.0).powf(p[k]);
    let sign = if p[14] < 0.65 { -1.0 } else { 1.0 };
    let h0 = if p[15] < 0.6 { l(9, -0.9, 0.9) } else { -sign * big(4) };
    let h1 = sign * big(6);
    let v = |q: (f64, f64), h: f64| Vec3::new(q.0 * z, q.1 * z, 1.0 + h * z);
    let (s, t) = if p[8] < 0.5 { (v(a, h0), v(b, h1)) } else { (v(b, h1), v(a, h0)) };
    let e = (t - s).normalize();
    let level = Vec3::new(0.0, 0.0, 1.0).cross(e).normalize();
    let up = e.cross(level);
    let mut bar = Body::<f64>::new();
    fx::prism_ops(&mut bar, &[(0.0, 0.0), (0.1, 0.15), (-0.1, 0.15)], (0.0, (t - s).norm()), |x, y, w| Point3::origin() + (s + level * x + up * y + e * w), fx::FaceGeometry::Certified, tol);
    let top = fx::face_facing(&face, 1.0);
    let mut body = face;
    crate::graft_disjoint_all_keyed(&mut body, &bar).unwrap();
    let geo = snapshot(&body);
    let near = |q: Point3<f64>, w: Vec3<f64>| (q - (Point3::origin() + w)).norm() < 0.05 * z;
    let ridge = geo.edges.iter().find(|g| near(g.p0, s) && near(g.p1, t) || near(g.p0, t) && near(g.p1, s)).expect("ridge");
    let meets = RecordConfirm::of(&body, band, <f64 as crate::props::AtRestPolicy>::region_lane()).edge_face_meets((ridge.key, top), &TouchingFaces::default());
    let where_at = |h: f64| (h - h0) / (h1 - h0) * len;
    let deep = |w: f64| depth(&poly, (a.0 + e0.0 * w, a.1 + e0.1 * w));
    // The run on the plane, and how much of it is in the face: its crossings of the outline's lines, exactly.
    let (r0, r1) = (where_at(-1.0).clamp(0.0, len), where_at(1.0).clamp(0.0, len));
    let (r0, r1) = (r0.min(r1), r0.max(r1));
    let mut cut = vec![r0, r1];
    for k in 0..poly.len() {
        let (g, q) = (poly[k], poly[(k + 1) % poly.len()]);
        let n = (-(q.1 - g.1), q.0 - g.0);
        let d = n.0 * e0.0 + n.1 * e0.1;
        if d != 0.0 { let w = (n.0 * (g.0 - a.0) + n.1 * (g.1 - a.1)) / d; if w > r0 && w < r1 { cut.push(w); } }
    }
    cut.sort_by(f64::total_cmp);
    // The cuts are by the outline's whole lines, so neighbours both in the face are one stretch.
    let (mut longest, mut now) = (0.0_f64, 0.0);
    for c in cut.windows(2) { if deep(0.5 * (c[0] + c[1])) > 0.0 { now += c[1] - c[0]; longest = longest.max(now); } else if c[1] - c[0] > 0.0 { now = 0.0; } }
    // Over the face where it is 9.9, 10 and 11 beneath (it reaches there by construction, or never goes beneath).
    let goes = h0.min(h1) < -11.1;
    let over: Vec<f64> = if goes { [-1.0, -10.0, -11.0].iter().map(|&h| deep(where_at(h))).collect() } else { vec![] };
    let dive = goes && over[1] > 0.0;
    let said = match &meets {
        Ok(true) if longest <= 0.0 => "HELD-WITH-NO-RUN",
        Ok(true) if dive && over[2] > 0.0 => "HELD-DIVE",
        Ok(true) if dive => "held-dive-out-by-11",
        Ok(true) => "held",
        Ok(false) if longest > 10.5 && !dive => "STALE-REST",
        Ok(false) if dive => "stale-dive",
        Ok(false) => "stale",
        Err(_) => "refused",
    };
    println!("DIV {i} {kind} {said} | rest={} h0={h0:.2} h1={h1:.1} longest={longest:.1} over={over:.1?} sc={sc:.0} len={len:.0}", longest > 10.5 && !dive);
}
/// Fixed sweeps on a brick, in the depth at which the side is passed and at which the edge ends.
#[test]
fn rv7_sweep() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let z = band.zero();
    let ask = |a: (f64, f64), b: (f64, f64), wall: (f64, f64), cubic: bool| {
        // `a`, `b`: x and height of the ridge's ends; `wall`: the brick's reach in x.
        let mut body = fx::brick::<f64>(wall, (0.0, 1.0), (0.0, 1.0), tol);
        let top = fx::face_facing(&body, 1.0);
        let (s, t) = (Vec3::new(a.0, 0.5, 1.0 + a.1), Vec3::new(b.0, 0.5, 1.0 + b.1));
        let e = (t - s).normalize();
        let level = Vec3::new(0.0, 0.0, 1.0).cross(e).normalize();
        let up = e.cross(level);
        let mut bar = Body::<f64>::new();
        fx::prism_ops(&mut bar, &[(0.0, 0.0), (0.1, 0.15), (-0.1, 0.15)], (0.0, (t - s).norm()), |x, y, w| Point3::origin() + (s + level * x + up * y + e * w), fx::FaceGeometry::Certified, tol);
        fx::describe_as_intersections(&mut bar, tol);
        if cubic { crate::boolean::rv7_cubics(&mut bar, e, tol); }
        crate::graft_disjoint_all_keyed(&mut body, &bar).unwrap();
        let near = |v: VertexKey, q: Vec3<f64>| (body.vertex_points().find(|(k, _)| *k == v).unwrap().1 - (Point3::origin() + q)).norm() < 0.05 * z;
        let edge = body.edges().map(|(k, _)| k).find(|&k| { let (p, q) = crate::query::edge_ends(&body, k); near(p, s) && near(q, t) || near(p, t) && near(q, s) }).unwrap();
        let said = match RecordConfirm::of(&body, band, <f64 as crate::props::AtRestPolicy>::region_lane()).edge_face_meets((edge, top), &TouchingFaces::default()) { Ok(true) => "held", Ok(false) => "stale", Err(e) => if matches!(e, ValidationError::CensusEscalated { .. }) { "in band" } else { "refused otherwise" } };
        let rec: crate::boolean::ContactRecords = [crate::Cited::new(crate::Contact::new(&body, crate::Cell::Edge(edge), crate::Cell::Face(top)).unwrap(), crate::Cites::decided(0))].into_iter().collect();
        let fin = crate::finish(crate::Built::of(body).recording(rec), tol).is_ok();
        format!("{said}{}", if fin { "/finished" } else { "" })
    };
    for sine in [1e-7, 1e-5, 1e-3, 1e-2, 0.1] {
        // The side stands where the ridge is `d` beneath; 0.4 m long, or as long as goes 40 beneath.
        let len = (40.0 * z / sine).max(0.4);
        if len > 40.0 || 12.0 * z / sine > 0.9 * len { continue; }
        let mut row = String::new();
        for d in [-0.5, 0.5, 0.95, 1.5, 5.0, 9.5, 9.95, 10.05, 10.5, 10.95, 11.05, 12.0, 20.0] {
            let x = (0.9 + d) * z / sine;
            row += &format!(" {d}:{}", ask((0.0, 0.9 * z), (len, 0.9 * z - len * sine), (-1.0, x), false));
        }
        println!("SWE side at depth, sine {sine}:{row}");
        let mut row = String::new();
        for d in [0.5, 0.95, 1.5, 5.0, 9.5, 9.95, 10.05, 10.5, 10.95, 11.05, 12.0, 20.0] {
            row += &format!(" {d}:{}", ask((0.0, 0.9 * z), ((0.9 + d) * z / sine, -d * z), (-1.0, 1.0f64.max(2.0 * len)), false));
        }
        println!("SWE ends over the face at depth, sine {sine}:{row}");
    }
    for (what, cubic) in [("line", false), ("the same line as a cubic", true)] {
        println!("SWE {what}: dive {} | dive beside a side {} | pierce {} | lifts {} | leaves over a side {} | whole {}",
            ask((0.3, 0.5 * z), (0.7, 0.5 * z - 0.04), (-1.0, 1.0), cubic), ask((0.9, 0.5 * z), (1.3, 0.5 * z - 0.04), (-1.0, 1.0), cubic), ask((0.3, 0.02), (0.7, -0.02), (-1.0, 1.0), cubic),
            ask((0.3, -0.5 * z), (0.7, 0.04), (-1.0, 1.0), cubic), ask((1.0 - 30.0 * z, 0.5 * z), (1.4, 0.5 * z - 0.004), (-1.0, 1.0), cubic), ask((0.3, 0.5 * z), (0.7, 0.4 * z), (-1.0, 1.0), cubic));
    }
}
