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
    AtRestBody, Body, BooleanOp, BooleanResult, Cell, LoopKey, VertexKey, join_segments_in_order,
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
    // A cell by its kind and where it stands.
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
            cells
        })
        .collect();
    contacts.sort();
    Shape {
        faces,
        to_a_record,
        edges: body.edges().count(),
        solids: body.solids().count(),
        contacts,
    }
}

