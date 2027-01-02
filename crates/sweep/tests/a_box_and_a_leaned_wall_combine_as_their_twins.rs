//! **A body of plane faces unites with, meets and is taken from a body
//! whose arcs were extruded at a lean**, through its elliptic walls. Each
//! result is held to the upright twin's, whose walls are round and whose
//! tool is the sheared one ([`sweep::test_support::shear`]), and to the
//! laws that hold with no twin: what the two share is counted once in the
//! union and is gone from each difference.
//!
//! The shear changes how far a plane stands from a wall, so the poses in
//! the band of tangency are asked of the leaned body alone.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use crate::a_plane_splits_a_leaned_wall::{
    DISC, LEAN, SHALLOW, axial, both, elliptic_walls, tol, volume,
};
use crate::an_arc_extrudes_along_any_lean::{BORE, Bulges, CONCAVE, OBROUND, ROUNDED, profile};
use geom_core::test_support::RawEnds as _;
use geom_core::{Arc2, Bounds, Decide, Interval, Point2};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::test_support::brick;
use sweep::test_support::shear::{HalfSpace, Shear, body_of_planes, twins};
use topo::{
    AtRestBody, AtRestPolicy, BooleanDecision, BooleanError, BooleanResult, ValidationError,
};

/// Two arcs that bow apart, of two circles.
const LENS: Bulges = &[(0.8, 0.0, 0.4), (-0.8, 0.0, 0.6)];
/// Two arcs that bow one way, of two circles.
const LUNE: Bulges = &[(1.0, 0.0, 1.0), (-1.0, 0.0, -0.4)];

/// A post leaned so far that its section is twenty times as long as wide.
const FAR: [f64; 3] = [40.0, 0.0, 2.0];

type Planes = Vec<HalfSpace>;
pub(crate) type Got<T> = Result<BooleanResult<T>, BooleanError>;

/// The box that a tool is cut from, clear of every tool's own planes.
fn within(v: [f64; 3]) -> [(f64, f64); 3] {
    let g = if v == FAR { 990.0 } else { 80.0 };
    [(-g, g); 3]
}

fn tool(planes: &[HalfSpace], v: [f64; 3]) -> AtRestBody<f64> {
    body_of_planes(planes, within(v), tol())
}

/// The union, what the two share, the post less the tool and the tool less
/// the post.
pub(crate) const OPS: [&str; 4] = ["the union", "the meet", "post less tool", "tool less post"];

pub(crate) fn combine<T>(op: usize, post: &AtRestBody<T>, tool: &AtRestBody<T>) -> Got<T>
where
    T: AtRestPolicy<Finished = AtRestBody<T>> + Decide + Bounds,
{
    match op {
        0 => topo::union(post, tool, tol()),
        1 => topo::intersect(post, tool, tol()),
        2 => topo::subtract(post, tool, tol()),
        _ => topo::subtract(tool, post, tol()),
    }
}

/// What a result holds: its volume and pad, and how many faces, edges and
/// vertices bound it.
#[derive(Debug)]
pub(crate) struct Held {
    pub(crate) volume: (f64, f64),
    cells: [usize; 3],
}

/// What `got` holds, its body passing the census with its own records.
///
/// *Not yet*: the census leaves some pairs of a wall and a face near it
/// undecided, in either twin and seldom in both, so those are let by
/// (`work/lathe/a-boolean-cuts-no-elliptic-cylinder-wall.md`), and on a body
/// where two round walls meet ([`cornered`]) a touch there.
pub(crate) fn held(what: &str, got: BooleanResult<f64>) -> Held {
    match got {
        BooleanResult::Empty => Held {
            volume: (0.0, 0.0),
            cells: [0; 3],
        },
        BooleanResult::Body(b) => {
            let body = &b.body;
            let cornered = cornered(body);
            for found in topo::validate_pseudomanifold(body, body.records(), tol())
                .err()
                .unwrap_or_default()
            {
                assert!(
                    matches!(
                        found,
                        ValidationError::CensusUndecidable { .. }
                            | ValidationError::CensusEscalated { .. }
                    ) || cornered
                        && matches!(
                            found,
                            ValidationError::BoundaryCrossesItselfUndecided { .. }
                        ),
                    "{what}: the census: {found:?}"
                );
            }
            Held {
                volume: volume(what, body),
                cells: [
                    body.faces().count(),
                    body.edges().count(),
                    body.vertices().count(),
                ],
            }
        }
    }
}

/// Whether an edge of the body lies between two cylinder walls, of either kind,
/// that are not one surface.
fn cornered(body: &AtRestBody<f64>) -> bool {
    use geom::SurfaceKind::{Cylinder, EllipticCylinder};
    let surface = |f| body.face_surface(f).unwrap();
    body.edges().any(|(e, _)| {
        let [f, g] = topo::edge_faces(body, e).map(surface);
        [f, g].map(|s| matches!(s.kind(), Cylinder | EllipticCylinder)) == [true; 2]
            && format!("{f:?}") != format!("{g:?}")
    })
}

/// The four results over one pair of bodies.
pub(crate) fn four(what: &str, post: &AtRestBody<f64>, tool: &AtRestBody<f64>) -> [Held; 4] {
    core::array::from_fn(|op| {
        let what = format!("{what}, {}", OPS[op]);
        let got = combine(op, post, tool).unwrap_or_else(|e| panic!("{what}: {e}"));
        held(&what, got)
    })
}

fn sum((a, p): (f64, f64), (b, q): (f64, f64)) -> (f64, f64) {
    (a + b, p + q)
}

