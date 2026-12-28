//! A span whose continuation past its end meets the chart on the chart's
//! domain edge: an arc in the plane `x = 1`, which holds the edge `u = 1`
//! of the flat unit patch, crossing that edge transversally at `θ = π/2`.
//! The walk reads the carrier [`super::END_REACH`] escalation lengths
//! past an end that may be on the chart, and nothing past one that stands
//! off it, so a span that ends short of the crossing never reads it. The
//! offsets scale with the run's band.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom::{Curve3, NurbsCurve3, NurbsSurface};
use geom_core::k_stats::Wanting;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

use super::{Cell, END_REACH, NurbsBoxes, Pair, Path, SpanCarrier, SplineFaceRefusal};
use crate::curve_face::{Boundary, OnBoundary, boundary};
use crate::curve_pair::{Hit, Span};
use crate::roots::Unsettled;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The arc's radius, the span's pace.
const R: f64 = 0.25;

/// The flat unit patch `z = 0` over `[0, 1]²`, its chart point its
/// `(x, y)`.
fn flat() -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)]
        .map(|(x, y)| Point3::new(x, y, 0.0))
        .to_vec();
    NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap()
}

/// The circle of radius [`R`] about `(1, ½, 0)` in the plane `x = 1`:
/// at `θ = 0` it stands `R` below the patch, and at `θ = π/2` it crosses
/// the patch's edge `x = 1` at `(1, ¾, 0)`, leaving the patch's side of
/// the plane `z = 0` for the other. It never enters the face: the
/// nearest point of the patch to any of its points lies on that edge.
fn arc() -> Curve3<f64> {
    let ring = Curve3::circle(
        Point3::new(1.0, 0.5, 0.0),
        Vec3::unit_x(),
        geom_core::Size::fixture(R),
        -Vec3::unit_z(),
    );
    let crossing = ring.eval(FRAC_PI_2);
    assert!(
        (crossing - Point3::new(1.0, 0.75, 0.0)).norm() < 1e-15,
        "the fixture's arc crosses the edge at (1, 3/4, 0): {crossing:?}"
    );
    ring
}

/// The span of arc length `length` ending `gap` metres short of the
/// crossing.
fn short_of_the_crossing(gap: f64, length: f64) -> (f64, f64) {
    let end = FRAC_PI_2 - gap / R;
    (end - length / R, end)
}

/// The witness span's arc length: `END_REACH² · escalate`, at most
/// [`R`], so the walk's floor, `√(length · escalate) / 8`, is at most a
/// quarter of the witness's gap (half the reach) at every band, and a
/// box at the floor round the crossing lies wholly past the end.
fn short() -> f64 {
    (END_REACH * END_REACH * band().escalate()).min(R)
}

/// **The witness.** The span ends half the walk's reach short of the
/// crossing, which is clear of the span by that much: the crossing is
/// the next span's, and this one reads no meeting.
#[test]
fn a_crossing_on_the_charts_edge_past_the_spans_end_is_not_the_spans() {
    let gap = 0.5 * END_REACH * band().escalate();
    let got = crate::NurbsLane::<f64>::certified().chart_meetings(
        &arc(),
        short_of_the_crossing(gap, short()),
        &flat(),
        band(),
    );
    assert!(
        matches!(&got, Ok(found) if found.is_empty()),
        "{gap:e} m short of the crossing: no meeting, no refusal: {got:?}"
    );
}

/// **A regression record: a crossing within the band of the end is the
/// end's.** The end's box accounts for it before any box reaches the
/// floor, so the past-the-end decision is never read here and no change
/// to it can turn this row red; it records that the answer stays the
/// end's. The walk reports no meeting inside the span, and the end's
/// point reads on the chart within the band, which is where its meeting
/// is placed.
#[test]
fn regression_a_crossing_within_the_band_of_the_end_stays_the_ends() {
    let gap = 0.5 * band().zero();
    let span = short_of_the_crossing(gap, short());
    let got = crate::NurbsLane::<f64>::certified().chart_meetings(&arc(), span, &flat(), band());
    assert!(
        matches!(&got, Ok(found) if found.is_empty()),
        "{gap:e} m short of the crossing: the end's: {got:?}"
    );
    let end = arc().eval(span.1);
    assert!(
        end.z.abs() <= band().zero() && (end.x - 1.0).abs() <= band().zero(),
        "the end reads on the patch's edge: {end:?}"
    );
}

