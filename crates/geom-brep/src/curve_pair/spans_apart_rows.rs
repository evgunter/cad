//! **Two spans are proved apart from where each can lie** (`pose`'s
//! module docs, "Two spans apart"): pairs whose carriers come within the
//! band's gap of each other off both spans, at `f64` and at `Interval`,
//! in both orders; the pairs beside them that are in the gap on the
//! spans, or that meet, which the stage must leave alone; and its bounds
//! held under the distance of points drawn on the two spans.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/pose.rs",
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom/src/cover.rs",
    "crates/geom/src/cover/",
];

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::{Conic, Curve3, StoresFoot};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::lift::Stated;
use geom_core::test_support::RawEnds;
use geom_core::{Interval, Point3, Predicate, Real, Size, Vec3};
use test_utils::fuzz::{self, Rng};

use super::either_way_rows::by_the_picks_way;
use super::meet_rows::{ZERO, band, circle, ellipse, line};
use super::pose::{
    EdgePairPose, Pose, apart_bounds, apart_charge, end_candidates, pose, spans_apart,
};
use super::{MeetFault, Meetings, Span, meet};

const UP: [f64; 3] = [0.0, 0.0, 1.0];

/// A carrier clearance in the band's gap.
const IN_GAP: f64 = 5.5 * ZERO;

/// A carrier and its span.
type Side = (Curve3<f64>, (f64, f64));

/// The row a refusal escalated on, or the meetings' shape.
type Read = Result<(usize, bool), Predicate>;

fn read<T: StoresFoot>(
    a: (&Curve3<T>, (T, T)),
    b: (&Curve3<T>, (T, T)),
    order: &str,
) -> (String, Read) {
    let shape = |m: Meetings<T>| (m.points.len(), m.shared.is_some());
    let got = meet(&Span::new(a.0, a.1), &Span::new(b.0, b.1), band());
    let got = got.map(shape).map_err(|r| match r.fault {
        MeetFault::Escalated(i) | MeetFault::Touch(i) => i.predicate.unwrap_or_default(),
        other => panic!("{order}: {other:?}"),
    });
    (order.to_owned(), got)
}

/// `a` and `b` read in both orders, at `f64` and at `Interval`.
fn every_way(a: &Side, b: &Side) -> [(String, Read); 4] {
    let i = <Interval as Real>::from_f64;
    let up = |s: &Side| (s.0.fixture_at(Stated(i)), (i(s.1.0), i(s.1.1)));
    let (ai, bi) = (up(a), up(b));
    [
        read((&a.0, a.1), (&b.0, b.1), "a, b at f64"),
        read((&b.0, b.1), (&a.0, a.1), "b, a at f64"),
        read((&ai.0, ai.1), (&bi.0, bi.1), "a, b at Interval"),
        read((&bi.0, bi.1), (&ai.0, ai.1), "b, a at Interval"),
    ]
}

fn all_read(label: &str, a: &Side, b: &Side, want: Read) {
    for (how, got) in every_way(a, b) {
        assert_eq!(got, want, "{label}, {how}");
    }
}

/// **Two spans far apart on carriers in the band's gap have no
/// meeting.** Each pair's carriers come within the gap, or lie within it
/// of one curve, at a place neither span holds; the spans stand from
/// `0.4` to `2` metres apart.
#[test]
fn spans_apart_on_carriers_in_the_gap_have_no_meeting() {
    let unit = || circle([0.0; 3], UP, 1.0);
    let x_axis = || line([0.0; 3], [1.0, 0.0, 0.0]);
    let over = |x: f64| circle([x, 1.0 + IN_GAP, 0.0], UP, 1.0);
    let pairs: [(&str, Side, Side); 7] = [
        (
            "a line ending a metre short of a graze",
            (x_axis(), (-1.0, 1.0)),
            (over(2.0), (PI, TAU)),
        ),
        (
            "a line under a circle, its arc the far half",
            (x_axis(), (-1.0, 1.0)),
            (over(0.0), (0.25, PI - 0.25)),
        ),
        (
            "half circles on the far sides of an outer near touch",
            (unit(), (FRAC_PI_2, 1.5 * PI)),
            (
                circle([2.0 + IN_GAP, 0.0, 0.0], UP, 1.0),
                (-FRAC_PI_2, FRAC_PI_2),
            ),
        ),
        (
            "half circles on the far sides of an inner near touch",
            (unit(), (FRAC_PI_2, 1.5 * PI)),
            (
                circle([0.5 + IN_GAP, 0.0, 0.0], UP, 0.5),
                (FRAC_PI_2, 1.5 * PI),
            ),
        ),
        (
            "two arcs of nearly one circle, its centre moved",
            (unit(), (0.0, 1.0)),
            (circle([IN_GAP, 0.0, 0.0], UP, 1.0), (3.0, 4.0)),
        ),
        (
            "two arcs of nearly one circle, its radius moved",
            (unit(), (0.0, 0.5)),
            (circle([0.0; 3], UP, 1.0 + 3.0 * ZERO), (PI, PI + 0.5)),
        ),
        (
            "a line beside a circle, its near touch off the arc",
            (
                line([0.0, 1.0 + 3.0 * ZERO, 0.0], [1.0, 0.0, 0.0]),
                (-0.5, 0.5),
            ),
            (unit(), (PI, PI + 0.5)),
        ),
    ];
    for (label, a, b) in &pairs {
        all_read(label, a, b, Ok((0, false)));
    }
}

