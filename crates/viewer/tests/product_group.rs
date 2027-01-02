//! **Bodies mated together in one space enter the product as one body**
//! (`viewer::group`, through `SessionOp::AddToProduct`), and the act
//! that answers a product reading bodies outside the world
//! (`SessionOp::ProductIntoWorld`), over documents a session's own doors
//! make.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{Doc, Operand, ProfileProgram, RecipeNodeId, VarId};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use viewer::nodes::{Settled, Waits};
use viewer::recourse::ProductAct;
use viewer::session::{DocSession, SessionOp};

const BOLT: [f64; 3] = [0.005, 0.005, 0.02];

fn cap(doc: &editor_core::ProfileDoc, body: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![editor_core::test_support::cap_role(
            doc,
            body,
            end,
            geom_core::Tol::witness(),
        )],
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
                Operand::select(
                    Operand::Node(bolt),
                    vec![cap(session.committed_doc(), bolt, CapEnd::Start)],
                ),
                Operand::select(
                    Operand::Node(on),
                    vec![cap(session.committed_doc(), bolt, CapEnd::End)],
                ),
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
    let Some(report) = session.checks() else {
        return vec!["nothing checked".to_owned()];
    };
    report
        .findings
        .iter()
        .map(|f| {
            let said = match f.subject {
                pncad::document::FindingSubject::Node(n) => viewer::nodes::name_of(doc, n),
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

/// The product door's control on the body `node` draws, tried.
fn act_on(
    session: &mut DocSession,
    node: RecipeNodeId,
    body: Option<u32>,
) -> Settled<Option<ProductAct>> {
    session.tried_out(|session| session.product_act(node, body))
}

/// Why `copy` has no space of its own to go to, tried.
fn leave_of(
    session: &mut DocSession,
    copy: RecipeNodeId,
) -> Settled<Option<std::borrow::Cow<'static, str>>> {
    session.tried_out(|session| session.own_space_held(copy))
}

/// Every offer the fault makes, pressed on its own: landed, the fault
/// gone, one undo back to the document, one redo forward again. The
/// labels, and the findings after each press.
fn pressed(session: &mut DocSession) -> Vec<(String, Vec<String>, usize)> {
    session
        .tried_out(|session| viewer::test_support::product_commits(session.whole_run()))
        .into_iter()
        .enumerate()
        .map(|(at, viewer::recourse::Commit { label, op, .. })| {
            let before = session.committed_doc().clone();
            let out = session.perform(op);
            assert!(
                out.refusal.is_none(),
                "{label} is refused: {:?}",
                out.refusal
            );
            session.pump();
            // What was tried goes as the first press lands.
            if at == 0 {
                common::assert_tried_before(session, &label);
            }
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

/// Copy 2 in the world and read by the product, and `w`, a copy of copy
/// 2, standing in the world unread.
fn copied_then_moved_in(tag: &str) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let (mut session, _, _, c2, _) = bolts(tag);
    common::into_space(&mut session, c2, VarId::WORLD);
    session.pump();
    add(&mut session, c2);
    let (doc, w) = common::inserted(
        session.committed_doc(),
        common::world_place(Operand::Node(c2)),
        Tol::witness(),
    );
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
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
    assert_eq!(pressed(&mut session).len(), 1);
}

/// **A stray the world already holds a copy of, outside the product**:
/// the press does not place a second copy where the first stands
/// (the product door's own rule for the same body).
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
/// the mixed case, whose stray is the product's first read in the other.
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
        .trim_start_matches("Bring ")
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
    assert_eq!(pressed(&mut session).len(), 1);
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
    assert_eq!(pressed(&mut session).len(), 1);
}

/// The `⊔` the one world placement of the product copies, and what it
/// lists: the premise that the product is one copy of one group.
fn group_of(session: &DocSession) -> (RecipeNodeId, RecipeNodeId, Vec<RecipeNodeId>) {
    let doc = session.committed_doc();
    let [copy] = viewer::world::product_reads(doc)[..] else {
        panic!("the product is one body")
    };
    let place = doc.operation_of(copy).expect("a placement");
    let read = doc
        .through_sources(doc.copied_read(place).expect("a copy"))
        .read;
    let list = doc.operation_of(read).expect("a node");
    let is_list = matches!(doc.node(list), Some(pncad::document::Node::Assemble { .. }));
    assert!(is_list, "the product copies a `⊔`");
    (place, list, common::nodes_listed(doc, list))
}

fn said(session: &DocSession, node: RecipeNodeId) -> String {
    viewer::nodes::name_of(session.committed_doc(), node)
}

/// The nodes of `before` are in `after` as they were.
fn untouched(before: &Doc<ProfileProgram>, after: &Doc<ProfileProgram>, but: &[RecipeNodeId]) {
    for id in before.ids() {
        assert!(
            but.contains(&id) || after.node(id) == before.node(id),
            "{id:?} was edited"
        );
    }
}

/// Undone once, the document is `before`; redone, it is as it was.
fn one_undo(session: &mut DocSession, before: &Doc<ProfileProgram>) {
    let after = session.committed_doc().clone();
    did(session, SessionOp::Undo);
    assert!(session.committed_doc().bit_eq(before), "one undo");
    did(session, SessionOp::Redo);
    assert!(session.committed_doc().bit_eq(&after), "and its redo");
}

/// **Two bodies mated outside the world are added by one press on
/// either**: their `⊔`, in their space, placed once into the world where
/// it stands; no member's node is touched, nothing is left unused, and
/// one undo takes it all back.
///
/// Red if the door copies the one body pressed, writes to a member, or
/// places the group anywhere but where it stands.
#[test]
fn a_mated_pair_is_added_as_one_body_by_one_press_on_either() {
    let (mut session, bolt, c1, c2, home) = bolts("group-pair");
    rest_on(&mut session, bolt, c2, c1);
    let before = session.committed_doc().clone();
    for pressed in [c1, c2] {
        let act = act_on(&mut session, pressed, None).answer.expect("a body");
        assert_eq!(act.held, None);
        for member in [c1, c2] {
            assert!(act.label.contains(&said(&session, member)), "{}", act.label);
        }
        add(&mut session, pressed);
        let doc = session.committed_doc();
        untouched(&before, doc, &[]);
        let (place, list, listed) = group_of(&session);
        assert_eq!(listed, [c1, c2]);
        assert_eq!(
            doc.node_space(list),
            Some(home),
            "the `⊔` is in their space"
        );
        assert_eq!(doc.node_space(place), Some(VarId::WORLD));
        assert_eq!(world_places(doc), [place]);
        assert!(
            common::solve(&session, doc, Tol::witness())
                .relative(place)
                .is_some_and(|at| at.is_identity_bits()),
            "by the identity"
        );
        assert!(session.product_fault().is_none());
        assert!(findings(&session).is_empty(), "{:?}", findings(&session));
        let again = session.perform(SessionOp::AddToProduct {
            node: pressed,
            body: None,
        });
        assert!(
            matches!(
                again.refusal,
                Some(viewer::session::Refusal::InTheProduct { .. })
            ),
            "{:?}",
            again.refusal
        );
        one_undo(&mut session, &before);
        did(&mut session, SessionOp::Undo);
    }
}

/// **A body mated on later joins the same `⊔` by another press, after a
/// save and a reopen**; until then the group is as it was.
///
/// Red if the press writes a second `⊔` or a second placement, or the
/// mate alone changes the product.
#[test]
fn a_body_mated_on_later_joins_the_same_group() {
    let (mut session, bolt, c1, c2, _) = bolts("group-later");
    rest_on(&mut session, bolt, c2, c1);
    add(&mut session, c1);
    let (place, list, _) = group_of(&session);
    let dir = common::tempdir("group-later");
    let path = dir.join("group.pncad");
    did(&mut session, SessionOp::Save(path.clone()));
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("elsewhere", tol), tol);
    did(&mut session, SessionOp::Open(path));
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
    let c3 = placed(&mut session, bolt);
    rest_on(&mut session, bolt, c3, c2);
    assert_eq!(group_of(&session).2, [c1, c2], "mating alone adds nothing");
    let before = session.committed_doc().clone();
    let act = act_on(&mut session, c1, None).answer.expect("a body");
    assert_eq!(
        act.label,
        format!(
            "Place {} into the world and add to the product",
            said(&session, c3)
        )
    );
    add(&mut session, c3);
    assert_eq!(group_of(&session), (place, list, vec![c1, c2, c3]));
    untouched(&before, session.committed_doc(), &[list]);
    assert!(session.product_fault().is_none());
    one_undo(&mut session, &before);
}

/// A plate in the product, and a bolt resting on it in the plate's space:
/// the session, the plate, its world placement, and the bolt's copy.
fn on_a_placed_plate(tag: &str) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let (mut session, plate, bolt) = plate_and_bolt(tag);
    add(&mut session, plate);
    let [place] = session.committed_doc().placements_of(plate)[..] else {
        panic!("one copy of the plate")
    };
    let copy = rested(&mut session, plate, bolt);
    (session, plate, place, copy)
}

pub(crate) fn plate_and_bolt(tag: &str) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived(tag, tol), tol);
    let plate = common::xy_box_in(&mut session, [0.04, 0.04, 0.005]);
    let bolt = common::xy_box_in(&mut session, BOLT);
    session.pump();
    (session, plate, bolt)
}

