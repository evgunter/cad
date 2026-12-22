//! Reviewer rows for the product fault's "into the world" offer
//! (`viewer::recourse`), over documents a session's own doors make.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{Doc, Operand, ProfileProgram, RecipeNodeId, VarId};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use viewer::session::{DocSession, SessionOp};

const BOLT: [f64; 3] = [0.005, 0.005, 0.02];

fn cap(body: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![RoleSeg::Cap(end)],
    }
}

fn did(session: &mut DocSession, op: SessionOp) -> Option<RecipeNodeId> {
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    out.made
}

fn placed(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
    let op = common::place_named(session.committed_doc(), body, "bracket");
    did(session, op).expect("a copy")
}

fn add(session: &mut DocSession, node: RecipeNodeId) {
    did(session, SessionOp::AddToProduct { node, body: None });
}

fn rest_on(session: &mut DocSession, bolt: RecipeNodeId, copy: RecipeNodeId, on: RecipeNodeId) {
    common::commit_mate(
        session,
        SessionOp::AddMate {
            placement: copy,
            mate: Box::new(crate::fixture::rest(
                Operand::select(Operand::Node(bolt), vec![cap(bolt, CapEnd::Start)]),
                Operand::select(Operand::Node(on), vec![cap(bolt, CapEnd::End)]),
            )),
            values: Vec::new(),
        },
    );
}

fn bolts(tag: &str) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId, VarId) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived(tag, tol), tol);
    let bolt = common::xy_box_in(&mut session, BOLT);
    session.pump();
    let c1 = placed(&mut session, bolt);
    let c2 = placed(&mut session, bolt);
    let home = session.committed_doc().node_space(c2).expect("placed");
    (session, bolt, c1, c2, home)
}

fn findings(session: &DocSession) -> Vec<String> {
    let doc = session.committed_doc();
    let by = pncad::document::Speaker::of(doc);
    let Some(report) = session.checks() else {
        return vec!["nothing checked".to_owned()];
    };
    report
        .findings
        .iter()
        .map(|f| {
            let said = match f.subject {
                pncad::document::FindingSubject::Node(n) => {
                    viewer::tree::said(&pncad::document::sentence!(by.node(n)))
                }
                ref other => format!("{other:?}"),
            };
            let evidence = format!("{:?}", f.evidence);
            format!(
                "{said}: {}",
                evidence.split([' ', '{']).next().unwrap_or("")
            )
        })
        .collect()
}

/// The world copies the document holds, each with where it reads from.
fn world_places(doc: &Doc<ProfileProgram>) -> Vec<RecipeNodeId> {
    doc.placements()
        .into_iter()
        .filter(|&p| doc.node_space(p) == Some(VarId::WORLD))
        .collect()
}

/// Every offer the fault makes, pressed on its own: landed, the fault
/// gone, one undo back to the document, one redo forward again. The
/// labels, and the findings after each press.
fn pressed(session: &mut DocSession) -> Vec<(String, Vec<String>, usize)> {
    viewer::test_support::product_commits(session.current())
        .into_iter()
        .map(|viewer::recourse::Commit { label, op }| {
            let before = session.committed_doc().clone();
            let out = session.perform(op);
            assert!(
                out.refusal.is_none(),
                "{label} is refused: {:?}",
                out.refusal
            );
            session.pump();
            assert!(
                session.product_fault().is_none(),
                "{label} leaves the fault: {:?}",
                session.product_fault()
            );
            let after = session.committed_doc().clone();
            let found = findings(session);
            let count = world_places(&after).len();
            assert!(session.perform(SessionOp::Undo).refusal.is_none());
            session.pump();
            assert!(session.committed_doc().bit_eq(&before), "{label}: undo");
            assert!(session.perform(SessionOp::Redo).refusal.is_none());
            session.pump();
            assert!(session.committed_doc().bit_eq(&after), "{label}: redo");
            assert!(session.product_fault().is_none(), "{label}: redo's fault");
            assert!(session.perform(SessionOp::Undo).refusal.is_none());
            session.pump();
            (label, found, count)
        })
        .collect()
}

