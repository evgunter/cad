//! **A rod joined to a flare that starts on its rim certifies over a box on
//! the radius the two share.** The flare's arc is formed from its ends and
//! its bulge, so its ring radius less the rod's, its tube radius and its
//! centre's height are three numbers whose squares sum to zero at every
//! member, and whose exact coefficients are too long for the symbolic tier
//! to carry. The rim is a tangent edge, and its touch is shown by the rim's
//! distances from the two walls (`geom_brep`, `TouchMargin::decide`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, body_read, len, scl};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node,
    Operand, Pose2Def, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId,
    SketchAxis, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

/// A sketch turned whole about its own `y` axis.
fn turned(r: &mut Recorder, steps: Vec<ProgramStep<Formula>>) -> RecipeNodeId {
    let zero = || Formula::zero(Dimension::Length);
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Chain(steps).into()],
        ids: Vec::new(),
        on: None,
    }));
    let angle = Formula::literal(core::f64::consts::TAU, Dimension::Angle).expect("finite");
    r.insert(Node::Revolve {
        profile: profile.into(),
        axis: Pose2Def::moved(
            SketchAxis::Y,
            [zero(), zero()],
            Formula::zero(Dimension::Angle),
        )
        .into(),
        angle,
    })
}

/// A rod of radius `r = 1 ± h` and length 2, and on its end a flare of
/// tube radius 0.5 that turns 60° outward from its rim: one leaf holds the
/// whole box. `h` is 1e-6 at the default ε, and goes as its root: some
/// readings of the two bodies are second order in the box, `70h²` at most.
/// Red where the touch is asked of the enclosure of the pair's
/// separation alone, which is thirteen half-widths wide: no leaf certifies.
#[test]
fn a_rod_flared_from_its_rim_certifies_over_a_box_on_the_radius() {
    let half = (Tol::witness().eps() * 1e-3).sqrt();
    let mut r = Recorder::new();
    let radius = VarName::from_static("radius");
    r.push(DocEdit::DeclareVar {
        name: radius.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let wall = || Formula::named(radius.clone(), Dimension::Length);
    let line = |x: Formula, y: f64| ProgramStep::LineTo(ProgramTarget::Point([x, len(y)].into()));
    let turn = core::f64::consts::FRAC_PI_3;
    let (out, up) = (0.5 * (1.0 - turn.cos()), 0.5 * turn.sin());
    let flare = turned(
        &mut r,
        vec![
            ProgramStep::Start([len(0.0), len(0.0)].into()),
            line(wall(), 0.0),
            ProgramStep::ArcTo(ProgramArcData::Bulge {
                target: ProgramTarget::Point(
                    [
                        Formula::add(wall(), len(out)).expect("two lengths"),
                        len(up),
                    ]
                    .into(),
                ),
                b: scl(-(turn / 4.0).tan()),
            }),
            line(len(0.0), up),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    let rod = turned(
        &mut r,
        vec![
            ProgramStep::Start([len(0.0), len(-2.0)].into()),
            line(wall(), -2.0),
            line(wall(), 0.0),
            line(len(0.0), 0.0),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    let space = r.doc.node_space(rod).expect("the rod's space");
    let flare = BodyRead::plain(body_read(&r.doc, flare.into()));
    let flare = r.insert(Node::place(
        flare,
        Operand::Var(space),
        editor_core::stand().bundle(),
    ));
    let members = [rod, flare].map(|n| BodyRead::plain(body_read(&r.doc, n.into())));
    r.insert(Node::Union {
        members: Bodies::spelled(members.to_vec()),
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
