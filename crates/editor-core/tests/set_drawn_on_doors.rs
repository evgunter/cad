//! **The doors that write a profile's frame** (`DocEdit::SetDrawnOn`,
//! `DocEdit::SetParam` at its frame): a round trip that leaves the
//! document as it was, a frame that reads the profile (through a chain,
//! or through a space read by name) refused as a cycle, traced faces
//! kept on a frame of their space and refused off it, and a trace step
//! refused on a profile drawn free.

#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::result_large_err,
    clippy::unwrap_used
)]

use crate::fixture::{self, ang, len};
use crate::intent_s6_c_trace::{RADIUS, boss_on, boss_steps, cylinder, eval};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::{
    CapEnd, DocEdit, DrawnOn, EditError, LoopProgram, Mate, MateSense, Node, Operand, Orientation,
    ProfileDoc, ProfileProgram, RecipeNodeId, Sensed, SignedAxis, SlotId, SlotValue, VarId,
};
use geom_core::Tol;

fn apply(doc: &ProfileDoc, edit: DocEdit<ProfileProgram>) -> Result<ProfileDoc, EditError> {
    editor_core::apply(doc, &edit, Tol::witness()).map(|applied| applied.doc)
}

fn on(frame: VarId) -> Option<DrawnOn<Operand>> {
    Some(DrawnOn {
        frame: Operand::Var(frame),
        faces: Vec::new(),
    })
}

/// A datum with an empty bundle in `space`: its frame.
fn bare_datum(doc: ProfileDoc, space: VarId) -> (ProfileDoc, RecipeNodeId, VarId) {
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = fixture::insert(doc, Node::datum(Operand::Var(space), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    (doc, datum, frame)
}

/// A datum in the world flush on `face` (a plane operand source).
fn datum_on(doc: ProfileDoc, face: Operand) -> (ProfileDoc, RecipeNodeId, VarId) {
    let (doc, datum, frame) = bare_datum(doc, VarId::WORLD);
    let mate = Mate {
        on: RoleRead::through(Operand::Var(frame), PoseRole::Xy),
        to: fixture::plane(face).into(),
        sensed: Some(Sensed {
            sense: MateSense::Same,
            orient: Orientation::new(SignedAxis::PlusX, SignedAxis::PlusZ).expect("two axes"),
        }),
    };
    let (doc, _) = fixture::mated(doc, datum, mate, &[]);
    (doc, datum, frame)
}

/// A world block (`2 × 2 × 1`, placed), a free square read by a named
/// length, its extrude, a revolve of the same profile, and a copy of the
/// extrude stood in the world.
struct Rich {
    doc: ProfileDoc,
    block_copy: RecipeNodeId,
    block: RecipeNodeId,
    profile: RecipeNodeId,
    boss: RecipeNodeId,
    revolve: RecipeNodeId,
    boss_copy: RecipeNodeId,
}

fn rich() -> Rich {
    let doc = ProfileDoc::empty_derived("set_drawn_on_doors", Tol::witness());
    let (doc, outline) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![vec![
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 2.0),
            (0.0, 2.0),
        ]])),
    );
    let (doc, block) = fixture::insert(
        doc,
        Node::Extrude {
            profile: outline.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, block_copy) = fixture::insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(block))),
    );
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(0.5, 0.5), (1.0, 0.5), (1.0, 1.0), (0.5, 1.0)])
                    .expect("finite corners")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, boss) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, revolve) = fixture::insert(
        doc,
        Node::Revolve {
            profile: profile.into(),
            axis: editor_core::Pose2Def::moved(
                editor_core::SketchAxis::X,
                [len(0.0), len(0.0)],
                ang(std::f64::consts::FRAC_PI_2),
            )
            .into(),
            angle: ang(std::f64::consts::FRAC_PI_2),
        },
    );
    let (doc, boss_copy) = fixture::insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(boss))),
    );
    Rich {
        doc,
        block_copy,
        block,
        profile,
        boss,
        revolve,
        boss_copy,
    }
}

