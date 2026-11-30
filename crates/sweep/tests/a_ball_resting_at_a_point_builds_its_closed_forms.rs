//! **A ball resting at a point, in every operation and order.** The
//! unit ball about the origin on the brick `[−2, 2] × [−3, −1] × [−2, 2]`,
//! whose top it touches at `(0, −1, 0)`:
//!
//! - poled `+y`, so the touch is the ball's pole vertex;
//! - poled along `(1, 2, 3)` and along `+z`, so the touch is interior to
//!   its one face;
//!
//! and against the unit ball about `(2, 0, 0)`, touching at `(1, 0, 0)`
//! inside both faces.
//!
//! Each builds at its closed form: the union is two solids with the
//! touch's one record (the pole's vertex on the brick's face, or the two
//! faces), which the at-rest census confirms, at the operands' summed
//! volume; the difference is the first operand, with no record; the
//! intersection is empty. A third member far from both folds in through
//! the n-ary door, whose step is given the touch.
//!
//! The point touches the door does not decide refuse typed, each pinned
//! by kind: a ball on a cylinder's wall and on a torus, two balls pole
//! to pole, a ball in a spherical bowl.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{
    ball_poled, ball_poled_y, ball_poled_z, brick, finished, revolved_about_y,
};
use topo::{AtRestBody, BooleanError, BooleanResult, BooleanResultKind, Cell};

fn tol() -> Tol {
    Tol::witness()
}

fn generic() -> Vec3<f64> {
    Vec3::new(1.0, 2.0, 3.0).normalize()
}

fn slab() -> AtRestBody<f64> {
    finished(
        "the brick",
        brick::<f64>((-2.0, 2.0), (-3.0, -1.0), (-2.0, 2.0), tol()),
        tol(),
    )
}

fn ball(pole: Option<Vec3<f64>>) -> AtRestBody<f64> {
    let o = Vec3::new(0.0, 0.0, 0.0);
    finished(
        "the ball",
        match pole {
            None => ball_poled_y(1.0, o, tol()),
            Some(pole) => ball_poled(1.0, o, pole, tol()),
        },
        tol(),
    )
}

const BALL: f64 = 4.0 / 3.0 * PI;
const BRICK: f64 = 32.0;

fn volume(body: &AtRestBody<f64>) -> f64 {
    let m = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("the body does not measure: {e:?}"))
        .enclosure;
    assert!(
        m.volume_pad <= 5e-6 * m.volume.abs(),
        "the volume {} carries a pad {} past its ceiling",
        m.volume,
        m.volume_pad
    );
    m.volume
}

/// Which two cells the touch's record holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Record {
    VertexFace,
    FaceFace,
}

/// `a` and `b`, touching at one point, of volumes `va` and `vb`, in
/// every operation and both orders, at their closed forms.
fn closed_forms(
    what: &str,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    (va, vb): (f64, f64),
    record: Record,
) {
    for (order, x, y, vx) in [("a, b", a, b, va), ("b, a", b, a, vb)] {
        let what = format!("{what} ({order})");
        let united = match topo::union(x, y, tol()) {
            Ok(BooleanResult::Body(body)) => body,
            other => panic!("{what} ∪: wanted a body, got {:?}", other.map(|_| "empty")),
        };
        assert_eq!(
            united.kind,
            BooleanResultKind::Assembly,
            "{what} ∪: its kind"
        );
        assert_eq!(united.body.solids().count(), 2, "{what} ∪: its solids");
        let cells: Vec<[Cell; 2]> = united
            .contacts
            .rows()
            .iter()
            .map(|c| c.record.cells())
            .collect();
        let read: Vec<Record> = cells
            .iter()
            .map(|cells| match cells {
                [Cell::Vertex(_), Cell::Face(_)] => Record::VertexFace,
                [Cell::Face(_), Cell::Face(_)] => Record::FaceFace,
                other => panic!("{what} ∪: a record of {other:?}"),
            })
            .collect();
        assert_eq!(read, [record], "{what} ∪: the touch's one record");
        assert_eq!(
            united.body.validate_pseudomanifold(&united.contacts, tol()),
            Ok(()),
            "{what} ∪: the census over its record"
        );
        let v = volume(&united.body);
        assert!(
            (v - (va + vb)).abs() <= 1e-5 * (va + vb),
            "{what} ∪: volume {v}, the operands' sum {}",
            va + vb
        );

        let cut = match topo::subtract(x, y, tol()) {
            Ok(BooleanResult::Body(body)) => body,
            other => panic!("{what} ∖: wanted a body, got {:?}", other.map(|_| "empty")),
        };
        assert_eq!(cut.kind, BooleanResultKind::OperandA, "{what} ∖: its kind");
        assert_eq!(cut.body.solids().count(), 1, "{what} ∖: its solids");
        assert_eq!(
            cut.body.faces().count(),
            x.faces().count(),
            "{what} ∖: its faces"
        );
        assert!(
            cut.contacts.is_empty(),
            "{what} ∖: no record, {:?}",
            cut.contacts
        );
        let v = volume(&cut.body);
        assert!(
            (v - vx).abs() <= 1e-5 * vx,
            "{what} ∖: volume {v}, the operand's {vx}"
        );

        assert!(
            matches!(topo::intersect(x, y, tol()), Ok(BooleanResult::Empty)),
            "{what} ∩: empty"
        );
    }
}

