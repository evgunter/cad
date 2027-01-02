//! **A spheroid's radii, as its surface holds them** (DESIGN `[sizes]`):
//! the equatorial radius `a > 0` and the polar radius `c > 0`, each
//! decided on the run's band where the spheroid comes to exist, and held
//! as a [`Size`].
//!
//! [`SpheroidRadii::of`] is the one decision ([`SpheroidRadii::new`] and
//! [`SpheroidRadii::given`] name its role), a radius at a time
//! ([`SpheroidEnd`]). It does not ask that the radii differ: a spheroid
//! of equal radii is a sphere's locus, exact in this form, and whether a
//! wall is stored as a sphere or a spheroid is the choice of the door that
//! mints the surface (DESIGN `[surfaces]`). So no reader may take `a − c`
//! to be nonzero or of either sign. A reader of a
//! [`Surface::Spheroid`](crate::Surface::Spheroid) holds the radii by
//! holding the carrier and decides nothing further about them; a
//! re-frame or a scalar lift ([`SpheroidRadii::lifted`]) carries them.
//!
//! They are minted only by the decision:
//!
//! ```compile_fail,E0451
//! let s = geom_core::Size::new(1.0_f64).unwrap();
//! let _ = geom::SpheroidRadii { equatorial: s, polar: s };
//! ```

use geom_core::decision::Escalation;
use geom_core::lift::{Lift, TryLift};
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, Point3, Real, Sign, Size, SizeRefusal, SizeRole,
    Vec3,
};

/// **A spheroid's two radii, decided** (the module docs). The fields are
/// private; [`SpheroidRadii::of`] mints them.
#[derive(Clone, Copy)]
pub struct SpheroidRadii<T> {
    /// `a`, off the axis.
    equatorial: Size<T>,
    /// `c`, along it.
    polar: Size<T>,
}

/// The radii render as their two numbers, `(a, c)`, and no wrapper's
/// name, so a reading of a surface by its `Debug` (a digest, a memo key,
/// a refusal's payload) reads the datums.
impl<T: Real> core::fmt::Debug for SpheroidRadii<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("")
            .field(&self.equatorial_radius())
            .field(&self.polar_radius())
            .finish()
    }
}

geom_core::decisions! {
    /// A half of [`Surface::Spheroid`](crate::Surface::Spheroid)'s
    /// convention `a > 0`, `c > 0`, in the order
    /// [`SpheroidRadii::of`] decides them, each a decision of its own.
    pub enum SpheroidEnd {
        /// `a > 0`.
        Equatorial,
        /// `c > 0`.
        Polar,
    }
}

impl SpheroidEnd {
    /// What the half decides, as a clause.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::Equatorial => "whether a spheroid's equatorial radius is positive",
            Self::Polar => "whether a spheroid's polar radius is positive",
        }
    }

    /// The half's margin: `a`, or `c`.
    fn margin<T: Real>(self, equatorial: T, polar: T) -> T {
        match self {
            Self::Equatorial => equatorial,
            Self::Polar => polar,
        }
    }
}

/// A spheroid's radii outside its convention: the half missed, and its
/// margin's verdict, decided with a sign that refuses, or undecided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpheroidMiss {
    /// The half of the convention missed.
    pub end: SpheroidEnd,
    /// The half's margin, decided or not.
    pub verdict: Result<Decided, Indeterminate>,
}

/// **Numbers that are no spheroid's radii**: a half of the convention the
/// band did not decide ([`SpheroidMiss`]), or radii decided a spheroid's
/// of which one is no finite length.
#[derive(Clone, Debug, PartialEq)]
pub enum NotASpheroid {
    /// The band did not decide the convention.
    Miss(SpheroidMiss),
    /// Decided a spheroid's, and a radius is no size (`a = ∞` with `c`
    /// finite reads every half as the convention asks).
    Unbounded(SizeRefusal),
}

impl core::fmt::Display for SpheroidMiss {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let reading = match &self.verdict {
            Err(diag) => format!("left undecided: {diag}"),
            Ok(Decided { sign, .. }) => format!(
                "decided {} against the tolerance",
                match sign {
                    Sign::Positive => "positive",
                    Sign::Zero => "zero",
                    Sign::Negative => "negative",
                }
            ),
        };
        write!(f, "{}: {reading}", self.end.subject())
    }
}

