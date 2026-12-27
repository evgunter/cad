//! **An edge's crossing with a wall that the face does not hold is one answer
//! on the record** ([`super::wall_crossing`]): over a box whose members' crossings
//! lie apart, and at each member. The edge is a circle square to the wall's axis
//! that crosses it steeply, its centre the document's number, so the crossing
//! moves along it.
#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Interval, Point3, Sign, Size, Tol, Vec3};

use super::{EdgeEnds, SpanVerdict, door_escalates, wall_crossing};
use crate::body::Body;
use crate::boolean::{BooleanError, Operand};
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};

/// The circle's radius and span, and the heights that the face keeps of the
/// unit wall, about the side that the circle crosses.
struct Pose {
    radius: f64,
    span: (f64, f64),
    heights: (f64, f64),
}

/// What the edge about `centre` reads against the face, and what it leaves on the
/// record.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls wall_crossing, which
// carries the bound to face_crossings; reads no bracket of its own
fn read<T>(centre: T, pose: &Pose) -> (Result<SpanVerdict<T>, BooleanError>, Recorded)
where
    T: geom_brep::ScalarLanes
        + geom_brep::curve_face::StoresCrossing
        + geom_core::Bounds
        + crate::props::AtRestPolicy,
{
    let (tol, k) = (Tol::witness(), T::from_f64);
    let band = Band::linear(tol).unwrap();
    let mut y = Body::<T>::new();
    let face = cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(1.0),
        (-0.5, 0.5),
        pose.heights,
        tol,
    );
    set_sheet_sense(&mut y, face, geom_brep::FaceSense::ALONG, tol);
    let wall = y.face(face).unwrap().surface().unwrap().clone();
    let v = |x: f64, y: f64, z: f64| Vec3::new(k(x), k(y), k(z));
    let circle = geom::Curve3::circle(
        Point3::new(centre, k(0.0), k(0.0)),
        v(0.0, 1.0, 0.0),
        Size::fixture(k(pose.radius)),
        v(-1.0, 0.0, 0.0),
    );
    let log = Bracket::open();
    let got = wall_crossing(
        &y,
        face,
        Operand::B,
        &wall,
        &circle,
        k(pose.span.0),
        k(pose.span.1),
        EdgeEnds::unnamed(),
        band,
        &door_escalates,
    );
    (got, log.finish())
}

fn boxed(half: f64) -> Interval {
    Interval::from_bounds(3.0 - half, 3.0 + half)
}

/// The half-width of the box: its crossings lie a thousand bands apart.
fn half() -> f64 {
    1e3 * Tol::witness().eps()
}

/// A circle of radius 4 meets the wall at height 3.46, and the face stops at 1.
/// The box holds the crossing in a window that is off the face, and a member
/// places it. Both leave the one answer, and nothing undecided. Red where the
/// window's bracket is put to rest, and where the record says how the crossing
/// was found.
#[test]
fn a_crossing_off_the_face_is_one_answer_over_a_box_and_at_its_members() {
    let pose = Pose {
        radius: 4.0,
        span: (0.5, 1.5),
        heights: (0.0, 1.0),
    };
    let held = crate::boolean::face_reading::FaceReadingRead::WindowHeld.erased();
    let one = |log: &Recorded, at: &str| {
        assert!(log.escalations.is_empty(), "{at}: {:?}", log.escalations);
        let said = log.verdicts.iter().map(|v| (v.predicate, v.sign));
        assert_eq!(said.collect::<Vec<_>>(), [(held, Sign::Negative)], "{at}");
    };
    let half = half();
    for by in [half, 1e-2 * half, 0.0] {
        let (got, log) = read(boxed(by), &pose);
        assert!(
            matches!(got, Ok(SpanVerdict::OffFace | SpanVerdict::Elsewhere)),
            "± {by:e}: {got:?}"
        );
        one(&log, &format!("± {by:e}"));
        for at in [3.0 - by, 3.0 + by] {
            let (got, log) = read(at, &pose);
            assert!(matches!(got, Ok(SpanVerdict::Elsewhere)), "{at}: {got:?}");
            one(&log, &format!("the member {at}"));
        }
    }
}

/// **A window that the face may hold keeps what its bracket left undecided**,
/// and so does one beside it that is off the face: the box refuses, and a split
/// may decide it. The face runs up to 4, and holds the crossing. The second
/// circle crosses the wall twice, and the face holds the upper one alone. Red
/// where a bracket's readings go whatever the face reading comes to.
#[test]
fn a_crossing_that_the_face_may_hold_is_left_open_over_a_box() {
    for (radius, span) in [(4.0, (0.5, 1.5)), (3.5, (-1.5, 1.5))] {
        let pose = Pose {
            radius,
            span,
            heights: (0.0, 4.0),
        };
        let (got, log) = read(boxed(half()), &pose);
        assert!(got.is_err(), "radius {radius}: {got:?}");
        let names: Vec<_> = (log.escalations.iter())
            .map(|e| e.predicate().to_string())
            .collect();
        assert!(
            names.iter().any(|n| n.ends_with("BisectedSide")),
            "radius {radius}: {names:?}"
        );
        assert!(
            log.escalations.iter().all(|e| !e.source.terminal_sliver),
            "radius {radius}: a split may decide it"
        );
        let (got, _) = read(3.0, &pose);
        assert!(
            matches!(got, Ok(SpanVerdict::Pierce { .. })),
            "radius {radius}: the member is pierced, {got:?}"
        );
    }
}
