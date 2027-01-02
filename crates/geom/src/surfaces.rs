//! Analytic surfaces: the [`Surface`] closed enum and its evaluators.
//!
//! Surface kinds form a **closed enum** per D3 (`docs/DESIGN.md`):
//! intersection needs pairwise dispatch (plane×cylinder, cylinder×torus,
//! …), and a closed enum makes every dispatch site exhaustively checked
//! at compile time. The [`Surface::Nurbs`] variant is the universal
//! fallback — it carries a validated [`NurbsSurface`] payload (see
//! [`nurbs`]) and its evaluator arms are real.
//!
//! # Surface conventions (normative; the surface half)
//!
//! The crate docs carry the conventions curves and surfaces share —
//! units, complete loci (here: the infinite plane, the full cylinder,
//! both cone nappes), the no-range-reduction rule and its bit-identity
//! policy, conventional-and-unchecked frame fields, totality and
//! poison, and the evaluation-code discipline. These are the
//! surface-specific ones:
//!
//! - **The reference frame.** Every axisymmetric variant carries a unit
//!   `axis` and a unit `u_ref ⊥ axis`; the third frame vector is always
//!   `v_ref = axis × u_ref`, **computed, never stored** — the frame
//!   `(u_ref, v_ref, axis)` is right-handed by construction. The
//!   plane's frame is the same shape with `normal` in the axis role.
//!   `u_ref` carries the **seam** (where u = 0 lives).
//! - **The azimuthal frame is one body, and it is not here.** The
//!   radial unit vector at azimuth `u`, its derivative the tangential,
//!   and the `v_ref` above are the interior `crate::azimuth` module's
//!   doors; that module is the one home for the formula, its
//!   association order and the seam convention, and it is shared with
//!   the curve half. Every azimuthal evaluator below starts from it,
//!   one `sin_cos` call per parameter.
//! - **Normals are derived, not stored**: `normal(u, v)` is
//!   `(∂S/∂u × ∂S/∂v).normalize()` — the orientation is the
//!   parameterization's, full stop. There is no "outward" concept at
//!   this layer: a face's material side is topology's to carry (D1's
//!   interior-left rule); the surface only promises which way its
//!   *chart* orients. (For the closed surfaces below, the chosen charts
//!   happen to give the intuitive out-of-the-material direction —
//!   radially out of the cylinder, out of the sphere and torus — a
//!   convenience, not a contract.)
//! - **Parameterization singularities are chart defects, documented
//!   per variant, and they poison the derived normal honestly**: where
//!   `∂S/∂u = 0` (sphere poles, cone apex) the cross product vanishes
//!   and `normalize` yields the scalar's poison — no branch, no
//!   fabricated limit direction. (Exactly AT the singularity, that is;
//!   just off it the cross product is tiny but nonzero, and
//!   `normalize`'s power-of-two prescale returns its direction — the
//!   nappe's normal — however small it is.) The SURFACE is regular at a sphere
//!   pole (the chart isn't); the cone apex is a genuine surface
//!   singularity (no tangent plane exists). Pole handling (tessellation
//!   fans, revolve's pole vertices) is downstream case analysis on
//!   *topology*, never a special path inside these evaluators.
//! - **The conventional fields** here are `axis`, `normal` and `u_ref`
//!   (unit; `u_ref ⊥ axis`, ⊥ `normal`), unchecked per the crate
//!   docs' rule.

pub mod along;
pub mod approx;
pub mod cone;
pub mod cone_slope;
pub mod elliptic;
pub mod inversion;
mod nearest;
pub mod nurbs;
pub mod projection;
pub mod radius;
pub mod ring;
pub mod screw;
pub mod screw_fit;
pub mod sheet;
pub mod spheroid;

use std::sync::Arc;

use geom_core::decision::{Escalation, Names};
use geom_core::period::Period;
use geom_core::spline::SpanLocate;
use geom_core::{Band, Point3, Real, Vec3};

use crate::curves::Line;
use crate::datum::{AnalyticData, DatumValue};
use crate::frame::Frame;

use crate::azimuth;
pub use along::JetAlong;
pub use approx::{
    ApproxSurface, ApproxWindow, BlendCertificate, BlendDescription, BlendForm, BlendSupport,
    DescribedKind, FitCertificate, NormalSide, OffsetCertificate, OffsetClassification,
    ScrewCertificate, SurfaceDescription, SurfaceSpec,
};
pub use cone::{Cone, ConeHold, mutant as cone_mutant};
pub use cone_slope::{ConeSlope, ConeSlopeRefusal, HalfAngleRefusal};
pub use elliptic::{CylinderForm, SectionAxes};
pub use inversion::{
    INVERT_DEPTH, INVERT_FLOOR, INVERT_MAX_CELLS, INVERT_SAME_FOOT, SurfaceInversion,
    SurfaceInversionRefusal,
};
pub use nurbs::{
    ConstantAlong, NurbsSurface, Pieces, Reach, RunSide, SpanBeside, SurfaceJet, SurfaceJet3,
    SurfaceWindow,
};
pub use projection::{SurfaceProjection, SurfaceProjectionRun};
pub use radius::{NotARadius, Radius, RadiusNotPositive, RadiusRefusal};
pub use ring::{NotARing, NotARingTorus, RingTorus};
pub use screw::{Screw, SweptByScrew};
pub use sheet::{NotASheet, SheetSide, SpindleEnd, SpindleMiss, SpindleSheet};
pub use spheroid::{NotASpheroid, SpheroidEnd, SpheroidMiss, SpheroidRadii, ToSphere};

/// An analytic surface — a **complete locus**. Units, the
/// no-range-reduction rule and its bit-identity policy, and the
/// conventional-and-unchecked field rule are the crate docs'; the
/// reference frame, seam placement, derived normals and the chart
/// singularities are this module's.
///
/// Fields are public data (D2: conventions are carried by data);
/// construction is by struct-literal variant syntax. A cylinder's and a
/// sphere's `radius` is a [`Radius`], so stating one takes a radius
/// decided positive on the run's band ([`Radius::of`]); a torus's
/// `ring` is a [`RingTorus`], decided a ring on it ([`RingTorus::of`]);
/// a cone is a [`Cone`], held at its apex or at a circle, its slope a
/// [`ConeSlope`], minted by [`ConeSlope::of`]; a spindle's `sheet` is a [`SpindleSheet`],
/// decided a sheet's on the run's band ([`SpindleSheet::of`]); a
/// spheroid's `radii` are [`SpheroidRadii`], each decided positive on it
/// ([`SpheroidRadii::of`]); and an elliptic cylinder's `section` is
/// [`SectionAxes`], two radii.
///
/// **`Clone`, not `Copy` (M5 PR 3, accepted and binding):** the
/// [`Surface::Nurbs`] payload is an [`Arc`]-shared [`NurbsSurface`], so
/// the enum is cheap to clone (one refcount) but no longer `Copy`. The
/// payload is immutable after validated construction — sharing is
/// D9-clean (no address-dependent behavior, no interior mutability).
#[derive(Clone)]
pub enum Surface<T: Real> {
    /// The infinite plane `S(u, v) = origin + u_ref·u + v_ref·v` with
    /// `v_ref = normal × u_ref`.
    ///
    /// - `u`, `v` in meters (arc-length parameters on the unit frame);
    ///   domain ℝ², not periodic. `normal ⊥ u_ref`, both unit: the
    ///   frame's.
    /// - The chart normal `∂u × ∂v` is exactly the stored `normal` (in
    ///   exact arithmetic): `u_ref × v_ref = normal` for the
    ///   right-handed frame.
    Plane {
        /// The placement: the point at `(0, 0)`, the normal as its axis
        /// and the `u` direction as its `u_ref`, held as the rigid frame
        /// it is.
        frame: Frame<T>,
    },

    /// The infinite cylinder
    /// `S(u, v) = origin + radial(u)·radius + axis·v`.
    ///
    /// - `u` in radians, 2π-periodic (the azimuth; seam at `u_ref`);
    ///   `v` in meters along `axis` (`origin` is the `v = 0` point on
    ///   the axis); domain ℝ².
    /// - Chart normal: `radial(u)` — radially outward, since
    ///   `∂u × ∂v = tangential·r × axis = radial·r` and `radius > 0`.
    /// - No chart singularities.
    Cylinder {
        /// The placement: the `v = 0` point on the axis, the axis and the
        /// seam, held as the rigid frame it is.
        frame: Frame<T>,
        /// The radius in meters, decided positive where the surface was
        /// minted.
        radius: Radius<T>,
    },

    /// The infinite elliptic cylinder
    /// `S(u, v) = origin + u_ref·(a·cos u) + v_ref·(b·sin u) + axis·v`,
    /// `a` and `b` its section's semi-axes.
    ///
    /// - `u` in radians, 2π-periodic: the section's **eccentric anomaly**
    ///   (seam at `u_ref`), whose rate `√(a²·sin²u + b²·cos²u)` runs
    ///   between the two semi-axes. It is the azimuth of the wall pulled
    ///   back to the circular cylinder of radius `a`, and not the angle
    ///   seen from the axis, nor of the normal. `v` in meters along
    ///   `axis`; domain ℝ². `u = const` is a ruling.
    /// - Chart normal: along `u_ref·(b·cos u) + v_ref·(a·sin u)`,
    ///   outward, since `∂u × ∂v` is that. It does not pass through the
    ///   axis off the section's four vertices.
    /// - No chart singularities.
    /// - Convention `a > 0`, `b > 0` ([`SectionAxes`]), in the frame's
    ///   order and not by size, and not decided apart:
    ///   [`Surface::over_ellipse`] chooses between this and
    ///   [`Surface::Cylinder`].
    /// - It is a circular cylinder stretched along `v_ref` by `b/a`. That
    ///   keeps incidence, sides, rulings and plane sections, and no
    ///   distance, curvature or area. It is no surface of revolution, its
    ///   offset is no elliptic cylinder, and its arc length has no closed
    ///   form.
    EllipticCylinder {
        /// The placement: the `v = 0` point on the axis, the axis the
        /// rulings run along and a principal direction of the section,
        /// held as the rigid frame it is.
        frame: Frame<T>,
        /// The section's semi-axes, along `u_ref` and `v_ref`, in meters.
        section: SectionAxes<T>,
    },

    /// The (double) cone about `axis` through the circle of radius `r`
    /// about `held`, a point of its axis, of **slope** `slope` = tan α,
    /// `α` ∈ (0, π/2) the half-angle between axis and generators:
    /// `S(u, v) = held + axis·(v·cos α) + radial(u)·(r + v·sin α)`.
    ///
    /// - `u` in radians, 2π-periodic (azimuth; seam at `u_ref`).
    /// - `v` in meters **along the slant** (arc length of the
    ///   generator lines; `|∂S/∂v| = 1`), from the held circle: the
    ///   (u, v) convention chosen so both parameters are honest
    ///   lengths/angles. The apex is at `v = −r/sin α`
    ///   ([`Cone::apex_v`]), which is `v = 0` for a cone held at its
    ///   apex, where `r` is zero. Past it lies the nappe opening along
    ///   `+axis`; short of it the chart evaluates the mirror nappe (the
    ///   complete locus — kernel faces will bound a single nappe by their
    ///   vertices, as everywhere).
    /// - **The apex, honestly**: there the parameterization is
    ///   singular (`∂S/∂u = 0`, every azimuth maps to the apex) AND the
    ///   surface itself is singular — the cone has no tangent plane at
    ///   its apex; this is a true geometric singularity, unlike the
    ///   sphere's pole, which is purely a chart artifact. The derived
    ///   normal where the radius is zero exactly is therefore poison
    ///   (0-vector normalized), which is the correct answer, not a
    ///   limitation: any definite vector would fabricate a tangent plane
    ///   that does not exist. (NaN-poison holds exactly there; at any
    ///   other radius, however small, the normal is the nappe's — see
    ///   this module's singularity bullet.)
    ///   Away from the apex the chart normal is
    ///   `radial(u)·cos α − axis·sin α` on the nappe along `+axis`
    ///   (tilted outward, perpendicular to the generator) and its negation
    ///   on the mirror.
    /// - `slope` is positive and short of a plane's by its type
    ///   ([`ConeSlope`]): 0 degenerates to a line, and past
    ///   [`cone_slope::FLAT`] no half-angle states it. `sin α`
    ///   and `cos α` are read from it with no transcendental
    ///   ([`ConeSlope::sin_cos`]).
    Cone(Cone<T>),

    /// The sphere
    /// `S(u, v) = center + (radial(u)·cos v + axis·sin v)·radius`.
    ///
    /// - `u` in radians, 2π-periodic: **longitude** (azimuth; seam at
    ///   `u_ref`). `v` in radians: **latitude**, canonical domain
    ///   `[−π/2, π/2]`, `v = 0` the equator through
    ///   `center + u_ref·radius` — chosen (over colatitude) so the
    ///   azimuth/`u_ref`/seam pattern is identical across cylinder,
    ///   cone, sphere, and torus.
    /// - **Poles, honestly**: at `v = ±π/2` (the points
    ///   `center ± axis·radius`) the SURFACE is perfectly regular —
    ///   the chart is not: `∂S/∂u = tangential·(r·cos v) → 0`, all
    ///   longitudes map to one point, and the derived normal is poison
    ///   there (in exact arithmetic; at `f64`, `cos(fl(π/2)) ≈ 6e-17`
    ///   is not exactly zero, so evaluation near the pole returns
    ///   finite values with catastrophically ill-conditioned `u`
    ///   derivatives — same defect, different clothes). Downstream pole
    ///   machinery (revolve's pole vertices, tessellation fans) owns
    ///   the case analysis; the evaluator stays branch-free.
    /// - Chart normal: `radial(u)·cos v + axis·sin v` — radially
    ///   outward — since `∂u × ∂v = (that unit vector)·(r²·cos v)` and
    ///   `cos v ≥ 0` on the canonical domain.
    Sphere {
        /// The placement: the centre, the polar axis and the seam,
        /// held as the rigid frame it is.
        frame: Frame<T>,
        /// The radius in meters, decided positive where the surface was
        /// minted.
        radius: Radius<T>,
    },

    /// The spheroid, a sphere stretched along its axis:
    /// `S(u, v) = center + radial(u)·(a·cos v) + axis·(c·sin v)` with
    /// `a` its equatorial radius and `c` its polar one.
    ///
    /// - The chart is the sphere's of radius `a`, stretched by `c/a`
    ///   along `axis`: `u` in radians, 2π-periodic, the azimuth (seam at
    ///   `u_ref`); `v` in radians, canonical domain `[−π/2, π/2]`, the
    ///   **parametric** latitude, whose meridian speed
    ///   `√(a²·sin²v + c²·cos²v)` runs between `a` and `c`. It is not the
    ///   angle of the point seen from the centre, nor of the normal.
    /// - The poles are `center ± axis·c`, at `v = ±π/2`: chart
    ///   singularities of a regular surface, as a sphere's.
    /// - Convention `a > 0`, `c > 0`, held as [`SpheroidRadii`], decided
    ///   on the run's band where the spheroid comes to exist
    ///   ([`SpheroidRadii::of`]). `a = c` is allowed, and the surface is
    ///   then a sphere's in this form, with that sphere's chart and
    ///   normal.
    /// - Chart normal: along `radial(u)·(c·cos v) + axis·(a·sin v)`,
    ///   outward, since `∂u × ∂v = (that)·(a·cos v)`.
    /// - A stretch keeps incidence, sides and the poles, and no distance,
    ///   curvature or area: a sphere's formula for one of those is not a
    ///   spheroid's.
    Spheroid {
        /// The placement: the centre, the polar axis and the seam,
        /// held as the rigid frame it is.
        frame: Frame<T>,
        /// The radii, decided positive where the surface was minted
        /// ([`SpheroidRadii`]): `a` off the axis and `c` along it, in
        /// meters.
        radii: SpheroidRadii<T>,
    },

