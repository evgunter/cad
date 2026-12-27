//! **The result of a boolean, met with one of its operands again, answers
//! what the sets say**, though every vertex, edge midpoint and face point of
//! the operand that is asked for its side lies on the result's boundary.
//!
//! Two unit squares side by side, one half a side up, share half a side. The
//! middle of each one's is a corner of their union, so no point of the
//! square's own says that half of the side is inside the union. The union's
//! edge that lies in the square's side says it: square to that edge the side
//! runs into the union's material one way and along its face the other
//! (`boolean::shell_witness`, `beside_edges`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Role;
use geom_core::{Decide, Interval, Point3, Sign, Sym, Tol};
use topo::test_support as fx;
use topo::{AtRestBody, Body, BooleanOp, BooleanResult};

// Gated to what reads the side, and to what records the edge in the face.
test_utils::gated_to![
    "crates/topo/src/boolean/shell_witness.rs",
    "crates/topo/src/boolean/join.rs",
    "crates/topo/src/boolean/reduce.rs",
    "crates/topo/src/stands.rs",
];

const OPS: [BooleanOp; 3] = [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract];

type Corners<'a> = &'a [(f64, f64)];

fn tol() -> Tol {
    Tol::witness()
}

fn prism(corners: Corners<'_>, z: (f64, f64)) -> AtRestBody<f64> {
    fx::finished(
        "a prism",
        fx::prism_z::<f64>(corners, z.0, z.1, tol()).body,
        tol(),
    )
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    topo::mass_properties_structural(body, tol())
        .unwrap()
        .volume
}

/// `op` of `a` and `b`, `None` where nothing is left.
fn built(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Option<AtRestBody<f64>> {
    match topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => Some(out.body),
        Ok(BooleanResult::Empty) => None,
        Err(e) => panic!("{op:?}: {e:?}"),
    }
}

/// Every operation of `x` and `y`, both ways round, held to the volume `both`
/// that they share.
fn meet(name: &str, x: &AtRestBody<f64>, y: &AtRestBody<f64>, both: f64) {
    let (vx, vy) = (volume(x), volume(y));
    for (a, b, va, vb) in [(x, y, vx, vy), (y, x, vy, vx)] {
        for (op, want) in OPS.into_iter().zip([va + vb - both, both, va - both]) {
            let got = built(op, a, b).map_or(0.0, |out| volume(&out));
            assert!(
                (got - want).abs() < 1e-9,
                "{name}, {op:?}: {got} for {want}"
            );
        }
    }
}

/// Every result of `a` and `b` met with each of the two again.
fn again(name: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    let both = built(BooleanOp::Intersect, a, b).map_or(0.0, |out| volume(&out));
    let (va, vb) = (volume(a), volume(b));
    let shared = [[va, vb], [both, both], [va - both, 0.0]];
    for (op, shared) in OPS.into_iter().zip(shared) {
        let Some(x) = built(op, a, b) else { continue };
        for (y, shared) in [a, b].into_iter().zip(shared) {
            meet(&format!("{name}, {op:?} again"), &x, y, shared);
        }
    }
}

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// **Two squares**, one half a side up. Red where the operand's own points
/// are all that is asked, for one of the two ways round of each operation:
/// the one that would leave the operand uncut.
#[test]
fn two_squares_half_a_side_apart_meet_their_operand_again() {
    let up = [(1.0, 0.5), (2.0, 0.5), (2.0, 1.5), (1.0, 1.5)];
    again(
        "side by side",
        &prism(&SQUARE, (0.0, 1.0)),
        &prism(&up, (0.0, 1.0)),
    );
}

/// **Two triangles that overlap**, the edge of their union in the first's
/// slanted side being a notch's.
#[test]
fn two_triangles_meet_their_operand_again() {
    let one = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
    let other = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)];
    let z = (0.0, 1.0);
    again("triangles", &prism(&one, z), &prism(&other, z));
}

/// **A square less the diamond in it is four corners that touch along
/// lines**, and each line lies in a side of the square. There the result has
/// two edges, and out of the one's wedge is along the other's face, so a line
/// read by one of its edges alone says no side of the square's side. Its top
/// says the side, over the diamond.
#[test]
fn a_square_less_its_diamond_meets_the_square_again() {
    let diamond = [(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)];
    for z in [(0.0, 1.0), (0.5, 1.0), (0.0, 2.0)] {
        again(
            "the diamond",
            &prism(&SQUARE, (0.0, 1.0)),
            &prism(&diamond, z),
        );
    }
}

