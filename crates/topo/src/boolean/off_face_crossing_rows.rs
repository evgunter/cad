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
    against(&circle(centre, pose), pose.span, pose.heights, Ends::Any)
}

/// The edge's carrier.
fn circle<T: geom_core::Decide>(centre: T, pose: &Pose) -> geom::Curve3<T> {
    let k = T::from_f64;
    let v = |x: f64, y: f64, z: f64| Vec3::new(k(x), k(y), k(z));
    geom::Curve3::circle(
        Point3::new(centre, k(0.0), k(0.0)),
        v(0.0, 1.0, 0.0),
        Size::fixture(k(pose.radius)),
        v(-1.0, 0.0, 0.0),
    )
}

/// What the asker knows of the edge's ends.
enum Ends {
    /// Nothing, so every way to have no crossing on the face is one.
    Any,
    /// That they straddle the wall.
    Straddle,
}

/// What the `edge` over `span` reads against the unit wall's face that keeps
/// `heights`, and what it leaves on the record.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls wall_crossing and
// straddled_crossing, which carry the bound to face_crossings; reads no bracket of its own
fn against<T>(
    edge: &geom::Curve3<T>,
    span: (f64, f64),
    heights: (f64, f64),
    ends: Ends,
) -> (Result<SpanVerdict<T>, BooleanError>, Recorded)
where
    T: geom_brep::ScalarLanes
        + geom_brep::curve_face::StoresCrossing
        + geom_core::Bounds
        + crate::props::AtRestPolicy,
{
    let tol = Tol::witness();
    let mut y = Body::<T>::new();
    let face = cyl_wall_sheet(&mut y, CylFrame::canonical(1.0), (-0.5, 0.5), heights, tol);
    set_sheet_sense(&mut y, face, geom_brep::FaceSense::ALONG, tol);
    let wall = y.face(face).unwrap().surface().unwrap().clone();
    let log = Bracket::open();
    let got = match ends {
        Ends::Any => wall_crossing(
            &y,
            face,
            Operand::B,
            &wall,
            edge,
            T::from_f64(span.0),
            T::from_f64(span.1),
            EdgeEnds::unnamed(),
            Band::linear(tol).unwrap(),
            &door_escalates,
        ),
        Ends::Straddle => super::straddled_crossing(
            &y,
            face,
            Operand::B,
            &wall,
            edge,
            T::from_f64(span.0),
            T::from_f64(span.1),
            EdgeEnds::unnamed(),
            Band::linear(tol).unwrap(),
            &door_escalates,
        ),
    };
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

/// **A pierce beside a crossing off the face keeps what the far one's bracket
/// left undecided**: the box refuses, and a split may decide it. The circle's
/// centre slides along the wall at the point that the circle pierces it in, so
/// that point stays, and the circle's other crossing, above the face, moves. A
/// member says how it placed that one, so the records part, and with nothing
/// open the leaf would be refused whole. Red where a pierce lets a window's
/// readings go.
#[test]
fn a_pierce_beside_a_crossing_off_the_face_is_left_open_over_a_box() {
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: calls against, and so
    // wall_crossing; reads no bracket of its own
    fn pierce<T>(slide: T) -> (Result<SpanVerdict<T>, BooleanError>, Recorded)
    where
        T: geom_brep::ScalarLanes
            + geom_brep::curve_face::StoresCrossing
            + geom_core::Bounds
            + crate::props::AtRestPolicy,
    {
        let k = T::from_f64;
        // From the centre to the point of the wall, and the circle's direction
        // there, which leans out of the wall. The circle is started 0.4 past it.
        let (to, along) = ([0.0, -0.6, -0.8], [0.8, 0.48, -0.36]);
        let ((sin, cos), radius) = (0.4f64.sin_cos(), 0.7);
        let v = |a: [f64; 3]| Vec3::new(k(a[0]), k(a[1]), k(a[2]));
        let edge = geom::Curve3::circle(
            Point3::new(k(1.0), slide + k(0.6 * radius), k(0.5 + 0.8 * radius)),
            v(to).cross(v(along)),
            Size::fixture(k(radius)),
            v([0, 1, 2].map(|i| to[i] * cos - along[i] * sin)),
        );
        against(&edge, (-0.6, 5.4), (0.2, 0.8), Ends::Any)
    }
    for half in [3.0, 1e3].map(|by| by * Tol::witness().eps()) {
        let (got, log) = pierce(Interval::from_bounds(-half, half));
        assert!(matches!(got, Ok(SpanVerdict::Pierce { .. })), "{got:?}");
        let open: Vec<_> = (log.escalations.iter())
            .map(|e| (e.predicate().to_string(), e.source.terminal_sliver))
            .collect();
        assert!(
            open.iter()
                .any(|(name, sliver)| name.ends_with("BisectedSide") && !sliver),
            "{open:?}"
        );
        for at in [-half, 0.0, half] {
            let (got, log) = pierce(at);
            assert!(
                matches!(got, Ok(SpanVerdict::Pierce { .. })),
                "{at}: {got:?}"
            );
            assert!(log.escalations.is_empty(), "{at}: {:?}", log.escalations);
        }
    }
}

/// **No crossing that rests on anything undecided says so**: the whole reading
/// stays, and no answer beside it. The circle ends short of the wall by a gap that
/// the band does not read, above the face. Red where the answer is written over
/// what was left open.
#[test]
fn no_crossing_beside_an_end_in_the_gap_keeps_its_reading() {
    let short = 3.0 * Tol::witness().eps();
    // The distance from the wall's axis is 3 − 4·cos t, and is 1 at π/3.
    let end = core::f64::consts::FRAC_PI_3 - short / (4.0 * core::f64::consts::FRAC_PI_3.sin());
    let pose = Pose {
        radius: 4.0,
        span: (0.5, end),
        heights: (0.0, 1.0),
    };
    let (got, log) = read(3.0, &pose);
    assert!(
        matches!(got, Ok(SpanVerdict::OffFace | SpanVerdict::Elsewhere)),
        "{got:?}"
    );
    assert!(!log.escalations.is_empty(), "{log:?}");
}

/// **Between ends that straddle the wall, a crossing off the face keeps how it was
/// read.** No crossing at all is a refusal there and one off the face is no event,
/// so one answer for both would let a box stand over a member that refuses. The
/// box leaves its bracket open, and a member says where it placed the crossing.
/// Red where the straddle asks what the other callers ask.
#[test]
fn a_straddled_crossing_off_the_face_keeps_how_it_was_read() {
    let pose = Pose {
        radius: 4.0,
        span: (0.5, 1.5),
        heights: (0.0, 1.0),
    };
    let read = (pose.span, pose.heights);
    let edge = circle(boxed(half()), &pose);
    let (got, log) = against(&edge, read.0, read.1, Ends::Straddle);
    assert!(matches!(got, Ok(SpanVerdict::OffFace)), "{got:?}");
    assert!(!log.escalations.is_empty(), "the box's bracket is open");
    assert!(log.escalations.iter().all(|e| !e.source.terminal_sliver));
    let (got, placed) = against(&circle(3.0, &pose), read.0, read.1, Ends::Straddle);
    assert!(matches!(got, Ok(SpanVerdict::Elsewhere)), "{got:?}");
    assert!(placed.escalations.is_empty(), "{:?}", placed.escalations);
    assert_ne!(placed.verdicts, log.verdicts, "the two are two readings");
}
