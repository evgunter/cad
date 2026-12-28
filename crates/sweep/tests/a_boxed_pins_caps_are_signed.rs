//! **A pin whose height or radius runs over a box is embedded, turned or
//! not.** Its caps are signed off its wall at the edge they share by what
//! tier 3 holds of the edge: its distance from the cap's plane, and the wall's
//! image of it from the edge. Over the family the symbolic tier proves both
//! zero, while the wall's height over the cap reads as wide as the family
//! moves, at every size of cell (`topo::injective`'s `Rests`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Interval, ParamSymbol, Point2, Real, RigidMotion, Sym, SymBudget, SymRules, Tol, UnitVec3,
};
use profile::{Profile, RawLoop, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

type Boxed = Sym<Interval>;

/// `centre`, over `± half` where `half` is no zero.
fn over(name: &str, centre: f64, half: f64) -> Boxed {
    if half == 0.0 {
        return Boxed::from_f64(centre);
    }
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(centre - half, centre + half),
        centre - half,
        centre + half,
    )
}

/// **Each pin is embedded with no pair split**: radius `0.5` or height `2`
/// over `± 1000 ε`, upright and turned about `x` by 0.3 and by an eighth of a
/// turn. Red without tier 3's two numbers: every one but the upright pin over
/// its radius spends the pair budget.
#[test]
fn a_boxed_pin_is_embedded_turned_or_not() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("a band");
    let half = 1e3 * tol.eps();
    for turn in [0.0, 0.3, core::f64::consts::FRAC_PI_4] {
        for (what, r, h) in [("radius", half, 0.0), ("height", 0.0, half)] {
            let budget = SymBudget {
                max_terms: 4096,
                max_degree: 128,
            };
            with_session_rules(budget, SymRules::shipped(), || {
                let c = Boxed::from_f64;
                let r = over("radius", 0.5, r);
                let frame = RigidMotion::rotation(UnitVec3::exact_x(), c(turn)).expect("a turn");
                let rim = RawLoop::new([(
                    Point2::new(r, c(0.0)),
                    profile::Segment::Arc(geom_core::Arc2 {
                        centre: Point2::new(c(0.0), c(0.0)),
                        radius: r,
                        sweep: c(core::f64::consts::TAU),
                    }),
                )]);
                let disc = Profile::new(SketchPlane::from_frame(frame), vec![rim])
                    .validate(tol)
                    .expect("the disc");
                let along = Extrusion::straight(over("height", 2.0, h), ExtrudeSide::Along);
                let pin = extrude(&disc, along, tol).expect("the pin builds").body;
                let pin = topo::take::<Boxed>(&Arc::new(pin), tol).expect("the pin finishes");
                let report = topo::clearance::embedded(
                    &pin.geometric(),
                    pin.faces().map(|(f, _)| f).collect(),
                    band,
                    Budgets {
                        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: 2048,
                    },
                );
                assert!(
                    matches!(report.verdict, Embedding::Embedded) && report.receipt.splits == 0,
                    "{what}, turned {turn}: {:?} after {} splits",
                    report.verdict,
                    report.receipt.splits
                );
            });
        }
    }
}
