//! **A Boolean at a point where a wall of one operand comes to nothing but
//! the point**: a corner of the wall's outline stands on another of its own
//! edges. The union that makes the operand divides the wall there
//! (`crates/topo/src/boolean/cut_apart.rs`), so it has two faces of one plane
//! that meet at one vertex. The other operand has a corner, or an edge, there
//! too.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session;
use geom_core::test_support::rigid;
use geom_core::{
    Affine3, Bounds, Decide, Interval, ParamSymbol, Point2, Point3, RigidMotion, Sym, SymBudget,
    Tol, Vec3,
};
use sweep::test_support::{at_rest, ball_poled_z, prism_at};
use topo::test_support::{self as fx, finished};
use topo::{AtRestBody, Body, BooleanError, BooleanErrorKind, BooleanOp, BooleanResult, SideCode};

type Out<T> = Result<BooleanResult<T>, BooleanError>;

/// The scalars that the rows build at.
trait Scalar: topo::AtRestPolicy<Finished = AtRestBody<Self>> + Decide + Bounds {}
impl<T: topo::AtRestPolicy<Finished = AtRestBody<T>> + Decide + Bounds> Scalar for T {}

fn tol() -> Tol {
    Tol::witness()
}

/// A prism in quarters over the points `base`, counterclockwise seen from
/// where `along`, its other edge, comes from.
fn prism<T: Scalar>(base: &[[T; 3]], along: [T; 3]) -> AtRestBody<T> {
    let mut body = Body::<T>::new();
    let corners: Vec<_> = (0..base.len()).map(|k| (k as f64, 0.0)).collect();
    let at = |k: f64, _, end| {
        let from = base[k as usize];
        let quarter = |axis: usize| {
            let v = if end == 0.0 {
                from[axis]
            } else {
                from[axis] + along[axis]
            };
            v * T::from_f64(0.25)
        };
        Point3::new(quarter(0), quarter(1), quarter(2))
    };
    let faces = fx::FaceGeometry::Certified;
    fx::prism_ops(&mut body, &corners, (0.0, 1.0), at, faces, tol());
    fx::describe_as_intersections(&mut body, tol());
    finished("a prism", body, tol())
}

/// A prism over a `(y, z)` profile, along `x`, all in quarters.
fn along_x<T: Scalar>(profile: &[(f64, f64)], x: (T, T)) -> AtRestBody<T> {
    let at = |&(y, z): &(f64, f64)| [x.0, T::from_f64(y), T::from_f64(z)];
    let base: Vec<_> = profile.iter().map(at).collect();
    prism(&base, [x.1 - x.0, T::zero(), T::zero()])
}

fn boxed<T: Scalar>(x: (T, T), (y0, y1): (f64, f64), (z0, z1): (f64, f64)) -> AtRestBody<T> {
    along_x(&[(y0, z0), (y1, z0), (y1, z1), (y0, z1)], x)
}

fn unite<T: Scalar>(a: &AtRestBody<T>, b: &AtRestBody<T>) -> AtRestBody<T> {
    match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the operand builds: {other:?}"),
    }
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    topo::mass_properties_structural(body, tol())
        .unwrap()
        .volume
}

/// A box on two wedges, one either side of `x = 1`, the box reaching to
/// `y = top / 4`. The narrow wedge's top edge comes up from below to the box's
/// bottom edge at `(1, 1.25, 0.75)`, where the wall at `x = 1` is two faces
/// that meet at one vertex.
fn touching<T: Scalar>(top: f64, foot: f64) -> AtRestBody<T> {
    let k = T::from_f64;
    let narrow = along_x(&[(foot, 2.0), (5.0, 2.0), (5.0, 3.0)], (k(4.0), k(5.0)));
    let wide = along_x(&[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], (k(3.0), k(4.0)));
    unite(
        &unite(&boxed((k(4.0), k(5.0)), (4.0, top), (3.0, 4.0)), &narrow),
        &wide,
    )
}

/// What an operation comes to: its volume, with every face named for what it
/// holds, or a refusal.
#[derive(Debug, PartialEq)]
enum Said {
    Builds(f64),
    Refuses(BooleanErrorKind),
}
use Said::{Builds, Refuses};

fn said(out: Out<f64>) -> Said {
    match out {
        Ok(BooleanResult::Empty) => Builds(0.0),
        Ok(BooleanResult::Body(r)) => {
            assert!(
                r.holdings.faces().all(|(_, held)| held.faces().is_some()),
                "a face is not named for what it holds"
            );
            Builds(volume(&r.body))
        }
        Err(why) => Refuses(why.kind()),
    }
}

