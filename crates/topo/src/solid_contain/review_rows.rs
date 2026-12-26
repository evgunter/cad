//! Points beside a long bar's edges, whose rays run nearly along them:
//! read against the bar's segments, which cast no ray; and points outside a
//! prism whose rays pass within the band of an edge they run nearly along.

#![allow(clippy::unwrap_used)]

use super::*;
use crate::test_support_fixtures::{FaceGeometry, prism_ops};
use geom_core::Tol;

const L: [(f64, f64); 6] = [
    (0.0, 0.0),
    (0.02, 0.0),
    (0.02, 0.01),
    (0.008, 0.01),
    (0.008, 0.024),
    (0.0, 0.024),
];

/// The same, a metre wide.
const L_WIDE: [(f64, f64); 6] = [
    (0.0, 0.0),
    (1.0, 0.0),
    (1.0, 0.5),
    (0.4, 0.5),
    (0.4, 1.2),
    (0.0, 1.2),
];

/// Whether `(x, y)` lies in the L, and how far from its boundary.
fn in_section(x: f64, y: f64) -> (bool, f64) {
    let within = |a: f64, lo: f64, hi: f64| lo < a && a < hi;
    let inside = (within(x, 0.0, 0.02) && within(y, 0.0, 0.01))
        || (within(x, 0.0, 0.008) && within(y, 0.0, 0.024));
    let off = (0..L.len()).fold(f64::INFINITY, |least, i| {
        let ((ax, ay), (bx, by)) = (L[i], L[(i + 1) % L.len()]);
        let (ex, ey) = (bx - ax, by - ay);
        let t = (((x - ax) * ex + (y - ay) * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
        least.min((ax + t * ex - x).hypot(ay + t * ey - y))
    });
    (inside, off)
}

/// **A point beside a long bar's edge reads its own side, inside the bar
/// and out**, the first ray leaning off the edge by the angles at which the
/// gap's rounding is some bands wide.
///
/// Red where the edge is met on the lower end of the lines' gap alone, both
/// ways: `In` outside the bar, and `Out` inside it (at ε 1e-9; at the least
/// ε these leans are not the bad ones).
#[test]
fn a_point_beside_a_long_bars_edge_reads_its_side_inside_and_out() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut rng = test_utils::fuzz::start("beside_a_long_bars_edge");
    let long = 50.0;
    let (mut asked, mut wrong) = (0, [0; 2]);
    for _ in 0..test_utils::fuzz::scaled(60) {
        let mut lean = || rng.log_uniform(1e-18 / eps, 1e-15 / eps) * [-1.0, 1.0][rng.below(2)];
        let (a, b) = (lean(), lean());
        // The bar runs along `x`, sheared by the leans: every plane stays one.
        let mut body = Body::<f64>::new();
        prism_ops(
            &mut body,
            &L,
            (0.0, long),
            |x, y, z| Point3::new(z, x + a * z, y + b * z),
            FaceGeometry::Certified,
            tol,
        );
        let sel = SolidFaces::of_body(&body).unwrap();
        for _ in 0..60 {
            let (x, y) = L[rng.below(L.len())];
            let (off, about) = (
                rng.range(11.0, 200.0) * eps,
                rng.range(0.0, core::f64::consts::TAU),
            );
            let along = rng.range(-long, long);
            // Beside the edge where the ray comes to it, not at its start.
            let to = rng.range(along.max(0.0), long);
            let q = Point3::new(
                along,
                x + a * to + off * about.cos(),
                y + b * to + off * about.sin(),
            );
            let (section, clear) = in_section(q.y - a * along, q.z - b * along);
            let caps = along.abs().min((long - along).abs());
            if clear < 11.0 * eps || caps < 11.0 * eps {
                continue;
            }
            asked += 1;
            let inside = section && along > 0.0;
            match point_in_solid_faces(&sel, q, band, tol) {
                Ok(SolidContainment::In) if !inside => wrong[0] += 1,
                Ok(SolidContainment::Out) if inside => wrong[1] += 1,
                _ => {}
            }
        }
    }
    println!(
        "asked {asked}, In for Out {}, Out for In {}",
        wrong[0], wrong[1]
    );
    assert_eq!(wrong, [0, 0], "of {asked} ({})", test_utils::fuzz::replay());
}

/// **A ray within the band of an edge it runs nearly along reads no side
/// off the edges beside it**: from a point outside, behind the prism's end,
/// the prism is still outside. Such an edge and one it shares a face with
/// are both met, a wedge; where the one nearly along the ray is passed over,
/// the other counts half a crossing for each of its faces alone.
///
/// Red where an edge is passed on its gap's upper end (at each ε), and where
/// one that straddles the ray's start is dropped and not marked (at the
/// least ε, whose shallow leans enclose the closest point that widely).
#[test]
fn a_ray_in_the_band_of_an_edge_it_runs_nearly_along_reads_outside() {
    const WEDGE: [(f64, f64); 3] = [(0.0, 0.0), (1.0, 0.0), (0.75, 0.625)];
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut rng = test_utils::fuzz::start("in_the_band_of_an_edge_nearly_along");
    let (mut asked, mut wrong) = (0, 0);
    for k in 0..test_utils::fuzz::scaled(80) {
        let profile: &[(f64, f64)] = if k % 2 == 0 { &L_WIDE } else { &WEDGE };
        // From the shallowest lean the prism's planes are crossed at: to a
        // hundred times it, or to where the gap's rounding is a band wide.
        let shallow = 1e3 * eps;
        let most = if k % 4 < 2 {
            shallow
        } else {
            shallow.max(1e-15 / eps)
        };
        let mut lean = || rng.log_uniform(12.0 * eps, most) * [-1.0, 1.0][rng.below(2)];
        let (a, b) = (lean(), lean());
        let mut body = Body::<f64>::new();
        prism_ops(
            &mut body,
            profile,
            (0.0, 1.0),
            |x, y, z| Point3::new(z, x + a * z, y + b * z),
            FaceGeometry::Certified,
            tol,
        );
        let sel = SolidFaces::of_body(&body).unwrap();
        for _ in 0..40 {
            let (x, y) = profile[rng.below(profile.len())];
            let to = rng.range(0.0, 1.0);
            let (off, about) = (
                rng.range(0.0, 10.0) * eps,
                rng.range(0.0, core::f64::consts::TAU),
            );
            let q = Point3::new(
                to - rng.range(1.1, 3.0),
                x + a * to + off * about.cos(),
                y + b * to + off * about.sin(),
            );
            asked += 1;
            wrong += usize::from(matches!(
                point_in_solid_faces(&sel, q, band, tol),
                Ok(SolidContainment::In | SolidContainment::OnBoundary)
            ));
        }
    }
    println!("asked {asked}, wrong {wrong}");
    assert_eq!(wrong, 0, "of {asked} ({})", test_utils::fuzz::replay());
}
