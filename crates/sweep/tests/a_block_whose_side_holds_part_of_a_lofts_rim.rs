//! **A block whose side holds part of a loft's end rim is united with the
//! loft, taken from it and kept in common with it**, every answer a
//! finished body whose mesh closes, at the volume that the loft's
//! half-width integrates to.
//!
//! The loft has square sections of half-width 1, 1.4 and 1 at `z = 0, 1, 2`,
//! so its half-width at `z` is `h(z) = 1 + 0.8 z − 0.4 z²`. Its end rims run
//! along `x = 1`, where the block's side stands. The last rows ask the same
//! of a tool whose side holds part of a corner edge, where two of the loft's
//! walls meet.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::roots::Unsettled;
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
    loft_of_degree(2, sections, zs)
}

fn loft_of_degree(
    degree: usize,
    sections: impl IntoIterator<Item = ProfileLoop<f64>>,
    zs: &[f64],
) -> Solid {
    let sections: Vec<Section> = sections.into_iter().map(|s| vec![s]).collect();
    let order = sweep::LoftMatch::InOrder;
    let made = sweep::loft_body::<f64>(&sections, &stacked_at(zs), &order, degree, tol());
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

/// What a loft of square sections and a block from `x = 1` over `y` and `z`,
/// past the loft along `x`, share: the integral over `z` of the loft's
/// section, whose corners are read off its walls' charts, less what is
/// outside the block.
fn shared_with(loft: &Solid, y: Span, z: Span) -> f64 {
    let walls: Vec<_> = loft
        .faces()
        .filter_map(|(f, _)| loft.face_surface(f).unwrap().spline_chart())
        .collect();
    assert_eq!(walls.len(), 4, "a wall for each side");
    // A wall's corner at a height, where its first column stands there.
    let corner = |wall: &geom::NurbsSurface<f64>, height: f64| {
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..50 {
            let mid = 0.5 * (low + high);
            if wall.eval(0.0, mid).z < height {
                low = mid;
            } else {
                high = mid;
            }
        }
        wall.eval(0.0, low)
    };
    let steps = 4_000;
    let slice = (z.1 - z.0) / f64::from(steps);
    (0..steps)
        .map(|k| {
            let height = z.0 + slice * (f64::from(k) + 0.5);
            let mut section: Vec<_> = walls.iter().map(|w| corner(w, height)).collect();
            section.sort_by(|p, q| p.y.atan2(p.x).total_cmp(&q.y.atan2(q.x)));
            let mut ring: Vec<Span> = section.iter().map(|p| (p.x, p.y)).collect();
            for inside in [
                &(|p: Span| p.0 - 1.0) as &dyn Fn(Span) -> f64,
                &|p| p.1 - y.0,
                &|p| y.1 - p.1,
            ] {
                ring = clipped(&ring, inside);
            }
            let next = ring.iter().cycle().skip(1);
            let twice: f64 = ring
                .iter()
                .zip(next)
                .map(|(p, q)| p.0 * q.1 - q.0 * p.1)
                .sum();
            0.5 * twice * slice
        })
        .sum()
}

/// The part of convex `ring` where `inside` is positive.
fn clipped(ring: &[Span], inside: &dyn Fn(Span) -> f64) -> Vec<Span> {
    let next = ring.iter().cycle().skip(1);
    ring.iter()
        .zip(next)
        .flat_map(|(&p, &q)| {
            let (a, b) = (inside(p), inside(q));
            let t = a / (a - b);
            let cut = (p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1));
            [
                (a >= 0.0).then_some(p),
                ((a >= 0.0) != (b >= 0.0)).then_some(cut),
            ]
        })
        .flatten()
        .collect()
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
    all_but_the_block_less_the_loft_build(told, a, b, shared);
    let less = built(told, topo::boolean::subtract(b, a, tol()));
    holds(told, "it less the loft", (a, b), less, volume(b).0 - shared);
}

fn all_but_the_block_less_the_loft_build(told: &str, a: &Solid, b: &Solid, shared: f64) {
    let (va, vb) = (volume(a).0, volume(b).0);
    let common = built(told, topo::boolean::intersect(a, b, tol()));
    holds(told, "the common part", (a, b), common, shared);
    let union = built(told, topo::boolean::union(a, b, tol()));
    holds(told, "the union", (a, b), union, va + vb - shared);
    let less = built(told, topo::boolean::subtract(a, b, tol()));
    holds(told, "the loft less it", (a, b), less, va - shared);
}

