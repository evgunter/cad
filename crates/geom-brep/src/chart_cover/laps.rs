//! **A closed channel's laps, and an image's pieces between its seams.**
//!
//! A spline chart closed in a channel is its knot rectangle repeated along
//! that channel, one **lap** per copy, joined at its **seam lines** (C4).
//! [`Laps`] is the one numbering of them, in `f64` (structure, C6): which
//! lap holds a coordinate, that coordinate in the knot domain, and each seam
//! line's value, the domain's own ends among them to the bit.
//!
//! Its readers:
//!
//! - the wall's image of a carrier ([`crate::carrier_image`]), whose foot
//!   path is followed lap by lap;
//! - limb 3 ([`crate::ssi::certify`]), whose tube is read over the wall's
//!   own cells, inside the knot rectangle: an image that crosses a seam is
//!   cut there and each piece laid in its own lap ([`between_seams`]);
//! - the edge lanes' transversality sweep, which reads the wall's partials
//!   at the image's chart points ([`named`]);
//! - a station in the cover read on the stored chart
//!   ([`crate::eval_at_in_cover`], by [`named`]);
//! - a net repeated past its seam, and the laps a face touches
//!   ([`super::repeated`]);
//! - [`super::by_lap`], which numbers the ends of a coordinate's enclosure.

use geom::{NurbsCurve2, NurbsSurface};
use geom_core::interval::{certified_hi, max_bound, middle_of as mid};
use geom_core::{Band, Bounds, CertifiedBounds, Decide, Point2, Sign};

use crate::carrier_image::IMAGE_MISS;
use crate::pcurve_cache::PlacementRead;
use crate::ssi::{ChartAxis, SsiError};

/// The laps of one closed channel of a chart (module docs).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Laps {
    lo: f64,
    hi: f64,
    /// How far apart the chart's two boundary rows stand at the seam, in
    /// metres, at most ([`crate::pcurve_cache::sides_apart`]).
    pub(crate) gap: f64,
}

impl Laps {
    /// The value of seam line `n`: the domain's low end at `0`, its high end
    /// at `1`, each to the bit.
    pub(crate) fn line(self, n: i32) -> f64 {
        line((self.lo, self.hi), n)
    }

    /// The lap holding `x`: the one between lines `n` and `n + 1`, a seam
    /// line itself in the lap above it. Zero for what is no number.
    pub(crate) fn lap(self, x: f64) -> i32 {
        lap((self.lo, self.hi), x)
    }

    /// `x` of lap `n` in the knot domain, put on it where it stands past.
    pub(crate) fn base(self, x: f64, n: i32) -> f64 {
        if n == 0 {
            return x.clamp(self.lo, self.hi);
        }
        (self.lo + (x - self.line(n))).clamp(self.lo, self.hi)
    }

    /// The domain's coordinate `x` in lap `n`; the domain's ends are that
    /// lap's two lines.
    pub(crate) fn lifted(self, x: f64, n: i32) -> f64 {
        if x == self.lo {
            self.line(n)
        } else if x == self.hi {
            self.line(n + 1)
        } else if n == 0 {
            x
        } else {
            self.line(n) + (x - self.lo)
        }
    }

    /// `x` moved `n` laps on, a seam line to a seam line.
    pub(crate) fn moved(self, x: f64, n: i32) -> f64 {
        if n == 0 {
            return x;
        }
        let at = self.lap(x);
        if x == self.line(at) {
            self.line(at + n)
        } else {
            self.line(at + n) + (x - self.line(at))
        }
    }
}

/// [`Laps::line`] of the domain `(lo, hi)`.
fn line((lo, hi): (f64, f64), n: i32) -> f64 {
    match n {
        0 => lo,
        1 => hi,
        _ => lo + f64::from(n) * (hi - lo),
    }
}

/// [`Laps::lap`] of the domain `(lo, hi)`, for a reader that has decided the
/// closing and reads no seam's gap ([`super::by_lap`]).
pub(super) fn lap((lo, hi): (f64, f64), x: f64) -> i32 {
    #[allow(clippy::cast_possible_truncation)]
    let n = ((x - lo) / (hi - lo)).floor() as i32;
    // The quotient is rounded; the lines are what holds `x`.
    if x < line((lo, hi), n) {
        n - 1
    } else if x >= line((lo, hi), n + 1) {
        n + 1
    } else {
        n
    }
}

