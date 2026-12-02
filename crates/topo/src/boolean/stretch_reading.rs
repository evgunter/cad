//! **A stretch of a span within the band of a face's carrier, read
//! against the face's trim** (C5's curve × face clause,
//! `crates/geom-brep/README.md`): the one reading of a run of the span
//! that the face's boundary reaches, shared by the off-face reading
//! ([`super::carrier_touch::off_face`], which the face reading's windows
//! read too) and an end's meeting by its run
//! ([`super::face_reading::joined_on_face`]), wherever the boundary
//! reaches a cluster's ball. The run is walked by the off-face reading's
//! one walk ([`super::carrier_touch::Walk::read_run`]); this module is
//! what the walk makes of each piece.
//!
//! The face's side of the run is read at the span's meetings with the
//! face's boundary and between them:
//!
//! - **The boundary pass** ([`geom_brep::curve_face::located_stretched`])
//!   reads the span against each boundary cell, each meeting carrying its
//!   stretch ([`geom_brep::curve_face::stretch`]). A member the pass
//!   cannot read whose window reaches the run leaves the run unread, with
//!   the pass's own why ([`RunOutcome::Unread`]).
//! - **An end's piece**: the run from a span end to the farthest
//!   [`Stretch::within`] of the meetings at that end is the end's, where
//!   no other meeting (one strictly inside the span, or one at the other
//!   end) lies inside that end's reach: a second meeting in one stretch,
//!   which C5 escalates, leaves the piece no end's, and the reading holds
//!   it.
//! - **Every other piece** is cut at each meeting's stretch and read by
//!   the walk: a piece clear of the carrier past the band holds no
//!   meeting ([`Side::Clear`]); a piece inside a meeting's `within` is
//!   that meeting's ([`Side::Meeting`]); a piece decided within the band's
//!   zero of the carrier and proved outside every meeting's `within` joins
//!   a run of such pieces, the run placed once at the foot of one of its
//!   pieces' middles. Any other is halved down to the tangency floor,
//!   where the reading holds: a run that leaves the band of the carrier
//!   beside the boundary is not read.
//!
//! # Why one placement reads a run (the soundness step)
//!
//! Let `d(q)` be a point's distance from the carrier `S`, `∂` the face's
//! boundary curves, `ε` the band's zero and `Kε` its escalation, `ρ` the
//! carrier's reach. **A point within the band of the carrier, and past the
//! band from every boundary curve, keeps its side of the trim**: where
//! `d(q) + ε < dist(q, ∂)` and `d(q) < ρ`, the foot of `q` on `S` is
//! unique and lies farther than `ε` from every boundary curve, so off the
//! face's trim on `S`, which every boundary curve stands within `ε` of.
//! Along a run every point of which satisfies it, the foot moves
//! continuously on `S` and never meets the trim, so it stays on one side:
//! one foot's placement is the run's.
//!
//! What the code decides of a run's piece, and why it gives the step:
//!
//! - `d ≤ ε` over the piece: the upper end of `|d|`'s range over it
//!   (`geom_brep::curve_face::carrier_distance::piece_range`) decided in
//!   the band's zero (`bool_stretch_piece_on`), and `ρ` decided past it
//!   (`bool_stretch_piece_in_reach`).
//! - `dist(q, ∂) > 3Kε/4` at each point of it: the piece is proved outside
//!   every meeting's `within` (the order of its ends against each
//!   `within`'s, proved). Past a meeting's `reach` the point is in no
//!   stretch of that cell, so the pass decided it off the cell past `Kε`
//!   (C5: every stretch of the span against a boundary edge holds the one
//!   meeting the pass reports, or the pass refused it; a vertex the span
//!   does not meet is decided off it). Between `within` and `reach` it
//!   stands within `Kε/4` of the probe at `reach`, read off past `Kε`.
//!
//! So `d(q) + ε ≤ 2ε < 3Kε/4 < dist(q, ∂)` wherever `ε ≤ Kε/4`, which the
//! reading checks of its band. Where a run's placement reads the foot on
//! the trim or in band, which a foot past the band from the boundary
//! should not read, another piece of the run is placed, up to
//! [`PLACEMENT_TRIES`]; a placement that faults fails loud.
//!
//! A carrier with no closed-form distance and foot (a cone, a spline)
//! reads no run, and the reading holds.

use geom_brep::curve_face::stretch::Stretch;
use geom_brep::curve_face::{BoundaryMeeting, BoundaryRefusal, ascending};
use geom_brep::curve_pair::{Hit, MeetKind, Span, SpanEnd, compare};
use geom_core::{Band, Decide, Margin, Sign};

