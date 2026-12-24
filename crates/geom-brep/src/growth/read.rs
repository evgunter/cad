//! **What a grown blend is at its final size**: the chord between its
//! contacts and its room before it folds, each the least over every
//! station.

use std::collections::BinaryHeap;

use geom_core::interval::certification::Certification;
use geom_core::{Bounds, Interval};

use super::support::{Jet, length, square};
use super::tube::{Layer, jets};
use super::{Reading, Run, V3, Work, greatest, least, middle, point_at};

/// A part of the edge still in the running for the least: ordered so that
/// the lowest bound is taken first.
struct Part {
    low: f64,
    cell: usize,
    s: (f64, f64),
}

impl PartialEq for Part {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}
impl Eq for Part {}
impl PartialOrd for Part {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Part {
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
/// one side of the band or is as narrow as `size` calls for. `read` takes a
/// range of stations' centres.
pub(super) fn least_over(
    run: &Run,
    chain: &Layer,
    work: &mut Work,
    read: impl Fn(V3, &mut Work) -> Interval,
) -> Reading {
    let q = Interval::zero();
    let mut heap = BinaryHeap::new();
    let (mut most, mut place) = (f64::INFINITY, chain.top.start);
    let mut push = |heap: &mut BinaryHeap<Part>, i: usize, s: (f64, f64), work: &mut Work| {
        let cell = &chain.cells[i];
        let mid = s.0 + 0.5 * (s.1 - s.0);
        let thin = cell.over(&run.pair, Interval::point(mid), q);
        let all = cell.over(&run.pair, Interval::from_bounds(s.0, s.1), q);
        let high = greatest(read(thin, work));
        if high < most {
            (most, place) = (high, thin);
        }
        let low = least(read(all, work));
        heap.push(Part { low, cell: i, s });
        most
    };
    let mut most = f64::INFINITY;
    for (i, cell) in chain.cells.iter().enumerate() {
        most = push(&mut heap, i, (-cell.h, cell.h), work);
    }
    let (zero, clear) = (run.band.zero(), run.band.escalate());
    let near = 1e-3 * greatest(run.size);
    let mut low = f64::NEG_INFINITY;
    while let Some(part) = heap.pop() {
        low = part.low;
        let decided = low > clear || most < -clear || (low > -zero && most < zero);
        let (a, b) = part.s;
        let mid = a + 0.5 * (b - a);
        // One side of the band is enough to decide on; the width past it
        // is for the reader of the margin.
        if (decided && most - low <= near) || !(a < mid && mid < b) || !work.spend() {
            break;
        }
        for s in [(a, mid), (mid, b)] {
            most = push(&mut heap, part.cell, s, work);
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

/// **How far the path at the centre bends toward the arc between the two
/// contacts**, the most over the arc, per metre.
///
/// The path's bend `k` is square to it and changes each distance's slope
/// along it as the support's own bend does: `k·mᵢ = −hᵢ`, with `hᵢ` the
/// distance's second derivative along the path. The directions from the
/// centre to the contacts are `−mᵢ`, so `k` has `hᵢ` along them; between
/// them it has its whole length where it points between them, and the
/// larger of the two where it does not.
pub(super) fn bend_toward_the_arc(jets: &[Jet; 2]) -> Interval {
    let [a, b] = jets;
    let t = a.m.cross(b.m);
    let sin2 = square(t);
    let d = a.m.dot(b.m);
    let (ha, hb) = (a.bend_along(t) / sin2, b.bend_along(t) / sin2);
    let ends = larger(ha, hb);
    let (from_a, from_b) = (ha - d * hb, hb - d * ha);
    if greatest(from_a) < 0.0 || greatest(from_b) < 0.0 {
        return ends;
    }
    let whole = ((ha.sqr() + hb.sqr() - Interval::point(2.0) * d * ha * hb) / sin2).sqrt();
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
    let chord = least_over(run, chain, work, |x, _| {
        let [a, b] = jets(&run.pair, x);
        length(a.m - b.m) * run.size
    });
    let fold = least_over(run, chain, work, |x, _| {
        let bend = bend_toward_the_arc(&jets(&run.pair, x));
        (Interval::one() - run.size * bend) * run.size
    });
    (chord, fold)
}

/// **The edge's own bend**, a vector square to it and one over the radius
/// it turns at long: `k·mᵢ = −hᵢ`, with `hᵢ` the second derivative of each
/// distance along the edge.
pub(super) fn bend_of_the_edge(jets: &[Jet; 2]) -> V3 {
    let [a, b] = jets;
    let t = a.m.cross(b.m);
    let sin2 = square(t);
    let d = a.m.dot(b.m);
    let (ha, hb) = (a.bend_along(t) / sin2, b.bend_along(t) / sin2);
    (a.m * (d * hb - ha) + b.m * (d * ha - hb)) / sin2
}
