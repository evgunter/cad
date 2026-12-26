//! **A list takes a family less members it names by key** (DESIGN
//! `[repetition]`, *Reading a family*; REFERENCES DM4 and DM6):
//! `[a, …xs less xs[k]]` at every seat that reads a `Bodies`.
//!
//! The fixture: a unit block, and a row of its copies two apart along x,
//! so the copy at index `i` stands between `2i` and `2i + 1`, and what a
//! list holds is read off the drawn bodies as the indices standing there
//! ([`standing`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use crate::fixture::{self, insert, step};
use editor_core::{
    AuthoredNode, Bodies, BodyRead, Dimension, DocEdit, EditError, EvalOptions, Evaluation,
    Formula, FreeValue, FreeVar, InputFault, LeftOutFault, Node, NodeErrorKind, Operand,
    OperandSlot, ProfileDoc, RecipeNodeId, SlotId, Spell, StableName, TargetAxis, VarDecl, VarId,
    VarName,
};
use geom_core::Tol;

/// A unit block, a row of `n` copies of it two apart along x, and the
/// row's index.
fn row_of(n: i64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, VarId) {
    let doc = ProfileDoc::empty_derived("a-list-leaves-out-members", Tol::witness());
    let square = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let (doc, block) = fixture::prism(doc, square, 1.0);
    let (doc, k, row) = fixture::row(doc, block, ("k", n), TargetAxis::X, 2.0);
    (doc, block, row, k)
}

fn count(i: i64) -> Formula {
    Formula::count(i)
}

/// `row` less the members at `keys`.
fn less(row: RecipeNodeId, keys: &[i64]) -> Spell<Formula> {
    Spell::less(row, keys.iter().map(|&i| vec![count(i)]).collect())
}

fn list(entries: Vec<Spell<Formula>>) -> Bodies<Formula> {
    Bodies::Spelled(entries)
}

fn assemble(entries: Vec<Spell<Formula>>) -> AuthoredNode {
    Node::Assemble {
        members: list(entries),
    }
}

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}

/// The indices of the copies of `block` standing in `id`'s body, which
/// is ∅ where there are none.
fn standing(ev: &Evaluation<f64>, id: RecipeNodeId, block: RecipeNodeId) -> Vec<i64> {
    let framed = |id| match ev.value(id).map(|v| v.payload.one_body()) {
        Some(Some(body)) => body,
        _ => panic!("{id:?} is no body: {:?}", ev.stand(id)),
    };
    let Some(held) = framed(id) else {
        return Vec::new();
    };
    let motion = framed(block)
        .expect("the block has a body")
        .relative(held)
        .expect("one space");
    let at: BTreeSet<i64> = held
        .body()
        .vertex_points()
        .map(|(_, p)| motion.map_or(p, |m| m.transform_point(p)).x)
        .map(|x| (x / 2.0 + 0.1).floor() as i64)
        .collect();
    at.into_iter().collect()
}

fn refusal(ev: &Evaluation<f64>, id: RecipeNodeId) -> NodeErrorKind {
    fixture::own_failure(ev, id)
        .unwrap_or_else(|| panic!("{id:?} builds: {:?}", ev.stand(id)))
        .kind
        .clone()
}

/// **Every reader of a `Bodies` takes the members that stay**, and names
/// them as it names them in the whole family: a union, an assemble, an
/// intersect of a row with a bar over all of it, and a subtract's tools.
/// Red if a seat reads the family whole, or keys a member by its place
/// among those left.
#[test]
fn every_list_seat_takes_a_family_less_a_member() {
    let (doc, block, row, _) = row_of(4);
    let bar = vec![(-0.5, 0.0), (8.0, 0.0), (8.0, 1.0), (-0.5, 1.0)];
    let own = fixture::space(&doc, block);
    let (doc, bar) = fixture::prism(doc, bar, 1.0);
    let still = editor_core::Placed::of(&doc, Vec::new(), Vec::new());
    let (doc, bar) = insert(
        doc,
        Node::place(
            BodyRead::plain(Operand::source(BodyRead::plain(bar))),
            Operand::Var(own),
            still.bundle(),
        ),
    );
    let (doc, joined) = insert(
        doc,
        Node::Union {
            members: list(vec![less(row, &[1])]),
        },
    );
    let (doc, whole) = insert(
        doc,
        Node::Union {
            members: list(vec![less(row, &[])]),
        },
    );
    let (doc, beside) = insert(doc, assemble(vec![less(row, &[0, 2])]));
    // The members that stay stand apart, so no material is in all three.
    let (doc, met) = insert(
        doc,
        Node::Intersect {
            members: list(vec![
                Spell::One(BodyRead::plain(bar)),
                less(row, &[0, 1, 2]),
            ]),
        },
    );
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(whole),
            tool: list(vec![less(row, &[2])]),
        },
    );
    let ev = run(&doc);
    for (what, id, stay) in [
        ("a union", joined, vec![0, 2, 3]),
        ("a union leaving none out", whole, vec![0, 1, 2, 3]),
        ("an assemble leaving two out", beside, vec![1, 3]),
        ("an intersect leaving three out", met, vec![3]),
        ("a cut by all but one", cut, vec![2]),
    ] {
        assert_eq!(standing(&ev, id, block), stay, "{what}");
    }
    let names = |id: RecipeNodeId| -> BTreeSet<StableName> {
        let all = fixture::table(&ev, id).iter().map(|(name, _)| name.clone());
        all.map(|name| fixture::renoded(&name, id, whole)).collect()
    };
    let (less, all) = (names(joined), names(whole));
    assert!(less.len() < all.len(), "a member's names are gone");
    assert!(less.is_subset(&all), "the others are named as they were");
}

