//! Analytic 3-D curves: the [`Curve3`] closed enum and its evaluators.
//!
//! Curve kinds form a **closed enum** per D3 (`docs/DESIGN.md`):
//! intersection and classification need pairwise dispatch, and a closed
//! enum makes every dispatch site exhaustively checked at compile time.
//! The [`Curve3::Nurbs`] variant is the universal fallback — it carries
//! a validated [`NurbsCurve3`] payload (see [`nurbs`]) and its evaluator
//! arms are real.
//!
//! # Curve conventions (normative; the curve half)
//!
//! The crate docs carry the conventions curves and surfaces share —
//! units, complete loci, the no-range-reduction rule and its
//! bit-identity policy, conventional-and-unchecked frame fields,
//! totality and poison, and the evaluation-code discipline. These are
//! the curve-specific ones:
//!
//! - **What the parameter means, per kind.** A line's parameter is arc
//!   length in meters (unit `dir`); a circle's is the angle in radians;
//!   an ellipse's is the eccentric anomaly.
//! - **Bounds come from the topology, never from the curve.** An edge
//!   bounds its carrier, a complete locus, by a parameter interval its
//!   construction states from the quantity that defines it (for example
//!   a segment's length, an arc's span, an extrusion distance, a knot
//!   domain, a split's certified parameter), and its **vertices**
//!   certify it: they are the authority the interval is certified
//!   against, not its source, and where they are the only definition (a
//!   line between two computed points) their distance is the definition
//!   (`geom_brep`'s README, "Parameterization conventions"; also why
//!   profile carriers are split so no edge spans a full period).
//! - **The `he_plus` forward contract (D1, ratified at M1):** an edge's
//!   intrinsic direction is its plus half-edge, and the curve geometry
//!   MUST agree — **increasing curve parameter runs from
//!   `start(he_plus)` to `end(he_plus)`**. Per-face traversal senses and
//!   pcurves are *derived* from that one orientation, never stored as
//!   peers.
//! - **The conics are the [`conic`] module's.** A circle and an ellipse
//!   are two kinds, each holding one [`Frame`] beside its own shape;
//!   what either answers is the [`Conic`] trait ([`Curve3::conic`]), and
//!   the conic conventions (positive sizes, stored order, the seam, the
//!   one branch rule) are stated there.
//! - **The azimuthal frame is one body, and it is not here.** The
//!   circle and ellipse arms read `v_ref = axis × u_ref` and the
//!   radial/tangential pair at angle `u` from the interior
//!   `crate::azimuth` module — the same one home the surface half
//!   reads, so the two halves cannot drift a convention apart.
//! - **Periodicity:** a circle is 2π-periodic in θ: as a locus,
//!   `P(θ) = P(θ + 2πk)` exactly, in the reals. What that does and does
//!   not promise in floating point is the crate docs' bit-identity
//!   paragraph.
//! - **The conventional fields** here are `dir`, `axis` and `u_ref`
//!   (unit; `u_ref ⊥ axis`), unchecked per the crate docs' rule.

pub(crate) mod banded;
pub mod boxes;
pub mod compose;
pub mod conic;
pub mod fit;
pub mod nearest_on;
pub mod nurbs;
mod on_carrier;
pub mod one_foot;
pub mod periodic_nurbs;
pub mod projection;
pub mod second_derivative;

use crate::rows::{SpiricReader, SpiricRegimeSites};
use std::sync::Arc;

pub use compose::{ComposeError, ComposeSeam, SeamSide, compose_chain};
pub use conic::{
    Centre, Circle, Conic, ConicPoly, ConicRead, Ellipse, MajorFrame, Position, arc_past,
    crest_roots, jet_product, transcendental,
};
pub use fit::{Collocation, FIT_REMOVAL_BUDGET, FitError, FitOutcome, RefitSkip};
use geom_core::period::Period;
use geom_core::spline::SpanLocate;
use geom_core::{
    Band, Decide, Indeterminate, Margin, OrthonormalizeError, Point3, Real, RigidMotion, Sign,
    Size, UnitVec3, Vec3,
};

use crate::azimuth::{self, Azimuth};
use crate::frame::Frame;
pub use nurbs::{CurveWindow2, CurveWindow3, NurbsCurve2, NurbsCurve3, SpanDers, SpeedsBySpan};
pub use on_carrier::{
    CarrierEscalation, CarrierRead, CarrierRefusal, Clearance, Foot, FootParam, Nearest, OnCarrier,
    PieceRead, PieceStep, PieceWalkRefusal, Sought, ellipse_level_clearance, held_in,
    level_clearance,
};
pub use periodic_nurbs::{
    PERIODIC_DEGREE, PERIODIC_MIN_KNOTS, PeriodicError, PeriodicNurbs3, PeriodicViewError,
};
pub use projection::{Projection2, Projection3, ProjectionRun2, ProjectionRun3};

geom_core::decisions! {
    /// What [`Curve3::ellipse`] decides of its frame.
    pub enum EllipseFrame {
        /// Whether the ellipse's frame has a basis.
        Basis,
        /// Whether the reference stands off the normal past its rounding.
        Reference,
    }
}

geom_core::decisions! {
    /// What [`Curve3::spiric`] decides of its frame.
    pub enum SpiricFrame {
        /// Whether the cutting plane is parallel to the torus's axis.
        Orthogonal,
        /// Whether the spiric's frame has a basis.
        Basis,
    }
}

/// An analytic 3-D curve — a **complete locus**. Units, the
/// no-range-reduction rule and its bit-identity policy, and the
/// conventional-and-unchecked field rule are the crate docs'; what the
/// parameter means per kind, where an edge's bounds come from, and the
/// `he_plus` forward contract are this module's.
///
/// Fields are public data (D2: conventions are carried by data);
/// construction is by struct-literal variant syntax.
///
/// **`Clone`, not `Copy` (M5 PR 3, accepted and binding):** the
/// [`Curve3::Nurbs`] payload is an [`Arc`]-shared [`NurbsCurve3`], so
/// the enum is cheap to clone (one refcount) but no longer `Copy`. The
/// payload is immutable after validated construction — sharing is
/// D9-clean (no address-dependent behavior, no interior mutability).
#[derive(Clone, Debug)]
pub enum Curve3<T: Real> {
    /// The infinite straight line `P(t) = origin + dir·t`.
    ///
    /// - `dir` is **unit** (conventional, unchecked), so `t` is arc
    ///   length in meters; domain t ∈ ℝ, not periodic.
    /// - `origin` is the `t = 0` point — conventional data (any point of
    ///   the line would do; the choice fixes the parameterization).
    ///
    /// The held [`Line`] is the carrier's data and its readings
    /// ([`Line::param`], [`Line::foot`]); [`Curve3::line`] builds one.
    Line(Line<T>),

    /// The full circle: a [`Frame`] and a radius. The conic
    /// conventions (parameter, winding, seam, positive sizes) are the
    /// [`conic`] module's.
    Circle(Circle<T>),

    /// The full ellipse: a [`Frame`] whose `u_ref` is a principal
    /// direction, and the semi-axes along `u_ref` and `axis × u_ref` in
    /// stored order. C1 rung 2 (M5 PR 5): the exact conic carrier of the
    /// common curved-boolean cuts (tilted plane×cylinder, equal-radius
    /// cylinder×cylinder). The conic conventions, and which semi-axis is
    /// the larger, are the [`conic`] module's.
    Ellipse(Ellipse<T>),

    /// The **spiric of Perseus** — the section of a ring torus by a
    /// plane parallel to its axis — restricted to ONE of its two ovals:
    ///
    /// ```text
    /// P(v) = center + u_ref·offset + m·√((R + r·cos v)² − offset²) + axis·(r·sin v)
    /// m = axis × u_ref,  R = major_radius,  r = minor_radius,  v ∈ ℝ, period 2π
    /// ```
    ///
    /// The torus is `T(R, r)` about `(center, axis)`; the cutting plane
    /// is `{ x : (x − center)·u_ref = offset }`, parallel to the axis at
    /// the SIGNED stand-off `offset`; the carried oval is the one on the
    /// `+m` side of the plane's trace. The parameter `v` is the torus's
    /// own minor angle, exactly as a circle's is its angle and an
    /// ellipse's its eccentric anomaly: `|dP/dv|² = r²cos²v +
    /// r²ρ²sin²v/(ρ² − offset²)`, `ρ = R + r·cos v`, so
    /// `|dP/dv| ∈ [r, r(R − r)/√((R − r)² − offset²)]` — bounded away
    /// from zero, a regular parameter on the oval ([`spiric_rate_bounds`]
    /// is the bound's one spelling, over any window of it).
    ///
    /// Conventions (D2: carried as data, unchecked by the evaluators,
    /// decided at the mint):
    /// - `axis`, `u_ref` unit and orthogonal; `R > r > 0` (the ring
    ///   torus), `0 < |offset| < R − r` (the TWO-oval regime, where
    ///   `ρ² − offset² > 0` for every `v`; at `offset = 0` each oval is
    ///   a meridian circle, and the carrier is that `Circle`). Off-regime data yields a
    ///   negative radicand, which is poison by [`Real::sqrt`]'s
    ///   totality policy — never a panic.
    /// - `v = 0` is the seam at the outer-equator point `ρ = R + r`;
    ///   increasing `v` winds counterclockwise viewed from the tip of
    ///   `u_ref` (`dP/dv(0) = axis·r`, `dP/dv(π/2) ∝ −m`, and
    ///   `m × axis = u_ref`).
    /// - The two spellings `(axis, u_ref, offset)` and
    ///   `(−axis, −u_ref, −offset)` describe the SAME oval in opposite
    ///   senses, exactly as a circle's `axis` sign does — the sense is
    ///   frame data, there is no `bool`. Under `u_ref ↦ −u_ref,
    ///   offset ↦ −offset` alone the OTHER oval is named.
    ///
    /// [`Curve3::spiric`] is the one deciding door into this variant:
    /// it takes the torus's ring as the torus holds it, and decides the
    /// two-oval regime and the frame's orthogonality through named
    /// predicates, exactly as [`Curve3::ellipse`] decides its axis
    /// ordering. A struct literal that bypasses it owns the consequences
    /// (well-defined garbage or poison, never a panic).
    ///
    /// The locus is a bicircular quartic of genus 1 — no rational
    /// parameterization exists, so no `Nurbs` is its exact locus.
    Spiric {
        /// The torus's placement: its centre, its axis (which fixes the
        /// winding sense of `v` with `u_ref`, as described above), and as
        /// `u_ref` the cutting plane's normal, square to the axis; the
        /// plane stands `offset` along it from the centre.
        frame: Frame<T>,
        /// The torus's radii, the ring the torus it was sectioned from
        /// holds ([`crate::RingTorus`]): `R > r > 0`, decided there.
        ring: crate::RingTorus<T>,
        /// The plane's signed stand-off from the torus centre along
        /// `u_ref`, in meters (`|offset| < R − r` by convention).
        offset: T,
    },

    /// The NURBS fallback (D3: representable from day one; evaluators
    /// implemented at M5 PR 3). The payload is a validated
    /// [`NurbsCurve3`] behind an [`Arc`] (immutable, cheap to clone —
    /// see the enum docs on the `Copy` loss).
    Nurbs(Arc<NurbsCurve3<T>>),

    /// **The periodic cubic**: a closed C² cubic spline with no start
    /// and a period, as a circle has ([`PeriodicNurbs3`]). A closed
    /// fitted section loop is one. It is a kind of its own and not a
    /// [`Curve3::Nurbs`] with a flag: its knots and control points are
    /// cyclic, so a clamped reader asks for the clamped view over the
    /// span it reads ([`Curve3::clamped_net`]).
    Periodic(Arc<PeriodicNurbs3<T>>),
}

/// Which [`Curve3`] variant a carrier is: the workspace's one fieldless
/// mirror of the curve enum ([`Curve3::kind`]).
///
/// Hand-written rather than derived so each variant's doc speaks of the
/// tag, not of a payload it does not have. A variant added to
/// [`Curve3`] reds [`Curve3::kind`]'s wildcard-free match until it has
/// a kind here; [`Self::ALL`] is derived from this enum, so there is no
/// roster to forget.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, strum::VariantArray)]
pub enum CurveKind {
    /// A [`Curve3::Line`].
    Line,
    /// A [`Curve3::Circle`].
    Circle,
    /// A [`Curve3::Ellipse`].
    Ellipse,
    /// A [`Curve3::Spiric`].
    Spiric,
    /// A [`Curve3::Nurbs`].
    Nurbs,
    /// A [`Curve3::Periodic`].
    Periodic,
}

impl<T: SpanLocate> Curve3<T> {
    /// **Whether `other` is this carrier by content**: one kind, and
    /// every value that states it one plain constant
    /// ([`SpanLocate::plain_constant`]) equal to its counterpart. Exact,
    /// not margined: it answers whether two carriers are one stated
    /// value, as a restatement verbatim makes them (a split's two
    /// children), never whether two statements describe one locus. A
    /// value carrying anything beyond its constant (an interval wider
    /// than a point, a derivative, a symbol) answers no.
    #[must_use]
    pub fn same_content(&self, other: &Self) -> bool {
        self.same_content_by(other, |a: T, b: T| {
            matches!((a.plain_constant(), b.plain_constant()), (Some(x), Some(y)) if x == y)
        })
    }
}

impl<T: Real> Curve3<T> {
    /// **Whether `other` is this carrier by content, each value read by
    /// `same`**: one kind, and every value that states it one by `same`
    /// (a spline's knots, control points and weights by
    /// [`NurbsCurve3::same_values`], a periodic loop's data and sense by
    /// [`PeriodicNurbs3::same_values`]). The one home of the walk;
    /// [`Self::same_content`] reads it with plain constants, and a
    /// certificate's support compare reads it with
    /// [`geom_core::Real::same_value`].
    #[must_use]
    pub fn same_content_by(&self, other: &Self, same: impl Fn(T, T) -> bool) -> bool {
        let point = |p: Point3<T>, q: Point3<T>| same(p.x, q.x) && same(p.y, q.y) && same(p.z, q.z);
        let vec = |v: Vec3<T>, w: Vec3<T>| same(v.x, w.x) && same(v.y, w.y) && same(v.z, w.z);
        let frame = |f: &Frame<T>, g: &Frame<T>| {
            point(f.origin(), g.origin()) && vec(f.axis(), g.axis()) && vec(f.u_ref(), g.u_ref())
        };
        match (self, other) {
            (Self::Line(Line { origin, dir }), Self::Line(Line { origin: o, dir: d })) => {
                point(*origin, *o) && vec(dir.get(), d.get())
            }
            (Self::Circle(c), Self::Circle(k)) => Conic::same_content_by(c, k, &same),
            (Self::Ellipse(e), Self::Ellipse(k)) => Conic::same_content_by(e, k, &same),
            (
                Self::Spiric {
                    frame: f,
                    ring: a,
                    offset,
                },
                Self::Spiric {
                    frame: g,
                    ring: b,
                    offset: off,
                },
            ) => {
                frame(f, g)
                    && same(a.major_radius(), b.major_radius())
                    && same(a.minor_radius(), b.minor_radius())
                    && same(*offset, *off)
            }
            (Self::Nurbs(n), Self::Nurbs(m)) => n.same_values(m, &same),
            (Self::Periodic(n), Self::Periodic(m)) => n.same_values(m, &same),
            (
                Self::Line(_)
                | Self::Circle(_)
                | Self::Ellipse(_)
                | Self::Spiric { .. }
                | Self::Nurbs(_)
                | Self::Periodic(_),
                _,
            ) => false,
        }
    }
}

impl<T: Real> Curve3<T> {
    /// An [`Curve3::Ellipse`]'s [`Conic::major_frame`]; `None` for every
    /// other kind.
    #[must_use]
    pub fn major_frame(&self) -> Option<MajorFrame<T>> {
        self.as_ellipse().map(Conic::major_frame)
    }

    /// An [`Curve3::Ellipse`]'s [`Ellipse::section_frame`] about `axis`;
    /// `None` for every other kind.
    #[must_use]
    pub fn section_frame(&self, axis: Vec3<T>) -> Option<MajorFrame<T>> {
        self.as_ellipse().map(|e| e.section_frame(axis))
    }

    /// An [`Curve3::Ellipse`] [seamed near](Ellipse::seamed_near) `theta`;
    /// `None` for every other kind.
    #[must_use]
    pub fn seamed_near(&self, theta: T) -> Option<Self> {
        self.as_ellipse()
            .map(|e| Self::Ellipse(e.seamed_near(theta)))
    }

    /// An [`Curve3::Ellipse`] [seamed across](Ellipse::seamed_across)
    /// `theta`; `None` for every other kind.
    #[must_use]
    pub fn seamed_across(&self, theta: T) -> Option<Self>
    where
        T: geom_core::Decide,
    {
        self.as_ellipse()
            .map(|e| Self::Ellipse(e.seamed_across(theta)))
    }

    /// An [`Curve3::Ellipse`]'s [seam across](Ellipse::seam_across)
    /// `theta`, in its two choices; `None` for every other kind.
    #[must_use]
    pub fn seam_across(&self, theta: T) -> Option<(Self, bool)>
    where
        T: geom_core::Decide,
    {
        self.as_ellipse().map(|e| {
            let (axis, far) = e.seam_across(theta);
            (Self::Ellipse(axis), far)
        })
    }

    /// An [`Curve3::Ellipse`] [half turned](Ellipse::half_turned); `None`
    /// for one held on its arc and for every other kind.
    #[must_use]
    pub fn half_turned(&self) -> Option<Self> {
        self.as_ellipse()?.half_turned().map(Self::Ellipse)
    }

    /// The ellipse, for an [`Curve3::Ellipse`]; `None` for every other
    /// kind.
    #[must_use]
    pub fn as_ellipse(&self) -> Option<&Ellipse<T>> {
        match self {
            Self::Ellipse(e) => Some(e),
            _ => None,
        }
    }
}

impl<T: Real> Curve3<T> {
    /// Which variant this carrier is.
    ///
    /// **No wildcard arm**: a new [`Curve3`] variant is a compile error
    /// here until [`CurveKind`] names it.
    #[must_use]
    pub fn kind(&self) -> CurveKind {
        match self {
            Self::Line(_) => CurveKind::Line,
            Self::Circle { .. } => CurveKind::Circle,
            Self::Ellipse { .. } => CurveKind::Ellipse,
            Self::Spiric { .. } => CurveKind::Spiric,
            Self::Nurbs(_) => CurveKind::Nurbs,
            Self::Periodic(_) => CurveKind::Periodic,
        }
    }
}

impl CurveKind {
    /// Every kind, in declaration order.
    pub const ALL: [Self; <Self as strum::VariantArray>::VARIANTS.len()] =
        match <Self as strum::VariantArray>::VARIANTS.first_chunk() {
            Some(all) => *all,
            None => unreachable!(),
        };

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
            Self::Line => "line",
            Self::Circle => "circle",
            Self::Ellipse => "ellipse",
            Self::Spiric => "spiric",
            Self::Nurbs => "nurbs",
            Self::Periodic => "periodic",
        }
    }

    /// The kind as an adjective for an edge or its curve, for prose
    /// ("a circular edge").
    #[must_use]
    pub const fn adjective(self) -> &'static str {
        match self {
            Self::Line => "straight",
            Self::Circle => "circular",
            Self::Ellipse => "elliptical",
            Self::Spiric => "toric-section",
            Self::Nurbs => "spline",
            Self::Periodic => "periodic-spline",
        }
    }
}

/// Typed refusal of [`Curve3::ellipse`]. The constructor decides only
/// the ellipse's frame: its semi-axes are [`Size`]s, whose existence is
/// the caller's pose decision, and whether a configuration is a `Circle`
/// or an `Ellipse` is the caller's too, so equal or near-equal semi-axes
/// are not refused here.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EllipseInvalid {
    /// The ellipse's frame has no decided basis (`EllipseFrame::Basis`): its
    /// normal has no direction, or its `u_ref` none square to it.
    Frame(OrthonormalizeError),
}

impl EllipseInvalid {
    /// What an escalated constructor predicate ([`Self::escalation`]) was
    /// deciding, in words — the one spelling every door that renders this
    /// escalation states. A predicate the constructor does not decide
    /// reads as [`geom_core::UNNAMED_DECISION`], which the refusal
    /// guard flags as no subject.
    #[must_use]
    pub fn escalated_subject(diag: &Indeterminate) -> &'static str {
        match diag.decided() {
            Some(EllipseFrame::Basis) => "whether the ellipse's frame has a basis",
            Some(EllipseFrame::Reference) => {
                "whether the ellipse's reference stands off its normal past rounding"
            }
            None => geom_core::UNNAMED_DECISION,
        }
    }
}

impl EllipseInvalid {
    /// **The undecided margin this refusal carries**: the frame mint's,
    /// its normal's or seam's length undecided in band (`EllipseFrame::Basis`);
    /// `None` for a refusal decided. The one read every route of a
    /// carrier refusal takes.
    #[must_use]
    pub const fn escalation(&self) -> Option<Indeterminate> {
        match self {
            Self::Frame(OrthonormalizeError {
                error: geom_core::UnitVec3Error::Escalated(diag),
                ..
            }) => Some(*diag),
            _ => None,
        }
    }
}

impl core::fmt::Display for EllipseInvalid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            // A frame's length undecided is an escalation, said as one.
            Self::Frame(e) => match self.escalation() {
                Some(diag) => write!(
                    f,
                    "ellipse construction: {} is undecided ({}) — {} (D4)",
                    Self::escalated_subject(&diag),
                    diag.payload(),
                    geom_core::COINCIDENCE_RECOURSE
                ),
                None => write!(f, "ellipse construction: the frame has no basis: {e}"),
            },
        }
    }
}

impl std::error::Error for EllipseInvalid {}

/// **The section regime of an axis-parallel plane through a ring
/// torus**, as [`spiric_regime`] decides it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpiricRegime {
    /// `offset = 0`: the plane contains the axis, and cuts the two
    /// meridian circles.
    ThroughAxis,
    /// `0 < |offset| < R − r`: the two ovals a [`Curve3::Spiric`]
    /// carries.
    TwoOvals,
    /// `|offset| ≥ R − r`: a node, one folded loop or nothing.
    PastInnerEquator,
}

/// **Whether an axis-parallel plane at signed stand-off `offset` from
/// the axis of ring torus `ring` cuts it in two ovals**,
/// `0 < |offset| < R − r`: the regime's one statement, which
/// [`Curve3::spiric`] mints under and every reader of a spiric's regime
/// asks, each under its own `sites`.
///
/// - `sites.off_axis()` — margin `offset` (m): Zero ⇒
///   [`SpiricRegime::ThroughAxis`].
/// - `sites.two_ovals()` — margin `(R − r) − |offset|` (m), the length the
///   regime closes by, decided before any root is taken, read with
///   `swing` beside it ([`geom_core::k_stats::decide_across`]): Positive
///   ⇒ [`SpiricRegime::TwoOvals`], else
///   [`SpiricRegime::PastInnerEquator`].
///
/// `swing` is a length: the most a term the caller's own routing
/// admitted (a plane's tilt off the axis, levered) moves the margin at a
/// point the verdict serves. Zero where the plane and the torus are the
/// carrier's own data.
///
/// # Errors
///
/// The escalation of the row left in band, `sites`' own.
pub fn spiric_regime<N: geom_core::Names, T: Decide>(
    ring: crate::RingTorus<T>,
    offset: T,
    swing: T,
    sites: SpiricRegimeSites<N>,
    band: Band,
) -> Result<SpiricRegime, N::Escalation> {
    use geom_core::k_stats::{decide, decide_across};
    if decide(sites.off_axis(), Margin::of(offset), band)? == Sign::Zero {
        return Ok(SpiricRegime::ThroughAxis);
    }
    Ok(
        match decide_across(
            sites.two_ovals(),
            (ring.major_radius() - ring.minor_radius()) - offset.abs(),
            swing,
            band,
        )? {
            Sign::Positive => SpiricRegime::TwoOvals,
            Sign::Zero | Sign::Negative => SpiricRegime::PastInnerEquator,
        },
    )
}

