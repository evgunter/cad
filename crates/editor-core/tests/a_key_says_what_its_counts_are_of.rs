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
    KeyCount, KeySeat, Node, NodeErrorKind, Operand, OperandSlot, PersistError, ProfileDoc,
    RecipeNodeId, SeatRead, SlotId, SlotValue, SnapshotError, SourceFault, Spell, SplitError,
    TargetAxis, VarDecl, VarDef, VarId, VarName,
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

/// The low corners of the unit blocks in `id`'s body, in its space.
fn corners(ev: &Evaluation<f64>, id: RecipeNodeId) -> BTreeSet<[i64; 2]> {
    let body = ev.value(id).and_then(|value| value.payload.one_body());
    let Some(Some(body)) = body else {
        let refused = fixture::own_failure(ev, id).map(|error| &error.kind);
        panic!("{id:?} is no body: {refused:?}");
    };
    let at = |v: f64| (v / 2.0 + 0.1).floor() as i64 * 2;
    (fixture::in_space(body).vertex_points())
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
        } => {
            let found: Vec<VarId> = found.iter().map(|&(of, _)| of).collect();
            assert_eq!((&found[..], &keyed[..]), (key, over));
        }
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

/// The family that the source `u` stands for, less `key`: in a union, since
/// a gather splices no family in through a source
/// (work/doctail/a-family-spliced-through-a-source-is-written-and-refused-at-evaluation.md).
fn less_through(u: VarId, key: Vec<Formula>) -> editor_core::AuthoredNode {
    Node::Union {
        members: Bodies::Spelled(vec![Spell::less(u, vec![key])]),
    }
}

fn count(n: i64) -> Formula {
    Formula::count(n)
}

/// The edit that points `list`'s first entry at `read` whole, the keys that
/// it leaves out not written.
fn repointed(list: RecipeNodeId, read: impl Into<Operand>) -> Edit {
    written(list, OperandSlot::Member(0), read.into())
}

/// A grid of the block, over two new indices `names`, 3 by 2.
fn grid(
    doc: ProfileDoc,
    block: RecipeNodeId,
    names: [&str; 2],
) -> (ProfileDoc, [VarId; 2], RecipeNodeId) {
    let (doc, i) = fixture::index(doc, names[0], 3);
    let (doc, j) = fixture::index_of(doc, names[1], count(2), Some(i));
    let by = vec![slide(TargetAxis::X, i, 2.0), slide(TargetAxis::Y, j, 2.0)];
    let (doc, grid) = fixture::family_of(doc, block, by);
    (doc, [i, j], grid)
}

/// A family over `(k, j)`, its copies standing by `k` alone, so that no
/// edit of its binder is refused.
fn nested() -> (ProfileDoc, RecipeNodeId, [VarId; 2], RecipeNodeId) {
    nested_in(doc())
}

/// [`nested`]'s family, of a block that a document has.
fn nested_in(
    (doc, block): (ProfileDoc, RecipeNodeId),
) -> (ProfileDoc, RecipeNodeId, [VarId; 2], RecipeNodeId) {
    let (doc, k) = fixture::index(doc, "k", 3);
    let (doc, j) = fixture::index_of(doc, "j", count(3), Some(k));
    let (doc, xs) = fixture::family_of(doc, block, vec![slide(TargetAxis::X, k, 2.0)]);
    (doc, block, [k, j], xs)
}

/// [`nested`]'s two indices apart, and in the other order.
fn turned(doc: ProfileDoc, [k, j]: [VarId; 2]) -> [ProfileDoc; 2] {
    let (apart, _) = step(doc, seated(j, 3, None));
    let (turned, _) = step(apart.clone(), seated(k, 3, Some(j)));
    [apart, turned]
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
    let (doc, list) = insert(doc, less_through(u, vec![count(1)]));
    assert_eq!(
        corners(&run(&doc), list),
        BTreeSet::from([[0, 0], [4, 0]]),
        "all but member 1"
    );
    let (doc, _) = step(doc, DocEdit::DeleteNode { id: row });
    let (doc, over, grid) = grid(doc, block, ["i", "j"]);
    let (doc, _) = step(doc, redefined(u, grid));
    assert_unfit(&doc, list, &[m], &over);
    assert_kept(&doc);
}

