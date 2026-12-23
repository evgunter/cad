//! **A node that ran out of allowed work, from the document door**
//! (DESIGN `[failure]`): the refusal says so typed, and a run at a larger
//! work factor asks the node again whatever refusal is stored.
//!
//! The document is a loft of a square to the same square turned by 0.8,
//! shelled. Its walls are bilinear saddles, whose offset has no exact
//! form, so each is fitted. At half a metre to a side's half and ε = 1e-9
//! a wall's fit gets to 6.2e-9 m within the sample cap and to 2.5e-9 m
//! within twice it, still falling. The bound scales with the model, so
//! the loft is drawn at a size that scales with ε and is refused the same
//! way whatever ε the run is at.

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
    let scale = 5e8 * Tol::witness().eps();
    let (sin, cos) = 0.8_f64.sin_cos();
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
/// run as its prior a run at 2 refuses at 2. The loft, which refused
/// nothing, is served. And back at 1 over that run the node is asked
/// again as well, since a prior serves no refusal.
///
/// The wall is one that a factor of 2 does not reach either, since what
/// follows a fitted wall in a shell (each seam between two fits) costs a
/// minute and more. `sweep`'s
/// `saddle_wall_offset_fit::a_larger_factor_answers_where_the_cap_stopped_and_moves_no_fit`
/// has the wall that it does.
///
/// Mutants: `EvalOptions::allowance` not handed to the shell refuses the
/// second run at a factor of 1; a prior that serves a stored refusal
/// does the same.
#[test]
fn a_capped_node_is_asked_again_at_a_larger_factor() {
    let (doc, shell) = shelled_loft();
    let said = |ev: &Evaluation<f64>| {
        let capped = refusal(ev, shell).capped().expect("a cap reached");
        let out = capped.ran_out();
        assert_eq!(out.cap(), geom_brep::offset_fit::OFFSET_FIT_SAMPLE_CAP);
        assert!(0 < out.spent() && out.spent() <= out.allowed(), "{out:?}");
        (capped.factor().get(), out.allowed(), out.spent())
    };
    let at_1 = run(&doc, None, &times(1));
    let (factor, allowed, spent) = said(&at_1);
    assert_eq!((factor, allowed), (1, 2304));

    let at_2 = run(&doc, Some(&at_1), &times(2));
    assert_eq!(at_2.prior_refused, None, "the factor refuses no prior");
    assert_eq!(at_2.reused, at_1.order.len() - 1, "all but the shell");
    let (factor, allowed, further) = said(&at_2);
    assert_eq!((factor, allowed), (2, 4608));
    assert!(
        further > allowed / 2 && spent <= allowed / 2,
        "it got further"
    );

    let back = run(&doc, Some(&at_2), &times(1));
    assert_eq!(said(&back), (1, 2304, spent));
}

/// **A build of record that ran out of a smaller allowance is no record
/// of a run at a larger one**: a dual run refuses what its record
/// refused before asking, which here would hand on a refusal the run
/// might not make. At the record's own factor the refusal stands.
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
