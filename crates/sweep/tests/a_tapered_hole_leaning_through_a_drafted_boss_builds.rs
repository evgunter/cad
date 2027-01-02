//! **A tapered hole that leans through a slightly drafted boss is cut, and
//! the cut keeps its volume**, at poses whose walls' apexes stand 57 m and
//! 115 m from the cut.
//!
//! The boss is a frustum about `y` of radius 1 at mid-height, and the hole one
//! of radius 0.3 where its axis passes the boss's, its draft 0.7 of the boss's.
//! The hole's axis is turned from the boss's toward `z` and then moved off it
//! along `x`. The section of the two walls is swept along the boss's rulings,
//! and the rows hold the sweep to its region's own lengths
//! (`geom_brep`'s `pair_section::ruling`).
//!
//! Each volume is the boss's less the hole's part of it, integrated over the
//! slices across the boss's axis. In a slice the hole is the region between
//! two lines in `z`, and it and the boss's disc each give an interval of `x`.
//!
//! Mutant, red at each: the partner's form about the boss's apex, or a
//! ruling's clearance over the distance between the apexes alone
//! (`RuledCone::clearance_length`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::RawLoop as _;
use sweep::test_support::{finished, turned_outline::volume_of};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::AtRestBody;

/// The hole's radius where its axis passes the boss's.
const HOLE: f64 = 0.3;

/// The hole's half-length, past the boss at every pose.
const REACH: f64 = 3.0;

/// A frustum about `y`: radius `r − slope·y` over `|y| ≤ half`.
fn frustum(r: f64, slope: f64, half: f64, tol: Tol) -> AtRestBody<f64> {
    let outline = profile::ProfileLoop::polygon([
        Point2::new(0.0, -half),
        Point2::new(r + slope * half, -half),
        Point2::new(r - slope * half, half),
        Point2::new(0.0, half),
    ]);
    let drawn = profile::Profile::new(profile::SketchPlane::xy(), vec![outline])
        .validate(tol)
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    finished(
        "a frustum",
        revolve(&drawn, axis, Revolution::Full, tol).unwrap().body,
        tol,
    )
}

/// The midpoints of `n` equal parts of `[lo, hi]`, and one part's width.
fn midpoints(lo: f64, hi: f64, n: u32) -> (impl Iterator<Item = f64>, f64) {
    let step = (hi - lo) / f64::from(n);
    ((0..n).map(move |i| lo + (f64::from(i) + 0.5) * step), step)
}

/// The cut's volume (module docs).
fn volume(draft: f64, half: f64, lean: f64, off: f64) -> f64 {
    let (boss, hole) = (draft.tan(), (0.7 * draft).tan());
    let (sin, cos) = lean.sin_cos();
    let (heights, dy) = midpoints(-half, half, 1500);
    let removed: f64 = heights
        .map(|y| {
            // `|p| ≤ HOLE − hole·s`, `s = y cos + z sin` along the hole and
            // `p = z cos − y sin` across it.
            let [lo, hi] = [-1.0, 1.0].map(|side: f64| {
                side * (HOLE + side * y * sin - hole * y * cos) / (cos + side * hole * sin)
            });
            // `z` at equal parts of a half turn, so the ends' roots are smooth.
            let (turns, dt) = midpoints(
                -core::f64::consts::FRAC_PI_2,
                core::f64::consts::FRAC_PI_2,
                1500,
            );
            turns
                .map(|t| {
                    let z = f64::midpoint(lo, hi) + 0.5 * (hi - lo) * t.sin();
                    let p = z * cos - y * sin;
                    let of_hole = ((HOLE - hole * (y * cos + z * sin)).powi(2) - p * p)
                        .max(0.0)
                        .sqrt();
                    let of_boss = ((1.0 - boss * y).powi(2) - z * z).max(0.0).sqrt();
                    let width = (off + of_hole).min(of_boss) - (off - of_hole).max(-of_boss);
                    width.max(0.0) * 0.5 * (hi - lo) * t.cos() * dt
                })
                .sum::<f64>()
                * dy
        })
        .sum();
    2.0 * core::f64::consts::PI * (half + boss * boss * half.powi(3) / 3.0) - removed
}

/// The boss of `draft` and half-height `half`, less the hole at `lean` and
/// `off`, and its volume.
fn cut(draft: f64, half: f64, lean: f64, off: f64) {
    let tol = Tol::witness();
    let what = format!("draft {draft}, half-height {half}, lean {lean}, off {off}");
    let boss = frustum(1.0, draft.tan(), half, tol);
    let hole = frustum(HOLE, (0.7 * draft).tan(), REACH, tol);
    let placed = [
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), lean),
        Affine3::translation(Vec3::new(off, 0.0, 0.0)),
    ]
    .iter()
    .fold(hole, |body, map| {
        let map = geom_core::test_support::rigid(map, tol);
        finished("the hole", topo::transform_rigid(&body, &map).unwrap(), tol)
    });
    let built = topo::subtract(&boss, &placed, tol).unwrap_or_else(|e| panic!("{what}: {e}"));
    let body = built.body().expect("the boss stands outside the hole");
    let (got, within) = volume_of(&finished("the cut", body.body.clone(), tol), tol);
    let want = volume(draft, half, lean, off);
    assert!(
        (got - want).abs() < 2e-5 + within,
        "{what}: {got} ± {within}, want {want}"
    );
}

/// **The cuts of a boss of `draft` degrees**, each `(half, lean in degrees,
/// off)`: `fine` below an ε of 1e-6, and `coarse` there, where the section of
/// each of `fine` turns back within the band of its region's edge.
///
/// At the least ε the hole's seam, read as a line against the boss's cone from
/// its apex, is undecided
/// (`work/oneround/a-line-against-a-cone-forms-its-quadratic-from-the-apex.md`).
fn cuts(what: &str, draft: f64, fine: &[(f64, f64, f64)], coarse: &[(f64, f64, f64)]) {
    let eps = Tol::witness().eps();
    let poses = if eps < 1e-6 { fine } else { coarse };
    for &(half, lean, off) in poses {
        test_utils::pinned_red::row(
            eps,
            &[test_utils::least_eps()],
            what,
            &[
                "an edge of the",
                "the Boolean cannot yet settle where or whether it passes through",
            ],
            || cut(draft.to_radians(), half, lean.to_radians(), off),
        );
    }
}

#[test]
fn a_hole_through_a_boss_of_one_degree_builds() {
    cuts(
        "a leaning hole through a boss of 1°",
        1.0,
        &[(0.5, 60.0, 0.05), (1.0, 30.0, 0.37)],
        &[(0.5, 45.0, 0.37), (1.0, 60.0, 0.2)],
    );
}

#[test]
fn a_hole_through_a_boss_of_half_a_degree_builds() {
    cuts(
        "a leaning hole through a boss of 0.5°",
        0.5,
        &[(1.0, 45.0, 0.37)],
        &[(1.0, 60.0, 0.37)],
    );
}
