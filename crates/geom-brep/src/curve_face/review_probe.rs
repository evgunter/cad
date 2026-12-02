#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Point3, UnitVec3, Vec3};
use super::cross;
use crate::curve_pair::Span;

fn eps() -> f64 {
    std::env::var("CAD_TOLERANCE_EPS").ok().and_then(|s| s.parse().ok()).unwrap_or(1e-9)
}
fn band() -> Band { Band::new(eps(), 10.0 * eps()).unwrap() }

/// P1: the plane lane on a circle span: root 50eps inside the span, start 0.5eps off.
#[test]
fn probe_plane_lane_joined_root() {
    let z = eps();
    let c = Curve3::circle(Point3::origin(), Vec3::unit_y(), 1.0, Vec3::unit_x());
    let beta: f64 = 0.01;
    // circle P(t)=(cos t,0,sin t)?? print to learn the frame
    let p0 = c.eval(0.0);
    let t = c.deriv(0.0);
    println!("P(0)={p0:?} T(0)={t:?}");
    let n = (Vec3::unit_y() * beta.cos() + t * beta.sin()).normalize();
    for along in [0.9, 5.0, 50.0, 500.0] {
        let start = c.eval(-along * z);
        println!("P1 along {along}: start off {:.3}eps", (start - p0).dot(n) / z);
        let s = Surface::Plane { frame: Frame::new(p0, n, Vec3::unit_x()) };
        let got = cross(&Span::new(&c, (-along * z, 1.0)), &s, band());
        println!("   cross: {:?}", got.map(|f| f.meetings.iter().map(|m| (m.on_span)).collect::<Vec<_>>()).map_err(|r| r.windows.len()));
    }
}

/// P2: a chord-end root and a run-joined root at one end: is the run carried?
#[test]
fn probe_held_end_drops_the_run() {
    use super::carrier_distance::run_on;
    use super::cross::place;
    let z = eps();
    let c = Curve3::line(Point3::new(0.0, 0.0, 0.5 * z), UnitVec3::squared(Vec3::unit_x()));
    let span = Span::new(&c, (0.0, 1.0));
    let plane = Surface::Plane { frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()) };
    let on = |run| run_on(&plane, &c, run, band());
    for roots in [vec![30.0 * z], vec![0.5 * z, 30.0 * z], vec![30.0 * z, 0.5 * z]] {
        let placed = place(&span, &roots, &on, band());
        let (m, _w) = placed.read(super::Door::PlaneCrossing, None);
        println!("P2 roots {:?}eps -> {:?}", roots.iter().map(|r| r / z).collect::<Vec<_>>(),
            m.iter().map(|(m, t)| (*t, m.on_span)).collect::<Vec<_>>());
    }
}

/// P3: a touch inside the span, some way from its start.
#[test]
fn probe_inside_touch_near_an_end() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for radius in [1.0, 1000.0] {
        let sphere = Surface::Sphere { frame, radius: geom::Radius::fixture(radius, geom_core::Tol::witness()) };
        let c = Curve3::line(Point3::new(radius, 0.0, 0.0), UnitVec3::squared(Vec3::unit_y()));
        for back in [1e-7, 1e-6, 1e-5, 3e-5, 1e-4, 1e-3, 1e-2] {
            let got = cross(&Span::new(&c, (-back, 1.0)), &sphere, band());
            println!("P3 R={radius} touch {back} inside from start: {}", match got {
                Ok(f) => format!("{:?} {:?}", pn(&f.pose), f.meetings.iter().map(|m| (m.on_span, m.kind)).collect::<Vec<_>>()),
                Err(r) => format!("refused {} windows, found {:?}", r.windows.len(), r.found.iter().map(|m| m.on_span).collect::<Vec<_>>()),
            });
        }
    }
}

