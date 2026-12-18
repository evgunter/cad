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

#[cfg(test)]
mod tests {
    /// The file holds one positive number.
    #[test]
    fn the_least_eps_is_one_positive_number() {
        let eps = super::least_eps();
        assert!(eps.is_finite() && eps > 0.0, "{eps:e}");
    }
}
