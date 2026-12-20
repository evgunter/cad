//! **Review rows on a dual's pair** (PR 9610's two reviews): what a move
//! leaves the pair holding, the records its finish is handed, which
//! findings a dual's finish names where its base names several, and where
//! a body past the session box stops at each scalar; and the records a
//! dual's leaf and gather hand their base, and a dual's flush. The second review's
//! moved-pair row and its finding-among-the-base's row are the first's
//! (`a_moved_pairs_dual_body_copies_out_to_its_base`, which also mirrors;
//! `a_duals_finish_names_one_of_the_findings_its_base_names`), kept once.

use geom_core::Real as _;
use geom_core::{Decide, Dual64, DualInterval, Interval, Point3, Tol, Vec3};

use crate::FinishedBody;
use crate::body::Body;
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::brick;
use crate::validate::ValidationError;

fn tol() -> Tol {
    Tol::witness()
}

fn finished<T: Decide + AtRestPolicy>() -> T::Finished {
    crate::finish::finish(
        crate::Built::of(brick::<T>((0.0, 2.0), (0.0, 3.0), (0.0, 5.0), tol())),
        tol(),
    )
    .expect("the brick finishes")
}

fn refused<T: AtRestPolicy>(body: Body<T>) -> Vec<ValidationError> {
    crate::finish::finish(crate::Built::of(body), tol())
        .map(drop)
        .expect_err("the body is refused")
        .into_findings()
}

/// Where the dual body's base values, copied out, store other numbers or
/// structure than the base body beside it, certificate-kind fields left
/// out (a move carries them, a copy earns them).
macro_rules! pair_parts {
    ($pair:expr) => {{
        let pair = &$pair;
        let copy = crate::copy_out::copied_out(&**pair, tol()).expect("the dual body copies out");
        crate::copy_out::stored_differences(&copy, &**pair.base())
            .into_iter()
            .filter(|line| {
                !line.contains("certificate")
                    && !line.contains("locus")
                    && !line.contains("support")
            })
            .collect::<Vec<_>>()
    }};
}

/// **A moved pair is still a pair**: after a translation and after a
/// mirror, the dual body's value channel is the base body beside it,
/// number for number and key for key. Red if a dual's move maps the two
/// halves apart (a base moved and a dual left, or the two re-keyed
/// differently by the mirror).
#[test]
fn a_moved_pairs_dual_body_copies_out_to_its_base() {
    let up = |z: f64| {
        geom_core::RigidMotion::translation(Vec3::new(
            Dual64::from_f64(0.25),
            Dual64::from_f64(-1.5),
            Dual64::from_f64(z),
        ))
        .expect("a translation")
    };
    let pair = finished::<Dual64>();
    assert_eq!(pair_parts!(pair), Vec::<String>::new(), "as finished");
    let moved = FinishedBody::moved(&pair, &up(7.0), tol()).expect("the move");
    assert_eq!(pair_parts!(moved), Vec::<String>::new(), "translated");
    let mirror = crate::Reflection::across(
        Point3::new(
            Dual64::from_f64(1.0),
            Dual64::from_f64(0.5),
            Dual64::from_f64(0.0),
        ),
        Vec3::new(
            Dual64::from_f64(1.0),
            Dual64::from_f64(2.0),
            Dual64::from_f64(-1.0),
        ),
        tol(),
    )
    .expect("a mirror plane");
    let mirrored = FinishedBody::mirrored(&moved, &mirror, tol()).expect("the mirror");
    assert_eq!(pair_parts!(mirrored), Vec::<String>::new(), "mirrored");
    // The moved pair is not the unmoved one: the row reads a move.
    let copy = crate::copy_out::copied_out(&*moved, tol()).expect("copies");
    assert!(
        !crate::copy_out::stored_differences(&copy, &**pair.base()).is_empty(),
        "the move moved the body"
    );
}

/// A brick with one corner's stored point lifted 0.25 off its three
/// edges' carriers.
fn lifted_corner<T: Decide + AtRestPolicy>() -> Body<T> {
    let mut body = brick::<T>((0.0, 2.0), (0.0, 3.0), (0.0, 5.0), tol());
    let (point, _) = body.points.iter().next().expect("a brick has points");
    let at = body.points[point];
    body.points[point] = Point3::new(at.x, at.y, at.z + T::from_f64(0.25));
    body
}