use super::BooleanError;
use super::carrier_touch::{Piece, Visit};
use super::face_reading::{MedialDistance, distance};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment};
use crate::entity::FaceKey;
use crate::validate::decide;

/// The most pieces of one run the reading places before it holds: each
/// placement that reads the foot on the trim or in band moves to the
/// next.
const PLACEMENT_TRIES: usize = 8;

/// **What a piece of a run is to the face** ([`RunOutcome::Read`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    /// Inside the stretch of a meeting at a span end: the end's.
    End,
    /// Inside the `within` of a meeting of the span with the boundary
    /// that is no end's piece: that meeting's, on the face's boundary.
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

/// **A run read against the face's trim**: its pieces, ascending, each
/// with its [`Side`].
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

    /// The side of the piece holding `t`, where one is proved to hold it;
    /// `None` past the run, or where no piece is proved to.
    pub(super) fn side_at(&self, t: T) -> Option<Side> {
        self.pieces
            .iter()
            .find(|(piece, _)| holds(*piece, (t, t)))
            .map(|&(_, side)| side)
    }
}

/// **What the run reading answers** ([`super::carrier_touch::Walk::read_run`]).
pub(super) enum RunOutcome<T> {
    /// Every piece read.
    Read(RunRead<T>),
    /// A piece not read down to the tangency floor, or a carrier or band
    /// the reading does not read.
    Held,
    /// A boundary member the pass could not read reaches the run: the
    /// pass's own why.
    Unread(BoundaryRefusal),
}

impl<T: Decide> RunOutcome<T> {
    /// Whether the run holds no point of the face, save the stretches of
    /// the meetings at the span's ends; an unread or held run may hold one.
    pub(super) fn off_face(&self) -> bool {
        matches!(self, Self::Read(run) if run.off_face())
    }
}

/// **What the cut makes a root of the walk** ([`RunWalk::roots`]): where
/// it lies against the meetings' stretches, by the order of the cut's
/// points alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Class {
    /// Inside an end's piece: the end's, not walked.
    End,
    /// Inside a meeting's `within`, and no end's: that meeting's where
    /// the walk does not read it clear of the carrier.
    Meeting,
    /// Outside every meeting's `within`: read by the run rule.
    Free,
}

/// **The run reading's state over one walk**: the pass's cut, and each
/// piece read with its side or the run it joins.
pub(super) struct RunWalk<T> {
    cut: Cut<T>,
    window: (T, T),
    rho: MedialDistance<T>,
    band: Band,
    pieces: Vec<((T, T), Result<Side, usize>)>,
    runs: usize,
    broken: bool,
}

impl<T: geom_brep::ScalarLanes> RunWalk<T> {
    /// **The reading's set-up** (module docs): the window's part on the
    /// span, the boundary pass with its stretches and the cut it makes;
    /// or the outcome where there is nothing to walk.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] for a kernel fault of the
    /// pass's; a stale face.
    pub(super) fn new(
        y: &Body<T>,
        face: FaceKey,
        span: &Span<'_, T>,
        window: (T, T),
        rho: MedialDistance<T>,
        band: Band,
    ) -> Result<Result<Self, RunOutcome<T>>, BooleanError> {
        if band.zero() > 0.25 * band.escalate() {
            return Ok(Err(RunOutcome::Held));
        }
        let (t0, t1) = ascending(span.params());
        let (lo, hi) = ascending(window);
        let window = (later(lo, t0), earlier(hi, t1));
        if !before(window.0, window.1) {
            return Ok(Err(RunOutcome::Read(RunRead { pieces: Vec::new() })));
        }
        let Some(boundary) = crate::face_boundary::face_boundary(y, face)? else {
            return Ok(Err(RunOutcome::Held));
        };
        let (spans, lone) = (boundary.spans(), boundary.lone_points());
        let located = geom_brep::curve_face::located_stretched(span, &spans, &lone, band);
        let speed = span.speeds().1.get();
        if let Some(u) = located.undecided_over(window, speed, band) {
            return match u.why {
                BoundaryRefusal::Met(MeetKind::Fault { what }) => {
                    Err(BooleanError::ClassificationInvariant { what })
                }
                why => Ok(Err(RunOutcome::Unread(why))),
            };
        }
        Ok(Ok(Self {
            cut: Cut::of(span, located.meetings()),
            window,
            rho,
            band,
            pieces: Vec::new(),
            runs: 0,
            broken: true,
        }))
    }