/// **A plate with two holes, and the plate less another**, in every turn of
/// the list that the first hole's cut is joined in. The order says where the
/// cycles of the plate's faces start, and so which of their points is asked.
#[test]
fn a_plates_difference_meets_the_plate_again_in_every_turn_of_its_cut() {
    let slab = (0.0, 1.0);
    let through = (-2.0, 5.0);
    let less = |a: &AtRestBody<f64>, b| built(BooleanOp::Subtract, a, &b).unwrap();
    let whole = prism(&[(0.0, 0.5), (4.0, 0.5), (4.0, 4.5), (0.0, 4.5)], slab);
    let first = prism(&[(1.0, 1.0), (1.5, 1.0), (1.0, 1.5)], through);
    let second = [(0.5, 1.5), (1.0, 2.0), (0.5, 2.5), (0.0, 2.0)];
    let b = prism(&[(1.0, 1.0), (4.0, 1.0), (4.0, 4.0), (1.0, 4.0)], slab);
    let b = less(
        &b,
        prism(&[(2.5, 2.0), (3.0, 2.5), (2.5, 3.0), (2.0, 2.5)], through),
    );
    let b = less(
        &b,
        prism(&[(2.0, 1.5), (2.5, 2.0), (2.0, 2.5), (1.5, 2.0)], through),
    );
    let fill = prism(&[(3.0, 1.5), (3.5, 2.0), (3.0, 2.5), (2.5, 2.0)], slab);
    let b = built(BooleanOp::Union, &b, &fill).unwrap();
    let sites = fx::boolean_segment_sites(BooleanOp::Subtract, &whole, &first, tol());
    let n = sites.unwrap().map_or(0, |(_, sites)| sites.len());
    assert!(n > 1, "the first cut joins {n} segments");
    for turned in 0..n {
        topo::join_segments_in_order(Some((0..n).map(|i| (i + turned) % n).collect()));
        let plate = built(BooleanOp::Subtract, &whole, &first).unwrap();
        topo::join_segments_in_order(None);
        let plate = less(&plate, prism(&second, through));
        let x = built(BooleanOp::Subtract, &plate, &b).unwrap();
        meet(&format!("turned by {turned}"), &x, &plate, volume(&x));
    }
}

type Record = Vec<(geom_core::decision::Predicate, Sign, Role)>;

/// How far each side of its middle a box here runs.
const HALF: f64 = 1e-4;

type Boxed = Sym<Interval>;

/// `records` over the box of its parameter, by the shipped rules.
fn records_over_a_box<R>(records: impl FnOnce(Boxed) -> R) -> R {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let rules = geom_core::SymRules::shipped();
    let over = || {
        let along = Interval::from_bounds(-HALF, HALF);
        records(Sym::param_over(
            geom_core::ParamSymbol::new(1),
            along,
            -HALF,
            HALF,
        ))
    };
    geom_core::sym::with_session_rules(budget, rules, over).0
}

