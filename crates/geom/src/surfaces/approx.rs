//! The approximating surface: an intensional description and a fitted
//! NURBS that stands in for it.
//!
//! The offset of a NURBS surface is not a NURBS — normalizing the chart
//! normal introduces a square root that breaks rationality — so the
//! kernel fits one and carries the *intent* alongside the fit.
//! [`ApproxSurface`] is geometry, as every other surface is: the
//! description, the fit and the window. The certificate bounding the
//! distance between fit and description ([`OffsetCertificate`]) is a
//! fact a body holds about a face, on that face's surface slot (`topo`'s
//! `SurfaceSlot`); only a door that certifies or carries one puts an
//! approximating surface on a slot (DESIGN `[surfaces]`, OFFSET-DESIGN
//! O2 and O5). Its derivation lives one crate up, in
//! `geom_brep::offset_fit`, which needs the ring/interval composite
//! machinery this crate does not carry.
//!
//! # Why the base is owned, not an arena key
//!
//! `EdgeDescription::Intersection` names its surfaces by arena key, and
//! that is the precedent this description would otherwise follow. Two
//! concrete obstructions rule it out here:
//!
//! - **Layering.** `SurfaceKey` is `geom_brep`'s, one crate above the
//!   [`Surface`](crate::Surface) enum this description is stored
//!   inside. A key-carrying description inverts the dependency.
//! - **Self-containment.** An edge description is only ever read with
//!   its body in hand (certification is a body-level pass). A surface
//!   is not: `Surface` values are cloned out of arenas and evaluated,
//!   boxed, tessellated and exported with no arena anywhere in reach —
//!   `mesh`, `step-export` and `geom`'s own evaluators all take a bare
//!   `&Surface<T>`. A keyed base would make those paths unable to read
//!   the description at all, and would leave a dangling handle behind
//!   every clone that outlives its arena.
//!
//! So the base travels as an `Arc<NurbsSurface<T>>`: shared, immutable,
//! cheap to clone, and readable wherever the surface is.
//!
//! # The base is NURBS, here
//!
//! [`SurfaceDescription::Offset`]'s base is a NURBS surface, not a
//! `Surface`. Analytic kinds are closed under offset — plane, cylinder,
//! cone, sphere and torus all mint their offset exactly through
//! `geom_brep::offset_surface` — so an analytic base never needs a fit
//! and never reaches this type. Making that structural (rather than a
//! refusal inside the fit door) is what dissolves the apex-window
//! question for an approximating surface: no cone-based description can
//! be built, so there is no apex band to window around. Mixed analytic
//! surgery is the face-replacement problem, and it lives with the
//! consumer that performs it.

use std::hash::Hasher as _;
use std::sync::{Arc, OnceLock};

use geom_core::work::{Content, Held};

use geom_core::Real;

use super::nurbs::NurbsSurface;
use super::screw::SweptByScrew;

/// The `(u, v)` rectangle an approximating surface's fit is certified
/// over — the base's own chart domain, in parameter units.
///
/// Knot vectors are `f64` whatever the surface's scalar is, so this
/// window is `f64` too: it names parameters, not geometry.
///
/// **Named for the surface, not the chart**, because `geom_brep` has a
/// generic `ChartWindow<T>` of its own with a different job (the
/// pcurve lane's trim window); two types under one name across two
/// crates is a reader's trap, and this one is the newcomer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ApproxWindow {
    /// The u-direction interval `(u₀, u₁)`.
    pub u: (f64, f64),
    /// The v-direction interval `(v₀, v₁)`.
    pub v: (f64, f64),
}

impl ApproxWindow {
    /// The window a NURBS surface's own knot vectors span.
    pub fn of<T: Real>(s: &NurbsSurface<T>) -> Self {
        Self {
            u: s.knots_u_f64_interim().domain(),
            v: s.knots_v_f64_interim().domain(),
        }
    }
}

/// The two-limb certificate of a fitted offset surface. Every field is
/// a bound, in metres, that the corresponding limb proved — or the
/// structure it proved it over.
///
/// The derivation is `geom_brep::offset_fit`'s; the record lives here,
/// beside the surface it is about, because the slot that holds it is
/// one crate above that.
#[derive(Clone, Copy, Debug)]
pub struct OffsetCertificate {
    /// The signed offset distance the claim is about, in metres.
    pub distance: f64,
    /// How many `(u,v)` cells the span schedule has.
    pub cells: u32,
    /// The per-direction on-locus sample count inside each cell.
    pub samples: u32,
    /// Limb 1: the largest on-locus residual over the schedule, in
    /// metres (the sampled max — it steers, it does not certify).
    pub on_locus_max: f64,
    /// Limb 2: the certified **sup-norm** bound over the whole chart
    /// rectangle, in metres. This is the number that certifies.
    pub hull_sup: f64,
    /// The regularity floor the normal enclosure rests on — a
    /// certified lower bound on `‖S_u × S_v‖` (m² per unit parameter
    /// area).
    pub normal_floor: f64,
    /// The collapse meter's certified fold radius on the folding side,
    /// in metres.
    pub curvature_reach: f64,
}

