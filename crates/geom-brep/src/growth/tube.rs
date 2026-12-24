//! **The ball's centre, enclosed over (station, radius)**: one cell, the
//! chain of cells that covers the edge's path at every radius of a layer,
//! and how one cell's path is shown to run into the next.

use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Bounds, Interval, Vec3, bracket_mid};

use super::support::{Jet, Support};
use super::{V3, Work, greatest, least, lift, middle, spread, within};

/// How far, in cells' half-widths, a chain's next centre stands past the
/// last cell's end: under one, so that the end falls inside the next.
const OVERLAP: f64 = 0.9;
/// A step that passed is tried this much longer.
const LONGER: f64 = 1.6;
/// An open edge's end is carried through a layer in this many steps.
const STEPS: f64 = 8.0;
/// How far past its radii a cell reaches, as a share of them: a cell and
/// the ones above and below it overlap in radius, and do not only touch.
const LAP: f64 = 1.0 / (1u64 << 46) as f64;
/// A step this small a share of the place it is taken at ends a search for
/// a centre: a proposal's, proved afterwards.
const SETTLED: f64 = 1.0 / (1u64 << 50) as f64;
/// A cell shorter than this share of the length asked for is not tried.
const SHORTEST: f64 = 1.0 / (1u64 << 30) as f64;

/// The two supports of one edge.
pub(super) type Pair = [Support; 2];

/// **One cell**: every centre `c + t·s + v·q + n₁·y₁ + n₂·y₂` with `|s| ≤
/// h`, `|q| ≤ q_half`, and `|y| ≤ reach`. For each `(s, q)` the cell holds
/// exactly one `y` at which the ball of radius `rho + q` rests on both
/// supports, and it lies in `y`; the supports' slopes are independent
/// over the whole cell.
#[derive(Clone, Debug)]
pub(super) struct Cell {
    pub(super) c: Vec3<f64>,
    t: Vec3<f64>,
    across: [Vec3<f64>; 2],
    v: Vec3<f64>,
    /// The inverse of the matrix of columns `t`, `across`.
    inverse: [V3; 3],
    pub(super) h: f64,
    pub(super) rho: f64,
    q_half: f64,
    reach: f64,
    y: [Interval; 2],
}

/// **Points of the path, on the cell that carries them**: at the radii
/// `rho + q` of that cell, somewhere in the stations `s`, with `y` their
/// place across them. Read in another cell's coordinates its uncertainty
/// stays along the path, where a box about it would spread it across.
#[derive(Clone, Debug)]
pub(super) struct Spot {
    c: Vec3<f64>,
    t: Vec3<f64>,
    across: [Vec3<f64>; 2],
    v: Vec3<f64>,
    rho: f64,
    s: Interval,
    q: Interval,
    y: [Interval; 2],
}

impl Spot {
    /// A box about them.
    pub(super) fn place(&self) -> V3 {
        lift(self.c)
            + lift(self.t) * self.s
            + lift(self.v) * self.q
            + lift(self.across[0]) * self.y[0]
            + lift(self.across[1]) * self.y[1]
    }
}

/// `[-r, r]`.
fn both(r: f64) -> Interval {
    Interval::from_bounds(-r, r)
}

/// The inverse of the matrix of columns `a`, `b`, `c`, as its rows.
pub(super) fn inverse_of(a: Vec3<f64>, b: Vec3<f64>, c: Vec3<f64>) -> [V3; 3] {
    let (a, b, c) = (lift(a), lift(b), lift(c));
    let det = a.dot(b.cross(c));
    [b.cross(c) / det, c.cross(a) / det, a.cross(b) / det]
}

/// The inverse of a 2×2 matrix, `None` where it is singular.
fn inverse2(m: [[f64; 2]; 2]) -> Option<[[f64; 2]; 2]> {
    crate::krawczyk::inverse(m)
}

/// A centre at which the ball of radius `rho` rests on both supports,
/// found from `x` by Newton's step in the plane of the two slopes: a
/// proposal.
pub(super) fn settled(pair: &Pair, mut x: Vec3<f64>, rho: f64) -> Option<Vec3<f64>> {
    for _ in 0..12 {
        let at = lift(x);
        let m = [0, 1].map(|i| middle(pair[i].jet(at).m));
        let miss = [0, 1].map(|i| rho - middle_of(pair[i].value(at)));
        let d = m[0].dot(m[1]);
        let det = (1.0 - d) * (1.0 + d);
        let step = (m[0] * (miss[0] - d * miss[1]) + m[1] * (miss[1] - d * miss[0])) / det;
        let size = step.norm();
        if !size.is_finite() {
            return None;
        }
        x = x + step;
        if size <= SETTLED * x.norm() {
            break;
        }
    }
    x.x.is_finite().then_some(x)
}