/// A result at the enclosure scalar has as many faces as `at`, and its
/// volume holds `at`'s.
pub(crate) fn encloses(what: &str, wide: &BooleanResult<Interval>, at: &Held) {
    let BooleanResult::Body(wide) = wide else {
        assert_eq!(at.cells, [0; 3], "{what}: nothing at the enclosure scalar");
        return;
    };
    let sum = topo::mass_properties(
        &wide.body,
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .unwrap_or_else(|e| panic!("{what}: {e}"))
    .enclosure;
    let (lo, hi) = (sum.volume.lo(), sum.volume.hi());
    let slack = at.volume.1 + sum.volume_pad.hi() + 1e-12;
    assert_eq!(wide.body.faces().count(), at.cells[0], "{what}");
    assert!(
        lo - slack <= at.volume.0 && at.volume.0 <= hi + slack && hi - lo <= 1e-3,
        "{what}: {} in [{lo}, {hi}]",
        at.volume.0
    );
}

/// Two volumes agree within their pads and rounding, which grows with them.
pub(crate) fn same(what: &str, (a, pad): (f64, f64), (b, more): (f64, f64)) {
    let slack = pad + more + 1e-11 * (1.0 + a.abs() + b.abs());
    assert!(
        (a - b).abs() <= slack,
        "{what}: {a} ± {pad:e} against {b} ± {more:e}"
    );
}

/// The four results count what the bodies share as they must, with no twin.
pub(crate) fn adds_up(
    what: &str,
    [union, meet, less, rest]: &[Held; 4],
    post: (f64, f64),
    tool: (f64, f64),
) {
    let shared = meet.volume;
    for (law, a, b) in [
        (
            "the union and the meet",
            sum(union.volume, shared),
            sum(post, tool),
        ),
        ("the post's two parts", sum(less.volume, shared), post),
        ("the tool's two parts", sum(rest.volume, shared), tool),
    ] {
        same(&format!("{what}: {law}"), a, b);
    }
}

fn hs(o: [f64; 3], n: [f64; 3]) -> HalfSpace {
    HalfSpace::new(o, n)
}

fn a_box(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Planes {
    let side = |i: usize, at: f64, sign: f64| {
        let (mut o, mut n) = ([0.0; 3], [0.0; 3]);
        (o[i], n[i]) = (at, sign);
        hs(o, n)
    };
    [x, y, z]
        .into_iter()
        .enumerate()
        .flat_map(|(i, (lo, hi))| [side(i, lo, -1.0), side(i, hi, 1.0)])
        .collect()
}

/// A block whose sides run along `v`: between `from` and `to` along the
/// normal at the angle `a`, `half` to each side across it, and between two
/// levels.
fn along(v: [f64; 3], a: f64, (from, to): (f64, f64), half: f64, (lo, hi): (f64, f64)) -> Planes {
    let (n, t) = (axial(v, a), axial(v, a + FRAC_PI_2));
    let at = |n: [f64; 3], d: f64| n.map(|c| c * d);
    vec![
        hs(at(n, from), at(n, -1.0)),
        hs(at(n, to), n),
        hs(at(t, -half), at(t, -1.0)),
        hs(at(t, half), t),
        hs([0.0, 0.0, lo], [0.0, 0.0, -1.0]),
        hs([0.0, 0.0, hi], [0.0, 0.0, 1.0]),
    ]
}

/// Tools posed about the middle of a body extruded along `v` whose first
/// loop starts at `(x0, y0)`, each clear of tangency with its walls.
fn tools(v: [f64; 3], (x0, y0): (f64, f64)) -> Vec<(&'static str, Planes)> {
    let [x, y, z] = v.map(|c| 0.5 * c);
    let g = if v == FAR { 45.0 } else { 8.0 };
    let level = (z - 0.21 * v[2].abs(), z + 0.17 * v[2].abs());
    let (lo, hi) = (v[2].min(0.0), v[2].max(0.0));
    let beyond = if v[2] > 0.0 {
        (v[2], v[2] + 1.0)
    } else {
        (v[2] - 1.0, v[2])
    };
    vec![
        (
            "right through, along x",
            a_box((-g, g), (y - 0.3, y + 0.25), level),
        ),
        (
            "right through, along y",
            a_box((x - 0.33, x + 0.21), (-g, g), level),
        ),
        (
            "right through the caps",
            a_box((x - 0.13, x + 0.21), (y - 0.11, y + 0.12), (-g, g)),
        ),
        (
            "a corner inside",
            a_box((x + 0.2, g), (y + 0.1, g), (level.0, g)),
        ),
        (
            "the other corner inside",
            a_box((-g, x - 0.2), (-g, y - 0.1), (-g, level.1)),
        ),
        (
            "a pocket along y",
            a_box((x - 0.33, x + 0.21), (y + 0.2, g), level),
        ),
        (
            "a pocket along x",
            a_box((x + 0.2, g), (y - 0.3, y + 0.25), level),
        ),
        ("half a slab", a_box((-g, g), (y + 0.13, g), level)),
        ("flush with a cap", a_box((-g, g), (-g, g), (lo, z))),
        (
            "a notch flush with a cap",
            a_box((x + 0.1, g), (-g, g), (z, hi)),
        ),
        (
            "standing on a cap",
            a_box((v[0] - 0.4, g), (v[1] - 0.3, g), beyond),
        ),
        (
            "a face through a seam vertex",
            a_box((x0, g), (y0 - 0.4, y0 + 0.5), (-g, g)),
        ),
        (
            "an edge through a seam vertex",
            a_box((x0, g), (y0, g), (lo, g)),
        ),
        (
            "inside the body",
            a_box((x - 0.05, x + 0.05), (y - 0.05, y + 0.05), level),
        ),
        ("round the body", a_box((-g, g), (-g, g), (-g, g))),
        (
            "along the wall, through its axis",
            along(v, 0.7, (0.0, 6.0), 6.0, level),
        ),
        (
            "along the wall, off its axis",
            along(v, 0.7, (0.21, 6.0), 6.0, level),
        ),
        (
            "along the wall, through its seams",
            along(v, 0.0, (0.0, 6.0), 6.0, level),
        ),
        (
            "a strip along the wall",
            along(v, 0.7, (0.21, 6.0), 0.2, level),
        ),
        (
            "a slot along the wall",
            along(v, 1.9, (-6.0, 6.0), 0.15, level),
        ),
        (
            "a wedge",
            vec![
                hs([0.0, y - 0.35, 0.0], [0.0, -1.0, 0.0]),
                hs([0.0, y + 0.3, 0.0], [0.0, 1.0, 0.0]),
                hs([x - 0.4, 0.0, z], [-0.5, 0.0, 1.0]),
                hs([x - 0.4, 0.0, z], [-0.5, 0.0, -1.0]),
                hs([g, 0.0, 0.0], [1.0, 0.0, 0.0]),
            ],
        ),
        (
            "a leaning post of lines",
            vec![
                hs([x - 0.3, 0.0, z], [-1.0, 0.0, 0.4]),
                hs([x + 0.3, 0.0, z], [1.0, 0.0, -0.4]),
                hs([0.0, y - 0.2, z], [0.0, -1.0, -0.3]),
                hs([x, y + 0.2, z], [0.1, 1.0, 0.3]),
                hs([0.0, 0.0, -7.0], [0.0, 0.0, -1.0]),
                hs([0.0, 0.0, 7.0], [0.0, 0.0, 1.0]),
            ],
        ),
    ]
}

/// Each tool combines with the leaned body as its shear does with the
/// upright one, in all four ways. Where the upright twin refuses, the leaned
/// body may, and nothing is compared: how often that is, is returned.
fn as_their_twins<S: AsRef<str>>(
    name: &str,
    [leaned, upright]: &[Arc<AtRestBody<f64>>; 2],
    v: [f64; 3],
    tools: impl IntoIterator<Item = (S, Planes)>,
) -> usize {
    let name = format!("{name} along {v:?}");
    assert!(elliptic_walls(leaned) > 0, "{name}: no elliptic wall");
    let whole = volume(&name, leaned);
    let shear = Shear::uprighting(v);
    let mut refused = 0;
    for (tool_name, planes) in tools {
        let what = format!("{name}, {}", tool_name.as_ref());
        let [t, sheared] = [planes.clone(), shear.planes(&planes)].map(|p| tool(&p, v));
        let mut got = Vec::new();
        for (op, name) in OPS.iter().enumerate() {
            let what = format!("{what}, {name}");
            let Ok(twin) = combine(op, upright, &sheared) else {
                refused += 1;
                continue;
            };
            let a = combine(op, leaned, &t).unwrap_or_else(|e| panic!("{what}: {e}"));
            let (a, b) = (held(&what, a), held(&format!("{what}, upright"), twin));
            assert_eq!(a.cells, b.cells, "{what}: faces, edges and vertices");
            same(&what, a.volume, b.volume);
            got.push(a);
        }
        if let Ok(all) = <[Held; 4]>::try_from(got) {
            adds_up(&what, &all, whole, volume(&what, &t));
        }
    }
    refused
}

/// Every one of [`tools`], and how many results the upright twin refuses.
fn every_tool(name: &str, loops: &[Bulges], v: [f64; 3]) -> usize {
    let (x, y, _) = loops[0][0];
    as_their_twins(name, &both::<f64>(loops, v), v, tools(v, (x, y)))
}

/// At most `few` results went uncompared at an ε small beside the poses. At
/// a coarse one more of the poses are in some band of the upright twin's.
fn compared(refused: usize, few: usize) {
    let few = if tol().eps() < 1e-7 { few } else { few + 12 };
    assert!(refused <= few, "{refused} results of the twins refused");
}

#[test]
fn a_leaned_post_combines_as_its_twin() {
    compared(every_tool("the disc", &[DISC], LEAN), 0);
}

/// **A post whose wall is one face with one seam combines as its twin**: a
/// level cut goes round the wall and closes at the one site where it meets
/// the seam. The other posts' walls are two faces.
#[test]
fn a_leaned_post_of_one_wall_combines_as_its_twin() {
    let round = RawLoop::new([(
        Point2::new(1.0, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: 2.0 * PI,
        }),
    )]);
    let disc = Profile::new(SketchPlane::xy(), vec![round])
        .validate(tol())
        .unwrap();
    let bodies = twins(&disc, LEAN, tol());
    assert_eq!(elliptic_walls(&bodies[0]), 1);
    let tools = tools(LEAN, (1.0, 0.0));
    compared(as_their_twins("the seamed disc", &bodies, LEAN, tools), 0);
}

/// An edge through the obround's first vertex runs along one of its sides,
/// which the round twin refuses as well.
#[test]
fn a_leaned_obround_combines_as_its_twin() {
    compared(every_tool("the obround", &[OBROUND], LEAN), 1);
}

/// A bored wall. An edge through its first vertex runs along a side, as the
/// obround's does.
#[test]
fn a_leaned_bored_body_combines_as_its_twin() {
    let refused = every_tool("the bored rounded rectangle", &[ROUNDED, BORE], LEAN);
    compared(refused, 1);
}

/// A wall drawn in, whose section a face crosses more than twice.
#[test]
fn a_leaned_drawn_in_plate_combines_as_its_twin() {
    compared(every_tool("the drawn-in plate", &[CONCAVE], LEAN), 0);
}

/// **Two arcs of two circles that meet at a corner**: each cap's arc of one
/// wall ends on the other, and both its faces go into that wall's material, so
/// whether the arc lies in the wall's face is asked. It leaves the wall at the
/// corner, whether the walls bow apart, as the lens's do, or one way, as the
/// lune's.
///
/// *Not yet*, at an ε of `1e-6`: three tools with a side that leaves the lens's
/// wall within a thousandth of a radian, as in
/// [`a_side_nearly_in_the_wall_is_undecided_within_its_bend`] (`work/lathe/a-tools-side-nearly-in-the-wall-refuses-where-its-face-crosses-it.md`).
///
/// Mutant: the arc left unread in `slit::conic_or_line_on`, which refuses most
/// of what is built here.
#[test]
fn a_leaned_lens_combines_as_its_twin() {
    let shallow = [
        "right through, along x",
        "right through, along y",
        "a pocket along x",
    ];
    let bodies = both::<f64>(&[LENS], LEAN);
    let (near, rest): (Vec<_>, Vec<_>) = tools(LEAN, (0.8, 0.0))
        .into_iter()
        .partition(|t| shallow.contains(&t.0) && tol().eps() > 1e-7);
    compared(as_their_twins("the lens", &bodies, LEAN, rest), 0);
    for (name, planes) in near {
        for op in 0..OPS.len() {
            let got = combine(op, &bodies[0], &tool(&planes, LEAN));
            assert!(undecided_by_its_bend(&got), "{name}: {got:?}");
        }
    }
    compared(every_tool("the lune", &[LUNE], LEAN), 0);
}

/// Whether a combine refused on a side whose charge for the wall's bend did
/// not clear. The bend is charged at a bound on the wall's radius, so a charge
/// that does not clear is undecided, and never a tie.
fn undecided_by_its_bend<T>(got: &Result<T, BooleanError>) -> bool {
    matches!(got, Err(BooleanError::Escalated(asked))
        if asked.decision() == BooleanDecision::PierceCurvature)
}

/// **A tool's side is told from the wall only where it stands off it past the
/// wall's bend.** A block's level edge pierces the post where the block's
/// upright side lies almost in the wall's tangent plane. At a slope `s` a ray
/// clears a bend of radius `L` by `s²L/4` at most, and under ε that is no side.
///
/// Mutants: `bend_radius_about` ten thousand times over, which builds the first;
/// a hundredth of it, which refuses the last.
#[test]
fn a_side_nearly_in_the_wall_is_undecided_within_its_bend() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let [vx, vy, vz] = LEAN;
    let z = 0.42 * vz;
    let eps = tol().eps();
    for (clears, builds) in [(0.4, false), (400.0, true)] {
        let slope = (4.0 * clears * eps).sqrt();
        // The wall's normal has no part along z where the section's normal
        // stands square to the lean, and `slope` of it a little round.
        let square = vx.atan2(-vy);
        let a = square + slope * vz / vx.hypot(vy);
        let edge = a.sin() + 0.42 * vy;
        let block = a_box((-8.0, 8.0), (-8.0, edge), (z, 8.0));
        for (op, name) in OPS.iter().enumerate() {
            let got = combine(op, &post, &tool(&block, LEAN));
            let what = format!("{name}, clear by {clears} ε: {got:?}");
            if builds {
                assert!(got.is_ok(), "{what}");
            } else {
                assert!(undecided_by_its_bend(&got), "{what}");
            }
        }
    }
}

