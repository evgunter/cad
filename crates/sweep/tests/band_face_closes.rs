//! **A blend's size stops where the face between its bands closes** (the
//! crate README, "Where a band ends, and where it turns"): asked for a
//! whole rim, a fillet or a chamfer moves every side of the face in, and at
//! some size nothing is left of it, or it falls into pieces. Past that each
//! corner and each band can still be read, so it is the trims together that
//! say so.
//!
//! # The oracle
//!
//! The size at which each outline closes, by hand: a triangle's and a pie
//! slice's incircle, and for a corner that points in the size at which its
//! trims' crossing, `r/sin` of half its angle away from it, meets the side
//! across.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/sweep/src/blend/",
    "crates/sweep/tests/band_round_turn.rs",
];

use geom_core::{Point3, Tol, Vec3};
use sweep::blend::{BlendDecision, BlendError, UnbuiltEnd};
use sweep::test_support::{at_rest, sketch_from_axes};
use topo::{AtRestBody, EdgeKey, validate_geometric};

use super::band_round_turn::{
    Outline, VERBS, Verb, arc, at_height, edges_where, prism, tol, volume,
};

/// The plate over `o`, 4 high, and its top rim.
fn plate(o: &Outline) -> (AtRestBody<f64>, Vec<EdgeKey>) {
    let body = at_rest(&prism::<f64>(o, at_height(0.0), 4.0), tol());
    let rim = edges_where(&body, |p| (p.z - 4.0).abs() < 1e-9);
    assert_eq!(rim.len(), o.len(), "FIXTURE: the top rim");
    (body, rim)
}

/// A pie slice of the unit disc, `degrees` wide.
fn pie(degrees: f64) -> Outline {
    let (y, x) = degrees.to_radians().sin_cos();
    vec![(0.0, 0.0, 0.0), (1.0, 0.0, arc(degrees)), (x, y, 0.0)]
}

/// The blend builds, is valid at rest, meshes, and moves the oracle's volume.
fn holds(
    what: &str,
    (body, rim): (&AtRestBody<f64>, &[EdgeKey]),
    verb: Verb,
    size: f64,
    o: &Outline,
) {
    let out = verb
        .apply::<f64>(body, rim, size)
        .unwrap_or_else(|e| panic!("{what}, {verb:?} {size}: {e}"));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let mesh = mesh::tessellate(&out.body, 0.01, tol())
        .unwrap_or_else(|e| panic!("{what}, {verb:?} {size}: no mesh: {e:?}"));
    mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    let ((v0, w0), (v1, w1)) = (volume::<f64>(body), volume::<f64>(&out.body));
    let truth = verb.moves(o, size, 1.0);
    assert!(
        (v0 - v1 - truth).abs() <= w0 + w1 + 1e-9,
        "{what}, {verb:?} {size}: moved {}, not {truth}",
        v0 - v1
    );
}

/// The size that a refusal of a face that closes names, and its sentence.
fn closes(got: Result<sweep::blend::Blended<f64>, BlendError>) -> Result<(f64, String), String> {
    match got {
        Err(e @ BlendError::UnbuiltEnd(UnbuiltEnd::FaceCloses { below, margin, .. })) => {
            assert_eq!(margin.predicate, BlendDecision::FaceTrims.erased());
            let ended = e.render(geom_brep::recourse::Reading::Build);
            assert!(ended.contains("use a smaller size"), "{ended}");
            Ok((below, e.to_string()))
        }
        Err(e @ BlendError::UnbuiltEnd(UnbuiltEnd::BandsApart { below, .. })) => {
            Ok((below, e.to_string()))
        }
        Ok(_) => Err("built".into()),
        Err(e) => Err(format!("{e:?}")),
    }
}

/// **To just under the size at which the face closes both verbs build, and
/// from there up both refuse and name it**, at sizes just past it and well
/// past, where the bands of a pie's corner have come apart too.
fn closes_at(cases: Vec<(&str, Outline, f64)>) {
    for (what, o, limit) in cases {
        let (body, rim) = plate(&o);
        for verb in VERBS {
            for share in [0.5, 0.98] {
                holds(what, (&body, &rim), verb, limit * share, &o);
            }
            for share in [1.001, 1.1, 1.3] {
                let (below, told) = closes(verb.apply::<f64>(&body, &rim, limit * share))
                    .unwrap_or_else(|e| panic!("{what}, {verb:?} at {share} of the limit: {e}"));
                assert!((below - limit).abs() < 2e-9, "{what}: {below}, not {limit}");
                assert!(
                    told.contains("is left") && told.contains("only below"),
                    "{told}"
                );
            }
        }
    }
}

