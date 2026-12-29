//! **What one engine's rows read of the other**: a body that the Boolean
//! builds, for the split's, and the split's refusals in words, for the
//! Boolean's. An engine names no door of the other
//! (`crates/topo/README.md`, `[topo.homes]`), tests included.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::recourse::Reading;
use geom_core::Tol;

use crate::body::Body;
use crate::entity::{EdgeKey, VertexKey};
use crate::splitting::SplitReduceError;

/// Two bricks united along the line `(1, 1, z)`, as one solid, and the
/// record of their pinch.
pub(crate) fn pinched_bricks(tol: Tol) -> (Body<f64>, crate::ContactRecords) {
    let brick = |x, y| {
        crate::test_support::finished(
            "a brick",
            crate::test_support_fixtures::brick::<f64>(x, y, (0.0, 1.0), tol),
            tol,
        )
    };
    let crate::BooleanResult::Body(pinch) = crate::union(
        &brick((0.0, 1.0), (0.0, 1.0)),
        &brick((1.0, 2.0), (1.0, 2.0)),
        tol,
    )
    .unwrap() else {
        panic!("the pinch is empty");
    };
    let records = crate::FinishedBody::records(&pinch.body).clone();
    assert!(!records.is_empty(), "the pinch holds its record");
    let mut operand = Body::clone(&pinch.body);
    operand.merge_all_solids().unwrap();
    (operand, records)
}

/// The split's words for a crossing that it could not insert on `edge`.
pub(crate) fn split_insertion_words(edge: EdgeKey, source: crate::EulerOpError) -> String {
    SplitReduceError::CrossingInsertion {
        edge,
        endpoints: (VertexKey::default(), VertexKey::default()),
        source: Box::new(source),
    }
    .render(Reading::Build)
}

/// The split's words for a stretch of an edge that it could not read.
pub(crate) fn split_crossing_words(fault: geom_brep::curve_face::CrossWhy) -> String {
    SplitReduceError::CrossingEscalated {
        edge: EdgeKey::default(),
        fault,
    }
    .render(Reading::Build)
}

/// The split's words for a join that failed.
pub(crate) fn split_join_words(source: crate::JoinError) -> String {
    crate::SplitError::Join(source).render(Reading::Build)
}
