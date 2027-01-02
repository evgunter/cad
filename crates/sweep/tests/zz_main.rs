#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::panic, missing_docs)]
use geom_core::Tol;
use topo::{test_support::*, BooleanResult};
#[test]
fn zz_main() {
    let tol = Tol::witness();
    for straight in [true, false] { for h in [0.5, 0.3] {
        let wall = finished("w", barrel_solid(&round_barrel(straight), (0.0, 0.5), tol), tol);
        let b = finished("b", sweep::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (h, 3.0), tol), tol);
        match topo::subtract(&wall, &b, tol) {
            Ok(BooleanResult::Body(b)) => println!("PROBE main straight {straight} z {h}: built mesh {:?}", mesh::tessellate(&b.body, 2e-2, tol).map(|_| ()).err()),
            other => println!("PROBE main straight {straight} z {h}: {}", format!("{other:?}").chars().take(500).collect::<String>()),
        }
    } }
    panic!("probe");
}