/// A copy of `bolt` rested on `plate`'s top in the plate's space.
pub(crate) fn rested(
    session: &mut DocSession,
    plate: RecipeNodeId,
    bolt: RecipeNodeId,
) -> RecipeNodeId {
    let copy = placed(session, bolt);
    rest_in(session, plate, bolt, copy);
    copy
}

/// `copy`, a copy of `bolt`, moved into `plate`'s space and rested there
/// on its top.
fn rest_in(session: &mut DocSession, plate: RecipeNodeId, bolt: RecipeNodeId, copy: RecipeNodeId) {
    let home = session.committed_doc().node_space(plate).expect("a body");
    if session.committed_doc().node_space(copy) != Some(home) {
        common::into_space(session, copy, home);
        session.pump();
    }
    common::commit_mate(
        session,
        SessionOp::AddMate {
            placement: copy,
            mate: Box::new(crate::fixture::rest(
                Operand::select(
                    Operand::Node(bolt),
                    vec![cap(session.committed_doc(), bolt, CapEnd::Start)],
                ),
                Operand::select(
                    Operand::Node(plate),
                    vec![cap(session.committed_doc(), plate, CapEnd::End)],
                ),
            )),
            values: Vec::new(),
        },
    );
    session.pump();
}

/// **A member the world holds a copy of keeps that placement**: it is
/// re-pointed onto the `⊔`, so the product reads the copy it read and
/// nothing is placed twice.
///
/// Red if a second placement stands on the first, or the product's read
/// moves.
#[test]
fn a_members_world_copy_becomes_the_groups() {
    let (mut session, plate, place, copy) = on_a_placed_plate("group-repoint");
    let before = session.committed_doc().clone();
    add(&mut session, copy);
    let (now, _, listed) = group_of(&session);
    assert_eq!(now, place, "the placement the plate had");
    assert_eq!(listed, [plate, copy]);
    assert_eq!(world_places(session.committed_doc()), [place]);
    untouched(&before, session.committed_doc(), &[place]);
    assert_eq!(
        session.committed_doc().node(place),
        before.node(place),
        "the source is redefined, not the placement"
    );
    assert!(session.product_fault().is_none());
    assert!(findings(&session).is_empty(), "{:?}", findings(&session));
    one_undo(&mut session, &before);
}

/// **A member is taken out of the group's list and the others stay**:
/// the bolt out leaves the plate where it was, a `⊔` of one behind the
/// same placement, so adding it back is the same press again; the last
/// out leaves the product empty.
///
/// Red if taking one out empties the product, moves what is left, or
/// adding it back writes a second group.
#[test]
fn a_member_is_taken_out_on_the_groups_list() {
    let (mut session, plate, place, copy) = on_a_placed_plate("group-out");
    add(&mut session, copy);
    let (_, list, _) = group_of(&session);
    let full = session.committed_doc().clone();
    let out = |node| SessionOp::TakeFromProduct { node, body: None };
    did(&mut session, out(copy));
    assert_eq!(group_of(&session), (place, list, vec![plate]));
    assert!(session.product_fault().is_none(), "a `⊔` of one is a body");
    untouched(&full, session.committed_doc(), &[list]);
    let again = session.perform(out(copy));
    assert!(
        matches!(
            again.refusal,
            Some(viewer::session::Refusal::NotInTheProduct { .. })
        ),
        "{:?}",
        again.refusal
    );
    let one = session.committed_doc().clone();
    add(&mut session, copy);
    assert_eq!(group_of(&session), (place, list, vec![plate, copy]));
    one_undo(&mut session, &one);
    did(&mut session, SessionOp::Undo);
    did(&mut session, out(plate));
    assert!(viewer::world::product_reads(session.committed_doc()).is_empty());
    assert_eq!(world_places(session.committed_doc()), [place]);
}

/// **Two members the world holds apart have no one press**: the act
/// refuses and names both placements, and its control is greyed with
/// that.
#[test]
fn members_the_world_holds_apart_are_not_added_together() {
    let (session, _, place, copy) = on_a_placed_plate("group-apart");
    let (doc, other) = common::inserted(
        session.committed_doc(),
        common::world_place(Operand::Node(copy)),
        Tol::witness(),
    );
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    let held = act_on(&mut session, copy, None)
        .answer
        .and_then(|act| act.held)
        .expect("held");
    for placement in [place, other] {
        assert!(held.contains(&said(&session, placement)), "{held}");
    }
    let before = session.committed_doc().clone();
    let out = session.perform(SessionOp::AddToProduct {
        node: copy,
        body: None,
    });
    assert!(
        matches!(
            out.refusal,
            Some(viewer::session::Refusal::GroupApart { .. })
        ),
        "{:?}",
        out.refusal
    );
    assert!(session.committed_doc().bit_eq(&before));
}

fn filleted(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
    let edge = pncad::select::all_edges(session.evaluation().expect("landed"), body)
        .into_iter()
        .next()
        .expect("an edge");
    did(
        session,
        SessionOp::AddFillet {
            target: body,
            radius: common::len(0.001),
            selection: vec![edge],
        },
    )
    .expect("a fillet")
}

/// **A member is the drawn body it has become**: the plate filleted
/// after the bolt was mated to it joins as the fillet.
///
/// Red if the `⊔` lists the plate the fillet took over.
#[test]
fn a_filleted_member_joins_as_the_fillet() {
    let (mut session, plate, bolt) = plate_and_bolt("group-fillet");
    let copy = rested(&mut session, plate, bolt);
    let fillet = filleted(&mut session, plate);
    add(&mut session, copy);
    let (_, _, listed) = group_of(&session);
    let mut want = [copy, fillet];
    want.sort();
    let mut got = listed;
    got.sort();
    assert_eq!(got, want);
    assert!(session.product_fault().is_none());
}

