//! MEASUREMENT ONLY: the nearly domed vessel asked `Embedded` at f64.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Point2, Tol, Vec2};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::{Revolution, RevolveAxis};
use topo::Body;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH};

fn vessel(r: f64, h: f64, gap: f64) -> Body<f64> {
    let rho = r + gap;
    let polar = (r / rho).asin();
    let rise = rho * (1.0 - polar.cos());
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(r, 0.0), 0.0),
        (Point2::new(r, h), (polar / 4.0).tan()),
        (Point2::new(0.0, h + rise), 0.0),
    ]);
    let tol = Tol::witness();
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    sweep::revolve(&profile, axis, Revolution::Full, tol)
        .unwrap()
        .body
        .into_body()
}

fn main() {
    let tol = Tol::witness();
    let gaps: Vec<f64> = std::env::var("GAPS")
        .map(|s| s.split(',').map(|g| g.parse().unwrap()).collect())
        .unwrap_or(vec![1e-12, 5e-10, 2e-8, 1e-6]);
    let r: f64 = std::env::var("R")
        .map(|s| s.parse().unwrap())
        .unwrap_or(0.45);
    for gap in gaps {
        let body = vessel(r, 0.5, gap);
        let geometric = topo::geometric(&body, tol).expect("tier 3");
        let band = geom_core::Band::linear(tol).unwrap();
        let faces = body.faces().map(|(k, _)| k).collect();
        let t0 = std::time::Instant::now();
        let got = topo::clearance::embedded(
            &geometric,
            faces,
            band,
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        );
        println!(
            "gap {gap:e} angle {:.2e}: {:?} {:?} in {:.2?}",
            (2.0 * gap / r).sqrt(),
            got.verdict,
            got.receipt,
            t0.elapsed()
        );
    }
}