impl core::fmt::Display for NotASpheroid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unbounded(refusal) => write!(f, "a spheroid's radius is no size: {refusal}"),
            Self::Miss(miss) => write!(f, "{miss}"),
        }
    }
}

impl core::error::Error for NotASpheroid {}

impl<T: Decide> SpheroidRadii<T> {
    /// **The one mint**: radii `(a, c)`, equatorial then polar, decided a
    /// spheroid's on `band`, the run's, each half once in order, and then
    /// two sizes ([`Size::of`], told in `role`). A sign decision reads an
    /// infinite radius as positive, so the size mint is where it refuses.
    ///
    /// # Errors
    ///
    /// [`NotASpheroid::Miss`] naming the first half the band does not
    /// decide as the convention asks; [`NotASpheroid::Unbounded`] where
    /// radii decided a spheroid's hold one that is no finite length.
    pub fn of(equatorial: T, polar: T, role: SizeRole, band: Band) -> Result<Self, NotASpheroid> {
        for &end in SpheroidEnd::ALL {
            let margin = Margin::of(end.margin(equatorial, polar));
            let verdict = geom_core::k_stats::decide_reported(end, margin, band);
            if !matches!(&verdict, Ok(d) if d.sign == Sign::Positive) {
                return Err(NotASpheroid::Miss(SpheroidMiss {
                    end,
                    verdict: verdict.map_err(Escalation::erased),
                }));
            }
        }
        let size = |x| Size::of(x, role).map_err(NotASpheroid::Unbounded);
        Ok(Self {
            equatorial: size(equatorial)?,
            polar: size(polar)?,
        })
    }

    /// **The mint at numbers the kernel derived**.
    ///
    /// # Errors
    ///
    /// As [`SpheroidRadii::of`].
    pub fn new(equatorial: T, polar: T, band: Band) -> Result<Self, NotASpheroid> {
        Self::of(equatorial, polar, SizeRole::Computed, band)
    }

    /// **The mint at the caller's or the file's own numbers**.
    ///
    /// # Errors
    ///
    /// As [`SpheroidRadii::of`].
    pub fn given(equatorial: T, polar: T, band: Band) -> Result<Self, NotASpheroid> {
        Self::of(equatorial, polar, SizeRole::Given, band)
    }

    /// **A fixture's radii**: numbers the run's linear band reads a
    /// spheroid's, as the mint decides them. The mint's reading is taken
    /// outside the recorder and the verdict log, so a row that counts a
    /// door's decisions counts the kernel's.
    ///
    /// # Panics
    ///
    /// Where a radius is no size, the band does not read the convention,
    /// or the run's tolerance has no band.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped: a fixture states its surface, so the mint's run is no kernel decision"
    )]
    #[allow(clippy::panic)]
    pub fn fixture(equatorial: T, polar: T, tol: geom_core::Tol) -> Self {
        let band = match Band::linear(tol) {
            Ok(band) => band,
            Err(e) => panic!("the run's tolerance has no linear band: {e:?}"),
        };
        match geom_core::k_stats::sealed(|| Self::given(equatorial, polar, band))
            .dropped_under("F83")
        {
            Ok(minted) => minted,
            Err(e) => panic!("a fixture's spheroid: {e}"),
        }
    }
}