/// Typed refusal of [`Curve3::spiric`], the one deciding door into the
/// kind (one kind per configuration, D3); its regime is
/// [`spiric_regime`]'s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpiricInvalid {
    /// `offset = 0`: the cutting plane contains the axis, so each oval
    /// is a meridian circle of the torus — a [`Curve3::Circle`], the
    /// more exact kind (C1).
    ThroughAxis,
    /// `|offset| ≥ R − r`: the cutting plane reaches the inner
    /// equator, so the section is a node, one oval with folds, or
    /// empty — not the two-oval regime this kind carries.
    NotTwoOvals,
    /// `axis · u_ref` is definitely nonzero (levered at `R + r`): the
    /// cutting plane is not parallel to the torus axis.
    FrameNotOrthogonal,
    /// A constructor predicate landed in the ambiguity band or was
    /// poisoned (`SpiricSite::MintOffAxis`, `SpiricSite::MintTwoOvals`,
    /// `SpiricSite::MintTwoOvalsFloor`, `SpiricFrame::Orthogonal`).
    Escalated(Indeterminate),
    /// The spiric's frame has no decided basis (`SpiricFrame::Basis`): its axis
    /// has no direction, or its `u_ref` none square to it.
    Frame(OrthonormalizeError),
}

impl SpiricInvalid {
    /// What a frame escalation was deciding, in words
    /// ([`EllipseInvalid::escalated_subject`]'s twin, for the spiric's own
    /// predicates); [`geom_core::UNNAMED_DECISION`] for one it does not
    /// name.
    #[must_use]
    pub fn escalated_subject(diag: &Indeterminate) -> &'static str {
        match diag.decided() {
            Some(SpiricFrame::Basis) => "whether the spiric's frame has a basis",
            Some(SpiricFrame::Orthogonal) | None => geom_core::UNNAMED_DECISION,
        }
    }

    /// **The undecided margin this refusal carries**: a constructor
    /// predicate's escalation, or the frame mint's (`SpiricFrame::Basis`); `None`
    /// for a refusal decided ([`EllipseInvalid::escalation`]).
    #[must_use]
    pub const fn escalation(&self) -> Option<Indeterminate> {
        match self {
            Self::Escalated(diag)
            | Self::Frame(OrthonormalizeError {
                error: geom_core::UnitVec3Error::Escalated(diag),
                ..
            }) => Some(*diag),
            _ => None,
        }
    }
}

impl core::fmt::Display for SpiricInvalid {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::ThroughAxis => write!(
                f,
                "spiric construction: offset = 0 — the cutting plane contains the axis, so \
                 the section is two meridian circles, which are Circle carriers"
            ),
            Self::NotTwoOvals => write!(
                f,
                "spiric construction: |offset| ≥ major − minor — the cutting plane reaches \
                 the inner equator, so the section is not two ovals"
            ),
            Self::FrameNotOrthogonal => write!(
                f,
                "spiric construction: axis · u_ref is not zero — the cutting plane is not \
                 parallel to the torus axis"
            ),
            Self::Escalated(diag) => write!(
                f,
                "spiric construction escalated: {} — the configuration sits too close to a \
                 regime boundary to name the kind; {} (D4)",
                diag.payload(),
                geom_core::COINCIDENCE_RECOURSE
            ),
            // A frame's length undecided is an escalation, said as one.
            Self::Frame(e) => match self.escalation() {
                Some(diag) => write!(
                    f,
                    "spiric construction: {} is undecided ({}) — {} (D4)",
                    Self::escalated_subject(&diag),
                    diag.payload(),
                    geom_core::COINCIDENCE_RECOURSE
                ),
                None => write!(f, "spiric construction: the frame has no basis: {e}"),
            },
        }
    }
}

impl std::error::Error for SpiricInvalid {}

/// A stored datum of an analytic [`Curve3`] — the FIELD, named apart
/// from the variant that carries it (a circle's and an ellipse's
/// `center` are both [`CurveDatum::Center`]). The curve half of
/// [`crate::SurfaceDatum`]; a consumer naming a datum names the curve
/// kind beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
// Every value, for `topo`'s samples (this crate's `test-support`
// feature, test builds only).
#[cfg_attr(feature = "test-support", derive(strum::EnumIter))]
pub enum CurveDatum {
    /// A line's `origin`.
    Origin,
    /// A line's `dir`.
    Dir,
    /// A circle's, ellipse's or spiric's `center`.
    Center,
    /// The `axis` of a circle, ellipse or spiric.
    Axis,
    /// The seam direction `u_ref` of a circle, ellipse or spiric.
    URef,
    /// A circle's `radius`.
    Radius,
    /// An ellipse's semi-axis along its seam, `semi_u`.
    SemiU,
    /// An ellipse's semi-axis across its seam, `semi_v`.
    SemiV,
    /// A spiric's torus `major_radius`.
    MajorRadius,
    /// A spiric's torus `minor_radius`.
    MinorRadius,
    /// A spiric's plane stand-off `offset`.
    Offset,
    /// The stored point of an ellipse held on its arc
    /// ([`crate::curves::conic`], "Where a conic is held"): a point of
    /// the ellipse, at the anomaly [`Self::Phase`] states.
    Anchor,
    /// Where on an anchored ellipse its anchor sits: the in-plane unit
    /// direction `(cos θ₀, sin θ₀, 0)` of the anchor's eccentric anomaly
    /// from the seam.
    Phase,
    /// A `Nurbs` carrier's control net — the datum this read checks
    /// (its knots and weights are held at the scalar too, and refused
    /// non-finite on their value channel at construction).
    Control,
}

impl CurveDatum {
    /// The datum's field name, as the variant spells it.
    ///
    /// **Hand-kept against the variants' field names**, and nothing
    /// derives it: a renamed field leaves this string stale with
    /// nothing red. The exhaustive match only guarantees every datum
    /// HAS a name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Origin => "origin",
            Self::Dir => "dir",
            Self::Center => "center",
            Self::Axis => "axis",
            Self::URef => "u_ref",
            Self::Radius => "radius",
            Self::SemiU => "semi_u",
            Self::SemiV => "semi_v",
            Self::MajorRadius => "major_radius",
            Self::MinorRadius => "minor_radius",
            Self::Offset => "offset",
            Self::Anchor => "anchor",
            Self::Phase => "phase",
            Self::Control => "control",
        }
    }
}

/// A carrier's stored data, by what kind of datum it stores
/// ([`Curve3::data`]).
#[derive(Debug)]
pub enum CurveData<'a, T: Real> {
    /// An analytic kind's fields.
    Analytic(crate::AnalyticData<T, CurveDatum>),
    /// A spline net, unread.
    Nurbs(&'a Arc<NurbsCurve3<T>>),
    /// A periodic cubic, unread.
    Periodic(&'a Arc<PeriodicNurbs3<T>>),
}

impl<T: Real> CurveData<'_, T> {
    /// **The stored datum named `datum`**, where the carrier's walk
    /// holds one: how a reader asks which point a conic stores (its
    /// [`CurveDatum::Center`] or its [`CurveDatum::Anchor`]) or reads an
    /// anchor's [`CurveDatum::Phase`], by the datum's name. `None` on a
    /// spline kind, whose data are not walked as fields.
    #[must_use]
    pub fn named(self, datum: CurveDatum) -> Option<crate::DatumValue<T>> {
        match self {
            Self::Analytic(data) => data.into_iter().find(|(d, _)| *d == datum).map(|(_, v)| v),
            Self::Nurbs(_) | Self::Periodic(_) => None,
        }
    }
}

/// **A straight line** `origin + dir·t`: what [`Curve3::as_line`] reads
/// off a straight carrier, and the axis of a carrier of revolution (a
/// cylinder's, a cone's, a torus's, a circle's normal through its
/// centre), whose readings against a point are [`Self::param`] and
/// [`Self::foot`].
///
/// `dir` is a [`UnitVec3`], so `t` is arc length from `origin`; a chord
/// from `a` to `b` is the span `(0, |b − a|)` of [`Self::chord`]. The
/// parameter readings ([`Self::param`], [`Self::foot`], [`Self::offset`]
/// and their kin) still divide by `|dir|²`, and the metric readings of a
/// point against an axis ([`Self::height`], [`Self::distance`]) by
/// `|dir|`: the arithmetic every stored reading was pinned on, which the
/// type moves by no bit. A `dir` squared from the zero vector is poison,
/// and so is every reading of it.
#[derive(Clone, Copy, geom_core::MapScalar)]
pub struct Line<T: Real> {
    /// The point at `t = 0`.
    pub origin: Point3<T>,
    /// The direction increasing `t` runs along, unit as a type: `t` is
    /// arc length from `origin`.
    pub dir: UnitVec3<T>,
}

/// The direction is rendered as the vector it holds, so a line reads
/// as it did when its direction was a bare [`Vec3`]: the corpus digests
/// that hash geometry through `Debug` see a line's bits and not its
/// type.
impl<T: Real> core::fmt::Debug for Line<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { origin, dir } = self;
        f.debug_struct("Line")
            .field("origin", origin)
            .field("dir", &dir.get())
            .finish()
    }
}

/// **Two lines' closest approach** ([`Line::closest_params`]): the
/// parameter of each line's point nearest the other's, and how far from
/// parallel the lines stand.
#[derive(Clone, Copy, Debug)]
pub struct LinePair<T> {
    /// The parameter on the line `closest_params` is called on.
    pub s: T,
    /// The parameter on the other line.
    pub t: T,
    /// The squared sine of the angle between the two directions,
    /// `(|d₁|²|d₂|² − (d₁·d₂)²) / (|d₁|²|d₂|²)`: zero for parallel lines,
    /// one for perpendicular ones, and NaN where either direction is zero.
    /// `s` and `t` divide by its numerator, so they mean nothing once it
    /// is lost to cancellation; where that is, is the caller's to say.
    pub sin2: T,
}

impl<T: Real> Line<T> {
    /// **The closest approach of this line and `other`**, in closed form
    /// ([`LinePair`]): `s` on this line and `t` on `other`, from the
    /// lines' Gram system, and the squared sine between them. It decides
    /// nothing: a parallel guard, a clamp to a segment and what a near
    /// parallel pair means are the caller's, each named at its call.
    ///
    /// It is the plain closed form, for a caller that reads its answer as
    /// a position. A caller that decides whether two edges cross asks no
    /// position: `topo`'s census reads their ends against each other's
    /// lines (`crossing_run`), and `lines_meet` reads two coplanar edges by
    /// sides.
    #[must_use]
    pub fn closest_params(&self, other: &Self) -> LinePair<T> {
        let w = self.origin - other.origin;
        let (aa, ab, bb) = (
            self.dir.get().dot(self.dir.get()),
            self.dir.get().dot(other.dir.get()),
            other.dir.get().dot(other.dir.get()),
        );
        let (aw, bw) = (self.dir.get().dot(w), other.dir.get().dot(w));
        let gram = aa * bb - ab.powi(2);
        LinePair {
            s: (ab * bw - bb * aw) / gram,
            t: (aa * bw - ab * aw) / gram,
            sin2: gram / (aa * bb),
        }
    }

    /// **The chord from `a` to `b`**, as the line through `a` along
    /// `b − a` squared ([`UnitVec3::squared`]) and the chord's length:
    /// the segment is the span `(0, length)`, in metres. A zero chord has
    /// no direction, and its line is poison.
    #[must_use]
    pub fn chord(a: Point3<T>, b: Point3<T>) -> (Self, T) {
        let (dir, len) = UnitVec3::chord(b - a);
        (Self { origin: a, dir }, len)
    }

    /// **The line's point at `t`**: `origin + dir·t`, the carrier's own
    /// parameterization ([`Curve3::eval`] on a line).
    #[must_use]
    pub fn at(&self, t: T) -> Point3<T> {
        self.origin + self.dir.get() * t
    }

    /// The parameter of `p`'s foot: `(p − origin)·dir / |dir|²`, arc
    /// length along the unit direction.
    #[must_use]
    pub fn param(&self, p: Point3<T>) -> T {
        self.coefficient(p - self.origin)
    }

    /// `w`'s coefficient along `dir`, `w·dir / |dir|²`: the one spelling
    /// [`Self::param`] and [`Self::param_and_offset`] read.
    fn coefficient(&self, w: Vec3<T>) -> T {
        // Kept for bits: a unit `dir` divides by one to rounding, and
        // `curve_pair`'s far-carrier charge reads this rounding.
        w.dot(self.dir.get()) / self.dir.get().norm_squared()
    }

    /// **`p`'s foot**: the point of the line nearest `p`.
    #[must_use]
    pub fn foot(&self, p: Point3<T>) -> Point3<T> {
        self.at(self.param(p))
    }

    /// **The parameter of `p`'s nearest point of the span `(t0, t1)`**
    /// of the line, `t0 ≤ t1`: [`Self::param`] held to the span by
    /// `max`/`min`, no comparison. A segment from `a` to `b` is the span
    /// `(0, |b − a|)` of [`Line::chord`], and an edge its own parameter
    /// span. A ray is held at one end ([`Self::foot_from`]).
    #[must_use]
    pub fn param_within(&self, p: Point3<T>, (t0, t1): (T, T)) -> T {
        self.param(p).max(t0).min(t1)
    }

    /// **`p`'s foot on the span `(t0, t1)`**: the line's point at
    /// [`Self::param_within`]. `p`'s distance from the span is
    /// [`Self::distance_within`].
    #[must_use]
    pub fn foot_within(&self, p: Point3<T>, span: (T, T)) -> Point3<T> {
        self.at(self.param_within(p, span))
    }

    /// **`p`'s distance from the span `(t0, t1)`**, `t0 ≤ t1`: its
    /// distance from its [foot on the span](Self::foot_within). A segment
    /// from `a` to `b` is the span `(0, |b − a|)` of [`Line::chord`].
    #[must_use]
    pub fn distance_within(&self, p: Point3<T>, span: (T, T)) -> T {
        (p - self.foot_within(p, span)).norm()
    }

    /// **`p`'s foot on the ray from `t0`**, the points `t ≥ t0`:
    /// [`Self::param`] held at `t0` by `max`.
    #[must_use]
    pub fn foot_from(&self, p: Point3<T>, t0: T) -> Point3<T> {
        self.at(self.param(p).max(t0))
    }

    /// **`p`'s offset from its foot**, square to the line: `w = p − origin`
    /// less its [projection](Vec3::project_onto) onto `dir`, the vector a
    /// reader of a radial direction needs; its norm is `p`'s distance from
    /// the line, which a reader of the distance alone reads as
    /// [`Self::distance`]. It divides by `|dir|²`, so it holds
    /// for any nonzero `dir` and a unit `dir`'s reading can move in the
    /// last place against `w − dir·(w·dir)`. Subtractive rather than
    /// [`Vec3::reject_from`]'s triple product, which amplifies a `dir`
    /// carrying width: a computed carrier direction is that case.
    #[must_use]
    pub fn offset(&self, p: Point3<T>) -> Vec3<T> {
        self.param_and_offset(p).1
    }

    /// **`p`'s distance from the line**: `|(p − origin) × dir| / |dir|`,
    /// correct for any nonzero `dir`. The metric reading of a point
    /// against an axis, beside [`Self::height`]; a reader of the distance
    /// alone reads this rather than [`Self::offset`]'s norm.
    ///
    /// Its width at `Interval`, against the other spellings (mean widths
    /// over 2000 random tilted axes normalized at `Interval`, origins to
    /// ±500 m): tight where the point carries width, since the cross
    /// product names `w = p − origin` once per component; about twice a
    /// unit read's where only the axis does, since it divides by `|dir|`.
    /// The unit read (`|w × dir|` alone) is no option here: a stored
    /// carrier axis is unit only to the convention's ~1e-10 in `|dir|²`,
    /// and a unit read of one is wrong by more than the band.
    ///
    /// | point | axis | this | `\|w × dir\|` (unit read) | `offset(p).norm()` |
    /// |---|---|---|---|---|
    /// | exact | rounding | 3.4e-15 | 1.9e-15 | 2.9e-15 |
    /// | exact | ±1e-12 | 5.5e-12 | 3.2e-12 | 5.5e-12 |
    /// | ±1e-9 | rounding | 3.3e-9 | 3.3e-9 | 5.2e-9 |
    /// | ±1e-9 | ±1e-12 | 3.3e-9 | 3.3e-9 | 5.2e-9 |
    #[must_use]
    pub fn distance(&self, p: Point3<T>) -> T {
        self.height_and_distance(p).1
    }

    /// **`p`'s height along the line**: `(p − origin)·dir / |dir|`,
    /// metres from `origin`, correct for any nonzero `dir`. Where `dir`
    /// is unit it is [`Self::param`]; it divides by `|dir|` where `param`
    /// divides by `|dir|²`. Where only the axis carries width it is
    /// between the two, about 1.5× a unit read; where the point does,
    /// all three agree:
    ///
    /// | point | axis | this | `w·dir` (unit read) | `w·dir / \|dir\|²` |
    /// |---|---|---|---|---|
    /// | exact | rounding | 2.2e-15 | 1.2e-15 | 2.7e-15 |
    /// | exact | ±1e-12 | 4.4e-12 | 3.0e-12 | 5.9e-12 |
    /// | ±1e-9 | rounding | 3.1e-9 | 3.1e-9 | 3.1e-9 |
    /// | ±1e-9 | ±1e-12 | 3.1e-9 | 3.1e-9 | 3.1e-9 |
    #[must_use]
    pub fn height(&self, p: Point3<T>) -> T {
        self.height_and_distance(p).0
    }

    /// **`p`'s height and distance together** ([`Self::height`],
    /// [`Self::distance`]) from one `w = p − origin` and one `|dir|`: a
    /// point's place on an axis and its radius about it.
    #[must_use]
    pub fn height_and_distance(&self, p: Point3<T>) -> (T, T) {
        let w = p - self.origin;
        let len = self.dir.get().norm();
        (
            w.dot(self.dir.get()) / len,
            w.cross(self.dir.get()).norm() / len,
        )
    }

    /// **`p`'s parameter and offset together**: [`Self::param`]'s `t` and
    /// [`Self::offset`]'s `w − dir·t`, from one `w = p − origin` and one
    /// `t`, so a reader of both (a point's height on an axis and its
    /// radial part) reads them consistent with each other and with the
    /// two readings alone, bit for bit. `t` is a length along the line
    /// only where `dir` is unit.
    #[must_use]
    pub fn param_and_offset(&self, p: Point3<T>) -> (T, Vec3<T>) {
        let w = p - self.origin;
        let t = self.coefficient(w);
        (t, w - self.dir.get() * t)
    }

    /// **`p`'s foot on the plane through `origin` square to the line**:
    /// `p` less `p − origin` [projected](Vec3::project_onto) onto `dir`,
    /// the line read as that plane's normal.
    #[must_use]
    pub fn square_foot(&self, p: Point3<T>) -> Point3<T> {
        p - (p - self.origin).project_onto(self.dir.get())
    }
}

#[cfg(any(test, feature = "test-support"))]
/// **A stated `f64` direction as the witness, failing loud**: `dir` kept
/// bit for bit where it is unit within its own rounding
/// ([`UnitVec3::stated`]), so every reading pinned to the stated bits
/// reads them. A `dir` that is not unit to rounding is a caller's chord
/// or a typo, never a direction a line can square in silence: a debug
/// assertion, and in a release build the direction poisoned, which the
/// predicate layer refuses. A construction holding a [`UnitVec3`] builds
/// its line itself, and one holding a chord takes [`Line::chord`]. Test
/// builds only: at the file boundary the import takes
/// [`UnitVec3::stated`]'s `None` and refuses typed, and a kernel
/// construction mints its direction.
#[must_use]
pub fn stated_direction(dir: Vec3<f64>) -> UnitVec3<f64> {
    UnitVec3::stated(dir).unwrap_or_else(|| {
        debug_assert!(
            false,
            "a line's stated direction {dir:?} is not unit to rounding"
        );
        UnitVec3::squared(Vec3::new(f64::NAN, f64::NAN, f64::NAN))
    })
}

/// **A half-line**: [`Ray::line`] read forward from its start, the point
/// `origin + dir·t` ahead at an advance `t` past the start's and behind
/// before it. The start is the line's origin (advance `0`) unless the
/// ray is built [starting](Ray::starting) elsewhere on its line: a ray
/// built through a point it is aimed at keeps that point as its origin,
/// so every reading on its line is taken from there and not from a
/// start derived from it. An advance is a length, as [`Line::param`]'s
/// parameter is: the ray's direction is a [`UnitVec3`].
/// A root's forward reading is [`Ray::ahead`], decided under the
/// reader's own row. The touch analysis decides its own ahead readings
/// through its verdict door (`topo` `link.rs`'s `ahead`, whose doc says
/// how they differ, and which of them is this one's twin).
#[derive(Clone, Copy, Debug)]
pub struct Ray<T: Real> {
    /// The line the ray runs along.
    line: Line<T>,
    /// The advance the ray starts at on its line: zero at the line's
    /// origin.
    start: T,
}

impl<T: Real> Ray<T> {
    /// The ray from `origin` along `dir`, its advance in metres.
    #[must_use]
    pub fn new(origin: Point3<T>, dir: UnitVec3<T>) -> Self {
        Self::starting(origin, dir, T::zero())
    }

    /// The ray along `dir` on the line through `origin` that starts at
    /// advance `start`, the point `origin + dir·start`: `origin` is a
    /// point of its line, ahead of the start where `start` is negative.
    #[must_use]
    pub fn starting(origin: Point3<T>, dir: UnitVec3<T>, start: T) -> Self {
        Self {
            line: Line { origin, dir },
            start,
        }
    }

    /// **The line the ray runs along**, for readings taken on the whole
    /// line (a carrier's roots, an edge's closest approach), each an
    /// advance from the line's origin. That origin is a point of the
    /// line and not where the ray begins: the ray begins at
    /// [`Ray::start`], the point [`Ray::start_point`].
    #[must_use]
    pub fn line(&self) -> Line<T> {
        self.line
    }

    /// The advance the ray starts at: `0` at its line's origin.
    #[must_use]
    pub fn start(&self) -> T {
        self.start
    }

    /// The point the ray starts at: its line's origin itself where the
    /// start is exactly zero ([`Ray::from_start`]).
    #[must_use]
    pub fn start_point(&self) -> Point3<T> {
        if geom_core::is_exact_zero(self.start) {
            self.line.origin
        } else {
            self.line.at(self.start)
        }
    }

    /// **The advance `reach` past the ray's start.** The one place the
    /// start is added to or taken from an advance, with
    /// [`Ray::past_start`]: an exactly zero start
    /// ([`geom_core::is_exact_zero`]) is not added, since `x + 0` is `x`,
    /// so a ray from its line's origin reads `reach` itself, the bits and
    /// the expression a reader held before a ray could start elsewhere.
    #[must_use]
    pub fn from_start(&self, reach: T) -> T {
        if geom_core::is_exact_zero(self.start) {
            reach
        } else {
            self.start + reach
        }
    }

    /// **How far advance `at` lies past the ray's start**, negative
    /// behind it: `at` less the start, the start not subtracted where it
    /// is exactly zero ([`Ray::from_start`]).
    #[must_use]
    pub fn past_start(&self, at: T) -> T {
        if geom_core::is_exact_zero(self.start) {
            at
        } else {
            at - self.start
        }
    }
}

