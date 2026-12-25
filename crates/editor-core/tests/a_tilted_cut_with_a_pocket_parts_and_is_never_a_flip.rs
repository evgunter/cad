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
//! candidates over a leaf's box than at the witness's point. It is a
//! reader that tries readings in turn outside the reader door
//! (`work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`,
//! a known cause on `a-parted-leaf-panics-once-its-known-causes-are-closed`).
//! When it records its answer alone these leaves should certify, and
//! this row goes red: the lane that lands that re-cuts it to say so. The
//! two leaves that parted on a point-in-solid ray's steps certify, a
//! point's rays leaving its side alone (`topo::ray_walk::walk`).
//!
//! Beside them stand leaves that ask whether the pocket's corner
//! (0.4, 0.2, -1) lies in the block, by a ray along x at z = -1, a metre
//! below it. The ray meets no face's box at any member of the leaf, so it
//! reads no edge of the block and leaves nothing undecided. Where it read
//! every edge, how far it passes the one at x = 0, behind its start, was
//! undecided over the leaf, and the leaf split until the budget.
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
            slide: editor_core::straight(),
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
            slide: editor_core::straight(),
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
            slide: editor_core::straight(),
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

/// The drive's leaves, by what they are called. With the read door
/// shut, 24 leaves certify, 32 part and 8 are refused for the budget,
/// at every ε row: since check 7 decides a subtract's volume over a box,
/// a leaf the budget took may read on into the glue query and part there
/// (they go back when
/// `work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`
/// closes). With it open (the shipped drive) the door decides
/// margins the interval reading left undecided, so more leaves read on
/// into both subtracts' glue query: some certify, about as many part there
/// as with it shut, and a depth or leaf budget or a terminal sliver takes
/// the rest. In both no leaf is a flip and the box is not
/// contained. Red, through the door-shut pins, with the read door shut
/// in the shipped drive.
#[test]
fn the_leaves_that_differ_are_parted_and_none_is_a_flip() {
    let eps = Tol::witness().eps().to_bits();
    // Certified, parted and refused leaves with the read door open.
    let open = if eps == 1e-6f64.to_bits() {
        (6, 30, 58)
    } else if eps == test_utils::least_eps().to_bits() {
        (21, 23, 25)
    } else {
        (15, 30, 32)
    };
    for door in [false, true] {
        let doc = pruning_doc(-0.1, 0.2, Some(0.2));
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let mut config = DriveConfig {
            max_leaves: 64,
            ..DriveConfig::default()
        };
        config.symbolic.rules.read_door = door;
        let verdict = drive(
            &doc,
            &analyzed,
            &config,
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the witness builds");
        let receipt = verdict.receipt();
        let count = |pick: fn(&RefusalReason) -> bool| {
            verdict.refused().iter().filter(|l| pick(&l.reason)).count()
        };
        assert_eq!(
            count(|r| matches!(r, RefusalReason::FlipCrossing { .. })),
            0,
            "door {door}: no leaf of this drive answers a decision the other way: {}",
            verdict.serialize()
        );
        assert_eq!(
            receipt.splits + 1,
            receipt.certified + receipt.refused,
            "door {door}: a parted leaf costs one replay and no split"
        );
        let parted = count(|r| matches!(r, RefusalReason::Parted { .. }));
        if door {
            assert_eq!(
                (receipt.certified, parted, receipt.refused),
                open,
                "door open: certified, parted and refused leaves: {}",
                verdict.serialize()
            );
        } else {
            assert_eq!(
                (receipt.certified, receipt.refused, receipt.splits),
                (24, 40, 63),
                "door shut: the leaves and their splits"
            );
            assert_eq!(
                (
                    verdict.certified().len(),
                    parted,
                    count(|r| matches!(r, RefusalReason::Budget { .. })),
                ),
                (24, 32, 8),
                "door shut: certified, parted and budget leaves: {}",
                verdict.serialize()
            );
        }
        assert!(
            verdict.serialize().contains("containment false"),
            "door {door}: a parted leaf on the boundary is no proof of containment"
        );
    }
}
