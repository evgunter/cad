//! **A turned prism with a flat bulge keeps its volume.** The unit
//! square prism, one sketch edge bulged by `b`, has a cylinder wall of
//! radius about `1/(4b)` whose strip is one metre wide: a thin strip of a
//! large cylinder, its axis a radius away. A rigid motion preserves
//! volume, so every pose measures what the prism does.
//!
//! The wall is read at the face (`[geom-brep.face-anchored.shape]`): its
//! vector area about the face's anchor and its shape term in the face's
//! own frame, so the axis origin levers no term. Summed about the axis
//! origin, terms of the radius's size cancel down to the wall's and
//! leave their rounding in the volume: it missed by up to 6.0e-11,
//! 1.2e-7 and 7.0e-6 at the bulges below, with no pad. Read at the face,
//! it misses by 2.1e-14, 3.0e-13 and 1.9e-12, within the rounding of the
//! posed record
//! (`work/nearpoint/a-cylinder-wall-reads-its-vector-area-at-the-axis-origins-radial-lever.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, prism};
use topo::transform_rigid;

/// `(b, V)`: the prism's volume by bulge, `1 + R²/2·(θ − sin θ)` with
/// `θ = 4·atan b` and `R = 1/(2·sin(θ/2))`, read at 40 digits (mpmath) for the
/// `f64` values of `b` and rounded to `f64`.
const VOLUME: [(f64, f64); 3] = [
    (1e-3, 1.000_333_333_4),
    (1e-4, 1.000_033_333_333_4),
    (2e-5, 1.000_006_666_666_667_2),
];

/// `(about, angle, moved)`: the turn about `about` through
/// `(0.3, −0.2, 0.5)` and the move after it.
const POSES: [([f64; 3], f64, [f64; 3]); 3] = [
    ([1.0, 2.0, 3.0], 1.3, [0.0, 0.0, 0.0]),
    ([1.0, 2.0, 3.0], 1.3, [600.0, 0.0, 0.0]),
    ([-0.3, 0.7, 0.2], 2.2, [0.0, -350.0, 120.0]),
];

/// What the posed record itself may move the volume by: the motion
/// stores the wall's circle centres a radius `R ≈ 1/(4b)` from the body,
/// each coordinate rounded to its own ulp, which moves the wall against
/// its rulings by about `ε·R` across its unit chord and height. The truth
/// is the unposed prism's, so the bound grants four of those.
fn record_rounding(b: f64) -> f64 {
    4.0 * f64::EPSILON / (4.0 * b)
}

#[test]
fn a_turned_prism_with_a_flat_bulge_reads_its_own_volume() {
    let tol = Tol::witness();
    if tol.eps() < 1e-9 {
        test_utils::vacuity::stood_down(
            "ε below 1e-9",
            "the posed prism's wall, a radius 1/(4b) off its body, rounds past ε and its extrusion is refused",
        );
        return;
    }
    let mut wrong = Vec::new();
    for (b, truth) in VOLUME {
        let verts = vec![
            (Point2::new(0.0, 0.0), b),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(1.0, 1.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ];
        let body = prism(verts, 1.0, tol);
        for (about, angle, moved) in POSES {
            let pose = format!("bulge {b:e}, turned about {about:?} by {angle}, moved {moved:?}");
            let [x, y, z] = about;
            let [mx, my, mz] = moved;
            let map = Affine3::translation(Vec3::new(mx, my, mz))
                * Affine3::rotation_about_axis(
                    Point3::new(0.3, -0.2, 0.5),
                    Vec3::new(x, y, z),
                    angle,
                );
            let posed = transform_rigid(&body, &geom_core::test_support::rigid(&map, tol)).unwrap();
            let turned = finished("the turned prism", posed, tol);
            let m = topo::mass_properties(&turned, tol, topo::test_support::pinned_resolution(tol))
                .unwrap()
                .enclosure;
            let miss = (m.volume - truth).abs();
            if miss > m.volume_pad + record_rounding(b) {
                wrong.push(format!(
                    "{pose}: the volume {:e} ± {:e} misses {truth:e} by {miss:e}",
                    m.volume, m.volume_pad
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