    /// The torus
    /// `S(u, v) = center + radial(u)·(R + r·cos v) + axis·(r·sin v)`
    /// with `R` = `major_radius`, `r` = `minor_radius`.
    ///
    /// - `u` in radians, 2π-periodic: the **major** azimuth around
    ///   `axis` (seam at `u_ref`). `v` in radians, 2π-periodic: the
    ///   **minor** angle around the tube; `v = 0` on the outer equator
    ///   (radially farthest from the axis), `v = π/2` on the top circle
    ///   (toward `+axis`).
    /// - Convention `R > r > 0` (a ring torus — no self-intersection),
    ///   held as a [`RingTorus`], decided on the run's band where the
    ///   torus comes to exist ([`RingTorus::of`]); a spindle or horn
    ///   sheet is its own kind, [`Surface::Spindle`].
    /// - Chart normal: `radial(u)·cos v + axis·sin v` — out of the tube
    ///   — since `∂u × ∂v = (that)·(r·(R + r·cos v))` and
    ///   `R + r·cos v > 0` for a ring torus. No chart singularities on
    ///   a ring torus.
    Torus {
        /// The placement: the centre, the axis and the seam,
        /// held as the rigid frame it is.
        frame: Frame<T>,
        /// The radii, decided a ring where the torus was minted
        /// ([`RingTorus`]): `R` the center-to-tube-center distance and
        /// `r` the tube radius, in meters.
        ring: RingTorus<T>,
    },

    /// One **sheet** of a spindle or horn torus: the revolved circle
    /// `S(u, v) = center + radial(u)·(R + r·cos v) + axis·(r·sin v)`
    /// restricted to the points where `ρ = R + r·cos v ≥ 0`, with `R` =
    /// `major_radius` **signed** and `r` = `minor_radius`.
    ///
    /// - `u` in radians, 2π-periodic (the azimuth; seam at `u_ref`), as
    ///   on the [`Surface::Torus`]. `v` in radians, **closed** on
    ///   `[−v*, v*]` with `cos v* = −R/r`: the sheet's two ends are its
    ///   **apexes** `center ± axis·(r·sin v*)` on the axis, where
    ///   `∂S/∂u = 0` and the surface itself is singular (a conical
    ///   point of half-angle `atan(√(r² − R²)/|R|)`, like a cone's
    ///   apex). The horn (`R = r`) closes at one cusp, `v* = π`.
    /// - `R < 0` is the **lemon** (the minor arc of the meridian circle,
    ///   between the apexes: a football's wall); `0 < R < r` the
    ///   **apple** (the major arc); `R = r` the horn. `R = 0` is the
    ///   sphere, its own kind, and `R > r` the ring, [`Surface::Torus`].
    /// - Convention `r > 0`, `R ≠ 0`, `−r < R ≤ r`, held as a
    ///   [`SpindleSheet`], decided on the run's band where the sheet
    ///   comes to exist ([`SpindleSheet::of`]).
    /// - The formula, its jet and its implicit residual are the
    ///   torus's: with `R` signed, the residual
    ///   `((ρ − R)² + h² − r²)/2r` vanishes on exactly this sheet, so
    ///   chart, residual and normal agree at every point of it.
    /// - Chart normal: `radial(u)·cos v + axis·sin v` — out of the
    ///   tube — since `∂u × ∂v = (that)·(r·ρ)` and `ρ ≥ 0` on the
    ///   sheet.
    Spindle {
        /// The placement: the centre, the axis and the seam,
        /// held as the rigid frame it is.
        frame: Frame<T>,
        /// The datums, decided a sheet's where the sheet was minted
        /// ([`SpindleSheet`]): `R` the signed distance of the meridian
        /// circle's centre from the axis, in the sketch half-plane at
        /// `u`, negative on the lemon, and `r` the meridian circle's
        /// radius, in meters.
        sheet: SpindleSheet<T>,
    },

    /// The NURBS fallback (D3: representable from day one; evaluators
    /// implemented at M5 PR 3). The payload is a validated
    /// [`NurbsSurface`] behind an [`Arc`] (immutable, cheap to clone —
    /// see the enum docs on the `Copy` loss).
    Nurbs(Arc<NurbsSurface<T>>),

    /// An **approximating** surface: a fitted NURBS standing in for a
    /// surface the kernel cannot represent exactly, carrying the
    /// intensional description of what it approximates
    /// ([`ApproxSurface`]).
    ///
    /// The fit **is** the geometry: every evaluator, box and mesh arm
    /// delegates to it. The certificate bounding its distance from the
    /// description is a fact a body holds about a face, on the face's
    /// surface slot, and is read there by its support (O5).
    ///
    /// **Its own kind, not `Nurbs`** ([`SurfaceKind::Approx`]), and its
    /// fit as geometry: evaluation, boxes, pcurves and sections read the
    /// fit, re-derivation at rest reads the description, and the other
    /// kind-indexed questions (dihedral classification, tangent bounds,
    /// census) treat it as its own kind.
    Approx(Arc<ApproxSurface<T>>),
}

/// A surface reads as its kind and the data that state it. A cone's are
/// its own ([`Cone`]).
impl<T: Real> core::fmt::Debug for Surface<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let mut placed = |kind: &str, frame: &Frame<T>, size: (&str, &dyn core::fmt::Debug)| {
            let mut out = f.debug_struct(kind);
            out.field("frame", frame).field(size.0, size.1).finish()
        };
        match self {
            Self::Plane { frame } => f.debug_struct("Plane").field("frame", frame).finish(),
            Self::Cylinder { frame, radius } => placed("Cylinder", frame, ("radius", radius)),
            Self::EllipticCylinder { frame, section } => {
                placed("EllipticCylinder", frame, ("section", section))
            }
            Self::Cone(cone) => cone.fmt(f),
            Self::Sphere { frame, radius } => placed("Sphere", frame, ("radius", radius)),
            Self::Spheroid { frame, radii } => placed("Spheroid", frame, ("radii", radii)),
            Self::Torus { frame, ring } => placed("Torus", frame, ("ring", ring)),
            Self::Spindle { frame, sheet } => placed("Spindle", frame, ("sheet", sheet)),
            Self::Nurbs(net) => f.debug_tuple("Nurbs").field(net).finish(),
            Self::Approx(approx) => f.debug_tuple("Approx").field(approx).finish(),
        }
    }
}

/// Which [`Surface`] variant a surface is: the workspace's one
/// fieldless mirror of the surface enum ([`Surface::kind`]).
///
/// Hand-written rather than derived so each variant's doc speaks of the
/// tag, not of a payload it does not have. A variant added to
/// [`Surface`] reds [`Surface::kind`]'s wildcard-free match until it
/// has a kind here; [`Self::ALL`] is derived from this enum, so there
/// is no roster to forget.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, strum::VariantArray)]
pub enum SurfaceKind {
    /// A [`Surface::Plane`].
    Plane,
    /// A [`Surface::Cylinder`].
    Cylinder,
    /// A [`Surface::EllipticCylinder`].
    EllipticCylinder,
    /// A [`Surface::Cone`].
    Cone,
    /// A [`Surface::Sphere`].
    Sphere,
    /// A [`Surface::Spheroid`].
    Spheroid,
    /// A [`Surface::Torus`].
    Torus,
    /// A [`Surface::Spindle`].
    Spindle,
    /// A [`Surface::Nurbs`].
    Nurbs,
    /// A [`Surface::Approx`]: its own kind, not [`Self::Nurbs`]. A
    /// kind-indexed table says what it does with one; the intersection
    /// table routes it as its fit's kind.
    Approx,
}

impl<T: Real> Surface<T> {
    /// **Whether `other` shares this surface's content, each value read
    /// by `same`**: one kind, and every value that states an analytic
    /// surface one by `same`; a spline or approximating surface is the
    /// same allocation (`Arc::ptr_eq`). A payload is answered by its
    /// address here, and by value by [`Self::same_values`], the test of
    /// whether two surfaces are the same surface.
    /// [`crate::Curve3::same_content_by`] reads a curve's payload by value
    /// instead.
    #[must_use]
    pub fn shares_content_by(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        let point = |p: Point3<T>, q: Point3<T>| same(p.x, q.x) && same(p.y, q.y) && same(p.z, q.z);
        let vec = |v: Vec3<T>, w: Vec3<T>| same(v.x, w.x) && same(v.y, w.y) && same(v.z, w.z);
        let frame = |f: &Frame<T>, g: &Frame<T>| {
            point(f.origin(), g.origin()) && vec(f.axis(), g.axis()) && vec(f.u_ref(), g.u_ref())
        };
        match (self, other) {
            (Self::Plane { frame: f }, Self::Plane { frame: g }) => frame(f, g),
            (
                Self::Cylinder { frame: f, radius },
                Self::Cylinder {
                    frame: g,
                    radius: r,
                },
            ) => frame(f, g) && same(radius.get(), r.get()),
            (
                Self::EllipticCylinder {
                    frame: f,
                    section: a,
                },
                Self::EllipticCylinder {
                    frame: g,
                    section: b,
                },
            ) => frame(f, g) && same(a.semi_u(), b.semi_u()) && same(a.semi_v(), b.semi_v()),
            (Self::Cone(a), Self::Cone(b)) => {
                frame(&a.held_frame(), &b.held_frame())
                    && same(a.radius(), b.radius())
                    && same(a.slope().get(), b.slope().get())
            }
            (
                Self::Sphere { frame: f, radius },
                Self::Sphere {
                    frame: g,
                    radius: r,
                },
            ) => frame(f, g) && same(radius.get(), r.get()),
            (Self::Spheroid { frame: f, radii: a }, Self::Spheroid { frame: g, radii: b }) => {
                frame(f, g)
                    && same(a.equatorial_radius(), b.equatorial_radius())
                    && same(a.polar_radius(), b.polar_radius())
            }
            (Self::Torus { frame: f, ring: a }, Self::Torus { frame: g, ring: b }) => {
                frame(f, g)
                    && same(a.major_radius(), b.major_radius())
                    && same(a.minor_radius(), b.minor_radius())
            }
            (Self::Spindle { frame: f, sheet: a }, Self::Spindle { frame: g, sheet: b }) => {
                frame(f, g)
                    && same(a.major_radius(), b.major_radius())
                    && same(a.minor_radius(), b.minor_radius())
            }
            (Self::Nurbs(x), Self::Nurbs(y)) => Arc::ptr_eq(x, y),
            (Self::Approx(x), Self::Approx(y)) => Arc::ptr_eq(x, y),
            (
                Self::Plane { .. }
                | Self::Cylinder { .. }
                | Self::EllipticCylinder { .. }
                | Self::Cone(_)
                | Self::Sphere { .. }
                | Self::Spheroid { .. }
                | Self::Torus { .. }
                | Self::Spindle { .. }
                | Self::Nurbs(_)
                | Self::Approx(_),
                _,
            ) => false,
        }
    }

    /// **[`Self::shares_content_by`] with the second axis that a frame
    /// stores beside** ([`Frame::same_numbers_by`]): every number an analytic
    /// surface is read from, for a compare that is to tell two apart wherever
    /// a reading of them could differ. A net is the same allocation, as
    /// there.
    #[must_use]
    pub fn same_numbers_by(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        self.shares_content_by(other, &same)
            && match (self.frame(), other.frame()) {
                (Some(f), Some(g)) => f.same_numbers_by(&g, same),
                (None, None) => true,
                (Some(_), None) | (None, Some(_)) => false,
            }
    }

    /// **Whether `other` is the same surface**: one kind, and every number
    /// that states it one by `same`, whoever holds the numbers: a spline's
    /// knots, net and weights, an approximating surface's description, fit
    /// and window.
    ///
    /// The numbers are compared and not the point sets. With
    /// [`Real::same_value`], one plane under two frames is two surfaces,
    /// and so is one whose origin holds `−0.0` where the other's holds
    /// `0.0`.
    #[must_use]
    pub fn same_values(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        self.same_values_dyn(other, &same)
    }

    /// [`Self::same_values`] behind one type of `same`: a blend's band
    /// compares its supports by it, so a generic one would never end.
    fn same_values_dyn(&self, other: &Self, same: &dyn Fn(T, T) -> bool) -> bool {
        match (self, other) {
            (Self::Nurbs(x), Self::Nurbs(y)) => x.same_values(y, same),
            (Self::Approx(x), Self::Approx(y)) => x.same_values(y, same),
            _ => self.shares_content_by(other, same),
        }
    }

    /// The blend whose band this surface approximates, or `None` for
    /// every other surface.
    #[must_use]
    pub fn blend(&self) -> Option<&Arc<BlendDescription<T>>> {
        match self.approx()?.description() {
            SurfaceDescription::Blend(blend) => Some(blend),
            SurfaceDescription::Offset { .. } | SurfaceDescription::Screw(_) => None,
        }
    }

    /// The curve and the screw that this surface is a fit of, or `None`
    /// for every other surface ([`ApproxSurface::screw`]).
    #[must_use]
    pub fn screw(&self) -> Option<&SweptByScrew<T>> {
        self.approx().and_then(|a| a.screw())
    }

    /// The approximating surface this is, or `None` for every other
    /// kind.
    #[must_use]
    pub fn approx(&self) -> Option<&Arc<ApproxSurface<T>>> {
        match self {
            Self::Approx(a) => Some(a),
            Self::Plane { .. }
            | Self::Cylinder { .. }
            | Self::EllipticCylinder { .. }
            | Self::Cone(_)
            | Self::Sphere { .. }
            | Self::Spheroid { .. }
            | Self::Torus { .. }
            | Self::Spindle { .. }
            | Self::Nurbs(_) => None,
        }
    }

    /// Which variant this surface is.
    ///
    /// **No wildcard arm**: a new [`Surface`] variant is a compile error
    /// here until [`SurfaceKind`] names it.
    #[must_use]
    pub fn kind(&self) -> SurfaceKind {
        match self {
            Self::Plane { .. } => SurfaceKind::Plane,
            Self::Cylinder { .. } => SurfaceKind::Cylinder,
            Self::EllipticCylinder { .. } => SurfaceKind::EllipticCylinder,
            Self::Cone(_) => SurfaceKind::Cone,
            Self::Sphere { .. } => SurfaceKind::Sphere,
            Self::Spheroid { .. } => SurfaceKind::Spheroid,
            Self::Torus { .. } => SurfaceKind::Torus,
            Self::Spindle { .. } => SurfaceKind::Spindle,
            Self::Nurbs(_) => SurfaceKind::Nurbs,
            Self::Approx(_) => SurfaceKind::Approx,
        }
    }

    /// The cone, on a cone.
    #[must_use]
    pub fn cone(&self) -> Option<&Cone<T>> {
        match self {
            Self::Cone(cone) => Some(cone),
            _ => None,
        }
    }