/// Holds `op`'s volume to `want`, within the bars of the three bodies.
fn holds(told: &str, op: &str, (a, b): (&Solid, &Solid), (got, pad): Span, want: f64) {
    let bar = pad + volume(a).1 + volume(b).1 + 1e-8;
    assert!(bar < 3e-4, "{told}, {op}: the bar is {bar:e}");
    assert!(
        (got - want).abs() <= bar,
        "{told}, {op}: {got} for {want} ± {bar:e}"
    );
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
    let tall = loft(
        [1.0, 1.2, 1.3, 1.2, 1.0].map(square),
        &[0.0, 0.5, 1.0, 1.5, 2.0],
    );
    let block = block((1.0, 3.0), (0.0, 0.9), TOP);
    let shared = shared_with(&tall, (0.0, 0.9), (TOP.0, 2.0));
    all_build("five stations", &tall, &block, shared);
}

/// **A block whose floor meets the wall at the wall's inner knot**, half way
/// up a barrel of four stations.
#[test]
fn a_block_whose_floor_stands_at_the_walls_knot() {
    let tall = loft([1.0, 1.4, 1.4, 1.0].map(square), &[0.0, 1.0, 2.0, 3.0]);
    let block = block((1.0, 3.0), (0.0, 0.9), (1.5, 4.0));
    let shared = shared_with(&tall, (0.0, 0.9), (1.5, 3.0));
    all_build("the knot", &tall, &block, shared);
}

/// **A wall that flares and turns**, whose single corners leave the rim
/// farther round than its rows' middles do.
fn flares_and_turns(sections: [Span; 3], zs: &[f64], y: Span, top: f64) {
    let turned = |(half, turn): Span| {
        let (s, c) = turn.to_radians().sin_cos();
        RawLoop::polygon(
            [(-half, -half), (half, -half), (half, half), (-half, half)]
                .map(|(x, y)| Point2::new(x * c - y * s, x * s + y * c)),
        )
    };
    let flared = loft(sections.map(turned), zs);
    let block = block((1.0, 5.0), y, (-1.0, top));
    let shared = shared_with(&flared, y, (0.0, top));
    all_build("flared and turned", &flared, &block, shared);
    all_build("the block first", &block, &flared, shared);
}

#[test]
fn a_loft_that_flares_and_turns() {
    let sections = [(1.0, 0.0), (2.0, 22.0), (3.0, 45.0)];
    flares_and_turns(sections, &[0.0, 0.5, 1.0], (-0.3, 0.5), 0.5);
}

#[test]
fn a_low_loft_that_flares_and_turns() {
    let sections = [(1.0, 0.0), (1.8, 22.0), (2.65, 45.0)];
    flares_and_turns(sections, &[0.0, 0.27, 0.55], (-0.5, 0.5), 0.3);
}

/// **The union with the block given first is the same**; the common part's
/// two orders are `a_described_edge_leaves_no_stale_row`'s.
#[test]
fn the_block_given_first_builds_the_same() {
    let (y, z) = ((0.0, 0.9), TOP);
    let (loft, block) = (barrel(), block((1.0, 3.0), y, z));
    let (union, bar) = built("the union", topo::boolean::union(&block, &loft, tol()));
    let ((va, pa), (vb, pb)) = (volume(&loft), volume(&block));
    assert!((union - (va + vb - bitten(y, z))).abs() <= bar + pa + pb + 1e-8);
}

/// **A block that stands inside the loft, with part of the rim in its side
/// from within, is united with it, cut from it as a pocket or a hole and
/// kept in common with it.** The rim's piece lies in the block's side as a
/// spline lies in a plane. All four answers build, and the union builds with
/// the block given first.
fn pocket(told: &str, loft: &Solid, block: &Solid, shared: f64) {
    all_build(told, loft, block, shared);
    the_block_first_unites(told, loft, block, shared);
}

fn the_block_first_unites(told: &str, loft: &Solid, block: &Solid, shared: f64) {
    let union = built(told, topo::boolean::union(block, loft, tol()));
    let want = volume(loft).0 + volume(block).0 - shared;
    holds(told, "the block first", (loft, block), union, want);
}

#[test]
fn a_pocket_in_the_middle_of_the_rim() {
    let block = block((0.0, 1.0), (-0.5, 0.5), (1.5, 3.0));
    pocket("a pocket", &barrel(), &block, 0.5);
}

