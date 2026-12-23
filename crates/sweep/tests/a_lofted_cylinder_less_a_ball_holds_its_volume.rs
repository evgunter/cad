//! **A closed body on a rational wall whose rim no row holds measures its
//! volume.** The lofted cylinder (`sweep::test_support::lofted_cylinder`:
//! the unit circle over `z ∈ [0, 2]`, four rational quarter walls whose
//! weights vary around the circle and not along the loft) less a ball
//! centred on its axis at `(0, 0, 2)`, of radius `R`, wide enough to
//! swallow the top cap. The ball's sphere cuts every wall in a curve no
//! chart row holds, so each kept wall carries a fit (`Pcurve::Fitted`,
//! the general lane's) on its rational chart and its volume is the trimmed
//! quadrature lane's rational arm. The closed form is the column under the sphere,
//! `V = ∫∫_disc (2 − √(R² − |p|²)) dA`, measured at the run's pinned
//! resolution at ε 1e-6 and 1e-9. At the least ε the cut stops at its result's
//! volume ([`SPAN_LIMIT`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom::Surface;
use geom_brep::Pcurve;
use geom_core::{Tol, Vec3};
use sweep::test_support::{ball_poled_z, finished, lofted_cylinder};
use topo::{Body, BooleanError, BooleanResult, Stop};

/// The ball's radius.
const R: f64 = 1.5;

/// The words of the trimmed lane's span limit (`TRIM_IMAGE_SPANS`), where
/// the cut's volume stops at the least ε: the image of the sphere's section on
/// a wall holds more knot spans than the lane measures a face under
/// (`work/sectarms/a-trimmed-faces-round-cost-does-not-count-its-images-own-knots.md`).
const SPAN_LIMIT: &str = "more knot spans than the trimmed lane";

/// The faces of `body` on a rational spline chart whose loop carries a
/// fit (`Pcurve::Fitted`).
fn rational_fitted_faces(body: &Body<f64>) -> usize {
    body.faces()
        .filter(|(face, f)| {
            let Ok(Surface::Nurbs(n)) = body.face_surface(*face) else {
                return false;
            };
            let w = n.weights();
            if w.iter().all(|x| *x == w[0]) {
                return false;
            }
            let topo::LoopBoundary::Cycle { first } = body.get_loop(f.outer).unwrap().boundary
            else {
                return false;
            };
            body.loop_cycle(first).unwrap().into_iter().any(|he| {
                body.pcurve(he)
                    .is_some_and(|c| matches!(c.pcurve(), Pcurve::Fitted(_)))
            })
        })
        .count()
}

/// The closed form on the axis: `2π − (2π/3)·(R³ − (R² − 1)^{3/2})`.
fn on_axis_volume() -> f64 {
    2.0 * PI - 2.0 * PI / 3.0 * (R.powi(3) - (R * R - 1.0).powf(1.5))
}

#[test]
fn a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form() {
    let t = Tol::witness();
    let cylinder = finished("the lofted cylinder", lofted_cylinder(2.0, t), t);
    let ball = finished("the ball", ball_poled_z(R, Vec3::new(0.0, 0.0, 2.0), t), t);
    let cut = topo::subtract(&cylinder, &ball, t);
    if t.eps() == test_utils::least_eps() {
        assert!(
            matches!(&cut, Err(BooleanError::ResultInvalid { findings })
                if format!("{findings:?}").contains(SPAN_LIMIT)),
            "at the least ε the cut stops at its result's volume, on its section's image: {:?}",
            cut.map(|_| ())
        );
        return;
    }
    let kept = match cut {
        Ok(BooleanResult::Body(b)) => b,
        other => panic!("the cut cylinder builds: {other:?}"),
    };
    assert_eq!(
        rational_fitted_faces(&kept.body),
        4,
        "every quarter wall is cut, each on its rational chart with a fit"
    );
    let measured = topo::mass_properties(&kept.body, t, topo::test_support::pinned_resolution(t))
        .unwrap_or_else(|e| panic!("the cut cylinder measures: {e}"));
    let (v, pad) = (measured.enclosure.volume, measured.enclosure.volume_pad);
    let want = on_axis_volume();
    // The walls' `√½` and the ball's frame are `f64`: the built body is
    // the closed form's to about an ulp of its size.
    let slack = 1e-12 * want;
    assert!(
        (v - want).abs() <= pad + slack,
        "V = {v} ± {pad:e} excludes the closed form {want} ({:?})",
        measured.stop
    );
    match measured.stop {
        Stop::Met => {}
        stop => panic!(
            "the cut cylinder meets 1024·ε at ε = {:e}, measured: stopped at {stop:?}",
            t.eps()
        ),
    }
}
