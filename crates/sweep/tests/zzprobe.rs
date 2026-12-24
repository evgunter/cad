#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
//! Reviewer probe: covers of cut balls, rings, lemons, apples against an
//! independent truth (carrier point inside/outside the bricks).
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::Surface;
use geom::cover::Site;
use geom_core::{Band, Interval, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use topo::{Body, FaceContainment, FaceKey, FinishedBody as _};

struct R(u64);
impl R {
    fn n(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.n() }
}
fn env(k: &str, d: u64) -> u64 { std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d) }
fn band() -> Band { Band::linear(Tol::witness()).unwrap() }

trait S: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy + geom_brep::ScalarLanes {}
impl<T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy + geom_brep::ScalarLanes> S for T {}

#[derive(Clone, Debug)]
struct Tool { lo: [f64; 3], hi: [f64; 3], ax: [f64; 3], ang: f64, ax2: [f64;3], ang2: f64, keep: bool }
impl Tool {
    fn at<T: S>(&self) -> RigidMotion<T> {
        let m = |a: [f64; 3], g: f64| {
            let a = Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
            RigidMotion::rotation(UnitVec3::new(a, "p", band()).unwrap(), T::from_f64(g)).unwrap()
        };
        m(self.ax2, self.ang2).compose(m(self.ax, self.ang)).unwrap()
    }
    fn body<T: S>(&self) -> Body<T> {
        let b = sweep::test_support::brick::<T>((self.lo[0], self.hi[0]), (self.lo[1], self.hi[1]), (self.lo[2], self.hi[2]), Tol::witness());
        topo::transform_rigid(&b, &self.at::<T>()).unwrap()
    }
    /// signed clearance inside the brick
    fn inside(&self, p: Point3<f64>) -> f64 {
        let m = self.at::<f64>();
        let e = |v: Vec3<f64>| m.transform_vec(v);
        let d = p - Point3::origin();
        let c = [d.dot(e(Vec3::unit_x())), d.dot(e(Vec3::unit_y())), d.dot(e(Vec3::unit_z()))];
        (0..3).map(|i| (c[i] - self.lo[i]).min(self.hi[i] - c[i])).fold(f64::INFINITY, f64::min)
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Base { Ball, Ring, Lemon, Apple }
fn base<T: S>(b: Base, s: f64) -> Body<T> {
    let tol = Tol::witness();
    let v = |p: Vec<((f64, f64), f64)>| p.into_iter().map(|((x, y), b)| (Point2::new(T::from_f64(x * s), T::from_f64(y * s)), T::from_f64(b))).collect::<Vec<_>>();
    let prof = match b {
        Base::Ball => return sweep::test_support::ball_poled_y::<T>(T::from_f64(s), Vec3::zero(), tol),
        Base::Ring => vec![((0.7, -0.3), 1.0), ((0.7, 0.3), 1.0)],
        Base::Lemon => vec![((0.0, -1.0), 0.4), ((0.0, 1.0), 0.0)],
        Base::Apple => vec![((0.0, -0.5), 1.6), ((0.0, 0.5), 0.0)],
    };
    sweep::test_support::revolved_about_y_at(v(prof), sweep::Revolution::Full, tol)
}
fn bool_op<T: S>(a: &Body<T>, b: &Body<T>, sub: bool) -> Result<Body<T>, String> {
    let tol = Tol::witness();
    let f = |x: &Body<T>| sweep::test_support::finished("x", x.clone(), tol);
    let (a, b) = (f(a), f(b));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| if sub { topo::subtract(&a, &b, tol) } else { topo::intersect(&a, &b, tol) }));
    let r = r.map_err(|_| "PANIC".to_string())?.map_err(|e| format!("{e:?}").chars().take(60).collect::<String>())?;
    r.body().map(|b| b.body.clone().into_body()).ok_or("empty".into())
}
fn curved<T: S>(b: &Body<T>) -> Vec<FaceKey> {
    b.faces().map(|(k, _)| k).filter(|&k| matches!(b.face_surface(k), Ok(Surface::Sphere { .. } | Surface::Spindle { .. } | Surface::Torus { .. }))).collect()
}
fn point(s: &Surface<f64>, r: &mut R) -> Point3<f64> {
    let end = match s {
        Surface::Sphere { .. } => FRAC_PI_2,
        Surface::Spindle { sheet, .. } => geom::sheet_apex(sheet.major_radius(), sheet.minor_radius()).v,
        _ => PI,
    };
    let v = match (r.n() * 8.0) as u32 { 0 => end - 10f64.powf(r.r(-9.0, -1.0)), 1 => 10f64.powf(r.r(-9.0, -1.0)) - end,
        _ if matches!(s, Surface::Sphere { .. }) => r.r(-1.0, 1.0).asin(), _ => r.r(-end, end) };
    s.eval(r.r(0.0, TAU), v)
}
fn dist<T: S>(c: &geom::cover::Cover<T>, p: Point3<f64>) -> f64 {
    c.distance_range(&Site::Point(p.map(T::from_f64))).0.structure_ends().unwrap().lo()
}

