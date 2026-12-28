//! How far a point is from a spheroid, for the unit tests' certificate rows
//! (`src/cert.rs`) and the suites' `dist_to_surface` alike.

use geom_core::Point3;

/// The distance from the spheroid of radii `a` and `c` about the origin and
/// `z` to `p`: the meridian ellipse's, on `p`'s own half-plane.
pub fn distance_to_a_spheroid(a: f64, c: f64, p: Point3<f64>) -> f64 {
    let (rho, z) = (p.x.hypot(p.y), p.z.abs());
    if a >= c {
        to_an_ellipse((a, c), (rho, z))
    } else {
        to_an_ellipse((c, a), (z, rho))
    }
}

/// The distance from the ellipse of semi-axes `l ≥ m` to a point `(x, y)` of
/// its first quadrant. Its foot is `(l²x/(m²s + l² − m²), y/s)` at the
/// greatest root `s` of the ellipse's equation at that point, a convex
/// function falling to the root from the start here, so Newton's steps rise
/// to it.
fn to_an_ellipse((l, m): (f64, f64), (x, y): (f64, f64)) -> f64 {
    let k = (l / m).powi(2);
    let (p, q) = (k * x / l, y / m);
    let mut s = q.max(p - (k - 1.0));
    if s <= 0.0 {
        // On the long axis between the evolute's cusps: the feet are the
        // pair either side of it.
        let foot = if k > 1.0 { k * x / (k - 1.0) } else { 0.0 };
        return (foot - x).hypot(m * (1.0 - (foot / l).powi(2)).max(0.0).sqrt());
    }
    for _ in 0..100 {
        let (f, g) = (p / (s + (k - 1.0)), q / s);
        let slope = 2.0 * (f.powi(2) / (s + (k - 1.0)) + g.powi(2) / s);
        let next = s + (f.powi(2) + g.powi(2) - 1.0) / slope;
        if next.partial_cmp(&s) != Some(core::cmp::Ordering::Greater) {
            break;
        }
        s = next;
    }
    (k * x / (s + (k - 1.0)) - x).hypot(y / s - y)
}
