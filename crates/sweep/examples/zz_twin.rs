// **A point near a thin ring reads on its own side of it**, whichever way the
// ring leans against the ray that reads it. A ray within a few ε of square to
// the ring's axis meets it where the distance to it turns slowly against the
// ring's size, so a crossing placed a few tens of ε off reads a point beside
// the ring as inside, or two rings' walls in the wrong order.

#![allow(clippy::unwrap_used)]

fn void_evidence(c:&Body<f64>)->topo::VoidEvidence{topo::VoidEvidence{shells:c.shells().map(|(k,_)|(k,topo::VoidContainment::Carried{sign:geom_core::Sign::Positive})).collect()}}
#[path = "../tests/revolve_common/mod.rs"]
mod revolve_common;
use revolve_common::{axis_y, validated};
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::brick;
use sweep::{Revolution, revolve};
use test_utils::fuzz::Rng;
use topo::{Body, SolidContainment};

/// A ring of radii `(major, minor)` about `+y` at the origin.
fn ring((major, minor): (f64, f64), tol: Tol) -> Body<f64> {
    let profile = validated(vec![bulge_loop(vec![
        (Point2::new(major, -minor), 1.0),
        (Point2::new(major, minor), 1.0),
    ])]);
    revolve(&profile, axis_y(), Revolution::Full, tol)
        .unwrap()
        .body
        .into_body()
}

/// `body` placed by `place`.
fn placed(body: &Body<f64>, place: &Affine3<f64>, tol: Tol) -> Body<f64> {
    topo::transform_rigid(body, &geom_core::test_support::rigid(place, tol)).unwrap()
}

/// A ring of radii `1.5 m` and `1.5 / 300 m` about `+y`, and points 12 to 60 ε
/// off its outer side and as far inside it. Red at ε = 1e-9 and
/// finer where a root is the quartic's own.
fn a_point_beside_a_thin_ring_reads_outside_it() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (major, minor) = (1.5, 1.5 / 300.0);
    let ring = ring((major, minor), tol);
    let mut rng = Rng::from_seed(5);
    let (mut read, mut wrong) = (0, Vec::new());
    for _ in 0..20 {
        let lean = tol.eps() * rng.range(-40.0, 40.0);
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), lean);
        let leant = placed(&ring, &turn, tol);
        for _ in 0..15 {
            let (round, section) = (rng.range(0.0, core::f64::consts::TAU), rng.range(-1.2, 1.2));
            let out = Vec3::new(round.cos(), 0.0, round.sin());
            for side in [1.0, -1.0] {
                let gap = side * tol.eps() * rng.range(12.0, 60.0);
                let off = out * section.cos() + Vec3::unit_y() * section.sin();
                let q = turn.transform_point(Point3::origin() + out * major + off * (minor + gap));
                let want = if side > 0.0 {
                    SolidContainment::Out
                } else {
                    SolidContainment::In
                };
                if let Ok(got) = topo::point_in_solid(&leant, q, band, tol) {
                    read += 1;
                    if got != want {
                        wrong.push((lean / tol.eps(), gap / tol.eps(), q, got));
                    }
                }
            }
        }
    }
    assert!(read > 500, "{read} read");
    println!("{read} read {} wrong", wrong.len());
}

/// **A point deep in a ring-shaped cavity is out of the material where the
/// cavity's twin stands beside it**: two cavities of one block, 12 to 60 ε
/// clear of each other where they face, up the side of each tube, and points in the first
/// whose ray leaves it there and enters the second. Each wall is a ring's, so
/// their order along the ray rests on both places. Red at ε = 1e-9 and finer
/// where a root is the quartic's own.
fn a_point_in_a_ring_cavity_beside_its_twin_is_out_of_the_material() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (major, minor) = (1.5, 1.5 / std::env::var("ZR").unwrap().parse::<f64>().unwrap());
    let near = 30.0 * tol.eps();
    let block: Body<f64> = brick((-2.0, 5.0), (-1.0, 1.0), (-2.0, 2.0), tol);
    let solids: Vec<_> = block.solids().map(|(key, _)| key).collect();
    let ring = ring((major, minor), tol);
    let mut rng = Rng::from_seed(5);
    let (mut read, mut wrong) = (0, Vec::new());
    for _ in 0..50 {
        let gap = tol.eps() * rng.range(12.0, 60.0);
        let mut body = block.clone();
        // Where round the first tube the second faces it.
        let (sin, cos) =
            (rng.range(0.3, 1.1) * if rng.unit() < 0.5 { 1.0 } else { -1.0 }).sin_cos();
        let beside = Vec3::new(
            2.0 * major + (2.0 * minor + gap) * cos,
            (2.0 * minor + gap) * sin,
            0.0,
        );
        // The pair leans as one, so the gap is what was drawn.
        let lean = tol.eps() * rng.range(-40.0, 40.0);
        let lean = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), lean);
        for along in [Vec3::zero(), beside] {
            let place = lean * Affine3::translation(along);
            let cavity = placed(&ring, &place, tol);
            let evidence = void_evidence(&cavity);
            topo::insert_voids(&mut body, &solids, cavity, &evidence).unwrap();
        }
        for _ in 0..8 {
            let deep = minor * cos * rng.range(0.05, 1.9);
            let (up, aside) = (near * rng.range(-1.0, 1.0), near * rng.range(-1.0, 1.0));
            let q = Point3::new(major + minor * cos - deep, minor * sin + up, aside);
            let q = lean.transform_point(q);
            if let Ok(got) = topo::point_in_solid(&body, q, band, tol) {
                read += 1;
                if got != SolidContainment::Out {
                    wrong.push((gap / tol.eps(), q, got));
                }
            }
        }
    }
    assert!(read > 1, "{read} read");
    println!("{read} read {} wrong", wrong.len());
}

fn main(){ let s=std::time::Instant::now(); a_point_in_a_ring_cavity_beside_its_twin_is_out_of_the_material(); println!("{:?}", s.elapsed()); }
