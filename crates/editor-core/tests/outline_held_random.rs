//! **A document holds any list of steps, and says what is wrong with it
//! only when evaluated** (`[recipe.doors]`), over random lists: a
//! counterexample search. Each run writes a profile of one or two loops,
//! mostly steps that follow one another and sometimes one that does not,
//! then edits it a step at a time (a step added, put in, taken out or
//! replaced) under an extrude that is there or not. At every state:
//!
//! - the insert and `SetProgram` doors take it, the saved text loads, and
//!   saves again as the same text;
//! - evaluation answers a value or a typed refusal, the same one for the
//!   loaded document as for the edited, and at the interval lane too;
//! - the refusal is the replay's own, of the first loop that is wrong, or
//!   the first unfinished one where none is ([`expected`]);
//! - it is quiet exactly while it is unfinished and nothing reads it, and
//!   the extrude that reads it has no value where it has none.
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
    "crates/editor-core/src/eval/",
    "crates/editor-core/src/persist/",
    "crates/editor-core/tests/outline_held_random.rs",
];

use crate::corpus::eval;
use crate::fixture::{self, insert, len};
use editor_core::{
    DocEdit, LoopProgram, Node, NodeErrorKind, NodeStanding, ProfileDoc, ProfileProgram,
    RecipeNodeId, StepId, load, save,
};
use geom_core::{Interval, Point2, Tol};
use profile::{
    ArcData, ArcSide, ArcSweep, ReplayErrorKind, ShapeFaultKind, Step, Target, chain_shape, replay,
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

/// Any step a chain is written with, whether or not it can follow.
fn any_step(r: &mut Rng) -> Step<f64> {
    let radius = r.range(0.1, 1.0);
    match r.below(20) {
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
        _ => Step::CloseTo,
    }
}

/// A step to put after `before`: four times in five one that can follow.
fn step_after(r: &mut Rng, before: &[Step<f64>]) -> Step<f64> {
    if r.below(5) == 0 {
        return any_step(r);
    }
    let mut forms: Vec<_> = before.iter().map(Step::form).collect();
    for _ in 0..40 {
        let step = any_step(r);
        forms.push(step.form());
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

type Loops = Vec<Vec<Step<f64>>>;

/// `loops`, changed in one step of one of them, with each step's kept id.
fn edited(r: &mut Rng, loops: &mut Loops, ids: &mut [Vec<Option<StepId>>]) {
    let at = r.below(loops.len());
    let (steps, ids) = (&mut loops[at], &mut ids[at]);
    match r.below(6) {
        0 if !steps.is_empty() => {
            let gone = r.below(steps.len());
            steps.remove(gone);
            ids.remove(gone);
        }
        1 if !steps.is_empty() => {
            let changed = r.below(steps.len());
            steps[changed] = step_after(r, &steps[..changed]);
        }
        2 => {
            let put = r.below(steps.len() + 1);
            steps.insert(put, step_after(r, &steps[..put]));
            ids.insert(put, None);
        }
        _ => {
            steps.push(step_after(r, steps));
            ids.push(None);
        }
    }
}

fn written(loops: &Loops) -> Vec<LoopProgram<editor_core::Formula>> {
    (loops.iter())
        .map(|steps| LoopProgram::from_recorded(steps).expect("a chain of finite numbers"))
        .collect()
}

/// **The loop and the refusal evaluation owes `loops`**, read off each
/// loop's own replay: the first loop refused for more than having ended
/// before it closed, else the first that ended so. `None` where every
/// loop replays.
fn expected(loops: &Loops) -> Option<(u32, profile::ReplayError<f64>)> {
    let refused: Vec<_> = (0u32..)
        .zip(loops)
        .filter_map(|(at, steps)| Some((at, replay(steps, Tol::witness()).err()?)))
        .collect();
    let wrong = refused.iter().find(|(_, error)| !error.is_unfinished());
    wrong.or(refused.first()).cloned()
}

/// What the states reached, over a run.
#[derive(Debug, Default)]
struct Reached {
    drawn: usize,
    unfinished: usize,
    out_of_order: usize,
    geometry: usize,
}

/// `doc` held against `loops`: every claim of the module's list.
fn holds(
    doc: &ProfileDoc,
    (profile, reader): (RecipeNodeId, Option<RecipeNodeId>),
    loops: &Loops,
    lane: bool,
    reached: &mut Reached,
) -> Result<(), String> {
    let text = save(doc, Tol::witness()).map_err(|e| format!("the save door: {e}"))?;
    let loaded = load(&text, Tol::witness()).map_err(|e| format!("the load door: {e}"))?;
    if save(&loaded, Tol::witness()).ok().as_ref() != Some(&text) {
        return Err("the loaded document saves as another text".to_owned());
    }
    let ev = eval::<f64>(doc);
    let again = eval::<f64>(&loaded);
    let said =
        |ev: &editor_core::Evaluation<f64>| ev.node_error(profile).map(|e| e.kind.to_string());
    if said(&ev) != said(&again) {
        return Err(format!(
            "loaded, it says {:?}, and before {:?}",
            said(&again),
            said(&ev)
        ));
    }
    if lane {
        let _ = eval::<Interval>(doc);
    }
    let kind = fixture::own_failure(&ev, profile).map(|e| &e.kind);
    let quiet = match (kind, expected(loops)) {
        (None | Some(NodeErrorKind::Profile(_)), None) => {
            reached.drawn += usize::from(kind.is_none());
            false
        }
        (Some(NodeErrorKind::ProfileReplay { loop_, error, .. }), Some((at, owed))) => {
            let same = *loop_ == at
                && error.raised_at() == owed.raised_at()
                && match (&error.kind, &owed.kind) {
                    (ReplayErrorKind::Path(a), ReplayErrorKind::Path(b)) => a.kind() == b.kind(),
                    (
                        ReplayErrorKind::Transition { state, verb },
                        ReplayErrorKind::Transition { state: s, verb: v },
                    ) => state == s && verb == v,
                    _ => false,
                };
            // Where the steps before the refused one already draw a side
            // that no later step mends, that is said, and it can be the
            // earlier loop's.
            let drawn_wrong = matches!(error.kind, ReplayErrorKind::Path(_))
                && matches!(owed.kind, ReplayErrorKind::Transition { .. })
                && *loop_ <= at
                && error.raised_at() <= loops[*loop_ as usize].len();
            if !(same || drawn_wrong) {
                return Err(format!(
                    "it says loop {loop_}: {error}, and loop {at} owes: {owed}"
                ));
            }
            if let ReplayErrorKind::Transition { verb, .. } = error.kind {
                let forms: Vec<_> = loops[*loop_ as usize].iter().map(Step::form).collect();
                match chain_shape(&forms) {
                    Err(fault)
                        if fault.step == error.raised_at()
                            && fault.kind == ShapeFaultKind::Lattice { verb } => {}
                    shape => return Err(format!("it says {error}, and its shape is {shape:?}")),
                }
            }
            let unfinished = error.is_unfinished();
            match (unfinished, &error.kind) {
                (true, _) => reached.unfinished += 1,
                (false, ReplayErrorKind::Transition { .. }) => reached.out_of_order += 1,
                (false, ReplayErrorKind::Path(_)) => reached.geometry += 1,
            }
            unfinished
        }
        (kind, owed) => return Err(format!("it answers {kind:?}, and the replay {owed:?}")),
    };
    if ev.unfinished(profile) != (quiet && reader.is_none()) {
        return Err(format!(
            "it is quiet: {}, unfinished: {quiet}, read: {}",
            ev.unfinished(profile),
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

#[test]
fn a_document_holds_any_steps_and_evaluation_says_what_is_wrong() {
    let mut r = test_utils::fuzz::start("outline-held-random");
    let runs = test_utils::fuzz::scaled(24);
    let mut reached = Reached::default();
    for run in 0..runs {
        let mut loops: Loops = (0..1 + r.below(2))
            .map(|_| {
                let mut steps = Vec::new();
                for _ in 0..r.below(5) {
                    steps.push(step_after(&mut r, &steps));
                }
                steps
            })
            .collect();
        let doc = ProfileDoc::empty_derived("outline-held-random", Tol::witness());
        let (mut doc, profile) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: written(&loops),
                ids: Vec::new(),
                on: None,
            }),
        );
        let mut reader = None;
        if r.below(2) == 0 {
            let (with, extrude) = insert(
                doc,
                Node::Extrude {
                    profile: profile.into(),
                    distance: len(1.0),
                },
            );
            (doc, reader) = (with, Some(extrude));
        }
        for turn in 0..8 {
            let lane = (run + turn) % 4 == 0;
            if let Err(what) = holds(&doc, (profile, reader), &loops, lane, &mut reached) {
                panic!("{what}\n{loops:?}\n{}", test_utils::fuzz::replay());
            }
            let Some(Node::Profile(program)) = doc.node(profile) else {
                panic!("the profile is a profile")
            };
            let mut ids = program.kept_in_place();
            edited(&mut r, &mut loops, &mut ids);
            doc = match doc.apply(
                &DocEdit::SetProgram {
                    node: profile,
                    loops: written(&loops),
                    ids,
                    fresh: Vec::new(),
                },
                Tol::witness(),
            ) {
                Ok(applied) => applied.doc,
                Err(refused) => panic!(
                    "the edit door: {refused}\n{loops:?}\n{}",
                    test_utils::fuzz::replay()
                ),
            };
        }
    }
    eprintln!("[outline-held-random] {reached:?} over {runs} runs");
    assert!(
        reached.unfinished >= runs && reached.out_of_order >= runs && reached.geometry >= runs / 4,
        "the run no longer reaches each refusal: {reached:?} over {runs} runs"
    );
}
