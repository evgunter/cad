//! **A body read from STEP offsets and shells as the body it was written
//! from.** An import states the sketch record of a seam from the seam
//! alone, on a horizontal plane at its start, so the plane may hold the
//! vector of a straight one and need not hold the axis of a turned one. An
//! offset draws each record again without asking how its plane lies.
//!
//! Each volume is a closed form or an integral over a disc.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use sweep::Revolution;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

/// `body` turned `by` about `axis` through the origin.
fn turned(body: &Body<f64>, axis: Vec3<f64>, by: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis, by);
    let turn = geom_core::test_support::rigid(&turn, tol);
    finished("turned", topo::transform_rigid(body, &turn).unwrap(), tol)
}

/// `body` written to STEP and read back.
fn read_back(body: &AtRestBody<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol).unwrap();
    match step_import::import_step(&text, &crate::common::own_import_options(), tol) {
        Ok(step_import::StepImport::Solid { body, .. }) => body,
        other => panic!("one solid reads back, got {other:?}"),
    }
}

/// A rod of radius `r` about `z` over `[z0, z1]`.
fn rod(r: f64, (z0, z1): (f64, f64)) -> Body<f64> {
    let circle = [-r, r].map(|x| (Point2::new(x, 0.0), 1.0));
    prism_at(circle.to_vec(), z0, z1 - z0, Tol::witness())
}

/// A tube of radius 5 mm bent about `y` at 20 mm.
fn bend(turn: Revolution<f64>) -> Body<f64> {
    let circle = [0.015, 0.025].map(|x| (Point2::new(x, 0.0), 1.0));
    revolved_about_y(circle.to_vec(), turn, Tol::witness())
}

fn flat_faces(body: &Body<f64>) -> Vec<FaceKey> {
    let flat = |f: &FaceKey| matches!(body.face_surface(*f), Ok(geom::Surface::Plane { .. }));
    body.faces().map(|(f, _)| f).filter(flat).collect()
}

/// `body` is valid at rest, meshes, and has volume `want` within a relative
/// 1e-9 beside the reading's width and `skin`, an area its walls stand
/// within ε over.
fn holds(label: &str, body: &AtRestBody<f64>, want: f64, skin: f64) {
    let tol = Tol::witness();
    assert_eq!(topo::validate_geometric(body, tol), Ok(()), "{label}");
    let question = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(body, tol, question)
        .unwrap()
        .enclosure;
    let slack = read.volume_pad + 1e-9 * want + skin * tol.eps();
    assert!(
        (read.volume - want).abs() <= slack,
        "{label}: volume {}, want {want} within {slack}",
        read.volume
    );
    let mesh = mesh::tessellate(body, 1e-4, tol).map(|_| ());
    assert!(mesh.is_ok(), "{label}: it meshes: {mesh:?}");
}

/// Each flat end of `body` moved out by `d` and in by it, each on its own:
/// `want(by)` is the volume after a move by `by`.
fn ends_move(label: &str, body: &AtRestBody<f64>, d: f64, want: impl Fn(f64) -> f64) {
    let tol = Tol::witness();
    let ends = flat_faces(body);
    assert_eq!(ends.len(), 2, "{label}");
    for end in ends {
        for by in [d, -d] {
            let mut moved = body.clone().into_body();
            topo::replace_face_offset(&mut moved, end, by, tol, WorkAllowance::ONE)
                .unwrap_or_else(|e| panic!("{label}: its end moves by {by}, got {e:?}"));
            let moved = finished("the moved body", moved, tol);
            holds(&format!("{label}, by {by}"), &moved, want(by), 6e-3);
        }
    }
}

/// **A rod's end moves along it, however the rod lies**: along the plane
/// its imported seams are stated on, and askew to it.
#[test]
fn an_imported_rods_end_moves() {
    let (r, long) = (0.0025, 0.030);
    let upright = rod(r, (0.0, long));
    for (label, by) in [("lying down", FRAC_PI_2), ("askew", 0.9)] {
        let body = read_back(&turned(&upright, Vec3::unit_y(), by));
        ends_move(label, &body, 0.002, |by| PI * r * r * (long + by));
    }
}

