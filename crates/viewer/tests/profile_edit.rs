//! **The profile editor's edit door, headlessly**: a committed
//! profile held as it is written (`sketch::held_loops`), edited
//! through each step's view at plain numbers, and committed through
//! `SessionOp::EditSteps`.
//!
//! The rows claim four things the one-editor design rests on:
//! every loop the editor's templates and step list write loads back and
//! lowers back to the program it came from (the round trip); an
//! untouched editor applied costs nothing — no edit, no history
//! state (the no-op); an applied editor is ONE `SetProgram`, one
//! undo, whatever it changed; and what the editor cannot hold or the
//! door cannot write refuses typed, with the document left alone.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use common::{session_insert, shape};
use pncad::document::{Dimension, Doc, FreeVar, VarName};
use pncad::document::{
    DocEdit, Formula, LoopEntry, LoopProgram, Node, PointArg, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, SlotId, StepId, VarId, apply,
};
use pncad::geom_core::{Point2, Tol};
use pncad::profile::{ArcData, ArcMode, CoordinateAxis, Step, Target, TargetKind, Verb};
use viewer::props::Notation;
use viewer::session::{DocSession, Refusal, SessionOp};
use viewer::sketch::{self, HeldRefusal, HeldStep, HeldStepFault};

/// A session over a throwaway document.
fn session(tol: Tol) -> DocSession {
    DocSession::inline(Doc::empty_derived("profile-edit", tol), tol)
}

/// The notation a person writing in millimetres and degrees mints.
const MM: Notation = Notation {
    length: pncad::quantity::MM,
    angle: pncad::quantity::DEG,
};

/// A closed square, as the editor's path template writes one.
fn square(x0: f64, side: f64) -> Vec<Step<f64>> {
    vec![
        Step::Start(Point2::new(x0, 0.0)),
        Step::LineTo(Target::Point(Point2::new(x0 + side, 0.0))),
        Step::LineTo(Target::Point(Point2::new(x0 + side, side))),
        Step::LineTo(Target::Point(Point2::new(x0, side))),
        Step::LineTo(Target::Start),
    ]
}

/// Loop lists of every kind the editor writes — its circle and
/// rectangle templates, and chains of each verb family its step list
/// offers — each as steps at plain numbers.
fn authored() -> Vec<(&'static str, Vec<Vec<Step<f64>>>)> {
    vec![
        (
            "circle",
            vec![vec![Step::Circle {
                centre: Point2::from_array([0.001, -0.002]),
                radius: 0.01,
            }]],
        ),
        (
            "circle with a bore loop",
            vec![
                vec![Step::Circle {
                    centre: Point2::from_array([0.0; 2]),
                    radius: 0.01,
                }],
                vec![Step::Circle {
                    centre: Point2::from_array([0.0; 2]),
                    radius: 0.004,
                }],
            ],
        ),
        (
            "rectangle",
            vec![vec![Step::Rectangle {
                centre: Point2::from_array([0.002, -0.001]),
                width: 0.03,
                height: 0.01,
            }]],
        ),
        ("square path", vec![square(0.0, 0.01)]),
        (
            "arc path",
            vec![vec![
                Step::Start(Point2::new(-0.01, 0.0)),
                Step::ArcTo(ArcData::Bulge {
                    target: Target::Point(Point2::new(0.01, 0.0)),
                    b: 1.0,
                }),
                Step::LineTo(Target::Start),
            ]],
        ),
        (
            "continue-to path",
            vec![vec![
                Step::Start(Point2::new(0.005, 0.0)),
                Step::LineTo(Target::Point(Point2::new(0.01, 0.0))),
                Step::LineTo(Target::Point(Point2::new(0.01, 0.01))),
                Step::LineTo(Target::Point(Point2::new(0.0, 0.01))),
                Step::LineTo(Target::Point(Point2::new(0.0, 0.005))),
                Step::Tangent,
                Step::LineTo(Target::Point(Point2::new(0.0, 0.0))),
                Step::LineTo(Target::StartArriving),
            ]],
        ),
        (
            "tangent-arc path",
            vec![vec![
                Step::Start(Point2::new(0.0, 0.0)),
                Step::Angle(0.0),
                Step::ArcTo(ArcData::End {
                    target: Target::Point(Point2::new(0.0, 0.01)),
                }),
                Step::LineTo(Target::Start),
            ]],
        ),
        (
            "split circle",
            vec![vec![Step::CircleSplit {
                centre: Point2::new(0.0, 0.0),
                radius: 0.01,
                n: 3,
                phase: 0.25,
            }]],
        ),
    ]
}

/// The held loops as the program a change the editor offers sends.
fn lowered(held: &[Vec<HeldStep>]) -> Vec<LoopEntry<Formula>> {
    held.iter()
        .map(|steps| HeldStep::program(steps).expect("a program's shape"))
        .collect()
}

