//! **A stretch of a span within the band of a face's carrier, read
//! against the face's trim** (C5's curve × face clause,
//! `crates/geom-brep/README.md`): the one reading of a run of the span
//! that the face's boundary reaches, shared by the off-face reading
//! ([`super::carrier_touch::off_face`]), the face reading's windows
//! ([`super::face_reading::window_off_face`]) and an end's meeting by its
//! run ([`super::face_reading::joined_on_face`]), wherever the boundary
//! reaches a cluster's ball.
//!
//! The face's side of the run is read at the span's meetings with the
//! face's boundary and between them, never point by point:
//!
//! - **The boundary pass** ([`geom_brep::curve_face::located_stretched`])
//!   reads the span against each boundary cell, each meeting at a span
//!   end carrying its stretch ([`geom_brep::curve_face::stretch`]), and a
//!   meeting strictly inside the span reads its own. A member the pass
//!   cannot read whose window reaches the run escalates as the pair
//!   reading's own refusal.
//! - **An end's piece**: the run from a span end to the farthest
//!   [`Stretch::within`] of the meetings at that end is the end's, where
//!   no meeting strictly inside the span lies inside that end's reach (a
//!   second meeting in one stretch, which C5 escalates: the piece is then
//!   no end's, and the reading holds it).
//! - **Every other piece** is cut at each meeting's stretch and read by
//!   bisection: a piece clear of the carrier holds no meeting; a piece
//!   within half the band's escalation of the carrier and clear of every
//!   meeting's [`Stretch::within`] joins a run of such pieces, and the
//!   run is placed once, at the foot of one of its points, by the face's
//!   placement; a piece whose ball the face's placement certifies off it
//!   holds no point of it ([`super::face_reading::ball_off_face`]); any
//!   other is halved down to the tangency floor, where the reading holds.
//!
//! # Why one placement reads a run (the soundness step)
//!
//! Let `d(q)` be a point's distance from the carrier `S`, `∂` the face's
//! boundary curves, `ε` the band's zero and `Kε` its escalation, `ρ` the
//! carrier's reach. **A point within the band of the carrier, and past the
//! band from every boundary curve, keeps its side of the trim**: where
//! `d(q) + ε < dist(q, ∂)` and `d(q) < ρ`, the foot of `q` on `S` is
//! unique and lies farther than `ε` from every boundary curve, so farther
//! than `0` from the face's trim on `S`, which every boundary curve stands
//! within `ε` of. Along a run every point of which satisfies it, the foot
//! moves continuously on `S` and never meets the trim, so it stays on one
//! side: one foot's placement is the run's.
//!
//! The run's pieces satisfy it. Each lies within `Kε/2` of the carrier
//! (the upper end of `|d|`'s range over it,
//! `geom_brep::curve_face::carrier_distance::piece_range`), and `ρ` is
//! decided past that. Each point of it lies past the band from every
//! boundary curve, by more than `3Kε/4`:
//!
//! - outside every meeting's stretch, by the pass: C5's curve-pair
//!   reading reports every stretch of the span against a boundary edge as
//!   the one meeting it holds, so a point in no stretch is decided off the
//!   edge, past `Kε`; and a vertex the span does not meet is decided off
//!   it;
//! - between a meeting's [`Stretch::within`] and its [`Stretch::reach`],
//!   by the probe at `reach` read off past `Kε`, which stands within
//!   `Kε/4` of every point there.
//!
//! So `dist(q, ∂) > 3Kε/4 ≥ Kε/2 + ε ≥ d(q) + ε` wherever `ε ≤ Kε/4`,
//! which the reading checks of its band. Where a run's placement reads
//! the foot on the trim or in band, which a point of the run past the band
//! from the boundary should not read, another piece of the run is placed.
//!
//! A carrier with no closed-form distance and foot (a cone, a spline)
//! reads no run, and the reading holds.

use geom_brep::curve_face::stretch::Stretch;
use geom_brep::curve_face::{BoundaryMeeting, BoundaryRefusal, Located};
use geom_brep::curve_pair::{Hit, MeetKind, Span, SpanEnd};
use geom_core::bisect::Step;
use geom_core::{Band, Bounds, Decide, Margin, Sign};

use super::BooleanError;
use super::face_reading::{MedialDistance, distance, reach};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment};
use crate::entity::FaceKey;
use crate::validate::decide;
use geom_brep::curve_face::carrier_distance::{piece_curl, piece_range, slope_along};

/// The most pieces of one run the reading places before it holds: each
/// placement that reads the foot on the trim or in band moves to the
/// next.
const PLACEMENT_TRIES: usize = 8;