/// P4: a whole span within the band of a plane it crosses.
#[test]
fn probe_whole_span_in_band() {
    let z = eps();
    let plane = Surface::Plane { frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()) };
    for (len, sin) in [(1e-3, 1e-7), (1e-3, 1e-6), (1e-4, 1e-6), (2e-6, 5e-4)] {
        let cos = f64::sqrt(1.0 - sin * sin);
        let c = Curve3::line(Point3::new(0.0, 0.0, 0.5 * len * sin), UnitVec3::squared(Vec3::new(cos, 0.0, -sin)));
        let got = cross(&Span::new(&c, (0.0, len)), &plane, band());
        println!("P4 len {len} sin {sin} (ends {:.3}eps off): {}", 0.5 * len * sin / z, match got {
            Ok(f) => format!("{:?} {:?}", pn(&f.pose), f.meetings.iter().map(|m| (m.on_span)).collect::<Vec<_>>()),
            Err(r) => format!("refused {:?}", r.windows.iter().map(|w| (w.window, w.why.diag().and_then(|d| d.predicate))).collect::<Vec<_>>()),
        });
    }
}

fn pn<T: geom_core::Real>(p: &super::Pose<T>) -> &'static str {
    match p { super::Pose::Lies => "Lies", super::Pose::Apart => "Apart", super::Pose::Tangent(_) => "Tangent", super::Pose::Through(_) => "Through", super::Pose::Isolated(_) => "Isolated" }
}

struct Lcg(u64);
impl Lcg {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn r(&mut self, lo: f64, hi: f64) -> f64 { lo + (hi - lo) * self.u() }
    fn log(&mut self, lo: f64, hi: f64) -> f64 { (lo.ln() + (hi.ln() - lo.ln()) * self.u()).exp() }
}

/// P6: fuzz the run certificate: where it says on, sample the run densely.
#[test]
fn probe_fuzz_run_on() {
    use super::carrier_distance::{distance, run_on};
    let z = eps();
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let surfaces = [
        ("plane", Surface::Plane { frame }),
        ("sphere1", Surface::Sphere { frame, radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()) }),
        ("sphere1e-3", Surface::Sphere { frame, radius: geom::Radius::fixture(1e-3, geom_core::Tol::witness()) }),
        ("sphere1e-6", Surface::Sphere { frame, radius: geom::Radius::fixture(1e-6, geom_core::Tol::witness()) }),
        ("cyl", Surface::Cylinder { frame, radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()) }),
        ("cyl1e-5", Surface::Cylinder { frame, radius: geom::Radius::fixture(1e-5, geom_core::Tol::witness()) }),
        ("torus", Surface::Torus { frame, major_radius: 2.0, minor_radius: 0.5 }),
        ("torus-thin", Surface::Torus { frame, major_radius: 1.0, minor_radius: 1e-4 }),
        ("torus-fat", Surface::Torus { frame, major_radius: 1.0, minor_radius: 0.9999 }),
    ];
    let mut g = Lcg(7920);
    let (mut on, mut worst, mut bad) = (0usize, 0.0f64, 0usize);
    for it in 0..400_000 {
        let (name, s) = &surfaces[it % surfaces.len()];
        // a point on/near the surface: project a random point
        let scale = match s { Surface::Sphere { radius, .. } | Surface::Cylinder { radius, .. } => radius.get(), Surface::Torus { .. } => 1.0, _ => 1.0 };
        let q = match s {
            Surface::Torus { major_radius, minor_radius, .. } => {
                let (a, b) = (g.r(0.0, 6.28), g.r(0.0, 6.28));
                let rr = major_radius + minor_radius * b.cos();
                Point3::new(rr * a.cos(), rr * a.sin(), minor_radius * b.sin())
            }
            _ => Point3::new(g.r(-1.0, 1.0) * scale, g.r(-1.0, 1.0) * scale, g.r(-1.0, 1.0) * scale),
        };
        let Some((d0, foot, n)) = distance(s, q) else { continue };
        let _ = d0;
        // a tangent-ish direction with a small slope
        let rnd = Vec3::new(g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0));
        let t = (rnd - n * rnd.dot(n)).normalize();
        let slope = if g.u() < 0.3 { 0.0 } else { g.log(1e-9, 1e-1) * if g.u() < 0.5 { -1.0 } else { 1.0 } };
        let dir = (t + n * slope).normalize();
        let p = foot + n * (g.r(-1.5, 1.5) * z);
        let h = g.log(1e-9, 1e-2) * scale.max(1e-4);
        let (a, b) = (-h * g.u(), h * g.u());
        let c = if g.u() < 0.5 {
            Curve3::line(p, UnitVec3::squared(dir))
        } else {
            // a circle through p with tangent dir there, bending by a random normal
            let r = g.log(1e-6, 1e2);
            let side = dir.cross(n).normalize();
            let phi = g.r(0.0, 6.28);
            let toward = n * phi.cos() + side * phi.sin();
            let axis = dir.cross(toward).normalize();
            Curve3::circle(p + toward * r, axis, r, toward * -1.0)
        };
        let (a, b) = if matches!(c, Curve3::Line(_)) { (a, b) } else {
            let r = match &c { Curve3::Circle(k) => geom::Conic::speed_lo(k), _ => 1.0 };
            (a / r, b / r)
        };
        if !run_on(s, &c, (a, b), band()) { continue; }
        on += 1;
        for k in 0..=400 {
            let u = a + (b - a) * (k as f64) / 400.0;
            let d = distance(s, c.eval(u)).unwrap().0.abs();
            if d > worst { worst = d; }
            if d > z * (1.0 + 1e-6) {
                bad += 1;
                if bad < 6 { println!("P6 COUNTEREXAMPLE {name}: d={:.4}eps at u={u} run=({a},{b}) curve={c:?}", d / z); }
                break;
            }
        }
    }
    println!("P6 certified {on} runs; worst sampled distance {:.6} eps; violations {bad}", worst / z);
}

