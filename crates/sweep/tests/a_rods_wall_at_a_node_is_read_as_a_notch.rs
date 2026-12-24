//! **A rod's wall at a node, where one of its two arcs is the partner's, is
//! parted from the partner's wall in two pieces** (`topo::injective`'s notch
//! on a cylinder).
//!
//! Two unit rods whose axes meet at right angles, one through (about `z`) and
//! one from the axes' meeting point out along `y`, its seams at the nodes
//! `±x̂`. In their union the through rod's wall loses the quarter about `+y`
//! that the branch covers, so at each node it turns round 270° between two
//! section arcs. The branch's half wall holds one of them and leaves the node
//! along its seam, in the middle of the quarter. The two cylinders are tangent
//! at a node, so one plane holds both sectors, and only a cut wall is parted
//! there.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::germ_pair::spin;
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{AtRestBody, Body, BooleanResult};

/// A unit rod about `z` from `z0` to `z1`, its seams `turn` off `±x̂`.
fn rod(z0: f64, z1: f64, turn: f64) -> Body<f64> {
    let tol = Tol::witness();
    let rim = profile::circle(Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    let section = profile::Profile::new(plane, vec![rim.into()])
        .validate(tol)
        .unwrap();
    let along = Extrusion::Distance {
        depth: z1 - z0,
        side: ExtrudeSide::Along,
    };
    let body = extrude(&section, along, tol).unwrap().body;
    spin(&body, Vec3::new(0.0, 0.0, 1.0), turn)
}

/// The through rod joined with the branch.
fn tee() -> AtRestBody<f64> {
    let tol = Tol::witness();
    let through = finished("the through rod", rod(-2.0, 2.0, 0.4), tol);
    let branch = spin(&rod(0.0, 2.0, 0.0), Vec3::new(1.0, 0.0, 0.0), -FRAC_PI_2);
    let branch = finished("the branch", branch, tol);
    match topo::union(&through, &branch, tol) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the tee builds: {other:?}"),
    }
}

/// **Every two walls of the tee are embedded**, each pair asked alone. The
/// tee is the closed form's: two rods' volumes, `4π` and `2π`, less the half
/// bicylinder they share, `8/3`. Red if the through rod's wall is not cut at
/// its nodes: the pair is then split to the depth floor and refused.
#[test]
fn a_tees_walls_are_parted_at_its_nodes() {
    let tol = Tol::witness();
    let tee = tee();
    let m = topo::mass_properties(&tee, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    let want = 6.0 * PI - 8.0 / 3.0;
    assert!(
        (m.enclosure.volume - want).abs() <= m.enclosure.volume_pad + 1e-9,
        "the tee's volume {} against {want}",
        m.enclosure.volume
    );
    let band = Band::linear(tol).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    let walls: Vec<_> = tee
        .faces()
        .filter(|(_, f)| {
            matches!(
                tee.get_surface(f.surface),
                Ok(geom::Surface::Cylinder { .. })
            )
        })
        .map(|(f, _)| f)
        .collect();
    assert_eq!(walls.len(), 4, "two halves of each wall");
    for (i, &f) in walls.iter().enumerate() {
        for &g in &walls[i + 1..] {
            let got = embedded(&tee.geometric(), vec![f, g], band, budgets).verdict;
            assert_eq!(got, Embedding::Embedded, "{f:?} and {g:?}");
        }
    }
}
