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
//!   it. A span that lies in a boundary edge's zero from end to end has one
//!   meeting there, named at one end, and the whole span is that end's: it is
//!   in the zero of the face's boundary, and no point of it is the face's
//!   beside that meeting.
//! - **Every other piece** is cut at each meeting's stretch and read by
//!   the walk: a piece clear of the carrier past the band holds no
//!   meeting ([`Side::Clear`]); a piece inside a meeting's `within` is
//!   that meeting's ([`Side::Meeting`]); a piece decided within the band's
//!   zero of the carrier and proved outside every meeting's `within` joins
//!   a run of such pieces, the run placed once at the foot of one of its
//!   pieces' middles. Any other is halved down to the tangency floor,
//!   where the reading holds, as it does where the walk's piece budget is
//!   spent: a run that leaves the band of the carrier beside the boundary
//!   is not read, nor one too long to read at the band's zero.
//!
//! # Why one placement reads a run (the soundness step)
//!
//! Let `d(q)` be a point's distance from the carrier `S`, `∂` the face's
//! boundary curves, `ε` the band's zero and `Kε` its escalation, `ρ` the
//! carrier's reach over the run. **A point within the band of the carrier,
//! and past the band from every boundary curve, keeps its side of the
//! trim**: where `d(q) + ε < dist(q, ∂)` and `d(q) < ρ`, the foot of `q` on
//! `S` is unique and lies farther than `ε` from every boundary curve, so
//! off the face's trim on `S`, which every boundary curve stands within `ε`
//! of.
//! Along a run every point of which satisfies it, the foot moves
//! continuously on `S` and never meets the trim, so it stays on one side:
//! one foot's placement is the run's.
//!
//! What the code decides of a run's piece, and why it gives the step:
//!
//! - `d ≤ ε` over the piece: the upper end of `|d|`'s range over it
//!   (`geom_brep::curve_face::carrier_distance::piece_range`) decided in
//!   the band's zero (`StretchReadingRead::PieceOn`), and `ρ` decided past it
//!   (`StretchReadingRead::PieceInReach`).
//! - `dist(q, ∂) > 3Kε/4` at each point of it: the piece is proved outside
//!   every meeting's `within` (the order of its ends against each
//!   `within`'s, proved). Past a meeting's `reach` the point is in no
//!   stretch of that cell, so the pass decided it off the cell past `Kε`
//!   (C5: every stretch of the span against a boundary edge holds the one
//!   meeting the pass reports, or the pass refused it, or it is a run the
//!   two share, below; a vertex the span does not meet is decided off it).
//!   Between `within` and `reach` it stands within `Kε/4` of the probe at
//!   `reach`, read off past `Kε`.
//!
//! So `d(q) + ε ≤ 2ε < 3Kε/4 < dist(q, ∂)` wherever `ε ≤ Kε/4`, which the
//! reading checks of its band. Where a run's placement reads the foot on
//! the trim or in band, which a foot past the band from the boundary
//! should not read, another piece of the run is placed, up to
//! [`PLACEMENT_TRIES`]; a placement that faults fails loud.
//!
//! **A run the span shares with a boundary edge has no meeting to cut it
//! by**: the pass lists the edge as shared and reports no point along it, so
//! the second premise fails there, and such a piece takes no side all the
//! same. It is within `ε` of the edge and of the carrier, so its foot is
//! within `2ε` of the edge, short of `Kε`: a placement reads it on the trim
//! or in band, and the run is [`Side::Unplaced`]. It lends no side to its
//! neighbours and takes none of theirs: the shared run ends at an end of the
//! span or at a vertex of the boundary on the span, whose meeting's `within`
//! parts the pieces past it into another run.
//!
//! **On a cone `ρ` is read for the run**
//! ([`geom_brep::curve_face::carrier_distance::reach_over`]): its reach
//! varies along the run, and the step asks of each point only that `d(q)`
//! is under the reach at its own foot. The length read is no greater than
//! that at any of them, so one number serves them all. It is no positive
//! length where the run may come to the apex, and the reading holds there.
//! So a run read stands on one nappe. Where that is the one the face does
//! not hold, its foot is on the cone's carrier all the same and the face's
//! region places it `Out` ([`crate::contain`]), as it is.
//!
//! A carrier with no closed-form distance and foot (a spline) reads no
//! run, and the reading holds.
//!
//! **A run held, and a run no piece of which places, carry why**, by type
//! ([`MeetFault`]): a surface or a band the reading is not built for is a
//! pose with no reading; the walk's floor, its budget, and a parameter the
//! order cannot place are unsettled; a foot the placement reads in band is
//! that decision's escalation, with its margin. None of them says anything
//! against the face.