/// **A crossing nearer the end than the floor is not the span's either.**
/// The span is long enough that a box at the walk's floor round the
/// crossing would reach back over the end, and the crossing is on the
/// chart's edge, where no box isolates it. An end past the band of the
/// chart is where the walk stops, so it reads no such box, at either end;
/// one within the band is read past, and refuses.
///
/// Red against: the carrier read past every end that no sector holds.
#[test]
fn a_crossing_just_past_an_end_off_the_chart_is_not_read() {
    let read =
        |span| crate::NurbsLane::<f64>::certified().chart_meetings(&arc(), span, &flat(), band());
    let (zero, escalate) = (band().zero(), band().escalate());
    for gap in [1.1 * escalate, 4.0 * escalate, 1e3 * zero] {
        let short = short_of_the_crossing(gap, R);
        let past = (PI - short.1, PI - short.0);
        for (what, span) in [("short of it", short), ("from past it", past)] {
            let got = read(span);
            assert!(
                matches!(&got, Ok(found) if found.is_empty()),
                "{gap:e} m {what}: {got:?}"
            );
        }
    }
    let got = read(short_of_the_crossing(2.0 * zero, R));
    assert!(
        matches!(got, Err(SplineFaceRefusal::Unsettled(Unsettled::Floor))),
        "in the band of the crossing: {got:?}"
    );
}

/// **A crossing just inside an end that stands off the chart is found**,
/// with nothing read past that end to isolate it by: the arc moved to the
/// patch's middle, the span ending, or starting, a little past the crossing.
#[test]
fn a_crossing_just_inside_an_end_off_the_chart_is_the_spans() {
    let middle = Curve3::circle(
        Point3::new(0.5, 0.5, 0.0),
        Vec3::unit_x(),
        geom_core::Size::fixture(R),
        -Vec3::unit_z(),
    );
    for gap in [
        1.1 * band().escalate(),
        1e2 * band().zero(),
        1e3 * band().zero(),
    ] {
        let past = FRAC_PI_2 + gap / R;
        for span in [(past - 1.0, past), (PI - past, PI - past + 1.0)] {
            let got = crate::NurbsLane::<f64>::certified()
                .chart_meetings(&middle, span, &flat(), band())
                .unwrap_or_else(|e| panic!("{gap:e} m, {span:?}: {e:?}"));
            let [one] = got.as_slice() else {
                panic!("{gap:e} m, {span:?}: {got:?}");
            };
            assert!((one.t - FRAC_PI_2).abs() * R <= band().zero(), "{one:?}");
        }
    }
}

/// **The crossing is read by the span that holds it**: the boundary pass
/// of the span past the witness's end meets the patch's edge `x = 1` at
/// `θ = π/2`, inside that edge.
#[test]
fn the_next_span_meets_the_crossing_on_the_boundary() {
    let gap = 0.5 * END_REACH * band().escalate();
    let next = (short_of_the_crossing(gap, short()).1, PI);
    let corners =
        [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| Point3::new(x, y, 0.0));
    let sides: Vec<Curve3<f64>> = (0..4)
        .map(|i| {
            Curve3::line(
                corners[i],
                geom::stated_direction(corners[(i + 1) % 4] - corners[i]),
            )
        })
        .collect();
    let edges: Vec<_> = sides
        .iter()
        .map(|c| (c.eval(0.0), Span::new(c, (0.0, 1.0))))
        .collect();
    let got = boundary(&Span::new(&arc(), next), &edges, &[], band()).unwrap();
    let Boundary::Meets {
        t,
        point,
        at: OnBoundary::Edge(1, Hit::On { t: s, .. }),
    } = got
    else {
        panic!("a meeting inside the edge x = 1: {got:?}");
    };
    assert!(
        (t - FRAC_PI_2).abs() * R <= band().zero()
            && (point - Point3::new(1.0, 0.75, 0.0)).norm() <= band().zero()
            && (s - 0.75).abs() <= band().zero(),
        "at θ = π/2, (1, 3/4, 0), 3/4 along the edge: {got:?}"
    );
}

