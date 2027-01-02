//! **How often a line crosses a torus**, by where its distance off the tube
//! turns.
//!
//! Half the squared distance to the tube's core circle is
//! `D(t) = ½((ρ − R)² + z²)`, and the line is inside the tube where
//! `D < r²/2`. With `y` the way along the line from its point nearest the
//! centre,
//!
//! ```text
//! D′ = y − R·ρ′        D″ = 1 − R·V²/ρ³        V = (q − c)·(d × k)
//! ```
//!
//! `ρ` falls to the line's point nearest the axis and rises from it, so `D″` is
//! negative on one stretch of the line at most. `D` is convex up to it, concave
//! on it and convex past it, or convex throughout. On each piece `D′` is
//! monotone, so **`D` turns at most three times**: a least, a greatest and a
//! least. And `|ρ′| ≤ 1`, so every turn is within `R` of the centre's nearest
//! point, and past `R + r` of it the line is outside the tube.
//!
//! **Between two neighbouring turns `D` takes each value at most once.** So the
//! line crosses the tube once between two where its sides of the tube differ,
//! and not at all where they agree, and the side at each turn is the whole of
//! the count ([`LineOnTorus::parts`]). Each is a decision on the distance off
//! the tube. That is stationary there, so an error in where the turn is placed
//! reaches it only squared. A turn on the tube within the band is a touch.
//!
//! The radii are a ring's, `R > r`. So on a line through the axis, where `ρ`
//! has a corner and the concave stretch is that one point, the greatest is at
//! the axis and outside the tube.
//!
//! **At an enclosure a turn is somewhere else at each member of the inputs'
//! box.** So the side is read over a stretch of the line, and what is shown is
//! that every member's turns are in the stretches ([`Mark::clear`]): between
//! two of them `D′` has one sign at every member. Where that does not read
//! between two places the stretch runs on from the one to the other, and the
//! line there is on one side of the tube past the band or the count is refused.

use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Sign, bracket_mid};

use super::line_quadric::LineQuadricRead;
use super::torus_place::{LineOnTorus, Told, Window, placed, sought};
use crate::roots::{RootRefusal, Unsettled};

/// `D′`, `D″` and `ρ′` at a parameter of the line.
struct Lean<T> {
    slope: T,
    bend: T,
    away: T,
}

/// Whether a value reads positive or negative, at every member of its box;
/// `None` where it does neither.
fn positive<T: Decide>(value: T) -> Option<bool> {
    let (lo, hi) = value.structure_ends()?.pair();
    (lo > 0.0 || hi < 0.0).then_some(lo > 0.0)
}

/// A place on the line, and whether `D′`, `D″` and `ρ′` are positive there.
#[derive(Clone, Copy)]
struct Mark {
    at: f64,
    slope: Option<bool>,
    bend: Option<bool>,
    away: Option<bool>,
}

impl Mark {
    /// **No member turns between two places**, `self` the first.
    ///
    /// `D′` has one sign at both. On a convex or a concave piece it is monotone
    /// and keeps it. Falling at both it could rise between only by way of the
    /// place where the concave stretch starts, its greatest; so that one is not
    /// between them: the first is past it, or the second before it. Rising at
    /// both it is the same with the stretch's end, its least. Past the point
    /// nearest the axis is past the start, and before that point is before the
    /// end, wherever they are.
    fn clear(&self, next: &Self, convex: bool) -> bool {
        let (on_it, rises, falls) = (Some(false), Some(true), Some(false));
        let before = |m: &Self| m.away == Some(false) && m.bend == Some(true);
        let past = |m: &Self| m.away == Some(true) && m.bend == Some(true);
        self.slope == next.slope
            && match self.slope {
                None => false,
                Some(_) if convex => true,
                slope if slope == falls => {
                    self.away == Some(true) || self.bend == on_it || before(next)
                }
                slope => {
                    slope == rises && (next.away == Some(false) || next.bend == on_it || past(self))
                }
            }
    }
}

/// A place that a stretch is grown from: a turn, or an end of the concave
/// stretch that `D` does not turn on either side of, where a member of the box
/// may yet. `grain` is about how far the first place either way is to be.
struct Seed {
    at: f64,
    turns: bool,
    grain: f64,
}

/// A part of the line that holds turns, and the place it was grown from.
struct Stretch {
    at: f64,
    ends: (f64, f64),
}

