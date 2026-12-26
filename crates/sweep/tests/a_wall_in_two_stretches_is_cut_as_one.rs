//! **Two faces far apart on one cylinder are cut by one plane, each by what
//! it reads over its own reach**: a rod with a groove round its middle keeps
//! two short stretches of one wall. A plane that leans off the axis by about
//! the band runs along the rulings of each stretch, though over the length of
//! the rod the lean is plain. So each stretch is cut straight. Red where one
//! reading over both stretches says what each is cut in: the section is then
//! an ellipse some `1/ε` long, or undecided.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use topo::{AtRestBody, Body};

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
fn a_plane_that_leans_by_the_band_cuts_two_far_stretches_along_their_rulings() {
    let tol = Tol::witness();
    let washer = less(&rod(2.0, HALF - KEPT, tol), &rod(NECK, HALF, tol), tol);
    let grooved = less(&rod(1.0, HALF, tol), &washer, tol);
    // A stretch's part past the plane is a circular segment as long as it is;
    // the lean moves the plane by under `HALF` times it there.
    let past = 2.0 * KEPT * (OFF.acos() - OFF * (1.0 - OFF * OFF).sqrt());
    let turned = core::f64::consts::PI;
    let whole = turned * (2.0 * KEPT + NECK * NECK * 2.0 * (HALF - KEPT));
    let zero = Band::linear(tol).unwrap().zero();
    for lean in [0.0625, 0.125, 0.25, 0.5, 1.0] {
        let lean = lean * zero;
        let normal = Vec3::new(1.0, 0.0, lean);
        let normal = normal / normal.norm();
        let plane = topo::test_support::split_plane(Point3::new(OFF, 0.0, 0.0), normal, tol);
        let parts = topo::splitting::split(&grooved, &plane, tol)
            .unwrap_or_else(|refused| panic!("lean {lean:e}: {refused:?}"));
        let sides = [(&parts.above, past), (&parts.below, whole - past)];
        for (side, truth) in sides {
            let (read, pad) = volume(side.body().unwrap(), tol);
            // The chord is at most two wide, and each stretch `KEPT` long.
            let moved = 4.0 * KEPT * HALF * lean;
            assert!(
                (read - truth).abs() <= pad + moved + 1e-12 * whole,
                "lean {lean:e}: {read} ± {pad:e}, not {truth}"
            );
        }
    }
}
