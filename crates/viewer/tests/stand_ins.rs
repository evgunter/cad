//! **A body some reader with no value reads is a stand-in**
//! (`crates/viewer/README.md`, *What the picture shows*; GQ2): a body is
//! intermediate only while every node that reads it as a body has a
//! value in the landed run, so the inputs of a failed or poisoned reader
//! are drawn as themselves, wearing the stand-in mark, and hovering one
//! names the reader. When the failure is fixed they are intermediate
//! again with nothing stored, and the author's own hides and shows hold
//! across the default moving. An intersect that is validly empty has a
//! value, so its operands stay hidden.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common;
use pncad::document::{
    Bodies, BodyRead, Dimension, Doc, Formula, LoopProgram, Node, Operand, ProfileProgram,
    RecipeNodeId, SlotId,
};
use pncad::geom_core::Tol;
use viewer::pickindex::PickIndex;
use viewer::scene::SceneMesh;
use viewer::session::{DocSession, FaceSelection, Hovered, SessionOp};
use viewer::world::Picture;

/// The boxes' side in x and y.
const SIDE: f64 = 0.02;

/// A `SIDE`-square box `depth` tall at `(x, y)`, in a space of its own.
fn extrude_at(
    doc: &Doc<ProfileProgram>,
    at: [f64; 2],
    depth: f64,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, profile) = common::inserted(doc, common::rectangle(at, SIDE, SIDE), tol);
    common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(depth),
        },
        tol,
    )
}

/// A box placed into the world: the document and its copy, which is
/// what a boolean over two of them reads.
fn world_box(
    doc: &Doc<ProfileProgram>,
    at: [f64; 2],
    depth: f64,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (doc, body) = extrude_at(doc, at, depth, tol);
    common::world_copy(&doc, body, tol)
}

/// A torus about world +y through the origin, its tube a 5 mm circle
/// centred 20 mm out, placed into the world: the document and its copy.
fn world_torus(doc: Doc<ProfileProgram>, tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let mut session = common::inline_without_door(doc, tol);
    let profile = common::session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![LoopProgram::Circle {
                centre: [common::len(0.02), Formula::zero(Dimension::Length)],
                radius: common::len(0.005),
            }],
        },
    );
    let torus = common::session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis_through: [
                Formula::zero(Dimension::Length),
                Formula::zero(Dimension::Length),
            ],
            axis_heading: Formula::turn_over(4).expect("a quarter turn"),
            angle: common::ang(core::f64::consts::TAU),
        },
    );
    common::inserted(
        session.committed_doc(),
        common::world_place(Operand::Output {
            node: torus,
            port: 0,
        }),
        tol,
    )
}

/// `members`, each read whole.
fn reads(members: &[RecipeNodeId]) -> Bodies<BodyRead<Formula>> {
    Bodies::spelled(
        members
            .iter()
            .map(|&member| BodyRead::plain(Operand::from(member)))
            .collect(),
    )
}

/// A shell of `copy` (a copy of the extrude `extrude`) `thickness`
/// thick, open at its start cap.
fn shelled(
    doc: &Doc<ProfileProgram>,
    copy: RecipeNodeId,
    extrude: RecipeNodeId,
    thickness: Formula,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let cap = pncad::prelude::StableName {
        kind: pncad::prelude::EntityKind::Face,
        node: extrude,
        path: vec![pncad::select::RoleSeg::Cap(pncad::select::CapEnd::Start)],
    };
    common::inserted(
        doc,
        Node::Shell {
            thickness,
            open: Operand::select(Operand::from(copy), vec![cap]),
        },
        tol,
    )
}

/// A thickness the evaluator refuses: a length over a zero scalar,
/// well-dimensioned at the door and non-finite at evaluation.
fn refused_thickness() -> Formula {
    Formula::div(common::len(0.001), common::scl(0.0)).expect("a length over a scalar")
}

/// The source of the world copy `copy`.
fn source_of(doc: &Doc<ProfileProgram>, copy: RecipeNodeId) -> RecipeNodeId {
    viewer::world::copy_source(doc, copy, 0)
        .expect("a world copy places a body")
        .operation
}

