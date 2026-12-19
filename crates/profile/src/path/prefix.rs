//! **What a loop refused at a step still draws**: the longest prefix
//! before the refused step whose drawing the author's steps alone fix
//! ([`drawable_prefix`]), the provisional close a chain that does not
//! close yet is drawn under ([`replay_provisionally_closed`]), and the
//! place a loop refused before any leg starts at ([`loop_anchor`]).
//!
//! One home for both readers: the viewer's edit preview, and the
//! evaluation's record of what a failed profile wrote
//! (`editor_core::eval::WrittenLoops`), so the two draw the same
//! prefix of the same steps.

use geom_core::{Point2, Tol};

use super::program::{
    ConstructedLoop, ReplayError, ReplayErrorKind, Step, Target, replay_recording,
};
use super::{PathErrorKind, Settles, StepForm, chain_shape};
use crate::structure::{Piece, PieceRole, ReplayStructure};

/// **Where a loop that drew no leg is**: the position its entry binds
/// ([`loop_start`]), or the centre of a whole-loop step (a circle, a
/// split circle, a rectangle). `None` where its first step binds no
/// place.
#[must_use]
pub fn loop_anchor(steps: &[Step<f64>]) -> Option<Point2<f64>> {
    match steps {
        [
            Step::Circle { centre, .. }
            | Step::CircleSplit { centre, .. }
            | Step::Rectangle { centre, .. },
            ..,
        ] => Some(*centre),
        _ => loop_start(steps),
    }
}

/// **`steps` replayed under the provisional close** — the straight
/// leg to the start [`drawable_prefix`] appends to draw a chain that does not
/// close, and never records — and the replay's record of which step
/// drew which piece.
///
/// The close is `line_to Start`, re-spelled the way the lattice spells
/// the same leg for each refusal whose turn is zero at tolerance, one
/// declaration per kind, until it replays: `continue_to` where it may
/// run straight on from the last leg (`JunctionTurnWithinTolerance`),
/// and a start declared tangent where it may arrive continuing the
/// entry's first side (`SeamTurnWithinTolerance`). A close that does
/// both takes both. Each re-spelling is checked by the replay, so a
/// real angle over a short leg that the declared spelling does not fit
/// still refuses in `line_to Start`'s words. Only a decided zero turn
/// is re-spelled: an escalation is the kernel declining to say whether
/// the close runs straight on, and another spelling that happens to
/// replay is not an answer to that. Any other refusal is said in
/// `line_to Start`'s words.
pub fn replay_provisionally_closed(
    steps: &[Step<f64>],
    tol: Tol,
) -> Result<Closed, ReplayError<f64>> {
    replay_provisionally_closed_by(steps, tol, &replay_recording)
}

/// A replay of a whole chain with its record: what
/// [`replay_provisionally_closed_by`] runs each spelling of the close
/// through.
pub type Recorded = Result<(ConstructedLoop<f64>, ReplayStructure), ReplayError<f64>>;

/// [`replay_provisionally_closed`], each spelling of the close
/// replayed through `replay_with` — `replay_recording` itself, or a
/// reader's wrapper around it that counts the replays run.
pub fn replay_provisionally_closed_by(
    steps: &[Step<f64>],
    tol: Tol,
    replay_with: &dyn Fn(&[Step<f64>], Tol) -> Recorded,
) -> Result<Closed, ReplayError<f64>> {
    let closed_by = |straight_on: bool, seam_declared: bool| {
        let start = if seam_declared {
            Target::StartArriving
        } else {
            Target::Start
        };
        let mut closed = Vec::with_capacity(steps.len() + 1);
        closed.extend_from_slice(steps);
        closed.push(if straight_on {
            Step::ContinueTo(start)
        } else {
            Step::LineTo(start)
        });
        replay_with(&closed, tol).map(|(replayed, structure)| Closed {
            replayed,
            structure,
            steps: closed,
        })
    };
    let first = match closed_by(false, false) {
        Ok(replayed) => return Ok(replayed),
        Err(refused) => refused,
    };
    let kind_of = |refused: &ReplayError<f64>| match &refused.kind {
        ReplayErrorKind::Path(source) => Some(source.kind()),
        ReplayErrorKind::Transition { .. } => None,
    };
    let (mut straight_on, mut seam_declared) = (false, false);
    let mut kind = kind_of(&first);
    loop {
        match kind {
            Some(PathErrorKind::JunctionTurnWithinTolerance) if !straight_on => straight_on = true,
            Some(PathErrorKind::SeamTurnWithinTolerance) if !seam_declared => seam_declared = true,
            _ => return Err(first),
        }
        match closed_by(straight_on, seam_declared) {
            Ok(replayed) => return Ok(replayed),
            Err(next) => kind = kind_of(&next),
        }
    }
}

