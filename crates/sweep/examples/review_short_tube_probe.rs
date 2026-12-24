//! Review probe: a bent tube continued by a very short tube of another bend,
//! united. `PROBE_MUT=9` reads parts twice, as main does.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::time::Instant;

use geom_core::{Point3, Tol, Vec3};
use sweep::test_support::{finished, tube_frame};
use sweep::{TubeWindow, tube_along_arc};

fn main() {
    let tol = Tol::witness();
    let args: Vec<f64> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect();
    let (ring, tube, next) = (args[0], args[1], args[2]);
    let axis = Vec3::new(0.0, -1.0, 0.0);
    let turn = 1.2_f64;
    let part = |centre, reference, ring, angle| {
        tube_along_arc(
            tube_frame(centre, axis, reference, tol),
            ring,
            TubeWindow::Arc { t0: 0.0, t1: angle },
            tube,
            tol,
        )
    };
    for &gap in &args[3..] {
        let what = format!("ring {ring} tube {tube} next {next} gap {gap:e}");
        let from = Instant::now();
        let a = part(Point3::new(-ring, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), ring, turn).unwrap();
        let end = Point3::new(-ring + ring * turn.cos(), 0.0, ring * turn.sin());
        let tangent = Vec3::new(-turn.sin(), 0.0, turn.cos());
        let centre = end + Vec3::new(-tangent.z, 0.0, tangent.x) * next;
        let b = match part(centre, (end - centre).normalize(), next, gap / next) {
            Ok(b) => b,
            Err(e) => {
                println!("{what}: short tube refused: {:.200}", format!("{e:?}"));
                continue;
            }
        };
        let (a, b) = (finished("a", a.body, tol), finished("b", b.body, tol));
        let built = from.elapsed().as_secs_f64();
        let from = Instant::now();
        let r = topo::union(&a, &b, tol);
        let secs = from.elapsed().as_secs_f64();
        let said = match r {
            Ok(topo::BooleanResult::Body(b)) => format!("BODY of {} faces", b.body.faces().count()),
            Ok(other) => format!("{other:?}").chars().take(200).collect(),
            Err(e) => format!("REFUSED {e:?}").chars().take(700).collect(),
        };
        println!("{what}: operands {built:.1} s, union {secs:.1} s: {said}");
    }
}
