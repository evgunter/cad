//! **A key holds each count with the index that it is a count of** (DESIGN
//! `[repetition.keys]`): a read of a member, or of a row, names the member
//! that it named when it was written, or none, whatever becomes of its
//! family's indices.
//!
//! The fixture: unit blocks, their copies two apart, so that which member a
//! list holds is read off the drawn bodies as where they stand
//! ([`corners`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use editor_core::{
    Bodies, BodyRead, Coord, Dimension, DocEdit, EditError, EvalOptions, Evaluation, Formula,
    KeyCount, Node, NodeErrorKind, Operand, OperandSlot, ProfileDoc, RecipeNodeId, SlotId,
    SlotValue, SourceFault, Spell, TargetAxis, VarDecl, VarDef, VarId, VarName,
};
use geom_core::Tol;
use test_utils::fuzz;

use crate::fixture::{self, insert, len, step};

type Edit = DocEdit<editor_core::ProfileProgram>;

fn doc() -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a-key-says-what-its-counts-are-of", Tol::witness());
    crate::blocks::block(doc, (0.0, 1.0), (0.0, 1.0), 1.0)
}

fn slide(axis: TargetAxis, index: VarId, by: f64) -> (Coord<Operand>, Formula) {
    let by = Formula::mul(fixture::scalar_of(index), len(by)).unwrap();
    (Coord::slide(axis), by)
}

fn name(name: &str) -> VarName {
    VarName::new(name).unwrap()
}

fn declared(doc: ProfileDoc, as_: &str, read: BodyRead<Formula>) -> (ProfileDoc, VarId) {
    let edit = DocEdit::DeclareVar {
        name: name(as_),
        def: VarDecl::source(read),
    };
    let (doc, _) = step(doc, edit);
    let var = doc.var_named(as_).unwrap();
    (doc, var)
}

/// The edit that puts `index`, of `count`, after `after`, or at the head of
/// a binder of its own.
fn seated(index: VarId, count: i64, after: Option<VarId>) -> Edit {
    let after = after.map(|after| Formula::var(after, Dimension::Count));
    let count = Formula::count(count);
    DocEdit::DefineVar {
        var: index.into(),
        def: VarDecl::Index { count, after },
        fresh: Vec::new(),
    }
}

fn redefined(source: VarId, read: impl Into<Operand>) -> Edit {
    DocEdit::DefineVar {
        var: source.into(),
        def: VarDecl::source(BodyRead::plain(read.into())),
        fresh: Vec::new(),
    }
}

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}

/// The low corners of the unit blocks in `id`'s body, in its own frame.
fn corners(ev: &Evaluation<f64>, id: RecipeNodeId) -> BTreeSet<[i64; 2]> {
    let body = ev.value(id).and_then(|value| value.payload.one_body());
    let Some(Some(body)) = body else {
        panic!("{id:?} is no body: {:?}", ev.stand(id));
    };
    let at = |v: f64| (v / 2.0 + 0.1).floor() as i64 * 2;
    (body.body().vertex_points())
        .map(|(_, p)| [at(p.x), at(p.y)])
        .collect()
}

fn refusal(doc: &ProfileDoc, id: RecipeNodeId) -> NodeErrorKind {
    let ev = run(doc);
    fixture::own_failure(&ev, id)
        .unwrap_or_else(|| panic!("{id:?} builds: {:?}", ev.stand(id)))
        .kind
        .clone()
}

/// `id`'s key is of `key`, and what it reads is keyed by `over`.
#[track_caller]
fn assert_unfit(doc: &ProfileDoc, id: RecipeNodeId, key: &[VarId], over: &[VarId]) {
    match refusal(doc, id) {
        NodeErrorKind::MemberKeyUnfit {
            key: found,
            over: keyed,
            ..
        } => assert_eq!((&found[..], &keyed[..]), (key, over)),
        other => panic!("{other:?}"),
    }
}

