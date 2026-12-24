//! **A cone's aperture decided on the band**: the one home of the
//! question whether a cone stands off both ends of its convention
//! `0 < α < π/2` over the extent that a section reads it on.
//!
//! A section divides by `sin α` or by `cos α`, so each is decided
//! before any pose is read, as the length it is across that extent. A
//! cone holds its convention exactly from its mint ([`HalfAngle`]), so
//! the sine and cosine of the angle it states are positive, and an
//! enclosure of either has a positive upper end, though it may reach
//! below zero. What is decided is whether either is zero *at the
//! tolerance*: the cone is then a line or a plane to that reader, and a
//! tighter band may part it.

use geom::HalfAngle;
use geom_core::decision::{Decision, Escalation};
use geom_core::k_stats::{Magnitude, decide_magnitude};
use geom_core::{Band, Decide, Lever, Margin};

/// **Why a cone's aperture is not decided open** ([`decided_open`]).
pub(crate) enum ApertureRefusal<D> {
    /// The cone stands on an end of its convention at this band.
    AtTheBand {
        /// Which end, in words.
        what: &'static str,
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
    half_angle: HalfAngle<T>,
    lever: Lever<T>,
    band: Band,
) -> Result<(T, T), ApertureRefusal<D>> {
    let (sin, cos) = half_angle.sin_cos();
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
        match decide_magnitude(decision, Margin::levered(value, lever), band)
            .map_err(ApertureRefusal::Undecided)?
        {
            Magnitude::Positive => {}
            Magnitude::Zero => return Err(ApertureRefusal::AtTheBand { what }),
        }
    }
    Ok((sin, cos))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod half_angle_rows {
    use geom::HalfAngle;
    use geom_core::k_stats::decide;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Decide, Dual64, Interval, Lever, Margin, Real as _, Sign};

    use crate::intersect::SectionPoseRead::{PlaneConeCos, PlaneConeSin};

    /// Neither clause of a held half-angle decides negative at `lever`.
    fn never_negative<T: Decide>(angle: T, lever: Lever<T>, band: Band, at: &str) {
        let Ok(held) = HalfAngle::new(angle) else {
            panic!("{at} is a half-angle");
        };
        let (sin, cos) = held.sin_cos();
        for (name, value) in [(PlaneConeSin, sin), (PlaneConeCos, cos)] {
            let got = decide(name, Margin::levered(value, lever), band);
            assert!(!matches!(got, Ok(Sign::Negative)), "{name:?} at {at}");
        }
    }

    /// **Neither the sine nor the cosine of a half-angle the mint holds
    /// decides negative**, at any scalar, over an arm of any length: the
    /// premise [`super::decided_open`] has no refusal for. An enclosure
    /// is held where some point of it is a half-angle, however far past
    /// an end it reaches, and that point's sine and cosine keep its upper
    /// ends positive.
    ///
    /// Mutant: a mint that holds an enclosure wholly outside the range
    /// (`[−1, −0.5]`, or `[2, 3]`).
    #[test]
    fn no_clause_of_a_held_half_angle_decides_negative() {
        let right = core::f64::consts::FRAC_PI_2;
        let below = right.next_down();
        let least = f64::from_bits(1);
        for eps in [1.37e-12, 1e-9, 1e-6] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for arm in [0.0, least, 1e-9, 1.0, 1e9] {
                for x in [least, f64::MIN_POSITIVE, 1e-9, 0.5, right - 1e-9, below] {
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
                for lo in [-1e9, -3.0, -right, -1.0, -least, 0.0, 0.5, below] {
                    for hi in [
                        least,
                        1e-9,
                        0.75,
                        below,
                        right,
                        right.next_up(),
                        2.0,
                        3.5,
                        1e9,
                    ] {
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
