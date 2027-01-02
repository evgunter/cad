//! **A document holds any list of steps, and says what is wrong with it
//! only when evaluated** (`[recipe.doors]`), over random lists: a
//! counterexample search. Each run writes a profile, or a path, in one of
//! the shapes the document has ([`Shape`]): one or two chains, or a chain
//! in a block, beside split circles or not, on a frame with a face to
//! trace or on none. Its steps mostly follow one another, and sometimes
//! one does not, or is found from the pen. Then it is edited a step at a
//! time (a step added, put in, taken out or replaced), under an extrude
//! that is there or not and a shell on one of its walls. At every state:
//!
//! - the insert and `SetProgram` doors take it, the saved text loads, and
//!   saves again as the same text;
//! - evaluation answers a value or a typed refusal, the same one for the
//!   loaded document as for the edited, and at the interval lane the same
//!   refusal as at `f64`;
//! - the refusal is the one its chains owe: of the first that is wrong,
//!   or of the closed loops among themselves, or of the first unfinished
//!   one where nothing is wrong ([`owed`]);
//! - it is quiet exactly while it is unfinished and nothing reads it, and
//!   the extrude that reads it has no value where it has none (a path
//!   wrong before its last step is so rarely drawn here that only
//!   `a_path_wrong_before_its_last_step_is_not_quiet` holds that one);
//! - the checks run over it;
//! - a chain called unfinished can be ended ([`can_be_ended`]).
//!
//! Halfway, each run closes its chains ([`closed`]), and goes on editing
//! them. One run in four has a chain with nothing beside it, which then
//! has a value. The states that a run may miss are written down in
//! [`each_state_is_said_of_a_written_outline`].
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/profile/src/path.rs",
    "crates/profile/src/path/",
    "crates/editor-core/src/program.rs",
    "crates/editor-core/src/trace.rs",
    "crates/editor-core/src/step_handle.rs",
    "crates/editor-core/src/edit.rs",
    "crates/editor-core/tests/corpus/",
    "crates/editor-core/tests/fixture/",
    "crates/editor-core/tests/intent_s6_c_trace.rs",
    "crates/editor-core/src/eval/",
    "crates/editor-core/src/persist/",
    "crates/editor-core/tests/outline_held_random.rs",
];

use crate::corpus::eval;
use crate::fixture::{self, ang, insert, len, len2};
use editor_core::{
    AuthoredNode, Dimension, DocEdit, DrawnOn, Formula, LoopEntry, LoopProgram, Node,
    NodeErrorKind, NodeStanding, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget,
    RecipeNodeId, StepId, TraceCrossing, TracePassage, TraceSense, VarId, load, save,
};
use geom_core::{Interval, Point2, Tol};
use profile::path::prefix::{Short, read_loop, read_path};
use profile::{
    ArcData, ArcSide, ArcSweep, ConstructedLoop, ConstructedProfile, DirectedTarget, Direction,
    ProfileError, ReplayErrorKind, SketchPlane, Step, Target, Vocabulary, chain_shape,
};
use test_utils::fuzz::Rng;

/// A point on a coarse grid, so coincidences happen.
fn point(r: &mut Rng) -> Point2<f64> {
    Point2::new(r.below(9) as f64 - 4.0, r.below(9) as f64 - 4.0)
}

fn target(r: &mut Rng) -> Target<f64> {
    match r.below(6) {
        0 => Target::Start,
        1 => Target::StartArriving,
        _ => Target::Point(point(r)),
    }
}

/// [`target`], with a direction it is arrived at along.
fn directed(r: &mut Rng) -> DirectedTarget<f64> {
    let dir = match r.below(2) {
        0 => Direction::Angle((r.below(8) as f64) * core::f64::consts::FRAC_PI_4),
        _ => Direction::Toward {
            dx: r.below(3) as f64 - 1.0,
            dy: r.below(3) as f64 - 0.5,
        },
    };
    match target(r) {
        Target::Point(p) => DirectedTarget::Point { p, dir },
        Target::Start => DirectedTarget::Start { dir },
        Target::StartArriving => DirectedTarget::StartArriving,
    }
}

