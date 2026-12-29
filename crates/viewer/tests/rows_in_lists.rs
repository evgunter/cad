//! **A list that holds a row of a grid, in the window** (`Spell`: a key
//! shorter than a member's covers every member under it): one copy taken
//! out and put back, the family put back over its rows, a group that lists
//! one, a row brought into the world, and something made of each member.
//! Each by volume, and again after the count changes.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use crate::common::{self, drawn, len, session_insert};
use pncad::document::{
    Bodies, BodyRead, Dimension, Doc, DocEdit, Formula, Node, Operand, ProfileProgram,
    RecipeNodeId, Spell, TargetAxis, VarDecl, VarId,
};
use pncad::geom_core::Tol;
use viewer::props::SlotValue;
use viewer::session::{
    BooleanSpec, DocSession, PatternDirection, PatternRuleSpec, Refusal, SessionOp,
};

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
        value: space.into(),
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
            let (node, body) = (made, None);
            does(&mut session, SessionOp::AddToProduct { node, body });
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
    of_each(doc, of, a_shell)
}

/// `doc` with `node` of each member of `of`, in its binder, which yields it.
fn of_each(
    doc: &Doc<ProfileProgram>,
    of: RecipeNodeId,
    node: impl FnOnce(BodyRead<Formula>) -> pncad::document::AuthoredNode,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let read = doc.output(of, 0).expect("the family");
    let binder = doc.yielding(read).expect("its binder");
    let own = doc.binder_indices(binder).into_iter();
    let own = own.map(|i| Formula::var(i, Dimension::Count)).collect();
    let each = BodyRead::indexed(Operand::Var(read), own);
    let tol = Tol::witness();
    let (doc, made) = common::inserted(doc, node(each), tol);
    let yields = DocEdit::yielding_more(&doc, binder, &doc.outputs(made));
    let applied = pncad::document::apply(&doc, &yields, tol);
    (applied.expect("yields").doc, made)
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
        let (node, body) = (shell, None);
        does(&mut session, SessionOp::AddToProduct { node, body });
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
    EachMirror,
    EachSplit,
    /// A split of each shell.
    EachShellSplit,
    /// A pattern of what was made last.
    RowOfLast,
    /// A shell of each of what was made last.
    ShellOfLast,
    Union(i64, i64),
    /// The first less the second.
    Cut(i64, i64),
}

/// `made` of `family`, a pattern of the box `raw` or a grid of it, `last` the
/// feature made before it.
fn make(
    doc: &Doc<ProfileProgram>,
    (raw, family, grid): (RecipeNodeId, RecipeNodeId, bool),
    made: Made,
    last: Option<RecipeNodeId>,
) -> (Doc<ProfileProgram>, Option<RecipeNodeId>) {
    let tol = Tol::witness();
    let key = |at| if grid { vec![at, 0] } else { vec![at] };
    let member = |at| viewer::combine::member_read(family, &key(at));
    let mut session = landed(doc.clone());
    let mut press = |op| {
        let made = session_insert(&mut session, op);
        (session.committed_doc().clone(), made)
    };
    let (doc, feature) = match made {
        Made::Nothing => return (doc.clone(), None),
        Made::Shell(at) => common::inserted(doc, a_shell(member(at)), tol),
        Made::Split(at) => {
            let plane = common::cut_across(&landed(doc.clone()), raw, 0.004);
            let viewer::session::ToolPlane::Read(tool) = plane else {
                panic!("a plane read")
            };
            let target = member(at);
            common::inserted(doc, Node::Split { target, tool }, tol)
        }
        Made::EachShell => a_shell_of_each(doc, family),
        Made::EachPattern => press(row(family, TargetAxis::Z, 2, 0.05)),
        Made::EachMirror => press(SessionOp::EachMember(viewer::session::EachMember::Mirror {
            body: family.into(),
            plane: common::cut_across(&landed(doc.clone()), raw, 1.5 * SIZE[2]),
        })),
        Made::EachSplit | Made::EachShellSplit => {
            let plane = common::cut_across(&landed(doc.clone()), raw, 0.004);
            let viewer::session::ToolPlane::Read(tool) = plane else {
                panic!("a plane read")
            };
            let (doc, of) = if made == Made::EachSplit {
                (doc.clone(), family)
            } else {
                a_shell_of_each(doc, family)
            };
            of_each(&doc, of, |target| Node::Split { target, tool })
        }
        Made::ShellOfLast => a_shell_of_each(doc, last.expect("one before")),
        Made::RowOfLast => press(row(last.expect("one before"), TargetAxis::Y, 2, 0.06)),
        Made::Union(a, b) => press(SessionOp::AddBoolean {
            spec: BooleanSpec::Union(vec![member(a), member(b)]),
            relates: Vec::new(),
        }),
        Made::Cut(a, b) => press(SessionOp::AddBoolean {
            spec: BooleanSpec::Subtract {
                from: member(a),
                tool: vec![member(b)],
            },
            relates: Vec::new(),
        }),
    };
    (doc, Some(feature))
}

/// [`a_group_with`] of one feature or none.
fn a_group_of(
    entries: Option<Vec<Spell<Formula>>>,
    (grid, made, held): (bool, Made, bool),
) -> (DocSession, RecipeNodeId, Option<RecipeNodeId>) {
    let (session, family, features) = a_group_with(entries, (grid, &[made], held));
    (session, family, features.first().copied())
}

