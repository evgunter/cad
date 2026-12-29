//! **Two round posts that touch along a ruling combine, however short one
//! is.** Both have an edge on the touch. The short one's ends meet the long
//! one's wall inside it, where the wall is divided at a place the kernel picks,
//! so the two walls' sectors there can overlap off the touch alone, each
//! reaching its line by the opposite ray. An edge along either ray is not on
//! the other's wall, and none of it is a crossing. Below a height of about
//! `√(2rε)` the wall leaves its tangent plane by less than `ε` over the whole
//! height, and a side read against it ties.
//!
//! The interiors are disjoint, so `∪` is the two volumes summed, `∩` is empty
//! and each difference is its minuend.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{extruded, finished, sketch_at};
use topo::{AtRestBody, BooleanOp, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// A post of radius `r` about `(cx, 2.5)` over `z`, its two seams at `phase` and
/// half a turn on.
fn post(cx: f64, r: f64, phase: f64, z: [f64; 2]) -> AtRestBody<f64> {
    let at = |t: f64| Point2::new(cx + r * t.cos(), 2.5 + r * t.sin());
    let circle = bulge_loop(vec![(at(phase), 1.0), (at(phase + PI), 1.0)]);
    finished(
        "a post",
        extruded(sketch_at(z[0]), vec![circle], z[1] - z[0], tol()),
        tol(),
    )
}

/// Every op of `a` and `b`, which only touch, in both orders, against their
/// volumes, each body's to its own.
fn touch(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, [va, vb]: [f64; 2]) {
    let ops = [
        ("A ∪ B", BooleanOp::Union, a, b, va + vb),
        ("B ∪ A", BooleanOp::Union, b, a, va + vb),
        ("A ∖ B", BooleanOp::Subtract, a, b, va),
        ("B ∖ A", BooleanOp::Subtract, b, a, vb),
        ("A ∩ B", BooleanOp::Intersect, a, b, 0.0),
        ("B ∩ A", BooleanOp::Intersect, b, a, 0.0),
    ];
    for (op, how, x, y, want) in ops {
        let out = topo::boolean_op_with(how, x, y, topo::SweepStrategy::Realized, tol());
        let body = match out {
            Ok(BooleanResult::Empty) => {
                assert!(want == 0.0, "{what}, {op}: empty, want {want}");
                continue;
            }
            Ok(BooleanResult::Body(body)) => body,
            Err(e) => panic!("{what}, {op}: refused {e:?}"),
        };
        let got = topo::test_support::pinned_volume("the answer", &body.body, tol()).volume;
        assert!(
            (got - want).abs() <= 1e-9 * want,
            "{what}, {op}: {got}, want {want}"
        );
        let solids = if how == BooleanOp::Union { 2 } else { 1 };
        assert_eq!(body.body.solids().count(), solids, "{what}, {op}");
    }
}

/// Heights about `√(2rε)`, where a wall of radius `r` starts to leave its
/// tangent plane by `ε`, each a power of two, which places both ends exactly.
/// Between the first two the least `ε` has heights at which a division of the
/// long wall is refused in band, its new edge's description left undecided by
/// its rounding.
fn heights(r: f64) -> [f64; 4] {
    [30.0, 1.0, 0.3, 0.08].map(|k| (k * (2.0 * r * tol().eps()).sqrt()).log2().round().exp2())
}

/// **Two posts** of radius `r`, one a unit up from the other's foot and `down`
/// below it, the other `h` tall, their seams at these phases.
fn posts(r: f64, h: f64, down: f64, [pa, pb]: [f64; 2]) {
    let long = post(1.0 - r, r, pa, [-down, 1.0]);
    let short = post(1.0 + r, r, pb, [0.0, h]);
    let area = PI * r * r;
    let what = format!("r {r}, {h:e} high, the long one {down} below, seams {pa}, {pb}");
    touch(&what, &long, &short, [area * (1.0 + down), area * h]);
}

/// The pose of [`a_short_post_beside_a_long_one_combines_at_every_height`] whose
/// walls bend by about `ε` over the short one, both seams on the touch.
#[test]
fn a_short_post_beside_a_long_one_combines() {
    posts(0.5, heights(0.5)[1], 0.0, [0.0, 0.0]);
}

/// **The short one at the long one's foot and part way up it**, both seams on
/// the touch, or one. Red where a pair of sectors speaks for a ray that the
/// other does not hold: an odd count of crossings, where both are on it.
#[test]
fn a_short_post_beside_a_long_one_combines_at_every_height() {
    for r in [0.5, 0.0625] {
        for h in heights(r) {
            for down in [0.0, 1.0] {
                for seams in [[0.0, 0.0], [0.0, FRAC_PI_2], [FRAC_PI_2, 0.0]] {
                    posts(r, h, down, seams);
                }
            }
        }
    }
}

/// **A post whose foot is cut on a slant**, over one that ends where the slant
/// crosses the touch: the slanted edge is the bound inside the other's corner,
/// and no divider is.
#[test]
fn a_post_cut_on_a_slant_over_another_combines() {
    for slope in [1.0, -1.0, 0.3] {
        let at = |y: f64| slope * (y - 2.5);
        let below = [(0.5, -9.0), (4.5, -9.0), (4.5, at(4.5)), (0.5, at(0.5))];
        let below = ProfileLoop::polygon(below.map(|(y, z)| Point2::new(y, z)));
        let side = SketchPlane::yz();
        let cut = finished("a cut", extruded(side, vec![below], 4.0, tol()), tol());
        for (pa, pb) in [(0.0, 0.0), (FRAC_PI_2, 0.0)] {
            // The plane passes the post's axis at `z = 0`, so half of it is left.
            let whole = post(1.0, 0.5, pa, [-3.0, 3.0]);
            let Ok(BooleanResult::Body(over)) = topo::subtract(&whole, &cut, tol()) else {
                panic!("the slant cut");
            };
            let area = PI * 0.25;
            for (z, height) in [([-1.0, 0.0], 1.0), ([0.0, 1.0], 1.0)] {
                let what = format!("slope {slope}, seams {pa}, {pb}, the other over {z:?}");
                let other = post(2.0, 0.5, pb, z);
                touch(&what, &over.body, &other, [area * 3.0, area * height]);
            }
        }
    }
}
