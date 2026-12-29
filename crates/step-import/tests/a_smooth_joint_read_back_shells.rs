//! **A turned body whose outline runs smoothly from piece to piece shells
//! when it is read back from STEP** as the one it was written from does.
//! `sweep`'s `shell_smooth_joints` checks that one against its closed form.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::FRAC_PI_2;
use geom_core::{Point2, Tol, Vec2, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use step_export::{StepOptions, step_string};
use step_import::{StepImport, import_step};
use sweep::{Revolution, RevolveAxis};
use topo::AtRestBody;

use crate::common;

/// A level floor, arcs of these radii and turns, each tangent to what is
/// before it, an upright side and a level top, turned about the axis.
fn turned(arcs: &[(f64, f64)], tol: Tol) -> AtRestBody<f64> {
    let (mut x, mut y, mut heading) = (1.2_f64, 0.0_f64, 0.0_f64);
    let mut chain = vec![(Point2::new(0.0, 0.0), 0.0)];
    for &(r, turn) in arcs {
        chain.push((Point2::new(x, y), (turn / 4.0).tan()));
        let r = r * turn.signum();
        x += r * ((heading + turn).sin() - heading.sin());
        y += r * (heading.cos() - (heading + turn).cos());
        heading += turn;
    }
    let top = y + 0.4;
    chain.extend([
        (Point2::new(x, y), 0.0),
        (Point2::new(x, top), 0.0),
        (Point2::new(0.0, top), 0.0),
    ]);
    let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(chain)])
        .validate(tol)
        .expect("the outline validates");
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let body = sweep::revolve(&profile, axis, Revolution::Full, tol).expect("the outline turns");
    sweep::test_support::finished("the turned body", body.body.into_body(), tol)
}

/// The volume of `body` shelled by 0.05, sealed, and its half-width.
fn shelled(what: &str, body: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let shelled = topo::shell(body, 0.05, tol, WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("{what}: shell: {e}"));
    let got = shelled
        .body
        .measure(topo::test_support::pinned_resolution::<f64>(tol))
        .expect("the shell measures")
        .enclosure;
    (got.volume, got.volume_pad)
}

#[test]
fn a_smooth_joint_read_back_shells() {
    let tol = Tol::witness();
    let deg = f64::to_radians;
    for arcs in [
        vec![(0.17, FRAC_PI_2)],
        vec![(0.31, FRAC_PI_2)],
        vec![(0.775, FRAC_PI_2)],
        vec![(0.17, deg(35.0)), (0.4, deg(55.0))],
        vec![(0.45, deg(120.0)), (0.23, deg(-30.0))],
    ] {
        let what = format!("{arcs:?}");
        let body = turned(&arcs, tol);
        let text = step_string(&body, &StepOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{what}: export: {e:?}"));
        let back = match import_step(&text, &common::own_import_options(), tol) {
            Ok(StepImport::Solid { body, .. }) => body,
            Ok(other) => panic!("{what}: imported as no solid: {other:?}"),
            Err(e) => panic!("{what}: import: {}", e.render()),
        };
        let (want, want_pad) = shelled(&what, &body, tol);
        let (got, pad) = shelled(&format!("{what}, read back"), &back, tol);
        assert!(
            (got - want).abs() <= pad + want_pad + 1e-10,
            "{what}: {got} against {want}"
        );
    }
}