#[test]
fn a_pocket_from_side_to_side() {
    let block = block((-1.0, 1.0), (-0.5, 0.5), (1.5, 3.0));
    pocket("a wide pocket", &barrel(), &block, 1.0);
}

#[test]
fn a_pocket_past_the_barrels_middle() {
    let block = block((0.0, 1.0), (-0.5, 0.5), (0.5, 3.0));
    pocket("a deep pocket", &barrel(), &block, 1.5);
}

#[test]
fn a_pocket_that_ends_at_the_rims_corner() {
    let block = block((0.0, 1.0), (0.2, 1.0), (1.5, 3.0));
    pocket("a pocket at a corner", &barrel(), &block, 0.4);
}

#[test]
fn a_hole_through_both_caps() {
    let block = block((0.0, 1.0), (-0.5, 0.5), (-1.0, 3.0));
    pocket("a hole", &barrel(), &block, 2.0);
}

#[test]
fn a_pocket_in_the_small_end_of_a_frustum() {
    let frustum = loft_of_degree(1, [1.0, 1.5].map(square), &[0.0, 2.0]);
    let block = block((0.0, 1.0), (-0.5, 0.5), (-1.0, 0.5));
    pocket("a frustum", &frustum, &block, 0.5);
}

/// The wall leans in under the rim, so the block's side leaves the loft
/// below it: at `z` the loft's half-width is `0.6 + 0.2 z`.
#[test]
fn a_notch_in_the_wide_end_of_a_frustum() {
    let frustum = loft_of_degree(1, [0.6, 1.0].map(square), &[0.0, 2.0]);
    let block = block((0.0, 1.0), (-0.5, 0.5), (1.5, 3.0));
    pocket("a flared frustum", &frustum, &block, 0.475);
}

/// **A pocket whose side stands half a zero off the rim's plane is flush
/// with it, and one from 0.99 zeros to five off it refuses by name**, on
/// either side of the rim. At 0.99 zeros the loft's wall, which leans under
/// the rim, or its corner is what the crossing reader leaves undecided.
#[test]
fn a_pocket_beside_the_rims_plane_is_flush_or_refuses() {
    let loft = barrel();
    let zero = geom_core::Band::linear(tol()).unwrap().zero();
    let beside = |zeros: f64| block((0.0, 1.0 + zeros * zero), (-0.5, 0.5), (1.5, 3.0));
    for zeros in [0.5, -0.5] {
        // The loft is wider than the pocket below the rim, so they share the
        // pocket's own width, up to the square of what it stands off.
        let shared = 0.5 * (1.0 + zeros * zero);
        all_build(&format!("{zeros} zeros off"), &loft, &beside(zeros), shared);
    }
    for zeros in [0.99, 1.5, 5.0, -0.99, -1.5, -5.0] {
        let block = beside(zeros);
        for answer in [
            topo::boolean::union(&loft, &block, tol()),
            topo::boolean::subtract(&loft, &block, tol()),
        ] {
            let refused = answer.err();
            assert!(
                matches!(
                    refused,
                    Some(
                        BooleanError::Escalated(..) | BooleanError::SplineCrossingUnsettled { .. }
                    )
                ),
                "{zeros} zeros off: {refused:?}"
            );
        }
    }
}

/// **A block whose edge lies along the wall inside it still refuses**, at the
/// crossing reader and so before its place on the wall is asked: at `z = 0.5`
/// the wall stands at `x = 1.3`.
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
            matches!(
                refused,
                Some(BooleanError::SplineCrossingUnsettled {
                    why: Unsettled::Floor,
                    ..
                })
            ),
            "{refused:?}"
        );
    }
}

/// **A loft that leaves its bottom plane flat refuses a rod set in that
/// plane at the crossing reader**, its walk at its floor or its cap by ε,
/// before its rim's place on the wall is asked: within the band of the
/// plane the wall runs a stretch past its end
/// (`work/sectarms/a-wall-that-grazes-its-end-plane-is-beside-an-edge-within-the-band-of-it.md`).
#[test]
fn a_loft_that_leaves_its_foot_flat_refuses_before_the_parting() {
    // The middle station stands where the walls' second row of control
    // points falls within some 1e-5 of the foot.
    let flat = loft(
        [1.0, 1.5, 2.0].map(square),
        &[0.0, 0.157_725_447_421_488_2, 1.0],
    );
    let below = stacked_at(&[-1.0]).remove(0);
    let side = |x: f64| (Point2::new(x, 0.0), 1.0);
    let rod = prism_on(below, vec![side(1.000_03), side(-0.000_03)], 1.0, tol());
    let rod = finished("the rod", rod, tol());
    let refused = topo::boolean::union(&flat, &rod, tol()).err();
    assert!(
        matches!(
            refused,
            Some(BooleanError::SplineCrossingUnsettled {
                why: Unsettled::Floor | Unsettled::Spent(_),
                ..
            })
        ),
        "{refused:?}"
    );
}

