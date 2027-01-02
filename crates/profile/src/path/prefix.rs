//! **What a loop that does not close still draws**: the longest prefix
//! of its steps the author's own steps fix, and nothing they do not,
//! with what stops it where it stops short ([`drawable_prefix`]); the
//! one judgement of a chain as wrong or only unfinished ([`Short`]); and
//! the place a loop refused before any leg starts at ([`loop_anchor`]).
//!
//! One home for every reader: the viewer's edit preview, and the
//! evaluation of a profile and of a path with its record of what a
//! failed profile wrote (`editor_core::eval::WrittenLoops`), so they say
//! the same of the same steps and draw the same prefix of them.

use geom_core::{Arc2, Ellipse2, Point2, Tol};

use super::open::PlanarChain;
use super::program::{
    ConstructedLoop, DirectedTarget, PrefixEmission, ReplayError, ReplayErrorKind, Step, Target,
    replay_open_recording, replay_recording, replay_recording_emitting,
};
use super::{ArcArrival, FilletTo, LineArrival, PathErrorKind, Rounding};
use crate::ConstructedSegment;
use crate::structure::ReplayStructure;

/// **Where a loop that drew no leg is**: the position its entry binds
/// ([`loop_start`]), or the centre of a whole-loop step (a circle, a
/// split circle, an ellipse, a rectangle). `None` where its first step binds no
/// place.
#[must_use]
pub fn loop_anchor(steps: &[Step<f64>]) -> Option<Point2<f64>> {
    match steps {
        [
            Step::Circle { centre, .. }
            | Step::CircleSplit { centre, .. }
            | Step::Ellipse { centre, .. }
            | Step::Rectangle { centre, .. },
            ..,
        ] => Some(*centre),
        _ => loop_start(steps),
    }
}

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

    /// Per vertex, the arc or ellipse arc that leaves it: `None` where a
    /// line does, and at an open path's tip, which nothing leaves.
    #[must_use]
    pub fn arcs(&self) -> Vec<Option<Curved>> {
        match self {
            Self::Loop(lp) => leaving_arcs(lp),
            Self::Path(path) => (path.legs().map(|leg| arc_of(&leg.segment)))
                .chain([None])
                .collect(),
        }
    }
}

/// **A segment that is no line**, as what draws it reads it.
#[derive(Clone, Copy, Debug)]
pub enum Curved {
    /// A circular arc.
    Arc(Arc2<f64>),
    /// An ellipse arc.
    Ellipse(Ellipse2<f64>),
}

impl Curved {
    /// The carrier's centre.
    #[must_use]
    pub fn centre(self) -> Point2<f64> {
        match self {
            Self::Arc(arc) => arc.centre,
            Self::Ellipse(ellipse) => ellipse.centre,
        }
    }

    /// The farthest the carrier reaches from its centre: the radius, or
    /// the greater semi-axis.
    #[must_use]
    pub fn reach(self) -> f64 {
        match self {
            Self::Arc(arc) => arc.radius,
            Self::Ellipse(ellipse) => ellipse.semi_max(),
        }
    }

    /// The signed sweep about the centre, radians: an ellipse arc's in
    /// its eccentric anomaly.
    #[must_use]
    pub fn sweep(self) -> f64 {
        match self {
            Self::Arc(arc) => arc.sweep,
            Self::Ellipse(ellipse) => ellipse.sweep,
        }
    }

    /// The point at fraction `s` of it from its start `from`.
    #[must_use]
    pub fn point_from(self, from: Point2<f64>, s: f64) -> Point2<f64> {
        match self {
            Self::Arc(arc) => arc.point_from(from, s),
            Self::Ellipse(ellipse) => ellipse.point_from(from, s),
        }
    }
}

/// The curve a segment is, `None` for a line.
fn arc_of(segment: &ConstructedSegment<f64>) -> Option<Curved> {
    match *segment {
        ConstructedSegment::Line { .. } => None,
        ConstructedSegment::Arc { arc, .. } => Some(Curved::Arc(arc)),
        ConstructedSegment::Ellipse { ellipse } => Some(Curved::Ellipse(ellipse)),
    }
}

/// Per vertex of `lp`, the arc or ellipse arc that leaves it, `None`
/// where a line does.
#[must_use]
pub fn leaving_arcs(lp: &ConstructedLoop<f64>) -> Vec<Option<Curved>> {
    lp.segments().iter().map(arc_of).collect()
}

