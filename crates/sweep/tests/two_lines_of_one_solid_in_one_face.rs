//! **Two edges of one solid that run along each other in a face of the other**
//! (`topo`'s `boolean::ops::boolean_door`, `boolean::reduce::part_in_face`).
//!
//! The solids are those of `a_kept_edge_is_laid_along_its_dropped_face`: a lump of
//! wedges that touch along the line `y = 2, z = 1`, and a slab with that line in its
//! top. Two wedges hold an edge each there and share no vertex where one ends inside
//! the other. Where the operation's own gate finds that the sheets on the line pair
//! against the material, it is done again with those edges parted at each other's
//! ends. Over a box:
//! `editor-core/tests/a_kept_edge_laid_along_its_face_is_read_over_a_box.rs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_join_builds_one_body_in_every_order::tol;
use crate::a_kept_edge_is_laid_along_its_dropped_face::{
    CROSS, CROSS_AHEAD, FLUSH, Wedge, lump, makes, slab, volume,
};
use topo::{AtRestBody, BooleanError, BooleanOp, LineWedgeFault};

/// The volume of the slab.
const SLAB: f64 = 54.0;

/// `body` meets itself only where its own records say.
#[track_caller]
fn stands_on_its_records(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    let done = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol());
    let Ok(topo::BooleanResult::Body(done)) = done else {
        panic!("{op:?}: {done:?}");
    };
    let read = topo::validate_pseudomanifold(&done.body, done.contacts(), tol());
    assert_eq!(read, Ok(()), "{op:?}");
}

/// The slab less the lump of `wedges`, and the two together, the wedges written in
/// both orders, where the lump's part inside the slab is `inside`.
#[track_caller]
fn grooves(wedges: &[Wedge], inside: f64) {
    let slab = slab();
    let reversed: Vec<Wedge> = wedges.iter().rev().copied().collect();
    for wedges in [wedges, &reversed] {
        let lump = lump(wedges);
        makes(BooleanOp::Subtract, &slab, &lump, SLAB - inside);
        stands_on_its_records(BooleanOp::Subtract, &slab, &lump);
    }
}

/// **Two grooves cut side by side leave the ridge between them**, whose crest lies in
/// the slab's top over the length that they share. There the top is gone on both sides
/// of the line, and the two walls meet in one edge.
///
/// Red where the operation is not done again: the crest is held as two edges, each a
/// wall and a side of the top that is gone.
#[test]
fn two_grooves_of_two_lengths_leave_a_ridge() {
    grooves(&[(CROSS, (0.0, 1.0)), (FLUSH, (0.25, 0.75))], 0.1875);
}

/// The same where neither groove holds the other's length: each one's edge is parted
/// at an end of the other's.
#[test]
fn two_grooves_that_overlap_in_part_leave_a_ridge() {
    grooves(&[(CROSS, (0.0, 0.75)), (FLUSH, (0.25, 1.0))], 0.1875);
}

/// **A wedge added beside another that is set in the slab** joins the slab and the
/// other along the line that the two share.
#[test]
fn a_lump_of_two_lengths_joins_the_slab() {
    let wedges = [(CROSS, (0.0, 1.0)), (CROSS_AHEAD, (0.25, 0.75))];
    let (lump, slab) = (lump(&wedges), slab());
    let owed = SLAB + volume(&lump) - (0.125 + 0.5 * 0.1875);
    makes(BooleanOp::Union, &lump, &slab, owed);
    makes(BooleanOp::Union, &slab, &lump, owed);
    stands_on_its_records(BooleanOp::Union, &lump, &slab);
}

/// **An edge parted where another runs through stands beside it at one point**, both
/// straight through along one line. Which of the two comes first round the point is
/// known by the side that each one's wedge is on.
///
/// Red where the two have no order.
#[test]
fn two_lines_straight_through_one_point_are_ordered_by_their_sides() {
    let ahead = 0.125 + 0.3125 / 3.0;
    let wedges = [
        (CROSS, (0.0, 1.0)),
        (FLUSH, (0.0, 1.0)),
        (CROSS_AHEAD, (0.0, 0.5)),
    ];
    grooves(&wedges, 0.125 + 0.5 * (ahead + 0.125));
}

/// **Where both runs refuse, the first one speaks.** The slab joined with three wedges
/// stops, once its lines are parted, on a contact of the lump's that is not carried.
/// What is said is what the operation meets with its lines whole.
///
/// Red where the second refusal is handed back.
#[test]
fn an_operation_that_refuses_twice_says_its_first_refusal() {
    let wedges = [
        (CROSS, (0.0, 1.0)),
        (FLUSH, (0.0, 1.0)),
        (CROSS_AHEAD, (0.0, 0.5)),
    ];
    let done = topo::union(&lump(&wedges), &slab(), tol());
    assert!(
        matches!(
            done,
            Err(BooleanError::LineWedges {
                fault: LineWedgeFault::Overlap { .. },
                ..
            })
        ),
        "{done:?}"
    );
}
