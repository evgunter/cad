//! **A block an ε off an oblique cut's face panics `union`** (PR 9982's
//! review, note n2; NEVER MERGE as it stands). At ε 1e-9 the reducer
//! (`crates/topo/src/boolean/reduce.rs`) panics on a point it holds by
//! construction:
//!
//! ```text
//! a point held on its face's carrier (constructed as a vertex of an edge
//! whose carrier the curve × face pose read lying in the face's plane)
//! reads Err(Indeterminate { margin: MarginDiag(Value(1.0000002359360498e-9,
//! None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-9,
//! escalate: 1e-8 }, predicate: Some("held_on_carrier") }) against it
//! ```
//!
//! That is case `102 10`'s text, the first row's. The seven margins run
//! from `1.0000000000071754e-9` to `1.0000006563812286e-9`. The panics hang
//! on the last bits, so keep the spellings. Both rows are red on main
//! `ab88b5d90f` too, with the same seven cases and margins.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use geom_core::{Affine3, Mat3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished, revolved_about_y_at};
use topo::{AtRestBody, Body, BooleanResult};

/// `b` turned about `x` by `ax`, then about `y` by `ay`, through `about`.
fn turned(b: &Body<f64>, about: Point3<f64>, (ax, ay): (f64, f64), tol: Tol) -> Body<f64> {
    let (s, c) = ax.sin_cos();
    let x = Mat3::from_cols(
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, c, s),
        Vec3::new(0.0, -s, c),
    );
    let (s, c) = ay.sin_cos();
    let y = Mat3::from_cols(
        Vec3::new(c, 0.0, -s),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(s, 0.0, c),
    );
    let pivot = about - Point3::origin();
    let m = y * x;
    let map = Affine3::from_parts(m, pivot - m * pivot);
    topo::transform_rigid(b, &geom_core::test_support::rigid(&map, tol)).expect("moves")
}

/// A cylinder about `y` of radius `r` and height `12r`, cut at the height
/// `6r` on its axis by a slab's lower face turned by `turn`.
fn cut_cylinder(turn: (f64, f64), r: f64, tol: Tol) -> AtRestBody<f64> {
    let corners = [(0.0, 0.0), (r, 0.0), (r, 12.0 * r), (0.0, 12.0 * r)];
    let cylinder = revolved_about_y_at(
        corners.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
        sweep::Revolution::Full,
        tol,
    );
    let slab = brick::<f64>(
        (-9.0 * r, 9.0 * r),
        (6.0 * r, 46.0 * r),
        (-9.0 * r, 9.0 * r),
        tol,
    );
    let slab = turned(&slab, Point3::new(0.0, 6.0 * r, 0.0), turn, tol);
    let cut = topo::subtract(
        &finished("the cylinder", cylinder, tol),
        &finished("the slab", slab, tol),
        tol,
    );
    let Ok(BooleanResult::Body(cut)) = cut else {
        panic!("the slab cuts the cylinder")
    };
    cut.body
}

/// A block of side `1.4r` by `0.7r`, turned as the cut is, its lower face
/// `gap·r` over the cut's.
fn block_over_the_cut(turn: (f64, f64), r: f64, gap: f64, tol: Tol) -> AtRestBody<f64> {
    let s = r * 0.7;
    let level = (6.0 + gap) * r;
    let block = brick::<f64>((-s, s), (level, level + s), (-s, s), tol);
    let block = turned(&block, Point3::new(0.0, 6.0 * r, 0.0), turn, tol);
    finished("the block", block, tol)
}

/// Case `102 union 10`: radius 1, the cut turned 0.02 about `x`, the block
/// `1e-9` over it. Any answer or typed refusal passes; today it panics.
#[test]
#[ignore = "red: `union` panics in the reducer on a held point read in the band"]
fn a_block_an_epsilon_over_an_oblique_cut_never_panics_the_union() {
    let tol = Tol::witness();
    let (turn, r, gap) = ((0.02, 0.0), 1.0, 1e-9);
    let cut = cut_cylinder(turn, r, tol);
    let block = block_over_the_cut(turn, r, gap, tol);
    let answer = topo::union(&cut, &block, tol);
    println!("the union answers: {}", answer.is_ok());
}

/// The search it came from: 8 tilts, 6 turns and 4 radii, each cut
/// cylinder joined to a block at 10 gaps, over the cut (`0`) and beside the
/// wall (`1`): 2,880 unions, the radius 30 leaving the session box and
/// skipped. 7 panicked, as `tilt turn radius` and `gap place`: 100 30,
/// 102 10, 112 10, 122 10, 142 10, 150 30, 152 10.
#[test]
#[ignore = "red: the search over 2,880 unions, 7 of which panic"]
fn no_block_beside_an_oblique_cut_panics_the_union() {
    let tol = Tol::witness();
    let gaps = [0.0, 1e-9, 1e-8, 1e-6, 1e-4, 0.02, 0.1, 0.2, 0.4, 0.7];
    let (mut unions, mut panics) = (0, Vec::new());
    for (i, tilt) in [1e-3f64, 0.02, 0.1, 0.35, 0.6, 0.9, 1.1, 1.3]
        .into_iter()
        .enumerate()
    {
        for (j, about_y) in [0.0f64, 0.3, 0.785, 1.4, 2.2, 3.0].into_iter().enumerate() {
            for (k, r) in [1e-3f64, 0.05, 1.0].into_iter().enumerate() {
                let turn = (tilt, about_y);
                let cut = cut_cylinder(turn, r, tol);
                for (g, gap) in gaps.into_iter().enumerate() {
                    for place in [0, 1] {
                        let block = if place == 0 {
                            block_over_the_cut(turn, r, gap, tol)
                        } else {
                            let s = r * 0.7;
                            let (x, y) = ((1.0 + gap) * r, 6.0 + 1.2 * tilt.tan());
                            let side = (y * r - s, y * r + s);
                            finished(
                                "the block",
                                brick::<f64>((x, x + s), side, (-s, s), tol),
                                tol,
                            )
                        };
                        unions += 1;
                        let run = std::panic::AssertUnwindSafe(|| {
                            let _ = topo::union(&cut, &block, tol);
                        });
                        if std::panic::catch_unwind(run).is_err() {
                            panics.push(format!("{i}{j}{k} {g}{place}"));
                        }
                    }
                }
            }
        }
    }
    assert!(
        panics.is_empty(),
        "{} of {unions} panic: {panics:?}",
        panics.len()
    );
}