/// `doc` saves, and loads as itself.
#[track_caller]
fn assert_kept(doc: &ProfileDoc) {
    let text = editor_core::save(doc, Tol::witness()).expect("saves");
    let back = editor_core::load(&text, Tol::witness()).expect("opens");
    assert!(back.bit_eq(doc), "loads as itself");
}

fn listing(entries: Vec<Spell<Formula>>) -> editor_core::AuthoredNode {
    Node::Assemble {
        members: Bodies::Spelled(entries),
    }
}

fn count(n: i64) -> Formula {
    Formula::count(n)
}

/// **The member that a list leaves out does not become a row** where its
/// family is deleted and defined again over two indices: the list names no
/// member of the new family and refuses, and it did not list less than it
/// said. Red on a key of bare counts, which leaves row 1 out.
#[test]
fn a_member_left_out_is_no_row_of_the_family_that_comes_after() {
    let (doc, block) = doc();
    let (doc, m, row) = fixture::row(doc, block, ("m", 3), TargetAxis::X, 2.0);
    let (doc, u) = declared(doc, "u", BodyRead::plain(row));
    let (doc, list) = insert(doc, listing(vec![Spell::less(u, vec![vec![count(1)]])]));
    assert_eq!(
        corners(&run(&doc), list),
        BTreeSet::from([[0, 0], [4, 0]]),
        "all but member 1"
    );
    let (doc, _) = step(doc, DocEdit::DeleteNode { id: row });
    let (doc, i) = fixture::index(doc, "i", 3);
    let (doc, j) = fixture::index_of(doc, "j", count(2), Some(i));
    let by = vec![slide(TargetAxis::X, i, 2.0), slide(TargetAxis::Y, j, 2.0)];
    let (doc, grid) = fixture::family_of(doc, block, by);
    let (doc, _) = step(doc, redefined(u, grid));
    assert_unfit(&doc, list, &[m], &[i, j]);
    assert_kept(&doc);
}

/// **A member's key does not come to say its counts of the other index**
/// where the family's two are put in the other order, by way of a binder
/// each: `xs[2, 1]` is the copy at `k = 2`, or none. Red on a key of bare
/// counts, which reads the copy at `k = 1`.
#[test]
fn a_members_key_does_not_turn_about_with_its_familys_indices() {
    let (doc, block) = doc();
    let (doc, k) = fixture::index(doc, "k", 3);
    let (doc, j) = fixture::index_of(doc, "j", count(3), Some(k));
    let (doc, xs) = fixture::family_of(doc, block, vec![slide(TargetAxis::X, k, 2.0)]);
    let member = BodyRead::member(xs, &[2, 1]);
    let (doc, list) = insert(doc, listing(vec![Spell::One(member)]));
    assert_eq!(corners(&run(&doc), list), BTreeSet::from([[4, 0]]));

    let (apart, _) = step(doc.clone(), seated(j, 3, None));
    assert_unfit(&apart, list, &[k, j], &[k]);
    let (turned, _) = step(apart, seated(k, 3, Some(j)));
    assert_unfit(&turned, list, &[k, j], &[j, k]);
    assert_kept(&turned);

    // Put back, the family has the member again.
    let (back, _) = step(turned.clone(), seated(k, 3, None));
    let (back, _) = step(back, seated(j, 3, Some(k)));
    assert_eq!(corners(&run(&back), list), BTreeSet::from([[4, 0]]));

    // Each count written again is of the index at its place now.
    let set = |doc: ProfileDoc, k, value| {
        let edit = DocEdit::SetParam {
            node: list,
            slot: SlotId::Index {
                seat: OperandSlot::Member(0),
                k,
            },
            value: SlotValue::Formula(count(value)),
            fresh: Vec::new(),
        };
        step(doc, edit).0
    };
    let half = set(turned, 0, 1);
    assert_unfit(&half, list, &[j, j], &[j, k]);
    assert_eq!(
        corners(&run(&set(half, 1, 1)), list),
        BTreeSet::from([[2, 0]])
    );
}