impl<T: Real> SpheroidRadii<T> {
    /// **A fixture's radii at any scalar**: [`SpheroidRadii::fixture`] at
    /// `f64`, embedded ([`geom_core::lift::Embed`]).
    ///
    /// # Panics
    ///
    /// As [`SpheroidRadii::fixture`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at(equatorial: f64, polar: f64, tol: geom_core::Tol) -> Self {
        SpheroidRadii::<f64>::fixture(equatorial, polar, tol).lifted(&geom_core::lift::Embed)
    }

    /// `a`, a size.
    #[must_use]
    pub fn equatorial(self) -> Size<T> {
        self.equatorial
    }

    /// `c`, a size.
    #[must_use]
    pub fn polar(self) -> Size<T> {
        self.polar
    }

    /// `a`, in meters.
    #[must_use]
    pub fn equatorial_radius(self) -> T {
        self.equatorial.get()
    }

    /// `c`, in meters.
    #[must_use]
    pub fn polar_radius(self) -> T {
        self.polar.get()
    }

    /// The greater radius: a meridian's greatest rate in the latitude.
    #[must_use]
    pub fn greatest(self) -> T {
        self.equatorial_radius().max(self.polar_radius())
    }

    /// The lesser radius: a meridian's least rate in the latitude.
    #[must_use]
    pub fn least(self) -> T {
        self.equatorial_radius().min(self.polar_radius())
    }

    /// **The least radius of curvature of any section by a plane that holds
    /// a normal**, `m²/M` of the lesser and the greater radius: a ball of it
    /// rolls inside the spheroid.
    #[must_use]
    pub fn least_curvature_radius(self) -> T {
        self.least().powi(2) / self.greatest()
    }

    /// The lesser radius ([`Self::least`]) as a sphere's: the sphere about
    /// the centre that the spheroid holds and touches.
    ///
    /// # Panics
    ///
    /// Never: the lesser of two sizes is a size.
    #[must_use]
    pub fn least_radius(self) -> crate::Radius<T> {
        let Ok(size) = Size::new(self.least()) else {
            unreachable!("the lesser of two sizes is a size")
        };
        crate::Radius::decided(size)
    }

    /// **These radii at another scalar**, through a sealed lift, which
    /// keeps each radius the same number, so the decided convention holds
    /// of the lifted radii ([`Lift`]).
    #[must_use]
    pub fn lifted<U: Real>(self, lift: &impl Lift<T, U>) -> SpheroidRadii<U> {
        SpheroidRadii {
            equatorial: self.equatorial.lifted(lift),
            polar: self.polar.lifted(lift),
        }
    }

    /// **These radii at another scalar, where the lift has an image for
    /// both** ([`TryLift`]): `None` where it has none. The decision holds
    /// of the images where the lift answers with the very numbers it read,
    /// as [`geom_core::lift::CertifiedPoint`] does.
    #[must_use]
    pub fn try_lifted<U: Real>(self, lift: &impl TryLift<T, U>) -> Option<SpheroidRadii<U>> {
        Some(SpheroidRadii {
            equatorial: self.equatorial.try_lifted(lift)?,
            polar: self.polar.try_lifted(lift)?,
        })
    }
}

/// **The map of a spheroid onto the sphere of its lesser radius about its
/// centre**: lengths across its axis and heights along it are each scaled,
/// by a factor of at most one.
///
/// **It draws any two points together or leaves their distance as it is**,
/// so what is told apart on the images is as far apart on the body, and how
/// far an image stands off the sphere is no more than its point stands off
/// the spheroid. A line's image is a line, run at the line's own parameter,
/// and a plane section's a circle, run at the section's.
#[derive(Clone, Copy, Debug)]
pub struct ToSphere<T: Real> {
    frame: crate::Frame<T>,
    radius: crate::Radius<T>,
    /// The factor of the lengths across the axis.
    across: T,
    /// The factor of the heights along it.
    along: T,
}

impl<T: Real> ToSphere<T> {
    /// The map of the spheroid on `frame` of `radii`.
    #[must_use]
    pub fn of(frame: crate::Frame<T>, radii: SpheroidRadii<T>) -> Self {
        let least = radii.least();
        Self {
            frame,
            radius: radii.least_radius(),
            across: least / radii.equatorial_radius(),
            along: least / radii.polar_radius(),
        }
    }

    /// The sphere, on the spheroid's frame.
    #[must_use]
    pub fn sphere(&self) -> crate::Surface<T> {
        crate::Surface::Sphere {
            frame: self.frame,
            radius: self.radius,
        }
    }

    /// The centre, which the map keeps.
    #[must_use]
    pub fn centre(&self) -> Point3<T> {
        self.frame.origin()
    }

    /// The sphere's radius, the spheroid's lesser.
    #[must_use]
    pub fn radius(&self) -> T {
        self.radius.get()
    }