use core::convert::Infallible;

use geom_brep::curve_face::stretch::Stretch;
use geom_brep::curve_face::{BoundaryMeeting, BoundaryRefusal, ascending};
use geom_brep::curve_pair::{Hit, MeetFault, MeetKind, Span, SpanEnd, compare};
use geom_brep::roots::Unsettled;
use geom_core::ladder::{Evidence, Refusal};
use geom_core::{Band, Decide, Margin, Sign};

use super::BooleanError;
use super::carrier_touch::{Piece, Visit};
use super::face_reading::{MedialDistance, foot};
use crate::body::Body;
use crate::contain::{CurvedPlacement, FaceContainment};
use crate::entity::FaceKey;
use crate::validate::decide;

geom_core::decisions! {
    /// What a stretch of an edge reads against a face.
    pub enum StretchReadingRead {
        /// A piece is on the face.
        PieceOn,
        /// A piece is within reach of the face.
        PieceInReach,
        /// Which of two places comes first.
        Order,
    }
}

/// The most pieces of one run the reading places before it holds: each
/// placement that reads the foot on the trim or in band moves to the
/// next.
// work-bound: cap — the run has no side, and the face reading refuses the window on what its pieces read
const PLACEMENT_TRIES: usize = 8;

/// The surface has no nearest point to a point of the run (a surface with no
/// closed-form distance, or a point on its medial axis).
pub(super) const NO_NEAREST_POINT: MeetFault = MeetFault::Unsupported {
    pose: "a run at a point with no nearest point on the face's surface",
};

/// **What a piece of a run is to the face** ([`RunOutcome::Read`]).
#[derive(Clone, Copy, Debug, PartialEq)]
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
    /// In a run no placement read `In` or `Out`: why ([`run_side`]).
    Unplaced(MeetFault),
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

    /// **Where every parameter of `[lo, hi]` stands against the run**:
    /// the side of the one piece proved to hold all of it, or past the
    /// run where both ends are proved past it on one side.
    pub(super) fn at_every(&self, (lo, hi): (T, T)) -> At {
        if let Some(&(_, side)) = self
            .pieces
            .iter()
            .find(|(piece, _)| holds(*piece, (lo, hi)))
        {
            return At::On(side);
        }
        match (self.at(lo), self.at(hi)) {
            (At::Past, At::Past)
                if self
                    .pieces
                    .first()
                    .is_none_or(|&((first, _), _)| before(hi, first))
                    || self
                        .pieces
                        .last()
                        .is_none_or(|&((_, last), _)| before(last, lo)) =>
            {
                At::Past
            }
            _ => At::Unproved,
        }
    }

    /// **A joined end's root in `[lo, hi]` read against the run from the
    /// end at `at`** ([`Toward`]).
    pub(super) fn toward_end(&self, (lo, hi): (T, T), at: T) -> Toward {
        match self.at_every((lo, hi)) {
            At::Past | At::On(Side::End | Side::Out | Side::Clear) => Toward::Off,
            At::Unproved => Toward::UNORDERED,
            At::On(Side::Unplaced(why)) => Toward::Unproved(why),
            At::On(Side::In | Side::Meeting) => {
                let Some(k) = self
                    .pieces
                    .iter()
                    .position(|(piece, _)| holds(*piece, (lo, hi)))
                else {
                    return Toward::UNORDERED;
                };
                let between = if before(at, lo) {
                    &self.pieces[..k]
                } else if before(hi, at) {
                    &self.pieces[k + 1..]
                } else {
                    return Toward::UNORDERED;
                };
                if between
                    .iter()
                    .all(|(_, side)| matches!(side, Side::In | Side::End))
                {
                    Toward::OnFace
                } else {
                    Toward::Across
                }
            }
        }
    }

    /// **Where `t` stands against the run** ([`At`]).
    pub(super) fn at(&self, t: T) -> At {
        if let Some(&(_, side)) = self.pieces.iter().find(|(piece, _)| holds(*piece, (t, t))) {
            return At::On(side);
        }
        let past = match (self.pieces.first(), self.pieces.last()) {
            (Some(&((lo, _), _)), Some(&((_, hi), _))) => before(t, lo) || before(hi, t),
            _ => true,
        };
        if past { At::Past } else { At::Unproved }
    }
}

/// **Where a parameter stands against a read run** ([`RunRead::at`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum At {
    /// In the piece proved to hold it, of this side.
    On(Side),
    /// Proved past the run's pieces, or the run has none.
    Past,
    /// Neither proved in a piece nor past them: the order cannot place it.
    Unproved,
}

