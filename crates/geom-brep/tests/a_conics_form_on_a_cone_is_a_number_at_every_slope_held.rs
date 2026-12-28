//! **A conic's form on a cone is a number at every slope the mint holds**
//! ([`geom_brep::implicit::conic_cone_form`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{ConeSlope, Frame};
use geom_brep::implicit::conic_cone_form;
use geom_core::{Point3, Vec3};

/// **A conic's form on a cone is a number at every slope the mint
/// holds**, for a circle of radius 2 a few metres from the apex.
///
/// The form is `(cos²α·|⊥q|² − sin²α·(q·â)²)/R`, so it is no more than the
/// conic's reach `R` from the apex, however flat the cone or thin the
/// needle. Mutant: `|⊥q|² − k²(q·â)²` with no `cos²α` over it.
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
    for k in [1e-300, 1e-150, 1.0, 1e9, 4e15] {
        let form = conic_cone_form(&circle, frame.axis_line(), ConeSlope::fixture(k));
        let sup = form.f.sup();
        let reach = form.per;
        if sup.is_nan() || sup > reach * (1.0 + 1e-12) {
            wrong.push(format!("k = {k:e}: the form's bound reads {sup:e}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
