#![allow(clippy::all, clippy::pedantic, clippy::restriction, unreachable_pub, missing_docs)]
use geom::{ConeSlope, Frame, Surface};
use geom_core::{Point3, Vec3};
fn main() {
    let o = Point3::new(0.0, 0.0, 0.0);
    for (axis, p) in [(-Vec3::unit_z(), Point3::new(-1.0, -1.0, 0.0)), (-Vec3::unit_z(), Point3::new(1.0, 1.0, 0.0)), (Vec3::unit_z(), Point3::new(1.0, 1.0, -0.0)), (Vec3::unit_z(), Point3::new(-1.0, -1.0, -0.0))] {
        let s = Surface::Cone(geom::Cone::at_apex(Frame::new(o, axis, Vec3::unit_x()), ConeSlope::fixture(1.0f64)));
        println!("axis.z {} p.x {} p.z {:?} h {:?} foot.z {:?} grad.z {:?} normal-turn", axis.z, p.x, p.z, axis.dot(p - o), s.foot(p).unwrap().z, geom_brep::implicit::implicit_gradient(&s, p).z);
    }
}
