//! **A rim divides a ball's face alike wherever its own vertex lies.** A
//! keel spun about its own axis is the same solid, its rim the same circle
//! on the sphere, and only the rim's vertex moves along it. So the ball
//! less the keel holds the same faces at the same volume, and passes tiers
//! 1, 3 and 3′, whether that vertex rests on a meridian the rim crosses
//! again (one edge–edge record names both meetings) or clear of it.
//!
//! Three balls: the revolve's own, whose one face wraps its seam; the one
//! poled along z; and the revolve's cut into two lunes, whose second
//! meridian is a plain edge between two faces and no seam.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, SQRT_2};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled_z, finished, revolved_about_y, two_lunes};
use topo::{AtRestBody, BooleanResult, subtract};

fn tol() -> Tol {
    Tol::witness()
}

fn turned(body: &AtRestBody<f64>, axis: Vec3<f64>, angle: f64) -> AtRestBody<f64> {
    let m = Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let moved = topo::transform_rigid(body, &geom_core::test_support::rigid(&m, tol())).unwrap();
    finished("the turned keel", moved, tol())
}

/// The faces and the volume of `ball ∖ keel`, one body that passes tiers
/// 1, 3 and 3′.
fn cut(what: &str, ball: &AtRestBody<f64>, keel: &AtRestBody<f64>) -> (usize, f64) {
    let r = match subtract(ball, keel, tol()) {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("{what}: {:?}, not a body", other.map(drop)),
    };
    assert_eq!(topo::validate(&r.body), Ok(()), "{what}: tier 1");
    assert_eq!(
        topo::validate_geometric(&r.body, tol()),
        Ok(()),
        "{what}: tier 3"
    );
    assert_eq!(
        topo::validate_pseudomanifold(&r.body, r.contacts(), tol()),
        Ok(()),
        "{what}: tier 3′"
    );
    let volume = topo::test_support::pinned_volume(
        what,
        &finished("the difference", r.body.clone(), tol()),
        tol(),
    )
    .volume;
    (r.body.faces().count(), volume)
}

/// **The rim's vertex on the meridian and off it cut one shape** (module
/// docs). Each keel is tilted about z, so that its axis lies in the plane
/// of the meridians; the spins `0` and `π` put its vertex on that plane,
/// where the rim crosses it, and `0.6` clear of it. The ball poled along z
/// has its meridians in the xz plane, which spins of `±π/2` reach. *Breaks
/// if* the record's meeting at the rim's own vertex hides its other one.
#[test]
fn a_rims_own_vertex_does_not_change_the_faces_it_divides() {
    let at = |r: f64, a: f64| (r * a.sin(), r * a.cos());
    let keel = |pts: [(f64, f64); 3]| {
        let verts = pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
        finished(
            "the keel",
            revolved_about_y(verts, Revolution::Full, tol()),
            tol(),
        )
    };
    let small = keel([at(SQRT_2, 0.4), (0.45, 1.15), (0.7, 1.05)]);
    let wide = keel([at(SQRT_2, 1.2), at(1.1, 1.0), at(1.1, 1.4)]);
    let whole = || {
        revolved_about_y(
            vec![
                (Point2::new(0.0, -SQRT_2), 1.0),
                (Point2::new(0.0, SQRT_2), 0.0),
            ],
            Revolution::Full,
            tol(),
        )
    };
    let spun = finished("the spun ball", whole(), tol());
    let mut lunes = whole();
    two_lunes(&mut lunes, tol());
    let lunes = finished("the lunes", lunes, tol());
    let poled = finished("the ball", ball_poled_z(SQRT_2, Vec3::zero(), tol()), tol());
    for (what, ball, keel, tilt, spins) in [
        ("the spun ball", &spun, &small, -1.0, [0.0, PI]),
        ("the spun ball, a wide rim", &spun, &wide, -1.4, [0.0, PI]),
        (
            "the lunes, on the edge that is no seam",
            &lunes,
            &small,
            FRAC_PI_2,
            [0.0, PI],
        ),
        (
            "the ball poled along z",
            &poled,
            &small,
            -FRAC_PI_2,
            [FRAC_PI_2, -FRAC_PI_2],
        ),
    ] {
        let posed = |spin: f64| turned(&turned(keel, Vec3::unit_y(), spin), Vec3::unit_z(), tilt);
        let (faces, volume) = cut(&format!("{what}, the vertex clear"), ball, &posed(0.6));
        for spin in spins {
            let what = format!("{what}, the vertex on the meridian at {spin}");
            let (got, v) = cut(&what, ball, &posed(spin));
            assert_eq!(got, faces, "{what}: faces");
            assert!(
                (v - volume).abs() < 1e-9 * volume,
                "{what}: {v}, not {volume}"
            );
        }
    }
}
