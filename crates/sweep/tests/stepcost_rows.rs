//! **Scratch, never merged**: the twisted loft's shell, by its environment
//! (`STEP_THETA`, `STEP_D`, `STEP_FACTOR`; ε is the run's).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use crate::common::approx::{band, nurbs_walls, twisted_lofted};
use geom_core::{Tol, steplog};

fn var(name: &str, or: f64) -> f64 {
    std::env::var(name).map_or(or, |s| s.parse().unwrap())
}

#[test]
fn a_twisted_loft_is_shelled() {
    let (theta, d, factor) = (
        var("STEP_THETA", 0.3),
        var("STEP_D", 0.05),
        var("STEP_FACTOR", 1.0) as u32,
    );
    let allowance = geom_core::test_support::work_factor(factor);
    let lofted = twisted_lofted(theta);
    let at = std::time::Instant::now();
    let _q = steplog::scene("shell");
    let shelled = topo::shell(&lofted.body, d, Tol::witness(), allowance);
    println!(
        "STEP theta {theta} d {d} factor {factor} eps {:e}: {} in {:?}",
        Tol::witness().eps(),
        match &shelled {
            Ok(_) => "built".to_owned(),
            Err(e) => format!("{e:?}").chars().take(300).collect(),
        },
        at.elapsed()
    );
}

/// The wall's fit alone, over what is asked of it: the angles and the
/// distances of the environment's lists, else all.
#[test]
fn a_twisted_wall_is_fitted() {
    let list = |name: &str, or: &[f64]| {
        std::env::var(name).map_or(or.to_vec(), |s| {
            s.split(',').map(|x| x.parse().unwrap()).collect()
        })
    };
    for theta in list("STEP_THETAS", &[0.05, 0.3, 0.6, 1.2]) {
        let walls = nurbs_walls(&twisted_lofted(theta).body.into_body());
        for d in list("STEP_DS", &[0.01, 0.05, 0.2]) {
            for tolerance in list("STEP_EPS", &[1e-6, 1e-8, 1e-9, 1e-10]) {
                let _ = geom_brep::offset_fit::fit_offset_at(
                    &walls[0].1,
                    d,
                    tolerance,
                    band(),
                    geom_core::test_support::work_factor(2),
                );
            }
        }
    }
}