/// **What [`drawable_prefix`] finds**: how far the steps draw, and what
/// refuses to draw further.
#[derive(Clone, Debug)]
pub struct Drawable {
    /// The longest prefix that draws, `None` where none does.
    pub prefix: Option<Prefix>,
    /// The geometric refusal of the steps past it, `None` where they
    /// are only unfinished (a pending fillet, a side half bound). While
    /// it stands no step written after it is drawn.
    pub stopped: Option<ReplayError<f64>>,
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

/// **Where the loop starts**: the point `start` names, or the anchor of
/// a fused entry's incoming arc (the one form the lattice admits there,
/// `center` at a point). The kernel seeds its start from the same field
/// and exposes no seed, so this reads the entry the lattice reads.
pub fn loop_start(steps: &[Step<f64>]) -> Option<Point2<f64>> {
    match steps {
        [Step::Start(start), ..] => Some(*start),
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
/// A longer prefix that does end somewhere and that its open replay
/// refuses on its geometry (a cusp whose straight leg lies back over the
/// one before it, a fillet too flat to store) is what stops the drawing
/// ([`Drawable::stopped`]). The refusal kept is the one the longest such
/// prefix gives, as the shortest prefix giving that kind raised it, so
/// the step it names stays put as steps are written after it.
///
/// Walked back one step at a time because the steps past the last side
/// that draws can be several: a pending fillet and one binder of the
/// side after it. `stop` is the step that raised the refusal
/// ([`ReplayError::raised_at`]), which the replay reached.
#[must_use]
pub fn drawable_prefix(steps: &[Step<f64>], stop: usize, tol: Tol) -> Drawable {
    let start = loop_start(steps);
    let closed = |steps: &[Step<f64>]| {
        let (lp, structure) = replay_recording(steps, tol).ok()?;
        Some((Drawn::Loop(lp), structure))
    };
    let mut stopped: Option<ReplayError<f64>> = None;
    let mut open = |steps: &[Step<f64>]| match replay_open_recording(steps, tol) {
        Ok((path, structure)) => Some((Drawn::Path(path), structure)),
        Err(refused) => {
            let kind = geometry(&refused);
            if kind.is_some() && stopped.as_ref().is_none_or(|kept| geometry(kept) == kind) {
                stopped = Some(refused);
            }
            None
        }
    };
    let prefix = (1..=stop.min(steps.len())).rev().find_map(|end| {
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
    });
    Drawable { prefix, stopped }
}

/// **A chain that is not the loop, or the path, it was read as**: what
/// is said of it, and how far it draws.
#[derive(Clone, Debug)]
pub struct Short {
    /// Why. Where the geometry of the steps already stops the drawing
    /// ([`Drawable::stopped`]), that, since it stands whatever is
    /// written next; else the replay's own refusal.
    pub refused: ReplayError<f64>,
    /// What it draws, `None` where nothing does.
    pub prefix: Option<Prefix>,
}

impl Short {
    /// `steps`, whose replay refused with `refused`. How far they draw
    /// is read aside: it decides nothing for the replay's caller.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped: how far a refused chain draws is read aside; the replay's own decisions are its caller's"
    )]
    #[must_use]
    pub fn of(refused: ReplayError<f64>, steps: &[Step<f64>], tol: Tol) -> Self {
        let drawable =
            geom_core::k_stats::sealed(|| drawable_prefix(steps, refused.raised_at(), tol))
                .dropped_under("F83");
        // Each prefix is drawn as whichever it is, and what stops it is
        // said of what the chain was read as.
        let read = refused.vocabulary();
        Self {
            refused: (drawable.stopped).map_or(refused, |stopped| stopped.read_as(read, steps)),
            prefix: drawable.prefix,
        }
    }

    /// **Whether the chain is only unfinished**: every step follows the
    /// one before it and can be drawn, or waits for the next one to be.
    /// One that is not is wrong. Whether its sides cross is not asked
    /// here: validation asks it of the closed loop.
    #[must_use]
    pub fn is_unfinished(&self) -> bool {
        self.refused.is_unfinished()
    }
}

/// A loop as [`read_loop`] reads it: the loop, its structure record, and
/// where each of its pieces starts and how it runs.
pub type LoopRead = (ConstructedLoop<f64>, ReplayStructure, PrefixEmission<f64>);

/// [`replay_recording_emitting`], a chain that is no loop judged
/// ([`Short`]).
///
/// # Errors
///
/// [`Short`], as [`replay_recording_emitting`] refuses.
pub fn read_loop(steps: &[Step<f64>], tol: Tol) -> Result<LoopRead, Box<Short>> {
    replay_recording_emitting(steps, tol)
        .map_err(|refused| Box::new(Short::of(refused, steps, tol)))
}

/// [`replay_open_recording`], a chain that is no path judged
/// ([`Short`]).
///
/// # Errors
///
/// [`Short`], as [`replay_open_recording`] refuses.
pub fn read_path(
    steps: &[Step<f64>],
    tol: Tol,
) -> Result<(PlanarChain<f64>, ReplayStructure), Box<Short>> {
    replay_open_recording(steps, tol).map_err(|refused| Box::new(Short::of(refused, steps, tol)))
}

/// Which geometric refusal `refused` is, `None` for a step order the
/// lattice refuses or an end it does not allow.
fn geometry(refused: &ReplayError<f64>) -> Option<PathErrorKind> {
    match &refused.kind {
        ReplayErrorKind::Path(source) => Some(source.kind()),
        ReplayErrorKind::Transition { .. } => None,
    }
}

/// A round corner's arrival that ends at the point `start`, ended on
/// [`Target::Start`] in place; `false`, and nothing written, where it ends
/// elsewhere, at its own arc, or on an arc of written radius, which has no
/// `Start` spelling.
fn ends_on_start(rounding: &mut Rounding<f64>, start: Point2<f64>) -> bool {
    let directed = |end: &mut DirectedTarget<f64>| match *end {
        DirectedTarget::Point { p, dir } if p.equals_exactly(start) => {
            *end = DirectedTarget::Start { dir };
            true
        }
        _ => false,
    };
    let line = |to: &mut LineArrival<f64>| match to {
        LineArrival::EndsAt(end) => directed(end),
        LineArrival::Along { .. } => false,
    };
    let arc = |to: &mut ArcArrival<f64>| match to {
        ArcArrival::Center { target, .. } => match target {
            Target::Point(p) if p.equals_exactly(start) => {
                *target = Target::Start;
                true
            }
            _ => false,
        },
        ArcArrival::Via { end, .. } => directed(end),
        ArcArrival::Radius { .. } => false,
    };
    match rounding {
        Rounding::Lines { to, .. } => line(to),
        Rounding::OntoArc { to, .. } => arc(to),
        Rounding::OffArc { to, .. } => match to {
            FilletTo::Line(to) => line(to),
            FilletTo::Arc(to) => arc(to),
        },
    }
}

/// `prefix` with its last step retargeted from the point `start` to
/// [`Target::Start`] — the same leg, spelled as the close — when that
/// step's own end is a target equal to `start`.
fn closed_on_start(prefix: &[Step<f64>], start: Point2<f64>) -> Option<Vec<Step<f64>>> {
    let (last, before) = prefix.split_last()?;
    let mut last = *last;
    if let Step::FilletOne(rounding) = &mut last {
        return ends_on_start(rounding, start).then(|| [before, &[last]].concat());
    }
    let target = match &mut last {
        Step::ArcOnto(target) => {
            let DirectedTarget::Point { p, dir } = *target else {
                return None;
            };
            return p
                .equals_exactly(start)
                .then(|| [before, &[Step::ArcOnto(DirectedTarget::Start { dir })]].concat());
        }
        Step::LineTo(target) | Step::EllipseTo { target, .. } => target,
        Step::ArcTo(spec)
        | Step::FilletArc { spec, .. }
        | Step::ArcFilletArc { spec2: spec, .. } => spec.target_mut()?,
        // No target the step ends on: a binder, a leg by length or to
        // one coordinate, a
        // pending fillet, a fused step whose spec is its INCOMING arc,
        // a close, a complete loop; or one with no `Start` spelling, a
        // far-end anchor. A round corner is read above.
        Step::Start(_)
        | Step::At(_)
        | Step::Angle(_)
        | Step::Toward { .. }
        | Step::Tangent
        | Step::Cusp
        | Step::Turn(_)
        | Step::Line(_)
        | Step::LineToCoordinate { .. }
        | Step::Fillet { .. }
        | Step::ArcFillet { .. }
        | Step::FilletOne(_)
        | Step::FarEndTo(_)
        | Step::CloseTo
        | Step::Circle { .. }
        | Step::CircleSplit { .. }
        | Step::Ellipse { .. }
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
/// `None` where the last steps bind no side, or are a fused entry, whose
/// arc is anchored where it starts and has no end: its refusal in this
/// spelling would be of a step nobody wrote.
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
            Step::ArcFillet { spec, .. }
            | Step::ArcFilletArc { spec, .. }
            | Step::FilletOne(Rounding::OffArc { from: spec, .. }),
        ] => (before, vec![Step::ArcTo(spec)]),
        _ => return None,
    };
    if before.is_empty() {
        return None;
    }
    Some([before, &bound].concat())
}

