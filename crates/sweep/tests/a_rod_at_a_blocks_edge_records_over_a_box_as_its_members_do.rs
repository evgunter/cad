//! **A rod that touches a block at an edge or a corner records over a box of its
//! height what it records at each member.** The rod's rim leaves a face of the
//! block tangent to it, so its side is read one order down, past the slack
//! between the two vertices there: nothing at a member, and over a box not shown
//! to be (`topo`'s `bound_side`, `geom_brep::conic_bend_over`).

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::k_stats::{Bracket, Verdict};
use geom_core::sym::with_session;
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point2, Sym, SymBudget, Tol};
use sweep::test_support::prism_at;
use topo::test_support::finished;

/// A block over `[x0, x1]` by `[y0, y1]` from `z0`, `h` high.
struct Block(([f64; 2], [f64; 2]), f64, f64);

/// A rod of radius a half about `(x, y)` from `z0`, `h` high.
struct Rod((f64, f64), f64, f64);

/// The verdicts of the block less the rod, the rod's foot raised by `by`, or of
/// the rod less the block.
fn less<T: topo::AtRestPolicy + Decide + Bounds>(
    (block, rod): (&Block, &Rod),
    of_the_rod: bool,
    by: T,
) -> Vec<Verdict> {
    let tol = Tol::witness();
    let k = T::from_f64;
    let &Block(([x0, x1], [y0, y1]), z0, h) = block;
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let corners = corners.map(|(x, y)| (Point2::new(k(x), k(y)), k(0.0)));
    let block = prism_at::<T>(corners.to_vec(), k(z0), k(h), tol);
    let block = finished("the block", block, tol);
    let &Rod((x, y), z0, h) = rod;
    let round = [(x + 0.5, y), (x, y + 0.5), (x - 0.5, y), (x, y - 0.5)];
    let round = round.map(|(x, y)| (Point2::new(k(x), k(y)), k((PI / 8.0).tan())));
    let rod = prism_at::<T>(round.to_vec(), k(z0) + by, k(h), tol);
    let rod = finished("the rod", rod, tol);
    let bracket = Bracket::open();
    let built = if of_the_rod {
        topo::subtract(&rod, &block, tol)
    } else {
        topo::subtract(&block, &rod, tol)
    };
    let log = bracket.finish();
    assert!(built.is_ok(), "{:?}", built.map(|_| ()));
    assert!(log.escalations.is_empty(), "{:?}", log.escalations);
    log.verdicts
}

/// Red where whether the slack is nothing is asked of its value: the box hands
/// the cone one side fewer than each member does.
fn records_as_its_members(pair: (&Block, &Rod), of_the_rod: bool) {
    // Some readings are off by the width's square, which has to stay under the band.
    let half = 1e-6 * (Tol::witness().eps() / 1e-9).sqrt().min(1.0);
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (over, _) = with_session(budget, || {
        let by = ParamSymbol::new(test_utils::symbol_id("rod_foot"));
        let range = Interval::from_bounds(-half, half);
        less(pair, of_the_rod, Sym::param_over(by, range, -half, half))
    });
    for by in [-half, 0.0, half] {
        let member = less(pair, of_the_rod, by);
        let parts = member.iter().zip(&over).position(|(a, b)| a != b);
        assert!(
            parts.is_none() && member.len() == over.len(),
            "raised by {by:e}: {} verdicts against {}, apart at {parts:?}",
            member.len(),
            over.len()
        );
    }
}

#[test]
fn a_block_less_a_rod_at_its_edge_records_over_a_box_as_its_members_do() {
    let block = Block(([0.5, 1.0], [1.0, 1.5]), 0.0, 1.0);
    records_as_its_members((&block, &Rod((1.5, 1.5), 0.5, 1.0)), false);
}

#[test]
fn a_rod_less_a_block_at_its_corner_records_over_a_box_as_its_members_do() {
    let block = Block(([1.0, 1.5], [0.0, 1.0]), 0.0, 2.0);
    records_as_its_members((&block, &Rod((0.5, 1.0), 1.0, 0.5)), true);
}
