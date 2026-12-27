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
#[derive(Clone, Copy)]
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
    /// The circle that it is read as, `edge`'s carrier over `a`.
    pub(super) round: Round<T>,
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
    /// centre on `axis`, carried to the sphere along its radii. On a plane
    /// section it is the image, about its plane's normal.
    #[expect(
        clippy::disallowed_methods,
        reason = "the image's axes, square to the band that the edge is on the spheroid to: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    pub(super) fn about_axis(
        image: &Image<T>,
        axis: Vec3<T>,
        centre: Point3<T>,
        radius: T,
    ) -> Self {
        let frame = Frame::new(centre, axis, image.p);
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

    /// It about the axis that both methods read an edge by ([`Image::axis`]).
    pub(super) fn of(image: &Image<T>, centre: Point3<T>, radius: T) -> Self {
        Self::about_axis(image, image.axis(), centre, radius)
    }

    /// **The great circle that a meridian's `image` is read as**, on `frame`
    /// about the sphere's centre. Its radius is the sphere's with no
    /// rounding. Where the band leaves its plane a height off the centre, it
    /// is on the sphere to that height's square. Its rate is right on the
    /// image's own axis alone ([`Image::axis`]): the edge's leans off the
    /// spheroid's by the ratio times as much.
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
    pub(super) fn axis(&self) -> Vec3<T> {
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

    /// `e` as the sphere reads it, by `round`. `turned` is how far, over `a`,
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
        turned: T,
    ) -> Result<Carried<T>, PropsError> {
        let share = (self.ratio() - T::one()).abs() / self.ratio().max(T::one());
        Ok(Carried {
            edge: self.placed(e, round)?,
            round: *round,
            strip: self.strip(round.stray + share * turned, round.radius, e.t1 - e.t0),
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
    /// from `b` to `x`, on an arm of `2a` at most. An edge that stands
    /// off across itself needs `a`, and no face is known to need more.
    pub(super) fn slack(self, strips: T) -> Slack<T> {
        let (a, two) = (self.radius.get(), T::from_f64(2.0));
        let strips = a.powi(2) * strips;
        Slack {
            area: (self.ratio().max(T::one()) * strips).left_out(),
            flux: (two * self.ratio() * a * strips).left_out(),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::disallowed_methods)]
mod tests {
    use super::super::{over_the_axis, whole_mean};
    use super::*;
    use geom_core::interval::Interval;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Point3, Tol};

    fn pt(x: f64) -> Interval {
        Interval::from_f64(x)
    }

    fn stretch(polar: f64) -> Stretch<Interval> {
        let axis = |x: f64, z: f64| Vec3::new(pt(x), pt(0.0), pt(z));
        let frame = Frame::new(Point3::origin(), axis(0.0, 1.0), axis(1.0, 0.0));
        let radii = geom::SpheroidRadii::fixture(pt(1.0), pt(polar), Tol::witness());
        Stretch::of(frame, radii)
    }

    /// **An edge's `stray` is as far as any of its points stands from the
    /// circle that it is read as**, by either reading: images whose
    /// semi-diameters are off a circle's along one direction, along two, and
    /// whose centre is off its plane's axis.
    ///
    /// Mutants: the great circle's left out; the semi-diameters' offsets
    /// taken one at a time; the centre's left out.
    #[test]
    fn an_edges_stray_holds_its_farthest_point() {
        let e = 1e-3;
        let v = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
        let none = v(0.0, 0.0, 0.0);
        for (height, radius) in [(0.0_f64, 1.0_f64), (0.6, 0.8)] {
            for [dc, dp, dq] in [
                [none, v(0.0, 0.0, e), v(0.0, 0.0, e)],
                [none, v(0.0, 0.0, e), v(0.0, 0.0, -e)],
                [none, v(e, 0.0, 0.0), v(0.0, -e, 0.0)],
                [v(e, 0.0, 0.0), none, none],
                [v(0.0, 0.0, e), none, none],
                [v(0.0, e, 0.0), v(0.0, 0.0, e), v(0.0, e, e)],
            ] {
                let image = Image {
                    n: v(0.0, 0.0, 1.0),
                    c: v(0.0, 0.0, height) + dc,
                    p: v(radius, 0.0, 0.0) + dp,
                    q: v(0.0, radius, 0.0) + dq,
                };
                let mut reads = vec![Round::of(&image, Point3::origin(), radius)];
                if height == 0.0 {
                    let frame = Frame::new(Point3::origin(), image.axis(), image.p);
                    reads.push(Round::great(&image, frame));
                }
                for (k, round) in reads.iter().enumerate() {
                    let [n, x, y] = [round.frame.axis(), round.frame.u_ref(), round.frame.v_ref()];
                    let farthest = (0..720)
                        .map(|i| {
                            let (sin, cos) = (f64::from(i) * 0.5_f64.to_radians()).sin_cos();
                            let on = n * round.height + (x * cos + y * sin) * round.radius;
                            (image.c + image.p * cos + image.q * sin - on).norm()
                        })
                        .fold(0.0, f64::max);
                    assert!(
                        farthest <= round.stray + 1e-15,
                        "{height} {k} {dc:?} {dp:?} {dq:?}: {farthest:e} past {:e}",
                        round.stray
                    );
                }
            }
        }
    }

    /// **What a strip is held at is what an edge off its spheroid adds**, to
    /// the second order: a parallel moved off the sphere across itself and
    /// along its radius, by as much as its own radius beside a pole, against
    /// the area to its feet, and the volume that it is closed by. The feet are Newton's, and the area between two
    /// parallels is the closed form's.
    ///
    /// Mutants: the strip's second order left out; the flux's arm at a
    /// quarter of its own.
    #[test]
    fn a_strip_is_held_to_its_second_order() {
        for polar in [0.3, 1.0, 1.5, 3.0] {
            let by = stretch(polar);
            for (radius, off) in [(1e-4, 1e-4), (1e-2, 1e-4), (0.5, 1e-4), (0.99, 1e-4)] {
                let sin = (1.0 - f64::powi(radius, 2)).sqrt();
                for turn in 0..16 {
                    let (up, out) = (f64::from(turn) * core::f64::consts::PI / 8.0).sin_cos();
                    // The image's place, and its foot's on the sphere:
                    // `y + t·(y₁, y₃/κ²)`.
                    let (x, z) = (radius + off * out, sin + off * up);
                    let mut t = 0.0;
                    let square = polar * polar;
                    let foot = |t: f64| (x / (1.0 + t), z / (1.0 + t / square));
                    for _ in 0..50 {
                        let (y, h) = foot(t);
                        let slope = -2.0 * (y * y / (1.0 + t) + h * h / (square + t));
                        t -= (y * y + h * h - 1.0) / slope;
                    }
                    let (y, h) = foot(t);
                    // Between the two sines, `∫w = Δ(sin)·w` at the middle to
                    // the third order.
                    let rise = (radius * radius - y * y) / (h + sin);
                    let middle = 0.5 * (h + sin);
                    let w = (square + (1.0 - square) * middle * middle).sqrt();
                    let moved = core::f64::consts::TAU * (w * rise).abs();
                    // The cone over the strip from the circle to the image,
                    // twice over: three volumes.
                    let cone = core::f64::consts::PI * (2.0 * radius + off * out);
                    let cone = polar * cone * (radius * z - x * sin).abs();
                    let held = by.slack(by.strip(pt(off), pt(radius), Interval::tau()));
                    assert!(
                        moved <= held.area.hi() * (1.0 + 1e-6),
                        "{polar} {radius} {turn}: {moved:e} past {:e}",
                        held.area.hi()
                    );
                    assert!(
                        cone <= held.flux.hi() * (1.0 + 1e-6),
                        "{polar} {radius} {turn}: a flux {cone:e} past {:e}",
                        held.flux.hi()
                    );
                }
            }
        }
    }

    /// **A join's one reading holds the form along it**: against the same by
    /// 256 pieces read at their middles, across the parallels and along
    /// them, at a hundredth of the radius.
    ///
    /// Mutant: what one reading leaves out left out.
    #[test]
    fn a_joins_reading_holds_the_form_along_it() {
        for polar in [0.1, 1.5, 10.0] {
            let by = stretch(polar);
            let whole = whole_mean(pt(polar));
            for (v, across) in [(0.3_f64, 0.0_f64), (0.3, 1.0), (1.2, 0.6), (1.5, 0.3)] {
                let at = |v: f64, u: f64| {
                    let (x, y) = (v.cos() * u.cos(), v.cos() * u.sin());
                    Point3::new(pt(x), pt(y), pt(v.sin()))
                };
                let u = 1e-2 * across / v.cos();
                let (p, q) = (at(v, 0.0), at(v + 1e-2 * (1.0 - across), u));
                let (one, _) = by.join(whole, (p, q));
                let n = 256;
                let step = (q - p) / pt(f64::from(n));
                let fine = (0..n).fold(pt(0.0), |sum, k| {
                    let r = p - Point3::origin() + step * pt(f64::from(k) + 0.5);
                    let square = r.norm_squared();
                    let k = by.axis.get();
                    let (sin, cos_sq) = (r.dot(k) / square.sqrt(), r.cross(k).norm_squared());
                    let form = over_the_axis(pt(polar), whole, sin, cos_sq / square);
                    sum + form * r.cross(step).dot(k) / square
                });
                assert!(
                    one.lo() <= fine.hi() && fine.lo() <= one.hi(),
                    "{polar} {v} {across}: {one:?} {fine:?}"
                );
            }
        }
    }
}
