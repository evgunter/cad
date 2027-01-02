//! **A pipe joined to its elbow certifies over a box on the radius the two
//! share.** The pipe is a disc extruded by 2, and the elbow the same disc turned a
//! quarter about an axis 3 away. The elbow's outer edge crosses the pipe's wall,
//! carried on past the pipe's end, 3.46 along it. That is off both bodies, and
//! where on the edge it falls moves with the radius: a member places it, and a
//! box holds it in a window. The record says only that the pipe does not hold it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, ang, body_read, len, len2};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, VerdictVector, drive};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, BodyRead, CancelToken, Dimension, Distribution, DocEdit, EvalOptions, Formula, FreeVar,
    LoopProgram, Node, Operand, Pose2Def, ProfileDoc, ProfileProgram, SketchAxis, UnitSym, VarDecl,
    VarName,
};
use geom_core::Tol;

/// The union at `radius`, over the box `± half` of it.
fn joined(radius: f64, half: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let name = VarName::from_static("radius");
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: radius,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let mut disc = || {
        let circle = LoopProgram::Circle {
            centre: len2([0.0, 0.0]).into(),
            radius: Formula::named(name.clone(), Dimension::Length),
        };
        r.insert(Node::Profile(ProfileProgram {
            loops: vec![circle.into()],
            ids: Vec::new(),
            on: None,
        }))
    };
    let (straight, turned) = (disc(), disc());
    let pipe = r.insert(Node::Extrude {
        profile: straight.into(),
        distance: len(-2.0),
        slide: editor_core::straight(),
    });
    let elbow = r.insert(Node::Revolve {
        profile: turned.into(),
        axis: Pose2Def::moved(
            SketchAxis::Y,
            [len(3.0), len(0.0)],
            Formula::zero(Dimension::Angle),
        )
        .into(),
        angle: ang(core::f64::consts::FRAC_PI_2),
    });
    let space = r.doc.node_space(pipe).expect("the pipe's space");
    let elbow = BodyRead::plain(body_read(&r.doc, elbow.into()));
    let elbow = r.insert(Node::place(
        elbow,
        Operand::Var(space),
        editor_core::stand().bundle(),
    ));
    let members = [pipe, elbow].map(|n| BodyRead::plain(body_read(&r.doc, n.into())));
    r.insert(Node::Union {
        members: Bodies::spelled(members.to_vec()),
    });
    r.doc
}

/// One leaf holds the whole box, ±1e-6 at the default ε, and members beside the
/// nominal and at the box's ends leave the nominal's record. The box goes as ε's
/// root: past it, readings of second order in it are left open. Red where the
/// far crossing's bracket is put to rest, and where the record says how that
/// crossing was read.
#[test]
fn a_pipe_joined_to_its_elbow_certifies_over_a_box_on_the_radius() {
    let half = (Tol::witness().eps() * 1e-3).sqrt();
    let doc = joined(1.0, half);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves: 4,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    let verdict =
        drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
    let receipt = verdict.receipt();
    let refused = verdict.refused().first().map(|l| &l.reason);
    assert_eq!(
        (receipt.certified, receipt.refused),
        (1, 0),
        "{receipt:?} {refused:?}"
    );
    let record = |radius: f64| {
        let doc = joined(radius, half);
        let ev = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        VerdictVector::of(&ev)
    };
    let nominal = record(1.0);
    for by in [1e-2 * half, half] {
        for radius in [1.0 - by, 1.0 + by] {
            let differ = nominal.differing(&record(radius));
            assert!(differ.is_empty(), "radius {radius}: {differ:?}");
        }
    }
}
