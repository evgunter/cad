//! Small repros of what the hunts met.
use crate::common::*;
use geom_core::{Point2, Point3, Vec3};
use sweep::test_support as st;
/// A unit-square prism `h` high, one corner of it cut by an arc `l` long that bulges `bu`, split by the plane
/// through the arc's first ruling, tangent to the arc's wall there but for a turn `q` about the ruling.
pub fn nick(l: f64, bu: f64, h: f64, q: f64, sign: f64, way: f64, loud: bool) -> String {
    let c = l / 2f64.sqrt(); let pts = [((0.0, 0.0), 0.0), ((1.0, 0.0), 0.0), ((1.0, 1.0 - c), bu), ((1.0 - c, 1.0), 0.0), ((0.0, 1.0), 0.0)];
    let verts: Vec<(Point2<f64>, f64)> = pts.iter().map(|&((x, y), b)| (Point2::new(x, y), b)).collect();
    let b = st::at_rest(&st::prism_at(verts, 0.0, h, tol()), tol());
    let a = std::f64::consts::PI * 0.75 - 2.0 * f64::atan(bu) + q * way; // the tangent leaving (1, 1 - c)
    let n = Vec3::new(-a.sin(), a.cos(), 0.0) * sign; let o = Point3::new(1.0, 1.0 - c, 0.0);
    if loud { let plane = topo::test_support::split_plane(o, n.normalize(), tol()); return match topo::split(&b, &plane, tol()) { Ok(r) => format!("ok {} {}", vol(&r.above), vol(&r.below)), Err(e) => format!("{e:?}") } }
    match split(&b, o, n) { Out::Ok(r) => format!("ok {:.9} {:.9} sum-{:.1e} {}", vol(&r.above), vol(&r.below), vol(&r.above) + vol(&r.below) - volume(&b), valid(&r)), Out::Err(e) => format!("err {e}"), Out::Panic(e) => format!("PANIC {e}") }
}
/// A `w` by `w` prism `h` high with a bead `l` wide along its back wall, an arc of bulge `bu`, split by the plane through the
/// bead's far ruling, tangent to the bead there but for a turn `q` about the ruling and a lean `t` along it.
pub fn bead(w: f64, l: f64, bu: f64, h: f64, q: f64, t: f64, sign: f64, loud: bool) -> String {
    let pts = [((0.0, 0.0), 0.0), ((w, 0.0), 0.0), ((w, w), 0.0), ((w / 2.0 + l, w), bu), ((w / 2.0, w), 0.0), ((0.0, w), 0.0)];
    let verts: Vec<(Point2<f64>, f64)> = pts.iter().map(|&((x, y), b)| (Point2::new(x, y), b)).collect();
    let b = st::at_rest(&st::prism_at(verts, 0.0, h, tol()), tol());
    let a = std::f64::consts::PI + 2.0 * f64::atan(bu) + q;
    let n = Vec3::new(-a.sin(), a.cos(), t / h) * sign; let o = Point3::new(w / 2.0, w, 0.0);
    // the cut's line from (w/2, w) goes down to the left wall or the floor: the part left of it
    let (dx, dy) = (a.cos(), a.sin()); let y = w + dy / -dx * w / 2.0; let left = if y > 0.0 { 0.5 * (w / 2.0) * (w - y) } else { let x = w / 2.0 + dx / -dy * w; 0.5 * (w / 2.0 + x) * w } * h;
    if loud { let plane = topo::test_support::split_plane(o, n.normalize(), tol()); return match topo::split(&b, &plane, tol()) { Ok(r) => format!("ok {} {} want {left}", vol(&r.above), vol(&r.below)), Err(e) => format!("{e:?}") } }
    match split(&b, o, n) { Out::Ok(r) => { let (x, y) = (vol(&r.above), vol(&r.below)); let (x, y) = if sign > 0.0 { (x, y) } else { (y, x) }; format!("ok {} {}", if (x.min(y) - left).abs() < 1e-5 * left && (x + y - volume(&b)).abs() < 1e-9 { "right" } else { "WRONG" }, valid(&r)) } Out::Err(e) => format!("err {e}"), Out::Panic(e) => format!("PANIC {e}") }
}
pub fn run() {
    let eps = tol().eps();
    for (w, l, bu, h) in [(1.0, 0.1, 0.2, 1.0), (1.0, 0.1, 1.0, 1.0), (1.0, 0.05, 0.4, 1.0), (1.0, 0.02, 0.2, 1.0), (1.0, 0.2, 0.2, 0.2), (1.0, 0.01, 0.2, 10.0), (10.0, 1.0, 0.2, 10.0), (100.0, 1.0, 0.4, 30.0), (1.0, 0.5, 0.2, 0.1)] {
        for t in [0.0, 0.5] { let mut line = format!("square {w}, bead {l} wide of bulge {bu}, {h} high, lean {t} |");
            for k in [0.0, 0.1, 0.5, 1.0, 2.0, 5.0, 8.0, 12.0, 20.0, 50.0, 90.0, 200.0, 300.0, 1e3, 1e4] { for g in [1.0, -1.0] { if k == 0.0 && g < 0.0 { continue } for s in [1.0, -1.0] { let e = bead(w, l, bu, h, k * g * eps, t * eps, s, false); line += &format!(" {:+}:{}", k * g, match &e { e if e.starts_with("ok right") => "R".to_string(), e if e.starts_with("ok") => "WRONG".into(), e => e.chars().skip(4).filter(|c| c.is_uppercase()).collect::<String>() }); } } } println!("{line}"); }
    }
    println!("loud | {}", bead(1.0, 0.1, 0.2, 1.0, 5.0 * eps, 0.0, 1.0, true));
    println!("loud | {}", bead(1.0, 0.02, 0.2, 1.0, 20.0 * eps, 0.0, 1.0, true));
}
pub fn loud() { let eps = tol().eps(); println!("{}", bead(1.0, 0.02, 0.2, 1.0, 20.0 * eps, 0.0, 1.0, true)); println!("{}", bead(1.0, 0.01, 0.2, 10.0, 5.0 * eps, 0.0, 1.0, true)); }
/// A wedge-sided slab with a post put through it, in round numbers, split near a wall of the post: the panics.
pub fn posts(from: u64, count: u64) {
    use crate::own::*; let eps = tol().eps();
    for seed in from..from + count { let mut r = Rng::new(seed ^ 0xAB_0000_0000);
        let run = r.pick(&[0.5, 1.0, 2.0]); let h = r.pick(&[0.1, 0.2]);
        // a slab [0,4]x[0,2], its side y = 0 leaning in by `run`
        let slab = [(0.0, 0.0), (h, 0.0), (h, 2.0), (0.0, 2.0)]; let _ = slab;
        let Some(a) = lifted(&[(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)], (0.0, h), |x, y, z| Point3::new(x, if y == 0.0 { run * z } else { y }, z)) else { continue };
        let t = (r.n(12) as f64 + 1.0) * 0.1; let (c, s) = (f64::cos(t), f64::sin(t)); let at = (2.0, r.n(4) as f64 * 0.1); let w = r.pick(&[0.2, 0.3, 0.5]); let d = r.pick(&[0.2, 0.5, 1.0]);
        let q = |x: f64, y: f64| (at.0 + x * c - y * s, at.1 + x * s + y * c); let sq = [q(-w * 0.5, -d * 0.5), q(w * 0.5, -d * 0.5), q(w * 0.5, d * 0.5), q(-w * 0.5, d * 0.5)];
        let (z0, z1) = (-1.0, r.pick(&[1.0, 2.0])); let Some(b) = lifted(&sq, (z0, z1), |x, y, z| Point3::new(x, y, z)) else { continue };
        let Ok(Ok(topo::BooleanResult::Body(u))) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::union(&a, &b, tol()))) else { continue }; let body = u.body; let su = soup(&body);
        for _ in 0..30 { let i = r.n(4); let (p, e) = (sq[i], sq[(i + 1) % 4]); let l = (e.0 - p.0).hypot(e.1 - p.1); let dir = v3((e.0 - p.0) / l, (e.1 - p.1) / l, 0.0); let up = v3(0.0, 0.0, 1.0); let m = dir.cross(up);
            let (g, k) = (r.pick(&[0.0, 1.0, 2.0, 3.0, -1.0, -2.0, -3.0]), r.pick(&[12.0, 16.0, 20.0, -12.0, -16.0, -20.0])); let n = m + dir * (g * eps) + up * (k * eps); let wall: Vec<P> = su.iter().flatten().copied().filter(|x| (*x - v3(p.0, p.1, 0.0)).dot(m).abs() < 1e-9).collect(); let o = wall[r.n(wall.len())];
            let j = judge(&body, &su, o, n); if j.contains("PANIC") || j.contains("WRONG") { println!("{seed} run {run} h {h} post at {at:?} turned {t} w {w} d {d} z {z0} {z1} | side {i} lean {g} {k} o {o:?} | {}", j.chars().take(90).collect::<String>()) } else { println!("{seed} | {j}") } } }
}
/// A plate with an L-shaped post on it, the inner corner's two sides 0.1 long, split by a plane that leans
/// `lean` of the band's zeros a metre across the plate between them.
pub fn lpost() {
    use crate::own::*; let eps = tol().eps();
    let plate = lifted(&[(-10.0, -10.0), (10.0, -10.0), (10.0, 10.0), (-10.0, 10.0)], (-1.0, 0.0), |x, y, z| Point3::new(x, y, z)).unwrap();
    for base in [-0.5, 0.0] { for l in [0.1, 0.2] {
        let post = lifted(&[(0.0, 0.0), (0.0, l), (-0.3, l), (-0.3, -0.3), (l, -0.3), (l, 0.0)], (base, 1.0), |x, y, z| Point3::new(x, y, z)).unwrap();
        let Ok(topo::BooleanResult::Body(u)) = topo::union(&plate, &post, tol()) else { println!("no body"); continue }; let b = u.body; let s = soup(&b);
        for (gx, gy) in [(3.0, -3.0), (-3.0, 3.0), (3.0, -2.0), (-3.0, 2.0), (4.0, -1.5), (3.0, 3.0), (-3.0, -3.0), (3.0, 0.0)] { for sg in [1.0, -1.0] {
            println!("base {base} sides {l} lean ({gx}, {gy}) normal {sg} | {}", judge(&b, &s, v3(0.0, 0.0, 0.0), v3(gx * eps, gy * eps, 1.0) * sg)); } } } }
}
