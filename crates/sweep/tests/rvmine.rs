//! **A Boolean at a point where a face of one operand touches itself**: a
//! corner of the face stands on another of its own edges, so the operand has
//! two vertices at the point and the face a corner at each. The other operand
//! has a corner, or an edge, there too.
//!
//! What the face holds about the point is less than either corner spans
//! (`crates/topo/src/link/README.md`, "A face's arcs"), and the operation is
//! read by what it holds.

#![allow(warnings, clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Recorded};
use geom_core::sym::with_session;
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point2, Point3, Sym, SymBudget, Tol};
use sweep::test_support::{at_rest, prism_at};
use topo::test_support::{self as fx, finished};
use topo::{AtRestBody, Body, BooleanError, BooleanErrorKind, BooleanResult};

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

/// **A wedge that crosses at the point, at one of the two vertices.** The
/// corner of the touching face spans two rays of the crossing that the face
/// does not hold there. `a − b` builds its faces and is refused at rest, a
/// corner of one crossing its other corner at the point. Red where a crossing
/// is kept at a vertex whose face does not hold its ray: four of the six then
/// pair it twice.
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
            Refuses(BooleanErrorKind::CoincidentWedges),
            Builds(vb - both),
        ],
    );
}

/// **A run that crosses the face between its edges is the limit too**: both
/// solids have a face that touches itself at the point, one lying in the
/// other. Red where a crossing inside an arc from one vertex to the other is
/// minted at each.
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

/// The prism over the loop `of` from one height to another.
fn raise(of: Vec<(Point2<f64>, f64)>, (from, to): (f64, f64)) -> AtRestBody<f64> {
    at_rest(&prism_at(of, from, to - from, tol()), tol())
}

/// A slab under a piece whose edge is an arc of curvature 0.3 through the
/// point, over 1.8 across, and one with the corner `other` there, the slab's
/// top a face that touches itself; and `b`, a corner that reaches into the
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

/// **Two edges of one tangent are ordered by which way they bend apart.** The
/// corner's edge leaves along the arc and bends away from it, so the slab's top
/// is a horn between the two and a corner beside it. Red where every two edges
/// on one ray make a full turn: two of the face's arcs then end at one edge.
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
/// member alike. `a ∪ b` can stay open where the edge turns, over whether the
/// far ends of two edges stand apart. Red where a pair is held to the face's arcs by a reading that
/// a box makes and a member does not.
fn a_box_of_poses_records_what_its_members_do() {
    let half = 1e-3;
    for (moved, close) in [
        (Moved::Wall(5.0), 6),
        (Moved::Wall(5.5), 6),
        (Moved::Turned, 5),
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
        let mut closed = 0;
        for at in [-half, 0.0, half] {
            for ((k, over), member) in OPS.iter().zip(&over).zip(recorded(moved, at)) {
                if !over.1.escalations.is_empty() {
                    continue;
                }
                closed += 1;
                assert_eq!(over.0, member.0, "{k:?}, {moved:?} at {at}");
                assert_eq!(
                    over.1.verdicts, member.1.verdicts,
                    "{k:?}, {moved:?} at {at}"
                );
            }
        }
        let open: Vec<_> = (OPS.iter().zip(&over))
            .flat_map(|(k, (_, left))| left.escalations.iter().map(move |e| (k, e)))
            .collect();
        assert!(closed >= 3 * close, "{moved:?}: {closed} close, {open:#?}");
    }
}

/// **A pair builds alike however it stands**: a box's corner over what the face
/// does not hold, a corner beside a horn, and one that bends in off the arc, their
/// unions square and turned. Red where how far the touching face runs along a
/// corner's divider is met at an edge of its other pass, which stands at nothing or
/// at a rounding from the point, and where a divider that the face does not hold
/// has no run at all.
fn a_turned_pair_builds_as_it_does_square() {
    use geom_core::{RigidMotion, UnitVec3, Vec3};
    let turned = |body: &AtRestBody<f64>| {
        let turn = RigidMotion::rotation(UnitVec3::along(Vec3::new(1.0, -2.0, 0.5)), 1.9);
        let turn = topo::Isometry::Proper(turn.unwrap());
        body.moved_by(&turn, tol()).unwrap()
    };
    let pairs = [
        (
            touching(6.0, 3.0),
            boxed((3.0, 4.0), (5.0, 6.0), (3.0, 4.0)),
        ),
        beside_an_arc(
            corner([270.0, 360.0], [-30.0, 30.0], 0.5),
            corner([45.0, 135.0], [0.0, -60.0], 0.45),
        ),
        beside_an_arc(
            corner([270.0, 315.0], [30.0, -60.0], 0.5),
            corner([90.0, 180.0], [-30.0, -30.0], 0.45),
        ),
    ];
    for (n, (a, b)) in pairs.iter().enumerate() {
        let made = [operate(0, a, b), operate(0, &turned(a), &turned(b))].map(said);
        let [Builds(square), Builds(turned)] = made else {
            panic!("pair {n}: {made:?}")
        };
        assert!((square - turned).abs() < 1e-9, "pair {n}: {made:?}");
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        f64::from(u32::try_from(self.0 >> 33).unwrap()) / f64::from(1_u32 << 31) }
    fn of(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.f() }
}
fn env(name: &str, or: u64) -> u64 { std::env::var(name).map_or(or, |v| v.parse().unwrap()) }

