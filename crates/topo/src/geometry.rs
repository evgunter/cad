//! Geometry-arena element types — the only `T`-carrying storage in a
//! [`Body`](crate::Body).
//!
//! The genericity boundary (Q1 in `docs/DESIGN.md`) runs exactly here:
//! topology entities ([`crate::entity`]) are scalar-free, and everything
//! scalar-valued lives in three arenas keyed by [`PointKey`],
//! [`CurveKey`], and [`SurfaceKey`]. An interval replay materializes a
//! `Body<Interval>` with **identical topology keys** and interval-valued
//! geometry — topology never branches on the scalar type.
//!
//! # The real element types (M2 PR 3 — the M0 placeholders retired)
//!
//! - **Points**: `geom_core::Point3<T>` (real since M0).
//! - **Curves**: [`geom_brep::EdgeCurve<T>`] — D2's intensional
//!   [`geom_brep::EdgeDescription`] description plus its certified
//!   `geom::Curve3` carrier cache and certification record
//!   (D4 ¶2). Constructible only through certification
//!   (`EdgeCurve::certify`), so an uncertified carrier can never enter
//!   the arena; the Euler operators run that gate at attachment and the
//!   tier-3 validator re-runs it at rest.
//! - **Surfaces**: [`SurfaceSlot<T>`] — a described `geom::Surface<T>`
//!   (D3's closed analytic enum, a spline, or an approximating surface
//!   with its certificate) or **pending**. A face's
//!   surface arrives from its construction (operator surface
//!   parameters, [`crate::construction::FaceSurface`]; a sweep's planes
//!   are its stations' frames) or, for `mvfs`'s seed face and the faces
//!   minted from it, is pending: the face exists and waits for the
//!   description a describing door gives it. A pending slot is legal
//!   mid-construction and refused by the tier-3 validator at rest.
//!   Every door that hands a surface to geometry refuses it with
//!   [`SurfaceMiss::Pending`], so geometry is never handed one.
//!
//! The key types are **defined in `geom-brep`** (its descriptions
//! reference surfaces by arena key — see `geom_brep::keys` for the
//! layering rationale) and re-exported here unchanged; a key's
//! [stale/foreign semantics](crate::body#key-validity-stale-vs-foreign)
//! and its [lineage scoping](crate::Body) are documented with the arena.

pub use geom_brep::{CurveKey, PointKey, SurfaceKey, SurfaceMiss};

use std::sync::Arc;

use geom::{
    ApproxSurface, ApproxWindow, FitCertificate, NurbsSurface, OffsetClassification,
    ScrewCertificate, Surface, SurfaceDescription, SurfaceSpec,
};
use geom_core::Real;

/// **An approximating surface's certificate as the scalar holds a
/// record** ([`Real::Carries`]): the certificate where the scalar
/// certifies, and at a dual nothing, by type (DUAL-DESIGN DL3).
///
/// ```compile_fail,E0308
/// fn held(c: geom::FitCertificate) -> topo::HeldOffset<geom_core::Dual64> {
///     c
/// }
/// ```
///
/// and the same holds one at a certifying scalar:
///
/// ```
/// fn held(c: geom::FitCertificate) -> topo::HeldOffset<f64> {
///     c
/// }
/// ```
pub type HeldOffset<T> = <T as Real>::Carries<FitCertificate>;

/// **A screw wall's certificate as the scalar holds a record**, as
/// [`HeldOffset`] is an offset's.
pub type HeldScrew<T> = <T as Real>::Carries<ScrewCertificate>;

