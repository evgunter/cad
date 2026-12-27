#![allow(unused)]
//! Review driver: `gen SEED out.step`, `holes N out.step`, `read F...`.
#![allow(warnings, clippy::all)]
use core::f64::consts::{FRAC_PI_2, FRAC_PI_8, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, RawLoop, SketchPlane};
use std::panic::{AssertUnwindSafe, catch_unwind};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::{Revolution, RevolveAxis, ScrewSection, screw_sweep};
use profile::{ConstructedProfile, Start, start};
use geom_core::Vec2;
use sweep::test_support as ts;
use topo::{AtRestBody, Body, BooleanResult};

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
}
fn tol() -> Tol { Tol::witness() }
fn at_rest(b: &Body<f64>) -> AtRestBody<f64> {
    topo::test_support::finished("body", b.clone(), tol())
}
fn turned(points: &[(f64, f64, f64)], ang: f64, tilt: f64, at: Vec3<f64>) -> AtRestBody<f64> {
    let points: Vec<_> = points.iter().map(|&(r, x, b)| (Point2::new(r, x), b)).collect();
    let tool = ts::revolved_about_y(points, Revolution::Full, tol());
    let mv = |b: &AtRestBody<f64>, a: Affine3<f64>| {
        let lay = geom_core::test_support::rigid(&a, tol());
        at_rest(&topo::transform_rigid(b, &lay).unwrap())
    };
    let b = mv(&at_rest(&tool), Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), tilt));
    let b = mv(&b, Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), ang - FRAC_PI_2));
    let t = geom_core::RigidMotion::translation(at).unwrap();
    at_rest(&topo::transform_rigid(&b, &t).unwrap())
}
fn base(r: &mut R, s: f64, kind: usize) -> AtRestBody<f64> {
    let q = FRAC_PI_8.tan();
    let n = 2 + r.n(3);
    let deg = if n == 2 { 1 } else { 1 + r.n(2).min(n - 2) };
    let secs: Vec<_> = (0..n).map(|i| {
        let z = s * (-1.0 + 2.2 * i as f64 / (n - 1) as f64);
        let x = s * r.r(0.8, 1.4);
        let y = x * r.r(0.75, 0.85);
        let (dx, dy) = (s * r.r(-0.1, 0.1), s * r.r(-0.1, 0.1));
        let c = s * 0.3;
        let pts: Vec<(f64, f64, f64)> = match kind {
            0 => vec![(-x, -y, 0.0), (x, -y, 0.0), (x, y, 0.0), (-x, y, 0.0)],
            1 => vec![(-x, -y, 0.0), (x, -y, 0.0), (x, y - c, q), (x - c, y, 0.0), (-x, y, 0.0)],
            _ => vec![(x, 0.0, q), (0.0, x, q), (-x, 0.0, q), (0.0, -x, q)],
        };
        let pts = pts.into_iter().map(|(a, b, u)| (Point2::new(a + dx, b + dy), u)).collect::<Vec<_>>();
        let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
        Profile::new(plane, vec![bulge_loop(pts)]).validate(tol()).unwrap()
    }).collect();
    let l = sweep::loft_profiles(&secs, &sweep::LoftMatch::InOrder, deg, tol()).unwrap();
    at_rest(&l.body)
}
fn boolean(a: &AtRestBody<f64>, b: &AtRestBody<f64>, add: bool) -> AtRestBody<f64> {
    let r = if add { topo::union(a, b, tol()) } else { topo::subtract(a, b, tol()) };
    match r.unwrap_or_else(|e| panic!("kernel: {e:?}")) {
        BooleanResult::Body(r) => at_rest(&r.body),
        _ => panic!("kernel: no one body"),
    }
}
fn make(seed: u64) -> (String, AtRestBody<f64>) {
    let mut r = R(seed.wrapping_mul(7919));
    let s = 10f64.powf(r.r(-1.0, 0.3));
    let bk = r.n(3);
    let b = base(&mut r, s, bk);
    let q = FRAC_PI_8.tan();
    let rad = s * r.r(0.08, 0.3);
    let ang = r.r(-PI, PI);
    let tilt = r.r(-0.5, 0.5);
    let at = Vec3::new(s * r.r(-0.15, 0.15), s * r.r(-0.15, 0.15), s * r.r(-0.2, 0.2));
    let k = r.n(6);
    let (a, z) = (0.1 * s, 3.0 * s);
    let (name, tool, add) = match k {
        0 => ("drill", turned(&[(0.0, a, 0.0), (rad, a, 0.0), (rad, z, 0.0), (0.0, z, 0.0)], ang, tilt, at), false),
        1 => ("sink", turned(&[(0.0, a, 0.0), (rad * 0.6, a, 0.0), (rad * 0.6, 0.6 * s, 0.0), (rad * 0.6 + 0.9 * s, 1.5 * s, 0.0), (0.0, 1.5 * s, 0.0)], ang, tilt, at), false),
        2 => ("round", turned(&[(0.0, a, 0.0), (rad, a, 0.0), (rad, 0.8 * s, -q), (rad + 0.4 * s, 1.2 * s, 0.0), (rad + 0.4 * s, 2.0 * s, 0.0), (0.0, 2.0 * s, 0.0)], ang, tilt, at), false),
        3 | 4 => {
            let d = s * r.r(0.8, 1.2);
            let c = Vec3::new(d * ang.cos(), d * ang.sin(), at.z) ;
            (if k == 3 { "ball-" } else { "ball+" }, at_rest(&ts::ball_poled(rad * 1.5, c, Vec3::new(r.r(0.2, 1.0), r.r(0.1, 1.0), r.r(0.1, 0.9)), tol())), k == 4)
        }
        _ => ("through", turned(&[(0.0, -z, 0.0), (rad, -z, 0.0), (rad, z, 0.0), (0.0, z, 0.0)], ang, tilt, at), false),
    };
    (format!("{name}/{bk} s={s:.3}"), boolean(&b, &tool, add))
}
fn holes(n: usize) -> AtRestBody<f64> {
    let sections = [(1.0, 0.8, -1.0), (1.4, 1.12, 0.0), (1.0, 0.8, 1.2)].map(|(x, y, z)| {
        let c = [(-x, -y), (x, -y), (x, y), (-x, y)].map(|(x, y)| Point2::new(x, y));
        Profile::new(SketchPlane::xy_at(Point3::new(0.0, 0.0, z)), vec![RawLoop::polygon(c)]).validate(tol()).unwrap()
    });
    let mut b = at_rest(&sweep::loft_profiles(&sections, &sweep::LoftMatch::InOrder, 2, tol()).unwrap().body);
    let side = (n as f64).sqrt().ceil() as usize;
    for i in 0..n {
        let (y, z) = ((i % side) as f64, (i / side) as f64);
        let f = |x: f64| if side == 1 { 0.0 } else { (x / (side - 1) as f64 - 0.5) * 1.2 };
        let rr = 0.35 / side as f64;
        let t = turned(&[(0.0, 0.5, 0.0), (rr, 0.5, 0.0), (rr, 3.0, 0.0), (0.0, 3.0, 0.0)], 0.0, 0.0, Vec3::new(0.0, f(y), f(z)));
        b = boolean(&b, &t, false);
    }
    b
}
/// A loft's corner edge grazed by a drill: the chord it cuts of the edge is
/// about `chord` long.
fn near(chord: f64) -> AtRestBody<f64> {
    let sections = [(1.0, 0.8, -1.0), (1.4, 1.12, 0.0), (1.0, 0.8, 1.2)].map(|(x, y, z)| {
        let c = [(-x, -y), (x, -y), (x, y), (-x, y)].map(|(x, y)| Point2::new(x, y));
        Profile::new(SketchPlane::xy_at(Point3::new(0.0, 0.0, z)), vec![RawLoop::polygon(c)]).validate(tol()).unwrap()
    });
    let b = at_rest(&sweep::loft_profiles(&sections, &sweep::LoftMatch::InOrder, 2, tol()).unwrap().body);
    let a = 0.8f64.atan2(1.0);
    let rr: f64 = 0.2;
    let d = (rr * rr - chord * chord / 4.0).sqrt();
    let at = Vec3::new(-d * a.sin(), d * a.cos(), 0.0);
    let t = turned(&[(0.0, 0.5, 0.0), (rr, 0.5, 0.0), (rr, 3.0, 0.0), (0.0, 3.0, 0.0)], a, 0.0, at);
    boolean(&b, &t, false)
}
fn census(b: &AtRestBody<f64>) -> String {
    let c = topo::test_support::arena_counts(b);
    format!("{}/{}/{}/{}/{}", c.solids, c.shells, c.faces, c.edges, c.vertices)
}
fn vol(b: &AtRestBody<f64>) -> (f64, f64) {
    let step = topo::test_support::pinned_len(tol()).max(1e-6);
    let r = topo::test_support::volume_at("v", b, tol(), step);
    (r.volume, r.volume_pad)
}
fn text(b: &AtRestBody<f64>) -> String {
    step_export::step_string(b, &step_export::StepOptions::default(), tol()).unwrap()
}
/// The axis of every screw here, the sketch's second.
fn axis() -> RevolveAxis<f64> {
    RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    }
}

