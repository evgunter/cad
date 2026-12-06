//! **A recorded tie is read as shared, and only there**
//! (`[topology.tiers]`, the finished body): two vertices a confirmed
//! record ties are one shared vertex to the injectivity question, and
//! every other place of both faces is still examined. In-crate, because
//! the pinches are moved onto point keys of their own
//! ([`Body::move_vertices`]) and the ties are kept on the verdict by hand.

#![allow(clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::clearance::{Embedding, GATE_BUDGETS, embedded};
use crate::rest_facts::RecordTies;
use crate::{AtRestBody, Body, BooleanResult, VertexKey};
use geom_core::{Band, Point3, Tol};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).expect("the witness tolerance has a band")
}

const TOP: [f64; 3] = [1.0, 1.0, 1.0];
const BOTTOM: [f64; 3] = [1.0, 1.0, 0.0];

/// **A cube of side `side` resting on the plane through `at` with normal
/// `m`, on `m`'s side.**
fn cube_at(at: [f64; 3], m: [f64; 3], side: f64) -> AtRestBody<f64> {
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
    let cube = crate::test_support::mapped_cube::<f64>(
        move |x, y, z| {
            let (a, b, c) = (side * (x - 0.5), side * (y - 0.5), side * z);
            Point3::new(
                at[0] + a * u[0] + b * w[0] + c * m[0],
                at[1] + a * u[1] + b * w[1] + c * m[1],
                at[2] + a * u[2] + b * w[2] + c * m[2],
            )
        },
        tol(),
    );
    crate::finish(crate::Built::of(cube), tol()).expect("the cube finishes")
}

/// **The L-prism pinched by a small tilted cube at each end of its reflex
/// edge**, [`TOP`] and [`BOTTOM`]: one solid that keeps one vertex per
/// cone at each pinch, on one point key. Built and finished by the
/// Boolean, so its gate passed.
fn two_pinches() -> Body<f64> {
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
    let union = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| match crate::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the pinched union finishes at the gate: {other:?}"),
    };
    let top = union(&prism, &cube_at(TOP, [1.0, 1.3, 0.7], 0.5));
    union(&top, &cube_at(BOTTOM, [1.0, 1.3, -0.7], 0.5)).into_body()
}

/// The two vertices of `body` at `at`.
fn at_pinch(body: &Body<f64>, at: [f64; 3]) -> [VertexKey; 2] {
    let copies: Vec<VertexKey> = body
        .vertex_points()
        .filter(|(_, p)| p.equals_exactly(Point3::from_array(at)))
        .map(|(v, _)| v)
        .collect();
    copies
        .try_into()
        .unwrap_or_else(|c| panic!("one vertex per cone at {at:?}: {c:?}"))
}

/// The question the gate asks of `body`'s one solid, over the runs tier
/// 3 would keep ([`crate::Geometric::fixture`]) and the vertex ties
/// `tied`, kept as tier 3′ keeps a confirmed record's.
fn verdict(body: &Body<f64>, tied: &[[VertexKey; 2]]) -> Embedding {
    let fixture = crate::Geometric::fixture(body);
    let mut facts = fixture.facts().clone();
    facts.keep_record_ties(
        body,
        RecordTies {
            vertices: tied.to_vec(),
            edges: Vec::new(),
        },
        band(),
    );
    let of = crate::Geometric::new(body, Arc::new(facts));
    let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
    let [solid] = solids.as_slice() else {
        panic!("the two pinches are one solid: {solids:?}");
    };
    let faces = body.faces_of_solid(*solid).expect("the solid resolves");
    embedded(&of, faces, band(), GATE_BUDGETS).verdict
}

/// **Two vertices a record ties are one shared vertex, and the faces at
/// them are still asked everywhere else.** The prism pinched at both ends
/// of its reflex edge, each pinch's second vertex moved onto a point key
/// of its own, so no point key states either meeting. Tied by record at
/// both, the solid is embedded. Tied at one, the question finds the other
/// pinch, a meeting no tie states, and answers `Crosses` there: the tie
/// excused its own place and nothing else of the faces that hold it (the
/// prism's two walls hold both pinches).
#[test]
fn a_recorded_vertex_tie_is_shared_and_only_there() {
    let mut body = two_pinches();
    let [ta, tb] = at_pinch(&body, TOP);
    let [ba, bb] = at_pinch(&body, BOTTOM);
    for v in [tb, bb] {
        let key = body.get_vertex(v).expect("a live vertex").point;
        let p = *body.get_point(key).expect("the vertex's point resolves");
        body.move_vertices(&[v], p)
            .expect("the vertex moves onto a key of its own");
    }
    let key = |v: VertexKey| body.get_vertex(v).expect("a live vertex").point;
    assert!(
        key(ta) != key(tb) && key(ba) != key(bb),
        "each pinch's two vertices are on two point keys"
    );
    let both = verdict(&body, &[[ta, tb], [ba, bb]]);
    assert!(
        matches!(both, Embedding::Embedded),
        "both pinches tied by record: {both:?}"
    );
    let holds = |face, at: [f64; 3]| {
        body.face(face).is_some_and(|f| {
            f.boundary().any(|m| {
                body.vertex_points()
                    .any(|(v, p)| v == m.vertex() && p.equals_exactly(Point3::from_array(at)))
            })
        })
    };
    for (tied, other, at) in [([ta, tb], BOTTOM, "bottom"), ([ba, bb], TOP, "top")] {
        let one = verdict(&body, &[tied]);
        let Embedding::Crosses(crossing) = &one else {
            panic!("tied at one pinch, the {at} one is a meeting no tie states: {one:?}");
        };
        let (a, b) = crossing.faces;
        assert!(
            holds(a, other) && holds(b, other),
            "the crossing is at the untied {at} pinch: {crossing:?}"
        );
    }
}
