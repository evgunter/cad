//! **A boundary meeting's stretch along the span** (C5: a *stretch* is a
//! longest interval of one span nowhere definitely off the other).
//!
//! The span is read against the meeting's cell, the boundary edge's span
//! or the vertex's point, as the curve-pair reading reads a point between
//! two meetings (`curve_pair`'s `stretches`): a point of the span is off
//! an edge where the edge's span reads it off ([`Span::contact`], `None`),
//! and off a vertex where its chord to the vertex is decided past the band
//! (`StretchRead::Chord`). From the meeting each way, the span is
//! probed one step along it (at its greatest speed over the run to the end
//! it is probed toward), a step under
//! `escalate/4` ([`STEP`]), and at each doubling of that, toward the end
//! it runs to, and at that end itself, until a probe reads off; then the
//! last probe read on and that one are bisected until they stand no more
//! than a step apart. [`Stretch::within`] runs
//! to the last probe not read off, [`Stretch::reach`] to the first read
//! off. A probe that cannot be read (a refusal) is not read off. Where no
//! probe reads off, the span's end among them, the stretch runs to that
//! end.
//!
//! Between two probes the span is not read, and `within` rests there on
//! C5's contract for the curve-pair reading (`curve_pair::meet`): a run of
//! the span decided off the cell and back on it again is a second stretch,
//! which holds a meeting of its own or escalates. So the meeting's stretch
//! is one run about it: it holds every probe between the meeting and
//! `within`, ends before `reach`, and no point of `within` is decided off
//! the cell where the pass read the span with no refusal.
//!
//! Every probe is a question of the body, recorded as one. `reach` rests
//! on the probe read off, and `within` on the probes before it: over a box,
//! one left undecided may stand off the cell at some member, whose stretch
//! ends short of `within`, so the leaf is not to certify on it.
//!
//! A stretch is the cell's alone: another cell's meetings inside it are
//! the reader's to weigh, as C5 has a stretch holding two meetings
//! escalate.

use geom_core::{Band, Decide, Margin, Point3, Sign};

use super::{BoundaryMeeting, OnBoundary};
use crate::curve_pair::{Hit, Span};

geom_core::decisions! {
    /// How a point stands to a vertex along an edge.
    pub enum StretchRead {
        /// The point stands off the vertex.
        Chord,
        /// Two parameters are one.
        Order,
    }
}

/// **A meeting's stretch on the span** (module docs), each run given
/// toward the span's start first, as the span's own parameters.
#[derive(Clone, Copy, Debug)]
pub struct Stretch<T> {
    /// Out to the farthest probe each way not read off the cell: no
    /// reading decides a point of it off (module docs, C5's contract
    /// between probes).
    pub within: (T, T),
    /// Out to the first probe each way read off the cell, or the span's
    /// end where none is: the stretch lies inside it.
    pub reach: (T, T),
}

/// The most doublings a probe takes from its first step toward an end:
/// past any span the kernel holds at any band (`2⁶⁴` steps).
// work-bound: unspendable — the doublings pass the span's end first
const MAX_DOUBLINGS: u32 = 64;

/// **The probe step, in escalations**, under a quarter of one. A probe
/// stands a whole number of steps along the span, and what it is asked (an
/// edge's contact, a vertex's chord) is decided at one escalation. A span
/// square to what it leaves is as far off it as it has run, so a step
/// dividing the escalation would stand a probe on the threshold, where
/// `f64` rounds to a side and an enclosure straddles. No whole number of
/// steps of `29/128` is one escalation, and a span at a sine `p/q` meets it
/// only where 29 divides `q`.
const STEP: f64 = 29.0 / 128.0;