#[derive(Default, Debug)]
struct Stat { built: u32, refused: u32, faces: u32, narrow: u32, pts: u32, misses: u32, door_misses: u32, multi: u32, worst: f64 }

/// Check one body: `truth(p)` clearance of the carrier point from leaving the face set.
fn check<T: S>(what: &str, body: &Body<f64>, cov: &Body<T>, scale: f64, truth: &dyn Fn(Point3<f64>) -> f64, pose: Option<&RigidMotion<f64>>, r: &mut R, n: u32, st: &mut Stat) {
    let faces = curved(body);
    let cf = curved(cov);
    if faces.is_empty() || cf.is_empty() { return; }
    let covers: Vec<_> = cf.iter().map(|&f| topo::face_cover(cov, f, band()).unwrap()).collect();
    for (c, &f) in covers.iter().zip(&cf) {
        st.faces += 1;
        let whole = cov.face_surface(f).unwrap().cover().unwrap();
        let mut m = 0.0f64;
        for d in [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z(), -Vec3::<f64>::unit_x(), -Vec3::<f64>::unit_y(), -Vec3::<f64>::unit_z()] {
            let e = |x: T| x.structure_ends().unwrap().hi();
            m = m.max(e(whole.support(d.map(T::from_f64))) - e(c.support(d.map(T::from_f64))));
        }
        if m > 1e-3 * scale { st.narrow += 1; }
    }
    if faces.len() > 1 { st.multi += 1; }
    let tol = 1e-9 * scale + 20.0 * band().zero();
    let surf = body.face_surface(faces[0]).unwrap().clone();
    let mut found = 0; let mut tries = 0;
    while found < n && tries < 60 * n {
        tries += 1;
        let p = point(&surf, r);
        let home = pose.map_or(p, |m| m.inverse().unwrap().transform_point(p));
        if truth(home) < 1e-6 * scale { continue; }
        found += 1; st.pts += 1;
        let ds: Vec<f64> = covers.iter().map(|c| dist(c, p)).collect();
        let d = ds.iter().copied().fold(f64::INFINITY, f64::min);
        st.worst = st.worst.max(d);
        if d > tol { st.misses += 1; if st.misses < 12 { println!("MISS {what}: {p:?} by {d:e}, faces {}", faces.len()); } }
        if faces.len() > 1 && faces == cf && found % 4 == 0 {
            for (i, &f) in faces.iter().enumerate() {
                if matches!(topo::curved_face_containment(body, f, p, band()), Ok(Some(FaceContainment::In))) && ds[i] > tol {
                    st.door_misses += 1; if st.door_misses < 12 { println!("FACE-MISS {what}: {f:?} {p:?} by {:e}", ds[i]); }
                }
            }
        }
    }
    // the edges of each face
    if faces == cf { for (i, &f) in faces.iter().enumerate() {
        for l in body.proven_edges(f) { let d = dist(&covers[i], l); if d > tol { st.misses += 1; println!("EDGE-MISS {what}: {f:?} {l:?} by {d:e}"); } }
    } }
}
trait Edges { fn proven_edges(&self, f: FaceKey) -> Vec<Point3<f64>>; }
impl Edges for Body<f64> {
    fn proven_edges(&self, f: FaceKey) -> Vec<Point3<f64>> {
        common::cap_rims::face_edges(self, f).into_iter()
            .filter_map(|e| self.get_curve_geom(self.get_edge(e)?.curve)?.certified())
            .flat_map(|c| { let (a, b) = c.params(); (0..=40).map(move |i| c.carrier().eval(a + (b - a) * f64::from(i) / 40.0)) }).collect()
    }
}
mod common;