/// **A body's surface slot**: the surface a face is a region of, or
/// pending. A pending slot is the state of a face a construction has
/// minted before it says which surface the face lies on (`mvfs`'s seed
/// face, the faces split from it, a sweep's transient disc); a
/// describing door moves the face onto a described slot. Geometry is
/// only ever handed a described surface: the doors that resolve a slot
/// for it refuse a pending one with [`SurfaceMiss::Pending`].
///
/// **An approximating surface sits on a slot with its certificate**
/// (DESIGN `[surfaces]`, OFFSET-DESIGN O2): the certificate is a fact
/// the body holds about the face, as an edge's sits on its record. The
/// slot's cases are private, and three doors put a surface on one:
/// [`SurfaceSlot::certify`] and [`SurfaceSlot::certify_screw`] run the
/// kernel's certifier of an offset's and of a screw's fit on a spec, [`SurfaceSlot::carried`] carries a slot under an isometry, and
/// [`SurfaceSlot::plain`] takes any other surface and refuses the
/// approximating kind. So no slot holds an approximating surface
/// without a certificate the kernel derived or a door carried:
///
/// ```compile_fail,E0277
/// fn slot(s: geom::Surface<f64>) -> topo::SurfaceSlot<f64> {
///     s.into()
/// }
/// ```
///
/// ```compile_fail,E0599
/// fn slot(s: geom::Surface<f64>) -> topo::SurfaceSlot<f64> {
///     topo::SurfaceSlot::Described(s)
/// }
/// ```
///
/// **The certificate keeps its support**: the surface it was derived
/// on, and where its verdict was decided. A carry keeps that support
/// while it moves the surface, and keeps the surface itself where the
/// map leaves it bit-identical, so a clone or a carry by the identity
/// is read like the slot it came from, and the finish reads the
/// certificate where the slot's surface is its support and derives it
/// wherever not (O5, [`SurfaceSlot::offset`]).
#[derive(Clone, Debug)]
pub struct SurfaceSlot<T: Real>(Option<Described<T>>);

/// **A described slot**: the plain or approximating case, never
/// pending. A door that mints a described slot (the offset mint) hands
/// this back, so its holder reads the surface with no pending arm.
#[derive(Clone, Debug)]
pub(crate) struct Described<T: Real>(Kind<T>);

#[derive(Clone, Debug)]
enum Kind<T: Real> {
    /// Never an approximating surface: [`SurfaceSlot::plain`] is its
    /// door.
    Plain(Surface<T>),
    Approx(Certified<T>),
}

#[derive(Clone, Debug)]
struct Certified<T: Real> {
    /// The slot's approximating surface.
    image: Arc<ApproxSurface<T>>,
    /// `Surface::Approx(image)`, the described surface a reader
    /// borrows; written only by [`Certified::on`].
    surface: Surface<T>,
    held: Held<T>,
    /// The surface `held` was derived on.
    support: Arc<ApproxSurface<T>>,
}

/// The certificate of a slot, one kind for each kind of description,
/// beside where its verdict was decided: the rest of its support.
#[derive(Clone, Debug)]
enum Held<T: Real> {
    Offset(HeldOffset<T>, OffsetClassification),
    /// The target, in metres: a screw's certificate meets no band.
    Screw(HeldScrew<T>, f64),
}

impl<T: Real> Certified<T> {
    /// This certificate carried onto `moved`, with the support it was
    /// derived on; where `moved` is this slot's surface by value, the slot
    /// keeps the surface it has.
    fn onto(&self, moved: ApproxSurface<T>) -> Self {
        let image = if moved.same_values(&self.image, Real::same_value) {
            Arc::clone(&self.image)
        } else {
            Arc::new(moved)
        };
        Self::on(image, self.held.clone(), Arc::clone(&self.support))
    }

    /// The slot on `image`, holding `held` with its support.
    fn on(image: Arc<ApproxSurface<T>>, held: Held<T>, support: Arc<ApproxSurface<T>>) -> Self {
        Self {
            surface: Surface::Approx(Arc::clone(&image)),
            image,
            held,
            support,
        }
    }
}

/// [`SurfaceSlot::plain`]'s refusal: an approximating surface reaches a
/// slot only with its certificate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UncertifiedApprox;

