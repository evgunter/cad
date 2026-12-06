//! Review probes for PR 8618 (scratch).
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use crate::clearance::{Embedding, GATE_BUDGETS, embedded};
use crate::{AtRestBody, Body, BooleanResult, VertexKey};
use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use std::collections::BTreeSet;

fn tol() -> Tol {
    Tol::witness()
}

fn cube(lo: f64) -> AtRestBody<f64> {
    let c = crate::test_support::mapped_cube::<f64>(
        move |x, y, z| Point3::new(lo + x, lo + y, lo + z),
        tol(),
    );
    crate::finish(crate::Built::of(c), tol()).expect("cube finishes")
}

fn verdict(body: &Body<f64>, of: &crate::Geometric<'_, f64>) -> Embedding {
    let band = Band::linear(tol()).expect("band");
    let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
    let [solid] = solids.as_slice() else {
        panic!("one solid: {solids:?}");
    };
    let faces = body.faces_of_solid(*solid).expect("solid");
    embedded(of, faces, band, GATE_BUDGETS).verdict
}

/// The corner-touching union of [0,1]^3 and [1,2]^3, then cube B rotated
/// by `angle` about the line through (1,1,1) along (1,-1,0), by surgery
/// on B's geometry only. The two corner vertices stay on one key.
fn bowtie(angle: f64) -> (Body<f64>, [VertexKey; 2]) {
    let u = match crate::union::<AtRestBody<f64>>(&cube(0.0), &cube(1.0), tol()) {
        Ok(BooleanResult::Body(r)) => r.body.into_body(),
        other => panic!("union: {other:?}"),
    };
    let corner = Point3::new(1.0, 1.0, 1.0);
    let at: Vec<VertexKey> = u
        .vertex_points()
        .filter(|(_, p)| p.equals_exactly(corner))
        .map(|(v, _)| v)
        .collect();
    let [a, b] = at.as_slice() else {
        panic!("two vertices at the corner: {at:?}");
    };
    let corner_key = u.vertices[*a].point;
    assert_eq!(corner_key, u.vertices[*b].point, "one key");
    // B's vertices: any coordinate > 1 (A's lie in [0,1]^3).
    let is_b = |v: VertexKey| {
        let p = u.points[u.vertices[v].point];
        p.x > 1.0 + 1e-9 || p.y > 1.0 + 1e-9 || p.z > 1.0 + 1e-9
    };
    let b_faces: Vec<_> = u
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| fv(&u, f).into_iter().any(|v| is_b(v)))
        .collect();
    let a_faces: Vec<_> = u
        .faces()
        .map(|(f, _)| f)
        .filter(|f| !b_faces.contains(f))
        .collect();
    let corner_b = if b_faces.iter().any(|&f| fv(&u, f).contains(a)) {
        *a
    } else {
        *b
    };
    let corner_a = if corner_b == *a { *b } else { *a };
    let mut b_edges = BTreeSet::new();
    let mut b_points = BTreeSet::new();
    for &f in &b_faces {
        for (he, h) in u.half_edges.iter() {
            if u.face_of_half_edge(he) == Some(f) {
                b_edges.insert(h.edge);
            }
        }
        for v in fv(&u, f) {
            if u.vertices[v].point != corner_key {
                b_points.insert(u.vertices[v].point);
            }
        }
    }

    let axis = UnitVec3::chord(Vec3::new(1.0, -1.0, 0.0)).0;
    let motion = RigidMotion::rotation_about_axis(corner, axis, angle).unwrap();
    let m = crate::transform::transform_rigid(&u, &motion).unwrap();
    let mut out = u.clone();
    for &f in &b_faces {
        let s = out.faces[f].surface;
        let fresh = out.surfaces.insert(m.surfaces[s].clone());
        out.faces[f].surface = fresh;
    }
    for &e in &b_edges {
        let c = out.edges[e].curve;
        let fresh = out.curves.insert(m.curves[c].clone());
        out.edges[e].curve = fresh;
    }
    for &p in &b_points {
        out.points[p] = m.points[p];
    }
    // One solid: re-parent the second solid's shells into the first.
    let solids: Vec<_> = out.solids.iter().map(|(k, _)| k).collect();
    if let [s0, s1] = solids.as_slice() {
        let moved = out.solids[*s1].shells.clone();
        for sh in &moved {
            out.shells[*sh].solid = *s0;
        }
        out.solids[*s0].shells.extend(moved);
        out.solids.remove(*s1);
    }
    (out, [corner_a, corner_b])
}

fn fv(u: &Body<f64>, f: crate::FaceKey) -> BTreeSet<VertexKey> {
    u.half_edges
        .iter()
        .filter(|&(he, _)| u.face_of_half_edge(he) == Some(f))
        .map(|(_, h)| h.start)
        .collect()
}

fn report(what: &str, body: &Body<f64>) -> Embedding {
    let fixture = verdict(body, &crate::Geometric::fixture(body));
    eprintln!("{what}: fixture -> {fixture:?}");
    match crate::geometric(body, tol()) {
        Ok(g) => eprintln!("{what}: tier3 -> {:?}", verdict(body, &g)),
        Err(e) => eprintln!("{what}: tier3 refuses: {e:?}"),
    }
    fixture
}

#[test]
fn probe_bowtie_tied_crossing_does_not_embed() {
    let (still, _) = bowtie(0.0);
    let v0 = report("bowtie identity", &still);
    for ang in [2.0_f64, 2.6] {
        let (crossed, [a, b]) = bowtie(ang);
        let what = format!("bowtie rotated {ang}");
        let v = report(&what, &crossed);
        assert!(
            !matches!(v, Embedding::Embedded),
            "{what}: crossing body reads Embedded"
        );
        // the same, keys apart
        let mut apart = crossed.clone();
        let p = *apart.get_point(apart.vertices[b].point).unwrap();
        apart.move_vertices(&[b], p).unwrap();
        assert_ne!(apart.vertices[a].point, apart.vertices[b].point);
        let w = report(&format!("{what} apart"), &apart);
        assert!(
            !matches!(w, Embedding::Embedded),
            "{what} apart reads Embedded"
        );
    }
    assert!(matches!(v0, Embedding::Embedded), "identity bowtie: {v0:?}");
}
