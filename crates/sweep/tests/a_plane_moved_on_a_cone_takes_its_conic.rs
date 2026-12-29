//! **A plane that cuts a cone in a parabola or a hyperbola moves along its
//! own normal, and its edge moves onto the moved plane's conic**
//! (`topo::replace_face_offset`, one chart). Each solid is a frustum's half
//! (`reach_cone_split`), so the moved one is the half that a plane as far
//! on would have cut, whose volume the slice oracle reads with no conic in
//! it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use crate::reach_cone_split::{
    FRUSTUM_VOLUME, alpha, askew, halves, narrowing, past_line, revolved, spline_halves_hold, unit,
    widening,
};
use geom_core::{Affine3, Point3, Tol, Vec3, WorkAllowance};
use topo::splitting::{SplitPlane, split};
use topo::{Body, FaceKey, ReplaceFaceError};

/// The normal of a cut tilted by `phi` off the axis.
pub(crate) fn tilted(phi: f64) -> Vec3<f64> {
    Vec3::new(phi.sin(), phi.cos(), 0.0)
}

/// `body`, carried by `pose`, cut by the plane through `at` of tilt `phi`:
/// the half past the plane and the one before it.
pub(crate) fn cut(
    what: &str,
    body: &Body<f64>,
    (at, phi): (Point3<f64>, f64),
    pose: Affine3<f64>,
) -> (Body<f64>, Body<f64>) {
    let tol = Tol::witness();
    let rigid = geom_core::test_support::rigid(&pose, tol);
    let placed = topo::transform_rigid(body, &rigid).unwrap();
    let plane = SplitPlane {
        origin: pose.transform_point(at),
        normal: unit(pose.transform_vec(tilted(phi))),
    };
    let placed = sweep::test_support::finished("the operand", placed, tol);
    let result = split(&placed, &plane, tol)
        .unwrap_or_else(|e| panic!("{what}: {}", e.render(geom_brep::recourse::Reading::Build)));
    halves(&result, what)
}

/// The one plane face of `body` across `n` through `at`, and the sign of
/// its chart's normal along `n`.
fn face_across(body: &Body<f64>, at: Point3<f64>, n: Vec3<f64>) -> (FaceKey, f64) {
    let across: Vec<_> = body
        .faces()
        .filter_map(|(key, _)| match body.face_surface(key) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let along = frame.axis().dot(n);
                let on = (frame.origin() - at).dot(n).abs() < 1e-6;
                (on && along.abs() > 1.0 - 1e-9).then_some((key, along.signum()))
            }
            _ => None,
        })
        .collect();
    let [one] = across[..] else {
        panic!("one face across the cut, got {across:?}");
    };
    one
}

/// `body`'s face across `n` through `at` moved by `d` along `n`.
pub(crate) fn moved(
    body: &Body<f64>,
    (at, n): (Point3<f64>, Vec3<f64>),
    d: f64,
) -> Result<Body<f64>, ReplaceFaceError<f64>> {
    let (face, along) = face_across(body, at, n);
    let mut work = body.clone();
    topo::replace_face_offset(
        &mut work,
        face,
        along * d,
        Tol::witness(),
        WorkAllowance::ONE,
    )?;
    Ok(work)
}

/// Both halves of `body` cut through `at` at tilt `phi`, their cut faces
/// moved by `d` along the cut's normal: the halves of the cut `d` further
/// on, of the volumes `past` reads there. Moved back, they are the first
/// halves again.
fn moves_along(
    what: &str,
    (body, volume): (&Body<f64>, f64),
    (at, phi): (Point3<f64>, f64),
    d: f64,
    pose: Affine3<f64>,
    past: impl Fn(Point3<f64>) -> f64,
) {
    let (above, below) = cut(what, body, (at, phi), pose);
    let n = pose.transform_vec(tilted(phi));
    let stands = pose.transform_point(at);
    let go = |half: &Body<f64>, at: Point3<f64>, d: f64| {
        moved(half, (at, n), d)
            .unwrap_or_else(|e| panic!("{what}: {}", e.render(geom_brep::recourse::Reading::Build)))
    };
    let there = [&above, &below].map(|half| go(half, stands, d));
    let want = past(at + tilted(phi) * d);
    spline_halves_hold(what, (&there[0], &there[1]), (want, volume - want));
    let back = there.each_ref().map(|half| go(half, stands + n * d, -d));
    let want = past(at);
    let what = format!("{what}, and back");
    spline_halves_hold(&what, (&back[0], &back[1]), (want, volume - want));
}

