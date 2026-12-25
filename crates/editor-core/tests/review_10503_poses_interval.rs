//! **What a leaf's record holds of two bodies whose boxes come to meet over
//! it, and whose faces do not**: read by the driver's own row
//! ([`editor_core::resolve::VerdictRow`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::resolve::{RunStatus, VerdictRow};
use editor_core::{MintId, RecipeNodeId};
use geom_core::k_stats::{Bracket, Mark, Recorded};
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymRetry, SymRules, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
use topo::{AtRestPolicy, Body, BooleanResult, NaryEnd, NaryMember, NaryOp, SweepStrategy};

type Corners = [(f64, f64); 4];

/// A prism over `corners`, those that `moves` picks slid along x by `by`.
fn prism<T: AtRestPolicy + Decide + Bounds>(
    corners: Corners,
    z: (f64, f64),
    moves: [bool; 4],
    by: T,
) -> T::Finished {
    let tol = Tol::witness();
    let mut body = Body::<T>::new();
    let at = |x: f64, y: f64, z: f64| {
        let i = corners.iter().position(|&q| q == (x, y)).unwrap();
        let k = T::from_f64;
        Point3::new(if moves[i] { k(x) + by } else { k(x) }, k(y), k(z))
    };
    prism_ops(&mut body, &corners, z, at, FaceGeometry::Certified, tol);
    describe_as_intersections(&mut body, tol);
    finished("a prism", body, tol)
}

fn row(record: &Recorded) -> VerdictRow {
    VerdictRow {
        node: RecipeNodeId(MintId::new(1, 1)),
        outcome: RunStatus::Ok,
        verdicts: record.verdicts.clone(),
        standing: record.marks.iter().copied().filter(Mark::stands).collect(),
    }
}

/// `f` over the box `at ± half`, its record.
fn over(at: f64, half: f64, f: impl FnOnce(Sym<Interval>) -> Recorded) -> Recorded {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (at - half, at + half);
    let retry = SymRetry::kept_atom();
    geom_core::sym::with_session_retry(budget, SymRules::shipped(), retry, || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("by"));
        f(Sym::param_over(
            symbol,
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        ))
    })
    .0
}

const SQUARE: Corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
/// Its box reaches x = 1 where it is not slid, and it stands clear of the
/// square by about 0.9.
const SLANTED: Corners = [(2.5, 0.5), (2.6, 2.0), (2.0, 2.1), (1.0, 2.0)];
const ACROSS: Corners = [(-1.0, -0.3), (4.0, -0.3), (4.0, 0.7), (-1.0, 0.7)];

fn fold<T: AtRestPolicy + Decide + Bounds>(op: NaryOp, by: T) -> Recorded {
    let members = [
        prism(SQUARE, (0.0, 1.0), [false; 4], by),
        prism(SLANTED, (-0.5, 1.5), [true; 4], by),
        prism(ACROSS, (0.3, 0.6), [false; 4], by),
    ];
    let members: Vec<NaryMember<'_, T>> = members
        .iter()
        .map(|body| NaryMember { body, rank: 0 })
        .collect();
    let bracket = Bracket::open();
    let run = topo::nary_boolean(op, &members, SweepStrategy::Realized, Tol::witness());
    let record = bracket.finish();
    match op {
        NaryOp::Intersect => assert!(matches!(run.end, NaryEnd::Empty), "no member meets"),
        _ => assert!(matches!(run.end, NaryEnd::Built), "the fold builds"),
    }
    record
}

/// A leaf over which the slanted prism's box meets the square's and its
/// witness's does not, though no member of the leaf has the two nearer than
/// 0.9: `op` of the two and a bar across them leaves its witness's record.
fn a_leaf_holds_its_witnesss_record(op: NaryOp) {
    let (at, half) = (1e-3, 5e-4);
    let witness = fold(op, at);
    let leaf = over(at, half, |by| fold(op, by));
    assert!(leaf.escalations.is_empty(), "every question is answered");
    assert!(
        row(&witness) == row(&leaf),
        "{op:?}: {} decisions over the leaf and {} at its witness",
        leaf.verdicts.len(),
        witness.verdicts.len()
    );
}

