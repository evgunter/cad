//! **Two rings of one solid on one rim, tied by its record.** Each body is
//! two rings of revolution about `y` whose profiles share the corner
//! `(2, 1)`, one solid (the second grafted into the first's), so each keeps
//! its own copy of the circle of radius 2 at height 1. The record of the two
//! circles, and of their two vertices, ties them: the gate reads their
//! wedges, and the embedding question reads them as one edge and asks every
//! two of the four faces round it. The lower ring's top is flat, `y = 1`
//! from the rim out; the upper ring's underside is what varies.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{Body, Cell, EdgeKey, FaceKey, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

/// The full ring whose profile runs through `pts`, each with the bulge of
/// the side it starts.
fn ring(what: &str, pts: &[(f64, f64, f64)]) -> Body<f64> {
    let loop_ = pts
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
        .collect();
    finished(what, revolved_about_y(loop_, Revolution::Full, tol()), tol()).into_body()
}

/// Two rings, one solid: the body, its two copies of the rim, and its faces
/// at the rim, the lower ring's flat top and the upper ring's underside.
struct Rings {
    body: Body<f64>,
    rims: [EdgeKey; 2],
    lips: [FaceKey; 2],
}

/// The lower ring, its top flat, and the upper one whose underside runs from
/// the rim to `(2.8, end)` with `bulge`.
fn rings(what: &str, (end, bulge): (f64, f64)) -> Rings {
    let lower = ring(what, &[(2.0, 1.0, 0.0), (3.0, 0.0, 0.0), (3.0, 1.0, 0.0)]);
    let upper = ring(what, &[(2.0, 1.0, bulge), (2.8, end, 0.0), (2.8, 2.0, 0.0)]);
    let solid = lower.solids().next().unwrap().0;
    // Reversed twice over: grafted with its own sides.
    let body = topo::test_support::grafted_reverted_unrefused(&lower, solid, &upper.reverted());
    let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let rims: Vec<EdgeKey> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let (v, w) = body.edge_vertices(k).unwrap();
            let p = point(v);
            v == w && ((p.x * p.x + p.z * p.z).sqrt() - 2.0).abs() < 1e-12
        })
        .collect();
    let [a, b] = rims[..] else {
        panic!("{what}: the rim twice: {rims:?}");
    };
    // The lip of each ring: its face at the rim that reaches the other rim
    // of its flat top, or of its underside.
    let lip = |e: EdgeKey, (r, y): (f64, f64)| {
        let d = body.get_edge(e).unwrap();
        [d.he_plus, d.he_minus]
            .map(|he| body.face_of_half_edge(he).unwrap())
            .into_iter()
            .find(|&f| {
                body.edges().any(|(k, d)| {
                    k != e
                        && [d.he_plus, d.he_minus]
                            .iter()
                            .any(|&he| body.face_of_half_edge(he) == Some(f))
                        && {
                            let p = point(body.edge_vertices(k).unwrap().0);
                            ((p.x * p.x + p.z * p.z).sqrt() - r).abs() < 1e-12
                                && (p.y - y).abs() < 1e-12
                        }
                })
            })
    };
    let find = |at| {
        [a, b]
            .into_iter()
            .find_map(|e| lip(e, at))
            .unwrap_or_else(|| panic!("{what}: a lip that reaches {at:?}"))
    };
    let lips = [find((3.0, 1.0)), find((2.8, end))];
    Rings {
        body,
        rims: [a, b],
        lips,
    }
}

/// The findings of `r`'s finish, with the rims' record or without.
fn findings(r: &Rings, recorded: bool) -> Vec<ValidationError> {
    let [a, b] = r.rims;
    let [v, w] = [a, b].map(|e| r.body.edge_vertices(e).unwrap().0);
    let built = topo::Built::of(r.body.clone());
    let built = if recorded {
        built.recording(topo::test_support::records(
            &r.body,
            [
                (Cell::Edge(a), Cell::Edge(b)),
                (Cell::Vertex(v), Cell::Vertex(w)),
            ],
        ))
    } else {
        built
    };
    match topo::finish(built, tol()) {
        Ok(_) => Vec::new(),
        Err(e) => e.as_slice().to_vec(),
    }
}

/// **A ring resting on another's rim, a gap between their lips, finishes
/// on its record** and refuses the overlap without it. *Breaks if* two
/// rings tied on one vertex are read by no tie.
#[test]
fn two_rings_with_a_gap_between_their_lips_finish_on_their_record() {
    let r = rings("a gap", (1.4, 0.0));
    let got = findings(&r, true);
    assert!(got.is_empty(), "recorded: {got:?}");
    let got = findings(&r, false);
    assert!(
        got.iter()
            .any(|f| matches!(f, ValidationError::UnrecordedContact { .. })),
        "unrecorded: {got:?}"
    );
}

/// **A lip that leaves the rim clear of the other and comes back through it
/// is refused at that pair of faces.** The underside leaves 30° above the
/// flat top and arches down through it near radius 2.7, so the wedges read
/// apart at every point of the rim and the sides say nothing. The question
/// names the two lips, which share the tied rim and nothing else. *Breaks
/// if* a pair of faces is not asked because a tie names an edge of both, or
/// if tier 3′'s sides are taken for the whole of the tie.
#[test]
fn a_lip_that_comes_back_through_the_other_is_refused_at_that_pair() {
    let r = rings("back through", (0.9, -0.3356));
    let got = findings(&r, true);
    let lips = |x: &[FaceKey; 2]| *x == r.lips || [x[1], x[0]] == r.lips;
    assert!(
        matches!(&got[..], [ValidationError::BoundaryMeetsItself { faces, .. }] if lips(faces)),
        "the lips {:?}: {got:?}",
        r.lips
    );
}

/// **Two lips that leave the rim along one tangent are not certified.** The
/// underside leaves the rim along the flat top and curves up off it, so the
/// solid is embedded, but their order round the rim is read at first order
/// nowhere: the wedges' sides read a sheet along the other's bound as not
/// inside it, and the question refuses the pair, no second-order reading
/// parting two faces across a tie. *Breaks if* the sides' reading of two
/// sheets along one direction certifies the pair.
#[test]
fn two_lips_tangent_along_the_rim_are_refused() {
    let r = rings("tangent", (1.16, 0.099_02));
    let got = findings(&r, true);
    assert!(
        matches!(&got[..], [ValidationError::EmbeddingUncertified { .. }]),
        "{got:?}"
    );
    println!("PROBE tangent: {got:?}");
}
