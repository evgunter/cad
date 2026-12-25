//! **A list that holds a row of a grid, in the window** (`Spell`: a key
//! shorter than a member's covers every member under it): one copy taken
//! out and put back, the family put back over its rows, a group that lists
//! one, a row brought into the world, and something made of each member.
//! Each by volume, and again after the count changes.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeSet;

use crate::common::{self, drawn, len, session_insert};
use pncad::document::{
    Bodies, BodyRead, Dimension, Doc, DocEdit, Formula, Node, Operand, ProfileProgram,
    RecipeNodeId, Spell, TargetAxis, VarDecl, VarId,
};
use pncad::geom_core::Tol;
use viewer::props::SlotValue;
use viewer::session::{DocSession, PatternDirection, PatternRuleSpec, Refusal, SessionOp};

const SIZE: [f64; 3] = [0.02, 0.02, 0.01];
/// What a shell of a box, 2 mm thick, holds of it.
const SHELL: f64 = 1.0 - 0.8 * 0.8 * 0.6;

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

/// The product's volume, in boxes.
fn boxes(session: &DocSession, what: &str) -> f64 {
    let tol = Tol::witness();
    let (doc, eval) = session.landed_pair().expect("landed");
    let body = pncad::document::product(doc, eval, tol)
        .unwrap_or_else(|fault| panic!("{what}: the product gathers: {fault:?}"));
    let body = topo::Built::of(pncad::topo::Body::clone(&body));
    let body = pncad::topo::finish(body, tol)
        .unwrap_or_else(|open| panic!("{what}: the product is at rest: {open:?}"));
    1e6 * pncad::topo::test_support::pinned_volume(what, &body, tol).volume / 4.0
}

fn holds(session: &DocSession, want: f64, what: &str) {
    let got = boxes(session, what);
    assert!((got - want).abs() < 1e-6, "{what}: {got} boxes, not {want}");
}

fn landed(doc: Doc<ProfileProgram>) -> DocSession {
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    session
}

fn in_the_slot(doc: &Doc<ProfileProgram>, of: RecipeNodeId) -> Doc<ProfileProgram> {
    let edit = DocEdit::SetProduct {
        product: Some(of.into()),
    };
    let applied = pncad::document::apply(doc, &edit, Tol::witness());
    applied.expect("a product").doc
}

fn listing(
    doc: &Doc<ProfileProgram>,
    entries: Vec<Spell<Formula>>,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let members = Bodies::Spelled(entries);
    common::inserted(doc, Node::Assemble { members }, Tol::witness())
}

/// A row of three boxes along x and its pattern along y, two of each; the
/// product a list of `entries` of the pattern.
fn a_grid(
    entries: impl Fn(RecipeNodeId) -> Vec<Spell<Formula>>,
) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let tol = Tol::witness();
    let mut session = landed(Doc::empty_derived("rows-in-lists", tol));
    let raw = common::xy_box_in(&mut session, SIZE);
    let (doc, body) = common::world_copy(session.committed_doc(), raw, tol);
    let mut session = landed(doc);
    let family = session_insert(&mut session, row(body, TargetAxis::X, 3, 0.05));
    session.pump();
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, 0.04));
    let (doc, list) = listing(session.committed_doc(), entries(grid));
    (landed(in_the_slot(&doc, list)), grid, list)
}

/// The splice of `grid`'s row `row`, or of all of it, less `keys`.
fn cells(grid: RecipeNodeId, row: &[i64], keys: &[&[i64]]) -> Spell<Formula> {
    let key = |key: &[i64]| key.iter().map(|&i| Formula::count(i)).collect::<Vec<_>>();
    let read = BodyRead::indexed(Operand::from(grid), key(row));
    Spell::less(read, keys.iter().map(|at| key(at)).collect())
}

fn one(grid: RecipeNodeId, at: &[i64]) -> Spell<Formula> {
    Spell::One(viewer::combine::member_read(grid, at))
}

/// `count` copies of each member of the row.
fn copies(session: &mut DocSession, grid: RecipeNodeId, count: i64) {
    let var = *(session.committed_doc().node_reach(grid).chain())
        .and_then(|keys| keys.last())
        .expect("the grid's own index");
    let value = SlotValue::Count(count);
    does(session, SessionOp::SetVariable { var, value });
}

fn does(session: &mut DocSession, op: SessionOp) {
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
}

/// **One copy is taken out of a list that holds its row**, and the others of
/// the row stay, through a later count; one that no entry holds is not there
/// to take. Red if the row goes with the copy, or if a copy of another row
/// empties the product.
#[test]
fn one_copy_is_taken_out_of_a_row() {
    let (mut session, grid, _) = a_grid(|g| vec![cells(g, &[1], &[]), cells(g, &[2], &[])]);
    holds(&session, 4.0, "two rows");
    // Body 2 is member (1, 0), and body 0 member (0, 0).
    let out = |body| SessionOp::TakeFromProduct {
        node: grid,
        body: Some(body),
    };
    let before = session.committed_doc().clone();
    let refused = session.perform(out(0)).refusal;
    assert!(
        matches!(refused, Some(Refusal::NotInTheProduct { .. })),
        "{refused:?}"
    );
    assert!(session.committed_doc().bit_eq(&before));
    does(&mut session, out(2));
    holds(&session, 3.0, "one copy out");
    copies(&mut session, grid, 3);
    holds(&session, 5.0, "one copy out, of three each");
}

/// **What is put back comes back once, beside the rows that stay out, and
/// the family put back whole follows both counts.** Red if a row left out
/// goes with one member put back, if a member comes in beside an entry that
/// holds it, or if one row's entry stands for the family.
#[test]
fn copies_are_put_back_beside_rows() {
    type Entries = fn(RecipeNodeId) -> Vec<Spell<Formula>>;
    // The list, the body put back or none for all, and how many boxes there
    // are then, and with three copies of each.
    let cases: [(&str, Entries, Option<u32>, [f64; 2]); 6] = [
        (
            "less a row, all",
            |g| vec![cells(g, &[], &[&[0]])],
            None,
            [6.0, 9.0],
        ),
        (
            "two rows, all",
            |g| vec![cells(g, &[1], &[]), cells(g, &[2], &[])],
            None,
            [6.0, 9.0],
        ),
        (
            "a row less one, all",
            |g| vec![cells(g, &[1], &[&[1, 0]])],
            None,
            [6.0, 9.0],
        ),
        (
            "less a row and one, that one",
            |g| vec![cells(g, &[], &[&[0], &[1, 0]])],
            Some(2),
            [4.0, 6.0],
        ),
        (
            "less a row, one of the row",
            |g| vec![cells(g, &[], &[&[0]])],
            Some(0),
            [5.0, 7.0],
        ),
        (
            "a row, one of another",
            |g| vec![cells(g, &[1], &[])],
            Some(0),
            [3.0, 4.0],
        ),
    ];
    for (what, entries, body, [now, more]) in cases {
        let (mut session, grid, _) = a_grid(entries);
        does(&mut session, SessionOp::AddToProduct { node: grid, body });
        holds(&session, now, what);
        copies(&mut session, grid, 3);
        holds(&session, more, &format!("{what}, three of each"));
    }
}

