//! **The rim door at the certified scalar** — the interval twin of
//! `rim_of_rows`' order and end-to-end rows: the door reads keys and
//! decides nothing, so at `Interval` it must answer the `f64` lane's
//! rim exactly — the same arcs, in the same order — and that answer
//! must carve.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Interval, Real, Tol};
use sweep::blend::build::fillet_edges;
use sweep::test_support::keyed::{waisted, waisted_at};
use sweep::test_support::waisted_rims::{BASE, TOP, WAIST};
use topo::query::rim_of;
use topo::validate_geometric;

#[test]
fn the_rim_door_answers_identically_at_the_certified_scalar_and_the_answer_carves() {
    let tol = Tol::witness();
    let source = waisted_at::<Interval>(tol);
    let plain = waisted(tol);

    for (name, v) in [
        ("the concave waist", WAIST),
        ("the convex base", BASE),
        ("the convex top", TOP),
    ] {
        let seed = source.rim_seed(0, v);
        let rim = rim_of(&source.body, seed)
            .unwrap_or_else(|e| panic!("{name}: one rim at the certified scalar, got {e}"));
        assert_eq!(rim.len(), 1, "{name} is one closed edge");
        assert_eq!(rim[0], seed, "{name}: the seed comes first");

        // The same body at `f64` mints its arenas through the same doors
        // in the same order, so the two lanes name the same keys.
        let twin_seed = plain.rim_seed(0, v);
        assert_eq!(twin_seed, seed, "{name}: the two lanes seed on one key");
        assert_eq!(
            rim_of(&plain.body, twin_seed).expect("the f64 lane's rim"),
            rim,
            "{name}: the certified lane's rim is the f64 lane's rim"
        );
    }

    let rim = source.rim(0, WAIST);
    let out = fillet_edges(
        &sweep::test_support::at_rest(&source.body, tol),
        &rim,
        Interval::from_f64(0.05),
        tol,
    )
    .unwrap_or_else(|e| panic!("the door's answer carves at Interval, got {e:?}"));
    assert_eq!(out.band_faces.len(), 1, "one annulus band");
    validate_geometric(&out.body, tol).unwrap_or_else(|e| panic!("tier-3 valid, got {e:?}"));
}