/// **A world copy of the plate as it was before its fillet is not
/// stacked on**: the act refuses, naming the re-point that comes first,
/// and after it the press lands on that placement.
#[test]
fn a_world_copy_of_the_member_before_its_fillet_is_repointed_first() {
    let (mut session, plate, place, copy) = on_a_placed_plate("group-before-fillet");
    let fillet = filleted(&mut session, plate);
    let out = session.perform(SessionOp::AddToProduct {
        node: copy,
        body: None,
    });
    assert!(
        matches!(&out.refusal, Some(viewer::session::Refusal::CopiesAnEarlierBody { copy, now })
            if copy.id() == place && now.id() == fillet),
        "{:?}",
        out.refusal
    );
    let offers = session.placement_offers(fillet).answer;
    let [repoint] = &offers[..] else {
        panic!("the fillet's own offer: {offers:?}")
    };
    did(&mut session, repoint.op.clone());
    add(&mut session, copy);
    assert_eq!(group_of(&session).0, place);
    assert_eq!(world_places(session.committed_doc()), [place]);
    assert!(session.product_fault().is_none());
}

/// **A mated copy repeated in a pattern joins as its whole family**,
/// spliced into the `⊔`.
#[test]
fn a_patterned_member_joins_whole() {
    let (mut session, plate, bolt) = plate_and_bolt("group-family");
    let copy = rested(&mut session, plate, bolt);
    let family = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: copy.into(),
            count: 2,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(0.01),
            },
        },
    );
    session.pump();
    add(&mut session, plate);
    let (_, list, listed) = group_of(&session);
    assert!(
        listed.contains(&plate) && listed.contains(&family) && listed.len() == 2,
        "{listed:?}"
    );
    let Some(pncad::document::Node::Assemble {
        members: pncad::document::Bodies::Spelled(entries),
    }) = session.committed_doc().node(list)
    else {
        panic!("a spelled list")
    };
    assert_eq!(entries.iter().filter(|e| e.is_splice()).count(), 1);
    assert!(
        session.product_fault().is_none(),
        "{:?}",
        session.product_fault()
    );
}

/// **A family a feature took one member of joins as what is drawn of
/// it, a click at a time**: the member split, the mate no longer says
/// which body it is on, so the door asked on the plate names them all
/// and offers no press; asked on the family, then on each half, it
/// brings that one, the family less the member cut.
///
/// Red if the member is listed twice, whole and as its halves, or the
/// members left are dropped.
#[test]
fn a_family_with_a_member_cut_joins_as_what_is_drawn() {
    let (mut session, plate, bolt) = plate_and_bolt("group-family-cut");
    let copy = rested(&mut session, plate, bolt);
    let family = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: copy.into(),
            count: 3,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(0.01),
            },
        },
    );
    session.pump();
    let viewer::session::ToolPlane::Read(plane) = common::cut_across(&session, plate, 0.01) else {
        panic!("a plane read")
    };
    let (doc, split) = common::inserted(
        session.committed_doc(),
        pncad::document::Node::Split {
            target: pncad::document::BodyRead::indexed(
                Operand::Node(family),
                vec![pncad::document::Formula::count(1)],
            ),
            tool: plane,
        },
        Tol::witness(),
    );
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    assert!(!session.run_standing().lacks(split), "the member is cut");
    let held = act_on(&mut session, plate, None)
        .answer
        .and_then(|act| act.held)
        .expect("no press says which body");
    for now in [family, split] {
        assert!(held.contains(&said(&session, now)), "{held}");
    }
    let act = act_on(&mut session, family, None).answer.expect("a press");
    let but = format!("{0} but {0}[1]", said(&session, family));
    assert!(
        act.label.contains(&but),
        "the member cut stays: {}",
        act.label
    );
    for (node, body) in [(family, None), (split, Some(0)), (split, Some(1))] {
        did(&mut session, SessionOp::AddToProduct { node, body });
    }
    let (_, _, mut listed) = group_of(&session);
    listed.sort();
    let mut want = vec![plate, family, family, split, split];
    want.sort();
    assert_eq!(listed, want);
    let again = session.perform(SessionOp::AddToProduct {
        node: plate,
        body: None,
    });
    assert!(
        matches!(
            again.refusal,
            Some(viewer::session::Refusal::InTheProduct { .. })
        ),
        "every member is listed: {:?}",
        again.refusal
    );
    assert!(
        session.product_fault().is_none(),
        "{:?}",
        session.product_fault()
    );
}

/// **Halves of a family a feature took one of join as what is drawn of
/// them**: each bolt split, and the upper half of one split again, a press
/// on each upper half left brings that one, and neither brings the third,
/// whose pieces stand for it.
///
/// Red if the half taken is listed whole with its own pieces drawn over it.
#[test]
fn halves_of_a_family_with_one_taken_join_as_what_is_drawn() {
    use viewer::world::{Covers, half_body};
    let (mut session, plate, bolt) = plate_and_bolt("group-halves-cut");
    let copy = rested(&mut session, plate, bolt);
    let family = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: copy.into(),
            count: 3,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(0.01),
            },
        },
    );
    session.pump();
    let plane = common::cut_across(&session, plate, 0.01);
    let viewer::session::ToolPlane::Read(tool) = plane.clone() else {
        panic!("a plane read")
    };
    let split = common::session_insert(
        &mut session,
        SessionOp::EachMember(viewer::session::EachMember::Split {
            target: family.into(),
            plane,
        }),
    );
    session.pump();
    let (doc, again) = common::inserted(
        session.committed_doc(),
        pncad::document::Node::Split {
            target: pncad::document::BodyRead::indexed(
                Operand::output(split, 0),
                vec![pncad::document::Formula::count(1)],
            ),
            tool,
        },
        Tol::witness(),
    );
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    assert!(!session.run_standing().lacks(again), "the half is cut");
    let left = [half_body(0, 0), half_body(2, 0)];
    for body in left {
        let body = Some(body);
        did(&mut session, SessionOp::AddToProduct { node: split, body });
    }
    let doc = session.committed_doc();
    let (_, list, _) = group_of(&session);
    let halves: Vec<Covers> = viewer::lists::entries(doc, list)
        .iter()
        .filter_map(|entry| viewer::lists::shows(doc, list, &entry.reads))
        .filter(|shown| shown.node == split)
        .map(|shown| shown.covers)
        .collect();
    assert_eq!(halves, left.map(|body| Covers::Only([body].into())));
}

