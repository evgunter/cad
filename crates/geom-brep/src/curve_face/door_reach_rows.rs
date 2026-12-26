//! **A conic's bisected root and a line's crossing of a spline chart are
//! stored only inside the bracket their search proved holds the
//! crossing**, with that bracket's length for their reach (`geom-core`
//! README, DL5.2).
//!
//! Each fixture is a crossing at a sine of about `0.03`, so a point reads
//! ON the face over a stretch of some thirty zero bands of the carrier
//! either side of it: every parameter of that stretch is one a check
//! that reads the point ON alone admits, and two of them stand on either
//! side of a span end a few zero bands off. The door admits neither: the
//! search's bracket is the crossing's, far inside the band's zero, and a
//! parameter outside it is no candidate of the root.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Vec3};

use super::cross::place;
use super::line_patch::Advance;
use super::{
    Candidates, Door, Each, Held, OnSpan, Place, Proposal, StoreRefusal, StoresCrossing, cross,
};
use crate::curve_pair::{Span, SpanEnd};

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

/// A unit circle leaning out of the plane square to the unit cylinder's
/// axis, its centre `2 − 2.5·10⁻⁴` from the axis: it crosses the wall
/// just past `θ = π` at a sine of about `0.03`, on the general lane (its
/// residual carries a second harmonic, so its roots are bisected).
fn shallow_circle() -> (Curve3<f64>, Surface<f64>, (f64, f64)) {
    shallow_circle_of(1.0)
}

/// [`shallow_circle`], the circle and the wall both of radius `r`.
fn shallow_circle_of(r: f64) -> (Curve3<f64>, Surface<f64>, (f64, f64)) {
    let (s, c) = 0.5f64.sin_cos();
    let circle = Curve3::circle(
        Point3::new(r * (2.0 - 2.5e-4), 0.0, 0.0),
        Vec3::new(0.0, -s, c),
        geom_core::Size::fixture(r),
        Vec3::unit_x(),
    );
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let pi = core::f64::consts::PI;
    (circle, wall, (pi, pi + 0.1))
}

/// A plane chart over `[−1, 1]²` and a line through `(0.13, 0.2, 0)` at
/// a sine of `0.03` to it, its parameter zero half a metre before.
fn shallow_line() -> (Curve3<f64>, Surface<f64>, (f64, f64)) {
    use geom_core::spline::KnotVector as Knots;
    let knots = || Knots::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = vec![
        Point3::new(-1.0, -1.0, 0.0),
        Point3::new(-1.0, 1.0, 0.0),
        Point3::new(1.0, -1.0, 0.0),
        Point3::new(1.0, 1.0, 0.0),
    ];
    let chart = geom::NurbsSurface::new(knots(), knots(), control, vec![1.0; 4]).unwrap();
    let flat = (1.0f64 - 0.03 * 0.03).sqrt();
    let dir = Vec3::new(0.8 * flat, 0.6 * flat, 0.03).normalize();
    let from = Point3::new(0.13, 0.2, 0.0) - dir * 0.5;
    (
        Curve3::line(from, geom::stated_direction(dir)),
        Surface::Nurbs(std::sync::Arc::new(chart)),
        (0.0, 1.0),
    )
}

/// The one crossing strictly inside `span`, as the table proposed it.
fn proposed<T: crate::ScalarLanes>(
    carrier: &Curve3<T>,
    span: (T, T),
    surface: &Surface<T>,
) -> Proposal<T> {
    let span = Span::new(carrier, span);
    let found = cross(&span, surface, band()).expect("the crossing reads");
    let inside: Vec<_> = found
        .meetings
        .iter()
        .filter(|m| matches!(m.on_span, OnSpan::Inside))
        .collect();
    let [m] = inside[..] else {
        panic!("one crossing inside the span: {:?}", found.meetings);
    };
    let Place::Proposed(found) = m.place else {
        panic!("a searched door proposes its crossing");
    };
    found
}