/// **Spans in the band's gap escalate on the carrier reading's own
/// row**: the same carriers with the near place on both spans.
#[test]
fn spans_in_the_gap_escalate_on_the_carrier_readings_row() {
    let unit = || circle([0.0; 3], UP, 1.0);
    let extreme = EdgePairPose::Extreme.erased();
    let pairs: [(&str, Side, Side, Predicate); 5] = [
        (
            "a line over a circle's top",
            (line([0.0, 1.0 + IN_GAP, 0.0], [1.0, 0.0, 0.0]), (-0.5, 0.5)),
            (unit(), (1.0, 2.0)),
            extreme,
        ),
        (
            "an outer near touch",
            (unit(), (-0.5, 0.5)),
            (
                circle([2.0 + IN_GAP, 0.0, 0.0], UP, 1.0),
                (PI - 0.5, PI + 0.5),
            ),
            extreme,
        ),
        (
            "an inner near touch",
            (unit(), (-0.5, 0.5)),
            (circle([0.5 - IN_GAP, 0.0, 0.0], UP, 0.5), (-0.5, 0.5)),
            extreme,
        ),
        (
            "overlapping arcs of nearly one circle, its centre moved",
            (unit(), (0.0, 1.0)),
            (circle([IN_GAP, 0.0, 0.0], UP, 1.0), (0.5, 1.5)),
            EdgePairPose::OneCurve.erased(),
        ),
        (
            "overlapping arcs of nearly one circle, its radius moved",
            (unit(), (0.0, 1.0)),
            (circle([0.0; 3], UP, 1.0 + 5.0 * ZERO), (0.5, 1.5)),
            EdgePairPose::OneCurve.erased(),
        ),
    ];
    for (label, a, b, row) in &pairs {
        all_read(label, a, b, Err(*row));
    }
}

/// **The stage answers from the band's escalation up and not below
/// it.** A line half the escalation over the unit circle's top, starting
/// past the top at the `x` where its start stands `d` from the circle,
/// `d = √(x² + y²) − 1`: at `0.98` of the escalation the pair escalates
/// on the carriers' extreme, and at `1.02` it has no meeting.
#[test]
fn the_stage_answers_from_the_escalation_up() {
    let e = band().escalate();
    let y = 1.0 + 0.5 * e;
    let near = |d: f64| {
        let x = ((d - 0.5 * e) * (2.0 + d + 0.5 * e)).sqrt();
        (line([0.0, y, 0.0], [1.0, 0.0, 0.0]), (x, 1.0))
    };
    let arc: Side = (circle([0.0; 3], UP, 1.0), (0.0, PI));
    all_read(
        "just inside the gap",
        &near(0.98 * e),
        &arc,
        Err(EdgePairPose::Extreme.erased()),
    );
    all_read("just past it", &near(1.02 * e), &arc, Ok((0, false)));
}

/// **A meeting beside the carriers' extreme is still read**: a line that
/// cuts the unit circle's top by a depth just past the escalation, one of
/// its two crossings on the spans, about `10⁻⁴` from the extreme.
#[test]
fn a_meeting_beside_the_extreme_is_read() {
    let arc: Side = (circle([0.0; 3], UP, 1.0), (0.0, PI));
    for depth in [1.1, 2.0, 10.0].map(|k| k * band().escalate()) {
        let cut = line([0.0, 1.0 - depth, 0.0], [1.0, 0.0, 0.0]);
        all_read("one crossing", &(cut, (0.0, 0.5)), &arc, Ok((1, false)));
    }
}

/// **Two spans of one curve are still said to be of one curve**, apart or
/// not: the one-curve reading decides them, and its answer names it.
#[test]
fn spans_apart_on_one_curve_are_read_on_one_curve() {
    let unit = || circle([0.0; 3], UP, 1.0);
    let near = circle([0.5 * ZERO, 0.0, 0.0], UP, 1.0);
    for other in [unit(), near] {
        all_read(
            "arcs of one circle",
            &(unit(), (0.0, 1.0)),
            &(other, (3.0, 4.0)),
            Ok((0, true)),
        );
    }
}

/// **Every bound is short where an end met**: a line out of an arc, from
/// its end and from its middle, and two arcs that touch at an end of each.
/// The meeting is returned, and every bound the stage would read of the
/// pair is short of the escalation, so skipping the stage there drops no
/// answer.
#[test]
fn every_bound_is_short_where_an_end_met() {
    let one = circle([0.0; 3], UP, 1.0);
    let (sin, cos) = 1.0_f64.sin_cos();
    let line_out = line([cos, sin, 0.0], [cos, sin, 0.0]);
    let small = circle([0.5 * cos, 0.5 * sin, 0.0], UP, 0.5);
    let pairs: [(&str, Side, Side); 3] = [
        (
            "a line out of an arc's end",
            (one.clone(), (1.0, 3.0)),
            (line_out.clone(), (0.0, 1.0)),
        ),
        (
            "a line out of an arc's middle",
            (one.clone(), (0.5, 3.0)),
            (line_out, (0.0, 1.0)),
        ),
        (
            "two arcs that touch at an end of each",
            (one, (1.0, 3.0)),
            (small, (0.0, 1.0)),
        ),
    ];
    for (label, a, b) in &pairs {
        assert!(
            left_by_the_stage((&a.0, a.1), (&b.0, b.1), band()),
            "{label}"
        );
        for (how, got) in every_way(a, b) {
            assert!(matches!(got, Ok((1, false))), "{label}, {how}: {got:?}");
        }
    }
}