impl core::fmt::Display for UncertifiedApprox {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(
            "an approximating surface reaches a face only through a door that certifies \
             or carries its certificate",
        )
    }
}

/// **How the finish has an approximating slot's certificate** (O5):
/// read where the slot's surface is the surface the certificate was
/// derived on, derived where a door moved it.
#[derive(Debug)]
pub enum ApproxRead<'a, T: Real> {
    /// The support is the slot's surface: where the certificate's
    /// verdict was decided, which a reader whose run decides elsewhere
    /// does not read, and the surface it derives on then.
    Read(OffsetClassification, &'a ApproxSurface<T>),
    /// The support moved: the surface to derive a certificate on.
    Derive(&'a ApproxSurface<T>),
}

/// **How the finish has a screw wall's certificate** ([`ApproxRead`]):
/// the wall, and the target that the certificate was decided at where it
/// was derived on this very wall, `None` where a door moved the wall and
/// it is derived again.
#[derive(Debug)]
pub struct ScrewWallRead<'a, T: Real> {
    /// The wall.
    pub wall: &'a ApproxSurface<T>,
    /// The target of the certificate that is read, in metres.
    pub at: Option<f64>,
}

impl<T: Real> Described<T> {
    /// The plain door ([`SurfaceSlot::plain`]).
    pub(crate) fn plain(surface: Surface<T>) -> Result<Self, UncertifiedApprox> {
        match surface {
            Surface::Approx(_) => Err(UncertifiedApprox),
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone(_)
            | Surface::Sphere { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_) => Ok(Self(Kind::Plain(surface))),
        }
    }

    /// [`SurfaceSlot::certify`] by a certifier the crate names, at a
    /// scalar a pass holds its lane at: the offset mint's (which names a
    /// limb's refusal as the mint's) and a copy-out's earning.
    pub(crate) fn certify_by<E>(
        spec: SurfaceSpec<T>,
        certifier: impl FnOnce(
            &SurfaceDescription<T>,
            &NurbsSurface<T>,
            ApproxWindow,
        ) -> Result<(HeldOffset<T>, OffsetClassification), E>,
    ) -> Result<Self, E> {
        let (held, classified) = certifier(&spec.description, &spec.fit, spec.window)?;
        Ok(Self::holding(spec, Held::Offset(held, classified)))
    }

    /// The slot on the surface of `spec`, holding `held` as derived on it.
    fn holding(spec: SurfaceSpec<T>, held: Held<T>) -> Self {
        let support = Arc::new(ApproxSurface::new(spec));
        Self(Kind::Approx(Certified::on(
            Arc::clone(&support),
            held,
            support,
        )))
    }

    /// The described surface.
    pub(crate) fn surface(&self) -> &Surface<T> {
        match &self.0 {
            Kind::Plain(s) | Kind::Approx(Certified { surface: s, .. }) => s,
        }
    }

    fn carried(&self, iso: &crate::Isometry<T>) -> Result<Self, crate::TransformError> {
        Ok(Self(match &self.0 {
            Kind::Plain(s) => Kind::Plain(crate::transform::map_surface_under(iso, s)?),
            Kind::Approx(c) => {
                Kind::Approx(c.onto(crate::transform::map_approx_under(iso, &c.image)))
            }
        }))
    }
}

impl<T: Real> SurfaceSlot<T> {
    /// A pending slot.
    #[must_use]
    pub fn pending() -> Self {
        Self(None)
    }

    /// The slot holding `described`.
    pub(crate) fn of(described: Described<T>) -> Self {
        Self(Some(described))
    }

    /// **The plain door**: a slot on `surface`, which is not an
    /// approximating one.
    ///
    /// # Errors
    ///
    /// [`UncertifiedApprox`] for a [`Surface::Approx`]: its door is
    /// [`SurfaceSlot::certify`] or [`SurfaceSlot::carried`].
    pub fn plain(surface: Surface<T>) -> Result<Self, UncertifiedApprox> {
        Described::plain(surface).map(Self::of)
    }

