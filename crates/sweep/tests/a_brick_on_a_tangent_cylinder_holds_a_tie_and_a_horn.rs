//! **A brick joined to a cylinder tangent to its wall: the tie is read,
//! the horn beside it is not** (`embed/contact-depth`).
//!
//! The brick `(0, 2) × (0, 2) × (0, 1)` joined to a cylinder of radius 1
//! about `(0, 1)`, `z ∈ [−1, 0]`, tangent to the brick's `y = 0` wall along
//! the `z` line through the origin. The wall (above `z = 0`) and the
//! cylinder (below) share the origin alone, the wall's foot and the
//! cylinder's rim leaving it along `+x`: tier 3's tie, which the
//! certificate reads by its two readings beside the contact
//! (`injective::tied_parted`): the slopes' difference at the vertex, a
//! depth decided within ε, and the bends' sign. Beside it the brick's floor
//! keeps a horn, its two edges leaving the origin along one ray, which no
//! reading of this unit's reads: the body refuses there
//! (`work/embedcorner/a-horn-on-a-curved-faces-chart-is-read-by-no-corner.md`,
//! its 2026-12-07 evidence).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, SharedCell};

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

/// The as-built body's faces and vertex, found by geometry (keys are
/// stable under the poses' moves): the wall `y = 0` above the floor, the
/// cylinder's face under the brick on the wall's side (the one holding
/// the origin and reaching `(1, 1)`), the planes on `z = 0`, and the vertex at the origin.
struct Named {
    wall: topo::FaceKey,
    cylinder: topo::FaceKey,
    floor: Vec<topo::FaceKey>,
    origin: topo::VertexKey,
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
    let origins: Vec<_> = points
        .iter()
        .filter(|(_, p)| near(p.x, 0.0) && near(p.y, 0.0) && near(p.z, 0.0))
        .map(|(v, _)| *v)
        .collect();
    let ([wall], [cylinder], [origin]) =
        (walls.as_slice(), cylinders.as_slice(), origins.as_slice())
    else {
        let curved: Vec<_> = faces
            .iter()
            .filter(|&&f| kind(f) == Some(geom::SurfaceKind::Cylinder))
            .map(|&f| (f, corners(f)))
            .collect();
        panic!(
            "one wall, one cylinder, one origin: {walls:?} {cylinders:?} {origins:?}; {curved:?}"
        );
    };
    Named {
        wall: *wall,
        cylinder: *cylinder,
        floor: plane_where(&|p| near(p.z, 0.0)),
        origin: *origin,
    }
}

/// **The tie pair is read and parted; the body refuses at the horn.** The
/// wall and the cylinder, asked alone as built, are embedded. The whole
/// body, in every pose, refuses `Uncertified` `Departure` at the origin
/// on a pair of a floor plane against a face that is neither of the tie's,
/// never the tie's pair. Red if the tie's readings stop parting its pair,
/// or the refusal moves: a reading of the horn turns the whole body
/// `Embedded`, which re-states this row.
#[test]
fn the_tie_pair_is_parted_and_the_body_refuses_at_its_horn() {
    // Pinned red, the whole body's refusal at its horn:
    // work/embedcorner/a-horn-on-a-curved-faces-chart-is-read-by-no-corner.md
    // owns the reading that would certify it.
    let band = geom_core::Band::linear(tol()).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let b = body();
    let n = named(&b);
    for (pose, report) in door_in_every_pose(body()) {
        let Embedding::Refused(EngineRefusal::Uncertified {
            a,
            b: other,
            shared: SharedCell::Vertex(v),
            arm,
        }) = report.verdict
        else {
            panic!("{pose}: refused at the horn: {:?}", report.verdict);
        };
        let tie = [n.wall, n.cylinder];
        assert!(
            v == n.origin
                && arm.name() == "departure"
                && (n.floor.contains(&a) || n.floor.contains(&other))
                && !tie.contains(&a)
                && !tie.contains(&other),
            "{pose}: the horn's pair at the origin: {a:?} {other:?} {v:?} {}",
            arm.name()
        );
    }
    let got =
        topo::clearance::embedded(&b.geometric(), vec![n.wall, n.cylinder], band, budgets).verdict;
    assert!(
        matches!(got, Embedding::Embedded),
        "the tie's pair, the wall and the cylinder: {got:?}"
    );
}
