//! The mutant "speed at one end only" of `OnePlace`: a cubic loop that leaves its point at no
//! speed. Read at that end alone the loop is no length; the sup between the two ends sees it.
use geom_core::{Point3, spline::KnotVector};
fn main() {
    let at = |x, y| Point3::new(x, y, 0.0);
    let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
    let c = geom::NurbsCurve3::new(kv, vec![at(0.0, 0.0), at(0.0, 0.0), at(1.0, 1.0), at(0.0, 0.0)], vec![1.0; 4]).unwrap();
    let c = geom::Curve3::Nurbs(std::sync::Arc::new(c));
    println!("ends {:e} apart; speed at t = 0: {:e}; sup between: {}; loop reaches {}",
        c.eval(0.0).distance(c.eval(1.0)), c.ders1(0.0).1.norm(),
        geom::carrier_speed::speed_sup_between(&c, 1.0, 0.0).get(), c.eval(0.66).distance(c.eval(0.0)));
}