impl<T: Decide> Ray<T> {
    /// **Whether advance `at` lies ahead of the ray's start**, decided
    /// under the reader's own `site`: `Positive` ahead, `Negative` behind,
    /// `Zero` at the start. Each reader keeps its own policy for `Zero`
    /// and for an undecided reading.
    ///
    /// `at` is a parameter on this ray's own line (`origin + dir·at`), and
    /// the margin decided is how far `at` lies past the start
    /// ([`Ray::past_start`]), in units of `|dir|` (the type's doc). The
    /// method takes the parameter, not a point, because every reader
    /// holds only a parameter computed on [`Ray::line`]: a root against a
    /// carrier (`line_*_roots`), or the closest-approach span of an
    /// edge's passage. No point is minted before the forward test. The
    /// ray does not re-derive `at`; a reader that passes a parameter of
    /// another line decides nothing about this ray.
    ///
    /// Of the touch analysis's ahead readings (`LINK_AHEAD`), only its
    /// face sector's plain-band test comes here; `topo` `link.rs`'s
    /// `ahead` says why the others do not.
    ///
    /// # Errors
    ///
    /// The site's escalation where the margin is in band.
    pub fn ahead<N: geom_core::decision::Names>(
        &self,
        at: T,
        site: N,
        band: Band,
    ) -> Result<Sign, N::Escalation> {
        geom_core::k_stats::decide(site, Margin::of(self.past_start(at)), band)
    }
}

impl<T: Real> Curve3<T> {
    /// The line `origin + dir·t` as a carrier, `t` arc length.
    #[must_use]
    pub fn line(origin: Point3<T>, dir: UnitVec3<T>) -> Self {
        Self::Line(Line { origin, dir })
    }

    /// **Whether the carrier is straight, read as its line**: `Some` for
    /// a `Line`, whose [`Line`] is the carrier's own parameterization
    /// (`self.eval(t) == origin + dir·t`), and `None` for every kind that
    /// bends. The one reading of straightness: matched exhaustively, so a
    /// new kind, or a kind that comes to read as straight, decides here.
    #[must_use]
    pub fn as_line(&self) -> Option<Line<T>> {
        match *self {
            Curve3::Line(line) => Some(line),
            Curve3::Circle(_)
            | Curve3::Ellipse(_)
            | Curve3::Spiric { .. }
            | Curve3::Nurbs(_)
            | Curve3::Periodic(_) => None,
        }
    }

    /// **The carrier's period, where its parameter repeats**: a circle's
    /// and an ellipse's ([`Circle::period`], [`Ellipse::period`]) and a
    /// spiric oval's ([`spiric_period`]) and a periodic cubic's
    /// ([`PeriodicNurbs3::period`]), each kind's own statement; a line
    /// and a clamped spline do not repeat (`None`).
    /// Matched exhaustively over the kinds. A renaming by whole periods,
    /// or a reading on a copy a period away ([`Period::span_margins`]),
    /// reads it.
    #[must_use]
    pub fn period(&self) -> Option<Period<T>> {
        match self {
            Curve3::Circle(c) => Some(c.period()),
            Curve3::Ellipse(e) => Some(e.period()),
            Curve3::Spiric { .. } => Some(spiric_period()),
            Curve3::Periodic(p) => Some(Period::new(p.period())),
            Curve3::Line(_) | Curve3::Nurbs(_) => None,
        }
    }

    /// **A spline's knot spans' ends**, ascending in the carrier's
    /// parameter: a clamped one's over its domain, a loop's over its base
    /// turn ([`PeriodicNurbs3::turn_breaks_in`]). `None` for a closed form,
    /// which is one piece.
    #[must_use]
    pub fn knot_breaks(&self) -> Option<Vec<T>> {
        match self {
            Curve3::Nurbs(net) => Some(net.knot_values().breakpoints().collect()),
            Curve3::Periodic(turn) => Some(turn.turn_breaks_in()),
            Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
                None
            }
        }
    }

    /// **The carrier read as a circle**: its own [`Circle`] (the sibling of
    /// [`Self::as_line`]), `None` for
    /// every other kind.
    #[must_use]
    pub fn as_circle(&self) -> Option<&Circle<T>> {
        match self {
            Self::Circle(c) => Some(c),
            Self::Line(_)
            | Self::Ellipse(_)
            | Self::Spiric { .. }
            | Self::Nurbs(_)
            | Self::Periodic(_) => None,
        }
    }

    /// **The carrier read as a periodic cubic**: its own
    /// [`PeriodicNurbs3`], `None` for every other kind.
    #[must_use]
    pub fn as_periodic(&self) -> Option<&PeriodicNurbs3<T>> {
        match self {
            Self::Periodic(p) => Some(p),
            Self::Line(_)
            | Self::Circle(_)
            | Self::Ellipse(_)
            | Self::Spiric { .. }
            | Self::Nurbs(_) => None,
        }
    }

    /// **The net that holds a whole spline carrier**: a clamped spline's
    /// own, and a periodic cubic's base opening
    /// ([`PeriodicNurbs3::whole_loop`]), whose hull holds the whole
    /// loop. `None` for the closed forms. For a reading that depends on
    /// neither a span nor the parameter; a reader of a span asks
    /// [`Self::clamped_net`], and one of the carrier's rates or its length
    /// [`crate::carrier_speed`].
    #[must_use]
    pub fn whole_net(&self) -> Option<&NurbsCurve3<T>> {
        match self {
            Self::Nurbs(n) => Some(n),
            Self::Periodic(p) => Some(p.whole_loop()),
            Self::Line(_) | Self::Circle(_) | Self::Ellipse(_) | Self::Spiric { .. } => None,
        }
    }

    /// **The carrier's placement**: a conic's own [`Frame`], and a
    /// spiric's torus's (centre, axis and seam). `None` for a line and a
    /// spline.
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    pub fn frame(&self) -> Option<Frame<T>> {
        match *self {
            Self::Circle(c) => Some(c.frame()),
            Self::Ellipse(e) => Some(e.frame()),
            Self::Spiric { frame, .. } => Some(frame),
            Self::Line(_) | Self::Nurbs(_) | Self::Periodic(_) => None,
        }
    }

    /// Whether the carrier bends: it does not read as a line
    /// ([`Self::as_line`]). A curved span's chord midpoint is off it, and
    /// its chord is not its extent.
    #[must_use]
    pub fn is_curved(&self) -> bool {
        self.as_line().is_none()
    }

    /// **The carrier's stored data** — the one walk of the analytic
    /// kinds' fields, which each reader that visits them field by field
    /// folds with its own question (a poison read, a hash key), and the
    /// payload of the spline kind: the curve half of
    /// [`crate::Surface::data`].
    ///
    /// The variants are destructured without `..`, so a field a variant
    /// gains is a compile error here rather than a datum every reader
    /// silently skips; a kind that is not read as fields is a new
    /// [`CurveData`] arm, which every reader matches exhaustively. A field
    /// that takes a kind past the walk's width is caught later, by the
    /// build that first instantiates the walk (`AnalyticData::new`'s
    /// bound), which `cargo check` does not reach.
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    pub fn data(&self) -> CurveData<'_, T> {
        use crate::AnalyticData;
        use crate::DatumValue::{Direction, Held, Point, Scalar};
        use CurveDatum as D;
        CurveData::Analytic(match *self {
            Curve3::Line(Line { origin, dir }) => {
                AnalyticData::new([(D::Origin, Point(origin)), (D::Dir, Direction(dir.get()))])
            }
            Curve3::Circle(c) => {
                let f = c.frame();
                AnalyticData::new([
                    (D::Center, Point(f.origin())),
                    (D::Axis, Direction(f.axis())),
                    (D::Radius, Held(c.radius())),
                    (D::URef, Direction(f.u_ref())),
                ])
            }
            // The one point an ellipse stores, named for what it is.
            Curve3::Ellipse(e) => {
                let conic::Stored {
                    datum,
                    at,
                    axis,
                    u_ref,
                    phase,
                } = e.stored();
                let walk = [
                    (datum, Point(at)),
                    (D::Axis, Direction(axis)),
                    (D::SemiU, Held(e.semi_u())),
                    (D::SemiV, Held(e.semi_v())),
                    (D::URef, Direction(u_ref)),
                ];
                // An ellipse held on its arc stores where on itself its
                // anchor sits; one held at its centre stores no such thing.
                match phase {
                    Some(phase) => {
                        let [a, b, c, d, f] = walk;
                        AnalyticData::new([a, b, c, d, f, (D::Phase, Direction(phase))])
                    }
                    None => AnalyticData::new(walk),
                }
            }
            Curve3::Spiric {
                frame,
                ring: torus_ring,
                offset,
            } => {
                let major_radius = torus_ring.major_radius();
                let minor_radius = torus_ring.minor_radius();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                AnalyticData::new([
                    (D::Center, Point(center)),
                    (D::Axis, Direction(axis)),
                    (D::URef, Direction(u_ref)),
                    (D::MajorRadius, Held(major_radius)),
                    (D::MinorRadius, Held(minor_radius)),
                    (D::Offset, Scalar(offset)),
                ])
            }
            Curve3::Nurbs(ref n) => return CurveData::Nurbs(n),
            Curve3::Periodic(ref n) => return CurveData::Periodic(n),
        })
    }
}

/// **A point's direction in a spiric's tube section**: `(h, ρ − R)` in
/// the meridian half-plane through `p`, `h = (p − center)·axis` and `ρ`
/// its distance from the axis, whose angle is the point's minor angle.
fn tube_section<T: Decide>(
    center: Point3<T>,
    axis: UnitVec3<T>,
    major_radius: T,
    p: Point3<T>,
) -> Azimuth<T> {
    let (h, rho) = Line {
        origin: center,
        dir: axis,
    }
    .height_and_distance(p);
    Azimuth::tube(h, rho, major_radius)
}

impl<T: Decide> Curve3<T> {
    /// **`t` renamed by whole turns to within half a turn of
    /// `reference`** on a closed carrier ([`Period::near`]), `t` itself
    /// on an open one.
    #[must_use]
    pub fn branch_near(&self, t: T, reference: T) -> T {
        self.period().map_or(t, |p| p.near(t, reference))
    }

    /// **The direction of `p` about a closed carrier's centre**, whose
    /// angle ([`Azimuth::near`]) is the parameter of `p` for a point of
    /// the carrier: a conic's [`Conic::azimuth`], and on a spiric the
    /// tube's section, `(h, ρ − R)` in the meridian half-plane with
    /// `h = (p − center)·axis` and `ρ` the distance from the axis. It
    /// answers the point's minor angle on either oval: which oval the
    /// carrier names is the mint's decision. `None` on a line and a
    /// spline, whose parameter is not an angle.
    #[must_use]
    pub fn azimuth(&self, p: Point3<T>) -> Option<Azimuth<T>> {
        match self {
            Curve3::Circle(c) => Some(c.azimuth(p)),
            Curve3::Ellipse(e) => Some(e.azimuth(p)),
            Curve3::Spiric { frame, ring, .. } => {
                let major_radius = ring.major_radius();
                let (center, axis) = (frame.origin(), frame.axis_unit());
                Some(tube_section(center, axis, major_radius, p))
            }
            Curve3::Line(_) | Curve3::Nurbs(_) | Curve3::Periodic(_) => None,
        }
    }

    /// **The parameter of a point on this carrier within half a turn of
    /// `near`**: a line's projection ([`Line::param`], `near` unused), a
    /// closed carrier's [direction](Self::azimuth) read [near](Azimuth::near)
    /// `near`, and `None` on a spline, whose inversion is a solve
    /// (`project`). Half a turn from `near`, the tie reads `near + π`.
    ///
    /// Off the carrier it answers about `p`'s radial projection (the
    /// line's axial one), and at a closed carrier's centre, a direction
    /// of no length, `near` itself: the caller owes the point on the
    /// carrier. A point with a component that is not finite reads NaN. The answer depends on `near` only through
    /// the whole number of turns, so two anchors within half a turn of
    /// the point's parameter read it bit for bit alike.
    #[must_use]
    pub fn param_near(&self, p: Point3<T>, near: T) -> Option<T> {
        match self {
            Curve3::Line(line) => Some(line.param(p)),
            _ => Some(self.azimuth(p)?.near(near)),
        }
    }

    /// **The parameter that a run along the carrier from `from` to `p` ends
    /// at**, the shorter way round: the copy an extent is formed on
    /// ([`Period::beside`]). A point that is only placed on the carrier is
    /// [`Self::param_near`]'s.
    #[must_use]
    pub fn param_beside(&self, p: Point3<T>, from: T) -> Option<T> {
        match self {
            Curve3::Line(line) => Some(line.param(p)),
            _ => Some(self.azimuth(p)?.beside(from)),
        }
    }

    /// The one deciding door into [`Curve3::Ellipse`]: refuses a frame
    /// with no basis. Its semi-axes are [`Size`]s, whose existence the
    /// caller's pose decided before it minted them (DESIGN `[sizes]`: no
    /// band at a conic's door). Equal or near-equal semi-axes are a genuine
    /// `Ellipse`: the caller's pose decides the kind once (a square
    /// section is its `Circle`, a definitely-off-square one this door's
    /// `Ellipse`, however near-circular). The semi-axes come in either
    /// order: `u_ref` is a principal direction, along either, and on a
    /// near-circular ellipse it is the caller's frame, never a reading
    /// of which semi-axis is larger.
    ///
    /// - `EllipseFrame::Basis` — the normal's length and `u_ref`'s part square
    ///   to it, decided dimensionless (at the least band): a direction
    ///   each required; zero, underflowed or not finite ⇒
    ///   [`EllipseInvalid::Frame`], its error
    ///   [`UnitVec3Error::Escalated`](geom_core::UnitVec3Error::Escalated)
    ///   where an enclosure straddles zero ([`EllipseInvalid::escalation`]).
    ///
    /// The frame is minted unit and orthonormal from those directions, so
    /// no tilt of `u_ref` off square is read here: its part square to the
    /// normal is the seam.
    ///
    /// # Errors
    ///
    /// [`EllipseInvalid`] — see each variant.
    pub fn ellipse(
        center: Point3<T>,
        axis: Vec3<T>,
        semi_u: Size<T>,
        semi_v: Size<T>,
        u_ref: Vec3<T>,
    ) -> Result<Self, EllipseInvalid> {
        Ok(Curve3::Ellipse(Ellipse::new(
            Self::conic_frame(center, axis, u_ref)?,
            semi_u,
            semi_v,
        )))
    }

    /// **[`Curve3::ellipse`] for an ellipse held on its arc**
    /// ([`Ellipse::anchored`]): `anchor` its vertex on the seam, `toward`
    /// the principal direction from the centre to it, `semi_u` along
    /// that direction. The same refusal under the same row.
    ///
    /// # Errors
    ///
    /// As [`Curve3::ellipse`].
    pub fn ellipse_anchored(
        anchor: Point3<T>,
        axis: Vec3<T>,
        toward: Vec3<T>,
        (semi_u, semi_v): (Size<T>, Size<T>),
    ) -> Result<Self, EllipseInvalid> {
        Ok(Curve3::Ellipse(Ellipse::anchored_on(
            Self::conic_frame(anchor, axis, toward)?,
            semi_u,
            semi_v,
        )))
    }

    /// **[`Curve3::ellipse_anchored`] at a general point of the arc**
    /// ([`Ellipse::anchored_at`]): `anchor` a point of the ellipse,
    /// `principal` a principal direction with `semi_u` along it, and
    /// `phase` the `(cos θ₀, sin θ₀)` of the anchor's eccentric anomaly
    /// from it, a unit pair. The parameter is zero at the anchor. The same
    /// refusal under the same row.
    ///
    /// # Errors
    ///
    /// As [`Curve3::ellipse`].
    pub fn ellipse_anchored_at(
        anchor: Point3<T>,
        axis: Vec3<T>,
        principal: Vec3<T>,
        semi: (Size<T>, Size<T>),
        phase: (T, T),
    ) -> Result<Self, EllipseInvalid> {
        Ok(Curve3::Ellipse(Ellipse::anchored_at(
            Self::conic_frame(anchor, axis, principal)?,
            semi,
            phase,
        )))
    }

    /// **An ellipse's frame, minted decided** (`EllipseFrame::Basis`): the
    /// normal's direction and `u_ref`'s part square to it, each length
    /// decided ([`RigidMotion::from_axis_and_reference`]). A direction
    /// carries no metres, so its length is decided dimensionless, at the
    /// least band ([`Band::least`]): any length the format holds is a
    /// direction, a 1e-12-long axis among them, and only a zero (or one
    /// under the format) refuses, or escalates where an enclosure
    /// straddles it. It is [`Frame::new`]'s arithmetic step for step, so
    /// the frame is that door's bit for bit; a degenerate one
    /// refuses typed ([`EllipseInvalid::Frame`]) where the undecided
    /// square poisoned it.
    ///
    /// **The reference's tilt off the normal is decided at its rounding**
    /// (`EllipseFrame::Reference`): the least band admits a reference
    /// along the normal whose residual is rounding alone, and that
    /// residual's direction, the ellipse's major direction, would be
    /// noise. So the reference's sine off the normal, `|u − n(n·u)| / |u|`
    /// (dimensionless, as the lengths are), is decided against the
    /// rounding a computed residual carries ([`Band::rounding`]), and
    /// refuses as no basis ([`EllipseInvalid::Frame`] under
    /// [`OrthoAxis::V`](geom_core::OrthoAxis::V), escalated in that band).
    fn conic_frame(
        origin: Point3<T>,
        axis: Vec3<T>,
        u_ref: Vec3<T>,
    ) -> Result<Frame<T>, EllipseInvalid> {
        let motion = RigidMotion::from_axis_and_reference(
            origin,
            axis,
            u_ref,
            EllipseFrame::Basis,
            Band::least(),
        )
        .map_err(EllipseInvalid::Frame)?;
        let n = motion.w().get();
        let sine = (u_ref - n * n.dot(u_ref)).norm() / u_ref.norm();
        let refused = |error| {
            EllipseInvalid::Frame(OrthonormalizeError {
                axis: geom_core::OrthoAxis::V,
                error,
            })
        };
        match geom_core::k_stats::decide(
            EllipseFrame::Reference,
            Margin::of(sine),
            Band::rounding(),
        ) {
            Ok(Sign::Positive) => Ok(Frame::of_motion(&motion)),
            Ok(Sign::Zero | Sign::Negative) => Err(refused(geom_core::UnitVec3Error::Degenerate)),
            Err(diag) => Err(refused(geom_core::UnitVec3Error::Escalated(diag.erased()))),
        }
    }

    /// The one deciding door into [`Curve3::Spiric`]: the section of
    /// the ring torus `ring` (its radii as the torus holds them, decided
    /// there) by the axis-parallel plane at `offset`, refusing a plane
    /// through the axis, a stand-off at or past the inner equator, and a
    /// cutting plane not parallel to the axis, each through a named
    /// trilean:
    ///
    /// - the regime, [`spiric_regime`] at no swing under
    ///   [`SpiricReader::Mint`]: two ovals required;
    ///   through the axis ⇒ [`SpiricInvalid::ThroughAxis`] (one kind per
    ///   configuration, most exact first: that oval is a `Circle`); at
    ///   or past the inner equator ⇒ [`SpiricInvalid::NotTwoOvals`].
    /// - `SpiricFrame::Orthogonal` — margin `axis · u_ref` levered at
    ///   `major_radius + minor_radius` (m, the farthest point the
    ///   frame places): Zero required; else
    ///   [`SpiricInvalid::FrameNotOrthogonal`].
    ///
    /// In-band or poison on any of them ⇒ [`SpiricInvalid::Escalated`].
    ///
    /// - `SpiricFrame::Basis` — the axis's length and `u_ref`'s part square to
    ///   it, decided dimensionless (at the least band): a direction each
    ///   required; zero, underflowed or not finite ⇒
    ///   [`SpiricInvalid::Frame`], its error
    ///   [`UnitVec3Error::Escalated`](geom_core::UnitVec3Error::Escalated)
    ///   where an enclosure straddles zero ([`SpiricInvalid::escalation`]),
    ///   not [`SpiricInvalid::Escalated`].
    ///
    /// The frame is minted unit and orthonormal from those directions.
    ///
    /// # Errors
    ///
    /// [`SpiricInvalid`] — see each variant.
    pub fn spiric(
        center: Point3<T>,
        axis: Vec3<T>,
        u_ref: Vec3<T>,
        ring: crate::RingTorus<T>,
        offset: T,
        band: Band,
    ) -> Result<Self, SpiricInvalid> {
        use geom_core::k_stats::decide;
        let (major_radius, minor_radius) = (ring.major_radius(), ring.minor_radius());
        match spiric_regime(ring, offset, T::zero(), SpiricReader::Mint.sites(), band) {
            Ok(SpiricRegime::TwoOvals) => {}
            Ok(SpiricRegime::ThroughAxis) => return Err(SpiricInvalid::ThroughAxis),
            Ok(SpiricRegime::PastInnerEquator) => return Err(SpiricInvalid::NotTwoOvals),
            Err(why) => return Err(SpiricInvalid::Escalated(why.erased())),
        }
        match decide(
            SpiricFrame::Orthogonal,
            // The torus's ball, `R + r` about its centre: the bounded
            // carrier this curve lies on, its tube's (`Cover::tube`) for a
            // unit frame. `geom` sits below `geom_brep`, so the extent
            // home's `ExtentBall::of_cover` is out of reach here.
            Margin::levered(
                axis.dot(u_ref),
                geom_core::Lever::of_consumed_extent(major_radius + minor_radius),
            ),
            band,
        ) {
            Ok(Sign::Zero) => {}
            Ok(Sign::Positive | Sign::Negative) => return Err(SpiricInvalid::FrameNotOrthogonal),
            Err(diag) => return Err(SpiricInvalid::Escalated(diag.erased())),
        }
        // The frame minted decided (`SpiricFrame::Basis`): `Frame::new`'s
        // arithmetic step for step, refusing typed where it poisoned. Its
        // directions' lengths are decided dimensionless, at the least band,
        // as the ellipse's are ([`Self::conic_frame`]); the seam's tilt off
        // square was decided in metres above (`SpiricFrame::Orthogonal`).
        let frame = RigidMotion::from_axis_and_reference(
            center,
            axis,
            u_ref,
            SpiricFrame::Basis,
            Band::least(),
        )
        .map_err(SpiricInvalid::Frame)?;
        Ok(Curve3::Spiric {
            frame: crate::Frame::of_motion(&frame),
            ring,
            offset,
        })
    }
}

impl<T: Real> Curve3<T> {
    /// A [`Curve3::Spiric`]'s torus, the ring it holds; `None` for every
    /// other kind.
    #[must_use]
    pub fn spiric_torus(&self) -> Option<crate::RingTorus<T>> {
        match *self {
            Self::Spiric { ring, .. } => Some(ring),
            _ => None,
        }
    }
}

