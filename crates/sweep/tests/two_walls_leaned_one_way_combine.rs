//! **Two bodies leaned along one vector combine in all four ways**: their walls
//! meet in rulings, and what the two share is the common area of their sections
//! by the height that both fill.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::a_box_and_a_leaned_wall_combine_as_their_twins::{
    OPS, combine, encloses, four, held, same,
};
use crate::a_plane_splits_a_leaned_wall::{LEAN, tol, volume};
use crate::a_round_wall_clear_of_a_leaned_one_combines::{Loop, disc, slab, solid};
use geom_core::test_support::rigid;
use geom_core::{Affine3, Interval, Mat3, Vec3};
use sweep::test_support::finished;
use topo::BooleanError;

/// The area that circles of radii `r` and `s`, `d` apart, share.
fn lens(r: f64, s: f64, d: f64) -> f64 {
    if d >= r + s {
        return 0.0;
    }
    if d <= (r - s).abs() {
        return PI * r.min(s).powi(2);
    }
    let x = (d * d + r * r - s * s) / (2.0 * d);
    let segment = |r: f64, x: f64| r * r * (x / r).acos() - x * (r * r - x * x).sqrt();
    segment(r, x) + segment(s, d - x)
}

/// `v` cut to the height `h`.
fn along(h: f64) -> [f64; 3] {
    LEAN.map(|c| c * h / LEAN[2])
}

/// `loops` leaned along [`LEAN`] between two heights, placed as if they stood at
/// height zero.
fn leaned<T: geom_core::Decide + topo::AtRestPolicy>(
    loops: &[Loop],
    (lo, hi): (f64, f64),
) -> std::sync::Arc<T::Finished> {
    let by = along(lo);
    let loops: Vec<Loop> = loops
        .iter()
        .map(|l| {
            l.iter()
                .map(|&(x, y, b)| (x + by[0], y + by[1], b))
                .collect()
        })
        .collect();
    solid::<T>(&loops, lo, along(hi - lo))
}

/// The heights of the first body and of the second: one through the other, and
/// one that ends inside it.
const HEIGHTS: [(f64, f64); 2] = [(-0.5, 2.5), (0.6, 1.4)];

/// **A post of radius one, and a slab that it bores, against a second post
/// leaned with it**, across its flank, inside it, about it and clear of it.
#[test]
fn two_leaned_posts_combine() {
    let tall = (0.0, 2.0);
    let post = leaned::<f64>(&[disc(0.0, 0.0, 1.0)], tall);
    let bored = leaned::<f64>(&[slab(), disc(0.0, 0.0, 1.0)], tall);
    for (r, x, y) in [
        (0.6, 0.9, 0.3),
        (0.3, 0.2, -0.1),
        (1.5, 0.2, 0.1),
        (0.4, 1.6, 0.2),
    ] {
        let area = lens(1.0, r, f64::hypot(x, y));
        for heights in HEIGHTS {
            let tool = leaned::<f64>(&[disc(x, y, r)], heights);
            let both = heights.1.min(tall.1) - heights.0.max(tall.0);
            let whole = PI * r * r * (heights.1 - heights.0);
            for (what, body, shared) in [
                ("the post", &post, area * both),
                ("the bore", &bored, (PI * r * r - area) * both),
            ] {
                let what = format!("{what} and one of {r} at {x}, {y} over {heights:?}");
                let of = volume(&what, body).0;
                let want = [of + whole - shared, shared, of - shared, whole - shared];
                for (op, (got, want)) in four(&what, body, &tool).iter().zip(want).enumerate() {
                    same(&format!("{what}, {}", OPS[op]), got.volume, (want, 0.0));
                }
            }
        }
    }
}

/// **An obround and a post leaned one way** meet across the end arc, where a flat
/// side runs into it.
#[test]
fn a_leaned_obround_and_a_post_along_it_combine() {
    let slot = |r: f64| {
        vec![
            (-1.0, -r, 0.0),
            (1.0, -r, 1.0),
            (1.0, r, 0.0),
            (-1.0, r, 1.0),
        ]
    };
    let obround = leaned::<f64>(&[slot(0.5)], (0.0, 2.0));
    let whole = (PI * 0.25 + 2.0) * 2.0;
    // The post stands within the flat sides, so past `x = 1` and short of it
    // alike it is in the obround where it is in the end arc's circle.
    let (r, x) = (0.4, 1.3);
    let tool = leaned::<f64>(&[disc(x, 0.0, r)], (-0.5, 2.5));
    let inside = lens(0.5, r, x - 1.0) * 2.0;
    let disc = PI * r * r * 3.0;
    let want = [whole + disc - inside, inside, whole - inside, disc - inside];
    for (op, (got, want)) in four("the end", &obround, &tool)
        .iter()
        .zip(want)
        .enumerate()
    {
        same(&format!("the end, {}", OPS[op]), got.volume, (want, 0.0));
    }
}

