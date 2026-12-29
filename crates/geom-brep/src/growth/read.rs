//! **What a grown blend is at its final size**: the chord between its
//! contacts and its room before it folds, each the least over every
//! station.

use std::collections::BinaryHeap;

use geom_core::interval::certification::Certification;
use geom_core::{Bounds, Interval, bracket_mid};

use super::support::{Jet, length, square};
use super::tube::{Cell, Layer, jets};
use super::{Reading, Run, V3, Work, greatest, least, middle, point_at};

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
    let sin2 = square(t);
    let h = [a.bend_along(t) / sin2, b.bend_along(t) / sin2];
    (h, a.m.dot(b.m), sin2.sqrt())
}

/// **How far the path at the centre bends toward the arc between the two
/// contacts**, the most over the arc, per metre.
///
/// The directions from the centre to the contacts are `−mᵢ`, so the path's
/// bend has `hᵢ` along them ([`bends_along`]); between them it has its whole
/// length where it points between them, and the larger of the two where it
/// does not.
pub(super) fn bend_toward_the_arc(jets: &[Jet; 2]) -> Interval {
    most_over_the_arc(bends_along(jets))
}

/// The most over the arc of a vector square to the path that has `ha` and
/// `hb` toward the two contacts, beside the cosine and the sine between
/// those.
pub(super) fn most_over_the_arc(
    ([ha, hb], d, sin): ([Interval; 2], Interval, Interval),
) -> Interval {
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
    let fold = least_over(run, chain, (work, NARROWING), |_, x, ()| {
        let bend = bend_toward_the_arc(&jets(&run.pair, x));
        ((Interval::one() - run.size * bend) * run.size, ())
    });
    (chord, fold)
}