/// **One bolt of a pattern united with the plate leaves the others mated
/// to it**: from either body, the press takes the others and the united
/// one.
///
/// Red if the mate is dropped for the whole pattern once one feature has
/// taken the plate and one bolt of it.
#[test]
fn a_family_with_a_member_united_stays_the_plates_group() {
    let (mut session, plate, bolt) = plate_and_bolt("group-family-united");
    let copy = rested(&mut session, plate, bolt);
    let family = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: copy.into(),
            count: 3,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(0.01),
            },
        },
    );
    session.pump();
    let united = common::session_insert(
        &mut session,
        SessionOp::AddBoolean {
            relates: Vec::new(),
            spec: viewer::session::BooleanSpec::Union(vec![
                pncad::document::BodyRead::plain(Operand::Node(plate)),
                pncad::document::BodyRead::indexed(
                    Operand::Node(family),
                    vec![pncad::document::Formula::count(1)],
                ),
            ]),
        },
    );
    session.pump();
    let drawn = |node| !session.run_standing().lacks(node);
    assert!(drawn(united) && drawn(family), "the premise");
    let made = session.committed_doc().clone();
    for clicked in [family, united] {
        let act = act_on(&mut session, clicked, None).answer.expect("a body");
        assert_eq!(act.held, None, "one press takes them all");
        did(
            &mut session,
            SessionOp::AddToProduct {
                node: clicked,
                body: None,
            },
        );
        let (_, _, mut listed) = group_of(&session);
        listed.sort();
        listed.dedup();
        let mut want = vec![family, united];
        want.sort();
        assert_eq!(listed, want, "from {clicked:?}");
        did(&mut session, SessionOp::Undo);
        assert!(session.committed_doc().bit_eq(&made), "one undo");
    }
}

/// A world copy of `bolt` resting on `on`, a face of the world's copy
/// `of`.
fn rested_in_the_world(
    session: &mut DocSession,
    bolt: RecipeNodeId,
    of: RecipeNodeId,
    on: StableName,
) -> RecipeNodeId {
    let copy = placed(session, bolt);
    common::into_space(session, copy, VarId::WORLD);
    session.pump();
    common::commit_mate(
        session,
        SessionOp::AddMate {
            placement: copy,
            mate: Box::new(crate::fixture::rest(
                Operand::select(
                    Operand::Node(bolt),
                    vec![cap(session.committed_doc(), bolt, CapEnd::Start)],
                ),
                Operand::select(Operand::Node(of), vec![on]),
            )),
            values: Vec::new(),
        },
    );
    session.pump();
    copy
}

/// **What rests on a member's world copy still rests on it once that
/// copy is the group's**: a world bolt mated to the plate's copy keeps
/// its mate and its place.
///
/// Red if re-pointing the copy leaves the mate naming a face the copy no
/// longer has.
#[test]
fn what_rests_on_a_members_world_copy_stays_when_it_becomes_the_groups() {
    let (mut session, plate, place, copy) = on_a_placed_plate("group-rested-on");
    let doc = session.committed_doc();
    let bolt = doc
        .operation_of(
            doc.through_sources(doc.copied_read(copy).expect("a copy"))
                .read,
        )
        .expect("the bolt");
    let top = cap(doc, plate, CapEnd::End);
    let resting = rested_in_the_world(&mut session, bolt, place, top);
    let stands = |session: &DocSession| {
        common::solve(session, session.committed_doc(), Tol::witness())
            .relative(resting)
            .expect("the resting bolt stands")
            .origin()
            .to_array()
    };
    let stood = stands(&session);
    add(&mut session, copy);
    assert_eq!(group_of(&session).0, place);
    assert!(!session.run_standing().lacks(resting), "the mate holds");
    assert_eq!(stands(&session), stood);
}

/// **A member a pick names a piece of is not taken out**: a world bolt
/// rests on the group's piece of the plated bolt, so that bolt stays and
/// the plate, which nothing picks, still comes out.
///
/// Red if the take-out strands the pick, or refuses every member.
#[test]
fn a_member_a_pick_names_a_piece_of_is_not_taken_out() {
    let (mut session, plate, place, copy) = on_a_placed_plate("group-piece-read");
    add(&mut session, copy);
    let (_, list, _) = group_of(&session);
    let doc = session.committed_doc();
    let bolt = doc
        .operation_of(
            doc.through_sources(doc.copied_read(copy).expect("a copy"))
                .read,
        )
        .expect("the bolt");
    let piece = StableName {
        kind: EntityKind::Face,
        node: list,
        path: vec![RoleSeg::From {
            read: doc.output(copy, 0).expect("a body"),
            of: editor_core::NameRef::new(cap(doc, bolt, CapEnd::End)),
        }],
    };
    rested_in_the_world(&mut session, bolt, place, piece);
    assert!(session.product_fault().is_none());
    let out = |node| SessionOp::TakeFromProduct { node, body: None };
    let refused = session.perform(out(copy)).refusal;
    assert!(
        matches!(refused, Some(viewer::session::Refusal::PieceRead { .. })),
        "{refused:?}"
    );
    did(&mut session, out(plate));
    assert_eq!(group_of(&session).2, [copy]);
}

/// **A member is taken out though a pick names a piece of a part's
/// `⊔`**, which has the ids of this document's: the part began as this
/// document, and a world bolt rests on its copy's piece.
///
/// Red if the pick is taken for one of the group's own piece.
#[test]
fn a_member_is_taken_out_though_a_pick_names_a_piece_of_a_copys_union() {
    let (mut session, _, _, copy) = on_a_placed_plate("group-as-a-part");
    add(&mut session, copy);
    let tol = Tol::witness();
    let dir = common::tempdir("group-as-a-part");
    let doc = session.committed_doc().clone();
    let id = pncad::document::DocumentId::derive("group-as-a-part-part");
    let text = pncad::document::save(&doc.clone().under_identity(id), tol).expect("it saves");
    std::fs::write(dir.join("part.pncad"), text).expect("the part is written");
    let mut session = DocSession::inline(doc, tol);
    did(&mut session, SessionOp::Save(dir.join("host.pncad")));
    let instance = common::instance_in(&mut session, id);
    common::into_space(&mut session, instance, VarId::WORLD);
    session.pump();
    let (_, list, _) = group_of(&session);
    let doc = session.committed_doc();
    let bolt = doc
        .operation_of(
            doc.through_sources(doc.copied_read(copy).expect("a copy"))
                .read,
        )
        .expect("the bolt");
    let piece = StableName {
        kind: EntityKind::Face,
        node: list,
        path: vec![RoleSeg::From {
            read: doc.output(copy, 0).expect("a body"),
            of: editor_core::NameRef::new(cap(doc, bolt, CapEnd::End)),
        }],
    };
    let piece = crate::fixture::marked(instance, piece);
    rested_in_the_world(&mut session, bolt, instance, piece);
    did(
        &mut session,
        SessionOp::TakeFromProduct {
            node: copy,
            body: None,
        },
    );
    std::fs::remove_dir_all(&dir).expect("the fixture directory is removable");
}

/// **A member is taken out though a pick names a piece of it through
/// another `⊔`**: that one goes on listing it, so the pick keeps its
/// piece.
///
/// Red if any pick of the member in the document holds it.
#[test]
fn a_member_picked_through_another_list_is_taken_out() {
    let (mut session, plate, _, copy) = on_a_placed_plate("group-piece-elsewhere");
    add(&mut session, copy);
    let (place, list, _) = group_of(&session);
    let bolt = {
        let doc = session.committed_doc();
        doc.operation_of(
            doc.through_sources(doc.copied_read(copy).expect("a copy"))
                .read,
        )
        .expect("the bolt")
    };
    let tol = Tol::witness();
    let (doc, other) = common::inserted(
        session.committed_doc(),
        pncad::document::Node::Assemble {
            members: pncad::document::Bodies::spelled(vec![pncad::document::BodyRead::plain(
                Operand::Node(copy),
            )]),
        },
        tol,
    );
    let (doc, shown) = common::inserted(&doc, common::world_place(Operand::Node(other)), tol);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let piece = StableName {
        kind: EntityKind::Face,
        node: other,
        path: vec![RoleSeg::From {
            read: session.committed_doc().output(copy, 0).expect("a body"),
            of: editor_core::NameRef::new(cap(session.committed_doc(), bolt, CapEnd::End)),
        }],
    };
    let rests = rested_in_the_world(&mut session, bolt, shown, piece);
    let before = viewer::world::product_reads(session.committed_doc());
    did(
        &mut session,
        SessionOp::TakeFromProduct {
            node: copy,
            body: None,
        },
    );
    let now = viewer::world::product_reads(session.committed_doc());
    assert_eq!(now, before, "behind the same copy");
    assert_eq!(group_of(&session), (place, list, vec![plate]));
    assert!(!session.run_standing().lacks(rests), "it rests as it did");
}