/// P7: a spline span whose root is 50eps along from a start 0.5eps off the plane.
#[test]
fn probe_spline_joined_root() {
    use geom_core::spline::KnotVector;
    let z = eps();
    let plane = Surface::Plane { frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()) };
    for along in [5.0, 50.0, 500.0] {
        let z0 = along * z * 0.01;
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let zs = [z0, z0 - 0.01 / 3.0, -0.5, -0.5];
        let control = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].into_iter().zip(zs).map(|(x, h)| Point3::new(x, 0.0, h)).collect();
        let net = geom::NurbsCurve3::new(kv, control, vec![1.0; 4]).unwrap();
        let c = Curve3::Nurbs(std::sync::Arc::new(net.clone()));
        let got = cross(&Span::new(&c, net.domain()), &plane, band());
        println!("P7 spline root {along}eps along, start {:.2}eps off: {}", z0 / z, match got {
            Ok(f) => format!("{:?}", f.meetings.iter().map(|m| (m.on_span)).collect::<Vec<_>>()),
            Err(r) => format!("refused {:?} found {:?}", r.windows.iter().map(|w| (w.window, w.why.diag().and_then(|d| d.predicate))).collect::<Vec<_>>(), r.found.iter().map(|m| m.on_span).collect::<Vec<_>>()),
        });
    }
}

/// P8: a touch whose extremum stands in the gap of the span's start by its chord.
#[test]
fn probe_touch_at_a_gap_chord() {
    let z = eps();
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let sphere = Surface::Sphere { frame, radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()) };
    let c = Curve3::line(Point3::new(1.0, 0.0, 0.0), UnitVec3::squared(Vec3::unit_y()));
    for back in [-500.0, -50.0, -5.0, -0.5, 0.5, 5.0, 50.0, 500.0] {
        let got = cross(&Span::new(&c, (-back * z, 1.0)), &sphere, band());
        println!("P8 touch {back}eps inside from the start: {}", match got {
            Ok(f) => format!("{} {:?}", pn(&f.pose), f.meetings.iter().map(|m| (m.on_span)).collect::<Vec<_>>()),
            Err(r) => format!("refused {:?}", r.windows.iter().map(|w| (w.window, w.why.diag().and_then(|d| d.predicate))).collect::<Vec<_>>()),
        });
    }
}
