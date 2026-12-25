//! Review of PR 10976: `foot`'s distance taken as a floor, as
//! `boolean::carrier_touch::Walk::walk` takes it, on a wall 20 : 1. A line
//! runs across the wall's middle and crosses it twice, at `y = ±1`. The walk
//! reads the line's one piece as clear where the lower end of `piece_range`
//! stands past the band.
#![allow(clippy::all, clippy::unwrap_used, missing_docs)]
use geom::{SectionAxes, Surface};
use geom_brep::curve_face::carrier_distance::{MedialDistance, foot, piece_curl, piece_range, reach, slope_along};
use geom_core::{Point3, Tol, Vec3};

fn main() {
    let tol = Tol::witness();
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for (a, b) in [(1.5, 1.0), (5.76, 1.0), (20.0, 1.0)] {
        let wall: Surface<f64> = Surface::EllipticCylinder { frame, section: SectionAxes::fixture(a, b, tol) };
        let Some(rho @ MedialDistance::Bounded(r)) = reach(&wall) else { unreachable!() };
        for x in [0.02 * a, 0.2 * a, 0.5 * a] {
            let (mid, ell) = (Point3::new(x, 1e-4, 0.5), 1.5 * b);
            let (dist, _, n) = foot(&wall, mid).unwrap();
            let truth = (0..400_000).map(|i| { let t = f64::from(i) * 1.570_796_326_8e-5; (a * t.cos() - x).hypot(b * t.sin() - 1e-4) }).fold(f64::MAX, f64::min);
            let curl = piece_curl(rho, 0.0, dist, ell, |gap| gap > 10.0 * tol.eps());
            let (lo, _) = piece_range(dist, slope_along(n, Vec3::unit_y()), ell, curl);
            println!("{a} : {b}, reach {r:.4}, at ({x:.3}, 0): foot says {dist:.4}, the wall is {truth:.4} off; a piece {ell} to each side reads {} (floor {lo:.3}), and crosses the wall twice", if lo > 10.0 * tol.eps() { "CLEAR" } else { "not clear" });
        }
    }
}
