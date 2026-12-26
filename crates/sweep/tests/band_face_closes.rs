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

/// **One side alone can run out**, a short one between two blunt corners,
/// whose two neighbours' bands take it whole while the rest of the face is
/// wide open: a blunt triangle, a plate with a clipped corner, and an octagon
/// whose sides all run out at once. Each end takes the size times the tangent
/// of half the turn there. Up to that size the two bands across the short
/// side stay apart, and build.
#[test]
fn a_short_side_runs_out() {
    let (a, b) = ((0.9_f64, 0.0_f64), (1.0_f64, 0.15_f64));
    let way = |p: (f64, f64), q: (f64, f64)| (q.1 - p.1).atan2(q.0 - p.0);
    let (into, along, out) = (0.0, way(a, b), way(b, (0.0, 1.0)));
    let taken = (0.5 * (along - into)).tan() + (0.5 * (out - along)).tan();
    let blunt = (b.0 - a.0).hypot(b.1 - a.1) / taken;
    let eighth = core::f64::consts::FRAC_PI_4;
    let octagon: Vec<(f64, f64)> = (0..8)
        .map(|k| (f64::from(k) * eighth).sin_cos())
        .map(|(y, x)| (x, y))
        .collect();
    let clip = 0.2_f64;
    let clipped = clip * 2.0_f64.sqrt() / (2.0 * (0.5 * eighth).tan());
    let arched = |bulge: f64| {
        vec![
            (0.0, 0.0, 0.0),
            (2.0 - clip, 0.0, 0.0),
            (2.0, clip, 0.0),
            (2.0, 2.0, bulge),
            (0.0, 2.0, 0.0),
        ]
    };
    closes_at(vec![
        (
            "a blunt triangle",
            straight(&[(0.0, 0.0), a, b, (0.0, 1.0)]),
            blunt,
        ),
        (
            "a clipped plate",
            straight(&[
                (0.0, 0.0),
                (2.0, 0.0),
                (2.0, 2.0 - clip),
                (2.0 - clip, 2.0),
                (0.0, 2.0),
            ]),
            clipped,
        ),
        ("an octagon", straight(&octagon), (0.5 * eighth).cos()),
        // The other end of the clip's neighbour meets an arc, whose wall says
        // nothing of how far the neighbour's band runs.
        ("arched and clipped", arched(0.5), clipped),
        ("bowed in and clipped", arched(-0.3), clipped),
    ]);
}

/// **At the very size, neither verb builds**: the trims meet in one point,
/// which the band cannot tell from a face. A ten-thousandth under it they
/// build.
#[test]
fn at_the_size_itself_nothing_builds() {
    let o = vec![(0.0, 0.0, 0.0), (4.0, 0.0, 0.0), (0.0, 3.0, 0.0)];
    let (body, rim) = plate(&o);
    let eps = tol().eps();
    for verb in VERBS {
        holds("a 3-4-5", (&body, &rim), verb, 1.0 - 1e-4, &o);
        for size in [1.0 - 0.1 * eps, 1.0, 1.0 + 0.1 * eps, 1.0 + 1e-4] {
            let got = verb.apply::<f64>(&body, &rim, size);
            assert!(
                matches!(
                    got,
                    Err(BlendError::UnbuiltEnd(UnbuiltEnd::FaceCloses { .. })
                        | BlendError::Escalated {
                            decision: BlendDecision::FaceTrims,
                            ..
                        })
                ),
                "{verb:?} {size}: {:?}",
                got.map(|_| "built")
            );
        }
    }
}

/// **A pocket closes on its floor, and not at its mouth**: the floor's rim
/// runs into the pocket as a plate's does into the plate, and closes at the
/// same size; the mouth's runs out over the block, which it leaves whole.
#[test]
fn a_pockets_floor_closes_and_its_mouth_does_not() {
    let square = vec![
        (-9.0, -9.0, 0.0),
        (9.0, -9.0, 0.0),
        (9.0, 9.0, 0.0),
        (-9.0, 9.0, 0.0),
    ];
    let o = vec![
        (0.0, 0.0, 0.0),
        (1.0, 0.0, 0.0),
        (0.5, 0.75_f64.sqrt(), 0.0),
    ];
    let limit = 0.75_f64.sqrt() / 3.0;
    let block = at_rest(&prism::<f64>(&square, at_height(0.0), 6.0), tol());
    let tool = at_rest(&prism::<f64>(&o, at_height(3.0), 6.0), tol());
    let made = topo::boolean::subtract(&block, &tool, tol()).unwrap();
    let body = at_rest(&made.body().expect("a body").body, tol());
    let rim = |z: f64| edges_where(&body, |p| (p.z - z).abs() < 1e-9 && p.x.abs() < 8.0);
    let (floor, mouth) = (rim(3.0), rim(6.0));
    assert_eq!(
        (floor.len(), mouth.len()),
        (3, 3),
        "FIXTURE: the pocket's rims"
    );
    let meshes = |verb: Verb, edges: &[EdgeKey], size: f64| {
        let out = verb
            .apply::<f64>(&body, edges, size)
            .unwrap_or_else(|e| panic!("{verb:?} {size}: {e}"));
        mesh::tessellate(&out.body, 0.01, tol()).unwrap_or_else(|e| panic!("{verb:?}: {e:?}"));
    };
    for verb in VERBS {
        meshes(verb, &floor, 0.98 * limit);
        meshes(verb, &mouth, 1.0);
        let (below, _) =
            closes(verb.apply::<f64>(&body, &floor, 1.02 * limit)).expect("the floor closes");
        assert!((below - limit).abs() < 2e-9, "{verb:?}: {below}");
    }
}

