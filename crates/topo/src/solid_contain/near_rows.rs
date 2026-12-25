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

/// **An edge to a face left out counts as read**: a ray that meets the
/// edge of a brick's top and side reads those two faces alone, and the
/// edge stands for its crossing only where every other edge of both is
/// decided, though each bounds a face the ray does not reach.
#[test]
fn an_edge_to_a_face_left_out_is_read() {
    let body = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol());
    let every = SolidFaces::of_body(&body).unwrap();
    let indexed = Indexed::fresh(&body, band());
    let (q, d) = (
        Point3::new(0.0, 0.0, 0.0),
        UnitVec3::squared(Vec3::new(1.0, 0.1, 1.0)),
    );
    for (sel, reads) in [(&every, 6), (indexed.faces().unwrap(), 2)] {
        let mut query = QueryFaces::of(sel, band());
        let ball = query.ball(q).unwrap();
        let faces = query.along(&geom::Ray::new(q, d)).unwrap();
        assert_eq!(faces.read.len(), reads);
        assert_eq!(
            cast_ray(&body, &faces, ball, d, band()).unwrap(),
            Some(Strict::In)
        );
    }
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
/// two (ledger row F78). The point stands above a brick's top past the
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

/// **What a near query records of a face that holds its point, and of one
/// it cannot decide** (ledger row F78): the answer once, under the
/// question's name, and nothing else; or the escalation, and no answer.
#[test]
fn a_boundary_answer_is_recorded_and_a_refused_pass_keeps_its_escalations() {
    let body = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol());
    let indexed = Indexed::fresh(&body, band());
    let sel = indexed.faces().unwrap();
    let asked = |z: f64| {
        let bracket = Bracket::open();
        let side = point_in_solid_faces(sel, Point3::new(0.1, 0.2, z), band(), tol());
        let log = bracket.finish();
        let read: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        (side, read, log.escalations.len())
    };
    assert_eq!(
        asked(1.0),
        (
            Ok(SolidContainment::OnBoundary),
            vec![(SolidPointRead::Read.erased(), Sign::Zero)],
            0
        )
    );
    let (side, read, escalated) = asked(1.0 + 3.0 * band().zero());
    assert!(side.unwrap_err().in_band());
    assert_eq!(read, []);
    assert!(escalated > 0, "the refusal's cue is on the record");
}

/// **A point of width asks by both its ends on every axis**: a bracket
/// that reaches a brick's face from either side is handed the face.
#[test]
fn a_wide_point_asks_by_both_its_ends() {
    use geom_core::Interval;
    let body = brick::<Interval>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol());
    let indexed = Indexed::fresh(&body, band());
    let near = indexed.faces().unwrap().near.as_ref().unwrap();
    for (axis, side, (inner, outer)) in (0..3)
        .flat_map(|axis| [-1.0, 1.0].map(|side| (axis, side)))
        .flat_map(|(axis, side)| [(0.5, 1.0), (1.0, 1.5)].map(|span| (axis, side, span)))
    {
        let mut at = [Interval::from_bounds(0.1, 0.1); 3];
        let (a, b): (f64, f64) = (side * inner, side * outer);
        at[axis] = Interval::from_bounds(a.min(b), a.max(b));
        assert_eq!(near.holding(Point3::from_array(at)).len(), 1, "{at:?}");
    }
}

/// **A face with no cover is asked of every point and every ray, and
/// refuses each query**: its reach is unknown, so nothing is shown to
/// miss it.
#[test]
fn a_face_with_no_cover_is_never_left_out() {
    let mut body = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    let bad = body.faces().last().unwrap().0;
    let key = body.get_face(bad).unwrap().surface;
    *body.surfaces.get_mut(key).unwrap() =
        crate::SurfaceSlot::plain(crate::fixtures::poisoned_net(|_| true)).unwrap();
    let indexed = Indexed::fresh(&body, band());
    let sel = indexed.faces().unwrap();
    let near = sel.near.as_ref().unwrap();
    let away = UnitVec3::squared(Vec3::new(1.0, 1.0, 1.0));
    for q in [[0.5, 0.5, 0.5], [9.0, 9.0, 9.0]].map(Point3::from_array) {
        assert_eq!(near.holding(q), [bad], "off every face with a box");
        assert!(near.along(&geom::Ray::new(q, away)).contains(&bad));
        let side = point_in_solid_faces(sel, q, band(), tol());
        assert!(side.is_err(), "{side:?} at {q:?}");
    }
}

