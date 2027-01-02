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
        let (negative, positive) = (self.ends.1 < 0.0, self.ends.0 > 0.0);
        (negative != positive).then_some(positive)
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
        let from_core = (past.powi(2) + z.powi(2)).sqrt();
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
    /// and nothing of its width is in what is claimed. It ends at the window's
    /// ends, so it has no cap.
    ///
    /// At a point scalar `X` is `c`, and this is Newton's step from it. At a
    /// dual the tangent is that of the crossing, `−∂g/g′`: read over `X` where
    /// the value is read so.
    ///
    /// `None` where `X` would leave `window`, or `g′` reaches zero on it.
    fn held(&self, at: f64, window: Window) -> Option<T> {
        let c = placed::<T>(at);
        let here = self.standing(c);
        let step = c - here.off / here.rate;
        let (mut lo, mut hi) = step.structure_ends()?.pair();
        if lo.total_cmp(&hi).is_eq() {
            return Some(step);
        }
        let (mut from, mut to) = (at, at);
        loop {
            from = from.min(at - 2.0 * (at - lo));
            to = to.max(at + 2.0 * (hi - at));
            if !(window.ends.0 < from && to < window.ends.1) {
                return None;
            }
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
/// past the zero. Where a step leaves the window, the next place is the
/// window's half. It ends where the value does not read apart from zero (at a
/// point scalar, where it is zero) or reads as no number, where the step is too
/// short to move the place, or where the value reads at a new place what it
/// reads at the end that the place would replace: nothing between the two is
/// told apart, however fine the numbers are there.
///
/// It always ends. Each turn reads a place between the window's ends and makes
/// it one of them, so the window loses a number each time, and it has finitely
/// many. Where none is left between them it ends.
pub(super) fn sought(mut at: f64, window: Window, told: impl Fn(f64) -> Option<Told>) -> f64 {
    let (mut lo, mut hi) = window.ends;
    let (mut at_lo, mut at_hi) = (None, None);
    let (mut last, mut stride) = (f64::INFINITY, 1.0);
    if !(lo < at && at < hi) {
        at = bracket_mid((lo, hi));
    }
    while lo < at && at < hi {
        let Some(here) = told(at) else { break };
        let (end, end_told) = match here.positive() {
            None => break,
            Some(side) if side == window.falls => (&mut lo, &mut at_lo),
            Some(_) => (&mut hi, &mut at_hi),
        };
        if *end_told == Some(here) {
            break;
        }
        (*end, *end_told) = (at, Some(here));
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

/// **The step from a place to the scalar**: a parameter that the search chose
/// to read at.
pub(super) fn placed<T: Decide>(t: f64) -> T {
    T::from_place(t)
}