impl<T: Real> Curve3<T> {
    /// **The same locus run back**: the carrier whose point at `t` is
    /// this one's at `−t`, so the interval `[t0, t1]` read forward here
    /// is `[−t1, −t0]` there. The one statement of the reversal: a line
    /// flips its direction; a circle and an ellipse flip their axis (θ ↦
    /// −θ about the flipped axis, `v_ref = axis × u_ref` flipping with
    /// it); a spiric flips its axis, its `u_ref` and its offset, the
    /// two spellings its docs name as one oval in opposite senses; a
    /// NURBS reverses its net onto its negated knots
    /// ([`NurbsCurve3::reversed`]); a periodic cubic is the same data
    /// read back ([`PeriodicNurbs3::reversed`]).
    ///
    /// Total, and no arm rounds a number it stores: applied twice it gives
    /// the source, but for a `-0.0` knot or spiric offset, which comes back
    /// `+0.0`. An evaluation does round, so the point read here at `t` and
    /// the source's at `−t` can differ by about `1e-15` of the curve's size.
    #[must_use]
    pub fn reversed(&self) -> Self {
        match self.clone() {
            Curve3::Line(Line { origin, dir }) => Curve3::line(origin, -dir),
            // The seam is kept, so the point at parameter zero is too.
            // A circle's frame stands at its centre, so the frame's
            // reversal is the circle run back; an ellipse's may stand
            // on its arc, and it has a door of its own.
            Curve3::Circle(c) => Curve3::Circle(c.placed(Frame::reversed)),
            Curve3::Ellipse(e) => Curve3::Ellipse(e.reversed()),
            Curve3::Spiric {
                frame: carrier_frame,
                ring,
                offset,
            } => {
                // The axis and the seam both run back, `v` kept: a signed
                // permutation of the stored frame, nothing squared.
                let turned = carrier_frame
                    .motion()
                    .with_signed_axes((0, true), (1, false))
                    .unwrap_or_else(|| unreachable!("u and v are two axes"));
                Curve3::Spiric {
                    frame: crate::Frame::of_motion(&turned),
                    ring,
                    offset: T::zero() - offset,
                }
            }
            Curve3::Nurbs(n) => Curve3::Nurbs(Arc::new(n.reversed())),
            Curve3::Periodic(p) => Curve3::Periodic(Arc::new(p.reversed())),
        }
    }
}

impl<T: Real> Curve3<T> {
    /// **The same carrier moved by `by`**: every point shifted, every
    /// size and direction kept. What a deciding door decides is sizes
    /// and directions alone, so the moved carrier is one the door that
    /// built this one admits. `None` for a NURBS, whose control points
    /// a move would rewrite.
    #[must_use]
    pub fn translated(&self, by: Vec3<T>) -> Option<Self> {
        Some(match self.clone() {
            Curve3::Line(Line { origin, dir }) => Curve3::line(origin + by, dir),
            Curve3::Circle(c) => Curve3::Circle(c.placed(|f| f.translated(by))),
            Curve3::Ellipse(e) => Curve3::Ellipse(e.translated(by)),
            Curve3::Spiric {
                frame: carrier_frame,
                ring,
                offset,
            } => {
                // A translation keeps the frame's axes as they are.
                Curve3::Spiric {
                    frame: carrier_frame.translated(by),
                    ring,
                    offset,
                }
            }
            Curve3::Nurbs(_) | Curve3::Periodic(_) => return None,
        })
    }
}

impl<T: Real> Curve3<T> {
    /// **A circle carrier's point at parameter `t`**, from its frame and
    /// radius:
    /// [`Conic::point_at`] on the circle they make, the very expression
    /// [`Curve3::eval`] and [`Curve3::ders1`] reach, so a caller that
    /// builds a point here builds the node either would: node ids are
    /// content hashes, so a caller's point and the certifier's are one
    /// node by this delegation, not by a transcription kept in step.
    ///
    /// Its own bound is [`Real`] alone: `eval` carries [`SpanLocate`] for
    /// its `Nurbs` arm's sealed span selection, and evaluation-code
    /// discipline forbids a generic caller from carrying a second bound
    /// beside `Real` to reach it.
    pub fn circle_at(frame: &Frame<T>, radius: Size<T>, t: T) -> Point3<T> {
        Circle::new(*frame, radius).point_at(t)
    }
}

/// **A conic's period**, one turn: a circle's or an ellipse's parameter
/// is an angle ([`Conic`]), so a parameter names its point modulo `τ`. A
/// free function, not a [`Conic`] method, so no implementor restates it.
pub fn conic_period<T: Real>() -> Period<T> {
    Period::angle()
}

/// **A spiric oval's period**, one turn: its parameter is the torus's
/// minor angle ([`Curve3::Spiric`]), so a parameter names its point
/// modulo `τ`.
pub fn spiric_period<T: Real>() -> Period<T> {
    Period::angle()
}

/// The range of a spiric's `f = √(ρ² − offset²)` over one period, as
/// `(f_min, f_max)` at `ρ = R ∓ r` — `f` is monotone in `ρ` and
/// `ρ ∈ [R − r, R + r]`. The plain roots of [`spiric_radicands`], read
/// by `topo`'s chord join, `geom-brep`'s pcurve cache and the spiric's
/// cover (`Curve3::cover_over`). Off-regime data (`ρ_min² < offset²`)
/// yields poison in `f_min`, as every evaluator does.
pub fn spiric_f_range<T: Real>(major: T, minor: T, offset: T) -> (T, T) {
    let (inner, outer) = spiric_radicands(major, minor, offset);
    (inner.sqrt(), outer.sqrt())
}

/// `(ρ_min² − offset², ρ_max² − offset²)` at `ρ = R ∓ r`: the two
/// radicands whose roots bound a spiric's `f` over a period
/// ([`spiric_radicand`] at `b = ∓r`).
fn spiric_radicands<T: Real>(major: T, minor: T, offset: T) -> (T, T) {
    (
        spiric_radicand(major, T::zero() - minor, offset),
        spiric_radicand(major, minor, offset),
    )
}

/// `ρ² − offset²` at `ρ = R + b`, posed as the product
/// `(ρ − |d|)·(ρ + |d|)`, never as a difference of squares, with `ρ`
/// carried as the unevaluated sum `s + e` of its rounded value and that
/// rounding's error (Knuth's two-sum). Near the fold `ρ` is close to
/// `|d|`: the squares would cancel and their rounding at the scale
/// `ρ² + d²` swamp the radicand, and `fl(R + b)` alone would leave its
/// own rounding in the factor that vanishes. With the sum, `s − |d|` is
/// exact there (Sterbenz) and `e` restores what `s` rounded away, so the
/// factor keeps its digits.
fn spiric_radicand<T: Real>(major: T, b: T, offset: T) -> T {
    let d = offset.abs();
    let s = major + b;
    let bb = s - major;
    let e = (major - (s - bb)) + (b - bb);
    ((s - d) + e) * (s + d)
}

/// **The spiric's rectangle over `span` as a cover**, the construction
/// `Curve3::cover_over`'s spiric arm meets with its tube. The point at
/// `v` is `c + n·d + m·f + a·(r·sin v)`, `n = u_ref`,
/// `m = axis × u_ref`, `a = axis`, with `f = √(ρ² − d²)` monotone in
/// `ρ = R + r·cos v`. So over the window `f` lies between its values at
/// the ends of `cos v`'s range there, and `sin v` in its own range
/// ([`ArcWindow::extent`](boxes::ArcWindow::extent), each a harmonic of
/// `v`), and the arc lies in the convex hull of the four corners. Over the
/// whole period the ranges are `[−1, 1]` and the rectangle is the
/// period's, `f` between [`spiric_f_range`]'s ends. `None` where a
/// corner is not a finite number (off-regime data roots at poison).
pub(crate) fn spiric_rectangle<T: Real>(
    center: Point3<T>,
    axis: Vec3<T>,
    u_ref: Vec3<T>,
    (major, minor): (T, T),
    offset: T,
    span: crate::cover::CoverSpan<T>,
) -> Option<crate::cover::Cover<T>> {
    let SpiricWindow { f, sin } = spiric_window(major, minor, offset, &span.arc_window());
    let m = axis.cross(u_ref);
    let base = center + u_ref * offset;
    let corners = [f.0, f.1]
        .into_iter()
        .flat_map(|f| [sin.0, sin.1].map(|s| base + m * f + axis * (minor * s)))
        .collect();
    crate::cover::Cover::net(corners)
}

/// **A spiric's two channels over a parameter window**: `f = √(ρ² − d²)`
/// at the two ends of `cos v`'s range there (`f` is monotone in
/// `ρ = R + r·cos v`), and `sin v`'s range, each a harmonic of `v`
/// ([`ArcWindow::extent`](boxes::ArcWindow::extent)); `f` read through
/// the precise radicand ([`spiric_radicand`]). The one home of the
/// spiric's window reading: the cover's rectangle ([`spiric_rectangle`])
/// and a chart image's box over a span (`geom-brep`'s
/// `Pcurve::chart_box`) are both built from it. Over a whole period the
/// ranges are `[−1, 1]` and `f`'s ends are [`spiric_f_range`]'s.
/// Off-regime data roots at poison.
pub fn spiric_window<T: Real>(
    major: T,
    minor: T,
    offset: T,
    arc: &boxes::ArcWindow<T>,
) -> SpiricWindow<T> {
    let (cos_lo, cos_hi) = arc.extent(T::zero(), T::one(), T::zero());
    let sin = arc.extent(T::zero(), T::zero(), T::one());
    let f = |c: T| spiric_radicand(major, minor * c, offset).sqrt();
    SpiricWindow {
        f: (f(cos_lo), f(cos_hi)),
        sin,
    }
}

/// [`spiric_window`]'s reading.
#[derive(Clone, Copy, Debug)]
pub struct SpiricWindow<T> {
    /// `f` at `cos v`'s lower and upper ends over the window: its range,
    /// in that order where the minor radius is positive.
    pub f: (T, T),
    /// `sin v`'s range over the window, `(lo, hi)`.
    pub sin: (T, T),
}

/// **Bounds on a spiric's speed and acceleration over a stretch of the
/// oval whose `ρ = R + r·cos v` lies in `[rho_lo, rho_hi]` and whose
/// `|sin v| ≤ sin_max`**, as `(S, A)` with `|C′| ≤ S` and `|C″| ≤ A`
/// there — the one spelling of both bounds, over a whole period
/// (`ρ ∈ [R − r, R + r]`, `sin_max = 1`: [`spiric_period_rate_bounds`]) or
/// over one piece of an arc (`topo`'s spiric crossing row, whose pieces
/// read their own window).
///
/// With `f = √(ρ² − d²)`, `ρ′ = −r·sin v` and `f′ = ρρ′/f`,
/// `C′ = m·f′ + axis·(r·cos v)`, so
/// `|C′|² = r²(cos²v + (ρ²/f²)·sin²v) = r²(1 + (d²/f²)·sin²v)`, largest
/// at the smallest `f`: `S = r·√(1 + (d·sin_max/f(rho_lo))²)` — over a
/// whole period, `r·(R − r)/f_min`. `C″ = m·f″ − axis·(r·sin v)` with
/// `f″ = (ρ′² + ρρ″)/f − (ρρ′)²/f³` and `|ρ″| ≤ r`:
/// `A = r·sin_max + (r²·sin_max² + r·rho_hi)/f(rho_lo) +
/// r²·rho_hi²·sin_max²/f(rho_lo)³`. The `sin` factor is what keeps a
/// near-tangent cut's pinch, where `f` is small but `ρ′` vanishes, from
/// charging its `1/f³` to the pieces about it. Generic so the interval
/// lane carries its enclosures; off-regime data (`rho_lo ≤ |d|`) yields
/// poison.
pub fn spiric_rate_bounds<T: Real>(
    minor: T,
    offset: T,
    (rho_lo, rho_hi): (T, T),
    sin_max: T,
) -> (T, T) {
    let f_lo = (rho_lo.powi(2) - offset.powi(2)).sqrt();
    let speed = minor * (T::one() + (offset * sin_max / f_lo).powi(2)).sqrt();
    let accel = minor * sin_max
        + (minor.powi(2) * sin_max.powi(2) + minor * rho_hi) / f_lo
        + minor.powi(2) * rho_hi.powi(2) * sin_max.powi(2) / f_lo.powi(3);
    (speed, accel)
}

/// [`spiric_rate_bounds`] over the window of the spiric `(R, r, d)` within
/// `reach` of `mid` in its parameter `v`: `cos v` and `sin v` each move at
/// most `reach` from their values at `mid`, which bounds `ρ` (held to
/// `[R − r, R + r]`) and `|sin v|` (held to 1) there. The one spelling of
/// that window, read by a piece of `topo`'s spiric arc (`reach` its half
/// width) and by [`crate::carrier_speed::turn_defect_speed_hi`] (`reach`
/// the turn defect's half width and its rounding allowance). Never more
/// than [`spiric_period_rate_bounds`]; finite on a window clear of a
/// tangent pinch.
pub fn spiric_window_rate_bounds<T: Real>(
    (major, minor, offset): (T, T, T),
    mid: T,
    reach: T,
) -> (T, T) {
    let one = T::one();
    let (sm, cm) = mid.sin_cos();
    let rho = (
        major + minor * (cm - reach).max(T::zero() - one),
        major + minor * (cm + reach).min(one),
    );
    let sin_max = (sm.abs() + reach).min(one);
    spiric_rate_bounds(minor, offset, rho, sin_max)
}

/// [`spiric_rate_bounds`] over a whole period of the spiric `(R, r,
/// d)`: `ρ ∈ [R − r, R + r]`, `sin_max = 1`. Generic, so a certified
/// reader carries its enclosures.
pub fn spiric_period_rate_bounds<T: Real>(major: T, minor: T, offset: T) -> (T, T) {
    spiric_rate_bounds(minor, offset, (major - minor, major + minor), T::one())
}

/// A closed-form `sup‖C″‖` for the spiric `(R, r, d)`, in metres per
/// radian squared — [`spiric_period_rate_bounds`]' second, read by the
/// mesh chord sizing. Plain
/// `f64`: a sizing quantity, conservative by the bound's own slack
/// rather than by rounding. Off-regime data (`f_min` poison or zero)
/// yields a non-finite answer, which every caller reads as a refusal
/// rather than a step.
#[must_use]
pub fn spiric_curvature_sup(major: f64, minor: f64, offset: f64) -> f64 {
    spiric_period_rate_bounds(major, minor, offset).1
}

/// The spiric's radial pair from `c = cos v`: `ρ = R + r·c` and
/// `f = √(ρ² − offset²)` — one `sqrt`, fixed order (D9). Shared by the
/// three evaluators so the radicand is spelled once; each evaluator
/// takes its one `sin_cos` itself. Public because the spiric's exact
/// CHART images are the same `f` in chart coordinates
/// (`geom_brep::SpiricImage`), and a second spelling of the radicand
/// is a second place for it to be wrong.
pub fn spiric_radial<T: Real>(major: T, minor: T, offset: T, c: T) -> (T, T) {
    let rho = major + minor * c;
    (rho, (rho.powi(2) - offset.powi(2)).sqrt())
}

/// **The sixth derivative of the spiric `C(v)`**, in metres per radian to
/// the sixth: what the distance from a quintic interpolant is proportional
/// to (STEP export's certificate). At an enclosure of a parameter window
/// it encloses the derivative over the window.
///
/// `C⁽⁶⁾ = m·f⁽⁶⁾ − axis·(r·sin v)`, and `f` follows from its square:
/// Leibniz's rule on `f·f = ρ² − d²`, for each `k ≥ 1`, gives
///
/// ```text
/// f·f⁽ᵏ⁾ = ½·( Σ_{j=0..k} C(k,j)·ρ⁽ʲ⁾ρ⁽ᵏ⁻ʲ⁾ − Σ_{j=1..k−1} C(k,j)·f⁽ʲ⁾f⁽ᵏ⁻ʲ⁾ )
/// ```
///
/// Off-regime data (`ρ ≤ |d|`) yields poison.
pub fn spiric_sixth_derivative<T: Real>(
    frame: &Frame<T>,
    ring: &crate::RingTorus<T>,
    offset: T,
    v: T,
) -> Vec3<T> {
    let r = ring.minor_radius();
    let ((s, c), m) = azimuth::basis(frame, v);
    let (rho0, f0) = spiric_radial(ring.major_radius(), r, offset, c);
    let (rs, rc) = (r * s, r * c);
    let rho = [rho0, -rs, -rc, rs, rc, -rs, -rc];
    let mut f = [f0; 7];
    for k in 1..=6_u32 {
        let of = |a: &[T; 7], from: u32, to: u32| {
            let mut sum = T::zero();
            let mut choose = 1;
            for j in 0..=k {
                if (from..=to).contains(&j) {
                    let pair = a[j as usize] * a[(k - j) as usize];
                    sum = sum + pair * T::from_f64(f64::from(choose));
                }
                choose = choose * (k - j) / (j + 1);
            }
            sum
        };
        f[k as usize] = (of(&rho, 0, k) - of(&f, 1, k - 1)) / (f0 * T::from_f64(2.0));
    }
    m * f[6] - frame.axis() * rs
}

impl<T: SpanLocate> Curve3<T> {
    /// **The clamped net a reader of the span `(t0, t1)` reads**: a
    /// clamped spline's own net, whatever the span; a periodic cubic's
    /// clamped view over the span ([`PeriodicNurbs3::clamped_view`]),
    /// whose interior knots are simple. `None` for the closed forms,
    /// which have no net.
    ///
    /// # Errors
    ///
    /// [`PeriodicViewError`] where a periodic cubic has no view over the
    /// span, an end that is no single point among them.
    pub fn clamped_net(
        &self,
        (t0, t1): (T, T),
    ) -> Option<Result<Arc<NurbsCurve3<T>>, PeriodicViewError>> {
        match self {
            Curve3::Nurbs(net) => Some(Ok(Arc::clone(net))),
            Curve3::Periodic(p) => Some(p.clamped_view((t0, t1)).map(Arc::new)),
            Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Spiric { .. } => {
                None
            }
        }
    }
}

impl Curve3<geom_core::Interval> {
    /// **The same curve, remembering what its net restricts**
    /// ([`NurbsCurve3::with_span_memo`], whose caller contract this
    /// shares: one question's edge, never a stored curve). A closed-form
    /// carrier and a periodic spline keep no memo and come back as they
    /// are.
    #[must_use]
    pub fn with_span_memo(&self) -> Self {
        match self {
            Curve3::Nurbs(n) => Curve3::Nurbs(Arc::new(n.with_span_memo())),
            other => other.clone(),
        }
    }
}

/// **Which side of a parameter a reading stands on**: the parameters
/// below it or those above it. A one-sided reading at a knot
/// ([`Curve3::ders1_from`]) reads the span on that side, and a window
/// held at a span's end reads the side its span runs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParamSide {
    /// The parameters below.
    Below,
    /// The parameters above.
    Above,
}

