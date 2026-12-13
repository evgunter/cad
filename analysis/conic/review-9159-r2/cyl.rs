//! Cylinder tilted-section anchor: dump stored surfaces and the minted
//! anchor (f64 and Interval) for a python oracle.
use geom::{Conic, Frame, Surface, Radius};
use geom_brep::Reach;
use geom_brep::intersect::{plane_cylinder_section, PlaneCylinderSection};
use geom_core::{Band, Interval, Point3, Vec3, Decide};

fn run<T: Decide + core::fmt::Debug>(tag: &str, lift: impl Fn(f64) -> T, o: Point3<f64>, axis: Vec3<f64>, r: f64, q: Point3<f64>, n: Vec3<f64>, at: Point3<f64>) {
    let p = |x: Point3<f64>| Point3::new(lift(x.x), lift(x.y), lift(x.z));
    let v = |x: Vec3<f64>| Vec3::new(lift(x.x), lift(x.y), lift(x.z));
    let cyl = Surface::Cylinder { frame: Frame::new(p(o), v(axis), v(Vec3::new(2.0, -1.0, 0.3))), radius: Radius::fixture_at(r, geom_core::Tol::witness()) };
    let un = if n.x.abs() < 0.9 { Vec3::unit_x() } else { Vec3::unit_y() };
    let plane = Surface::Plane { frame: Frame::new(p(q), v(n), v(un)) };
    let band = Band::new(1e-9, 1e-8).unwrap();
    let reach = Reach::fixture(p(at), lift(1.0));
    match plane_cylinder_section(&plane, &cyl, &reach, band) {
        Ok(PlaneCylinderSection::TiltedEllipse(c)) => {
            let e = c.conic().unwrap();
            let a0 = e.point_at(lift(0.0));
            let mf = e.major_frame();
            let (cf, pf) = (match &cyl { Surface::Cylinder { frame, .. } => *frame, _ => unreachable!() }, match &plane { Surface::Plane { frame } => *frame, _ => unreachable!() });
            println!("{tag} OK A {:?} {:?} {:?} co {:?} ca {:?} r {:?} po {:?} pn {:?} semi {:?} phase {:?} pts {:?} {:?} {:?} {:?}",
                a0.x, a0.y, a0.z, cf.origin(), cf.axis(), r, pf.origin(), pf.axis(), e.semi_axes(), mf.phase,
                e.point_at(lift(0.1)), e.point_at(lift(-0.1)), e.point_at(lift(0.7)), e.point_at(lift(-1.3)));
        }
        Ok(other) => println!("{tag} OTHER {}", match other { PlaneCylinderSection::Rim(_) => "rim", PlaneCylinderSection::Empty => "empty", _ => "lines" }),
        Err(e) => println!("{tag} ERR {e:?}"),
    }
}

fn main() {
    let axes = [Vec3::new(1.0, 2.0, 2.0) / 3.0, Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.3, -0.7, 0.648)];
    let origins = [Point3::new(0.3, -0.2, 0.1), Point3::new(4e3, -2e3, 1e3), Point3::new(-3e5, 2e5, 7e5)];
    for (ai, ax) in axes.iter().enumerate() { for (oi, o) in origins.iter().enumerate() {
        let ax = ax.normalize();
        let side0 = Vec3::new(0.2, -0.9, 0.4);
        let side = (side0 - ax * side0.dot(ax)).normalize();
        let along = 0.37; // pivot along axis from o
        let at = *o + ax * along + side.cross(ax) * 0.05;
        let f = *o + ax * along;
        for r in [1e-2, 1.0, 1.7, 1e3, 1e6] {
            for tilt in [1e-1, 1e-2, 1e-3, 1e-5, 1e-7, 1e-9] { for sgn in [1.0, -1.0] {
                let n = (side + ax * (tilt * sgn)).normalize();
                let c = ax.dot(n);
                // xi = -(f-q).n/(r*wn), wn ~ |side.n| sign unknown: try both signs via xi list
                for xi in [0.0, 0.5, -0.5, 0.9, -0.9, 0.999, -0.999, 1.0 - c.abs() * 0.5, 1.0 - c.abs() * 0.49, 1.0 - c.abs() * 0.51, 1.0, 1.0 + c.abs(), -1.0 + c.abs() * 0.3, 1.3, -2.0] {
                    let q = f + n * (xi * r);
                    let tag = format!("ax{ai} o{oi} r{r} tilt{tilt} s{sgn} xi{xi}");
                    run(&format!("F {tag}"), |x| x, *o, ax, r, q, n, at);
                    run(&format!("I {tag}"), |x: f64| <Interval as geom_core::Real>::from_f64(x), *o, ax, r, q, n, at);
                }
            }}
        }
    }}
}