/// **What a piece of a run is to the face** ([`read_run`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    /// Inside the stretch of a meeting at a span end: the end's.
    End,
    /// Inside the stretch of a meeting of the span with the boundary
    /// that is not an end's piece: that meeting's, on the face's edge.
    Meeting,
    /// Clear of the carrier past the band: no meeting.
    Clear,
    /// In a run placed `Out` of the face.
    Out,
    /// In a run placed `In` the face.
    In,
    /// In a run no placement read `In` or `Out`.
    Unplaced,
}

/// **A run read against the face's trim** ([`read_run`]): its pieces,
/// ascending, each with its [`Side`].
pub(super) struct RunRead<T> {
    pieces: Vec<((T, T), Side)>,
}

impl<T: Decide> RunRead<T> {
    /// Whether the run holds no point of the face, save the stretches of
    /// the meetings at the span's ends.
    pub(super) fn off_face(&self) -> bool {
        self.pieces
            .iter()
            .all(|(_, side)| matches!(side, Side::End | Side::Clear | Side::Out))
    }

    /// The side of the piece holding `t`, where one is decided to hold
    /// it; `None` past the run.
    pub(super) fn side_at(&self, t: T) -> Option<Side> {
        self.pieces
            .iter()
            .find(|((a, b), _)| !before(t, *a) && !before(*b, t))
            .map(|&(_, side)| side)
    }
}

/// **Whether the run `window` of `span` holds no point of `face`, save
/// the stretches of the meetings at the span's ends** ([`read_run`]).
///
/// # Errors
///
/// [`read_run`]'s.
pub(super) fn run_off_face<T: Decide + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    window: (T, T),
    band: Band,
) -> Result<bool, BooleanError> {
    Ok(read_run(y, face, surface, span, window, band)?.is_some_and(|run| run.off_face()))
}

/// **The run `window` of `span` read against `face`'s trim** (module
/// docs), over its part on the span; `None` where a piece is not read
/// down to the tangency floor, and on a carrier with no distance here.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where a boundary member the pass cannot
/// read reaches the run, its margin the pass's; a kernel fault of the
/// pass's; a ball's escalation; a stale face.
pub(super) fn read_run<T: Decide + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    window: (T, T),
    band: Band,
) -> Result<Option<RunRead<T>>, BooleanError> {
    let Some(rho) = reach(surface) else {
        return Ok(None);
    };
    let (zero, esc) = (band.zero(), band.escalate());
    if zero > 0.25 * esc {
        return Ok(None);
    }
    let (t0, t1) = ascending(span.params());
    let (lo, hi) = ascending(window);
    let window = (later(lo, t0), earlier(hi, t1));
    if !before(window.0, window.1) {
        return Ok(Some(RunRead { pieces: Vec::new() }));
    }
    let Some(boundary) = crate::face_boundary::face_boundary(y, face)? else {
        return Ok(None);
    };
    let (spans, lone) = (boundary.spans(), boundary.lone_points());
    let located = geom_brep::curve_face::located_stretched(span, &spans, &lone, band);
    let carrier = span.carrier();
    let speed = span.speeds().1.get();
    if let Some(u) = located.undecided_over(window, speed, band) {
        return unread(u.why);
    }
    let cut = Cut::of(span, &located, &spans, &lone, band);
    let bend = geom::carrier_speed::curvature_hi(carrier);
    let parting = match rho {
        MedialDistance::Bounded(rho) => rho,
        MedialDistance::Unbounded if geom_core::is_finite_length(bend) => T::one() / bend,
        MedialDistance::Unbounded => T::zero(),
    };
    let floor = geom_core::bisect::tangency_floor(parting, esc).hi();
    let half = T::from_f64(0.5);
    let escalate = T::from_f64(band.escalate());
    // Each piece in order, with its side or the run it joins; `broken`
    // starts the next run.
    let mut pieces: Vec<((T, T), Result<Side, usize>)> = Vec::new();
    let mut runs = 0usize;
    let mut broken = true;
    let walk = geom_core::bisect::bisect(cut.pieces(window), |(a, b)| {
        let mut settle = |side: Result<Side, usize>| {
            pieces.push(((a, b), side));
            Step::Settled
        };
        if cut.ends_own((a, b)) {
            broken = true;
            return settle(Ok(Side::End));
        }
        let mid = (a + b) * half;
        let ell = geom_core::bisect::reach(span.speeds().1, (a, b));
        let Some((dist, foot, normal)) = distance(surface, carrier.eval(mid)) else {
            return Step::Stop(Ok(()));
        };
        let curl = piece_curl(rho, bend, dist, ell, |axis_gap| {
            matches!(
                decide("bool_stretch_piece_off_axis", Margin::of(axis_gap), band),
                Ok(Sign::Positive)
            )
        });
        let (lo, hi) = piece_range(dist, slope_along(normal, carrier.deriv(mid)), ell, curl);
        if let Ok(Sign::Positive) = decide("bool_stretch_piece_clear", Margin::of(lo), band) {
            broken = true;
            return settle(Ok(Side::Clear));
        }
        if cut.meeting_owns((a, b)) {
            broken = true;
            return settle(Ok(Side::Meeting));
        }
        let in_reach = match rho {
            MedialDistance::Bounded(rho) => matches!(
                decide("bool_stretch_piece_in_reach", Margin::of(rho - hi), band),
                Ok(Sign::Positive)
            ),
            MedialDistance::Unbounded => true,
        };
        // Within half the escalation of the carrier and past the band
        // from the boundary (module docs), or about a disc of the carrier
        // no boundary member reaches: the face's side holds over it.
        let joins = (in_reach && hi.hi() <= 0.5 * esc && cut.clear((a, b)))
            || match super::face_reading::ball_clear_of_boundary(
                y,
                face,
                foot,
                ell + dist.abs() + escalate,
                rho,
                band,
            ) {
                Ok(clear) => clear,
                Err(e) if e.refusal().is_ok() => false,
                Err(e) => return Step::Stop(Err(e)),
            };
        if joins {
            if broken {
                runs += 1;
            }
            broken = false;
            return settle(Err(runs - 1));
        }
        if ell.hi() > floor {
            return Step::Halve([(a, mid), (mid, b)]);
        }
        Step::Stop(Ok(()))
    });
    match walk {
        Ok(None) => {}
        Ok(Some(Ok(()))) | Err(_) => return Ok(None),
        Ok(Some(Err(e))) => return Err(e),
    }
    let mut sides = Vec::with_capacity(runs);
    for run in 0..runs {
        let members = pieces
            .iter()
            .filter(|(_, side)| *side == Err(run))
            .map(|&(piece, _)| piece)
            .collect();
        sides.push(run_side(y, face, surface, carrier, members, band)?);
    }
    Ok(Some(RunRead {
        pieces: pieces
            .into_iter()
            .map(|(piece, side)| (piece, side.unwrap_or_else(|run| sides[run])))
            .collect(),
    }))
}