/// **A key is read as a member's is**: one outside the family's range
/// refuses typed, naming it; the members that stay follow the count.
/// Red if a key is wrapped, clamped or passed over.
#[test]
fn a_left_out_key_outside_the_family_is_unresolved_and_typed() {
    let (doc, block, row, k) = row_of(3);
    let (doc, rest) = insert(doc, assemble(vec![less(row, &[1])]));
    for (n, stay) in [(3, vec![0, 2]), (5, vec![0, 2, 3, 4]), (2, vec![0])] {
        let doc = fixture::recount(doc.clone(), k, count(n));
        assert_eq!(standing(&run(&doc), rest, block), stay, "at a count of {n}");
    }
    let short = fixture::recount(doc, k, count(1));
    assert!(
        matches!(
            refusal(&run(&short), rest),
            NodeErrorKind::MemberLeftOut { input, at, fault: LeftOutFault::NoSuchMember }
                if input == row && at == [1]
        ),
        "the key left the range"
    );
}

/// **A key left out twice is refused**: at the door where the two are
/// written alike, however the second is written, and at evaluation where
/// two variables come to one value. A key of the wrong rank is refused at
/// the door.
#[test]
fn a_key_named_twice_is_refused() {
    let (doc, _, row, _) = row_of(3);
    let twice = |refused: EditError| match refused {
        EditError::IndexedRead { fault, .. } => fault,
        other => panic!("an indexed-read refusal, not {other:?}"),
    };
    let seat = OperandSlot::Member(0);
    let written = fixture::insert_refused(&doc, assemble(vec![less(row, &[1, 0, 1])]));
    assert_eq!(twice(written), InputFault::LeftOutTwice { seat, key: 2 });
    let ranked = Spell::less(row, vec![vec![count(0), count(1)]]);
    assert_eq!(
        twice(fixture::insert_refused(&doc, assemble(vec![ranked]))),
        InputFault::LeftOutRank {
            seat,
            key: 0,
            found: 2,
            rank: 1
        }
    );

    // The slot door writes a key's index, and cannot make two one.
    let (held, rest) = insert(doc.clone(), assemble(vec![less(row, &[1, 0])]));
    let slot = SlotId::LeftOut {
        entry: 0,
        key: 1,
        k: 0,
    };
    let set = |i| DocEdit::SetStructuralParam {
        node: rest,
        slot,
        expr: count(i),
        fresh: Vec::new(),
    };
    let refused = editor_core::apply(&held, &set(1), Tol::witness())
        .expect_err("the second key would be the first");
    assert_eq!(twice(refused), InputFault::LeftOutTwice { seat, key: 1 });
    let (moved, _) = step(held, set(2));
    assert!(matches!(moved.node(rest), Some(Node::Assemble { .. })));

    // Two variables may come to one value, which only evaluation sees.
    let named = |doc: ProfileDoc, name: &str, value| {
        let def = VarDecl::Free(FreeVar::Count { value });
        let name = VarName::new(name).unwrap();
        step(doc, DocEdit::DeclareVar { name, def }).0
    };
    let doc = named(named(doc, "a", 1), "b", 2);
    let read =
        |name: &'static str| vec![Formula::named(VarName::from_static(name), Dimension::Count)];
    let twins = Spell::less(row, vec![read("a"), read("b")]);
    let (doc, rest) = insert(doc, assemble(vec![twins]));
    let _ = run(&doc).value(rest).expect("two keys leave two out");
    let var = doc.var_named("b").unwrap();
    let (doc, _) = step(
        doc,
        DocEdit::SetVarValue {
            var: var.into(),
            value: FreeValue::Count(1),
        },
    );
    assert!(
        matches!(
            refusal(&run(&doc), rest),
            NodeErrorKind::MemberLeftOut { input, at, fault: LeftOutFault::Twice } if input == row && at == [1]
        ),
        "two keys of one member"
    );
}

/// **The entry is what a file holds**: saved and loaded it is the same
/// document, and a splice that leaves none out is written as it was
/// before keys could be. A file naming a key twice refuses.
#[test]
fn a_left_out_key_is_saved_and_loaded() {
    let (doc, _, row, _) = row_of(3);
    let (doc, rest) = insert(doc, assemble(vec![less(row, &[1])]));
    let (doc, _) = insert(doc, assemble(vec![less(row, &[])]));
    let text = editor_core::save(&doc, Tol::witness()).expect("saves");
    let loaded = editor_core::load(&text, Tol::witness()).expect("loads");
    assert!(loaded.bit_eq(&doc), "the same document");
    assert_eq!(text.matches("\"less\"").count(), 1, "only where a key is");
    let key = doc
        .slot(
            rest,
            SlotId::LeftOut {
                entry: 0,
                key: 0,
                k: 0,
            },
        )
        .expect("the key is a slot");
    let id = serde_json::to_string(&key).unwrap();
    let (head, tail) = text.split_once("\"less\"").expect("the keys are written");
    let again = tail.replacen(&id, &format!("{id}], [{id}"), 1);
    assert!(
        editor_core::load(&format!("{head}\"less\"{again}"), Tol::witness()).is_err(),
        "one key written twice"
    );
}

/// **A mate reads no member the list leaves out** ([`member_of`], the
/// mate vocabulary's one gate): a face of one is none of the `⊔`'s, and a
/// face of any other is that member's.
///
/// [`member_of`]: editor_core::member_of
#[test]
fn a_face_of_a_left_out_member_is_none_of_the_lists() {
    let (doc, _, row, k) = row_of(3);
    let (doc, whole) = insert(doc, assemble(vec![less(row, &[])]));
    let (doc, rest) = insert(doc, assemble(vec![less(row, &[1])]));
    let ev = run(&doc);
    let faces = editor_core::all_faces(&ev, whole);
    assert_eq!(faces.len(), 18, "six for each of the three");
    for name in faces {
        let of = match name.path.as_slice() {
            [editor_core::RoleSeg::From { of, .. }] => match of.path.first() {
                Some(editor_core::RoleSeg::Member { at, .. }) => at.clone(),
                other => panic!("a member's name, not {other:?}"),
            },
            other => panic!("a name the list carries, not {other:?}"),
        };
        let name = fixture::renoded(&name, whole, rest);
        let read = editor_core::member_of(&doc, &editor_core::SitedRef::new(rest, name));
        assert_eq!(read.is_some(), of != [(k, 1)], "the face of member {of:?}");
    }
}

