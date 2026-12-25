//! Claim 2: `carried_far`'s rule (replicated from edge_join.rs) on a thin ellipse whose two
//! pieces stop either side of its tip, their ends within the band of one point.
use geom::{Curve3, Ellipse, Frame};
use geom_brep::StatedCurve;
use geom_core::{Point3, Size, Vec3};
fn carried_far(k: &StatedCurve<f64>, tw: f64, g: &StatedCurve<f64>, (gw, gx): (f64, f64)) -> Option<f64> {
    let (w, far) = (k.param_of(g, gw)?, k.param_of(g, gx)?);
    let p = k.period().unwrap();
    let n = p.near_turns(w, tw)?;
    let far = if n == 0 { far } else { p.moved(far, n) };
    (far > tw).then_some(far)
}
fn main() {
    let f = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for (a, b) in [(1.0, 1e-2), (1.0, 1e-5), (1.0, 3e-6), (1.0, 1e-6), (100.0, 1e-5)] {
        let c = StatedCurve::new(Curve3::Ellipse(Ellipse::new(f, Size::fixture(a), Size::fixture(b))));
        let d = (0.45e-9f64 / b).min(1.0).asin();
        let (tw, gw) = (std::f64::consts::PI - d, std::f64::consts::PI + d);
        let gap = c.eval(tw).distance(c.eval(gw));
        let spike = c.eval(std::f64::consts::PI).distance(c.eval(tw));
        println!("a {a} b {b:e}: ends {gap:.2e} apart, carried {:?}, the arc carried over between them runs {spike:.2e} out", carried_far(&c, tw, &c.clone(), (gw, gw + 1.0)));
    }
}
