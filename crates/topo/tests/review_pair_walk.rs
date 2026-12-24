//! **Reviewer rows for the searches that name what stands** (PR 10503): a
//! leaf that the drive's comparison certifies, against the members it holds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Bracket, Mark, Verdict};
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymRetry, SymRules, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
use topo::{AtRestPolicy, Body, BooleanResult, SurfaceKey};

/// What a certificate compares of a record: its decisions, and the
/// candidates that stand (`editor_core::resolve::VerdictRow`).
type Compared = (Vec<Verdict>, Vec<Mark>);

/// Two slanted prisms on one ground plane, never nearer than 0.6, united:
/// their boxes meet where `d > 0`. The first has a notch whose corner's
/// box the second's reaches from `d = 0.002`, a pair of side faces that
/// reads clear. The record, what is undecided, and the plane record each
/// face of the result lies on.
fn united<T: AtRestPolicy + Decide + Bounds>(d: T) -> (Compared, usize, Vec<SurfaceKey>) {
    let tol = Tol::witness();
    let k = T::from_f64;
    let prism = |sides: &[(f64, f64)], by: T| {
        let mut body = Body::<T>::new();
        let at = |x: f64, y: f64, z: f64| Point3::new(k(x) - by, k(y), k(z));
        prism_ops(
            &mut body,
            sides,
            (0.0, 1.0),
            at,
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut body, tol);
        finished("a prism", body, tol)
    };
    let notched = [
        (0.0, 0.0),
        (1.0, -1.0),
        (2.0, 0.0),
        (1.5, 0.25),
        (1.998, 0.5),
        (1.0, 1.0),
    ];
    let a = prism(&notched, k(0.0));
    let b = prism(&[(2.0, 0.9), (4.0, -0.6), (4.3, 2.1)], d);
    let bracket = Bracket::open();
    let built = topo::union(&a, &b, tol);
    let mut record = bracket.finish();
    record.marks.retain(|m| m.candidate().is_some());
    let Ok(BooleanResult::Body(body)) = built else {
        panic!("two prisms apart unite");
    };
    let on = body.body.faces().map(|(_, f)| f.surface).collect();
    (
        (record.verdicts, record.marks),
        record.escalations.len(),
        on,
    )
}

/// **Every member of a leaf that certifies lays its faces on the plane
/// records the witness lays them on.** The leaf is `d` in
/// `[-0.001, 0.003]`, its witness at `0.001`. Red: the leaf leaves its
/// witness's record, and a member at `d < 0`, whose boxes miss, is never
/// asked for the glue that puts the second prism's two caps on the
/// first's planes. The glued pair stands in the leaf and in the witness, so
/// no name tells them from that member
/// (`work/oneround/a-face-the-other-operand-never-touches-is-moved-onto-its-plane-where-their-boxes-meet.md`).
#[test]
fn a_leaf_that_certifies_holds_no_member_on_other_plane_records() {
    let (mid, half) = (1e-3, 2e-3);
    let (witness, _, on) = united(mid);
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let ((leaf, undecided, _), _) = geom_core::sym::with_session_retry(
        budget,
        SymRules::shipped(),
        SymRetry::kept_atom(),
        || {
            let (lo, hi) = (mid - half, mid + half);
            let symbol = ParamSymbol::new(0xd1);
            united(Sym::param_over(
                symbol,
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            ))
        },
    );
    let certifies = undecided == 0 && leaf == witness;
    if !certifies {
        return;
    }
    for d in [-1e-3, -2e-4, 5e-4, 3e-3] {
        let (member, _, member_on) = united(d);
        assert_eq!(member_on, on, "the member at {d} lays its faces elsewhere");
        assert_eq!(member, witness, "the member at {d} decides otherwise");
    }
}
