//! **A notch from below whose tip just touches the other block's top** names
//! an intersect alike in every order of its members.
//!
//! The tip divides the block's top along a line, and leaves each point at
//! which that line ends as two vertices, one on each side. The boolean fuses
//! the two operands' vertices there first and parts them after, so each of
//! the two is the point's vertex of both operands: it holds what the boolean
//! read of either one's edges, and it is either one's corner where the point
//! is one (`topo::BooleanNaming::cone_splits`). In one of the two orders the
//! copy used to be read as one operand's alone, and the names refused as a
//! kernel bug.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use crate::blocks::{block, block_on, failure, run};
use crate::corpus::body_of;
use crate::emit_shared_rim_several::permutations;
use crate::fixture::{against, axes_at, face_vertices, insert, len, on_frame, table};

use editor_core::{
    Evaluation, Node, ProfileDoc, RecipeNodeId,
    names::{EntityKey, Entry},
};
use geom_core::Tol;
use topo::VertexKey;

/// The block `[0,8] × [0,6] × [0,2]`, and a block with a notch from below:
/// the profile `outline` in x and z, over y from `y.0` to `y.1`.
fn notched(outline: &[(f64, f64)], y: (f64, f64)) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let doc = ProfileDoc::empty_derived("a notch that touches a top", Tol::witness());
    let (doc, p) = block(doc, (0.0, 8.0), (0.0, 6.0), 2.0);
    // Standing in the xz plane, extruded toward −y from `y.1`.
    let at = axes_at([0.0, y.1, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let (doc, q) = prism_at(doc, p, outline, y.1 - y.0, &at);
    (doc, vec![p, q])
}

/// The prism of `outline` by `length`, placed `at` against `p`.
fn prism_at(
    doc: ProfileDoc,
    p: RecipeNodeId,
    outline: &[(f64, f64)],
    length: f64,
    at: &geom_core::RigidMotion<f64>,
) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![outline.to_vec()],
    );
    let (doc, q) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(length),
            slide: editor_core::straight(),
        },
    );
    against(doc, p, q, at)
}

/// A block with a notch from below, its feet at `feet` and its tip at
/// `(3, tip)`, over x from −1 to `end`.
fn outline(feet: (f64, f64), tip: f64, end: f64) -> Vec<(f64, f64)> {
    vec![
        (-1.0, -1.0),
        (feet.0, -1.0),
        (3.0, tip),
        (feet.1, -1.0),
        (end, -1.0),
        (end, 3.0),
        (-1.0, 3.0),
    ]
}

/// Each name of `node`'s table, read past the node's own id → where what it
/// names stands: its vertices, to a millionth.
pub(crate) fn placed(
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
) -> BTreeMap<String, Vec<Vec<String>>> {
    let body = body_of(ev, node);
    let at = |v: VertexKey| {
        let p = topo::readback::vertex_point(&body, v).expect("a live vertex");
        // A zero prints one way.
        let c = [p.x, p.y, p.z].map(|c| (c * 1e6).round() / 1e6 + 0.0);
        format!("{c:?}")
    };
    let tag = node.to_string();
    table(ev, node)
        .iter()
        .map(|(name, entry)| {
            let entities = match entry {
                Entry::Unique(e) => std::slice::from_ref(e),
                Entry::Tied(es) => es,
            };
            let mut stands: Vec<Vec<String>> = entities
                .iter()
                .map(|e| {
                    let mut points: Vec<String> = match e.key {
                        EntityKey::Vertex(v) => vec![at(v)],
                        EntityKey::Edge(e) => {
                            let (s, t) = body.edge_vertices(e).expect("a live edge");
                            vec![at(s), at(t)]
                        }
                        EntityKey::Face(f) => face_vertices(&body, f).into_iter().map(at).collect(),
                        EntityKey::Body => Vec::new(),
                    };
                    points.sort();
                    points
                })
                .collect();
            stands.sort();
            (name.to_string().replace(&tag, "NODE"), stands)
        })
        .collect()
}

/// Every order of `members` intersects, and each name stands at one place in
/// all of them. The table of the first.
pub(crate) fn alike(
    label: &str,
    doc: &ProfileDoc,
    members: &[RecipeNodeId],
) -> BTreeMap<String, Vec<Vec<String>>> {
    // Every order in one document, so the members are built once.
    let mut doc = doc.clone();
    let mut nodes = Vec::new();
    for order in permutations(&(0..members.len()).collect::<Vec<_>>()) {
        let members = order.iter().map(|&i| members[i].into()).collect();
        let (next, n) = insert(
            doc,
            Node::Intersect {
                members: editor_core::Bodies::spelled(members),
            },
        );
        doc = next;
        nodes.push((order, n));
    }
    let ev = run(&doc);
    let mut first = None;
    for (order, n) in nodes {
        assert!(
            failure(&ev, n).is_none(),
            "{label}, {order:?}: {:?}",
            failure(&ev, n)
        );
        let got = placed(&ev, n);
        match &first {
            None => first = Some(got),
            Some(want) => assert_eq!(&got, want, "{label}: {order:?} against the first order"),
        }
    }
    first.expect("an order")
}

