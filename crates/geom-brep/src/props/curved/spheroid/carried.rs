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
use geom_core::{Decide, Point3, Real, RestsOn, Size, Vec3};

use super::Stretch;
use crate::props::{LoopEdge, PropsError};

/// **A conic edge's image** over the sphere's radius: its centre's offset
/// from the sphere's, its semi-diameters and its plane's normal, of no
/// stated length.
#[derive(Clone, Copy)]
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
    pub(super) stray: T,
}

/// **An edge as the sphere reads it** and what that leaves out.
pub(super) struct Carried<T: Real> {
    pub(super) edge: LoopEdge<T>,
    /// The circle that it is read as, `edge`'s carrier over `a`.
    pub(super) round: Round<T>,
    /// What lies between it and the edge's own image.
    pub(super) strip: Strip<T>,
}

/// **The strip between an edge's image and the circle read for it**, by the
/// two curves that bound it.
#[derive(Clone, Copy)]
pub(super) struct Strip<T: Real> {
    image: Image<T>,
    round: Round<T>,
    span: [T; 2],
    /// How far its one side stands from its other at most.
    stray: T,
    /// Its area over `a²`, at most ([`Stretch::strip`]).
    area: T,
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

    /// **The great circle that a meridian's `image` is read as.** Its radius
    /// is the sphere's with no rounding. Where the band leaves its plane a
    /// height off the centre, it is on the sphere to that height's square.
    /// No rate is read off it: the spheroid's own plane on `frame` leans off
    /// the image's by the ratio times as much ([`Stretch::sections`]).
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
        image: &Image<T>,
        round: &Round<T>,
        turned: T,
    ) -> Result<Carried<T>, PropsError> {
        let share = (self.ratio() - T::one()).abs() / self.ratio().max(T::one());
        let stray = round.stray + share * turned;
        Ok(Carried {
            edge: self.placed(e, round)?,
            round: *round,
            strip: Strip {
                image: *image,
                round: *round,
                span: [e.t0, e.t1],
                stray,
                area: self.strip(stray, round.radius, e.t1 - e.t0),
            },
        })
    }

    /// The strip along an arc of this radius and turn whose points stand
    /// `stray` off, over `a²`: its first order, and as much more as
    /// [`Self::slack`]'s second asks.
    fn strip(self, stray: T, radius: T, turn: T) -> T {
        let steep = self.ratio().max(T::one() / self.ratio()).powi(2);
        stray * (radius + T::from_f64(8.0) * steep * stray) * turn
    }

    /// **What a boundary's `strips` move the area and the flux by, at
    /// most** ([`Real::left_out`]: nothing at a scalar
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
    ///
    /// `anchor` is the sphere face's. The rates are bounded by
    /// [`Self::strip_rests`].
    pub(super) fn slack(self, strips: &[Strip<T>], anchor: Point3<T>) -> Slack<T> {
        let (a, two) = (self.radius.get(), T::from_f64(2.0));
        let sum = strips.iter().fold(T::zero(), |sum, strip| sum + strip.area);
        let sum = a.powi(2) * sum;
        let area = self.ratio().max(T::one()) * sum;
        let flux = two * self.ratio() * a * sum;
        let arm = (anchor - self.center) / a;
        // Over `a` the strips are the numbers' own that `strip_rests` names,
        // and the radius is in the measures' size alone.
        let each = geom_core::work::OnceHere::new();
        let rests = |power: u16, most: T, of: fn(&Rests<T>) -> &RestsOn<T>| {
            let scale = RestsOn::at_most(T::integer(power) * most / a, [a]);
            each.get_or_init(|| {
                strips
                    .iter()
                    .map(|e| self.strip_rests(e, arm))
                    .collect::<Vec<_>>()
            })
            .iter()
            .fold(scale, |rests, strip| rests.and(of(strip).clone()))
        };
        Slack {
            area: area.left_out(|| rests(2, area, |r| &r.area)),
            flux: flux.left_out(|| rests(3, flux, |r| &r.flux)),
        }
    }

    /// **What a strip's share of the area and of the flux rests on**, over
    /// `a`, each slope in the measure's own size. `anchor` is the flux's,
    /// carried back.
    ///
    /// Each share is read in the spheroid's own space over `a`, where `X =
    /// B + D` is the edge, `B` the circle and `D = K·d` what parts them,
    /// `K` the stretch. So with `σ` the most of `d` and `G = max(1, κ)`, `|D|
    /// ≤ G·σ`, and along the turn `|X′| ≤ G·(r + σ)` and `|D′| ≤ G·σ`.
    ///
    /// **The area.** The element inside the feet is the flux of `M = f·N`,
    /// `N` the normal at a point's foot and `f` what the offset does to an
    /// element there. It is closed, so a strip's share is `M`'s flux through
    /// any surface from `B` to `X`, and as the two curves move it changes
    /// through its boundary alone: by
    ///
    /// `∫ M(X)·(Ḋ × X′) + (M(X) − M(B))·(Ḃ × X′) + M(B)·(Ḃ × D′) dt`,
    ///
    /// and at each end by at most `(|Ḃ| + |Ḋ|)·|D|`, and by `|D|·|X′|` for
    /// the end's own rate. `|M|` is one at the spheroid.
    ///
    /// - The first term is not small with `D`: an edge that leaves its
    ///   spheroid as a number moves has a rate where it has no strip yet. `Ḋ`
    ///   is weighed in two parts, since along the axis it sweeps only what
    ///   `X` runs across it, `r + σ`.
    /// - `M`'s slope in the second is at most twice the greatest curvature
    ///   `c` there, `κ/w³` or `κ/w`: `N` turns by `c` at most, along the
    ///   spheroid, and `f` moves by both curvatures' sum, along `N`. Beside
    ///   `c`, `|B′|` is `√2·r` at most: the circle climbs by at most its
    ///   `cos`, so `|B′|² ≤ r²·(1 + κ²·cos²)`, which is under `2·(w·r)²` on a
    ///   prolate spheroid, where `c·w` is `κ`. So it is taken with `w` at
    ///   most one, in [`PIECES`] of the turn, each by the least `w` within
    ///   three times `G·σ` of it, where the strip and its feet are.
    /// - `Ḃ` is weighed in the same two parts. Along the axis it is beside
    ///   `r + σ` and the whole `w`, and beside `D′`'s `σ` across the axis.
    ///
    /// **The ratio** is in `B` and `D`, and moves the field besides, by at
    /// most `2/w + 2c`: the normal turns by `2·cos·sin/w²` at most, and the
    /// surface's own rate is at most one.
    ///
    /// **The axis** has no term of its own. It turns the spheroid under its
    /// edges, which is the edges turned the other way, and the rates of `B`'s
    /// and `D`'s parts, each read by the axis, have that turn in them. The
    /// anchor turns so too, and adds nothing: a ruled strip's flux is `κ`
    /// times triple products of `b`, `d` and the anchor, which no turn moves,
    /// and what closes it to the spheroid's own surface has no anchor in it.
    ///
    /// **The flux** has for its field the offset from the anchor, at most
    /// `arm` across the axis and `G` times that along it, with a slope of one
    /// and a divergence of three. That one is not closed, so its surface
    /// counts, by three times the strip's width along `X` for `Ḋ`, and for
    /// the rest by its area times three.
    /// The ratio moves the anchor along the axis too, which adds at most the
    /// strip's width times its length: the anchor is the mean of points of
    /// the sphere, and so no farther out than it.
    ///
    /// What is of the second order in `D` is a few times `G·σ` of the first,
    /// times `c` or one, whichever is more: the corner between a strip's end
    /// and its neighbour's, and one side's rate beside the other's offset,
    /// are of it. Each bound is divided by one less
    /// a multiple of that, which is over it. Where that is nothing or less no
    /// bound is stated: the slope is no number.
    ///
    /// *The list is whole*: `B` is `round` over `span`, `d` is the image less
    /// it over the same, and the spheroid over `a`, its centre at the origin,
    /// is its ratio and its axis, which is in the parts.
    fn strip_rests(self, strip: &Strip<T>, anchor: Vec3<T>) -> Rests<T> {
        let n = |x: u16| T::integer(x);
        let (zero, one, two) = (T::zero(), T::one(), n(2));
        let (ratio, k, a) = (self.ratio(), self.axis.get(), self.radius.get());
        let (round, image, stray) = (&strip.round, &strip.image, strip.stray.abs());
        let (up, x, y) = (
            round.frame.axis() * round.height,
            round.frame.u_ref() * round.radius,
            round.frame.v_ref() * round.radius,
        );
        let grown = ratio.max(one);
        let off = grown * stray;
        let turn = strip.span[1] - strip.span[0];
        // What `X` runs across the axis, for its turn and over all of it.
        let beside = round.radius.abs() + stray;
        let long = beside * turn.abs();

        // `∫c·|X′|`, `∫|X′|/w`, `∫c` times what `X` runs across the axis, and
        // the most that `c` is.
        let step = turn / n(PIECES);
        let climb = (x.dot(k).powi(2) + y.dot(k).powi(2)).sqrt();
        // Half a piece either way of its middle, and the strip and its feet,
        // within three times `G·σ` in the spheroid's space.
        let past = climb * step.abs() * T::from_f64(0.5) + n(3) * off / ratio.min(one);
        // `|X′|` is under `√2·r + G·σ` beside `c`.
        let run = T::from_f64(1.5) * (round.radius.abs() + off) * step.abs();
        let level = beside * step.abs();
        let (mut by_bend, mut by_width, mut by_level) = (zero, zero, zero);
        let mut most = one;
        for i in 0..PIECES {
            let t = strip.span[0] + step * (n(i) + T::from_f64(0.5));
            let (sin, cos) = t.sin_cos();
            let height = (up + x * cos + y * sin).dot(k).abs();
            // `w` is least nearest the equator on an oblate spheroid, and
            // nearest a pole on a prolate one.
            let at = (ratio - one)
                .select_le_zero((height - past).max(zero), height + past)
                .min(one);
            let w = (ratio.powi(2) + (one - ratio) * (one + ratio) * at.powi(2))
                .max(ratio.min(one).powi(2))
                .sqrt();
            let under = w.min(one);
            let curved = ratio / (w * under.powi(2));
            by_bend = by_bend + ratio / under.powi(3) * run;
            by_width = by_width + run / under;
            by_level = by_level + curved * level;
            most = most.max(curved);
        }
        // Sixteen is over the count of the terms of the second order.
        let small = (one - n(16) * off * most).max(zero);

        let parts = |v: [Vec3<T>; 3]| {
            let [c, p, q] = v.map(|v| v - k * v.dot(k));
            Parts {
                across: [c.x, c.y, c.z, p.x, p.y, p.z, q.x, q.y, q.z],
                along: v.map(|v| v.dot(k) * ratio),
            }
        };
        let moves = Moves {
            offset: parts([up - image.c, x - image.p, y - image.q]),
            curve: parts([up, x, y]),
            ratio,
            span: strip.span,
        };
        let speed = grown * beside;
        let own = grown * long;
        // `Ḃ × D′` along the turn, and `Ḃ × D` at the two ends, doubled.
        let with_ends = turn.abs() + n(4);
        // `Ḋ × D` at the two ends.
        let at_ends = |field: T| two * field * off;
        // The field is `M`, one at most, with a slope of `2c`.
        let area = Slopes {
            offset: Parts {
                across: own + at_ends(one),
                along: long + at_ends(one),
            },
            curve: Parts {
                across: off * (two * by_bend + with_ends),
                along: off * two * by_level + stray * with_ends,
            },
            ratio: off * two * (by_width + by_bend),
            span: off * speed,
        };
        // The field is the offset from the anchor, `arm` across the axis and
        // `G` times that along it.
        let arm = one + stray + anchor.norm();
        let field = grown * arm;
        // Its divergence is three.
        let wide = n(3) * off * own;
        let flux = Slopes {
            offset: Parts {
                across: two * own * arm + wide + at_ends(field),
                along: long * arm + wide + at_ends(field),
            },
            // Its slope of one and its divergence of three.
            curve: Parts {
                across: off * (n(4) * own + field * with_ends),
                along: stray * (n(4) * long + arm * with_ends),
            },
            // The anchor is no farther out than the sphere.
            ratio: off * own,
            span: field * off * speed,
        };
        // The anchor moves the whole field, by `G` at most, over the strip's
        // area, doubled.
        let by_anchor = two * grown * off * own;
        let (square, cube) = (a.powi(2) / small, a.powi(3) / small);
        Rests {
            area: moves.rests(square, area),
            flux: moves.rests(cube, flux).and(RestsOn::at_most(
                cube * by_anchor,
                [anchor.x, anchor.y, anchor.z],
            )),
        }
    }
}

