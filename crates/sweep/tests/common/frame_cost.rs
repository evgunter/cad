//! **The refusals at ε 1e-12 the carrier frames cost** (PR 7131): their
//! causes and mutants are
//! [`geom_core::test_support::at_the_frame_cost_band`]'s. Each row keeps
//! its build at 1e-9 and 1e-6. What a row checks of the refusal lives
//! here so each spells it once.

use geom_core::Indeterminate;

/// [`geom_core::test_support::at_the_frame_cost_band`] at the witness band.
#[must_use]
pub fn at_the_least_band() -> bool {
    geom_core::test_support::at_the_frame_cost_band(geom_core::Tol::witness())
}

/// [`geom_core::test_support::escalated`].
#[must_use]
pub fn escalated(cause: &Indeterminate, predicate: geom_core::Predicate, band: (f64, f64)) -> bool {
    geom_core::test_support::escalated(cause, geom_core::Handed(predicate), band)
}

/// Whether a pcurve pass refused on one half-edge's certification
/// escalating `predicate` with its margin in `(lo, hi]`.
#[must_use]
pub fn pcurve_escalates(
    error: &topo::PcurveMintError,
    predicate: geom_core::Predicate,
    band: (f64, f64),
) -> bool {
    matches!(
        error,
        topo::PcurveMintError::Certify {
            error: geom_brep::PcurveCertifyError::Escalated { cause, .. },
            ..
        } if escalated(cause, predicate, band)
    )
}
