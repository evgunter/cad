//! Review probe, not for merge: how wide a remainder the reader sees, in eps.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{at_rest, extruded, revolved_about_y, sketch_from_axes};
use topo::{AtRestBody, BooleanOp, BooleanResult};
type Solid = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
fn op(o: BooleanOp, a: &Solid, b: &Solid) -> Result<Solid, String> {
    match topo::boolean_op_with(o, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(b)) => Ok(b.body),
        Ok(_) => Err("empty".into()),
        Err(e) => Err(format!("{e}").chars().take(200).collect()),
    }
}
fn main() {
    use BooleanOp::{Subtract, Union};
    let w = 1e-6;
    let mut made: Vec<(String, Result<Solid, String>)> = vec![];
    for r in [1.0f64] {
        let ball = || at_rest(&revolved_about_y(vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)], sweep::Revolution::Full, tol()), tol());
        let sector = |a: f64, y: [f64; 2]| {
            let at = |d: f64| (Point2::new(3.0 * r * d.cos(), 3.0 * r * d.sin()), 0.0);
            let sk = sketch_from_axes(Point3::new(0.0, y[0] * r, 0.0), Vec3::unit_x(), -Vec3::unit_z(), tol());
            at_rest(&extruded(sk, vec![bulge_loop(vec![(Point2::new(0.0, 0.0), 0.0), at(a), at(a + w / r)])], (y[1] - y[0]) * r, tol()), tol())
        };
        for (what, first) in [("less", Subtract), ("and", Union)] {
            let b = op(first, &ball(), &sector(1.7, [-2.0, 2.0]))
                .and_then(|b| op(Union, &b, &sector(3.5, [0.6, 2.0])))
                .and_then(|b| op(Union, &b, &sector(4.4, [-2.0, -0.6])));
            made.push((format!("lune {what} fins, r={r}"), b));
        }
        // A slot across the seam, w wide, of n teeth.
        for (n, side) in [(1usize, 1.0f64), (4, 1.0), (1, -1.0), (4, -1.0)] {
            let teeth = 2 * n;
            let at = |k: usize, up: f64| (Point2::new(r * (-0.3 + 0.6 * k as f64 / teeth as f64), r * (0.05 + if k % 2 == 1 { 0.6 / teeth as f64 } else { 0.0 }) + up), 0.0);
            let mut o: Vec<_> = (0..=teeth).map(|k| at(k, 0.0)).collect();
            o.extend((0..=teeth).rev().map(|k| at(k, w * 2f64.sqrt())));
            let way: f64 = side * Vec3::<f64>::unit_x().dot((-Vec3::<f64>::unit_z()).cross(Vec3::unit_y()));
            let sk = sketch_from_axes(Point3::new(0.3 * r * side, 0.0, 0.0), -Vec3::unit_z(), Vec3::unit_y(), tol());
            let sk = if way > 0.0 { sk } else { sketch_from_axes(Point3::new(0.3 * r * side, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_y(), tol()) };
            let tool = std::panic::catch_unwind(|| at_rest(&extruded(sk, vec![bulge_loop(o)], 2.0 * r, tol()), tol()));
            made.push((format!("slot of {n} teeth, seam side {side}"), tool.map_err(|_| "tool".to_string()).and_then(|t| op(Subtract, &ball(), &t))));
        }
    }
    for (what, body) in made {
        let body = match body {
            Ok(b) => b,
            Err(e) => { println!("{what}: {e}"); continue; }
        };
        for (f, _) in body.faces().filter(|&(f, _)| matches!(body.face_surface(f), Ok(geom::Surface::Sphere { .. }))) {
            let turned = body.flipped_face_sense_for_tests(f, tol()).unwrap();
            let same = body.face(f).unwrap().sense().same_sense();
          for m in [0u32, 1] {
            topo::REVIEW_MODE.store(m, std::sync::atomic::Ordering::Relaxed);
            print!("mode {m} {what}: built {} |", topo::review_probe::side_at(&body, f, 1e-9));
            let mut last = String::new();
            for x in [100.0, 50.0, 20.0, 12.0, 9.0, 8.0, 7.0, 6.0, 5.5, 5.0, 4.5, 4.0, 3.5, 3.0, 2.5, 2.2, 1.8, 1.4, 1.0, 0.5, 0.2] {
                let said = topo::review_probe::side_at(&turned, f, w / x);
                let passes = said == format!("Ok({})", if same { "Negative" } else { "Positive" });
                let short = if passes { "PASSES".to_string() } else { said };
                if short != last { print!(" w={x}eps {short};"); }
                last = short;
            }
            println!();
          }
          topo::REVIEW_MODE.store(0, std::sync::atomic::Ordering::Relaxed);
        }
    }
}