/// How near an end of a closed channel's domain, as a share of it, an image
/// is said to stand at it ([`NetClosure::stand`], D9). The two copies of one
/// image are each at an end to a rounding, so any share under a half tells
/// them apart. An image whose middle is at the share itself may be said
/// apart over a box and at its member, which refuses and certifies nothing.
const AT_AN_END: f64 = 1.0 / 64.0;

/// **Which channels of a chart its net closes in**, `[u, v]`
/// ([`crate::spline_net_closes`]): asked of both, whatever an image does in
/// them. Whether an image leaves the knot rectangle can turn on a rounding,
/// or on how wide its enclosure is, and a box and its member then ask apart.
#[derive(Clone, Copy, Debug)]
pub(crate) struct NetClosure([bool; 2]);

impl NetClosure {
    /// The closure of `chart`, decided at `band`.
    pub(crate) fn of<T: Decide>(chart: &NurbsSurface<T>, band: Band) -> Self {
        Self([ChartAxis::U, ChartAxis::V].map(|axis| crate::spline_net_closes(chart, axis, band)))
    }

    /// [`Self::of`] the net of `surface`; none on a chart that has no net.
    pub(crate) fn of_surface<T: Decide>(surface: &geom::Surface<T>, band: Band) -> Self {
        let net = surface.spline_chart();
        net.map_or(Self([false; 2]), |net| Self::of(net, band))
    }

    /// Whether it closes in `axis`.
    pub(crate) fn along(self, axis: ChartAxis) -> bool {
        match axis {
            ChartAxis::U => self.0[0],
            ChartAxis::V => self.0[1],
        }
    }

    /// **Records which end of each closed channel's domain `image` stands
    /// at**, over `span`: the first, the last, or neither
    /// ([`PlacementRead::ImageAtU`], [`PlacementRead::ImageAtV`]).
    ///
    /// Along a seam the wall has two images of one curve, a lap apart, and
    /// both certify. Which is built is the search's, and can turn on a
    /// rounding, so it is an answer of its own: a box whose image is on one
    /// line and a member whose image is on the other do not record alike.
    ///
    /// The image is read at its middle, which its placed copy has in the
    /// domain. Two copies there a whole lap apart are at its two ends, so
    /// near an end is near enough ([`AT_AN_END`]). Every image on a closed
    /// channel has the one verdict, whichever it is.
    // bounds: edge-lane — an image's chart point named by the seam line it is at, read at its middle,
    // as structure; the closure is the one rule's
    pub(crate) fn stand<T>(
        self,
        chart: &NurbsSurface<T>,
        image: &NurbsCurve2<T>,
        (t0, t1): (f64, f64),
    ) where
        T: Decide + Bounds + geom_core::CertifiedEnclosure,
    {
        let at = image.eval_at(geom::mid_param(t0, t1));
        let at = at.map(|x| x.middle().unwrap_or(f64::NAN));
        for (axis, name) in [
            (ChartAxis::U, PlacementRead::ImageAtU),
            (ChartAxis::V, PlacementRead::ImageAtV),
        ] {
            if !self.along(axis) {
                continue;
            }
            let (lo, hi) = rectangle(chart, axis);
            let (x, near) = (along(at, axis), AT_AN_END * (hi - lo));
            let end = if x <= lo + near {
                Sign::Negative
            } else if x >= hi - near {
                Sign::Positive
            } else {
                Sign::Zero
            };
            geom_core::k_stats::answered(name, end);
        }
    }

    /// The laps of the channel `axis` ([`laps`]).
    // bounds: edge-lane — `laps`' own, its closure in hand
    fn laps<T: Decide + Bounds>(self, chart: &NurbsSurface<T>, axis: ChartAxis) -> Option<Laps> {
        if self.along(axis) {
            laps_of_closed(chart, axis)
        } else {
            None
        }
    }
}

/// **The laps of `chart`'s channel `axis`**, `None` where the net does not
/// close in it ([`crate::spline_net_closes`]) or its gap does not certify.
// bounds: edge-lane — the wall's image of a carrier and limb 3 in the chart's cover: a channel's
// domain read at its middles, as structure, and its seam's gap at its upper end, which is charged;
// the closure is the one rule's
pub(crate) fn laps<T: Decide + Bounds>(
    chart: &NurbsSurface<T>,
    axis: ChartAxis,
    band: Band,
) -> Option<Laps> {
    if !crate::spline_net_closes(chart, axis, band) {
        return None;
    }
    laps_of_closed(chart, axis)
}

