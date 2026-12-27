//! Review probes, second reading: the crossing, the two bounds, and points
//! placed against spheroids' bodies.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_brep::curve_face::line_quadric::{WallRoots, line_spheroid_roots};
use geom_core::*;
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::{Revolution, RevolveAxis};
use topo::{Body, LeafBody as _, SolidContainment as S};

fn tol() -> Tol { Tol::witness() }
fn eps() -> f64 { tol().eps() }
fn band() -> Band { Band::linear(tol()).unwrap() }
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn of<T: Copy>(&mut self, v: &[T]) -> T { v[(self.u() * v.len() as f64) as usize] }
}
const RADII: [(f64, f64); 13] = [(1.0, 1.0), (1.0, 1.0001), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 30.0), (30.0, 1.0), (1.0, 100.0), (100.0, 1.0), (1.0, 0.01), (0.01, 1.0), (0.1, 0.003)];

/// `B a c rho h low high lo_iv.. hi_iv..`: both bounds, at a number and over a box.
#[test]
fn dump_bounds() {
    let mut g = Rng(1);
    let up = |z: f64| Vec3::new(0.0, 0.0, z);
    for (a, c) in RADII {
        let radii = geom::SpheroidRadii::fixture(a, c, tol());
        let fr = geom::Frame::new(Point3::origin(), up(1.0), Vec3::unit_x());
        let iradii = geom::SpheroidRadii::<Interval>::fixture_at(a, c, tol());
        let ifr = geom::Frame::new(Point3::<Interval>::origin(), Vec3::unit_z(), Vec3::unit_x());
        let bend = a.min(c).powi(2) / a.max(c);
        for i in 0..1500 {
            let v = match i % 5 { 0 => 0.0, 1 => FRAC_PI_2, 2 => FRAC_PI_2 - 10f64.powf(g.r(-9.0, 0.0)), 3 => 10f64.powf(g.r(-9.0, 0.0)), _ => g.r(0.0, FRAC_PI_2) };
            let n = Vec3::new(v.cos() / a, 0.0, v.sin() / c).normalize();
            let d = g.of(&[-1.0, 1.0]) * match i % 3 { 0 => bend * 10f64.powf(g.r(-6.0, 2.0)), 1 => eps() * g.r(0.1, 40.0), _ => a.min(c) * g.r(0.0, 1.0) };
            let (rho, h) = ((a * v.cos() + n.x * d).abs(), c * v.sin() + n.z * d);
            let q = Point3::new(rho, 0.0, h);
            let (lo, hi) = (geom::cover::off_spheroid(radii, rho * rho, h), geom::cover::to_spheroid(fr, radii, q));
            let w = g.of(&[0.0, 1e-9, 1e-4, 0.1]) * a.min(c);
            let iv = |x: f64| Interval::from_bounds(x - w, x + w);
            let (ir, ih) = (iv(rho), iv(h));
            let ilo = geom::cover::off_spheroid(iradii, geom_core::Arithmetic::powi(ir, 2), ih);
            let ihi = geom::cover::to_spheroid(ifr, iradii, Point3::new(ir, Interval::from_f64(0.0), ih));
            let e = |x: Interval| x.ends().map_or((f64::NAN, f64::NAN), |e| (e.lo(), e.hi()));
            println!("B {a:e} {c:e} {rho:e} {h:e} {lo:e} {hi:e} {w:e} {:e} {:e} {:e} {:e}", e(ilo).0, e(ilo).1, e(ihi).0, e(ihi).1);
        }
    }
}
/// `L a c o(3) d(3) kind t0 t1 | interval kind lo0 hi0 lo1 hi1`.
#[test]
fn dump_lines() {
    let mut g = Rng(2);
    for (a, c) in RADII {
        let radii = geom::SpheroidRadii::fixture(a, c, tol());
        let fr = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let iradii = geom::SpheroidRadii::<Interval>::fixture_at(a, c, tol());
        let ifr = geom::Frame::new(Point3::<Interval>::origin(), Vec3::unit_z(), Vec3::unit_x());
        for i in 0..2400 {
            let v = match i % 4 { 0 => FRAC_PI_2, 1 => 0.0, 2 => FRAC_PI_2 - 10f64.powf(g.r(-7.0, 0.0)), _ => g.r(-FRAC_PI_2, FRAC_PI_2) };
            let u = g.r(0.0, TAU);
            let at = Point3::new(a * v.cos() * u.cos(), a * v.cos() * u.sin(), c * v.sin());
            let n = Vec3::new(v.cos() * u.cos() / a, v.cos() * u.sin() / a, v.sin() / c).normalize();
            let any = Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0));
            let along = Vec3::new(-v.sin() * u.cos(), -v.sin() * u.sin(), 1e-3 + v.cos()).normalize();
            let (thru, d) = match i % 6 {
                0 => (at, any.normalize()),
                1 => (at, Vec3::unit_z()),
                2 => (at - n * (eps() * g.r(-25.0, 25.0)), n.cross(any).normalize()),
                3 => (at - n * (eps() * g.r(-25.0, 25.0)), (along - n * along.dot(n)).normalize()),
                4 => (at - n * (eps() * g.r(100.0, 1e5)), n.cross(any).normalize()),
                _ => (Point3::new(0.0, 0.0, c * g.r(-1.0, 1.0)), any.normalize()),
            };
            let o = thru - d * (g.of(&[0.0, 1.0, 5.0, 100.0]) * a.max(c));
            let line = geom::Line { origin: o, dir: UnitVec3::along(d) };
            let d = line.dir.get();
            let say = |r: &Result<WallRoots<f64>, Indeterminate>| match r { Ok(WallRoots::Two([s, t])) => format!("two {s:e} {t:e}"), Ok(WallRoots::Tangent) => "tangent 0 0".into(), Ok(WallRoots::Miss) => "miss 0 0".into(), Ok(_) => "parallel 0 0".into(), Err(_) => "band 0 0".into() };
            let f = line_spheroid_roots(line, (fr, radii), band());
            let l = |x: f64| Interval::from_f64(x);
            let iline = geom::Line { origin: Point3::new(l(o.x), l(o.y), l(o.z)), dir: UnitVec3::along(Vec3::new(l(d.x), l(d.y), l(d.z))) };
            let g2 = line_spheroid_roots(iline, (ifr, iradii), band());
            let isay = match &g2 { Ok(WallRoots::Two([s, t])) => { let e = |x: &Interval| x.ends().map_or((f64::NAN, f64::NAN), |e| (e.lo(), e.hi())); format!("two {:e} {:e} {:e} {:e}", e(s).0, e(s).1, e(t).0, e(t).1) } Ok(WallRoots::Tangent) => "tangent 0 0 0 0".into(), Ok(WallRoots::Miss) => "miss 0 0 0 0".into(), Ok(_) => "parallel 0 0 0 0".into(), Err(_) => "band 0 0 0 0".into() };
            println!("L {a:e} {c:e} {:e} {:e} {:e} {:e} {:e} {:e} {} {isay}", o.x, o.y, o.z, d.x, d.y, d.z, say(&f));
        }
    }
}

