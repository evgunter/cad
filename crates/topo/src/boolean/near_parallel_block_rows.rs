//! **A shell sided by a point whose first ray runs nearly along an edge**
//! of the other operand (`shell_witness`), on the poses of
//! `solid_contain::near_parallel_rows`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::solid_contain::near_parallel_rows::{MIDDLE, ell, misread, past_a_wedges_edge};
use crate::test_support::finished;
use crate::test_support_fixtures::{brick, describe_as_intersections};
use geom_core::{Band, Tol};

/// **A block a metre and a half from a prism is kept by their union, and
/// by the block less the prism.** An uncut shell is sided by one of its
/// vertices (`boolean::shell_witness`), here a point whose first ray runs
/// nearly along an edge of the prism.
///
/// Red where that edge is met on the lower end of the gap alone, at ε 1e-9
/// and at the least ε: the block is read inside the prism, and both results
/// lose it. At 1e-6 it holds nothing of the defect.
#[test]
fn a_block_beside_a_prism_is_not_lost_from_their_boolean() {
    let tol = Tol::witness();
    for (turn, q) in misread(Band::linear(tol).unwrap().zero()) {
        let mut prism = ell(MIDDLE, turn, tol);
        describe_as_intersections(&mut prism, tol);
        let prism = finished("the prism", prism, tol);
        let [x, y, z] = q.map(|at| (at - 0.1, at));
        let mut block = brick::<f64>(x, y, z, tol);
        describe_as_intersections(&mut block, tol);
        let block = finished("the block", block, tol);
        for (what, built, want) in [
            ("joined", super::union(&prism, &block, tol), 2),
            ("less the prism", super::subtract(&block, &prism, tol), 1),
        ] {
            let built = built.unwrap();
            let solids = built.body().map_or(0, |b| b.body.solids().count());
            assert_eq!(solids, want, "{what}, {q:?}");
        }
    }
}

/// Solids lost from the Booleans of `draws` thin wedges, a corner of each up
/// to `far` metres from the origin along each axis, and a 0.1 m block clear
/// of each, a corner at a point whose first ray runs nearly along the wedge's
/// sharp edge: how many were built, and how many of those lost a solid.
fn blocks_past_a_wedges_edge(seed: u64, draws: usize, far: f64) -> [usize; 2] {
    let tol = Tol::witness();
    let mut rng = test_utils::fuzz::Rng::from_seed(seed);
    let mut read = [0; 2];
    for _ in 0..draws {
        let (mut wedge, q, outside) = past_a_wedges_edge(&mut rng, far, tol);
        // One of the wedge's planes stands between it and the whole block.
        if outside < 0.18 {
            continue;
        }
        describe_as_intersections(&mut wedge, tol);
        let wedge = finished("the wedge", wedge, tol);
        let [x, y, z] = q.map(|at| (at - 0.1, at));
        let mut block = brick::<f64>(x, y, z, tol);
        describe_as_intersections(&mut block, tol);
        let block = finished("the block", block, tol);
        let solids = [
            super::union(&wedge, &block, tol),
            super::subtract(&block, &wedge, tol),
        ]
        .map(|built| built.unwrap().body().map_or(0, |b| b.body.solids().count()));
        read[0] += 1;
        read[1] += usize::from(solids != [2, 1]);
    }
    read
}

/// **A block clear of a thin wedge is kept by their union, and by the block
/// less the wedge**, the wedge's faces crossed closer together by the ray
/// that sides the block than either crossing is placed along it.
///
/// Red at the least ε where the two are ordered by their advances: the block
/// reads inside the wedge, and both results lose it with no refusal.
#[test]
fn a_block_beside_a_thin_wedge_is_not_lost_from_their_boolean() {
    let [built, lost] = blocks_past_a_wedges_edge(5, 120, 300.0);
    println!("{built} built, {lost} lost a solid");
    assert!(built > 40, "{built}");
    assert_eq!(lost, 0, "of {built}");
}