/// [`laps`] of a channel decided closed.
// bounds: edge-lane — `laps`' own, its closure in hand
fn laps_of_closed<T: Decide + Bounds>(chart: &NurbsSurface<T>, axis: ChartAxis) -> Option<Laps> {
    let (lo, hi) = rectangle(chart, axis);
    let gap = crate::pcurve_cache::sides_apart(chart, axis)?
        .into_iter()
        .map(|apart| Some(apart.ends()?.hi()))
        .try_fold(0.0_f64, |gap, at| Some(gap.max(at?)))?;
    Some(Laps { lo, hi, gap })
}

/// **Chart points of `chart`'s cover, named in its knot domain**: each past
/// a side the net closes across moved whole laps, and every other left as
/// it is. Whether a channel closes is asked only where one leaves it.
// bounds: edge-lane — an image's chart points at the edge lanes' schedule, named in the domain; the
// closure is the one rule's
pub(crate) fn named<T: Decide + Bounds>(
    chart: &NurbsSurface<T>,
    mut points: Vec<Point2<f64>>,
    band: Band,
) -> Vec<Point2<f64>> {
    for axis in [ChartAxis::U, ChartAxis::V] {
        let (lo, hi) = rectangle(chart, axis);
        let outside = |p: &Point2<f64>| !(lo..=hi).contains(&along(*p, axis));
        if !points.iter().any(outside) {
            continue;
        }
        let Some(laps) = laps(chart, axis, band) else {
            continue;
        };
        for p in points.iter_mut().filter(|p| outside(p)) {
            let x = along(*p, axis);
            let x = laps.base(x, laps.lap(x));
            *p = match axis {
                ChartAxis::U => Point2::new(x, p.y),
                ChartAxis::V => Point2::new(p.x, x),
            };
        }
    }
    points
}

/// The knot domain of `chart`'s channel `axis`, as the chart holds it.
fn domain<T: Decide>(chart: &NurbsSurface<T>, axis: ChartAxis) -> (T, T) {
    match axis {
        ChartAxis::U => chart.knot_values_u().domain(),
        ChartAxis::V => chart.knot_values_v().domain(),
    }
}

// bounds: edge-lane — a channel's knot domain at its ends' middles, as structure; decides nothing
fn rectangle<T: Decide + Bounds>(chart: &NurbsSurface<T>, axis: ChartAxis) -> (f64, f64) {
    let (lo, hi) = domain(chart, axis);
    (mid(lo), mid(hi))
}

/// How many times an image's spans are halved to bring its control net
/// within a lap its curve is read to stay in (D9).
// work-bound: construction — a branch between known ends is marched in place of the carrier whose image is not laid, or a later seed gives it; everywhere else it refuses
const LAY_ROUNDS: u32 = 6;

/// The most pieces an image is cut into (D9): more is no edge's image.
// work-bound: construction — as `LAY_ROUNDS`: the marched branch or a later seed's carrier, or a refusal
const LAY_PIECES: usize = 64;

/// How finely each span of an image is read for where it leaves a lap.
// work-bound: unspendable — every reading is taken, and where an image is found to leave its lap turns on how many
const LAY_READS: u32 = 8;

/// How near a knot of the image, as a fraction of its domain, a cut is that
/// knot's: two knots a rounding apart leave a span with no direction.
const LAY_SNAP: f64 = 1e-12;

/// One channel an image is laid in laps along.
struct Channel<T> {
    image: usize,
    axis: ChartAxis,
    laps: Laps,
    /// The channel's knot domain, as the chart holds it.
    domain: (T, T),
    /// The chart's metres per unit of the channel, at most.
    arm: f64,
}

/// A coordinate of a chart point.
fn along<T: Decide>(p: Point2<T>, axis: ChartAxis) -> T {
    match axis {
        ChartAxis::U => p.x,
        ChartAxis::V => p.y,
    }
}

/// The image's coordinate at `t`, its enclosure's middle; `NaN` where it
/// does not read.
// bounds: edge-lane — the M7-8 / C2 precedent, retroactive Ev review: an image's coordinate read at its middle, where
// a cut is looked for; decides nothing
fn coordinate<T: Decide + CertifiedBounds>(image: &NurbsCurve2<T>, axis: ChartAxis, t: f64) -> f64 {
    image
        .span_at(t)
        .map_or(f64::NAN, |s| mid(along(s.eval_in_span_at(t), axis)))
}

