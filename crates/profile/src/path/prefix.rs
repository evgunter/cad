//! **What a loop that does not close still draws**: the longest prefix
//! of its steps the author's own steps fix, and nothing they do not
//! ([`drawable_prefix`]); what stops a chain that lacks only its close
//! from closing ([`provisional_close`]); and the place a loop refused
//! before any leg starts at ([`loop_anchor`]).
//!
//! One home for both readers: the viewer's edit preview, and the
//! evaluation's record of what a failed profile wrote
//! (`editor_core::eval::WrittenLoops`), so the two draw the same
//! prefix of the same steps.

use geom_core::{Arc2, Point2, Tol};

use super::PathErrorKind;
use super::open::PlanarChain;
use super::program::{
    ConstructedLoop, ReplayError, ReplayErrorKind, Step, Target, replay_open_recording,
    replay_recording,
};
use crate::ConstructedSegment;
use crate::structure::ReplayStructure;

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

/// **Whether `steps`, a chain ending at a leg end, can close** by the
/// straight leg back to its start, and what refuses that leg where it
/// cannot. Asked only for what it says: the leg is nobody's, so no
/// drawing holds it ([`drawable_prefix`]).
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
///
/// Each spelling is replayed through `replay_with`: [`replay_recording`]
/// itself, or a reader's wrapper around it that counts the replays run.
///
/// # Errors
///
/// [`ReplayError`], as the close's replay refuses.
pub fn provisional_close(
    steps: &[Step<f64>],
    tol: Tol,
    replay_with: &dyn Fn(&[Step<f64>], Tol) -> Recorded,
) -> Result<(), ReplayError<f64>> {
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
        replay_with(&closed, tol).map(|_| ())
    };
    let Err(first) = closed_by(false, false) else {
        return Ok(());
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
            Ok(()) => return Ok(()),
            Err(next) => kind = kind_of(&next),
        }
    }
}

/// A replay of a whole chain with its record: what
/// [`provisional_close`] runs each spelling of the close through.
pub type Recorded = Result<(ConstructedLoop<f64>, ReplayStructure), ReplayError<f64>>;

/// **What a chain's steps draw**: the loop they close, or the open path
/// they are as far as they go.
#[derive(Clone, Debug)]
pub enum Drawn {
    /// The steps close: the last segment runs back to the first vertex.
    Loop(ConstructedLoop<f64>),
    /// The steps end at a leg end, open.
    Path(PlanarChain<f64>),
}

impl Drawn {
    /// Whether the last vertex leaves on a segment back to the first.
    #[must_use]
    pub fn closes(&self) -> bool {
        match self {
            Self::Loop(_) => true,
            Self::Path(_) => false,
        }
    }

    /// The vertices in order, an open path's tip among them.
    #[must_use]
    pub fn vertices(&self) -> Vec<Point2<f64>> {
        match self {
            Self::Loop(lp) => lp.vertices().to_vec(),
            Self::Path(path) => core::iter::once(path.start())
                .chain(path.legs().map(|leg| leg.to))
                .collect(),
        }
    }

    /// Per vertex, the arc that leaves it: `None` where a line does, and
    /// at an open path's tip, which nothing leaves.
    #[must_use]
    pub fn arcs(&self) -> Vec<Option<Arc2<f64>>> {
        let arc = |segment: &ConstructedSegment<f64>| match *segment {
            ConstructedSegment::Line { .. } => None,
            ConstructedSegment::Arc { arc, .. } => Some(arc),
        };
        match self {
            Self::Loop(lp) => lp.segments().iter().map(arc).collect(),
            Self::Path(path) => (path.legs().map(|leg| arc(&leg.segment)))
                .chain([None])
                .collect(),
        }
    }
}