    /// **A surface of revolution's axis, as a line**: from a cylinder's
    /// axis point, a cone's held point, or a sphere's, a spheroid's, a torus's
    /// or a spindle's centre, along its stored axis as stored ([`Frame::axis_line`] of
    /// [`Self::frame`]), its direction the frame's unit axis. `None` for a
    /// plane, whose frame axis is a normal and not an axis line, for an
    /// elliptic cylinder, which turns about no line, and for a net. The one door to a surface of revolution's axis.
    #[must_use]
    pub fn axis_line(&self) -> Option<Line<T>> {
        match self {
            Self::Cylinder { frame, .. }
            | Self::Sphere { frame, .. }
            | Self::Spheroid { frame, .. }
            | Self::Torus { frame, .. }
            | Self::Spindle { frame, .. } => Some(frame.axis_line()),
            Self::Cone(cone) => Some(cone.axis_line()),
            Self::Plane { .. }
            | Self::EllipticCylinder { .. }
            | Self::Nurbs(_)
            | Self::Approx(_) => None,
        }
    }

    /// **The placement of an analytic surface**: a plane's origin,
    /// normal and `u` axis, a cylinder's axis point, a cone's held point
    /// (which is not its apex: [`Cone::apex`]), a
    /// sphere's, a spheroid's or a torus's centre, each with its axis and seam `u_ref`
    /// (each variant's docs say what they place). `None` for a net.
    #[must_use]
    pub fn frame(&self) -> Option<Frame<T>> {
        match self {
            Self::Plane { frame }
            | Self::Cylinder { frame, .. }
            | Self::EllipticCylinder { frame, .. }
            | Self::Sphere { frame, .. }
            | Self::Spheroid { frame, .. }
            | Self::Torus { frame, .. }
            | Self::Spindle { frame, .. } => Some(*frame),
            Self::Cone(cone) => Some(cone.held_frame()),
            Self::Nurbs(_) | Self::Approx(_) => None,
        }
    }

    /// [`Self::frame`], to place it again: the analytic surface's frame,
    /// or `None` for a net.
    pub fn frame_mut(&mut self) -> Option<&mut Frame<T>> {
        match self {
            Self::Plane { frame }
            | Self::Cylinder { frame, .. }
            | Self::EllipticCylinder { frame, .. }
            | Self::Sphere { frame, .. }
            | Self::Spheroid { frame, .. }
            | Self::Torus { frame, .. }
            | Self::Spindle { frame, .. } => Some(frame),
            Self::Cone(cone) => Some(cone.held_frame_mut()),
            Self::Nurbs(_) | Self::Approx(_) => None,
        }
    }
}

impl SurfaceKind {
    /// Every kind, in declaration order.
    pub const ALL: [Self; <Self as strum::VariantArray>::VARIANTS.len()] =
        match <Self as strum::VariantArray>::VARIANTS.first_chunk() {
            Some(all) => *all,
            None => unreachable!(),
        };

    /// **Whether a surface of this kind has one tangent plane along each
    /// line it holds**: a plane, and a cylinder, round or elliptic, or a
    /// cone along its rulings. A spline's can turn about the line, and the
    /// rest hold no line.
    #[must_use]
    pub const fn developable(self) -> bool {
        match self {
            Self::Plane | Self::Cylinder | Self::EllipticCylinder | Self::Cone => true,
            Self::Sphere
            | Self::Spheroid
            | Self::Torus
            | Self::Spindle
            | Self::Nurbs
            | Self::Approx => false,
        }
    }

    /// The kind's name: one lower-case word, the spelling refusals and
    /// tables print.
    ///
    /// **Also a persisted key.** `tools/tess-meter` writes it into its
    /// CSV's `chart` column and `tools/tess-lint` joins committed
    /// baselines on that column, so rewording a name re-keys every
    /// baseline row that carries it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Plane => "plane",
            Self::Cylinder => "cylinder",
            Self::EllipticCylinder => "elliptic cylinder",
            Self::Cone => "cone",
            Self::Sphere => "sphere",
            Self::Spheroid => "spheroid",
            Self::Torus => "torus",
            Self::Spindle => "spindle",
            Self::Nurbs => "nurbs",
            Self::Approx => "approx",
        }
    }

    /// The kind as the noun a person reads in a refusal ("a spline
    /// (NURBS) face"). It is not [`Self::name`]: that one is a stable
    /// key other tools join on, so it cannot be reworded for a reader,
    /// and the two spline kinds read differently here.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Nurbs => "spline (NURBS)",
            Self::Approx => "approximated spline",
            Self::Plane
            | Self::Cylinder
            | Self::EllipticCylinder
            | Self::Cone
            | Self::Sphere
            | Self::Spheroid
            | Self::Torus
            | Self::Spindle => self.name(),
        }
    }

    /// The kind as an adjective for a face or its surface, for prose
    /// ("a cylindrical face").
    #[must_use]
    pub const fn adjective(self) -> &'static str {
        match self {
            Self::Plane => "flat",
            Self::Cylinder => "cylindrical",
            Self::EllipticCylinder => "elliptic cylindrical",
            Self::Cone => "conical",
            Self::Sphere => "spherical",
            Self::Spheroid => "spheroidal",
            Self::Torus => "toroidal",
            Self::Spindle => "spindle",
            Self::Nurbs => "spline",
            Self::Approx => "fitted",
        }
    }
}

/// **A circular spine decided regular for its tube**: the blend's
/// spine-regularity margin `r − r²·(1/s)`, for a spine circle of radius
/// `s` swept by a tube of radius `r`, decided `Positive` on a band by
/// [`SpineRegular::regular_as`], its one mint, and then the ring half
/// `s − r` decided `Positive` on that band under the ring convention's
/// row ([`crate::rows::RingConvention::Ring`]), as [`RingTorus`]'s own mint decides
/// it. P3's margin `(s − r)·r/s` and `s − r` share a zero but not a
/// value: at `f64` the margin can clear the band where the rounded
/// difference does not, so the token carries the ring's own decision.
/// The tube needs none: the margin is under `r`, so a margin past the
/// band puts `r` past it too. [`RingTorus::of_regular_spine`] takes the
/// token as its ring without a further decision.
///
/// **What a holder may assume**: the token was decided regular for
/// exactly the radii it carries, on the band its mint was handed. It is
/// neither `Clone` nor `Copy`, so it mints one ring.
///
/// A token is minted only by the decision:
///
/// ```compile_fail,E0451
/// let s = geom_core::Size::new(2.0_f64).unwrap();
/// let _ = geom::SpineRegular { spine: s, tube: s };
/// ```
///
/// and spends once:
///
/// ```compile_fail,E0599
/// fn twice(t: geom::SpineRegular<f64>) {
///     let _ = t.clone();
/// }
/// ```
#[derive(Debug)]
pub struct SpineRegular<T> {
    spine: geom_core::Size<T>,
    tube: geom_core::Size<T>,
}

/// **A spine the decision did not mint a token for**.
#[derive(Clone, Debug, PartialEq)]
pub enum SpineMiss<T> {
    /// The margin `r − r²·(1/s)`, meters, read anything but `Positive`:
    /// decided non-positive, or left undecided.
    Folds {
        /// The margin.
        margin: T,
        /// Its verdict.
        verdict: Result<geom_core::Sign, geom_core::Indeterminate>,
    },
    /// The margin read `Positive` and the spine is no size: past the
    /// float range, where `1/s` vanishes and the margin is the tube's.
    Spine(geom_core::SizeRefusal),
    /// The margin read `Positive` and the ring half `s − r`, decided on
    /// the same band under the ring convention's row, did not: the two
    /// share a zero, and the margin's rounding cleared the band where the
    /// difference's did not.
    Ring {
        /// `s − r`, meters.
        margin: T,
        /// Its verdict.
        verdict: Result<geom_core::Sign, geom_core::Indeterminate>,
    },
}

impl<T: Copy> SpineRegular<T> {
    /// The spine's radius the token was decided regular for.
    #[must_use]
    pub fn spine(&self) -> geom_core::Size<T> {
        self.spine
    }

    /// The tube's radius the token was decided regular for.
    #[must_use]
    pub fn tube(&self) -> geom_core::Size<T> {
        self.tube
    }
}

impl<T: geom_core::Decide> SpineRegular<T> {
    /// **The spine-regularity margin** `r − r²·(1/s)`, meters at lever
    /// arm `r`: positive exactly where the tube does not swallow the
    /// spine.
    fn margin(spine: T, tube: T) -> T {
        tube - tube.powi(2) * (T::one() / spine)
    }

    /// **The one mint**: the margin decided on `band` under the
    /// caller's row `site`, then the ring half `s − r` under the ring
    /// convention's row on the same band, and the token where both read
    /// `Positive`, for a spine that is a size. A caller may assume a
    /// token it holds was decided regular for exactly `(spine, tube)` on
    /// `band`, and holds those radii and no others.
    ///
    /// # Errors
    ///
    /// [`SpineMiss::Folds`] with the margin and its verdict on any other
    /// sign, or where it is undecided; [`SpineMiss::Ring`] where it reads
    /// `Positive` and the ring half does not; [`SpineMiss::Spine`] where
    /// both read `Positive` on a spine the mint refuses.
    pub fn regular_as<N: Names>(
        site: N,
        spine: T,
        tube: geom_core::Size<T>,
        band: Band,
    ) -> Result<Self, SpineMiss<T>> {
        let margin = Self::margin(spine, tube.get());
        match geom_core::k_stats::decide(site, geom_core::Margin::of(margin), band) {
            Ok(geom_core::Sign::Positive) => {}
            verdict => {
                return Err(SpineMiss::Folds {
                    margin,
                    verdict: verdict.map_err(N::erase),
                });
            }
        }
        let ring = spine - tube.get();
        match geom_core::k_stats::decide_reported(
            crate::rows::RingConvention::Ring,
            geom_core::Margin::of(ring),
            band,
        ) {
            Ok(geom_core::Decided {
                sign: geom_core::Sign::Positive,
                ..
            }) => {}
            verdict => {
                return Err(SpineMiss::Ring {
                    margin: ring,
                    verdict: verdict.map(|d| d.sign).map_err(Escalation::erased),
                });
            }
        }
        Ok(Self {
            spine: geom_core::Size::new(spine).map_err(SpineMiss::Spine)?,
            tube,
        })
    }
}

impl<T: Real> Surface<T> {
    /// **The least and the greatest radius of a cylinder's section**, in
    /// meters: a round one's radius twice, an elliptic one's two semi-axes.
    /// `None` for every other kind.
    #[must_use]
    pub fn section_radii(&self) -> Option<(T, T)> {
        match self {
            Surface::Cylinder { radius, .. } => Some((radius.get(), radius.get())),
            Surface::EllipticCylinder { section, .. } => {
                Some((section.least(), section.greatest()))
            }
            Surface::Plane { .. }
            | Surface::Cone(_)
            | Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }

    /// **The radii of the circle a torus or a spindle sheet revolves**,
    /// `(R, r)` in meters, the numbers the two kinds' shared formulas
    /// read: a torus's ring's, and a sheet's datums with `R` signed.
    /// Poison for every other kind, which revolves no circle, so a reader
    /// that asks of one reads no number.
    #[must_use]
    pub fn revolved_radii(&self) -> (T, T) {
        match self {
            Surface::Torus { ring, .. } => (ring.major_radius(), ring.minor_radius()),
            Surface::Spindle { sheet, .. } => sheet.radii(),
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_)
            | Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => {
                let poison = T::from_f64(f64::NAN);
                (poison, poison)
            }
        }
    }
}

/// The point at `(u, v)` of the circle of radius `minor_radius` revolved
/// at `major_radius` about `carrier_frame`'s axis: a torus's, and a
/// spindle sheet's with `R` signed.
fn revolved_point<T: Real>(
    carrier_frame: Frame<T>,
    major_radius: T,
    minor_radius: T,
    u: T,
    v: T,
) -> Point3<T> {
    let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
    let (s_v, c_v) = v.sin_cos();
    let radial = azimuth::frame(&carrier_frame, u).radial.0;
    center + radial * (major_radius + minor_radius * c_v) + axis * (minor_radius * s_v)
}

/// [`revolved_point`]'s second-order jet.
fn revolved_jet<T: Real>(
    carrier_frame: Frame<T>,
    major_radius: T,
    minor_radius: T,
    u: T,
    v: T,
) -> SurfaceJet<T> {
    let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
    let (s_v, c_v) = v.sin_cos();
    let f = azimuth::frame(&carrier_frame, u);
    let radial = f.radial.0;
    let tangential = f.tangential.0;
    SurfaceJet {
        point: center + radial * (major_radius + minor_radius * c_v) + axis * (minor_radius * s_v),
        du: tangential * (major_radius + minor_radius * c_v),
        dv: (radial * (-s_v) + axis * c_v) * minor_radius,
        duu: radial * (-(major_radius + minor_radius * c_v)),
        duv: tangential * (-(minor_radius * s_v)),
        dvv: (radial * c_v + axis * s_v) * (-minor_radius),
    }
}

/// **The meridian's side, its one home**: `σ = sgn R` as an exact `±1`,
/// the side of the axis a revolved circle's centre sits on, measured in
/// the meridian half-plane of the surface's points. `+1` on a ring torus
/// and an apple sheet, `−1` on a lemon sheet, where the centre lies
/// across the axis. Formulas shared by the torus and the sheet read a
/// meridian's out-direction, or its centre's direction, through it.
///
/// It transfers a sign that is DECIDED at rest, and is not a two-way
/// choice standing in for one (`work/lathe/copysign-stands-in-for-a-nappe-and-a-max-fold-and-hulls.md`):
/// a ring torus carries `R > r > 0` ([`RingTorus`]), and
/// [`SpindleSheet`] holds a sheet's `R` decided clear of zero
/// (`SpindleEnd::Sphere`, `R = 0` is the sphere). So no datum at rest
/// gives it a zero, and at `Interval` an enclosure of `R` that holds
/// no zero gives the point `±1`, never the hull.
pub fn meridian_side<T: Real>(major_radius: T) -> T {
    // copysign-mint: asked — meridian_side, a revolved circle's sgn R, decided clear of zero at
    // rest
    major_radius.unit_sign()
}

/// A spindle sheet's apexes, as [`sheet_apex`] places them: their
/// height `√(r² − R²)` above and below the centre along the axis, and
/// the tube angle `v*` they lie at (`cos v* = −R/r`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetApex<T> {
    /// The apexes' distance from the centre along the axis.
    pub height: T,
    /// The tube angle `v* ∈ (0, π]` of the upper apex; the lower is at
    /// `−v*`.
    pub v: T,
}

/// **A spindle sheet's apex, its one home.** The height reads the
/// radicand as `(r − R)(r + R)`, clamped at zero, so a horn
/// [`SpindleSheet`] holds a hair past `R = r` (inside the band's
/// zero) closes at its one cusp, height zero and `v* = π`, rather than
/// at a root of a negative number. Total on every datum a sheet
/// accepts; past it the clamp still answers a cusp, which the range
/// check has refused.
pub fn sheet_apex<T: Real>(major_radius: T, minor_radius: T) -> SheetApex<T> {
    let radicand = ((minor_radius - major_radius) * (minor_radius + major_radius)).max(T::zero());
    let height = radicand.sqrt();
    SheetApex {
        // atan2: upper-half — y is never negative, so the read lies clear of the cut
        height,
        v: height.atan2(-major_radius),
    }
}