fn arc(r: &mut Rng) -> ArcData<f64> {
    let side = [ArcSide::Left, ArcSide::Right][r.below(2)];
    match r.below(7) {
        0 => ArcData::Radius {
            r: r.range(0.5, 3.0),
            side,
        },
        1 => ArcData::Bulge {
            target: target(r),
            b: r.range(-0.8, 0.8),
        },
        2 => ArcData::Via {
            q: point(r),
            target: target(r),
        },
        3 => ArcData::Center {
            c: point(r),
            winding: [ArcSweep::Ccw, ArcSweep::Cw][r.below(2)],
            target: target(r),
        },
        4 => ArcData::Sweep {
            r: r.range(0.5, 3.0),
            side,
            angle: r.range(0.2, 2.5),
        },
        5 => ArcData::ArcLen {
            r: r.range(0.5, 3.0),
            side,
            len: r.range(0.3, 3.0),
        },
        _ => ArcData::End { target: target(r) },
    }
}

/// Any step a chain is recorded with, whether or not it can follow.
fn any_recorded(r: &mut Rng) -> Step<f64> {
    let radius = r.range(0.1, 1.0);
    match r.below(20) {
        0 => match r.below(2) {
            0 => Step::Start(point(r)),
            _ => Step::At(point(r)),
        },
        1 => Step::Angle((r.below(8) as f64) * core::f64::consts::FRAC_PI_4),
        2 => Step::Toward {
            dx: r.below(3) as f64 - 1.0,
            dy: r.below(3) as f64 - 0.5,
        },
        3 => Step::Tangent,
        4 => Step::Cusp,
        5 => Step::Turn(r.range(-2.0, 2.0)),
        6 => Step::Line(r.range(0.5, 5.0)),
        7..=10 => Step::LineTo(target(r)),
        11 => Step::ArcTo(ArcData::End { target: target(r) }),
        12 => Step::ArcOnto(directed(r)),
        13 => Step::ArcTo(arc(r)),
        14 => Step::Fillet { radius },
        15 => Step::FilletArc {
            radius,
            spec: arc(r),
        },
        16 => Step::ArcFillet {
            spec: arc(r),
            radius,
        },
        17 => Step::FarEndTo(point(r)),
        18 => Step::ArcFilletArc {
            spec: arc(r),
            radius,
            spec2: arc(r),
        },
        _ => Step::CloseTo,
    }
}

/// One step as the document writes it, and as the kernel records it
/// where it holds no step found from the pen.
#[derive(Debug, Clone)]
struct Written(ProgramStep<Formula>, Option<Step<f64>>);

/// A step found from the pen, one that reads the traced face where
/// `traces`.
fn any_pen(r: &mut Rng, traces: bool) -> Written {
    let at = r.below(5) as f64 * 0.5 - 1.0;
    let target = match r.below(if traces { 4 } else { 2 }) {
        0 => ProgramTarget::AtX(len(at)),
        1 => ProgramTarget::AtY(len(at)),
        _ => ProgramTarget::OnTrace {
            face: 0,
            crossing: TraceCrossing::first([TracePassage::Leave, TracePassage::Enter][r.below(2)]),
        },
    };
    let step = match r.below(if traces { 3 } else { 2 }) {
        0 | 1 => ProgramStep::LineTo(target),
        _ => ProgramStep::AlongTrace {
            sense: TraceSense::Against,
        },
    };
    Written(step, None)
}

fn any_step(r: &mut Rng) -> Written {
    written(any_recorded(r))
}

/// `step` as the document writes it.
fn written(step: Step<f64>) -> Written {
    match LoopProgram::from_recorded(&[step]).expect("a step of finite numbers") {
        LoopProgram::Chain(steps) => Written(steps[0].clone(), Some(step)),
        other => panic!("a chain's step records as {other:?}"),
    }
}

/// `steps` as the kernel records them, `None` where one is found from
/// the pen.
fn recorded(steps: &[Written]) -> Option<Vec<Step<f64>>> {
    steps.iter().map(|step| step.1).collect()
}

/// A step to put after `before`: four times in five one that can follow.
fn step_after(r: &mut Rng, shape: Shape, before: &[Written]) -> Written {
    if shape.pen && r.below(4) == 0 {
        return any_pen(r, shape.traces);
    }
    let forms = recorded(before).filter(|_| r.below(5) > 0);
    let Some(mut forms) = forms.map(|steps| steps.iter().map(Step::form).collect::<Vec<_>>())
    else {
        return any_step(r);
    };
    for _ in 0..40 {
        let step = any_step(r);
        forms.push(step.1.expect("no step from the pen").form());
        let follows = match chain_shape(&forms) {
            Ok(_) => true,
            Err(fault) => fault.step == forms.len(),
        };
        if follows {
            return step;
        }
        forms.pop();
    }
    any_step(r)
}