/// Something of an edge in the spheroid's own space, in its part across the
/// axis and its part along it.
#[derive(Clone, Copy)]
struct Parts<A, L> {
    across: A,
    along: L,
}

/// **The numbers that a strip's shares rest on**, the anchor aside: `D`'s
/// parts, `B`'s, the ratio and the ends of the turn.
struct Moves<T> {
    offset: Parts<[T; 9], [T; 3]>,
    curve: Parts<[T; 9], [T; 3]>,
    ratio: T,
    span: [T; 2],
}

/// The most that a share moves by for each of [`Moves`], in the unit
/// spheroid's size and to the first order.
struct Slopes<T> {
    offset: Parts<T, T>,
    curve: Parts<T, T>,
    ratio: T,
    span: T,
}

impl<T: Real> Moves<T> {
    /// What a share of `by` rests on, `size` being the measure's own.
    fn rests(&self, size: T, by: Slopes<T>) -> RestsOn<T> {
        RestsOn::at_most(size * by.offset.across, self.offset.across)
            .and(RestsOn::at_most(size * by.offset.along, self.offset.along))
            .and(RestsOn::at_most(size * by.curve.across, self.curve.across))
            .and(RestsOn::at_most(size * by.curve.along, self.curve.along))
            .and(RestsOn::at_most(size * by.ratio, [self.ratio]))
            .and(RestsOn::at_most(size * by.span, self.span))
    }
}

