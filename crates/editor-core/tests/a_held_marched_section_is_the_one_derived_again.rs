//! **A marched section held over a box is the one derived again**
//! (`geom_core::k_stats::replay_or_derive`'s check): two rods crossing at
//! right angles at their middles, one from the other, the thinner one's
//! radius boxed. Their walls' section is marched, and its witness points are
//! no expressions in the radius, so each derivation mints its own names for
//! them.
//!
//! The rods are not certified over this box. The row asks only that a test
//! build's Boolean runs to its end. Red, by the check's panic, where a held
//! section is compared with one that names its points otherwise.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::corpus::Recorder;
use crate::fixture::{ang, len};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::{
    Bodies, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileProgram,
    UnitSym, VarName,
};
use geom_core::Tol;

#[test]
fn two_crossing_rods_are_cut_over_a_box_with_the_check_on() {
    let mut r = Recorder::new();
    let name = || VarName::from_static("p");
    r.doc = crate::fixture::step(
        r.doc.clone(),
        DocEdit::DeclareVar {
            name: name(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.3,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(1e-3)),
            }),
        },
    )
    .0;
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::circle(0.0, 0.0, 0.5).unwrap().into()],
        ids: Vec::new(),
        on: None,
    }));
    let rod = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(3.0),
        slide: editor_core::straight(),
    });
    let own = editor_core::test_support::frame_on(
        &r.doc,
        &Operand::from(rod),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let pose = |def| Operand::Pose(Box::new(def));
    let slide = |on: Operand, by| {
        pose(PoseDef::Slide {
            pose: RoleRead::plain(on.clone()),
            along: RoleRead::through(on, PoseRole::Z),
            by: len(by),
        })
    };
    let up = slide(own, 1.5);
    let turned = pose(PoseDef::Spin {
        pose: RoleRead::plain(up.clone()),
        about: RoleRead::through(up, PoseRole::Y),
        by: ang(core::f64::consts::FRAC_PI_2),
    });
    let back = slide(turned, -1.5);
    let mut across = LoopProgram::circle(0.0, 0.0, 0.3).unwrap();
    if let LoopProgram::Circle { radius, .. } = &mut across {
        *radius = Formula::named(name(), Dimension::Length);
    }
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![across.into()],
        ids: Vec::new(),
        on: Some(editor_core::DrawnOn {
            frame: back,
            faces: Vec::new(),
        }),
    }));
    let other = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(3.0),
        slide: editor_core::straight(),
    });
    r.insert(Node::Subtract {
        from: rod.into(),
        tool: Bodies::spelled(vec![other.into()]),
    });
    let v = drive(
        &r.doc,
        &analyzed_box(&r.doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves: 1,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .unwrap();
    assert_eq!(
        v.certified().len() + v.refused().len(),
        1,
        "the drive takes its one leaf to an answer"
    );
}
