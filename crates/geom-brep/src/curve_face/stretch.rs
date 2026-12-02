//! **A boundary meeting's stretch along the span** (C5: a *stretch* is a
//! longest interval of one span nowhere definitely off the other).
//!
//! The span is read against the meeting's cell, the boundary edge's span
//! or the vertex's point, as the curve-pair reading reads a point between
//! two meetings (`curve_pair`'s `stretches`): a point of the span is off
//! an edge where the edge's span reads it off ([`Span::contact`], `None`),
//! and off a vertex where its chord to the vertex is decided past the band
//! (`curve_face_stretch_chord`). From the meeting each way, the span is
//! probed at `escalate/4` along it (at its greatest speed) and at each
//! doubling of that, toward the end it runs to, until a probe reads off;
//! then the last probe read on and that one are bisected until they stand
//! `escalate/4` apart. [`Stretch::within`] runs to the last probe not read
//! off, [`Stretch::reach`] to the first read off: by C5 the meeting's
//! stretch is one run about it, so it holds every probe between the meeting
//! and `within`, and ends before `reach`. A probe that cannot be read
//! (a refusal) is not read off. With no probe read off the stretch runs to
//! that end of the span.
//!
//! A stretch is the cell's alone: another cell's meetings inside it are
//! the reader's to weigh, as C5 has a stretch holding two meetings
//! escalate.

use geom_core::{Band, Decide, Margin, Point3, Sign};

use super::{BoundaryMeeting, OnBoundary};
use crate::curve_pair::{Hit, Span};

/// **A meeting's stretch on the span** (module docs), each run given
/// toward the span's start first, as the span's own parameters.
#[derive(Clone, Copy, Debug)]
pub struct Stretch<T> {
    /// Out to the farthest probe each way not read off the cell: no
    /// reading decides a point of it off.
    pub within: (T, T),
    /// Out to the first probe each way read off the cell, or the span's
    /// end where none is: the stretch lies inside it.
    pub reach: (T, T),
}

/// The most doublings a probe takes from `escalate/4` toward an end: past
/// any span the kernel holds at any band (`2⁶⁴` of `escalate/4`).
const MAX_DOUBLINGS: u32 = 64;

/// **The stretch of the span about `meeting`**, a meeting of the boundary
/// pass ([`super::read`], over `edges` and `lone`): read toward each of the
/// span's ends from the meeting (module docs).
#[must_use]
pub fn stretch<T: Decide>(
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

/// A point decided past the band from the vertex at `v`.
fn chord_off<T: Decide>(q: Point3<T>, v: Point3<T>, band: Band) -> bool {
    matches!(
        geom_core::k_stats::decide("curve_face_stretch_chord", Margin::norm3(q - v), band),
        Ok(Sign::Positive)
    )
}

/// Whether two parameters are one: their difference proved zero.
fn param_same<T: Decide>(s: T, t: T) -> bool {
    geom_core::k_stats::param_order("curve_face_stretch_order", s, t) == Ok(Sign::Zero)
}

/// Whether the fraction `f` is proved below one.
fn below_one<T: Decide>(f: T) -> bool {
    geom_core::k_stats::param_order("curve_face_stretch_order", f, T::one()) == Ok(Sign::Negative)
}

/// **The stretch's run from `from` toward `to`**: the last probe not read
/// off and the first read off, or `to` twice where none short of it is.
fn reach_toward<T: Decide>(
    span: &Span<'_, T>,
    off: &impl Fn(Point3<T>) -> bool,
    from: T,
    to: T,
    band: Band,
) -> (T, T) {
    let carrier = span.carrier();
    let delta = to - from;
    // The probe step, a fraction of the run: `escalate/4` metres at the
    // span's greatest speed.
    let quarter = T::from_f64(band.escalate()) * T::from_f64(0.25);
    let first = quarter / (span.speeds().1.get() * delta.abs());
    let at = |f: T| from + delta * f;
    let (mut on, mut f) = (T::zero(), first);
    for doublings in 0..MAX_DOUBLINGS {
        if !below_one(f) {
            break;
        }
        if off(carrier.eval(at(f))) {
            // `f − on` is `first` doubled `doublings − 1` times (`first`
            // at the first probe): halved that often it is `first`.
            let mut hi = f;
            for _ in 1..doublings {
                let mid = (on + hi) * T::from_f64(0.5);
                if off(carrier.eval(at(mid))) {
                    hi = mid;
                } else {
                    on = mid;
                }
            }
            return (at(on), at(hi));
        }
        on = f;
        f = f + f;
    }
    (to, to)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use geom::Curve3;
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::super::{OnBoundary, located_stretched};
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

    /// REVIEW PROBE: a short span whose true stretch ends between the last
    /// doubling probe and the span's end.
    #[test]
    fn review_short_span_stretch_overruns() {
        let esc = band().escalate();
        let x = Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x()));
        let edges = [(Point3::origin(), Span::new(&x, (0.0, 1.0)))];
        for k in [4u32, 10, 16] {
            let len = 0.25 * esc * f64::from(1u32 << k) * 1.9;
            let sin = esc / (0.6 * len);
            let d = Vec3::new(-f64::sqrt(1.0 - sin * sin), -sin, 0.0);
            let line = Curve3::line(Point3::new(0.5, 0.0, 0.0), geom::stated_direction(d));
            let span = Span::new(&line, (0.0, len));
            let pass = located_stretched(&span, &edges, &[], band());
            eprintln!("k {k} len {len:e} sin {sin:e} meetings {:?} undecided {}", pass.meetings(), pass.undecided().len());
            for m in pass.meetings() {
                if let Some(s) = m.stretch {
                    let end = esc / sin;
                    eprintln!(
                        "  within.1 {:e} reach.1 {:e} true end {:e} span end {:e}; depth at within {:.3} esc",
                        s.within.1, s.reach.1, end, len, s.within.1 * sin / esc
                    );
                }
            }
        }
    }
}
