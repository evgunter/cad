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
        let (inside, outside) = (self.off.1 < 0.0, self.off.0 > 0.0);
        (inside != outside).then_some(outside)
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
        let mut held = Vec::with_capacity(N);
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
            held.push(self.held(at, window).ok_or(Unsettled::Reach)?);
        }
        Ok(Roots::of(&held).unwrap_or_else(|| unreachable!("one crossing a root")))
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
    /// until it is past the crossing. Where a step leaves the window, the next
    /// place is the window's half. It ends where `g` does not read apart from
    /// zero (at a point scalar, where it is zero), where the step is too short to
    /// move the place, or where `g` reads at a new place what it reads at the
    /// end that the place would replace: nothing between the two is told apart,
    /// however fine the numbers are there.
    ///
    /// It always ends. Each turn reads a place between the window's ends and
    /// makes it one of them, so the window loses a number each time, and it has
    /// finitely many. Where none is left between them the half is an end
    /// itself, which reads as it did.
    ///
    /// # Errors
    ///
    /// [`Unsettled::Unparted`]: `g` does not read on either side of the tube at
    /// the window's two ends, at every member of the inputs' box.
    fn sought(&self, mut at: f64, window: Window) -> Result<f64, Unsettled> {
        let told = |t: f64| Told::of(self.standing(placed(t)));
        let (mut lo, mut hi) = window.ends;
        let (Some(mut at_lo), Some(mut at_hi)) = (told(lo), told(hi)) else {
            return Err(Unsettled::Unparted);
        };
        let before = Some(window.enters);
        if at_lo.outside() != before || at_hi.outside() != before.map(|side| !side) {
            return Err(Unsettled::Unparted);
        }
        let (mut last, mut stride) = (f64::INFINITY, 1.0);
        if !(lo < at && at < hi) {
            at = bracket_mid((lo, hi));
        }
        loop {
            let here = told(at).ok_or(Unsettled::Reach)?;
            let (end, end_told) = match here.outside() {
                None => return Ok(at),
                side if side == before => (&mut lo, &mut at_lo),
                _ => (&mut hi, &mut at_hi),
            };
            if *end_told == here {
                return Ok(at);
            }
            (*end, *end_told) = (at, here);
            stride = if here.step.abs() <= 0.5 * last {
                1.0
            } else {
                2.0 * stride
            };
            last = here.step.abs();
            let next = at - stride * here.step;
            if next == at {
                return Ok(at);
            }
            at = if lo < next && next < hi {
                next
            } else {
                (last, stride) = (f64::INFINITY, 1.0);
                bracket_mid((lo, hi))
            };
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

/// **The step from a place to the scalar**: a parameter that the search chose
/// to read at.
fn placed<T: Decide>(t: f64) -> T {
    T::from_place(t)
}