/// **A body of round and elliptic walls combines with boxes as its upright
/// twin does.** Under a lean of a part of ε a small arc's wall is round, its
/// rims level to the band, and a large one's elliptic: the two are neighbours,
/// smoothly on the oval and at a corner on the thin lens.
///
/// The leans are under the band over the bodies' height. Past it a box's
/// upright face and a leaned edge are apart by a length in the band, and a
/// body of flat walls refuses there too.
///
/// Mutant: a conic beside an elliptic wall left unread, which refuses the lens.
#[test]
fn a_body_of_round_and_elliptic_walls_combines_as_its_twin() {
    let quarter = core::f64::consts::SQRT_2 - 1.0;
    let half = 0.5_f64.sqrt();
    let (x, y) = (2.0 * half, 0.5 * half);
    // Quarter turns of radii 2 and 0.5, each tangent to the next.
    let oval = [(x, -y), (x, y), (-x, y), (-x, -y)].map(|(x, y)| (x, y, quarter));
    // Arcs of radii 0.05 and 1.
    let thin = [(0.05, 0.0, 1.0), (-0.05, 0.0, 0.025_02)];
    let (all, high) = ((-3.0, 3.0), (0.3, 0.6));
    let boxes = [
        ("level", all, all, high),
        ("half", (0.1, 3.0), all, high),
        ("over a joint", (1.2, 3.0), (0.1, 3.0), high),
        ("a strip out of the top", all, (0.2, 0.5), (0.3, 2.0)),
        ("right through", (1.3, 1.6), (0.2, 0.6), (-1.0, 2.0)),
        ("through the oval's joints", (x, 3.0), all, high),
        ("flush with a cap", (0.5, 3.0), (-3.0, 0.3), (0.0, 0.5)),
        ("half the lens", (0.01, 3.0), all, high),
        (
            "a corner of the lens",
            (0.03, 3.0),
            (-0.01, 3.0),
            (0.3, 1.6),
        ),
    ];
    for (name, section, lean, elliptic) in [
        ("the oval", &oval[..], 0.3, 2),
        ("the thin lens", &thin[..], 2.0, 1),
    ] {
        let lean = lean * tol().eps();
        let bodies = twins(
            &profile::<f64>(SketchPlane::xy(), &[&*section.to_vec().leak()]),
            [0.0, lean, 1.0],
            tol(),
        );
        let walls = |body: &AtRestBody<f64>, kind| {
            let of = |f| body.face_surface(f).unwrap().kind() == kind;
            body.faces().filter(|&(f, _)| of(f)).count()
        };
        let mixed = walls(&bodies[0], geom::SurfaceKind::EllipticCylinder);
        assert_eq!(mixed, elliptic, "{name}: elliptic walls");
        assert!(walls(&bodies[0], geom::SurfaceKind::Cylinder) > 0, "{name}");
        for (what, x, y, z) in boxes {
            let what = format!("{name}, {what}");
            let t = topo::test_support::finished(&what, brick::<f64>(x, y, z, tol()), tol());
            let [a, b] = [0, 1].map(|k| four(&what, &bodies[k], &t));
            adds_up(&what, &b, volume(&what, &bodies[1]), volume(&what, &t));
            for (a, b) in a.iter().zip(&b) {
                assert_eq!(a.cells, b.cells, "{what}: faces, edges and vertices");
                // A leaned slice stands off the upright one by less than the
                // lean, over an outline less than ten round.
                let off = (a.volume.0 - b.volume.0).abs();
                let slack = a.volume.1 + b.volume.1 + 1e-11 + 10.0 * lean;
                assert!(off <= slack, "{what}: {a:?} against {b:?}");
            }
        }
    }
}