/// The straight outline through `v`.
fn straight(v: &[(f64, f64)]) -> Outline {
    v.iter().map(|&(x, y)| (x, y, 0.0)).collect()
}

/// **Where two faces close, the least size is told**, whichever was made
/// first: two triangular bosses on one block, their incircles 1 and 0.5.
#[test]
fn of_two_faces_that_close_the_least_size_is_told() {
    let block = straight(&[(-1.0, -1.0), (9.0, -1.0), (9.0, 5.0), (-1.0, 5.0)]);
    let bosses = [
        straight(&[(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)]),
        straight(&[(6.0, 0.0), (8.0, 0.0), (6.0, 1.5)]),
    ];
    for order in [[0, 1], [1, 0]] {
        let mut body = at_rest(&prism::<f64>(&block, at_height(-1.0), 1.5), tol());
        for i in order {
            let boss = at_rest(&prism::<f64>(&bosses[i], at_height(0.0), 4.0), tol());
            let made = topo::boolean::union(&body, &boss, tol()).unwrap();
            body = at_rest(&made.body().expect("a body").body, tol());
        }
        let rims = edges_where(&body, |p| (p.z - 4.0).abs() < 1e-9);
        assert_eq!(rims.len(), 6, "FIXTURE: both rims");
        let back: Vec<EdgeKey> = rims.iter().rev().copied().collect();
        for verb in VERBS {
            for edges in [&rims, &back] {
                verb.apply::<f64>(&body, edges, 0.49).expect("under both");
                for size in [0.6, 1.1] {
                    let (below, _) =
                        closes(verb.apply::<f64>(&body, edges, size)).expect("it closes");
                    assert!(
                        (below - 0.5).abs() < 2e-9,
                        "{order:?} {verb:?} {size}: {below}"
                    );
                }
            }
        }
    }
}

/// **A face with a hole builds no body past the size at which its two loops
/// of trims meet.** The hole's corner points at a side, 0.6 from it: its
/// trims' crossing stands `√2` of the size nearer, and the side's the size.
/// Past twice that the two have traded places. The reach may refuse first.
#[test]
fn a_face_with_a_hole_refuses_past_where_its_loops_meet() {
    let block = at_rest(
        &prism::<f64>(
            &straight(&[(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)]),
            at_height(0.0),
            4.0,
        ),
        tol(),
    );
    let hole = at_rest(
        &prism::<f64>(
            &straight(&[(1.4, 0.0), (0.0, 1.4), (-1.4, 0.0), (0.0, -1.4)]),
            at_height(-1.0),
            6.0,
        ),
        tol(),
    );
    let made = topo::boolean::subtract(&block, &hole, tol()).unwrap();
    let body = at_rest(&made.body().expect("a body").body, tol());
    let rims = edges_where(&body, |p| (p.z - 4.0).abs() < 1e-9);
    assert_eq!(rims.len(), 8, "FIXTURE: both rims");
    let limit = 0.6 / (1.0 + 2.0_f64.sqrt());
    for verb in VERBS {
        let out = verb.apply::<f64>(&body, &rims, 0.5 * limit).expect("under");
        mesh::tessellate(&out.body, 0.01, tol()).expect("it meshes");
        for share in [1.001, 1.3, 2.0, 2.5, 3.5] {
            let got = verb.apply::<f64>(&body, &rims, share * limit);
            assert!(
                matches!(
                    got,
                    Err(BlendError::UnbuiltEnd(UnbuiltEnd::FaceCloses { .. })
                        | BlendError::FaceClearance { .. }
                        | BlendError::FaceClearanceUncertified { .. })
                ),
                "{verb:?} at {share} of the limit: {:?}",
                got.map(|_| "built")
            );
        }
    }
}

/// **A side and an arc that all but touch are told as that**: a 2 by 1 plate
/// whose top bows in by an arc of 60°, which leaves `√3 - 1` between them. A
/// chamfer within a few tolerances under half that is refused for its trims,
/// and not by the checks of the finished body, whose words name no size. A
/// fillet's reach refuses first, as it does the chamfer past the size.
#[test]
fn an_arc_and_a_side_that_all_but_touch_say_so() {
    let limit = 0.5 * (3.0_f64.sqrt() - 1.0);
    let o = vec![
        (0.0, 0.0, 0.0),
        (2.0, 0.0, 0.0),
        (2.0, 1.0, -arc(60.0)),
        (0.0, 1.0, 0.0),
    ];
    let (body, rim) = plate(&o);
    let eps = tol().eps();
    let chamfer = |under: f64| Verb::Chamfer.apply::<f64>(&body, &rim, limit - under);
    holds("bowed in", (&body, &rim), Verb::Chamfer, 0.98 * limit, &o);
    chamfer(100.0 * eps).expect("a hundred tolerances under it");
    for k in [3.0, 1.0] {
        let got = chamfer(k * eps).map(|_| "built");
        assert!(
            matches!(
                got,
                Err(BlendError::Escalated {
                    decision: BlendDecision::FaceTrims,
                    ..
                })
            ),
            "{k} tolerances under it: {got:?}"
        );
    }
    for k in [0.1, 0.0] {
        let (below, _) = closes(chamfer(k * eps)).expect("it closes");
        assert!((below - limit).abs() < 2e-9 + eps, "{below}, not {limit}");
    }
    for verb in VERBS {
        for past in [0.1 * eps, eps, 3.0 * eps, 10.0 * eps, 1e-3] {
            let got = verb.apply::<f64>(&body, &rim, limit + past);
            assert!(
                !matches!(got, Ok(_) | Err(BlendError::NotFinished { .. })),
                "{verb:?} {past} past it: {:?}",
                got.map(|_| "built")
            );
        }
    }
}
