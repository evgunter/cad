//! **A side read at order two: the depth** (`docs/DESIGN.md`
//! `[topology.tiers]`, "A side, and the order it is read at").
//!
//! A piece leaves what it shares with a separator, and the function whose
//! zero set the separator is, followed along the piece, vanishes there. Where
//! its first derivative's enclosure holds zero at a point of what is shared,
//! the side is read at order two: the second derivative's sign over the
//! piece (the caller's reading), and how far the first order could carry the
//! piece across the separator before the second turns it back, the **depth**,
//! decided within ε here.
//!
//! With `s` the distance from the shared point along the piece and `b` the
//! least second derivative's magnitude over the piece, Taylor's theorem puts
//! the function at `s` at least `r·s + b·s²/2` past its value at the point,
//! on the second derivative's side, for a first derivative `r` there, whose
//! least over `s ≥ 0` is `−r²/(2b)`. The depth is that, `r` taken at the
//! first derivative's larger magnitude, in metres through `lever`. It knows
//! nothing of what the piece and the separator are.

use geom_core::{Band, Bounds, Interval, Margin, Real, Sign};

use crate::validate::decide;

/// **The depth, decided within ε**: `first` an enclosure of the first
/// derivative on what is shared, `least_second` the least magnitude of the
/// second derivative over the piece (positive: its sign is decided by the
/// caller), `lever` metres per unit of the function, decided at `site`. The
/// depth in metres where it is decided within the band (`Zero`); `None`
/// where it is not, or where an input is not finite.
pub(crate) fn depth_within(
    site: &'static str,
    first: Interval,
    least_second: f64,
    lever: f64,
    band: Band,
) -> Option<Interval> {
    if !(first.is_certified()
        && least_second.is_finite()
        && least_second > 0.0
        && lever.is_finite()
        && lever >= 0.0)
    {
        return None;
    }
    let r = Interval::from_f64(first.lo().abs().max(first.hi().abs()));
    let depth = r.powi(2) / (Interval::from_f64(least_second) * Interval::from_f64(2.0))
        * Interval::from_f64(lever);
    matches!(decide(site, Margin::of(depth), band), Ok(Sign::Zero)).then_some(depth)
}
