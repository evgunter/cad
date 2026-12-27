//! Scratch: the station sweep's own walls against the exact swept arcs.
#![allow(clippy::unwrap_used, clippy::print_stdout, missing_docs)]
use geom::NurbsCurve3;
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
fn main() {
    const R: f64 = 1.2;
    let w = core::f64::consts::FRAC_1_SQRT_2;
    let c = [
        (0., 0.),
        (0., R),
        (R, R),
        (2. * R, R),
        (2. * R, 0.),
        (2. * R, -R),
        (R, -R),
        (0., -R),
        (0., -2. * R),
    ];
    let path = NurbsCurve3::new(
        KnotVector::clamped(vec![0., 0., 0., 1., 1., 2., 2., 3., 3., 4., 4., 4.], 2).unwrap(),
        c.iter().map(|&(x, z)| Point3::new(x, 0., z)).collect(),
        vec![1., w, 1., w, 1., w, 1., w, 1.],
    )
    .unwrap();
    let s = 0.275;
    let at = [(0., 0.), (s, 0.), (s, s), (0., s)];
    let sec = vec![ProfileLoop::polygon(
        at.iter().map(|&(x, y)| Point2::new(x, y)),
    )];
    for (n, p) in [(9, 2), (13, 2), (13, 3), (17, 3), (33, 3), (65, 3)] {
        let g = sweep::skin::sweep_geometry(&sec, SketchPlane::xy(), &path, n, p, Tol::witness())
            .unwrap();
        for (k, &(a, b)) in at.iter().enumerate() {
            let wall = &g.walls[0][k];
            let mut worst = 0.0f64;
            for i in 0..=20000 {
                let v = f64::from(i) / 20000.;
                let q = wall.eval(0., v);
                let one = |cz: f64, r: f64, inr: bool| {
                    let (x, z) = (q.x - R, q.z - cz);
                    if inr {
                        (x.hypot(z) - r).hypot(q.y - b)
                    } else {
                        f64::INFINITY
                    }
                };
                let (x, z) = (q.x - R, q.z);
                let first = !(x < 0. && z < 0.);
                let second = q.x <= R && q.z >= -2. * R - 0.05;
                worst = worst.max(one(0., R - a, first).min(one(-2. * R, R + a, second)));
            }
            let (p0, p1) = (wall.eval(0., 0.), wall.eval(0., 1e-7));
            let lean = (p1.x - p0.x).atan2(p1.z - p0.z).to_degrees();
            println!(
                "n={n} p={p} section point ({a},{b}): {:.3} mm, start lean {lean:.3} deg",
                worst * 1e3
            );
        }
    }
}
