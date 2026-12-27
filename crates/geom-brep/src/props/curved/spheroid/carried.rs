//! **An edge of a spheroid carried back to its sphere, and what the carry
//! leaves out**, for both of the spheroid's methods.
//!
//! An edge may stand off its spheroid by part of the band, so the image of
//! its conic is no circle of the sphere exactly. What is read for it is the
//! circle that the image's plane circle comes to along the sphere's radii
//! ([`Round::of`]), which lies on the sphere: there every form of the
//! sphere's reads one real, and the spheroid's area form is that of a curve
//! on the sphere.
//!
//! **What a face is.** `[geom-brep.face-anchored.strip]` (the crate's
//! README): its area is its surface's inside the feet of its boundary, and
//! its flux that surface's together with the strip out to the boundary.
//! Neither is read here. How far the circle stands from the edge's image is
//! measured point for point ([`Carried::strip`]), and an enclosure holds
//! what that can move either by ([`Stretch::slack`]), to the first order as
//! to the second. That stands in for the strip's reading. *Not yet* read:
//! `work/nearpoint/a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings.md`.
//! Along a meridian the strip's share of the area is `∫w·h dt`, an elliptic
//! integral, so the closed form can hold it and not read it.

use geom::{Circle, Curve3, Frame};
use geom_core::{Decide, Point3, Real, Size, Vec3};

use super::Stretch;
use crate::props::{LoopEdge, PropsError};

/// **A conic edge's image** over the sphere's radius: its centre's offset
/// from the sphere's, its semi-diameters and its plane's normal, of no
/// stated length.
pub(super) struct Image<T: Real> {
    pub(super) n: Vec3<T>,
    pub(super) c: Vec3<T>,
    pub(super) p: Vec3<T>,
    pub(super) q: Vec3<T>,
}

/// **The sphere's circle read for an edge**, over the sphere's radius: at
/// `height` along its axis from the centre, with `radius² + height² = 1`.
pub(super) struct Round<T: Real> {
    /// Its axes, about the sphere's centre.
    pub(super) frame: Frame<T>,
    pub(super) height: T,
    pub(super) radius: T,
    /// How far the edge's own image stands from it at most, point for point.
    stray: T,
}

/// **An edge as the sphere reads it** and what that leaves out.
pub(super) struct Carried<T: Real> {
    pub(super) edge: LoopEdge<T>,
    /// The strip between it and the edge's own image, over `a²`, at most.
    pub(super) strip: T,
}

/// **What the enclosures of a face's area and flux hold for a boundary off
/// its spheroid** ([`Stretch::slack`]).
pub(super) struct Slack<T> {
    pub(super) area: T,
    pub(super) flux: T,
}

impl<T: Real> Round<T> {
    /// **The circle of the sphere that `image` is read as**, about
    /// `centre`: the plane circle of its own radius about the foot of its
    /// centre on the axis that it is read about ([`Image::axis`]), carried
    /// to the sphere along its radii. On a plane section it is the image.
    /// Both methods read an edge by this one.
    pub(super) fn of(image: &Image<T>, centre: Point3<T>, radius: T) -> Self {
        let frame = Frame::new(centre, image.axis(), image.p);
        let height = image.c.dot(frame.axis());
        // Its reach from the centre is a radius but for `off`'s share, so
        // each is itself less what that takes, and rounds once.
        let off = height.powi(2) + radius.powi(2) - T::one();
        let reach = (T::one() + off).sqrt();
        let outside = off / (T::one() + reach);
        let less = outside / reach;
        Self {
            frame,
            height: height - height * less,
            radius: radius - radius * less,
            stray: outside.abs() + image.off_the_circle(&frame, height, radius),
        }
    }

    /// **The great circle that a meridian's `image` is read as.** Its radius
    /// is the sphere's with no rounding. Where the band leaves its plane a
    /// height off the centre, it is on the sphere to that height's square.
    pub(super) fn great(image: &Image<T>, frame: Frame<T>) -> Self {
        let height = image.c.dot(frame.axis());
        let great = Self::great_about(frame);
        Self {
            height,
            stray: image.off_the_circle(&frame, height, great.radius),
            ..great
        }
    }

    /// The great circle of a frame about the sphere's centre.
    pub(super) fn great_about(frame: Frame<T>) -> Self {
        Self {
            frame,
            height: T::zero(),
            radius: T::one(),
            stray: T::zero(),
        }
    }

    /// It turned onto `frame`.
    pub(super) fn about(&self, frame: Frame<T>) -> Self {
        Self { frame, ..*self }
    }
}

impl<T: Real> Image<T> {
    /// **The axis that it is read about.** A plane section's centre is on
    /// its plane's normal `m`, at `h`, and off one by the band the two
    /// differ. The circle about an axis that leans off `m` turns about its
    /// own centre, by its radius times that, and one about an axis that
    /// leans off the centre moves whole, by its height times that. So the
    /// two directions are weighed by the squares of `r` and `h`, which
    /// stands the circle no further off than either alone: a small circle
    /// is read about its centre and a great one about its normal. The sum,
    /// `r²·m + h·c` where `r² + h²` is 1, is `m` and `h` times what the
    /// centre is off it.
    fn axis(&self) -> Vec3<T> {
        let square = self.n.norm_squared();
        let along = self.c.dot(self.n);
        self.n + self.n.cross(self.c.cross(self.n)) * (along / square)
    }

