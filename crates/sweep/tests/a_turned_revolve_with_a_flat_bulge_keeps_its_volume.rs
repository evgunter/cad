//! **A turned revolve with a flat bulge keeps its volume.** A metre
//! square 700 m from an axis, one side bulged into an arc of a 50 m
//! circle, revolved through a metre of travel: a body a metre across with
//! one torus wall, its centre 700 m off and its tube 50 m. A rigid motion
//! preserves volume, so every pose measures what the revolve does, and
//! Pappus says what that is.
//!
//! The wall is read at the face (`[geom-brep.face-anchored.shape]`), its
//! centre levering no term. Summed about the centre, terms of its
//! distance squared cancelled down to the wall's and left their rounding
//! in the volume: it missed by 2.4e-13 to 1.6e-11 at the poses below,
//! with no pad. Read at the face it misses by at most 8.2e-14
//! (`work/nearpoint/a-torus-face-sums-its-flux-about-the-torus-centre.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::transform_rigid;

/// `(b, V)`: the revolve's volume by bulge, `(1/700)·∬ x dA` over the
/// profile, the square's 700 and the arc's segment at its centroid, read
/// at 50 digits (mpmath) for the `f64` values of `b` and of the angle and
/// rounded to `f64`.
const VOLUME: [(f64, f64); 2] = [
    (5e-3, 1.001_667_867_863_082_4),
    (-5e-3, 0.998_332_136_898_856_4),
];

/// `(about, angle, moved)`: the turn about `about` through the body and
/// the move after it.
const POSES: [([f64; 3], f64, [f64; 3]); 3] = [
    ([1.0, 2.0, 3.0], 0.0, [-700.0, 0.0, 0.0]),
    ([1.0, 2.0, 3.0], 1.3, [-700.0, 0.0, 0.0]),
    ([-0.3, 0.7, 0.2], 2.2, [-300.0, -350.0, 120.0]),
];

/// What the posed record itself may move the volume by: the motion and
/// the revolve store the wall's circle centres up to 750 m from the body,
/// each coordinate rounded to its own ulp, which moves the wall by about
/// that over its square metre. The truth is the unposed revolve's.
const RECORD_ROUNDING: f64 = f64::EPSILON * 750.0;

#[test]
fn a_turned_revolve_with_a_flat_bulge_reads_its_own_volume() {
    let tol = Tol::witness();
    if tol.eps() < 1e-9 {
        test_utils::vacuity::stood_down(
            "ε below 1e-9",
            "the revolve's rims, 700 m from their axis, do not certify within ε and it is refused",
        );
        return;
    }
    let mut wrong = Vec::new();
    for (bulge, truth) in VOLUME {
        let body = revolved_about_y(
            vec![
                (Point2::new(699.5, -0.5), 0.0),
                (Point2::new(700.5, -0.5), bulge),
                (Point2::new(700.5, 0.5), 0.0),
                (Point2::new(699.5, 0.5), 0.0),
            ],
            Revolution::Partial(1.0 / 700.0),
            tol,
        );
        for (about, angle, moved) in POSES {
            let [x, y, z] = about;
            let [mx, my, mz] = moved;
            let map = Affine3::translation(Vec3::new(mx, my, mz))
                * Affine3::rotation_about_axis(
                    Point3::new(700.0, 0.0, 0.0),
                    Vec3::new(x, y, z),
                    angle,
                );
            let posed = transform_rigid(&body, &geom_core::test_support::rigid(&map, tol)).unwrap();
            let turned = finished("the turned revolve", posed, tol);
            let m = topo::mass_properties(&turned, tol, topo::test_support::pinned_resolution(tol))
                .unwrap()
                .enclosure;
            let miss = (m.volume - truth).abs();
            if miss > m.volume_pad + RECORD_ROUNDING {
                wrong.push(format!(
                    "bulge {bulge:e}, turned about {about:?} by {angle}, moved {moved:?}: the \
                     volume {:e} ± {:e} misses {truth:e} by {miss:e}",
                    m.volume, m.volume_pad
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