/// **At the enclosure scalar the meet holds the one at `f64`.**
#[test]
fn two_leaned_posts_combine_at_the_enclosure_scalar() {
    let pair = |r, x, y| ([disc(0.0, 0.0, 1.0)], [disc(x, y, r)]);
    let (one, two) = pair(0.6, 0.9, 0.3);
    let at = four(
        "at f64",
        &leaned::<f64>(&one, (0.0, 2.0)),
        &leaned::<f64>(&two, HEIGHTS[0]),
    );
    let (a, b) = (
        leaned::<Interval>(&one, (0.0, 2.0)),
        leaned::<Interval>(&two, HEIGHTS[0]),
    );
    for (op, at) in at.iter().enumerate() {
        let wide = combine(op, &a, &b).unwrap_or_else(|e| panic!("{}: {e}", OPS[op]));
        encloses(OPS[op], &wide, at);
    }
}

/// **Two that touch along a ruling combine, wherever on the post it is**, from
/// outside and from inside, the tool past both the post's caps and ending between
/// them, as two round posts do that touch so.
///
/// *Not yet*: the post less a tool that touches it from inside, off the two
/// walls' seams, refuses by name. The crescents beside the line are material and
/// owe two cusp edges on it. At the turn of nothing both seams run there and the
/// body is built, of the volume asked but each wall keeping its own seam
/// (`work/tang/a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material.md`,
/// on round posts as on these).
#[test]
fn two_leaned_posts_that_touch_combine() {
    let post = leaned::<f64>(&[disc(0.0, 0.0, 1.0)], (0.0, 2.0));
    let (r, of) = (0.5, 2.0 * PI);
    for turn in [0.0_f64, 0.3, 1.0, 2.0, 4.0] {
        for (d, heights, inside) in [
            (1.5, HEIGHTS[0], 0.0),
            (1.5, HEIGHTS[1], 0.0),
            (0.5, HEIGHTS[0], 2.0),
            (0.5, HEIGHTS[1], 0.8),
        ] {
            let tool = leaned::<f64>(&[disc(d * turn.cos(), d * turn.sin(), r)], heights);
            let area = PI * r * r;
            let (whole, shared) = (area * (heights.1 - heights.0), area * inside);
            let want = [of + whole - shared, shared, of - shared, whole - shared];
            for (op, want) in want.into_iter().enumerate() {
                let what = format!("{d} off at {turn} over {heights:?}, {}", OPS[op]);
                let got = combine(op, &post, &tool);
                if op == 2 && inside > 0.0 && turn != 0.0 {
                    let named = if heights == HEIGHTS[0] {
                        matches!(got, Err(BooleanError::CarryRefused { .. }))
                    } else {
                        matches!(&got, Err(BooleanError::ResultInvalid { findings })
                            if matches!(findings.as_slice(),
                                [topo::ValidationError::CuspEdgesMissing { .. }]))
                    };
                    assert!(named, "{what}: {got:?}");
                    continue;
                }
                let got = got.unwrap_or_else(|e| panic!("{what}: {e:?}"));
                if op == 2 && inside > 0.0 {
                    eprintln!("PROBE {what} {:?}", got);
                }
                same(&what, held(&what, got).volume, (want, 0.0));
            }
        }
    }
}

/// **A round rod along a leaned post's own lean, in its flat end, refuses by
/// name**: the post's section square to it is an ellipse of semi-axes 1 and `c`,
/// whose end bends at `c² = 0.86`, and the rod of radius 0.95 touches it there
/// from inside and comes out on either side. The walls touch along one ruling and
/// cross along two, which no two round ones do, and the door that states a
/// tangent line states none beside a crossing. *Not yet*:
/// `work/lathe/two-elliptic-cylinders-on-parallel-axes-have-no-section.md`.
#[test]
fn a_rod_that_touches_a_leaned_post_beside_two_crossings_refuses() {
    let lean = Vec3::new(LEAN[0], LEAN[1], LEAN[2]);
    let along = lean.normalize();
    let level = Vec3::unit_z().cross(lean).normalize();
    let axes = Mat3::from_cols(level, along.cross(level), along);
    let r = 0.95;
    let upright = solid::<f64>(&[disc(0.0, 0.0, r)], -4.0, [0.0, 0.0, 8.0]);
    let to = rigid(&Affine3::from_parts(axes, level * (1.0 - r)), tol());
    let rod = finished(
        "the rod",
        topo::transform_rigid(&upright, &to).unwrap(),
        tol(),
    );
    let post = leaned::<f64>(&[disc(0.0, 0.0, 1.0)], (0.0, 2.0));
    for (op, name) in OPS.iter().enumerate() {
        let got = combine(op, &post, &rod);
        assert!(
            matches!(got, Err(BooleanError::TangencyUnsupported)),
            "{name}: {got:?}"
        );
    }
}