// bounds: edge-lane — the M7-8 / C2 precedent, retroactive Ev review: a net's reach past its lap, and a seam
// line's crossing by halving, both read at middles; a cut of the region a proof is asked over
impl<T: Decide + CertifiedBounds> Channel<T> {
    /// The lap the image's middle is in, and how far its control net stands
    /// past that lap's low and high lines, in metres: `NaN` where any of it
    /// does not read.
    fn past(&self, image: &NurbsCurve2<T>) -> (i32, [f64; 2]) {
        let (a, b) = image.domain();
        let n = self
            .laps
            .lap(coordinate(image, self.axis, geom::mid_param(a, b)));
        let (low, high) = (self.laps.line(n), self.laps.line(n + 1));
        let past = image.control().iter().fold([0.0_f64; 2], |[l, h], p| {
            let x = mid(along(*p, self.axis));
            [max_bound(l, low - x), max_bound(h, x - high)]
        });
        (n, past.map(|x| x * self.arm))
    }

    /// Where the image crosses the low (`false`) or high line of lap `n`,
    /// strictly inside its domain: halved to between two reads on either
    /// side, and the image's own knot where one stands there.
    fn crossing(&self, image: &NurbsCurve2<T>, (n, high): (i32, bool)) -> Option<f64> {
        let line = self.laps.line(n + i32::from(high));
        let beyond = |t: f64| {
            let x = coordinate(image, self.axis, t);
            if high { x > line } else { x < line }
        };
        let knots: Vec<f64> = image.knot_values().breakpoints().map(mid).collect();
        let mut reads = knots.clone();
        let (first, last) = (*reads.first()?, *reads.last()?);
        let spans: Vec<(f64, f64)> = reads.windows(2).map(|w| (w[0], w[1])).collect();
        for (a, b) in spans {
            reads.extend((1..LAY_READS).map(|i| a + (b - a) * f64::from(i) / f64::from(LAY_READS)));
        }
        reads.sort_by(f64::total_cmp);
        let pair = reads.windows(2).find(|w| beyond(w[0]) != beyond(w[1]))?;
        let (mut near, mut far) = (pair[0], pair[1]);
        let side = beyond(near);
        loop {
            let t = geom::mid_param(near, far);
            if !(near < t && t < far) {
                break;
            }
            if beyond(t) == side {
                near = t;
            } else {
                far = t;
            }
        }
        // The read not beyond the line is the one on it.
        let at = if side { far } else { near };
        let snap = LAY_SNAP * (last - first);
        let at = knots
            .iter()
            .copied()
            .min_by(|x, y| (x - at).abs().total_cmp(&(y - at).abs()))
            .filter(|k| (k - at).abs() <= snap)
            .unwrap_or(at);
        (first < at && at < last).then_some(at)
    }
}

/// An image with a knot at the middle of each of its spans: the same curve,
/// its control net nearer it.
// bounds: edge-lane — the M7-8 / C2 precedent, retroactive Ev review: where a net is refined, read at its
// knots' middles; the curve is the same and nothing is decided
fn halved<T: Decide + CertifiedBounds>(image: &NurbsCurve2<T>) -> Option<NurbsCurve2<T>> {
    let knots: Vec<f64> = image.knot_values().breakpoints().map(mid).collect();
    let middles: Vec<f64> = knots
        .windows(2)
        .map(|w| geom::mid_param(w[0], w[1]))
        .collect();
    image.refine_knots(&middles).ok()
}

/// An edge's images, one per chart, over one stretch of its carrier.
pub(crate) type Laid<T, const N: usize> = [NurbsCurve2<T>; N];

