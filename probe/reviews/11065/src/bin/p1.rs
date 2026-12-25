//! Claim 1: every reading of one statement names its points alike.
use geom::{Curve3, Ellipse, Frame};
use geom_brep::StatedCurve;
use geom_core::{Point3, Size, Vec3};
fn readings(c: &StatedCurve<f64>) -> Vec<(&'static str, StatedCurve<f64>)> {
    let mut v = vec![("as stated", c.clone()), ("back", c.reversed())];
    if let Some(h) = c.half_turned() {
        v.push(("half", h.clone()));
        v.push(("half.back", h.reversed()));
        v.push(("back.half", c.reversed().half_turned().unwrap()));
        v.push(("half.half", h.half_turned().unwrap()));
    }
    v
}
fn main() {
    let at = Point3::new(0.25, -0.5, 1.0);
    let f = Frame::new(at, Vec3::new(0.3, -0.2, 0.9), Vec3::unit_x());
    let (u, v) = (Size::fixture(2.0), Size::fixture(1.0));
    let ph = 0.6f64;
    let cs = [
        ("circle", Curve3::Circle(geom::Circle::new(f, u))),
        ("ellipse at centre", Curve3::Ellipse(Ellipse::new(f, u, v))),
        ("ellipse on arc, vertex", Curve3::Ellipse(Ellipse::anchored_on(f, u, v))),
        ("ellipse on arc, phase", Curve3::Ellipse(Ellipse::anchored_at(f, (u, v), (ph.cos(), ph.sin())))),
        ("spiric", Curve3::Spiric { frame: f, ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()), offset: 0.75 }),
    ];
    for (k, c) in cs {
        let c = StatedCurve::new(c);
        let r = readings(&c);
        let mut worst = (0.0f64, "", "");
        for (an, a) in &r {
            for (bn, b) in &r {
                for i in -20..=20 {
                    let t = f64::from(i) * 0.157;
                    let g = a.eval(a.param_of(b, t).unwrap()).distance(b.eval(t));
                    if g > worst.0 { worst = (g, an, bn); }
                }
            }
        }
        println!("{k}: worst miss {:e} (names {} read on {})", worst.0, worst.2, worst.1);
        if let Curve3::Ellipse(e) = c.curve() {
            let Some(h) = e.half_turned() else { println!("   half_turned: None"); continue };
            println!("   Ellipse::half_turned at t vs source at t+pi: {:e}; vs source at t: {:e}",
                h.eval_probe(0.4).distance(e.eval_probe(0.4 + std::f64::consts::PI)), h.eval_probe(0.4).distance(e.eval_probe(0.4)));
        }
    }
}
trait P { fn eval_probe(&self, t: f64) -> Point3<f64>; }
impl P for Ellipse<f64> { fn eval_probe(&self, t: f64) -> Point3<f64> { Curve3::Ellipse(*self).eval(t) } }
