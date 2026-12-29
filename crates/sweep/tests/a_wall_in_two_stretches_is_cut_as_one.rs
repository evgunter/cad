//! **Two faces far apart on one cylinder take one section**
//! (`[one-way.region]`): a rod with a groove round its middle keeps two short
//! stretches of one wall. A plane that leans off the axis by about the band
//! runs within it along the rulings of each stretch, and over the length of
//! the rod the lean shows. No curve that the kernel holds is the section of
//! both, so the split refuses, and says which of two things stopped it.
//!
//! The rows hold that the choice is one and shared. That it is read over the
//! hull of the faces is held in topo (`chord_join`,
//! `the_faces_of_a_wall_take_its_one_section`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::SectionPoseRead;
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use topo::{AtRestBody, Body, JoinError, SplitError};

/// The rod's half length, its unit radius's stretch at each end, and the
/// radius of its groove.
const HALF: f64 = 20.0;
const KEPT: f64 = 0.5;
const NECK: f64 = 0.5;

/// Where the plane crosses the rod's middle: past the groove's wall, so it
/// cuts the two stretches alone.
const OFF: f64 = 0.7;

fn rod(radius: f64, half: f64, tol: Tol) -> AtRestBody<f64> {
    let rim = [radius, -radius].map(|x| (Point2::new(x, 0.0), 1.0));
    let rod: Body<f64> = sweep::test_support::prism(rim.to_vec(), 2.0 * half, tol);
    let down = Affine3::translation(Vec3::new(0.0, 0.0, -half));
    let rod = topo::transform_rigid(&rod, &geom_core::test_support::rigid(&down, tol)).unwrap();
    topo::finish(topo::Built::of(rod), tol).unwrap()
}

fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> AtRestBody<f64> {
    let cut = topo::subtract(a, b, tol).unwrap();
    cut.body().unwrap().body.clone()
}

/// The volume of `body`, which the split finished, so it is valid.
fn volume(body: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let read = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol));
    let read = read.unwrap().enclosure;
    (read.volume, read.volume_pad)
}

#[test]
fn a_plane_that_leans_by_the_band_off_two_far_stretches_is_refused_at_the_section() {
    let tol = Tol::witness();
    let washer = less(&rod(2.0, HALF - KEPT, tol), &rod(NECK, HALF, tol), tol);
    let grooved = less(&rod(1.0, HALF, tol), &washer, tol);
    // A stretch's part past the plane is a circular segment as long as it is;
    // the lean moves the plane by under `HALF` times it there.
    let past = 2.0 * KEPT * (OFF.acos() - OFF * (1.0 - OFF * OFF).sqrt());
    let turned = core::f64::consts::PI;
    let whole = turned * (2.0 * KEPT + NECK * NECK * 2.0 * (HALF - KEPT));
    let band = Band::linear(tol).unwrap();
    let split = |lean: f64| {
        let normal = Vec3::new(1.0, 0.0, lean);
        let at = Point3::new(OFF, 0.0, 0.0);
        let plane = topo::test_support::split_plane(at, normal / normal.norm(), tol);
        topo::splitting::split(&grooved, &plane, tol)
    };
    // In band over the rod: whether the plane leans off the wall is open.
    for lean in [0.0625, 0.125] {
        let refused = split(lean * band.zero()).err();
        assert!(
            matches!(&refused, Some(SplitError::Join(JoinError::Escalated { diag, .. }))
                if diag.predicate == SectionPoseRead::PlaneCylinderParallel.erased()),
            "lean {lean} zeros: {refused:?}"
        );
    }
    // Definite over the rod: an ellipse whose own rounding is past the band,
    // or, at a wide band, one that is not, whose split is the right one.
    for lean in [0.3, 0.5, 1.0] {
        let lean = lean * band.zero();
        match split(lean) {
            Err(SplitError::Join(JoinError::SectionUnresolved { .. })) => {}
            Ok(parts) if tol.eps() > 1e-9 => {
                for (side, truth) in [(&parts.above, past), (&parts.below, whole - past)] {
                    let (read, pad) = volume(side.body().unwrap(), tol);
                    // The chord is at most two wide, and each stretch `KEPT` long.
                    let moved = 4.0 * KEPT * HALF * lean;
                    assert!(
                        (read - truth).abs() <= pad + moved + 1e-12 * whole,
                        "lean {lean:e}: {read} ± {pad:e}, not {truth}"
                    );
                }
            }
            other => panic!("lean {lean:e}: {:?}", other.err()),
        }
    }
}
