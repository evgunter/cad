//! **A rod cut by a slanted plane and united again leaves nothing
//! undecided** (ERROR-DESIGN E6; `geom_brep::EdgePairPose::StandsApart`).
//! Each half's seam ruling starts on the cut's rim at the angle of the cut
//! to the axis, 18° here, and the union reads it against that rim on the
//! cylinder the halves share. The two meet at an end of where they can,
//! which puts the router's parallel margin in the band's gap, though the
//! crossing is plain. A driver refuses a leaf whose node holds an
//! escalation, and no smaller box moves this one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::corpus::Recorder;
use crate::fixture::{ang, len};
use editor_core::pose::{PoseDef, PoseRole, RoleRead};
use editor_core::test_support::evaluate;
use editor_core::{Bodies, CancelToken, EvalOptions, LoopProgram, Node, Operand, ProfileProgram};
use geom_core::Tol;

/// Red where the parallel margin's own reading is on the log: 24
/// escalations on the union.
#[test]
fn a_rod_cut_on_a_slant_and_reunited_leaves_nothing_undecided() {
    let mut r = Recorder::new();
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::circle(0.0, 0.0, 0.5).unwrap().into()],
        ids: Vec::new(),
        on: None,
    }));
    let rod = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(5.0),
        slide: editor_core::straight(),
    });
    let own = editor_core::test_support::frame_on(
        &r.doc,
        &Operand::from(rod),
        &geom_core::RigidMotion::identity(),
        Tol::witness(),
    );
    let pose = |def| Operand::Pose(Box::new(def));
    let slid = pose(PoseDef::Slide {
        pose: RoleRead::plain(own.clone()),
        along: RoleRead::through(own, PoseRole::Z),
        by: len(2.5),
    });
    let slanted = pose(PoseDef::Spin {
        pose: RoleRead::plain(slid.clone()),
        about: RoleRead::through(slid, PoseRole::Y),
        by: ang(1.25),
    });
    let split = r.insert(Node::Split {
        target: rod.into(),
        tool: RoleRead::through(slanted, PoseRole::Xy),
    });
    let halves = [0, 1].map(|i| Operand::output(split, i).into());
    let union = r.insert(Node::Union {
        members: Bodies::spelled(halves.to_vec()),
    });
    let ev = evaluate::<f64>(
        &r.doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    let built = ev
        .usable(union)
        .unwrap_or_else(|why| panic!("{why}: {:?}", ev.node_error(union)));
    let apart = geom_brep::EdgePairPose::StandsApart.erased();
    assert!(
        built.verdicts.iter().any(|v| v.predicate == apart),
        "the union reads a line against its partner"
    );
    assert!(
        built.escalations.is_empty(),
        "{} left open, first {:?}",
        built.escalations.len(),
        built.escalations.first()
    );
}