/// The rate at which the centre moves as the ball grows, `v·∇φᵢ = 1` on
/// both supports and `v` square to the path: `(m₁ + m₂)/(1 + m₁·m₂)`.
pub(super) fn rate(jets: &[Jet; 2]) -> V3 {
    let [a, b] = jets;
    (a.m + b.m) / (Interval::one() + a.m.dot(b.m))
}

pub(super) fn jets(pair: &Pair, x: V3) -> [Jet; 2] {
    [pair[0].jet(x), pair[1].jet(x)]
}

impl Cell {
    /// The cell about `c`, the path run in the sense `turn` gives `∇φ₁ ×
    /// ∇φ₂`, or `None` where it is not shown to hold one path.
    fn new(
        pair: &Pair,
        c: Vec3<f64>,
        turn: f64,
        h: f64,
        (rho, q_half): (f64, f64),
    ) -> Option<Self> {
        let at = jets(pair, lift(c));
        let m = [middle(at[0].m), middle(at[1].m)];
        let t = (m[0].cross(m[1]) * turn).normalize();
        let first = (m[0] - t * m[0].dot(t)).normalize();
        let second = t.cross(first);
        let v = middle(rate(&at));
        let v = v - t * v.dot(t);
        let mut cell = Self {
            c,
            t,
            across: [first, second],
            v,
            inverse: inverse_of(t, first, second),
            h,
            rho,
            q_half,
            reach: 0.0,
            y: [Interval::zero(); 2],
        };
        let whole = (both(h), both(q_half));
        for _ in 0..4 {
            let y = cell.image(pair, whole, [both(cell.reach); 2])?;
            let need = Certification::mag(y[0]).max(Certification::mag(y[1]));
            if need < cell.reach {
                cell.y = y;
                let x = cell.over(pair, whole.0, whole.1);
                return (pair[0].holds_the_contact(x) && pair[1].holds_the_contact(x))
                    .then_some(cell);
            }
            cell.reach = 1.5 * need + SETTLED * c.norm();
            if !(cell.reach < h + q_half * v.norm() + 1e-3 * h) {
                return None;
            }
        }
        None
    }

    fn at(&self, s: Interval, q: Interval, y: [Interval; 2]) -> V3 {
        lift(self.c)
            + lift(self.t) * s
            + lift(self.v) * q
            + lift(self.across[0]) * y[0]
            + lift(self.across[1]) * y[1]
    }

    /// The path's point at the stations `s` and the radius `rho + q`.
    fn spot(&self, pair: &Pair, s: Interval, q: Interval) -> Spot {
        Spot {
            c: self.c,
            t: self.t,
            across: self.across,
            v: self.v,
            rho: self.rho,
            s,
            q,
            y: self.narrowed(pair, s, q),
        }
    }

    /// The coordinates `(s, y₁, y₂)` of another cell's points, each at its
    /// own radius, and each term taken along this cell's own axes. The
    /// radius, which both cells carry, is charged once.
    fn coordinates_of(&self, x: &Spot) -> [Interval; 3] {
        let up = Interval::point(x.rho) - Interval::point(self.rho);
        let from =
            (lift(x.c) - lift(self.c)) + (lift(x.v) - lift(self.v)) * x.q - lift(self.v) * up;
        self.inverse.map(|row| {
            row.dot(from)
                + row.dot(lift(x.t)) * x.s
                + row.dot(lift(x.across[0])) * x.y[0]
                + row.dot(lift(x.across[1])) * x.y[1]
        })
    }

    /// The coordinates `(s, y₁, y₂)` of `x` at the radius `rho + q`.
    fn coordinates(&self, x: V3, q: Interval) -> [Interval; 3] {
        let d = (x - lift(self.c)) - lift(self.v) * q;
        self.inverse.map(|row| row.dot(d))
    }