/// The line as its turns are looked for: numbers at the middle of the inputs.
struct Shape {
    /// The line's point nearest the centre, and how far from it every turn is
    /// (`R·√A`, `A` the squared sine of the line to the axis).
    nearest: f64,
    within: f64,
    /// Where the line is outside the tube, either way from the nearest point.
    clear: f64,
    /// The concave stretch, if there is one.
    concave: Option<Concave>,
}

impl Shape {
    /// Two places that the line is outside the tube at and past, with every
    /// turn between them ([`LineOnTorus::ends_clear`]).
    fn clear(&self) -> (f64, f64) {
        (self.nearest - self.clear, self.nearest + self.clear)
    }
}

/// The stretch on which `D` is concave: its ends, `D′` at each, and its middle,
/// the line's point nearest the axis.
struct Concave {
    ends: (f64, f64),
    slopes: (f64, f64),
    middle: f64,
}

/// What [`LineOnTorus::parts`] answers.
type Parts = (Vec<(f64, Window)>, (f64, f64));

impl<T: Decide> LineOnTorus<T> {
    /// `D′` and `D″` at `t`.
    fn lean(&self, t: T) -> Lean<T> {
        let across = self.across(t);
        let rho = across.norm();
        let away = across.dot(self.leaning) / rho;
        Lean {
            away,
            slope: self.along + t - self.major * away,
            bend: T::one() - self.major * self.past_axis().powi(2) / rho.powi(3),
        }
    }

    /// `V`, the line's distance past the axis by the sine of its lean to it.
    fn past_axis(&self) -> T {
        self.across(T::zero()).cross(self.leaning).norm()
    }

    /// The line's [`Shape`]; `None` where a number of it has no middle.
    fn shape(&self) -> Option<Shape> {
        let sine = self.leaning.norm().middle()?;
        let past_axis = self.past_axis().middle()?;
        let major = self.major.middle()?;
        let nearest = -self.along.middle()?;
        let clear = 2.0 * (major + self.minor.middle()?);
        let within = major * sine;
        // `ρ³ < R·V²` is reached where `V² < R²·A³`. At the stretch's ends, with
        // `u³ = V²/(R²·A³)`, `ρ = R·A·u` and `ρ′ = ∓√(A·(1 − u))`.
        let limit = within.powi(2) * sine.powi(4);
        let concave = (past_axis.powi(2) < limit).then(|| {
            let u = cube_root(past_axis.powi(2) / limit);
            let leaning = placed::<T>(1.0 - u).sqrt().middle().unwrap_or(f64::NAN);
            let across = self.across(T::zero()).dot(self.leaning).middle();
            let middle = -across.unwrap_or(f64::NAN) / sine.powi(2);
            let half = within * u * leaning;
            let (p, q) = (middle - half, middle + half);
            Concave {
                ends: (p, q),
                slopes: (
                    p - nearest + within * leaning,
                    q - nearest - within * leaning,
                ),
                middle,
            }
        });
        Some(Shape {
            nearest,
            within,
            clear,
            concave,
        })
    }

    /// **Where `D` turns**, in order: one place or three, and with one the end
    /// of the concave stretch that it is not beside.
    fn seeds(&self, shape: &Shape) -> Vec<Seed> {
        let Shape {
            nearest,
            within,
            clear,
            ..
        } = *shape;
        let (lo, hi) = shape.clear();
        let turn = |at: f64, ends: (f64, f64), falls: bool| {
            let at = sought(at, Window { ends, falls }, |t| {
                let here = self.lean(placed(t));
                Told::of(here.slope, here.bend)
            });
            let here = self.lean(placed(at));
            let miss = (here.slope / here.bend).structure_ends();
            // Where `D″` is near zero it says nothing of where the next turn is.
            let grain = miss.map_or(0.0, |miss| {
                let miss = 2.0 * miss.lo().abs().max(miss.hi().abs());
                miss.min(clear * 2.0_f64.powi(-20))
            });
            Seed {
                at,
                turns: true,
                grain,
            }
        };
        let Some(Concave {
            ends: (p, q),
            slopes,
            middle,
        }) = shape.concave
        else {
            return vec![turn(nearest, (lo, hi), false)];
        };
        // From outside a least, Newton's steps near it from that side alone.
        let first = || turn(nearest - within, (lo, p.min(hi)), false);
        let last = || turn(nearest + within, (q.max(lo), hi), false);
        let still = |at: f64| Seed {
            at,
            turns: false,
            grain: (q - p) * 2.0_f64.powi(-20),
        };
        let mut seeds = match (slopes.0 > 0.0, slopes.1 < 0.0) {
            (true, true) => vec![first(), turn(middle, (p, q), true), last()],
            (true, false) => vec![first(), still(q)],
            _ => vec![still(p), last()],
        };
        seeds.retain(|seed| lo < seed.at && seed.at < hi);
        seeds
    }

