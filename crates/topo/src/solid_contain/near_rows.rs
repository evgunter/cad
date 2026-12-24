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

/// **A point and a box of points about it leave one record**, though the
/// box reaches a face's box and the point does not: a drive compares the
/// two (ledger row F65). The point stands above a brick's top past the
/// pad, and the box's low end inside the pad and past the band.
#[test]
fn a_box_that_reaches_a_faces_box_records_as_its_point() {
    use geom_core::Interval;
    let at = 1.0 + band().escalate() + 3.0 * band().zero();
    let half = 1.5 * band().zero();
    let recorded = |work: &dyn Fn() -> Result<SolidContainment, PointInSolidError>| {
        let bracket = Bracket::open();
        let side = work();
        (side, bracket.finish())
    };
    let point_body = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol());
    let point = Indexed::fresh(&point_body, band());
    let q = Point3::new(0.1, 0.2, at);
    let box_body = brick::<Interval>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol());
    let boxed = Indexed::fresh(&box_body, band());
    let wide = Point3::new(
        Interval::from_bounds(0.1, 0.1),
        Interval::from_bounds(0.2, 0.2),
        Interval::from_bounds(at - half, at + half),
    );
    let (sel, wide_sel) = (point.faces().unwrap(), boxed.faces().unwrap());
    assert_eq!(QueryFaces::of(sel, band()).holding(q).len(), 0);
    assert_eq!(QueryFaces::of(wide_sel, band()).holding(wide).len(), 1);
    let (side, narrow) = recorded(&|| point_in_solid_faces(sel, q, band(), tol()));
    let (wide_side, wide) = recorded(&|| point_in_solid_faces(wide_sel, wide, band(), tol()));
    assert_eq!(
        (side, wide_side),
        (Ok(SolidContainment::Out), Ok(SolidContainment::Out))
    );
    assert_eq!(narrow.verdicts, wide.verdicts);
    assert_eq!(narrow.marks, wide.marks);
    assert!(wide.escalations.is_empty());
}

/// **A face the ray test cannot read refuses only a query that comes near
/// it**, and the side at infinity is read past it, whichever face is aimed
/// at first: a spline chart with no trim on each face of a brick in turn.
/// The answer is a ray's that misses that face's box.
#[test]
fn a_face_with_no_reading_refuses_only_near_it() {
    let sound = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    let mut answered = 0;
    for (bad, _) in sound.faces() {
        let mut body = sound.clone();
        let key = body.get_face(bad).unwrap().surface;
        *body.surfaces.get_mut(key).unwrap() =
            crate::SurfaceSlot::plain(geom::test_support::unit_patch()).unwrap();
        let indexed = Indexed::fresh(&body, band());
        let every = operand_faces(&body).unwrap();
        for (q, want) in [
            ([0.5, 0.5, 0.5], SolidContainment::In),
            ([0.5, 0.5, 1.5], SolidContainment::Out),
            ([-3.0, 0.4, 0.3], SolidContainment::Out),
        ] {
            let q = Point3::from_array(q);
            let near = point_in_solid_faces(indexed.faces().unwrap(), q, band(), tol());
            match near {
                Ok(side) => {
                    assert_eq!(side, want, "{bad:?} at {q:?}");
                    answered += 1;
                }
                Err(_) => assert!(
                    point_in_solid_faces(&every, q, band(), tol()).is_err(),
                    "{bad:?} at {q:?}"
                ),
            }
        }
    }
    assert!(answered >= 12, "answered {answered} of 18");
}

/// **A face with no cover refuses the query**, wherever it is asked: its
/// reach is unknown, so no ray is shown to miss it.
#[test]
fn a_face_with_no_cover_refuses_every_query() {
    let mut body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    let bad = body.faces().last().unwrap().0;
    let key = body.get_face(bad).unwrap().surface;
    *body.surfaces.get_mut(key).unwrap() =
        crate::SurfaceSlot::plain(crate::fixtures::poisoned_net(|_| true)).unwrap();
    let indexed = Indexed::fresh(&body, band());
    for q in [[0.5, 0.5, 0.5], [9.0, 9.0, 9.0]].map(Point3::from_array) {
        let near = point_in_solid_faces(indexed.faces().unwrap(), q, band(), tol());
        assert!(near.is_err(), "{near:?} at {q:?}");
    }
}
