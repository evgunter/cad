//! Rows for the interior-loop guard's first stage where it is read of a
//! wall's own chart: the sides a loop may cross. The stage's families are
//! `geom_brep`'s (`pair_section::spline_implicit::faces`).

#![allow(clippy::expect_used)]

use super::super::section_cert::search_kit::band;
use super::super::section_cert::section_cert_spline_rows::tube;
use super::*;
use geom::Surface;

/// **A loop across a seam is not cleared by crossing it.** The level plane
/// cuts the tube in one curve from one `u` side of its chart to the other,
/// inside the plane's face. Where the tube closes on itself that curve is a
/// loop inside both faces, and the stage says nothing; where it stops short
/// the two sides are the wall's boundary, and it clears. Red with the sides
/// not asked: the closed tube clears.
#[test]
fn a_loop_across_a_seam_is_not_cleared() {
    let frame = geom::Frame::new(
        geom_core::Point3::new(0.0, 0.0, 0.5),
        geom_core::Vec3::new(0.0, 0.0, 1.0),
        geom_core::Vec3::new(1.0, 0.0, 0.0),
    );
    let level = Surface::Plane { frame };
    for closed in [true, false] {
        for wide in [true, false] {
            // The face holds the curve, or stands clear of the tube.
            let x = if wide { (-2.0, 2.0) } else { (3.0, 4.0) };
            let face = FaceEnds::Plane([x, (-2.0, 2.0)]);
            for swapped in [false, true] {
                let (a, b) = (level.clone(), tube(closed));
                let pose = if swapped {
                    SplineImplicitPose::of(&b, &a)
                } else {
                    SplineImplicitPose::of(&a, &b)
                };
                assert_eq!(
                    loop_free(&pose.expect("a spline against a plane"), &face, band()),
                    !(closed && wide),
                    "closed {closed}, the curve in the face {wide}, swapped {swapped}"
                );
            }
        }
    }
}