impl<T: SpanLocate> Curve3<T> {
    /// The point at parameter `t` (see the variant docs for each
    /// parameterization; the crate docs for units and periodicity).
    ///
    /// Evaluation orders (fixed, D9):
    /// - Line: `origin + dir·t` — one componentwise scale, one add.
    /// - Circle: `(s, c) = θ.sin_cos()`; `radial = u_ref·c + v_ref·s`
    ///   with `v_ref = axis × u_ref` (the cross's own fixed order);
    ///   result `center + radial·radius` — exactly as parenthesized.
    /// - Ellipse: `(s, c) = θ.sin_cos()`;
    ///   `center + (u_ref·(major·c) + v_ref·(minor·s))` with
    ///   `v_ref = axis × u_ref` — exactly as parenthesized (the per-axis
    ///   scales multiply the trig values first, then scale the frame
    ///   vectors).
    /// - Spiric: `(s, c) = v.sin_cos()`; `ρ = R + r·c`;
    ///   `f = (ρ² − offset²).sqrt()`; `m = axis × u_ref`;
    ///   `center + u_ref·offset + m·f + axis·(r·s)` — exactly as
    ///   parenthesized, one `sin_cos`, one `sqrt`, no branch.
    /// - Nurbs: the payload's [`NurbsCurve3::eval`] (span selection via
    ///   the sealed seam).
    pub fn eval(&self, t: T) -> Point3<T> {
        match self {
            Curve3::Line(line) => line.at(t),
            Curve3::Circle(c) => c.point_at(t),
            Curve3::Ellipse(e) => e.point_at(t),
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                let ((s, c), m) = azimuth::basis(frame, t);
                let (_, f) = spiric_radial(major_radius, minor_radius, *offset, c);
                center + u_ref * *offset + m * f + axis * (minor_radius * s)
            }
            Curve3::Nurbs(n) => n.eval(t),
            Curve3::Periodic(n) => n.eval(t),
        }
    }

    /// The point at [`crate::mid_param`]`(t0, t1)` — ON the curve
    /// whatever its kind, where a curved span's chord midpoint is not.
    pub fn mid_point(&self, t0: T, t1: T) -> Point3<T> {
        self.eval(crate::mid_param(t0, t1))
    }

    /// The first derivative `dP/dt` at parameter `t`.
    ///
    /// - Line: `dir`, constant (arc-length parameterization for unit
    ///   `dir`).
    /// - Circle: the tangent `(u_ref·(−s) + v_ref·c)·radius`, evaluated
    ///   exactly as written from one `sin_cos` call (fixed order;
    ///   `|dP/dθ| = radius`, the radians-to-meters rate).
    /// - Ellipse: `u_ref·(−(major·s)) + v_ref·(minor·c)` — fixed order;
    ///   `|dP/dθ|` varies in `[minor, major]` (θ is the eccentric
    ///   anomaly, not arc length).
    /// - Spiric: `m·f′ + axis·(r·c)` with `f′ = −r·ρ·s/f` — fixed
    ///   order; `|dP/dv| ≥ r` (the variant docs).
    /// - Nurbs: the payload’s derivative.
    ///
    /// The order-1 jet is [`Self::ders1`]: a caller wanting the point
    /// and this at one `t` asks once. There is no order-2 jet on the
    /// enum: a caller wanting `deriv` and [`Self::deriv2`] at one `t`
    /// pays two frames on the conic arms (its one consumer, the
    /// splitting orbit's conic arm, never reaches `Nurbs`, where the
    /// payload's [`NurbsCurve3::ders`] would answer all three from one
    /// pass).
    pub fn deriv(&self, t: T) -> Vec3<T> {
        match self {
            Curve3::Line(Line { dir, .. }) => dir.get(),
            Curve3::Circle(c) => c.derivative_at(t),
            Curve3::Ellipse(e) => e.derivative_at(t),
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let axis = frame.axis();
                let ((s, c), m) = azimuth::basis(frame, t);
                let (rho, f) = spiric_radial(major_radius, minor_radius, *offset, c);
                let f1 = -(minor_radius * rho * s) / f;
                m * f1 + axis * (minor_radius * c)
            }
            Curve3::Nurbs(n) => n.deriv(t),
            Curve3::Periodic(n) => n.deriv(t),
        }
    }

    /// The point and the first derivative at parameter `t` from ONE
    /// pass — the order-1 jet for a caller wanting both, who would
    /// otherwise run [`Self::eval`] and [`Self::deriv`] (on `Nurbs`, two
    /// span selections and two basis passes for what one answers).
    ///
    /// Each half is its own evaluator's answer, bit for bit:
    /// - Line: `(origin + dir·t, dir)`.
    /// - Circle: one azimuthal frame, both its fields —
    ///   `(center + radial·radius, tangential·radius)`, the frame's own
    ///   formulas.
    /// - Ellipse: one `sin_cos`, then the two combinations exactly as
    ///   [`Self::eval`] and [`Self::deriv`] parenthesize them.
    /// - Spiric: one `sin_cos`, one `sqrt` (`ρ` and `f` shared), then
    ///   the two combinations exactly as [`Self::eval`] and
    ///   [`Self::deriv`] parenthesize them.
    /// - Nurbs: the payload's [`NurbsCurve3::ders1`].
    ///
    /// On the `Nurbs` arm the tangent half is `deriv`'s by
    /// construction and the point half is `eval`'s because the order-0
    /// row of the derivative basis recursion is the evaluation
    /// recursion, pinned by rows — [`NurbsCurve3::ders1`] says which is
    /// which. At `Dual` each half carries its own derivative channel;
    /// at `Interval` the point box and the tangent box are each their
    /// own evaluator's enclosure, hulled independently across the
    /// spans an interval parameter overlaps, not a coupled jet.
    ///
    /// The return is the tuple the NURBS jets return; a consumer
    /// destructures it on the spot. `eval` and `deriv` keep their own
    /// passes and are not projections of this one.
    pub fn ders1(&self, t: T) -> (Point3<T>, Vec3<T>) {
        match self {
            Curve3::Line(line) => (line.at(t), line.dir.get()),
            Curve3::Circle(c) => c.jet_at(t),
            Curve3::Ellipse(e) => e.jet_at(t),
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                let ((s, c), m) = azimuth::basis(frame, t);
                let (rho, f) = spiric_radial(major_radius, minor_radius, *offset, c);
                let f1 = -(minor_radius * rho * s) / f;
                (
                    center + u_ref * *offset + m * f + axis * (minor_radius * s),
                    m * f1 + axis * (minor_radius * c),
                )
            }
            Curve3::Nurbs(n) => n.ders1(t),
            Curve3::Periodic(n) => n.ders1(t),
        }
    }

    /// **[`Self::ders1`] from one side of `t`** (`side`): a spline's
    /// [`NurbsCurve3::ders1_from`], the one-sided derivative at a crease.
    /// Every other kind is smooth, and reads [`Self::ders1`].
    pub fn ders1_from(&self, t: T, side: ParamSide) -> (Point3<T>, Vec3<T>) {
        match self {
            Curve3::Nurbs(n) => n.ders1_from(t, side),
            _ => self.ders1(t),
        }
    }

    /// The second derivative `d²P/dt²` at parameter `t` — cheap for both
    /// analytic kinds and needed later for curvature (M2-PLAN PR 1).
    ///
    /// - Line: the zero vector, exactly.
    /// - Circle: `(u_ref·(−c) + v_ref·(−s))·radius` (the inward radial,
    ///   scaled; fixed order as written).
    /// - Ellipse: `u_ref·(−(major·c)) + v_ref·(−(minor·s))` — the
    ///   negated radial offset from the center (`P + P″ = center`
    ///   exactly in ℝ), fixed order as written.
    /// - Spiric: `m·f″ − axis·(r·s)` with
    ///   `f″ = −r·((ρ·c − r·s²)/f + r·ρ²·s²/f³)` — fixed order as
    ///   written.
    /// - Nurbs: the payload’s derivative.
    pub fn deriv2(&self, t: T) -> Vec3<T> {
        match self {
            Curve3::Line(_) => Vec3::zero(),
            Curve3::Circle(c) => c.second_derivative_at(t),
            Curve3::Ellipse(e) => e.second_derivative_at(t),
            Curve3::Spiric {
                frame,
                ring,
                offset,
            } => {
                let major_radius = ring.major_radius();
                let minor_radius = ring.minor_radius();
                let axis = frame.axis();
                let ((s, c), m) = azimuth::basis(frame, t);
                let r = minor_radius;
                let (rho, f) = spiric_radial(major_radius, r, *offset, c);
                let f2 = -(r
                    * ((rho * c - r * s.powi(2)) / f + r * rho.powi(2) * s.powi(2) / f.powi(3)));
                m * f2 - axis * (r * s)
            }
            Curve3::Nurbs(n) => n.deriv2(t),
            Curve3::Periodic(n) => n.deriv2(t),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::f64::consts::{FRAC_PI_2, PI, TAU};

    use geom_core::{Dual, Dual64};
    use proptest::prelude::*;

    use super::*;

    /// **A ray is read forward from its start, not from its line's
    /// origin**: a ray started `2` before its origin has an advance of
    /// `−1` ahead and `−3` behind, where the ray from the origin itself
    /// has `−1` behind. Red against a forward test that reads the advance
    /// alone.
    #[test]
    fn a_ray_started_before_its_origin_is_read_from_its_start() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let (origin, dir) = (Point3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 0.0, 1.0));
        let ahead = |ray: Ray<f64>, at: f64| {
            ray.ahead(at, geom_core::test_support::StandIn::Reading, band)
                .unwrap()
        };
        let started = Ray::starting(origin, crate::stated_direction(dir), -2.0);
        assert_eq!(started.start(), -2.0);
        assert_eq!(ahead(started, -1.0), Sign::Positive);
        assert_eq!(ahead(started, -3.0), Sign::Negative);
        assert_eq!(ahead(started, -2.0), Sign::Zero);
        let plain = Ray::new(origin, crate::stated_direction(dir));
        assert_eq!(plain.start(), 0.0);
        assert_eq!(ahead(plain, -1.0), Sign::Negative);
        assert_eq!(ahead(plain, 1.0), Sign::Positive);
    }

    /// **Each kind's period, pinned**: a circle, an ellipse and a spiric
    /// oval repeat every turn, at `τ` exactly; a line and a spline do not.
    /// The bits are `τ`'s, so a renaming by whole periods reads the same
    /// expression at every kind that has one.
    #[test]
    fn each_kind_states_its_period() {
        let frame = Frame::new(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let periodic = [
            Curve3::Circle(Circle::new(frame, geom_core::Size::fixture(1.5))),
            Curve3::Ellipse(Ellipse::new(
                frame,
                geom_core::Size::fixture(2.0),
                geom_core::Size::fixture(1.0),
            )),
            Curve3::Spiric {
                frame,
                ring: crate::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
                offset: 0.5,
            },
        ];
        for c in &periodic {
            let p = c.period().unwrap_or_else(|| panic!("{c:?} repeats"));
            assert_eq!(p.length().to_bits(), TAU.to_bits(), "{c:?}");
        }
        let open = [
            Curve3::Line(Line {
                origin: frame.origin(),
                dir: frame.axis_unit(),
            }),
            quarter_circle_nurbs(),
        ];
        for c in &open {
            assert!(c.period().is_none(), "{c:?} does not repeat");
        }
    }

    /// **The spiric's sixth derivative is its second's fourth
    /// difference**, over a turn of an oval well clear of its pinch and one
    /// near it, on a frame off the axes; and an enclosure of a window holds
    /// the derivative at the window's points.
    #[test]
    fn a_spirics_sixth_derivative_is_its_seconds_fourth_difference() {
        use geom_core::{Bounds as _, Interval, scalar_map::Included as _};
        let frame = Frame::new(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::new(0.6, 0.0, 0.8),
            Vec3::new(0.0, 1.0, 0.0),
        );
        let ring = crate::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness());
        let over_ring = crate::RingTorus::fixture_at(3.0, 1.0, geom_core::Tol::witness());
        for offset in [0.5, -1.5] {
            let carrier = Curve3::Spiric {
                frame,
                ring,
                offset,
            };
            for k in 0..24 {
                let t = f64::from(k) * TAU / 24.0;
                let h = 0.01;
                let at = |k: f64| carrier.deriv2(t + k * h);
                let differenced = (at(2.0) - at(1.0) * 4.0 + at(0.0) * 6.0 - at(-1.0) * 4.0
                    + at(-2.0))
                    * h.powi(-4);
                let closed = spiric_sixth_derivative(&frame, &ring, offset, t);
                let gap = (closed - differenced).norm();
                assert!(
                    gap <= 0.02 * (1.0 + closed.norm()),
                    "d = {offset}, v = {t}: {closed:?} against {differenced:?}"
                );
                let over = spiric_sixth_derivative::<Interval>(
                    &frame.included(),
                    &over_ring,
                    Interval::from_f64(offset),
                    Interval::from_bounds(t - h, t + h),
                );
                for (enclosure, x) in [(over.x, closed.x), (over.y, closed.y), (over.z, closed.z)] {
                    let ends = enclosure.ends().expect("the window is in regime");
                    assert!(ends.lo() <= x && x <= ends.hi(), "d = {offset}, v = {t}");
                }
            }
        }
    }

    /// **Two lines' closest approach**: skew lines meet their common
    /// perpendicular at the parameters the closed form reads, in metres
    /// along each unit direction; `sin2` is one for perpendicular lines,
    /// zero for parallel ones (where `s` and `t` divide by zero), and NaN
    /// where a direction is poison (a zero vector squared). Each point is
    /// the other line's nearest.
    #[test]
    fn two_lines_closest_approach_is_their_common_perpendicular() {
        let x = Line {
            origin: Point3::new(-2.0, 0.0, 0.0),
            dir: UnitVec3::exact_x(),
        };
        let y = Line {
            origin: Point3::new(3.0, 5.0, 1.0),
            dir: -UnitVec3::exact_y(),
        };
        let pair = x.closest_params(&y);
        assert_eq!(
            (pair.s, pair.t, pair.sin2),
            (5.0, 5.0, 1.0),
            "perpendicular skew lines"
        );
        let (p, q) = (x.at(pair.s), y.at(pair.t));
        assert_eq!(
            (p.x, p.y, p.z, q.x, q.y, q.z),
            (3.0, 0.0, 0.0, 3.0, 0.0, 1.0),
            "the common perpendicular"
        );
        let tilted = Line {
            origin: Point3::new(0.3, -1.0, 2.0),
            dir: UnitVec3::squared(Vec3::new(1.0, 2.0, -0.5)),
        };
        let pair = x.closest_params(&tilted);
        let (p, q) = (x.at(pair.s), tilted.at(pair.t));
        assert!(
            (p - q).dot(x.dir.get()).abs() < 1e-12 && (p - q).dot(tilted.dir.get()).abs() < 1e-12,
            "the joining vector is square to both lines: {p:?} {q:?}"
        );
        let expected = 1.0 - (2.0_f64 / (2.0 * 5.25_f64.sqrt())).powi(2);
        assert!(
            (pair.sin2 - expected).abs() < 1e-15,
            "sin² of the angle: {}",
            pair.sin2
        );
        let parallel = Line {
            origin: Point3::new(0.0, 1.0, 0.0),
            dir: -UnitVec3::exact_x(),
        };
        assert_eq!(x.closest_params(&parallel).sin2, 0.0, "parallel lines");
        let point = Line {
            origin: Point3::new(0.0, 1.0, 0.0),
            dir: UnitVec3::squared(Vec3::new(0.0, 0.0, 0.0)),
        };
        assert!(
            x.closest_params(&point).sin2.is_nan(),
            "a poisoned direction"
        );
    }

    #[test]
    fn a_lines_offset_and_square_foot_read_its_axis() {
        let l = Line {
            origin: Point3::new(1.0, 2.0, 3.0),
            dir: UnitVec3::exact_z(),
        };
        let p = Point3::new(4.0, 6.0, 11.0);
        let xyz = |v: Vec3<f64>| (v.x, v.y, v.z);
        let pt = |q: Point3<f64>| (q.x, q.y, q.z);
        assert_eq!(xyz(l.offset(p)), (3.0, 4.0, 0.0), "the offset");
        assert_eq!(pt(l.square_foot(p)), (4.0, 6.0, 3.0), "the square foot");
        assert_eq!(
            pt(l.foot(p) + l.offset(p)),
            pt(p),
            "foot plus offset is the point"
        );
    }

    /// **A stated `f64` line keeps its direction's bits, and a chord
    /// stated as a direction fails loud** ([`stated_direction`]): the door
    /// for a direction unit to rounding, never one that squares a chord.
    #[test]
    fn a_stated_line_keeps_its_bits() {
        let d = Vec3::new(0.6, 0.8, 0.0);
        let l = Line {
            origin: Point3::new(1.0, 2.0, 3.0),
            dir: stated_direction(d),
        };
        assert_eq!(
            [l.dir.get().x.to_bits(), l.dir.get().y.to_bits()],
            [d.x.to_bits(), d.y.to_bits()]
        );
    }

    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "is not unit to rounding")]
    fn a_line_stated_along_a_chord_fails_loud() {
        let _ = stated_direction(Vec3::new(3.0, 0.0, 4.0));
    }

    /// **A line carrier reaches `Interval` through its direction's lift**
    /// (`Curve3`'s walk): its direction is the polar enclosure of
    /// the stated unit vector, which holds the stated bits, and its point
    /// at `t` encloses the `f64` line's.
    #[test]
    fn a_line_lifts_its_direction_as_a_unit_vector() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let line = Curve3::line(
            Point3::new(1.0, -2.0, 0.5),
            stated_direction(Vec3::new(0.6, 0.8, 0.0)),
        );
        let Curve3::Line(lifted) = line.fixture_at(geom_core::lift::Embed) else {
            panic!("a line lifts to a line")
        };
        let at = lifted.at(Interval::from_f64(2.5));
        let want = line.eval(2.5);
        for (e, x) in [(at.x, want.x), (at.y, want.y), (at.z, want.z)] {
            assert!(e.lo() <= x && x <= e.hi(), "{e:?} holds {x}");
        }
    }

    /// **A line's foot is square to it**: the way from the foot to the
    /// point is perpendicular to `dir`.
    #[test]
    fn a_lines_foot_is_square_to_it() {
        let origin = Point3::new(0.5, -1.0, 2.0);
        let p = Point3::new(3.0, 1.0, -0.5);
        let line = Line {
            origin,
            dir: crate::stated_direction(Vec3::new(1.0, -2.0, 2.0) / 3.0),
        };
        let foot = line.foot(p);
        assert!(
            (p - foot).dot(line.dir.get()).abs() < 1e-12,
            "the way to the foot is square to the line"
        );
    }

    /// **A line's `param_near` is its foot's parameter**: the parameter
    /// whose point is the foot, in metres along the unit direction.
    #[test]
    fn a_lines_param_near_is_its_foots() {
        let origin = Point3::new(0.5, -1.0, 2.0);
        let p = Point3::new(3.0, 1.0, -0.5);
        let line = Line {
            origin,
            dir: crate::stated_direction(Vec3::new(1.0, -2.0, 2.0) / 3.0),
        };
        let t = Curve3::Line(line).param_near(p, 0.0).unwrap();
        assert!(
            (line.origin + line.dir.get() * t - line.foot(p)).norm() < 1e-12,
            "param_near's point is the foot"
        );
    }

    /// **A reversed carrier is the same locus run back**: its point at
    /// `t` is the original's at `−t`, on every kind it reverses — a
    /// carrier that flipped the wrong vector would meet the original at
    /// most at isolated parameters. A translated one's point at `t` is
    /// the original's, moved.
    #[test]
    fn a_reversed_carrier_runs_the_same_locus_back() {
        let n = Vec3::new(2.0, 2.0, 1.0) / 3.0;
        let u = Vec3::new(1.0, -2.0, 2.0) / 3.0;
        let c = Point3::new(0.5, -1.0, 2.0);
        let curves = [
            Curve3::Line(Line {
                origin: c,
                dir: crate::stated_direction(u),
            }),
            Curve3::circle(c, n, geom_core::Size::fixture(0.7), u),
            Curve3::Ellipse(crate::Ellipse::new(
                crate::Frame::new(c, n, u),
                geom_core::Size::fixture(0.9),
                geom_core::Size::fixture(0.4),
            )),
            Curve3::Spiric {
                frame: crate::Frame::new(c, n, u),
                ring: crate::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
                offset: 0.3,
            },
        ];
        for curve in curves {
            let back = curve.reversed();
            let by = Vec3::new(-1.25, 0.5, 3.0);
            let moved = curve.translated(by).expect("a closed-form carrier moves");
            for t in [-2.5, -0.3, 0.0, 0.7, 1.9, 4.0] {
                let d = (back.eval(t) - curve.eval(-t)).norm();
                assert!(d < 1e-14, "{curve:?} at {t}: {d}");
                let d = (moved.eval(t) - (curve.eval(t) + by)).norm();
                assert!(d < 1e-14, "{curve:?} moved, at {t}: {d}");
            }
        }
    }

    /// **A spline runs back exactly, on any knots**: a rational net with
    /// no symmetry, on knots whose reflection about their own domain
    /// rounds (`3 + 0.5 − fl(0.7)`). The reversed weights ride with
    /// their points, or the points read here would differ.
    #[test]
    fn a_spline_carrier_runs_the_same_locus_back() {
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.5, 0.5, 0.5, 0.7, 3.0, 3.0, 3.0], 2)
                .unwrap();
        let control = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 2.0, -1.0),
            Point3::new(2.5, 1.0, 3.0),
            Point3::new(4.0, -2.0, 0.5),
        ];
        let net = NurbsCurve3::new(knots, control, vec![1.0, 2.0, 0.5, 3.0]).unwrap();
        let curve = Curve3::Nurbs(Arc::new(net.clone()));
        let back = curve.reversed();
        let Curve3::Nurbs(back_net) = &back else {
            panic!("a spline runs back as a spline: {back:?}")
        };
        assert_eq!(
            back_net.knot_values().values(),
            [-3.0, -3.0, -3.0, -0.7, -0.5, -0.5, -0.5],
            "the knots negated, none rounded"
        );
        for t in [0.5, 0.6, 0.7, 1.1, 2.9, 3.0] {
            let d = (back.eval(-t) - curve.eval(t)).norm();
            assert!(d < 1e-14, "at {t}: {d}");
            let d = (back.deriv(-t) + curve.deriv(t)).norm();
            assert!(d < 1e-12, "the tangent turns round, at {t}: {d}");
        }
        let Curve3::Nurbs(twice) = back.reversed() else {
            unreachable!()
        };
        assert!(
            twice.same_values(&net, |a, b| a == b),
            "twice is the source"
        );
    }

    /// A unit-ish circle fixture in a tilted frame: axis +z rotated is
    /// avoided on purpose — the frame is exactly representable so the
    /// closed-form checks stay exact where possible.
    fn xy_circle(r: f64) -> Curve3<f64> {
        Curve3::circle(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        )
    }

    /// A general (non-axis-aligned but exactly orthonormal) frame:
    /// axis ∝ (2, 2, 1)/3, u_ref ∝ (1, −2, 2)/3 — an exact integer
    /// orthogonal triple scaled by exact 1/3, so the frame is unit and
    /// orthogonal to rounding-free precision (components are exact
    /// ratios with power-of-two-free denominators — 2/3, 1/3 round, but
    /// dot products still cancel to ~1 ulp).
    fn tilted_circle() -> Curve3<f64> {
        Curve3::circle(
            Point3::new(-0.5, 4.0, 1.25),
            Vec3::new(2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0),
            geom_core::Size::fixture(2.5),
            Vec3::new(1.0 / 3.0, -2.0 / 3.0, 2.0 / 3.0),
        )
    }

    fn assert_point_close(p: Point3<f64>, q: Point3<f64>, tol: f64) {
        assert!((p.x - q.x).abs() <= tol, "x: {} vs {}", p.x, q.x);
        assert!((p.y - q.y).abs() <= tol, "y: {} vs {}", p.y, q.y);
        assert!((p.z - q.z).abs() <= tol, "z: {} vs {}", p.z, q.z);
    }

    // ------------------------------------------------------------------
    // Closed-form loci
    // ------------------------------------------------------------------

    #[test]
    fn line_evaluates_exactly_on_dyadic_data() {
        let line = Curve3::line(
            Point3::new(1.0, -2.0, 0.5),
            crate::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        );
        let p = line.eval(3.25);
        assert_eq!((p.x, p.y, p.z), (1.0, -2.0, 3.75));
        let d = line.deriv(3.25);
        assert_eq!((d.x, d.y, d.z), (0.0, 0.0, 1.0));
        let d2 = line.deriv2(3.25);
        assert_eq!((d2.x, d2.y, d2.z), (0.0, 0.0, 0.0));
        // t is a length: eval(t) is exactly t meters from origin for
        // unit dir (exact here: dyadic data).
        assert_eq!(line.eval(0.0).distance(line.eval(3.25)), 3.25);
    }

    #[test]
    fn circle_cardinal_points() {
        let c = xy_circle(2.0);
        // θ = 0: center + u_ref·r — exact (sin_cos(0) = (0, 1) exactly).
        let p0 = c.eval(0.0);
        assert_eq!((p0.x, p0.y, p0.z), (3.0, 2.0, 3.0));
        // θ = π/2: center + v_ref·r to rounding (fl(π/2) ≠ π/2).
        assert_point_close(c.eval(FRAC_PI_2), Point3::new(1.0, 4.0, 3.0), 1e-15);
        // θ = π: center − u_ref·r.
        assert_point_close(c.eval(PI), Point3::new(-1.0, 2.0, 3.0), 1e-15);
        // Winding is counterclockwise viewed from +axis (right-hand
        // rule): at θ = 0 the tangent points along +v_ref = +y.
        let t0 = c.deriv(0.0);
        assert_eq!((t0.x, t0.y, t0.z), (0.0, 2.0, 0.0));
        // Second derivative at θ = 0 is the inward radial, −u_ref·r.
        let a0 = c.deriv2(0.0);
        assert_eq!((a0.x, a0.y, a0.z), (-2.0, 0.0, 0.0));
    }

    proptest! {
        /// The circle's defining residuals at arbitrary θ and frames:
        /// distance to center = r, and the point lies in the circle's
        /// plane — a few roundings of magnitudes ≤ ~|center| + r.
        #[test]
        fn circle_point_lies_on_locus(theta in -50.0..50.0f64) {
            let c = tilted_circle();
            let (center, axis, r) = match c {
                Curve3::Circle(k) => (k.frame().origin(), k.frame().axis(), k.radius()),
                _ => panic!("fixture is a circle"),
            };
            let p = c.eval(theta);
            prop_assert!((p.distance(center) - r).abs() <= 1e-13);
            prop_assert!((p - center).dot(axis).abs() <= 1e-13);
        }

        /// Tangent orthogonality and speed: dP/dθ ⊥ (P − center),
        /// dP/dθ ⊥ axis, |dP/dθ| = r (the radians-to-meters rate); the
        /// second derivative is the inward radial: P + deriv2/1 = center
        /// in exact arithmetic… stated as deriv2 = −(P − center).
        #[test]
        fn circle_derivative_geometry(theta in -50.0..50.0f64) {
            let c = tilted_circle();
            let (center, axis, r) = match c {
                Curve3::Circle(k) => (k.frame().origin(), k.frame().axis(), k.radius()),
                _ => panic!("fixture is a circle"),
            };
            let p = c.eval(theta);
            let d = c.deriv(theta);
            let d2 = c.deriv2(theta);
            prop_assert!(d.dot(p - center).abs() <= 1e-12);
            prop_assert!(d.dot(axis).abs() <= 1e-13);
            prop_assert!((d.norm() - r).abs() <= 1e-13);
            let radial = p - center;
            prop_assert!((d2.x + radial.x).abs() <= 1e-13);
            prop_assert!((d2.y + radial.y).abs() <= 1e-13);
            prop_assert!((d2.z + radial.z).abs() <= 1e-13);
        }

        /// Derivative-vs-Dual consistency, the M2 test axis: seeding θ
        /// as a dual variable and evaluating `eval` must produce the
        /// closed-form `deriv` in the tangent channel — algebraically
        /// identical expressions differing only in rounding order, so
        /// the agreement bound is tight (both are a handful of libm ops
        /// on O(r) magnitudes).
        #[test]
        fn circle_deriv_matches_dual_of_eval(
            theta in -50.0..50.0f64,
            seed in prop_oneof![-100.0..-0.01f64, 0.01..100.0f64],
        ) {
            let c = tilted_circle();
            let cd: Curve3<Dual64> = c.fixture_at(geom_core::lift::Embed);
            let p = cd.eval(Dual::new(theta, seed));
            let d = c.deriv(theta);
            // Value channel: bit-identical to the f64 evaluation.
            let pf = c.eval(theta);
            prop_assert_eq!(p.x.value.to_bits(), pf.x.to_bits());
            prop_assert_eq!(p.y.value.to_bits(), pf.y.to_bits());
            prop_assert_eq!(p.z.value.to_bits(), pf.z.to_bits());
            // Tangent channel: the closed-form derivative scaled by the
            // seed (the chain rule), within rounding.
            prop_assert!((p.x.deriv - seed * d.x).abs() <= 1e-11 * (1.0 + seed.abs()));
            prop_assert!((p.y.deriv - seed * d.y).abs() <= 1e-11 * (1.0 + seed.abs()));
            prop_assert!((p.z.deriv - seed * d.z).abs() <= 1e-11 * (1.0 + seed.abs()));
        }

        /// Same axis one order up: dual of `deriv` matches `deriv2`.
        #[test]
        fn circle_deriv2_matches_dual_of_deriv(theta in -50.0..50.0f64) {
            let c = tilted_circle();
            let cd: Curve3<Dual64> = c.fixture_at(geom_core::lift::Embed);
            let d = cd.deriv(Dual::variable(theta));
            let d2 = c.deriv2(theta);
            prop_assert!((d.x.deriv - d2.x).abs() <= 1e-12);
            prop_assert!((d.y.deriv - d2.y).abs() <= 1e-12);
            prop_assert!((d.z.deriv - d2.z).abs() <= 1e-12);
        }

        /// Line: dual-of-eval reproduces `deriv` (here exactly — the
        /// chain rule multiplies dir by the seed, both single products).
        #[test]
        fn line_deriv_matches_dual_of_eval(t in -1.0e3..1.0e3f64) {
            let line = Curve3::line(Point3::new(1.0, -2.0, 0.5), crate::stated_direction(Vec3::new(3.0 / 13.0, 4.0 / 13.0, 12.0 / 13.0)));
            let ld: Curve3<Dual64> = line.fixture_at(geom_core::lift::Embed);
            let p = ld.eval(Dual::variable(t));
            let d = line.deriv(t);
            prop_assert_eq!(p.x.deriv.to_bits(), d.x.to_bits());
            prop_assert_eq!(p.y.deriv.to_bits(), d.y.to_bits());
            prop_assert_eq!(p.z.deriv.to_bits(), d.z.to_bits());
        }

        /// Periodicity, the honest value-level statement: eval(θ) and
        /// eval(θ + k·fl(τ)) agree to rounding scaled by k — never
        /// asserted bitwise (fl(τ) ≠ τ, so the parameters differ as
        /// reals by k·(τ − fl(τ)) ≈ k·2.4e-16, times |dP/dθ| = r).
        #[test]
        fn circle_periodicity_value_level(
            theta in -10.0..10.0f64,
            k in -100i32..100,
        ) {
            let c = tilted_circle();
            let p = c.eval(theta);
            let q = c.eval(theta + f64::from(k) * TAU);
            let slack = 1e-15 + 5e-15 * f64::from(k).abs();
            assert_point_close(p, q, slack);
        }
    }

    // ------------------------------------------------------------------
    // Ellipse (M5 PR 5): constructor trileans, locus, derivatives
    // ------------------------------------------------------------------

    /// A pure band (the geom-core test discipline: never `Band::linear`
    /// in a lib test — the global `Tolerance` stays untouched).
    fn band() -> geom_core::Band {
        geom_core::Band::new(1e-9, 1e-8).unwrap()
    }

    /// The tilted-frame ellipse fixture (same exact orthonormal frame
    /// as [`tilted_circle`]).
    fn tilted_ellipse() -> Curve3<f64> {
        Curve3::ellipse(
            Point3::new(-0.5, 4.0, 1.25),
            Vec3::new(2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0),
            geom_core::Size::fixture(2.5),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0 / 3.0, -2.0 / 3.0, 2.0 / 3.0),
        )
        .unwrap()
    }

    #[test]
    fn ellipse_cardinal_points() {
        let e = Curve3::ellipse(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(0.5),
            Vec3::unit_x(),
        )
        .unwrap();
        // θ = 0: center + u_ref·major — exact.
        let p0 = e.eval(0.0);
        assert_eq!((p0.x, p0.y, p0.z), (3.0, 2.0, 3.0));
        // θ = π/2: center + v_ref·minor to rounding.
        assert_point_close(e.eval(FRAC_PI_2), Point3::new(1.0, 2.5, 3.0), 1e-15);
        // θ = π: center − u_ref·major.
        assert_point_close(e.eval(PI), Point3::new(-1.0, 2.0, 3.0), 1e-15);
        // Winding: CCW viewed from +axis — tangent at θ = 0 is +v̂·minor.
        let t0 = e.deriv(0.0);
        assert_eq!((t0.x, t0.y, t0.z), (0.0, 0.5, 0.0));
        // deriv2 at θ = 0 is the negated radial offset: −u_ref·major.
        let a0 = e.deriv2(0.0);
        assert_eq!((a0.x, a0.y, a0.z), (-2.0, 0.0, 0.0));
    }

    /// **The major frame is read off the stored semi-axes**, whichever
    /// the seam is at: seamed at a major vertex it is the stored frame at
    /// phase 0; seamed at a minor vertex it is `axis × u_ref` at phase
    /// `π/2`, and the carrier there is the major vertex.
    #[test]
    fn the_major_frame_is_read_from_the_semi_axes() {
        let at = |semi_u: f64, semi_v: f64| {
            Curve3::Ellipse(crate::Ellipse::new(
                crate::Frame::new(Point3::new(1.0, 2.0, 3.0), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(semi_u),
                geom_core::Size::fixture(semi_v),
            ))
        };
        for (semi_u, semi_v, major, dir, phase) in [
            (3.0, 1.0, 3.0, Vec3::unit_x(), 0.0),
            (1.0, 3.0, 3.0, Vec3::unit_y(), core::f64::consts::FRAC_PI_2),
        ] {
            let e = at(semi_u, semi_v);
            let f = e.major_frame().unwrap();
            assert_eq!(
                (f.major, f.minor, f.phase),
                (major, 1.0, phase),
                "({semi_u}, {semi_v})"
            );
            assert_eq!((f.major_dir - dir).norm(), 0.0, "({semi_u}, {semi_v})");
            let vertex = Point3::new(1.0, 2.0, 3.0) + f.major_dir * f.major;
            assert!(
                e.eval(f.phase).distance(vertex) < 1e-15,
                "({semi_u}, {semi_v})"
            );
        }
        assert!(
            Curve3::<f64>::line(Point3::origin(), crate::stated_direction(Vec3::unit_x()))
                .major_frame()
                .is_none()
        );
        // Equal semi-axes: the tie keeps the seam's own axis.
        let tie = at(2.0, 2.0).major_frame().unwrap();
        assert_eq!(
            (tie.phase, (tie.major_dir - Vec3::unit_x()).norm()),
            (0.0, 0.0)
        );
    }

    /// **A quarter turn of an ellipse's seam is the frame's own axes
    /// permuted and signed**: the turned `u` is the stored `v`, the turned
    /// `v` the stored `u` negated, and the axis is kept, each bit for bit,
    /// with the semi-axes swapped. Over 4096 random poses and 512 near-axis
    /// ones (an axis a few ulps to `1e-3` off a world axis, a seam nearly
    /// along it), each moved by a general turn, so that some store a `v`
    /// whose bits are not `axis × u_ref` normalized. Red under the seam
    /// formed again as that product.
    #[test]
    fn a_quarter_turned_seam_is_the_stored_second_axis() {
        let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut unit = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut poses = Vec::new();
        for _ in 0..4096 {
            let mut v = || Vec3::new(2.0 * unit() - 1.0, 2.0 * unit() - 1.0, 2.0 * unit() - 1.0);
            poses.push((v(), v()));
        }
        for k in 0..512 {
            let tilt = 10f64.powf(-3.0 - 12.0 * unit());
            let world = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()][k % 3];
            let off = Vec3::new(unit() - 0.5, unit() - 0.5, unit() - 0.5) * tilt;
            let seam = Vec3::new(unit() - 0.5, unit() - 0.5, unit() - 0.5);
            poses.push((world + off, seam + world * (10.0 * unit())));
        }
        let turn = geom_core::RigidMotion::rotation(
            geom_core::UnitVec3::squared(Vec3::new(0.3, -0.7, 0.2)),
            1.234,
        )
        .unwrap();
        let mut parted = 0;
        for (k, &(axis, u_ref)) in poses.iter().enumerate() {
            let e = crate::Ellipse::new(
                crate::Frame::new(Point3::new(1.0, -2.0, 0.5), axis, u_ref).moved(&turn),
                geom_core::Size::fixture(5.0),
                geom_core::Size::fixture(2.0),
            );
            let turned = e.quarter_turned_where(1.0);
            let (f, t) = (e.frame().motion(), turned.frame().motion());
            assert_eq!(bits(t.u().get()), bits(f.v().get()), "pose {k}: u");
            assert_eq!(bits(t.v().get()), bits(-f.u().get()), "pose {k}: v");
            assert_eq!(bits(t.w().get()), bits(f.w().get()), "pose {k}: w");
            assert_eq!((turned.semi_u(), turned.semi_v()), (2.0, 5.0), "pose {k}");
            if bits(f.w().get().cross(f.u().get()).normalize()) != bits(f.v().get()) {
                parted += 1;
            }
        }
        assert!(
            parted > 0,
            "every stored v is axis × u_ref normalized: the row tells no spelling apart"
        );
    }

    /// **A re-seam goes to the principal vertex its direction names**,
    /// with the documented tie-break: an exact tie keeps the seam's own
    /// axis, and a zero component points forward. The turned seam is
    /// unit: axes stated 2 ulp long each turn to a seam unit to within
    /// one.
    #[test]
    fn a_reseam_goes_to_the_vertex_its_direction_names() {
        let at = |axis: Vec3<f64>, u_ref: Vec3<f64>| {
            Curve3::Ellipse(crate::Ellipse::new(
                crate::Frame::new(Point3::new(1.0, 2.0, 3.0), axis, u_ref),
                geom_core::Size::fixture(5.0),
                geom_core::Size::fixture(2.0),
            ))
        };
        let e = at(Vec3::unit_z(), Vec3::unit_x());
        let (x, y) = (Vec3::unit_x(), Vec3::unit_y());
        for (cos, sin, seam, semi_u) in [
            (0.9, 0.1, x, 5.0),
            (-0.9, 0.1, -x, 5.0),
            (0.1, 0.9, y, 2.0),
            (0.1, -0.9, -y, 2.0),
            (0.5, 0.5, x, 5.0),
            (-0.5, 0.5, -x, 5.0),
            (0.5, -0.5, x, 5.0),
            (-0.5, -0.5, -x, 5.0),
            (0.5, 0.500_000_000_000_000_1, y, 2.0),
            (0.0, 0.0, x, 5.0),
            (-0.0, 0.0, x, 5.0),
            (0.0, -0.0, x, 5.0),
        ] {
            let ellipse = e.as_ellipse().unwrap().seamed_toward(cos, sin);
            let u_ref = ellipse.frame().u_ref();
            let (u, v) = (ellipse.semi_u(), ellipse.semi_v());
            assert_eq!(
                ((u_ref - seam).norm(), u, u + v),
                (0.0, semi_u, 7.0),
                "({cos}, {sin})"
            );
        }
        let ulp = f64::EPSILON;
        let long = at(
            Vec3::new(0.0, 0.0, 1.0 + 2.0 * ulp),
            Vec3::new(1.0 + 2.0 * ulp, 0.0, 0.0),
        );
        let u_ref = long
            .as_ellipse()
            .unwrap()
            .quarter_turned_where(1.0)
            .frame()
            .u_ref();
        assert!(
            (u_ref.norm() - 1.0).abs() <= ulp,
            "the turned seam is unit: {:e}",
            u_ref.norm() - 1.0
        );
        let circle = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            x,
        );
        assert!(circle.seamed_near(1.0).is_none() && circle.as_ellipse().is_none());
    }

    /// **A section's major direction is read off the axis of
    /// revolution, not off semi-axes that round past each other.** A
    /// near-circle cut by a plane tilted 4e-11 about `y` stores its
    /// semi-axis across the tilt one ulp the larger: its magnitudes read
    /// `y` as the major direction, the axis reads `x`, the true one, at
    /// either seam. A plane across the axis is a tie and keeps the seam.
    #[test]
    fn a_section_frame_is_read_off_the_axis_of_revolution() {
        let tilt = 4e-11_f64;
        let normal = Vec3::new(-tilt.sin(), 0.0, tilt.cos());
        let along = Vec3::new(tilt.cos(), 0.0, tilt.sin());
        let (semi_x, semi_y) = (0.999_999_999_999_999_8, 0.999_999_999_999_999_9);
        let axis = Vec3::unit_z();
        let at_x = Curve3::Ellipse(crate::Ellipse::new(
            crate::Frame::new(Point3::origin(), normal, along),
            geom_core::Size::fixture(semi_x),
            geom_core::Size::fixture(semi_y),
        ));
        let at_y = Curve3::Ellipse(crate::Ellipse::new(
            crate::Frame::new(Point3::origin(), normal, -Vec3::unit_y()),
            geom_core::Size::fixture(semi_y),
            geom_core::Size::fixture(semi_x),
        ));
        let by_size = at_x.major_frame().unwrap();
        assert!((by_size.major_dir - Vec3::unit_y()).norm() < 1e-15);
        for (e, phase) in [(&at_x, 0.0), (&at_y, core::f64::consts::FRAC_PI_2)] {
            let f = e.section_frame(axis).unwrap();
            assert!((f.major_dir - along).norm() < 1e-15, "{e:?}");
            assert_eq!(
                (f.major, f.minor, f.phase),
                (semi_x, semi_y, phase),
                "{e:?}"
            );
            let vertex = Point3::origin() + f.major_dir * f.major;
            assert!(e.eval(f.phase).distance(vertex) < 1e-15, "{e:?}");
        }
        let across = Curve3::Ellipse(crate::Ellipse::new(
            crate::Frame::new(Point3::origin(), axis, Vec3::unit_x()),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(2.0),
        ));
        let f = across.section_frame(axis).unwrap();
        assert_eq!((f.phase, (f.major_dir - Vec3::unit_x()).norm()), (0.0, 0.0));
    }

    /// **The deciding conic doors mint their frames decided**: an
    /// ellipse ([`Curve3::ellipse`], [`Curve3::ellipse_anchored`]) or a
    /// spiric ([`Curve3::spiric`]) with no seam square to its axis
    /// refuses typed ([`EllipseInvalid::Frame`], [`SpiricInvalid::Frame`]),
    /// where the undecided square minted a frame of poison; on a frame
    /// already unit and square each reads, bit for bit, the frame the
    /// door used to square ([`Frame::new`]). Red with the undecided square
    /// back in either door (the degenerate frame then mints).
    #[test]
    fn the_conic_doors_refuse_a_frame_with_no_basis_and_keep_the_squared_bits() {
        let b = band();
        let (z, along) = (Vec3::unit_z(), Vec3::new(0.0, 0.0, 2.0));
        assert!(matches!(
            Curve3::ellipse(
                Point3::origin(),
                z,
                geom_core::Size::fixture(2.0),
                geom_core::Size::fixture(1.0),
                along
            ),
            Err(EllipseInvalid::Frame(_))
        ));
        assert!(matches!(
            Curve3::ellipse_anchored(
                Point3::origin(),
                z,
                along,
                (geom_core::Size::fixture(2.0), geom_core::Size::fixture(1.0))
            ),
            Err(EllipseInvalid::Frame(_))
        ));
        // A spiric's `u_ref` along its axis is refused before the frame,
        // as not square to it (`SpiricFrame::Orthogonal`); a zero seam
        // passes that reading and reaches the frame's own.
        assert!(matches!(
            Curve3::spiric(
                Point3::origin(),
                z,
                along,
                crate::RingTorus::fixture(5.0, 1.0, geom_core::Tol::witness()),
                2.0,
                b
            ),
            Err(SpiricInvalid::FrameNotOrthogonal)
        ));
        assert!(matches!(
            Curve3::spiric(
                Point3::origin(),
                z,
                Vec3::zero(),
                crate::RingTorus::fixture(5.0, 1.0, geom_core::Tol::witness()),
                2.0,
                b
            ),
            Err(SpiricInvalid::Frame(_))
        ));
        let bits = |f: &Frame<f64>| {
            [f.origin() - Point3::origin(), f.axis(), f.u_ref()]
                .map(|e| [e.x, e.y, e.z].map(f64::to_bits))
        };
        let (c, axis, seam) = (
            Point3::new(0.3, -1.2, 4.0),
            Vec3::new(0.48, 0.6, 0.64),
            Vec3::new(0.6, -0.48, 0.0),
        );
        let squared = Frame::new(c, axis, seam);
        let Ok(Curve3::Ellipse(e)) = Curve3::ellipse(
            c,
            axis,
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
            seam,
        ) else {
            panic!("an ellipse on a square frame mints")
        };
        assert_eq!(bits(&e.frame()), bits(&squared), "the ellipse's frame");
        let Ok(Curve3::Spiric { frame, .. }) = Curve3::spiric(
            c,
            axis,
            seam,
            crate::RingTorus::fixture(5.0, 1.0, geom_core::Tol::witness()),
            2.0,
            b,
        ) else {
            panic!("a spiric on a square frame mints")
        };
        assert_eq!(bits(&frame), bits(&squared), "the spiric's frame");
    }

    /// **An ellipse's reference along its normal is no basis, decided at
    /// rounding** (`EllipseFrame::Reference`): about the normal
    /// `(0.3, 0.4, 0.5)`, a reference `1.0000001` times it, or three times
    /// it, leaves a residual of rounding alone, and the door refuses it
    /// as no basis rather than minting a major direction of that noise
    /// (it minted `(0.408, 0.408, 0.816)` and `(−1, 0, 0)` with the
    /// lengths decided at the least band alone). A reference `1e-6` off
    /// the normal mints, its major direction the residual's. Red with the
    /// reference's sine undecided.
    #[test]
    fn an_ellipse_reference_along_its_normal_is_no_basis() {
        let n = Vec3::new(0.3, 0.4, 0.5);
        for u in [n * 1.0000001, n * 3.0] {
            let got = Curve3::ellipse(
                Point3::origin(),
                n,
                geom_core::Size::fixture(2.0),
                geom_core::Size::fixture(1.0),
                u,
            );
            assert!(
                matches!(
                    got,
                    Err(EllipseInvalid::Frame(OrthonormalizeError {
                        axis: geom_core::OrthoAxis::V,
                        error: geom_core::UnitVec3Error::Degenerate,
                    }))
                ),
                "reference {u:?}: {got:?}"
            );
        }
        let off = Vec3::new(1.0, 0.0, 0.0).cross(n).normalize();
        let tilted = n.normalize() + off * 1e-6;
        let Ok(Curve3::Ellipse(e)) = Curve3::ellipse(
            Point3::origin(),
            n,
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
            tilted,
        ) else {
            panic!("a reference 1e-6 off the normal mints")
        };
        assert!(
            (e.plane_basis().0 - off).norm() < 1e-9,
            "{:?}",
            e.plane_basis().0
        );
    }

    /// **The conic doors decide their frames dimensionless**
    /// (`EllipseFrame::Basis`, `SpiricFrame::Basis`, at the least band): an axis
    /// 1e-12 long is a direction, so an ellipse and a spiric about it
    /// mint, their frames unit and the axis `ẑ`; and at `Interval` an
    /// axis whose enclosure straddles zero escalates, as the frame's own
    /// typed refusal (its `Escalated` length, read as the constructor's
    /// escalation, under its own predicate), never a poisoned frame. Red
    /// against the frames decided at the metre band (the short axis then
    /// refuses), and against an in-band axis read as a decided one.
    #[test]
    fn the_conic_doors_decide_their_frames_dimensionless() {
        use geom_core::Interval;
        let b = band();
        let (short, seam) = (Vec3::new(0.0, 0.0, 1e-12), Vec3::new(1.0, 0.0, 0.0));
        let unit_z = |f: &Frame<f64>| (f.axis() - Vec3::unit_z()).norm() < 1e-15;
        let Ok(Curve3::Ellipse(e)) = Curve3::ellipse(
            Point3::origin(),
            short,
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
            seam,
        ) else {
            panic!("an ellipse about a 1e-12-long axis mints")
        };
        assert!(unit_z(&e.frame()), "{:?}", e.frame());
        let Ok(Curve3::Spiric { frame, .. }) = Curve3::spiric(
            Point3::origin(),
            short,
            seam,
            crate::RingTorus::fixture(5.0, 1.0, geom_core::Tol::witness()),
            2.0,
            b,
        ) else {
            panic!("a spiric about a 1e-12-long axis mints")
        };
        assert!(unit_z(&frame), "{frame:?}");
        let lift = |v: Vec3<f64>| v.map(Interval::from_f64);
        let straddle = Vec3::new(
            Interval::from_bounds(-1e-30, 1e-30),
            Interval::from_bounds(-1e-30, 1e-30),
            Interval::from_bounds(-1e-30, 1e-30),
        );
        let (o, i) = (Point3::origin().map(Interval::from_f64), Interval::from_f64);
        let ellipse = Curve3::ellipse(
            o,
            straddle,
            geom_core::Size::fixture(i(2.0)),
            geom_core::Size::fixture(i(1.0)),
            lift(seam),
        );
        match ellipse {
            Err(
                ref refused @ EllipseInvalid::Frame(OrthonormalizeError {
                    error: geom_core::UnitVec3Error::Escalated(diag),
                    ..
                }),
            ) => {
                assert_eq!(diag.predicate, Some(EllipseFrame::Basis.erased()));
                assert_eq!(
                    refused.escalation().map(|d| d.predicate),
                    Some(Some(EllipseFrame::Basis.erased()))
                );
                assert_ne!(
                    EllipseInvalid::escalated_subject(&diag),
                    geom_core::UNNAMED_DECISION
                );
            }
            other => panic!("an in-band axis escalates the ellipse's frame: {other:?}"),
        }
        let spiric = Curve3::spiric(
            o,
            straddle,
            lift(seam),
            crate::RingTorus::fixture(i(5.0), i(1.0), geom_core::Tol::witness()),
            i(2.0),
            b,
        );
        match spiric {
            Err(
                ref refused @ SpiricInvalid::Frame(OrthonormalizeError {
                    error: geom_core::UnitVec3Error::Escalated(diag),
                    ..
                }),
            ) => {
                assert_eq!(diag.predicate, Some(SpiricFrame::Basis.erased()));
                assert!(refused.escalation().is_some());
            }
            other => panic!("an in-band axis escalates the spiric's frame: {other:?}"),
        }
    }

    /// **The ellipse door decides no size** (DESIGN `[sizes]`): any two
    /// sizes build, in either order, and equal or sub-ε-separated ones
    /// are a genuine ellipse, the kind being the caller's pose decision.
    /// A zero, a negative or a NaN semi-axis is no size, refused at the
    /// mint before the door (`geom_core::Size`'s mint table).
    #[test]
    fn the_ellipse_door_builds_any_two_sizes() {
        let mk = |major: f64, minor: f64| {
            Curve3::ellipse(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(major),
                geom_core::Size::fixture(minor),
                Vec3::unit_x(),
            )
        };
        for (u, v) in [
            (2.0, 1.0),
            (1.0, 2.0),
            (1.0, 1.0),
            (1.0 + 2.0f64.powi(-31), 1.0),
            (1.0 + 5e-9, 1.0),
            (1.0, 1.0 + 5e-9),
            (2.0, 5e-9),
        ] {
            let c = mk(u, v).unwrap_or_else(|e| panic!("semi-axes ({u}, {v}) refused: {e}"));
            assert!(
                matches!(c, Curve3::Ellipse(e) if e.semi_axes() == (u, v)),
                "({u}, {v}): {c:?}"
            );
        }
    }

    proptest! {
        /// The ellipse's defining residuals at arbitrary θ on the tilted
        /// frame: the frame-coordinate quadratic (x/a)² + (y/b)² − 1
        /// vanishes and the point lies in the ellipse's plane.
        #[test]
        fn ellipse_point_lies_on_locus(theta in -50.0..50.0f64) {
            let e = tilted_ellipse();
            let Curve3::Ellipse(ellipse) = e else {
                panic!("fixture is an ellipse");
            }; let (center, axis, u_ref) = (ellipse.frame().origin(), ellipse.frame().axis(), ellipse.frame().u_ref());
            let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
            let v_ref = axis.cross(u_ref);
            let p = e.eval(theta);
            let d = p - center;
            let (x, y) = (d.dot(u_ref), d.dot(v_ref));
            let quad = (x / semi_u) * (x / semi_u) + (y / semi_v) * (y / semi_v) - 1.0;
            prop_assert!(quad.abs() <= 1e-12, "quadratic residual {quad:e}");
            prop_assert!(d.dot(axis).abs() <= 1e-13, "planarity");
        }

        /// Derivative geometry: P + P″ = center (the eccentric-anomaly
        /// identity), P′ ⊥ axis, and the speed interpolates the axes:
        /// |P′|² = major²·sin²θ + minor²·cos²θ.
        #[test]
        fn ellipse_derivative_geometry(theta in -50.0..50.0f64) {
            let e = tilted_ellipse();
            let Curve3::Ellipse(ellipse) = e else {
                panic!("fixture is an ellipse");
            }; let (center, axis) = (ellipse.frame().origin(), ellipse.frame().axis());
            let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
            let p = e.eval(theta);
            let d1 = e.deriv(theta);
            let d2 = e.deriv2(theta);
            prop_assert!((p.x + d2.x - center.x).abs() <= 1e-12);
            prop_assert!((p.y + d2.y - center.y).abs() <= 1e-12);
            prop_assert!((p.z + d2.z - center.z).abs() <= 1e-12);
            prop_assert!(d1.dot(axis).abs() <= 1e-12);
            let (s, c) = theta.sin_cos();
            let speed2 = semi_u.powi(2) * s.powi(2) + semi_v.powi(2) * c.powi(2);
            prop_assert!((d1.norm_squared() - speed2).abs() <= 1e-11);
        }

        /// Derivative-vs-Dual consistency (the M2 test axis) for the
        /// new variant: dual-of-eval reproduces `deriv`, value channel
        /// bit-identical; one order up for `deriv2`.
        #[test]
        fn ellipse_derivs_match_duals(theta in -50.0..50.0f64) {
            let e = tilted_ellipse();
            let ed: Curve3<Dual64> = e.fixture_at(geom_core::lift::Embed);
            let p = ed.eval(Dual::variable(theta));
            let pf = e.eval(theta);
            prop_assert_eq!(p.x.value.to_bits(), pf.x.to_bits());
            prop_assert_eq!(p.y.value.to_bits(), pf.y.to_bits());
            prop_assert_eq!(p.z.value.to_bits(), pf.z.to_bits());
            let d = e.deriv(theta);
            prop_assert!((p.x.deriv - d.x).abs() <= 1e-11);
            prop_assert!((p.y.deriv - d.y).abs() <= 1e-11);
            prop_assert!((p.z.deriv - d.z).abs() <= 1e-11);
            let dd = ed.deriv(Dual::variable(theta));
            let d2 = e.deriv2(theta);
            prop_assert!((dd.x.deriv - d2.x).abs() <= 1e-11);
            prop_assert!((dd.y.deriv - d2.y).abs() <= 1e-11);
            prop_assert!((dd.z.deriv - d2.z).abs() <= 1e-11);
        }

        /// Periodicity at the value level (the honest statement — the
        /// crate-doc policy; never bitwise).
        #[test]
        fn ellipse_periodicity_value_level(
            theta in -10.0..10.0f64,
            k in -100i32..100,
        ) {
            let e = tilted_ellipse();
            let p = e.eval(theta);
            let q = e.eval(theta + f64::from(k) * TAU);
            let slack = 1e-15 + 5e-15 * f64::from(k).abs();
            assert_point_close(p, q, slack);
        }
    }

    // ------------------------------------------------------------------
    // The spiric — the elbow's numbers in `tilted_circle`'s frame,
    // orthonormal to rounding (`|axis|² − 1 = −1.1e-16`: thirds do not
    // round exactly), so the closed forms are read against the plane
    // and speed identities rather than a coordinate-aligned special
    // case.
    // ------------------------------------------------------------------

    /// `T(R = 1.2, r = 0.225)` cut at stand-off `d = 0.05`: the klein
    /// elbow's moved rim (`torax_axial`'s `R`, `r − t`, `t`).
    fn tilted_spiric() -> Curve3<f64> {
        Curve3::spiric(
            Point3::new(-0.5, 4.0, 1.25),
            Vec3::new(2.0 / 3.0, 2.0 / 3.0, 1.0 / 3.0),
            Vec3::new(1.0 / 3.0, -2.0 / 3.0, 2.0 / 3.0),
            crate::RingTorus::fixture(1.2, 0.225, geom_core::Tol::witness()),
            0.05,
            band(),
        )
        .expect("the elbow's numbers are a ring torus cut short of its inner equator")
    }

    /// **The constructor's refusals, each on the number that breaks its
    /// predicate**, and the acceptance the fixture relies on. The
    /// ellipse constructor's row shape. The ring is its torus's, decided
    /// at the ring's mint (`surfaces::ring`'s table).
    #[test]
    fn spiric_constructor_decides_its_regime() {
        let mk = |big_r: f64, r: f64, d: f64, u_ref: Vec3<f64>| {
            Curve3::spiric(
                Point3::origin(),
                Vec3::unit_z(),
                u_ref,
                crate::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
                d,
                band(),
            )
        };
        assert!(matches!(
            mk(1.2, 0.225, 0.05, Vec3::unit_x()),
            Ok(Curve3::Spiric { .. })
        ));
        // A plane through the axis cuts two meridian circles, and a
        // circle is a `Circle`: the more exact kind, refused here so no
        // spiric is ever one.
        assert_eq!(
            mk(1.2, 0.225, 0.0, Vec3::unit_x()).err(),
            Some(SpiricInvalid::ThroughAxis)
        );
        // Exactly at the inner equator: the node, refused as the
        // regime boundary it is.
        assert_eq!(
            mk(1.2, 0.225, 0.975, Vec3::unit_x()).err(),
            Some(SpiricInvalid::NotTwoOvals)
        );
        assert_eq!(
            mk(1.2, 0.225, -1.0, Vec3::unit_x()).err(),
            Some(SpiricInvalid::NotTwoOvals)
        );
        // A cutting plane tilted 30° off the axis.
        let tilted = Vec3::new(0.75_f64.sqrt(), 0.0, 0.5);
        assert_eq!(
            mk(1.2, 0.225, 0.05, tilted).err(),
            Some(SpiricInvalid::FrameNotOrthogonal)
        );
    }

    /// **[`spiric_regime`] reads its two-oval margin across the swing.**
    /// At `R − r = 0.975` beside a swing of `0.5`, a margin `0.6` holds
    /// two ovals at every point served, a margin half a zero band past the
    /// swing escalates on the caller's floor row, and a margin `−0.6`
    /// reads past the inner equator; an offset in the zero band reads
    /// through the axis under the caller's own name. Red on a swing
    /// dropped (the half-band margin then reads two ovals) or on a row
    /// decided under another caller's name.
    #[test]
    fn spiric_regime_reads_its_margin_across_the_swing() {
        let ring = crate::RingTorus::fixture(1.2, 0.225, geom_core::Tol::witness());
        let sites = SpiricReader::PlaneTorus.sites();
        let [_, floor] = sites.two_ovals();
        let at = |margin: f64| spiric_regime(ring, 0.975 - margin, 0.5, sites, band());
        assert_eq!(at(0.6), Ok(SpiricRegime::TwoOvals), "clear of the swing");
        assert_eq!(
            at(-0.6),
            Ok(SpiricRegime::PastInnerEquator),
            "past the equator by more than the swing"
        );
        let in_band = at(0.5 + 0.5 * band().zero()).expect_err("floor in band");
        assert_eq!(in_band.decision(), floor, "{in_band:?}");
        assert_eq!(
            spiric_regime(ring, 1e-12, 0.5, sites, band()),
            Ok(SpiricRegime::ThroughAxis),
            "an offset in the zero band"
        );
        let poison = spiric_regime(ring, f64::NAN, 0.0, sites, band()).expect_err("poison");
        assert_eq!(poison.decision(), sites.off_axis(), "{poison:?}");
    }

    fn spiric_fields(c: &Curve3<f64>) -> (Point3<f64>, Vec3<f64>, Vec3<f64>, f64, f64, f64) {
        let Curve3::Spiric {
            frame,
            ring,
            offset,
        } = *c
        else {
            panic!("fixture is a spiric");
        };
        let major_radius = ring.major_radius();
        let minor_radius = ring.minor_radius();
        let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
        (center, axis, u_ref, major_radius, minor_radius, offset)
    }

    /// Every sample lies in the cutting plane and on the torus (the
    /// torus read in its own `(ρ, h)` half-plane), at rounding. The
    /// mutant `offset ↦ −offset` in `eval` puts the plane residual at
    /// `2|d| = 0.1`; the other oval (`u_ref, offset` both negated)
    /// passes this row by construction and is the mint's decision.
    #[test]
    fn spiric_lies_on_its_plane_and_its_torus() {
        let c = tilted_spiric();
        let (center, axis, u_ref, big_r, r, d) = spiric_fields(&c);
        let mut worst_plane = 0.0_f64;
        let mut worst_torus = 0.0_f64;
        for i in 0..10_000 {
            let v = f64::from(i) * TAU / 10_000.0 - 3.0;
            let p = c.eval(v);
            let w = p - center;
            worst_plane = worst_plane.max((w.dot(u_ref) - d).abs());
            let h = w.dot(axis);
            let rho = (w - axis * h).norm();
            worst_torus = worst_torus.max(((rho - big_r).hypot(h) - r).abs());
        }
        println!("[spiric] plane residual {worst_plane:e}, torus residual {worst_torus:e}");
        assert!(worst_plane <= 2e-15, "plane residual {worst_plane}");
        assert!(
            worst_torus <= 2e-15,
            "torus meridian residual {worst_torus}"
        );
    }

    /// `deriv` and `deriv2` against central differences of the closed
    /// form; kills a dropped `ρ/f` factor in `f′` (the speed would read
    /// `r` everywhere) or a dropped `f³` term in `f″`.
    #[test]
    fn spiric_derivatives_match_central_differences() {
        let c = tilted_spiric();
        for i in 0..2_000 {
            let v = f64::from(i) * TAU / 2_000.0 + 0.123;
            let h = 1e-5;
            let fd = (c.eval(v + h) - c.eval(v - h)) / (2.0 * h);
            let d1 = c.deriv(v);
            assert!((fd - d1).norm() <= 1e-8, "deriv at {v}: {d1:?} vs {fd:?}");
            let fd2 = (c.deriv(v + h) - c.deriv(v - h)) / (2.0 * h);
            let d2 = c.deriv2(v);
            assert!(
                (fd2 - d2).norm() <= 1e-7,
                "deriv2 at {v}: {d2:?} vs {fd2:?}"
            );
        }
    }

    /// `|dP/dv|` within `[r, r(R − r)/√((R − r)² − d²)]` at every sample;
    /// the floor is attained (at `v = 0` and `v = π`, where `sin v = 0`)
    /// and the sampled maximum reaches at least the `v = π/2` value
    /// `r·R/√(R² − d²)` (the `ρ²/(ρ² − d²)` factor — the mutant that
    /// drops it reads `r` everywhere). The ceiling is a bound, not
    /// attained: the factor peaks at `ρ = R − r`, where `sin v`
    /// vanishes.
    #[test]
    fn spiric_speed_within_its_bounds() {
        let c = tilted_spiric();
        let (_, _, _, big_r, r, d) = spiric_fields(&c);
        let ceiling = r * (big_r - r) / ((big_r - r).powi(2) - d * d).sqrt();
        let (mut lo, mut hi) = (f64::INFINITY, 0.0_f64);
        for i in 0..10_000 {
            let v = f64::from(i) * TAU / 10_000.0;
            let speed = c.deriv(v).norm();
            assert!(
                speed >= r - 1e-15,
                "speed {speed} below the floor {r} at {v}"
            );
            assert!(
                speed <= ceiling + 1e-15,
                "speed {speed} above the ceiling {ceiling} at {v}"
            );
            lo = lo.min(speed);
            hi = hi.max(speed);
        }
        assert!(
            (lo - r).abs() <= 1e-15,
            "the floor is attained: {lo} vs {r}"
        );
        // The rise above the floor, stated from `(d, R, r)`: at
        // `v = π/2` (a sample, `i = 2500`) `ρ = R` and
        // `|dP/dv| = r·R/√(R² − d²)`, which is what a dropped
        // `ρ²/(ρ² − d²)` factor flattens back to `r`.
        let rise = r * big_r / (big_r.powi(2) - d * d).sqrt();
        assert!(
            hi >= rise - 1e-15,
            "the sampled maximum {hi} is below the v = π/2 value {rise}"
        );
    }

    /// `param_near` inverts `eval` on the branch nearest the anchor, on
    /// either oval — the arithmetic reads the minor angle, not the
    /// side.
    #[test]
    fn spiric_param_near_inverts_eval_on_either_oval() {
        let c = tilted_spiric();
        let (center, axis, u_ref, big_r, r, d) = spiric_fields(&c);
        let other = Curve3::Spiric {
            frame: crate::Frame::new(center, axis, -u_ref),
            ring: crate::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
            offset: -d,
        };
        for i in 0..1_000 {
            let v = f64::from(i) * TAU / 1_000.0 - 2.0;
            for anchor in [v + 0.3, v - 1.2, v + TAU] {
                let t = c.param_near(c.eval(v), anchor).expect("a spiric inverts");
                let want = if anchor > v + 4.0 { v + TAU } else { v };
                assert!((t - want).abs() <= 1e-12, "param_near({v}, {anchor}) = {t}");
                // The other oval's point has the SAME minor angle.
                let t2 = c
                    .param_near(other.eval(v), anchor)
                    .expect("a spiric inverts");
                assert!((t2 - want).abs() <= 1e-12, "other oval: {t2} vs {want}");
            }
        }
    }

    /// **At a point `param_beside` is `param_near` bit for bit**, about the
    /// point's own antipode and a few ulps to either side of it, on every
    /// kind whose parameter is an angle; and so is [`Azimuth::beside`] the
    /// direction's [`Azimuth::near`]. Red where `near`'s own answer is named
    /// again, which at half a turn takes it a whole turn back.
    #[test]
    fn param_beside_is_param_near_on_half_turns() {
        use core::f64::consts::PI;
        let at = Point3::new(0.3, -0.7, 1.1);
        let (axis, u_ref) = (Vec3::unit_z(), Vec3::unit_x());
        let size = geom_core::Size::fixture;
        let kinds = [
            Curve3::circle(at, axis, size(0.8), u_ref),
            Curve3::ellipse(at, axis, size(1.3), size(0.6), u_ref).unwrap(),
            tilted_spiric(),
        ];
        let mut rng = test_utils::fuzz::Rng::from_seed(0x4a20);
        for c in &kinds {
            for _ in 0..20_000 {
                let v = rng.range(-7.0, 7.0);
                let way = if rng.below(2) == 0 { PI } else { -PI };
                let ulps = [-3, -2, -1, 0, 1, 2, 3][rng.below(7)];
                let p = c.eval(v);
                let from = f64::from_bits((v + way).to_bits().wrapping_add_signed(ulps));
                let near = c.param_near(p, from).unwrap();
                let azimuth = c.azimuth(p).unwrap();
                assert_eq!(
                    (
                        c.param_beside(p, from).unwrap().to_bits(),
                        azimuth.beside(from).to_bits(),
                    ),
                    (near.to_bits(), azimuth.near(from).to_bits()),
                    "{v} about {from}"
                );
            }
        }
    }

    /// The whole-period box contains every sample, on every axis
    /// (kills a dropped `axis·e` term), and is the amplitude
    /// construction and nothing wider: per axis `e` the box's span is
    /// `|m·e|·(f_max − f_min) + 2r·|axis·e|` to rounding, since the
    /// endpoint hull lies inside that amplitude box (kills a box padded
    /// or doubled along any channel).
    #[test]
    fn spiric_arc_aabb_contains_every_sample() {
        let c = tilted_spiric();
        let (_, axis, u_ref, big_r, r, d) = spiric_fields(&c);
        let (t0, t1) = (0.4, 2.9);
        let b = boxes::conic_arc_aabb(&c, t0, t1, c.eval(t0), c.eval(t1)).expect("a spiric boxes");
        let inside = |x: f64, lo: f64, hi: f64| lo <= x && x <= hi;
        for i in 0..10_000 {
            let v = f64::from(i) * TAU / 10_000.0;
            let p = c.eval(v);
            assert!(
                inside(p.x, b.min_x, b.max_x)
                    && inside(p.y, b.min_y, b.max_y)
                    && inside(p.z, b.min_z, b.max_z),
                "sample {p:?} escapes {b:?}"
            );
        }
        // The ceiling: each axis's span is exactly the amplitude
        // channel sum, to the bracket arithmetic's few ulps.
        let (f_min, f_max) = super::spiric_f_range(big_r, r, d);
        let m = axis.cross(u_ref);
        for (name, lo, hi, me, ae) in [
            ("x", b.min_x, b.max_x, m.x, axis.x),
            ("y", b.min_y, b.max_y, m.y, axis.y),
            ("z", b.min_z, b.max_z, m.z, axis.z),
        ] {
            let want = me.abs() * (f_max - f_min) + 2.0 * r * ae.abs();
            assert!(
                (hi - lo - want).abs() <= 1e-12,
                "{name}: box span {} vs the amplitude construction {want}",
                hi - lo
            );
        }
    }

    /// **The inner radicand keeps its digits at the fold**, on two
    /// witnesses just inside their inner equator:
    ///
    /// - `R = 100, r = 1, d = 99 − 1e-10`: `R − r` is exact, and the true
    ///   radicand is `(99 − d)·(99 + d)` to two roundings. Spelled
    ///   `99² − d²` it is off by the rounding of `d²` at `≈ 9801`, a
    ///   relative error near `5e-5`.
    /// - `R = 1024 + 2⁻⁴², r = 0.75 + 2⁻⁵⁰`, `d = R − r − 127·2⁻⁵⁰`
    ///   exactly, which rounds to a multiple of `2⁻⁴³`: `fl(R − r)` rounds
    ///   `2⁻⁵⁰` away, so `fl(R − r) − d` reads `128·2⁻⁵⁰` for the true
    ///   `127·2⁻⁵⁰`, a relative error near `0.8%` even in the product
    ///   form.
    #[test]
    fn the_inner_radicand_keeps_its_digits_at_the_fold() {
        let ulp = |k: i32| 2.0_f64.powi(k);
        let rows = [
            (100.0, 1.0, 99.0 - 1e-10, 99.0 - (99.0 - 1e-10)),
            (
                1024.0 + ulp(-42),
                0.75 + ulp(-50),
                1023.25 + ulp(-42) - ulp(-43),
                127.0 * ulp(-50),
            ),
        ];
        for (big_r, r, d, gap) in rows {
            let want = (gap * ((big_r - r) + d)).sqrt();
            let (f_min, _) = super::spiric_f_range(big_r, r, d);
            assert!(
                (f_min - want).abs() <= 4.0 * f64::EPSILON * want,
                "R = {big_r}, r = {r}: f_min {f_min:e} vs {want:e}, relative {:e}",
                (f_min - want).abs() / want
            );
            let rounded = (((big_r - r) - d) * ((big_r - r) + d)).sqrt();
            let squares = ((big_r - r).powi(2) - d.powi(2)).sqrt();
            assert!(
                (rounded - want).abs().max((squares - want).abs()) > 1e3 * f64::EPSILON * want,
                "R = {big_r}, r = {r}: the fixture no longer separates the forms: \
                 {rounded:e}, {squares:e} vs {want:e}"
            );
        }
    }

    mod spiric_interval {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;

        use super::*;

        /// `eval` at a bracketed `v` encloses the f64 point, and the
        /// plane and torus residual enclosures straddle zero.
        #[test]
        fn spiric_eval_encloses_the_f64_point_and_its_residuals_straddle_zero() {
            let c = tilted_spiric();
            let (center, axis, u_ref, big_r, r, d) = spiric_fields(&c);
            let ci = c.fixture_at(geom_core::lift::Embed);
            let (ci_center, ci_axis, ci_u_ref) = (
                center.map(Interval::from_f64),
                axis.map(Interval::from_f64),
                u_ref.map(Interval::from_f64),
            );
            for v in [0.0, 0.7, 2.9, -14.6, 300.0, core::f64::consts::PI] {
                let p = c.eval(v);
                let pi = ci.eval(Interval::from_f64(v));
                for (x, xi) in [(p.x, pi.x), (p.y, pi.y), (p.z, pi.z)] {
                    assert!(xi.lo() <= x && x <= xi.hi(), "enclosure {xi:?} misses {x}");
                }
                let w = pi - ci_center;
                let plane = w.dot(ci_u_ref) - Interval::from_f64(d);
                assert!(plane.lo() <= 0.0 && 0.0 <= plane.hi(), "plane {plane:?}");
                let h = w.dot(ci_axis);
                let rho = (w - ci_axis * h).norm();
                let torus = ((rho - Interval::from_f64(big_r)) * (rho - Interval::from_f64(big_r))
                    + h * h)
                    .sqrt()
                    - Interval::from_f64(r);
                assert!(torus.lo() <= 0.0 && 0.0 <= torus.hi(), "torus {torus:?}");
            }
        }

        /// The box door at the interval scalar, on POINT brackets: the
        /// lifted fixture's brackets are single f64 values, so this
        /// box is bit-for-bit the f64 twin's (the door brackets with
        /// `lo()`/`hi()` and both are the point) — what this row checks is that the
        /// `Interval` scalar passes the door and the result contains
        /// every f64 sample. It cannot see an inward-turned bracket;
        /// the wide-bracket row below is that reader.
        #[test]
        fn spiric_arc_aabb_contains_every_sample_at_interval() {
            let c = tilted_spiric();
            let ci = c.fixture_at(geom_core::lift::Embed);
            let (t0, t1) = (Interval::from_f64(0.4), Interval::from_f64(2.9));
            let b = boxes::conic_arc_aabb(&ci, t0, t1, ci.eval(t0), ci.eval(t1)).expect("boxes");
            for i in 0..10_000 {
                let v = f64::from(i) * TAU / 10_000.0;
                let p = c.eval(v);
                assert!(
                    b.min_x <= p.x
                        && p.x <= b.max_x
                        && b.min_y <= p.y
                        && p.y <= b.max_y
                        && b.min_z <= p.z
                        && p.z <= b.max_z,
                    "sample {p:?} escapes {b:?}"
                );
            }
        }

        /// **A WIDE bracket must box every member.** A carrier whose
        /// `offset` is the bracket `[0.05, 0.06]` describes a family of
        /// spirics; the f64 twins at the bracket's two ends sample the
        /// `m`-faces of the box, so a bracket turned inward
        /// (`[f_min.hi, f_max.lo]`) lets them escape by
        /// `≈ 5.65e-4` — the reader the point-bracket row above cannot
        /// be. Adopted from the v6 dual's second reviewer lane
        /// (`sp1a_wide_bracket_box_contains_every_member_twin`),
        /// authorship preserved.
        #[test]
        fn spiric_wide_bracket_box_contains_every_member_twin() {
            let iv = Interval::from_f64;
            let ci = Curve3::Spiric {
                frame: crate::Frame::new(
                    Point3::new(iv(0.0), iv(0.0), iv(0.0)),
                    Vec3::new(iv(0.0), iv(0.0), iv(1.0)),
                    Vec3::new(iv(1.0), iv(0.0), iv(0.0)),
                ),
                ring: crate::RingTorus::fixture(iv(1.2), iv(0.225), geom_core::Tol::witness()),
                offset: Interval::from_bounds(0.05, 0.06),
            };
            let (t0, t1) = (iv(0.0), iv(TAU));
            let b = boxes::conic_arc_aabb(&ci, t0, t1, ci.eval(t0), ci.eval(t1)).expect("boxes");
            let mut worst = f64::NEG_INFINITY;
            for d in [0.05, 0.06] {
                let twin = Curve3::Spiric {
                    frame: crate::Frame::new(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::new(0.0, 0.0, 1.0),
                        Vec3::new(1.0, 0.0, 0.0),
                    ),
                    ring: crate::RingTorus::fixture(1.2, 0.225, geom_core::Tol::witness()),
                    offset: d,
                };
                for i in 0..10_000 {
                    let v = f64::from(i) * TAU / 10_000.0;
                    let p = twin.eval(v);
                    for (x, lo, hi) in [
                        (p.x, b.min_x, b.max_x),
                        (p.y, b.min_y, b.max_y),
                        (p.z, b.min_z, b.max_z),
                    ] {
                        worst = worst.max(lo - x).max(x - hi);
                    }
                }
            }
            assert!(
                worst <= 0.0,
                "a member twin escapes the wide-bracket box by {worst:e}"
            );
        }
    }

    mod ellipse_interval {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;

        use super::*;

        /// Truth containment through identities at the interval scalar:
        /// the frame quadratic and planarity residuals enclose zero.
        #[test]
        fn ellipse_residuals_enclose_zero() {
            let e = super::tilted_ellipse();
            let ei = e.fixture_at(geom_core::lift::Embed);
            let Curve3::Ellipse(ellipse) = ei else {
                panic!("fixture is an ellipse");
            };
            let (center, axis, u_ref) = (
                ellipse.frame().origin(),
                ellipse.frame().axis(),
                ellipse.frame().u_ref(),
            );
            let (semi_u, semi_v) = (ellipse.semi_u(), ellipse.semi_v());
            let v_ref = axis.cross(u_ref);
            for theta in [0.0, 0.7, 2.9, -14.6, 300.0] {
                let p = ei.eval(Interval::from_f64(theta));
                let d = p - center;
                let (x, y) = (d.dot(u_ref), d.dot(v_ref));
                let quad =
                    (x / semi_u) * (x / semi_u) + (y / semi_v) * (y / semi_v) - Interval::one();
                assert!(
                    quad.lo() <= 0.0 && 0.0 <= quad.hi(),
                    "θ = {theta}: quadratic [{}, {}]",
                    quad.lo(),
                    quad.hi()
                );
                assert!(quad.hi() - quad.lo() < 1e-12);
                let plane_res = d.dot(axis);
                assert!(plane_res.lo() <= 0.0 && 0.0 <= plane_res.hi());
            }
        }
    }

    // ------------------------------------------------------------------
    // Totality and poison
    // ------------------------------------------------------------------

    #[test]
    fn a_poisoned_nurbs_net_evaluates_to_poison() {
        let n: Curve3<f64> = crate::test_support::poisoned_nurbs_segment();
        let p = n.eval(0.5);
        assert!(p.x.is_nan() && p.y.is_nan() && p.z.is_nan());
        let d = n.deriv(0.5);
        assert!(d.x.is_nan() && d.y.is_nan() && d.z.is_nan());
        let d2 = n.deriv2(0.5);
        assert!(d2.x.is_nan() && d2.y.is_nan() && d2.z.is_nan());
        let (jp, jd) = n.ders1(0.5);
        assert!(jp.x.is_nan() && jp.y.is_nan() && jp.z.is_nan());
        assert!(jd.x.is_nan() && jd.y.is_nan() && jd.z.is_nan());
        // The poison is the quiet NaN `from_f64(NAN)` mints, bit for bit,
        // not some other NaN payload an evaluator's arithmetic produced.
        let quiet = f64::NAN.to_bits();
        for (what, v) in [("x", p.x), ("y", p.y), ("z", p.z), ("dx", d.x)] {
            assert_eq!(v.to_bits(), quiet, "{what}: poison bits {:#x}", v.to_bits());
        }
        let d2 = n.deriv2(f64::NAN);
        assert!(
            d2.x.is_nan() && d2.y.is_nan() && d2.z.is_nan(),
            "a poison parameter on a poisoned net"
        );
    }

    /// A described NURBS fixture: the rational quadratic quarter circle
    /// of radius 2 about the origin in the xy-plane (weights
    /// `[1, √2/2, 1]`), so the payload is rational and non-trivial.
    fn quarter_circle_nurbs() -> Curve3<f64> {
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = vec![
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(2.0, 2.0, 0.0),
            Point3::new(0.0, 2.0, 0.0),
        ];
        let weights = vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0];
        Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, control, weights).unwrap()))
    }

    /// A described NURBS lifts as its PAYLOAD: the lifted curve's value
    /// channel is the source's evaluation bit for bit, and its tangent
    /// channel is the source's closed-form derivative to rounding.
    #[test]
    fn described_nurbs_lifts_as_its_payload_at_dual() {
        let c = quarter_circle_nurbs();
        let cd: Curve3<Dual64> = c.fixture_at(geom_core::lift::Embed);
        for t in [0.0, 0.3, 0.5, 0.75, 1.0] {
            let p = cd.eval(Dual::variable(t));
            let q = c.eval(t);
            let d = c.deriv(t);
            for (name, lifted, source, tangent) in [
                ("x", p.x, q.x, d.x),
                ("y", p.y, q.y, d.y),
                ("z", p.z, q.z, d.z),
            ] {
                assert_eq!(
                    lifted.value.to_bits(),
                    source.to_bits(),
                    "t = {t}: lifted {name} = {} vs source {source}",
                    lifted.value
                );
                assert!(
                    (lifted.deriv - tangent).abs() <= 1e-12 * (1.0 + tangent.abs()),
                    "t = {t}: lifted d{name} = {} vs source {tangent}",
                    lifted.deriv
                );
            }
        }
    }

    /// A described NURBS with the structure the quarter circle lacks:
    /// degree 4, interior knots at multiplicities 1, 2 and 3 (= p − 1),
    /// weights spanning twelve orders of magnitude.
    fn knotted_curve() -> Curve3<f64> {
        let knots = geom_core::spline::KnotVector::clamped(
            vec![
                0.0, 0.0, 0.0, 0.0, 0.0, 0.2, 0.5, 0.5, 0.8, 0.8, 0.8, 1.0, 1.0, 1.0, 1.0, 1.0,
            ],
            4,
        )
        .unwrap();
        let control: Vec<Point3<f64>> = (0..11)
            .map(|i| {
                let x = i as f64;
                Point3::new(x * 0.5 - 2.0, (x * 0.8).sin() * 1.5, (x * 0.3).cos())
            })
            .collect();
        let weights = vec![1.0, 1e6, 1e-6, 3.0, 2e5, 5e-5, 1.0, 1e4, 1e-4, 7.0, 1.0];
        Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, control, weights).unwrap()))
    }

    /// Every knot value (so every span boundary) and every nonempty
    /// span's midpoint of a NURBS curve.
    fn knot_and_span_params(c: &Curve3<f64>) -> Vec<f64> {
        let Curve3::Nurbs(n) = c else {
            panic!("fixture is a NURBS");
        };
        let knots = n.knots_f64_interim().knots();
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

    /// The lift carries the STRUCTURE verbatim — every knot, the degree,
    /// every weight — and the lifted curve evaluates to the source at
    /// every knot value, span boundary and span midpoint. A lift that
    /// perturbs an interior knot or a weight is red here and nowhere in
    /// the payload rows above.
    #[test]
    fn knotted_nurbs_lift_carries_structure_verbatim_at_dual() {
        let c = knotted_curve();
        let Curve3::Nurbs(source) = &c else {
            panic!("fixture is a NURBS");
        };
        let cd: Curve3<Dual64> = c.fixture_at(geom_core::lift::Embed);
        let Curve3::Nurbs(lifted) = &cd else {
            panic!("a described NURBS lifted to another variant");
        };
        assert_eq!(
            lifted.knots_f64_interim(),
            source.knots_f64_interim(),
            "knots must be carried verbatim"
        );
        assert_eq!(
            lifted.weights_f64_interim(),
            source.weights_f64_interim(),
            "the weights\' value channel must be carried verbatim"
        );
        for t in knot_and_span_params(&c) {
            let p = cd.eval(Dual::variable(t));
            let q = c.eval(t);
            let d = c.deriv(t);
            for (name, lifted, source, tangent) in [
                ("x", p.x, q.x, d.x),
                ("y", p.y, q.y, d.y),
                ("z", p.z, q.z, d.z),
            ] {
                assert_eq!(
                    lifted.value.to_bits(),
                    source.to_bits(),
                    "t = {t}: lifted {name} = {} vs source {source}",
                    lifted.value
                );
                assert!(
                    (lifted.deriv - tangent).abs() <= 1e-9 * (1.0 + tangent.abs()),
                    "t = {t}: lifted d{name} = {} vs source {tangent}",
                    lifted.deriv
                );
            }
        }
    }

    /// `ders1_in_span` is `eval_in_span` and `deriv_in_span` bit for
    /// bit — one order-1 pass answering both — on the knotted fixture
    /// at every knot value, span boundary and span midpoint.
    #[test]
    fn ders1_in_span_is_eval_and_deriv_bit_for_bit() {
        let c = knotted_curve();
        let Curve3::Nurbs(n) = &c else {
            panic!("fixture is a NURBS");
        };
        for t in knot_and_span_params(&c) {
            let span = n.span_at(t).expect("a numeric parameter");
            let (p, d) = span.ders1_in_span(t);
            let q = span.eval_in_span(t);
            let e = span.deriv_in_span(t);
            for (name, a, b) in [
                ("x", p.x, q.x),
                ("y", p.y, q.y),
                ("z", p.z, q.z),
                ("dx", d.x, e.x),
                ("dy", d.y, e.y),
                ("dz", d.z, e.z),
            ] {
                assert_eq!(a.to_bits(), b.to_bits(), "t = {t}: {name} {a} vs {b}");
            }
        }
    }

    /// `ders1` is `eval` and `deriv` bit for bit at the whole-curve
    /// level — one span selection and one order-1 pass answering both
    /// — on the knotted fixture at every knot value, span boundary and
    /// span midpoint. A differential, not a digest: a one-ulp move in
    /// either half against its own evaluator reds it by name.
    #[test]
    fn ders1_is_eval_and_deriv_bit_for_bit() {
        let c = knotted_curve();
        for t in knot_and_span_params(&c) {
            let (p, d) = c.ders1(t);
            let q = c.eval(t);
            let e = c.deriv(t);
            for (name, a, b) in [
                ("x", p.x, q.x),
                ("y", p.y, q.y),
                ("z", p.z, q.z),
                ("dx", d.x, e.x),
                ("dy", d.y, e.y),
                ("dz", d.z, e.z),
            ] {
                assert_eq!(a.to_bits(), b.to_bits(), "t = {t}: {name} {a} vs {b}");
            }
        }
    }

    /// The analytic arms' `ders1` is their `eval` and `deriv` bit for
    /// bit: the line's closed form, the circle's one azimuthal frame
    /// against the two frames the pair builds, the ellipse's one
    /// `sin_cos` against the pair's two, the spiric's one `sin_cos` and
    /// one `sqrt` against the pair's two of each — on the tilted
    /// fixtures, at parameters that are not special to any of them.
    #[test]
    fn analytic_ders1_is_eval_and_deriv_bit_for_bit() {
        let line = Curve3::line(
            Point3::new(1.0, -2.0, 0.5),
            crate::stated_direction(Vec3::new(3.0 / 13.0, -4.0 / 13.0, 12.0 / 13.0)),
        );
        for (kind, c) in [
            ("line", line),
            ("circle", tilted_circle()),
            ("ellipse", tilted_ellipse()),
            ("spiric", tilted_spiric()),
        ] {
            for t in [-7.3, -1.0, 0.0, 0.37, 1.0, FRAC_PI_2, 2.9, TAU, 41.5] {
                let (p, d) = c.ders1(t);
                let q = c.eval(t);
                let e = c.deriv(t);
                for (name, a, b) in [
                    ("x", p.x, q.x),
                    ("y", p.y, q.y),
                    ("z", p.z, q.z),
                    ("dx", d.x, e.x),
                    ("dy", d.y, e.y),
                    ("dz", d.z, e.z),
                ] {
                    assert_eq!(
                        a.to_bits(),
                        b.to_bits(),
                        "{kind} at t = {t}: {name} {a} vs {b}"
                    );
                }
            }
        }
    }

    /// `ders1_in_span` is `ders_in_span`'s first two components bit for
    /// bit — the order-1 pass and the order-2 pass agree on everything
    /// the order-2 pass does not need its third row for — on the
    /// knotted fixture at every knot value, span boundary and span
    /// midpoint.
    ///
    /// This is what licenses a consumer that binds `C″` to `_` to drop
    /// to the order-1 door. It does NOT follow from
    /// [`ders1_in_span_is_eval_and_deriv_bit_for_bit`]: that row pins
    /// the order-1 door against the two single-value doors, and the
    /// order-2 door's own doc claims only its arithmetic, not agreement
    /// with a shorter pass.
    #[test]
    fn ders1_in_span_is_ders_in_spans_first_two_bit_for_bit() {
        let c = knotted_curve();
        let Curve3::Nurbs(n) = &c else {
            panic!("fixture is a NURBS");
        };
        for t in knot_and_span_params(&c) {
            let span = n.span_at(t).expect("a numeric parameter");
            let (p, d) = span.ders1_in_span(t);
            let (q, e, _) = span.ders_in_span(t);
            for (name, a, b) in [
                ("x", p.x, q.x),
                ("y", p.y, q.y),
                ("z", p.z, q.z),
                ("dx", d.x, e.x),
                ("dy", d.y, e.y),
                ("dz", d.z, e.z),
            ] {
                assert_eq!(a.to_bits(), b.to_bits(), "t = {t}: {name} {a} vs {b}");
            }
        }
    }

    #[test]
    fn poison_parameter_poisons_the_point() {
        let c = xy_circle(2.0);
        let p = c.eval(f64::NAN);
        assert!(p.x.is_nan() && p.y.is_nan() && p.z.is_nan());
        let d = c.deriv(f64::NAN);
        assert!(d.x.is_nan() && d.y.is_nan() && d.z.is_nan());
        let (jp, jd) = c.ders1(f64::NAN);
        assert!(jp.x.is_nan() && jp.y.is_nan() && jp.z.is_nan());
        assert!(jd.x.is_nan() && jd.y.is_nan() && jd.z.is_nan());
        let line = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let lp = line.eval(f64::NAN);
        assert!(lp.x.is_nan() && lp.y.is_nan() && lp.z.is_nan());
        // The line's deriv is parameter-independent — NaN t does not
        // poison it (there is nothing to poison: the tangent is data).
        assert_eq!(line.deriv(f64::NAN).x, 1.0);
        assert_eq!(line.ders1(f64::NAN).1.x, 1.0);
    }

    #[test]
    fn extreme_parameters_do_not_panic() {
        let c = xy_circle(2.0);
        for t in [f64::INFINITY, f64::NEG_INFINITY, 1e300, -1e300, f64::MAX] {
            // sin_cos(±∞) is NaN (poison), huge finite values evaluate;
            // either way: total, no panic.
            let _ = c.eval(t);
            let _ = c.deriv(t);
            let _ = c.deriv2(t);
            let _ = c.ders1(t);
        }
        // ±∞ specifically poisons through sin_cos — every channel of
        // the point, not the first one.
        let p = c.eval(f64::INFINITY);
        assert!(p.x.is_nan() && p.y.is_nan() && p.z.is_nan());
        let (jp, jd) = c.ders1(f64::INFINITY);
        assert!(jp.x.is_nan() && jp.y.is_nan() && jp.z.is_nan());
        assert!(jd.x.is_nan() && jd.y.is_nan() && jd.z.is_nan());
    }

    // ------------------------------------------------------------------
    // Interval instantiation
    // ------------------------------------------------------------------

    mod interval {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;

        use super::*;

        fn contains(enclosure: Interval, x: f64) -> bool {
            enclosure.lo() <= x && x <= enclosure.hi()
        }

        /// Truth containment via residuals (the module rule in
        /// geom-core's interval.rs: transcendental results are tested
        /// through identities, not f64-value containment): at interval
        /// type, |P − center|² − r² and (P − center)·axis both enclose 0.
        #[test]
        fn circle_residuals_enclose_zero() {
            let c = super::tilted_circle();
            let ci = c.fixture_at(geom_core::lift::Embed);
            let (center, axis, r) = match ci {
                Curve3::Circle(circle) => {
                    let (center, axis) = (circle.frame().origin(), circle.frame().axis());
                    let radius = circle.radius();
                    (center, axis, radius)
                }
                _ => panic!("fixture is a circle"),
            };
            for theta in [0.0, 0.7, 2.9, -14.6, 300.0] {
                let p = ci.eval(Interval::from_f64(theta));
                let radial = p - center;
                let dist_res = radial.norm_squared() - r.powi(2);
                assert!(
                    contains(dist_res, 0.0),
                    "θ = {theta}: |P − c|² − r² = [{}, {}]",
                    dist_res.lo(),
                    dist_res.hi()
                );
                assert!(dist_res.hi() - dist_res.lo() < 1e-12);
                let plane_res = radial.dot(axis);
                assert!(contains(plane_res, 0.0), "θ = {theta}: planarity");
                assert!(plane_res.hi() - plane_res.lo() < 1e-13);
            }
        }

        /// The line evaluator is exact-ops only (+, ·), so the f64
        /// evaluation IS contained in the interval evaluation — the
        /// assertable form of enclosure containment for this variant.
        #[test]
        fn line_encloses_f64_evaluation() {
            let line = Curve3::line(
                Point3::new(1.0, -2.0, 0.5),
                crate::stated_direction(Vec3::new(3.0 / 13.0, 4.0 / 13.0, 12.0 / 13.0)),
            );
            let li = line.fixture_at(geom_core::lift::Embed);
            for t in [0.0, 1.75, -3.5e2, 1234.5678] {
                let p = line.eval(t);
                let pi = li.eval(Interval::from_f64(t));
                assert!(contains(pi.x, p.x) && contains(pi.y, p.y) && contains(pi.z, p.z));
            }
        }

        /// The containment form of periodicity: evaluating over
        /// θ + k·tau() (the τ *enclosure*) yields an enclosure
        /// containing the true point, which equals the true point at θ —
        /// so the θ-evaluation and the shifted evaluation must overlap.
        #[test]
        fn circle_periodicity_containment_form() {
            let ci = super::tilted_circle().fixture_at(geom_core::lift::Embed);
            let theta = Interval::from_f64(0.7);
            let k = Interval::from_f64(3.0);
            let p = ci.eval(theta);
            let q = ci.eval(theta + Interval::tau() * k);
            for (a, b) in [(p.x, q.x), (p.y, q.y), (p.z, q.z)] {
                assert!(
                    a.lo() <= b.hi() && b.lo() <= a.hi(),
                    "enclosures [{}, {}] and [{}, {}] must intersect \
                     (both contain the same true point)",
                    a.lo(),
                    a.hi(),
                    b.lo(),
                    b.hi()
                );
            }
        }

        /// NaI in → NaI out (surfaced as NaN brackets through Bounds),
        /// and an all-poison Nurbs net poisons at interval type too.
        #[test]
        fn poison_propagates_at_interval() {
            let ci = super::xy_circle(2.0).fixture_at(geom_core::lift::Embed);
            let p = ci.eval(Interval::from_f64(f64::NAN));
            assert!(p.x.lo().is_nan() && p.y.lo().is_nan() && p.z.lo().is_nan());
            let n: Curve3<Interval> = crate::test_support::poisoned_nurbs_segment();
            // All-poison, not first-channel-poison.
            let q = n.eval(Interval::zero());
            assert!(q.x.is_poison() && q.y.is_poison() && q.z.is_poison());
        }

        /// The interval half of the payload-lift row: a described NURBS
        /// lifts as its payload, and the lifted enclosure brackets the
        /// source's f64 evaluation at every sampled parameter.
        #[test]
        fn described_nurbs_lifts_as_its_payload_at_interval() {
            let c = super::quarter_circle_nurbs();
            let ci = c.fixture_at(geom_core::lift::Embed);
            for t in [0.0, 0.3, 0.5, 0.75, 1.0] {
                let p = ci.eval(Interval::from_f64(t));
                let q = c.eval(t);
                for (name, enclosure, source) in [("x", p.x, q.x), ("y", p.y, q.y), ("z", p.z, q.z)]
                {
                    assert!(
                        contains(enclosure, source),
                        "t = {t}: lifted {name} = [{}, {}] must contain source {source}",
                        enclosure.lo(),
                        enclosure.hi()
                    );
                    assert!(
                        enclosure.hi() - enclosure.lo() < 1e-12,
                        "t = {t}: {name} too wide"
                    );
                }
            }
        }

        /// The interval half of the structure row: knots and weights
        /// verbatim, and the lifted enclosure brackets the source at
        /// every knot value, span boundary and span midpoint. The width
        /// bound is a FIXTURE PIN (this net, these weights), not a
        /// degradation guard: what it measures is the evaluator's
        /// cancellation under extreme weights, not any width the lift
        /// adds (the lift adds none — every bracket is a point).
        #[test]
        fn knotted_nurbs_lift_carries_structure_verbatim_at_interval() {
            let c = super::knotted_curve();
            let Curve3::Nurbs(source) = &c else {
                panic!("fixture is a NURBS");
            };
            let ci = c.fixture_at(geom_core::lift::Embed);
            let Curve3::Nurbs(lifted) = &ci else {
                panic!("a described NURBS lifted to another variant");
            };
            assert_eq!(
                lifted.knots_f64_interim(),
                source.knots_f64_interim(),
                "knots must be carried verbatim"
            );
            assert_eq!(
                lifted.weights_f64_interim(),
                source.weights_f64_interim(),
                "the weights\' value channel must be carried verbatim"
            );
            for t in super::knot_and_span_params(&c) {
                let p = ci.eval(Interval::from_f64(t));
                let q = c.eval(t);
                for (name, enclosure, source) in [("x", p.x, q.x), ("y", p.y, q.y), ("z", p.z, q.z)]
                {
                    assert!(
                        contains(enclosure, source),
                        "t = {t}: lifted {name} = [{}, {}] must contain source {source}",
                        enclosure.lo(),
                        enclosure.hi()
                    );
                    assert!(
                        enclosure.hi() - enclosure.lo() <= 1e-8 * (1.0 + source.abs()),
                        "t = {t}: {name} width {} (fixture pin)",
                        enclosure.hi() - enclosure.lo()
                    );
                }
            }
        }

        /// `Dual<Interval>` instantiates cleanly and its derivative
        /// enclosure intersects the closed-form derivative enclosure
        /// (both bracket the true tangent).
        #[test]
        fn dual_interval_instantiates() {
            use geom_core::DualInterval;
            let c = super::tilted_circle();
            // Lift f64 → Interval → Dual<Interval>, constants throughout
            // except the evaluation parameter.
            let cd: Curve3<DualInterval> = c
                .fixture_at(geom_core::lift::Embed)
                .fixture_at(geom_core::lift::Stated(Dual::constant));
            let p = cd.eval(Dual::variable(Interval::from_f64(0.7)));
            let ci = c.fixture_at(geom_core::lift::Embed);
            let d = ci.deriv(Interval::from_f64(0.7));
            for (dual_ch, closed) in [(p.x.deriv, d.x), (p.y.deriv, d.y), (p.z.deriv, d.z)] {
                assert!(
                    dual_ch.lo() <= closed.hi() && closed.lo() <= dual_ch.hi(),
                    "derivative enclosures [{}, {}] and [{}, {}] must intersect",
                    dual_ch.lo(),
                    dual_ch.hi(),
                    closed.lo(),
                    closed.hi()
                );
            }
        }
    }
}