/// The volume of the solid of revolution `r` past the plane of tilt `phi`
/// through a point.
fn past_tilted(r: fn(f64) -> f64, phi: f64) -> impl Fn(Point3<f64>) -> f64 {
    move |at| past_line(r, |y| at.x + (at.y - y) * phi.cos() / phi.sin())
}

/// **A cut along the axis, across it at a parabola's tilt and past one, on
/// both nappes**, as it stands and moved: across the whole wall, and at
/// `x = 0.7` over the hyperbola's vertex, where the edge turns round.
#[test]
fn a_moved_cut_takes_the_next_parabola_or_hyperbola() {
    let middle = Point3::new(0.0, 0.5, 0.0);
    for (name, f) in [("narrowing", narrowing()), ("widening", widening())] {
        for (at, phi) in [
            (Point3::new(0.3, 0.0, 0.0), FRAC_PI_2),
            (Point3::new(0.7, 0.0, 0.0), FRAC_PI_2),
            (middle, FRAC_PI_2 - alpha()),
            (middle, 1.3),
        ] {
            for (how, pose) in [("", Affine3::identity()), (", moved", askew())] {
                for d in [0.05, -0.05] {
                    moves_along(
                        &format!("{name}, tilt {phi} through {at:?}{how}, by {d}"),
                        (&f.body, FRUSTUM_VOLUME),
                        (at, phi),
                        d,
                        pose,
                        past_tilted(f.r, phi),
                    );
                }
            }
        }
    }
}

/// **A tilt near the parabola's moves on its own conic**, an ellipse a
/// little to one side and a hyperbola a little to the other. An ellipse
/// whose own size rounds past the run's ε is not asked
/// (`work/germ/conic-section-just-past-its-band-fails-certification-downstream.md`).
#[test]
fn a_moved_cut_near_the_parabolas_tilt_keeps_its_conic() {
    let f = narrowing();
    for off in [-1e-3, -1e-5, 1e-5, 1e-3] {
        if off < 0.0 && -off * Tol::witness().eps() < 1e-16 {
            println!("SKIPPED {off:e}: its ellipse is longer than this ε holds");
            continue;
        }
        let phi = FRAC_PI_2 - alpha() + off;
        moves_along(
            &format!("{off:e} past the parabola's tilt"),
            (&f.body, FRUSTUM_VOLUME),
            (Point3::new(0.0, 0.5, 0.0), phi),
            0.05,
            Affine3::identity(),
            past_tilted(f.r, phi),
        );
    }
}

/// **A cut moved close to the axis of a cone whole to its apex** takes the
/// hyperbola that turns within that distance of the apex, on the branch the
/// solid is on: the other nappe's stands as near its vertex as this one.
#[test]
fn a_cut_moved_close_to_a_whole_cones_axis_keeps_its_branch() {
    let cone = revolved(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]);
    for to in [3e-2, 1e-2, 1e-3] {
        moves_along(
            &format!("moved to {to:e} off the axis"),
            (&cone, PI / 3.0),
            (Point3::new(0.1, 0.0, 0.0), FRAC_PI_2),
            to - 0.1,
            Affine3::identity(),
            past_tilted(|y| 1.0 - y, FRAC_PI_2),
        );
    }
}

/// **A cut moved until its arc crosses another edge of the wall refuses**:
/// a pocket stands in the wall past the cut, and the cut is moved into it.
/// Short of the pocket it builds.
#[test]
fn a_cut_moved_into_a_pocket_beside_its_arc_refuses() {
    let tol = Tol::witness();
    let pocket = sweep::test_support::brick::<f64>((0.3, 3.0), (0.35, 0.42), (0.1, 3.0), tol);
    let pocket = sweep::test_support::finished("the pocket", pocket, tol);
    let wall = sweep::test_support::finished("the operand", widening().body, tol);
    let topo::BooleanResult::Body(bitten) = topo::subtract(&wall, &pocket, tol).unwrap() else {
        panic!("the pocket leaves a solid");
    };
    let from = (Point3::new(0.2, 0.0, 0.0), FRAC_PI_2);
    let (above, _) = cut("beside the pocket", &bitten.body, from, Affine3::identity());
    let n = Vec3::unit_x();
    moved(&above, (from.0, n), 0.05).unwrap_or_else(|e| {
        panic!(
            "short of the pocket: {}",
            e.render(geom_brep::recourse::Reading::Build)
        )
    });
    let got = moved(&above, (from.0, n), 0.15).map(|_| ());
    assert!(
        matches!(got, Err(ReplaceFaceError::MovedEdgesMeet { .. })),
        "into the pocket: got {got:?}"
    );
}
