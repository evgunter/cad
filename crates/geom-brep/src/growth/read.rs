//! **What a grown blend is at its final size**: the chord between its
//! contacts and its room before it folds, each the least over every
//! station.

use std::collections::BinaryHeap;

use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Bounds, Dual, DualInterval, Interval, Vec3, bracket_mid};

use super::support::{Jet, length};
use super::tube::{Cell, Layer, Pair, jets};
use super::{Reading, Run, V3, Work, greatest, least, middle, point_at};
use crate::distance_form::whole_bend;

/// A range of one cell's stations, and what is known of the blend over it.
pub(super) type Stations<K> = (usize, (f64, f64), K);

/// How narrow a decided margin is made, as a share of the size, within the
/// halvings its reader allows.
const NARROW: f64 = 1.0 / 64.0;
/// How often a ball's decided margin is halved again: its readings are a
/// few products each.
// work-bound: cap — the margin is told as wide as it then stands, on the side of the band it is shown to be
const NARROWING: u32 = 4_000;

/// A part of the edge still in the running for the least: ordered so that
/// the lowest bound is taken first.
struct Part<K> {
    low: f64,
    cell: usize,
    s: (f64, f64),
    known: K,
}

impl<K> PartialEq for Part<K> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl<K> Eq for Part<K> {}
impl<K> PartialOrd for Part<K> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl<K> Ord for Part<K> {
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        other
            .low
            .total_cmp(&self.low)
            .then_with(|| other.cell.cmp(&self.cell))
            .then_with(|| other.s.0.total_cmp(&self.s.0))
    }
}

/// **The least of `read` over every station of the chain**: the station
/// ranges are halved, the lowest bound first, until the enclosure falls on
/// one side of the band, and then up to `narrowing` times more to give its
/// reader a margin as narrow as the size calls for. `ranges` cover the
/// edge's own stretch of the chain ([`Layer::spans`]), and the least is over
/// that and every size the chain covers. `read` takes a range of stations,
/// their centres, and what is known over a range that holds them, and says
/// what is known over them.
pub(super) fn least_over<K: Clone>(
    run: &Run,
    (chain, ranges): (&Layer, &[Stations<K>]),
    (work, mut narrowing): (&mut Work, u32),
    read: impl Fn((&Cell, Interval), V3, &K) -> (Interval, K),
) -> Reading {
    let mut heap = BinaryHeap::new();
    let (mut most, mut place) = (f64::INFINITY, chain.top.start.place());
    let mut push = |heap: &mut BinaryHeap<Part<K>>, i: usize, s: (f64, f64), known: &K| {
        let cell = &chain.cells[i];
        let q = cell.offsets(chain.radii);
        let mid = bracket_mid(s);
        let (one, whole) = (Interval::point(mid), Interval::from_bounds(s.0, s.1));
        let thin = cell.over(&run.pair, one, q);
        let high = greatest(read((cell, one), thin, known).0);
        if high < most {
            (most, place) = (high, thin);
        }
        let all = cell.over(&run.pair, whole, q);
        let (all, known) = read((cell, whole), all, known);
        heap.push(Part {
            low: least(all),
            cell: i,
            s,
            known,
        });
        most
    };
    let mut most = f64::INFINITY;
    for (i, s, known) in ranges {
        most = push(&mut heap, *i, *s, known);
    }
    let (zero, clear) = (run.band.zero(), run.band.escalate());
    let near = NARROW * greatest(run.size);
    let mut low = f64::NEG_INFINITY;
    while let Some(part) = heap.pop() {
        // Halving a part only narrows what it can be, so a bound once shown
        // stays shown.
        low = low.max(part.low);
        let decided = low > clear || most < -clear || (low > -zero && most < zero);
        let (a, b) = part.s;
        let mid = bracket_mid((a, b));
        // One side of the band is enough to decide on; the width past it
        // is for the reader of the margin.
        if (decided && (most - low <= near || narrowing == 0))
            || !(a < mid && mid < b)
            || !work.spend()
        {
            break;
        }
        narrowing -= u32::from(decided);
        for s in [(a, mid), (mid, b)] {
            most = push(&mut heap, part.cell, s, &part.known);
        }
    }
    Reading {
        least: if low <= most {
            Interval::from_bounds(low, most)
        } else {
            <Interval as Certification>::refused()
        },
        at: point_at(middle(place)),
    }
}

/// `[lo, hi]` holding the larger of `a` and `b`.
pub(super) fn larger(a: Interval, b: Interval) -> Interval {
    match (a.ends(), b.ends()) {
        (Some(x), Some(y)) if a.is_certified() && b.is_certified() => {
            Interval::from_bounds(x.lo().max(y.lo()), x.hi().max(y.hi()))
        }
        _ => <Interval as Certification>::refused(),
    }
}

/// **The two distances' second derivatives along the path** through `jets`,
/// beside the cosine and the sine of the angle between their slopes. The
/// path's own bend `k`, a vector square to it, has `k·mᵢ = −hᵢ`: along the
/// path no distance changes against the other.
pub(super) fn bends_along(jets: &[Jet; 2]) -> ([Interval; 2], Interval, Interval) {
    let [a, b] = jets;
    let t = a.m.cross(b.m);
    let sin2 = t.norm_squared();
    let h = [a.bend_along(t) / sin2, b.bend_along(t) / sin2];
    (h, a.m.dot(b.m), sin2.sqrt())
}