/// Holds each operation's record over the box to its members' whole, with
/// nothing open in either.
fn as_at_members<const N: usize>(
    over: [(&'static str, Record, usize); N],
    member: impl Fn(f64) -> [(&'static str, Record, usize); N],
) {
    for t in [-HALF, -0.3 * HALF, 0.0, HALF] {
        for ((op, member, left), (_, over, open)) in member(t).iter().zip(&over) {
            let part = member.iter().zip(over).position(|(a, b)| a != b);
            assert!(
                *open == 0 && *left == 0 && member == over,
                "{op} at {t:e}: {open} open over the box, {left} at the member; {} and {}, \
                 parting at {part:?}: {:?} against {:?}",
                member.len(),
                over.len(),
                part.map(|i| member[i]),
                part.map(|i| over[i])
            );
        }
    }
}

/// Each operation that asks the square beside the union's edge: its record,
/// and how many readings it left open. The second square stands `t` higher,
/// so the edge moves in the first one's side.
fn records<T>(t: T) -> [(&'static str, Record, usize); 3]
where
    T: Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let k = T::from_f64;
    let square = |x: f64, y: T| {
        let mut body = Body::<T>::new();
        fx::prism_ops(
            &mut body,
            &SQUARE,
            (0.0, 1.0),
            |u, v, z| Point3::new(k(x + u), y + k(v), k(z)),
            fx::FaceGeometry::Certified,
            tol(),
        );
        fx::describe_as_intersections(&mut body, tol());
        fx::finished("a square", body, tol())
    };
    let (a, b) = (square(0.0, T::zero()), square(1.0, k(0.5) + t));
    let x = topo::union(&a, &b, tol()).unwrap();
    let x = x.body().unwrap();
    ["x + a", "a & x", "a - x"].map(|op| {
        let (built, run) = geom_core::k_stats::detached(|| {
            match op {
                "x + a" => topo::union(&x.body, &a, tol()),
                "a & x" => topo::intersect(&a, &x.body, tol()),
                _ => topo::subtract(&a, &x.body, tol()),
            }
            .map(|_| ())
        });
        built.unwrap_or_else(|e| panic!("{op}: {e:?}"));
        let recorded = run.recorded();
        let verdicts = recorded.verdicts.iter();
        let record = verdicts.map(|v| (v.predicate, v.sign, v.role)).collect();
        (op, record, recorded.escalations.len())
    })
}

/// **Over a box that moves the edge in the side, each operation takes the
/// record of its members whole and leaves nothing open.** At the middle the
/// side's own point stands on the edge, and at the others it does not: the
/// answer is one, and which reading gave it is not on the record.
#[test]
fn a_square_beside_a_moving_one_is_read_over_a_box_as_at_its_members() {
    as_at_members(records_over_a_box(records), records::<f64>);
}

/// The clasp about the unit block of `on_verdict`'s
/// `a_shell_beside_faces_that_only_touch_it_lies_on_its_twin`, its far side
/// `t` further out: the block united with the two, and they with themselves,
/// its record and how many readings it left open. An intersection or a
/// difference of a body that touches itself records otherwise over a box,
/// whatever it is cut by
/// (`work/boxfinish/a-body-that-touches-itself-records-otherwise-over-a-box-when-it-is-cut.md`).
fn clasped<T>(t: T) -> [(&'static str, Record, usize); 3]
where
    T: Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let k = T::from_f64;
    let prism = |corners: &[(f64, f64)]| {
        let mut body = Body::<T>::new();
        fx::prism_ops(
            &mut body,
            corners,
            (0.0, 1.0),
            |u, v, z| Point3::new(if u == 3.0 { k(u) + t } else { k(u) }, k(v), k(z)),
            fx::FaceGeometry::Certified,
            tol(),
        );
        fx::describe_as_intersections(&mut body, tol());
        fx::finished("a prism", body, tol())
    };
    let clasp = [
        (-1.0, -2.0),
        (3.0, -2.0),
        (3.0, 2.0),
        (1.0, 2.0),
        (1.0, 1.0),
        (2.0, 1.0),
        (2.0, -1.0),
        (0.0, -1.0),
        (0.0, 0.0),
        (-1.0, 0.0),
    ];
    let (x, clasp) = (prism(&SQUARE), prism(&clasp));
    let held = topo::union(&x, &clasp, tol()).unwrap();
    let held = &held.body().unwrap().body;
    ["held + x", "x + held", "held + held"].map(|op| {
        let (built, run) = geom_core::k_stats::detached(|| {
            match op {
                "held + x" => topo::union(held, &x, tol()),
                "x + held" => topo::union(&x, held, tol()),
                _ => topo::union(held, held, tol()),
            }
            .map(|_| ())
        });
        built.unwrap_or_else(|e| panic!("{op}: {e:?}"));
        let recorded = run.recorded();
        let verdicts = recorded.verdicts.iter();
        let record = verdicts.map(|v| (v.predicate, v.sign, v.role)).collect();
        (op, record, recorded.escalations.len())
    })
}

/// **Over a box that moves a side of the clasp, each operation takes the
/// record of its members whole and leaves nothing open**: whether a pair of
/// faces covers is one answer, and the readings under it are not on the
/// record.
#[test]
fn a_block_in_a_moving_clasp_is_read_over_a_box_as_at_its_members() {
    as_at_members(records_over_a_box(clasped), clasped::<f64>);
}