    /// `v` with its part across the axis and its part along it scaled.
    fn scaled(&self, v: Vec3<T>, (across, along): (T, T)) -> Vec3<T> {
        let axis = self.frame.axis();
        let up = v.dot(axis);
        (v - axis * up) * across + axis * (up * along)
    }

    fn inverse(&self) -> (T, T) {
        (T::one() / self.across, T::one() / self.along)
    }

    /// The image of a difference of two points.
    #[must_use]
    pub fn vector(&self, v: Vec3<T>) -> Vec3<T> {
        self.scaled(v, (self.across, self.along))
    }

    /// The image of a point's offset from the centre.
    #[must_use]
    pub fn offset(&self, p: Point3<T>) -> Vec3<T> {
        self.vector(p - self.frame.origin())
    }

    /// **The image of a line from the centre, in the frame's own
    /// coordinates**: the offset of its origin, and its direction. There a
    /// height is scaled apart from what is across the axis, so the rounding
    /// of the one is not in the other: near a pole of a long spheroid the
    /// lesser radius over the greater scales the height's, and would not
    /// scale what leaked into it.
    #[must_use]
    pub fn line(&self, line: crate::Line<T>) -> (Vec3<T>, Vec3<T>) {
        let way = line.dir.get();
        let frame = self.frame;
        let (x, y, h) = frame.local(line.origin);
        let turned = [frame.u_ref(), frame.v_ref(), frame.axis()].map(|e| way.dot(e));
        let [dx, dy, dh] = turned;
        (
            self.scaled_locally(Vec3::new(x, y, h)),
            self.scaled_locally(Vec3::new(dx, dy, dh)),
        )
    }

    /// [`Self::scaled`] of a vector in the frame's own coordinates.
    fn scaled_locally(&self, v: Vec3<T>) -> Vec3<T> {
        Vec3::new(v.x * self.across, v.y * self.across, v.z * self.along)
    }

    /// **What the map leaves of a depth into the spheroid** at the parameter
    /// `t` of a line's image, as [`Self::line`] gives it: `|M·w|/r`, `w` the
    /// image's point there from the centre, `M` the map and `r` the sphere's
    /// radius, and no less than `M`'s lesser factor, which is the least that
    /// it leaves of any. At the sphere it is exact at first order.
    #[must_use]
    pub fn depth_factor(&self, (w0, d): (Vec3<T>, Vec3<T>), t: T) -> T {
        let w = w0 + d * t;
        (self.scaled_locally(w).norm() / self.radius()).max(self.across.min(self.along))
    }

    /// The image of a point.
    #[must_use]
    pub fn point(&self, p: Point3<T>) -> Point3<T> {
        self.frame.origin() + self.offset(p)
    }

    /// The point whose image is `p`.
    #[must_use]
    pub fn point_back(&self, p: Point3<T>) -> Point3<T> {
        let centre = self.frame.origin();
        centre + self.scaled(p - centre, self.inverse())
    }

    /// A vector along the normal of the image of a plane of normal `n`: a
    /// normal goes by the inverse map.
    #[must_use]
    pub fn normal(&self, n: Vec3<T>) -> Vec3<T> {
        self.scaled(n, self.inverse())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{NotASpheroid, SpheroidEnd, SpheroidMiss, SpheroidRadii};
    use geom_core::k_stats::Bracket;
    use geom_core::lift::{CertifiedPoint, Embed};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Sign, SizeRefusal, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the run's band")
    }

