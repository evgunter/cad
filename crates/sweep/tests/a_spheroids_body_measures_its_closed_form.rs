//! **A body with a spheroid face measures its closed form inside its
//! certified enclosure**: the whole spheroid `4/3·π·a²·c`, a wedge its
//! angle's share, a zone on its two caps `π·a²·(h − (z₁³ − z₀³)/(3c²))`, and
//! a wedge of that, prolate and oblate to 10:1 and round.
//!
//! No door mints a spheroid, so each body is a sphere's stretched
//! (`topo::test_support::stretched_along`), and is measured unvalidated.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::Body;
use topo::test_support as ts;

fn tol() -> Tol {
    Tol::witness()
}

/// The volume of the spheroid of radii `(a, c)` between two heights.
fn between((a, c): (f64, f64), (z0, z1): (f64, f64)) -> f64 {
    PI * a * a * ((z1 - z0) - (z1.powi(3) - z0.powi(3)) / (3.0 * c * c))
}

/// A sphere's body on `y` by its name, and its volume stretched by a ratio.
type Case = (&'static str, Body<f64>, fn(f64) -> f64);

fn bodies() -> Vec<Case> {
    let half_disc = || vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)];
    let (sin, cos) = 0.6f64.sin_cos();
    let zone = vec![
        (Point2::new(0.0, -sin), 0.0),
        (Point2::new(cos, -sin), (0.6f64 / 4.0).tan()),
        (Point2::new(1.0, 0.0), 0.0),
        (Point2::new(0.0, 0.0), 0.0),
    ];
    let turned = |profile, turn| revolved_about_y(profile, turn, tol());
    vec![
        ("whole", turned(half_disc(), Revolution::Full), |c| {
            4.0 / 3.0 * PI * c
        }),
        (
            "wedge of 1 rad",
            turned(half_disc(), Revolution::Partial(1.0)),
            |c| 2.0 / 3.0 * c,
        ),
        (
            "wedge of 4 rad",
            turned(half_disc(), Revolution::Partial(4.0)),
            |c| 8.0 / 3.0 * c,
        ),
        ("zone", turned(zone.clone(), Revolution::Full), |c| {
            between((1.0, c), (-c * 0.6f64.sin(), 0.0))
        }),
        (
            "wedge of a zone",
            turned(zone, Revolution::Partial(2.0)),
            |c| between((1.0, c), (-c * 0.6f64.sin(), 0.0)) / PI,
        ),
    ]
}

/// **Every body's certified enclosure holds its closed form** to the
/// rounding of its stored points, and is no wider than a nanometre over its
/// surface, at home, and turned and moved 600 m. The enclosure is of the
/// body as stored, whose points stand an ulp of their place off the ideal
/// body's, so the closed form is allowed `miss` outside it.
///
/// Mutant: a spheroid's ellipse meridians routed to the quadrature
/// (`topo::props::takes_quadrature`), which refuses its chart.
#[test]
fn a_spheroids_body_measures_its_closed_form() {
    let axis = (Point3::origin(), Vec3::unit_y());
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::new(3.0, 1.0, 2.0),
        Vec3::new(2.0, -3.0, 6.0) / 7.0,
        1.3,
    );
    let away = geom_core::test_support::rigid(&turn, tol());
    let out = RigidMotion::translation(Vec3::new(600.0, -200.0, 90.0)).unwrap();
    for (name, body, volume) in bodies() {
        for ratio in [1.0, 10.0, 0.1, 2.0, 0.5, 1.0 + 1e-8] {
            let body = ts::stretched_along(&body, axis, ratio, tol());
            let moved = topo::transform_rigid(&body, &away)
                .and_then(|turned| topo::transform_rigid(&turned, &out))
                .unwrap();
            let want = volume(ratio);
            for (place, body, miss) in [("at home", body, 1e-14), ("moved", moved, 1e-11)] {
                let at = format!("{name}, ratio {ratio}, {place}");
                let largest = 8.0 * ratio.max(1.0);
                // Raw door: tier 3 refuses a body with a spheroid face
                // (EdgeCertification), and its measure is the subject.
                let (_, held) = ts::measure_to(
                    &body,
                    topo::Settle::Resolution(geom_core::quantity::Length::from_meters(1e-9)),
                    tol(),
                )
                .unwrap_or_else(|e| panic!("{at}: {e}"));
                let (lo, hi) = held.volume.unwrap().pair();
                let slack = miss * largest;
                assert!(
                    lo - slack <= want && want <= hi + slack && hi - lo <= 1e-9 * largest,
                    "{at}: [{lo}, {hi}] against {want}"
                );
                // The oracle's areas of the two slenderest
                // (`scripts/oracles/spheroid_area_mpmath.py`), whole.
                let area = match ratio {
                    10.0 => 15.780376623747747,
                    0.1 => 1.030_083_021_498_548_1,
                    _ => continue,
                };
                if name == "whole" {
                    let miss = (held.surface_area - 2.0 * PI * area).abs();
                    assert!(miss <= 1e-11 * area, "{at}: the area is {miss} off");
                }
            }
        }
    }
}