/// Where the placement puts a parameter read for itself, with no reach.
fn alone(carrier: &Curve3<f64>, span: (f64, f64), t: f64) -> Option<OnSpan<f64>> {
    let span = Span::new(carrier, span);
    let placed = place(
        &span,
        &[t],
        &[],
        &|_| super::carrier_distance::RunReading::Off,
        band(),
    );
    assert!(placed.refused.is_empty(), "{t} is placed");
    placed.meetings.first().map(|m| m.1)
}

/// **The row both doors share.** `speed` is the carrier's, a unit on
/// both fixtures; `off` the point's distance from the face at a
/// parameter, by the fixture's own equation.
///
/// Mutants: the door widening the enclosure by the band's zero (the
/// reach moves, and the scalars beside the bracket are admitted), or
/// admitting a candidate within a band outside it.
fn a_parameter_outside_the_bracket_is_no_candidate(
    (carrier, surface, wide): (Curve3<f64>, Surface<f64>, (f64, f64)),
    off: impl Fn(Point3<f64>) -> f64,
    bracket_within: f64,
) {
    let found = proposed(&carrier, wide, &surface);
    let (lo, hi) = found.bracket();
    let at = found.candidate();
    assert!(
        lo <= at && at <= hi && hi - lo <= bracket_within,
        "the candidate {at} in its bracket [{lo}, {hi}], {} zero bands long",
        (hi - lo) / ZERO
    );
    // Two parameters of the stretch that reads ON, six zero bands either
    // side of the crossing, and a span that ends half a zero band past
    // the later one.
    let (a, b) = (at + 6.0 * ZERO, at - 6.0 * ZERO);
    let near = (wide.0, a + 0.5 * ZERO);
    for t in [a, b] {
        let d = off(carrier.eval(t));
        assert!(d <= 0.5 * ZERO, "{t} reads ON: {d:e} off the face");
    }
    // Read for itself, each answers its own way: the end's meeting, and a
    // crossing inside the span.
    assert_eq!(
        (alone(&carrier, near, a), alone(&carrier, near, b)),
        (Some(OnSpan::End(SpanEnd::Stop)), Some(OnSpan::Inside)),
        "two parameters that read ON, placed for themselves"
    );
    // Neither is stored, nor the scalars beside the bracket: the door
    // admits no parameter outside it.
    let span = Span::new(&carrier, near);
    for t in [a, b, lo.next_down(), hi.next_up()] {
        let got = Place::Proposed(found.moved_to(&carrier, t)).stored(&span, &surface, band());
        assert!(
            matches!(
                got,
                Err(StoreRefusal::Unadmitted(geom_core::solved::Unadmitted::Outside { candidate, over: bracket, .. }))
                    if candidate.to_bits() == t.to_bits() && bracket == (lo, hi)
            ),
            "{t}, outside [{lo}, {hi}], is no candidate of the root: {got:?}"
        );
    }
    // The search's own candidate is stored, with the bracket's length for
    // its reach, far inside the band's zero.
    let span = Span::new(&carrier, wide);
    let (t, _, bounded) = Place::Proposed(found)
        .stored(&span, &surface, band())
        .expect("the door")
        .into_parts();
    assert!(t.to_bits() == at.to_bits(), "stored as proposed");
    let Candidates::Within(reach) = bounded else {
        panic!("a searched crossing is stored with its reach: {bounded:?}");
    };
    assert!(
        hi - lo <= geom_core::test_support::metres_of(reach.along())
            && geom_core::test_support::metres_of(reach.along()) <= (hi - lo).next_up()
            && geom_core::test_support::metres_of(reach.along()) > 0.0,
        "the reach is the carrier's length over the bracket: {} over [{lo}, {hi}]",
        geom_core::test_support::metres_of(reach.along())
    );
    assert!(
        geom_core::test_support::metres_of(reach.along()) < 1e-3 * ZERO,
        "far inside the band's zero: {}",
        geom_core::test_support::metres_of(reach.along())
    );
}

