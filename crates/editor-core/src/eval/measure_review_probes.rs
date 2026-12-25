//! Review probes: a face's ball against a mesh of the face, and the
//! separation's enclosure where the directions are intervals.
#![allow(clippy::unwrap_used, clippy::panic)]

use super::face_ball;
use crate::eval::Seat;
use geom_core::{Band, Dual, Interval, Tol, Vec3};
use sweep::test_support as fx;

fn bodies(tol: Tol) -> Vec<(&'static str, topo::Body<f64>)> {
    let v = |x, y, z| Vec3::new(x, y, z);
    vec![
        ("ball poled y", fx::ball_poled_y(1.0, v(3.0, 0.0, 0.0), tol)),
        ("ball poled z", fx::ball_poled_z(1.0, v(0.0, 5.0, 0.0), tol)),
        ("dome", fx::dome(1.0, tol)),
        ("lentil", fx::lentil(tol)),
        ("lantern", fx::lantern(tol)),
        ("waisted", fx::waisted(tol)),
        (
            "sphere zone",
            fx::sphere_zone(0.3, sweep::Revolution::Full, tol),
        ),
        ("spool", fx::spool(sweep::Revolution::Full, tol)),
        ("domed cavity", fx::domed_cavity(tol)),
        ("pocket die", fx::pocket_die(0.0, 0.0, 0.0, tol)),
        ("rod sliver", fx::rod_sliver(tol)),
    ]
}

/// Every point of a face's mesh stands in the face's ball.
#[test]
fn a_faces_ball_holds_the_face() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut out = Vec::new();
    for (what, body) in bodies(tol) {
        let mesh = mesh::tessellate(&fx::at_rest(&body, tol), 1e-3, tol)
            .unwrap_or_else(|e| panic!("{what}: {e}"));
        for patch in &mesh.patches {
            let Some(ball) = face_ball(Seat::own(&body), patch.face, band) else {
                out.push(what);
                continue;
            };
            let far = patch
                .triangles
                .iter()
                .flatten()
                .map(|&i| (mesh.positions[i as usize] - ball.center()).norm())
                .fold(0.0_f64, f64::max);
            if far > ball.radius() + 1e-9 {
                out.push(what);
            }
        }
    }
    assert!(out.is_empty(), "outside: {out:?}");
}

/// **The width a separation gains between one interval direction and
/// itself grows with how far the plane is stored from the region**: the
/// value is enclosed, and 10 m off a turn known to 1e-8 rad makes it over
/// 1e-7 wide, where the stored points' own offset is 1.5e-11 wide.
#[test]
fn an_interval_direction_against_itself_is_wider_the_farther_it_is_stored() {
    use geom_core::{Real as _, test_support::RawEnds as _};
    let i = Interval::from_bounds;
    let t = i(0.3 - 0.5e-8, 0.3 + 0.5e-8);
    let n = Vec3::new(t.sin(), i(0.0, 0.0), t.cos());
    let p = |x: f64, z: f64| geom_core::Point3::new(i(x, x), i(0.0, 0.0), i(z, z));
    let want = 0.005 * 0.3_f64.cos();
    let width = |far: f64| {
        let d = geom_brep::planes_apart((p(0.0, 0.0), n), (p(0.0, 0.005), n), p(far, 0.0025));
        assert!(d.lo() <= want && want <= d.hi(), "{far}");
        d.hi() - d.lo()
    };
    assert!(width(0.05) < 2e-9 && width(10.0) > 1e-7);
}

/// The axes' separation against a difference quotient, over each input.
#[test]
fn the_axes_separation_has_its_derivative() {
    use geom::Line;
    let line = |o: [f64; 3], d: [f64; 3]| (o, d);
    let (a, b) = (
        line([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        line([0.3, 0.1, 7.0], [1e-12, 0.0, 1.0]),
    );
    let at = [0.1, 0.0, 0.5];
    let eval = |x: [f64; 5]| -> f64 {
        let o = geom_core::Point3::new(b.0[0] + x[0], b.0[1] + x[1], b.0[2]);
        let d = Vec3::new(b.1[0] + x[2], x[3], 1.0).normalize();
        let la = Line {
            origin: geom_core::Point3::origin(),
            dir: geom_core::UnitVec3::squared(Vec3::new(a.1[0], a.1[1], a.1[2])),
        };
        let lb = Line {
            origin: o,
            dir: geom_core::UnitVec3::squared(d),
        };
        geom_brep::axes_apart(&la, &lb, geom_core::Point3::new(at[0], at[1], at[2] + x[4]))
    };
    for k in 0..5 {
        let c = |v: f64, s: bool| Dual::new(v, if s { 1.0 } else { 0.0 });
        let z = Vec3::new(c(0.0, false), c(0.0, false), c(1.0, false));
        let o = geom_core::Point3::new(c(0.3, k == 0), c(0.1, k == 1), c(7.0, false));
        let d = Vec3::new(c(1e-12, k == 2), c(0.0, k == 3), c(1.0, false)).normalize();
        let la = Line {
            origin: geom_core::Point3::origin(),
            dir: geom_core::UnitVec3::squared(z),
        };
        let lb = Line {
            origin: o,
            dir: geom_core::UnitVec3::squared(d),
        };
        let p = geom_core::Point3::new(c(0.1, false), c(0.0, false), c(0.5, k == 4));
        let dual = geom_brep::axes_apart(&la, &lb, p).deriv;
        let h = 1e-6;
        let mut x = [0.0; 5];
        x[k] = h;
        let up = eval(x);
        x[k] = -h;
        let quotient = (up - eval(x)) / (2.0 * h);
        assert!(
            (dual - quotient).abs() < 1e-5,
            "{k}: {dual} against {quotient}"
        );
    }
}

/// A rod over a plate against a difference quotient, over the lean, the
/// rod's place and the region's.
#[test]
fn a_rod_over_a_plate_has_its_derivative() {
    use geom_brep::{CarrierPose, ExtentBall, FaceSense, OutwardNormal, Posed, carrier_pose};
    let band = Band::linear(Tol::witness()).unwrap();
    fn h<T: geom_core::Decide>(x: [T; 3], band: Band) -> T {
        let c = T::from_f64;
        let p = |x, y, z| geom_core::Point3::new(x, y, z);
        let z = Vec3::new(c(0.0), c(0.0), c(1.0));
        let plate = Posed::Plane {
            origin: p(c(0.0), c(0.0), c(0.0)),
            outward: OutwardNormal::from_chart(z, FaceSense::ALONG),
        };
        let dir = Vec3::new(c(1.0), c(0.0), x[0]).normalize();
        let rod = Posed::Cylinder {
            axis: geom::Line {
                origin: p(c(40.0), c(0.0), c(0.3) + x[1]),
                dir: geom_core::UnitVec3::squared(dir),
            },
            radius: c(0.1),
            convex: true,
        };
        let region = ExtentBall::fixture(p(c(0.5) + x[2], c(0.0), c(0.1)), c(1.0));
        match carrier_pose(&plate, &rod, region, band) {
            Ok(CarrierPose::PlaneRound(r)) => r.h,
            other => panic!("{other:?}"),
        }
    }
    for k in 0..3 {
        let dual = h(
            [0, 1, 2].map(|i| Dual::new(0.0, if i == k { 1.0 } else { 0.0 })),
            band,
        );
        let step = 0.1 * band.zero();
        let at = |s: f64| h([0, 1, 2].map(|i| if i == k { s } else { 0.0 }), band);
        let quotient = (at(step) - at(-step)) / (2.0 * step);
        assert!((dual.deriv - quotient).abs() < 1e-3);
    }
}