/// A span with the normal of its own plane, a line's the other's.
type Posed<'s, 'c, T> = (&'s Span<'c, T>, Vec3<T>);

/// Two spans as the stage takes them.
fn posed<'s, 'c, T: StoresFoot>(
    a: &'s Span<'c, T>,
    b: &'s Span<'c, T>,
) -> (Posed<'s, 'c, T>, Posed<'s, 'c, T>) {
    let axis = |s: &Span<'_, T>| s.carrier().conic().map(Conic::axis);
    let (na, nb) = (axis(a), axis(b));
    ((a, na.or(nb).unwrap()), (b, nb.or(na).unwrap()))
}

/// Every bound the stage reads of a pair, in the order it reads them.
fn bounds<T: StoresFoot>(a: (&Curve3<T>, (T, T)), b: (&Curve3<T>, (T, T))) -> Vec<T> {
    let (sa, sb) = (Span::new(a.0, a.1), Span::new(b.0, b.1));
    let (pa, pb) = posed(&sa, &sb);
    apart_bounds(pa, pb, &end_candidates(&sa, &sb, &[], band()))
}

/// [`bounds`] of a pair at `f64`, and the low ends of those at `Interval`.
fn both_bounds(a: &Side, b: &Side) -> [Vec<f64>; 2] {
    let i = <Interval as Real>::from_f64;
    let up = |s: &Side| (s.0.fixture_at(Stated(i)), (i(s.1.0), i(s.1.1)));
    let (ai, bi) = (up(a), up(b));
    let at_i = bounds((&ai.0, ai.1), (&bi.0, bi.1));
    [
        bounds((&a.0, a.1), (&b.0, b.1)),
        at_i.into_iter().map(RawEnds::lo).collect(),
    ]
}

/// Whether the stage reads a pair apart, and what its reading left on the
/// log.
fn staged<T: StoresFoot>(
    a: (&Curve3<T>, (T, T)),
    b: (&Curve3<T>, (T, T)),
    band: geom_core::Band,
) -> (bool, Recorded) {
    let (sa, sb) = (Span::new(a.0, a.1), Span::new(b.0, b.1));
    let (pa, pb) = posed(&sa, &sb);
    let ends = end_candidates(&sa, &sb, &[], band);
    let bracket = Bracket::open();
    let apart = spans_apart(pa, pb, &ends, band);
    (apart, bracket.finish())
}

/// Whether the stage leaves a pair to the readings after it at `band`:
/// asserted by rows about those readings, so that a tighter bound does not
/// leave them reading nothing.
pub(super) fn left_by_the_stage(
    a: (&Curve3<f64>, (f64, f64)),
    b: (&Curve3<f64>, (f64, f64)),
    band: geom_core::Band,
) -> bool {
    !staged(a, b, band).0
}

/// **The stage's record is its one answer**: silent, it leaves nothing on
/// the log, an ellipse's foot reading included; answering, one definite
/// `SpanClear`. In the pose the one-curve reading it is asked after is on
/// the log once where it is the answer, and not at all where the stage
/// answers in its place.
#[test]
fn the_stage_leaves_its_answer_on_the_log_and_nothing_else() {
    fn at<T: StoresFoot>(a: (&Curve3<T>, (T, T)), b: (&Curve3<T>, (T, T)), want: bool) {
        let (apart, log) = staged(a, b, band());
        assert_eq!(apart, want);
        let read: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        let answer = (EdgePairPose::SpanClear.erased(), geom_core::Sign::Positive);
        assert_eq!(read, vec![answer; usize::from(want)]);
        assert!(log.escalations.is_empty(), "{:?}", log.escalations.len());
    }
    let i = <Interval as Real>::from_f64;
    let egg = || ellipse([0.0; 3], UP, [1.0, 0.0, 0.0], 2.0, 1.0);
    let up_y = |x: f64| line([x, 0.0, 0.0], [0.0, 1.0, 0.0]);
    for (a, b, want) in [
        ((egg(), (1.0, 2.0)), (up_y(0.0), (0.5, 1.5)), false),
        ((egg(), (1.0, 2.0)), (up_y(0.0), (-1.5, -0.5)), true),
    ] {
        at((&a.0, a.1), (&b.0, b.1), want);
        let up = |s: &Side| (s.0.fixture_at(Stated(i)), (i(s.1.0), i(s.1.1)));
        let (ai, bi) = (up(&a), up(&b));
        at((&ai.0, ai.1), (&bi.0, bi.1), want);
    }
    let unit = circle([0.0; 3], UP, 1.0);
    let near = circle([IN_GAP, 0.0, 0.0], UP, 1.0);
    for (other, one_curve, apart) in [(&unit, 1, 0), (&near, 0, 1)] {
        let bracket = Bracket::open();
        by_the_picks_way(
            &Span::new(&unit, (0.0, 1.0)),
            &Span::new(other, (3.0, 4.0)),
            band(),
        )
        .unwrap();
        let log = bracket.finish();
        let count = |row: EdgePairPose| {
            let read = log.verdicts.iter().map(|v| v.predicate);
            let open = log.escalations.iter().map(|e| e.predicate());
            read.chain(open).filter(|p| *p == row.erased()).count()
        };
        assert_eq!(count(EdgePairPose::OneCurve), one_curve);
        assert_eq!(count(EdgePairPose::SpanClear), apart);
    }
}

