//! **Delta rows on a dual's pair**: a body that reaches the base's own
//! session-box check at a dual's finish, and the one copy refusal an
//! `Interval` base makes that an `f64` base does not.

use geom_core::{Decide, Dual64, DualInterval, Interval, Tol};

use crate::body::Body;
use crate::props::AtRestPolicy;
use crate::validate::ValidationError;

fn tol() -> Tol {
    Tol::witness()
}

fn refused<T: AtRestPolicy>(body: Body<T>) -> Vec<ValidationError> {
    crate::finish::finish(crate::Built::of(body), tol())
        .map(drop)
        .expect_err("the body is refused")
        .into_findings()
}

/// A cone cap closed by its disk, its apex 0.5 m past the session box's
/// -z wall and its rim (every edge and vertex of it) inside: built at
/// the origin and mapped there raw, nothing asked.
fn apex_past_the_box<T: Decide + AtRestPolicy>() -> Body<T> {
    let (cap, _) = crate::test_support_fixtures::cone_cap_in::<T>(0.5, 1.0, tol());
    let down = geom_core::RigidMotion::translation(geom_core::Vec3::new(
        T::zero(),
        T::zero(),
        T::from_f64(-1000.5),
    ))
    .expect("a translation");
    crate::transform::map_isometry(&cap, &crate::Isometry::Proper(down))
        .expect("the cap maps")
        .body
}

/// **A body past the session box with every edge inside it reaches the
/// base's own box check at a dual's finish**: the cone cap's apex alone
/// is past the wall, so the copy's edge door earns every edge and the
/// refusal is the base gate's `OutsideSessionBox`, the walls named, at
/// `Dual64` and `Dual<Interval>` as at their bases. Red with the base's
/// finish, run from a dual's, skipping the session box.
#[test]
fn an_apex_past_the_box_refuses_at_a_duals_finish_by_its_bases_box_check() {
    let (plain, dual) = (
        refused(apex_past_the_box::<f64>()),
        refused(apex_past_the_box::<Dual64>()),
    );
    assert!(
        plain
            .iter()
            .any(|e| matches!(e, ValidationError::OutsideSessionBox { .. })),
        "the base names the wall: {plain:?}"
    );
    assert_eq!(dual, plain, "Dual64 refuses as f64");
    assert_eq!(
        refused(apex_past_the_box::<DualInterval>()),
        refused(apex_past_the_box::<Interval>()),
        "Dual<Interval> refuses as Interval"
    );
}

/// **An approximating face stops a copy to `Interval` as unfitted, and
/// not a copy to `f64`**: `Interval` holds no offset fit
/// (`AtRestPolicy::offset_fit_lane` is `None` there), so the copy's
/// `ApproxUnfitted` arm is reached at `Dual<Interval>` by any body that
/// holds an approximating surface. Red if `Interval` gains the fit, or
/// the arm is dropped as unreachable.
#[test]
fn an_approximating_face_stops_a_copy_to_interval_as_unfitted() {
    let (body, _) = crate::fixtures::approx_faced_body::<DualInterval>();
    assert!(
        matches!(
            crate::copy_out::copied_out(&body, tol()),
            Err(crate::copy_out::CopyOutError::ApproxUnfitted { .. })
        ),
        "Dual<Interval>: the base holds no fit"
    );
    let (body, _) = crate::fixtures::approx_faced_body::<Dual64>();
    assert!(
        !matches!(
            crate::copy_out::copied_out(&body, tol()),
            Err(crate::copy_out::CopyOutError::ApproxUnfitted { .. })
        ),
        "Dual64: the base holds the fit"
    );
}

/// The cone cap with its two chart rows swapped: each half-edge holds
/// the other's image, which no longer lies along its own edge.
fn rows_swapped<T: Decide + AtRestPolicy>() -> Body<T> {
    let (mut body, _) = crate::test_support_fixtures::cone_cap_in::<T>(0.5, 1.0, tol());
    let refused = crate::finish::complete_in_place(&mut body, tol()).expect("the cap completes");
    assert!(refused.is_empty(), "the cap's rows complete: {refused:?}");
    let keys: Vec<_> = body.pcurves.keys().take(2).collect();
    let [a, b] = keys[..] else {
        panic!("the cap holds two rows: {}", body.pcurves.len())
    };
    let (ra, rb) = (body.pcurves[a].clone(), body.pcurves[b].clone());
    body.pcurves.insert(a, rb);
    body.pcurves.insert(b, ra);
    body
}

/// A brick holding a curve no edge names.
fn orphan_curve<T: Decide + AtRestPolicy>() -> Body<T> {
    let mut body =
        crate::test_support_fixtures::brick::<T>((0.0, 2.0), (0.0, 3.0), (0.0, 5.0), tol());
    let (_, curve) = body.curves.iter().next().expect("a curve");
    let curve = curve.clone();
    body.curves.insert(curve);
    body
}

/// **A dual's finish refuses as its base's on two raw defects**, finding
/// for finding: two chart rows swapped on a cone cap (the dual's own
/// completion and the base's gate read them before the copy's `Row` arm
/// can) and a curve no edge names (tier 1, at the dual's own completion,
/// before any copy), each at `Dual64` and `Dual<Interval>` against `f64`
/// and `Interval`. The copy's `Edge` arm is held against its base by the
/// lifted corner (`over_base_review_rows`), and its `ApproxUnfitted` arm
/// is reached by the approximating face above.
#[test]
fn a_duals_finish_refuses_swapped_rows_and_an_orphan_curve_as_its_base() {
    assert_eq!(
        refused(rows_swapped::<Dual64>()),
        refused(rows_swapped::<f64>()),
        "rows, Dual64"
    );
    assert_eq!(
        refused(rows_swapped::<DualInterval>()),
        refused(rows_swapped::<Interval>()),
        "rows, Dual<Interval>"
    );
    assert_eq!(
        refused(orphan_curve::<Dual64>()),
        refused(orphan_curve::<f64>()),
        "orphan, Dual64"
    );
    assert_eq!(
        refused(orphan_curve::<DualInterval>()),
        refused(orphan_curve::<Interval>()),
        "orphan, Dual<Interval>"
    );
    assert!(
        refused(orphan_curve::<Dual64>())
            .iter()
            .any(|e| matches!(e, ValidationError::OrphanGeometry { .. })),
        "the orphan is tier 1's"
    );
}
