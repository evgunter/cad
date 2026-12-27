//! **A round wall that stands clear of a leaned one combines with it**: a
//! post on a base little wider than itself, a peg beside the post, a disc or a
//! pin inside it, and the same in a leaned bore; then a ball, a cone and a
//! ring. No plane or common axis parts most of these pairs. Every result has a
//! closed form.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};
use std::sync::Arc;

use crate::a_box_and_a_leaned_wall_combine_as_their_twins::{
    OPS, adds_up, combine, encloses, four, held, same,
};
use crate::a_plane_splits_a_leaned_wall::{LEAN, tol, volume};
use crate::an_arc_extrudes_along_any_lean::profile;
use ::profile::SketchPlane;
use geom_core::test_support::rigid;
use geom_core::{Affine3, Decide, Interval, Mat3, Point2, Point3, RigidMotion, UnitVec3, Vec3};
use sweep::test_support::shear::twins;
use sweep::test_support::{ball_poled_z, finished, revolved_about_y};
use topo::{AtRestBody, AtRestPolicy, BooleanResult};

pub(crate) type Loop = Vec<(f64, f64, f64)>;

pub(crate) fn disc(x: f64, y: f64, r: f64) -> Loop {
    vec![(x + r, y, 1.0), (x - r, y, 1.0)]
}

pub(crate) fn slab() -> Loop {
    vec![
        (-5.0, -5.0, 0.0),
        (5.0, -5.0, 0.0),
        (5.0, 5.0, 0.0),
        (-5.0, 5.0, 0.0),
    ]
}

/// `loops` from the height `lo`, along `v`.
pub(crate) fn solid<T: Decide + AtRestPolicy>(
    loops: &[Loop],
    lo: f64,
    v: [f64; 3],
) -> Arc<T::Finished> {
    let at = Point3::new(T::zero(), T::zero(), T::from_f64(lo));
    let loops: Vec<&'static [_]> = loops.iter().map(|l| &*l.clone().leak()).collect();
    let [body, _] = twins(&profile::<T>(SketchPlane::xy_at(at), &loops), v, tol());
    body
}

/// Which leaned body, the tool's loops and heights, and what the two share.
type Case = (&'static str, bool, Vec<Loop>, (f64, f64), f64);

fn cases() -> Vec<Case> {
    let (post, bore) = (false, true);
    let one = |x, y, r| vec![disc(x, y, r)];
    vec![
        ("a base", post, one(0.0, 0.0, 1.5), (-0.5, 0.0), 0.0),
        ("a snug base", post, one(0.0, 0.0, 1.1), (-0.5, 0.0), 0.0),
        ("a peg beside", post, one(2.0, 0.0, 0.5), (0.5, 1.0), 0.0),
        (
            "a hole beside",
            post,
            vec![slab(), disc(2.0, 0.0, 0.5)],
            (0.5, 1.0),
            0.5 * PI,
        ),
        (
            "a disc inside",
            post,
            one(0.3, -0.1, 0.5),
            (0.5, 1.0),
            0.125 * PI,
        ),
        (
            "a pin through",
            post,
            one(0.3, -0.1, 0.2),
            (-1.0, 3.0),
            0.08 * PI,
        ),
        (
            "a disc in a bore",
            bore,
            one(0.3, -0.1, 0.5),
            (0.5, 1.0),
            0.0,
        ),
        (
            "a pin in a bore",
            bore,
            one(0.3, -0.1, 0.2),
            (0.0, 2.0),
            0.0,
        ),
        (
            "a pin out of both ends of a bore",
            bore,
            one(0.3, -0.1, 0.2),
            (-1.0, 3.0),
            0.0,
        ),
    ]
}

pub(crate) fn leaned<T: Decide + AtRestPolicy>(bore: bool) -> Arc<T::Finished> {
    let one = disc(0.0, 0.0, 1.0);
    let loops = if bore { vec![slab(), one] } else { vec![one] };
    solid::<T>(&loops, 0.0, LEAN)
}

/// **Each combines as its closed form says.**
///
/// Mutants, each red: `elliptic_gap` never asked; its slabs never cut; its
/// wall read inside alone, or outside alone.
#[test]
fn a_round_wall_clear_of_a_leaned_one_combines() {
    for (what, bore, loops, (lo, hi), shared) in cases() {
        let body = leaned::<f64>(bore);
        let tool = solid::<f64>(&loops, lo, [0.0, 0.0, hi - lo]);
        let got = four(what, &body, &tool);
        same(what, got[1].volume, (shared, 0.0));
        adds_up(what, &got, volume(what, &body), volume(what, &tool));
    }
}

/// A sketch loop turned once about its y-axis, which is stood upright.
pub(crate) fn turned(loop_: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let verts = loop_
        .iter()
        .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
        .collect();
    let body = revolved_about_y(verts, sweep::Revolution::Full, tol());
    let x = UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0));
    let up = RigidMotion::rotation(x, FRAC_PI_2).unwrap();
    finished("turned", topo::transform_rigid(&body, &up).unwrap(), tol())
}

