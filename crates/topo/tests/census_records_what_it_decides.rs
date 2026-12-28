//! **The census records what it decides** (`topo::record_at_rest`;
//! D1 (ii), (iii); D10): a touch between two groups of a body at rest
//! is a row of the census's own Zero and a record citing it, which the
//! census's next pass confirms, whether or not the two groups also
//! overlap elsewhere; a touch inside one group stays a finding, and so
//! does interpenetration.
//!
//! The subject is the straddle seat (`common::straddle_seat`): a post
//! whose cap overhangs the edge of a shelf it rests under, two solids
//! meeting in vertex-on-face, edge-in-face and edge-crossing events.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_core::Tol;
use std::collections::BTreeMap;
use topo::{Backing, Body, Cited, Cites, Contact, ContactRecords, SolidKey, ValidationError};

/// The scalars a row runs at.
trait Scalar: geom_core::CertifiedBounds + topo::CertifiedPolicy {}
impl<T: geom_core::CertifiedBounds + topo::CertifiedPolicy> Scalar for T {}

/// The linear band at the witness tolerance, which [`census`] decides with.
fn witness_band() -> geom_core::Band {
    geom_core::Band::linear(Tol::witness()).expect("the witness band")
}

fn census<T: Scalar>(body: &Body<T>) -> impl FnMut(&ContactRecords) -> Vec<ValidationError> + '_ {
    |records| {
        topo::validate_pseudomanifold(body, records, Tol::witness())
            .err()
            .unwrap_or_default()
    }
}

/// Each solid its own group.
fn by_solid<T: Scalar>(body: &Body<T>) -> BTreeMap<SolidKey, u32> {
    body.solids().map(|(s, _)| s).zip(0..).collect()
}

/// **Two groups**: every touch the bare census finds between the post
/// and the shelf is recorded, each record citing its own row, numbered
/// from 0, each row the census's Zero at
/// rest, and the records confirm. Red if a touch is left a finding, a
/// record cites no row of its own, or a record refuses on the census's
/// next pass.
#[test]
fn a_touch_between_two_groups_is_a_row_and_a_record_citing_it() {
    let seat = common::straddle_seat(Tol::witness());
    let groups = by_solid(&seat.body);
    let bare = census(&seat.body)(&ContactRecords::default());
    assert!(
        !bare.is_empty(),
        "the premise: the bare seat's touches are findings"
    );
    let recorded = topo::record_at_rest(
        &seat.body,
        &ContactRecords::default(),
        census(&seat.body),
        &|s| groups.get(&s).copied(),
        witness_band(),
    );
    assert!(recorded.findings.is_empty(), "{:?}", recorded.findings);
    assert!(!recorded.rows.is_empty());
    assert!(
        recorded
            .rows
            .iter()
            .all(|r| r.site == topo::DecisionSite::CensusAtRest),
        "{:?}",
        recorded.rows
    );
    // Each record cites exactly the rows that decided its own pair, and
    // each row's margin is the Zero the census decided for that touch.
    for record in recorded.records.rows() {
        let cells = record.cells();
        for backing in record.cites.iter() {
            let topo::Backing::Decided(k) = backing else {
                panic!("a minted record cites a row: {backing:?}");
            };
            let row = &recorded.rows[k as usize];
            let mut row_cells = row.cells;
            row_cells.sort();
            assert_eq!(row_cells, cells, "record {cells:?} cites row {k}");
        }
    }
    let bare_rows: Vec<topo::OwnRow> = bare.iter().filter_map(topo::census_contact_row).collect();
    for row in &recorded.rows {
        assert!(
            bare_rows.contains(row),
            "each row is the bare census's own reading of its touch: {row:?}"
        );
    }
    assert_eq!(
        topo::validate_pseudomanifold(&seat.body, &recorded.records, Tol::witness()),
        Ok(()),
        "the records confirm"
    );
}

/// **One group**: the same seat with both solids in one group records
/// nothing, and the census's findings come back as it found them — the
/// op's finished-body gate. Red if a touch inside one group is
/// recorded.
#[test]
fn a_touch_inside_one_group_stays_a_finding() {
    let seat = common::straddle_seat(Tol::witness());
    let bare = census(&seat.body)(&ContactRecords::default());
    let recorded = topo::record_at_rest(
        &seat.body,
        &ContactRecords::default(),
        census(&seat.body),
        &|_| Some(0),
        witness_band(),
    );
    assert!(recorded.rows.is_empty() && recorded.records.is_empty());
    assert_eq!(recorded.findings, bare);
}

/// Two blocks one unit wide, grafted as two solids of one body.
fn two_blocks(
    (ax, ay, az): ((f64, f64), (f64, f64), (f64, f64)),
    (bx, by, bz): ((f64, f64), (f64, f64), (f64, f64)),
) -> Body<f64> {
    let block = |(x0, x1): (f64, f64), (y0, y1): (f64, f64), (z0, z1): (f64, f64)| {
        common::prism_z::<f64>(
            &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
            z0,
            z1,
            Tol::witness(),
        )
        .body
    };
    let mut body = block(ax, ay, az);
    topo::graft_disjoint_all_keyed(&mut body, &block(bx, by, bz)).unwrap();
    body
}

