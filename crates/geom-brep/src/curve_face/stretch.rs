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
//! doubling of that, toward the end it runs to, and at that end itself,
//! until a probe reads off; then the last probe read on and that one are
//! bisected until they stand `escalate/4` apart. [`Stretch::within`] runs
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
    /// reading decides a point of it off (module docs, C5's contract
    /// between probes).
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

/// **The part of `span` near `surface` about the parameters `about`**: a
/// run of the span that holds `about` and every point of the span joined
/// to it by points within twice the band's escalation of the surface.
///
/// Each end of the run is an end of the span, or a point decided past
/// twice the escalation from the surface (`curve_face_near_surface`), read
/// at the probes of a stretch ([`reach_toward`]). Nothing is read between
/// the probes, and nothing rests there: a run of the span within that
/// distance of the surface cannot leave `about` without passing a point
/// where it is not, so the run given holds all of it, and may hold more.
///
/// On a surface with no distance here (a spindle's sheet, a spline) it is
/// the whole span.
#[must_use]
pub(super) fn near_surface<T: Decide>(
    span: &Span<'_, T>,
    surface: &geom::Surface<T>,
    (from, to): (T, T),
    band: Band,
) -> (T, T) {
    let (t0, t1) = super::ascending(span.params());
    let height = |q: Point3<T>| match super::carrier_distance::distance(surface, q) {
        Some((dist, ..)) => Some(dist),
        // A cone's implicit residual is its elevation, the distance itself.
        None => (surface.kind() == geom::SurfaceKind::Cone)
            .then(|| crate::implicit_residual(surface, q)),
    };
    let far = |q: Point3<T>| {
        height(q).is_some_and(|dist| {
            decided_past(
                "curve_face_near_surface",
                Margin::of(dist.abs()).less(band.escalate()),
                band,
            )
        })
    };
    let within = |t: T| t.max(t0).min(t1);
    (
        reach_toward(span, &far, within(from), t0, band).1,
        reach_toward(span, &far, within(to), t1, band).1,
    )
}

/// A point decided past the band from the vertex at `v`.
fn chord_off<T: Decide>(q: Point3<T>, v: Point3<T>, band: Band) -> bool {
    decided_past("curve_face_stretch_chord", Margin::norm3(q - v), band)
}

/// Whether a probe's `margin` is decided past the band: an undecided one is
/// not, and the probe steps on.
fn decided_past<T: Decide, A: geom_core::MarginTerms>(
    name: &'static str,
    margin: Margin<T, A>,
    band: Band,
) -> bool {
    matches!(
        geom_core::k_stats::decide(name, margin, band),
        Ok(Sign::Positive)
    )
}

/// Whether two parameters are one: their difference proved zero.
fn param_same<T: Decide>(s: T, t: T) -> bool {
    crate::curve_pair::compare("curve_face_stretch_order", s, t) == Some(Sign::Zero)
}

/// Whether `s` is proved below `t`.
fn below<T: Decide>(s: T, t: T) -> bool {
    crate::curve_pair::compare("curve_face_stretch_order", s, t) == Some(Sign::Negative)
}

/// The most halvings that close a run between a probe read on and one
/// read off: past any doubling count ([`MAX_DOUBLINGS`]).
const MAX_HALVINGS: u32 = 2 * MAX_DOUBLINGS;

/// **The stretch's run from `from` toward `to`** (module docs): the last
/// probe not read off and the first read off, `escalate/4` apart; or `to`
/// twice where `to` itself, and every probe short of it, reads on.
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
    let quarter = band.escalate_width().at::<T>() * T::from_f64(0.25);
    let first = quarter / (span.speeds().1.get() * delta.abs());
    let at = |f: T| from + delta * f;
    let off_at = |f: T| off(carrier.eval(at(f)));
    // The run from the last probe read on, `on`, to the first read off,
    // `hi`, halved until it is no wider than the step.
    let close = |mut on: T, mut hi: T| {
        for _ in 0..MAX_HALVINGS {
            if !below(first, hi - on) {
                break;
            }
            let mid = (on + hi) * T::from_f64(0.5);
            if off_at(mid) {
                hi = mid;
            } else {
                on = mid;
            }
        }
        (at(on), at(hi))
    };
    let (mut on, mut f) = (T::zero(), first);
    for _ in 0..MAX_DOUBLINGS {
        if !below(f, T::one()) {
            break;
        }
        if off_at(f) {
            return close(on, f);
        }
        on = f;
        f = f + f;
    }
    // The span's end, past the last doubling: read like any probe.
    if off_at(T::one()) {
        return close(on, T::one());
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
}
