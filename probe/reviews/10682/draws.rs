//! Review draws for PR 10682. One line per split on stdout, the same on two trees.
#![allow(clippy::all, clippy::pedantic, dead_code)]
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use profile::SketchPlane;
use sweep::test_support::{ball_poled, brick, extruded, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, SplitPart};

type B = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn n(&mut self, n: usize) -> usize { ((self.u() * n as f64) as usize).min(n - 1) }
}
fn vol(b: &B) -> (f64, f64) {
    let at = topo::test_support::pinned_resolution(tol());
    match topo::mass_properties(b, tol(), at) {
        Ok(m) => (m.enclosure.volume, m.enclosure.volume_pad),
        Err(_) => (f64::NAN, f64::NAN),
    }
}
fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> B { finished("box", brick::<f64>(x, y, z, tol()), tol()) }
fn sub(a: &B, b: &B) -> Option<B> { topo::subtract(a, b, tol()).ok()?.body().map(|b| b.body.clone()) }
fn uni(a: &B, b: &B) -> Option<B> { topo::union(a, b, tol()).ok()?.body().map(|b| b.body.clone()) }
fn moved(b: &B, v: Vec3<f64>) -> B {
    finished("moved", topo::transform_rigid(b, &RigidMotion::translation(v).unwrap()).unwrap(), tol())
}
fn cyl(c: (f64, f64), r: f64, z: (f64, f64)) -> B {
    let v = vec![(Point2::new(c.0 - r, c.1), 1.0), (Point2::new(c.0 + r, c.1), 1.0)];
    finished("cyl", prism_at(v, z.0, z.1 - z.0, tol()), tol())
}
fn plate(loops: Vec<Vec<(f64, f64, f64)>>, h: f64) -> B {
    let l = loops.into_iter().map(|l| profile::test_support::bulge_loop(
        l.into_iter().map(|(x, y, b)| (Point2::new(x, y), b)).collect())).collect();
    finished("plate", extruded(SketchPlane::<f64>::xy(), l, h, tol()), tol())
}
/// One cut both ways up: verdict, volumes, census.
fn cut(id: &str, body: &B, o: Point3<f64>, n: Vec3<f64>) {
    let whole = vol(body);
    for up in [1.0, -1.0] {
        let plane = topo::test_support::split_plane(o, n.normalize() * up, tol());
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::split(body, &plane, tol())));
        let line = match r {
            Err(_) => "PANIC".to_string(),
            Ok(Err(e)) => { let s = format!("{e:?}"); let k: Vec<&str> = s.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty() && w.chars().next().unwrap().is_uppercase()).take(4).collect(); format!("REFUSE {}", k.join("/")) }
            Ok(Ok(r)) => {
                let mut sum = (0.0, 0.0); let mut parts = Vec::new(); let mut ok = true;
                for p in [&r.above, &r.below] {
                    let p: &SplitPart<f64> = p;
                    if let Some(b) = p.body() {
                        let v = vol(b); sum.0 += v.0; sum.1 += v.1;
                        let rest = topo::validate_geometric(b, tol()).is_ok(); ok &= rest;
                        parts.push(format!("{:.7}:{}f{}e{}v{}", v.0, b.faces().count(), b.edges().count(), b.vertices().count(), if rest {""} else {"!REST"}));
                    } else { parts.push("empty".into()); }
                }
                let good = ok && (sum.0 - whole.0).abs() <= sum.1 + whole.1 + 1e-7;
                format!("{} {}", if good {"RIGHT"} else {"WRONG"}, parts.join(" "))
            }
        };
        println!("@{id} {up:+} {line}");
    }
}
fn dir(r: &mut R) -> Vec3<f64> { loop { let v = Vec3::new(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)); if v.norm() > 0.2 && v.norm() < 1.0 { return v; } } }
/// Blind box pocket or through slot reaching in from outside along one axis; returns the box extents.
fn pocket(r: &mut R, axis: usize, side: f64, reach: f64) -> [(f64, f64); 3] {
    let mut e = [(0.0, 0.0); 3];
    for (k, e) in e.iter_mut().enumerate() {
        *e = if k == axis { let d = r.r(0.3, 0.7) * reach; if side > 0.0 { (d, 3.0) } else { (-3.0, -d) } }
             else { let c = r.r(-0.35, 0.35); let w = r.r(0.08, 0.25); (c - w, c + w) };
    }
    e
}
fn planes(r: &mut R, es: &[[(f64, f64); 3]]) -> Vec<(&'static str, Point3<f64>, Vec3<f64>)> {
    let mut v = Vec::new();
    let e = es[r.n(es.len())];
    let mid = Point3::new((e[0].0 + e[0].1) / 2.0, (e[1].0 + e[1].1) / 2.0, (e[2].0 + e[2].1) / 2.0);
    for (k, ax) in [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)].into_iter().enumerate() {
        v.push(("mid", mid, ax));
        for (x, tag) in [(e[k].0, "lo"), (e[k].1, "hi")] {
            if x.abs() < 1.0 { v.push((tag, Point3::origin() + ax * x, ax)); }
        }
    }
    v.push(("apex", Point3::new(0.0, 1.0, 0.0), Vec3::new(r.r(-1.0, 1.0), r.r(-0.2, 0.2), r.r(-1.0, 1.0))));
    v.push(("tily", Point3::new(0.0, mid.y, 0.0), Vec3::new(r.r(-0.2, 0.2), 1.0, r.r(-0.2, 0.2))));
    v.push(("tilt", mid, dir(r)));
    v.push(("near", mid, Vec3::new(1e-3 * r.u(), 1e-4, 1.0)));
    let c = Point3::new(e[0].0, e[1].0, e[2].0);
    v.push(("corner", c, dir(r)));
    v
}
fn curved(kind: &str, r: &mut R, id: &str) {
    let seam = r.r(0.0, 6.28);
    let base = match kind {
        "ball" => finished("ball", ball_poled(1.0, Vec3::new(0.0, 0.0, 0.0), { let _ = seam; [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)][r.n(3)] }, tol()), tol()),
        "drum" => moved(&finished("drum", topo::test_support::seamless_drum::<f64>(1.0, 2.0, tol()), tol()), Vec3::new(0.0, 0.0, -1.0)),
        "rod" => cyl((0.0, 0.0), 1.0, (-1.0, 1.0)),
        "cone" => { // axis y
            let t = [0.0, 0.3, 0.6][r.n(3)];
            let mut p = vec![(Point2::new(0.0, -1.0), 0.0), (Point2::new(1.3, -1.0), 0.0)];
            if t > 0.0 { p.push((Point2::new(t, 1.0), 0.0)); }
            p.push((Point2::new(0.0, 1.0), 0.0));
            finished("cone", revolved_about_y(p, sweep::Revolution::Full, tol()), tol())
        }
        _ => unreachable!(),
    };
    let axes: &[(usize, f64)] = match kind {
        "ball" => &[(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0), (2, 1.0), (2, -1.0)],
        "cone" => &[(0, 1.0), (0, -1.0), (2, 1.0), (2, -1.0)],
        _ => &[(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)],
    };
    let k = 1 + r.n(3);
    let mut es = Vec::new(); let mut body = base;
    let start = r.n(axes.len());
    for i in 0..k {
        let (a, s) = axes[(start + i) % axes.len()];
        let mut e = pocket(r, a, s, 0.8);
        if i > 0 && r.u() < 0.5 { let z = es[0]; let z: [(f64, f64); 3] = z; let j = if kind == "cone" {1} else {2}; if a != j { e[j] = z[j]; } }
        if kind == "cone" {
            let (lo, w) = (e[1].0, e[1].1 - e[1].0);
            let t = finished("sector", revolved_about_y(vec![(Point2::new(0.25, lo), 0.0), (Point2::new(3.0, lo), 0.0), (Point2::new(3.0, lo + w), 0.0), (Point2::new(0.25, lo + w), 0.0)], sweep::Revolution::Partial(r.r(0.3, 1.2)), tol()), tol());
            let turn = geom_core::Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.4 + 2.0 * i as f64 + r.r(0.0, 0.5));
            let t = finished("sector", topo::transform_rigid(&t, &geom_core::test_support::rigid(&turn, tol())).unwrap(), tol());
            match sub(&body, &t) { Some(b) => { body = b; es.push(e); } None => return println!("@{id} NOBODY") }
            continue;
        }
        match sub(&body, &bx(e[0], e[1], e[2])) { Some(b) => { body = b; es.push(e); } None => return println!("@{id} NOBODY") }
    }
    for (i, (t, o, n)) in planes(r, &es).into_iter().enumerate() { cut(&format!("{id}.{i}{t}"), &body, o, n); }
}
fn ring_arc(cx: f64, cy: f64, rr: f64, r: &mut R) -> Vec<(f64, f64, f64)> {
    // clockwise or not is the validator's to normalise: star with arcs
    let n = 3 + r.n(5); let t0 = r.r(0.0, 6.28);
    (0..n).map(|i| { let a = t0 + 6.283185307179586 * i as f64 / n as f64; let q = rr * r.r(0.35, 1.0);
        (cx + q * a.cos(), cy + q * a.sin(), if r.u() < 0.5 { r.r(-0.25, 0.25) } else { 0.0 }) }).collect()
}
fn flat(r: &mut R, id: &str) {
    let mut loops = vec![vec![(-4.0, -3.0, r.r(0.0, 0.2)), (4.0, -3.0, r.r(-0.2, 0.2)), (4.0, 3.0, 0.0), (-4.0, 3.0, -0.1)]];
    let cs = [(-2.2, -0.9), (0.0, 0.8), (2.2, -0.4)];
    let k = 1 + r.n(3);
    let mut hs = Vec::new();
    for c in cs.iter().take(k) { hs.push(ring_arc(c.0, c.1, 0.95, r)); }
    loops.extend(hs.iter().cloned());
    let mut body = plate(loops, 1.0);
    // Island: a separate solid in a hole, or a boss with its own ring, or an annular groove.
    match r.n(4) {
        0 => { let c = cs[0]; if let Some(b) = uni(&body, &cyl(c, 0.12, (0.0, 1.0))) { body = b; } }
        1 => { let c = (r.r(-3.0, 3.0), 2.3); let g = sub(&cyl(c, 0.5, (0.6, 1.5)), &cyl(c, 0.25, (0.5, 1.6))); if let Some(b) = g.and_then(|g| sub(&body, &g)) { body = b; } }
        2 => { if let Some(b) = uni(&body, &cyl((0.0, -2.0), 0.4, (0.5, 1.6))) { body = b; } }
        _ => {}
    }
    let y = r.r(-1.2, 1.2);
    let h = hs[r.n(hs.len())].clone(); let i = r.n(h.len()); let (p, q) = (h[i], h[(i + 1) % h.len()]);
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let o = Point3::new(0.0, y, 0.5);
    let a = r.r(-0.5, 0.5);
    let c = |p: (f64, f64, f64), z: f64| Point3::new(p.0, p.1, z);
    for (t, o, n) in [
        ("level", o, Vec3::new(0.0, 1.0, 0.0)), ("turn", o, Vec3::new(a, 1.0, 0.0)), ("tilt", o, Vec3::new(a, 1.0, r.r(-1.0, 1.0))),
        ("vert", c(p, 0.5), Vec3::new(a, 1.0, 0.0)), ("vert1", c(p, 1.0), Vec3::new(a, 1.0, 0.7)),
        ("edge", c(p, 0.5), Vec3::new(-dy, dx, 0.0)), ("rim", c(p, 1.0), Vec3::new(-dy, dx, 0.6)),
        ("sm", o, Vec3::new(1e-4, 1.0, 1e-5)), ("mid", c((0.0, 0.0, 0.0), 0.8), Vec3::new(0.01, 0.0, 1.0)),
    ] { cut(&format!("{id}.{t}"), &body, o, n); }
}
/// Two U channels or a comb on a round wall: many crossings on one ring, off the rulings.
fn comb(r: &mut R, id: &str) {
    let base = if r.u() < 0.5 { cyl((0.0, 0.0), 1.0, (-1.0, 1.0)) } else { moved(&finished("drum", topo::test_support::seamless_drum::<f64>(1.0, 2.0, tol()), tol()), Vec3::new(0.0, 0.0, -1.0)) };
    let mut body = base;
    for s in [-1.0, 1.0] {
        if s > 0.0 && r.u() < 0.4 { continue; }
        let k = 2 + r.n(2); let mut pts = vec![(-0.6, -0.5), (0.6, -0.5)];
        let step = 1.2 / (2 * k - 1) as f64;
        for j in (0..k).rev() { let x0 = -0.6 + 2.0 * j as f64 * step; let h = r.r(0.1, 0.6);
            pts.push((x0 + step, h)); pts.push((x0, h)); if j > 0 { pts.push((x0, -0.3)); pts.push((x0 - step, -0.3)); } }
        // sketch (u, v) -> (x, z): turn xy onto xz about x; extrusion runs to -y
        let t = extruded(SketchPlane::<f64>::xy(), vec![profile::test_support::bulge_loop(pts.into_iter().map(|(x, y)| (Point2::new(x, y), 0.0)).collect())], 1.5, tol());
        let turn = geom_core::Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), core::f64::consts::FRAC_PI_2);
        let t = finished("comb", topo::transform_rigid(&t, &geom_core::test_support::rigid(&turn, tol())).unwrap(), tol());
        let t = moved(&t, Vec3::new(0.0, if s > 0.0 { 2.0 } else { -0.5 }, 0.0));
        match sub(&body, &t) { Some(b) => body = b, None => return println!("@{id} NOBODY") }
    }
    let a = r.r(-0.3, 0.3);
    for (t, z, n) in [("level", 0.0, Vec3::new(0.0, 0.0, 1.0)), ("tilt", 0.0, Vec3::new(a, 0.1, 1.0)), ("floor", -0.3, Vec3::new(0.0, 0.0, 1.0)), ("base", -0.5, Vec3::new(0.0, 0.0, 1.0)), ("steep", 0.0, Vec3::new(1.0, a, 0.8)), ("axis", 0.0, Vec3::new(a, 1.0, 0.0)), ("axisx", 0.0, Vec3::new(1.0, 0.0, 0.0))] {
        cut(&format!("{id}.{t}"), &body, Point3::new(0.0, 0.0, z), n); }
}
fn mouth(r: &mut R, id: &str) {
    let seamless = r.u() < 0.7;
    let mut body = if seamless { moved(&finished("drum", topo::test_support::seamless_drum::<f64>(1.0, 2.0, tol()), tol()), Vec3::new(0.0, 0.0, -1.0)) } else { cyl((0.0, 0.0), 1.0, (-1.0, 1.0)) };
    let two = r.u() < 0.5; let (lo, hi) = (r.r(-0.6, -0.1), r.r(0.1, 0.6));
    let c = r.r(-0.3, 0.3); let y = r.u() < 0.5;
    let at = |a: (f64, f64)| if y { bx((c - 0.2, c + 0.2), a, (lo, hi)) } else { bx(a, (c - 0.2, c + 0.2), (lo, hi)) };
    for t in [Some(at((0.5, 2.0))), two.then(|| at((-2.0, -0.5)))].into_iter().flatten() { match sub(&body, &t) { Some(b) => body = b, None => return println!("@{id} NOBODY") } }
    let id = format!("{id}{}{}", if seamless { "S" } else { "W" }, if two { 2 } else { 1 });
    for (t, z, n) in [("floor", lo, Vec3::unit_z()), ("roof", hi, Vec3::unit_z()), ("mid", 0.0, Vec3::unit_z()), ("tilt", 0.0, Vec3::new(0.1, 0.07, 1.0))] { cut(&format!("{id}.{t}"), &body, Point3::new(0.0, 0.0, z), n); }
}
/// A face lying in the cut's plane, or tilted within the band of it, crossed many times: bosses standing on it and channels under it.
fn flush(r: &mut R, id: &str) {
    let mut body = bx((-3.0, 3.0), (-2.0, 2.0), (0.0, 1.0));
    let n = 1 + r.n(3);
    for k in 0..n { let x = -2.4 + 1.7 * k as f64 + r.r(0.0, 0.3);
        let y = if r.u() < 0.5 { (-3.0, r.r(-1.0, 1.5)) } else { (r.r(-1.5, -0.5), r.r(0.0, 1.5)) };
        match sub(&body, &bx((x, x + 0.6), y, (0.5, 2.0))) { Some(b) => body = b, None => return println!("@{id} NOBODY") } }
    if r.u() < 0.8 { let y = r.r(-1.0, 0.0); if let Some(b) = uni(&body, &bx((-2.8, r.r(0.0, 2.8)), (y, y + 0.7), (0.8, 1.6))) { body = b; } }
    if r.u() < 0.5 { if let Some(b) = uni(&body, &bx((2.0, 2.6), (-2.0, 1.0), (1.0, 1.4))) { body = b; } }
    for (t, z) in [("top", 1.0), ("floor", 0.5), ("lid", 1.4)] { for (u, n) in [("", Vec3::unit_z()), ("b", Vec3::new(5e-11, 3e-11, 1.0))] {
        cut(&format!("{id}.{t}{u}"), &body, Point3::new(0.0, 0.0, z), n); } }
}
#[test]
fn draws() {
    let v = |k: &str, d: &str| std::env::var(k).unwrap_or_else(|_| d.into());
    let kind = v("KIND", "ball"); let (a, b): (u64, u64) = (v("FROM", "0").parse().unwrap(), v("TO", "2").parse().unwrap());
    std::panic::set_hook(Box::new(|_| {}));
    for s in a..b {
        let id = format!("{kind}{s}"); let mut r = R(s * 7919 + 17);
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match &*kind { "flat" => flat(&mut r, &id), "comb" => comb(&mut r, &id), "mouth" => mouth(&mut r, &id), "flush" => flush(&mut r, &id), k => curved(k, &mut r, &id) })).is_err() { println!("@{id} FIXTURE"); }
    }
}
