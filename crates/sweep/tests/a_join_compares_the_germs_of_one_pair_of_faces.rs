//! **What a join reads of its germs grows as they do.** A germ is compared
//! for a partner with those of its own pair of faces, once in a join, so a
//! plate with twice the pockets costs twice the comparisons. Red where each
//! germ is compared with every other, and where the germs are compared again
//! for each segment.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::{Profile, ProfileLoop, SketchPlane, Start, start};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanResult};

/// The rectangle over `x` and `y`.
fn rectangle(x: (f64, f64), y: (f64, f64)) -> ProfileLoop<f64> {
    let tol = Tol::witness();
    start(Point2::new(x.0, y.0))
        .line_to(Point2::new(x.1, y.0), tol)
        .unwrap()
        .line_to(Point2::new(x.1, y.1), tol)
        .unwrap()
        .line_to(Point2::new(x.0, y.1), tol)
        .unwrap()
        .line_to(Start, tol)
        .unwrap()
        .into()
}

/// The prisms over `loops`, one tall, from the height `z`.
fn prisms(loops: Vec<ProfileLoop<f64>>, z: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    let profile = Profile::new(plane, loops).validate(tol).unwrap();
    let along = Extrusion::straight(1.0, ExtrudeSide::Along);
    finished("prisms", extrude(&profile, along, tol).unwrap().body, tol)
}

/// How many pairs of germs the cut of `pockets` square pockets compares, by
/// one tool of as many solids.
fn compared(pockets: u32) -> u64 {
    let wide = f64::from(pockets);
    let plate = prisms(vec![rectangle((0.0, wide), (0.0, 1.0))], 0.0);
    let pocket = |k| rectangle((f64::from(k) + 0.2, f64::from(k) + 0.8), (0.2, 0.8));
    let tool = prisms((0..pockets).map(pocket).collect(), 0.5);
    topo::germs_compared();
    match topo::subtract(&plate, &tool, Tol::witness()) {
        Ok(BooleanResult::Body(cut)) => {
            // The plate's six faces, and four walls and a floor for each pocket.
            assert_eq!(cut.body.faces().count(), 6 + 5 * pockets as usize);
        }
        other => panic!("the pockets are cut: {other:?}"),
    }
    topo::germs_compared()
}

#[test]
fn twice_the_pockets_cost_twice_the_comparisons() {
    let few = compared(3);
    assert!(few > 0, "a cut compares germs");
    assert_eq!(compared(6), 2 * few);
}
