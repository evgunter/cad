//! **A body with a spheroid face measures its closed form**, inside its
//! certified enclosure at `Interval` and to a rounding at `f64`: the whole
//! spheroid `4/3·π·a²·c`, a wedge its
//! angle's share, a zone on its two caps `π·a²·(h − (z₁³ − z₀³)/(3c²))`, and
//! a wedge of that, prolate and oblate to 10:1 and round.
//!
//! No door mints a spheroid, so each body is a sphere's stretched
//! (`topo::test_support::stretched_along`), and is measured unvalidated.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use geom_core::{Bounds, Decide, Interval, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y_at;
use topo::test_support as ts;
use topo::{AtRestPolicy, Body};

fn tol() -> Tol {
    Tol::witness()
}

/// The volume of the spheroid of radii `(a, c)` between two heights.
fn between((a, c): (f64, f64), (z0, z1): (f64, f64)) -> f64 {
    PI * a * a * ((z1 - z0) - (z1.powi(3) - z0.powi(3)) / (3.0 * c * c))
}

/// A sphere's body on `y` by its name, and its volume stretched by a ratio.
type Case<T> = (&'static str, Body<T>, fn(f64) -> f64);

fn bodies<T: Decide + AtRestPolicy>() -> Vec<Case<T>> {
    let at = |x: f64| T::from_f64(x);
    let p = |x: f64, y: f64| Point2::new(at(x), at(y));
    let half_disc = || vec![(p(0.0, -1.0), at(1.0)), (p(0.0, 1.0), at(0.0))];
    let (sin, cos) = 0.6f64.sin_cos();
    let zone = vec![
        (p(0.0, -sin), at(0.0)),
        (p(cos, -sin), at((0.6f64 / 4.0).tan())),
        (p(1.0, 0.0), at(0.0)),
        (p(0.0, 0.0), at(0.0)),
    ];
    let turned = |profile, turn| revolved_about_y_at(profile, turn, tol());
    vec![
        ("whole", turned(half_disc(), Revolution::Full), |c| {
            4.0 / 3.0 * PI * c
        }),
        (
            "wedge of 1 rad",
            turned(half_disc(), Revolution::Partial(at(1.0))),
            |c| 2.0 / 3.0 * c,
        ),
        (
            "wedge of 4 rad",
            turned(half_disc(), Revolution::Partial(at(4.0))),
            |c| 8.0 / 3.0 * c,
        ),
        ("zone", turned(zone.clone(), Revolution::Full), |c| {
            between((1.0, c), (-c * 0.6f64.sin(), 0.0))
        }),
        (
            "wedge of a zone",
            turned(zone, Revolution::Partial(at(2.0))),
            |c| between((1.0, c), (-c * 0.6f64.sin(), 0.0)) / PI,
        ),
    ]
}

/// Each body at each ratio, at home and then turned and moved 600 m, with
/// its volume read through the measure door and its closed form.
fn each_body<T: Decide + AtRestPolicy + Bounds>(
    mut row: impl FnMut(&str, f64, (f64, f64), f64, f64),
) {
    let axis = (Point3::origin(), Vec3::unit_y());
    let at = |x: f64| T::from_f64(x);
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::new(at(3.0), at(1.0), at(2.0)),
        Vec3::new(at(2.0), at(-3.0), at(6.0)) / at(7.0),
        at(1.3),
    );
    let away = geom_core::test_support::rigid(&turn, tol());
    let out = RigidMotion::translation(Vec3::new(at(600.0), at(-200.0), at(90.0))).unwrap();
    for (name, body, volume) in bodies::<T>() {
        for ratio in [1.0, 10.0, 0.1, 2.0, 0.5, 1.0 + 1e-8] {
            let body = ts::stretched_along(&body, axis, T::from_f64(ratio), tol());
            let moved = topo::transform_rigid(&body, &away)
                .and_then(|turned| topo::transform_rigid(&turned, &out))
                .unwrap();
            for (place, body) in [("at home", body), ("moved", moved)] {
                let name = format!("{name}, ratio {ratio}, {place}");
                // Raw door: tier 3 refuses a body with a spheroid face
                // (EdgeCertification), and its measure is the subject.
                let (_, held) = ts::measure_to(
                    &body,
                    topo::Settle::Resolution(geom_core::quantity::Length::from_meters(1e-9)),
                    tol(),
                )
                .unwrap_or_else(|e| panic!("{name}: {e}"));
                let volume = (held.volume.unwrap().pair(), volume(ratio));
                row(&name, ratio, volume.0, volume.1, held.surface_area);
            }
        }
    }
}

/// **Every body's certified enclosure holds its closed form**, read at
/// `Interval`, where every sum is an enclosure; the closed form is a double
/// and is allowed its own rounding outside. The body is enclosed from its
/// profile on, so its width is what its construction and its move leave
/// open.
///
/// Mutant: a spheroid's ellipse meridians routed to the quadrature
/// (`topo::props::takes_quadrature`), which refuses its chart.
#[test]
fn a_spheroids_body_is_enclosed_with_its_closed_form() {
    each_body::<Interval>(|name, _, (lo, hi), want, _| {
        let ulps = 4.0 * f64::EPSILON * want;
        assert!(
            lo - ulps <= want && want <= hi + ulps,
            "{name}: [{lo}, {hi}] against {want}"
        );
        assert!(hi - lo <= 1e-9 * want, "{name}: {:e} wide", hi - lo);
    });
}

/// **At `f64` every body's volume is its closed form's**, and the area of
/// the whole spheroid the oracle's. This is a number and no enclosure: a
/// closed form's ends at `f64` are the one value, which rounds: it is held to
/// what an ulp of a coordinate at the body's place moves the boundary of a
/// body of its size by.
#[test]
fn a_spheroids_body_measures_its_closed_form() {
    each_body::<f64>(|name, ratio, (value, _), want, surface| {
        let size = ratio.max(1.0);
        let reach = size + if name.ends_with("moved") { 640.0 } else { 0.0 };
        let miss = (value - want).abs();
        assert!(
            miss <= f64::EPSILON * reach * size,
            "{name}: {value} against {want}"
        );
        // The oracle's areas of the two slenderest, whole
        // (`scripts/oracles/spheroid_area_mpmath.py`).
        let area = match ratio {
            10.0 => 15.780376623747747,
            0.1 => 1.030_083_021_498_548_1,
            _ => return,
        };
        if name.starts_with("whole") {
            let miss = (surface - TAU * area).abs() / (TAU * area);
            assert!(miss <= 2e-14, "{name}: the area is {miss} off");
        }
    });
}
