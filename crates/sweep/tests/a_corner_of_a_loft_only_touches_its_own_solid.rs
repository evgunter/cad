//! **A solid that touches itself at a corner of a loft is sound, and passes
//! with the op's own records** (tier 3′): a pocket's corner on a pocket, a
//! pocket's corner on the bottom, and a joined solid's corner on another
//! corner of it. The rising edge at the corner is a spline between two
//! spline walls, and is a row of each one's net, which says its direction
//! whether the walls cross there or run smoothly into each other
//! (`topo`'s `link/README.md`, "A spline edge's direction").
//!
//! Red where such an edge is given no direction (undecided).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::RawLoop;
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, prism_at, stacked_at};
use topo::{AtRestBody, BooleanBody, BooleanError, BooleanResult};

/// The box `x × y` over the heights `z`, its middle section moved by `sway`,
/// so that its walls are splines and its rising edges bent ones.
fn loft((x, y): ((f64, f64), (f64, f64)), z: [f64; 3], sway: f64, tol: Tol) -> AtRestBody<f64> {
    let sections: Vec<sweep::Section> = [0.0, sway, 0.0]
        .into_iter()
        .map(|dx| {
            vec![RawLoop::polygon(
                [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
                    .map(|(x, y)| Point2::new(x + dx, y + dx * 0.5)),
            )]
        })
        .collect();
    let match_by = sweep::LoftMatch::InOrder;
    let built = sweep::loft_body::<f64>(&sections, &stacked_at(&z), &match_by, 2, tol);
    finished("a loft", built.unwrap().body.into_body(), tol)
}

fn cuboid(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> AtRestBody<f64> {
    finished("a brick", brick::<f64>(x, y, z, tol), tol)
}

/// The op's body.
fn built(what: &str, got: Result<BooleanResult<f64>, BooleanError>) -> BooleanBody<f64> {
    match got {
        Ok(BooleanResult::Body(b)) => b,
        other => panic!("{what}: {other:?}"),
    }
}

/// Holds that `b` is one solid with a touch on record that passes tier 3′.
fn only_touches(what: &str, b: &BooleanBody<f64>, tol: Tol) {
    assert_eq!(b.body.solids().count(), 1, "{what}: one solid");
    assert!(!b.contacts().is_empty(), "{what}: the touch is on record");
    let read = topo::validate_pseudomanifold(&b.body, b.contacts(), tol);
    assert!(read.is_ok(), "{what}: {read:?}");
}

const SWAYS: [f64; 2] = [0.0, 0.1];

/// Two pockets of one block, a loft's from the top and a brick's from the
/// bottom, that meet at one corner of each.
#[test]
fn a_block_less_a_loft_and_a_brick_that_meet_at_a_corner() {
    let tol = Tol::witness();
    let block = cuboid((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol);
    let from_below = cuboid((-1.0, 0.0), (-1.0, 0.0), (-0.5, 0.5), tol);
    for sway in SWAYS {
        let pocket = loft(((0.0, 0.7), (0.0, 0.7)), [0.5, 1.0, 1.5], sway, tol);
        let one = built("the pocket", topo::subtract(&block, &pocket, tol));
        let both = built("both", topo::subtract(&one.body, &from_below, tol));
        only_touches(&format!("sway {sway}"), &both, tol);
    }
}

/// A pocket whose lowest point, a corner, is on the block's bottom.
#[test]
fn a_block_less_a_loft_that_stands_on_its_corner() {
    let tol = Tol::witness();
    let block = cuboid((-3.0, 3.0), (-3.0, 3.0), (0.0, 1.0), tol);
    let across = Vec3::new(1.0, -1.0, 0.0).normalize();
    let tip = Affine3::rotation_about_axis(Point3::origin(), across, 0.5);
    let tip = geom_core::test_support::rigid(&tip, tol);
    for sway in SWAYS {
        let pocket = loft(((0.0, 0.7), (0.0, 0.7)), [0.0, 1.0, 2.0], sway, tol);
        let tipped = finished("tipped", topo::transform_rigid(&pocket, &tip).unwrap(), tol);
        let cut = built("the cut", topo::subtract(&block, &tipped, tol));
        only_touches(&format!("sway {sway}"), &cut, tol);
    }
}

/// A loft on whose top corner a brick stands corner to corner, the two joined
/// by an arm above.
#[test]
fn a_loft_joined_to_a_brick_at_its_corner() {
    let tol = Tol::witness();
    let post = cuboid((-0.4, 0.4), (-0.4, 0.4), (1.5, 3.2), tol);
    let far = cuboid((1.0, 2.0), (1.0, 2.0), (2.0, 3.0), tol);
    let arm = cuboid((-0.6, 1.7), (-0.6, 1.7), (2.7, 3.4), tol);
    let hook = built("the hook", topo::union(&far, &arm, tol));
    for sway in SWAYS {
        let base = loft(((-1.0, 1.0), (-1.0, 1.0)), [0.0, 1.0, 2.0], sway, tol);
        let stem = built("the stem", topo::union(&base, &post, tol));
        let all = built("the whole", topo::union(&stem.body, &hook.body, tol));
        only_touches(&format!("sway {sway}"), &all, tol);
    }
}

/// A straight-sided outline whose corners are round, `w` by `h` from `(x, y)`:
/// each corner's arc of radius `r` runs smoothly into the two sides. Two of the
/// sides are of no length where `h = 2r`, a slot's, and left out.
fn rounded((x, y): (f64, f64), (w, h): (f64, f64), r: f64) -> Vec<(f64, f64, f64)> {
    let quarter = (core::f64::consts::PI / 8.0).tan();
    let slot = h <= 2.0 * r;
    let at = |dx: f64, dy: f64, bulge: f64| (x + dx, y + dy, bulge);
    if slot {
        return vec![
            at(r, 0.0, 0.0),
            at(w - r, 0.0, 1.0),
            at(w - r, h, 0.0),
            at(r, h, 1.0),
        ];
    }
    vec![
        at(r, 0.0, 0.0),
        at(w - r, 0.0, quarter),
        at(w, r, 0.0),
        at(w, h - r, quarter),
        at(w - r, h, 0.0),
        at(r, h, quarter),
        at(0.0, h - r, 0.0),
        at(0.0, r, quarter),
    ]
}

/// **A pocket's corner on a loft's where a flat wall runs smoothly into a
/// round one.** The two walls' tangent planes are one along their edge, so
/// they share no line, and the edge is the row that both walls end at.
///
/// Red where only the walls' planes are asked: each is undecided.
#[test]
fn a_block_less_a_rounded_loft_and_a_prism_that_meet_where_its_walls_are_smooth() {
    let tol = Tol::witness();
    let slot = |by: f64, r: f64| rounded((by - r, 0.5 * by), (1.0 + 2.0 * (r - by), 2.0 * r), r);
    let rect = |(x, y), r: f64| rounded((x, y), (1.0, 0.8), r);
    let shapes = [
        ("a tapered slot", 1, vec![slot(0.0, 0.3), slot(0.1, 0.2)]),
        (
            "a bent slot",
            2,
            vec![slot(0.0, 0.3), slot(0.04, 0.3), slot(0.0, 0.3)],
        ),
        (
            "a tapered rectangle",
            1,
            vec![rect((0.0, 0.0), 0.2), rounded((0.1, 0.1), (0.8, 0.6), 0.1)],
        ),
        (
            "a bent rectangle",
            2,
            vec![
                rect((0.0, 0.0), 0.2),
                rect((0.1, 0.03), 0.2),
                rect((0.0, 0.0), 0.2),
            ],
        ),
    ];
    for (what, degree, outlines) in &shapes {
        for size in [1.0, 0.03, 0.001] {
            // Under 100,000 ε the subtraction may not decide which side of the
            // loft's round wall the prism's edge is on, and no body is built.
            if size < 1e5 * tol.eps() {
                continue;
            }
            let what = format!("{what} at {size} m");
            let sections: Vec<sweep::Section> = outlines
                .iter()
                .map(|o| {
                    let points = o
                        .iter()
                        .map(|&(x, y, b)| (Point2::new(x * size, y * size), b));
                    vec![bulge_loop(points.collect()).into()]
                })
                .collect();
            // The sections rise from the pocket's floor at half a size.
            let rise = 1.0 / (sections.len() - 1) as f64;
            let heights: Vec<f64> = (0..sections.len())
                .map(|i| size * (0.5 + rise * i as f64))
                .collect();
            let in_order = sweep::LoftMatch::InOrder;
            let planes = stacked_at(&heights);
            let pocket = sweep::loft_body::<f64>(&sections, &planes, &in_order, *degree, tol);
            let pocket = finished("a loft", pocket.unwrap().body.into_body(), tol);
            let all = (-3.0 * size, 3.0 * size);
            let block = cuboid(all, all, (0.0, 2.0 * size), tol);
            // A prism from below, a corner of its top on the end of the first
            // outline's first side, which its arc starts from.
            let (x, y, _) = outlines[0][1];
            let corner = |turn: f64, r: f64| {
                let (sin, cos) = (turn - core::f64::consts::FRAC_PI_2).sin_cos();
                (Point2::new((x + r * cos) * size, (y + r * sin) * size), 0.0)
            };
            let under = vec![
                corner(-0.4, 1.0),
                corner(-0.9, 1.5),
                corner(0.9, 1.5),
                corner(0.4, 1.0),
                corner(0.0, 0.0),
            ];
            let under = prism_at(under, -0.5 * size, size, tol);
            let under = finished("a prism", under, tol);
            let one = built(&what, topo::subtract(&block, &pocket, tol));
            let both = built(&what, topo::subtract(&one.body, &under, tol));
            only_touches(&what, &both, tol);
        }
    }
}
