//! **A revolved pin in a revolved bore is shown apart by its depth, over a
//! box as at each member.** The two are assembled, and a union takes the
//! assembly with a block that stands clear of them. The assembly's census
//! reads each of the one part's walls against each of the other's (`topo`'s
//! `census::face_pair`). The extruded fit is
//! `a_pin_in_a_ring_certifies_over_a_box`'s.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::DocEdit;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use geom_core::Tol;

use crate::corpus::pin_in_bore;

/// **A revolved pin half a millimetre under its bore certifies in one leaf
/// where the bore moves by a thousandth of itself**, the pin with it. Red where
/// a pair of its walls is left open.
#[test]
fn a_revolved_clearance_fit_certifies_in_one_leaf() {
    let doc = pin_in_bore::taken(5e-4);
    let bore = doc.var_named(pin_in_bore::BORE).expect("the bore");
    let half = 1e-3 * pin_in_bore::BORE_R;
    let edit = DocEdit::SetVarDistribution {
        var: bore.into(),
        distribution: Some(editor_core::Distribution::Uniform {
            lo: -half,
            hi: half,
        }),
    };
    let doc = editor_core::apply(&doc, &edit, Tol::witness())
        .expect("a band applies")
        .doc;
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves: 4,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    let verdict = drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("builds");
    let receipt = verdict.receipt();
    let refused = verdict.refused().first().map(|l| &l.reason);
    assert_eq!(
        (receipt.certified, receipt.refused),
        (1, 0),
        "{receipt:?} {refused:?}"
    );
}