/// A family of three boxes (or a grid of three by two), with `made` made of
/// it; a group that lists `entries` of it, or no group; the product the group
/// where `held`, else nothing. The family, and the features.
fn a_group_with(
    entries: Option<Vec<Spell<Formula>>>,
    (grid, made, held): (bool, &[Made], bool),
) -> (DocSession, RecipeNodeId, Vec<RecipeNodeId>) {
    let tol = Tol::witness();
    let mut session = landed(Doc::empty_derived("a-group-of", tol));
    let raw = common::xy_box_in(&mut session, SIZE);
    let mut family = session_insert(&mut session, row(raw, TargetAxis::X, 3, 0.05));
    session.pump();
    if grid {
        family = session_insert(&mut session, row(family, TargetAxis::Y, 2, 0.04));
        session.pump();
    }
    let mut doc = session.committed_doc().clone();
    let mut features = Vec::new();
    for &made in made {
        let (next, feature) = make(&doc, (raw, family, grid), made, features.last().copied());
        doc = next;
        features.extend(feature);
    }
    let Some(entries) = entries else {
        return (landed(doc), family, features);
    };
    let (doc, list) = listing(&doc, entries);
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), tol);
    let mut doc = drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0]));
    if held {
        doc = in_the_slot(&doc, copy);
    }
    (landed(doc), family, features)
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
    // The same by a step on the way: a pattern of the family, of which each
    // copy has a shell.
    for ((name, grid, entries), count) in lists_of_some().into_iter().zip([2.0, 2.0, 3.0, 2.0, 4.0])
    {
        let made = [Made::EachPattern, Made::ShellOfLast];
        let (session, _, features) = a_group_with(Some(entries), (grid, &made, false));
        let (doc, want) = (session.committed_doc(), Some(2.0 * count * SHELL));
        an_add(
            doc,
            (features[0], None),
            want,
            &format!("{name}, the pattern"),
        );
    }
    let (mut session, family, shells) = a_group_of(None, (false, Made::EachShell, false));
    let shells = shells.expect("a feature");
    let add = |node| SessionOp::AddToProduct { node, body: None };
    let before = session.committed_doc().clone();
    let act = session.tried_out(|session| session.product_act(family, None));
    let held = act.answer.expect("the button").held.expect("held");
    assert!(held.contains("add that instead"), "{held}");
    match session.perform(add(family)).refusal {
        Some(Refusal::UsedUp(used)) => {
            let by = before.output(shells, 0).expect("the shells");
            assert_eq!(
                (used.by, used.members),
                (vec![(by, Vec::new())], Vec::new())
            );
        }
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

/// **A member asked for stays, whatever was made of the family**: a pattern of
/// its shells, a shell of one member and of another, a union of two; however
/// the list has it. What was made of the member alone does not come with it.
/// The button does not say that the pattern is replaced. Red if a shell comes
/// over its member, or in its place.
#[test]
fn a_member_asked_for_stays_beside_any_features() {
    let (_, f, _) = a_group_of(None, (false, Made::Nothing, false));
    let (each, two) = (Made::EachShell, [Made::Shell(0), Made::Shell(1)]);
    let three = [two[0], two[1], Made::Shell(2)];
    let lists = [
        ("whole", vec![cells(f, &[], &[])], 0),
        (
            "less one, and that asked for",
            vec![cells(f, &[], &[&[1]])],
            1,
        ),
        (
            "less one, and that one",
            vec![cells(f, &[], &[&[1]]), one(f, &[1])],
            0,
        ),
    ];
    for (name, entries, at) in lists {
        for (made, want) in [
            (&[each, Made::RowOfLast][..], 1.0 + 4.0 * SHELL),
            (&two, 2.0 + SHELL),
            (&three, 1.0 + 2.0 * SHELL),
            (&[Made::Union(0, 1)], 4.0),
        ] {
            let what = format!("{name}, {made:?}");
            let (session, family, _) = a_group_with(Some(entries.clone()), (false, made, false));
            let doc = session.committed_doc();
            let label = an_add(doc, (family, Some(at)), Some(want), &what);
            assert!(!label.contains("replac"), "{what}: {label}");
        }
    }
}

/// **A group that lists a pattern answers for it, whatever it has become**: of
/// one that a second pattern repeats, with a shell of each copy, an add brings
/// the shells, and of a member that one and the others' shells. Where it is
/// two versions now, the second pattern and a shell of one, the add of the
/// pattern asks which, and a member comes by itself. Red if the pattern is
/// placed once more beside its group.
#[test]
fn a_group_answers_for_its_pattern_whatever_it_has_become() {
    let (_, f, _) = a_group_of(None, (false, Made::Nothing, false));
    let lists = [
        ("whole", cells(f, &[], &[]), 3.0),
        ("less one", cells(f, &[], &[&[1]]), 2.0),
    ];
    for (name, entry, count) in lists {
        let group = |made: &[Made]| a_group_with(Some(vec![entry.clone()]), (false, made, false));
        let (session, family, _) = group(&[Made::EachPattern, Made::ShellOfLast]);
        let doc = session.committed_doc();
        // The add of the pattern brings the member left out.
        let all = Some(6.0 * SHELL);
        an_add(doc, (family, None), all, &format!("{name}, the pattern"));
        let one = Some(1.0 + 2.0 * (count - 1.0) * SHELL);
        an_add(doc, (family, Some(0)), one, &format!("{name}, a member"));

        let (mut session, family, _) = group(&[Made::EachPattern, Made::Shell(0)]);
        let doc = session.committed_doc().clone();
        let (node, body) = (family, None);
        let refusal = session
            .perform(SessionOp::AddToProduct { node, body })
            .refusal;
        let which = matches!(refusal, Some(Refusal::WhichBody { .. }));
        assert!(which, "{name}: {refusal:?}");
        assert!(session.committed_doc().bit_eq(&doc), "{name}");
        an_add(
            &doc,
            (family, Some(1)),
            Some(1.0),
            &format!("{name}, two versions"),
        );
        // In the product, a member that is there is there, by either.
        for last in [Made::ShellOfLast, Made::Shell(0)] {
            let entries = Some(vec![entry.clone()]);
            let made = [Made::EachPattern, last];
            let (session, family, _) = a_group_with(entries, (false, &made, true));
            let what = format!("{name}, {last:?}, a member that is there");
            an_add(session.committed_doc(), (family, Some(0)), None, &what);
        }
    }
}

/// **What an add of a family says where features have its members**, member by
/// member: that it is in the product where the product shows something of
/// each, and else which of them it does not have, and what has those. Each
/// that it names can be added, and then the family is in the product, with
/// nothing twice. Red if a part of what was made passes for all of it, if it
/// names one that is in, or if it sends a person to lay shells over boxes.
#[test]
fn a_used_up_family_says_which_members_are_missing() {
    let each = [Made::EachShell];
    let three = [Made::Shell(0), Made::Shell(1), Made::Shell(2)];
    let split = [Made::Split(0), Made::Shell(1), Made::Shell(2)];
    // What is added first, by its feature and body; how the refusal begins;
    // and the boxes once what it names is added.
    type Case<'a> = (&'a [Made], &'a [(usize, Option<u32>)], &'a str, f64);
    let cases: [Case<'_>; 6] = [
        (&each, &[], "each member of ", 3.0 * SHELL),
        (&each, &[(0, Some(0))], "member 1 of ", 3.0 * SHELL),
        (
            &each,
            &[(0, Some(0)), (0, Some(1))],
            "member 2 of ",
            3.0 * SHELL,
        ),
        (&three, &[], "the members of ", 3.0 * SHELL),
        (&three, &[(0, None), (1, None)], "member 2 of ", 3.0 * SHELL),
        (&split, &[(1, None)], "member 0 of ", 1.0 + 2.0 * SHELL),
    ];
    for (made, first, begins, boxes_then) in cases {
        let what = format!("{made:?}, {first:?}");
        let (mut session, family, features) = a_group_with(None, (false, made, false));
        for &(feature, body) in first {
            let node = features[feature];
            does(&mut session, SessionOp::AddToProduct { node, body });
        }
        let before = session.committed_doc().clone();
        let add = SessionOp::AddToProduct {
            node: family,
            body: None,
        };
        let act = session.tried_out(|session| session.product_act(family, None));
        let held = act
            .answer
            .expect("the button")
            .held
            .expect("held")
            .to_string();
        assert!(held.starts_with(begins), "{what}: {held}");
        assert!(held.ends_with("instead"), "{what}: {held}");
        let Some(Refusal::UsedUp(used)) = session.perform(add.clone()).refusal else {
            panic!("{what}: {held}")
        };
        assert!(session.committed_doc().bit_eq(&before), "{what}");
        for (var, keys) in &used.by {
            let node = before.operation_of(*var).expect("a feature");
            let outputs = before.outputs(node);
            let half = (outputs.len() > 1).then(|| outputs.iter().position(|out| out == var));
            let half = half.flatten().and_then(|at| u32::try_from(at).ok());
            let bodies: Vec<Option<u32>> = match &keys[..] {
                [] => vec![half],
                keys => keys.iter().map(|key| Some(key[0])).collect(),
            };
            for body in bodies {
                does(&mut session, SessionOp::AddToProduct { node, body });
            }
        }
        holds(&session, boxes_then, &what);
        let refusal = session.perform(add).refusal;
        let there = matches!(refusal, Some(Refusal::InTheProduct { .. }));
        assert!(there, "{what}: {refusal:?}");
    }
    // The product shows each box by a pattern of the pattern, so it has them,
    // whatever else was made of one; and each shell by a pattern of it.
    let of_one = [
        Made::Shell(0),
        Made::RowOfLast,
        Made::Shell(1),
        Made::Shell(2),
    ];
    let there: [(&[Made], &[usize]); 4] = [
        (&[Made::EachPattern, Made::EachShell], &[0]),
        (&[Made::EachPattern, Made::Shell(0)], &[0]),
        (&[Made::EachShell, Made::RowOfLast], &[1]),
        (&of_one, &[1, 2, 3]),
    ];
    for (made, first) in there {
        let (mut session, family, features) = a_group_with(None, (false, made, false));
        for &feature in first {
            let (node, body) = (features[feature], None);
            does(&mut session, SessionOp::AddToProduct { node, body });
        }
        let what = format!("{made:?} by its pattern");
        an_add(session.committed_doc(), (family, None), None, &what);
    }
    // The same by a group that lists the pattern of the shell, in its space.
    let (session, family, features) = a_group_with(None, (false, &of_one, false));
    let shells = [features[2], features[3]].map(|shell| Spell::One(BodyRead::plain(shell)));
    let row = Spell::all(BodyRead::plain(Operand::from(features[1])));
    let entries = std::iter::once(row).chain(shells).collect();
    let (doc, list) = listing(session.committed_doc(), entries);
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), Tol::witness());
    let doc = in_the_slot(&doc, copy);
    let doc = landed(doc).committed_doc().clone();
    an_add(&doc, (family, None), None, "by a group of what was made");
    // A pattern of the family takes no member of it: it comes in beside.
    let (session, family, _) = a_group_of(None, (false, Made::EachPattern, false));
    let label = an_add(
        session.committed_doc(),
        (family, None),
        Some(3.0),
        "beside a pattern",
    );
    assert!(label.contains("beside"), "{label}");
}

/// **A copy of each member in the world is what the product shows of it**, by
/// the shell that was made of the copy there. Red if the copies' features are
/// not read, so that the pattern comes in over them.
#[test]
fn a_family_is_there_by_its_members_world_copies() {
    let tol = Tol::witness();
    let (session, family, _) = a_group_of(None, (false, Made::Nothing, false));
    let mut doc = session.committed_doc().clone();
    let mut shells = Vec::new();
    for at in 0..3 {
        let member = viewer::combine::member_read(family, &[at]);
        let place = Node::place(member, VarId::WORLD, pncad::document::stand().bundle());
        let (next, copy) = common::inserted(&doc, place, tol);
        let shell = a_shell(BodyRead::plain(Operand::from(copy)));
        let (next, shell) = common::inserted(&next, shell, tol);
        shells.push(shell);
        doc = next;
    }
    let mut session = landed(doc);
    let add = |node| SessionOp::AddToProduct { node, body: None };
    for &shell in &shells[..2] {
        does(&mut session, add(shell));
    }
    let refusal = session.perform(add(family)).refusal;
    let Some(Refusal::UsedUp(used)) = refusal else {
        panic!("two of three: {refusal:?}")
    };
    assert_eq!(used.members, [[2]]);
    does(&mut session, add(shells[2]));
    let doc = session.committed_doc().clone();
    an_add(&doc, (family, None), None, "all three");
}

/// `bolt`, a small box, standing on member `at` of `on`: its copy there.
fn a_bolt_on(session: &mut DocSession, on: RecipeNodeId, at: &[u32]) -> RecipeNodeId {
    let bolt = common::xy_box_in(session, [0.004, 0.004, 0.01]);
    session.pump();
    let op = common::place_named(session.committed_doc(), bolt, "bolt");
    let copy = session.perform(op).made.expect("a copy");
    session.pump();
    let home = session.committed_doc().node_space(on).expect("a space");
    if session.committed_doc().node_space(copy) != Some(home) {
        common::into_space(session, copy, home);
        session.pump();
    }
    let ev = session.evaluation().expect("landed");
    let cap = |name: &dyn std::fmt::Debug, end: &str| format!("{name:?}").contains(end);
    let read = session.committed_doc().output(on, 0).expect("a body");
    let start = pncad::select::all_faces(ev, bolt).into_iter();
    let start = { start }
        .find(|name| cap(name, "Cap(Start)"))
        .expect("its foot");
    let end = pncad::select::all_faces(ev, on)
        .into_iter()
        .find_map(|name| {
            let of = pncad::select::member_entity(ev, read, &name)?;
            (of.0 == at && cap(&of.1, "Cap(End)")).then_some(of.1)
        });
    let key: Vec<i64> = at.iter().map(|&at| i64::from(at)).collect();
    let member = viewer::combine::member_read(on, &key);
    let mate = crate::fixture::rest(
        Operand::select(Operand::Node(bolt), vec![start]),
        Operand::select(member, vec![end.expect("the top")]),
    );
    let mate = SessionOp::AddMate {
        placement: copy,
        mate: Box::new(mate),
        values: Vec::new(),
    };
    common::commit_mate(session, mate);
    session.pump();
    copy
}

/// A family of three with `made` of it and a bolt: on its first member, or on
/// the feature's second. Where `held`, the product a group that lists `entry`.
fn bolted_of(
    entry: Spell<Formula>,
    made: Made,
    on_family: bool,
    held: bool,
) -> (Doc<ProfileProgram>, RecipeNodeId) {
    let (session, family, feature) = a_group_of(None, (false, made, false));
    let mut session = landed(session.committed_doc().clone());
    let (on, at): (_, &[u32]) = match feature.filter(|_| !on_family) {
        Some(feature) => (feature, &[0, 1]),
        None => (family, &[0]),
    };
    a_bolt_on(&mut session, on, at);
    let doc = session.committed_doc().clone();
    if !held {
        return (doc, family);
    }
    let (doc, list) = listing(&doc, vec![entry]);
    let (doc, copy) = common::inserted(&doc, common::world_place(list.into()), Tol::witness());
    let doc = drawn::pinned(doc, copy, &drawn::translated([0.3, 0.1, 0.0]));
    (in_the_slot(&doc, copy), family)
}

