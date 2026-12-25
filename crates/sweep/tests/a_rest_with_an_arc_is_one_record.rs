//! Two opposed faces at rest whose outlines hold arcs are found as one
//! pair, though the region walk reads no arc: a point certified inside both
//! proves the area they share.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::operands::{slab as plate, three_arc_cylinder};
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, sketch_at};
use topo::{Assembled, Body};

fn tol() -> Tol {
    Tol::witness()
}

/// An outline's corners, each with the bulge of the side leaving it.
type Outline = &'static [(f64, f64, f64)];

fn prism(outline: Outline, z0: f64) -> Body<f64> {
    let corners = outline
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
        .collect();
    extruded(sketch_at(z0), vec![bulge_loop(corners)], 1.0, tol())
}

/// Two bars at rest across each other, by outline.
const SEATS: [(&str, Outline, Outline); 3] = [
    (
        "far ends round, flush sides",
        &[
            (0.0, 0.0, 0.0),
            (10.0, 0.0, 1.0),
            (10.0, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
        &[
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (1.0, 9.0, 1.0),
            (0.0, 9.0, 0.0),
        ],
    ),
    (
        "near ends round, crossing",
        &[
            (0.0, 0.0, 0.0),
            (10.0, 0.0, 0.0),
            (10.0, 1.0, 0.0),
            (0.0, 1.0, 1.0),
        ],
        &[
            (0.0, 0.0, 1.0),
            (1.0, 0.0, 0.0),
            (1.0, 9.0, 0.0),
            (0.0, 9.0, 0.0),
        ],
    ),
    (
        "one round corner on a flush side",
        &[
            (0.0, 0.0, 0.0),
            (10.0, 0.0, 0.0),
            (10.0, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
        &[
            (0.5, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (1.0, 9.0, 0.0),
            (0.0, 9.0, 0.0),
            (0.0, 0.5, core::f64::consts::SQRT_2 - 1.0),
        ],
    ),
];

/// `done` reports nothing, and records the pair of faces at its seat alone.
fn records_its_seat(what: &str, done: &topo::Censused<f64>) {
    assert_eq!(done.findings, vec![], "{what}");
    assert_eq!(done.body.bar(), topo::Bar::Tier3Prime, "{what}");
    let [x, y] = at_the_seat(&done.body)[..] else {
        panic!("{what}: two faces at the seat")
    };
    let (x, y) = (topo::Cell::Face(x), topo::Cell::Face(y));
    let held: Vec<_> = (done.body.records().rows().iter())
        .map(|row| row.cells())
        .collect();
    assert!(
        matches!(held[..], [cells] if cells == [x, y] || cells == [y, x]),
        "{what}: {held:?}"
    );
}

/// Two bars that rest across each other hold the pair of faces. Where a round
/// wall of one comes to a side of the other, at a point of its rim, the seat
/// is still the one contact found, and nothing is recorded: no reading clears
/// that wall and that side.
#[test]
fn two_bodies_at_rest_over_an_arc_hold_one_pair() {
    for (what, a, b) in SEATS {
        let mut tool = prism(a, 0.0);
        topo::graft_disjoint_all_keyed(&mut tool, &prism(b, 1.0)).unwrap();
        let done = topo::finish_assembled(Assembled::of_solids(tool), tol()).unwrap();
        // The one with no arc beside where two sides meet.
        if what == "far ends round, flush sides" {
            records_its_seat(what, &done);
            continue;
        }
        assert_eq!(done.body.records().rows().len(), 0, "{what}");
        let seats = (done.findings.iter())
            .filter(|e| matches!(e, topo::ValidationError::UnrecordedContact { .. }))
            .count();
        assert_eq!(seats, 1, "{what}: {:?}", done.findings);
    }
}

/// A `⊔` of a round boss and the plate it stands on records the pair of
/// faces.
#[test]
fn a_join_of_a_round_boss_and_its_plate_records_the_pair_of_faces() {
    let boss = three_arc_cylinder(Point2::new(2.0, 2.0), 0.5, 1.0, 0.6, 0.0);
    let mut body = plate();
    topo::graft_disjoint(&mut body, &boss).unwrap();
    let done = topo::finish_assembled(Assembled::of_solids(body), tol()).unwrap();
    records_its_seat("a round boss", &done);
    // The two solids whole, and nothing of either in the other.
    assert_eq!(done.body.solids().count(), 2);
    let volume = topo::test_support::pinned_volume("the join", &done.body, tol()).volume;
    let want = 16.0 + core::f64::consts::PI * 0.25 * 0.6;
    assert!(
        (volume - want).abs() < 1e-9 * want,
        "{volume} against {want}"
    );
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
    let mut body = prism(square, 0.0);
    let (x, r) = (4.0 + 0.5 - 5.0 * tol().get().eps, 0.5);
    let round = bulge_loop(vec![
        (Point2::new(x, 2.0 - r), 1.0),
        (Point2::new(x, 2.0 + r), 1.0),
    ]);
    let boss = extruded(sketch_at(1.0), vec![round], 1.0, tol());
    topo::graft_disjoint(&mut body, &boss).unwrap();
    let seat = at_the_seat(&body);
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

/// The faces of `body` in the plane `z = 1`.
fn at_the_seat(body: &Body<f64>) -> Vec<topo::FaceKey> {
    body.faces()
        .filter(|&(f, _)| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                (frame.origin().z - 1.0).abs() < 1e-9 && frame.axis().z.abs() > 0.5
            }
            _ => false,
        })
        .map(|(f, _)| f)
        .collect()
}

/// **A body at rest is clean once its seat's faces are on record**, the one
/// contact that the census names: every wall stands on the seat and nowhere
/// else. The last seat has its arcs in the outline it stands on, and
/// straight walls.
#[test]
fn a_seat_with_an_arc_is_clean_with_its_pair_on_record() {
    const QUARTER: f64 = core::f64::consts::SQRT_2 - 1.0;
    const PLATE: Outline = &[
        (0.0, 0.0, 0.0),
        (9.0, 0.0, 0.0),
        (9.0, 9.0, 0.0),
        (0.0, 9.0, 0.0),
    ];
    let seats: [(&str, Outline, Outline); 5] = [
        (
            "a round post",
            PLATE,
            &[(3.0, 4.0, QUARTER), (4.0, 3.0, QUARTER), (5.0, 4.0, 1.0)],
        ),
        (
            "a D-shaped foot",
            PLATE,
            &[(3.0, 3.0, 0.0), (5.0, 3.0, 1.0)],
        ),
        (
            "a block with rounded corners",
            PLATE,
            &[
                (3.0, 2.0, 0.0),
                (5.0, 2.0, QUARTER),
                (6.0, 3.0, 0.0),
                (6.0, 5.0, QUARTER),
                (5.0, 6.0, 0.0),
                (3.0, 6.0, QUARTER),
                (2.0, 5.0, 0.0),
                (2.0, 3.0, QUARTER),
            ],
        ),
        (
            "a slot's ends",
            PLATE,
            &[
                (3.0, 3.0, 0.0),
                (6.0, 3.0, 1.0),
                (6.0, 5.0, 0.0),
                (3.0, 5.0, 1.0),
            ],
        ),
        (
            "a square block on a plate with a round corner",
            &[
                (0.0, 0.0, 0.0),
                (8.0, 0.0, QUARTER),
                (9.0, 1.0, 0.0),
                (9.0, 9.0, 0.0),
                (0.0, 9.0, 0.0),
            ],
            &[
                (3.0, 3.0, 0.0),
                (5.0, 3.0, 0.0),
                (5.0, 5.0, 0.0),
                (3.0, 5.0, 0.0),
            ],
        ),
    ];
    for (what, below, above) in seats {
        let mut body = prism(below, 0.0);
        topo::graft_disjoint(&mut body, &prism(above, 1.0)).unwrap();
        let validate =
            |records: &topo::ContactRecords| topo::validate_pseudomanifold(&body, records, tol());
        let left = validate(&topo::ContactRecords::default()).unwrap_err();
        let [x, y] = at_the_seat(&body)[..] else {
            panic!("{what}: two faces at the seat")
        };
        let (x, y) = (topo::Cell::Face(x), topo::Cell::Face(y));
        let named: Vec<_> = (left.iter().map(topo::census_contact_row))
            .map(|row| row.map(|r| r.cells))
            .collect();
        assert!(
            matches!(named[..], [Some(cells)] if cells == [x, y] || cells == [y, x]),
            "{what}: the seat is the one finding: {left:?}"
        );
        let mut records = topo::ContactRecords::default();
        records.extend([topo::Cited::new(
            topo::Contact::new(&body, x, y).unwrap(),
            topo::Cites::decided(0),
        )]);
        assert_eq!(validate(&records), Ok(()), "{what}");
    }
}
