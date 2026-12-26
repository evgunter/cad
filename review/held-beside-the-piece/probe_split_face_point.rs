//! Review probe: what an editor reads of a split's cut face.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture::{desc, insert, len, plane_on_frame};
use editor_core::{
    CancelToken, Cmp, EntityKind, EvalOptions, GeomPred, NamePat, Node, ProfileDoc, Selector,
    SplitHalf, VarEnv, select_where, test_support::evaluate,
};
use geom_core::Tol;

/// The cut face of `ring` extruded 10 m and cut by the upright plane x = 10:
/// its frame's origin, and which side of the y = 5 wall `PlaneDistance`
/// puts it.
fn read(ring: Vec<(f64, f64)>) -> ([f64; 3], Vec<&'static str>) {
    let tol = Tol::witness();
    let doc = ProfileDoc::empty_derived("review-split-face", tol);
    let (doc, square) = insert(doc, Node::Profile(desc(vec![ring])));
    let (doc, block) = insert(doc, Node::Extrude {
        profile: square.into(), distance: len(10.0), slide: editor_core::straight(),
    });
    let tool = plane_on_frame(&doc, block, [10.0, 7.0, 0.0], [1.0, 0.0, 0.0]);
    let (doc, split) = insert(doc, Node::Split { target: block.into(), tool });
    let ev = evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), tol);
    let h = doc.output(split, SplitHalf::Below.port()).unwrap();
    let faces = editor_core::all_faces(&ev, h);
    let find = |axis: usize, s: f64, at: f64| {
        faces.iter().find(|n| editor_core::face_frame(&ev, h, n).is_ok_and(|p| {
            let k = p.sense.signed(1.0);
            let n = p.axis * k;
            let (n, o) = ([n.x, n.y, n.z], [p.origin.x, p.origin.y, p.origin.z]);
            (n[axis] - s).abs() < 1e-9 && (o[axis] - at).abs() < 1e-9
        })).unwrap().clone()
    };
    let cut = find(0, 1.0, 10.0);
    let wall = find(1, -1.0, 5.0);
    let o = editor_core::face_frame(&ev, h, &cut).unwrap().origin;
    let sel = Selector::of(NamePat::of_kind(EntityKind::Face));
    let mut said = Vec::new();
    for (cmp, what) in [(Cmp::Less, "inside"), (Cmp::Approx, "on"), (Cmp::Greater, "outside")] {
        let got = select_where(&ev, h, &sel,
            &[GeomPred::PlaneDistance { face: wall.clone(), cmp, value: len(0.0) }],
            &VarEnv::default(), tol).unwrap();
        if got.contains(&cut) { said.push(what); }
    }
    ([o.x, o.y, o.z], said)
}

#[test]
fn the_cut_faces_point_follows_the_bodys_first_vertex() {
    let (a, b, c, d) = ((5.0, 5.0), (15.0, 5.0), (15.0, 15.0), (5.0, 15.0));
    println!("PROBE square             {:?}", read(vec![a, b, c, d]));
    println!("PROBE same, from corner 3 {:?}", read(vec![c, d, a, b]));
}