/// **What is mated to a family comes only with what it stands on**: a bolt on
/// a box that is listed joins the group, and one on a pattern that no list has
/// does not come alone; nor does one with a pattern whose members are all used
/// up. An add of one member by itself brings that one and its bolt. Red if a
/// bolt comes in standing on nothing, or if a pattern comes for its member.
#[test]
fn a_bolt_comes_with_what_it_stands_on() {
    const BOLT: f64 = 0.04;
    let (_, f, _) = a_group_of(None, (false, Made::Nothing, false));
    let whole = || cells(f, &[], &[]);
    let bolted = |made, on_family, held| bolted_of(whole(), made, on_family, held);
    let (doc, family) = bolted(Made::EachPattern, true, true);
    an_add(
        &doc,
        (family, Some(0)),
        Some(3.0 + BOLT),
        "a bolt on a listed box",
    );
    let (doc, family) = bolted(Made::EachPattern, false, true);
    an_add(&doc, (family, Some(0)), None, "a bolt on the second layer");
    let (doc, family) = bolted(Made::EachPattern, true, false);
    let label = an_add(
        &doc,
        (family, Some(0)),
        Some(1.0 + BOLT),
        "one box and its bolt",
    );
    assert!(label.contains("[0]"), "{label}");
    let (doc, family) = bolted(Made::EachShell, true, false);
    let mut session = landed(doc);
    let (node, body) = (family, None);
    let add = SessionOp::AddToProduct { node, body };
    let refusal = session.perform(add.clone()).refusal;
    assert!(matches!(refusal, Some(Refusal::UsedUp(_))), "{refusal:?}");
    // The shells of a group that has a bolt, and then the family again.
    let less_one = cells(f, &[], &[&[1]]);
    let (doc, _) = bolted_of(less_one, Made::EachShell, true, true);
    let mut session = landed(doc);
    does(&mut session, add.clone());
    holds(&session, 2.0 * SHELL + BOLT, "two shells and the bolt");
    let refusal = session.perform(add).refusal;
    let Some(Refusal::UsedUp(used)) = refusal else {
        panic!("{refusal:?}")
    };
    assert_eq!(used.members, [[1]]);
}

/// **A pattern in the world that comes in less a member says so**: the button
/// adds the rest of it, and then says of the pattern which member it lacks.
/// Red if it names the pattern alone, or if an add of a member that is there
/// is answered with another.
#[test]
fn an_add_of_the_rest_is_called_that_in_the_world() {
    let tol = Tol::witness();
    let mut session = landed(Doc::empty_derived("the-rest", tol));
    let raw = common::xy_box_in(&mut session, SIZE);
    let (doc, body) = common::world_copy(session.committed_doc(), raw, tol);
    let mut session = landed(doc);
    let family = session_insert(&mut session, row(body, TargetAxis::X, 3, 0.05));
    let doc = session.committed_doc().clone();
    let label = an_add(&doc, (family, None), Some(3.0), "with nothing made");
    assert!(!label.contains("the rest of"), "{label}");
    let bare = doc.clone();
    let member = viewer::combine::member_read(family, &[0]);
    let (doc, _) = common::inserted(&doc, a_shell(member), tol);
    let label = an_add(&doc, (family, None), Some(2.0), "with a shell of one");
    assert!(label.contains("the rest of"), "{label}");
    // Then the members there are, and the pattern lacks the one.
    let mut session = landed(doc);
    let add = SessionOp::AddToProduct {
        node: family,
        body: None,
    };
    does(&mut session, add.clone());
    let doc = session.committed_doc();
    an_add(doc, (family, Some(1)), None, "a member that is there");
    let mut session = landed(doc.clone());
    let refusal = session.perform(add).refusal;
    let Some(Refusal::UsedUp(used)) = refusal else {
        panic!("{refusal:?}")
    };
    assert_eq!(used.members, [[0]]);
    // A union of a member that is there and one that is not is named, and not
    // advised, since an add of it would have the one there twice: the member
    // by itself is.
    let union = BooleanSpec::Union(vec![
        viewer::combine::member_read(family, &[0]),
        viewer::combine::member_read(family, &[1]),
    ]);
    let mut session = landed(bare);
    let relates = Vec::new();
    let spec = union;
    session_insert(&mut session, SessionOp::AddBoolean { spec, relates });
    session.pump();
    let shell = a_shell(viewer::combine::member_read(family, &[2]));
    let (doc, _) = common::inserted(session.committed_doc(), shell, tol);
    let mut session = landed(doc);
    let (node, body) = (family, Some(0));
    does(&mut session, SessionOp::AddToProduct { node, body });
    let act = session.tried_out(|session| session.product_act(family, None));
    let held = act.answer.expect("the button").held.expect("held");
    let held = held.to_string();
    assert!(
        held.contains("Union") && held.ends_with("add those members by themselves"),
        "{held}"
    );
}

/// **An add of one body that a feature made of each member of a listed family
/// is of that one**, where the product has the group: a shell takes the place
/// of its own member, and so do the two halves of a split, by either, of a
/// box or of its shell; a
/// mirror's image and a pattern's copy take no place, and a copy that stands
/// on a member that is there is held. The button names the one. A second and
/// then all the rest come the same way. Red if the others go with it, or if a
/// member stays under what was made of it.
#[test]
fn an_add_of_one_made_body_is_of_its_own_member() {
    for ((name, grid, entries), count) in lists_of_some().into_iter().zip([2.0, 2.0, 3.0, 2.0, 4.0])
    {
        for made in [
            Made::EachShell,
            Made::EachSplit,
            Made::EachShellSplit,
            Made::EachMirror,
            Made::EachPattern,
        ] {
            let what = |press| format!("{name}, {made:?}, {press}");
            let (session, _, feature) = a_group_of(Some(entries.clone()), (grid, made, true));
            let feature = feature.expect("a feature");
            let doc = session.committed_doc();
            let first = match made {
                Made::EachShell | Made::EachShellSplit => Some(count - 1.0 + SHELL),
                Made::EachSplit => Some(count),
                Made::EachMirror => Some(count + 1.0),
                _ => None,
            };
            let label = an_add(doc, (feature, Some(0)), first, &what("the first"));
            let one = if grid { "[0, 0]" } else { "[0]" };
            assert!(
                first.is_none() || label.contains(one),
                "{}: {label}",
                what("the first")
            );
            if first.is_some() {
                let after = after_adds(doc, &[(feature, Some(0))]);
                assert_eq!(
                    said_wrong(doc, &after, &label),
                    None,
                    "{}",
                    what("the first")
                );
            }
            if matches!(made, Made::EachSplit | Made::EachShellSplit) {
                an_add(doc, (feature, Some(1)), first, &what("the other half"));
            }
            if made == Made::EachPattern {
                an_add(
                    doc,
                    (feature, Some(1)),
                    Some(count + 1.0),
                    &what("the second"),
                );
            }
            if name != "whole" || !matches!(made, Made::EachShell | Made::EachMirror) {
                continue;
            }
            let mut session = landed(doc.clone());
            let add = |body| SessionOp::AddToProduct {
                node: feature,
                body,
            };
            for (body, boxes_of_it) in [(Some(2), 1.0), (Some(0), 2.0), (None, 3.0)] {
                does(&mut session, add(body));
                let want = match made {
                    Made::EachShell => 3.0 - boxes_of_it + boxes_of_it * SHELL,
                    _ => 3.0 + boxes_of_it,
                };
                holds(&session, want, &what("one after another"));
            }
            let refusal = session.perform(add(Some(0))).refusal;
            assert!(
                matches!(refusal, Some(Refusal::InTheProduct { .. })),
                "{refusal:?}"
            );
        }
    }
}

/// **Where the product does not have the group yet**, an add of one shell
/// brings the group as it is now, a shell for each member; an image is of no
/// group that its original is in, and comes alone, or with no more than the
/// others of its mirror. An add of the family, or of a member, brings no
/// image. Red if an image takes its original's place.
#[test]
fn an_image_comes_alone_and_takes_no_place() {
    let whole = lists_of_some()
        .into_iter()
        .find(|(name, ..)| *name == "whole");
    let (_, _, entries) = whole.expect("the list");
    let group = |made, held| a_group_of(Some(entries.clone()), (false, made, held));
    let (session, _, shells) = group(Made::EachShell, false);
    let shells = shells.expect("a feature");
    let all = Some(3.0 * SHELL);
    an_add(session.committed_doc(), (shells, Some(1)), all, "one shell");

    let (session, family, images) = group(Made::EachMirror, false);
    let (doc, images) = (session.committed_doc(), images.expect("a feature"));
    let label = an_add(doc, (images, Some(1)), Some(1.0), "one image");
    assert!(label.contains("Mirror[1]"), "{label}");
    an_add(doc, (images, None), Some(3.0), "the images");
    for body in [None, Some(1)] {
        let label = an_add(doc, (family, body), Some(3.0), "the originals");
        assert!(!label.contains("Mirror"), "{label}");
    }
    let (session, family, images) = group(Made::EachMirror, true);
    let (doc, images) = (session.committed_doc(), images.expect("a feature"));
    an_add(
        doc,
        (images, None),
        Some(6.0),
        "the images beside their originals",
    );
    an_add(doc, (family, None), None, "the originals, there");
}