/// How many pieces an edge's turn is taken in where the spheroid's curvature
/// beside it is bounded ([`Stretch::strip_rests`]). A flat spheroid is
/// sharply curved by its equator alone, and a piece that is clear of it is
/// not charged for it.
// work-bound: unspendable — every piece is read, and how tight the bound is turns on how many
const PIECES: u16 = 128;

/// What a strip's two shares rest on ([`Stretch::strip_rests`]).
struct Rests<T> {
    area: RestsOn<T>,
    flux: RestsOn<T>,
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::disallowed_methods)]
mod tests {
    use super::super::{over_the_axis, whole_mean};
    use super::*;
    use geom_core::interval::Interval;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Dual, Dual64, Point3, Tol};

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
                    let frame = Frame::new(Point3::origin(), image.n, v(1.0, 0.0, 0.0));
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

    /// A whole parallel of this radius, and an edge that stands `off` it.
    fn round_off(by: Stretch<Interval>, radius: f64, off: f64) -> Strip<Interval> {
        let axis = |x: f64, z: f64| Vec3::new(pt(x), pt(0.0), pt(z));
        let frame = Frame::new(Point3::origin(), axis(0.0, 1.0), axis(1.0, 0.0));
        let height = (pt(1.0) - pt(radius).powi(2)).sqrt();
        let (radius, stray) = (pt(radius), pt(off));
        let round = Round {
            frame,
            height,
            radius,
            stray,
        };
        Strip {
            image: Image {
                n: frame.axis(),
                c: frame.axis() * (height + stray),
                p: frame.u_ref() * radius,
                q: frame.v_ref() * radius,
            },
            round,
            span: [pt(0.0), Interval::tau()],
            stray,
            area: by.strip(stray, radius, Interval::tau()),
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
                    let held = by.slack(&[round_off(by, radius, off)], Point3::origin());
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

    /// A strip's numbers, each with its rate: the circle's axis and its
    /// first semi-diameter's direction, its height, what the edge stands off
    /// it by, the spheroid's axis, radius and ratio, the arc's ends and the
    /// anchor, each length over the radius.
    #[derive(Clone, Copy)]
    struct Alone {
        round: [[f64; 2]; 7],
        off: [[f64; 2]; 9],
        axis: [[f64; 2]; 3],
        /// The rate of the spheroid's radius, which is one.
        radius: f64,
        ratio: [f64; 2],
        span: [[f64; 2]; 2],
        anchor: [[f64; 2]; 3],
    }

    impl Alone {
        /// The strip, its spheroid and its anchor, at any scalar.
        fn lifted<T: Decide>(&self, at: impl Fn([f64; 2]) -> T) -> (Stretch<T>, Strip<T>, Vec3<T>) {
            let v = |of: &[[f64; 2]]| Vec3::new(at(of[0]), at(of[1]), at(of[2]));
            let height = at(self.round[6]);
            let radius = (T::one() - height.powi(2)).sqrt();
            let frame = Frame::new(Point3::origin(), v(&self.round[..3]), v(&self.round[3..6]));
            let image = Image {
                n: frame.axis(),
                c: frame.axis() * height + v(&self.off[..3]),
                p: frame.u_ref() * radius + v(&self.off[3..6]),
                q: frame.v_ref() * radius + v(&self.off[6..]),
            };
            let stray = image.off_the_circle(&frame, height, radius);
            let round = Round {
                frame,
                height,
                radius,
                stray,
            };
            let axis = v(&self.axis);
            let a = at([1.0, self.radius]);
            let aside = Vec3::new(axis.y, axis.z, axis.x) + axis * T::from_f64(0.3);
            let radii = geom::SpheroidRadii::fixture(a, a * at(self.ratio), Tol::witness());
            let by = Stretch::of(Frame::new(Point3::origin(), axis, aside), radii);
            let span = self.span.map(&at);
            let strip = Strip {
                image,
                round,
                span,
                stray,
                area: by.strip(stray, radius, span[1] - span[0]),
            };
            (by, strip, v(&self.anchor))
        }

        /// The rates of the strip's area inside the feet and of three times
        /// its volume out to the edge, to the first order in what the edge
        /// stands off by.
        fn truth(&self) -> [f64; 2] {
            let (by, strip, anchor) = self.lifted(|[x, rate]| Dual64::new(x, rate));
            let (k, ratio, round) = (by.axis.get(), by.ratio(), &strip.round);
            let (image, [from, to]) = (&strip.image, strip.span);
            let (x, y) = (
                round.frame.u_ref() * round.radius,
                round.frame.v_ref() * round.radius,
            );
            let up = round.frame.axis() * round.height;
            let (count, half) = (512_u32, Dual64::constant(0.5));
            let step = (to - from) / Dual64::constant(f64::from(count));
            let sums = (0..count).fold([Dual64::zero(); 2], |[area, flux], i| {
                let (sin, cos) = (from + step * (Dual64::constant(f64::from(i)) + half)).sin_cos();
                let b = up + x * cos + y * sin;
                let along = (y * cos - x * sin) * step;
                let d = image.c + image.p * cos + image.q * sin - b;
                let z = b.dot(k);
                // The spheroid's normal carried back, which the feet slide by.
                let m = b + k * (z / ratio.powi(2) - z);
                let moved = d - m * (b.dot(d) / b.dot(m));
                let element = (ratio.powi(2) * (Dual64::one() - z.powi(2)) + z.powi(2)).sqrt();
                [
                    area + element * moved.dot(along.cross(b)),
                    flux + ratio * (b - anchor).dot(d.cross(along)),
                ]
            });
            let a = by.radius.get();
            [sums[0] * a.powi(2), sums[1] * a.powi(3)].map(|sum| sum.deriv)
        }

        /// The most that the strip's two rates are held to.
        fn held(&self) -> [f64; 2] {
            let (by, strip, anchor) = self.lifted(|[x, rate]| Dual::new(pt(x), pt(rate)));
            let held = by.slack(&[strip], Point3::origin() + anchor * by.radius.get());
            [held.area.deriv.hi(), held.flux.deriv.hi()]
        }
    }

    /// **Each number that a strip rests on is bounded by its own term**: the
    /// strip's rates where one of them moves and no other does, so that no
    /// other term is there to cover it. What the edge stands off its circle by
    /// is held still while the circle moves, which no face's own numbers do.
    ///
    /// Mutants: the circle's rate across the axis left out, and along it;
    /// the offset's, each way; the ratio's, by the flux; the span's; the
    /// anchor's; the radius's scale in [`Stretch::slack`]; the parts taken
    /// by an axis that stands still. The ratio's from the area is none: it
    /// moves the circle and the offset along the axis, and their terms are
    /// over it.
    #[test]
    fn each_of_a_strips_numbers_has_its_own_rate() {
        const OFF: f64 = 1e-7;
        let still = |x: f64| [x, 0.0];
        let (sin, cos) = 0.7_f64.sin_cos();
        // The equator, off it along its own radii, and a section aslant, off
        // it across the spheroid's axis.
        let level = Alone {
            round: [0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0].map(still),
            off: [0.0, 0.0, 0.0, OFF, 0.0, 0.0, 0.0, OFF, 0.0].map(still),
            axis: [0.0, 0.0, 1.0].map(still),
            radius: 0.0,
            ratio: still(1.0),
            span: [0.2, 1.4].map(still),
            anchor: [0.3, 0.2, -0.9].map(still),
        };
        let aslant = Alone {
            round: [sin, 0.0, cos, 0.0, 1.0, 0.0, 0.3].map(still),
            off: [OFF, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0].map(still),
            ..level
        };
        let moved = |mut of: Alone, rates: &dyn Fn(&mut Alone)| {
            rates(&mut of);
            of
        };
        let cases = [
            // Turned about the spheroid's axis, and tipped about a diameter.
            (
                "the circle across",
                moved(aslant, &|of| {
                    (of.round[1][1], of.round[3][1]) = (sin, -1.0);
                }),
                [true, true],
            ),
            (
                "the circle along",
                moved(level, &|of| of.round[1][1] = -1.0),
                [true, true],
            ),
            (
                "the offset across",
                moved(aslant, &|of| of.off[0][1] = 1.0),
                [true, true],
            ),
            (
                "the offset along",
                moved(level, &|of| of.off[2][1] = 1.0),
                [true, true],
            ),
            (
                "the ratio",
                moved(level, &|of| of.ratio[1] = 1.0),
                [false, true],
            ),
            (
                "the span",
                moved(aslant, &|of| of.span[1][1] = 1.0),
                [true, true],
            ),
            (
                "the anchor",
                moved(level, &|of| of.anchor[2][1] = 1.0),
                [false, true],
            ),
            (
                "the radius",
                moved(aslant, &|of| of.radius = 1.0),
                [true, true],
            ),
            (
                "the axis",
                moved(aslant, &|of| (of.axis[0][1], of.axis[1][1]) = (0.6, 0.8)),
                [true, false],
            ),
        ];
        for (what, strip, moves) in cases {
            for ratio in [0.1, 1.5, 10.0] {
                let mut strip = strip;
                strip.ratio[0] = ratio;
                let (truth, held) = (strip.truth(), strip.held());
                for k in 0..2 {
                    let (rate, most) = (truth[k].abs(), held[k]);
                    assert!(rate <= most, "{what}, {ratio}, {k}: {rate:e} past {most:e}");
                    assert!(
                        (rate > 1e-3 * OFF) == moves[k],
                        "{what}, {ratio}, {k}: moves by {rate:e}"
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
    /// **A join's rate holds the form's along it**, in each of its ends'
    /// coordinates, in the axis and in the ratio, one at a time: against the
    /// same by 256 pieces. One reading at the middle has another rate.
    ///
    /// Mutants, each of [`Stretch::join`]: no rate for what is left out; the
    /// middle's and the join's, the axis's or the ratio's alone left out.
    #[test]
    fn a_joins_rate_holds_the_forms_along_it() {
        /// The join's reading whole, or in `pieces` by their middles.
        fn read<T: Decide>(at: impl Fn(usize, f64) -> T, of: [f64; 10], pieces: Option<u32>) -> T {
            let n: [T; 10] = core::array::from_fn(|i| at(i, of[i]));
            let point = |i: usize| Point3::new(n[i], n[i + 1], n[i + 2]);
            let axis = Vec3::new(n[6], n[7], n[8]);
            let aside = Vec3::new(T::one(), T::zero(), T::zero());
            let radii = geom::SpheroidRadii::fixture(T::one(), n[9], Tol::witness());
            let by = Stretch::of(Frame::new(Point3::origin(), axis, aside), radii);
            let whole = whole_mean(n[9]);
            let (p, q) = (point(0), point(3));
            let Some(pieces) = pieces else {
                return by.join(whole, (p, q)).0;
            };
            let step = (q - p) / T::from_f64(f64::from(pieces));
            (0..pieces).fold(T::zero(), |sum, k| {
                let from = p + step * T::from_f64(f64::from(k));
                sum + by.join(whole, (from, from + step)).0
            })
        }
        for ratio in [0.3, 1.5, 4.0] {
            for (v, across) in [(0.3_f64, 0.6_f64), (1.2, 0.6)] {
                let at = |v: f64, u: f64| [v.cos() * u.cos(), v.cos() * u.sin(), v.sin()];
                let (p, q) = (
                    at(v, 0.0),
                    at(v + 1e-2 * (1.0 - across), 1e-2 * across / v.cos()),
                );
                let of = [p[0], p[1], p[2], q[0], q[1], q[2], 0.0, 0.0, 1.0, ratio];
                for i in 0..of.len() {
                    let moves = |j: usize| f64::from(u8::from(i == j));
                    let fine = read(|j, x| Dual64::new(x, moves(j)), of, Some(256)).deriv;
                    let held = read(|j, x| Dual::new(pt(x), pt(moves(j))), of, None).deriv;
                    // The truth is an `f64`'s.
                    assert!(
                        held.lo() <= fine + 1e-14 && fine - 1e-14 <= held.hi(),
                        "{ratio}, {v}, number {i}: {fine:e} outside {held:?}"
                    );
                }
            }
        }
    }
}
