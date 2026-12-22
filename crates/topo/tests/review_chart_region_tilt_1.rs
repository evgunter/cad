//! Review probe (PR 9751, reviewer 1): two copies of a full-period
//! cylinder wall, declared one carrier. At a zero-width box every datum
//! is the f64's, so a replay there records what the f64 build records
//! (ERROR-DESIGN E6). Red where it does not.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use geom_core::k_stats::Bracket;
use geom_core::{Band, Interval, Sym, Tol};
use topo::test_support::{CylFrame, cyl_wall_sheet};
use topo::{Body, CarrierPremise, glued_pair_overlap};

type Read = (String, Vec<String>, Vec<String>);

macro_rules! read {
    ($t:ty, $label:expr, $u:expr) => {{
        let make = || {
            let mut b = Body::<$t>::new();
            let f = cyl_wall_sheet(&mut b, CylFrame::canonical(1.0), $u, (0.0, 1.0), Tol::witness());
            (b, f)
        };
        let ((a, fa), (b, fb)) = (make(), make());
        let bracket = Bracket::open();
        let got = glued_pair_overlap(&a, fa, &b, fb, CarrierPremise::Decided, Band::linear(Tol::witness()).unwrap());
        let log = bracket.finish();
        let v: Vec<String> = log.verdicts.iter().map(|v| format!("{}:{:?}", v.predicate, v.sign)).collect();
        let e: Vec<String> = log.escalations.iter().map(|e| format!("{:?}", e.source.predicate)).collect();
        println!("PROBE {}: {got:?}\n   verdicts={v:?}\n   escalations={e:?}", $label);
        let r: Read = (format!("{got:?}"), v, e);
        r
    }};
}

#[test]
fn a_full_wall_pair_logs_alike_at_a_zero_width_box() {
    let mut parted = Vec::new();
    for (what, u) in [("arc", (0.2, 1.2)), ("full", (0.0, core::f64::consts::TAU))] {
        let f = read!(f64, format!("f64 {what}"), u);
        let i = read!(Interval, format!("Interval {what}"), u);
        let budget = geom_core::sym::SymBudget { max_terms: 256, max_degree: 16 };
        let (s, _) = geom_core::sym::with_session(budget, || read!(Sym<Interval>, format!("Sym {what}"), u));
        if i != f { parted.push(format!("Interval {what}")); }
        if s != f { parted.push(format!("Sym {what}")); }
    }
    assert!(parted.is_empty(), "{parted:?}");
}
