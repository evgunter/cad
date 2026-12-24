//! **A corner lying in the cut, on the side of a cut face that a merge gave
//! another plane.** The cut leaves a face of its own on each side, and
//! merges it with an operand's face lying in the cut to within the band.
//! The merged face keeps one of the two keys and one of the two planes,
//! each picked on its own, so the plane it wears can be the operand's. A
//! corner decided on the cut plane is then as far off the face as both
//! readings add up to, or farther where the face's plane is tilted and the
//! corner is far from it. The split reads the corner against the face it
//! has: by its region, then by its plane.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Mat3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished, prism_at};
use topo::splitting::{SplitError, SplitFinishError, SplitPlane, SplitResult, split};
use topo::{AtRestBody, BooleanResult, ContainDecision, ContainError};

/// `body` split at `y = 1`.
fn split_at_one(body: &AtRestBody<f64>, tol: Tol) -> Result<SplitResult<f64>, SplitError> {
    let up = Vec3::new(0.0, 1.0, 0.0);
    let plane: SplitPlane<f64> =
        topo::test_support::split_plane(Point3::new(0.0, 1.0, 0.0), up, tol);
    split(body, &plane, tol)
}

/// `a` less `b`.
fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol) -> AtRestBody<f64> {
    match topo::subtract(a, b, tol) {
        Ok(BooleanResult::Body(body)) => body.body,
        other => panic!("the cut builds: {other:?}"),
    }
}

/// A cube of side a half, one corner at `at`, its diagonal down from there.
fn cube_under(at: Point3<f64>, tol: Tol) -> AtRestBody<f64> {
    let cube = brick::<f64>((-0.5, 0.0), (-0.5, 0.0), (-0.5, 0.0), tol);
    let (c, s) = (1.0 / 3f64.sqrt(), 1.0 / 2f64.sqrt());
    let turn = Mat3::from_cols(
        Vec3::new(-s, c, c * s),
        Vec3::new(s, c, c * s),
        Vec3::new(0.0, c, -2.0 * c * s),
    );
    let map = Affine3::from_parts(turn, at - Point3::origin());
    let cube = finished("the cube", cube, tol);
    let cube = topo::transform_rigid(&cube, &geom_core::test_support::rigid(&map, tol)).unwrap();
    finished("the turned cube", cube, tol)
}

/// A block with a slot whose floor stands `floor·ε` over the cut, and a
/// void under the cut whose top corner stands `corner·ε` over it.
fn slotted_over_a_void((floor, corner): (f64, f64), tol: Tol) -> AtRestBody<f64> {
    let (floor, corner) = (1.0 + floor * tol.eps(), 1.0 + corner * tol.eps());
    let block = brick::<f64>((0.0, 20.0), (0.0, 3.0), (0.0, 20.0), tol);
    let slot = brick::<f64>((2.0, 4.0), (floor, 5.0), (2.0, 4.0), tol);
    let slotted = less(
        &finished("the block", block, tol),
        &finished("the slot", slot, tol),
        tol,
    );
    less(
        &slotted,
        &cube_under(Point3::new(15.0, corner, 10.0), tol),
        tol,
    )
}

/// **A corner is recorded on the face its cut leaves where the face's own
/// plane holds it, and the split refuses where that plane reads it in
/// band**: the floor and the corner each lie in the cut, `0.9ε` off it. On
/// opposite sides they stand `1.8ε` apart.
///
/// Red (a panic in `topo`'s `Held::check`) where the corner is held on a
/// face by the margin the cut plane read. Red where its offset from the
/// face's plane is not read: the corner is recorded on the face, and the
/// finish refuses the record.
#[test]
fn a_void_corner_is_read_against_the_plane_its_merged_face_wears() {
    let tol = Tol::witness();
    let r = split_at_one(&slotted_over_a_void((0.9, 0.0), tol), tol).expect("splits");
    let below = r.below.body().expect("the side under the cut");
    assert_eq!(topo::FinishedBody::records(below).len(), 1);
    for at in [(0.9, -0.9), (-0.9, 0.9)] {
        let r = split_at_one(&slotted_over_a_void(at, tol), tol);
        assert!(
            matches!(
                r,
                Err(SplitError::Finish(SplitFinishError::OnVertexUnplaced {
                    error: ContainError::Escalated {
                        decision: Some(ContainDecision::Carrier),
                        ..
                    },
                    ..
                }))
            ),
            "floor and corner at {at:?} ε: {r:?}"
        );
    }
}

/// A plate `width` deep with a post at `x = 2`, a step on its flank, and a
/// second step 8 m along: the first `width` wide and tilted, its two edges
/// `tilt·ε` under and over the cut, the second `far·ε` over it.
fn two_steps((width, tilt, far): (f64, f64, f64), tol: Tol) -> AtRestBody<f64> {
    let (tilt, far) = (tilt * tol.eps(), 1.0 + far * tol.eps());
    let outline = [
        (0.0, 0.0),
        (20.0, 0.0),
        (20.0, 0.5),
        (10.0 + width, 0.5),
        (10.0 + width, far),
        (10.0, far),
        (10.0, 0.5),
        (2.0 + width, 0.5),
        (2.0 + width, 1.0 + tilt),
        (2.0, 1.0 - tilt),
        (2.0, 2.0),
        (2.0 - width, 2.0),
        (2.0 - width, 0.5),
        (0.0, 0.5),
    ];
    let outline = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    finished("the two steps", prism_at(outline, 0.0, width, tol), tol)
}

/// **A corner off to the side of a cut face is never refused for its
/// offset from that face's plane**: the tilted step merges with the face
/// the cut leaves under the post, which keeps the step's plane. Carried 8 m
/// to the second step, whose corners lie in the cut, that plane stands
/// definitely off them (120 and 24 ε at the first three), or in band of
/// them (5 ε at the last). Every split builds, and records nothing.
///
/// Red (a panic in `topo`'s `Held::check`) at the first three where a
/// corner is held on the face, and red at the last where its offset from
/// the plane is read before the face's region.
#[test]
fn a_corner_beside_a_tilted_cut_face_is_outside_it() {
    let tol = Tol::witness();
    for at in [
        (0.01, 0.15, 0.0),
        (0.01, 0.15, 0.9),
        (0.1, 0.3, 0.0),
        (1.0, 0.3, 0.0),
    ] {
        let r = split_at_one(&two_steps(at, tol), tol).unwrap_or_else(|e| panic!("{at:?}: {e:?}"));
        for part in [&r.below, &r.above] {
            let side = part.body().expect("both sides hold material");
            assert!(topo::FinishedBody::records(side).is_empty(), "{at:?}");
        }
    }
}
