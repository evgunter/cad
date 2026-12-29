//! **Two round bodies that touch along a ruling combine, however short one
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
use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{extruded, finished, sketch_at};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, BooleanOp, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// A post of radius `r` about `(cx, 0)` over `z`, its two seams at `phase` and
/// half a turn on.
fn post(cx: f64, r: f64, phase: f64, z: [f64; 2]) -> AtRestBody<f64> {
    let at = |t: f64| Point2::new(cx + r * t.cos(), r * t.sin());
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
/// tangent plane by `ε`.
fn heights(r: f64) -> [f64; 4] {
    [3.0, 1.0, 0.3, 0.05].map(|k| k * (2.0 * r * tol().eps()).sqrt())
}

/// **Two posts**, the short one at the long one's foot and part way up it, both
/// seams on the touch, one, or neither. Red where a pair of sectors speaks for a
/// ray that the other does not hold: an odd count of crossings, where both are
/// on it.
#[test]
fn a_short_post_beside_a_long_one_combines_at_every_height() {
    for r in [0.5, 0.05] {
        for h in heights(r) {
            for foot in [0.0, 0.4] {
                for (pa, pb) in [(0.0, 0.0), (0.0, FRAC_PI_2), (FRAC_PI_2, 0.0)] {
                    let long = post(-r, r, pa, [0.0, 1.0]);
                    let short = post(r, r, pb, [foot, foot + h]);
                    let area = PI * r * r;
                    // The height as the body holds it, off its rounded ends.
                    let volumes = [area, area * ((foot + h) - foot)];
                    let what = format!("r {r}, {h:e} high from {foot}, seams {pa}, {pb}");
                    touch(&what, &long, &short, volumes);
                }
            }
        }
    }
}

/// **A slice of a cone beside a post**, its one seam on the post's, widening
/// either way.
#[test]
fn a_short_slice_of_a_cone_beside_a_post_combines() {
    let r = 0.5;
    for h in heights(r) {
        for (lean, foot) in [(0.4, 0.4), (-0.4, 0.4), (0.4, 0.0)] {
            // The slice: `ρ` from `r` to `r + lean·h` over its height.
            let top = r + lean * h;
            let corners = [(0.0, 0.0), (r, 0.0), (top, h), (0.0, h)];
            let outline = ProfileLoop::polygon(corners.map(|(x, y)| Point2::new(x, y)));
            let outline = Profile::new(SketchPlane::xy(), vec![outline])
                .validate(tol())
                .unwrap();
            let axis = RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            };
            let slice = revolve(&outline, axis, Revolution::Full, tol()).unwrap();
            // Its seam onto `z` from `foot` up, its outward normal there `−x`.
            let o = Point3::origin();
            let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
            let turn = Affine3::rotation_about_axis(o, x, FRAC_PI_2)
                * Affine3::rotation_about_axis(o, y, PI)
                * Affine3::rotation_about_axis(o, z, lean.atan());
            let from = turn.transform_point(Point3::new(r, 0.0, 0.0));
            let place = Affine3::translation(Point3::new(0.0, 0.0, foot) - from) * turn;
            let place = geom_core::test_support::rigid(&place, tol());
            let slice = topo::transform_rigid(&slice.body, &place).unwrap();
            let slice = finished("a slice of a cone", slice, tol());
            let volume = PI * h * (r * r + r * top + top * top) / 3.0;
            let what = format!("{h:e} high, leaning {lean}, from {foot}");
            touch(&what, &post(-r, r, 0.0, [0.0, 1.0]), &slice, [PI * r * r, volume]);
        }
    }
}

/// **A post whose foot is cut on a slant**, over one that ends where the slant
/// crosses the touch: the slanted edge is the bound inside the other's corner,
/// and no divider is.
#[test]
fn a_post_cut_on_a_slant_over_another_combines() {
    for slope in [1.0, -1.0, 0.3] {
        let at = |y: f64| slope * y;
        let below = [(-2.0, -9.0), (2.0, -9.0), (2.0, at(2.0)), (-2.0, at(-2.0))];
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