/// **A part instance is a member like any copy**: a post mated onto a
/// shelf, both inserted from files, joins with it.
///
/// Red if membership reads placements of drawn bodies alone.
#[test]
fn part_instances_mated_together_join_as_one_body() {
    use common::asm;
    let tol = Tol::witness();
    let bench = asm::bench("group-parts", tol);
    let mut session = DocSession::inline(Doc::empty_derived("group-parts-asm", tol), tol);
    did(
        &mut session,
        SessionOp::Save(bench.dir.join("group-parts-asm.pncad")),
    );
    let post = common::instance_in(&mut session, bench.post.id);
    let shelf = common::instance_in(&mut session, bench.shelf.id);
    let seat = asm::seat_op_under(
        &bench,
        post,
        shelf,
        asm::seat_values_at(asm::SHELF_LENGTH / 2.0, [0.0; 3]),
    );
    let seated = common::perform_in_one_change(&mut session, seat);
    assert!(seated.refusal.is_none(), "{:?}", seated.refusal);
    session.pump();
    let before = session.committed_doc().clone();
    add(&mut session, shelf);
    let (_, _, mut listed) = group_of(&session);
    listed.sort();
    let mut want = vec![post, shelf];
    want.sort();
    assert_eq!(listed, want);
    untouched(&before, session.committed_doc(), &[]);
    assert!(session.product_fault().is_none());
}

