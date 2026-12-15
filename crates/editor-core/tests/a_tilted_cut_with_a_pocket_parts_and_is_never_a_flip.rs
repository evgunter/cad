//! **The tilted cut with a pocket parts, and is never a flip**: a unit
//! block less a slid prism under a tilted wall, then less a pocket from
//! below up to a roof, driven over the wall's lift through the public
//! door. With the nominal at lift -0.1 and a half-width of 0.2 at a
//! 64-leaf budget, the leaves whose records differ from the witness's
//! turn no decision: each is refused `Parted`, none is a `FlipCrossing`,
//! the box is not contained, and a parted leaf costs its one replay (the
//! receipt: 64 leaves, 63 splits).
//!
//! What parts, read at the parted steps: at both subtracts, the
//! Boolean's face-pair query for glue (`bool_glue_pairs`) hands on other
//! candidates over a leaf's box than at the witness's point; at the
//! first, the point-in-solid ray decides an extra advance
//! (`bool_point_in_solid_advance`) where the witness's ray decides an
//! edge. Both are readers that try readings in turn outside the reader
//! door (`work/boxfinish/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`,
//! a known cause on `a-parted-leaf-panics-once-its-known-causes-are-closed`).
//! When they record their answers alone these leaves should certify, and
//! this row goes red: the lane that lands that re-cuts it to say so.
//!
//! On the merge base the same 32 leaves were `flip_crossing unnamed`,
//! with the same receipt, and the verdict said `containment true`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, RefusalReason, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

/// The cut, and the pocket under it where `roof` is given.
fn pruning_doc(lift: f64, half: f64, roof: Option<f64>) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("boxfinish-m20-pruning", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("lift"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: lift,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let lift = || Formula::named(VarName::from_static("lift"), Dimension::Length);
    let (doc, p) = insert(
        doc,
        Node::Profile(crate::fixture::desc(vec![vec![
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
        ]])),
    );
    let (doc, stock) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
        },
    );
    let (doc, q) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr([
                [len(-1.0), lift()],
                [len(2.0), len(0.9)],
                [len(2.0), len(3.0)],
                [len(-1.0), len(3.0)],
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, tool) = insert(
        doc,
        Node::Extrude {
            profile: q.into(),
            distance: len(3.0),
        },
    );
    let (doc, placed) = slid(doc, stock, tool, [0.0, 0.0, -1.0]);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(stock)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(placed))]),
        },
    );
    let Some(roof) = roof else {
        return doc;
    };
    let (doc, r) = insert(
        doc,
        Node::Profile(crate::fixture::desc(vec![vec![
            (0.4, -1.0),
            (0.6, -1.0),
            (0.6, roof),
            (0.4, roof),
        ]])),
    );
    let (doc, pocket) = insert(
        doc,
        Node::Extrude {
            profile: r.into(),
            distance: len(3.0),
        },
    );
    let (doc, pocket_at) = slid(doc, cut, pocket, [0.0, 0.0, -1.0]);
    let (doc, _) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(cut)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(pocket_at))]),
        },
    );
    doc
}

/// The drive's leaves, by what they are called.
#[test]
fn the_leaves_that_differ_are_parted_and_none_is_a_flip() {
    let doc = pruning_doc(-0.1, 0.2, Some(0.2));
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let verdict = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: 64,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the witness builds");
    let receipt = verdict.receipt();
    assert_eq!(
        (receipt.certified, receipt.refused, receipt.splits),
        (16, 48, 63),
        "a parted leaf costs one replay and no split"
    );
    let count = |pick: fn(&RefusalReason) -> bool| {
        verdict.refused().iter().filter(|l| pick(&l.reason)).count()
    };
    assert_eq!(
        count(|r| matches!(r, RefusalReason::FlipCrossing { .. })),
        0,
        "no leaf of this drive answers a decision the other way: {}",
        verdict.serialize()
    );
    assert_eq!(
        (
            verdict.certified().len(),
            count(|r| matches!(r, RefusalReason::Parted { .. })),
            count(|r| matches!(r, RefusalReason::Budget(_))),
        ),
        (16, 32, 16),
        "certified, parted and budget leaves: {}",
        verdict.serialize()
    );
    assert!(
        verdict.serialize().contains("containment false"),
        "a parted leaf on the boundary is no proof of containment"
    );
}
