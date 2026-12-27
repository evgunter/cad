//! **An elliptic cylinder's section, as its surface holds it** (DESIGN
//! `[surfaces]`, `[sizes]`), and the one door that states the cylinder
//! over an ellipse.
//!
//! [`SectionAxes`] are the two semi-axes of the section square to the
//! rulings, each a [`Radius`]: decided positive on the run's band and
//! nothing more. **They are not decided apart**, so a section that is
//! nearly round, or round, is held as any other. The two are in the
//! frame's order, not by size, and neither the order nor the directions
//! mean anything on a nearly round one: no reader divides by their
//! difference, and whether two walls are one surface compares their
//! sections as loci ([`Conic::pairing_gap`]),
//! never their axes.
//!
//! [`Surface::over_ellipse`] is the door, and the same door is spelled for
//! a wall stated by what sweeps it: [`Surface::swept_from_conic`], a conic
//! and a direction, and [`Surface::swept_from_circle`], a circle and its
//! lean, whose section is known without being read back. Circular against
//! elliptic is a choice of form for one wall (`[verdicts.consumers]`), so
//! it never refuses for being near.

use geom_core::k_stats::{AttemptEnd, Ended, decide, read_in_turn};
use geom_core::lift::{Lift, TryLift};
use geom_core::{Band, Decide, Margin, Real, RigidMotion, Sign, SizeRole, UnitVec3, Vec2, Vec3};

use crate::rows::RadiusMint;
use crate::surfaces::{NotARadius, Radius, Surface};
use crate::{Conic, Ellipse, Frame};

geom_core::decisions! {
    /// **The form the cylinder over an ellipse takes**, as
    /// [`Surface::over_ellipse`] reads it.
    pub enum CylinderForm {
        /// Whether a circular cylinder stands in for the wall: the margin
        /// is twice the greater of the difference of the semi-axes and how
        /// far a conic that sweeps the wall runs along it, meters.
        Round,
        /// The form taken: Zero the circular one, Positive the elliptic.
        Shown,
    }
}

/// **The two semi-axes of an elliptic cylinder's section**, each decided
/// positive where it was minted (the module docs).
#[derive(Clone, Copy)]
pub struct SectionAxes<T> {
    /// `a`, along the frame's `u_ref`.
    u: Radius<T>,
    /// `b`, along the frame's `v_ref`.
    v: Radius<T>,
}

/// The semi-axes render as their two numbers, `(a, b)`, so a reading of a
/// surface by its `Debug` reads the datums.
impl<T: Real> core::fmt::Debug for SectionAxes<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("")
            .field(&self.semi_u())
            .field(&self.semi_v())
            .finish()
    }
}

impl<T: Real> SectionAxes<T> {
    /// The semi-axes along `u_ref` and `v_ref`, each already decided.
    #[must_use]
    pub fn new(u: Radius<T>, v: Radius<T>) -> Self {
        Self { u, v }
    }

    /// `(a, b)`, as decided.
    #[must_use]
    pub fn radii(self) -> (Radius<T>, Radius<T>) {
        (self.u, self.v)
    }

    /// `a`, along `u_ref`, in meters.
    #[must_use]
    pub fn semi_u(self) -> T {
        self.u.get()
    }

    /// `b`, along `v_ref`, in meters.
    #[must_use]
    pub fn semi_v(self) -> T {
        self.v.get()
    }

    /// The larger semi-axis: the greatest distance of a wall point from
    /// the axis, and the greatest rate of the chart's `u`.
    #[must_use]
    pub fn greatest(self) -> T {
        self.semi_u().max(self.semi_v())
    }

    /// [`Self::greatest`], as decided: the witness of the semi-axis it is,
    /// told by the value it reads.
    #[must_use]
    pub fn greatest_radius(self) -> Radius<T> {
        self.u.greater(self.v)
    }

    /// The smaller: the least of the same two.
    #[must_use]
    pub fn least(self) -> T {
        self.semi_u().min(self.semi_v())
    }