/// **A row that the family no longer has goes from a list as a member does**,
/// once something is put back: the outer count comes down under a row read
/// and one left out. Red if the key stays, which fails the list.
#[test]
fn a_row_that_is_gone_leaves_its_list() {
    let (mut session, grid, _) =
        a_grid(|g| vec![cells(g, &[], &[&[2], &[0, 0]]), cells(g, &[2], &[])]);
    holds(&session, 5.0, "the premise");
    let var = common::var_of(session.committed_doc(), "copies");
    let value = SlotValue::Count(2);
    does(&mut session, SessionOp::SetVariable { var, value });
    does(
        &mut session,
        SessionOp::AddToProduct {
            node: grid,
            body: Some(0),
        },
    );
    holds(&session, 4.0, "two members, two copies");
}

/// **A group that lists a row, or a family less a row or a member, takes in
/// what a feature made of one member, and no copy that it did not list.** Red
/// if the whole family comes in with it.
#[test]
fn a_group_with_a_row_takes_in_one_members_shell() {
    type Entries = fn(RecipeNodeId) -> Vec<Spell<Formula>>;
    let tol = Tol::witness();
    let cases: [(&str, Entries, f64); 4] = [
        ("less a member", |g| vec![cells(g, &[], &[&[0, 0]])], 4.0),
        ("a row", |g| vec![cells(g, &[1], &[])], 1.0),
        ("less a row", |g| vec![cells(g, &[], &[&[0]])], 3.0),
        (
            "one by one",
            |g| vec![one(g, &[1, 0]), one(g, &[1, 1])],
            1.0,
        ),
    ];
    for (what, entries, rest) in cases {
        let mut session = landed(Doc::empty_derived("rows-in-a-group", tol));
        let raw = common::xy_box_in(&mut session, SIZE);
        let family = session_insert(&mut session, row(raw, TargetAxis::X, 3, 0.05));
        session.pump();
        let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, 0.04));
        let (doc, list) = listing(session.committed_doc(), entries(grid));
        let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
        let doc = drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0]));
        let shell = Node::shell(
            viewer::combine::member_read(grid, &[1, 0]),
            len(0.002),
            Vec::new(),
        );
        let (doc, shell) = common::inserted(&in_the_slot(&doc, copy), shell, tol);
        let mut session = landed(doc);
        holds(&session, rest + 1.0, &format!("{what}, before"));
        does(
            &mut session,
            SessionOp::AddToProduct {
                node: shell,
                body: None,
            },
        );
        holds(&session, rest + SHELL, what);
        copies(&mut session, grid, 3);
        let more = match what {
            "a row" => 1.0,
            "less a row" => 2.0,
            "less a member" => 3.0,
            _ => 0.0,
        };
        holds(
            &session,
            rest + more + SHELL,
            &format!("{what}, three of each"),
        );
    }
}

/// **A row and a single member brought into the world stay a row and a
/// member**, of the family's copy there. Red if the copy brings in members
/// that nothing listed, if the member is written as a row of one, or if the
/// row stops following the count.
#[test]
fn a_row_and_a_member_come_into_the_world() {
    let tol = Tol::witness();
    let (session, grid, list) = a_grid(|g| vec![cells(g, &[1], &[]), one(g, &[2, 0])]);
    let (doc, space) = common::inserted(session.committed_doc(), Node::Space, tol);
    let away = DocEdit::SetParam {
        node: grid,
        slot: pncad::document::SlotId::Operand(pncad::document::OperandSlot::Space),
        value: pncad::document::SlotValue::Read(space.into()),
        fresh: Vec::new(),
    };
    let doc = pncad::document::apply(&doc, &away, tol);
    let mut session = landed(doc.expect("the grid moves").doc);
    does(&mut session, SessionOp::ProductIntoWorld);
    holds(&session, 3.0, "in the world");
    let doc = session.committed_doc();
    let entries = viewer::lists::of_the_product(doc);
    let kinds: Vec<[bool; 2]> = (entries.iter())
        .map(|entry| [entry.is_row(), entry.is_member()])
        .collect();
    assert_eq!(kinds, [[true, false], [false, true]], "{entries:?}");
    assert!(doc.node(list).is_some());
    copies(&mut session, grid, 3);
    holds(&session, 4.0, "in the world, three of each");
}

/// **What is made of each member of a grid goes where its rows were**, and
/// nowhere else, and follows the count. Red if the row left out comes in
/// with the results.
#[test]
fn what_is_made_of_each_member_keeps_the_rows() {
    let tol = Tol::witness();
    let (mut session, grid, _) = a_grid(|g| vec![cells(g, &[1], &[&[1, 0]]), cells(g, &[2], &[])]);
    // A slab of the lowest 4 mm, under every copy.
    let raw = common::xy_box_in(&mut session, [0.5, 0.5, 0.004]);
    let (doc, slab) = common::world_copy(session.committed_doc(), raw, tol);
    let mut session = landed(doc);
    let refused = session.perform(SessionOp::AddBoolean {
        spec: viewer::session::BooleanSpec::Subtract {
            from: BodyRead::plain(Operand::from(grid)),
            tool: vec![slab.into()],
        },
        relates: Vec::new(),
    });
    let Some(Refusal::WrongNodeKind {
        each: Some(each), ..
    }) = refused.refusal
    else {
        panic!("the subtract offers each member: {:?}", refused.refusal)
    };
    does(&mut session, SessionOp::EachMember(each.creation));
    holds(&session, 3.0 * 0.6, "each cut");
    let entries = viewer::lists::of_the_product(session.committed_doc());
    assert!(
        entries.iter().all(viewer::lists::Entry::is_row),
        "{entries:?}"
    );
    copies(&mut session, grid, 3);
    holds(&session, 5.0 * 0.6, "each cut, three of each");
}

/// `edit` on the document of `session`, run anew.
fn edited(session: &DocSession, edit: &DocEdit<ProfileProgram>) -> DocSession {
    let applied = pncad::document::apply(session.committed_doc(), edit, Tol::witness());
    landed(applied.expect("the edit").doc)
}

/// The indices of the family `of`, outermost first.
fn keys(session: &DocSession, of: RecipeNodeId) -> Vec<VarId> {
    let reach = session.committed_doc().node_reach(of);
    reach.chain().expect("a family").to_vec()
}

/// `grid`'s copy `k` slid `at(k)` steps of 40 mm along y.
fn slid(session: &DocSession, grid: RecipeNodeId, at: fn(Formula) -> Formula) -> DocSession {
    let k = *keys(session, grid).last().expect("its own index");
    let steps = Formula::count_to_scalar(at(Formula::var(k, Dimension::Count)));
    let by = Formula::mul(steps.expect("a scalar"), len(0.04)).expect("a length");
    let bundle = session
        .committed_doc()
        .node(grid)
        .expect("the grid")
        .bundle();
    let y = pncad::document::Coord::slide(TargetAxis::Y);
    let of_y = |c: &&pncad::document::Constraint| c.value().is_some_and(|value| value.coord == y);
    let along_y = bundle.expect("a placement").iter().find(of_y);
    let along_y = along_y.expect("slid along y").id;
    let edit = DocEdit::SetParam {
        node: grid,
        slot: pncad::document::SlotId::ValueSlide {
            constraint: along_y,
        },
        value: pncad::document::SlotValue::Formula(by),
        fresh: Vec::new(),
    };
    edited(session, &edit)
}

