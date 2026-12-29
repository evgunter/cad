//! **What a boolean makes over an assembled operand says the piece it is on**
//! (`names/README.md`, N1): a wall that a tool cuts in several pieces is one
//! entity on each, and over an instance's copy its name says which copy.

use std::collections::BTreeSet;

use crate::blocks::block;
use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, len};
use editor_core::names::Entry;
use editor_core::{
    Bodies, BodyRead, Coord, DocEdit, EntityKind, EvalOptions, Evaluation, Node, Operand,
    OperandSlot, ProfileDoc, RecipeNodeId, SlotId, SlotValue, StableName, TargetAxis,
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
