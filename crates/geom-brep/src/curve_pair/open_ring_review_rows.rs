//! **Review rows for the open ring and the held witness. Never merge as
//! they stand**: two are red on purpose, each naming its finding.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::Curve3;
use geom_core::{Band, Point3, Size, UnitVec3, Vec3};

use super::{Hit, MeetRefusal, Meetings, Span, SpanEnd, meet};

const Z: f64 = 1e-9;

fn band() -> Band {
    Band::new(Z, 1e-8).unwrap()
}

fn x_line() -> Curve3<f64> {
    Curve3::line(Point3::origin(), UnitVec3::exact_x())
}

fn circle(centre: [f64; 2], r: f64) -> Curve3<f64> {
    let centre = Point3::new(centre[0], centre[1], 0.0);
    Curve3::circle(centre, Vec3::unit_z(), Size::fixture(r), Vec3::unit_x())
}

/// Whether a point inside both spans is among the meetings: what the
/// census reads a run by.
fn has_a_run(met: &Meetings<f64>) -> bool {
    let inside =
        |m: &super::Meeting<f64>| matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. }));
    met.shared.is_some() && met.points.iter().any(inside)
}

fn either_way(
    a: &Span<'_, f64>,
    b: &Span<'_, f64>,
) -> [Result<Meetings<f64>, MeetRefusal<f64>>; 2] {
    [meet(a, b, band()), meet(b, a, band())]
}

/// **An overlap longer than the escalation is a run or a refusal, and
/// never two touches.** A span `11` to `19` of the zero long, inside
/// another; and two long spans overlapping by as much. RED on
/// `26044a8e24`: both held feet are the overlap's ends, each reads as a
/// point, and their rings hide the refusal held at the middle.
/// `27f60bd5e7` refuses the first.
#[test]
fn an_overlap_past_the_escalation_is_never_two_touches() {
    let mut wrong = Vec::new();
    for (what, c, r) in [
        ("line", x_line(), 1.0),
        ("circle", circle([0.0; 2], 0.5), 0.5),
    ] {
        for l in [11.0, 13.0, 15.0, 19.0] {
            let long = Span::new(&c, (0.0, 1.0));
            let inside = Span::new(&c, (0.4, 0.4 + l * Z / r));
            let over = Span::new(&c, (1.0 - l * Z / r, 1.8));
            for (pose, b) in [("inside", &inside), ("over the end", &over)] {
                for met in either_way(&long, b).into_iter().flatten() {
                    if !has_a_run(&met) {
                        wrong.push(format!("{what}, {pose}, {l}: {} points", met.points.len()));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Two found meetings at one root leave the other owed.** An arc comes
/// round to within `22` to `40` of the zero of its start, and the line
/// through the gap's middle turns in from the tangent there, so it meets
/// both ends and crosses the arc again centimetres away. RED here and on
/// `27f60bd5e7`: `owed` reads two found meetings as both roots.
#[test]
fn two_ends_at_one_root_leave_the_other_crossing_owed() {
    let r = 0.5;
    let c = circle([0.0; 2], r);
    let mut wrong = Vec::new();
    for turn in [0.01_f64, 0.03, 0.05] {
        for gap in [22.0, 30.0, 40.0] {
            let half = 0.5 * gap * Z / r;
            let l = Curve3::line(
                Point3::new(r, 0.0, 0.0),
                UnitVec3::squared(Vec3::new(-turn.sin(), turn.cos(), 0.0)),
            );
            let again = l.eval(2.0 * r * turn.sin());
            assert!(
                (again - Point3::origin()).norm() - r < 1e-15,
                "on the circle"
            );
            let (a, b) = (
                Span::new(&c, (half, TAU - half)),
                Span::new(&l, (-0.2, 0.2)),
            );
            for met in either_way(&a, &b).into_iter().flatten() {
                if !met.points.iter().any(|m| (m.point - again).norm() < 1e-8) {
                    wrong.push(format!("turn {turn}, gap {gap}: {} read", met.points.len()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "a crossing goes unsaid: {wrong:#?}");
}

/// **A shared vertex joins two ends that lie either side of it**, up to
/// twice the zero apart, whichever way they pass: one touch, in either
/// order. Red where a held witness is read against the carrier's own end.
#[test]
fn a_joined_vertex_reads_one_touch_with_a_held_witness() {
    let l = x_line();
    let v = Point3::new(1.0, 0.0, 0.0);
    for (p, q) in [(-0.75, 0.75), (0.75, -0.75), (-0.95, 0.95), (0.95, -0.95)] {
        let a = Span::new(&l, (0.0, 1.0 + p * Z)).joined(SpanEnd::Stop, v, band());
        let b = Span::new(&l, (1.0 + q * Z, 2.0)).joined(SpanEnd::Start, v, band());
        for met in either_way(&a, &b) {
            let met = met.unwrap_or_else(|r| panic!("{p}, {q}: {r:?}"));
            assert_eq!((met.points.len(), has_a_run(&met)), (1, false), "{p}, {q}");
        }
    }
}
