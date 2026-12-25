//! **A stack of round parts under a union certifies over a box.** Two
//! equal discs stand one on the other on one axis, assembled, and a union
//! takes the assembly with a block standing clear, which slides or turns.
//!
//! The assembly's gate reads each wall of one disc against the walls of
//! the other. A wall's two seams are equally far from the other wall's
//! axis, so the direction that the axis aims across the pair is picked
//! over a tie (`topo`'s `census::depth_gap::toward`). Where a box makes no
//! pick, it reads the pair along fewer directions than its witness, its
//! record parts from the witness's with nothing undecided, and every leaf
//! is refused however narrow.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len, square};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram,
    RecipeNodeId, TargetAxis, UnitSym, VarName,
};
use geom_core::Tol;

fn extruded(r: &mut Recorder, outline: LoopProgram<Formula>, height: f64) -> RecipeNodeId {
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![outline],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(height),
        slide: editor_core::straight(),
    })
}

/// The stack of two discs, `off` between their axes, under a union with a
/// block that turns about `z` by an angle uniform over `±half`.
fn stacked(off: f64, half: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("theta"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Angle,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Angle),
            distribution: Some(editor_core::Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let disc = |r: &mut Recorder| {
        let circle = LoopProgram::Circle {
            centre: [
                Formula::zero(Dimension::Length),
                Formula::zero(Dimension::Length),
            ],
            radius: len(0.005),
        };
        extruded(r, circle, 0.01)
    };
    let (a, b) = (disc(&mut r), disc(&mut r));
    let b = r.against(a, b, &editor_core::Frame::translation([off, 0.0, 0.01]));
    let stack = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![a.into(), b.into()]),
    });
    let corners = LoopProgram::polygon(square(0.0, 0.0, 0.005)).expect("finite corners");
    let block = extruded(&mut r, corners, 0.01);
    let block = r.in_world_by(
        block,
        fixture::turned_to(
            [0.05, 0.0, 0.0],
            &[(
                TargetAxis::Z,
                Formula::named(VarName::from_static("theta"), Dimension::Angle),
            )],
        ),
    );
    let stack = r.in_world_by(stack, fixture::turned_to([0.0, 0.0, 0.0], &[]));
    r.insert(Node::Union {
        members: Bodies::spelled(vec![stack.into(), block.into()]),
    });
    r.doc
}

#[test]
fn a_stack_of_discs_under_a_union_certifies_over_a_box() {
    for (off, half) in [(0.0, 0.01), (0.0, 1e-4), (0.001, 0.01)] {
        let doc = stacked(off, half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let config = DriveConfig {
            max_leaves: 16,
            ..DriveConfig::default()
        };
        let stop = editor_core::Stop::default();
        let verdict =
            drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
        let receipt = verdict.receipt();
        let refused = verdict.refused().first().map(|l| &l.reason);
        println!(
            "AIM off {off} ±{half}: {receipt:?} {:?} {refused:?}",
            verdict.accounting()
        );
        assert_eq!(
            (receipt.certified, receipt.refused),
            (1, 0),
            "axes {off} apart, ±{half} rad: {receipt:?} {refused:?}"
        );
    }
}
