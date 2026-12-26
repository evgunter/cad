//! **The frame witness, exercised from outside geom-core** — the
//! aiming door against the arithmetic it replaced, a tube built
//! the way a user builds one, the sketch-plane door's repair of a
//! skewed pair.
//!
//! These rows came out of a review of the type and were kept as
//! ordinary suite rows, trimmed to what nothing else asserts:
//! `geom-core`'s own module tests pin the mints' columns and refusals,
//! so what is here is the layers above them.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::linalg::frame::point_at;
use geom_core::{Affine3, Band, Mat3, Point3, RigidMotion, Tol, Vec3};
use profile::SketchPlane;
use sweep::{TubeWindow, tube_along_arc, tube_along_arc_hollow};
use topo::Surface;

const SITE: geom_core::test_support::StandIn = geom_core::test_support::StandIn::Reading;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn bits3(v: Vec3<f64>) -> [u64; 3] {
    v.to_array().map(f64::to_bits)
}

fn bits12(a: &Affine3<f64>) -> [u64; 12] {
    a.components().map(f64::to_bits)
}

// ---------------------------------------------------------------
// The aiming door against the arithmetic it replaced
// ---------------------------------------------------------------

/// The aiming frame's arithmetic, spelled out: `x₀ = perp / |perp|`
/// (`perp = reference × aim`), then its part square to the aim,
/// `x = (aim × (x₀ × aim)) / |…|`, then `y = aim × x`, columns
/// `(x, y, aim)`, translation `origin − O`. The retired recipe stopped at
/// `x₀`, whose cross with the aim stands off square by its rounding over
/// the roll's sine (`geom_core`'s mint invariant, the keep). Where the
/// keep does not keep the three columns, `y` is normalized.
fn recipe(origin: Point3<f64>, aim: Vec3<f64>, reference: Vec3<f64>) -> Affine3<f64> {
    let unit = aim / aim.norm();
    let perp = reference.cross(unit);
    let x0 = perp / perp.norm();
    let x = unit.cross(x0.cross(unit)) + Vec3::zero();
    let x = x / x.norm();
    let y = unit.cross(x);
    let t = origin - Point3::origin();
    let raw = Affine3::from_parts(Mat3::from_cols(x, y, unit), t);
    // The keep's own test, read through the door: kept as given, or not.
    match RigidMotion::check_rigid(&raw) {
        Ok(m) if bits12(&m.to_affine()) == bits12(&raw) => raw,
        _ => Affine3::from_parts(Mat3::from_cols(x, y / y.norm(), unit), t),
    }
}

/// **The aiming door returns its recipe bit for bit.** It is
/// `RigidMotion::from_aim` plus `to_affine`, and the twelve stored
/// components are the recipe's above. Asserted from OUTSIDE
/// `geom-core`, over a sweep of eyes, targets and references, so it is
/// the public door's bits and not an internal one's.
#[test]
fn point_at_is_its_recipe_bit_for_bit() {
    for k in 0..200 {
        let t = f64::from(k) * 0.37 + 0.11;
        let eye = Point3::new(t.sin() * 3.0, -t, t * t * 0.01);
        let target = Point3::new(t.cos(), t.sin() * 2.0, 1.0 + 0.5 * t.cos());
        let reference = Vec3::new(0.3 * t.cos(), 1.0, 0.2 * t.sin());
        let got = point_at(eye, target, reference, Tol::witness()).unwrap();
        let want = recipe(eye, target - eye, reference);
        assert_eq!(bits12(&got.to_affine()), bits12(&want), "point_at at k={k}");
    }
}

// ---------------------------------------------------------------
// The tube door, as a user writes it
// ---------------------------------------------------------------

