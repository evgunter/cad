//! A thin bar rests by its ridge on a thin plate's near arm, goes down in a notch and under the far arm.
use super::*;
use crate::test_support_fixtures as fx;
use geom_core::{Tol, Vec3};
#[test]
fn rv4_plate() {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    for sine in [0.005, 0.01, 0.02, 0.05] { for rest in [12.0, 20.0, 40.0, 80.0, 150.0] { for high in [0.5, 0.9, -0.5] { for far in [true, false] {
        // On the plane within ±ε where it leaves the near arm.
        let leaves: f64 = high - rest * sine;
        if leaves.abs() > 0.95 { continue; }
        let (a, b) = (0.3 + rest * z, 0.3 + 0.004 / sine);
        let e = Vec3::new(1.0, 0.0, -sine).normalize();
        let level = Vec3::new(0.0, 0.0, 1.0).cross(e).normalize();
        let up = e.cross(level);
        let start = Vec3::new(0.3, 0.5, 1.0 + high * z);
        let len = 0.004 / sine + 0.2;
        let mut bar = Body::<f64>::new();
        fx::prism_ops(&mut bar, &[(0.0, 0.0), (0.0004, 0.0006), (-0.0004, 0.0006)], (0.0, len), |u, v, w| Point3::origin() + (start + level * u + up * v + e * w), fx::FaceGeometry::Certified, tol);
        fx::describe_as_intersections(&mut bar, tol);
        let prof: Vec<(f64, f64)> = if far { vec![(0.0, 0.0), (1.5, 0.0), (1.5, 1.0), (b, 1.0), (b, 0.2), (a, 0.2), (a, 1.0), (0.0, 1.0)] } else { vec![(0.0, 0.0), (a, 0.0), (a, 1.0), (0.0, 1.0)] };
        let plate = fx::prism_z::<f64>(&prof, 0.998, 1.0, tol).body;
        let (x, y) = (crate::finish(crate::Built::of(bar), tol).unwrap(), crate::finish(crate::Built::of(plate), tol).unwrap());
        let vol = |b: &crate::AtRestBody<f64>| crate::mass_properties(b, tol, crate::test_support::resolution(1e-6)).unwrap().met().unwrap().volume;
        let (vx, vy) = (vol(&x), vol(&y));
        for (op, got, owed) in [("A+B", crate::union(&x, &y, tol), vx + vy), ("A-B", crate::subtract(&x, &y, tol), vx), ("B-A", crate::subtract(&y, &x, tol), vy)] {
            let said = match got { Ok(g) => { let v = g.body().map_or(0.0, |g| vol(&g.body)); if (v - owed).abs() < 1e-9 { "right".to_owned() } else { format!("WRONG {v} owed {owed}") } } Err(e) => format!("refused {}", format!("{e:?}").chars().take(260).collect::<String>()) };
            println!("BAT plate{} {sine} {rest} {high} far={far} {op}: {said}", 0);
        }
    } } } }
}