/// **The button says what goes from the product, and what comes, once each**:
/// a shell takes the place of its member, of a list that has the family whole,
/// less a member, and one by one; a union takes the place of two that two
/// entries have. By the words and by volume. Red if a member goes unsaid, or
/// if one union is named twice.
#[test]
fn a_button_says_what_goes_from_the_product() {
    let (_, f, _) = a_group_of(None, (false, Made::Nothing, false));
    let (less, alone) = (cells(f, &[], &[&[1]]), |at| one(f, &[at]));
    let (shell, union) = (Made::Shell(0), Made::Union(0, 1));
    let of_one = "replace the pattern of Extrude[0] with Shell in the product";
    let of_two = "replace the pattern of Extrude[0] and the pattern of Extrude[1] with Union";
    let cases = [
        (vec![cells(f, &[], &[])], shell, 2.0 + SHELL, of_one),
        (vec![less.clone()], shell, 1.0 + SHELL, of_one),
        (vec![alone(0), alone(2)], shell, 1.0 + SHELL, of_one),
        (vec![less, alone(1)], union, 3.0, of_two),
        (vec![cells(f, &[], &[])], union, 3.0, of_two),
    ];
    for (entries, made, want, says) in cases {
        let what = format!("{entries:?}, {made:?}");
        let (session, _, feature) = a_group_of(Some(entries), (false, made, true));
        let feature = feature.expect("a feature");
        let label = an_add(session.committed_doc(), (feature, None), Some(want), &what);
        assert!(label.contains(says), "{label}, not {says}");
        assert_eq!(
            label.matches("Shell").count() + label.matches("Union").count(),
            2,
            "{label}"
        );
    }
}

/// `doc` after an add of each of `adds`.
fn after_adds(
    doc: &Doc<ProfileProgram>,
    adds: &[(RecipeNodeId, Option<u32>)],
) -> Doc<ProfileProgram> {
    let mut session = landed(doc.clone());
    for &(node, body) in adds {
        does(&mut session, SessionOp::AddToProduct { node, body });
    }
    session.committed_doc().clone()
}

/// Which members an add of all of `family` to `doc` says are used by what the
/// product does not have, and how it says it; none where it says that the
/// family is there.
fn said_missing(
    doc: &Doc<ProfileProgram>,
    family: RecipeNodeId,
    what: &str,
) -> Option<(Box<viewer::group::UsedOutside>, String)> {
    let mut session = landed(doc.clone());
    let act = session.tried_out(|session| session.product_act(family, None));
    let why = act
        .answer
        .expect("the button")
        .held
        .map(|why| why.to_string());
    let add = SessionOp::AddToProduct {
        node: family,
        body: None,
    };
    let refusal = session.perform(add).refusal;
    assert!(session.committed_doc().bit_eq(doc), "{what}: nothing moves");
    match refusal {
        Some(Refusal::UsedUp(used)) => Some((used, why.expect("why it is held"))),
        Some(Refusal::InTheProduct { .. }) => None,
        other => panic!("{what}: {other:?}"),
    }
}

/// **What the product shows of a member is read from every group that it has**:
/// a shell added by itself and a box beside it are two groups, and what the add
/// of the pattern says is of both. What is made last of each member that is
/// missing is named, and the add of it brings those and no other. Red if one
/// group answers.
#[test]
fn each_group_of_the_product_shows_its_members() {
    let (session, f, made) = a_group_with(None, (false, &[Made::EachShell], false));
    let shell = made[0];
    let adds = [(shell, Some(1)), (f, Some(0)), (f, None)];
    let doc = after_adds(session.committed_doc(), &adds);
    holds(&landed(doc.clone()), 2.0 * SHELL, "shells 0 and 1");
    let (used, _) = said_missing(&doc, f, "shells 0 and 1").expect("one is missing");
    assert_eq!(used.members, [[2]]);
    assert_eq!(used.by.len(), 1);
    assert_eq!(used.by[0].1, [[2]]);
    let doc = after_adds(&doc, &[(shell, Some(2))]);
    holds(&landed(doc.clone()), 3.0 * SHELL, "each shell once");
    assert_eq!(said_missing(&doc, f, "each shell"), None);

    // What shows a member is what is named: the pattern whose copy it is.
    let layers = [Made::EachPattern];
    let (session, f, made) = a_group_with(None, (false, &layers, false));
    let doc = after_adds(session.committed_doc(), &[(made[0], None)]);
    let act = landed(doc).tried_out(|session| session.product_act(f, Some(0)));
    let held = act.answer.expect("the button").held.expect("it is there");
    let says = "the pattern of the pattern of Extrude is in the product already";
    assert_eq!(held.to_string(), says);
}

/// **Nothing stands twice by an add of a pattern, or of a member that is
/// there**: where the shells are in and a box is asked for beside them, the box
/// is not swapped for a shell that the product has; nor for a row of shells
/// whose first is one. Where a second pattern has shells, a member that a group
/// shows is there still. Red if any of these lands.
#[test]
fn nothing_stands_twice_by_an_add() {
    let (session, f, made) = a_group_with(None, (false, &[Made::EachShell], false));
    let doc = session.committed_doc();
    for adds in [
        vec![(made[0], None), (f, Some(1))],
        vec![(made[0], Some(2)), (f, Some(1)), (made[0], None)],
    ] {
        let doc = after_adds(doc, &adds);
        an_add(&doc, (f, None), None, "a box beside each shell");
    }

    let shells = [Made::Shell(1), Made::RowOfLast, Made::EachShell];
    let (session, f, made) = a_group_with(None, (false, &shells, false));
    let doc = after_adds(session.committed_doc(), &[(made[0], None), (f, Some(1))]);
    let (used, _) = said_missing(&doc, f, "a row of a shell").expect("two are missing");
    assert_eq!(used.members, [[0], [2]]);

    let f_whole = |f| vec![cells(f, &[], &[])];
    let of_a_row = |f| vec![cells(f, &[0], &[])];
    let each = [Made::EachPattern, Made::ShellOfLast];
    let of_one = [Made::EachPattern, Made::Shell(0)];
    let (_, g, _) = a_group_of(None, (true, Made::Nothing, false));
    for (grid, entries, made, members) in [
        (false, f_whole(f), &each, &[0, 1, 2][..]),
        (false, f_whole(f), &of_one, &[0, 1, 2]),
        (true, of_a_row(g), &each, &[0, 1]),
    ] {
        let (session, family, _) = a_group_with(Some(entries), (grid, made, true));
        for &at in members {
            let what = format!("member {at}, {made:?}, a grid: {grid}");
            an_add(session.committed_doc(), (family, Some(at)), None, &what);
        }
    }

    // A group of the shells and of a pattern of them has shell 0 by its copy.
    let shells = [Made::EachShell, Made::RowOfLast];
    let (_, _, made) = a_group_with(None, (false, &shells, false));
    let entries = vec![cells(made[0], &[], &[]), cells(made[1], &[], &[])];
    let (session, _, made) = a_group_with(Some(entries), (false, &shells, false));
    let doc = session.committed_doc();
    let add = (made[0], Some(0));
    an_add(doc, add, Some(6.0 * SHELL), "a shell and a pattern of them");
    // One that lists box 0 gets the row that takes its place.
    let (session, _, made) = a_group_with(Some(vec![one(f, &[0])]), (false, &shells, true));
    let add = (made[0], Some(0));
    let doc = session.committed_doc();
    an_add(doc, add, Some(2.0 * SHELL), "a row of shells for one box");
}

/// **A step on the way to what comes is not named**: of a pattern whose copies
/// all have shells, for the pattern that a group lists. Red if the button says
/// that the copies come.
#[test]
fn a_button_does_not_name_a_step_that_stays_out() {
    let (_, f, _) = a_group_of(None, (false, Made::Nothing, false));
    let made = [Made::EachPattern, Made::ShellOfLast];
    let whole = vec![cells(f, &[], &[])];
    let (session, f, _) = a_group_with(Some(whole), (false, &made, true));
    let doc = session.committed_doc();
    let label = an_add(doc, (f, None), Some(6.0 * SHELL), "a shell of each copy");
    let says = "Place Shell into the world and replace the pattern of Extrude with Shell";
    assert!(label.starts_with(says), "{label}");
}

/// **A member that is only cut away with is in nothing**: the add of the pattern
/// says what cuts with it, and that it is to be added by itself, and that add
/// brings it. Red if what is cut with it counts for it.
#[test]
fn a_cuts_tool_is_not_in_the_product() {
    let made = [Made::Cut(0, 1), Made::Shell(2)];
    let (session, f, made) = a_group_with(None, (false, &made, false));
    let doc = session.committed_doc();
    let (used, _) = said_missing(doc, f, "nothing in").expect("missing");
    assert_eq!(
        (&used.members[..], used.cut.len()),
        (&[vec![0], vec![2]][..], 1)
    );
    let doc = after_adds(doc, &[(made[0], None), (made[1], None)]);
    let (used, why) = said_missing(&doc, f, "the cut and the shell").expect("the tool");
    assert!(used.by.is_empty(), "{used:?}");
    assert_eq!(used.cut[0].1, [[1]]);
    let says = "is cut away in Subtract: add that member by itself";
    assert!(why.ends_with(says), "{why}");
    let doc = after_adds(&doc, &[(f, Some(1))]);
    holds(&landed(doc.clone()), 2.0 + SHELL, "the tool by itself");
    assert_eq!(said_missing(&doc, f, "all three"), None);
}

/// **An add that would have a box there twice is not advised**: of a pattern
/// whose first layer stands on boxes in the product, what has its members is
/// said, and nothing more. Red if a next step is named.
#[test]
fn no_add_is_advised_where_any_has_a_box_twice() {
    let tol = Tol::witness();
    let mut session = landed(Doc::empty_derived("on-the-boxes", tol));
    let raw = common::xy_box_in(&mut session, SIZE);
    let (doc, body) = common::world_copy(session.committed_doc(), raw, tol);
    let mut session = landed(doc);
    let family = session_insert(&mut session, row(body, TargetAxis::X, 3, 0.05));
    let layers = session_insert(&mut session, row(family, TargetAxis::Z, 2, 0.05));
    let (doc, _) = a_shell_of_each(session.committed_doc(), layers);
    let (_, why) = said_missing(&doc, layers, "nothing in").expect("the shells");
    assert!(why.ends_with("does not have: add that instead"), "{why}");
    let doc = after_adds(&doc, &[(family, None)]);
    holds(&landed(doc.clone()), 3.0, "the boxes");
    let (used, why) = said_missing(&doc, layers, "the boxes in").expect("the shells");
    assert!(used.stands && why.ends_with("does not have"), "{why}");
}