/// **Past the size at which the one-curve gap's rounding fills the band, two
/// arcs of one stored circle name no shared curve** (`pose`'s module docs,
/// "Two spans apart", the limit): never a meeting, and the enclosure's
/// reading gives out a little before the point scalar's.
#[test]
fn far_arcs_of_one_huge_circle_have_no_meeting_and_may_name_no_curve() {
    let i = <Interval as Real>::from_f64;
    for (radius, at_f, at_i) in [
        (1e5, true, true),
        (2.66e5, true, false),
        (3e5, false, false),
    ] {
        let c = circle([1.0, 2.0, 3.0], [0.3, -0.5, 0.8], radius);
        let ci = c.fixture_at(Stated(i));
        let (_, got) = read((&c, (0.0, 1.0)), (&c, (3.0, 4.0)), "f64");
        assert_eq!(got, Ok((0, at_f)), "radius {radius:e} at f64");
        let (_, got) = read((&ci, (i(0.0), i(1.0))), (&ci, (i(3.0), i(4.0))), "Interval");
        assert_eq!(got, Ok((0, at_i)), "radius {radius:e} at Interval");
    }
}

/// **Two circles on one centre are still read apart by their radii where
/// the stage's rounding charge leaves them**: radii parted by the
/// escalation and half that charge.
#[test]
fn circles_on_one_centre_the_stage_leaves_are_apart_by_their_radii() {
    let whole = (0.0, TAU);
    let a = circle([0.0; 3], UP, 1e3);
    let charge = apart_charge(&Span::new(&a, whole), &Span::new(&a, whole));
    let b = circle([0.0; 3], UP, 1e3 + band().escalate() + 0.5 * charge);
    assert!(left_by_the_stage((&a, whole), (&b, whole), band()));
    let got = pose(&Span::new(&a, whole), &Span::new(&b, whole), band());
    assert!(matches!(got, Ok(Pose::Apart)), "{got:?}");
}

/// A unit vector, uniform on the sphere.
fn unit(rng: &mut Rng) -> Vec3<f64> {
    let (z, turn) = (rng.range(-1.0, 1.0), rng.range(0.0, TAU));
    let flat = (1.0 - z * z).sqrt();
    Vec3::new(flat * turn.cos(), flat * turn.sin(), z)
}

/// A carrier of one of the three kinds and a span holding a parameter
/// whose point is `at`: its tangent there along `t`, its plane's normal
/// `n`, square to `t`.
fn through(rng: &mut Rng, kind: usize, at: Point3<f64>, t: Vec3<f64>, n: Vec3<f64>) -> Side {
    let size = rng.log_uniform(1e-2, 1e4);
    let (carrier, s, most) = if kind == 0 {
        let origin = rng.range(-1.0, 1.0) * size;
        (
            Curve3::line(at - t * origin, geom::stated_direction(t)),
            origin,
            10.0,
        )
    } else {
        let s = rng.range(0.0, TAU);
        let (p, q) = match kind {
            1 => (size, size),
            _ => (size, size * rng.log_uniform(1e-2, 1.0)),
        };
        // The ellipse's tangent at `s` is `−p·sin s·u + q·cos s·v`; `u` is
        // the direction that puts it along `t`.
        let (sin, cos) = s.sin_cos();
        let (x, y) = (-p * sin, q * cos);
        let speed = x.hypot(y);
        let (x, y) = (x / speed, y / speed);
        let side = n.cross(t);
        let (u, v) = (t * x - side * y, t * y + side * x);
        let centre = at - u * (p * cos) - v * (q * sin);
        let frame = geom::Frame::new(centre, n, u);
        let carrier = if kind == 1 {
            Curve3::Circle(geom::Circle::new(frame, Size::fixture(size)))
        } else {
            Curve3::Ellipse(geom::Ellipse::new(
                frame,
                Size::fixture(p),
                Size::fixture(q),
            ))
        };
        (carrier, s, 0.45 * TAU)
    };
    let mut reach = || match rng.below(4) {
        0 => 0.0,
        _ => rng.log_uniform(1e-4, most),
    };
    let window = (s - reach(), s + reach());
    (carrier, window)
}

