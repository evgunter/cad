//! **Check 6's spline arm, face by face** (`topo::validate`'s curved
//! arm, `topo::spline_trim::chart_side`): on honest spline-faced bodies
//! every spline face's side reads off its loops' signed area in its
//! chart and agrees with its `sense`, and the same body with ONE spline
//! face's bit flipped through the sense door is refused
//! `CurvedSenseInverted` at that face and at no other.
//!
//! The bodies are the ones the cavity rows of
//! `spline_subtract_intersect_census` do not flip: a wavy loft, a
//! saddle, the lofted cylinder (rational quarter walls) and the swept
//! elbow. Every wall of them is bounded by four iso rows, so these rows
//! hold the arm's convention and its per-face refusal, not its lune
//! bound or its rings (`topo`'s `spline_trim::chart_side_rows` hold the
//! area reader's).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{lofted_cylinder, stacked_at, swept_elbow};
use topo::BooleanResult;

fn tol() -> Tol {
    Tol::witness()
}

fn wavy() -> topo::Body<f64> {
    let a = 0.3;
    let sections: Vec<Vec<ProfileLoop<f64>>> = [-a, a, -a, a]
        .into_iter()
        .map(|dx| {
            vec![ProfileLoop::polygon(
                [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .into_iter()
                    .map(|(x, y)| Point2::new(dx + x, y)),
            )]
        })
        .collect();
    sweep::loft_body::<f64>(&sections, &stacked_at(&[0.0, 1.0, 2.0, 3.0]), 2, tol())
        .expect("the wavy loft skins")
        .body
        .into_body()
}

fn saddle() -> topo::Body<f64> {
    let section = |s: f64| {
        let p = |x: f64, y: f64| (Point2::new(x, y), 0.0);
        vec![bulge_loop(vec![
            p(-1.0, -2.0),
            p(1.0, -2.0),
            p(1.0, s),
            p(-1.0, -s),
        ])]
    };
    sweep::loft_body(
        &[section(-1.0), section(1.0)],
        &stacked_at(&[-1.0, 1.0]),
        1,
        tol(),
    )
    .expect("the saddle block lofts")
    .body
    .into_body()
}

/// The faces of `body` on a spline chart, sorted.
fn spline_faces(body: &topo::Body<f64>) -> Vec<topo::FaceKey> {
    let mut faces: Vec<topo::FaceKey> = body
        .faces()
        .filter(|(k, _)| {
            body.face_surface(*k)
                .is_ok_and(|s| s.spline_chart().is_some())
        })
        .map(|(k, _)| k)
        .collect();
    faces.sort();
    faces
}

/// The faces check 6's curved arm refuses in `errs`, sorted.
fn sense_refused(errs: &[topo::ValidationError]) -> Vec<topo::FaceKey> {
    let mut faces: Vec<topo::FaceKey> = errs
        .iter()
        .filter_map(|e| match e {
            topo::ValidationError::CurvedSenseInverted { face } => Some(*face),
            _ => None,
        })
        .collect();
    faces.sort();
    faces
}

/// **Every spline face of an honest body reads its side, and a lone
/// flip of it is refused at it.**
///
/// *Breaks if* the arm exempts a face it used to read (`Ok` side
/// pinned per face), reads a convention under which an honest face
/// disagrees (the honest body is refused), or stops refusing a lone
/// flipped face, or refuses a neighbour for it.
#[test]
fn every_spline_face_reads_its_side_and_a_lone_flip_is_refused_at_it() {
    let t = tol();
    let bodies: [(&str, topo::Body<f64>, usize); 4] = [
        ("the wavy loft", wavy(), 4),
        ("the saddle", saddle(), 1),
        ("the lofted cylinder", lofted_cylinder(2.0, t), 4),
        ("the swept elbow", swept_elbow(t), 1),
    ];
    for (name, body, at_least) in bodies {
        let faces = spline_faces(&body);
        assert!(
            faces.len() >= at_least,
            "{name}: {} spline faces, fewer than {at_least}",
            faces.len()
        );
        assert_eq!(
            topo::validate_geometric(&body, t).map_err(|e| sense_refused(&e)),
            Ok(()),
            "{name}: the honest body passes"
        );
        for &face in &faces {
            let honest = body.get_face(face).unwrap().sense.same_sense();
            let side = topo::test_support::spline_chart_side(&body, face, t);
            assert_eq!(
                side.as_ref().map(|s| *s == geom_core::Sign::Positive),
                Ok(honest),
                "{name}, {face:?}: its chart side reads, and is its sense"
            );
            let flipped = body.flipped_face_sense_for_tests(face, t).unwrap();
            let errs = topo::validate_geometric(&flipped, t)
                .expect_err("a body with one spline face inside out is refused");
            assert_eq!(
                sense_refused(&errs),
                vec![face],
                "{name}, {face:?} flipped: refused at it and at no other: {errs:?}"
            );
        }
    }
}

/// **Check 4 cannot see a lone flipped spline wall** (the reviewer's
/// re-take of the PR's measured claim): on the census cavity, every edge
/// of a wall reads a definite crease honest and the crease of the other
/// convexity with that wall's bit flipped.
#[test]
fn a_lone_flipped_wall_turns_each_of_its_creases_to_the_other_convexity() {
    let t = tol();
    let band = Band::linear(t).unwrap();
    let prism =
        topo::test_support::finished("the loft prism", sweep::test_support::loft_prism(t), t);
    let around = topo::test_support::finished(
        "the brick around",
        sweep::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-1.0, 3.0), t),
        t,
    );
    let Ok(BooleanResult::Body(cavity)) = topo::subtract(&around, &prism, t) else {
        panic!("brick ∖ prism builds");
    };
    let cavity = topo::Body::clone(&cavity.body);
    let walls = spline_faces(&cavity);
    assert_eq!(walls.len(), 4);
    for &wall in &walls {
        let flipped = cavity.flipped_face_sense_for_tests(wall, t).unwrap();
        let edges: Vec<topo::EdgeKey> = cavity
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| topo::edge_faces(&cavity, e).contains(&wall))
            .collect();
        assert_eq!(edges.len(), 4, "{wall:?}: a wall's four edges");
        for e in edges {
            let convexity = |b: &topo::Body<f64>| match topo::edge_wedge(b, e, band) {
                Some(geom_brep::WedgeVerdict::Crease { convexity, .. }) => convexity,
                other => panic!("{wall:?}, {e:?}: a crease, got {other:?}"),
            };
            let (honest, lied) = (convexity(&cavity), convexity(&flipped));
            assert_ne!(honest, lied, "{wall:?}, {e:?}: the flip turns the crease");
        }
    }
}