    /// **The map onto the sphere inside draws points together and never
    /// apart**, each point of the spheroid to the sphere, and undoes itself,
    /// long and flat.
    ///
    /// Mutant: the map onto the sphere of the greater radius.
    #[test]
    fn the_map_onto_the_lesser_sphere_draws_points_together() {
        use geom_core::{Point3, Vec3};
        let frame = crate::Frame::new(
            Point3::new(0.3, -0.2, 0.1),
            Vec3::new(0.6, 0.0, 0.8),
            Vec3::new(0.0, 1.0, 0.0),
        );
        for (a, c) in [
            (1.0, 1.0),
            (1.0, 1.5),
            (1.5, 1.0),
            (1.0, 100.0),
            (100.0, 1.0),
        ] {
            let radii = SpheroidRadii::fixture(a, c, Tol::witness());
            let (body, onto) = (
                crate::Surface::Spheroid { frame, radii },
                super::ToSphere::of(frame, radii),
            );
            let (most, sphere) = (f64::max(a, c), onto.sphere());
            assert_eq!(onto.radius(), f64::min(a, c));
            let at = |i: i32| body.eval(f64::from(i) * 0.9, f64::from(i % 7) * 0.24 - 0.7);
            for i in 0..14 {
                let (p, q) = (at(i), onto.point(at(i)));
                let (u, v) = (f64::from(i) * 0.9, f64::from(i % 7) * 0.24 - 0.7);
                assert!(
                    q.distance(sphere.eval(u, v)) < 1e-14 * most,
                    "({a}, {c}) at {i}"
                );
                assert!(
                    onto.point_back(q).distance(p) < 1e-13 * most,
                    "({a}, {c}) at {i}"
                );
                let square = onto.normal(body.normal(u, v)).cross(sphere.normal(u, v));
                assert!(
                    square.norm() < 1e-12 * most,
                    "({a}, {c}) at {i}: the normal"
                );
                for j in 0..i {
                    let (own, image) = (p.distance(at(j)), q.distance(onto.point(at(j))));
                    assert!(
                        image <= own + 1e-14 * most,
                        "({a}, {c}): {image} past {own}"
                    );
                }
            }
        }
    }

    /// **The mint's table at `f64`, half by half**: numbers that are no
    /// spheroid's refuse at the first half they miss, decided as it is,
    /// and a margin in the band refuses there undecided; an oblate and a
    /// prolate pair are held bit for
    /// bit, and so are equal radii and a pair whose difference is in band.
    ///
    /// Mutants: the difference decided (a round pair refuses); the polar
    /// half dropped (`c < 0` refuses at no half).
    #[test]
    fn the_mint_refuses_what_no_spheroid_is_half_by_half() {
        use SpheroidEnd::{Equatorial, Polar};
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        for (what, a, c, want) in [
            ("a zero", 0.0, 1.0, (Equatorial, Some(Sign::Zero))),
            ("a negative", -2.0, 1.0, (Equatorial, Some(Sign::Negative))),
            ("a in band", mid, 1.0, (Equatorial, None)),
            ("a NaN", f64::NAN, 1.0, (Equatorial, None)),
            ("c zero", 1.0, 0.0, (Polar, Some(Sign::Zero))),
            ("c negative", 1.0, -2.0, (Polar, Some(Sign::Negative))),
            ("c in band", 1.0, mid, (Polar, None)),
        ] {
            match SpheroidRadii::given(a, c, b) {
                Err(NotASpheroid::Miss(SpheroidMiss { end, verdict })) => {
                    assert_eq!((end, verdict.ok().map(|d| d.sign)), want, "{what}");
                }
                got => panic!("{what}: refused at a half of the convention, got {got:?}"),
            }
        }
        for (a, c) in [(f64::INFINITY, 1.0), (1.0, f64::INFINITY)] {
            assert!(
                matches!(
                    SpheroidRadii::given(a, c, b),
                    Err(NotASpheroid::Unbounded(SizeRefusal::Unbounded { .. }))
                ),
                "({a}, {c}) reads the convention and one is no size"
            );
        }
        for (a, c) in [
            (2.0, 1.0),
            (1.0, 2.0),
            (1.0, 1.0),
            (1.0 + mid, 1.0),
            (1.0, 1.0 + mid),
        ] {
            let radii = SpheroidRadii::given(a, c, b).expect("two positive radii");
            assert_eq!(radii.equatorial_radius().to_bits(), a.to_bits());
            assert_eq!(radii.polar_radius().to_bits(), c.to_bits());
        }
    }

    /// **The mint reads an enclosure whole**: enclosures that overlap are
    /// a spheroid's; one that reaches zero is not decided.
    #[test]
    fn the_mint_reads_an_enclosure_whole() {
        let iv = Interval::from_bounds;
        let radii = SpheroidRadii::new(iv(1.0, 1.5), iv(1.25, 2.5), band()).expect("positive");
        assert_eq!(radii.polar_radius().hi(), 2.5);
        let got = SpheroidRadii::new(iv(1.0, 1.5), iv(-0.5, 2.0), band());
        assert!(
            matches!(
                &got,
                Err(NotASpheroid::Miss(SpheroidMiss {
                    end: SpheroidEnd::Polar,
                    verdict: Err(_)
                }))
            ),
            "{got:?}"
        );
    }