type Chains = Vec<Vec<Written>>;

/// `chains`, changed in one step of one of them, with each step's kept
/// id.
fn edited(r: &mut Rng, shape: Shape, chains: &mut Chains, ids: &mut [Vec<Option<StepId>>]) {
    let at = r.below(chains.len());
    let (steps, ids) = (&mut chains[at], &mut ids[at]);
    match r.below(6) {
        0 if !steps.is_empty() => {
            let gone = r.below(steps.len());
            steps.remove(gone);
            ids.remove(gone);
        }
        1 if !steps.is_empty() => {
            let changed = r.below(steps.len());
            steps[changed] = step_after(r, shape, &steps[..changed]);
        }
        2 => {
            let put = r.below(steps.len() + 1);
            steps.insert(put, step_after(r, shape, &steps[..put]));
            ids.insert(put, None);
        }
        _ => {
            steps.push(step_after(r, shape, steps));
            ids.push(None);
        }
    }
}

/// What the chains are written into, which no edit changes.
#[derive(Debug, Clone, Copy)]
struct Shape {
    /// A path, of one chain and nothing beside it.
    path: bool,
    /// Some of its steps are found from the pen.
    pen: bool,
    /// Drawn on a frame, with the cylinder's wall to trace.
    traces: bool,
    /// The first chain is a block's, drawn once per value of an index of
    /// two.
    block: bool,
    /// The centres of the split circles written after the chains.
    circles: &'static [[f64; 2]],
}

/// What every run's document starts with: an index of two and a cylinder
/// whose wall a profile can trace.
struct Base {
    doc: ProfileDoc,
    index: VarId,
    on: DrawnOn<editor_core::Operand>,
}

fn base() -> Base {
    use crate::intent_s6_c_trace::{cylinder, face};
    let (doc, cyl) = cylinder(1.0, None);
    let wall = face(&eval(&doc), cyl, geom::SurfaceKind::Cylinder);
    let read = editor_core::Operand::output(cyl, 0);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &read,
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let on = DrawnOn {
        frame,
        faces: vec![editor_core::Operand::select(read, vec![wall])],
    };
    let (doc, index) = fixture::index(doc, "k", 2);
    Base { doc, index, on }
}

impl Base {
    fn loops(&self, shape: Shape, chains: &Chains) -> Vec<LoopEntry<Formula>> {
        let mut loops: Vec<_> = (chains.iter().enumerate())
            .map(|(at, steps)| {
                let body = LoopProgram::Chain(steps.iter().map(|s| s.0.clone()).collect());
                if shape.block && at == 0 {
                    let index = Formula::var(self.index, Dimension::Count);
                    LoopEntry::Each { index, body }
                } else {
                    body.into()
                }
            })
            .collect();
        loops.extend((shape.circles.iter()).map(|&centre| {
            LoopEntry::Drawn(LoopProgram::CircleSplit {
                centre: len2(centre),
                radius: len(1.0),
                n: 3,
                phase: ang(0.0),
            })
        }));
        loops
    }

    fn node(&self, shape: Shape, chains: &Chains) -> AuthoredNode {
        let program = ProfileProgram {
            loops: self.loops(shape, chains),
            ids: Vec::new(),
            on: shape.traces.then(|| self.on.clone()),
        };
        if shape.path {
            Node::Path(program)
        } else {
            Node::Profile(program)
        }
    }
}

/// What split circles a run has: none, one over the grid's corner, so a
/// chain can cross it, go round it or miss it, two that cross, and two
/// apart.
const CIRCLES: [&[[f64; 2]]; 6] = [
    &[],
    &[],
    &[],
    &[[3.0, 3.0]],
    &[[3.0, 3.0], [4.0, 3.0]],
    &[[3.0, 3.0], [9.0, 3.0]],
];

/// The loops that close, each with the written loop it is.
type ClosedLoops = Vec<(u32, ConstructedLoop<f64>)>;

/// **What the chains owe**, each read on its own.
enum Owed {
    /// Every one is a loop, or a path.
    Whole,
    /// This written chain's refusal: the first that is wrong, or where
    /// none is the first unfinished one.
    Chain(u32, Box<Short>),
}

