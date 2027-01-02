//! Review probe (n9): a flat milled across the mouth of a hole, on a ball and
//! on spheroids, with the seam in the flat (`+x`) and opposite it (`−x`).
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::FRAC_PI_2;
use geom_core::Tol;
use sweep::Revolution;
use sweep::test_support::{brick, finished, spheroid_zone};
fn main() {
    let tol = Tol::witness();
    for (a, c) in [(1.0, 1.0), (1.0, 1.001), (1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0)] {
        for side in [1.0, -1.0] {
            let whole = spheroid_zone::<f64>((a, c), (-FRAC_PI_2, FRAC_PI_2), Revolution::Full, tol);
            let egg = finished("egg", whole, tol);
            let x = |lo: f64, hi: f64| if side > 0.0 { (lo * a, hi * a) } else { (-hi * a, -lo * a) };
            let hole = finished("hole", brick::<f64>(x(0.5, 1.5), (-0.1 * c, 0.1 * c), (-0.1 * a, 0.1 * a), tol), tol);
            let flat = finished("flat", brick::<f64>(x(0.9, 2.0), (-2.0 * c, 2.0 * c), (-2.0 * a, 2.0 * a), tol), tol);
            let holed = topo::subtract(&egg, &hole, tol).unwrap().body().unwrap().body.clone();
            let say = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>| match r {
                Ok(_) => "builds".to_string(),
                Err(e) => format!("{e:?}"),
            };
            println!("({a}, {c}) hole at {}x: ∖ {}; ∩ {}; ∪ {}", if side > 0.0 { "+" } else { "-" },
                say(topo::subtract(&holed, &flat, tol)), say(topo::intersect(&holed, &flat, tol)), say(topo::union(&holed, &flat, tol)));
        }
    }
}