/// **A ball, a cone and a ring clear of a leaned wall combine with it**, by
/// the same proof, which reads a partner by its cover alone.
///
/// Mutant, red on the balls: `sphere_extent_scan` refusing an elliptic wall
/// that the ball's box reaches.
#[test]
fn a_ball_a_cone_and_a_ring_clear_of_a_leaned_wall_combine() {
    let (post, bore) = (leaned::<f64>(false), leaned::<f64>(true));
    let ball = |x, y| {
        let at = Vec3::new(x, y, 1.0);
        finished("the ball", ball_poled_z(0.5, at, tol()), tol())
    };
    let cone = turned(&[
        (0.0, 0.0, 0.0),
        (0.5, 0.0, 0.0),
        (0.2, 1.0, 0.0),
        (0.0, 1.0, 0.0),
    ]);
    let ring = turned(&[(0.4, 1.0, 1.0), (0.2, 1.0, 1.0)]);
    let round = turned(&[(2.6, 1.0, 1.0), (2.0, 1.0, 1.0)]);
    let of_ring = 2.0 * PI * PI * 0.3 * 0.01;
    for (what, body, tool, shared) in [
        ("a ball inside", &post, &ball(0.35, -0.2), PI / 6.0),
        ("a ball beside", &post, &ball(2.2, 0.1), 0.0),
        ("a ball in a bore", &bore, &ball(0.35, -0.2), 0.0),
        ("a cone inside", &post, &cone, 0.13 * PI),
        ("a cone in a bore", &bore, &cone, 0.0),
        ("a ring inside", &post, &ring, of_ring),
        ("a ring in a bore", &bore, &ring, 0.0),
        ("a ring round it", &post, &round, 0.0),
    ] {
        let got = four(what, body, tool);
        same(what, got[1].volume, (shared, 0.0));
        adds_up(what, &got, volume(what, body), volume(what, tool));
    }
}

/// An obround of half-length 1.5 and end radius 0.5.
fn obround() -> Loop {
    vec![
        (-1.0, -0.5, 0.0),
        (1.0, -0.5, 1.0),
        (1.0, 0.5, 0.0),
        (-1.0, 0.5, 1.0),
    ]
}

/// The lean of a slot along its length: its end arc moves over a pin, and its
/// flat sides stay at `y = ±0.5`.
const ALONG: [f64; 3] = [0.1, 0.0, 1.0];

/// **A pin slides the whole length of a leaned slot**, though in places it
/// stands across the chord of the slot's end arc, where it is neither inside
/// the arc's whole wall nor off the face's hull. A ball there too, and the
/// obround post on a disc that ends between the chord and the arc.
///
/// Mutant: the partner read whole and not past the chord
/// (`elliptic_gap::Wall::past`).
#[test]
fn a_pin_slides_the_length_of_a_leaned_slot() {
    let slot = solid::<f64>(&[slab(), obround()], 0.0, ALONG);
    let whole = volume("the slab", &slot);
    let apart = |what: &str, body: &AtRestBody<f64>, of: (f64, f64), tool: &AtRestBody<f64>| {
        let got = four(what, body, tool);
        same(what, got[1].volume, (0.0, 0.0));
        adds_up(what, &got, of, volume(what, tool));
    };
    for r in [0.2, 0.35, 0.45] {
        // From the middle to a hundredth short of the end arc at its foot.
        for x in [0.0, 0.5, 0.7, 0.75, 0.9, 1.49 - r] {
            let pin = solid::<f64>(&[disc(x, 0.0, r)], 0.2, [0.0, 0.0, 0.6]);
            apart(&format!("a pin of {r} at {x}"), &slot, whole, &pin);
        }
    }
    let at = Vec3::new(0.8, 0.0, 0.5);
    let ball = finished("the ball", ball_poled_z(0.35, at, tol()), tol());
    apart("a ball", &slot, whole, &ball);
    let post = solid::<f64>(&[obround()], 0.0, ALONG);
    let under = solid::<f64>(&[disc(0.0, 0.0, 1.05)], -0.5, [0.0, 0.0, 0.5]);
    apart("a disc under", &post, volume("the post", &post), &under);
}

