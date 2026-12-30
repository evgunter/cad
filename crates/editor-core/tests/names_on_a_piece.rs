//! **What a boolean makes over an assembled operand says the piece it is on**
//! (`names/README.md`, N1): a wall that a tool cuts in several pieces is one
//! entity on each, and over an instance's copy its name says which copy.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use crate::blocks::block;
use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, len};
use editor_core::appearance::{Attr, Rgba8};
use editor_core::names::{EntityKey, EntityRef, Entry};
use editor_core::{
    Bodies, BodyRead, Coord, DocEdit, EntityKind, EvalOptions, Evaluation, Node, Operand,
    OperandSlot, PieceStep, PieceWay, ProfileDoc, RecipeNodeId, RoleSeg, SlotId, SlotValue,
    StableName, TargetAxis,
};
use geom_core::Tol;

/// How far apart a list stands its two bodies: the plates, and the pairs.
const PLATES: f64 = 5.0;
const PAIRS: f64 = 11.0;

fn read(n: RecipeNodeId) -> BodyRead<editor_core::Formula> {
    BodyRead::plain(Operand::Node(n))
}

fn up(doc: ProfileDoc, of: RecipeNodeId, by: f64) -> (ProfileDoc, RecipeNodeId) {
    fixture::copy_of(doc, of, vec![(Coord::slide(TargetAxis::Z), len(by))])
}

fn listed(doc: ProfileDoc, members: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    let members = Bodies::spelled(members.iter().copied().map(read).collect());
    fixture::insert(doc, Node::Assemble { members })
}

/// A plate and a copy of it, in one list.
fn pair(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let (doc, plate) = block(doc, (0.0, 12.0), (0.0, 4.0), 0.5);
    let (doc, plate) = fixture::insert(doc, fixture::stood(plate));
    let (doc, copy) = up(doc, plate, PLATES);
    listed(doc, &[plate, copy])
}

/// Two copies of the pair in one list: four plates, two lists deep.
fn pairs(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let (doc, pair) = pair(doc);
    let (doc, one) = up(doc, pair, 0.0);
    let (doc, two) = up(doc, pair, PAIRS);
    listed(doc, &[one, two])
}

fn empty(id: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(id, Tol::witness())
}

fn applied(doc: &ProfileDoc, edit: &DocEdit<editor_core::ProfileProgram>) -> ProfileDoc {
    doc.apply(edit, Tol::witness()).expect("applies").doc
}

fn producing(doc: &ProfileDoc, at: RecipeNodeId) -> ProfileDoc {
    let product = Some(Operand::Node(at));
    applied(doc, &DocEdit::SetProduct { product })
}

