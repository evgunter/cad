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

use std::collections::BinaryHeap;

use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Interval, bracket_mid};

use super::read::{Stations, bends_along, larger, least_over};
use super::support::{Support, length};
use super::tube::{Cell, Layer, Track, jets};
use super::{
    AGREE, Ceiling, Growth, GrowthEnd, GrowthRefusal, Run, Section, V3, Work, boxed, greatest,
    least, middle, point_at, within,
};

/// How often a flat's decided margin is halved again.
const NARROWING: u32 = 1_000;
/// How often a station range is halved.
const HALVINGS: u32 = 24;
/// The farthest a foot is followed from its face's own direction at the
/// edge, in radians: short of a right angle past it either way, and past
/// any foot whose support bends away by less than a half turn.
const WIDEST: f64 = 3.0;
/// The first step of the setback, as a share of the goal, and how much
/// longer one that passed is followed by.
const FIRST_STEP: f64 = 0.25;
const LONGER: f64 = 1.6;
/// The least step tried, as a share of the goal: over a range of stations,
/// which is cut shorter instead; there with a stop known, whose nearness is
/// then read; and at one station.
const LEAST_STEP: f64 = 3e-2;
const LEAST_STEP_BELOW_A_STOP: f64 = 1.0 / 512.0;
const LEAST_STEP_ALONE: f64 = 1e-4;
/// The first bracket about a foot's angle reaches this far past what is
/// known of it, in radians; it is made this much wider, this often.
const BRACKET: f64 = 1e-3;
const WIDER: f64 = 4.0;
const WIDENINGS: u32 = 7;
/// A search for where a foot runs out follows the least of `|h|` by at most
/// this many steps, none longer than this, and takes the slope's own slope
/// over this difference, in radians.
const FOLLOWING: u32 = 40;
const LONGEST_TURN: f64 = 0.2;
const DIFFERENCE: f64 = 1e-5;
/// It looks past the setback the foot is carried to by a gap that starts at
/// the first of these shares of the goal, doubles, and stays under the
/// second.
const GAP: (f64, f64) = (1e-7, 0.1);
/// The walls stand off the foot by four times how far it turns, within these
/// bounds, in radians.
const WALL: (f64, f64) = (0.02, 0.5);
/// How often the span between the walls is halved.
const SPAN_HALVINGS: u32 = 16;
/// A narrowing that leaves more than this share of a width is the last.
const NO_NARROWER: f64 = 0.7;

/// **The plane square to the edge over a range of stations**: the edge's
/// points, the supports' slopes there, and the way along the edge.
struct Square {
    e: V3,
    m: [V3; 2],
    along: V3,
    turn: f64,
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
        };
        let mid = Interval::point(middle_of(s));
        let from = jets(&run.pair, cell.over(&run.pair, mid, Interval::zero())).map(|j| j.m);
        let set_out = way(&from);
        for _ in 0..3 {
            let pace = cell.pace(now.along);
            if least(pace) <= 0.0 {
                break;
            }
            // Lengths along the edge from the middle station.
            let far = (s - mid) / pace;
            now.m = [0, 1].map(|i| held(now.m[i], from[i] + wide[i].turned(now.along) * far));
            now.along = held(now.along, way(&now.m));
            // The edge's bend `k` has `k·mᵢ = −hᵢ` and nothing along it.
            let [a, b] = now.m;
            let [ha, hb] = [0, 1].map(|i| wide[i].bend_along(now.along));
            let (cos, sin2) = (a.dot(b), super::support::square(a.cross(b)));
            let bend = (a * (cos * hb - ha) + b * (cos * ha - hb)) / sin2;
            now.along = held(now.along, set_out + bend * far);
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
        length(a + b) * cos - length(a - b) * sin
    }
}

