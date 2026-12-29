//! **Two faces on one plane that meet along a line share no area, whatever
//! rounding their edges on it carry** ([`super::overlap`],
//! `crate::touch_arc::reads`).
//!
//! On a body turned off the axes the two copies of the line are a rounding
//! apart in direction. The boundary pass reads them as one run, and their
//! carriers, followed far past the edges, part.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::test_support::fixture;
use geom_core::{
    Band, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, SymRetry, SymRules, Tol,
};

use super::overlap::{CarrierRegion, RegionMeets, region_meeting};
use super::{
    BooleanBody, BooleanOp, BooleanResult, Held, MemberFace, SweepStrategy, boolean_op_with,
};
use crate::AtRestBody;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::props::AtRestPolicy;
use crate::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};

// Gated to where the run is read, and where what a face holds is.
test_utils::gated_to![
    "crates/geom-brep/src/curve_face.rs",
    "crates/geom-brep/src/curve_pair/",
    "crates/topo/src/boolean/overlap.rs",
    "crates/topo/src/boolean/holdings.rs",
    "crates/topo/src/touch_arc.rs",
];

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A box's forms.
const BUDGET: SymBudget = SymBudget {
    max_terms: 4096,
    max_degree: 128,
};

/// How many poses the strip is read in: upright, and turned off every axis.
const POSES: u32 = 24;

type Turn = [[f64; 3]; 3];

