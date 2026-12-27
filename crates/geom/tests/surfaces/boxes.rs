//! Containment pin for a NURBS surface's cover (`Surface::cover`):
//! its box is the control net's, and sampled surface points lie inside
//! it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::Surface;
use geom::cover::BoxAxes;
use geom::surfaces::nurbs::NurbsSurface;
use geom_core::Point3;
use geom_core::spline::KnotVector;

#[test]
fn a_spline_surfaces_cover_boxes_to_the_control_net_hull_and_contains_samples() {
    // A 3×3 biquadratic patch (row-major control net).
    let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let mut control = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            control.push(Point3::new(
                f64::from(i),
                f64::from(j),
                0.25 * f64::from(i * j) - 0.5,
            ));
        }
    }
    let weights = vec![1.0, 0.5, 1.0, 2.0, 1.0, 0.5, 1.0, 1.0, 1.0];
    let surf = NurbsSurface::new(ku, kv, control, weights).unwrap();
    let cover = Surface::Nurbs(Arc::new(surf.clone())).cover().unwrap();
    let (lo, hi) = cover.box_in(&BoxAxes::World);
    assert_eq!((lo.x, hi.x), (0.0, 2.0));
    assert_eq!((lo.y, hi.y), (0.0, 2.0));
    assert_eq!((lo.z, hi.z), (-0.5, 0.5));
    for i in 0..=8u32 {
        for j in 0..=8u32 {
            let (u, v) = (f64::from(i) / 8.0, f64::from(j) / 8.0);
            let p = surf.eval(u, v);
            assert!(
                p.x >= lo.x - 1e-12
                    && p.x <= hi.x + 1e-12
                    && p.y >= lo.y - 1e-12
                    && p.y <= hi.y + 1e-12
                    && p.z >= lo.z - 1e-12
                    && p.z <= hi.z + 1e-12,
                "sample ({u}, {v}) escaped the hull box"
            );
        }
    }
}
