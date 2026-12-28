//! **A section held at `Sym` is the one derived again**, with no number over a
//! box (`geom_core::k_stats::replay_or_derive`'s check): the walls of two
//! crossing rods meet in a swept loop, whose witness lies at an angle that the
//! sweep chose. The angle has no expression, so each derivation mints its own
//! name for it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Real, Sym, SymBudget, Tol, Vec3};
use sweep::test_support as ts;
use topo::Body;

type S = Sym<f64>;

/// A rod of radius `r` about `z`, from `-h` to `h`.
fn rod(r: f64, h: f64) -> Body<S> {
    let v = |x| (Point2::new(S::from_f64(x), S::zero()), S::one());
    let tol = Tol::witness();
    ts::prism_at(
        vec![v(-r), v(r)],
        S::from_f64(-h),
        S::from_f64(2.0 * h),
        tol,
    )
}

/// Red, by the check's panic, where a held section is compared with one that
/// names its witness otherwise.
#[test]
fn two_crossing_rods_subtract_and_intersect_at_sym() {
    let tol = Tol::witness();
    let run = || {
        let turn = Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::unit_x(),
            S::from_f64(core::f64::consts::FRAC_PI_2),
        );
        let across =
            topo::transform_rigid(&rod(0.6, 2.0), &geom_core::test_support::rigid(&turn, tol))
                .unwrap();
        let shift = Affine3::translation(Vec3::new(S::from_f64(0.05), S::zero(), S::zero()));
        let across =
            topo::transform_rigid(&across, &geom_core::test_support::rigid(&shift, tol)).unwrap();
        let (a, b) = (ts::at_rest(&rod(1.0, 2.0), tol), ts::at_rest(&across, tol));
        // Whether they are cut is not asked: at `Sym` a swept section has no
        // lane yet, and each Boolean is refused once its section is held.
        let _ = topo::subtract(&a, &b, tol);
        let _ = topo::intersect(&a, &b, tol);
    };
    // Small: a larger one proves more past the check, for minutes.
    let budget = SymBudget {
        max_terms: 8,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, run);
}
