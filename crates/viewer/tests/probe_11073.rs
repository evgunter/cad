//! Review probes of PR 11073: rows of a grid in the window's lists.
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common::{self, drawn, len, session_insert};
use pncad::document::{
    Bodies, BodyRead, Doc, DocEdit, Formula, Node, Operand, ProfileProgram, RecipeNodeId, Spell,
    TargetAxis,
};
use pncad::geom_core::Tol;
use viewer::props::SlotValue;
use viewer::session::{DocSession, PatternDirection, PatternRuleSpec, SessionOp};

const SIZE: [f64; 3] = [0.02, 0.02, 0.01];

fn row(input: impl Into<Operand>, axis: TargetAxis, count: i64, by: f64) -> SessionOp {
    SessionOp::AddPattern {
        input: input.into(),
        count,
        rule: PatternRuleSpec::Linear {
            direction: PatternDirection::Axis(axis),
            spacing: len(by),
        },
    }
}

/// The product, in boxes.
fn boxes(session: &DocSession) -> String {
    let tol = Tol::witness();
    let Some((doc, eval)) = session.landed_pair() else { return "not landed".into() };
    let body = match pncad::document::product(doc, eval, tol) {
        Ok(body) => body,
        Err(fault) => return format!("no product: {fault:?}"),
    };
    let body = topo::Built::of(pncad::topo::Body::clone(&body));
    match pncad::topo::finish(body, tol) {
        Ok(body) => format!("{:.4}", 1e6 * pncad::topo::test_support::pinned_volume("p", &body, tol).volume / 4.0),
        Err(open) => format!("not at rest: {open:?}").chars().take(200).collect(),
    }
}

fn said(session: &DocSession, list: Option<RecipeNodeId>) -> Vec<String> {
    let doc = session.committed_doc();
    let entries = match list {
        Some(list) => viewer::lists::entries(doc, list),
        None => viewer::lists::of_the_product(doc),
    };
    entries.iter().map(|e| format!("{:?}", e.written.afresh)).collect()
}

fn session_of(doc: Doc<ProfileProgram>) -> DocSession {
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    session
}

/// A row of three, a list of it in the slot, and the row patterned.
fn patterned(entries: impl Fn(RecipeNodeId) -> Vec<Spell<Formula>>) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let tol = Tol::witness();
    let mut session = session_of(Doc::empty_derived("probe", tol));
    let raw = common::xy_box_in(&mut session, SIZE);
    let (doc, body) = common::world_copy(session.committed_doc(), raw, tol);
    let mut session = session_of(doc);
    let family = session_insert(&mut session, row(body, TargetAxis::X, 3, 0.05));
    session.pump();
    let (doc, list) = common::inserted(
        session.committed_doc(),
        Node::Assemble { members: Bodies::Spelled(entries(family)) },
        tol,
    );
    let edit = DocEdit::SetProduct { product: Some(list.into()) };
    let doc = pncad::document::apply(&doc, &edit, tol).expect("slot").doc;
    let mut session = session_of(doc);
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, 0.04));
    session.pump();
    (session, family, grid, list)
}

fn recount(session: &mut DocSession, grid: RecipeNodeId, n: i64) {
    let own = *(session.committed_doc().node_reach(grid).chain())
        .and_then(|keys| keys.last())
        .expect("own index");
    let typed = session.perform(SessionOp::SetVariable { var: own, value: SlotValue::Count(n) });
    assert!(typed.refusal.is_none(), "{:?}", typed.refusal);
    session.pump();
}

fn act(session: &mut DocSession, op: SessionOp) {
    let out = session.perform(op);
    println!("   {}", match &out.refusal { Some(r) => format!("REFUSED {r:?}"), None => "done".into() });
    session.pump();
}

fn one(family: RecipeNodeId, at: &[i64]) -> Spell<Formula> {
    Spell::One(viewer::combine::member_read(family, at))
}

/// One copy taken out of the product, whose list was members one by one.
#[test]
fn v1_one_copy_taken_out() {
    let (mut session, _, grid, _) = patterned(|f| vec![one(f, &[1]), one(f, &[2])]);
    println!("v1 list {:?} = {} boxes", said(&session, None), boxes(&session));
    // Body 2 of the grid is member (1, 0).
    act(&mut session, SessionOp::TakeFromProduct { node: grid, body: Some(2) });
    println!("v1 one copy out: {:?} = {} boxes", said(&session, None), boxes(&session));
    act(&mut session, SessionOp::Undo);
    act(&mut session, SessionOp::TakeFromProduct { node: grid, body: Some(0) });
    println!("v1 a copy not listed, out: {:?} = {} boxes", said(&session, None), boxes(&session));
}

/// The copies of a left-out member put back, and a larger count.
#[test]
fn v2_copies_put_back() {
    let (mut session, _, grid, _) = patterned(|f| {
        vec![Spell::less(BodyRead::plain(Operand::from(f)), vec![vec![Formula::count(0)]])]
    });
    println!("v2 list {:?} = {}", said(&session, None), boxes(&session));
    act(&mut session, SessionOp::AddToProduct { node: grid, body: None });
    println!("v2 all back: {:?} = {}", said(&session, None), boxes(&session));
    recount(&mut session, grid, 3);
    println!("v2 at 3 copies (all of it is 9): {}", boxes(&session));
    recount(&mut session, grid, 1);
    println!("v2 at 1 copy (all of it is 3): {}", boxes(&session));
}