/// An M6 rod: a crest an eighth of the pitch wide, a root a quarter, and
/// the two flanks between them.
fn rod(pitch: f64, turns: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let (crest, root) = (3e-3, 3e-3 - 0.541e-3);
    let p = |radius: f64, along: f64| Point2::new(radius, along * pitch.abs());
    let outline = start(p(crest, 0.0))
        .line_to(p(crest, 0.125), tol)
        .and_then(|o| o.line_to(p(root, 0.4375), tol))
        .and_then(|o| o.line_to(p(root, 0.6875), tol))
        .and_then(|o| o.line_to(p(crest, 1.0), tol))
        .unwrap()
        .end(tol)
        .unwrap()
        .chain;
    let section = ScrewSection::Around {
        outline: &outline,
        plane: SketchPlane::zx(),
        axis: axis(),
    };
    screw_sweep(section, pitch, turns, tol)
        .expect("the rod is swept")
        .body
}

/// A spring of square wire, 1 mm across and 5 mm from its axis.
fn spring(pitch: f64, turns: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let p = |x: f64, y: f64| Point2::new(5e-3 + 0.5e-3 * x, 0.5e-3 * y);
    let square = start(p(-1.0, -1.0))
        .line_to(p(1.0, -1.0), tol)
        .and_then(|o| o.line_to(p(1.0, 1.0), tol))
        .and_then(|o| o.line_to(p(-1.0, 1.0), tol))
        .and_then(|o| o.line_to(Start, tol))
        .unwrap();
    let profile = ConstructedProfile::new(SketchPlane::zx(), vec![square.into()])
        .validate(tol)
        .unwrap();
    let section = ScrewSection::Beside {
        profile: &profile,
        axis: axis(),
    };
    screw_sweep(section, pitch, turns, tol)
        .expect("the spring is swept")
        .body
}


/// scr KIND TURNS out: a spring or a rod, whole or with a blind hole from outside.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let turns: f64 = a[2].parse().unwrap();
    let body = if a[1].starts_with("rod") { rod(1e-3, turns) } else { spring(2e-3, turns) };
    let body = if a[1].ends_with("whole") { body } else {
        // A round pin along the ray at angle `ang` from the screw's axis.
        let (r0, r1, w) = if a[1].starts_with("rod") { (2.8e-3, 4e-3, 0.03e-3) } else { (5.3e-3, 7e-3, 0.15e-3) };
        let ang: f64 = a.get(4).map_or(1.0, |s| s.parse().unwrap());
        let z: f64 = a.get(5).map_or(0.0, |s| s.parse().unwrap());
        let pin = turned(&[(0.0, r0, 0.0), (w, r0, 0.0), (w, r1, 0.0), (0.0, r1, 0.0)], ang, 0.0, Vec3::new(0.0, 0.0, z));
        boolean(&body, &pin, a[1].ends_with("boss"))
    };
    std::fs::write(&a[3], text(&body)).unwrap();
    println!("{} {} {}", a[1], a[2], census(&body));
}
