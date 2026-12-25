//! **Review probe for PR 10890 (a cone stores its slope)**: a conic's
//! form on a cone whose slope is near the mint's ceiling. Red at the
//! reviewed head (`fa3cb5ad84`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{ConeSlope, Frame};
use geom_brep::implicit::conic_cone_form;
use geom_core::{Point3, Vec3};

/// **A conic's form on a cone is a number at every slope the mint
/// holds**, for a circle of radius 2 a few metres from the apex.
///
/// RED at the reviewed head at `k = 6e153`, under the ceiling `2^511 ≈
/// 6.7e153`: the form is read as `|⊥q|² − k²(q·â)²` before it is divided
/// by `1 + k²`, and `k²·h²` leaves the finite numbers where `k²` alone
/// does not, so the form's bound reads NaN. Read as
/// `cos²α·|⊥q|² − sin²α·(q·â)²` it is bounded at every slope.
#[test]
fn a_conics_form_on_a_cone_is_a_number_at_every_slope_held() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let circle = geom::Circle::new(
        Frame::new(
            Point3::new(0.5, 0.25, 3.0),
            Vec3::new(0.1, 0.2, 1.0),
            Vec3::unit_x(),
        ),
        geom_core::Size::fixture(2.0),
    );
    let mut wrong = Vec::new();
    for k in [1e-150, 1.0, 1e9, 1.6e16, 1e100, 1e152, 6e153] {
        let form = conic_cone_form(&circle, frame.axis_line(), ConeSlope::fixture(k));
        let sup = form.f.sup();
        if !sup.is_finite() {
            wrong.push(format!("k = {k:e}: the form's bound reads {sup:e}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