/// The doors' own way to a copy in the world with a copy of it beside it:
/// copy 2, mated in the bolt's space, added by its `unused` offer (a world
/// copy `w` of it); `w` taken out; copy 2's mate struck as its target is
/// set to the world; copy 2 added. The product reads copy 2, and `w`, a
/// copy of copy 2, stands unread in the world.
fn copied_then_moved_in(tag: &str) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    use viewer::recourse::Offer;
    let (mut session, bolt, c1, c2, home) = bolts(tag);
    rest_on(&mut session, bolt, c2, c1);
    let offers = viewer::test_support::finding_offers(session.current()).expect("checked");
    let op = offers
        .into_iter()
        .flatten()
        .find_map(|offer| match offer {
            Offer::Commit(commit) if commit.label.starts_with("Add a copy") => Some(commit.op),
            _ => None,
        })
        .expect("copy 2's unused offer");
    did(&mut session, op);
    let [w] = session.committed_doc().placements_of(c2)[..] else {
        panic!("one copy of copy 2")
    };
    did(&mut session, SessionOp::SetProduct { bodies: Vec::new() });
    let mut tool =
        viewer::placement::PlacementEditor::edit(session.committed_doc(), c2).expect("a placement");
    tool.set_target(viewer::session::PlaceTarget::space(VarId::WORLD));
    let (doc, ev) = session.landed_pair().expect("landed");
    tool.strike_reading(doc, ev, home);
    let op = tool
        .offer(doc, ev, session.tol(), |op| session.bundle_door(op))
        .expect("the struck change passes");
    did(&mut session, op);
    add(&mut session, c2);
    (session, c2, w)
}

/// **A stray whose own world copy is in the product too**: the product
/// reads copy 2 and a copy of copy 2, both in the world; copy 2 is then
/// moved into a space of its own.
///
/// Red if the one offer painted is refused (`InTheProduct`).
#[test]
fn a_stray_with_a_copy_of_it_in_the_product_is_answered() {
    let (mut session, c2, w) = copied_then_moved_in("r9788-copy-of-copy");
    let lift = common::placed_with(&mut session, w, &common::slides([0.0, 0.03, 0.0]));
    did(&mut session, lift);
    add(&mut session, w);
    assert_eq!(
        viewer::world::product_reads(session.committed_doc()).len(),
        2
    );
    did(&mut session, SessionOp::IntoOwnSpace { placement: c2 });
    pressed(&mut session);
}

/// **A stray the world already holds a copy of, outside the product**:
/// the press does not place a second copy where the first stands
/// (`ProductDoor::of`'s own rule for the same body).
#[test]
fn a_stray_with_a_world_copy_is_not_stacked_on_it() {
    let (mut session, c2, _) = copied_then_moved_in("r9788-stacked");
    did(&mut session, SessionOp::IntoOwnSpace { placement: c2 });
    let was = world_places(session.committed_doc()).len();
    let out = pressed(&mut session);
    let [(_, _, count)] = &out[..] else {
        panic!("one offer: {out:?}")
    };
    assert_eq!(
        *count, was,
        "the world copy standing there is read, not stacked on"
    );
}

/// **A single mated stray: the Checks report after the press is clear**,
/// the mated original and its partner both read.
#[test]
fn the_press_on_a_mated_stray_raises_no_new_finding() {
    let (mut session, bolt, c1, c2, home) = bolts("r9788-findings");
    add(&mut session, c2);
    common::into_space(&mut session, c2, home);
    session.pump();
    rest_on(&mut session, bolt, c2, c1);
    let out = pressed(&mut session);
    let [(_, after, _)] = &out[..] else {
        panic!("one offer: {out:?}")
    };
    assert!(after.is_empty(), "{after:?}");
}