/// **No bound is past the distance of two points on the spans.** Two
/// carriers are drawn through points `d` apart, `d` from nothing to a
/// metre, their tangents there free, alike, or alike in one plane, and
/// each span holds its point: every bound the stage reads, at `f64` and
/// at `Interval`, is at most `d`, so a pair that meets, or that is in the
/// band's gap, is never proved apart. The allowance is the drawn
/// carriers' own placing of the two points, `10⁻¹⁵` of a size.
#[test]
fn no_bound_is_past_the_distance_of_two_points_on_the_spans() {
    let mut rng = fuzz::start("the stage's bounds against points on the spans");
    for _ in 0..fuzz::scaled(50) {
        let kinds = match rng.below(5) {
            0 => (0, 1),
            1 => (0, 2),
            2 => (1, 1),
            3 => (1, 2),
            _ => (2, 2),
        };
        let at = Point3::new(
            rng.range(-9.0, 9.0),
            rng.range(-9.0, 9.0),
            rng.range(-9.0, 9.0),
        );
        let t = unit(&mut rng);
        let n = t.cross(unit(&mut rng)).normalize();
        let (t2, n2, along) = match rng.below(3) {
            0 => {
                let t2 = unit(&mut rng);
                (t2, t2.cross(unit(&mut rng)).normalize(), unit(&mut rng))
            }
            1 => (t, t.cross(unit(&mut rng)).normalize(), n.cross(t)),
            _ => (t * -1.0, n, n.cross(t)),
        };
        let d = match rng.below(4) {
            0 => 0.0,
            _ => rng.log_uniform(1e-10, 1.0),
        };
        let a = through(&mut rng, kinds.0, at, t, n);
        let b = through(&mut rng, kinds.1, at + along * d, t2, n2);
        let size = |s: &Side| match s.0.conic() {
            Some(k) => k.speed_hi(),
            None => s.1.0.abs() + s.1.1.abs(),
        };
        let allow = 1e-15 * (size(&a) + size(&b) + 30.0);
        let [at_f, at_i] = both_bounds(&a, &b);
        for bound in at_f.into_iter().chain(at_i).filter(|x| !x.is_nan()) {
            assert!(
                bound <= d + allow,
                "a bound of {bound:e} on spans {d:e} apart: {a:?} {b:?}\n{}",
                fuzz::replay()
            );
        }
    }
}

/// **The stage reads nearly the whole distance of two spans that bulge
/// toward each other**, on each pair of kinds, at `f64` and at `Interval`:
/// the claim of
/// [`no_bound_is_past_the_distance_of_two_points_on_the_spans`] is not held
/// by bounds that say nothing. One span has its top at the origin and the
/// other, a line or a curve's bottom, is `d` over it, so `d` is their
/// distance. Each span is even about that place, so its chord's normal,
/// which an ellipse's pair is parted along, points across the gap.
#[test]
fn the_greatest_bound_is_near_the_distance_of_spans_that_bulge_together() {
    let x = [1.0, 0.0, 0.0];
    let [above, below] = [FRAC_PI_2, 1.5 * PI].map(|t| (t - 0.5, t + 0.5));
    let top: Side = (circle([0.0, -1.0, 0.0], UP, 1.0), above);
    let flat_top: Side = (ellipse([0.0, -1.0, 0.0], UP, x, 2.0, 1.0), above);
    for d in [1e-6, 1e-3, 0.5] {
        let over: Side = (line([0.0, d, 0.0], x), (-0.5, 0.5));
        let bottom: Side = (circle([0.0, d + 1.0, 0.0], UP, 1.0), below);
        let flat_bottom: Side = (ellipse([0.0, d + 1.0, 0.0], UP, x, 2.0, 1.0), below);
        for (label, a, b) in [
            ("a circle and a line", &top, &over),
            ("an ellipse and a line", &flat_top, &over),
            ("two circles", &top, &bottom),
            ("a circle and an ellipse", &top, &flat_bottom),
            ("two ellipses", &flat_top, &flat_bottom),
        ] {
            for (scalar, bounds) in ["f64", "Interval"].into_iter().zip(both_bounds(a, b)) {
                let most = bounds.into_iter().fold(f64::NEG_INFINITY, f64::max);
                assert!(
                    0.9 * d < most && most <= d + 1e-14,
                    "{label} {d:e} apart, at {scalar}: the greatest bound is {most:e}"
                );
            }
        }
    }
}

