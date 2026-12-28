//! **A Boolean at a point where a face of one operand touches itself**: a
//! corner of the face stands on another of its own edges, so the operand has
//! two vertices at the point and the face a corner at each. The other operand
//! has a corner, or an edge, there too.
//!
//! What the face holds about the point is less than either corner spans
//! (`crates/topo/src/link/README.md`, "A face's arcs"), and the operation is
//! read by what it holds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session;
use geom_core::test_support::rigid;
use geom_core::{
    Affine3, Bounds, Decide, Interval, ParamSymbol, Point2, Point3, Real as _, RigidMotion, Sym,
    SymBudget, Tol, Vec3,
};
use sweep::test_support::{at_rest, ball_poled_z_at, prism_at};
use topo::test_support::{self as fx, finished};
use topo::{
    AtRestBody, Body, BooleanError, BooleanErrorKind, BooleanOp, BooleanResult, EdgePieceClass,
    SideCode,
};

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
/// bottom edge at `(1, 1.25, 0.75)`, so the wall at `x = 1` has a corner there
/// that stands on its own edge.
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
/// that is no face.** Its wall at `x = 1` runs over directions that the
/// touching face's corner spans and the face does not hold. Nothing crosses at
/// the point. `a − b` meets four sheets on a line past it, which is refused
/// (`work/cleavetail/a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges.md`).
/// Red where the pair search takes the corner's span for the face: three of
/// the six then leave loose ends, one refuses in its fates, and one builds
/// with a face unnamed.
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
            Refuses(BooleanErrorKind::LineWedges),
            Builds(1.0 / 64.0 - both),
        ],
    );
}

/// **A wedge that crosses at the point, at one of the two vertices.** The
/// corner of the touching face spans two rays of the crossing that the face
/// does not hold there. `a − b` builds its faces and is refused at rest, a
/// corner of one crossing its other corner at the point. Red where a crossing
/// is kept at a vertex whose face does not hold its ray: four of the six then
/// pair it twice.
#[test]
fn a_crossing_is_read_at_the_one_vertex_whose_face_holds_its_ray() {
    let a = touching(7.0, 2.0);
    let b = along_x(&[(5.0, 3.0), (6.0, 3.0), (5.0, 4.0)], (2.0, 5.0));
    let union = 683.0 / 2880.0;
    let both = 29.0 / 128.0 + 3.0 / 128.0 - union;
    check(
        "a wedge through the corner",
        (&a, &b),
        [
            Builds(union),
            Builds(union),
            Builds(both),
            Builds(both),
            Refuses(BooleanErrorKind::ResultInvalid),
            Builds(3.0 / 128.0 - both),
        ],
    );
}

/// **A crossing that runs from an edge at one vertex to an edge at the other**
/// refuses as the limit that it is, where the result keeps the touching face's
/// own copy: each vertex is left with one crossing. A box stands with an edge
/// through the point, its wall at `x = 1` on the face between the two edges.
/// `b ∩ a` keeps the box's copy, which nothing crosses, and builds. Red where
/// a vertex left with one crossing is a broken invariant, and where an edge of
/// the box is taken to cut the face over directions that it does not hold.
#[test]
fn a_run_between_the_two_vertices_is_a_limit() {
    let a = touching(6.0, 3.0);
    let b = boxed((2.0, 4.0), (5.0, 6.0), (2.0, 5.0));
    let run = || Refuses(BooleanErrorKind::RunBetweenVertices);
    check(
        "a box with an edge through the point",
        (&a, &b),
        [
            Builds(87.0 / 320.0),
            run(),
            run(),
            Builds(1.0 / 40.0),
            run(),
            Builds(87.0 / 320.0 - 13.0 / 64.0),
        ],
    );
}

/// **A crossing along an edge at the point is recorded at that edge's vertex
/// alone.** The wall of a slanted prism runs through the point along an edge
/// of the touching face. Red where a ray along an arc's leaving edge is kept
/// at whichever of the arc's two vertices is asked.
#[test]
fn a_crossing_along_an_edge_is_its_own_vertexs() {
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
/// that both faces hold.** A prism lies on the touching face, over part of what
/// one corner spans. Red where the direction is the two corners' own.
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
            Refuses(BooleanErrorKind::ResultInvalid),
            Builds(vb - both),
        ],
    );
}

