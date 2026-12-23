//! **A cylinder and an annulus pinched along one circle, right side and
//! wrong.** The cylinder `r = 1`, `y ∈ [0, 1]`, under the annulus
//! `r ∈ [1, 2]`, `y ∈ [1, 2]`, both revolved about `y`, the annulus turned
//! `50°` so that their seams stand apart. Their union is two solids
//! touching only along the circle `r = 1`, `y = 1`: the cylinder's top rim
//! and the annulus's inner bottom rim, two circle edges along one curve
//! that tie at no vertex.
//!
//! - **Right side.** Each rim's wedge is its own solid's quarter turn, the
//!   two on either side of the circle. With the contacts it names
//!   recorded, tier 3′ reads the two wedges disjoint and finds nothing but
//!   the two parts' curved face pairs it cannot read yet
//!   (`CensusUndecidable`).
//! - **Wrong side.** The union reverted as a void in a brick bounds the
//!   complement of each wedge, so the two overlap. Tier 3 reads no tie and
//!   passes it. With its records complete, tier 3′ refuses it
//!   `CoincidentWedgesOverlap` alone (pass 5′'s side reading,
//!   `census::curved_overlap_sides`).
//! - **The finish gate**, handed each side's records, confirms the
//!   record of the two rims and reads their wedges as tier 3′ does: the
//!   right side finishes, the wrong side refuses `CoincidentWedgesOverlap`
//!   alone. Red if the gate's edge–edge confirm reads no sides of a
//!   curved pair, or reads a right side's as overlapping.
//! - **`∖`.** `subtract(brick, union)` refuses the union before reverting
//!   it, `Revert { CoincidentArcs }`, as it refuses two coincident lines
//!   `CoincidentEdges`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{
    Body, BooleanResult, Cell, CensusContact, ContactRecords, ValidationError, subtract,
    transform_rigid, validate_geometric, validate_pseudomanifold,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The cylinder and the annulus touching along the circle `r = 1`, the
/// annulus turned `turn` degrees about `y`, united: the body and the
/// records the union keeps.
fn pinch(turn: f64) -> (Body<f64>, ContactRecords) {
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    let cylinder = revolved_about_y(
        loop_of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        Revolution::Full,
        tol(),
    );
    let annulus = revolved_about_y(
        loop_of(&[(1.0, 1.0), (2.0, 1.0), (2.0, 2.0), (1.0, 2.0)]),
        Revolution::Full,
        tol(),
    );
    let r = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), turn.to_radians());
    let annulus = transform_rigid(&annulus, &geom_core::test_support::rigid(&r, tol())).unwrap();
    match topo::union(
        &finished("the cylinder", cylinder, tol()),
        &finished("the annulus", annulus, tol()),
        tol(),
    ) {
        Ok(BooleanResult::Body(u)) => {
            let held = u.contacts().clone();
            (u.body.into_body(), held)
        }
        other => panic!("the union: {:?}", other.map(drop)),
    }
}

/// `held` and every contact tier 3′ names unrecorded on `body` under it,
/// past the curved face pairs of two parts it cannot read yet
/// (`CensusUndecidable`); `None` where it finds anything else.
fn completed(body: &Body<f64>, held: &ContactRecords) -> Option<ContactRecords> {
    let Err(found) = validate_pseudomanifold(body, held, tol()) else {
        return Some(held.clone());
    };
    let mut pairs = Vec::new();
    for e in &found {
        if matches!(e, ValidationError::CensusUndecidable { .. }) {
            continue;
        }
        let ValidationError::UnrecordedContact { contact, .. } = e else {
            return None;
        };
        pairs.push(match *contact {
            CensusContact::EdgeEdgeOverlap { a, b } | CensusContact::EdgeEdgeCross { a, b, .. } => {
                (Cell::Edge(a), Cell::Edge(b))
            }
            CensusContact::VertexOnEdge { vertex, edge } => {
                (Cell::Vertex(vertex), Cell::Edge(edge))
            }
            CensusContact::VertexVertex { a, b } => (Cell::Vertex(a), Cell::Vertex(b)),
            _ => return None,
        });
    }
    let mut all = held.clone();
    all.extend(
        topo::test_support::records(body, pairs)
            .rows()
            .iter()
            .cloned(),
    );
    Some(all)
}

#[test]
fn a_cylinder_and_an_annulus_pinched_along_one_circle_read_their_sides() {
    let (union, held) = pinch(50.0);
    assert_eq!(
        union.solids().count(),
        2,
        "two solids touching along the circle"
    );
    assert_eq!(
        validate_geometric(&union, tol()),
        Ok(()),
        "the union: tier 3"
    );
    let records = completed(&union, &held).expect("the union: tier 3′ finds only contacts");
    let right = validate_pseudomanifold(&union, &records, tol());
    assert!(
        right.as_ref().is_err_and(|es| es
            .iter()
            .all(|e| matches!(e, ValidationError::CensusUndecidable { .. }))),
        "the right side, its records complete: {right:?}"
    );
    let gate = topo::finish(topo::Built::of(union.clone()).recording(records), tol());
    assert!(
        gate.is_ok(),
        "the right side finishes, the gate reading the circle's wedges disjoint: {:?}",
        gate.map(drop)
    );
    let host = sweep::test_support::brick::<f64>((-3.0, 3.0), (-1.0, 3.0), (-3.0, 3.0), tol());
    let (solid, _) = host.solids().next().expect("the brick's solid");
    let mut voided = host.clone();
    let evidence = topo::VoidEvidence {
        shells: union
            .shells()
            .map(|(s, _)| (s, topo::VoidContainment::Probed(topo::SolidContainment::In)))
            .collect(),
    };
    topo::insert_voids(
        &mut voided,
        &vec![solid; union.solids().count()],
        union.clone(),
        &evidence,
    )
    .expect("the void door builds the reversed pinch");
    assert_eq!(
        validate_geometric(&voided, tol()),
        Ok(()),
        "voided: tier 3 reads no tie"
    );
    let records = completed(&voided, &ContactRecords::default())
        .expect("voided: tier 3′ finds only contacts before the sides");
    let sides = validate_pseudomanifold(&voided, &records, tol());
    assert!(
        sides.as_ref().is_err_and(|es| !es.is_empty()
            && es
                .iter()
                .all(|e| matches!(e, ValidationError::CoincidentWedgesOverlap { .. }))),
        "voided: tier 3′ {sides:?}"
    );
    let gate =
        topo::finish(topo::Built::of(voided).recording(records), tol()).map(|done| done.bar());
    assert!(
        gate.as_ref().is_err_and(|refusal| matches!(
            refusal.as_slice(),
            [ValidationError::CoincidentWedgesOverlap { .. }]
        )),
        "voided: the gate confirms the circle's record and refuses its wedges: {gate:?}"
    );
    let cut = subtract(
        &finished("the brick", host, tol()),
        &finished("the pinch", union, tol()),
        tol(),
    );
    assert!(
        matches!(
            cut,
            Err(topo::BooleanError::Revert {
                source: topo::RevertError::CoincidentArcs { .. },
                ..
            })
        ),
        "∖ {:?}",
        cut.map(drop)
    );
}