    fn mark(&self, at: f64) -> Mark {
        let here = self.lean(placed(at));
        Mark {
            at,
            slope: positive(here.slope),
            bend: positive(here.bend),
            away: positive(here.away),
        }
    }

    /// **Stretches of the line that hold every turn of every member**, in order
    /// (module docs). At a point scalar each is a turn itself.
    fn stretches(&self, shape: &Shape) -> Vec<Stretch> {
        let mut seeds = self.seeds(shape);
        let (lo, hi) = shape.clear();
        let whole = T::between(placed(lo), placed(hi));
        if whole
            .structure_ends()
            .is_some_and(|ends| ends.lo().total_cmp(&ends.hi()).is_eq())
        {
            seeds.retain(|seed| seed.turns);
            return (seeds.iter())
                .map(|&Seed { at, .. }| Stretch { at, ends: (at, at) })
                .collect();
        }
        let convex = self.bends_up(whole);
        // The gap past each seed, and the one before the first, if it is clear.
        let gaps: Vec<Option<(f64, f64)>> = (0..=seeds.len())
            .map(|i| {
                let before = i.checked_sub(1).map(|i| &seeds[i]);
                self.gap((lo, before), (hi, seeds.get(i)), convex)
            })
            .collect();
        let mut stretches: Vec<Stretch> = Vec::new();
        let mut open: Option<(f64, usize)> = None;
        for (i, seed) in seeds.iter().enumerate() {
            let (from, _) = *open.get_or_insert_with(|| (gaps[i].map_or(lo, |gap| gap.1), i));
            let to = match gaps[i + 1] {
                Some(gap) => gap.0,
                None if i + 1 == seeds.len() => hi,
                None => continue,
            };
            let (_, first) = open.take().unwrap_or((from, i));
            let alone = first == i;
            let at = if alone {
                seed.at
            } else {
                bracket_mid((from, to))
            };
            let still = seeds[first..=i].iter().any(|seed| !seed.turns);
            if !(still && self.leans_one_way(at, (from, to))) {
                stretches.push(Stretch {
                    at,
                    ends: (from, to),
                });
            }
        }
        stretches
    }

    /// Whether every member is outside the tube at `lo` and before it, and at
    /// `hi` and past it, and turns only between them: each is past `R + r` of
    /// the line's point nearest the centre.
    fn ends_clear(&self, (lo, hi): (f64, f64)) -> bool {
        let along = |t| self.along + placed::<T>(t);
        let reach = self.major + self.minor;
        positive(along(lo) + reach) == Some(false) && positive(along(hi) - reach) == Some(true)
    }

    /// Whether `D` is convex all along `whole`, at every member.
    fn bends_up(&self, whole: T) -> bool {
        let limit = self.major.powi(2) * self.leaning.norm_squared().powi(3);
        positive(self.past_axis().powi(2) - limit) == Some(true)
            || positive(self.lean(whole).bend) == Some(true)
    }

    /// **A part of the line between two seeds where no member turns**, as near
    /// to each as it reads; `None` where none does. A seed that is not there is
    /// the line's own end, `lo` or `hi`.
    fn gap(
        &self,
        (lo, before): (f64, Option<&Seed>),
        (hi, after): (f64, Option<&Seed>),
        convex: bool,
    ) -> Option<(f64, f64)> {
        let (first, last) = (before.map_or(lo, |s| s.at), after.map_or(hi, |s| s.at));
        let least = |seed: &Seed| {
            let next = seed.at.next_up() - seed.at;
            if seed.grain.is_finite() {
                seed.grain.max(next)
            } else {
                next
            }
        };
        let (mut up, mut down) = (before.map_or(0.0, least), after.map_or(0.0, least));
        let (mut from, mut to) = (self.mark(first + up), self.mark(last - down));
        while from.at < to.at {
            if from.clear(&to, convex) {
                return Some((from.at, to.at));
            }
            // The one that does not read goes on, or both.
            let (from_reads, to_reads) = (from.slope.is_some(), to.slope.is_some());
            let on = before.is_some() && (!from_reads || to_reads);
            let back = after.is_some() && (!to_reads || from_reads);
            if on {
                up *= 2.0;
                from = self.mark(first + up);
            }
            if back {
                down *= 2.0;
                to = self.mark(last - down);
            }
            if !on && !back {
                break;
            }
        }
        None
    }

