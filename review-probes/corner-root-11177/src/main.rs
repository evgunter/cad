//! Fuzz of a moved plane's corners against the body cut at the moved plane.
//! One line per case; the same seeds on every tree.
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop, SketchPlane};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{brick, finished, loft_body_construction, prism_at};
use topo::{AtRestBody, Body, FaceKey};

const STATIONS_107: [(f64, f64); 6] = [(-1.0, 0.97), (-0.655, 0.898), (-0.139, 1.012), (0.221, 1.214), (0.5, 1.165), (0.814, 1.119)];
const POSE_107: (f64, f64, f64, f64, f64) = (0.344, 0.665, -0.917, 0.309, 0.675);
const DEG_107: usize = 3;
#[cfg(not(feature = "old"))]
#[path = "/root/probe/src/tori.rs"]
mod tori;
struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        // three decimals, so a case can be written down
        ((a + (b - a) * self.u()) * 1000.0).round() / 1000.0
    }
}
type B = AtRestBody<f64>;
fn loft(st: &[(f64, f64)], sq: bool, degree: usize, tol: Tol) -> Option<B> {
    let loops: Vec<_> = st
        .iter()
        .map(|&(_, w)| {
            let s = if sq { [(-w, -w), (w, -w), (w, w), (-w, w)] } else { [(-1.0, -1.0), (1.0, -1.0), (1.0, w), (-1.0, w)] };
            vec![ProfileLoop::polygon(s.map(|(x, y)| Point2::new(x, y)))]
        })
        .collect();
    let places: Vec<_> = st.iter().map(|&(z, _)| SketchPlane::xy_at(Point3::new(0.0, 0.0, z))).collect();
    #[cfg(not(feature = "old"))]
    let b = loft_body_construction::<f64>(&loops, &places, &sweep::LoftMatch::InOrder, degree, tol).ok()?;
    #[cfg(feature = "old")]
    let b = loft_body_construction::<f64>(&loops, &places, degree, tol).ok()?;
    Some(finished("the loft", b.body, tol))
}
fn prism(ps: [(f64, f64); 4], z0: f64, h: f64, tol: Tol) -> B {
    finished("prism", prism_at(ps.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(), z0, h, tol), tol)
}
fn fin(g: Result<topo::BooleanResult<f64>, topo::BooleanError>, tol: Tol) -> Result<B, String> {
    let g = g.map_err(|e| format!("BOOL {}", short(&e)))?;
    let b = (*g.body().ok_or("BOOL empty".to_string())?.body).clone();
    Ok(finished("cut", b, tol))
}
fn short(e: &impl std::fmt::Debug) -> String {
    format!("{e:?}").chars().take(420).collect::<String>().replace('\n', " ")
}
fn plane_face(b: &Body<f64>, is: impl Fn(Point3<f64>, Vec3<f64>) -> bool) -> Vec<FaceKey> {
    b.faces().map(|(f, _)| f).filter(|&f| matches!(b.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if is(frame.origin(), frame.axis()))).collect()
}
fn vol(b: &B, tol: Tol) -> Option<(f64, f64)> {
    let m = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).ok()?.enclosure;
    Some((m.volume, m.volume_pad + m.surface_area * 1e-9 + 1e-12))
}
fn pts(b: &B) -> Vec<Point3<f64>> {
    b.vertex_points().map(|(_, p)| p).collect()
}
fn compare(got: &B, want: &B, tol: Tol) -> String {
    let n = |b: &B| (b.vertices().count(), b.edges().count(), b.faces().count());
    let (Some(g), Some(w)) = (vol(got, tol), vol(want, tol)) else { return "NOMEASURE".into() };
    let dv = (g.0 - w.0).abs();
    let (pg, pw) = (pts(got), pts(want));
    let far = |a: &[Point3<f64>], b: &[Point3<f64>]| a.iter().map(|p| b.iter().map(|q| (*p - *q).norm()).fold(9e9, f64::min)).fold(0.0, f64::max);
    let h = far(&pg, &pw).max(far(&pw, &pg));
    if dv > g.1 + w.1 || n(got) != n(want) || h > 1e-7 {
        let census = one(|| topo::validate_pseudomanifold(got, &topo::ContactRecords::default(), tol).map_err(|e| short(&e))).and_then(|x| x);
        let what = if dv > g.1 + w.1 { "WRONGVOL" } else { "CELLS" };
        return format!("{what} {} vs {} n{:?} {:?} h {h:.2e} census {census:?}", g.0, w.0, n(got), n(want));
    }
    "OK".into()
}
fn one<X>(f: impl FnOnce() -> X) -> Result<X, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|p| {
        let s = p.downcast_ref::<String>().cloned().or(p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        format!("PANIC {}", s.chars().take(200).collect::<String>().replace('\n', " "))
    })
}
fn report(tag: &str, body: &Result<B, String>, got: impl FnOnce(&B) -> Result<B, String>, want: impl FnOnce() -> Result<B, String>, tol: Tol) {
    let line = match body {
        Err(e) => format!("NOBODY {e}"),
        Ok(b) => {
            let g = one(|| got(b)).and_then(|x| x);
            let w = one(want).and_then(|x| x);
            match (g, w) {
                (Ok(g), Ok(w)) => one(|| compare(&g, &w, tol)).unwrap_or_else(|e| e),
                (Ok(_), Err(w)) => format!("MOVED-NODIRECT {w}"),
                (Err(g), Ok(w)) => format!("REFUSED(n{:?}->{:?}) {g}", (b.vertices().count(), b.edges().count(), b.faces().count()), (w.vertices().count(), w.edges().count(), w.faces().count())),
                (Err(g), Err(w)) => format!("BOTHREFUSE {g} // {w}"),
            }
        }
    };
    println!("{tag} | {line}");
}
fn offs(b: &B, faces: &[FaceKey], d: f64, tol: Tol) -> Result<B, String> {
    let mut m = (**b).clone();
    topo::replace_faces_offset(&mut m, faces, d, tol, geom_core::WorkAllowance::ONE).map_err(|e| short(&e))?;
    Ok(finished("moved", m, tol))
}
fn together(b: &B, moves: &[(FaceKey, f64)], tol: Tol) -> Result<B, String> {
    let mut m = (**b).clone();
    let mut all: Vec<(topo::SurfaceKey, topo::ChartMove<f64>)> = Vec::new();
    for (f, face) in b.faces() {
        match all.iter_mut().find(|x| x.0 == face.surface) {
            Some(x) => x.1.faces.push(f),
            None => all.push((face.surface, topo::ChartMove { faces: vec![f], distance: moves.iter().find(|(g, _)| *g == f).map_or(0.0, |x| x.1) })),
        }
    }
    let all: Vec<_> = all.into_iter().map(|x| x.1).collect();
    topo::offset_surfaces_together(&mut m, &all, geom_core::Band::linear(tol).unwrap(), tol, geom_core::WorkAllowance::ONE).map_err(|e| short(&e))?;
    Ok(finished("moved", m, tol))
}
/// Random stations: several humps.
fn stations(r: &mut R, sq: bool) -> Vec<(f64, f64)> {
    let n = 5 + (r.u() * 6.0) as usize;
    let mut z = -1.0;
    let mut v = Vec::new();
    for _ in 0..n {
        v.push((z, if sq { r.r(0.9, 1.25) } else { r.r(0.85, 1.3) }));
        z = ((z + r.r(0.15, 2.0 * 2.0 / n as f64)) * 1000.0).round() / 1000.0;
    }
    v
}
/// w(z) of the loft's `+y` wall, tabulated from the wall itself.
fn wall_table(b: &B, w0: f64) -> Vec<(f64, f64)> {
    for (f, _) in b.faces() {
        let Ok(s) = b.face_surface(f) else { continue };
        let geom::Surface::Nurbs(n) = s else { continue };
        let ((u0, u1), (v0, v1)) = (n.knots_u_f64_interim().domain(), n.knots_v_f64_interim().domain());
        for swap in [false, true] {
            let at = |k: usize| {
                let t = k as f64 / 4000.0;
                if swap { s.eval(u0 + (u1 - u0) * t, 0.5 * (v0 + v1)) } else { s.eval(0.5 * (u0 + u1), v0 + (v1 - v0) * t) }
            };
            let (a, z) = (at(0), at(4000));
            let (a, _z) = if a.z < z.z { (a, z) } else { (z, a) };
            if (a.z + 1.0).abs() < 1e-6 && (a.y - w0).abs() < 1e-6 && a.x.abs() < 1e-6 {
                let mut v: Vec<_> = (0..=4000).map(|k| { let p = at(k); (p.z, p.y) }).collect();
                v.sort_by(|a, b| a.0.total_cmp(&b.0));
                return v;
            }
        }
    }
    panic!("no wall")
}
struct Ideal { volume: f64, sig: Vec<u8>, corners: Vec<Point3<f64>> }
/// The body {-0.9<x<c, -0.5<y<min(w(z), t(x)), z0<z<z1} from the table alone.
fn ideal(w: &[(f64, f64)], (y0, s): (f64, f64), c: f64, (z0, z1): (f64, f64)) -> Ideal {
    let at = |z: f64| { let k = w.partition_point(|p| p.0 < z).clamp(1, w.len() - 1); let (a, b) = (w[k - 1], w[k]); a.1 + (b.1 - a.1) * (z - a.0) / (b.0 - a.0) };
    let t = |x: f64| y0 + s * x;
    let n = 4000;
    let mut volume = 0.0;
    let mut corners = Vec::new();
    let mut sig = Vec::new();
    // int over x of min(w, t(x)) + .5, in closed form per z
    let area = |z: f64| {
        let w = at(z);
        let xs = ((w - y0) / s).clamp(-0.9, c);
        let below = |a: f64, b: f64| y0 * (b - a) + s * (b * b - a * a) / 2.0;
        let top = if s > 0.0 { below(-0.9, xs) + w * (c - xs) } else { w * (xs + 0.9) + below(xs, c) };
        top + 0.5 * (c + 0.9)
    };
    let h = (z1 - z0) / n as f64;
    for k in 0..n { let a = z0 + h * k as f64; volume += h / 6.0 * (area(a) + 4.0 * area(a + h / 2.0) + area(a + h)); }
    for x in [-0.9, c] {
        let g = |z: f64| at(z) - t(x);
        sig.push(u8::from(g(z0) > 0.0));
        let mut m = 0;
        for k in 0..n {
            let (a, b) = (z0 + h * k as f64, z0 + h * (k + 1) as f64);
            if (g(a) > 0.0) != (g(b) > 0.0) { m += 1; let z = a + h * g(a) / (g(a) - g(b)); corners.push(Point3::new(x, t(x), z)); }
        }
        sig.push(m);
    }
    for z in [z0, z1] {
        let x = (at(z) - y0) / s;
        let on = x > -0.9 && x < c;
        sig.push(u8::from(on));
        if on { corners.push(Point3::new(x, at(z), z)); }
    }
    Ideal { volume, sig, corners }
}
/// Many bodies, many moves each, against [`ideal`].
fn fuzz(lo: u64, hi: u64, tol: Tol) {
    for seed in lo..hi {
        let mut r = R(seed.wrapping_mul(7919).wrapping_add(13));
        let n = 5 + (r.u() * 4.0) as usize;
        let mut z = -1.0;
        let mut st = Vec::new();
        for _ in 0..n { st.push((z, r.r(0.88, 1.25))); z = ((z + r.r(0.2, 3.6 / n as f64)) * 1000.0).round() / 1000.0; }
        let deg = 2 + (r.u() * 2.0) as usize;
        let top_z = st.last().unwrap().0;
        let s = r.r(0.05, 0.4) * if r.u() < 0.3 { -1.0 } else { 1.0 };
        let whole = match one(|| loft(&st, false, deg, tol)) { Ok(Some(w)) => w, e => { println!("F {seed} | NOLOFT {}", e.err().unwrap_or_default()); continue } };
        let table = wall_table(&whole, st[0].1);
        let at = |z: f64| table[table.partition_point(|p| p.0 < z).min(table.len() - 1)].1;
        let (z0, z1) = (r.r(-0.95, -0.1), r.r(0.2, top_z - 0.05));
        if z1 <= z0 + 0.1 { println!("F {seed} | NOPOSE"); continue }
        // the corner at zc, at x = c
        let mut pose = None;
        for _ in 0..40 {
            let (zc, c) = (r.r(z0 + 0.05, z1 - 0.05), r.r(-0.3, 0.7));
            let y0 = ((at(zc) - s * c) * 1000.0).round() / 1000.0;
            let i = ideal(&table, (y0, s), c, (z0, z1));
            if i.sig[3] >= 1 && y0 - 0.9 * s.abs() > 0.3 { pose = Some((c, y0)); break }
        }
        let Some((c, y0)) = pose else { println!("F {seed} | NOPOSE"); continue };
        let t = |x: f64| y0 + s * x;
        let tag = format!("F {seed} st={st:?} deg={deg} s={s} y0={y0} z=({z0},{z1}) c={c}");
        let body = one(|| fin(topo::intersect(&whole, &prism([(-0.9, -0.5), (c, -0.5), (c, t(c)), (-0.9, t(-0.9))], z0, z1 - z0, tol), tol), tol)).and_then(|x| x);
        let body = match body { Ok(b) => b, Err(e) => { println!("{tag} | NOBODY {e}"); continue } };
        let was = ideal(&table, (y0, s), c, (z0, z1));
        let end = plane_face(&body, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.9999);
        let top = plane_face(&body, |_, n| n.x.abs() > 0.03 && n.y.abs() > 0.5);
        for k in 0..12 {
            let kind = ["end", "top", "two"][k % 3];
            let wild = r.u() < 0.1;
            let keep = r.u() < 0.75;
            let mut draw = (0.0, 0.0);
            for _ in 0..30 {
                let (d, rise) = (r.r(-0.9, 0.5), r.r(-0.12, 0.12));
                let (d, rise) = if wild { (d * 0.01, rise * 0.01) } else { (d, rise) };
                draw = match kind { "end" => (d, 0.0), "top" => (0.0, rise), _ => (d, rise) };
                if c + d < -0.85 || c + d > 0.98 { continue; }
                if !keep || ideal(&table, (y0 + draw.1, s), c + d, (z0, z1)).sig == was.sig { break; }
            }
            let (d, rise) = draw;
            if c + d < -0.85 || c + d > 0.98 { continue; }
            let cos = (1.0 + s * s).sqrt();
            let clock = std::time::Instant::now();
            let got = one(|| match kind {
                "end" => offs(&body, &end, d, tol),
                "top" => offs(&body, &top, rise / cos, tol),
                _ => {
                    let mut mv: Vec<_> = end.iter().map(|&f| (f, d)).collect();
                    mv.extend(top.iter().map(|&f| (f, rise / cos)));
                    together(&body, &mv, tol)
                }
            }).and_then(|x| x);
            let want = ideal(&table, (y0 + rise, s), c + d, (z0, z1));
            let same = if want.sig == was.sig { "SAME" } else { "DIFF" };
            let line = match got {
                Err(e) => format!("{same} REFUSED {e}"),
                Ok(g) => {
                    let m = topo::mass_properties(&g, tol, topo::test_support::resolution(1e-4)).map(|m| m.enclosure);
                    let far = want.corners.iter().map(|p| pts(&g).iter().map(|q| (*p - *q).norm()).fold(9e9, f64::min)).fold(0.0, f64::max);
                    match m {
                        Err(e) => format!("{same} NOMEASURE {}", short(&e)),
                        Ok(m) => {
                            let dv = (m.volume - want.volume).abs();
                            let bad = dv > m.volume_pad + 3e-6 || far > 2e-3 || same == "DIFF";
                            format!("{same} {} vol {} ideal {} dv {dv:.1e} pad {:.1e} far {far:.1e}", if bad { "WRONG" } else { "OK" }, m.volume, want.volume, m.volume_pad)
                        }
                    }
                }
            };
            println!("{tag} {kind}.{k} d={d} rise={rise} sig {:?}->{:?} | {line} [{}ms]", was.sig, want.sig, clock.elapsed().as_millis());
        }
    }
}
/// A roof of two planes over a domed wall: each plane meets the dome in a
/// closed loop, and an edge holds its arc. Both planes, or one, are moved.
fn dome(tol: Tol) {
    let st = [(-1.0, 0.8), (0.0, 1.0), (1.0, 0.8)];
    let loops: Vec<_> = st.iter().map(|&(_, w): &(f64, f64)| vec![profile::test_support::bulge_loop(vec![
        (Point2::new(-1.0, -1.0), 0.0), (Point2::new(1.0, -1.0), 0.0), (Point2::new(1.0, w), 0.25), (Point2::new(-1.0, w), 0.0)])]).collect();
    let places: Vec<_> = st.iter().map(|&(z, _)| SketchPlane::xy_at(Point3::new(0.0, 0.0, z))).collect();
    #[cfg(not(feature = "old"))]
    let b = loft_body_construction::<f64>(&loops, &places, &sweep::LoftMatch::InOrder, 2, tol).expect("dome");
    #[cfg(feature = "old")]
    let b = loft_body_construction::<f64>(&loops, &places, 2, tol).expect("dome");
    let whole = finished("dome", b.body, tol);
    let s = 0.1_f64;
    let cos = (1.0 + s * s).sqrt();
    // left plane y = y0 + a + s x, right plane y = y0 + b - s x
    let roof = |a: f64, b: f64| -> Result<B, String> {
        let (l, r) = (1.15 + a, 1.15 + b);
        let x = (r - l) / (2.0 * s);
        one(|| fin(topo::subtract(&whole, &finished("roof", prism_at(vec![
            (Point2::new(-3.0, l - 3.0 * s), 0.0), (Point2::new(x, l + s * x), 0.0), (Point2::new(3.0, r - 3.0 * s), 0.0),
            (Point2::new(3.0, 5.0), 0.0), (Point2::new(-3.0, 5.0), 0.0)], -3.0, 6.0, tol), tol), tol), tol)).and_then(|x| x)
    };
    let body = roof(0.0, 0.0);
    for (a, b) in [(-0.02, 0.0), (0.01, 0.0), (-0.02, -0.02), (0.005, 0.005), (0.02, 0.02), (0.04, 0.04), (0.02, 0.01), (0.02, -0.01), (-0.02, 0.01), (-0.01, -0.03)] {
        report(&format!("dome a={a} b={b}"), &body, |m| {
            let l = plane_face(m, |_, n| n.y.abs() > 0.5 && n.x * n.y < -0.05);
            let r = plane_face(m, |_, n| n.y.abs() > 0.5 && n.x * n.y > 0.05);
            if b == 0.0 { offs(m, &l, a / cos, tol) } else {
                let mut mv: Vec<_> = l.iter().map(|&f| (f, a / cos)).collect();
                mv.extend(r.iter().map(|&f| (f, b / cos)));
                together(m, &mv, tol)
            }
        }, || roof(a, b), tol);
    }
}
/// Seed 107's pose: the end moved by -0.267 t and the top by 0.112 t together.
fn loss(tol: Tol) {
    let st = STATIONS_107;
    let (s, y0, z0, z1, c) = POSE_107;
    let whole = loft(&st, false, DEG_107, tol).expect("loft");
    let arm = |c: f64, rise: f64| -> Result<B, String> {
        let t = |x: f64| y0 + s * x + rise;
        one(|| fin(topo::intersect(&whole, &prism([(-0.9, -0.5), (c, -0.5), (c, t(c)), (-0.9, t(-0.9))], z0, z1 - z0, tol), tol), tol)).and_then(|x| x)
    };
    let body = arm(c, 0.0);
    for k in [1.0, 0.8, 0.6, 0.4, 0.2, 0.1] {
        let (d, rise) = (-0.267 * k, 0.112 * k);
        report(&format!("loss t={k}"), &body, |b| {
            let mut mv: Vec<_> = plane_face(b, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.9999).iter().map(|&f| (f, d)).collect();
            mv.extend(plane_face(b, |_, n| n.x.abs() > 0.03 && n.y.abs() > 0.5).iter().map(|&f| (f, rise / (1.0 + s * s).sqrt())));
            together(b, &mv, tol)
        }, || arm(c + d, rise), tol);
    }
}
/// An end face just below the top of a hump of the held section, moved out to a
/// second, higher hump past the body.
fn peak(tol: Tol) {
    let st = [(-1.0, 0.9), (-0.6, 1.0), (-0.2, 1.1), (0.2, 1.02), (0.7, 1.2), (1.2, 1.1)];
    let whole = loft(&st, false, 2, tol).expect("loft");
    let t = wall_table(&whole, 0.9);
    let (zp, wp) = t.iter().filter(|p| p.0 < 0.2).copied().fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a });
    let (s, y0) = (0.15, 1.05);
    let cp = (wp - y0) / s;
    println!("peak z {zp} x {cp}");
    for off in [1e-2, 1e-4, 1e-6, 1e-7, 3e-8, 1e-8, 5e-9, 2e-9, 1e-9, 5e-10] {
        for (what, z0, z1) in [("both", -0.9, 0.3), ("one", -0.9, zp)] {
            let arm = |c: f64| -> Result<B, String> {
                let top = |x: f64| y0 + s * x;
                one(|| fin(topo::intersect(&whole, &prism([(-0.9, -0.5), (c, -0.5), (c, top(c)), (-0.9, top(-0.9))], z0, z1 - z0, tol), tol), tol)).and_then(|x| x)
            };
            let c = cp - off;
            let body = arm(c);
            for d in [0.05, 0.3] {
                report(&format!("peak {what} off={off:e} d={d}"), &body, |b| offs(b, &plane_face(b, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.9999), d, tol), || arm(c + d), tol);
            }
        }
    }
}
/// A bore between the old end plane and the moved one; a mitre's strut held
/// under a tilted cap that it crosses more than once.
fn extra(part: u64, tol: Tol) {
    if part == 0 {
        let st = [(-1.0, 0.8), (-0.8, 1.1), (-0.6, 1.2), (-0.3, 1.17), (0.0, 1.13), (0.5, 1.07), (1.0, 1.0)];
        let whole = loft(&st, false, 2, tol).expect("loft");
        // a square bore along y about x = 0.1, z = 0.6, through both skins
        let bore = finished("bore", brick::<f64>((0.05, 0.15), (-3.0, 3.0), (0.55, 0.65), tol), tol);
        let arm = |c: f64| -> Result<B, String> {
            let t = |x: f64| 1.125 + 0.15 * x;
            one(|| {
                let a = fin(topo::intersect(&whole, &prism([(-0.9, -0.5), (c, -0.5), (c, t(c)), (-0.9, t(-0.9))], -0.5, 1.4, tol), tol), tol)?;
                fin(topo::subtract(&a, &bore, tol), tol)
            }).and_then(|x| x)
        };
        let body = arm(0.4);
        for d in [-0.1, -0.2, -0.3, -0.4, -0.6, 0.05] {
            report(&format!("bore d={d}"), &body, |b| offs(b, &plane_face(b, |p, n| (p.x - 0.4).abs() < 1e-9 && n.x.abs() > 0.9999), d, tol), || arm(0.4 + d), tol);
        }
    } else {
        // half-widths that fall fast and wave: the strut (w, w, z) under x + y + q z = k
        let st = [(-1.0, 1.0), (-0.6, 1.15), (-0.2, 0.95), (0.2, 1.1), (0.6, 0.9), (1.0, 1.05)];
        let whole = loft(&st, true, 2, tol).expect("loft");
        let q = 0.35;
        let cut = |k: f64| -> Result<B, String> {
            // the half-space x + y + q z > k as a turned slab
            let n = Vec3::new(1.0, 1.0, q).normalize();
            let u = Vec3::new(1.0, -1.0, 0.0).normalize();
            let v = n.cross(u);
            let o = Point3::origin() + n * (k / (2.0 + q * q).sqrt());
            let plane = SketchPlane::from_frame(geom_core::test_support::rigid(&geom_core::Affine3::from_parts(geom_core::Mat3::from_cols(u, v, n), o - Point3::origin()), tol));
            let slab = finished("slab", sweep::test_support::prism_on(plane, [(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(), 4.0, tol), tol);
            one(|| fin(topo::subtract(&whole, &slab, tol), tol)).and_then(|x| x)
        };
        for k in [2.05, 2.15, 1.95] {
            let body = cut(k);
            for d in [-0.15, -0.08, -0.03, 0.03, 0.08] {
                report(&format!("mitre k={k} d={d}"), &body, |b| offs(b, &plane_face(b, |_, n| n.x.abs() > 0.3 && n.y.abs() > 0.3), d / (2.0 + q * q).sqrt(), tol), || cut(k + d), tol);
            }
        }
    }
}
/// The kept held edge rises past the moved plane again BEYOND the first root:
/// a hump at z = -0.6 between the moved and the old height.
fn hump(tol: Tol) {
    let sets: [&[(f64, f64)]; 3] = [
        &[(-1.0, 0.8), (-0.65, 1.09), (-0.3, 0.88), (0.1, 1.0), (0.4, 1.2), (0.55, 0.8), (1.0, 0.7)],
        &[(-1.0, 0.8), (-0.65, 1.12), (-0.3, 0.88), (0.0, 1.0), (0.4, 1.25), (0.5, 0.75), (1.0, 0.7)],
        &[(-1.0, 0.8), (-0.65, 1.05), (-0.3, 0.88), (0.1, 1.0), (0.4, 1.2), (0.9, 1.25), (1.4, 1.2)],
    ];
    for (i, st) in sets.iter().enumerate() {
        let whole = loft(st, false, 2, tol).expect("loft");
        let t = wall_table(&whole, st[0].1);
        let s = 0.3;
        let y0 = 1.0;
        // old end plane at c, where the top is at height hw
        let hw = 1.07;
        let z1 = t.iter().filter(|p| p.0 > 0.0 && p.0 < 0.6).copied().fold((0.0, 0.0), |a, b| if b.1 > a.1 { b } else { a }).0;
        for (z, w) in t.iter().step_by(200) { print!("({z:.2},{w:.3}) "); }
        println!();
        let arm = |c: f64| -> Result<B, String> {
            let top = |x: f64| y0 + s * x;
            one(|| fin(topo::intersect(&whole, &prism([(-0.9, -0.5), (c, -0.5), (c, top(c)), (-0.9, top(-0.9))], -0.97, z1 + 0.97, tol), tol), tol)).and_then(|x| x)
        };
        let c = (hw - y0) / s;
        let body = arm(c);
        for wn in [1.06, 1.04, 1.03, 1.02, 1.01, 1.0, 0.98, 0.96, 0.94] {
            let d = (wn - y0) / s - c;
            let tag = format!("hump {i} z1={z1:.3} top at the end {hw}->{wn}");
            if let Ok(b) = &body {
                let mut m = (**b).clone();
                let f = plane_face(b, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.9999);
                let r = topo::replace_faces_offset(&mut m, &f, d, tol, geom_core::WorkAllowance::ONE).map_err(|e| short(&e));
                println!("{tag} door {:?}", r.as_ref().map(|_| ()));
                if r.is_ok() {
                    println!("  geometric {}", one(|| topo::validate_geometric(&m, tol).map_err(|e| short(&e))).map_or_else(|e| e, |r| format!("{r:?}")));
                    println!("  pseudomanifold {}", one(|| topo::validate_pseudomanifold(&m, &topo::ContactRecords::default(), tol).map(|_| ()).map_err(|e| short(&e))).map_or_else(|e| e, |r| format!("{r:?}")));
                }
            }
            report(&tag, &body, |b| offs(b, &plane_face(b, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.9999), d, tol), || arm(c + d), tol);
        }
    }
}
/// The mitre whose strut rises past the moved cap again beyond the root.
fn strut(tol: Tol) {
    let st = [(-1.0, 1.0), (-0.6, 1.15), (-0.2, 0.95), (0.2, 1.1), (0.6, 0.9), (1.0, 1.05)];
    let whole = loft(&st, true, 2, tol).expect("loft");
    let q = 0.35;
    let l = (2.0f64 + q * q).sqrt();
    let t = wall_table(&whole, 1.0);
    let h: Vec<(f64, f64)> = t.iter().map(|&(z, w)| (z, 2.0 * w + q * z)).collect();
    for i in 1..h.len() - 1 {
        if (h[i].1 - h[i - 1].1) * (h[i + 1].1 - h[i].1) < 0.0 { println!("strut height turns at z {:.4} height {:.6}", h[i].0, h[i].1); }
    }
    let cut = |k: f64| -> Result<B, String> {
        let n = Vec3::new(1.0, 1.0, q).normalize();
        let u = Vec3::new(1.0, -1.0, 0.0).normalize();
        let v = n.cross(u);
        let o = Point3::origin() + n * (k / l);
        let plane = SketchPlane::from_frame(geom_core::test_support::rigid(&geom_core::Affine3::from_parts(geom_core::Mat3::from_cols(u, v, n), o - Point3::origin()), tol));
        let slab = finished("slab", sweep::test_support::prism_on(plane, [(-4.0, -4.0), (4.0, -4.0), (4.0, 4.0), (-4.0, 4.0)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(), 4.0, tol), tol);
        one(|| fin(topo::subtract(&whole, &slab, tol), tol)).and_then(|x| x)
    };
    let body = cut(2.15);
    for d in [-0.06, -0.07, -0.075, -0.08, -0.085, -0.09, -0.1, -0.12] {
        let k = 2.15 + d;
        let roots: Vec<String> = h.windows(2).filter(|w| (w[0].1 - k) * (w[1].1 - k) <= 0.0).map(|w| format!("{:.4}", w[0].0)).collect();
        println!("k {k:.4} strut crosses the cap at z {roots:?}");
        let face = |b: &B| plane_face(b, |_, n| n.x.abs() > 0.3 && n.y.abs() > 0.3);
        report(&format!("strut d={d}"), &body, |b| offs(b, &face(b), d / l, tol), || cut(k), tol);
        if let Ok(b) = &body && let Ok(m) = one(|| offs(b, &face(b), d / l, tol)).and_then(|x| x) {
            println!("  corners at z {:?}", pts(&m).iter().filter(|p| (p.x - p.y).abs() < 1e-6 && p.x > 0.0).map(|p| format!("{:.4} h {:.6}", p.z, p.x + p.y + q * p.z)).collect::<Vec<_>>());
            println!("  pseudomanifold {:?}", one(|| topo::validate_pseudomanifold(&m, &topo::ContactRecords::default(), tol).map(|_| ()).map_err(|e| short(&e))));
        }
    }
}
/// Outward walks that come back through the old plane first. Each base is a
/// direct cut at `c`, or that cut moved out from further in; the end face goes
/// out to `c + d`. The oracle is [`ideal`], and tier 3 with the census.
fn out(lo: u64, hi: u64, tol: Tol) {
    let check = |tag: &str, body: &Body<f64>, c: f64, to: f64, want: &Ideal, was: &Ideal| -> Option<Body<f64>> {
        let end = plane_face(body, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.9999);
        let mut m = body.clone();
        let r = one(|| topo::replace_faces_offset(&mut m, &end, to - c, tol, geom_core::WorkAllowance::ONE).map_err(|e| short(&e))).and_then(|x| x);
        let same = if want.sig == was.sig { "SAME" } else { "DIFF" };
        if let Err(e) = r { println!("{tag} | {same} REFUSED {e}"); return None }
        let fin = match one(|| finished("moved", m.clone(), tol)) { Ok(f) => f, Err(e) => { println!("{tag} | {same} INVALID {e}"); return None } };
        let census = one(|| topo::validate_pseudomanifold(&fin, &topo::ContactRecords::default(), tol).map_err(|e| short(&e))).and_then(|x| x);
        let Ok(e) = topo::mass_properties(&fin, tol, topo::test_support::resolution(1e-4)).map(|m| m.enclosure) else { println!("{tag} | {same} NOMEASURE"); return None };
        let far = want.corners.iter().map(|p| pts(&fin).iter().map(|q| (*p - *q).norm()).fold(9e9, f64::min)).fold(0.0, f64::max);
        let dv = e.volume - want.volume;
        let bad = dv.abs() > e.volume_pad + 3e-6 || far > 2e-3 || same == "DIFF";
        println!("{tag} | {same} {} vol {} ideal {} dv {dv:.1e} pad {:.1e} far {far:.1e} census {census:?}", if bad { "WRONG" } else { "OK" }, e.volume, want.volume, e.volume_pad);
        Some((*fin).clone())
    };
    let left = |table: &[(f64, f64)], (y0, s): (f64, f64), c: f64, to: f64, z0: f64, z1: f64| -> Option<(f64, bool)> {
        // the deepest x reached on a walk from a corner at c that starts out,
        // returns through c and then reaches `to`; and whether it leaves the slab
        let x: Vec<(f64, f64)> = table.iter().map(|&(z, w)| (z, (w - y0) / s)).collect();
        let mut best: Option<(f64, bool)> = None;
        for i in 1..x.len() {
            if (x[i - 1].1 > c) == (x[i].1 > c) || x[i].0 < z0 || x[i].0 > z1 { continue }
            let up = x[i].1 > c;
            let walk: Vec<(f64, f64)> = if up { x[i..].to_vec() } else { x[..i].iter().rev().copied().collect() };
            let mut low = f64::INFINITY;
            for &(z, v) in &walk {
                if v < c { low = low.min(v) }
                if v >= to { if low < c { let o = z < z0 || z > z1; if best.is_none_or(|b| low < b.0) { best = Some((low, o)) } } break }
            }
        }
        best
    };
    if lo == hi {
        let st = [(-1.0, 0.8), (-0.8, 1.1), (-0.6, 1.2), (-0.3, 1.13), (0.0, 1.15), (0.5, 1.05), (1.0, 1.0)];
        let whole = loft(&st, false, 2, tol).expect("loft");
        let table = wall_table(&whole, 0.8);
        let (y0, s) = (1.125, 0.15);
        for (z, w) in table.iter().step_by(160) { print!("({z:.2},{:.3}) ", (w - y0) / s); }
        println!();
        let t = |x: f64| y0 + s * x;
        for (a, mids) in [(-0.4, [0.0086, 0.05, 0.1])] {
            let base = fin(topo::intersect(&whole, &prism([(-0.9, -0.5), (a, -0.5), (a, t(a)), (-0.9, t(-0.9))], -0.5, 1.4, tol), tol), tol).expect("base");
            let i = |c: f64| ideal(&table, (y0, s), c, (-0.5, 0.9));
            for m in mids {
                println!("sig {:?} {:?} {:?}", i(a).sig, i(m).sig, i(0.4).sig);
                if let Some(b) = check(&format!("chain {a}->{m}"), &base, a, m, &i(m), &i(a)) { check(&format!("chain {m}->0.4 walk {:?}", left(&table, (y0, s), m, 0.4, -0.5, 0.9)), &b, m, 0.4, &i(0.4), &i(m)); }
            }
        }
    }
    for seed in lo..hi {
        let mut r = R(seed.wrapping_mul(104729).wrapping_add(7));
        let n = 6 + (r.u() * 4.0) as usize;
        let mut z = -1.0;
        let mut st = Vec::new();
        for _ in 0..n { st.push((z, r.r(0.9, 1.22))); z = ((z + r.r(0.2, 3.6 / n as f64)) * 1000.0).round() / 1000.0; }
        let deg = 2 + (r.u() * 2.0) as usize;
        let top_z = st.last().unwrap().0;
        let whole = match one(|| loft(&st, false, deg, tol)) { Ok(Some(w)) => w, _ => { println!("O {seed} | NOLOFT"); continue } };
        let table = wall_table(&whole, st[0].1);
        for part in 0..3 {
            let mut pose = None;
            for _ in 0..4000 {
                let s = r.r(0.08, 0.4) * if r.u() < 0.3 { -1.0 } else { 1.0 };
                let (z0, z1) = (r.r(-0.95, 0.0), r.r(0.1, top_z - 0.05));
                if z1 < z0 + 0.15 { continue }
                let (c, y0) = (r.r(-0.6, 0.6), r.r(0.95, 1.15));
                let to = r.r(c + 0.02, 0.98);
                if to <= c + 0.01 || y0 - 0.9 * s.abs() < 0.3 { continue }
                let Some((low, outside)) = left(&table, (y0, s), c, to, z0, z1) else { continue };
                let (was, want) = (ideal(&table, (y0, s), c, (z0, z1)), ideal(&table, (y0, s), to, (z0, z1)));
                // half of them at the same topology, some through the back face
                let ok = match part { 0 => was.sig == want.sig, 1 => low < -0.95, _ => true };
                if ok { pose = Some((s, z0, z1, c, y0, to, low, outside, was, want)); break }
            }
            let Some((s, z0, z1, c, y0, to, low, outside, was, want)) = pose else { println!("O {seed}.{part} | NOPOSE"); continue };
            let t = |x: f64| y0 + s * x;
            let tag = format!("O {seed}.{part} st={st:?} deg={deg} s={s} y0={y0} z=({z0},{z1}) c={c}->{to} low={low:.3} outside={outside} sig {:?}->{:?}", was.sig, want.sig);
            match one(|| fin(topo::intersect(&whole, &prism([(-0.9, -0.5), (c, -0.5), (c, t(c)), (-0.9, t(-0.9))], z0, z1 - z0, tol), tol), tol)).and_then(|x| x) {
                Ok(b) => { check(&tag, &b, c, to, &want, &was); }
                Err(e) => println!("{tag} | NOBODY {e}"),
            }
        }
    }
}
/// Moved out twice: cut at `a`, moved to `m`, moved on to `to`, where the
/// second walk goes back through `m` first (down to `low`). Part 0 stays in
/// the slab, part 1 ends the slab before the root, parts 2 and 3 stand a bore
/// in the trough, inside it and across the section.
fn chain(lo: u64, hi: u64, tol: Tol) {
    let mv = |b: &Body<f64>, c: f64, to: f64| -> Result<Body<f64>, String> {
        let end = plane_face(b, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.9999);
        let mut m = b.clone();
        one(|| topo::replace_faces_offset(&mut m, &end, to - c, tol, geom_core::WorkAllowance::ONE).map_err(|e| short(&e))).and_then(|x| x)?;
        Ok(m)
    };
    for seed in lo..hi {
        let mut r = R(seed.wrapping_mul(15485863).wrapping_add(3));
        let n = 6 + (r.u() * 4.0) as usize;
        let mut z = -1.0;
        let mut st = Vec::new();
        for _ in 0..n { st.push((z, r.r(0.9, 1.22))); z = ((z + r.r(0.2, 3.6 / n as f64)) * 1000.0).round() / 1000.0; }
        let deg = 2 + (r.u() * 2.0) as usize;
        let top_z = st.last().unwrap().0;
        let whole = match one(|| loft(&st, false, deg, tol)) { Ok(Some(w)) => w, _ => { println!("C {seed} | NOLOFT"); continue } };
        let table = wall_table(&whole, st[0].1);
        for part in 0..4 {
            let mut pose = None;
            for _ in 0..20000 {
                let s = r.r(0.08, 0.4) * if r.u() < 0.3 { -1.0 } else { 1.0 };
                let (z0, z1, a, y0) = (r.r(-0.95, 0.0), r.r(0.1, top_z - 0.05), r.r(-0.8, 0.4), r.r(0.95, 1.15));
                if z1 < z0 + 0.15 || y0 - 0.9 * s.abs() < 0.3 { continue }
                let x: Vec<(f64, f64)> = table.iter().map(|&(z, w)| (z, (w - y0) / s)).collect();
                let hit: Vec<usize> = (1..x.len()).filter(|&i| x[i].0 > z0 && x[i].0 < z1 && (x[i - 1].1 > a) != (x[i].1 > a)).collect();
                let [i] = hit[..] else { continue };
                let walk: Vec<(f64, f64)> = if x[i].1 > a { x[i..].to_vec() } else { x[..i].iter().rev().copied().collect() };
                let m = r.r(a + 0.01, 0.8);
                let to = r.r(m + 0.01, 0.98);
                if m <= a || to <= m { continue }
                let Some(jm) = walk.iter().position(|p| p.1 >= m) else { continue };
                let Some(jt) = walk.iter().position(|p| p.1 >= to) else { continue };
                if !(walk[jm].0 > z0 && walk[jm].0 < z1) { continue }
                let deep = walk[jm..jt].iter().copied().fold((0.0, 9e9), |b, p| if p.1 < b.1 { p } else { b });
                let floor = if part >= 2 { m - 0.06 } else { m - 0.003 };
                if deep.1 > floor || deep.1 < a { continue }
                let inside = walk[jt].0 > z0 && walk[jt].0 < z1;
                if (part == 1) == inside || (part >= 2 && !(deep.0 > z0 + 0.05 && deep.0 < z1 - 0.05)) { continue }
                pose = Some((s, z0, z1, a, y0, m, to, deep, jm, walk[jt].0));
                break
            }
            let Some((s, z0, z1, a, y0, m, to, deep, _, zt)) = pose else { println!("C {seed}.{part} | NOPOSE"); continue };
            let t = |x: f64| y0 + s * x;
            let tag = format!("C {seed}.{part} st={st:?} deg={deg} s={s} y0={y0} z=({z0},{z1}) {a}->{m}->{to} trough z {:.3} x {:.3} root z {zt:.3}", deep.0, deep.1);
            let cut = |c: f64| one(|| fin(topo::intersect(&whole, &prism([(-0.9, -0.5), (c, -0.5), (c, t(c)), (-0.9, t(-0.9))], z0, z1 - z0, tol), tol), tol)).and_then(|x| x);
            let mid = match cut(a).and_then(|b| mv(&b, a, m)) { Ok(b) => b, Err(e) => { println!("{tag} | FIRST {e}"); continue } };
            let bore = (part >= 2).then(|| {
                let w = 0.008;
                // inside the lens the trough cuts off, or across the section
                let x = if part == 2 { 0.5 * (deep.1 + m) } else { deep.1 };
                finished("bore", brick::<f64>((x - w, x + w), (-3.0, 3.0), (deep.0 - w, deep.0 + w), tol), tol)
            });
            let mid = match &bore {
                None => mid,
                Some(k) => match one(|| finished("mid", mid, tol)).and_then(|b| one(|| fin(topo::subtract(&b, k, tol), tol)).and_then(|x| x)) { Ok(b) => (*b).clone(), Err(e) => { println!("{tag} | NOBORE {e}"); continue } },
            };
            let line = match mv(&mid, m, to) {
                Err(e) => format!("REFUSED {e}"),
                Ok(g) => match one(|| finished("moved", g, tol)) {
                    Err(e) => format!("INVALID {e}"),
                    Ok(g) => {
                        let census = one(|| topo::validate_pseudomanifold(&g, &topo::ContactRecords::default(), tol).map_err(|e| short(&e))).and_then(|x| x);
                        let direct = cut(to).and_then(|b| match &bore { None => Ok(b), Some(k) => one(|| fin(topo::subtract(&b, k, tol), tol)).and_then(|x| x) });
                        match direct { Ok(w) => format!("{} census {census:?}", one(|| compare(&g, &w, tol)).unwrap_or_else(|e| e)), Err(e) => format!("BUILT, NODIRECT {e} census {census:?}") }
                    }
                },
            };
            println!("{tag} | {line}");
        }
    }
}
/// Outward walks over two or more troughs that go back through the old plane.
/// Cut at `a`, moved to `m`, moved to `to`. The oracle needs no Boolean and
/// reads the move as the face's own: before the root the wall bounds the body,
/// past it the end face stands whole, whatever the wall does there.
fn troughs(lo: u64, hi: u64, tol: Tol) {
    let mv = |b: &Body<f64>, c: f64, to: f64| -> Result<Body<f64>, String> {
        let end = plane_face(b, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.9999);
        let mut m = b.clone();
        one(|| topo::replace_faces_offset(&mut m, &end, to - c, tol, geom_core::WorkAllowance::ONE).map_err(|e| short(&e))).and_then(|x| x)?;
        Ok(m)
    };
    for seed in lo..hi {
        let mut r = R(seed.wrapping_mul(32452843).wrapping_add(11));
        let n = 9 + (r.u() * 5.0) as usize;
        let (noise, fall, flip) = (r.r(0.03, 0.12), r.r(0.05, 0.25), r.u() < 0.5);
        let mut st: Vec<(f64, f64)> = Vec::new();
        for i in 0..n {
            let u = i as f64 / (n - 1) as f64;
            let v = if flip { 1.0 - u } else { u };
            let w = 0.95 + fall * v + noise * (r.u() - 0.5) * 2.0;
            st.push(((-1000.0 + 2400.0 * u + 60.0 * (r.u() - 0.5)).round() / 1000.0, (w * 1000.0).round() / 1000.0));
        }
        st[0].0 = -1.0;
        let deg = 2 + (r.u() * 2.0) as usize;
        let top_z = st[n - 1].0;
        let whole = match one(|| loft(&st, false, deg, tol)) { Ok(Some(w)) => w, _ => { println!("T {seed} | NOLOFT"); continue } };
        let table = wall_table(&whole, st[0].1);
        for part in 0..4 {
            let ends = part == 3;
            let mut pose = None;
            for _ in 0..40000 {
                let s = r.r(0.08, 0.4) * if r.u() < 0.3 { -1.0 } else { 1.0 };
                let (z0, z1, a, y0) = (r.r(-0.95, 0.3), r.r(0.1, top_z - 0.05), r.r(-0.8, 0.4), r.r(0.85, 1.15));
                if z1 < z0 + 0.15 || y0 - 0.9 * s.abs() < 0.3 { continue }
                let x: Vec<(f64, f64)> = table.iter().map(|&(z, w)| (z, (w - y0) / s)).collect();
                let hit: Vec<usize> = (1..x.len()).filter(|&i| x[i].0 > z0 && x[i].0 < z1 && (x[i - 1].1 > a) != (x[i].1 > a)).collect();
                let [i] = hit[..] else { continue };
                let up = x[i].1 > a;
                let walk: Vec<(f64, f64)> = if up { x[i..].to_vec() } else { x[..i].iter().rev().copied().collect() };
                let (m, to) = (r.r(a + 0.01, 0.8), r.r(a + 0.02, 0.98));
                if to < m + 0.01 { continue }
                let Some(jm) = walk.iter().position(|p| p.1 >= m) else { continue };
                let Some(jt) = walk.iter().position(|p| p.1 >= to) else { continue };
                if !(walk[jm].0 > z0 && walk[jm].0 < z1) { continue }
                let seg = &walk[jm..jt];
                let count = seg.windows(2).filter(|w| w[0].1 >= m && w[1].1 < m).count();
                let low = seg.iter().map(|p| p.1).fold(9e9, f64::min);
                let out = seg.iter().find(|p| p.0 <= z0 || p.0 >= z1);
                let good = if ends { out.is_some_and(|p| p.1 < m - 0.005) } else { count >= 2 && low < m - 0.003 && walk[jt].0 > z0 && walk[jt].0 < z1 };
                if !good || low < a { continue }
                pose = Some((s, z0, z1, a, y0, m, to, count, low, walk[jt].0, up));
                break
            }
            let Some((s, z0, z1, a, y0, m, to, count, low, zt, up)) = pose else { println!("T {seed}.{part} | NOPOSE"); continue };
            let t = |x: f64| y0 + s * x;
            let tag = format!("T {seed}.{part} st={st:?} deg={deg} s={s} y0={y0} z=({z0},{z1}) {a}->{m}->{to} troughs {count} low {low:.3} root z {zt:.4}");
            let cut = one(|| fin(topo::intersect(&whole, &prism([(-0.9, -0.5), (a, -0.5), (a, t(a)), (-0.9, t(-0.9))], z0, z1 - z0, tol), tol), tol)).and_then(|x| x);
            let mid = match cut { Err(e) => { println!("{tag} | NOBODY {e}"); continue } Ok(b) => match mv(&b, a, m) { Ok(b) => b, Err(e) => { println!("{tag} | FIRST {e}"); continue } } };
            let line = match mv(&mid, m, to) {
                Err(e) => format!("REFUSED {e}"),
                Ok(g) => match one(|| finished("moved", g, tol)) {
                    Err(e) => format!("INVALID {e}"),
                    Ok(g) => {
                        // the wall, lifted out of the way past the root
                        let at = |z: f64| { let k = table.partition_point(|p| p.0 < z).clamp(1, table.len() - 1); let (p, q) = (table[k - 1], table[k]); p.1 + (q.1 - p.1) * (z - p.0) / (q.0 - p.0) };
                        let area = |z: f64| {
                            let past = if up { z > zt } else { z < zt };
                            let w = if past { 9.0 } else { at(z) };
                            let xs = ((w - y0) / s).clamp(-0.9, to);
                            let below = |a: f64, b: f64| y0 * (b - a) + s * (b * b - a * a) / 2.0;
                            (if s > 0.0 { below(-0.9, xs) + if xs < to { w * (to - xs) } else { 0.0 } } else { let xs = if past { to } else { xs }; at(z) * (xs + 0.9) + below(xs, to) }) + 0.5 * (to + 0.9)
                        };
                        let k = 20000;
                        let h = (z1 - z0) / f64::from(k);
                        let ideal: f64 = (0..k).map(|i| h * area(z0 + h * (f64::from(i) + 0.5))).sum();
                        let e = topo::mass_properties(&g, tol, topo::test_support::resolution(1e-5)).map(|m| m.enclosure);
                        let census = one(|| topo::validate_pseudomanifold(&g, &topo::ContactRecords::default(), tol).map_err(|e| short(&e))).and_then(|x| x);
                        let far = pts(&g).iter().map(|q| (*q - Point3::new(to, t(to), zt)).norm()).fold(9e9, f64::min);
                        match e {
                            Err(e) => format!("NOMEASURE {}", short(&e)),
                            Ok(e) => { let dv = e.volume - ideal; format!("{} vol {} ideal {ideal} dv {dv:.1e} pad {:.1e} far {far:.1e} census {census:?}", if dv.abs() > e.volume_pad + 2e-5 || far > 2e-3 { "WRONG" } else { "OK" }, e.volume, e.volume_pad) }
                        }
                    }
                },
            };
            println!("{tag} | {line}");
        }
    }
}
/// Twisted walls: the `+y` side's ends at x = -1 and x = 1 wave by themselves,
/// so a walk along the wall is no curve of `z` alone. One or two planes move.
/// The oracle is the Boolean's direct cut.
fn twist(lo: u64, hi: u64, tol: Tol) {
    for seed in lo..hi {
        let mut r = R(seed.wrapping_mul(49979687).wrapping_add(5));
        let n = 5 + (r.u() * 4.0) as usize;
        let mut z = -1.0;
        let mut st = Vec::new();
        for _ in 0..n { let w = r.r(0.92, 1.18); let k = r.r(-0.12, 0.12); st.push((z, w - k, w + k)); z = ((z + r.r(0.25, 3.6 / n as f64)) * 1000.0).round() / 1000.0; }
        let deg = 2 + (r.u() * 2.0) as usize;
        let top_z = st[n - 1].0;
        let loops: Vec<_> = st.iter().map(|&(_, a, b): &(f64, f64, f64)| vec![profile::test_support::bulge_loop(vec![
            (Point2::new(-1.0, -1.0), 0.0), (Point2::new(1.0, -1.0), 0.0), (Point2::new(1.0, b), 0.0), (Point2::new(-1.0, a), 0.0)])]).collect();
        let places: Vec<_> = st.iter().map(|&(z, _, _)| SketchPlane::xy_at(Point3::new(0.0, 0.0, z))).collect();
        let whole = one(|| {
            #[cfg(not(feature = "old"))]
            let b = loft_body_construction::<f64>(&loops, &places, &sweep::LoftMatch::InOrder, deg, tol).expect("twist");
            #[cfg(feature = "old")]
            let b = loft_body_construction::<f64>(&loops, &places, deg, tol).expect("twist");
            finished("twist", b.body, tol)
        });
        let whole = match whole { Ok(w) => w, Err(e) => { println!("W {seed} | NOLOFT {e}"); continue } };
        let mut made = 0;
        for _ in 0..12 {
            let s = r.r(0.05, 0.4) * if r.u() < 0.3 { -1.0 } else { 1.0 };
            let (z0, z1, c, y0) = (r.r(-0.95, -0.1), r.r(0.2, top_z - 0.05), r.r(-0.3, 0.6), r.r(0.95, 1.12));
            let arm = |c: f64, rise: f64| -> Result<B, String> {
                let t = |x: f64| y0 + s * x + rise;
                one(|| fin(topo::intersect(&whole, &prism([(-0.9, -0.5), (c, -0.5), (c, t(c)), (-0.9, t(-0.9))], z0, z1 - z0, tol), tol), tol)).and_then(|x| x)
            };
            let Ok(body) = arm(c, 0.0) else { continue };
            // a corner of the end, the top and the wall
            if body.vertices().count() < 9 { continue }
            made += 1;
            let end = plane_face(&body, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.9999);
            let top = plane_face(&body, |_, n| n.x.abs() > 0.03 && n.y.abs() > 0.5);
            let cos = (1.0 + s * s).sqrt();
            for k in 0..6 {
                let (d, rise) = (r.r(-0.45, 0.35), if k < 2 { 0.0 } else { r.r(-0.1, 0.1) });
                if c + d < -0.8 || c + d > 0.95 { continue }
                let tag = format!("W {seed}.{made}.{k} st={st:?} deg={deg} s={s} y0={y0} z=({z0},{z1}) c={c} d={d} rise={rise}");
                report(&tag, &Ok(body.clone()), |b| {
                    let mut mv: Vec<_> = end.iter().map(|&f| (f, d)).collect();
                    mv.extend(top.iter().map(|&f| (f, rise / cos)));
                    if rise == 0.0 { offs(b, &end, d, tol) } else { together(b, &mv, tol) }
                }, || arm(c + d, rise), tol);
            }
            if made == 2 { break }
        }
        if made == 0 { println!("W {seed} | NOPOSE") }
    }
}
/// A round-rimmed disc cut by two planes whose common line pierces the rim's
/// torus: a plane's section there is a spiric, marched and no spline wall's.
#[cfg(not(feature = "old"))]
fn ring(lo: u64, hi: u64, tol: Tol) {
    use geom_core::{Affine3, Mat3, Vec2};
    let (big, rim) = (2.0, 0.5);
    let lp = profile::test_support::bulge_loop(vec![(Point2::new(0.0, -rim), 0.0), (Point2::new(big, -rim), 1.0), (Point2::new(big, rim), 0.0), (Point2::new(0.0, rim), 0.0)]);
    let pr = profile::Profile::new(SketchPlane::xy(), vec![lp]).validate(tol).unwrap();
    let disc = sweep::revolve(&pr, sweep::RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, sweep::Revolution::Full, tol).unwrap().body;
    // its axis turned from y onto z
    let turn = Affine3::from_parts(Mat3::from_cols(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, -1.0, 0.0)), Vec3::new(0.0, 0.0, 0.0));
    let disc = finished("disc", topo::transform_rigid(&finished("d", disc, tol), &geom_core::test_support::rigid(&turn, tol)).unwrap(), tol);
    for seed in lo..hi {
        let mut r = R(seed.wrapping_mul(86028121).wrapping_add(17));
        let (rho, th, s) = (r.r(2.08, 2.42), r.r(0.35, 1.2), r.r(-0.8, 0.6));
        let (c, yc) = (rho * th.cos(), rho * th.sin());
        let cut = |c: f64, yo: f64| -> Result<B, String> {
            let t = |x: f64| yo + s * x;
            one(|| fin(topo::intersect(&disc, &prism([(-4.0, -9.0), (c, -9.0), (c, t(c)), (-4.0, t(-4.0))], -2.0, 4.0, tol), tol), tol)).and_then(|x| x)
        };
        let yo = yc - s * c;
        let body = cut(c, yo);
        let cos = (1.0 + s * s).sqrt();
        for k in 0..5 {
            let (d, rise) = (r.r(-0.12, 0.1), r.r(-0.12, 0.1));
            let (d, rise) = match k { 0 => (d, 0.0), 1 => (0.0, rise), _ => (d, rise) };
            let at = ((c + d).powi(2) + (yo + rise + s * (c + d)).powi(2)).sqrt();
            let tag = format!("R {seed}.{k} rho={rho:.3}->{at:.3} s={s} c={c:.4} d={d} rise={rise}");
            report(&tag, &body, |b| {
                let end = plane_face(b, |_, n| n.x.abs() > 0.9999);
                let top = plane_face(b, |_, n| n.y.abs() > 0.5 && (n.x / n.y + s).abs() < 1e-6);
                let mut mv: Vec<_> = end.iter().map(|&f| (f, d)).collect();
                mv.extend(top.iter().map(|&f| (f, rise / cos)));
                if rise == 0.0 { offs(b, &end, d, tol) } else if d == 0.0 { offs(b, &top, rise / cos, tol) } else { together(b, &mv, tol) }
            }, || cut(c + d, yo + rise), tol);
        }
    }
}
/// Two planes nearly parallel (even parts), or one move a thousandth of the
/// other (odd parts), on a strip or a twisted wall. Direct cut as the oracle.
fn thin(lo: u64, hi: u64, tol: Tol) {
    for seed in lo..hi {
        let mut r = R(seed.wrapping_mul(67867967).wrapping_add(29));
        let n = 5 + (r.u() * 4.0) as usize;
        let twist = r.u() < 0.5;
        let mut z = -1.0;
        let mut st = Vec::new();
        for _ in 0..n { let w = r.r(0.92, 1.18); let k = if twist { r.r(-0.1, 0.1) } else { 0.0 }; st.push((z, w - k, w + k)); z = ((z + r.r(0.25, 3.6 / n as f64)) * 1000.0).round() / 1000.0; }
        let deg = 2 + (r.u() * 2.0) as usize;
        let top_z = st[n - 1].0;
        let loops: Vec<_> = st.iter().map(|&(_, a, b): &(f64, f64, f64)| vec![profile::test_support::bulge_loop(vec![
            (Point2::new(-1.0, -1.0), 0.0), (Point2::new(1.0, -1.0), 0.0), (Point2::new(1.0, b), 0.0), (Point2::new(-1.0, a), 0.0)])]).collect();
        let places: Vec<_> = st.iter().map(|&(z, _, _)| SketchPlane::xy_at(Point3::new(0.0, 0.0, z))).collect();
        let whole = match one(|| {
            #[cfg(not(feature = "old"))]
            let b = loft_body_construction::<f64>(&loops, &places, &sweep::LoftMatch::InOrder, deg, tol).expect("thin");
            #[cfg(feature = "old")]
            let b = loft_body_construction::<f64>(&loops, &places, deg, tol).expect("thin");
            finished("thin", b.body, tol)
        }) { Ok(w) => w, Err(e) => { println!("N {seed} | NOLOFT {e}"); continue } };
        let mut made = 0;
        for _ in 0..12 {
            // the top falls steeply from the end face's own top at (c, h)
            let steep = -(10f64.powf(r.r(0.7, 3.3)));
            let near = made == 0;
            let s = if near { steep } else { r.r(0.05, 0.4) };
            let (z0, z1, c, h) = (r.r(-0.95, -0.1), r.r(0.2, top_z - 0.05), r.r(-0.3, 0.6), r.r(0.97, 1.13));
            let arm = |c: f64, h: f64| -> Result<B, String> {
                let ps = if near { vec![(-0.95, -0.5), (c, -0.5), (c, h), (c + (1.7 - h) / s, 1.7), (-0.95, 1.7)] } else { vec![(-0.95, -0.5), (c, -0.5), (c, h), (-0.95, h + s * (-0.95 - c))] };
                one(|| fin(topo::intersect(&whole, &finished("prism", prism_at(ps.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(), z0, z1 - z0, tol), tol), tol), tol)).and_then(|x| x)
            };
            let Ok(body) = arm(c, h) else { continue };
            let end = plane_face(&body, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 1.0 - 1e-12);
            let cos = (1.0 + s * s).sqrt();
            let top = plane_face(&body, |p, n| (n.x + s * n.y).abs() < 1e-9 && !(n.x.abs() > 1.0 - 1e-12) && (p.y - h - s * (p.x - c)).abs() < 1e-6 * cos);
            if end.len() != 1 || top.len() != 1 { continue }
            made += 1;
            for k in 0..6 {
                let d = r.r(-0.3, 0.25);
                // the new height of the common line at x = c + d
                let to = if near { r.r(0.95, 1.15) } else {
                    let small = d * 1e-3 * if r.u() < 0.5 { -1.0 } else { 1.0 };
                    if k < 3 { h + s * d + small } else { h + s * (small) + r.r(-0.08, 0.08) }
                };
                let d = if !near && k >= 3 { (to - h) * 1e-3 } else { d };
                if c + d < -0.8 || c + d > 0.95 { continue }
                let e = (to - h - s * d) / cos;
                let tag = format!("N {seed}.{made}.{k} twist={twist} st={st:?} deg={deg} s={s} h={h}->{to} z=({z0},{z1}) c={c} d={d} e={e}");
                report(&tag, &Ok(body.clone()), |b| together(b, &[(end[0], d), (top[0], e)], tol), || arm(c + d, to), tol);
            }
            if made == 2 { break }
        }
        if made == 0 { println!("N {seed} | NOPOSE") }
    }
}
/// Two planes that move together twice. The wall rises, dips and rises again
/// along z. The body is cut under the dip; both planes go up until the top spans
/// it (`hollow`), and up once more past the hump: the corner's curve comes back
/// through the old line before it lands. The direct cut at the last place is
/// whole again, so it is the oracle there.
fn pair(tol: Tol) {
    let st = [(-1.0, 0.88), (-0.5, 1.10), (-0.2, 1.02), (0.4, 1.2), (1.0, 1.27)];
    for turned in [false] {
        let mut st = st.to_vec();
        if turned { st = st.iter().rev().map(|&(z, w)| (-z, w)).collect(); }
        let Ok(whole) = one(|| loft(&st, false, 2, tol)).map_err(|e| println!("P NOLOFT {e}")) else { continue };
        let Some(whole) = whole else { println!("P NOLOFT"); continue };
        let v: Vec<f64> = std::env::var("PAIR").unwrap_or("0.045,0.99,1.06,1.16,-0.1".into()).split(',').map(|x| x.parse().unwrap()).collect();
        let far = v[4];
        for s in [v[0], -v[0]] {
            let arm = |c: f64, h: f64| -> Result<B, String> {
                let t = |x: f64| h + s * (x - c);
                one(|| fin(topo::intersect(&whole, &prism([(far, -0.5), (c, -0.5), (c, t(c)), (far, t(far))], -0.93, 1.86, tol), tol), tol)).and_then(|x| x)
            };
            let cos = (1.0f64 + s * s).sqrt();
            for cs in [[0.1, 0.2, 0.35], [0.1, 0.2, 0.05], [0.3, 0.2, 0.35], [0.3, 0.2, 0.05]] {
                let hs = [v[1], v[2], v[3]];
                let tag = format!("P turned={turned} s={s} c={cs:?} h={hs:?}");
                let body = match arm(cs[0], hs[0]) { Ok(b) => b, Err(e) => { println!("{tag} | NOBODY {e}"); continue } };
                let go = |b: &AtRestBody<f64>, i: usize| -> Result<B, String> {
                    let end = plane_face(b, |p, n| (p.x - cs[i]).abs() < 1e-9 && n.x.abs() > 0.9999);
                    let top = plane_face(b, |_, n| n.x.abs() > 0.03 && n.y.abs() > 0.5);
                    let d = cs[i + 1] - cs[i];
                    let rise = hs[i + 1] - hs[i] - s * d;
                    together(b, &[(end[0], d), (top[0], rise / cos)], tol)
                };
                let step = match one(|| go(&body, 0)).and_then(|x| x) { Ok(b) => b, Err(e) => { println!("{tag} | step 1 REFUSED {e}"); continue } };
                report(&tag, &Ok(step), |b| go(b, 1), || arm(cs[2], hs[2]), tol);
            }
        }
    }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let a: Vec<String> = std::env::args().collect();
    let (fam, lo, hi): (&str, u64, u64) = (&a[1], a[2].parse().unwrap(), a[3].parse().unwrap());
    let tol = Tol::witness();
    if fam == "extra" { return extra(lo, tol); }
    if fam == "hump" { return hump(tol); }
    if fam == "strut" { return strut(tol); }
    if fam == "out" { return out(lo, hi, tol); }
    if fam == "chain" { return chain(lo, hi, tol); }
    if fam == "troughs" { return troughs(lo, hi, tol); }
    if fam == "twist" { return twist(lo, hi, tol); }
    #[cfg(not(feature = "old"))]
    if fam == "ring" { return ring(lo, hi, tol); }
    if fam == "pair" { return pair(tol); }
    if fam == "thin" { return thin(lo, hi, tol); }
    if fam == "dome" { return dome(tol); }
    #[cfg(not(feature = "old"))]
    if fam == "tori" { return tori::b5_pads(); }
    if fam == "loss" { return loss(tol); }
    if fam == "peak" { return peak(tol); }
    if fam == "fuzz" { return fuzz(lo, hi, tol); }
    for seed in lo..hi {
        let mut r = R(seed.wrapping_mul(7919).wrapping_add(13));
        let st = stations(&mut r, fam == "flat");
        let deg = 2 + (r.u() * 2.0) as usize;
        let top_z = st.last().unwrap().0;
        match fam {
            // end face over a tilted top: one plane moves
            "arm" | "two" => {
                let s = r.r(0.05, 0.4) * if r.u() < 0.3 { -1.0 } else { 1.0 };
                let y0 = r.r(1.0, 1.15);
                let (z0, z1) = (r.r(-0.95, -0.2), r.r(0.3, 1.0).min(top_z - 0.05));
                let c = r.r(-0.2, 0.6);
                let whole = one(|| loft(&st, false, deg, tol).ok_or("NOLOFT".to_string())).and_then(|x| x);
                let arm = |c: f64, rise: f64| -> Result<B, String> {
                    let w = whole.as_ref().map_err(Clone::clone)?;
                    let t = |x: f64| y0 + s * x + rise;
                    one(|| fin(topo::intersect(w, &prism([(-0.9, -0.5), (c, -0.5), (c, t(c)), (-0.9, t(-0.9))], z0, z1 - z0, tol), tol), tol)).and_then(|x| x)
                };
                let body = arm(c, 0.0);
                let nd = if fam == "arm" { 5 } else { 6 };
                for k in 0..nd {
                    let d = r.r(-0.7, 0.35);
                    let rise = r.r(-0.06, 0.06);
                    if d.abs() < 0.001 || rise.abs() < 0.001 || c + d < -0.85 { continue; }
                    let tag = format!("{fam} {seed}.{k} st={st:?} deg={deg} s={s} y0={y0} z=({z0},{z1}) c={c} d={d} rise={rise}");
                    let end = |b: &B| plane_face(b, |p, n| (p.x - c).abs() < 1e-9 && n.x.abs() > 0.9999);
                    if fam == "arm" {
                        report(&tag, &body, |b| offs(b, &end(b), d, tol), || arm(c + d, 0.0), tol);
                    } else {
                        report(&tag, &body, |b| {
                            let e = end(b);
                            let t = plane_face(b, |_, n| n.x.abs() > 0.03 && n.y.abs() > 0.5);
                            let mut mv: Vec<_> = e.iter().map(|&f| (f, d)).collect();
                            mv.extend(t.iter().map(|&f| (f, rise / (1.0 + s * s).sqrt())));
                            together(b, &mv, tol)
                        }, || arm(c + d, rise), tol);
                    }
                }
            }
            // a flat over a bulge of a square barrel, cut at a side
            "flat" => {
                let s = r.r(0.05, 0.5);
                let y0 = r.r(1.0, 1.2);
                let c = r.r(0.0, 0.6);
                let whole = one(|| loft(&st, true, deg, tol).ok_or("NOLOFT".to_string())).and_then(|x| x);
                let cut = |d: f64| -> Result<B, String> {
                    let w = whole.as_ref().map_err(Clone::clone)?;
                    let y = |x: f64| y0 + d * (1.0 + s * s).sqrt() - s * (x - c);
                    one(|| {
                        let a = fin(topo::subtract(w, &prism([(-3.0, y(-3.0)), (3.0, y(3.0)), (3.0, 6.0), (-3.0, 6.0)], -3.0, 8.0, tol), tol), tol)?;
                        let side = finished("side", brick::<f64>((c, 3.0), (-3.0, 3.0), (-3.0, 5.0), tol), tol);
                        fin(topo::subtract(&a, &side, tol), tol)
                    }).and_then(|x| x)
                };
                let body = cut(0.0);
                for k in 0..5 {
                    let d = r.r(-0.3, 0.08);
                    if d.abs() < 0.001 { continue; }
                    let tag = format!("flat {seed}.{k} st={st:?} deg={deg} s={s} y0={y0} c={c} d={d}");
                    report(&tag, &body, |b| offs(b, &plane_face(b, |_, n| n.x.abs() > 0.03 && n.y.abs() > 0.5), d, tol), || cut(d), tol);
                }
            }
            _ => panic!("family"),
        }
    }
}