/// **A tube and a hollow tube from a frame a user minted**, with the
/// stored torus axis and reference radial the frame's `w` and `u`
/// VERBATIM — the door's "it stores what it was given" posture, read
/// off the built body rather than off the door's prose.
///
/// The reference here is neither unit nor perpendicular. The retired
/// door refused both of those (`NonUnitURef`, `FrameNotOrthogonal`);
/// the mint projects and normalizes instead, and the frame that comes
/// out is the exact `(x̂, ŷ)` pair the geometry deserves.
#[test]
fn a_tube_from_a_minted_frame_stores_the_frames_axes_verbatim() {
    let frame = RigidMotion::from_axis_and_reference(
        Point3::origin(),
        Vec3::new(0.0, 2.0, 0.0),
        Vec3::new(3.0, 1.0, 0.0),
        SITE,
        band(),
    )
    .unwrap();
    assert_eq!(bits3(frame.w().get()), bits3(Vec3::unit_y()));
    assert_eq!(bits3(frame.u().get()), bits3(Vec3::unit_x()));
    let solid = tube_along_arc::<f64>(frame, 2.0, TubeWindow::Full, 0.5, Tol::witness())
        .expect("the solid ring builds");
    let hollow = tube_along_arc_hollow::<f64>(
        frame,
        2.0,
        TubeWindow::Arc { t0: 0.25, t1: 1.75 },
        0.5,
        0.125,
        Tol::witness(),
    )
    .expect("the hollow elbow builds");
    for (what, body) in [("solid", &solid.body), ("hollow", &hollow.body)] {
        let mut tori = 0;
        for (fk, _) in body.faces() {
            if let Ok(Surface::Torus {
                frame: carrier_frame,
                ..
            }) = body.face_surface(fk)
            {
                let (a, u_ref) = (carrier_frame.axis(), carrier_frame.u_ref());
                tori += 1;
                assert_eq!(
                    bits3(a),
                    bits3(frame.w().get()),
                    "{what}: the torus axis is w"
                );
                // `u_ref` for the full ring is the frame's `u`
                // verbatim; a window rotates it by `t0` first.
                if what == "solid" {
                    assert_eq!(bits3(u_ref), bits3(frame.u().get()), "{what}: u_ref is u");
                }
            }
        }
        assert!(tori > 0, "{what}: no torus face found");
    }
    let vol = topo::test_support::pinned_volume(
        "the measured body",
        &topo::test_support::finished(
            "the measured body",
            topo::Body::clone(&solid.body),
            Tol::witness(),
        ),
        Tol::witness(),
    )
    .volume;
    let pappus = 2.0 * core::f64::consts::PI.powi(2) * 2.0 * 0.25;
    assert!(((vol - pappus) / pappus).abs() < 1e-12, "{vol} vs {pappus}");
}

// ---------------------------------------------------------------
// Sketch planes: exact, and skewed
// ---------------------------------------------------------------

/// **A skewed pair does NOT refuse at the plane door — it is
/// orthonormalized**, so the plane a user gets back is not the pair
/// they wrote. The guide and the Python docstring say so, and this is
/// where the behaviour is pinned: `u` normalized and kept, `v` yielding
/// its component along it, over a pair leaning 45°. An exact world
/// frame is the case where the two coincide.
///
/// (A pair spanning NO plane refuses; that refusal is pinned at the
/// mint in `geom-core` and is not restated here.)
#[test]
fn a_skewed_pair_is_repaired_at_the_sketch_plane_door() {
    let exact = SketchPlane::from_frame(RigidMotion::axes_zx(Point3::new(1.0, 2.0, 3.0)));
    assert_eq!(bits3(exact.normal().get()), bits3(Vec3::unit_y()));
    let skewed = RigidMotion::gram_schmidt(
        Point3::origin(),
        Vec3::new(2.0, 0.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
        SITE,
        band(),
    )
    .expect("a skewed pair spans a plane and builds");
    assert_eq!(bits3(skewed.u().get()), bits3(Vec3::unit_x()));
    assert_eq!(bits3(skewed.v().get()), bits3(Vec3::unit_y()));
    let plane = SketchPlane::from_frame(skewed);
    assert_eq!(bits3(plane.normal().get()), bits3(Vec3::unit_z()));
}
