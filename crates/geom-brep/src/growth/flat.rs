//! **A chamfer's growth**: at every station of the edge the foot on each
//! support moves out from it along the support, in the plane square to the
//! edge, as the setback grows from nothing.
//!
//! **A foot.** In that plane, with `m` the support's slope at the station and
//! `b` the way into its face, the points at the setback `δ` are `e + δ·w(ψ)`,
//! `w = b·cos ψ + m·sin ψ`. The foot is where the support's distance is
//! zero, so where `h(ψ, δ) = φ(e + δ·w)/δ = sin ψ + (δ/2)·φ″(w, w)` is, the
//! bend taken somewhere between the edge and the foot; at `δ = 0` it is
//! `ψ = 0` alone. Where `h` rises with `ψ` at each of its zeros the foot
//! goes on; it runs out where it does not.
//!
//! **The two feet** stand `δ·θ`'s chord apart, `θ` the angle between them at
//! the edge: `θ = π − γ − ψ₁ − ψ₂`, `γ` the angle between the slopes. It
//! starts at the wedge's own, and at `0` or `2π` the feet meet. So the
//! signed chord `2δ·sin(θ/2)` is over zero for as long as they have not, and
//! a flat grows only while it is, at every setback on the way.
//!
//! **Where it stops** is the least setback at which some station does. The
//! station ranges are taken with the one that has come least far first, each
//! carried to the nearest stop found and halved where it is not, so what is
//! left says how near to that stop every station comes.

use core::f64::consts::{FRAC_PI_2, PI};
use std::collections::BinaryHeap;

use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Bounds, Interval, bracket_mid};

use super::read::{Stations, bends_along, larger, least_over};
use super::support::{Support, length};
use super::tube::{Cell, Layer, Track, jets};
use super::{
    AGREE, Ceiling, Growth, GrowthEnd, GrowthRefusal, Run, Section, V3, Work, boxed, greatest,
    least, middle, point_at, step_end, within,
};
use crate::props::quad::trig_at_limit;

/// How often a flat's decided margin is halved again.
// work-bound: cap — the margin is told as wide as it then stands, on the side of the band it is shown to be
const NARROWING: u32 = 1_000;
/// How often a station range is halved.
// work-bound: cap — the growth is told undecided at the range, or its stop as a ceiling and not the first
const HALVINGS: u32 = 24;
/// The farthest a foot is followed from its face's own direction at the
/// edge, in radians: short of a right angle past it either way, and past
/// any foot whose support bends away by less than a half turn.
const WIDEST: f64 = 3.0;
/// The first step of the setback, as a share of the goal or of the edge's
/// length where that is less ([`Run::scale`]), and how much longer one that
/// passed is followed by.
const FIRST_STEP: f64 = 0.25;
const LONGER: f64 = 1.6;
/// The least step tried, as a share of the same: over a range of stations,
/// which is cut shorter instead, and at one station.
const LEAST_STEP: f64 = 1.0 / 1024.0;
const LEAST_STEP_ALONE: f64 = 1e-5;
/// The first bracket about a foot's angle reaches this many times as far as
/// `h` and its slope there put the foot, and no less than this, in radians;
/// it is made this much wider, this often.
const ROOMIER: f64 = 1.5;
const BRACKET: f64 = 1e-9;
const WIDER: f64 = 2.0;
// work-bound: construction — the step is tried again shorter, and the growth is undecided where none is left
const WIDENINGS: u32 = 10;
/// A search for where a foot runs out follows the least of `|h|` by at most
/// this many steps, none longer than this, and takes the slope's own slope
/// over this difference, in radians.
// work-bound: construction — the walls are set about the angle reached, which is only a proposal
const FOLLOWING: u32 = 40;
const LONGEST_TURN: f64 = 0.2;
/// A turn shorter than this has come to the least, in radians.
const TURNED: f64 = 1e-12;
const DIFFERENCE: f64 = 1e-5;
/// It looks past the setback the foot is carried to by a gap that starts at
/// the first of these shares of the same, grows by this many times, and
/// stays under the second.
const GAP: (f64, f64) = (1e-7, 0.1);
const GAP_GROWS: f64 = 2.0;
/// The walls stand off the foot by this many times how far it turns, within
/// these bounds, in radians; where they do not serve they are tried again
/// this many times as far off.
const OFF: f64 = 4.0;
const WALL: (f64, f64) = (0.02, 0.5);
const FARTHER: [f64; 3] = [1.0, 2.0, 4.0];
/// How often the span between the walls is halved.
// work-bound: construction — walls farther off or a longer gap are tried, and the foot is not told to run out where none serves
const SPAN_HALVINGS: u32 = 16;
/// How often a foot's angle is narrowed at most, once it is bracketed.
// work-bound: construction — the foot goes on in the bracket reached, which holds it as a narrower one would
const SETTLINGS: u32 = 12;
/// A narrowing that leaves more than this share of a width is the last.
const NO_NARROWER: f64 = 0.7;
/// How often a square's directions are narrowed by how they change.
// work-bound: unspendable — every narrowing is made unless the edge is not shown to go forward, and how narrow the directions come turns on how many
const DIRECTIONS: u32 = 3;

