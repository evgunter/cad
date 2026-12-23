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
//!   the extrude that reads it has no value where it has none;
//! - the checks run over it.
//!
//! The run asserts that it reached each of these ends, so a change to the
//! generator cannot leave it vacuous.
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
    AuthoredNode, Dimension, DocEdit, DrawnOn, Formula, LoopProgram, Node, NodeErrorKind,
    NodeStanding, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, StepId,
    TraceCrossing, TracePassage, TraceSense, VarId, load, save,
};
use geom_core::{Interval, Point2, Tol};
use profile::path::prefix::{Short, read_loop, read_path};
use profile::{
    ArcData, ArcSide, ArcSweep, ConstructedLoop, ConstructedProfile, ProfileError, ReplayErrorKind,
    SketchPlane, Step, Target, Vocabulary, chain_shape,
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

fn arc(r: &mut Rng) -> ArcData<f64> {
    let side = [ArcSide::Left, ArcSide::Right][r.below(2)];
    match r.below(6) {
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
        _ => ArcData::ArcLen {
            r: r.range(0.5, 3.0),
            side,
            len: r.range(0.3, 3.0),
        },
    }
}

/// Any step a chain is recorded with, whether or not it can follow.
fn any_recorded(r: &mut Rng) -> Step<f64> {
    let radius = r.range(0.1, 1.0);
    match r.below(21) {
        0 => Step::At(point(r)),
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
        11 => Step::ContinueTo(target(r)),
        12 => Step::TangentArcTo(target(r)),
        13 => Step::ArcOnto(target(r)),
        14 => Step::ArcTo(arc(r)),
        15 => Step::Fillet { radius },
        16 => Step::FilletArc {
            radius,
            spec: arc(r),
        },
        17 => Step::ArcFillet {
            spec: arc(r),
            radius,
        },
        18 => Step::FarEndTo(point(r)),
        19 => Step::ArcFilletArc {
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
    let step = match r.below(if traces { 4 } else { 3 }) {
        0 | 1 => ProgramStep::LineTo(target),
        2 => ProgramStep::ContinueTo(target),
        _ => ProgramStep::AlongTrace {
            sense: TraceSense::Against,
        },
    };
    Written(step, None)
}

fn any_step(r: &mut Rng) -> Written {
    let step = any_recorded(r);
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
        &editor_core::Frame::IDENTITY,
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
    fn loops(&self, shape: Shape, chains: &Chains) -> Vec<LoopProgram<Formula>> {
        let mut loops: Vec<_> = (chains.iter())
            .map(|steps| LoopProgram::Chain(steps.iter().map(|s| s.0.clone()).collect()))
            .collect();
        if shape.block {
            let body = Box::new(loops[0].clone());
            let index = Formula::var(self.index, Dimension::Count);
            loops[0] = LoopProgram::Each { index, body };
        }
        loops.extend(
            (shape.circles.iter()).map(|&centre| LoopProgram::CircleSplit {
                centre: len2(centre),
                radius: len(1.0),
                n: 3,
                phase: ang(0.0),
            }),
        );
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
            Ok((lp, _)) if shape.block && at == 0 => closed.extend([(at, lp.clone()), (at, lp)]),
            Ok((lp, _)) => closed.push((at, lp)),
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

/// What the states reached, over a run.
#[derive(Debug, Default)]
struct Reached {
    drawn: usize,
    unfinished: usize,
    out_of_order: usize,
    geometry: usize,
    /// Closed loops wrong among themselves beside an unfinished one.
    beside: usize,
    /// States whose steps the oracle does not replay.
    from_the_pen: usize,
    shells: usize,
    stranded: usize,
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
    reached: &mut Reached,
) -> Result<(), String> {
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
            (Some(said), _, Some(owed)) if same(said.clone(), &owed) => Ok(()),
            (None, None, None) => {
                reached.drawn += 1;
                Ok(())
            }
            (_, kind, owed) => Err(format!("whole, it says {kind:?}, and owes {owed:?}")),
        },
        (Owed::Chain(at, short), Some(said)) => {
            let owed = among(&closed);
            if short.is_unfinished()
                && !matches!(said.0, ProfileError::MultipleOuterLoops { .. })
                && owed.as_ref().is_some_and(|owed| same(said.clone(), owed))
            {
                reached.beside += 1;
                return Ok(());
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
            match (short.is_unfinished(), &error.kind) {
                (true, _) => reached.unfinished += 1,
                (false, ReplayErrorKind::Transition { .. }) => reached.out_of_order += 1,
                (false, ReplayErrorKind::Path(_)) => reached.geometry += 1,
            }
            Ok(())
        }
    }
}

/// `doc` held against `chains`: every claim of the module's list.
fn holds(
    doc: &ProfileDoc,
    (outline, reader): (RecipeNodeId, Option<RecipeNodeId>),
    (shape, chains): (Shape, &Chains),
    aside: bool,
    reached: &mut Reached,
) -> Result<(), String> {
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
    match owed(shape, chains) {
        Some(owed) => answers(kind, shape.path, owed, reached)?,
        None => reached.from_the_pen += 1,
    }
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
    Ok(())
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
    let pieces: Vec<_> = held.structure().ok()?.into_iter().flatten().collect();
    if pieces.is_empty() {
        return None;
    }
    let piece = pieces[r.below(pieces.len())].clone();
    let wall = fixture::fname(extrude, editor_core::RoleSeg::Lateral(piece.into()));
    let shell = DocEdit::InsertNode {
        node: Box::new(Node::shell(extrude, len(0.01), vec![wall])),
        fresh: Vec::new(),
    };
    doc.apply(&shell, Tol::witness())
        .ok()
        .map(|taken| taken.doc)
}

#[test]
fn a_document_holds_any_steps_and_evaluation_says_what_is_wrong() {
    let mut r = test_utils::fuzz::start("outline-held-random");
    let runs = test_utils::fuzz::scaled(24);
    let base = base();
    let mut reached = Reached::default();
    for run in 0..runs {
        let path = r.below(5) == 0;
        let traces = !path && r.below(5) == 0;
        let shape = Shape {
            path,
            pen: traces || r.below(5) == 0,
            traces,
            block: !path && r.below(5) == 0,
            circles: if path {
                &[]
            } else {
                CIRCLES[r.below(CIRCLES.len())]
            },
        };
        let many = if path { 1 } else { 1 + r.below(2) };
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
                },
            );
            (doc, reader) = (with, Some(extrude));
        }
        for turn in 0..8 {
            if let Some(extrude) = reader.filter(|_| turn % 4 == 0)
                && let Some(with) = shelled(&mut r, &doc, (outline, extrude))
            {
                (doc, reached.shells) = (with, reached.shells + 1);
            }
            let aside = (run + turn) % 4 == 0;
            let held = holds(
                &doc,
                (outline, reader),
                (shape, &chains),
                aside,
                &mut reached,
            );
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
            edited(&mut r, shape, &mut chains, &mut ids);
            let put = DocEdit::SetProgram {
                node: outline,
                loops: base.loops(shape, &chains),
                ids,
                fresh: Vec::new(),
            };
            doc = match doc.apply(&put, Tol::witness()) {
                Ok(applied) => {
                    reached.stranded += fixture::without_anonymous(&applied.maintenance).len();
                    applied.doc
                }
                Err(refused) => panic!(
                    "the edit door: {refused}\n{shape:?} {chains:?}\n{}",
                    test_utils::fuzz::replay()
                ),
            };
        }
    }
    eprintln!("[outline-held-random] {reached:?} over {runs} runs");
    let rare = [
        reached.geometry,
        reached.from_the_pen,
        reached.beside,
        reached.stranded,
    ];
    // The seed is random, so a short run is asked only for the states that
    // every one reaches many times over.
    assert!(
        reached.unfinished > 0
            && reached.out_of_order > 0
            && reached.shells > 0
            && (runs < 240 || rare.iter().all(|&times| times > 0)),
        "the run no longer reaches each state: {reached:?} over {runs} runs"
    );
}