/// **A list keeps what it leaves out through a split and an inline**:
/// moved into a part with the row it reads, and brought back, it holds
/// the members it held.
#[test]
fn a_split_and_an_inline_carry_what_a_list_leaves_out() {
    use crate::fixture::resolver::{PartStore, with_resolver};
    let corners = |doc: &ProfileDoc, opts: &EvalOptions| {
        let ev = fixture::run(doc, opts);
        let body = fixture::product_in_world(doc, &ev, Tol::witness()).expect("gathers");
        let at = |x: f64| (x * 8.0).round() as i64;
        let points = body.points().map(|(_, p)| [at(p.x), at(p.y), at(p.z)]);
        points.collect::<BTreeSet<_>>()
    };
    let (line, _, row, _) = row_of(3);
    let (table, _, grid, _) = grid_of(2);
    let cases = [
        (line, less(row, &[1]), 2),
        (table.clone(), cells(grid, &[1], &[]), 2),
        (table.clone(), cells(grid, &[1], &[&[1, 0]]), 1),
        (table, cells(grid, &[], &[&[1], &[2, 0]]), 3),
    ];
    for (doc, entry, blocks) in cases {
        let what = format!("{entry:?}");
        let (doc, rest) = insert(doc, assemble(vec![entry]));
        let (doc, _) = fixture::place(doc, rest);
        let before = corners(&doc, &EvalOptions::default());
        assert_eq!(before.len(), 8 * blocks, "{what}");
        let cut: BTreeSet<_> = doc.ids().into_iter().collect();
        let part = editor_core::DocumentId::derive("a-list-leaves-out-members-part");
        let split = fixture::split_world(&doc, &cut, part, Tol::witness(), None)
            .unwrap_or_else(|e| panic!("{what} splits: {e}"));
        let mut store = PartStore::default();
        store.insert(split.part.clone(), Tol::witness());
        let opts = with_resolver(store.clone());
        let there = corners(&split.remainder, &opts);
        assert_eq!(there, before, "{what}, in a part");
        let resolver: std::sync::Arc<dyn editor_core::PartResolver> = std::sync::Arc::new(store);
        let back = editor_core::inline(&split.remainder, split.instance, &resolver, Tol::witness())
            .unwrap_or_else(|e| panic!("{what} inlines: {e}"));
        assert_eq!(corners(&back.doc, &opts), before, "{what}, and back");
    }
}

/// **A `⊔` that leaves out one of the cut's world copies is not the part's
/// product**, which delivers every one of them: with the product reading
/// it, a split of both is refused, and lands where the `⊔` lists them all.
/// Red if a splice counts as its whole family there.
#[test]
fn a_cut_list_less_a_world_copy_is_not_the_parts_product() {
    let (doc, _, row, _) = row_of(3);
    let (doc, each) = fixture::place_each(doc, row);
    let far = vec![(0.0, 5.0), (1.0, 5.0), (1.0, 6.0), (0.0, 6.0)];
    let (doc, far) = fixture::prism(doc, far, 1.0);
    let (doc, far) = fixture::place(doc, far);
    let part = || editor_core::DocumentId::derive("leaves-out-part");
    for (keys, lands) in [(&[][..], true), (&[1], false)] {
        let entries = vec![less(each, keys), Spell::One(BodyRead::plain(far))];
        let (doc, rest) = insert(doc.clone(), assemble(entries));
        let product = Some(Operand::Node(rest));
        let (doc, _) = step(doc, DocEdit::SetProduct { product });
        let cut: BTreeSet<_> = doc.ids().into_iter().collect();
        let split = fixture::split_world(&doc, &cut, part(), Tol::witness(), None);
        match split {
            Ok(_) => assert!(lands, "less {keys:?} splits"),
            Err(editor_core::SplitError::ProductReadSevered { .. }) => {
                assert!(!lands, "less {keys:?} is refused");
            }
            Err(other) => panic!("less {keys:?}: {other}"),
        }
    }
}

/// **The kept evaluation is the fresh one**: a list whose left-out key
/// moves, or that leaves out another number of keys, is built again over
/// a prior run. Red if a key's value is not in the content key.
#[test]
fn a_moved_key_rebuilds_the_list() {
    let (doc, block, row, _) = row_of(3);
    let (doc, rest) = insert(doc, assemble(vec![less(row, &[1])]));
    let mut prior = run(&doc);
    for (keys, stay) in [
        (&[2][..], vec![0, 1]),
        (&[2, 0][..], vec![1]),
        (&[][..], vec![0, 1, 2]),
    ] {
        let members = list(vec![less(row, keys)]);
        let (doc, _) = step(
            doc.clone(),
            DocEdit::SetMembers {
                node: rest,
                members,
            },
        );
        prior = fixture::run_with_prior(&doc, &prior);
        assert_eq!(standing(&prior, rest, block), stay, "leaving out {keys:?}");
    }
}

/// **Which of two splices leaves a key out is in the content key**: one key
/// moved from the first to the second is built again over a prior run. Red
/// if the content key does not hash which entry leaves a member out.
#[test]
fn a_key_moved_between_two_splices_rebuilds_the_list() {
    let (doc, block, row, _) = row_of(3);
    let (doc, q) = fixture::index(doc, "q", 3);
    let slide = Formula::mul(fixture::scalar_of(q), fixture::len(2.0)).unwrap();
    let up = (editor_core::Coord::slide(TargetAxis::Y), fixture::len(5.0));
    let across = (editor_core::Coord::slide(TargetAxis::X), slide);
    let (doc, other) = fixture::family_of(doc, block, vec![across, up]);
    let (doc, rest) = insert(doc, assemble(vec![less(row, &[1]), less(other, &[])]));
    let corners = |ev: &Evaluation<f64>| {
        let body = ev.value(rest).expect("a value").payload.one_body();
        let body = body.expect("a body").expect("not ∅").body();
        let at = |(_, p): (_, geom_core::Point3<f64>)| (p.x.round() as i64, p.y.round() as i64);
        body.vertex_points().map(at).collect::<BTreeSet<_>>()
    };
    let prior = run(&doc);
    let members = list(vec![less(row, &[]), less(other, &[1])]);
    let edit = DocEdit::SetMembers {
        node: rest,
        members,
    };
    let (doc, _) = step(doc, edit);
    let fresh = corners(&run(&doc));
    assert_ne!(fresh, corners(&prior), "the premise: another body");
    let kept = fixture::run_with_prior(&doc, &prior);
    assert_eq!(corners(&kept), fresh, "the kept run is the fresh one");
}

