//! **A rim's ball that does not exist is refused as that, never read.**
//!
//! A curved rim's rolling ball has its centre where the two supports'
//! `r`-offsets cross, and past some radius they do not. That radius is
//! decided under `sweep::blend::BlendDecision::BallRoom` when the link resolves, so no arm
//! takes the root of a negative number and no later predicate — the
//! clearance screen above all — is handed the poison such a root would
//! carry. These rows ladder each curved-rim family the arms cover
//! through and past its ball's room, finely around the boundary, and
//! at every rung read the refusal against the room's closed form: no
//! refusal carries a non-value margin, every rung without room refuses
//! `BallDoesNotFit` at the closed form's margin, and no rung with room
//! does.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Sign, Tol};
use sweep::Revolution;
use sweep::blend::{BlendError, BlendRefusal, fillet_edges};
use sweep::test_support::dome_rims::EQUATOR;
use sweep::test_support::lantern_rims::{NECK, SHOULDER};
use sweep::test_support::sphere_zone_rims::{SPHERE_HI, SPHERE_LO};
use sweep::test_support::{
    RevolvedBody, boss_rims, domed_cavity_rims, finished, hemisphere_on_flat_base_rims, keyed,
};
use topo::EdgeKey;

fn tol() -> Tol {
    Tol::witness()
}

/// **The lentil**: the solid between two unit spheres centred at
/// `(0, ∓0.6)`, bored on-axis at `0.6`, whose equator at radius `0.8`
/// is a CONVEX sphere×sphere rim — two circle traces in the meridian.
/// The offset circles `1 − r` about centres `1.2` apart cross while
/// `r < 0.4`. Its equator is the rim at vertex 1.
/// [`lentil`]'s profile vertex `(0.8, 0)`: the equator.
const LENTIL_EQUATOR: usize = 1;

fn lentil() -> RevolvedBody<f64> {
    let bulge = (0.96f64.acos() / 4.0).tan();
    keyed::revolved_about_y(
        vec![
            (Point2::new(0.6, -0.2), bulge),
            (Point2::new(0.8, 0.0), bulge),
            (Point2::new(0.6, 0.2), 0.0),
        ],
        Revolution::Full,
        tol(),
    )
}

/// The lantern shoulder's cone, `x + y = 1.4`, stands this far from the
/// belly's centre in the meridian.
const SHOULDER_CONE: f64 = 1.4 / core::f64::consts::SQRT_2;

/// The radii every family is laddered through, from one that clears
/// every fixture here to past the sphere's own radius, with the rungs
/// either side of `boundary` (the room's closed-form zero) added.
fn ladder_with(boundary: Option<f64>) -> Vec<f64> {
    let mut rs = vec![
        0.05, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2,
    ];
    if let Some(b) = boundary {
        rs.extend([b - 0.01, b - 0.001, b, b + 0.001, b + 0.01]);
    }
    rs.sort_by(f64::total_cmp);
    rs.dedup();
    rs
}

/// Where the room's closed form is this close to zero, the reading may
/// fall either side of the band, so the rung asserts only that it is
/// typed.
const NEAR: f64 = 1e-6;