#[test]
fn mine() {
    use geom_core::{RigidMotion, UnitVec3, Vec3};
    use std::sync::atomic::Ordering::Relaxed;
    use topo::rv;
    let kind = env("KIND", 0);
    let mut r = Rng(env("SEED", 1).wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    let mut t = std::collections::BTreeMap::<String, u32>::new();
    let start = std::time::Instant::now();
    let mut n = 0;
    let quiet = |f: &dyn Fn() -> Said| std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())).ok();
    while start.elapsed().as_secs() < env("SECS", 70) {
        n += 1;
        let reach = r.of(0.02, 0.5);
        let (tang, turns) = match kind {
            // off the arc, at any angle; shallow; strongly bent, small; author's shapes jittered
            0 => { let a = r.of(182.0, 300.0); ([a, r.of(a + 15.0, 358.0)], [0.0, 0.0]) }
            1 => { let g = [0.0, 0.01, 0.2, 2.0][(r.f() * 4.0) as usize]; ([180.0 + g, r.of(215.0, 340.0)], [0.0, 0.0]) }
            2 => { let a = r.of(190.0, 270.0); let b = r.of(a + 40.0, 352.0); let w = b - a; ([a, b], [r.of(-9.0, w), r.of(-9.0, w)]) }
            _ => { let a = r.of(230.0, 280.0); ([a, 360.0], [r.of(-60.0, 0.0), r.of(10.0, 60.0)]) }
        };
        let from = r.of(0.0, 360.0);
        let b = corner([from, from + r.of(25.0, 170.0)], [r.of(-20.0, 20.0), r.of(-20.0, 20.0)], r.of(0.1, 0.45));
        let made = std::panic::catch_unwind(|| beside_an_arc(corner(tang, turns, reach), b));
        let Ok((a, b)) = made else { *t.entry("unbuilt".into()).or_default() += 1; continue };
        let axis = UnitVec3::along(Vec3::new(r.of(-1.0, 1.0), r.of(-1.0, 1.0), 1.0));
        let by = r.of(0.2, 3.0);
        let turned = |body: &AtRestBody<f64>| body.moved_by(&topo::Isometry::Proper(RigidMotion::rotation(axis, by).unwrap()), tol()).unwrap();
        let (ta, tb) = (turned(&a), turned(&b));
        let (va, vb) = (volume(&a), volume(&b));
        let mut both: Vec<f64> = Vec::new();
        for k in [0usize, 2, 5] {
            let mut got = Vec::new();
            for (x, y) in [(&a, &b), (&ta, &tb)] {
                for mode in [rv::MAIN, rv::CHECK] { rv::set(mode); got.push(quiet(&|| match operate(k, x, y) { Ok(BooleanResult::Empty) => Builds(0.0), Ok(BooleanResult::Body(r)) => Builds(volume(&r.body)), Err(e) => Refuses(e.kind()) })); }
            }
            rv::set(0);
            for g in &got { if let Some(Builds(v)) = g { both.push(match k { 0 => va + vb - v, 2 => *v, _ => vb - v }); } }
            let s = |g: &Option<Said>| match g { Some(Builds(_)) => "builds".into(), Some(Refuses(e)) => format!("{e:?}"), None => "PANIC".into() };
            for (p, name) in ["square", "turned"].iter().enumerate() {
                let (m, h) = (s(&got[2 * p]), s(&got[2 * p + 1]));
                *t.entry(if m == h { format!("same {}", if m == "builds" { "builds" } else { "refuses" }) } else { format!("{name}: main {m} here {h}") }).or_default() += 1;
            }
        }
        if both.iter().any(|x| (x - both[0]).abs() > 1e-6) { println!("  VOLUMES {n} tang {tang:?} turns {turns:?} reach {reach}: {both:?}"); *t.entry("volumes disagree".into()).or_default() += 1; }
    }
    println!("kind {kind}: {n} draws eps {}", tol().eps());
    for (k, n) in &t { println!("  {n:4} {k}"); }
    let long = rv::LONG.lock().unwrap();
    println!("  refused {} passed {} bounded {} none {} checked {} long {}", rv::REFUSED.load(Relaxed), rv::PASSED.load(Relaxed), rv::BOUNDED.load(Relaxed), rv::BOUNDEDNONE.load(Relaxed), rv::CHECKED.load(Relaxed), long.len());
    let mut u: Vec<_> = long.iter().collect(); u.sort(); u.dedup();
    for l in u.iter().take(12) { println!("    {l}"); }
}
