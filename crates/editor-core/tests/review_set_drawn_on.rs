//! Review probes for `DocEdit::SetDrawnOn` (PR 9164): round trips, cycles
//! through a chain, traced faces kept or refused.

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
    CapEnd, DocEdit, DrawnOn, EditError, LoopProgram, Mate, MateSense, Node, NodeResult, Operand,
    Orientation, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg, Sensed, SignedAxis, SlotId,
    SlotValue, VarId,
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
    let doc = ProfileDoc::empty_derived("review_set_drawn_on", Tol::witness());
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
                    .expect("finite corners"),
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
        },
    );
    let (doc, revolve) = fixture::insert(
        doc,
        Node::Revolve {
            profile: profile.into(),
            axis_through: [len(0.0), len(0.0)],
            axis_heading: ang(std::f64::consts::FRAC_PI_2),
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

/// **Dispatcher claim 1**: free → on a datum → free leaves the whole
/// document as it was (nodes, variables, mint).
#[test]
fn review_free_to_datum_and_back_is_the_document_it_was() {
    let r = rich();
    let top = Operand::select(
        editor_core::BodyRead::plain(Operand::from(r.block_copy)),
        vec![fixture::fname(r.block, RoleSeg::Cap(CapEnd::End))],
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
    eprintln!("maintenance on: {:?}", applied.maintenance);
    let drawn = applied.doc;
    let ev = fixture::run(&drawn, &editor_core::EvalOptions::default());
    for (what, node) in [
        ("profile", r.profile),
        ("extrude", r.boss),
        ("revolve", r.revolve),
        ("copy", r.boss_copy),
    ] {
        eprintln!(
            "on the datum, {what}: {:?}",
            ev.nodes.get(&node).map(|n| matches!(n, NodeResult::Ok(_)))
        );
        if let Some(e) = ev.node_error(node) {
            eprintln!("   {what} error: {}", e.kind);
        }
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
    eprintln!("maintenance off: {:?}", applied.maintenance);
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

/// **Dispatcher claim 2, through a chain**: a datum flush on another
/// datum that stands on the boss's top reads the profile; drawing the
/// profile on it is refused as a cycle.
#[test]
fn review_a_datum_reading_the_profile_through_a_chain_cycles() {
    let r = rich();
    let boss_top = Operand::select(
        editor_core::BodyRead::plain(Operand::from(r.boss_copy)),
        vec![fixture::fname(r.boss, RoleSeg::Cap(CapEnd::End))],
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

/// **Dispatcher claim 2, by the space read**: a datum placed into the
/// boss's own space reads the boss's space output, so drawing the
/// profile on it cycles.
#[test]
fn review_a_datum_in_the_bosss_own_space_cycles() {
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
        matches!(cycle, Err(EditError::WouldCycle { .. })),
        "a frame in the boss's own space cycles: {:?}",
        cycle.map(|_| ())
    );
}

/// **PR claim 1**: a profile tracing its body's wall, re-pointed by the
/// slot door onto a datum in that body's space at its origin, keeps its
/// traces and builds.
#[test]
fn review_a_traced_profile_re_pointed_onto_a_datum_in_its_bodys_space_builds() {
    let (doc, cyl) = cylinder(RADIUS, None);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(cyl, 0),
        &editor_core::Frame::IDENTITY,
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
            value: SlotValue::Read(Operand::Var(datum_frame)),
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
    eprintln!(
        "SetDrawnOn whole with the traced faces: {:?}",
        whole.as_ref().map(|_| ())
    );
}

/// **PR claim 1's other half**: a datum in the WORLD while the traced
/// body is in its own space: the re-point is refused with its reason.
#[test]
fn review_a_traced_profile_re_pointed_onto_a_world_datum_is_refused() {
    let (doc, cyl) = cylinder(RADIUS, None);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(cyl, 0),
        &editor_core::Frame::IDENTITY,
        Tol::witness(),
    );
    let scene = boss_on(doc, cyl, frame, boss_steps());
    let (doc, _d, datum_frame) = bare_datum(scene.doc, VarId::WORLD);
    let moved = apply(
        &doc,
        DocEdit::SetParam {
            node: scene.footprint,
            slot: SlotId::Operand(editor_core::OperandSlot::Frame),
            value: SlotValue::Read(Operand::Var(datum_frame)),
            fresh: Vec::new(),
        },
    );
    eprintln!(
        "world datum re-point: {:?}",
        moved.as_ref().map(|_| ()).map_err(|e| format!("{e:?}"))
    );
    assert!(
        moved.is_err(),
        "a frame in another space than the traces is refused"
    );
}

/// **PR claim 2**: Draw free on a profile whose steps read a traced face
/// is refused by the door.
#[test]
fn review_draw_free_on_a_traced_profile_is_refused() {
    let (doc, cyl) = cylinder(RADIUS, None);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(cyl, 0),
        &editor_core::Frame::IDENTITY,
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
    eprintln!(
        "draw free on a traced profile: {:?}",
        freed.as_ref().map(|_| ()).map_err(|e| format!("{e:?}"))
    );
    assert!(
        matches!(freed, Err(EditError::ProfileProgramRefused { .. })),
        "refused: {:?}",
        freed.map(|_| ())
    );
}

/// Follow-up: what evaluation says of a traced profile drawn free, and
/// whether the insert door refuses a free profile with a trace step.
#[test]
fn review_follow_up_draw_free_traced_evaluates() {
    let (doc, cyl) = cylinder(RADIUS, None);
    let frame = editor_core::test_support::frame_on(
        &doc,
        &Operand::output(cyl, 0),
        &editor_core::Frame::IDENTITY,
        Tol::witness(),
    );
    let scene = boss_on(doc, cyl, frame, boss_steps());
    let freed = apply(
        &scene.doc,
        DocEdit::SetDrawnOn {
            node: scene.footprint,
            on: None,
        },
    )
    .expect("written");
    let ev = eval(&freed);
    eprintln!(
        "FOLLOWUP freed footprint: {:?}",
        ev.node_error(scene.footprint).map(|e| e.kind.to_string())
    );
    eprintln!(
        "FOLLOWUP freed boss: {:?}",
        ev.node_error(scene.boss).map(|e| e.kind.to_string())
    );
    let inserted = editor_core::apply(
        &scene.doc,
        &DocEdit::InsertNode {
            node: Box::new(Node::Profile(ProfileProgram {
                loops: vec![LoopProgram::Chain(boss_steps())],
                ids: Vec::new(),
                on: None,
            })),
            fresh: Vec::new(),
        },
        Tol::witness(),
    );
    eprintln!(
        "FOLLOWUP insert of a free profile with a trace step: {:?}",
        inserted.map(|_| ()).map_err(|e| e.to_string())
    );
}

/// Follow-up: the datum in the boss's own space, evaluated.
#[test]
fn review_follow_up_datum_in_own_space_evaluates() {
    let r = rich();
    let space = r.doc.output(r.boss, 1).expect("an extrude's space");
    let (doc, d, frame) = bare_datum(r.doc, space);
    let drawn = apply(
        &doc,
        DocEdit::SetDrawnOn {
            node: r.profile,
            on: on(frame),
        },
    )
    .expect("admitted");
    let ev = fixture::run(&drawn, &editor_core::EvalOptions::default());
    for (what, node) in [
        ("datum", d),
        ("profile", r.profile),
        ("boss", r.boss),
        ("revolve", r.revolve),
        ("copy", r.boss_copy),
    ] {
        eprintln!(
            "FOLLOWUP own-space {what}: ok={:?} err={:?}",
            ev.nodes.get(&node).map(|n| matches!(n, NodeResult::Ok(_))),
            ev.node_error(node).map(|e| e.kind.to_string())
        );
    }
    eprintln!(
        "FOLLOWUP spaces: boss {:?} space var {:?}",
        drawn.node_space(r.boss),
        space
    );
    eprintln!(
        "FOLLOWUP cascade of profile: {:?}",
        editor_core::cascade_delete_order(&drawn, r.profile)
    );
}