/// **An arc of a face that looks the other way is turned round** before it is
/// read against its partner's: `b`, of two pieces, lies on the touching face
/// back to back. Red where it is not.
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
    let (vb, both) = (1.0 / 64.0, 11.0 / 1152.0);
    check(
        "two prisms back to back on the face",
        (&a, &b),
        [
            Refuses(BooleanErrorKind::ResultInvalid),
            Refuses(BooleanErrorKind::ResultInvalid),
            Builds(both),
            Builds(both),
            Refuses(BooleanErrorKind::LineWedges),
            Builds(vb - both),
        ],
    );
}

/// **A run that crosses the face between its edges is the limit too**: both
/// solids have a face that touches itself at the point, one lying in the
/// other. Red where a crossing inside an arc from one vertex to the other is
/// minted at each.
#[test]
fn a_run_inside_the_face_between_the_two_vertices_is_a_limit() {
    let (a, b) = (touching(6.0, 3.0), touching(7.0, 2.0));
    let run = || Refuses(BooleanErrorKind::RunBetweenVertices);
    check(
        "two solids that touch themselves at the point",
        (&a, &b),
        [
            run(),
            Builds(29.0 / 128.0),
            Builds(13.0 / 64.0),
            run(),
            Builds(0.0),
            run(),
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

/// A slab under a piece whose edge is an arc of curvature 0.3 through the
/// point, over 1.8 across, and one with the corner `other` there, the slab's
/// top a face that touches itself; and `b`, a corner that reaches into the
/// slab from below its top.
fn beside_an_arc(
    other: Vec<(Point2<f64>, f64)>,
    b: Vec<(Point2<f64>, f64)>,
) -> (AtRestBody<f64>, AtRestBody<f64>) {
    let raise = |of: Vec<(Point2<f64>, f64)>, (from, to): (f64, f64)| {
        at_rest(&prism_at(of, from, to - from, tol()), tol())
    };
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
    (unite(&over, &raise(slab, (0.0, 1.0))), raise(b, (0.4, 1.0)))
}

/// **Two edges of one tangent are ordered by which way they bend apart.** The
/// corner's edge leaves along the arc and bends away from it, so the slab's top
/// is a horn between the two and a corner beside it. Red where every two edges
/// on one ray make a full turn: two of the face's arcs then end at one edge.
#[test]
fn a_union_beside_a_horn_keeps_its_names() {
    let (a, b) = beside_an_arc(
        corner([270.0, 360.0], [-30.0, 30.0], 0.5),
        corner([45.0, 135.0], [0.0, -60.0], 0.45),
    );
    // What `b` has in common with each of `a`'s three pieces, none of which
    // touches itself, summed.
    let both = 0.104_738_087_260_501_56;
    let (va, vb) = (volume(&a), volume(&b));
    check(
        "a corner beside a horn",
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

/// **What meets the ray that a horn's two edges leave by refuses where it
/// survives**: `b`'s edge leaves by that ray too, and first order does not say
/// whether it passes between the two. A crossing refuses, and so does the kept
/// edge of `b ∩ a`, which does not bend in between them. In `b − a` neither is left, and it builds. So does `a ∪ b`,
/// with a face unnamed, which is wrong
/// (`work/pointlink/some-operations-at-a-self-touching-face-refuse-for-causes-not-traced.md`).
/// Red where the crossing is kept at each vertex, which leaves one an odd
/// count; where the edge is taken to run into the face, which ends in a broken
/// invariant; and where either refuses whether it survives or not.
#[test]
fn what_meets_a_horns_own_ray_refuses_where_it_survives() {
    let (a, b) = beside_an_arc(
        corner([225.0, 360.0], [0.0, 30.0], 0.5),
        corner([0.0, 180.0], [60.0, 60.0], 0.45),
    );
    // `b` lies in `a`.
    along_the_horn(&a, &b, volume(&b));
}

/// [`what_meets_a_horns_own_ray_refuses_where_it_survives`], where `b`'s other
/// edge leaves on the far side of the arc.
#[test]
fn what_meets_a_horns_own_ray_across_the_arc_refuses_where_it_survives() {
    let (a, b) = beside_an_arc(
        corner([180.0, 315.0], [0.0, 0.0], 0.5),
        corner([180.0, 225.0], [20.0, 20.0], 0.45),
    );
    // Summed over `a`'s three pieces.
    along_the_horn(&a, &b, 0.024_802_498_974_631_69);
}

/// The six operations of `a` and `b`, which have `both` in common.
fn along_the_horn(a: &AtRestBody<f64>, b: &AtRestBody<f64>, both: f64) {
    let Ok(BooleanResult::Body(union)) = operate(0, a, b) else {
        panic!("a ∪ b builds")
    };
    let mut faces = union.holdings.faces();
    assert!(faces.any(|(_, held)| held.faces().is_none()), "a ∪ b");
    let (va, vb) = (volume(a), volume(b));
    assert!((volume(&union.body) - (va + vb - both)).abs() < 1e-9);
    for (k, op) in OPS.iter().enumerate().take(5).skip(1) {
        let unread = Refuses(BooleanErrorKind::SelfTouchUnread);
        assert_eq!(said(operate(k, a, b)), unread, "{}", op.0);
    }
    let Builds(left) = said(operate(5, a, b)) else {
        panic!("b − a builds")
    };
    assert!((left - (vb - both)).abs() < 1e-9, "b − a: {left}");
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
            Refuses(BooleanErrorKind::ResultInvalid),
            Builds(vb - both),
        ],
    );
}

/// A slab under a block and a corner that spans `span` degrees, the slab's top
/// a face that touches itself at (0, 0, 1), where the block's edge runs through
/// along `x`.
fn beside_a_line<T: Scalar>(span: [f64; 2]) -> AtRestBody<T> {
    let k = T::from_f64;
    let raise = |base: &[(f64, f64)], (from, to): (f64, f64)| {
        let at = |&(x, y): &(f64, f64)| [k(4.0 * x), k(4.0 * y), k(4.0 * from)];
        let base: Vec<_> = base.iter().map(at).collect();
        prism(&base, [T::zero(), T::zero(), k(4.0 * (to - from))])
    };
    let ray = |degrees: f64| {
        let (sin, cos) = degrees.to_radians().sin_cos();
        (0.5 * cos, 0.5 * sin)
    };
    let block = raise(
        &[(-0.9, 0.0), (0.9, 0.0), (0.9, 1.2), (-0.9, 1.2)],
        (1.0, 2.0),
    );
    let corner = raise(&[(0.0, 0.0), ray(span[0]), ray(span[1])], (1.0, 2.0));
    let slab = raise(
        &[(-0.6, -0.15), (0.6, -0.15), (0.6, 0.6), (-0.6, 0.6)],
        (0.0, 1.0),
    );
    unite(&unite(&block, &corner), &slab)
}

/// A ball of radius 0.12 through (0, 0, 1) whose seam leaves that point along
/// `x` both ways, turned by `turn` about `z`. Its centre is `lean` about `x`
/// from 252° off straight above the point: behind the block's wall, and below
/// the slab's top.
fn ball_along_x<T: Scalar>(lean: T, turn: T) -> AtRestBody<T> {
    let r = T::from_f64(0.12);
    let (o, one) = (T::zero(), T::one());
    let (x, y, z) = (
        Vec3::new(one, o, o),
        Vec3::new(o, one, o),
        Vec3::new(o, o, one),
    );
    let about = |body: &Body<T>, axis, by| {
        let turned = Affine3::rotation_about_axis(Point3::new(o, o, o), axis, by);
        topo::transform_rigid(body, &rigid(&turned, tol())).unwrap()
    };
    let moved = |body: &Body<T>, by| {
        topo::transform_rigid(body, &RigidMotion::translation(by).unwrap()).unwrap()
    };
    // The seam's middle, at `r·x`, comes to the origin with the poles along `x`,
    // the centre above it.
    let ball = ball_poled_z_at(r, Vec3::new(o, o, o), tol());
    let ball = about(&ball, y, T::from_f64(std::f64::consts::FRAC_PI_2));
    let ball = moved(&ball, z * r);
    let ball = about(&ball, x, T::from_f64(252.0_f64.to_radians()) + lean);
    at_rest(&moved(&about(&ball, z, turn), z), tol())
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
    let a = beside_a_line([225.0, 315.0]);
    let b = ball_along_x(0.0, 0.0);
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

/// What one operation of [`recorded`] came to.
type Read = (Option<BooleanErrorKind>, Recorded, Vec<EdgePieceClass>);

/// Each operation of [`OPS`] on `a` and `b`: why it refused, what it put on
/// the record, and the class of each edge beside a vertex that the two solids
/// share, none where the reduction refuses.
fn recorded<T: Scalar>((a, b): &(AtRestBody<T>, AtRestBody<T>)) -> Vec<Read> {
    (0..OPS.len())
        .map(|op| {
            let bracket = Bracket::open();
            let refused = operate(op, a, b).err().map(|why| why.kind());
            let log = bracket.finish();
            let (x, y) = if OPS[op].1 { (b, a) } else { (a, b) };
            let kind = [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract][op / 2];
            let classes = topo::boolean_reduce(kind, x, y, tol())
                .map_or_else(|_| Vec::new(), |reduced| reduced.edge_classes);
            (refused, log, classes)
        })
        .collect()
}

/// The box `mid ± half` against its members at both ends and the middle: how
/// many of the operations it closes, and how many edges those class `In`, each
/// edge classed as every member does and on the same record.
fn as_its_members(
    what: &str,
    (mid, half): (f64, f64),
    over: impl FnOnce(Sym<Interval>) -> (AtRestBody<Sym<Interval>>, AtRestBody<Sym<Interval>>),
    member: impl Fn(f64) -> (AtRestBody<f64>, AtRestBody<f64>),
) -> (usize, usize) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (over, _) = with_session(budget, || {
        let by = ParamSymbol::new(test_utils::symbol_id("moved"));
        let (lo, hi) = (mid - half, mid + half);
        recorded(&over(Sym::param_over(
            by,
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        )))
    });
    let closed: Vec<_> = (0..OPS.len())
        .filter(|&k| over[k].1.escalations.is_empty())
        .collect();
    for at in [mid - half, mid, mid + half] {
        let members = recorded(&member(at));
        for &k in &closed {
            let (over, member, op) = (&over[k], &members[k], OPS[k].0);
            assert_eq!(over.0, member.0, "{op}, {what} at {at}");
            assert_eq!(over.1.verdicts, member.1.verdicts, "{op}, {what} at {at}");
            assert_eq!(over.2, member.2, "{op}, {what} at {at}");
        }
    }
    let classes = closed.iter().flat_map(|&k| &over[k].2);
    let inside = classes.filter(|row| row.class == SideCode::In).count();
    (closed.len(), inside)
}

/// **A box of poses records what its members do**: a box's far wall moves,
/// which touches nothing, with its corner at the touching point and clear of
/// it; and an edge of the other solid turns about the point, so that where it
/// stands on the face's arcs is read of the box. A record that a pair of
/// vertices does not keep leaves its readings on the log, at a box and at each
/// member alike, and the box classes each edge as each member does. `a ∪ b`
/// can stay open where the edge turns, over whether the far ends of two edges
/// stand apart. Red where a pair is held to the face's arcs by a reading that a
/// box makes and a member does not, and where an edge is classed by a corner's
/// whole span: the wall's box then has no edge inside.
#[test]
fn a_box_of_poses_records_what_its_members_do() {
    for (moved, close) in [
        (Moved::Wall(5.0), 6),
        (Moved::Wall(5.5), 6),
        (Moved::Turned, 5),
    ] {
        let (closed, inside) = as_its_members(
            &format!("{moved:?}"),
            (0.0, 1e-3),
            |by| (touching(6.0, 3.0), moved.by(by)),
            |by| (touching(6.0, 3.0), moved.by(by)),
        );
        assert!(closed >= close, "{moved:?}: {closed} close");
        assert!(inside > 0, "{moved:?}: no edge is read inside");
    }
}

/// **A box of balls along the partner's edge records what its members do.** The
/// ball leans about the block's edge, its seam leaving along it at every member;
/// and it turns about the point, its seam leaving along that edge at one member and
/// beside it at the others, which no reading of the box can place, so the box
/// does not close.
#[test]
fn a_box_of_balls_along_an_edge_records_what_its_members_do() {
    let line = || beside_a_line([225.0, 315.0]);
    let (closed, inside) = as_its_members(
        "leaning",
        (0.0, 1e-3),
        |by| (beside_a_line([225.0, 315.0]), ball_along_x(by, Sym::zero())),
        |by| (line(), ball_along_x(by, 0.0)),
    );
    assert!(closed > 0 && inside > 0, "{closed} close, {inside} inside");
    let (closed, _) = as_its_members(
        "turning",
        (0.0, 1e-3),
        |by| (beside_a_line([225.0, 315.0]), ball_along_x(Sym::zero(), by)),
        |by| (line(), ball_along_x(0.0, by)),
    );
    assert_eq!(closed, 0, "the turn is left open");
}
