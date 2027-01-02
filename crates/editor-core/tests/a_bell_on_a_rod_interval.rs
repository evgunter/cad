//! **A bell on a rod's cap, joined, over a box of the rod's length**
//! (ERROR-DESIGN E6): a flare of a sixth of a turn leaves the rod's rim tangent
//! to its wall. And a half ball there, which leaves it so too.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::fixture::{ang, insert, len, len2, scl, step};
use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::drive::{DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS, DriveConfig, drive};
use editor_core::test_support::evaluate;
use editor_core::{
    BodyRead, CancelToken, Dimension, Distribution, DocEdit, DrawnOn, EvalOptions, Evaluation,
    Formula, FreeVar, LoopProgram, Node, Operand, Pose2Def, ProfileDoc, ProfileProgram,
    ProgramArcData, ProgramStep, ProgramTarget, RecipeNodeId, SketchAxis, UnitSym, VarId, VarName,
};
use geom_core::sym::with_session_rules;
use geom_core::{Interval, Sym, SymBudget, SymRules, Tol};

/// The profile `steps` draw on `frame`, turned a whole turn about its y axis.
fn turned(
    doc: ProfileDoc,
    frame: VarId,
    steps: Vec<ProgramStep<Formula>>,
) -> (ProfileDoc, RecipeNodeId) {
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
    let still = [len(0.0), len(0.0)];
    let line = Pose2Def::moved(SketchAxis::Y, still, Formula::zero(Dimension::Angle));
    insert(
        doc,
        Node::Revolve {
            profile: profile.into(),
            axis: line.into(),
            angle: ang(core::f64::consts::TAU),
        },
    )
}

/// A flare of tube radius 0.5 that leaves the rod's rim along its wall and
/// turns 60° outward, from the rim to the axis.
fn bell() -> Vec<ProgramStep<Formula>> {
    let turn = core::f64::consts::FRAC_PI_3;
    let (out, up) = (0.5 * (1.0 - turn.cos()), 0.5 * turn.sin());
    vec![
        ProgramStep::ArcTo(ProgramArcData::Bulge {
            target: ProgramTarget::Point(len2([1.0 + out, up]).into()),
            b: scl(-(turn / 4.0).tan()),
        }),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, up]).into())),
    ]
}

/// A half ball of the rod's radius, from the rim to the axis.
fn half_ball() -> Vec<ProgramStep<Formula>> {
    vec![ProgramStep::ArcTo(ProgramArcData::Bulge {
        target: ProgramTarget::Point(len2([0.0, 1.0]).into()),
        b: scl((core::f64::consts::FRAC_PI_8).tan()),
    })]
}

/// The rod of radius 1 whose far end is `y = −l`, `l` uniform within `half`
/// of 2, joined with the body on its rim that `tip` draws the outside of.
fn joined(half: f64, tip: Vec<ProgramStep<Formula>>) -> (ProfileDoc, RecipeNodeId) {
    let name = VarName::from_static("l");
    let doc = ProfileDoc::empty_derived("a_bell_on_a_rod_certifies", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: -2.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform {
                    lo: -half,
                    hi: half,
                }),
            }),
        },
    );
    let bundle = editor_core::Placed::of(&doc, Vec::new(), Vec::new()).bundle();
    let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
    let frame = doc.output(datum, 0).expect("a datum defines its frame");
    let line = |to: [Formula; 2]| ProgramStep::LineTo(ProgramTarget::Point(to.into()));
    let far = || Formula::named(name.clone(), Dimension::Length);
    let (doc, rod) = turned(
        doc,
        frame,
        vec![
            ProgramStep::Start([len(0.0), far()].into()),
            line([len(1.0), far()]),
            line(len2([1.0, 0.0])),
            line(len2([0.0, 0.0])),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    let mut steps = vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        line(len2([1.0, 0.0])),
    ];
    steps.extend(tip);
    steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    let (doc, tip) = turned(doc, frame, steps);
    let body = |node| BodyRead::plain(Operand::output(node, 0));
    let members = editor_core::Bodies::spelled([rod, tip].map(body).into());
    insert(doc, Node::Union { members })
}

/// **Over a millimetre either way the union leaves nothing open**, at `f64` and
/// over the box, so no reading of it asks for a split. The rod's wall and the
/// flare's flat face end on one rim, and the flare's edge leaves the wall there,
/// so the gap between each two is no more than the pads at every length: the box
/// cannot decide it, and what the two hold answers for them. Red where either
/// caller of the separating test leaves its reading beside that answer.
#[test]
fn a_bell_on_a_rod_leaves_nothing_open_over_a_millimetre() {
    let (doc, union) = joined(1e-3, bell());
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let over = EvalOptions {
        param_box: Some(Arc::new(ParamBox::of(&analyzed))),
        ..EvalOptions::default()
    };
    let (tol, go) = (Tol::witness(), CancelToken::new());
    let point: Evaluation<f64> = evaluate(&doc, None, &go, &EvalOptions::default(), tol);
    assert_eq!(open(&point, union), Vec::<String>::new(), "at f64");
    let budget = SymBudget {
        max_terms: DEFAULT_SYM_MAX_TERMS,
        max_degree: DEFAULT_SYM_MAX_DEGREE,
    };
    let left = with_session_rules(budget, SymRules::shipped(), || {
        let leaf: Evaluation<Sym<Interval>> = evaluate(&doc, None, &go, &over, tol);
        open(&leaf, union)
    });
    assert_eq!(left.0, Vec::<String>::new(), "over the box");
}

/// **A leaf certifies the whole box**, a millimetre either way and a thousand ε
/// either way: nothing is left open, and both lanes decide alike. Red where a
/// reading of the union is left open, which splits the leaf, and where a verdict
/// turns between the two lanes, which refuses it.
#[test]
fn a_bell_on_a_rod_certifies_in_one_leaf() {
    for half in [1e-3, 1e3 * Tol::witness().eps()] {
        certifies_in_one_leaf(half, bell());
    }
}

/// **So does a rod with a half ball on its end**, whose wall and ball are
/// tangent along the rim. Red as the bell is, and where a ray that checks the
/// result leaves a reading open.
#[test]
fn a_half_ball_on_a_rod_certifies_in_one_leaf() {
    certifies_in_one_leaf(1e-3, half_ball());
}

/// That one leaf certifies all of [`joined`]'s box.
fn certifies_in_one_leaf(half: f64, tip: Vec<ProgramStep<Formula>>) {
    let (doc, _) = joined(half, tip);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves: 1,
        parallel: false,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    let verdict =
        drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds");
    let refused = verdict.refused().first();
    assert!(refused.is_none(), "{half:e}: {refused:?}");
    assert_eq!(verdict.certified().len(), 1, "{half:e}: one leaf");
}

/// What the union at `node` left open, by name.
fn open<T: geom_core::Decide + topo::AtRestPolicy>(
    at: &Evaluation<T>,
    node: RecipeNodeId,
) -> Vec<String> {
    let built = at.value(node).expect("the union builds");
    let names = built.escalations.iter().map(|e| e.predicate().to_string());
    names.collect()
}
