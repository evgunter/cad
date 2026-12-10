//! **The faces whose region the ruled reader cannot read**
//! ([`FaceGeo::PartialWall`], [`FaceGeo::PartialCone`]): held as the
//! ball about a point that holds the face ([`partial_wall`],
//! [`partial_cone`]), a query refuses only where that ball could decide
//! it, and answers past it.
//!
//! A partial cone is live through the public verbs: a cone face bounded
//! by a hyperbola or another spline edge reaches it, and the sweep rows
//! `shell7_seam_corner::a_three_quarter_turn_cone_frustum_hollows` and
//! `sf2b_r2_probes::r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges`
//! pin it through a door (`sweep/tests/bool2_cone_doors.rs` names a
//! third route). No test in the suite builds a partial wall through a
//! door: a spline ruling re-described on the wall's own chart is
//! `Unimplemented`, and as a plane's intersection it is not adjacent to
//! a sheet's faces. The rows here build each record with the functions
//! `face_geo` builds it with, on a face whose region is readable, and
//! read it where `face_geo` hands it on, on both lanes.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

/// The unit wall over a quarter turn `u ∈ [0, π/2]`, `z ∈ [0, 1]`, as a
/// partial wall: the ball about its first boundary point, which is
/// `(1, 0, 0)`.
fn wall<T: Decide + crate::props::AtRestPolicy>() -> (Body<T>, FaceKey, FaceGeo<T>) {
    let mut body = Body::<T>::new();
    let face = cyl_wall_sheet::<T>(
        &mut body,
        CylFrame::canonical(1.0),
        (0.0, core::f64::consts::FRAC_PI_2),
        (0.0, 1.0),
        Tol::witness(),
    );
    let axis = geom::Line {
        origin: Point3::origin(),
        dir: UnitVec3::exact_z(),
    };
    let geo = partial_wall(&body, face, (axis, T::one()), band()).expect("the partial wall");
    (body, face, geo)
}

fn on_wall<T: Decide>(u: f64, z: f64) -> Point3<T> {
    let f = T::from_f64;
    Point3::new(f(u.cos()), f(u.sin()), f(z))
}

/// **A partial wall refuses a point on its carrier only inside the ball
/// holding it**: the face's far corner from its anchor, `(0, 1, 1)`,
/// its middle, and a point of the wall off the face but within the ball
/// refuse; a point 50 m up the carrier is off the face. At `f64` and on
/// the `Interval` lane. Red against a ball that does not hold the face
/// (half its radius, or moved off the anchor), which passes the far
/// corner as off the face.
#[test]
fn a_partial_wall_refuses_only_inside_its_ball() {
    fn at<T: Decide + crate::props::AtRestPolicy>() {
        let (body, face, geo) = wall::<T>();
        for (what, q) in [
            (
                "the far corner",
                on_wall::<T>(core::f64::consts::FRAC_PI_2, 1.0),
            ),
            (
                "the face's middle",
                on_wall::<T>(core::f64::consts::FRAC_PI_4, 0.5),
            ),
            ("off the face within the ball", on_wall::<T>(-0.3, 0.5)),
        ] {
            assert!(
                matches!(
                    face_holds(&body, face, &geo, q, band()),
                    Err(PointInSolidError::WallOutlineUnsupported { .. })
                ),
                "{what} refuses"
            );
        }
        assert!(
            matches!(
                face_holds(&body, face, &geo, on_wall::<T>(0.7, 50.0), band()),
                Ok(false)
            ),
            "a point 50 m up is off the face"
        );
    }
    at::<f64>();
    at::<geom_core::Interval>();
}

/// **A ray past a partial wall's ball crosses it; one through the face
/// is blocked**: along `x` at `y = 0.5`, 50 m up, the ray meets the
/// wall only outside the ball holding the face, and its crossings read;
/// at `z = 0.5` it meets the face, which blocks it. At `f64` and on the
/// `Interval` lane. Red against the stand-off read Negative everywhere
/// (a ball that does not hold the face is red on the `face_holds` row,
/// not here: this ray's root inside the face stays inside a halved
/// ball).
#[test]
fn a_ray_past_a_partial_walls_ball_crosses_it() {
    fn at<T: Decide + crate::props::AtRestPolicy>() {
        let (body, face, geo) = wall::<T>();
        let geos = [(face, geo)];
        let f = T::from_f64;
        let ray = |z: f64| geom::Ray::new(Point3::new(f(-3.0), f(0.5), f(z)), UnitVec3::exact_x());
        let ball = |z: f64| selection_ball(&body, &[face], ray(z).line().origin, band()).unwrap();
        assert!(
            ray_crossings(
                &body,
                &geos,
                (ball(50.0), ray(50.0).line().dir, f(0.0)),
                band(),
                SCHEDULE_ROWS
            )
            .is_ok(),
            "a ray past the ball crosses"
        );
        assert!(
            matches!(
                ray_crossings(
                    &body,
                    &geos,
                    (ball(0.5), ray(0.5).line().dir, f(0.0)),
                    band(),
                    SCHEDULE_ROWS
                ),
                Err(RayFault::Blocked(
                    PointInSolidError::WallOutlineUnsupported { .. }
                ))
            ),
            "a ray through the face is blocked"
        );
    }
    at::<f64>();
    at::<geom_core::Interval>();
}

