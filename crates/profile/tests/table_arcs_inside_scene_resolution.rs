//! **A consistent table arc is never refused as inconsistent.** A table
//! whose arc is the bulge lowering's f64 output is off its vertices by
//! that lowering's rounding alone. Inside the run's rounding reach
//! (`profile::Gate::ArcCarrierResolution`) the difference is inside the band;
//! past it, the refusal is `ArcBelowSceneResolution`. `InconsistentArc`
//! is for neither.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

test_utils::gated_to![
    "crates/profile/src/seg.rs",
    "crates/profile/src/lib.rs",
    "crates/profile/tests/common/",
];

use crate::common::{profile, tol};
use geom_core::{Arc2, Point2};
use profile::test_support::bulge_loop;
use profile::{ArcCheck, ProfileError, ProfileLoop, RawLoop, Segment};

/// Validates the arc `p0 → p1` of bulge `b`, closed by its chord, as a
/// table.
fn validate(p0: Point2<f64>, p1: Point2<f64>, b: f64) -> Result<(), ProfileError> {
    profile(vec![bulge_loop(vec![(p0, b), (p1, 0.0)])])
        .validate(tol())
        .map(|_| ())
}

/// Lowered D-shapes at vertex magnitudes from a fiftieth to four times
/// K·ε/2⁻⁵², where one ulp is as wide as the band, which is across the
/// rounding reach, with chords up to half the magnitude and bulges of
/// either sign.
#[test]
fn a_lowered_table_arc_near_the_resolution_scale_is_never_inconsistent() {
    let band = geom_core::Band::linear(tol()).expect("the suite's band");
    let unit = band.escalate() / f64::EPSILON;
    let mut rng = test_utils::fuzz::start("table_arcs_inside_scene_resolution");
    for _ in 0..test_utils::fuzz::scaled(2000) {
        let m = unit * rng.range(0.02, 4.0);
        let p0 = Point2::new(m * rng.range(-1.0, 1.0), m * rng.range(-1.0, 1.0));
        let (l, d) = (
            m * rng.range(1e-4, 0.5),
            rng.range(0.0, core::f64::consts::TAU),
        );
        let p1 = Point2::new(p0.x + l * d.cos(), p0.y + l * d.sin());
        let b = rng.range(0.05, 2.0) * if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        if let Err(ProfileError::InconsistentArc { check, .. }) = validate(p0, p1, b) {
            panic!(
                "p0 = {p0:?}, p1 = {p1:?}, b = {b:e} (magnitude {:.3} of K·ε/2⁻⁵²): a lowered \
                 arc refused InconsistentArc {check:?}; {}",
                m / unit,
                test_utils::fuzz::replay()
            );
        }
    }
}

/// The lowered arc that read a definite landing inside the one-ulp gate
/// at ε 1e-12 (4e4 m from the origin). At every ε it is either read in
/// the band or refused as below the scene's resolution.
#[test]
fn the_lowered_arc_forty_kilometres_out_is_not_inconsistent() {
    let got = validate(
        Point2::new(40_699.090_051_304_694, -8_736.154_085_499_025),
        Point2::new(36_968.901_970_701_314, -16_772.046_835_665_85),
        -1.308_736_876_905_907_8,
    );
    assert!(
        !matches!(got, Err(ProfileError::InconsistentArc { .. })),
        "refused as inconsistent: {got:?}"
    );
}

/// **The stored centre counts in what the scene can read, and not the
/// vertices alone**: an arc 200ε off its own circle, its ends inside the
/// rounding reach and its centre a fifth past it, is refused as below the
/// scene's resolution. The same arc about the origin is inconsistent.
///
/// Red with the carrier's magnitude left out of `check_carrier`'s scale.
#[test]
fn an_arc_with_its_centre_past_the_reach_is_not_inconsistent() {
    let band = geom_core::Band::linear(tol()).expect("the suite's band");
    let reach = band.rounding_reach().get();
    let r = 0.28 * reach;
    let read = |x: f64| {
        let centre = Point2::new(x, 0.0);
        let at = |t: f64| Point2::new(x - r * t.cos(), -r * t.sin());
        let arc = Arc2 {
            centre,
            radius: r + 200.0 * tol().eps(),
            sweep: 0.1,
        };
        let lp = <ProfileLoop<f64> as RawLoop<f64>>::new([
            (at(0.0), Segment::Arc(arc)),
            (at(0.1), Segment::Line),
        ]);
        profile(vec![lp]).validate(tol()).map(|_| ()).unwrap_err()
    };
    let far = read(1.2 * reach);
    assert!(
        matches!(
            far,
            ProfileError::ArcBelowSceneResolution {
                check: ArcCheck::OnCarrier,
                ..
            }
        ),
        "{far:?}"
    );
    let near = read(0.0);
    assert!(
        matches!(
            near,
            ProfileError::InconsistentArc {
                check: ArcCheck::OnCarrier,
                ..
            }
        ),
        "{near:?}"
    );
}
