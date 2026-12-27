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
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, Tol};
use topo::test_support::{self as fx, finished};
use topo::{
    AtRestBody, Body, BooleanError, BooleanErrorKind, BooleanOp, BooleanResult, EdgePieceClass,
};

type Out<T> = Result<BooleanResult<T>, BooleanError>;

/// The scalars that the rows build at.
trait Scalar: topo::AtRestPolicy<Finished = AtRestBody<Self>> + Decide + Bounds {}
impl<T: topo::AtRestPolicy<Finished = AtRestBody<T>> + Decide + Bounds> Scalar for T {}

fn tol() -> Tol {
    Tol::witness()
}

/// A prism over a `(y, z)` profile, along `x`, all in quarters.
fn along_x<T: Scalar>(profile: &[(f64, f64)], x: (T, T)) -> AtRestBody<T> {
    let mut body = Body::<T>::new();
    let quarter = |v: T| v * T::from_f64(0.25);
    let at = |y, z, end| {
        let x = if end == 0.0 { x.0 } else { x.1 };
        Point3::new(quarter(x), quarter(T::from_f64(y)), quarter(T::from_f64(z)))
    };
    let faces = fx::FaceGeometry::Certified;
    fx::prism_ops(&mut body, profile, (0.0, 1.0), at, faces, tol());
    fx::describe_as_intersections(&mut body, tol());
    finished("a prism along x", body, tol())
}

fn boxed<T: Scalar>(x: (T, T), (y0, y1): (f64, f64), (z0, z1): (f64, f64)) -> AtRestBody<T> {
    along_x(&[(y0, z0), (y1, z0), (y1, z1), (y0, z1)], x)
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
    let unite = |a: &AtRestBody<T>, b: &AtRestBody<T>| match topo::union(a, b, tol()) {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("the operand builds: {other:?}"),
    };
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

/// What one operation of [`recorded`] came to.
type Read = (Option<BooleanErrorKind>, Recorded, Vec<EdgePieceClass>);

/// Each operation on a box that reaches `by` quarters past `x = 0.625`, its
/// corner at the touching point (`y0 = 5`) or clear of it: why it refused,
/// what it put on the record, and the class of each edge beside a vertex that
/// the two solids share.
fn recorded<T: Scalar>(y0: f64, by: T) -> Vec<Read> {
    let a = touching::<T>(6.0, 3.0);
    let k = T::from_f64;
    let b = boxed((k(2.5) + by, k(4.0)), (y0, 6.0), (3.0, 4.0));
    (0..OPS.len())
        .map(|op| {
            let bracket = Bracket::open();
            let refused = operate(op, &a, &b).err().map(|why| why.kind());
            let log = bracket.finish();
            let (x, y) = if OPS[op].1 { (&b, &a) } else { (&a, &b) };
            let kind = [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract][op / 2];
            let classes = topo::boolean_reduce(kind, x, y, tol())
                .unwrap()
                .edge_classes;
            (refused, log, classes)
        })
        .collect()
}

/// **A box of poses records what its members do**, at the touching point and
/// clear of it: the box's far wall moves, which touches nothing. A record that
/// a pair of vertices does not keep leaves its readings on the log, at a box
/// and at each member alike. The box classes each edge as each member does.
/// Red where a pair is held to the face's arcs by a
/// reading that a box makes and a member does not.
#[test]
fn a_box_of_poses_records_what_its_members_do() {
    let half = 1e-3;
    for y0 in [5.0, 5.5] {
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (over, _) = with_session(budget, || {
            let by = ParamSymbol::new(test_utils::symbol_id("far_wall"));
            let range = Interval::from_bounds(-half, half);
            recorded(y0, Sym::param_over(by, range, -half, half))
        });
        let mut closed = 0;
        for at in [-half, 0.0, half] {
            for ((k, over), member) in OPS.iter().zip(&over).zip(recorded(y0, at)) {
                if !over.1.escalations.is_empty() {
                    continue;
                }
                closed += 1;
                assert_eq!(over.0, member.0, "{k:?} from {y0} at {at}");
                assert_eq!(
                    over.1.verdicts, member.1.verdicts,
                    "{k:?} from {y0} at {at}"
                );
            }
        }
        assert_eq!(closed, 3 * OPS.len(), "from {y0}: every operation closes");
    }
}