/// free → on a datum → free leaves the whole
/// document as it was (nodes, variables, mint).
#[test]
fn free_to_datum_and_back_is_the_document_it_was() {
    let r = rich();
    let top = Operand::select(
        editor_core::BodyRead::plain(Operand::from(r.block_copy)),
        vec![fixture::fname(
            r.block,
            editor_core::test_support::cap_role(
                &r.doc,
                r.block,
                CapEnd::End,
                geom_core::Tol::witness(),
            ),
        )],
    );
    let (doc, _datum, frame) = datum_on(r.doc, top);
    let applied = editor_core::apply(
        &doc,
        &DocEdit::SetDrawnOn {
            node: r.profile,
            on: on(frame),
        },
        Tol::witness(),
    )
    .expect("the door puts the profile on the datum");
    let drawn = applied.doc;
    let ev = fixture::run(&drawn, &editor_core::EvalOptions::default());
    for (what, node) in [
        ("profile", r.profile),
        ("extrude", r.boss),
        ("revolve", r.revolve),
        ("copy", r.boss_copy),
    ] {
        assert!(
            ev.usable(node).is_ok(),
            "on the datum, the {what} builds: {:?}",
            ev.node_error(node).map(|e| e.kind.to_string())
        );
    }
    let applied = editor_core::apply(
        &drawn,
        &DocEdit::SetDrawnOn {
            node: r.profile,
            on: None,
        },
        Tol::witness(),
    )
    .expect("the door takes the profile off");
    let freed = applied.doc;
    for id in doc.ids() {
        assert_eq!(freed.node(id), doc.node(id), "node {id:?} as it was");
    }
    assert_eq!(freed.var_ids(), doc.var_ids(), "the same variables");
    for v in doc.var_ids() {
        assert_eq!(freed.var(v), doc.var(v), "var {v:?} as it was");
    }
    assert!(freed == doc, "the whole document is the one it was");
}

/// a datum flush on another
/// datum that stands on the boss's top reads the profile; drawing the
/// profile on it is refused as a cycle.
#[test]
fn a_datum_reading_the_profile_through_a_chain_cycles() {
    let r = rich();
    let boss_top = Operand::select(
        editor_core::BodyRead::plain(Operand::from(r.boss_copy)),
        vec![fixture::fname(
            r.boss,
            editor_core::test_support::cap_role(
                &r.doc,
                r.boss,
                CapEnd::End,
                geom_core::Tol::witness(),
            ),
        )],
    );
    let (doc, _a, a_frame) = datum_on(r.doc, boss_top);
    let (doc, b, b_frame) = bare_datum(doc, VarId::WORLD);
    let mate = Mate {
        on: RoleRead::through(Operand::Var(b_frame), PoseRole::Xy),
        to: RoleRead::through(Operand::Var(a_frame), PoseRole::Xy),
        sensed: Some(Sensed::new(MateSense::Same)),
    };
    let (doc, _) = fixture::mated(doc, b, mate, &[]);
    let cycle = apply(
        &doc,
        DocEdit::SetDrawnOn {
            node: r.profile,
            on: on(b_frame),
        },
    );
    assert!(
        matches!(cycle, Err(EditError::WouldCycle { .. })),
        "a frame reading the profile through a chain cycles: {:?}",
        cycle.map(|_| ())
    );
}

/// a datum placed into the
/// boss's own space reads the boss's space output, so drawing the
/// profile on it cycles.
#[test]
fn a_datum_in_the_bosss_own_space_cycles() {
    let r = rich();
    let space = r.doc.output(r.boss, 1).expect("an extrude's space");
    let (doc, _d, frame) = bare_datum(r.doc, space);
    let cycle = apply(
        &doc,
        DocEdit::SetDrawnOn {
            node: r.profile,
            on: on(frame),
        },
    );
    assert!(
        matches!(cycle, Err(EditError::ReadsItsReader { .. })),
        "a frame in the boss's own space reads the profile back through it: {:?}",
        cycle.map(|_| ())
    );
}

