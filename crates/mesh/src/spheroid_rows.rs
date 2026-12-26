//! **Spheroid faces, meshed**: bodies of a sphere's stretched along their
//! axis to 10:1 either way (`topo::test_support::stretched_along`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::Body;

use crate::cert::tests::{farthest_inside_a_spheroid, inside_a_spheroid};

/// The unit sphere's bodies on `y`: the ball, two wedges of it, and the
/// zone from latitude −0.6 to the equator on its two caps.
fn bodies() -> Vec<(&'static str, Body<f64>)> {
    let tol = Tol::witness();
    let half_disc = || vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)];
    let (sin, cos) = 0.6f64.sin_cos();
    let zone = vec![
        (Point2::new(0.0, -sin), 0.0),
        (Point2::new(cos, -sin), (0.6f64 / 4.0).tan()),
        (Point2::new(1.0, 0.0), 0.0),
        (Point2::new(0.0, 0.0), 0.0),
    ];
    let turned = |profile, turn| revolved_about_y(profile, turn, tol);
    vec![
        ("ball", turned(half_disc(), Revolution::Full)),
        (
            "wedge of 1 rad",
            turned(half_disc(), Revolution::Partial(1.0)),
        ),
        (
            "wedge of 4 rad",
            turned(half_disc(), Revolution::Partial(4.0)),
        ),
        ("zone", turned(zone, Revolution::Full)),
    ]
}

/// How far `tri` stands off the spheroid of radii 1 and `ratio` on `z`:
/// the most of 28 points across it, or, where that is within a tenth of
/// `worst` or past it, the farthest there is.
fn off_a_spheroid(ratio: f64, [p, q, r]: [Point3<f64>; 3], worst: f64) -> f64 {
    let sampled = (0..=6)
        .flat_map(|i| (0..=6 - i).map(move |j| (f64::from(i) / 6.0, f64::from(j) / 6.0)))
        .map(|(s, t)| inside_a_spheroid(1.0, ratio, p + (q - p) * s + (r - p) * t))
        .fold(0.0, f64::max);
    if sampled < 0.9 * worst {
        return sampled;
    }
    farthest_inside_a_spheroid(1.0, ratio, [p, q, r])
}

/// **A spheroid's bodies mesh**, prolate and oblate to 10:1 and round:
/// watertight, every triangle of a spheroid face within δ of it by a
/// distance found by search, and the ball's volume under the closed form by
/// at most δ over its area.
#[test]
fn a_spheroids_bodies_mesh_within_delta() {
    let tol = Tol::witness();
    for (name, body) in bodies() {
        for ratio in [1.0, 2.0, 0.5, 10.0, 0.1] {
            let axis = (Point3::origin(), Vec3::unit_y());
            let body = topo::test_support::stretched_along(&body, axis, ratio, tol);
            for part in [3e-2, 1e-2] {
                let delta = part * f64::min(ratio, 1.0);
                let at = format!("{name}, ratio {ratio}, δ {delta}");
                let (mesh, _) = crate::tessellate::tessellate_impl(&body, delta, tol, None)
                    .unwrap_or_else(|e| panic!("{at}: {e}"));
                assert_eq!(crate::validate::check_mesh(&mesh), Ok(()), "{at}");
                let mut worst = 0.0f64;
                let mut triangles = 0_usize;
                for patch in &mesh.patches {
                    if !matches!(body.face_surface(patch.face), Ok(Surface::Spheroid { .. })) {
                        continue;
                    }
                    for t in &patch.triangles {
                        let tri = t.map(|i| {
                            let p = mesh.positions[i as usize];
                            Point3::new(p.x, -p.z, p.y)
                        });
                        worst = worst.max(off_a_spheroid(ratio, tri, worst));
                        triangles += 1;
                    }
                }
                assert!(triangles > 0, "{at}: no spheroid face");
                assert!(worst <= delta * (1.0 + 1e-9), "{at}: {worst}");
                if name == "ball" {
                    let pi = core::f64::consts::PI;
                    let (whole, area) = (4.0 / 3.0 * pi * ratio, 4.0 * pi * ratio.max(1.0));
                    let short = whole - crate::validate::signed_volume(&mesh);
                    assert!(short > 0.0 && short <= delta * area, "{at}: {short} short");
                }
            }
        }
    }
}
