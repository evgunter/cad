//! **A brick joined to a cylinder tangent to its wall is embedded: its tie
//! and the horn beside it are both read.**
//!
//! The brick `(0, 2) × (0, 2) × (0, 1)` joined to a cylinder of radius 1
//! about `(0, 1)`, `z ∈ [−1, 0]`, tangent to the brick's `y = 0` wall along
//! the `z` line through the origin. The wall (above `z = 0`) and the
//! cylinder (below) share the origin alone, the wall's foot and the
//! cylinder's rim leaving it along `+x`: tier 3's tie, which the
//! certificate reads by its two readings beside the contact
//! (`injective::tied_parted`): the slopes' difference at the vertex, a
//! depth decided within ε, and the bends' sign. Beside it the brick's floor
//! keeps a horn, its two edges leaving the origin along one ray, which the
//! plane corner reads from its tied end (`injective::lens_leaves`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

use crate::band_open_mixed_chain::door_in_every_pose;

fn tol() -> Tol {
    Tol::witness()
}

fn body() -> topo::AtRestBody<f64> {
    let brick = sweep::test_support::finished(
        "a brick",
        sweep::test_support::brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol()),
        tol(),
    );
    let can = sweep::test_support::finished(
        "a cylinder",
        sweep::test_support::cylinder_of_arcs_at(4, 1.0, Point2::new(0.0, 1.0), -1.0, 1.0, tol()),
        tol(),
    );
    match topo::union(&brick, &can, tol()) {
        Ok(topo::BooleanResult::Body(bb)) => bb.body,
        other => panic!("the union builds: {other:?}"),
    }
}

/// The as-built body's two tied faces, found by geometry (keys are
/// stable under the poses' moves): the wall `y = 0` above the floor, the
/// cylinder's face under the brick on the wall's side (the one holding
/// the origin and reaching `(1, 1)`).
struct Named {
    wall: topo::FaceKey,
    cylinder: topo::FaceKey,
}

fn named(b: &topo::AtRestBody<f64>) -> Named {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let points: Vec<_> = b.vertex_points().collect();
    let corners = |f: topo::FaceKey| {
        points
            .iter()
            .filter(|(v, _)| b.faces_of_vertex(*v).is_some_and(|fs| fs.contains(&f)))
            .map(|(_, p)| *p)
            .collect::<Vec<_>>()
    };
    let kind = |f: topo::FaceKey| topo::query::face_surface_kind(b, f);
    let faces: Vec<topo::FaceKey> = b.faces().map(|(k, _)| k).collect();
    let plane_where = |on: &dyn Fn(&geom_core::Point3<f64>) -> bool| {
        faces
            .iter()
            .copied()
            .filter(|&f| kind(f) == Some(geom::SurfaceKind::Plane))
            .filter(|&f| {
                let c = corners(f);
                !c.is_empty() && c.iter().all(on)
            })
            .collect::<Vec<_>>()
    };
    let walls = plane_where(&|p| near(p.y, 0.0) && p.z >= -1e-9);
    let cylinders: Vec<_> = faces
        .iter()
        .copied()
        .filter(|&f| kind(f) == Some(geom::SurfaceKind::Cylinder))
        .filter(|&f| {
            corners(f)
                .iter()
                .any(|p| near(p.x, 0.0) && near(p.y, 0.0) && near(p.z, 0.0))
                && corners(f).iter().any(|p| near(p.x, 1.0) && near(p.y, 1.0))
        })
        .collect();
    let ([wall], [cylinder]) = (walls.as_slice(), cylinders.as_slice()) else {
        let curved: Vec<_> = faces
            .iter()
            .filter(|&&f| kind(f) == Some(geom::SurfaceKind::Cylinder))
            .map(|&f| (f, corners(f)))
            .collect();
        panic!("one wall, one cylinder: {walls:?} {cylinders:?}; {curved:?}");
    };
    Named {
        wall: *wall,
        cylinder: *cylinder,
    }
}

/// **The tied pair is parted and the whole body is `Embedded` in every
/// pose.** The wall and the cylinder are asked alone as built, then every
/// face of the body in each pose. Red if the tie's readings stop parting
/// its pair, or if the floor's horn is read by no corner: the body then
/// refuses the departure at the origin, on the floor.
#[test]
fn the_tied_pair_and_the_whole_body_are_embedded_in_every_pose() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    let b = body();
    let n = named(&b);
    let got =
        topo::clearance::embedded(&b.geometric(), vec![n.wall, n.cylinder], band, budgets).verdict;
    assert!(
        matches!(got, Embedding::Embedded),
        "the tie's pair, the wall and the cylinder: {got:?}"
    );
    for (pose, report) in door_in_every_pose(body()) {
        assert!(
            matches!(report.verdict, Embedding::Embedded),
            "{pose}: {:?} {:?}",
            report.verdict,
            report.receipt
        );
    }
}
