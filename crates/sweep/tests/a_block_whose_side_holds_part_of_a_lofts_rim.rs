//! **A block whose side holds part of a loft's end rim is united with the
//! loft, taken from it and kept in common with it**, every answer a
//! finished body whose mesh closes, at the volume that the loft's
//! half-width integrates to.
//!
//! The loft has square sections of half-width 1, 1.4 and 1 at `z = 0, 1, 2`,
//! so its half-width at `z` is `h(z) = 1 + 0.8 z − 0.4 z²`. Its end rims run
//! along `x = 1`, where the block's side stands.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion};
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::Section;
use sweep::test_support::{brick, finished, prism_on, stacked_at};
use topo::{AtRestBody, BooleanError};

use crate::line_contact_support::tol;

type Span = (f64, f64);
type Solid = AtRestBody<f64>;

fn square(half: f64) -> ProfileLoop<f64> {
    RawLoop::polygon(
        [(-half, -half), (half, -half), (half, half), (-half, half)]
            .map(|(x, y)| Point2::new(x, y)),
    )
}

/// The loft at degree 2 of `sections` standing at `zs`.
fn loft(sections: impl IntoIterator<Item = ProfileLoop<f64>>, zs: &[f64]) -> Solid {
    let sections: Vec<Section> = sections.into_iter().map(|s| vec![s]).collect();
    let order = sweep::LoftMatch::InOrder;
    let made = sweep::loft_body::<f64>(&sections, &stacked_at(zs), &order, 2, tol());
    finished("the loft", made.unwrap().body.into_body(), tol())
}

fn barrel() -> Solid {
    loft([1.0, 1.4, 1.0].map(square), &[0.0, 1.0, 2.0])
}

fn half_width(z: f64) -> f64 {
    1.0 + 0.8 * z - 0.4 * z * z
}

fn block(x: Span, y: Span, z: Span) -> Solid {
    finished("the block", brick::<f64>(x, y, z, tol()), tol())
}

/// The integral of `of` over `(a, b)`, by the midpoint rule.
fn integral((a, b): Span, of: impl Fn(f64) -> f64) -> f64 {
    const STEPS: u32 = 40_000;
    let h = (b - a) / f64::from(STEPS);
    (0..STEPS)
        .map(|k| of(a + h * (f64::from(k) + 0.5)) * h)
        .sum()
}

/// The half-width and the height that a loft of square sections of
/// half-widths `radii` at `zs` has at each parameter: the quadratic splines
/// through its stations, which stand at the chord lengths of its corner
/// edges, with the inner knots at the means of the inner stations' neighbours.
fn through(radii: &[f64], zs: &[f64]) -> impl Fn(f64) -> (f64, f64) {
    let n = zs.len();
    let mut at = vec![0.0];
    for k in 1..n {
        let (dr, dz) = (radii[k] - radii[k - 1], zs[k] - zs[k - 1]);
        at.push(at[k - 1] + (2.0 * dr * dr + dz * dz).sqrt());
    }
    let whole = at[n - 1];
    at.iter_mut().for_each(|t| *t /= whole);
    let mut knots = vec![0.0; 3];
    knots.extend(
        at[1..n - 1]
            .windows(2)
            .map(|pair| 0.5 * (pair[0] + pair[1])),
    );
    knots.extend([1.0; 3]);
    let basis = move |t: f64| -> Vec<f64> {
        let last = n - 1;
        let span = (2..=last).rev().find(|&k| knots[k] <= t).unwrap_or(2);
        let mut row = vec![0.0; n];
        row[span] = 1.0;
        for degree in 1..=2 {
            for i in span - degree..=span {
                let share = |num: f64, den: f64| if den > 0.0 { num / den } else { 0.0 };
                let up = share(t - knots[i], knots[i + degree] - knots[i]) * row[i];
                let next = if i < last { row[i + 1] } else { 0.0 };
                let (hi, lo) = (knots[i + degree + 1], knots[i + 1]);
                row[i] = up + share(hi - t, hi - lo) * next;
            }
        }
        row
    };
    // Gauss's elimination: each station's row, its radius and its height.
    let mut rows: Vec<Vec<f64>> = (0..n)
        .map(|k| [basis(at[k]), vec![radii[k], zs[k]]].concat())
        .collect();
    for k in 0..n {
        let pivot = rows[k][k];
        rows[k].iter_mut().for_each(|x| *x /= pivot);
        for j in (0..n).filter(|&j| j != k) {
            let by = rows[j][k];
            for i in 0..n + 2 {
                rows[j][i] -= by * rows[k][i];
            }
        }
    }
    move |t| {
        let row = basis(t);
        let sum = |of: usize| (0..n).map(|k| row[k] * rows[k][of]).sum();
        (sum(n), sum(n + 1))
    }
}

