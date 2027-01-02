//! **The tilted cut with a pocket parts nowhere, and is never a flip**: a
//! unit block less a slid prism under a tilted wall, then less a pocket
//! from below up to a roof, driven over the wall's lift through the public
//! door, the nominal at lift -0.1 with a half-width of 0.2 and a budget of
//! 16 leaves.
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
            slide: editor_core::straight(),
        },
    );
    let (doc, q) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon_expr([
                    [len(-1.0), lift()],
                    [len(2.0), len(0.9)],
                    [len(2.0), len(3.0)],
                    [len(-1.0), len(3.0)],
                ])
                .into(),
            ],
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

/// **No leaf parts and none turns**: with the read door open 14 of the 16
/// leaves certify, and the budget takes the two about lift -0.15, where the
/// wall's end crosses the roof's plane and a reading is undecided at every
/// width. Red where a search keeps what it read of a clear pair: 14 leaves
/// are then refused. (With the door shut no leaf this wide certifies.)
#[test]
fn no_leaf_of_the_cut_with_a_pocket_parts() {
    let doc = pruning_doc(-0.1, 0.2, Some(0.2));
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let mut config = DriveConfig {
        max_leaves: 16,
        ..DriveConfig::default()
    };
    config.symbolic.rules.read_door = true;
    let stop = editor_core::Stop::default();
    let verdict =
        drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
    let budget = |r: &RefusalReason| matches!(r, RefusalReason::Budget { .. });
    let taken = verdict.refused().iter().filter(|l| budget(&l.reason));
    assert_eq!(
        (verdict.receipt().certified, taken.count()),
        (14, 2),
        "certified, and undecided at the budget: {}",
        verdict.serialize()
    );
    assert_eq!(verdict.refused().len(), 2, "no other refusal");
}