// ---- points against bodies -------------------------------------------------
fn arc<T: Real>((a, c): (f64, f64), sweep: f64) -> Segment<T> {
    let at = T::from_f64;
    let centre = Point2::new(at(0.0), at(0.0));
    if a == c { Segment::Arc(Arc2 { centre, radius: at(a), sweep: at(sweep) }) } else { Segment::Ellipse(Ellipse2 { centre, principal: UnitVec2::exact_x(), semi_u: at(a), semi_v: at(c), sweep: at(sweep) }) }
}
/// One piece of the profile's boundary, on the half-plane `ρ ≥ 0`.
#[derive(Clone, Copy, Debug)]
enum Bit { Seg((f64, f64), (f64, f64)), Ell(f64, f64, f64, f64) }
impl Bit {
    fn off(self, (x, y): (f64, f64)) -> f64 {
        match self {
            Bit::Seg((x0, y0), (x1, y1)) => { let (dx, dy) = (x1 - x0, y1 - y0); let t = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0); (x - x0 - t * dx).hypot(y - y0 - t * dy) }
            Bit::Ell(a, c, lo, hi) => {
                let at = |v: f64| (x - a * v.cos()).hypot(y - c * v.sin());
                let (mut l, mut h) = (lo, hi);
                for _ in 0..14 { let s = (h - l) / 40.0; let b = (0..=40).map(|k| l + s * f64::from(k)).min_by(|p, q| at(*p).total_cmp(&at(*q))).unwrap(); l = (b - 1.5 * s).max(lo); h = (b + 1.5 * s).min(hi); }
                at((l + h) / 2.0)
            }
        }
    }
}
struct Shape { name: &'static str, bits: Vec<Bit>, inside: Box<dyn Fn(f64, f64) -> bool> }
fn shapes(a: f64, c: f64) -> Vec<(Shape, Vec<(f64, f64, Option<f64>)>)> {
    // each profile as chain points with the sweep of an arc from it (arc radii by sign list)
    let el = move |x: f64, y: f64, k: f64| (x / (k * a)).powi(2) + (y / (k * c)).powi(2) < 1.0;
    let mut out = Vec::new();
    for (name, lo, hi) in [("whole", -FRAC_PI_2, FRAC_PI_2), ("dome", 0.0, FRAC_PI_2), ("cap", 1.2, FRAC_PI_2), ("most", -1.3, FRAC_PI_2), ("zone", -0.6, 0.6), ("hizone", 0.4, 1.4)] {
        let (yl, yh) = (if lo == -FRAC_PI_2 { -c } else { c * lo.sin() }, if hi == FRAC_PI_2 { c } else { c * hi.sin() });
        let mut ch = Vec::new();
        let mut bits = vec![Bit::Ell(a, c, lo, hi)];
        if lo == -FRAC_PI_2 { ch.push((0.0, -c, Some(hi - lo))) } else { ch.push((0.0, yl, None)); ch.push((a * lo.cos(), yl, Some(hi - lo))); bits.push(Bit::Seg((0.0, yl), (a * lo.cos(), yl))); }
        if hi != FRAC_PI_2 { ch.push((a * hi.cos(), yh, None)); bits.push(Bit::Seg((0.0, yh), (a * hi.cos(), yh))); }
        ch.push((0.0, yh, None));
        out.push((Shape { name, bits, inside: Box::new(move |x, y| el(x, y, 1.0) && y > yl && y < yh) }, ch));
    }
    out.push((Shape { name: "bowl", bits: vec![Bit::Ell(a, c, -FRAC_PI_2, 0.0), Bit::Ell(0.8 * a, 0.8 * c, -FRAC_PI_2, 0.0), Bit::Seg((0.8 * a, 0.0), (a, 0.0))], inside: Box::new(move |x, y| el(x, y, 1.0) && !el(x, y, 0.8) && y < 0.0) },
        vec![(0.0, -c, Some(FRAC_PI_2)), (a, 0.0, None), (0.8 * a, 0.0, Some(-FRAC_PI_2)), (0.0, -0.8 * c, None)]));
    out
}
fn build<T: Decide + topo::AtRestPolicy>(name: &str, ch: &[(f64, f64, Option<f64>)], (a, c): (f64, f64), turn: Option<f64>) -> Option<Body<T>> {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let l: ProfileLoop<T> = RawLoop::new(ch.iter().map(|&(x, y, s)| (Point2::new(T::from_f64(x), T::from_f64(y)), match s { None => Segment::Line, Some(s) => arc(if name == "bowl" && s < 0.0 { (0.8 * a, 0.8 * c) } else { (a, c) }, s) })).collect::<Vec<_>>());
        let vp = Profile::new(SketchPlane::xy(), vec![l]).validate(tol()).ok()?;
        let t = turn.map_or(Revolution::Full, |b| Revolution::Partial(T::from_f64(b)));
        sweep::revolve(&vp, RevolveAxis { origin: Point2::origin(), dir: Vec2::new(T::zero(), T::one()) }, t, tol()).ok().map(|r| r.body.into_body())
    }));
    r.ok().flatten()
}
#[derive(Default)]
struct Tally { asked: usize, sided: usize, on: usize, refused: usize, far_refused: usize, worst: f64, wrong: usize }
fn points<T: Decide + topo::AtRestPolicy + Bounds>(what: &str, radii: &[(f64, f64)], per: usize, make: fn(f64, f64) -> T, width: f64) {
    let mut g = Rng(7);
    let mut why = std::collections::BTreeMap::<String, usize>::new();
    for &(a, c) in radii {
        for (sh, ch) in shapes(a, c) {
            for turn in [None, Some(1.0), Some(4.0)] {
                let Some(b) = build::<T>(sh.name, &ch, (a, c), turn) else { println!("  no body {} ({a},{c}) {turn:?}", sh.name); continue };
                let (axis, by, sh3) = (UnitVec3::along(Vec3::new(1.0, 2.0, -0.7)), 1.1, Vec3::new(0.3, -0.2, 0.5));
                let posed = per % 2 == 1;
                let t = |x: f64| T::from_f64(x);
                let b = if posed { let m = RigidMotion::rotation_about_axis(Point3::new(t(sh3.x), t(sh3.y), t(sh3.z)), UnitVec3::along(Vec3::new(t(1.0), t(2.0), t(-0.7))), t(by)).unwrap(); topo::transform_rigid(&b, &m).unwrap() } else { b };
                let m64 = RigidMotion::rotation_about_axis(Point3::new(sh3.x, sh3.y, sh3.z), axis, by).unwrap();
                let mut y = Tally { worst: 0.0, ..Tally::default() };
                for i in 0..per {
                    let k = g.of(&[11.0, 12.0, 15.0, 20.0, 40.0, 100.0, 300.0, 1000.0, 1e4, 1e6]) * g.of(&[1.0, -1.0]) * eps();
                    let bit = sh.bits[i % sh.bits.len()];
                    let near = |g: &mut Rng, lo: f64, hi: f64| match i % 4 { 0 => lo + eps() / a.max(c) * 10f64.powf(g.r(0.5, 5.0)), 1 => hi - eps() / a.max(c) * 10f64.powf(g.r(0.5, 5.0)), 2 => g.of(&[lo, hi]), _ => g.r(lo, hi) };
                    let (rho, h) = match bit {
                        Bit::Ell(a, c, lo, hi) => { let v = near(&mut g, lo, hi); let (nx, ny) = (v.cos() / a, v.sin() / c); let l = nx.hypot(ny); (a * v.cos() + k * nx / l, c * v.sin() + k * ny / l) }
                        Bit::Seg(p, q) => { let s = near(&mut g, 0.0, 1.0); (p.0 + s * (q.0 - p.0), p.1 + s * (q.1 - p.1) + k) }
                    };
                    let (rho, h) = if i % 7 == 6 { (a * g.r(0.0, 1.2), c * g.r(-1.2, 1.2)) } else { (rho, h) };
                    let th = match turn { None => g.of(&[0.0, 1.0, g.0 as f64 % TAU]), Some(t) => g.of(&[0.5 * t, 0.1, t - 0.01, t + 0.02, -0.02]) };
                    // the revolve turns x toward -z
                    let q0 = Point3::new(rho * th.cos(), h, -rho * th.sin());
                    let off = sh.bits.iter().map(|b| b.off((rho.abs(), h))).fold(f64::INFINITY, f64::min);
                    let off = match turn { None => off, Some(t) => { let cap = [0.0, t].iter().map(|x| ((th - x).sin() * rho).abs()).fold(f64::INFINITY, f64::min); off.min(cap) } };
                    if off < 2.0 * eps() + 2.0 * width { continue }
                    let within = turn.is_none_or(|t| { let u = th.rem_euclid(TAU); u > 0.0 && u < t }) != (rho < 0.0 && turn.is_some());
                    let inn = sh.inside.as_ref()(rho.abs(), h) && within;
                    if rho < 0.0 && turn.is_some() { continue }
                    let q0 = if posed { m64.transform_point(q0) } else { q0 };
                    let q = Point3::new(make(q0.x, width), make(q0.y, width), make(q0.z, width));
                    y.asked += 1;
                    match catch_unwind(AssertUnwindSafe(|| topo::point_in_solid(&b, q, band(), tol()))) {
                        Err(_) => { y.wrong += 1; println!("PANIC {} ({a},{c}) {turn:?} at ({rho:e},{h:e},{th})", sh.name) }
                        Ok(Ok(S::OnBoundary)) => { y.on += 1; y.wrong += 1; println!("WRONG on: {} ({a},{c}) {turn:?} at ({rho:e},{h:e},{th}) {} eps off", sh.name, off / eps()) }
                        Ok(Ok(s)) => { y.sided += 1; if (s == S::In) != inn { y.wrong += 1; println!("WRONG {s:?}: {} ({a},{c}) {turn:?} at ({rho:e},{h:e},{th}) {} eps off", sh.name, off / eps()) } }
                        Ok(Err(e)) => { y.refused += 1; if off > 10.5 * eps() + 4.0 * width { y.far_refused += 1; y.worst = y.worst.max(off / eps()); *why.entry(format!("({a},{c}) {}", format!("{e:?}").chars().filter(|c| !c.is_ascii_digit()).take(110).collect::<String>())).or_default() += 1; } }
                    }
                }
                println!("PIP {what} {} ({a},{c}) {turn:?} posed {posed}: asked {} sided {} refused {} of them past 10.5eps {} (to {:.0} eps) WRONG {}", sh.name, y.asked, y.sided, y.refused, y.far_refused, y.worst, y.wrong);
            }
        }
    }
    for (w, n) in why { println!("WHY {n} {w}") }
}
#[test]
fn pip_f64() { points::<f64>("f64", &RADII, 400, |x, _| x, 0.0); }
#[test]
fn pip_f64_posed() { points::<f64>("f64", &RADII, 401, |x, _| x, 0.0); }
const FEW: [(f64, f64); 5] = [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 100.0), (100.0, 1.0)];
#[test]
fn pip_interval() { points::<Interval>("Interval", &FEW, 120, |x, _| Interval::from_f64(x), 0.0); }
#[test]
fn pip_boxes() {
    for w in [1.0, 100.0] { points::<Interval>(&format!("box {w} eps"), &FEW, 120, |x, w| Interval::from_bounds(x - w, x + w), w * eps()); }
}
#[test]
fn pip_dual() { points::<Dual64>("Dual64", &FEW, 200, |x, _| Dual64::from_f64(x), 0.0); }