#[test]
fn a_triangle_closes_at_its_incircle() {
    let lines = |v: [(f64, f64); 3]| v.iter().map(|&(x, y)| (x, y, 0.0)).collect::<Outline>();
    let root = 0.75_f64.sqrt();
    closes_at(vec![
        (
            "a right triangle",
            lines([(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]),
            1.0 - 0.5_f64.sqrt(),
        ),
        ("a 3-4-5", lines([(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)]), 1.0),
        (
            "an equilateral",
            lines([(0.0, 0.0), (1.0, 0.0), (0.5, root)]),
            root / 3.0,
        ),
    ]);
}

#[test]
fn a_pie_slice_closes_at_its_incircle() {
    // Past a half turn it is the slice's tip, which points in, that reaches
    // the arc across it, and at the same share of its angle.
    let limit = |degrees: f64| {
        let half = (0.5 * degrees).to_radians().sin();
        half / (1.0 + half)
    };
    let cases = [
        ("45°", 45.0),
        ("90°", 90.0),
        ("120°", 120.0),
        ("250°", 250.0),
        ("300°", 300.0),
    ];
    closes_at(
        cases
            .into_iter()
            .map(|(what, degrees)| (what, pie(degrees), limit(degrees)))
            .collect(),
    );
}

/// A block with a notch that points at the side across it, `half` its half
/// width at the mouth and 1 deep, over a floor 1 thick.
fn notched(half: f64) -> Outline {
    vec![
        (0.0, 0.0, 0.0),
        (3.0, 0.0, 0.0),
        (3.0, 2.0, 0.0),
        (1.5 + half, 2.0, 0.0),
        (1.5, 1.0, 0.0),
        (1.5 - half, 2.0, 0.0),
        (0.0, 2.0, 0.0),
    ]
}

/// **A corner that points in closes the face where its trims reach the side
/// across**, though no side of it has run out.
#[test]
fn a_notch_closes_where_it_reaches_across() {
    let half: f64 = 0.2;
    let sin = half / half.hypot(1.0);
    closes_at(vec![("a notch", notched(half), sin / (1.0 + sin))]);
}

/// **Neither a turn in space, nor every edge asked for, changes the size at
/// which it closes**: a triangle in a turned pose, and its chamfer with the
/// uprights and the bottom too, whose fillet the uprights' own screen meets
/// first.
#[test]
fn a_turned_triangle_and_every_edge_close_alike() {
    let o = vec![(0.0, 0.0, 0.0), (4.0, 0.0, 0.0), (0.0, 3.0, 0.0)];
    let n = Vec3::new(1.0, -2.0, 0.5).normalize();
    let (u, v) = n.orthonormal_basis();
    let foot = Point3::new(3.0, -0.2, 0.7);
    let plane = sketch_from_axes(foot, u, v, Tol::witness());
    let body = at_rest(&prism::<f64>(&o, plane, 4.0), tol());
    let rim = edges_where(&body, |p| ((p - foot).dot(n) - 4.0).abs() < 1e-9);
    assert_eq!(rim.len(), 3, "FIXTURE: the top rim");
    let every = topo::query::all_edges(&body);
    for verb in VERBS {
        holds("turned", (&body, &rim), verb, 0.98, &o);
        let (below, _) = closes(verb.apply::<f64>(&body, &rim, 1.02)).expect("it closes");
        assert!((below - 1.0).abs() < 2e-9, "{below}");
        let built = verb.apply::<f64>(&body, &every, 0.98).expect("under it");
        mesh::tessellate(&built.body, 0.01, tol()).expect("it meshes");
        let got = verb.apply::<f64>(&body, &every, 1.02);
        match verb {
            Verb::Chamfer => {
                let (below, _) = closes(got).expect("it closes");
                assert!((below - 1.0).abs() < 2e-9, "{below}");
            }
            Verb::Fillet => assert!(
                matches!(got, Err(BlendError::FaceClearanceUncertified { .. })),
                "{:?}",
                got.map(|_| "built")
            ),
        }
    }
}