    /// The Krawczyk image of the box `y` over the stations `s` and the
    /// radii `rho + q`: every `y` of the box at which the ball rests on
    /// both supports lies in it, and where it lies strictly inside the box
    /// there is one for each `(s, q)`.
    fn image(
        &self,
        pair: &Pair,
        (s, q): (Interval, Interval),
        y: [Interval; 2],
    ) -> Option<[Interval; 2]> {
        let jets = jets(pair, self.at(s, q, y));
        if !(jets[0].is_certified() && jets[1].is_certified()) {
            return None;
        }
        let point = |x: Interval| Interval::point(middle_of(x));
        let (s0, q0, y0) = (point(s), point(q), y.map(point));
        let middle = self.at(s0, q0, y0);
        let slope = jets.map(|j| self.across.map(|n| j.m.dot(lift(n))));
        let inverse = inverse2(slope.map(|row| row.map(middle_of)))?;
        let rho = Interval::point(self.rho) + q0;
        let miss: [Interval; 2] = core::array::from_fn(|i| {
            let m = jets[i].m;
            pair[i].value(middle) - rho
                + m.dot(lift(self.t)) * (s - s0)
                + (m.dot(lift(self.v)) - Interval::one()) * (q - q0)
        });
        let mut out = y0;
        for (r, row) in inverse.iter().enumerate() {
            for k in 0..2 {
                out[r] = out[r] - Interval::point(row[k]) * miss[k];
            }
            for col in 0..2 {
                let mut left = Interval::point(if r == col { 1.0 } else { 0.0 });
                for k in 0..2 {
                    left = left - Interval::point(row[k]) * slope[k][col];
                }
                out[r] = out[r] + left * (y[col] - y0[col]);
            }
        }
        (out[0].is_certified() && out[1].is_certified()).then_some(out)
    }

    /// **Where the path lies over part of the cell**, `s` and `q` within
    /// it: the cell's own `y`, met with its images there.
    fn narrowed(&self, pair: &Pair, s: Interval, q: Interval) -> [Interval; 2] {
        let mut y = self.y;
        for _ in 0..4 {
            let Some(k) = self.image(pair, (s, q), y) else {
                break;
            };
            let met = [y[0].meet_sound(k[0]), y[1].meet_sound(k[1])];
            if !(met[0].is_certified() && met[1].is_certified()) {
                break;
            }
            let before = y[0].width().max(y[1].width());
            y = met;
            if y[0].width().max(y[1].width()) > 0.5 * before {
                break;
            }
        }
        y
    }

    /// How fast the station moves for each unit of length along the way
    /// `along` of the path.
    pub(super) fn pace(&self, along: V3) -> Interval {
        self.inverse[0].dot(along)
    }

    /// The box of the ball's centres over the stations `s` and the radii
    /// `rho + q`.
    pub(super) fn over(&self, pair: &Pair, s: Interval, q: Interval) -> V3 {
        self.at(s, q, self.narrowed(pair, s, q))
    }

    /// Every radius of the cell, as an offset from its middle.
    pub(super) fn radii(&self) -> Interval {
        both(self.q_half)
    }

    /// Every station of the cell.
    pub(super) fn stations(&self) -> Interval {
        both(self.h)
    }

    /// The path at the cell's middle station, at the radius `rho`.
    pub(super) fn top(&self, pair: &Pair, rho: f64) -> Spot {
        self.spot(pair, Interval::zero(), self.offset(rho))
    }

    /// The radius `rho` as an offset from the cell's middle one.
    fn offset(&self, rho: f64) -> Interval {
        Interval::point(rho) - Interval::point(self.rho)
    }

    /// The stations of the path's points `x`, where they are this cell's:
    /// they lie where the cell holds one path.
    fn holds(&self, x: &Spot) -> Option<Interval> {
        let up = Interval::point(x.rho) - Interval::point(self.rho) + x.q;
        let there = Certification::mag(up) <= self.q_half;
        self.held(self.coordinates_of(x)).filter(|_| there)
    }

    fn held(&self, [s, y1, y2]: [Interval; 3]) -> Option<Interval> {
        (within(s, self.h) && within(y1, self.reach) && within(y2, self.reach)).then_some(s)
    }

