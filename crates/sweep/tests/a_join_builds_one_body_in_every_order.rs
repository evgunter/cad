//! **A boolean's join builds one body whatever order its segments are
//! joined in.** The list of segments says what is joined. A ring is whole
//! when it is read, and which segment closes it, or what stands loose beside
//! it, is no fact of the body.
//!
//! The segments are joined in every rotation of the list, forwards and
//! backwards (`topo::join_segments_in_order`), and each result is held to
//! the first: its faces with their rings, by where their vertices stand, the
//! faces to a surface record, its contacts by the cells that they name, and
//! tiers 3 and 3′. The edges are
//! not made in one order under all of them, so the orders are really taken.
//!
//! Red where a ring's run that captures a half held on another ring is
//! refused (the wedges and the pinched island), where a run on one line is
//! read against the chord that closes it and not against its own longest
//! extent (the wedges), or where the paths that wind an island aim at its
//! closing chord alone (the plug).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::{Profile, SketchPlane};
use std::collections::BTreeMap;
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::test_support as fixtures;
use topo::{
    AtRestBody, Backing, Body, BooleanOp, BooleanResult, Cell, LoopKey, VertexKey,
    join_segments_in_order,
};

pub(crate) fn tol() -> Tol {
    Tol::witness()
}

/// A body by where its cells stand, whatever their keys.
#[derive(Debug, PartialEq)]
pub(crate) struct Shape {
    /// Each face's outer loop and rings, each loop from its least vertex.
    faces: Vec<(Vec<String>, Vec<Vec<String>>)>,
    /// How many faces stand on each surface record.
    to_a_record: Vec<usize>,
    edges: usize,
    solids: usize,
    /// Each contact record's two cells.
    contacts: Vec<[String; 2]>,
}

/// Where a point stands, finer than the least length any of these bodies
/// holds.
fn place(p: Point3<f64>) -> String {
    let on = |x: f64| (x * 4.0 / tol().eps()).round() + 0.0;
    format!("{} {} {}", on(p.x), on(p.y), on(p.z))
}

/// Each contact record by its two cells, a cell by its kind and where it stands,
/// with what each decision that it cites says of which cells of the operands: one
/// list for one pair of operands, whatever the order of the join.
pub(crate) fn contacts(result: &topo::BooleanBody<f64>) -> Vec<([String; 2], Vec<String>)> {
    let body = &result.body;
    let at = |v: VertexKey| {
        let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        place(*p)
    };
    let around = |l: LoopKey| {
        let points: Vec<String> = body.loop_vertices(l).unwrap().into_iter().map(at).collect();
        (0..points.len())
            .map(|k| [&points[k..], &points[..k]].concat())
            .min()
            .unwrap_or_default()
    };
    let cell = |c: Cell| match c {
        Cell::Vertex(v) => format!("vertex {}", at(v)),
        Cell::Edge(e) => {
            let (from, to) = body.edge_vertices(e).unwrap();
            let mut ends = [from, to].map(at);
            ends.sort();
            let middle = body.edge(e).unwrap().certified().unwrap().mid_point();
            format!("edge {ends:?} by {}", place(middle))
        }
        Cell::Face(f) => {
            let face = body.get_face(f).unwrap();
            let mut rings: Vec<_> = face.rings.iter().map(|&l| around(l)).collect();
            rings.sort();
            format!("face {:?} about {rings:?}", around(face.outer))
        }
    };
    let mut contacts: Vec<_> = result
        .contacts()
        .rows()
        .iter()
        .map(|row| {
            let mut cells = row.record.cells().map(cell);
            cells.sort();
            let mut cites: Vec<_> = row
                .cites
                .iter()
                .map(|cited| match cited {
                    Backing::Decided(row) => {
                        let row = &result.coincidences[row as usize];
                        let of = (&row.cells, &row.more, row.relation, row.site);
                        format!("{of:?}")
                    }
                    carried @ Backing::Carried { .. } => format!("{carried:?}"),
                })
                .collect();
            cites.sort();
            (cells, cites)
        })
        .collect();
    contacts.sort();
    contacts
}

pub(crate) fn shape(result: &topo::BooleanBody<f64>) -> Shape {
    let body = &result.body;
    let at = |v: VertexKey| {
        let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        place(*p)
    };
    let around = |l: LoopKey| {
        let points: Vec<String> = body.loop_vertices(l).unwrap().into_iter().map(at).collect();
        (0..points.len())
            .map(|k| [&points[k..], &points[..k]].concat())
            .min()
            .unwrap_or_default()
    };
    let mut records: BTreeMap<_, usize> = BTreeMap::new();
    let mut faces = Vec::new();
    for (_, face) in body.faces() {
        *records.entry(face.surface).or_default() += 1;
        let mut rings: Vec<_> = face.rings.iter().map(|&l| around(l)).collect();
        rings.sort();
        faces.push((around(face.outer), rings));
    }
    faces.sort();
    let mut to_a_record: Vec<usize> = records.into_values().collect();
    to_a_record.sort_unstable();
    Shape {
        faces,
        to_a_record,
        edges: body.edges().count(),
        solids: body.solids().count(),
        contacts: contacts(result)
            .into_iter()
            .map(|(cells, _)| cells)
            .collect(),
    }
}

