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
            slide: pncad::document::straight(),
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
            loops: vec![
                LoopProgram::Circle {
                    centre: [common::len(0.02), Formula::zero(Dimension::Length)],
                    radius: common::len(0.005),
                }
                .into(),
            ],
        },
    );
    let torus = common::session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::turn_over(4).expect("a quarter turn"),
            ),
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
fn reads(members: &[RecipeNodeId]) -> Bodies<Formula> {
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
        path: vec![editor_core::test_support::cap_role(
            doc,
            extrude,
            pncad::select::CapEnd::Start,
            geom_core::Tol::witness(),
        )],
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
            [union],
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
    assert!(
        [torus, block]
            .iter()
            .all(|&operand| index.is_outside(operand, 0)),
        "the premise: the product reaches neither copy"
    );
    assert!(
        scene
            .flags()
            .iter()
            .all(|flag| flag & SceneMesh::FLAG_OUTSIDE == 0),
        "a stand-in wears its own mark in place of the outside one"
    );
    for operand in [torus, block] {
        assert_eq!(
            viewer::marks::stand_in_said(&index, doc, Some(&hover_on(&index, operand))),
            Some(format!(
                "showing {} in place of {}",
                viewer::nodes::name_of(doc, operand),
                viewer::nodes::spelled(&doc.spoken(union))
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
        run.node_error(a).is_some()
            && matches!(
                run.usable(c),
                Err(pncad::document::NodeStanding::Poisoned { through, .. }) if through == a
            ),
        "the premise: the shell fails, and the union is poisoned through it"
    );

    let picture = picture(&session);
    assert_eq!(picture.stands_in_for(e, 0), [a], "E stands in for A");
    assert_eq!(picture.stands_in_for(d, 0), [c], "D stands in for C");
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
                path: vec![editor_core::test_support::cap_role(
                    session.committed_doc(),
                    block_source,
                    pncad::select::CapEnd::End,
                    geom_core::Tol::witness(),
                )],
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
        [subtract],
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
    let stands_in =
        |session: &DocSession, node| !picture(session).stands_in_for(node, 0).is_empty();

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

/// **A `⊔` with no value draws nothing of its own, so its operands are
/// drawn once, as stand-ins, and its toggle hides none of them.** `E`
/// is shelled by `A`, which fails; `U` assembles `A` with `D` and is
/// poisoned. `D` is drawn by one drawing, its own, standing in for `U`;
/// turning `U` off is accepted and leaves `D` drawn.
///
/// *Breaks if* a `⊔` with no value still draws its operands as its
/// pieces, so that each is drawn twice and the `⊔`'s toggle reads off
/// while its pieces stay on screen.
#[test]
fn a_poisoned_assembles_operands_are_drawn_once_and_its_toggle_hides_none() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("stand-ins-assemble", tol);
    let (doc, e) = world_box(&doc, [0.0, 0.0], 0.01, tol);
    let (doc, d) = world_box(&doc, [0.03, 0.0], 0.01, tol);
    let e_source = source_of(&doc, e);
    let (doc, a) = shelled(&doc, e, e_source, refused_thickness(), tol);
    let (doc, u) = common::inserted(
        &doc,
        Node::Assemble {
            members: reads(&[a, d]),
        },
        tol,
    );
    let mut session = landed(doc, tol);
    assert!(!has_value(&session, u), "the premise: the ⊔ is poisoned");

    let picture = picture(&session);
    let of_d: Vec<_> = picture
        .drawn
        .iter()
        .filter(|drawn| drawn.node == d)
        .collect();
    assert_eq!(of_d.len(), 1, "D is drawn by one drawing: {of_d:?}");
    assert!(of_d[0].within.is_empty(), "its own, as no piece of the ⊔");
    assert_eq!(picture.stands_in_for(d, 0), [u], "D stands in for U");

    let off = session.perform(SessionOp::SetBodyOn { node: u, on: false });
    assert!(off.refusal.is_none(), "{:?}", off.refusal);
    assert!(
        !session.display_view().hides(d, 0),
        "turning U off hides nothing of D"
    );
    assert!(
        drawn(&common::plate_index(&session)).contains(&d),
        "and D is drawn"
    );
}

/// **A frame on a space a stand-in alone shows is restored on reopen.**
/// An extrude in a space of its own is placed into the world by a
/// placement that fails (a slide of a length over zero), so the extrude
/// is drawn as a stand-in and its space is shown by it alone. The space
/// is free-moved and saved; reopened, the frame is restored, judged at
/// the first landing under that run's standing.
///
/// *Breaks if* the saved layout is judged before the opened document's
/// run lands, when every reader reads as having a value and the space
/// as shown by nothing.
#[test]
fn a_frame_on_a_space_only_a_stand_in_shows_is_restored_on_reopen() {
    let tol = Tol::witness();
    let dir = std::env::temp_dir().join(format!("stand-ins-reopen-{}", std::process::id()));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).expect("clear the fixture directory");
    }
    std::fs::create_dir_all(&dir).expect("create the fixture directory");
    let path = dir.join("stand-in.pncad");

    let doc = Doc::empty_derived("stand-ins-reopen", tol);
    let (doc, e) = extrude_at(&doc, [0.0, 0.0], 0.01, tol);
    let moves = vec![(
        pncad::document::Coord::slide(pncad::document::TargetAxis::X),
        refused_thickness(),
    )];
    let (doc, a) = common::inserted(
        &doc,
        Node::place(
            BodyRead::plain(Operand::from(e)),
            Operand::Var(pncad::document::VarId::WORLD),
            pncad::document::Placed::unmated(moves).bundle(),
        ),
        tol,
    );
    let space = doc
        .node_space(e)
        .expect("the extrude is in a space of its own");
    assert_ne!(
        doc.node_space(a),
        Some(space),
        "the premise: the copy is elsewhere"
    );
    let mut session = landed(doc, tol);
    assert!(!has_value(&session, a), "the premise: the placement fails");
    assert_eq!(picture(&session).stands_in_for(e, 0), [a]);
    let frame = editor_core::test_support::shift([0.0, 0.0, 0.05]);
    for op in [
        SessionOp::BeginFreeMove { node: e },
        SessionOp::PreviewFreeMove {
            node: e,
            frame: frame.into(),
        },
        SessionOp::CommitFreeMove { node: e },
        SessionOp::Save(path.clone()),
    ] {
        let outcome = session.perform(op.clone());
        assert!(outcome.refusal.is_none(), "{op:?}: {:?}", outcome.refusal);
    }
    assert_eq!(
        viewer::test_support::held_frame(session.display().free_move_of(space).copied()),
        viewer::test_support::held_frame(Some(frame))
    );

    let mut reopened = DocSession::inline(Doc::empty_derived("stand-ins-boot", tol), tol);
    let opened = reopened.perform(SessionOp::Open(path));
    assert!(opened.refusal.is_none(), "{:?}", opened.refusal);
    reopened.pump();
    assert_eq!(
        reopened.take_landed_layout(),
        Vec::new(),
        "the landing restores the frame and drops nothing"
    );
    assert_eq!(
        viewer::test_support::held_frame(reopened.display().free_move_of(space).copied()),
        viewer::test_support::held_frame(Some(frame)),
        "the frame is where it was saved"
    );
    std::fs::remove_dir_all(&dir).expect("clean the fixture directory");
}

/// A two-member row of a box in a space of its own: the session, the
/// box and the pattern.
fn row_of_two(tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let mut session = common::inline_without_door(Doc::empty_derived("stand-ins-row", tol), tol);
    let body = common::xy_box_in(&mut session, [SIDE, SIDE, 0.01]);
    let pattern = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: body.into(),
            count: 2,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(SIDE * 2.0),
            },
        },
    );
    session.pump();
    (session, body, pattern)
}