    /// Whether the path, on its way from `start`, comes to `end` in this
    /// cell at every radius, and not before it set out: the cell's path
    /// holds `end`, and `start` either lies behind it there or is not on
    /// the cell's path at all.
    fn reaches(&self, start: &[Spot], end: &[Spot]) -> bool {
        let mut first = f64::INFINITY;
        for x in end {
            match self.holds(x) {
                Some(s) => first = first.min(least(s)),
                None => return false,
            }
        }
        start.iter().all(|x| {
            !self.may_hold(x, self.stations()) || greatest(self.coordinates_of(x)[0]) < first
        })
    }

    /// Whether any of the points `x` may be the cell's own, at its
    /// stations `among`.
    fn may_hold(&self, x: &Spot, among: Interval) -> bool {
        let [s, y1, y2] = self.coordinates_of(x);
        let apart = |x: Interval, y: Interval| {
            let d = x - y;
            least(d) > 0.0 || greatest(d) < 0.0
        };
        let across = both(self.reach);
        !(apart(s, among) || apart(y1, across) || apart(y2, across))
    }

    /// Whether the path leaves this cell into `next`, at every radius of
    /// the layer they share.
    fn runs_into(&self, pair: &Pair, next: &Self) -> bool {
        next.holds(&self.spot(pair, Interval::point(self.h), self.radii()))
            .is_some()
    }

    /// **How fast the growth takes a centre along the cell**, over the
    /// stations `s` and every radius of the cell: `∂s/∂q` of the station at
    /// which the growth keeps a centre, and its own two derivatives.
    fn drift(&self, pair: &Pair, s: Interval) -> (Interval, Interval, Interval) {
        let jets = jets(pair, self.over(pair, s, self.radii()));
        let [a, b] = &jets;
        let along = |v: V3| self.inverse[0].dot(v);
        let path = a.m.cross(b.m);
        let path = path / along(path);
        let rate = rate(&jets);
        let still = rate - path * along(rate - lift(self.v));
        let one = Interval::one() + a.m.dot(b.m);
        let changed = |step: V3| {
            let (da, db) = (a.turned(step), b.turned(step));
            along((da + db - rate * (da.dot(b.m) + a.m.dot(db))) / one)
        };
        (along(rate - lift(self.v)), changed(path), changed(still))
    }

    /// **The point `x` of the path at the radius `from`, carried by the
    /// growth to `to`**: everywhere it passes, and where it
    /// ends; `None` where it is not shown to stay in the cell. The growth
    /// moves a centre at [`rate`].
    ///
    /// Where it ends is read off the drift's first order. With `f` the
    /// drift, `f_s` and `f_q` its derivatives and `F` its range,
    /// `s(q) = s + ∫f`, and `f` is its value at one point of the cell with
    /// `f_s·(s − s₀) + f_q·q` added: the first of these is carried on `s`
    /// itself, so that what is unknown of `s` does not count twice, and the
    /// last cancels over the cell but for what `f_q` varies by.
    fn carried(&self, pair: &Pair, x: &Spot, (from, to): (f64, f64)) -> Option<(Spot, Spot)> {
        let s = self.holds(x)?;
        let (low, high) = (self.offset(from), self.offset(to));
        let rise = high - low;
        let half = Interval::point(0.5);
        let mut room = both(1e-3 * self.h);
        for _ in 0..4 {
            let all = s + room;
            if !within(all, self.h) {
                return None;
            }
            let (f, by_s, by_q) = self.drift(pair, all);
            let moved = rise * f;
            if within(moved, room.ends()?.hi()) {
                let s0 = Interval::point(middle_of(s));
                let at = jets(pair, self.over(pair, s0, Interval::zero()));
                let f0 = self.inverse[0].dot(rate(&at) - lift(self.v));
                let end = s0
                    + (s - s0) * (Interval::one() + rise * by_s)
                    + rise * f0
                    + by_s * (moved * rise * half)
                    + (by_q * high.sqr() - by_q * low.sqr()) * half;
                return Some((
                    self.spot(pair, all, Interval::hull(low, high)),
                    self.spot(pair, end.meet_sound(s + moved), high),
                ));
            }
            room = both(2.0 * Certification::mag(moved));
        }
        None
    }
}

/// **Where the edge's path starts and ends**, enclosed at one radius.
#[derive(Clone, Debug)]
pub(super) struct Track {
    /// A point of the path: an open edge's first end, carried there by the
    /// growth, or any point of a closed one's.
    pub(super) start: Spot,
    /// An open edge's other end, carried there by the growth.
    pub(super) end: Option<Spot>,
}