    /// The window cut at every end's piece and stretch end inside it, each
    /// root with its [`Class`]: the walk's roots.
    pub(super) fn roots(&self) -> Vec<((T, T), Class)> {
        self.cut.pieces(self.window)
    }

    /// An end's root, settled whole.
    pub(super) fn settle_end(&mut self, root: (T, T)) {
        self.settle(root, Ok(Side::End));
    }

    /// **What one piece of a root of `class` is** (module docs).
    pub(super) fn visit(&mut self, p: &Piece<T>, class: Class) -> Visit<Result<(), BooleanError>> {
        let band = self.band;
        if class == Class::End {
            return self.settle(p.span, Ok(Side::End));
        }
        if p.clear {
            return self.settle(p.span, Ok(Side::Clear));
        }
        if class == Class::Meeting {
            return self.settle(p.span, Ok(Side::Meeting));
        }
        let hi = p.range.1;
        let on = matches!(
            decide("bool_stretch_piece_on", Margin::of(hi), band),
            Ok(Sign::Zero)
        );
        let in_reach = match self.rho {
            MedialDistance::Bounded(rho) => matches!(
                decide("bool_stretch_piece_in_reach", Margin::of(rho - hi), band),
                Ok(Sign::Positive)
            ),
            MedialDistance::Unbounded => true,
        };
        if on && in_reach {
            if self.broken {
                self.runs += 1;
            }
            self.broken = false;
            self.pieces.push((p.span, Err(self.runs - 1)));
            return Visit::Settled;
        }
        if p.at_floor {
            Visit::Stop(Ok(()))
        } else {
            Visit::Halve
        }
    }

    /// A piece settled with its side, breaking any run.
    fn settle(
        &mut self,
        span: (T, T),
        side: Result<Side, usize>,
    ) -> Visit<Result<(), BooleanError>> {
        self.broken = true;
        self.pieces.push((span, side));
        Visit::Settled
    }

    /// **The outcome once the walk is done**: each run placed once
    /// ([`run_side`]), every piece with its side.
    ///
    /// # Errors
    ///
    /// [`run_side`]'s.
    pub(super) fn finish(
        self,
        y: &Body<T>,
        face: FaceKey,
        surface: &geom::Surface<T>,
        carrier: &geom::Curve3<T>,
    ) -> Result<RunOutcome<T>, BooleanError> {
        let mut sides = Vec::with_capacity(self.runs);
        for run in 0..self.runs {
            let members = self
                .pieces
                .iter()
                .filter(|(_, side)| *side == Err(run))
                .map(|&(piece, _)| piece)
                .collect();
            sides.push(run_side(y, face, surface, carrier, members, self.band)?);
        }
        Ok(RunOutcome::Read(RunRead {
            pieces: self
                .pieces
                .into_iter()
                .map(|(piece, side)| (piece, side.unwrap_or_else(|run| sides[run])))
                .collect(),
        }))
    }
}

/// **A run placed once** (module docs): the foot of one of its pieces'
/// middles placed by the face's placement, the longest piece first, `In`
/// or `Out`; a foot read on the trim or in band moves to the next piece.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where the placement aborts; a
/// stale face.
fn run_side<T: geom_brep::ScalarLanes>(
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
            Err(e) if e.refusal().is_err() => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a run's foot read by a placement that aborts",
                });
            }
            Ok(_) | Err(_) => {}
        }
    }
    Ok(Side::Unplaced)
}

/// **The pass's meetings as the reading cuts the span by them**: each
/// end's piece, and every meeting's [`Stretch::within`] and
/// [`Stretch::reach`], ascending.
struct Cut<T> {
    /// Each span end's piece, ascending: the end's where `Some`.
    ends: [Option<(T, T)>; 2],
    /// Each meeting's `within`, ascending.
    within: Vec<(T, T)>,
    /// Each meeting's `reach`, ascending, its ends cut at.
    reach: Vec<(T, T)>,
}

