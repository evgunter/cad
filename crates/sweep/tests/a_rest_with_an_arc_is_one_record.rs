//! Two opposed faces at rest whose outlines hold arcs are found as one
//! pair, though the region walk reads no arc: a point certified inside both
//! proves the area they share.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::arc_seats::{Outline, SEATS, at_height, bars, prism};
use crate::common::operands::{slab as plate, three_arc_cylinder};
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, sketch_at};
use topo::Assembled;

fn tol() -> Tol {
    Tol::witness()
}

/// The face pairs that `done` reports at rest and leaves unrecorded, having
/// checked that it records nothing and calls no such pair undecided.
fn reported(done: &topo::Censused<f64>) -> usize {
    assert_eq!(done.body.records().rows().len(), 0);
    assert_eq!(done.body.bar(), topo::Bar::Tier3);
    let pairs: Vec<_> = (done.findings.iter())
        .filter_map(|e| match e {
            topo::ValidationError::UnrecordedContact {
                contact: topo::CensusContact::ConformalPatch { finding },
                ..
            } => Some((finding.pair.a, finding.pair.b)),
            _ => None,
        })
        .collect();
    for &(x, y) in &pairs {
        assert!(
            !(done.findings.iter()).any(|e| matches!(
                e,
                topo::ValidationError::CensusUndecidable {
                    a: topo::EntityId::Face(a),
                    b: topo::EntityId::Face(b),
                    ..
                } if (*a, *b) == (x, y) || (*a, *b) == (y, x)
            )),
            "a decided rest is not undecided too: {:?}",
            done.findings
        );
    }
    pairs.len()
}

/// The seat is reported and not recorded: a record between two solids waits
/// on the walls about the seat, which no reading clears.
#[test]
fn two_bodies_at_rest_over_an_arc_are_one_pair() {
    for (what, a, b) in SEATS {
        assert_eq!(reported(&bars(a, b)), 1, "{what}");
    }
}

/// A `⊔` of a round boss and the plate it stands on reports the pair of
/// faces.
#[test]
fn a_join_of_a_round_boss_and_its_plate_reports_the_pair_of_faces() {
    let boss = three_arc_cylinder(Point2::new(2.0, 2.0), 0.5, 1.0, 0.6, 0.0);
    let mut body = plate();
    topo::graft_disjoint(&mut body, &boss).unwrap();
    let done = topo::finish_assembled(Assembled::of_solids(body), tol()).unwrap();
    assert_eq!(reported(&done), 1);
}

/// A recorded pair whose area does not read is refused with the region
/// door's own refusal, and not as stale: not certified is not apart. The
/// boss overhangs the plate's edge but for a lens too shallow to hold a
/// point clear of both outlines.
#[test]
fn a_recorded_pair_that_stays_unread_is_not_called_stale() {
    let square: Outline = &[
        (0.0, 0.0, 0.0),
        (4.0, 0.0, 0.0),
        (4.0, 4.0, 0.0),
        (0.0, 4.0, 0.0),
    ];
    let mut body = prism(square, 0.0, 1.0);
    let (x, r) = (4.0 + 0.5 - 5e-9, 0.5);
    let round = bulge_loop(vec![
        (Point2::new(x, 2.0 - r), 1.0),
        (Point2::new(x, 2.0 + r), 1.0),
    ]);
    let boss = extruded(sketch_at(1.0), vec![round], 1.0, tol());
    topo::graft_disjoint(&mut body, &boss).unwrap();
    let seat = at_height(&body, 1.0);
    let [x, y] = seat[..] else {
        panic!("two faces at the seat: {seat:?}")
    };
    let mut records = topo::ContactRecords::default();
    records.extend([topo::Cited::new(
        topo::Contact::new(&body, topo::Cell::Face(x), topo::Cell::Face(y)).unwrap(),
        topo::Cites::decided(0),
    )]);
    let refused = topo::validate_pseudomanifold(&body, &records, tol()).unwrap_err();
    assert!(
        refused.iter().any(|e| matches!(
            e,
            topo::ValidationError::CensusUnsupported {
                subject: topo::CensusSubject::FacePair(a, b),
                cause: topo::CensusUnsupportedCause::ChartRegion(
                    topo::ChartRegionError::NonPlanarTrim { .. }
                ),
            } if [*a, *b] == [x, y] || [*a, *b] == [y, x]
        )),
        "{refused:?}"
    );
    assert!(
        !(refused.iter())
            .any(|e| matches!(e, topo::ValidationError::StaleContactDeclaration { .. })),
        "{refused:?}"
    );
}
