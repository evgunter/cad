//! **An operation done again with its lines parted, over a box**
//! (`two_lines_of_one_solid_in_one_face.rs`, `topo`'s `boolean::ops::boolean_door`):
//! the box reads as its members do, or leaves open what they differ on.
//!
//! *Not yet* certified: `topo::GermOrderRead::Side` is left open at a decided zero, at
//! every member too
//! (`work/boxfinish/three-wedges-touching-on-a-line-in-a-slabs-top-leave-the-germs-side-open-over-a-box.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_join_builds_one_body_in_every_order::tol;
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Bounds, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, SymRules};
use std::collections::BTreeSet;
use topo::test_support as fixtures;
use topo::{AtRestPolicy, Body, BooleanError, BooleanResult, LineWedgeFault};

/// A prism along `x`: its section in `(y, z)`, where it runs from and to, and by how
/// much of the box's variable each of those moves.
struct Prism {
    section: &'static [(f64, f64)],
    along: [f64; 2],
    moves: [f64; 2],
    /// How far its caps lean along `x` for each metre of `y` from the first corner.
    lean: f64,
}

const SLAB: &[(f64, f64)] = &[(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];

fn still(section: &'static [(f64, f64)], along: [f64; 2]) -> Prism {
    Prism {
        section,
        along,
        moves: [0.0; 2],
        lean: 0.0,
    }
}

/// The faces and the edges of what `slab` less the union of `wedges` builds at `s`, or
/// why it refuses, and all that was recorded on the way.
fn cut<T>(slab: &Prism, wedges: &[Prism], s: T) -> (Result<[usize; 2], BooleanError>, Recorded)
where
    T: Decide + Bounds + AtRestPolicy + geom_brep::ScalarLanes,
{
    let of = T::from_f64;
    let solid = |p: &Prism| {
        let mut body = Body::<T>::new();
        let at = |y: f64, z: f64, x: f64| {
            let end = usize::from(x != p.along[0]);
            let x = x + p.lean * (y - p.section[0].0);
            Point3::new(of(x) + of(p.moves[end]) * s, of(y), of(z))
        };
        let along = (p.along[0], p.along[1]);
        let faces = fixtures::FaceGeometry::Certified;
        fixtures::prism_ops(&mut body, p.section, along, at, faces, tol());
        fixtures::describe_as_intersections(&mut body, tol());
        sweep::test_support::finished("a prism", body, tol())
    };
    let bracket = Bracket::open();
    let mut lump = solid(&wedges[0]);
    for wedge in &wedges[1..] {
        lump = match topo::union(&lump, &solid(wedge), tol()) {
            Ok(BooleanResult::Body(lump)) => lump.body,
            other => panic!("the lump: {:?}", other.err()),
        };
    }
    let done = match topo::subtract(&solid(slab), &lump, tol()) {
        Ok(BooleanResult::Body(done)) => Ok([done.body.faces().count(), done.body.edges().count()]),
        Ok(BooleanResult::Empty) => panic!("something is left of the slab"),
        Err(refused) => Err(refused),
    };
    (done, bracket.finish())
}

/// [`cut`] over the box of half width `half`.
fn over(slab: &Prism, wedges: &[Prism], half: f64) -> (Result<[usize; 2], BooleanError>, Recorded) {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let run = || {
        let symbol = ParamSymbol::new(test_utils::symbol_id("s"));
        let s = Sym::param_over(symbol, Interval::from_bounds(-half, half), -half, half);
        cut(slab, wedges, s)
    };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), run).0
}

/// The questions that `record` leaves open.
fn open(record: &Recorded) -> BTreeSet<String> {
    let of = |e: &geom_core::k_stats::Escalation| format!("{:?}", e.source.predicate);
    record.escalations.iter().map(of).collect()
}

/// **The end of an edge on another line parts nothing, wherever along it that end is**,
/// and leaves nothing open. Two grooves on one line leave a ridge, one of them ending
/// 0.75 along it. A third is cut far from them, and its end goes past the same 0.75
/// within the box. The caps lean, so that no other reading finds the two ends level.
///
/// Red where whether an end is short of an edge's is asked before whether it is on the
/// edge's line, and may refuse.
#[test]
fn an_end_level_with_an_edge_on_another_line_leaves_nothing_open() {
    let third = Prism {
        moves: [0.0, 1.0],
        lean: 0.2,
        ..still(&[(3.5, 1.0), (4.0, 0.5), (4.0, 1.0)], [0.1, 0.75])
    };
    let wedges = [
        still(&[(1.5, 0.5), (2.0, 1.0), (1.5, 1.5)], [0.0, 1.0]),
        Prism {
            lean: 0.2,
            ..still(&[(2.0, 1.0), (2.5, 0.5), (2.5, 1.0)], [0.25, 0.75])
        },
        third,
    ];
    let slab = still(SLAB, [-1.0, 5.0]);
    let half = 1e-3;
    let (done, record) = over(&slab, &wedges, half);
    let done = done.expect("the box builds");
    let known = BTreeSet::from([format!("{:?}", topo::GermOrderRead::Side.erased())]);
    assert_eq!(open(&record), known);
    for at in [-half, 0.0, half] {
        let (member, of) = cut(&slab, &wedges, at);
        assert_eq!(member.expect("a member builds"), done, "{at:e}");
        assert_eq!(of.verdicts, record.verdicts, "{at:e}: another record");
    }
}

/// **What a second run could not decide stands beside the first run's refusal.** Over
/// some box the operation done again leaves open whether two sectors overlap, and
/// refuses. Every member builds. So a box that refuses leaves that open, and may not
/// answer for its members.
///
/// Which box it is goes with ε, so three widths are asked.
///
/// Red where a second run that refuses leaves nothing.
#[test]
fn a_box_whose_second_run_is_undecided_is_not_refused_for_its_members() {
    let slab = still(SLAB, [0.3, 0.65]);
    let wedges = [
        still(&[(2.0, 1.0), (2.0, 0.5), (2.5, 1.0)], [0.25, 0.625]),
        still(&[(2.0, 1.0), (2.25, 1.25), (2.0, 1.5)], [1.0, 1.5]),
        Prism {
            moves: [1.0, 0.0],
            ..still(&[(2.0, 1.0), (1.75, 1.0), (1.5, 0.5)], [0.4375, 0.75])
        },
    ];
    let overlap = format!("{:?}", topo::SectorPairRead::Overlap.erased());
    let mut refused = 0;
    for half in [1e-4, 5e-4, 2.8e-3] {
        for at in [-half, 0.0, half] {
            let (member, _) = cut(&slab, &wedges, at);
            assert!(member.is_ok(), "{at:e}: {member:?}");
        }
        let (done, record) = over(&slab, &wedges, half);
        let Err(refusal) = done else { continue };
        let open = open(&record);
        assert!(open.contains(&overlap), "{half:e}: {open:?}, {refusal:?}");
        let first = matches!(
            refusal,
            BooleanError::LineWedges {
                fault: LineWedgeFault::Overlap { .. },
                ..
            }
        );
        refused += usize::from(first);
    }
    assert!(refused > 0, "no box refuses with the first run's refusal");
}
