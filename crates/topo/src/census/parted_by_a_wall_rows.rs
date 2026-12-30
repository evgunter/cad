//! Rows of [`parted_by_a_wall`]: a bar whose ridge crosses a brick's rim.
#![allow(clippy::unwrap_used)]

use super::*;
use crate::test_support_fixtures::{FaceGeometry, brick, describe_as_intersections, prism_ops};

/// Opens upward from its ridge.
const WEDGE: [(f64, f64); 3] = [(0.0, 0.0), (0.1, 0.15), (-0.1, 0.15)];

/// A block with a groove along its top, whose bottom is the edge: its two
/// faces there open upward as [`WEDGE`]'s do, and the block is under them.
const GROOVE: [(f64, f64); 7] = [
    (0.0, 0.0),
    (-0.1, 0.15),
    (-0.3, 0.15),
    (-0.3, -0.3),
    (0.3, -0.3),
    (0.3, 0.15),
    (0.1, 0.15),
];

/// The unit cube and a bar of `section`, whose first corner's edge runs from
/// `x = from`, at `high` over the cube's top, out over the side `x = 0` to
/// `x = −0.3`, at `far` over it; with that edge and the rim it crosses.
fn over_the_rim(
    section: &[(f64, f64)],
    (from, high): (f64, f64),
    far: f64,
) -> (Body<f64>, (EdgeKey, EdgeKey)) {
    let unit = (0.0, 1.0);
    let mut body = brick::<f64>(unit, unit, unit, Tol::witness());
    let start = Point3::new(from, 0.5, 1.0 + high);
    let end = Point3::new(-0.3, 0.5, 1.0 + far);
    let along = (end - start).normalize();
    let level = Vec3::new(0.0, 0.0, 1.0).cross(along).normalize();
    let up = along.cross(level);
    prism_ops(
        &mut body,
        section,
        (0.0, (end - start).norm()),
        |u, v, w| start + level * u + up * v + along * w,
        FaceGeometry::Certified,
        Tol::witness(),
    );
    describe_as_intersections(&mut body, Tol::witness());
    let edge = |p: Point3<f64>, q: Point3<f64>| {
        let near = |a: Point3<f64>, b: Point3<f64>| (a - b).norm() < 1e-13;
        line_edges(&body)
            .into_iter()
            .find(|e| near(e.p0, p) && near(e.p1, q) || near(e.p0, q) && near(e.p1, p))
            .unwrap()
            .key
    };
    let rim = edge(Point3::new(0.0, 0.0, 1.0), Point3::new(0.0, 1.0, 1.0));
    let edges = (edge(start, end), rim);
    (body, edges)
}

/// What the wall reading says of the crossing, and what the touch does.
fn read((body, (a, b)): &(Body<f64>, (EdgeKey, EdgeKey))) -> (TouchSides, TouchSides) {
    let band = Band::linear(Tol::witness()).unwrap();
    let geo = snapshot(body);
    let site = TouchSite::EdgeCross(*a, *b);
    (
        site.by_a_wall(body, &geo, &Ties::default(), band)
            .unwrap()
            .0,
        site.verdict(body, &geo, &Ties::default(), band),
    )
}

/// **A ridge that ends near the rim it crosses rests on the top it is in the
/// zero band of**, however near: its end is half a zero band under the cube's
/// top, and it rises over the side. Red, unread, where the touch is read by
/// its links alone, whose rays carry the ridge on past its end and through the
/// top.
#[test]
fn a_ridge_that_ends_beside_the_rim_rests() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for from in [12.0, 50.0, 1e3, 1e5] {
        for rise in [0.0, 1e-3, 1e-2] {
            // Where the ridge meets the rim at all, within half a zero.
            if from * rise / 0.3 > 1.0 {
                continue;
            }
            let (wall, touch) = read(&over_the_rim(&WEDGE, (from * zero, -0.5 * zero), rise));
            assert!(wall.is_rest(), "{from} zeros in, rising {rise}: {wall:?}");
            assert!(touch.is_rest(), "{from} zeros in, rising {rise}: {touch:?}");
        }
    }
}

/// **No depth past the zero band is a rest**: the ridge's end in the band's
/// gap under the top, and well under it. Red where the wall is read over less
/// than the whole of each face.
#[test]
fn a_ridge_that_ends_deeper_is_no_rest() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for from in [12.0, 50.0, 1e3] {
        for deep in [1.5, 3.0, 10f64.sqrt(), 20.0, 1e3] {
            let under = (from * zero, -deep * zero);
            let (wall, touch) = read(&over_the_rim(&WEDGE, under, 1e-2));
            assert!(!wall.is_rest(), "{from} zeros in, {deep} deep: {wall:?}");
            // The rim itself is met in band at most: at the ridge's height
            // there.
            if deep > 2.0 {
                assert!(!touch.is_rest(), "{from} zeros in, {deep} deep: {touch:?}");
            }
        }
    }
}

/// **Two faces in front of a wall do not say where their material is**: a
/// groove's bottom crosses the rim with both its faces over the top, and the
/// block it is cut in is under them, inside the cube. Red where the wedge about the edge is
/// not asked.
#[test]
fn a_groove_over_the_rim_is_no_rest() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for from in [50.0 * zero, 0.2] {
        let (wall, touch) = read(&over_the_rim(&GROOVE, (from, 0.0), 0.0));
        assert!(!wall.is_rest(), "from {from}: {wall:?}");
        assert!(!touch.is_rest(), "from {from}: {touch:?}");
    }
}