    /// **Two spheroids share content only where both radii do.**
    #[test]
    fn two_spheroids_of_one_radius_are_two_surfaces() {
        use crate::{Frame, Surface};
        use geom_core::{Point3, Vec3};
        let of = |a, c| Surface::Spheroid {
            frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radii: SpheroidRadii::<f64>::fixture(a, c, Tol::witness()),
        };
        let same = |s: &Surface<f64>, t: &Surface<f64>| s.shares_content_by(t, |x, y| x == y);
        assert!(same(&of(2.0, 1.0), &of(2.0, 1.0)));
        assert!(!same(&of(2.0, 1.0), &of(2.0, 1.5)), "the polar radius");
        assert!(!same(&of(2.0, 1.0), &of(2.5, 1.0)), "the equatorial radius");
    }

    /// **A chart closed over two poles gives every point a second
    /// place**, `S(u + π, π − v) = S(u, v)`, and no other revolved chart
    /// does.
    #[test]
    fn a_chart_closed_over_its_poles_names_each_point_twice() {
        use crate::{Frame, Radius, RingTorus, Surface};
        use core::f64::consts::PI;
        use geom_core::{Point3, Vec3};
        let tol = Tol::witness();
        let frame = Frame::new(Point3::new(0.5, -1.0, 2.0), Vec3::unit_y(), Vec3::unit_z());
        let radii = |a, c| SpheroidRadii::<f64>::fixture(a, c, tol);
        for (s, twin) in [
            (
                Surface::Sphere {
                    frame,
                    radius: Radius::fixture(1.5, tol),
                },
                true,
            ),
            (
                Surface::Spheroid {
                    frame,
                    radii: radii(2.0, 0.5),
                },
                true,
            ),
            (
                Surface::Spheroid {
                    frame,
                    radii: radii(0.5, 2.0),
                },
                true,
            ),
            (
                Surface::Cylinder {
                    frame,
                    radius: Radius::fixture(1.5, tol),
                },
                false,
            ),
            (
                Surface::Torus {
                    frame,
                    ring: RingTorus::fixture(2.0, 0.5, tol),
                },
                false,
            ),
        ] {
            let (u, v) = (0.7, 0.4);
            let apart = s.eval(u, v).distance(s.eval(u + PI, PI - v));
            assert_eq!(s.closes_over_poles(), twin, "{s:?}");
            assert_eq!(apart < 1e-13, twin, "{s:?}: {apart}");
        }
    }

    /// **The mint decides its two halves in order, each once**, the
    /// fixture none the log holds, and a lift none.
    #[test]
    fn the_mint_decides_its_two_halves_in_order() {
        let log = Bracket::open();
        let radii = SpheroidRadii::new(2.0_f64, 1.0, band()).unwrap();
        let rows: Vec<_> = log.finish().verdicts.iter().map(|v| v.predicate).collect();
        let ends: Vec<_> = SpheroidEnd::ALL.iter().map(|end| end.erased()).collect();
        assert_eq!(rows, ends);
        let log = Bracket::open();
        let _ = SpheroidRadii::fixture(2.0_f64, 1.0, Tol::witness());
        let up: SpheroidRadii<Interval> = radii.lifted(&Embed);
        let back: SpheroidRadii<f64> = up.try_lifted(&CertifiedPoint).expect("a point each");
        let recorded = log.finish();
        assert!(recorded.verdicts.is_empty() && recorded.escalations.is_empty());
        assert_eq!((back.equatorial_radius(), back.polar_radius()), (2.0, 1.0));
    }

    /// **A refusal says which half it missed and how**.
    #[test]
    fn a_refusal_names_its_half() {
        let text = SpheroidRadii::given(1.0, 0.0, band())
            .unwrap_err()
            .to_string();
        assert!(
            text.starts_with(SpheroidEnd::Polar.subject()) && text.contains("decided zero"),
            "{text}"
        );
    }
}
