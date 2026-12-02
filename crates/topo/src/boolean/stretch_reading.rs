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
use super::face_reading::{MedialDistance, ball_off_face, distance, reach};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment};
use crate::entity::FaceKey;
use crate::validate::decide;
use geom_brep::curve_face::carrier_distance::{piece_curl, piece_range, slope_along};

/// The most pieces of one run the reading places before it holds: each
/// placement that reads the foot on the trim or in band moves to the
/// next.
const PLACEMENT_TRIES: usize = 8;

/// **Whether the run `window` of `span` holds no point of `face`, save
/// the stretches of the meetings at the span's ends** (module docs).
///
/// # Errors
///
/// [`BooleanError::Escalated`] where a boundary member the pass cannot
/// read reaches the run, its margin the pass's; a kernel fault of the
/// pass's; a ball's or a placement's escalation; a stale face.
pub(super) fn run_off_face<T: Decide + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    span: &Span<'_, T>,
    window: (T, T),
    band: Band,
) -> Result<bool, BooleanError> {
    let Some(rho) = reach(surface) else {
        return Ok(false);
    };
    let (zero, esc) = (band.zero(), band.escalate());
    if zero > 0.25 * esc {
        return Ok(false);
    }
    let Some(boundary) = crate::face_boundary::face_boundary(y, face)? else {
        return Ok(false);
    };
    let (spans, lone) = (boundary.spans(), boundary.lone_points());
    let located = geom_brep::curve_face::located_stretched(span, &spans, &lone, band);
    let carrier = span.carrier();
    let speed = span.speeds().1.get();
    let window = ascending(window);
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
    let escalate = T::from_f64(esc);
    // The pieces of each run, in order; `broken` starts the next run.
    let mut runs: Vec<Vec<(T, T)>> = Vec::new();
    let mut broken = true;
    let roots = cut.pieces(window);
    let walk = geom_core::bisect::bisect(roots, |(a, b)| {
        if cut.ends_own((a, b)) {
            broken = true;
            return Step::Settled;
        }
        let mid = (a + b) * half;
        let ell = geom_core::bisect::reach(span.speeds().1, (a, b));
        let Some((dist, _, normal)) = distance(surface, carrier.eval(mid)) else {
            return Step::Stop(Ok(false));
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
            return Step::Settled;
        }
        let in_reach = match rho {
            MedialDistance::Bounded(rho) => matches!(
                decide("bool_stretch_piece_in_reach", Margin::of(rho - hi), band),
                Ok(Sign::Positive)
            ),
            MedialDistance::Unbounded => true,
        };
        if in_reach && hi.hi() <= 0.5 * esc && cut.clear((a, b)) {
            match runs.last_mut() {
                Some(run) if !broken => run.push((a, b)),
                _ => runs.push(vec![(a, b)]),
            }
            broken = false;
            return Step::Settled;
        }
        let radius = ell + dist.abs() + escalate;
        let foot = distance(surface, carrier.eval(mid)).map(|(_, foot, _)| foot);
        match foot.map(|foot| ball_off_face(y, face, foot, radius, rho, band)) {
            Some(Ok(true)) => {
                broken = true;
                return Step::Settled;
            }
            Some(Ok(false)) | None => {}
            Some(Err(e)) if e.refusal().is_ok() => {}
            Some(Err(e)) => return Step::Stop(Err(e)),
        }
        if ell.hi() > floor {
            return Step::Halve([(a, mid), (mid, b)]);
        }
        Step::Stop(Ok(false))
    });
    match walk {
        Ok(None) => {}
        Ok(Some(answer)) => return answer,
        Err(_) => return Ok(false),
    }
    // Every run off the face, an identity: the first the face may hold
    // answers.
    for run in runs {
        if !run_placed_out(y, face, surface, carrier, run, band)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// A member the pass cannot read, reaching the run: the pair reading's
/// own refusal where it has a margin, and otherwise held.
fn unread(why: BoundaryRefusal) -> Result<bool, BooleanError> {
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
        BoundaryRefusal::Met(MeetKind::Unread(_)) => Ok(false),
    }
}

/// **A run placed once** (module docs): the foot of one of its pieces'
/// middles placed by the face's placement, the longest piece first. `Out`
/// is the run's; `In` holds it; a foot read on the trim or in band moves
/// to the next piece.
fn run_placed_out<T: Decide + Bounds>(
    y: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    mut run: Vec<(T, T)>,
    band: Band,
) -> Result<bool, BooleanError> {
    run.sort_by(|p, q| (q.1 - q.0).abs().hi().total_cmp(&(p.1 - p.0).abs().hi()));
    for (a, b) in run.into_iter().take(PLACEMENT_TRIES) {
        let Some((_, foot, _)) = distance(surface, carrier.eval(geom::mid_param(a, b))) else {
            return Ok(false);
        };
        let held = crate::held::Held::constructed(foot, "the foot of a run within the band");
        match crate::contain::placement_on_carrier(y, face, held, band).map(|(at, _, _)| at) {
            Ok(CurvedPlacement::Trim(Some(FaceContainment::Out))) => return Ok(true),
            Ok(CurvedPlacement::Trim(Some(FaceContainment::In))) => return Ok(false),
            Ok(_) | Err(_) => {}
        }
    }
    Ok(false)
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

impl<T: Decide + Bounds> Cut<T> {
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
        cuts.sort_by(|a, b| a.hi().total_cmp(&b.hi()));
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
