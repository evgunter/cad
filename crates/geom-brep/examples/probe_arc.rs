#![allow(clippy::all, clippy::pedantic)]
use geom::Surface;
use geom_brep::{ExtentBall, SectionRead, SsiLane};
use geom_core::{Band, Point3, Tol, Vec3};
fn main() {
    let eps = 1e-9;
    let band = Band::new(eps, 1e-8).unwrap();
    let frame = |o: Point3<f64>, a: Vec3<f64>| { let a = a.normalize(); geom::Frame::new(o, a, a.orthonormal_basis().0) };
    let nn = Vec3::new(0.3, -0.5, 0.8).normalize();
    let h = nn.cross(Vec3::unit_x()).normalize();
    let k = nn.cross(h);
    let x = Point3::new(0.2, 0.1, -0.3);
    for (al, w, rad, l1) in [(0.785, 0.9, 0.2, 0.7), (0.4636, 1.2, 0.2, 1.1), (0.3, 1.5, 0.15, 1.5), (1.2, 1.2, 0.2, 0.7)] { for gap in [0.4, -0.4] {
        let a = Surface::Cone { frame: frame(x - h * l1, h * f64::cos(al) - nn * f64::sin(al)), half_angle: geom::HalfAngle::fixture(al) };
        let b = Surface::Cylinder { frame: frame(x + nn * (gap * eps) - nn * rad, h * f64::cos(w) + k * f64::sin(w)), radius: geom::Radius::fixture(rad, Tol::witness()) };
        for (o, (f, g)) in [(&a, &b), (&b, &a)].into_iter().enumerate() {
            let name = format!("al={al} w={w} gap={gap} o{o}");
            let sec = match geom_brep::pair_section(f, g, Some(ExtentBall::fixture(x, 1.2)), None::<geom_core::NoLane>, band) { Ok(SectionRead::Built(s)) => s, e => { println!("! {name} {:.120}", format!("{e:?}")); continue } };
            for n in sec.nodes() { println!("N {name} {:e} {:e} {:e} res {:e} {:e}", n.point.x, n.point.y, n.point.z, geom_brep::implicit_residual(&a, n.point), geom_brep::implicit_residual(&b, n.point)); }
            let c = match sec.carry(Some(SsiLane::marched()), band) { Ok(c) => c, Err(e) => { println!("! {name} carry {:.160}", format!("{e:?}")); continue } };
            for (j, c) in c.components().iter().enumerate() {
                let (t0, t1) = c.span();
                for i in 0..=2000 { let u = i as f64 / 2000.0; let p = c.carrier().eval(t0 + (t1 - t0) * u);
                    println!("P {name} {j} {i} {:e} {:e} {:e} {:e} {:e}", p.x, p.y, p.z, geom_brep::implicit_residual(&a, p), geom_brep::implicit_residual(&b, p)); }
            }
        }
    }}
}
