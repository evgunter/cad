//! **A solid that touches itself at a corner of a loft is sound, and passes
//! with the op's own records** (tier 3′): a pocket's corner on a pocket, a
//! pocket's corner on the bottom, and a joined solid's corner on another
//! corner of it. Each edge of the corner but the caps' is a spline beside a
//! spline wall, and runs along the line that its two walls' tangent planes
//! share, read at the edge's image on each
//! (`topo`'s `link/README.md`, "A spline edge's direction").
//!
//! Red where such an edge is given no direction (undecided).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::RawLoop;
use sweep::test_support::{brick, finished, stacked_at};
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