/// **A conic's bisected root**: its bracket is two adjacent scalars.
#[test]
fn a_bisected_conic_root_is_stored_only_inside_its_bracket() {
    let (circle, wall, wide) = shallow_circle();
    let found = proposed(&circle, wide, &wall);
    let (lo, hi) = found.bracket();
    assert!(
        hi.to_bits() == lo.next_up().to_bits(),
        "adjacent: [{lo}, {hi}]"
    );
    a_parameter_outside_the_bracket_is_no_candidate(
        (circle, wall, wide),
        |p| ((p.x * p.x + p.y * p.y).sqrt() - 1.0).abs(),
        1e-6 * ZERO,
    );
}

/// **A line's crossing of a spline chart**: its bracket is closed on to
/// a millionth of the band's zero, where the walk that found it left a
/// cell as long as the band's escalation.
#[test]
fn a_lines_crossing_of_a_chart_is_stored_only_inside_its_bracket() {
    a_parameter_outside_the_bracket_is_no_candidate(shallow_line(), |p| p.z.abs(), 1e-6 * ZERO);
}

/// **At `Interval` a bisected root's bracket holds every member's
/// crossing, and the door stores inside it.** Every datum is a point but
/// the wall's radius and its frame's unit components, widened by `10⁻⁴` of the band's zero either way,
/// so the members' crossings spread some seven thousandths of a zero
/// band along the circle, thirty times the spread rounding alone gives a
/// build of points. The bracket is at least that long and holds the `f64` build's
/// crossing; the stored parameter is one number inside it, and its reach
/// is the bracket's length.
#[test]
fn at_interval_a_bisected_roots_bracket_is_the_members_spread() {
    let point = |x: f64| Interval::from_bounds(x, x);
    let fat = 1e-4 * ZERO;
    // Each datum of the wall that is `1` is widened: its radius, and the
    // unit components of its frame. The circle is lifted as points.
    let widened = |x: f64| {
        if x.to_bits() == 1.0f64.to_bits() {
            Interval::from_bounds(x - fat, x + fat)
        } else {
            point(x)
        }
    };
    let (circle, wall, wide) = shallow_circle();
    let at = proposed(&circle, wide, &wall).candidate();
    let carrier = circle.fixture_at(geom_core::lift::Stated(&point));
    let surface = wall.fixture_at(geom_core::lift::Stated(&widened));
    let wide = (point(wide.0), point(wide.1));
    let found = proposed(&carrier, wide, &surface);
    let (lo, hi) = found.bracket();
    let (lo, hi) = (lo.lo(), hi.hi());
    // The crossing's sine is under 0.04.
    assert!(
        lo <= at && at <= hi && hi - lo >= 2.0 * fat / 0.04,
        "the members' crossings, and the f64 build's {at}, in [{lo}, {hi}]"
    );
    let span = Span::new(&carrier, wide);
    let (t, bounded) = Interval::store(&found, span.carrier(), &surface, band()).expect("the door");
    assert!(
        t.lo().to_bits() == t.hi().to_bits() && lo <= t.lo() && t.lo() <= hi,
        "one number inside the bracket: {t:?}"
    );
    let Candidates::Within(reach) = bounded else {
        panic!("stored with its reach: {bounded:?}");
    };
    assert!(
        geom_core::test_support::metres_of(reach.along()) >= hi - lo
            && geom_core::test_support::metres_of(reach.along()) <= 1.001 * (hi - lo),
        "the reach is the bracket's length: {} over {}",
        geom_core::test_support::metres_of(reach.along()),
        hi - lo
    );
}

/// Every `f64` from `lo` to `hi`, both among them.
fn scalars((lo, hi): (f64, f64)) -> Vec<f64> {
    let mut all = vec![lo];
    while all.last().is_some_and(|x| *x < hi) {
        assert!(all.len() < 64, "a bracket of a few scalars: [{lo}, {hi}]");
        all.push(all.last().unwrap().next_up());
    }
    all
}

