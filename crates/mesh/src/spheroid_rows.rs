//! **Spheroid faces, meshed**: bodies of a sphere's stretched along their
//! axis (`topo::test_support::stretched_along`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom::Surface;
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::Body;

use crate::cert::tests::farthest_inside_a_spheroid;
use crate::spheroid_distance::distance_to_a_spheroid;

/// The unit ball about the origin, its poles on `y`, turned by `turn`.
fn ball(turn: Revolution<f64>) -> Body<f64> {
    let half_disc = vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)];
    revolved_about_y(half_disc, turn, Tol::witness())
}

/// What the planes across `y` at latitudes `lo` and `hi` leave of
/// [`ball`]; a latitude at a pole cuts nothing.
pub(crate) fn zone((lo, hi): (f64, f64), turn: Revolution<f64>) -> Body<f64> {
    let tol = Tol::witness();
    let height = |v: f64| {
        if v.abs() < FRAC_PI_2 {
            v.sin()
        } else {
            5.0 * v.signum()
        }
    };
    let wide = (-5.0, 5.0);
    let slab = sweep::test_support::brick::<f64>(wide, (height(lo), height(hi)), wide, tol);
    let finished = |what, body| topo::test_support::finished(what, body, tol);
    let cut = topo::boolean_op_with(
        topo::BooleanOp::Intersect,
        &finished("the ball", ball(turn)),
        &finished("the slab", slab),
        topo::SweepStrategy::Realized,
        tol,
    );
    (*cut.unwrap().body().unwrap().body).clone()
}

/// `body`, of the unit sphere's about the origin, with its polar radius
/// `ratio`.
pub(crate) fn stretched(body: &Body<f64>, ratio: f64) -> Body<f64> {
    let axis = (Point3::origin(), Vec3::unit_y());
    topo::test_support::stretched_along(body, axis, ratio, Tol::witness())
}

/// How far `tri` stands off the spheroid of radii 1 and `ratio` on `z`:
/// the most of 28 points across it, or, where that is within a tenth of
/// `worst` or past it, the farthest there is.
fn off_a_spheroid(ratio: f64, [p, q, r]: [Point3<f64>; 3], worst: f64) -> f64 {
    let sampled = (0..=6)
        .flat_map(|i| (0..=6 - i).map(move |j| (f64::from(i) / 6.0, f64::from(j) / 6.0)))
        .map(|(s, t)| distance_to_a_spheroid(1.0, ratio, p + (q - p) * s + (r - p) * t))
        .fold(0.0, f64::max);
    if sampled < 0.9 * worst {
        return sampled;
    }
    farthest_inside_a_spheroid(1.0, ratio, [p, q, r])
}

/// `body` stretched and meshed at δ: watertight, and every triangle of a
/// spheroid face within δ of it by a distance found by search. The mesh,
/// and how many triangles its spheroid faces take.
fn meshed(at: &str, body: &Body<f64>, ratio: f64, delta: f64) -> (crate::Mesh, usize) {
    let body = stretched(body, ratio);
    let (mesh, _) = crate::tessellate::tessellate_impl(&body, delta, Tol::witness(), None)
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
    (mesh, triangles)
}

/// **A spheroid's bodies mesh** ([`meshed`]), prolate and oblate to 10:1
/// and round: the ball, whose volume is under the closed form by at most δ
/// over its area, two wedges of it, and a zone that ends at the equator.
#[test]
fn a_spheroids_bodies_mesh_within_delta() {
    for (name, body) in [
        ("ball", ball(Revolution::Full)),
        ("wedge of 1 rad", ball(Revolution::Partial(1.0))),
        ("wedge of 4 rad", ball(Revolution::Partial(4.0))),
        ("zone", zone((-0.6, 0.0), Revolution::Full)),
    ] {
        for ratio in [1.0, 2.0, 0.5, 10.0, 0.1] {
            let delta = 3e-2 * f64::min(ratio, 1.0);
            let at = format!("{name}, ratio {ratio}, δ {delta}");
            let (mesh, _) = meshed(&at, &body, ratio, delta);
            if name == "ball" {
                let (whole, area) = (4.0 / 3.0 * PI * ratio, 4.0 * PI * ratio.max(1.0));
                let short = whole - crate::validate::signed_volume(&mesh);
                assert!(short > 0.0 && short <= delta * area, "{at}: {short} short");
            }
        }
    }
}

/// **A face that keeps clear of the equator is sized by its own two
/// latitudes** ([`meshed`]): caps and zones on either side, long and flat,
/// each with the triangles that its spheroid face takes. Reading the
/// heights over the equatorial radius, or running every face on to the
/// pole, or triangulating in the sphere's metric changes the counts.
#[test]
fn a_face_clear_of_the_equator_is_sized_by_its_own_latitudes() {
    let full = Revolution::Full;
    let mut got = Vec::new();
    let mut take = |name, body: &Body<f64>, ratio, part| {
        let at = format!("{name}, ratio {ratio}, δ {part} of the lesser radius");
        let (_, n) = meshed(&at, body, ratio, part * f64::min(ratio, 1.0));
        got.push((name, ratio, part, n));
    };
    for (name, body) in [
        ("cap", zone((0.7, FRAC_PI_2), full)),
        ("south cap", zone((-FRAC_PI_2, -1.2), full)),
        ("zone", zone((0.5, 1.1), full)),
        ("south zone", zone((-1.3, -0.7), Revolution::Partial(2.0))),
        ("thin zone", zone((-1.189, -1.169), full)),
    ] {
        for ratio in [10.0, 0.1] {
            for part in [0.1, 0.01] {
                take(name, &body, ratio, part);
            }
        }
    }
    // The sphere's metric takes 516, for a correction it makes.
    let wide = zone((0.1, 1.5), Revolution::Partial(2.0));
    take("wide zone", &wide, 0.1, 0.03);
    let want = [
        ("cap", 10.0, 0.1, 110),
        ("cap", 10.0, 0.01, 575),
        ("cap", 0.1, 0.1, 118),
        ("cap", 0.1, 0.01, 866),
        ("south cap", 10.0, 0.1, 48),
        ("south cap", 10.0, 0.01, 218),
        ("south cap", 0.1, 0.1, 40),
        ("south cap", 0.1, 0.01, 209),
        ("zone", 10.0, 0.1, 76),
        ("zone", 10.0, 0.01, 336),
        ("zone", 0.1, 0.1, 124),
        ("zone", 0.1, 0.01, 786),
        ("south zone", 10.0, 0.1, 52),
        ("south zone", 10.0, 0.01, 206),
        ("south zone", 0.1, 0.1, 68),
        ("south zone", 0.1, 0.01, 288),
        ("thin zone", 10.0, 0.1, 16),
        ("thin zone", 10.0, 0.01, 44),
        ("thin zone", 0.1, 0.1, 28),
        ("thin zone", 0.1, 0.01, 92),
        ("wide zone", 0.1, 0.03, 512),
    ];
    assert_eq!(got, want);
}
