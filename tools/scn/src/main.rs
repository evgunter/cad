//! Kernel scenarios, run without criterion and without the `pncad` façade
//! (which would pull in `editor-core`, a ten-minute build). The four rows
//! are `benches/benches/kernel.rs`'s own, copied: keep them in step.
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec2};
use profile::{ClosedLoop, ConstructedLoop, ConstructedProfile, Open, SketchPlane, Start, ValidatedProfile};
use std::hint::black_box;
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{Body, union, validate_geometric};
fn p2(x: f64, y: f64) -> Point2<f64> { Point2::new(x, y) }
fn p3<T: Into<f64>>(x: T, y: T, z: T) -> Point3<f64> { Point3::new(x.into(), y.into(), z.into()) }
fn v2(x: f64, y: f64) -> Vec2<f64> { Vec2::new(x, y) }
fn real(x: f64) -> f64 { x }
fn validated(p: SketchPlane<f64>, l: Vec<ConstructedLoop<f64>>, t: Tol) -> Result<ValidatedProfile<f64>, profile::ProfileError> {
    ConstructedProfile::new(p, l).validate(t)
}
fn rect(x: (f64, f64), y: (f64, f64)) -> ClosedLoop<f64> {
    Open.at(p2(x.0, y.0))
        .line_to(p2(x.1, y.0), Tol::witness())
        .and_then(|t| t.line_to(p2(x.1, y.1), Tol::witness()))
        .and_then(|t| t.line_to(p2(x.0, y.1), Tol::witness()))
        .and_then(|t| t.line_to(Start, Tol::witness()))
        .expect("the rectangle authors")
}

/// The washer: rectangle [1,2]x[0,1] revolved fully — genus 1, slit
/// annuli and full-2π cylinder walls. The tessellation suite's own
/// standard body, so the row is comparable with what that suite reports.
fn washer() -> topo::AtRestBody<f64> {
    let profile = validated(
        SketchPlane::<f64>::xy(),
        vec![rect((1.0, 2.0), (0.0, 1.0)).into()],
        Tol::witness(),
    )
    .expect("the washer profile validates");
    revolve(
        &profile,
        RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: v2(0.0, 1.0),
        },
        Revolution::Full,
        Tol::witness(),
    )
    .expect("the washer revolves")
    .body
}

/// An axis-aligned box [x0,x1]x[y0,y1]x[z0,z1], built by extrusion.
fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, z.0)));
    let profile = validated(plane, vec![rect(x, y).into()], Tol::witness())
        .expect("the slab profile validates");
    extrude(
        &profile,
        Extrusion::Distance {
            depth: real(z.1 - z.0),
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the slab extrudes")
    .body
    .into_body()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: usize = a[2].parse().unwrap();
    let t0;
    match a[1].as_str() {
        "validate" => { let b = washer(); t0 = std::time::Instant::now();
            for _ in 0..n { run_validate(&b); } }
        "extrude" => { t0 = std::time::Instant::now();
            for _ in 0..n { black_box(slab((0.0, 3.0), (0.0, 2.0), (0.0, 1.0))); } }
        "union" => {
            let fin = |b| topo::finish(topo::Built::of(b), Tol::witness()).expect("finished");
            let base = fin(slab((0.0, 3.0), (0.0, 2.0), (0.0, 1.0)));
            let post = fin(slab((0.5, 1.5), (0.5, 1.5), (0.5, 2.0)));
            t0 = std::time::Instant::now();
            for _ in 0..n { run_union(&base, &post); } }
        "revolve" => { t0 = std::time::Instant::now(); for _ in 0..n { black_box(washer()); } }
        _ => panic!(),
    }
    println!("{} n={} {:.1} us/iter", a[1], n, t0.elapsed().as_secs_f64() * 1e6 / n as f64);
}
#[inline(never)]
fn run_validate(b: &topo::AtRestBody<f64>) { validate_geometric(black_box(b), Tol::witness()).expect("ok"); }
#[inline(never)]
fn run_union(a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>) { black_box(union(black_box(a), black_box(b), Tol::witness()).expect("union")); }