/// **A bisected root's reach is the carrier's length over its bracket,
/// not the bracket's own.** On a circle of radius `1.5` a parameter's
/// step is one and a half times as long in metres.
///
/// Mutant: the bracket's length read without the carrier's speed, the
/// reach is the bracket's own and the row reds.
#[test]
fn a_bisected_roots_reach_is_the_carriers_length_over_its_bracket() {
    const R: f64 = 1.5;
    let (circle, wall, wide) = shallow_circle_of(R);
    let found = proposed(&circle, wide, &wall);
    let (lo, hi) = found.bracket();
    assert!(
        hi.to_bits() == lo.next_up().to_bits(),
        "adjacent: [{lo}, {hi}]"
    );
    let span = Span::new(&circle, wide);
    let (_, _, bounded) = Place::Proposed(found)
        .stored(&span, &wall, band())
        .expect("the door")
        .into_parts();
    let Candidates::Within(reach) = bounded else {
        panic!("stored with its reach: {bounded:?}");
    };
    let length = R * (hi - lo);
    assert!(
        length <= geom_core::test_support::metres_of(reach.along())
            && geom_core::test_support::metres_of(reach.along()) <= length * (1.0 + 1e-9),
        "the reach {} against the circle's length {length} over [{lo}, {hi}]",
        geom_core::test_support::metres_of(reach.along())
    );
}

/// **A root in the walk's tail is stored inside two adjacent scalars of
/// the copy it is reported on, and a reader of every candidate reads
/// both.** The span's middle stands a half-turn less `0.03` past the
/// crossing, so the walk, which starts a share of a sixteenth of the
/// turn past the middle's antipode, finds the crossing at the end of its
/// turn, a turn on from where it is reported. A turn is `2π` only to
/// rounding, so the two scalars the bisection closed on there are not
/// two scalars of the reported copy: the root is bisected again on that
/// copy, and its bracket is adjacent there.
///
/// The door admits a parameter inside the bracket and no other, so the
/// bracket's two scalars are every parameter the root could be stored
/// at, and [`Place::decide_each`] reads the two, each once.
///
/// Mutants: the found bracket moved by the turn (its ends are several
/// scalars apart on the reported copy, and the scalars between them are
/// admitted and unread); `decide_each` reading one end twice.
#[test]
fn a_root_in_the_walks_tail_is_stored_inside_two_adjacent_scalars() {
    let (circle, wall, near) = shallow_circle();
    let at = proposed(&circle, near, &wall).candidate();
    let pi = core::f64::consts::PI;
    let span = (at - 0.02, at - 0.02 + 2.0 * (pi - 0.01));
    let found = proposed(&circle, span, &wall);
    let (lo, hi) = found.bracket();
    assert!(
        (found.candidate() - at).abs() < 1e-12,
        "the crossing, reported on the span: {} against {at}",
        found.candidate()
    );
    assert!(
        hi.to_bits() == lo.next_up().to_bits(),
        "adjacent on the reported copy: [{lo}, {hi}], {} scalars",
        scalars((lo, hi)).len()
    );
    let on = Span::new(&circle, span);
    // Every scalar of the bracket is admitted, and no other.
    for t in [lo, hi] {
        let got = Place::Proposed(found.moved_to(&circle, t)).stored(&on, &wall, band());
        assert!(
            got.is_ok_and(|stored| stored.into_parts().0.to_bits() == t.to_bits()),
            "{t}, an end of the bracket, is stored: {got:?}"
        );
    }
    for t in [lo.next_down(), hi.next_up()] {
        let got = Place::Proposed(found.moved_to(&circle, t)).stored(&on, &wall, band());
        assert!(
            matches!(
                got,
                Err(StoreRefusal::Unadmitted(
                    geom_core::solved::Unadmitted::Outside { .. }
                ))
            ),
            "{t}, beside the bracket, is no candidate: {got:?}"
        );
    }
    let read = Place::Proposed(found).decide_each(|t| t > lo);
    assert!(
        matches!(&read, Each::Every(each) if each[..] == [false, true]),
        "each end read once, ascending: {read:?}"
    );
}