/// **A chain [`replay_provisionally_closed`] closed**: its replay, the
/// replay's record, and the steps it replayed, the close among them.
#[derive(Clone, Debug)]
pub struct Closed {
    /// The closed chain's replay.
    pub replayed: ConstructedLoop<f64>,
    /// The replay's record of which step drew which piece.
    pub structure: ReplayStructure,
    /// The steps replayed, the close last.
    pub steps: Vec<Step<f64>>,
}

/// **A prefix [`drawable_prefix`] draws**: its replay, whether the
/// author's own steps close it, and how many of them it holds.
#[derive(Clone, Debug)]
pub struct Prefix {
    /// The prefix's replay.
    pub replayed: ConstructedLoop<f64>,
    /// The replay's record of which step drew which piece.
    pub structure: ReplayStructure,
    /// Whether the author's own steps close it; otherwise its last
    /// leg, back to the start, is the provisional close, which no
    /// drawing of the prefix draws.
    pub closes: bool,
    /// How many of the loop's steps it holds.
    pub steps: usize,
}

/// **Where the loop starts**: the position its entry binds — `at`,
/// alone or after a direction, or the anchor of a fused entry's
/// incoming arc (the one form the lattice admits there, `center` at a
/// point). The kernel seeds its start from the same field and exposes
/// no seed, so this reads the entry the lattice reads; a later `at`
/// binds an arrival anchor, never the start.
pub fn loop_start(steps: &[Step<f64>]) -> Option<Point2<f64>> {
    match steps {
        [Step::At(start), ..] | [Step::Angle(_) | Step::Toward { .. }, Step::At(start), ..] => {
            Some(*start)
        }
        [
            Step::ArcFillet { spec, .. } | Step::ArcFilletArc { spec, .. },
            ..,
        ] => match spec.target() {
            Some(Target::Point(start)) => Some(*start),
            _ => None,
        },
        _ => None,
    }
}

/// **The loop drawn for a chain refused at step `stop`**, or ending
/// there on a tip whose close is refused: the replay of the longest
/// prefix `steps[..j]`, `j <= stop`, whose drawing those steps alone
/// fix.
///
/// Each prefix is read three ways, and the first that replays is the
/// answer:
///
/// 1. **as written** — a chain that closed and then went on;
/// 2. **closed on its start** ([`closed_on_start`]) — a last leg that
///    lands exactly on the start point is the close in all but
///    spelling, and a provisional close from there would be a leg of
///    length zero. The start is [`loop_start`]'s;
/// 3. **under the provisional close**, accepted only when the close
///    drew nothing but its own undrawn leg ([`drew_only_its_leg`]).
///    A close that did more completed something the author left
///    pending and then went on to write — a `fillet` whose arrival
///    carrier the later steps bind — and would draw it resolved
///    against a carrier nobody wrote.
///
/// Walked back one step at a time because the tip a refusal leaves can
/// be one no close may leave: a fused step's arc arrival is refused by
/// the binder that completes it, and the prefix up to that binder ends
/// on an arrival no `line_to` completes. `stop` is the step that raised
/// the refusal ([`ReplayError::raised_at`]), which the replay reached.
pub fn drawable_prefix(steps: &[Step<f64>], stop: usize, tol: Tol) -> Option<Prefix> {
    drawable_prefix_by(steps, stop, tol, &replay_recording)
}

