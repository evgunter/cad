//! **A loop 10 to 15 ε thin extrudes, and an operation on the body never
//! ends as the kernel's own defect.** Two arcs over one chord, an arc and
//! its chord, three arcs and a small square: each is a legal profile by
//! its gaps (`profile`'s `a_thin_loop_is_read_by_its_gaps`), however small
//! its area over its perimeter, and which way it turns is read wherever no
//! movement by ε could reverse it (`topo`'s `loop_winding::turn`).
//!
//! Red under: a turn held to the band by its area over its perimeter, by
//! which these loops are undecided.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Arc2, KERNEL_DEFECT_ENDING, Point2, Tol};
use profile::{Profile, ProfileLoop, RawLoop as _, Segment, SketchPlane, test_support::bulge_loop};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, extrude};

fn tol() -> Tol {
    Tol::witness()
}

/// Out along the arc of bulge `b` over the chord `c`, and back along one
/// that bows `gap` further.
fn lens(c: f64, b: f64, gap: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(0.0, 0.0), -b),
        (Point2::new(c, 0.0), b + 2.0 * gap / c),
    ])
}

/// Out along the unit circle, `half` either side of angle 0, and back on
/// two arcs tangent to it at those ends, which meet `gap` outside it.
fn three_arcs(half: f64, gap: f64) -> ProfileLoop<f64> {
    type Rim = (Point2<f64>, f64);
    let on = |angle: f64| Point2::new(angle.cos(), angle.sin());
    let unit: Rim = (Point2::new(0.0, 0.0), 1.0);
    let corner = Point2::new(1.0 + gap, 0.0);
    // The circle through `corner` tangent to the unit circle at `q`.
    let along = |q: Point2<f64>| -> Rim {
        let v = corner - q;
        let radius = -v.dot(v) / (2.0 * v.dot(q - unit.0));
        (
            Point2::new(q.x * (1.0 - radius), q.y * (1.0 - radius)),
            radius,
        )
    };
    let run = |(centre, radius): Rim, from: Point2<f64>, to: Point2<f64>| {
        let (u, v) = (from - centre, to - centre);
        Segment::Arc(Arc2 {
            centre,
            radius,
            sweep: u.perp_dot(v).atan2(u.dot(v)),
        })
    };
    let (start, end) = (on(-half), on(half));
    ProfileLoop::new([
        (start, run(unit, start, end)),
        (end, run(along(end), end, corner)),
        (corner, run(along(start), corner, start)),
    ])
}

fn square(side: f64) -> ProfileLoop<f64> {
    let at = [
        (0.5, 0.0),
        (0.5 + side, 0.0),
        (0.5 + side, side),
        (0.5, side),
    ];
    bulge_loop(at.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect())
}

/// **Each thin prism builds, and so does every operation on it** with a
/// bar across its middle.
#[test]
fn a_loop_a_few_eps_thin_is_extruded_and_cut() {
    let eps = tol().eps();
    let bar = finished(
        "the bar",
        sweep::test_support::brick::<f64>((-1.0, 2.0), (-1.0, 1.0), (0.4, 0.6), tol()),
        tol(),
    );
    // Short, so the arc's radius (10⁶ε) keeps its rounding below ε.
    let chord = 1e4 * eps;
    // Short, so the arcs' circles cross within ε of the ends they share:
    // that crossing stands off by rounding over the arcs' angle there.
    let bowed = (1e8 * eps).min(1.0);
    // Long enough for the arcs to bow past the band, short enough that
    // their circles stay apart by a multiple of ε.
    let half = (5e4 * eps).cbrt().clamp(0.02, 0.05);
    let mut refused = Vec::new();
    for by in [10.5, 12.0, 14.9] {
        let gap = by * eps;
        for (what, outline) in [
            ("two arcs", lens(bowed, 0.5, gap)),
            ("an arc and its chord", lens(chord, 0.0, gap)),
            ("three arcs", three_arcs(half, gap)),
            ("a square", square(gap)),
        ] {
            let what = format!("{what}, {by}ε");
            let depth = Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Along,
            };
            let valid = Profile::new(SketchPlane::xy(), vec![outline])
                .validate(tol())
                .unwrap_or_else(|e| panic!("{what}: no profile: {e}"));
            let built =
                extrude(&valid, depth, tol()).unwrap_or_else(|e| panic!("{what}: no extrude: {e}"));
            let thin = finished(&what, built.body.into_body(), tol());
            for (op, out) in [
                ("less the bar", topo::subtract(&thin, &bar, tol())),
                ("within the bar", topo::intersect(&thin, &bar, tol())),
                ("with the bar", topo::union(&thin, &bar, tol())),
                ("out of the bar", topo::subtract(&bar, &thin, tol())),
            ] {
                if let Err(e) = out {
                    let said = e.to_string();
                    assert!(!said.contains(KERNEL_DEFECT_ENDING), "{what} {op}: {said}");
                    refused.push(format!("{what} {op}: {said}"));
                }
            }
        }
    }
    assert!(refused.is_empty(), "{refused:#?}");
}
