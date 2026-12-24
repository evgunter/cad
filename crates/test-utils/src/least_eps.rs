//! **The least ε the tree's rows run at**, named once in
//! `.config/least-eps`, which the CI workflows read for their least-ε
//! row and every test reads through [`least_eps`].
//!
//! It is `1.37e-12` m: ε_min at the default K (geom-core's
//! `tolerance::EPS_MIN`, the admission floor `32·u·D` over K − 1 = 9,
//! about `1.3675e-12` m) rounded up at three figures, the tightest such
//! decimal a run admits, and the figure the geom-core README names as
//! ε_min. A decimal, so the environment carries it verbatim
//! (`CAD_TOLERANCE_EPS`).

/// The file's text, read at build time.
const TEXT: &str = include_str!("../../../.config/least-eps");

/// **The least ε the tree's rows run at** (module docs).
///
/// # Panics
///
/// Where `.config/least-eps` does not hold one number.
#[must_use]
#[allow(clippy::panic)]
pub fn least_eps() -> f64 {
    TEXT.trim()
        .parse()
        .unwrap_or_else(|e| panic!(".config/least-eps holds {TEXT:?}, not a number: {e}"))
}

/// **The ε row `eps` reads as**: `"least"` at [`least_eps`], and `eps`
/// in `{:e}` otherwise (`"1e-6"`, `"1e-9"`), the key a row's pins are
/// tabled under.
#[must_use]
pub fn eps_row(eps: f64) -> String {
    #[allow(clippy::float_cmp)] // the row is the file's own number, bit for bit
    if eps == least_eps() {
        "least".to_owned()
    } else {
        format!("{eps:e}")
    }
}

/// **Whether a row about an offered tolerance stands down at `eps`**:
/// at the least ε an in-band margin `m` offers a tolerance below `m / K`,
/// under ε itself and so under ε_min, and the offer is withheld (D4 ¶4).
/// `row` holds everything else it says and leaves out the offer alone, so
/// this names the clause not asked ([`crate::vacuity::clause_not_asked`])
/// and not a row stood down.
#[must_use]
pub fn the_offer_stands_down(eps: f64, row: &str) -> bool {
    let down = eps <= least_eps();
    if down {
        crate::vacuity::clause_not_asked(
            row,
            "the tolerance it offers",
            "at the least ε an in-band margin's offer is under ε_min and withheld (D4 ¶4)",
        );
    }
    down
}

#[cfg(test)]
mod tests {
    /// The file holds one positive number.
    #[test]
    fn the_least_eps_is_one_positive_number() {
        let eps = super::least_eps();
        assert!(eps.is_finite() && eps > 0.0, "{eps:e}");
        assert_eq!(super::eps_row(eps), "least");
        assert_eq!(super::eps_row(1e-6), "1e-6");
    }
}
