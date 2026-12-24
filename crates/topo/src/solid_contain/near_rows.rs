//! **What a selection with face boxes reads for one query**
//! ([`super::QueryFaces`]). That its answers are the full read's is
//! `sweep`'s `a_points_side_reads_what_is_near`, over the certification
//! corpus.

use super::*;
use crate::face_boxes::Indexed;
use crate::test_support_fixtures::{brick, cone_cap};
use geom_core::k_stats::Bracket;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The predicates `work` decides, in order, and what it returns.
fn decided<R>(work: impl FnOnce() -> R) -> (Vec<geom_core::Predicate>, R) {
    let bracket = Bracket::open();
    let out = work();
    let log = bracket.finish();
    (log.verdicts.iter().map(|v| v.predicate).collect(), out)
}

/// **A face whose neighbour is left out is crossed by its turn**, as it is
/// where every face is read: the edge between them is decided clear, not
/// left unread. The ray runs from a brick's middle to the middle of its
/// top, so the top's four neighbours are left out. Unread, the edges would
/// send the crossing to the in-face walk, which decides on its own rows.
#[test]
fn an_edge_to_a_face_left_out_is_clear() {
    let body = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol());
    let every = SolidFaces::of_body(&body).unwrap();
    let indexed = Indexed::fresh(&body, band());
    let near = indexed.faces().unwrap();
    let (q, d) = (
        Point3::new(0.0, 0.0, 0.0),
        UnitVec3::squared(Vec3::new(0.1, 0.05, 1.0)),
    );
    let read = |sel| {
        let mut query = QueryFaces::of(sel, band());
        let ball = query.ball(q).unwrap();
        decided(|| {
            let faces = query.along(&geom::Ray::new(q, d)).unwrap();
            let side = cast_ray(&body, &faces, ball, d, band()).unwrap();
            (faces.read.len(), side)
        })
    };
    let (every, (all, side)) = read(&every);
    let (near, (few, near_side)) = read(near);
    assert_eq!((all, few), (6, 1), "the ray reaches the top alone");
    assert_eq!((side, near_side), (Some(Strict::In), Some(Strict::In)));
    assert!(
        near.iter().all(|p| every.contains(p)),
        "the near read decides what the full one does not: {near:?} against {every:?}"
    );
}

/// **The ball of a selection with boxes holds every face and reads none**:
/// it reaches as far as the ball folded over the faces, and decides
/// nothing, where the fold reads a cone's cover.
#[test]
fn the_ball_about_a_point_reads_no_face() {
    let (body, _) = cone_cap(0.5, 1.0, tol());
    let every = SolidFaces::of_body(&body).unwrap();
    let indexed = Indexed::fresh(&body, band());
    let near = indexed.faces().unwrap();
    for q in [[0.0, 0.0, 0.5], [3.0, -1.0, 2.0], [0.4, 0.4, 0.9]].map(Point3::from_array) {
        let ball = |sel| decided(|| QueryFaces::of(sel, band()).ball(q).unwrap().radius());
        let (folded, full) = ball(&every);
        let (read, radius) = ball(near);
        assert!(!folded.is_empty(), "the premise: a face's reading shows");
        assert_eq!(read, [], "the ball read a face");
        assert!(radius >= full, "{radius} short of {full} about {q:?}");
    }
}

/// **A query resolves the faces its point and its rays reach**, not the
/// brick's other faces.
#[test]
fn a_point_far_from_a_face_does_not_resolve_it() {
    let body = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol());
    let indexed = Indexed::fresh(&body, band());
    let mut query = QueryFaces::of(indexed.faces().unwrap(), band());
    assert_eq!(query.holding(Point3::new(0.0, 0.0, 0.0)).len(), 0);
    assert_eq!(query.holding(Point3::new(0.0, 0.0, 1.0)).len(), 1);
    assert_eq!(query.holding(Point3::new(1.0, 1.0, 1.0)).len(), 3);
    let up = UnitVec3::squared(Vec3::new(0.1, 0.05, 1.0));
    query
        .along(&geom::Ray::new(Point3::new(0.0, 0.0, 0.0), up))
        .unwrap();
    assert_eq!(query.geos.len(), 1);
}
