//! **A leaf is asked how its parts stand to each other over its box**: the
//! `⊔` that gathers a document's parts runs its gate, its census included,
//! at every scalar, so a box over which two parts part or interfere is not
//! certified on the witness's word that they touch.
//!
//! The document is the corpus's `pin_in_bore`: a shouldered pin seated in a
//! bore by an axis mate, its head's underside resting on the housing's top
//! through the mate's slide, 1 m along the pin's axis.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{Deciding, DriveConfig, RefusalReason, drive};
use editor_core::{
    ChecksConfig, Distribution, DocEdit, FreeValue, FreeVar, Node, ProfileDoc, ProfileProgram,
    Stop, VarId, VarRef,
};
use geom_core::Tol;

use crate::corpus::{self, pin_in_bore};

/// The half-width a leaf is driven over, m.
const HALF: f64 = 1.0e-4;

/// The first variable of value `value` that a placement reads.
fn placed_by(doc: &ProfileDoc, value: f64) -> VarId {
    doc.free_vars()
        .find_map(|(id, free)| match free {
            FreeVar::Continuous { value: v, .. } if *v == value => doc
                .var_readers(id)
                .into_iter()
                .any(|n| matches!(doc.node(n), Some(Node::Place { .. })))
                .then_some(id),
            _ => None,
        })
        .expect("a placement reads a variable of that value")
}

fn with(doc: &ProfileDoc, edit: DocEdit<ProfileProgram>) -> ProfileDoc {
    editor_core::apply(doc, &edit, Tol::witness())
        .unwrap_or_else(|e| panic!("the edit applies: {e:?}"))
        .doc
}

/// How many interferences the document's own checks report where `var`
/// stands at `value`.
fn interferences(doc: &ProfileDoc, var: VarId, value: f64) -> usize {
    let doc = with(
        doc,
        DocEdit::SetVarValue {
            var: VarRef::Id(var),
            value: FreeValue::Continuous(value),
        },
    );
    let run = corpus::eval::<f64>(&doc);
    let report = editor_core::run_checks(
        &doc,
        &run,
        &ChecksConfig::default(),
        &Stop::default(),
        Tol::witness(),
    )
    .expect("the checks run");
    (report.findings.iter())
        .filter(|f| format!("{:?}", f.evidence).starts_with("Interference"))
        .count()
}

/// **The pin's slide over `±0.1` mm is refused, and the housing's place
/// over the same width is certified, each in one leaf.** Along the slide
/// the head lifts off the housing or sinks into it: the checks find an
/// interference at the low member and none at the nominal. Moving the loose
/// housing moves the pin seated in it, so every member is the nominal's
/// (measured at eight members from `±1e-9` to `±1e-4`: each node's record
/// and the gather's finish record equal).
///
/// Red where the box lane leaves the gather's gate unasked: the slide's leaf
/// certifies, its record equal to the witness's in all that was asked.
#[test]
fn a_box_over_which_the_head_lifts_off_is_refused_and_one_that_moves_both_certifies() {
    let doc = corpus::documents()
        .into_iter()
        .find(|d| d.name == "pin_in_bore")
        .expect("pin_in_bore is a corpus document")
        .doc;
    let slide = placed_by(&doc, pin_in_bore::HOUSING_H);
    let place = placed_by(&doc, pin_in_bore::LOOSE_AT);
    assert_eq!(interferences(&doc, slide, pin_in_bore::HOUSING_H), 0);
    assert!(
        interferences(&doc, slide, pin_in_bore::HOUSING_H - HALF) > 0,
        "the premise: the head sinks into the housing at the low member"
    );
    let driven = |var: VarId| {
        let doc = with(
            &doc,
            DocEdit::SetVarDistribution {
                var: VarRef::Id(var),
                distribution: Some(Distribution::Uniform {
                    lo: -HALF,
                    hi: HALF,
                }),
            },
        );
        drive(
            &doc,
            &analyzed_box(&doc, &AnalysisPolicy::default()),
            &DriveConfig {
                max_leaves: 1,
                ..DriveConfig::default()
            },
            &Stop::default(),
            Tol::witness(),
        )
        .expect("the document builds")
    };
    let apart = driven(slide);
    let receipt = apart.receipt();
    assert_eq!(
        (receipt.certified, receipt.refused),
        (0, 1),
        "the head lifts off inside the box: {receipt:?}"
    );
    let reason = &apart.refused()[0].reason;
    let RefusalReason::Budget {
        stopped_on: Some(Deciding { node, .. }),
        ..
    } = reason
    else {
        panic!("the leaf is left undecided at a node: {reason:?}");
    };
    assert!(
        matches!(doc.node(*node), Some(Node::Assemble { .. })),
        "the gather is what cannot be decided: {reason:?}"
    );
    let together = driven(place);
    let receipt = together.receipt();
    assert_eq!(
        (receipt.certified, receipt.refused),
        (1, 0),
        "the pin and its housing move as one: {receipt:?} {:?}",
        together.refused().first().map(|l| &l.reason)
    );
}