/// **A key left out of a family whose index is nested under another names
/// no member of it** (DESIGN `[repetition.keys]`): it is short enough to be
/// a row's, and is of another index than the family's outermost. The list
/// refuses, saying so, and the document saves and opens. Red if the key is
/// read as the row at its count.
#[test]
fn a_key_of_a_family_nested_under_another_index_names_none_of_it() {
    let nested = |doc: &ProfileDoc, k: VarId| {
        let (doc, h) = fixture::index(doc.clone(), "h", 2);
        let after = Some(Formula::var(h, Dimension::Count));
        let edit = DocEdit::DefineVar {
            var: k.into(),
            def: VarDecl::Index {
                count: count(3),
                after,
            },
            fresh: Vec::new(),
        };
        editor_core::apply(&doc, &edit, Tol::witness()).map(|applied| applied.doc)
    };
    for keys in [&[0][..], &[0, 1]] {
        let (doc, _, row, k) = row_of(3);
        let (doc, list) = insert(doc, assemble(vec![less(row, keys)]));
        let nested = nested(&doc, k).expect("the edit lands");
        assert_unfit(&nested, list, &format!("{keys:?}"));
    }
    // A row, read or left out: what was row 1 is not member (1, …) of a
    // family of three indices.
    for entry in [&[1][..], &[]] {
        let (doc, _, grid, [i, _]) = grid_of(2);
        let out: &[&[i64]] = if entry.is_empty() { &[&[1]] } else { &[] };
        let (doc, list) = insert(doc, assemble(vec![cells(grid, entry, out)]));
        let nested = nested(&doc, i).expect("the edit lands");
        assert_unfit(&nested, list, &format!("row {entry:?} less {out:?}"));
    }
    // Read whole, the family may be keyed otherwise, and the file opens.
    let (doc, _, row, k) = row_of(3);
    let (doc, _) = insert(doc, assemble(vec![less(row, &[])]));
    let doc = nested(&doc, k).expect("no reader names a member");
    let text = editor_core::save(&doc, Tol::witness()).expect("saves");
    assert!(editor_core::load(&text, Tol::witness()).is_ok(), "opens");
}

/// `list` refuses a key that names no member, and `doc` saves and opens.
#[track_caller]
fn assert_unfit(doc: &ProfileDoc, list: RecipeNodeId, what: &str) {
    let why = refusal(&run(doc), list);
    assert!(
        matches!(why, NodeErrorKind::MemberKeyUnfit { .. }),
        "{what}: {why:?}"
    );
    let text = editor_core::save(doc, Tol::witness()).expect("saves");
    assert!(editor_core::load(&text, Tol::witness()).is_ok(), "{what}");
}

/// **The at-rest check reads what a list holds**: a block standing where a
/// member that the list leaves out stood overlaps nothing, and one standing
/// at a member that stays is an interference. Red if the check reads the
/// family whole.
#[test]
fn a_member_left_out_overlaps_nothing_at_rest() {
    let (doc, block, row, _) = row_of(3);
    let over = |doc: ProfileDoc, entries: Vec<Spell<Formula>>| {
        let (doc, all) = insert(doc, assemble(entries));
        let ev = run(&doc);
        assert!(ev.value(all).is_some(), "{:?}", ev.stand(all));
        let findings = fixture::at_rest(&doc, &ev).unwrap_or_else(|e| panic!("refused: {e}"));
        fixture::interference(&findings).len()
    };
    let (doc, stood) = fixture::stood_in(doc, block, block);
    let beside = || Spell::One(BodyRead::plain(stood));
    assert_eq!(over(doc.clone(), vec![less(row, &[0]), beside()]), 0);
    assert_eq!(over(doc.clone(), vec![less(row, &[1]), beside()]), 1);
    // Of members written out, each entry holds its own.
    let one = |i| Spell::One(BodyRead::indexed(Operand::Node(row), vec![count(i)]));
    assert_eq!(over(doc.clone(), vec![one(1), one(2), beside()]), 0);
    assert_eq!(over(doc, vec![one(0), beside()]), 1);
}

/// **The refusals say that a member is left out**, and what to do about
/// that: none tells a person to read the family whole, which would put the
/// member back.
#[test]
fn a_refused_key_says_that_it_is_left_out() {
    let (doc, _, row, _) = row_of(3);
    let door = |entry| fixture::insert_refused(&doc, assemble(vec![entry])).to_string();
    let twice = door(less(row, &[1, 1]));
    let ranked = door(Spell::less(row, vec![vec![count(0), count(1)]]));
    assert!(
        ranked.contains("2 indices"),
        "how many were found: {ranked}"
    );
    let (held, past) = insert(doc.clone(), assemble(vec![less(row, &[7])]));
    let ev = run(&held);
    let past = ev.node_error(past).expect("refused").kind.to_string();
    assert!(past.contains("[7]"), "{past}");
    for said in [twice, ranked, past] {
        assert!(
            said.contains("leave") || said.contains("left out"),
            "{said}"
        );
        assert!(!said.contains("whole"), "{said}");
    }
    let slot = SlotId::LeftOut {
        entry: 0,
        key: 1,
        k: 0,
    };
    assert_eq!(
        slot.label(profile::ReadAs::default()),
        "entry 1's left-out member (2)"
    );
}

