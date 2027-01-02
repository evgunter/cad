//! **A barrel on a shaft whose end stands in a block's top certifies over a box
//! on its height**, one leaf of ±10 µm: the block cut by it, it cut by the block,
//! and the two joined.
//!
//! The barrel is a spindle sheet, its arc short of the axis. The sheet runs on
//! past the arc to an apex at either end, off the face, and whether the face
//! holds each is read by the walk of its loops through the sheet's chart
//! (`geom_brep::chart_singularity::holds`). A leaf where it does not read is refused
//! (`ValidationError::SheetApexReached`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, Coord, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopEntry,
    LoopProgram, Node, Operand, Placed, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep,
    ProgramTarget, Stop, TargetAxis, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

use crate::corpus::{PlacePart, placed_in, revolved};
use crate::fixture::{Recorder, len, len2, scl};

/// What is done with the block and the turned part.
#[derive(Clone, Copy, Debug)]
enum Op {
    CutBlock,
    CutPart,
    Union,
}

/// The block `[0, 2]² × [0, 1]`, and an upright shaft of radius 0.2 whose foot
/// stands in it at height `p`, 0.7 and within `within` of it. The barrel is at
/// the shaft's top, clear of the block.
fn shafted(op: Op, within: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let height = VarName::from_static("p");
    r.push(DocEdit::DeclareVar {
        name: height.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.7,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -within,
                hi: within,
            }),
        }),
    });
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopEntry::Drawn(
            LoopProgram::polygon([(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]).unwrap(),
        )],
        ids: Vec::new(),
        on: None,
    }));
    let block: Operand = r
        .insert(Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        })
        .into();
    let line = |at| ProgramStep::LineTo(ProgramTarget::Point(len2(at).into()));
    let part = revolved(
        &mut r,
        vec![
            ProgramStep::Start(len2([0.0, 0.0]).into()),
            line([0.2, 0.0]),
            line([0.2, 1.0]),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(len2([0.3, 1.6]).into()),
                b: scl(0.1),
            }),
            line([0.0, 1.6]),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    )
    .body();
    let still = || Formula::zero(Dimension::Angle);
    let at = Placed {
        mates: Vec::new(),
        values: [
            (Coord::slide(TargetAxis::X), len(1.0)),
            (Coord::slide(TargetAxis::Y), len(0.9)),
            (
                Coord::slide(TargetAxis::Z),
                Formula::named(height, Dimension::Length),
            ),
            (
                Coord::Spin(Some(TargetAxis::X)),
                Formula::turn_over(4).unwrap(),
            ),
            (Coord::Spin(Some(TargetAxis::Y)), still()),
            (Coord::Spin(Some(TargetAxis::Z)), still()),
        ]
        .into_iter()
        .collect(),
    };
    let part = placed_in(&mut r, &block, part, at);
    let whole = match op {
        Op::CutBlock => r.insert(Node::Subtract {
            from: BodyRead::plain(block),
            tool: part.into(),
        }),
        Op::CutPart => r.insert(Node::Subtract {
            from: BodyRead::plain(part),
            tool: block.into(),
        }),
        Op::Union => r.insert(Node::Union {
            members: Bodies::spelled(vec![BodyRead::plain(block), part.into()]),
        }),
    };
    r.place_part(whole);
    r.doc
}

#[test]
fn a_barrel_on_a_shaft_in_a_block_certifies_over_its_height() {
    for op in [Op::CutBlock, Op::CutPart, Op::Union] {
        let doc = shafted(op, 1e-5);
        let config = DriveConfig {
            max_leaves: 1,
            max_depth: 0,
            ..DriveConfig::default()
        };
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let driven = drive(&doc, &analyzed, &config, &Stop::default(), Tol::witness())
            .expect("the document drives");
        let (receipt, why) = (driven.receipt(), driven.refused().first());
        assert_eq!(receipt.certified, 1, "{op:?}: {receipt:?} {why:?}");
    }
}