impl<T: Decide> Cut<T> {
    /// The cut of `meetings`, each read with its stretch
    /// ([`geom_brep::curve_face::located_stretched`]).
    fn of(span: &Span<'_, T>, meetings: &[BoundaryMeeting<T>]) -> Self {
        let stretched: Vec<(BoundaryMeeting<T>, Stretch<T>)> = meetings
            .iter()
            .filter_map(|m| m.stretch.map(|s| (*m, s)))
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
            // Any other meeting inside the end's reach, strictly inside
            // the span or at its other end, is a second meeting of its
            // stretch: no end's piece.
            let second = stretched.iter().any(|(m, _)| {
                !matches!(m.on_span, Hit::End(e) if e == which)
                    && !strictly_outside(at, span.at(m.on_span), reach)
            });
            piece.filter(|_| !second).map(ascending)
        };
        Self {
            ends: [end(SpanEnd::Start), end(SpanEnd::Stop)],
            within: stretched.iter().map(|(_, s)| ascending(s.within)).collect(),
            reach: stretched.iter().map(|(_, s)| ascending(s.reach)).collect(),
        }
    }

    /// **The window cut at every end's piece and stretch end inside it**,
    /// each root classed by the runs covering it: one sweep over the cut's
    /// points in their proved order, a root between two points covered by
    /// every run open across it. A root's class rests on that order alone,
    /// so a scalar that cannot order a piece's end against a cut point it
    /// was cut at reads the same class.
    fn pieces(&self, (lo, hi): (T, T)) -> Vec<((T, T), Class)> {
        // Each run's two ends, as events: (point, run, opens).
        let runs: Vec<((T, T), Class)> = self
            .ends
            .iter()
            .flatten()
            .map(|&r| (r, Class::End))
            .chain(self.within.iter().map(|&r| (r, Class::Meeting)))
            .chain(self.reach.iter().map(|&r| (r, Class::Free)))
            .collect();
        let mut events: Vec<(T, usize, bool)> = runs
            .iter()
            .enumerate()
            .flat_map(|(i, &((a, b), _))| [(a, i, true), (b, i, false)])
            .collect();
        events.sort_by(|p, q| order(p.0, q.0));
        let mut open = vec![false; runs.len()];
        let class_of = |open: &[bool]| {
            let covered = |c: Class| runs.iter().zip(open).any(|(&(_, k), &o)| o && k == c);
            if covered(Class::End) {
                Class::End
            } else if covered(Class::Meeting) {
                Class::Meeting
            } else {
                Class::Free
            }
        };
        let mut out = Vec::new();
        let mut from = lo;
        let mut i = 0;
        while i < events.len() {
            let at = events[i].0;
            if !before(at, hi) {
                break;
            }
            if before(from, at) {
                out.push(((from, at), class_of(&open)));
                from = at;
            }
            // Every event at this point, opening and closing, before the
            // root past it.
            while i < events.len() && order(events[i].0, at) == core::cmp::Ordering::Equal {
                open[events[i].1] = events[i].2;
                i += 1;
            }
        }
        if before(from, hi) {
            out.push(((from, hi), class_of(&open)));
        }
        out
    }
}

/// Whether the run `(lo, hi)` is proved to hold the piece `(a, b)`.
fn holds<T: Decide>((lo, hi): (T, T), (a, b): (T, T)) -> bool {
    not_after(lo, a) && not_after(b, hi)
}

/// Whether `t` is proved outside the open run between `a` and `b`, in
/// either order: a parameter the order cannot place counts as inside.
fn strictly_outside<T: Decide>(a: T, t: T, b: T) -> bool {
    let (lo, hi) = if before(b, a) { (b, a) } else { (a, b) };
    not_after(t, lo) || not_after(hi, t)
}

/// `s` against `t`, where their order is proved; equal otherwise.
fn order<T: Decide>(s: T, t: T) -> core::cmp::Ordering {
    match compare("bool_stretch_order", s, t) {
        Some(Sign::Negative) => core::cmp::Ordering::Less,
        Some(Sign::Positive) => core::cmp::Ordering::Greater,
        _ => core::cmp::Ordering::Equal,
    }
}

/// Whether `s` is proved before `t`.
fn before<T: Decide>(s: T, t: T) -> bool {
    compare("bool_stretch_order", s, t) == Some(Sign::Negative)
}

/// Whether `s` is proved at or before `t`.
fn not_after<T: Decide>(s: T, t: T) -> bool {
    matches!(
        compare("bool_stretch_order", s, t),
        Some(Sign::Negative | Sign::Zero)
    )
}

/// Of `s` and `t`, the one not proved after the other.
fn earlier<T: Decide>(s: T, t: T) -> T {
    if before(t, s) { t } else { s }
}

/// Of `s` and `t`, the one not proved before the other.
fn later<T: Decide>(s: T, t: T) -> T {
    if before(s, t) { t } else { s }
}

/// Of `p` and `q`, the farther from `from`.
fn farther<T: Decide>(from: T, p: T, q: T) -> T {
    if before((q - from).abs(), (p - from).abs()) {
        p
    } else {
        q
    }
}