/// **A dual's finish names one of the findings its base names, and one
/// only**: the copy stops on the first record its base refuses, so the
/// base's gate, which names every finding, never runs. On a brick with
/// one corner lifted off its three edges the base names four findings
/// (three edges and the face the corner left) and a dual one of the
/// edges. Red if a dual's finish names a finding its base does not make.
/// The count is pinned as it stands, and flips the day a dual's finish
/// reports its base gate's findings whole.
#[test]
fn a_duals_finish_names_one_of_the_findings_its_base_names() {
    for (what, base, dual) in [
        (
            "Dual64",
            refused(lifted_corner::<f64>()),
            refused(lifted_corner::<Dual64>()),
        ),
        (
            "Dual<Interval>",
            refused(lifted_corner::<Interval>()),
            refused(lifted_corner::<DualInterval>()),
        ),
    ] {
        assert_eq!(
            base.len(),
            4,
            "{what}: the base names every finding: {base:?}"
        );
        let [one] = &dual[..] else {
            panic!("{what}: a dual's finish names one finding today: {dual:?}");
        };
        assert!(
            base.contains(one),
            "{what}: the dual's finding is one of its base's: {one:?} among {base:?}"
        );
    }
}

/// A brick carried past the session box as an image, in construction
/// state (`transform::map_isometry`, which asks nothing), so its finish
/// is the first door to read where it stands.
fn carried_far<T: Decide + AtRestPolicy>() -> Body<T> {
    let out =
        geom_core::RigidMotion::translation(Vec3::new(T::from_f64(2000.0), T::zero(), T::zero()))
            .expect("a translation");
    crate::transform::map_isometry(
        &brick::<T>((0.0, 2.0), (0.0, 3.0), (0.0, 5.0), tol()),
        &crate::Isometry::Proper(out),
    )
    .expect("the map")
    .body
}

/// **A body past the session box, handed to a finish, refuses in the
/// session box's family at a dual, by its copy's edge door**: the base's
/// gate names the walls (`OutsideSessionBox`, reported alone); a dual's
/// copy stops first on an edge its base's door refuses past the box, so
/// the dual names that edge (`EdgeCertification` holding the door's
/// `OutsideSessionBox`) and its base's gate never asks. Red if a dual's
/// finish admits the body, or refuses it outside the box's family. The
/// two findings are pinned as they stand, and the pin flips the day a
/// dual's finish words this as its base does.
///
/// So the base gate's own box check, run from a dual's finish, is red
/// under no row: every body handed a finish here, its edges past the box,
/// stops at the copy's edge door first. A body whose faces reach past the
/// box while its edges do not (a sphere cap bulging past a face of the
/// box, its rim inside) would reach it; no fixture at every scalar builds
/// one.
#[test]
fn a_far_body_at_a_duals_finish_refuses_by_its_copys_edge_door() {
    use crate::finish::FindingFamily;
    for (what, base, dual) in [
        (
            "Dual64",
            refused(carried_far::<f64>()),
            refused(carried_far::<Dual64>()),
        ),
        (
            "Dual<Interval>",
            refused(carried_far::<Interval>()),
            refused(carried_far::<DualInterval>()),
        ),
    ] {
        assert!(
            matches!(&base[..], [ValidationError::OutsideSessionBox { .. }]),
            "{what}: the base's gate names the walls: {base:?}"
        );
        assert!(
            matches!(
                &dual[..],
                [ValidationError::EdgeCertification {
                    error: geom_brep::CertifyError::OutsideSessionBox { .. },
                    ..
                }]
            ),
            "{what}: the dual's copy stops on an edge past the box: {dual:?}"
        );
        for finding in base.iter().chain(&dual) {
            assert_eq!(
                finding.family(),
                FindingFamily::SessionBox,
                "{what}: in the session box's family: {finding:?}"
            );
        }
    }
}

