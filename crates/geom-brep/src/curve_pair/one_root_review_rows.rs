//! NEVER MERGE AS IT STANDS: review rows for PR 10287 ("a found meeting
//! accounts for one root"), for the implementer to take in. Each says which
//! mutant of `pose.rs` it is red for, or that it is red at the PR's head.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::{Circle, Curve3, Frame};
use geom_core::{Band, Point3, Size, UnitVec3, Vec3};

use super::{Span, meet};

const Z: f64 = 1e-9;

fn band() -> Band {
    Band::new(Z, 1e-8).unwrap()
}

fn v([x, y, z]: [f64; 3]) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// The circle about `at` in the plane `z = at.z`, its angle from `+x`.
fn circle(at: [f64; 3], r: f64) -> Curve3<f64> {
    let frame = Frame::new(
        Point3::new(at[0], at[1], at[2]),
        v([0.0, 0.0, 1.0]),
        v([1.0, 0.0, 0.0]),
    );
    Curve3::Circle(Circle::new(frame, Size::fixture(r)))
}

fn line(origin: Point3<f64>, dir: [f64; 3]) -> Curve3<f64> {
    Curve3::line(origin, UnitVec3::squared(v(dir)))
}

/// How many meetings each order lists, `None` where it refuses.
fn counts(a: &Span<'_, f64>, b: &Span<'_, f64>) -> [Option<usize>; 2] {
    [meet(a, b, band()), meet(b, a, band())].map(|m| m.ok().map(|m| m.points.len()))
}

/// **A line that touches at the residual's crest leaves nothing owed**, as one
/// that touches at its trough does: `found_meeting_rows`'
/// `a_touch_beside_two_found_ends_leaves_nothing_owed` with the line turned
/// end for end, which turns its normal in the plane and so puts the touch at
/// the other extreme. Red where the touch is asked at the trough alone (a
/// mutant that the PR's rows leave green): the reflection is offered, and the
/// pair refuses.
#[test]
fn a_line_touching_at_the_residuals_crest_leaves_nothing_owed() {
    let r = 0.375;
    let c = circle([0.0, 0.0, 0.0], r);
    let far = (1.8 * Z * r).sqrt();
    let from = -far / r;
    let arc = Span::new(&c, (from, from + TAU - 30e-9 / r));
    for dir in [1.0, -1.0] {
        let l = line(Point3::new(r, 0.0, 0.0), [0.0, dir, 0.0]);
        let own = Span::new(&l, (-0.2, 0.2));
        assert_eq!(counts(&arc, &own), [Some(2); 2], "toward {dir}");
    }
}

/// **A reflection past the arc's end is not owed**, as one past the line's is
/// not: a line crosses an arc at the arc's stop, or 22 nm before it, and would
/// cross the circle again past that stop. Red where only the line's end is
/// asked (a mutant that the PR's rows leave green): the reflection's window
/// reaches the arc's stop, and the pair refuses.
#[test]
fn a_reflection_past_an_arcs_end_is_not_owed() {
    let r = 0.5;
    let c = circle([0.0, 0.0, 0.0], r);
    for sag in [2.0, 5.0, 9.0] {
        let turn = (2.0 * sag * Z / r).sqrt();
        let l = line(Point3::new(r, 0.0, 0.0), [-turn.sin(), turn.cos(), 0.0]);
        let own = Span::new(&l, (-0.2, 0.2));
        for stop in [0.0, 22e-9 / r] {
            let arc = Span::new(&c, (-1.0, stop));
            assert_eq!(counts(&arc, &own), [Some(1); 2], "{sag} deep, to {stop:e}");
        }
    }
}

/// **Two circles' touch counts how far one lies over the other.** A circle of
/// radius 1.5 holds one of radius 0.5 but for a sliver `0.9 ε` deep, and lies
/// `0.9 ε` over its plane, so between their two crossings they are `1.27 ε`
/// apart: in the band's gap, and one meeting or two is undecided. The small
/// circle's arc comes round to a gap at one crossing. Red where the touch is
/// read in the plane alone (a mutant that the PR's rows leave green): `0.9 ε`
/// reads within the zero, and the pair answers with the arc's ends.
#[test]
fn two_circles_touch_counts_the_height_of_one_over_the_other() {
    let (r, q) = (0.5, 1.5);
    let c = circle([0.0, 0.0, 0.0], r);
    let (sag, up) = (0.9, 0.9);
    let other = circle([r - q - sag * Z, 0.0, up * Z], q);
    let d = q - r + sag * Z;
    let at = ((q * q - r * r - d * d) / (2.0 * r * d)).acos();
    let half = 15e-9 / r;
    let arc = Span::new(&c, (at + half, at + TAU - half));
    let own = Span::new(&other, (-0.5, 0.5));
    assert_eq!(counts(&arc, &own), [None; 2]);
    // In the plane the same pair is one stretch, and answers.
    let flat = circle([r - q - sag * Z, 0.0, 0.0], q);
    let answered = counts(&arc, &Span::new(&flat, (-0.5, 0.5)));
    assert!(answered.iter().all(Option::is_some), "{answered:?}");
}

/// **RED AT THE PR'S HEAD (`da6a1fa8d`), and so ignored: a refusal of a pair
/// that is decided.** `found_meeting_rows`'
/// `a_reflection_past_a_lines_end_is_not_owed` with the line leaning further:
/// the reflection, some `100 µm` past the line's end, stands `1.5 ε` over the
/// circle's plane and not `0.4 ε`. The line stops `22 nm` past its crossing at
/// the arc's start, so the spans hold one meeting, and nothing else of either
/// lies within the band of the other: the near miss is off the line. The pair
/// refuses (`PairWalkRead::PairGap`). Green where a reflection past an end is
/// left unowed without asking that it is in the zero, the mutant that the PR's
/// body reports green.
#[test]
#[ignore = "red at da6a1fa8d: a leaning line's reflection past its end refuses a decided pair"]
fn a_leaning_lines_reflection_past_its_end_is_one_meeting() {
    let r = 0.5;
    let c = circle([0.0, 0.0, 0.0], r);
    let arc = Span::new(&c, (0.0, 1.0));
    for sag in [2.0, 5.0, 9.0] {
        let turn = (2.0 * sag * Z / r).sqrt();
        for over in [0.4, 1.5] {
            let lean = 0.5 * over * Z / (r * turn);
            let l = line(Point3::new(r, 0.0, 0.0), [-turn.sin(), turn.cos(), lean]);
            let own = Span::new(&l, (-2.0 * r * turn, 22e-9));
            assert_eq!(
                counts(&arc, &own),
                [Some(1); 2],
                "{sag} deep, {over} ε over"
            );
        }
    }
}