fn pose(k: u32) -> Turn {
    if k == 0 {
        return [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    }
    let k = f64::from(k);
    let [(sa, ca), (sb, cb), (sc, cc)] =
        [0.7 * k + 0.3, 1.1 * k + 0.2, 1.9 * k + 0.5].map(f64::sin_cos);
    [
        [ca * cb, ca * sb * sc - sa * cc, ca * sb * cc + sa * sc],
        [sa * cb, sa * sb * sc + ca * cc, sa * sb * cc - ca * sc],
        [-sb, cb * sc, cb * cc],
    ]
}

/// The point `at` of the body's own frame, turned.
fn turned<T: Decide>(turn: &Turn, at: [T; 3]) -> Point3<T> {
    let row = |r: [f64; 3]| {
        fixture::<T>(r[0]) * at[0] + fixture::<T>(r[1]) * at[1] + fixture::<T>(r[2]) * at[2]
    };
    Point3::new(row(turn[0]), row(turn[1]), row(turn[2]))
}

/// The prism over a `(y, z)` profile along x, turned, and its face at the
/// lesser x. A corner's `z` over 1 is `1 + far` in place of 2.
fn prism<T: Decide + AtRestPolicy>(
    turn: &Turn,
    profile: &[(f64, f64)],
    x: (f64, f64),
    far: T,
) -> (Body<T>, FaceKey) {
    let mut body = Body::<T>::new();
    let map = |y: f64, z: f64, x: f64| {
        let z = if z > 1.0 {
            fixture::<T>(1.0) + far
        } else {
            fixture(z)
        };
        turned(turn, [fixture(x), fixture(y), z])
    };
    let made = prism_ops(&mut body, profile, x, map, FaceGeometry::Certified, tol());
    describe_as_intersections(&mut body, tol());
    (body, made.bottom.face)
}

/// Whether the two prisms' faces share area.
fn share<T: Decide + AtRestPolicy + geom_brep::ScalarLanes>(
    a: &(Body<T>, FaceKey),
    b: &(Body<T>, FaceKey),
) -> Result<bool, String> {
    let (a, b) = (
        CarrierRegion::face(&a.0, a.1),
        CarrierRegion::face(&b.0, b.1),
    );
    let read = |a, b| region_meeting(a, b, band()).and_then(|met| met.at_least(RegionMeets::Area));
    let (one, other) = (read(a, b), read(b, a));
    assert_eq!(one.as_ref().ok(), other.as_ref().ok(), "either way round");
    one.map_err(|why| format!("{why:?}"))
}

/// A bar in `(y, z)` with a groove from below whose apex is at z = 1, turned.
fn bar(turn: &Turn, profile: &[(f64, f64)], x: (f64, f64)) -> AtRestBody<f64> {
    let mut b = Body::<f64>::new();
    let map = |y, z, x| turned(turn, [x, y, z]);
    prism_ops(&mut b, profile, x, map, FaceGeometry::Certified, tol());
    describe_as_intersections(&mut b, tol());
    finished("the bar", b, tol())
}

fn built(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> BooleanBody<f64> {
    match boolean_op_with(op, a, b, SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => out,
        other => panic!("{op:?} builds: {other:?}"),
    }
}

/// What each face of the bar holds once it is trimmed to z = 1 over a part of
/// its length, and then over all of it, by a cut and by an intersection.
fn trimmed_twice(turn: &Turn, first: (f64, f64)) -> Vec<Vec<(FaceKey, Vec<MemberFace>)>> {
    let stock = [
        (0.0, 0.0),
        (1.5, 0.0),
        (2.0, 1.0),
        (2.5, 0.0),
        (4.0, 0.0),
        (4.0, 1.5),
        (0.0, 1.5),
    ];
    let slab = |z: (f64, f64), x| bar(turn, &[(-1.0, z.0), (5.0, z.0), (5.0, z.1), (-1.0, z.1)], x);
    let bar = bar(turn, &stock, (0.0, 2.0));
    let once = built(BooleanOp::Subtract, &bar, &slab((1.0, 3.0), first));
    let all = (-1.0, 3.0);
    [
        (BooleanOp::Subtract, slab((1.0, 3.0), all)),
        (BooleanOp::Intersect, slab((-1.0, 1.0), all)),
    ]
    .map(|(op, by)| {
        let out = built(op, &once.body, &by);
        let held = out.holdings.faces().map(|(f, held)| match held {
            Held::Faces(members) => (f, members.iter().copied().collect()),
            Held::Refused(why) => panic!("{op:?}, {turn:?}: {f:?} is unread: {why:?}"),
        });
        held.collect()
    })
    .to_vec()
}

/// **The two halves of a trimmed bar, whose earlier halves already meet along
/// the groove's apex, hold on a turned body what they hold upright.** Red
/// where the carriers of the apex's two copies are asked how they part.
#[test]
fn a_bar_trimmed_twice_holds_turned_what_it_holds_upright() {
    for first in [(-1.0, 1.0), (0.5, 1.0)] {
        let upright = trimmed_twice(&pose(0), first);
        for k in 1..5 {
            assert_eq!(
                trimmed_twice(&pose(k), first),
                upright,
                "{first:?}, pose {k}"
            );
        }
    }
}

/// **A strip between two edges is no area up to the zero, and area past the
/// band.** One face runs up to y = 1, and the other from `w` short of it.
/// Between the two bounds it is unread. Red at the widths in the zero where the
/// carriers are asked, and past it where a run is taken of two edges that the
/// pass reads as none.
#[test]
fn a_strip_past_the_band_is_never_no_area() {
    let eps = tol().eps();
    for k in 0..POSES {
        let turn = pose(k);
        let below = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let one = prism(&turn, &below, (0.0, 1.0), 1.0);
        for (w, want) in [
            (-20.0, Some(false)),
            (-0.9, Some(false)),
            (0.0, Some(false)),
            (0.9, Some(false)),
            (2.0, None),
            (5.0, None),
            (20.0, Some(true)),
            (100.0, Some(true)),
        ] {
            let y = 1.0 - w * eps;
            let above = [(y, 0.0), (2.0, 0.0), (2.0, 1.0), (y, 1.0)];
            let two = prism(&turn, &above, (0.0, 1.0), 1.0);
            let read = share(&one, &two);
            assert_eq!(
                read.as_ref().ok().copied(),
                want,
                "{w} ε, pose {k}: {read:?}"
            );
        }
    }
}

/// **Two faces on one side of the line share area**: one outline drawn from two
/// of its corners, so that each edge of the one runs along an edge of the other
/// with the same ends, and no piece of either lies inside the other. Red where a
/// run says "no area" by itself, and where the carriers are asked.
#[test]
fn two_faces_on_one_side_of_their_lines_share_area() {
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let wedge = [(0.0, 0.0), (0.7, 0.2), (0.3, 0.9)];
    for k in 0..POSES {
        let turn = pose(k);
        for outline in [&square[..], &wedge[..]] {
            let mut again = outline.to_vec();
            again.rotate_left(1);
            let [one, two] = [outline, &again].map(|o| prism(&turn, o, (0.0, 1.0), 1.0));
            assert_eq!(share(&one, &two), Ok(true), "pose {k}, {outline:?}");
        }
    }
}

/// A plug's outline: five-sided, no side along an axis.
const PLUG: [(f64, f64); 5] = [
    (-0.45162165254490183, 0.4760031971622567),
    (-0.4910099400994604, -0.1604173920487642),
    (0.1096275323547195, -0.5790291580578009),
    (0.6471417509511108, -0.18340446763097773),
    (0.3324899193147605, 0.4334594619108164),
];

/// **A finished face that a face of each operand holds is held by both**: a
/// plug whose top is on the plane of a plate's top, met with the plate, either
/// first. The plug's top is a face of the result, and every edge of it runs
/// along the plug's own, so no piece of either outline lies inside the other's
/// face and only the runs say that the plug's top holds it. Red where the
/// carriers are asked, and where a run says "no area" by itself.
#[test]
fn a_flush_plugs_top_is_held_by_both_tops() {
    let square = [(-2.0, -2.0), (2.0, -2.0), (2.0, 1.0), (-2.0, 1.0)];
    let outlines: [&[(f64, f64)]; 4] = [
        &PLUG,
        &[(0.42, -0.27), (0.02, 0.7), (-0.62, -0.23)],
        &[(0.59, 0.27), (-0.8, 0.23), (0.02, -0.9)],
        &[(-0.8, -0.32), (0.59, -0.49), (0.04, 0.7)],
    ];
    for (k, outline) in (0..3).flat_map(|k| outlines.map(|o| (k, o))) {
        let turn = pose(k);
        let plate = bar(&turn, &square, (-1.0, 1.0));
        let plug = bar(&turn, outline, (0.0, 1.0));
        let top = |b: &AtRestBody<f64>| {
            let mut tops = (b.faces().map(|(f, _)| f)).filter(|&f| cap(b, f, &turn) == Some(true));
            let top = tops.next().unwrap();
            assert!(tops.next().is_none(), "one top");
            top
        };
        for (what, [a, b]) in [
            ("plate first", [&plate, &plug]),
            ("plug first", [&plug, &plate]),
        ] {
            let out = built(BooleanOp::Intersect, a, b);
            let held = out.holdings.of(top(&out.body)).unwrap();
            let both: [MemberFace; 2] = [(0, top(a)), (1, top(b))];
            assert_eq!(
                held.faces(),
                Some(&both.into_iter().collect()),
                "pose {k}, {outline:?}, {what}: {held:?}"
            );
        }
    }
}

/// **An outline that runs a few ε inside another is unread, and never "no
/// area"**: the flush plug's neighbour. No side of the one is decided to run
/// along the other's, or to lie inside it. At 20 ε each does, and the two share
/// area. Red where a pair of edges in the band is taken for a run, or for apart.
#[test]
fn an_outline_a_few_eps_inside_another_is_unread() {
    let eps = tol().eps();
    for k in 0..POSES {
        let turn = pose(k);
        for (w, want) in [
            (0.0, Some(true)),
            (3.0, None),
            (6.0, None),
            (20.0, Some(true)),
        ] {
            let (lo, hi) = (w * eps, 1.0 - w * eps);
            let outer = prism(
                &turn,
                &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
                (0.0, 1.0),
                1.0,
            );
            let inner = prism(
                &turn,
                &[(lo, lo), (hi, lo), (hi, hi), (lo, hi)],
                (0.0, 1.0),
                1.0,
            );
            let read = share(&outer, &inner);
            assert_eq!(
                read.as_ref().ok().copied(),
                want,
                "{w} ε, pose {k}: {read:?}"
            );
        }
    }
}

/// **A plug shares no area with the ring that it fills**, all of whose corners
/// and edges it meets: the faces of a five-sided hole and of the prism in it.
/// Red as the row above.
#[test]
fn a_plug_shares_nothing_with_its_ring() {
    let square = [(-2.0, -2.0), (2.0, -2.0), (2.0, 1.0), (-2.0, 1.0)];
    for k in 0..6 {
        let turn = pose(k);
        let plate = bar(&turn, &square, (0.0, 1.0));
        let through = bar(&turn, &PLUG, (-1.0, 2.0));
        let ring = built(BooleanOp::Subtract, &plate, &through).body;
        let plug = bar(&turn, &PLUG, (0.0, 1.0));
        for (f, held) in built(BooleanOp::Union, &ring, &plug).holdings.faces() {
            assert!(
                held.faces().is_some(),
                "pose {k}: {f:?} is unread: {held:?}"
            );
        }
        let faces = |b: &AtRestBody<f64>| -> Vec<_> { b.faces().map(|(f, _)| f).collect() };
        let mut met = 0;
        for f in faces(&ring) {
            for g in faces(&plug) {
                let (a, b) = (CarrierRegion::face(&ring, f), CarrierRegion::face(&plug, g));
                let sides = [(&*ring, f), (&*plug, g)].map(|(b, f)| cap(b, f, &turn));
                if sides[0].is_none() || sides[0] != sides[1] {
                    continue;
                }
                let read = region_meeting(a, b, band());
                let read = read.and_then(|met| met.at_least(RegionMeets::Area));
                assert!(matches!(read, Ok(false)), "pose {k}: {read:?}");
                met += 1;
            }
        }
        assert_eq!(met, 2, "pose {k}: both ends are read");
    }
}

/// Which end of the bar along x `face` is, if either.
fn cap(body: &Body<f64>, face: FaceKey, turn: &Turn) -> Option<bool> {
    let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let vertices = body.loop_vertices(body.get_face(face)?.outer)?;
    let x = |p: Point3<f64>| turn[0][0] * p.x + turn[1][0] * p.y + turn[2][0] * p.z;
    let xs: Vec<f64> = vertices.into_iter().map(|v| x(at(v))).collect();
    let all = |to: f64| xs.iter().all(|x| (x - to).abs() < 1e-6);
    (all(0.0) || all(1.0)).then(|| all(1.0))
}

/// **Over a box a run answers as each of its members does**: two faces that
/// meet along a line, one of them of a length over a tenth of `√ε` each way,
/// side by side and with a strip past the band between them. Red where the
/// carriers are asked: some members refuse, and the box, whose two lines are
/// one form, answers.
#[test]
fn a_run_of_a_boxed_length_answers_as_its_members() {
    type Boxed = Sym<Interval>;
    fn read<T: Decide + AtRestPolicy + geom_brep::ScalarLanes>(
        k: u32,
        w: f64,
        far: T,
    ) -> Result<bool, String> {
        let y = 1.0 - w * tol().eps();
        let below = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let above = [(y, 0.0), (2.0, 0.0), (2.0, 2.0), (y, 2.0)];
        let one = prism(&pose(k), &below, (0.0, 1.0), fixture::<T>(1.0));
        share(&one, &prism(&pose(k), &above, (0.0, 1.0), far))
    }
    let (at, half) = (0.5, 0.1 * tol().eps().sqrt());
    let over = |k, w| {
        let run = || {
            let moved = Interval::from_bounds(-half, half);
            let moved = Sym::param_over(ParamSymbol::new(1), moved, -half, half);
            read::<Boxed>(k, w, fixture::<Boxed>(at) + moved)
        };
        geom_core::sym::with_session_retry(BUDGET, SymRules::shipped(), SymRetry::kept_atom(), run)
            .0
    };
    // A member is open without the cure at the last of these.
    for k in [0, 7, 19] {
        for (w, want) in [(0.0, false), (20.0, true)] {
            let members = [-half, 0.0, half].map(|by| read(k, w, at + by));
            for said in members.iter().chain([&over(k, w)]) {
                assert_eq!(said.as_ref().ok(), Some(&want), "{w} ε, pose {k}: {said:?}");
            }
        }
    }
}
