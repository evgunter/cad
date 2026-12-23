//! **A shared edge and its next as one run through their vertex**: the
//! one mint of [`StraightRun`], which [`super::graph_read`]'s run through a
//! corner of a shared edge at a straight angle is read under.

use super::{
    Band, Interval, PIECES, Rim, Surface, certified_hi, certified_lo, chart_curve, periodic_axes,
    pieces_of, reach_of, runs_through, whole_turn,
};

/// **A shared edge and its next are one run on their chart**:
/// [`straight_run`] said so. Nothing else makes one, so a reading that
/// holds it need not ask again.
#[derive(Clone, Copy, Debug)]
pub(super) struct StraightRun(());

/// **A shared edge `e` and its next, `o`, read as one run through their
/// vertex on the chart `s`** ([`super::curve_onward`]): on a chart with no
/// periodic axis any two, else two that each reach under a turn
/// ([`reaches_under_a_turn`]). Where `o` is shared too
/// ([`super::OnShared::Both`]) the run is on the shared cell; where it is
/// not ([`super::OnShared::Read`]) the run's part along `o` is past it,
/// read only where [`super::past_read`] admits it.
///
/// **It decides how an unread edge is typed, and no more**: an edge that
/// reaches a turn is typed unread at every depth (`Structural`), where the
/// checks below would refuse its cells one by one, to be split. No kind of
/// surface or carrier is asked. What a run presents rests on the checks on
/// the rectangle it is read in, [`super::graph_read`]'s `clear`,
/// [`super::apart`] and [`super::chart_regular`]: none takes this answer
/// as a premise.
///
/// At a scalar whose rows are brackets each reach is the outer range of
/// the bracket's, so an edge whose bracket spans a turn is refused though
/// the edge may not.
pub(super) fn straight_run(
    s: &Surface<Interval>,
    e: &Rim,
    o: &Rim,
    band: Band,
) -> Option<StraightRun> {
    (runs_through(s) || [e, o].into_iter().all(|r| reaches_under_a_turn(s, r, band)))
        .then_some(StraightRun(()))
}

/// **Whether an edge's chart curve reaches under a turn on each periodic
/// axis of `s`**: the hull of the row's own boxes over its span, cut as
/// [`super::runs`] cuts it, spans no whole turn ([`whole_turn`]). `false`
/// where the edge has no one chart curve or its range is not bounded.
fn reaches_under_a_turn(s: &Surface<Interval>, r: &Rim, band: Band) -> bool {
    let ([u], Some((_, (t0, t1)))) = (r.uses.as_slice(), r.arc.as_ref()) else {
        return false;
    };
    let Some(curve) = chart_curve(s, r, u, band) else {
        return false;
    };
    let (t0, t1) = (certified_lo(*t0), certified_hi(*t1));
    if !((t1 - t0).is_finite() && t0 < t1) {
        return false;
    }
    let reach = reach_of(pieces_of((t0, t1), PIECES).into_iter().map(|t| curve.at(t)));
    periodic_axes(s)
        .into_iter()
        .zip(reach)
        .all(|(p, (lo, hi))| !p || (lo.is_finite() && hi.is_finite() && !whole_turn(lo, hi)))
}
