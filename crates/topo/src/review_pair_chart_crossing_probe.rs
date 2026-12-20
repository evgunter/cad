//! Review probe (PR 9639): the PR's `tilted` brick at `Sym<Interval>`,
//! its cap height over a box whose low member touches or crosses the floor
//! (at a moving corner where tilted). Built directly, so no profile check
//! filters it. Any `Embedded` here is a crossing family certified.

use super::*;
use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};

fn ask(lo: f64, hi: f64, tilt: (f64, f64)) -> String {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the witness band");
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        let top = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("review_tilted_cap_top")),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        );
        let body = tilted(top, tilt, false, tol);
        let geometric = match crate::geometric(&body, tol) {
            Ok(g) => g,
            Err(e) => return format!("tier 3: {e:?}"),
        };
        let faces = body.faces().map(|(k, _)| k).collect();
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        };
        format!("{:?}", embedded(&geometric, faces, band, budgets).verdict)
    })
    .0
}

#[test]
fn review_a_tilted_brick_whose_cap_meets_its_floor_at_some_member_is_never_embedded() {
    let eps = Tol::witness().eps();
    let mut wrong = Vec::new();
    for tilt in TILTS {
        // The cap's lowest point over the unit square, at the cap's top = 0.
        let low = [0.0f64, tilt.0, tilt.1, tilt.0 + tilt.1]
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        let touch = -low;
        let families = [
            ("control", touch + 0.5, touch + 0.9, false),
            ("touch at the low member", touch, touch + 0.4, true),
            ("cross by 3 eps at the low member", touch - 3.0 * eps, touch + 0.4, true),
            ("cross deep at the low member", touch - 0.1, touch + 0.3, true),
            ("within the band at the low member", touch + 3.0 * eps, touch + 0.4, false),
        ];
        for (name, lo, hi, meets) in families {
            let out = ask(lo, hi, tilt);
            println!("{tilt:?} {name} [{lo}, {hi}]: {out}");
            if meets && out == format!("{:?}", Embedding::Embedded) {
                wrong.push(format!("{tilt:?} {name}"));
            }
        }
    }
    assert!(wrong.is_empty(), "a meeting family read Embedded: {wrong:?}");
}
