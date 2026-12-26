//! **A corner past a half circle that a face crosses beside the kernel's own
//! cut of it.** An L-shaped prism's top has a corner of 270° at the notch,
//! which is read in two halves, parted by the direction opposite the notch.
//! A block's face through that corner crosses the top along that direction,
//! in the band of it, or a little to either side, and meets no other corner
//! there. The two edges of the corner stand clear of the face on opposite
//! sides, so the crossing is there however near it runs to the cut, and every
//! operation builds the volume that slicing the prism gives.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::FRAC_PI_4;

use geom_core::{Affine3, Point3, Tol, Vec3};
use sweep::test_support::brick;

use crate::common::cavity::prism;
use crate::common::differential::{area, clip_convex, every_op_both_orders};

/// The top's height above the prism's foot.
const TOP: f64 = 1.0;
/// How far the block's face leans off upright.
const LEAN: f64 = 0.4;

/// The prism's outline less the notch, in two boxes.
const BOXES: [[(f64, f64); 4]; 2] = [
    [(-1.0, -0.8), (0.0, -0.8), (0.0, 1.0), (-1.0, 1.0)],
    [(0.0, -0.8), (1.0, -0.8), (1.0, 0.0), (0.0, 0.0)],
];

/// What the prism shares with the block whose face crosses its top along
/// `turn` rad past the diagonal: the outline's area behind the face at each
/// height, by the midpoints of `N` slices.
fn shared(turn: f64) -> f64 {
    const N: i32 = 4000;
    let (dx, dy) = ((FRAC_PI_4 + turn).cos(), (FRAC_PI_4 + turn).sin());
    let slice = TOP / f64::from(N);
    (0..N)
        .map(|i| {
            // The face stands `off` to the left of the diagonal, seen along
            // it, where it is this far under the top.
            let off = slice * (f64::from(i) + 0.5) * LEAN.tan();
            let at = |along: f64, left: f64| {
                (
                    along * dx - (off + left) * dy,
                    along * dy + (off + left) * dx,
                )
            };
            let behind = [at(-5.0, 0.0), at(5.0, 0.0), at(5.0, 9.0), at(-5.0, 9.0)];
            BOXES
                .iter()
                .map(|b| area(&clip_convex(b, &behind)).abs() * slice)
                .sum::<f64>()
        })
        .sum()
}

#[test]
fn a_face_across_a_notchs_corner_beside_its_cut_builds() {
    let tol = Tol::witness();
    let outline = [
        (0.0, 0.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, -0.8),
        (1.0, -0.8),
        (1.0, 0.0),
    ]
    .map(|(x, y)| geom_core::Point2::new(x, y));
    let notched = topo::test_support::finished("the prism", prism(&outline, 0.0, TOP), tol);
    let own: f64 = BOXES.iter().map(|b| area(b).abs()).sum::<f64>() * TOP;
    let corner = Point3::new(0.0, 0.0, TOP);
    // The cut itself, in band of it each way, and decided off it.
    for turn in [0.0, 4e-9, -4e-9, 1e-3, -1e-3] {
        // Its face on `y = 0`, the block at `y ≥ 0`, before it is leant about
        // `x`, turned onto the diagonal and set on the corner.
        let block = brick((-3.0, 3.0), (0.0, 4.0), (-4.0, 4.0), tol);
        let place = Affine3::translation(corner - Point3::origin())
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), FRAC_PI_4 + turn)
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), LEAN);
        let place = geom_core::test_support::rigid(&place, tol);
        let block = topo::transform_rigid(&block, &place).unwrap();
        let block = topo::test_support::finished("the block", block, tol);
        let volumes = (own, 6.0 * 4.0 * 8.0, shared(turn));
        for (op, got, want) in every_op_both_orders(&notched, &block, volumes, tol) {
            let built = got.unwrap_or_else(|e| panic!("turned {turn:e}, {op}: {e:?}"));
            let body = &built.body().unwrap().body;
            let volume = topo::test_support::pinned_volume("the result", body, tol).volume;
            assert!(
                (volume - want).abs() < 1e-6,
                "turned {turn:e}, {op}: {volume} for {want}"
            );
        }
    }
}
