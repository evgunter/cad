//! **A Boolean at a point where a wall of one operand comes to nothing but
//! the point**: a corner of the wall's outline stands on another of its own
//! edges. The union that makes the operand divides the wall there
//! (`crates/topo/src/boolean/cut_apart.rs`), so it has two faces of one plane
//! that meet at one vertex. The other operand has a corner, or an edge, there
//! too.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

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

/// **A wedge that crosses at the vertex of the two faces builds.** An edge of
/// it runs along the narrow wedge's top edge, which the box's bottom holds: at
/// the one end `a` has one vertex, at the other one for each. Red where the
/// two ends' readings of the line have to agree, or put the crossing along it
/// on two sides of the edge.
#[test]
fn a_wedge_across_the_vertex_of_two_faces_builds() {
    let a = touching(7.0, 2.0);
    let b = along_x(&[(5.0, 3.0), (6.0, 3.0), (5.0, 4.0)], (2.0, 5.0));
    let (va, vb, both) = (29.0 / 128.0, 3.0 / 128.0, 37.0 / 2880.0);
    check(
        "a wedge through the corner",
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

/// A convex prism over `base`, counterclockwise seen from where `along` comes
/// from, in quarters: a body to build, and half-spaces to measure.
struct Member {
    base: Vec<[f64; 3]>,
    along: [f64; 3],
}

impl Member {
    /// Over the `(y, z)` profile `at`, drawn at `x`.
    fn over(x: f64, at: &[(f64, f64)], along: [f64; 3]) -> Self {
        let base = at.iter().map(|&(y, z)| [x, y, z]).collect();
        Self { base, along }
    }

    fn body(&self) -> AtRestBody<f64> {
        prism(&self.base, self.along)
    }

    /// The half-spaces `n·x ≤ d` that hold it, in model units.
    fn planes(&self) -> Vec<([f64; 3], f64)> {
        let sub = |a: [f64; 3], b: [f64; 3]| [0, 1, 2].map(|k| a[k] - b[k]);
        let cross = |a: [f64; 3], b: [f64; 3]| {
            [0, 1, 2].map(|k| a[(k + 1) % 3] * b[(k + 2) % 3] - a[(k + 2) % 3] * b[(k + 1) % 3])
        };
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let n = self.base.len();
        let inner = [0, 1, 2]
            .map(|k| self.base.iter().map(|p| p[k]).sum::<f64>() / n as f64 + self.along[k] / 2.0);
        let far = [0, 1, 2].map(|k| self.base[0][k] + self.along[k]);
        let cap = cross(
            sub(self.base[1], self.base[0]),
            sub(self.base[2], self.base[0]),
        );
        let side = |k: usize| {
            let edge = sub(self.base[(k + 1) % n], self.base[k]);
            (self.base[k], cross(edge, self.along))
        };
        [(self.base[0], cap), (far, cap)]
            .into_iter()
            .chain((0..n).map(side))
            .map(|(at, normal)| {
                let out = dot(normal, sub(at, inner)).signum();
                let normal = normal.map(|c| c * out);
                (normal, dot(normal, at) / 4.0)
            })
            .collect()
    }
}

/// How `a` is drawn about a line that one of its faces holds, and where `b`
/// stands on that line, in quarters. The line is `z = 3`, `y = 5 + slope · (x
/// − 4)`; `a`'s edge runs along it from `x = 4` over `width`.
#[derive(Clone, Copy, Debug)]
struct Pose {
    slope: f64,
    width: f64,
    /// Where the foot of the wedge under the line starts.
    foot: f64,
    /// Whether a wall of `a` stands across the line's near end, at `x = 4`, and
    /// across `x = 5`. Where one does, the faces there are parted at the line
    /// and `a` has one vertex at its end; else it has one for the edge and one
    /// for the box, or the edge's alone.
    walls: [bool; 2],
    /// Where `b`'s edge runs along the line.
    b: (f64, f64),
    /// The way each face of `b` at that edge leaves the line, `(y, z)`,
    /// counterclockwise.
    sides: [(f64, f64); 2],
}

impl Pose {
    fn of_a(&self) -> Vec<Member> {
        let Self {
            slope, width, foot, ..
        } = *self;
        let wall = |x| Member::over(x, &[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], [1.0, 0.0, 0.0]);
        let mut all = vec![
            Member::over(
                4.0,
                &[(4.0, 3.0), (7.0, 3.0), (7.0, 4.0), (4.0, 4.0)],
                [1.0, 0.0, 0.0],
            ),
            Member::over(
                4.0,
                &[(foot, 2.0), (5.0, 2.0), (5.0, 3.0)],
                [width, slope * width, 0.0],
            ),
        ];
        all.extend(
            [3.0, 5.0]
                .into_iter()
                .zip(self.walls)
                .filter(|(_, is)| *is)
                .map(|(x, _)| wall(x)),
        );
        all
    }

    fn of_b(&self) -> Member {
        let (from, to) = self.b;
        let (y, z) = (5.0 + self.slope * (from - 4.0), 3.0);
        let [p, q] = self.sides.map(|(dy, dz)| (y + dy, z + dz));
        Member::over(
            from,
            &[(y, z), p, q],
            [to - from, self.slope * (to - from), 0.0],
        )
    }

    /// What each operation comes to, in the order of [`OPS`]: the volume, which
    /// has to be that of the half-spaces, or the refusal. Every touch of a built
    /// body's edges has to be on its records ([`unrecorded`]).
    fn outcomes(&self) -> [Result<f64, BooleanError>; 6] {
        use crate::join_pierce_runs_sweep::convex_volume;
        let (of_a, of_b) = (self.of_a(), self.of_b());
        let a = of_a[1..]
            .iter()
            .fold(of_a[0].body(), |a, m| unite(&a, &m.body()));
        let sum = |with: &[([f64; 3], f64)]| -> f64 {
            of_a.iter()
                .map(|m| convex_volume(&[&m.planes(), with].concat()))
                .sum()
        };
        let (va, vb, both) = (sum(&[]), convex_volume(&of_b.planes()), sum(&of_b.planes()));
        let want = [
            va + vb - both,
            va + vb - both,
            both,
            both,
            va - both,
            vb - both,
        ];
        let b = of_b.body();
        core::array::from_fn(|k| {
            let what = format!("{self:?}, {}; {}", OPS[k].0, test_utils::fuzz::replay());
            let got = match operate(k, &a, &b)? {
                BooleanResult::Empty => 0.0,
                BooleanResult::Body(r) => {
                    let missing = unrecorded(&r);
                    assert!(missing.is_empty(), "{what}: no record of {missing:?}");
                    volume(&r.body)
                }
            };
            assert!(
                (got - want[k]).abs() < 1e-9,
                "{what}: {got}, want {}",
                want[k]
            );
            Ok(got)
        })
    }
}

/// The pairs of `out`'s cells that touch along a length with no record of it:
/// two edges over one stretch of a line, or an edge inside a face, every
/// carrier a line or a plane. Read off the corners alone.
fn unrecorded(out: &topo::BooleanBody<f64>) -> Vec<[topo::Cell; 2]> {
    use geom_core::Vec3;
    use topo::Cell;
    const NEAR: f64 = 1e-7;
    let body = &out.body;
    let ends = |e| {
        let (u, v) = body.edge_vertices(e).unwrap();
        [u, v].map(|v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap())
    };
    let edges: Vec<_> = body.edges().map(|(e, _)| (e, ends(e))).collect();
    let recorded = |x: Cell, y: Cell| {
        (out.contacts().cell_pairs()).any(|pair| pair == (x, y) || pair == (y, x))
    };
    let mut missing = Vec::new();
    for (i, &(e, [p, q])) in edges.iter().enumerate() {
        let along = (q - p).normalize();
        for &(f, [r, s]) in &edges[i + 1..] {
            let off = |x: Point3<f64>| (x - p).cross(along).norm();
            let at = [r, s].map(|x| (x - p).dot(along));
            let shared = at[0].max(at[1]).min((q - p).norm()) - at[0].min(at[1]).max(0.0);
            if off(r).max(off(s)) < NEAR && shared > NEAR && !recorded(Cell::Edge(e), Cell::Edge(f))
            {
                missing.push([Cell::Edge(e), Cell::Edge(f)]);
            }
        }
    }
    for (f, face) in body.faces() {
        let sides: Vec<[Point3<f64>; 2]> = core::iter::once(face.outer)
            .chain(face.rings.iter().copied())
            .flat_map(|l| {
                let ring = body.loop_vertices(l).unwrap();
                let at: Vec<_> = (ring.iter())
                    .map(|&v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap())
                    .collect();
                (0..at.len())
                    .map(|k| [at[k], at[(k + 1) % at.len()]])
                    .collect::<Vec<_>>()
            })
            .collect();
        let o = sides[0][0];
        let normal = (sides.iter())
            .fold(Vec3::new(0.0, 0.0, 0.0), |n, [p, q]| {
                n + (*p - o).cross(*q - o)
            })
            .normalize();
        for &(e, [p, q]) in &edges {
            let mid = p + (q - p) * 0.5;
            let off_plane = [p, q].map(|x| (x - o).dot(normal).abs());
            let on_side = |[r, s]: &[Point3<f64>; 2]| {
                let t = ((mid - *r).dot(*s - *r) / (*s - *r).dot(*s - *r)).clamp(0.0, 1.0);
                (mid - (*r + (*s - *r) * t)).norm() < NEAR
            };
            if off_plane[0].max(off_plane[1]) > NEAR || sides.iter().any(on_side) {
                continue;
            }
            // The turn of the boundary about the edge's middle.
            let turn: f64 = (sides.iter())
                .map(|[r, s]| {
                    let (u, v) = (*r - mid, *s - mid);
                    u.cross(v).dot(normal).atan2(u.dot(v))
                })
                .sum();
            if turn.abs() > 1.0 && !recorded(Cell::Edge(e), Cell::Face(f)) {
                missing.push([Cell::Edge(e), Cell::Face(f)]);
            }
        }
    }
    missing
}

/// **A solid with an edge on a line that the other's face holds builds**,
/// whichever vertices the other has at the line's two ends: the edge that
/// runs along the line under the face has its own, the face's may be another.
/// Red where a touch that one end alone reads is a broken invariant, and for
/// the flush sides where the crossing's two ends are on two sides of the edge.
#[test]
fn a_solid_along_a_line_that_a_face_holds_builds() {
    let pose = |slope, width, foot, walls, b, sides| Pose {
        slope,
        width,
        foot,
        walls,
        b,
        sides,
    };
    let (up, flush, level) = ((0.0, 1.0), (1.0, 0.0), (-1.0, 0.0));
    for pose in [
        // One vertex at one end, or at the other.
        pose(0.0, 1.0, 2.0, [true, false], (2.0, 5.0), [flush, up]),
        pose(0.0, 1.0, 2.0, [false, true], (4.0, 5.0), [flush, up]),
        pose(0.0, 1.0, 2.0, [true, false], (2.0, 5.0), [up, level]),
        // Off the way that the wall's half-turn is divided.
        pose(0.5, 1.0, 2.0, [true, false], (2.0, 5.0), [flush, up]),
        pose(0.25, 1.0, 3.0, [true, false], (4.25, 5.0), [(1.0, 0.5), up]),
        // The edge's vertex alone at an end, inside the face.
        pose(
            -0.25,
            0.5,
            3.0,
            [false, false],
            (2.0, 5.0),
            [up, (-1.0, 0.5)],
        ),
    ] {
        for (out, (op, _)) in pose.outcomes().into_iter().zip(OPS) {
            if let Err(why) = out {
                panic!("{pose:?}, {op}: {why:?}");
            }
        }
    }
}

/// **Every body that a solid along such a line builds is right**, with each
/// touch of its edges on record (shape 1). Refusals are not counted: an edge
/// of `a` inside its own face is met by few operations yet
/// (`work/pointlink/a-solid-along-a-line-that-a-face-holds-refuses-at-most-poses.md`).
#[test]
fn a_solid_drawn_along_a_line_that_a_face_holds_builds_right_or_refuses() {
    const ROUND: [(f64, f64); 11] = [
        (1.0, 0.0),
        (1.0, 0.5),
        (0.0, 1.0),
        (-1.0, 0.5),
        (-1.0, 0.0),
        (-1.5, -0.25),
        (-1.5, -0.5),
        (-0.5, -1.0),
        (0.0, -1.0),
        (0.5, -1.0),
        (1.0, -0.5),
    ];
    let mut rng = test_utils::fuzz::start("a line that a face holds");
    for _ in 0..test_utils::fuzz::scaled(8) {
        let mut one_of = |of: &[f64]| of[rng.below(of.len())];
        let (slope, width) = (one_of(&[0.0, 0.5, 0.25, -0.25]), one_of(&[1.0, 1.0, 0.5]));
        let (foot, b) = (
            one_of(&[2.0, 3.0]),
            (one_of(&[2.0, 4.0, 4.25]), one_of(&[4.5, 5.0, 6.0])),
        );
        let walls = [(); 2].map(|()| rng.below(2) == 1);
        // Less than half a turn from the one side to the other.
        let at = rng.below(ROUND.len());
        let sides: Vec<_> = (1..ROUND.len())
            .map(|k| [ROUND[at], ROUND[(at + k) % ROUND.len()]])
            .filter(|[p, q]| p.0 * q.1 - p.1 * q.0 > 0.0)
            .collect();
        let sides = sides[rng.below(sides.len())];
        let pose = Pose {
            slope,
            width,
            foot,
            walls,
            b,
            sides,
        };
        pose.outcomes();
    }
}