fn distance(session: &mut DocSession, node: RecipeNodeId, value: f64) {
    let out = session.perform(SessionOp::SetSlot {
        node,
        slot: pncad::document::SlotId::Distance,
        value: viewer::props::SlotValue::of(pncad::document::Dimension::Length, value)
            .expect("finite"),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
}

/// **An answer read off a run is asked again when the next one lands**:
/// a body that fails and is repaired is addable, and its world copy free
/// to leave, as soon as the repair is evaluated, though both were asked
/// in the frame between. In that frame each draws its last answer, which
/// no press acts on.
///
/// Red if an answer is kept under the document alone.
#[test]
fn a_repaired_bodys_doors_open_when_the_repair_lands() {
    let (mut session, plate, bolt) = plate_and_bolt("group-repaired");
    let copy = placed(&mut session, bolt);
    for body in [plate, bolt] {
        distance(&mut session, body, 0.0);
        session.pump();
    }
    let failed = act_on(&mut session, plate, None);
    let why = failed.answer.clone().and_then(|act| act.held);
    assert!(
        failed.waits.is_none() && why.is_some(),
        "premise: {failed:?}"
    );
    for body in [plate, bolt] {
        distance(&mut session, body, 0.004);
        let between = session.product_act(plate, None);
        assert_eq!(between.waits, Some(Waits::Run));
        assert_eq!(between.answer, failed.answer, "nothing jumps");
    }
    // First asked before the landing: there is no last answer to draw.
    let first = session.own_space_held(copy);
    assert_eq!(first.waits, Some(Waits::Run));
    session.pump();
    assert_eq!(
        session.product_act(plate, None).waits,
        Some(Waits::Trial),
        "and it is tried off the frame"
    );
    let act = act_on(&mut session, plate, None);
    assert_eq!(act.waits, None);
    assert_eq!(act.answer.expect("a body").held, None);
    let leave = leave_of(&mut session, copy);
    assert_eq!(leave.waits, None);
    assert_eq!(leave.answer, None);
}

/// The product's door pressed on `node`, and undone: its label before the
/// press, and what the group's one list held after it.
fn pressed_again(session: &mut DocSession, node: RecipeNodeId) -> (String, Vec<RecipeNodeId>) {
    let act = act_on(session, node, None).answer.expect("a body");
    assert_eq!(act.held, None);
    let before = session.committed_doc().clone();
    let (place, list, _) = group_of(session);
    add(session, node);
    let (still, same, listed) = group_of(session);
    assert_eq!((still, same), (place, list), "the group is the one it was");
    untouched(&before, session.committed_doc(), &[list]);
    assert!(session.product_fault().is_none());
    one_undo(session, &before);
    did(session, SessionOp::Undo);
    (act.label, listed)
}

/// Another copy of `body`, its source the one its other placements read,
/// added to the product.
pub(crate) fn another_in_product(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
    let place = placed(session, body);
    add(session, place);
    place
}

/// What `place` copies.
fn copies(session: &DocSession, place: RecipeNodeId) -> RecipeNodeId {
    let doc = session.committed_doc();
    let read = doc.copied_read(place).expect("a copy");
    doc.operation_of(doc.through_sources(read).read)
        .expect("a body")
}

/// **A press moves the one placement its label names.** The plate stands
/// twice in the product, both copies reading one source, and a bolt is
/// mated to it: asked on the bolt the door names both copies and offers
/// no press; asked on one copy it turns that one into the group, and the
/// other stays a plate.
///
/// Red if the other placement follows, or the door picks a copy itself.
#[test]
fn the_group_stands_in_place_of_the_copy_clicked_alone() {
    let (mut session, plate, bolt) = plate_and_bolt("group-two-copies");
    let places = ["left plate", "right plate"].map(|label| {
        let place = another_in_product(&mut session, plate);
        did(
            &mut session,
            SessionOp::SetLabel {
                node: place,
                label: Some(pncad::document::Label::new(label).expect("a label")),
            },
        );
        place
    });
    let sources = places.map(|at| session.committed_doc().copied_read(at));
    assert_eq!(sources[0], sources[1], "premise: one source");
    let bolt = rested(&mut session, plate, bolt);

    let asked = act_on(&mut session, bolt, None).answer.expect("a body");
    let held = asked.held.expect("no press says which copy");
    for place in places {
        assert!(held.contains(&said(&session, place)), "{held}");
    }

    for (clicked, other) in [(places[0], places[1]), (places[1], places[0])] {
        let act = act_on(&mut session, clicked, None).answer.expect("a body");
        assert_eq!(act.held, None);
        assert!(act.joins);
        assert!(
            act.label.contains(&said(&session, clicked)),
            "names the placement: {}",
            act.label
        );
        assert!(!act.label.contains(&said(&session, other)), "{}", act.label);
        let before = session.committed_doc().clone();
        add(&mut session, clicked);
        assert!(session.product_fault().is_none());
        assert_eq!(copies(&session, other), plate, "the other copy is a plate");
        let list = copies(&session, clicked);
        assert!(
            matches!(
                session.committed_doc().node(list),
                Some(pncad::document::Node::Assemble { .. })
            ),
            "the one clicked is the group"
        );
        let doc = session.committed_doc();
        assert!(
            viewer::group::bodies_of(doc, doc.output(clicked, 0).expect("a copy"))
                .contains(&doc.output(bolt, 0).expect("the bolt's body")),
            "the bolt arrives in it"
        );
        untouched(&before, session.committed_doc(), &[clicked]);
        one_undo(&mut session, &before);
        did(&mut session, SessionOp::Undo);
    }
}

/// **A second copy of the plate, mated onto the plate**, joins it: the
/// copy goes on reading the plate, and the world's copy the group.
///
/// Red if the copy's own source is re-pointed onto the `⊔` it is in, a
/// cycle.
#[test]
fn a_second_copy_of_a_body_mated_onto_it_joins_it() {
    let (mut session, plate, _) = plate_and_bolt("group-second-copy");
    let place = another_in_product(&mut session, plate);
    let second = placed(&mut session, plate);
    let doc = session.committed_doc();
    assert_eq!(
        doc.copied_read(place),
        doc.copied_read(second),
        "premise: one source"
    );
    rest_in(&mut session, plate, plate, second);
    let act = act_on(&mut session, second, None).answer.expect("a body");
    assert_eq!(act.held, None);
    add(&mut session, second);
    assert_eq!(group_of(&session).2, [plate, second]);
    assert_eq!(group_of(&session).0, place);
    assert_eq!(copies(&session, second), plate);
    assert!(session.product_fault().is_none());
}

/// **A mate reaches one drawn body.** Two fillets of one plate are two
/// versions of it, and nothing mates them to each other: asked on the
/// bolt rested on the plate, the door names both and offers no press;
/// asked on one fillet it brings that fillet and the bolt.
///
/// Red if the two fillets are offered as mated bodies.
#[test]
fn two_versions_of_a_mated_body_are_not_added_together() {
    let (mut session, plate, bolt) = plate_and_bolt("group-versions");
    let alone = filleted(&mut session, plate);
    let edge = pncad::select::all_edges(session.evaluation().expect("landed"), plate)
        .into_iter()
        .nth(1)
        .expect("an edge");
    let other = common::session_insert(
        &mut session,
        SessionOp::AddFillet {
            target: plate,
            radius: common::len(0.001),
            selection: vec![edge],
        },
    );
    session.pump();
    let act = act_on(&mut session, alone, None).answer.expect("a body");
    assert_eq!(act.held, None);
    assert_eq!(
        act.label,
        format!(
            "Place {} into the world and add to the product",
            said(&session, alone)
        ),
        "nothing is mated to it"
    );
    let bolt = rested(&mut session, plate, bolt);
    let held = act_on(&mut session, bolt, None)
        .answer
        .and_then(|act| act.held)
        .expect("no press says which version");
    for version in [alone, other] {
        assert!(held.contains(&said(&session, version)), "{held}");
    }
    let before = session.committed_doc().clone();
    for version in [alone, other] {
        let act = act_on(&mut session, version, None).answer.expect("a body");
        assert_eq!(act.held, None);
        add(&mut session, version);
        let mut listed = group_of(&session).2;
        listed.sort();
        let mut want = vec![bolt, version];
        want.sort();
        assert_eq!(listed, want);
        // The group's own list says which from then on.
        let again = act_on(&mut session, bolt, None).answer.expect("a body");
        assert!(!again.joins, "{again:?}");
        one_undo(&mut session, &before);
        did(&mut session, SessionOp::Undo);
    }
}

/// **The version clicked takes the place of the version listed.** Two
/// fillets of one plate, one in the product with the bolt: the button on
/// the other says which it replaces, and the press writes that entry and
/// nothing else.
///
/// Red if both are listed, one over the other.
#[test]
fn a_press_on_another_version_replaces_the_one_listed() {
    let (mut session, plate, bolt) = plate_and_bolt("group-another-version");
    let one = filleted(&mut session, plate);
    let other = filleted(&mut session, plate);
    let bolt = rested(&mut session, plate, bolt);
    add(&mut session, one);
    let (place, list, was) = group_of(&session);
    let before = session.committed_doc().clone();
    let act = act_on(&mut session, other, None).answer.expect("a body");
    assert_eq!(act.held, None);
    assert_eq!(
        act.label,
        format!(
            "Place {other} into the world and replace {} with {other} in the product",
            said(&session, one),
            other = said(&session, other)
        )
    );
    add(&mut session, other);
    let want: Vec<RecipeNodeId> = was
        .into_iter()
        .map(|at| if at == one { other } else { at })
        .collect();
    assert_eq!(group_of(&session), (place, list, want.clone()));
    assert!(want.contains(&bolt) && session.product_fault().is_none());
    untouched(&before, session.committed_doc(), &[list]);
    one_undo(&mut session, &before);
}

/// **A member patterned after the press is its family**, one entry in
/// its place: taken out, it leaves the others where they stand, and
/// added again it is back in the same list.
///
/// Red if a `⊔` is written inside the group's: the take-out then empties
/// the product, and the next press finds the group in two places.
#[test]
fn a_member_patterned_after_the_press_is_one_entry_of_the_list() {
    let (mut session, plate, bolt) = plate_and_bolt("group-pattern-after");
    let copy = rested(&mut session, plate, bolt);
    add(&mut session, copy);
    let (place, list, _) = group_of(&session);
    let family = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: copy.into(),
            count: 2,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(0.01),
            },
        },
    );
    session.pump();
    assert_eq!(group_of(&session), (place, list, vec![plate, family]));
    assert!(session.product_fault().is_none());
    did(
        &mut session,
        SessionOp::TakeFromProduct {
            node: family,
            body: None,
        },
    );
    assert_eq!(group_of(&session), (place, list, vec![plate]));
    let act = act_on(&mut session, family, None).answer.expect("a body");
    assert_eq!(act.held, None);
    add(&mut session, family);
    assert_eq!(group_of(&session), (place, list, vec![plate, family]));
    assert!(session.product_fault().is_none());
}

/// **What names a piece of an entry keeps naming it when the entry
/// before it becomes several**: the plate, listed first, split and then
/// patterned, a face of the group's bolt stays the same name, selected
/// and under a pointer, and a bolt mated onto that face stays where it
/// stands.
///
/// Red if an entry is known by its place in the list.
#[test]
fn a_name_on_a_later_entry_survives_one_that_becomes_several() {
    for made in ["split", "pattern"] {
        let (mut session, plate, bolt) = plate_and_bolt(&format!("group-later-{made}"));
        let copy = rested(&mut session, plate, bolt);
        add(&mut session, copy);
        let (place, list, listed) = group_of(&session);
        assert_eq!(listed, [plate, copy], "premise: the plate is first");
        let at_its_side = common::along_x(1.0, 0.0025, 0.015);
        let index = common::plate_index(&session);
        let top = common::displayed_face_at(&session, &index, &common::down_at(0.0025, 0.0025));
        let picked = common::displayed_face_at(&session, &index, &at_its_side);
        for face in [&top, &picked] {
            assert_eq!(face.node, place, "premise: a face of the group's copy");
        }
        let resting = rested_in_the_world(&mut session, bolt, place, top.name);
        let stands = |session: &DocSession| {
            common::solve(session, session.committed_doc(), Tol::witness())
                .relative(resting)
                .expect("the resting bolt stands")
                .origin()
                .to_array()
        };
        let stood = stands(&session);
        did(
            &mut session,
            SessionOp::Select(viewer::session::Selection::Face(picked.clone())),
        );
        let op = if made == "split" {
            SessionOp::AddSplit {
                target: plate.into(),
                plane: common::cut_across(&session, plate, 0.01),
            }
        } else {
            SessionOp::AddPattern {
                input: plate.into(),
                count: 2,
                rule: viewer::session::PatternRuleSpec::Linear {
                    direction: viewer::session::PatternDirection::Axis(
                        pncad::document::TargetAxis::X,
                    ),
                    spacing: common::len(0.06),
                },
            }
        };
        did(&mut session, op);
        let (at, to, now) = group_of(&session);
        assert_eq!((at, to), (place, list));
        assert_ne!(now, listed, "premise: the first entry is another");
        assert_eq!(now.last(), Some(&copy));
        assert!(!session.run_standing().lacks(resting), "{made}: the mate");
        assert_eq!(stands(&session), stood, "{made}: where it stands");
        // The face is picked where it was by the name it had.
        let index = common::plate_index(&session);
        let again = common::displayed_face_at(&session, &index, &at_its_side);
        assert_eq!(again, picked, "{made}: the name");
        did(
            &mut session,
            SessionOp::Select(viewer::session::Selection::Face(picked.clone())),
        );
        assert_eq!(
            *session.selection(),
            viewer::session::Selection::Face(picked)
        );
    }
}

