//! Review probe: the poses `a_cut_end_by_a_grazing_crossing_is_read_on_its_own_arc` pins otherwise on main.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic)]
use geom::Surface;
use geom_brep::{ExtentBall, SectionRead, SsiLane};
use geom_core::{Band, Point3, Tol, Vec3};
fn main() {
    let t = Tol::witness();
    let band = Band::linear(t).unwrap();
    let fr = |o: Point3<f64>, d: Vec3<f64>| { let d = d.normalize(); geom::Frame::new(o, d, d.orthonormal_basis().0) };
    let p = Point3::new;
    let cone = Surface::Cone(geom::Cone::at_apex(fr(p(0., 0., 0.), Vec3::unit_z()), geom::ConeSlope::fixture_half_angle(std::f64::consts::FRAC_PI_4)));
    let cyl = |o, d, r| Surface::Cylinder { frame: fr(o, d), radius: geom::Radius::fixture(r, t) };
    let rod = || cyl(p(0., 1.3, 1.), Vec3::unit_x(), 0.4);
    let mut rows: Vec<(String, Surface<f64>, ExtentBall<f64>)> = [0.86, 0.88, 0.8822, 0.8825, 0.88279, 0.88288, 0.8829].iter().map(|r| (format!("bite {r}"), rod(), ExtentBall::fixture(p(0., 1.3, 1.), *r))).collect();
    rows.push(("oblique rod".into(), cyl(p(0.1, 1.25, 1.05), Vec3::new(1., 0.25, -0.15), 0.42), ExtentBall::fixture(p(0.05, 1.2, 1.), 0.69579)));
    for (n, q, ball) in &rows { for (o, x, y) in [("", &cone, q), (" swapped", q, &cone)] {
        let s = match geom_brep::pair_section(x, y, Some(*ball), None::<geom_core::NoLane>, band) {
            Err(e) => format!("READ in band: {}", format!("{e:?}").chars().take(90).collect::<String>()),
            Ok(SectionRead::Built(s)) => match s.carry(Some(SsiLane::marched()), band) { Ok(c) => format!("CARRIED {}", c.components().len()), Err(e) => format!("carry: {}", format!("{e:?}").chars().take(120).collect::<String>()) },
            Ok(_) => "elsewhere".into() };
        println!("{n}{o}: {s}");
    } }
}
