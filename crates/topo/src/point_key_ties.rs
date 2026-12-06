//! **A shared point key is a tie** (`[topology.tiers]`, the finished
//! body): two vertices of one solid that an op put on one point key are
//! one shared vertex to the injectivity question, so the pinch they make
//! certifies at the gate; the same two vertices on two point keys are a
//! meeting no tie states, and cross. In-crate, because the negative
//! moves one vertex onto a point key of its own
//! ([`Body::move_vertices`]).

#![allow(clippy::expect_used, clippy::panic)]

use crate::clearance::{Embedding, GATE_BUDGETS, embedded};
use crate::{AtRestBody, Body, BooleanResult, VertexKey};
use geom_core::{Band, Point3, Tol};

fn tol() -> Tol {
    Tol::witness()
}

const PINCH_AT: [f64; 3] = [1.0, 1.0, 1.0];

/// **The L-prism united with a tilted cube through its reflex top
/// corner** at `m`, the cube's bottom face on the plane through
/// [`PINCH_AT`] with normal `m`: one solid that keeps one vertex per
/// cone at the corner, on one point key, which no record states. Built
/// and finished by the Boolean, so its gate passed.
fn pinch(m: [f64; 3]) -> AtRestBody<f64> {
    let prism = crate::test_support::prism::<f64>(
        &[
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ],
        1.0,
        tol(),
    );
    let prism = crate::finish(crate::Built::of(prism.body), tol()).expect("the prism finishes");
    let unit = |v: [f64; 3]| {
        let n = v.iter().map(|c| c * c).sum::<f64>().sqrt();
        v.map(|c| c / n)
    };
    let m = unit(m);
    let u = unit([m[1], -m[0], 0.0]);
    let w = [
        m[1] * u[2] - m[2] * u[1],
        m[2] * u[0] - m[0] * u[2],
        m[0] * u[1] - m[1] * u[0],
    ];
    let (side, v) = (4.0, PINCH_AT);
    let cube = crate::test_support::mapped_cube::<f64>(
        move |x, y, z| {
            let (a, b, c) = (side * (x - 0.5), side * (y - 0.5), side * z);
            Point3::new(
                v[0] + a * u[0] + b * w[0] + c * m[0],
                v[1] + a * u[1] + b * w[1] + c * m[1],
                v[2] + a * u[2] + b * w[2] + c * m[2],
            )
        },
        tol(),
    );
    let cube = crate::finish(crate::Built::of(cube), tol()).expect("the cube finishes");
    match crate::union::<AtRestBody<f64>>(&prism, &cube, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("{m:?}: the pinched union finishes at the gate: {other:?}"),
    }
}

/// The vertices of `body` at the pinch.
fn at_pinch(body: &Body<f64>) -> Vec<VertexKey> {
    body.vertex_points()
        .filter(|(_, p)| p.equals_exactly(Point3::from_array(PINCH_AT)))
        .map(|(v, _)| v)
        .collect()
}

/// The question the gate asks of `body`'s one solid, over `of`.
fn verdict(body: &Body<f64>, of: &crate::Geometric<'_, f64>) -> Embedding {
    let band = Band::linear(tol()).expect("the witness tolerance has a band");
    let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
    let [solid] = solids.as_slice() else {
        panic!("the pinch is one solid: {solids:?}");
    };
    let faces = body.faces_of_solid(*solid).expect("the solid resolves");
    embedded(of, faces, band, GATE_BUDGETS).verdict
}

/// **The Boolean's pinch is embedded, and only through its point key.**
/// The union keeps two vertices on one point key at the corner and
/// finishes; the question reads them as one
/// shared vertex and answers `Embedded`. Moved onto two point keys at
/// the same place, nothing states the meeting, and the same question
/// answers `Crosses`: the gate infers no tie from where two vertices lie.
#[test]
fn a_pinch_on_one_point_key_is_embedded_and_on_two_crosses() {
    let body = pinch([1.0, 1.3, 0.7]).into_body();
    let copies = at_pinch(&body);
    let [a, b] = copies.as_slice() else {
        panic!("one vertex per cone at the pinch: {copies:?}");
    };
    let key = |v: VertexKey| body.get_vertex(v).expect("a live vertex").point;
    assert_eq!(
        key(*a),
        key(*b),
        "the pinch's two vertices share a point key"
    );
    let geometric = crate::geometric(&body, tol()).expect("the pinch passes tier 3");
    let tied = verdict(&body, &geometric);
    assert!(
        matches!(tied, Embedding::Embedded),
        "on one point key the pinch is a tie: {tied:?}"
    );

    // Tier 3 refuses two vertices on two keys at one place
    // (`JoinableVertexAtRest`), so both bodies are read over the runs
    // tier 3 would keep and nothing it decides: the point key is the one
    // difference between them.
    let fixture = verdict(&body, &crate::Geometric::fixture(&body));
    assert!(
        matches!(fixture, Embedding::Embedded),
        "the tied pinch over the fixture's facts: {fixture:?}"
    );
    let mut apart = body.clone();
    let p = *apart
        .get_point(key(*b))
        .expect("the vertex's point resolves");
    apart
        .move_vertices(&[*b], p)
        .expect("the vertex moves onto a key of its own");
    assert_ne!(
        apart.get_vertex(*a).expect("a live vertex").point,
        apart.get_vertex(*b).expect("a live vertex").point,
        "the two vertices are on two point keys"
    );
    let place = |v: VertexKey| apart.vertex_points().find(|&(k, _)| k == v).map(|(_, p)| p);
    assert!(
        place(*a)
            .zip(place(*b))
            .is_some_and(|(p, q)| p.equals_exactly(q)),
        "the two vertices are at one place"
    );
    let untied = verdict(&apart, &crate::Geometric::fixture(&apart));
    assert!(
        matches!(untied, Embedding::Crosses(_)),
        "two point keys at one place are a meeting no tie states: {untied:?}"
    );
}