/// A chain of cells over one layer of radii, and the edge's ends at the
/// layer's largest.
#[derive(Clone, Debug)]
pub(super) struct Layer {
    pub(super) cells: Vec<Cell>,
    pub(super) top: Track,
    /// An open edge's start and end, everywhere the layer takes them.
    pub(super) ends: Option<[Vec<Spot>; 2]>,
}

impl Layer {
    /// Whether the cell `i`, over its stations `s`, may hold a point of the
    /// path of the edge's start, and of its end: never for a closed edge.
    pub(super) fn beside_the_ends(&self, i: usize, s: Interval) -> [bool; 2] {
        self.ends.as_ref().map_or([false; 2], |ends| {
            ends.each_ref()
                .map(|x| x.iter().any(|x| self.cells[i].may_hold(x, s)))
        })
    }
}

/// Chain the cells of one layer, the radii `from` to `to`, over the path
/// that `track` stands on: from an open edge's start to its end, or once
/// round a closed one's. The error is the centre at which it stopped.
///
/// **What it proves.** Every cell holds one path at each radius, and each
/// path runs from its cell into the next. So at each radius of the layer
/// the cells hold one connected arc of the locus where the ball rests on
/// both supports, and round a closed edge the last cell runs into the
/// first, so that the arc is a whole closed component. `track.start` is on
/// it at the least radius, so it is the component that the layer below
/// ended on.
pub(super) fn layer(
    pair: &Pair,
    track: &Track,
    turn: f64,
    (from, to): (f64, f64),
    (longest, size): (f64, f64),
    work: &mut Work,
) -> Result<Layer, Vec3<f64>> {
    let (rho, q_half) = middle_and_half(from, to);
    let shortest = size * SHORTEST;
    let lifted = |x: &Spot| -> Option<Vec3<f64>> {
        let x = middle(x.place());
        let v = middle(rate(&jets(pair, lift(x))));
        settled(pair, x + v * q_half, rho)
    };
    let origin = middle(track.start.place());
    let first = lifted(&track.start).ok_or(origin)?;
    let goal = match &track.end {
        Some(end) => lifted(end).ok_or(middle(end.place()))?,
        None => first,
    };
    // An open edge's ends, everywhere the layer takes them.
    let mut pass = |x: &Spot| {
        if to > from {
            carry(pair, x.clone(), turn, (from, to), work)
        } else {
            Some((vec![x.clone()], x.clone()))
        }
    };
    let mut ends = match &track.end {
        Some(end) => {
            let (starts, start) = pass(&track.start).ok_or(origin)?;
            let (ends, end) = pass(end).ok_or(goal)?;
            Some((starts, ends, start, end))
        }
        None => None,
    };
    let too_thick = |c: Vec3<f64>, h: f64| {
        let v = middle(rate(&jets(pair, lift(c))));
        h < shortest || h < 0.25 * q_half * v.norm()
    };

    // The first cell, about the path's start.
    let mut h = longest;
    let (opening, start) = loop {
        if !work.spend() {
            return Err(first);
        }
        if let Some(cell) = Cell::new(pair, first, turn, h, (rho, q_half)) {
            let start = match &ends {
                Some((starts, _, start, _)) => starts
                    .iter()
                    .all(|x| cell.holds(x).is_some())
                    .then(|| start.clone()),
                None => cell.holds(&track.start).map(|_| cell.top(pair, to)),
            };
            if let Some(start) = start {
                break (cell, start);
            }
        }
        h *= 0.5;
        if too_thick(first, h) {
            return Err(first);
        }
    };
    let mut cells = vec![opening];
    loop {
        let Some(last) = cells.last() else {
            return Err(first);
        };
        let ahead = goal - last.c;
        let to_goal = ahead.dot(last.t);
        let beside = ahead.norm() < 2.0 * (to_goal.abs() + last.h);
        match &mut ends {
            Some((starts, ends, _, end)) => {
                if last.reaches(starts, ends) {
                    return Ok(Layer {
                        cells,
                        top: Track {
                            start,
                            end: Some(end.clone()),
                        },
                        ends: Some([core::mem::take(starts), core::mem::take(ends)]),
                    });
                }
            }
            None => {
                let first = &cells[0];
                if cells.len() > 2
                    && beside
                    && to_goal > 0.0
                    && to_goal < last.h + first.h
                    && last.runs_into(pair, first)
                {
                    return Ok(Layer {
                        cells,
                        top: Track { start, end: None },
                        ends: None,
                    });
                }
            }
        }
        // The next cell's centre never passes the goal: it lands on an
        // open edge's end, and closes in on a closed one's start.
        let bound = if beside && to_goal > 0.0 && (track.end.is_some() || cells.len() > 2) {
            match track.end {
                Some(_) => to_goal,
                None => 0.6 * to_goal,
            }
        } else {
            f64::INFINITY
        };
        let mut h = (last.h * LONGER).min(longest);
        let next = loop {
            if !work.spend() {
                return Err(last.c);
            }
            let step = (last.h + OVERLAP * h).min(bound);
            let guess = last.c + last.t * step;
            if let Some(c) = settled(pair, guess, rho)
                && (c - guess).norm() < step
                && let Some(cell) = Cell::new(pair, c, turn, h, (rho, q_half))
                && last.runs_into(pair, &cell)
            {
                break cell;
            }
            h *= 0.5;
            if too_thick(guess, h) {
                return Err(guess);
            }
        };
        cells.push(next);
    }
}

