//! **A long edge that crosses a seam of two blocks is named by the same
//! senses whether their sides are flush or lie within the band** (N2), and a
//! part that is thin and no tie builds. The two sides are one sheet as far as
//! the blocks run, and a share of ε apart there is past the band at the far
//! end of an edge many times as long.
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::blocks::{failure, run};
use crate::fixture::{self, desc, insert, len, plane_on, table};
use editor_core::{
    AuthoredNode, Bodies, BodyRead, Formula, Node, Operand, ProfileDoc, RecipeNodeId, RoleSeg,
    Sense,
};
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

#[derive(Clone, Copy, Debug)]
enum Verb {
    Subtract,
    Intersect,
    Union,
}

/// Two blocks `height` tall side by side, assembled, `swapped` with the
/// second first; whole, or `split` across, by the side that keeps both; and
/// a prism one of whose edges crosses the seam at its middle at `bearing`
/// degrees, [`LONG`] either way, that `verb` takes with them.
#[derive(Clone, Copy, Debug)]
struct Pose {
    height: f64,
    bearing: f64,
    split: bool,
    swapped: bool,
    verb: Verb,
}

const LONG: f64 = 30.0;
/// How wide the blocks' touching sides are.
const WIDE: f64 = 0.5;

/// The senses at each vertex of the result named by a crossing, sorted, the
/// second block's side leaning `lean` into the first at its far end.
fn senses(pose: Pose, lean: f64) -> Vec<Vec<Sense>> {
    let (near, far) = (1.0, 1.0 + WIDE);
    let doc = ProfileDoc::empty_derived("crossing-sense-tie", Tol::witness());
    let first = vec![(1.5, far), (1.0, far), (1.0, near), (1.5, near)];
    let second = vec![(1.5 - lean, far), (1.5, near), (2.0, near), (2.0, far)];
    let (doc, a) = prism(doc, first, pose.height);
    let read = fixture::body_read(&doc, a.into());
    let (doc, a) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let (doc, b) = prism(doc, second, pose.height);
    let (doc, b) = fixture::slid(doc, a, b, [0.0; 3]);
    let mut members = vec![a.into(), b.into()];
    if pose.swapped {
        members.reverse();
    }
    let (doc, both) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(members),
        },
    );
    let (doc, side) = if pose.split {
        let plane = plane_on(&doc, both, [0.0, 1.4, 0.0], [0.0, 1.0, 0.0]);
        let (doc, split) = insert(
            doc,
            Node::Split {
                target: both.into(),
                tool: plane,
            },
        );
        (
            doc,
            BodyRead::plain(Operand::Output {
                node: split,
                port: 1,
            }),
        )
    } else {
        (doc, BodyRead::plain(Operand::from(both)))
    };
    let (s, c) = pose.bearing.to_radians().sin_cos();
    let (c, s) = (c * LONG, s * LONG);
    let tool = vec![(1.5 - c, 1.0 - s), (1.5 + c, 1.0 + s), (1.5 - s, 1.0 + c)];
    let (doc, tool) = prism(doc, tool, pose.height);
    let (doc, tool) = fixture::slid(doc, a, tool, [0.0, 0.0, 0.5 * pose.height]);
    let (doc, out) = insert(doc, pose.verb.of(side, tool.into()));
    let ev = run(&doc);
    assert!(
        failure(&ev, out).is_none(),
        "{pose:?}: {:?}",
        failure(&ev, out)
    );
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

impl Verb {
    fn of(self, target: BodyRead<Formula>, tool: BodyRead<Formula>) -> AuthoredNode {
        match self {
            Self::Subtract => Node::Subtract {
                from: target,
                tool: Bodies::spelled(vec![tool]),
            },
            Self::Intersect => Node::Intersect {
                members: Bodies::spelled(vec![target, tool]),
            },
            Self::Union => Node::Union {
                members: Bodies::spelled(vec![target, tool]),
            },
        }
    }
}

/// Red where a reading at the long edge's distance finds a wedge of material
/// between the two sides: the edge's sense at the seam is then `Inside`. The
/// tall blocks are red where the side is read over the reach of the edges it
/// lies between, which run up the seam and not across it. In the swapped
/// order alone no such reading was seen to go wrong.
#[test]
fn a_long_edge_over_a_seam_within_the_band_is_named_as_over_a_flush_one() {
    let zero = Tol::witness().eps();
    let pose = Pose {
        height: 0.5,
        bearing: 255.0,
        split: true,
        swapped: false,
        verb: Verb::Intersect,
    };
    for (pose, leans) in [
        (pose, &[0.9, -0.9][..]),
        (
            Pose {
                height: 20.0,
                ..pose
            },
            &[0.9],
        ),
        (
            Pose {
                height: 60.0,
                ..pose
            },
            &[0.3, 0.9],
        ),
        (
            Pose {
                bearing: 340.0,
                verb: Verb::Subtract,
                ..pose
            },
            &[0.9],
        ),
        (
            Pose {
                split: false,
                verb: Verb::Union,
                ..pose
            },
            &[0.3],
        ),
        (
            Pose {
                swapped: true,
                ..pose
            },
            &[0.9],
        ),
    ] {
        let flush = senses(pose, 0.0);
        assert!(
            flush.iter().flatten().any(|s| *s == Sense::Leaves),
            "{pose:?}: {flush:?}"
        );
        for lean in leans {
            assert!(
                (lean * LONG / WIDE).abs() > 10.0,
                "the premise: past the band at the edge's end"
            );
            assert_eq!(senses(pose, lean * zero), flush, "{pose:?}, {lean} ε");
        }
    }
}

/// **A shim eleven hundred ε thick at its back, its thin edge a hundredth of its
/// length either way of the tool, is cut, met, united and taken away.** Its
/// two faces lie past the band of each other over most of their length, and
/// within it as far out as the thin edge runs. Red where a face is read no
/// farther than that.
#[test]
fn a_shim_with_a_short_thin_edge_builds() {
    let thick = 1100.0 * Tol::witness().eps();
    let wide = 0.02;
    let doc = ProfileDoc::empty_derived("crossing-sense-shim", Tol::witness());
    let back = 2.0;
    let corners = vec![
        (1.0, 1.0),
        (back, 1.0 - 0.5 * thick),
        (back, 1.0 + 0.5 * thick),
    ];
    let (doc, shim) = prism(doc, corners, wide);
    let read = fixture::body_read(&doc, shim.into());
    let (doc, shim) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let (s, c) = 240.0_f64.to_radians().sin_cos();
    let tool = vec![(1.0 - c, 1.0 - s), (1.0 + c, 1.0 + s), (1.0 - s, 1.0 + c)];
    let (doc, tool) = prism(doc, tool, 1.0);
    let (doc, tool) = fixture::slid(doc, shim, tool, [0.0, 0.0, 0.5 * wide]);
    for (verb, target, by) in [
        (Verb::Subtract, shim, tool),
        (Verb::Intersect, shim, tool),
        (Verb::Union, shim, tool),
        (Verb::Subtract, tool, shim),
    ] {
        let (doc, out) = insert(doc.clone(), verb.of(target.into(), by.into()));
        let ev = run(&doc);
        assert!(
            failure(&ev, out).is_none(),
            "{verb:?}: {:?}",
            failure(&ev, out)
        );
    }
}
