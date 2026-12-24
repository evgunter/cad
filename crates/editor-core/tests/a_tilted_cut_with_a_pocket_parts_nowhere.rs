//! **The tilted cut with a pocket parts nowhere, and is never a flip**: a
//! unit block less a slid prism under a tilted wall, then less a pocket
//! from below up to a roof, driven over the wall's lift through the public
//! door, the nominal at lift -0.1 with a half-width of 0.2 and a budget of
//! 64 leaves.
//!
//! Which face pairs the two subtracts' box queries hand on changes with
//! the lift, though the slanted face and the roof stand 0.13 apart
//! throughout. Each such pair is decided clear and leaves nothing on the
//! record (`geom_core::k_stats::read_candidate`), so a leaf holds the
//! witness's record whichever pairs its boxes hand on.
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

/// **No leaf parts and none turns.** With the read door shut 49 of the 64
/// leaves certify and the budget takes 15; what the budget takes is
/// undecided at a later reading of the pocket's subtract. Red where a
/// search keeps what it decided of a clear pair: the leaves are then
/// refused `Parted`, 33 of them with the door shut.
#[test]
fn no_leaf_of_the_cut_with_a_pocket_parts() {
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
        println!("POCKET door {door}: {receipt:?}");
        for l in verdict.refused() {
            println!(
                "POCKET door {door}: {:?} {:.200}",
                l.box_
                    .varying()
                    .map(|(_, lo, hi)| (lo, hi))
                    .collect::<Vec<_>>(),
                format!("{:?}", l.reason)
            );
        }
        let count = |pick: fn(&RefusalReason) -> bool| {
            verdict.refused().iter().filter(|l| pick(&l.reason)).count()
        };
        assert_eq!(
            (
                count(|r| matches!(r, RefusalReason::FlipCrossing { .. })),
                count(|r| matches!(r, RefusalReason::Parted { .. })),
            ),
            (0, 0),
            "door {door}: leaves refused by a turn, and by a parting: {}",
            verdict.serialize()
        );
        if !door {
            assert_eq!(
                (receipt.certified, receipt.refused),
                (49, 15),
                "door shut: certified and refused"
            );
        }
    }
}