/// What `chains` owe, with each closed one and its written loop: `None`
/// where a step found from the pen makes them no recorded ones.
fn owed(shape: Shape, chains: &Chains) -> Option<(Owed, ClosedLoops)> {
    let tol = Tol::witness();
    let mut steps: Vec<Vec<Step<f64>>> = (chains.iter())
        .map(|c| recorded(c))
        .collect::<Option<_>>()?;
    steps.extend((shape.circles.iter()).map(|&[x, y]| {
        vec![Step::CircleSplit {
            centre: Point2::new(x, y),
            radius: 1.0,
            n: 3,
            phase: 0.0,
        }]
    }));
    let (mut closed, mut short) = (Vec::new(), Vec::new());
    for (at, steps) in (0u32..).zip(&steps) {
        if shape.path {
            short.extend(read_path(steps, tol).err().map(|refused| (at, refused)));
            continue;
        }
        match read_loop(steps, tol) {
            Ok((lp, ..)) if shape.block && at == 0 => closed.extend([(at, lp.clone()), (at, lp)]),
            Ok((lp, ..)) => closed.push((at, lp)),
            Err(refused) => short.push((at, refused)),
        }
    }
    let wrong = short.iter().position(|(_, short)| !short.is_unfinished());
    let owed = match short.is_empty() {
        true => Owed::Whole,
        false => {
            let (at, refused) = short.swap_remove(wrong.unwrap_or(0));
            Owed::Chain(at, refused)
        }
    };
    Some((owed, closed))
}

/// What a state of the document is, by what evaluation says of its
/// outline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    /// It has a value.
    Drawn,
    /// Its closed loops cross, or do not nest.
    Crossed,
    Unfinished,
    /// A step cannot follow the one before it.
    OutOfOrder,
    /// A step's geometry refuses.
    Geometry,
    /// Closed loops wrong among themselves beside an unfinished one.
    Beside,
    /// A step is found from the pen, so the oracle does not replay it.
    FromThePen,
}

/// Whether `error` is the refusal `owed`, at the same step.
fn is_refusal(error: &profile::ReplayError<f64>, owed: &profile::ReplayError<f64>) -> bool {
    error.raised_at() == owed.raised_at()
        && error.step() == owed.step()
        && match (&error.kind, &owed.kind) {
            (ReplayErrorKind::Path(a), ReplayErrorKind::Path(b)) => a.kind() == b.kind(),
            (
                ReplayErrorKind::Transition { state, verb },
                ReplayErrorKind::Transition { state: s, verb: v },
            ) => state == s && verb == v,
            _ => false,
        }
}

/// `kind` held against what the chains owe.
fn answers(
    kind: Option<&NodeErrorKind>,
    path: bool,
    (owed, closed): (Owed, ClosedLoops),
) -> Result<State, String> {
    // What refuses the closed loops, and which written loops it names.
    let among = |loops: &[(u32, ConstructedLoop<f64>)]| {
        let of = loops.iter().map(|(_, lp)| lp.clone()).collect();
        ConstructedProfile::new(SketchPlane::xy(), of)
            .validate(Tol::witness())
            .err()
            .map(|e| {
                let at: Vec<u32> = (e.places().loops_touched().iter())
                    .map(|&i| loops[i].0)
                    .collect();
                (e, at)
            })
    };
    // The refusal evaluation says of the loops drawn, and the written
    // loops it names.
    let validated = match kind {
        Some(NodeErrorKind::Profile(e)) => {
            let at = e.places().loops_touched();
            Some((e, at.iter().map(|&i| i as u32).collect()))
        }
        Some(NodeErrorKind::RepeatedProfile { error, at }) => Some((
            &**error,
            at.iter().map(|(_, written, _)| *written).collect(),
        )),
        _ => None,
    };
    let same = |(said, at): (&ProfileError, Vec<u32>), owed: &(ProfileError, Vec<u32>)| {
        core::mem::discriminant(said) == core::mem::discriminant(&owed.0) && at == owed.1
    };
    match (owed, validated) {
        (Owed::Whole, said) => match (said, kind, among(&closed)) {
            (Some(said), _, Some(owed)) if same(said.clone(), &owed) => Ok(State::Crossed),
            (None, None, None) => Ok(State::Drawn),
            (_, kind, owed) => Err(format!("whole, it says {kind:?}, and owes {owed:?}")),
        },
        (Owed::Chain(at, short), Some(said)) => {
            let owed = among(&closed);
            if short.is_unfinished()
                && !matches!(said.0, ProfileError::MultipleOuterLoops { .. })
                && owed.as_ref().is_some_and(|owed| same(said.clone(), owed))
            {
                return Ok(State::Beside);
            }
            Err(format!(
                "it says {said:?}, the closed loops {owed:?}, and loop {at} owes {}",
                short.refused
            ))
        }
        (Owed::Chain(at, short), None) => {
            let Some(NodeErrorKind::ProfileReplay { loop_, error, .. }) = kind else {
                return Err(format!(
                    "it says {kind:?}, and loop {at} owes {}",
                    short.refused
                ));
            };
            let read = [Vocabulary::Program, Vocabulary::Path][usize::from(path)];
            if *loop_ != at || error.vocabulary() != read || !is_refusal(error, &short.refused) {
                return Err(format!(
                    "it says loop {loop_}: {error}, and loop {at} owes {}",
                    short.refused
                ));
            }
            if short.is_unfinished()
                && let Some((e, _)) = among(&closed)
                && !matches!(e, ProfileError::MultipleOuterLoops { .. })
            {
                return Err(format!("it is unfinished only, and its closed loops: {e}"));
            }
            Ok(match (short.is_unfinished(), &error.kind) {
                (true, _) => State::Unfinished,
                (false, ReplayErrorKind::Transition { .. }) => State::OutOfOrder,
                (false, ReplayErrorKind::Path(_)) => State::Geometry,
            })
        }
    }
}

