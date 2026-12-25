//! **Review probes for PR 10890 (a cone stores its slope)**: the
//! comparisons [`geom::ConeSlope`] gives its readers, which no row of the
//! unit reads directly. The last row is red at the reviewed head
//! (`fa3cb5ad84`), and says so.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::ConeSlope;

/// **Two openings compare as their closed forms say, sign included**, at
/// `tan α = 3/4` against `tan β = 1/2`: `sin(α − β) = 2/(5√5)`,
/// `cos²α − cos²β = 16/25 − 4/5`, `cos α − cos β = 4/5 − 2/√5`, and
/// `(sin²α, cos²α) = (9/25, 16/25)`.
///
/// Mutants: `sine_from` with its difference turned about (no row of
/// `geom` or of `geom-brep`'s `carrier_eq`, `cones` and `patch_carrier`
/// modules reads its sign); `squares` answering `k·cos²α` for `sin²α`.
#[test]
fn two_openings_compare_as_their_closed_forms_say() {
    let (a, b) = (ConeSlope::fixture(0.75_f64), ConeSlope::fixture(0.5_f64));
    let near = |got: f64, want: f64| (got - want).abs() <= 4.0 * f64::EPSILON * want.abs();
    let sine = 0.178_885_438_199_983_18;
    assert!(near(a.sine_from(b), sine), "{:e}", a.sine_from(b));
    assert!(near(b.sine_from(a), -sine), "{:e}", b.sine_from(a));
    assert!(
        near(a.cosine_squares_less(b), -0.16),
        "{:e}",
        a.cosine_squares_less(b)
    );
    assert!(
        near(b.cosine_squares_less(a), 0.16),
        "{:e}",
        b.cosine_squares_less(a)
    );
    let less = 0.8 - 2.0 / 5.0_f64.sqrt();
    assert!(near(a.cosine_less(b), less), "{:e}", a.cosine_less(b));
    let (ss, cc) = a.squares();
    assert!(near(ss, 0.36) && near(cc, 0.64), "{ss:e}, {cc:e}");
}

/// **Two flat cones' squared cosines differ by a number an `f64` holds**,
/// `cos²α − cos²β ≈ 8.9e-165` at slopes `1e82` and `3e82`, both far
/// under the mint's ceiling.
///
/// RED at the reviewed head: the product of the two squared cosines
/// underflows before it meets `(l − k)(l + k)`, and the difference reads
/// exactly zero.
#[test]
fn two_flat_cones_squared_cosines_differ_under_the_mints_ceiling() {
    let (a, b) = (ConeSlope::fixture(1e82_f64), ConeSlope::fixture(3e82_f64));
    let want = 8.888_888_888_888_889e-165;
    let got = a.cosine_squares_less(b);
    assert!(
        (got - want).abs() <= 1e-12 * want,
        "{got:e} against {want:e}"
    );
}