/// A wall leaned to within `12°` of the sketch plane.
#[test]
fn a_post_leaned_shallow_combines_as_its_twin() {
    compared(every_tool("the disc", &[DISC], SHALLOW), 0);
}

#[test]
fn a_drawn_in_plate_leaned_shallow_combines_as_its_twin() {
    compared(every_tool("the drawn-in plate", &[CONCAVE], SHALLOW), 0);
}

/// *Not yet*, at an ε of `1e-6`: the obround cut along its wall off its
/// axis, where a tool's edge meets the wall so nearly along it that the
/// wall's bend over the crossing is no less than the band
/// (`work/lathe/a-plane-nearly-along-a-leaned-wall-refuses-where-a-round-one-builds.md`).
#[test]
fn an_obround_leaned_shallow_combines_as_its_twin() {
    let bodies = both::<f64>(&[OBROUND], SHALLOW);
    let (x, y, _) = OBROUND[0];
    let (graze, rest): (Vec<_>, Vec<_>) = tools(SHALLOW, (x, y))
        .into_iter()
        .partition(|t| t.0 == "along the wall, off its axis" && tol().eps() > 1e-7);
    compared(as_their_twins("the obround", &bodies, SHALLOW, rest), 0);
    for (name, planes) in graze {
        let got = combine(0, &bodies[0], &tool(&planes, SHALLOW));
        assert!(
            matches!(got, Err(BooleanError::Escalated { .. })),
            "{name}: {got:?}"
        );
    }
}

