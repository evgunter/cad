//! **A point just off a thin ring reads outside it**, whichever way the ring
//! leans against the ray that reads it. A ray within a few ε of square to the
//! ring's axis enters the tube just past the point, so a crossing placed a few
//! tens of ε off reads the point as inside.

#![allow(clippy::unwrap_used)]

use crate::revolve_common::{axis_y, validated};
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::{Revolution, revolve};
use test_utils::fuzz::Rng;
use topo::SolidContainment;

/// A ring of radii `1.5 m` and `1.5 / 300 m` about `+y`, and points 12 to 60 ε
/// off its outer side and as far inside it. Red where a root is the quartic's
/// own.
#[test]
fn a_point_beside_a_thin_ring_reads_outside_it() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let (major, minor) = (1.5, 1.5 / 300.0);
    let profile = validated(vec![bulge_loop(vec![
        (Point2::new(major, -minor), 1.0),
        (Point2::new(major, minor), 1.0),
    ])]);
    let ring = revolve(&profile, axis_y(), Revolution::Full, tol)
        .unwrap()
        .body
        .into_body();
    let mut rng = Rng::from_seed(5);
    let (mut read, mut wrong) = (0, Vec::new());
    for _ in 0..20 {
        let lean = tol.eps() * rng.range(-40.0, 40.0);
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), lean);
        let leant =
            topo::transform_rigid(&ring, &geom_core::test_support::rigid(&turn, tol)).unwrap();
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
    println!("{read} read, {} wrong", wrong.len());
    assert!(wrong.is_empty(), "{} of {read}: {wrong:?}", wrong.len());
}