    /// The radius of the circle nearest it: its semi-diameters' mean in the
    /// square.
    pub(super) fn radius(&self) -> T {
        ((self.p.norm_squared() + self.q.norm_squared()) * T::from_f64(0.5)).sqrt()
    }

    /// How far it stands at most, point for point, from the plane circle of
    /// `radius` at `height` along the axis of `frame`: its centre's offset,
    /// and the most that `x·cos t + y·sin t` is for its semi-diameters'
    /// offsets `x` and `y`, whose square is at most the greater of theirs and
    /// `|x·y|`.
    fn off_the_circle(&self, frame: &Frame<T>, height: T, radius: T) -> T {
        let x = frame.u_ref() * radius - self.p;
        let y = frame.v_ref() * radius - self.q;
        let ends = x.norm_squared().max(y.norm_squared()) + x.dot(y).abs();
        (frame.axis() * height - self.c).norm() + ends.sqrt()
    }
}

impl<T: Decide> Stretch<T> {
    /// The image of a conic edge.
    #[expect(
        clippy::disallowed_methods,
        reason = "a conic's centre, whose image is the carried circle's: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    pub(super) fn image(self, conic: &dyn geom::Conic<T>) -> Image<T> {
        let a = self.radius.get();
        let (first, second) = conic.semi_diameters();
        // The plane `x·n = h` is `x·(n stretched) = h` before the stretch,
        // which over the ratio is `n` and what it leans off the axis.
        let (n, k) = (conic.frame().axis(), self.axis.get());
        let lean = k.cross(n.cross(k));
        Image {
            n: n + lean * ((T::one() - self.ratio()) / self.ratio()),
            c: self.back(conic.frame().origin() - self.center) / a,
            p: self.back(first) / a,
            q: self.back(second) / a,
        }
    }

    /// `e` along `round` for its carrier: the same span and the same vertices'
    /// stored points, carried.
    ///
    /// # Errors
    ///
    /// [`PropsError::DegenerateFace`] for a circle of no radius.
    pub(super) fn placed(
        self,
        e: &LoopEdge<T>,
        round: &Round<T>,
    ) -> Result<LoopEdge<T>, PropsError> {
        let a = self.radius.get();
        let centre = self.center + round.frame.axis() * (round.height * a);
        let circle = Circle::new(
            round.frame.with_origin(centre),
            Size::new(a * round.radius).map_err(|_| PropsError::DegenerateFace)?,
        );
        Ok(LoopEdge {
            carrier: Curve3::Circle(circle),
            vertices: e.vertices.as_ref().map(|v| v.moved(|p| self.point(p))),
            ..e.clone()
        })
    }

    /// `e` as the sphere reads it, by `round`. `astray` is how far, over `a`,
    /// the circle that the area's sum reads stands from `round`. The sum is
    /// of `w − M`, at most `|κ − 1|`, and a strip is held at `max(1, κ)`
    /// ([`Self::slack`]).
    ///
    /// # Errors
    ///
    /// As [`Self::placed`].
    pub(super) fn read_as(
        self,
        e: &LoopEdge<T>,
        round: &Round<T>,
        astray: T,
    ) -> Result<Carried<T>, PropsError> {
        let share = (self.ratio() - T::one()).abs() / self.ratio().max(T::one());
        Ok(Carried {
            edge: self.placed(e, round)?,
            strip: self.strip(round.stray + share * astray, round.radius, e.t1 - e.t0),
        })
    }

    /// The strip along an arc of this radius and turn whose points stand
    /// `stray` off, over `a²`: its first order, and as much more as
    /// [`Self::slack`]'s second asks.
    fn strip(self, stray: T, radius: T, turn: T) -> T {
        let steep = self.ratio().max(T::one() / self.ratio()).powi(2);
        stray * (radius + T::from_f64(8.0) * steep * stray) * turn
    }

    /// **What a boundary whose edges' strips sum to `strips` moves the area
    /// and the flux by, at most** ([`Real::left_out`]: nothing at a scalar
    /// that states no bound).
    ///
    /// With `x` a point of the edge's image, `y` its foot's and `b` the
    /// circle's, the area moves by the element `w` times the strip from `b`
    /// to `y` on the sphere.
    ///
    /// - Across the edge, `x − b` moves it by `w` times itself.
    /// - Along the radius, by `w`'s own rate along the meridian times itself:
    ///   with `m = (x₁, x₂, x₃/κ²)`, which carries back the spheroid's normal,
    ///   `y = x − ½(|x|² − 1)·m/(x·m)` and `x·m = w²/κ²`, so `y` slides from
    ///   under `x` by `(κ² − 1)·cos·sin/w²` of it.
    /// - Both together are at most the root of their squares' sum, and
    ///   `w² + w′² = (κ⁴·cos² + sin²)/w²` is at most `max(1, κ)²`.
    /// - The second order: `y` stands at most `(κ + 1/κ)/2` times as far off
    ///   as `x` (Kantorovich), and turns against `b` by at most five times
    ///   `max(κ, 1/κ)²` times it. [`Self::strip`] holds eight.
    ///
    /// The flux is the volume closed to the boundary itself, whichever way
    /// the strip is carried, to the second order: the cone over the strip
    /// from `b` to `x`, on an arm of `2a` at most.
    pub(super) fn slack(self, strips: T) -> Slack<T> {
        let (a, two) = (self.radius.get(), T::from_f64(2.0));
        let strips = a.powi(2) * strips;
        Slack {
            area: (self.ratio().max(T::one()) * strips).left_out(),
            flux: (two * self.ratio() * a * strips).left_out(),
        }
    }
}