/// **The certificate of a fit to a curve swept by a screw**. Every field
/// but the counts is a bound in metres.
///
/// The fit is a flat section turned: one spline in the plane square to the
/// axis, carried by one spline that stands for the turn. So the claim is
/// proved in three parts, of which only the last reads the whole net, and
/// what the frame's own numbers are off by is charged beside them. The
/// derivation is [`super::screw_fit`]'s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrewCertificate {
    /// The knot spans along the screw that the one proved stands for.
    pub spans: u32,
    /// The most that the fitted flat section is off the described one.
    pub section_sup: f64,
    /// The most that the turn's spline is off the turn over its one span,
    /// at the farthest that the section stands from the axis.
    pub turn_sup: f64,
    /// The most that a stored control point is off the one that the flat
    /// section and the one span's turn put there: what makes every span
    /// the one that was proved, moved.
    pub net_sup: f64,
    /// The most that reading the three in the frame's coordinates errs,
    /// whose vectors are unit and square only as far as their numbers are.
    pub frame_sup: f64,
    /// The certified bound between fit and description over the whole
    /// chart: the sum of the four, and what the frame makes of a length.
    /// This is the number that certifies.
    pub hull_sup: f64,
}

/// **Where an [`OffsetCertificate`]'s verdict was decided**: the target
/// its limbs were classified against and the band its door meters were
/// decided at. Part of the certificate's support, held beside it on the
/// slot as plain data at every scalar, so a reader compares it with its
/// own run's without opening the record.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OffsetClassification {
    /// The target, in metres.
    pub tolerance: f64,
    /// The meters' band.
    pub band: geom_core::Band,
}

/// What an approximating surface **is**, independent of any fit — the
/// intensional layer, and the authority a re-derivation measures
/// against.
///
/// The canal blend is the next, and the enum is closed for the same reason
/// `Surface` is (D3): a new inhabitant must make every consumer say what
/// it does with it.
#[derive(Clone, Debug)]
pub enum SurfaceDescription<T: Real> {
    /// The normal pushforward `S(u, v) + d·n(u, v)` of a NURBS base at
    /// signed distance `d`, with `n` the base's unit chart normal
    /// (`∂u × ∂v` normalized — `geom`'s derived normal, so the sign is
    /// the base's parameterization's).
    Offset {
        /// The base surface. Shared and immutable; see the module docs
        /// on why it is owned rather than an arena key, and why it is
        /// NURBS rather than a `Surface`.
        base: Arc<NurbsSurface<T>>,
        /// The signed offset distance in metres.
        d: T,
    },
    /// A curve carried by a screw between two planes square to its axis
    /// ([`SweptByScrew`]): `u` is the curve's parameter, and `v` runs
    /// linearly from the first plane to the second.
    Screw(SweptByScrew<T>),
}

/// Which [`SurfaceDescription`] a surface is of, for a refusal's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DescribedKind {
    /// [`SurfaceDescription::Offset`].
    Offset,
    /// [`SurfaceDescription::Screw`].
    Screw,
}

impl<T: Real> SurfaceDescription<T> {
    /// Which description this is.
    #[must_use]
    pub const fn kind(&self) -> DescribedKind {
        match self {
            Self::Offset { .. } => DescribedKind::Offset,
            Self::Screw(_) => DescribedKind::Screw,
        }
    }

    /// **A test's fixture built at `U`**, every number through `f`, by
    /// the walk its record map takes: test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> SurfaceDescription<U> {
        self.walk_by(&geom_core::lift::Stated(f))
    }

    /// The same description read at another scalar (its surface's walk):
    /// the base through its net's walk (which states why the net's
    /// invariants survive), the distance through `walk`. A structural
    /// map, exact whenever the walk is; this enum carries no invariant of
    /// its own beyond its base's, so there is nothing here for a check to
    /// re-establish.
    #[must_use]
    pub(crate) fn walk_by<W: geom_core::lift::Walk<T>>(
        &self,
        walk: &W,
    ) -> SurfaceDescription<W::To> {
        match self {
            SurfaceDescription::Offset { base, d } => SurfaceDescription::Offset {
                base: Arc::new(base.walk_by(walk)),
                d: walk.of(*d),
            },
            SurfaceDescription::Screw(s) => SurfaceDescription::Screw(s.walk_by(walk)),
        }
    }

    /// Whether `other` is this description by value, every number one by
    /// `same`.
    pub fn same_values(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        match (self, other) {
            (Self::Offset { base, d }, Self::Offset { base: c, d: e }) => {
                same(*d, *e) && base.same_values(c, same)
            }
            (Self::Screw(a), Self::Screw(b)) => a.same_values(b, same),
            (Self::Offset { .. } | Self::Screw(_), _) => false,
        }
    }
}