/// A group whose list holds a row, a feature having taken one member of it.
#[test]
fn v3_a_group_with_a_row_a_feature_took_of() {
    let tol = Tol::witness();
    for written in ["row", "one by one"] {
        for clicked in ["shell", "grid"] {
            let mut session = session_of(Doc::empty_derived("probe", tol));
            let a = common::xy_box_in(&mut session, SIZE);
            let family = session_insert(&mut session, row(a, TargetAxis::X, 3, 0.05));
            session.pump();
            let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, 0.04));
            session.pump();
            let entries = if written == "row" {
                vec![Spell::all(BodyRead::indexed(Operand::from(grid), vec![Formula::count(1)]))]
            } else {
                vec![one(grid, &[1, 0]), one(grid, &[1, 1])]
            };
            let (doc, list) = common::inserted(
                session.committed_doc(),
                Node::Assemble { members: Bodies::Spelled(entries) },
                tol,
            );
            let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
            let doc = drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0]));
            let edit = DocEdit::SetProduct { product: Some(copy.into()) };
            let doc = pncad::document::apply(&doc, &edit, tol).expect("slot").doc;
            let (doc, shell) = common::inserted(
                &doc,
                Node::shell(viewer::combine::member_read(grid, &[1, 0]), len(0.002), Vec::new()),
                tol,
            );
            let mut session = session_of(doc);
            println!("v3 {written}, click {clicked}: {:?} = {}", said(&session, Some(list)), boxes(&session));
            let (node, body) = if clicked == "shell" { (shell, None) } else { (grid, Some(3)) };
            act(&mut session, SessionOp::AddToProduct { node, body });
            println!("   after: {:?} = {}", said(&session, Some(list)), boxes(&session));
        }
    }
}

/// Rows and single members of a family that stands in another space,
/// brought into the world, and one combined after.
#[test]
fn v4_a_row_and_a_member_brought_into_the_world() {
    let tol = Tol::witness();
    let (session, _, grid, list) = patterned(|f| vec![one(f, &[1])]);
    let entries = vec![
        Spell::all(BodyRead::indexed(Operand::from(grid), vec![Formula::count(1)])),
        one(grid, &[2, 0]),
    ];
    let edit = DocEdit::SetMembers { node: list, members: Bodies::Spelled(entries) };
    let doc = pncad::document::apply(session.committed_doc(), &edit, tol).expect("entries").doc;
    let (doc, space) = common::inserted(&doc, Node::Space, tol);
    let away = DocEdit::SetParam {
        node: grid,
        slot: pncad::document::SlotId::Operand(pncad::document::OperandSlot::Space),
        value: pncad::document::SlotValue::Read(space.into()),
        fresh: Vec::new(),
    };
    let doc = match pncad::document::apply(&doc, &away, tol) {
        Ok(next) => next.doc,
        Err(e) => { println!("v4 cannot stage: {e:?}"); return; }
    };
    // A shell of a member the list has not reads the family where it stands.
    let (doc, _) = common::inserted(
        &doc,
        Node::shell(viewer::combine::member_read(grid, &[0, 0]), len(0.002), Vec::new()),
        tol,
    );
    // Each member placed in the world.
    let read = doc.output(grid, 0).expect("family");
    let binder = doc.yielding(read).expect("binder");
    let own: Vec<Formula> = doc.binder_indices(binder).into_iter()
        .map(|i| Formula::var(i, pncad::prelude::Dimension::Count)).collect();
    let place = Node::place(BodyRead::indexed(Operand::Var(read), own),
        Operand::Var(pncad::document::VarId::WORLD), pncad::document::stand().bundle());
    let (doc, copies) = common::inserted(&doc, place, tol);
    let yields = DocEdit::yielding_more(&doc, binder, &doc.outputs(copies));
    let doc = pncad::document::apply(&doc, &yields, tol).expect("yields").doc;
    let mut session = session_of(doc);
    println!("v4 before: {:?} = {}", said(&session, None), boxes(&session));
    act(&mut session, SessionOp::ProductIntoWorld);
    println!("v4 in the world: {:?} = {}", said(&session, None), boxes(&session));
    recount(&mut session, grid, 3);
    println!("v4 at 3 (want 4): {}", boxes(&session));
}

