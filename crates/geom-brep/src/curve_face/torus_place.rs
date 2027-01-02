//! **Where a line crosses a torus**, read on the line's own distance to it.
//!
//! A crossing is a zero of
//!
//! ```text
//! g(t) = √((ρ − R)² + z²) − r
//! ```
//!
//! the distance off the tube at the line's parameter `t`, with `ρ` and `z` the
//! point's distance from the axis and height along it. It is a length that
//! cancels nothing of the size of `R²`, so a crossing on it is off by a
//! rounding of the point over the line's sine there.
//!
//! **How many there are, and a part of the line about each, is what the places
//! where `g` turns say** ([`super::torus_turns`]). Here each is placed.
//!
//! **At an enclosure the crossing is shown to be in the answer**
//! ([`LineOnTorus::held`]), at every member of the inputs' box. The search only
//! proposes, and its comparisons are on numbers it chose, the same at every
//! member. What is read of the box is the inclusion, and it holds at every
//! member or refuses.

use geom_core::{Band, Decide, Vec3, bracket_mid};

use super::line_quadric::TorusCrossing;
use crate::roots::{RootRefusal, Unsettled};

/// A line stated from a torus's centre, against the torus: each part of it
/// along the axis and across it by itself, so that a stretch of the line is no
/// wider across than the line leans.
pub(super) struct LineOnTorus<T: Decide> {
    /// Where `t = 0` is: its height along the axis and its offset across it.
    height: T,
    offset: Vec3<T>,
    /// The same two parts of the line's direction.
    climb: T,
    pub(super) leaning: Vec3<T>,
    /// How far along the line `t = 0` is from its point nearest the centre.
    pub(super) along: T,
    pub(super) major: T,
    pub(super) minor: T,
}

/// `g` at a parameter, positive outside the tube, and its rate `g′` along the
/// line.
#[derive(Clone, Copy)]
pub(super) struct Standing<T> {
    pub(super) off: T,
    pub(super) rate: T,
}

/// What a search reads at a place: the ends of the value whose zero it is
/// after, one number at a point scalar, and the middle of Newton's step to it.
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Told {
    ends: (f64, f64),
    step: f64,
}

impl Told {
    pub(super) fn of<T: Decide>(value: T, rate: T) -> Option<Self> {
        Some(Self {
            ends: value.structure_ends()?.pair(),
            step: (value / rate).middle().unwrap_or(f64::NAN),
        })
    }

    /// Whether the value reads positive, or negative; `None` where it does not
    /// read apart from zero.
    fn positive(self) -> Option<bool> {
        if self.ends.0 > 0.0 {
            Some(true)
        } else if self.ends.1 < 0.0 {
            Some(false)
        } else {
            None
        }
    }
}

/// A part of the line that holds one zero of a value: its ends, and whether
/// the value is positive before it and negative past it.
#[derive(Clone, Copy)]
pub(super) struct Window {
    pub(super) ends: (f64, f64),
    pub(super) falls: bool,
}

impl<T: Decide> LineOnTorus<T> {
    /// `line` against the torus of radii `major` and `minor` about `torus`, its
    /// centre and axis.
    pub(super) fn new(line: geom::Line<T>, torus: geom::Line<T>, (major, minor): (T, T)) -> Self {
        let (from, dir, k) = (line.origin - torus.origin, line.dir.get(), torus.dir.get());
        let (height, climb) = (from.dot(k), dir.dot(k));
        Self {
            height,
            offset: from - k * height,
            climb,
            leaning: dir - k * climb,
            along: from.dot(dir),
            major,
            minor,
        }
    }

    /// **The line's crossings with the torus**, in order: one in each part of the
    /// line that [`Self::parts`] says holds one.
    ///
    /// # Errors
    ///
    /// Those of [`Self::parts`]. [`Unsettled::Reach`]: the crossing in one is
    /// not shown to be anywhere in it.
    pub(super) fn crossings(&self, band: Band) -> Result<Vec<TorusCrossing<T>>, RootRefusal> {
        let (parts, clear) = self.parts(band)?;
        let mut crossings = Vec::with_capacity(parts.len());
        for (near, window) in parts {
            let at = sought(near, window, |t| {
                let here = self.standing(placed(t));
                Told::of(here.off, here.rate)
            });
            let inner = |end: f64, clear: f64| end.total_cmp(&clear).is_ne().then(|| placed(end));
            crossings.push(TorusCrossing {
                t: self.held(at, window).ok_or(Unsettled::Reach)?,
                enters: window.falls,
                between: (inner(window.ends.0, clear.0), inner(window.ends.1, clear.1)),
            });
        }
        Ok(crossings)
    }

    /// The point at `t` as it stands off the axis.
    pub(super) fn across(&self, t: T) -> Vec3<T> {
        self.offset + self.leaning * t
    }

    /// The distance off the tube at `t`, and its rate.
    pub(super) fn standing(&self, t: T) -> Standing<T> {
        let (across, z) = (self.across(t), self.height + self.climb * t);
        let rho = across.norm();
        let past = rho - self.major;
        let from_core = crate::implicit::core_circle_distance((rho, z), self.major);
        Standing {
            off: from_core - self.minor,
            rate: (past * across.dot(self.leaning) / rho + z * self.climb) / from_core,
        }
    }

