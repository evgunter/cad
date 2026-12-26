//! **A prism whose wall touches a block's side records over a box of its length
//! what it records at each member.** The faces' run off the line of touch is an
//! enclosure there, so the tangent table is read at both its ends, and a member
//! has one run (`topo`'s `contact_verify::at_both_ends`).

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::k_stats::{Bracket, Verdict};
use geom_core::sym::with_session;
use geom_core::{
    Affine3, Bounds, Decide, Interval, ParamSymbol, Point2, Point3, RigidMotion, Sym, SymBudget,
    Tol, Vec3,
};
use sweep::test_support::prism_at;
use topo::test_support::finished;

/// The verdicts of the union of a quarter disc's prism, `2 + by` long, and a
/// block that its wall touches along a line, in the order `swapped` says.
fn union<T: topo::AtRestPolicy + Decide + Bounds>(by: T, swapped: bool) -> Vec<Verdict> {
    let tol = Tol::witness();
    let k = T::from_f64;
    let corner = |x: f64, y: f64, bulge: f64| (Point2::new(k(x), k(y)), k(bulge));
    let quarter = vec![
        corner(0.0, 0.0, 0.0),
        corner(1.0, 0.0, (PI / 8.0).tan()),
        corner(0.0, 1.0, 0.0),
    ];
    let prism = prism_at::<T>(quarter, T::zero(), k(2.0) + by, tol);
    let prism = finished("the prism", prism, tol);
    let oblong = vec![
        corner(0.0, 0.0, 0.0),
        corner(1.0, 0.0, 0.0),
        corner(1.0, 2.0, 0.0),
        corner(0.0, 2.0, 0.0),
    ];
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), k(3.0 * FRAC_PI_2));
    let turn = geom_core::test_support::rigid(&turn, tol);
    let to = RigidMotion::translation(Vec3::new(k(0.0), k(-0.5), k(0.5))).unwrap();
    let block = prism_at::<T>(oblong, T::zero(), k(1.0), tol);
    let block = topo::transform_rigid(&block, &turn).unwrap();
    let block = finished(
        "the block",
        topo::transform_rigid(&block, &to).unwrap(),
        tol,
    );
    let bracket = Bracket::open();
    let built = if swapped {
        topo::union(&block, &prism, tol)
    } else {
        topo::union(&prism, &block, tol)
    };
    let log = bracket.finish();
    assert!(built.is_ok(), "{:?}", built.map(|_| ()));
    assert!(log.escalations.is_empty(), "{:?}", log.escalations);
    log.verdicts
}

/// Red where the near end's table stays on the record beside the far end's: the
/// box holds 57 verdicts that no member does.
#[test]
fn a_prism_touching_a_block_records_over_a_box_as_its_members_do() {
    // Some readings are off by the width's square, which has to stay under the band.
    let half = 1e-6 * (Tol::witness().eps() / 1e-9).sqrt().min(1.0);
    for swapped in [false, true] {
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (over, _) = with_session(budget, || {
            let by = ParamSymbol::new(test_utils::symbol_id("prism_length"));
            let range = Interval::from_bounds(-half, half);
            union(Sym::param_over(by, range, -half, half), swapped)
        });
        for by in [0.0, half] {
            let member = union(by, swapped);
            let parts = member.iter().zip(&over).position(|(a, b)| a != b);
            assert!(
                parts.is_none() && member.len() == over.len(),
                "longer by {by:e}, swapped {swapped}: {} verdicts against {}, apart at {parts:?}",
                member.len(),
                over.len()
            );
        }
    }
}
