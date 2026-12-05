//! **A boolean's gate refusal stands as its findings do**
//! ([`BooleanError::ResultInvalid`], [`crate::NotFinished::refusal`]).

use super::BooleanError;
use crate::NotFinished;
use crate::finish::standing_tests::{definite, higher_order, in_band};
use geom_core::ladder::{Aborts, Refusal};

/// **`ResultInvalid` takes its findings' standing**: in band typed,
/// Zero-unbuilt unbuilt, and a definite finding beside them a fault.
#[test]
fn a_gate_refusal_stands_as_its_findings_do() {
    let standing = |findings| {
        BooleanError::ResultInvalid {
            findings: NotFinished::new(findings),
        }
        .refusal()
    };
    assert!(
        matches!(standing(vec![in_band()]), Ok(Refusal::Margin(_))),
        "in band: the operands' ill-conditioning, typed"
    );
    assert_eq!(
        standing(vec![higher_order()]),
        Ok(Refusal::Limit),
        "Zero-unbuilt"
    );
    assert_eq!(
        standing(vec![in_band(), definite()]),
        Err(Aborts),
        "a definite finding beside one in band"
    );
}
