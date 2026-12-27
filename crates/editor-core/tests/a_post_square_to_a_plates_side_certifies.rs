//! **A post on a plate certifies over a box in which its side turns through
//! square to the plate's**: a corner of the post stands on the plate's side,
//! and the plate's corners there are divided by a cut that no solid holds. Cut
//! square to its side, the plate's corner is cut along the post's side at one
//! member of the box and to one side of it or the other at the rest.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{band, insert, len, len2, step};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{
    BodyRead, Dimension, Distribution, DocEdit, DrawnOn, Formula, FreeVar, LoopProgram, Node,
    Operand, ProfileDoc, ProfileProgram, ProgramStep, ProgramTarget, RecipeNodeId, UnitSym, VarId,
    VarName,
};
use geom_core::Tol;

/// The prism of outline `corners`, half a unit up from `z`.
fn prism(doc: ProfileDoc, corners: Vec<[Formula; 2]>, z: f64) -> (ProfileDoc, RecipeNodeId) {
    let up = editor_core::rotate_then_translate([0.0, 0.0, 1.0], 0.0, [0.0, 0.0, z], band());
    let moves = editor_core::test_support::moves_at(&up.unwrap());
    let bundle = editor_core::Placed::of(&doc, Vec::new(), moves).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    let mut corners = corners.into_iter();
    let mut steps = vec![ProgramStep::Start(corners.next().expect("a corner"))];
    steps.extend(corners.map(|at| ProgramStep::LineTo(ProgramTarget::Point(at))));
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::Chain(steps).into()],
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: Operand::Var(frame),
                faces: Vec::new(),
            }),
        }),
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.5),
            slide: editor_core::straight(),
        },
    )
}

/// The unit plate and the post on it, the post's far corner at `w ± half`
/// across, driven in 64 leaves at most.
fn driven(w: f64, half: f64) -> ParamBoxVerdict {
    let name = VarName::from_static("w");
    let doc = ProfileDoc::empty_derived("a_post_square_to_a_plates_side", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: w,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform {
                    lo: -half,
                    hi: half,
                }),
            }),
        },
    );
    let square = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let (doc, plate) = prism(doc, square.map(len2).into(), 0.0);
    let post = vec![
        len2([0.4, 0.0]),
        len2([0.7, 0.35]),
        len2([0.6, 0.6]),
        [Formula::named(name, Dimension::Length), len(0.5)],
    ];
    let (doc, post) = prism(doc, post, 0.5);
    let body = |node| BodyRead::plain(Operand::output(node, 0));
    let members = editor_core::Bodies::spelled([plate, post].map(body).into());
    let doc = insert(doc, Node::Union { members }).0;
    let config = DriveConfig {
        max_leaves: 64,
        ..DriveConfig::default()
    };
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    drive(
        &doc,
        &analyzed,
        &config,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the witness builds")
}

/// Each box is one leaf, whether its nominal stands off square by a hair, is
/// square, or is well clear of it.
#[test]
fn a_post_square_to_a_plates_side_certifies_in_one_leaf() {
    let eps = Tol::witness().eps();
    let mut off = Vec::new();
    for (w, half) in [
        (0.4 + 3.0 * eps, 1e-4),
        (0.4 + 3.0 * eps, 10.0 * eps),
        (0.4, 1e-4),
        (0.41, 1e-4),
    ] {
        let verdict = driven(w, half);
        let why = verdict
            .refused()
            .first()
            .map(|l| format!("{:.300}", format!("{:?}", l.reason)));
        eprintln!(
            "{w} ± {half:e}: {} certified, {:?}, {why:?}",
            verdict.certified().len(),
            verdict.accounting()
        );
        if verdict.certified().len() != 1 || why.is_some() {
            off.push((w, half, why));
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}
