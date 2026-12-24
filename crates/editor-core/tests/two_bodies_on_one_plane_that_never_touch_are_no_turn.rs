//! **Two bodies side by side on one plane, touching at no member**: a block
//! and a three-sided prism beside its corner, their tops and floors on one
//! carrier each, slid over a box of parameters at whose far end their
//! bounding boxes miss. The glue door reads such a pair on its carriers
//! alone, so where the boxes meet over a leaf and not at its nominal the
//! pair is unread there, and the leaf is split: nothing turned.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{desc, insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, RefusalReason, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc,
    ProfileProgram, UnitSym, VarName,
};
use geom_core::Tol;

/// The unit block and the prism over `(2.5, 0.5), (2.5, 2), (1, 2)`, slid
/// along `x` by a gap of `gap ± half`: the block's corner is 0.35 from the
/// prism's long side.
fn side_by_side(gap: f64, half: f64) -> ProfileDoc {
    let name = || VarName::from_static("gap");
    let doc = ProfileDoc::empty_derived("two-bodies-on-one-plane", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: gap,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let x = |at: f64| Formula::add(Formula::named(name(), Dimension::Length), len(at)).unwrap();
    let block = vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]];
    let (doc, p) = insert(doc, Node::Profile(desc(block)));
    let (doc, q) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr([
                [x(2.5), len(0.5)],
                [x(2.5), len(2.0)],
                [x(1.0), len(2.0)],
            ])],
            ids: Vec::new(),
            on: None,
        }),
    );
    let prism = |doc, profile: editor_core::RecipeNodeId| {
        insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
            },
        )
    };
    let (doc, block) = prism(doc, p);
    let (doc, beside) = prism(doc, q);
    let (doc, beside) = slid(doc, block, beside, [0.0; 3]);
    let (doc, _) = insert(
        doc,
        Node::Subtract {
            from: BodyRead::plain(Operand::Node(block)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(beside))]),
        },
    );
    doc
}

/// **Slid by less than the gap, the box certifies whole. Slid past it, no
/// leaf is a turn**: where the bounding boxes meet at every member of a leaf
/// and miss at the nominal, the kernel does glue the pair, so the leaf's
/// record is another than its witness's, and it is undecided at every width
/// (`work/oneround/a-face-the-other-operand-never-touches-is-moved-onto-its-plane-where-their-boxes-meet.md`,
/// whose cure certifies these too). Red where the glue door answers that such
/// a pair stands: each leaf is then refused as a turn.
#[test]
fn two_bodies_that_never_touch_are_no_turn() {
    for (half, certified, undecided) in [(5e-4, 1, 0), (5e-3, 3, 13)] {
        let doc = side_by_side(1e-3, half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let config = DriveConfig {
            max_leaves: 16,
            ..DriveConfig::default()
        };
        let stop = editor_core::Stop::default();
        let verdict =
            drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
        let budget = |r: &RefusalReason| matches!(r, RefusalReason::Budget { .. });
        let open = verdict.refused().iter().filter(|l| budget(&l.reason));
        assert_eq!(
            (verdict.receipt().certified, open.count()),
            (certified, undecided),
            "±{half}, certified and undecided: {}",
            verdict.serialize()
        );
        assert_eq!(verdict.refused().len(), undecided, "±{half}: no turn");
    }
}
