//! Resolution of a real cylinder tilted section, the part moved off the
//! origin: base (centre-held) vs head (arc-held).
use geom::{Frame, Surface, Radius, Conic};
use geom_brep::Reach;
use geom_brep::intersect::{plane_cylinder_section, PlaneCylinderSection};
use geom_core::{Band, Point3, Vec3};

fn main() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let k = 10.0;
    for x0 in [0.0, 1.0, 10.0, 30.0, 100.0, 1e3] {
        for tilt in [1e-3, 1e-4, 1e-5, 1e-6] {
            let o = Point3::new(x0, 0.5 * x0, 0.0);
            let axis = Vec3::new(0.0, 0.0, 1.0);
            let cyl = Surface::Cylinder { frame: Frame::new(o, axis, Vec3::new(1.0, 0.0, 0.0)), radius: Radius::fixture_at(1.0, geom_core::Tol::witness()) };
            let n = Vec3::new(1.0, 0.0, tilt).normalize();
            let q = o + Vec3::new(0.3, 0.0, 0.0);
            let plane = Surface::Plane { frame: Frame::new(q, n, Vec3::new(0.0, 1.0, 0.0)) };
            let reach = Reach::fixture(o + Vec3::new(0.3, 0.2, 0.5), 1.0);
            match plane_cylinder_section(&plane, &cyl, &reach, band) {
                Ok(PlaneCylinderSection::TiltedEllipse(c)) => {
                    // the parameter of the in-box point nearest the reach centre
                    let e = c.conic().unwrap();
                    for side in [1.0, -1.0] {
                        let x = 0.3 - 0.5 * tilt;
                        let p = o + Vec3::new(x, side * (1.0 - x * x).sqrt(), 0.5);
                        let t = e.azimuth(p).near(0.0);
                        let span = (t - 1e-3, t + 1e-3);
                        let rho = geom_brep::carrier_resolution::resolution(&c, span.0, span.1).unwrap();
                        let miss = (e.point_at(t) - p).norm();
                        println!("x0 {x0} tilt {tilt:e} side {side} a {:.3e} t {t:.4} miss {miss:.2e} rho {rho:.3e} {}", e.speed_hi(), if rho > 1e-9 / k { "UNRESOLVED" } else { "resolved" });
                    }
                }
                other => println!("x0 {x0} tilt {tilt:e} {:?}", other.map(|_| "other").err()),
            }
        }
    }
}