/// **Two strays mated to each other**, both brought by one press.
#[test]
fn strays_mated_to_each_other_come_together() {
    let (mut session, bolt, c1, c2, home) = bolts("r9788-pair");
    let lift = common::placed_with(&mut session, c2, &common::slides([0.0, 0.0, 0.05]));
    did(&mut session, lift);
    add(&mut session, c1);
    add(&mut session, c2);
    common::into_space(&mut session, c1, home);
    session.pump();
    common::into_space(&mut session, c2, home);
    session.pump();
    rest_on(&mut session, bolt, c2, c1);
    let out = pressed(&mut session);
    assert_eq!(out.len(), 1, "{out:?}");
}

/// **A mated stray after a body in the world**: the plate-first order of
/// the lane's own mixed case, whose stray is the product's first read.
#[test]
fn a_mated_stray_read_after_a_world_body_is_answered() {
    let (mut session, bolt, c1, c2, home) = bolts("r9788-second");
    let plate = common::xy_box_in(&mut session, [0.04, 0.04, 0.005]);
    session.pump();
    add(&mut session, plate);
    add(&mut session, c2);
    common::into_space(&mut session, c2, home);
    session.pump();
    rest_on(&mut session, bolt, c2, c1);
    assert_eq!(pressed(&mut session).len(), 1, "one offer");
}

/// **Both halves of a split outside the world**: the label tells the
/// two bodies apart.
#[test]
fn a_splits_halves_are_told_apart_on_the_offer() {
    let (mut session, _, _, c2, _) = bolts("r9788-halves");
    add(&mut session, c2);
    let plane = common::cut_across(&session, c2, BOLT[2] / 2.0);
    let split = common::session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: c2.into(),
            plane,
        },
    );
    session.pump();
    did(
        &mut session,
        SessionOp::SetProduct {
            bodies: vec![
                Operand::Output {
                    node: split,
                    port: 0,
                },
                Operand::Output {
                    node: split,
                    port: 1,
                },
            ],
        },
    );
    did(&mut session, SessionOp::IntoOwnSpace { placement: c2 });
    let out = pressed(&mut session);
    let [(label, ..)] = &out[..] else {
        panic!("one offer: {out:?}")
    };
    let inner = label
        .trim_start_matches("Place copies of ")
        .trim_end_matches(" into the world");
    let (a, b) = inner.split_once(" and ").expect("two bodies");
    assert_ne!(a, b, "{label}");
}

/// **A product read through a named source**, its copy moved out.
#[test]
fn a_stray_read_through_a_source_is_answered() {
    let tol = Tol::witness();
    let (mut session, _, _, c2, _) = bolts("r9788-source");
    add(&mut session, c2);
    let (doc, _) = viewer::test_support::edited(
        session.committed_doc(),
        pncad::document::DocEdit::DeclareVar {
            name: pncad::document::VarName::from_static("shown"),
            def: pncad::document::VarDecl::Source(pncad::document::BodyRead::plain(Operand::Node(
                c2,
            ))),
        },
        tol,
    );
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    did(
        &mut session,
        SessionOp::SetProduct {
            bodies: vec![Operand::Name(pncad::document::VarName::from_static(
                "shown",
            ))],
        },
    );
    assert!(
        session.product_fault().is_none(),
        "{:?}",
        session.product_fault()
    );
    did(&mut session, SessionOp::IntoOwnSpace { placement: c2 });
    pressed(&mut session);
}

/// **The body a mate rests on moved out from under it**: copies 1 and 2
/// in the world and in the product, copy 2 resting on copy 1; copy 1 is
/// given a space of its own. The one offer painted leaves the document
/// landed.
///
/// Red if the press leaves the product with a fault: copy 2's mate reads
/// copy 1 in the space it went to, and copying copy 1 moves neither.
#[test]
fn a_stray_another_product_copy_rests_on_is_answered() {
    let (mut session, bolt, c1, c2, _) = bolts("r9788-rested-on");
    add(&mut session, c1);
    let lift = common::placed_with(&mut session, c2, &common::slides([0.0, 0.03, 0.0]));
    did(&mut session, lift);
    add(&mut session, c2);
    rest_on(&mut session, bolt, c2, c1);
    assert!(session.product_fault().is_none(), "the premise");
    did(&mut session, SessionOp::IntoOwnSpace { placement: c1 });
    pressed(&mut session);
}
