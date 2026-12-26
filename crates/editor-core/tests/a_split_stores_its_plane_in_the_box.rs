//! **A split stores its plane at a point in the session box, which the plane
//! alone fixes** (`crates/geom-core/README.md`, "Where a carrier is held"): a
//! plane pose states no point, and its point nearest the origin can stand
//! outside the box while the cut is well inside it. The cut faces keep the
//! point, and a selection reads it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{desc, insert, len, plane_on, plane_on_frame};

use editor_core::{
    CancelToken, Cmp, EntityKind, EvalOptions, GeomPred, NamePat, Node, ProfileDoc, Selector,
    SplitHalf, SplitSide, ValuePayload, VarEnv, select_where, test_support::evaluate,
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

/// The cut face of the 10 m block on `ring`, cut by the upright plane
/// `x = 10`: the origin of its frame, and how `PlaneDistance` compares it
/// with the block's wall at `y = 5`.
fn cut_face_of(ring: Vec<(f64, f64)>) -> ([f64; 3], Vec<&'static str>) {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty_derived("a-block-cut-across", tol);
    let (doc, square) = insert(doc, Node::Profile(desc(vec![ring])));
    let (doc, block) = insert(
        doc,
        Node::Extrude {
            profile: square.into(),
            distance: len(10.0),
            slide: editor_core::straight(),
        },
    );
    let tool = plane_on(&doc, block, [10.0, 7.0, 0.0], [1.0, 0.0, 0.0]);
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
    let half = doc.output(split, SplitHalf::Below.port()).unwrap();
    let faces = editor_core::all_faces(&ev, half);
    // The face whose outward normal is `sense` along `axis`, at `at` on it.
    let find = |axis: usize, sense: f64, at: f64| {
        let is_it = |name: &&_| {
            editor_core::face_frame(&ev, half, name).is_ok_and(|pose| {
                let out = pose.axis * pose.sense.signed(1.0);
                let (out, o) = ([out.x, out.y, out.z], pose.origin);
                (out[axis] - sense).abs() < 1e-9 && ([o.x, o.y, o.z][axis] - at).abs() < 1e-9
            })
        };
        faces.iter().find(is_it).unwrap().clone()
    };
    let (cut, wall) = (find(0, 1.0, 10.0), find(1, -1.0, 5.0));
    let origin = editor_core::face_frame(&ev, half, &cut).unwrap().origin;
    let every_face = Selector::of(NamePat::of_kind(EntityKind::Face));
    let answers = [
        (Cmp::Less, "inside"),
        (Cmp::Approx, "on"),
        (Cmp::Greater, "outside"),
    ]
    .into_iter()
    .filter(|(cmp, _)| {
        let asked = GeomPred::PlaneDistance {
            face: wall.clone(),
            cmp: *cmp,
            value: len(0.0),
        };
        select_where(&ev, half, &every_face, &[asked], &VarEnv::default(), tol)
            .unwrap()
            .contains(&cut)
    })
    .map(|(_, what)| what)
    .collect();
    ([origin.x, origin.y, origin.z], answers)
}

/// **One cut answers alike whichever corner its sketch starts at**: the cut
/// face's stored point is the plane's own nearest the origin, which the box
/// holds, and what a `PlaneDistance` selection says of the face is the same.
/// *Breaks if* the split's point is read off the body, whose first vertex
/// moves with the sketch's start, or moves though the box holds it.
#[test]
fn a_cut_face_stands_at_one_point_whichever_corner_the_sketch_starts_at() {
    let ring = [(5.0, 5.0), (15.0, 5.0), (15.0, 15.0), (5.0, 15.0)];
    let first = cut_face_of(ring.to_vec());
    assert_eq!(first.0, [10.0, 0.0, 0.0], "the origin's foot on the plane");
    assert_eq!(first.1.len(), 1, "one answer: {:?}", first.1);
    for start in 1..4 {
        let mut turned = ring;
        turned.rotate_left(start);
        assert_eq!(cut_face_of(turned.to_vec()), first, "from corner {start}");
    }
}