/// **A finished operand's side at infinity is not read**: its finish
/// refused any solid that holds infinity. A point whose ray meets nothing
/// is outside, with no face resolved, where a fresh body's side is read
/// off a ray aimed at one of its faces.
#[test]
fn a_finished_bodys_side_at_infinity_reads_no_face() {
    let body = brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol());
    let body = crate::finish(crate::Built::of(body), tol()).unwrap();
    let q = Point3::new(3.0, 0.1, 0.2);
    let read = |indexed: &Indexed<'_, f64>| {
        let sel = indexed.faces().unwrap();
        PointReads::during(|| point_in_solid_faces(sel, q, band(), tol()))
    };
    let (fresh, side) = read(&Indexed::fresh(&body, band()));
    assert!(fresh.faces > 0, "the premise: a side read resolves a face");
    assert_eq!(side, Ok(SolidContainment::Out));
    assert_eq!(
        read(&Indexed::finished(&body, band())),
        (PointReads::default(), Ok(SolidContainment::Out))
    );
}

/// Unit bricks along x at 0, 2, 4, …, `n` of them, and one over [0, 3] that
/// overlaps the first two, each a solid of one finished body.
fn row_of_bricks<T: Decide + crate::props::AtRestPolicy>(n: u8) -> T::Finished {
    let unit = (0.0, 1.0);
    let mut body = brick::<T>((0.0, 3.0), (0.2, 0.8), (0.2, 0.8), tol());
    for i in 0..n {
        let x = 2.0 * f64::from(i);
        let one = brick::<T>((x, x + 1.0), unit, unit, tol());
        crate::graft_disjoint_all_keyed(&mut body, &one).unwrap();
    }
    T::finish(crate::Built::of(body), tol()).unwrap()
}

/// **A body of several solids asks those a ray reaches**: its answers are
/// the full read's, in a solid, in two, on a boundary and in none, and a
/// point asks no more solids beside twenty than beside three.
#[test]
fn a_body_of_several_solids_asks_those_a_ray_reaches() {
    let read = |n: u8, q: Point3<f64>| {
        let body = row_of_bricks::<f64>(n);
        let near = Indexed::finished(&body, band());
        let material = near.material().unwrap();
        let asked = std::cell::Cell::new(0);
        let side = material.place_reached(&near.near(), q, |one| {
            asked.set(asked.get() + 1);
            point_in_solid_faces(one, q, band(), tol())
        });
        assert_eq!(side, material.place(q, band(), tol()), "{q:?}");
        assert_eq!(
            side,
            crate::point_in_solid(&body, q, band(), tol()),
            "{q:?}"
        );
        (asked.get(), side.unwrap())
    };
    for (q, want) in [
        ([0.5, 0.1, 0.5], SolidContainment::In),
        ([0.5, 0.5, 0.5], SolidContainment::In),
        ([1.5, 0.5, 0.5], SolidContainment::In),
        ([1.5, 0.8, 0.5], SolidContainment::OnBoundary),
        ([1.5, 0.9, 0.5], SolidContainment::Out),
        ([1.5, 5.0, 0.5], SolidContainment::Out),
    ] {
        assert_eq!(read(3, Point3::from_array(q)).1, want, "{q:?}");
    }
    // Clear of the row, across the ray's way: no solid is asked.
    assert_eq!(read(20, Point3::new(1.5, 5.0, 0.5)).0, 0);
    // In the last brick, past every other.
    let last = |n: u8| read(n, Point3::new(2.0 * f64::from(n) - 1.5, 0.5, 0.5)).0;
    assert_eq!((last(20), last(3)), (1, 1));
}

