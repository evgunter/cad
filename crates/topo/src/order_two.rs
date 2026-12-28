//! **The depth read beside a tangent contact** (`docs/DESIGN.md`
//! `[topology.tiers]`: where two cells leave what they share along one
//! tangent ray, the parting is read one order up, and how deep the two could
//! cross beside the contact, for the rate the first order leaves there, is
//! bounded as a distance and decided within ε, a crossing the proof
//! concedes).
//!
//! A function vanishes on what is shared, where its first derivative is zero
//! but for the stored data's rounding. With `s` the distance from the shared point
//! along the piece and `b` the least magnitude of its second derivative over
//! the piece, whose sign the caller reads, Taylor's theorem puts the function
//! at `s` at least `r·s + b·s²/2` past its value at the point, on the second
//! derivative's side, for a first derivative `r` there. Its least over
//! `s ≥ 0` is `−r²/(2b)` for an `r` against the second derivative, and zero
//! for one toward it. The depth is that, in metres through
//! `metres_per_unit`. What `r` is, is the caller's: [`depth_within`] takes the
//! first derivative's larger magnitude, whichever way it runs, and
//! [`depth`] the rate against the bend that it is given (the quadric between
//! two spline faces, `injective/quadric.rs`). The bound holds for any first
//! derivative, and one that is no rounding reads a depth past ε. Neither
//! knows what the piece and the function are.

use geom_core::interval::certified_lo;
use geom_core::{Band, Bounds, Interval, Margin, Real, Sign};

use crate::validate::decide;

/// **The depth, decided within ε**, at `site`: the depth in metres where it
/// is decided within the band (`Zero`); `None` where it is not, or where an
/// input is not finite and positive.
///
/// What the caller supplies, and this function does not check:
/// - `first` encloses the first derivative at what is shared itself, read by
///   its size: it need not hold zero, since at a point scalar the rounding of
///   a zero has a sign. It is a point read at a shared point, or, where the shared point
///   is a chart's collapsed side blown up into a line
///   (`crate::injective`'s `parted_at_collapse_two`), its hull over the
///   piece's reach along that line, every point of which is the shared
///   point;
/// - `least_second` is the least magnitude of the second derivative over the
///   whole piece from that point, its sign decided by the caller;
/// - `metres_per_unit` is an upper bound on the metres one unit of the
///   function stands for over the piece (a chart's speed along it): a lower
///   one would concede a depth the body does not have. A speed that is not
///   positive reads no depth, so a degenerate chart concedes nothing.
pub(crate) fn depth_within<N: geom_core::decision::Names>(
    site: N,
    first: Interval,
    least_second: f64,
    metres_per_unit: f64,
    band: Band,
) -> Option<Interval> {
    let depth = depth(first.ends()?.mag(), least_second, metres_per_unit)?;
    matches!(decide(site, Margin::of(depth), band), Ok(Sign::Zero)).then_some(depth)
}

/// **How far a function falls short of zero past what is shared, at most**:
/// `r²/(2b)` in metres, the greatest `s ≥ 0` can make `r·s − b·s²/2`, for a
/// rate against the bend of size `r`, read and not decided. Zero for a rate
/// of zero. `None` where an input is not finite, `r` is negative, or
/// `least_second` or `metres_per_unit` ([`depth_within`]) is not positive.
pub(crate) fn depth(rate: f64, least_second: f64, metres_per_unit: f64) -> Option<Interval> {
    if !(rate.is_finite()
        && rate >= 0.0
        && least_second.is_finite()
        && least_second > 0.0
        && metres_per_unit.is_finite()
        && metres_per_unit > 0.0)
    {
        return None;
    }
    let point = |x: f64| Interval::from_bounds(x, x);
    Some(point(rate).powi(2) / (point(least_second) * point(2.0)) * point(metres_per_unit))
}

/// **Whether a function tangent to zero at what is shared bends to its
/// positive side**: its second derivative `bend` over the piece decided
/// positive off its enclosure, at the first of `sites`, and the depth its
/// first derivative `first` there could carry it past zero decided within ε,
/// at the second ([`depth_within`], whose contract the rest is).
///
/// The first derivative is read by its size, whichever way it points, so no
/// caller asks first whether it holds zero. One decided to the positive side
/// is conceded its depth here too, which it does not need: a caller that
/// signs it at order one asks this only where that fails.
pub(crate) fn bends_past<N: geom_core::decision::Names>(
    sites: (N, N),
    first: Interval,
    bend: Interval,
    metres_per_unit: f64,
    band: Band,
) -> bool {
    bends_past_by(sites, first, bend, metres_per_unit, band).is_some()
}

/// [`bends_past`], and the depth conceded, for a caller that concedes more
/// at the same points and decides the sum.
pub(crate) fn bends_past_by<N: geom_core::decision::Names>(
    sites: (N, N),
    first: Interval,
    bend: Interval,
    metres_per_unit: f64,
    band: Band,
) -> Option<Interval> {
    let up = decide(sites.0, Margin::sign_of(bend), Band::enclosure_sign());
    if !matches!(up, Ok(Sign::Positive)) {
        return None;
    }
    depth_within(sites.1, first, certified_lo(bend), metres_per_unit, band)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod rows {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Tol};

    use super::depth_within;

    const SITE: geom_core::test_support::StandIn = geom_core::test_support::StandIn::Reading;

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("a band")
    }

    /// **The depth is `r²/(2b)` in metres, `r` the first derivative's larger
    /// magnitude**, and it is conceded only within the band: a first
    /// derivative whose depth is half the band's zero is within, one whose
    /// depth is twice it is not; the smaller magnitude of a lopsided
    /// enclosure is not the one read; and no depth is read off a second
    /// derivative that is not positive, or a conversion that is not finite
    /// and positive (a zero speed would concede any depth). Red if the
    /// square, the halving, the conversion or the larger magnitude is
    /// dropped, or a zero speed admitted.
    #[test]
    fn the_depth_is_the_squared_rate_over_twice_the_least_bend_within_the_band() {
        let z = band().zero();
        let (b, m) = (0.25, 4.0);
        // depth = r²/(2b)·m = 8·r², so r = √(depth/8).
        let r_at = |depth: f64| (depth / 8.0).sqrt();
        let within = r_at(0.5 * z);
        let got = depth_within(
            SITE,
            Interval::from_bounds(-0.1 * within, within),
            b,
            m,
            band(),
        )
        .expect("half the band's zero is within it");
        assert!(
            got.lo() <= 0.5 * z && 0.5 * z <= got.hi() && got.hi() - got.lo() <= 1e-12 * z,
            "the depth {got:?} is r²/(2b)·m = {}",
            0.5 * z
        );
        let past = r_at(2.0 * z);
        for (what, first) in [
            ("its upper end", Interval::from_bounds(-0.1 * past, past)),
            ("its lower end", Interval::from_bounds(-past, 0.1 * past)),
        ] {
            assert!(
                depth_within(SITE, first, b, m, band()).is_none(),
                "twice the band's zero, the larger magnitude at {what}, is past it"
            );
        }
        let point = Interval::from_bounds(-within, within);
        for (what, least, metres) in [
            ("a zero bend", 0.0, m),
            ("a negative bend", -b, m),
            ("an infinite conversion", b, f64::INFINITY),
            ("a zero conversion", b, 0.0),
            ("a negative conversion", b, -m),
        ] {
            assert!(
                depth_within(SITE, point, least, metres, band()).is_none(),
                "{what} reads no depth"
            );
        }
    }
}