/// **Where a joined end's root stands against the run from its end**
/// ([`RunRead::toward_end`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Toward {
    /// Past the run, or in a piece that is the end's, off the face, or
    /// clear of the carrier.
    Off,
    /// In a piece the face holds or a boundary meeting's `within`, every
    /// piece between it and the end the face's or the end's: the run lies
    /// on the closed face up to the end.
    OnFace,
    /// In a piece the face holds or a boundary meeting's `within`, with a
    /// boundary meeting, or a piece the face does not hold, between it
    /// and the end.
    Across,
    /// Not proved in one piece ([`Self::UNORDERED`]), or in a run no
    /// placement read: why.
    Unproved(MeetFault),
}

impl Toward {
    /// The root's parameters are not proved to stand in one piece: its
    /// place is not one at every candidate.
    const UNORDERED: Self = Self::Unproved(MeetFault::Unsettled(Unsettled::Reach));
}

/// **What the run reading answers** ([`super::carrier_touch::Walk::read_run`]).
pub(super) enum RunOutcome<T> {
    /// Every piece read.
    Read(RunRead<T>),
    /// A piece not read down to the tangency floor or within the walk's
    /// budget, or a surface, boundary or band the reading does not read:
    /// which (module docs).
    Held(MeetFault),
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
            return Ok(Err(RunOutcome::Held(MeetFault::Unsupported {
                pose: "a run within a band whose zero is not a quarter of its escalation",
            })));
        }
        let (t0, t1) = ascending(span.params());
        let (lo, hi) = ascending(window);
        let window = (later(lo, t0), earlier(hi, t1));
        if !before(window.0, window.1) {
            return Ok(Err(RunOutcome::Read(RunRead { pieces: Vec::new() })));
        }
        let Some(boundary) = crate::face_boundary::face_boundary(y, face)? else {
            return Ok(Err(RunOutcome::Held(MeetFault::Unsupported {
                pose: "a run beside a face with an edge that has no certified curve",
            })));
        };
        let (spans, lone) = (boundary.courses(), boundary.lone_points());
        let located = geom_brep::curve_face::located_stretched(span, &spans, &lone, band);
        if let Some(u) = located.undecided_over(span, window, band) {
            return match u.why {
                BoundaryRefusal::Met(MeetKind::Fault { what }) => {
                    Err(BooleanError::ClassificationInvariant { what })
                }
                why => Ok(Err(RunOutcome::Unread(why))),
            };
        }
        Ok(Ok(Self {
            cut: Cut::of(span, located.meetings()).ok_or(
                BooleanError::ClassificationInvariant {
                    what: "a meeting of the stretched boundary pass with no stretch",
                },
            )?,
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
    /// A piece neither clear of the carrier nor on it is halved down to the
    /// walk's floor, where the walk ends unread.
    pub(super) fn visit(&mut self, p: &Piece<T>, class: Class) -> Visit<Infallible> {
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
            decide(StretchReadingRead::PieceOn, Margin::of(hi), band),
            Ok(Sign::Zero)
        );
        let in_reach = match self.rho {
            MedialDistance::Bounded(rho) => matches!(
                decide(StretchReadingRead::PieceInReach, Margin::of(rho - hi), band),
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
        Visit::Halve
    }

    /// A piece settled with its side, breaking any run.
    fn settle(&mut self, span: (T, T), side: Result<Side, usize>) -> Visit<Infallible> {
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
/// Where none places, the run is `Unplaced` by the refusal that
/// [`Evidence`] ranks first of all its pieces': a reached cap, else a limit, else a margin in
/// band, else an unsettled reading, a foot read on the trim among them.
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
    run: Vec<(T, T)>,
    band: Band,
) -> Result<Side, BooleanError> {
    // The longest first: ordered by the negated length.
    let run = proved_order(run, |p| -(p.1 - p.0).abs());
    let mut kept = Evidence::default();
    for (a, b) in run.into_iter().take(PLACEMENT_TRIES) {
        let Some((_, foot, _)) = foot(surface, carrier.eval(geom::mid_param(a, b))) else {
            kept.keep(Refusal::Limit, NO_NEAREST_POINT);
            continue;
        };
        let held = crate::held::Held::constructed(foot, "the foot of a run within the band");
        let refusal = match crate::contain::placement_on_carrier(y, face, held, band) {
            Ok((CurvedPlacement::Trim(Some(FaceContainment::Out)), _, _)) => return Ok(Side::Out),
            Ok((CurvedPlacement::Trim(Some(FaceContainment::In)), _, _)) => return Ok(Side::In),
            Err(crate::contain::ContainError::StaleFace(face)) => {
                crate::contain::driver_face_stale(face)
            }
            // The foot read on the trim: no side, and no margin.
            Ok(_) => Ok(Refusal::Unsettled),
            Err(e) => e.refusal(),
        };
        // Each refusal moves to the next piece of the run, which reads the
        // same side.
        let why = match refusal {
            Ok(Refusal::Margin(diag)) => MeetFault::Escalated(diag),
            Ok(Refusal::Limit) => MeetFault::Unsupported {
                pose: "a run whose foot the face's placement has no reading for",
            },
            // A `MeetFault` has no kind in band without a margin, and none
            // for a reached cap: such a refusal is ranked as it stands and
            // said as unsettled, which claims no lever it does not have.
            Ok(Refusal::InBand | Refusal::Unsettled | Refusal::Capped(_)) | Err(_) => {
                MeetFault::Unsettled(Unsettled::Reach)
            }
        };
        kept.keep_or_abort(refusal, why)
            .map_err(|_| BooleanError::ClassificationInvariant {
                what: "a run's foot read by a placement that aborts",
            })?;
    }
    let Some(why) = kept.refusal() else {
        unreachable!("a run holds a piece, which placed or was kept")
    };
    Ok(Side::Unplaced(why))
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
    /// ([`geom_brep::curve_face::located_stretched`]); `None` where one
    /// carries none, which that pass never answers.
    fn of(span: &Span<'_, T>, meetings: &[BoundaryMeeting<T>]) -> Option<Self> {
        let stretched: Vec<(BoundaryMeeting<T>, Stretch<T>)> = meetings
            .iter()
            .map(|m| m.stretch.map(|s| (*m, s)))
            .collect::<Option<_>>()?;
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
            // Any other meeting the end's reach runs to, strictly inside
            // the span or at its other end, the reach's own end included, is
            // a second meeting of its stretch: no end's piece. (Two that a run
            // in the zero joins are one, and are listed once.)
            let second = stretched.iter().any(|(m, _)| {
                !matches!(m.on_span, Hit::End(e) if e == which)
                    && !outside_reach(at, span.at(m.on_span), reach)
            });
            piece.filter(|_| !second).map(ascending)
        };
        Some(Self {
            ends: [end(SpanEnd::Start), end(SpanEnd::Stop)],
            within: stretched.iter().map(|(_, s)| ascending(s.within)).collect(),
            reach: stretched.iter().map(|(_, s)| ascending(s.reach)).collect(),
        })
    }

    /// **The window cut at every end's piece and stretch end inside it**,
    /// each root classed by the runs covering it: one sweep over the cut's
    /// points in their proved order, a root between two points covered by
    /// every run open across it. A root's class rests on that order alone,
    /// so a scalar that cannot order a piece's end against a cut point it
    /// was cut at reads the same class. Points the order cannot part are
    /// one group: no root is cut between them, and the sliver they bound
    /// is read inside the next root, of the class the runs open past the
    /// whole group give it.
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
        let events: Vec<(T, usize, bool)> = proved_order(
            runs.iter()
                .enumerate()
                .flat_map(|(i, &((a, b), _))| [(a, i, true), (b, i, false)])
                .collect(),
            |e| e.0,
        );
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
            while i < events.len() && !before(at, events[i].0) {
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

/// Whether `t` is proved outside the run from the end at `at` to `reach`,
/// `at` itself excluded and `reach` included: a parameter the order
/// cannot place counts as inside.
fn outside_reach<T: Decide>(at: T, t: T, reach: T) -> bool {
    if before(reach, at) {
        not_after(at, t) || before(t, reach)
    } else {
        not_after(t, at) || before(reach, t)
    }
}

/// `v` ordered by `key`, each item placed after every one whose key is not
/// proved after its own: no comparator is asked for a total order the
/// scalar's proofs do not give, and no pair the order cannot place is
/// reordered.
fn proved_order<I, T: Decide>(v: Vec<I>, key: impl Fn(&I) -> T) -> Vec<I> {
    let mut out: Vec<I> = Vec::with_capacity(v.len());
    for item in v {
        let k = key(&item);
        let at = out
            .iter()
            .position(|o| before(k, key(o)))
            .unwrap_or(out.len());
        out.insert(at, item);
    }
    out
}

/// Whether `s` is proved before `t`.
fn before<T: Decide>(s: T, t: T) -> bool {
    compare(StretchReadingRead::Order, s, t) == Some(Sign::Negative)
}

/// Whether `s` is proved at or before `t`.
fn not_after<T: Decide>(s: T, t: T) -> bool {
    matches!(
        compare(StretchReadingRead::Order, s, t),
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
