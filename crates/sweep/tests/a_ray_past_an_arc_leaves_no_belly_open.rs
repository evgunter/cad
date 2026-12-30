//! **A rod and a quarter ball on its cap leave nothing open over a box.**
//!
//! The ball's flat side stands in the plane of the rod's axis, and the union
//! places the middle of an edge of the rod against it by a test ray along the
//! cap. On a rod two long that point is one radius below the rim, so the ray's
//! line grazes the circle that the side's quarter arc is part of. The arc
//! itself is a radius away, so the answer rests on none of that
//! (`geom_brep::EdgeFacePose::Clearance`).

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::sym::with_session;
use geom_core::{Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol};
use sweep::{Revolution, test_support::revolved_about_y_at};
use topo::test_support::finished;

type Boxed = Sym<Interval>;

/// The rod about `y` from the cap at `0` down to `deep`, united with a quarter
/// of the unit ball on the cap: the questions left open.
fn left_open(deep: Boxed) -> Vec<geom_core::Predicate> {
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
    let open = bracket.finish().escalations;
    open.iter().map(|e| e.source.predicate).collect()
}

/// Two long within a tenth of a millimetre, where the ray grazes at a member of
/// the box and at no other. Red where the whole circle's belly is asked ahead of
/// the arc's own heights: that one is left open.
///
/// **The width goes with `√ε`, and why.** The rod's wall and the ball's flat side
/// touch at a corner, and the sweep asks whether the two are apart along the line
/// between their middles, which turns with the rod's length. They overlap there by
/// the sweep's pad at every member. Over the box each side's range is the greatest
/// or least of several of its cover's terms, which do not cancel between the two,
/// so the reading is out by the square of the width. Past about `√ε` that leaves
/// it open: a wider leaf is split, and no answer is wrong for it.
#[test]
fn a_rod_two_long_and_a_quarter_ball_leave_nothing_open() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let half = 1e-4 * (Tol::witness().eps() / 1e-9).sqrt().min(1.0);
    let (lo, hi) = (-2.0 - half, -2.0 + half);
    let (open, _) = with_session(budget, || {
        let deep = ParamSymbol::new(test_utils::symbol_id("deep"));
        let over = Interval::from_bounds(lo, hi);
        left_open(Sym::param_over(deep, over, lo, hi))
    });
    assert!(open.is_empty(), "a rod two long, within {half}: {open:?}");
}
