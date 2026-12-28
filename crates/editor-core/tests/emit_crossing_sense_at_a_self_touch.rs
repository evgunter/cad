//! **An edge that crosses a face where the face touches itself is named by the
//! way it crosses** (N2), whichever operand is given first. The face has a
//! corner on one of its own edges, so the solid has two vertices there, and
//! neither corner's span is what the face holds.
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::blocks::{failure, run};
use crate::fixture::{self, against, band, desc, insert, len, table};
use editor_core::{Bodies, BodyRead, Node, ProfileDoc, RecipeNodeId, RoleSeg, Sense};
use geom_core::Tol;

/// A length in quarters.
fn quarters(x: f64) -> f64 {
    0.25 * x
}

/// A prism over `corners`, `height` tall and leaning by `slide`, in quarters.
fn prism(
    doc: ProfileDoc,
    corners: &[(f64, f64)],
    height: f64,
    slide: [f64; 2],
) -> (ProfileDoc, RecipeNodeId) {
    let at = |&(x, y): &(f64, f64)| (quarters(x), quarters(y));
    let outline = corners.iter().map(at).collect();
    let (doc, profile) = insert(doc, Node::Profile(desc(vec![outline])));
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(quarters(height)),
            slide: slide.map(|by| len(quarters(by))),
        },
    )
}

fn unite(doc: ProfileDoc, a: RecipeNodeId, b: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let members = Bodies::spelled(vec![a.into(), b.into()]);
    insert(doc, Node::Union { members })
}

/// Which sense, without the names that a sense through a vertex carries.
fn word(sense: &Sense) -> &'static str {
    match sense {
        Sense::Enters => "enters",
        Sense::Leaves => "leaves",
        Sense::Inside => "inside",
        Sense::Outside => "outside",
        _ => "through",
    }
}

/// The senses at each vertex named by a crossing, sorted, of what a block on two
/// wedges and a leaning prism have in common, the prism given first or second.
/// The block's bottom edge and the narrow wedge's top one meet at (1.25, 0.75),
/// on the face at height 1 that the two share with the wide wedge.
fn senses(prism_first: bool) -> Vec<Vec<&'static str>> {
    let doc = ProfileDoc::empty_derived("crossing-sense-self-touch", Tol::witness());
    let block = [(4.0, 3.0), (6.0, 3.0), (6.0, 4.0), (4.0, 4.0)];
    let narrow = [(3.0, 2.0), (5.0, 2.0), (5.0, 3.0)];
    let wide = [(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)];
    let (doc, block) = prism(doc, &block, 1.0, [0.0; 2]);
    let read = fixture::body_read(&doc, block.into());
    let (doc, block) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let (doc, narrow) = prism(doc, &narrow, 1.0, [0.0; 2]);
    let (doc, narrow) = fixture::slid(doc, block, narrow, [0.0; 3]);
    let (doc, wide) = prism(doc, &wide, 1.0, [0.0; 2]);
    let (doc, wide) = fixture::slid(doc, block, wide, [0.0, 0.0, -quarters(1.0)]);
    let (doc, two) = unite(doc, block, narrow);
    let (doc, body) = unite(doc, two, wide);
    // Drawn flat, and turned to hang down from the block's top.
    let (doc, leaning) = prism(doc, &[(4.0, -0.5), (6.0, 1.5), (4.0, 0.5)], 2.0, [2.0, 1.0]);
    let quarter = core::f64::consts::FRAC_PI_2;
    let hung = editor_core::rotate_then_translate(
        [1.0, 0.0, 0.0],
        quarter,
        [0.0, quarters(4.0), 0.0],
        band(),
    )
    .unwrap();
    let (doc, leaning) = against(doc, block, leaning, &hung);
    let mut members = vec![body.into(), leaning.into()];
    if prism_first {
        members.reverse();
    }
    let members = Bodies::spelled(members);
    let (doc, out) = insert(doc, Node::Intersect { members });
    let ev = run(&doc);
    let failed = failure(&ev, out);
    assert!(failed.is_none(), "{failed:?}");
    let mut senses: Vec<Vec<_>> = table(&ev, out)
        .iter()
        .filter_map(|(name, _)| match name.path.as_slice() {
            [RoleSeg::EdgeCrossing(run)] => Some(run.iter().map(|l| word(&l.sense)).collect()),
            [RoleSeg::Crossing { sense, .. }] => Some(vec![word(sense)]),
            _ => None,
        })
        .collect();
    senses.sort();
    senses
}

/// Red where each corner of the face is taken for all that it spans: the
/// prism's edge that leaves the block at that point is then named as lying
/// `Outside` it with the prism second, and `Inside` it with the prism first.
#[test]
fn an_edge_through_a_faces_self_touch_is_named_as_it_crosses_in_either_order() {
    let given = senses(false);
    assert_eq!(given, senses(true));
    let lying = |sense: &&str| ["inside", "outside"].contains(sense);
    assert!(given.iter().any(|run| run[..] == ["leaves"]), "{given:?}");
    assert!(!given.iter().flatten().any(lying), "{given:?}");
}