/// **The decision itself**, cell by cell: a box wholly past an end
/// settles only where its carrier is decided past the band of THAT end's
/// point; within the band of it, straddling an end, or inside the span,
/// it does not. One past an end and not shown past its band leaves the
/// reading, which a refusal of the box rests on.
#[test]
fn a_box_past_an_end_settles_only_past_the_band_of_that_ends_point() {
    let (curve, chart) = (arc(), flat());
    let carrier = SpanCarrier::of(&curve);
    let pair = Pair {
        path: Path::of(&carrier).unwrap(),
        boxes: NurbsBoxes::new(&chart),
        cover: None,
        speeds: [R, 1.0, 1.0],
    };
    let span = (FRAC_PI_2 - 0.5, FRAC_PI_2 - 0.25);
    let (a, b) = span;
    // In parameter: a quarter of the band's zero past the end, past the
    // band by far, and a box side of a few escalation lengths.
    let near = 0.25 * band().zero() / R;
    let far = 64.0 * band().escalate() / R;
    let side = 4.0 * band().escalate() / R;
    let cell = |t: (f64, f64)| Cell([t, (0.0, 1.0), (0.0, 1.0)]);
    let cases = [
        (
            "within the band past b",
            cell((b + near, b + near + side)),
            false,
        ),
        (
            "past the band past b",
            cell((b + far, b + far + side)),
            true,
        ),
        (
            "within the band before a",
            cell((a - near - side, a - near)),
            false,
        ),
        (
            "past the band before a",
            cell((a - far - side, a - far)),
            true,
        ),
        ("straddling b", cell((b - side, b + side)), false),
        ("inside the span", cell((a + far, a + far + side)), false),
    ];
    for (what, x, settles) in cases {
        let mut wanting = Wanting::default();
        let past = pair.past_an_end(x, span, band(), &mut wanting);
        assert_eq!(past, settles, "{what}: {x:?}");
        let undecided = what.starts_with("within the band");
        assert_eq!(wanting.undecided().is_some(), undecided, "{what}: {x:?}");
    }
}

/// **A span slower at its end than its pace misses no crossing there**
/// ([`END_REACH`]): a cubic a hundredth as fast at its end as on the
/// whole, crossing the patch from two thousand zeros inside that end to
/// as many past it, either way along. A crossing decided inside the span
/// is the one meeting or is refused, and one past the end is no meeting.
#[test]
fn a_crossing_at_a_slow_end_is_found_or_refused() {
    let slow = Point3::new(0.5, 0.5, 0.0);
    let step = Vec3::new(5e-4, 1.5e-4, 5e-4);
    let net = [
        Point3::new(0.1, 0.2, -0.4),
        slow - step,
        slow,
        slow + step,
        Point3::new(0.9, 0.6, 0.4),
    ];
    let mut read = 0;
    for forward in [true, false] {
        let mut net = net.to_vec();
        if !forward {
            net.reverse();
        }
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0, 1.0], 3);
        let carrier = Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(knots.unwrap(), net, vec![1.0; 5]).unwrap(),
        ));
        // The one crossing: the height is monotone along the carrier.
        let (mut below, mut above) = if forward { (0.0, 1.0) } else { (1.0, 0.0) };
        for _ in 0..100 {
            let mid = (below + above) / 2.0;
            if carrier.eval(mid).z < 0.0 {
                below = mid;
            } else {
                above = mid;
            }
        }
        let (at, speed) = (below, carrier.ders1(below).1.norm());
        let whole = (carrier.eval(1.0) - carrier.eval(0.0)).norm();
        assert!(speed < whole / 100.0, "slow at {at}: {speed:e} of {whole}");
        for gaps in [0.0, 0.5, 20.0, 500.0, 2e3] {
            for inside in [true, false] {
                let gap = gaps * band().zero() / speed;
                let start = if inside { at - gap } else { at + gap };
                let got = crate::NurbsLane::<f64>::certified().chart_meetings(
                    &carrier,
                    (start, 1.0),
                    &flat(),
                    band(),
                );
                let Ok(found) = &got else { continue };
                read += 1;
                let on = |t: f64| (carrier.eval(t) - carrier.eval(at)).norm() <= band().zero();
                let held = match found.as_slice() {
                    [] => gaps < 1.0 || !inside,
                    [one] => gaps > 1.0 && inside && on(one.t),
                    _ => false,
                };
                assert!(held, "{gaps} zeros, inside {inside}: {got:?}");
            }
        }
    }
    assert!(read >= 10, "{read} of 20 answered");
}