/// `x`, narrowed to what it shares with `y` where that is certified: two
/// enclosures of one vector.
fn held(x: V3, y: V3) -> V3 {
    let on = |x: Interval, y: Interval| {
        let both = x.meet_sound(y);
        if both.is_certified() { both } else { x }
    };
    V3::new(on(x.x, y.x), on(x.y, y.y), on(x.z, y.z))
}

/// One support's foot, as it moves in the plane square to the edge.
struct Sheet {
    e: V3,
    b: V3,
    m: V3,
}

/// Why the feet were not carried as far as they were asked to be.
enum Lost {
    /// At one station: they are proved to go no farther than this setback.
    Stops(GrowthEnd, f64),
    /// Not over these stations: they are carried to this setback.
    At(f64),
}

impl Sheet {
    /// Support `i`'s sheet: `b` is square to the edge and to the slope,
    /// toward the other support's side.
    fn new(square: &Square, i: usize) -> Self {
        let m = square.m[i];
        let side = if i == 0 { square.turn } else { -square.turn };
        Self {
            e: square.e,
            b: square.along.cross(m) * Interval::point(side),
            m,
        }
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

/// The sine and cosine over an enclosure of angles.
fn sin_cos(psi: Interval) -> (Interval, Interval) {
    crate::implicit::cone_sin_cos(psi, |x| x)
}

/// **Both feet over the setbacks up to `goal`**, for the stations of
/// `square`: enclosures of their angles at the size asked for, `None` where
/// the goal is short of it. `least_step` is the shortest step taken.
/// `alone` where the stations are one: a foot that is not carried there is
/// followed to where it runs out.
fn feet(
    run: &Run,
    square: &Square,
    (goal, least_step): (f64, f64),
    alone: bool,
    work: &mut Work,
) -> Result<Option<[Interval; 2]>, Lost> {
    let sheets = [0, 1].map(|i| Sheet::new(square, i));
    let asked = (least(run.size), greatest(run.size));
    let (mut at, mut step) = (0.0_f64, goal * FIRST_STEP);
    let mut psi = [Interval::zero(); 2];
    // A setback at which the feet are proved to have passed each other.
    let mut crossed = None;
    loop {
        // One bracket holds the feet at every size asked for, so no step
        // ends among them.
        let to = if goal - at < 1.25 * step || at + step >= asked.0 {
            goal
        } else {
            at + step
        };
        let d = Interval::from_bounds(at, to);
        let grown = [0, 1].map(|i| bracket(&run.pair[i], &sheets[i], psi[i], d, work));
        let mut lost = grown.iter().position(Option::is_none);
        if let [Some(a), Some(b)] = grown {
            let over = [a, b];
            let end = Interval::point(to);
            let there = [0, 1].map(|i| settle(&run.pair[i], &sheets[i], over[i], end));
            if least(square.apart(over)) > 0.0 {
                if to >= goal {
                    let angles = |d| [0, 1].map(|i| settle(&run.pair[i], &sheets[i], over[i], d));
                    return Ok((goal >= asked.1).then(|| angles(run.size)));
                }
                (psi, at) = (there, to);
                step *= LONGER;
                continue;
            }
            if greatest(square.apart(there)) < 0.0 {
                crossed = Some(to);
            }
            lost = None;
        }
        step = 0.5 * step.min(to - at);
        if step < goal * least_step || work.0 == 0 {
            if let Some(limit) = crossed.filter(|_| alone) {
                return Err(Lost::Stops(GrowthEnd::ContactsMeet, limit));
            }
            let out = lost.filter(|_| alone).and_then(|i| {
                let limit = runs_out(&run.pair[i], &sheets[i], (psi[i], at), goal, work)?;
                Some(Lost::Stops(GrowthEnd::FootRunsOut { support: i }, limit))
            });
            return Err(out.unwrap_or(Lost::At(at)));
        }
    }
}

/// **A bracket of one foot's angle over the setbacks `d`**, from its angle
/// `psi` at the least of them: `h` has its two signs at the bracket's ends
/// at every setback, the bracket holds `psi`, and `h` rises over it. So it
/// holds one foot at each setback, and the one that the last step ended on.
fn bracket(
    s: &Support,
    sheet: &Sheet,
    psi: Interval,
    d: Interval,
    work: &mut Work,
) -> Option<Interval> {
    let c = middle_of(psi);
    let mut half = 2.0 * psi.width() + BRACKET;
    for _ in 0..WIDENINGS {
        if !work.spend() || c.is_nan() || c.abs() + half >= WIDEST {
            return None;
        }
        let over = Interval::from_bounds(c - half, c + half);
        let low = sheet.miss(s, Interval::point(c - half), d).0;
        let high = sheet.miss(s, Interval::point(c + half), d).0;
        let rises = least(sheet.miss(s, over, d).1) > 0.0;
        if greatest(low) < 0.0 && least(high) > 0.0 {
            return (rises && within(psi - Interval::point(c), half)).then_some(over);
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
    for _ in 0..12 {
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
    limit: f64,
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
            if step.abs() < 1e-12 {
                break;
            }
        }
        p
    };
    let mut gap = GAP.0 * limit;
    let mut p = start;
    while at + gap <= limit && gap < GAP.1 * limit {
        let to = at + gap;
        gap *= 2.0;
        p = turning(to, p);
        let reach = (4.0 * (start - p).abs()).clamp(WALL.0, WALL.1);
        for wide in [reach, 2.0 * reach, 4.0 * reach] {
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
    /// A setback that every station of it is proved to reach.
    reached: f64,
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
            .total_cmp(&self.reached)
            .then_with(|| other.cell.cmp(&self.cell))
            .then_with(|| other.s.0.total_cmp(&self.s.0))
    }
}

/// Station ranges that both feet are carried over to the size asked for, in
/// no order, with the feet's angles there.
type Carried = Vec<Stations<[Interval; 2]>>;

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
    fn carried(&self, chain: &Layer, work: &mut Work) -> Result<Carried, GrowthRefusal> {
        let mut left: BinaryHeap<Part> = chain
            .spans
            .iter()
            .enumerate()
            .filter_map(|(cell, span)| {
                Some(Part {
                    reached: 0.0,
                    cell,
                    s: span.cover()?,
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
                && (part.reached >= known.limit * (1.0 - AGREE)
                    || part.halved >= HALVINGS
                    || work.0 == 0)
            {
                return Err(GrowthRefusal::Stops(known.stop(part.reached)));
            }
            let (goal, step) = ceiling.map_or((self.furthest(), LEAST_STEP), |known| {
                (known.limit, LEAST_STEP_BELOW_A_STOP)
            });
            let square = self.square(cell, part.s);
            let reached = match feet(self, &square, (goal, step), false, work) {
                Ok(Some(angles)) => {
                    carried.push((part.cell, part.s, angles));
                    continue;
                }
                // Carried to a stop that another station has, so that it is
                // no nearer here.
                Ok(None) => continue,
                Err(Lost::At(at) | Lost::Stops(_, at)) => at.max(part.reached),
            };
            // One station alone: a foot that runs out there runs out, and so
            // with two that meet.
            let mid = bracket_mid(part.s);
            let goal = (goal, LEAST_STEP_ALONE);
            let alone = feet(self, &self.square(cell, (mid, mid)), goal, true, work);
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
                    grown: reached.min(greatest(self.size)),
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

    fn flat_chord(&self, chain: &Layer, carried: &Carried, work: &mut Work) -> super::Reading {
        least_over(self, (chain, carried), (work, NARROWING), |on, e, known| {
            let square = Square::over(self, on, e);
            let known = self.narrowed(&square, known);
            (square.apart(known) * self.size, known)
        })
    }

    fn flat_fold(&self, chain: &Layer, carried: &Carried, work: &mut Work) -> super::Reading {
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