/// Loops of steps lowered in `notation`, as an insert writes them.
fn templated(loops: &[Vec<Step<f64>>], notation: Notation) -> Vec<LoopEntry<Formula>> {
    loops
        .iter()
        .map(|steps| {
            sketch::path_program(steps, notation, &|_, _| None)
                .expect("finite numbers")
                .into()
        })
        .collect()
}

/// `node`'s loops as the editor holds them.
fn held(session: &DocSession, node: RecipeNodeId) -> Vec<Vec<HeldStep>> {
    sketch::held_loops(session.committed_doc(), node)
        .unwrap_or_else(|refusal| panic!("the editor refused it: {refusal}"))
}

/// The held loops at plain numbers, what the editor's fields draw: no
/// argument here is driven, so none has a reading to take.
fn viewed(held: &[Vec<HeldStep>]) -> Vec<Vec<Step<f64>>> {
    held.iter()
        .map(|steps| {
            steps
                .iter()
                .map(|step| {
                    step.step(&|_| None, Tol::witness())
                        .unwrap_or_else(|fault| panic!("no view: {fault:?}"))
                })
                .collect()
        })
        .collect()
}

/// `step` written over held row `at`, as the row's fields write it
/// back in `notation`.
fn set(
    held: &mut [Vec<HeldStep>],
    (loop_, row): (usize, usize),
    step: Step<f64>,
    notation: Notation,
) {
    held[loop_][row] = held[loop_][row]
        .written(step, notation, &|_| None)
        .expect("finite");
}

/// A row the editor makes of `step`.
fn fresh(step: Step<f64>) -> HeldStep {
    HeldStep::fresh(step, Notation::CANONICAL, &|_| None).expect("finite")
}

/// Every view of `held` written back over its row in `notation`, as a
/// frame of the editor writes its fields back.
fn written_back(held: &[Vec<HeldStep>], notation: Notation) -> Vec<Vec<HeldStep>> {
    let mut back = held.to_vec();
    for (loop_, steps) in viewed(held).into_iter().enumerate() {
        for (row, step) in steps.into_iter().enumerate() {
            set(&mut back, (loop_, row), step, notation);
        }
    }
    back
}

/// The unit every argument of `held` is written in, in order.
fn units(held: &[Vec<HeldStep>]) -> Vec<Option<pncad::quantity::UnitDef>> {
    held.iter()
        .flatten()
        .flat_map(HeldStep::args)
        .map(|(_, formula)| formula.display_unit())
        .collect()
}

/// A session holding one profile of `loops`, lowered in
/// `notation`; answers the session and the profile node.
fn with_profile(loops: &[Vec<Step<f64>>], notation: Notation) -> (DocSession, RecipeNodeId) {
    let mut session = session(Tol::witness());
    let loops = loops
        .iter()
        .map(|loop_| {
            sketch::path_program(loop_, notation, &|_, _| None)
                .expect("a finite loop")
                .into()
        })
        .collect();
    let profile = session_insert(&mut session, SessionOp::AddProfile { loops });
    (session, profile)
}

/// The committed program of `node`.
fn program(session: &DocSession, node: RecipeNodeId) -> &ProfileProgram {
    match session.committed_doc().node(node) {
        Some(Node::Profile(program)) => program,
        other => panic!("node {node} is not a profile: {other:?}"),
    }
}

/// The op the editor forms for `loops` over `node`'s committed
/// program, every step kept where it is.
fn edit_of(session: &DocSession, node: RecipeNodeId, loops: Vec<LoopEntry<Formula>>) -> SessionOp {
    let base = sketch::written_program(session.committed_doc(), program(session, node));
    SessionOp::EditSteps {
        node,
        ids: base.kept_in_place(),
        base,
        loops,
    }
}

/// **Every loop the editor writes loads back, and an untouched load
/// committed is nothing.** For every loop list above, written in
/// either notation: the committed profile loads into the editor as it
/// is written; every step's view at plain numbers, written back over it
/// in either notation, leaves it as written, unit and all; and the edit
/// door handed the held program commits nothing, records no history
/// state, and leaves the document bit-identical.
#[test]
fn every_authored_profile_round_trips_and_an_untouched_apply_is_a_no_op() {
    for (name, loops) in authored() {
        for (authored_in, other) in [(Notation::CANONICAL, MM), (MM, Notation::CANONICAL)] {
            let (mut session, profile) = with_profile(&loops, authored_in);
            let held = held(&session, profile);
            assert_eq!(held.len(), loops.len(), "{name}: one held list per loop");
            let committed =
                sketch::written_program(session.committed_doc(), program(&session, profile));
            assert_eq!(lowered(&held), committed.loops, "{name}: held as written");
            for notation in [authored_in, other] {
                let back = written_back(&held, notation);
                assert_eq!(back, held, "{name}: an unmoved view moved its step");
                assert_eq!(
                    units(&back),
                    units(&held),
                    "{name}: an unmoved view rewrote a unit in {notation:?}"
                );
            }
            let before = session.committed_doc().clone();
            let state = session.history().current();
            let out = session.perform(edit_of(
                &session,
                profile,
                lowered(&written_back(&held, other)),
            ));
            assert!(out.refusal.is_none(), "{name}: {:?}", out.refusal);
            assert!(out.committed.is_empty(), "{name}: {:?}", out.committed);
            assert_eq!(
                session.history().current(),
                state,
                "{name}: a history state was recorded"
            );
            assert!(
                session.committed_doc().bit_eq(&before),
                "{name}: the document moved under a no-op"
            );
        }
    }
}

