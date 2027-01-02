//! Review draw: a cone's apex on the partner (a node of the section) standing just outside
//! the region's ball, or just inside. args: kind(kc|kk) ; prints per depth and pose.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic)]
use geom::Surface;
use geom_brep::{ExtentBall, SectionRead, SsiLane};
use geom_core::{Band, Point3, Tol, Vec3};
fn main() {
    let t = Tol::witness();
    let band = Band::linear(t).unwrap();
    std::panic::set_hook(Box::new(|_| {}));
    let fr = |o: Point3<f64>, d: Vec3<f64>| { let d = d.normalize(); geom::Frame::new(o, d, d.orthonormal_basis().0) };
    let kk = std::env::args().nth(1).unwrap() == "kk";
    for (pi, dir) in [Vec3::new(1.0, 0.3, 0.2), Vec3::new(0.2, 1.0, 0.4), Vec3::new(0.9, -0.2, 1.1)].into_iter().enumerate() {
        let apex = Point3::new(0.5, 0.0, 0.0);
        let cone = Surface::Cone(geom::Cone::at_apex(fr(apex, dir), geom::ConeSlope::fixture_half_angle(0.5)));
        let partner = if kk { Surface::Cone(geom::Cone::at_apex(fr(Point3::new(0.0, 0.0, -1.0), Vec3::unit_z()), geom::ConeSlope::fixture_half_angle(0.5f64.atan()))) }
            else { Surface::Cylinder { frame: fr(Point3::new(0., 0., 0.), Vec3::unit_z()), radius: geom::Radius::fixture(0.5, t) } };
        for (ci, c) in [Point3::new(0.2, 0.3, 0.3), Point3::new(0.4, -0.3, 0.1), Point3::new(0.5, 0.05, -0.4)].into_iter().enumerate() {
            for depth in [-1e-1, -3e-2, -1e-2, -3e-3, -1e-3, -3e-4, -1e-4, -3e-5, 1e-4, 1e-3, 1e-2] {
                let ball = ExtentBall::fixture(c, (apex - c).norm() + depth);
                let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match geom_brep::pair_section(&cone, &partner, Some(ball), None::<geom_core::NoLane>, band) {
                    Err(e) => format!("read: {}", format!("{e:?}").chars().take(160).collect::<String>()),
                    Ok(SectionRead::Built(s)) => match s.carry(Some(SsiLane::marched()), band) {
                        Err(e) => format!("CARRY: {}", format!("{e:?}").chars().take(200).collect::<String>()),
                        Ok(cs) => format!("ok {} of {} nodes {}", cs.components().len(), s.counted().map_or(0, |c| c.len()), s.nodes().len()),
                    },
                    Ok(_) => "elsewhere".into(),
                })).unwrap_or_else(|e| format!("PANIC {}", e.downcast_ref::<String>().cloned().unwrap_or_default().chars().take(200).collect::<String>()));
                println!("pose {pi} ball {ci} depth {depth:e}: {out}");
            }
        }
    }
}