/// A prism along z over `z` whose section is the triangle from the axis to
/// `p` and `q`, the side to `p` in the plane of the loft's corner edge there.
fn wedge(p: Span, q: Span, z: Span) -> Solid {
    let at = |(x, y): Span| (Point2::new(x, y), 0.0);
    let foot = SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(0.0, 0.0, z.0)));
    let made = prism_on(foot, vec![at((0.0, 0.0)), at(p), at(q)], z.1 - z.0, tol());
    finished("the wedge", made, tol())
}

/// What a wedge over an eighth of the plane takes of a square of half-width
/// `h`, `part` of it.
fn eighth(z: Span, half: impl Fn(f64) -> f64, part: f64) -> f64 {
    part * integral(z, |z| 0.5 * half(z) * half(z))
}

/// **A wedge whose side holds part of a loft's corner edge** is united with
/// the loft, taken from it and kept in common with it. The corner edge is a
/// spline in the plane of that side, straight here, and both walls that meet
/// there are on one side of the plane.
#[test]
fn a_wedge_on_a_frustums_corner_edge() {
    let frustum = loft_of_degree(1, [1.0, 1.5].map(square), &[0.0, 2.0]);
    let half = |z: f64| 1.0 + 0.25 * z;
    for (top, end) in [(1.0, 1.0), (2.0, 2.0), (2.5, 2.0)] {
        let wedge = wedge((3.0, 3.0), (0.0, 3.0), (0.5, top));
        let shared = eighth((0.5, end), half, 1.0);
        pocket(&format!("to {top}"), &frustum, &wedge, shared);
    }
}

/// As [`a_wedge_on_a_frustums_corner_edge`], for corner edges that bow in the
/// plane, below the loft's middle and across it, at two corners, and in the
/// side of a wedge that is sharper.
#[test]
fn a_wedge_on_a_barrels_corner_edge() {
    for (told, p, q, z, part) in [
        ("across the middle", (3.0, 3.0), (0.0, 3.0), (0.5, 1.5), 1.0),
        ("below the middle", (3.0, 3.0), (0.0, 3.0), (0.5, 0.9), 1.0),
        ("another corner", (-3.0, 3.0), (-3.0, 0.0), (0.5, 1.5), 1.0),
        (
            "a sharp wedge",
            (3.0, 3.0),
            (1.0, 3.0),
            (0.5, 1.5),
            2.0 / 3.0,
        ),
    ] {
        let shared = eighth(z, half_width, part);
        pocket(told, &barrel(), &wedge(p, q, z), shared);
    }
}

/// A degree-1 loft that turns 20° as it rises, its foot turned `from`
/// degrees, with a block that runs along x whose slanted side holds the loft's
/// first corner edge between two heights, and the volume the two share.
fn turned_loft_and_block(from: f64) -> (Solid, Solid, f64) {
    let ring = |half: f64, degrees: f64| {
        let (s, c) = degrees.to_radians().sin_cos();
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
            .map(|(x, y): Span| (half * (x * c - y * s), half * (x * s + y * c)))
    };
    let (foot, head) = (ring(1.0, from), ring(1.5, from + 20.0));
    let polygon = |of: [Span; 4]| RawLoop::polygon(of.map(|(x, y)| Point2::new(x, y)));
    let loft = loft_of_degree(1, [foot, head].map(polygon), &[0.0, 2.0]);
    let corner_at = |k: usize, z: f64| {
        let ((x, y), (u, v)) = (foot[k], head[k]);
        (x + 0.5 * z * (u - x), y + 0.5 * z * (v - y))
    };
    let (low, high) = (0.5, 1.5);
    let at = |y: f64, z: f64| (Point2::new(y, z), 0.0);
    let section = vec![
        at(0.0, low),
        at(corner_at(0, low).1, low),
        at(corner_at(0, high).1, high),
        at(0.0, high),
    ];
    let plane = SketchPlane::from_frame(RigidMotion::axes_yz(Point3::new(-1.0, 0.0, 0.0)));
    let block = finished("the block", prism_on(plane, section, 4.0, tol()), tol());
    let shared = integral((low, high), |z| {
        let top = corner_at(0, z).1;
        let mut ring: Vec<Span> = (0..4).map(|k| corner_at(k, z)).collect();
        for inside in [
            &(|p: Span| p.0 + 1.0) as &dyn Fn(Span) -> f64,
            &|p| p.1,
            &|p| top - p.1,
        ] {
            ring = clipped(&ring, inside);
        }
        let next = ring.iter().cycle().skip(1);
        let twice = ring.iter().zip(next).map(|(p, q)| p.0 * q.1 - q.0 * p.1);
        0.5 * twice.sum::<f64>()
    });
    (loft, block, shared)
}

