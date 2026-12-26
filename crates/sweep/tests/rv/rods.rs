//! Review probe (PR 10761): what a long rod and spring cost to build, by turns.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, dead_code, unused_imports)]
use core::f64::consts::{PI, TAU};
use geom_core::{Decide, Point2, Tol, Vec2, Vec3, Point3, Band};
use profile::{ConstructedProfile, PlanarChain, SketchPlane, Start, ValidatedProfile, start};
use sweep::{RevolveAxis, ScrewSection, ScrewSweepError, ScrewSwept, screw_sweep};
const R: f64 = 3.0e-3;
const P: f64 = 1.0e-3;
const DEPTH: f64 = 0.541_265_877e-3;
fn tol() -> Tol {
    Tol::witness()
}

fn p2<T: Decide>(x: f64, y: f64) -> Point2<T> {
    Point2::new(T::from_f64(x), T::from_f64(y))
}

/// The sketch's own `y` axis through `(x, 0)`.
fn axis<T: Decide>(x: f64) -> RevolveAxis<T> {
    RevolveAxis {
        origin: p2(x, 0.0),
        dir: Vec2::new(T::zero(), T::one()),
    }
}

fn outline<T: Decide>(at: &[(f64, f64)]) -> PlanarChain<T> {
    let mut path = start(p2(at[0].0, at[0].1))
        .line_to(p2(at[1].0, at[1].1), tol())
        .unwrap();
    for &(x, y) in &at[2..] {
        path = path.line_to(p2(x, y), tol()).unwrap();
    }
    path.end(tol()).unwrap().chain
}

/// One climb of an M6 x 1 thread, its crest starting `slide` up the axis.
fn m6<T: Decide>(slide: f64) -> PlanarChain<T> {
    let at = |r: f64, h: f64| (r, slide + h * P);
    outline(&[
        at(R, 0.0),
        at(R, 0.125),
        at(R - DEPTH, 0.4375),
        at(R - DEPTH, 0.6875),
        at(R, 1.0),
    ])
}

/// The volume of one climb of it, by Pappus.
fn m6_climb() -> f64 {
    let low = R - DEPTH;
    let flank = PI * 0.3125 * (R * R + R * low + low * low) / 3.0;
    P * (PI * (0.125 * R * R + 0.25 * low * low) + 2.0 * flank)
}

fn polygon<T: Decide + geom::StoresFoot>(
    at: &[(f64, f64)],
    plane: SketchPlane<T>,
) -> ValidatedProfile<T> {
    let mut path = start(p2(at[0].0, at[0].1))
        .line_to(p2(at[1].0, at[1].1), tol())
        .unwrap();
    for &(x, y) in &at[2..] {
        path = path.line_to(p2(x, y), tol()).unwrap();
    }
    ConstructedProfile::new(plane, vec![path.line_to(Start, tol()).unwrap().into()])
        .validate(tol())
        .unwrap()
}

/// A rectangle about `(x, 0)`.
fn box_at<T: Decide + geom::StoresFoot>(
    x: f64,
    (w, h): (f64, f64),
    plane: SketchPlane<T>,
) -> ValidatedProfile<T> {
    let (a, b) = (0.5 * w, 0.5 * h);
    polygon(&[(x - a, -b), (x + a, -b), (x + a, b), (x - a, b)], plane)
}

fn rod<T: Decide + topo::AtRestPolicy>(
    slide: f64,
    climb: f64,
    turns: f64,
) -> Result<ScrewSwept<T>, ScrewSweepError> {
    let chain = m6(slide);
    let section = ScrewSection::Around {
        outline: &chain,
        plane: SketchPlane::zx(),
        axis: axis(0.0),
    };
    screw_sweep(section, T::from_f64(climb), T::from_f64(turns), tol())
}

/// Square wire of a millimetre at five from the axis, two climbed a turn.
fn spring<T: Decide + topo::AtRestPolicy>(turns: f64) -> Result<ScrewSwept<T>, ScrewSweepError> {
    let wire = box_at(5.0e-3, (P, P), SketchPlane::zx());
    let section = ScrewSection::Beside {
        profile: &wire,
        axis: axis(0.0),
    };
    screw_sweep(section, T::from_f64(2.0e-3), T::from_f64(turns), tol())
}

#[test]
fn cost() {
    let which = std::env::var("RV_TURNS").unwrap_or("5,10,20,40".into());
    for t in which.split(',') {
        let turns: f64 = t.parse().unwrap();
        for what in ["rod", "spring"] {
            let from = std::time::Instant::now();
            let made = if what == "rod" { rod::<f64>(0.0, P, turns) } else { spring::<f64>(turns) };
            let built = from.elapsed().as_secs_f64();
            let from = std::time::Instant::now();
            let sides = made.as_ref().ok().map(|m| {
                let faces = topo::SolidFaces::of(&m.body, m.body.solids().next().unwrap().0).unwrap();
                let band = Band::linear(tol()).unwrap();
                let c = if what == "rod" { P } else { 2.0 * P };
                (0..12).map(|k| {
                    let a = 0.5 * k as f64;
                    let r = [1e-3, 2.0e-3, 5.0e-3, 2.72e-3][k % 4];
                    let q = Point3::new(c * turns * (0.1 + 0.065 * k as f64), -r * a.sin(), r * a.cos());
                    match topo::point_in_solid_faces(&faces, q, band, tol()) { Ok(topo::SolidContainment::In) => 'I', Ok(topo::SolidContainment::Out) => 'O', Ok(_) => 'B', Err(_) => '?' }
                }).collect::<String>()
            });
            println!("BUILD eps {:e} {what} {turns} turns: {built:.3} s, {}; 12 points {:.3} s {sides:?}", tol().eps(), made.as_ref().err().map_or("built".into(), |e| format!("{e}")), from.elapsed().as_secs_f64());
        }
    }
}
