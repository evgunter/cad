//! **Where a line crosses a torus**, read on the line's own distance to it.
//!
//! The line's quartic ([`super::line_quadric::LineTorusQuartic`]) says how many
//! crossings there are. Its roots are no places: its coefficients are
//! differences of terms in `R²` and `R⁴`, so they move a root by a rounding of
//! `R²/r`, and its biquadratic arm solves a neighbouring quartic. Here they
//! only say where to look. A crossing is a zero of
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
//! **Every crossing is held, and none twice.** The quartic's roots in order are
//! parted half way between each two. In each window `g` has opposite signs at
//! the two ends, or nothing is answered, so each holds a crossing; the windows
//! are disjoint and as many as the certified count, so each holds one.
//!
//! **At an enclosure the crossing is shown to be in the answer**
//! ([`LineOnTorus::held`]), at every member of the inputs' box. The search only
//! proposes, and its comparisons are on numbers it chose, the same at every
//! member. What is read of the box is the two signs at each window's ends and
//! the inclusion, and each holds at every member or refuses.

use geom_core::{Decide, UnitVec3, Vec3, bracket_mid};

use crate::roots::{Found, RootRefusal, Roots, Unsettled};

/// A line stated from a torus's centre, against the torus.
pub(super) struct LineOnTorus<T: Decide> {
    from_centre: Vec3<T>,
    dir: UnitVec3<T>,
    axis: UnitVec3<T>,
    major: T,
    minor: T,
}

/// `g` at a parameter, positive outside the tube, and its rate `g′` along the
/// line.
#[derive(Clone, Copy)]
struct Standing<T> {
    off: T,
    rate: T,
}

/// What the search reads of a [`Standing`]: `g`'s ends, one number at a point
/// scalar, and the middle of Newton's step.
#[derive(Clone, Copy, PartialEq)]
struct Told {
    off: (f64, f64),
    step: f64,
}

impl Told {
    fn of<T: Decide>(standing: Standing<T>) -> Option<Self> {
        Some(Self {
            off: standing.off.structure_ends()?.pair(),
            step: (standing.off / standing.rate).middle().unwrap_or(f64::NAN),
        })
    }

    /// Whether `g` reads outside the tube, or inside it; `None` where it does
    /// not read apart from zero.
    fn outside(self) -> Option<bool> {
        if self.off.0 > 0.0 {
            Some(true)
        } else if self.off.1 < 0.0 {
            Some(false)
        } else {
            None
        }
    }
}

/// The part of the line that holds one crossing: its ends, and whether the
/// line comes into the tube there or leaves it.
#[derive(Clone, Copy)]
struct Window {
    ends: (f64, f64),
    enters: bool,
}

impl<T: Decide> LineOnTorus<T> {
    /// `line` against the torus of radii `major` and `minor` about `torus`, its
    /// centre and axis.
    pub(super) fn new(line: geom::Line<T>, torus: geom::Line<T>, (major, minor): (T, T)) -> Self {
        Self {
            from_centre: line.origin - torus.origin,
            dir: line.dir,
            axis: torus.dir,
            major,
            minor,
        }
    }

    /// **The line's crossings with the torus**, ascending, one near each of
    /// `roots`, the certified count of them (module docs).
    ///
    /// # Errors
    ///
    /// [`Unsettled::Unparted`]: a window's ends do not read on either side of
    /// the tube. [`Unsettled::Reach`]: the crossing in one is not shown to be
    /// anywhere in it.
    pub(super) fn crossings<const N: usize>(
        &self,
        roots: &Found<T, N>,
    ) -> Result<Roots<T, N>, RootRefusal> {
        let mut near = Vec::with_capacity(N);
        for root in roots.roots() {
            near.push(root.middle().ok_or(Unsettled::Reach)?);
        }
        near.sort_by(f64::total_cmp);
        let whole = (self.major + self.minor).middle().ok_or(Unsettled::Reach)?;
        let mut answers = Vec::with_capacity(N);
        for (i, &at) in near.iter().enumerate() {
            // A root is within the ring's own reach `R + r` of the line's nearest
            // point to its centre, so four of them past it is outside the tube.
            let lo = match i.checked_sub(1) {
                Some(before) => bracket_mid((near[before], at)),
                None => at - 4.0 * whole,
            };
            let hi = match near.get(i + 1) {
                Some(&after) => bracket_mid((at, after)),
                None => at + 4.0 * whole,
            };
            let window = Window {
                ends: (lo, hi),
                enters: i % 2 == 0,
            };
            let at = self.sought(at, window)?;
            answers.push(self.held(at, window).ok_or(Unsettled::Reach)?);
        }
        Ok(Roots::of(&answers).unwrap_or_else(|| unreachable!("one crossing a root")))
    }