/// **A pick of the family through a copy of the list holds the members
/// that stay**, by the variable the list read it through.
#[test]
fn a_pick_of_the_family_through_a_copy_holds_the_members_that_stay() {
    let (doc, _, row, _) = row_of(3);
    let (doc, rest) = insert(doc, assemble(vec![less(row, &[0])]));
    let (doc, copy) = insert(doc, fixture::stood(rest));
    let read = doc.output(row, 0).unwrap();
    let pick = Operand::pick(Operand::Node(copy), vec![read]);
    let (doc, _) = step(
        doc,
        DocEdit::SetProduct {
            product: Some(pick),
        },
    );
    let ev = run(&doc);
    let product = editor_core::product_recorded(&doc, &ev, Tol::witness()).expect("it gathers");
    let xs: BTreeSet<i64> = product
        .body
        .points()
        .map(|(_, p)| (p.x * 2.0).round() as i64)
        .collect();
    assert_eq!(xs.len(), 4, "two blocks: {xs:?}");
}

fn deleted(doc: &ProfileDoc, id: RecipeNodeId) -> ProfileDoc {
    let splice = editor_core::continuation::splice(doc, id)
        .expect("the delete splices")
        .expect("the node is live");
    let mut recording = editor_core::Recording::start(doc, Tol::witness());
    splice.apply(&mut recording).expect("the splice applies");
    recording.finish().expect("the action finishes").doc
}

/// What the product's list, or the slot itself, holds, written out.
fn shown(doc: &ProfileDoc) -> String {
    let var = doc.product().expect("a product");
    match doc.operation_of(var).and_then(|at| doc.node(at)) {
        Some(node @ Node::Assemble { .. }) => match node.written(doc) {
            Node::Assemble { members } => format!("{members:?}"),
            _ => unreachable!("written as it is"),
        },
        _ => format!("{var:?}"),
    }
}

/// **A member handed back rejoins its family** (DM6): a fillet of one
/// member, shown beside the family less that member, is deleted, and the
/// list shows the family as before. A member some other key leaves out
/// stays out; a member of another family stays an entry of its own; a
/// `⊔` left holding the one family is the slot's no more, unless something
/// else reads it.
#[test]
fn a_member_handed_back_rejoins_its_family() {
    let (doc, block, row, _) = row_of(4);
    let (doc, world) = fixture::place_each(doc, row);
    let family = doc.output(world, 0).unwrap();
    let edge = editor_core::all_edges(&run(&doc), block)[0].clone();
    let (doc, other) = insert(doc, fixture::stood(block));
    let fillet = |doc, i| {
        let selection = Operand::select(
            BodyRead::indexed(Operand::Var(family), vec![count(i)]),
            vec![edge.clone()],
        );
        insert(
            doc,
            Node::Fillet {
                radius: fixture::len(0.1),
                selection,
            },
        )
    };
    let product = |doc: ProfileDoc, entries: Vec<Spell<Formula>>| {
        let (doc, all) = insert(doc, assemble(entries));
        let product = Some(Operand::Node(all));
        step(doc, DocEdit::SetProduct { product }).0
    };
    let single = Spell::One(BodyRead::plain(other));
    let out = |keys: &[i64]| {
        Spell::less(
            Operand::Var(family),
            keys.iter().map(|&i| vec![count(i)]).collect(),
        )
    };
    let before = doc.clone();
    let (doc, rounded) = fillet(doc, 1);
    let result = Spell::One(BodyRead::plain(rounded));

    let listed = product(
        doc.clone(),
        vec![single.clone(), out(&[3, 1]), result.clone()],
    );
    let was = product(doc.clone(), vec![single.clone(), out(&[3])]);
    assert_eq!(shown(&deleted(&listed, rounded)), shown(&was));

    // The family alone, in the slot's own list, is the slot's again.
    let alone = deleted(
        &product(doc.clone(), vec![out(&[1]), result.clone()]),
        rounded,
    );
    assert_eq!(alone.product(), Some(family), "the slot reads the family");

    // A list that stood before the fillet stays, holding the family.
    let (older, list) = insert(before, assemble(vec![out(&[1])]));
    let (older, later) = fillet(older, 1);
    let members = vec![out(&[1]), Spell::One(BodyRead::plain(later))];
    let edit = DocEdit::SetMembers {
        node: list,
        members: Bodies::Spelled(members),
    };
    let (older, _) = step(older, edit);
    let slot = Some(Operand::Node(list));
    let (older, _) = step(older, DocEdit::SetProduct { product: slot });
    let family_alone = product(doc.clone(), vec![out(&[])]);
    assert_eq!(shown(&deleted(&older, later)), shown(&family_alone));

    // A list that something else reads too stays.
    let entries = vec![out(&[1]), result.clone()];
    let (read_twice, own) = insert(doc.clone(), assemble(entries));
    let (read_twice, copy) = insert(read_twice, fixture::stood(own));
    let slot = Some(Operand::Node(own));
    let (read_twice, _) = step(read_twice, DocEdit::SetProduct { product: slot });
    let after = deleted(&read_twice, rounded);
    assert!(after.node(own).is_some() && after.node(copy).is_some());
    assert_eq!(shown(&after), shown(&family_alone), "holding the family");

    // A list that does not leave the member out is handed the member.
    let member = Spell::One(BodyRead::indexed(Operand::Var(family), vec![count(1)]));
    let handed = deleted(&product(doc.clone(), vec![out(&[2]), result]), rounded);
    assert_eq!(
        shown(&handed),
        shown(&product(doc, vec![out(&[2]), member]))
    );
}

/// A unit block and a grid of its copies, `i` in 0..3 two apart along x and
/// `j` in 0..n two apart along y.
fn grid_of(n: i64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, [VarId; 2]) {
    let (doc, block, ..) = row_of(1);
    let (doc, i) = fixture::index(doc, "i", 3);
    let (doc, j) = fixture::index_of(doc, "j", count(n), Some(i));
    let slide = |axis, index| {
        let by = Formula::mul(fixture::scalar_of(index), fixture::len(2.0)).unwrap();
        (editor_core::Coord::slide(axis), by)
    };
    let slides = vec![slide(TargetAxis::X, i), slide(TargetAxis::Y, j)];
    let (doc, grid) = fixture::family_of(doc, block, slides);
    (doc, block, grid, [i, j])
}