/// `doc` held against `chains`: every claim of the module's list.
fn holds(
    doc: &ProfileDoc,
    (outline, reader): (RecipeNodeId, Option<RecipeNodeId>),
    (shape, chains): (Shape, &Chains),
    aside: bool,
) -> Result<State, String> {
    let tol = Tol::witness();
    let text = save(doc, tol).map_err(|e| format!("the save door: {e}"))?;
    let loaded = load(&text, tol).map_err(|e| format!("the load door: {e}"))?;
    if save(&loaded, tol).ok().as_ref() != Some(&text) {
        return Err("the loaded document saves as another text".to_owned());
    }
    let ev = eval::<f64>(doc);
    let again = eval::<f64>(&loaded);
    let kind = fixture::own_failure(&ev, outline).map(|e| &e.kind);
    let said = kind.map(ToString::to_string);
    let reloaded = fixture::own_failure(&again, outline).map(|e| e.kind.to_string());
    if said != reloaded {
        return Err(format!("loaded, it says {reloaded:?}, and before {said:?}"));
    }
    if aside {
        let lane = eval::<Interval>(doc);
        let lane = fixture::own_failure(&lane, outline).map(|e| e.kind.to_string());
        if said.is_some() && lane != said {
            return Err(format!("the interval lane says {lane:?}, and f64 {said:?}"));
        }
        let config = editor_core::ChecksConfig::default();
        editor_core::run_checks(doc, &ev, &config, &editor_core::Stop::default(), tol)
            .map_err(|e| format!("the checks: {e:?}"))?;
    }
    let state = match owed(shape, chains) {
        Some(owed) => answers(kind, shape.path, owed)?,
        None => State::FromThePen,
    };
    let quiet = kind.is_some_and(NodeErrorKind::is_unfinished);
    // A block's index is bound by the block, so nothing yields the node.
    if ev.unfinished(outline) != (quiet && reader.is_none()) {
        return Err(format!(
            "it is quiet: {}, unfinished: {quiet}, read: {}",
            ev.unfinished(outline),
            reader.is_some()
        ));
    }
    if let (Some(reader), Some(_)) = (reader, kind)
        && !matches!(ev.usable(reader), Err(NodeStanding::Poisoned { .. }))
    {
        return Err(format!("its reader answers {:?}", ev.stand(reader)));
    }
    Ok(state)
}

