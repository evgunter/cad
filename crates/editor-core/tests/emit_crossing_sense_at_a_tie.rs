//! **A long edge that crosses a seam of two blocks is named by the same
//! senses whether their sides are flush or lie within the band** (N2). The
//! two sides are one sheet as far as the blocks run, and a share of ε apart
//! there is past the band at the far end of an edge thirty times as long.
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::blocks::{failure, run};
use crate::fixture::{self, desc, insert, len, plane_on, table};
use editor_core::{Bodies, BodyRead, Node, Operand, ProfileDoc, RecipeNodeId, RoleSeg, Sense};
use geom_core::Tol;

fn prism(doc: ProfileDoc, corners: Vec<(f64, f64)>, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = insert(doc, Node::Profile(desc(vec![corners])));
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    )
}

/// The senses at each vertex of the result named by a crossing, sorted. Two
/// blocks side by side, assembled, the second's side leaning `lean` into the
/// first at its far end; one side of their split, which keeps both; and the
/// verb of that side and a prism one of whose edges crosses the seam, thirty
/// long either way.
fn senses(cut: bool, lean: f64) -> Vec<Vec<Sense>> {
    let doc = ProfileDoc::empty_derived("crossing-sense-tie", Tol::witness());
    let first = vec![(1.5, 1.5), (1.0, 1.5), (1.0, 1.0), (1.5, 1.0)];
    let second = vec![(1.5 - lean, 1.5), (1.5, 1.0), (2.0, 1.0), (2.0, 1.5)];
    let (doc, a) = prism(doc, first, 0.5);
    let read = fixture::body_read(&doc, a.into());
    let (doc, a) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let (doc, b) = prism(doc, second, 0.5);
    let (doc, b) = fixture::slid(doc, a, b, [0.0; 3]);
    let (doc, both) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let plane = plane_on(&doc, both, [0.0, 1.4, 0.0], [0.0, 1.0, 0.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: both.into(),
            tool: plane,
        },
    );
    let (c, s) = (-0.26 * 30.0, -0.966 * 30.0);
    let tool = vec![(1.5 - c, 1.0 - s), (1.5 + c, 1.0 + s), (1.5 - s, 1.0 + c)];
    let (doc, tool) = prism(doc, tool, 1.0);
    let (doc, tool) = fixture::slid(doc, a, tool, [0.0, 0.0, 0.25]);
    let side = BodyRead::plain(Operand::Output {
        node: split,
        port: 1,
    });
    let verb = if cut {
        Node::Subtract {
            from: side,
            tool: Bodies::spelled(vec![tool.into()]),
        }
    } else {
        Node::Intersect {
            members: Bodies::spelled(vec![side, tool.into()]),
        }
    };
    let (doc, out) = insert(doc, verb);
    let ev = run(&doc);
    assert!(failure(&ev, out).is_none(), "{:?}", failure(&ev, out));
    let mut senses: Vec<Vec<Sense>> = table(&ev, out)
        .iter()
        .filter_map(|(name, _)| match name.path.as_slice() {
            [RoleSeg::EdgeCrossing(run)] => Some(run.iter().map(|l| l.sense.clone()).collect()),
            [RoleSeg::Crossing { sense, .. }] => Some(vec![sense.clone()]),
            _ => None,
        })
        .collect();
    senses.sort();
    senses
}

/// Red where a reading at the long edge's distance finds a wedge of material
/// between the two sides: the edge's sense at the seam is then `Inside`.
#[test]
fn a_long_edge_over_a_seam_within_the_band_is_named_as_over_a_flush_one() {
    let zero = Tol::witness().eps();
    for cut in [true, false] {
        let flush = senses(cut, 0.0);
        assert!(
            flush.iter().flatten().any(|s| *s == Sense::Leaves),
            "{flush:?}"
        );
        assert_eq!(senses(cut, 0.9 * zero), flush, "cut: {cut}");
    }
}