/// **The point of the edge beside its stated point `x`**: where the plane
/// through `x` square to the edge crosses it. `None` where the supports are
/// not shown to cross there, or the crossing is not within `near` of `x`.
pub(super) fn on_the_edge(
    pair: &Pair,
    x: V3,
    turn: f64,
    (extent, near): (f64, f64),
) -> Option<Spot> {
    let c = settled(pair, middle(x), 0.0)?;
    let mut h = 0.125 * extent;
    while h > extent * SHORTEST {
        if let Some(cell) = Cell::new(pair, c, turn, h, (0.0, 0.0)) {
            let found = cell.spot(pair, Interval::zero(), Interval::zero());
            return (spread(found.place() - x) <= near).then_some(found);
        }
        h *= 0.5;
    }
    None
}

/// **An open edge's end `x`, carried by the growth from the size `from` to
/// `to`** in short steps: everywhere it passes, and where it ends. `None`
/// where it is not shown to get there.
pub(super) fn carry(
    pair: &Pair,
    mut x: Spot,
    turn: f64,
    (from, to): (f64, f64),
    work: &mut Work,
) -> Option<(Vec<Spot>, Spot)> {
    let mut out = Vec::new();
    let (mut at, mut thick, floor) = (from, (to - from) / STEPS, (to - from) / (64.0 * STEPS));
    while at < to {
        let next = if to - at < 1.25 * thick {
            to
        } else {
            at + thick
        };
        let (rho, q_half) = middle_and_half(at, next);
        let mut passed = None;
        if let Some(c) = settled(pair, middle(x.place()), rho) {
            let v = middle(rate(&jets(pair, lift(c))));
            let mut h = 4.0 * (q_half * v.norm() + x.s.width());
            for _ in 0..4 {
                if !work.spend() {
                    return None;
                }
                if let Some(cell) = Cell::new(pair, c, turn, h, (rho, q_half)) {
                    passed = cell.carried(pair, &x, (at, next));
                }
                if passed.is_some() {
                    break;
                }
                h *= 0.5;
            }
        }
        match passed {
            Some((all, up)) => {
                out.push(all);
                (x, at) = (up, next);
            }
            None => {
                thick = 0.5 * (next - at);
                if thick < floor {
                    return None;
                }
            }
        }
    }
    Some((out, x))
}

/// The middle of the radii `from` to `to`, and a half-width that holds
/// both and a little past them, so that layers overlap.
fn middle_and_half(from: f64, to: f64) -> (f64, f64) {
    let rho = bracket_mid((from, to));
    let half = if to > from {
        (to - rho).max(rho - from)
    } else {
        0.0
    };
    let half = half + LAP * to.abs();
    (rho, half)
}

impl Cell {
    /// Whether `x`, a point at which the ball of some radius in `rho`
    /// rests on both supports, is on the cell's path, short of both its
    /// ends.
    pub(super) fn carries(&self, x: V3, rho: Interval) -> bool {
        let q = rho - Interval::point(self.rho);
        Certification::mag(q) <= self.q_half && self.held(self.coordinates(x, q)).is_some()
    }
}
