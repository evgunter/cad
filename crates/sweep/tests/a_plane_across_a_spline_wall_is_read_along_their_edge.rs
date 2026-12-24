//! **A plane that cuts a spline wall is read as holding their edge along the
//! wall's own image of it** (`topo::injective`'s `wall_row`): the pair is
//! asked alone, as two windows, since the bodies' other pairs are not all
//! read yet.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use topo::clearance::{
    BoundVerdict, Budgets, ClearanceBound, DEFAULT_MAX_CELL_DEPTH, Side, Sweep, Which,
};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, FinishedBody as _, LoopBoundary};

/// Four square sections a metre apart, swayed `0.3` to either side of the
/// `z` axis in turn: four spline walls, the two across `x` swaying with
/// their corner edges.
fn swaying_loft(tol: Tol) -> AtRestBody<f64> {
    let square = |dx: f64| {
        let corners = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        ProfileLoop::<f64>::polygon(corners.map(|(x, y)| Point2::new(dx + x, y)))
    };
    let sections = [-0.3, 0.3, -0.3, 0.3].map(|dx| vec![square(dx)]);
    let places = [0.0, 1.0, 2.0, 3.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    sweep::loft_body::<f64>(&sections, &places, 2, tol)
        .expect("the sections loft")
        .body
}

fn edges_of(body: &Body<f64>, f: FaceKey) -> BTreeSet<EdgeKey> {
    let face = body.face(f).unwrap();
    face.loops()
        .flat_map(|(l, _, _)| match body.get_loop(l).unwrap().boundary {
            LoopBoundary::Empty { .. } => Vec::new(),
            LoopBoundary::Cycle { first } => body.loop_cycle(first).unwrap(),
        })
        .map(|he| body.get_half_edge(he).unwrap().edge)
        .collect()
}

/// **A spline wall that sways through a plane holds with it at their cut's
/// corners**: the loft united with a block whose face lies in `x = 1`, and
/// each of the two walls across `x` asked against that face, as built and
/// turned. The cut is a straight line across the wall, and at its ends,
/// where the loft's corner edges cross the plane, the plane face's part is a
/// corner of two spline edges, which is not presented. So nothing but the
/// plane itself is left to sign the wall there, and it has to be read as
/// holding the cut. Red, refused `Departure` at the cut, if it is not.
///
/// The two walls along `x` are not asked: they refuse where the cut reaches
/// the loft's end.
#[test]
fn a_plane_cutting_a_swaying_wall_holds_with_it() {
    let tol = Tol::witness();
    let block = sweep::test_support::brick::<f64>((1.0, 3.0), (-3.0, 3.0), (-0.5, 3.5), tol);
    let block = topo::finish(topo::Built::of(block), tol).expect("the block finishes");
    let union = topo::union(&swaying_loft(tol), &block, tol).expect("the union builds");
    let body = union.body().expect("a body").body.clone();
    // The faces across `x`: every wall's middle, and the plane `x = 1`.
    let faces = |spline: bool| -> Vec<FaceKey> {
        body.faces()
            .map(|(k, _)| k)
            .filter(|&f| match body.face_surface(f) {
                Ok(surface @ geom::Surface::Nurbs(_)) => {
                    let jet = surface.jet(0.5, 0.5);
                    spline && jet.du.cross(jet.dv).x.abs() > 1.0
                }
                Ok(geom::Surface::Plane { frame }) => {
                    !spline && frame.axis().x.abs() > 0.5 && frame.origin().x == 1.0
                }
                _ => false,
            })
            .collect()
    };
    let pairs: Vec<(FaceKey, FaceKey)> = faces(true)
        .into_iter()
        .flat_map(|wall| faces(false).into_iter().map(move |plane| (wall, plane)))
        .filter(|&(wall, plane)| !edges_of(&body, wall).is_disjoint(&edges_of(&body, plane)))
        .collect();
    assert_eq!(pairs.len(), 2, "two walls across x meet the plane");
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let turned = Affine3::rotation_about_axis(Point3::origin(), axis, 0.7);
    let turned = body
        .moved(&geom_core::test_support::rigid(&turned, tol), tol)
        .expect("turns");
    let sweep = Sweep {
        bound: ClearanceBound::StrictlyPositive,
        band: Band::linear(tol).expect("a band"),
        budgets: Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 4_096,
        },
    };
    for (pose, body) in [("as built", &body), ("turned", &turned)] {
        let geometric = body.geometric();
        let window = |f, which| Side::windows_of(&geometric, vec![f], which).expect("a window");
        for &(wall, plane) in &pairs {
            let r = sweep.run(
                &window(wall, Which::First),
                &window(plane, Which::Second),
                true,
                |_| Err::<(), _>("no witness confirmed".to_owned()),
            );
            assert!(
                matches!(r.verdict, BoundVerdict::Holds),
                "{pose}: {wall:?} and {plane:?} hold: {:?} {:?}",
                r.verdict,
                r.receipt
            );
        }
    }
}
