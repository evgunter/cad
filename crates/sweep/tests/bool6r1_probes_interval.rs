//! **BOOL-6 review probes (R1), the certified lane** — the per-slab
//! fold at the `interval` scalar.
//!
//! The fold sums `k − 1` displacements it did not sum before, each of
//! them `1/(k − 1)` of the old magnitude, so the question this lane
//! asks is whether an enclosure that was wide enough for the
//! end-to-end statement is still wide enough per slab. The row places
//! one interior slab at each edge of the run's band and asserts the
//! loft's answer against `decide` on the same number — the same
//! comparison the `f64` row makes, at the scalar where a lost
//! enclosure would show as an escalation the `f64` lane never sees.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Point3;
use geom_core::predicate::{Band, Margin, Sign};
use geom_core::{Interval, Point2, Tol};
use profile::RawLoop;
use profile::SketchPlane;
use sweep::{LoftError, ProfileLoop};

fn sq() -> sweep::Section {
    vec![ProfileLoop::polygon(
        [
            Point2::new(-0.05, -0.05),
            Point2::new(0.05, -0.05),
            Point2::new(0.05, 0.05),
            Point2::new(-0.05, 0.05),
        ]
        .into_iter(),
    )]
}

fn stacked(zs: &[f64]) -> Vec<SketchPlane<f64>> {
    zs.iter()
        .map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, *z)))
        .collect()
}

/// **The band edges at the certified scalar.** Below ε the interior
/// slab is the loft's sliver; in the band it escalates carrying slab
/// 1; above `K·ε` it passes the door (and the loft then refuses at the
/// carrier's door, which holds no enclosure knot yet). Each row is
/// checked against `decide` on the step itself rather than against a
/// written-out verdict, so the row tracks whatever ε the run commits.
#[test]
fn an_interior_slab_at_the_band_edges_decides_the_same_at_interval() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the run's band");
    let (eps, k) = (tol.eps(), tol.k());
    for step in [0.5 * eps, 0.5 * (1.0 + k) * eps, 2.0 * k * eps] {
        let sections = vec![sq(), sq(), sq(), sq()];
        let places = stacked(&[0.0, 1.0, 1.0 + step, 2.0]);
        let got = sweep::test_support::loft_body_construction::<Interval>(
            &sweep::test_support::lift_sections::<Interval>(&sections),
            &sweep::test_support::lift_places::<Interval>(&places, geom_core::Tol::witness()),
            &sweep::LoftMatch::InOrder,
            2,
            tol,
        )
        .map(|_| ());
        let want = geom_core::k_stats::decide(sweep::LoftRead::Stacking, Margin::of(step), band);
        match (want, &got) {
            // The door passes it. The skin's interior knot is then a
            // chord-length parameter, an enclosure at `Interval` that no
            // carrier holds yet
            // (`work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`);
            // pinned, so the row goes red when that lands and this arm
            // goes back to `Ok(())`.
            (Ok(Sign::Positive), Err(LoftError::Skin(sweep::SkinError::Structure(e))))
                if matches!(
                    e.refusal(),
                    geom_core::spline::SplineError::CarrierKnotNotAPoint { .. }
                ) => {}
            (Ok(Sign::Zero), Err(LoftError::DegenerateStacking { slab: 1 })) => {}
            (Ok(Sign::Negative), Err(LoftError::ReversedStacking { slab: 1 })) => {}
            (Err(_), Err(LoftError::CornerEscalated { slab: 1, .. })) => {}
            _ => panic!("interval interior step {step:e}: decide said {want:?}, loft said {got:?}"),
        }
    }
}

/// **A wholly forward stack still builds at the certified scalar**, at
/// every station count the fold now samples — the widening a `k − 1`
/// fold could have cost is measured here rather than argued.
#[test]
fn a_forward_stack_builds_at_interval_at_every_station_count() {
    let tol = Tol::witness();
    for k in [2usize, 3, 5, 9] {
        #[allow(clippy::cast_precision_loss)]
        let zs: Vec<f64> = (0..k).map(|i| i as f64).collect();
        let sections = vec![sq(); k];
        let out = sweep::test_support::loft_body_construction::<Interval>(
            &sweep::test_support::lift_sections::<Interval>(&sections),
            &sweep::test_support::lift_places::<Interval>(&stacked(&zs), geom_core::Tol::witness()),
            &sweep::LoftMatch::InOrder,
            k.min(4) - 1,
            tol,
        );
        assert!(
            out.is_ok(),
            "the forward stack of {k} sections builds at interval"
        );
    }
}