/// **The plane square to the edge over a range of stations**: the edge's
/// points, the supports' slopes there, and the way along the edge.
struct Square {
    e: V3,
    m: [V3; 2],
    along: V3,
    turn: f64,
    /// The cosine of the angle between the two slopes.
    cos: Interval,
    /// How all this changes along the edge; `None` where the edge is not
    /// shown to go forward over all of the stations.
    changes: Option<Changes>,
}

/// How a [`Square`] changes along the edge, for each unit of length.
struct Changes {
    /// Lengths along the edge from the middle station.
    far: Interval,
    m: [V3; 2],
    along: V3,
}

impl Square {
    /// Over the stations `s` of `cell`, whose points are `e`.
    ///
    /// Where the supports cross at a small angle, the way along read off a
    /// box of slopes is wide by the box over the angle's sine. So each is
    /// also read from the middle station by how fast it changes along the
    /// edge, and held to both.
    fn over(run: &Run, (cell, s): (&Cell, Interval), e: V3) -> Self {
        let wide = jets(&run.pair, e);
        let way = |m: &[V3; 2]| {
            let t = m[0].cross(m[1]) * Interval::point(run.turn);
            t / length(t)
        };
        let m = [wide[0].m, wide[1].m];
        let mut now = Self {
            e,
            m,
            along: way(&m),
            turn: run.turn,
            cos: m[0].dot(m[1]).clamped_to(-1.0, 1.0),
            changes: None,
        };
        let mid = Interval::point(middle_of(s));
        let from = jets(&run.pair, cell.over(&run.pair, mid, Interval::zero())).map(|j| j.m);
        let set_out = way(&from);
        for _ in 0..DIRECTIONS {
            let pace = cell.pace(now.along);
            if least(pace) <= 0.0 {
                break;
            }
            // Lengths along the edge from the middle station.
            let far = (s - mid) / pace;
            let turned = [0, 1].map(|i| wide[i].turned(now.along));
            now.m = [0, 1].map(|i| held(now.m[i], from[i] + turned[i] * far));
            now.along = held(now.along, way(&now.m));
            // The edge's bend `k` has `k·mᵢ = −hᵢ` and nothing along it.
            let [a, b] = now.m;
            let [ha, hb] = [0, 1].map(|i| wide[i].bend_along(now.along));
            let (cos, sin2) = (a.dot(b), super::support::square(a.cross(b)));
            let bend = (a * (cos * hb - ha) + b * (cos * ha - hb)) / sin2;
            now.along = held(now.along, set_out + bend * far);
            let closes = turned[0].dot(b) + a.dot(turned[1]);
            now.cos = shared(now.cos, from[0].dot(from[1]) + closes * far);
            now.changes = Some(Changes {
                far,
                m: turned,
                along: bend,
            });
        }
        now
    }

