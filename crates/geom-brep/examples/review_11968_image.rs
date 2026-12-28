//! Review of PR 11968: the image of a long section under an elliptic wall's
//! stretch (`RoundWall::curve`), beside the points it is the image of.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    missing_docs
)]
use geom::{Frame, SectionAxes, Surface};
use geom_brep::{PlaneEllipticSection, Reach, RoundWall, plane_elliptic_section};
use geom_core::{Band, Point3, Tol, Vec3};
fn main() {
    let band = Band::linear(Tol::witness()).unwrap();
    let t = |x: f64, y: f64, z: f64| Vec3::new(x / 3.0, y / 3.0, z / 3.0);
    let f = Frame::new(
        Point3::new(-0.5, 4.0, 1.25),
        t(2.0, 2.0, 1.0),
        t(1.0, -2.0, 2.0),
    );
    println!("eps {:e}", Tol::witness().eps());
    for (a, b) in [(1.0, 1.00001), (2.0, 1.25), (0.75, 2.0), (3.0, 0.25)] {
        let wall = Surface::EllipticCylinder {
            frame: f,
            section: SectionAxes::fixture_at(a, b, Tol::witness()),
        };
        let round = RoundWall::of(&wall).unwrap();
        for c in [0.3f64, 0.03, 3e-3, 1e-3, 3e-4] {
            let (mut own, mut worst, mut none, mut wall_off, mut plane_off) =
                (0.0f64, (0.0f64, 0.0), 0, 0.0f64, 0.0f64);
            for i in 0..60 {
                let turn = 0.105 * f64::from(i);
                let s = (1.0 - c * c).sqrt();
                let n = f.axis() * c + (f.u_ref() * turn.cos() + f.v_ref() * turn.sin()) * s;
                let across = f.v_ref() * turn.cos() - f.u_ref() * turn.sin();
                let h = 0.4 * (a * turn.cos()).hypot(b * turn.sin());
                let plane = Surface::Plane {
                    frame: Frame::new(f.origin() + n * h, n, across),
                };
                let Ok(PlaneEllipticSection::Ellipse(e)) =
                    plane_elliptic_section(&plane, &wall, &Reach::fixture(f.origin(), 5.0), band)
                else {
                    continue;
                };
                let (x, y) = e.conic().unwrap().semi_axes();
                let Some(image) = round.curve(&e, band) else {
                    none += 1;
                    continue;
                };
                // The image plane's own normal, off two short vectors of the plane.
                let on = |v: Vec3<f64>| round.point(f.origin() + v) - round.point(f.origin());
                let mapped = on(n.cross(across)).cross(on(across)).normalize();
                for k in -10..=10 {
                    let at = f64::from(k) * 0.1 / x.max(y);
                    let p = e.eval(at);
                    own = own
                        .max(geom_brep::implicit_residual(&wall, p).abs())
                        .max(geom_brep::implicit_residual(&plane, p).abs());
                    let miss = (image.eval(at) - round.point(p)).norm();
                    wall_off = wall_off
                        .max(geom_brep::implicit_residual(&round.cylinder(), image.eval(at)).abs());
                    plane_off = plane_off.max((image.eval(at) - round.point(p)).dot(mapped).abs());
                    if miss > worst.0 {
                        worst = (miss, turn);
                    }
                }
            }
            println!(
                "({a}, {b}) c {c:e}: section off its surfaces {own:.1e}, its image off the points it images {:.1e} m (off the round wall {wall_off:.1e}, off the image plane {plane_off:.1e}; turn {}), no image {none} of 60",
                worst.0, worst.1
            );
        }
    }
}