/// **Images of one carrier, cut where any of them crosses a seam of its
/// chart, and each piece laid in the chart's knot rectangle**: the pieces
/// in the carrier's order, on its own parameter, so consecutive ones share
/// the carrier's point at the cut. `None` where no image leaves its
/// rectangle in a channel its chart closes in, by more than
/// [`IMAGE_MISS`] of the band's zero: it is read as it stands. Each chart
/// comes with its closure, which its reader has asked.
///
/// The pieces name regions, and prove nothing: each stands in its
/// rectangle within that share of the band and rounding, as an image
/// pressed against a side does.
///
/// # Errors
///
/// [`SsiError::UnsupportedCertificate`] for an image that is not cut into
/// [`LAY_PIECES`] pieces each in one lap.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: the pieces limb 3's tube is read over, structure
// taken at middles; every reading the proof rests on is made on the wall's own cells
pub(crate) fn between_seams<T: Decide + CertifiedBounds, const N: usize>(
    images: [(&NurbsSurface<T>, &NurbsCurve2<T>, NetClosure); N],
    band: Band,
) -> Result<Option<Vec<Laid<T, N>>>, SsiError> {
    let within = IMAGE_MISS * band.zero();
    let refused = || SsiError::UnsupportedCertificate {
        what: "the image winds across its chart's seam more often than the uniqueness tube cuts \
               it at",
    };
    let mut channels = Vec::new();
    for (image, (chart, curve, closure)) in images.into_iter().enumerate() {
        for axis in [ChartAxis::U, ChartAxis::V] {
            let (lo, hi) = rectangle(chart, axis);
            let leaves = curve.control().iter().any(|p| {
                // A control that does not read is not known to stay.
                !(lo..=hi).contains(&mid(along(*p, axis)))
            });
            if leaves && let Some(laps) = closure.laps(chart, axis) {
                let (arm_u, arm_v) = chart.stretch_sup();
                let arm = match axis {
                    ChartAxis::U => arm_u.get(),
                    ChartAxis::V => arm_v.get(),
                };
                channels.push(Channel {
                    image,
                    axis,
                    laps,
                    domain: domain(chart, axis),
                    arm: certified_hi(arm),
                });
            }
        }
    }
    let whole = images.map(|(_, curve, _)| curve.clone());
    if channels.iter().all(|c| {
        let (n, past) = c.past(&whole[c.image]);
        n == 0 && past.iter().all(|x| *x <= within)
    }) {
        return Ok(None);
    }
    let mut left = vec![(whole, 0_u32)];
    let mut out: Vec<Laid<T, N>> = Vec::new();
    let search = geom_core::work::Search::open();
    while let Some((piece, rounds)) = left.pop() {
        search.round();
        if out.len() + left.len() >= LAY_PIECES {
            return Err(refused());
        }
        let out_of_lap = channels.iter().find_map(|c| {
            let (n, [low, high]) = c.past(&piece[c.image]);
            // A poisoned reach is past the lap, and finds no crossing.
            (!(low <= within && high <= within)).then_some((c, (n, high > low)))
        });
        let Some((c, side)) = out_of_lap else {
            out.push(laid(piece, &channels));
            continue;
        };
        if let Some(t) = c.crossing(&piece[c.image], side) {
            let mut halves = (Vec::with_capacity(N), Vec::with_capacity(N));
            for image in &piece {
                let (a, b) = image.split_at(t).map_err(|_| refused())?;
                halves.0.push(a);
                halves.1.push(b);
            }
            let whole = |v: Vec<NurbsCurve2<T>>| <[_; N]>::try_from(v).map_err(|_| refused());
            // The later stretch is read last, so `out` is in order.
            left.push((whole(halves.1)?, 0));
            left.push((whole(halves.0)?, 0));
        } else if rounds < LAY_ROUNDS {
            let mut finer = piece;
            finer[c.image] = halved(&finer[c.image]).ok_or_else(refused)?;
            left.push((finer, rounds + 1));
        } else {
            return Err(refused());
        }
    }
    Ok(Some(out))
}

/// A piece with each image moved into its chart's knot rectangle along the
/// channels it is laid in, and put on the rectangle's side where rounding
/// or its share of the band leaves it past.
// bounds: rung3 — M6-2, the SSI rung-3 certificate: a piece's lap read at a middle, its net moved at
// the caller's scalar
fn laid<T: Decide + CertifiedBounds, const N: usize>(
    piece: Laid<T, N>,
    channels: &[Channel<T>],
) -> Laid<T, N> {
    let mut piece = piece;
    for c in channels {
        let (n, _) = c.past(&piece[c.image]);
        let (lo, hi) = c.domain;
        let period = geom_core::period::Period::of_domain(lo, hi);
        let base = |x: T| {
            let x = if n == 0 { x } else { period.moved(x, -n) };
            x.max(lo).min(hi)
        };
        piece[c.image] = piece[c.image].map_points(|p| match c.axis {
            ChartAxis::U => Point2::new(base(p.x), p.y),
            ChartAxis::V => Point2::new(p.x, base(p.y)),
        });
    }
    piece
}
