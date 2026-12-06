//! Review probe for PR 8362 (`embed/joint-lift-review-c1caeb`): a sphere
//! face whose joints sit `δ` off the pole, read by `Lift::singular_joints`
//! at bands around `δ`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Band, Point2, Tol};
use topo::pcurves::Lift;

#[test]
fn review_c1caeb_a_joint_in_the_band_of_a_pole() {
    use core::f64::consts::FRAC_PI_2;
    let mut seen = 0;
    for delta in [1e-2f64, 1e-3, 1e-4, 1e-5] {
    let h = (1.0 - delta * delta).sqrt();
    let theta = h.atan2(delta);
    let body = sweep::test_support::try_revolved_about_y_at::<f64>(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), (theta / 4.0).tan()),
            (Point2::new(delta, h), 0.0),
            (Point2::new(0.0, h), 0.0),
        ],
        sweep::Revolution::Partial(FRAC_PI_2),
        Tol::witness(),
    );
    let body = match body {
        Ok(b) => b,
        Err(e) => { eprintln!("probe: delta {delta:e}: does not build: {e:?}"); continue; }
    };
    for (fk, _) in body.faces() {
        if !matches!(body.face_surface(fk).unwrap(), Surface::Sphere { .. }) {
            continue;
        }
        for (lk, _, _) in body.face(fk).unwrap().loops() {
            let lift = Lift::read(&body, lk).unwrap();
            for eps in [1e-9, delta / 100.0, delta / 20.0, delta / 10.0, delta / 5.0, delta / 2.0, delta] {
                let band = Band::linear_at(Tol::witness(), eps).unwrap();
                let s = lift.singular_joints(&body, band);
                let runs = s.as_ref().ok().map(|s| lift.runs(s).map(|r| r.len()));
                eprintln!("probe: delta {delta:e} eps {eps:e}: {s:?} runs {runs:?}");
                seen += 1;
            }
            assert!(lift.singular_joints(&body, Band::linear(Tol::witness()).unwrap()).is_ok());
        }
    }
    }
    assert!(seen > 0);
}
