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
//! by kind: a ball on a cylinder's wall and on a torus, and two balls
//! pole to pole.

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
            .contacts()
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
            united
                .body
                .validate_pseudomanifold(united.contacts(), tol()),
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
            cut.contacts().is_empty(),
            "{what} ∖: no record, {:?}",
            cut.contacts()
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

/// The slab, `ball` and a unit brick far from both, united by the n-ary
/// door: three solids, the touch's one record, the summed volume.
fn folded(what: &str, ball: &AtRestBody<f64>) {
    let run = nary_union(&[&slab(), ball, &far()]);
    assert!(
        matches!(run.end, topo::NaryEnd::Built),
        "{what}: {:?}",
        run.end
    );
    let built = run.result().expect("a built run holds its result");
    assert_eq!(built.body.solids().count(), 3, "{what}: its solids");
    assert_eq!(built.contacts().len(), 1, "{what}: {:?}", built.contacts());
    let (v, want) = (volume(&built.body), BALL + BRICK + 1.0);
    assert!(
        (v - want).abs() <= 1e-5 * want,
        "{what}: volume {v}, the members' sum {want}"
    );
}

/// A fold step is given the touch its judgement decided at the pole,
/// and places it against its own faces.
#[test]
fn a_third_member_folds_in_beside_a_touch_at_the_pole() {
    folded("the pole", &ball(None));
}

/// As at the pole, the touch inside the ball's face.
#[test]
fn a_third_member_folds_in_beside_a_touch_inside_the_face() {
    folded("off the pole", &ball(Some(generic())));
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
    // the other at its pole, beside the other's seam meridian, which it
    // stays within the band of over the whole run it stays within the band
    // of the other sphere: the boundary pass reads that run as the stretch
    // of the meridian's end meeting the pole, the end's (C5's curve × face
    // clause), so the crossing layer reads the touch as the end vertex's.
    // Every op then stops at the curved door, which reads no sphere here
    // (`work/tang/two-balls-touching-pole-to-pole-refuse-at-the-crossing-layer.md`).
    let stacked = finished(
        "the lower ball",
        ball_poled_y(0.5, Vec3::new(0.0, -1.5, 0.0), tol()),
        tol(),
    );
    for e in refusals(&self::ball(None), &stacked) {
        assert!(
            matches!(
                e,
                BooleanError::CurvedBooleanUnsupported {
                    kind: geom::SurfaceKind::Sphere,
                    ..
                }
            ),
            "pole to pole: {e:?}"
        );
    }
}

/// The brick with a post standing on its top, `[0.3, 0.6]²` in plan and
/// up to `y = −0.5`, which pierces the ball beside the touch: the two
/// operands cross, so the touch is read on the crossings path.
fn slab_with_a_post() -> AtRestBody<f64> {
    let post = finished(
        "the post",
        brick::<f64>((0.3, 0.6), (-1.5, -0.5), (0.3, 0.6), tol()),
        tol(),
    );
    match topo::union(&slab(), &post, tol()) {
        Ok(BooleanResult::Body(base)) => base.body,
        other => panic!("the brick and its post: {:?}", other.map(|_| "empty")),
    }
}

/// The pinched union's volume, measured (the post's part inside the
/// ball has no closed form here): the ball, the brick and the post less
/// what the post and the ball share.
const PINCHED: f64 = 36.210_574_6;

/// The union of `ball` and the posted brick, in both orders: one solid,
/// pinched at the touch, carrying the touch's one record.
fn pinched(ball: &AtRestBody<f64>) -> Vec<topo::BooleanBody<f64>> {
    let base = slab_with_a_post();
    [(ball, &base), (&base, ball)]
        .into_iter()
        .map(|(x, y)| match topo::union(x, y, tol()) {
            Ok(BooleanResult::Body(body)) => {
                assert_eq!(body.body.solids().count(), 1, "one solid, pinched");
                let v = volume(&body.body);
                assert!(
                    (v - PINCHED).abs() <= 1e-5 * PINCHED,
                    "the pinched union's volume {v}, measured {PINCHED}"
                );
                assert_eq!(
                    body.contacts().len(),
                    1,
                    "the touch's record: {:?}",
                    body.contacts()
                );
                body
            }
            other => panic!("the pinched union: {:?}", other.map(|_| "empty")),
        })
        .collect()
}

/// A crossing beside a touch inside both faces: the union is one solid
/// pinched at the point, its face–face record confirmed at rest.
#[test]
fn a_crossing_beside_a_touch_inside_the_face_builds_one_pinched_solid() {
    for body in pinched(&ball(Some(generic()))) {
        let [cells] = [body.contacts().rows()[0].record.cells()];
        assert!(
            matches!(cells, [Cell::Face(_), Cell::Face(_)]),
            "a face–face record: {cells:?}"
        );
        assert_eq!(
            body.body.validate_pseudomanifold(body.contacts(), tol()),
            Ok(()),
            "the census over the pinch's record"
        );
    }
}