    /// [`Described::certify_by`], as a slot.
    pub(crate) fn certify_by<E>(
        spec: SurfaceSpec<T>,
        certifier: impl FnOnce(
            &SurfaceDescription<T>,
            &NurbsSurface<T>,
            ApproxWindow,
        ) -> Result<(HeldOffset<T>, OffsetClassification), E>,
    ) -> Result<Self, E> {
        Described::certify_by(spec, certifier).map(Self::of)
    }

    /// **A test's certifying door, which forges**: the slot holds
    /// whatever `certifier` returns, as if the kernel had derived it on
    /// the slot's own surface, so a finish reads it there. A row's way
    /// to state a certificate derived at a chosen target, or decided at
    /// another band.
    ///
    /// # Errors
    ///
    /// Whatever `certifier` returns.
    #[cfg(any(test, feature = "test-support"))]
    pub fn forged_for_tests<E>(
        spec: SurfaceSpec<T>,
        certifier: impl FnOnce(
            &SurfaceDescription<T>,
            &NurbsSurface<T>,
            ApproxWindow,
        ) -> Result<(HeldOffset<T>, OffsetClassification), E>,
    ) -> Result<Self, E> {
        Self::certify_by(spec, certifier)
    }

    /// **A test's stale certificate, which forges**: a slot on the
    /// surface `spec` describes, holding `held` with a support that is
    /// not that surface, as a door that moved the surface would leave
    /// it, so a finish derives. A row's plant: a certificate that says
    /// nothing true of the surface it sits beside.
    #[cfg(any(test, feature = "test-support"))]
    pub fn stale_for_tests(
        spec: SurfaceSpec<T>,
        held: HeldOffset<T>,
        classified: OffsetClassification,
    ) -> Self {
        let support = Arc::new(ApproxSurface::new(spec.clone()));
        Self::of(Described(Kind::Approx(Certified::on(
            Arc::new(ApproxSurface::new(spec)),
            Held::Offset(held, classified),
            support,
        ))))
    }

    /// **The carrying door**: this slot under `iso`, its surface mapped
    /// and its certificate carried with the support it was derived on.
    /// Where the map leaves the surface bit-identical (the identity) the
    /// slot keeps its surface, so the finish reads the certificate as it
    /// would the slot's; wherever the map moved it, the finish derives.
    /// The carry inherits the record's rounding-scale under-claim
    /// (`work/`'s
    /// `a-plain-build-carries-certificates-that-claim-less-than-the-record-as-it-stands-earns`).
    ///
    /// # Errors
    ///
    /// The map's refusal ([`crate::transform::map_surface_under`]).
    pub fn carried(&self, iso: &crate::Isometry<T>) -> Result<Self, crate::TransformError> {
        match &self.0 {
            None => Ok(Self(None)),
            Some(d) => d.carried(iso).map(Self::of),
        }
    }

    /// **The surface this slot describes with its blend's supports
    /// restated by `restate`**, asked of each by its place: `Some` hands
    /// back a support restated, `None` keeps it. The band's fit and window
    /// are kept. `None` where the slot holds no blend's band or no support
    /// changed.
    pub(crate) fn spec_with_supports(
        &self,
        restate: impl Fn(usize, &geom::BlendSupport<T>) -> Option<geom::BlendSupport<T>>,
    ) -> Option<SurfaceSpec<T>> {
        let mut spec = self.certified()?.image.spec();
        let SurfaceDescription::Blend(blend) = &mut spec.description else {
            return None;
        };
        let restated = [0, 1].map(|i| restate(i, &blend.supports[i]));
        if restated.iter().all(Option::is_none) {
            return None;
        }
        let blend = Arc::make_mut(blend);
        for (support, restated) in blend.supports.iter_mut().zip(restated) {
            if let Some(restated) = restated {
                *support = restated;
            }
        }
        Some(spec)
    }

