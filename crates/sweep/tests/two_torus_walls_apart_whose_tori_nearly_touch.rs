//! **Two torus walls that stand apart, on two tori near a tangency**:
//! the Klein bottle's inner neck→flare blend and its loop's outer wall
//! over the top (`demos/tour`, `klein::bulb` and `klein::top_loop`),
//! each on a small solid of its own. The solids are disjoint, and the
//! loop's half torus reaches round the blend, so the two faces' boxes overlap. Past both
//! faces the whole tori cross, and their section comes within 0.40 mm of
//! touching itself, where its march runs out of cells.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::oracles::volume_slack;
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::AtRestBody;

/// The bottle's axis is `y` here. The blend is a sixth of a half turn of
/// the tube 0.325 about the ring 0.55, closed off as a solid ring inside
/// radius 0.5.
fn blend(tol: Tol) -> AtRestBody<f64> {
    let height = 2.580_384_757_729_337;
    let sweep = PI / 6.0;
    let at = |a: f64| Point2::new(0.55 + 0.325 * a.cos(), height + 0.325 * a.sin());
    let (top, low) = (at(PI), at(PI + sweep));
    let ring = revolved_about_y(
        vec![
            (top, (sweep / 4.0).tan()),
            (low, 0.0),
            (Point2::new(0.5, low.y), 0.0),
            (Point2::new(0.5, top.y), 0.0),
        ],
        Revolution::Full,
        tol,
    );
    finished("the blend", ring, tol)
}

/// The loop's outer wall over the top: a solid tube 0.275 about the ring
/// 1.2, turned 270° from the neck's rim (height 3, on the axis).
fn tube(tol: Tol) -> AtRestBody<f64> {
    let about_y = revolved_about_y(
        vec![
            (Point2::new(1.2, -0.275), 1.0),
            (Point2::new(1.2, 0.275), 1.0),
        ],
        Revolution::Partial(1.5 * PI),
        tol,
    );
    // The half turn that takes `x` to `−x` and the sweep's start upward.
    let turn =
        Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, -1.0).normalize(), PI);
    let place = geom_core::test_support::rigid(
        &Affine3::from_parts(turn.linear, turn.translation + Vec3::new(1.2, 3.0, 0.0)),
        tol,
    );
    let placed = topo::transform_rigid(&about_y, &place).unwrap();
    finished("the tube", placed, tol)
}

/// **The union of the two disjoint solids is the two side by side**, valid
/// at tier 3 and as large as their sum. The no-crossings path's extent scan
/// asks the two faces whether a loop can lie inside both, by the same
/// reading as the interior-loop guard, and does not march the two tori,
/// whose section runs out of cells.
#[test]
fn two_disjoint_solids_with_nearly_touching_tori_unite() {
    let tol = Tol::witness();
    let (blend, tube) = (blend(tol), tube(tol));
    for (what, a, b) in [
        ("blend ∪ tube", &blend, &tube),
        ("tube ∪ blend", &tube, &blend),
    ] {
        let r = topo::union(a, b, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let body = &r.body().unwrap_or_else(|| panic!("{what}: empty")).body;
        assert_eq!(body.solids().count(), 2, "{what}");
        assert_eq!(topo::validate_geometric(body, tol), Ok(()), "{what}");
        let of = |x: &AtRestBody<f64>| {
            topo::mass_properties(x, tol, topo::test_support::pinned_resolution(tol))
                .expect("the volume integrates")
                .enclosure
        };
        let (whole, a, b) = (of(body), of(a), of(b));
        // The tube by Pappus; the blend's own volume is the sum's other part.
        let pappus = PI * 0.275 * 0.275 * 1.2 * 1.5 * PI;
        let (blend, tube) = if what.starts_with("blend") {
            (a, b)
        } else {
            (b, a)
        };
        assert!(
            (tube.volume - pappus).abs() <= volume_slack(&tube, pappus),
            "{what}: the tube's {} against {pappus}",
            tube.volume
        );
        let sum = blend.volume + pappus;
        assert!(
            (whole.volume - sum).abs() <= volume_slack(&whole, sum) + blend.volume_pad,
            "{what}: {} against {sum}",
            whole.volume
        );
    }
}