/// **A point's distance from a spindle sheet, its one home**: the point
/// at height `h` along the axis and distance `rho ≥ 0` from it, the sheet
/// `(R, r)` the arc of its meridian circle on `ρ ≥ 0`. Where the circle's
/// point nearest the point lies on that arc, the distance is the circle's,
/// `|√((ρ − R)² + h²) − r|`; where it lies across the axis (its `ρ`,
/// `R + r·(ρ − R)/d`, not positive), on the spindle's other sheet, the
/// sheet's nearest point is the apex ([`sheet_apex`]) on the point's side,
/// and the distance is to it. The two agree where they meet, at the apex,
/// so the distance is unsigned: a signed one would change sign there.
///
/// It is a point's distance, not a bound over a box; zero exactly on the
/// sheet.
pub fn sheet_distance<T: Real>(major_radius: T, minor_radius: T, rho: T, h: T) -> T {
    let d = ((rho - major_radius).powi(2) + h.powi(2)).sqrt();
    let across = major_radius * d + minor_radius * (rho - major_radius);
    let apex = sheet_apex(major_radius, minor_radius).height;
    let to_apex = (rho.powi(2) + (h.abs() - apex).powi(2)).sqrt();
    across.select_le_zero(to_apex, (d - minor_radius).abs())
}

/// An analytic chart's `(u, v)` angle periods ([`Surface::angle_periods`]):
/// `Some` on a channel that is an angle, `None` on one that is a length.
pub type AnglePeriods<T> = (Option<Period<T>>, Option<Period<T>>);

impl<T: Real> Surface<T> {
    /// Whether both of `walls` are planes: the one pair of kinds that meet
    /// in a single curve whose place the two surfaces alone fix.
    pub fn are_planes(walls: [&Self; 2]) -> bool {
        walls.iter().all(|s| matches!(s, Surface::Plane { .. }))
    }

    /// The **spline chart** a surface evaluates through, when it has
    /// one: the payload for [`Surface::Nurbs`], the fit for
    /// [`Surface::Approx`], `None` for the analytic kinds.
    ///
    /// The invariant this expresses is the `Approx` variant's own — the
    /// fit IS the geometry — so every consumer whose question is about
    /// the surface's `(u, v)` chart (evaluation, stretch bounds, the
    /// spline pcurve lanes, tessellation) asks here rather than
    /// matching `Nurbs` and dropping `Approx` on the floor. A consumer
    /// whose question is about what the surface *means* (the boolean
    /// operand gate, the offset mint, STEP export) must NOT: it reads
    /// the description, or refuses.
    pub fn spline_chart(&self) -> Option<&NurbsSurface<T>> {
        match self {
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_)
            | Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. } => None,
            Surface::Nurbs(n) => Some(n),
            Surface::Approx(a) => Some(a.fit()),
        }
    }

    /// **The analytic chart's angle channels, `(u, v)`, each with its
    /// period**: [`Period::angle`] where the chart's coordinate is an
    /// angle, none where it is a length (a plane's two, a cylinder's, an
    /// elliptic cylinder's or a cone's `v`). The question is whether `S` is periodic in the channel,
    /// `S(u, v + τ) = S(u, v)`, which a lifted copy and a seam's two images
    /// read; a sphere's or a spheroid's latitude is such an angle, though its
    /// chart's domain does not wrap in it (`topo`'s `Chart::v_domain_wraps`
    /// asks that other question). `None` on a spline chart, whose periods are
    /// its knot domains' and are decided closed at a band (`topo`'s
    /// `chart_u_period`, `chart_v_period`).
    ///
    /// The one home of which analytic channel is an angle (geom-brep's
    /// C4: "every whole-period question uses the channel's own period,
    /// which the chart owns"), matched exhaustively so a new kind decides
    /// here.
    #[must_use]
    pub fn angle_periods(&self) -> Option<AnglePeriods<T>> {
        let angle = || Some(Period::angle());
        match *self {
            Surface::Plane { .. } => Some((None, None)),
            Surface::Cylinder { .. } | Surface::EllipticCylinder { .. } | Surface::Cone(_) => {
                Some((angle(), None))
            }
            Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. } => Some((angle(), angle())),
            Surface::Nurbs(_) | Surface::Approx(_) => None,
        }
    }

    /// **Whether the chart closes over two poles**, as a sphere's and a
    /// spheroid's does: every meridian runs from one pole to the other,
    /// so the surface is closed and simply connected, and
    /// `S(u + π, π − v) = S(u, v)`, which gives every image on it a second
    /// name. Matched exhaustively so a new kind decides here.
    #[must_use]
    pub fn closes_over_poles(&self) -> bool {
        match self {
            Surface::Sphere { .. } | Surface::Spheroid { .. } => true,
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_)
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => false,
        }
    }
}

/// A stored datum of an analytic [`Surface`] — the FIELD, named apart
/// from the variant that carries it (a cylinder's and a sphere's
/// `radius` are both [`SurfaceDatum::Radius`]). A consumer naming a
/// datum names the surface kind beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// Every value, for `topo`'s samples (this crate's `test-support`
// feature, test builds only).
#[cfg_attr(feature = "test-support", derive(strum::EnumIter))]
pub enum SurfaceDatum {
    /// A plane's, cylinder's or elliptic cylinder's `origin`, and the point
    /// of its axis that a cone is held at.
    Origin,
    /// A plane's `normal`.
    Normal,
    /// The seam direction `u_ref` of any analytic kind.
    URef,
    /// The `axis` of any analytic kind but a plane.
    Axis,
    /// A cylinder's or sphere's `radius`, and a cone's where it is held.
    Radius,
    /// A cone's `slope`.
    Slope,
    /// A sphere's, spheroid's, torus's or spindle's `center`.
    Center,
    /// A torus's or spindle's `major_radius` (signed on a spindle).
    MajorRadius,
    /// A torus's or spindle's `minor_radius`.
    MinorRadius,
    /// A spheroid's `equatorial` radius.
    EquatorialRadius,
    /// A spheroid's `polar` radius.
    PolarRadius,
    /// An elliptic cylinder's section's semi-axis along `u_ref`.
    SemiU,
    /// Its semi-axis along `v_ref`.
    SemiV,
}

impl SurfaceDatum {
    /// The datum's field name, as the variant spells it.
    ///
    /// **Hand-kept against the variants' field names**, and nothing
    /// derives it: a renamed field leaves this string stale with
    /// nothing red. The exhaustive match only guarantees every datum
    /// HAS a name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Origin => "origin",
            Self::Normal => "normal",
            Self::URef => "u_ref",
            Self::Axis => "axis",
            Self::Radius => "radius",
            Self::Slope => "slope",
            Self::Center => "center",
            Self::MajorRadius => "major_radius",
            Self::MinorRadius => "minor_radius",
            Self::EquatorialRadius => "equatorial_radius",
            Self::PolarRadius => "polar_radius",
            Self::SemiU => "semi_u",
            Self::SemiV => "semi_v",
        }
    }
}

/// A surface's stored data, by what kind of datum it stores
/// ([`Surface::data`]).
#[derive(Debug)]
pub enum SurfaceData<'a, T: Real> {
    /// An analytic kind's fields.
    Analytic(AnalyticData<T, SurfaceDatum>),
    /// A spline net, unread.
    Nurbs(&'a Arc<NurbsSurface<T>>),
    /// A fitted surface, unread.
    Approx(&'a Arc<ApproxSurface<T>>),
}

/// Two surfaces read side by side ([`Surface::paired_with`]).
#[derive(Debug)]
pub enum SurfacePairing<'a, T: Real> {
    /// The kinds differ, so no datum of one answers a datum of the
    /// other.
    KindsDiffer,
    /// One analytic kind: each stored datum with its counterpart.
    Analytic(AnalyticPairs<T>),
    /// Two spline payloads, unread.
    Nurbs(&'a Arc<NurbsSurface<T>>, &'a Arc<NurbsSurface<T>>),
    /// Two fitted payloads, unread.
    Approx(&'a Arc<ApproxSurface<T>>, &'a Arc<ApproxSurface<T>>),
}

/// Two surfaces of one analytic kind, datum against datum
/// ([`SurfacePairing::Analytic`]).
#[derive(Clone, Copy, Debug)]
pub struct AnalyticPairs<T: Real>(AnalyticData<T, SurfaceDatum>, AnalyticData<T, SurfaceDatum>);

impl<T: Real> AnalyticPairs<T> {
    /// Each stored datum with its two values, in field order.
    pub fn pairs(self) -> impl Iterator<Item = (SurfaceDatum, DatumValue<T>, DatumValue<T>)> {
        self.0
            .into_iter()
            .zip(self.1)
            .map(|((datum, x), (_, y))| (datum, x, y))
    }
}

impl<T: Real> Surface<T> {
    /// **The surface's stored data** — the one walk of the analytic
    /// kinds' fields, which each reader that visits them field by
    /// field folds with its own question (a poison read, a hash key, a
    /// comparison through a comparator of its choosing), and the
    /// payload of a spline kind.
    ///
    /// **How many data a kind has, and what each means, follows from the
    /// kind alone**, so [`Surface::paired_with`] sets each datum beside its
    /// own counterpart: a cone gives the same five wherever it is held, its
    /// radius zero at the apex.
    ///
    /// The variants are destructured without `..`, a cone's fields where
    /// they are private (`Cone::data`), so a field a variant gains is a
    /// compile error rather than a datum every reader silently skips; a kind that is not read as fields is a new
    /// [`SurfaceData`] arm, which every reader matches exhaustively. A field
    /// that takes a kind past the walk's width is caught later, by the
    /// build that first instantiates the walk (`AnalyticData::new`'s
    /// bound), which `cargo check` does not reach.
    pub fn data(&self) -> SurfaceData<'_, T> {
        use DatumValue::{Direction, Held, Point};
        use SurfaceDatum as D;
        SurfaceData::Analytic(match *self {
            Surface::Plane { frame } => {
                let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                AnalyticData::new([
                    (D::Origin, Point(origin)),
                    (D::Normal, Direction(normal)),
                    (D::URef, Direction(u_ref)),
                ])
            }
            Surface::Cylinder { frame, radius } => {
                let (origin, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                AnalyticData::new([
                    (D::Origin, Point(origin)),
                    (D::Axis, Direction(axis)),
                    (D::Radius, Held(radius.get())),
                    (D::URef, Direction(u_ref)),
                ])
            }
            Surface::EllipticCylinder { frame, section } => {
                let (origin, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                AnalyticData::new([
                    (D::Origin, Point(origin)),
                    (D::Axis, Direction(axis)),
                    (D::SemiU, Held(section.semi_u())),
                    (D::SemiV, Held(section.semi_v())),
                    (D::URef, Direction(u_ref)),
                ])
            }
            Surface::Cone(ref cone) => cone.data(),
            Surface::Sphere { frame, radius } => {
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                AnalyticData::new([
                    (D::Center, Point(center)),
                    (D::Radius, Held(radius.get())),
                    (D::Axis, Direction(axis)),
                    (D::URef, Direction(u_ref)),
                ])
            }
            Surface::Spheroid { frame, radii } => {
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                AnalyticData::new([
                    (D::Center, Point(center)),
                    (D::Axis, Direction(axis)),
                    (D::EquatorialRadius, Held(radii.equatorial_radius())),
                    (D::PolarRadius, Held(radii.polar_radius())),
                    (D::URef, Direction(u_ref)),
                ])
            }
            Surface::Torus { frame, ring } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                AnalyticData::new([
                    (D::Center, Point(center)),
                    (D::Axis, Direction(axis)),
                    (D::MajorRadius, Held(major_radius)),
                    (D::MinorRadius, Held(minor_radius)),
                    (D::URef, Direction(u_ref)),
                ])
            }
            Surface::Spindle { frame, sheet } => {
                let (major_radius, minor_radius) = sheet.radii();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                AnalyticData::new([
                    (D::Center, Point(center)),
                    (D::Axis, Direction(axis)),
                    (D::MajorRadius, Held(major_radius)),
                    (D::MinorRadius, Held(minor_radius)),
                    (D::URef, Direction(u_ref)),
                ])
            }
            Surface::Nurbs(ref n) => return SurfaceData::Nurbs(n),
            Surface::Approx(ref a) => return SurfaceData::Approx(a),
        })
    }

    /// `self` and `other` read side by side: their [`Surface::data`]
    /// paired when they are one kind, [`SurfacePairing::KindsDiffer`]
    /// otherwise. Each comparator folds the pairs its own way; none
    /// walks the fields again.
    pub fn paired_with<'a>(&'a self, other: &'a Self) -> SurfacePairing<'a, T> {
        use SurfaceData as S;
        if core::mem::discriminant(self) != core::mem::discriminant(other) {
            return SurfacePairing::KindsDiffer;
        }
        match (self.data(), other.data()) {
            (S::Analytic(a), S::Analytic(b)) => SurfacePairing::Analytic(AnalyticPairs(a, b)),
            (S::Nurbs(a), S::Nurbs(b)) => SurfacePairing::Nurbs(a, b),
            (S::Approx(a), S::Approx(b)) => SurfacePairing::Approx(a, b),
            (S::Analytic(_) | S::Nurbs(_) | S::Approx(_), _) => SurfacePairing::KindsDiffer,
        }
    }
}

impl<T: SpanLocate> Surface<T> {
    /// The point at parameters `(u, v)` — each variant's formula and
    /// conventions are on the variant (this module's docs carry the
    /// frame and seam rules, the crate docs the units). Evaluation
    /// order per variant is exactly the documented formula with the
    /// shared azimuthal frame's fixed associations
    /// (`radial`/`tangential` from one `sin_cos`, `crate::azimuth`);
    /// [`Surface::Nurbs`] routes to the payload's evaluator
    /// (span selection via the sealed [`SpanLocate`] seam — the
    /// `impl`-block bound, a sealed `Real` subtrait; see the crate
    /// docs' evaluation-code discipline note).
    ///
    /// **Each analytic arm's point expression is written twice** — once
    /// here and once in [`Surface::jet`] — and that is a duplication
    /// this method's own collapse of the derivative accessors created.
    /// The alternative is making `eval` a projection of the jet, which
    /// costs [`Surface::Nurbs`] an order-2 basis pass on the workspace's
    /// hottest evaluation door to spare five short analytic
    /// expressions; the copies are the cheaper trade. They are not
    /// unguarded: `eval_agrees_bitwise_with_the_jets_point` compares
    /// the two, bit for bit, over every chart in the corpus, so a
    /// divergence between the copies is a red test rather than a silent
    /// fork.
    pub fn eval(&self, u: T, v: T) -> Point3<T> {
        match self {
            &Surface::Plane { frame } => {
                let (origin, u_ref, v_ref) = (frame.origin(), frame.u_ref(), frame.v_ref());
                origin + u_ref * u + v_ref * v
            }
            &Surface::Cylinder {
                frame: carrier_frame,
                radius,
            } => {
                let (origin, axis) = (carrier_frame.origin(), carrier_frame.axis());
                let radial = azimuth::frame(&carrier_frame, u).radial.0;
                origin + radial * radius.get() + axis * v
            }
            &Surface::EllipticCylinder { frame, section } => {
                let (s_u, c_u) = u.sin_cos();
                frame.origin()
                    + frame.u_ref() * (section.semi_u() * c_u)
                    + frame.v_ref() * (section.semi_v() * s_u)
                    + frame.axis() * v
            }
            Surface::Cone(cone) => cone.point(u, v),
            &Surface::Sphere {
                frame: carrier_frame,
                radius,
            } => {
                let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
                let (s_v, c_v) = v.sin_cos();
                let radial = azimuth::frame(&carrier_frame, u).radial.0;
                center + (radial * c_v + axis * s_v) * radius.get()
            }
            &Surface::Spheroid {
                frame: carrier_frame,
                radii,
            } => {
                let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
                let (s_v, c_v) = v.sin_cos();
                let radial = azimuth::frame(&carrier_frame, u).radial.0;
                center
                    + radial * (radii.equatorial_radius() * c_v)
                    + axis * (radii.polar_radius() * s_v)
            }
            &Surface::Torus { frame, ring } => {
                revolved_point(frame, ring.major_radius(), ring.minor_radius(), u, v)
            }
            &Surface::Spindle { frame, sheet } => {
                revolved_point(frame, sheet.major_radius(), sheet.minor_radius(), u, v)
            }
            Surface::Nurbs(n) => n.eval(u, v),
            // The fit IS the geometry (the variant's docs): evaluation
            // delegates to it, and the certificate — not this arm —
            // carries how far it stands from the description.
            Surface::Approx(a) => a.fit().eval(u, v),
        }
    }
}

