//! **Two faces whose shared area the chart cannot read refuse, and are
//! never read apart.** A rod's wall with no seam has two loops, each
//! running round the axis, so neither closes in the unrolled chart. Where
//! its rims are stepped (a corner cut from each end), the chart points of
//! one loop, joined end to start, make a polygon of no region that still
//! has an area. A block with a matching hollow pressed on the wall shares
//! an area with it, and the door refuses the pair by the loop.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Band, Point2, Tol};
use sweep::test_support::{brick, finished};
use topo::test_support::seamless_drum;
use topo::validate::CensusUnsupportedCause;
use topo::{
    AtRestBody, Body, BooleanResult, Built, CarrierPremise, Cell, ChartOverlap, ChartRegionError,
    Cited, Cites, Contact, ContactRecords, FaceKey, ValidationError, glued_pair_overlap, subtract,
};

use crate::common::cavity::rod;

type Span = (f64, f64);

fn tol() -> Tol {
    Tol::witness()
}

fn block(x: Span, y: Span, z: Span) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match subtract(a, b, tol()) {
        Ok(BooleanResult::Body(cut)) => cut.body,
        other => panic!("the cut leaves a body: {other:?}"),
    }
}

/// `rod` (radius 1, height 1) with the corner over the quadrant `x < 0`,
/// `y > 0` cut from its top 0.3, and that quadrant or, where `apart`, the
/// one of `x > 0`, `y > 0` from its bottom 0.3.
fn stepped(rod: &AtRestBody<f64>, apart: bool) -> AtRestBody<f64> {
    let (left, right) = ((-2.0, 0.0), (0.0, 2.0));
    let low = if apart { right } else { left };
    let topped = less(rod, &block(left, (0.0, 2.0), (0.7, 3.0)));
    less(&topped, &block(low, (0.0, 2.0), (-3.0, 0.3)))
}

fn drum() -> AtRestBody<f64> {
    finished("a drum", seamless_drum::<f64>(1.0, 1.0, tol()), tol())
}

/// The block against the wall about `−y`, over `z ∈ [0.45, 0.55]`, clear
/// of every cut corner.
fn pad() -> AtRestBody<f64> {
    less(&block((-0.2, 0.2), (-2.0, -0.5), (0.45, 0.55)), &drum())
}

fn walls(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(face, _)| face)
        .filter(|&face| matches!(body.face_surface(face), Ok(Surface::Cylinder { .. })))
        .collect()
}

/// The pad's wall against each wall of `rod`.
fn overlaps(rod: &AtRestBody<f64>) -> Vec<Result<ChartOverlap, ChartRegionError>> {
    let (pad, band) = (pad(), Band::linear(tol()).unwrap());
    let [hollow] = walls(&pad)[..] else {
        panic!("the pad has one hollow");
    };
    walls(rod)
        .into_iter()
        .map(|wall| {
            glued_pair_overlap(
                rod,
                wall,
                &pad,
                hollow,
                CarrierPremise::Decided(topo::Facing::Opposite),
                band,
            )
        })
        .collect()
}

/// Red if a loop that winds is read as the polygon of its chart points:
/// the two stepped pairs then say `Empty`, `TouchingBoundary` or
/// `SeamBranch`, by where the steps stand.
#[test]
fn a_pair_on_a_stepped_wall_with_no_seam_refuses_by_its_loop() {
    // The control: the same rod with its wall in two seamed halves shares
    // an area with the pad, so the contact is there.
    let halves = finished("a rod", rod(Point2::new(0.0, 0.0), 1.0, 0.0, 1.0), tol());
    for apart in [false, true] {
        let read = overlaps(&stepped(&halves, apart));
        assert!(
            read.contains(&Ok(ChartOverlap::PositiveArea)),
            "two halves, steps apart {apart}: {read:?}"
        );
        let read = overlaps(&stepped(&drum(), apart));
        assert!(
            matches!(read[..], [Err(ChartRegionError::LoopWinds { .. })]),
            "no seam, steps apart {apart}: {read:?}"
        );
    }
}

/// Red if the finish calls a record of that contact stale, which says the
/// two faces do not touch.
#[test]
fn a_true_record_on_that_wall_is_unread_and_not_stale() {
    let mut both: Body<f64> = (*stepped(&drum(), false)).clone();
    topo::graft_disjoint(&mut both, &pad()).unwrap();
    let [wall, hollow] = walls(&both)[..] else {
        panic!("the rod's wall and the pad's hollow");
    };
    let contact = Contact::new(&both, Cell::Face(wall), Cell::Face(hollow)).unwrap();
    let record = ContactRecords::from_iter(vec![Cited::new(contact, Cites::decided(0))]);
    let findings = topo::finish(Built::of(both).recording(record), tol()).unwrap_err();
    assert!(
        matches!(
            findings[..],
            [ValidationError::CensusUnsupported {
                cause: CensusUnsupportedCause::ChartRegion(ChartRegionError::LoopWinds { .. }),
                ..
            }]
        ),
        "{findings:?}"
    );
}