/// A bar over every plate, `x` along them.
fn bar(doc: ProfileDoc, x: (f64, f64)) -> (ProfileDoc, RecipeNodeId) {
    let (doc, bar) = block(doc, x, (1.0, 2.0), 60.0);
    let (doc, bar) = fixture::insert(doc, fixture::stood(bar));
    up(doc, bar, -9.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Op {
    Cut,
    Intersect,
}

/// `of` and a bar that is over every plate of it.
fn with_a_bar(doc: ProfileDoc, op: Op, of: RecipeNodeId, i: i32) -> (ProfileDoc, RecipeNodeId) {
    let at = f64::from(i);
    let (doc, bar) = match op {
        Op::Cut => bar(doc, (1.0 + 2.0 * at, 2.0 + 2.0 * at)),
        Op::Intersect => bar(doc, (0.0 - at, 11.0 - at)),
    };
    let node = match op {
        Op::Cut => Node::Subtract {
            from: read(of),
            tool: Bodies::spelled(vec![read(bar)]),
        },
        Op::Intersect => Node::Intersect {
            members: Bodies::spelled(vec![read(of), read(bar)]),
        },
    };
    fixture::insert(doc, node)
}

/// The names that `node`'s table has, less its body's, each one entity's.
fn names(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeSet<StableName> {
    assert!(ev.stand(node).is_ok(), "{:?}", ev.node_error(node));
    let table = ev.table_at(node).expect("a table");
    let mut out = BTreeSet::new();
    for (name, entry) in table.iter().filter(|(n, _)| n.kind != EntityKind::Body) {
        assert!(matches!(entry, Entry::Unique(_)), "a tie: {name}");
        out.insert(name.clone());
    }
    out
}

fn longest(names: &BTreeSet<StableName>) -> usize {
    let written = |n| serde_json::to_string(n).expect("writes").len();
    names.iter().map(written).max().expect("a name")
}

/// **Two plain bars through a list of two copies of a list**, one cut each,
/// and two more: every wall on every plate is an entity of its own, the
/// product reads, and no name grows with the cuts. The same over an
/// instance of a part that is the list, and for an intersect. Red where a
/// piece's own pieces are named otherwise than the result names them: the
/// second cut's product panicked.
#[test]
fn booleans_through_a_list_of_lists_tell_every_wall_apart() {
    for placed in [false, true] {
        for op in [Op::Cut, Op::Intersect] {
            let what = format!("{op:?}, placed: {placed}");
            let mut store = PartStore::new();
            let (part, all) = pairs(empty("piece-lists"));
            let (mut doc, mut at) = if placed {
                let part = store.insert(producing(&part, all), Tol::witness());
                fixture::insert(empty("piece-host"), fixture::mated_instance(part))
            } else {
                (part, all)
            };
            let opts = with_resolver(store);
            let mut sizes = Vec::new();
            for i in 0..4 {
                (doc, at) = with_a_bar(doc, op, at, i);
                let ev = fixture::run(&doc, &opts);
                let names = names(&ev, at);
                assert!(names.len() >= 4 * 26, "{what}: {}", names.len());
                sizes.push(longest(&names));
                let doc = producing(&doc, at);
                let ev = fixture::run(&doc, &opts);
                let whole = editor_core::product(&doc, &ev, Tol::witness());
                assert!(whole.is_ok(), "{what}, {i}: {:?}", whole.err());
            }
            if op == Op::Cut {
                let (first, last) = (sizes[1], sizes[3]);
                assert!(last <= first + 8, "{what}: {sizes:?}");
            }
        }
    }
}

/// Two instances of the part that is a pair of plates.
fn two_copies() -> (ProfileDoc, [RecipeNodeId; 2], EvalOptions, PartStore) {
    let mut store = PartStore::new();
    let (part, both) = pair(empty("piece-pair"));
    let part = store.insert(producing(&part, both), Tol::witness());
    let (doc, a) = fixture::insert(empty("piece-pair-host"), fixture::mated_instance(part));
    let (doc, b) = fixture::insert(doc, fixture::mated_instance(part));
    let opts = with_resolver(store.clone());
    (doc, [a, b], opts, store)
}

/// **A boolean over a copy of an assembled part, re-pointed at another copy
/// of it, has no name in common with what it was**: a selection refuses, and
/// does not go to the other copy in silence. Red where a name says the piece
/// by the part's read alone.
#[test]
fn a_boolean_over_a_copy_says_which_copy_its_entities_are_of() {
    let (doc, [a, b], opts, _) = two_copies();
    for op in [Op::Cut, Op::Intersect] {
        let (doc, at) = with_a_bar(doc.clone(), op, a, 0);
        let of_a = names(&fixture::run(&doc, &opts), at);
        assert!(of_a.len() >= 2 * 26, "{op:?}: {}", of_a.len());
        let slot = match op {
            Op::Cut => OperandSlot::From,
            Op::Intersect => OperandSlot::Member(0),
        };
        let doc = applied(
            &doc,
            &DocEdit::SetParam {
                node: at,
                slot: SlotId::Operand(slot),
                value: SlotValue::from(Operand::Node(b)),
                fresh: Vec::new(),
            },
        );
        let of_b = names(&fixture::run(&doc, &opts), at);
        assert_eq!(of_a.len(), of_b.len());
        let both: Vec<_> = of_a.intersection(&of_b).collect();
        assert!(both.is_empty(), "{op:?}: {} of {}", both.len(), of_a.len());
    }
}

/// **Every edge of a boolean over a placed part can be selected and saved**,
/// and is itself when the document is read back. Red where a name spells a
/// read of the part's as this document's, which no save takes.
#[test]
fn an_edge_of_a_boolean_over_a_copy_is_saved_as_it_is_selected() {
    let (doc, [a, _], opts, _) = two_copies();
    for op in [Op::Cut, Op::Intersect] {
        let (doc, at) = with_a_bar(doc.clone(), op, a, 0);
        let edges = names(&fixture::run(&doc, &opts), at);
        let edges: Vec<_> = (edges.into_iter())
            .filter(|n| n.kind == EntityKind::Edge)
            .collect();
        assert!(edges.len() >= 24, "{op:?}: {}", edges.len());
        let mut refused = Vec::new();
        for edge in edges {
            let fillet = Node::Fillet {
                radius: len(0.05),
                selection: Operand::select(at, vec![edge.clone()]),
            };
            let (doc, _) = fixture::insert(doc.clone(), fillet);
            match editor_core::save(&doc, Tol::witness()) {
                Ok(text) => {
                    let back = editor_core::load(&text, Tol::witness()).expect("reads back");
                    let ev = fixture::run(&back, &opts);
                    assert!(names(&ev, at).contains(&edge), "{edge}");
                }
                Err(why) => refused.push(format!("{edge}: {why}")),
            }
        }
        assert!(refused.is_empty(), "{op:?}: {refused:#?}");
    }
}

/// The ways that `name` says, of the piece that it is on.
fn ways(name: &StableName) -> Vec<PieceWay> {
    let on = name.path.iter().filter_map(|seg| match seg {
        RoleSeg::OnPiece(ways) => Some(ways.clone()),
        _ => None,
    });
    on.flatten().collect()
}

/// The faces of `node` that a tool brought in, by the ways that they say.
fn walls(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeSet<Vec<PieceWay>> {
    let names = names(ev, node);
    let faces = names.iter().filter(|n| n.kind == EntityKind::Face);
    let said: BTreeSet<_> = faces.map(ways).filter(|w| !w.is_empty()).collect();
    said
}

/// Whether any name in `name` says a piece.
fn says_a_piece(name: &StableName) -> bool {
    format!("{name:?}").contains("OnPiece")
}

fn out(doc: &ProfileDoc, node: RecipeNodeId) -> editor_core::VarId {
    doc.output(node, 0).expect("a body")
}

/// **What the way is, over each operand**: each list's read of its member,
/// and an instance where it goes in through one, whose part's reads follow.
/// An intersect says first which of its operands it is. A second cut says
/// what the first says. Red where a step is left out or said twice.
#[test]
fn a_way_is_each_list_and_instance_down_to_the_piece() {
    use PieceStep::{Of, Through};
    let (part, all) = pairs(empty("way-lists"));
    let reads = |doc: &ProfileDoc, at| match doc.node(at) {
        Some(Node::Assemble { members }) => members.reads().map(|r| r.read).collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    let outer = reads(&part, all);
    let inner_list = part
        .ids()
        .into_iter()
        .find(|&id| id != all && matches!(part.node(id), Some(Node::Assemble { .. })));
    let inner = reads(&part, inner_list.expect("the pair"));
    let within: BTreeSet<PieceWay> = (outer.iter())
        .flat_map(|&o| inner.iter().map(move |&i| vec![Of(o), Of(i)]))
        .collect();
    let mut store = PartStore::new();
    let held = store.insert(producing(&part, all), Tol::witness());
    let (host, copy) = fixture::insert(empty("way-host"), fixture::mated_instance(held));
    let opts = with_resolver(store);
    for (doc, at, instance) in [(part, all, None), (host, copy, Some(copy))] {
        let under = |seat: Option<editor_core::VarId>| -> BTreeSet<Vec<PieceWay>> {
            let own = seat.map(Of).into_iter().chain(instance.map(Through));
            let own: PieceWay = own.collect();
            within
                .iter()
                .map(|w| vec![[&own[..], w].concat()])
                .collect()
        };
        let (cut_doc, cut) = with_a_bar(doc.clone(), Op::Cut, at, 0);
        let (cut_doc, again) = with_a_bar(cut_doc, Op::Cut, cut, 1);
        let ev = fixture::run(&cut_doc, &opts);
        assert_eq!(walls(&ev, cut), under(None), "{instance:?}");
        assert_eq!(walls(&ev, again), under(None), "{instance:?}");
        let (met_doc, met) = with_a_bar(doc.clone(), Op::Intersect, at, 0);
        let ev = fixture::run(&met_doc, &opts);
        assert_eq!(walls(&ev, met), under(Some(out(&doc, at))), "{instance:?}");
    }
}

/// **A part in a part, whose own product is a cut of a list**: a way goes in
/// through both instances, the outer first, and then on as the cut in the
/// part says it. Red where the instances are said in the other order, or the
/// inner one is left out.
#[test]
fn a_way_goes_in_through_each_instance() {
    use PieceStep::Through;
    let mut store = PartStore::new();
    let (part, both) = pair(empty("deep-part"));
    let (part, cut) = with_a_bar(part, Op::Cut, both, 0);
    let ev = fixture::run(&part, &EvalOptions::default());
    let within = walls(&ev, cut);
    assert_eq!(within.len(), 2, "{within:?}");
    let part = store.insert(producing(&part, cut), Tol::witness());
    let (middle, inner) = fixture::insert(empty("deep-middle"), fixture::mated_instance(part));
    let middle = store.insert(producing(&middle, inner), Tol::witness());
    let (doc, outer) = fixture::insert(empty("deep-host"), fixture::mated_instance(middle));
    let (doc, cut) = with_a_bar(doc, Op::Cut, outer, 1);
    let said = walls(&fixture::run(&doc, &with_resolver(store)), cut);
    let through = [Through(outer), Through(inner)];
    let expected: BTreeSet<Vec<PieceWay>> = (within.iter())
        .map(|ways| ways.iter().map(|w| [&through[..], w].concat()).collect())
        .collect();
    assert_eq!(said, expected);
}

/// **Two assembled operands.** An intersect of two lists says a piece of
/// each to a cut of it, since either alone stands for two pieces of the
/// result, and what each list brings in says the piece of the other. A cut by
/// a list says the piece of the body cut alone: the tool is read whole, and
/// its own names say which of its pieces a wall is of.
#[test]
fn two_assembled_operands_say_a_piece_of_each() {
    let (doc, plates) = pair(empty("two-lists"));
    let (doc, one) = bar(doc, (1.0, 4.0));
    let (doc, two) = bar(doc, (6.0, 9.0));
    let (doc, bars) = listed(doc, &[one, two]);
    let cut_by = Node::Subtract {
        from: read(plates),
        tool: Bodies::spelled(vec![read(bars)]),
    };
    let (cut_doc, cut) = fixture::insert(doc.clone(), cut_by);
    let ev = fixture::run(&cut_doc, &EvalOptions::default());
    let said = walls(&ev, cut);
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said.iter().all(|w| w.len() == 1), "{said:?}");

    let meet = Node::Intersect {
        members: Bodies::spelled(vec![read(plates), read(bars)]),
    };
    let (doc, met) = fixture::insert(doc, meet);
    let ev = fixture::run(&doc, &EvalOptions::default());
    // A plate's faces say the bar, and a bar's the plate.
    let said = walls(&ev, met);
    assert_eq!(said.len(), 4, "{said:?}");
    assert!(said.iter().all(|w| w.len() == 1), "{said:?}");
    let (doc, across) = block(doc, (0.0, 12.0), (1.2, 1.6), 60.0);
    let (doc, across) = fixture::insert(doc, fixture::stood(across));
    let (doc, across) = up(doc, across, -9.0);
    let (doc, again) = fixture::insert(
        doc,
        Node::Subtract {
            from: read(met),
            tool: Bodies::spelled(vec![read(across)]),
        },
    );
    let ev = fixture::run(&producing(&doc, again), &EvalOptions::default());
    let said = walls(&ev, again);
    let of_both = said.iter().filter(|w| w.len() == 2).count();
    assert_eq!(of_both, 4, "{said:?}");
    assert!(editor_core::product(&producing(&doc, again), &ev, Tol::witness()).is_ok());
}

/// **A list of a family's members**: one read brings them all in, and the way
/// says which member, over a body and over an instance's copy. Red where one
/// wall on two members is a tie.
#[test]
fn a_wall_on_each_member_of_a_family_says_which() {
    let mut store = PartStore::new();
    let (part, plate) = block(empty("member-part"), (0.0, 12.0), (0.0, 4.0), 0.5);
    let (part, plate) = fixture::insert(part, fixture::stood(plate));
    let held = store.insert(producing(&part, plate), Tol::witness());
    let (host, copy) = fixture::insert(empty("member-host"), fixture::mated_instance(held));
    let opts = with_resolver(store);
    for (doc, of) in [(part, plate), (host, copy)] {
        let (doc, _, family) = fixture::linear(doc, of, [0.0, 0.0, 1.0], PLATES, 3);
        let members = Bodies::Spelled(vec![editor_core::Spell::all(read(family))]);
        let (doc, all) = fixture::insert(doc, Node::Assemble { members });
        let (doc, cut) = with_a_bar(doc, Op::Cut, all, 0);
        let (doc, again) = with_a_bar(doc, Op::Cut, cut, 1);
        let doc = producing(&doc, again);
        let ev = fixture::run(&doc, &opts);
        for at in [cut, again] {
            let said = walls(&ev, at);
            assert_eq!(said.len(), 3, "{said:?}");
        }
        assert!(editor_core::product(&doc, &ev, Tol::witness()).is_ok());
    }
}

/// **An operand that is no assembly says no piece**: a cut and an intersect
/// of a plain body, and of an instance's copy of one, are named as they were.
#[test]
fn a_boolean_of_plain_bodies_says_no_piece() {
    let mut store = PartStore::new();
    let (part, plate) = block(empty("plain-part"), (0.0, 12.0), (0.0, 4.0), 0.5);
    let (part, plate) = fixture::insert(part, fixture::stood(plate));
    let held = store.insert(producing(&part, plate), Tol::witness());
    let (host, copy) = fixture::insert(empty("plain-host"), fixture::mated_instance(held));
    let opts = with_resolver(store);
    for (doc, of) in [(part, plate), (host, copy)] {
        for op in [Op::Cut, Op::Intersect] {
            let (doc, at) = with_a_bar(doc.clone(), op, of, 0);
            let names = names(&fixture::run(&doc, &opts), at);
            assert!(!names.iter().any(says_a_piece), "{op:?}");
        }
    }
}

/// **An earlier cut taken out renames nothing that a later one makes**, nor
/// does one put in: a cut is no step of the way.
#[test]
fn a_cut_taken_out_of_the_middle_leaves_the_walls_their_names() {
    let (doc, [a, _], opts, _) = two_copies();
    let (doc, first) = with_a_bar(doc, Op::Cut, a, 0);
    let (doc, last) = with_a_bar(doc, Op::Cut, first, 1);
    let before = names(&fixture::run(&doc, &opts), last);
    let doc = applied(
        &doc,
        &DocEdit::SetParam {
            node: last,
            slot: SlotId::Operand(OperandSlot::From),
            value: SlotValue::from(Operand::Node(a)),
            fresh: Vec::new(),
        },
    );
    let after = names(&fixture::run(&doc, &opts), last);
    let of_the_last = |names: &BTreeSet<StableName>| -> BTreeSet<StableName> {
        names.iter().filter(|n| n.node == last).cloned().collect()
    };
    assert!(!of_the_last(&after).is_empty());
    assert_eq!(of_the_last(&before), of_the_last(&after));
}

/// **A part taken out below a cut, and put back**, keeps the selection of an
/// edge that the cut's tool made on one piece: the list goes into the part,
/// and the way to the piece goes in through the instance, and out again. A
/// list that stays, over a plate that goes, reads the cut afresh and refuses.
/// Red where a way's ids are carried as if they were all this document's.
///
/// The same with an intersect of the one list on the way, whose own read is a
/// step: one that goes into the part, and one that stays.
#[test]
fn a_split_and_an_inline_below_a_cut_keep_the_wall_on_its_piece() {
    for met in [None, Some(true), Some(false)] {
        split_and_inline_below_a_cut(met);
    }
}

/// `met`: whether an intersect of the list goes into the part, `None` where
/// there is none.
fn split_and_inline_below_a_cut(met: Option<bool>) {
    let alone = |doc, of| {
        let members = Bodies::spelled(vec![read(of)]);
        fixture::insert(doc, Node::Intersect { members })
    };
    let (mut doc, mut all) = pairs(empty("way-split"));
    if met == Some(true) {
        (doc, all) = alone(doc, all);
    }
    let (doc, placed) = fixture::insert(doc, fixture::stood(all));
    let mut below = BTreeSet::from([placed]);
    let mut above = doc.upstream(placed);
    while let Some(id) = above.pop() {
        if below.insert(id) {
            above.extend(doc.upstream(id));
        }
    }
    // One plate, as it stands, and what it is made of.
    let of = |id: RecipeNodeId| doc.node(id).expect("a node");
    let extruded = |&at: &RecipeNodeId| matches!(of(at), Node::Extrude { .. });
    let stands = |at: &RecipeNodeId| {
        matches!(of(*at), Node::Place { .. }) && doc.upstream(*at).iter().any(extruded)
    };
    let mut plate: Vec<_> = below.iter().copied().filter(stands).collect();
    let mut at = 0;
    while let Some(&id) = plate.get(at) {
        plate.extend(doc.upstream(id));
        at += 1;
    }
    let plate: BTreeSet<_> = plate.into_iter().collect();
    let (mut doc, mut from) = (doc, placed);
    if met == Some(false) {
        (doc, from) = fixture::insert(doc, fixture::stood(placed));
        (doc, from) = alone(doc, from);
    }
    let (doc, first) = with_a_bar(doc, Op::Cut, from, 0);
    let (doc, cut) = with_a_bar(doc, Op::Cut, first, 1);
    let ev = fixture::run(&doc, &EvalOptions::default());
    let made = names(&ev, cut);
    let up_the_wall = |n: &&StableName| n.kind == EntityKind::Edge && !ways(n).is_empty();
    let edges: Vec<_> = made.iter().filter(up_the_wall).cloned().collect();
    assert_eq!(edges.len(), 2 * 4 * 4, "the premise");
    // Paint on one wall that a bar left, whose name has the plate in its way
    // alone.
    let on = |n: &&StableName| n.kind == EntityKind::Face && !ways(n).is_empty();
    let paint = |i, name: &StableName| DocEdit::SetAppearance {
        body: out(&doc, cut),
        name: name.clone(),
        attr: Attr::Color(Rgba8::opaque(i, 2, 3)),
    };
    let one = made.iter().find(on).expect("a wall");
    let one = applied(&doc, &paint(1, one));
    let mut doc = doc.clone();
    let mut fillets = Vec::new();
    for edge in [&edges[0], &edges[31]] {
        let node = Node::Fillet {
            radius: len(0.05),
            selection: Operand::select(cut, vec![edge.clone()]),
        };
        let (next, fillet) = fixture::insert(doc, node);
        doc = next;
        fillets.push(fillet);
    }
    // And paint on every wall that a bar left, a colour for each to know it by.
    for (i, name) in (1u8..).zip(made.iter().filter(on)) {
        doc = applied(&doc, &paint(i, name));
    }
    let holds = |what: &str, doc: &ProfileDoc, opts: &EvalOptions| {
        let ev = fixture::run(doc, opts);
        for &fillet in &fillets {
            assert!(
                ev.stand(fillet).is_ok(),
                "{what}: {:?}",
                ev.node_error(fillet)
            );
        }
        assert!(ev.appearance.is_lossless(), "{what}");
        // Where each painted wall is.
        let lies = lies(&ev, cut);
        let look = |(key, look): (&editor_core::appearance::AppearanceKey, _)| {
            (format!("{look:?}"), lies[&key.name].clone())
        };
        let painted: BTreeMap<_, _> = doc.appearance().iter().map(look).collect();
        assert_eq!(painted.len(), 2 * 4 * 4, "{what}");
        (names(&ev, cut), painted)
    };
    let (before, painted) = holds("the premise", &doc, &EvalOptions::default());
    let split = |doc: &ProfileDoc, cut: &BTreeSet<RecipeNodeId>| {
        editor_core::split(
            doc,
            cut,
            editor_core::DocumentId::derive("way-split-part"),
            Tol::witness(),
            None,
            &editor_core::Stop::default(),
        )
    };
    // One plate alone is no part to cut out: a kept list reads it, and the way
    // to it says so.
    for doc in [&one, &doc] {
        let refused = split(doc, &plate).err();
        assert!(
            matches!(
                refused,
                Some(editor_core::SplitError::NameStraddlesCut { .. })
            ),
            "{refused:?}"
        );
    }
    let whole = split(&doc, &below).unwrap_or_else(|refused| panic!("{refused}"));
    let mut store = PartStore::new();
    store.insert(whole.part.clone(), Tol::witness());
    let opts = with_resolver(store.clone());
    let (during, moved) = holds("split", &whole.remainder, &opts);
    assert!(during.intersection(&before).next().is_none());
    assert_eq!(moved, painted, "split");
    let resolver = std::sync::Arc::new(store) as std::sync::Arc<dyn editor_core::PartResolver>;
    let back = editor_core::inline(&whole.remainder, whole.instance, &resolver, Tol::witness())
        .unwrap_or_else(|refused| panic!("{refused:?}"));
    assert_eq!(holds("inlined", &back.doc, &opts).1, painted, "inlined");
}

/// **A name in words says the piece**, from the piece out, and a pattern that
/// leaves the piece out finds the wall on each.
#[test]
fn a_wall_is_said_and_found_on_its_piece() {
    use editor_core::{NamePat, SegPat, SegTag, Selector};
    let (doc, [a, _], opts, _) = two_copies();
    let (doc, cut) = with_a_bar(doc, Op::Cut, a, 0);
    let ev = fixture::run(&doc, &opts);
    let on = |n: &&StableName| n.kind == EntityKind::Face && !ways(n).is_empty();
    let walls: BTreeSet<_> = names(&ev, cut).iter().filter(on).cloned().collect();
    assert_eq!(walls.len(), 8);
    for wall in &walls {
        let said = wall.to_string();
        assert!(said.contains(" on read "), "{said}");
        let (_, on) = said.split_once(" on read ").expect("a piece");
        assert!(on.contains(" in node ") && on.contains("'s copy"), "{said}");
    }
    let from = NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::From));
    let found = editor_core::select(&ev, cut, &Selector::of(from)).expect("asks");
    assert_eq!(found.into_iter().collect::<BTreeSet<_>>(), walls);
}

/// `xs[i]`, of the family `xs`.
fn nth(family: RecipeNodeId, i: u32) -> BodyRead<editor_core::Formula> {
    BodyRead::member(Operand::Node(family), &[i])
}

/// The least height of each face of `node` whose name says a piece, by name.
fn heights(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeMap<StableName, i64> {
    lies(ev, node)
        .into_iter()
        .filter(|(name, _)| !ways(name).is_empty())
        .map(|(name, at)| (name, at.iter().map(|p| p[2]).min().expect("a corner")))
        .collect()
}

/// Where the corners of each face of `node` are, in its space, by name.
fn lies(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeMap<StableName, Vec<[i64; 3]>> {
    let value = ev.value(node).expect("evaluates");
    let body = fixture::in_space(value.payload.one_body().unwrap().expect("a body"));
    let table = ev.table_at(node).expect("a table");
    let mut out = BTreeMap::new();
    for (name, entry) in table.iter() {
        let Entry::Unique(EntityRef { key, .. }) = entry else {
            panic!("a tie: {name}")
        };
        let EntityKey::Face(face) = *key else {
            continue;
        };
        #[allow(clippy::cast_possible_truncation)]
        let at = |v| {
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            [p.x, p.y, p.z].map(|c: f64| (c * 1e6).round() as i64)
        };
        let mut at: Vec<_> = (fixture::face_vertices(&body, face).into_iter())
            .map(at)
            .collect();
        at.sort_unstable();
        out.insert(name.clone(), at);
    }
    out
}

/// **One read that brings in two operands of an intersect**: two members of a
/// family of lists, each meeting the other's twin piece, and one list listed
/// twice, alone and with a bar. Every entity has a name of its own and the
/// product reads. Red where an operand is told by its read alone.
#[test]
fn an_intersect_that_reads_one_body_twice_tells_its_operands_apart() {
    // Two plates a quarter apart, which overlap.
    let near = |id: &str| {
        let (doc, plate) = block(empty(id), (0.0, 12.0), (0.0, 4.0), 0.5);
        let (doc, plate) = fixture::insert(doc, fixture::stood(plate));
        let (doc, copy) = up(doc, plate, 0.25);
        listed(doc, &[plate, copy])
    };
    let holds = |what: &str, doc: ProfileDoc, members: Vec<BodyRead<_>>, pieces: usize| {
        let members = Bodies::spelled(members);
        let (doc, met) = fixture::insert(doc, Node::Intersect { members });
        let (doc, cut) = with_a_bar(doc, Op::Cut, met, 1);
        for at in [met, cut] {
            let doc = producing(&doc, at);
            let ev = fixture::run(&doc, &EvalOptions::default());
            let held = names(&ev, at).len();
            assert!(held >= pieces * 26, "{what}: {held}");
            let whole = editor_core::product(&doc, &ev, Tol::witness());
            assert!(whole.is_ok(), "{what}: {:?}", whole.err());
        }
    };
    let (doc, list) = near("twice");
    let (doc, t) = bar(doc, (0.0, 11.0));
    holds("the list twice", doc.clone(), vec![read(list); 2], 4);
    let thrice = vec![read(list), read(list), read(t)];
    holds("and a bar", doc, thrice, 4);

    // Each piece of the one member meets both of the other.
    let (doc, list) = near("twice-crossed");
    let (doc, _, family) = fixture::linear(doc, list, [0.0, 1.0, 0.0], 0.5, 2);
    let (doc, t) = bar(doc, (0.0, 11.0));
    let both = vec![nth(family, 0), nth(family, 1), read(t)];
    holds("two members", doc, both, 4);

    // With a hole in each plate: a piece of the meet keeps both holes, whose
    // walls have one name in the two members.
    let (doc, plate) = block(empty("twice-holed"), (0.0, 12.0), (0.0, 4.0), 0.5);
    let (doc, plate) = fixture::insert(doc, fixture::stood(plate));
    let (doc, holed) = with_a_bar(doc, Op::Cut, plate, 2);
    let (doc, copy) = up(doc, holed, 0.25);
    let (doc, list) = listed(doc, &[holed, copy]);
    let (doc, _, family) = fixture::linear(doc, list, [1.0, 0.0, 0.0], 2.0, 2);
    let both = vec![nth(family, 0), nth(family, 1)];
    holds("two members with a hole each", doc, both, 4);
}

/// **A list that reads a member by its index says which member it is**: a bar
/// through two members of one family leaves a wall on each, told apart, and
/// the wall on the one does not go over to the other when the list is
/// re-pointed. Red where only a family that is listed whole is told so.
#[test]
fn a_wall_on_a_member_read_by_index_stays_on_that_member() {
    let (doc, plate) = block(empty("indexed"), (0.0, 12.0), (0.0, 4.0), 0.5);
    let (doc, plate) = fixture::insert(doc, fixture::stood(plate));
    let (doc, _, family) = fixture::linear(doc, plate, [0.0, 0.0, 1.0], PLATES, 2);
    let (doc, far) = up(doc, plate, 20.0);
    let list = |members| Node::Assemble {
        members: Bodies::spelled(members),
    };
    let opts = EvalOptions::default();

    let (both, all) = fixture::insert(doc.clone(), list(vec![nth(family, 0), nth(family, 1)]));
    let (both, cut) = with_a_bar(both, Op::Cut, all, 0);
    let ev = fixture::run(&both, &opts);
    assert_eq!(walls(&ev, cut).len(), 2);
    assert_eq!(heights(&ev, cut).len(), 8);

    let (doc, all) = fixture::insert(doc, list(vec![nth(family, 0), read(far)]));
    let (doc, cut) = with_a_bar(doc, Op::Cut, all, 0);
    let before = heights(&fixture::run(&doc, &opts), cut);
    let doc = applied(
        &doc,
        &DocEdit::SetMembers {
            node: all,
            members: Bodies::spelled(vec![nth(family, 1), read(far)]),
        },
    );
    let after = heights(&fixture::run(&doc, &opts), cut);
    assert_eq!((before.len(), after.len()), (8, 8));
    let stayed: Vec<_> = before
        .iter()
        .filter(|(n, _)| after.contains_key(n))
        .collect();
    assert_eq!(stayed.len(), 4, "the far plate's alone");
    for (name, z) in stayed {
        assert_eq!(after[name], *z, "{name}");
    }
}
