//! **A thin cap keeps its volume's digits** — the precision row for the
//! sphere face's reading at its anchor
//! (`props::curved::sphere_face`, `[geom-brep.face-anchored.shape]`).
//!
//! A cap of height `h` off a ball of radius `R` is `h/R` of the ball's
//! size, and its volume `h` times its disc's area. Read against the
//! ball's centre, the cap's flux is `R·Area` less the centre's distance
//! times its vector area, two terms `R/h` of the volume; read at the cap,
//! neither is formed, and the volume keeps the digits that the area does.
//! The ball's chart pole is on the slab's normal, so the cap's rim is a
//! latitude with the pole inside the face, or across it, so the rim is
//! tilted a right angle against the chart. A cap in a general pose is
//! read against 50-digit references in
//! `geom-brep/tests/a_sphere_face_reads_no_datum_at_a_lever.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Tol, Vec3};
use sweep::test_support::{ball_poled, brick, finished};

/// The cap of the ball of radius `r` about the origin, poled along
/// `pole`, above `z = r − h`, held to `πh²(3r − h)/3` and to its two faces'
/// areas.
fn holds(r: f64, pole: Vec3<f64>, h: f64) {
    let tol = Tol::witness();
    let pi = core::f64::consts::PI;
    let ball = finished(
        "the ball",
        ball_poled(r, Vec3::new(0.0, 0.0, 0.0), pole, tol),
        tol,
    );
    let slab = finished(
        "the slab",
        brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (r - h, r + 2.0), tol),
        tol,
    );
    let body = topo::intersect(&slab, &ball, tol)
        .expect("the slab meets the ball")
        .body()
        .expect("a body")
        .body
        .clone();
    let props =
        topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    // The height the slab's stored level leaves, exactly.
    let h = r - (r - h);
    let volume = pi * h * h * (3.0 * r - h) / 3.0;
    let area = 2.0 * pi * r * h + pi * (2.0 * r * h - h * h);
    let (dv, da) = (
        (props.enclosure.volume - volume) / volume,
        (props.enclosure.surface_area - area) / area,
    );
    assert!(
        da.abs() < 4.0 * f64::EPSILON,
        "R = {r}, poled {pole:?}, h = {h:e}: area off by {da:e}"
    );
    assert!(
        dv.abs() < 8.0 * f64::EPSILON,
        "R = {r}, poled {pole:?}, h = {h:e}: volume off by {dv:e}"
    );
}

/// Each height whose cap the boolean cuts at this ε, which is what the
/// row reads, not the cut. Two are left out: a cut within a thousand ε of
/// the ball's top, a near-tangency; and a rim about the chart's own pole
/// whose level there rounds past ε, `u·R²/ρ` for a rim of radius `ρ`,
/// which the cut refuses at its pcurve
/// (`work/pcert/a-latitude-near-the-pole-of-a-large-sphere-escalates-its-map-residual-at-1e-12.md`).
fn each_height(r: f64, pole: Vec3<f64>, heights: &[f64]) {
    let eps = Tol::witness().eps();
    for &h in heights {
        let rim = (h * (2.0 * r - h)).sqrt();
        let about_pole = pole.z == 1.0;
        if h >= 1e3 * eps && !(about_pole && f64::EPSILON * r * r / rim > eps) {
            holds(r, pole, h);
        }
    }
}

#[test]
fn a_thin_cap_off_a_unit_ball_measures_to_its_closed_form() {
    let z = Vec3::new(0.0, 0.0, 1.0);
    each_height(1.0, z, &[1e-4, 5e-5, 2e-5, 1e-5]);
}

#[test]
fn a_thin_cap_off_a_large_ball_measures_to_its_closed_form() {
    let (z, x) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    each_height(50.0, z, &[1e-5]);
    each_height(50.0, x, &[1e-2, 1e-5]);
}