/// The splice of `grid`'s row `row`, or of all of it, less `keys`.
fn cells(grid: RecipeNodeId, row: &[i64], keys: &[&[i64]]) -> Spell<Formula> {
    let key = |key: &[i64]| key.iter().map(|&i| count(i)).collect::<Vec<_>>();
    let read = BodyRead::indexed(Operand::Node(grid), key(row));
    Spell::less(read, keys.iter().map(|at| key(at)).collect())
}

/// The keys of the copies of `block` standing in `id`'s body.
fn held(ev: &Evaluation<f64>, id: RecipeNodeId, block: RecipeNodeId) -> Vec<[i64; 2]> {
    let framed = |id| match ev.value(id).map(|v| v.payload.one_body()) {
        Some(Some(body)) => body,
        _ => panic!("{id:?} is no body: {:?}", ev.stand(id)),
    };
    let Some(held) = framed(id) else {
        return Vec::new();
    };
    let motion = framed(block)
        .expect("the block has a body")
        .relative(held)
        .expect("one space");
    let at = |v: f64| (v / 2.0 + 0.1).floor() as i64;
    let cells: BTreeSet<[i64; 2]> = held
        .body()
        .vertex_points()
        .map(|(_, p)| motion.map_or(p, |m| m.transform_point(p)))
        .map(|p| [at(p.x), at(p.y)])
        .collect();
    cells.into_iter().collect()
}

/// **A key shorter than the family's is a row of it** (DESIGN
/// `[repetition]`: "`xs[i]` is row `i`"): a list reads a row, all but a
/// row, and a row less one of its members, at every seat that reads a
/// `Bodies`, each member by the family's name for it; and a row follows the
/// inner count, down to none. Red if a short key names one member, if a
/// larger count adds a member of a row left out, or if a row with nothing
/// in it does not resolve.
#[test]
fn a_short_key_is_a_row_that_follows_its_count() {
    let (doc, block, grid, [_, j]) = grid_of(2);
    let lists = [
        ("a row", cells(grid, &[1], &[])),
        ("all but a row", cells(grid, &[], &[&[0]])),
        ("a row less one", cells(grid, &[1], &[&[1, 0]])),
        ("less a row and one", cells(grid, &[], &[&[0], &[2, 1]])),
    ];
    let want = |what: &str, n: i64| -> Vec<[i64; 2]> {
        let every = (0..3).flat_map(|i| (0..n).map(move |j| [i, j]));
        every
            .filter(|&[i, j]| match what {
                "a row" => i == 1,
                "all but a row" => i != 0,
                "a row less one" => i == 1 && j != 0,
                _ => i != 0 && [i, j] != [2, 1],
            })
            .collect()
    };
    let (doc, whole) = insert(
        doc,
        Node::Union {
            members: list(vec![cells(grid, &[], &[])]),
        },
    );
    for (what, entry) in lists {
        let named = what.contains("one");
        let (doc, joined) = insert(
            doc.clone(),
            Node::Union {
                members: list(vec![entry.clone()]),
            },
        );
        let (doc, beside) = insert(doc, assemble(vec![entry.clone()]));
        let (doc, cut) = insert(
            doc,
            Node::Subtract {
                from: BodyRead::plain(whole),
                tool: list(vec![entry]),
            },
        );
        for n in [3, 1, 0] {
            // A member left out by its own key has to be there.
            if named && n < 2 {
                continue;
            }
            let ev = run(&fixture::recount(doc.clone(), j, count(n)));
            let stay = want(what, n);
            assert_eq!(held(&ev, joined, block), stay, "{what} of {n}, united");
            assert_eq!(held(&ev, beside, block), stay, "{what} of {n}, assembled");
            let every = (0..3).flat_map(|i| (0..n).map(move |j| [i, j]));
            let rest: Vec<_> = every.filter(|cell| !stay.contains(cell)).collect();
            assert_eq!(held(&ev, cut, block), rest, "{what} of {n}, cut away");
        }
        let ev = run(&doc);
        let names = |id: RecipeNodeId| -> BTreeSet<StableName> {
            let all = fixture::table(&ev, id).iter().map(|(name, _)| name.clone());
            all.map(|name| fixture::renoded(&name, id, whole)).collect()
        };
        assert!(names(joined).is_subset(&names(whole)), "{what}: the names");
    }
}

/// **A row of a family with no member is asked again over a kept run**: the
/// family's value says neither its rank nor its outer count then, and
/// whether the row is there hangs on both. Red if the answer of the run
/// before is kept.
#[test]
fn an_empty_row_is_asked_again_over_a_kept_run() {
    let (doc, block, grid, [i, _]) = grid_of(0);
    let (doc, k) = fixture::index(doc, "n", 0);
    let by = Formula::mul(fixture::scalar_of(k), fixture::len(2.0)).unwrap();
    let slides = vec![(editor_core::Coord::slide(TargetAxis::X), by)];
    let (doc, line) = fixture::family_of(doc, block, slides);
    let row = cells(grid, &[1], &[]);
    let member = Spell::One(BodyRead::indexed(Operand::Node(line), vec![count(1)]));
    let (doc, id) = insert(doc, assemble(vec![row.clone()]));
    let stood = run(&doc);
    assert!(stood.value(id).is_some(), "a row with no member in it");

    let gone = |ev: &Evaluation<f64>, of| {
        matches!(
            refusal(ev, id),
            NodeErrorKind::MemberOutOfRange { input, .. } if input == of
        )
    };
    let fewer = fixture::recount(doc.clone(), i, count(1));
    let none = fixture::run_with_prior(&fewer, &stood);
    assert!(gone(&none, grid), "no row 1 of one row");
    let back = fixture::run_with_prior(&doc, &none);
    assert!(back.value(id).is_some(), "and again of three");

    let reads = |entry| {
        let members = list(vec![entry]);
        step(doc.clone(), DocEdit::SetMembers { node: id, members }).0
    };
    let one = fixture::run_with_prior(&reads(member), &stood);
    assert!(gone(&one, line), "no member 1 of an empty line");
    let back = fixture::run_with_prior(&reads(row), &one);
    assert!(back.value(id).is_some(), "and the row again");
}

