//! **A torus with no axis refuses where its poisoned axis is first
//! read**, before any meridian's radial is.
//!
//! A meridian whose centre lies on or within the band of its surface's
//! axis fits no surface a face can hold: a torus holds a ring
//! (`geom::RingTorus`), and a spindle sheet its `R` decided clear of zero
//! (`geom::SpindleSheet`), so a fitting meridian's radial is read past
//! the band. The axis is what is left to refuse.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::band;
use core::f64::consts::FRAC_PI_2;
use geom::{Curve3, Surface};
use geom_brep::{LoopEdge, PropsError, require_iso_rectangle};
use geom_core::{Point3, Vec3};

/// A torus about `axis`, and a one-edge loop on its meridian in the `xz`
/// plane centred at `(off, 0, 0)`.
fn fixture_about(axis: Vec3<f64>, off: f64) -> (Surface<f64>, Vec<LoopEdge<f64>>) {
    let torus = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_x()),
        ring: geom::RingTorus::fixture(off.max(2.0), 1.0, geom_core::Tol::witness()),
    };
    let meridian = Curve3::circle(
        Point3::new(off, 0.0, 0.0),
        Vec3::unit_y(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let edge = LoopEdge::hand_built(meridian, 0.0, FRAC_PI_2, true, 0, 1);
    (torus, vec![edge])
}

/// **A torus with no axis refuses**, and not as a missing radial: a
/// zero stated axis squares into a poisoned frame
/// (`RigidMotion::squared` over a zero length), so the axis is no
/// longer the exact zero `geom_brep::MeridianRead::TorusAxis` names as a defect. The
/// frame's poison reaches the boundary's circles first, whose axis
/// class cannot be decided over it, so the read escalates there, under
/// `geom_brep::FaceRead::CircleAxisClass`, before any radial is read.
#[test]
fn a_torus_without_an_axis_refuses_where_its_poisoned_axis_is_first_read() {
    let (torus, outer) = fixture_about(Vec3::new(0.0, 0.0, 0.0), 2.0);
    match require_iso_rectangle(&torus, &outer, band()).err() {
        Some(PropsError::Escalated { cause, .. }) => {
            assert_eq!(
                cause.predicate,
                Some(geom_brep::FaceRead::CircleAxisClass.erased()),
                "{cause:?}"
            );
        }
        other => panic!("a torus with no axis escalates its axis read, not {other:?}"),
    }
}
