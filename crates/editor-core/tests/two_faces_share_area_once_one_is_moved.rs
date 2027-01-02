//! **Whether two selected faces share area once one body is moved**
//! ([`editor_core::faces_share_area`]): read off a plate with a round hole,
//! and a rod and a block brought to it, with the answer for each place
//! written by hand.

#![allow(clippy::expect_used, clippy::panic)]

use crate::fixture;
use crate::flag_and_pivot_mates::{Cells, empty, prism, rod, v};
use editor_core::{
    EntityKind, EvalOptions, InterrogateError, LoopProgram, Node, ProfileDoc, ProfileProgram,
    RecipeNodeId, faces_share_area,
};
use geom_core::{RigidMotion, Tol};

const UP: [f64; 3] = [0.0, 0.0, 1.0];
const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

/// A plate four by four and one high, with a hole of radius 1.5 through its
/// middle.
fn plate(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let outline = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
    let hole = LoopProgram::Circle {
        centre: [fixture::len(2.0), fixture::len(2.0)].into(),
        radius: fixture::len(1.5),
    };
    let profile = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon(outline).expect("finite").into(),
            hole.into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let (doc, profile) = fixture::insert(doc, profile);
    fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: fixture::len(1.0),
            slide: editor_core::straight(),
        },
    )
}

/// **Two faces share area where they do over their holes and round
/// outlines**, whether they look one way or at each other; not where they
/// only meet along a line, or one stands in the other's hole; and two that
/// lie on two planes are not asked.
#[test]
fn faces_share_area_by_their_own_outlines() {
    let (doc, plate) = plate(empty("share_area"));
    let (doc, thin) = rod(doc, 1.0, 1.0);
    let (doc, plug) = rod(doc, 1.5, 1.0);
    let (doc, block) = prism(doc, &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.0);
    let ev = fixture::run(&doc, &EvalOptions::default());
    let named = |body, at, look| Cells::of(&doc, body).face(at, look);
    let top = named(plate, UP, UP);
    let shares = |body, look: [f64; 3], to: [f64; 3]| {
        let at = if look == UP { UP } else { [0.0; 3] };
        let motion = RigidMotion::translation(v(to)).expect("finite");
        let own = named(body, at, look);
        faces_share_area(&ev, (body, &own), (plate, &top), &motion, Tol::witness())
            .expect("two faces")
    };
    for (what, body, [x, y], expected) in [
        ("a rod in the hole", thin, [2.0, 2.0], false),
        ("a rod across the hole's rim", thin, [2.6, 2.0], true),
        ("a rod that fills the hole", plug, [2.0, 2.0], false),
        (
            "a rod over the side by its round alone",
            thin,
            [-0.9, 2.0],
            true,
        ),
        ("a rod clear of the side", thin, [-1.1, 2.0], false),
        (
            "a rod past the corner, its square over it",
            thin,
            [-0.8, -0.8],
            false,
        ),
        ("a block along the side", block, [-1.0, 1.0], false),
        ("a block over the side", block, [-0.9, 1.0], true),
        ("a block within the plate", block, [0.0, 0.0], true),
    ] {
        assert_eq!(
            shares(body, UP, [x, y, 0.0]),
            Some(expected),
            "{what}, level"
        );
        assert_eq!(
            shares(body, DOWN, [x, y, 1.0]),
            Some(expected),
            "{what}, on it"
        );
        assert_eq!(shares(body, UP, [x, y, 0.5]), None, "{what}, above it");
    }
    // An edge is no face.
    let edge = Cells::of(&doc, block).edge([0.0; 3], [1.0, 0.0, 0.0]);
    let motion = RigidMotion::identity();
    let read = faces_share_area(&ev, (block, &edge), (plate, &top), &motion, Tol::witness());
    assert!(
        matches!(
            read,
            Err(InterrogateError::WrongKind {
                wanted: EntityKind::Face,
                ..
            })
        ),
        "{read:?}"
    );
}