/// A row of three boxes, in the world or in its own space, and a pattern of
/// it, which nothing lists yet.
fn a_row_and_its_grid(world: bool) -> (DocSession, RecipeNodeId, RecipeNodeId) {
    let tol = Tol::witness();
    let mut session = landed(Doc::empty_derived("rows-under-a-grid", tol));
    let mut of = common::xy_box_in(&mut session, SIZE);
    if world {
        let (doc, body) = common::world_copy(session.committed_doc(), of, tol);
        (session, of) = (landed(doc), body);
    }
    let family = session_insert(&mut session, row(of, TargetAxis::X, 3, 0.05));
    session.pump();
    let grid = session_insert(&mut session, row(family, TargetAxis::Y, 2, 0.04));
    session.pump();
    (session, family, grid)
}

/// **What a pattern in the product has where the row stands is not added
/// again, and what it has nowhere there can be**: a grid, and a pattern of a
/// grid; the row in the world and in its own space; a grid that comes back to
/// the row, one that stands off it, and one that has no copy of the first
/// member. Red if a box is drawn twice in one place, or if a member is called
/// in the product that is not drawn there.
#[test]
fn a_row_under_a_pattern_is_added_where_no_copy_stands() {
    let whole = |of| SessionOp::AddToProduct {
        node: of,
        body: None,
    };
    /// What the product lists, and how the grid stands.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Stands {
        Plain,
        Reversed,
        Off,
        /// Member `i` has `i` copies.
        Varied,
    }
    // How the grid stands, whether a pattern of it is what is listed, the
    // row in the world or not, the boxes there, and once the whole row, its
    // first member and its second are added.
    let cases = [
        (Stands::Plain, false, true, 6.0, [6.0, 6.0, 6.0]),
        (Stands::Plain, false, false, 6.0, [6.0, 6.0, 6.0]),
        (Stands::Plain, true, true, 12.0, [12.0, 12.0, 12.0]),
        (Stands::Plain, true, false, 12.0, [12.0, 12.0, 12.0]),
        (Stands::Reversed, false, true, 6.0, [6.0, 6.0, 6.0]),
        (Stands::Off, false, true, 6.0, [9.0, 7.0, 7.0]),
        (Stands::Off, true, true, 12.0, [15.0, 13.0, 13.0]),
        (Stands::Varied, false, true, 3.0, [4.0, 4.0, 3.0]),
        (Stands::Varied, true, true, 6.0, [7.0, 7.0, 6.0]),
    ];
    for (stands, deep, world, before, after) in cases {
        let what = format!("{stands:?}, three deep {deep}, the row in the world {world}");
        let (mut session, family, grid) = a_row_and_its_grid(world);
        let mut listed = grid;
        if deep {
            listed = session_insert(&mut session, row(grid, TargetAxis::Z, 2, 0.05));
            session.pump();
        }
        match stands {
            Stands::Plain => {}
            Stands::Reversed => {
                session = slid(&session, grid, |k| {
                    let back = Formula::count(-1);
                    let k = Formula::mul(back, k).expect("a count");
                    Formula::add(Formula::count(1), k).expect("a count")
                });
            }
            Stands::Off => {
                session = slid(&session, grid, |k| {
                    Formula::add(k, Formula::count(1)).expect("a count")
                });
            }
            Stands::Varied => {
                for of in BTreeSet::from([grid, listed]) {
                    let keys = keys(&session, of);
                    let i = || Formula::var(keys[0], Dimension::Count);
                    let edit = DocEdit::DefineVar {
                        var: keys[1].into(),
                        def: VarDecl::Index {
                            count: i(),
                            after: Some(i()),
                        },
                        fresh: Vec::new(),
                    };
                    session = edited(&session, &edit);
                }
            }
        }
        if session.committed_doc().product().is_none() {
            does(&mut session, whole(listed));
        }
        holds(&session, before, &what);
        for (body, want) in [None, Some(0), Some(1)].into_iter().zip(after) {
            let what = format!("{what}, body {body:?} of the row");
            let mut session = landed(session.committed_doc().clone());
            let op = SessionOp::AddToProduct { node: family, body };
            let refused = session.perform(op).refusal;
            session.pump();
            let there = matches!(refused, Some(Refusal::InTheProduct { .. }));
            assert_eq!(there, want == before, "{what}: {refused:?}");
            assert!(there || refused.is_none(), "{what}: {refused:?}");
            holds(&session, want, &what);
        }
    }
}

/// **A group that lists some of a grid takes in what was made of those**,
/// where a feature read every member, or a pattern repeats the grid: of a
/// row, of all but a row or a member, and of one member. Red if what was made
/// of the others comes in with it.
#[test]
fn a_group_with_a_row_takes_in_what_was_made_of_it() {
    type Entries = fn(RecipeNodeId) -> Vec<Spell<Formula>>;
    let tol = Tol::witness();
    let cases: [(&str, Entries, f64); 4] = [
        ("a row", |g| vec![cells(g, &[1], &[])], 2.0),
        ("less a row", |g| vec![cells(g, &[], &[&[0]])], 4.0),
        ("less a member", |g| vec![cells(g, &[], &[&[0, 0]])], 5.0),
        ("a member", |g| vec![one(g, &[1, 0])], 1.0),
    ];
    for (what, entries, held) in cases {
        for patterned in [false, true] {
            let what = format!("{what}, patterned {patterned}");
            let (mut session, _, grid) = a_row_and_its_grid(false);
            let (doc, made, want) = if patterned {
                let stack = session_insert(&mut session, row(grid, TargetAxis::Z, 2, 0.05));
                (session.committed_doc().clone(), stack, 2.0 * held)
            } else {
                let (doc, shells) = a_shell_of_each(session.committed_doc(), grid);
                (doc, shells, SHELL * held)
            };
            let (doc, list) = listing(&doc, entries(grid));
            let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
            let doc = drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0]));
            let mut session = landed(in_the_slot(&doc, copy));
            holds(&session, held, &format!("{what}, before"));
            // Body 2 is of member (1, 0), of which every list shows some.
            let body = Some(if patterned { 4 } else { 2 });
            does(&mut session, SessionOp::AddToProduct { node: made, body });
            holds(&session, want, &what);
        }
    }
}

/// `doc` with a node in the binder of `of` that reads each member of it, and
/// the binder yielding what `made` makes.
fn a_shell_of_each(
    doc: &Doc<ProfileProgram>,
    of: RecipeNodeId,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let read = doc.output(of, 0).expect("the family");
    let binder = doc.yielding(read).expect("its binder");
    let own = doc.binder_indices(binder).into_iter();
    let own = own.map(|i| Formula::var(i, Dimension::Count)).collect();
    let each = BodyRead::indexed(Operand::Var(read), own);
    let tol = Tol::witness();
    let (doc, shells) = common::inserted(doc, Node::shell(each, len(0.002), Vec::new()), tol);
    let yields = DocEdit::yielding_more(&doc, binder, &doc.outputs(shells));
    let applied = pncad::document::apply(&doc, &yields, tol);
    (applied.expect("yields").doc, shells)
}