/// **A row stays the row it was while its index is the outermost**, and
/// names none where it is not: `…xs[1]` of a family over `(k, j)` with a
/// further index within, and with `k` within another.
#[test]
fn a_row_is_of_the_outermost_indices() {
    let (doc, block) = doc();
    let (doc, k) = fixture::index(doc, "k", 3);
    let (doc, j) = fixture::index_of(doc, "j", count(2), Some(k));
    let by = vec![slide(TargetAxis::X, k, 2.0), slide(TargetAxis::Y, j, 2.0)];
    let (doc, xs) = fixture::family_of(doc, block, by);
    let row = BodyRead::indexed(xs, vec![count(1)]);
    let (doc, list) = insert(doc, listing(vec![Spell::all(row)]));
    let row = BTreeSet::from([[2, 0], [2, 2]]);
    assert_eq!(corners(&run(&doc), list), row);

    let (within, _) = fixture::index_of(doc.clone(), "h", count(2), Some(j));
    assert_eq!(corners(&run(&within), list), row, "an index within the row");
    let (outside, h) = fixture::index(doc, "h", 2);
    let (outside, _) = step(outside, seated(k, 3, Some(h)));
    assert_unfit(&outside, list, &[k], &[h, k, j]);
}

/// **An edit of a list writes the entry that it writes**: the one beside it
/// goes on naming no member, though it is stated again with it.
#[test]
fn an_entry_stated_again_is_not_written_again() {
    let (doc, block) = doc();
    let (doc, k) = fixture::index(doc, "k", 3);
    let (doc, j) = fixture::index_of(doc, "j", count(3), Some(k));
    let (doc, xs) = fixture::family_of(doc, block, vec![slide(TargetAxis::X, k, 2.0)]);
    let key = |at: [i64; 2]| Spell::One(BodyRead::indexed(xs, at.map(count).to_vec()));
    let less = Spell::less(xs, vec![vec![count(2)]]);
    for (what, entry) in [("a member", key([2, 1])), ("a family less a row", less)] {
        let (doc, list) = insert(doc.clone(), listing(vec![entry]));
        let (doc, _) = step(doc, seated(j, 3, None));
        let (doc, _) = step(doc, seated(k, 3, Some(j)));
        let mut entries: Vec<_> = editor_core::continuation::entries(&doc, list)
            .expect("a list")
            .into_iter()
            .map(|entry| entry.kept)
            .collect();
        entries.push(key([0, 0]));
        let edit = DocEdit::SetMembers {
            node: list,
            members: Bodies::Spelled(entries),
        };
        let (doc, _) = step(doc, edit);
        let refused = refusal(&doc, list);
        assert!(
            matches!(refused, NodeErrorKind::MemberKeyUnfit { .. }),
            "{what}: {refused:?}"
        );
        assert_kept(&doc);
    }
}

/// **A key with no family to be of is refused where it is written**, as a
/// read of nothing is: a list's and a source's, of a source whose body is
/// gone. Red if either is stored with counts of nothing.
#[test]
fn a_key_of_a_family_that_is_gone_is_refused() {
    let (doc, block) = doc();
    let (doc, _, row) = fixture::row(doc, block, ("m", 3), TargetAxis::X, 2.0);
    let (doc, u) = declared(doc, "u", BodyRead::plain(row));
    let (doc, _) = step(doc, DocEdit::DeleteNode { id: row });
    let member = BodyRead::indexed(u, vec![count(1)]);
    for entry in [
        Spell::One(member.clone()),
        Spell::less(u, vec![vec![count(1)]]),
    ] {
        let edit = DocEdit::InsertNode {
            node: Box::new(listing(vec![entry])),
            fresh: Vec::new(),
        };
        let refused = doc.apply(&edit, Tol::witness()).err();
        assert!(
            matches!(refused, Some(EditError::OperandUnresolved { .. })),
            "{refused:?}"
        );
    }
    let edit = DocEdit::DeclareVar {
        name: name("v"),
        def: VarDecl::source(member),
    };
    let refused = doc.apply(&edit, Tol::witness()).err();
    assert!(
        matches!(
            refused,
            Some(EditError::SourceRead {
                fault: SourceFault::Unresolved { .. },
                ..
            })
        ),
        "{refused:?}"
    );
}