#[cfg(test)]
mod prefix_rule_rows {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{Drawn, closed_on_start, drawable_prefix, geometry};
    use crate::path::program::{
        ArcData, DirectedTarget, Direction, Step, Target, replay, replay_open,
    };
    use crate::path::verbs::ArcSide;
    use crate::path::{ArcArrival, FilletTo, LineArrival, PathErrorKind, Radius, Rounding};
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom_core::{ArcSweep, Point2, Tol};

    fn start(x: f64, y: f64) -> Step<f64> {
        Step::Start(Point2::new(x, y))
    }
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
        drawable_prefix(steps, stop, tol)
            .prefix
            .map_or(0, |p| match &p.drawn {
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
            (vec![start(0.0, 0.0), to(1.0, 0.0), to(1.0, 0.0)], 1),
            (
                vec![start(0.0, 0.0), to(1.0, 0.0), to(1.0, 1.0), to(1.0, 1.0)],
                2,
            ),
            (
                vec![
                    start(0.0, 0.0),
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

    /// **An `arc_onto` that ends on the start is spelled as the close**,
    /// along the direction it wrote; one that ends elsewhere is not.
    #[test]
    fn an_arc_onto_the_start_is_spelled_as_the_close() {
        let onto = |x, y| {
            Step::ArcOnto(DirectedTarget::Point {
                p: Point2::new(x, y),
                dir: Direction::Toward { dx: -1.0, dy: 0.0 },
            })
        };
        let start = Point2::new(0.0, 0.0);
        let lead = [Step::Start(start), to(0.0, 2.0)];
        let landed = [lead.as_slice(), &[onto(0.0, 0.0)]].concat();
        let closed = closed_on_start(&landed, start).expect("it ends on the start");
        let lp = replay(&closed, Tol::witness()).expect("the close replays");
        let open = replay_open(&landed, Tol::witness()).expect("the path replays");
        assert_eq!(
            format!("{:?}", lp.segments().last()),
            format!("{:?}", open.legs().last().map(|leg| leg.segment)),
            "the same leg"
        );
        let beside = [lead.as_slice(), &[onto(1.0, 0.0)]].concat();
        assert!(closed_on_start(&beside, start).is_none());
    }

    /// What `steps`, unfinished, draw: the vertices, and the step that
    /// drew each leg.
    fn drawn(steps: &[Step<f64>]) -> Option<(Vec<[f64; 2]>, Vec<usize>)> {
        let prefix = drawable_prefix(steps, steps.len(), Tol::witness()).prefix?;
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
        let lead = vec![
            start(0.0, 0.0),
            Step::Angle(0.0),
            Step::Fillet { radius: 0.5 },
        ];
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
        let lead = [start(0.0, 0.0), to(2.0, 0.0), Step::Tangent];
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

    /// **A round corner the fit refuses draws its incoming arc**, whose far
    /// end its spec names, as an older fused step's does.
    #[test]
    fn a_refused_round_corner_draws_its_incoming_arc() {
        let steps = [
            start(0.0, 0.0),
            to(2.0, 0.0),
            Step::Tangent,
            Step::FilletOne(Rounding::OffArc {
                from: ArcData::Sweep {
                    r: 1.0,
                    side: ArcSide::Left,
                    angle: FRAC_PI_2,
                },
                round: LEFT,
                to: FilletTo::Line(LineArrival::Along {
                    p: Point2::new(0.0, 9.0),
                    dir: WEST,
                }),
            }),
        ];
        assert_drawn(&steps, &[[0.0, 0.0], [2.0, 0.0], [3.0, 1.0]], &[1, 3]);
    }

    const WEST: Direction<f64> = Direction::Toward { dx: -1.0, dy: 0.0 };
    const LEFT: Radius<f64> = Radius {
        r: 0.1,
        side: ArcSide::Left,
    };

    /// **A round corner that ends on the start, written as a point, is
    /// closed there** where closing it draws: each arrival with an end and
    /// a `Start` spelling is retargeted, off a ray and off an arc, and the
    /// others are left.
    #[test]
    fn a_round_corner_ending_on_the_start_is_retargeted() {
        let start = Point2::new(0.0, 0.0);
        let off = Point2::new(0.0, 0.5);
        let ends = |p| DirectedTarget::Point { p, dir: WEST };
        let line = |p| FilletTo::Line(LineArrival::EndsAt(ends(p)));
        let center = |p| {
            FilletTo::Arc(ArcArrival::Center {
                c: Point2::new(0.0, -1.0),
                winding: ArcSweep::Ccw,
                target: Target::Point(p),
            })
        };
        let via = |p| {
            FilletTo::Arc(ArcArrival::Via {
                q: Point2::new(1.0, -1.0),
                end: ends(p),
            })
        };
        let steps = |to| {
            let ray = match to {
                FilletTo::Line(to) => Rounding::Lines { r: 0.1, to },
                FilletTo::Arc(to) => Rounding::OntoArc { round: LEFT, to },
            };
            let from = ArcData::Radius {
                r: 1.0,
                side: ArcSide::Left,
            };
            let arc = Rounding::OffArc {
                from,
                round: LEFT,
                to,
            };
            [ray, arc].map(Step::FilletOne)
        };
        let closes = |to| {
            steps(to).map(|step| {
                let closed = closed_on_start(&[step], start)?;
                let [Step::FilletOne(rounding)] = closed[..] else {
                    panic!("{closed:?}");
                };
                Some(rounding.to())
            })
        };
        let west = |dir| matches!(dir, Direction::Toward { dx, dy } if dx == -1.0 && dy == 0.0);
        for to in closes(line(start)) {
            assert!(
                matches!(to, Some(FilletTo::Line(LineArrival::EndsAt(
                    DirectedTarget::Start { dir }
                ))) if west(dir)),
                "{to:?}"
            );
        }
        for to in closes(center(start)) {
            assert!(
                matches!(
                    to,
                    Some(FilletTo::Arc(ArcArrival::Center {
                        target: Target::Start,
                        ..
                    }))
                ),
                "{to:?}"
            );
        }
        for to in closes(via(start)) {
            assert!(
                matches!(to, Some(FilletTo::Arc(ArcArrival::Via {
                    end: DirectedTarget::Start { dir }, ..
                })) if west(dir)),
                "{to:?}"
            );
        }
        for left in [
            line(off),
            center(off),
            via(off),
            FilletTo::Line(LineArrival::Along {
                p: start,
                dir: WEST,
            }),
            FilletTo::Arc(ArcArrival::Radius {
                r: 1.0,
                side: ArcSide::Left,
                p: start,
                dir: WEST,
            }),
        ] {
            assert!(closes(left).iter().all(Option::is_none), "{left:?}");
        }
    }

    /// **What is drawn does not depend on where a close would go**: a
    /// side whose start lies behind it on its own line draws like any
    /// other. Red if a side is drawn only where a close could leave it.
    #[test]
    fn a_side_no_close_can_leave_is_drawn() {
        let steps = [
            start(0.0, 0.0),
            to(2.0, 0.0),
            Step::Angle(FRAC_PI_2),
            Step::Fillet { radius: 0.25 },
            at(1.0, 1.0),
            Step::Angle(PI),
            Step::Fillet { radius: 0.25 },
            at(0.0, -1.0),
            Step::Angle(-FRAC_PI_2),
        ];
        let drawable = drawable_prefix(&steps, steps.len(), Tol::witness());
        assert!(drawable.stopped.is_none(), "{:?}", drawable.stopped);
        let prefix = drawable.prefix.expect("draws");
        assert_eq!(prefix.steps, steps.len(), "every step is drawn");
        assert_eq!(
            prefix.drawn.vertices().last().map(|p| p.to_array()),
            Some([0.0, -1.0])
        );
    }

    /// **What stops a drawing is kept, at the step that first raised it,
    /// while rows are written past it**: here a straight leg that a cusp
    /// sends back over the one before it. A chain that only wants a step
    /// says nothing stops it.
    ///
    /// Red if the refusal is dropped while a fillet is pending, or if it
    /// names the last row written.
    #[test]
    fn what_stops_a_drawing_stays_at_the_step_that_raised_it() {
        let tol = Tol::witness();
        let cusped = [
            start(0.0, 0.0),
            to(4.0, 0.0),
            to(4.0, 3.0),
            Step::Cusp,
            Step::Line(1.0),
            Step::Angle(PI),
            Step::Fillet { radius: 0.2 },
            at(1.0, 1.0),
            Step::Angle(-FRAC_PI_2),
            Step::Fillet { radius: 0.2 },
        ];
        for end in 1..=cusped.len() {
            let drawable = drawable_prefix(&cusped[..end], end, tol);
            let stopped = drawable.stopped.map(|refused| {
                let kind = geometry(&refused).expect("geometric");
                (kind, refused.raised_at())
            });
            let want = (end > 4).then_some((PathErrorKind::CuspDoublesBackOverLeg, 4));
            assert_eq!(stopped, want, "after {end} rows");
        }
    }
}