/// A member the pass cannot read, reaching the run: the pair reading's
/// own refusal where it has a margin, and otherwise held.
fn unread<R>(why: BoundaryRefusal) -> Result<Option<R>, BooleanError> {
    match why {
        BoundaryRefusal::Met(MeetKind::Fault { what }) => {
            Err(BooleanError::ClassificationInvariant { what })
        }
        BoundaryRefusal::Escalated(diag)
        | BoundaryRefusal::Met(MeetKind::Escalated(diag) | MeetKind::Touch(diag)) => {
            Err(BooleanError::Escalated {
                decision: super::BooleanDecision::Crossing(
                    geom_brep::edge_crossing::CrossingDecision::OnEdge,
                ),
                diag,
            })
        }
        BoundaryRefusal::Met(MeetKind::Unread(_)) => Ok(None),
    }
}

/// **A run placed once** (module docs): the foot of one of its pieces'
/// middles placed by the face's placement, the longest piece first, `In`
/// or `Out`; a foot read on the trim or in band moves to the next piece.
///
/// # Errors
///
/// A stale face.
fn run_side<T: Decide>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    mut run: Vec<(T, T)>,
    band: Band,
) -> Result<Side, BooleanError> {
    run.sort_by(|p, q| order((q.1 - q.0).abs(), (p.1 - p.0).abs()));
    for (a, b) in run.into_iter().take(PLACEMENT_TRIES) {
        let Some((_, foot, _)) = distance(surface, carrier.eval(geom::mid_param(a, b))) else {
            return Ok(Side::Unplaced);
        };
        let held = crate::held::Held::constructed(foot, "the foot of a run within the band");
        match crate::contain::placement_on_carrier(y, face, held, band).map(|(at, _, _)| at) {
            Ok(CurvedPlacement::Trim(Some(FaceContainment::Out))) => return Ok(Side::Out),
            Ok(CurvedPlacement::Trim(Some(FaceContainment::In))) => return Ok(Side::In),
            Err(crate::contain::ContainError::StaleFace(face)) => {
                crate::contain::driver_face_stale(face)
            }
            Ok(_) | Err(_) => {}
        }
    }
    Ok(Side::Unplaced)
}

/// **The pass's meetings as the reading cuts the span by them**: each
/// end's piece, and every meeting's [`Stretch::within`], ascending.
struct Cut<T> {
    /// Each span end's piece, ascending: the end's where `Some`.
    ends: [Option<(T, T)>; 2],
    /// Each meeting's `within`, ascending.
    within: Vec<(T, T)>,
    /// Each meeting's `reach`, ascending, its ends cut at.
    reach: Vec<(T, T)>,
}