/// The volume of the bent tube between the half plane its end stands on and
/// the plane a distance `d` inside it: over each chord of the tube's disc,
/// a strip of the ring.
fn slab(d: f64) -> f64 {
    let (n, a, spine) = (400u32, 0.005, 0.020);
    let at = |k: u32| (f64::from(k) + 0.5) / f64::from(n);
    let mut sum = 0.0;
    for i in 0..n {
        let half = a * (PI * (at(i) - 0.5)).cos();
        // The strip's length at depth `x`, by Simpson over `[0, d]`.
        let long = |x: f64| {
            ((spine + half).powi(2) - x * x).sqrt() - ((spine - half).powi(2) - x * x).sqrt()
        };
        sum += (long(0.0) + 4.0 * long(0.5 * d) + long(d)) * d / 6.0 * half * PI / f64::from(n);
    }
    sum
}

/// **An elbow's end moves, its wall's seams turned points on a plane that
/// does not hold their axis**: the elbow stands askew, and with its axis
/// upright, which is square to that plane.
#[test]
fn an_imported_elbows_end_moves() {
    let elbow = bend(Revolution::Partial(FRAC_PI_2));
    let whole = 2.0 * PI * PI * 0.020 * 0.005f64.powi(2);
    let askew = (Vec3::new(0.3, 0.5, -0.8), 0.9);
    for (label, (axis, by)) in [
        ("askew", askew),
        ("its axis upright", (Vec3::unit_x(), FRAC_PI_2)),
    ] {
        let body = read_back(&turned(&elbow, axis, by));
        ends_move(label, &body, 0.0003, |by| {
            whole / 4.0 + by.signum() * slab(by.abs())
        });
    }
}

/// **A whole ring read in a general position shells.**
#[test]
fn an_imported_ring_shells() {
    let ring = turned(&bend(Revolution::Full), Vec3::new(0.3, 0.5, -0.8), 0.9);
    let (t, tol) = (0.001, Tol::witness());
    let out = topo::shell(&read_back(&ring), t, tol, WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("the ring shells, got {e:?}"))
        .body;
    let of = |a: f64| 2.0 * PI * PI * 0.020 * a * a;
    holds("a ring", &out, of(0.005) - of(0.005 - t), 8e-3);
}

/// **An imported pipe tee shells**: a run of radius 10 mm and a branch of
/// 6 mm, lying down, from its axis.
#[test]
fn an_imported_pipe_tee_shells() {
    let (t, tol) = (0.001, Tol::witness());
    let run = finished("the run", rod(0.010, (-0.030, 0.030)), tol);
    let branch = turned(&rod(0.006, (0.0, 0.030)), Vec3::unit_y(), FRAC_PI_2);
    let Ok(BooleanResult::Body(tee)) = topo::union(&run, &branch, tol) else {
        panic!("the tee builds")
    };
    let out = topo::shell(&read_back(&tee.body), t, tol, WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("the tee shells, got {e:?}"))
        .body;
    // The tee inset by `t`: the two rods less what they share, over the
    // thin rod's disc its chords along the run times their depth.
    let of = |t: f64| {
        let (a, b, n) = (0.010 - t, 0.006 - t, 256u32);
        let shared: f64 = (0..n)
            .map(|k| {
                let (sin, cos) = (2.0 * PI * f64::from(k) / f64::from(n)).sin_cos();
                (b * cos).powi(2) * (a * a - (b * sin).powi(2)).sqrt()
            })
            .sum::<f64>()
            * 2.0
            * PI
            / f64::from(n);
        PI * a * a * (0.060 - 2.0 * t) + PI * b * b * (0.030 - t) - shared
    };
    holds("a tee", &out, of(0.0) - of(t), 1.2e-2);
}
