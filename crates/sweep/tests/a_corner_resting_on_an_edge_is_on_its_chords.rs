//! **A vertex that a record rests on a straight edge is a point of the edge's
//! chords, at its own position** (`crates/mesh/README.md` `[mesh.ties]`,
//! `crates/mesh/src/rests.rs`). A pocket's corner line in a wall and a box cut
//! over a part of it make a wall whose outline runs down the line and back up
//! it to the box's corner. Whether that face could be triangulated hung on the
//! rounding of the corner against the chord, so on the pose and on the order
//! of the cuts.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::test_support::{brick, finished, prism_on, sketch_at};
use topo::{AtRestBody, BooleanBody, BooleanResult, Isometry};

type Three = (f64, f64, f64);

fn tol() -> Tol {
    Tol::witness()
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("a block", brick::<f64>(x, y, z, tol()), tol())
}

/// A prism over `z` whose outline's corners each carry the bulge of the side
/// that leaves them.
fn prism(outline: &[(f64, f64, f64)], z: (f64, f64)) -> AtRestBody<f64> {
    let corners = outline.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let made = prism_on(sketch_at(z.0), corners.collect(), z.1 - z.0, tol());
    finished("a prism", made, tol())
}

/// The square of half-diagonal `r` about `(x, y)`, its corners on the axes'
/// directions, over `z`.
fn diamond(x: f64, y: f64, r: f64, z: (f64, f64)) -> AtRestBody<f64> {
    let outline = [(x, y - r), (x + r, y), (x, y + r), (x - r, y)];
    prism(&outline.map(|(x, y)| (x, y, 0.0)), z)
}

/// A turn by `t` about `axis` through the origin, then a move by `by`.
fn pose(axis: Three, t: f64, by: Three) -> Isometry<f64> {
    let axis = UnitVec3::stated(Vec3::new(axis.0, axis.1, axis.2).normalize()).unwrap();
    let turn = RigidMotion::rotation(axis, t).unwrap();
    Isometry::Proper(turn.translated(Vec3::new(by.0, by.1, by.2)).unwrap())
}

/// The poses each scene is read in: as drawn, about the upright, and leaning.
fn poses() -> [Isometry<f64>; 3] {
    [
        pose((0.0, 0.0, 1.0), 0.0, (0.0, 0.0, 0.0)),
        pose((0.0, 0.0, 1.0), 0.7, (0.1, 0.2, 0.3)),
        pose((1.0, 2.0, -0.5), 1.1, (-3.0, 0.4, 7.0)),
    ]
}

/// `base` less each of `tools`, in `order`, all of them moved by `at`.
fn cut(
    base: &AtRestBody<f64>,
    tools: &[AtRestBody<f64>],
    order: &[usize],
    at: &Isometry<f64>,
) -> BooleanBody<f64> {
    let moved = |b: &AtRestBody<f64>| b.moved_by(at, tol()).unwrap();
    let mut made: Option<BooleanBody<f64>> = None;
    let base = moved(base);
    for &i in order {
        let from = made.as_ref().map_or(&base, |m| &m.body);
        made = match topo::subtract(from, &moved(&tools[i]), tol()) {
            Ok(BooleanResult::Body(b)) => Some(b),
            other => panic!("{order:?}: {:?}, not a body", other.map(drop)),
        };
    }
    made.expect("one tool or more")
}

/// The volume of `body`'s mesh at `chordal`, which closes up.
fn meshed(what: &str, body: &AtRestBody<f64>, chordal: f64) -> f64 {
    let mesh = mesh::tessellate(body, chordal, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()), "{what}");
    mesh::validate::signed_volume(&mesh)
}

/// The corners that rest on edges of `made`, as its records say.
fn resting(made: &BooleanBody<f64>) -> usize {
    made.contacts().vertex_edge().count()
}

/// Every order of `0..n`.
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let longer = |order: Vec<usize>| {
        (0..n).map(move |at| {
            let mut order = order.clone();
            order.insert(at, n - 1);
            order
        })
    };
    orders(n - 1).into_iter().flat_map(longer).collect()
}

/// `base` less `tools` meshes in every pose and each of `orders`, with one
/// volume. Where the box goes first the lines end at its corners, and none
/// rests on an edge. In some order four do.
fn every_order_meshes(
    what: &str,
    base: &AtRestBody<f64>,
    tools: &[AtRestBody<f64>],
    orders: &[Vec<usize>],
) {
    let mut volume: Option<f64> = None;
    let mut rests = 0;
    for (p, at) in poses().iter().enumerate() {
        for order in orders {
            let what = format!("{what}, pose {p}, {order:?}");
            let made = cut(base, tools, order, at);
            rests = rests.max(resting(&made));
            let v = meshed(&what, &made.body, 0.05);
            let first = *volume.get_or_insert(v);
            assert!((v - first).abs() < 1e-9, "{what}: volume {v}, not {first}");
        }
    }
    assert_eq!(rests, 4, "{what}: corners on edges");
}

fn base() -> AtRestBody<f64> {
    block((0.0, 4.0), (0.0, 4.0), (0.0, 3.0))
}

/// **A box cut over a pocket's corner lines meshes in every order.** *Breaks
/// if* an edge's chord runs past the box's corners: some orders then refuse
/// with `Triangulation`.
#[test]
fn a_box_over_a_pockets_corner_lines_meshes_in_every_order() {
    let tools = [
        diamond(2.0, 2.0, 2.0, (1.0, 3.0)),
        diamond(2.0, 2.0, 2.0, (0.5, 1.0)),
        block((2.0, 5.0), (-1.0, 2.0), (0.7, 2.0)),
    ];
    every_order_meshes("one pocket in two parts", &base(), &tools, &orders(3));
}