/// **A body split before the press comes in a half at a time, into one
/// group**: the first click on a half adds it and the bolt mated to the
/// plate, the second joins that group.
///
/// Red if the second half makes a group or a placement of its own.
#[test]
fn the_halves_of_a_split_mated_body_make_one_group() {
    let (mut session, plate, bolt) = plate_and_bolt("group-half-by-half");
    let copy = rested(&mut session, plate, bolt);
    let plane = common::cut_across(&session, plate, 0.01);
    let split = common::session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: plate.into(),
            plane,
        },
    );
    session.pump();
    let half =
        |session: &mut DocSession, body| act_on(session, split, Some(body)).answer.expect("a body");
    let first = half(&mut session, 0);
    assert_eq!((first.held, first.joins), (None, false));
    did(
        &mut session,
        SessionOp::AddToProduct {
            node: split,
            body: Some(0),
        },
    );
    let (place, list, mut listed) = group_of(&session);
    listed.sort();
    let mut want = vec![copy, split];
    want.sort();
    assert_eq!(listed, want);
    let second = half(&mut session, 1);
    assert_eq!((second.held, second.joins), (None, true));
    did(
        &mut session,
        SessionOp::AddToProduct {
            node: split,
            body: Some(1),
        },
    );
    let (at, to, mut listed) = group_of(&session);
    listed.sort();
    want.push(split);
    want.sort();
    assert_eq!((at, to, listed), (place, list, want), "one group, once");
    assert!(session.product_fault().is_none());
}

/// **A press on a group the world holds twice says both**: its two
/// placements copy one list, so a bolt mated to it since joins it in
/// each, a take-out takes it from each, and either label names the two.
///
/// Red if a label is silent about a placement the press changes.
#[test]
fn joining_a_group_placed_twice_names_both_placements() {
    let (mut session, plate, bolt) = plate_and_bolt("group-placed-twice");
    let copy = rested(&mut session, plate, bolt);
    add(&mut session, copy);
    let (first, list, _) = group_of(&session);
    let op = common::place_named(session.committed_doc(), list, "second");
    let second = did(&mut session, op).expect("a copy");
    let lift = common::placed_with(&mut session, second, &common::slides([0.0, 0.1, 0.0]));
    did(&mut session, lift);
    add(&mut session, second);
    for (node, label) in [(first, "left pair"), (second, "right pair")] {
        did(
            &mut session,
            SessionOp::SetLabel {
                node,
                label: Some(pncad::document::Label::new(label).expect("a label")),
            },
        );
    }
    let both = format!(
        ", in {} and {}",
        said(&session, first),
        said(&session, second)
    );
    let washer = rested(&mut session, plate, bolt);
    let act = act_on(&mut session, washer, None).answer.expect("a body");
    assert_eq!(act.held, None);
    assert!(act.joins);
    assert_eq!(
        act.label,
        format!(
            "Place {} into the world and add to the product{both}",
            said(&session, washer)
        )
    );
    add(&mut session, washer);
    let doc = session.committed_doc();
    assert_eq!(copies(&session, first), list);
    assert_eq!(copies(&session, second), list);
    let products: Vec<_> = viewer::world::product_reads(doc)
        .into_iter()
        .map(|read| doc.operation_of(read).expect("a placement"))
        .collect();
    assert_eq!(products, [first, second]);
    let Some(pncad::document::Node::Assemble { members }) = doc.node(list) else {
        panic!("the list stays")
    };
    assert_eq!(members.seated().len(), 3);
    let washer_read = doc.output(washer, 0).expect("a body");
    assert_eq!(
        viewer::group::take_out_label(doc, washer_read, None),
        format!("Take {} out of the product{both}", said(&session, washer))
    );
    assert!(session.product_fault().is_none());
}

/// **A `⊔` a document already holds inside the group's is read
/// through**: what it lists is in the product, one body of it is taken
/// out alone, and pressing again puts that body back in the one group.
///
/// Red if the inner list is taken for a body of its own, or for a second
/// place the world holds the group.
#[test]
fn a_list_inside_the_groups_list_is_read_through() {
    let (mut session, plate, bolt) = plate_and_bolt("group-nested");
    let copy = rested(&mut session, plate, bolt);
    add(&mut session, copy);
    let (place, list, _) = group_of(&session);
    let tol = Tol::witness();
    let plain = |node| pncad::document::BodyRead::plain(Operand::Node(node));
    let (doc, inner) = viewer::test_support::inserted(
        session.committed_doc(),
        pncad::document::Node::Assemble {
            members: pncad::document::Bodies::spelled(vec![plain(copy)]),
        },
        tol,
    );
    let (doc, _) = common::edited(
        &doc,
        pncad::document::DocEdit::SetMembers {
            node: list,
            members: pncad::document::Bodies::spelled(vec![plain(plate), plain(inner)]),
        },
        tol,
    );
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    assert_eq!(group_of(&session), (place, list, vec![plate, inner]));
    for body in [plate, copy] {
        let act = act_on(&mut session, body, None).answer.expect("a body");
        assert!(act.held.is_some(), "it is in the product: {act:?}");
    }
    did(
        &mut session,
        SessionOp::TakeFromProduct {
            node: copy,
            body: None,
        },
    );
    assert!(session.product_fault().is_none());
    let act = act_on(&mut session, copy, None).answer.expect("a body");
    assert_eq!(act.held, None);
    add(&mut session, copy);
    let (at, to, mut listed) = group_of(&session);
    listed.sort();
    assert_eq!((at, to, listed), (place, list, vec![plate, copy]));
    assert!(session.product_fault().is_none());
}

/// **A member split after the press is its two halves**, listed in its
/// place: every body is in the product already, so the door has nothing
/// to bring and says so.
///
/// Red if a `⊔` is written inside the group's, or the door reads the
/// halves as bodies the group does not hold.
#[test]
fn a_member_split_after_the_press_is_in_the_product_already() {
    let (mut session, plate, bolt) = plate_and_bolt("group-split-after");
    let copy = rested(&mut session, plate, bolt);
    add(&mut session, copy);
    let (place, list, _) = group_of(&session);
    let plane = common::cut_across(&session, plate, 0.01);
    let split = common::session_insert(
        &mut session,
        SessionOp::AddSplit {
            target: plate.into(),
            plane,
        },
    );
    session.pump();
    assert!(session.product_fault().is_none());
    assert_eq!(group_of(&session), (place, list, vec![split, split, copy]));
    for (node, body) in [(copy, None), (split, Some(0)), (split, Some(1))] {
        let out = session.perform(SessionOp::AddToProduct { node, body });
        assert!(
            matches!(
                out.refusal,
                Some(viewer::session::Refusal::InTheProduct { .. })
            ),
            "{:?}",
            out.refusal
        );
    }
    let half = |body| SessionOp::TakeFromProduct {
        node: split,
        body: Some(body),
    };
    did(&mut session, half(0));
    did(&mut session, half(1));
    assert_eq!(group_of(&session), (place, list, vec![copy]));
    assert!(session.product_fault().is_none());
}

