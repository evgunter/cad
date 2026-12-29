//! **A shell sided by a point whose first ray runs nearly along an edge**
//! of the other operand (`shell_witness`), on the poses of
//! `solid_contain::near_parallel_rows`.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use crate::solid_contain::near_parallel_rows::{MIDDLE, ell, misread};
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
