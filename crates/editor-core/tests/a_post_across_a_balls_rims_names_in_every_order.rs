//! **A post across the rims of a drilled ball names, in every order.** The
//! post's ends cut the ball's face in circles that cross no edge, so the kernel
//! cuts the face along meridians for itself, and those end on the hole's rims
//! and split them. The rims stay the drilled ball's two edges: a point where the
//! post crosses one is named by that edge and the post's side.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use crate::a_notch_that_touches_a_top_names_in_every_order::placed;
use crate::blocks::{failure, run};
use crate::emit_sphere_cut_in_cap::ball;
use crate::fixture::{self, axes_at, in_world, insert, len, table};
use editor_core::names::{EntityKey, Entry};
use editor_core::{
    AuthoredNode, Bodies, Evaluation, LoopProgram, Node, Operand, ProfileDoc, RecipeNodeId, RoleSeg,
};
use geom_core::Tol;

const BALL: f64 = 0.7;
const BORE: f64 = 0.5;

/// `section` extruded by `height` where `at` stands.
pub(crate) fn prism(
    doc: ProfileDoc,
    section: LoopProgram<editor_core::Formula>,
    height: f64,
    at: &geom_core::RigidMotion<f64>,
) -> (ProfileDoc, RecipeNodeId) {
    let mut profile = fixture::desc(Vec::new());
    profile.loops = vec![section.into()];
    let (doc, p) = insert(doc, Node::Profile(profile));
    let extrude = Node::Extrude {
        profile: p.into(),
        distance: len(height),
        slide: editor_core::straight(),
    };
    let (doc, body) = insert(doc, extrude);
    in_world(doc, body, at)
}

/// The ball about the origin with its poles on z, the rod through them, and the
/// 1 × 1 post along y from −0.6 to 0.6, turned about its own axis.
fn parts(degrees: f64) -> (ProfileDoc, [RecipeNodeId; 3]) {
    let doc = ProfileDoc::empty_derived("a post across a ball's rims", Tol::witness());
    let (doc, body) = ball(doc, BALL, 0.0);
    let upright = axes_at([0.0; 3], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let (doc, ball) = in_world(doc, Operand::output(body, 0), &upright);
    let circle = LoopProgram::Circle {
        centre: [len(0.0), len(0.0)].into(),
        radius: len(BORE),
    };
    let up = axes_at([0.0, 0.0, -1.5], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let (doc, rod) = prism(doc, circle, 3.0, &up);
    let (s, c) = degrees.to_radians().sin_cos();
    let square = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let along = axes_at([0.0, -0.6, 0.0], [c, 0.0, -s], [-s, 0.0, -c]);
    let (doc, post) = prism(doc, LoopProgram::polygon(square).unwrap(), 1.2, &along);
    (doc, [ball, rod, post])
}

pub(crate) fn made(op: &str, of: &[RecipeNodeId]) -> AuthoredNode {
    let members = || Bodies::spelled(of.iter().map(|&n| n.into()).collect());
    match op {
        "cut" => Node::Subtract {
            from: of[0].into(),
            tool: of[1].into(),
        },
        "joined" => Node::Union { members: members() },
        _ => Node::Intersect { members: members() },
    }
}

/// How many of `node`'s vertices on the ball's two rims are crossings of a rim,
/// which is a seam that the node `of` made. No vertex there shares its name with another.
fn crossings_on_the_rims(
    what: &str,
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    of: RecipeNodeId,
) -> usize {
    let body = crate::corpus::body_of(ev, node);
    let rim = (BALL * BALL - BORE * BORE).sqrt();
    let mut at_rims = 0;
    for (name, entry) in table(ev, node).iter() {
        let entities = match entry {
            Entry::Unique(e) => std::slice::from_ref(e),
            Entry::Tied(es) => es,
        };
        for e in entities {
            let EntityKey::Vertex(v) = e.key else {
                continue;
            };
            let p = topo::readback::vertex_point(&body, v).expect("a live vertex");
            if (p.z.abs() - rim).abs() > 1e-6 || (p.x.hypot(p.y) - BORE).abs() > 1e-6 {
                continue;
            }
            assert!(matches!(entry, Entry::Unique(_)), "{what}: {name} is tied");
            // The seams of the ball and of the rod end on the rims too.
            let [RoleSeg::Crossing { edge, .. }] = name.path.as_slice() else {
                continue;
            };
            let edge = match edge.name().path.as_slice() {
                [RoleSeg::From { of, .. }] => of.name(),
                _ => edge.name(),
            };
            if edge.node != of || !matches!(edge.path.as_slice(), [RoleSeg::Seam { .. }]) {
                continue;
            }
            at_rims += 1;
        }
    }
    at_rims
}

#[test]
fn a_post_across_a_balls_rims_names_in_every_order() {
    for degrees in [30.0, 45.0] {
        let (doc, [ball, rod, post]) = parts(degrees);
        for first in ["cut", "joined"] {
            let (doc, ball) = insert(doc.clone(), made(first, &[ball, rod]));
            for op in ["cut", "joined", "met"] {
                let what = format!("{degrees}, {first}, then {op}");
                let (doc, one) = insert(doc.clone(), made(op, &[ball, post]));
                let (doc, other) = insert(doc, made(op, &[post, ball]));
                let ev = run(&doc);
                let read = |node| {
                    assert!(
                        failure(&ev, node).is_none(),
                        "{what}: {:?}",
                        failure(&ev, node)
                    );
                    // Eight: each of the post's four long edges parts the two
                    // sides that meet there, and each side crosses a rim twice.
                    assert_eq!(crossings_on_the_rims(&what, &ev, node, ball), 8, "{what}");
                    placed(&ev, node)
                };
                let [one, other]: [BTreeMap<_, _>; 2] = [read(one), read(other)];
                if op != "cut" {
                    assert_eq!(one, other, "{what}: in either order");
                }
            }
        }
        // As one union, the ball first.
        let (doc, one) = insert(doc, made("joined", &[ball, rod, post]));
        let (doc, other) = insert(doc, made("joined", &[ball, post, rod]));
        let ev = run(&doc);
        let read = |node| {
            assert!(
                failure(&ev, node).is_none(),
                "{degrees}: {:?}",
                failure(&ev, node)
            );
            placed(&ev, node)
        };
        assert_eq!(read(one), read(other), "{degrees}: one union of three");
    }
}