/// The ladder on one rim against `room`, the closed form of
/// `sweep::blend::BlendDecision::BallRoom`'s margin at radius `r`:
///
/// - no refusal carries `MarginDiag(Invalid)`, read off its `Debug`
///   form wherever it is nested;
/// - where `room(r) < −NEAR` the rung refuses `BallDoesNotFit`, at
///   `room(r)`, decided Negative, naming the request;
/// - where `room(r) > NEAR` it does not refuse `BallDoesNotFit`.
///
/// Returns how many rungs had no room, so a family whose ladder must
/// cross its boundary can say so.
fn ladder<F>(
    what: &str,
    body: &F,
    rim: &[EdgeKey],
    boundary: Option<f64>,
    room: fn(f64) -> f64,
) -> usize
where
    F: topo::FinishedBody<Scalar = f64>,
{
    let mut no_room = 0;
    for r in ladder_with(boundary) {
        let out = fillet_edges(body, rim, r, tol());
        if let Err(BlendRefusal { error, .. }) = &out {
            assert!(
                !format!("{error:?}").contains("MarginDiag(Invalid)"),
                "{what} at r = {r}: a refusal carries a non-value margin: {error_at}\n  {error:?}",
                error_at = error.render(geom_brep::recourse::Reading::Build)
            );
        }
        let want = room(r);
        match &out {
            Err(BlendRefusal {
                error: BlendError::BallDoesNotFit { margin, radius, .. },
                ..
            }) => {
                assert!(
                    want <= NEAR,
                    "{what} at r = {r}: the room {want:e} is open, yet refused"
                );
                assert_eq!(
                    margin.predicate,
                    sweep::blend::BlendDecision::BallRoom.erased(),
                    "{what} at r = {r}"
                );
                assert_eq!(*radius, r, "{what}: the refusal names the request");
                let got = margin
                    .reading
                    .diagnostic_f64_for_error_text()
                    .value()
                    .expect("an f64 reading");
                assert!(
                    (got - want).abs() < 1e-12,
                    "{what} at r = {r}: the room is the closed form {want:e}, got {got:e}"
                );
                if want < -NEAR {
                    assert_eq!(margin.sign, Sign::Negative, "{what} at r = {r}");
                }
                no_room += 1;
            }
            other => assert!(
                want > -NEAR,
                "{what} at r = {r}: no room ({want:e}), yet {}",
                match other {
                    Ok(_) => "it built".to_owned(),
                    Err(e) => e.error.render(geom_brep::recourse::Reading::Build),
                }
            ),
        }
    }
    no_room
}

/// **Plane × sphere, the ball inside the sphere** (the dome and the
/// pole-touching hemisphere, on the plane through the sphere's centre):
/// the room is `R − 2r`, gone at `r = R/2` and still falling past
/// `r = R`, where the offset sphere's radius `R − r` turns negative.
#[test]
fn a_plane_sphere_rim_refuses_its_ball_past_half_the_sphere() {
    let d = keyed::dome(1.0, tol());
    let rim = d.one_edge_rim(0, EQUATOR);
    let d = finished("dome", d.body, tol());
    let n = ladder("dome equator", &d, &[rim], Some(0.5), |r| 1.0 - 2.0 * r);
    assert!(n >= 10, "dome equator: {n} rungs past the boundary");
    let h = keyed::hemisphere_on_flat_base(1.0, tol());
    let rim = h.rim(0, hemisphere_on_flat_base_rims::EQUATOR);
    let h = finished("hemisphere", h.body, tol());
    let n = ladder("hemisphere equator", &h, &rim, Some(0.5), |r| 1.0 - 2.0 * r);
    assert!(n >= 10, "hemisphere equator: {n} rungs past the boundary");
}

/// **Plane × sphere in the fold's fourth quadrant**, plane first — a
/// concave rim against a pocket, the ball in the void inside a sphere
/// of radius `0.5` and on the floor through its centre: room
/// `0.5 − 2r`, gone at `r = 0.25`.
#[test]
fn a_pockets_floor_rim_refuses_its_ball_past_half_the_pocket() {
    let c = keyed::domed_cavity(tol());
    let rim = c.rim(0, domed_cavity_rims::FLOOR);
    let c = finished("cavity", c.body, tol());
    let n = ladder("cavity floor", &c, &rim, Some(0.25), |r| 0.5 - 2.0 * r);
    assert!(n >= 10, "cavity floor: {n} rungs past the boundary");
}

/// **Plane × sphere off the centre, plane first**: the #935 zone, a
/// sphere `R = 2` about the origin cut at `y = 1`, the ball inside the
/// sphere. The room is `(2 − r) − |1 − r|`, gone at `r = 1.5`: a plane
/// off the centre holds more room than the hemisphere's on its far
/// side.
#[test]
fn an_off_centre_plane_sphere_rim_refuses_its_ball_where_its_cap_runs_out() {
    let z = keyed::sphere_zone(0.5, Revolution::Full, tol());
    let hi = z.one_edge_rim(0, SPHERE_HI);
    let z = finished("zone", z.body, tol());
    let n = ladder("zone top", &z, &[hi], Some(1.5), |r| {
        (2.0 - r) - (1.0 - r).abs()
    });
    assert!(n >= 3, "zone top: {n} rungs past the boundary");
}

