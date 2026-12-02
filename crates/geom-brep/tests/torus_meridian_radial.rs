//! **A torus meridian centred on the torus axis has no radial**, and
//! every torus consumer refuses it under the decision that finds that
//! out, `props_meridian_radial`.
//!
//! The sheet's major radius sits inside the zero band (a spindle
//! sheet's: a torus holds a ring, `geom::RingTorus`), so a meridian
//! centred on (or a tenth of the zero band off) the axis passes
//! `props_meridian_fit`; what is left to say no is the anchor
//! meridian's chart frame, whose radial decides to zero length. The
//! exact-zero row reaches the orientation classify with a poisoned
//! tangent unless the radial is decided first; the off-axis row has a
//! radial the band calls zero, which a bare normalize turns into a
//! definite direction.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use core::f64::consts::FRAC_PI_2;
use geom::{Curve3, Surface};
use geom_brep::props::boundary_material_sign;
use geom_brep::{LoopEdge, PropsError, curved_face, require_iso_rectangle};
use geom_core::{Point3, Vec3};

/// A torus about `z` with major radius `off` and minor radius 1, and a
/// one-edge loop on its meridian in the `xz` plane centred at
/// `(off, 0, 0)` — on the major circle, so the meridian fits.
fn fixture(off: f64) -> (Surface<f64>, Vec<LoopEdge<f64>>) {
    let (_, edges) = fixture_about(Vec3::unit_z(), off);
    // A major radius in the zero band is no ring (`geom::RingTorus`):
    // the surface whose meridian is centred on its axis is a spindle
    // sheet's, `R` at or near zero against `r = 1`.
    let sheet = Surface::Spindle {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        sheet: geom::SpindleSheet::fixture(off, 1.0, geom_core::Tol::witness()),
    };
    (sheet, edges)
}

fn fixture_about(axis: Vec3<f64>, off: f64) -> (Surface<f64>, Vec<LoopEdge<f64>>) {
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_x()),
        ring: geom::RingTorus::fixture(off.max(2.0), 1.0, geom_core::Tol::witness()),
    };
    let meridian = Curve3::circle(
        Point3::new(off, 0.0, 0.0),
        Vec3::unit_y(),
        1.0,
        Vec3::unit_x(),
    );
    let edge = LoopEdge::hand_built(meridian, 0.0, FRAC_PI_2, true, 0, 1);
    (torus, vec![edge])
}

#[test]
fn a_meridian_on_the_torus_axis_refuses_as_having_no_radial() {
    let want = PropsError::Defect {
        what: "props_meridian_radial",
    };
    for off in [0.0, 0.1 * band().zero()] {
        let (torus, outer) = fixture(off);
        assert_eq!(
            curved_face(&torus, &outer, true, band()).err(),
            Some(want.clone()),
            "curved_face, meridian centre {off:e} off the axis"
        );
        assert_eq!(
            boundary_material_sign(&torus, &outer, band()).err(),
            Some(want.clone()),
            "boundary_material_sign, meridian centre {off:e} off the axis"
        );
        assert_eq!(
            require_iso_rectangle(&torus, &outer, band()).err(),
            Some(want.clone()),
            "require_iso_rectangle, meridian centre {off:e} off the axis"
        );
    }
}

/// **Inside the band, the radial escalates.** A meridian centre three
/// zero-band widths off the axis has a radial the band can neither call zero nor a
/// direction, so every torus consumer escalates under
/// `props_meridian_radial` rather than answering — a face
/// `require_iso_rectangle` used to admit from a direction made of the
/// offset's rounding.
#[test]
fn a_meridian_in_band_of_the_torus_axis_escalates_its_radial() {
    let off = 3.0 * band().zero();
    let (torus, outer) = fixture(off);
    let named = |e: Option<PropsError>| match e {
        Some(PropsError::Escalated { cause, .. }) => cause.predicate,
        other => panic!("an in-band radial escalates, not {other:?}"),
    };
    let want = Some("props_meridian_radial");
    assert_eq!(named(curved_face(&torus, &outer, true, band()).err()), want);
    assert_eq!(
        named(boundary_material_sign(&torus, &outer, band()).err()),
        want
    );
    assert_eq!(
        named(require_iso_rectangle(&torus, &outer, band()).err()),
        want
    );
}

/// **A torus with no axis refuses**, and not as a missing radial: a
/// zero stated axis squares into a poisoned frame
/// (`RigidMotion::squared` over a zero length), so the axis is no
/// longer the exact zero `props_torus_axis` names as a defect. The
/// frame's poison reaches the boundary's circles first, whose axis
/// class cannot be decided over it, so the read escalates there, under
/// `props_circle_axis_class`, before any radial is read.
#[test]
fn a_torus_without_an_axis_refuses_where_its_poisoned_axis_is_first_read() {
    let (torus, outer) = fixture_about(Vec3::new(0.0, 0.0, 0.0), 2.0);
    match require_iso_rectangle(&torus, &outer, band()).err() {
        Some(PropsError::Escalated { cause, .. }) => {
            assert_eq!(
                cause.predicate,
                Some("props_circle_axis_class"),
                "{cause:?}"
            );
        }
        other => panic!("a torus with no axis escalates its axis read, not {other:?}"),
    }
}