/// A shell on a wall `extrude` has as `outline` is structured, where the
/// document takes one.
fn shelled(
    r: &mut Rng,
    doc: &ProfileDoc,
    (outline, extrude): (RecipeNodeId, RecipeNodeId),
) -> Option<ProfileDoc> {
    let Some(Node::Profile(held)) = doc.node(outline) else {
        panic!("the outline is a profile")
    };
    let pieces: Vec<_> = held
        .partition()
        .ok()?
        .possible_pieces()
        .iter()
        .cloned()
        .collect();
    if pieces.is_empty() {
        return None;
    }
    let piece = pieces[r.below(pieces.len())].clone();
    let wall = fixture::fname(extrude, editor_core::RoleSeg::Lateral(piece.into()));
    let shell = DocEdit::InsertNode {
        node: Box::new(Node::shell(
            extrude,
            len(0.01),
            crate::fixture::flat(vec![wall]),
        )),
        fresh: Vec::new(),
    };
    doc.apply(&shell, Tol::witness())
        .ok()
        .map(|taken| taken.doc)
}

/// How a chain reads: `None` where it is a loop, or a path.
fn short(path: bool, steps: &[Step<f64>]) -> Option<Box<Short>> {
    let tol = Tol::witness();
    if path {
        read_path(steps, tol).err()
    } else {
        read_loop(steps, tol).err()
    }
}

/// The steps a chain is ended with: each that closes first, `start` for
/// a chain of no steps, then points all round, near and far.
fn ends(path: bool) -> Vec<Step<f64>> {
    let mut ends = Vec::new();
    if !path {
        ends.extend([
            Step::LineTo(Target::Start),
            Step::CloseTo,
            Step::ArcTo(ArcData::End {
                target: Target::Start,
            }),
            Step::ArcTo(ArcData::Bulge {
                target: Target::Start,
                b: 0.4,
            }),
            Step::ArcOnto(DirectedTarget::StartArriving),
        ]);
    }
    ends.extend([
        Step::Start(Point2::new(0.0, 0.0)),
        Step::Line(1.5),
        Step::Line(20.0),
        Step::Tangent,
    ]);
    for side in [ArcSide::Left, ArcSide::Right] {
        for r in [0.7, 6.0, 40.0] {
            ends.push(Step::ArcTo(ArcData::Sweep {
                r,
                side,
                angle: 1.0,
            }));
            ends.push(Step::ArcTo(ArcData::Radius { r, side }));
        }
    }
    for far in [0.9, 3.3, 9.0, 40.0] {
        for eighth in 0..8 {
            let at = f64::from(eighth) * core::f64::consts::FRAC_PI_4 + 0.3;
            let to = Point2::new(far * at.cos(), far * at.sin());
            ends.extend([
                Step::LineTo(Target::Point(to)),
                Step::FarEndTo(to),
                Step::At(to),
            ]);
            if far < 1.0 {
                ends.push(Step::Angle(at));
            }
        }
    }
    ends
}

/// **Steps that end `steps`**, at most `deep` of them, of the kinds
/// [`ends`] lists: `steps` with the shortest such list.
fn ended(path: bool, steps: &[Step<f64>], deep: usize) -> Option<Vec<Step<f64>>> {
    let pool = ends(path);
    let mut open = vec![steps.to_vec()];
    for _ in 0..=deep {
        let mut next = Vec::new();
        for chain in open {
            match short(path, &chain) {
                None => return Some(chain),
                Some(short) if short.is_unfinished() => next.extend(pool.iter().map(|&step| {
                    let mut longer = chain.clone();
                    longer.push(step);
                    longer
                })),
                _ => {}
            }
        }
        open = next;
    }
    None
}

/// Whether `steps` hold a fillet that is not drawn yet: the side it waits
/// for may be one that no value of it can take.
fn waits(path: bool, steps: &[Step<f64>]) -> bool {
    let drawn = short(path, steps)
        .and_then(|short| short.prefix)
        .map_or(0, |prefix| prefix.steps);
    (1..).zip(steps).any(|(end, step)| match step {
        Step::Fillet { .. } | Step::FilletArc { .. } => end > drawn,
        // The last step drawn may be one of these by its arc alone.
        Step::ArcFillet { .. } | Step::ArcFilletArc { .. } => end >= drawn,
        _ => false,
    })
}

/// How many steps past an unfinished chain [`ended`] looks.
const DEEP: usize = 3;

/// `steps`, cut back as far as it must be and then ended: a loop that
/// stands alone, or a path.
fn made_whole(path: bool, steps: &[Written]) -> Vec<Written> {
    for kept in (0..=steps.len()).rev() {
        let Some(chain) = recorded(&steps[..kept]) else {
            continue;
        };
        if waits(path, &chain) {
            continue;
        }
        let Some(whole) = ended(path, &chain, DEEP) else {
            continue;
        };
        if path || stands(&whole) {
            let added = whole[kept..].iter().map(|&step| written(step));
            return steps[..kept].iter().cloned().chain(added).collect();
        }
    }
    unreachable!("a chain of no steps can be ended")
}

