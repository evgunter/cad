//! Random poses of two solids, each op, volumes at three resolutions, and a
//! reference volume from ray exits of the convex solids (no section read).
use core::f64::consts::{PI, TAU};
use std::time::Instant;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, revolved_about_y, lofted_cylinder, stacked_at, bulge_arc as _};
use topo::{AtRestBody, Body, BooleanResult};
use topo::test_support::resolution;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn u(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.next() }
}
type M = ([[f64; 3]; 3], [f64; 3]);
#[derive(Clone, Copy, Debug)]
enum Kind { Ball(f64), Rod(f64, f64), Cone(f64, f64, f64), Torus(f64, f64), Barrel, Round(f64), Twist(f64) }
impl Kind {
    fn local(self, t: Tol) -> Body<f64> {
        let full = sweep::Revolution::Full;
        let p = Point2::new;
        match self {
            Kind::Ball(r) => sweep::test_support::ball_poled_z(r, Vec3::new(0., 0., 0.), t),
            Kind::Rod(r, h) => {
                let lp = profile::circle(p(0., 0.), r, t).unwrap();
                sweep::test_support::extruded(profile::SketchPlane::xy_at(Point3::new(0., 0., -h)), vec![lp.into()], 2. * h, t)
            }
            // about y: base radius a at -h, top radius b at h
            Kind::Cone(a, b, h) => {
                let mut v = vec![(p(0., -h), 0.), (p(a, -h), 0.)];
                if b > 0. { v.push((p(b, h), 0.)); }
                v.push((p(0., h), 0.));
                revolved_about_y(v, full, t)
            }
            Kind::Torus(big, r) => revolved_about_y(vec![(p(big, -r), 1.), (p(big, r), 1.)], full, t),
            Kind::Round(h) => lofted_cylinder(h, t),
            Kind::Barrel => loft([(1., 0.), (1.3, 0.), (1., 0.)], t),
            Kind::Twist(a) => loft([(1., 0.), (1., a), (1., 2. * a)], t),
        }
    }
    /// quadratic-along-lines faces, negative inside
    fn faces(self) -> Option<Vec<Box<dyn Fn([f64; 3]) -> f64>>> {
        fn b(f: impl Fn([f64; 3]) -> f64 + 'static) -> Box<dyn Fn([f64; 3]) -> f64> { Box::new(f) }
        Some(match self {
            Kind::Ball(r) => vec![b(move |[x, y, z]| x * x + y * y + z * z - r * r)],
            Kind::Rod(r, h) => vec![b(move |[x, y, _]| x * x + y * y - r * r), b(move |[_, _, z]| z - h), b(move |[_, _, z]| -z - h)],
            Kind::Cone(a, c, h) => vec![
                b(move |[x, y, z]| { let w = 0.5 * (a + c) + (c - a) * y / (2. * h); x * x + z * z - w * w }),
                b(move |[_, y, _]| y - h), b(move |[_, y, _]| -y - h)],
            Kind::Barrel => {
                let w = |z: f64| 1. + 1.2 * z * (1. - z);
                vec![b(move |[x, _, z]| x - w(z)), b(move |[x, _, z]| -x - w(z)), b(move |[_, y, z]| y - w(z)), b(move |[_, y, z]| -y - w(z)),
                     b(|[_, _, z]| z - 1.), b(|[_, _, z]| -z)]
            }
            Kind::Round(h) => vec![b(|[x, y, _]| x * x + y * y - 1.), b(move |[_, _, z]| z - h), b(|[_, _, z]| -z)],
            _ => return None,
        })
    }
    fn volume(self) -> f64 {
        match self {
            Kind::Ball(r) => 4. / 3. * PI * r * r * r,
            Kind::Rod(r, h) => PI * r * r * 2. * h,
            Kind::Cone(a, b, h) => PI * 2. * h * (a * a + a * b + b * b) / 3.,
            Kind::Torus(big, r) => 2. * PI * PI * big * r * r,
            Kind::Barrel => 4. * (1. + 2. * 1.2 / 6. + 1.44 / 30.),
            Kind::Round(h) => PI * h,
            Kind::Twist(_) => f64::NAN,
        }
    }
    fn spot(self, r: &mut Rng) -> Option<([f64; 3], [f64; 3])> {
        let (s, c) = r.u(0., TAU).sin_cos();
        let (p, n) = match self {
            Kind::Ball(q) => { let z: f64 = r.u(-1., 1.); let w = (1. - z * z).sqrt(); ([q * w * c, q * w * s, q * z], [w * c, w * s, z]) }
            Kind::Rod(q, h) => ([q * c, q * s, r.u(-0.5, 0.5) * h], [c, s, 0.]),
            Kind::Cone(a, b, h) => { let y = r.u(-0.5, 0.5) * h; let k = (b - a) / (2. * h); let w = 0.5 * (a + b) + k * y; ([w * c, y, w * s], [c, -k, s]) }
            Kind::Torus(b, q) => { let (t, u) = r.u(0., TAU).sin_cos(); ([(b + q * u) * c, q * t, (b + q * u) * s], [u * c, t, u * s]) }
            Kind::Barrel => { let z = r.u(0.25, 0.75); ([1. + 1.2 * z * (1. - z), r.u(-0.5, 0.5), z], [1., 0., -1.2 * (1. - 2. * z)]) }
            Kind::Round(h) => ([c, s, r.u(0.3, 0.7) * h], [c, s, 0.]),
            Kind::Twist(_) => return None,
        };
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        Some((p, [n[0] / l, n[1] / l, n[2] / l]))
    }
    fn centre(self) -> [f64; 3] { match self { Kind::Barrel | Kind::Twist(_) => [0., 0., 0.5], Kind::Round(h) => [0., 0., h / 2.], _ => [0.; 3] } }
    fn size(self) -> f64 { match self { Kind::Ball(r) => r, Kind::Rod(r, h) => r.max(h * 0.7), Kind::Cone(a, b, h) => a.max(b).max(h * 0.7), Kind::Torus(a, _) => a, _ => 1.0 } }
}
fn loft(s: [(f64, f64); 3], t: Tol) -> Body<f64> {
    let sections: Vec<sweep::Section> = s.iter().map(|&(h, a): &(f64, f64)| {
        let (s, c) = a.sin_cos();
        let v = [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| Point2::new(c * x - s * y, s * x + c * y));
        vec![<profile::ProfileLoop<f64> as profile::RawLoop<f64>>::polygon(v)]
    }).collect();
    sweep::loft_body::<f64>(&sections, &stacked_at(&[0., 0.5, 1.]), &sweep::LoftMatch::InOrder, 2, t).expect("loft").body.into_body()
}
fn apply(m: &M, p: [f64; 3]) -> [f64; 3] { core::array::from_fn(|i| m.0[i][0] * p[0] + m.0[i][1] * p[1] + m.0[i][2] * p[2] + m.1[i]) }
fn inv(m: &M, p: [f64; 3]) -> [f64; 3] { let d = [p[0] - m.1[0], p[1] - m.1[1], p[2] - m.1[2]]; core::array::from_fn(|i| m.0[0][i] * d[0] + m.0[1][i] * d[1] + m.0[2][i] * d[2]) }
struct Pose { k: Kind, axis: [f64; 3], ang: f64, at: [f64; 3], pre: Option<([f64; 3], f64)> }
impl Pose {
    fn aff(&self) -> Affine3<f64> {
        let l = (self.axis.iter().map(|x| x * x).sum::<f64>()).sqrt();
        let r = Affine3::rotation_about_axis(Point3::new(0., 0., 0.), Vec3::new(self.axis[0] / l, self.axis[1] / l, self.axis[2] / l), self.ang);
        Affine3::translation(Vec3::new(self.at[0], self.at[1], self.at[2])) * match self.pre { None => r, Some((x, w)) => { let l = (x.iter().map(|x| x * x).sum::<f64>()).sqrt(); Affine3::rotation_about_axis(Point3::new(0., 0., 0.), Vec3::new(x[0] / l, x[1] / l, x[2] / l), w) * r } }
    }
    fn m(&self) -> M {
        let a = self.aff();
        let q = |x: f64, y: f64, z: f64| { let p = a.transform_point(Point3::new(x, y, z)); [p.x, p.y, p.z] };
        let o = q(0., 0., 0.);
        let c = [q(1., 0., 0.), q(0., 1., 0.), q(0., 0., 1.)];
        (core::array::from_fn(|i| core::array::from_fn(|j| c[j][i] - o[i])), o)
    }
    fn body(&self, t: Tol) -> AtRestBody<f64> {
        let b = self.k.local(t);
        let b = topo::transform_rigid(&b, &geom_core::test_support::rigid(&self.aff(), t)).expect("rigid");
        finished("operand", b, t)
    }
}
// ---- reference: common volume by ray exits
struct Common { f: Vec<Box<dyn Fn([f64; 3]) -> f64>>, o: [f64; 3] }
impl Common {
    fn exit(&self, d: [f64; 3]) -> (f64, usize) {
        let at = |t: f64| [self.o[0] + t * d[0], self.o[1] + t * d[1], self.o[2] + t * d[2]];
        let mut best = (f64::INFINITY, 0);
        for (i, g) in self.f.iter().enumerate() {
            let (c, p, m) = (g(at(0.)), g(at(1.)), g(at(-1.)));
            let (b, a) = (0.5 * (p - m), 0.5 * (p + m) - c);
            let t = if a.abs() < 1e-13 { if b > 0. { -c / b } else { f64::INFINITY } } else {
                let disc = b * b - 4. * a * c;
                if disc < 0. { f64::INFINITY } else {
                    let q = -0.5 * (b + b.signum() * disc.sqrt());
                    [q / a, c / q].into_iter().filter(|t| *t > 0.).fold(f64::INFINITY, f64::min)
                }
            };
            if t < best.0 { best = (t, i); }
        }
        best
    }
    fn inner(&self, phi: f64) -> f64 {
        let (s, c) = phi.sin_cos();
        let dir = |z: f64| { let r = (1. - z * z).max(0.).sqrt(); [r * c, r * s, z] };
        // substitute z=-cos th: smooth
        let n: usize = std::env::var("REFN").ok().map_or(192, |s| s.parse().unwrap());
        let dth = |th: f64| dir(-th.cos());
        let mut cuts = vec![0.0];
        let mut prev = self.exit(dth(0.)).1;
        for k in 1..=n {
            let (mut a, mut b) = (PI * (k - 1) as f64 / n as f64, PI * k as f64 / n as f64);
            let end = self.exit(dth(b)).1;
            if end != prev {
                let end0 = b;
                // may hold several breaks
                let mut from = prev; let mut guard = 0;
                while from != end && guard < 6 {
                    let (mut lo, mut hi) = (a, end0);
                    for _ in 0..52 { let m = 0.5 * (lo + hi); if self.exit(dth(m)).1 == from { lo = m } else { hi = m } }
                    cuts.push(0.5 * (lo + hi)); from = self.exit(dth(hi)).1; a = hi; guard += 1;
                }
                let _ = &mut b;
            }
            prev = end;
        }
        cuts.push(PI);
        // GL8 per piece, pieces split to length <= PI/8
        const X: [f64; 4] = [0.1834346424956498, 0.525532409916329, 0.7966664774136267, 0.9602898564975363];
        const W: [f64; 4] = [0.362683783378362, 0.3137066458778873, 0.2223810344533745, 0.1012285362903763];
        let mut sum = 0.;
        for w in cuts.windows(2) {
            let parts = ((w[1] - w[0]) / (PI / std::env::var("REFK").ok().map_or(16., |s| s.parse::<f64>().unwrap()))).ceil().max(1.) as usize;
            for j in 0..parts {
                let h = (w[1] - w[0]) / parts as f64; let mid = w[0] + h * (j as f64 + 0.5);
                for q in 0..4 { for sg in [-1., 1.] { let th = mid + sg * X[q] * h / 2.; let r = self.exit(dth(th)).0; sum += W[q] * h / 2. * r * r * r / 3. * th.sin(); } }
            }
        }
        sum
    }
    fn volume(&self, tol: f64) -> (f64, f64) {
        fn gl(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> f64 {
            const X: [f64; 3] = [0.2386191860831969, 0.6612093864662645, 0.932469514203152];
            const W: [f64; 3] = [0.467913934572691, 0.3607615730481386, 0.1713244923791704];
            let (m, h) = (0.5 * (a + b), 0.5 * (b - a));
            (0..3).map(|i| W[i] * (f(m - h * X[i]) + f(m + h * X[i]))).sum::<f64>() * h
        }
        fn rec(f: &dyn Fn(f64) -> f64, a: f64, b: f64, whole: f64, tol: f64, d: u32, err: &mut f64) -> f64 {
            let m = 0.5 * (a + b); let (l, r) = (gl(f, a, m), gl(f, m, b)); let e = (l + r - whole).abs();
            if d == 0 || e < tol { *err += e; return l + r; }
            rec(f, a, m, l, tol / 1.5, d - 1, err) + rec(f, m, b, r, tol / 1.5, d - 1, err)
        }
        let f = |p: f64| self.inner(p);
        let mut err = 0.; let mut v = 0.;
        for i in 0..16 { let (a, b) = (TAU * i as f64 / 16., TAU * (i + 1) as f64 / 16.); v += rec(&f, a, b, gl(&f, a, b), tol, 24, &mut err); }
        (v, err)
    }
}
fn common(a: &Pose, b: &Pose, rng: &mut Rng, tol: f64) -> Option<(f64, f64)> {
    let mut f: Vec<Box<dyn Fn([f64; 3]) -> f64>> = vec![];
    for p in [a, b] { let m = p.m(); for g in p.k.faces()? { f.push(Box::new(move |x| g(inv(&m, x)))); } }
    let (mut best, mut o) = (f64::NEG_INFINITY, [0.; 3]);
    for p in [a, b] { let m = p.m(); let c = p.k.centre(); let s = 1.5 * p.k.size();
        for _ in 0..20000 { let x = apply(&m, core::array::from_fn(|i| c[i] + rng.u(-s, s))); let w = -f.iter().map(|g| g(x)).fold(f64::NEG_INFINITY, f64::max); if w > best { best = w; o = x; } } }
    if best <= 0. { return Some((0., f64::NAN)); }
    Some(Common { f, o }.volume(tol))
}
fn kind(n: usize, r: &mut Rng) -> Kind {
    match n { 0 => Kind::Ball(r.u(0.3, 1.2)), 1 => Kind::Rod(r.u(0.1, 0.8), r.u(0.8, 2.)), 2 => Kind::Cone(r.u(0.5, 1.2), if r.next() < 0.3 { 0. } else { r.u(0.1, 0.45) }, r.u(0.4, 1.2)),
        3 => { let b = r.u(0.7, 1.3); Kind::Torus(b, b * r.u(0.15, 0.6)) } 4 => Kind::Barrel, 5 => Kind::Round(r.u(0.8, 1.6)), _ => Kind::Twist(r.u(0.05, 0.2)) }
}
fn main() {
    let t = Tol::witness();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (from, to): (u64, u64) = (args[0].parse().unwrap(), args[1].parse().unwrap());
    let far: f64 = std::env::var("FAR").ok().map_or(0., |s| s.parse().unwrap());
    let want: Option<(usize, usize)> = std::env::var("PAIR").ok().map(|s| { let v: Vec<usize> = s.split(',').map(|x| x.parse().unwrap()).collect(); (v[0], v[1]) });
    let refs = std::env::var("REF").is_ok();
    if std::env::var("LOUD").is_err() { std::panic::set_hook(Box::new(|_| {})); }
    for seed in from..to {
        let mut r = Rng(seed.wrapping_mul(0x1234_5678_9abc_def1));
        let pairs: Vec<(usize, usize)> = (0..7).flat_map(|i| (0..=i).map(move |j| (i, j))).filter(|(i, j)| !(*i > 3 && *j > 3)).collect();
        let (ka, kb) = want.unwrap_or(pairs[seed as usize % pairs.len()]);
        let a = kind(ka, &mut r); let b = kind(kb, &mut r);
        let reach = 0.75 * (a.size() + b.size());
        let c = [r.u(-1., 1.), r.u(-1., 1.), r.u(-1., 1.)];
        let mut pose = |k: Kind, at: [f64; 3]| { let axis = [r.u(-1., 1.), r.u(-1., 1.), r.u(-1., 1.)]; let ang = r.u(0., PI);
            let mut p = Pose { k, axis, ang, at: [0.; 3], pre: None }; let c = apply(&p.m(), k.centre()); p.at = core::array::from_fn(|i| at[i] - c[i]); p };
        let base = [far, -0.7 * far, 0.3 * far];
        let pa = pose(a, base);
        let mut pb = pose(b, core::array::from_fn(|i| base[i] + reach * c[i] * 0.7));
        if let Ok(e) = std::env::var("NEAR") { // near tangency of two balls/rod: shift so that the gap is e
            let e: f64 = e.parse().unwrap(); if let (Kind::Ball(x), Kind::Ball(y)) = (a, b) { pb.at = [base[0] + x + y - e, base[1], base[2]]; } }
        if let Ok(e) = std::env::var("TOUCH") { if let (Some((p, n)), Some((q, m))) = (a.spot(&mut r), b.spot(&mut r)) {
            let e: f64 = e.parse().unwrap(); let e = if r.next() < 0.5 { e } else { -e };
            let ma = pa.m(); let pw = apply(&ma, p); let o = apply(&ma, [0.; 3]); let nq = apply(&ma, n); let n: [f64; 3] = core::array::from_fn(|i| nq[i] - o[i]);
            let sg = if r.next() < 0.6 { 1. } else { -1. };
            let to = [sg * n[0], sg * n[1], sg * n[2]];
            let cr = [m[1] * to[2] - m[2] * to[1], m[2] * to[0] - m[0] * to[2], m[0] * to[1] - m[1] * to[0]];
            let dot = m[0] * to[0] + m[1] * to[1] + m[2] * to[2]; let cl = cr.iter().map(|x| x * x).sum::<f64>().sqrt();
            pb = Pose { k: b, axis: cr, ang: cl.atan2(dot), at: [0.; 3], pre: Some((to, r.u(0., TAU))) };
            let qw = apply(&pb.m(), q); pb.at = core::array::from_fn(|i| pw[i] - qw[i] + e * n[i]);
        } }
        let (mut pa, mut a, mut b) = (pa, a, b);
        if std::env::var("CONES").is_ok() { a = Kind::Cone(1., 0., 1.); b = a;
            pa = Pose { k: a, axis: [0., 1., 0.], ang: PI / 2., at: [0., 1., 0.], pre: None };
            pb = Pose { k: b, axis: [-1., 1., 1.], ang: 2. * PI / 3., at: [1.3, 0.8, 0.], pre: None }; }
        println!("P\t{seed}\t{a:?}\t{b:?}");
        let bodies = std::panic::catch_unwind(|| (pa.body(t), pb.body(t)));
        let Ok((ba, bb)) = bodies else { println!("X\t{seed}\toperand"); continue };
        if refs { if let Some((v, e)) = common(&pa, &pb, &mut r, 1e-13) { println!("R\t{seed}\t{v:.15e}\t{e:.1e}\t{:.15e}\t{:.15e}", a.volume(), b.volume()); } }
        if std::env::var("REFONLY").is_ok() { continue; }
        for op in ["union", "inter", "aminb", "bmina"] {
            let s = Instant::now();
            let got = std::panic::catch_unwind(|| match op { "union" => topo::union(&ba, &bb, t), "inter" => topo::intersect(&ba, &bb, t), "aminb" => topo::subtract(&ba, &bb, t), _ => topo::subtract(&bb, &ba, t) });
            let el = s.elapsed().as_secs_f64();
            match got {
                Err(e) => { let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(); println!("O\t{seed}\t{op}\tPANIC\t{el:.2}\t{}", m.replace(['\n', '\t'], " ").chars().take(300).collect::<String>()) }
                Ok(Err(e)) => println!("O\t{seed}\t{op}\tERR\t{el:.2}\t{}", format!("{e:?}").replace(['\n', '\t'], " ").chars().take(260).collect::<String>()),
                Ok(Ok(BooleanResult::Body(o))) => {
                    let body = &o.body;
                    let mut line = format!("O\t{seed}\t{op}\tOK\t{el:.2}\t{}\t{}\t{}", body.faces().count(), body.edges().count(), body.vertices().count());
                    let spans: Vec<usize> = body.edges().filter_map(|(_, e)| { let c = body.get_curve_geom(e.curve)?; match &**c.certified()?.stored_carrier() { geom::Curve3::Nurbs(n) => Some(n.knot_values().breakpoints().count() - 1), geom::Curve3::Periodic(p) => Some(p.knot_count()), _ => None } }).collect();
                    line += &format!("\t{}", spans.iter().sum::<usize>());
                    for d in [1024., 64., 4.] {
                        let s = Instant::now();
                        let m = std::panic::catch_unwind(|| topo::mass_properties(body, t, resolution(d * t.eps())));
                        let e = s.elapsed().as_secs_f64();
                        line += &match m { Ok(Ok(m)) => format!("\t{:.16e},{:.3e},{},{e:.2}", m.enclosure.volume, m.enclosure.volume_pad, m.stop.word()), Ok(Err(e)) => format!("\tnan,nan,REF:{:.40},0", format!("{e:?}").replace(',', ";")), Err(_) => "\tnan,nan,PANIC,0".into() };
                    }
                    println!("{line}");
                }
                Ok(Ok(_)) => println!("O\t{seed}\t{op}\tEMPTY\t{el:.2}"),
            }
        }
    }
}
