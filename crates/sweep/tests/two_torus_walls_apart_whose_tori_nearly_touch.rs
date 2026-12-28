//! **Two torus walls that stand apart, on two tori near a tangency**:
//! the Klein bottle's inner neck→flare blend and its loop's outer wall
//! over the top (`demos/tour`, `klein::bottle`), each on a small solid of
//! its own. The solids are disjoint, and the loop's half torus reaches
//! round the blend, so the two faces' boxes overlap. Past both
//! faces the whole tori cross, and their section comes within 0.40 mm of
//! touching itself, where its march runs out of cells.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{AtRestBody, BooleanError, Operand, Surface};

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

/// The union of the two disjoint solids refuses on the blend's torus: the
/// march that lists the two tori's section refused, so the boolean cannot
/// say that no loop of it lies in both faces
/// (`work/sectarms/the-interior-loop-guard-reads-two-whole-tori-where-the-faces-are-far-apart.md`).
/// Where it builds, the result is the two solids side by side.
#[test]
fn two_disjoint_solids_with_nearly_touching_tori_refuse_their_union() {
    let tol = Tol::witness();
    let (blend, tube) = (blend(tol), tube(tol));
    let refused = topo::union(&blend, &tube, tol).expect_err("the union stops");
    let BooleanError::FallbackExtentUnsupported {
        operand: Operand::A,
        face,
        what,
    } = &refused
    else {
        panic!("the union's stop: {refused:?}");
    };
    assert!(
        what.contains("the march that lists them refused"),
        "the march is what refused: {what}"
    );
    assert!(
        matches!(blend.face_surface(*face), Ok(Surface::Torus { .. })),
        "the refused face is the blend: {refused:?}"
    );
}