/// [`drawable_prefix`], each provisional close replayed through
/// `close_with` ([`replay_provisionally_closed_by`]).
pub fn drawable_prefix_by(
    steps: &[Step<f64>],
    stop: usize,
    tol: Tol,
    close_with: &dyn Fn(&[Step<f64>], Tol) -> Recorded,
) -> Option<Prefix> {
    let start = loop_start(steps);
    (1..=stop.min(steps.len())).rev().find_map(|end| {
        let prefix = &steps[..end];
        let drawn = |(replayed, structure), closes| Prefix {
            replayed,
            structure,
            closes,
            steps: end,
        };
        replay_recording(prefix, tol)
            .ok()
            .or_else(|| {
                let closed = closed_on_start(prefix, start?)?;
                replay_recording(&closed, tol).ok()
            })
            .map(|replayed| drawn(replayed, true))
            .or_else(|| {
                drew_only_its_leg(prefix, tol, close_with).map(|replayed| drawn(replayed, false))
            })
    })
}

/// `prefix` with its last step retargeted from the point `start` to
/// [`Target::Start`] — the same leg, spelled as the close — when that
/// step's own end is a target equal to `start`.
fn closed_on_start(prefix: &[Step<f64>], start: Point2<f64>) -> Option<Vec<Step<f64>>> {
    let (last, before) = prefix.split_last()?;
    let mut last = *last;
    let target = match &mut last {
        Step::LineTo(target) | Step::ContinueTo(target) | Step::TangentArcTo(target) => target,
        Step::ArcTo(spec)
        | Step::FilletArc { spec, .. }
        | Step::ArcFilletArc { spec2: spec, .. } => spec.target_mut()?,
        // No target the step ends on: a binder, a leg by length, a
        // pending fillet, a fused step whose spec is its INCOMING arc,
        // a close, a complete loop; or one with no `Start` spelling, a
        // far-end anchor. `arc_onto`'s target is landed by the director
        // after it, so retargeting it alone closes nothing.
        Step::ArcOnto(_)
        | Step::At(_)
        | Step::Angle(_)
        | Step::Toward { .. }
        | Step::Tangent
        | Step::Cusp
        | Step::Turn(_)
        | Step::Line(_)
        | Step::Fillet { .. }
        | Step::ArcFillet { .. }
        | Step::FarEndTo(_)
        | Step::CloseTo
        | Step::Circle { .. }
        | Step::CircleSplit { .. }
        | Step::Rectangle { .. } => return None,
    };
    let Target::Point(at) = *target else {
        return None;
    };
    if !at.equals_exactly(start) {
        return None;
    }
    *target = Target::Start;
    let mut closed = before.to_vec();
    closed.push(last);
    Some(closed)
}

/// `prefix` replayed under the provisional close, when the close
/// fills nothing but its own leg and drew it — read off the walk's
/// schedule of the closed chain and the replay's record of the pieces
/// the close owns, so what counts as "completing something pending" is
/// the namer's answer and not this module's. A close that resolves a
/// pending fillet fills that fillet's pieces beside its leg, and one
/// that closes on a seam fillet retrims the first piece.
fn drew_only_its_leg(
    prefix: &[Step<f64>],
    tol: Tol,
    close_with: &dyn Fn(&[Step<f64>], Tol) -> Recorded,
) -> Option<(ConstructedLoop<f64>, ReplayStructure)> {
    let Closed {
        replayed,
        structure,
        steps,
    } = replay_provisionally_closed_by(prefix, tol, close_with).ok()?;
    let close = prefix.len();
    let forms: Vec<StepForm> = steps.iter().map(Step::form).collect();
    // The replay walked these steps and lowered them, so the walk
    // admits them.
    let schedule = chain_shape(&forms)
        .unwrap_or_else(|fault| {
            unreachable!(
                "the walk refuses a provisionally closed chain its replay drew ({fault:?}): \
                 the replay fills the walk's schedule"
            )
        })
        .schedule;
    let its_leg = Piece {
        step: close,
        role: PieceRole::Leg,
    };
    let fills_only_its_leg = schedule.step(close).iter().all(|item| match item.settles {
        Settles::Fill(piece) => piece == its_leg,
        Settles::Joint { .. } => true,
        Settles::Retrim(_) => false,
    });
    let drew_it = structure.owned(close).count() == 1;
    (fills_only_its_leg && drew_it).then_some((replayed, structure))
}