/// **A file whose key is of an index the document never minted does not
/// open**: at a list, and in a source.
#[test]
fn a_file_whose_key_is_of_no_minted_index_is_refused() {
    let (doc, block) = doc();
    let (doc, k, row) = fixture::row(doc, block, ("k", 3), TargetAxis::X, 2.0);
    let member = BodyRead::member(row, &[1]);
    let (listed, _) = insert(doc.clone(), listing(vec![Spell::One(member.clone())]));
    let (sourced, _) = declared(doc, "u", member);
    /// Every key's index in `value`, made one that no document mints.
    fn unminted(
        value: &mut serde_json::Value,
        from: &serde_json::Value,
        to: &serde_json::Value,
    ) -> usize {
        match value {
            serde_json::Value::Object(held) => {
                let own = held.get_mut("of").filter(|of| *of == from);
                let own = own.map_or(0, |of| {
                    *of = to.clone();
                    1
                });
                own + held
                    .values_mut()
                    .map(|v| unminted(v, from, to))
                    .sum::<usize>()
            }
            serde_json::Value::Array(held) => held.iter_mut().map(|v| unminted(v, from, to)).sum(),
            _ => 0,
        }
    }
    let json = |id: VarId| serde_json::to_value(id).unwrap();
    let foreign = VarId::new(0, test_utils::refusal::tagged(9));
    for (what, doc) in [("a list", listed), ("a source", sourced)] {
        let text = editor_core::save(&doc, Tol::witness()).expect("saves");
        assert!(editor_core::load(&text, Tol::witness()).is_ok(), "{what}");
        let text = crate::wire::doctored(&text, |file| {
            assert_eq!(
                unminted(&mut file["snapshot"], &json(k), &json(foreign)),
                1,
                "{what}"
            );
        });
        let refused = editor_core::load(&text, Tol::witness()).err();
        assert!(refused.is_some(), "{what} opens");
        println!("{what}: {}", refused.unwrap());
    }
}

/// What one read of a member or a row is written at: a node's body seat, by
/// place, with which of the keys it leaves out, or a definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Site {
    Seat(RecipeNodeId, usize, Option<usize>),
    Definition(VarId),
}

