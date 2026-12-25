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
use editor_core::drive::{Deciding, DriveConfig, ParamBoxVerdict, RefusalReason, drive};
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

fn document() -> ProfileDoc {
    corpus::documents()
        .into_iter()
        .find(|d| d.name == "pin_in_bore")
        .expect("pin_in_bore is a corpus document")
        .doc
}

/// `doc` driven over `var` at `± half` about its value, in no more than
/// `max_leaves`.
fn driven(doc: &ProfileDoc, var: VarId, half: f64, max_leaves: usize) -> ParamBoxVerdict {
    let doc = with(
        doc,
        DocEdit::SetVarDistribution {
            var: VarRef::Id(var),
            distribution: Some(Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        },
    );
    drive(
        &doc,
        &analyzed_box(&doc, &AnalysisPolicy::default()),
        &DriveConfig {
            max_leaves,
            ..DriveConfig::default()
        },
        &Stop::default(),
        Tol::witness(),
    )
    .expect("the document builds")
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
    let doc = document();
    let slide = placed_by(&doc, pin_in_bore::HOUSING_H);
    let place = placed_by(&doc, pin_in_bore::LOOSE_AT);
    assert_eq!(interferences(&doc, slide, pin_in_bore::HOUSING_H), 0);
    assert!(
        interferences(&doc, slide, pin_in_bore::HOUSING_H - HALF) > 0,
        "the premise: the head sinks into the housing at the low member"
    );
    let apart = driven(&doc, slide, HALF, 1);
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
    let together = driven(&doc, place, HALF, 1);
    let receipt = together.receipt();
    assert_eq!(
        (receipt.certified, receipt.refused),
        (1, 0),
        "the pin and its housing move as one: {receipt:?} {:?}",
        together.refused().first().map(|l| &l.reason)
    );
}

/// **The press fit's bore, its radius over a hundred-thousandth of itself,
/// is certified whole**, in one leaf at ε 1e-9 and above. The pin's shank
/// and the bore wall read the one radius, so every member is the same fit,
/// its head at rest on the housing's top. The gather's census asks whether those two faces are
/// apart along an axis that tilts as the radius moves, and no member is.
///
/// Red where a closed rim's cover is its window of a whole turn and not
/// its whole circle: the gap then reads both signs over the box.
#[test]
fn a_press_fits_bore_certifies_over_its_radius() {
    let doc = document();
    let bore = doc.var_named(pin_in_bore::BORE).expect("the bore's radius");
    // Ten gaps that no member opens are read as wide as the square of the
    // box: some 5e-10 m over the whole of it, which the least ε leaves open.
    let leaves = if Tol::witness().eps() >= 1e-9 { 1 } else { 8 };
    let fit = driven(&doc, bore, 1.0e-5 * pin_in_bore::BORE_R, leaves);
    let receipt = fit.receipt();
    assert_eq!(
        (receipt.certified, receipt.refused),
        (leaves, 0),
        "every member is the same fit: {receipt:?} {:?}",
        fit.refused().first().map(|l| &l.reason)
    );
}
