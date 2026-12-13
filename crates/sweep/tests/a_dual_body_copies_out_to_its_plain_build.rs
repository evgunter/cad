//! **A dual build's body, copied out to its base scalar, is the plain
//! build's body** (`topo::copy_out`): a box, a Boolean's result and a
//! filleted box, each built at `Dual64` and at `f64`. The copy stores
//! every number the plain build stores, bit for bit, certificates
//! included, and finishes at `f64` to the plain build's finished body,
//! its facts and certificate of sign included.
//!
//! The three-body row is red with the copy's arena refill dropped (keys
//! at version 1), its row loop dropped, a point moved one ulp, or a
//! scalar crossed doubled.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Decide, Dual64, Tol};
use topo::FinishedBody as _;
use topo::{Body, query};

pub(crate) fn boxed<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    sweep::test_support::cube(1.0, Tol::witness())
}

pub(crate) fn unioned<T: Decide + geom_core::Bounds + topo::AtRestPolicy>() -> Body<T> {
    let tol = Tol::witness();
    let a = sweep::test_support::at_rest(
        &sweep::test_support::brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
        tol,
    );
    let b = sweep::test_support::at_rest(
        &sweep::test_support::brick::<T>((0.5, 1.5), (0.25, 0.75), (0.25, 1.5), tol),
        tol,
    );
    match topo::boolean::union(&a, &b, tol).expect("the union") {
        topo::boolean::BooleanResult::Body(b) => b.body.into_body(),
        topo::boolean::BooleanResult::Empty => panic!("the union is not empty"),
    }
}

pub(crate) fn filleted<T: Decide + geom_core::Bounds + topo::AtRestPolicy>() -> Body<T> {
    let tol = Tol::witness();
    let cube = boxed::<T>();
    let edges = query::all_edges(&cube);
    sweep::blend::fillet_edges(
        &sweep::test_support::at_rest(&cube, tol),
        &edges[..1],
        T::from_f64(0.125),
        tol,
    )
    .expect("the filleted cube")
    .body
    .into_body()
}

fn copies_out(name: &str, dual: &Body<Dual64>, plain: &Body<f64>) {
    let tol = Tol::witness();
    let copy = topo::copy_out::copied_out(dual, tol)
        .unwrap_or_else(|e| panic!("{name}: the dual body copies out: {e:?}"));
    let differ = topo::copy_out::stored_differences(&copy, plain);
    assert!(
        differ.is_empty(),
        "{name}: the copy stores the plain body's numbers: {differ:?}"
    );
    // Beside the typed comparison, which walks numbers through the map
    // under test, one that does not: `Debug`, against the plain body's
    // own copy, whose arenas are rebuilt alike (a vacated slot's version
    // and the free list's order are the copy's own).
    let own = topo::copy_out::copied_out(plain, tol).expect("the plain body copies out");
    assert_eq!(
        format!("{copy:?}"),
        format!("{own:?}"),
        "{name}: the copy prints as the plain body's own copy"
    );
    let before = topo::finishes_on_this_thread();
    let copy = topo::finish(topo::Built::of(copy), tol)
        .unwrap_or_else(|e| panic!("{name}: the copy finishes at f64: {e:?}"));
    assert_eq!(
        topo::finishes_on_this_thread() - before,
        1,
        "{name}: one finish"
    );
    let plain = topo::finish(topo::Built::of(plain.clone()), tol).expect("the plain body finishes");
    let differ = copy.finished_differences(&plain);
    assert!(
        differ.is_empty(),
        "{name}: the finished copy is the plain finished body: {differ:?}"
    );
}

#[test]
fn three_dual_bodies_copy_out_to_their_plain_builds() {
    copies_out("a box", &boxed::<Dual64>(), &boxed::<f64>());
    copies_out("a union", &unioned::<Dual64>(), &unioned::<f64>());
    copies_out("a filleted box", &filleted::<Dual64>(), &filleted::<f64>());
}

/// **No certificate survives the copy**: a brick turned by a motion
/// carries every certificate its build made, as data
/// (`topo::transform_rigid`), and its copy at its own scalar derives
/// each for the edge as it stands. The two differ in certificate-kind
/// fields and nowhere else. Red with a copy that carries an edge as it
/// is where the scalar is its own value channel (no field differs), and
/// with a point moved one ulp in the copy. A row carried as it is stays
/// green here; `review_copy_out_differential`'s
/// `a_moved_bodys_rows_are_derived_again` holds that.
#[test]
fn a_carried_certificate_does_not_survive_the_copy() {
    use geom_core::{Affine3, Mat3, Vec3};
    let tol = Tol::witness();
    let brick = sweep::test_support::brick::<f64>((0.0, 1.0), (0.0, 2.0), (0.0, 3.0), tol);
    let (s, c) = (0.3f64.sin(), 0.3f64.cos());
    let turn = Affine3::from_parts(
        Mat3::from_cols(
            Vec3::new(c, s, 0.0),
            Vec3::new(-s, c, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
        Vec3::new(0.25, -0.5, 1.0),
    );
    let motion = geom_core::test_support::rigid(&turn, tol);
    let moved = topo::transform_rigid(&brick, &motion).expect("the brick moves");
    let copy = topo::copy_out::copied_out(&moved, tol).expect("the moved brick copies out");
    let differ = topo::copy_out::stored_differences(&copy, &moved);
    assert!(
        differ.iter().any(|d| d.ends_with(": certificate")),
        "a carried certificate is derived again: {differ:?}"
    );
    assert!(
        differ.iter().all(|d| d.ends_with(": certificate")
            || d.ends_with(": locus")
            || d.ends_with(": support")),
        "nothing but a certificate differs: {differ:?}"
    );
}