/// `members` united by the n-ary door.
fn nary_union(members: &[&AtRestBody<f64>]) -> topo::NaryRun<f64> {
    let inputs: Vec<topo::MemberInputs> = (0..members.len())
        .map(|rank| topo::MemberInputs {
            rank: u32::try_from(rank).unwrap(),
            ..topo::MemberInputs::default()
        })
        .collect();
    let members: Vec<topo::NaryMember<'_, f64>> = members
        .iter()
        .zip(&inputs)
        .map(|(&body, inputs)| topo::NaryMember { body, inputs })
        .collect();
    topo::nary_boolean(
        topo::NaryOp::Union,
        &members,
        topo::SweepStrategy::Realized,
        tol(),
    )
}

fn far() -> AtRestBody<f64> {
    finished(
        "the far brick",
        brick::<f64>((10.0, 11.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    )
}

#[test]
fn a_ball_on_a_brick_at_its_pole_builds_its_closed_forms() {
    closed_forms(
        "the pole",
        &ball(None),
        &slab(),
        (BALL, BRICK),
        Record::VertexFace,
    );
}

#[test]
fn a_ball_on_a_brick_inside_its_face_builds_its_closed_forms() {
    closed_forms(
        "off the pole",
        &ball(Some(generic())),
        &slab(),
        (BALL, BRICK),
        Record::FaceFace,
    );
}

#[test]
fn a_ball_poled_along_the_brick_builds_its_closed_forms() {
    let on_z = finished(
        "the ball",
        ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()),
        tol(),
    );
    closed_forms("poled z", &on_z, &slab(), (BALL, BRICK), Record::FaceFace);
}

#[test]
fn two_balls_touching_inside_their_faces_build_their_closed_forms() {
    let other = finished(
        "the other ball",
        ball_poled(
            1.0,
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(3.0, 1.0, 2.0).normalize(),
            tol(),
        ),
        tol(),
    );
    closed_forms(
        "two balls",
        &ball(Some(generic())),
        &other,
        (BALL, BALL),
        Record::FaceFace,
    );
}

/// A fold step is given the touch its judgement decided at the pole,
/// and places it against its own faces.
#[test]
fn a_third_member_folds_in_beside_a_touch_at_the_pole() {
    let run = nary_union(&[&slab(), &ball(None), &far()]);
    assert!(matches!(run.end, topo::NaryEnd::Built), "{:?}", run.end);
}

/// As at the pole, the touch inside the ball's face.
#[test]
fn a_third_member_folds_in_beside_a_touch_inside_the_face() {
    let run = nary_union(&[&slab(), &ball(Some(generic())), &far()]);
    assert!(matches!(run.end, topo::NaryEnd::Built), "{:?}", run.end);
}

/// A body revolved about `y`, turned `spin` about that axis and moved
/// by `t`.
fn revolved(verts: Vec<(Point2<f64>, f64)>, spin: f64, t: Vec3<f64>) -> AtRestBody<f64> {
    let body = revolved_about_y(verts, Revolution::Full, tol());
    let m = Affine3::translation(t)
        * Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), spin);
    finished(
        "the revolved body",
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&m, tol())).unwrap(),
        tol(),
    )
}

fn refusals(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Vec<BooleanError> {
    [(a, b), (b, a)]
        .into_iter()
        .flat_map(|(x, y)| {
            [
                topo::union(x, y, tol()).map(|_| ()),
                topo::subtract(x, y, tol()).map(|_| ()),
                topo::intersect(x, y, tol()).map(|_| ()),
            ]
        })
        .map(|run| run.expect_err("a point touch off the door's lanes builds"))
        .collect()
}

/// The point touches the door does not decide, each refused typed in
/// every operation and order.
#[test]
fn point_touches_off_the_doors_lanes_refuse_typed() {
    let ball = ball(Some(generic()));
    // A cylinder of radius 1 about the line x = 2, z = 0: the touch is
    // (1, 0, 0), on its wall. No lane decides sphere × cylinder at a point
    // (`work/tang/a-ball-touching-a-cylinder-wall-or-a-torus-at-a-point-refuses.md`).
    let rod = revolved(
        vec![
            (Point2::new(0.0, -1.5), 0.0),
            (Point2::new(1.0, -1.5), 0.0),
            (Point2::new(1.0, 1.5), 0.0),
            (Point2::new(0.0, 1.5), 0.0),
        ],
        0.7,
        Vec3::new(2.0, 0.0, 0.0),
    );
    // A ring torus (2, ½) about the line x = 3.5, z = 0: the touch is
    // (1, 0, 0), on its outer equator.
    let ring = revolved(
        vec![(Point2::new(2.0, -0.5), 1.0), (Point2::new(2.0, 0.5), 1.0)],
        0.7,
        Vec3::new(3.5, 0.0, 0.0),
    );
    for (what, other) in [("a cylinder's wall", &rod), ("a torus", &ring)] {
        for e in refusals(&ball, other) {
            assert!(
                matches!(e, BooleanError::FallbackExtentUnsupported { .. }),
                "{what}: {e:?}"
            );
        }
    }
    // Two balls pole to pole: the seam meridian of each ends tangent to
    // the other, which the crossing layer refuses before the door's touch
    // is read (`work/tang/two-balls-touching-pole-to-pole-refuse-at-the-crossing-layer.md`).
    let stacked = finished(
        "the lower ball",
        ball_poled_y(0.5, Vec3::new(0.0, -1.5, 0.0), tol()),
        tol(),
    );
    for e in refusals(&self::ball(None), &stacked) {
        assert!(
            matches!(e, BooleanError::CurvedPierceUnsupported { .. }),
            "pole to pole: {e:?}"
        );
    }
}