/// a profile tracing its body's wall, re-pointed by the
/// slot door onto a datum in that body's space at its origin, keeps its
/// traces and builds.
#[test]
fn a_traced_profile_re_pointed_onto_a_datum_in_its_bodys_space_builds() {
    let (doc, cyl) = cylinder(RADIUS, None);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(cyl, 0),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let scene = boss_on(doc, cyl, frame, boss_steps());
    let space = scene.doc.output(cyl, 1).expect("the cylinder's space");
    let (doc, _d, datum_frame) = bare_datum(scene.doc, space);
    let before = match doc.node(scene.footprint) {
        Some(Node::Profile(p)) => p.clone(),
        other => panic!("{other:?}"),
    };
    let moved = apply(
        &doc,
        DocEdit::SetParam {
            node: scene.footprint,
            slot: SlotId::Operand(editor_core::OperandSlot::Frame),
            value: SlotValue::from(Operand::Var(datum_frame)),
            fresh: Vec::new(),
        },
    )
    .expect("the slot door re-points the frame");
    let after = match moved.node(scene.footprint) {
        Some(Node::Profile(p)) => p.clone(),
        other => panic!("{other:?}"),
    };
    assert_eq!(
        after.on.as_ref().map(|o| o.faces.clone()),
        before.on.as_ref().map(|o| o.faces.clone()),
        "the traces are kept"
    );
    let ev = eval(&moved);
    assert!(
        ev.node_error(scene.footprint).is_none() && ev.node_error(scene.boss).is_none(),
        "the traced boss builds on the datum: {:?}",
        ev.node_error(scene.footprint)
            .or_else(|| ev.node_error(scene.boss))
            .map(|e| e.kind.to_string())
    );
    // The same through the new door, the faces given whole.
    let whole = apply(
        &doc,
        DocEdit::SetDrawnOn {
            node: scene.footprint,
            on: Some(DrawnOn {
                frame: Operand::Var(datum_frame),
                faces: before
                    .on
                    .as_ref()
                    .map(|o| o.faces.iter().map(|&v| Operand::Var(v)).collect::<Vec<_>>())
                    .unwrap_or_default(),
            }),
        },
    );
    assert!(
        whole.is_ok(),
        "the door writes the frame with the traced faces given whole: {:?}",
        whole.map(|_| ())
    );
}

/// a datum in the WORLD while the traced
/// body is in its own space: the re-point is refused with its reason.
#[test]
fn a_traced_profile_re_pointed_onto_a_world_datum_is_refused() {
    let (doc, cyl) = cylinder(RADIUS, None);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(cyl, 0),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let scene = boss_on(doc, cyl, frame, boss_steps());
    let (doc, _d, datum_frame) = bare_datum(scene.doc, VarId::WORLD);
    let moved = apply(
        &doc,
        DocEdit::SetParam {
            node: scene.footprint,
            slot: SlotId::Operand(editor_core::OperandSlot::Frame),
            value: SlotValue::from(Operand::Var(datum_frame)),
            fresh: Vec::new(),
        },
    );
    assert!(
        moved.is_err(),
        "a frame in another space than the traces is refused"
    );
}

/// Draw free on a profile whose steps read a traced face
/// is refused by the door.
#[test]
fn draw_free_on_a_traced_profile_is_refused() {
    let (doc, cyl) = cylinder(RADIUS, None);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(cyl, 0),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let scene = boss_on(doc, cyl, frame, boss_steps());
    let freed = apply(
        &scene.doc,
        DocEdit::SetDrawnOn {
            node: scene.footprint,
            on: None,
        },
    );
    assert!(
        matches!(
            &freed,
            Err(EditError::ProfileProgramRefused { refusal, .. })
                if matches!(
                    &**refusal,
                    editor_core::ProgramRefusal::Trace(editor_core::TraceRefusal {
                        fault: editor_core::TraceStepFault::Undrawn,
                        ..
                    })
                )
        ),
        "refused, a trace read with no frame: {:?}",
        freed.map(|_| ())
    );
    // The insert door asks the same of a free profile with a trace step.
    let inserted = editor_core::apply(
        &scene.doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Chain(boss_steps()).into()],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
        Tol::witness(),
    );
    assert!(
        matches!(inserted, Err(EditError::ProfileProgramRefused { .. })),
        "the insert door refuses it too: {:?}",
        inserted.map(|_| ())
    );
}