/// **A row is refused where a member is**: past the outer count, unresolved
/// and typed; a key named again in a row that is left out, as twice, at the
/// door and where two variables come to it; a key outside the row that is
/// read, as no member of it; and a short key at a seat for one body, by its
/// rank. Red if a row clamps, or if two keys that name one member pass.
#[test]
fn a_row_is_refused_where_a_member_is() {
    let (doc, _, grid, [i, _]) = grid_of(2);
    let failure = |doc: &ProfileDoc, id| refusal(&run(doc), id);
    let (read, row) = insert(doc.clone(), assemble(vec![cells(grid, &[2], &[])]));
    let (left, rest) = insert(doc.clone(), assemble(vec![cells(grid, &[], &[&[2]])]));
    let fewer = |doc: ProfileDoc| fixture::recount(doc, i, count(2));
    assert!(matches!(
        failure(&fewer(read), row),
        NodeErrorKind::MemberOutOfRange { input, at } if input == grid && at == [2]
    ));
    assert!(matches!(
        failure(&fewer(left), rest),
        NodeErrorKind::MemberLeftOut { input, at, fault: LeftOutFault::NoSuchMember }
            if input == grid && at == [2]
    ));
    let (other, row) = insert(doc.clone(), assemble(vec![cells(grid, &[1], &[&[0, 1]])]));
    assert!(matches!(
        failure(&other, row),
        NodeErrorKind::MemberLeftOut { at, fault: LeftOutFault::OutsideTheRow, .. } if at == [0, 1]
    ));
    let door = |doc: &ProfileDoc, node| match fixture::insert_refused(doc, node) {
        EditError::IndexedRead { fault, .. } => fault,
        other => panic!("an indexed-read refusal, not {other:?}"),
    };
    let seat = OperandSlot::Member(0);
    for keys in [[&[1][..], &[1, 0]], [&[1, 0], &[1]]] {
        let twice = door(&doc, assemble(vec![cells(grid, &[], &keys)]));
        assert_eq!(twice, InputFault::LeftOutTwice { seat, key: 1 });
    }
    // A row read and left out by one entry, by itself or by all of it.
    let within = InputFault::LeftOutRow { seat, key: 0 };
    let row_out = assemble(vec![cells(grid, &[1], &[&[1]])]);
    assert_eq!(door(&doc, row_out), within);
    // One member is read as itself.
    for keys in [&[][..], &[&[1][..]], &[&[1, 0]]] {
        let spliced = door(&doc, assemble(vec![cells(grid, &[1, 0], keys)]));
        assert_eq!(spliced, InputFault::SplicedMember { seat }, "{keys:?}");
    }
    let long = InputFault::LeftOutRank {
        seat,
        key: 0,
        found: 3,
        rank: 2,
    };
    assert_eq!(
        door(&doc, assemble(vec![cells(grid, &[], &[&[0, 0, 0]])])),
        long
    );
    let row = BodyRead::indexed(Operand::Node(grid), vec![count(1)]);
    let one = assemble(vec![Spell::One(row)]);
    let ranked = InputFault::IndexRank {
        seat,
        found: 1,
        rank: 2,
    };
    assert_eq!(door(&doc, one), ranked, "one body is a member's");

    let name = VarName::new("a").unwrap();
    let def = VarDecl::Free(FreeVar::Count { value: 1 });
    let (doc, _) = step(doc, DocEdit::DeclareVar { name, def });
    let a = Formula::named(VarName::from_static("a"), Dimension::Count);
    let keys = vec![vec![count(1)], vec![a, count(0)]];
    let (doc, rest) = insert(doc, assemble(vec![Spell::less(grid, keys)]));
    assert!(matches!(
        failure(&doc, rest),
        NodeErrorKind::MemberLeftOut { at, fault: LeftOutFault::Twice, .. } if at == [1, 0]
    ));
}

/// **A file holds a row as the read it is, with a shorter key**, and a list
/// whose members are written out one by one stays as it was written: neither
/// the save nor the load makes a row of them. Red if either form becomes the
/// other.
#[test]
fn a_row_is_saved_and_a_list_written_out_stays_so() {
    let (doc, block, grid, [_, j]) = grid_of(2);
    let (doc, row) = insert(doc, assemble(vec![cells(grid, &[1], &[&[1, 0]])]));
    let one = |j| BodyRead::indexed(Operand::Node(grid), vec![count(1), count(j)]);
    let out = vec![Spell::One(one(0)), Spell::One(one(1))];
    let (doc, written) = insert(doc, assemble(out));
    let text = editor_core::save(&doc, Tol::witness()).expect("saves");
    let loaded = editor_core::load(&text, Tol::witness()).expect("loads");
    assert!(loaded.bit_eq(&doc), "the same document");
    assert_eq!(text.matches("\"All\"").count(), 1, "one splice: {text}");
    let ev = run(&fixture::recount(loaded, j, count(3)));
    assert_eq!(held(&ev, row, block), [[1, 1], [1, 2]], "the row follows");
    assert_eq!(
        held(&ev, written, block),
        [[1, 0], [1, 1]],
        "the list does not"
    );
}

/// **A file that splices one member opens, and reads that member**: a door
/// before this one wrote such an entry where it was asked to. An edit beside
/// it goes through, and it is written nowhere else. Red if the load refuses
/// it, or if the list can not be edited for it.
#[test]
fn a_file_that_splices_one_member_opens() {
    let (doc, block, grid, _) = grid_of(2);
    let one = BodyRead::indexed(Operand::Node(grid), vec![count(1), count(0)]);
    let (doc, id) = insert(doc, assemble(vec![Spell::One(one)]));
    let text = editor_core::save(&doc, Tol::witness()).expect("saves");
    /// Every read of one body of an assemble, spliced.
    fn spliced(value: &mut serde_json::Value, within: bool) -> usize {
        use serde_json::Value;
        match value {
            Value::Object(held) if within && held.contains_key("at") => {
                *value = serde_json::json!({ "All": value.take() });
                1
            }
            Value::Object(held) => {
                let within = |key: &str| within || key == "Assemble";
                held.iter_mut().map(|(k, v)| spliced(v, within(k))).sum()
            }
            Value::Array(held) => held.iter_mut().map(|v| spliced(v, within)).sum(),
            _ => 0,
        }
    }
    let text = crate::wire::doctored(&text, |file| {
        let nodes = &mut file["snapshot"]["nodes"];
        assert_eq!(spliced(nodes, false), 1, "the one entry: {nodes}");
    });
    let loaded = editor_core::load(&text, Tol::witness()).expect("it opens");
    assert_eq!(held(&run(&loaded), id, block), [[1, 0]]);

    let kept = editor_core::continuation::entries(&loaded, id).expect("a list");
    let mut members: Vec<_> = kept.into_iter().map(|entry| entry.kept).collect();
    assert!(members[0].is_splice(), "{members:?}");
    members.push(cells(grid, &[2], &[]));
    let members = list(members);
    let (beside, _) = step(loaded, DocEdit::SetMembers { node: id, members });
    let stand = held(&run(&beside), id, block);
    assert_eq!(stand, [[1, 0], [2, 0], [2, 1]]);
}