/// **A feature that had no value when a group was listed, and has one now,
/// takes the place of what it was made of at the next press**: of a plain
/// body, one member, a row and a whole family, read by one feature or by one
/// of each member. Through undo, and a file saved and opened. Red if the
/// group goes on listing the body beside what was made of it.
#[test]
fn what_was_mended_since_takes_its_bodys_place_in_the_group() {
    type Entries = fn(RecipeNodeId) -> Vec<Spell<Formula>>;
    let tol = Tol::witness();
    // What the group lists of the grid, or the one box where it is none; whether
    // each member is shelled, or (1, 0) alone; the boxes there, and how many of
    // them are shells then.
    let cases: [(&str, Option<Entries>, bool, [f64; 2]); 7] = [
        ("one box", None, false, [1.0, 1.0]),
        (
            "one member",
            Some(|g| vec![one(g, &[1, 0])]),
            false,
            [1.0, 1.0],
        ),
        (
            "a row",
            Some(|g| vec![cells(g, &[1], &[])]),
            false,
            [2.0, 1.0],
        ),
        (
            "a family",
            Some(|g| vec![cells(g, &[], &[])]),
            false,
            [6.0, 1.0],
        ),
        (
            "one of each",
            Some(|g| vec![one(g, &[1, 0])]),
            true,
            [1.0, 1.0],
        ),
        (
            "a row of each",
            Some(|g| vec![cells(g, &[1], &[])]),
            true,
            [2.0, 2.0],
        ),
        (
            "every one of each",
            Some(|g| vec![cells(g, &[], &[])]),
            true,
            [6.0, 6.0],
        ),
    ];
    for (what, entries, each, [held, shells]) in cases {
        let (session, _, grid) = a_row_and_its_grid(false);
        let doc = session.committed_doc();
        let raw = viewer::world::original_of(doc, grid);
        let (doc, shell) = match (entries, each) {
            (None, _) => common::inserted(doc, a_shell(BodyRead::plain(Operand::from(raw))), tol),
            (Some(_), true) => a_shell_of_each(doc, grid),
            (Some(_), false) => {
                let member = viewer::combine::member_read(grid, &[1, 0]);
                common::inserted(doc, a_shell(member), tol)
            }
        };
        // Walls thicker than the box: no value.
        let walls = |by| SessionOp::SetSlot {
            node: shell,
            slot: pncad::document::SlotId::ShellThickness,
            value: SlotValue::of(Dimension::Length, by).expect("a length"),
        };
        let mut session = landed(doc);
        does(&mut session, walls(0.5));
        assert!(session.run_standing().lacks(shell), "{what}: the premise");
        let listed = match entries {
            None => vec![Spell::One(BodyRead::plain(Operand::from(raw)))],
            Some(entries) => entries(grid),
        };
        let (doc, list) = listing(session.committed_doc(), listed);
        let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
        let doc = drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0]));
        let mut session = landed(in_the_slot(&doc, copy));
        holds(&session, held, &format!("{what}, listed"));
        does(&mut session, walls(0.002));
        let before = session.committed_doc().clone();
        let body = (each && entries.is_some()).then_some(2);
        does(&mut session, SessionOp::AddToProduct { node: shell, body });
        let want = held - shells + SHELL * shells;
        holds(&session, want, what);

        let dir = common::tempdir("mended-since");
        let path = dir.join("mended.pncad");
        does(&mut session, SessionOp::Save(path.clone()));
        let mut opened = landed(Doc::empty_derived("elsewhere", tol));
        does(&mut opened, SessionOp::Open(path));
        assert!(
            opened.committed_doc().bit_eq(session.committed_doc()),
            "{what}"
        );
        holds(&opened, want, &format!("{what}, opened"));
        std::fs::remove_dir_all(&dir).expect("the folder goes");
        does(&mut session, SessionOp::Undo);
        assert!(session.committed_doc().bit_eq(&before), "{what}: undone");
    }
}

fn a_shell(of: BodyRead<Formula>) -> pncad::document::AuthoredNode {
    Node::shell(of, len(0.002), Vec::new())
}

/// What is made of the family that a group lists some of.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Made {
    Nothing,
    Shell(i64),
    Split(i64),
    EachShell,
    EachPattern,
}

/// A family of three boxes (or a grid of three by two), with `made` made of
/// it; a group that lists `entries` of it, or no group; the product the group
/// where `held`, else nothing. The family, and the feature.
fn a_group_of(
    entries: Option<Vec<Spell<Formula>>>,
    (grid, made, held): (bool, Made, bool),
) -> (DocSession, RecipeNodeId, Option<RecipeNodeId>) {
    let tol = Tol::witness();
    let mut session = landed(Doc::empty_derived("a-group-of", tol));
    let raw = common::xy_box_in(&mut session, SIZE);
    let mut family = session_insert(&mut session, row(raw, TargetAxis::X, 3, 0.05));
    session.pump();
    if grid {
        family = session_insert(&mut session, row(family, TargetAxis::Y, 2, 0.04));
        session.pump();
    }
    let member = |at| {
        viewer::combine::member_read(family, if grid { vec![at, 0] } else { vec![at] }.as_slice())
    };
    let doc = session.committed_doc().clone();
    let (doc, feature) = match made {
        Made::Nothing => (doc, None),
        Made::Shell(at) => {
            let (doc, shell) = common::inserted(&doc, a_shell(member(at)), tol);
            (doc, Some(shell))
        }
        Made::Split(at) => {
            let plane = common::cut_across(&session, raw, 0.004);
            let viewer::session::ToolPlane::Read(tool) = plane else {
                panic!("a plane read")
            };
            let target = member(at);
            let (doc, split) = common::inserted(&doc, Node::Split { target, tool }, tol);
            (doc, Some(split))
        }
        Made::EachShell => {
            let (doc, shells) = a_shell_of_each(&doc, family);
            (doc, Some(shells))
        }
        Made::EachPattern => {
            let stack = session_insert(&mut session, row(family, TargetAxis::Z, 2, 0.05));
            (session.committed_doc().clone(), Some(stack))
        }
    };
    let Some(entries) = entries else {
        return (landed(doc), family, feature);
    };
    let (doc, list) = listing(&doc, entries);
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
    let mut doc = drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0]));
    if held {
        doc = in_the_slot(&doc, copy);
    }
    (landed(doc), family, feature)
}