    /// **How far apart the two feet at the angles `psi` are, over the
    /// setback, and signed**: `2·sin(θ/2)`, `θ` the angle between them at the
    /// edge (the module's page), which is `2·cos((γ + ψ₁ + ψ₂)/2)`. The half
    /// angle's own cosine and sine are half of `|m₁ + m₂|` and `|m₁ − m₂|`.
    fn apart(&self, [one, other]: [Interval; 2]) -> Interval {
        let [a, b] = self.m;
        let (sin, cos) = sin_cos((one + other) * Interval::point(0.5));
        let half = |c: Interval| {
            let square = Interval::point(2.0) * (Interval::one() + c);
            square.clamped_to(0.0, 4.0).sqrt()
        };
        let sum = shared(length(a + b), half(self.cos));
        let gap = shared(length(a - b), half(-self.cos));
        sum * cos - gap * sin
    }
}

/// `x`, narrowed to what it shares with `y` where that is certified: two
/// enclosures of one vector.
fn held(x: V3, y: V3) -> V3 {
    V3::new(shared(x.x, y.x), shared(x.y, y.y), shared(x.z, y.z))
}

/// The same of two enclosures of one number.
fn shared(x: Interval, y: Interval) -> Interval {
    let both = x.meet_sound(y);
    if both.is_certified() { both } else { x }
}

/// **The feet of a range of stations**, as they are known once some
/// enclosure of their angles is.
struct Feet<'a> {
    pair: &'a super::tube::Pair,
    square: Square,
    sheets: [Sheet; 2],
    /// The two sheets of the middle station.
    middle: [Sheet; 2],
}

impl<'a> Feet<'a> {
    fn new(run: &'a Run, cell: &Cell, s: (f64, f64)) -> Self {
        let (square, at) = (run.square(cell, s), bracket_mid(s));
        let middle = run.square(cell, (at, at));
        Self {
            pair: &run.pair,
            sheets: [0, 1].map(|i| Sheet::new(&square, i)),
            middle: [0, 1].map(|i| Sheet::new(&middle, i)),
            square,
        }
    }

    /// The angles at the setbacks `d`, all of which `psi` holds: read over
    /// the stations at once, and from the middle one by how fast the foot
    /// turns along the edge, which is second order in their length.
    fn settled(&self, psi: [Interval; 2], d: Interval) -> [Interval; 2] {
        [0, 1].map(|i| {
            let (s, sheet) = (&self.pair[i], &self.sheets[i]);
            let all = settle(s, sheet, psi[i], d);
            let Some(changes) = self.square.changes.as_ref().filter(|_| least(d) > 0.0) else {
                return all;
            };
            let from = settle(s, &self.middle[i], psi[i], d);
            let turns = sheet.turns(s, changes, i, all, d);
            shared(all, from + turns * changes.far)
        })
    }
}

/// One support's foot, as it moves in the plane square to the edge.
struct Sheet {
    e: V3,
    b: V3,
    m: V3,
    along: V3,
    /// `b` is the way along the edge crossed with `m`, times this.
    side: Interval,
}

/// Why the feet were not carried as far as they were asked to be.
enum Lost {
    /// At one station: they are proved to go no farther than this setback.
    Stops(GrowthEnd, f64),
    /// Not over these stations: they are carried this far.
    At(Carried),
}

/// **How far the feet of some stations are carried**: to the setback `at`,
/// where they stand at the angles `psi`. It holds of any part of those
/// stations.
#[derive(Clone, Copy)]
struct Carried {
    psi: [Interval; 2],
    at: f64,
    /// Where they stand at the size asked for, once they are past it.
    asked: Option<[Interval; 2]>,
}

impl Carried {
    /// At the edge itself.
    fn nowhere() -> Self {
        Self {
            psi: [Interval::zero(); 2],
            at: 0.0,
            asked: None,
        }
    }
}

impl Sheet {
    /// Support `i`'s sheet: `b` is square to the edge and to the slope,
    /// toward the other support's side.
    fn new(square: &Square, i: usize) -> Self {
        let m = square.m[i];
        let side = Interval::point(if i == 0 { square.turn } else { -square.turn });
        Self {
            e: square.e,
            b: square.along.cross(m) * side,
            m,
            along: square.along,
            side,
        }
    }

    /// How fast the foot at the angle `psi` and the setback `d` turns for
    /// each unit of length along the edge: `−h_s/h_ψ`.
    fn turns(&self, s: &Support, by: &Changes, i: usize, psi: Interval, d: Interval) -> Interval {
        let (sin, cos) = sin_cos(psi);
        let there = s.jet(self.e + self.toward(psi) * d).m;
        let b = (by.along.cross(self.m) + self.along.cross(by.m[i])) * self.side;
        let moves = there.dot(self.along) / d + there.dot(b * cos + by.m[i] * sin);
        -moves / there.dot(self.m * cos - self.b * sin)
    }

