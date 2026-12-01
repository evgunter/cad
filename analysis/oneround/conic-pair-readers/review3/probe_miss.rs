//! DELTA2 probe (E2, E9): the plane 30ε above an arc-held section's own
//! plane. The plane door's verdict over a span beside the anchor, the
//! belly (the stored seam as it lies, exact at f64) and the height's own
//! extremes there.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]
use geom::{Conic, Curve3, Ellipse};
use geom_brep::curve_face::plane_crossing::plane_crossing_lane;
use geom_core::{Band, Point3, Tol, Vec3};
fn main() {
    let band = Band::linear(Tol::witness()).unwrap();
    let anchor = Point3::new(1.3, -0.7, 0.4);
    let axis = Vec3::new(0.5522240050794545, 0.3110026418424273, 0.7735153553621528);
    let toward = Vec3::new(0.6816514125372342, -0.702621773621506, -0.20414209516648582);
    for a in [1e3_f64, 1e6, 1e9] {
        let e = Ellipse::anchored(anchor, axis, toward, a, 0.3 * a);
        let n = e.axis();
        let c = Curve3::Ellipse(e);
        for side in [1.0, -1.0] {
            let o = e.point_at(0.0) + n * (side * 30.0 * band.zero());
            let belly = e.belly_along(o, n);
            let (lo, hi) = e.height_along(o, n).extremes();
            let half = 10.0 / (0.3 * a);
            let got = plane_crossing_lane(&c, -half, half, o, n, band);
            let s = format!("{got:?}");
            println!("eps {:e} a={a:e} plane {:+}·30ε: belly {belly:+.3e} (>0: the stored curve crosses), height extremes ({lo:+.3e}, {hi:+.3e}), u·axis {:+.2e}; door: {}", band.zero(), side, e.u_ref().dot(n), &s[..s.len().min(60)]);
        }
    }
}