/// The lists of the tests below, of a family of three or of a grid of three
/// by two (`true`).
fn lists_of_some() -> [(&'static str, bool, Vec<Spell<Formula>>); 5] {
    let (_, f, _) = a_group_of(None, (false, Made::Nothing, false));
    let (_, g, _) = a_group_of(None, (true, Made::Nothing, false));
    [
        ("less one", false, vec![cells(f, &[], &[&[1]])]),
        ("two by themselves", false, vec![one(f, &[0]), one(f, &[2])]),
        ("whole", false, vec![cells(f, &[], &[])]),
        ("a row", true, vec![cells(g, &[0], &[])]),
        ("less a row", true, vec![cells(g, &[], &[&[1]])]),
    ]
}

/// An add of `body` of `node` to `doc`, by volume where `want` is one, held as
/// in the product where it is not, and what the button says. Undone after.
fn an_add(
    doc: &Doc<ProfileProgram>,
    (node, body): (RecipeNodeId, Option<u32>),
    want: Option<f64>,
    what: &str,
) -> String {
    let mut session = landed(doc.clone());
    let act = session.tried_out(|session| session.product_act(node, body));
    let act = act.answer.expect("the button");
    assert_eq!(act.held.is_none(), want.is_some(), "{what}: {}", act.label);
    let refusal = session
        .perform(SessionOp::AddToProduct { node, body })
        .refusal;
    session.pump();
    let Some(want) = want else {
        let held = matches!(refusal, Some(Refusal::InTheProduct { .. }));
        assert!(held, "{what}: {refusal:?}");
        assert!(session.committed_doc().bit_eq(doc), "{what}: nothing moves");
        return act.label;
    };
    assert!(refusal.is_none(), "{what}: {refusal:?}");
    holds(&session, want, what);
    does(&mut session, SessionOp::Undo);
    assert!(session.committed_doc().bit_eq(doc), "{what}: undone");
    act.label
}

/// **A member that a group's list leaves out comes in on an add of it, or of
/// the family, and by no other press**: with nothing made of the family, and
/// with a shell or a split of another member; the group in the product, and
/// not yet. The button names it, or says that the rest comes. Red if an add of
/// another member or of the feature brings it in.
#[test]
fn a_member_a_group_leaves_out_comes_in_when_it_is_asked_for() {
    // The boxes after an add of the family or of member 1, which the list
    // leaves out; of member 0; of member 2; and of the feature.
    let cases = [
        (Made::Nothing, true, 3.0, None, None, None),
        (Made::Nothing, false, 3.0, Some(2.0), Some(2.0), None),
        (Made::Shell(0), true, 3.0, None, None, Some(1.0 + SHELL)),
        (
            Made::Shell(0),
            false,
            2.0 + SHELL,
            Some(2.0),
            Some(1.0 + SHELL),
            Some(1.0 + SHELL),
        ),
        (Made::Split(0), true, 3.0, None, None, Some(2.0)),
        (Made::Split(0), false, 3.0, Some(2.0), Some(2.0), Some(2.0)),
    ];
    let lists = lists_of_some()
        .into_iter()
        .filter(|(_, grid, _)| !grid)
        .take(2);
    for (name, _, entries) in lists {
        for (made, held, all, first, last, of_it) in cases {
            let what = |press| format!("{name}, {made:?}, in it {held}, {press}");
            let (session, family, feature) = a_group_of(Some(entries.clone()), (false, made, held));
            let doc = session.committed_doc();
            let whole = an_add(doc, (family, None), Some(all), &what("the family"));
            let names = if held { "the rest of" } else { "[1]" };
            assert!(whole.contains(names), "{}: {whole}", what("the family"));
            let label = an_add(doc, (family, Some(1)), Some(all), &what("[1]"));
            assert!(label.contains("[1]"), "{}: {label}", what("[1]"));
            an_add(doc, (family, Some(0)), first, &what("[0]"));
            an_add(doc, (family, Some(2)), last, &what("[2]"));
            if let Some(feature) = feature {
                let half = matches!(made, Made::Split(_));
                for body in if half {
                    vec![Some(0), Some(1)]
                } else {
                    vec![None]
                } {
                    an_add(doc, (feature, body), of_it, &what("the feature"));
                }
            }
        }
    }
}

/// **An add of one member of a group's family adds that member, as it is,
/// beside what a feature made of each**: a shell or a pattern of each, however
/// the list has the family; the others come in as what was made of them, which
/// for the shells follows the count. In the product already, it is held. Red if the member's
/// own shell comes in its place, or if a pattern comes in over the family.
#[test]
fn a_member_asked_for_stays_beside_what_was_made_of_each() {
    // The members listed.
    let listed = [2.0, 2.0, 3.0, 2.0, 4.0];
    for ((name, grid, entries), count) in lists_of_some().into_iter().zip(listed) {
        for (made, of_one) in [(Made::EachShell, SHELL), (Made::EachPattern, 2.0)] {
            let what = |press| format!("{name}, {made:?}, {press}");
            let (session, family, _) = a_group_of(Some(entries.clone()), (grid, made, false));
            let doc = session.committed_doc();
            let want = 1.0 + (count - 1.0) * of_one;
            an_add(doc, (family, Some(0)), Some(want), &what("[0]"));
            if name.starts_with("less one") || name.starts_with("two") {
                let more = 1.0 + count * of_one;
                an_add(doc, (family, Some(1)), Some(more), &what("[1]"));
            }
            if name == "whole" && made == Made::EachShell {
                let mut session = landed(doc.clone());
                let (node, body) = (family, Some(0));
                does(&mut session, SessionOp::AddToProduct { node, body });
                copies(&mut session, family, 4);
                holds(&session, want + of_one, &what("four of them"));
            }
            let (session, family, _) = a_group_of(Some(entries.clone()), (grid, made, true));
            let doc = session.committed_doc();
            an_add(doc, (family, Some(0)), None, &what("[0] in it"));
        }
    }
}

/// **A family that features have used up is in the product only where the
/// product shows what they made**: a group not in it brings that in, as an add
/// of the feature does; with no group, the refusal names the feature, and an
/// add of that lands. Red if the family is called in the product while nothing
/// of it is there.
#[test]
fn a_used_up_family_is_in_the_product_by_what_was_made_of_it() {
    for ((name, grid, entries), count) in lists_of_some().into_iter().zip([2.0, 2.0, 3.0, 2.0, 4.0])
    {
        let (session, family, shells) = a_group_of(Some(entries), (grid, Made::EachShell, false));
        let doc = session.committed_doc();
        let want = Some(count * SHELL);
        an_add(doc, (family, None), want, &format!("{name}, the family"));
        let shells = shells.expect("a feature");
        an_add(doc, (shells, None), want, &format!("{name}, the shells"));
    }
    let (mut session, family, shells) = a_group_of(None, (false, Made::EachShell, false));
    let shells = shells.expect("a feature");
    let add = |node| SessionOp::AddToProduct { node, body: None };
    let before = session.committed_doc().clone();
    let act = session.tried_out(|session| session.product_act(family, None));
    let held = act.answer.expect("the button").held.expect("held");
    assert!(held.contains("add that instead"), "{held}");
    match session.perform(add(family)).refusal {
        Some(Refusal::UsedUp { by, .. }) => assert_eq!(by, [before.spoken(shells)]),
        other => panic!("{other:?}"),
    }
    assert!(session.committed_doc().bit_eq(&before));
    does(&mut session, add(shells));
    holds(&session, 3.0 * SHELL, "the shells, by themselves");
    let refusal = session.perform(add(family)).refusal;
    assert!(
        matches!(refusal, Some(Refusal::InTheProduct { .. })),
        "{refusal:?}"
    );
}

mod review_11262 {
    #![allow(clippy::print_stderr)]
    use super::*;
    use viewer::session::BooleanSpec;

    /// A feature, of the family (`at` a member) or of the feature made
    /// before it.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(super) enum F {
        Shell(i64),
        Split(i64),
        EachShell,
        /// The pattern of the family, along z.
        Stack,
        /// The pattern of the last feature, along y.
        RowOfLast,
        /// A shell of the last feature, or of each of it.
        ShellOfLast,
        /// Member 0 less member 1, member 0 with member 1.
        Cut(i64, i64),
        Union(i64, i64),
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(super) enum At {
        /// A group with a placed copy; the family's own space.
        Group,
        /// No group, the family in its own space.
        Alone,
        /// The family in the world.
        World,
    }
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub(super) enum Slot {
        Nothing,
        /// The group's copy, or the list in the world.
        List,
        /// The last feature, as a press adds it.
        Last,
        /// The first feature, as a press adds it.
        First,
    }

    pub(super) fn vol(session: &DocSession) -> String {
        let tol = Tol::witness();
        let Some((doc, ev)) = session.landed_pair() else {
            return "not landed".into();
        };
        if doc.product().is_none() {
            return "none".into();
        }
        match pncad::document::product(doc, ev, tol) {
            Err(e) => format!("NO PRODUCT {}", format!("{e:?}").chars().take(60).collect::<String>()),
            Ok(body) if body.points().next().is_none() => "empty".into(),
            Ok(body) => {
                let body = topo::Built::of(pncad::topo::Body::clone(&body));
                match pncad::topo::finish(body, tol) {
                    Err(e) => format!("OPEN {}", format!("{e:?}").chars().take(60).collect::<String>()),
                    Ok(b) => format!(
                        "{:.3}",
                        1e6 * pncad::topo::test_support::pinned_volume("m", &b, tol).volume / 4.0
                    ),
                }
            }
        }
    }

    pub(super) fn made(doc: Doc<ProfileProgram>, family: RecipeNodeId, raw: RecipeNodeId, f: F, last: Option<RecipeNodeId>) -> Option<(Doc<ProfileProgram>, RecipeNodeId)> {
        let tol = Tol::witness();
        let member = |at| viewer::combine::member_read(family, &[at]);
        let mut session = landed(doc.clone());
        let press = |session: &mut DocSession, op| {
            let out = session.perform(op);
            session.pump();
            if let Some(r) = &out.refusal {
                eprintln!("   setup {f:?} refused {}", format!("{r:?}").chars().take(200).collect::<String>());
            }
            out.made.map(|made| (session.committed_doc().clone(), made))
        };
        let family_like = |of: RecipeNodeId| {
            let read = doc.output(of, 0).expect("a body");
            viewer::world::members_of(&doc, of).is_some() && doc.yielding(read).is_some()
        };
        match f {
            F::Shell(at) => Some(common::inserted(&doc, a_shell(member(at)), tol)),
            F::Split(at) => {
                let viewer::session::ToolPlane::Read(tool) = common::cut_across(&session, raw, 0.004) else {
                    panic!("a plane read")
                };
                Some(common::inserted(&doc, Node::Split { target: member(at), tool }, tol))
            }
            F::EachShell => Some(a_shell_of_each(&doc, family)),
            F::Stack => press(&mut session, row(family, TargetAxis::Z, 2, 0.05)),
            F::RowOfLast => press(&mut session, row(last?, TargetAxis::Y, 2, 0.06)),
            F::ShellOfLast => {
                let last = last?;
                if family_like(last) {
                    Some(a_shell_of_each(&doc, last))
                } else {
                    Some(common::inserted(&doc, a_shell(BodyRead::plain(last)), tol))
                }
            }
            F::Cut(a, b) => press(&mut session, SessionOp::AddBoolean {
                spec: BooleanSpec::Subtract { from: member(a), tool: vec![member(b)] },
                relates: Vec::new(),
            }),
            F::Union(a, b) => press(&mut session, SessionOp::AddBoolean {
                spec: BooleanSpec::Union(vec![member(a), member(b)]),
                relates: Vec::new(),
            }),
        }
    }

    /// The document, the family and the features.
    pub(super) fn stand(
        at: At,
        entries: &dyn Fn(RecipeNodeId) -> Vec<Spell<Formula>>,
        features: &[F],
        slot: Slot,
    ) -> Option<(Doc<ProfileProgram>, RecipeNodeId, Vec<RecipeNodeId>)> {
        let tol = Tol::witness();
        let mut session = landed(Doc::empty_derived("review-11262", tol));
        let raw = common::xy_box_in(&mut session, SIZE);
        if at == At::World {
            session = landed(common::world_copy(session.committed_doc(), raw, tol).0);
        }
        let of = if at == At::World {
            common::world_placements(session.committed_doc(), raw)[0]
        } else {
            raw
        };
        let family = session_insert(&mut session, row(of, TargetAxis::X, 3, 0.05));
        let mut doc = session.committed_doc().clone();
        let mut nodes = Vec::new();
        for &f in features {
            let (next, node) = made(doc, family, raw, f, nodes.last().copied())?;
            doc = next;
            nodes.push(node);
        }
        match (at, slot) {
            (At::Group, _) => {
                let (next, list) = listing(&doc, entries(family));
                let (next, copy) = common::inserted(&next, common::world_place(list.into()), tol);
                doc = drawn::pinned(next, copy, &drawn::translated([0.3, 0.1, 0.0]));
                if slot == Slot::List {
                    doc = in_the_slot(&doc, copy);
                }
            }
            (At::World, Slot::List) => {
                let (next, list) = listing(&doc, entries(family));
                doc = in_the_slot(&next, list);
            }
            _ => {}
        }
        if matches!(slot, Slot::Last | Slot::First) {
            let node = if slot == Slot::Last { *nodes.last()? } else { *nodes.first()? };
            let mut session = landed(doc);
            let out = session.perform(SessionOp::AddToProduct { node, body: None });
            session.pump();
            if let Some(r) = out.refusal {
                eprintln!("   setup add refused {}", format!("{r:?}").chars().take(200).collect::<String>());
                return None;
            }
            doc = session.committed_doc().clone();
        }
        Some((doc, family, nodes))
    }

    pub(super) fn reopened(session: &DocSession) -> DocSession {
        let tol = Tol::witness();
        let text = pncad::document::save(session.committed_doc(), tol).expect("saves");
        landed(pncad::document::load(&text, tol).expect("opens"))
    }

    /// One press, told in a line; the document after it where it lands.
    pub(super) fn told(doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: Option<u32>, who: &str) -> Option<Doc<ProfileProgram>> {
        let mut session = landed(doc.clone());
        let before = vol(&session);
        let act = session.tried_out(|s| s.product_act(node, body)).answer;
        let out = session.perform(SessionOp::AddToProduct { node, body });
        session.pump();
        let label = act.as_ref().map_or("NO BUTTON".into(), |a| a.label.clone());
        let held = act.and_then(|a| a.held).map(|h| h.to_string());
        let mut flags = String::new();
        if held.is_some() != out.refusal.is_some() {
            flags += " !!BUTTON-PRESS";
        }
        if out.refusal.is_some() {
            if !session.committed_doc().bit_eq(doc) {
                flags += " !!MOVED";
            }
            eprintln!("  {who}: HELD {} ({before}){flags}", held.unwrap_or_default());
            return None;
        }
        let after = vol(&session);
        let (b, a) = (before.parse::<f64>().unwrap_or(0.0), after.parse::<f64>());
        if a.is_err() {
            flags += " !!BAD";
        }
        if a.as_ref().is_ok_and(|a| *a < b - 1e-6) {
            flags += " !!LESS";
        }
        if a.is_ok_and(|a| (a - b).abs() < 1e-6) {
            flags += " !!SAME";
        }
        let landed_doc = session.committed_doc().clone();
        if vol(&reopened(&session)) != after {
            flags += " !!REOPEN";
        }
        let again = session.tried_out(|s| s.product_act(node, body)).answer;
        if again.as_ref().is_none_or(|a| a.held.is_none()) {
            flags += &format!(" !!AGAIN[{}]", again.map(|a| a.label).unwrap_or_default());
        }
        session.perform(SessionOp::Undo);
        session.pump();
        if !session.committed_doc().bit_eq(doc) {
            flags += " !!UNDO";
        }
        eprintln!("  {who}: {before} -> {after} \"{label}\"{flags}");
        Some(landed_doc)
    }

    /// Each press on `doc`: the family, each of its members, each feature.
    pub(super) fn all(doc: &Doc<ProfileProgram>, family: RecipeNodeId, nodes: &[RecipeNodeId]) {
        for body in [None, Some(0), Some(1), Some(2)] {
            told(doc, family, body, &format!("family {body:?}"));
        }
        for (k, &node) in nodes.iter().enumerate() {
            let many = viewer::world::members_of(doc, node).map_or(1, |m| m.len());
            let two = matches!(doc.node(node), Some(Node::Split { .. }));
            told(doc, node, None, &format!("feature {k} None"));
            for body in 0..u32::try_from(if two { 2 } else { many }).unwrap_or(0) {
                if many > 1 || two {
                    told(doc, node, Some(body), &format!("feature {k} {body}"));
                }
            }
        }
    }

    /// Sets the product by presses, then presses the family and its members.
    fn after(what: &str, at: At, entries: &dyn Fn(RecipeNodeId) -> Vec<Spell<Formula>>, features: &[F], adds: &[(usize, Option<u32>)]) {
        eprintln!("== {what}: {at:?} {features:?} then added {adds:?}");
        let Some((mut doc, family, nodes)) = stand(at, entries, features, Slot::Nothing) else { return };
        for &(k, body) in adds {
            let node = if k == 9 { family } else { nodes[k] };
            let Some(next) = told(&doc, node, body, &format!("  add {k} {body:?}")) else { return };
            doc = next;
        }
        all(&doc, family, &nodes);
    }

    /// The product shows only some of what was made.
    #[test]
    fn s_partial() {
        let whole = LISTS[0].1;
        for at in [At::Alone, At::World] {
            after("one shell of three", at, &whole, &[F::EachShell], &[(0, Some(0))]);
            after("two of three", at, &whole, &[F::EachShell], &[(0, Some(0)), (0, Some(1))]);
            after("cut and shell both in", at, &whole, &[F::Cut(0, 1), F::Shell(2)], &[(0, None), (1, None)]);
            after("union and shell both in", at, &whole, &[F::Union(0, 1), F::Shell(2)], &[(0, None), (1, None)]);
            after("two shells of three", at, &whole, &[F::Shell(0), F::Shell(1), F::Shell(2)], &[(0, None), (1, None)]);
            after("one copy of a row of shells", at, &whole, &[F::EachShell, F::RowOfLast], &[(1, Some(1))]);
            after("stack, then a shell of each", at, &whole, &[F::EachShell, F::Stack], &[(1, None)]);
        }
    }

    /// The refusal's advice followed to its end: each named feature added.
    #[test]
    fn s_advice() {
        let whole = LISTS[0].1;
        let advice: &[&[(usize, Option<u32>)]] = &[&[(1, None), (0, None)], &[(0, None), (1, None)]];
        for adds in advice {
            after("advice", At::Alone, &whole, &[F::EachShell, F::Stack], adds);
            after("advice", At::Alone, &whole, &[F::Stack, F::Shell(0)], adds);
            after("advice", At::Alone, &whole, &[F::EachShell, F::Shell(0)], adds);
        }
    }

    /// Two groups list the family; a group and then a count.
    #[test]
    fn s_count() {
        for (name, entries) in &LISTS {
            for features in [&[F::EachShell][..], &[F::Stack], &[F::Shell(0), F::Shell(1)], &[F::EachShell, F::RowOfLast]] {
                let Some((doc, family, _)) = stand(At::Group, entries, features, Slot::Nothing) else { continue };
                for body in [0, 1, 2] {
                    let mut session = landed(doc.clone());
                    let out = session.perform(SessionOp::AddToProduct { node: family, body: Some(body) });
                    session.pump();
                    if out.refusal.is_some() {
                        continue;
                    }
                    let mut line = vol(&session);
                    for n in [4, 2, 1, 3] {
                        copies(&mut session, family, n);
                        line += &format!(" | {n}: {}", vol(&session));
                    }
                    eprintln!("COUNT [{name}] {features:?} [{body}]: {line}");
                }
            }
        }
    }

    /// `bolt`'s copy in `on`'s space, resting on the top of body `at` of `on`.
    fn rests(session: &mut DocSession, bolt: RecipeNodeId, on: RecipeNodeId, at: &[u32]) -> Option<RecipeNodeId> {
        let op = common::place_named(session.committed_doc(), bolt, "bolt");
        let copy = session.perform(op).made?;
        session.pump();
        let home = session.committed_doc().node_space(on)?;
        if session.committed_doc().node_space(copy) != Some(home) {
            common::into_space(session, copy, home);
            session.pump();
        }
        let top = |of: RecipeNodeId, at: Option<&[u32]>, end: &str| {
            let read = session.committed_doc().output(of, 0).expect("a body");
            let ev = session.evaluation().expect("landed");
            pncad::select::all_faces(ev, of).into_iter().find_map(|name| match at {
                None => format!("{name:?}").contains(end).then_some(name),
                Some(at) => pncad::select::member_entity(ev, read, &name)
                    .filter(|(on, of)| on == at && format!("{of:?}").contains(end))
                    .map(|(_, of)| of),
            })
        };
        let (start, end) = (top(bolt, None, "Cap(Start)")?, top(on, Some(at), "Cap(End)")?);
        common::commit_mate(session, SessionOp::AddMate {
            placement: copy,
            mate: Box::new(crate::fixture::rest(
                Operand::select(Operand::Node(bolt), vec![start]),
                Operand::select(viewer::combine::member_read(on, &at.iter().map(|&i| i64::from(i)).collect::<Vec<_>>()), vec![end]),
            )),
            values: Vec::new(),
        });
        session.pump();
        Some(copy)
    }

    /// A bolt mated to a pattern of the family, or to the family.
    #[test]
    fn s_mated() {
        let tol = Tol::witness();
        for (name, entries) in &LISTS[..2] {
            for features in [&[F::Stack][..], &[F::EachShell], &[F::Shell(0)], &[]] {
                for on_family in [true, false] {
                    if !on_family && features.is_empty() { continue }
                    let Some((doc, family, nodes)) = stand(At::Alone, entries, features, Slot::Nothing) else { continue };
                    let on = if on_family { family } else { nodes[0] };
                    let at: &[u32] = if !on_family && features == [F::Stack] { &[0, 1] } else { &[0] };
                    let mut session = landed(doc);
                    let bolt = common::xy_box_in(&mut session, [0.004, 0.004, 0.01]);
                    session.pump();
                    let Some(copy) = rests(&mut session, bolt, on, at) else {
                        eprintln!("MATED no mate: {features:?} {on_family}");
                        continue;
                    };
                    if session.run_standing().lacks(copy) {
                        eprintln!("MATED no value: {features:?} {on_family}");
                        continue;
                    }
                    for held in [true, false] {
                        eprintln!("== mated [{name}] {features:?} to the {} held {held}", if on_family { "family" } else { "feature" });
                        let (next, list) = listing(session.committed_doc(), entries(family));
                        let (next, place) = common::inserted(&next, common::world_place(list.into()), tol);
                        let next = drawn::pinned(next, place, &drawn::translated([0.3, 0.1, 0.0]));
                        let next = if held { in_the_slot(&next, place) } else { next };
                        told(&next, copy, None, "the bolt");
                        for body in [None, Some(0), Some(1)] {
                            told(&next, family, body, &format!("family {body:?}"));
                        }
                        if let Some(&node) = nodes.first() {
                            told(&next, node, None, "feature None");
                            if features != [F::Shell(0)] {
                                told(&next, node, Some(0), "feature 0");
                            }
                        }
                    }
                    eprintln!("== mated, no group {features:?} to the {}", if on_family { "family" } else { "feature" });
                    told(session.committed_doc(), copy, None, "the bolt");
                    for body in [None, Some(0), Some(1)] {
                        told(session.committed_doc(), family, body, &format!("family {body:?}"));
                    }
                }
            }
        }
    }

    /// Each feature that the refusal names, added; `split` halves have a press each.
    #[test]
    fn s_named() {
        let whole = LISTS[0].1;
        let sets: &[&[F]] = &[
            &[F::Split(0), F::Split(1), F::Split(2)],
            &[F::Split(0), F::Shell(1), F::Shell(2)],
            &[F::EachShell, F::RowOfLast],
            &[F::EachShell, F::ShellOfLast],
            &[F::Cut(0, 1), F::Cut(2, 0)],
            &[F::Shell(0), F::RowOfLast, F::Shell(1), F::Shell(2)],
        ];
        for &features in sets {
            for at in [At::Alone, At::World] {
                for grouped in [false, true] {
                    if at == At::World && features.iter().any(|f| matches!(f, F::Split(_))) { continue }
                    let Some((mut doc, family, nodes)) = stand(at, &whole, features, Slot::Nothing) else { continue };
                    if grouped {
                        // A group that lists the features, and not the family.
                        let read = |&node: &RecipeNodeId| doc.outputs(node).into_iter().map(|out| {
                            let read = BodyRead::plain(Operand::Var(out));
                            if viewer::world::members_of(&doc, node).is_some() { Spell::all(read) } else { Spell::One(read) }
                        }).collect::<Vec<_>>();
                        let entries = nodes.iter().flat_map(read).collect();
                        let (next, list) = listing(&doc, entries);
                        doc = if at == At::Alone { common::inserted(&next, common::world_place(list.into()), Tol::witness()).0 } else { next };
                    }
                    eprintln!("== named {at:?} grouped {grouped} {features:?}");
                    let mut session = landed(doc.clone());
                    let refusal = session.perform(SessionOp::AddToProduct { node: family, body: None }).refusal;
                    told(&doc, family, None, "family");
                    if let Some(Refusal::UsedUp { by, .. }) = refusal {
                        for named in by {
                            told(&doc, named.id(), None, "the feature named");
                        }
                    }
                }
            }
        }
    }

    type Lists = [(&'static str, fn(RecipeNodeId) -> Vec<Spell<Formula>>); 5];
    pub(super) const LISTS: Lists = [
        ("whole", |f| vec![cells(f, &[], &[])]),
        ("less 1", |f| vec![cells(f, &[], &[&[1]])]),
        ("0 and 2", |f| vec![one(f, &[0]), one(f, &[2])]),
        ("only 0", |f| vec![one(f, &[0])]),
        ("less 1, 1", |f| vec![cells(f, &[], &[&[1]]), one(f, &[1])]),
    ];
    pub(super) const FEATURES: &[&[F]] = &[
        &[],
        &[F::Shell(0)],
        &[F::Shell(1)],
        &[F::Shell(0), F::Shell(1)],
        &[F::Shell(0), F::Shell(1), F::Shell(2)],
        &[F::Split(0)],
        &[F::EachShell],
        &[F::Stack],
        &[F::EachShell, F::RowOfLast],
        &[F::Shell(0), F::RowOfLast],
        &[F::Stack, F::ShellOfLast],
        &[F::EachShell, F::Stack],
        &[F::EachShell, F::Shell(0)],
        &[F::Cut(0, 1)],
        &[F::Union(0, 1)],
        &[F::Union(0, 1), F::Shell(2)],
        &[F::Cut(0, 1), F::Shell(2)],
        &[F::Stack, F::Shell(0)],
    ];

    fn table(at: At, slot: Slot, lists: usize, features: std::ops::Range<usize>) {
        for (name, entries) in &LISTS[..lists] {
            for features in &FEATURES[features.clone()] {
                eprintln!("== {at:?} {slot:?} [{name}] {features:?}");
                if let Some((doc, family, nodes)) = stand(at, entries, features, slot) {
                    all(&doc, family, &nodes);
                }
            }
        }
    }
    macro_rules! tables {
        ($($name:ident: $at:ident $slot:ident $lists:literal $range:expr;)*) => {
            $(#[test] fn $name() { table(At::$at, Slot::$slot, $lists, $range); })*
        };
    }
    tables! {
        t_gn1: Group Nothing 5 0..6;
        t_gn2: Group Nothing 5 6..12;
        t_gn3: Group Nothing 5 12..18;
        t_gl1: Group List 5 0..6;
        t_gl2: Group List 5 6..12;
        t_gl3: Group List 5 12..18;
        t_an1: Alone Nothing 1 0..9;
        t_an2: Alone Nothing 1 9..18;
        t_al1: Alone Last 1 1..9;
        t_al2: Alone Last 1 9..18;
        t_af: Alone First 1 8..18;
        t_wn1: World Nothing 1 0..9;
        t_wn2: World Nothing 1 9..18;
        t_wl1: World List 5 0..6;
        t_wl2: World List 5 6..12;
        t_wl3: World List 5 12..18;
        t_wla: World Last 1 1..18;
        t_wf: World First 1 8..18;
        t_gla: Group Last 2 1..18;
    }
}