/// **A section twenty times as long as it is wide combines as its twin.**
///
/// The edge through the seam vertex is left out, and refuses: the wall falls
/// from it by less than ε over a third of a millimetre. On the obround, whose
/// flat side the block is flush with there, the meet and the post less the
/// tool combine as their twins (since SECTARMS PR 12111, which reads a
/// touching pair's `On` only for a ray that both its sectors hold); each
/// answer that builds is held to its twin, and the meet builds. *Not yet*: the
/// obround's others blame the kernel, as the round twin does in two of the four
/// (`work/lathe/a-block-flush-with-a-side-at-its-smooth-corner-blames-the-kernel.md`).
#[test]
fn a_post_leaned_far_combines_as_its_twin() {
    let eps = tol().eps();
    if !(1e-10..1e-7).contains(&eps) {
        test_utils::vacuity::stood_down(
            "ε outside 1e-10 to 1e-7",
            "the section's ends bend at a radius of 0.05: a coarse band is no less than \
             their bend over a crossing, and the least is in the rounding of poses 40 across",
        );
        return;
    }
    let through = "an edge through a seam vertex";
    let shear = Shear::uprighting(FAR);
    for (name, loops) in [("the disc", &[DISC][..]), ("the obround", &[OBROUND])] {
        let (x, y, _) = loops[0][0];
        let bodies = both::<f64>(loops, FAR);
        let (seam, rest): (Vec<_>, Vec<_>) =
            tools(FAR, (x, y)).into_iter().partition(|t| t.0 == through);
        compared(as_their_twins(name, &bodies, FAR, rest), 0);
        let planes = &seam[0].1;
        let [t, sheared] = [planes.clone(), shear.planes(planes)].map(|p| tool(&p, FAR));
        for (op, op_name) in OPS.iter().enumerate() {
            let got = combine(op, &bodies[0], &t);
            let what = format!("{name}, {through}, {op_name}");
            if name == "the obround" && (got.is_ok() || *op_name == "the meet") {
                let twin = combine(op, &bodies[1], &sheared);
                let twin = twin.unwrap_or_else(|e| panic!("{what}, upright: {e}"));
                let got = got.unwrap_or_else(|e| panic!("{what}: {e}"));
                let (a, b) = (held(&what, got), held(&format!("{what}, upright"), twin));
                assert_eq!(a.cells, b.cells, "{what}: faces, edges and vertices");
                same(&what, a.volume, b.volume);
                continue;
            }
            let named = match got {
                Err(BooleanError::CurvedPierceUnsupported { .. }) => name == "the disc",
                Err(BooleanError::ClassificationInvariant { .. }) => name == "the obround",
                _ => false,
            };
            assert!(named, "{what}: {got:?}");
        }
    }
}

/// A block about a point of [`FAR`]'s post, turned by the angles `turned`
/// about its own axes, `half` as long each way.
fn turned_block(at: [f64; 2], turned: [f64; 3], half: [f64; 3]) -> Planes {
    let mut axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for (k, a) in turned.into_iter().enumerate() {
        let ((s, c), [i, j]) = (a.sin_cos(), [(k + 1) % 3, (k + 2) % 3]);
        let (p, q): ([f64; 3], [f64; 3]) = (axes[i], axes[j]);
        axes[i] = core::array::from_fn(|x| c * p[x] + s * q[x]);
        axes[j] = core::array::from_fn(|x| c * q[x] - s * p[x]);
    }
    let [round, along] = at;
    let o: [f64; 3] = [
        round.cos() + along * FAR[0],
        round.sin() + along * FAR[1],
        along * FAR[2],
    ];
    axes.into_iter()
        .zip(half)
        .flat_map(|(n, h)| {
            [1.0, -1.0].map(|way| {
                hs(
                    core::array::from_fn(|x| o[x] + way * h * n[x]),
                    n.map(|c| way * c),
                )
            })
        })
        .collect()
}

/// **A block at any attitude combines with a post twenty times as long as wide
/// as its twin**, round the section and along the post, where its edges run far
/// past the wall's sharp ends.
///
/// Mutant: a far point's side read off the normal of the wall point found for
/// it (`elliptic_wall::nearest`), which refuses some of these as the kernel's
/// fault.
#[test]
fn a_turned_block_combines_with_a_post_leaned_far_as_its_twin() {
    let eps = tol().eps();
    if !(1e-10..1e-7).contains(&eps) {
        test_utils::vacuity::stood_down(
            "ε outside 1e-10 to 1e-7",
            "as `a_post_leaned_far_combines_as_its_twin`",
        );
        return;
    }
    let blocks = (0..24_u8).map(|k| {
        let k = f64::from(k);
        let turn = |by: f64| (by * k).rem_euclid(2.0 * PI);
        let size = |by: f64| 0.2 + 1.3 * (by * k).fract();
        let planes = turned_block(
            [turn(2.4), 0.2 + 0.6 * (0.618_034 * k).fract()],
            [0.3 + turn(1.7), 0.5 + turn(2.9), 0.9 + turn(0.7)],
            [size(0.324_72), size(0.754_88), size(0.569_84)],
        );
        (format!("block {k}"), planes)
    });
    compared(
        as_their_twins("the disc", &both::<f64>(&[DISC][..], FAR), FAR, blocks),
        0,
    );
}

/// A prism along `v` whose keel is the ruling through the sketch point `p`,
/// opening from it about the sketch direction at the angle `toward`, between
/// two levels.
fn keel(p: [f64; 2], toward: f64, (lo, hi): (f64, f64)) -> Planes {
    let (one, two) = (axial(LEAN, toward + 0.5 + PI), axial(LEAN, toward - 0.5));
    let p = [p[0], p[1], 0.0];
    let back: [f64; 3] = core::array::from_fn(|i| -(one[i] + two[i]));
    let len = back[0].hypot(back[1]).hypot(back[2]);
    let o = core::array::from_fn(|i| p[i] + 0.8 * back[i] / len);
    vec![
        hs(p, one),
        hs(p, two),
        hs(o, back),
        hs([0.0, 0.0, lo], [0.0, 0.0, -1.0]),
        hs([0.0, 0.0, hi], [0.0, 0.0, 1.0]),
    ]
}