/// A third pattern where a shell stands for the first copy (named in a row's
/// comment as a ticket).
#[test]
fn v5_a_third_pattern_with_a_stand_in() {
    let tol = Tol::witness();
    let (session, family, _, _) = patterned(|f| vec![one(f, &[1])]);
    let mut session = session;
    act(&mut session, SessionOp::Undo);
    let (doc, shell) = common::inserted(session.committed_doc(),
        Node::shell(viewer::combine::member_read(family, &[1]), len(0.002), Vec::new()), tol);
    let less = Spell::less(BodyRead::plain(Operand::from(family)), vec![vec![Formula::count(1)]]);
    let (doc, list) = common::inserted(&doc, Node::Assemble { members: Bodies::Spelled(vec![
        less, Spell::One(BodyRead::plain(Operand::from(shell)))]) }, tol);
    let edit = DocEdit::SetProduct { product: Some(list.into()) };
    let doc = pncad::document::apply(&doc, &edit, tol).expect("slot").doc;
    let mut session = session_of(doc);
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, 0.04));
    session.pump();
    println!("v5 grid: {:?} = {}", said(&session, None), boxes(&session));
    session_insert(&mut session, row(grid, TargetAxis::Z, 2, 0.05));
    session.pump();
    println!("v5 stack: {:?} = {}", said(&session, None), boxes(&session));
}

/// An operation on each member of the grid, over rows.
#[test]
fn v6_a_shell_of_each_over_rows() {
    let tol = Tol::witness();
    let (mut session, _, grid, _) = patterned(|f| vec![one(f, &[1])]);
    println!("v6 {:?} = {}", said(&session, None), boxes(&session));
    let doc = session.committed_doc().clone();
    let raw = common::xy_box_in(&mut session, [0.3, 0.3, 0.004]);
    let (doc2, slab) = common::world_copy(session.committed_doc(), raw, tol);
    let _ = doc;
    let mut session = session_of(doc2);
    let op = SessionOp::AddBoolean {
        spec: viewer::session::BooleanSpec::Subtract { from: BodyRead::plain(Operand::from(grid)), tool: vec![slab.into()] },
        relates: Vec::new(),
    };
    let out = session.perform(op);
    println!("v6 {:?}", out.refusal.as_ref().map(|r| format!("{r:?}").chars().take(300).collect::<String>()));
    if let Some(viewer::session::Refusal::WrongNodeKind { each: Some(each), .. }) = out.refusal {
        act(&mut session, SessionOp::EachMember(each.creation));
    }
    println!("v6 after {:?} = {}", said(&session, None), boxes(&session));
}

/// One member put back beside a row that stays left out.
#[test]
fn v7_one_put_back_beside_a_row_left_out() {
    let tol = Tol::witness();
    let (session, _, grid, list) = patterned(|f| vec![one(f, &[1])]);
    let key = |at: &[i64]| at.iter().map(|&i| Formula::count(i)).collect::<Vec<_>>();
    let entry = Spell::less(BodyRead::plain(Operand::from(grid)), vec![key(&[0]), key(&[1, 0])]);
    let edit = DocEdit::SetMembers { node: list, members: Bodies::Spelled(vec![entry]) };
    let doc = pncad::document::apply(session.committed_doc(), &edit, tol).expect("entries").doc;
    let mut session = session_of(doc);
    println!("v7 before: {:?} = {}", said(&session, None), boxes(&session));
    act(&mut session, SessionOp::AddToProduct { node: grid, body: Some(2) });
    println!("v7 (1,0) back (want 4): {:?} = {}", said(&session, None), boxes(&session));
}

/// The same through the window's own doors: a pattern of a pattern writes
/// the row, one copy is cut, the cut is taken out of the product and put
/// back.
#[test]
fn v8_a_cut_out_and_back_beside_a_row() {
    let tol = Tol::witness();
    for grouped in [false, true] {
        let (mut session, _, grid, list) = patterned(|f| vec![one(f, &[1])]);
        if grouped {
            let (doc, copy) = common::inserted(session.committed_doc(), common::world_place(list.into()), tol);
            let edit = DocEdit::SetProduct { product: Some(copy.into()) };
            session = session_of(pncad::document::apply(&doc, &edit, tol).expect("slot").doc);
        }
        let raw = common::xy_box_in(&mut session, SIZE);
        let (doc, bit) = common::world_copy(session.committed_doc(), raw, tol);
        let doc = drawn::pinned(doc, bit, &drawn::translated([0.06, 0.0, 0.0]));
        let mut session = session_of(doc);
        println!("v8 grouped {grouped}: list {:?} = {}", said(&session, Some(list)), boxes(&session));
        let cut = session.perform(SessionOp::AddBoolean {
            spec: viewer::session::BooleanSpec::Subtract {
                from: viewer::combine::member_read(grid, &[1, 0]), tool: vec![bit.into()] },
            relates: Vec::new(),
        });
        println!("   cut: {:?}", cut.refusal.as_ref().map(|r| format!("{r:?}").chars().take(300).collect::<String>()));
        session.pump();
        let doc = session.committed_doc();
        let Some(cut) = doc.ids().into_iter().filter(|&id| matches!(doc.node(id), Some(Node::Subtract { .. }))).last() else { continue };
        println!("v8 cut (want 1.5): list {:?} = {}", said(&session, Some(list)), boxes(&session));
        act(&mut session, SessionOp::TakeFromProduct { node: cut, body: None });
        println!("v8 cut out: list {:?} = {}", said(&session, Some(list)), boxes(&session));
        act(&mut session, SessionOp::AddToProduct { node: cut, body: None });
        println!("v8 cut back (want 1.5): list {:?} = {}", said(&session, Some(list)), boxes(&session));
    }
}
