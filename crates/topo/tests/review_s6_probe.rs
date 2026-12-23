//! S6 adversarial review probe (e2e): trigger the boolean coincidence
//! pair and the census pair through REAL API calls, render the full
//! Display messages, and assert the shared recourse carrier appears
//! exactly once per message with margin payload intact and no Debug
//! leakage. Adopted from the
//! reviewer's probe set in the S6 fix pass.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::{brick, finished, prism_z};
use geom_core::COINCIDENCE_RECOURSE;
use geom_core::Tol;
use topo::{BooleanOp, ContactRecords, ValidationError, boolean_reduce, validate_pseudomanifold};

/// The recourse a message must carry exactly once. An unrecorded
/// contact carries the contact recourse (move the geometry so the
/// faces clearly touch or clearly part); a contradicted record ends on
/// the defect ending; every other site keeps the three-arm
/// decidability sentence, whose "lower the tolerance" arm is meaningful
/// there and meaningless at a contact.
fn recourse_for(e: &ValidationError) -> &'static str {
    match e {
        ValidationError::UnrecordedContact { .. } => topo::CONTACT_RECOURSE,
        ValidationError::ContactContradicted { .. } => geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
        _ => COINCIDENCE_RECOURSE,
    }
}

fn assert_unified(msg: &str, recourse: &str) {
    assert_eq!(
        msg.matches(recourse).count(),
        1,
        "carrier must appear exactly once: {msg}"
    );
    assert!(!msg.contains("MarginDiag"), "Debug leakage: {msg}");
    assert!(!msg.contains("Value("), "Debug leakage: {msg}");
    assert!(!msg.contains("Indeterminate {"), "Debug leakage: {msg}");
}

/// Pair 2 e2e: an in-band gap must refuse with ONE unified message
/// carrying the recourse exactly once. (Two bricks whose faces
/// coincide exactly glue on their decided zero: `flush_rows`.)
#[test]
fn probe_boolean_coincidence_pair_e2e() {
    // In-band: corner gap of 3 eps (inside the sliver band).
    let eps = geom_core::Tol::witness().get().eps;
    let g = 1.0 + 3.0 * eps;
    let a = finished(
        "operand A",
        brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness()),
        Tol::witness(),
    );
    let b = finished(
        "operand B",
        brick::<f64>((g, 2.0), (g, 2.0), (g, 2.0), Tol::witness()),
        Tol::witness(),
    );
    let err = boolean_reduce(BooleanOp::Union, &a, &b, Tol::witness())
        .expect_err("in-band gap must escalate");
    let msg = err.render(geom_brep::recourse::Reading::Build);
    eprintln!("[probe] boolean in-band:\n  {msg}\n");
    // The sweep asks a corner's side of the other brick's face before
    // any declaration is read, so its refusal names the geometry and
    // the tolerance, and no declaration a pair of faces could carry.
    assert_unified(
        &msg,
        "Recourse: move the parts so they clearly meet or clearly stand apart there",
    );
    assert!(!msg.contains("declare the coincidence"), "{msg}");
    assert!(
        msg.contains("ambiguity band") || msg.contains("cannot be classified"),
        "margin payload must survive: {msg}"
    );
}

/// Pair 3 e2e: census gap — a notch apex touching (delta = 0) and
/// in-band above (delta inside the band) the bottom edge, validated
/// with no declared contacts. In band, tier 3's self-meeting arm refuses
/// first, on each cap. Both arms unified, recourse once, and a
/// CensusEscalated arm must NOT show `{:?}` Debug leakage (the S6
/// census bug).
#[test]
fn probe_census_pair_e2e() {
    let scenario = |delta: f64| {
        let fx = prism_z::<f64>(
            &[
                (0.0, 0.0),
                (4.0, 0.0),
                (4.0, 2.0),
                (3.0, 2.0),
                (2.0, delta),
                (1.0, 2.0),
                (0.0, 2.0),
            ],
            0.0,
            1.0,
            Tol::witness(),
        );
        validate_pseudomanifold(&fx.body, &ContactRecords::default(), Tol::witness())
            .expect_err("touch/near-touch must be loud")
    };
    let mut saw_contact = false;
    let mut saw_escalated = false;
    let eps = geom_core::Tol::witness().get().eps;
    for delta in [0.0, 3.0 * eps] {
        for e in scenario(delta) {
            let msg = e.render(geom_brep::recourse::Reading::AtRest);
            match e {
                ValidationError::UnrecordedContact { .. } => {
                    saw_contact = true;
                    eprintln!("[probe] census definite (delta={delta}):\n  {msg}\n");
                    assert_unified(&msg, recourse_for(&e));
                }
                ValidationError::CensusEscalated { .. } => {
                    saw_escalated = true;
                    eprintln!("[probe] census escalated (delta={delta}):\n  {msg}\n");
                    assert_unified(&msg, recourse_for(&e));
                    // The margin is developer detail: it survives in the
                    // payload, and the sentence says what it means.
                    assert!(
                        msg.contains("whether two parts of the body touch is undecided"),
                        "{msg}"
                    );
                    assert!(
                        format!("{e:?}").contains("Value(")
                            || format!("{e:?}").contains("Enclosure"),
                        "margin payload must survive in Debug: {e:?}"
                    );
                }
                // Each cap's own boundary, the apex in band of its bottom
                // edge: tier 3 is undecided before the census runs.
                ValidationError::LoopSelfMeetingUndecided {
                    why: topo::SelfMeetingUnread::Escalated(_),
                    ..
                } => {
                    saw_escalated = true;
                    eprintln!("[probe] self-meeting escalated (delta={delta}):\n  {msg}\n");
                    assert_unified(&msg, "Recourse: ");
                    assert!(
                        msg.contains("whether a face's boundary crosses itself is undecided"),
                        "{msg}"
                    );
                }
                other => panic!("unexpected error class: {other:?}"),
            }
        }
    }
    assert!(saw_contact, "fixtures never hit UnrecordedContact");
    assert!(saw_escalated, "fixtures never hit an escalation");
}
