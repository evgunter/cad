//! **Two shared edges as one run through their vertex**: the one mint of
//! [`SharedRun`], which [`super::graph_read`]'s run through a both-shared
//! corner is read under.

use geom_core::Bounds as _;

use super::{
    Band, ChartCurve, Interval, PIECES, Rim, Surface, chart_curve, periodic_axes, pieces_of,
    reach_of, runs_through, whole_turn,
};

/// **Two shared edges are one run on their chart**: [`shared_run`] said
/// so. Nothing else makes one, so a reading that holds it need not ask
/// again.
#[derive(Clone, Copy, Debug)]
pub(super) struct SharedRun(());

/// **Two shared edges read as one run through their vertex on the chart
/// `s`** ([`super::curve_onward`], [`super::OnShared::Both`]): on a chart
/// with no periodic axis any two, else two that each reach under a turn
/// ([`reaches_under_a_turn`]).
///
/// It asks what the chart's copies need: under a turn, a copy of an edge
/// by whole turns is never the edge again, so "the edge in this
/// rectangle" is one arc of it, which [`super::apart`]'s three copies rest
/// on. No kind of surface or carrier is asked. The read edge's row
/// continued past its own span ([`super::through_of`]) is not in the
/// reach read here: that its continuation stays under a turn is the row's
/// kind, a closed form in an angle, capped there.
///
/// An edge past a turn is typed unread at every depth, not split. What
/// the two make together, and where on the chart they are read, is
/// [`super::graph_read`]'s to hold, on the rectangle it reads them in.
///
/// At a scalar whose rows are brackets each reach is the outer range of
/// the bracket's, so an edge whose bracket spans a turn is refused though
/// the edge may not.
pub(super) fn shared_run(s: &Surface<Interval>, e: &Rim, o: &Rim, band: Band) -> Option<SharedRun> {
    (runs_through(s) || [e, o].into_iter().all(|r| reaches_under_a_turn(s, r, band)))
        .then_some(SharedRun(()))
}

/// **Whether an edge's chart curve reaches under a turn on each periodic
/// axis of `s`**: the hull of the row's own boxes over its span, cut as
/// [`super::runs`] cuts it, spans no whole turn ([`whole_turn`]). `false`
/// where the edge has no one chart curve or its range is not bounded.
fn reaches_under_a_turn(s: &Surface<Interval>, r: &Rim, band: Band) -> bool {
    let ([u], Some((_, (t0, t1)))) = (r.uses.as_slice(), r.arc.as_ref()) else {
        return false;
    };
    let Some(curve): Option<ChartCurve> = chart_curve(s, r, u, band) else {
        return false;
    };
    let (t0, t1) = (t0.lo(), t1.hi());
    if !((t1 - t0).is_finite() && t0 < t1) {
        return false;
    }
    let reach = reach_of(pieces_of((t0, t1), PIECES).into_iter().map(|t| curve.at(t)));
    periodic_axes(s)
        .into_iter()
        .zip(reach)
        .all(|(p, (lo, hi))| !p || (lo.is_finite() && hi.is_finite() && !whole_turn(lo, hi)))
}