/// [`a_box_over_a_pockets_corner_lines_meshes_in_every_order`], where the
/// lines are two pockets', one of them cut in parts that meet or overlap.
/// Each line's long edge has two corners on its inside. The box goes last: a
/// pocket cut after it can meet a corner that the operation does not decide.
#[test]
fn a_box_over_two_pockets_corner_lines_meshes_in_every_order() {
    let over = || block((-1.0, 2.0), (-1.0, 2.0), (1.2, 2.2));
    let last = orders(3).into_iter().map(|o| [o, vec![3]].concat());
    let last: Vec<_> = last.collect();
    let meet = [
        diamond(1.0, 2.0, 1.0, (-1.0, 0.75)),
        diamond(1.0, 2.0, 1.0, (0.75, 2.5)),
        diamond(2.0, 1.0, 1.0, (1.0, 3.0)),
        over(),
    ];
    every_order_meshes("parts that meet", &base(), &meet, &last);
    let overlap = [
        diamond(1.0, 2.0, 1.0, (-1.0, 1.7)),
        diamond(1.0, 2.0, 1.0, (1.5, 4.0)),
        diamond(2.0, 1.0, 1.0, (0.5, 2.5)),
        over(),
    ];
    every_order_meshes("parts that overlap", &base(), &overlap, &last);
}

/// **A corner on an edge between a plane and a cylinder**: the pocket's two
/// sides at the wall are a flat one and a round one, so the chain with the
/// corner's point on it bounds a face of the chart lane too.
#[test]
fn a_corner_on_an_edge_of_a_cylinder_meshes() {
    let outline = [
        (2.0, 0.0, 0.15),
        (4.0, 2.0, 0.0),
        (2.0, 3.0, 0.0),
        (1.0, 2.0, 0.0),
    ];
    let pocket = prism(&outline, (0.5, 3.0));
    let over = block((-1.0, 2.0), (-1.0, 2.0), (1.0, 2.0));
    let tools = [pocket, over];
    for (p, at) in poses().iter().enumerate() {
        for order in orders(2) {
            let made = cut(&base(), &tools, &order, at);
            let what = format!("pose {p}, {order:?}");
            assert!(
                resting(&made) > 0 || order[0] == 1,
                "{what}: corners on edges"
            );
            for chordal in [0.05, 0.002] {
                meshed(&what, &made.body, chordal);
            }
        }
    }
}

/// **A corner a hair from its edge's end, or at its middle.** Within the band
/// of the end the corner is the end's vertex and rests on no edge's inside.
/// Just past it, it is a point of the chords beside the end. At the middle it
/// is where the coincident-end floor lays its own point, a rounding off it.
#[test]
fn a_corner_near_an_end_or_at_the_middle_of_its_edge_meshes() {
    let eps = tol().eps();
    let pocket = || diamond(2.0, 2.0, 2.0, (0.5, 3.0));
    for foot in [0.5 + 1e2 * eps, 0.5 + 1e3 * eps, 0.5 + 1e6 * eps, 1.75] {
        let tools = [pocket(), block((2.0, 5.0), (-1.0, 2.0), (foot, 2.5))];
        for (p, at) in poses().iter().enumerate() {
            let what = format!("the box's foot at {foot}, pose {p}");
            let made = cut(&base(), &tools, &[0, 1], at);
            assert_eq!(resting(&made), 4, "{what}: corners on edges");
            meshed(&what, &made.body, 0.05);
        }
    }
}

/// **The point is the corner's own position**, and both faces beside the edge
/// have it: each corner on an edge has a second mesh vertex on it to the bit.
#[test]
fn the_edges_chord_point_is_the_corners_own_position() {
    let tools = [
        diamond(2.0, 2.0, 2.0, (0.5, 3.0)),
        block((2.0, 5.0), (-1.0, 2.0), (0.7, 2.0)),
    ];
    for (p, at) in poses().iter().enumerate() {
        let made = cut(&base(), &tools, &[0, 1], at);
        let mesh = mesh::tessellate(&made.body, 0.05, tol()).unwrap();
        let bits = |p: Point3<f64>| [p.x, p.y, p.z].map(f64::to_bits);
        for (v, _) in made.contacts().vertex_edge() {
            let vertex = made.body.get_vertex(v).unwrap();
            let corner = bits(*made.body.get_point(vertex.point).unwrap());
            let there = mesh.positions.iter().filter(|&&q| bits(q) == corner);
            assert_eq!(there.count(), 2, "pose {p}: the corner and the chord");
        }
    }
}

/// **A body with no such record is chorded as it was**: a box is its eight
/// corners and twelve triangles, and a pocket clear of the box beside it
/// takes no point.
#[test]
fn a_body_with_no_corner_on_an_edge_takes_no_point() {
    let mesh = mesh::tessellate(&base(), 0.05, tol()).unwrap();
    let triangles: usize = mesh.patches.iter().map(|p| p.triangles.len()).sum();
    assert_eq!((mesh.positions.len(), triangles), (8, 12));
    let clear = [
        diamond(2.0, 2.0, 1.0, (0.5, 3.0)),
        block((3.5, 5.0), (-1.0, 0.5), (0.7, 2.0)),
    ];
    let made = cut(&base(), &clear, &[0, 1], &poses()[2]);
    assert_eq!(resting(&made), 0);
    let mesh = mesh::tessellate(&made.body, 0.05, tol()).unwrap();
    assert_eq!(mesh.positions.len(), made.body.vertices().count());
}