    /// **This slot with its blend's supports restated by `restate`**, each
    /// the same surface under another chart ([`Self::spec_with_supports`]).
    /// The band is the same band, and its certificate is carried with the
    /// support it was derived on, so the finish derives it again on the
    /// restated description.
    pub(crate) fn with_supports_restated(
        &self,
        restate: impl Fn(&geom::BlendSupport<T>) -> Option<geom::BlendSupport<T>>,
    ) -> Option<Self> {
        let moved = ApproxSurface::new(self.spec_with_supports(|_, support| restate(support))?);
        Some(Self::of(Described(Kind::Approx(
            self.certified()?.onto(moved),
        ))))
    }

    /// The described surface, or [`SurfaceMiss::Pending`].
    ///
    /// # Errors
    ///
    /// [`SurfaceMiss::Pending`] for a pending slot.
    pub fn described(&self) -> Result<&Surface<T>, SurfaceMiss> {
        self.0
            .as_ref()
            .map(Described::surface)
            .ok_or(SurfaceMiss::Pending)
    }

    fn certified(&self) -> Option<&Certified<T>> {
        match &self.0 {
            Some(Described(Kind::Approx(c))) => Some(c),
            Some(Described(Kind::Plain(_))) | None => None,
        }
    }

    /// The certificate an approximating slot holds, as the scalar holds
    /// it, `None` for one that is no offset: what a reader reports. The finish reads it through
    /// [`SurfaceSlot::offset`], by its support.
    pub fn certificate(&self) -> Option<&HeldOffset<T>> {
        self.held_offset().map(|(held, _)| held)
    }

    /// Where an offset slot's certificate was decided.
    pub fn classified(&self) -> Option<OffsetClassification> {
        self.held_offset().map(|(_, classified)| classified)
    }

    fn held_offset(&self) -> Option<(&HeldOffset<T>, OffsetClassification)> {
        match &self.certified()?.held {
            Held::Offset(held, classified) => Some((held, *classified)),
            Held::Screw(..) => None,
        }
    }

    /// The certificate that a screw wall's slot holds, as the scalar holds
    /// it. The finish reads it through [`SurfaceSlot::screw`].
    pub fn screw_certificate(&self) -> Option<&HeldScrew<T>> {
        match &self.certified()?.held {
            Held::Screw(held, _) => Some(held),
            Held::Offset(..) => None,
        }
    }

