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
    ApproxSurface, ApproxWindow, NurbsSurface, OffsetCertificate, OffsetClassification, Surface,
    SurfaceDescription, SurfaceSpec,
};
use geom_core::Real;

/// **An approximating surface's certificate as the scalar holds a
/// record** ([`Real::Carries`]): the certificate where the scalar
/// certifies, and at a dual nothing, by type (DUAL-DESIGN DL3).
///
/// ```compile_fail,E0308
/// fn held(c: geom::OffsetCertificate) -> topo::HeldOffset<geom_core::Dual64> {
///     c
/// }
/// ```
///
/// and the same holds one at a certifying scalar:
///
/// ```
/// fn held(c: geom::OffsetCertificate) -> topo::HeldOffset<f64> {
///     c
/// }
/// ```
pub type HeldOffset<T> = <T as Real>::Carries<OffsetCertificate>;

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
/// [`SurfaceSlot::certify`] runs a certifier on a spec,
/// [`SurfaceSlot::carried`] carries a slot under an isometry, and
/// [`SurfaceSlot::plain`] takes any other surface and refuses the
/// approximating kind. A clone is the carry under the identity. So no
/// slot holds an approximating surface without a certificate a door
/// derived or carried:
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
/// **The certificate keeps its support** — the surface it was derived
/// on — and a carry keeps that support while it moves the surface, so
/// the finish reads the certificate where the slot's surface is that
/// support and derives it wherever it is not (O5,
/// [`SurfaceSlot::offset`]).
#[derive(Clone, Debug)]
pub struct SurfaceSlot<T: Real>(Case<T>);

#[derive(Clone, Debug)]
enum Case<T: Real> {
    Pending,
    /// Never an approximating surface.
    Plain(Surface<T>),
    Approx(Certified<T>),
}

#[derive(Clone, Debug)]
struct Certified<T: Real> {
    /// The slot's approximating surface.
    image: Arc<ApproxSurface<T>>,
    /// `Surface::Approx` of `image`, the slot's described surface.
    surface: Surface<T>,
    held: HeldOffset<T>,
    /// The surface `held` was derived on.
    support: Arc<ApproxSurface<T>>,
    /// Where `held`'s verdict was decided: the rest of its support.
    classified: OffsetClassification,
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
/// read where the slot's surface is the support the certificate was
/// derived on, derived where a door moved it.
#[derive(Debug)]
pub enum ApproxRead<'a, T: Real> {
    /// The support is the slot's surface: the certificate the slot
    /// holds, where its verdict was decided, and that surface, which a
    /// reader whose run decides elsewhere derives on.
    Read(
        &'a HeldOffset<T>,
        OffsetClassification,
        &'a ApproxSurface<T>,
    ),
    /// The support moved: the surface to derive a certificate on.
    Derive(&'a ApproxSurface<T>),
}

impl<T: Real> SurfaceSlot<T> {
    /// A pending slot.
    #[must_use]
    pub fn pending() -> Self {
        Self(Case::Pending)
    }

    /// **The plain door**: a slot on `surface`, which is not an
    /// approximating one.
    ///
    /// # Errors
    ///
    /// [`UncertifiedApprox`] for a [`Surface::Approx`]: its door is
    /// [`SurfaceSlot::certify`] or [`SurfaceSlot::carried`].
    pub fn plain(surface: Surface<T>) -> Result<Self, UncertifiedApprox> {
        match surface {
            Surface::Approx(_) => Err(UncertifiedApprox),
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone { .. }
            | Surface::Sphere { .. }
            | Surface::Torus { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_) => Ok(Self(Case::Plain(surface))),
        }
    }

