//! **What is kept for a proof is the same over a narrow box and over the wide
//! one it was split from** ([`geom_core::k_stats::ProofSought`]), where only the
//! ring's attempt proves it: an envelope's cap, on an identity past the
//! symbolic tier's 256-bit ring. The recorded residuals have their row where
//! they are read, in `topo`
//! (`a_corner_is_signed_by_an_identity_that_only_the_ring_proves`).
use geom_core::sym::with_session_retry;
use geom_core::{Interval, ParamSymbol, Sym, SymBudget, SymRetry, SymRules};

use super::*;

type S = Sym<Interval>;

/// **An envelope that is zero by an identity is kept as 0**: `c⁶·x² − c³·(c³·x·x)`
/// over `x` in `±h`, where its number is a zero of the band already, and in
/// `±1`, where it is open. Without the ring's attempt the narrow box keeps its
/// number's upper end, and the wide one does not pass. Red with the proof not sought where the envelope is decided.
#[test]
fn an_envelope_zero_by_an_identity_is_kept_as_nothing_over_any_box() {
    let band = Band::linear(geom_core::Tol::witness()).expect("the witness tolerance has a band");
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let kept = |half: f64, bits| {
        let ladder = SymRetry {
            bits,
            ..SymRetry::none()
        };
        with_session_retry(budget, SymRules::shipped(), ladder, || {
            let symbol = ParamSymbol::new(test_utils::symbol_id("kept_envelope"));
            let x = S::param_over(symbol, Interval::from_bounds(-half, half), -half, half);
            let c = || S::from_f64(1.0 / 3.0);
            let three = || c() * c() * c();
            let bound = three() * three() * (x * x) - three() * (three() * x * x);
            let envelope = Held::bound_read(bound);
            let unmeasured = || S::from_f64(0.0);
            PassedEnvelope::at(EnvelopeRead::Envelope, envelope, unmeasured, band)
                .ok()
                .map(|passed| passed.expect("no miss").upper_end())
        })
        .0
    };
    let narrow = (250.0 * band.zero()).sqrt();
    let alone = kept(narrow, None).expect("its number is a zero of the band");
    assert!(
        0.1 * band.zero() < alone && alone <= band.zero(),
        "{alone:e}"
    );
    assert_eq!(kept(1.0, None), None, "open, with no ring");
    assert_eq!(
        [narrow, 1.0].map(|half| kept(half, Some(1024))),
        [Some(0.0); 2]
    );
}