    fn toward(&self, psi: Interval) -> V3 {
        let (sin, cos) = sin_cos(psi);
        self.b * cos + self.m * sin
    }

    /// `h` over the angles `psi` and the setbacks `d`, and its slope in
    /// the angle.
    fn miss(&self, s: &Support, psi: Interval, d: Interval) -> (Interval, Interval) {
        let (sin, cos) = sin_cos(psi);
        let w = self.b * cos + self.m * sin;
        let from_the_edge = Interval::hull(Interval::zero(), d);
        let between = s.jet(self.e + w * from_the_edge);
        let there = s.jet(self.e + w * d);
        let half = Interval::point(0.5);
        let by_the_bend = sin + d * half * between.bend_along(w);
        let h = if least(d) > 0.0 {
            by_the_bend.meet_sound(s.value(self.e + w * d) / d)
        } else {
            by_the_bend
        };
        (h, there.m.dot(self.m * cos - self.b * sin))
    }
}

/// The sine and cosine over an enclosure of angles: the hull of what they
/// are at its two ends and of the turning points between them. A range that
/// goes past a half turn either way reads as the whole circle.
fn sin_cos(psi: Interval) -> (Interval, Interval) {
    let Some((lo, hi)) = psi.ends().map(|e| (e.lo(), e.hi())) else {
        let refused = <Interval as Certification>::refused();
        return (refused, refused);
    };
    let at = |x: f64| trig_at_limit(Interval::point(x));
    let (cos, sin) = at(lo);
    if lo >= hi {
        return (sin, cos);
    }
    if !(lo >= -PI && hi <= PI) {
        let circle = Interval::from_bounds(-1.0, 1.0);
        return (circle, circle);
    }
    let (cos_hi, sin_hi) = at(hi);
    let (mut sin, mut cos) = (Interval::hull(sin, sin_hi), Interval::hull(cos, cos_hi));
    if lo <= 0.0 && hi >= 0.0 {
        cos = Interval::hull(cos, Interval::one());
    }
    // A quarter turn lies between this number and the next one up.
    let quarter = (FRAC_PI_2, FRAC_PI_2.next_up());
    if lo <= quarter.1 && hi >= quarter.0 {
        sin = Interval::hull(sin, Interval::one());
    }
    if lo <= -quarter.0 && hi >= -quarter.1 {
        sin = Interval::hull(sin, -Interval::one());
    }
    (sin, cos)
}

/// **Both feet over the setbacks up to `goal`**, for the stations of
/// `feet`, `from` where they are carried already: enclosures of their
/// angles at the size asked for, `None` where the goal is short of it.
/// `alone` where the stations are one: a foot that is not carried there is
/// followed to where it runs out.
fn carry(
    run: &Run,
    feet: &Feet,
    from: Carried,
    goal: f64,
    alone: bool,
    work: &mut Work,
) -> Result<Option<[Interval; 2]>, Lost> {
    let (square, sheets) = (&feet.square, &feet.sheets);
    let asked = (least(run.size), greatest(run.size));
    let scale = run.scale(goal);
    let least_step = scale * if alone { LEAST_STEP_ALONE } else { LEAST_STEP };
    let mut now = Carried {
        psi: feet.settled(from.psi, Interval::point(from.at)),
        ..from
    };
    let mut step = FIRST_STEP * run.scale(goal - from.at);
    // A setback at which the feet are proved to have passed each other.
    let mut crossed = None;
    loop {
        let to = step_end(now.at, goal, step);
        // One bracket holds the feet at every size asked for, so no step
        // ends among them.
        let to = if asked.0 <= to && to < asked.1 && asked.1 <= goal {
            asked.1
        } else {
            to
        };
        let d = Interval::from_bounds(now.at, to);
        let grown = [0, 1].map(|i| bracket(&run.pair[i], &sheets[i], now.psi[i], d, work));
        let mut lost = grown.iter().position(Option::is_none);
        if let [Some(a), Some(b)] = grown {
            let over = [a, b];
            if least(square.apart(over)) > 0.0 || least(square.apart(feet.settled(over, d))) > 0.0 {
                if now.at < asked.0 && to >= asked.1 {
                    now.asked = Some(feet.settled(over, run.size));
                }
                if to >= goal {
                    return Ok(now.asked);
                }
                now = Carried {
                    psi: feet.settled(over, Interval::point(to)),
                    at: to,
                    ..now
                };
                step *= LONGER;
                continue;
            }
            if greatest(square.apart(feet.settled(over, Interval::point(to)))) < 0.0 {
                crossed = Some(to);
            }
            lost = None;
        }
        step = 0.5 * step.min(to - now.at);
        if step < least_step || work.0 == 0 {
            if let Some(limit) = crossed.filter(|_| alone) {
                return Err(Lost::Stops(GrowthEnd::ContactsMeet, limit));
            }
            let out = lost.filter(|_| alone).and_then(|i| {
                let from = (now.psi[i], now.at);
                let limit = runs_out(&run.pair[i], &sheets[i], from, (goal, scale), work)?;
                Some(Lost::Stops(GrowthEnd::FootRunsOut { support: i }, limit))
            });
            return Err(out.unwrap_or(Lost::At(now)));
        }
    }
}

