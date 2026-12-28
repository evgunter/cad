//! **Two like rods end to end record over a box of one's length what they record
//! at each member.** Their walls are one cylinder's, which the surfaces' own
//! reading refuses, so the two faces are asked (`topo`'s
//! `boolean::faces_first`). That reading runs at `f64` alone and declines, and a
//! decline leaves nothing on the record.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::k_stats::{Bracket, Verdict};
use geom_core::sym::with_session;
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point2, Sym, SymBudget, Tol};
use sweep::test_support::prism_at;
use topo::test_support::finished;

/// The verdicts of the intersection of two rods of radius a quarter on one axis,
/// the lower one's top at the other's foot, the upper `0.5 + by` long.
fn intersected<T: topo::AtRestPolicy + Decide + Bounds>(by: T) -> Vec<Verdict> {
    let tol = Tol::witness();
    let k = T::from_f64;
    let quarter = k((PI / 8.0).tan());
    let rod = |z0: f64, length: T, what: &str| {
        let around = [(2.0, 1.5), (1.75, 1.75), (1.5, 1.5), (1.75, 1.25)];
        let around = around.map(|(x, y)| (Point2::new(k(x), k(y)), quarter));
        finished(
            what,
            prism_at::<T>(around.to_vec(), k(z0), length, tol),
            tol,
        )
    };
    let upper = rod(1.5, k(0.5) + by, "the upper rod");
    let lower = rod(1.0, k(0.5), "the lower rod");
    let bracket = Bracket::open();
    let built = topo::intersect(&upper, &lower, tol);
    let log = bracket.finish();
    assert!(built.is_ok(), "{:?}", built.map(|_| ()));
    assert!(log.escalations.is_empty(), "{:?}", log.escalations);
    log.verdicts
}

/// Red where a decline keeps its verdicts: each member holds 48 that the box
/// does not.
#[test]
fn two_like_rods_record_over_a_box_as_their_members_do() {
    // Some readings are off by the width's square, which has to stay under the band.
    let half = 1e-6 * (Tol::witness().eps() / 1e-9).sqrt().min(1.0);
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (over, _) = with_session(budget, || {
        let by = ParamSymbol::new(test_utils::symbol_id("rod_length"));
        let range = Interval::from_bounds(-half, half);
        intersected(Sym::param_over(by, range, -half, half))
    });
    for by in [-half, 0.0, half] {
        let member = intersected(by);
        let parts = member.iter().zip(&over).position(|(a, b)| a != b);
        assert!(
            parts.is_none() && member.len() == over.len(),
            "longer by {by:e}: {} verdicts against {}, apart at {parts:?}",
            member.len(),
            over.len()
        );
    }
}
