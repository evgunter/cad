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
//! first derivative's larger magnitude, in metres through
//! `metres_per_unit`. It knows nothing of what the piece and the separator
//! are.

use geom_core::{Band, Bounds, Interval, Margin, Real, Sign};

use crate::validate::decide;

/// **The depth, decided within ε**: `first` an enclosure of the first
/// derivative on what is shared, `least_second` the least magnitude of the
/// second derivative over the piece (positive: its sign is decided by the
/// caller), `metres_per_unit` the metres one unit of the function stands
/// for, decided at `site`. The depth in metres where it is decided within
/// the band (`Zero`); `None` where it is not, or where an input is not
/// finite.
// No caller on this branch yet: the first reader to land removes this.
#[cfg_attr(not(test), expect(dead_code))]
pub(crate) fn depth_within(
    site: &'static str,
    first: Interval,
    least_second: f64,
    metres_per_unit: f64,
    band: Band,
) -> Option<Interval> {
    if !(first.is_certified()
        && least_second.is_finite()
        && least_second > 0.0
        && metres_per_unit.is_finite()
        && metres_per_unit >= 0.0)
    {
        return None;
    }
    let r = Interval::from_f64(first.lo().abs().max(first.hi().abs()));
    let depth = r.powi(2) / (Interval::from_f64(least_second) * Interval::from_f64(2.0))
        * Interval::from_f64(metres_per_unit);
    matches!(decide(site, Margin::of(depth), band), Ok(Sign::Zero)).then_some(depth)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod rows {
    use geom_core::{Band, Bounds, Interval, Tol};

    use super::depth_within;

    const SITE: &str = "order_two_rows";

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("a band")
    }

    /// **The depth is `r²/(2b)` in metres, `r` the first derivative's larger
    /// magnitude**, and it is conceded only within the band: a first
    /// derivative whose depth is half the band's zero is within, one whose
    /// depth is twice it is not; the smaller magnitude of a lopsided
    /// enclosure is not the one read; and no depth is read off a second
    /// derivative that is not positive, or a conversion that is not finite.
    /// Red if the square, the halving, the conversion or the larger
    /// magnitude is dropped.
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
        ] {
            assert!(
                depth_within(SITE, point, least, metres, band()).is_none(),
                "{what} reads no depth"
            );
        }
    }
}