/// What the loft [`through`] these stations and a block over `y` in
/// `(0, 0.9)`, from `x = 1` and from `z = from` up past the loft, share.
fn bitten_through(radii: &[f64], zs: &[f64], from: f64) -> f64 {
    const STEPS: u32 = 200_000;
    let at = through(radii, zs);
    let step = 1.0 / f64::from(STEPS);
    (0..STEPS)
        .map(|k| {
            let t = step * f64::from(k);
            let [low, mid, high] = [t, t + 0.5 * step, t + step].map(&at);
            let rise = high.1 - low.1.max(from);
            (mid.0 - 1.0) * 0.9 * rise.max(0.0)
        })
        .sum()
}

/// What the barrel and a block from `x = 1` past the barrel share.
fn bitten(y: Span, z: Span) -> f64 {
    integral((z.0.max(0.0), z.1.min(2.0)), |z| {
        let h = half_width(z);
        (h - 1.0) * (y.1.min(h) - y.0.max(-h))
    })
}

/// How far a volume here may be off over the boundary, in metres.
const WIDTH: f64 = 1e-6;

/// A body's volume and its stated bar.
fn volume(body: &Solid) -> Span {
    let read = topo::mass_properties(body, tol(), topo::test_support::resolution(WIDTH));
    let read = read.expect("the body has a volume").enclosure;
    (read.volume, read.volume_pad)
}

/// The volume of `answer`'s body, finished, whose mesh is closed.
fn built(told: &str, answer: Result<topo::BooleanResult<f64>, BooleanError>) -> Span {
    let answer = answer.unwrap_or_else(|why| panic!("{told}: {why:?}"));
    let body = answer.body().expect("the answer has a body");
    let body = finished(told, body.body.clone().into_body(), tol());
    let mesh = mesh::tessellate(&body, 0.05, tol()).expect("the answer tessellates");
    mesh::validate::check_mesh(&mesh).expect("the answer's mesh is closed");
    volume(&body)
}

/// Holds the four answers to finished bodies with closed meshes, each at the
/// volume that sharing `shared` gives it.
fn all_build(told: &str, a: &Solid, b: &Solid, shared: f64) {
    let ((va, pa), (vb, pb)) = (volume(a), volume(b));
    let common = built(told, topo::boolean::intersect(a, b, tol()));
    for (op, (got, pad), want) in [
        ("the common part", common, shared),
        (
            "the union",
            built(told, topo::boolean::union(a, b, tol())),
            va + vb - shared,
        ),
        (
            "the loft less it",
            built(told, topo::boolean::subtract(a, b, tol())),
            va - shared,
        ),
        (
            "it less the loft",
            built(told, topo::boolean::subtract(b, a, tol())),
            vb - shared,
        ),
    ] {
        let bar = pad + pa + pb + common.1 + 1e-8;
        assert!(bar < 3e-4, "{told}, {op}: the bar is {bar:e}");
        assert!(
            (got - want).abs() <= bar,
            "{told}, {op}: {got} for {want} ± {bar:e}"
        );
    }
}

/// Past the barrel's top, and past its bottom.
const TOP: Span = (0.9, 3.0);
const BOTTOM: Span = (-1.0, 1.1);

fn bite(y: Span, z: Span) {
    let told = format!("y {y:?}, z {z:?}");
    all_build(&told, &barrel(), &block((1.0, 3.0), y, z), bitten(y, z));
}

#[test]
fn a_piece_in_the_middle_of_the_rim() {
    bite((0.0, 0.9), TOP);
}

