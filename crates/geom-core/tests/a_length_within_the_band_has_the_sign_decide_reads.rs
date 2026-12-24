//! **A length read within the band says of its sign what `decide` says**,
//! where the length is read on its expression: red at PR 10504's head, where
//! `WithinBand` keeps the first enclosure that lies short of K·ε.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::{Placed, decide, decide_past};
use geom_core::sym::{ParamSymbol, with_session};
use geom_core::{Band, Interval, Margin, Real, Sym, Tol};

geom_core::decisions! {
    /// What this file's row decides.
    enum Asked {
        Length,
    }
}

/// `2w − w` over `w` in `lo` ε to `hi` ε: its value is wider than its
/// expression, which is `w`.
#[test]
fn a_length_within_the_band_has_the_sign_decide_reads_on_its_expression() {
    let band = Band::linear(Tol::witness()).unwrap();
    let z = band.zero();
    let mut parted = Vec::new();
    for (lo, hi) in [(0.0, 0.9), (2.5, 5.0)] {
        with_session(crate::m10_10_r2_probes::shipped_budget(), || {
            let w = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("w")),
                Interval::from_bounds(lo * z, hi * z),
                lo * z,
                hi * z,
            );
            let length = || Margin::of(w * Sym::from_f64(2.0) - w);
            let sign = decide(Asked::Length, length(), band);
            let Ok(Placed::Within(within)) = decide_past(Asked::Length, length(), band) else {
                panic!("{lo} to {hi}: within the band");
            };
            let left = within.rests_on_its_sign().map(|e| e.terminal_sliver);
            let want = sign.err().map(|e| e.source().terminal_sliver);
            if left != want {
                parted.push(format!(
                    "{lo} ε to {hi} ε: undecided and final {left:?}, where decide says {want:?}"
                ));
            }
        });
    }
    assert!(parted.is_empty(), "{parted:#?}");
}