/// A shell `thickness` thick of member `member` of `pattern`, a row of
/// the box `body`, open at the member's start cap.
fn shelled_member(
    doc: &Doc<ProfileProgram>,
    pattern: RecipeNodeId,
    member: i64,
    body: RecipeNodeId,
    thickness: Formula,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let cap = pncad::prelude::StableName {
        kind: pncad::prelude::EntityKind::Face,
        node: body,
        path: vec![editor_core::test_support::cap_role(
            doc,
            body,
            pncad::select::CapEnd::Start,
            geom_core::Tol::witness(),
        )],
    };
    common::inserted(
        doc,
        Node::Shell {
            thickness,
            open: Operand::select(
                BodyRead::indexed(Operand::Node(pattern), vec![Formula::count(member)]),
                vec![cap],
            ),
        },
        tol,
    )
}

/// The members of `node` `index` draws a part of.
fn members_drawn(index: &PickIndex, node: RecipeNodeId) -> BTreeSet<u32> {
    index
        .parts()
        .iter()
        .filter(|part| part.node() == node)
        .map(|part| part.body())
        .collect()
}

/// **A reader with no value gives back the one member it reads.** A row
/// of two is fused by a union over the family, which takes the row whole; a shell
/// of member 1 fails, so member 1 alone is drawn, standing in for it.
/// Then the row's members are each shelled, which takes each alone, and
/// a third shell of member 1 fails: member 1 alone is drawn again.
///
/// *Breaks if* a member read with no value gives back the whole family,
/// or is not subtracted from what the members read alone take.
#[test]
fn a_reader_with_no_value_gives_back_the_one_member_it_reads() {
    let tol = Tol::witness();
    let (session, body, pattern) = row_of_two(tol);
    let base = session.committed_doc().clone();

    let (doc, fused) = common::inserted(
        &base,
        Node::Union {
            members: Bodies::Family(BodyRead::plain(Operand::Node(pattern))),
        },
        tol,
    );
    let (doc, failed) = shelled_member(&doc, pattern, 1, body, refused_thickness(), tol);
    let whole = landed(doc, tol);
    assert!(
        has_value(&whole, fused) && !has_value(&whole, failed),
        "the premise: the union over the row builds, and the shell fails"
    );
    let picture = picture(&whole);
    assert_eq!(picture.stands_in_for(pattern, 1), [failed]);
    assert_eq!(picture.stands_in_for(pattern, 0), []);
    assert_eq!(
        members_drawn(&common::plate_index(&whole), pattern),
        BTreeSet::from([1]),
        "taken whole by the union, the row draws only the member the failed shell reads"
    );

    let (doc, zero) = shelled_member(&base, pattern, 0, body, common::len(0.001), tol);
    let (doc, one) = shelled_member(&doc, pattern, 1, body, common::len(0.001), tol);
    let (doc, failed) = shelled_member(&doc, pattern, 1, body, refused_thickness(), tol);
    let alone = landed(doc, tol);
    assert!(
        has_value(&alone, zero) && has_value(&alone, one) && !has_value(&alone, failed),
        "the premise: two shells build, the third fails"
    );
    assert_eq!(
        members_drawn(&common::plate_index(&alone), pattern),
        BTreeSet::from([1]),
        "taken member by member, the row draws only the member the failed shell gives back"
    );
}