impl Surface<geom_core::Interval> {
    /// **The same surface, remembering what its chart reads**
    /// ([`NurbsSurface::with_rect_memo`], whose caller contract this
    /// shares: one question's chart, never a stored surface); an
    /// analytic carrier, which keeps no memo, as it is.
    #[must_use]
    pub fn with_rect_memo(&self) -> Self {
        match self {
            Surface::Nurbs(net) => Surface::Nurbs(Arc::new(net.with_rect_memo())),
            other => other.clone(),
        }
    }

    /// [`Surface::jet`] at the point `(u, v)`; a spline chart's from its
    /// memo where it keeps one ([`NurbsSurface::point_ders`]).
    pub fn point_jet(&self, u: f64, v: f64) -> SurfaceJet<geom_core::Interval> {
        match self {
            Surface::Nurbs(net) => net.point_ders(u, v),
            _ => {
                let at = |x: f64| geom_core::Interval::from_bounds(x, x);
                self.jet(at(u), at(v))
            }
        }
    }

    /// [`Surface::eval`] at the point `(u, v)`; a spline chart's from its
    /// memo where it keeps one ([`NurbsSurface::point_eval`]).
    pub fn point_eval(&self, u: f64, v: f64) -> Point3<geom_core::Interval> {
        match self {
            Surface::Nurbs(net) => net.point_eval(u, v),
            _ => {
                let at = |x: f64| geom_core::Interval::from_bounds(x, x);
                self.eval(at(u), at(v))
            }
        }
    }

    /// [`Surface::normal`] at the point `(u, v)`: [`Self::point_jet`]'s
    /// partials, crossed and normalised, as `normal` projects its jet.
    pub fn point_normal(&self, u: f64, v: f64) -> Vec3<geom_core::Interval> {
        let j = self.point_jet(u, v);
        j.du.cross(j.dv).normalize()
    }

    /// **An enclosure of the surface over the parameter rectangle
    /// `u × v`** that narrows as the rectangle does. A spline chart
    /// reads its restricted control net
    /// ([`NurbsSurface::rect_enclosure`]); an analytic carrier is
    /// [`Surface::eval`] at the rectangle's two intervals, whose closed
    /// forms already narrow with their arguments.
    pub fn rect_enclosure(&self, u: (f64, f64), v: (f64, f64)) -> Point3<geom_core::Interval> {
        match self.spline_chart() {
            Some(net) => net.rect_enclosure(u, v),
            None => self.eval(
                geom_core::Interval::from_bounds(u.0, u.1),
                geom_core::Interval::from_bounds(v.0, v.1),
            ),
        }
    }
}

impl<T: SpanLocate> Surface<T> {
    /// The whole second-order jet at `(u, v)` in **one** evaluation:
    /// the point and every partial with `k + l ≤ 2`.
    ///
    /// This is the enum's primitive derivative query: the five
    /// single-partial accessors below and [`Surface::normal`] are
    /// defined as its projections, so each field here is, by
    /// construction, exactly what the corresponding accessor returns,
    /// bit for bit (pinned by test, as [`SurfaceJet3`]'s common fields
    /// are). A caller wanting more than one partial at a point asks
    /// once: the analytic arms build the azimuthal frame and
    /// `sin_cos(v)` a single time, and [`Surface::Nurbs`] makes a
    /// single [`NurbsSurface::ders`] pass rather than one per partial.
    ///
    /// `point` is the payload jet's own point for [`Surface::Nurbs`] —
    /// [`Surface::eval`] keeps its dedicated pass and is **not** a
    /// projection of this jet. That pass really is the cheaper one:
    /// order-0 basis against this jet's order-2 tensor, measured on a
    /// rational patch at 2 heap allocations against the jet's 40.
    ///
    /// Note what these arms cost the other way: on the analytic
    /// variants the single-partial projections are now *more*
    /// expensive than the bodies they replaced — `deriv_vv` on a
    /// [`Surface::Plane`] was `Vec3::zero()` and now builds a whole
    /// jet. That is deliberate, and it is affordable because no
    /// production path calls the single-partial doors; `Surface::eval`
    /// and `Surface::jet` are the only two that any does.
    pub fn jet(&self, u: T, v: T) -> SurfaceJet<T> {
        match self {
            &Surface::Plane { frame } => {
                let (origin, u_ref, v_ref) = (frame.origin(), frame.u_ref(), frame.v_ref());
                SurfaceJet {
                    point: origin + u_ref * u + v_ref * v,
                    du: u_ref,
                    dv: v_ref,
                    duu: Vec3::zero(),
                    duv: Vec3::zero(),
                    dvv: Vec3::zero(),
                }
            }
            &Surface::Cylinder {
                frame: carrier_frame,
                radius,
            } => {
                let (origin, axis) = (carrier_frame.origin(), carrier_frame.axis());
                let f = azimuth::frame(&carrier_frame, u);
                let radial = f.radial.0;
                let tangential = f.tangential.0;
                SurfaceJet {
                    point: origin + radial * radius.get() + axis * v,
                    du: tangential * radius.get(),
                    dv: axis,
                    duu: radial * (-radius.get()),
                    duv: Vec3::zero(),
                    dvv: Vec3::zero(),
                }
            }
            &Surface::EllipticCylinder { frame, section } => {
                let (s_u, c_u) = u.sin_cos();
                let (along_u, along_v) = (frame.u_ref(), frame.v_ref());
                let (a, b) = (section.semi_u(), section.semi_v());
                SurfaceJet {
                    point: frame.origin()
                        + along_u * (a * c_u)
                        + along_v * (b * s_u)
                        + frame.axis() * v,
                    du: along_u * (-(a * s_u)) + along_v * (b * c_u),
                    dv: frame.axis(),
                    duu: along_u * (-(a * c_u)) + along_v * (-(b * s_u)),
                    duv: Vec3::zero(),
                    dvv: Vec3::zero(),
                }
            }
            Surface::Cone(cone) => cone.jet(u, v),
            &Surface::Sphere {
                frame: carrier_frame,
                radius,
            } => {
                let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
                let (s_v, c_v) = v.sin_cos();
                let f = azimuth::frame(&carrier_frame, u);
                let radial = f.radial.0;
                let tangential = f.tangential.0;
                SurfaceJet {
                    point: center + (radial * c_v + axis * s_v) * radius.get(),
                    du: tangential * (radius.get() * c_v),
                    dv: (radial * (-s_v) + axis * c_v) * radius.get(),
                    duu: radial * (-(radius.get() * c_v)),
                    duv: tangential * (-(radius.get() * s_v)),
                    dvv: (radial * c_v + axis * s_v) * (-radius.get()),
                }
            }
            &Surface::Spheroid {
                frame: carrier_frame,
                radii,
            } => {
                let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
                let (s_v, c_v) = v.sin_cos();
                let f = azimuth::frame(&carrier_frame, u);
                let radial = f.radial.0;
                let tangential = f.tangential.0;
                let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
                SurfaceJet {
                    point: center + radial * (a * c_v) + axis * (c * s_v),
                    du: tangential * (a * c_v),
                    dv: radial * (-(a * s_v)) + axis * (c * c_v),
                    duu: radial * (-(a * c_v)),
                    duv: tangential * (-(a * s_v)),
                    dvv: radial * (-(a * c_v)) + axis * (-(c * s_v)),
                }
            }
            &Surface::Torus { frame, ring } => {
                revolved_jet(frame, ring.major_radius(), ring.minor_radius(), u, v)
            }
            &Surface::Spindle { frame, sheet } => {
                revolved_jet(frame, sheet.major_radius(), sheet.minor_radius(), u, v)
            }
            Surface::Nurbs(n) => n.ders(u, v),
            // As `eval`: the fit is the geometry, so every derivative
            // (and therefore `normal`) is the fit's.
            Surface::Approx(a) => a.fit().ders(u, v),
        }
    }

    /// The first partial `∂S/∂u`.
    ///
    /// Plane: `u_ref` (constant). Cylinder: `tangential(u)·radius`.
    /// Cone: `tangential(u)·(v·sin α)` — **zero at the apex** (`v = 0`,
    /// the chart singularity). Sphere: `tangential(u)·(radius·cos v)` —
    /// **zero at the poles**. Torus:
    /// `tangential(u)·(R + r·cos v)`. Nurbs: the payload jet's `du`.
    ///
    /// [`Surface::jet`]'s `du`, projected — the enum evaluates its jet
    /// once, and a caller wanting a second partial at the same `(u, v)`
    /// asks for the jet rather than for two projections.
    pub fn deriv_u(&self, u: T, v: T) -> Vec3<T> {
        self.jet(u, v).du
    }

    /// The first partial `∂S/∂v`.
    ///
    /// Plane: `v_ref = normal × u_ref` (constant). Cylinder: `axis`
    /// (constant). Cone: `axis·cos α + radial(u)·sin α` — the unit
    /// generator direction (slant parameterization). Sphere:
    /// `(radial(u)·(−sin v) + axis·cos v)·radius` — the meridian
    /// tangent. Torus: `(radial(u)·(−sin v) + axis·cos v)·r`. Nurbs:
    /// the payload jet's `dv`.
    ///
    /// [`Surface::jet`]'s `dv`, projected (see [`Surface::deriv_u`]).
    pub fn deriv_v(&self, u: T, v: T) -> Vec3<T> {
        self.jet(u, v).dv
    }

    /// The unit chart normal: `du × dv` normalized, off ONE
    /// [`Surface::jet`] — the same value as
    /// `self.deriv_u(u, v).cross(self.deriv_v(u, v)).normalize()`, whose
    /// two fields it takes from a single evaluation instead of two. The
    /// derived normal of this module's docs. Orientation is the
    /// parameterization's; at chart singularities (sphere poles in
    /// exact arithmetic, the cone apex) the cross vanishes and the
    /// result is honest poison, per the singularity bullet there (no
    /// fabricated limit directions; downstream pole machinery owns
    /// those points).
    pub fn normal(&self, u: T, v: T) -> Vec3<T> {
        let j = self.jet(u, v);
        j.du.cross(j.dv).normalize()
    }

    /// The second partial `∂²S/∂u²`.
    ///
    /// Plane: zero. Cylinder: `radial(u)·(−radius)`. Cone:
    /// `radial(u)·(−(v·sin α))`. Sphere: `radial(u)·(−(radius·cos v))`.
    /// Torus: `radial(u)·(−(R + r·cos v))`. Nurbs: the payload jet's
    /// `duu`. (Each is the
    /// azimuthal-rotation second derivative: `radial″ = −radial`.)
    ///
    /// [`Surface::jet`]'s `duu`, projected (see [`Surface::deriv_u`]).
    pub fn deriv_uu(&self, u: T, v: T) -> Vec3<T> {
        self.jet(u, v).duu
    }

    /// The mixed second partial `∂²S/∂u∂v` (= `∂²S/∂v∂u` — smooth
    /// charts).
    ///
    /// Plane, cylinder: zero. Cone: `tangential(u)·sin α`. Sphere:
    /// `tangential(u)·(−(radius·sin v))`. Torus:
    /// `tangential(u)·(−(r·sin v))`. Nurbs: the payload jet's `duv`.
    ///
    /// [`Surface::jet`]'s `duv`, projected (see [`Surface::deriv_u`]).
    pub fn deriv_uv(&self, u: T, v: T) -> Vec3<T> {
        self.jet(u, v).duv
    }

    /// The second partial `∂²S/∂v²`.
    ///
    /// Plane, cylinder, cone: zero (rulings/generators are straight).
    /// Sphere: `(radial(u)·cos v + axis·sin v)·(−radius)` — the inward
    /// radial. Torus: `(radial(u)·cos v + axis·sin v)·(−r)` — into the
    /// tube. Nurbs: the payload jet's `dvv`.
    ///
    /// [`Surface::jet`]'s `dvv`, projected (see [`Surface::deriv_u`]).
    pub fn deriv_vv(&self, u: T, v: T) -> Vec3<T> {
        self.jet(u, v).dvv
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_6, PI, TAU};

    use geom_core::{Dual, Dual64};
    use proptest::prelude::*;

    use super::*;

    // ------------------------------------------------------------------
    // Fixtures: an exactly orthonormal tilted frame (integer Pythagorean
    // triple over 3), so frame invariants hold to a few ulps, plus
    // axis-aligned variants for exact closed-form checks.
    // ------------------------------------------------------------------

    fn t_axis() -> Vec3<f64> {
        Vec3::new(2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0)
    }

    proptest! {
        /// **The spine token's margin is the blend's predicate-3 margin,
        /// bit for bit**: `r − r²·κ` with `κ = 1/s` as the arm computed
        /// it, the spelling the decision was recorded on before the token
        /// existed.
        #[test]
        fn the_spine_margin_is_predicate_3s_spelling(
            s in 1e-6_f64..1e6,
            r in 1e-6_f64..1e6,
        ) {
            let kappa = 1.0 / s;
            let spelled = r - r.powi(2) * kappa;
            let margin = SpineRegular::margin(s, r);
            prop_assert_eq!(margin.to_bits(), spelled.to_bits());
        }
    }

    geom_core::decisions! {
        /// The spine token's test decides under a family of its own, as
        /// the blend that mints it does.
        enum SpineRow {
            Regular,
        }
    }