/// The most over the arc between the two contacts of a vector square to the
/// path that has `ha` and `hb` toward them, beside the cosine and the sine
/// between those.
///
/// Between the contacts it has its whole length where it points between
/// them, and the larger of the two where it does not.
fn most_over_the_arc(([ha, hb], d, sin): ([Interval; 2], Interval, Interval)) -> Interval {
    let ends = larger(ha, hb);
    let (from_a, from_b) = (ha - d * hb, hb - d * ha);
    if greatest(from_a) < 0.0 || greatest(from_b) < 0.0 {
        return ends;
    }
    // Its square is a sum of two, and so is never read as less than nothing.
    let whole = ((from_a / sin).sqr() + hb.sqr()).sqrt();
    if least(from_a) > 0.0 && least(from_b) > 0.0 {
        whole
    } else {
        // Whichever case a station is, its bend is one of the two, and the
        // whole length is never the lesser.
        Interval::from_bounds(least(ends), greatest(whole).max(greatest(ends)))
    }
}

/// How far the band is turned back on itself over a range of stations and
/// sizes ([`turned`]).
pub(super) struct Turned {
    /// The most over the arc: the band folds where it is one.
    pub(super) most: Interval,
    /// Which of the two ranges leaves more of it unknown, by its first
    /// order: the stations'. `None` where that is not to be had.
    pub(super) by_station: Option<bool>,
}

/// **The size times the most, over the arc between the two contacts, that
/// the path bends toward it**, over the `stations` of `cell` at the sizes
/// `size`, with `x` the centres there and `jets` the supports' at them.
///
/// The directions from the centre to the contacts are `−mᵢ`, so the path's
/// bend has `hᵢ` along them ([`bends_along`]). No `size·hᵢ` is more than its
/// support has at the size ([`Support::bends_away_at_most`]), so only
/// between the contacts can the band fold.
///
/// Where the ranges do not show it under one, it is read again to first
/// order ([`first_order`]).
///
/// [`Support::bends_away_at_most`]: super::support::Support::bends_away_at_most
pub(super) fn turned(
    pair: &Pair,
    (cell, stations): (&Cell, Interval),
    size: Interval,
    (x, jets): (V3, &[Jet; 2]),
) -> Turned {
    let (bends, cos, sin) = bends_along(jets);
    let share = |i: usize| {
        let read = size * bends[i];
        match pair[i].bends_away_at_most(size, x) {
            Some(most) => read.clamped_to(f64::MIN, most),
            None => read,
        }
    };
    let most = most_over_the_arc(([share(0), share(1)], cos, sin));
    if greatest(most) < 1.0 {
        return Turned {
            most,
            by_station: None,
        };
    }
    let Some((whole, by_station)) = first_order(pair, (cell, stations), size, (x, jets)) else {
        return Turned {
            most,
            by_station: None,
        };
    };
    // The whole length is never less than the most over the arc.
    let high = greatest(most).min(greatest(whole.clamped_to(0.0, f64::MAX).sqrt()));
    Turned {
        most: if least(most) <= high {
            Interval::from_bounds(least(most), high)
        } else {
            most
        },
        by_station: Some(by_station),
    }
}

/// **The square of the size times the whole of the path's bend**, by its
/// first order over the ranges: its value at their middle, and its
/// derivatives over them times how far they reach from there. Its error goes
/// with the square of the ranges' width, where that of its formula goes with
/// the width. Beside it, whether the stations' range leaves more of it
/// unknown than the sizes'.
pub(super) fn first_order(
    pair: &Pair,
    (cell, stations): (&Cell, Interval),
    size: Interval,
    (x, jets_over): (V3, &[Jet; 2]),
) -> Option<(Interval, bool)> {
    let mid = |x: Interval| x.is_certified().then(|| Interval::point(middle_of(x)));
    let (s0, size0) = (mid(stations)?, mid(size)?);
    let still = DualInterval::constant;
    let at = cell.over(pair, s0, cell.offsets(size0));
    let bent = |x: Vec3<DualInterval>, size: DualInterval| {
        whole_bend([0, 1].map(|i: usize| pair[i].jet_moved(x)), size)
    };
    let value = bent(at.map(still), still(size0)).value;
    let [by_s, by_size] = cell.ways(jets_over);
    let slope = |way: V3, grows: Interval| {
        let x = Vec3::new(
            Dual::new(x.x, way.x),
            Dual::new(x.y, way.y),
            Dual::new(x.z, way.z),
        );
        bent(x, Dual::new(size, grows)).deriv
    };
    let off = [
        slope(by_s, Interval::zero()) * (stations - s0),
        slope(by_size, Interval::one()) * (size - size0),
    ];
    let whole = value + off[0] + off[1];
    whole
        .is_certified()
        .then(|| (whole, off[0].width() >= off[1].width()))
}

/// The ball's chord and its room before it folds.
pub(super) fn ball(run: &Run, chain: &Layer, work: &mut Work) -> (Reading, Reading) {
    let whole: Vec<Stations<()>> = chain
        .spans
        .iter()
        .enumerate()
        .filter_map(|(i, span)| Some((i, span.outer()?, ())))
        .collect();
    let chain = (chain, whole.as_slice());
    let chord = least_over(run, chain, (work, NARROWING), |_, x, ()| {
        let [a, b] = jets(&run.pair, x);
        (length(a.m - b.m) * run.size, ())
    });
    let fold = least_over(run, chain, (work, NARROWING), |on, x, ()| {
        let turned = turned(&run.pair, on, run.size, (x, &jets(&run.pair, x)));
        ((Interval::one() - turned.most) * run.size, ())
    });
    (chord, fold)
}
