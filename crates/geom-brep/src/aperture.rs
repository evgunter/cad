//! **A cone's aperture decided on the band**: the one home of the
//! question whether a cone stands off both ends of its convention
//! `0 < α < π/2` over the extent that a section reads it on.
//!
//! A section divides by `sin α` or by `cos α`, so each is decided
//! before any pose is read, as the length it is across that extent. A
//! cone holds its convention exactly from its mint ([`ConeSlope`]): every
//! slope it holds has a positive sine `k/√(1 + k²)` and a positive cosine
//! `1/√(1 + k²)`, so an enclosure of either has a positive upper end,
//! though the sine's may reach below zero. What is decided is whether either
//! is zero *at the tolerance*: the cone is then a line or a plane to that
//! reader, and a tighter band may part it.

use geom::ConeSlope;
use geom_core::decision::{Decision, Escalation};
use geom_core::k_stats::{Magnitude, decide_magnitude_reported};
use geom_core::{Band, Decide, Lever, Margin};

use crate::recourse::Classified;

/// **Why a cone's aperture is not decided open** ([`decided_open`]).
pub(crate) enum ApertureRefusal<D> {
    /// The cone stands on an end of its convention at this band.
    AtTheBand {
        /// Which end, in words.
        what: &'static str,
        /// The sine or the cosine across the lever, as it was decided.
        at: Classified,
    },
    /// A clause in the band or poisoned.
    Undecided(Escalation<D>),
}

/// **`(sin α, cos α)`, each decided positive across `lever`**, the sine
/// first, under the reader's own two decisions `[sine, cosine]`.
///
/// # Errors
///
/// [`ApertureRefusal`], of the first clause that is not decided
/// positive.
pub(crate) fn decided_open<D: Decision, T: Decide>(
    [sine, cosine]: [D; 2],
    slope: ConeSlope<T>,
    lever: Lever<T>,
    band: Band,
) -> Result<(T, T), ApertureRefusal<D>> {
    let (sin, cos) = slope.sin_cos();
    for (decision, value, what) in [
        (
            sine,
            sin,
            "the cone's half-angle is zero within the tolerance",
        ),
        (
            cosine,
            cos,
            "the cone's half-angle is a right angle within the tolerance",
        ),
    ] {
        // A magnitude: neither can decide negative (the module docs), and
        // one that did would be a broken mint, which panics.
        match decide_magnitude_reported(decision, Margin::levered(value, lever), band)
            .map_err(ApertureRefusal::Undecided)?
        {
            (Magnitude::Positive, _) => {}
            (Magnitude::Zero, margin) => {
                let at = Classified {
                    margin,
                    band,
                    predicate: decision.erased(),
                };
                return Err(ApertureRefusal::AtTheBand { what, at });
            }
        }
    }
    Ok((sin, cos))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod slope_sign_rows {
    use geom::ConeSlope;
    use geom::surfaces::cone_slope::FLAT;
    use geom_core::k_stats::decide;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Decide, Dual64, Interval, Lever, Margin, Real as _, Sign};

    use crate::intersect::SectionPoseRead::{PlaneConeCos, PlaneConeSin};

    /// Neither clause of a held slope decides negative at `lever`.
    fn never_negative<T: Decide>(slope: T, lever: Lever<T>, band: Band, at: &str) {
        let Ok(held) = ConeSlope::new(slope) else {
            panic!("{at} is a slope");
        };
        let (sin, cos) = held.sin_cos();
        for (name, value) in [(PlaneConeSin, sin), (PlaneConeCos, cos)] {
            let got = decide(name, Margin::levered(value, lever), band);
            assert!(!matches!(got, Ok(Sign::Negative)), "{name:?} at {at}");
        }
    }

    /// **Neither the sine nor the cosine of a slope the mint holds decides
    /// negative**, at any scalar, over an arm of any length: the
    /// premise [`super::decided_open`] has no refusal for. An enclosure
    /// is held where some point of it is a slope, however far past an
    /// end it reaches, and that point's sine and cosine keep its upper
    /// ends positive.
    ///
    /// Mutant: a mint that holds an enclosure wholly outside the range
    /// (`[−1, −0.5]`, which reads a negative sine).
    #[test]
    fn no_clause_of_a_held_slope_decides_negative() {
        let below = FLAT.next_down();
        let least = f64::from_bits(1);
        for eps in [1.37e-12, 1e-9, 1e-6] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for arm in [0.0, least, 1e-9, 1.0, 1e9] {
                for x in [least, f64::MIN_POSITIVE, 1e-9, 0.5, 1e9, below] {
                    let at = format!("{x:e} over {arm:e}");
                    never_negative(x, fixture_lever(arm), band, &at);
                    never_negative(
                        Interval::from_f64(x),
                        fixture_lever(Interval::from_f64(arm)),
                        band,
                        &at,
                    );
                    for d in [-1e9, 1e9] {
                        never_negative(
                            Dual64::new(x, d),
                            fixture_lever(Dual64::constant(arm)),
                            band,
                            &at,
                        );
                    }
                }
                for lo in [-1e300, -1e9, -1.0, -least, 0.0, 0.5, below] {
                    for hi in [least, 1e-9, 0.75, 2.0, 1e9, below, FLAT, f64::MAX] {
                        if lo <= hi {
                            never_negative(
                                Interval::from_bounds(lo, hi),
                                fixture_lever(Interval::from_f64(arm)),
                                band,
                                &format!("[{lo:e}, {hi:e}] over {arm:e}"),
                            );
                        }
                    }
                }
            }
        }
    }
}
