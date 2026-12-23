//! **A node that ran out of allowed work, from the document door**
//! (DESIGN `[failure]`): the refusal says so typed, a run at a larger
//! work factor asks the node again whatever refusal is stored, and what
//! that run then builds is certified at rest with no factor.
//!
//! The document is a loft of a square to the same square turned by 0.3,
//! shelled. Its walls are bilinear saddles, whose offset has no exact
//! form, so each is fitted; the fit reaches 1.39345e-10 m on its last
//! grid within the sample cap at an offset of 0.05 m on a loft 2 m wide
//! (`sweep`'s `SADDLE_WALL_CAP_REACH`), and the bound scales with the
//! model. So the loft is drawn at the size that puts that reach at 1.39 ε,
//! whatever ε the run is at: refused at a factor of 1, and fitted at 2,
//! the bound falling as the square of the samples.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, desc, len, own_failure};
use editor_core::{
    Axis3, CancelToken, EvalOptions, Evaluation, Formula, LoftSection, Node, NodeErrorKind,
    ProfileDoc, RecipeNodeId, RecordMispairing, StationMove, evaluate, evaluate_recorded,
};
use geom_core::{Dual64, Tol, WorkAllowance};

fn times(factor: u32) -> EvalOptions {
    EvalOptions {
        allowance: WorkAllowance::times(core::num::NonZeroU32::new(factor).unwrap()),
        ..EvalOptions::default()
    }
}

/// The document and its shell node.
fn shelled_loft() -> (ProfileDoc, RecipeNodeId) {
    let scale = 1e10 * Tol::witness().eps();
    let (sin, cos) = 0.3_f64.sin_cos();
    let square = |turned: bool| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| {
                if turned {
                    (cos * x - sin * y, sin * x + cos * y)
                } else {
                    (x, y)
                }
            })
            .map(|(x, y)| (x * scale, y * scale))
            .to_vec()
    };
    let mut r = Recorder::new();
    let [first, second] =
        [false, true].map(|turned| r.insert(Node::Profile(desc(vec![square(turned)]))));
    let loft = r.insert(Node::Loft {
        first: first.into(),
        then: vec![LoftSection {
            id: None,
            profile: second.into(),
            station: vec![StationMove::Slide {
                along: Axis3::Z,
                by: len(scale),
            }],
        }],
        v_degree: Formula::count(1),
        first_id: None,
    });
    let shell = r.insert(Node::Shell {
        thickness: len(0.05 * scale),
        open: editor_core::Operand::select(loft, vec![]),
    });
    (r.doc, shell)
}

fn run(doc: &ProfileDoc, prior: Option<&Evaluation<f64>>, opts: &EvalOptions) -> Evaluation<f64> {
    evaluate(doc, prior, &CancelToken::new(), opts, Tol::witness())
}

fn refusal(ev: &Evaluation<f64>, shell: RecipeNodeId) -> &NodeErrorKind {
    &own_failure(ev, shell).expect("the shell refuses").kind
}

/// **A run at a larger factor asks a capped node again**, and is not
/// handed the refusal its prior stored: at a factor of 1 the shell
/// refuses with the cap, how far it got and the factor, and over that
/// run as its prior a run at 2 fits every wall. The loft, which refused
/// nothing, is served.
///
/// **And what it built is certified at rest with no factor.** Tier 3
/// reads each wall's stored certificate, which is one measurement of the
/// fit and no search, so it refuses no wall's fit, neither as wrong nor
/// for want of work. The shell still has no value, for a reason that is
/// not this: the volume of a fitted face is not measured yet, which is
/// all that tier 3 finds. When it is, the shell builds, and this row
/// says that instead.
///
/// And back at 1 over that run the node is asked again as well, since a
/// prior serves no refusal.
///
/// Mutants: `EvalOptions::allowance` not handed to the shell refuses the
/// second run as capped, at a factor of 1; a prior that serves a stored
/// refusal does the same; an at-rest check that fits again under a factor
/// of 1 finds an uncertified wall.
#[test]
fn a_capped_node_is_asked_again_at_a_larger_factor_and_certifies_at_rest() {
    let (doc, shell) = shelled_loft();
    let at_1 = run(&doc, None, &times(1));
    let capped = refusal(&at_1, shell).capped().expect("a cap reached");
    let out = capped.ran_out();
    assert_eq!(out.cap(), geom_brep::offset_fit::OFFSET_FIT_SAMPLE_CAP);
    assert_eq!((out.allowed(), capped.factor().get()), (2304, 1));
    assert!(out.spent() > 1152 && out.spent() <= 2304, "{out:?}");

    let at_2 = run(&doc, Some(&at_1), &times(2));
    assert_eq!(at_2.prior_refused, None, "the factor refuses no prior");
    assert_eq!(at_2.reused, at_1.order.len() - 1, "all but the shell");
    let kind = refusal(&at_2, shell);
    assert_eq!(kind.capped(), None);
    let NodeErrorKind::Shell(refused) = kind else {
        panic!("the shell's own refusal: {kind:?}");
    };
    let topo::ShellError::NotValid { findings } = refused.as_ref() else {
        panic!("every wall fits at twice the cap: {refused:?}");
    };
    assert!(
        !findings.is_empty()
            && findings
                .iter()
                .all(|f| matches!(f, topo::ValidationError::VolumeUncomputable { .. })),
        "only the volume: {findings:?}"
    );

    let back = run(&doc, Some(&at_2), &times(1));
    assert_eq!(refusal(&back, shell).capped(), Some(capped));
}

/// **A build of record that ran out of a smaller allowance is no record
/// of a run at a larger one**: a dual run refuses what its record
/// refused before asking, which here would hand on a refusal the run
/// might not make. At the record's own factor, and at a smaller one, the
/// refusal stands.
///
/// Mutant: `RecordBinding::of` that does not read the refusals' factors
/// refuses the shell for the record's sake at 2.
#[test]
fn a_record_out_of_a_smaller_allowance_is_no_record_of_the_run() {
    let (doc, shell) = shelled_loft();
    let record = |factor| run(&doc, None, &times(factor).of_record());
    let bound = |record: &Evaluation<f64>, factor| -> NodeErrorKind {
        let ev: Evaluation<Dual64> = evaluate_recorded(
            &doc,
            None,
            record,
            &CancelToken::new(),
            &times(factor),
            Tol::witness(),
        );
        own_failure(&ev, shell)
            .expect("the shell refuses")
            .kind
            .clone()
    };
    let at_1 = record(1);
    assert!(matches!(bound(&at_1, 1), NodeErrorKind::RecordRefused));
    assert!(matches!(
        bound(&at_1, 2),
        NodeErrorKind::RecordMispaired(RecordMispairing::Options)
    ));
}