/// How much of an upright pin of radius `r` at `at`, its axis in the slot,
/// stands out of the slot below the height `top`: at each height, what lies
/// between the slot's edge and the pin's along each ray from the pin's axis.
fn outside_the_slot((x, y): (f64, f64), r: f64, top: f64) -> f64 {
    let (rays, slices) = (1 << 16, 1 << 6);
    let turn = 2.0 * PI / f64::from(rays);
    let slice = |z: f64| {
        let d = x - (1.0 + ALONG[0] * z);
        (0..rays)
            .map(|k| {
                let (s, c) = (turn * (f64::from(k) + 0.5)).sin_cos();
                let side = (0.5_f64.copysign(s) - y) / s;
                let (b, q) = (d * c + y * s, d * d + y * y - 0.25);
                let arc = (b * b - q).max(0.0).sqrt() - b;
                let edge = if d + side * c > 0.0 { arc } else { side };
                (r * r - edge * edge).max(0.0) * 0.5 * turn
            })
            .sum::<f64>()
    };
    (0..slices)
        .map(|k| slice(top * (f64::from(k) + 0.5) / f64::from(slices)))
        .sum::<f64>()
        * top
        / f64::from(slices)
}

/// **A pin at the slot's end arc is told by where it stands**: clear of it by
/// a hundred ε it combines, on it it refuses, and across it by a thousandth it
/// is cut there. Through a flat side short of the arc it is cut by the side
/// alone, and through the side so near its end that it meets the arc too, by
/// both.
#[test]
fn a_pin_that_meets_the_slots_end_arc_is_not_let_by() {
    let slot = solid::<f64>(&[slab(), obround()], 0.0, ALONG);
    let pin = |x: f64, y: f64| solid::<f64>(&[disc(x, y, 0.35)], 0.0, [0.0, 0.0, 1.0]);
    // Nearest at the slot's foot, where the arc's centre is at x = 1.
    for (gap, builds) in [(1e-3, true), (100.0 * tol().eps(), true), (0.0, false)] {
        for (op, name) in OPS.iter().enumerate() {
            let got = combine(op, &slot, &pin(1.15 - gap, 0.0));
            assert_eq!(got.is_ok(), builds, "{gap}, {name}: {got:?}");
        }
    }
    // Across it by a thousandth, over the pin's lowest hundredth; and through
    // the side and the arc both, all the way up.
    for ((x, y), top, pad) in [((1.151, 0.0), 0.01, 1e-10), ((0.75, 0.3), 1.0, 1e-7)] {
        let what = format!("a pin at {x}, {y}");
        let got = combine(1, &slot, &pin(x, y)).unwrap_or_else(|e| panic!("{what}: {e}"));
        let want = outside_the_slot((x, y), 0.35, top);
        same(&what, held(&what, got).volume, (want, pad));
    }
    let what = "through the flat side";
    let through = pin(0.6, 0.3);
    let got = four(what, &slot, &through);
    let (r, d): (f64, f64) = (0.35, 0.2);
    let segment = r * r * (d / r).acos() - d * (r * r - d * d).sqrt();
    same(what, got[1].volume, (segment, 0.0));
    adds_up(what, &got, volume(what, &slot), volume(what, &through));
}