/// An inline session over `doc`, landed.
fn landed(doc: Doc<ProfileProgram>, tol: Tol) -> DocSession {
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    session
}

/// The landed run's picture of the committed document.
fn picture(session: &DocSession) -> Picture {
    Picture::of(session.committed_doc(), &session.run_standing())
}

/// The nodes `index` draws a part of.
fn drawn(index: &PickIndex) -> BTreeSet<RecipeNodeId> {
    index.parts().iter().map(|part| part.node()).collect()
}

/// Whether `node` has a value in `session`'s landed run.
fn has_value(session: &DocSession, node: RecipeNodeId) -> bool {
    session.evaluation().expect("landed").value(node).is_some()
}

/// A hover on a face of the drawn body of `node`.
fn hover_on(index: &PickIndex, node: RecipeNodeId) -> Hovered {
    let id = *index
        .ids_of_node(node)
        .first()
        .expect("the body draws a patch");
    Hovered::Face(FaceSelection {
        name: index.name_of(id).expect("a drawn patch is named").clone(),
        node,
        body: 0,
    })
}

/// **A failed union's operands are drawn as stand-ins.** A torus and a
/// box placed into the world overlap, and their union is refused by the
/// kernel: the two copies the union reads are drawn, each a stand-in for
/// the union, every corner of them carries the stand-in flag, and a hover
/// on either names the union. The union draws nothing, and the bodies the
/// copies place stay hidden: their placements have values.
///
/// *Breaks if* intermediacy is read from the recipe alone (the copies
/// vanish), the pick index or the scene drops the stand-in, or the hover
/// says nothing.
#[test]
fn a_failed_unions_operands_are_drawn_as_stand_ins() {
    let tol = Tol::witness();
    let (doc, torus) = world_torus(Doc::empty_derived("stand-ins-union", tol), tol);
    let (doc, block) = world_box(&doc, [0.015, -0.01], 0.02, tol);
    let (doc, union) = common::inserted(
        &doc,
        Node::Union {
            members: reads(&[torus, block]),
        },
        tol,
    );
    let session = landed(doc, tol);
    let doc = session.committed_doc();
    assert!(
        session
            .evaluation()
            .and_then(|run| run.node_error(union))
            .is_some(),
        "the premise: the kernel refuses a box pierced by a torus, so the union fails itself"
    );

    let picture = picture(&session);
    for operand in [torus, block] {
        assert_eq!(
            picture.stands_in_for(operand, 0),
            Some(union),
            "each operand stands in for the failed union"
        );
    }
    let index = common::plate_index(&session);
    assert_eq!(
        drawn(&index),
        BTreeSet::from([torus, block]),
        "the copies are drawn, and neither the union nor what the copies place"
    );
    let scene = index.scene_for(&session.display_view()).expect("a scene");
    assert!(
        scene
            .flags()
            .iter()
            .all(|flag| flag & SceneMesh::FLAG_STAND_IN != 0),
        "every corner drawn is a stand-in's, and carries its mark"
    );
    for operand in [torus, block] {
        assert_eq!(
            viewer::marks::stand_in_said(&index, doc, Some(&hover_on(&index, operand))),
            Some(format!(
                "standing in for {}, which has no value",
                viewer::tree::spelled(&doc.spoken(union))
            )),
            "a hover on a stand-in names the union"
        );
    }
    let toggles = session.toggles();
    for operand in [torus, block] {
        let toggle = toggles.body(operand).expect("a copy has a toggle");
        assert!(
            toggle.on && toggle.drawn_by_default,
            "the View pane reads a stand-in on, by default"
        );
    }
}