/// **Every verb, arc mode and target form the editor's pickers offer
/// comes back as itself.** The rows above go through the document
/// door, which admits only programs that replay; this one takes each
/// fresh step the editor can put in a row — valid profile or not — to
/// its program, holds it through the editor's loader, and writes its
/// view back over it.
#[test]
fn every_verb_the_editor_offers_loads_back_as_itself() {
    let mut steps: Vec<Step<f64>> = Verb::ALL
        .iter()
        .map(|&verb| sketch::fresh_step(verb))
        .collect();
    steps.extend(
        ArcMode::ALL
            .iter()
            .map(|&mode| Step::ArcTo(sketch::fresh_arc(mode))),
    );
    for &kind in TargetKind::ALL {
        steps.push(Step::LineTo(sketch::fresh_target(kind)));
    }
    let node = RecipeNodeId::new(0, 1);
    for step in steps {
        let verb = step.verb();
        let mut doc = pncad::document::Doc::empty_derived("held-program", Tol::witness());
        let program = editor_core::test_support::stored_program(
            &mut doc,
            &ProfileProgram {
                loops: vec![shape(&[step]).into()],
                ids: Vec::new(),
                on: None,
            },
        );
        sketch::held_program(
            (
                pncad::document::SpokenNode::absent(node).into(),
                sketch::ReadAs::Loops,
            ),
            &program,
        )
        .unwrap_or_else(|refusal| panic!("{verb}: {refusal}"));
        let held = sketch::held_rows(&sketch::written_program(&doc, &program));
        let back = written_back(&held, MM);
        assert_eq!(back, held, "{verb}: came back as {back:?}");
        let written = sketch::written_program(&doc, &program);
        assert!(
            sketch::is_committed(&written, &lowered(&back), &written.kept_in_place()),
            "{verb}: lowered as {:?}",
            lowered(&back)
        );
    }
}

/// The committed expression at `slot` of `node`.
fn committed_expr(
    session: &DocSession,
    node: RecipeNodeId,
    slot: SlotId,
) -> pncad::document::Formula {
    session
        .committed_doc()
        .slot_expansion(node, slot)
        .unwrap_or_else(|| {
            panic!(
                "node {node} has no {}",
                slot.label(viewer::sketch::ReadAs::Loops)
            )
        })
}

/// **A moved number is one undoable edit, written in the unit its
/// field shows, and what did not move keeps its own.** The square,
/// authored in metres, has its second corner moved out by an editor
/// writing millimetres: the field over a literal shows the unit the
/// literal is written in, so the door commits one `SetProgram` keeping
/// every step, whose moved argument still reads metres and whose
/// unmoved ones read as authored; undo and redo walk it.
#[test]
fn a_moved_number_is_one_edit_and_undoes() {
    let loops = [square(0.0, 0.01)];
    let (mut session, profile) = with_profile(&loops, Notation::CANONICAL);
    let original = session.committed_doc().clone();
    let at = |step, arg| SlotId::Profile {
        loop_: 0,
        step,
        arg,
    };
    let (moved, unmoved) = (at(1, PointArg::Target.x()), at(2, PointArg::Target.x()));
    let authored_unit = committed_expr(&session, profile, unmoved).display_unit();
    assert_ne!(
        authored_unit.map(|unit| unit.symbol()),
        Some("mm"),
        "the premise: the program was not authored in the editor's notation"
    );
    let mut held = held(&session, profile);
    let moved_to = Step::LineTo(Target::Point(Point2::new(0.015, 0.0)));
    set(&mut held, (0, 1), moved_to, MM);
    let out = session.perform(edit_of(&session, profile, lowered(&held)));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let kept = original_program(&original, profile).kept_in_place();
    assert!(
        matches!(
            out.committed.as_slice(),
            [DocEdit::SetProgram { node, ids, .. }] if *node == profile && *ids == kept
        ),
        "one whole-program edit keeping every step: {:?}",
        out.committed
    );
    let written = committed_expr(&session, profile, moved);
    assert_eq!(written.literal_value(), Some(0.015));
    assert_eq!(
        written.display_unit(),
        authored_unit,
        "what moved is written in the unit its field showed it in, the one it was written in, \
         not the editor's notation"
    );
    assert_eq!(
        committed_expr(&session, profile, unmoved).display_unit(),
        authored_unit,
        "what did not move keeps the notation it was authored in"
    );
    let edited = session.committed_doc().clone();
    let reloaded = sketch::held_loops(&edited, profile).expect("held");
    assert_eq!(reloaded, held, "the editor reloads what it applied");
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(
        session.committed_doc().bit_eq(&original),
        "undo restores the program"
    );
    assert!(session.perform(SessionOp::Redo).refusal.is_none());
    assert!(session.committed_doc().bit_eq(&edited), "redo reapplies it");
}

