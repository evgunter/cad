//! **A dual build's body, copied out to its base scalar, is the plain
//! build's body** (`topo::copy_out`): a box, a Boolean's result and a
//! filleted box, each built at `Dual64` and at `f64`. The copy stores
//! every number the plain build stores, bit for bit, and finishes at
//! `f64` to the plain build's finished body.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Decide, Dual64, Tol};
use topo::FinishedBody as _;
use topo::{Body, query};

fn boxed<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    sweep::test_support::cube(1.0, Tol::witness())
}

fn unioned<T: Decide + geom_core::Bounds + topo::AtRestPolicy>() -> Body<T> {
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

fn filleted<T: Decide + geom_core::Bounds + topo::AtRestPolicy>() -> Body<T> {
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
    let before = topo::finishes_on_this_thread();
    let copy = topo::finish(topo::Built::of(copy), tol)
        .unwrap_or_else(|e| panic!("{name}: the copy finishes at f64: {e:?}"));
    assert_eq!(
        topo::finishes_on_this_thread() - before,
        1,
        "{name}: one finish"
    );
    let plain = topo::finish(topo::Built::of(plain.clone()), tol).expect("the plain body finishes");
    let differ = topo::copy_out::stored_differences(&copy, &plain);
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
