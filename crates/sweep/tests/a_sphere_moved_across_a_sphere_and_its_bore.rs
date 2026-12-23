//! **A sphere face moved across a sphere neighbour and a coaxial bore
//! derives both moved edges in closed form.**
//!
//! The bored lens of revolution about `y`: the sphere `A` of radius 1
//! about `(0, ½, 0)` below the plane `y = 0`, the sphere `B` of radius 1
//! about `(0, −½, 0)` above it, meeting in the rim circle of radius `√¾`,
//! and a bore of radius `0.2` along the axis. Moving `A` to radius `r`
//! leaves `B` and the bore where they were, so the moved edges are the
//! two spheres' radical circle, on the plane `y = (1 − r²)/2` with radius
//! `√(1 − (y + ½)²)`, and the coaxial circle of radius `0.2` the bore
//! cuts on `A`, at `y = ½ − √(r² − 0.04)`.
//!
//! The offset reads both sections off the section value: the sphere
//! pair's closed-form circle and the coaxial cylinder × sphere pose's.
//! Red where the offset's lane refuses either pair, or where the circle
//! it carries is not the section's.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_core::{Point2, Tol};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::{Body, FaceKey};

const BORE: f64 = 0.2;

/// The bored lens, its meridian `A`'s arc up to the rim, `B`'s arc down
/// to the bore, and the bore's segment.
fn lens() -> Body<f64> {
    let foot = (1.0 - BORE * BORE).sqrt();
    let rim = 0.75_f64.sqrt();
    // Each arc's included angle about its centre, as a bulge `tan(θ/4)`.
    let turn = (-0.5_f64).atan2(rim) - (-foot).atan2(BORE);
    let bulge = (turn / 4.0).tan();
    revolved_about_y(
        vec![
            (Point2::new(BORE, 0.5 - foot), bulge),
            (Point2::new(rim, 0.0), bulge),
            (Point2::new(BORE, foot - 0.5), 0.0),
        ],
        Revolution::Full,
        Tol::witness(),
    )
}

fn sphere_a(body: &Body<f64>) -> FaceKey {
    body.faces()
        .find(|(fk, _)| {
            body.face_surface(*fk)
                .is_ok_and(|s| matches!(s, Surface::Sphere { frame, .. } if frame.origin().y > 0.0))
        })
        .map(|(k, _)| k)
        .expect("the lens has sphere A's face")
}

/// The circles the body's edges are carried on, as `(height, radius)`.
fn circles(body: &Body<f64>) -> Vec<(f64, f64)> {
    body.edges()
        .filter_map(|(e, _)| {
            let curve = body.get_edge(e).unwrap().curve;
            match body.get_curve_geom(curve).unwrap().certified()?.carrier() {
                Curve3::Circle(c) => Some((c.frame().origin().y, c.radius())),
                _ => None,
            }
        })
        .collect()
}

#[test]
fn a_sphere_moved_across_a_sphere_and_its_bore_derives_both_edges() {
    let tol = Tol::witness();
    for d in [0.05, -0.05] {
        let mut body = lens();
        let face = sphere_a(&body);
        topo::replace_face_offset(&mut body, face, d, tol, geom_core::WorkAllowance::ONE)
            .unwrap_or_else(|e| {
                panic!(
                    "d = {d}: the move derives both edges, got {}",
                    e.render(geom_brep::recourse::Reading::Build)
                )
            });
        topo::validate_closed(&body).unwrap_or_else(|e| panic!("d = {d}: tier 2, got {e:?}"));
        let Ok(&Surface::Sphere { radius, .. }) = body.face_surface(sphere_a(&body)) else {
            panic!("d = {d}: A is still a sphere")
        };
        let r = radius.get();
        assert!((r - 1.0).abs() > 0.04, "d = {d}: A moved, radius {r}");
        let y = (1.0 - r * r) / 2.0;
        let radical = (y, (1.0 - (y + 0.5).powi(2)).sqrt());
        let bored = (0.5 - (r * r - BORE * BORE).sqrt(), BORE);
        let got = circles(&body);
        for (what, (wy, wr)) in [
            ("the radical circle", radical),
            ("the bore's circle", bored),
        ] {
            assert!(
                got.iter()
                    .any(|&(gy, gr)| (gy - wy).abs() < 1e-12 && (gr - wr).abs() < 1e-12),
                "d = {d}: {what} at y = {wy}, radius {wr}, among {got:?}"
            );
        }
    }
}