/// **A poisoned chain draws the last good body on each branch.** `E` is
/// shelled by `A`, which fails; `C` unions `A` with `D` and is poisoned
/// through it. `E` and `D` are drawn, `E` a stand-in for `A` and `D` one
/// for `C`; `A` and `C` draw nothing.
///
/// *Breaks if* a reader with no value still takes over what it reads, or
/// a poisoned reader is told apart from a failed one.
#[test]
fn a_poisoned_chain_draws_the_last_good_body_on_each_branch() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("stand-ins-chain", tol);
    let (doc, e) = world_box(&doc, [0.0, 0.0], 0.01, tol);
    let (doc, d) = world_box(&doc, [0.01, 0.0], 0.01, tol);
    let e_source = source_of(&doc, e);
    let (doc, a) = shelled(&doc, e, e_source, refused_thickness(), tol);
    let (doc, c) = common::inserted(
        &doc,
        Node::Union {
            members: reads(&[a, d]),
        },
        tol,
    );
    let session = landed(doc, tol);
    let run = session.evaluation().expect("landed");
    assert!(
        run.node_error(a).is_some() && run.result(c).and_then(|r| r.poisoned_through()) == Some(a),
        "the premise: the shell fails, and the union is poisoned through it"
    );

    let picture = picture(&session);
    assert_eq!(picture.stands_in_for(e, 0), Some(a), "E stands in for A");
    assert_eq!(picture.stands_in_for(d, 0), Some(c), "D stands in for C");
    let index = common::plate_index(&session);
    assert_eq!(
        drawn(&index),
        BTreeSet::from([e, d]),
        "E and D are drawn; A and C draw nothing"
    );
}

/// **A body a mirror built from and a failed subtract reads is drawn.**
/// The box's copy is mirrored across its own end cap, which builds, and
/// cut by a torus, which the kernel refuses: the subtract never happened,
/// so its input is drawn, a stand-in for it, beside the mirror's part.
///
/// *Breaks if* one reader with a value is taken to hide a body whatever
/// its other readers' standing.
#[test]
fn a_body_a_built_mirror_and_a_failed_subtract_read_is_drawn() {
    let tol = Tol::witness();
    let (doc, torus) = world_torus(Doc::empty_derived("stand-ins-mirror", tol), tol);
    let (doc, block) = world_box(&doc, [0.015, -0.01], 0.02, tol);
    let block_source = source_of(&doc, block);
    let mut session = landed(doc, tol);
    let mirrored = session.perform(SessionOp::AddMirror {
        body: block.into(),
        plane: viewer::session::ToolPlane::Face(FaceSelection {
            name: pncad::prelude::StableName {
                kind: pncad::prelude::EntityKind::Face,
                node: block_source,
                path: vec![pncad::select::RoleSeg::Cap(pncad::select::CapEnd::End)],
            },
            node: block,
            body: 0,
        }),
    });
    assert!(mirrored.refusal.is_none(), "{:?}", mirrored.refusal);
    let doc = session.committed_doc();
    let mirror = *mirrored
        .minted
        .iter()
        .find(|&&n| matches!(doc.node(n), Some(Node::Mirror { .. })))
        .expect("the commit mints the mirror");
    let (doc, subtract) = common::inserted(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::from(block)),
            tool: reads(&[torus]),
        },
        tol,
    );
    let session = landed(doc, tol);
    assert!(
        has_value(&session, mirror)
            && session
                .evaluation()
                .and_then(|run| run.node_error(subtract))
                .is_some(),
        "the premise: the mirror builds and the subtract fails itself"
    );

    let picture = picture(&session);
    assert_eq!(
        picture.stands_in_for(block, 0),
        Some(subtract),
        "the block stands in for the subtract"
    );
    assert!(
        drawn(&common::plate_index(&session)).contains(&block),
        "and is drawn though the mirror, which has a value, reads it too"
    );
}