#[test]
fn a_piece_of_the_bottom_rim() {
    bite((-0.3, 0.5), BOTTOM);
}

#[test]
fn a_piece_that_ends_at_the_rims_corner() {
    bite((0.0, 1.0), TOP);
}

#[test]
fn a_block_as_wide_as_the_rim() {
    bite((-1.0, 1.0), TOP);
}

#[test]
fn a_piece_past_the_rims_first_corner() {
    bite((-3.0, 0.3), TOP);
}

#[test]
fn a_piece_past_the_rims_last_corner() {
    bite((0.3, 3.0), TOP);
}

#[test]
fn a_block_past_both_rims() {
    bite((0.0, 0.9), (-1.0, 3.0));
}

/// **A rod along `y` whose round side has the rim for one of its lines**: of
/// radius 1 about `x = 2, z = 2`.
#[test]
fn a_rods_side_that_holds_part_of_the_rim() {
    let foot = SketchPlane::from_frame(RigidMotion::axes_zx(Point3::origin()));
    let side = |z: f64| (Point2::new(z, 2.0), 1.0);
    let rod = finished(
        "the rod",
        prism_on(foot, vec![side(3.0), side(1.0)], 0.9, tol()),
        tol(),
    );
    let across = integral((1.0, 2.0), |z| {
        let round = 2.0 - (1.0 - (z - 2.0) * (z - 2.0)).sqrt();
        (half_width(z) - round).max(0.0)
    });
    all_build("the rod", &barrel(), &rod, 0.9 * across);
}

#[test]
fn a_wall_of_five_stations() {
    let (radii, zs) = ([1.0, 1.2, 1.3, 1.2, 1.0], [0.0, 0.5, 1.0, 1.5, 2.0]);
    let block = block((1.0, 3.0), (0.0, 0.9), TOP);
    let shared = bitten_through(&radii, &zs, TOP.0);
    all_build(
        "five stations",
        &loft(radii.map(square), &zs),
        &block,
        shared,
    );
}

/// **A block whose floor meets the wall at the wall's inner knot**, half way
/// up a barrel of four stations.
#[test]
fn a_block_whose_floor_stands_at_the_walls_knot() {
    let (radii, zs) = ([1.0, 1.4, 1.4, 1.0], [0.0, 1.0, 2.0, 3.0]);
    let block = block((1.0, 3.0), (0.0, 0.9), (1.5, 4.0));
    let shared = bitten_through(&radii, &zs, 1.5);
    all_build("the knot", &loft(radii.map(square), &zs), &block, shared);
}

/// **The order of the operands changes nothing.**
#[test]
fn the_block_given_first_builds_the_same() {
    let (y, z) = ((0.0, 0.9), TOP);
    let (loft, block) = (barrel(), block((1.0, 3.0), y, z));
    let (common, bar) = built(
        "the common part",
        topo::boolean::intersect(&block, &loft, tol()),
    );
    assert!((common - bitten(y, z)).abs() <= bar + 1e-8);
    let (union, bar) = built("the union", topo::boolean::union(&block, &loft, tol()));
    let ((va, pa), (vb, pb)) = (volume(&loft), volume(&block));
    assert!((union - (va + vb - bitten(y, z))).abs() <= bar + pa + pb + 1e-8);
}

/// **A block whose edge lies along the wall inside it still refuses**, its
/// place on the wall unread: at `z = 0.5` the wall stands at `x = 1.3`.
#[test]
fn a_block_whose_edge_lies_inside_the_wall_refuses() {
    let (loft, block) = (barrel(), block((1.3, 3.0), (0.0, 0.9), (0.5, 3.0)));
    for answer in [
        topo::boolean::union(&loft, &block, tol()),
        topo::boolean::subtract(&loft, &block, tol()),
        topo::boolean::subtract(&block, &loft, tol()),
        topo::boolean::intersect(&loft, &block, tol()),
    ] {
        let refused = answer.err();
        assert!(
            matches!(refused, Some(BooleanError::SplineCrossingUnsettled { .. })),
            "{refused:?}"
        );
    }
}