/// **No pair that shares a point is read apart**: two carriers drawn
/// through one point, their tangents there free, alike, or alike in one
/// plane, each span holding it. [`meet`] returns a meeting or a shared
/// run, or refuses, and never answers that there is none.
#[test]
fn no_pair_that_shares_a_point_is_read_apart() {
    let mut rng = fuzz::start("pairs that share a point, read by meet");
    let mut met = 0_usize;
    for _ in 0..fuzz::scaled(60) {
        let kinds = [(0, 1), (0, 2), (1, 1), (1, 2), (2, 2)][rng.below(5)];
        let at = Point3::new(
            rng.range(-9.0, 9.0),
            rng.range(-9.0, 9.0),
            rng.range(-9.0, 9.0),
        );
        let t = unit(&mut rng);
        let n = t.cross(unit(&mut rng)).normalize();
        let (t2, n2) = match rng.below(3) {
            0 => {
                let t2 = unit(&mut rng);
                (t2, t2.cross(unit(&mut rng)).normalize())
            }
            1 => (t, t.cross(unit(&mut rng)).normalize()),
            _ => (t * -1.0, n),
        };
        let a = through(&mut rng, kinds.0, at, t, n);
        let b = through(&mut rng, kinds.1, at, t2, n2);
        for (s, o) in [(&a, &b), (&b, &a)] {
            let got = meet(&Span::new(&s.0, s.1), &Span::new(&o.0, o.1), band());
            let Ok(m) = got else { continue };
            met += usize::from(!m.points.is_empty());
            assert!(
                !m.points.is_empty() || m.shared.is_some(),
                "read apart: {a:?} {b:?}\n{}",
                fuzz::replay()
            );
        }
    }
    assert!(
        met >= fuzz::scaled(60),
        "{met} of {} reads answered a meeting",
        2 * fuzz::scaled(60)
    );
}

/// **Either span of a pair can be the one that parts it**, in either
/// order: a whole circle inside a wide arc, with the arc's cover alone off
/// the other's curve; and a segment that runs out through the opening of a
/// long arc, each on the other's curve, with the arc's chord alone between
/// them.
#[test]
fn one_span_parts_a_pair_in_either_order() {
    let whole: Side = (circle([0.0; 3], UP, 1.0), (0.0, TAU));
    let wide: Side = (circle([-2.0 - IN_GAP, 0.0, 0.0], UP, 3.0), (1.0, 5.5));
    let long: Side = (circle([0.0; 3], UP, 1.0), (0.0, 4.5));
    let (sin, cos) = 5.25_f64.sin_cos();
    let out: Side = (line([0.0; 3], [cos, sin, 0.0]), (0.75, 1.2));
    for (a, b) in [(&whole, &wide), (&long, &out)] {
        assert!(staged((&a.0, a.1), (&b.0, b.1), band()).0);
        assert!(staged((&b.0, b.1), (&a.0, a.1), band()).0);
    }
}

/// **An end's foot is held to the other span**: a centimetre of line 4 cm
/// off an ellipse's arc, over a part of the ellipse the arc does not hold.
/// The line from its end to the arc's nearer end parts the two, and the one
/// to its foot on the whole ellipse does not.
#[test]
fn an_ends_foot_is_held_to_the_other_span() {
    let segment = line(
        [-1.0728, -1.8537, -0.0003],
        [-0.209_07, -0.970_18, -0.122_68],
    );
    let arc = ellipse(
        [-11.3745, -5.4170, -43.3870],
        [-0.694_72, -0.688_08, 0.209_56],
        [0.224_40, 0.069_47, 0.972_02],
        45.2281,
        3.1444,
    );
    let (a, b) = ((&segment, (0.0, 0.0129)), (&arc, (-0.3139, 0.1699)));
    assert!(staged(a, b, band()).0);
}

/// A circle whose frame is exactly these numbers.
fn stated_circle(c: [f64; 3], n: [f64; 3], u: [f64; 3], r: f64) -> Curve3<f64> {
    let frame = geom::Frame::new(
        Point3::from_array(c),
        Vec3::from_array(n),
        Vec3::from_array(u),
    );
    Curve3::Circle(geom::Circle::new(frame, Size::fixture(r)))
}