/// The members of each family of `doc`, by the family's name; none where two
/// nodes that are not alike have one name.
fn members_by_name(doc: &Doc<ProfileProgram>) -> Option<BTreeMap<String, Vec<String>>> {
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for node in doc.ids() {
        for var in doc.outputs(node) {
            if !viewer::lists::is_a_family(doc, var) {
                continue;
            }
            let name = viewer::group::named(doc, &[var]);
            let keys = viewer::world::members_of(doc, node)?;
            let member = |key: &Vec<i64>| {
                let key: Vec<String> = key.iter().map(i64::to_string).collect();
                format!("{name}[{}]", key.join(", "))
            };
            let members: Vec<String> = keys.iter().map(member).collect();
            if found.insert(name, members).is_some() {
                return None;
            }
        }
    }
    let alone = |node: &RecipeNodeId| {
        let vars = doc.outputs(*node).into_iter();
        let alone = vars.filter(|&var| !viewer::lists::is_a_family(doc, var));
        alone
            .map(|var| viewer::group::named(doc, &[var]))
            .collect::<Vec<_>>()
    };
    let both = doc
        .ids()
        .iter()
        .flat_map(alone)
        .any(|name| found.contains_key(&name));
    (!both).then_some(found)
}

/// What the product of `doc` shows, by name and how often: each body, and each
/// member of a family; under its own list and every group's, a copy in the
/// world by what it is of.
fn shown_by_name(doc: &Doc<ProfileProgram>) -> BTreeMap<String, usize> {
    let mut found = BTreeMap::new();
    let mut next = vec![(RecipeNodeId::WORLD, viewer::lists::of_the_product(doc))];
    while let Some((list, entries)) = next.pop() {
        for entry in &entries {
            let mut var = entry.var();
            let one = (list, std::slice::from_ref(entry));
            let is_it = |held| held == entry.var();
            let shown = viewer::lists::members_shown(doc, one, var, &is_it);
            let copied = |var| doc.operation_of(var).and_then(|at| doc.copied_read(at));
            while doc.space_of(var) == Some(VarId::WORLD)
                && let Some(of) = copied(var).map(|of| doc.through_sources(of).read)
                && viewer::lists::member_count(doc, of) == viewer::lists::member_count(doc, var)
            {
                var = of;
            }
            let node = doc.operation_of(var).expect("made by a node");
            if matches!(doc.node(node), Some(Node::Assemble { .. })) {
                next.push((node, viewer::lists::entries(doc, node)));
                continue;
            }
            let name = viewer::group::named(doc, &[var]);
            let names = match shown {
                Some((_, shown)) => {
                    let keys = viewer::world::members_of(doc, node).expect("a family");
                    let keys = (0u32..).zip(keys).filter(|(at, _)| shown.contains(at));
                    let of = |key: Vec<i64>| {
                        let key: Vec<String> = key.iter().map(i64::to_string).collect();
                        format!("{name}[{}]", key.join(", "))
                    };
                    keys.map(|(_, key)| of(key)).collect()
                }
                None => vec![name],
            };
            for name in names {
                *found.entry(name).or_default() += 1;
            }
        }
    }
    found
}

/// The bodies that `said` lists, "A, B[1] and C but C[0] and C[2]", each member
/// of a family by itself.
fn listed_by_name(said: &str, members: &BTreeMap<String, Vec<String>>) -> Vec<String> {
    // The comma of a key is no comma of the list.
    let (mut items, mut item, mut depth) = (Vec::new(), String::new(), 0);
    for word in said.split_inclusive(' ') {
        depth += word.matches('[').count();
        depth -= word.matches(']').count();
        if depth == 0 && (word == "and " || word == "with ") {
            items.push(std::mem::take(&mut item));
        } else if depth == 0 && word.ends_with(", ") {
            item += word.trim_end_matches(", ");
            items.push(std::mem::take(&mut item));
        } else {
            item += word;
        }
    }
    items.push(item);
    let mut found: Vec<String> = Vec::new();
    // The family whose members are being left out.
    let mut but: Option<String> = None;
    for item in items {
        let item = item.trim();
        let (item, out) = match item.split_once(" but ") {
            Some((family, out)) => (family, Some(out)),
            None => (item, None),
        };
        let of_it = but.as_ref().is_some_and(|but| {
            item.strip_prefix(&**but)
                .is_some_and(|rest| rest.starts_with('['))
        });
        if of_it {
            found.retain(|held| held != item);
            continue;
        }
        but = out.map(|_| item.to_owned());
        match members.get(item) {
            Some(members) => found.extend(members.iter().cloned()),
            None => found.push(item.to_owned()),
        }
        if let Some(out) = out {
            found.retain(|held| held != out);
        }
    }
    found.retain(|name| !name.is_empty());
    found
}

/// **Whether the button `label` names what its press does**, from the product of
/// `before` to that of `after`: each body that it says comes is there and was
/// not, and each such body is named; and so for each that goes. What it says
/// wrong, else `None`; `None` too where two bodies have one name that are not
/// alike.
fn said_wrong(
    before: &Doc<ProfileProgram>,
    after: &Doc<ProfileProgram>,
    label: &str,
) -> Option<String> {
    let members = members_by_name(before)?;
    let (had, has) = (shown_by_name(before), shown_by_name(after));
    let more = |a: &BTreeMap<String, usize>, b: &BTreeMap<String, usize>| {
        let of = |name: &String| b.get(name).copied().unwrap_or(0);
        let more = a.iter().filter(|(name, many)| **many > of(name));
        let more = more.map(|(name, many)| (name.clone(), many - of(name)));
        more.collect::<BTreeMap<String, usize>>()
    };
    let (comes, goes) = (more(&has, &had), more(&had, &has));
    let label = label.split(" beside ").next().unwrap_or(label);
    // Of one body that stands in the world, the button is short.
    if label == "Add to the product" {
        return None;
    }
    // A pattern goes into the world whole, for one member of it too.
    let moves = label.starts_with("Move ");
    if let Some(rest) = label.strip_prefix("Add the rest of ") {
        let family = rest.split(" to the product").next().unwrap_or(rest);
        let of = members.get(family)?;
        let right =
            goes.is_empty() && !comes.is_empty() && comes.keys().all(|name| of.contains(name));
        return (!right).then(|| format!("{label}: comes {comes:?}, goes {goes:?}"));
    }
    let label = label
        .replacen("Add ", "add ", 1)
        .replacen("Replace ", "replace ", 1);
    let (placed, then) = match label.split_once(" into the world and ") {
        Some((placed, then)) => (placed.split_once(' ')?.1, then),
        None => ("", &label[..]),
    };
    let then = &then.replace("those", placed)[..];
    let placed = listed_by_name(placed, &members);
    let (added, swapped) = match then.split_once(" the product") {
        Some((acts, rest)) if acts.starts_with("replace ") => ("", (acts, rest)),
        Some((acts, rest)) => (acts, ("", rest)),
        None => return Some(format!("{label}: of no product")),
    };
    let added = match added.strip_prefix("add ") {
        Some("to") => placed.clone(),
        Some(added) => listed_by_name(added.strip_suffix(" to")?, &members),
        None => Vec::new(),
    };
    let swapped = match swapped {
        ("", rest) => rest
            .split_once(", replacing ")
            .map_or("", |(_, swapped)| swapped),
        (acts, _) => acts.strip_prefix("replace ")?.strip_suffix(" in")?,
    };
    let swapped = listed_by_name(swapped, &members);
    let many = |said: &[String], name: &String| said.iter().filter(|said| *said == name).count();
    let named =
        |(name, times): (&String, &usize)| many(&added, name) + many(&swapped, name) >= *times;
    let right = comes.iter().all(named)
        && goes.iter().all(|(name, _)| swapped.contains(name))
        && added
            .iter()
            .chain(placed.iter().filter(|_| !moves))
            .all(|name| comes.contains_key(name))
        && swapped
            .iter()
            .all(|name| comes.contains_key(name) || !has.contains_key(name));
    (!right).then(|| format!("{label}: comes {comes:?}, goes {goes:?}"))
}

/// **A button names what its press brings and what it takes out, and nothing
/// else**: for lists of a pattern, in the product and not, and of a row of a
/// grid, with nothing, one or several features made of it, each press on the
/// pattern, on each member and on each feature. Red if the words are of the
/// family where what was made of it comes, of members that stay out, or of a
/// body that is there already.
#[test]
fn a_button_names_what_its_press_brings() {
    let (_, f, _) = a_group_of(None, (false, Made::Nothing, false));
    let (_, g, _) = a_group_of(None, (true, Made::Nothing, false));
    let lists = [
        (false, vec![cells(f, &[], &[])]),
        (false, vec![cells(f, &[], &[&[1]])]),
        (true, vec![cells(g, &[0], &[])]),
    ];
    let features: [&[Made]; 6] = [
        &[],
        &[Made::Split(0)],
        &[Made::Union(0, 1), Made::Shell(2)],
        &[Made::EachShell],
        &[Made::EachPattern],
        &[Made::EachPattern, Made::ShellOfLast],
    ];
    let mut read = 0;
    for (grid, entries) in lists {
        for made in features {
            for held in [false, true] {
                let what = format!("{entries:?}, {made:?}, held: {held}");
                let (session, family, made) =
                    a_group_with(Some(entries.clone()), (grid, made, held));
                let doc = session.committed_doc();
                let presses = [None, Some(0), Some(1)].map(|body| (family, body));
                let presses = presses.into_iter().chain(made.iter().map(|&at| (at, None)));
                for (node, body) in presses {
                    let mut session = landed(doc.clone());
                    let act = session.tried_out(|session| session.product_act(node, body));
                    // A split has a button for each half, and none for both.
                    let Some(label) = act.answer.map(|act| act.label) else {
                        continue;
                    };
                    let add = SessionOp::AddToProduct { node, body };
                    if session.perform(add).refusal.is_some() {
                        continue;
                    }
                    assert!(members_by_name(doc).is_some(), "{what}: one name for two");
                    let wrong = said_wrong(doc, session.committed_doc(), &label);
                    assert_eq!(wrong, None, "{what}, {body:?}");
                    read += 1;
                }
            }
        }
    }
    assert!(read > 100, "{read} presses that land");

    // The member that the list takes back is placed, and the pattern is added.
    let less = vec![cells(f, &[], &[&[1]])];
    let (session, f, _) = a_group_of(Some(less), (false, Made::Nothing, false));
    let label = an_add(session.committed_doc(), (f, None), Some(3.0), "all three");
    let says = "Place the pattern of Extrude[1] into the world and add the pattern of Extrude to the product";
    assert_eq!(label, says);
    // Of a pattern that does not come itself, nothing is said to stand beside.
    let made = [Made::EachPattern, Made::ShellOfLast];
    let whole = vec![cells(f, &[], &[])];
    let (session, f, _) = a_group_with(Some(whole), (false, &made, false));
    let doc = session.committed_doc();
    let label = an_add(doc, (f, None), Some(6.0 * SHELL), "a shell of each copy");
    assert!(!label.contains(" beside "), "{label}");
    let label = an_add(
        doc,
        (f, Some(0)),
        Some(1.0 + 4.0 * SHELL),
        "box 0 and shells",
    );
    assert!(label.contains(" beside "), "{label}");
}