/// The six operations, and whether each takes `b` first.
const OPS: [(&str, bool); 6] = [
    ("a ∪ b", false),
    ("b ∪ a", true),
    ("a ∩ b", false),
    ("b ∩ a", true),
    ("a − b", false),
    ("b − a", true),
];

/// Operation `k` of [`OPS`].
fn operate<T: Scalar>(k: usize, a: &AtRestBody<T>, b: &AtRestBody<T>) -> Out<T> {
    let (x, y) = if OPS[k].1 { (b, a) } else { (a, b) };
    match k / 2 {
        0 => topo::union(x, y, tol()),
        1 => topo::intersect(x, y, tol()),
        _ => topo::subtract(x, y, tol()),
    }
}

/// Each operation of `a` and `b`, in the order `a ∪ b`, `b ∪ a`, `a ∩ b`,
/// `b ∩ a`, `a − b`, `b − a`, against `want`.
fn check(what: &str, (a, b): (&AtRestBody<f64>, &AtRestBody<f64>), want: [Said; 6]) {
    for (((name, _), k), want) in OPS.into_iter().zip(0..).zip(want) {
        let got = said(operate(k, a, b));
        let same = match (&got, &want) {
            (Builds(x), Builds(y)) => (x - y).abs() < 1e-9,
            _ => got == want,
        };
        assert!(same, "{what}, {name}: {got:?}, want {want:?}");
    }
}

/// **A box whose corner lies in the other's material, on a part of the plane
/// that is no face.** Its wall at `x = 1` runs over directions that neither of
/// the two faces there holds. Nothing crosses at the point. `a − b` meets four sheets on a line past it, which is refused
/// (`work/cleavetail/a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges.md`).
/// Red where the pair search takes either corner to hold them.
#[test]
fn a_corner_over_what_the_face_does_not_hold_neither_crosses_nor_coincides() {
    let a = touching(6.0, 3.0);
    let b = boxed((3.0, 4.0), (5.0, 6.0), (3.0, 4.0));
    let (union, both) = (67.0 / 320.0, 3.0 / 320.0);
    check(
        "a box in the corner",
        (&a, &b),
        [
            Builds(union),
            Builds(union),
            Builds(both),
            Builds(both),
            Refuses(BooleanErrorKind::CoincidentWedges),
            Builds(1.0 / 64.0 - both),
        ],
    );
}

/// **A wedge that crosses at the vertex of the two faces** leaves four
/// operations to end as the kernel's own fault
/// (`work/pointlink/a-corner-of-a-divided-face-refuses-where-a-solid-meets-it.md`).
/// The volumes they are to build are `union`, `both` and `29/128 - both`. Red
/// when a cure lands, and when the two that build stop.
#[test]
fn a_wedge_across_the_vertex_of_two_faces_builds_two_operations_of_six() {
    let a = touching(7.0, 2.0);
    let b = along_x(&[(5.0, 3.0), (6.0, 3.0), (5.0, 4.0)], (2.0, 5.0));
    let union = 683.0 / 2880.0;
    let both = 29.0 / 128.0 + 3.0 / 128.0 - union;
    check(
        "a wedge through the corner",
        (&a, &b),
        [
            Refuses(BooleanErrorKind::ClassificationInvariant),
            Refuses(BooleanErrorKind::ClassificationInvariant),
            Refuses(BooleanErrorKind::Join),
            Builds(both),
            Refuses(BooleanErrorKind::Join),
            Builds(3.0 / 128.0 - both),
        ],
    );
}

/// **A crossing that runs over the point from an edge of one of the two faces
/// to an edge of the other builds.** A box stands with an edge through the
/// point, its wall at `x = 1` on the plane between the two edges. Red where
/// the wall is one face with a vertex to each edge: a crossing then runs from
/// one vertex to the other, and three of the six refuse.
#[test]
fn a_run_from_one_face_to_the_other_builds() {
    let a = touching(6.0, 3.0);
    let b = boxed((2.0, 4.0), (5.0, 6.0), (2.0, 5.0));
    let (union, both) = (87.0 / 320.0, 1.0 / 40.0);
    check(
        "a box with an edge through the point",
        (&a, &b),
        [
            Builds(union),
            Builds(union),
            Builds(both),
            Builds(both),
            Builds(13.0 / 64.0 - both),
            Builds(union - 13.0 / 64.0),
        ],
    );
}

