#![allow(warnings, clippy::all)]
use core::f64::consts::{FRAC_PI_4, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, Body, BooleanResult};

/// A block `[-0.5, 0]² × [-0.5, long]` less a rod of radius `r` whose axis runs at 45° to the edge
/// `x = y = 0`, `r - depth` above the face `y = 0`; inset by `t` as its shell's cavity is.
fn grooved(r: f64, depth: f64, long: f64, t: f64) -> Result<AtRestBody<f64>, String> {
    let tol = Tol::witness();
    let (a, b) = (-0.5 + t, -t);
    let sq = [(a, a), (b, a), (b, b), (a, b)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let block = finished("block", prism_at(sq, -0.5 + t, 0.5 + long - 2.0 * t, tol), tol);
    let big = r + t;
    let rod = prism_at(vec![(Point2::new(-big, 0.0), 1.0), (Point2::new(big, 0.0), 1.0)], -3.0, 6.0, tol);
    let m = Affine3::translation(Vec3::new(0.0, r - depth, 0.0)) * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_4);
    let m = geom_core::test_support::rigid(&m, tol);
    let rod = finished("rod", topo::transform_rigid(&rod, &m).unwrap(), tol);
    match topo::subtract(&block, &rod, tol) {
        Ok(BooleanResult::Body(u)) => Ok(u.body),
        other => Err(format!("{other:?}").chars().take(160).collect()),
    }
}
fn volume(body: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure.volume
}

fn main() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for r in [1.0, 0.1] {
        for depth in [12.0, 20.0, 50.0, 200.0, 1000.0, 5000.0].map(|k| k * eps) {
            for long in [0.03, 0.1, 0.5] {
                let half = (2.0 * r * depth).sqrt() * 2f64.sqrt();
                let body = match grooved(r, depth, long, 0.0) { Ok(b) => b, Err(e) => { println!("ZZ eps {eps:e} r {r} depth {depth:.1e} long {long}: CUT {e}"); continue } };
                for t in [0.2, 0.8, 1.2, 2.0, 5.0].map(|k| k * half) {
                    if 2.0 * t > 0.4 || long < 2.0 * half + t { continue }
                    let theta = half / 2f64.sqrt() / r;
                    let got = topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE);
                    let said = match &got {
                        Ok(b) => {
                            let want = grooved(r, depth, long, t).map(|inner| volume(&body) - volume(&inner));
                            match want { Ok(w) => format!("built, volume off by {:.2e} of {w:.3e}", volume(&b.body) - w), Err(e) => format!("built, no inner: {e}") }
                        }
                        Err(e) => { let e = format!("{e:?}"); format!("REFUSED {}", e.chars().take(260).collect::<String>()) }
                    };
                    println!("ZZ eps {eps:e} r {r} depth/eps {:.0} angle {theta:.2e} long {long} t/half {:.1} t {t:.2e}: {said}", depth / eps, t / half);
                }
            }
        }
    }
}
