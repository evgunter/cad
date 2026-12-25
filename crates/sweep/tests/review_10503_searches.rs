//! **What stands in the search for copies that may meet**
//! ([`geom_core::k_stats::read_candidate`]), beside the searches that
//! `a_booleans_searches_name_what_stands` reads.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::k_stats::{Bracket, CandidateRead, MarkItem};
use geom_core::{RigidMotion, Tol, Vec3};
use sweep::test_support::{brick, finished};

/// How many candidates `run` leaves standing, by search.
fn standing<R>(run: impl FnOnce() -> R) -> (R, BTreeMap<&'static str, usize>) {
    let bracket = Bracket::open();
    let out = run();
    let mut names = BTreeMap::new();
    for mark in bracket.finish().marks {
        if matches!(mark.item, MarkItem::Named(CandidateRead::Stands, _)) {
            *names.entry(mark.site.name).or_default() += 1;
        }
    }
    (out, names)
}

/// **Copies that touch stand, and one apart from both is not named.** Red
/// where the search of the copies, or that of their faces, answers a pair it
/// did not certify apart clear: no fast row of the suites is.
#[test]
fn a_separation_names_the_copies_it_does_not_part() {
    let tol = Tol::witness();
    let slid = |x: f64| RigidMotion::translation(Vec3::new(x, 0.0, 0.0)).unwrap();
    let unit = (0.0, 1.0);
    let block = finished("a block", brick::<f64>(unit, unit, unit, tol), tol);
    let separation = topo::Separation::of(&block, tol).unwrap();
    let maps = [slid(0.0), slid(1.0), slid(3.0)];
    let (apart, names) = standing(|| separation.apart(&maps));
    assert_eq!(apart, [(0, 2), (1, 2)]);
    let want = [
        ("separation_placed_copies", 1),
        ("separation_placed_faces", 1),
    ];
    assert_eq!(names, BTreeMap::from(want), "the pair that touches, once");
}
