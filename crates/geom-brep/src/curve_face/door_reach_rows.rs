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
use geom_core::{Band, Bounds, Interval, Point3, Vec3};

use super::cross::place;
use super::{Candidates, OnSpan, Place, Proposal, StoreRefusal, StoresCrossing, cross};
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
    let (s, c) = 0.5f64.sin_cos();
    let circle = Curve3::circle(
        Point3::new(2.0 - 2.5e-4, 0.0, 0.0),
        Vec3::new(0.0, -s, c),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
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
    let placed = place(&span, &[t], &[], &|_| false, band());
    assert!(placed.refused.is_empty(), "{t} is placed");
    placed.meetings.first().map(|m| m.1)
}

/// **The row both doors share.** `speed` is the carrier's, a unit on
/// both fixtures; `off` the point's distance from the face at a
/// parameter, by the fixture's own equation.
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
    // Neither is stored: the door admits no parameter outside the bracket.
    let span = Span::new(&carrier, near);
    for t in [a, b] {
        let got = Place::Proposed(found.moved_to(&carrier, t)).stored(&span, &surface, band());
        assert!(
            matches!(
                got,
                Err(StoreRefusal::OutsideBracket { candidate, bracket, .. })
                    if candidate.to_bits() == t.to_bits() && bracket == (lo, hi)
            ),
            "{t}, outside [{lo}, {hi}], is no candidate of the root: {got:?}"
        );
    }
    // The search's own candidate is stored, with the bracket's length for
    // its reach: inside the band's zero, so a reading on a boundary can
    // be every candidate's.
    let span = Span::new(&carrier, wide);
    let (t, _, bounded) = Place::Proposed(found)
        .stored(&span, &surface, band())
        .expect("the door")
        .into_parts();
    assert!(t.to_bits() == at.to_bits(), "stored as proposed");
    let Candidates::Within(reach) = bounded.candidates(band()) else {
        panic!("a searched crossing is stored with its reach: {bounded:?}");
    };
    assert!(
        reach.along().to_bits() == (hi - lo).to_bits() && reach.along() > 0.0,
        "the reach is the carrier's length over the bracket: {} over [{lo}, {hi}]",
        reach.along()
    );
    let (_, on) = reach.bands(band()).expect("the reach forms a band");
    assert!(
        on.is_some_and(|on| on.zero() > 0.999 * ZERO),
        "a boundary reading at the stored point is every candidate's: {on:?}"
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
    let carrier = circle.map_scalar(geom_core::lift::Stated(&point));
    let surface = wall.map_scalar(geom_core::lift::Stated(&widened));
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
    let (t, bounded) = Interval::store(&found, &span, &surface, band()).expect("the door");
    assert!(
        t.lo().to_bits() == t.hi().to_bits() && lo <= t.lo() && t.lo() <= hi,
        "one number inside the bracket: {t:?}"
    );
    let Candidates::Within(reach) = bounded.candidates(band()) else {
        panic!("stored with its reach: {bounded:?}");
    };
    assert!(
        reach.along() >= hi - lo && reach.along() <= 1.001 * (hi - lo),
        "the reach is the bracket's length: {} over {}",
        reach.along(),
        hi - lo
    );
}
