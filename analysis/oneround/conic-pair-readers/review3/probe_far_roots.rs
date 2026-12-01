//! DELTA2 probe (E3): a far-centred, centre-held ellipse crossing a plane
//! shallowly at its seam vertex. The half-chord angle of its two roots
//! read by `Height::roots(0)` (what `Range::along` hands `harmonic_roots`
//! on the head) against `2·asin √(belly/2A)` formed from the belly
//! (what main's `Range::first_harmonic` handed it), in metres of arc.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]
use geom::{Conic, Ellipse, Frame};
use geom_core::{Point3, Vec3};
fn main() {
    for far in [1e3_f64, 1e4, 1e5, 1e6] {
        let e = Ellipse::new(Frame::new(Point3::new(-far, 0.3, 0.2), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)), far, 0.5 * far);
        let vertex = e.point_at(0.0);
        for tilt in [0.3_f64, 1.2] {
            let n = Vec3::new(tilt.cos(), 0.0, tilt.sin());
            for h in [1e-9, 1e-8, 1e-7, 1e-5] {
                let o = vertex - n * h; // the vertex stands h past the plane
                let height = e.height_along(o, n);
                let belly = e.belly_along(o, n);
                let [f, r] = height.roots(0.0);
                let half = 0.5 * (f - r).abs();
                let swing = height.swing();
                let want = 2.0 * (belly / (2.0 * swing)).sqrt().asin();
                let speed = 0.5 * far; // along v at the vertex
                println!("far {far:e} tilt {tilt} depth {h:e}: belly {belly:.6e}; half-chord by Height::roots {:.6e} m, by the belly {:.6e} m, apart {:.2e} m", half * speed, want * speed, (half - want).abs() * speed);
            }
        }
    }
}
