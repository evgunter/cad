//! Scratch: two half turns of a spindle wall joined.

#[test]
fn spindle_halves_join() {
    use geom_core::{Point2, Tol};
    let tol = Tol::witness();
    let mut said = Vec::new();
    for deg in [40.0f64, 60.0, 90.0, 120.0, 150.0] {
        let bulge = (deg.to_radians() / 4.0).tan();
        let half = |turn: f64| {
            let c = [
                (0.0, -0.2, 0.0),
                (1.0, -0.2, bulge),
                (0.9, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ];
            let c = c.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
            let turn = sweep::Revolution::Partial(turn);
            sweep::test_support::keyed::revolved_about_y_at::<f64>(c, turn, tol).body
        };
        let pi = core::f64::consts::PI;
        let (a, b) = (half(pi), half(-pi));
        let got = std::panic::catch_unwind(|| {
            sweep::test_support::realized(topo::BooleanOp::Union, &a, &b, tol);
        });
        let got = got.map_or_else(
            |p| format!("PANIC {:?}", p.downcast_ref::<String>()),
            |()| String::from("BUILT"),
        );
        said.push(format!("PAIR main {deg}: {got}"));
    }
    panic!("\n{}", said.join("\n"));
}
