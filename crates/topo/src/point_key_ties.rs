//! **A shared point key is a tie** (`[topology.tiers]`, the finished
//! body): two vertices of one solid that an op put on one point key are
//! one shared vertex to the injectivity question, so the pinch they make
//! certifies at the gate; the same two vertices on two point keys are a
//! meeting no tie states, and cross. In-crate, because the negative
//! moves one vertex onto a point key of its own
//! ([`Body::move_vertices`]).

#![allow(clippy::expect_used, clippy::panic)]

use crate::clearance::{Embedding, GATE_BUDGETS, embedded};
// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
use crate::{AtRestBody, Body, BooleanResult, FaceKey, VertexKey};
use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use std::collections::BTreeSet;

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
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    match crate::union::<AtRestBody<f64>>(&prism, &cube, tol()) {
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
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

/// **A pinched assemble**: the unit cubes `[0, 1]³` and `[1, 2]³` united
/// at their kissing corner [`PINCH_AT`], which keeps one vertex per cube
/// there on one point key, assembled into one solid, the second cube
/// turned by `angle` about the line through the corner along `(1, −1, 0)`.
/// The turn is surgery on the second cube's geometry alone (its carriers
/// replaced in place, its points moved), so the two corners stay on one
/// key and nothing is left orphaned; the second solid's shell is then
/// re-parented into the first. Returns the body and the two corners.
fn bowtie(angle: f64) -> (Body<f64>, [VertexKey; 2]) {
    let cube = |lo: f64| {
        let c = crate::test_support::brick::<f64>(
            (lo, lo + 1.0),
            (lo, lo + 1.0),
            (lo, lo + 1.0),
            tol(),
        );
        crate::finish(crate::Built::of(c), tol()).expect("a cube finishes")
    };
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    let mut out = match crate::union::<AtRestBody<f64>>(&cube(0.0), &cube(1.0), tol()) {
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        Ok(BooleanResult::Body(r)) => r.body.into_body(),
        other => panic!("the kissing cubes unite: {other:?}"),
    };
    let corners = at_pinch(&out);
    let [a, b] = corners.as_slice() else {
        panic!("one vertex per cube at the kiss: {corners:?}");
    };
    let key = out.vertices[*a].point;
    assert_eq!(key, out.vertices[*b].point, "the kiss is on one point key");
    let starts = |body: &Body<f64>, f: FaceKey| -> BTreeSet<VertexKey> {
        body.half_edges
            .iter()
            .filter(|&(he, _)| body.face_of_half_edge(he) == Some(f))
            .map(|(_, h)| h.start)
            .collect()
    };
    let far = |body: &Body<f64>, v: VertexKey| {
        let p = body.points[body.vertices[v].point];
        p.x > 1.5 || p.y > 1.5 || p.z > 1.5
    };
    let (second, first): (Vec<FaceKey>, Vec<FaceKey>) = out
        .faces()
        .map(|(f, _)| f)
        .partition(|&f| starts(&out, f).into_iter().any(|v| far(&out, v)));
    let corner_b = if second.iter().any(|&f| starts(&out, f).contains(a)) {
        *a
    } else {
        *b
    };
    let corner_a = if corner_b == *a { *b } else { *a };
    let mut edges = BTreeSet::new();
    let mut points = BTreeSet::new();
    for &f in &second {
        for (he, h) in out.half_edges.iter() {
            if out.face_of_half_edge(he) == Some(f) {
                edges.insert(h.edge);
            }
        }
        points.extend(starts(&out, f).into_iter().map(|v| out.vertices[v].point));
    }
    points.remove(&key);
    let held_by_first_surface: BTreeSet<_> = first.iter().map(|&f| out.faces[f].surface).collect();
    let held_by_first_curve: BTreeSet<_> = out
        .half_edges
        .iter()
        .filter(|&(he, _)| {
            out.face_of_half_edge(he)
                .is_some_and(|f| first.contains(&f))
        })
        .map(|(_, h)| out.edges[h.edge].curve)
        .collect();
    let axis = UnitVec3::chord(Vec3::new(1.0, -1.0, 0.0)).0;
    let motion = RigidMotion::rotation_about_axis(Point3::from_array(PINCH_AT), axis, angle)
        .expect("a turn about the line");
    let moved = crate::transform::transform_rigid(&out, &motion).expect("the body turns");
    for &f in &second {
        let s = out.faces[f].surface;
        let turned = moved.surfaces[s].clone();
        if held_by_first_surface.contains(&s) {
            out.faces[f].surface = out.surfaces.insert(turned);
        } else {
            out.surfaces[s] = turned;
        }
    }
    for &e in &edges {
        let c = out.edges[e].curve;
        let turned = moved.curves[c].clone();
        if held_by_first_curve.contains(&c) {
            out.edges[e].curve = out.curves.insert(turned);
        } else {
            out.curves[c] = turned;
        }
    }
    for &p in &points {
        out.points[p] = moved.points[p];
    }
    let solids: Vec<_> = out.solids.iter().map(|(k, _)| k).collect();
    let [s0, s1] = solids.as_slice() else {
        panic!("the union keeps the kissing cubes apart: {solids:?}");
    };
    let shells = out.solids[*s1].shells.clone();
    for &sh in &shells {
        out.shells[sh].solid = *s0;
    }
    out.solids[*s0].shells.extend(shells);
    out.solids.remove(*s1);
    out.solid_provenance.remove(*s1);
    (out, [corner_a, corner_b])
}

/// **A pinched assemble is embedded through its point key, and a tie
/// does not hide a crossing elsewhere.** Assembled as built, the two
/// cubes meet only at the tied corner and the question answers
/// `Embedded`. Turned about the line through the corner, the second
/// cube passes through the first away from the tie, and the question
/// answers `Crosses`, tie or no tie: a tie is read at its own vertex,
/// and everything else of both faces is examined. Read over the runs
/// tier 3 would keep ([`crate::Geometric::fixture`]): the assemble is
/// surgery no door builds, and tier 3 refuses its edges' descriptions.
#[test]
fn a_pinched_assemble_is_embedded_and_its_tie_hides_no_crossing() {
    let (still, _) = bowtie(0.0);
    let tied = verdict(&still, &crate::Geometric::fixture(&still));
    assert!(
        matches!(tied, Embedding::Embedded),
        "the assemble as built meets itself only at its tie: {tied:?}"
    );
    let (turned, [a, b]) = bowtie(2.0);
    let through = verdict(&turned, &crate::Geometric::fixture(&turned));
    assert!(
        matches!(through, Embedding::Crosses(_)),
        "the turned cube passes through the other off the tie: {through:?}"
    );
    let mut apart = turned.clone();
    let p = apart.points[apart.vertices[b].point];
    apart
        .move_vertices(&[b], p)
        .expect("the vertex moves onto a key of its own");
    assert_ne!(
        apart.vertices[a].point, apart.vertices[b].point,
        "two point keys"
    );
    let untied = verdict(&apart, &crate::Geometric::fixture(&apart));
    assert!(
        matches!(untied, Embedding::Crosses(_)),
        "untied, the turned assemble crosses: {untied:?}"
    );
}