/// **A list left with one row is no family for the product to read**: the
/// fillet of one member, deleted, gives it back into its row, and the list
/// stays. Red if the slot comes to read the family whole.
#[test]
fn a_list_left_with_one_row_stays() {
    let (doc, block, grid, _) = grid_of(2);
    let edge = editor_core::all_edges(&run(&doc), block)[0].clone();
    let (doc, world) = fixture::place_each(doc, grid);
    let read = BodyRead::indexed(Operand::Node(world), vec![count(1), count(0)]);
    let selection = Operand::select(read, vec![edge]);
    let radius = fixture::len(0.1);
    let (doc, fillet) = insert(doc, Node::Fillet { radius, selection });
    let entries = vec![
        cells(world, &[1], &[&[1, 0]]),
        Spell::One(BodyRead::plain(fillet)),
    ];
    let (doc, id) = insert(doc, assemble(entries));
    let product = Some(Operand::Node(id));
    let (doc, _) = step(doc, DocEdit::SetProduct { product });
    let after = deleted(&doc, fillet);
    assert!(after.node(id).is_some(), "the list stays");
    let entries = editor_core::continuation::entries(&after, id).expect("a list");
    let [entry] = &entries[..] else {
        panic!("one entry: {entries:?}")
    };
    assert!(entry.reads.is_splice() && entry.reads.left_out().is_empty());
    assert_eq!(entry.reads.read().at.len(), 1, "its row: {entry:?}");
}

/// **A gather of a row, or of all but one, is as many pieces as it lists**:
/// the checks find nothing in it, as in a gather of the whole. Red if the
/// checks look for the family's pieces, or for none.
#[test]
fn the_checks_count_a_rows_pieces() {
    let (doc, _, grid, _) = grid_of(2);
    for entry in [
        cells(grid, &[], &[]),
        cells(grid, &[1], &[]),
        cells(grid, &[1], &[&[1, 0]]),
        cells(grid, &[], &[&[1]]),
    ] {
        let what = format!("{entry:?}");
        let (doc, id) = insert(doc.clone(), assemble(vec![entry]));
        let (doc, _) = fixture::place(doc, id);
        let cfg = editor_core::ChecksConfig {
            unused: editor_core::Advisory::Off,
            ..editor_core::ChecksConfig::default()
        };
        let stop = editor_core::Stop::default();
        let report = editor_core::run_checks(&doc, &run(&doc), &cfg, &stop, Tol::witness());
        let findings = report.expect("the product gathers").findings;
        assert!(findings.is_empty(), "{what}: {findings:?}");
    }
}

/// **What a list holds of a row, every other reader reads**: a mate's name,
/// the at-rest check, a kept evaluation, a delete. Red if one of them reads
/// the whole family for a short key, or leaves none of it out.
#[test]
fn every_reader_of_a_list_reads_a_row() {
    let (doc, block, grid, [i, _]) = grid_of(2);
    let (doc, whole) = insert(doc, assemble(vec![cells(grid, &[], &[])]));
    let (doc, row) = insert(doc, assemble(vec![cells(grid, &[1], &[])]));
    let (doc, rest) = insert(doc, assemble(vec![cells(grid, &[], &[&[1]])]));
    let ev = run(&doc);
    let faces = editor_core::all_faces(&ev, whole);
    assert_eq!(faces.len(), 36, "six for each of the six");
    for name in faces {
        let in_row = format!("{:?}", name.path).contains(&format!("({i:?}, 1)"));
        let reads = |of| {
            let name = fixture::renoded(&name, whole, of);
            editor_core::member_of(&doc, &editor_core::SitedRef::new(of, name)).is_some()
        };
        assert_eq!([reads(row), reads(rest)], [in_row, !in_row], "{name:?}");
    }

    let over = |entries: Vec<Spell<Formula>>| {
        let (doc, stood) = fixture::stood_in(doc.clone(), block, block);
        let beside = Spell::One(BodyRead::plain(stood));
        let entries = entries.into_iter().chain([beside]).collect();
        let (doc, _) = insert(doc, assemble(entries));
        let findings = fixture::at_rest(&doc, &run(&doc)).expect("answers");
        fixture::interference(&findings).len()
    };
    assert_eq!(over(vec![cells(grid, &[0], &[])]), 1, "it stands in row 0");
    assert_eq!(over(vec![cells(grid, &[1], &[])]), 0);
    assert_eq!(over(vec![cells(grid, &[], &[&[0]])]), 0);
    assert_eq!(over(vec![cells(grid, &[], &[&[1]])]), 1);

    let mut prior = ev;
    for (entry, stay) in [
        (cells(grid, &[2], &[]), vec![[2, 0], [2, 1]]),
        (cells(grid, &[2], &[&[2, 0]]), vec![[2, 1]]),
        (cells(grid, &[], &[&[2], &[1]]), vec![[0, 0], [0, 1]]),
    ] {
        let members = list(vec![entry]);
        let edit = DocEdit::SetMembers { node: row, members };
        let (doc, _) = step(doc.clone(), edit);
        prior = fixture::run_with_prior(&doc, &prior);
        assert_eq!(held(&prior, row, block), stay, "over a kept run");
    }
}