/// **A brick built past the session box stops at the edge door at every
/// scalar**, a dual's and its base's alike, so no finish is handed one:
/// the far brick is reached by a move or as an image, never by its doors.
/// Red if a scalar's edge door mints an edge past the box.
#[test]
fn a_brick_past_the_session_box_stops_at_the_edge_door_at_every_scalar() {
    fn stops<T: Decide + AtRestPolicy>() -> String {
        let (p0, p1) = (
            Point3::new(T::zero(), T::zero(), T::from_f64(1e30)),
            Point3::new(T::from_f64(2.0), T::zero(), T::from_f64(1e30)),
        );
        let mut body = Body::<T>::new();
        let seed = body
            .mvfs(p0, geom_brep::FaceSense::ALONG)
            .expect("mvfs has no preconditions");
        match body.mev(
            crate::construction::MevSite::Lone {
                r#loop: seed.r#loop,
            },
            p1,
            crate::test_support_fixtures::line(p0, p1),
            Tol::witness(),
        ) {
            Ok(_) => "builds".to_owned(),
            Err(refused) => format!("{refused:?}"),
        }
    }
    for (what, door) in [
        ("f64", stops::<f64>()),
        ("Dual64", stops::<Dual64>()),
        ("Interval", stops::<Interval>()),
        ("Dual<Interval>", stops::<DualInterval>()),
    ] {
        assert!(
            door.contains("DescriptionUncertified") && door.contains("OutsideSessionBox"),
            "{what}: the edge door refuses the edge past the box: {door}"
        );
    }
}

/// A bolt seated on a plate, two solids of one body, at `T`.
fn seat<T: Decide + AtRestPolicy>() -> Body<T> {
    use crate::test_support_fixtures::{
        FaceGeometry, describe_as_intersections, identity_map, prism_ops,
    };
    let mut body = Body::<T>::new();
    for [(x0, x1), (y0, y1), z] in [
        [(-0.2, 0.2), (-0.2, 0.2), (0.2, 1.2)],
        [(-1.0, 1.0), (-1.0, 1.0), (0.0, 0.2)],
    ] {
        prism_ops(
            &mut body,
            &[(x0, y0), (x1, y0), (x1, y1), (x0, y1)],
            z,
            identity_map::<T>,
            FaceGeometry::Certified,
            tol(),
        );
    }
    describe_as_intersections(&mut body, tol());
    body
}

/// **A dual's finish hands the base the records its builder handed it**:
/// the seat's contact record, read at `f64`, recorded on the same body
/// built at a dual, is the record the finished pair holds
/// (`FinishedBody::records`, the base's). Red with the dual's finish
/// handing the base's finish no records.
#[test]
fn a_duals_finish_keeps_the_records_it_was_handed() {
    let plain = seat::<f64>();
    let groups: std::collections::BTreeMap<crate::SolidKey, u32> =
        plain.solids().map(|(s, _)| s).zip(0..).collect();
    let recorded = crate::record_at_rest(
        &plain,
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        &crate::ContactRecords::default(),
        |records| {
            crate::validate_pseudomanifold(&plain, records, tol())
                .err()
                .unwrap_or_default()
        },
        &|s| groups.get(&s).copied(),
    );
    assert!(
        recorded.findings.is_empty() && !recorded.records.is_empty(),
        "the premise: the seat is recorded: {:?}",
        recorded.findings
    );
    let base = crate::finish::finish(
        crate::Built::of(plain).recording(recorded.records.clone()),
        tol(),
    )
    .expect("the seat finishes at f64");
    let pair = crate::finish::finish(
        crate::Built::of(seat::<Dual64>()).recording(recorded.records.clone()),
        tol(),
    )
    .expect("the seat finishes at Dual64");
    assert_eq!(
        format!("{:?}", crate::FinishedBody::records(&pair)),
        format!("{:?}", crate::FinishedBody::records(&base)),
        "the pair's records are the base's own finish's"
    );
    assert!(
        !crate::FinishedBody::records(&pair).is_empty(),
        "and the record is held"
    );
}

/// The seat's contact records, read at `f64`.
// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
fn seat_records() -> crate::ContactRecords {
    let plain = seat::<f64>();
    let groups: std::collections::BTreeMap<crate::SolidKey, u32> =
        plain.solids().map(|(s, _)| s).zip(0..).collect();
    let recorded = crate::record_at_rest(
        &plain,
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        &crate::ContactRecords::default(),
        |records| {
            crate::validate_pseudomanifold(&plain, records, tol())
                .err()
                .unwrap_or_default()
        },
        &|s| groups.get(&s).copied(),
    );
    assert!(
        recorded.findings.is_empty() && !recorded.records.is_empty(),
        "the premise: the seat is recorded: {:?}",
        recorded.findings
    );
    recorded.records
}