/// **Plane × sphere off the centre, sphere first**: the same zone cut
/// at `y = −0.5`, whose room `(2 − r) − |r − 0.5|` is gone at
/// `r = 1.25`.
#[test]
fn the_zones_bottom_rim_refuses_its_ball_where_its_cap_runs_out() {
    let z = keyed::sphere_zone(0.5, Revolution::Full, tol());
    let lo = z.one_edge_rim(0, SPHERE_LO);
    let z = finished("zone", z.body, tol());
    let n = ladder("zone bottom", &z, &[lo], Some(1.25), |r| {
        (2.0 - r) - (r - 0.5).abs()
    });
    assert!(n >= 3, "zone bottom: {n} rungs past the boundary");
}

/// **Plane × sphere with the ball outside the sphere**, on the plane
/// through the sphere's centre: the offset sphere is `R + r`, so the
/// room is `R = 0.5` at every radius and never runs out. The boss's
/// dome rim is concave, the ball in the void above the flat top.
#[test]
fn a_ball_outside_a_boss_never_runs_out_of_room() {
    let b = keyed::boss(true, tol());
    let rim = b.rim(0, boss_rims::DOME);
    let b = finished("boss", b.body, tol());
    assert_eq!(ladder("boss dome rim", &b, &rim, None, |_| 0.5), 0);
}

/// The dimple's rim, the boss's mirror: convex, the ball in the
/// material around the pocket, outside the sphere, room `0.5`.
#[test]
fn a_ball_outside_a_dimple_never_runs_out_of_room() {
    let b = keyed::boss(false, tol());
    let rim = b.rim(0, boss_rims::DOME);
    let b = finished("dimple", b.body, tol());
    assert_eq!(ladder("dimple rim", &b, &rim, None, |_| 0.5), 0);
}

/// **Sphere × sphere, through the sheet reduction**: the lentil's
/// equator, two circle traces, whose offsets' secant margin is
/// `2(1 − r) − 1.2`, gone at `r = 0.4`.
#[test]
fn a_sphere_sphere_rim_refuses_its_ball_where_the_offset_circles_part() {
    let l = lentil();
    let rim = l.one_edge_rim(0, LENTIL_EQUATOR);
    let l = finished("lentil", l.body, tol());
    let n = ladder("lentil equator", &l, &[rim], Some(0.4), |r| 0.8 - 2.0 * r);
    assert!(n >= 10, "lentil equator: {n} rungs past the boundary");
}

/// **Plane × sphere on the lantern**: its neck, a rim on the plane
/// through the unit belly's centre, whose room `1 − 2r` is gone at
/// `r = 0.5`.
#[test]
fn a_lanterns_neck_refuses_its_ball_past_half_the_belly() {
    let lan = keyed::lantern(tol());
    let neck = lan.rim(0, NECK);
    let lan = finished("lantern", lan.body, tol());
    let n = ladder("lantern neck", &lan, &neck, Some(0.5), |r| 1.0 - 2.0 * r);
    assert!(n >= 10, "lantern neck: {n} rungs past the boundary");
}

/// **Sphere × cone, through the sheet reduction**: the lantern's
/// shoulder, a line and a circle — the unit belly about the origin and
/// the cone `x + y = 1.4` in the meridian, [`SHOULDER_CONE`] from the
/// centre — whose room `(1 − r) − |1.4/√2 − r|` is about `0.01` while
/// `r` is short of that distance and `1.98995 − 2r` past it, gone at
/// `r ≈ 0.994975`.
#[test]
fn a_lanterns_shoulder_refuses_its_ball_where_the_offset_traces_part() {
    let lan = keyed::lantern(tol());
    let shoulder = lan.rim(0, SHOULDER);
    let lan = finished("lantern", lan.body, tol());
    let n = ladder(
        "lantern shoulder",
        &lan,
        &shoulder,
        Some((1.0 + SHOULDER_CONE) / 2.0),
        |r| (1.0 - r) - (SHOULDER_CONE - r).abs(),
    );
    assert!(n >= 4, "lantern shoulder: {n} rungs past the boundary");
}
