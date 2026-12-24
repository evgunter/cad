//! **A result face keeps a member's face that shows only in a corner
//! between ellipse arcs.** A tile lies flush in a block's top, its rim a
//! thin ellipse. A bar on the block, its foot two thin ellipses crossed,
//! covers the tile but for a corner in the notch where the two cross. The
//! three edges about that corner each turn round an ellipse's tip at their
//! middle parameter, where they are slowest, so a reader that metres their
//! cuts at the middle's speed reads each edge's cuts as one, finds no
//! piece in the corner, and leaves the tile's face out with no refusal.
//!
//! The pose is sized by the run's zero band, 125 m at 1e-9, and past the
//! session box at a wider one.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;

use geom_core::{Arc2, Point2, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
use topo::test_support::holdings::union_in;
use topo::test_support::{brick, finished};
use topo::{AtRestBody, Body};

/// The angle the bar's two ellipses cross at.
const CROSSED: f64 = 0.8;

/// The cylinder about an axis through `(centre, 0)`, over the direction
/// `turned` round from `x`, that meets `z = 0` in the ellipse of
/// semi-axes `(long, short)`, its seam at the tip ahead or behind.
fn leaning(
    (long, short): (f64, f64),
    turned: f64,
    centre: (f64, f64),
    ahead: bool,
    tol: Tol,
) -> AtRestBody<f64> {
    let rise = short / long;
    let half = 3.0 * long;
    let seam = if ahead { short } else { -short };
    let rim = RawLoop::new([(
        Point2::new(seam, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: short,
            sweep: core::f64::consts::TAU,
        }),
    )]);
    let disc = Profile::new(SketchPlane::<f64>::xy(), vec![rim])
        .validate(tol)
        .unwrap();
    let along = Extrusion::Distance {
        depth: 2.0 * half,
        side: ExtrudeSide::Along,
    };
    let upright = extrude(&disc, along, tol).unwrap().body.into_body();
    let lean = core::f64::consts::FRAC_PI_2 - rise.asin();
    let back = Vec3::new(-half * lean.sin(), 0.0, -half * lean.cos());
    let moved = |body: &Body<f64>, axis, angle, by| {
        let motion = RigidMotion::rotation_then_translation(axis, angle, by).unwrap();
        topo::transform_rigid(body, &motion).unwrap()
    };
    let leant = moved(&upright, UnitVec3::exact_y(), lean, back);
    let placed = moved(
        &leant,
        UnitVec3::exact_z(),
        turned,
        Vec3::new(centre.0, centre.1, 0.0),
    );
    finished("a leaning cylinder", placed, tol)
}

#[test]
fn a_corner_between_ellipse_arcs_is_held() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let unit = eps / 8e-12;
    if 4.0 * unit > 1000.0 {
        return; // past the session box
    }
    let slab = |half: f64, z: (f64, f64)| {
        finished(
            "a slab",
            brick::<f64>((-half, half), (-half, half), z, tol),
            tol,
        )
    };
    let of = |op, a: &AtRestBody<f64>, b: &AtRestBody<f64>| {
        let made = boolean_op_with(op, a, b, SweepStrategy::Realized, tol).unwrap();
        made.body().unwrap().body.clone()
    };

    let foot = (unit, 3e-3 * unit);
    let top = 0.5 * foot.1;
    let above = slab(3.0 * unit, (0.0, top));
    let arm = |turned, ahead| {
        of(
            BooleanOp::Intersect,
            &leaning(foot, turned, (0.0, 0.0), ahead, tol),
            &above,
        )
    };
    let bar = of(BooleanOp::Union, &arm(0.0, true), &arm(CROSSED, false));

    // The tile lies along the arms' bisector, and its side reaches past
    // the notch, which stands on the bisector's normal.
    let (sin, cos) = (0.5 * CROSSED).sin_cos();
    let notch = 1.0 / (sin / foot.0).hypot(cos / foot.1);
    let tile = (3.0 * foot.1, 5e-3 * foot.1);
    let deep = 150.0 * eps * sin / cos;
    let out = notch + deep - tile.1;
    let set_in = of(
        BooleanOp::Intersect,
        &leaning(tile, 0.5 * CROSSED, (-out * sin, out * cos), true, tol),
        &slab(3.0 * unit, (-top, 0.0)),
    );
    let block = slab(4.0 * unit, (-2.0 * top, 0.0));

    let bodies = [block, set_in, bar];
    let volume = |body: &AtRestBody<f64>| {
        let pinned = topo::test_support::pinned_resolution(tol);
        let read = topo::mass_properties(body, tol, pinned).unwrap();
        (read.enclosure.volume, read.enclosure.volume_pad)
    };
    // The tile lies in the block, and the bar stands on it.
    let want = volume(&bodies[0]).0 + volume(&bodies[2]).0;
    for order in [[0, 1, 2], [0, 2, 1]] {
        let (body, held, _) = union_in(&bodies, &order, tol);
        let holders: BTreeSet<Vec<usize>> = held
            .values()
            .map(|faces| faces.iter().map(|&(member, _)| member).collect())
            .filter(|members: &Vec<usize>| members.len() > 1)
            .collect();
        assert_eq!(
            holders,
            BTreeSet::from([vec![0, 1]]),
            "order {order:?}: the block's top round the bar holds the tile's: {held:?}"
        );
        let (v, pad) = volume(&body);
        println!("order {order:?}: V = {v} ± {pad:e}, want {want}");
        topo::test_support::assert_volume_near("the union", v, pad, want, 1e-9 * want);
    }
}
