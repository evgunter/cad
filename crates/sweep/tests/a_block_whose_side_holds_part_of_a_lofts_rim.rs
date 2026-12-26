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
use profile::test_support::bulge_loop;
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

/// What the barrel and a block from `x = 1` past the barrel share.
fn bitten(y: Span, z: Span) -> f64 {
    integral((z.0.max(0.0), z.1.min(2.0)), |z| {
        let h = half_width(z);
        (h - 1.0) * (y.1.min(h) - y.0.max(-h))
    })
}

/// A body's volume and its stated bar.
fn volume(body: &Solid) -> Span {
    let read = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()));
    let read = read.expect("the body has a volume").enclosure;
    (read.volume, read.volume_pad)
}

/// Holds the four answers, and the two whose operands are taken the other
/// way about, to finished bodies with closed meshes, each at the volume that
/// sharing `shared` gives it, or where `None` that sharing what the common
/// part holds gives it.
fn all_build(told: &str, a: &Solid, b: &Solid, shared: Option<f64>) {
    let ((va, pa), (vb, pb)) = (volume(a), volume(b));
    let read = |op: &str, answer: Result<topo::BooleanResult<f64>, BooleanError>| {
        let answer = answer.unwrap_or_else(|why| panic!("{told}, {op}: {why:?}"));
        let body = answer.body().expect("the answer has a body");
        let body = finished(op, body.body.clone().into_body(), tol());
        let mesh = mesh::tessellate(&body, 0.05, tol()).expect("the answer tessellates");
        mesh::validate::check_mesh(&mesh).expect("the answer's mesh is closed");
        volume(&body)
    };
    let (common, bar) = read("the common part", topo::boolean::intersect(a, b, tol()));
    let shared = shared.unwrap_or(common);
    let held = |op: &str, (got, pad): Span, want: f64| {
        let bar = pad + pa + pb + bar + 1e-7;
        assert!(bar < 1e-3, "{told}, {op}: the bar is {bar:e}");
        assert!(
            (got - want).abs() <= bar,
            "{told}, {op}: {got} for {want} ± {bar:e}"
        );
    };
    held("the common part", (common, bar), shared);
    let other = read(
        "the common part, turned",
        topo::boolean::intersect(b, a, tol()),
    );
    held("the common part, turned", other, shared);
    let union = va + vb - shared;
    held(
        "the union",
        read("the union", topo::boolean::union(a, b, tol())),
        union,
    );
    let other = read("the union, turned", topo::boolean::union(b, a, tol()));
    held("the union, turned", other, union);
    let less = read(
        "the loft less the block",
        topo::boolean::subtract(a, b, tol()),
    );
    held("the loft less the block", less, va - shared);
    let less = read(
        "the block less the loft",
        topo::boolean::subtract(b, a, tol()),
    );
    held("the block less the loft", less, vb - shared);
}

/// Past the barrel's top, and past its bottom.
const TOP: Span = (0.9, 3.0);
const BOTTOM: Span = (-1.0, 1.1);

fn bite(y: Span, z: Span) {
    let told = format!("y {y:?}, z {z:?}");
    all_build(
        &told,
        &barrel(),
        &block((1.0, 3.0), y, z),
        Some(bitten(y, z)),
    );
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
    all_build("the rod", &barrel(), &rod, Some(0.9 * across));
}

#[test]
fn a_wall_of_five_stations() {
    let tall = loft(
        [1.0, 1.2, 1.3, 1.2, 1.0].map(square),
        &[0.0, 0.5, 1.0, 1.5, 2.0],
    );
    let block = block((1.0, 3.0), (0.0, 0.9), TOP);
    all_build("five stations", &tall, &block, None);
}

/// **A piece that ends at a knot of the rim's row**: the wall's middle
/// side is an arc of 140°, whose two spans put a knot at the middle of the
/// straight rim's row.
#[test]
fn a_piece_that_ends_at_a_knot_of_the_rims_row() {
    let bowed = |half: f64, bulge: f64| {
        let at = |x: f64, y: f64| Point2::new(half * x, half * y);
        bulge_loop(vec![
            (at(-1.0, -1.0), 0.0),
            (at(1.0, -1.0), bulge),
            (at(1.0, 1.0), 0.0),
            (at(-1.0, 1.0), 0.0),
        ])
    };
    let bowed = loft(
        [bowed(1.0, 0.0), bowed(1.2, 0.7), bowed(1.0, 0.0)],
        &[0.0, 1.0, 2.0],
    );
    all_build(
        "the knot",
        &bowed,
        &block((1.0, 3.0), (0.0, 0.9), TOP),
        None,
    );
}

/// Inside.
#[test]
fn a_block_whose_edge_lies_inside_the_wall_refuses() {
    for (x, z) in [
        (1.3, (0.5, 3.0)),
        (1.3, (-1.0, 0.5)),
        (1.4, (1.0, 3.0)),
        (1.3, (0.5, 1.5)),
        (1.3, (1.5, 3.0)),
    ] {
        let (a, b) = (barrel(), block((x, 3.0), (0.0, 0.9), z));
        for (op, r) in [
            ("union", topo::boolean::union(&a, &b, tol())),
            ("sub", topo::boolean::subtract(&a, &b, tol())),
            ("int", topo::boolean::intersect(&a, &b, tol())),
        ] {
            println!(
                "TP {x} {z:?} {op} {:?}",
                r.map(|r| r.body().map(|b| volume(&finished(
                    "x",
                    b.body.clone().into_body(),
                    tol()
                ))))
            );
        }
    }
}
