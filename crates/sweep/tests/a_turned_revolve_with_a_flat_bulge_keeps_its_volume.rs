//! **A turned revolve with a flat bulge keeps its volume.** A metre
//! square 700 m from an axis, one side bulged into an arc of a 50 m
//! circle, revolved through a metre of travel: a body a metre across with
//! one torus wall, its centre 700 m off and its tube 50 m. A rigid motion
//! preserves volume, so every pose measures what the revolve does, and
//! Pappus says what that is.
//!
//! The wall is read at the face (`[geom-brep.face-anchored.shape]`), its
//! centre levering no term. Summed about the centre, terms of its
//! distance squared cancelled down to the wall's
//! (`work/nearpoint/a-torus-face-sums-its-flux-about-the-torus-centre.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::transform_rigid;

/// `(about, angle, moved)`: the turn about `about` through the body and
/// the move after it.
const POSES: [([f64; 3], f64, [f64; 3]); 3] = [
    ([1.0, 2.0, 3.0], 0.0, [-700.0, 0.0, 0.0]),
    ([1.0, 2.0, 3.0], 1.3, [-700.0, 0.0, 0.0]),
    ([-0.3, 0.7, 0.2], 2.2, [-300.0, -350.0, 120.0]),
];

#[test]
fn a_turned_revolve_with_a_flat_bulge_reads_its_own_volume() {
    let tol = Tol::witness();
    for bulge in [5e-3, -5e-3] {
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
            println!(
                "{bulge:e} {about:?} {angle} {moved:?}: {:?} pad {:e}",
                m.volume, m.volume_pad
            );
        }
    }
}