/// **A bracket of one foot's angle over the setbacks `d`**, from its angle
/// `psi` at the least of them: `h` has its two signs at the bracket's ends
/// at every setback, the bracket is made wider than `psi` about its middle,
/// and `h` rises over it. So it holds one foot at each setback, and the one
/// that the last step ended on.
fn bracket(
    s: &Support,
    sheet: &Sheet,
    psi: Interval,
    d: Interval,
    work: &mut Work,
) -> Option<Interval> {
    let c = middle_of(psi);
    let (miss, slope) = sheet.miss(s, Interval::point(c), d);
    if least(slope) <= 0.0 {
        return None;
    }
    let off = Certification::mag(miss) / least(slope);
    let mut half = ROOMIER * off.max(psi.width()) + BRACKET;
    for _ in 0..WIDENINGS {
        if !work.spend() || half.is_nan() || c.abs() + half >= WIDEST {
            return None;
        }
        let over = Interval::from_bounds(c - half, c + half);
        let low = sheet.miss(s, Interval::point(c - half), d).0;
        let high = sheet.miss(s, Interval::point(c + half), d).0;
        let rises = least(sheet.miss(s, over, d).1) > 0.0;
        if greatest(low) < 0.0 && least(high) > 0.0 {
            return rises.then_some(over);
        }
        if !rises {
            return None;
        }
        half *= WIDER;
    }
    None
}

/// The foot's angle at the setback `d`, narrowed within a bracket that
/// holds it alone.
fn settle(s: &Support, sheet: &Sheet, mut psi: Interval, d: Interval) -> Interval {
    for _ in 0..SETTLINGS {
        let mid = Interval::point(middle_of(psi));
        let step = sheet.miss(s, mid, d).0 / sheet.miss(s, psi, d).1;
        let next = psi.meet_sound(mid - step);
        if !next.is_certified() {
            break;
        }
        let was = psi.width();
        psi = next;
        if psi.width() > NO_NARROWER * was {
            break;
        }
    }
    psi
}