    /// [`Self::least`], as decided: the witness of the semi-axis it is, told
    /// by the value it reads.
    #[must_use]
    pub fn least_radius(self) -> Radius<T> {
        self.u.lesser(self.v)
    }

    /// **The section's radius of curvature at its sharpest**,
    /// `min(a, b)²/max(a, b)`, at the ends of the longer axis.
    #[must_use]
    pub fn sharpest(self) -> T {
        self.least() * (self.least() / self.greatest())
    }

    /// **A vector across the axis in the section's unit coordinates**: its
    /// components along `frame`'s `u_ref` and `v_ref` over the semi-axes, in
    /// which the section is the unit circle and the chart's `u` its polar
    /// angle. `frame` is the wall's own.
    #[must_use]
    pub fn unit_of(self, frame: &Frame<T>, w: Vec3<T>) -> (T, T) {
        (
            w.dot(frame.u_ref()) / self.semi_u(),
            w.dot(frame.v_ref()) / self.semi_v(),
        )
    }

    /// **These semi-axes at another scalar**, through a sealed lift.
    #[must_use]
    pub fn lifted<U: Real>(self, lift: &impl Lift<T, U>) -> SectionAxes<U> {
        SectionAxes {
            u: self.u.lifted(lift),
            v: self.v.lifted(lift),
        }
    }

    /// **These semi-axes at another scalar, where the lift has an image
    /// for both** ([`TryLift`]).
    #[must_use]
    pub fn try_lifted<U: Real>(self, lift: &impl TryLift<T, U>) -> Option<SectionAxes<U>> {
        Some(SectionAxes {
            u: self.u.try_lifted(lift)?,
            v: self.v.try_lifted(lift)?,
        })
    }

    /// **The section at the height of `frame`'s origin**, wound about its
    /// axis from its `u_ref`: the ellipse whose parameter is the chart's
    /// `u`.
    #[must_use]
    pub fn ellipse(self, frame: &Frame<T>) -> Ellipse<T> {
        Ellipse::new(*frame, self.u.size(), self.v.size())
    }

    /// **A fixture's semi-axes**, each as [`Radius::fixture`].
    ///
    /// # Panics
    ///
    /// As [`Radius::fixture`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture(semi_u: T, semi_v: T, tol: geom_core::Tol) -> Self
    where
        T: Decide,
    {
        Self::new(Radius::fixture(semi_u, tol), Radius::fixture(semi_v, tol))
    }

    /// **A fixture's semi-axes at any scalar**, as [`Radius::fixture_at`].
    ///
    /// # Panics
    ///
    /// As [`Radius::fixture`].
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at(semi_u: f64, semi_v: f64, tol: geom_core::Tol) -> Self {
        SectionAxes::<f64>::fixture(semi_u, semi_v, tol).lifted(&geom_core::lift::Embed)
    }
}

/// **Whether a circular cylinder stands in for a wall** whose semi-axes
/// differ by `apart` in size, swept by a conic that reaches `rise` along it
/// on either side of its centre: the one reading of the form
/// ([`Surface::over_ellipse`]). In band and undecided it does not.
///
/// The conic is a rim of the wall. A circular cylinder's circles are its
/// level sections, so a circle that rises across it is none of its curves,
/// however nearly round the wall is: a circle of radius `r` leaned by `θ`
/// rises by `r·sin θ`, and its wall is off round by `r·θ²/2` alone.
///
/// The rim's own reader holds the same rule: `geom_brep`'s
/// `cylinder_rim_axial` takes a rim for level where twice its rise reads
/// Zero. So a rim that this lets onto a circular wall is level there, and
/// the two move together.
///
/// Two readings in turn, since the elliptic form is exact at any semi-axes:
/// where the margin does not decide, that form is the answer and no
/// question is left open on the node.
fn reads_round<T: Decide>(apart: T, rise: T, band: Band) -> bool {
    let read = read_in_turn(
        CylinderForm::Shown,
        [Form::Round, Form::Elliptic],
        |form| -> Result<Result<Sign, Ended<()>>, core::convert::Infallible> {
            Ok(match form {
                Form::Round => {
                    let margin = Margin::of(apart.max(rise) * T::from_f64(2.0));
                    match decide(CylinderForm::Round, margin, band) {
                        Ok(Sign::Zero) => Ok(Sign::Zero),
                        Ok(Sign::Positive | Sign::Negative) => Ok(Sign::Positive),
                        Err(e) => Err(Ended {
                            ending: AttemptEnd::Undecided(e.erased()),
                            report: (),
                        }),
                    }
                }
                Form::Elliptic => Ok(Sign::Positive),
            })
        },
    );
    matches!(read, Ok(Ok(Sign::Zero)))
}

