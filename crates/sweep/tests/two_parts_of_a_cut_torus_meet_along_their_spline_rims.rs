//! **Two parts of a torus cut by a plane, assembled again**
//! ([`topo::finish_assembled`]). The cut's rims are splines between a torus
//! wall and a plane, and the parts rest on each other over the cut's two
//! discs. Each rim's two wedges of material are read about the direction that
//! its faces give (`topo`'s `curved_edge_at`), and no overlap is found there.
//! The overlap that such a reading must find is `topo`'s
//! `two_solids_that_meet_along_a_spline_edge_are_read_there`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::germ_plane_torus_frame::{donut, half_space};
use geom_core::{Point3, Tol, Vec3};
use topo::{AtRestBody, BooleanResult, CensusContact, EntityId, ValidationError};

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

/// The two parts are found to rest on each other over the cut's two discs, and
/// to do nothing else.
///
/// The census leaves three kinds of pair open here, and they are passed over:
/// a face of each part with one of them curved, the two parts, and two corners
/// on a rim
/// (`work/atrest/two-corners-on-a-spline-rim-of-two-resting-faces-are-left-open.md`).
#[test]
fn the_two_parts_rest_along_their_spline_rims() {
    let mut joined = topo::Assembled::<f64>::new();
    for arrival in &parts() {
        joined.graft_finished(arrival, None, tol()).unwrap();
    }
    let read = topo::finish_assembled(joined, tol()).expect("tier 3");
    let curved = |f| {
        let surface = read.body.face(f).unwrap().surface();
        !matches!(surface, Ok(geom::Surface::Plane { .. }))
    };
    let part = |f| read.body.solid_of_face(f).unwrap();
    let left_open = |f: &ValidationError| {
        let ValidationError::CensusUndecidable { a, b, reason, .. } = *f else {
            return false;
        };
        reason == topo::Undecidable::MayOverlap
            && match (a, b) {
                (EntityId::Face(a), EntityId::Face(b)) => {
                    part(a) != part(b) && (curved(a) || curved(b))
                }
                (EntityId::Solid(a), EntityId::Solid(b)) => a != b,
                (EntityId::Vertex(..), EntityId::Vertex(..)) => true,
                _ => false,
            }
    };
    let (rests, rest): (Vec<_>, Vec<_>) =
        read.findings
            .iter()
            .filter(|f| !left_open(f))
            .partition(|f| {
                matches!(
                    f,
                    ValidationError::UnrecordedContact {
                        contact: CensusContact::ConformalPatch { .. },
                        ..
                    }
                )
            });
    assert!(rest.is_empty(), "{rest:#?}");
    assert_eq!(rests.len(), 2, "{rests:#?}");
}