/// **A body two readers with no value read stands in for both, in
/// document order**, and its hover names both.
///
/// *Breaks if* the picture, or the hover, keeps one of them.
#[test]
fn a_body_two_failed_readers_read_names_both() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("stand-ins-two", tol);
    let (doc, e) = world_box(&doc, [0.0, 0.0], 0.01, tol);
    let e_source = source_of(&doc, e);
    let (doc, first) = shelled(&doc, e, e_source, refused_thickness(), tol);
    let (doc, second) = shelled(&doc, e, e_source, refused_thickness(), tol);
    let session = landed(doc, tol);
    assert!(
        !has_value(&session, first) && !has_value(&session, second),
        "the premise: both shells fail"
    );
    assert_eq!(picture(&session).stands_in_for(e, 0), [first, second]);
    let index = common::plate_index(&session);
    let doc = session.committed_doc();
    assert_eq!(
        viewer::marks::stand_in_said(&index, doc, Some(&hover_on(&index, e))),
        Some(format!(
            "showing {} in place of {} and {}",
            viewer::nodes::name_of(doc, e),
            viewer::nodes::spelled(&doc.spoken(first)),
            viewer::nodes::spelled(&doc.spoken(second))
        ))
    );
}

/// **A reader added since the run counts as having a value**: the run
/// says nothing of it, so what it reads is intermediate until a run
/// says otherwise, and no stand-in flashes before its first landing.
///
/// *Breaks if* a node the landed run never ran over is taken to have no
/// value.
#[test]
fn a_reader_added_since_the_run_takes_over_what_it_reads() {
    let tol = Tol::witness();
    let doc = Doc::empty_derived("stand-ins-added", tol);
    let (doc, a) = world_box(&doc, [0.0, 0.0], 0.01, tol);
    let (doc, b) = world_box(&doc, [0.01, 0.0], 0.01, tol);
    let mut session = landed(doc, tol);
    let added = session.perform(SessionOp::AddBoolean {
        spec: viewer::session::BooleanSpec::Union(vec![
            BodyRead::plain(Operand::from(a)),
            BodyRead::plain(Operand::from(b)),
        ]),
        relates: Vec::new(),
    });
    assert!(added.refusal.is_none(), "{:?}", added.refusal);
    let union = *added.minted.first().expect("the union is minted");
    assert!(
        session
            .evaluation()
            .is_some_and(|run| !run.order.contains(&union)),
        "the premise: the landed run has not run over the union"
    );
    let picture = picture(&session);
    assert!(picture.stand_ins.is_empty(), "nothing stands in");
    assert!(
        !picture.is_drawn(a) && !picture.is_drawn(b),
        "the union's operands are intermediate already"
    );
}

/// **A pattern that builds has a value to the picture**, so the body it
/// places is intermediate and no stand-in: the row of two builds, its
/// run standing does not count it a node left without a value, nothing
/// stands in for its source, and the source is not drawn. Red if the run
/// standing asks only for one value (`Evaluation::usable`), which a
/// family evaluated once per member is not.
#[test]
fn a_built_patterns_source_is_no_stand_in() {
    let tol = Tol::witness();
    let (session, body, pattern) = row_of_two(tol);
    let eval = session.evaluation().expect("landed");
    assert!(
        eval.built(pattern).is_ok(),
        "the premise: the pattern builds"
    );
    let picture = picture(&session);
    assert_eq!(
        picture.stands_in_for(body, 0),
        [],
        "a built pattern's source stands in for nothing"
    );
    assert!(
        !session.run_standing().lacks(pattern),
        "a built pattern is not a node the run leaves without a value"
    );
    let index = common::plate_index(&session);
    assert!(
        !drawn(&index).contains(&body),
        "the source a built pattern takes is intermediate: drawn {:?}",
        drawn(&index)
    );
}