fn unit(r: &mut R) -> [f64; 3] { loop { let v = [r.r(-1., 1.), r.r(-1., 1.), r.r(-1., 1.)]; let n = (v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt(); if n > 0.1 && n < 1.0 { return v; } } }
fn tool(b: Base, s: f64, r: &mut R) -> Tool {
    let mut lo = [0.0; 3]; let mut hi = [0.0; 3];
    let one = r.n() < 0.4;
    for i in 0..3 {
        if one { lo[i] = -3.0 * s; hi[i] = 3.0 * s; } else { let c = r.r(-0.8, 0.8); let w = r.r(0.15, 1.3); lo[i] = (c - w) * s; hi[i] = (c + w) * s; }
    }
    if one { lo[1] = r.r(-0.95, 0.95) * s; }
    // Rings and spindles: turned about their axis alone half of the time, planes parallel to it.
    let axial = !matches!(b, Base::Ball);
    let near_pole = matches!(b, Base::Ball) && one && r.n() < 0.35;
    if axial && one { lo[1] = -3.0 * s; lo[0] = r.r(-0.95, 0.95) * s; }
    if near_pole {
        let tilt = r.r(0.05, 3.0);
        lo[1] = (f64::cos(tilt) + if r.n() < 0.5 { 1.0 } else { -1.0 } * 10f64.powf(r.r(-4.5, -1.5))) * s;
        return Tool { lo, hi, ax: [1., 0., 0.], ang: tilt, ax2: [0., 1., 0.], ang2: r.r(0., TAU), keep: r.n() < 0.5 };
    }
    if axial { Tool { lo, hi, ax: [0., 1., 0.], ang: r.r(0., TAU), ax2: [0., 1., 0.], ang2: 0.1, keep: r.n() < 0.5 } }
    else { Tool { lo, hi, ax: unit(r), ang: r.r(0., PI), ax2: unit(r), ang2: r.r(0., PI), keep: r.n() < 0.5 } }
}

fn run<T: S>(b: Base, seed: u64, count: u64, cuts: u32) {
    std::panic::set_hook(Box::new(|i| println!("PANIC {} {}", i.location().unwrap(), i.to_string().chars().take(220).collect::<String>().replace("\n", " "))));
    let mut r = R(seed.wrapping_mul(7919).wrapping_add(cuts as u64 * 131 + b as u64));
    let (mut st, mut dish) = (Stat::default(), Stat::default());
    let mut why = std::collections::BTreeMap::<String, u32>::new();
    for k in 0..count {
        let s = [1.0, 1.0, 0.01, 60.0][(k % 4) as usize];
        let tools: Vec<Tool> = (0..cuts).map(|_| tool(b, s, &mut r)).collect();
        let what = format!("{b:?} s={s} #{k} {tools:?}");
        let mut h = Ok(base::<f64>(b, s));
        let mut c = Ok(base::<T>(b, s));
        for t in &tools {
            h = h.and_then(|h| bool_op(&h, &t.body::<f64>(), !t.keep));
            c = c.and_then(|c| bool_op(&c, &t.body::<T>(), !t.keep));
        }
        let truth = |p: Point3<f64>| tools.iter().map(|t| if t.keep { t.inside(p) } else { -t.inside(p) }).fold(f64::INFINITY, f64::min);
        match (h, c) {
            (Ok(h), Ok(c)) => {
                st.built += 1;
                check::<T>(&what, &h, &c, s, &truth, None, &mut r, 120, &mut st);
                if k % 3 == 0 {
                    let ax = unit(&mut r);
                    let g = r.r(0., PI);
                    let mk = |x: [f64; 3]| Vec3::new(x[0], x[1], x[2]);
                    let m = RigidMotion::translation(Vec3::new(3.0, -20.0, 7.0)).unwrap().compose(RigidMotion::rotation(UnitVec3::new(mk(ax), "p", band()).unwrap(), g).unwrap()).unwrap();
                    let t = topo::transform_rigid(&h, &m).unwrap();
                    check::<f64>(&format!("posed {what}"), &t, &t, s, &truth, Some(&m), &mut r, 60, &mut st);
                }
            }
            (Err(e), _) | (_, Err(e)) => { st.refused += 1; *why.entry(e.chars().take(28).collect()).or_default() += 1; }
        }
        // The dish: the last tool less the solid (one cut), sense against the chart.
        if cuts == 1 {
            let t = &tools[0];
            match (bool_op(&t.body::<f64>(), &base::<f64>(b, s), true), bool_op(&t.body::<T>(), &base::<T>(b, s), true)) {
                (Ok(h), Ok(c)) => { dish.built += 1; check::<T>(&format!("dish {what}"), &h, &c, s, &|p| t.inside(p), None, &mut r, 120, &mut dish); }
                _ => dish.refused += 1,
            }
        }
    }
    println!("{b:?} cuts={cuts} {}: {st:?}\n   dish {dish:?}\n   {why:?}", core::any::type_name::<T>());
    assert_eq!(st.misses + st.door_misses + dish.misses + dish.door_misses, 0);
}
#[test] fn ball1() { run::<f64>(Base::Ball, env("PSEED", 1), env("PN", 100), 1); }
#[test] fn ball2() { run::<f64>(Base::Ball, env("PSEED", 1), env("PN", 100), 2); }
#[test] fn ball3() { run::<f64>(Base::Ball, env("PSEED", 1), env("PN", 100), 3); }
#[test] fn ball1i() { run::<Interval>(Base::Ball, env("PSEED", 1), env("PN", 100) / 4, 1); }
#[test] fn ring1() { run::<f64>(Base::Ring, env("PSEED", 1), env("PN", 100), 1); }
#[test] fn ring2() { run::<f64>(Base::Ring, env("PSEED", 1), env("PN", 100), 2); }
#[test] fn ring1i() { run::<Interval>(Base::Ring, env("PSEED", 1), env("PN", 100) / 4, 1); }
#[test] fn lemon1() { run::<f64>(Base::Lemon, env("PSEED", 1), env("PN", 100), 1); }
#[test] fn lemon2() { run::<f64>(Base::Lemon, env("PSEED", 1), env("PN", 100), 2); }
#[test] fn apple1() { run::<f64>(Base::Apple, env("PSEED", 1), env("PN", 100), 1); }
#[test] fn apple2() { run::<f64>(Base::Apple, env("PSEED", 1), env("PN", 100), 2); }
#[path = "a_sphere_or_spindle_cover_holds_its_face.rs"] mod suite;
#[path = "pair_doors_read_apart.rs"] mod pairs;
#[path = "session_box_reach.rs"] mod session;

/// Operation times over random balls and bricks, and cover read times.
#[test] fn bench() {
    let n = env("PN", 40);
    let mut r = R(env("PSEED", 3));
    let (mut ops, mut reads, mut faces) = (std::time::Duration::ZERO, std::time::Duration::ZERO, 0u32);
    std::panic::set_hook(Box::new(|_| {}));
    for _ in 0..n {
        let (t, t2) = (tool(Base::Ball, 1.0, &mut r), tool(Base::Ball, 1.0, &mut r));
        let (b, x, y) = (base::<f64>(Base::Ball, 1.0), t.body::<f64>(), t2.body::<f64>());
        let at = std::time::Instant::now();
        let h = bool_op(&b, &x, !t.keep).and_then(|h| { let k = bool_op(&h, &y, !t2.keep); let _ = bool_op(&h, &y, t2.keep); k });
        ops += at.elapsed();
        if let Ok(h) = h { for f in curved(&h) { let at = std::time::Instant::now(); for _ in 0..20 { let _ = std::hint::black_box(topo::face_cover(&h, f, band())); } reads += at.elapsed(); faces += 20; } }
    }
    println!("BENCH mode {} ops {:.3}s reads {:.1} us", std::env::var("RVM").unwrap_or_default(), ops.as_secs_f64(), reads.as_secs_f64() * 1e6 / f64::from(faces.max(1)));
}