/// **A member's key does not come to say its counts of the other index**
/// where the family's two are put in the other order, by way of a binder
/// each: `xs[2, 1]` is the copy at `k = 2`, or none. Red on a key of bare
/// counts, which reads the copy at `k = 1`.
#[test]
fn a_members_key_does_not_turn_about_with_its_familys_indices() {
    let (doc, _, [k, j], xs) = nested();
    let member = BodyRead::member(xs, &[2, 1]);
    let (doc, list) = insert(doc, listing(vec![Spell::One(member)]));
    assert_eq!(corners(&run(&doc), list), BTreeSet::from([[4, 0]]));

    let (apart, _) = step(doc.clone(), seated(j, 3, None));
    assert_unfit(&apart, list, &[k, j], &[k]);
    let (turned, _) = step(apart.clone(), seated(k, 3, Some(j)));
    assert_unfit(&turned, list, &[k, j], &[j, k]);
    assert_kept(&turned);

    // Put back, the family has the member again; an index of the same name
    // in its place is another one.
    let (back, _) = step(apart.clone(), seated(j, 3, Some(k)));
    assert_eq!(corners(&run(&back), list), BTreeSet::from([[4, 0]]));
    let (gone, _) = step(apart, DocEdit::DeleteVar { var: j.into() });
    let (again, second) = fixture::index_of(gone, "j", count(3), Some(k));
    assert_unfit(&again, list, &[k, j], &[k, second]);

    // Each count written again is of the index at its place now.
    let set = |doc: ProfileDoc, k, value| {
        let edit = DocEdit::SetStructuralParam {
            node: list,
            slot: SlotId::Index {
                seat: OperandSlot::Member(0),
                k,
            },
            expr: count(value),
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

/// **An index put within a family keeps what a list leaves out of it**: a
/// left-out member's key is the row at that count from then on, which is the
/// member's copies along the new index. Red if the edit is refused, or a
/// copy of the member comes in.
#[test]
fn an_index_put_within_leaves_out_the_copies_that_were() {
    let (doc, block) = doc();
    let (doc, k) = fixture::index(doc, "k", 3);
    let (doc, xs) = fixture::family_of(doc, block, vec![slide(TargetAxis::X, k, 2.0)]);
    let (doc, list) = insert(doc, listing(vec![Spell::less(xs, vec![vec![count(1)]])]));
    let rest = BTreeSet::from([[0, 0], [4, 0]]);
    assert_eq!(corners(&run(&doc), list), rest);
    let (doc, _) = fixture::index_of(doc, "h", count(2), Some(k));
    assert_eq!(corners(&run(&doc), list), rest);
    assert_kept(&doc);
}

/// **A pose read outside a node's evaluation asks the key too**, as a tool
/// that draws a held plane reads it: a plane on a face of `xs[2, 1]` is read
/// of that member, and refuses once the family has other indices, or its own
/// in the other order. Red if only a node's evaluation asks.
#[test]
fn a_pose_read_outside_a_node_is_of_its_member_or_of_none() {
    let (doc, block, at, xs) = nested();
    let mut doc = doc;
    let mut planes = Vec::new();
    for face in editor_core::all_faces(&run(&doc), block) {
        let face = Operand::select(BodyRead::member(xs, &[2, 1]), vec![face]);
        let mirror = Node::Mirror {
            body: BodyRead::plain(block),
            plane: editor_core::pose::RoleRead::plain(fixture::plane(face)),
        };
        let (next, mirror) = insert(doc, mirror);
        doc = next;
        let Some(Node::Mirror { plane, .. }) = doc.node(mirror) else {
            unreachable!("a mirror")
        };
        planes.push(plane.read);
    }
    let read = |doc: &ProfileDoc, plane| {
        let of = editor_core::pose::RoleRead::plain(plane);
        editor_core::eval::bound_pose(doc, &run(doc), OperandSlot::Tool, of, Tol::witness())
    };
    assert!(!planes.is_empty());
    for &plane in &planes {
        read(&doc, plane).expect("the member's plane");
    }
    for doc in turned(doc, at) {
        for &plane in &planes {
            let refused = read(&doc, plane).err();
            assert!(
                matches!(refused, Some(NodeErrorKind::MemberKeyUnfit { .. })),
                "{refused:?}"
            );
        }
    }
}

/// **A seat pointed at another family, its keys not written**: a key that
/// named a member names one there, at the same counts, and a row a row; where
/// the two families do not allow it the edit is refused, and says which key.
/// With the first family gone and a key of none of the new one's indices,
/// nobody can say which it named: a key as long as the new family's is a
/// member's, and any other is refused. Red if a member left out comes to leave
/// out a row.
#[test]
fn a_seat_pointed_at_another_family_keeps_a_member_a_member() {
    let (doc, block) = doc();
    let (doc, m, row) = fixture::row(doc, block, ("m", 3), TargetAxis::X, 2.0);
    let (doc, _, column) = fixture::row(doc, block, ("n", 3), TargetAxis::Y, 2.0);
    let (doc, [i, j], cells) = grid(doc, block, ["i", "j"]);
    let (doc, over, others) = grid(doc, block, ["p", "q"]);
    let less = |family| listing(vec![Spell::less(family, vec![vec![count(1)]])]);

    let (member, list) = insert(doc.clone(), less(row));
    let (row_gone, _) = step(member.clone(), DocEdit::DeleteNode { id: row });
    for doc in [member, row_gone] {
        assert_of_others(&doc, list, cells, (&[m], &[i, j]));
        let (doc, _) = step(doc, repointed(list, column));
        let rest = BTreeSet::from([[0, 0], [0, 4]]);
        assert_eq!(corners(&run(&doc), list), rest, "all but member 1");
        assert_kept(&doc);
    }

    let (rows, list) = insert(doc, less(cells));
    assert_of_others(&rows, list, row, (&[i], &[m]));
    let (moved, _) = step(rows.clone(), repointed(list, others));
    let rest = BTreeSet::from([[0, 0], [0, 2], [4, 0], [4, 2]]);
    assert_eq!(corners(&run(&moved), list), rest, "all but row 1");
    let (gone, _) = step(rows, DocEdit::DeleteNode { id: cells });
    assert_of_others(&gone, list, others, (&[i], &over));
}

/// The edit that points `list`'s entry at `read` is refused for the key that
/// it leaves out, as one of the indices `key` for a family over `over`, and
/// the sentence names both.
#[track_caller]
fn assert_of_others(
    doc: &ProfileDoc,
    list: RecipeNodeId,
    read: RecipeNodeId,
    (key, over): (&[VarId], &[VarId]),
) {
    let refused = doc.apply(&repointed(list, read), Tol::witness()).err();
    let Some(refused) = refused else {
        panic!("the edit lands")
    };
    let EditError::KeyOfOthers {
        at,
        key: found,
        over: keyed,
        ..
    } = &refused
    else {
        panic!("{refused:?}")
    };
    let left_out = Some(0);
    let seat = OperandSlot::Member(0);
    assert_eq!(*at, KeySeat { seat, left_out });
    let ids = |vars: &[editor_core::SpokenVar]| vars.iter().map(|var| var.id()).collect::<Vec<_>>();
    assert_eq!((&ids(found)[..], &ids(keyed)[..]), (key, over));
    let said = editor_core::Said(&refused, editor_core::Speaker::of(doc));
    let said = said.sentence().to_string();
    let list = |vars: &[VarId]| {
        let index = |&var| match doc.var_name(var) {
            Some(name) => format!("index {name}"),
            None => format!("index {var}"),
        };
        vars.iter().map(index).collect::<Vec<_>>().join(", then ")
    };
    for part in [
        "left-out member 1 at its".to_owned(),
        format!("by {}, and", list(key)),
        format!("told apart by {}.", list(over)),
    ] {
        assert!(said.contains(&part), "{part}: {said}");
    }
}

/// The keys that `list`'s first entry leaves out: each count's index and its
/// number.
fn left_out(doc: &ProfileDoc, list: RecipeNodeId) -> Vec<Vec<(VarId, i64)>> {
    let Some(Node::Assemble { members } | Node::Union { members }) = doc.node(list) else {
        panic!("no list")
    };
    let Bodies::Spelled(entries) = members else {
        panic!("a family")
    };
    let number = |at: &KeyCount<VarId>| {
        let read = BodyRead::keyed(at.of, vec![at.clone()]);
        let written = doc.written_body(&read, Operand::Var(at.of));
        (at.of, written.at[0].count.as_integer().expect("a number"))
    };
    let key = |key: &Vec<KeyCount<VarId>>| key.iter().map(number).collect();
    entries[0].left_out().iter().map(key).collect()
}

/// **A left-out key says what it is of by its own indices**, where it is no
/// key of the family that its entry read, or that one is gone: pointed at
/// another family over them, each count is of its own index, in the order
/// that the family has them now, and a row that is one there is taken. With
/// some of its indices there and some not, the edit is refused. Red if the
/// counts are taken by place.
#[test]
fn a_left_out_key_is_read_by_its_own_indices() {
    let (doc, block, at, xs) = nested();
    let [k, j] = at;
    let (doc, ys) = fixture::family_of(doc, block, vec![slide(TargetAxis::X, k, 2.0)]);
    let less = |key: Vec<Formula>| listing(vec![Spell::less(xs, vec![key])]);
    let gone = |doc: &ProfileDoc| step(doc.clone(), DocEdit::DeleteNode { id: xs }).0;

    let (member, list) = insert(doc.clone(), less(vec![count(2), count(1)]));
    let [_, after] = turned(gone(&member), at);
    let (stale, _, cells) = grid(doc.clone(), block, ["p", "q"]);
    let (stale, u) = declared(stale, "u", BodyRead::plain(xs));
    let (stale, through) = insert(stale, less_through(u, vec![count(2), count(1)]));
    let [_, stale] = turned(step(stale, redefined(u, cells)).0, at);
    for (doc, list) in [(&after, list), (&stale, through)] {
        let (doc, _) = step(doc.clone(), repointed(list, ys));
        assert_eq!(left_out(&doc, list), [[(j, 1), (k, 2)]]);
        assert_kept(&doc);
    }
    let (apart, _) = step(gone(&member), seated(j, 3, None));
    let (lost, _) = step(apart, DocEdit::DeleteVar { var: j.into() });
    let (lost, other) = fixture::index_of(lost, "h", count(3), Some(k));
    assert_of_others(&lost, list, ys, (&[k, j], &[k, other]));

    let (row, list) = insert(doc, less(vec![count(1)]));
    for doc in [row.clone(), gone(&row)] {
        let (doc, _) = step(doc, repointed(list, ys));
        assert_eq!(left_out(&doc, list), [[(k, 1)]]);
        assert_eq!(corners(&run(&doc), list), BTreeSet::from([[0, 0], [4, 0]]));
    }
    // The inner index alone is no row's.
    let [_, turned] = turned(gone(&row), at);
    assert_of_others(&turned, list, ys, (&[k], &[j, k]));
}

/// **A stale key that a named source holds is said as the source's**, whose
/// definition is where it is mended; the node that reads the source has no
/// key. Red if the refusal points at the node's seat.
#[test]
fn the_refusal_of_a_sources_key_names_the_source() {
    let (doc, block, at, xs) = nested();
    let (doc, one) = declared(doc, "one", BodyRead::member(xs, &[2, 1]));
    let face = editor_core::all_faces(&run(&doc), block)[0].clone();
    let face = Operand::select(BodyRead::plain(block), vec![face]);
    let mirror = Node::Mirror {
        body: BodyRead::plain(one),
        plane: editor_core::pose::RoleRead::plain(fixture::plane(face)),
    };
    let (doc, mirror) = insert(doc, mirror);
    let [_, turned] = turned(doc, at);
    let refused = refusal(&turned, mirror);
    assert!(
        matches!(refused, NodeErrorKind::MemberKeyUnfit { held: Some(held), .. } if held == one),
        "{refused:?}"
    );
    let said = editor_core::Said(&refused, editor_core::Speaker::of(&turned));
    let said = said.sentence().to_string();
    assert!(said.starts_with("one names a member of"), "{said}");
    assert!(said.contains("Recourse: redefine one: write"), "{said}");
    let mended = DocEdit::DefineVar {
        var: one.into(),
        def: VarDecl::source(BodyRead::member(xs, &[1, 2])),
        fresh: Vec::new(),
    };
    let (mended, _) = step(turned, mended);
    assert!(fixture::own_failure(&run(&mended), mirror).is_none());
}

/// **A left-out key that names nothing is taken only by the family that its
/// counts are of**, when its entry is pointed elsewhere: any other refuses
/// the edit.
#[test]
fn a_stale_left_out_key_is_pointed_only_at_its_own_family() {
    let (doc, block, over, xs) = nested();
    let (doc, u) = declared(doc, "u", BodyRead::plain(xs));
    let (doc, _, cells) = grid(doc, block, ["p", "q"]);
    let (doc, onto, others) = grid(doc, block, ["r", "s"]);
    let (doc, list) = insert(doc, less_through(u, vec![count(2), count(1)]));
    let (doc, _) = step(doc, redefined(u, cells));
    assert_unfit(&doc, list, &over, &doc.family_indices(u).unwrap());
    assert_of_others(&doc, list, others, (&over, &onto));
    let (doc, _) = step(doc, repointed(list, xs));
    let copies = BTreeSet::from([[0, 0], [2, 0], [4, 0]]);
    assert_eq!(corners(&run(&doc), list), copies);
}

/// The read at `seat` of `node`, as an edit that restates it takes it off
/// the document.
fn held(doc: &ProfileDoc, node: RecipeNodeId, seat: OperandSlot) -> SeatRead {
    doc.node(node).unwrap().seat_read(seat).expect("the seat")
}

fn written(node: RecipeNodeId, seat: OperandSlot, read: impl Into<SeatRead>) -> Edit {
    DocEdit::SetParam {
        node,
        slot: SlotId::Operand(seat),
        value: SlotValue::Read(read.into()),
        fresh: Vec::new(),
    }
}

/// **A read taken off the document and written back is not written again**:
/// a member's key that names nothing goes on naming nothing, over the read
/// it had and over another family's, and names its member over the family
/// that its counts are of. A member that a person writes there is by place.
/// Red if the slot door fills in a stated count's index, or the read taken
/// off the document leaves the index out.
#[test]
fn a_read_written_back_is_not_written_again() {
    let (doc, block, at, xs) = nested();
    let (doc, u) = declared(doc, "u", BodyRead::plain(xs));
    let (doc, _, cells) = grid(doc, block, ["p", "q"]);
    let (doc, over, others) = grid(doc, block, ["r", "s"]);
    let member = Spell::One(BodyRead::indexed(u, vec![count(2), count(1)]));
    let (doc, list) = insert(doc, listing(vec![member]));
    let (doc, _) = step(doc, redefined(u, cells));
    let seat = OperandSlot::Member(0);

    let read = held(&doc, list, seat);
    let json = serde_json::to_value(&read).unwrap();
    let back: SeatRead = serde_json::from_value(json).unwrap();
    assert_eq!(back, read, "the edit's file says each index");
    let (again, _) = step(doc.clone(), written(list, seat, back));
    assert_unfit(&again, list, &at, &doc.family_indices(u).unwrap());
    let onto = |family: RecipeNodeId| written(list, seat, read.clone().over(family.into()));
    let (elsewhere, _) = step(doc.clone(), onto(others));
    assert_unfit(&elsewhere, list, &at, &over);
    assert_kept(&elsewhere);
    let (home, _) = step(elsewhere.clone(), onto(xs));
    assert_eq!(corners(&run(&home), list), BTreeSet::from([[4, 0]]));

    let picked = BodyRead::member(others, &[2, 1]);
    let (picked, _) = step(elsewhere, written(list, seat, picked));
    assert_eq!(corners(&run(&picked), list), BTreeSet::from([[4, 2]]));
}

/// **A delete hands over a key as it is, and one edit mends the seat**: a
/// mirror of a fillet of a member that its family has no more reads that
/// member of the family, and none, once the fillet is deleted. The member
/// written again, by as many counts as the family now has, builds. Red if
/// the gesture writes the key by place, or the door keeps a count that the
/// read written has not.
#[test]
fn a_delete_hands_over_a_stale_key_as_it_is() {
    let (doc, block, at, xs) = nested();
    let edge = editor_core::all_edges(&run(&doc), block)[0].clone();
    let face = editor_core::all_faces(&run(&doc), block)[0].clone();
    let fillet = Node::Fillet {
        radius: len(0.1),
        selection: Operand::select(BodyRead::member(xs, &[2, 1]), vec![edge]),
    };
    let (doc, fillet) = insert(doc, fillet);
    let face = Operand::select(BodyRead::plain(block), vec![face]);
    let mirror = Node::Mirror {
        body: BodyRead::plain(fillet),
        plane: editor_core::pose::RoleRead::plain(fixture::plane(face)),
    };
    let (doc, mirror) = insert(doc, mirror);
    let [apart, turned] = turned(doc, at);
    let splice = editor_core::continuation::splice(&turned, fillet)
        .expect("the delete splices")
        .expect("the fillet is live");
    let mut gesture = editor_core::Recording::start(&turned, Tol::witness());
    splice
        .apply(&mut gesture)
        .expect("the mirror is handed over");
    let doc = gesture.finish().expect("the action finishes").doc;
    let [k, j] = at;
    assert_unfit(&doc, mirror, &[k, j], &[j, k]);

    let builds = |doc: &ProfileDoc| fixture::own_failure(&run(doc), mirror).is_none();
    let seat = OperandSlot::Body;
    let (mended, _) = step(doc, written(mirror, seat, BodyRead::member(xs, &[1, 2])));
    assert!(builds(&mended), "in the other order");
    let (fewer, _) = step(apart, written(mirror, seat, BodyRead::member(xs, &[2])));
    assert!(builds(&fewer), "over one index");
}

/// **The refusal says the key**: where it stands, each count with its index,
/// and the family's indices.
#[test]
fn the_refusal_says_the_key_and_its_counts() {
    let (doc, block, _, xs) = nested();
    let (doc, _, cells) = grid(doc, block, ["p", "q"]);
    let (doc, u) = declared(doc, "u", BodyRead::plain(xs));
    let (doc, list) = insert(doc, less_through(u, vec![count(2), count(1)]));
    let (doc, _) = step(doc, redefined(u, cells));
    let refused = refusal(&doc, list);
    let said = editor_core::Said(&refused, editor_core::Speaker::of(&doc));
    let said = said.sentence().to_string();
    for part in [
        "left-out member 1 at its",
        "by index k at 2, then index j at 1",
        "told apart by index p, then index q",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
}

/// **A key by indices that are not the family's is no written member**, for
/// the readers that take a member off the document and not off a run of it.
#[test]
fn a_written_key_of_other_indices_is_no_member() {
    let (doc, _, [k, j], xs) = nested();
    let key = |of: [Option<VarId>; 2]| {
        let at = |of| KeyCount {
            of,
            count: count(1),
        };
        BodyRead::keyed(xs, of.map(at).to_vec()).written_member(&doc)
    };
    assert_eq!(key([None, None]), Some(vec![1, 1]));
    assert_eq!(key([Some(k), Some(j)]), Some(vec![1, 1]));
    assert_eq!(key([Some(j), Some(k)]), None);
}

/// **A takeover leaves a key of the source's old family of none of the
/// new**, as a definition written by hand does: its counts come to say no
/// other member of a family over two indices, nor of one over another one.
#[test]
fn a_takeover_makes_no_key_another_members() {
    let (doc, block) = doc();
    let (doc, m, row) = fixture::row(doc, block, ("m", 3), TargetAxis::X, 2.0);
    let (doc, _, column) = fixture::row(doc, block, ("n", 3), TargetAxis::Y, 2.0);
    let (doc, _, cells) = grid(doc, block, ["i", "j"]);
    let (doc, u) = declared(doc, "u", BodyRead::plain(row));
    let (doc, list) = insert(doc, less_through(u, vec![count(1)]));
    for result in [column, cells] {
        let taken = editor_core::take_over(
            &doc,
            &[u],
            &Operand::Node(result),
            &EvalOptions::default(),
            &editor_core::CancelToken::new(),
            Tol::witness(),
        )
        .expect("taken over");
        let over = taken.doc.family_indices(u).unwrap();
        assert_unfit(&taken.doc, list, &[m], &over);
    }
}

/// **A split, an inline and a flatten carry each count with its index**: the
/// member read, and the one left out, are the same ones in the part and back
/// in the host. A key whose index stays behind stops the split, and the
/// refusal says which key.
#[test]
fn a_split_and_an_inline_carry_a_key() {
    // An index that stays in the host, so that the part mints other ids.
    let (host, block) = doc();
    let (host, _) = fixture::index(host, "stays", 2);
    let (nest, block, [k, j], xs) = nested_in((host, block));
    let entries = vec![
        Spell::less(
            xs,
            [[0, 0], [0, 1], [0, 2]]
                .map(|at| at.map(count).to_vec())
                .to_vec(),
        ),
        Spell::One(BodyRead::member(xs, &[0, 1])),
    ];
    let placed = |(doc, list): (ProfileDoc, RecipeNodeId)| {
        let here = geom_core::RigidMotion::identity();
        (fixture::in_world(doc, list, &here).0, list)
    };
    let (doc, list) = placed(insert(nest.clone(), listing(entries)));
    let split = |doc: &ProfileDoc| {
        let cut: BTreeSet<_> = (doc.ids().into_iter())
            .filter(|&id| id != RecipeNodeId::WORLD)
            .collect();
        editor_core::split(
            doc,
            &cut,
            editor_core::DocumentId::derive("a-key-in-a-part"),
            Tol::witness(),
            None,
            &editor_core::Stop::default(),
        )
    };
    let whole = BTreeSet::from([[0, 0], [2, 0], [4, 0]]);
    assert_eq!(corners(&run(&doc), list), whole);
    let out = split(&doc).expect("a key crosses with its family's binder");
    let in_part = out.node_map[&list];
    assert_eq!(corners(&run(&out.part), in_part), whole, "in the part");
    assert_kept(&out.part);
    let family = out.part.var_named("k").expect("`k` crosses");
    assert_ne!(family, k, "minted anew");

    let mut store = fixture::resolver::PartStore::default();
    store.insert(out.part.clone(), Tol::witness());
    let store: std::sync::Arc<dyn editor_core::PartResolver> = std::sync::Arc::new(store);
    let back = editor_core::inline(&out.remainder, out.instance, &store, Tol::witness());
    let back = back.expect("inlines");
    let here = back.node_map[&in_part];
    assert_eq!(corners(&run(&back.doc), here), whole, "inlined");
    let flat = fixture::round_trip::flat(&back);
    assert_eq!(corners(&run(&flat), here), whole, "flattened");
    assert_kept(&flat);

    // An index out of its family's binder is read by no node that goes: a
    // member read's, and a left-out key's.
    let stays = |doc: &ProfileDoc, key: Option<usize>| match split(doc).err() {
        Some(SplitError::PartEdit { error }) => match *error {
            EditError::KeyOfOthers { at, .. } => assert_eq!(at.left_out, key),
            other => panic!("{other:?}"),
        },
        other => panic!("{other:?}"),
    };
    let member = Spell::One(BodyRead::member(xs, &[2, 1]));
    let (doc, _) = placed(insert(nest.clone(), listing(vec![member])));
    let (apart, _) = step(doc, seated(j, 3, None));
    stays(&apart, None);
    let (gone, _) = step(apart, DocEdit::DeleteVar { var: j.into() });
    stays(&gone, None);

    let (doc, _, cells) = grid(nest, block, ["p", "q"]);
    let (doc, u) = declared(doc, "u", BodyRead::plain(xs));
    let (doc, _) = placed(insert(doc, less_through(u, vec![count(1), count(1)])));
    let (doc, _) = step(doc, redefined(u, cells));
    let (doc, _) = step(doc, DocEdit::DeleteNode { id: xs });
    let (doc, _) = step(doc, DocEdit::DeleteVar { var: j.into() });
    let (doc, _) = step(doc, DocEdit::DeleteVar { var: k.into() });
    stays(&doc, Some(0));
}

/// Copies of `xs[key]` under no constraint, over the index `name` of
/// `values` that `key` is written with, in the space `into`; no product.
fn copies(
    doc: ProfileDoc,
    (xs, into): (RecipeNodeId, VarId),
    (name, values): (&str, i64),
    key: impl Fn(Formula) -> Vec<Formula>,
) -> (ProfileDoc, VarId, RecipeNodeId) {
    let (doc, i) = fixture::index(doc, name, values);
    let of = BodyRead::indexed(xs, key(Formula::var(i, Dimension::Count)));
    let here = editor_core::stand().bundle();
    let (doc, ps) = insert(doc, Node::place(of, Operand::Var(into), here));
    // The first body of the world is the product, which would read them all.
    let none = DocEdit::SetProduct { product: None };
    let (doc, _) = step(fixture::yielded(doc, ps), none);
    (doc, i, ps)
}

/// The block in a new space, repeated there over new indices `names`, 3 by 3,
/// its copies standing by both.
fn in_a_space() -> (ProfileDoc, RecipeNodeId, [VarId; 2], RecipeNodeId) {
    let (doc, block) = doc();
    let (doc, space) = insert(doc, Node::Space);
    let space = doc.output(space, 0).expect("a space");
    let (doc, k) = fixture::index(doc, "k", 3);
    let (doc, j) = fixture::index_of(doc, "j", count(3), Some(k));
    let by = vec![slide(TargetAxis::X, k, 2.0), slide(TargetAxis::Y, j, 2.0)];
    let by = editor_core::Placed::of(&doc, Vec::new(), by).bundle();
    let node = Node::place(BodyRead::plain(block), Operand::Var(space), by);
    let (doc, xs) = insert(doc, node);
    (fixture::yielded(doc, xs), block, [k, j], xs)
}

/// The placement `ps` flattened.
#[track_caller]
fn flattened(doc: &ProfileDoc, ps: RecipeNodeId) -> ProfileDoc {
    let out = editor_core::flatten(doc, ps, Tol::witness());
    let out = out.unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_kept(&out.doc);
    out.doc
}

/// Flattening `ps` is refused for what `reader`, or the product, reads of its
/// copies.
#[track_caller]
fn untold(doc: &ProfileDoc, ps: RecipeNodeId, reader: Option<RecipeNodeId>) {
    match editor_core::flatten(doc, ps, Tol::witness()).err() {
        Some(editor_core::FlattenError::KeyUncarried {
            placement,
            reader: held,
        }) => assert_eq!((placement.id(), held.map(|held| held.id())), (ps, reader)),
        other => panic!("{other:?}"),
    }
}

/// **A flatten reads the member that the copy is of**: the placement's own
/// read says it, by its indices, so a reader's counts of those are put in for
/// them. Its copies are of one row at a count of their own (`g[2, i]`), of
/// the members one further on (`g[i + 1, 0]`), and of both indices in the
/// other order. A member read in a list, in a cut's tools, by a mirror, by
/// way of a source, by a further placement and in a fillet's selection reads
/// the same body after. Red if the key is passed on as a key of the
/// placement's indices, or its counts by place.
#[test]
fn a_flatten_reads_the_member_that_the_copy_is_of() {
    type Of = fn(Formula) -> Vec<Formula>;
    let cases: [(&str, Of, [i64; 2]); 2] = [
        ("a row", |i| vec![count(2), i], [4, 2]),
        (
            "one further on",
            |i| vec![Formula::add(i, count(1)).unwrap(), count(0)],
            [4, 0],
        ),
    ];
    for (what, of, at) in cases {
        let (doc, _, _, xs) = in_a_space();
        let (doc, apart) = insert(doc, Node::Space);
        let apart = doc.output(apart, 0).expect("a space");
        let (doc, i, ps) = copies(doc, (xs, apart), ("i", 2), of);
        let member = || BodyRead::member(ps, &[1]);
        let (doc, list) = insert(doc, listing(vec![Spell::One(member())]));
        let ev = run(&doc);
        // The member's own name of an entity of it.
        let own = |names: Vec<editor_core::StableName>| {
            let of = |name: &editor_core::StableName| match &name.path[..] {
                [editor_core::RoleSeg::Member { at, of }] if at[..] == [(i, 1)] => {
                    Some((**of).clone())
                }
                _ => None,
            };
            names.iter().find_map(of).expect("the member has one")
        };
        let face = own(editor_core::all_faces(&ev, ps));
        let edge = own(editor_core::all_edges(&ev, ps));
        let plane = || {
            let face = Operand::select(member(), vec![face.clone()]);
            editor_core::pose::RoleRead::plain(fixture::plane(face))
        };
        let mirror = Node::Mirror {
            body: member(),
            plane: plane(),
        };
        let (doc, mirror) = insert(doc, mirror);
        let (doc, one) = declared(doc, "one", member());
        let (doc, through) = insert(doc, listing(vec![Spell::One(BodyRead::plain(one))]));
        let here = editor_core::stand().bundle();
        let further = Node::place(member(), Operand::Var(VarId::WORLD), here);
        let (doc, further) = insert(doc, further);
        let fillet = Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(BodyRead::plain(one), vec![edge]),
        };
        let (doc, fillet) = insert(doc, fillet);
        let drawn = |doc: &ProfileDoc| {
            let ev = run(doc);
            let bodies = [list, through, further].map(|id| corners(&ev, id));
            assert_eq!(bodies, [(); 3].map(|()| BTreeSet::from([at])), "{what}");
            let volume = |id| ev.value(id).and_then(|v| v.payload.one_body()).flatten();
            [mirror, fillet].map(|id| {
                let body = volume(id)
                    .unwrap_or_else(|| panic!("{what}: {:?}", fixture::own_failure(&ev, id)));
                let body = fixture::in_space(body);
                let points = body.vertex_points();
                (points.into_iter())
                    .map(|(_, p)| [p.x, p.y, p.z].map(|v| (v * 1e6).round() as i64))
                    .collect::<BTreeSet<_>>()
            })
        };
        let before = drawn(&doc);
        assert_eq!(drawn(&flattened(&doc, ps)), before, "{what}");
    }
}

/// **A flatten reads the row that a row of copies is of**, less the members
/// that the copies left out are of; and where the copies are of members that
/// are no row, or that the family has more of, a read of all of them is
/// refused before an edit, with its reader. Red if the splice is re-pointed
/// at the whole family, or a left-out key kept by place.
#[test]
fn a_flatten_reads_the_row_that_the_copies_are_of_or_refuses() {
    let (doc, _, _, xs) = in_a_space();
    let less = |ps, key: &[i64]| {
        let key = key.iter().map(|&n| count(n)).collect();
        listing(vec![Spell::less(ps, vec![key])])
    };
    let (row, _, ps) = copies(doc.clone(), (xs, VarId::WORLD), ("i", 3), |i| {
        vec![count(2), i]
    });
    let rows = ps;
    let (row, list) = insert(row, less(ps, &[1]));
    let (row, all) = insert(row, listing(vec![Spell::all(BodyRead::plain(ps))]));
    for doc in [&row, &flattened(&row, ps)] {
        let ev = run(doc);
        assert_eq!(corners(&ev, list), BTreeSet::from([[4, 0], [4, 4]]));
        let whole = BTreeSet::from([[4, 0], [4, 2], [4, 4]]);
        assert_eq!(corners(&ev, all), whole);
    }

    let (fewer, _, ps) = copies(doc.clone(), (xs, VarId::WORLD), ("i", 2), |i| {
        vec![count(2), i]
    });
    let (fewer, list) = insert(fewer, listing(vec![Spell::all(BodyRead::plain(ps))]));
    untold(&fewer, ps, Some(list));
    let further = |i| vec![Formula::add(i, count(1)).unwrap(), count(0)];
    let (further, _, ps) = copies(doc.clone(), (xs, VarId::WORLD), ("i", 2), further);
    let (further, list) = insert(further, less(ps, &[1]));
    untold(&further, ps, Some(list));
    let product = Some(Operand::Node(rows));
    let (of_all, _) = step(row, DocEdit::SetProduct { product });
    untold(&of_all, rows, None);

    // A key that is none of the copies'.
    let (stale, i, ps) = copies(doc, (xs, VarId::WORLD), ("i", 3), |i| vec![count(2), i]);
    let (stale, list) = insert(stale, listing(vec![Spell::One(BodyRead::member(ps, &[1]))]));
    let (stale, h) = fixture::index(stale, "h", 1);
    let (stale, _) = step(stale, seated(i, 3, Some(h)));
    assert_unfit(&stale, list, &[i], &[h, i]);
    untold(&stale, ps, Some(list));
}

/// **A split and an inline keep the member that a copy of a family is of**,
/// of a placement over an index of its own: in the part, and back in the
/// host, and once what the inline leaves is flattened.
#[test]
fn a_split_and_an_inline_carry_a_key_of_copies() {
    let (doc, _, _, xs) = in_a_space();
    let (doc, apart) = insert(doc, Node::Space);
    let apart = doc.output(apart, 0).expect("a space");
    let (doc, _, ps) = copies(doc, (xs, apart), ("i", 2), |i| {
        vec![Formula::add(i, count(1)).unwrap(), count(0)]
    });
    let entry = Spell::One(BodyRead::member(ps, &[1]));
    let (doc, list) = insert(doc, listing(vec![entry]));
    let here = geom_core::RigidMotion::identity();
    let (doc, _) = fixture::in_world(doc, list, &here);
    let cut: BTreeSet<_> = (doc.ids().into_iter())
        .filter(|&id| id != RecipeNodeId::WORLD)
        .collect();
    let out = editor_core::split(
        &doc,
        &cut,
        editor_core::DocumentId::derive("copies-in-a-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .expect("splits");
    let member = BTreeSet::from([[4, 0]]);
    assert_eq!(corners(&run(&doc), list), member);
    let in_part = out.node_map[&list];
    assert_eq!(corners(&run(&out.part), in_part), member, "in the part");
    let mut store = fixture::resolver::PartStore::default();
    store.insert(out.part.clone(), Tol::witness());
    let store: std::sync::Arc<dyn editor_core::PartResolver> = std::sync::Arc::new(store);
    let back = editor_core::inline(&out.remainder, out.instance, &store, Tol::witness());
    let back = back.expect("inlines");
    let here = back.node_map[&in_part];
    assert_eq!(corners(&run(&back.doc), here), member, "inlined");
    let flat = flattened(
        &fixture::round_trip::flat(&back),
        back.node_map[&out.node_map[&ps]],
    );
    assert_eq!(corners(&run(&flat), here), member, "flattened");
}

/// **An edit of a list writes the entry that it writes**: the one beside it
/// goes on naming no member, though it is stated again with it.
#[test]
fn an_entry_stated_again_is_not_written_again() {
    let (doc, _, at, xs) = nested();
    let key = |at: [i64; 2]| Spell::One(BodyRead::indexed(xs, at.map(count).to_vec()));
    let less = Spell::less(xs, vec![vec![count(2)]]);
    for (what, entry) in [("a member", key([2, 1])), ("a family less a row", less)] {
        let (doc, list) = insert(doc.clone(), listing(vec![entry]));
        let [_, doc] = turned(doc, at);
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
    for (in_a_source, doc) in [(false, listed), (true, sourced)] {
        let what = if in_a_source { "a source" } else { "a list" };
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
        let said = match &refused {
            Some(PersistError::Snapshot(SnapshotError::OperandUnminted { var, .. })) => {
                !in_a_source && var.id() == foreign
            }
            Some(PersistError::Snapshot(SnapshotError::DefinitionReadsUnmintedVar {
                read,
                ..
            })) => in_a_source && *read == foreign,
            _ => false,
        };
        assert!(said, "{what}: {refused:?}");
    }
}

/// What one read of a member or a row is written at: a node's body seat, by
/// place, with which of the keys it leaves out, or a definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Site {
    Seat(RecipeNodeId, usize, Option<usize>),
    Definition(VarId),
}

/// **What a key names, by position in its family as it stands**, as the
/// evaluator reads a key that it accepts: the index at each count's place,
/// and its value; and whether that is a member, or a row.
#[derive(Debug, Clone, PartialEq)]
struct Took {
    at: Vec<(VarId, i64)>,
    member: bool,
}

impl Took {
    fn counts(&self) -> Vec<i64> {
        self.at.iter().map(|&(_, count)| count).collect()
    }
}

/// **Which member each keyed read of `doc` names**, by its place; `None`
/// where evaluation finds that its key names none, and no row for a reader
/// whose evaluation says nothing of it.
fn named(doc: &ProfileDoc) -> BTreeMap<Site, Option<Took>> {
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
    let at = |read: VarId, key: &[KeyCount<VarId>]| -> Option<Took> {
        let family = doc.yielding(doc.through_sources(read).read)?;
        let value = |at: &KeyCount<VarId>| {
            let written = doc.written(&editor_core::Expr::var(at.count, Dimension::Count));
            let env = ev.env.clone();
            editor_core::eval_count(&written, &env).ok()
        };
        let over = doc.binder_indices(family);
        let counts: Option<Vec<i64>> = key.iter().map(value).collect();
        Some(Took {
            member: key.len() == over.len(),
            at: over.into_iter().zip(counts?).collect(),
        })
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
    let (doc, v) = declared(doc, "v", BodyRead::plain(grid));
    let key = |at: &[i64]| at.iter().map(|&n| count(n)).collect::<Vec<_>>();
    let member = |read: Operand, at: &[i64]| BodyRead::indexed(read, key(at));
    let mut doc = doc;
    for entry in [
        Spell::One(member(xs.into(), &[2, 1])),
        Spell::One(member(v.into(), &[1, 2])),
        Spell::all(member(grid.into(), &[1])),
        Spell::less(xs, vec![key(&[2])]),
        Spell::One(member(u.into(), &[2])),
    ] {
        doc = insert(doc, listing(vec![entry])).0;
    }
    // No list leaves out a member of `xs` by both its indices: taking one
    // out of its binder would be refused for it.
    for (source, at) in [(u, &[1][..]), (v, &[1]), (v, &[0, 2])] {
        doc = insert(doc, less_through(source, key(at))).0;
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

/// Whether a member read of `doc` has a count more or fewer than its family
/// has indices, which no file holds yet
/// (work/refs/a-rank-change-leaves-readers-unsaveable.md).
fn misranked(doc: &ProfileDoc) -> bool {
    let off = |body: &BodyRead<VarId>| {
        let over = doc.family_indices(body.read);
        body.is_indexed() && over.is_some_and(|over| over.len() != body.at.len())
    };
    let definitions =
        doc.var_ids()
            .into_iter()
            .any(|var| match doc.var(var).map(|held| held.def()) {
                Some(VarDef::Select(select)) => off(&select.body),
                Some(VarDef::Source(body)) => off(body),
                _ => false,
            });
    let mut seats = doc.ids().into_iter().filter_map(|id| doc.node(id));
    definitions
        || seats.any(|node| {
            (node.body_reads().into_iter())
                .any(|(seat, read)| node.family_read(seat).is_none() && off(read))
        })
}

/// The index that `index` is seated after in `doc`, if any.
fn outer(doc: &ProfileDoc, index: VarId) -> Option<VarId> {
    let chain = doc.binder_indices(doc.binder_of(index)?);
    let at = chain.iter().position(|&held| held == index)?;
    chain.get(at.checked_sub(1)?).copied()
}

/// One edit that writes none of [`keyed`]'s keys.
fn draw(rng: &mut fuzz::Rng, doc: &ProfileDoc, indices: &[VarId], at: usize) -> Option<Edit> {
    let index = indices[rng.below(indices.len())];
    let families: Vec<VarId> = (doc.var_ids().into_iter())
        .filter(|&var| doc.yielding(var).is_some())
        .collect();
    let source = ["u", "v"][rng.below(2)];
    let lists: Vec<RecipeNodeId> = (doc.ids().iter().copied())
        .filter(|&id| {
            matches!(
                doc.node(id),
                Some(Node::Assemble { .. } | Node::Union { .. })
            )
        })
        .collect();
    let list = *lists.get(rng.below(lists.len().max(1)))?;
    Some(match rng.below(12) {
        // An index out of the one it is within, where there is one.
        0..=2 => {
            let within: Vec<VarId> = (indices.iter().copied())
                .filter(|&index| outer(doc, index).is_some())
                .collect();
            let index = within.get(rng.below(within.len().max(1)));
            seated(*index.unwrap_or(&indices[0]), 3, None)
        }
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
        // An entry restated over another family: its own key, if it has one,
        // with its indices, and those that it leaves out not said.
        9 | 10 => {
            let seat = OperandSlot::Member(0);
            let family = Operand::Var(*families.get(rng.below(families.len().max(1)))?);
            written(list, seat, doc.node(list)?.seat_read(seat)?.over(family))
        }
        _ => {
            // A list stated again, with a body more.
            let mut entries: Vec<_> = editor_core::continuation::entries(doc, list)?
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
                node: list,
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
/// again. A left-out key whose entry is pointed at another family names there
/// what it named, a member or a row, at the same counts. And a document that holds
/// each count of its keys saves and opens as itself. Red where a key is of
/// whichever indices stand at its counts' places.
#[test]
fn random_edits_leave_each_read_its_member_or_none() {
    let mut rng = fuzz::start("keys_by_index");
    let (start, indices) = keyed();
    let written = named(&start);
    assert_eq!(written.len(), 12, "every reader stands: {written:?}");
    let (mut landed, mut lost, mut again, mut pointed, mut kept) = (0, 0, 0, 0, 0);
    let mut turned = 0;
    for round in 0..fuzz::scaled(12) {
        let mut doc = start.clone();
        let mut written = written.clone();
        let mut held = written.clone();
        let mut ran = Vec::new();
        let mut gone: BTreeSet<Site> = BTreeSet::new();
        let mut turning = None;
        for at in 0..12 {
            // An index that came out of another, half the time takes it in:
            // the two in the other order. The first round begins so.
            let turn = turning.take().filter(|_| round == 0 || rng.below(2) == 0);
            let edit = match turn {
                Some((out, from)) => Some(seated(from, 3, Some(out))),
                None if (round, at) == (0, 0) => {
                    Some(seated(*indices.last().expect("`l`"), 3, None))
                }
                None => draw(&mut rng, &doc, &indices, at),
            };
            let Some(edit) = edit else {
                continue;
            };
            let Ok(applied) = doc.apply(&edit, Tol::witness()) else {
                continue;
            };
            // Over three indices a family is 27 copies, and a union of them
            // is the whole of the run.
            let deep = |&var: &VarId| {
                let over = applied.doc.family_indices(var);
                over.is_some_and(|over| over.len() > 2)
            };
            if applied.doc.var_ids().iter().any(deep) {
                continue;
            }
            if let DocEdit::DefineVar {
                var: editor_core::VarRef::Id(index),
                def: VarDecl::Index { after: None, .. },
                ..
            } = &edit
            {
                turning = outer(&doc, *index).map(|from| (*index, from));
            }
            turned += usize::from(turn.is_some());
            doc = applied.doc;
            landed += 1;
            let repointed = match &edit {
                DocEdit::SetParam { node, .. } => Some(*node),
                _ => None,
            };
            ran.push(edit);
            match editor_core::save(&doc, Tol::witness()) {
                Ok(text) => {
                    let back = editor_core::load(&text, Tol::witness()).expect("opens");
                    assert!(back.bit_eq(&doc), "round {round}: loads as itself");
                    kept += 1;
                }
                Err(refused) => assert!(
                    misranked(&doc),
                    "round {round}: {refused:?} after {ran:#?}\n{}",
                    fuzz::replay()
                ),
            }
            let before = std::mem::replace(&mut held, named(&doc));
            for (site, now) in held.clone() {
                if let (Site::Seat(node, 0, Some(_)), Some(now)) = (site, &now)
                    && repointed == Some(node)
                {
                    let was = &written[&site].as_ref().expect("written of a member");
                    let member = match before.get(&site) {
                        Some(Some(took)) => took.member,
                        _ => now.member,
                    };
                    assert_eq!(
                        (now.counts(), now.member),
                        (was.counts(), member),
                        "round {round}: {site:?} is pointed elsewhere by {ran:#?}\n{}",
                        fuzz::replay()
                    );
                    written.insert(site, Some(now.clone()));
                    pointed += 1;
                }
                let was = written[&site].as_ref().map(|took| &took.at);
                match now {
                    None => {
                        lost += 1;
                        gone.insert(site);
                    }
                    Some(now) => {
                        again += usize::from(gone.remove(&site));
                        assert_eq!(
                            Some(&now.at),
                            was,
                            "round {round}: {site:?} names another member after {ran:#?}\n{}",
                            fuzz::replay()
                        );
                    }
                }
            }
        }
    }
    println!(
        "{landed} edits landed, {turned} turned two indices about, {lost} reads named none, {again} named theirs again, \
         {pointed} were pointed elsewhere, {kept} documents saved"
    );
    assert!(
        turned > 0 && lost > 0 && pointed > 0 && kept > 0,
        "the walk moves the indices: {turned}, {lost}, {pointed}, {kept}"
    );
}