/// **A box in a union that the product has is not brought again by another
/// union of it**: with a union of 0 and 1 in, and box 2 beside it, an add of
/// the pattern does not swap box 2 for a union of 2 and 0. Red if it does.
#[test]
fn a_union_does_not_bring_a_box_that_another_has() {
    let unions = [Made::Union(2, 0), Made::Union(0, 1)];
    for (made, first) in [(unions, 1), ([unions[1], unions[0]], 0)] {
        let (session, f, made) = a_group_with(None, (false, &made, false));
        let adds = [(made[first], None), (f, Some(2))];
        let doc = after_adds(session.committed_doc(), &adds);
        holds(&landed(doc.clone()), 3.0, "a union and a box");
        an_add(&doc, (f, None), None, "each box is there");
    }
}

/// **A member goes out of the group that shows it**: with shell 1 in by one
/// group and shell 0 by another, each is taken out by itself, and the other
/// stays. Red if one group answers for both.
#[test]
fn a_member_is_taken_out_of_the_group_that_shows_it() {
    let (session, f, made) = a_group_with(None, (false, &[Made::EachShell], false));
    let shell = made[0];
    let adds = [(shell, Some(1)), (f, Some(0)), (f, None)];
    let doc = after_adds(session.committed_doc(), &adds);
    for at in [0, 1] {
        let mut session = landed(doc.clone());
        let body = Some(at);
        does(
            &mut session,
            SessionOp::TakeFromProduct { node: shell, body },
        );
        holds(&session, SHELL, "one shell is left");
        let doc = session.committed_doc();
        an_add(doc, (shell, Some(1 - at)), None, "the other is there");
        an_add(doc, (shell, body), Some(2.0 * SHELL), "and it comes back");
    }
}

/// **One made body that is there is in already, and moves no other**, and a copy
/// comes by itself whatever is made of the copies: a shell takes its box's
/// place also as the first of a row of shells. Each is added to a group of three
/// boxes in the product, and asked for again. Red if the second press lands, or
/// if a box stays under what stands for its shell.
#[test]
fn one_made_body_that_is_there_is_held() {
    let (_, f, _) = a_group_of(None, (false, Made::Nothing, false));
    let shelled = 2.0 + SHELL;
    let cases: [(&[Made], usize, u32, f64); 6] = [
        (&[Made::EachShell], 0, 1, shelled),
        (&[Made::EachPattern], 0, 1, 4.0),
        (&[Made::EachPattern, Made::ShellOfLast], 0, 1, 4.0),
        (&[Made::EachShell, Made::RowOfLast], 1, 0, shelled),
        (&[Made::EachShell, Made::RowOfLast], 1, 1, 3.0 + SHELL),
        (&[Made::Shell(0), Made::RowOfLast], 1, 0, shelled),
    ];
    for (made, of, at, want) in cases {
        let what = format!("{made:?}, {at} of {of}");
        let whole = vec![cells(f, &[], &[])];
        let (session, _, made) = a_group_with(Some(whole), (false, made, true));
        let doc = after_adds(session.committed_doc(), &[(made[of], Some(at))]);
        holds(&landed(doc.clone()), want, &what);
        an_add(&doc, (made[of], Some(at)), None, &what);
    }
}

/// **The advice of a held add, followed to its end, has no body twice**: where a
/// shell of one box has a row of it, beside a shell of each. Red if an add of
/// one shell brings the others.
#[test]
fn an_advised_shell_comes_without_the_others() {
    let shells = [Made::Shell(1), Made::RowOfLast, Made::EachShell];
    let (session, f, made) = a_group_with(None, (false, &shells, false));
    let each = made[2];
    let doc = after_adds(session.committed_doc(), &[(made[0], None), (f, Some(1))]);
    holds(&landed(doc.clone()), 1.0 + SHELL, "a shell and its box");
    let (used, _) = said_missing(&doc, f, "two missing").expect("two are");
    assert_eq!(used.members, [[0], [2]]);
    let mut doc = doc;
    for (at, want) in [(0, 1.0 + 2.0 * SHELL), (2, 1.0 + 3.0 * SHELL)] {
        doc = after_adds(&doc, &[(each, Some(at))]);
        holds(&landed(doc.clone()), want, "one shell more");
    }
    assert_eq!(said_missing(&doc, f, "each is there"), None);
}