// ---- cavities -------------------------------------------------------------
fn hollow(o: (f64, f64), i: (f64, f64), at: f64) -> Option<Body<f64>> {
    let p = |y: f64| Point2::new(0.0, y);
    let lift = |s: Segment<f64>| match s { Segment::Arc(a) => Segment::Arc(Arc2 { centre: p(at), ..a }), Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 { centre: p(at), ..e }), s => s };
    let l = RawLoop::new([(p(-o.1), arc(o, PI)), (p(o.1), Segment::Line), (p(at + i.1), lift(arc(i, -PI))), (p(at - i.1), Segment::Line)]);
    let vp = Profile::new(SketchPlane::xy(), vec![l]).validate(tol()).ok()?;
    sweep::revolve(&vp, RevolveAxis { origin: p(0.0), dir: Vec2::new(0.0, 1.0) }, Revolution::Full, tol()).ok().map(|r| r.body.into_body())
}
fn told(b: &Body<f64>, table: &[(f64, f64)]) -> Body<f64> {
    let mut m = b.clone();
    topo::test_support::restate_geometry(&mut m, |_, x: f64| table.iter().find(|(p, _)| (x - p).abs() < 1e-12 * p.abs().max(1e-3)).map_or(x, |t| t.1));
    m
}
/// The cavity moved up by its pole `k` eps past the outer pole; and grown at its
/// equator `k` eps past the outer equator (coaxial and concentric).
#[test]
fn cavities_out() {
    for (o, i) in [((1.0, 1.0), (0.31, 0.31)), ((1.0, 1.5), (0.31, 0.52)), ((1.5, 1.0), (0.52, 0.31)), ((1.0, 10.0), (0.31, 0.52)), ((10.0, 1.0), (0.52, 0.31)), ((1.0, 100.0), (0.31, 0.52)), ((100.0, 1.0), (31.0, 0.27)), ((1.0, 100.0), (0.27, 31.0)), ((1.0, 0.01), (0.31, 0.0037))] {
        let at = 0.0013;
        let Some(b) = hollow(o, i, at) else { println!("no hollow {o:?} {i:?}"); continue };
        let names = |m: &Body<f64>| topo::validate_geometric(m, tol()).err().map_or("PASSES".into(), |e| e.iter().map(|e| format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_owned()).collect::<Vec<_>>().join("+"));
        print!("CAV {o:?} {i:?}: built {};", names(&b));
        for k in [-100.0, -20.0, 0.0, 2.0, 5.0, 11.0, 20.0, 50.0, 100.0, 1000.0, 1e5] {
            let to = o.1 - i.1 + k * eps();
            print!(" up {k}: {};", names(&told(&b, &[(at, to), (at + i.1, to + i.1), (at - i.1, to - i.1)])));
        }
        for k in [-100.0, -20.0, 0.0, 2.0, 5.0, 11.0, 20.0, 50.0, 100.0, 1000.0, 1e5] {
            let r = o.0 + k * eps();
            print!(" out {k}: {};", names(&told(&b, &[(i.0, r), (-i.0, -r)])));
        }
        println!();
    }
}
/// Control of `cavities_out`'s "out": a sphere's cavity grown through a cylinder's wall,
/// its poles well inside. And what the embedding door says of both.
#[test]
fn cavity_through_a_wall() {
    let p = |x: f64, y: f64| Point2::new(x, y);
    let says = |m: &Body<f64>| topo::validate_geometric(m, tol()).err().map_or("PASSES".into(), |e| format!("{e:?}").chars().take(60).collect::<String>());
    let emb = |m: &Body<f64>| if std::env::var("W5_EMB").is_ok() { verdict(m) } else { String::new() };
    let l = RawLoop::new([(p(0.0, -2.0), Segment::Line), (p(1.0, -2.0), Segment::Line), (p(1.0, 2.0), Segment::Line), (p(0.0, 2.0), Segment::Line), (p(0.0, 0.31), arc((0.31, 0.31), -PI)), (p(0.0, -0.31), Segment::Line)]);
    let vp = Profile::new(SketchPlane::xy(), vec![l]).validate(tol()).unwrap();
    let b = sweep::revolve(&vp, RevolveAxis { origin: p(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, Revolution::Full, tol()).unwrap().body.into_body();
    println!("WALL sphere built: {}", says(&b));
    for r in [0.9, 1.0001, 1.1, 1.5] { let m = told(&b, &[(0.31, r), (-0.31, -r)]); println!("WALL sphere {r}: {} | {}", says(&m), emb(&m)); }
    let b = hollow((1.0, 1.5), (0.31, 0.52), 0.0013).unwrap();
    for r in [0.8, 1.0001, 1.1, 1.5] { let m = told(&b, &[(0.31, r), (-0.31, -r)]); println!("WALL spheroid {r}: {} | {}", says(&m), emb(&m)); }
}

fn verdict(m: &Body<f64>) -> String {
    let r = catch_unwind(AssertUnwindSafe(|| {
        let of = topo::geometric(m, tol()).map_err(|e| format!("not at rest: {e:?}"))?;
        let budgets = topo::clearance::Budgets { max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 };
        let faces = m.faces().map(|(f, _)| f).collect();
        Ok::<_, String>(format!("{:?}", topo::clearance::embedded(&of, faces, band(), budgets).verdict))
    }));
    r.unwrap_or_else(|_| Err("PANIC".into())).unwrap_or_else(|e| e).chars().take(130).collect()
}
/// The other report's thin bowls, sound; and the same with the inner wall crossed over
/// the outer one between its ends, which no ends show.
#[test]
fn thin_bowls() {
    for r in [(1.0, 1.0), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0)] {
        let only = |k: &str, x: f64| std::env::var(k).map_or(true, |v| v.split(',').any(|v| v.parse::<f64>().unwrap() == x));
        if !only("W5_A", r.0) || !only("W5_C", r.1) { continue }
        for wall in [0.3, 0.2, 0.1, 0.03, 0.01, 0.003, 0.001] {
            if !only("W5_WALL", wall) { continue }
            for bored in [false, true] {
                for turn in [None, Some(1.0)] {
                    let (a, c) = r;
                    let i = (a - wall, c - wall);
                    let top = if bored { 1.0 } else { FRAC_PI_2 };
                    let at = |(a, c): (f64, f64)| if bored { Point2::new(a * top.cos(), c * top.sin()) } else { Point2::new(0.0, c) };
                    let l: ProfileLoop<f64> = RawLoop::new([(Point2::new(a, 0.0), arc(r, top)), (at(r), Segment::Line), (at(i), arc(i, -top)), (Point2::new(i.0, 0.0), Segment::Line)]);
                    let Ok(vp) = Profile::new(SketchPlane::xy(), vec![l]).validate(tol()) else { println!("BOWL {r:?} {wall} bored {bored}: no profile"); continue };
                    let t = turn.map_or(Revolution::Full, Revolution::Partial);
                    let Ok(b) = sweep::revolve(&vp, RevolveAxis { origin: Point2::origin(), dir: Vec2::new(0.0, 1.0) }, t, tol()) else { println!("BOWL {r:?} {wall}: no revolve"); continue };
                    let s = std::time::Instant::now();
                    println!("BOWL {r:?} wall {wall} bored {bored} {turn:?}: {} {:.2}s", verdict(&b.body.into_body()), s.elapsed().as_secs_f64());
                }
            }
        }
    }
}
/// Least radii of curvature down to a few tens of ε at 1e-6.
#[test]
fn pip_small() { points::<f64>("small", &[(0.1, 0.003), (0.003, 0.1), (1.0, 0.01), (0.01, 1.0), (0.05, 0.001), (0.001, 0.05), (0.002, 0.002)], 200, |x, _| x, 0.0); }
/// One cylinder, a cavity on its axis grown through its wall: a sphere's, and
/// spheroids' beside it, cavity heights apart. What each answers.
#[test]
fn cavity_through_one_wall() {
    let p = |x: f64, y: f64| Point2::new(x, y);
    for squash in [1.0, 1.001, 0.999, 1.7, 0.5] {
        let i = (0.31, 0.31 * squash);
        let l = RawLoop::new([(p(0.0, -2.0), Segment::Line), (p(1.0, -2.0), Segment::Line), (p(1.0, 2.0), Segment::Line), (p(0.0, 2.0), Segment::Line), (p(0.0, i.1), arc(i, -PI)), (p(0.0, -i.1), Segment::Line)]);
        let vp = Profile::new(SketchPlane::xy(), vec![l]).validate(tol()).unwrap();
        let b = sweep::revolve(&vp, RevolveAxis { origin: p(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, Revolution::Full, tol()).unwrap().body.into_body();
        print!("ONEWALL c/a {squash}:");
        for r in [0.9, 1.0001, 1.01, 1.05, 1.1, 1.13] {
            let m = told(&b, &[(i.0, r), (-i.0, -r), (i.1, r * squash), (-i.1, -r * squash)]);
            print!(" {r}: {};", topo::validate_geometric(&m, tol()).err().map_or("PASSES".into(), |e| e.iter().map(|e| format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_owned()).collect::<Vec<_>>().join("+")));
        }
        println!();
    }
}

/// A sphere's cavity out through its cylinder's wall, by the depth: each validation door, the
/// finish that a user's body passes, and a cut that leaves the crossing alone.
#[test]
fn cavity_through_a_wall_at_every_door() {
    let p = |x: f64, y: f64| Point2::new(x, y);
    let l = RawLoop::new([(p(0.0, -2.0), Segment::Line), (p(1.0, -2.0), Segment::Line), (p(1.0, 2.0), Segment::Line), (p(0.0, 2.0), Segment::Line), (p(0.0, 0.31), arc((0.31, 0.31), -PI)), (p(0.0, -0.31), Segment::Line)]);
    let axis = RevolveAxis { origin: p(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let rev = |l: ProfileLoop<f64>| sweep::revolve(&Profile::new(SketchPlane::xy(), vec![l]).validate(tol()).unwrap(), axis, Revolution::Full, tol()).unwrap().body.into_body();
    let b = rev(l);
    // a slab off the top, y from 1.8 up: far from the sphere
    let cut = rev(RawLoop::new([(p(0.0, 1.8), Segment::Line), (p(3.0, 1.8), Segment::Line), (p(3.0, 3.0), Segment::Line), (p(0.0, 3.0), Segment::Line)]));
    let first = |s: String| s.chars().take(90).collect::<String>();
    for out in [-0.1, 0.0, 2.0 * eps(), 12.0 * eps(), 100.0 * eps(), 1e-6, 1e-5, 1e-4, 1e-3, 2e-3, 3e-3, 4e-3, 5e-3, 6e-3, 8e-3, 1e-2, 0.05, 0.1] {
        let r = 1.0 + out;
        let m = told(&b, &[(0.31, r), (-0.31, -r)]);
        let say = |r: Result<(), Vec<topo::ValidationError>>| r.err().map_or("ok".into(), |e| first(format!("{:?}", e[0])));
        print!("DOORS out {out:e} m ({:.0} eps): tiers 1-2 {}; closed {}; tier 3 {}; pseudomanifold {};", out / eps(), say(topo::validate(&m)), say(topo::validate_closed(&m)), say(topo::validate_geometric(&m, tol())), say(topo::validate_pseudomanifold(&m, &topo::ContactRecords::default(), tol())));
        let done = catch_unwind(AssertUnwindSafe(|| topo::test_support::finished("m", m.clone(), tol())));
        match done {
            Err(_) => println!(" finish refuses"),
            Ok(f) => {
                let c = topo::test_support::finished("cut", cut.clone(), tol());
                let r = catch_unwind(AssertUnwindSafe(|| topo::subtract(&f, &c, tol()).map(|r| r.body().map(|b| b.body.faces().count())).map_err(|e| first(format!("{e:?}")))));
                println!(" finish ok; a slab cut off its top: {:?}", r.unwrap_or_else(|_| Err("panic".into())));
            }
        }
    }
}