/// **A dual's leaf hands the base the records its builder handed it**,
/// as its finish does. Red with a dual's leaf handing the base's leaf no
/// records.
#[test]
fn a_duals_leaf_keeps_the_records_it_was_handed() {
    let records = seat_records();
    let base = <f64 as AtRestPolicy>::leaf(
        crate::Built::of(seat::<f64>()).recording(records.clone()),
        tol(),
    )
    .expect("the seat leafs at f64");
    let pair = <Dual64 as AtRestPolicy>::leaf(
        crate::Built::of(seat::<Dual64>()).recording(records),
        tol(),
    )
    .expect("the seat leafs at Dual64");
    let held = format!("{:?}", crate::LeafBody::records(&pair));
    assert_eq!(
        held,
        format!("{:?}", crate::LeafBody::records(&base)),
        "the pair's records are the base's own leaf's"
    );
    assert!(!crate::LeafBody::records(&pair).is_empty(), "and held");
}

/// The seat as a `⊔` at `T`: the seat finished with its records, grafted
/// into a gather, and the gather's gate run.
fn gathered_seat<T: Decide + AtRestPolicy>() -> crate::Censused<T> {
    let finished = crate::finish::finish(
        crate::Built::of(seat::<T>()).recording(seat_records()),
        tol(),
    )
    .expect("the seat finishes");
    let mut gather = crate::Assembled::<T>::new();
    gather
        .graft_finished(&finished, None, tol())
        .expect("the graft");
    crate::finish::finish_assembled(gather, tol()).expect("the gather's gate")
}

/// **A dual `⊔` hands its base's gate the records its arrivals carried**:
/// the gathered seat's records at `Dual64` are `f64`'s. Red with the
/// carried records dropped on the way to the base's gate.
#[test]
fn a_duals_gather_hands_its_base_the_carried_records() {
    let base = gathered_seat::<f64>();
    let pair = gathered_seat::<Dual64>();
    let held = format!("{:?}", crate::FinishedBody::records(&pair.body));
    assert_eq!(
        held,
        format!("{:?}", crate::FinishedBody::records(&base.body)),
        "the gather's records are its base's"
    );
    assert!(
        !crate::FinishedBody::records(&pair.body).is_empty(),
        "and the carried record is held"
    );
}

/// Two 1 × 1 × 1 blocks side by side on one floor, sharing the plane
/// x = 1, as two solids of one body at `T`.
fn flush_pair<T: Decide + AtRestPolicy>()
-> (Body<T>, std::collections::BTreeMap<crate::SolidKey, u32>) {
    let mut body = brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    crate::graft_disjoint_all_keyed(
        &mut body,
        &brick::<T>((1.0, 2.0), (0.0, 1.0), (0.0, 1.0), tol()),
    )
    .expect("the graft");
    let groups = body.solids().map(|(s, _)| s).zip(0..).collect();
    (body, groups)
}

/// **A dual's flush is its base's**: two blocks flush on one floor read
/// at `Dual64` as at `f64`, row for row. Red with a dual's flush answering
/// nothing.
#[test]
fn a_duals_flush_is_its_bases() {
    let band = geom_core::Band::linear(tol()).expect("the band");
    let flush = |rows: crate::FlushAtRest| format!("{:?}", (rows.rows, rows.findings));
    let (plain, groups) = flush_pair::<f64>();
    let base =
        <f64 as AtRestPolicy>::flush_at_rest(&plain, &|s| groups.get(&s).copied(), band, tol());
    assert!(
        !base.rows.is_empty(),
        "the premise: the pair is flush at f64"
    );
    let (dual, groups) = flush_pair::<Dual64>();
    let pair =
        <Dual64 as AtRestPolicy>::flush_at_rest(&dual, &|s| groups.get(&s).copied(), band, tol());
    assert_eq!(flush(pair), flush(base), "the dual's flush is the base's");
}