/// **A crossing along an edge at the point** builds: the wall of a slanted
/// prism runs through the point along an edge of one of the two faces.
#[test]
fn a_crossing_along_an_edge_at_the_point_builds() {
    let a = touching(6.0, 3.0);
    let b = prism(
        &[[4.0, 5.0, 3.0], [2.0, 4.0, 3.0], [3.0, 5.0, 1.0]],
        [2.0, 0.0, -2.0],
    );
    let (va, vb, both) = (13.0 / 64.0, 3.0 / 64.0, 383.0 / 18432.0);
    check(
        "a slanted prism along an edge",
        (&a, &b),
        [
            Builds(va + vb - both),
            Builds(va + vb - both),
            Builds(both),
            Builds(both),
            Builds(va - both),
            Builds(vb - both),
        ],
    );
}

/// **The piece of a kept face over the dropped one is named by a direction
/// that both faces hold.** A prism lies on the wall, over part of each of the
/// two faces' corners.
#[test]
fn a_kept_corner_is_named_where_both_faces_are() {
    let a = touching(6.0, 3.0);
    let b = prism(
        &[[4.0, 6.0, 3.0], [4.0, 7.0, 2.0], [6.0, 8.0, 2.0]],
        [0.0, -2.0, 0.0],
    );
    let (va, vb, both) = (13.0 / 64.0, 1.0 / 32.0, 5.0 / 2304.0);
    check(
        "a prism turned over",
        (&a, &b),
        [
            Builds(va + vb - both),
            Builds(va + vb - both),
            Builds(both),
            Builds(both),
            Builds(va - both),
            Builds(vb - both),
        ],
    );
}

/// **An arc of a face that looks the other way is turned round** before it is
/// read against its partner's: `b`, of two pieces, lies on the wall back to
/// back. Red where it is not.
#[test]
fn an_opposed_faces_arc_runs_the_other_way_about_the_normal() {
    let a = touching(7.0, 2.0);
    let b = unite(
        &prism(
            &[[4.0, 5.0, 3.0], [4.0, 6.0, 3.0], [4.0, 5.0, 4.0]],
            [1.0, 0.0, 1.0],
        ),
        &prism(
            &[[4.0, 5.0, 3.0], [5.0, 5.0, 2.0], [5.0, 6.0, 3.0]],
            [0.0, -1.0, 0.0],
        ),
    );
    let (va, vb, both) = (29.0 / 128.0, 1.0 / 64.0, 11.0 / 1152.0);
    check(
        "two prisms back to back on the face",
        (&a, &b),
        [
            Builds(va + vb - both),
            Builds(va + vb - both),
            Builds(both),
            Builds(both),
            Refuses(BooleanErrorKind::CoincidentWedges),
            Builds(vb - both),
        ],
    );
}

/// **Two solids that each have the two faces there**, one solid lying in the
/// other, build.
#[test]
fn two_solids_with_two_faces_at_the_point_build() {
    let (a, b) = (touching(6.0, 3.0), touching(7.0, 2.0));
    let (inner, outer) = (13.0 / 64.0, 29.0 / 128.0);
    check(
        "two solids with two faces at the point",
        (&a, &b),
        [
            Builds(outer),
            Builds(outer),
            Builds(inner),
            Builds(inner),
            Builds(0.0),
            Builds(outer - inner),
        ],
    );
}

/// A corner at the origin between two edges, each an arc that turns by `turns`
/// degrees and leaves along `tangents`, as a loop of points and bulges, cut off
/// at `reach`, a wide one with a point between.
fn corner(tangents: [f64; 2], turns: [f64; 2], reach: f64) -> Vec<(Point2<f64>, f64)> {
    let at = |degrees: f64, r: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Point2::new(r * cos, r * sin)
    };
    let bulge = |turn: f64| (turn.to_radians() / 4.0).tan();
    let ends = [tangents[0] + turns[0] / 2.0, tangents[1] - turns[1] / 2.0];
    let mut out = vec![
        (at(0.0, 0.0), bulge(turns[0])),
        (at(ends[0], reach), 0.0),
        (at(0.5 * (ends[0] + ends[1]), 1.1 * reach), 0.0),
        (at(ends[1], reach), bulge(turns[1])),
    ];
    if ends[1] - ends[0] < 80.0 {
        out.remove(2);
    }
    out
}