/// How many vertices each name of `table` holds that stands at the point `at`
/// alone, least first: `[1, 1]` is two names of one vertex each, and `[2]` one
/// name tied between two.
pub(crate) fn held_at(table: &BTreeMap<String, Vec<Vec<String>>>, at: [f64; 3]) -> Vec<usize> {
    let at = format!("{at:?}");
    let mut held: Vec<usize> = table
        .values()
        .map(|stands| {
            stands
                .iter()
                .filter(|points| ***points == [at.clone()])
                .count()
        })
        .filter(|&n| n > 0)
        .collect();
    held.sort_unstable();
    held
}

/// The tip runs past the block at both ends: it crosses the two rims of the
/// top, and each crossing is two vertices, with a name each.
#[test]
fn a_tip_that_runs_past_both_rims_names_in_both_orders() {
    for (label, feet, end) in [
        ("even slants", (2.0, 4.0), 9.0),
        ("uneven slants", (2.5, 5.0), 9.0),
        ("a block that ends inside the other", (2.0, 4.0), 6.0),
    ] {
        let (doc, members) = notched(&outline(feet, 2.0, end), (-1.0, 7.0));
        let table = alike(label, &doc, &members);
        for y in [0.0, 6.0] {
            assert_eq!(held_at(&table, [3.0, y, 2.0]), [1, 1], "{label}: y = {y}");
        }
    }
}

/// The tip ends inside the top, so its two ends are corners of the notched
/// block. Each of the two vertices there is that corner, and nothing tells
/// them apart: they are one tied name.
#[test]
fn a_tip_that_ends_inside_the_top_names_in_both_orders() {
    let (doc, members) = notched(&outline((2.0, 4.0), 2.0, 9.0), (1.0, 5.0));
    let table = alike("a tip inside the top", &doc, &members);
    for y in [1.0, 5.0] {
        assert_eq!(held_at(&table, [3.0, y, 2.0]), [2], "y = {y}");
    }
}

/// The tip runs past one rim and ends inside the top.
#[test]
fn a_tip_that_runs_past_one_rim_names_in_both_orders() {
    let (doc, members) = notched(&outline((2.0, 4.0), 2.0, 9.0), (-1.0, 5.0));
    alike("a tip past one rim", &doc, &members);
}

/// With a third member that cuts across both and leaves the tip whole, in all
/// six orders.
#[test]
fn a_third_member_names_in_every_order() {
    let (doc, mut members) = notched(&outline((2.0, 4.0), 2.0, 9.0), (-1.0, 7.0));
    let (doc, third) = block_on(doc, members[0], (-1.0, 6.0), (-1.0, 8.0), -1.0, 5.0);
    members.push(third);
    alike("three members", &doc, &members);
}

/// A third member whose side cuts the tip leaves the cut point as two
/// vertices, with a name each. Where the block comes last, the step before it
/// made that point as one vertex, and the block's step ties the two.
#[test]
fn a_third_member_that_cuts_the_tip_names_in_every_order() {
    for (label, along, y, cut) in [
        ("one end", (-1.0, 7.0), (2.0, 8.0), 2.0),
        ("the other", (-1.0, 7.0), (0.0, 4.0), 4.0),
        ("flush with the block", (-1.0, 7.0), (0.0, 8.0), 0.0),
        ("a tip that ends in the top", (1.0, 5.0), (2.0, 8.0), 2.0),
    ] {
        let (doc, mut members) = notched(&outline((2.0, 4.0), 2.0, 9.0), along);
        let (doc, third) = block_on(doc, members[0], (-1.0, 9.0), y, -1.0, 5.0);
        members.push(third);
        let table = alike(label, &doc, &members);
        assert_eq!(held_at(&table, [3.0, cut, 2.0]), [1, 1], "{label}");
    }
}

/// Two notched blocks whose tips cross in the block's top.
#[test]
fn two_tips_that_cross_name_in_every_order() {
    let (doc, mut members) = notched(&outline((2.0, 4.0), 2.0, 9.0), (-1.0, 7.0));
    // Standing in the yz plane, extruded toward +x from −1.
    let at = axes_at([-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let (doc, other) = prism_at(doc, members[0], &outline((2.0, 4.0), 2.0, 7.0), 10.0, &at);
    members.push(other);
    alike("two notches", &doc, &members);
}