/// **The foot runs out**, at one station: from its angle `psi` at the
/// setback `at` it would go on, at every setback, between two walls that
/// `h` is not zero on; and at the setback returned, at most `limit`, `h` is
/// zero nowhere between them.
fn runs_out(
    s: &Support,
    sheet: &Sheet,
    (psi, at): (Interval, f64),
    (limit, scale): (f64, f64),
    work: &mut Work,
) -> Option<f64> {
    let start = middle_of(psi);
    let slope = |p: f64, d: f64| {
        let (h, r) = sheet.miss(s, Interval::point(p), Interval::point(d));
        (middle_of(h), middle_of(r))
    };
    // Follow the least of `|h|` in the angle: Newton on the slope, by
    // differences.
    let turning = |d: f64, mut p: f64| {
        for _ in 0..FOLLOWING {
            let e = DIFFERENCE;
            let r = slope(p, d).1;
            let bend = (slope(p + e, d).1 - slope(p - e, d).1) / (2.0 * e);
            let step = (r / bend).clamp(-LONGEST_TURN, LONGEST_TURN);
            if !step.is_finite() {
                break;
            }
            p -= step;
            if step.abs() < TURNED {
                break;
            }
        }
        p
    };
    let mut gap = GAP.0 * scale;
    let mut p = start;
    while at + gap <= limit && gap < GAP.1 * scale {
        let to = at + gap;
        gap *= GAP_GROWS;
        p = turning(to, p);
        let reach = (OFF * (start - p).abs()).clamp(WALL.0, WALL.1);
        for wide in FARTHER.map(|times| times * reach) {
            let (a, b) = (p.min(start) - wide, p.max(start) + wide);
            if !(a > -WIDEST && b < WIDEST) || !within(psi - Interval::point(start), wide) {
                continue;
            }
            let span = Interval::from_bounds(at, to);
            let sign = |x: Interval| {
                if least(x) > 0.0 {
                    1
                } else if greatest(x) < 0.0 {
                    -1
                } else {
                    0
                }
            };
            let wall = |p: f64| sign(sheet.miss(s, Interval::point(p), span).0);
            let side = wall(a);
            if side == 0 || wall(b) != side {
                continue;
            }
            // Before the foot is lost `h` has its other sign between them.
            if sign(sheet.miss(s, Interval::point(p), Interval::point(to)).0) != side {
                continue;
            }
            // `h` clear of zero between the walls, a piece at a time.
            let mut left = vec![(a, b, 0)];
            let mut clear = true;
            while let Some((x, y, halved)) = left.pop() {
                if !work.spend() {
                    return None;
                }
                let h = sheet
                    .miss(s, Interval::from_bounds(x, y), Interval::point(to))
                    .0;
                if sign(h) == side {
                    continue;
                }
                if halved > SPAN_HALVINGS {
                    clear = false;
                    break;
                }
                let mid = 0.5 * (x + y);
                left.push((x, mid, halved + 1));
                left.push((mid, y, halved + 1));
            }
            if clear {
                return Some(to);
            }
        }
    }
    None
}

/// A range of one cell's stations still to be carried, ordered so that the
/// one that has come least far is taken first.
struct Part {
    /// How far every station of it is carried.
    reached: Carried,
    cell: usize,
    s: (f64, f64),
    halved: u32,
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
            .reached
            .at
            .total_cmp(&self.reached.at)
            .then_with(|| other.cell.cmp(&self.cell))
            .then_with(|| other.s.0.total_cmp(&self.s.0))
    }
}

/// Station ranges that both feet are carried over to the size asked for, in
/// no order, with the feet's angles there.
type There = Vec<Stations<[Interval; 2]>>;

