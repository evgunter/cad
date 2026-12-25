//! **Review probe, F65 (`runs_along_whole`)**: a box whose places cannot be
//! put in order certifies that an edge is covered along its whole length,
//! where a member of the box has a gap.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom_core::{Band, Interval, ParamSymbol, Sym, SymBudget, Tol};

use crate::loop_crossing_rows::outlined_through;
use crate::props::AtRestPolicy;

type Verdicts = Vec<(String, String)>;

/// The long edge `[0, 10]` with, on its line, `C = [4.4, 6.6]`,
/// `B = [z, 10]` and `A = [0, x]`: whether it is covered by the three, asked
/// in that order; whether anything is left open on the record; and the
/// record's verdicts.
fn covered<T: AtRestPolicy>(x: T, z: T) -> (bool, bool, Verdicts) {
    let f = T::from_f64;
    let o = f(0.0);
    let outline = [
        (o, o),
        (f(10.0), o),
        (z, o),
        (f(5.0), f(3.0)),
        (f(6.6), o),
        (f(4.4), o),
        (f(3.0), f(3.0)),
        (x, o),
    ];
    let (body, _, edges) = outlined_through(&outline);
    let band = Band::linear(Tol::witness()).unwrap();
    let others = [4, 1, 7].map(|i: usize| edges[i]);
    let (read, record) = geom_core::k_stats::detached(|| {
        crate::census::runs_along_whole(&body, edges[0], &others, band)
    });
    let record = record.recorded();
    let said = (record.verdicts.iter())
        .map(|v| (format!("{:?}", v.predicate), format!("{:?}", v.sign)))
        .collect();
    (read, !record.escalations.is_empty(), said)
}

/// **A box does not say that an edge is covered where a member has a gap**
/// (ledger row F65, `LoopTurnRead::Along`). `A` ends at `x` in `[4, 6]` and
/// `B` starts at `z` in `[5, 5.5]`; at `x = 4` nothing lies on the edge
/// between 4 and 4.4. Red at 01522054ca: the box cannot order `x` against
/// `z`, keeps `4.4, z, x, 6.6`, and never asks between `x` and `4.4`.
#[test]
fn a_box_is_not_covered_where_a_member_has_a_gap() {
    let gap = covered::<f64>(4.0, 5.2);
    let nominal = covered::<f64>(5.0, 5.25);
    assert!(!gap.0 && nominal.0, "the members");
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let (boxed, _) = geom_core::sym::with_session(budget, || {
        let p = |name: &str, lo: f64, hi: f64| {
            Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id(name)),
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            )
        };
        covered(p("x", 4.0, 6.0), p("z", 5.0, 5.5))
    });
    println!("the box: covered {}, open {}", boxed.0, boxed.1);
    println!("its verdicts are the nominal's: {}", boxed.2 == nominal.2);
    println!("the box's {:?}\nthe nominal's {:?}", boxed.2, nominal.2);
    assert!(
        !boxed.0 || boxed.1,
        "the box certifies cover, and its member x = 4 has a gap"
    );
}
