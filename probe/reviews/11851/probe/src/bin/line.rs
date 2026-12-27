use geom::{Curve3, Line, Ray};
use geom_core::*;
fn main() {
    // the PR's row, second half
    let k = Interval::from_f64;
    let c = Curve3::Line(Line { origin: Point3::new(k(0.25), k(0.0), k(0.0)), dir: UnitVec3::exact_z() });
    let e = rvprobe::Edge { c, s: (k(0.0), k(0.2)) };
    let ray = Ray::new(Point3::new(k(0.25), k(0.0), k(0.1)), UnitVec3::exact_x());
    println!("{:?}", rvprobe::passes(&e, &ray, Point3::new(Interval::from_bounds(0.25, 0.2505), k(0.0), k(0.1))));
}