/// Whether the loop `whole` replays to is valid alone.
fn stands(whole: &[Step<f64>]) -> bool {
    let tol = Tol::witness();
    let (lp, ..) = read_loop(whole, tol).expect("the chain closes");
    ConstructedProfile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .is_ok()
}

/// `chains`, each made whole ([`made_whole`]), with each kept step's id.
fn closed(path: bool, chains: &mut Chains, ids: &mut [Vec<Option<StepId>>]) {
    for (steps, ids) in chains.iter_mut().zip(ids) {
        let whole = made_whole(path, steps);
        let kept = (steps.iter().zip(&whole))
            .take_while(|(was, is)| was.0 == is.0)
            .count();
        ids.truncate(kept);
        ids.resize(whole.len(), None);
        *steps = whole;
    }
}

/// **A chain called unfinished can be ended**, but for one that
/// [`waits`].
fn can_be_ended(shape: Shape, chains: &Chains) -> Result<(), String> {
    for steps in chains.iter().filter_map(|steps| recorded(steps)) {
        let unfinished = short(shape.path, &steps).is_some_and(|short| short.is_unfinished());
        if unfinished && !waits(shape.path, &steps) && ended(shape.path, &steps, DEEP).is_none() {
            return Err(format!("unfinished, and nothing ends it: {steps:?}"));
        }
    }
    Ok(())
}

/// The turn at which every run closes its chains.
const CLOSES: usize = 4;

#[test]
fn a_document_holds_any_steps_and_evaluation_says_what_is_wrong() {
    let mut r = test_utils::fuzz::start("outline-held-random");
    let runs = test_utils::fuzz::scaled(24);
    let base = base();
    for run in 0..runs {
        // One chain with nothing beside it, which has a value once closed.
        let alone = run % 4 == 0;
        let path = r.below(5) == 0;
        let traces = !path && r.below(5) == 0;
        let shape = Shape {
            path,
            pen: traces || r.below(5) == 0,
            traces,
            block: !alone && !path && r.below(5) == 0,
            circles: if alone || path {
                &[]
            } else {
                CIRCLES[r.below(CIRCLES.len())]
            },
        };
        let many = if alone || path { 1 } else { 1 + r.below(2) };
        let mut chains: Chains = (0..many)
            .map(|_| {
                let mut steps = Vec::new();
                for _ in 0..r.below(5) {
                    steps.push(step_after(&mut r, shape, &steps));
                }
                steps
            })
            .collect();
        let (mut doc, outline) = insert(base.doc.clone(), base.node(shape, &chains));
        let mut reader = None;
        if !path && r.below(2) == 0 {
            let (with, extrude) = insert(
                doc,
                Node::Extrude {
                    profile: outline.into(),
                    distance: len(1.0),
                    slide: editor_core::straight(),
                },
            );
            (doc, reader) = (with, Some(extrude));
        }
        for turn in 0..8 {
            if let Some(extrude) = reader.filter(|_| turn % 4 == 0)
                && let Some(with) = shelled(&mut r, &doc, (outline, extrude))
            {
                doc = with;
            }
            let aside = (run + turn) % 4 == 0;
            let held = holds(&doc, (outline, reader), (shape, &chains), aside).and_then(|state| {
                if alone && turn == CLOSES + 1 && state != State::Drawn {
                    return Err(format!("closed and alone, it is {state:?}"));
                }
                if aside {
                    can_be_ended(shape, &chains)?;
                }
                Ok(())
            });
            if let Err(what) = held {
                panic!(
                    "{what}\n{shape:?} {chains:?}\n{}",
                    test_utils::fuzz::replay()
                );
            }
            let Some(Node::Profile(program) | Node::Path(program)) = doc.node(outline) else {
                panic!("the outline is held")
            };
            let mut ids = program.kept_in_place();
            if turn == CLOSES {
                closed(path, &mut chains, &mut ids);
            } else {
                edited(&mut r, shape, &mut chains, &mut ids);
            }
            let put = DocEdit::SetProgram {
                node: outline,
                loops: base.loops(shape, &chains),
                ids,
                fresh: Vec::new(),
            };
            doc = match doc.apply(&put, Tol::witness()) {
                Ok(applied) => applied.doc,
                Err(refused) => panic!(
                    "the edit door: {refused}\n{shape:?} {chains:?}\n{}",
                    test_utils::fuzz::replay()
                ),
            };
        }
    }
}