/// **A member that a feature has taken since the press is the same
/// member**: repaired, the feature's result takes its entry in place,
/// and the control says which replaces which. For a fillet, a chamfer, a
/// boolean and a pattern.
///
/// Red if the `⊔` lists the plate beside what was made from it.
#[test]
fn a_member_that_became_another_is_replaced_in_place() {
    use pncad::document::{BodyRead, Dimension, SlotId, TargetAxis};
    use viewer::session::{BooleanSpec, PatternDirection, PatternRuleSpec};
    for made in ["fillet", "chamfer", "boolean", "pattern"] {
        let (mut session, plate, bolt) = plate_and_bolt(&format!("group-became-{made}"));
        let copy = rested(&mut session, plate, bolt);
        let edge = pncad::select::all_edges(session.evaluation().expect("landed"), plate)
            .into_iter()
            .next()
            .expect("an edge");
        // The feature, and the value that repairs it where it is made
        // failing.
        let (op, repaired) = match made {
            "fillet" => (
                SessionOp::AddFillet {
                    target: plate,
                    radius: common::len(1.0),
                    selection: vec![edge],
                },
                Some((None, SlotId::Radius, 0.001)),
            ),
            "chamfer" => (
                SessionOp::AddChamfer {
                    target: plate,
                    distance: common::len(1.0),
                    selection: vec![edge],
                },
                Some((None, SlotId::ChamferDistance, 0.001)),
            ),
            "boolean" => {
                let tool = common::xy_box_in(&mut session, [0.01, 0.01, 0.003]);
                distance(&mut session, tool, 0.0);
                session.pump();
                (
                    common::named(
                        &session,
                        BooleanSpec::Subtract {
                            from: BodyRead::plain(Operand::Node(plate)),
                            tool: vec![BodyRead::plain(Operand::Node(tool))],
                        },
                    ),
                    Some((Some(tool), SlotId::Distance, 0.003)),
                )
            }
            _ => (
                SessionOp::AddPattern {
                    input: plate.into(),
                    count: 2,
                    rule: PatternRuleSpec::Linear {
                        direction: PatternDirection::Axis(TargetAxis::X),
                        spacing: common::len(0.06),
                    },
                },
                None,
            ),
        };
        let result = did(&mut session, op).expect("made");
        session.pump();
        assert_eq!(
            session.run_standing().lacks(result),
            repaired.is_some(),
            "premise: {made}"
        );
        add(&mut session, copy);
        if let Some((at, slot, value)) = repaired {
            assert_eq!(group_of(&session).2, [plate, copy], "{made}");
            let out = session.perform(SessionOp::SetSlot {
                node: at.unwrap_or(result),
                slot,
                value: viewer::props::SlotValue::of(Dimension::Length, value).expect("finite"),
            });
            assert!(out.refusal.is_none(), "{made}: {:?}", out.refusal);
        } else {
            // A pattern has a value wherever its body does, so the list
            // that reads the body beside it is written by hand.
            let list = group_of(&session).1;
            let (doc, _) = common::edited(
                session.committed_doc(),
                pncad::document::DocEdit::SetMembers {
                    node: list,
                    members: pncad::document::Bodies::spelled(vec![
                        BodyRead::plain(Operand::Node(plate)),
                        BodyRead::plain(Operand::Node(copy)),
                    ]),
                },
                Tol::witness(),
            );
            session = common::inline_without_door(doc, Tol::witness());
        }
        session.pump();
        assert!(
            !session.run_standing().lacks(result),
            "premise: {made} is repaired"
        );
        for pressed in [plate, copy, result] {
            let (label, listed) = pressed_again(&mut session, pressed);
            assert_eq!(listed, [result, copy], "{made}, in place");
            assert_eq!(
                label,
                format!(
                    "Place {now} into the world and replace {} with {now} in the product",
                    said(&session, plate),
                    now = said(&session, result)
                )
            );
        }
    }
}

/// **"Into a space of its own" is offered only where one press gives the
/// copy one and breaks nothing**; where it does not, the steps are said.
///
/// Red if it is offered on a copy whose mate reads the world, on one the
/// product reads, or on one another copy rests on.
#[test]
fn a_space_of_its_own_is_offered_only_where_it_lands() {
    let (mut session, bolt, c1, c2, _) = bolts("own-space");
    for copy in [c1, c2] {
        common::into_space(&mut session, copy, VarId::WORLD);
        session.pump();
    }
    assert_eq!(leave_of(&mut session, c1).answer, None);
    assert_eq!(leave_of(&mut session, c2).answer, None);
    did(&mut session, SessionOp::IntoOwnSpace { placement: c2 });
    common::assert_tried_before(&session, "a space of its own");
    did(&mut session, SessionOp::Undo);
    rest_on(&mut session, bolt, c2, c1);
    let mated = leave_of(&mut session, c2)
        .answer
        .expect("its mate reads the world");
    assert!(mated.contains("remove"), "{mated}");
    let rested_on = leave_of(&mut session, c1)
        .answer
        .expect("copy 2 rests on it");
    assert_ne!(mated, rested_on);
    did(&mut session, SessionOp::Undo);
    did(&mut session, SessionOp::Undo);
    let (mut session, _, c1, _, _) = bolts("own-space-product");
    add(&mut session, c1);
    let read = leave_of(&mut session, c1)
        .answer
        .expect("the product reads it");
    assert!(read.contains("out of the product"), "{read}");
}

/// **No button where no one press answers the fault**: the stray is
/// mated to a body the world already holds apart, so the fault says the
/// steps instead.
///
/// Red if the last document's steps are said as this one's while its
/// trial is out.
#[test]
fn a_fault_no_press_answers_says_the_steps() {
    let (mut session, plate, bolt) = plate_and_bolt("group-no-press");
    let copy = placed(&mut session, bolt);
    add(&mut session, plate);
    add(&mut session, copy);
    rest_in(&mut session, plate, bolt, copy);
    let (doc, _) = common::inserted(
        session.committed_doc(),
        common::world_place(Operand::Node(copy)),
        Tol::witness(),
    );
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    assert!(session.product_fault().is_some(), "the premise");
    let ask = |session: &DocSession| {
        let ran = session
            .whole_run()
            .and_then(viewer::session::Current::gather_refusal)
            .expect("a fault");
        viewer::recourse::offers(viewer::recourse::Failure::Run(ran)).drawn
    };
    let offers = session.tried_out(ask);
    let [viewer::recourse::Offer::Unoffered(steps)] = &offers[..] else {
        panic!("{offers:?}")
    };
    assert!(steps.words().contains("apart"), "{steps:?}");

    // The next document's fault is asked again, and the steps of the last
    // one are not said as its own.
    distance(&mut session, bolt, 0.012);
    session.pump();
    let last = viewer::recourse::Offer::LastSaid(steps.clone());
    assert_eq!(ask(&session), [last]);
    assert_eq!(session.tried_out(ask), offers);
}