/// What an approximating surface is made of: the intent, the fit that
/// claims to realize it, and the window the claim is made over. A
/// certifier reads it ([`ApproxSurface::spec`]); a slot's certifying
/// door takes one.
///
/// There is no tolerance here: the claim is O3's `≤ ε_precision`, and
/// ε is the run's (D4 ¶1: one value per run, no per-entity tolerance).
#[derive(Clone, Debug)]
pub struct SurfaceSpec<T: Real> {
    /// The intensional description (authoritative).
    pub description: SurfaceDescription<T>,
    /// The fitted surface that stands in for it.
    pub fit: NurbsSurface<T>,
    /// The `(u, v)` rectangle the claim is made over. Passed to the
    /// certifier, which decides whether it can honour it.
    pub window: ApproxWindow,
}

/// An approximating surface: description, fit and window. Geometry,
/// as every other [`Surface`](crate::Surface) variant is; the
/// certificate binding fit to description sits on the slot that holds
/// the surface (module docs).
#[derive(Clone, Debug)]
pub struct ApproxSurface<T: Real> {
    description: SurfaceDescription<T>,
    fit: NurbsSurface<T>,
    window: ApproxWindow,
    /// [`Self::screw_net`]'s answer, once it is asked: a function of the
    /// three above.
    screw_net: OnceLock<Held<Option<Arc<super::screw_fit::ScrewNet>>>>,
}

impl<T: Real> ApproxSurface<T> {
    /// The surface `spec` describes.
    #[must_use]
    pub fn new(spec: SurfaceSpec<T>) -> Self {
        let SurfaceSpec {
            description,
            fit,
            window,
        } = spec;
        Self {
            description,
            fit,
            window,
            screw_net: OnceLock::new(),
        }
    }

    /// The intensional description — what this surface is *meant* to
    /// be, and what a derivation of its certificate measures against.
    pub fn description(&self) -> &SurfaceDescription<T> {
        &self.description
    }

    /// The curve and the screw that this surface is, or `None` where it is
    /// another description's.
    pub fn screw(&self) -> Option<&SweptByScrew<T>> {
        match &self.description {
            SurfaceDescription::Screw(s) => Some(s),
            SurfaceDescription::Offset { .. } => None,
        }
    }

    /// The fitted NURBS that stands in for the description. Every
    /// evaluation, box and tessellation of an approximating surface
    /// goes through this: the fit **is** the geometry.
    pub fn fit(&self) -> &NurbsSurface<T> {
        &self.fit
    }

    /// The `(u, v)` rectangle a certificate covers.
    pub fn window(&self) -> ApproxWindow {
        self.window
    }

    /// **Whether `other` is this surface by value**: the description, the
    /// fit and the window, every value one by
    /// `same` ([`NurbsSurface::same_values`]). (`Surface::shares_content_by`
    /// answers an approximating surface by its address instead.)
    pub fn same_values(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        self.window == other.window
            && self.description.same_values(&other.description, &same)
            && self.fit.same_values(&other.fit, &same)
    }

    /// The spec this surface is made of.
    pub fn spec(&self) -> SurfaceSpec<T> {
        SurfaceSpec {
            description: self.description.clone(),
            fit: self.fit.clone(),
            window: self.window,
        }
    }

    /// **A test's fixture surface built at `U`**, every number through
    /// `f` ([`Self::spec_at`]): test builds only.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture_at<U: Real>(&self, f: impl Fn(T) -> U) -> ApproxSurface<U> {
        ApproxSurface::new(self.spec_at(&geom_core::lift::Stated(f)))
    }

    /// The spec at another scalar, each field through `walk`: the walk a
    /// surface's record map takes. Every field is bound by name, so a
    /// field added to the surface does not compile here until it is
    /// walked or dropped by name.
    #[must_use]
    pub(crate) fn spec_at<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> SurfaceSpec<W::To> {
        let Self {
            description,
            fit,
            window,
            // Read again at the other scalar, off what this makes.
            screw_net: _,
        } = self;
        SurfaceSpec {
            description: description.walk_by(walk),
            fit: fit.walk_by(walk),
            window: *window,
        }
    }
}

impl<T: geom_core::SpanLocate> ApproxSurface<T> {
    /// **A screw's wall read as one curve turned**
    /// ([`super::screw_fit::ScrewNet`]), read once for each surface. `None`
    /// on another description's, and where the net is not one section
    /// turned, which a certified wall's is. At a dual it is the value's.
    pub fn screw_net(&self) -> Option<Arc<super::screw_fit::ScrewNet>> {
        self.screw_net
            .get_or_init(|| {
                let of = |to: &mut Content| {
                    to.write_u128(self.fit.content());
                    self.screw()
                        .into_iter()
                        .for_each(|s| super::screw_fit::write_motion(s, to));
                };
                Held::of("screw_net", of, || {
                    let stated = self.screw()?;
                    super::screw_fit::ScrewNet::read(stated, &self.fit)
                        .ok()
                        .map(Arc::new)
                })
            })
            .read()
            .clone()
    }
}
