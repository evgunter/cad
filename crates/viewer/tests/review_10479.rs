//! Review of PR 10479: a document over its member budget, worked on
//! through the session. The copy `held` stands before the row that runs
//! out, so the run settles it and a trial of it has all that it reads.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{DocEdit, RecipeNodeId, TargetAxis};
use pncad::geom_core::Tol;
use viewer::session::{DocSession, Outstanding, SessionOp};

struct Over {
    session: DocSession,
    held: RecipeNodeId,
    row: RecipeNodeId,
}

/// A plate, two copies of it in the world, and a row of three; landed, and
/// then the row's count set past the budget where `over`.
fn scene(over: bool) -> Over {
    let tol = Tol::witness();
    let (doc, _, plate) = common::parametric_plate(tol);
    let (doc, held) = common::placed_at(&doc, plate, [0.2, 0.0, 0.0], tol);
    // The product reads the second copy alone, so nothing reads `held`.
    let (doc, other) = common::placed_at(&doc, plate, [0.4, 0.0, 0.0], tol);
    let doc = doc
        .apply(
            &DocEdit::SetProduct {
                product: Some(other.into()),
            },
            tol,
        )
        .expect("the product reads a copy")
        .doc;
    let (doc, row) = common::row_of_copies(&doc, plate, 3, (TargetAxis::Y, 0.05), tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    assert_eq!(session.outstanding(), Outstanding::Current);
    if over {
        let op = common::recount_op(&session, row, i64::from(u32::MAX));
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
        assert!(matches!(session.outstanding(), Outstanding::Exhausted(_)));
        assert!(session.evaluation().is_some(), "the last picture stays");
    }
    Over { session, held, row }
}

/// A copy that stands before the family that runs out is given its own
/// space, as it is in a document inside its budget. Red if a trial is
/// refused for a node that it does not read.
#[test]
fn a_copy_before_the_row_that_runs_out_can_still_be_moved() {
    for over in [false, true] {
        let mut s = scene(over);
        let op = common::asm::unpin_op(s.session.committed_doc(), s.held);
        let outcome = s.session.perform(op);
        assert!(
            outcome.refusal.is_none(),
            "over budget {over}: {}",
            outcome.refusal.expect("refused")
        );
    }
}

/// The recourse that the window names is open: the count is lowered, the
/// row is deleted, and the count's edit is undone.
#[test]
fn a_document_over_its_budget_can_be_brought_back() {
    for way in 0..3 {
        let mut s = scene(true);
        let op = match way {
            0 => common::recount_op(&s.session, s.row, 2),
            1 => SessionOp::DeleteNode { node: s.row },
            _ => SessionOp::Undo,
        };
        let outcome = s.session.perform(op);
        assert!(
            outcome.refusal.is_none(),
            "way {way}: {:?}",
            outcome.refusal
        );
        s.session.pump();
        assert_eq!(s.session.outstanding(), Outstanding::Current, "way {way}");
    }
}