impl<T: Decide> Cut<T> {
    fn of(
        span: &Span<'_, T>,
        located: &Located<T>,
        spans: &[(geom_core::Point3<T>, Span<'_, T>)],
        lone: &[geom_core::Point3<T>],
        band: Band,
    ) -> Self {
        let stretched: Vec<(BoundaryMeeting<T>, Stretch<T>)> = located
            .meetings()
            .iter()
            .map(|m| {
                let s = m.stretch.unwrap_or_else(|| {
                    geom_brep::curve_face::stretch::stretch(span, spans, lone, m, band)
                });
                (*m, s)
            })
            .collect();
        let inside: Vec<T> = stretched
            .iter()
            .filter_map(|(m, _)| match m.on_span {
                Hit::On { t, .. } => Some(t),
                Hit::End(_) => None,
            })
            .collect();
        let (t0, t1) = span.params();
        let end = |which: SpanEnd| {
            let at = if which == SpanEnd::Start { t0 } else { t1 };
            let mut piece: Option<(T, T)> = None;
            let mut reach = at;
            for (m, s) in &stretched {
                if !matches!(m.on_span, Hit::End(e) if e == which) {
                    continue;
                }
                let (w, r) = if which == SpanEnd::Start {
                    (s.within.1, s.reach.1)
                } else {
                    (s.within.0, s.reach.0)
                };
                let p = piece.map_or(w, |(_, far)| farther(at, far, w));
                piece = Some((at, p));
                reach = farther(at, reach, r);
            }
            // A meeting strictly inside the span within the end's reach
            // is a second meeting of its stretch: no end's piece.
            let held = inside.iter().any(|&t| strictly_between(at, t, reach));
            piece.filter(|_| !held).map(ascending)
        };
        Self {
            ends: [end(SpanEnd::Start), end(SpanEnd::Stop)],
            within: stretched.iter().map(|(_, s)| ascending(s.within)).collect(),
            reach: stretched.iter().map(|(_, s)| ascending(s.reach)).collect(),
        }
    }

    /// The window cut at every end's piece and stretch end inside it.
    fn pieces(&self, (lo, hi): (T, T)) -> Vec<(T, T)> {
        let mut cuts: Vec<T> = self
            .ends
            .iter()
            .flatten()
            .chain(&self.within)
            .chain(&self.reach)
            .flat_map(|&(a, b)| [a, b])
            .filter(|&t| strictly_between(lo, t, hi))
            .collect();
        cuts.sort_by(|&a, &b| order(a, b));
        let mut out = Vec::with_capacity(cuts.len() + 1);
        let mut from = lo;
        for t in cuts {
            if before(from, t) {
                out.push((from, t));
                from = t;
            }
        }
        out.push((from, hi));
        out
    }

    /// Whether the piece lies inside an end's piece.
    fn ends_own(&self, (a, b): (T, T)) -> bool {
        self.ends
            .iter()
            .flatten()
            .any(|&(lo, hi)| !before(a, lo) && !before(hi, b))
    }

    /// Whether the piece lies inside a meeting's `within`.
    fn meeting_owns(&self, (a, b): (T, T)) -> bool {
        self.within
            .iter()
            .any(|&(lo, hi)| !before(a, lo) && !before(hi, b))
    }

    /// Whether the piece meets no meeting's `within` but at its ends.
    fn clear(&self, (a, b): (T, T)) -> bool {
        self.within
            .iter()
            .all(|&(lo, hi)| !before(lo, b) || !before(a, hi))
    }
}

/// A run's parameters, ascending.
fn ascending<T: Decide>((a, b): (T, T)) -> (T, T) {
    if before(b, a) { (b, a) } else { (a, b) }
}

/// Of `s` and `t`, the one not proved after the other.
fn earlier<T: Decide>(s: T, t: T) -> T {
    if before(t, s) { t } else { s }
}

/// Of `s` and `t`, the one not proved before the other.
fn later<T: Decide>(s: T, t: T) -> T {
    if before(s, t) { t } else { s }
}

/// `s` against `t`, where their order is proved; equal otherwise.
fn order<T: Decide>(s: T, t: T) -> core::cmp::Ordering {
    if before(s, t) {
        core::cmp::Ordering::Less
    } else if before(t, s) {
        core::cmp::Ordering::Greater
    } else {
        core::cmp::Ordering::Equal
    }
}

/// Whether `s` is proved before `t`.
fn before<T: Decide>(s: T, t: T) -> bool {
    geom_core::k_stats::param_order("bool_stretch_order", s, t) == Ok(Sign::Negative)
}

/// Whether `t` lies strictly between `a` and `b`, in either order.
fn strictly_between<T: Decide>(a: T, t: T, b: T) -> bool {
    (before(a, t) && before(t, b)) || (before(b, t) && before(t, a))
}

/// Of `p` and `q`, the farther from `from`.
fn farther<T: Decide>(from: T, p: T, q: T) -> T {
    if before((q - from).abs(), (p - from).abs()) {
        p
    } else {
        q
    }
}
