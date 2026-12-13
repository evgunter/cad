//! review-9159-r1 probe (not part of the PR): how the two BUILDS rows of
//! `section_end_poses` read under an ulp of `d`, a translation, a mirror.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use geom_core::{Point2, Point3, Tol, Vec3};
use topo::splitting::{SplitError, split};
use topo::{AtRestBody, Body, JoinError};

fn finished(body: Body<f64>, tol: Tol) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol).expect("a valid operand")
}
fn verdict(r: &Result<topo::SplitResult<f64>, SplitError>) -> String {
    match r {
        Ok(_) => "BUILDS".into(),
        Err(SplitError::Join(JoinError::SectionEndEscalated { reading, diag, .. })) => format!("ESC {reading:?} {:?} margin {:?}", diag.predicate, diag.margin),
        Err(e) => { let s = format!("{e:?}"); format!("ERR {}", s.chars().take(110).collect::<String>()) }
    }
}
fn run(x0: f64, z0: f64, t: f64, d: f64, tol: Tol) -> String {
    let cyl = finished(sweep::test_support::prism_at(vec![(Point2::new(x0 + 1.0, 0.0), 1.0), (Point2::new(x0 - 1.0, 0.0), 1.0)], z0, 1.0, tol), tol);
    let normal = Vec3::new(t, 0.0, 1.0);
    let plane = topo::test_support::split_plane(Point3::new(x0 + 1.0, 0.0, z0 + d), normal / normal.norm(), tol);
    verdict(&split(&cyl, &plane, tol))
}
fn ulps(x: f64, k: i64) -> f64 { f64::from_bits((x.to_bits() as i64 + k) as u64) }

#[test]
fn review_9159_r1_end_pose_probe() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let (t, d0) = if (eps - 1e-12).abs() < 1e-15 { (1e-2, 1e-12) } else if (eps - 1e-9).abs() < 1e-12 { (1e-3, -1e-9) } else { println!("no row"); return; };
    println!("eps {eps:e} t {t:e} d0 {d0:e}");
    for sign in [1.0, -1.0] {
        let d = sign * d0;
        println!("-- d = {d:e}");
        for k in [-4i64, -2, -1, 0, 1, 2, 4, 1 << 20, -(1 << 20), 1 << 30, -(1 << 30)] {
            println!("  d ulps {k:+}: {}", run(0.0, 0.0, t, ulps(d, k), tol));
        }
        // inside the band by factors: d*(1-δ)
        for f in [1.0 - 1e-9, 1.0 - 1e-6, 1.0 - 1e-4, 0.99, 0.9, 0.5, 1.0 + 1e-9, 1.0 + 1e-6, 1.0 + 1e-4, 1.01] {
            println!("  d*{f}: {}", run(0.0, 0.0, t, d * f, tol));
        }
        for x0 in [0.0, 1.0, 3.0, 7.5, 30.0, 123.456, 900.0, -900.0, 0.1, 1e-3] {
            println!("  x0 {x0}: {}", run(x0, 0.0, t, d, tol));
        }
        for z0 in [0.5, 3.0, -7.25, 900.0] {
            println!("  z0 {z0}: {}", run(0.0, z0, t, d, tol));
        }
        for tt in [t * 1.000001, t * 0.999999, t * 1.1, t * 0.9, t * 2.0, t * 0.5, t * 0.1] {
            println!("  t {tt:e}: {}", run(0.0, 0.0, tt, d, tol));
        }
    }
}