/// **An overlap with flush sides records nothing.** Two blocks of two
/// groups overlapping by half their height, their side faces flush:
/// no edge pierces a face, and the census reads the overlap off the
/// flush sides, which share interior facing the same way
/// (`SameSideInterference`). Recording those touches would erase that
/// evidence and certify the pair with its volume counted twice, so the
/// pair has nothing recorded, its findings stay, and the census runs
/// once. Red if the overlapping pair records a touch or comes back
/// clean, or if finding it runs the census again over the same records.
#[test]
fn an_overlap_with_flush_sides_records_nothing_and_stays_loud() {
    let body = two_blocks(
        ((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
        ((0.0, 1.0), (0.0, 1.0), (0.5, 1.5)),
    );
    let groups = by_solid(&body);
    let mut runs = 0;
    let mut bare = census(&body);
    let recorded = topo::record_at_rest(
        &body,
        &ContactRecords::default(),
        |records| {
            runs += 1;
            bare(records)
        },
        &|s| groups.get(&s).copied(),
        witness_band(),
    );
    assert_eq!(runs, 1, "nothing is recorded, so nothing is read again");
    assert!(
        recorded.records.is_empty() && recorded.rows.is_empty(),
        "{:?}",
        recorded.records
    );
    assert!(
        recorded
            .findings
            .iter()
            .any(|e| matches!(e, ValidationError::SameSideInterference { .. })),
        "{:?}",
        recorded.findings
    );
}

/// **Stacked blocks certify.** The same two blocks one on the other,
/// meeting over the face between them and nowhere inside: every touch
/// is recorded, and the records confirm.
#[test]
fn stacked_blocks_certify_with_their_touches_recorded() {
    let body = two_blocks(
        ((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
        ((0.0, 1.0), (0.0, 1.0), (1.0, 2.0)),
    );
    let groups = by_solid(&body);
    let recorded = topo::record_at_rest(
        &body,
        &ContactRecords::default(),
        census(&body),
        &|s| groups.get(&s).copied(),
        witness_band(),
    );
    assert!(recorded.findings.is_empty(), "{:?}", recorded.findings);
    assert!(!recorded.records.is_empty());
}

/// **The census runs again exactly where a pass recorded a touch or
/// dropped one.** Three stacked blocks touch in two pairs, and the
/// census is scripted, a pass at a time, from the touches it finds there,
/// since what a record exposes on a later pass is the script's subject.
///
/// - *A recorded pair a later pass cannot clear* drops its record, so the
///   census reads the bare body again.
/// - *One pass that drops a record and mints another* leaves as many
///   records, of another touch, so the census reads those too. Red where
///   the pass is judged by the number of its records.
/// - *An overlap found beside a rest* is said though the next pass, which
///   reads the rest's record, finds nothing. Red where a record silences an
///   overlap.
#[test]
fn the_census_runs_again_exactly_where_a_pass_records_or_drops() {
    let mut body = two_blocks(
        ((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
        ((0.0, 1.0), (0.0, 1.0), (1.0, 2.0)),
    );
    let top = common::prism_z::<f64>(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        2.0,
        3.0,
        Tol::witness(),
    );
    topo::graft_disjoint_all_keyed(&mut body, &top.body).unwrap();
    let solids: Vec<SolidKey> = body.solids().map(|(s, _)| s).collect();
    let [a, b, c] = solids[..] else {
        panic!("three blocks: {solids:?}");
    };
    let groups = by_solid(&body);
    let bare = census(&body)(&ContactRecords::default());
    // The bare census's first touch between two solids.
    let touch = |x: SolidKey, y: SolidKey| -> ValidationError {
        bare.iter()
            .find(|f| {
                topo::census_contact_row(f).is_some_and(|row| {
                    let of = row.cells.map(|cell| topo::census_cell_solid(&body, cell));
                    of == [Some(x), Some(y)] || of == [Some(y), Some(x)]
                })
            })
            .cloned()
            .expect("the two blocks touch")
    };
    let unclear = ValidationError::CensusUndecidable {
        a: topo::EntityId::Solid(a),
        b: topo::EntityId::Solid(b),
        what: "scripted",
        fault: None,
        reason: topo::Undecidable::MayOverlap,
    };
    // `script`'s findings pass by pass, with the records each pass read.
    let run = |script: Vec<Vec<ValidationError>>| {
        let mut script = script.into_iter();
        let mut read = Vec::new();
        let recorded = topo::record_at_rest(
            &body,
            &ContactRecords::default(),
            |records| {
                read.push(records.clone());
                script.next().expect("a pass the script does not hold")
            },
            &|s| groups.get(&s).copied(),
            witness_band(),
        );
        assert!(script.next().is_none(), "every pass of the script ran");
        (recorded, read)
    };

    let last = vec![touch(a, b), unclear.clone()];
    let (recorded, read) = run(vec![vec![touch(a, b)], vec![unclear.clone()], last.clone()]);
    let counts: Vec<usize> = read.iter().map(|r| r.rows().len()).collect();
    assert_eq!(counts, [0, 1, 0], "the uncleared pair's record is dropped");
    assert!(recorded.records.is_empty() && recorded.rows.is_empty());
    assert_eq!(recorded.findings, last, "the bare body's findings");

    let (recorded, read) = run(vec![
        vec![touch(a, b)],
        vec![unclear.clone(), touch(b, c)],
        vec![unclear.clone()],
    ]);
    let counts: Vec<usize> = read.iter().map(|r| r.rows().len()).collect();
    assert_eq!(counts, [0, 1, 1], "one dropped and one minted");
    assert_ne!(read[1], read[2], "the third pass reads the other touch");
    assert_eq!(recorded.records, read[2]);
    assert_eq!(
        recorded.rows,
        [topo::census_contact_row(&touch(b, c)).expect("a touch is a row")]
    );
    assert_eq!(recorded.findings, [unclear]);

    let overlap = ValidationError::InstanceInterference {
        outer: a,
        inner: b,
        witness: body.vertices().next().expect("a block has a vertex").0,
    };
    let (recorded, read) = run(vec![vec![touch(a, b), overlap.clone()], vec![]]);
    assert_eq!(recorded.records, read[1]);
    assert_eq!(recorded.rows.len(), 1, "the rest beside the overlap");
    assert_eq!(recorded.findings, [overlap]);
}

/// The loop over two stacked blocks whose census finds one touch on
/// every pass, whatever it reads: what it returns, the touch, and how
/// many passes ran. The caller's records name the touch, citing `cites`.
fn a_touch_found_on_every_pass(
    cites: Option<Cites>,
) -> (topo::RecordedAtRest, ValidationError, usize) {
    let body = two_blocks(
        ((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)),
        ((0.0, 1.0), (0.0, 1.0), (1.0, 2.0)),
    );
    let groups = by_solid(&body);
    let touch = census(&body)(&ContactRecords::default())
        .into_iter()
        .find(|f| topo::census_contact_row(f).is_some())
        .expect("the blocks touch");
    let [x, y] = topo::census_contact_row(&touch).unwrap().cells;
    let contact = Contact::new(&body, x, y).unwrap();
    let contacts: ContactRecords = cites
        .into_iter()
        .map(|cites| Cited::new(contact, cites))
        .collect();
    let mut passes = 0;
    let recorded = topo::record_at_rest(
        &body,
        &contacts,
        |_| {
            passes += 1;
            vec![touch.clone()]
        },
        &|s| groups.get(&s).copied(),
        witness_band(),
    );
    (recorded, touch, passes)
}

/// **A touch found again beside its record is reported, and is recorded
/// once**: one pass records it, and the next, which finds it still,
/// reports it and is the last. Red where a pass is judged by the cells its
/// records name, or where one touch is recorded twice.
#[test]
fn a_touch_found_again_beside_its_record_is_never_dropped() {
    let carried = Cites::one(Backing::Carried {
        input: 0,
        record: 0,
    });
    for cites in [None, Some(carried)] {
        let (recorded, touch, passes) = a_touch_found_on_every_pass(cites);
        assert_eq!(passes, 2, "one pass records it, the next reports it");
        assert_eq!(recorded.findings, [touch]);
        assert_eq!(recorded.rows.len(), 1);
    }
}

/// **A caller's record may cite a row numbered as the loop numbers its
/// own**: the citation the loop mints for that touch is then one the
/// record already holds, so the records read alike though a touch was
/// recorded. Red where the loop ends on equal records, which leaves the
/// touch in no finding and confirmed by no pass.
#[test]
fn a_touch_the_callers_decided_record_names_is_not_dropped() {
    let (recorded, touch, passes) = a_touch_found_on_every_pass(Some(Cites::decided(0)));
    assert_eq!(passes, 2);
    assert_eq!(recorded.findings, [touch]);
}

/// **Interpenetration is not a coincidence**: a post pushed up into the
/// shelf pierces it, the pierce stays a finding, and nothing else
/// between the two groups is recorded either. Red if a pierce, or any
/// touch of the pierced pair, is recorded.
#[test]
fn a_pierce_between_two_groups_stays_a_finding() {
    let tol = Tol::witness();
    let post: common::Prism<f64> = common::prism_z(
        &[(0.30, 0.10), (0.60, 0.10), (0.60, 0.20), (0.30, 0.20)],
        0.0,
        0.52,
        tol,
    );
    let shelf: common::Prism<f64> = common::prism_z(
        &[(0.0, 0.0), (0.9, 0.0), (0.9, 0.30), (0.0, 0.30)],
        0.5,
        0.54,
        tol,
    );
    let mut body = post.body;
    topo::graft_disjoint_all_keyed(&mut body, &shelf.body).unwrap();
    let groups = by_solid(&body);
    let recorded = topo::record_at_rest(
        &body,
        &ContactRecords::default(),
        census(&body),
        &|s| groups.get(&s).copied(),
        witness_band(),
    );
    let pierces: Vec<(topo::Cell, topo::Cell)> = recorded
        .findings
        .iter()
        .filter_map(|e| match e {
            ValidationError::UnrecordedContact {
                contact: topo::CensusContact::EdgeFacePierce { edge, face },
                margin: None,
                ..
            } => Some((topo::Cell::Edge(*edge), topo::Cell::Face(*face))),
            _ => None,
        })
        .collect();
    assert!(!pierces.is_empty(), "{:?}", recorded.findings);
    assert!(
        recorded.records.is_empty() && recorded.rows.is_empty(),
        "nothing between interpenetrating groups is recorded: {:?}",
        recorded.records
    );
}

/// The census over two blocks, each its own group, recorded
/// (`record_at_rest`), and the flush pairs between them
/// (`AtRestPolicy::flush_at_rest`).
fn at_rest<T: Scalar>(body: &Body<T>) -> (topo::RecordedAtRest, topo::FlushAtRest) {
    at_rest_in(body, &by_solid(body))
}

/// [`at_rest`], each solid in its group of `groups`.
fn at_rest_in<T: Scalar>(
    body: &Body<T>,
    groups: &BTreeMap<SolidKey, u32>,
) -> (topo::RecordedAtRest, topo::FlushAtRest) {
    let recorded = topo::record_at_rest(
        body,
        &ContactRecords::default(),
        census(body),
        &|s| groups.get(&s).copied(),
        witness_band(),
    );
    let band = witness_band();
    let flush = <T as topo::AtRestPolicy>::flush_at_rest(
        body,
        &|s| groups.get(&s).copied(),
        band,
        Tol::witness(),
    );
    (recorded, flush)
}

/// A flat base, its top at `y = 1`, and over it a prism on `ring`, narrower
/// than the base, as two solids of one body.
fn over_a_base<T: Scalar>(ring: &[(f64, f64)]) -> Body<T> {
    let prism = |ring: &[(f64, f64)], z0, z1| common::prism_z::<T>(ring, z0, z1, Tol::witness());
    let base = [(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (0.0, 1.0)];
    let mut body = prism(&base, 0.0, 1.0).body;
    let over = prism(ring, 0.25, 0.75);
    topo::graft_disjoint_all_keyed(&mut body, &over.body).unwrap();
    body
}

/// Whether `recorded` still says the two solids overlap.
fn says_an_overlap<T: Scalar>(body: &Body<T>, recorded: &topo::RecordedAtRest) -> bool {
    recorded
        .findings
        .iter()
        .any(|f| topo::census_interference_solids(body, f).is_some())
}

/// **A touch beside an overlap is said, and so is the overlap.** A bridge
/// whose right foot rests on the base, flat or on a ridge, is read with its
/// left foot clear of the base and again with that foot sunk into it: the
/// touches recorded are the same ones, and the sunk foot's findings stand.
/// Red if the overlap silences a touch of the right foot, or records
/// anything of the sunk one.
#[test]
fn a_foot_that_rests_is_recorded_beside_one_that_sank() {
    a_foot_beside_one_that_sank::<f64>();
}

/// [`a_foot_that_rests_is_recorded_beside_one_that_sank`], at Interval.
#[test]
fn a_foot_that_rests_is_recorded_beside_one_that_sank_at_interval() {
    a_foot_beside_one_that_sank::<geom_core::Interval>();
}

fn a_foot_beside_one_that_sank<T: Scalar>() {
    let flat: &[(f64, f64)] = &[(2.25, 1.0), (2.75, 1.0)];
    let ridge: &[(f64, f64)] = &[(2.25, 1.2), (2.5, 1.0), (2.75, 1.2)];
    for right in [flat, ridge] {
        let bridge = |left: f64| {
            let mut ring = vec![(0.25, left), (0.75, left), (0.75, 1.5), (2.25, 1.5)];
            ring.extend(right);
            ring.extend([(2.75, 2.0), (0.25, 2.0)]);
            over_a_base::<T>(&ring)
        };
        let (clear, sunk) = (bridge(1.2), bridge(0.8));
        let (alone, _) = at_rest(&clear);
        assert!(alone.findings.is_empty(), "{:?}", alone.findings);
        assert!(!alone.records.is_empty(), "the premise: the foot rests");
        let (beside, _) = at_rest(&sunk);
        assert!(says_an_overlap(&sunk, &beside), "{:?}", beside.findings);
        assert_eq!(beside.records, alone.records, "{:?}", beside.findings);
        assert_eq!(beside.rows, alone.rows);
    }
}

/// **A head that rests round a shank that sank.** A nail in a base with no
/// hole: its head's underside lies on the base's top, and its shank is inside
/// the base. The two face pairs of the underside are recorded and nothing
/// else is: the shank's edges and corners in the base's top are where the
/// materials meet. Red if one of those is recorded, or the overlap is not
/// said once the head's records answer for touches it was read off.
#[test]
fn a_heads_underside_is_recorded_round_a_shank_that_sank() {
    a_head_round_a_shank::<f64>();
}

/// [`a_heads_underside_is_recorded_round_a_shank_that_sank`], at Interval.
#[test]
fn a_heads_underside_is_recorded_round_a_shank_that_sank_at_interval() {
    a_head_round_a_shank::<geom_core::Interval>();
}

fn a_head_round_a_shank<T: Scalar>() {
    let body = over_a_base::<T>(&[
        (1.25, 0.5),
        (1.75, 0.5),
        (1.75, 1.0),
        (2.5, 1.0),
        (2.5, 2.0),
        (0.5, 2.0),
        (0.5, 1.0),
        (1.25, 1.0),
    ]);
    let (recorded, _) = at_rest(&body);
    assert!(says_an_overlap(&body, &recorded), "{:?}", recorded.findings);
    assert_eq!(recorded.rows.len(), 2, "{:?}", recorded.rows);
    for row in &recorded.rows {
        assert_eq!(row.relation, topo::Relation::SameOpposite);
        assert!(faces_of(row).is_some(), "{row:?}");
    }
}

/// A prism on `ring` from `z0` to `z1`, its ring in the `(x, y)` plane, or,
/// `along_x`, in the `(y, z)` plane and its length along x.
fn prism_at(along_x: bool, ring: &[(f64, f64)], z0: f64, z1: f64) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let up = common::prism_z::<f64>(ring, z0, z1, tol).body;
    let up = topo::finish(topo::Built::of(up), tol).unwrap();
    if !along_x {
        return up;
    }
    let turn = geom_core::RigidMotion::axes_yz(geom_core::Point3::new(0.0, 0.0, 0.0));
    topo::FinishedBody::moved_by(&up, &topo::Isometry::Proper(turn), tol).unwrap()
}

/// The box over `x`, `y` and `z`.
fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> topo::AtRestBody<f64> {
    let ring = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    prism_at(false, &ring, z.0, z.1)
}

/// `parts` as one body, united.
fn united(parts: &[topo::AtRestBody<f64>]) -> topo::AtRestBody<f64> {
    let mut whole = parts[0].clone();
    for part in &parts[1..] {
        let united = topo::union(&whole, part, Tol::witness());
        let topo::BooleanResult::Body(built) = united.unwrap() else {
            panic!("a union of two bodies is not empty");
        };
        whole = built.body;
    }
    whole
}

/// `body` with `other` grafted in, and each solid's group: 0 for `body`'s,
/// 1 for `other`'s.
fn with(body: &Body<f64>, other: &Body<f64>) -> (Body<f64>, BTreeMap<SolidKey, u32>) {
    let mut both = body.clone();
    let mine: std::collections::BTreeSet<SolidKey> = both.solids().map(|(s, _)| s).collect();
    topo::graft_disjoint_all_keyed(&mut both, other).unwrap();
    let groups = both
        .solids()
        .map(|(s, _)| (s, u32::from(!mine.contains(&s))))
        .collect();
    (both, groups)
}

/// The kinds of cell of each touch `recorded` records, in its order.
fn recorded_kinds(recorded: &topo::RecordedAtRest) -> Vec<&'static str> {
    let kind = |row: &topo::OwnRow| match row.cells {
        [topo::Cell::Vertex(_), topo::Cell::Vertex(_)] => "vertex on vertex",
        [topo::Cell::Vertex(_), topo::Cell::Edge(_)] => "vertex on edge",
        [topo::Cell::Vertex(_), topo::Cell::Face(_)] => "vertex on face",
        [topo::Cell::Edge(_), topo::Cell::Edge(_)] => "edge on edge",
        [topo::Cell::Edge(_), topo::Cell::Face(_)] => "edge on face",
        [topo::Cell::Face(_), topo::Cell::Face(_)] => "face on face",
        _ => "out of order",
    };
    recorded.rows.iter().map(kind).collect()
}

/// **A touch beside an overlap is said once, by its record.** A keel rests
/// its edge on a plate's top and runs into a post that is sunk in the plate,
/// keel and post one solid. At the edge's end on the post the two solids
/// overlap, so nothing backs that end of the stretch and the census finds
/// the edge in the face again beside its record. The end has a finding of
/// its own, and the overlap has its. Red where the recorded touch is said as
/// a finding too, which keeps the overlap loud for a touch that is no part
/// of it.
#[test]
fn a_touch_recorded_beside_an_overlap_is_no_finding_too() {
    let plate = boxed((-1.0, 3.0), (-1.0, 2.0), (0.0, 1.0));
    let keel = prism_at(true, &[(0.5, 1.0), (1.0, 1.5), (0.0, 1.5)], 0.0, 1.0);
    let post = boxed((1.0, 2.0), (0.0, 1.0), (0.5, 2.0));
    let part = united(&[keel, post]);
    assert_eq!(part.solids().count(), 1, "the premise: one solid");
    let (body, groups) = with(&plate, &part);
    let (recorded, _) = at_rest_in(&body, &groups);
    assert!(says_an_overlap(&body, &recorded), "{:?}", recorded.findings);
    assert_eq!(
        recorded_kinds(&recorded),
        ["vertex on face", "edge on face"],
        "{:?}",
        recorded.findings
    );
    let edge_on_face = recorded.rows[1].cells;
    let again = census(&body)(&recorded.records);
    let of = |found: &[ValidationError], cells| {
        let said = |f| topo::census_contact_row(f).is_some_and(|row| row.cells == cells);
        found.iter().filter(|&f| said(f)).count()
    };
    assert_eq!(of(&again, edge_on_face), 1, "the premise: found again");
    assert_eq!(of(&recorded.findings, edge_on_face), 0, "said once");
    let ends = recorded.findings.iter().filter(|f| {
        topo::census_contact_row(f)
            .is_some_and(|row| matches!(row.cells, [topo::Cell::Vertex(_), topo::Cell::Face(_)]))
    });
    assert_eq!(ends.count(), 1, "the end on the post is its own finding");
}

/// **Two edges that cross inside an overlap are read where they cross**, and
/// not along a line they do not share. A wedge's upright edge crosses a
/// box's top edge, the wedge sunk in the box beside it. Red where a crossing
/// of two edges is read as two edges on one line, which takes it for a rest.
#[test]
fn a_crossing_inside_an_overlap_is_not_recorded() {
    let wedge = prism_at(false, &[(1.5, 3.0), (0.0, 2.5), (1.5, 0.0)], 2.0, 3.0);
    let (body, groups) = with(&wedge, &boxed((1.0, 2.0), (2.0, 3.0), (0.0, 2.5)));
    let bare = census(&body)(&ContactRecords::default());
    let crosses = |f: &ValidationError| {
        matches!(
            f,
            ValidationError::UnrecordedContact {
                contact: topo::CensusContact::EdgeEdgeCross { .. },
                ..
            }
        )
    };
    assert!(bare.iter().any(crosses), "the premise: {bare:?}");
    let (recorded, _) = at_rest_in(&body, &groups);
    assert!(says_an_overlap(&body, &recorded), "{:?}", recorded.findings);
    assert!(recorded.rows.is_empty(), "{:?}", recorded.rows);
}

/// **A crossing recorded beside an overlap is read as a crossing on every
/// pass.** One piece is two prisms: the first is sunk in the other piece,
/// and the end face of the second rests on it along an upright edge, which
/// crosses that face's boundary. Red where the pass after the one that
/// recorded the crossing reads its two edges as on one line, and drops it.
#[test]
fn a_crossing_recorded_beside_an_overlap_keeps_its_record() {
    let sunk = prism_at(true, &[(2.0, 1.5), (0.5, 3.0), (0.5, 1.5)], 1.0, 2.0);
    let rests = prism_at(true, &[(0.5, 3.0), (1.5, 1.5), (3.0, 2.5)], 2.5, 3.0);
    let other = prism_at(false, &[(2.0, 0.5), (2.5, 1.0), (0.5, 2.5)], 2.5, 3.0);
    let (piece, _) = with(&sunk, &rests);
    let (body, mut groups) = with(&other, &piece);
    let (recorded, _) = at_rest_in(&body, &groups);
    assert!(says_an_overlap(&body, &recorded), "{:?}", recorded.findings);
    let kinds = ["vertex on face", "edge on face", "edge on edge"];
    assert_eq!(recorded_kinds(&recorded), kinds, "{:?}", recorded.findings);
    // Each prism its own group: the rest alone, with no overlap of its pair.
    groups = by_solid(&body);
    let (alone, _) = at_rest_in(&body, &groups);
    assert_eq!(alone.rows, recorded.rows);
}

/// **One solid pinched along a line rests with one of its wedges and is sunk
/// with the other.** The line is a block's own top edge: one part of the
/// solid is inside the block below it, another stands clear past the block's
/// side, and a bridge joins them. A touch along a line is read by the wedges
/// of its own two edges, so the part standing clear is recorded resting
/// along the line and at the block's corner on it, and the overlap is said.
/// Red where the overlap of the one wedge silences the rest of the other.
#[test]
fn a_solid_pinched_on_a_blocks_edge_rests_there_with_one_wedge() {
    let block = boxed((0.0, 4.0), (0.0, 4.0), (0.0, 2.0));
    let part = united(&[
        boxed((4.0, 5.0), (1.0, 6.0), (2.0, 3.0)),
        boxed((3.0, 4.0), (1.0, 6.0), (1.0, 2.0)),
        boxed((3.0, 5.0), (5.0, 6.0), (1.0, 3.0)),
    ]);
    assert_eq!(part.solids().count(), 1, "the premise: one solid");
    let (body, groups) = with(&block, &part);
    let (recorded, _) = at_rest_in(&body, &groups);
    assert!(says_an_overlap(&body, &recorded), "{:?}", recorded.findings);
    assert_eq!(
        recorded_kinds(&recorded),
        ["vertex on edge", "edge on edge"],
        "{:?}",
        recorded.findings
    );
}

/// **An overlap's own shadow is not recorded.** Two prisms with one corner
/// line between them, their wedges there overlapping: the corners meet at
/// points and along the line, each a coincidence the census finds, and
/// beside each the materials overlap. Level, and one lifted. Red where
/// every touch beside an overlap is taken for a rest.
#[test]
fn a_corner_line_inside_an_overlap_is_not_recorded() {
    for lift in [0.0, 0.25] {
        let prism = |ring: &[(f64, f64)], z: f64| {
            common::prism_z::<f64>(ring, z, z + 1.0, Tol::witness()).body
        };
        let mut body = prism(&[(0.0, 0.0), (-0.4, -2.0), (2.0, 1.0)], 0.0);
        let other = prism(&[(0.0, 0.0), (-2.0, 1.0), (0.4, -2.0)], lift);
        topo::graft_disjoint_all_keyed(&mut body, &other).unwrap();
        let bare = census(&body)(&ContactRecords::default());
        assert!(
            bare.iter().any(|f| topo::census_contact_row(f).is_some()),
            "the premise: the census finds a coincidence there: {bare:?}"
        );
        let (recorded, _) = at_rest(&body);
        assert!(says_an_overlap(&body, &recorded), "{:?}", recorded.findings);
        assert!(recorded.rows.is_empty(), "{:?}", recorded.rows);
    }
}

/// The face each of a row's two cells is, `None` where one is not a face.
fn faces_of(row: &topo::OwnRow) -> Option<[topo::FaceKey; 2]> {
    let face = |cell: topo::Cell| match cell {
        topo::Cell::Face(f) => Some(f),
        _ => None,
    };
    Some([face(row.cells[0])?, face(row.cells[1])?])
}

/// The outward normal of a face of a block: the carrier's normal, turned
/// by the face's sense.
fn outward(body: &Body<f64>, face: topo::FaceKey) -> geom_core::Vec3<f64> {
    let f = body.get_face(face).unwrap();
    let geom::Surface::Plane { frame, .. } = body.face_surface(face).unwrap() else {
        panic!("a block's faces are planes");
    };
    let normal = frame.axis();
    let n = normal;
    if f.sense.same_sense() { n } else { -n }
}

/// **An area contact is one face pair, and a flush side is its own row**
/// (`[assertions]`). A block seated on a bigger block, flush with it on
/// one, two and three sides: the census records the seat as ONE
/// face-pair row (the block's bottom and the base's top, one carrier,
/// opposed) and one record citing it, which answers for the edges and
/// vertices bounding them; each flush side is one row of two faces on
/// one carrier facing the same way, which no record cites. Red if the
/// seat is recorded as its edge and vertex events, if a flush side is
/// missing or counted twice, or if any finding stands.
#[test]
fn a_seat_flush_on_n_sides_is_one_face_pair_and_n_flush_rows() {
    let base = ((0.0, 2.0), (0.0, 2.0), (0.0, 1.0));
    for (sides, top) in [
        (1, ((0.0, 1.0), (0.5, 1.5), (1.0, 2.0))),
        (2, ((0.0, 1.0), (0.0, 1.0), (1.0, 2.0))),
        (3, ((0.0, 2.0), (0.0, 1.0), (1.0, 2.0))),
    ] {
        let body = two_blocks(base, top);
        let (recorded, flush) = at_rest(&body);
        assert!(
            recorded.findings.is_empty() && flush.findings.is_empty(),
            "{sides} flush sides: {:?} {:?}",
            recorded.findings,
            flush.findings
        );
        assert_eq!(recorded.rows.len(), 1, "{sides}: {:?}", recorded.rows);
        let seat = recorded.rows[0];
        assert_eq!(seat.relation, topo::Relation::SameOpposite, "{sides}");
        let [a, b] = faces_of(&seat).expect("the seat's row names two faces");
        assert!(
            (outward(&body, a).z.abs() - 1.0).abs() < 1e-12
                && outward(&body, a).z == -outward(&body, b).z,
            "{sides}: the seat is the block's bottom on the base's top"
        );
        assert_eq!(recorded.records.rows().len(), 1, "{sides}: one record");
        assert_eq!(
            topo::validate_pseudomanifold(&body, &recorded.records, Tol::witness()),
            Ok(()),
            "{sides}: the record confirms"
        );
        assert_eq!(flush.rows.len(), sides, "{sides}: {:?}", flush.rows);
        for row in &flush.rows {
            assert_eq!(row.relation, topo::Relation::SameOriented, "{sides}");
            let [a, b] = faces_of(row).expect("a flush row names two faces");
            assert!(
                (outward(&body, a) - outward(&body, b)).norm() < 1e-12
                    && outward(&body, a).z.abs() < 1e-12,
                "{sides}: a flush row is two side walls facing one way"
            );
        }
    }
}

/// **An overhang is one face pair.** A block hanging over the base's
/// edge: its bottom and the base's top meet over part of each, their
/// boundary edges crossing where the base's top ends. One face-pair row,
/// no flush row, nothing else. Red if a crossing at the overhang is
/// recorded or found.
#[test]
fn an_overhang_is_one_face_pair() {
    let body = two_blocks(
        ((0.0, 2.0), (0.0, 2.0), (0.0, 1.0)),
        ((1.0, 3.0), (0.5, 1.5), (1.0, 2.0)),
    );
    let (recorded, flush) = at_rest(&body);
    assert!(recorded.findings.is_empty(), "{:?}", recorded.findings);
    assert_eq!(recorded.rows.len(), 1, "{:?}", recorded.rows);
    assert_eq!(recorded.rows[0].relation, topo::Relation::SameOpposite);
    assert!(
        flush.rows.is_empty() && flush.findings.is_empty(),
        "{flush:?}"
    );
}

/// **Two coplanar faces meeting only along a line are no face pair.** A
/// block beside the base, its bottom on the base's top plane and the two
/// meeting only along the base's edge: no area, so no face-pair row; the
/// line they share is the census's edge row, and the vertices bounding
/// it. Their fronts lie on one plane facing one way and meet at one
/// point, no segment, so they are no flush pair. Red if a face pair or a
/// flush row is recorded, or the line is not.
#[test]
fn coplanar_faces_meeting_only_along_a_line_are_no_face_pair() {
    let body = two_blocks(
        ((0.0, 2.0), (0.0, 1.0), (0.0, 1.0)),
        ((2.0, 3.0), (0.0, 1.0), (1.0, 2.0)),
    );
    let (recorded, flush) = at_rest(&body);
    assert!(recorded.findings.is_empty(), "{:?}", recorded.findings);
    assert!(
        recorded.rows.iter().all(|r| faces_of(r).is_none()),
        "no row names two faces: {:?}",
        recorded.rows
    );
    assert!(
        recorded
            .rows
            .iter()
            .any(|r| matches!(r.cells, [topo::Cell::Edge(_), topo::Cell::Edge(_)])),
        "the shared line is an edge row: {:?}",
        recorded.rows
    );
    assert!(
        flush.rows.is_empty() && flush.findings.is_empty(),
        "{flush:?}"
    );
}

/// **A near-flush side: the seat is one face pair, and the side is one
/// finding.** A block on the base, its x = 0 side standing off the
/// base's by a distance inside the band. The seat is confirmed, one face
/// pair, recorded and confirming. The x = 0 sides' carriers read in band,
/// so that pair is one could-not-look finding naming the two faces
/// (`[assertions]`), its cells' escalations its own: none stands. The two
/// sides face the same way but share no area thicker than the band, so
/// the finding is no evidence the two blocks overlap, and the seat is
/// still recorded. Red if any escalation stands, if the in-band pair is
/// reported more than once or names another pair, or if the seat is not
/// recorded.
#[test]
fn a_near_flush_side_is_its_pairs_finding_and_the_seat_is_one_pair() {
    let band = witness_band();
    let off = 0.5 * (band.zero() + band.escalate());
    let body = two_blocks(
        ((0.0, 2.0), (0.0, 2.0), (0.0, 1.0)),
        ((off, 1.0), (0.5, 1.5), (1.0, 2.0)),
    );
    let (recorded, flush) = at_rest(&body);
    let [
        ValidationError::CensusUndecidable {
            a: topo::EntityId::Face(a),
            b: topo::EntityId::Face(b),
            reason: topo::Undecidable::ThinInBand,
            ..
        },
    ] = recorded.findings.as_slice()
    else {
        panic!(
            "one finding, the near-flush pair's: {:?}",
            recorded.findings
        );
    };
    for face in [*a, *b] {
        assert!(
            (outward(&body, face).x + 1.0).abs() < 1e-12,
            "the finding names the two x = 0 sides"
        );
    }
    let [seat] = recorded.rows[..] else {
        panic!("one row, the seat's: {:?}", recorded.rows);
    };
    assert_eq!(seat.relation, topo::Relation::SameOpposite);
    let [a, b] = faces_of(&seat).expect("the seat's row names two faces");
    assert!(
        outward(&body, a).z.abs() == 1.0 && outward(&body, a).z == -outward(&body, b).z,
        "the seat is the block's bottom on the base's top"
    );
    assert_eq!(recorded.records.rows().len(), 1, "one record, the seat's");
    assert_eq!(
        topo::validate_pseudomanifold(&body, &recorded.records, Tol::witness()).err(),
        Some(recorded.findings.clone()),
        "the seat's record confirms, and the in-band pair's finding is all that stands"
    );
    assert!(
        flush.rows.is_empty() && flush.findings.is_empty(),
        "the in-band pair is the census's, not the flush door's: {flush:?}"
    );
}

/// **Two blocks overlapping past the band, with aligned faces in band,
/// are never cleared.** The second block is lifted by a distance inside
/// the band, so its top lies in band of the first's top, both facing up,
/// and the two tops share area. Both materials lie behind both faces, so
/// such a pair hides an overlap rather than ruling one out: each such
/// pair is a finding that may hide an overlap (`Undecidable::MayOverlap`),
/// and nothing between the two blocks is recorded. Three poses: a corner
/// overlap (both caps in band), one nested inside the other's footprint
/// (both caps in band), and a corner overlap with only the tops in band.
/// Red if an aligned pair in band reads as one hiding no overlap, or a
/// touch between the blocks is recorded.
#[test]
fn an_overlap_whose_aligned_faces_are_in_band_is_never_cleared() {
    let band = witness_band();
    let off = 0.5 * (band.zero() + band.escalate());
    let base = ((0.0, 2.0), (0.0, 2.0), (0.0, 1.0));
    for (name, top, unread) in [
        ("corner", ((1.0, 3.0), (1.0, 3.0), (off, 1.0 + off)), 2),
        ("nested", ((0.5, 1.5), (0.5, 1.5), (off, 1.0 + off)), 2),
        (
            "corner, tops only",
            ((1.0, 3.0), (1.0, 3.0), (0.5, 1.0 + off)),
            1,
        ),
    ] {
        let body = two_blocks(base, top);
        let (recorded, _) = at_rest(&body);
        let reasons: Vec<topo::Undecidable> = recorded
            .findings
            .iter()
            .filter_map(|e| match e {
                ValidationError::CensusUndecidable {
                    a: topo::EntityId::Face(_),
                    b: topo::EntityId::Face(_),
                    reason,
                    ..
                } => Some(*reason),
                _ => None,
            })
            .collect();
        assert_eq!(
            reasons,
            vec![topo::Undecidable::MayOverlap; unread],
            "{name}: {:?}",
            recorded.findings
        );
        assert!(
            recorded
                .findings
                .iter()
                .any(|e| topo::census_uncleared_solids(&body, e).is_some()),
            "{name}: the blocks are not cleared"
        );
        assert!(
            recorded.records.is_empty() && recorded.rows.is_empty(),
            "{name}: nothing between overlapping blocks is recorded: {:?}",
            recorded.records
        );
    }
}

/// A base `[0, 3] × [0, base_y1] × [−1, 0]` and a keel along y over it:
/// an inverted triangle prism whose bottom edge runs at z = off, in band
/// of the base's top, from y = off to y = keel_y1. Its end face at
/// y = off stands in band of the base's front, both facing −y.
fn keel_over_a_base(base_y1: f64, keel_y1: f64) -> Body<f64> {
    let band = witness_band();
    let off = 0.5 * (band.zero() + band.escalate());
    let mut body = common::prism_z::<f64>(
        &[(0.0, 0.0), (3.0, 0.0), (3.0, base_y1), (0.0, base_y1)],
        -1.0,
        0.0,
        Tol::witness(),
    )
    .body;
    let mut keel = Body::<f64>::new();
    common::prism_ops(
        &mut keel,
        &[(1.4, off), (1.6, 0.5), (1.2, 0.5)],
        (-keel_y1, -off),
        |a, b, c| geom_core::Point3::new(a, -c, b),
        common::FaceGeometry::Certified,
        Tol::witness(),
    );
    common::describe_as_intersections(&mut keel, Tol::witness());
    topo::graft_disjoint_all_keyed(&mut body, &keel).unwrap();
    body
}

/// The census's escalations whose predicate is `predicate`.
fn escalated(findings: &[ValidationError], predicate: geom_core::Predicate) -> usize {
    findings
        .iter()
        .filter(|e| {
            matches!(
                e,
                ValidationError::CensusEscalated { cause, .. } if cause.predicate == Some(predicate)
            )
        })
        .count()
}

/// **An edge lying in band along a face is not a shadow of an in-band
/// pair's corner** (`drop_shadows`). A keel's bottom edge runs in band
/// over a base's top; its end faces stand in band of the base's front
/// and back, unread pairs whose corners touch the base's top edges.
/// The bottom edge read against the base's top holds those corners in
/// its closure, but lies along the top with no one meeting point, so
/// its escalation may lie anywhere along it: it stands beside the end
/// pairs' findings, and the blocks are not cleared. Three poses: the
/// keel a band short of both ends of the base, running past its back,
/// and ending over it. Red if the edge's escalation is dropped or a
/// touch is recorded.
#[test]
fn an_edge_in_band_along_a_face_stands_beside_the_unread_ends() {
    let band = witness_band();
    let off = 0.5 * (band.zero() + band.escalate());
    for (name, base_y1, keel_y1) in [
        ("between two in-band ends", 1.0, 1.0 - off),
        ("past the base", 0.5, 1.0),
        ("over the base", 1.5, 1.0),
    ] {
        let body = keel_over_a_base(base_y1, keel_y1);
        let (recorded, _) = at_rest(&body);
        assert!(
            escalated(&recorded.findings, topo::CensusRead::EdgeFace.erased()) > 0,
            "{name}: the bottom edge's escalation stands: {:?}",
            recorded.findings
        );
        assert!(
            recorded
                .findings
                .iter()
                .any(|e| topo::census_uncleared_solids(&body, e).is_some()),
            "{name}: the blocks are not cleared"
        );
        assert!(
            recorded.records.is_empty(),
            "{name}: {:?}",
            recorded.records
        );
    }
}

/// **The control: the same keel with no unread pair.** The base runs
/// past both of the keel's ends, so no face of the keel stands in band
/// of one of the base's, and the bottom edge's escalations are what the
/// census reads with no unread pair at all; the poses above add the
/// end pairs' findings and drop none of them. Red if the control has an
/// unread pair, or its edge escalates under another predicate.
#[test]
fn the_keel_with_no_unread_pair_escalates_on_its_edge_alone() {
    let mut body = common::prism_z::<f64>(
        &[(0.0, -0.5), (3.0, -0.5), (3.0, 1.5), (0.0, 1.5)],
        -1.0,
        0.0,
        Tol::witness(),
    )
    .body;
    let band = witness_band();
    let off = 0.5 * (band.zero() + band.escalate());
    let mut kb = Body::<f64>::new();
    common::prism_ops(
        &mut kb,
        &[(1.4, off), (1.6, 0.5), (1.2, 0.5)],
        (-1.0, -off),
        |a, b, c| geom_core::Point3::new(a, -c, b),
        common::FaceGeometry::Certified,
        Tol::witness(),
    );
    common::describe_as_intersections(&mut kb, Tol::witness());
    topo::graft_disjoint_all_keyed(&mut body, &kb).unwrap();
    let (recorded, _) = at_rest(&body);
    assert!(
        !recorded.findings.iter().any(|e| matches!(
            e,
            ValidationError::CensusUndecidable {
                a: topo::EntityId::Face(_),
                ..
            }
        )),
        "no unread pair: {:?}",
        recorded.findings
    );
    assert!(
        escalated(&recorded.findings, topo::CensusRead::EdgeFace.erased()) > 0,
        "the bottom edge escalates along the top: {:?}",
        recorded.findings
    );
}
