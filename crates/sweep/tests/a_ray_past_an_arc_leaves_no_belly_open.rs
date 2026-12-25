//! **A rod and a quarter ball on its cap leave no belly open over a box.**
//!
//! The ball's flat side stands in the plane of the rod's axis, and the union
//! places points of the rod's far end and of its middle against it by a test
//! ray along the cap. The ray's line grazes the circle that the side's quarter
//! arc is part of where such a point is one radius below the rim: the middle
//! of a rod two long, and the end of a rod one long. The arc is on the other
//! side of the ray, so its answer rests on none of that
//! (`geom_brep::EdgeFacePose::Clearance`).

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::sym::with_session;
use geom_core::{Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol};
use sweep::{Revolution, test_support::revolved_about_y_at};
use topo::test_support::finished;

type Boxed = Sym<Interval>;

/// The rod about `y` from the cap at `0` down to `deep`, united with a quarter
/// of the unit ball on the cap: the bellies left open.
fn bellies_open(deep: Boxed) -> usize {
    let tol = Tol::witness();
    let k = Boxed::from_f64;
    let turned = |what: &str, outline: Vec<(Boxed, Boxed, f64)>, turn| {
        let outline = outline
            .into_iter()
            .map(|(x, y, bulge)| (Point2::new(x, y), k(bulge)))
            .collect();
        finished(what, revolved_about_y_at(outline, turn, tol), tol)
    };
    let (zero, one) = (k(0.0), k(1.0));
    let rod = turned(
        "the rod",
        vec![
            (zero, deep, 0.0),
            (one, deep, 0.0),
            (one, zero, 0.0),
            (zero, zero, 0.0),
        ],
        Revolution::Full,
    );
    let ball = turned(
        "the quarter ball",
        vec![
            (zero, zero, 0.0),
            (one, zero, (PI / 8.0).tan()),
            (zero, one, 0.0),
        ],
        Revolution::Partial(k(PI / 2.0)),
    );
    let bracket = geom_core::k_stats::Bracket::open();
    topo::union(&rod, &ball, tol).unwrap_or_else(|e| panic!("the union builds: {e:?}"));
    bracket
        .finish()
        .escalations
        .iter()
        .filter(|e| e.source.predicate == Some(geom_brep::EdgeFacePose::BellyGraze.erased()))
        .count()
}

#[test]
fn a_rod_and_a_quarter_ball_leave_no_belly_open_at_any_length() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for length in [2.0, 1.0, 2.1] {
        let half = 1e-6;
        let (open, _) = with_session(budget, || {
            bellies_open(Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("deep")),
                Interval::from_bounds(-length - half, -length + half),
                -length - half,
                -length + half,
            ))
        });
        assert_eq!(open, 0, "a rod {length} long, within {half}");
    }
}