/// The two forms, in the order they are asked ([`reads_round`]).
#[derive(Clone, Copy)]
enum Form {
    Round,
    Elliptic,
}

impl<T: Decide> Surface<T> {
    /// **The cylinder over an ellipse**: the wall ruled along `frame`'s
    /// axis whose section square to it has the semi-axes `semi_u` along
    /// `u_ref` and `semi_v` along `v_ref`. The one door that states one,
    /// for every producer.
    ///
    /// **The form.** Where twice the difference of the semi-axes reads Zero
    /// the wall is stored as the circular cylinder of their mean radius
    /// `m`, on the same frame. It stands in for the wall to within half of
    /// ε in both things its edges read:
    ///
    /// - every wall point lies within `|a − b|/2` of it, and at the
    ///   parameter it has on the wall it is off by exactly that much, so
    ///   an edge's chart image is the wall's;
    /// - its normal is turned from the wall's by an angle of sine at most
    ///   `|a² − b²|/(a² + b²)`, which at the lever `m` is at most
    ///   `|a − b|`, so a plane tangent to the wall is tangent to it.
    ///
    /// The other half is the joint's own: a stand-in that spent all of ε
    /// would leave a tangent plane's rounding to put a smooth joint in the
    /// band.
    ///
    /// Everywhere else, in band and undecided included, the wall is
    /// stored as [`Surface::EllipticCylinder`], which is exact at any
    /// semi-axes. So no section refuses for being nearly round.
    ///
    /// At a dual the form is the value's, and the round form's radius
    /// carries the mean of the two derivatives: a wall seeded away from
    /// round at a round value (a section stretched along one axis) loses
    /// the part of its derivative that no circular cylinder has. A lean
    /// seeded at zero loses nothing, since the semi-axis it shortens has
    /// derivative zero there.
    ///
    /// # Errors
    ///
    /// [`NotARadius`] for a semi-axis the band does not decide positive,
    /// or that is no finite length.
    pub fn over_ellipse(
        frame: Frame<T>,
        semi_u: T,
        semi_v: T,
        role: SizeRole,
        band: Band,
    ) -> Result<Self, NotARadius> {
        if reads_round((semi_u - semi_v).abs(), T::zero(), band) {
            return Self::round_wall(frame, semi_u + semi_v, role, band);
        }
        Self::elliptic_wall(frame, (semi_u, semi_v), role, band)
    }

    /// **The wall a conic sweeps along a direction**, `conic` moved along
    /// `along` as it is written, at any lean from the conic's plane: the
    /// cylinder over the conic's shadow square to `along`, on
    /// [`Self::over_ellipse`]'s one reading of the form. Its axis is
    /// `along`, through the conic's centre.
    ///
    /// The shadow's semi-diameters are conjugate and not its axes. With `P`
    /// and `Q` their squares and `R` their product, its semi-axes sum to
    /// `√(P + Q + 2D)`, `D` the area they span over `π`, and differ by
    /// `√((P − Q)² + 4R²)` over that sum: with how far the conic rises along
    /// the wall, what the form is decided on, with no direction read. Only a
    /// wall stored as an ellipse's reads its principal directions, whose
    /// angle is defined wherever the two are apart. A round one's `u_ref` is
    /// the first semi-diameter's shadow, which means nothing beyond being a
    /// direction of it.
    ///
    /// # Errors
    ///
    /// As [`Self::over_ellipse`]: a direction in the conic's plane flattens
    /// the shadow, and its shorter semi-axis is not decided positive.
    pub fn swept_from_conic(
        conic: &dyn Conic<T>,
        along: UnitVec3<T>,
        role: SizeRole,
        band: Band,
    ) -> Result<Self, NotARadius> {
        Self::swept_as(
            conic,
            along,
            |apart, rise| reads_round(apart, rise, band),
            role,
            band,
        )
    }

