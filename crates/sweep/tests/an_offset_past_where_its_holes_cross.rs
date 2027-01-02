//! **A wall that an offset moves past the place where two holes cross**: the
//! holes' rims stand apart on the wall again, and the holes cross behind it.
//! Such an offset refuses and names the two. The same parts moved less far
//! are made, at their closed forms.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::{Interval, Vec3, WorkAllowance};
use sweep::test_support::ball_poled_y;
use topo::{Body, FaceKey, ReplaceFaceError};

use super::draft_curved_neighbours::{bar, ends, volume_is};
use crate::common::draft_scene::{Lane, at_rest, block, facing, less, tol};

/// The part with its `x = 4` wall moved out by `d`.
fn moved<T: Lane>(part: &Body<T>, d: f64) -> Result<Body<T>, ReplaceFaceError<T>> {
    let mut out = part.clone();
    let [wall, _] = ends(part);
    topo::replace_face_offset(&mut out, wall, T::from_f64(d), tol(), WorkAllowance::ONE)?;
    Ok(out)
}

/// The surface kinds of the two faces that a refusal names.
#[track_caller]
fn crossing<T: Lane>(part: &Body<T>, d: f64) -> [geom::SurfaceKind; 2] {
    let error = moved(part, d).map(|_| ()).expect_err("the holes cross");
    let ReplaceFaceError::MovedFacesMeet { face, other } = error else {
        panic!("{d}: {error}\n{error:?}")
    };
    [face, other].map(|f: FaceKey| part.face_surface(f).unwrap().kind())
}

const ROUND: [geom::SurfaceKind; 2] = [geom::SurfaceKind::Cylinder; 2];

/// Two blind holes in the wall, one square to it and one at 45° that comes
/// up to it and passes behind it.
fn a_hole_past_a_hole<T: Lane>() {
    let (r, s) = (0.1, 0.04);
    let slant = bar([3.7, 0.9, 1.5], [5.0, 2.2, 1.5], r);
    let part: Body<T> = less(
        less(block(), slant),
        bar([3.7, 1.45, 1.5], [6.0, 1.45, 1.5], s),
    );
    for d in [-0.1, 0.05] {
        let deep = 0.3 + d;
        let holes = PI * (r * r * 2.0_f64.sqrt() + s * s) * deep;
        volume_is::<T>(&at_rest(moved(&part, d).unwrap()), 6.0 * (4.0 + d) - holes);
    }
    for d in [0.5, 0.8] {
        assert_eq!(crossing(&part, d), ROUND, "{d}");
    }
}

#[test]
fn a_hole_moved_past_another_refuses() {
    a_hole_past_a_hole::<f64>();
}

#[test]
fn a_hole_moved_past_another_refuses_at_interval() {
    a_hole_past_a_hole::<Interval>();
}

/// A notch in the wall's top edge that slants along it, over a small hole. The
/// notch's corner is sought behind its old place here.
fn a_notch_past_a_hole<T: Lane>() {
    let (r, s, x) = (0.09, 0.026, 3.8);
    let (z, run) = (1.975, [0.62, 0.784_601_809_837_321]);
    let notch = bar([x, 0.96, z], [x + 5.0 * run[0], 0.96 + 5.0 * run[1], z], r);
    let part: Body<T> = less(
        less(block(), notch),
        bar([3.7, 1.415, 1.889], [9.0, 1.415, 1.889], s),
    );
    let below = 2.0 - z;
    let across = r * r * (PI - (below / r).acos()) + below * (r * r - below * below).sqrt();
    let d = 0.02;
    let holes = across * (4.0 + d - x) / run[0] + PI * s * s * (0.3 + d);
    volume_is::<T>(&at_rest(moved(&part, d).unwrap()), 6.0 * (4.0 + d) - holes);
    for d in [0.28, 0.34, 0.5] {
        assert_eq!(crossing(&part, d), ROUND, "{d}");
    }
}

#[test]
fn a_notch_moved_past_a_hole_refuses() {
    a_notch_past_a_hole::<f64>();
}

