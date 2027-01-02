//! **A side whose far corner reads on the plane need not run along it.** A slab
//! 20 long has a side 0.1 long at a corner of its top, and the plane holds that
//! corner and is tilted `3ε` per unit. The short side's far corner stands `0.3ε`
//! off, so it reads on the plane, though the side runs at 79° to the line that
//! the plane cuts the top in. Every point of the top lies on or below the plane.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};
use topo::test_support as fx;
use topo::{Body, PlaneSide, splitting::SplitPart};

/// The top, counterclockwise, its corner on the plane first.
const TOP: [(f64, f64); 4] = [(0.0, 0.0), (-20.0, -4.0), (-8.0, -18.0), (-0.02, -0.1)];

fn slab(tol: Tol) -> topo::AtRestBody<f64> {
    let mut body = Body::<f64>::new();
    let faces = fx::FaceGeometry::Certified;
    fx::prism_ops(&mut body, &TOP, (0.0, 1.0), Point3::new, faces, tol);
    fx::describe_as_intersections(&mut body, tol);
    fx::finished("the slab", body, tol)
}

/// Red where the corner is read as passing over the plane between its two edges.
#[test]
fn a_corner_wholly_below_the_plane_passes_no_side_above_it() {
    let tol = Tol::witness();
    let (body, eps) = (slab(tol), tol.eps());
    let at = Point3::new(0.0, 0.0, 1.0);
    for sense in [1.0, -1.0] {
        let normal = Vec3::new(0.0, 3.0 * eps, 1.0) * sense;
        let plane = fx::split_plane(at, normal, tol);
        let (sides, on) = topo::vertex_sides(&body, &plane, tol).unwrap();
        let material = if sense > 0.0 {
            PlaneSide::Below
        } else {
            PlaneSide::Above
        };
        for vertex in on {
            let band = Band::linear(tol).unwrap();
            let read = topo::classify_neighborhood(&body, &plane, &sides, vertex, band).unwrap();
            assert!(
                read.iter().all(|entry| entry.class == material),
                "normal {sense}: {read:?}"
            );
        }
        let split = topo::split(&body, &plane, tol).expect("the slab lies on one side");
        let whole = match (&split.above, &split.below) {
            (SplitPart::Empty, SplitPart::Body(_)) => PlaneSide::Below,
            (SplitPart::Body(_), SplitPart::Empty) => PlaneSide::Above,
            _ => PlaneSide::On,
        };
        assert_eq!(whole, material, "normal {sense}");
    }
}