/// **Which member each keyed read of `doc` names**, by its place: the count
/// of each index of its family that the evaluation took it at, read off the
/// family as it stands; `None` where evaluation finds that its key names
/// none, and no row for a reader whose evaluation says nothing of it.
fn named(doc: &ProfileDoc) -> BTreeMap<Site, Option<BTreeMap<VarId, i64>>> {
    let ev = run(doc);
    // Whether the evaluation of `node` read what it reads.
    let took = |node: RecipeNodeId| match ev.usable(node) {
        Ok(_) => Some(true),
        Err(editor_core::NodeStanding::Failed { .. }) => {
            match ev.node_error(node).map(|error| error.kind.raised()) {
                Some(
                    NodeErrorKind::MemberKeyUnfit { .. } | NodeErrorKind::UnresolvedRead { .. },
                ) => Some(false),
                _ => None,
            }
        }
        Err(_) => None,
    };
    let at = |read: VarId, key: &[KeyCount<VarId>]| -> Option<BTreeMap<VarId, i64>> {
        let family = doc.yielding(doc.through_sources(read).read)?;
        let value = |at: &KeyCount<VarId>| {
            let written = doc.written(&editor_core::Expr::var(at.count, Dimension::Count));
            let env = ev.env.clone();
            editor_core::eval_count(&written, &env).ok()
        };
        // By position, as the evaluator reads the key that it accepts.
        let over = doc.binder_indices(family);
        let counts: Option<Vec<i64>> = key.iter().map(value).collect();
        Some(over.into_iter().zip(counts?).collect())
    };
    let mut out = BTreeMap::new();
    for node in doc.ids() {
        let held = doc.node(node).unwrap();
        // A node of several keyed reads says only that one of them failed.
        let mut rows = Vec::new();
        for (place, (seat, read)) in held.body_reads().into_iter().enumerate() {
            if read.is_indexed() {
                rows.push((Site::Seat(node, place, None), at(read.read, &read.at)));
            }
            for (k, key) in held.family_read(seat).into_iter().flatten().enumerate() {
                rows.push((Site::Seat(node, place, Some(k)), at(read.read, key)));
            }
        }
        for (_, var) in held.operand_rows() {
            let body = match doc.var(var).map(|held| held.def()) {
                Some(VarDef::Select(select)) => &select.body,
                Some(VarDef::Source(body)) => body,
                _ => continue,
            };
            if body.is_indexed() {
                rows.push((Site::Definition(var), at(body.read, &body.at)));
            }
        }
        match took(node) {
            Some(true) => out.extend(rows),
            Some(false) if rows.len() == 1 => out.extend(rows.into_iter().map(|(s, _)| (s, None))),
            _ => {}
        }
    }
    out
}

/// The document the walk edits, and its indices: a row over `k`, a grid
/// over `(i, j)`, and one that reads `h` alone of `(h, l)`, so that no edit
/// of its binder is refused; a source `u` of the row; and one reader of
/// each form a key is written in.
fn keyed() -> (ProfileDoc, Vec<VarId>) {
    let (doc, block) = doc();
    let (doc, k, row) = fixture::row(doc, block, ("k", 3), TargetAxis::X, 2.0);
    let (doc, i) = fixture::index(doc, "i", 3);
    let (doc, j) = fixture::index_of(doc, "j", count(3), Some(i));
    let by = vec![slide(TargetAxis::X, i, 2.0), slide(TargetAxis::Y, j, 2.0)];
    let (doc, grid) = fixture::family_of(doc, block, by);
    let (doc, h) = fixture::index(doc, "h", 3);
    let (doc, l) = fixture::index_of(doc, "l", count(3), Some(h));
    let (doc, xs) = fixture::family_of(doc, block, vec![slide(TargetAxis::X, h, 2.0)]);
    let (doc, u) = declared(doc, "u", BodyRead::plain(row));
    let (doc, v) = declared(doc, "v", BodyRead::plain(xs));
    let key = |at: &[i64]| at.iter().map(|&n| count(n)).collect::<Vec<_>>();
    let member = |read: Operand, at: &[i64]| BodyRead::indexed(read, key(at));
    let mut doc = doc;
    for entry in [
        Spell::One(member(xs.into(), &[2, 1])),
        Spell::One(member(v.into(), &[1, 2])),
        Spell::all(member(grid.into(), &[1])),
        Spell::less(u, vec![key(&[1])]),
        Spell::less(xs, vec![key(&[0, 2])]),
        Spell::less(xs, vec![key(&[2])]),
        Spell::less(v, vec![key(&[1])]),
        Spell::One(member(u.into(), &[2])),
    ] {
        doc = insert(doc, listing(vec![entry])).0;
    }
    let space = fixture::space(&doc, block);
    for read in [member(xs.into(), &[1, 0]), member(u.into(), &[0])] {
        let still = editor_core::Placed::of(&doc, Vec::new(), Vec::new());
        let source = BodyRead::plain(Operand::source(read));
        doc = insert(
            doc,
            Node::place(source, Operand::Var(space), still.bundle()),
        )
        .0;
    }
    let edge = editor_core::all_edges(&run(&doc), block)[0].clone();
    for read in [member(xs.into(), &[1, 2]), member(u.into(), &[1])] {
        let selection = Operand::select(read, vec![edge.clone()]);
        let fillet = Node::Fillet {
            radius: len(0.1),
            selection,
        };
        doc = insert(doc, fillet).0;
    }
    (doc, vec![k, i, j, h, l])
}