/// **A line's crossing of a chart, closed on, is read at every scalar of
/// its advance; a cell the search could not close on is a stretch.** The
/// closed advance holds a few scalars, each admitted by the door, and
/// [`Place::decide_each`] reads each once. A crossing whose advance is
/// the cell the walk found it in, two micrometres of the line, is not
/// read: its reader refuses.
#[test]
fn a_closed_advance_is_read_at_every_scalar_and_a_cell_is_a_stretch() {
    let (line, chart, wide) = shallow_line();
    let found = proposed(&line, wide, &chart);
    let (lo, hi) = found.bracket();
    let all = scalars((lo, hi));
    assert!(
        all.len() <= 4,
        "a closed advance holds a few scalars: {all:?}"
    );
    let span = Span::new(&line, wide);
    for &t in &all {
        let got = Place::Proposed(found.moved_to(&line, t)).stored(&span, &chart, band());
        assert!(
            got.is_ok(),
            "{t}, a scalar of the advance, is stored: {got:?}"
        );
    }
    let read = Place::Proposed(found).decide_each(|t| t > lo);
    let expected: Vec<bool> = all.iter().map(|t| *t > lo).collect();
    assert!(
        matches!(&read, Each::Every(each) if *each == expected),
        "each scalar read once, ascending: {read:?} over {all:?}"
    );
    let at = found.candidate();
    let cell = Proposal::stated(
        &line,
        at,
        Door::SplineFace,
        Held::Advance(Advance::stated(at - 1e-6, at + 1e-6)),
    );
    let read = Place::Proposed(cell).decide_each(|_| true);
    assert!(
        matches!(read, Each::Stretch),
        "a cell is not read: {read:?}"
    );
}

/// **A line's crossing of a chart a micrometre inside a span end is a
/// found crossing.** The span-end reading is made on the advance the
/// search closed on, a few scalars, and not on the cell the walk found
/// the crossing in, two micrometres of the line: the crossing stands a
/// thousand zero bands inside the end, and that is what is decided.
///
/// Before the closing the cell reached past the end, the reading fell
/// in neither sign, and the span refused with nothing found (an
/// escalation at the end; a ray's graze in the containment).
///
/// Mutant: the span-end reading made on the walk's cell, the span whose
/// end is past the crossing refuses.
#[test]
fn a_lines_crossing_a_micrometre_inside_a_span_end_is_found() {
    let (line, chart, wide) = shallow_line();
    let at = proposed(&line, wide, &chart).candidate();
    for span in [(at - 0.5, at + 1e-6), (at - 1e-6, at + 0.5)] {
        let found = proposed(&line, span, &chart);
        let (lo, hi) = found.bracket();
        assert!(
            lo <= at && at <= hi && scalars((lo, hi)).len() <= 4,
            "the crossing over {span:?}, closed on: [{lo}, {hi}]"
        );
    }
}

/// **At `Interval` a whole-turn span with a root at its seam vertex
/// reads both its crossings**, the one inside and the one at the end,
/// each in a bracket far inside the band's zero. The root at the vertex
/// stands a half-turn from the span's middle, where the copy of the
/// turn it is reported on is chosen: by one decision
/// ([`geom_core::Period::near_turns`]), so the bracket is bisected on
/// one copy and is not the hull of two.
///
/// Mutant: the copy chosen by a selection an enclosure hulls, the
/// second bisection reads over a whole turn and the bracket is the
/// turn.
#[test]
fn at_interval_a_whole_turn_from_a_root_at_its_seam_reads_both_crossings() {
    let (circle, wall, near) = shallow_circle();
    let at = proposed(&circle, near, &wall).candidate();
    let point = |x: f64| Interval::from_bounds(x, x);
    let carrier = circle.fixture_at(geom_core::lift::Stated(&point));
    let surface = wall.fixture_at(geom_core::lift::Stated(&point));
    let turn = 2.0 * core::f64::consts::PI;
    for (lo, hi) in [(at, at + turn), (at - turn, at)] {
        let span = Span::new(&carrier, (point(lo), point(hi)));
        let found = cross(&span, &surface, band()).expect("the whole turn reads");
        let brackets: Vec<(bool, f64)> = found
            .meetings
            .iter()
            .map(|m| {
                let Place::Proposed(p) = m.place else {
                    panic!("a bisected root: {m:?}");
                };
                let (a, b) = p.bracket();
                (matches!(m.on_span, OnSpan::Inside), b.hi() - a.lo())
            })
            .collect();
        assert!(
            brackets.len() == 2
                && brackets.iter().filter(|(inside, _)| *inside).count() == 1
                && brackets.iter().all(|(_, width)| *width < 1e-3 * ZERO),
            "one crossing inside and one at the end, each closed on: {brackets:?}"
        );
    }
}