/// **A level rod let into a leaned post is never let by as clear of it**,
/// however the two are turned: here by 0.0577, where the rod's planes run along
/// the wall's axis but for a rounding. Clear of the wall it
/// combines at the same attitudes, and on it it refuses. Let in, the two walls
/// cross in one loop that no edge of either meets, which the kernel certifies
/// and has no cut for, on walls of any section.
///
/// Mutant: a section made without asking whether it is shorter than its face
/// (`elliptic_gap::Wall::section`), which answers an empty meet.
#[test]
fn a_level_rod_let_into_a_leaned_post_is_not_let_by() {
    const V: [f64; 3] = [
        -1.3953549723952794,
        -0.31755388595743567,
        1.2869130605979624,
    ];
    const R: f64 = 0.5316285314050073;
    let from = Vec3::new(0.9058886748248258, -0.2693789074323186, 1.2654173444441306);
    let along = Vec3::new(-0.7021203879489923, 0.7120582566239623, 0.0);
    let into = [
        Vec3::new(0.41600194252250544, 0.8941969330452606, 0.16539113866816338),
        Vec3::new(
            -0.9017087929597385,
            0.429169379824915,
            -0.052296234279240676,
        ),
        Vec3::new(
            -0.11774394471306564,
            -0.12737930896793018,
            0.9848405328428858,
        ),
    ];
    let motion = |z: Vec3<f64>, x: Vec3<f64>, at: Vec3<f64>| {
        let z = z.normalize();
        let x = (x - z * z.dot(x)).normalize();
        let axes = Mat3::from_cols(x, z.cross(x), z);
        rigid(&Affine3::from_parts(axes, at), tol())
    };
    let turned = motion(into[2], into[0], Vec3::new(0.0, 0.0, 0.0));
    let moved = |what: &str, body: &AtRestBody<f64>, by: &RigidMotion<f64>| {
        finished(what, topo::transform_rigid(body, by).unwrap(), tol())
    };
    let post = solid::<f64>(&[disc(0.0, 0.0, 1.0)], 0.0, V);
    let rod = solid::<f64>(&[disc(0.0, 0.0, R)], 0.0, [0.0, 0.0, 2.7564509301315603]);
    // Out of the wall: square to the rod and to the post's axis.
    let out = along.cross(Vec3::new(V[0], V[1], V[2])).normalize();
    let out = if out.dot(from) > 0.0 { out } else { -out };
    let up = Vec3::new(0.0, 0.0, 1.0);
    let laid = |gap: f64| {
        moved(
            "the rod",
            &rod,
            &motion(along, up, from + out * (gap + 0.0577)),
        )
    };
    let [inside, on, clear] = [-0.0577, 0.0, 0.01].map(laid);
    let mut r = test_utils::fuzz::start("a level rod in a post");
    let mut some = || Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
    // The reviewer's attitude, and more: which last places the cosine is left
    // with is the attitude's.
    let attitudes: Vec<_> = core::iter::once(turned)
        .chain(
            (0..test_utils::fuzz::scaled(120))
                .map(|_| motion(some(), some(), Vec3::new(0.0, 0.0, 0.0))),
        )
        .collect();
    for (i, turned) in attitudes.iter().enumerate() {
        let post = moved("the post", &post, turned);
        for (what, rod, builds) in [
            ("in", &inside, false),
            ("on", &on, false),
            ("off", &clear, true),
        ] {
            let rod = moved("the rod", rod, turned);
            // All four at the first, and at the rest the meet, which came out
            // empty.
            let ops = if i == 0 { 0..OPS.len() } else { 1..2 };
            for op in ops {
                let got = combine(op, &post, &rod);
                let what = format!("{what} at {turned:?}, {}: {got:?}", OPS[op]);
                assert_eq!(got.is_ok(), builds, "{what}");
            }
        }
    }
}

/// **At `Interval` each result encloses what the point scalar builds.**
#[test]
fn a_round_wall_clear_of_a_leaned_one_combines_at_the_enclosure_scalar() {
    for (name, bore, loops, (lo, hi), _) in cases() {
        let up = [0.0, 0.0, hi - lo];
        let (body, tool) = (leaned::<f64>(bore), solid::<f64>(&loops, lo, up));
        let (wide_body, wide_tool) = (leaned::<Interval>(bore), solid::<Interval>(&loops, lo, up));
        for (op, op_name) in OPS.iter().enumerate() {
            let what = format!("{name}, {op_name}");
            let at: BooleanResult<f64> =
                combine(op, &body, &tool).unwrap_or_else(|e| panic!("{what}: {e}"));
            let wide = combine(op, &wide_body, &wide_tool)
                .unwrap_or_else(|e| panic!("{what}, boxed: {e:?}"));
            encloses(&what, &wide, &held(&what, at));
        }
    }
}