/// **A prefix [`drawable_prefix`] draws**: its replay, and how many of
/// the author's steps it holds.
#[derive(Clone, Debug)]
pub struct Prefix {
    /// What its steps draw, a loop where they close.
    pub drawn: Drawn,
    /// The replay's record of which step drew which piece.
    pub structure: ReplayStructure,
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

/// **What a chain refused at step `stop`, or ending there unclosed,
/// draws**: the replay of the longest prefix `steps[..j]`, `j <= stop`,
/// that ends where those steps alone put it.
///
/// Each prefix is read four ways, and the first that replays is the
/// answer:
///
/// 1. **as written** — a chain that closed and then went on;
/// 2. **closed on its start** ([`closed_on_start`]) — a last leg that
///    lands exactly on the start point is the close in all but
///    spelling. The start is [`loop_start`]'s;
/// 3. **as the open path it is**, where it ends at a leg end;
/// 4. **as far as the last side's anchor** ([`ended_at_its_anchor`]) —
///    a side the steps have bound and not yet ended, drawn to the point
///    they anchor it at, the fillet before it resolved against it.
///
/// None of them asks a close, so nothing a step has not written is
/// drawn: a pending fillet, whose next side no step has bound, ends no
/// prefix, and the side before it is drawn untrimmed.
///
/// Walked back one step at a time because the steps past the last side
/// that draws can be several: a pending fillet and one binder of the
/// side after it. `stop` is the step that raised the refusal
/// ([`ReplayError::raised_at`]), which the replay reached.
#[must_use]
pub fn drawable_prefix(steps: &[Step<f64>], stop: usize, tol: Tol) -> Option<Prefix> {
    let start = loop_start(steps);
    let closed = |steps: &[Step<f64>]| {
        let (lp, structure) = replay_recording(steps, tol).ok()?;
        Some((Drawn::Loop(lp), structure))
    };
    let open = |steps: &[Step<f64>]| {
        let (path, structure) = replay_open_recording(steps, tol).ok()?;
        Some((Drawn::Path(path), structure))
    };
    (1..=stop.min(steps.len())).rev().find_map(|end| {
        let prefix = &steps[..end];
        closed(prefix)
            .or_else(|| closed(&closed_on_start(prefix, start?)?))
            .or_else(|| open(prefix))
            .or_else(|| open(&ended_at_its_anchor(prefix)?))
            .map(|(drawn, structure)| Prefix {
                drawn,
                structure,
                steps: end,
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

/// `prefix` with the side its last steps bind ended at the point they
/// anchor it at, step for step, so each piece is still named by the
/// step that wrote it:
///
/// - `at P` and a heading, in either order, on the side a fillet opened
///   ([`Step::FarEndTo`], which fixes exactly the side the two binders
///   do). The heading is written first, as that anchor asks;
/// - a fused step's incoming arc, whose far anchor its spec names or
///   sweeps to: the arc alone ([`Step::ArcTo`]), its fillet still
///   pending.
///
/// `None` where the last steps bind no side. A side anchored nowhere
/// but where it starts (the entry's own `at` and heading, an entry's or
/// a radius extension's incoming arc) has the shape and no end, and its
/// replay refuses.
fn ended_at_its_anchor(prefix: &[Step<f64>]) -> Option<Vec<Step<f64>>> {
    let (before, bound) = match *prefix {
        [
            ref before @ ..,
            Step::At(anchor),
            heading @ (Step::Angle(_) | Step::Toward { .. }),
        ]
        | [
            ref before @ ..,
            heading @ (Step::Angle(_) | Step::Toward { .. }),
            Step::At(anchor),
        ] => (before, vec![heading, Step::FarEndTo(anchor)]),
        [
            ref before @ ..,
            Step::ArcFillet { spec, .. } | Step::ArcFilletArc { spec, .. },
        ] => (before, vec![Step::ArcTo(spec)]),
        _ => return None,
    };
    Some([before, &bound].concat())
}

#[cfg(test)]
mod prefix_rule_rows {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{Drawn, drawable_prefix};
    use crate::path::program::{ArcData, Step, Target, replay, replay_open};
    use crate::path::verbs::ArcSide;
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom_core::{ArcSweep, Point2, Tol};

    fn at(x: f64, y: f64) -> Step<f64> {
        Step::At(Point2::new(x, y))
    }
    fn to(x: f64, y: f64) -> Step<f64> {
        Step::LineTo(Target::Point(Point2::new(x, y)))
    }

    /// The legs an open replay alone draws of a loop refused at `stop`:
    /// the longest prefix that ends at a leg end.
    fn open_legs(steps: &[Step<f64>], stop: usize, tol: Tol) -> usize {
        (1..=stop.min(steps.len()))
            .rev()
            .find_map(|end| replay_open(&steps[..end], tol).ok())
            .map_or(0, |chain| chain.legs().count())
    }

    /// The legs `drawable_prefix` draws.
    fn drawn_legs(steps: &[Step<f64>], stop: usize, tol: Tol) -> usize {
        drawable_prefix(steps, stop, tol).map_or(0, |p| match &p.drawn {
            Drawn::Loop(lp) => lp.segments().len(),
            Drawn::Path(path) => path.legs().count(),
        })
    }

    /// **Every leg written before a refused one draws**, one leg alone
    /// included, as an open replay of them draws it. Red if a prefix is
    /// drawn only where a close back to its start replays: one leg, whose
    /// close runs back along it, then draws nothing.
    #[test]
    fn every_leg_before_a_refused_one_draws() {
        let tol = Tol::witness();
        for (steps, want) in [
            (vec![at(0.0, 0.0), to(1.0, 0.0), to(1.0, 0.0)], 1),
            (
                vec![at(0.0, 0.0), to(1.0, 0.0), to(1.0, 1.0), to(1.0, 1.0)],
                2,
            ),
            (
                vec![
                    at(0.0, 0.0),
                    to(1.0, 0.0),
                    to(1.0, 1.0),
                    to(0.0, 0.0),
                    to(0.0, 0.0),
                ],
                3,
            ),
        ] {
            let stop = match replay(&steps, tol) {
                Ok(_) => panic!("{steps:?}: the fixture replays"),
                Err(e) => e.raised_at(),
            };
            assert_eq!(drawn_legs(&steps, stop, tol), want, "{steps:?}");
            assert_eq!(open_legs(&steps, stop, tol), want, "{steps:?}");
        }
    }

    /// What `steps`, unfinished, draw: the vertices, and the step that
    /// drew each leg.
    fn drawn(steps: &[Step<f64>]) -> Option<(Vec<[f64; 2]>, Vec<usize>)> {
        let prefix = drawable_prefix(steps, steps.len(), Tol::witness())?;
        assert!(!prefix.drawn.closes(), "{steps:?}");
        Some((
            (prefix.drawn.vertices().iter())
                .map(|p| p.to_array())
                .collect(),
            prefix.structure.pieces.iter().map(|p| p.step).collect(),
        ))
    }

    fn assert_drawn(steps: &[Step<f64>], vertices: &[[f64; 2]], owners: &[usize]) {
        let (got, by) = drawn(steps).unwrap_or_else(|| panic!("{steps:?}: draws nothing"));
        assert_eq!(by, owners, "{steps:?}: which step drew each leg");
        assert_eq!(got.len(), vertices.len(), "{steps:?}: {got:?}");
        for (g, w) in got.iter().zip(vertices) {
            assert!(
                (g[0] - w[0]).hypot(g[1] - w[1]) < 1e-12,
                "{steps:?}: {got:?}, not {vertices:?}"
            );
        }
    }

    /// **A side a fillet opened is drawn to its anchor once both its
    /// binders are written, in either order, and not before**: the arc
    /// is the fillet step's, the side its last binder's. The next
    /// fillet, pending, changes nothing.
    ///
    /// Red if the pending tail is dropped (nothing draws), if the owners
    /// shift with the re-spelling, or if one binder is enough.
    #[test]
    fn a_side_past_a_fillet_is_drawn_to_its_anchor() {
        let lead = vec![at(0.0, 0.0), Step::Angle(0.0), Step::Fillet { radius: 0.5 }];
        let side = [at(2.0, 1.5), Step::Angle(FRAC_PI_2)];
        let north = Step::Toward { dx: 0.0, dy: 1.0 };
        let vertices = [[0.0, 0.0], [1.5, 0.0], [2.0, 0.5], [2.0, 1.5]];
        for tail in [side, [side[1], side[0]], [side[0], north], [north, side[0]]] {
            let one = [lead.clone(), tail[..1].to_vec()].concat();
            assert!(drawn(&one).is_none(), "{one:?}: one binder fixes no side");
            let both = [lead.clone(), tail.to_vec()].concat();
            assert_drawn(&both, &vertices, &[2, 2, 4]);
            let pending = [both, vec![Step::Fillet { radius: 0.25 }]].concat();
            assert_drawn(&pending, &vertices, &[2, 2, 4]);
        }
    }

    /// **A fused step's incoming arc is drawn to its far end while its
    /// fillet is pending**, and is the fused step's own leg; one with no
    /// far end draws nothing: an entry's, whose spec names where it
    /// starts.
    ///
    /// Red if a fused arc waits for its fillet's next side.
    #[test]
    fn a_fused_arc_is_drawn_before_its_fillet() {
        let quarter = ArcData::Sweep {
            r: 1.0,
            side: ArcSide::Left,
            angle: FRAC_PI_2,
        };
        let lead = [at(0.0, 0.0), to(2.0, 0.0), Step::Tangent];
        for fused in [
            Step::ArcFillet {
                spec: quarter,
                radius: 0.1,
            },
            Step::ArcFilletArc {
                spec: quarter,
                radius: 0.1,
                spec2: ArcData::Radius {
                    r: 1.0,
                    side: ArcSide::Left,
                },
            },
        ] {
            let steps = [lead.to_vec(), vec![fused]].concat();
            assert_drawn(&steps, &[[0.0, 0.0], [2.0, 0.0], [3.0, 1.0]], &[1, 3]);
        }
        let entry = [Step::ArcFillet {
            spec: ArcData::Center {
                c: Point2::new(0.0, -1.0),
                winding: ArcSweep::Cw,
                target: Target::Point(Point2::new(0.0, 0.0)),
            },
            radius: 0.1,
        }];
        assert!(drawn(&entry).is_none(), "it starts at the point it names");
    }

    /// **What is drawn does not depend on where a close would go**: a
    /// side whose start lies behind it on its own line draws like any
    /// other. Red if a side is drawn only where a close could leave it.
    #[test]
    fn a_side_no_close_can_leave_is_drawn() {
        let steps = [
            at(0.0, 0.0),
            to(2.0, 0.0),
            Step::Angle(FRAC_PI_2),
            Step::Fillet { radius: 0.25 },
            at(1.0, 1.0),
            Step::Angle(PI),
            Step::Fillet { radius: 0.25 },
            at(0.0, -1.0),
            Step::Angle(-FRAC_PI_2),
        ];
        let prefix = drawable_prefix(&steps, steps.len(), Tol::witness()).expect("draws");
        assert_eq!(prefix.steps, steps.len(), "every step is drawn");
        assert_eq!(
            prefix.drawn.vertices().last().map(|p| p.to_array()),
            Some([0.0, -1.0])
        );
    }
}