/// As inside the face, the touch at the ball's pole: the union builds
/// with the pole's record on the brick's face. The at-rest census does
/// not read one solid touching itself at a vertex its seam passes
/// through
/// (`work/censusread/a-self-touch-at-a-vertex-a-seam-passes-through-is-unreadable.md`),
/// and answers that it is undecided there, and nothing else.
#[test]
fn a_crossing_beside_a_touch_at_the_pole_builds_and_its_pinch_is_unread_at_rest() {
    for body in pinched(&ball(None)) {
        let cells = body.contacts().rows()[0].record.cells();
        assert!(
            matches!(cells, [Cell::Vertex(_), Cell::Face(_)]),
            "the pole's record: {cells:?}"
        );
        let findings = body
            .body
            .validate_pseudomanifold(body.contacts(), tol())
            .expect_err("the pinch at a seam's vertex is read at rest");
        assert!(
            matches!(
                findings.as_slice(),
                [topo::ValidationError::BoundaryCrossesItselfUndecided { .. }]
            ),
            "the one finding: {findings:?}"
        );
    }
}

/// The reach the door places a touch's near band on, at the unit ball
/// (`topo`'s `boolean/point_touch.rs`, `clearance`).
fn near_band() -> f64 {
    let m = 2.0 * tol().k() * tol().eps();
    2.0 * (2.0 * m).sqrt() + m
}

/// The slab cut back so its top edge at `x = d` runs `d` from the touch.
fn slab_ending(d: f64) -> AtRestBody<f64> {
    finished(
        "the brick",
        brick::<f64>((-2.0, d), (-3.0, -1.0), (-2.0, 2.0), tol()),
        tol(),
    )
}

/// **The near band's guard.** A brick's edge inside the touch's near
/// band and clear of the ball by more than the sweep reads: the door
/// does not glue, the edge writes no event, and the certificate refuses
/// the touch as it reads it. With the guard placed on the plain band the
/// door glues here and every op builds. Twice the reach away it builds.
#[test]
fn a_touch_whose_near_band_reaches_an_edge_is_not_glued() {
    let ball = ball(Some(generic()));
    for e in refusals(&ball, &slab_ending(0.6 * near_band())) {
        assert!(
            matches!(
                e,
                BooleanError::Escalated {
                    decision: topo::BooleanDecision::Sphere(topo::SphereQuestion::AgainstPlane),
                    ..
                }
            ),
            "inside the near band: {e:?}"
        );
    }
    assert!(
        matches!(
            topo::union(&ball, &slab_ending(2.0 * near_band()), tol()),
            Ok(BooleanResult::Body(_))
        ),
        "clear of the near band"
    );
}

/// An edge within the band of the ball at the touch is the crossing
/// layer's, which refuses it
/// (`work/tang/a-point-touch-within-its-near-band-of-a-face-boundary-refuses.md`).
#[test]
fn a_touch_with_an_edge_in_the_band_of_the_ball_refuses_at_the_crossing_layer() {
    // The edge stands `d²/2` over the ball: half the zero band.
    let d = tol().eps().sqrt();
    for e in refusals(&ball(Some(generic())), &slab_ending(d)) {
        assert!(
            matches!(
                e,
                BooleanError::CurvedPierceEscalated { .. }
                    | BooleanError::CurvedPierceUnsupported { .. }
            ),
            "an edge in the band: {e:?}"
        );
    }
}

/// **A plane face a cut made**: the floor of a pocket cut into the slab,
/// the tool's face turned. A ball of radius 0.4 rests on it, clear of
/// the pocket's walls, at its closed forms.
#[test]
fn a_ball_on_a_pockets_floor_builds_its_closed_forms() {
    let tool = finished(
        "the pocket's tool",
        brick::<f64>((-1.0, 1.0), (-1.5, 0.0), (-1.0, 1.0), tol()),
        tol(),
    );
    let pocketed = match topo::subtract(&slab(), &tool, tol()) {
        Ok(BooleanResult::Body(body)) => body.body,
        other => panic!("the pocketed slab: {:?}", other.map(|_| "empty")),
    };
    let small = finished(
        "the small ball",
        ball_poled(0.4, Vec3::new(0.0, -1.1, 0.0), generic(), tol()),
        tol(),
    );
    closed_forms(
        "a pocket's floor",
        &small,
        &pocketed,
        (BALL * 0.064, BRICK - 2.0),
        Record::FaceFace,
    );
}
