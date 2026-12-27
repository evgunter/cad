//! **A corner that a parted line ends at is divided by that line, whichever
//! face the line runs in** (names/README.md, N2, *Vertices*).
//!
//! Two shapes. A block less two tunnels end to end, each with an edge that
//! touches the block's top from below: the top is parted along both edges, and
//! a corner of each tunnel is where both lines end. And four wedges about one
//! line, united and met with a slab whose top holds the line: the line ends at
//! corners of wedges that it does not run beside.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use crate::fixture::{against, axes_at, desc, insert, len, table};
use editor_core::test_support::evaluate;
use editor_core::{
    BodyRead, BooleanValue, CancelToken, EvalOptions, Node, Operand, ProfileDoc, RecipeNodeId,
    ValuePayload,
    names::{EntityKey, Entry, Qualifier, RoleSeg},
};
use geom_core::Tol;

/// A prism along x: its span there, and its outline in `(y, z)`.
type Prism<'a> = ((f64, f64), &'a [(f64, f64)]);

/// The angles about x, y and z that a document is turned by.
type Turn = [f64; 3];

const UPRIGHT: Turn = [0.0; 3];
const TILTED: Turn = [1.9, 1.1, 0.7];

fn extrude(doc: ProfileDoc, outline: &[(f64, f64)], by: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(desc(vec![outline.to_vec()])));
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: len(by),
        slide: editor_core::straight(),
    };
    insert(doc, extrude)
}

/// The document's y, z and x, turned by `turn`.
fn axes([a, b, c]: Turn) -> [[f64; 3]; 3] {
    let ((sa, ca), (sb, cb), (sc, cc)) = (a.sin_cos(), b.sin_cos(), c.sin_cos());
    [
        [cc * cb, sc * cb, -sb],
        [cc * sb * sa - sc * ca, sc * sb * sa + cc * ca, cb * sa],
        [cc * sb * ca + sc * sa, sc * sb * ca - cc * sa, cb * ca],
    ]
}

/// A far prism and `prisms` in one document, each placed against the far one
/// and turned by `turn`. A boolean runs in its first operand's own frame, so
/// the bodies are turned there where that operand holds the far prism.
fn placed(prisms: &[Prism<'_>], turn: Turn) -> (ProfileDoc, Vec<RecipeNodeId>) {
    let [y, z, x] = axes(turn);
    let doc = ProfileDoc::empty_derived("a_corner_at_a_lines_end", Tol::witness());
    let far = [(90.0, 90.0), (91.0, 90.0), (90.0, 91.0)];
    let (mut doc, far) = extrude(doc, &far, 1.0);
    let mut out = vec![far];
    for &((from, to), outline) in prisms {
        let (next, prism) = extrude(doc, outline, to - from);
        let at = axes_at(x.map(|c| c * from), y, z);
        let (next, prism) = against(next, far, prism, &at);
        doc = next;
        out.push(prism);
    }
    (doc, out)
}

fn united(mut doc: ProfileDoc, members: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
    let mut lump = members[0];
    for &next in &members[1..] {
        let members = editor_core::Bodies::spelled(
            [lump, next]
                .map(|n| BodyRead::plain(Operand::output(n, 0)))
                .into(),
        );
        (doc, lump) = insert(doc, Node::Union { members });
    }
    (doc, lump)
}

/// Each corner of an operand that `node` holds as several vertices: its place
/// along x, and how many of its copies answer to each name.
fn copies(doc: &ProfileDoc, node: RecipeNodeId, turn: Turn) -> Vec<(f64, Vec<usize>)> {
    let options = EvalOptions::default();
    let run = evaluate::<f64>(doc, None, &CancelToken::new(), &options, Tol::witness());
    let value = run
        .value(node)
        .unwrap_or_else(|| panic!("{turn:?}: the node builds: {:?}", run.node_error(node)));
    let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
        panic!("a body, not {:?}", value.payload)
    };
    let body = body.body();
    let mut at: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for (name, entry) in table(&run, node).iter() {
        let held = match entry {
            Entry::Unique(held) => core::slice::from_ref(held),
            Entry::Tied(held) => held.as_slice(),
        };
        let vertices: Vec<_> = held
            .iter()
            .filter_map(|e| match e.key {
                EntityKey::Vertex(v) => Some(v),
                _ => None,
            })
            .collect();
        let Some(&v) = vertices.first() else { continue };
        if let Some(RoleSeg::Fragment(Qualifier::Borders(_))) = name.path.last() {
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let [_, _, x] = axes(turn);
            let along = x[0] * p.x + x[1] * p.y + x[2] * p.z;
            at.entry((along * 1e6).round() as i64)
                .or_default()
                .push(vertices.len());
        }
    }
    at.into_iter().map(|(x, n)| (x as f64 * 1e-6, n)).collect()
}