#[cfg(test)]
mod prefix_rule_rows {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::drawable_prefix;
    use crate::path::program::{Step, Target, replay, replay_open};
    use geom_core::{Point2, Tol};

    fn at(x: f64, y: f64) -> Step<f64> {
        Step::At(Point2::new(x, y))
    }
    fn to(x: f64, y: f64) -> Step<f64> {
        Step::LineTo(Target::Point(Point2::new(x, y)))
    }

    /// The legs the pre-fix-pass `wire::written_loops` rule drew for a
    /// loop refused at `stop`: the longest prefix that replays open.
    fn old_rule(steps: &[Step<f64>], stop: usize, tol: Tol) -> usize {
        (1..=stop.min(steps.len()))
            .rev()
            .find_map(|end| replay_open(&steps[..end], tol).ok())
            .map_or(0, |chain| chain.legs().count())
    }

    /// The legs `drawable_prefix` draws (its provisional close not
    /// counted).
    fn new_rule(steps: &[Step<f64>], stop: usize, tol: Tol) -> usize {
        drawable_prefix(steps, stop, tol)
            .map_or(0, |p| p.replayed.segments().len() - usize::from(!p.closes))
    }

    /// **What a refused chain draws, against the rule a failed profile's
    /// kept loops drew by before they shared the preview's**
    /// ([`drawable_prefix`]): the longest prefix that replays open. The
    /// one place they differ is a chain with a single good leg: the
    /// preview's rule reads a prefix only as written, closed on its
    /// start, or under a provisional close that draws only its own leg,
    /// and a single leg with its close back along itself is none of
    /// those, so it draws nothing where the open replay drew the leg.
    /// Every longer prefix draws alike. Red if either rule moves.
    #[test]
    fn the_shared_prefix_rule_differs_from_the_open_replay_at_one_leg_alone() {
        let tol = Tol::witness();
        // (name, steps, [open replay's legs, the shared rule's legs])
        type Row = (&'static str, Vec<Step<f64>>, [usize; 2]);
        let fixtures: Vec<Row> = vec![
            (
                "one leg, then a zero leg",
                vec![at(0.0, 0.0), to(1.0, 0.0), to(1.0, 0.0)],
                [1, 0],
            ),
            (
                "two legs, then a zero leg",
                vec![at(0.0, 0.0), to(1.0, 0.0), to(1.0, 1.0), to(1.0, 1.0)],
                [2, 2],
            ),
            (
                "three legs, then a zero leg",
                vec![
                    at(0.0, 0.0),
                    to(1.0, 0.0),
                    to(1.0, 1.0),
                    to(0.0, 1.0),
                    to(0.0, 1.0),
                ],
                [3, 3],
            ),
            (
                "back onto the start by a point, then a zero leg",
                vec![
                    at(0.0, 0.0),
                    to(1.0, 0.0),
                    to(1.0, 1.0),
                    to(0.0, 0.0),
                    to(0.0, 0.0),
                ],
                [3, 3],
            ),
        ];
        for (name, steps, want) in &fixtures {
            let stop = match replay(steps, tol) {
                Ok(_) => panic!("{name}: the fixture replays"),
                Err(e) => e.raised_at(),
            };
            let got = [old_rule(steps, stop, tol), new_rule(steps, stop, tol)];
            assert_eq!(&got, want, "{name}: [open replay, shared rule] legs");
        }
    }
}