    /// Whether `D′` keeps one sign over a stretch about `at`, at every member.
    fn leans_one_way(&self, at: f64, (from, to): (f64, f64)) -> bool {
        let over = T::between(placed(from), placed(to));
        let slope = self.lean(placed(at)).slope + self.lean(over).bend * (over - placed(at));
        positive(slope).is_some()
    }

    /// The distance off the tube all over a stretch: by the mean value theorem
    /// from `at`, met with what it reads there plainly. Only the plain one
    /// reads where the line meets the axis.
    fn off_over(&self, stretch: &Stretch) -> T {
        let Stretch {
            at,
            ends: (from, to),
        } = *stretch;
        let here = self.standing(placed(at));
        if from.total_cmp(&to).is_eq() {
            return here.off;
        }
        let over = T::between(placed(from), placed(to));
        let wide = self.standing(over);
        if wide.rate.structure_ends().is_none() {
            return wide.off;
        }
        T::meet_readings(here.off + wide.rate * (over - placed(at)), || wide.off)
    }

    /// **The parts of the line that hold one crossing each**, in order, a place
    /// to look from in each, and the two places that the line crosses nowhere
    /// past (module docs).
    ///
    /// # Errors
    ///
    /// [`Unsettled::Tangency`]: a turn is on the tube, within the band.
    /// [`RootRefusal::Escalated`]: one is in the band's gap, or its side is not
    /// the same at every member. [`Unsettled::Reach`]: the box is as wide as the
    /// torus.
    pub(super) fn parts(&self, band: Band) -> Result<Parts, RootRefusal> {
        let shape = self.shape().ok_or(Unsettled::Reach)?;
        let (lo, hi) = shape.clear();
        if !self.ends_clear((lo, hi)) {
            return Err(Unsettled::Reach.into());
        }
        let mut parts = Vec::new();
        let (mut from, mut outside) = (lo, true);
        let mut inside = None;
        for stretch in self.stretches(&shape) {
            let off = Margin::of(self.off_over(&stretch));
            // question-mark: not-a-search — the count needs the side at every turn.
            let side =
                match decide(LineQuadricRead::TorusTurn, off, band).map_err(|e| e.erased())? {
                    Sign::Zero => return Err(Unsettled::Tangency.into()),
                    side => side == Sign::Positive,
                };
            if side != outside {
                let about = if side { inside } else { Some(stretch.at) };
                parts.push((about, (from, stretch.ends.0), outside));
            }
            (from, outside) = (stretch.ends.1, side);
            if !side {
                inside = Some(stretch.at);
            }
        }
        if !outside {
            parts.push((inside, (from, hi), false));
        }
        let parts = parts
            .into_iter()
            .map(|(about, ends, falls)| {
                let near = about.and_then(|about| self.near(about, falls));
                let near = near.unwrap_or_else(|| bracket_mid(ends));
                (near, Window { ends, falls })
            })
            .collect();
        Ok((parts, (lo, hi)))
    }

    /// **About where the line leaves the tube to one side of `turn`**, a least
    /// inside it: where `D` would if it bent as it does there.
    fn near(&self, turn: f64, before: bool) -> Option<f64> {
        let at = placed::<T>(turn);
        let off = self.standing(at).off;
        let deep = -off * (off + self.minor + self.minor);
        let half = (deep / self.lean(at).bend).sqrt().middle()?;
        Some(if before { turn - half } else { turn + half })
    }
}

/// The cube root of a number from zero to one: Newton's steps from above it,
/// which fall until rounding stops them.
fn cube_root(x: f64) -> f64 {
    if x == 0.0 {
        return 0.0;
    }
    let mut root = (x + 2.0) / 3.0;
    loop {
        let next = root - (root - x / root.powi(2)) / 3.0;
        if next < root {
            root = next;
        } else {
            return root;
        }
    }
}