/// A wedge with its keel on the line y = 2, z = 1, and two corners.
fn wedge(one: (f64, f64), two: (f64, f64)) -> [(f64, f64); 3] {
    [(2.0, 1.0), one, two]
}

const BLOCK: Prism<'_> = (
    (-1.0, 5.0),
    &[(0.0, -1.0), (4.0, -1.0), (4.0, 1.0), (0.0, 1.0)],
);

/// **A corner where two lines end is divided by both.** The tunnels' keels
/// touch the block's top, side by side along x. Each of the two copies of a
/// tunnel's corner is between the two lines and borders the top across both, so
/// the two copies answer to one name, a recorded tie. Red, refused, where only
/// what the corner's own faces lost divides it.
#[test]
fn a_corner_where_two_lines_end_is_held_as_a_tie() {
    tunnels_tie(UPRIGHT);
}

/// The same off the axes.
#[test]
fn a_corner_where_two_lines_end_is_held_as_a_tie_at_a_tilt() {
    tunnels_tie(TILTED);
}

fn tunnels_tie(turn: Turn) {
    let low = wedge((1.434, 0.434), (2.0, 0.2));
    let wide = wedge((1.434, 0.434), (2.566, 0.434));
    let right = wedge((2.0, 0.2), (2.566, 0.434));
    for (tunnels, corners) in [
        (
            [((0.0, 1.0), &low[..]), ((1.0, 2.0), &wide[..])],
            &[1.0][..],
        ),
        (
            [((0.0, 2.0), &low[..]), ((1.0, 3.0), &right[..])],
            &[1.0, 2.0][..],
        ),
    ] {
        let [one, two] = tunnels;
        let (doc, made) = placed(&[one, two, BLOCK], turn);
        let (doc, both) = united(doc, &made[1..3]);
        let (doc, block) = united(doc, &[made[0], made[3]]);
        let (doc, cut) = insert(
            doc,
            Node::Subtract {
                from: block.into(),
                tool: both.into(),
            },
        );
        let tied: Vec<_> = corners.iter().map(|&x| (x, vec![2])).collect();
        assert_eq!(copies(&doc, cut, turn), tied, "{turn:?}, {tunnels:?}");
    }
}

/// **A line divides a corner that none of its own faces is of**: the least part
/// of `wlong/41`. Of the lump's four wedges two lie below the slab's top at the
/// line and the other two reach over it, and each copy of a corner has its own
/// name by the face across it, whichever operand the lump is. Red, refused, as
/// the row above.
#[test]
fn a_corner_at_the_end_of_anothers_line_is_told_apart_by_it() {
    told_apart(UPRIGHT, false);
}

/// The same off the axes, the slab first.
#[test]
fn a_corner_at_the_end_of_anothers_line_is_told_apart_by_it_at_a_tilt() {
    told_apart(TILTED, true);
}

/// The document turned by `turn`, the slab the first operand where `swapped`.
fn told_apart(turn: Turn, swapped: bool) {
    let below = wedge((1.307, 1.0), (2.0, 0.221));
    let left = wedge((2.0, 1.699), (1.177, 1.0));
    let right = wedge((2.438, 1.438), (2.0, 1.407));
    let across = wedge((2.522, 0.478), (2.547, 1.547));
    let lump = [
        ((0.75, 1.875), &below[..]),
        ((0.875, 1.625), &left[..]),
        ((0.625, 1.625), &right[..]),
        ((1.375, 1.875), &across[..]),
        BLOCK,
    ];
    let (doc, made) = placed(&lump, turn);
    let (doc, pair) = if swapped {
        let (doc, slab) = united(doc, &[made[0], made[5]]);
        let (doc, lump) = united(doc, &made[1..5]);
        (doc, [slab, lump])
    } else {
        let (doc, lump) = united(doc, &made[..5]);
        (doc, [lump, made[5]])
    };
    let members =
        editor_core::Bodies::spelled(pair.map(|n| BodyRead::plain(Operand::output(n, 0))).into());
    let (doc, met) = insert(doc, Node::Intersect { members });
    assert_eq!(
        copies(&doc, met, turn),
        [(1.375, vec![1, 1]), (1.625, vec![1, 1])],
        "{turn:?}, the slab first: {swapped}"
    );
}
