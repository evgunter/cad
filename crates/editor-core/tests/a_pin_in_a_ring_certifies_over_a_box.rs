//! **A pin in the middle of a ring certifies over a box.** The two are
//! assembled, and a union takes the assembly with a block that turns beside
//! them.
//!
//! The assembly's gate reads the pin's wall against the bore's. The two seams
//! of each stand opposite each other and are equally far from the other's
//! axis, so the direction aimed across the pair is picked over a tie
//! (`topo`'s `census::depth_gap::toward`). Where a box makes no pick there,
//! it reads the pair along fewer directions than its witness did, and its
//! record parts from the witness's however narrow the box is.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, Recorder, len, square};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, Dimension, DocEdit, Formula, FreeVar, LoopEntry, LoopProgram, Node, ProfileProgram,
    RecipeNodeId, TargetAxis, UnitSym, VarName,
};
use geom_core::Tol;

fn extruded(r: &mut Recorder, loops: Vec<LoopEntry<Formula>>) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(0.01),
        slide: editor_core::straight(),
    })
}

fn circle(radius: f64) -> LoopProgram<Formula> {
    let zero = Formula::zero(Dimension::Length);
    LoopProgram::Circle {
        centre: [zero.clone(), zero].into(),
        radius: len(radius),
    }
}

/// A pin of radius 5 mm on the axis of a ring's bore of radius 6 mm, standing
/// 2 mm out of it, under a union with a block that turns by an angle uniform
/// over ±0.01 rad: one leaf holds the whole box. Red where the aim over the
/// tie is the hull of the two offsets: no leaf certifies.
#[test]
fn a_pin_in_a_ring_under_a_union_certifies_over_a_box() {
    let mut r = Recorder::new();
    let theta = VarName::from_static("theta");
    r.push(DocEdit::DeclareVar {
        name: theta.clone(),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Angle,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Angle),
            distribution: Some(editor_core::Distribution::Uniform {
                lo: -0.01,
                hi: 0.01,
            }),
        }),
    });
    let ring = extruded(&mut r, vec![circle(0.008).into(), circle(0.006).into()]);
    let pin = extruded(&mut r, vec![circle(0.005).into()]);
    let up = editor_core::Frame::translation([0.0, 0.0, 0.002]);
    let pin = r.against(ring, pin, &up);
    let both = r.insert(Node::Assemble {
        members: Bodies::spelled(vec![ring.into(), pin.into()]),
    });
    let corners = LoopProgram::polygon(square(0.0, 0.0, 0.005)).expect("finite corners");
    let block = extruded(&mut r, vec![corners.into()]);
    let turn = (TargetAxis::Z, Formula::named(theta, Dimension::Angle));
    let block = r.in_world_by(block, fixture::turned_to([0.05, 0.0, 0.0], &[turn]));
    let both = r.in_world_by(both, fixture::turned_to([0.0, 0.0, 0.0], &[]));
    r.insert(Node::Union {
        members: Bodies::spelled(vec![both.into(), block.into()]),
    });

    let analyzed = analyzed_box(&r.doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves: 4,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    let verdict =
        drive(&r.doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
    let receipt = verdict.receipt();
    let refused = verdict.refused().first().map(|l| &l.reason);
    assert_eq!(
        (receipt.certified, receipt.refused),
        (1, 0),
        "{receipt:?} {refused:?}"
    );
}