/// **A tool whose edge lies on the wall along a ruling combines as its
/// twin**: from outside, from inside and across it, amid the wall and at its
/// seam, short of the caps, flush with them and past them. So does an edge
/// through a point of the wall.
///
/// The post less a keel that stands inside it leaves a cusp at the ruling,
/// which the round twin refuses as well.
#[test]
fn a_tool_with_an_edge_on_the_wall_combines_as_its_twin() {
    let bodies = both::<f64>(&[DISC], LEAN);
    let h = LEAN[2];
    let mut tools = Vec::new();
    for (at, a) in [("amid the wall", 0.4f64), ("at the seam", 0.0)] {
        let p = [a.cos(), a.sin()];
        for (runs, z) in [
            ("short of the caps", (0.3 * h, 0.7 * h)),
            ("flush with them", (0.0, h)),
            ("past them", (-0.5 * h, 1.5 * h)),
        ] {
            tools.push((format!("a keel outside {at}, {runs}"), keel(p, a, z)));
            tools.push((format!("a keel inside {at}, {runs}"), keel(p, a + PI, z)));
        }
        let mid = (0.3 * h, 0.7 * h);
        tools.push((format!("a keel across {at}"), keel(p, a + 1.2, mid)));
        let q = [p[0] + 0.5 * LEAN[0], p[1] + 0.5 * LEAN[1], 0.5 * h];
        let (y, z) = ((q[1], q[1] + 0.45), (q[2] - 0.2, q[2] + 0.3));
        tools.push((format!("an edge out {at}"), a_box((q[0], q[0] + 0.6), y, z)));
        tools.push((format!("an edge in {at}"), a_box((q[0] - 0.6, q[0]), y, z)));
    }
    compared(as_their_twins("the disc", &bodies, LEAN, tools), 6);
}

/// How far a plane at the unit normal `axial(LEAN, a)` and `d` from the axis
/// meets the sketch plane from the axis there, both along the sketch.
fn in_the_sketch(a: f64, d: f64) -> f64 {
    let n = axial(LEAN, a);
    d / n[0].hypot(n[1])
}

/// **What a post shares with a tool holds its closed form**, with no twin:
/// the shared region's every level section is one plane figure, or its two
/// ends lean and cross no cap, so its volume is an area by a height. The
/// union and both differences follow by addition.
#[test]
fn a_posts_meets_hold_their_closed_forms() {
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let whole = (PI * LEAN[2], 0.0);
    let (level, tall) = ((0.6, 1.3), 1.3 - 0.6);
    let far = (-6.0, 6.0);
    let segment = |d: f64| {
        let c = in_the_sketch(0.7, d);
        c.acos() - c * (1.0 - c * c).sqrt()
    };
    let slot = {
        let c = in_the_sketch(1.9 + FRAC_PI_2, 0.15);
        2.0 * (c * (1.0 - c * c).sqrt() + c.asin())
    };
    let leaning = {
        let mut planes = a_box((-8.0, 8.0), (-8.0, 8.0), (-1.0, 3.0));
        for (t, sign) in [(0.35, -1.0), (0.65, 1.0)] {
            let o = LEAN.map(|c| t * c);
            planes.push(hs(o, [0.2 * sign, -0.1 * sign, sign]));
        }
        planes
    };
    let quarter = {
        let mut planes = along(LEAN, 0.7, (0.0, 6.0), 6.0, level);
        planes.push(hs([0.0; 3], axial(LEAN, 0.7 + FRAC_PI_2)));
        planes
    };
    for (name, planes, shared) in [
        (
            "a level slab",
            a_box((-8.0, 8.0), (-8.0, 8.0), level),
            PI * tall,
        ),
        (
            "a slab on the cap",
            a_box((-8.0, 8.0), (-8.0, 8.0), (0.0, 1.3)),
            PI * 1.3,
        ),
        ("a leaning slab", leaning, PI * LEAN[2] * 0.3),
        (
            "half the post",
            along(LEAN, 0.7, (0.0, 6.0), 6.0, level),
            0.5 * PI * tall,
        ),
        ("a quarter of it", quarter, 0.25 * PI * tall),
        (
            "a segment",
            along(LEAN, 0.7, (0.21, 6.0), 6.0, level),
            segment(0.21) * tall,
        ),
        ("a slot", along(LEAN, 1.9, far, 0.15, level), slot * tall),
        (
            "all of it",
            a_box((-8.0, 8.0), (-8.0, 8.0), (-1.0, 3.0)),
            whole.0,
        ),
    ] {
        let t = tool(&planes, LEAN);
        let got = four(name, &post, &t);
        same(name, got[1].volume, (shared, 0.0));
        adds_up(name, &got, whole, volume(name, &t));
    }
}

/// A block along a wall leaned by `v`, whose one side is `d` out from the plane that
/// touches the circle of radius `r` about `(0, y)` where the plane's normal
/// at the angle `a` points out; `out` takes the block on the far side of
/// that plane, and otherwise it stands on the circle's side.
fn beside(v: [f64; 3], (y, r): (f64, f64), a: f64, d: f64, out: bool) -> Planes {
    let (n, t) = (axial(v, a), axial(v, a + FRAC_PI_2));
    let (one, two) = (0.25 * v[2], 0.8 * v[2]);
    let o = [r * a.sin() + d * n[0], y - r * a.cos() + d * n[1], d * n[2]];
    let at = |n: [f64; 3], d: f64| -> [f64; 3] { core::array::from_fn(|i| o[i] + d * n[i]) };
    let back = |n: [f64; 3]| n.map(|c| -c);
    let (lo, hi) = if out { (0.0, 1.5) } else { (-1.5, 0.0) };
    vec![
        hs(at(n, lo), back(n)),
        hs(at(n, hi), n),
        hs(at(t, -0.7), back(t)),
        hs(at(t, 0.9), t),
        hs([0.0, 0.0, one.min(two)], [0.0, 0.0, -1.0]),
        hs([0.0, 0.0, one.max(two)], [0.0, 0.0, 1.0]),
    ]
}

