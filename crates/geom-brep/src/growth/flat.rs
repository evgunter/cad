//! **A chamfer's growth**: at every station of the edge the foot on each
//! support moves out from it along the support, in the plane square to the
//! edge, as the setback grows from nothing.
//!
//! In that plane, with `m` the support's slope at the station and `b` the
//! way into its face, the points at the setback `δ` are `e + δ·w(ψ)`,
//! `w = b·cos ψ + m·sin ψ`. The foot is where the support's distance is
//! zero, so where `h(ψ, δ) = φ(e + δ·w)/δ = sin ψ + (δ/2)·φ″(w, w)` is, the
//! bend taken somewhere between the edge and the foot; at `δ = 0` it is
//! `ψ = 0` alone. Where `h` rises with `ψ` at each of its zeros the foot
//! goes on; it runs out where it does not.

use geom_core::interval::certification::Certification;
use geom_core::interval::middle_of;
use geom_core::{Interval, bracket_mid};

use super::read::{Stations, bends_along, larger, least_over};
use super::support::{Support, length};
use super::tube::{Cell, Track, jets};
use super::{
    Grown, Growth, GrowthRefusal, Piece, Run, Section, Stop, StopKind, V3, Work, boxed, greatest,
    least, middle, point_at, within,
};

/// How many steps each reading of the grown flat may take.
const READING: u32 = 40_000;
/// How many brackets the feet of one flat may take.
const FEET: u32 = 120_000;
/// How often a flat's decided margin is halved again.
const NARROWING: u32 = 1_000;
/// How often a station range, or a step of the setback, is halved.
const HALVINGS: u32 = 24;
/// The farthest a foot is followed from its face's own direction at the
/// edge, in radians: short of a right angle past it either way, and past
/// any foot whose support bends away by less than a half turn.
const WIDEST: f64 = 3.0;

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
            if !(least(pace) > 0.0) {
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

/// Why a foot was not carried to the size asked for.
enum Lost {
    /// It is proved to run out, by this setback.
    Out(Interval),
    /// Not over this range of stations: carried to this setback alone.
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

/// **The foot's angle over the setbacks up to `size`**, for the stations
/// of `sheet`: an enclosure at the final size. `alone` where that is one
/// station: a foot that is not carried there is followed to where it runs
/// out, and a range of them is left to be cut shorter.
fn foot(
    run: &Run,
    i: usize,
    sheet: &Sheet,
    alone: bool,
    work: &mut Work,
) -> Result<Interval, Lost> {
    let s = &run.pair[i];
    let goal = greatest(run.size) + run.band.escalate();
    let asked = run.size;
    let (mut at, mut step) = (0.0_f64, goal * 0.25);
    let mut psi = Interval::zero();
    let mut answer = None;
    while at < goal {
        let until = if at < greatest(asked) {
            greatest(asked)
        } else {
            goal
        };
        let to = if until - at < 1.25 * step {
            until
        } else {
            at + step
        };
        let d = Interval::from_bounds(at, to);
        // A bracket at whose ends `h` has its two signs at every setback
        // of the step, which holds the foot's angle at the step's start,
        // and over which `h` rises: one foot at each setback, and the one
        // the last step ended on.
        let grown = {
            let c = middle_of(psi);
            let mut half = 2.0 * psi.width() + 1e-3;
            let mut found = None;
            for _ in 0..7 {
                if !work.spend() || !(c.abs() + half < WIDEST) {
                    break;
                }
                let over = Interval::from_bounds(c - half, c + half);
                let low = sheet.miss(s, Interval::point(c - half), d).0;
                let high = sheet.miss(s, Interval::point(c + half), d).0;
                let rises = least(sheet.miss(s, over, d).1) > 0.0;
                if greatest(low) < 0.0 && least(high) > 0.0 {
                    found = (rises && within(psi - Interval::point(c), half)).then_some(over);
                    break;
                }
                if !rises {
                    break;
                }
                half *= 4.0;
            }
            found
        };
        if let Some(over) = grown {
            psi = settle(s, sheet, over, Interval::point(to));
            at = to;
            if at >= greatest(asked) && answer.is_none() {
                answer = Some(settle(s, sheet, over, asked));
            }
            step *= 1.6;
        } else {
            step = 0.5 * (to - at);
            if step < goal * if alone { 1e-4 } else { 3e-2 } || work.0 == 0 {
                let out = alone.then(|| runs_out(run, s, sheet, (psi, at), work));
                return Err(match out.flatten() {
                    Some(size) => Lost::Out(size),
                    None => Lost::At(at),
                });
            }
        }
    }
    answer.ok_or(Lost::At(at))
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
        if psi.width() > 0.7 * was {
            break;
        }
    }
    psi
}

/// **The foot runs out**, at one station: from its angle `psi` at the
/// setback `at` it would go on, at every setback, between two walls that
/// `h` is not zero on; and at the setback returned `h` is zero nowhere
/// between them.
fn runs_out(
    run: &Run,
    s: &Support,
    sheet: &Sheet,
    (psi, at): (Interval, f64),
    work: &mut Work,
) -> Option<Interval> {
    let start = middle_of(psi);
    let slope = |p: f64, d: f64| {
        let (h, r) = sheet.miss(s, Interval::point(p), Interval::point(d));
        (middle_of(h), middle_of(r))
    };
    // Follow the least of `|h|` in the angle: Newton on the slope, by
    // differences.
    let turning = |d: f64, mut p: f64| {
        for _ in 0..40 {
            let e = 1e-5;
            let r = slope(p, d).1;
            let bend = (slope(p + e, d).1 - slope(p - e, d).1) / (2.0 * e);
            let step = (r / bend).clamp(-0.2, 0.2);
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
    let limit = least(run.size);
    let mut gap = 1e-7 * limit;
    let mut p = start;
    while at + gap <= limit && gap < 0.1 * limit {
        let to = at + gap;
        gap *= 2.0;
        p = turning(to, p);
        let reach = (4.0 * (start - p).abs()).clamp(0.02, 0.5);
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
                if halved > 16 {
                    clear = false;
                    break;
                }
                let mid = 0.5 * (x + y);
                left.push((x, mid, halved + 1));
                left.push((mid, y, halved + 1));
            }
            if clear {
                return Some(Interval::from_bounds(at, to));
            }
        }
    }
    None
}

impl Run {
    pub(super) fn flat(&self, track: Track, work: &mut Work) -> Result<Growth, GrowthRefusal> {
        let undecided = |grown: f64, at: V3| GrowthRefusal::Undecided {
            grown,
            at: point_at(middle(at)),
        };
        if !(least(self.size) > 0.0 && greatest(self.size).is_finite()) {
            return Err(undecided(0.0, track.start.place()));
        }
        let chain = self
            .chain_at(&track, 0.0, work)
            .map_err(|at| undecided(0.0, at))?;
        let work = &mut Work(FEET);
        // Every station's feet, the range of stations halved until both
        // are carried over all of it.
        let mut left: Vec<(usize, (f64, f64), u32)> = chain
            .cells
            .iter()
            .enumerate()
            .rev()
            .map(|(i, c)| (i, (-c.h, c.h), 0))
            .collect();
        // The ranges both feet are proved over, for the readings below.
        let mut proved: Vec<Stations<[Interval; 2]>> = Vec::new();
        let mut sections = Vec::new();
        let mut swept = Vec::new();
        let stops = |i: usize, size: Interval, at: V3| {
            GrowthRefusal::Stops(Stop {
                kind: StopKind::FootRunsOut(i),
                size,
                at: point_at(middle(at)),
            })
        };
        while let Some((cell, (a, b), halved)) = left.pop() {
            let on = |s: Interval| chain.cells[cell].over(&self.pair, s, Interval::zero());
            let e = on(Interval::from_bounds(a, b));
            let square = Square::over(self, (&chain.cells[cell], Interval::from_bounds(a, b)), e);
            let feet = [0, 1].map(|i| {
                let sheet = Sheet::new(&square, i);
                foot(self, i, &sheet, a == b, work).map(|psi| (sheet, psi))
            });
            match feet {
                [Ok((sa, pa)), Ok((sb, pb))] => {
                    let feet = [
                        sa.e + sa.toward(pa) * self.size,
                        sb.e + sb.toward(pb) * self.size,
                    ];
                    swept.push(Piece {
                        bounds: boxed(super::padded(e, greatest(self.size))),
                        sizes: Interval::hull(Interval::zero(), self.size),
                        place: swept.len(),
                        ends: chain.beside_the_ends(cell, Interval::from_bounds(a, b)),
                    });
                    proved.push((cell, (a, b), [pa, pb]));
                    sections.push(Section {
                        center: boxed(e),
                        contacts: feet.map(boxed),
                    });
                }
                feet => {
                    // One station alone: a foot that runs out there runs
                    // out.
                    let mid = bracket_mid((a, b));
                    let e = on(Interval::point(mid));
                    let square = Square::over(self, (&chain.cells[cell], Interval::point(mid)), e);
                    for (i, lost) in feet.iter().enumerate() {
                        if lost.is_err()
                            && let sheet = Sheet::new(&square, i)
                            && let Err(Lost::Out(size)) = foot(self, i, &sheet, true, work)
                        {
                            return Err(stops(i, size, e));
                        }
                    }
                    if halved >= HALVINGS || !(a < mid && mid < b) || work.0 == 0 {
                        // A foot that runs out at any one station refutes
                        // the flat, whatever is not settled at this one.
                        let mut last = Work(READING);
                        for cell in &chain.cells {
                            let e = cell.over(&self.pair, Interval::zero(), Interval::zero());
                            let square = Square::over(self, (cell, Interval::zero()), e);
                            for i in [0, 1] {
                                let sheet = Sheet::new(&square, i);
                                if let Err(Lost::Out(size)) = foot(self, i, &sheet, true, &mut last)
                                {
                                    return Err(stops(i, size, e));
                                }
                            }
                        }
                        let grown = feet.iter().fold(greatest(self.size), |least, f| match f {
                            Err(Lost::At(d)) => least.min(*d),
                            Err(Lost::Out(d)) => least.min(super::least(*d)),
                            Ok(_) => least,
                        });
                        return Err(undecided(grown, e));
                    }
                    left.push((cell, (mid, b), halved + 1));
                    left.push((cell, (a, mid), halved + 1));
                }
            }
        }
        // Both lengths are read in the plane square to the edge off the
        // supports' own slopes, whose angle and bends are numbers there: no
        // direction is subtracted from another over a range of stations. A
        // foot's angle over some stations holds it at each of them, and is
        // narrowed from there.
        let narrowed = |square: &Square, known: &[Interval; 2]| {
            [0, 1].map(|i| settle(&self.pair[i], &Sheet::new(square, i), known[i], self.size))
        };
        let own = || Work(READING);
        let over = (&chain, proved.as_slice());
        let chord = least_over(self, over, (&mut own(), NARROWING), |on, e, known| {
            let square = Square::over(self, on, e);
            let known = narrowed(&square, known);
            let [(sa, ca), (sb, cb)] = known.map(sin_cos);
            let [a, b] = square.m;
            let (sin, cos) = (length(a.cross(b)), a.dot(b));
            let (s, c) = (sa * cb + ca * sb, ca * cb - sa * sb);
            let two = Interval::point(2.0);
            let chord = (two * (Interval::one() + cos * c - sin * s)).sqrt() * self.size;
            (chord, known)
        });
        let fold = least_over(self, over, (&mut own(), NARROWING), |on, e, known| {
            let square = Square::over(self, on, e);
            let known = narrowed(&square, known);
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
        });
        Ok(Growth {
            grown: Grown::Flat,
            size: self.size,
            chord,
            fold,
            sections,
            swept,
        })
    }
}