/// **Fixing the failure makes the stand-ins intermediate again, with
/// nothing stored, and the author's toggles hold across the default
/// moving.** Two boxes in the world, each shelled. Built, both are
/// intermediate; the author shows `D`. Both shells then fail: `E` and `D`
/// are stand-ins, and the author hides `E`. Fixed, `E` stays hidden and
/// `D` stays shown, by the toggles alone; broken again, `E` stays hidden.
/// A third box, never toggled, follows the default each way.
///
/// *Breaks if* a failure is remembered past its fix, or a toggle is
/// recorded against anything but the default it was set over.
#[test]
fn fixing_the_failure_re_hides_the_stand_ins_and_keeps_the_authors_toggles() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("stand-ins-fix", tol);
    let (doc, e) = world_box(&doc, [0.0, 0.0], 0.01, tol);
    let (doc, d) = world_box(&doc, [0.03, 0.0], 0.01, tol);
    let (doc, f) = world_box(&doc, [0.06, 0.0], 0.01, tol);
    let mut shells = Vec::new();
    let mut doc = doc;
    for body in [e, d, f] {
        let source = source_of(&doc, body);
        let (next, shell) = shelled(&doc, body, source, common::len(0.001), tol);
        doc = next;
        shells.push(shell);
    }
    let mut session = landed(doc, tol);
    let set_thickness = |session: &mut DocSession, text: &str| {
        for &shell in &shells {
            let outcome = session.perform(SessionOp::SetSlotExpression {
                node: shell,
                slot: SlotId::ShellThickness,
                text: text.to_owned(),
            });
            assert!(outcome.refusal.is_none(), "{text}: {:?}", outcome.refusal);
        }
        session.pump();
    };
    let on = |session: &DocSession, node| session.toggles().body_on(node);
    let stands_in = |session: &DocSession, node| picture(session).stands_in_for(node, 0).is_some();

    assert!(
        shells.iter().all(|&shell| has_value(&session, shell)),
        "the premise: every shell builds"
    );
    assert!(!on(&session, e) && !on(&session, d) && !on(&session, f));
    let shown = session.perform(SessionOp::SetBodyOn { node: d, on: true });
    assert!(shown.refusal.is_none(), "{:?}", shown.refusal);

    set_thickness(&mut session, "1 mm / 0");
    assert!(
        shells.iter().all(|&shell| !has_value(&session, shell)),
        "the premise: every shell fails"
    );
    assert!(
        [e, d, f]
            .iter()
            .all(|&body| stands_in(&session, body) && on(&session, body)),
        "each box is a stand-in, drawn"
    );
    let hidden = session.perform(SessionOp::SetBodyOn { node: e, on: false });
    assert!(hidden.refusal.is_none(), "{:?}", hidden.refusal);
    assert!(!on(&session, e), "the hide takes");

    set_thickness(&mut session, "1 mm");
    assert!(
        [e, d, f].iter().all(|&body| !stands_in(&session, body)),
        "fixed, nothing stands in"
    );
    assert!(!on(&session, f), "an untoggled box is intermediate again");
    assert!(on(&session, d), "the author's show holds");
    assert!(!on(&session, e), "the author's hide holds");

    set_thickness(&mut session, "1 mm / 0");
    assert!(on(&session, f), "broken again, the untoggled box is drawn");
    assert!(!on(&session, e), "and the hide still holds");
}

/// **An intersect that is validly empty has a value**, so its operands
/// stay hidden: two disjoint boxes' intersect is nothing, and that is a
/// result, not a failure.
///
/// *Breaks if* an empty value is read as no value. A guard: it holds
/// before and after the stand-in rule.
#[test]
fn a_validly_empty_intersect_keeps_its_operands_hidden() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("stand-ins-empty", tol);
    let (doc, a) = world_box(&doc, [0.0, 0.0], 0.01, tol);
    let (doc, b) = world_box(&doc, [0.05, 0.0], 0.01, tol);
    let (doc, meet) = common::inserted(
        &doc,
        Node::Intersect {
            members: reads(&[a, b]),
        },
        tol,
    );
    let session = landed(doc, tol);
    assert!(
        has_value(&session, meet),
        "the premise: an empty intersect has a value"
    );
    let picture = picture(&session);
    assert!(picture.stand_ins.is_empty(), "nothing stands in");
    assert!(
        !picture.is_drawn(a) && !picture.is_drawn(b),
        "the operands stay hidden"
    );
}
