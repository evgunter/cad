//! **A screw**: the motion that turns about an axis and climbs along it
//! at one rate, and the surface that it sweeps from a curve.
//!
//! A [`Screw`] is a frame, whose third axis is the screw's axis, and the
//! climb for each whole turn, whose sign is the hand: positive climbs
//! along the axis as it turns counterclockwise about it, a right-handed
//! screw. The motion that rises by `h` turns by `2π·h/climb`.
//!
//! # The chart of a swept curve
//!
//! [`SweptByScrew`] is a curve carried by a screw between two planes
//! square to the axis, the frame's own and the one `rise` above it. A
//! point of the curve at height `z` reaches height `h` by the motion that
//! rises `h − z`, so
//!
//! ```text
//! S(u, h) = screw(h − z(u)) · C(u),      0 ≤ h ≤ rise
//! ```
//!
//! which is the *flat section* `screw(−z(u)) · C(u)`, a curve in the
//! frame's plane, turned and lifted by `h`. Two things follow, and every
//! reader of a screw's wall stands on them:
//!
//! - **A row of the chart is a section square to the axis**, and all of
//!   them are the flat section turned.
//! - **A stretch of the chart in `h` is any other of the same length,
//!   moved.** What is measured of one is measured of all.
//!
//! The chart is regular wherever the flat section is: with `F` the flat
//! section and `ω = 2π/climb`, `S_u × S_h` is `(F'_y, −F'_x, ω F·F')`
//! turned, whose length is at least `|F'|`. So it is regular on the axis
//! too.

use geom_core::{Point3, Real};

use crate::{Curve3, Frame};

/// A screw (module docs).
#[derive(Clone, Copy, Debug)]
pub struct Screw<T: Real> {
    /// The axis is this frame's third, and heights are measured from its
    /// plane.
    pub frame: Frame<T>,
    /// The climb along the axis for each whole turn, in metres. Its sign
    /// is the hand. A producer decides that it is not zero.
    pub climb: T,
}

impl<T: Real> Screw<T> {
    /// The turn for each metre of climb, in radians: `2π/climb`.
    pub fn rate(&self) -> T {
        T::tau() / self.climb
    }

    /// `p` carried by the motion that rises by `h`.
    pub fn carry(&self, p: Point3<T>, h: T) -> Point3<T> {
        let (x, y, z) = self.frame.local(p);
        let (s, c) = (self.rate() * h).sin_cos();
        self.frame.at_local((c * x - s * y, s * x + c * y, z + h))
    }

    pub(crate) fn walk_by<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> Screw<W::To> {
        Screw {
            frame: self.frame.walk(walk),
            climb: walk.of(self.climb),
        }
    }
}

/// **A curve carried by a screw between two planes square to its axis**
/// (module docs): what a wall of a screw sweep is.
///
/// The wall's fit has a chart of its own: `u` runs over `[0, 1]`, and `v`
/// from 0 to an end in `(1/2, 1]` that is 1 only for some counts of spans,
/// where `h` reaches `rise`. So a reader takes the end from the fit's
/// knots (`knot_values_v().domain()`), and never as 1.
#[derive(Clone, Debug)]
pub struct SweptByScrew<T: Real> {
    /// The motion.
    pub screw: Screw<T>,
    /// The curve that it moves, where its author put it.
    pub curve: Curve3<T>,
    /// The parameters of `curve` that the chart's `u` runs between,
    /// linearly.
    pub span: (T, T),
    /// The height of the far plane above the frame's, in metres.
    pub rise: T,
}

impl<T: Real> SweptByScrew<T> {
    pub(crate) fn walk_by<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> SweptByScrew<W::To> {
        SweptByScrew {
            screw: self.screw.walk_by(walk),
            curve: self.curve.walk(walk),
            span: (walk.of(self.span.0), walk.of(self.span.1)),
            rise: walk.of(self.rise),
        }
    }

    /// Whether `other` is this value, every number one by `same`.
    pub fn same_values(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        self.same_motion(other, &same)
            && self.curve.same_content_by(&other.curve, &same)
            && same(self.span.0, other.span.0)
            && same(self.span.1, other.span.1)
    }

    /// **Whether `other` is moved by this screw through this rise**, each
    /// number one by `same`: two walls of one sweep.
    pub fn same_motion(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        let (f, g) = (&self.screw.frame, &other.screw.frame);
        let vec = |a: geom_core::Vec3<T>, b: geom_core::Vec3<T>| {
            same(a.x, b.x) && same(a.y, b.y) && same(a.z, b.z)
        };
        let (o, p) = (f.origin(), g.origin());
        same(o.x, p.x)
            && same(o.y, p.y)
            && same(o.z, p.z)
            && vec(f.axis(), g.axis())
            && vec(f.u_ref(), g.u_ref())
            && same(self.screw.climb, other.screw.climb)
            && same(self.rise, other.rise)
    }
}

impl<T: geom_core::SpanLocate> SweptByScrew<T> {
    /// The point of the described surface at the share `u` of the curve's
    /// span and the height `h` (module docs).
    pub fn at(&self, u: T, h: T) -> Point3<T> {
        let (a, b) = self.span;
        let p = self.curve.eval(a + (b - a) * u);
        self.screw.carry(p, h - self.screw.frame.height(p))
    }
}

/// **Reports a stage that read a screw's wall as any other net**, whose
/// cost its turns set, where `surface` is one: a test then sees the wall
/// fall to the general way ([`general_routes_of`]) and not only the time
/// that it takes.
///
/// It sees no more than the readers that call it, and those in a test build
/// alone. A reader calls it where it holds the wall's surface, on the way
/// that it takes for any net, whether or not it has another for a screw's.
/// One that is handed the net without its surface cannot
/// (`geom_brep::iso_boundary_row`, a trim's joints on a collapsed side, the
/// certificate of a marched intersection), and one that looks at each stored
/// pole or knot once does not (a box, a side that closes or is one point),
/// as storing them did. So no report is not a proof that none was made.
pub fn screw_took_general_route<T: Real>(surface: &crate::Surface<T>, stage: &'static str) {
    #[cfg(any(test, feature = "test-support"))]
    if surface.screw().is_some() {
        GENERAL_ROUTES
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(stage);
    }
    #[cfg(not(any(test, feature = "test-support")))]
    let _ = (surface, stage);
}

/// The stages reported ([`screw_took_general_route`]): one list for the
/// process, as a stage may run on another thread than the one that asked.
#[cfg(any(test, feature = "test-support"))]
// kept-result: instrument — a test's list
static GENERAL_ROUTES: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());

/// `run`'s answer, and the stages that read a screw's wall by the general
/// route while it ran, on any thread of the process: one that ran beside
/// `run` for another caller is charged to it. One such run stands at a
/// time, so a test that takes the general route on purpose takes it under
/// one.
#[cfg(any(test, feature = "test-support"))]
pub fn general_routes_of<R>(run: impl FnOnce() -> R) -> (R, Vec<&'static str>) {
    use std::sync::{Mutex, PoisonError};
    // kept-result: instrument — a test's lock
    static ONE: Mutex<()> = Mutex::new(());
    let _one = ONE.lock().unwrap_or_else(PoisonError::into_inner);
    let take = || {
        core::mem::take(
            &mut *GENERAL_ROUTES
                .lock()
                .unwrap_or_else(PoisonError::into_inner),
        )
    };
    take();
    let out = run();
    (out, take())
}
