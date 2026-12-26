//! **A cut that leaves a pinned loft's wall more than four sides measures
//! it.** A corner that two sections share is one point of the loft, so each
//! wall beside it has a collapsed side in its chart: the wall's loop steps
//! from one rim to the other along it with no edge there. Whole, such a
//! wall is a rectangle of its chart. Cut across a rim, or holding a hole,
//! it is the trimmed lane's, whose walk takes the step as a chord of its
//! own (`topo`'s `props::quad_lane`, `along_a_collapsed_side`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Tol};
use sweep::test_support::{brick, finished, pinned_square, rigid_places, turn_about};
use topo::AtRestBody;

/// The angle between the two sections.
const ANGLE: f64 = 0.5;

/// How far the wall over `y = −1` falls below that plane per unit of
/// height. Seen from the pinned corner, its point at `s` along the bottom
/// rim and `v` up the loft is `s·(1 − vD, −vD, vE)`, `D = (1 − cos θ)/2`
/// and `E = sin θ/√2` (Rodrigues about `(1, −1, 0)/√2`): the plane
/// `y = −(D/E)·z`.
fn lean() -> f64 {
    let (sin, cos) = ANGLE.sin_cos();
    (1.0 - cos) / 2.0 / (sin / core::f64::consts::SQRT_2)
}

/// The volume between the square `[−1, 1]²` and its image: the integral of
/// the Jacobian of `(a, b, v) ↦ (a, b, 0) + v·M(a, b, 0)` from the corner,
/// `M = R − 1`, over `[0, 2]² × [0, 1]`, by the product of two-point Gauss
/// rules, exact on a polynomial of degree three in each variable.
fn whole() -> f64 {
    let (sin, cos) = ANGLE.sin_cos();
    let (d, e) = ((1.0 - cos) / 2.0, sin / core::f64::consts::SQRT_2);
    // `R` on a vector of the plane, less the vector.
    let moved = |a: f64, b: f64| [-d * a - d * b, -d * a - d * b, e * (a + b)];
    let det = |x: [f64; 3], y: [f64; 3], z: [f64; 3]| {
        x[0] * (y[1] * z[2] - y[2] * z[1]) - x[1] * (y[0] * z[2] - y[2] * z[0])
            + x[2] * (y[0] * z[1] - y[1] * z[0])
    };
    let nodes = [-1.0, 1.0].map(|s| 0.5 + s * 0.5 / 3f64.sqrt());
    let mut sum = 0.0;
    for a in nodes {
        for b in nodes {
            for v in nodes {
                let (ma, mb) = (moved(1.0, 0.0), moved(0.0, 1.0));
                let along = |e: [f64; 3], m: [f64; 3]| core::array::from_fn(|k| e[k] + v * m[k]);
                sum += det(
                    along([1.0, 0.0, 0.0], ma),
                    along([0.0, 1.0, 0.0], mb),
                    moved(2.0 * a, 2.0 * b),
                );
            }
        }
    }
    // Eight nodes of weight an eighth, over a base of area four.
    4.0 * sum / 8.0
}

/// The whole loft's area. Its four walls are planes too, each a section's
/// edge run along `n = (−D, −D, E)` as far as `s = a + b` at the edge's
/// point: `√(D² + E²)·∫ s`, which is 2, 2, 6 and 6 over the four edges. Each
/// cap is 4.
fn whole_area() -> f64 {
    let (sin, cos) = ANGLE.sin_cos();
    8.0 + 16.0 * ((1.0 - cos) / 2.0).hypot(sin / core::f64::consts::SQRT_2)
}

/// `run`'s body measures `volume` and `area`, inside half-widths the
/// resolution met.
fn holds(
    what: &str,
    run: Result<topo::BooleanResult<f64>, topo::BooleanError>,
    (volume, area): (f64, f64),
) {
    let tol = Tol::witness();
    let run = run.unwrap_or_else(|e| panic!("{what} builds: {e:?}"));
    let body = &run.body().expect("never empty").body;
    let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the body measures")
        .met()
        .unwrap_or_else(|e| panic!("{what}: the measure settles: {e:?}"));
    assert!(
        (got.volume - volume).abs() <= got.volume_pad + 1e-13,
        "{what}: the volume {} ± {:e} against {volume}",
        got.volume,
        got.volume_pad
    );
    assert!(
        (got.surface_area - area).abs() <= got.area_pad + 1e-13,
        "{what}: the area {} ± {:e} against {area}",
        got.surface_area,
        got.area_pad
    );
}

/// **A notch across the wall's bottom rim, and a window in the wall**, each
/// taken out of the loft and each brick joined to it, at the closed forms.
///
/// Red against: the step along the collapsed side read as one vertex, whose
/// bracket is then the side's whole length, and the half-width a tenth of
/// the volume at every round; and, by the area, the chart's region beyond
/// the step measured in the wall's place, which a flat wall's volume does
/// not tell from the wall.
#[test]
fn a_notch_and_a_window_in_a_pinned_corners_wall_hold_their_volumes() {
    let tol = Tol::witness();
    let turned = turn_about([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], ANGLE);
    let loft: AtRestBody<f64> = sweep::loft_body::<f64>(
        &[pinned_square(), pinned_square()],
        &rigid_places(&[Affine3::identity(), turned], tol),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .expect("the loft builds")
    .body;
    // `x × y × z`, the part of each inside: from the wall, `y = −1 −
    // lean·z`, to `y = −0.7`.
    for (what, x, z) in [
        ("the notch", (-0.3, 0.4), (-0.5, 0.1)),
        ("the window", (0.3, 0.5), (0.12, 0.2)),
    ] {
        let tool = finished(what, brick::<f64>(x, (-1.5, -0.7), z, tol), tol);
        let z0: f64 = f64::max(z.0, 0.0);
        let inside = (x.1 - x.0) * (0.3 * (z.1 - z0) + lean() * (z.1 * z.1 - z0 * z0) / 2.0);
        let (dx, dy, dz) = (x.1 - x.0, 0.8, z.1 - z.0);
        let own = dx * dy * dz;
        // Of the loft's boundary the brick takes its part of the wall and,
        // where it reaches below, of the bottom cap; and the loft holds of
        // the brick's the face over `y = −0.7`, the two across `x` and the
        // two across `z`, the lower where it stands above the cap.
        let wall = dx * (z.1 - z0) * lean().hypot(1.0);
        let depth = |z: f64| dx * (0.3 + lean() * z);
        let below = z.0 < 0.0;
        let taken = wall + if below { depth(0.0) } else { 0.0 };
        let held =
            dx * (z.1 - z0) + 2.0 * inside / dx + depth(z.1) + if below { 0.0 } else { depth(z.0) };
        let tool_area = 2.0 * (dx * dy + dy * dz + dz * dx);
        holds(
            &format!("the loft less {what}"),
            topo::subtract(&loft, &tool, tol),
            (whole() - inside, whole_area() - taken + held),
        );
        holds(
            &format!("the loft and {what}'s brick"),
            topo::union(&loft, &tool, tol),
            (
                whole() + own - inside,
                whole_area() - taken + tool_area - held,
            ),
        );
    }
}