/// **A block that touches the wall along a ruling shares nothing with the
/// post**, to within ε of it, at a ruling amid the wall and at a seam; one
/// in the band refuses typed; and one let in past it builds.
#[test]
fn a_block_beside_a_leaned_wall_is_read_by_the_wall() {
    let eps = tol().eps();
    let bodies = both::<f64>(&[DISC], LEAN);
    let post = &bodies[0];
    let whole = (PI * LEAN[2], 0.0);
    for a in [0.3, 1.0, FRAC_PI_2, 4.0] {
        for d in [0.0, 0.3 * eps, -0.3 * eps] {
            let what = format!("touching at {a}, off by {d:e}");
            let t = tool(&beside(LEAN, (0.0, 1.0), a, d, true), LEAN);
            let got = four(&what, post, &t);
            assert_eq!(got[1].cells, [0; 3], "{what}: they share a body");
            adds_up(&what, &got, whole, volume(&what, &t));
        }
        for d in [3.0 * eps, -3.0 * eps] {
            let t = tool(&beside(LEAN, (0.0, 1.0), a, d, true), LEAN);
            for (op, name) in OPS.iter().enumerate() {
                let got = combine(op, post, &t);
                assert!(
                    matches!(got, Err(BooleanError::Escalated { .. })),
                    "in band at {a}, off by {d:e}, {name}: {got:?}"
                );
            }
        }
        let let_in = beside(LEAN, (0.0, 1.0), a, -0.2, true);
        let let_in = [(format!("let in at {a}"), let_in)];
        compared(as_their_twins("the disc", &bodies, LEAN, let_in), 0);
    }
}

/// **A block that touches a wall leaned far out of the upright at its seam
/// combines as its twin.** The seam stands off the ends of the section's
/// axes, so the wall's normal there does not point from its axis.
///
/// *Not yet*, at an ε of `1e-6`: the slenderest two touched amid their walls,
/// where how far a wall runs from the ruling is known to the ratio of its
/// semi-axes alone, and its sagitta does not show at the nearer end of that
/// (`work/lathe/a-touch-on-a-slender-wall-knows-its-run-to-the-ratio-of-its-axes.md`).
///
/// Mutant: the way from the axis for the normal in `FaceSector::chord`.
#[test]
fn a_block_that_touches_an_oval_wall_at_its_seam_combines_as_its_twin() {
    for v in [[3.0, -2.0, 0.65], [-3.0, -2.0, 1.0], [2.0, -5.0, 1.5]] {
        let bodies = both::<f64>(&[DISC], v);
        for a in [FRAC_PI_2, -FRAC_PI_2, 1.0] {
            let block = beside(v, (0.0, 1.0), a, 0.0, true);
            if tol().eps() > 1e-7
                && a == 1.0
                && let Err(why) = combine(0, &bodies[0], &tool(&block, v))
            {
                assert!(
                    matches!(
                        why,
                        BooleanError::TangencyUnsupported | BooleanError::Escalated { .. }
                    ),
                    "{v:?}, touching at {a}: {why:?}"
                );
                continue;
            }
            let block = [(format!("touching at {a}"), block)];
            compared(as_their_twins("the disc", &bodies, v, block), 0);
        }
    }
}

/// **A block that fills a bore up to one of its rulings combines with the
/// plate as its twin.** *Not yet*, and at the round bore alike, which this
/// row holds: what the two share, whose two sides close on the ruling
/// (`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`),
/// and any of the four at the bore's seam ruling
/// (`work/tang/a-face-touching-a-bore-along-its-seam-ruling-refuses-an-invariant-where-its-ends-slant.md`).
#[test]
fn a_block_that_touches_a_leaned_bore_combines_as_its_twin() {
    let [plate, upright] = both::<f64>(&[ROUNDED, BORE], LEAN);
    let whole = volume("the plate", &plate);
    for a in [0.3, 1.0, 4.0] {
        let what = format!("touching at {a}");
        let planes = beside(LEAN, (0.1, 0.6), a, 0.0, false);
        let t = tool(&planes, LEAN);
        let sheared = tool(&Shear::uprighting(LEAN).planes(&planes), LEAN);
        for (post, t) in [(&plate, &t), (&upright, &sheared)] {
            let got = combine(1, post, t);
            assert!(
                matches!(got, Err(BooleanError::CarryRefused { .. })),
                "{what}: {got:?}"
            );
        }
        let [a, b] = [(&plate, &t), (&upright, &sheared)].map(|(post, t)| {
            [0, 2, 3].map(|op| {
                let what = format!("{what}, {}", OPS[op]);
                let got = combine(op, post, t).unwrap_or_else(|e| panic!("{what}: {e}"));
                held(&what, got)
            })
        });
        for (a, b) in a.iter().zip(&b) {
            assert_eq!(a.cells, b.cells, "{what}");
            same(&what, a.volume, b.volume);
        }
        // With no meet to count, the union and either difference tell the
        // two bodies apart.
        same(&what, a[0].volume, sum(a[1].volume, volume(&what, &t)));
        same(&what, a[0].volume, sum(a[2].volume, whole));
    }
}

/// **A tool's curved face is a bar only where it meets the wall**: a slab
/// bored clear of the post combines as one with no bore does, less the bore,
/// and one whose bore crosses the wall, its rims with it, takes from the post
/// what the bore leaves: at each height, the two circles' lens.
#[test]
fn a_bored_slab_combines_where_its_bore_is_clear_of_the_wall() {
    const SLAB: Bulges = &[
        (0.3, -3.0, 0.0),
        (6.0, -3.0, 0.0),
        (6.0, 3.0, 0.0),
        (0.3, 3.0, 0.0),
    ];
    const CLEAR: Bulges = &[(5.0, 0.0, 1.0), (4.0, 0.0, 1.0)];
    const ACROSS: Bulges = &[(1.6, 0.0, 1.0), (0.6, 0.0, 1.0)];
    let upright = [0.0, 0.0, 1.5];
    let [post, _] = both::<f64>(&[DISC], LEAN);
    let whole = (PI * LEAN[2], 0.0);
    let [plain, _] = both::<f64>(&[SLAB], upright);
    let [bored, _] = both::<f64>(&[SLAB, CLEAR], upright);
    let solid = four("the slab", &post, &plain);
    let got = four("the bored slab", &post, &bored);
    same("what they share", got[1].volume, solid[1].volume);
    adds_up(
        "the bored slab",
        &got,
        whole,
        volume("the bored slab", &bored),
    );

    let [crossed, _] = both::<f64>(&[SLAB, ACROSS], upright);
    let what = "bored across the wall";
    let got = held(
        what,
        combine(1, &post, &crossed).unwrap_or_else(|e| panic!("{what}: {e}")),
    );
    let lens = |z: f64| {
        let (r, near) = (0.5_f64, 1.0_f64);
        let d = (1.1 - LEAN[0] / LEAN[2] * z).hypot(LEAN[1] / LEAN[2] * z);
        let (x, y) = (
            (d * d + near * near - r * r) / (2.0 * d),
            (d * d + r * r - near * near) / (2.0 * d),
        );
        let segment = |r: f64, x: f64| r * r * (x / r).acos() - x * (r * r - x * x).sqrt();
        segment(near, x) + segment(r, y)
    };
    let n = 4096;
    let step = upright[2] / f64::from(n);
    let taken = (0..n)
        .flat_map(|k| {
            [0.5 - 0.5 / 3_f64.sqrt(), 0.5 + 0.5 / 3_f64.sqrt()].map(|x| f64::from(k) + x)
        })
        .map(|k| lens(k * step) * step / 2.0)
        .sum::<f64>();
    same(
        what,
        got.volume,
        (solid[1].volume.0 - taken, solid[1].volume.1 + 1e-10),
    );
}