    /// **The certifying door**: the approximating surface `spec`
    /// describes, with the certificate `certifier` derives on its
    /// triple, held as the scalar holds a record. The certifier's
    /// refusal propagates verbatim.
    ///
    /// # Errors
    ///
    /// Whatever `certifier` returns as its error, unchanged.
    pub fn certify<E>(
        spec: SurfaceSpec<T>,
        certifier: impl FnOnce(
            &SurfaceDescription<T>,
            &NurbsSurface<T>,
            ApproxWindow,
        ) -> Result<(HeldOffset<T>, OffsetClassification), E>,
    ) -> Result<Self, E> {
        let (held, classified) = certifier(&spec.description, &spec.fit, spec.window)?;
        let support = Arc::new(ApproxSurface::new(spec));
        Ok(Self(Case::Approx(Certified {
            image: Arc::clone(&support),
            surface: Surface::Approx(Arc::clone(&support)),
            held,
            support,
            classified,
        })))
    }

    /// **The carrying door**: this slot under `iso`, its surface mapped
    /// and its certificate carried with the support it was derived on,
    /// so the finish derives it again wherever the map moved the
    /// surface. The carry inherits the record's rounding-scale
    /// under-claim (`work/`'s
    /// `a-plain-build-carries-certificates-that-claim-less-than-the-record-as-it-stands-earns`).
    ///
    /// # Errors
    ///
    /// The map's refusal ([`crate::transform::map_surface_under`]).
    pub fn carried(&self, iso: &crate::Isometry<T>) -> Result<Self, crate::TransformError> {
        let image = |s: &Surface<T>| crate::transform::map_surface_under(iso, s);
        Ok(Self(match &self.0 {
            Case::Pending => Case::Pending,
            Case::Plain(s) => Case::Plain(image(s)?),
            Case::Approx(c) => Case::Approx({
                let moved = Arc::new(crate::transform::map_approx_under(iso, &c.image));
                Certified {
                    surface: Surface::Approx(Arc::clone(&moved)),
                    image: moved,
                    held: c.held.clone(),
                    support: Arc::clone(&c.support),
                    classified: c.classified,
                }
            }),
        }))
    }

    /// The described surface, or [`SurfaceMiss::Pending`].
    ///
    /// # Errors
    ///
    /// [`SurfaceMiss::Pending`] for a pending slot.
    pub fn described(&self) -> Result<&Surface<T>, SurfaceMiss> {
        match &self.0 {
            Case::Plain(s) | Case::Approx(Certified { surface: s, .. }) => Ok(s),
            Case::Pending => Err(SurfaceMiss::Pending),
        }
    }

    /// A plain slot's surface, mutably: a test's restatement in place.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn plain_mut_for_tests(&mut self) -> Option<&mut Surface<T>> {
        match &mut self.0 {
            Case::Plain(s) => Some(s),
            Case::Pending | Case::Approx(_) => None,
        }
    }

    /// The certificate an approximating slot holds, as the scalar holds
    /// it: what a reader reports. The finish reads it through
    /// [`SurfaceSlot::offset`], by its support.
    pub fn certificate(&self) -> Option<&HeldOffset<T>> {
        match &self.0 {
            Case::Approx(c) => Some(&c.held),
            Case::Pending | Case::Plain(_) => None,
        }
    }

    /// Whether the slot is pending.
    pub fn is_pending(&self) -> bool {
        matches!(self.0, Case::Pending)
    }

    /// **An approximating slot's certificate as the finish has it**
    /// (O5): [`ApproxRead::Read`] where the slot's surface is the
    /// surface support its certificate was derived on — the same allocation,
    /// whose offset distance reads the same by [`Real::same_value`],
    /// the one knob of reading by support, so a scalar that answers
    /// `false` there derives every time — and [`ApproxRead::Derive`]
    /// wherever it is not. `None` for any other slot.
    pub fn offset(&self) -> Option<ApproxRead<'_, T>> {
        let Case::Approx(c) = &self.0 else {
            return None;
        };
        let now = &c.image;
        let distance = |a: &ApproxSurface<T>| match a.description() {
            SurfaceDescription::Offset { d, .. } => *d,
        };
        Some(
            if Arc::ptr_eq(now, &c.support) && distance(now).same_value(distance(&c.support)) {
                ApproxRead::Read(&c.held, c.classified, now)
            } else {
                ApproxRead::Derive(now)
            },
        )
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
