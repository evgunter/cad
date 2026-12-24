//! **A cone's aperture decided on the band**: the one home of the
//! question whether a cone stands off both ends of its convention
//! `0 < α < π/2` over the extent that a section reads it on.
//!
//! A section divides by `sin α` or by `cos α`, so each is decided
//! before any pose is read, as the length it is across that extent. A
//! cone holds its convention exactly from its mint ([`ConeSlope`]), so
//! both are positive, and what is decided is whether either is zero *at
//! the tolerance*: the cone is then a line or a plane to that reader,
//! and a tighter band may part it.

use geom::ConeSlope;
use geom_core::decision::{Decision, Escalation};
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Lever, Margin, Sign};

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
        match decide(decision, Margin::levered(value, lever), band)
            .map_err(ApertureRefusal::Undecided)?
        {
            Sign::Positive => {}
            // Never `Negative`: every point a slope holds has a
            // positive sine and cosine.
            Sign::Zero | Sign::Negative => return Err(ApertureRefusal::AtTheBand { what }),
        }
    }
    Ok((sin, cos))
}