#[test]
fn a_notch_moved_past_a_hole_refuses_at_interval() {
    a_notch_past_a_hole::<Interval>();
}

/// A blind hole from the far wall, whose floor the wall crosses as it moves in.
/// The two share no edge and no corner, so no edge of either is written.
fn a_wall_through_a_floor<T: Lane>() {
    let r = 0.3;
    let part: Body<T> = less(block(), bar([-1.0, 1.5, 1.0], [3.0, 1.5, 1.0], r));
    let d = -0.5;
    let hole = PI * r * r * 3.0;
    volume_is::<T>(&at_rest(moved(&part, d).unwrap()), 6.0 * (4.0 + d) - hole);
    for d in [-1.2, -2.0] {
        let round = [geom::SurfaceKind::Plane, geom::SurfaceKind::Cylinder];
        assert_eq!(crossing(&part, d), round, "{d}");
    }
}

#[test]
fn a_wall_moved_in_past_a_holes_floor_refuses() {
    a_wall_through_a_floor::<f64>();
}

#[test]
fn a_wall_moved_in_past_a_holes_floor_refuses_at_interval() {
    a_wall_through_a_floor::<Interval>();
}

/// A ball's void whose crest alone reaches over the wall that moves in: every
/// corner and edge of the ball's faces is below it or on it, or the far side.
/// The corners say a touch, and the two cross.
fn a_wall_through_a_crest<T: Lane>() {
    let r = 0.5;
    let at = Vec3::new(2.0, 1.5, 1.0).map(T::from_f64);
    let part: Body<T> = less(block(), ball_poled_y(T::from_f64(r), at, tol()));
    let top = facing(&part, [0.0, 0.0, 1.0], [0.1, 0.1, 2.0]);
    let lowered = |d: f64| {
        let mut out = part.clone();
        topo::replace_face_offset(&mut out, top, T::from_f64(d), tol(), WorkAllowance::ONE)
            .map(|_| out)
    };
    let ball = 4.0 / 3.0 * PI * r.powi(3);
    volume_is::<T>(&at_rest(lowered(-0.4).unwrap()), 12.0 * 1.6 - ball);
    for d in [-0.55, -0.8] {
        match lowered(d).map(|_| ()) {
            Err(ReplaceFaceError::MovedFacesMeet { face, other }) => {
                assert_eq!(face, top, "{d}");
                let kind = part.face_surface(other).unwrap().kind();
                assert_eq!(kind, geom::SurfaceKind::Sphere, "{d}");
            }
            other => panic!("{d}: {other:?}"),
        }
    }
}

#[test]
fn a_wall_moved_in_past_a_balls_crest_refuses() {
    a_wall_through_a_crest::<f64>();
}

#[test]
fn a_wall_moved_in_past_a_balls_crest_refuses_at_interval() {
    a_wall_through_a_crest::<Interval>();
}

/// The end of a round void moved onto the wall that it faces, as an opening is
/// made: the void's side touches the wall along its rim and does not cross it.
/// Moved further, it does.
fn an_end_onto_a_wall<T: Lane>() {
    let part: Body<T> = less(block(), bar([2.0, 1.5, 0.5], [2.0, 1.5, 1.5], 0.4));
    let end = facing(&part, [0.0, 0.0, -1.0], [2.0, 1.5, 1.5]);
    // The end faces into the void, down.
    let raised = |by: f64| {
        let mut out = part.clone();
        topo::replace_face_offset(&mut out, end, T::from_f64(-by), tol(), WorkAllowance::ONE)
            .map(|_| ())
    };
    raised(0.4).expect("short of the wall");
    raised(0.5).expect("on the wall");
    let through = raised(0.6).expect_err("through the wall");
    assert!(
        matches!(through, ReplaceFaceError::MovedFacesMeet { .. }),
        "{through:?}"
    );
}

#[test]
fn an_end_moved_onto_a_wall_touches_it() {
    an_end_onto_a_wall::<f64>();
}

#[test]
fn an_end_moved_onto_a_wall_touches_it_at_interval() {
    an_end_onto_a_wall::<Interval>();
}
