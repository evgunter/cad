//! **A body with a spheroid face measures its closed form**, inside its
//! certified enclosure at `Interval` and to a rounding at `f64`: the whole
//! spheroid `4/3·π·a²·c`, a wedge its
//! angle's share, a zone on its two caps `π·a²·(h − (z₁³ − z₀³)/(3c²))`, and
//! a wedge of that, prolate and oblate to 10:1 and round.
//!
//! Each body is one that the revolve builds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Bounds, Decide, Interval, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::spheroid_zone;
use topo::AtRestPolicy;
use topo::test_support as ts;

fn tol() -> Tol {
    Tol::witness()
}

/// The volume of the spheroid of radii `(a, c)` between two heights.
fn between((a, c): (f64, f64), (z0, z1): (f64, f64)) -> f64 {
    PI * a * a * ((z1 - z0) - (z1.powi(3) - z0.powi(3)) / (3.0 * c * c))
}

/// A body by its name: its latitudes, its turn, and its volume at a polar
/// radius.
type Case = (&'static str, (f64, f64), Revolution<f64>, fn(f64) -> f64);

const WHOLE: (f64, f64) = (-FRAC_PI_2, FRAC_PI_2);
const ZONE: (f64, f64) = (-0.6, 0.0);
const CASES: [Case; 5] = [
    ("whole", WHOLE, Revolution::Full, |c| 4.0 / 3.0 * PI * c),
    ("wedge of 1 rad", WHOLE, Revolution::Partial(1.0), |c| {
        2.0 / 3.0 * c
    }),
    ("wedge of 4 rad", WHOLE, Revolution::Partial(4.0), |c| {
        8.0 / 3.0 * c
    }),
    ("zone", ZONE, Revolution::Full, |c| {
        between((1.0, c), (-c * 0.6f64.sin(), 0.0))
    }),
    ("wedge of a zone", ZONE, Revolution::Partial(2.0), |c| {
        between((1.0, c), (-c * 0.6f64.sin(), 0.0)) / PI
    }),
];

/// Each body at each ratio, at home and then turned and moved 600 m, with
/// its volume read through the measure door and its closed form.
fn each_body<T: Decide + AtRestPolicy + Bounds>(
    mut row: impl FnMut(&str, f64, (f64, f64), f64, f64),
) {
    let at = |x: f64| T::from_f64(x);
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::new(at(3.0), at(1.0), at(2.0)),
        Vec3::new(at(2.0), at(-3.0), at(6.0)) / at(7.0),
        at(1.3),
    );
    // An enclosed turn is wider than a fine ε reads as rigid.
    let away = (tol().eps() >= 1e-10).then(|| geom_core::test_support::rigid(&turn, tol()));
    let out = RigidMotion::translation(Vec3::new(at(600.0), at(-200.0), at(90.0))).unwrap();
    for (name, latitudes, turned, volume) in CASES {
        for ratio in [1.0, 10.0, 0.1, 2.0, 0.5, 1.0 + 100.0 * tol().eps()] {
            let body = spheroid_zone::<T>((1.0, ratio), latitudes, turned, tol());
            let mut places = vec![("at home", body)];
            if let Some(away) = &away {
                let moved = topo::transform_rigid(&places[0].1, away)
                    .and_then(|turned| topo::transform_rigid(&turned, &out))
                    .unwrap();
                places.push(("moved", moved));
            }
            for (place, body) in places {
                let name = format!("{name}, ratio {ratio}, {place}");
                let (_, held) = ts::measure_to(
                    &body,
                    topo::Settle::Resolution(geom_core::quantity::Length::from_meters(
                        tol().eps().max(1e-9),
                    )),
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
/// body of its size by, and to its own ulp.
#[test]
fn a_spheroids_body_measures_its_closed_form() {
    each_body::<f64>(|name, ratio, (value, _), want, surface| {
        let size = ratio.max(1.0);
        let reach = size + if name.ends_with("moved") { 640.0 } else { 0.0 };
        let miss = (value - want).abs();
        assert!(
            miss <= f64::EPSILON * (reach * size + want),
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