    /// The distance off the tube at `t`, and its rate.
    fn standing(&self, t: T) -> Standing<T> {
        let (d, k) = (self.dir.get(), self.axis.get());
        let at = self.from_centre + d * t;
        let z = at.dot(k);
        let across = at - k * z;
        let rho = across.norm();
        let past = rho - self.major;
        let from_core = (past.powi(2) + z.powi(2)).sqrt();
        Standing {
            off: from_core - self.minor,
            rate: (past * across.dot(d) / rho + z * d.dot(k)) / from_core,
        }
    }

    /// **The place in `window` where `g` changes sign**, from `at`: a proposal,
    /// which [`Self::held`] reads.
    ///
    /// It takes Newton's step while each is at most half of the last. Where one
    /// is not, the place is a rounding from the crossing and the window's other
    /// end may be far, so it strides that step twice as long, and twice again,
    /// until it is past the crossing. Where a stride leaves the window or is no
    /// number, the next place is the window's half. It stops early where `g`
    /// does not read apart from zero (at a point scalar, where it is zero), and
    /// where `g` reads at a new place what it reads at the end that the place
    /// would replace: nothing between the two is told apart, however fine the
    /// numbers are there.
    ///
    /// It ends by what it loops on: a place strictly between the window's ends,
    /// which then becomes one of them. Each turn leaves fewer numbers between
    /// them, and where none is left there is no place to read.
    ///
    /// # Errors
    ///
    /// [`Unsettled::Unparted`]: `g` does not read on either side of the tube at
    /// the window's two ends, at every member of the inputs' box.
    fn sought(&self, mut at: f64, window: Window) -> Result<f64, Unsettled> {
        let read = |t: f64| Told::of(self.standing(placed(t)));
        let (mut lo, mut hi) = window.ends;
        let side = |t: f64| read(t).and_then(Told::outside);
        if side(lo) != Some(window.enters) || side(hi) != Some(!window.enters) {
            return Err(Unsettled::Unparted);
        }
        // What was read where each end stands, once a place has become it.
        let (mut read_lo, mut read_hi) = (None, None);
        let (mut last, mut stride) = (f64::INFINITY, 1.0);
        if !(lo < at && at < hi) {
            at = bracket_mid((lo, hi));
        }
        let search = geom_core::work::Search::open();
        while lo < at && at < hi {
            search.round();
            let here = read(at).ok_or(Unsettled::Reach)?;
            let Some(outside) = here.outside() else { break };
            let (end, read_end) = if outside == window.enters {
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
        Ok(at)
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
    /// At a point scalar `X` is `c`, and this is Newton's step from it. At a
    /// dual the tangent is that of the crossing, `−∂g/g′`: read over `X` where
    /// the value is read so.
    ///
    /// `None` where the answer is not in `window`, or `g′` reaches zero on `X`.
    fn held(&self, at: f64, window: Window) -> Option<T> {
        let c = placed::<T>(at);
        let here = self.standing(c);
        let step = c - here.off / here.rate;
        let (mut lo, mut hi) = step.structure_ends()?.pair();
        let (first, last) = window.ends;
        if lo.total_cmp(&hi).is_eq() {
            return (first < lo && lo < last).then_some(step);
        }
        let (mut from, mut to) = (at, at);
        let search = geom_core::work::Search::open();
        loop {
            search.round();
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

/// **The step from a place to the scalar**: a parameter that the search chose
/// to read at.
fn placed<T: Decide>(t: f64) -> T {
    T::from_place(t)
}