/// One edit that writes none of [`keyed`]'s keys.
fn draw(rng: &mut fuzz::Rng, doc: &ProfileDoc, indices: &[VarId], at: usize) -> Option<Edit> {
    let index = indices[rng.below(indices.len())];
    let families: Vec<VarId> = (doc.var_ids().into_iter())
        .filter(|&var| doc.yielding(var).is_some())
        .collect();
    let source = ["u", "v"][rng.below(2)];
    Some(match rng.below(10) {
        0..=2 => seated(index, 3, None),
        3..=5 => {
            let other = indices[rng.below(indices.len())];
            seated(index, 3, (other != index).then_some(other))
        }
        6 => redefined(
            doc.var_named(source)?,
            Operand::Var(*families.get(rng.below(families.len().max(1)))?),
        ),
        7 => DocEdit::DeleteNode {
            id: doc.operation_of(*families.get(rng.below(families.len().max(1)))?)?,
        },
        8 => DocEdit::RenameVar {
            var: index.into(),
            name: Some(name(&format!("n{at}"))),
        },
        _ => {
            // A list stated again, with a body more.
            let lists: Vec<RecipeNodeId> = (doc.ids().iter().copied())
                .filter(|&id| matches!(doc.node(id), Some(Node::Assemble { .. })))
                .collect();
            let node = *lists.get(rng.below(lists.len().max(1)))?;
            let mut entries: Vec<_> = editor_core::continuation::entries(doc, node)?
                .into_iter()
                .map(|entry| entry.kept)
                .collect();
            let block = doc
                .ids()
                .iter()
                .copied()
                .find(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))?;
            entries.push(Spell::One(BodyRead::plain(block)));
            DocEdit::SetMembers {
                node,
                members: Bodies::Spelled(entries),
            }
        }
    })
}

/// **No edit changes which member a read means** (DESIGN
/// `[repetition.keys]`): through any run of edits that write none of a
/// document's keys, each read names the member that it named when it was
/// written, or none. What it named is kept from its writing, and not from
/// the edit before, so that a read is asked too when it comes to name one
/// again. Red where a key is of whichever indices stand at its counts'
/// places.
#[test]
fn random_edits_leave_each_read_its_member_or_none() {
    let mut rng = fuzz::start("keys_by_index");
    let (start, indices) = keyed();
    let written = named(&start);
    assert_eq!(written.len(), 12, "every reader stands: {written:?}");
    let (mut landed, mut lost, mut again) = (0, 0, 0);
    for round in 0..fuzz::scaled(6) {
        let mut doc = start.clone();
        let mut ran = Vec::new();
        let mut gone: BTreeSet<Site> = BTreeSet::new();
        for at in 0..12 {
            let Some(edit) = draw(&mut rng, &doc, &indices, at) else {
                continue;
            };
            let Ok(applied) = doc.apply(&edit, Tol::witness()) else {
                continue;
            };
            doc = applied.doc;
            landed += 1;
            ran.push(edit);
            for (site, now) in named(&doc) {
                let was = &written[&site];
                match now {
                    None => {
                        lost += 1;
                        gone.insert(site);
                    }
                    Some(_) => {
                        again += usize::from(gone.remove(&site));
                        assert_eq!(
                            &now,
                            was,
                            "round {round}: {site:?} names another member after {ran:#?}\n{}",
                            fuzz::replay()
                        );
                    }
                }
            }
        }
    }
    println!("{landed} edits landed, {lost} reads named none, {again} named theirs again");
    assert!(
        landed > 0 && lost > 0,
        "the walk moves the indices: {landed}, {lost}"
    );
}
