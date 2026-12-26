//! **A split holds its plane at a point beside the body it cuts**
//! (`crates/geom-core/README.md`, "Where a carrier is held"): a plane pose
//! states no point, and its point nearest the origin can stand outside the
//! session box while the cut is well inside it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{desc, insert, len, plane_on_frame};

use editor_core::{
    CancelToken, EvalOptions, Node, ProfileDoc, SplitSide, ValuePayload, test_support::evaluate,
};
use geom::Surface;
use geom_core::Tol;
use geom_core::tolerance::SESSION_BOX_EXTENT;

/// **A block near a corner of the box, cut upright and aslant through its
/// middle, splits in two equal halves**: 10 m a side, from 980 m to 990 m
/// along `x` and `y`, by the plane through (985, 985) whose normal is 30°
/// off `x`. That plane's point nearest the origin is (1165, 673), out of
/// the box. *Breaks if* the cut's faces store that point: the finished-body
/// gate refuses it at the least ε, where a stored point is read to about
/// 1,002 m, and the point is asserted here at every ε.
#[test]
fn a_block_near_the_boxs_corner_splits_on_a_plane_held_in_the_box() {
    let tol = Tol::witness();
    let (near, far) = (980.0, 990.0);
    let doc = ProfileDoc::empty_derived("a-far-block-split", tol);
    let (doc, square) = insert(
        doc,
        Node::Profile(desc(vec![vec![
            (near, near),
            (far, near),
            (far, far),
            (near, far),
        ]])),
    );
    let (doc, block) = insert(
        doc,
        Node::Extrude {
            profile: square.into(),
            distance: len(10.0),
            slide: editor_core::straight(),
        },
    );
    let (sin, cos) = 30.0_f64.to_radians().sin_cos();
    let tool = plane_on_frame(&doc, block, [985.0, 985.0, 0.0], [cos, sin, 0.0]);
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: block.into(),
            tool,
        },
    );
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    );
    let value = ev
        .value(split)
        .unwrap_or_else(|| panic!("the split evaluates: {:?}", ev.node_error(split)));
    let ValuePayload::Split { above, below } = &value.payload else {
        panic!("a split's value is its two halves")
    };
    for (name, side) in [("above", above), ("below", below)] {
        let SplitSide::Body(half) = side else {
            panic!("{name}: material on both sides")
        };
        let half = half.holding().finished(tol).unwrap();
        let volume = topo::test_support::pinned_volume(name, &half, tol).volume;
        assert!((volume - 500.0).abs() < 1e-6, "{name}: {volume}");
        for (face, _) in half.faces() {
            let Ok(Surface::Plane { frame }) = half.face_surface(face) else {
                panic!("{name}: a block's faces are planes")
            };
            let at = frame.origin();
            assert!(
                [at.x, at.y, at.z]
                    .iter()
                    .all(|c| c.abs() <= SESSION_BOX_EXTENT),
                "{name}: held at {at:?}"
            );
        }
    }
}