/// `a op b` built with its segments in each order, `segments` of them.
#[track_caller]
fn one_body((op, segments): (BooleanOp, usize), a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    let (_, sites) = fixtures::boolean_segment_sites(op, a, b, tol())
        .unwrap()
        .unwrap();
    assert_eq!(sites.len(), segments, "the pose: the join's segments");
    let mut first = None;
    // The edges in the order they were made in, once for each order that
    // makes them so.
    let mut made = std::collections::BTreeSet::new();
    for turned in 0..segments {
        let forward: Vec<usize> = (0..segments).map(|i| (i + turned) % segments).collect();
        let back: Vec<usize> = forward.iter().rev().copied().collect();
        for order in [forward, back] {
            join_segments_in_order(Some(order.clone()));
            let built = match op {
                BooleanOp::Union => topo::union(a, b, tol()),
                BooleanOp::Intersect => topo::intersect(a, b, tol()),
                BooleanOp::Subtract => topo::subtract(a, b, tol()),
            };
            join_segments_in_order(None);
            let Ok(BooleanResult::Body(built)) = built else {
                panic!("{order:?}: {built:?}");
            };
            assert_eq!(
                topo::validate_geometric(&built.body, tol()),
                Ok(()),
                "{order:?}"
            );
            assert_eq!(
                topo::validate_pseudomanifold(&built.body, built.contacts(), tol()),
                Ok(()),
                "{order:?}"
            );
            made.insert(edges_as_made(&built.body));
            let got = shape(&built);
            let first = first.get_or_insert_with(|| shape(&built));
            assert_eq!(&got, first, "{order:?}");
        }
    }
    assert!(made.len() > 1, "no order but the list's own was joined in");
}

/// Where each edge's middle stands, in arena order.
fn edges_as_made(body: &Body<f64>) -> Vec<String> {
    body.edges()
        .map(|(e, _)| {
            let curve = body.edge(e).unwrap().certified().unwrap();
            let (t0, t1) = curve.params();
            place(curve.carrier().mid_point(t0, t1))
        })
        .collect()
}

/// The prism over the `(y, z)` `profile`, counterclockwise, over `x`.
pub(crate) fn prism(profile: &[(f64, f64)], x: (f64, f64)) -> AtRestBody<f64> {
    let mut body = Body::<f64>::new();
    let at = |y, z, x| Point3::new(x, y, z);
    let faces = fixtures::FaceGeometry::Certified;
    fixtures::prism_ops(&mut body, profile, x, at, faces, tol());
    fixtures::describe_as_intersections(&mut body, tol());
    finished("a prism", body, tol())
}

/// Three wedges along the line `y = 2, z = 1`, two over `x` in `[0, 1]` and
/// one from `x = 0.5` on, and a slab whose top holds the line. The slab's
/// ring holds the line's two halves and the whole of it, and rings beside it.
#[test]
fn three_wedges_on_a_slabs_top_are_one_body_in_every_order() {
    let wedge = |p: (f64, f64), q: (f64, f64), x| {
        prism(
            &[(2.0, 1.0), (2.0 + p.0, 1.0 + p.1), (2.0 + q.0, 1.0 + q.1)],
            x,
        )
    };
    let united = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the lumps unite: {other:?}"),
    };
    let under = wedge((-0.8, 0.0), (-0.8, -0.8), (0.0, 1.0));
    let on = wedge((0.6, 0.0), (0.6, 0.6), (0.0, 1.0));
    let third = wedge((0.7, 0.7), (0.0, 0.7), (0.5, 1.5));
    let lumps = united(&united(&under, &on), &third);
    let slab = prism(
        &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)],
        (-1.0, 3.0),
    );
    one_body((BooleanOp::Union, 9), &lumps, &slab);
}

/// The holed block and the cube of
/// `an_island_face_pinched_to_its_holes_ring_stays_its_own_face`: the block's
/// hole corner stands inside the cube's near face, which keeps an island
/// pinched to its own ring.
#[test]
fn an_island_pinched_to_its_ring_is_one_body_in_every_order() {
    use crate::join_pierce_runs_sweep::{cube_at, direction, frame};
    let mut block = fixtures::holed_block::<f64>(2.0, &[1.0], tol());
    fixtures::describe_as_intersections(&mut block, tol());
    let block = finished("the holed block", block, tol());
    let cube = cube_at(
        [0.5, 0.5, 2.0],
        frame(direction(6, 0), 0.0),
        [-2.0, -2.0, 0.0],
    );
    let cube = finished("the cube", cube, tol());
    one_body((BooleanOp::Union, 13), &block, &cube);
}

/// The bar of `a_thin_plug_met_with_its_pipe_is_the_plug`, aslant: a triangle
/// a few tens of ε across, through a pipe's wall. No path to the middle of
/// its shortest side is read.
#[test]
fn a_thin_plug_is_one_body_in_every_order() {
    let circle = profile::circle(Point2::new(0.0, 0.0), 1.0, tol()).unwrap();
    let section = Profile::new(SketchPlane::yz(), vec![circle.into()])
        .validate(tol())
        .unwrap();
    let along = Extrusion::straight(4.0, ExtrudeSide::Along);
    let pipe = finished(
        "the pipe",
        extrude(&section, along, tol()).unwrap().body,
        tol(),
    );
    let e = tol().eps();
    let (w, l) = (24.0 * e, 40.0 * e);
    let (x, y) = (1.7, 0.1);
    let far = (x + 0.6 * l, y + 0.8 * l);
    let triangle = [(x, y), far, (far.0 - 0.8 * w, far.1 + 0.6 * w)];
    let bar = fixtures::prism_z::<f64>(&triangle, 0.5, 1.5, tol()).body;
    let bar = finished("the bar", bar, tol());
    one_body((BooleanOp::Intersect, 3), &bar, &pipe);
}
