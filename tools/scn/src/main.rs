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
            slide: geom_core::Vec2::new(0.0, 0.0),
        },
        Tol::witness(),
    )
    .expect("the slab extrudes")
    .body
    .into_body()
}

/// A pin of radius 2 through z in [-1, 4].
fn pin(x: f64, y: f64) -> topo::AtRestBody<f64> {
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3(0.0, 0.0, -1.0)));
    let circle = profile::circle(p2(x, y), 2.0, Tol::witness()).expect("a positive radius").into();
    let profile = validated(plane, vec![circle], Tol::witness()).expect("the pin profile validates");
    extrude(&profile, Extrusion::Distance { depth: real(5.0), side: ExtrudeSide::Along, slide: geom_core::Vec2::new(0.0, 0.0) }, Tol::witness())
        .expect("the pin extrudes").body
}

fn pin_at(i: usize) -> topo::AtRestBody<f64> {
    pin(10.0 + 9.0 * (i % 11) as f64, 10.0 + 9.0 * (i / 11) as f64)
}

/// The 110 x 110 x 3 plate with its first `n` holes as loops of one profile.
fn plate(n: usize) -> topo::AtRestBody<f64> {
    let mut loops = vec![rect((0.0, 110.0), (0.0, 110.0)).into()];
    for i in 0..n {
        let c = p2(10.0 + 9.0 * (i % 11) as f64, 10.0 + 9.0 * (i / 11) as f64);
        loops.push(profile::circle(c, 2.0, Tol::witness()).expect("a positive radius").into());
    }
    let profile = validated(SketchPlane::<f64>::xy(), loops, Tol::witness()).expect("the plate validates");
    extrude(&profile, Extrusion::Distance { depth: real(3.0), side: ExtrudeSide::Along, slide: geom_core::Vec2::new(0.0, 0.0) }, Tol::witness())
        .expect("the plate extrudes").body
}
/// The tour's `hollowring` outer wall: `benches/kernel.rs`'s torus.
fn torus() -> topo::AtRestBody<f64> {
    let circle = profile::circle(p2(0.30, 0.0), 0.07, Tol::witness()).expect("a positive radius").into();
    let profile = validated(SketchPlane::<f64>::xy(), vec![circle], Tol::witness()).expect("the profile validates");
    revolve(&profile, RevolveAxis { origin: p2(0.0, 0.0), dir: v2(0.0, 1.0) }, Revolution::Full, Tol::witness())
        .expect("the torus revolves").body
}
/// Meshes `b` `n` times and prints the triangle count once: a row that got
/// slower by drawing more is another question than one that got slower.
fn meshes(b: &topo::AtRestBody<f64>, delta: f64, n: usize) -> std::time::Instant {
    let t0 = std::time::Instant::now();
    for i in 0..n {
        let m = run_mesh(b, delta);
        if i == 0 { eprintln!("{} triangles", m.patches.iter().map(|p| p.triangles.len()).sum::<usize>()); }
    }
    t0
}
#[inline(never)]
fn run_mesh(b: &topo::AtRestBody<f64>, delta: f64) -> mesh::Mesh { mesh::tessellate(black_box(b), delta, Tol::witness()).expect("meshes") }
#[inline(never)]
fn run_cut(a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>) { black_box(topo::subtract(black_box(a), black_box(b), Tol::witness()).expect("the hole cuts")); }

/// The tracker's witness (PERF, `a-chain-of-cuts-re-checks-the-whole-body-at-every-cut`):
/// a 110 x 110 x 3 plate and `n` holes of radius 2 on a grid of ten, ten apart.
fn holes(n: usize) {
    let fin = |b| topo::finish(topo::Built::of(b), Tol::witness()).expect("finished");
    let mut body = fin(slab((0.0, 110.0), (0.0, 110.0), (0.0, 3.0)));
    for i in 0..n {
        let t = std::time::Instant::now();
        let tool = pin(10.0 + 10.0 * (i % 10) as f64, 10.0 + 10.0 * (i / 10) as f64);
        body = match topo::subtract(&body, &tool, Tol::witness()).expect("the hole cuts") {
            topo::BooleanResult::Body(b) => b.body,
            topo::BooleanResult::Empty => panic!("a plate is left"),
        };
        if (i + 1) % 10 == 0 { eprintln!("hole {} {:.1} ms", i + 1, t.elapsed().as_secs_f64() * 1e3); }
    }
    black_box(body);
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
        "mesh-washer" => { let b = washer(); t0 = meshes(&b, 1e-4, n); }
        "mesh-torus" => { let b = torus(); t0 = meshes(&b, 1e-3, n); }
        "mesh-plate" => { let b = plate(49); t0 = meshes(&b, 1e-2, n); }
        "revolve" => { t0 = std::time::Instant::now(); for _ in 0..n { black_box(washer()); } }
        // N holes cut one after another through one plate, the whole chain
        // once: `n` is the number of holes here, not of iterations.
        "holes" => { t0 = std::time::Instant::now(); holes(n); }
        // One more hole cut through a plate that already has `n`: what a
        // chain's step costs at that size, without the steps before it.
        "onecut" => { let (body, tool) = (plate(n), pin_at(n)); t0 = std::time::Instant::now();
            run_cut(&body, &tool); }
        _ => panic!(),
    }
    println!("{} n={} {:.1} us/iter", a[1], n, t0.elapsed().as_secs_f64() * 1e6 / n as f64);
}
#[inline(never)]
fn run_validate(b: &topo::AtRestBody<f64>) { validate_geometric(black_box(b), Tol::witness()).expect("ok"); }
#[inline(never)]
fn run_union(a: &topo::AtRestBody<f64>, b: &topo::AtRestBody<f64>) { black_box(union(black_box(a), black_box(b), Tol::witness()).expect("union")); }