/// **A block that holds a turned loft's corner edge in its side**, both walls
/// at the edge clear of that side, is united with the loft where the block is
/// given first, and the block less the loft and their common part build too.
/// With the loft first the join refuses, a ring on a wall unread
/// (`work/sectarms/a-block-on-a-turned-lofts-corner-edge-refuses-in-one-operand-order.md`).
#[test]
fn a_block_on_a_turned_lofts_corner_edge_builds_with_the_block_first() {
    let (loft, block, shared) = turned_loft_and_block(35.0);
    let (vl, vb) = (volume(&loft).0, volume(&block).0);
    let told = "a turned loft";
    for (op, answer, want) in [
        (
            "the common part",
            topo::boolean::intersect(&block, &loft, tol()),
            shared,
        ),
        (
            "the union",
            topo::boolean::union(&block, &loft, tol()),
            vl + vb - shared,
        ),
        (
            "the block less it",
            topo::boolean::subtract(&block, &loft, tol()),
            vb - shared,
        ),
    ] {
        holds(told, op, (&loft, &block), built(told, answer), want);
    }
    for answer in [
        topo::boolean::intersect(&loft, &block, tol()),
        topo::boolean::union(&loft, &block, tol()),
        topo::boolean::subtract(&loft, &block, tol()),
    ] {
        let refused = answer.err();
        assert!(
            matches!(refused, Some(BooleanError::Join(_))),
            "{refused:?}"
        );
    }
}

/// **Where the block's side holds the turned loft's foot edge too**, one
/// wall's control point stands on that side at the foot, and the block less
/// the loft refuses: which side the wall leaves to is not read off such a row
/// (`work/sectarms/a-wall-that-keeps-to-one-side-refuses-by-its-control-points.md`).
/// The other answers build, but at ε 1e-6, where the wall bends too little for
/// the band to tell it from flat and every one escalates.
#[test]
fn a_block_that_holds_a_turned_lofts_foot_and_corner_edges_is_united_with_it() {
    let (loft, block, shared) = turned_loft_and_block(0.0);
    let less = topo::boolean::subtract(&block, &loft, tol()).err();
    if geom_core::Band::linear(tol()).unwrap().zero() > 1e-7 {
        for refused in [less, topo::boolean::union(&loft, &block, tol()).err()] {
            assert!(
                matches!(refused, Some(BooleanError::Escalated(..))),
                "{refused:?}"
            );
        }
        return;
    }
    let told = "a turned loft and its foot";
    all_but_the_block_less_the_loft_build(told, &loft, &block, shared);
    the_block_first_unites(told, &loft, &block, shared);
    assert!(
        matches!(
            less,
            Some(BooleanError::EdgeInFace {
                gap: topo::EdgeInFaceGap::SideTurns,
                ..
            })
        ),
        "{less:?}"
    );
}

/// **With a wall of the turned loft on each side of the block's**, the
/// section of the wall that the block's side cuts is not found
/// (`work/sectarms/a-block-on-a-turned-lofts-corner-edge-refuses-in-one-operand-order.md`).
#[test]
fn a_block_whose_side_parts_a_turned_lofts_walls_refuses() {
    let (loft, block, _) = turned_loft_and_block(-20.0);
    let refused = topo::boolean::union(&loft, &block, tol()).err();
    assert!(
        matches!(
            refused,
            Some(BooleanError::GermSectionUnbuilt { .. } | BooleanError::Escalated(..))
        ),
        "{refused:?}"
    );
}
