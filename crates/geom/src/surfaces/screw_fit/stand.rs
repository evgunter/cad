//! **How far a screw's wall keeps from its axis**, from its flat section.
//!
//! Every row of the wall is the section turned, so how near the axis the
//! section comes and how far from it the section reaches are the whole
//! wall's, whatever the turns.

use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::{Interval, Real, bracket_mid};

use super::measure::{at, derived};
use super::{DEGREE, ScrewNet, piece_series, point, points};

/// Into how many equal parts a span of the section is cut to read how near
/// the axis it comes.
// work-bound: unspendable — every part is read, and how tight the radii are turns on how many
const PARTS: u32 = 8;

/// Between which distances from the axis a screw's wall lies, in metres
/// ([`ScrewNet::radii`]).
#[derive(Clone, Copy, Debug)]
pub struct WallRadii {
    /// No point of the stored wall is nearer the axis than this.
    pub near: f64,
    /// None is farther from it than this.
    pub far: f64,
}

impl ScrewNet {
    /// **Between which distances from the axis the stored wall lies**,
    /// both certified: over the section's spans, by what the turn's spline
    /// is off a turn, what a stored pole is off the product, and what the
    /// frame's numbers are off square. `None` where a number that it needs
    /// is not finite.
    #[must_use]
    pub fn radii(&self) -> Option<WallRadii> {
        *self.radii.get_or_init(|| self.read_radii())
    }

    /// [`Self::radii`]'s answer, read off the section.
    fn read_radii(&self) -> Option<WallRadii> {
        let (p, knots) = (DEGREE, self.knots());
        let held = points(&knots);
        let (mut near, mut far) = (f64::INFINITY, 0.0_f64);
        for k in p..knots.len() - p - 1 {
            let mid = point(bracket_mid((knots[k], knots[k + 1])));
            let c = piece_series(&held, k, &self.section[k - p..=k], mid);
            let d = derived(&c);
            let step = (held[k + 1] - held[k]) / Interval::integer(PARTS);
            for i in 0..PARTS {
                let from = held[k] - mid + step * Interval::integer(i);
                let over = from + step * Interval::from_bounds(0.0, 1.0);
                // The square about the part's middle, whose slope `2·q·q'`
                // is nearly nothing where the section runs round the axis.
                let (q, slope) = (at(&c, over), at(&d, over));
                let rate = q.0 * slope.0 + q.1 * slope.1;
                let half = step * Interval::from_bounds(-1.0, 1.0);
                let m = at(&c, from + step / point(2.0));
                let r = (m.0.powi(2) + m.1.powi(2) + rate * half)
                    .max(Interval::zero())
                    .sqrt();
                near = min_bound(near, certified_lo(r));
                far = max_bound(far, certified_hi(r));
            }
        }
        // The section's coordinates are in a frame that is square only as
        // far as its numbers are.
        let turn = self.turn().square_range.sqrt();
        let (off, skew, one) = (point(self.net_sup), point(self.skew), point(1.0));
        let near = certified_lo((point(near) * turn - off) / (one + skew)).max(0.0);
        let far = certified_hi((point(far) * turn + off) / (one - skew));
        (near.is_finite() && far.is_finite()).then_some(WallRadii { near, far })
    }

    /// The most that a point of the stored wall is off the height that its
    /// row stands at, in metres.
    #[must_use]
    pub fn height_slack(&self) -> f64 {
        self.net_sup
    }

    /// Where the chart ends along the screw: the row there stands at the
    /// screw's whole rise, and a row's height is in proportion.
    #[must_use]
    pub fn chart_end(&self) -> f64 {
        let (spans, step) = self.spans();
        super::int(spans) * step
    }
}