/// **A bound is charged what its carriers' terms round by.** Three pairs
/// near touching, one of a circle with a line, whose uncharged bound reads
/// past the spans' distance by its own rounding, `3.8·10⁻¹²` to
/// `2·10⁻¹¹` on circles of kilometres. Each distance is the exact one of the
/// carriers as stated, solved at 45 digits. They are the worst of 4,000
/// drawn pairs of radii from 1 to `10⁶`, where the rounding was at most
/// `5.3` half ulps of the terms the charge is sixteen of. The charged
/// bound is short of the distance, by no more than the charge.
#[test]
fn a_bound_is_charged_what_its_carriers_terms_round_by() {
    let pairs: [(Side, Side, f64); 3] = [
        (
            (
                stated_circle(
                    [
                        395.546_199_190_105_3,
                        248.205_855_600_355_56,
                        -501.123_649_475_890_26,
                    ],
                    [
                        0.378_115_609_527_733_5,
                        0.678_686_557_235_333_9,
                        0.629_613_486_878_672_8,
                    ],
                    [
                        0.019_221_823_508_651_256,
                        -0.685_714_643_192_282_8,
                        0.727_616_622_688_543_8,
                    ],
                    674.155_573_038_437_3,
                ),
                (-0.710_294_183_807_593_1, -0.192_160_352_310_390_86),
            ),
            (
                stated_circle(
                    [
                        -4_604.835_153_664_012,
                        -2_878.036_777_365_027_3,
                        5_871.772_065_714_457,
                    ],
                    [
                        0.378_115_609_527_733_5,
                        0.678_686_557_235_333_9,
                        0.629_613_486_878_672_8,
                    ],
                    [
                        -0.724_826_503_961_179_4,
                        0.640_116_003_185_348_7,
                        -0.254_711_683_323_378_73,
                    ],
                    8_008.643_810_530_004,
                ),
                (-1.813_981_232_056_280_5, -0.870_796_326_794_896_6),
            ),
            7.690_702_030_826_451e-5,
        ),
        (
            (
                stated_circle(
                    [
                        -13_236.449_296_872_624,
                        2_359.673_250_629_208_7,
                        32_272.443_989_489_984,
                    ],
                    [
                        0.882_680_977_471_474_3,
                        0.326_403_476_584_017_4,
                        0.338_134_680_983_583_35,
                    ],
                    [
                        -0.290_298_645_934_303_8,
                        0.944_478_910_337_310_8,
                        -0.153_903_489_553_538_4,
                    ],
                    34_951.311_514_230_65,
                ),
                (-1.916_307_809_429_869_1, -1.102_323_687_258_545),
            ),
            (
                stated_circle(
                    [
                        -4.144_110_706_886_763,
                        2.340_450_262_555_112_5,
                        5.826_372_262_692_031,
                    ],
                    [
                        0.882_680_977_471_474_3,
                        0.326_403_476_584_017_4,
                        0.338_134_680_983_583_35,
                    ],
                    [
                        0.278_503_936_283_361_95,
                        -0.942_821_560_196_943,
                        0.183_093_044_932_011_2,
                    ],
                    2.737_239_487_399_153,
                ),
                (-1.683_042_129_122, -0.870_796_326_794_896_6),
            ),
            9.513_314_004_435_548e-5,
        ),
        (
            (
                stated_circle(
                    [
                        -3_389.542_239_918_232,
                        -1_844.928_907_623_722_4,
                        -11_969.536_462_397_507,
                    ],
                    [
                        0.051_481_346_187_062_47,
                        -0.989_074_857_111_968_6,
                        0.138_132_537_889_183_28,
                    ],
                    [
                        0.967_932_426_494_975,
                        0.015_362_884_093_121_504,
                        -0.250_740_502_376_243_57,
                    ],
                    12_580.939_039_282_075,
                ),
                (1.546_206_330_795_565, 2.046_206_330_795_565),
            ),
            (
                line(
                    [
                        273.394_163_376_819_96,
                        7.088_279_683_194_3,
                        -73.637_328_309_801_43,
                    ],
                    [
                        0.961_593_893_471_91,
                        0.011_753_235_547_186_627,
                        -0.274_224_443_643_715_57,
                    ],
                ),
                (-292.549_398_582_997_36, -271.206_901_691_764_64),
            ),
            0.000_181_372_376_727_249_18,
        ),
    ];
    for (a, b, distance) in &pairs {
        // Stated here and not taken from the stage, whose terms it holds.
        let terms = |s: &Side| match s.0.conic() {
            Some(k) => k.speed_hi(),
            None => s.1.0.abs() + s.1.1.abs(),
        };
        let charge = geom_core::rounding_charge(terms(a) + terms(b));
        let read = apart_charge(&Span::new(&a.0, a.1), &Span::new(&b.0, b.1));
        assert_eq!(read.to_bits(), charge.to_bits());
        let got = bounds((&a.0, a.1), (&b.0, b.1));
        let most = got.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        assert!(most <= *distance, "{most:e} of {distance:e}");
        assert!(most + charge > *distance, "{most:e} of {distance:e}");
    }
}

/// **A pair with an ellipse is read by its own hull**: two ellipses in
/// one plane, near touching where neither span is, and the same with the
/// touch on both.
#[test]
fn ellipses_apart_off_their_near_touch_have_no_meeting() {
    let one = || ellipse([0.0; 3], UP, [1.0, 0.0, 0.0], 2.0, 1.0);
    let two = || ellipse([3.0 + IN_GAP, 0.0, 0.0], UP, [1.0, 0.0, 0.0], 1.0, 0.5);
    all_read(
        "off the touch",
        &(one(), (FRAC_PI_2, 1.5 * PI)),
        &(two(), (-FRAC_PI_2, FRAC_PI_2)),
        Ok((0, false)),
    );
    for (how, got) in every_way(&(one(), (-0.5, 0.5)), &(two(), (PI - 0.5, PI + 0.5))) {
        assert!(got.is_err(), "on the touch, {how}: {got:?}");
    }
}

/// **A bound that certifies nothing takes no other with it**: a whole
/// circle's chord is no direction, so at an enclosure its bound certifies
/// nothing, and the line that stops a metre short of grazing the circle is
/// proved off it by its distance from it.
#[test]
fn a_bound_that_certifies_nothing_takes_no_other_with_it() {
    all_read(
        "a whole circle beside a line's end",
        &(line([0.0; 3], [1.0, 0.0, 0.0]), (-1.0, 1.0)),
        &(circle([2.0, 1.0 + IN_GAP, 0.0], UP, 1.0), (0.0, TAU)),
        Ok((0, false)),
    );
}