/// **The stretch of the span about `meeting`**, a meeting of the boundary
/// pass ([`super::read`], over `edges` and `lone`): read toward each of the
/// span's ends from the meeting (module docs).
#[must_use]
pub fn stretch<T: geom::StoresFoot>(
    span: &Span<'_, T>,
    edges: &[(Point3<T>, Span<'_, T>)],
    lone: &[Point3<T>],
    meeting: &BoundaryMeeting<T>,
    band: Band,
) -> Stretch<T> {
    let off = |q: Point3<T>| match meeting.on_boundary {
        OnBoundary::Edge(i, on_b) => {
            let edge = &edges[i].1;
            matches!(edge.contact(q, edge.at(on_b), band), Ok(None))
        }
        OnBoundary::Vertex(i) => chord_off(q, edges[i].0, band),
        OnBoundary::Lone(i) => chord_off(q, lone[i], band),
    };
    let (t0, t1) = span.params();
    let at = span.at(meeting.on_span);
    let toward = |end: T| match meeting.on_span {
        // A meeting at an end has no stretch past it.
        Hit::End(_) if param_same(at, end) => (end, end),
        _ => reach_toward(span, &off, at, end, band),
    };
    let (before, after) = (toward(t0), toward(t1));
    Stretch {
        within: (before.0, after.0),
        reach: (before.1, after.1),
    }
}

/// A point decided past the band from the vertex at `v`: an undecided
/// chord is not, and the probe steps on.
fn chord_off<T: Decide>(q: Point3<T>, v: Point3<T>, band: Band) -> bool {
    matches!(
        geom_core::k_stats::decide(StretchRead::Chord, Margin::norm3(q - v), band),
        Ok(Sign::Positive)
    )
}

/// Whether two parameters are one: their difference proved zero.
fn param_same<T: Decide>(s: T, t: T) -> bool {
    crate::curve_pair::compare(StretchRead::Order, s, t) == Some(Sign::Zero)
}

/// Whether `s` is proved below `t`.
fn below<T: Decide>(s: T, t: T) -> bool {
    crate::curve_pair::compare(StretchRead::Order, s, t) == Some(Sign::Negative)
}

/// **The stretch's run from `from` toward `to`** (module docs): the last
/// probe not read off and the first read off, a step apart at most; or `to`
/// twice where `to` itself, and every probe short of it, reads on.
///
/// The halvings are counted by the doublings that made the run, and the
/// run's width is asked nothing: after the last, a run between two
/// doublings is the step itself, a tie `f64` rounds to a side and an
/// enclosure straddles.
fn reach_toward<T: Decide>(
    span: &Span<'_, T>,
    off: &impl Fn(Point3<T>) -> bool,
    from: T,
    to: T,
    band: Band,
) -> (T, T) {
    let carrier = span.carrier();
    let delta = to - from;
    // The run in metres at the carrier's greatest speed over the run itself
    // (`geom::carrier_speed::speed_sup_between`), not over the whole carrier,
    // and how far along it the next doubling stands.
    let speed = geom::carrier_speed::speed_sup_between(carrier, from, to).get();
    let run = speed * delta.abs();
    let mut reach = band.escalate_width().at::<T>() * T::from_f64(STEP);
    let at = |f: T| from + delta * f;
    let off_at = |f: T| off(carrier.eval(at(f)));
    // The run from the last probe read on, `on`, to the first read off,
    // `hi`, halved `halvings` times.
    let close = |mut on: T, mut hi: T, halvings: u32| {
        for _ in 0..halvings {
            let mid = (on + hi) * T::from_f64(0.5);
            if off_at(mid) {
                hi = mid;
            } else {
                on = mid;
            }
        }
        (at(on), at(hi))
    };
    // After `doublings` of them `reach` is `2^doublings` steps and `on`
    // stands at half that, so the run between them is halved to a step by
    // one fewer. A probe is a share of the run only once it is proved short
    // of its end: a run of no length has none.
    let (mut on, mut doublings) = (T::zero(), 0_u32);
    while doublings < MAX_DOUBLINGS && below(reach, run) {
        let f = reach / run;
        if off_at(f) {
            return close(on, f, doublings.saturating_sub(1));
        }
        on = f;
        reach = reach + reach;
        doublings += 1;
    }
    // The span's end, read like any probe. It is no farther along than the
    // doubling it stands short of, so the same count closes its run to
    // a step or less.
    if off_at(T::one()) {
        return close(on, T::one(), doublings.saturating_sub(1));
    }
    (to, to)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use geom::Curve3;
    use geom_core::k_stats::{Bracket, Verdict};
    use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};

    use super::super::{OnBoundary, located_stretched};
    use super::StretchRead;
    use crate::curve_pair::{Hit, Span, SpanEnd};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **An end's stretch against a straight edge runs about
    /// `escalate/sin θ`**: a line from the middle of the segment `[0, 1]`
    /// on `x` leaves it at the angle `θ`, so it stands within the band of
    /// the edge until `escalate/sin θ` along. The pass reads its start
    /// on the edge, and the stretch holds that point between `within` and
    /// `reach`, which stand at most `escalate/4` apart; the vertices,
    /// half a metre off, meet nothing.
    #[test]
    fn an_ends_stretch_against_a_straight_edge_runs_escalate_over_its_slope() {
        let esc = band().escalate();
        let x = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x()));
        let edges = [(Point3::origin(), Span::new(&x, (0.0, 1.0)))];
        for theta in [1.5, 0.5, 1e-2, 1e-4] {
            let d = Vec3::new(f64::cos(theta), f64::sin(theta), 0.0);
            let line = Curve3::line(Point3::new(0.5, 0.0, 0.0), geom::stated_direction(d));
            let span = Span::new(&line, (0.0, 0.25));
            let pass = located_stretched(&span, &edges, &[], band());
            let [m] = pass.meetings() else {
                panic!(
                    "θ {theta}: one meeting, at the start: {:?}",
                    pass.meetings()
                )
            };
            assert!(
                matches!(m.on_span, Hit::End(SpanEnd::Start))
                    && matches!(m.on_boundary, OnBoundary::Edge(0, Hit::On { .. })),
                "θ {theta}: the start on the edge: {m:?}"
            );
            let s = m.stretch.expect("an end's meeting carries its stretch");
            let end = esc / theta.sin();
            assert!(
                s.within == (0.0, s.within.1)
                    && s.reach.0 == 0.0
                    && s.within.1 <= end * (1.0 + 1e-6)
                    && s.reach.1 >= end * (1.0 - 1e-6)
                    && s.reach.1 - s.within.1 <= 0.25 * esc * (1.0 + 1e-9),
                "θ {theta}: the stretch about escalate/sin θ = {end:e}: {s:?}"
            );
        }
    }

    /// **A vertex's stretch is its chord's**: a line leaving the
    /// segment's start vertex at the angle `θ` meets the vertex and the
    /// edge's end there; the vertex's stretch runs `escalate` along at
    /// every angle, the chord to it decided past the band from there on.
    #[test]
    fn a_vertexs_stretch_is_its_chords() {
        let esc = band().escalate();
        let x = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x()));
        let edges = [(Point3::origin(), Span::new(&x, (0.0, 1.0)))];
        for theta in [1.5, 1e-2] {
            let d = Vec3::new(f64::cos(theta), f64::sin(theta), 0.0);
            let line = Curve3::line(Point3::origin(), geom::stated_direction(d));
            let span = Span::new(&line, (0.0, 0.25));
            let pass = located_stretched(&span, &edges, &[], band());
            let s = pass
                .meetings()
                .iter()
                .find(|m| matches!(m.on_boundary, OnBoundary::Vertex(0)))
                .and_then(|m| m.stretch)
                .unwrap_or_else(|| {
                    panic!("θ {theta}: the vertex's meeting: {:?}", pass.meetings())
                });
            assert!(
                s.within.1 <= esc * (1.0 + 1e-6)
                    && s.reach.1 >= esc * (1.0 - 1e-6)
                    && s.reach.1 - s.within.1 <= 0.25 * esc * (1.0 + 1e-9),
                "θ {theta}: the vertex's stretch about escalate: {s:?}"
            );
        }
    }

    /// **`within` stops short of a point decided off, the span's end
    /// among them** (review of PR 8039): a line from the edge's middle,
    /// at a slope whose stretch runs past the last doubling probe but not
    /// to the span's end, which stands `1.5·escalate` off the edge. Each
    /// span is `1.9` doublings of the step long, so its last doubling
    /// probe reads on. Red where the end is not probed: `within` runs to
    /// the span's end.
    #[test]
    fn within_stops_short_of_a_point_decided_off() {
        let esc = band().escalate();
        let x = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x()));
        let edges = [(Point3::origin(), Span::new(&x, (0.0, 1.0)))];
        // Each span stays on the edge, which runs half a metre past the
        // start: the longest at the coarsest band is dropped.
        let spans: Vec<f64> = [4, 10, 16, 20]
            .into_iter()
            .map(|k| 1.9 * 0.25 * esc * f64::powi(2.0, k))
            .filter(|&len| len < 0.4)
            .collect();
        assert!(
            spans.len() >= 3,
            "the row reads three spans or more: {spans:?}"
        );
        for len in spans {
            let sin = 1.5 * esc / len;
            let d = Vec3::new(f64::sqrt(1.0 - sin * sin), -sin, 0.0);
            let line = Curve3::line(Point3::new(0.5, 0.0, 0.0), geom::stated_direction(d));
            let span = Span::new(&line, (0.0, len));
            let pass = located_stretched(&span, &edges, &[], band());
            let s = pass.meetings()[0]
                .stretch
                .expect("an end's meeting carries its stretch");
            assert!(
                s.within.1 < len && s.within.1 * sin <= esc * (1.0 + 1e-6),
                "span {len:e}: within stops where the span leaves the band, at most {:e}: {s:?}",
                esc / sin
            );
        }
    }

    /// What a run asks, in order, and the questions it leaves undecided:
    /// along a line that leaves a segment's middle at the sine `sin`, to its
    /// parameter `to`, by the segment's contact and by the chord from where
    /// it starts.
    fn asked<T: geom::StoresFoot>(
        (sin, cos): (f64, f64),
        to: f64,
    ) -> (Vec<Verdict>, Vec<Option<geom_core::Predicate>>) {
        let line = |dir| {
            Curve3::line(Point3::origin(), geom::stated_direction(dir))
                .fixture_at::<T>(geom_core::lift::Embed)
        };
        let (line, x) = (line(Vec3::new(cos, sin, 0.0)), line(Vec3::unit_x()));
        let edge = Span::new(&x, (T::from_f64(-1.0), T::one()));
        let (at, to) = (T::zero(), T::from_f64(to));
        let span = Span::new(&line, (at, to));
        let contact = |q| matches!(edge.contact(q, T::zero(), band()), Ok(None));
        let chord = |q| super::chord_off(q, Point3::origin(), band());
        let bracket = Bracket::open();
        for end in [at, to] {
            let _ = super::reach_toward(&span, &contact, at, end, band());
            let _ = super::reach_toward(&span, &chord, at, end, band());
        }
        let recorded = bracket.finish();
        let undecided = recorded.escalations.iter();
        (
            recorded.verdicts,
            undecided.map(|e| e.source.predicate).collect(),
        )
    }

    /// **A run asks the same questions at `f64` and at a point
    /// `Interval`**: spans that leave an edge square and at the sine `3/5`,
    /// each way, the shortest read off first at its end, and the run of no
    /// length toward the end the line starts at. Red where the halving asks
    /// whether the run is wider than the step; where the step is a quarter
    /// of the escalation, whose fourth probe on a square span stands on the
    /// threshold; and where a run of no length is divided by.
    #[test]
    fn a_run_asks_alike_at_f64_and_at_a_point_interval() {
        let esc = band().escalate();
        for slope in [(1.0, 0.0), (0.6, 0.8)] {
            for to in [0.5, 0.3, -0.7, 1.75 * esc] {
                let (plain, boxed) = (asked::<f64>(slope, to), asked::<Interval>(slope, to));
                assert!(
                    plain
                        .0
                        .iter()
                        .any(|v| v.predicate == StretchRead::Chord.erased()),
                    "slope {slope:?} to {to:e}: a probe reads the chord"
                );
                assert_eq!(
                    plain, boxed,
                    "slope {slope:?} to {to:e}: the lanes ask alike"
                );
            }
        }
    }

    /// **Over a box whose members leave the vertex at different places, the
    /// stretch's undecided probe stays on the record.** A line starts from
    /// anywhere within half an escalation of the vertex, so its chord at a
    /// probe is off at some members and not at others. `within` runs past
    /// that probe, which is right for the members still on, and a leaf over
    /// the box must not certify on it. Red where the search drops its
    /// undecided probes.
    #[test]
    fn a_box_whose_members_part_over_the_stretch_escalates() {
        let esc = band().escalate();
        let line = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_y()))
            .fixture_at::<Interval>(geom_core::lift::Embed);
        let span = Span::new(&line, (Interval::zero(), Interval::one()));
        let vertex = Point3::new(
            Interval::zero(),
            Interval::from_bounds(-0.5 * esc, 0.5 * esc),
            Interval::zero(),
        );
        let chord = |q| super::chord_off(q, vertex, band());
        let bracket = Bracket::open();
        let _ = super::reach_toward(&span, &chord, Interval::zero(), Interval::one(), band());
        let undecided = bracket.finish().escalations;
        assert!(
            undecided
                .iter()
                .any(|e| e.source.predicate == Some(StretchRead::Chord.erased())),
            "a probe the members part over is left undecided on the record: {undecided:?}"
        );
    }

    /// **And so does an edge's.** A line leaves the middle of an edge at a
    /// sine that runs from 0.55 to 0.65 over the box, so some probe stands
    /// off the edge at one member and on it at another. What the probe asks
    /// is the edge's contact, by [`super::stretch`] itself. Red where that
    /// contact is asked off the record.
    #[test]
    fn a_box_whose_members_part_over_an_edges_stretch_escalates() {
        let about = |x: f64| match x {
            0.6 => Interval::from_bounds(0.55, 0.65),
            x => Interval::from_f64(x),
        };
        let line = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: geom::stated_direction(Vec3::new(0.8, 0.6, 0.0)).fixture_at(about),
        });
        let x = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x()))
            .fixture_at::<Interval>(geom_core::lift::Embed);
        let (zero, one) = (Interval::zero(), Interval::one());
        let edges = [(
            Point3::origin() - Vec3::unit_x(),
            Span::new(&x, (-one, one)),
        )];
        let span = Span::new(&line, (zero, one));
        let pass = located_stretched(&span, &edges, &[], band());
        let [meeting] = pass.meetings() else {
            panic!("one meeting, at the start: {:?}", pass.meetings())
        };
        let bracket = Bracket::open();
        let _ = super::stretch(&span, &edges, &[], meeting, band());
        let undecided = bracket.finish().escalations;
        assert!(
            !undecided.is_empty(),
            "a probe the members part over is left undecided on the record"
        );
    }
}
