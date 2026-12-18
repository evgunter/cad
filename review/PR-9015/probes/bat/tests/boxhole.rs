//! Reviewer's Interval public-door probe: a block with a small hole whose
//! centre is a parameter box, extruded and finished at `Interval`.
use geom_core::{Interval, Point2, Real, Tol};
use std::f64::consts::TAU;
fn main() {
    let tol = Tol::witness();
    let l = Interval::from_f64;
    for (r, w) in [(1.2e-3, 0.0), (1.2e-3, 1e-5), (1.2e-3, 1e-4), (1.2e-3, 5e-4), (1.2e-3, 2e-3), (0.2, 1e-2), (0.2, 0.1)] {
        let t0 = std::time::Instant::now();
        let got = std::panic::catch_unwind(|| {
            let cx = Interval::from_bounds(0.3 - w, 0.3 + w);
            let outer = profile::RawLoop::new([
                (Point2::new(l(0.0), l(0.0)), profile::Segment::Line),
                (Point2::new(l(1.0), l(0.0)), profile::Segment::Line),
                (Point2::new(l(1.0), l(1.0)), profile::Segment::Line),
                (Point2::new(l(0.0), l(1.0)), profile::Segment::Line),
            ]);
            let hole = profile::RawLoop::new([(
                Point2::new(cx + l(r), l(0.4)),
                profile::Segment::Arc(geom_core::Arc2 { centre: Point2::new(cx, l(0.4)), radius: l(r), sweep: l(-TAU) }),
            )]);
            let body = sweep::test_support::extruded(profile::SketchPlane::<Interval>::xy(), vec![outer, hole], l(0.5), tol);
            let _fin = sweep::test_support::at_rest(&body, tol); let fin: Result<(), String> = Ok(());
            match fin { Ok(_) => "finished".to_string(), Err(e) => format!("NotFinished:{}", format!("{e:?}").chars().take(160).collect::<String>()) }
        });
        println!("r={r} w={w}\t{:.2}s\t{}", t0.elapsed().as_secs_f64(), got.unwrap_or_else(|_| "panicked".into()));
    }
}
