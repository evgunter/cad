//! Tier 3's time on a few bodies.
#![allow(clippy::all, clippy::disallowed_methods, clippy::disallowed_macros, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Affine3, Decide, Interval, Point2, Point3, Tol, Vec2, Vec3};
use profile::{ConstructedProfile, PlanarChain, SketchPlane, Start, start};
use sweep::test_support as fx;
use sweep::{Revolution, RevolveAxis, ScrewExtent, ScrewSection, screw_sweep};
use topo::{AtRestBody, Body};
use std::time::Instant;
fn tol() -> Tol { Tol::witness() }
fn p2<T: Decide>(x: f64, y: f64) -> Point2<T> { Point2::new(T::from_f64(x), T::from_f64(y)) }
fn axis<T: Decide>() -> RevolveAxis<T> { RevolveAxis { origin: p2(0.0, 0.0), dir: Vec2::new(T::zero(), T::one()) } }
const R: f64 = 3.0e-3; const P: f64 = 1.0e-3; const D: f64 = 0.541_265_877e-3;
fn m6<T: Decide>() -> PlanarChain<T> {
    let at = [(R, 0.0), (R, 0.125 * P), (R - D, 0.4375 * P), (R - D, 0.6875 * P), (R, P)];
    let mut path = start(p2(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).unwrap();
    for &(x, y) in &at[2..] { path = path.line_to(p2(x, y), tol()).unwrap(); }
    path.end(tol()).unwrap().chain
}
macro_rules! screws { ($t:ty) => {{
    let chain = m6::<$t>();
    let f = <$t as geom_core::Real>::from_f64;
    let rod = |n: f64| screw_sweep(ScrewSection::Around { outline: &chain, plane: SketchPlane::zx(), axis: axis::<$t>() }, f(P), ScrewExtent::Turns(f(n)), tol()).unwrap().body;
    let (a, b) = (0.5 * P, 0.5 * P); let x = 5.0e-3;
    let at = [(x - a, -b), (x + a, -b), (x + a, b), (x - a, b)];
    let mut path = start(p2::<$t>(at[0].0, at[0].1)).line_to(p2(at[1].0, at[1].1), tol()).unwrap();
    for &(x, y) in &at[2..] { path = path.line_to(p2(x, y), tol()).unwrap(); }
    let wire = ConstructedProfile::new(SketchPlane::zx(), vec![path.line_to(Start, tol()).unwrap().into()]).validate(tol()).unwrap();
    let spring = screw_sweep(ScrewSection::Beside { profile: &wire, axis: axis::<$t>() }, f(2.0e-3), ScrewExtent::Turns(f(6.0)), tol()).unwrap().body;
    (rod(2.0), rod(12.0), spring)
}}}
fn perforated(rows: usize, around: usize) -> AtRestBody<f64> {
    let rod = |r: f64, z0: f64, h: f64| fx::finished("rod", fx::prism_at(vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)], z0, h, tol()), tol());
    let mut body = rod(1.0, 0.0, 0.5 * (rows as f64 + 1.0));
    let drill = rod(0.12, 0.5, 1.5);
    for i in 0..rows { for j in 0..around {
        let ang = (j as f64 + 0.5 * (i % 2) as f64 + 0.23) * std::f64::consts::TAU / around as f64;
        let turn = |b: &AtRestBody<f64>, a: Affine3<f64>| fx::finished("drill", topo::transform_rigid(b, &geom_core::test_support::rigid(&a, tol())).unwrap(), tol());
        let d = turn(&drill, Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), std::f64::consts::FRAC_PI_2));
        let d = turn(&d, Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), ang));
        let d = turn(&d, Affine3::translation(Vec3::new(0.0, 0.0, 0.5 * (i as f64 + 1.0))));
        body = match topo::subtract(&body, &d, tol()) { Ok(topo::BooleanResult::Body(c)) => c.body, o => panic!("{o:?}") };
    } }
    body
}
fn time<T: topo::AtRestPolicy + geom_core::CertifiedBounds + topo::props::CertifiedPolicy>(name: &str, body: &Body<T>) {
    let (mut faces, mut curved, mut loops) = (0, 0, 0);
    for (_, f) in body.faces() { faces += 1; if !matches!(body.get_surface(f.surface), Ok(geom::Surface::Plane{..})) { curved += 1; loops += 1 + f.rings.len(); } }
    let ok = topo::validate_geometric(body, tol()).is_ok();
    let n: usize = std::env::var("REPS").ok().and_then(|x| x.parse().ok()).unwrap_or(15);
    let mut t: Vec<f64> = (0..n).map(|_| { let s = Instant::now(); let _ = std::hint::black_box(topo::validate_geometric(body, tol())); s.elapsed().as_secs_f64() * 1e3 }).collect();
    t.sort_by(f64::total_cmp);
    println!("T|{name}|{faces} faces, {curved} curved, {loops} loops|{ok}|{:.3}|{:.3}", t[0], t[n / 2]);
}
fn main() {
    let t = tol();
    if std::env::var("ONLY").is_ok() { let (_, b, _) = screws!(f64); return time("m6 12 turns", &b); }
    let v = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    time("block bored", &fx::bored_block_of_arcs(4, 2.0, 1.0, 0.5, t));
    time("rod with flat", &fx::rod_with_flat(t));
    time("spool", &fx::spool(Revolution::Full, t));
    time("lantern", &fx::lantern(t));
    time("domed cavity", &fx::domed_cavity(t));
    time("slot on a post", &fx::slot_on_a_post(t));
    time("turned ring", &fx::revolved_about_y_at(vec![v(1.0, 0.0), v(2.0, 0.0), v(1.5, 1.0)], Revolution::Full, t));
    time("loft prism", &fx::loft_prism(t));
    time("lofted cylinder", &fx::lofted_cylinder(2.0, t));
    time("swept elbow", &fx::swept_elbow(t));
    time("slanted hole", &fx::slanted_hole::SlantedHole::crossing(35.0, 0.004, (0.3, 0.7)).body(t));
    let (a, b, c) = screws!(f64);
    time("m6 2 turns", &a); time("m6 12 turns", &b); time("spring 6 turns", &c);
    for (n, k) in [("f64", 0), ("Interval", 1)] {
        let mut t: Vec<f64> = (0..5).map(|_| { let s = Instant::now(); if k == 0 { let _ = std::hint::black_box(screws!(f64)); } else { let _ = std::hint::black_box(screws!(Interval)); } s.elapsed().as_secs_f64() * 1e3 }).collect();
        t.sort_by(f64::total_cmp);
        println!("T|screws built ({n})|three bodies, first readings|true|{:.3}|{:.3}", t[0], t[2]);
    }
    let (a, b, c) = screws!(Interval);
    time("m6 2 turns (Interval)", &a); time("m6 12 turns (Interval)", &b); time("spring 6 turns (Interval)", &c);
    time("rod with flat (Interval)", &fx::rod_d_profile_at::<Interval>(t));
    let s = Instant::now();
    let p = perforated(2, 6); time("perforated 12", &p);
    let p = perforated(4, 8); time("perforated 32", &p);
    eprintln!("perforated built and read in {:?}", s.elapsed());
}
