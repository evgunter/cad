//! Review-A probes (never merged): faces sharing a vertex alone that cross away from it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::clearance::{Budgets, Embedding};
use crate::polyhedron_by_euler_ops::{P, topology};
use crate::test_support_fixtures::{describe_as_intersections, line, plane_every_face};
use geom_core::{Band, Point3, Tol};
use std::collections::BTreeMap;

type T = f64;

fn tol() -> Tol {
    Tol::witness()
}

fn pt(p: P) -> Point3<T> {
    Point3::new(p[0], p[1], p[2])
}

/// f0 in z = 0; f2 in z = t·(y − k·x) through V, crossing f0 along y = k x away from V.
/// `shift` moves f2 rigidly in z (shift 0 keeps V shared).
fn fan(t: f64, k: f64, f2: [[f64; 2]; 4]) -> (crate::polyhedron_by_euler_ops::Built<T>, Vec<crate::FaceKey>) {
    let z2 = |p: [f64; 2]| [p[0], p[1], t * (p[1] - k * p[0])];
    let corners: Vec<(&'static str, P)> = vec![
        ("V", [0.0, 0.0, 0.0]),
        ("r0", [4.0, -1.0, 0.0]),
        ("r1", [4.0, 1.0, 0.0]),
        ("r2", [1.0, 0.3, 0.0]),
        ("r4", z2(f2[0])),
        ("r5", z2(f2[1])),
        ("r6", z2(f2[2])),
        ("r7", z2(f2[3])),
        ("p", [1.2, 0.5, 1.0]),
        ("q", [-1.0, -0.3, 1.0]),
        ("W", [2.0, 0.0, -3.0]),
    ];
    let faces: &crate::polyhedron_by_euler_ops::Faces = &[
        ("f0", &["V", "r0", "r1", "r2"]),
        ("f1a", &["V", "r2", "p"]),
        ("f1b", &["V", "p", "r4"]),
        ("f2", &["V", "r4", "r5", "r6", "r7"]),
        ("f3a", &["V", "r7", "q"]),
        ("f3b", &["V", "q", "r0"]),
        ("b0", &["W", "r1", "r0"]),
        ("b1", &["W", "r2", "r1"]),
        ("b2a", &["W", "p", "r2"]),
        ("b2b", &["W", "r4", "p"]),
        ("b3", &["W", "r5", "r4"]),
        ("b4", &["W", "r6", "r5"]),
        ("b5", &["W", "r7", "r6"]),
        ("b5a", &["W", "q", "r7"]),
        ("b6", &["W", "r0", "q"]),
    ];
    let pos: BTreeMap<&str, P> = corners.iter().copied().collect();
    let spec = |a: &str, b: &str| line(pt(pos[a]), pt(pos[b]));
    let (mut built, _) = topology(&corners, faces, &spec);
    plane_every_face(&mut built.body, tol());
    describe_as_intersections(&mut built.body, tol());
    let pair = vec![built.faces["f0"], built.faces["f2"]];
    (built, pair)
}

fn budgets(pairs: usize) -> Budgets {
    Budgets {
        max_cell_depth: crate::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: pairs,
    }
}

fn run(name: &str, t: f64, k: f64, f2: [[f64; 2]; 4]) -> Embedding {
    let (built, pair) = fan(t, k, f2);
    let geometric = match crate::geometric(&built.body, tol()) {
        Ok(g) => g,
        Err(e) => {
            println!("PROBE {name} t={t:e} k={k}: tier 3 refused: {e:?}");
            return Embedding::Embedded; // marker only; asserted below by name
        }
    };
    let band = Band::linear(tol()).unwrap();
    let pairs = std::env::var("PROBE_PAIRS").ok().and_then(|s| s.parse().ok()).unwrap_or(1 << 16);
    let v = crate::clearance::embedded(&geometric, pair, band, budgets(pairs)).verdict;
    println!("PROBE {name} t={t:e} k={k}: {v:?}");
    v
}

/// f2's near-V wedge (31°–56°) is clear of f0's (−14°–17°); its far vertex b sits inside f0.
const HOOK: [[f64; 2]; 4] = [[1.5, 0.9], [3.5, 0.0], [3.9, 0.5], [1.0, 1.5]];

#[test]
fn review_a_vertex_alone_crossing_away_from_v() {
    let mut bad = Vec::new();
    for &(name, t, k) in &[
        ("transversal", 0.3, 0.1),
        ("shallow", 1e-3, 0.1),
        ("within-band", 1e-10, 0.1),
        ("sub-ulp", 1e-17, 0.1),
        ("coplanar", 0.0, 0.1),
        ("within-band-apart", 1e-10, -0.5),
    ] {
        let v = run(name, t, k, HOOK);
        if matches!(v, Embedding::Embedded) {
            bad.push(name);
        }
    }
    assert!(bad.is_empty(), "false Embedded (or tier-3 refusal) at {bad:?}");
}