/// The cone of half-angle π/4 about `z` from the origin, its face up to
/// `z = 2` ([`crate::test_support_fixtures::cone_cap`]), as a partial
/// cone: the ball about the apex, out to the rim's `2√2`.
fn cone<T: Decide + crate::props::AtRestPolicy>() -> (Body<T>, FaceKey, FaceGeo<T>) {
    let alpha = core::f64::consts::FRAC_PI_4;
    let (body, face) = crate::test_support_fixtures::cone_cap_in::<T>(alpha, 2.0, Tol::witness());
    let axis = geom::Line {
        origin: Point3::origin(),
        dir: UnitVec3::exact_z(),
    };
    let geo =
        partial_cone(&body, face, (axis, T::from_f64(alpha)), band()).expect("the partial cone");
    (body, face, geo)
}

/// **A partial cone refuses a point on its carrier only inside the ball
/// holding it, and a ray past that ball crosses it**: the rim point
/// `(2, 0, 2)` and a point on the face refuse, a point 50 m up the cone
/// is off the face; a ray along `x` 50 m up meets the cone only outside
/// the ball and crosses, one at `z = 1` meets the face and is blocked.
/// At `f64` and on the `Interval` lane. Red against a ball that does not
/// hold the face (on the refusals), and against the stand-off read
/// Negative everywhere (the ray 50 m up then blocks).
#[test]
fn a_partial_cone_refuses_only_inside_its_ball() {
    fn at<T: Decide + crate::props::AtRestPolicy>() {
        let (body, face, geo) = cone::<T>();
        let f = T::from_f64;
        let p = |x: f64, y: f64, z: f64| Point3::new(f(x), f(y), f(z));
        for (what, q) in [
            ("the rim", p(2.0, 0.0, 2.0)),
            ("the face", p(0.0, 1.0, 1.0)),
        ] {
            assert!(
                matches!(
                    face_holds(&body, face, &geo, q, band()),
                    Err(PointInSolidError::PartialConeFace { .. })
                ),
                "{what} refuses"
            );
        }
        assert!(
            matches!(
                face_holds(&body, face, &geo, p(0.0, 50.0, 50.0), band()),
                Ok(false)
            ),
            "a point 50 m up is off the face"
        );
        let geos = [(face, geo)];
        let ray = |z: f64| geom::Ray::new(p(-2.0 * z - 1.0, 0.3, z), UnitVec3::exact_x());
        let ball = |z: f64| selection_ball(&body, &[face], ray(z).line().origin, band()).unwrap();
        assert!(
            ray_crossings(
                &body,
                &geos,
                (ball(50.0), ray(50.0).line().dir, f(0.0)),
                band(),
                SCHEDULE_ROWS
            )
            .is_ok(),
            "a ray past the ball crosses"
        );
        assert!(
            matches!(
                ray_crossings(
                    &body,
                    &geos,
                    (ball(1.0), ray(1.0).line().dir, f(0.0)),
                    band(),
                    SCHEDULE_ROWS
                ),
                Err(RayFault::Blocked(PointInSolidError::PartialConeFace { .. }))
            ),
            "a ray through the face is blocked"
        );
    }
    at::<f64>();
    at::<geom_core::Interval>();
}

/// **A trimmable cone's generator-parallel rung is levered over the run
/// its ball about the apex makes**: on the cone face of half-angle π/4
/// up to its rim at `z = 2`, the ball's radius is `2√2`, so the ray's run
/// reaches `2√2` either way from the apex's foot on it, where the lead is
/// read and levered. A ray 0.5 outside a generator, turned toward the
/// axis by `φ` so that the lead coefficient times that reach is 15 of the
/// band's zero thresholds, has its lead decided and its crossings read.
/// Red against the ball read at half its radius, whose run's reach puts
/// the lead in band, so the ray grazes.
#[test]
fn a_trimmable_cones_generator_rung_is_levered_over_its_balls_run() {
    let alpha = core::f64::consts::FRAC_PI_4;
    let (body, face) = crate::test_support_fixtures::cone_cap(alpha, 2.0, Tol::witness());
    let charts = SolidFaces::of_body(&body).expect("its faces").charts;
    let geos = [(
        face,
        face_geo(&body, face, &charts, band()).expect("the face's geometry"),
    )];
    assert!(
        matches!(geos[0].1, FaceGeo::Cone { .. }),
        "a trimmable cone face"
    );
    let reach = 2.0 * 2f64.sqrt();
    let phi = 15.0 * band().zero() / reach;
    let d = Vec3::new((alpha - phi).sin(), 0.0, (alpha - phi).cos());
    let n = Vec3::new(1.0, 0.0, -1.0) * core::f64::consts::FRAC_1_SQRT_2;
    let ray = geom::Ray::new(
        Point3::new(1.0, 0.0, 1.0) + n * 0.5 - d * 0.5,
        geom::stated_direction(d),
    );
    assert!(
        carrier_roots(&geos, &ray, 10.0, band(), SCHEDULE_ROWS).is_ok(),
        "the lead decides over the run, and the crossings read"
    );
}