#[cfg(test)]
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
            Err(e) => format!(
                "NO PRODUCT {}",
                format!("{e:?}").chars().take(60).collect::<String>()
            ),
            Ok(body) if body.points().next().is_none() => "empty".into(),
            Ok(body) => {
                let body = topo::Built::of(pncad::topo::Body::clone(&body));
                match pncad::topo::finish(body, tol) {
                    Err(e) => format!(
                        "OPEN {}",
                        format!("{e:?}").chars().take(60).collect::<String>()
                    ),
                    Ok(b) => format!(
                        "{:.3}",
                        1e6 * pncad::topo::test_support::pinned_volume("m", &b, tol).volume / 4.0
                    ),
                }
            }
        }
    }

    pub(super) fn made(
        doc: Doc<ProfileProgram>,
        family: RecipeNodeId,
        raw: RecipeNodeId,
        f: F,
        last: Option<RecipeNodeId>,
    ) -> Option<(Doc<ProfileProgram>, RecipeNodeId)> {
        let tol = Tol::witness();
        let member = |at| viewer::combine::member_read(family, &[at]);
        let mut session = landed(doc.clone());
        let press = |session: &mut DocSession, op| {
            let out = session.perform(op);
            session.pump();
            if let Some(r) = &out.refusal {
                eprintln!(
                    "   setup {f:?} refused {}",
                    format!("{r:?}").chars().take(200).collect::<String>()
                );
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
                let viewer::session::ToolPlane::Read(tool) =
                    common::cut_across(&session, raw, 0.004)
                else {
                    panic!("a plane read")
                };
                Some(common::inserted(
                    &doc,
                    Node::Split {
                        target: member(at),
                        tool,
                    },
                    tol,
                ))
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
            F::Cut(a, b) => press(
                &mut session,
                SessionOp::AddBoolean {
                    spec: BooleanSpec::Subtract {
                        from: member(a),
                        tool: vec![member(b)],
                    },
                    relates: Vec::new(),
                },
            ),
            F::Union(a, b) => press(
                &mut session,
                SessionOp::AddBoolean {
                    spec: BooleanSpec::Union(vec![member(a), member(b)]),
                    relates: Vec::new(),
                },
            ),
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
            let (next, node) = made(doc, family, of, f, nodes.last().copied())?;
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
            let node = if slot == Slot::Last {
                *nodes.last()?
            } else {
                *nodes.first()?
            };
            let mut session = landed(doc);
            let out = session.perform(SessionOp::AddToProduct { node, body: None });
            session.pump();
            if let Some(r) = out.refusal {
                eprintln!(
                    "   setup add refused {}",
                    format!("{r:?}").chars().take(200).collect::<String>()
                );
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

    /// How many corners of the product stand on another: a body there twice, or
    /// a feature of a body over that body.
    fn twice(session: &DocSession) -> usize {
        let Some((doc, ev)) = session.landed_pair() else {
            return 0;
        };
        if doc.product().is_none() {
            return 0;
        }
        let Ok(body) = pncad::document::product(doc, ev, Tol::witness()) else {
            return 0;
        };
        let mut seen = BTreeSet::new();
        let at = body
            .vertex_points()
            .map(|(_, p)| format!("{p:.7?}").replace("-0.0000000", "0.0000000"));
        at.filter(|p| !seen.insert(p.clone())).count()
    }

    /*FOLLOW*/
    /// What the refusal names, added to its end; then the family again.
    fn followed(doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: Option<u32>) -> String {
        let mut session = landed(doc.clone());
        let op = SessionOp::AddToProduct { node, body };
        let Some(Refusal::UsedUp(used)) = session.perform(op.clone()).refusal else {
            return String::new();
        };
        if used.doubles {
            return " | no advice".into();
        }
        let mut line = String::from(" | followed:");
        for (var, keys) in &used.by {
            let Some(node) = doc.operation_of(*var) else {
                return " !!NONODE".into();
            };
            let outputs = doc.outputs(node);
            let half = if outputs.len() > 1 {
                outputs
                    .iter()
                    .position(|out| out == var)
                    .and_then(|at| u32::try_from(at).ok())
            } else {
                None
            };
            let members = viewer::world::members_of(doc, node).unwrap_or_default();
            let bodies: Vec<Option<u32>> = if keys.is_empty() {
                vec![half]
            } else {
                keys.iter()
                    .map(|key| {
                        let key: Vec<i64> = key.iter().map(|&k| i64::from(k)).collect();
                        members
                            .iter()
                            .position(|m| *m == key)
                            .and_then(|at| u32::try_from(at).ok())
                    })
                    .collect()
            };
            for body in bodies {
                let out = session.perform(SessionOp::AddToProduct { node, body });
                session.pump();
                line += &out.refusal.map_or_else(
                    || format!(" {}", vol(&session)),
                    |r| {
                        format!(
                            " !!ADVICE-REFUSED {}",
                            format!("{r:?}").chars().take(60).collect::<String>()
                        )
                    },
                );
            }
        }
        if twice(&session) > twice(&landed(doc.clone())) {
            line += &format!(
                " !!ADVICE-TWICE({})",
                twice(&session) - twice(&landed(doc.clone()))
            );
        }
        match session.perform(op).refusal {
            Some(Refusal::InTheProduct { .. }) => {}
            other => {
                line += &format!(
                    " !!THEN {}",
                    format!("{other:?}").chars().take(60).collect::<String>()
                )
            }
        }
        line
    }
    /*END*/

    /// One press, told in a line; the document after it where it lands.
    pub(super) fn told(
        doc: &Doc<ProfileProgram>,
        node: RecipeNodeId,
        body: Option<u32>,
        who: &str,
    ) -> Option<Doc<ProfileProgram>> {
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
            let then = followed(doc, node, body);
            eprintln!(
                "  {who}: HELD {} ({before}){flags}{then}",
                held.unwrap_or_default()
            );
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
        let (was, now) = (twice(&landed(doc.clone())), twice(&session));
        if now > was {
            flags += &format!(" !!TWICE({now})");
        }
        if let Some(wrong) = super::said_wrong(doc, session.committed_doc(), &label) {
            flags += &format!(
                " !!SAID[{}]",
                wrong.split(": comes").nth(1).unwrap_or(&wrong)
            );
        }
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
    fn after(
        what: &str,
        at: At,
        entries: &dyn Fn(RecipeNodeId) -> Vec<Spell<Formula>>,
        features: &[F],
        adds: &[(usize, Option<u32>)],
    ) {
        eprintln!("== {what}: {at:?} {features:?} then added {adds:?}");
        let Some((mut doc, family, nodes)) = stand(at, entries, features, Slot::Nothing) else {
            return;
        };
        for &(k, body) in adds {
            let node = if k == 9 { family } else { nodes[k] };
            let Some(next) = told(&doc, node, body, &format!("  add {k} {body:?}")) else {
                return;
            };
            doc = next;
        }
        all(&doc, family, &nodes);
    }

    /// The product shows only some of what was made.
    #[test]
    fn s_partial() {
        let whole = LISTS[0].1;
        for at in [At::Alone, At::World] {
            after(
                "one shell of three",
                at,
                &whole,
                &[F::EachShell],
                &[(0, Some(0))],
            );
            after(
                "two of three",
                at,
                &whole,
                &[F::EachShell],
                &[(0, Some(0)), (0, Some(1))],
            );
            after(
                "cut and shell both in",
                at,
                &whole,
                &[F::Cut(0, 1), F::Shell(2)],
                &[(0, None), (1, None)],
            );
            after(
                "union and shell both in",
                at,
                &whole,
                &[F::Union(0, 1), F::Shell(2)],
                &[(0, None), (1, None)],
            );
            after(
                "two shells of three",
                at,
                &whole,
                &[F::Shell(0), F::Shell(1), F::Shell(2)],
                &[(0, None), (1, None)],
            );
            after(
                "one copy of a row of shells",
                at,
                &whole,
                &[F::EachShell, F::RowOfLast],
                &[(1, Some(1))],
            );
            after(
                "stack, then a shell of each",
                at,
                &whole,
                &[F::EachShell, F::Stack],
                &[(1, None)],
            );
        }
    }

    /// The refusal's advice followed to its end: each named feature added.
    #[test]
    fn s_advice() {
        let whole = LISTS[0].1;
        let advice: &[&[(usize, Option<u32>)]] =
            &[&[(1, None), (0, None)], &[(0, None), (1, None)]];
        for adds in advice {
            after("advice", At::Alone, &whole, &[F::EachShell, F::Stack], adds);
            after("advice", At::Alone, &whole, &[F::Stack, F::Shell(0)], adds);
            after(
                "advice",
                At::Alone,
                &whole,
                &[F::EachShell, F::Shell(0)],
                adds,
            );
        }
    }

    /// Two groups list the family; a group and then a count.
    #[test]
    fn s_count() {
        for (name, entries) in &LISTS {
            for features in [
                &[F::EachShell][..],
                &[F::Stack],
                &[F::Shell(0), F::Shell(1)],
                &[F::EachShell, F::RowOfLast],
            ] {
                let Some((doc, family, _)) = stand(At::Group, entries, features, Slot::Nothing)
                else {
                    continue;
                };
                for body in [0, 1, 2] {
                    let mut session = landed(doc.clone());
                    let out = session.perform(SessionOp::AddToProduct {
                        node: family,
                        body: Some(body),
                    });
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
    fn rests(
        session: &mut DocSession,
        bolt: RecipeNodeId,
        on: RecipeNodeId,
        at: &[u32],
    ) -> Option<RecipeNodeId> {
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
            pncad::select::all_faces(ev, of)
                .into_iter()
                .find_map(|name| match at {
                    None => format!("{name:?}").contains(end).then_some(name),
                    Some(at) => pncad::select::member_entity(ev, read, &name)
                        .filter(|(on, of)| on == at && format!("{of:?}").contains(end))
                        .map(|(_, of)| of),
                })
        };
        let (start, end) = (
            top(bolt, None, "Cap(Start)")?,
            top(on, Some(at), "Cap(End)")?,
        );
        common::commit_mate(
            session,
            SessionOp::AddMate {
                placement: copy,
                mate: Box::new(crate::fixture::rest(
                    Operand::select(Operand::Node(bolt), vec![start]),
                    Operand::select(
                        viewer::combine::member_read(
                            on,
                            &at.iter().map(|&i| i64::from(i)).collect::<Vec<_>>(),
                        ),
                        vec![end],
                    ),
                )),
                values: Vec::new(),
            },
        );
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
                    if !on_family && features.is_empty() {
                        continue;
                    }
                    let Some((doc, family, nodes)) =
                        stand(At::Alone, entries, features, Slot::Nothing)
                    else {
                        continue;
                    };
                    let on = if on_family { family } else { nodes[0] };
                    let at: &[u32] = if !on_family && features == [F::Stack] {
                        &[0, 1]
                    } else {
                        &[0]
                    };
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
                        eprintln!(
                            "== mated [{name}] {features:?} to the {} held {held}",
                            if on_family { "family" } else { "feature" }
                        );
                        let (next, list) = listing(session.committed_doc(), entries(family));
                        let (next, place) =
                            common::inserted(&next, common::world_place(list.into()), tol);
                        let next = drawn::pinned(next, place, &drawn::translated([0.3, 0.1, 0.0]));
                        let next = if held {
                            in_the_slot(&next, place)
                        } else {
                            next
                        };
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
                    eprintln!(
                        "== mated, no group {features:?} to the {}",
                        if on_family { "family" } else { "feature" }
                    );
                    told(session.committed_doc(), copy, None, "the bolt");
                    for body in [None, Some(0), Some(1)] {
                        told(
                            session.committed_doc(),
                            family,
                            body,
                            &format!("family {body:?}"),
                        );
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
                    let Some((mut doc, family, nodes)) = stand(at, &whole, features, Slot::Nothing)
                    else {
                        continue;
                    };
                    if grouped {
                        // A group that lists the features, and not the family.
                        let read = |&node: &RecipeNodeId| {
                            doc.outputs(node)
                                .into_iter()
                                .map(|out| {
                                    let read = BodyRead::plain(Operand::Var(out));
                                    if viewer::world::members_of(&doc, node).is_some() {
                                        Spell::all(read)
                                    } else {
                                        Spell::One(read)
                                    }
                                })
                                .collect::<Vec<_>>()
                        };
                        let entries = nodes.iter().flat_map(read).collect();
                        let (next, list) = listing(&doc, entries);
                        doc = if at == At::Alone {
                            common::inserted(
                                &next,
                                common::world_place(list.into()),
                                Tol::witness(),
                            )
                            .0
                        } else {
                            next
                        };
                    }
                    eprintln!("== named {at:?} grouped {grouped} {features:?}");
                    all(&doc, family, &nodes);
                    told(&doc, family, None, "family");
                }
            }
        }
    }

    struct Rng(u64);
    impl Rng {
        fn below(&mut self, n: usize) -> usize {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            usize::try_from((self.0 >> 33) % (n.max(1) as u64)).expect("small")
        }
    }
    fn corners(session: &DocSession) -> Vec<[f64; 3]> {
        let Some((doc, ev)) = session.landed_pair() else {
            return Vec::new();
        };
        if doc.product().is_none() {
            return Vec::new();
        }
        let Ok(product) = editor_core::product_recorded(doc, ev, Tol::witness()) else {
            return Vec::new();
        };
        let to_world = editor_core::in_space(&product);
        let at = |p: &pncad::prelude::Point3<f64>| {
            to_world.as_ref().map_or(*p, |to| to.transform_point(*p))
        };
        product
            .body
            .vertex_points()
            .map(|(_, p)| at(&p))
            .map(|p| [p.x, p.y, p.z])
            .collect()
    }
    /// Where each member of the family stands, as its corners' box.
    fn regions(at: At) -> Vec<([f64; 3], [f64; 3])> {
        let (doc, family, _) = stand(at, &LISTS[0].1, &[], Slot::Nothing).expect("stands");
        (0..3)
            .map(|i| {
                let mut session = landed(doc.clone());
                does(
                    &mut session,
                    SessionOp::AddToProduct {
                        node: family,
                        body: Some(i),
                    },
                );
                let all = corners(&session);
                let pick = |f: fn(f64, f64) -> f64, s: f64| {
                    [0, 1, 2].map(|k| all.iter().fold(s, |m, p| f(m, p[k])))
                };
                let region = (pick(f64::min, 9.0), pick(f64::max, -9.0));
                eprintln!("REGION {i} {} {region:?}", all.len());
                region
            })
            .collect()
    }
    fn there(session: &DocSession, regions: &[([f64; 3], [f64; 3])]) -> Vec<u32> {
        let all = corners(session);
        let within = |(lo, hi): &([f64; 3], [f64; 3])| {
            all.iter()
                .any(|p| (0..3).all(|k| p[k] > lo[k] - 1e-6 && p[k] < hi[k] + 1e-6))
        };
        (0u32..)
            .zip(regions)
            .filter(|(_, r)| within(r))
            .map(|(i, _)| i)
            .collect()
    }

    /// Random features, random adds; what the family's button says against
    /// where the product has material.
    fn truth(at: At, seeds: std::ops::Range<u64>) {
        let regions = regions(at);
        for seed in seeds {
            let mut rng = Rng(seed * 7919 + 11);
            let mut features = Vec::new();
            for _ in 0..=rng.below(4) {
                let i = i64::try_from(rng.below(3)).expect("small");
                features.push(match rng.below(if features.is_empty() { 7 } else { 10 }) {
                    0..=1 => F::Shell(i),
                    2 => F::EachShell,
                    3 => F::Stack,
                    4 => F::Union(i, (i + 1) % 3),
                    5 => F::Cut(i, (i + 1) % 3),
                    6 => F::Split(i),
                    7 | 8 => F::RowOfLast,
                    _ => F::ShellOfLast,
                });
            }
            let Some((mut doc, family, nodes)) = stand(at, &LISTS[0].1, &features, Slot::Nothing)
            else {
                continue;
            };
            eprintln!("== truth {at:?} {seed} {features:?}");
            for step in 0..5 {
                let session = landed(doc.clone());
                let has = there(&session, &regions);
                for body in [None, Some(0), Some(1), Some(2)] {
                    let mut session = landed(doc.clone());
                    let op = SessionOp::AddToProduct { node: family, body };
                    let act = session
                        .tried_out(|s| s.product_act(family, body))
                        .answer
                        .expect("a button");
                    let said = act.held.map(|h| h.to_string());
                    let out = session.perform(op);
                    session.pump();
                    let mut flag = String::new();
                    if said.is_some() != out.refusal.is_some() {
                        flag += " ??PRESS";
                    }
                    match (&said, body) {
                        (Some(s), None)
                            if s.ends_with("in the product already") && has.len() < 3 =>
                        {
                            flag += " ??NOT-IN"
                        }
                        (Some(s), Some(i))
                            if s.ends_with("in the product already") && !has.contains(&i) =>
                        {
                            flag += " ??NOT-IN"
                        }
                        (Some(s), None) if s.contains("used by") => {
                            if has.len() == 3 {
                                flag += " ??ALL-IN";
                            }
                            for i in 0..3 {
                                if s.contains(&format!("member {i} of"))
                                    && s.split("used by")
                                        .next()
                                        .is_some_and(|a| a.contains(&format!("member {i} of")))
                                    && has.contains(&i)
                                {
                                    flag += " ??NAMED-IN";
                                }
                            }
                            let then = followed(&doc, family, None);
                            if then.contains("!!") || then.contains("no advice") {
                                flag += &format!(" ??{then}");
                            }
                        }
                        (Some(s), _) if !s.ends_with("in the product already") => {
                            flag += " ??OTHER"
                        }
                        (None, None) => {
                            if twice(&session) > twice(&landed(doc.clone())) {
                                flag += " ??TWICE";
                            }
                            let n = there(&session, &regions);
                            if n.len() < 3 {
                                flag += &format!(" ?rest {n:?}");
                            }
                        }
                        (None, Some(i)) => {
                            if !there(&session, &regions).contains(&i) {
                                flag += " ??DID-NOT-COME";
                            }
                            let (a, b) = (
                                vol(&landed(doc.clone())).parse::<f64>().unwrap_or(0.0),
                                vol(&session).parse::<f64>().unwrap_or(-1.0),
                            );
                            if (b - a - 1.0).abs() > 0.002 {
                                flag += &format!(" ??VOL {a}->{b}");
                            }
                        }
                        _ => {}
                    }
                    if !flag.is_empty() || body.is_none() {
                        eprintln!(
                            "  {step} in {has:?} vol {} {body:?}: {} \"{}\"{flag}",
                            vol(&landed(doc.clone())),
                            said.map_or("LANDS".into(), |s| format!("HELD {s}")),
                            act.label
                        );
                    }
                }
                // Then one add at random.
                let mut session = landed(doc.clone());
                let k = rng.below(nodes.len() + 1);
                let node = if k == nodes.len() { family } else { nodes[k] };
                let many = viewer::world::members_of(&doc, node)
                    .map_or(if doc.outputs(node).len() > 1 { 2 } else { 0 }, |m| m.len());
                let body = if many == 0 || (rng.below(3) == 0 && doc.outputs(node).len() == 1) {
                    None
                } else {
                    u32::try_from(rng.below(many)).ok()
                };
                let out = session.perform(SessionOp::AddToProduct { node, body });
                session.pump();
                eprintln!(
                    "  then add {k} {body:?}{}",
                    if out.refusal.is_some() { " (held)" } else { "" }
                );
                doc = session.committed_doc().clone();
            }
        }
    }
    #[test]
    fn r_a1() {
        truth(At::Alone, 0..14);
    }
    #[test]
    fn r_a2() {
        truth(At::Alone, 14..28);
    }
    #[test]
    fn r_a3() {
        truth(At::Alone, 28..42);
    }
    #[test]
    fn r_w1() {
        truth(At::World, 0..14);
    }
    #[test]
    fn r_w2() {
        truth(At::World, 14..28);
    }
    #[test]
    fn r_w3() {
        truth(At::World, 28..42);
    }

    /// After an add, a union in both orders of its picks, and what is left.
    #[test]
    fn s_places() {
        for (name, entries) in &LISTS[..4] {
            for features in [
                &[F::Shell(0)][..],
                &[F::EachShell],
                &[F::Stack],
                &[F::Shell(0), F::Shell(1)],
                &[],
            ] {
                for body in [None, Some(0), Some(1)] {
                    let Some((doc, family, _)) = stand(At::Group, entries, features, Slot::Nothing)
                    else {
                        continue;
                    };
                    let mut session = landed(doc);
                    if session
                        .perform(SessionOp::AddToProduct { node: family, body })
                        .refusal
                        .is_some()
                    {
                        continue;
                    }
                    session.pump();
                    let doc = session.committed_doc().clone();
                    let member = |at| viewer::combine::member_read(family, &[at]);
                    for (a, b) in [(0, 1), (1, 2), (0, 2)] {
                        let mut said = Vec::new();
                        for order in [vec![member(a), member(b)], vec![member(b), member(a)]] {
                            let mut session = landed(doc.clone());
                            let offer = session.combine_offer(&BooleanSpec::Union(order));
                            let Ok(op) = offer.op else {
                                said.push("held".to_owned());
                                continue;
                            };
                            let out = session.perform(op);
                            session.pump();
                            let after = vol(&session);
                            let mut undo = "";
                            session.perform(SessionOp::Undo);
                            session.pump();
                            if !session.committed_doc().bit_eq(&doc) {
                                undo = " UNDO";
                            }
                            said.push(if out.refusal.is_some() {
                                "refused".into()
                            } else {
                                format!("{after}{undo}")
                            });
                        }
                        let odd = if said[0] == said[1] { "" } else { " !!ORDER" };
                        eprintln!(
                            "PLACES [{name}] {features:?} add {body:?} {} union {a},{b}: {} | {}{odd}",
                            vol(&landed(doc.clone())),
                            said[0],
                            said[1]
                        );
                    }
                }
            }
        }
    }

    /// A grid, listed by rows; shells of members and of a pattern of it.
    #[test]
    fn s_grid() {
        for made in [
            &[Made::EachShell][..],
            &[Made::Shell(0)],
            &[Made::Shell(0), Made::Shell(1)],
            &[Made::EachShell, Made::RowOfLast],
            &[Made::EachPattern],
            &[Made::EachPattern, Made::ShellOfLast],
        ] {
            for (name, _, entries) in lists_of_some()
                .into_iter()
                .filter(|(_, grid, _)| *grid)
                .map(|(n, g, e)| (n, g, Some(e)))
                .chain([("no group", true, None)])
            {
                for held in [false, true] {
                    if held && entries.is_none() {
                        continue;
                    }
                    eprintln!("== grid [{name}] {made:?} held {held}");
                    let (session, family, features) =
                        a_group_with(entries.clone(), (true, made, held));
                    for body in [None, Some(0), Some(1), Some(2), Some(5)] {
                        told(
                            session.committed_doc(),
                            family,
                            body,
                            &format!("grid {body:?}"),
                        );
                    }
                    told(session.committed_doc(), features[0], None, "feature 0 None");
                }
            }
        }
    }

    /// Presses in order, told one by one, then the pattern's button.
    fn story(what: &str, at: At, features: &[F], presses: &[(usize, Option<u32>)]) {
        let Some((mut doc, family, nodes)) = stand(at, &LISTS[0].1, features, Slot::Nothing) else {
            return;
        };
        eprintln!("== story {what} {at:?} {features:?}");
        for &(k, body) in presses {
            let node = if k == 9 { family } else { nodes[k] };
            let who = format!(
                "{} {body:?}",
                if k == 9 {
                    "pattern".into()
                } else {
                    format!("feature {k}")
                }
            );
            if let Some(next) = told(&doc, node, body, &who) {
                doc = next;
            }
        }
        let session = landed(doc.clone());
        eprintln!("  corners twice {}", twice(&session));
        told(&doc, family, None, "at last, the pattern");
    }
    #[test]
    fn s_stories() {
        for at in [At::Alone, At::World] {
            let shells = &[F::EachShell][..];
            let three = &[F::Shell(0), F::Shell(1), F::Shell(2)][..];
            story(
                "shell 1, box 0, pattern",
                at,
                shells,
                &[(0, Some(1)), (9, Some(0)), (9, None)],
            );
            story("box 0, pattern", at, shells, &[(9, Some(0)), (9, None)]);
            story("box 0, shells", at, shells, &[(9, Some(0)), (0, None)]);
            story(
                "shell 2, box 1, shells",
                at,
                shells,
                &[(0, Some(2)), (9, Some(1)), (0, None)],
            );
            story("shells, box 1", at, shells, &[(0, None), (9, Some(1))]);
            story("shell 0, box 1", at, three, &[(0, None), (9, Some(1))]);
            story(
                "box 0, box 1, pattern",
                at,
                shells,
                &[(9, Some(0)), (9, Some(1)), (9, None)],
            );
            story(
                "box 0, box 1, box 2",
                at,
                shells,
                &[(9, Some(0)), (9, Some(1)), (9, Some(2))],
            );
            story("box 0, pattern", at, three, &[(9, Some(0)), (9, None)]);
            story(
                "box 0, all shells",
                at,
                three,
                &[(9, Some(0)), (0, None), (1, None), (2, None)],
            );
            story(
                "cut, shell",
                at,
                &[F::Cut(0, 1), F::Shell(2)],
                &[(0, None), (1, None)],
            );
            story("box 0, stack", at, &[F::Stack], &[(9, Some(0)), (0, None)]);
            story(
                "box 0 of a stack, pattern",
                at,
                &[F::Stack],
                &[(0, Some(0)), (9, None)],
            );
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