    /// **The crossing about the place `c`**: `c − g(c)/g′(X)`, `X` a stretch
    /// about `c`.
    ///
    /// By the mean value theorem `g(c) = g′(ξ)·(c − t)` for a crossing `t` in
    /// `X`, so the answer holds every crossing that is in `X`. Where it lies
    /// inside `X`, `t ↦ c − g(c)/s(t)`, with `s(t)` the mean of `g′` from `t` to
    /// `c`, takes `X` into itself, so it leaves a point where it stands, and
    /// that point is a crossing. This is said of each member of the inputs'
    /// box by itself. `X` is a guess that doubles until the answer lies in it,
    /// cut at the window's ends, and nothing of its width is in what is claimed.
    /// Each turn it is twice as long on the side that the answer passed it, or
    /// it is at the window's end there and grows no more, and nothing is
    /// answered.
    ///
    /// No row goes red without the inclusion, or without the doubling: of 71,000
    /// members of boxes drawn at large and 9,600 beside a tangency, none was
    /// missed by the first guess's answer. They are here for the argument.
    ///
    /// **At a point scalar the answer is a place, and it is on the line and the
    /// torus to a rounding**: the search's, or Newton's step from it where the
    /// distance reads less there. Along the line it is as near the crossing as
    /// the distance is steep there, and no nearer (`crates/geom-core/README.md`,
    /// DL5.2). Where the line's distance has an inflection on the tube, `g′` is
    /// a rounding at the crossing and Newton's step a rounding over a rounding,
    /// which may be anywhere. So it is read before it is taken.
    ///
    /// At a dual the tangent is that of the crossing, `−∂g/g′`: about the place
    /// that is answered at a point scalar, and over `X` where the value is read
    /// so.
    ///
    /// `None` where the answer is not in `window`, or `g′` reaches zero on `X`.
    pub(super) fn held(&self, at: f64, window: Window) -> Option<T> {
        let (first, last) = window.ends;
        let c = placed::<T>(at);
        let here = self.standing(c);
        let step = c - here.off / here.rate;
        if reads_numbers::<T>() {
            let miss = |at: f64| {
                let off = self.standing(placed(at)).off.middle();
                off.map_or(f64::INFINITY, f64::abs)
            };
            let nearer = |step: &f64| first < *step && *step < last && miss(*step) < miss(at);
            let place = step.middle().filter(nearer).unwrap_or(at);
            let here = self.standing(placed(place));
            let moves = (here.off - placed(here.off.middle()?)) / here.rate;
            moves.middle()?;
            return (first < place && place < last).then(|| placed::<T>(place) - moves);
        }
        let (mut lo, mut hi) = step.structure_ends()?.pair();
        let (mut from, mut to) = (at, at);
        loop {
            let grown = (
                from.min(at - 2.0 * (at - lo)).max(first),
                to.max(at + 2.0 * (hi - at)).min(last),
            );
            if grown == (from, to) {
                return None;
            }
            (from, to) = grown;
            let over = T::between(placed(from), placed(to));
            let wide = self.standing(over);
            let found = c - here.off / wide.rate;
            (lo, hi) = found.structure_ends()?.pair();
            if from <= lo && hi <= to {
                return Some(T::meet_readings(over - wide.off / wide.rate, || found));
            }
        }
    }
}

/// **The place in `window` where a value changes sign**, from `at`: a
/// proposal, and what it is used for reads it again.
///
/// It takes Newton's step while each is at most half of the last. Where one is
/// not, the place is a rounding from the zero and the window's other end may be
/// far, so it strides that step twice as long, and twice again, until it is
/// past the zero. Where a stride leaves the window or is no number, the next
/// place is the window's half. It stops early where the value does not read
/// apart from zero (at a point scalar, where it is zero) or reads as no number,
/// and where it reads at a new place what it reads at the end that the place
/// would replace: nothing between the two is told apart, however fine the
/// numbers are there.
///
/// It ends by what it loops on: a place strictly between the window's ends,
/// which then becomes one of them. Each turn leaves fewer numbers between them,
/// and where none is left there is no place to read.
pub(super) fn sought(mut at: f64, window: Window, read: impl Fn(f64) -> Option<Told>) -> f64 {
    let (mut lo, mut hi) = window.ends;
    // What was read where each end stands, once a place has become it.
    let (mut read_lo, mut read_hi) = (None, None);
    let (mut last, mut stride) = (f64::INFINITY, 1.0);
    if !(lo < at && at < hi) {
        at = bracket_mid((lo, hi));
    }
    while lo < at && at < hi {
        let Some(here) = read(at) else { break };
        let Some(positive) = here.positive() else {
            break;
        };
        let (end, read_end) = if positive == window.falls {
            (&mut lo, &mut read_lo)
        } else {
            (&mut hi, &mut read_hi)
        };
        if *read_end == Some(here) {
            break;
        }
        (*end, *read_end) = (at, Some(here));
        stride = if here.step.abs() <= 0.5 * last {
            1.0
        } else {
            2.0 * stride
        };
        last = here.step.abs();
        let next = at - stride * here.step;
        if next == at {
            break;
        }
        at = if lo < next && next < hi {
            next
        } else {
            (last, stride) = (f64::INFINITY, 1.0);
            bracket_mid((lo, hi))
        };
    }
    at
}

/// **Whether the scalar reads each value as one number**, so that a stretch of
/// the line is a place of it.
pub(super) fn reads_numbers<T: Decide>() -> bool {
    T::between(T::zero(), T::one())
        .structure_ends()
        .is_some_and(|ends| ends.lo().total_cmp(&ends.hi()).is_eq())
}

/// **The step from a place to the scalar**: a parameter that the search chose
/// to read at.
pub(super) fn placed<T: Decide>(t: f64) -> T {
    T::from_place(t)
}