/// **A span-end window carries its root only while it is the window the
/// placement made** ([`super::cross::finish_tracked`]): one left as it was
/// keeps its source; one that took a found meeting in, and so was widened
/// over it, or one merged with another, keeps none, so no carried root
/// stands for a window that now holds a second root or an unread stretch.
/// Windows apart from each other each keep their own.
///
/// Mutants: the widening, or the merge, leaving the source in place.
#[test]
fn a_window_widened_over_a_meeting_or_merged_keeps_no_source() {
    use super::cross::finish_tracked;
    use super::{CrossWhy, Meeting, MeetingKind, Pose, Undecided};
    use crate::curve_pair::MeetFault;
    use crate::roots::Unsettled;
    let line = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x()));
    let span = Span::new(&line, (0.0, 1.0));
    let window = |lo: f64, hi: f64| Undecided {
        window: (lo, hi),
        why: CrossWhy::Method {
            door: Door::SplineComposite,
            fault: MeetFault::Unsettled(Unsettled::Reach),
        },
    };
    let meeting = |t: f64| {
        (
            Meeting {
                place: Place::Solved {
                    t,
                    point: line.eval(t),
                },
                on_span: OnSpan::Inside,
                kind: MeetingKind::Cross,
                chart: None,
            },
            t,
        )
    };
    let sources = |meetings, windows| {
        finish_tracked(&span, Pose::Apart, meetings, windows, band())
            .err()
            .map(|(_, sources)| sources)
    };
    assert_eq!(
        sources(vec![], vec![window(0.9, 1.0)]),
        Some(vec![Some(0)]),
        "a window left as it was keeps its source"
    );
    assert_eq!(
        sources(vec![meeting(0.95)], vec![window(0.9, 1.0)]),
        Some(vec![None]),
        "a window that took a meeting in keeps none"
    );
    assert_eq!(
        sources(vec![], vec![window(0.9, 1.0), window(0.92, 0.98)]),
        Some(vec![None]),
        "a merged window keeps none"
    );
    assert_eq!(
        sources(vec![], vec![window(0.1, 0.2), window(0.9, 1.0)]),
        Some(vec![Some(0), Some(1)]),
        "windows apart each keep their own"
    );
}

/// **A reach in metres is rounded outward a step** ([`super::Along::metres`]),
/// so the `f64` bounds the arc at every scalar; a zero arc stays zero.
///
/// Mutant: the outward step dropped (the reach is the arc to nearest).
#[test]
fn a_reach_in_metres_is_rounded_outward() {
    use super::Along;
    let arc = 0.5f64;
    assert_eq!(
        Along::stated(arc, (0.0, 1.0))
            .metres()
            .unwrap_or(0.0)
            .to_bits(),
        arc.next_up().to_bits(),
        "one step above the arc"
    );
    assert_eq!(
        Along::stated(0.0f64, (0.25, 0.25))
            .metres()
            .unwrap_or(0.0)
            .to_bits(),
        0.0f64.to_bits(),
        "a span end's zero reach"
    );
}