    /// A plain slot's surface, mutably: a test's restatement in place.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn plain_mut_for_tests(&mut self) -> Option<&mut Surface<T>> {
        match &mut self.0 {
            Some(Described(Kind::Plain(s))) => Some(s),
            Some(Described(Kind::Approx(_))) | None => None,
        }
    }

    /// Whether the slot is pending.
    pub fn is_pending(&self) -> bool {
        self.0.is_none()
    }

    /// **An approximating slot's certificate as the finish has it**
    /// (O5): [`ApproxRead::Read`] where the slot's surface is the
    /// surface its certificate was derived on, and
    /// [`ApproxRead::Derive`] wherever it is not. `None` for any other
    /// slot.
    ///
    /// "The surface it was derived on" is the same allocation, which
    /// at `f64` and `Interval` is the whole of the compare. The offset's
    /// distance or the blend's length is read again by [`Real::same_value`] so that a scalar
    /// answering `false` there (`Sym`, `Probe`, whose derivations are
    /// their record) reads nothing and derives every time.
    pub fn offset(&self) -> Option<ApproxRead<'_, T>> {
        let c = self.certified()?;
        let now = &c.image;
        let distance = |a: &ApproxSurface<T>| match a.description() {
            SurfaceDescription::Offset { d, .. } => Some(*d),
            SurfaceDescription::Blend(blend) => Some(blend.length),
            SurfaceDescription::Screw(_) => None,
        };
        let Held::Offset(_, classified) = c.held else {
            return None;
        };
        let same = match (distance(now), distance(&c.support)) {
            (Some(a), Some(b)) => a.same_value(b),
            _ => false,
        };
        Some(if Arc::ptr_eq(now, &c.support) && same {
            ApproxRead::Read(classified, now)
        } else {
            ApproxRead::Derive(now)
        })
    }

    /// **A screw wall's certificate as the finish has it**: read where the
    /// wall is the one it was derived on, and derived again wherever it is
    /// not, as [`SurfaceSlot::offset`] says for an offset. `None` for a
    /// slot that holds no screw's wall.
    pub fn screw(&self) -> Option<ScrewWallRead<'_, T>> {
        let c = self.certified()?;
        let Held::Screw(_, at) = c.held else {
            return None;
        };
        let motion = |a: &ApproxSurface<T>| a.screw().map(|s| (s.screw.climb, s.rise));
        let same = match (motion(&c.image), motion(&c.support)) {
            (Some(a), Some(b)) => a.0.same_value(b.0) && a.1.same_value(b.1),
            _ => false,
        };
        Some(ScrewWallRead {
            wall: &c.image,
            at: (Arc::ptr_eq(&c.image, &c.support) && same).then_some(at),
        })
    }

    /// **The certifying door of a screw's wall**: the wall that `spec`
    /// describes, with the certificate that `lane` derives on it at the
    /// run's ε.
    ///
    /// # Errors
    ///
    /// The certificate's refusal ([`geom_brep::certify_screw`]).
    pub fn certify_screw(
        spec: SurfaceSpec<T>,
        lane: geom_brep::ScrewLane<T>,
        tol: geom_core::Tol,
    ) -> Result<Self, geom_brep::ScrewFitError> {
        let held = lane.held(&spec.description, &spec.fit, spec.window, tol)?;
        Ok(Self::of(Described::holding(
            spec,
            Held::Screw(held, tol.eps()),
        )))
    }
}

impl<T: geom_core::Certifies> SurfaceSlot<T> {
    /// **The certifying door**: the approximating surface `spec`
    /// describes, with the certificate the kernel's offset fit
    /// (`lane`) derives on its triple at the run's ε, held as the
    /// scalar holds a record, beside where it was decided.
    ///
    /// # Errors
    ///
    /// The fit's refusal ([`geom_brep::OffsetFitLane::remap`]).
    pub fn certify(
        spec: SurfaceSpec<T>,
        lane: geom_brep::OffsetFitLane<T>,
        tol: geom_core::Tol,
    ) -> Result<Self, geom_brep::OffsetFitError> {
        Self::certify_by(spec, |description, fit, window| {
            lane.remap(description, fit, window, tol)
        })
    }
}

impl<T: Real> SurfaceSlot<T> {
    /// [`Self::certify`] for a pass that runs at every scalar and holds
    /// `lane` as its scalar does; `None` where the scalar has no fit.
    ///
    /// # Errors
    ///
    /// As [`Self::certify`]'s, inside the `Some`.
    pub fn certify_where_held(
        spec: SurfaceSpec<T>,
        lane: Option<impl geom_brep::OffsetFitLaneOf<T>>,
        tol: geom_core::Tol,
    ) -> Option<Result<Self, geom_brep::OffsetFitError>> {
        let lane = lane?;
        Some(Self::certify_by(spec, |description, fit, window| {
            lane.remap(description, fit, window, tol)
        }))
    }
}

/// **A resolved face's one surface miss**: its slot is pending. A read
/// through a face the body resolved ([`crate::live::FaceView::surface`])
/// cannot meet a stale surface key — a dangling link panics (D2 row 4)
/// — so this is the whole of what it refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pending;

impl From<Pending> for SurfaceMiss {
    fn from(Pending: Pending) -> Self {
        SurfaceMiss::Pending
    }
}