/// The prism over the loop `of` from one height to another.
fn raise(of: Vec<(Point2<f64>, f64)>, (from, to): (f64, f64)) -> AtRestBody<f64> {
    at_rest(&prism_at(of, from, to - from, tol()), tol())
}

/// A slab under a piece whose edge is an arc of curvature 0.3 through the
/// point, over 1.8 across, and one with the corner `other` there, the slab's
/// top two faces that meet at the point; and `b`, a corner that reaches into the
/// slab from below its top.
fn beside_an_arc(
    other: Vec<(Point2<f64>, f64)>,
    b: Vec<(Point2<f64>, f64)>,
) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let (over, slab) = over_a_slab(other);
    (unite(&over, &slab), raise(b, (0.4, 1.0)))
}

/// [`beside_an_arc`]'s two pieces, united, and its slab.
fn over_a_slab(other: Vec<(Point2<f64>, f64)>) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let (half, bend) = (0.9_f64, 0.3_f64);
    let sin = half * bend;
    let rise = (1.0 - (1.0 - sin * sin).sqrt()) / bend;
    let bulge = (sin.asin() / 2.0).tan();
    let at = |x: f64, y: f64| Point2::new(x, y);
    let through = vec![
        (at(-half, rise), bulge),
        (at(half, rise), 0.0),
        (at(half, 1.2), 0.0),
        (at(-half, 1.2), 0.0),
    ];
    let slab = vec![
        (at(-0.6, -0.15), 0.0),
        (at(0.6, -0.15), 0.0),
        (at(0.6, 0.6), 0.0),
        (at(-0.6, 0.6), 0.0),
    ];
    let over = unite(&raise(through, (1.0, 2.0)), &raise(other, (1.0, 2.0)));
    (over, raise(slab, (0.0, 1.0)))
}

/// **A face that passes the point at a corner and inside an edge is one
/// sector there, not two that lie over each other.** The body builds, and its
/// census is clear where the corner's edges leave off the arc. Where one leaves
/// along it, two walls lie on one tangent plane and the census leaves the
/// point undecided for that, at the slab's top as at the pieces' own. Red where
/// a corner's sector runs from its own one edge to its other over the arc's
/// half plane, which reads as a face doubled.
#[test]
fn a_corner_beside_an_arc_of_its_own_face_is_one_sector() {
    use topo::{CurvedUnread, TouchUnread, ValidationError};
    for (what, tangents, turns, clear) in [
        (
            "along the arc, bending off it",
            [270.0, 360.0],
            [-30.0, 30.0],
            false,
        ),
        (
            "along it, a wide corner",
            [225.0, 360.0],
            [0.0, 30.0],
            false,
        ),
        ("along it the other way", [180.0, 315.0], [0.0, 0.0], false),
        ("off the arc", [225.0, 315.0], [0.0, 0.0], true),
    ] {
        let (over, slab) = over_a_slab(corner(tangents, turns, 0.5));
        let Ok(BooleanResult::Body(united)) = topo::union(&over, &slab, tol()) else {
            panic!("{what}: the union builds");
        };
        let census = united
            .body
            .validate_pseudomanifold(united.contacts(), tol());
        let found = census.err().unwrap_or_default();
        let unread = |e: &ValidationError| {
            matches!(e, ValidationError::BoundaryCrossesItselfUndecided { why, .. }
                if *why == TouchUnread::Curved(CurvedUnread::Unreadable))
        };
        assert_eq!(found.is_empty(), clear, "{what}: {found:?}");
        assert!(found.iter().all(unread), "{what}: {found:?}");
    }
}

/// **A corner beside a horn refuses at the horn's own corner.** One of the
/// slab's two faces is a horn at the point: its two edges leave along one ray
/// and bend apart. The corner folds back on itself, which the sector reading
/// has no answer for
/// (`work/pointlink/a-corner-of-a-divided-face-refuses-where-a-solid-meets-it.md`).
/// `b`'s corner stands beside the horn, with an edge along its ray, and with
/// one along the ray across the arc. Red when a cure lands: the volumes to
/// build come from the solids' own and what the two have in common, which is
/// 0.104738087260501, all of `b`, and 0.024802498974631.
#[test]
fn a_corner_at_a_horns_vertex_refuses() {
    for (what, other, b) in [
        (
            "beside the horn",
            corner([270.0, 360.0], [-30.0, 30.0], 0.5),
            corner([45.0, 135.0], [0.0, -60.0], 0.45),
        ),
        (
            "along the horn's ray",
            corner([225.0, 360.0], [0.0, 30.0], 0.5),
            corner([0.0, 180.0], [60.0, 60.0], 0.45),
        ),
        (
            "along the ray across the arc",
            corner([180.0, 315.0], [0.0, 0.0], 0.5),
            corner([180.0, 225.0], [20.0, 20.0], 0.45),
        ),
    ] {
        let (a, b) = beside_an_arc(other, b);
        let want = [(); 6].map(|()| Refuses(BooleanErrorKind::Escalated));
        check(what, (&a, &b), want);
    }
}

