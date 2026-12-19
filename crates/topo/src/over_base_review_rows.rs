//! **Rows on the pair a dual's finish keeps** ([`crate::OverBase`]): its
//! move, the records its finish is handed, and what a refused copy says
//! beside its base.

use geom_core::{Decide, Dual64, DualInterval, Interval, Point3, Tol};

use crate::body::Body;
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::brick;
use crate::validate::ValidationError;

fn tol() -> Tol {
    Tol::witness()
}

fn unit<T: Decide + AtRestPolicy>() -> Body<T> {
    brick::<T>((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), tol())
}

fn finished<T: Decide + AtRestPolicy>() -> T::Finished {
    crate::finish::finish(crate::Built::of(unit::<T>()), tol()).expect("the brick finishes")
}

/// The arenas of a difference line that hold structure or a stored
/// number no certificate is: everything but an edge's and a row's
/// certificate-kind fields, which a move carries and a copy earns.
fn off_certificates(lines: Vec<String>) -> Vec<String> {
    lines
        .into_iter()
        .filter(|line| !(line.starts_with("curves") || line.starts_with("pcurves")))
        .collect()
}

/// **A moved pair's base is still its dual body's copy**: the base's move
/// and the dual body's map are two calls, and the pair's premise (the
/// dual body's base values are the body its base finished) holds after a
/// move only while both ran with one isometry. Red with the dual body
/// left unmoved beside the moved base (`OverBase::moved_by`).
fn moved_pair_is_its_copy<S>()
where
    S: Decide + AtRestPolicy,
    S::Value: AtRestPolicy + geom_core::CertifiedEnclosure,
    S::Finished: core::ops::Deref<Target = Body<S>>,
{
    let pair = finished::<S>();
    let by = geom_core::RigidMotion::translation(geom_core::Vec3::new(
        S::from_f64(3.0),
        S::from_f64(-1.0),
        S::from_f64(0.5),
    ))
    .expect("a translation");
    let moved = crate::FinishedBody::moved(&pair, &by, tol()).expect("the move is in the box");
    let copy = crate::copy_out::copied_out::<S>(&moved, tol()).expect("the moved body copies");
    let base = finished::<S::Value>();
    let base_by = geom_core::RigidMotion::translation(geom_core::Vec3::new(
        <S::Value as geom_core::Real>::from_f64(3.0),
        <S::Value as geom_core::Real>::from_f64(-1.0),
        <S::Value as geom_core::Real>::from_f64(0.5),
    ))
    .expect("a translation");
    let base_moved =
        crate::FinishedBody::moved(&base, &base_by, tol()).expect("the base's move is in the box");
    assert_eq!(
        off_certificates(crate::copy_out::stored_differences::<S::Value, S::Value>(
            &copy,
            &base_moved
        )),
        Vec::<String>::new(),
        "the moved dual body copies out to the base's own moved brick"
    );
}

#[test]
fn a_moved_pairs_dual_body_copies_out_to_its_bases_moved_body() {
    moved_pair_is_its_copy::<Dual64>();
    moved_pair_is_its_copy::<DualInterval>();
}

fn refused<T: AtRestPolicy>(body: Body<T>) -> Vec<ValidationError> {
    crate::finish::finish(crate::Built::of(body), tol())
        .map(drop)
        .expect_err("the body is refused")
        .into_findings()
}

/// A brick with one vertex's point lifted 0.25 off its three edges'
/// carriers: a defect the copy-out stops on (its first edge), and the
/// base's validator reads at every edge and face it touches.
fn lifted_corner<T: Decide + AtRestPolicy>() -> Body<T> {
    let mut body = unit::<T>();
    let (point, _) = body.points.iter().next().expect("a brick has points");
    let at = body.points[point];
    body.points[point] = Point3::new(at.x, at.y, at.z + T::from_f64(0.25));
    body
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

/// **A refused copy's finding is one the base's validator makes of the
/// same defect**, though not every one: the copy stops on the first
/// record its base does not earn, where the base's gate reads on (at the
/// lifted corner, three edges and a face against the copy's one edge).
/// Red with a copy's arm mapped to a finding the base does not make.
#[test]
fn a_refused_copys_finding_is_among_its_bases() {
    for (what, base, dual) in [
        (
            "Dual64",
            refused(lifted_corner::<f64>())
                .iter()
                .map(|f| format!("{f:?}"))
                .collect::<Vec<_>>(),
            refused(lifted_corner::<Dual64>())
                .iter()
                .map(|f| format!("{f:?}"))
                .collect::<Vec<_>>(),
        ),
        (
            "Dual<Interval>",
            refused(lifted_corner::<Interval>())
                .iter()
                .map(|f| format!("{f:?}"))
                .collect::<Vec<_>>(),
            refused(lifted_corner::<DualInterval>())
                .iter()
                .map(|f| format!("{f:?}"))
                .collect::<Vec<_>>(),
        ),
    ] {
        assert!(!dual.is_empty(), "{what}: refused");
        for finding in &dual {
            assert!(
                base.contains(finding),
                "{what}: {finding} is not among the base's {base:?}"
            );
        }
    }
}