/// **A level rod that touches a leaned post, or is let into it, is never clear
/// of it, however the pair is turned.** The rod's axis lies in the planes
/// of the post's rims, so on paper a slab's plane runs along the rod's wall;
/// turned, it runs along it to a rounding, and the section there is 1e16 long.
///
/// Mutant: a section made without asking whether it is shorter than its face.
#[test]
fn a_rod_let_into_a_leaned_post_is_never_clear() {
    let turned = |body: &AtRestBody<f64>, by: &RigidMotion<f64>| {
        finished("turned", topo::transform_rigid(body, by).unwrap(), tol())
    };
    let post = solid::<f64>(&[disc(0.0, 0.0, 1.0)], 0.0, [0.7, 0.0, 2.0]);
    let (r, long) = (0.4, 2.0);
    let rod = solid::<f64>(&[disc(0.0, 0.0, r)], -0.5 * long, [0.0, 0.0, long]);
    // The post's section square to its axis, by its two semi-axes, and the
    // contact where the wall's normal is at 45° to both.
    let axis = Vec3::new(0.7, 0.0, 2.0).normalize();
    let (u, w) = (
        Vec3::new(0.0, 1.0, 0.0),
        axis.cross(Vec3::new(0.0, 1.0, 0.0)),
    );
    let short = axis.z;
    let normal = (u + w).normalize();
    let h = (1.0 + short * short).sqrt();
    let contact = u * (1.0 / h) + w * (short * short / h) + Vec3::new(0.35, 0.0, 1.0);
    let level = UnitVec3::squared(Vec3::new(0.0, 0.0, 1.0).cross(normal));
    for depth in [0.0, 0.03] {
        let middle = Vec3::new(0.0, 0.0, 0.0) + contact + normal * (r - depth);
        let turn = level.get().y.atan2(level.get().x);
        let z = UnitVec3::squared(Vec3::new(0.0, 0.0, 1.0));
        let y = UnitVec3::squared(Vec3::new(0.0, 1.0, 0.0));
        let laid = turned(&rod, &RigidMotion::rotation(y, FRAC_PI_2).unwrap());
        let laid = turned(&laid, &RigidMotion::rotation(z, turn).unwrap());
        let laid = turned(&laid, &RigidMotion::translation(middle).unwrap());
        let mut lost = Vec::new();
        for i in 1..=60 {
            let about = UnitVec3::squared(Vec3::new(0.3, -0.5, 0.8));
            let by = RigidMotion::rotation(about, 0.05 * f64::from(i)).unwrap();
            if let Ok(met) = combine(1, &turned(&post, &by), &turned(&laid, &by)) {
                lost.push((i, held("the meet", met).volume));
            }
        }
        assert!(
            lost.is_empty(),
            "let in {depth}: answered at the turns {lost:?}"
        );
    }
}

/// **A disc that crosses an obround's flat side, its round edge near the end
/// arc's wall**, where a piece of that edge is told clear of the wall by its
/// whole length and not by its middle.
///
/// Mutant: a piece cleared by its middle (`conic_elliptic::clear`), which
/// blames the kernel in all four.
#[test]
fn a_disc_in_an_obrounds_side_is_read_piece_by_piece() {
    let v = [-2.498723618257258, 2.086874206735246, 1.6195980981713953];
    let post = solid::<f64>(&[obround()], 0.0, v);
    let (lo, hi) = (0.3320457477264984, 0.9518177719524047);
    let at = disc(-0.9903753600546263, 0.8271378149959698, 0.2226970593179508);
    let tool = solid::<f64>(&[at], lo, [0.0, 0.0, hi - lo]);
    let what = "the disc in the side";
    let got = four(what, &post, &tool);
    adds_up(what, &got, volume(what, &post), volume(what, &tool));
}