/// **Each kind of direction parts a pair that the other does not**: past
/// a half turn an arc runs both ways from the line between two ends, so
/// only a chord's normal parts it from the rest of its circle; and an
/// arc whose end comes in over the other's bulge is parted from it only
/// along that end's foot. The carriers near touch at a place that one of
/// each pair does not hold.
#[test]
fn each_kind_of_direction_parts_a_pair_the_other_does_not() {
    all_read(
        "by a chord",
        &(circle([0.0; 3], UP, 1.0), (0.0, 4.5)),
        &(circle([IN_GAP, 0.0, 0.0], UP, 1.0), (4.8, 6.0)),
        Ok((0, false)),
    );
    let beside = [3.0 + IN_GAP, 0.0, 0.0];
    all_read(
        "by an end and its foot",
        &(ellipse([0.0; 3], UP, [1.0, 0.0, 0.0], 2.0, 1.0), (0.0, 2.5)),
        &(ellipse(beside, UP, [1.0, 0.0, 0.0], 1.0, 0.5), (0.5, 2.0)),
        Ok((0, false)),
    );
}

/// **A pair that meets asks for no proof of what does not part it**, at a
/// symbolic scalar: two arcs that cross, on circles whose radii and places
/// are parameters. The stage's bounds, the windows' conditions and the
/// pair's floor are each read for a positive sign alone, so each is decided
/// with its zero as read. Red where any
/// of the three is decided as a value: with the frame turned by two
/// parameters more, the first alone took over a minute.
#[test]
fn a_pair_that_meets_asks_for_no_proof_of_what_does_not_part_it() {
    use geom_core::sym::{Asks, ParamSymbol, SymBudget, revalue, with_session};
    use geom_core::{Sign, Sym};
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 256,
        max_degree: 32,
    };
    let (met, decisions) = with_session(budget, || {
        let over = |id, x: f64| S::param_over(ParamSymbol::new(id), Interval::from_f64(x), x, x);
        let c = geom_core::test_support::fixture::<S>;
        let (r, s, x) = (over(1, 1.25), over(2, 0.75), over(3, 0.3));
        let v = |x, y, z| Vec3::new(c(x), c(y), c(z));
        let o = Point3::new(x, c(0.0), c(0.0));
        let aside = v(1.0, 0.0, 0.0);
        let one = Curve3::circle(o, v(0.0, 0.0, 1.0), Size::fixture(r), aside);
        let across = v(0.0, 0.8, 0.6);
        let other = Curve3::circle(o + aside * (r + s), across, Size::fixture(s), -aside);
        let span = (c(-0.5), c(1.0));
        revalue::record(|| meet(&Span::new(&one, span), &Span::new(&other, span), band()))
    })
    .0;
    assert_eq!(met.unwrap().points.len(), 1);
    for row in [
        EdgePairPose::SpanClear.erased(),
        EdgePairPose::Closest.erased(),
        super::pose::PairWindowRead::Recedes.erased(),
    ] {
        let of: Vec<_> = decisions.iter().filter(|d| d.predicate == row).collect();
        assert!(!of.is_empty(), "{row:?}: not asked");
        assert!(of.iter().all(|d| d.asks == Asks::ZeroAsRead), "{row:?}");
        let short = |d: &&revalue::Decision| d.sign != Some(Sign::Positive);
        assert!(row != EdgePairPose::SpanClear.erased() || of.iter().any(short));
    }
}

/// **A window that does not hold leaves what it left open on the record**:
/// two crossing arcs over a box of width, where the window about the crossing
/// is answered Zero (`PairWindowRead::HoldsOnly`) on conditions that the box
/// leaves undecided. A drive reads an escalation as the reason to split the
/// box. With none there, a member whose window holds would make that Zero a
/// turned answer, and the box would be refused for good. Red where an
/// undecided condition is kept off the record. It is one way's own record that
/// is read, since the pair's says only where they meet.
#[test]
fn a_window_that_does_not_hold_leaves_what_was_open() {
    use super::pose::PairWindowRead;
    use geom_core::Sign;
    use geom_core::k_stats::Bracket;
    let over = |x: f64| Interval::from_bounds(x - 1e-4, x + 1e-4);
    let c = Interval::from_f64;
    let v = |x, y, z| Vec3::new(c(x), c(y), c(z));
    let (r, s) = (over(1.25), over(0.75));
    let o = Point3::new(over(0.3), c(0.0), c(0.0));
    let aside = v(1.0, 0.0, 0.0);
    let one = Curve3::circle(o, v(0.0, 0.0, 1.0), Size::fixture(r), aside);
    let across = v(0.0, 0.8, 0.6);
    let other = Curve3::circle(o + aside * (r + s), across, Size::fixture(s), -aside);
    let span = (c(-0.5), c(1.0));
    let bracket = Bracket::open();
    let _ = super::either_way_rows::by_the_picks_way(
        &Span::new(&one, span),
        &Span::new(&other, span),
        band(),
    );
    let left = bracket.finish();
    let holds = PairWindowRead::HoldsOnly.erased();
    assert!(
        left.verdicts
            .iter()
            .any(|v| v.predicate == holds && v.sign == Sign::Zero),
        "no window was answered open"
    );
    let open = PairWindowRead::Recedes.erased();
    assert!(
        left.escalations
            .iter()
            .any(|e| e.source.predicate == Some(open)),
        "nothing on the record says why"
    );
}
