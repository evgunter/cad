//! **Two parts of a torus cut by a plane, assembled again**
//! ([`topo::finish_assembled`], [`topo::validate_pseudomanifold`]). The cut's
//! rims are splines between a torus wall and a plane, and the parts mate
//! along them. Each rim's two wedges of material are read about the
//! direction its faces give (`topo`'s `curved_edge_at`), and the two parts
//! rest there. The overlap that such a reading must find is
//! `topo`'s `two_solids_that_meet_along_a_spline_edge_are_read_there`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::germ_plane_torus_frame::{donut, half_space};
use geom::Curve3;
use geom_core::{Point3, Tol, Vec3};
use topo::{
    AtRestBody, BooleanResult, Cell, CensusContact, ValidationError, validate_pseudomanifold,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The donut's part on each side of a plane tilted off its axis.
fn parts() -> [AtRestBody<f64>; 2] {
    let (t, p) = (
        donut(),
        half_space(Point3::new(0.0, 0.1, 0.0), Vec3::new(1.0, 0.3, 0.2)),
    );
    [
        topo::intersect(&t, &p, tol()),
        topo::subtract(&t, &p, tol()),
    ]
    .map(|cut| match cut.expect("the plane cuts the donut") {
        BooleanResult::Body(part) => part.body,
        BooleanResult::Empty => panic!("a part on each side"),
    })
}

/// The spline edges of `body`.
fn splines(body: &topo::Body<f64>) -> usize {
    let on_spline = |e: topo::EdgeKey| {
        let edge = body.edge(e).unwrap().certified().unwrap();
        matches!(edge.carrier(), Curve3::Nurbs(_) | Curve3::Periodic(_))
    };
    body.edges().filter(|&(e, _)| on_spline(e)).count()
}

/// The two parts are found to do nothing but touch: the census names their
/// two mating flat faces, and with those stated it names nothing more, their
/// rims read under them, past the curved face pairs of two parts that it
/// cannot read yet (`CensusUndecidable`). Red where a spline rim's sides are
/// left undecided, or read inside out.
#[test]
fn the_two_parts_rest_along_their_spline_rims() {
    let parts = parts();
    assert_eq!(parts.each_ref().map(|p| splines(p)), [4, 4], "four rims");
    let mut joined = topo::Assembled::<f64>::new();
    for part in &parts {
        joined.graft_finished(part, None, tol()).unwrap();
    }
    let read = topo::finish_assembled(joined, tol()).expect("tier 3");
    let past_curved = |found: Vec<ValidationError>| -> Vec<ValidationError> {
        let unread = |f: &ValidationError| matches!(f, ValidationError::CensusUndecidable { .. });
        found.into_iter().filter(|f| !unread(f)).collect()
    };
    let mating: Vec<_> = past_curved(read.findings)
        .into_iter()
        .map(|found| match found {
            ValidationError::UnrecordedContact {
                contact: CensusContact::ConformalPatch { finding },
                ..
            } => (Cell::Face(finding.pair.a), Cell::Face(finding.pair.b)),
            other => panic!("the parts only mate: {other:?}"),
        })
        .collect();
    assert_eq!(mating.len(), 2, "the cut's two flat faces");
    let stated = topo::test_support::records(&read.body, mating);
    let again = validate_pseudomanifold(&read.body, &stated, tol());
    let named = past_curved(again.err().unwrap_or_default());
    assert!(named.is_empty(), "{named:?}");
}