/// **Where a corner's own edge ends the face, what the edges do one order down
/// stands.** `b`'s corner leaves along the arc and bends into the slab's top
/// off it, so the two faces share a crescent beside that edge and only a ray at
/// first order. Red where the shared ray is read as no overlap, and where an
/// edge along the face's own edge is read as clear of the face.
#[test]
fn a_crescent_beside_the_faces_own_edge_is_an_overlap() {
    let (a, b) = beside_an_arc(
        corner([270.0, 315.0], [30.0, -60.0], 0.5),
        corner([90.0, 180.0], [-30.0, -30.0], 0.45),
    );
    // What `b` has in common with each of `a`'s three pieces, none of which
    // touches itself, summed.
    let both = 0.105_043_567_927_984_18;
    let (va, vb) = (volume(&a), volume(&b));
    check(
        "a corner that bends in off the arc",
        (&a, &b),
        [
            Builds(va + vb - both),
            Builds(va + vb - both),
            Builds(both),
            Builds(both),
            Builds(va - both),
            Builds(vb - both),
        ],
    );
}

/// A slab under a block and a corner that spans 225° to 315°, the slab's top a
/// face that touches itself at (0, 0, 1), where the block's edge runs through
/// along `x`.
fn beside_a_line() -> AtRestBody<f64> {
    let raise = |base: &[(f64, f64)], (from, to): (f64, f64)| {
        let base: Vec<_> = base
            .iter()
            .map(|&(x, y)| [4.0 * x, 4.0 * y, 4.0 * from])
            .collect();
        prism(&base, [0.0, 0.0, 4.0 * (to - from)])
    };
    let block = raise(
        &[(-0.9, 0.0), (0.9, 0.0), (0.9, 1.2), (-0.9, 1.2)],
        (1.0, 2.0),
    );
    let corner = raise(&[(0.0, 0.0), (-0.35, -0.35), (0.35, -0.35)], (1.0, 2.0));
    let slab = raise(
        &[(-0.6, -0.15), (0.6, -0.15), (0.6, 0.6), (-0.6, 0.6)],
        (0.0, 1.0),
    );
    unite(&unite(&block, &corner), &slab)
}

/// A ball of radius 0.12 through (0, 0, 1) whose seam leaves that point along
/// `x` both ways. Its centre is 252° about `x` from straight above the point:
/// behind the block's wall, and below the slab's top.
fn ball_along_x() -> AtRestBody<f64> {
    let (o, r) = (Point3::new(0.0, 0.0, 0.0), 0.12);
    let about = |body: &Body<f64>, axis, degrees: f64| {
        let turned = Affine3::rotation_about_axis(o, axis, degrees.to_radians());
        topo::transform_rigid(body, &rigid(&turned, tol())).unwrap()
    };
    let raised = |body: &Body<f64>, by| {
        let by = RigidMotion::translation(Vec3::new(0.0, 0.0, by)).unwrap();
        topo::transform_rigid(body, &by).unwrap()
    };
    // The seam's middle, at (r, 0, 0), comes to the origin with the poles along
    // `x`, the centre above it.
    let ball = ball_poled_z(r, Vec3::new(0.0, 0.0, 0.0), tol());
    let ball = raised(&about(&ball, Vec3::new(0.0, 1.0, 0.0), 90.0), r);
    at_rest(
        &raised(&about(&ball, Vec3::new(1.0, 0.0, 0.0), 252.0), 1.0),
        tol(),
    )
}