/// **A tool's edge that runs past the wall in the band of touching it is
/// undecided as a wall's roots are**, and one let in past it combines as its
/// twin.
///
/// Mutant: `reduce::crossing_decision` naming a cone's roots.
#[test]
fn an_edge_grazing_the_wall_is_undecided_as_a_walls_roots() {
    let bodies = both::<f64>(&[DISC], LEAN);
    let a = 1.0f64;
    let n = axial(LEAN, a);
    let t = [a.cos(), a.sin(), 0.0];
    let s = [
        n[1] * t[2] - n[2] * t[1],
        n[2] * t[0] - n[0] * t[2],
        n[0] * t[1] - n[1] * t[0],
    ];
    let beside = |d: f64| -> Planes {
        let on = [a.sin(), -a.cos(), 0.0];
        let o: [f64; 3] = core::array::from_fn(|i| on[i] + 0.5 * LEAN[i] + d * n[i]);
        let at = |v: [f64; 3], d: f64| -> [f64; 3] { core::array::from_fn(|i| o[i] + d * v[i]) };
        let face = |sign: f64| -> [f64; 3] { core::array::from_fn(|i| -n[i] + sign * s[i]) };
        vec![
            hs(o, face(1.0)),
            hs(o, face(-1.0)),
            hs(at(n, 0.4), n),
            hs(at(t, 0.5), t),
            hs(at(t, -0.6), t.map(|c| -c)),
        ]
    };
    let eps = tol().eps();
    for d in [3.0 * eps, -3.0 * eps] {
        let edge = tool(&beside(d), LEAN);
        for (op, what) in OPS.iter().enumerate() {
            let got = combine(op, &bodies[0], &edge);
            assert!(
                matches!(
                    &got,
                    Err(BooleanError::CurvedPierceEscalated { asked, .. })
                        if matches!(asked.decision(), BooleanDecision::WallRoots(_))
                ),
                "{d:e} off, {what}: {got:?}"
            );
        }
    }
    let let_in = [
        ("an edge let in", beside(-0.2)),
        ("an edge clear", beside(0.1)),
    ];
    compared(as_their_twins("the disc", &bodies, LEAN, let_in), 0);
}

/// **At `Interval` a box combines with a leaned post and encloses what the
/// `f64` op holds.** *Not yet*: a tool with a side along the wall
/// (`work/lathe/a-plane-nearly-along-a-leaned-wall-refuses-where-a-round-one-builds.md`),
/// and at the least ε eight of the twelve boxes, whose sections are enclosed about
/// as wide as the band
/// (`work/lathe/a-leaning-cut-of-an-elliptic-wall-refuses-at-interval-near-a-round-section.md`).
#[test]
fn a_leaned_post_combines_at_the_enclosure_scalar() {
    let posts = [DISC, OBROUND].map(|section| {
        let [wide, _] = both::<Interval>(&[section], LEAN);
        let [post, _] = both::<f64>(&[section], LEAN);
        (wide, post)
    });
    let [x, y, z] = LEAN.map(|c| 0.5 * c);
    let level = (z - 0.42, z + 0.34);
    let least = tol().eps() < 1e-10;
    let mut undecided = Vec::new();
    let far = (-8.0, 8.0);
    for (post, name, across, up, over) in [
        (0, "right through, along x", far, (y - 0.3, y + 0.25), level),
        (
            0,
            "right through the caps",
            (x - 0.13, x + 0.21),
            (y - 0.11, y + 0.12),
            far,
        ),
        (
            0,
            "a corner inside",
            (x + 0.2, 8.0),
            (y + 0.1, 8.0),
            (level.0, 8.0),
        ),
        (
            0,
            "a pocket along y",
            (x - 0.33, x + 0.21),
            (y + 0.2, 8.0),
            level,
        ),
        (0, "half a slab", far, (y + 0.13, 8.0), level),
        (0, "flush with a cap", far, far, (0.0, z)),
        (
            0,
            "a notch flush with a cap",
            (x + 0.1, 8.0),
            far,
            (z, LEAN[2]),
        ),
        (
            0,
            "a face through a seam vertex",
            (1.0, 8.0),
            (-0.4, 0.5),
            far,
        ),
        (
            0,
            "inside the body",
            (x - 0.05, x + 0.05),
            (y - 0.05, y + 0.05),
            level,
        ),
        (0, "round the body", far, far, far),
        (
            1,
            "right through the obround",
            far,
            (y - 0.3, y + 0.25),
            level,
        ),
        // An edge through the centre of the obround's rounded end.
        (
            1,
            "a corner on the wall's axis",
            (-1.0, 8.0),
            (-0.9, 0.0),
            far,
        ),
    ] {
        let (wide_post, post) = &posts[post];
        let wide_box =
            topo::test_support::finished(name, brick::<Interval>(across, up, over, tol()), tol());
        let t = topo::test_support::finished(name, brick::<f64>(across, up, over, tol()), tol());
        for (op, op_name) in OPS.iter().enumerate() {
            let what = format!("{name}, {op_name}");
            let got = combine(op, post, &t).unwrap_or_else(|e| panic!("{what}: {e}"));
            let wide = combine(op, wide_post, &wide_box);
            if let (true, Err(why)) = (least, &wide) {
                undecided.push(format!("{what}: {why}"));
                continue;
            }
            let wide = wide.unwrap_or_else(|e| panic!("{what}, boxed: {e:?}"));
            encloses(&what, &wide, &held(&what, got));
        }
    }
    assert!(undecided.len() <= 32, "undecided: {undecided:#?}");
}