impl Run {
    pub(super) fn flat(&self, track: &Track, work: &mut Work) -> Result<Growth, GrowthRefusal> {
        if !self.asks_a_size() {
            return Err(Self::undecided(0.0, track.start.place()));
        }
        let chain = self
            .layer(track, (0.0, 0.0), work)
            .map_err(|at| Self::undecided(0.0, super::lift(at)))?;
        let mut carried = self.carried(&chain, work)?;
        carried.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.0.total_cmp(&b.1.0)));
        let sections = carried
            .iter()
            .map(|(cell, s, angles)| {
                let square = self.square(&chain.cells[*cell], *s);
                let feet = [0, 1].map(|i| {
                    boxed(square.e + Sheet::new(&square, i).toward(angles[i]) * self.size)
                });
                Section {
                    center: boxed(square.e),
                    contacts: feet,
                }
            })
            .collect();
        Ok(Growth {
            chord: self.flat_chord(&chain, &carried, work),
            fold: self.flat_fold(&chain, &carried, work),
            sections,
            region: None,
        })
    }

    /// The plane square to the edge over the stations `s` of `cell`.
    fn square(&self, cell: &Cell, (a, b): (f64, f64)) -> Square {
        let s = Interval::from_bounds(a, b);
        let e = cell.over(&self.pair, s, Interval::zero());
        Square::over(self, (cell, s), e)
    }

    /// Every station's feet carried to the size asked for, or where they
    /// stop.
    fn carried(&self, chain: &Layer, work: &mut Work) -> Result<There, GrowthRefusal> {
        let mut left: BinaryHeap<Part> = chain
            .spans
            .iter()
            .enumerate()
            .filter_map(|(cell, span)| {
                Some(Part {
                    reached: Carried::nowhere(),
                    cell,
                    s: span.outer()?,
                    halved: 0,
                })
            })
            .collect();
        let mut carried = Vec::new();
        let mut ceiling: Option<Ceiling> = None;
        while let Some(part) = left.pop() {
            let cell = &chain.cells[part.cell];
            let place = |s: (f64, f64)| point_at(middle(self.square(cell, s).e));
            if let Some(known) = ceiling
                && (part.reached.at >= known.limit * (1.0 - AGREE)
                    || part.halved >= HALVINGS
                    || work.0 == 0)
            {
                return Err(GrowthRefusal::Stops(known.stop(part.reached.at)));
            }
            let goal = ceiling.map_or(self.furthest(), |known| known.limit);
            let feet = Feet::new(self, cell, part.s);
            let reached = match carry(self, &feet, part.reached, goal, false, work) {
                Ok(Some(angles)) => {
                    carried.push((part.cell, part.s, angles));
                    continue;
                }
                // Carried to a stop that another station has, so that it is
                // no nearer here.
                Ok(None) => continue,
                Err(Lost::At(reached)) => reached,
                Err(Lost::Stops(..)) => part.reached,
            };
            // One station alone: a foot that runs out there runs out, and so
            // with two that meet.
            let mid = bracket_mid(part.s);
            let alone = carry(
                self,
                &Feet::new(self, cell, (mid, mid)),
                reached,
                goal,
                true,
                work,
            );
            if let Err(Lost::Stops(kind, limit)) = alone
                && ceiling.is_none_or(|known| limit < known.limit)
            {
                ceiling = Some(Ceiling {
                    kind,
                    limit,
                    at: place((mid, mid)),
                });
            }
            let (a, b) = part.s;
            if ceiling.is_none() && (part.halved >= HALVINGS || work.0 == 0) || a >= mid || mid >= b
            {
                return Err(GrowthRefusal::Undecided {
                    grown: reached.at.min(greatest(self.size)),
                    at: place(part.s),
                });
            }
            for s in [(a, mid), (mid, b)] {
                left.push(Part {
                    reached,
                    cell: part.cell,
                    s,
                    halved: part.halved + 1,
                });
            }
        }
        match ceiling {
            // Every station is carried to the least stop found.
            Some(known) => Err(GrowthRefusal::Stops(known.stop(known.limit))),
            None => Ok(carried),
        }
    }

    // Both lengths below are read in the plane square to the edge off the
    // supports' own slopes, whose angle and bends are numbers there: no
    // direction is subtracted from another over a range of stations. A
    // foot's angle over some stations holds it at each of them, and is
    // narrowed from there.

    fn narrowed(&self, square: &Square, known: &[Interval; 2]) -> [Interval; 2] {
        [0, 1].map(|i| settle(&self.pair[i], &Sheet::new(square, i), known[i], self.size))
    }

    fn flat_chord(&self, chain: &Layer, carried: &There, work: &mut Work) -> super::Reading {
        least_over(self, (chain, carried), (work, NARROWING), |on, e, known| {
            let square = Square::over(self, on, e);
            let known = self.narrowed(&square, known);
            (square.apart(known) * self.size, known)
        })
    }

    fn flat_fold(&self, chain: &Layer, carried: &There, work: &mut Work) -> super::Reading {
        least_over(self, (chain, carried), (work, NARROWING), |on, e, known| {
            let square = Square::over(self, on, e);
            let known = self.narrowed(&square, known);
            let mut jets = jets(&self.pair, e);
            for (jet, m) in jets.iter_mut().zip(square.m) {
                jet.m = m;
            }
            let ([ha, hb], cos, sin) = bends_along(&jets);
            let toward = [
                (sin_cos(known[0]), ha, (cos * ha - hb) / sin),
                (sin_cos(known[1]), hb, (cos * hb - ha) / sin),
            ];
            let [a, b] = toward.map(|((s, c), h, out)| out * c - h * s);
            (
                (Interval::one() - self.size * larger(a, b)) * self.size,
                known,
            )
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod rows {
    use super::super::{lift, tube::settled};
    use super::*;
    use crate::SurfaceSide::Inner;
    use geom::Surface;

    /// The sine and cosine over a range hold what they are at each angle in
    /// it, and are no wider than that by more than a rounding.
    #[test]
    fn the_sine_and_cosine_of_a_range_are_the_hull_of_their_values() {
        let ends: Vec<f64> = (-20..=20)
            .map(|k| f64::from(k) * 0.15)
            .chain([-PI, -FRAC_PI_2, 0.0, 1e-9, FRAC_PI_2, PI])
            .collect();
        for (&a, &b) in ends.iter().flat_map(|a| ends.iter().map(move |b| (a, b))) {
            if a > b {
                continue;
            }
            let read = sin_cos(Interval::from_bounds(a, b));
            let mut angles: Vec<f64> = (0..=100)
                .map(|i| a + (b - a) * f64::from(i) / 100.0)
                .collect();
            angles.extend(
                [-FRAC_PI_2, 0.0, FRAC_PI_2]
                    .into_iter()
                    .filter(|x| a <= *x && *x <= b),
            );
            for (range, of) in [(read.0, f64::sin as fn(f64) -> f64), (read.1, f64::cos)] {
                let (low, high) = angles
                    .iter()
                    .map(|x| of(*x))
                    .fold((1.0f64, -1.0f64), |(l, h), y| (l.min(y), h.max(y)));
                let (lo, hi) = (least(range), greatest(range));
                assert!(
                    lo <= low + 1e-15 && hi >= high - 1e-15,
                    "{a}..{b}: {range:?}"
                );
                assert!(low - lo < 1e-14 && hi - high < 1e-14, "{a}..{b}: {range:?}");
            }
        }
    }
    use geom_core::{Band, Point3, Tol, Vec3};

    /// **A foot that turns fast is not told to have run out.** A plane cuts a
    /// ring aslant, and in the plane square to the edge at this station the
    /// ring's section reaches 7.198 from the edge. At 6.77 the section runs for
    /// a while at almost one distance, so the foot goes along it at once, from
    /// 0.56 to 0.73 rad: `h` is off zero where its least is looked for and at
    /// both walls, and is zero between them still.
    #[test]
    fn a_foot_runs_out_no_sooner_than_it_is_carried() {
        let v = |[x, y, z]: [f64; 3]| Vec3::new(x, y, z);
        let frame =
            |[x, y, z]: [f64; 3], axis, u| geom::Frame::new(Point3::new(x, y, z), v(axis), v(u));
        let (x, h, tilt) = (11.7535, -1.0817, 0.5138f64);
        let (sin, cos) = tilt.sin_cos();
        let ring = Surface::Torus {
            frame: frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            ring: geom::RingTorus::fixture(8.3208, 3.5991, Tol::witness()),
        };
        let cut = Surface::Plane {
            frame: frame([x, 0.0, h], [sin, 0.0, cos], [cos, 0.0, -sin]),
        };
        let near = v([3.9108, -5.7960, h - (3.9108 - x) * tilt.tan()]);
        let pair = [&ring, &cut].map(|s| Support::of::<f64>(s, Inner, lift(near)).unwrap());
        let e = settled(&pair, near, 0.0).unwrap();
        let run = Run {
            pair,
            turn: 1.0,
            extent: 10.0,
            size: Interval::point(7.0),
            band: Band::linear(Tol::witness()).unwrap(),
            along: super::super::region::Along {
                from: lift(e),
                toward: V3::new(Interval::zero(), Interval::zero(), Interval::one()),
                to: None,
            },
        };
        let cell = Cell::new(&run.pair, e, run.turn, 0.1, (0.0, 0.0)).unwrap();
        let feet = Feet::new(&run, &cell, (0.0, 0.0));
        let work = &mut Work(super::super::FLAT_WORK);
        let nowhere = Carried::nowhere();
        if let Err(Lost::Stops(end, limit)) = carry(&run, &feet, nowhere, 7.0, true, work) {
            panic!("{end:?} at {limit}, and the section reaches 7.198");
        }
    }
}