/// **An edge that leaves along the partner's own edge is read off both faces
/// there.** The ball's seam leaves the touching point along the block's edge,
/// and parts from the slab's top and the block's wall only by its bend. The
/// face's other corner spans the ray and does not hold it. `b` first alone: a
/// plane that meets a ball's own face at a point of its seam is not read
/// (`CurvedPierceUnsupported`). Red where a crossing on a ray that two faces
/// share is not placed: each refuses `VertexReadTwice`.
#[test]
fn a_ball_whose_edge_leaves_along_the_partners_is_read_off_both_faces() {
    let a = beside_a_line();
    let b = ball_along_x();
    // What the ball has in common with each of the three pieces, summed.
    let both = 0.007_238_229_473_870_88;
    let (va, vb) = (volume(&a), volume(&b));
    for (k, want) in [(1, va + vb - both), (3, both), (5, vb - both)] {
        let got = said(operate(k, &a, &b));
        let Builds(v) = got else {
            panic!("{}: {got:?}", OPS[k].0)
        };
        assert!((v - want).abs() < 1e-9, "{}: {v}, want {want}", OPS[k].0);
    }
    // One of the seam's two ways goes into the solid. Taken by the corner's
    // whole span, both are read on the face, and the volumes are right by luck.
    let reduced = topo::boolean_reduce(BooleanOp::Union, &b, &a, tol()).unwrap();
    let mut classes = reduced.edge_classes.iter().map(|row| row.class);
    assert!(classes.any(|class| class == SideCode::In));
}

/// A partner of the least document whose pose moves by one amount.
#[derive(Clone, Copy, Debug)]
enum Moved {
    /// A box with its corner at `(y0, 3)`, its far wall moving.
    Wall(f64),
    /// A wedge with its corner at the point, its edge there turning in the
    /// touching face's plane.
    Turned,
}

impl Moved {
    fn by<T: Scalar>(self, by: T) -> AtRestBody<T> {
        let k = T::from_f64;
        match self {
            Self::Wall(y0) => boxed((k(2.5) + by, k(4.0)), (y0, 6.0), (3.0, 4.0)),
            Self::Turned => prism(
                &[
                    [k(2.0), k(5.0), k(3.0)],
                    [k(2.0), k(6.0), k(2.3) + by],
                    [k(2.0), k(6.0), k(2.8)],
                ],
                [k(2.0), k(0.0), k(0.0)],
            ),
        }
    }
}

/// Each operation on the least document's first solid and `moved`, with what
/// it put on the record.
fn recorded<T: Scalar>(moved: Moved, by: T) -> Vec<(Option<BooleanErrorKind>, Recorded)> {
    let a = touching::<T>(6.0, 3.0);
    let b = moved.by(by);
    (0..OPS.len())
        .map(|op| {
            let bracket = Bracket::open();
            let refused = operate(op, &a, &b).err().map(|why| why.kind());
            (refused, bracket.finish())
        })
        .collect()
}

/// **A box of poses records what its members do**: a box's far wall moves,
/// which touches nothing, with its corner at the touching point and clear of
/// it; and an edge of the other solid turns about the point, so that where it
/// stands on the face's arcs is read of the box. A record that a pair of
/// vertices does not keep leaves its readings on the log, at a box and at each
/// member alike. `a ∪ b` and `a ∩ b` stay open where the edge turns, over
/// whether the far ends of two edges stand apart; no other operation does. Red
/// where a pair is held to the face's arcs by a reading that a box makes and a
/// member does not.
#[test]
fn a_box_of_poses_records_what_its_members_do() {
    let half = 1e-3;
    let open: &[&str] = &["a ∪ b", "a ∩ b"];
    for (moved, open) in [
        (Moved::Wall(5.0), &[][..]),
        (Moved::Wall(5.5), &[]),
        (Moved::Turned, open),
    ] {
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (over, _) = with_session(budget, || {
            let by = ParamSymbol::new(test_utils::symbol_id("moved"));
            let range = Interval::from_bounds(-half, half);
            recorded(moved, Sym::param_over(by, range, -half, half))
        });
        for ((k, _), over) in OPS.iter().zip(&over) {
            let left: Vec<_> = (over.1.escalations.iter())
                .map(|e| e.predicate().to_string())
                .collect();
            let apart = "geom_brep::EdgePairPose::StandsApart";
            assert!(
                left.is_empty() || (open.contains(k) && left.iter().all(|p| p == apart)),
                "{k}, {moved:?}: open over {left:?}"
            );
        }
        for at in [-half, 0.0, half] {
            for ((k, over), member) in OPS.iter().zip(&over).zip(recorded(moved, at)) {
                if !over.1.escalations.is_empty() {
                    continue;
                }
                assert_eq!(over.0, member.0, "{k:?}, {moved:?} at {at}");
                assert_eq!(
                    over.1.verdicts, member.1.verdicts,
                    "{k:?}, {moved:?} at {at}"
                );
            }
        }
    }
}