/// **Each state that [`holds`] tells apart**, written down: the search
/// above need not reach the rare ones.
#[test]
fn each_state_is_said_of_a_written_outline() {
    let to = |x, y| written(Step::LineTo(Target::Point(Point2::new(x, y))));
    let start = |x, y| written(Step::Start(Point2::new(x, y)));
    let home = || written(Step::LineTo(Target::Start));
    let square = || {
        vec![
            start(0.0, 0.0),
            to(2.0, 0.0),
            to(2.0, 2.0),
            to(0.0, 2.0),
            home(),
        ]
    };
    let open = || square()[..4].to_vec();
    let from_the_pen = Written(ProgramStep::LineTo(ProgramTarget::AtX(len(1.0))), None);
    let shape = Shape {
        path: false,
        pen: false,
        traces: false,
        block: false,
        circles: &[],
    };
    let crossing = Shape {
        circles: CIRCLES[4],
        ..shape
    };
    let bowtie = vec![
        start(0.0, 0.0),
        to(2.0, 2.0),
        to(2.0, 0.0),
        to(0.0, 2.0),
        home(),
    ];
    // A quarter of a unit circle in a mode that fixes its own departure,
    // from a direction bound along it, or off it.
    let quarter = |heading, spec| {
        vec![
            start(0.0, 0.0),
            written(Step::Angle(heading)),
            written(Step::ArcTo(spec)),
            to(0.0, 1.0),
            home(),
        ]
    };
    let target = Target::Point(Point2::new(1.0, 1.0));
    let half = core::f64::consts::FRAC_1_SQRT_2;
    let modes = [
        ArcData::Bulge {
            target,
            b: core::f64::consts::FRAC_PI_8.tan(),
        },
        ArcData::Via {
            q: Point2::new(half, 1.0 - half),
            target,
        },
        ArcData::Center {
            c: Point2::new(0.0, 1.0),
            winding: ArcSweep::Ccw,
            target,
        },
    ];
    let along = modes.map(|spec| (State::Drawn, shape, quarter(0.0, spec)));
    let off = modes.map(|spec| (State::Geometry, shape, quarter(0.5, spec)));
    let base = base();
    for (state, shape, steps) in [
        (State::Drawn, shape, square()),
        (State::Crossed, shape, bowtie),
        (State::Unfinished, shape, open()),
        (
            State::OutOfOrder,
            shape,
            vec![start(0.0, 0.0), written(Step::Line(1.0))],
        ),
        (State::Geometry, shape, vec![start(0.0, 0.0), to(0.0, 0.0)]),
        (State::Beside, crossing, open()),
        (
            State::FromThePen,
            shape,
            vec![start(0.0, 0.0), from_the_pen],
        ),
    ]
    .into_iter()
    .chain(along)
    .chain(off)
    {
        let chains = vec![steps];
        let (doc, outline) = insert(base.doc.clone(), base.node(shape, &chains));
        let said = holds(&doc, (outline, None), (shape, &chains), true);
        assert_eq!(said, Ok(state), "{chains:?}");
    }

    // A shell on a wall of the square, whose last side is then taken out.
    let mut chains = vec![square()];
    let (doc, outline) = insert(base.doc.clone(), base.node(shape, &chains));
    let (doc, extrude) = insert(
        doc,
        Node::Extrude {
            profile: outline.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let mut r = Rng::from_seed(1);
    let doc = shelled(&mut r, &doc, (outline, extrude)).expect("a wall to open");
    let Some(Node::Profile(program)) = doc.node(outline) else {
        panic!("the outline is held")
    };
    let mut ids = program.kept_in_place();
    ids[0].truncate(1);
    chains[0].truncate(1);
    let put = DocEdit::SetProgram {
        node: outline,
        loops: base.loops(shape, &chains),
        ids,
        fresh: Vec::new(),
    };
    let taken = doc.apply(&put, Tol::witness()).expect("the edit door");
    assert!(
        !fixture::without_anonymous(&taken.maintenance).is_empty(),
        "the wall's name is stranded"
    );
    let said = holds(&taken.doc, (outline, Some(extrude)), (shape, &chains), true);
    assert_eq!(said, Ok(State::Unfinished));
}