    /// **[`Self::swept_from_conic`]'s wall in the general form**, however
    /// nearly round: for a producer that holds an ellipse and not the wall's
    /// rims, which the circular form has to be shown to hold. The general
    /// form holds any.
    ///
    /// # Errors
    ///
    /// As [`Self::swept_from_conic`].
    pub fn elliptic_from_conic(
        conic: &dyn Conic<T>,
        along: UnitVec3<T>,
        role: SizeRole,
        band: Band,
    ) -> Result<Self, NotARadius> {
        Self::swept_as(conic, along, |_, _| false, role, band)
    }

    /// The wall `conic` sweeps along `along`, circular where `round` of its
    /// semi-axes' difference and the conic's rise says so.
    #[expect(
        clippy::disallowed_methods,
        reason = "the axis through the conic's centre is the wall's own datum, and any point of it serves"
    )]
    fn swept_as(
        conic: &dyn Conic<T>,
        along: UnitVec3<T>,
        round: impl FnOnce(T, T) -> bool,
        role: SizeRole,
        band: Band,
    ) -> Result<Self, NotARadius> {
        let two = T::from_f64(2.0);
        let w = along.get();
        let shadow = |v: Vec3<T>| v - w * v.dot(w);
        let (a, b) = conic.semi_diameters();
        let rise = (a.dot(w).powi(2) + b.dot(w).powi(2)).sqrt();
        let (a, b) = (shadow(a), shadow(b));
        let (p, q, r) = (a.norm_squared(), b.norm_squared(), a.dot(b));
        let area = a.cross(b).norm();
        let sum = (p + q + two * area).sqrt();
        let apart = ((p - q).powi(2) + (two * r).powi(2)).sqrt() / sum;
        let origin = conic.frame().origin();
        let on =
            |u: Vec3<T>| Frame::of_motion(&RigidMotion::squared_about_stated(origin, along, u));
        if round(apart, rise) {
            return Self::round_wall(on(a), sum, role, band);
        }
        // atan2: turn — twice the principal direction's angle from `a`, as
        // the conjugate pair's parameter
        let (s, c) = ((two * r).atan2(p - q) / two).sin_cos();
        let first = a * c + b * s;
        let length = first.norm();
        Self::elliptic_wall(on(first), (length, area / length), role, band)
    }

    /// **The wall a circle sweeps as it leans**: the circle of `radius`
    /// about `circle`'s origin in its `uv` plane, moved along
    /// `w + lean.x·u + lean.y·v`, on [`Self::over_ellipse`]'s one reading
    /// of the form. It is [`Self::swept_from_conic`]'s wall where the
    /// producer holds the lean and not a direction to read it back from.
    ///
    /// With `N = √(1 + |lean|²)` the section's semi-axes are `radius`,
    /// square to the lean, and `radius/N` along it, and the circle rises by
    /// `|lean|` of the second. Each frame is `circle` turned by its own
    /// axes, so it is as rigid as `circle` is:
    ///
    /// - the round wall keeps `u_ref` over `circle`'s `u`, its azimuth `0`
    ///   the ruling through the circle's start; a zero lean turns nothing,
    ///   and the wall is the cylinder about `circle` of `radius`;
    /// - the elliptic wall's `u_ref` is along the lean.
    ///
    /// # Errors
    ///
    /// As [`Self::over_ellipse`]: a lean so far that `radius/N` is not
    /// decided positive.
    pub fn swept_from_circle(
        circle: RigidMotion<T>,
        radius: T,
        lean: Vec2<T>,
        role: SizeRole,
        band: Band,
    ) -> Result<Self, NotARadius> {
        let one = T::one();
        // Squared by coordinate, so that over a box about zero it is no
        // less than zero and has a root.
        let square = lean.norm_squared();
        let slant = (one + square).sqrt();
        let along = radius / slant;
        if reads_round(radius - along, along * square.sqrt(), band) {
            // Leaned along `v` about `u`, and then along `u` about the
            // `v` that leaves: `u` ends in the plane of itself and the
            // axis, which is its shadow's direction.
            let frame = circle
                .leaned_along_v(lean.y)
                .leaned_along_u(lean.x / (one + lean.y.powi(2)).sqrt());
            return Self::round_wall(Frame::of_motion(&frame), radius + along, role, band);
        }
        let frame = circle.spun_toward(lean).leaned_along_u(square.sqrt());
        Self::elliptic_wall(Frame::of_motion(&frame), (along, radius), role, band)
    }

    /// The circular cylinder that stands in for a wall whose semi-axes sum
    /// to `sum`.
    fn round_wall(frame: Frame<T>, sum: T, role: SizeRole, band: Band) -> Result<Self, NotARadius> {
        let radius = Radius::of(sum / T::from_f64(2.0), role, RadiusMint::Convention, band)?;
        Ok(Self::Cylinder { frame, radius })
    }

    /// The wall over the ellipse of these semi-axes, each decided positive.
    fn elliptic_wall(
        frame: Frame<T>,
        (semi_u, semi_v): (T, T),
        role: SizeRole,
        band: Band,
    ) -> Result<Self, NotARadius> {
        let radius = |r: T| Radius::of(r, role, RadiusMint::Convention, band);
        Ok(Self::EllipticCylinder {
            frame,
            section: SectionAxes::new(radius(semi_u)?, radius(semi_v)?),
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Dual, Interval, Point3, Real, SizeRole, Sym, Tol, Vec3};

    use super::SectionAxes;
    use crate::{Conic as _, Curve3, Ellipse, Frame, NotARadius, Surface};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the run's band")
    }

    fn frame<T: Real>() -> Frame<T> {
        Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
    }

    fn over<T: geom_core::Decide>(a: T, b: T) -> Result<Surface<T>, NotARadius> {
        Surface::over_ellipse(frame(), a, b, SizeRole::Given, band())
    }

    /// `(a, b)` where the door stores an ellipse's wall, else `None`.
    fn elliptic<T: Real>(s: &Surface<T>) -> Option<(T, T)> {
        match s {
            Surface::EllipticCylinder { section, .. } => Some((section.semi_u(), section.semi_v())),
            Surface::Cylinder { .. } => None,
            other => panic!("the door states a cylinder, got {other:?}"),
        }
    }

    /// **The door never refuses for being nearly round**: to within half
    /// of ε it stores the mean circle, and in band and past it the ellipse as
    /// given, whichever semi-axis is the longer. A semi-axis that is no
    /// length refuses as a radius does.
    ///
    /// Mutants: the in-band reading refusing, or taking the circle; the
    /// circle of either semi-axis, which stands off by the whole
    /// difference.
    #[test]
    fn a_nearly_round_section_takes_a_form_and_never_refuses() {
        let b = band();
        let mid = f64::midpoint(b.zero(), b.escalate());
        for sign in [1.0, -1.0] {
            let gap = sign * 0.499 * b.zero();
            let Ok(Surface::Cylinder { radius, .. }) = over(1.0 + gap, 1.0) else {
                panic!("a section within half of ε of round is stored as a circle")
            };
            assert!((radius.get() - (1.0 + gap / 2.0)).abs() <= 4.0 * f64::EPSILON);
            // Half of ε apart, where a stand-in would still be within ε, to
            // far past the band.
            for gap in [0.75 * b.zero(), b.zero(), mid, 2.0 * b.escalate(), 0.5] {
                let (a, c) = (1.0 + sign * gap, 1.0);
                assert_eq!(elliptic(&over(a, c).unwrap()), Some((a, c)), "gap {gap}");
            }
        }
        for (a, c) in [(0.0, 1.0), (1.0, -1.0), (mid, 1.0), (f64::NAN, 1.0)] {
            assert!(matches!(over(a, c), Err(NotARadius::NotPositive(_))));
        }
        assert!(matches!(
            over(1.0, f64::INFINITY),
            Err(NotARadius::Unbounded(_))
        ));
    }

    /// **A swept conic's wall is the one it sweeps**: every point of the
    /// conic, moved any way along the direction, is on it, at any lean and
    /// from any phase; its section's area is the conic's by the lean's
    /// cosine; and a direction in the conic's plane sweeps no wall.
    ///
    /// Mutants: the shadow's conjugate pair stored as its axes; the angle
    /// not halved; the conic's own semi-axes stored.
    #[test]
    fn a_conic_sweeps_the_wall_over_its_shadow() {
        let size = geom_core::Size::fixture;
        let ellipse = Curve3::Ellipse(Ellipse::new(frame(), size(2.0), size(0.75)));
        let circle = Curve3::Circle(crate::Circle::new(frame(), size(1.5)));
        for (curve, area) in [(&ellipse, 1.5), (&circle, 2.25)] {
            for (lean, turn) in [(0.0, 0.0), (0.4, 0.0), (0.9, 1.0), (1.3, 2.5), (2.5, -1.2)] {
                let (s, c) = f64::sin_cos(lean);
                let along = Vec3::new(s * f64::cos(turn), s * f64::sin(turn), c);
                let along = geom_core::UnitVec3::stated(along).unwrap();
                let conic = curve.conic().unwrap();
                let wall =
                    Surface::swept_from_conic(conic, along, SizeRole::Given, band()).unwrap();
                let (a, b) = match &wall {
                    Surface::Cylinder { radius, .. } => (radius.get(), radius.get()),
                    s => elliptic(s).unwrap(),
                };
                assert!((a * b - area * c.abs()).abs() < 1e-14, "area at {lean}");
                let f = wall.frame().unwrap();
                for i in 0..16 {
                    let t = f64::from(i) * 0.5;
                    let q = curve.eval(t) + along.get() * (t - 3.0) - f.origin();
                    let (x, y) = (q.dot(f.u_ref()) / a, q.dot(f.v_ref()) / b);
                    assert!((x.hypot(y) - 1.0).abs() < 1e-13, "off at {lean} {turn} {t}");
                }
            }
            let flat = geom_core::UnitVec3::stated(Vec3::unit_x()).unwrap();
            assert!(matches!(
                Surface::swept_from_conic(curve.conic().unwrap(), flat, SizeRole::Given, band()),
                Err(NotARadius::NotPositive(_))
            ));
        }
    }

    /// **A leaned circle's wall is the one the general door sweeps**: at any
    /// lean and turn, a point of either is on the other, their axes agree and
    /// so do their forms, which part where the circle's rise along the wall
    /// passes half of ε and not where the section stops being round. An
    /// upright circle's wall is the cylinder about it, bit for bit.
    ///
    /// Mutants: the form read off the semi-axes alone; the lean's two spins
    /// run in the other order, which leaves `u_ref` off the start's ruling.
    #[test]
    fn a_leaned_circle_sweeps_the_general_doors_wall() {
        let half = 0.5 * band().zero();
        let radius = 1.5;
        let motion = geom_core::RigidMotion::rotation(geom_core::UnitVec3::exact_x(), 0.7)
            .unwrap()
            .with_origin(Point3::new(0.3, -2.0, 5.0));
        let placed = Frame::of_motion(&motion);
        let circle = Curve3::Circle(crate::Circle::new(placed, geom_core::Size::fixture(radius)));
        for (lean, round) in [
            (0.0, true),
            (0.9 * half / radius, true),
            (1.1 * half / radius, false),
            (1e-5, false),
            (0.4, false),
            (7.0, false),
        ] {
            for turn in [0.0, 1.0, 2.5, -1.2] {
                let at = geom_core::Vec2::new(lean * f64::cos(turn), lean * f64::sin(turn));
                let wall = Surface::swept_from_circle(motion, radius, at, SizeRole::Given, band())
                    .unwrap();
                let along = placed.axis() + placed.u_ref() * at.x + placed.v_ref() * at.y;
                let along = geom_core::UnitVec3::stated(along.normalize()).unwrap();
                let conic = circle.conic().unwrap();
                let general =
                    Surface::swept_from_conic(conic, along, SizeRole::Given, band()).unwrap();
                let what = format!("lean {lean}, turn {turn}");
                assert_eq!(elliptic(&wall).is_none(), round, "{what}: the form");
                assert_eq!(wall.kind(), general.kind(), "{what}: one form");
                let f = general.frame().unwrap();
                let (a, b) = match &general {
                    Surface::Cylinder { radius, .. } => (radius.get(), radius.get()),
                    s => elliptic(s).unwrap(),
                };
                for i in 0..16 {
                    let t = f64::from(i) * 0.4;
                    let q = wall.eval(t, 0.3 * t) - f.origin();
                    let off = (q.dot(f.u_ref()) / a).hypot(q.dot(f.v_ref()) / b) - 1.0;
                    assert!(off.abs() < 1e-13, "{what}: off the general wall by {off:e}");
                }
                if round {
                    let start = placed.u_ref() - along.get() * placed.u_ref().dot(along.get());
                    let u = wall.frame().unwrap().u_ref();
                    assert!(u.cross(start).norm() < 1e-15, "{what}: the start's ruling");
                }
            }
        }
        let upright = Surface::swept_from_circle(
            motion,
            radius,
            geom_core::Vec2::zero(),
            SizeRole::Given,
            band(),
        )
        .unwrap();
        let about = Surface::Cylinder {
            frame: placed,
            radius: crate::Radius::fixture(radius, Tol::witness()),
        };
        assert_eq!(format!("{upright:?}"), format!("{about:?}"));
    }

    /// **A circle swept at a lean seeded at zero** is round at the value,
    /// and its radius's derivative is zero.
    #[test]
    fn a_sweep_leaned_from_zero_keeps_its_derivative() {
        let lean = Dual::variable(0.0_f64);
        let along = geom_core::UnitVec3::along(Vec3::new(lean.sin(), Dual::zero(), lean.cos()));
        let circle = Curve3::Circle(crate::Circle::new(
            frame::<Dual<f64>>(),
            geom_core::Size::fixture(Dual::constant(2.0)),
        ));
        let Ok(Surface::Cylinder { radius, .. }) =
            Surface::swept_from_conic(circle.conic().unwrap(), along, SizeRole::Given, band())
        else {
            panic!("round at the value")
        };
        assert_eq!((radius.get().value, radius.get().deriv), (2.0, 0.0));
    }

    /// **At an enclosure and a symbol the form is the general one unless
    /// round is shown**: overlapping boxes, which hold a circle and
    /// ellipses both, are stored as they are; one symbol used twice is a
    /// circle.
    #[test]
    fn an_undecided_box_is_stored_as_it_is() {
        let iv = Interval::from_bounds;
        let wide = over(iv(1.0, 1.5), iv(1.25, 2.0)).expect("no refusal");
        let (a, c) = elliptic(&wide).expect("the general form");
        assert_eq!((a.lo(), a.hi(), c.lo(), c.hi()), (1.0, 1.5, 1.25, 2.0));
        assert!(elliptic(&over(iv(1.0, 1.0), iv(1.0, 1.0)).unwrap()).is_none());
        let r = Sym::<Interval>::from_f64(1.5);
        assert!(elliptic(&over(r, r).unwrap()).is_none());
    }

    /// **A circle leaned from zero keeps its derivative**: a radius `r`
    /// swept at a lean `θ` seeded at zero has the semi-axes `r` and
    /// `r·cos θ`, whose stand-in's radius has the derivative of both.
    #[test]
    fn a_lean_seeded_at_zero_keeps_its_derivative() {
        let lean = Dual::variable(0.0_f64);
        let r = Dual::constant(2.0);
        let Ok(Surface::Cylinder { radius, .. }) = over(r, r * lean.cos()) else {
            panic!("round at the value")
        };
        assert_eq!((radius.get().value, radius.get().deriv), (2.0, 0.0));
    }

    /// **What the stand-in is off by**, at the widest section it stands
    /// in for: a wall point and the stand-in's at one parameter, and the
    /// two normals at the lever of its radius, within a quarter and a half
    /// of ε round the whole turn.
    ///
    /// Mutant: a stand-in of radius `a`, off by `|a − b|`.
    #[test]
    fn the_stand_in_is_within_epsilon_in_place_and_in_turn() {
        let eps = band().zero();
        // Both ends of the scale a wall this near its band has.
        for b in [1.0, 40.0 * eps] {
            let a = b + 0.499 * eps;
            let round = over(a, b).unwrap();
            let Surface::Cylinder { radius, .. } = round else {
                panic!("within ε of round")
            };
            let wall = Surface::EllipticCylinder {
                frame: frame(),
                section: SectionAxes::fixture(a, b, Tol::witness()),
            };
            for i in 0..64 {
                let u = f64::from(i) * core::f64::consts::TAU / 64.0;
                let gap = wall.eval(u, 0.0).distance(round.eval(u, 0.0));
                assert!(gap <= 0.25 * eps + 1e-15, "off by {gap:e} at {u}");
                let p = wall.eval(u, 0.0) - Point3::origin();
                let turn = wall.normal(u, 0.0).cross(p.normalize()).norm();
                assert!(turn * radius.get() <= 0.5 * eps, "turned {turn:e} at {u}");
            }
        }
    }

    /// **The section is the chart's `u`**: the ellipse at the frame's
    /// height is the wall's level curve, parameter for parameter.
    #[test]
    fn the_section_ellipse_is_the_charts_level_curve() {
        let section = SectionAxes::fixture(1.3, 0.5, Tol::witness());
        let wall = Surface::EllipticCylinder {
            frame: frame(),
            section,
        };
        let e = section.ellipse(&frame());
        for u in [-2.0, 0.0, 0.7, 3.0] {
            assert!(e.point_at(u).distance(wall.eval(u, 0.0)) < 1e-15);
        }
        assert!((section.sharpest() - 0.25 / 1.3).abs() < 1e-15);
        assert_eq!((section.greatest(), section.least()), (1.3, 0.5));
    }

    /// **A developable kind's tangent plane is one along each ruling**, and
    /// the four that say so are the four whose charts are ruled in `v`.
    #[test]
    fn a_developable_walls_normal_is_one_along_its_rulings() {
        use crate::{ConeSlope, Radius, SurfaceKind};
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let tol = Tol::witness();
        let ruled = [
            Surface::Plane { frame },
            Surface::Cylinder {
                frame,
                radius: Radius::fixture(1.0, tol),
            },
            Surface::EllipticCylinder {
                frame,
                section: SectionAxes::fixture(3.0, 0.3, tol),
            },
            Surface::Cone {
                frame,
                slope: ConeSlope::fixture(0.4),
            },
        ];
        for s in &ruled {
            for u in [0.0, 0.4, 2.0] {
                let turn = s.normal(u, 0.5) - s.normal(u, 2.5);
                assert!(turn.norm() < 1e-14, "{:?} at {u}", s.kind());
            }
        }
        for kind in SurfaceKind::ALL {
            let held = ruled.iter().any(|s| s.kind() == kind);
            assert_eq!(kind.developable(), held, "{kind:?}");
        }
    }
}