    /// **The token mints exactly on `Positive`, and its ring is its own
    /// radii**: a spine wider than its tube by past the band mints and
    /// hands its `(s, r)` to the ring; one the tube swallows, or one
    /// level with it, refuses with the margin it decided.
    #[test]
    fn the_spine_token_mints_on_positive_only() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let size = |x: f64| geom_core::Size::new(x).unwrap();
        let token =
            SpineRegular::regular_as(SpineRow::Regular, 2.0, size(0.5), band).expect("s > r mints");
        let ring = RingTorus::of_regular_spine(token);
        assert_eq!((ring.major_radius(), ring.minor_radius()), (2.0, 0.5));
        for (s, want) in [
            (0.5, geom_core::Sign::Zero),
            (0.25, geom_core::Sign::Negative),
        ] {
            match SpineRegular::regular_as(SpineRow::Regular, s, size(0.5), band) {
                Err(SpineMiss::Folds { margin, verdict }) => {
                    assert_eq!(verdict, Ok(want), "s = {s}");
                    assert_eq!(margin, 0.5 - 0.25 / s, "s = {s}: the margin it decided");
                }
                other => panic!("s = {s}: the spine folds, got {other:?}"),
            }
        }
        assert!(
            matches!(
                SpineRegular::regular_as(SpineRow::Regular, f64::INFINITY, size(0.5), band),
                Err(SpineMiss::Spine(geom_core::SizeRefusal::Unbounded { .. }))
            ),
            "an infinite spine reads the tube's margin and is no size"
        );
    }

    fn t_uref() -> Vec3<f64> {
        Vec3::new(1.0 / 3.0, -2.0 / 3.0, 2.0 / 3.0)
    }

    fn t_center() -> Point3<f64> {
        Point3::new(-0.5, 4.0, 1.25)
    }

    fn all_surfaces() -> Vec<(&'static str, Surface<f64>)> {
        vec![
            (
                "plane",
                Surface::Plane {
                    frame: crate::Frame::new(t_center(), t_axis(), t_uref()),
                },
            ),
            (
                "cylinder",
                Surface::Cylinder {
                    frame: crate::Frame::new(t_center(), t_axis(), t_uref()),
                    radius: crate::Radius::fixture(2.5, geom_core::Tol::witness()),
                },
            ),
            (
                "elliptic cylinder",
                Surface::EllipticCylinder {
                    frame: crate::Frame::new(t_center(), t_axis(), t_uref()),
                    section: SectionAxes::fixture(1.25, 2.5, geom_core::Tol::witness()),
                },
            ),
            (
                "cone",
                Surface::Cone(crate::Cone::at_apex(
                    crate::Frame::new(t_center(), t_axis(), t_uref()),
                    crate::ConeSlope::fixture_half_angle(FRAC_PI_6),
                )),
            ),
            (
                "sphere",
                Surface::Sphere {
                    frame: crate::Frame::new(t_center(), t_axis(), t_uref()),
                    radius: crate::Radius::fixture(2.5, geom_core::Tol::witness()),
                },
            ),
            (
                "oblate",
                Surface::Spheroid {
                    frame: crate::Frame::new(t_center(), t_axis(), t_uref()),
                    radii: SpheroidRadii::fixture(2.5, 1.25, geom_core::Tol::witness()),
                },
            ),
            (
                "prolate",
                Surface::Spheroid {
                    frame: crate::Frame::new(t_center(), t_axis(), t_uref()),
                    radii: SpheroidRadii::fixture(1.25, 3.0, geom_core::Tol::witness()),
                },
            ),
            (
                "torus",
                Surface::Torus {
                    frame: crate::Frame::new(t_center(), t_axis(), t_uref()),
                    ring: crate::RingTorus::fixture(3.0, 1.25, geom_core::Tol::witness()),
                },
            ),
            // A lemon (`v* = acos(0.15) ≈ 1.42`) and an apple narrow
            // enough to read in the latitude window (`R < r·cos 1`,
            // `v* = acos(−0.4) ≈ 1.98`). The proptests stretch their
            // `|v| ≤ 1.4` onto `0.97·v*` on a sheet ([`sheet_v`]), so
            // the apple's samples run past `π/2`, where it is no ring's
            // outer half, to near its apexes.
            (
                "lemon",
                Surface::Spindle {
                    frame: crate::Frame::new(t_center(), t_axis(), t_uref()),
                    sheet: SpindleSheet::fixture(-0.3, 2.0, geom_core::Tol::witness()),
                },
            ),
            (
                "apple",
                Surface::Spindle {
                    frame: crate::Frame::new(t_center(), t_axis(), t_uref()),
                    sheet: SpindleSheet::fixture(0.8, 2.0, geom_core::Tol::witness()),
                },
            ),
        ]
    }

    /// A proptest's `v`, drawn from `|v| ≤ 1.4`, stretched on a spindle
    /// sheet onto `|v| ≤ 0.97·v*` so the samples reach near its apexes;
    /// unchanged on every other kind.
    fn sheet_v(s: &Surface<f64>, v: f64) -> f64 {
        match *s {
            Surface::Spindle { sheet, .. } => {
                v * 0.97 * sheet_apex(sheet.major_radius(), sheet.minor_radius()).v / 1.4
            }
            _ => v,
        }
    }

    fn close3(a: Vec3<f64>, b: Vec3<f64>, tol: f64) -> bool {
        (a.x - b.x).abs() <= tol && (a.y - b.y).abs() <= tol && (a.z - b.z).abs() <= tol
    }

    // ------------------------------------------------------------------
    // Closed-form loci (axis-aligned exact fixtures)
    // ------------------------------------------------------------------

    #[test]
    fn plane_evaluates_exactly() {
        let p = Surface::Plane {
            frame: crate::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x()),
        };
        // v_ref = z × x = y: S(2, -3) = (3, -1, 3), exactly.
        let q = p.eval(2.0, -3.0);
        assert_eq!((q.x, q.y, q.z), (3.0, -1.0, 3.0));
        // The chart normal is the stored normal, exactly (0/1 products).
        let n = p.normal(2.0, -3.0);
        assert_eq!((n.x, n.y, n.z), (0.0, 0.0, 1.0));
        // Derivatives: ∂u = u_ref, ∂v = v_ref, all seconds zero.
        let du = p.deriv_u(2.0, -3.0);
        assert_eq!((du.x, du.y, du.z), (1.0, 0.0, 0.0));
        let dv = p.deriv_v(2.0, -3.0);
        assert_eq!((dv.x, dv.y, dv.z), (0.0, 1.0, 0.0));
        assert_eq!(p.deriv_uu(2.0, -3.0).norm_squared(), 0.0);
        assert_eq!(p.deriv_uv(2.0, -3.0).norm_squared(), 0.0);
        assert_eq!(p.deriv_vv(2.0, -3.0).norm_squared(), 0.0);
    }

    #[test]
    fn cylinder_cardinal_points_and_normal() {
        let c = Surface::Cylinder {
            frame: crate::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: crate::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        // u = 0, v = 5: (2, 0, 5) exactly.
        let q = c.eval(0.0, 5.0);
        assert_eq!((q.x, q.y, q.z), (2.0, 0.0, 5.0));
        // Chart normal at u = 0 is +x (radially outward), exactly.
        let n = c.normal(0.0, 5.0);
        assert_eq!((n.x, n.y, n.z), (1.0, 0.0, 0.0));
        // u = π/2: (0, 2, 5) to rounding.
        let q = c.eval(FRAC_PI_2, 5.0);
        assert!((q.x - 0.0).abs() <= 1e-15 && (q.y - 2.0).abs() <= 1e-15);
    }

    #[test]
    fn sphere_cardinal_points() {
        let s = Surface::Sphere {
            frame: crate::Frame::new(Point3::new(1.0, 1.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: crate::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        // Equator seam: center + x·r.
        let q = s.eval(0.0, 0.0);
        assert_eq!((q.x, q.y, q.z), (3.0, 1.0, 1.0));
        // The normal there is +x, exactly.
        let n = s.normal(0.0, 0.0);
        assert_eq!((n.x, n.y, n.z), (1.0, 0.0, 0.0));
        // North pole (v = π/2): center + z·r to rounding.
        let q = s.eval(0.7, FRAC_PI_2);
        assert!((q.x - 1.0).abs() <= 1e-15);
        assert!((q.y - 1.0).abs() <= 1e-15);
        assert!((q.z - 3.0).abs() <= 1e-15);
    }

    #[test]
    fn torus_cardinal_points() {
        let t = Surface::Torus {
            frame: crate::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: crate::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        // Outer equator at the seam: (R + r, 0, 0) exactly.
        let q = t.eval(0.0, 0.0);
        assert_eq!((q.x, q.y, q.z), (4.0, 0.0, 0.0));
        // Top of the tube at the seam: (R, 0, r) to rounding.
        let q = t.eval(0.0, FRAC_PI_2);
        assert!((q.x - 3.0).abs() <= 1e-15 && (q.z - 1.0).abs() <= 1e-15);
        // Inner equator: (R − r, 0, 0) to rounding.
        let q = t.eval(0.0, PI);
        assert!((q.x - 2.0).abs() <= 1e-15);
        // Outward normal on the outer equator: +x exactly.
        let n = t.normal(0.0, 0.0);
        assert_eq!((n.x, n.y, n.z), (1.0, 0.0, 0.0));
    }

    #[test]
    fn cone_slant_parameterization() {
        // Half-angle π/6: cos = √3/2, sin = 1/2.
        let c = Surface::Cone(crate::Cone::at_apex(
            crate::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            crate::ConeSlope::fixture_half_angle(FRAC_PI_6),
        ));
        // v is slant length: |S(u, v) − apex| = |v| (unit generator).
        for v in [0.5, 2.0, -1.5] {
            let q = c.eval(0.3, v);
            assert!((q.distance(Point3::origin()) - v.abs()).abs() <= 1e-14);
        }
        // ∂v is unit (the generator direction).
        assert!((c.deriv_v(0.3, 2.0).norm() - 1.0).abs() <= 1e-15);
        // v > 0 nappe opens along +axis: z-component = v·cos α > 0.
        assert!(c.eval(0.3, 2.0).z > 0.0);
        assert!(c.eval(0.3, -2.0).z < 0.0);
        // The apex: parameterization singular AND surface singular —
        // ∂u = 0 exactly at v = 0, so the derived normal is poison.
        let du = c.deriv_u(0.9, 0.0);
        assert_eq!(du.norm_squared(), 0.0);
        let n = c.normal(0.9, 0.0);
        assert!(n.x.is_nan() && n.y.is_nan() && n.z.is_nan());
        // Away from the apex the normal is the documented closed form
        // radial·cos α − axis·sin α (v > 0).
        let n = c.normal(0.0, 2.0);
        let expect = Vec3::new(FRAC_PI_6.cos(), 0.0, -FRAC_PI_6.sin());
        assert!(close3(n, expect, 1e-15), "n = {n:?}");
    }

    // ------------------------------------------------------------------
    // Residual properties on the tilted frame (proptest)
    // ------------------------------------------------------------------

    proptest! {
        /// Every surface point satisfies its defining implicit residual
        /// on the tilted fixture (the locus checks).
        #[test]
        fn points_lie_on_their_loci(u in -10.0..10.0f64, v in -1.4..1.4f64) {
            let center = t_center();
            let axis = t_axis();
            for (name, s) in all_surfaces() {
                let v = sheet_v(&s, v);
                let p = s.eval(u, v);
                let d = p - center;
                let along = d.dot(axis);
                let radial_part = d - axis * along;
                let rho = radial_part.norm();
                let residual = match s {
                    Surface::Plane { .. } => along, // in-plane ⇔ no axis component
                    Surface::Cylinder { radius, .. } => rho - radius.get(),
                    Surface::Cone(cone) =>
                        // slant |v|: axis component v·cosα, radial |v|·sinα
                        rho - d.norm() * cone.slope().sin(),
                    Surface::Sphere { radius, .. } => d.norm() - radius.get(),
                    Surface::EllipticCylinder { section, .. } => {
                        let v_ref = t_axis().cross(t_uref());
                        (d.dot(t_uref()) / section.semi_u()).hypot(d.dot(v_ref) / section.semi_v())
                            - 1.0
                    }
                    Surface::Spheroid { radii, .. } => {
                        (rho / radii.equatorial_radius()).hypot(along / radii.polar_radius()) - 1.0
                    }
                    Surface::Torus { ring, .. } => {
                        let dr = rho - ring.major_radius();
                        (dr.powi(2) + along.powi(2)).sqrt() - ring.minor_radius()
                    }
                    Surface::Spindle { sheet, .. } => {
                        let dr = rho - sheet.major_radius();
                        (dr.powi(2) + along.powi(2)).sqrt() - sheet.minor_radius()
                    }
                    Surface::Nurbs(_) | Surface::Approx(_) => 0.0,
                };
                prop_assert!(
                    residual.abs() <= 1e-12,
                    "{name}: residual {residual:e} at (u, v) = ({u}, {v})"
                );
            }
        }

        /// Normals are unit and orthogonal to both first partials
        /// (away from chart singularities — v is kept off the poles and
        /// the apex by the generator ranges).
        #[test]
        fn normals_are_unit_and_orthogonal(
            u in -10.0..10.0f64,
            v in 0.1..1.4f64,
            flip in any::<bool>(),
        ) {
            let v = if flip { -v } else { v };
            for (name, s) in all_surfaces() {
                let v = sheet_v(&s, v);
                let n = s.normal(u, v);
                prop_assert!((n.norm() - 1.0).abs() <= 1e-12, "{name}: |n|");
                prop_assert!(n.dot(s.deriv_u(u, v)).abs() <= 1e-11, "{name}: n·∂u");
                prop_assert!(n.dot(s.deriv_v(u, v)).abs() <= 1e-11, "{name}: n·∂v");
            }
        }

        /// Derivative-vs-Dual consistency across ALL variants and both
        /// parameters — the M2 test axis: seeding u (then v) as the dual
        /// variable through `eval` reproduces `deriv_u` (then `deriv_v`)
        /// in the tangent channel, and the value channel is bit-identical
        /// to the f64 evaluation.
        #[test]
        fn first_derivatives_match_duals(u in -10.0..10.0f64, v in -1.4..1.4f64) {
            for (name, s) in all_surfaces() {
                let v = sheet_v(&s, v);
                let sd = s.fixture_at(geom_core::lift::Stated(geom_core::Dual::constant));
                let pf = s.eval(u, v);

                let pu = sd.eval(Dual::variable(u), Dual::constant(v));
                for (channel, f64_val) in [(pu.x, pf.x), (pu.y, pf.y), (pu.z, pf.z)] {
                    prop_assert_eq!(channel.value.to_bits(), f64_val.to_bits(), "{}", name);
                }
                let du = s.deriv_u(u, v);
                prop_assert!((pu.x.deriv - du.x).abs() <= 1e-12, "{name}: ∂u x");
                prop_assert!((pu.y.deriv - du.y).abs() <= 1e-12, "{name}: ∂u y");
                prop_assert!((pu.z.deriv - du.z).abs() <= 1e-12, "{name}: ∂u z");

                let pv = sd.eval(Dual::constant(u), Dual::variable(v));
                let dv = s.deriv_v(u, v);
                prop_assert!((pv.x.deriv - dv.x).abs() <= 1e-12, "{name}: ∂v x");
                prop_assert!((pv.y.deriv - dv.y).abs() <= 1e-12, "{name}: ∂v y");
                prop_assert!((pv.z.deriv - dv.z).abs() <= 1e-12, "{name}: ∂v z");
            }
        }

        /// Second derivatives vs duals of the first derivatives — all
        /// three, plus the mixed-partial symmetry check (dual-of-∂u in v
        /// equals dual-of-∂v in u equals `deriv_uv`).
        #[test]
        fn second_derivatives_match_duals(u in -10.0..10.0f64, v in -1.4..1.4f64) {
            for (name, s) in all_surfaces() {
                let v = sheet_v(&s, v);
                let sd = s.fixture_at(geom_core::lift::Stated(geom_core::Dual::constant));

                let duu = sd.deriv_u(Dual::variable(u), Dual::constant(v));
                let uu = s.deriv_uu(u, v);
                prop_assert!((duu.x.deriv - uu.x).abs() <= 1e-12, "{name}: ∂uu");
                prop_assert!((duu.y.deriv - uu.y).abs() <= 1e-12, "{name}: ∂uu");
                prop_assert!((duu.z.deriv - uu.z).abs() <= 1e-12, "{name}: ∂uu");

                let duv = sd.deriv_u(Dual::constant(u), Dual::variable(v));
                let vu = sd.deriv_v(Dual::variable(u), Dual::constant(v));
                let uv = s.deriv_uv(u, v);
                for (a, b) in [(duv.x, vu.x), (duv.y, vu.y), (duv.z, vu.z)] {
                    // Mixed-partial symmetry between the two dual routes.
                    prop_assert!((a.deriv - b.deriv).abs() <= 1e-12, "{name}: symmetry");
                }
                prop_assert!((duv.x.deriv - uv.x).abs() <= 1e-12, "{name}: ∂uv");
                prop_assert!((duv.y.deriv - uv.y).abs() <= 1e-12, "{name}: ∂uv");
                prop_assert!((duv.z.deriv - uv.z).abs() <= 1e-12, "{name}: ∂uv");

                let dvv = sd.deriv_v(Dual::constant(u), Dual::variable(v));
                let vv = s.deriv_vv(u, v);
                prop_assert!((dvv.x.deriv - vv.x).abs() <= 1e-12, "{name}: ∂vv");
                prop_assert!((dvv.y.deriv - vv.y).abs() <= 1e-12, "{name}: ∂vv");
                prop_assert!((dvv.z.deriv - vv.z).abs() <= 1e-12, "{name}: ∂vv");
            }
        }

        /// Periodicity in u at the value level (the honest statement is
        /// the crate docs' bit-identity policy for periodicity; never
        /// bitwise).
        #[test]
        fn azimuthal_periodicity_value_level(
            u in -3.0..3.0f64,
            v in -1.4..1.4f64,
            k in -20i32..20,
        ) {
            for (name, s) in all_surfaces() {
                if matches!(s, Surface::Plane { .. }) {
                    continue; // the plane is not periodic in u
                }
                let p = s.eval(u, v);
                let q = s.eval(u + f64::from(k) * TAU, v);
                let slack = 1e-14 + 2e-14 * f64::from(k).abs();
                prop_assert!(
                    (p.x - q.x).abs() <= slack
                        && (p.y - q.y).abs() <= slack
                        && (p.z - q.z).abs() <= slack,
                    "{name}: k = {k}"
                );
            }
        }
    }

    // ------------------------------------------------------------------
    // Chart singularities, honestly
    // ------------------------------------------------------------------

    #[test]
    fn sphere_pole_chart_defect() {
        let s = Surface::Sphere {
            frame: crate::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: crate::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        // In exact arithmetic ∂u vanishes at v = π/2; fl(π/2) is not
        // π/2, so at f64 the pole is *approached*, not hit: ∂u is tiny
        // but nonzero, and the normal is still computable and outward.
        let du = s.deriv_u(0.7, FRAC_PI_2);
        assert!(du.norm() <= 1e-15, "|∂u| = {}", du.norm());
        assert!(du.norm() > 0.0, "fl(π/2) does not hit the exact pole");
        let n = s.normal(0.7, FRAC_PI_2);
        assert!((n.z - 1.0).abs() <= 1e-12);
        // The exact chart singularity is reachable with an exactly-zero
        // ∂u factor via a v with cos v = 0 unreachable at f64 — but the
        // POISON path is exact at the cone apex (tested there). Here we
        // pin the honest near-pole conditioning: |∂u| collapses while
        // |∂v| stays r.
        assert!((s.deriv_v(0.7, FRAC_PI_2).norm() - 2.0).abs() <= 1e-14);
    }

    // ------------------------------------------------------------------
    // Totality and poison
    // ------------------------------------------------------------------

    /// A described NURBS fixture: a rational degree-(2, 1) sheet — a
    /// quadratic arch extruded linearly in `v`, weights varying along
    /// `u` — so the payload is rational and non-trivial in both
    /// directions.
    fn arch_sheet_nurbs() -> Surface<f64> {
        use geom_core::spline::KnotVector;
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let base = [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 2.0, 0.5),
            Point3::new(2.0, 0.0, 0.0),
        ];
        let wu = [1.0, 0.75, 1.25];
        let mut control = Vec::with_capacity(6);
        let mut weights = Vec::with_capacity(6);
        for (b, w) in base.iter().zip(wu) {
            control.push(*b);
            control.push(Point3::new(b.x, b.y, b.z + 3.0));
            weights.push(w);
            weights.push(w);
        }
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(ku, kv, control, weights).unwrap(),
        ))
    }

    /// A NURBS lifts as its PAYLOAD:
    /// the lifted surface's value channel is the source's evaluation bit
    /// for bit, and its `u`-tangent channel is the source's closed-form
    /// `∂u` to rounding.
    #[test]
    fn described_nurbs_lifts_as_its_payload_at_dual() {
        let s = arch_sheet_nurbs();
        let sd: Surface<Dual64> = s.fixture_at(geom_core::lift::Stated(geom_core::Dual::constant));
        for (u, v) in [(0.0, 0.0), (0.3, 0.6), (0.5, 0.5), (0.8, 0.1), (1.0, 1.0)] {
            let p = sd.eval(Dual::variable(u), Dual::constant(v));
            let q = s.eval(u, v);
            let du = s.deriv_u(u, v);
            for (name, lifted, source, tangent) in [
                ("x", p.x, q.x, du.x),
                ("y", p.y, q.y, du.y),
                ("z", p.z, q.z, du.z),
            ] {
                assert_eq!(
                    lifted.value.to_bits(),
                    source.to_bits(),
                    "(u, v) = ({u}, {v}): lifted {name} = {} vs source {source}",
                    lifted.value
                );
                assert!(
                    (lifted.deriv - tangent).abs() <= 1e-12 * (1.0 + tangent.abs()),
                    "(u, v) = ({u}, {v}): lifted d{name} = {} vs source {tangent}",
                    lifted.deriv
                );
            }
        }
        assert!(
            matches!(&sd, Surface::Nurbs(_)),
            "a NURBS lifts as its payload"
        );
    }

    /// **The approximating variant walks as its payload**, a fixture
    /// built at a dual and the dual's projection alike: the fit is the
    /// geometry, so each evaluates to the source bit for bit, the
    /// description and window kept, and the dual's projection and its
    /// value view stay approximating surfaces. Red with the projection or
    /// the view demoting the variant, or moving a value.
    #[test]
    fn approx_walks_as_its_payload() {
        let Surface::Nurbs(fit) = arch_sheet_nurbs() else {
            panic!("fixture is a NURBS");
        };
        let spec = SurfaceSpec {
            description: SurfaceDescription::Offset {
                base: Arc::clone(&fit),
                d: 0.25,
            },
            fit: (*fit).clone(),
            window: ApproxWindow::of(&*fit),
        };
        let approx = ApproxSurface::new(spec);
        let s = Surface::Approx(Arc::new(approx));
        let sd: Surface<Dual64> = s.fixture_at(geom_core::lift::Stated(geom_core::Dual::constant));
        let Surface::Approx(lifted) = &sd else {
            panic!("an approximating surface lifted to another variant");
        };
        assert_eq!(lifted.window(), ApproxWindow::of(&*fit));
        let SurfaceDescription::Offset { d, .. } = lifted.description() else {
            panic!("the fixture describes an offset")
        };
        assert_eq!(d.value, 0.25);
        for (u, v) in [(0.0, 0.0), (0.3, 0.6), (1.0, 1.0)] {
            let p = sd.eval(Dual::constant(u), Dual::constant(v));
            let q = s.eval(u, v);
            assert_eq!(p.x.value.to_bits(), q.x.to_bits(), "(u, v) = ({u}, {v}): x");
            assert_eq!(p.y.value.to_bits(), q.y.to_bits(), "(u, v) = ({u}, {v}): y");
            assert_eq!(p.z.value.to_bits(), q.z.to_bits(), "(u, v) = ({u}, {v}): z");
        }
        let projected: Surface<f64> = geom_core::scalar_map::MapScalar::projected(&sd);
        let view = sd.value_view();
        for (what, back) in [("the projection", &projected), ("the view", &*view)] {
            assert!(
                matches!(back, Surface::Approx(_)),
                "{what} of an approximating surface is one"
            );
            for (u, v) in [(0.0, 0.0), (0.3, 0.6), (1.0, 1.0)] {
                let (p, q) = (back.eval(u, v), s.eval(u, v));
                assert_eq!(
                    [p.x, p.y, p.z].map(f64::to_bits),
                    [q.x, q.y, q.z].map(f64::to_bits),
                    "{what} at (u, v) = ({u}, {v})"
                );
            }
        }
    }

    /// A described NURBS with the structure the arch sheet lacks:
    /// degree (3, 2), `u` interior knots at multiplicities 1 and 2
    /// (= p_u − 1), a `v` interior knot at multiplicity 1 (= p_v − 1), a
    /// 7 × 4 net, weights spanning twelve orders of magnitude.
    fn knotted_sheet() -> Surface<f64> {
        use geom_core::spline::KnotVector;
        let ku = KnotVector::clamped(
            vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.6, 0.6, 1.0, 1.0, 1.0, 1.0],
            3,
        )
        .unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let cycle = [1.0, 1e6, 1e-6, 4.0, 3e5, 2e-5, 1.0];
        let mut control = Vec::with_capacity(28);
        let mut weights = Vec::with_capacity(28);
        for iu in 0..7 {
            for iv in 0..4 {
                let (u, v) = (iu as f64, iv as f64);
                control.push(Point3::new(
                    u * 0.7 + 0.1 * v,
                    (u * 0.9).sin() + v * 0.4,
                    (v * 1.3).cos() - 0.2 * u,
                ));
                weights.push(cycle[(iu * 4 + iv) % 7]);
            }
        }
        Surface::Nurbs(Arc::new(
            NurbsSurface::new(ku, kv, control, weights).unwrap(),
        ))
    }

    /// Every knot value and every nonempty span's midpoint of one knot
    /// vector.
    fn knot_and_span_params(kv: &geom_core::spline::KnotVector) -> Vec<f64> {
        let knots = kv.knots();
        let mut ps: Vec<f64> = knots.to_vec();
        ps.extend(
            knots
                .windows(2)
                .filter(|w| w[1] > w[0])
                .map(|w| 0.5 * (w[0] + w[1])),
        );
        ps.sort_by(f64::total_cmp);
        ps.dedup();
        ps
    }

    /// The lift carries the STRUCTURE verbatim — both knot vectors and
    /// every weight — and the lifted surface evaluates to the source at
    /// every `(u, v)` drawn from knot values, span boundaries and span
    /// midpoints in both directions. A lift that perturbs an interior
    /// knot or a weight is red here and nowhere in the payload rows
    /// above.
    #[test]
    fn knotted_nurbs_lift_carries_structure_verbatim_at_dual() {
        let s = knotted_sheet();
        let Surface::Nurbs(source) = &s else {
            panic!("fixture is a NURBS");
        };
        let sd: Surface<Dual64> = s.fixture_at(geom_core::lift::Stated(geom_core::Dual::constant));
        let Surface::Nurbs(lifted) = &sd else {
            panic!("a described NURBS lifted to another variant");
        };
        assert_eq!(
            lifted.knots_u_f64_interim(),
            source.knots_u_f64_interim(),
            "u-knots must be carried verbatim"
        );
        assert_eq!(
            lifted.knots_v_f64_interim(),
            source.knots_v_f64_interim(),
            "v-knots must be carried verbatim"
        );
        assert_eq!(
            lifted.point_weights(),
            source.point_weights(),
            "the weights\' value channel must be carried verbatim"
        );
        for u in knot_and_span_params(source.knots_u_f64_interim()) {
            for v in knot_and_span_params(source.knots_v_f64_interim()) {
                let p = sd.eval(Dual::variable(u), Dual::constant(v));
                let q = s.eval(u, v);
                let du = s.deriv_u(u, v);
                for (name, lifted, source, tangent) in [
                    ("x", p.x, q.x, du.x),
                    ("y", p.y, q.y, du.y),
                    ("z", p.z, q.z, du.z),
                ] {
                    assert_eq!(
                        lifted.value.to_bits(),
                        source.to_bits(),
                        "(u, v) = ({u}, {v}): lifted {name} = {} vs source {source}",
                        lifted.value
                    );
                    assert!(
                        (lifted.deriv - tangent).abs() <= 1e-9 * (1.0 + tangent.abs()),
                        "(u, v) = ({u}, {v}): lifted d{name} = {} vs source {tangent}",
                        lifted.deriv
                    );
                }
            }
        }
    }

    #[test]
    fn poison_parameters_poison_points_and_no_panic_on_extremes() {
        for (name, s) in all_surfaces() {
            let p = s.eval(f64::NAN, 0.5);
            assert!(
                p.x.is_nan() || p.y.is_nan() || p.z.is_nan(),
                "{name}: NaN u must poison"
            );
            let p = s.eval(0.5, f64::NAN);
            assert!(
                p.x.is_nan() || p.y.is_nan() || p.z.is_nan(),
                "{name}: NaN v must poison"
            );
            // Totality on extremes: no panic, values or poison.
            for e in [f64::INFINITY, f64::NEG_INFINITY, 1e300, f64::MAX] {
                let _ = s.eval(e, e);
                let _ = s.normal(e, e);
                let _ = s.deriv_uu(e, e);
            }
        }
    }

    // ------------------------------------------------------------------
    // Interval instantiation
    // ------------------------------------------------------------------

    mod interval {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;

        use super::*;

        fn contains(e: Interval, x: f64) -> bool {
            e.lo() <= x && x <= e.hi()
        }

        /// EVERY evaluator instantiates at `Interval`, and the defining
        /// residuals enclose zero (truth containment through identities
        /// — the transcendental-safe assertion form). Uses the sphere
        /// (|P − c|² − r²) and cylinder (ρ² − r²) as the spot checks,
        /// and exercises eval/deriv_u/deriv_v/normal/seconds on all
        /// variants for instantiation coverage.
        #[test]
        fn evaluators_instantiate_and_residuals_enclose_zero() {
            for (name, s) in all_surfaces() {
                let si = s.fixture_at(geom_core::lift::Embed);
                let (u, v) = (Interval::from_f64(0.7), Interval::from_f64(0.4));
                // Instantiation coverage: every method at interval type.
                let _ = si.eval(u, v);
                let _ = si.deriv_u(u, v);
                let _ = si.deriv_v(u, v);
                let _ = si.normal(u, v);
                let _ = si.deriv_uu(u, v);
                let _ = si.deriv_uv(u, v);
                let _ = si.deriv_vv(u, v);
                // Normal ⊥ partials, as an enclosure of 0.
                let n = si.normal(u, v);
                let orth = n.dot(si.deriv_u(u, v));
                assert!(
                    contains(orth, 0.0),
                    "{name}: n·∂u = [{}, {}]",
                    orth.lo(),
                    orth.hi()
                );
            }

            let named = |want: &str| {
                let found = all_surfaces().into_iter().find(|(name, _)| *name == want);
                found.expect(want).1.fixture_at(geom_core::lift::Embed)
            };
            let sphere = named("sphere");
            let (center, r) = match sphere {
                Surface::Sphere { frame, radius, .. } => {
                    let center = frame.origin();
                    (center, radius)
                }
                _ => panic!("fixture order"),
            };
            for (uu, vv) in [(0.0, 0.0), (0.7, 0.4), (-3.0, 1.2), (100.0, -0.9)] {
                let p = sphere.eval(Interval::from_f64(uu), Interval::from_f64(vv));
                let res = (p - center).norm_squared() - r.get().powi(2);
                assert!(contains(res, 0.0), "sphere residual at ({uu}, {vv})");
                assert!(res.hi() - res.lo() < 1e-12);
            }

            let cyl = named("cylinder");
            let (origin, axis, r) = match cyl {
                Surface::Cylinder { frame, radius, .. } => {
                    let (origin, axis) = (frame.origin(), frame.axis());
                    (origin, axis, radius)
                }
                _ => panic!("fixture order"),
            };
            for (uu, vv) in [(0.0, 0.0), (2.9, -4.0), (-11.0, 7.5)] {
                let p = cyl.eval(Interval::from_f64(uu), Interval::from_f64(vv));
                let d = p - origin;
                let rho2 = d.norm_squared() - d.dot(axis).powi(2);
                let res = rho2 - r.get().powi(2);
                assert!(contains(res, 0.0), "cylinder residual at ({uu}, {vv})");
            }
        }

        /// The plane evaluator is exact-ops only, so the f64 evaluation
        /// is contained in the interval evaluation.
        #[test]
        fn plane_encloses_f64_evaluation() {
            let p = all_surfaces()[0].1.clone();
            let pi_ = p.fixture_at(geom_core::lift::Embed);
            for (uu, vv) in [(0.0, 0.0), (1.75, -3.5), (1234.5, 0.125)] {
                let q = p.eval(uu, vv);
                let qi = pi_.eval(Interval::from_f64(uu), Interval::from_f64(vv));
                assert!(contains(qi.x, q.x) && contains(qi.y, q.y) && contains(qi.z, q.z));
            }
        }

        /// An input box maps to an output box containing the images of
        /// sampled inner parameters — enclosure containment through a
        /// genuinely wide box (inclusion monotonicity at the evaluator
        /// level; f64 sample images are asserted against a box widened
        /// by the box arithmetic itself, using exact-op variants only).
        #[test]
        fn wide_boxes_enclose_sampled_images() {
            let p = all_surfaces()[0].1.clone(); // plane: exact ops, assertable
            let pi_ = p.fixture_at(geom_core::lift::Embed);
            let ub = Interval::from_bounds(-1.0, 2.0);
            let vb = Interval::from_bounds(0.5, 0.75);
            let img = pi_.eval(ub, vb);
            for uu in [-1.0, -0.3, 0.9, 2.0] {
                for vv in [0.5, 0.6, 0.75] {
                    let q = p.eval(uu, vv);
                    assert!(
                        contains(img.x, q.x) && contains(img.y, q.y) && contains(img.z, q.z),
                        "sample ({uu}, {vv}) escapes the box image"
                    );
                }
            }
        }

        /// The interval half of the payload-lift row: a described NURBS
        /// lifts as its payload, and the lifted enclosure brackets the
        /// source's f64 evaluation at every sampled parameter pair.
        #[test]
        fn described_nurbs_lifts_as_its_payload_at_interval() {
            let s = super::arch_sheet_nurbs();
            let si = s.fixture_at(geom_core::lift::Embed);
            for (u, v) in [(0.0, 0.0), (0.3, 0.6), (0.5, 0.5), (0.8, 0.1), (1.0, 1.0)] {
                let p = si.eval(Interval::from_f64(u), Interval::from_f64(v));
                let q = s.eval(u, v);
                for (name, enclosure, source) in [("x", p.x, q.x), ("y", p.y, q.y), ("z", p.z, q.z)]
                {
                    assert!(
                        contains(enclosure, source),
                        "(u, v) = ({u}, {v}): lifted {name} = [{}, {}] must contain source {source}",
                        enclosure.lo(),
                        enclosure.hi()
                    );
                    assert!(
                        enclosure.hi() - enclosure.lo() < 1e-12,
                        "(u, v) = ({u}, {v}): {name} too wide"
                    );
                }
            }
            assert!(
                matches!(&si, Surface::Nurbs(_)),
                "a NURBS lifts as its payload"
            );
        }

        /// The interval half of the structure row: knot vectors and
        /// weights verbatim, and the lifted enclosure brackets the
        /// source at every knot-value / span-midpoint pair. The width
        /// bound is a FIXTURE PIN (this net, these weights), not a
        /// degradation guard: it measures the evaluator's cancellation
        /// under extreme weights, not width the lift adds (none).
        #[test]
        fn knotted_nurbs_lift_carries_structure_verbatim_at_interval() {
            let s = super::knotted_sheet();
            let Surface::Nurbs(source) = &s else {
                panic!("fixture is a NURBS");
            };
            let si = s.fixture_at(geom_core::lift::Embed);
            let Surface::Nurbs(lifted) = &si else {
                panic!("a described NURBS lifted to another variant");
            };
            assert_eq!(
                lifted.knots_u_f64_interim(),
                source.knots_u_f64_interim(),
                "u-knots must be carried verbatim"
            );
            assert_eq!(
                lifted.knots_v_f64_interim(),
                source.knots_v_f64_interim(),
                "v-knots must be carried verbatim"
            );
            assert_eq!(
                lifted.point_weights(),
                source.point_weights(),
                "the weights\' value channel must be carried verbatim"
            );
            for u in super::knot_and_span_params(source.knots_u_f64_interim()) {
                for v in super::knot_and_span_params(source.knots_v_f64_interim()) {
                    let p = si.eval(Interval::from_f64(u), Interval::from_f64(v));
                    let q = s.eval(u, v);
                    for (name, enclosure, source) in
                        [("x", p.x, q.x), ("y", p.y, q.y), ("z", p.z, q.z)]
                    {
                        assert!(
                            contains(enclosure, source),
                            "(u, v) = ({u}, {v}): lifted {name} = [{}, {}] must contain {source}",
                            enclosure.lo(),
                            enclosure.hi()
                        );
                        assert!(
                            enclosure.hi() - enclosure.lo() <= 1e-8 * (1.0 + source.abs()),
                            "(u, v) = ({u}, {v}): {name} width {} (fixture pin)",
                            enclosure.hi() - enclosure.lo()
                        );
                    }
                }
            }
        }

        /// NaI in → NaI out.
        #[test]
        fn poison_propagates_at_interval() {
            let si = all_surfaces()[1].1.fixture_at(geom_core::lift::Embed);
            let p = si.eval(Interval::from_f64(f64::NAN), Interval::zero());
            assert!(p.x.is_poison() && p.y.is_poison() && p.z.is_poison());
        }
    }

    /// **The apex's one home is total on the accepted range**: a lemon
    /// and an apple read `cos v* = −R/r` and height `r·sin v*`; a horn,
    /// and one a hair past `R = r` that the mint accepts in band,
    /// both close at the centre with `v* = π`, finite.
    #[test]
    fn a_sheet_apex_is_finite_on_every_accepted_sheet() {
        for (major, minor) in [(-0.3, 0.5), (0.4, 1.0)] {
            let apex = sheet_apex(major, minor);
            assert!((apex.v.cos() + major / minor).abs() <= 1e-15, "R = {major}");
            assert!(
                (apex.height - minor * apex.v.sin()).abs() <= 1e-15,
                "R = {major}"
            );
        }
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        for major in [1.0, 1.0 + 0.25 * band.zero()] {
            assert!(SpindleSheet::given(major, 1.0, band).is_ok(), "R = {major}");
            assert_eq!(
                sheet_apex(major, 1.0),
                SheetApex {
                    height: 0.0,
                    v: core::f64::consts::PI
                },
                "R = {major}"
            );
        }
    }

    /// **A witness's radii are walked as held**: a cylinder's and a
    /// sphere's radius, a torus's ring, a spindle's sheet, a spheroid's
    /// radii and an elliptic cylinder's semi-axes were decided where the surface was minted, so the
    /// datum walk hands them out as numbers no reader checks again
    /// ([`DatumValue::Held`]); tier 3's check 1 reads only a `Scalar`.
    /// The frame's entries are walked as before.
    ///
    /// Mutant: any one of the ten radii walked as a `Scalar` again.
    #[test]
    fn a_witnesss_radii_are_walked_as_held() {
        let tol = geom_core::Tol::witness();
        let frame = || Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let surfaces = [
            Surface::Cylinder {
                frame: frame(),
                radius: Radius::fixture(0.5, tol),
            },
            Surface::Sphere {
                frame: frame(),
                radius: Radius::fixture(0.5, tol),
            },
            Surface::Torus {
                frame: frame(),
                ring: RingTorus::fixture(2.0, 0.5, tol),
            },
            Surface::Spindle {
                frame: frame(),
                sheet: SpindleSheet::fixture(-0.5, 1.0, tol),
            },
            Surface::Spheroid {
                frame: frame(),
                radii: SpheroidRadii::fixture(0.5, 1.0, tol),
            },
            Surface::EllipticCylinder {
                frame: frame(),
                section: SectionAxes::fixture(0.5, 1.0, tol),
            },
        ];
        for surface in &surfaces {
            let SurfaceData::Analytic(data) = surface.data() else {
                panic!("{:?} is analytic", surface.kind());
            };
            let mut radii = 0;
            for (datum, value) in data {
                let radius = matches!(
                    datum,
                    SurfaceDatum::Radius
                        | SurfaceDatum::MajorRadius
                        | SurfaceDatum::MinorRadius
                        | SurfaceDatum::EquatorialRadius
                        | SurfaceDatum::PolarRadius
                        | SurfaceDatum::SemiU
                        | SurfaceDatum::SemiV
                );
                let held = matches!(value, DatumValue::Held(_));
                assert_eq!(held, radius, "{:?}'s {datum:?}", surface.kind());
                radii += usize::from(radius);
            }
            let want = match surface.kind() {
                SurfaceKind::Cylinder | SurfaceKind::Sphere => 1,
                _ => 2,
            };
            assert_eq!(radii, want, "{:?} walks its radii", surface.kind());
        }
        let band = Band::linear(tol).unwrap();
        let spiric = crate::Curve3::spiric(
            Point3::origin(),
            Vec3::unit_z(),
            Vec3::unit_x(),
            RingTorus::fixture(2.0, 0.5, tol),
            0.3,
            band,
        )
        .expect("two ovals");
        let crate::CurveData::Analytic(data) = spiric.data() else {
            panic!("a spiric is analytic");
        };
        let walked: Vec<_> = data
            .into_iter()
            .map(|(datum, value)| (datum, matches!(value, DatumValue::Held(_))))
            .collect();
        let mut radii = 0;
        for (datum, held) in walked {
            let ring = matches!(
                datum,
                crate::CurveDatum::MajorRadius | crate::CurveDatum::MinorRadius
            );
            assert_eq!(held, ring, "the spiric's {datum:?}");
            radii += usize::from(ring);
        }
        assert_eq!(radii, 2, "the spiric walks its ring's two radii");
    }

    /// **The spine token decides the ring half on its band**: P3's margin
    /// `r − r²/s` can clear the band at `f64` where `s − r` does not (they
    /// share a zero, not a value). At `r = 1.8387531069110892`,
    /// `s = 1.8387531169110891` the margin reads `Positive` on the
    /// default band and `s − r ≈ 9.99999994e-9` lands in its escalation,
    /// so no token is minted: the ring half escalates under the ring's row,
    /// as [`RingTorus::new`] refuses the same pair. At `Interval` the
    /// margin's own enclosure straddles the band's edge, so P3 escalates
    /// first and no token is minted there either. A spine clear of the
    /// band mints its token.
    ///
    /// Mutant: the mint without its ring decision hands out the token.
    #[test]
    fn the_spine_token_decides_its_ring_half() {
        // The reviewers' pair is the default band's (zero `1e-9`,
        // escalation `1e-8`), stated here whatever the run's ε.
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (r, s) = (1.8387531069110892_f64, 1.8387531169110891_f64);
        let p3 = |m: f64| m - m.powi(2) * (1.0 / s);
        assert!(
            p3(r) >= band.escalate(),
            "the premise: P3's margin clears the band"
        );
        assert!(
            s - r < band.escalate(),
            "the premise: the ring half does not"
        );
        let ring_refuses = |got: Result<SpineRegular<f64>, SpineMiss<f64>>| match got {
            Err(SpineMiss::Ring {
                verdict: Err(cause),
                ..
            }) => cause.predicate == crate::rows::RingConvention::Ring.erased(),
            _ => false,
        };
        let got = SpineRegular::regular_as(
            geom_core::test_support::StandIn::Reading,
            s,
            geom_core::Size::fixture(r),
            band,
        );
        assert!(ring_refuses(got), "f64: the ring half escalates");
        assert!(
            RingTorus::new(s, r, band).is_err(),
            "the ring's own mint refuses the same pair"
        );
        let iv = geom_core::Interval::from_f64;
        let at_interval = SpineRegular::regular_as(
            geom_core::test_support::StandIn::Reading,
            iv(s),
            geom_core::Size::fixture(iv(r)),
            band,
        );
        assert!(
            matches!(
                at_interval,
                Err(SpineMiss::Folds {
                    verdict: Err(_),
                    ..
                })
            ),
            "Interval: P3 itself escalates: {at_interval:?}"
        );
        assert!(
            SpineRegular::regular_as(
                geom_core::test_support::StandIn::Reading,
                1.9,
                geom_core::Size::fixture(r),
                band
            )
            .is_ok(),
            "a spine clear of the band mints its token"
        );
    }

    /// **A spindle a hair past the ring refuses without a false
    /// tolerance offer.** `R − r ≈ −5e-10` decides zero on the negative
    /// side of `RingConvention::Ring`, which passes only a positive
    /// margin: every smaller tolerance decides it negative, so the
    /// refusal says so rather than offering one. A ring a hair inside
    /// the convention, the same distance on the positive side, keeps
    /// its offer, and the tolerance it names decides the convention.
    #[test]
    fn a_ring_convention_zero_on_the_spindle_side_offers_no_tolerance() {
        let refused = |major: f64, minor: f64, band: Band| match RingTorus::new(major, minor, band)
        {
            Err(super::NotARingTorus::NotARing(not)) => not.escalation(band).to_string(),
            got => panic!("refused on the band: {got:?}"),
        };
        let band = Band::new(1e-9, 1e-8).unwrap();
        let spindle = refused(1.0, 1.0 + 5e-10, band);
        assert!(!spindle.contains("tighten"), "{spindle}");
        assert!(
            spindle.contains("a reading with no size on the side this decision accepts"),
            "{spindle}"
        );
        let ring = refused(1.0 + 5e-10, 1.0, band);
        assert!(ring.contains("tighten the tolerance below"), "{ring}");
        let offered = Band::new(1e-11, 1e-10).unwrap();
        assert!(
            RingTorus::new(1.0 + 5e-10, 1.0, offered).is_ok(),
            "the offered tolerance decides the ring"
        );
    }
}