/// **A point and a box of points about it leave one record** where the
/// box's ray reaches a solid the point's does not (ledger row F79): the
/// point's ray passes over the row's tops past the pad, and the box's
/// within it.
#[test]
fn a_box_that_reaches_another_solid_records_as_its_point() {
    use geom_core::Interval;
    let at = 1.0 + band().escalate() + 3.0 * band().zero();
    let half = 1.5 * band().zero();
    let (point_body, box_body) = (row_of_bricks::<f64>(3), row_of_bricks::<Interval>(3));
    let point = Indexed::finished(&point_body, band());
    let boxed = Indexed::finished(&box_body, band());
    let q = Point3::new(-1.0, 0.5, at);
    let wide = Point3::new(
        Interval::from_bounds(-1.0, -1.0),
        Interval::from_bounds(0.5, 0.5),
        Interval::from_bounds(at - half, at + half),
    );
    let toward = |near: &crate::face_boxes::Near<f64>| {
        near.along(&geom::Ray::new(q, UnitVec3::squared(SCHEDULE[0])))
            .len()
    };
    assert_eq!(
        toward(&point.near()),
        0,
        "the premise: the point's ray passes"
    );
    let bracket = Bracket::open();
    let side = point.material().unwrap().place(q, band(), tol());
    let narrow = bracket.finish();
    let bracket = Bracket::open();
    let wide_side = boxed.material().unwrap().place(wide, band(), tol());
    let widened = bracket.finish();
    assert_eq!(
        (side, wide_side),
        (Ok(SolidContainment::Out), Ok(SolidContainment::Out))
    );
    assert_eq!(narrow.verdicts, widened.verdicts);
    assert_eq!(narrow.marks, widened.marks);
    assert!(widened.escalations.is_empty());
}

/// **What a solid left undecided stands where the answer rests on it**: the
/// readings of the solids themselves are off the record, and each one's
/// escalation comes back where it was read out and no solid holds the point.
/// One that holds it rests on nothing but its own.
#[test]
fn what_a_solid_leaves_undecided_stands_where_the_answer_rests_on_it() {
    use SolidContainment::{In, Out};
    let body = row_of_bricks::<f64>(1);
    let near = Indexed::finished(&body, band());
    let material = near.material().unwrap();
    // In the two bricks' overlap, so that the ray reaches both.
    let q = Point3::new(0.5, 0.5, 0.5);
    let in_band = 0.5 * (band().zero() + band().escalate());
    let stands = |sides: [SolidContainment; 2]| {
        let mut sides = sides.into_iter();
        let bracket = Bracket::open();
        let side = material.place_reached(&near.near(), q, |_| {
            let read = decide(SolidPointRead::Read, Margin::of(in_band), band());
            assert!(read.is_err(), "the premise: it is undecided");
            Ok(sides.next().unwrap())
        });
        (side.unwrap(), bracket.finish().escalations.len())
    };
    assert_eq!(stands([Out, Out]), (Out, 2));
    assert_eq!(stands([Out, In]), (In, 1));
    assert_eq!(stands([In, Out]), (In, 1));
}