#[test]
fn a_union_whose_first_two_members_stand_apart_holds_its_record() {
    a_leaf_holds_its_witnesss_record(NaryOp::Union);
}

/// **Red at 95f4a40c05.** An intersect's judgement of two members apart is
/// empty, which stands and ends the run there; its witness, whose boxes pass
/// the pair by, judges the others and ends at a fold step. Both are empty.
#[test]
#[ignore = "red: an n-ary intersect of members apart parts where only their boxes meet"]
fn an_intersect_whose_first_two_members_stand_apart_holds_its_record() {
    a_leaf_holds_its_witnesss_record(NaryOp::Intersect);
}

/// The slotted block and the arm of
/// `work/oneround/a-face-the-other-operand-never-touches-…`, the arm's far
/// corner past the slot by `by`: how many of the result's tops lie on the
/// arm's plane, and the union's record.
fn arm_on_a_slotted_block<T: AtRestPolicy + Decide + Bounds>(by: T) -> (usize, Recorded) {
    let tol = Tol::witness();
    let block = [(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (0.0, 3.0)];
    let slot = [(1.0, -1.0), (2.0, -1.0), (2.0, 4.0), (1.0, 4.0)];
    let arm = [(0.5, 2.5), (2.0, 5.0), (1.5, 5.5), (0.5, 5.0)];
    let block = prism(block, (0.0, 1.0), [false; 4], by);
    let slot = prism(slot, (0.5, 2.0), [false; 4], by);
    let arm = prism(arm, (0.2, 1.0 + 4e-10), [false, true, false, false], by);
    let Ok(BooleanResult::Body(block)) = topo::subtract(&block, &slot, tol) else {
        panic!("the slot is cut");
    };
    let bracket = Bracket::open();
    let built = topo::union(&arm, &block.body, tol);
    let record = bracket.finish();
    let moved = match built {
        Ok(BooleanResult::Body(union)) => {
            let mut tops: Vec<_> = union.body.face_views().collect();
            tops.retain(|f| match f.expect_plane_height() {
                Some(z) => z > 1.0 + 2e-10 && z < 1.01,
                None => false,
            });
            tops.len()
        }
        _ => 0,
    };
    (moved, record)
}

/// The height of a level plane's origin.
trait Height {
    fn expect_plane_height(&self) -> Option<f64>;
}
impl<T: AtRestPolicy + Decide + Bounds> Height for topo::FaceView<'_, T> {
    fn expect_plane_height(&self) -> Option<f64> {
        match self.surface().ok()? {
            geom::Surface::Plane { frame } => {
                Some(geom_core::interval::certified_lo(frame.origin().z))
            }
            _ => None,
        }
    }
}

/// **No leaf certifies over members of which one's untouched top is moved
/// onto the arm's plane and another's is not**: at `f64` the second top moves
/// as soon as the arm's box reaches it. A box that holds both is refused:
/// the pair the glue door reads on one carrier stands in the leaf.
#[test]
fn a_leaf_over_a_face_the_glue_door_moves_is_not_its_witness() {
    let (kept, short) = arm_on_a_slotted_block(-1e-7);
    let (moved, _) = arm_on_a_slotted_block(1e-7);
    assert_eq!((kept, moved), (1, 2), "the tops on the arm's plane");
    // The leaf's boxes meet and its witness's do not.
    let leaf = over(-1e-7, 5e-8, |by| arm_on_a_slotted_block(by).1);
    assert!(leaf.escalations.is_empty() && row(&leaf) != row(&short));
    // A leaf that holds both sides of the turn.
    let leaf = over(-1e-7, 3e-7, |by| arm_on_a_slotted_block(by).1);
    assert!(!leaf.escalations.is_empty() || row(&leaf) != row(&short));
}