/// `node`'s program in `doc`.
fn original_program(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> &ProfileProgram {
    match doc.node(node) {
        Some(Node::Profile(program)) => program,
        other => panic!("node {node} is not a profile: {other:?}"),
    }
}

/// **A reshaped program lands as one edit, one undo, and its names
/// follow.** A step added, a verb changed and a hole added are each
/// one `SetProgram`, stated the way the editor states it: every step
/// it kept by its committed id, wherever it now stands, and every step
/// it made as new. The door keeps each kept step's id — so every name
/// that spells one still denotes that step — and mints a fresh id for
/// each new one; one undo puts the committed program back.
#[test]
fn a_reshaped_program_lands_as_one_edit_and_its_names_follow() {
    let loops = [square(0.0, 0.01)];
    let (mut session, profile) = with_profile(&loops, Notation::CANONICAL);
    let before = session.committed_doc().clone();
    let base = sketch::written_program(session.committed_doc(), program(&session, profile));
    let kept = base.kept_in_place();
    let held = held(&session, profile);
    let mut longer = (held.clone(), kept.clone());
    longer.0[0].insert(
        4,
        fresh(Step::LineTo(Target::Point(Point2::new(-0.005, 0.005)))),
    );
    longer.1[0].insert(4, None);
    let mut reverbed = (held.clone(), kept.clone());
    reverbed.0[0][1] = fresh(Step::ArcTo(ArcData::Bulge {
        target: Target::Point(Point2::new(0.01, 0.0)),
        b: 0.3,
    }));
    reverbed.1[0][1] = None;
    let mut two = (held.clone(), kept.clone());
    two.0.push(
        [
            Step::Start(Point2::new(0.003, 0.003)),
            Step::LineTo(Target::Point(Point2::new(0.006, 0.003))),
            Step::LineTo(Target::Point(Point2::new(0.006, 0.006))),
            Step::LineTo(Target::Point(Point2::new(0.003, 0.006))),
            Step::LineTo(Target::Start),
        ]
        .into_iter()
        .map(fresh)
        .collect(),
    );
    two.1.push(vec![None; 5]);
    for (name, (loops, ids)) in [
        ("a step added", longer),
        ("a verb changed", reverbed),
        ("a hole added", two),
    ] {
        let state = session.history().current();
        let out = session.perform(SessionOp::EditSteps {
            node: profile,
            base: base.clone(),
            loops: lowered(&loops),
            ids: ids.clone(),
        });
        assert!(out.refusal.is_none(), "{name}: {:?}", out.refusal);
        assert!(
            matches!(out.committed.as_slice(), [DocEdit::SetProgram { .. }]),
            "{name}: one whole-program edit: {:?}",
            out.committed
        );
        let now = program(&session, profile);
        let minted: Vec<StepId> = now.ids.iter().flatten().copied().collect();
        for (loop_, given) in ids.iter().enumerate() {
            for (step, kept) in given.iter().enumerate() {
                let id = now.ids[loop_][step];
                match kept {
                    Some(kept) => assert_eq!(id, *kept, "{name}: a kept step keeps its id"),
                    None => assert!(
                        !base.ids.iter().flatten().any(|old| *old == id),
                        "{name}: a new step is minted afresh, not handed a committed id"
                    ),
                }
            }
        }
        assert_eq!(
            minted.len(),
            ids.iter().map(Vec::len).sum::<usize>(),
            "{name}: one id per step"
        );
        assert!(session.perform(SessionOp::Undo).refusal.is_none());
        assert_eq!(session.history().current(), state, "{name}: one undo");
        assert!(
            session.committed_doc().bit_eq(&before),
            "{name}: the undo restores the committed program"
        );
    }
}

/// **A kept argument an expression drives is written over only by a
/// program that writes it anew.** A program that leaves it as it was
/// lands with the expression still driving it; one that writes a number
/// there lands with the number, as the slot field's typed number does
/// (`SessionOp::SetSlot`), and one undo takes the number back.
#[test]
fn a_kept_driven_argument_is_written_over_only_when_written_anew() {
    let loops = [square(0.0, 0.01)];
    let (mut session, profile) = with_profile(&loops, Notation::CANONICAL);
    let out = session.perform(SessionOp::DeclareVar {
        name: VarName::from_static("side"),
        value: FreeVar::continuous(Dimension::Length, 0.01),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let driven = SlotId::Profile {
        loop_: 0,
        step: 2,
        arg: PointArg::Target.x(),
    };
    let out = session.perform(SessionOp::SetSlotExpression {
        node: profile,
        slot: driven,
        text: "side".to_owned(),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let committed = |session: &DocSession| -> Vec<LoopEntry<Formula>> {
        sketch::written_program(session.committed_doc(), program(session, profile)).loops
    };
    let written = |loops: Vec<LoopEntry<Formula>>, slot: SlotId, value: f64| {
        let mut probe = Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        });
        *probe.expr_mut(slot).expect("the slot") = common::len(value);
        let Node::Profile(ProfileProgram { loops, .. }) = probe else {
            unreachable!("built as a profile")
        };
        loops
    };
    // Another argument moved and the driven one left alone: it lands,
    // still driven.
    let other = SlotId::Profile {
        loop_: 0,
        step: 1,
        arg: PointArg::Target.x(),
    };
    let loops = written(committed(&session), other, 0.015);
    let out = session.perform(edit_of(&session, profile, loops));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert_eq!(
        committed_expr(&session, profile, driven).literal_value(),
        None,
        "the driven argument is still an expression"
    );
    // The driven one written anew: it lands, a literal.
    let before = session.committed_doc().clone();
    let loops = written(committed(&session), driven, 0.012);
    let out = session.perform(edit_of(&session, profile, loops));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert_eq!(
        committed_expr(&session, profile, driven).literal_value(),
        Some(0.012),
        "the number written replaced the expression"
    );
    let out = session.perform(SessionOp::Undo);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(
        session.committed_doc().bit_eq(&before),
        "one undo takes the number back"
    );
}

/// **A driven argument loads as its expression.** The held step is
/// written as the program writes it, so the argument is the expression
/// itself; its view at plain numbers reads the expression's value
/// beside it — which is what the preview draws — and has none without
/// one; and the view written back over it, the number its reading,
/// keeps the expression. A node that is no profile still refuses.
#[test]
fn a_driven_argument_loads_as_its_expression() {
    let loops = [square(0.0, 0.01)];
    let (mut session, profile) = with_profile(&loops, Notation::CANONICAL);
    let out = session.perform(SessionOp::DeclareVar {
        name: VarName::from_static("side"),
        value: FreeVar::continuous(Dimension::Length, 0.013),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let slot = SlotId::Profile {
        loop_: 0,
        step: 2,
        arg: PointArg::Target.x(),
    };
    let out = session.perform(SessionOp::SetSlotExpression {
        node: profile,
        slot,
        text: "side".to_owned(),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let held = held(&session, profile);
    let corner = &held[0][2];
    let driven = |step: &HeldStep| {
        step.args()
            .into_iter()
            .find(|(arg, _)| *arg == PointArg::Target.x())
            .is_some_and(|(_, formula)| formula.literal_value().is_none())
    };
    assert!(driven(corner), "held as its expression");
    let reading = |arg| (arg == PointArg::Target.x()).then_some(0.013);
    let view = corner
        .step(&reading, Tol::witness())
        .expect("a view beside its reading");
    match view {
        Step::LineTo(Target::Point(point)) => assert_eq!(
            (point.x, point.y),
            (0.013, 0.01),
            "the view holds what the expression reads"
        ),
        other => panic!("the corner step viewed as {other:?}"),
    }
    assert!(
        matches!(
            corner.step(&|_| None, Tol::witness()),
            Err(HeldStepFault::Unread(arg)) if arg == PointArg::Target.x()
        ),
        "with no reading there is no number to view"
    );
    let back = corner
        .written(view, Notation::CANONICAL, &|_| None)
        .expect("finite");
    assert!(driven(&back), "written back, still driven");
    assert!(matches!(
        sketch::held_loops(session.committed_doc(), RecipeNodeId::new(0, 0)),
        Err(HeldRefusal::NoSteps { .. })
    ));
}

/// **A typed `0` is a number like any other in the editor.** A slot
/// holds it as the constant zero, in no unit, and it is no expression:
/// its step has a view with no reading to take, a number moved over it
/// is kept, one that left it alone leaves the constant, and in words
/// it is `y = 0` with no computed value beside it.
#[test]
fn a_typed_zero_is_held_as_a_number() {
    let loops = [square(0.0, 0.01)];
    let (mut session, profile) = with_profile(&loops, Notation::CANONICAL);
    let slot = SlotId::Profile {
        loop_: 0,
        step: 1,
        arg: PointArg::Target.y(),
    };
    let out = session.perform(SessionOp::SetSlotExpression {
        node: profile,
        slot,
        text: "0".to_owned(),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert_eq!(
        committed_expr(&session, profile, slot),
        Formula::zero(Dimension::Length),
        "premise: the slot holds the constant"
    );
    let corner = held(&session, profile)[0][1].clone();
    let y = |step: &HeldStep| {
        let (_, formula) = step
            .args()
            .into_iter()
            .find(|(arg, _)| *arg == PointArg::Target.y())
            .expect("a corner has a y");
        formula
    };
    let view = corner
        .step(&|_| None, Tol::witness())
        .expect("a number needs no reading");
    let written = |step| {
        corner
            .written(step, Notation::CANONICAL, &|_| None)
            .expect("finite")
    };
    assert_eq!(
        y(&written(view)),
        Formula::zero(Dimension::Length),
        "left alone, it stays as written"
    );
    let moved = Step::LineTo(Target::Point(Point2::new(0.01, 0.004)));
    assert_eq!(
        y(&written(moved)).literal_value(),
        Some(0.004),
        "moved, it is the number it was moved to"
    );
    let words = corner.words(session.committed_doc(), &[], Notation::CANONICAL);
    assert!(
        words.ends_with("y = 0"),
        "said as the number it is: {words:?}"
    );
}

/// **A step that runs to a written coordinate is a view like any other**:
/// it reads no trace, so it lowers with no evaluation. Its number and two
/// corners moved, the edit is one `SetProgram` keeping every step, and the
/// step still runs to an `x`.
#[test]
fn a_step_running_to_a_written_coordinate_opens_and_its_neighbours_edit() {
    let len = common::len;
    let chain = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(0.0)].into()),
        ProgramStep::Angle(Formula::literal(0.0, Dimension::Angle).expect("finite")),
        ProgramStep::LineTo(ProgramTarget::AtX(len(0.01))),
        ProgramStep::LineTo(ProgramTarget::Point([len(0.01), len(0.01)].into())),
        ProgramStep::LineTo(ProgramTarget::Point([len(0.0), len(0.01)].into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let mut session = session(Tol::witness());
    let profile = session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![chain.into()],
        },
    );
    let mut held = held(&session, profile);
    let to_x = |at| Step::LineToCoordinate {
        axis: CoordinateAxis::X,
        at,
    };
    let seen = held[0][2].step(&|_| None, Tol::witness());
    assert_eq!(
        format!("{:?}", seen.expect("the step is read")),
        format!("{:?}", to_x(0.01))
    );
    let canonical = Notation::CANONICAL;
    set(&mut held, (0, 2), to_x(0.012), canonical);
    set(
        &mut held,
        (0, 3),
        Step::LineTo(Target::Point(Point2::new(0.01, 0.02))),
        canonical,
    );
    set(
        &mut held,
        (0, 4),
        Step::LineTo(Target::Point(Point2::new(0.0, 0.02))),
        canonical,
    );
    let kept = program(&session, profile).kept_in_place();
    let out = session.perform(edit_of(&session, profile, lowered(&held)));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(
        matches!(
            out.committed.as_slice(),
            [DocEdit::SetProgram { ids, .. }] if *ids == kept
        ),
        "one whole-program edit keeping every step: {:?}",
        out.committed
    );
    let written = sketch::written_program(session.committed_doc(), program(&session, profile));
    let LoopEntry::Drawn(LoopProgram::Chain(steps)) = &written.loops[0] else {
        panic!("a chain")
    };
    assert!(
        matches!(&steps[2], ProgramStep::LineTo(ProgramTarget::AtX(x)) if x.literal_value() == Some(0.012)),
        "the step runs to the x it was moved to: {:?}",
        steps[2]
    );
    let far_y = SlotId::Profile {
        loop_: 0,
        step: 3,
        arg: PointArg::Target.y(),
    };
    assert_eq!(
        committed_expr(&session, profile, far_y).literal_value(),
        Some(0.02)
    );
}

/// Whether `node` refuses at evaluation in `doc`.
fn refuses_at_evaluation(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> bool {
    editor_core::test_support::evaluate::<f64>(
        doc,
        None,
        &pncad::document::CancelToken::new(),
        &pncad::document::EvalOptions::default(),
        Tol::witness(),
    )
    .node_error(node)
    .is_some()
}

/// **A program that does not validate lands, and refuses as itself at
/// evaluation** (`[recipe.doors]`: the door judges the document, never
/// one evaluation of it). A bow-tie is not a profile; the edit is the
/// one whole-program edit it is, and the profile node's evaluation
/// says what is wrong.
#[test]
fn an_invalid_program_lands_and_refuses_at_evaluation() {
    let loops = [square(0.0, 0.01)];
    let (mut session, profile) = with_profile(&loops, Notation::CANONICAL);
    let mut held = held(&session, profile);
    // Swap the two far corners: the loop crosses itself.
    let canonical = Notation::CANONICAL;
    set(
        &mut held,
        (0, 2),
        Step::LineTo(Target::Point(Point2::new(0.0, 0.01))),
        canonical,
    );
    set(
        &mut held,
        (0, 3),
        Step::LineTo(Target::Point(Point2::new(0.01, 0.01))),
        canonical,
    );
    let out = session.perform(edit_of(&session, profile, lowered(&held)));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(
        refuses_at_evaluation(session.committed_doc(), profile),
        "the crossed loop refuses at evaluation"
    );
}

/// **Numbers that are valid together land together, even where one
/// argument alone would not.** A square moved bodily to the right
/// crosses itself if only its first corner moves; the program as a
/// whole is valid, and lands as the one edit it is, one undo.
#[test]
fn a_move_whose_first_argument_alone_crosses_still_lands() {
    let tol = Tol::witness();
    let loops = [square(0.0, 0.01)];
    let (mut session, profile) = with_profile(&loops, Notation::CANONICAL);
    // The premise, checked rather than assumed: the first corner's
    // write alone is admitted and refuses at evaluation.
    let first = DocEdit::SetParam {
        node: profile,
        slot: SlotId::Profile {
            loop_: 0,
            step: 0,
            arg: PointArg::Point.x(),
        },
        value: common::len(0.02).into(),
        fresh: Vec::new(),
    };
    let alone = apply(session.committed_doc(), &first, tol).expect("the door reads no value");
    assert!(
        refuses_at_evaluation(&alone.doc, profile),
        "the premise: the first corner alone makes a crossed loop"
    );
    let moved = square(0.02, 0.01);
    let state = session.history().current();
    let out = session.perform(edit_of(
        &session,
        profile,
        templated(std::slice::from_ref(&moved), Notation::CANONICAL),
    ));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert!(
        matches!(out.committed.as_slice(), [DocEdit::SetProgram { .. }]),
        "one whole-program edit: {:?}",
        out.committed
    );
    let held = held(&session, profile);
    assert!(sketch::authors_same_loops(&viewed(&held), &[moved]));
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert_eq!(session.history().current(), state, "one action, one undo");
}

/// **The door refuses a node that is not a profile**, as every seat
/// does.
#[test]
fn editing_a_non_profile_refuses_wrong_kind() {
    let mut session = session(Tol::witness());
    let block = common::xy_box_in(&mut session, [0.01, 0.01, 0.01]);
    let out = session.perform(SessionOp::EditSteps {
        node: block,
        base: ProfileProgram {
            loops: Vec::new(),
            ids: Vec::new(),
            on: None,
        },
        loops: Vec::new(),
        ids: Vec::new(),
    });
    assert!(
        matches!(&out.refusal, Some(Refusal::NoSteps { node }) if node.id() == block),
        "{:?}",
        out.refusal
    );
}

/// **Numbers loaded from a program the document no longer holds are
/// not written over it.** The editor loads, an undo-like change lands
/// underneath (here, the same edit from elsewhere), and the stale
/// numbers refuse `StepsEditStale` rather than landing on top.
#[test]
fn numbers_loaded_from_a_program_since_replaced_refuse_stale() {
    let (mut session, profile) = with_profile(&[square(0.0, 0.01)], Notation::CANONICAL);
    session.perform(SessionOp::SetLabel {
        node: profile,
        label: Some(pncad::document::Label::new("outline").expect("a label")),
    });
    let loaded = sketch::written_program(session.committed_doc(), program(&session, profile));
    let mut held = held(&session, profile);
    // Something else moves corner 2 first.
    let out = session.perform(SessionOp::SetSlot {
        node: profile,
        slot: SlotId::Profile {
            loop_: 0,
            step: 2,
            arg: PointArg::Target.y(),
        },
        value: viewer::props::SlotValue::of(Dimension::Length, 0.02)
            .expect("a finite length is a value"),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    let between = session.committed_doc().clone();
    let moved_to = Step::LineTo(Target::Point(Point2::new(0.015, 0.0)));
    set(&mut held, (0, 1), moved_to, Notation::CANONICAL);
    let out = session.perform(SessionOp::EditSteps {
        node: profile,
        ids: loaded.kept_in_place(),
        base: loaded,
        loops: lowered(&held),
    });
    assert!(
        matches!(&out.refusal, Some(Refusal::StepsEditStale { node }) if node.id() == profile
            && editor_core::test_support::node_text(node).starts_with("\"outline\" (")),
        "{:?}",
        out.refusal
    );
    assert!(session.committed_doc().bit_eq(&between));
}

/// Where a bored profile's one point is.
const BORED_AT: [f64; 2] = [0.001, -0.002];

fn circle(centre: [f64; 2], radius: f64) -> Step<f64> {
    Step::Circle {
        centre: Point2::from_array(centre),
        radius,
    }
}

/// A profile of two circles about one point named `c`, the bore the
/// second: its session, the profile and the point, whose x is named
/// `x` where `named_x` asks.
fn bored(named_x: bool) -> (DocSession, RecipeNodeId, VarId) {
    use pncad::document::{Operand, VarDecl};
    let tol = Tol::witness();
    let written = templated(
        &[vec![circle(BORED_AT, 0.01)], vec![circle(BORED_AT, 0.004)]],
        Notation::CANONICAL,
    );
    let LoopEntry::Drawn(LoopProgram::Circle { centre, .. }) = &written[0] else {
        panic!("a circle");
    };
    let point = centre.written_point().expect("written in place").clone();
    let name = VarName::from_static("c");
    let doc = apply(
        &Doc::empty_derived("profile-edit", tol),
        &DocEdit::DeclareVar {
            name: name.clone(),
            def: VarDecl::Point2(point),
        },
        tol,
    )
    .expect("declared")
    .doc;
    let loops = written.into_iter().map(|lp| match lp {
        LoopEntry::Drawn(LoopProgram::Circle { radius, .. }) => {
            LoopEntry::from(LoopProgram::Circle {
                centre: Operand::Name(name.clone()),
                radius,
            })
        }
        other => panic!("a circle: {other:?}"),
    });
    let inserted = apply(
        &doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: loops.collect(),
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
        tol,
    )
    .expect("inserted");
    let profile = inserted.record.minted.expect("a profile");
    let c = inserted.doc.var_named("c").expect("declared");
    let mut doc = inserted.doc;
    if named_x {
        let edit = DocEdit::RenameVar {
            var: doc.definition_reads(c)[0].into(),
            name: Some(VarName::from_static("x")),
        };
        doc = apply(&doc, &edit, tol).expect("named").doc;
    }
    let session = DocSession::inline(doc, tol);
    (session, profile, c)
}

/// The variables that a bored profile's two circles read for centres.
fn centres(session: &DocSession, profile: RecipeNodeId) -> [Option<VarId>; 2] {
    [0, 1].map(|loop_| {
        let seat = pncad::document::OperandSlot::Point {
            loop_,
            step: 0,
            arg: PointArg::Center,
        };
        let doc = session.committed_doc();
        doc.slot(profile, SlotId::Operand(seat))
    })
}

/// A bored profile's second circle as the editor holds it.
fn bore(session: &DocSession, profile: RecipeNodeId) -> ([f64; 2], f64) {
    match viewed(&held(session, profile))[1].as_slice() {
        [Step::Circle { centre, radius }] => ([centre.x, centre.y], *radius),
        other => panic!("a circle: {other:?}"),
    }
}

/// The bore drawn again in the path editor.
fn redraw(session: &mut DocSession, profile: RecipeNodeId, to: Step<f64>) {
    let mut steps = held(session, profile);
    set(&mut steps, (1, 0), to, Notation::CANONICAL);
    let out = session.perform(edit_of(session, profile, lowered(&steps)));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
}

/// **Two circles about one named point open in the editor by its
/// numbers, and an edit elsewhere in the step keeps them on it**: the
/// bore's radius is changed, and both circles still read `c`.
#[test]
fn a_step_that_reads_a_named_point_keeps_it() {
    let (mut session, profile, c) = bored(false);
    assert_eq!(centres(&session, profile), [Some(c); 2]);
    assert_eq!(bore(&session, profile), (BORED_AT, 0.004));
    redraw(&mut session, profile, circle(BORED_AT, 0.005));
    assert_eq!(bore(&session, profile), (BORED_AT, 0.005));
    let read = centres(&session, profile);
    assert_eq!(read, [Some(c); 2], "both still read the point");
}

/// **A step moved off a named point takes a point of its own**, whichever
/// of the two coordinates moved and however many steps read the point:
/// the named one stays where it was, with its numbers, and the other
/// reader with it.
#[test]
fn a_step_moved_off_a_named_point_leaves_it_where_it_was() {
    let [x, y] = BORED_AT;
    for to in [[0.003, y], [x, 0.003], [0.003, 0.003]] {
        for readers in [2, 1] {
            let (mut session, profile, c) = bored(false);
            if readers == 1 {
                // The other circle leaves the point first.
                let mut steps = held(&session, profile);
                set(
                    &mut steps,
                    (0, 0),
                    circle([0.0, 0.0], 0.01),
                    Notation::CANONICAL,
                );
                let out = session.perform(edit_of(&session, profile, lowered(&steps)));
                assert!(out.refusal.is_none(), "{:?}", out.refusal);
            }
            let was = session.committed_doc().definition_reads(c);
            let [other, _] = centres(&session, profile);
            assert_eq!(other == Some(c), readers == 2);

            redraw(&mut session, profile, circle(to, 0.004));
            assert_eq!(bore(&session, profile), (to, 0.004));
            let [still, moved] = centres(&session, profile);
            assert_eq!(still, other, "{to:?}: the other circle reads what it read");
            assert_ne!(moved, Some(c), "{to:?}: the bore reads its own");
            let doc = session.committed_doc();
            assert_eq!(doc.var_named("c"), Some(c));
            assert_eq!(doc.definition_reads(c), was, "{to:?}: c's own numbers");
        }
    }
}

/// **A coordinate that reads a named length keeps reading it** when the
/// step leaves the point and moves the other coordinate alone.
#[test]
fn a_coordinate_keeps_the_name_it_reads_when_the_other_moves() {
    let (mut session, profile, c) = bored(true);
    let x = session.committed_doc().definition_reads(c)[0];
    redraw(&mut session, profile, circle([BORED_AT[0], 0.003], 0.004));
    let [_, moved] = centres(&session, profile);
    let moved = moved.expect("a point");
    assert_ne!(moved, c);
    let doc = session.committed_doc();
    assert_eq!(doc.definition_reads(moved)[0], x, "the named x");
}