/// **What building a face left undecided is on the record of every reading
/// that rests on it**, and not of the first alone: at a band that leaves a
/// dome's closure undecided, the first ray builds the face and is set
/// aside, and the second reads it again and answers. Once it stands on the
/// query's own record no later reading adds it.
#[test]
fn what_building_a_face_left_undecided_stands_where_the_answer_rests() {
    let (body, top) = crate::test_support_fixtures::domed_cube();
    let sel = SolidFaces::of_body(&body).unwrap();
    let wide = Band::new(1e-6, 2.0).unwrap();
    let left = |work: &mut dyn FnMut()| {
        let bracket = Bracket::open();
        work();
        bracket.finish().escalations.len()
    };
    let built = left(&mut || {
        QueryFaces::of(&sel, wide).geo(top).unwrap();
    });
    assert!(built > 0, "the premise: the closure is in band");
    let mut query = QueryFaces::of(&sel, wide);
    let walked = |query: &mut QueryFaces<'_, '_, f64>, rays: &[bool]| {
        left(&mut || {
            let side = ray_walk::walk(
                SolidPointRead::Read,
                rays,
                |&answers| {
                    query.geo(top).unwrap();
                    if answers {
                        Ok(Strict::In)
                    } else {
                        Err(RayFault::<PointInSolidError>::Graze)
                    }
                },
                || PointInSolidError::RayExhausted,
            );
            assert_eq!(side, Ok(Strict::In));
        })
    };
    assert_eq!(walked(&mut query, &[false, true]), built);
    assert_eq!(left(&mut || query.stand()), built);
    assert_eq!(walked(&mut query, &[false, true]), 0);
}

/// **A box that reaches one face box more than its members do leaves their
/// record**, on a body with a spline face, whose chart is then built for the
/// box and not for the member: points about the ends of the dome's box, and
/// about its cube's.
#[test]
fn a_point_near_a_spline_face_records_what_every_member_records() {
    use crate::test_support_fixtures::{cube_topped_by, dome};
    use geom_core::Interval;
    use geom_core::test_support::members::{Draw, Off, Tally, off, trial};
    fn at<T: Decide>(p: T, q: [Off; 3]) -> Point3<T> {
        Point3::from_array(q.map(|c| off(p, c)))
    }
    let (f, _) = cube_topped_by(dome());
    let (i, _) = cube_topped_by::<Interval>(dome().fixture_at(Interval::from_f64));
    let (f, i) = (Indexed::fresh(&f, band()), Indexed::fresh(&i, band()));
    let (f, i) = (f.faces().unwrap(), i.faces().unwrap());
    let near = |sel, q| QueryFaces::of(sel, band()).holding(q).len();
    // Where the boxes end above the dome and beside a wall.
    let end = |put: &dyn Fn(f64) -> Point3<f64>| {
        let (mut held, mut clear) = (1.0, 3.0);
        assert!(near(f, put(held)) > 0 && near(f, put(clear)) == 0);
        for _ in 0..60 {
            let mid = 0.5 * (held + clear);
            if near(f, put(mid)) > 0 {
                held = mid;
            } else {
                clear = mid;
            }
        }
        held
    };
    let above = end(&|z| Point3::new(0.4, 0.3, z));
    let beside = end(&|x| Point3::new(x, 0.3, 0.5));
    let mut draw = Draw(0x1050_2008);
    let mut tally = Tally::default();
    let (mut said, mut more) = (std::collections::BTreeMap::new(), 0);
    for n in 0..48 {
        // Past an end of the boxes by less than the box is wide, or about the
        // wall itself.
        let past = draw.pick(&[0.6, 3.0, 30.0, 1e3]) * tol().eps();
        let still = |v: f64| (v, 0.0, 0.0);
        let (q, half) = match n % 4 {
            0 | 1 => ([still(0.4), still(0.3), (above, past, 1.0)], 1.5 * past),
            2 => ([(beside, past, 1.0), still(0.3), still(0.5)], 1.5 * past),
            _ => {
                let wall = draw.moved(1.0, tol());
                ([wall, still(0.3), still(0.5)], draw.half(tol()))
            }
        };
        trial(
            &mut tally,
            (half, tol()),
            |p| {
                let reached = near(f, at(0.0, q));
                let wide = QueryFaces::of(i, band()).holding(at(p, q)).len();
                let got = point_in_solid_faces(i, at(p, q), band(), tol()).ok();
                more += usize::from(got.is_some() && wide > reached);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| point_in_solid_faces(f, at(p, q), band(), tol()).ok(),
            || format!("{q:?} ±{half:e}"),
        );
    }
    eprintln!("near a dome: {said:?}, {more} with a face more, {tally:?}");
    assert!(more >= 20, "{more}");
    tally.holds("point_in_solid_faces", 24);
}
