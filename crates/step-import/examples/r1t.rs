//! Review probe: the cost of a shell that needs no cut laid again.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, BooleanResult};
fn rod(r: f64, a: f64, b: f64, n: usize, spin: f64, m: Affine3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let bulge = (core::f64::consts::FRAC_PI_2 / n as f64).tan();
    let v = (0..n).map(|k| { let t = spin + core::f64::consts::TAU * k as f64 / n as f64; (Point2::new(r * t.cos(), r * t.sin()), bulge) }).collect();
    let m = geom_core::test_support::rigid(&m, tol);
    finished("rod", topo::transform_rigid(&prism_at(v, a, b - a, tol), &m).unwrap(), tol)
}
fn main() {
    let tol = Tol::witness();
    let id = Affine3::translation(Vec3::new(0.0, 0.0, 0.0));
    let side = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), core::f64::consts::FRAC_PI_2);
    let un = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| match topo::union(a, b, tol) { Ok(BooleanResult::Body(b)) => b.body, e => panic!("{e:?}") };
    let q = |x, y| (Point2::new(x, y), 0.0);
    let cube = finished("box", prism_at(vec![q(-0.02, -0.02), q(0.02, -0.02), q(0.02, 0.02), q(-0.02, 0.02)], -0.01, 0.02, tol), tol);
    let mut bossy = cube.clone();
    for (x, y) in [(-0.01, -0.01), (0.01, -0.01), (-0.01, 0.01), (0.01, 0.01)] {
        bossy = un(&bossy, &rod(0.004, 0.0, 0.03, 2, 0.3, Affine3::translation(Vec3::new(x, y, 0.0))));
    }
    let bodies = [
        ("rod", rod(0.01, -0.03, 0.03, 2, 0.0, id), 200),
        ("box+boss", un(&cube, &rod(0.006, 0.0, 0.03, 2, 0.3, id)), 60),
        ("box+4 bosses", bossy, 20),
        ("tee, seams stay", un(&rod(0.01, -0.03, 0.03, 2, 0.0, id), &rod(0.006, 0.0, 0.03, 2, 1.0, side)), 5),
    ];
    for (name, b, n) in bodies {
        let mut t: Vec<f64> = (0..n).map(|_| { let s = std::time::Instant::now(); topo::shell(&b, 0.001, tol, WorkAllowance::ONE).map(|_| ()).unwrap_or_else(|e| panic!("{name} {e:?}")); s.elapsed().as_secs_f64() * 1e3 }).collect();
        t.sort_by(f64::total_cmp);
        println!("{name}: min {:.3} ms, median {:.3} ms of {n}", t[0], t[n / 2]);
    }
}
