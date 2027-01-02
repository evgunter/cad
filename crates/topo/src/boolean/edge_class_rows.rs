//! The class of an edge at a point where a boolean has divided a face
//! ([`super::cut_apart`]), held to where the other solid lies just along it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol};

use crate::boolean::{BooleanOp, BooleanResult, Operand, SideCode};
use crate::solid_contain::{SolidContainment, point_in_solid};
use crate::test_support::{self as fx, finished};
use crate::{AtRestBody, Body};

/// A prism in quarters over the points `base`, counterclockwise seen from
/// where `along`, its other edge, comes from.
fn prism(base: &[[f64; 3]], along: [f64; 3]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let mut body = Body::new();
    let corners: Vec<_> = (0..base.len()).map(|k| (k as f64, 0.0)).collect();
    let at = |k: f64, _, end| {
        let quarter = |axis: usize| (base[k as usize][axis] + end * along[axis]) / 4.0;
        Point3::new(quarter(0), quarter(1), quarter(2))
    };
    let faces = fx::FaceGeometry::Certified;
    fx::prism_ops(&mut body, &corners, (0.0, 1.0), at, faces, tol);
    fx::describe_as_intersections(&mut body, tol);
    finished("a prism", body, tol)
}

/// A prism along `x` over a `(y, z)` profile, all in quarters.
fn along_x(profile: &[(f64, f64)], x: (f64, f64)) -> AtRestBody<f64> {
    let base: Vec<_> = profile.iter().map(|&(y, z)| [x.0, y, z]).collect();
    prism(&base, [x.1 - x.0, 0.0, 0.0])
}

/// The union of two solids that touch, an operand of a row.
fn united(x: &AtRestBody<f64>, y: &AtRestBody<f64>) -> AtRestBody<f64> {
    match crate::union(x, y, Tol::witness()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the operand builds: {other:?}"),
    }
}

fn boxed(x: (f64, f64), (y0, y1): (f64, f64), (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    along_x(&[(y0, z0), (y1, z0), (y1, z1), (y0, z1)], x)
}

/// How many edges the reduction of `x ∪ y` classes `In` beside a vertex, each
/// edge classed as the other operand holds a point just along it.
fn read_inside(x: &AtRestBody<f64>, y: &AtRestBody<f64>) -> usize {
    let tol = Tol::witness();
    let red = crate::boolean_reduce(BooleanOp::Union, x, y, tol).expect("the pair reduces");
    let point = |body: &Body<f64>, v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let mut inside = 0;
    for row in &red.edge_classes {
        let (own, clone, other) = match row.operand {
            Operand::A => (x, &red.a, y),
            Operand::B => (y, &red.b, x),
        };
        let (from, to) = crate::query::edge_ends(own, row.edge);
        let (from, to) = (point(own, from), point(own, to));
        let along = (to - from).normalize() * if row.starts { 1e-3 } else { -1e-3 };
        let q = point(clone, row.vertex) + along;
        let want = match point_in_solid(other, q, Band::linear(tol).unwrap(), tol).unwrap() {
            SolidContainment::In => SideCode::In,
            SolidContainment::Out => SideCode::Out,
            SolidContainment::OnBoundary => SideCode::On,
        };
        assert_eq!(row.class, want, "{row:?}");
        inside += usize::from(row.class == SideCode::In);
    }
    inside
}

/// **An edge at a point where two faces of one plane meet is classed by what the
/// two hold.** `a` is a box on two wedges; the narrow one's top edge comes up to
/// the box's bottom edge at `(1, 1.25, 0.75)`, and the wall `x = 1` is two faces
/// there. `b` is a box with a corner at the point, whose edge up runs inside `a`'s
/// material in that plane, or one with an edge through it. Red where the wall is
/// one face with two vertices there, each corner taken for all that it spans: the
/// edge up is then read on the boundary.
#[test]
fn an_edge_at_a_point_of_two_faces_is_classed_by_what_they_hold() {
    let narrow = along_x(&[(3.0, 2.0), (5.0, 2.0), (5.0, 3.0)], (4.0, 5.0));
    let wide = along_x(&[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], (3.0, 4.0));
    let top = boxed((4.0, 5.0), (4.0, 6.0), (3.0, 4.0));
    let a = united(&united(&top, &narrow), &wide);
    let corner = boxed((3.0, 4.0), (5.0, 6.0), (3.0, 4.0));
    let through = boxed((2.0, 4.0), (5.0, 6.0), (2.0, 5.0));
    for (name, b) in [("a corner", corner), ("an edge through", through)] {
        for (order, x, y) in [("a first", &a, &b), ("b first", &b, &a)] {
            assert!(read_inside(x, y) > 0, "{name}, {order}");
        }
    }
}

/// **The same where a face's corner is wider than half a turn** and one face ends
/// in the middle of it: two slanted wedges on a box, and a slanted one that meets
/// them at the point. Red as the row above is.
#[test]
fn an_edge_at_a_point_inside_a_wide_corner_is_classed_by_what_the_faces_hold() {
    let slant = [3.0, 0.5, -0.5];
    let upper = prism(&[[0.0, 0.0, 0.0], [0.0, 1.0, 2.0], [0.0, 0.0, 2.0]], slant);
    let outline = [
        [0.0, 2.0, -2.0],
        [0.0, -2.0, 2.0],
        [0.0, -4.0, 0.0],
        [0.0, 0.0, -4.0],
    ];
    let lower = prism(&outline, slant);
    let block = boxed((-2.0, 0.0), (-0.4, 2.5), (-0.4, 0.4));
    let a = united(&united(&upper, &lower), &block);
    let b = prism(
        &[[0.0, 2.0, 2.0], [0.0, 2.0, -1.0], [0.0, 0.0, 0.0]],
        [-2.0, -0.5, 0.0],
    );
    for (order, x, y) in [("a first", &a, &b), ("b first", &b, &a)] {
        assert!(read_inside(x, y) > 0, "{order}");
    }
}