/// A tilted zone between two circles that neither holds a pole, and thin and special faces.
#[test] fn special() {
    let brick = |x, y, z| sweep::test_support::brick::<f64>(x, y, z, Tol::witness());
    let big = (-3.0, 3.0);
    let rot = |b: &Body<f64>, a: [f64; 3], g: f64| topo::transform_rigid(b, &RigidMotion::rotation(UnitVec3::new(Vec3::new(a[0], a[1], a[2]), "p", band()).unwrap(), g).unwrap()).unwrap();
    let ball = || base::<f64>(Base::Ball, 1.0);
    let mut show = |name: &str, h: Result<Body<f64>, String>| {
        match h { Err(e) => println!("{name}: {e}"), Ok(h) => for f in curved(&h) {
            let c = topo::face_cover(&h, f, band()).unwrap();
            let e = |a: [f64; 3]| c.range_along(Vec3::new(a[0], a[1], a[2]));
            let at = std::time::Instant::now(); for _ in 0..20 { let _ = std::hint::black_box(topo::face_cover(&h, f, band())); }
            println!("{name}: {f:?} loops {} x {:.4?} y {:.4?} z {:.4?} {:.0}us", h.face(f).unwrap().loops().count(), e([1., 0., 0.]), e([0., 1., 0.]), e([0., 0., 1.]), at.elapsed().as_secs_f64() * 5e4);
        } }
    };
    for g in [0.0, 1.0, 2.0, 3.0, 4.0, 5.0] {
        let t = |b: &Body<f64>| rot(b, [0., 1., 0.], g);
        show(&format!("slab turn {g}"), bool_op(&ball(), &t(&brick((0.3, 0.6), big, big)), false));
        let a = bool_op(&ball(), &t(&brick((0.6, 3.0), big, big)), true);
        show(&format!("slab the other order {g}"), a.and_then(|a| bool_op(&a, &t(&brick((0.3, 3.0), big, big)), false)));
    }
    for d in [1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6] {
        // a lune-like sliver between two planes through one line off the poles
        let a = bool_op(&ball(), &rot(&brick((0.3, 3.0), big, big), [0., 1., 0.], 0.5), false);
        show(&format!("crescent {d}"), a.and_then(|a| bool_op(&a, &rot(&rot(&brick((0.3 + 0.1*d, 3.0), big, big), [0., 0., 1.], d), [0., 1., 0.], 0.5), true)));
        show(&format!("thin tilted slab {d}"), bool_op(&ball(), &rot(&rot(&brick((0.3, 0.3 + d), big, big), [0., 0., 1.], 0.4), [0., 1., 0.], 0.5), false));
        show(&format!("small cap {d}"), bool_op(&ball(), &rot(&rot(&brick((1.0 - d, 3.0), big, big), [0., 0., 1.], 0.4), [0., 1., 0.], 0.5), false));
        show(&format!("small hole {d}"), bool_op(&ball(), &rot(&rot(&brick((1.0 - d, 3.0), big, big), [0., 0., 1.], 0.4), [0., 1., 0.], 0.5), true));
    }
    show("through a pole", bool_op(&ball(), &rot(&brick((0.0, 3.0), big, big), [0., 1., 0.], 0.5), false));
    show("net: off-axis rod-ish", bool_op(&ball(), &rot(&brick((0.0, 3.0), (0.0, 3.0), big), [0.3, 1., 0.2], 0.5), false));
}
