//! **A cone's rim beside a ring, over a box wider than the rim's window on
//! the torus, is not cut to the floor.** The rim leaves the union one window
//! there whose touch the box cannot settle, and whose middle may be a meeting
//! on the ring's face, so no halving can clear it
//! (`topo::boolean::carrier_touch`). Red where no window ends at its middle:
//! the walk then halves this one into 511 pieces, and places each on the torus
//! over the symbolic scalar. How many pieces a window takes is counted where
//! its walk is called alone, in `topo`'s
//! `a_window_on_the_face_is_held_at_its_first_piece`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Bracket;
use geom_core::{
    Affine3, Interval, ParamSymbol, Point2, Real as _, Sym, SymBudget, Tol, Vec3, sym,
};
use sweep::test_support::{finished, revolved_about_y_at};
use topo::{Body, transform_rigid, union};

type Boxed = Sym<Interval>;

/// The body that the outline `points`, each with its arc to the next, turns
/// out about `y`.
fn turned(points: &[(f64, f64, f64)]) -> Body<Boxed> {
    let l = Boxed::from_f64;
    let points = points
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(l(x), l(y)), l(bulge)));
    revolved_about_y_at(points.collect(), sweep::Revolution::Full, Tol::witness())
}

#[test]
fn a_window_a_box_cannot_settle_is_not_cut_to_the_floor() {
    let (tol, half) = (Tol::witness(), 1e-3);
    let budget = SymBudget {
        max_degree: 24,
        max_terms: 4096,
    };
    let (middles, got) = sym::with_session(budget, || {
        let ring = finished("a ring", turned(&[(0.75, 0.0, 1.0), (1.25, 0.0, 1.0)]), tol);
        let mut cone = turned(&[
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (0.3, 0.7, 0.0),
            (0.0, 0.7, 0.0),
        ]);
        cone.merge_coplanar_faces(tol)
            .expect("its caps are one face each");
        let slide = Sym::param_over(
            ParamSymbol::new(7),
            Interval::from_bounds(-half, half),
            -half,
            half,
        );
        let l = Boxed::from_f64;
        let by = Affine3::translation(Vec3::new(l(1.9) + slide, l(0.05), l(0.9)));
        let by = geom_core::test_support::rigid(&by, tol);
        let cone = finished("a cone", transform_rigid(&cone, &by).unwrap(), tol);
        let bracket = Bracket::open();
        let got = union(&ring, &cone, tol).map(|_| ());
        let read = bracket.finish();
        let verdicts = read.verdicts.iter().map(|v| v.predicate);
        let asked = verdicts.chain(read.escalations.iter().map(|e| e.predicate()));
        let middles = asked
            .filter(|name| format!("{name:?}").contains("CarrierTouchRead::MiddleClear"))
            .count();
        (middles, format!("{got:?}"))
    })
    .0;
    println!("{middles} middles: {got:.60}");
    assert!(middles > 0, "no window was stopped at its middle: {got}");
}
