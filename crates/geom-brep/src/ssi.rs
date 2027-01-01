//! **Rung 3 of the C1 ladder: surface–surface intersection by
//! march-then-certify, with in-op exhaustiveness** (M5 PR 7 — C2, C3,
//! C12.8).
//!
//! # The shape of the operation
//!
//! ```text
//!   subdivision  ──►  seeds  ──►  marcher  ──►  fit  ──►  C2 certificate
//!   (exhaustive)      (never      (UNTRUSTED)   (PR 4)    (three limbs,
//!        │             luck)                              the only gate)
//!        └────────────────── accounting ◄─── uniqueness tubes ──┘
//! ```
//!
//! Four modules, four obligations, and the boundary between them is the
//! whole design:
//!
//! - [`march`](mod@march) generates candidates and is **trusted for nothing**. A
//!   branch jump is not caught by a step predicate (no local datum can
//!   prove "no other branch within reach"); it becomes a certificate
//!   refusal.
//! - [`certify`] is the only gate: on-locus residuals, a control-hull
//!   sup-norm bound, and a uniqueness tube that *proves* one-arc-ness
//!   over a box chain. All three, always (OQ2).
//! - [`exhaust`] closes the never-silence obligation: every cell of the
//!   bounded domain is excluded, accounted, or the operation refuses
//!   typed at the named floor. It is also the seed generator, so
//!   "marching finds it" never depends on luck.
//! - [`enclose`] supplies every certified bound, in certification arithmetic only.
//!
//! # The arms wired here
//!
//! The arms below are the ones this module traces. Every other rung-3
//! arm of the C5 table keeps its typed refusal **citing its
//! unimplemented trace shape** — per-arm retirement, never wholesale
//! (C12.1).
//!
//! | arm | trace shape | why |
//! |---|---|---|
//! | [`cylinder_sphere_ssi`] | **ℝ³** implicit pair, 2×3 SVD | shape (iv)'s planted small loop and the σ₂-sliver row — **retired**, all three limbs (M5 PR 7) |
//! | [`cone_ruled_ssi`] | **ℝ³** implicit pair, 2×3 SVD | a cone against an oblique cylinder, another cone or a sphere, past its pose's ruling sweep and closed-form margins, the cone read through its elevation |
//! | [`sphere_torus_ssi`], [`cylinder_torus_ssi`], [`torus_torus_ssi`], [`cone_torus_ssi`] | **ℝ³** implicit pair, 2×3 SVD | the torus pairs, each past its pose's critical gap, the torus read through its quartic and the cone through its elevation, limb 2 read through the edge certificate's reader |
//! | [`Section`] | **ℝ⁴** on two NURBS charts, 3×4 SVD | the shelled loft's wall–wall seams — all three limbs, the third the two-chart tube; one complete operation read at a seed or whole (`pair`) |
//! | [`ImplicitSection`] | **ℝ²** residual × chart, 1×2 SVD | a plane, cylinder, cone, sphere or ring torus against a NURBS wall: shape (iii)'s substrate (M5 PR 7b, folded onto this trace), and the classification's whole reading where its sweep declines — all three limbs, the third the chart tube read against the partner's form; one complete operation read at a seed or whole (`implicit_chart`) |
//!
//! # The plane × NURBS arm
//!
//! A plane against a NURBS wall is traced on the wall's chart alone, the
//! 1×2 trace ([`ImplicitSection`]), as every implicit partner is: the
//! carrier is the wall's image of the traced pcurve, fitted with it on
//! one shared parameter (the OQ4 identity, which
//! [`trace_plane_nurbs_uncertified`] exposes, the plane's pcurve the
//! carrier's exact affine image on the plane's chart), certified surface
//! foot points for limb 1, the chart-form uniqueness tube for limb 3, and
//! UV-domain exhaustiveness. Limb 2 against the NURBS operand, a *tight*
//! between-samples sup bound, is **tensor-product Bernstein
//! composition** (`geom_core::spline::compose::tensor`), which encloses
//! the difference `S(P(t)) − C(t)` as ONE composite at the coefficient
//! level, so the bound tracks the residual's own scale (measured within
//! ~1% of a 2·10⁵-sample dense scan on the wall fixture): the arm is
//! live **with its proof** (C12.1), never as a "sampled max pretending
//! to be a bound" (C2.2).
//!
//! One honesty note the tight bound surfaces: the certificate sees the
//! *fit pair's* real between-samples deviation. Where the wall's section
//! curvature crosses zero, the step rule's fit rung (`h_fit ∝ (ε/κ³)^¼`)
//! unbinds and the realized deviation of the two fits can exceed ε (on
//! the 1×2 trace 2.41e-9 m at march-ε = 1e-9 on a gently inflected
//! wall, `work/sectarms/the-implicit-chart-march-does-not-read-its-pcurves-timing.md`)
//! — the certificate then refuses that carrier at limb 2 and refines it,
//! the honest verdict about it, not a bound artifact. A wall with
//! slowly-varying section curvature certifies with two orders of
//! headroom.
//!
//! Far-from-origin operands meet the projection and exhaustiveness
//! machinery's own representation floors
//! (`work/sectarms/a-sphere-against-a-spline-wall-a-kilometre-across-settles-no-foot.md`),
//! each a loud, typed refusal, never a silent miscertification.
//!
//! **Why cylinder×sphere first**: both operands' composites convert
//! to metres by a lever with no root in it, so limb 2 certified with no
//! invented scale factor. The torus's and the cone's conversions are
//! per-part levers (C2 limb 2, `pcurve_cache::limb2_offset_sup`), and
//! the pairs on them retire each with its own pose's tangency decision.
//! The fixture property the spec asks for — a branch naive marching MISSES
//! — is delivered by an offset cylinder cutting a sphere in two loops of
//! very different size, of which the small one touches no domain
//! boundary.
//!
//! # Booleans are not here
//!
//! This PR proves carriers, certificates, and exhaustiveness on the
//! **intersection layer**, plus the `split_edge` meter that lets PR 5's
//! lanes consume a rung-3 carrier. Zipping curved booleans end to end,
//! and the tangency regime the σ₂ band refuses toward, are PR 9.

/// **The implicit partner kinds, in a refusal's words**: the one list
/// the 1×2 lane's refusals name, beside the one test of a kind,
/// [`residual::ImplicitForm::kind`].
macro_rules! implicit_partners {
    () => {
        "a plane, cylinder, cone, sphere or ring torus"
    };
}
pub(crate) use implicit_partners;

mod apart;
pub mod boundary;
pub mod certify;
pub(crate) mod compensated;
pub(crate) mod crossing;
pub mod enclose;
mod ends;
pub mod exhaust;
mod fit;
pub(crate) mod four;
mod handle;
mod implicit_chart;
pub mod jet;
pub(crate) mod known_line;
pub mod march;
pub(crate) mod node;
pub(crate) mod one_arc;
pub(crate) mod own_frames;
pub(crate) mod pair;
pub(crate) mod pose;
mod refine;
pub(crate) mod residual;
pub mod section;
pub mod system;

pub use boundary::BoundaryRead;
pub use certify::SectionLimbRead;
pub use crossing::PartnerZeroRead;
pub use march::MarchRead;
use std::rc::Rc;

use geom::{Curve3, FitError, NurbsCurve2, NurbsCurve3};
use geom::{NurbsSurface, Surface};
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Band, Indeterminate, MarginDiag, Point3, Real, SizedPass};

use crate::certify::CertCheck;
use crate::locus_certificate::{LocusCertificate, fitted_span, net_over};
use crate::recourse::{
    DoorCheck, End, ReadAt, Refused, RefusedArm, RefusedSide, SizedDecision, Unsized,
};
use geom_core::ladder::Aborts;

pub use boundary::{
    BoundaryChart, BoundaryPoint, ChartCorner, ChartEnd, ChartSide, SsiBoundaryContact,
};
pub use certify::{
    ChartLayout, CoverStop, CubeNode, NarrowRung, OneArcRefusal, SSI_CERT_SPANS, SSI_HULL_CUTS,
    SSI_HULL_WORK, SSI_TUBE_RADIUS, SsiCertificate, SsiLimb, SsiTube,
};
pub use crossing::CrossingRefusal;
pub use ends::NODE_GRADE_LEVELS;
pub use exhaust::{
    ExhaustLane, Exhaustiveness, ExhaustivenessRefusal, FloorFault, FloorKind, FloorRefusal,
    SSI_FLOOR, SSI_MAX_CELLS, SSI_SEED_FLOOR,
};
pub(crate) use four::{RowCrossing, RowUnreadable, row_crossing, row_piece};
pub use implicit_chart::{ImplicitSection, SectionAt, SectionReading};
pub(crate) use implicit_chart::{PassKey, RegionRow};
pub use march::{
    BranchEnd, BranchTip, NODE_CUBE_REACH, SSI_IDEALIZED_STEP, SSI_NEWTON_ITERS, SSI_NEWTON_TOL,
    SSI_STEP_DEVIATION, STEP_BOUND_MINORITY, SettleStop, StepBound, StepCap, StepFault,
    StepperMode, Unsettled,
};
pub use pair::{
    AdmittedPair, PairCorner, PairReading, PairRegion, PairRow, PairRowRefusal, PairStand, Section,
};
pub use refine::{RefineStop, RefusedRound, ResidualTrend, RoundMargin};
pub use section::{BandVerdict, BoundarySection, SectionRoot, boundary_section};

use enclose::{Box3, JetOrder, NurbsBoxes, UvWindow};
use exhaust::{RateClause, SweepFloor, UvRect};
use march::{MarchContext, MarchTol, SlabEnd, Trace, march_both, trace_points};
use system::ImplicitPairR3;

/// The plane × NURBS trace's fitted triple: the carrier, the plane's
/// pcurve (the carrier's affine image on the plane's chart) and the
/// wall's, on one shared parameter.
pub type TracedTriple = (NurbsCurve3<f64>, NurbsCurve2<f64>, NurbsCurve2<f64>);

/// The degree of a fitted rung-3 carrier (C1 rung 3 / C11). A spline of
/// degree `p` holds the branch within a share
/// of ε on about `ε^{−1/(p+1)}` spans, and every reader of the edge walks
/// them.
// work-bound: unspendable — no loop: a degree
pub const SSI_FIT_DEGREE: usize = 5;

/// The steps one branch may hold: the gaps between its samples,
/// whether the march stepped them or refinement split them, and every
/// step the march tried, the halved ones counted with the kept. Exceeding
/// it is a typed refusal ([`SsiError::StepBudget`] in the march,
/// [`RefineStop::StepBudget`] in refinement), never a truncated branch.
///
/// It is part of the construction, and no factor may reach it
/// (`docs/DESIGN.md` `[failure]`):
/// - a seed of a closed loop, or of an arc between nodes, whose march or
///   refinement spends it gives way to a later seed on the same arc
///   (`handle::Banked::closed_loops`), whose carrier is the one stored. So a
///   larger count can store another carrier; and it can refuse where a
///   smaller one answered, since a loop that closes is certified, and a
///   refused certificate ends the section;
/// - [`trace_plane_nurbs_uncertified`] returns the last triple that the
///   certificate refused.
///
/// Everywhere else spending it refuses.
///
/// A named resource wall like the cell budget ([`SSI_MAX_CELLS`]), not a
/// derivation: 20 000 is agent-written (PR 7); deriving it needs a stated
/// envelope of largest model, curvature and finest ε. A fitted carrier's
/// samples go as `L·κ^{3/4}·ε^{−1/4}`, so the wall is where that
/// envelope ends.
// work-bound: construction — a later seed on the same arc gives the carrier, or the last refused triple is returned; everywhere else it refuses
pub const SSI_MAX_STEPS: usize = 20_000;

/// An operand of a rung-3 intersection, tagged by which certificate
/// machinery its limbs use.
///
/// Generic since M6-2: the *tracing* of a branch is `f64` by design
/// (untrusted candidate generation — `jet`/`march`/`system` stay
/// `f64`-only), but *certifying* one is the consumer's own scalar, and
/// a body at rest holds `Surface<T>`.
pub enum SsiOperand<'a, T: geom_core::CertifiedBounds> {
    /// An analytic surface: implicit residuals and `compose` hulls.
    Analytic(&'a Surface<T>),
    /// A NURBS surface: certified foot points and chart hulls, carried
    /// with the chart speeds its tube pad crosses into chart units by.
    Nurbs(ChartedNurbs<'a, T>),
}

impl<'a, T: geom_core::CertifiedBounds> SsiOperand<'a, T> {
    /// A NURBS operand, its chart speeds minted ([`ChartedNurbs::mint`]).
    ///
    /// # Errors
    ///
    /// [`SsiError::ChartSpeed`], naming the axis whose speed is zero or
    /// not finite.
    pub fn nurbs(surface: &'a NurbsSurface<T>) -> Result<Self, SsiError> {
        ChartedNurbs::mint(surface).map(Self::Nurbs)
    }
}

/// Which length levers the transversality decision at a point
/// ([`SsiError::TransversalityBand`],
/// [`crate::PlaneNurbsRefusal::NotTransverse`]): the shorter of the
/// surfaces' curvature radius there and the feature extent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PointLever {
    /// The surfaces' curvature radius at the point: the reciprocal of
    /// the larger principal curvature of either operand.
    CurvatureRadius,
    /// The feature extent, where no curvature radius is shorter.
    Extent,
}

impl PointLever {
    /// The lever [`point_arm`] chose, from its `reach` `κ·E`: the
    /// curvature radius where it is the shorter, `κ·E > 1`.
    pub(crate) fn of(reach: f64) -> Self {
        if reach > 1.0 {
            Self::CurvatureRadius
        } else {
            Self::Extent
        }
    }
}

/// **The arm of a point transversality decision**, `min(1/κ, E)` with
/// `κ` the larger principal curvature of either surface at the point
/// and `E` the feature extent, spelled `E / max(1, κ·E)` so a flat pair
/// (`κ = 0`) reads `E` and poison stays poison. Returns the arm and its
/// reach `κ·E`, which names the lever ([`PointLever::of`]). Every SSI
/// point decision reads its arm here: the march's states, the Hermite's
/// ends, refinement's chord midpoint ([`march::decide_transversality`])
/// and an edge's crossing angle on a spline wall
/// (`edge_nurbs::spline_crossing`), as does
/// [`crate::dihedral_side()`]'s spline face. A seam's spline face
/// ([`crate::classify_seam`]) brackets its arm instead, between a
/// certified lower bound read off curvature bounds near the point
/// ([`crate::NurbsLane::chart_arm`]) and the reach.
/// It is not [`crate::folded_lever_arm`], whose arms are each carrier
/// kind's own length scale and poison on a NURBS carrier; the two agree
/// where that scale is `1/κ`, on a plane, a sphere or a cylinder.
pub(crate) fn point_arm<T: Real>(
    kappa: T,
    extent: geom_core::Lever<T>,
) -> (geom_core::Lever<T>, T) {
    (extent.within_curvature(kappa), kappa * extent.length())
}

impl core::fmt::Display for PointLever {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::CurvatureRadius => "the surfaces' curvature radius",
            Self::Extent => "the feature extent",
        })
    }
}

/// What bounds a branch, and so which lever lengthens one too short at
/// the tolerance ([`SsiError::ShortBranchUncertified`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BranchBound {
    /// A NURBS wall's knot rectangle: the chart lanes, an implicit
    /// partner traced on the wall's chart (1×2) and the NURBS × NURBS
    /// pair (ℝ⁴).
    Wall,
    /// The caller's ℝ³ slab: the implicit pair lane.
    Slab,
}

impl BranchBound {
    /// The bound of the lane whose state has `N` coordinates: the
    /// implicit pair traces in ℝ³, within the caller's slab; every other
    /// lane on a wall's chart, the 1×2 trace's `(u, v)` and the pair's
    /// ℝ⁴, within the wall's rectangle.
    #[must_use]
    pub(crate) const fn of_lane<const N: usize>() -> Self {
        if N == 3 { Self::Slab } else { Self::Wall }
    }
}

/// **Why the NURBS × NURBS boundary pass refused**
/// ([`SsiError::PairBoundaryUnresolved`]). Only [`Self::Unresolved`] is a
/// reading of the section (a tangency to a side, by its name
/// [`PairTangency::Boundary`]); the others are the pass's incapacity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairBoundaryCause {
    /// A face piece no cut resolved: the section touches or runs along a
    /// side, or passes through a corner, of either rectangle, and nothing
    /// handed in covers it.
    Unresolved,
    /// The walk passed its piece budget.
    Budget,
    /// Over some piece of a handed-in row the walls read neither crossing
    /// nor apart at any width.
    CoverUnread,
    /// Over a handed-in corner's cell the walls read neither crossing in a
    /// one-signed direction nor apart at any width.
    CornerUnsigned,
}

/// A typed rung-3 refusal — D4 ¶3: actionable, closed, never silence.
///
/// No `PartialEq`: [`ExhaustLane`] carries a [`SupSpeed`](geom_core::SupSpeed),
/// which has none by the `Real` surface's rule that a tagged rate is
/// never compared without `get()`. Deriving one here would have to
/// compare rates.
#[derive(Clone, Debug)]
pub enum SsiError {
    /// The transversality margin `sin θ · arm` landed in the sliver
    /// band along the candidate locus. This is the C7 regime
    /// (`TangentIntersection`, M5 PR 9): tangential contact is a
    /// construction, not something to march through, and in-band
    /// contact is a genuine sliver of the operand pair (F6). We never
    /// desingularize — Hoffmann §6.5 is deliberately not adopted.
    ///
    /// The refused arm of the march's transversality decision
    /// (`MarchRead::Transversality`), which passes on a positive sign; it ends
    /// by [`CertCheck::Transversality`], as the edge certifier's
    /// transversality does ([`SsiError::ending`]).
    TransversalityBand {
        /// The sine of the angle between the operand normals.
        sin_theta: f64,
        /// The lever arm folded against it, in meters.
        arm: f64,
        /// Which length the arm is.
        lever: PointLever,
        /// Hoffmann's own σ₂ signal at the same state (diagnostic).
        sigma_min: f64,
        /// The verdict on `sin θ · arm`, with the margin it classified.
        verdict: Refused,
    },
    /// An analytic pair is tangent somewhere to tolerance, decided by
    /// the pair's pose before any rung runs (C5's within-pair degeneracy
    /// rule; [`TangentPair`] names each pair's decisions): the C7 regime,
    /// like [`SsiError::TransversalityBand`], reached by a different
    /// decision whose margin is the gap from, or reach past, the nearer
    /// tangent pose.
    PairTangent {
        /// The pair.
        pair: TangentPair,
        /// The verdict on the gap, with the margin it classified.
        verdict: Refused,
    },
    /// Two tori decided one surface (`TorusCoincidenceRead::Coincident` decided `Zero`): a
    /// coincidence (D10), which no march traces, refused at the door.
    CoincidentTori,
    /// A cone operand's half-angle is decided at an end of its
    /// convention `0 < α < π/2`: refused by the pair's pose before any
    /// rung, as the section value refuses it
    /// ([`crate::ConeTorusPose`]).
    DegenerateCone {
        /// Which end, in words.
        what: &'static str,
    },
    /// An operand's stored datum is not a finite number, so the operand
    /// describes no surface. Refused at the door, as that operand's own
    /// fault, before any sweep or march reads it.
    OperandNotFinite {
        /// Which operand, in the door's own words.
        operand: &'static str,
        /// The first datum that is not finite.
        datum: OperandDatum,
    },
    /// The subdivision reached its named floor with a cell it could
    /// neither exclude nor account for. **This is the never-silence
    /// obligation firing**: there may be a branch in that cell and we
    /// decline to pretend otherwise.
    ExhaustivenessInconclusive(ExhaustivenessRefusal),
    /// The subdivision's floor is one its domain cannot resolve: not a
    /// positive finite width, or narrower than the finest cell bisection
    /// can cut there. Refused where the floor is minted, before any
    /// sweep runs, so the cell budget never answers for a floor no cell
    /// can reach.
    FloorUnresolvable(FloorRefusal),
    /// The cell enumeration exceeded its budget — a refusal, never a
    /// silently truncated search.
    CellBudget {
        /// The budget.
        budget: usize,
    },
    /// A branch exceeded the step budget.
    StepBudget {
        /// Which stepper.
        mode: &'static str,
        /// The budget.
        budget: usize,
        /// Which rung held most of the branch's steps short.
        bound: StepBound,
    },
    /// The step size collapsed into the tolerance band: the stepper
    /// cannot make progress at this ε.
    StepCollapsed {
        /// Which stepper.
        mode: &'static str,
        /// The collapsed step, in meters.
        step_meters: f64,
        /// The march speed it was minted at: metres per unit of the
        /// march parameter.
        speed: f64,
    },
    /// The stepper's step, minted from the march speed at a state, is
    /// not one the trace can take: the speed converts no step into
    /// metres, or the step is not finite, or it does not move the
    /// state. Refused where the step is minted, naming the speed.
    StepUnusable {
        /// Which stepper.
        mode: &'static str,
        /// The march speed at the state: metres per unit of the march
        /// parameter.
        speed: f64,
        /// What is wrong with the step.
        fault: StepFault,
    },
    /// Newton refinement would not settle a seed onto the surface pair:
    /// a seed outside every basin, or poisoned arithmetic. The seed is
    /// then no branch, which the accounting pass decides was or was not
    /// a miss.
    SeedRefinementFailed {
        /// Which stepper.
        mode: &'static str,
        /// The residual the seed's settle stopped at, on the band.
        unsettled: Unsettled,
    },
    /// Newton refinement settled a seed onto the surface pair outside
    /// the march domain: on the ℝ³ lane decided outside the slab, or in
    /// the band's zero but outside its box; on the plane × NURBS lane
    /// outside the wall's knot rectangle. The seed is then no branch,
    /// which the accounting pass decides was or was not a miss.
    SeedOffDomain {
        /// Which stepper.
        mode: &'static str,
        /// The settled state's signed distance to the domain, in metres
        /// (negative: outside).
        margin: f64,
    },
    /// Newton refinement settled a seed of the ℝ³ march inside the cube
    /// about a node of the section that its guard holds
    /// ([`march::NodeCube::guard`], C2's node end): at a crossing
    /// tangency, the widest cube the certificate may claim for the node,
    /// in which a witness would lie on every arc ending at the node; at
    /// the cone's apex on its partner, the march's own cube. The march
    /// ends on entering its own cube and never steps in it. The
    /// component the seed witnesses lies, or is witnessed, within the
    /// cube's reach of the node at this band, and is not marched: a
    /// refusal, where marching on past the seed would leave the count's
    /// component without its branch, or match it to several.
    SeedInNode {
        /// Which stepper.
        mode: &'static str,
        /// The node, by the index its ends name.
        node: usize,
        /// How far inside the cube the settled state stands, along the
        /// axis that comes nearest its face, in metres.
        depth: f64,
    },
    /// The Krawczyk operator proved no crossing tangency of the
    /// pair alone, a node of the section the sweep listed, in any cube
    /// about the point the section lists it at, from the march's cube
    /// down to the band's seed reach ([`crossing::tangency_in`]), and read
    /// none a touch: the march has no point of the geometry's own to end
    /// the node's arcs at (C2's node end), and marches none.
    NodeUnisolated {
        /// The node, by the index its ends name.
        node: usize,
        /// The widest cube read about the listed point, in metres
        /// across half; each narrower one read is half the last.
        half: f64,
        /// What the narrowest cube read, at the band's seed reach.
        reading: CrossingRefusal,
    },
    /// The Krawczyk operator proved the one tangency of the pair in
    /// a cube about a point the section lists a crossing tangency at a
    /// touch ([`crossing::tangency_in`]): the section's sweep decided the
    /// surfaces' form there indefinite, the operator definite, and the two
    /// readings of one point disagree.
    NodeTouches {
        /// The node, by the index its ends name.
        node: usize,
        /// The cube read a touch, in metres across half.
        half: f64,
    },
    /// A step from a state already on the locus would not settle back
    /// onto the surface pair, so the march lost the branch it was
    /// tracing.
    StepRefinementFailed {
        /// Which stepper.
        mode: &'static str,
        /// The step that was taken, in metres.
        step_meters: f64,
        /// The residual the step's settle stopped at, on the band.
        unsettled: Unsettled,
    },
    /// The trace arrived back at its seed running the **wrong way** —
    /// perpendicular to, or reversed from, the direction it left in.
    /// That is a cusp or a self-crossing of the candidate locus, which
    /// is a degenerate operand pair, not a loop to close.
    SelfCrossingLocus {
        /// The cosine of the angle between the returning and seed
        /// tangents (≈ +1 for a genuine closure).
        cos_phi: f64,
        /// The branch's arc length in meters, the lever arm it was
        /// measured over.
        arc_length: f64,
    },
    /// A C2 limb refused. The limb is named so a consumer — and the
    /// acceptance suite's corrupted-cache rows — can tell them apart.
    CertificateLimb {
        /// Which limb.
        limb: SsiLimb,
        /// What the classifier saw of the miss, for error reporting only
        /// ([`MarginDiag`]): the import door's words on a definite miss
        /// ([`crate::recourse::Unsized::residual_in_file`]).
        margin: MarginDiag,
    },
    /// Limb 3 never ran: the tube ladder is EMPTY. Every rung radius
    /// `SSI_TUBE_RADIUS_MAX·extent / 2^k` sits below the ladder floor
    /// `SSI_TUBE_RADIUS·ε`, which happens when the feature extent is
    /// small against the run's tolerance — a structural fact about the
    /// pairing of geometry and ε, decided before any box is probed.
    ///
    /// It is NOT a limb exceedance, and it does not carry a margin:
    /// nothing was measured.
    ///
    /// The marched doors reach it where the feature extent is below 64ε
    /// and a branch's steps still clear the band, since the extent sizes
    /// no realized step, on a branch only a few extents long, since the
    /// seeding floor is an extent's sixty-fourth (`m5_pr7_ssi.rs`'s
    /// `a_marched_door_reaches_an_empty_tube_ladder`); so does
    /// [`certify_rung3`] with a declared carrier. The
    /// pcurve cache reports it in a sentence of its own, and the plane ×
    /// NURBS edge lane carries it through as its own arm
    /// (`edge_nurbs`'s `LadderEmpty`).
    TubeLadderEmpty {
        /// The extent the ladder was scaled from (meters): the caller's
        /// extent at [`certify_rung3`], the domain's
        /// feature extent at the marched doors.
        extent: f64,
        /// The floor every rung fell below (meters).
        floor: f64,
    },
    /// Limb 3 ran and never got an answer: the ladder had rungs, but
    /// no rung measured a margin. A rung is silent where its chain is
    /// empty or broken, or where a box's transversality enclosure is
    /// refused (an operand with no enclosure arm, or a poisoned box).
    /// It carries no margin, like [`SsiError::TubeLadderEmpty`]; the
    /// distinction between them is whether any radius was tried.
    TubeProbeSilent {
        /// How many rungs were offered and answered with nothing.
        rungs: u32,
        /// How many of them had a transversality enclosure refused; the
        /// rest built no chain.
        refused: u32,
    },
    /// Limb 3 could not read the tube beside a node of an ℝ³ branch at
    /// any grade of its carrier toward the node: graded at each of
    /// `levels` grades in turn (C2's node end), every one refused as a
    /// tube it could not read there, a sliver, a straddling or undecided
    /// transversality, or a ladder whose boxes' enclosures were refused.
    /// The last grade's refusal stands, named.
    NodeGradesExhausted {
        /// How many grades were read.
        levels: u32,
        /// Limb 3's refusal at the finest.
        refusal: Box<SsiError>,
    },
    /// Limb 3 decided the crossing angle zero over the narrowest rung's
    /// chain: its transversality enclosure lies wholly inside the zero
    /// band, both ends decided zero. The two branches pass within the
    /// band of each other, a sliver (F6) at this tolerance. An enclosure
    /// that does not clear the band but reaches past it proves nothing,
    /// and escalates instead ([`SsiError::CertificateEscalated`] on
    /// [`SsiLimb::Tube`], [`SsiError::tube_enclosure_undecided`]).
    TubeStraddles {
        /// The verdict on the chain's transversality: a dimensionless
        /// sine-like bound levered by the feature extent, so a length in
        /// metres — the enclosure's upper end.
        verdict: crate::recourse::Refused,
        /// Boxes in the chain.
        boxes: u32,
        /// On the ℝ³ arm, why the narrowest rung's cover stopped halving
        /// short of a graph ([`certify::CoverStop`]); `None` on the
        /// chart arms, whose chains are not halved.
        stop: Option<certify::CoverStop>,
    },
    /// Limb 3, at every door (either arm): at every rung whose boxes made
    /// the locus a graph, the chain was not proved to hold one arc
    /// spanning the carrier and nothing else, and the narrowest such rung
    /// is the narrowest probed. Its `cause` says what that rung found.
    TubeNotOneArc {
        /// How many rungs were read whole, as graphs over their chain, and
        /// not proved one arc: a measure of the work, not of the ladder. A
        /// rung is read no further than the first thing that refuses it, and
        /// one so passed by is not counted unless it is the one reported.
        rungs: u32,
        /// What the narrowest of them found.
        cause: OneArcRefusal,
    },
    /// A certified foot point would not converge, so limb 1 has no
    /// residual to check against a NURBS operand.
    FootPointInconclusive {
        /// The schedule parameter it failed at.
        t: f64,
        /// The last distance the projection saw, in meters.
        last_distance: f64,
    },
    /// The fitting stack refused the marched samples. The trace is the
    /// march's own, so the fit's prose, whose repairs are addressed to a
    /// caller supplying samples, is not rendered; the `FitError` rides
    /// in `Debug` for the report.
    Fit(FitError),
    /// An ℝ³ trace too short to fit, with no length for halving to give
    /// it the fit's samples. The march cannot tell apart the
    /// readings that reach it: the surfaces touch at a point of the
    /// caller's slab, the branch is shorter than the slab search
    /// resolves at the step, or it runs within the band of the slab. A
    /// limit of the march against the caller's box, not a branch it can
    /// fit. The plane × NURBS lane knows its branches' ends before it
    /// marches and never reaches it.
    TraceUnresolved {
        /// Samples the march produced.
        samples: usize,
        /// Its longest step, in metres.
        step: f64,
    },
    /// The plane grazes a boundary curve: the plane distance has a
    /// double root along it, the intersection tangent to the wall's
    /// edge while the surfaces still cross (`BoundaryRead::Crossing`,
    /// which passes on a positive slope).
    BoundaryGraze {
        /// The wall's side, where the curve is one
        /// ([`boundary_section`] names none).
        side: Option<ChartSide>,
        /// The parameter interval along the curve where it grazes.
        bracket: (f64, f64),
        /// The verdict on the slope, levered by the feature extent.
        verdict: BandVerdict,
    },
    /// A side of the wall lies within the band of the plane, and the
    /// wall's certified slope across it over the strip beside it does
    /// not clear the band (`BoundaryRead::Strip`). The surfaces may be
    /// tangent along the side, or the bound too loose to tell; either
    /// way it is refused toward the C7 regime, as
    /// [`SsiError::TransversalityBand`] is.
    BoundaryTangent {
        /// The side.
        side: ChartSide,
        /// The verdict on the slope across it, levered by the feature
        /// extent.
        verdict: BandVerdict,
    },
    /// A side of the wall is decided Zero against the partner (D4:
    /// within ε, whatever its sign), and the certified upper bound on how
    /// far the zero set beside it lies from it is in band
    /// (`BoundaryRead::SideCoincidence`): a zero within reach of the side
    /// that is neither certified within ε of it nor read past the band.
    /// The side and that zero are read as one in-band coincidence,
    /// refused as one.
    SideCoincidence {
        /// The side.
        side: ChartSide,
        /// The verdict on the upper bound of the zero set's distance from
        /// the side, in metres.
        verdict: BandVerdict,
    },
    /// A side's plane distance, within the band of the plane, was not
    /// resolved to one sign: its Bézier pieces whose hull straddles zero
    /// were halved past the halvings one side's sign may spend.
    SideSignBudget {
        /// The wall's side, where the curve is one
        /// ([`boundary_section`] names none).
        side: Option<ChartSide>,
        /// The halvings spent.
        halvings: usize,
    },
    /// A crossing the boundary pass isolated would not settle onto both
    /// surfaces within the tolerance.
    EndNotOnLocus {
        /// The side it lies on.
        side: ChartSide,
        /// The parameter interval it was isolated to.
        bracket: (f64, f64),
        /// The residual its settle stopped at, on the band.
        unsettled: Unsettled,
    },
    /// A march from a crossing left the wall where no crossing matches
    /// its exit, or a crossing has no partner. The march is a candidate
    /// generator, trusted for nothing, so this is its limit, not a
    /// contradiction between certified passes.
    CrossingUnmatched {
        /// The crossing the branch started from, or `None` for a branch
        /// traced through an interior seed.
        from: Option<BoundaryPoint>,
    },
    /// A branch too short at this tolerance: samples none of whose gaps
    /// halves to the fewest a fit is measured on, half of each falling in the
    /// band (`MarchRead::RefineHalving`), or, between known ends, a march
    /// refused for want of step and a Hermite refused on ends whose distance
    /// over five falls in the band (`MarchRead::ShortBranch`).
    ShortBranchUncertified {
        /// The branch's length in metres: along its samples, or between
        /// its ends.
        length: f64,
        /// The refusal of the Hermite cubic through the branch's two
        /// ends, on the lane that tries one.
        limb: Option<Box<SsiError>>,
        /// The verdict that fell in the band: on half the longest gap
        /// that could not be halved, or on the ends' distance over five.
        verdict: BandVerdict,
        /// What bounds the branch, whose lever the refusal names.
        bounded_by: BranchBound,
    },
    /// Between a plane × NURBS branch's known ends, the march could not
    /// step, its step falling in the band where the branch or the wall's
    /// chart along it bends at the tolerance's scale, and the Hermite
    /// candidate was refused. The branch may be long: its step is the
    /// short quantity.
    MarchStepInBand {
        /// The verdict on the step the march could not take, in metres
        /// (`MarchRead::StepProgress`).
        verdict: BandVerdict,
        /// The refusal of the Hermite cubic through the branch's two
        /// ends.
        limb: Box<SsiError>,
    },
    /// A plane × NURBS branch's samples, short of the fit's four,
    /// none of whose gaps halves, and not every one because half of it
    /// falls in the band: some gap's midpoint did not settle onto the
    /// locus where the surfaces cross clear of the band, or settled
    /// outside the wall. The march's limit.
    MarchShortOfFit {
        /// The samples the march gave.
        samples: usize,
        /// Gaps half of which falls in the band.
        in_band: usize,
        /// Gaps whose midpoint did not settle onto the locus.
        unsettled: usize,
        /// Gaps whose midpoint settled outside the wall, or onto an end.
        off_domain: usize,
        /// The reading the march stopped at: the first gap read
        /// undecided (half its chord in the band, or a midpoint whose
        /// settle stopped within K·ε), else the first gap read; `None`
        /// where every gap settled outside the wall. Boxed, so the ending
        /// stays small.
        reading: Option<Box<BandVerdict>>,
    },
    /// The certificate refused a fitted carrier where it could say
    /// where, and refinement by certification could not answer it: no
    /// refused gap could be halved, or the next round would overrun the
    /// branch's step budget. The certificate's refusal stands, with
    /// where refinement stopped, on how many samples and spans, and what each
    /// earlier round refused.
    RefinementExhausted {
        /// Where refinement stopped.
        stop: RefineStop,
        /// The branch's samples.
        samples: usize,
        /// The spans the refused carrier stood on: none where the branch
        /// was short of the samples a fit needs, and nothing was fitted.
        spans: usize,
        /// The certificate's refusal of it, the last round's.
        refusal: Box<SsiError>,
        /// The rounds before it, the marched carrier's first.
        earlier: Vec<RefusedRound>,
    },
    /// This configuration routes to a certificate mechanism this build
    /// does not have — a documented per-arm boundary (C12.1), never a
    /// fallback.
    UnsupportedCertificate {
        /// What is missing, in the caller's terms.
        what: &'static str,
    },
    /// **A Hermite candidate between two crossings that is no branch to
    /// bank** (`ssi::ends`): a cubic that is not finite, or one whose
    /// wall image does not run from its own crossing's chart point to
    /// the far crossing's. It is the trigger of a fallback and never a
    /// verdict: the caller marches from the crossing, and where the
    /// march refuses too the march's refusal stands alone, since a
    /// candidate that was no branch says nothing of the branch
    /// (`ends::neither`).
    HermiteCandidate {
        /// Which of the two it was.
        what: &'static str,
    },
    /// A spline wall's image of the carrier stopped before there was an
    /// image to certify: where on the carrier, why, and the length the
    /// reading turned on ([`crate::WallImageStop`]). (A traced carrier
    /// off its wall is located instead, at every parameter it stands off
    /// at: `certify::located_image_refusal`.)
    WallImage(crate::WallImageStop),
    /// The pair's pose, or its closed-form section, which seeds the march
    /// and counts its branches, ran out of a cap of the kernel's
    /// ([`crate::SectionError::Spent`]). It reads the pair's region and
    /// never the caller's domain, so no knob of the door moves it, as the
    /// seeding subdivision's ([`Self::CellBudget`]) does.
    SectionSpent(geom_core::work::RanOut),
    /// Limb 2 has no certified net of the carrier over a span of its
    /// interval ([`crate::CarrierEnclosureRefusal`]): the carrier's
    /// kind and the span, from the one door every composite reads a
    /// carrier through.
    CarrierEnclosure(crate::CarrierEnclosureRefusal),
    /// A wall's image of the traced carrier could not be put on the
    /// carrier's own interval ([`crate::CarrierDomainRefusal`]): the knot
    /// door refused it, and its interval and fault ride here. The carrier
    /// is the trace's own fit, so nothing the caller changes moves it.
    CarrierDomain(crate::CarrierDomainRefusal),
    /// A NURBS wall's boundary row would not re-wrap as a curve: a
    /// weight on it is not positive and finite. Unreachable for a wall
    /// that validated, and surfaced with the spline layer's own
    /// refusal rather than swallowed (D4 ¶2).
    ChartRow {
        /// The spline layer's typed refusal of the row read.
        source: geom_core::spline::Built<geom_core::spline::SplineError>,
    },
    /// The NURBS × NURBS boundary pass isolated no answer on a face of
    /// the two knot rectangles' product, or could not read a row or
    /// corner handed in as known ([`PairBoundaryCause`] says which).
    PairBoundaryUnresolved {
        /// The face pieces the walk may examine.
        pieces: usize,
        /// Why.
        cause: PairBoundaryCause,
    },
    /// A row of both charts handed to the NURBS × NURBS lane as known
    /// reads the two walls' tangent planes coinciding at a state of it:
    /// the section is tangent there, and the row's cover proves nothing.
    PairRowTangent,
    /// The branch [`Section::branch_at`] traced and certified from a
    /// seed does not hold the settled seed in its uniqueness tube, so
    /// the tube proves nothing about which branch the seed is on.
    SeedOutsideTube {
        /// The settled seed, `(u₁, v₁, u₂, v₂)`.
        state: [f64; 4],
    },
    /// [`SsiError::SeedOutsideTube`] on the 1×2 residual × chart lane
    /// ([`ImplicitSection::branch_at`]), whose state is the wall's chart
    /// point alone.
    SeedOutsideChartTube {
        /// The settled seed, the wall's `(u, v)`.
        state: [f64; 2],
    },
    /// A NURBS operand's chart cannot carry a length in metres into its
    /// parameters: a chart speed along one axis is zero or has no finite
    /// bound, or the chart is constant across the traced locus. Refused
    /// by the axis it lands on.
    ChartSpeed(ChartSpeedRefusal),
    /// Limb 3's chart tube cannot be probed at any rung: the window
    /// fact it names does not depend on the pad.
    TubeDegenerate(TubeDegeneracy),
    /// The caller routed the wrong kinds into an arm.
    WrongLane {
        /// What the arm expects.
        expected: &'static str,
    },
    /// A trace's own decision landed in the ambiguity band or poisoned
    /// (F6). It ends by the decision it names ([`TraceDecision::ending`]).
    Escalated {
        /// The decision.
        decision: TraceDecision,
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
    /// A certificate limb's trilean landed in the ambiguity band or
    /// poisoned (F6) — [`SsiError::CertificateLimb`]'s undecided
    /// sibling, ending by the same limb's decision
    /// ([`SsiLimb::check`]).
    CertificateEscalated {
        /// Which limb.
        limb: SsiLimb,
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
    /// A knob of the caller's [`SsiDomain`] is not usable: refused at
    /// the door, before anything reads it.
    DomainUnusable {
        /// Which knob.
        field: DomainField,
        /// Its value (for the centre, the first coordinate that is not
        /// finite).
        value: f64,
    },
    /// A decoupled marcher step tolerance was not a usable length.
    InvalidMarchTol {
        /// The offending value, in meters.
        value: f64,
    },
    /// A branch reached the certifying seam having been marched at a
    /// tolerance that is not the run band's. **This is S25's divergence
    /// caught at the one place both numbers are in scope**: the
    /// certified doors derive the generator's tolerance from the band
    /// and can only reach this by being edited, so it refuses rather
    /// than certifying a carrier generated at some other ε.
    MarchTolMismatch {
        /// The tolerance the carrier was marched at, in meters.
        marched: f64,
        /// The run band's coincidence threshold, in meters.
        band_zero: f64,
    },
}

impl From<FitError> for SsiError {
    fn from(e: FitError) -> Self {
        Self::Fit(e)
    }
}

impl core::fmt::Display for SsiError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TransversalityBand {
                sin_theta,
                arm,
                lever,
                sigma_min,
                ..
            } => write!(
                f,
                "ssi: the surfaces meet nearly tangentially at a state the trace reads, a \
                 marched state or a refined gap's chord midpoint (sin θ = {sin_theta:e}, \
                 arm = {arm:e} m, {lever}, σ₂ = {sigma_min:e}): the tangency regime \
                 (TangentIntersection), not a locus to march"
            ),
            Self::PairTangent { pair, verdict } => write!(
                f,
                "ssi: {} are tangent to each other within the tolerance (gap {:e} m from a \
                 tangent pose): the tangency regime (TangentIntersection), which the march \
                 does not pass",
                pair.surfaces(),
                verdict.margin()
            ),
            Self::CoincidentTori => write!(
                f,
                "ssi: the two tori are one surface, a coincidence, so the pair has no section to \
                 trace"
            ),
            Self::DegenerateCone { what } => {
                write!(f, "ssi: {what}, so the pair has no section to trace")
            }
            Self::OperandNotFinite { operand, datum } => write!(
                f,
                "ssi: the {operand}'s {datum} is not a finite number, so it describes no \
                 surface and nothing was traced"
            ),
            Self::ExhaustivenessInconclusive(r) => {
                let (cell_width, floor) = (r.cell_width, r.floor);
                match r.lane {
                    ExhaustLane::R3 => write!(
                        f,
                        "ssi: exhaustiveness inconclusive on the ℝ³ lane — a cell \
                         {cell_width:e} m wide at the refinement floor {floor:e} m is neither \
                         excluded nor accounted for, so the search refuses"
                    ),
                    ExhaustLane::Chart { speed } => {
                        write!(
                            f,
                            "ssi: exhaustiveness inconclusive on the chart lane — a cell "
                        )?;
                        exhaust::write_chart_length(f, cell_width, speed, RateClause::Omit)?;
                        write!(f, " wide at the refinement floor ")?;
                        exhaust::write_chart_length(f, floor, speed, RateClause::Name)?;
                        write!(
                            f,
                            " is neither excluded nor accounted for, so the search refuses"
                        )
                    }
                }
            }
            Self::FloorUnresolvable(r) => write!(f, "ssi: {r}"),
            Self::CellBudget { budget } => write!(
                f,
                "ssi: the exhaustiveness subdivision exceeded its {budget}-cell budget \
                 — refused rather than truncated"
            ),
            Self::StepBudget {
                mode,
                budget,
                bound,
            } => {
                let held = match bound {
                    StepBound::Curvature => "the curvature against the tolerance".to_owned(),
                    StepBound::Cap(cap) => step_cap_words(*cap).to_owned(),
                    StepBound::Both(cap) => format!(
                        "the curvature against the tolerance and by {}",
                        step_cap_words(*cap)
                    ),
                };
                write!(
                    f,
                    "ssi: the {mode} stepper exceeded its {budget}-step budget on one branch, \
                     its steps held short by {held}"
                )
            }
            Self::StepCollapsed {
                mode,
                step_meters,
                speed,
            } => write!(
                f,
                "ssi: the {mode} stepper's step collapsed to {step_meters:e} m at a march \
                 speed of {speed:e} m per unit of the march parameter, inside the tolerance \
                 band — no progress is possible at this ε"
            ),
            Self::StepUnusable { mode, speed, fault } => {
                let what = match fault {
                    StepFault::SpeedUnusable => "converts no step into metres",
                    StepFault::NotFinite => {
                        "gives a step that is not a finite number in the state's coordinates"
                    }
                    StepFault::DoesNotMove => {
                        "gives a step below the resolution of the state's coordinates, which \
                         does not move the trace"
                    }
                };
                write!(
                    f,
                    "ssi: the {mode} stepper's march speed of {speed:e} m per unit of the \
                     march parameter {what}, so the trace cannot be advanced"
                )
            }
            Self::SeedRefinementFailed { mode, unsettled } => write!(
                f,
                "ssi: Newton refinement would not settle a {mode} seed onto the \
                 surface pair: {unsettled}"
            ),
            Self::SeedOffDomain { mode, margin } => write!(
                f,
                "ssi: Newton refinement settled a {mode} seed onto the surface pair \
                 {:e} m outside the march domain",
                -margin
            ),
            Self::SeedInNode { mode, node, depth } => write!(
                f,
                "ssi: Newton refinement settled a {mode} seed onto the surface pair {depth:e} m \
                 inside the widest cube the certificate may claim about node {node} of the \
                 section, so the component it witnesses is not marched"
            ),
            Self::NodeUnisolated {
                node,
                half,
                reading,
            } => write!(
                f,
                "ssi: no cube up to {half:e} m across half about node {node} of the section, a \
                 crossing tangency, holds the pair's one tangency proved, a node, so the march \
                 has no point to end its arcs at; at the narrowest, {}",
                reading.words()
            ),
            Self::NodeTouches { node, half } => write!(
                f,
                "ssi: the cube {half:e} m across half about node {node} of the section, which \
                 the section lists as a crossing tangency, holds the pair's one tangency proved, \
                 a touch"
            ),
            Self::StepRefinementFailed {
                mode,
                step_meters,
                unsettled,
            } => write!(
                f,
                "ssi: a {mode} step of {step_meters:e} m from a state on the locus would \
                 not settle back onto the surface pair, so the march lost the branch it \
                 was tracing: {unsettled}"
            ),
            Self::SelfCrossingLocus {
                cos_phi,
                arc_length,
            } => write!(
                f,
                "ssi: the trace returned to its start running the wrong way \
                 (cos φ = {cos_phi:e} over {arc_length:e} m of arc) — the candidate \
                 locus cusps or crosses itself, which is a degenerate operand pair"
            ),
            Self::CertificateLimb { limb, margin } => match limb {
                // The chart arm's label says it reads through the pcurve.
                SsiLimb::HullSup | SsiLimb::HullSupChart => write!(
                    f,
                    "ssi: {} bounds the fitted carrier's distance from the locus it claims by \
                     {margin:e} m, past the tolerance",
                    limb.name()
                ),
                SsiLimb::HullValueChart => write!(
                    f,
                    "ssi: the fitted carrier failed {} at {margin:e} m — the carrier against \
                     the surface point its pcurve names, which bounds the carrier's miss and is \
                     not the miss",
                    limb.name()
                ),
                SsiLimb::ImageMiss => write!(
                    f,
                    "ssi: the fitted carrier failed {} at {margin:e} m where the carrier is on \
                     the surface — its pcurve misses the carrier's foot path there",
                    limb.name()
                ),
                SsiLimb::OnLocus | SsiLimb::HullValue => write!(
                    f,
                    "ssi: the fitted carrier failed {} at {margin:e} m — the cache is not \
                     within tolerance of the locus it claims",
                    limb.name()
                ),
                // No producer writes a `CertificateLimb` of limb 3: the
                // tube refuses as `TubeStraddles` or `TubeNotOneArc`, or
                // escalates.
                SsiLimb::Tube => write!(
                    f,
                    "ssi: the fitted carrier failed {} at {margin:e} m — the certificate cannot \
                     show the cache is its surfaces' one crossing",
                    limb.name()
                ),
            },
            Self::TubeLadderEmpty { extent, floor } => write!(
                f,
                "ssi: the uniqueness tube's radius ladder is empty — every rung scaled \
                 from the {extent:e} m extent falls below the {floor:e} m ladder \
                 floor the tolerance sets, so limb 3 never ran and nothing was measured"
            ),
            Self::TubeProbeSilent { rungs, refused } => write!(
                f,
                "ssi: none of the uniqueness tube's {rungs} ladder rungs measured a \
                 margin ({refused} had a transversality enclosure refused, the rest built \
                 no chain), so limb 3 has nothing to decide — a structural refusal, with \
                 no margin behind it"
            ),
            Self::NodeGradesExhausted { levels, refusal } => {
                let refusal = refusal.to_string();
                let refusal = refusal.strip_prefix("ssi: ").unwrap_or(&refusal);
                write!(
                    f,
                    "ssi: limb 3 could not read the tube beside a node at any of {levels} grades \
                     of the carrier toward it; at the finest, {refusal}"
                )
            }
            Self::TubeStraddles {
                verdict,
                boxes,
                stop,
            } => write!(
                f,
                "ssi: over its {boxes}-box chain {} lies inside the zero band (bound {:e} m), \
                 so a second branch may lie inside the tube{}",
                crate::certify::TUBE_CROSSING_BOUND,
                verdict.margin(),
                certify::HalvedUntil(*stop)
            ),
            Self::TubeNotOneArc { cause, .. } => write!(
                f,
                "ssi: the uniqueness tube was a graph but at no rung proved one arc; at the \
                 narrowest, {cause}"
            ),
            Self::FootPointInconclusive { t, last_distance } => write!(
                f,
                "ssi: the certified foot point at t = {t} would not converge (last \
                 distance {last_distance:e} m), so the on-locus residual against the \
                 NURBS operand cannot be stated"
            ),
            Self::Fit(FitError::TooFewPoints { have, need }) => write!(
                f,
                "ssi: a traced branch gave the fitting stack {have} sample{}, and it needs at \
                 least {need}",
                if *have == 1 { "" } else { "s" }
            ),
            Self::TraceUnresolved { samples, step } => write!(
                f,
                "ssi: a traced branch has {samples} sample{} at the march's {step:e} m step, too \
                 few to fit — the surfaces touch at a point of the domain's slab, or the branch is \
                 shorter than that step resolves or runs within the tolerance of the slab",
                if *samples == 1 { "" } else { "s" }
            ),
            Self::BoundaryGraze {
                side,
                bracket,
                verdict,
            } => {
                let at = side.map_or_else(|| "a boundary curve".to_owned(), |s| s.to_string());
                write!(
                    f,
                    "ssi: the plane grazes {at} between parameters {:e} and {:e}: the \
                     intersection meets it tangentially (slope margin {} m)",
                    bracket.0,
                    bracket.1,
                    verdict.margin_text()
                )
            }
            Self::BoundaryTangent { side, verdict } => write!(
                f,
                "ssi: {side} lies within the tolerance of the plane, and the wall's certified \
                 slope across it does not clear the tolerance band (slope margin {} m): the \
                 surfaces may be tangent along that edge, and no region is reported there",
                verdict.margin_text()
            ),
            Self::SideCoincidence { side, verdict } => write!(
                f,
                "ssi: {side} lies within the tolerance of the partner, and the section beside \
                 it is bounded within the tolerance band of it but not within the tolerance \
                 (distance bound margin {} m): the side and that section are one coincidence \
                 the tolerance cannot read apart",
                verdict.margin_text()
            ),
            Self::SideSignBudget { side, halvings } => {
                match side {
                    Some(side) => write!(f, "ssi: along {side}")?,
                    None => write!(f, "ssi: along the boundary curve")?,
                }
                write!(
                    f,
                    ", the plane distance's Bézier pieces were halved {halvings} times, the \
                     budget for one side, and its sign is unresolved"
                )
            }
            Self::EndNotOnLocus {
                side,
                bracket,
                unsettled,
            } => write!(
                f,
                "ssi: the crossing on {side} isolated between parameters {:e} and {:e} would \
                 not settle onto both surfaces: {unsettled}",
                bracket.0, bracket.1
            ),
            Self::CrossingUnmatched { from } => {
                match from {
                    Some(p) => write!(f, "ssi: the branch from {} at parameter {:e}", p.side, p.t)?,
                    None => write!(f, "ssi: the branch through the seed")?,
                }
                write!(
                    f,
                    " found no crossing of the wall's boundary to end at: the march lost the branch"
                )
            }
            Self::ShortBranchUncertified { length, limb, .. } => {
                let refused = match limb.as_deref() {
                    None => {
                        return write!(
                            f,
                            "ssi: a branch {length:e} m long is too short at this tolerance to \
                             halve its gaps to the fit's samples"
                        );
                    }
                    Some(
                        Self::CertificateLimb { limb, .. }
                        | Self::CertificateEscalated { limb, .. },
                    ) => limb.name(),
                    Some(_) => "the Hermite candidate",
                };
                write!(
                    f,
                    "ssi: a branch {length:e} m long is too short at this tolerance for the march \
                     to give the fit its samples, and {refused} refused the cubic through \
                     its two ends"
                )
            }
            Self::MarchShortOfFit {
                samples,
                in_band,
                unsettled,
                off_domain,
                ..
            } => write!(
                f,
                "ssi: the march gave the branch {samples} samples, short of the fit's four, \
                 and no gap between them halves ({in_band} in the band, {unsettled} \
                 not settling where the surfaces cross clearly, {off_domain} settling outside \
                 the wall)"
            ),
            Self::MarchStepInBand { verdict, limb } => {
                let refused = match &**limb {
                    Self::CertificateLimb { limb, .. }
                    | Self::CertificateEscalated { limb, .. } => limb.name(),
                    _ => "the Hermite candidate",
                };
                write!(
                    f,
                    "ssi: the march between the branch's crossings could not take its {:e} m \
                     step, in the tolerance band where the branch bends, and {refused} refused \
                     the cubic through its two ends",
                    match verdict {
                        BandVerdict::Refused(r) => r.margin(),
                        BandVerdict::Undecided(cause) => cause.margin,
                    }
                )
            }
            Self::Fit(_) => write!(
                f,
                "ssi: the fitting stack could not interpolate a traced branch, which a branch the \
                 march settled always allows"
            ),
            Self::RefinementExhausted {
                stop,
                samples,
                spans,
                refusal,
                earlier,
            } => {
                let refusal = refusal.to_string();
                let refusal = refusal.strip_prefix("ssi: ").unwrap_or(&refusal);
                match (stop, earlier.len()) {
                    (
                        RefineStop::NothingToHalve {
                            in_band,
                            unsettled,
                            off_domain,
                        },
                        0,
                    ) => write!(
                        f,
                        "ssi: no selected gap of the branch's {samples} samples halves \
                         ({in_band} in the band, {unsettled} not settling where the \
                         surfaces cross clearly, {off_domain} settling outside the domain): \
                         {refusal}"
                    ),
                    (
                        RefineStop::NothingToHalve {
                            in_band,
                            unsettled,
                            off_domain,
                        },
                        rounds,
                    ) => write!(
                        f,
                        "ssi: refined over {rounds} round{} to {spans} spans, then no \
                         refused gap halved further ({in_band} in the band, \
                         {unsettled} not settling where the surfaces cross clearly, \
                         {off_domain} settling outside the domain): {refusal}",
                        if rounds == 1 { "" } else { "s" }
                    ),
                    (RefineStop::StepBudget { budget, .. }, 0) => write!(
                        f,
                        "ssi: refining the branch's {samples} samples would overrun its \
                         {budget}-step budget: {refusal}"
                    ),
                    (RefineStop::StepBudget { budget, .. }, rounds) => write!(
                        f,
                        "ssi: refined over {rounds} round{} to {spans} spans, then the \
                         {budget}-step budget stopped it: {refusal}",
                        if rounds == 1 { "" } else { "s" }
                    ),
                }
            }
            Self::UnsupportedCertificate { what } => {
                write!(f, "ssi: {what}")
            }
            Self::HermiteCandidate { what } => write!(
                f,
                "ssi: the Hermite candidate between two crossings is no branch ({what})"
            ),
            Self::WallImage(stop) => write!(f, "ssi: {stop}"),
            Self::SectionSpent(out) => write!(
                f,
                "ssi: the pair's section was not read whole: {out} with the reading unfinished"
            ),
            Self::CarrierEnclosure(r) => write!(f, "ssi: {r}"),
            Self::CarrierDomain(r) => write!(f, "ssi: {r}"),
            Self::ChartRow { source } => write!(
                f,
                "ssi: a NURBS wall's boundary row is not valid spline structure: {source}"
            ),
            Self::PairBoundaryUnresolved { pieces, cause } => match cause {
                PairBoundaryCause::Unresolved => write!(
                    f,
                    "ssi: the two charts' boundary pass isolated no answer on a side of either \
                     knot rectangle: the section touches or runs along a side, or passes through \
                     a corner"
                ),
                PairBoundaryCause::Budget => write!(
                    f,
                    "ssi: the two charts' boundary pass ran past its {pieces} face pieces"
                ),
                PairBoundaryCause::CoverUnread => write!(
                    f,
                    "ssi: over some piece of a row the two charts share, the walls read neither \
                     crossing nor apart at any width"
                ),
                PairBoundaryCause::CornerUnsigned => write!(
                    f,
                    "ssi: at a corner the two charts share, the walls read neither crossing one \
                     way nor apart over the corner's cell at any width"
                ),
            },
            Self::PairRowTangent => write!(
                f,
                "ssi: the two walls are tangent at a point of the row they share: their crossing \
                 reading changes sign along it"
            ),
            Self::SeedOutsideTube { state } => write!(
                f,
                "ssi: the branch certified from the seed settled at {} does not hold it \
                 in its uniqueness tube",
                geom_core::prose::List(&state.map(geom_core::Readable))
            ),
            Self::SeedOutsideChartTube { state } => write!(
                f,
                "ssi: the branch certified from the seed settled at {} on the wall does \
                 not hold it in its uniqueness tube",
                geom_core::prose::List(&state.map(geom_core::Readable))
            ),
            Self::ChartSpeed(r) => write!(f, "ssi: {}", r.what()),
            Self::TubeDegenerate(d) => write!(f, "ssi: {}", d.what()),
            Self::WrongLane { expected } => write!(
                f,
                "ssi: wrong dispatch lane — this arm traces {expected} (caller bug)"
            ),
            Self::Escalated { decision, cause } => write!(
                f,
                concat!("ssi: {}", geom_core::undecided!(), ": {}"),
                SsiDecision::Trace(*decision),
                cause.payload()
            ),
            Self::CertificateEscalated { limb, cause } => write!(
                f,
                concat!("ssi: {}", geom_core::undecided!(), ": {}"),
                SsiDecision::Limb(*limb),
                cause.payload()
            ),
            Self::DomainUnusable { field, value } => {
                let (name, must) = field.words();
                write!(
                    f,
                    "ssi: the domain's {name} reads {value:e}, which is not {must}, so the \
                     domain names no region to search"
                )
            }
            Self::InvalidMarchTol { value } => write!(
                f,
                "ssi: the marcher's step tolerance {value:e} m is not a usable length \
                 (finite and > 0)"
            ),
            Self::MarchTolMismatch { marched, band_zero } => write!(
                f,
                "ssi: the carrier was marched at {marched:e} m but the run band's \
                 tolerance is {band_zero:e} m — a certified branch may not be \
                 generated at one tolerance and certified at another; build the \
                 marcher's tolerance with `MarchTol::of`"
            ),
        }
    }
}

impl std::error::Error for SsiError {}

impl SsiError {
    /// **Whether limb 3 escalated on a transversality enclosure it could
    /// not decide** ([`certify::tube_enclosure_undecided`]): the tube's
    /// failure to read the crossing, as against a decided sliver
    /// ([`SsiError::TubeStraddles`]) or an in-band clearance.
    #[must_use]
    pub fn tube_enclosure_undecided(&self) -> bool {
        matches!(
            self,
            Self::CertificateEscalated {
                limb: SsiLimb::Tube,
                cause,
            } if certify::tube_enclosure_undecided(cause)
        )
    }

    /// Whether an accounting refused with ground it could not clear or
    /// place in a branch's tube: its cells spent, or a cell at the floor.
    pub(crate) fn unaccounted(&self) -> bool {
        matches!(
            self,
            Self::CellBudget { .. } | Self::ExhaustivenessInconclusive(_)
        )
    }

    /// **The tangency this refusal reports**, by the decision that
    /// refused it: the march's transversality, a graze of a side, or a
    /// side held tangent, each toward the C7 regime. The predicate is the
    /// escalation's own where the reading was undecided, and the
    /// decision's row where it was refused. `None` for every other refusal.
    #[must_use]
    pub fn tangency(&self) -> Option<geom_core::Predicate> {
        let named = |verdict: &BandVerdict, row: geom_core::Predicate| match verdict {
            BandVerdict::Undecided(cause) => cause.predicate,
            BandVerdict::Refused(_) => row,
        };
        match self {
            Self::TransversalityBand { .. } => Some(MarchRead::Transversality.erased()),
            Self::BoundaryGraze { verdict, .. } => {
                Some(named(verdict, BoundaryRead::Crossing.erased()))
            }
            Self::BoundaryTangent { verdict, .. } => {
                Some(named(verdict, BoundaryRead::Strip.erased()))
            }
            Self::PairRowTangent => Some(PairTangency::Row.erased()),
            Self::PairBoundaryUnresolved {
                cause: PairBoundaryCause::Unresolved,
                ..
            } => Some(PairTangency::Boundary.erased()),
            _ => None,
        }
    }

    /// The march's refusal of a torus `pair`'s pose that was not
    /// decided: two tori decided one, a pose question in the band, or the
    /// gap's sweep out of the cells it may read.
    #[must_use]
    pub fn of_torus_pose(pair: TorusPair, refusal: crate::TorusPoseRefusal) -> Self {
        use crate::{TorusPoseRefusal, TorusQuestion};
        match refusal {
            TorusPoseRefusal::Coincident => Self::CoincidentTori,
            TorusPoseRefusal::Undecided {
                question: TorusQuestion::Symmetry,
                diag,
            } => match pair {
                TorusPair::SphereTorus => TraceDecision::SphereTorusCoaxial,
                TorusPair::CylinderTorus => TraceDecision::CylinderTorusAxis,
                TorusPair::TorusTorus => TraceDecision::TorusTorusAxis,
                TorusPair::PlaneTorus => TraceDecision::PlaneTorusAxis,
            }
            .escalated(diag),
            TorusPoseRefusal::Undecided {
                question: TorusQuestion::Gap,
                diag,
            } => pair.tangent().decision().escalated(diag),
            TorusPoseRefusal::PastRange { .. } => Self::UnsupportedCertificate {
                what: "the farthest distance from the sphere's centre to the torus's core circle \
                       is past what the representation carries",
            },
            TorusPoseRefusal::Spent(cap) => Self::SectionSpent(cap),
        }
    }

    /// The march's refusal of a cone × torus pose that was not decided
    /// ([`crate::ConeTorusRefusal`]): a cone at an end of its convention, a
    /// ruling in the torus's tangent plane at the apex, a pose question in
    /// the band, or the gap's sweep out of the cells it may read.
    #[must_use]
    pub fn of_cone_torus_pose(refusal: crate::ConeTorusRefusal) -> Self {
        use crate::{ConeTorusRefusal, KtQuestion};
        match refusal {
            ConeTorusRefusal::Aperture { what } => Self::DegenerateCone { what },
            ConeTorusRefusal::ApexRuling { .. } => Self::UnsupportedCertificate {
                what: crate::pair_section::cone_torus::APEX_RULING,
            },
            ConeTorusRefusal::Undecided { question, diag } => match question {
                KtQuestion::Aperture => TraceDecision::ConeAperture,
                KtQuestion::Axis => TraceDecision::ConeTorusAxis,
                KtQuestion::Apex => TraceDecision::ConeTorusApex,
                KtQuestion::Gap => TraceDecision::ConeTorusTangency,
            }
            .escalated(diag),
            ConeTorusRefusal::Spent(cap) => Self::SectionSpent(cap),
        }
    }

    /// The march's refusal of a cone pair's pose or section
    /// ([`crate::pair_section::ConeRuledPose`]) that was not built: a question in the
    /// band, a cone at an end of its convention, a pose pinched at the apex
    /// or along a generator, a sweep out of the cells it may read, or
    /// readings of the sweep that disagree.
    #[must_use]
    pub fn of_cone_section(refusal: crate::SectionError) -> Self {
        use crate::SectionError as E;
        use crate::pair_section::ConeDecision;
        let tangency = [
            ConeDecision::SphereTangency.erased(),
            crate::pair_section::ruling::RulingRead::Tangency.erased(),
        ];
        match refusal {
            E::Escalated(diag) if tangency.contains(&diag.predicate) => {
                TraceDecision::ConeRuledTangency.escalated(diag.reading())
            }
            E::Escalated(diag) => TraceDecision::ConeRuledPose.escalated(diag.reading()),
            E::ConeAtTheBand { what } => Self::DegenerateCone { what },
            E::Pinched { .. } => Self::UnsupportedCertificate {
                what: "the cone pair's pose is pinched: a generator along the cylinder's axis, \
                       both apexes on the other cone, a degenerate form at the apex, or a \
                       sphere's tangency beside a crossing",
            },
            E::Unaccounted { .. } => Self::UnsupportedCertificate {
                what: "the cone pair's ruling sweep reads disagree, so its section is not \
                       accounted",
            },
            E::Spent(cap) => Self::SectionSpent(cap),
            E::Size { .. } => Self::UnsupportedCertificate {
                what: "the cone pair's section circle is past what the representation \
                       carries",
            },
            E::WrongLane { .. }
            | E::DegenerateOperand { .. }
            | E::ApexStandOff(_)
            | E::RoutesToGeneralRung { .. }
            | E::NoRegion { .. }
            | E::CoincidentSurfaces
            | E::Carrier(_)
            | E::Spiric(_)
            | E::Unordered { .. }
            | E::NoMarch { .. } => Self::WrongLane {
                expected: "a cone pair's pose and section, which return none of these",
            },
        }
    }

    /// The march's refusal of a cylinder × sphere pose that was not
    /// decided: a pose question in the band.
    #[must_use]
    pub fn of_pose(refusal: crate::PoseRefusal) -> Self {
        use crate::{CsDecision, PoseRefusal};
        match refusal {
            PoseRefusal::Undecided {
                decision: CsDecision::Coaxial,
                diag,
            } => TraceDecision::PairCoaxial.escalated(diag),
            PoseRefusal::Undecided {
                decision: CsDecision::WallReach | CsDecision::NearReach | CsDecision::FarReach,
                diag,
            } => TangentPair::CylinderSphere.decision().escalated(diag),
        }
    }

    /// The ending this refusal's decision gives it, read at `reading`
    /// (D4 ¶1 (i)). Every arm has one: the match is exhaustive, so a new
    /// arm names its decision here before it compiles.
    ///
    /// `Display` renders the payload alone, as [`crate::CertifyError`]'s
    /// does; the door that reports the refusal appends this, or renders
    /// both through [`SsiError::render`]. No SSI door takes a
    /// declaration, so no ending offers one.
    #[must_use]
    pub fn ending(&self, reading: impl Into<crate::recourse::ReadAt>) -> String {
        let reading = reading.into();
        self.end(reading).render(reading)
    }

    /// **The cap this refusal stands on to a reader of a section**, who
    /// names no domain: a wall image's work, the pair's section's, or the
    /// search's cells ([`Self::CellBudget`]) or face pieces
    /// ([`PairBoundaryCause::Budget`]), a lever only to the caller of the
    /// SSI door, whose words name one ([`Self::as_section`]).
    #[must_use]
    pub const fn ran_out(&self) -> Option<geom_core::work::RanOut> {
        match self {
            Self::WallImage(crate::WallImageStop::Spent(out)) | Self::SectionSpent(out) => {
                Some(*out)
            }
            Self::CellBudget { budget } => Some(
                geom_core::work::Allowed::fixed(geom_core::work::Cap::new(&SEARCH_CELLS, *budget))
                    .ran_out(*budget),
            ),
            Self::PairBoundaryUnresolved {
                pieces,
                cause: PairBoundaryCause::Budget,
            } => Some(
                geom_core::work::Allowed::fixed(geom_core::work::Cap::new(&FACE_PIECES, *pieces))
                    .ran_out(*pieces),
            ),
            _ => None,
        }
    }

    /// **This refusal in the words of a section's reader**: the search's
    /// cells or face pieces spent are the kernel's limit there, as
    /// [`Self::ran_out`] says, and no lever on a domain.
    pub(crate) fn as_section(&self) -> std::borrow::Cow<'_, Self> {
        match (self, self.ran_out()) {
            (Self::CellBudget { .. } | Self::PairBoundaryUnresolved { .. }, Some(out)) => {
                std::borrow::Cow::Owned(Self::SectionSpent(out))
            }
            _ => std::borrow::Cow::Borrowed(self),
        }
    }

    /// **[`Self::ending`]'s [`End`]**, which the standing of a door that
    /// carries this refusal reads too (`crate::recourse::Decision::standing`).
    /// A refusal of a caller's knobs at the SSI door itself (a march
    /// tolerance, an operand, a domain, a lane named wrong) is that
    /// caller's invalid input, row 1(a), and stands so beside its lever.
    #[must_use]
    pub fn end(&self, reading: crate::recourse::ReadAt) -> End<'_> {
        match self {
            Self::TransversalityBand { verdict, .. } => {
                CertCheck::Transversality.end(verdict.arm())
            }
            Self::PairTangent { pair, verdict } => End::Sized(*pair.sized(), verdict.arm()),
            Self::CoincidentTori => End::Sized(TORI_COINCIDENT, RefusedArm::SignCertain(None)),
            Self::DegenerateCone { .. } => End::Sized(CONE_APERTURE, RefusedArm::SignCertain(None)),
            Self::Escalated { decision, cause } => SsiDecision::Trace(*decision).end(cause),
            Self::CertificateEscalated { limb, cause } => SsiDecision::Limb(*limb).end(cause),
            Self::CertificateLimb { limb, .. } => limb.check().end(RefusedArm::SignCertain(None)),
            // A carrier off its wall ends as limb 1's refusal of it does;
            // an ambiguous branch in the tolerance's own lever.
            Self::WallImage(crate::WallImageStop::OffWall { .. }) => {
                SsiLimb::OnLocus.check().end(RefusedArm::SignCertain(None))
            }
            Self::WallImage(crate::WallImageStop::AmbiguousBranch { .. }) => {
                End::lever(crate::AMBIGUOUS_BRANCH_ENDING)
            }
            Self::WallImage(crate::WallImageStop::Spent(_)) | Self::SectionSpent(_) => {
                End::last_resort(geom_core::KERNEL_LIMIT_RECOURSE)
            }
            // The search's one lever ([`OneArcRefusal::ending`]).
            Self::TubeNotOneArc { cause, .. } => cause.end(OneArcDoor::Search),
            Self::TubeStraddles { verdict, .. } => SsiLimb::Tube.check().end(verdict.arm()),
            Self::SelfCrossingLocus { .. } => {
                End::Sized(SELF_CROSSING, RefusedArm::SignCertain(None))
            }
            // Only a certifying door edited to march at another tolerance
            // reaches it.
            Self::MarchTolMismatch { .. } => End::Defect,
            Self::InvalidMarchTol { .. } => End::Text(
                "Recourse: name a march tolerance that is a positive finite length".into(),
                Err(Aborts),
            ),
            Self::OperandNotFinite { operand, datum } => End::Text(
                format!("Recourse: give the {operand} a finite {datum}").into(),
                Err(Aborts),
            ),
            Self::DomainUnusable { field, .. } => {
                let (name, must) = field.words();
                End::Text(
                    format!("Recourse: give the domain a {name} that is {must}").into(),
                    Err(Aborts),
                )
            }
            // A floor too fine for the domain is the geometry's scale,
            // decided exactly: no band, so no tolerance to name. One that
            // is not a length is the caller's knobs.
            Self::FloorUnresolvable(r) => r.end(reading),
            // The same decision, and so the same ending, as the edge
            // lane's refusal of the same fact.
            Self::ChartSpeed(r) => r.check().end(RefusedArm::SignCertain(None)),
            // A step that cannot be taken or that collapses into the
            // band is the operands' scale against the domain the caller
            // named, decided without a margin to name. A march speed
            // that is not positive and finite is no input's: the chart
            // mint refuses a degenerate chart before any march.
            Self::StepCollapsed { .. }
            | Self::StepUnusable {
                fault: StepFault::NotFinite | StepFault::DoesNotMove,
                ..
            } => End::Sized(STEP_SCALE, RefusedArm::SignCertain(None)),
            Self::StepUnusable {
                fault: StepFault::SpeedUnusable,
                ..
            } => End::Defect,
            // The march's wall, met by refinement: where the refused
            // residual was still falling it is the branch's size, whose
            // levers are the curvature-held march's. Where it had stopped
            // falling no lever is shown to move it, and the tolerance
            // alone is left (D4 ¶1 (i)'s last resort).
            Self::RefinementExhausted {
                stop: RefineStop::StepBudget { trend, .. },
                ..
            } => match trend {
                ResidualTrend::Stalled => End::last_resort(STEP_BUDGET_STALL_RECOURSE),
                ResidualTrend::Falling => step_budget_end(StepBound::Curvature),
            },
            // Refinement reached the band where the refusal sits: the
            // certificate's own ending is the one that applies.
            Self::RefinementExhausted {
                stop: RefineStop::NothingToHalve { .. },
                refusal,
                ..
            } => refusal.end(reading),
            // Refinement hands the fit its fewest samples or refuses
            // (`refine::fit_minimum`), and a sample that is not a number
            // `chord_parameters` refuses as `NonFinitePoint` before the
            // interpolation counts: a short polyline reaching the count
            // is the kernel's.
            Self::Fit(FitError::TooFewPoints { .. }) => End::Defect,
            // Interpolation takes no tolerance, runs no knot algebra and
            // reads no rows: these are the approximating fits' refusals,
            // and the march asks no degree 0 (`Structure`). The knots it names
            // for its fits stand where its parameters do, each inside its
            // basis function's support once the parameters are known to ascend
            // (`fit::dense`), so none is off it (`ParamOffSupport`).
            Self::Fit(
                FitError::InvalidTolerance { .. }
                | FitError::Structure(_)
                | FitError::KnotAlgebra(_)
                | FitError::ParamOffSupport { .. }
                | FitError::RaggedRows { .. }
                | FitError::BudgetExhausted { .. },
            ) => End::Defect,
            // The march's states are finite and each moves the last; their
            // 3-D images and chord parameters are computed afterwards in
            // f64. A chord below the running total's rounding is absorbed,
            // so two parameters tie (`ParamCountMismatch`, its knots
            // `Assembly`); a step below an image's resolution repeats a
            // point, and two images too far apart or too near for their
            // distance to be represented leave a chord with no length
            // (`DegenerateChord`); an image can overflow
            // (`NonFinitePoint`); and the collocation solve meets the
            // parameters as rounded (`Lsq`). Each is the approximation's
            // limit at an extreme scale.
            // Each is the approximation's limit at an extreme scale over
            // samples the march kept on the locus: no value a band reads,
            // so it never certainly lies on the refused side.
            Self::Fit(
                FitError::NonFinitePoint { .. }
                | FitError::DegenerateChord { .. }
                | FitError::ParamCountMismatch { .. }
                | FitError::Assembly(_)
                | FitError::Lsq(_),
            ) => End::Unsized(Unsized::Fit, stopped(RefusedArm::Straddle)),
            Self::TraceUnresolved { .. } => End::lever(TRACE_UNRESOLVED_RECOURSE),
            Self::BoundaryGraze { side, verdict, .. } => End::Text(
                graze_recourse(*side, verdict, reading).into(),
                GRAZE.standing(verdict.arm(), reading),
            ),
            // The surfaces' tangency along the side: the march's own
            // transversality decision, read across the wall's edge.
            Self::BoundaryTangent { verdict, .. } => CertCheck::Transversality.end(verdict.arm()),
            // The zero set's placement beside a side decided Zero: the
            // boundary section's own placement decision, read across the
            // strip. `Refused` is a cover distance past ε decided Zero,
            // which `side_region` asserts never happens: a defect.
            Self::SideCoincidence { verdict, .. } => match verdict {
                BandVerdict::Undecided(cause) => {
                    SsiDecision::Trace(TraceDecision::BoundarySection).end(cause)
                }
                BandVerdict::Refused(_) => End::Defect,
            },
            Self::SideSignBudget { .. } => End::lever(SIDE_SIGN_BUDGET_RECOURSE),
            // The section certified a sign change in the bracket, so a
            // root is there; one that will not settle is the settling's
            // limit.
            Self::EndNotOnLocus { unsettled, .. } => {
                End::Unsized(Unsized::Fit, stopped(unsettled.arm()))
            }
            // The march is untrusted: a march that loses its branch is the
            // march's limit, whatever it matched. Which crossing a march
            // reaches is the march's choice, no value a band reads, so it
            // never certainly lies on the refused side.
            Self::CrossingUnmatched { .. } => {
                End::Unsized(Unsized::Fit, stopped(RefusedArm::Straddle))
            }
            Self::ShortBranchUncertified {
                verdict,
                bounded_by,
                ..
            } => match bounded_by {
                BranchBound::Wall => End::Sized(SHORT_BRANCH, verdict.arm()),
                BranchBound::Slab => End::Sized(SHORT_TRACE, verdict.arm()),
            },
            Self::MarchStepInBand { verdict, .. } => End::Sized(MARCH_STEP_BEND, verdict.arm()),
            // A candidate generator's limit: the march's samples and
            // every midpoint between them, read as they settled.
            Self::MarchShortOfFit {
                reading,
                off_domain,
                ..
            } => End::Unsized(
                Unsized::Fit,
                stopped(match reading.as_deref() {
                    Some(v @ BandVerdict::Undecided(_)) => v.arm(),
                    Some(v) if *off_domain == 0 => v.arm(),
                    _ => RefusedArm::Straddle,
                }),
            ),
            Self::ExhaustivenessInconclusive(_) => End::lever(EXHAUSTIVENESS_RECOURSE),
            Self::CellBudget { .. } => End::lever(CELL_BUDGET_RECOURSE),
            // The idealized step is the extent's. The diagonal ends an
            // open branch in one step, so its spending the budget is the
            // kernel's. A curvature-held count
            // goes as the curvature against the tolerance: the domain
            // shortens an open branch, and the tolerance is the last
            // resort.
            Self::StepBudget { bound, .. } => step_budget_end(*bound),
            // The certifying doors read a seed that will not settle as no
            // branch; only a door seeded by its caller reports it.
            Self::SeedRefinementFailed { .. } => End::lever(SEED_RECOURSE),
            // A definite Negative on the settled seed, sign-certain; the
            // certifying doors read it as no branch, so only a door seeded
            // by its caller reports it.
            Self::SeedOffDomain { .. } => End::lever(SEED_OFF_DOMAIN_RECOURSE),
            // The cube is the band's (`march::NodeCube::guard`),
            // sign-certain on the settled seed's coordinates.
            Self::SeedInNode { .. } => End::lever(SEED_IN_NODE_RECOURSE),
            // The operator read no node or touch: a reading it could not
            // make, not a defect of the section's listing.
            Self::NodeUnisolated { .. } => End::NotYet(RefusedArm::SignCertain(None)),
            // Two certified readings of one point disagree.
            Self::NodeTouches { .. } => End::Defect,
            // The march's own limit, read by the residual its settle
            // stopped at.
            Self::StepRefinementFailed { unsettled, .. } => {
                End::Unsized(Unsized::Fit, stopped(unsettled.arm()))
            }
            // `r >= floor` is decided exactly, so the extent alone.
            Self::TubeLadderEmpty { .. } => End::Sized(TUBE_EXTENT, RefusedArm::SignCertain(None)),
            Self::TubeDegenerate(TubeDegeneracy::WallConstantAcrossLocus) => {
                End::lever(WALL_COLLAPSED_RECOURSE)
            }
            // A refused enclosure is a pair or box the tube cannot yet
            // enclose.
            Self::TubeProbeSilent { refused, .. } if *refused > 0 => {
                End::NotYet(RefusedArm::SignCertain(None))
            }
            // The finest grade's refusal is the one the climb could not
            // answer, so its ending is the branch's.
            Self::NodeGradesExhausted { refusal, .. } => refusal.end(reading),
            // The box chain and the pcurve are the kernel's: a fitted
            // spline's span hulls meet at the knots it passes through, and
            // its tangent names a direction.
            Self::TubeProbeSilent { .. }
            | Self::TubeDegenerate(TubeDegeneracy::PcurveTangentUnusable) => End::Defect,
            // A wall that validated re-wraps every boundary row.
            Self::ChartRow { .. } => End::Defect,
            Self::PairBoundaryUnresolved { .. } | Self::PairRowTangent => {
                End::lever(PAIR_BOUNDARY_RECOURSE)
            }
            Self::SeedOutsideTube { .. } | Self::SeedOutsideChartTube { .. } => {
                End::lever(SEED_RECOURSE)
            }
            // A foot the projection would not settle has no residual to
            // read: limb 1 was never decided, so no door may read it as a
            // definite miss (a defect at rest, a damaged file at import).
            // Nothing the caller changes settles it today.
            Self::FootPointInconclusive { .. }
            | Self::UnsupportedCertificate { .. }
            | Self::HermiteCandidate { .. }
            | Self::CarrierEnclosure(_)
            | Self::CarrierDomain(_) => End::NotYet(RefusedArm::SignCertain(None)),
            Self::WrongLane { .. } => End::Text(WRONG_LANE_RECOURSE.into(), Err(Aborts)),
        }
    }

    /// This refusal with the wall's `side` named, where it is a graze of
    /// a boundary curve, or its unresolved sign, that names none; any
    /// other refusal unchanged.
    #[must_use]
    pub(crate) fn on_side(self, side: ChartSide) -> Self {
        match self {
            Self::BoundaryGraze {
                side: None,
                bracket,
                verdict,
            } => Self::BoundaryGraze {
                side: Some(side),
                bracket,
                verdict,
            },
            Self::SideSignBudget {
                side: None,
                halvings,
            } => Self::SideSignBudget {
                side: Some(side),
                halvings,
            },
            other => other,
        }
    }

    /// The payload and the ending read at `reading`
    /// ([`SsiError::ending`]).
    #[must_use]
    pub fn render(&self, reading: impl Into<crate::recourse::ReadAt>) -> String {
        format!("{self}. {}", self.ending(reading))
    }
}

/// **The arm of an approximation that stopped short**
/// (`[tolerance.recourse]` (iv)): the value it stopped at, read on the
/// band. A stop with no value a band reads ends as its undecided sibling
/// does, on [`RefusedArm::Straddle`], the arm that shows neither a miss
/// nor none.
fn stopped(arm: RefusedArm<'_>) -> RefusedArm<'_> {
    if march::mutant("ending-certain-unread") {
        return RefusedArm::SignCertain(None);
    }
    arm
}

impl crate::recourse::Ended for SsiError {
    fn ended(&self, at: crate::recourse::ReadAt) -> String {
        self.render(at)
    }
}

/// Which stored datum of an operand is not a finite number
/// ([`SsiError::OperandNotFinite`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperandDatum {
    /// A field of an analytic surface.
    Field(geom::SurfaceDatum),
    /// A spline operand's control point, by its index in the net.
    ControlPoint(usize),
}

impl core::fmt::Display for OperandDatum {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Field(datum) => f.write_str(datum.name()),
            Self::ControlPoint(index) => write!(f, "control point {index}"),
        }
    }
}

/// A parameter axis of a NURBS operand's chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ChartAxis {
    /// The first parameter.
    U,
    /// The second parameter.
    V,
}

impl ChartAxis {
    /// The chart's other parameter.
    #[must_use]
    pub const fn other(self) -> Self {
        match self {
            Self::U => Self::V,
            Self::V => Self::U,
        }
    }
}

/// Why a NURBS operand's chart cannot carry a length in metres into its
/// parameters ([`SsiError::ChartSpeed`]).
///
/// The chart speed over the wall's domain is minted once per axis
/// ([`ChartedNurbs::mint`]); a floor or a tube pad crosses into chart
/// units by dividing by it, so both a zero and a non-finite speed leave
/// nothing to divide by. Neither refining the search nor narrowing the
/// tube cures either, so each refuses at the mint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChartSpeedRefusal {
    /// The certified chart speed along `axis` is zero: the wall is
    /// constant along that axis, a degenerate chart.
    Zero {
        /// The axis.
        axis: ChartAxis,
    },
    /// The chart speed along `axis` has no finite certified bound: its
    /// derivative bound overflowed or was refused.
    NotFinite {
        /// The axis.
        axis: ChartAxis,
    },
}

impl ChartSpeedRefusal {
    /// The decision this refusal is the sign-certain arm of, read by
    /// every door that reports it: the mint's verdict is exact, a speed
    /// bound that is zero or not finite, with no band between.
    #[must_use]
    pub fn check(self) -> CertCheck {
        match self {
            Self::Zero { .. } => CertCheck::PlaneNurbsChartSpeed,
            Self::NotFinite { .. } => CertCheck::PlaneNurbsChartSpeedBound,
        }
    }

    /// The refusal's sentence, without the `ssi:` prefix — what
    /// [`SsiError`]'s `Display` renders and what a lane that reports it
    /// in its own vocabulary carries.
    #[must_use]
    pub fn what(self) -> &'static str {
        match self {
            Self::Zero { axis: ChartAxis::U } => {
                "the NURBS wall is constant along u — its certified chart speed along u is \
                 zero, a degenerate chart — so no length in metres can be translated into \
                 its parameter domain"
            }
            Self::Zero { axis: ChartAxis::V } => {
                "the NURBS wall is constant along v — its certified chart speed along v is \
                 zero, a degenerate chart — so no length in metres can be translated into \
                 its parameter domain"
            }
            Self::NotFinite { axis: ChartAxis::U } => {
                "there is no finite bound on the NURBS wall's chart speed along u — its \
                 derivative bound overflowed or is refused — so no length in metres can be \
                 translated into its parameter domain"
            }
            Self::NotFinite { axis: ChartAxis::V } => {
                "there is no finite bound on the NURBS wall's chart speed along v — its \
                 derivative bound overflowed or is refused — so no length in metres can be \
                 translated into its parameter domain"
            }
        }
    }
}

/// Why limb 3's chart tube cannot be probed at any rung
/// ([`SsiError::TubeDegenerate`]): a fact about one span window of the
/// traced pcurve that does not depend on the pad, so no narrower tube
/// cures it and the ladder refuses at the first rung that meets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TubeDegeneracy {
    /// The wall's certified chart stretch transverse to the pcurve is
    /// zero over a window: the wall is constant across the locus there.
    /// A narrower window lies inside this one, where the stretch bound
    /// is zero as well.
    WallConstantAcrossLocus,
    /// The pcurve's tangent at one of its span midpoints is zero or not
    /// finite, so it names no direction to read the wall across. The
    /// span midpoints are the pcurve's alone, whatever the pad, and the
    /// probe reads every one at every rung.
    PcurveTangentUnusable,
}

impl TubeDegeneracy {
    /// The refusal's sentence, without the `ssi:` prefix.
    #[must_use]
    pub fn what(self) -> &'static str {
        match self {
            Self::WallConstantAcrossLocus => {
                "the uniqueness tube cannot be probed: the NURBS wall is constant across the \
                 traced locus over a span of its pcurve (its certified chart stretch \
                 transverse to the pcurve is zero), which no narrower tube cures"
            }
            Self::PcurveTangentUnusable => {
                "the uniqueness tube cannot be probed: the traced pcurve's tangent at a span \
                 midpoint is zero or not finite, so it names no direction to read the wall \
                 across, which no narrower tube cures"
            }
        }
    }
}

/// A NURBS operand together with its chart speeds, minted once over
/// its whole domain ([`ChartedNurbs::mint`]). The fields are private:
/// the only way to hold one is to have minted it from the surface it
/// carries.
#[derive(Clone, Debug)]
pub struct ChartedNurbs<'a, T: geom_core::CertifiedBounds> {
    surface: &'a NurbsSurface<T>,
    speeds: enclose::ChartSpeeds,
    /// The chart enclosures over the surface's own cells, and over the
    /// grid's when it was minted on one: each one value shared by every
    /// clone, so a cell is read once for the operand's life.
    own: Rc<NurbsBoxes<'a, T>>,
    on_grid: Option<Rc<NurbsBoxes<'a, T>>>,
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static CHART_MINTS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Test-only: how many charts ([`ChartedNurbs::mint`]) this thread has minted. An operation that mints each wall
/// once is pinned by the count, which timing alone would otherwise
/// carry.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[must_use]
pub fn charted_nurbs_mints() -> usize {
    CHART_MINTS.with(core::cell::Cell::get)
}

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    static MARCHES: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// Test-only: how many times this thread has run the ℝ³ implicit-pair
/// march (the general rung of cylinder × sphere and the torus pairs,
/// through any door). An operation that marches each surface pair once
/// is pinned by the count, which timing alone would otherwise carry.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[must_use]
pub fn implicit_pair_marches() -> usize {
    MARCHES.with(core::cell::Cell::get)
}

/// Counts one march toward [`implicit_pair_marches`]; nothing outside
/// test builds.
fn count_march() {
    #[cfg(any(test, feature = "test-support"))]
    if !geom_core::k_stats::held_check::running() {
        MARCHES.with(|n| n.set(n.get() + 1));
    }
}

/// Counts one mint toward [`charted_nurbs_mints`]; nothing outside test builds.
fn count_mint() {
    #[cfg(any(test, feature = "test-support"))]
    CHART_MINTS.with(|n| n.set(n.get() + 1));
}

#[cfg(test)]
mod counter_rows {
    use geom_core::k_stats::{Got, replay_or_derive, run_replayable};

    /// **Serving a held value counts no march**, though the check derives
    /// it again: a release build does not.
    #[test]
    fn the_check_of_a_held_value_counts_no_march() {
        let marches = super::implicit_pair_marches;
        let derived = core::cell::Cell::new(0);
        let derive = || {
            super::count_march();
            derived.set(derived.get() + 1);
        };
        let before = marches();
        let ((), record) = run_replayable(derive);
        let once = marches();
        assert_eq!(once, before + 1, "the premise");
        let got = replay_or_derive(Some(((), &record)), derive);
        assert!(matches!(got, Got::Held(())), "the premise");
        assert_eq!(derived.get(), 2, "the premise: the check derives again");
        assert_eq!(marches(), once);
    }
}

impl<'a, T: geom_core::CertifiedBounds> ChartedNurbs<'a, T> {
    /// Mints the wall's `{u, v}` chart speeds over its domain.
    ///
    /// # Errors
    ///
    /// [`SsiError::ChartSpeed`], naming the axis whose speed is zero or
    /// not finite.
    pub fn mint(surface: &'a NurbsSurface<T>) -> Result<Self, SsiError> {
        count_mint();
        let boxes = NurbsBoxes::new(surface);
        let speeds = boxes.chart_speeds()?;
        Ok(Self {
            surface,
            speeds,
            own: Rc::new(boxes),
            on_grid: None,
        })
    }

    /// This chart with every chart enclosure, the speeds among them,
    /// read off `grid`'s finer cells ([`enclose::CellGrid`]).
    ///
    /// The two refusals are read on the surface's own cells first. They
    /// are facts of the described net: a net constant along an axis
    /// reads an exact zero there, where the grid's refined entries are
    /// enclosures whose differences read their widths.
    ///
    /// # Errors
    ///
    /// As [`ChartedNurbs::mint`], on the surface's own cells or on the
    /// grid's.
    ///
    /// Not counted as a mint (`count_mint`): the count's rows pin that a
    /// door mints each wall once, and this is the certificate's second
    /// reading of an operand already minted, taken only where limb 3
    /// refuses on the chart's own cells. Its cost is its own: the grid's
    /// enclosures are built again for each certificate that reaches it.
    fn charted_on(
        surface: &'a NurbsSurface<T>,
        grid: &'a enclose::CellGrid,
    ) -> Result<Self, SsiError> {
        let own = NurbsBoxes::new(surface);
        own.chart_speeds()?;
        let boxes = NurbsBoxes::on_grid(surface, grid);
        let speeds = boxes.chart_speeds()?;
        Ok(Self {
            surface,
            speeds,
            own: Rc::new(own),
            on_grid: Some(Rc::new(boxes)),
        })
    }

    /// **The grid a certificate's limb 3 reads this chart on where its
    /// own cells refuse** ([`crate::edge_nurbs::wall_grid`]): the one
    /// rule for a trace's certificate and the edge certificate at rest,
    /// so the two read one chart operand. `None` for a chart already on a
    /// grid, or one the grid leaves on its own cells.
    pub(crate) fn certificate_grid(&self) -> Option<enclose::CellGrid> {
        match self.on_grid {
            Some(_) => None,
            None => crate::edge_nurbs::wall_grid(self.surface),
        }
    }

    /// This chart read on `grid` ([`Self::certificate_grid`]), or as it
    /// stands where there is none.
    ///
    /// # Errors
    ///
    /// As [`ChartedNurbs::mint`], on the grid's cells.
    pub(crate) fn on_certificate_grid(
        &self,
        grid: Option<&'a enclose::CellGrid>,
    ) -> Result<Self, SsiError> {
        match grid {
            Some(grid) => Self::charted_on(self.surface, grid),
            None => Ok(self.clone()),
        }
    }

    /// The chart enclosures, over the cells it was minted on.
    pub(crate) fn boxes(&self) -> &NurbsBoxes<'a, T> {
        self.on_grid.as_deref().unwrap_or(&self.own)
    }

    /// The chart enclosures over the surface's own cells, whatever it
    /// was minted on: the ℝ⁴ pair's ([`four::PairBoxes`]).
    pub(crate) fn own_boxes(&self) -> &Rc<NurbsBoxes<'a, T>> {
        &self.own
    }
}

impl<'a, T: geom_core::CertifiedBounds> ChartedNurbs<'a, T> {
    /// The surface.
    #[must_use]
    pub fn surface(&self) -> &'a NurbsSurface<T> {
        self.surface
    }

    /// The chart speeds it was minted with.
    pub(crate) fn speeds(&self) -> enclose::ChartSpeeds {
        self.speeds
    }
}

/// One certified rung-3 branch of an intersection locus.
#[derive(Clone, Debug)]
pub struct SsiBranch {
    /// The fitted carrier (C1 rung 3), its span and the three-limb
    /// certificate over it: one value, so no branch holds a certificate
    /// beside another carrier, and none is built without one.
    locus: LocusCertificate<f64>,
    /// How the branch ends.
    pub end: BranchEnd,
    /// The witness, `carrier(mid)` — unchanged from M2
    /// (`WitnessMidpoint`; S2 stays discharged).
    pub witness: Point3<f64>,
    /// The first operand's pcurve, when the trace produced one (the ℝ⁴
    /// shape does; the ℝ³ shape does not). **On the carrier's own
    /// parameter** — the PR 6 identity contract.
    pub pcurve_a: Option<NurbsCurve2<f64>>,
    /// The second operand's pcurve, same contract.
    pub pcurve_b: Option<NurbsCurve2<f64>>,
    /// The generator's tolerance the carrier's states were settled at,
    /// in meters (a marched carrier's every state, a Hermite carrier's
    /// two crossings) — the receipt that makes the tie observable rather
    /// than merely intended. Equal to the run band's coincidence threshold
    /// on every certified door, enforced at the certifying seam
    /// ([`SsiError::MarchTolMismatch`]).
    pub march_tol: f64,
    /// What the carrier is fitted to on shorter spans, where a span is
    /// left to halve ([`refine::Finer`]); none on a carrier no fit made.
    finer: Option<std::sync::Arc<refine::Finer>>,
}

impl SsiBranch {
    /// The branch `locus` certifies, its witness the carrier's middle.
    fn of(
        locus: LocusCertificate<f64>,
        end: BranchEnd,
        (pcurve_a, pcurve_b): (Option<NurbsCurve2<f64>>, Option<NurbsCurve2<f64>>),
        march_tol: f64,
    ) -> Self {
        let (t0, t1) = locus.span();
        Self {
            witness: locus.carrier().mid_point(t0, t1),
            locus,
            end,
            pcurve_a,
            pcurve_b,
            march_tol,
            finer: None,
        }
    }

    /// **A row's hand-built branch** on `carrier` over its unit domain,
    /// imaged by `pcurve` on its wall: `limbs` beside a carrier they were
    /// not read off, for a row on a reader of the numbers.
    #[cfg(test)]
    pub(crate) fn stand_in(
        carrier: NurbsCurve3<f64>,
        pcurve: NurbsCurve2<f64>,
        limbs: SsiCertificate,
        at: f64,
    ) -> Self {
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
        };
        let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier));
        Self {
            witness: carrier.eval(at),
            locus: LocusCertificate::stand_in(
                carrier,
                (0.0, 1.0),
                [&plane, &plane],
                Band::new(1e-9, 1e-8).unwrap_or_else(|e| unreachable!("a stated band: {e:?}")),
                Some(limbs),
            ),
            end: BranchEnd::Closed,
            pcurve_a: None,
            pcurve_b: Some(pcurve),
            march_tol: 1e-9,
            finer: None,
        }
    }

    /// **A row's tampered branch**: this one with `limbs` for the numbers
    /// its certificate left.
    #[cfg(test)]
    pub(crate) fn relimb(&mut self, limbs: SsiCertificate) {
        let [a, b] = self.locus.pair();
        self.locus = LocusCertificate::stand_in(
            self.locus.carrier().clone(),
            self.locus.span(),
            [a, b],
            self.locus.band(),
            Some(limbs),
        );
    }

    /// The fitted carrier (C1 rung 3): a `Curve3::Nurbs`, or the
    /// `Curve3::Periodic` of a branch that closed.
    #[must_use]
    pub fn carrier(&self) -> &Curve3<f64> {
        self.locus.carrier()
    }

    /// The carrier's parameter span.
    #[must_use]
    pub fn params(&self) -> (f64, f64) {
        self.locus.span()
    }

    /// What the three limbs left.
    #[must_use]
    pub fn certificate(&self) -> &SsiCertificate {
        self.locus
            .limbs()
            .unwrap_or_else(|| unreachable!("a branch's certificate is its search's"))
    }

    /// The certificate itself: the carrier, the span, the pair and the
    /// band it was proved at.
    #[must_use]
    pub fn locus(&self) -> &LocusCertificate<f64> {
        &self.locus
    }

    /// **The clamped net the branch's certificate was taken on**: a
    /// clamped carrier's own, and a closed branch's base opening
    /// ([`geom::PeriodicNurbs3::base_opening`]), the whole loop over
    /// [`Self::params`].
    ///
    /// # Panics
    ///
    /// Where the carrier is no spline over its span, which no door that
    /// builds a branch leaves.
    #[must_use]
    pub fn net(&self) -> std::sync::Arc<NurbsCurve3<f64>> {
        self.locus.net()
    }
}

/// The result of a rung-3 intersection: the certified branches **and**
/// the proof that they are all of them.
#[derive(Clone, Debug)]
pub struct SsiOutcome {
    /// The certified branches.
    pub branches: Vec<SsiBranch>,
    /// The regions of the wall's rectangle the partner meets in the band
    /// (the chart lanes' boundary pass; empty on the ℝ³ lane):
    /// each certifies that the intersection there lies within its reach
    /// of a corner or side (at a corner, at most one arc), and decides
    /// no contact.
    pub boundary: Vec<SsiBoundaryContact>,
    /// The subdivision's accounting — the never-silence receipt.
    pub exhaustiveness: Exhaustiveness,
    /// How many seeds the subdivision produced.
    pub seeds: u32,
}

/// Knobs a caller must name rather than have guessed: the bounded
/// domain and the feature extent.
///
/// **The tolerance is not among them.** Every door that takes an
/// `SsiDomain` also takes the run's [`Band`], whose `zero()` *is* the
/// run's ε, and the floors this struct derives read it from there — so
/// a caller cannot size the accounting floor at one tolerance and
/// decide against another.
#[derive(Clone, Copy, Debug)]
pub struct SsiDomain {
    /// The session-box slab of the ℝ³ lane, as a center and
    /// half-extent in meters; on a chart lane, which a wall's rectangle
    /// bounds, only checked.
    pub center: Point3<f64>,
    /// Half-extent of the slab, in meters.
    pub half_extent: f64,
    /// The caller's named feature extent — the lever arm of last
    /// resort (D4 ¶1), in meters.
    pub extent: f64,
    /// Multiplier on [`SSI_FLOOR`] for the **accounting** floor only
    /// (seeding is unaffected — see [`SsiDomain::seed_floor`]). `1.0`
    /// is the standard floor; the acceptance suite raises it far above
    /// the tube radius to demonstrate the typed floor refusal on a
    /// fixture that otherwise succeeds — the found-AND-floor-refused
    /// variant, where branches ARE found and the operation still
    /// declines to claim they are all of them.
    pub floor_scale: f64,
}

impl SsiDomain {
    /// The door every SSI operation asks first: the centre is a finite
    /// point, and the half-extent, the feature extent and the floor
    /// scale are positive finite numbers. A zero half-extent is an
    /// empty domain, which no answer about it is evidence of.
    fn check(&self) -> Result<(), SsiError> {
        let c = self.center;
        let fields = [
            (
                DomainField::Center,
                c.to_array().into_iter().find(|v| !v.is_finite()),
            ),
            (DomainField::HalfExtent, positive_finite(self.half_extent)),
            (DomainField::Extent, positive_finite(self.extent)),
            (DomainField::FloorScale, positive_finite(self.floor_scale)),
        ];
        match fields.into_iter().find_map(|(f, bad)| bad.map(|v| (f, v))) {
            Some((field, value)) => Err(SsiError::DomainUnusable { field, value }),
            None => Ok(()),
        }
    }

    /// The slab as a enclosure box.
    pub(crate) fn slab(&self) -> Box3 {
        Box3::around(self.center, self.half_extent)
    }

    /// The accounting floor, in meters.
    ///
    /// Stated in the run band's ε and nowhere else: the floor is a
    /// proof obligation, so the tolerance it is stated in is the one
    /// the trileans decide against, by construction rather than by
    /// convention at the call site.
    fn floor(&self, band: Band) -> f64 {
        SSI_FLOOR * band.zero() * self.floor_scale
    }

    /// The [`SsiDomain::floor_scale`] that names an accounting floor of
    /// `metres` under `band` — the inverse of [`SsiDomain::floor`].
    ///
    /// A caller whose premise is about a **width** states the width. A
    /// literal multiplier does not: the floor is `SSI_FLOOR · band.zero()
    /// · floor_scale`, so one literal names a different width at every ε,
    /// and a fixture placed by literal is placed only at the tolerance
    /// whoever wrote it happened to run.
    #[must_use]
    pub fn floor_scale_for(metres: f64, band: Band) -> f64 {
        metres / (SSI_FLOOR * band.zero())
    }

    /// The seeding floor, in meters — a fraction of the **extent**,
    /// not of ε.
    ///
    /// A seed only has to land in Newton's basin, whose size is set by
    /// the geometry's curvature, not by the tolerance. Tying the seed
    /// floor to ε would refine the seeding tree to 1e-9 m cells and
    /// produce millions of seeds for the same branches; tying it to the
    /// extent produces a handful per branch, which is what seeding is
    /// for. The **accounting** floor stays tied to ε (C3's "a named
    /// constant tied to ε") because that one is a proof obligation.
    fn seed_floor(&self) -> f64 {
        SSI_SEED_FLOOR * self.extent
    }
}

/// `Some(x)` when `x` is not a positive finite number.
fn positive_finite(x: f64) -> Option<f64> {
    (!(x.is_finite() && x > 0.0)).then_some(x)
}

/// Which knob of an [`SsiDomain`] a [`SsiError::DomainUnusable`] names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainField {
    /// [`SsiDomain::center`]: a coordinate is not finite.
    Center,
    /// [`SsiDomain::half_extent`]: not positive and finite.
    HalfExtent,
    /// [`SsiDomain::extent`]: not positive and finite.
    Extent,
    /// [`SsiDomain::floor_scale`]: not positive and finite.
    FloorScale,
}

impl DomainField {
    /// The knob's name, and what it must be.
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Self::Center => ("centre", "a finite point"),
            Self::HalfExtent => ("half-extent", "a positive finite length"),
            Self::Extent => ("feature extent", "a positive finite length"),
            Self::FloorScale => ("floor scale", "a positive finite multiplier"),
        }
    }
}

/// [`SsiError::TraceUnresolved`]'s ending. A short branch with a length
/// is given the fit's samples by halving, so what is left is a touch or
/// a branch along the slab, which is the slab's, the caller's box
/// (`work/ssi/ssi-r3-slab-is-not-geometry.md`).
pub(crate) const TRACE_UNRESOLVED_RECOURSE: &str =
    "Recourse: name a slab that holds the intersection clear of its faces";

/// The graze decision (`BoundaryRead::Crossing`): a crossing of a
/// boundary curve passes on a slope clear of the band. On a wall's
/// side, [`graze_recourse`] names the side in its lever.
const GRAZE: SizedDecision = SizedDecision {
    lever: "move the plane or the curve so they cross at a clear angle",
    size: "crossing angle",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// What [`graze_recourse`] replaces with the side's name.
const GRAZE_SIDE: &str = "the plane or the curve so they cross";

/// The graze's ending, its lever naming `side` where the curve is one.
fn graze_recourse(side: Option<ChartSide>, verdict: &BandVerdict, reading: ReadAt) -> String {
    let text = GRAZE.recourse(verdict.arm(), reading);
    match side {
        Some(side) => text.replacen(
            GRAZE_SIDE,
            &format!("the plane or the wall so the intersection crosses {side}"),
            1,
        ),
        None => text,
    }
}

/// A branch too short at the tolerance
/// ([`SsiError::ShortBranchUncertified`]), with `lever` its bound's:
/// its length is a size the user may intend, and a tolerance whose band
/// the verdict's length clears gives it its samples.
const fn short_branch(lever: &'static str) -> SizedDecision {
    SizedDecision {
        lever,
        size: "branch length",
        passes: SizedPass::Positive,
        side: RefusedSide::Lever,
        no_size: None,
    }
}

/// A march between a plane × NURBS branch's known ends whose step fell
/// in the band ([`SsiError::MarchStepInBand`]): the step is the
/// curvature's, the branch's or its chart's, so a branch that bends less
/// sharply steps, and a tolerance whose band the step clears marches it.
const MARCH_STEP_BEND: SizedDecision = SizedDecision {
    lever: "move the plane or the wall so the branch bends less sharply where the march stalls",
    size: "bend",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// A short branch the wall bounds.
const SHORT_BRANCH: SizedDecision = short_branch(
    "move the plane or the wall so the branch it clips is longer, or clear of the wall",
);

/// A short branch the caller's slab bounds: the slab may cut it, so a
/// domain holding more of it lengthens it. A cylinder × sphere arc cut
/// to a 30 µm cube refuses so at ε 1e-6, and the same arc in a 0.3 mm
/// cube certifies.
const SHORT_TRACE: SizedDecision = short_branch(
    "name a domain that holds more of the intersection, or move the surfaces so the branch \
     where they meet is longer",
);

/// [`SsiError::ExhaustivenessInconclusive`]'s ending. A cell the search
/// can neither exclude nor account for at the accounting floor
/// (`SsiDomain::floor_scale` of ε) is one where the surfaces come
/// within the floor of each other, met or not: a loop smaller than the
/// seeding floor the feature extent sets, or a near-tangency.
const EXHAUSTIVENESS_RECOURSE: &str = "Recourse: lower the floor scale, name a feature extent \
     near the size of any small loop, or move the surfaces to cross clearly or stay clearly apart";

/// What the search's subdivision counts ([`SSI_MAX_CELLS`] of them at the
/// most), as [`SsiError::ran_out`] names it.
const SEARCH_CELLS: geom_core::work::Counted = geom_core::work::Counted {
    name: "section_search_cells",
    unit: "cells of the section's search",
};

/// What the boundary pass of two spline walls counts, as
/// [`SsiError::ran_out`] names it.
const FACE_PIECES: geom_core::work::Counted = geom_core::work::Counted {
    name: "pair_boundary_pieces",
    unit: "face pieces of the two charts' boundary pass",
};

/// [`SsiError::CellBudget`]'s ending: the cell count grows with the
/// domain against the floors, the seeding floor is the feature
/// extent's, and a near-tangency leaves a shell of cells no enclosure
/// excludes.
const CELL_BUDGET_RECOURSE: &str = "Recourse: name a domain around just the feature traced and a \
     feature extent near its size, or move the surfaces to cross clearly or stay clearly apart";

/// [`SsiError::SideSignBudget`]'s ending: the halvings go to pieces of
/// the side that each lie within rounding of the plane somewhere without
/// crossing it.
const SIDE_SIGN_BUDGET_RECOURSE: &str = "Recourse: move the plane clearly off that edge of the \
     wall, or onto it";

/// What a step cap is, in [`SsiError::StepBudget`]'s sentence.
fn step_cap_words(cap: StepCap) -> &'static str {
    match cap {
        StepCap::Diagonal => "the domain's diagonal",
        StepCap::Idealized => "the idealized step, a thousandth of the feature extent",
    }
}

/// The step budget's ending, by the rungs that held the branch's steps:
/// [`SsiError::StepBudget`]'s, and a refinement's that met the budget
/// while its refused residual was still falling, which the curvature held.
fn step_budget_end(bound: StepBound) -> End<'static> {
    match bound {
        StepBound::Cap(StepCap::Idealized) | StepBound::Both(StepCap::Idealized) => {
            End::lever(STEP_BUDGET_IDEALIZED_RECOURSE)
        }
        StepBound::Cap(StepCap::Diagonal) => End::Defect,
        StepBound::Curvature | StepBound::Both(StepCap::Diagonal) => {
            End::last_resort(STEP_BUDGET_CURVATURE_RECOURSE)
        }
    }
}

/// [`SsiError::RefinementExhausted`]'s ending where the step budget
/// stopped a refinement whose refused residual, over its last two
/// rounds, stayed undecided in the band or kept a bound that did not
/// fall ([`ResidualTrend::Stalled`], what `stopped_falling` reads): that
/// reading, and the tolerance alone.
const STEP_BUDGET_STALL_RECOURSE: &str = concat!(
    "Recourse: loosen the tolerance; over two rounds the refused residual stayed in band or its ",
    "bound never fell when the step budget stopped refinement, ",
    geom_core::kernel_limit_last_resort!()
);

/// [`SsiError::StepBudget`]'s ending where the curvature held the
/// steps short: the domain still shortens an open branch.
const STEP_BUDGET_CURVATURE_RECOURSE: &str = concat!(
    "Recourse: name a domain around just the feature traced, or loosen the tolerance, ",
    geom_core::kernel_limit_last_resort!()
);

/// [`SsiError::StepBudget`]'s ending where the idealized step held the
/// steps short: it is a thousandth of the caller's feature extent.
const STEP_BUDGET_IDEALIZED_RECOURSE: &str = "Recourse: name a feature extent near the size of the \
     feature traced; the idealized step is a thousandth of it";

const _: () = assert!(
    certify::SSI_TUBE_RADIUS_MAX * 8.0 == 1.0,
    "TUBE_EXTENT's lever says eight times the floor"
);

/// The tube ladder's widest rung against its floor
/// ([`SsiError::TubeLadderEmpty`]): `SSI_TUBE_RADIUS_MAX · extent`, an
/// eighth of the extent, must reach the floor the payload names.
/// Decided exactly, before any probe, so it ends in the lever alone.
const TUBE_EXTENT: SizedDecision = SizedDecision {
    lever: "name a feature extent of at least eight times the ladder floor, near the size of the \
            feature traced",
    size: "feature extent",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// [`SsiError::PairBoundaryUnresolved`]'s ending: the section touches
/// or runs along a side, or passes through a corner, of either chart's
/// rectangle.
const PAIR_BOUNDARY_RECOURSE: &str = "Recourse: move either surface so the section crosses \
     each side of the other's domain at a clear angle, clear of its corners";

/// [`SsiError::SeedRefinementFailed`]'s and [`SsiError::SeedOutsideTube`]'s
/// ending, at the doors whose caller names the seed.
const SEED_RECOURSE: &str = "Recourse: seed the trace at a point nearer where the surfaces meet";

/// [`SsiError::SeedOffDomain`]'s ending, at the doors whose caller names
/// the seed: the seed settled definitely outside the march domain.
const SEED_OFF_DOMAIN_RECOURSE: &str = "Recourse: seed the trace at a point that settles inside \
     the domain, or name a domain that holds where it settles";

/// [`SsiError::SeedInNode`]'s ending: the node's cube is the march
/// tolerance's ([`march::node_cube_half`]), so a tighter one shrinks it.
const SEED_IN_NODE_RECOURSE: &str = "Recourse: tighten the tolerance, which shrinks the cube \
     about the node, a cone's apex or a crossing tangency, until the seed settles outside it, or \
     move the surfaces so the component reaches farther from the node";

/// [`SsiError::WrongLane`]'s and
/// [`crate::intersect::SectionError::WrongLane`]'s ending: each door
/// traces one pairing of kinds, and the routing table
/// ([`crate::intersect::route`]) names the door for a pair, or says no
/// door traces it yet.
pub(crate) const WRONG_LANE_RECOURSE: &str = "Recourse: look the pair up in the routing table \
     (`geom_brep::route`), which names the door that traces it or says none does yet";

/// A spline face whose certified stretch across the traced locus is
/// zero ([`TubeDegeneracy::WallConstantAcrossLocus`]): the face's own
/// degeneracy. The stored face is what the lever edits, so the ending
/// is the same at rest as at a build.
const WALL_COLLAPSED_RECOURSE: &str = geom_core::move_recourse!(
    "so the spline face does not collapse to a point or a curve where the surfaces meet"
);

/// A wall image's refusal, in the trace's vocabulary
/// ([`crate::carrier_image::ImageRefusal::into_lane`]): a foot the path
/// could not reach as limb 1's own, the image's miss at its finest as
/// limb 2's reading of it ([`SsiLimb::ImageMiss`]).
impl crate::carrier_image::ImageLane for SsiError {
    fn carrier_domain(refusal: crate::CarrierDomainRefusal) -> Self {
        Self::CarrierDomain(refusal)
    }
    // The trace names a foot by its parameter; the chain's index is
    // rest's word for the same foot.
    fn foot(t: f64, _node: u32, last_distance: f64) -> Self {
        Self::FootPointInconclusive { t, last_distance }
    }
    fn stop(stop: crate::WallImageStop) -> Self {
        Self::WallImage(stop)
    }
    fn unread(read: Self) -> Self {
        read
    }
    fn fit() -> Self {
        Self::UnsupportedCertificate {
            what: crate::edge_nurbs::PCURVE_FIT_REFUSAL,
        }
    }
    fn miss(read: Self) -> Self {
        read
    }
}

/// A branch's fitted carrier ([`fit`]): a clamped spline where the branch
/// has ends, a periodic one where it closed (C11).
#[derive(Clone)]
struct Fitted {
    /// The clamped net the certificate reads, the whole branch: an open
    /// branch's carrier, and a loop's base opening, taken once at the
    /// loop's own base knot.
    net: NurbsCurve3<f64>,
    /// A closed branch's loop.
    periodic: Option<geom::PeriodicNurbs3<f64>>,
}

impl Fitted {
    /// A closed branch's: the loop, and its base opening.
    fn closed(periodic: geom::PeriodicNurbs3<f64>) -> Self {
        Self {
            net: periodic.base_opening(),
            periodic: Some(periodic),
        }
    }

    /// The carrier read about the place `by`, put back: a loop's net its
    /// opening's, as [`Self::on_grid`] keeps it.
    fn about(self, by: geom_core::Vec3<f64>) -> Self {
        match self.periodic {
            Some(turn) => Self::closed(turn.map_points(|p| p + by)),
            None => Self::open(self.net.map_points(|p| p + by)),
        }
    }

    /// The carrier on the world's grid about `grid` (`pose`, the write-back
    /// rule), taken before anything is certified on it: a loop's every
    /// stored point, its net then the opening of the loop on the grid.
    ///
    /// # Errors
    ///
    /// [`SsiError::UnsupportedCertificate`] ([`ends::CARRIER_OFF_GRID`])
    /// where a control point lies outside the anchor's reach.
    fn on_grid(self, grid: pose::Anchor) -> Result<Self, SsiError> {
        let off = SsiError::UnsupportedCertificate {
            what: ends::CARRIER_OFF_GRID,
        };
        match self.periodic {
            Some(turn) => {
                let turn = grid.loop_snapped(&turn).ok_or(off)?;
                Ok(Self {
                    net: turn.base_opening(),
                    periodic: Some(turn),
                })
            }
            None => Ok(Self::open(grid.carrier_snapped(&self.net).ok_or(off)?)),
        }
    }

    /// An open branch's: the clamped net `net`.
    fn open(net: NurbsCurve3<f64>) -> Self {
        Self {
            net,
            periodic: None,
        }
    }

    /// An open branch's carrier graded toward its node ends at grade
    /// `level` ([`ends::graded_toward_nodes`]), over the fitted `points`'
    /// chords: the same curve, its spans shrinking toward the node down
    /// to the last sample settled there, so each box of limb 3's chain
    /// stands a share of its distance from the node across, the share
    /// halving with each level. A short edge cut from the branch at the
    /// node has a cube as narrow as its own length makes it
    /// ([`march::node_cube_half`]), well inside the branch's, and is read
    /// over the spans in between. Any other branch as it is.
    fn graded(&self, at: (BranchEnd, u32), points: &[Point3<f64>]) -> Result<Self, SsiError> {
        if self.periodic.is_some() {
            return Ok(self.clone());
        }
        let chord = |a: &Point3<f64>, b: &Point3<f64>| (*b - *a).norm();
        ends::graded_toward_nodes(self.net.clone(), at, points, chord).map(Self::open)
    }

    fn carrier(self) -> Curve3<f64> {
        match self.periodic {
            Some(periodic) => Curve3::Periodic(std::sync::Arc::new(periodic)),
            None => Curve3::Nurbs(std::sync::Arc::new(self.net)),
        }
    }
}

/// The ℝ³ box chain of a certified branch — the tubes the accounting
/// pass consumes. A branch with no spatial tube banks nothing, which
/// only makes the accounting harder.
pub(crate) fn branch_tubes(branch: &SsiBranch, pair: (&Surface<f64>, &Surface<f64>)) -> Vec<Box3> {
    let (Some(Ok(c)), SsiTube::Spatial { radius, nodes, .. }) = (
        branch.carrier().clamped_net(branch.params()),
        branch.certificate().tube,
    ) else {
        return Vec::new();
    };
    certify::counted_chain(&c, pair, (radius, branch.certificate().tube_boxes), nodes)
        .map(|chain| chain.into_iter().map(|(b, _, _)| b).collect())
        .unwrap_or_default()
}

/// The chart windows of a certified chart-lane branch — the tubes
/// the chart accounting pass consumes: [`certify::chart_tube`] at the
/// pad and node boxes the certificate recorded, so accounting banks the region
/// limb 3 proved and no other. A branch with no chart tube, or whose
/// pcurve has a refused hull, banks nothing, which only makes the
/// accounting harder.
fn branch_chart_tubes(branch: &SsiBranch) -> Vec<UvRect> {
    let (
        Some(pc),
        SsiTube::Chart {
            pad_u,
            pad_v,
            nodes,
            layout,
            ..
        },
    ) = (&branch.pcurve_b, branch.certificate().tube)
    else {
        return Vec::new();
    };
    certify::chart_tube(pc, (pad_u, pad_v), nodes, layout)
        .into_iter()
        .flatten()
        .map(|w| w.rect)
        .collect()
}

/// **The decision a trace's escalation names** ([`SsiError::Escalated`]):
/// the march's own decisions and the cylinder × sphere door's tangency,
/// a closed type, so the ending is an exhaustive match (D4 ¶1 (i)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TraceDecision {
    /// `MarchRead::TransversalityArm`: the lever arm the crossing angle is
    /// levered by (the operands' curvature radius, or the feature
    /// extent) is a positive length — the gate on
    /// [`TraceDecision::Transversality`].
    TransversalityArm,
    /// `MarchRead::Transversality`: the surfaces cross at a clear angle at a
    /// marched state ([`SsiError::TransversalityBand`] is its verdict).
    Transversality,
    /// `MarchRead::LocusHeading`: which way the locus runs at a state, by
    /// the surfaces' own direction, where a march's exit is matched.
    LocusHeading,
    /// `MarchRead::StepProgress`: the step clears the tolerance band
    /// ([`SsiError::StepCollapsed`] is its verdict).
    StepProgress,
    /// `MarchRead::BranchOpenEnd`: an ℝ³ branch has left the caller's slab.
    /// Every definite sign passes.
    BranchOpenEnd,
    /// `MarchRead::ClosureReturn`: the trace has come back to its start,
    /// and not to another strand that passes near it. Either sign passes;
    /// a strand between ε and the band's outer edge of the start refuses.
    ClosureReturn,
    /// `MarchRead::ClosureTangent`: it came back running the way it left
    /// ([`SsiError::SelfCrossingLocus`] is its verdict).
    ClosureTangent,
    /// `CsDecision::WallReach`, `CsDecision::NearReach`, `CsDecision::FarReach`: the cylinder ×
    /// sphere pose's reach past a tangent pose ([`SsiError::PairTangent`]
    /// is its verdict).
    CylinderSphereTangency,
    /// `TorusPairRead::SphereGap`, `TorusPairRead::SphereTube`: the sphere × torus pose's
    /// critical gap from a tangent pose ([`SsiError::PairTangent`] is its verdict).
    SphereTorusTangency,
    /// `TorusPairRead::CylinderGap`, `TorusPairRead::CoaxialWall`: the cylinder ×
    /// torus pose's critical gap ([`SsiError::PairTangent`] is its
    /// verdict).
    CylinderTorusTangency,
    /// `TorusPairRead::ToriGap` and the coaxial tube rows: the torus × torus
    /// pose's critical gap ([`SsiError::PairTangent`] is its verdict).
    TorusTorusTangency,
    /// `ConeTorusRead::Gap`: the cone × torus pose's critical gap
    /// ([`SsiError::PairTangent`] is its verdict).
    ConeTorusTangency,
    /// `PlaneTorusRead::NearTube`, `PlaneTorusRead::FarTube`, `PlaneTorusRead::BetweenTubes`: the plane ×
    /// torus pose's critical gap ([`SsiError::PairTangent`] is its
    /// verdict).
    PlaneTorusTangency,
    /// The C5 table's plane × torus axis rows: how the plane stands to
    /// the torus's axis.
    PlaneTorusAxis,
    /// The torus pose's lever and pivot margins: how the cone's axis
    /// stands to the torus's.
    ConeTorusAxis,
    /// `ConeTorusRead::ApexOnTorus` and `ConeTorusRead::ApexForm`: whether the cone's apex lies
    /// on the torus, and how the torus's tangent plane there meets the
    /// cone.
    ConeTorusApex,
    /// `ConeTorusRead::ApertureSin`, `ConeTorusRead::ApertureCos`: whether the cone's half-angle
    /// lies inside its convention ([`SsiError::DegenerateCone`] is its
    /// verdict).
    ConeAperture,
    /// The `kc_*` margins of a cone against a cylinder, a cone or a sphere
    /// ([`crate::pair_section::ConeRuledPose`]): the operands' conventions, the axes,
    /// the apex on the partner and its form there.
    ConeRuledPose,
    /// `ConeDecision::SphereTangency` and the ruling sweep's `RulingRead::Tangency`: a
    /// cone pair's tangency ([`SsiError::PairTangent`] is its verdict).
    ConeRuledTangency,
    /// `CsDecision::Coaxial`: whether the sphere's centre lies on the cylinder's
    /// axis.
    PairCoaxial,
    /// `TorusPairRead::SphereCoaxial`: whether the sphere's centre lies on the torus's
    /// axis.
    SphereTorusCoaxial,
    /// The torus pose's lever and pivot margins and the square reading:
    /// how a cylinder's axis stands to the torus's.
    CylinderTorusAxis,
    /// The torus pose's lever and pivot margins and `TorusCoincidenceRead::Coincident`: how
    /// the second torus's axis stands to the first's.
    TorusTorusAxis,
    /// `BoundaryRead::OnPartner` and `BoundaryRead::Corner`: how far a
    /// side or a corner of the wall lies from its partner. Every arm is
    /// reported (a region in the band), so only a poisoned distance
    /// escalates it.
    BoundarySection,
}

impl TraceDecision {
    /// This decision's escalation on `cause`.
    pub(crate) fn escalated(self, cause: Indeterminate) -> SsiError {
        SsiError::Escalated {
            decision: self,
            cause,
        }
    }

    /// The question the decision asks, as the refusal states it.
    fn question(self) -> &'static str {
        match self {
            Self::TransversalityArm => {
                "the crossing angle's lever arm (the surfaces' curvature radius, or the feature \
                 extent) is a positive length"
            }
            Self::Transversality => {
                "the surfaces cross at a clear angle at the state the trace reads"
            }
            Self::LocusHeading => {
                "the surfaces part clearly enough at a state to say which way their locus runs"
            }
            Self::StepProgress => "the march's step clears the tolerance band",
            Self::BranchOpenEnd => "the traced branch has left the domain's slab",
            Self::ClosureReturn => "the trace has come back to its start",
            Self::ClosureTangent => "the trace came back to its start running the way it left",
            Self::CylinderSphereTangency => TangentPair::CylinderSphere.question(),
            Self::SphereTorusTangency => TangentPair::SphereTorus.question(),
            Self::CylinderTorusTangency => TangentPair::CylinderTorus.question(),
            Self::TorusTorusTangency => TangentPair::TorusTorus.question(),
            Self::ConeTorusTangency => TangentPair::ConeTorus.question(),
            Self::PlaneTorusTangency => TangentPair::PlaneTorus.question(),
            Self::PlaneTorusAxis => {
                "the plane holds the torus's axis, is square to it, or is parallel to it"
            }
            Self::ConeTorusAxis => "the cone's axis lies on the torus's axis",
            Self::ConeTorusApex => {
                "the cone's apex lies on the torus, and the torus's tangent plane there holds a \
                 ruling of the cone"
            }
            Self::ConeAperture => "the cone's half-angle lies inside its convention 0 < α < π/2",
            Self::ConeRuledPose => {
                "the cone pair's pose is decided: the operands' conventions, the axes, and the \
                 apex on the other surface"
            }
            Self::ConeRuledTangency => TangentPair::ConeRuled.question(),
            Self::PairCoaxial => "the sphere's centre lies on the cylinder's axis",
            Self::SphereTorusCoaxial => "the sphere's centre lies on the torus's axis",
            Self::CylinderTorusAxis => {
                "the cylinder's axis lies on the torus's axis, parallel to it, or square to it"
            }
            Self::TorusTorusAxis => "the two tori's axes are one, or parallel",
            Self::BoundarySection => "the wall's boundary lies on the plane",
        }
    }

    /// The ending this decision's escalation on `cause` carries, read at
    /// `at`: the one its decided verdicts carry (D4 ¶1 (iv)).
    ///
    /// - The transversality decision ends by [`CertCheck::Transversality`],
    ///   as the locus's heading does, undecided where the surfaces barely
    ///   part; and its arm gate by [`CertCheck::TransversalityArm`], as a
    ///   length, as the edge certifier's does.
    /// - The step and the closure angle are the march's own, no size a
    ///   caller intends, so they end in their lever alone, as
    ///   [`SsiError::StepCollapsed`] and [`SsiError::SelfCrossingLocus`] do.
    /// - The open end passes on every definite sign, so only a marched
    ///   state, or the settled seed, landing within the band of the
    ///   domain's boundary refuses it: moving the boundary, or the
    ///   geometry under it, moves that.
    /// - The return reads a margin in the band as a return, so it
    ///   escalates only on a poisoned margin, and ends in the defect
    ///   ending whatever its cause.
    /// - Where the step, the closure angle or the open end read a
    ///   poisoned margin, no lever of theirs is what refused: the
    ///   march's own arithmetic went unreadable, which is the kernel's.
    #[must_use]
    pub fn ending(self, cause: &Indeterminate, at: impl Into<ReadAt>) -> String {
        self.end(cause).render(at)
    }

    /// [`Self::ending`]'s [`End`], which a door's standing reads too.
    #[must_use]
    pub fn end(self, cause: &Indeterminate) -> End<'_> {
        let arm = RefusedArm::Undecided(cause);
        match self {
            Self::TransversalityArm => CertCheck::TransversalityArm.end(arm),
            Self::Transversality | Self::LocusHeading => CertCheck::Transversality.end(arm),
            Self::CylinderSphereTangency => End::Sized(*TangentPair::CylinderSphere.sized(), arm),
            Self::SphereTorusTangency => End::Sized(*TangentPair::SphereTorus.sized(), arm),
            Self::CylinderTorusTangency => End::Sized(*TangentPair::CylinderTorus.sized(), arm),
            Self::TorusTorusTangency => End::Sized(*TangentPair::TorusTorus.sized(), arm),
            Self::ConeTorusTangency => End::Sized(*TangentPair::ConeTorus.sized(), arm),
            Self::PlaneTorusTangency => End::Sized(*TangentPair::PlaneTorus.sized(), arm),
            Self::PlaneTorusAxis => End::Sized(PLANE_TORUS_AXIS, arm),
            Self::ConeTorusAxis => End::Sized(CONE_TORUS_AXIS, arm),
            Self::ConeTorusApex => End::Sized(CONE_TORUS_APEX, arm),
            Self::ConeAperture => End::Sized(CONE_APERTURE, arm),
            Self::ConeRuledPose => End::Sized(CONE_RULED_POSE, arm),
            Self::ConeRuledTangency => End::Sized(*TangentPair::ConeRuled.sized(), arm),
            Self::PairCoaxial => End::Sized(PAIR_COAXIAL, arm),
            Self::SphereTorusCoaxial => End::Sized(SPHERE_TORUS_COAXIAL, arm),
            Self::CylinderTorusAxis => End::Sized(CYLINDER_TORUS_AXIS, arm),
            Self::TorusTorusAxis => End::Sized(TORUS_TORUS_AXIS, arm),
            Self::StepProgress
            | Self::ClosureReturn
            | Self::ClosureTangent
            | Self::BranchOpenEnd
                if cause.margin.is_invalid() =>
            {
                End::Defect
            }
            Self::StepProgress => End::Sized(STEP_SCALE, RefusedArm::SignCertain(None)),
            Self::ClosureReturn => End::Sized(NEAR_ITSELF, RefusedArm::SignCertain(None)),
            Self::ClosureTangent => End::Sized(SELF_CROSSING, RefusedArm::SignCertain(None)),
            Self::BranchOpenEnd => End::Sized(OPEN_END, RefusedArm::SignCertain(None)),
            // Every arm is reported; a poisoned distance is no input's,
            // since both operands are refused at the door unless finite.
            Self::BoundarySection => End::Defect,
        }
    }
}

geom_core::decisions! {
    /// **What two spline walls' boundary pass finds tangent**, which no
    /// single margin decided: the tangency [`SsiError::tangency`] reports
    /// for it, beside those a decision of the trace reports.
    pub enum PairTangency {
        /// The walls' tangent planes turn through one another along a row
        /// handed in ([`SsiError::PairRowTangent`]).
        Row,
        /// A section touches a side that nothing handed in covers
        /// ([`SsiError::PairBoundaryUnresolved`]).
        Boundary,
    }
}

/// **The decision an SSI escalation names**: a trace's
/// ([`SsiError::Escalated`]) or a certificate limb's
/// ([`SsiError::CertificateEscalated`]). A door that carries an SSI
/// escalation on in its own refusal carries this with it, so the
/// escalation ends by its own decision at every door.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SsiDecision {
    /// A trace's own decision.
    Trace(TraceDecision),
    /// A certificate limb's trilean ([`SsiLimb::check`]).
    Limb(SsiLimb),
}

impl SsiDecision {
    /// The ending this decision's escalation on `cause` carries, read at
    /// `at`: a trace's by [`TraceDecision::ending`], a limb's by its own
    /// check, as the limb's decided refusal ends.
    #[must_use]
    pub fn ending(self, cause: &Indeterminate, at: impl Into<ReadAt>) -> String {
        self.end(cause).render(at)
    }

    /// [`Self::ending`]'s [`End`], which a door's standing reads too.
    #[must_use]
    pub fn end(self, cause: &Indeterminate) -> End<'_> {
        match self {
            Self::Trace(decision) => decision.end(cause),
            Self::Limb(limb) => limb.check().end(RefusedArm::Undecided(cause)),
        }
    }
}

/// The question the decision asks, as "whether …".
impl core::fmt::Display for SsiDecision {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Trace(decision) => write!(f, "whether {}", decision.question()),
            Self::Limb(limb) => write!(f, "whether the fitted carrier passes {}", limb.name()),
        }
    }
}

/// The ℝ³ open end (`MarchRead::BranchOpenEnd`), refused only where a
/// marched state, or the settled seed, lands within the band of the
/// caller's slab. Read on its sign-certain arm alone: where a state
/// lands is the march's own, no size a caller intends.
const OPEN_END: SizedDecision = SizedDecision {
    lever: "move the domain's slab, or the geometry, a little, so no marched state or seed \
            lands within a few tolerances of the slab",
    size: "boundary distance",
    passes: SizedPass::AnySign,
    side: RefusedSide::Lever,
    no_size: None,
};

/// Limb 3's one-arc decision at a search ([`SsiError::TubeNotOneArc`]):
/// one recourse whatever the cause ([`OneArcRefusal`], the payload's
/// data). The tube must hold one arc of the locus from end to end of the
/// traced branch and nothing else; moving the geometry or the region
/// clears an arc missing, a second arc, a graze of the region, a gap
/// between pieces, or a branch running past its arc.
const TUBE_ONE_ARC: SizedDecision = SizedDecision {
    lever: "move the geometry, or the searched region, until each traced branch's tube \
            holds one arc of the locus, end to end, and nothing else",
    size: "clearance",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// Limb 3's one-arc decision at rest
/// ([`crate::PlaneNurbsRefusal::TubeNotOneArc`]): one recourse whatever
/// the cause. The stored curve is what the lever edits.
const REST_ONE_ARC: SizedDecision = SizedDecision {
    lever: "store the edge's curve along one arc of its faces' crossing, end to end, with \
            no second arc beside it",
    size: "clearance",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// Where limb 3's one-arc proof refused: the door decides the lever.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OneArcDoor {
    /// A search, over its own traced branch and searched region.
    Search,
    /// A stored edge's curve, re-certified against its faces.
    AtRest,
}

impl OneArcRefusal {
    /// The ending this refusal carries at `door`, read at `at`: the
    /// door's one recourse ([`TUBE_ONE_ARC`], [`REST_ONE_ARC`]), on its
    /// sign-certain arm for a certified count, missing link or short
    /// end, and escalating for a reading that resolved nothing; at the STEP
    /// import door, with the file's ε_in words on a band-decided arm
    /// ([`SizedDecision::recourse`]).
    #[must_use]
    pub fn ending(self, door: OneArcDoor, at: impl Into<ReadAt>) -> String {
        self.end(door).render(at)
    }

    /// [`Self::ending`]'s [`End`], which a door's standing reads too.
    #[must_use]
    pub fn end(&self, door: OneArcDoor) -> End<'_> {
        let (decision, arm) = self.decision(door);
        End::Sized(decision, arm)
    }

    /// The decision `door` reads this refusal as, and which arm of it.
    fn decision(&self, door: OneArcDoor) -> (SizedDecision, RefusedArm<'_>) {
        let decision = match door {
            OneArcDoor::Search => TUBE_ONE_ARC,
            OneArcDoor::AtRest => REST_ONE_ARC,
        };
        let arm = match self {
            Self::Undecided(cause) | Self::EndUndecided { cause, .. } => {
                RefusedArm::Undecided(cause)
            }
            Self::Count { .. }
            | Self::Unlinked
            | Self::Short
            | Self::JoinsArms
            | Self::AlongSide { .. }
            | Self::EndOnSides { .. }
            | Self::NodeUnclaimed { .. } => RefusedArm::SignCertain(None),
        };
        (decision, arm)
    }
}

/// The closure's tangent decision (`MarchRead::ClosureTangent`), refused when
/// the trace comes back across or against the way it left: the locus
/// cusps or crosses itself. Read on its sign-certain arm alone, since
/// the closure angle is the march's own.
const SELF_CROSSING: SizedDecision = SizedDecision {
    lever: "move the surfaces so their intersection does not cusp or cross itself",
    size: "closure angle",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The closure's return (`MarchRead::ClosureReturn`), refused where the
/// trace passes its own start farther off than ε and not clear of it: the
/// locus comes that near itself, and nothing shows which strand it is on.
/// Read on its sign-certain arm alone, since either sign passes.
const NEAR_ITSELF: SizedDecision = SizedDecision {
    lever: "move the surfaces so their intersection does not pass within a few tolerances \
            of itself",
    size: "distance from the start",
    passes: SizedPass::AnySign,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The stepper's step against the operands and the caller's domain
/// ([`SsiError::StepCollapsed`], [`SsiError::StepUnusable`]): a step
/// that collapses into the band, overflows, or does not move the state
/// comes from operands outside the model's size range, or from a slab
/// whose diagonal caps the step. Between a plane × NURBS branch's known
/// ends, a march refused for want of step is the step's own refusal
/// ([`SsiError::MarchStepInBand`]) instead.
const STEP_SCALE: SizedDecision = SizedDecision {
    lever: "bring the operands within the model's size range, or name a domain that holds more \
            of the intersection",
    size: "scale",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The cylinder × sphere pose's tangency (`CsDecision::WallReach`,
/// `CsDecision::NearReach`, `CsDecision::FarReach`): the reach past a tangent pose,
/// which passes either way decided.
const CYLINDER_SPHERE_TANGENCY: SizedDecision = SizedDecision {
    lever: "separate the sphere and the cylinder, or move one so they are clearly not tangent",
    size: "near-tangency",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The sphere × torus tangency decision (`TorusPairRead::SphereGap`), as
/// [`CYLINDER_SPHERE_TANGENCY`].
const SPHERE_TORUS_TANGENCY: SizedDecision = SizedDecision {
    lever: "separate the sphere and the torus, or move one so they are clearly not tangent",
    ..CYLINDER_SPHERE_TANGENCY
};

/// The cylinder × torus tangency decision (`TorusPairRead::CylinderGap`), as
/// [`CYLINDER_SPHERE_TANGENCY`].
const CYLINDER_TORUS_TANGENCY: SizedDecision = SizedDecision {
    lever: "separate the cylinder and the torus, or move one so they are clearly not tangent",
    ..CYLINDER_SPHERE_TANGENCY
};

/// The torus × torus tangency decision (`TorusPairRead::ToriGap`), as
/// [`CYLINDER_SPHERE_TANGENCY`].
const TORUS_TORUS_TANGENCY: SizedDecision = SizedDecision {
    lever: "separate the two tori, or move one so they are clearly not tangent",
    ..CYLINDER_SPHERE_TANGENCY
};

/// A cone pair's tangency (`ConeDecision::SphereTangency`, `RulingRead::Tangency`), as
/// [`CYLINDER_SPHERE_TANGENCY`].
const CONE_RULED_TANGENCY: SizedDecision = SizedDecision {
    lever: "separate the cone and the other surface, or move one so they are clearly not \
            tangent",
    ..CYLINDER_SPHERE_TANGENCY
};

/// The cone × torus tangency decision (`ConeTorusRead::Gap`), as
/// [`CYLINDER_SPHERE_TANGENCY`].
const CONE_TORUS_TANGENCY: SizedDecision = SizedDecision {
    lever: "separate the cone and the torus, or move one so they are clearly not tangent",
    ..CYLINDER_SPHERE_TANGENCY
};

/// The plane × torus tangency decision (`PlaneTorusRead::NearTube`, `PlaneTorusRead::FarTube`,
/// `PlaneTorusRead::BetweenTubes`), as [`CYLINDER_SPHERE_TANGENCY`].
const PLANE_TORUS_TANGENCY: SizedDecision = SizedDecision {
    lever: "move the plane or the torus so they are clearly not tangent",
    ..CYLINDER_SPHERE_TANGENCY
};

/// The plane × torus axis reading (`SectionPoseRead::PlaneTorusAxisIn`, `SectionPoseRead::PlaneTorusNormal`
/// and their offset rows), as [`PAIR_COAXIAL`].
const PLANE_TORUS_AXIS: SizedDecision = SizedDecision {
    lever: "turn the plane onto the torus's axis, or clearly off it",
    size: "axis tilt",
    ..PAIR_COAXIAL
};

/// **A pair with a ring torus side**, whose pose
/// ([`crate::pair_section::torus`]) [`SsiError::of_torus_pose`] reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TorusPair {
    /// Sphere × torus.
    SphereTorus,
    /// Cylinder × torus.
    CylinderTorus,
    /// Torus × torus.
    TorusTorus,
    /// Plane × torus.
    PlaneTorus,
}

impl TorusPair {
    /// The pair as its tangency names it.
    #[must_use]
    pub const fn tangent(self) -> TangentPair {
        match self {
            Self::SphereTorus => TangentPair::SphereTorus,
            Self::CylinderTorus => TangentPair::CylinderTorus,
            Self::TorusTorus => TangentPair::TorusTorus,
            Self::PlaneTorus => TangentPair::PlaneTorus,
        }
    }
}

/// **Which analytic pair a pre-rung tangency gap is about**
/// ([`SsiError::PairTangent`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TangentPair {
    /// Cylinder × sphere (`CsDecision::WallReach`, `CsDecision::NearReach`,
    /// `CsDecision::FarReach`, [`crate::CylinderSpherePose`]): externally `|d − r| = R`,
    /// the sphere against the wall, or internally `d + r = R`, the
    /// cylinder inside the sphere touching it — around a whole circle
    /// when coaxial with `r = R`, at one point off-axis, where the pair
    /// still crosses elsewhere, as Viviani's figure-eight does.
    CylinderSphere,
    /// Sphere × torus (`TorusPairRead::SphereGap`, [`crate::SphereTorusPose`]):
    /// the sphere's radius is `D + r` or `|D − r|`, `D` a critical
    /// distance of its centre from the torus's core circle. A
    /// common normal at a common point passes through the sphere's
    /// centre and, being the torus's normal, through the core circle in
    /// that point's meridian plane, which then holds the centre.
    SphereTorus,
    /// Cylinder × torus (`TorusPairRead::CylinderGap`, `TorusPairRead::CoaxialWall`,
    /// [`crate::CylinderTorusPose`]): a critical distance of the axis from
    /// the torus's core circle is `r_c + r` or `|r_c − r|`.
    CylinderTorus,
    /// Torus × torus (`TorusPairRead::ToriGap`, the coaxial tube rows,
    /// [`crate::TorusTorusPose`]): a critical distance between the two
    /// core circles is `r₁ + r₂` or `|r₁ − r₂|`.
    TorusTorus,
    /// Cone × torus (`ConeTorusRead::Gap`, [`crate::ConeTorusPose`]): a
    /// critical distance of the core circle from the double cone is `r`.
    ConeTorus,
    /// A cone against a cylinder, a cone or a sphere
    /// ([`crate::pair_section::ConeRuledPose`]): a sphere's centre `R` from one of the
    /// cone's lines in its meridian plane (`ConeDecision::SphereTangency`), or a
    /// double root of the ruling sweep's clearance (`RulingRead::Tangency`).
    ConeRuled,
    /// Plane × torus (`PlaneTorusRead::NearTube`, `PlaneTorusRead::FarTube`, `PlaneTorusRead::BetweenTubes`,
    /// [`crate::PlaneTorusPose`]): the tube circle about a core point of
    /// extreme height over the plane stands `r` from it.
    PlaneTorus,
}

impl TangentPair {
    /// The two surfaces, as a refusal names them.
    fn surfaces(self) -> &'static str {
        match self {
            Self::CylinderSphere => "the sphere and the cylinder",
            Self::SphereTorus => "the sphere and the torus",
            Self::CylinderTorus => "the cylinder and the torus",
            Self::TorusTorus => "the two tori",
            Self::ConeTorus => "the cone and the torus",
            Self::ConeRuled => "the cone and the other surface",
            Self::PlaneTorus => "the plane and the torus",
        }
    }

    /// The pair's tangency question, as its escalation asks it.
    fn question(self) -> &'static str {
        match self {
            Self::CylinderSphere => "the sphere and the cylinder are tangent",
            Self::SphereTorus => "the sphere and the torus are tangent",
            Self::CylinderTorus => "the cylinder and the torus are tangent",
            Self::TorusTorus => "the two tori are tangent",
            Self::ConeTorus => "the cone and the torus are tangent",
            Self::ConeRuled => "the cone and the other surface are tangent",
            Self::PlaneTorus => "the plane and the torus are tangent",
        }
    }

    /// The decision an in-band reading of the pair's gap escalates as.
    fn decision(self) -> TraceDecision {
        match self {
            Self::CylinderSphere => TraceDecision::CylinderSphereTangency,
            Self::SphereTorus => TraceDecision::SphereTorusTangency,
            Self::CylinderTorus => TraceDecision::CylinderTorusTangency,
            Self::TorusTorus => TraceDecision::TorusTorusTangency,
            Self::ConeTorus => TraceDecision::ConeTorusTangency,
            Self::ConeRuled => TraceDecision::ConeRuledTangency,
            Self::PlaneTorus => TraceDecision::PlaneTorusTangency,
        }
    }

    fn sized(self) -> &'static SizedDecision {
        match self {
            Self::CylinderSphere => &CYLINDER_SPHERE_TANGENCY,
            Self::SphereTorus => &SPHERE_TORUS_TANGENCY,
            Self::CylinderTorus => &CYLINDER_TORUS_TANGENCY,
            Self::TorusTorus => &TORUS_TORUS_TANGENCY,
            Self::ConeTorus => &CONE_TORUS_TANGENCY,
            Self::ConeRuled => &CONE_RULED_TANGENCY,
            Self::PlaneTorus => &PLANE_TORUS_TANGENCY,
        }
    }
}

/// The cylinder × sphere coaxiality (`CsDecision::Coaxial`): the sphere centre's
/// distance from the cylinder's axis, which passes either way decided.
const PAIR_COAXIAL: SizedDecision = SizedDecision {
    lever: "move the sphere's centre onto the cylinder's axis, or clearly off it",
    size: "axis offset",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The sphere × torus coaxiality (`TorusPairRead::SphereCoaxial`), as [`PAIR_COAXIAL`].
const SPHERE_TORUS_COAXIAL: SizedDecision = SizedDecision {
    lever: "move the sphere's centre onto the torus's axis, or clearly off it",
    ..PAIR_COAXIAL
};

/// Two tori decided one (`TorusCoincidenceRead::Coincident`): a definite coincidence, whose
/// lever is the pose.
const TORI_COINCIDENT: SizedDecision = SizedDecision {
    lever: "move one torus clearly off the other; two tori decided one surface are a \
            coincidence, not a section",
    size: "coincidence",
    ..PAIR_COAXIAL
};

/// The cylinder × torus axis pose, as [`PAIR_COAXIAL`].
const CYLINDER_TORUS_AXIS: SizedDecision = SizedDecision {
    lever: "turn or move the cylinder's axis onto the torus's, parallel or square to it, or \
            clearly off each",
    size: "axis tilt or offset",
    ..PAIR_COAXIAL
};

/// The cone × torus axis pose, as [`PAIR_COAXIAL`].
const CONE_TORUS_AXIS: SizedDecision = SizedDecision {
    lever: "move the cone's axis onto the torus's, or clearly off it",
    size: "axis tilt or offset",
    ..PAIR_COAXIAL
};

/// The cone's apex against the torus (`ConeTorusRead::ApexOnTorus`,
/// `ConeTorusRead::ApexForm`), as [`PAIR_COAXIAL`].
const CONE_TORUS_APEX: SizedDecision = SizedDecision {
    lever: "move the cone's apex clearly off the torus, or turn the cone so no ruling lies in \
            the torus's tangent plane at its apex",
    size: "apex offset",
    ..PAIR_COAXIAL
};

/// A cone pair's pose (`kc_*`), as [`PAIR_COAXIAL`].
const CONE_RULED_POSE: SizedDecision = SizedDecision {
    lever: "move the cone's apex clearly on or off the other surface, and its axis clearly \
            onto or off the other's",
    size: "apex or axis offset",
    ..PAIR_COAXIAL
};

/// The cone's convention `0 < α < π/2` (`ConeTorusRead::ApertureSin`,
/// `ConeTorusRead::ApertureCos`), as [`PAIR_COAXIAL`].
const CONE_APERTURE: SizedDecision = SizedDecision {
    lever: "open or close the cone so its half-angle lies clearly inside 0 < α < π/2",
    size: "half-angle",
    ..PAIR_COAXIAL
};

/// The torus × torus axis pose, as [`PAIR_COAXIAL`].
const TORUS_TORUS_AXIS: SizedDecision = SizedDecision {
    lever: "turn or move one torus's axis onto the other's or parallel to it, or clearly off \
            both",
    size: "axis tilt or offset",
    ..PAIR_COAXIAL
};

/// `surface`, the door's `operand`, refused when one of its stored data
/// is not a finite number ([`SsiError::OperandNotFinite`]): an analytic
/// kind's fields, or a spline's control points ([`finite_net`]).
fn finite_operand(operand: &'static str, surface: &Surface<f64>) -> Result<(), SsiError> {
    let data = match surface.data() {
        geom::SurfaceData::Analytic(data) => data,
        geom::SurfaceData::Nurbs(net) => return finite_net(operand, net),
        geom::SurfaceData::Approx(_) => return Ok(()),
    };
    match data
        .into_iter()
        .find(|(_, value)| !value.scalars().all(f64::is_finite))
    {
        Some((datum, _)) => Err(SsiError::OperandNotFinite {
            operand,
            datum: OperandDatum::Field(datum),
        }),
        None => Ok(()),
    }
}

/// [`finite_operand`] for a spline operand a door takes as a net: its
/// first control point that is not finite. Its weights are the
/// constructor's to refuse.
fn finite_net(operand: &'static str, net: &NurbsSurface<f64>) -> Result<(), SsiError> {
    match net
        .control()
        .iter()
        .position(|p| !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite()))
    {
        Some(index) => Err(SsiError::OperandNotFinite {
            operand,
            datum: OperandDatum::ControlPoint(index),
        }),
        None => Ok(()),
    }
}

/// **cylinder × sphere** — the ℝ³ implicit-pair arm (2×3 SVD, module
/// docs). Shape (iv)'s planted small loop lives here.
///
/// The pair's pose is decided first, once, by the section value's own
/// reading ([`crate::CylinderSpherePose::decide`]); past it, this door
/// seeds and accounts the caller's slab by the 3-D cell sweeps
/// ([`implicit_pair_r3`]). No production path reads it: the section
/// value counts this pair on its ruling sweep and marches from the
/// count's witnesses. It is the generic ℝ³ implicit-pair door's test
/// vehicle, a caller's slab cutting the section as the value's ball
/// never does.
///
/// # Errors
///
/// Any [`SsiError`]; in particular
/// [`SsiError::ExhaustivenessInconclusive`] when the domain cannot be
/// proved exhausted at the floor, [`SsiError::PairTangent`] when the
/// pose is tangent, [`SsiError::TransversalityBand`] when a march
/// meets a near-tangent crossing, and [`SsiError::OperandNotFinite`] for
/// an operand that is not finite.
pub fn cylinder_sphere_ssi(
    a: &Surface<f64>,
    b: &Surface<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    let wrong = || SsiError::WrongLane {
        expected: "a cylinder and a sphere in ℝ³ on their implicit pair",
    };
    if !matches!(
        (a, b),
        (Surface::Cylinder { .. }, Surface::Sphere { .. })
            | (Surface::Sphere { .. }, Surface::Cylinder { .. })
    ) {
        return Err(wrong());
    }
    let (sphere, cyl) = match (a, b) {
        (Surface::Sphere { .. }, _) => (a, b),
        _ => (b, a),
    };
    checked([("sphere", sphere), ("cylinder", cyl)], domain)?;
    let pose = crate::CylinderSpherePose::decide(a, b, band)
        .ok_or_else(wrong)?
        .map_err(SsiError::of_pose)?;
    past_the_gap(
        TangentPair::CylinderSphere,
        pose.operands(),
        pose.tangency(),
        domain,
        band,
    )
}

/// **The ℝ³ march of a decided cylinder × sphere pose**, from the
/// `seeds` its ruling sweep states (the counted loops' witnesses), over
/// `domain`, the cube about the sphere's ball. No seeding or accounting
/// sweep runs: the pose counted the section, the sphere's ball holds
/// every loop of it, and the carry matches these branches one to one to
/// the count's witnesses, each on a closed branch. The section value
/// marches only a transverse pose, so a tangent pose here is the
/// caller's defect.
///
/// Where debug assertions are on the count is re-derived by the ruling
/// angle's coverage ([`crate::pair_section::ruling::coverage`]).
///
/// # Errors
///
/// [`march_seeds`]'s; [`SsiError::WrongLane`] for a tangent pose.
pub(crate) fn march_cylinder_sphere(
    pose: &crate::CylinderSpherePose<f64>,
    seeds: &[Point3<f64>],
    domain: SsiDomain,
    band: Band,
) -> Result<Vec<SsiBranch>, SsiError> {
    let (a, b) = pose.operands();
    checked(
        [("sphere", pose.sphere()), ("cylinder", pose.cylinder())],
        domain,
    )?;
    if pose.tangency().is_some() {
        return Err(SsiError::WrongLane {
            expected: "a transverse cylinder × sphere pair, whose tangent poses are never marched",
        });
    }
    let tol = MarchTol::of(band);
    let (branches, tubes) = march_seeds(a, b, seeds, &march::SlabExit, domain, tol, band)?;
    // DESIGN's error taxonomy, row 5, as for two cylinders
    // ([`march_cylinder_cylinder`]). No meeting lies outside the sphere's
    // ball, so every cell's meetings must lie in a found branch's tube.
    //
    // **Calibration** (2026-11-04): over the ten carries of
    // `pair_section::wiring::the_cylinder_sphere_coverage_keeps_its_headroom`
    // (one loop, two, a centre on the wall, a turned wall; both orders),
    // every coverage closed by its 3rd halving of the first cut's 64 cells
    // and within 98 cells, at ε 1e-6, 1e-9 and 1e-12, against
    // `COVERAGE_DEPTH`'s 30 halvings and `COVERAGE_CELLS`'s 2¹⁸; that row
    // guards the headroom.
    #[cfg(debug_assertions)]
    {
        let covered = crate::pair_section::ruling::coverage(
            pose.cylinder(),
            pose.sphere(),
            pose.ball(),
            &tubes,
        );
        debug_assert!(
            !matches!(
                covered,
                Err(crate::pair_section::ruling::Uncovered::Missed(_))
            ),
            "the ruling angle's cell {covered:?} holds a meeting with the sphere in no found \
             branch's tube: the count missed a loop, or a tube is not its branch's"
        );
    }
    #[cfg(not(debug_assertions))]
    let _ = tubes;
    Ok(branches)
}

/// **sphere × torus** — the ℝ³ implicit-pair arm, as
/// [`cylinder_sphere_ssi`]: the same seeds, march, certificate and
/// accounting, the torus read through its quartic
/// (`ssi::enclose`'s and `ssi::certify`'s torus arms).
///
/// # Errors
///
/// As [`cylinder_sphere_ssi`], the pair's tangency being
/// [`TangentPair::SphereTorus`]'s.
pub fn sphere_torus_ssi(
    a: &Surface<f64>,
    b: &Surface<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    let wrong = || SsiError::WrongLane {
        expected: "a sphere and a torus in ℝ³ on their implicit pair",
    };
    let (sphere, torus) = match (a, b) {
        (Surface::Sphere { .. }, Surface::Torus { .. }) => (a, b),
        (Surface::Torus { .. }, Surface::Sphere { .. }) => (b, a),
        _ => return Err(wrong()),
    };
    checked([("sphere", sphere), ("torus", torus)], domain)?;
    let pose = crate::SphereTorusPose::decide(a, b, band)
        .ok_or_else(wrong)?
        .map_err(|e| SsiError::of_torus_pose(TorusPair::SphereTorus, e))?;
    past_the_gap(
        TangentPair::SphereTorus,
        pose.operands(),
        pose.tangency(),
        domain,
        band,
    )
}

/// **The ℝ³ march of a decided sphere × torus pose** over `domain`, in
/// the order the pose was asked of: only past a transverse gap, a
/// tangent pose refusing before any rung ([`SsiError::PairTangent`]).
///
/// # Errors
///
/// [`sphere_torus_ssi`]'s, but the pose's own.
pub fn march_sphere_torus(
    pose: &crate::SphereTorusPose<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    checked([("sphere", pose.sphere()), ("torus", pose.torus())], domain)?;
    past_the_gap(
        TangentPair::SphereTorus,
        pose.operands(),
        pose.tangency(),
        domain,
        band,
    )
}

/// **cylinder × torus** — the ℝ³ implicit-pair arm, as
/// [`sphere_torus_ssi`]: the pose decided once
/// ([`crate::CylinderTorusPose::decide`]), its critical gap the only
/// tangency decision, and the march past a transverse gap
/// ([`march_cylinder_torus`]).
///
/// # Errors
///
/// As [`sphere_torus_ssi`], the pair's tangency being
/// [`TangentPair::CylinderTorus`]'s.
pub fn cylinder_torus_ssi(
    a: &Surface<f64>,
    b: &Surface<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    let wrong = || SsiError::WrongLane {
        expected: "a cylinder and a torus in ℝ³ on their implicit pair",
    };
    let (cylinder, torus) = match (a, b) {
        (Surface::Cylinder { .. }, Surface::Torus { .. }) => (a, b),
        (Surface::Torus { .. }, Surface::Cylinder { .. }) => (b, a),
        _ => return Err(wrong()),
    };
    checked([("cylinder", cylinder), ("torus", torus)], domain)?;
    let pose = crate::CylinderTorusPose::decide(a, b, band)
        .ok_or_else(wrong)?
        .map_err(|e| SsiError::of_torus_pose(TorusPair::CylinderTorus, e))?;
    past_the_gap(
        TangentPair::CylinderTorus,
        pose.operands(),
        pose.tangency(),
        domain,
        band,
    )
}

/// **The ℝ³ march of a decided cylinder × torus pose** over `domain`,
/// in the order the pose was asked of: only past a transverse gap, a
/// tangent pose refusing before any rung ([`SsiError::PairTangent`]).
///
/// # Errors
///
/// [`cylinder_torus_ssi`]'s, but the pose's own.
pub fn march_cylinder_torus(
    pose: &crate::CylinderTorusPose<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    checked(
        [("cylinder", pose.cylinder()), ("torus", pose.torus())],
        domain,
    )?;
    past_the_gap(
        TangentPair::CylinderTorus,
        pose.operands(),
        pose.tangency(),
        domain,
        band,
    )
}

/// The plane × torus march's lane, as its wrong-lane refusal names it.
const PLANE_TORUS_LANE: &str = "a plane tilted against a torus's axis in ℝ³ on their implicit pair";

/// **plane × torus** — the ℝ³ implicit-pair arm, as
/// [`sphere_torus_ssi`]: the pose decided once
/// ([`crate::PlaneTorusPose::decide`]), a plane the closed form serves
/// refused as the wrong lane, the closed-form critical gap the only
/// tangency decision, and the march past a transverse gap over the
/// torus's ball ([`march_plane_torus`]).
///
/// # Errors
///
/// As [`sphere_torus_ssi`], the pair's tangency being
/// [`TangentPair::PlaneTorus`]'s; a plane holding the torus's axis,
/// square to it or parallel to it short of the inner equator refuses
/// [`SsiError::WrongLane`], the closed form's pose.
pub fn plane_torus_ssi(
    a: &Surface<f64>,
    b: &Surface<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    let wrong = || SsiError::WrongLane {
        expected: PLANE_TORUS_LANE,
    };
    let pose = crate::PlaneTorusPose::decide(a, b, band)
        .ok_or_else(wrong)?
        .map_err(|e| SsiError::of_torus_pose(TorusPair::PlaneTorus, e))?;
    march_plane_torus(&pose, domain, band)
}

/// **The ℝ³ march of a decided plane × torus pose** over `domain`, in
/// the order the pose was asked of: only a tilted pose, and only past a
/// transverse gap, a tangent pose refusing before any rung
/// ([`SsiError::PairTangent`]).
///
/// # Errors
///
/// [`plane_torus_ssi`]'s, but the pose's own.
pub fn march_plane_torus(
    pose: &crate::PlaneTorusPose<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    if matches!(pose.stance(), crate::PtStance::Closed) {
        return Err(SsiError::WrongLane {
            expected: PLANE_TORUS_LANE,
        });
    }
    checked([("plane", pose.plane()), ("torus", pose.torus())], domain)?;
    past_the_gap(
        TangentPair::PlaneTorus,
        pose.operands(),
        pose.tangency(),
        domain,
        band,
    )
}

/// **torus × torus** — the ℝ³ implicit-pair arm, as
/// [`sphere_torus_ssi`]: the pose decided once
/// ([`crate::TorusTorusPose::decide`]), two tori decided one refused
/// before any gap, the critical gap the only tangency decision, and the
/// march past a transverse gap ([`march_torus_torus`]).
///
/// # Errors
///
/// As [`sphere_torus_ssi`], the pair's tangency being
/// [`TangentPair::TorusTorus`]'s; two tori decided one refuse
/// [`SsiError::WrongLane`], since a coincidence is no section.
pub fn torus_torus_ssi(
    a: &Surface<f64>,
    b: &Surface<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    let wrong = || SsiError::WrongLane {
        expected: "two tori in ℝ³ on their implicit pair",
    };
    if !matches!((a, b), (Surface::Torus { .. }, Surface::Torus { .. })) {
        return Err(wrong());
    }
    checked([("first torus", a), ("second torus", b)], domain)?;
    let pose = crate::TorusTorusPose::decide(a, b, band)
        .ok_or_else(wrong)?
        .map_err(|e| SsiError::of_torus_pose(TorusPair::TorusTorus, e))?;
    past_the_gap(
        TangentPair::TorusTorus,
        pose.operands(),
        pose.tangency(),
        domain,
        band,
    )
}

/// **The ℝ³ march of a decided torus × torus pose** over `domain`, in
/// the order the pose was asked of: only past a transverse gap, a
/// tangent pose refusing before any rung ([`SsiError::PairTangent`]).
///
/// # Errors
///
/// [`torus_torus_ssi`]'s, but the pose's own.
pub fn march_torus_torus(
    pose: &crate::TorusTorusPose<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    let (a, b) = pose.operands();
    checked([("first torus", a), ("second torus", b)], domain)?;
    past_the_gap(
        TangentPair::TorusTorus,
        (a, b),
        pose.tangency(),
        domain,
        band,
    )
}

/// **The ℝ³ march of an elliptic cylinder against a sphere or a torus** over
/// `domain`, the cube about the bounded side's ball, in the order the pose was
/// asked of. No reading decides a tangency ahead of it, so a pair that touches
/// refuses here, by the cells the accounting cannot settle.
///
/// # Errors
///
/// The door's checks, and [`implicit_pair_r3`]'s.
pub(crate) fn march_elliptic(
    pose: &crate::EllipticMarchedPose<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    let (a, b) = pose.operands();
    checked([("first operand", a), ("second operand", b)], domain)?;
    implicit_pair_r3(a, b, domain, band)
}

/// **cone × torus** — the ℝ³ implicit-pair arm, as
/// [`sphere_torus_ssi`]: the pose decided once
/// ([`crate::ConeTorusPose::decide`]), the cone read as the double cone
/// through its elevation, and the march past a transverse gap
/// ([`march_cone_torus`]).
///
/// # Errors
///
/// As [`sphere_torus_ssi`], the pair's tangency being
/// [`TangentPair::ConeTorus`]'s; a cone at an end of its convention refuses
/// [`SsiError::DegenerateCone`]; [`march_cone_torus`]'s for the poses it
/// does not march.
pub fn cone_torus_ssi(
    a: &Surface<f64>,
    b: &Surface<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    let wrong = || SsiError::WrongLane {
        expected: "a cone and a torus in ℝ³ on their implicit pair",
    };
    let (cone, torus) = match (a, b) {
        (Surface::Cone(_), Surface::Torus { .. }) => (a, b),
        (Surface::Torus { .. }, Surface::Cone(_)) => (b, a),
        _ => return Err(wrong()),
    };
    checked([("cone", cone), ("torus", torus)], domain)?;
    let pose = crate::ConeTorusPose::decide(a, b, band)
        .ok_or_else(wrong)?
        .map_err(SsiError::of_cone_torus_pose)?;
    march_decided_cone_torus(&pose, domain, band)
}

/// **The ℝ³ march of a decided cone × torus pose** over `domain`, in the
/// order the pose was asked of: only past a transverse gap, a tangent
/// pose refusing before any rung ([`SsiError::PairTangent`]).
///
/// # Errors
///
/// [`cone_torus_ssi`]'s, but the pose's own; [`SsiError::WrongLane`] for
/// a coaxial pose, the closed form's ([`crate::cone_torus_section`]);
/// [`SsiError::UnsupportedCertificate`] for an apex on the torus, a
/// node or a touch, which the pose classifies and no sweep counts arcs
/// through for the march to end at.
pub fn march_cone_torus(
    pose: &crate::ConeTorusPose<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    checked([("cone", pose.cone()), ("torus", pose.torus())], domain)?;
    march_decided_cone_torus(pose, domain, band)
}

/// [`march_cone_torus`] past the door's own checks: the pose's
/// [`crate::ConeTorusPose::unmarched`] refused, else the march past the
/// gap.
fn march_decided_cone_torus(
    pose: &crate::ConeTorusPose<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    use crate::pair_section::cone_torus::Unmarched;
    match pose.unmarched() {
        Some(Unmarched::Coaxial(expected)) => Err(SsiError::WrongLane { expected }),
        Some(Unmarched::Apex(what)) => Err(SsiError::UnsupportedCertificate { what }),
        None => past_the_gap(
            TangentPair::ConeTorus,
            pose.operands(),
            pose.tangency(),
            domain,
            band,
        ),
    }
}

/// **A cone against an oblique cylinder, another cone or a sphere** —
/// the ℝ³ implicit-pair arm, as [`sphere_torus_ssi`]: the pose decided
/// once ([`crate::pair_section::ConeRuledPose`], over `region` for a cylinder or
/// cone partner, which the caller holds as the operation's, the sphere's
/// own ball for a sphere), its
/// section classified to read the tangency (the sphere's closed form, or
/// the ruling sweep's double root), and the march over `domain` past a
/// transverse pose whose apex is clear of the partner. No production
/// path reads it: the section value marches the pair from its count's
/// witnesses ([`march_cone_ruled`]). It is the generic door's test
/// vehicle for the pair.
///
/// # Errors
///
/// As [`sphere_torus_ssi`], the pair's tangency being
/// [`TangentPair::ConeRuled`]'s; a coaxial or common-apex pose, the
/// closed forms', is [`SsiError::WrongLane`]; an apex on the partner (a
/// node or a touch) or a pose pinched there or along a generator,
/// [`SsiError::UnsupportedCertificate`]; a cone at an end
/// of its convention, [`SsiError::DegenerateCone`].
pub fn cone_ruled_ssi(
    a: &Surface<f64>,
    b: &Surface<f64>,
    region: crate::ExtentBall<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    use crate::pair_section::{ConeRead, ConeRuledPose, ConeStance};
    let wrong = || SsiError::WrongLane {
        expected: "a cone against a cylinder, a cone or a sphere in ℝ³ on their implicit pair",
    };
    checked([("first operand", a), ("second operand", b)], domain)?;
    let read = ConeRuledPose::decide(a, b, region, band)
        .or_else(|| ConeRuledPose::decide_sphere(a, b, band))
        .ok_or_else(wrong)?
        .map_err(SsiError::of_cone_section)?;
    let ConeRead::Pose(pose) = read else {
        return Err(SsiError::WrongLane {
            expected: "a cone pair off the closed forms: a sphere off the cone's axis, two \
                       cones of distinct apexes and not of one aperture on parallel axes",
        });
    };
    if !matches!(pose.stance(), ConeStance::Sheets) {
        return Err(SsiError::UnsupportedCertificate {
            what: "the cone's apex lies on the other surface, a node or an isolated point of \
                   the section, which this door marches without the count's witnesses and so \
                   does not end a branch at",
        });
    }
    // A sphere's tangency is the pose's own, decided before any sweep;
    // a cylinder's or a cone's is the sweep's.
    let tangency = match pose.tangency() {
        Some(zero) => Some(zero),
        None => crate::pair_section::cones::cone_ruled(pose.clone(), band)
            .map_err(SsiError::of_cone_section)?
            .tangency(),
    };
    past_the_gap(
        TangentPair::ConeRuled,
        pose.operands(),
        tangency,
        domain,
        band,
    )
}

/// **The ℝ³ march of a decided cone pair's pose** (a cone against a
/// cylinder, a cone or a sphere), from the `seeds` its ruling sweep states
/// (the counted components' witnesses), over `domain`: each branch ends
/// at the region the sweep cut the section by
/// ([`crate::pair_section::ConeRuledPose::region`]) for a cylinder or cone partner, and
/// closes inside a sphere's own ball; where the pose was read over a cover,
/// at the cover's window along the ruled cone's axis too, which cut the
/// sweep with the ball (`ConeRuledPose::window`, [`march::BallExit`],
/// [`march::WindowExit`]). No seeding or accounting sweep runs:
/// the pose counted the section, and the carry matches these branches one
/// to one to the count's cut ends and witnesses. Where the apex is a node
/// of the section ([`ConeStance::Node`](crate::pair_section::ConeStance)),
/// each branch through it ends at the apex's cube ([`march::NodeExit`],
/// the node of index 0, as the section lists it): the apex is the node's
/// closed form, where the cone's gradient has no value and no Krawczyk
/// zero of `∇φ` could stand. Where the sweep decided crossing tangencies,
/// `nodes` the points the section lists them at, each branch through one
/// ends at a cube about the tangency system's zero the Krawczyk operator
/// proves alone and a node about that point ([`crossing_cube`]), the
/// node of its index among `nodes`. The section value marches only a
/// transverse pose or one whose tangencies are crossings (`tangency` the
/// section's, a touch classified and never carried), so anything else
/// here is the caller's defect.
///
/// In a debug build the count is held against the ruling angle's coverage
/// ([`coverage_of_either`](crate::pair_section::ruling::coverage_of_either),
/// over the window too where there is one), which panics on a meeting
/// proved in no branch's tube. A coverage that runs out of cells or
/// halvings on both walls says nothing, so it checks the sections it
/// closes on and no other.
///
/// # Errors
///
/// [`march_seeds`]'s; [`crossing_cube`]'s for a crossing no cube about
/// its listed point reads a node; [`SsiError::WrongLane`] for a
/// tangent pose with no crossing listed, or one whose apex touches the
/// partner.
pub(crate) fn march_cone_ruled(
    pose: &crate::pair_section::ConeRuledPose<f64>,
    (tangency, nodes): (Option<crate::ZeroVerdict>, &[Point3<f64>]),
    seeds: &[Point3<f64>],
    domain: SsiDomain,
    band: Band,
) -> Result<Vec<SsiBranch>, SsiError> {
    let (a, b) = pose.operands();
    checked([("first operand", a), ("second operand", b)], domain)?;
    let wrong = SsiError::WrongLane {
        expected: "a transverse cone pair, or one whose tangencies are crossings the section \
                   lists, whose touching poses are never marched",
    };
    let tol = MarchTol::of(band);
    let ruled = match pose.ruled_side() {
        crate::PairSide::First => (a, b),
        crate::PairSide::Second => (b, a),
    };
    let half = march::node_cube_half(tol.meters(), domain.extent);
    let cube = |point| march::NodeCube::at(point, half, band, domain.extent);
    let listed = !nodes.is_empty();
    let nodes: Vec<march::NodeCube> = match (pose.stance(), tangency.is_some(), listed) {
        (crate::pair_section::ConeStance::Touch { .. }, ..) => return Err(wrong),
        // The apex's seeds are guarded at the march's own cube only: at
        // the certificate's widest, two apex rows at ε 1e-6 refuse their
        // seeds (work/sectcone/an-apex-nodes-seeds-are-guarded-at-the-marchs-cube-only.md).
        (crate::pair_section::ConeStance::Node { .. }, false, _) => vec![march::NodeCube::bare(
            enclose::cone_apex(ruled.0).ok_or(wrong)?,
            half,
        )],
        (crate::pair_section::ConeStance::Sheets, false, false) => Vec::new(),
        // An apex the sweep's domain excludes ends no arc: `Clear` is
        // decided only where the ball or the cover's window along the axis
        // excludes the apex (`Over::excludes_apex`), the measure the sweep,
        // this march and the coverage below are cut by, so the sheet's
        // passes through it lie outside the domain, and none is listed.
        (crate::pair_section::ConeStance::Clear, false, false) => Vec::new(),
        (crate::pair_section::ConeStance::Sheets, true, true) => nodes
            .iter()
            .enumerate()
            .map(|(k, &listed)| Ok(cube(crossing_cube((a, b), (k, listed), half, band)?)))
            .collect::<Result<_, SsiError>>()?,
        // An apex node beside a decided tangency: the section reads the
        // tangency of the apex's pose alone.
        (crate::pair_section::ConeStance::Node { .. }, true, _)
        // A tangency with no crossing listed is a touch, never marched;
        // crossings listed with no tangency decided are no section's.
        | (crate::pair_section::ConeStance::Sheets, true, false)
        | (crate::pair_section::ConeStance::Sheets, false, true)
        | (crate::pair_section::ConeStance::Clear, ..) => return Err(wrong),
    };
    // The window the sweep was cut by with its ball, where the pose was
    // read over a cover: the march ends there too.
    let window = pose.window();
    let window_cut = window;
    let window = window.filter(|_| !crate::lane_mutant("march-no-window"));
    let (branches, tubes, ball) = match (pose.sphere(), window) {
        (Some(sphere), None) => {
            let ball = crate::pair_section::side_ball(sphere);
            let exit = march::NodeExit {
                inner: &march::SlabExit,
                nodes: &nodes,
            };
            let (br, tu) = march_seeds(a, b, seeds, &exit, domain, tol, band)?;
            (br, tu, ball)
        }
        (Some(sphere), Some(window)) => {
            let ball = crate::pair_section::side_ball(sphere);
            let exit = march::WindowExit { window };
            let exit = march::NodeExit {
                inner: &exit,
                nodes: &nodes,
            };
            let (br, tu) = march_seeds(a, b, seeds, &exit, domain, tol, band)?;
            (br, tu, ball)
        }
        (None, _) => {
            let ball = pose.region();
            let exit = march::BallExit {
                center: ball.center(),
                radius: ball.radius(),
                window,
            };
            let exit = march::NodeExit {
                inner: &exit,
                nodes: &nodes,
            };
            let (br, tu) = march_seeds(a, b, seeds, &exit, domain, tol, band)?;
            (br, tu, ball)
        }
    };
    // DESIGN's error taxonomy, row 5, as for two cylinders
    // ([`march_cylinder_cylinder`]): every cell's meetings inside the
    // ball the march ends at lie in a found branch's tube.
    #[cfg(debug_assertions)]
    {
        let covered = crate::pair_section::ruling::coverage_of_either_within(
            ruled,
            ball,
            window_cut.filter(|_| !crate::lane_mutant("coverage-no-window")),
            &tubes,
        );
        debug_assert!(
            !matches!(
                covered,
                Err(crate::pair_section::ruling::Uncovered::Missed(_))
            ),
            "the ruling angle's cell {covered:?} holds a meeting inside the ball the march ends \
             at and in no found branch's tube: the count missed a component, or a tube is not \
             its branch's"
        );
    }
    #[cfg(not(debug_assertions))]
    let _ = (tubes, ball, ruled, window, window_cut);
    Ok(branches)
}

/// **The point a march ends a crossing tangency's arcs at** (C2's node
/// end), the node of index `node` among the section's, listed at
/// `listed`: the middle of the box the tangency system's zero is
/// contracted to where the Krawczyk operator proves it alone, on the
/// partner and a node, in a cube about `listed`
/// ([`crossing::tangency_in`]): `half` first, then each half of the last
/// down to [`node::NODE_END_SEED`] escalations of the band, the reach a
/// certificate seeds its own reading at. The listed point is a closed
/// form that no box claims alone, so the arcs end at the zero's own
/// point, which the certificate reads again about the carrier's end, in a
/// cube of half-width `half` about it.
///
/// # Errors
///
/// [`SsiError::NodeTouches`] where a cube reads the tangency a touch,
/// and [`SsiError::NodeUnisolated`] where none reads it a node, naming
/// what the narrowest read.
fn crossing_cube(
    (a, b): (&Surface<f64>, &Surface<f64>),
    (node, listed): (usize, Point3<f64>),
    half: f64,
    band: Band,
) -> Result<Point3<f64>, SsiError> {
    let seed = node::NODE_END_SEED * band.escalate();
    let about = Box3::between(listed, listed);
    let mut reach = half;
    let mut reading = crossing::CrossingRefusal::NotIsolated;
    while reach >= seed {
        match crossing::tangency_in(a, b, about.pad(reach), band) {
            crossing::Reading::Node(zero) => return Ok(zero.center()),
            crossing::Reading::Touch => return Err(SsiError::NodeTouches { node, half: reach }),
            crossing::Reading::Refused(why) => reading = why,
        }
        reach *= 0.5;
    }
    Err(SsiError::NodeUnisolated {
        node,
        half,
        reading,
    })
}

/// **The ℝ³ march of a decided cylinder × cylinder pose**, from the
/// `seeds` its ruling sweep states (the counted components' witnesses),
/// each branch ending at the ball the sweep cut the section by
/// ([`crate::CylinderCylinderPose::region`]) inside `domain`, that ball's
/// cube. No seeding or accounting sweep runs: the pose counted the
/// section, and the carry matches these branches one to one to the
/// count's cut ends and witnesses. The section value marches only a
/// transverse pose; a tangent one's components are its closed forms or
/// refuse before any march, so a tangent pose here is the caller's
/// defect.
///
/// In a debug build the count is held against the ruling angle's coverage
/// ([`coverage_of_either`](crate::pair_section::ruling::coverage_of_either)),
/// which panics on a meeting proved in no branch's tube. A coverage that runs
/// out of cells or halvings on both walls says nothing, so it checks the
/// sections it closes on and no other.
///
/// # Errors
///
/// [`march_seeds`]'s; [`SsiError::WrongLane`] for a tangent pose.
pub(crate) fn march_cylinder_cylinder(
    pose: &crate::CylinderCylinderPose<f64>,
    seeds: &[Point3<f64>],
    domain: SsiDomain,
    band: Band,
) -> Result<Vec<SsiBranch>, SsiError> {
    let (a, b) = pose.operands();
    checked([("cylinder", a), ("cylinder", b)], domain)?;
    if pose.tangency().is_some() {
        return Err(SsiError::WrongLane {
            expected: "a transverse cylinder pair, whose tangent poses are never marched",
        });
    }
    let ball = pose.region();
    let exit = march::BallExit {
        center: ball.center(),
        radius: ball.radius(),
        window: None,
    };
    let tol = MarchTol::of(band);
    let (branches, tubes) = march_seeds(a, b, seeds, &exit, domain, tol, band)?;
    // DESIGN's error taxonomy, row 5: a re-derivation, so it runs only
    // where debug assertions are on, and its absence changes nothing the
    // section answers. The workspace's release profile keeps them on
    // (`Cargo.toml`, `[profile.release]`) until the pre-publish revert,
    // so until then it runs in release builds too.
    //
    // **Its room**: a drill of 0.15 of a wall's half thickness along its flat,
    // the wall 8 times as wide as thick, closes within a sixty-fourth of
    // `COVERAGE_CELLS`, as
    // `a_thin_drill_through_a_wide_wall_is_covered_on_the_drill` holds it to.
    // That is on the narrower wall's rulings, which
    // `coverage_of_either` reads first; the wide wall's run out of
    // `COVERAGE_CELLS_PER_BOX`. Coverage converges once a cell's meetings fit a
    // tube box, so the depth grows with the log of the section's length over
    // its tube radius. A walk that stops short on both walls asserts
    // nothing; a firing one is a meeting proved in no tube: a component the
    // count did not list, or a branch whose tube box the march's certificate
    // did not hold.
    #[cfg(debug_assertions)]
    {
        let covered = crate::pair_section::ruling::coverage_of_either((a, b), ball, &tubes);
        debug_assert!(
            !matches!(
                covered,
                Err(crate::pair_section::ruling::Uncovered::Missed(_))
            ),
            "the ruling angle's cell {covered:?} holds a meeting inside the ball the march ends \
             at and in no found branch's tube: the count missed a component, or a tube is not \
             its branch's"
        );
    }
    #[cfg(not(debug_assertions))]
    let _ = tubes;
    Ok(branches)
}

/// **The door's own checks**: the operands, by name, shown finite and
/// the domain usable, before any pose or rung reads them.
fn checked(named: [(&'static str, &Surface<f64>); 2], domain: SsiDomain) -> Result<(), SsiError> {
    for (name, operand) in named {
        finite_operand(name, operand)?;
    }
    domain.check()
}

/// **A decided pose's march**, every door's, past [`checked`]: a pose
/// whose gap decided a tangency refused before any rung, as `pair`'s
/// [`SsiError::PairTangent`]; then [`implicit_pair_r3`] on `operands`,
/// in the order the pose was asked of.
fn past_the_gap(
    pair: TangentPair,
    (a, b): (&Surface<f64>, &Surface<f64>),
    tangency: Option<crate::ZeroVerdict>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    if let Some(zero) = tangency {
        return Err(SsiError::PairTangent {
            pair,
            verdict: Refused::Zero(crate::recourse::Classified {
                margin: zero.margin,
                band,
                predicate: zero.decision.name(),
            }),
        });
    }
    implicit_pair_r3(a, b, domain, band)
}

/// The ℝ³ implicit-pair arm past its pair's own gate and tangency
/// decision: seeds, march, fit and certificate per branch, then the
/// accounting over their tubes.
fn implicit_pair_r3(
    a: &Surface<f64>,
    b: &Surface<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    let slab = domain.slab();
    // Both floors and the march's tolerance are minted over the slab
    // before any sweep or march runs, the proof obligation's first.
    // The march settles to what the slab's coordinates resolve.
    SweepFloor::r3(slab, domain.floor(band), FloorKind::Accounting)?;
    let seed_floor = SweepFloor::r3(slab, domain.seed_floor(), FloorKind::Seeding)?;
    let tol = MarchTol::of(band);

    // ---- seeds: the subdivision, asked for its seeding duty ----
    let seeds = exhaust::seed_r3(a, b, seed_floor)?;
    let seed_count = seeds.len() as u32;

    let (branches, _) = march_seeds(a, b, &seeds, &march::SlabExit, domain, tol, band)?;

    // ---- accounting: the same subdivision, asked for its proof duty. ----
    let exhaustiveness = accounted_r3(&branches, (a, b), domain, band)?;
    Ok(SsiOutcome {
        branches,
        boundary: Vec::new(),
        exhaustiveness,
        seeds: seed_count,
    })
}

/// **The ℝ³ accounting of `branches` over their tubes**. No branch means
/// nothing was found, so nothing is proved.
///
/// A refusal for cells no tube holds is answered by wider tubes, each
/// branch's the widest limb 3 proves of it
/// ([`LocusCertificate::wider_tube`]), and not by shorter spans: a box
/// is a span's hull and the tube's radius about it, so shorter spans of a
/// radius make thinner boxes, and leave more cells outside them.
///
/// # Errors
///
/// [`exhaust::account_r3`]'s, over the wider tubes.
fn accounted_r3(
    branches: &[SsiBranch],
    pair: (&Surface<f64>, &Surface<f64>),
    domain: SsiDomain,
    band: Band,
) -> Result<Exhaustiveness, SsiError> {
    let floor = SweepFloor::r3(domain.slab(), domain.floor(band), FloorKind::Accounting)?;
    let account = |tube: &dyn Fn(&SsiBranch) -> Vec<Box3>| {
        let tubes: Vec<Box3> = branches.iter().flat_map(tube).collect();
        exhaust::account_r3(pair.0, pair.1, &tubes, floor)
    };
    let certified = |branch: &SsiBranch| branch_tubes(branch, pair);
    match account(&certified) {
        Err(e) if e.unaccounted() && !branches.is_empty() => {
            account(&|b| b.locus().wider_tube().unwrap_or_else(|| certified(b)))
        }
        read => read,
    }
}

/// **A marched section's `branches`, those `which` names on shorter
/// spans**, for a reader past their certificates that refused them, or
/// none where no span of theirs is left to halve. A section its march
/// `swept` is accounted again over the new tubes; one its pose counted is
/// matched to that count again by the caller.
///
/// # Errors
///
/// [`accounted_r3`]'s.
pub(crate) fn finer_marched(
    mut branches: Vec<SsiBranch>,
    which: impl Fn(usize) -> bool,
    pair: (&Surface<f64>, &Surface<f64>),
    (domain, swept): (SsiDomain, bool),
    band: Band,
) -> Result<Option<Vec<SsiBranch>>, SsiError> {
    if !finer_r3(&mut branches, which, pair, domain, band) {
        return Ok(None);
    }
    if swept {
        accounted_r3(&branches, pair, domain, band)?;
    }
    Ok(Some(branches))
}

/// The ℝ³ march's context over `domain`.
fn march_context(domain: SsiDomain, tol: MarchTol) -> MarchContext<3> {
    let slab = domain.slab();
    MarchContext::<3> {
        domain: [slab.x, slab.y, slab.z].map(|i| [certified_lo(i), certified_hi(i)]),
        extent: domain.extent,
        tol,
        max_steps: SSI_MAX_STEPS,
        spent: Default::default(),
    }
}

/// **The branches `which` names on spans half as long**, where their
/// samples hold two gaps each and the finer carrier certifies; whether any
/// was halved.
fn finer_r3(
    branches: &mut [SsiBranch],
    which: impl Fn(usize) -> bool,
    (a, b): (&Surface<f64>, &Surface<f64>),
    domain: SsiDomain,
    band: Band,
) -> bool {
    let sys = ImplicitPairR3 { a, b };
    let ctx = march_context(domain, MarchTol::of(band));
    let mut any = false;
    for (i, branch) in branches.iter_mut().enumerate() {
        let Some(kept) = branch.finer.clone().filter(|_| which(i)) else {
            continue;
        };
        let end = branch.end;
        let finer = finished_r3(end, (a, b), &domain, &ctx, band, |certify| {
            refine::refine_finer(&sys, (&kept, end), &ctx, band, certify)
        });
        if let Ok(finer) = finer {
            *branch = finer;
            any = true;
        }
    }
    any
}

/// **The ℝ³ march from `seeds`**: each one marched both ways to `exit`
/// (the caller's slab, or a ball inside it), fitted and certified, with
/// the tube boxes of every branch found. A seed whose landing lies in a
/// found branch's tube is that branch, and is not marched again; a node
/// cube at a branch's end names no branch, so a seed landing in one is
/// marched, and refused there ([`march::NodeExit`]).
///
/// # Errors
///
/// The march's, the fit's and the certificate's refusals.
fn march_seeds<E>(
    a: &Surface<f64>,
    b: &Surface<f64>,
    seeds: &[Point3<f64>],
    exit: &E,
    domain: SsiDomain,
    tol: MarchTol,
    band: Band,
) -> Result<(Vec<SsiBranch>, Vec<Box3>), SsiError>
where
    E: for<'s> march::Exit<2, 3, ImplicitPairR3<'s>, End = SlabEnd>,
{
    count_march();
    let sys = ImplicitPairR3 { a, b };
    let ctx = march_context(domain, tol);
    let mut branches: Vec<SsiBranch> = Vec::new();
    let mut tubes: Vec<Box3> = Vec::new();
    // The tubes' boxes less their node cubes: a cube holds the ends of
    // every arc through its node, not one branch's, so a seed landing in
    // one names no branch found, and is the march's to refuse
    // (`SsiError::SeedInNode`).
    let mut found: Vec<Box3> = Vec::new();
    for seed in seeds {
        // Dedup against where the seed LANDS, not where it starts.
        //
        // A cell centre is not on the locus — Newton moves it there,
        // and it can move it a long way. Testing the raw centre against
        // the tubes therefore misses the case that matters: a seed
        // outside every tube whose refined landing point is squarely
        // inside one, which would re-march a branch already found and
        // hand back a duplicate `SsiBranch` (two carriers for one
        // component, and an exhaustiveness receipt that double-counts
        // the same tube). Refine first, then test.
        let state = seed.to_array();
        let landed = march::newton_refine::<2, 3, _>(&sys, state, ctx.tol);
        let probe = landed.map_or(*seed, |s| Point3::from_array(s.state));
        if found
            .iter()
            // The band, not the marcher: this box decides whether two
            // seeds name one component, and the tubes it gates feed the
            // exhaustiveness accounting. It is a proof-relevant length,
            // so it is stated where every other proof-relevant length
            // in this door is stated.
            .any(|t| Box3::around(probe, band.zero()).contained_in(*t))
        {
            continue;
        }
        let trace = match march::march_both_to(&sys, exit, state, ctx, StepperMode::Realized, band)
        {
            Ok(t) => t,
            // A seed that will not settle, or settles outside the
            // domain, is not a branch; the accounting pass (or the
            // count's match) is what decides whether that was a miss.
            // Every other refusal propagates, a march that lost its
            // branch mid-trace included.
            Err(SsiError::SeedRefinementFailed { .. } | SsiError::SeedOffDomain { .. }) => continue,
            Err(e) => return Err(e),
        };
        let branch = finish_r3(&sys, &trace, a, b, &domain, &ctx, band)?;
        let chain = branch_tubes(&branch, (a, b));
        let cubes = match branch.certificate().tube {
            SsiTube::Spatial { nodes, .. } => nodes.map(|h| h.is_some()),
            _ => [false; 2],
        };
        let last = chain.len().saturating_sub(1);
        found.extend(
            chain
                .iter()
                .enumerate()
                .filter(|&(k, _)| !(k == 0 && cubes[0] || k == last && cubes[1]))
                .map(|(_, b)| *b),
        );
        tubes.extend(chain);
        branches.push(branch);
    }
    Ok((branches, tubes))
}

/// **The certifying seam.** A carrier may not cross from the untrusted
/// generator into the certificate unless the tolerance it was generated
/// at is the run band's own. Returns the receipt on success.
///
/// This is the runtime counterpart of the signature rule: the doors
/// derive their generator tolerance from the band and cannot reach this
/// refusal, but a future edit to a door *can*, and that edit is exactly
/// the divergence S25 is about. A door is maintained by someone, and a
/// sentence in a doc comment does not stop them.
fn seam_tol(tol: MarchTol, band: Band) -> Result<f64, SsiError> {
    if !tol.is_of(band) {
        return Err(SsiError::MarchTolMismatch {
            marched: tol.meters(),
            band_zero: band.zero(),
        });
    }
    Ok(tol.meters())
}

/// **Whether an ℝ³ node end's grading climbs on `error`**
/// ([`finish_r3`]): the chart lane's rule ([`ends::grades_on`]), or a
/// ladder whose every answering rung had a box's transversality
/// enclosure refused (`TubeProbeSilent` with a refusal): beside a cone's
/// apex on an oblique axis, a box the grade leaves wide for its distance
/// from the apex holds a turn of the cone's gradient its enclosure
/// refuses, and a finer grade narrows it. Every other refusal stands.
fn grades_on_r3(error: &SsiError) -> bool {
    ends::grades_on(error)
        || matches!(error, SsiError::TubeProbeSilent { refused, .. } if *refused > 0)
}

/// Fit, certify and wrap an ℝ³ trace, refined where the certificate
/// refuses it ([`refine::refine_by_certificate`]).
fn finish_r3(
    sys: &ImplicitPairR3<'_>,
    trace: &Trace<3, BranchEnd>,
    a: &Surface<f64>,
    b: &Surface<f64>,
    domain: &SsiDomain,
    ctx: &MarchContext<3>,
    band: Band,
) -> Result<SsiBranch, SsiError> {
    finished_r3(trace.end, (a, b), domain, ctx, band, |certify| {
        let followed = refine::Marched {
            states: trace.states.clone(),
            end: trace.end,
        };
        refine::refine_by_certificate(sys, followed, ctx, band, certify)
    })
}

/// The ℝ³ branch `refined` certifies, handed the lane's certificate.
fn finished_r3(
    end: BranchEnd,
    (a, b): (&Surface<f64>, &Surface<f64>),
    domain: &SsiDomain,
    ctx: &MarchContext<3>,
    band: Band,
    refined: impl FnOnce(
        &mut dyn FnMut(refine::Candidate<'_, 3>, certify::Limbs) -> Result<Limbed, certify::Located>,
    ) -> Result<(Limbed, Option<refine::Finer>), SsiError>,
) -> Result<SsiBranch, SsiError> {
    let march_tol = seam_tol(ctx.tol, band)?;
    let (locus, finer) = refined(&mut |refine::Candidate { fitted, points, .. }, limbs| {
        // A node end's carrier is graded toward the node as the chart
        // lane's is (`ends::node_grades`), climbing while limb 3 cannot
        // read the tube there (`grades_on_r3`), up to
        // `ends::NODE_GRADE_LEVELS`, and refused by name where the last
        // level still cannot; every other refusal stands at once.
        let noded = matches!(end, BranchEnd::Node { .. });
        let mut level = 0;
        loop {
            let carrier = fitted.graded((end, level), points)?;
            let lane = certify::Lane::Spatial {
                pair: (a, b),
                slab: domain.slab(),
            };
            match branch_limbs(carrier.carrier(), lane, domain.extent, band, limbs) {
                Ok(locus) => return Ok(locus),
                Err(certify::Located { error, .. }) if noded && grades_on_r3(&error) => {
                    if level + 1 < ends::NODE_GRADE_LEVELS {
                        level += 1;
                    } else {
                        return Err(certify::Located {
                            error: SsiError::NodeGradesExhausted {
                                levels: ends::NODE_GRADE_LEVELS,
                                refusal: Box::new(error),
                            },
                            at: None,
                        });
                    }
                }
                Err(refused) => return Err(refused),
            }
        }
    })?;
    Ok(SsiBranch {
        finer: finer.map(std::sync::Arc::new),
        ..SsiBranch::of(proved(locus), end, (None, None), march_tol)
    })
}

/// What [`branch_limbs`] answers: the certificate, none from limb 3 alone.
type Limbed = Option<LocusCertificate<f64>>;

/// **What refinement asks of a fitted `carrier`**
/// ([`refine::refine_by_certificate`]): its certificate, or, where limb 3
/// is asked alone, only that it holds, which certifies nothing.
fn branch_limbs(
    carrier: Curve3<f64>,
    lane: certify::Lane<'_, f64>,
    extent: f64,
    band: Band,
    limbs: certify::Limbs,
) -> Result<Limbed, certify::Located> {
    match limbs {
        certify::Limbs::All => LocusCertificate::searched(carrier, lane, extent, band).map(Some),
        certify::Limbs::Tube => {
            let net = net_over(&carrier, fitted_span(&carrier));
            certify::certify_located(&net, lane, extent, band, limbs).map(|_| None)
        }
    }
}

/// The certificate refinement returned: it returns only what the three
/// limbs passed, and never the answer of limb 3 asked alone.
fn proved(locus: Option<LocusCertificate<f64>>) -> LocusCertificate<f64> {
    locus.unwrap_or_else(|| unreachable!("refinement returns a carrier all three limbs passed"))
}

/// **plane × NURBS wall**, read whole: [`ImplicitSection::all`] on
/// [`ImplicitSection::of`], every branch of the section over the wall's
/// knot rectangle and the accounting that they are all of them. Its
/// limb 2 reads the tensor-product Bernstein composite of
/// `S(P(t)) − C(t)` (`geom_core::spline::compose::tensor`; module docs).
///
/// # Errors
///
/// [`SsiError::WrongLane`] where `plane` is not a plane, and
/// [`ImplicitSection::of`]'s and [`ImplicitSection::all`]'s.
pub fn plane_nurbs_ssi(
    plane: &Surface<f64>,
    wall: &NurbsSurface<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<SsiOutcome, SsiError> {
    plane_nurbs_ssi_within(plane, wall, domain, band, SSI_MAX_STEPS)
}

/// [`plane_nurbs_ssi`] under a step budget of `max_steps` a branch.
fn plane_nurbs_ssi_within(
    plane: &Surface<f64>,
    wall: &NurbsSurface<f64>,
    domain: SsiDomain,
    band: Band,
    max_steps: usize,
) -> Result<SsiOutcome, SsiError> {
    if residual::ImplicitForm::kind(plane.kind()) != Some(residual::PLANE) {
        return Err(SsiError::WrongLane {
            expected: PLANE_AND_WALL,
        });
    }
    // The pair read about an anchor of their own (`pose`): the section
    // reads the re-posed operands throughout, its carriers put on the
    // world's grid about the anchor, and the outcome written back.
    let anchor = pose::Anchor::of_net(&[wall], plane.frame().map(|f| f.origin()));
    if anchor.is_world() {
        return ImplicitSection::within(
            plane,
            (wall, ChartedNurbs::mint),
            domain,
            band,
            max_steps,
        )?
        .all();
    }
    let world = [
        plane.clone(),
        Surface::Nurbs(std::sync::Arc::new(wall.clone())),
    ];
    let (plane, wall) = (anchor.partner(plane), anchor.wall(wall));
    let domain = SsiDomain {
        center: anchor.about(domain.center),
        ..domain
    };
    let outcome =
        ImplicitSection::within(&plane, (&wall, ChartedNurbs::mint), domain, band, max_steps)?
            .on_grid(anchor)
            .all()?;
    anchor.outcome_written_back(outcome, &world)
}

/// What the plane × NURBS doors take.
const PLANE_AND_WALL: &str = "a plane and a NURBS surface traced on the wall's chart";

/// **The plane's pcurve of a carrier**: its image on the plane's chart,
/// `((C − o)·u, (C − o)·v)`, `u` the plane's reference direction and
/// `v = n × u`. The chart is affine, and an affine map commutes with the
/// rational weighting, so the image of each control point under the
/// same weights and knots is the pcurve exactly, on the carrier's own
/// parameter.
///
/// # Errors
///
/// [`SsiError::Fit`] where the image does not form a curve (a weight or
/// knot the carrier already had refused).
fn plane_pcurve(
    carrier: &NurbsCurve3<f64>,
    (origin, normal, u_ref): (Point3<f64>, geom_core::Vec3<f64>, geom_core::Vec3<f64>),
) -> Result<NurbsCurve2<f64>, SsiError> {
    let v_ref = normal.cross(u_ref);
    let control = carrier
        .control()
        .iter()
        .map(|&p| {
            let q = p - origin;
            geom_core::Point2::new(q.dot(u_ref), q.dot(v_ref))
        })
        .collect();
    NurbsCurve2::new(
        carrier.knots_f64_interim().clone(),
        control,
        carrier.weights().to_vec(),
    )
    .map_err(|e| SsiError::Fit(geom::FitError::Assembly(geom_core::spline::Built::new(e))))
}

/// The ℝ⁴ trace's fitted product **without a certificate** — the OQ4
/// demonstration's door, and nothing else's.
///
/// Returns the 3-D carrier and both pcurves, fitted on **one shared
/// parameterization** (the carrier's own chord parameters, handed to
/// the pcurve fits), which is the parameter-identity contract PR 6
/// ratified for caches: `P(t)` and `C(t)` are the same `t` by
/// construction rather than by coincidence.
///
/// **Nothing may build a body from this.** It is uncertified by
/// definition — the certified product of this module is [`SsiBranch`],
/// which cannot be constructed without [`SsiCertificate`]. This entry
/// exists so the OQ4 identity can be *shown* independently of any
/// certificate, and it is the certified arm's comparison substrate:
/// PR 7b's acceptance rows dense-scan the triple it returns against
/// the tensor composite bound that retired limb 2 (the fixture role
/// the PR 7 refusal reserved for it).
///
/// **What it returns**: the march through the seed, densified where
/// the certificate at `band` refuses it, as the certifying door
/// densifies a branch (`refine::refine_by_certificate`), and fitted. The
/// certificate is asked only where to sample: its verdict is not
/// returned, and the triple is the last one fitted, whether the
/// certificate passed it or refinement stopped short. A carrier the
/// wall has no image of at `band` (off the wall past it) is no triple,
/// so where refinement stops with none fitted the door refuses by that
/// stop.
///
/// **The only door that names the generator's tolerance separately.**
/// `march_tol` is the marcher's step tolerance in meters; every
/// certifying door derives its own from `band` and has no such
/// parameter. This door takes a bare `f64` and mints the private
/// `MarchTol` itself, which is what keeps a decoupled tolerance
/// unmintable anywhere else — including inside a certifying door, whose
/// maintainer is the caller who would otherwise reach for it.
///
/// `march_tol` sets the march's step rule; `band` is the certificate's,
/// which decides where the trace is densified. A carrier so generated
/// may still be handed to [`certify_rung3`]; it certifies at the `Band`
/// like any other, so a decoupled march can only cost carrier quality,
/// never buy a weaker certificate.
///
/// # Errors
///
/// Any [`SsiError`] the trace or the fit can produce, plus
/// [`SsiError::InvalidMarchTol`] when `march_tol` is not a length.
pub fn trace_plane_nurbs_uncertified(
    plane: &Surface<f64>,
    wall: &NurbsSurface<f64>,
    seed_uv: (f64, f64),
    domain: SsiDomain,
    march_tol: f64,
    band: Band,
) -> Result<TracedTriple, SsiError> {
    trace_plane_nurbs_within(
        plane,
        wall,
        (seed_uv, domain),
        march_tol,
        band,
        SSI_MAX_STEPS,
    )
}

/// [`trace_plane_nurbs_uncertified`] under a step budget of `max_steps`.
fn trace_plane_nurbs_within(
    plane: &Surface<f64>,
    wall: &NurbsSurface<f64>,
    (seed_uv, domain): ((f64, f64), SsiDomain),
    march_tol: f64,
    band: Band,
    max_steps: usize,
) -> Result<TracedTriple, SsiError> {
    let Surface::Plane { frame } = *plane else {
        return Err(SsiError::WrongLane {
            expected: PLANE_AND_WALL,
        });
    };
    let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
    finite_operand("plane", plane)?;
    let form = residual::ImplicitForm::of(plane).map_err(|_| SsiError::WrongLane {
        expected: PLANE_AND_WALL,
    })?;
    let read = residual::ImplicitWall::of(wall, domain, band)?;
    let (ud, vd) = (wall.knot_values_u().domain(), wall.knot_values_v().domain());
    let tol = MarchTol::decoupled(march_tol, band)?;
    let sys = system::ImplicitChartR2::new(plane, wall);
    let ctx = MarchContext::<2> {
        domain: [[ud.0, ud.1], [vd.0, vd.1]],
        extent: domain.extent,
        tol,
        max_steps,
        spent: Default::default(),
    };
    // A branch through the seed ends at the crossings the boundary pass
    // certifies, as every plane × NURBS branch does.
    let pass = read.pass(&form)?;
    let wall_op = SsiOperand::Nurbs(read.charted().clone());
    let ends = ends::Ends::implicit(&sys, ctx, &wall_op, band, (&[], &[]));
    let (states, end) = ends.through_seed([seed_uv.0, seed_uv.1], &pass.crossings)?;
    // The triple is clamped whichever way the branch ends, so a loop is
    // fitted as an arc from its first sample round to it again.
    let end = match end {
        BranchEnd::Closed => BranchEnd::Cut,
        end => end,
    };
    let followed = refine::Marched { states, end };
    // The last triple the certificate refused; the verdict is the
    // certifying door's to report, not this one's.
    let mut refused = None;
    // This door returns its last refused triple, so it refines as long
    // as limbs 1 and 2 locate a refusal: the limb-3 ask, which would end
    // refinement on a coarser triple, passes here.
    let densified =
        refine::refine_by_certificate(&sys, followed, &ctx, band, |candidate, limbs| {
            let carrier = ends::on_grid(&sys, &candidate.fitted.net)?;
            // An image that misses reads the partner's limbs first, by the
            // one rule.
            let image = crate::carrier_image::carrier_image(
                &Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
                carrier.knot_values().domain(),
                wall,
                band,
            )
            .map_err(|e| certify::located_image_refusal(e, &carrier, Some(plane), band))?;
            if limbs == certify::Limbs::Tube {
                return Ok((carrier, image.uncertified()));
            }
            let settled = image.settle(|image| {
                certify::certify_located(
                    &carrier,
                    certify::Lane::AtRest {
                        a: &SsiOperand::Analytic(plane),
                        b: &wall_op,
                        pcurve_a: None,
                        pcurve_b: Some(image),
                    },
                    domain.extent,
                    band,
                    certify::Limbs::All,
                )
                .inspect_err(|_| refused = Some((carrier.clone(), image.clone())))
            });
            settled.map(|(image, _)| (carrier, image))
        });
    let (carrier, pb) = match densified {
        Ok((fitted, _)) => fitted,
        // A refusal before any triple was fitted is the fit's own.
        Err(e) => refused.ok_or(e)?,
    };
    let pa = plane_pcurve(&carrier, (origin, normal, u_ref))?;
    Ok((carrier, pa, pb))
}

/// Certify an already-fitted rung-3 carrier against an operand pair —
/// the public door onto [`certify::certify_branch`].
///
/// Exists for two consumers: PR 9's at-rest re-certification (a cache
/// is re-derived, never trusted), and the adversarial suite, which
/// plants a corruption in a carrier and requires **each limb to refuse
/// separately**. Both need the certificate reachable without re-running
/// a march.
///
/// # Errors
///
/// As [`certify::certify_branch`].
///
/// **There is no `eps` parameter.** The certificate's own floors — the
/// tube ladder's, in particular — are stated in `band.zero()`, which
/// *is* the run tolerance, so the tolerance a branch is certified at
/// cannot differ from the one its trileans decide against.
///
/// That identity is **contingent on `band` being a linear band**
/// ([`Band::linear`]), whose `zero()` is the run's ε in meters, stored
/// unmodified. An angular band ([`Band::angular_at`]) carries ε/r in
/// radians, and this door would then floor the tube ladder in radians.
/// Every caller passes a linear band today; the door is `pub`, so this
/// is a stated contract, not a proof.
// bounds: rung3 — M6-2, the SSI rung-3 certificate
pub fn certify_rung3<T: geom_core::Decide + geom_core::Bounds + geom_core::CertifiedEnclosure>(
    carrier: &NurbsCurve3<T>,
    pcurve_b: Option<&NurbsCurve2<T>>,
    a: &SsiOperand<'_, T>,
    b: &SsiOperand<'_, T>,
    extent: T,
    band: Band,
) -> Result<SsiCertificate, SsiError> {
    certify::certify_branch(
        &Curve3::Nurbs(std::sync::Arc::new(carrier.clone())),
        carrier.knot_values().domain(),
        certify::Lane::AtRest {
            a,
            b,
            pcurve_a: None,
            pcurve_b,
        },
        extent,
        band,
        certify::Limbs::All,
        &mut certify::Refused::default(),
    )
}

/// The idealized stepper's trace of an analytic pair from an explicit
/// seed — the differential suite's entry (PERF-PLAN §4.4). Returns the
/// polyline, not a certified branch: the *spec* is what the locus is,
/// and the suite compares it against the realized carrier.
///
/// # Errors
///
/// Any [`SsiError`] the march can produce.
pub fn idealized_trace_r3(
    a: &Surface<f64>,
    b: &Surface<f64>,
    seed: Point3<f64>,
    domain: SsiDomain,
    band: Band,
) -> Result<(Vec<Point3<f64>>, BranchEnd), SsiError> {
    finite_operand("first operand", a)?;
    finite_operand("second operand", b)?;
    domain.check()?;
    let sys = ImplicitPairR3 { a, b };
    let ctx = march_context(domain, MarchTol::of(band));
    let trace = march_both(&sys, seed.to_array(), ctx, StepperMode::Idealized, band)?;
    let pts = trace_points::<2, 3, _, _>(&sys, &trace);
    Ok((pts, trace.end))
}

/// **A frame a spline wall's jets are written in** ([`spline_jet`]):
/// orthonormal, about a pivot, enclosed. A quantity read along its axes is
/// a component of the jet, so it costs no width for how the wall sits in
/// the world.
#[derive(Clone, Copy, Debug)]
pub struct JetFrame(enclose::Seat);

impl JetFrame {
    /// The frame about `pivot` whose third axis is along `normal`, nonzero,
    /// its first along `first`'s part square to that, and its second the
    /// third across the first.
    pub fn about(
        pivot: Point3<f64>,
        normal: geom_core::Vec3<f64>,
        first: geom_core::Vec3<f64>,
    ) -> Self {
        Self(enclose::Seat::along(pivot, normal, first))
    }
}

/// A closed rectangle of a spline wall's chart, `(u, v)`, either of no
/// width: a coordinate line, and both a point.
pub type SplineRect = ((f64, f64), (f64, f64));

fn window_of((u, v): SplineRect) -> Option<UvWindow> {
    UvWindow::new(u.0, u.1, v.0, v.1)
}

/// **A spline wall's point and first and second partials over `at`, in
/// `frame`, read from inside `cell`**, enclosed
/// ([`NurbsBoxes::jet_within`]). A partial with a jump at a knot inside
/// `cell` is enclosed on both its sides; at a knot on a side of `cell`, on
/// `cell`'s side alone. So a face that ends on a knot line is read there by
/// its own partials, and not by the next span's.
///
/// Each channel's width follows the rectangle, where
/// [`geom::NurbsSurface::ders`] at a wide interval grows with the basis'
/// recurrence, and [`geom::NurbsSurface::rect_jet`] reads neither a
/// rectangle of no width nor the second partials.
///
/// `None` for an `at` not inside `cell`, a `cell` not inside the knot
/// domain, or a cell the net door refuses.
pub fn spline_jet(
    surface: &NurbsSurface<geom_core::Interval>,
    frame: &JetFrame,
    at: SplineRect,
    cell: SplineRect,
) -> Option<geom::SurfaceJet<geom_core::Interval>> {
    NurbsBoxes::written_in(surface, frame.0).jet_within(
        window_of(at)?,
        window_of(cell)?,
        JetOrder::Second,
    )
}

/// **Whether a spline wall's first partials are continuous inside `cell`**:
/// no crease strictly inside it, on either axis. A crease on a side of it
/// is no crease of what [`spline_jet`] reads from inside.
pub fn spline_is_c1_in(surface: &NurbsSurface<geom_core::Interval>, cell: SplineRect) -> bool {
    window_of(cell).is_some_and(|w| NurbsBoxes::new(surface).first_order_continuous_in(w))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod spline_jet_rows {
    //! The spline jet door at a knot: which side's partials it reads.

    use geom_core::spline::{KnotVector, Knots};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point3, Real as _, Vec3};

    use super::{JetFrame, NurbsSurface, SplineRect, spline_is_c1_in, spline_jet};

    fn knots(values: Vec<f64>, degree: usize) -> Knots<Interval> {
        Knots::from(KnotVector::clamped(values, degree).unwrap()).fixture_at(Interval::from_f64)
    }

    /// `(u, v, z(u))`, quadratic in `u` with the `z` controls `z` over the
    /// knots `inner` between 0 and 1, linear in `v`; `turned` exchanges the
    /// two parameters.
    fn sheet(inner: &[f64], z: &[f64], turned: bool) -> NurbsSurface<Interval> {
        let mut u = vec![0.0; 3];
        u.extend(inner);
        u.extend([1.0; 3]);
        let x: Vec<f64> = (0..z.len()).map(|i| (u[i + 1] + u[i + 2]) / 2.0).collect();
        let v = [0.0, 1.0];
        let point = |i: usize, y: f64| Point3::new(x[i], y, z[i]).map(Interval::from_f64);
        let line = knots(vec![0.0, 0.0, 1.0, 1.0], 1);
        let (ku, kv, points): (_, _, Vec<_>) = if turned {
            let points = v.iter().flat_map(|&y| (0..z.len()).map(move |i| (i, y)));
            (
                line,
                knots(u, 2),
                points.map(|(i, y)| point(i, y)).collect(),
            )
        } else {
            let points = (0..z.len()).flat_map(|i| v.map(|y| (i, y)));
            (
                knots(u, 2),
                line,
                points.map(|(i, y)| point(i, y)).collect(),
            )
        };
        let weights = vec![Interval::from_f64(1.0); points.len()];
        NurbsSurface::new(ku, kv, points, weights).unwrap()
    }

    /// `z`'s first and second partials along the curved parameter at
    /// `at`, read from inside `cell`, both given along it.
    fn read(
        s: &NurbsSurface<Interval>,
        turned: bool,
        at: (f64, f64),
        cell: (f64, f64),
    ) -> [(f64, f64); 2] {
        let world = JetFrame::about(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let rect = |r, v| -> SplineRect { if turned { (v, r) } else { (r, v) } };
        let j = spline_jet(s, &world, rect(at, (0.25, 0.5)), rect(cell, (0.0, 1.0))).unwrap();
        let (d, dd) = if turned { (j.dv, j.dvv) } else { (j.du, j.duu) };
        [(d.z.lo(), d.z.hi()), (dd.z.lo(), dd.z.hi())]
    }

    fn near(read: (f64, f64), want: (f64, f64)) -> bool {
        (read.0 - want.0).abs() < 1e-9 && (read.1 - want.1).abs() < 1e-9
    }

    /// **At a knot the partials are the cell's side's**: `z` with a second
    /// derivative of 0 up to `½` and 8 past it (`z = 4(u − ½)²`), and one
    /// creased there, of slope 0 and then 2. A point on the knot reads each
    /// side's own from a cell ending there, as the whole cell's reading
    /// does, and both from a cell across it. Red if the point reads the span
    /// the knot starts, or a cell ending there both.
    #[test]
    fn a_partial_on_a_knot_is_read_from_inside_the_cell() {
        let (below, above, across) = ((0.0, 0.5), (0.5, 1.0), (0.0, 1.0));
        let at = (0.5, 0.5);
        for turned in [false, true] {
            let curved = sheet(&[0.5], &[0.0, 0.0, 0.0, 1.0], turned);
            for (cell, want) in [
                (below, (0.0, 0.0)),
                (above, (8.0, 8.0)),
                (across, (0.0, 8.0)),
            ] {
                for at in [at, cell] {
                    let [_, second] = read(&curved, turned, at, cell);
                    assert!(
                        near(second, want),
                        "turned {turned}, {at:?} in {cell:?}: {second:?}"
                    );
                }
            }
            let creased = sheet(&[0.5, 0.5], &[0.0, 0.0, 0.0, 0.5, 1.0], turned);
            for (cell, want) in [
                (below, (0.0, 0.0)),
                (above, (2.0, 2.0)),
                (across, (0.0, 2.0)),
            ] {
                for at in [at, cell] {
                    let [first, _] = read(&creased, turned, at, cell);
                    assert!(
                        near(first, want),
                        "turned {turned}, {at:?} in {cell:?}: {first:?}"
                    );
                }
            }
        }
    }

    /// **A crease is asked of the inside of the cell**, on either axis: a
    /// cell across it holds it, and one ending on it or aside of it does
    /// not. A knot that leaves the first partials continuous is none.
    #[test]
    fn a_crease_on_a_cells_side_is_none_of_its_own() {
        for turned in [false, true] {
            let rect = |r| {
                if turned {
                    ((0.0, 1.0), r)
                } else {
                    (r, (0.0, 1.0))
                }
            };
            let creased = sheet(&[0.5, 0.5], &[0.0, 0.0, 0.0, 0.5, 1.0], turned);
            for (r, want) in [
                ((0.0, 1.0), false),
                ((0.4, 0.6), false),
                ((0.0, 0.5), true),
                ((0.5, 1.0), true),
                ((0.6, 0.7), true),
            ] {
                assert_eq!(
                    spline_is_c1_in(&creased, rect(r)),
                    want,
                    "turned {turned}, {r:?}"
                );
            }
            let curved = sheet(&[0.5], &[0.0, 0.0, 0.0, 1.0], turned);
            assert!(spline_is_c1_in(&curved, rect((0.0, 1.0))), "a simple knot");
        }
    }

    /// A rectangle read from a cell that does not hold it reads nothing.
    #[test]
    fn a_rectangle_outside_its_cell_is_not_read() {
        let s = sheet(&[0.5], &[0.0, 0.0, 0.0, 1.0], false);
        let world = JetFrame::about(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let v = (0.0, 1.0);
        assert!(spline_jet(&s, &world, ((0.4, 0.6), v), ((0.0, 0.5), v)).is_none());
        assert!(spline_jet(&s, &world, ((0.4, 0.5), v), ((0.0, 0.5), v)).is_some());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod ending_tests {
    use geom_core::{
        Band, Indeterminate, KERNEL_DEFECT_ENDING, KERNEL_LIMIT_LAST_RESORT, KERNEL_LIMIT_RECOURSE,
        KERNEL_OR_FILE_DEFECT_ENDING, MarginDiag, NOT_YET_ENDING,
    };

    use super::{
        RefineStop, RefusedRound, ResidualTrend, RoundMargin, SSI_MAX_STEPS, SsiError, SsiLimb,
        TraceDecision,
    };
    use crate::recourse::{Classified, Reading, Refused};

    fn band() -> Band {
        Band::new(1e-9, 1e-8).unwrap()
    }

    /// **A trace escalation's defect ending reads the door it is given**
    /// ([`TraceDecision::ending`] through [`super::SsiDecision::ending`]):
    /// the boundary section's defect names the kernel at a build, the
    /// kernel or the file at rest, and the file at the import door. Red
    /// if the trace reads the import door as at rest.
    #[test]
    fn a_trace_defect_reads_its_door() {
        let cause = Indeterminate {
            margin: MarginDiag::INVALID,
            band: band(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let decision = super::SsiDecision::Trace(TraceDecision::BoundarySection);
        for (at, want) in [
            (
                crate::recourse::ReadAt::Run(Reading::Build),
                KERNEL_DEFECT_ENDING,
            ),
            (
                crate::recourse::ReadAt::Run(Reading::AtRest),
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            (
                crate::recourse::ReadAt::File(geom_core::FileCoincidence::new(1e-6)),
                geom_core::DAMAGED_FILE_ENDING,
            ),
        ] {
            assert_eq!(decision.ending(&cause, at), want, "{at:?}");
        }
    }

    /// An escalation of `margin` against [`band`].
    fn cause(margin: MarginDiag) -> Indeterminate {
        Indeterminate {
            margin,
            band: band(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        }
    }

    /// **A short branch's lever is its bound's, whatever candidate it
    /// carries.** The wall's lever where the wall bounds the branch, a
    /// closed loop's or the uncertified door's with no Hermite among
    /// them, and the slab's where the caller's slab does.
    #[test]
    fn a_short_branchs_lever_is_its_bounds() {
        use super::{BranchBound, SHORT_BRANCH, SHORT_TRACE};
        use crate::ssi::BandVerdict;
        let verdict = || BandVerdict::Undecided(cause(MarginDiag::value(6e-9)));
        let hermite = || {
            Some(Box::new(SsiError::CertificateLimb {
                limb: SsiLimb::OnLocus,
                margin: MarginDiag::value(3e-9),
            }))
        };
        for (bounded_by, limb, lever) in [
            (BranchBound::Wall, None, SHORT_BRANCH.lever),
            (BranchBound::Wall, hermite(), SHORT_BRANCH.lever),
            (BranchBound::Slab, None, SHORT_TRACE.lever),
            (BranchBound::Slab, hermite(), SHORT_TRACE.lever),
        ] {
            let carried = limb.is_some();
            let e = SsiError::ShortBranchUncertified {
                length: 3e-8,
                limb,
                verdict: verdict(),
                bounded_by,
            };
            let shown = e.ending(Reading::Build);
            assert!(
                shown.contains(lever),
                "{bounded_by:?}, Hermite carried {carried}: {shown}"
            );
        }
    }

    /// **A point's transversality refusal names the length its arm is.**
    /// The arm is the shorter of the surfaces' curvature radius and the
    /// extent; a tie, or a flat pair, is the extent.
    #[test]
    fn a_transversality_refusal_names_its_arms_length() {
        use crate::ssi::{PointLever, point_arm};
        for (kappa, arm, lever) in [
            (4.0, 0.25, PointLever::CurvatureRadius),
            (1.0, 1.0, PointLever::Extent),
            (0.5, 1.0, PointLever::Extent),
            (0.0, 1.0, PointLever::Extent),
        ] {
            let metre = geom_core::test_support::fixture_lever(1.0);
            let (got, reach) = point_arm(kappa, metre);
            assert_eq!(
                (got.length(), PointLever::of(reach)),
                (arm, lever),
                "κ {kappa}"
            );
        }
        let band = Band::new(1e-9, 1e-8).unwrap();
        for (lever, words) in [
            (
                PointLever::CurvatureRadius,
                "arm = 2.5e-1 m, the surfaces' curvature radius",
            ),
            (PointLever::Extent, "arm = 2.5e-1 m, the feature extent"),
        ] {
            let shown = SsiError::TransversalityBand {
                sin_theta: 2e-9,
                arm: 0.25,
                lever,
                sigma_min: 1e-9,
                verdict: Refused::Zero(Classified {
                    margin: MarginDiag::value(5e-10),
                    band,
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                }),
            }
            .to_string();
            assert!(shown.contains(words), "{lever:?}: {shown}");
        }
    }

    /// **The point arm and the folded arm agree where both read `1/κ`.**
    /// On a plane, a sphere or a cylinder the carrier's own length scale
    /// is its curvature radius, so `E / max(1, κE)` and the fold
    /// `min(r, E)` are one number to rounding: flat (`κ = 0`), on either
    /// side of `κE = 1` and at it.
    /// Poison in either input stays poison in both. A NURBS carrier is
    /// where they part: the fold has no length scale to read there.
    #[test]
    fn the_point_arm_agrees_with_the_folded_arm_where_both_read_the_radius() {
        use crate::ssi::point_arm;
        use geom::Surface;
        use geom_core::{Point3, Vec3};
        let o = Point3::origin();
        let plane = Surface::Plane {
            frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
        };
        let sphere = |radius| Surface::Sphere {
            frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let cylinder = |radius| Surface::Cylinder {
            frame: geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let e = 0.3;
        let mut rows = vec![("plane", plane.clone(), 0.0)];
        for r in [0.1, e * (1.0 - 1e-15), e, e * (1.0 + 1e-15), 2.0] {
            rows.push(("sphere", sphere(r), 1.0 / r));
            rows.push(("cylinder", cylinder(r), 1.0 / r));
        }
        let reach = |e: f64| geom_core::test_support::fixture_lever(e);
        for (kind, s, kappa) in rows {
            let (point, _) = point_arm(kappa, reach(e));
            let point = point.length();
            let folded =
                crate::folded_lever_arm(&s, &plane, o, crate::ReachBounds::exact(reach(e)))
                    .below()
                    .length();
            assert!(
                (point - folded).abs() <= 4.0 * f64::EPSILON * folded,
                "{kind}, κ = {kappa:e}: point arm {point:e}, folded arm {folded:e}"
            );
        }
        let (poison_kappa, _) = point_arm(f64::NAN, reach(e));
        let (poison_extent, _) = point_arm(1.0, reach(f64::NAN));
        let (poison_kappa, poison_extent) = (poison_kappa.length(), poison_extent.length());
        assert!(
            poison_kappa.is_nan(),
            "point arm, κ poison: {poison_kappa:e}"
        );
        assert!(
            poison_extent.is_nan(),
            "point arm, E poison: {poison_extent:e}"
        );
        let folded = crate::folded_lever_arm(
            &sphere(0.1),
            &plane,
            o,
            crate::ReachBounds::exact(reach(f64::NAN)),
        )
        .below()
        .length();
        assert!(folded.is_nan(), "folded arm, E poison: {folded:e}");
        let nurbs = geom::test_support::unit_patch();
        let folded =
            crate::folded_lever_arm(&nurbs, &plane, o, crate::ReachBounds::exact(reach(e)))
                .below()
                .length();
        assert!(folded.is_nan(), "folded arm on a NURBS carrier: {folded:e}");
    }

    /// The transversality decision's one lever, read at every door.
    const CROSS: &str = "Recourse: move the geometry so the surfaces cross at a clearer angle";

    /// **Every trace escalation ends by the decision it names, as that
    /// decision's verdicts end**, and its `Display` is the payload alone,
    /// never the coincidence menu (no SSI door takes a declaration):
    ///
    /// - the transversality decision and limb 3 — the march's verdict,
    ///   the tube's verdict and both escalations — all end in the one
    ///   lever, with the tolerance an in-band margin gives;
    /// - its arm gate ends as a length, the edge certifier's
    ///   [`CertCheck::TransversalityArm`];
    /// - the pair's tangency escalation ends as its verdict does;
    /// - the step and the closure angle end exactly as their decided
    ///   refusals (`StepCollapsed`, `SelfCrossingLocus`);
    /// - the open end names the slab;
    /// - the return, which the march escalates on a poisoned margin
    ///   alone, and the boundary section end in the defect ending.
    #[test]
    fn every_trace_escalation_ends_as_its_decisions_verdict() {
        let in_band = cause(MarginDiag::value(5e-9));
        let tighten = ", or, if this angle is intended, tighten the tolerance below 5e-10 m";
        let escalated = |decision| SsiError::Escalated {
            decision,
            cause: in_band,
        };
        let zero = Refused::Zero(Classified {
            margin: MarginDiag::value(5e-9),
            band: band(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
        });
        assert_eq!(
            escalated(TraceDecision::TransversalityArm).ending(Reading::Build),
            "Recourse: move the geometry so that edge's faces clearly run farther and none curves \
             tightly there, or, if this width or the gap its faces open is intended, \
             tighten the tolerance below 5e-10 m",
            "the arm gate ends as a length, not the angle it guards"
        );
        let transversal = [
            escalated(TraceDecision::Transversality),
            SsiError::TransversalityBand {
                sin_theta: 5e-9,
                arm: 1.0,
                lever: crate::ssi::PointLever::Extent,
                sigma_min: 1e-9,
                verdict: zero,
            },
            SsiError::TubeStraddles {
                verdict: zero,
                boxes: 4,
                stop: None,
            },
            SsiError::CertificateEscalated {
                limb: SsiLimb::Tube,
                cause: in_band,
            },
        ];
        for error in &transversal {
            assert_eq!(
                error.ending(Reading::Build),
                format!("{CROSS}{tighten}"),
                "{error:?}"
            );
        }
        let pair = escalated(TraceDecision::CylinderSphereTangency).ending(Reading::Build);
        assert_eq!(
            pair,
            SsiError::PairTangent {
                pair: super::TangentPair::CylinderSphere,
                verdict: zero,
            }
            .ending(Reading::Build),
            "the pair's tangency"
        );
        let step = SsiError::StepCollapsed {
            mode: "realized",
            step_meters: 5e-9,
            speed: 1.0,
        };
        let crossing = SsiError::SelfCrossingLocus {
            cos_phi: -1.0,
            arc_length: 1.0,
        };
        for reading in [Reading::Build, Reading::AtRest] {
            assert_eq!(
                escalated(TraceDecision::StepProgress).ending(reading),
                step.ending(reading),
                "the step at {reading:?}"
            );
            assert_eq!(
                escalated(TraceDecision::ClosureTangent).ending(reading),
                crossing.ending(reading),
                "the closure angle at {reading:?}"
            );
        }
        assert_eq!(
            crossing.ending(Reading::Build),
            "Recourse: move the surfaces so their intersection does not cusp or cross itself"
        );
        // Every arm of the boundary pass's distances is reported, so only a
        // poisoned margin escalates it, and no input reaches that.
        assert_eq!(
            escalated(TraceDecision::BoundarySection).ending(Reading::Build),
            KERNEL_DEFECT_ENDING
        );
        assert_eq!(
            escalated(TraceDecision::ClosureReturn).ending(Reading::Build),
            "Recourse: move the surfaces so their intersection does not pass within a few \
             tolerances of itself"
        );
        let open = escalated(TraceDecision::BranchOpenEnd).ending(Reading::Build);
        assert_eq!(
            open,
            "Recourse: move the domain's slab, or the geometry, a little, so no marched state \
             or seed lands within a few tolerances of the slab",
            "the open end names the slab"
        );
        for decision in [
            TraceDecision::TransversalityArm,
            TraceDecision::Transversality,
            TraceDecision::LocusHeading,
            TraceDecision::StepProgress,
            TraceDecision::BranchOpenEnd,
            TraceDecision::ClosureReturn,
            TraceDecision::ClosureTangent,
            TraceDecision::CylinderSphereTangency,
            TraceDecision::SphereTorusTangency,
            TraceDecision::SphereTorusCoaxial,
            TraceDecision::CylinderTorusTangency,
            TraceDecision::TorusTorusTangency,
            TraceDecision::CylinderTorusAxis,
            TraceDecision::TorusTorusAxis,
            TraceDecision::ConeTorusTangency,
            TraceDecision::ConeTorusAxis,
            TraceDecision::ConeTorusApex,
            TraceDecision::ConeAperture,
            TraceDecision::ConeRuledPose,
            TraceDecision::ConeRuledTangency,
            TraceDecision::BoundarySection,
        ] {
            let error = escalated(decision);
            let shown = error.to_string();
            assert!(
                shown.starts_with("ssi: whether ")
                    && shown.ends_with(&format!(" is undecided: {}", in_band.payload()))
                    && !shown.contains("Recourse")
                    && !shown.contains("declare"),
                "payload only: {shown}"
            );
            let rendered = error.render(Reading::Build);
            assert!(!rendered.contains("declare"), "{rendered}");
            let words = rendered.split_whitespace().count();
            assert!(words < 75, "{words} words: {rendered}");
        }
    }

    /// **A certificate limb's definite refusal ends by its limb**, as its
    /// undecided sibling does: a fitted residual's at a build is the
    /// last resort, and over stored geometry the defect of the kernel or
    /// the file; a certified bound's is the last resort at both, since a
    /// loose bound contradicts nothing stored. The tube's refusal is held
    /// to the concision standard.
    #[test]
    fn a_definite_limb_refusal_ends_by_its_limb() {
        for (limb, at_rest) in [
            (SsiLimb::OnLocus, KERNEL_OR_FILE_DEFECT_ENDING),
            (SsiLimb::HullSup, KERNEL_LIMIT_RECOURSE),
        ] {
            let refusal = SsiError::CertificateLimb {
                limb,
                margin: MarginDiag::value(3e-9),
            };
            assert_eq!(
                refusal.ending(Reading::Build),
                KERNEL_LIMIT_RECOURSE,
                "{limb:?}"
            );
            assert_eq!(refusal.ending(Reading::AtRest), at_rest, "{limb:?}");
        }
        let tube = SsiError::TubeStraddles {
            verdict: Refused::Zero(Classified {
                margin: MarginDiag::value(5e-10),
                band: band(),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            }),
            boxes: 12,
            stop: None,
        };
        let shown = tube.to_string();
        let literal = shown.split_whitespace().count();
        assert!(literal < 35, "{literal} words: {shown}");
        let rendered = tube.render(Reading::Build);
        assert!(
            rendered.starts_with(&format!("{shown}. {CROSS}")),
            "{rendered}"
        );
        let mismatch = SsiError::MarchTolMismatch {
            marched: 1e-9,
            band_zero: 2e-9,
        };
        assert_eq!(mismatch.ending(Reading::Build), KERNEL_DEFECT_ENDING);
    }

    /// The SSI refusals that end by a decision end by its table, and
    /// `Display` is the payload alone: the transversality death names
    /// the transversality decision's lever and the pair's tangency its
    /// own (separating the operands among them), each with the tolerance
    /// their in-band margin gives (`m/K`, here `K = 10`), never a
    /// declaration (the doors take none); refinement stopped by the step
    /// budget ends in the loosening clause, the stall and
    /// the last resort; the fit's sample shortfall, which `march_both` never
    /// hands it, ends as a kernel defect with no fit recourse in its
    /// payload; and a trace too short to fit ends as the march's limit,
    /// with its own recourse.
    ///
    /// **Every arm ends, within the concision standard.** The roster
    /// holds one representative payload per arm ([`arm`] is exhaustive,
    /// so a new arm does not compile until it is numbered, and the
    /// roster must then reach its number), and each renders as payload
    /// then ending, within the 75-word budget, with exactly one recourse
    /// or dead end (`test_utils::refusal::problems`). The arms whose
    /// decision has no margin end by name: the search's budget and the
    /// exhaustiveness proof by the domain, the extent, the floor scale
    /// and the geometry; the march's budget by the rungs that held its
    /// steps (the geometry for the crossing cap, the extent for the
    /// idealized step, the kernel for a re-march or the diagonal, the
    /// domain and the last resort for the curvature, the crossing's and
    /// the curvature's together for both); a refinement the certificate
    /// exhausted by its stop (the tolerance at the step budget, the
    /// limb's own ending at the band); a caller's
    /// seed by the seed, and one settled off the domain by the seed and
    /// the domain; the tube ladder by the extent alone, since it is
    /// decided exactly; a collapsed wall by the face; a step that will
    /// not settle, and a fit the f64 images can refuse, in the last
    /// resort; a short fit, a fit refusal interpolation cannot raise,
    /// the tube's probe and the pcurve's tangent as the kernel's; the
    /// foot point by limb 1; a boundary of the certificate as no way
    /// through yet; and the wrong door by the routing table.
    #[test]
    fn each_ssi_ending_is_its_decisions() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let zero = Refused::Zero(Classified {
            margin: MarginDiag::value(5e-10),
            band,
            predicate: geom_core::test_support::StandIn::Reading.erased(),
        });
        let death = SsiError::TransversalityBand {
            sin_theta: 5e-10,
            arm: 1.0,
            lever: crate::ssi::PointLever::Extent,
            sigma_min: 1e-10,
            verdict: zero,
        };
        let pair = SsiError::PairTangent {
            pair: super::TangentPair::CylinderSphere,
            verdict: zero,
        };
        // The step budget met by refinement: where the refused residual
        // stopped falling (rose), and where it was still falling.
        let wall = |trend, before: f64, last: f64| SsiError::RefinementExhausted {
            stop: RefineStop::StepBudget {
                budget: SSI_MAX_STEPS,
                trend,
            },
            samples: 10_221,
            spans: 640,
            refusal: Box::new(SsiError::CertificateLimb {
                limb: SsiLimb::HullSupChart,
                margin: MarginDiag::value(last),
            }),
            earlier: vec![
                RefusedRound {
                    samples: 5_110,
                    spans: 160,
                    limb: SsiLimb::OnLocus,
                    margin: RoundMargin::InBand(MarginDiag::value(9.0e-15)),
                },
                RefusedRound {
                    samples: 7_400,
                    spans: 320,
                    limb: SsiLimb::HullSupChart,
                    margin: RoundMargin::Over(MarginDiag::value(before)),
                },
            ],
        };
        let budget = wall(ResidualTrend::Stalled, 1.0e-14, 1.17e-14);
        let size = wall(ResidualTrend::Falling, 1.30e-10, 2.15e-11);
        let short = SsiError::Fit(geom::FitError::TooFewPoints { have: 3, need: 4 });
        let single = SsiError::Fit(geom::FitError::TooFewPoints { have: 1, need: 2 });
        let unresolved = SsiError::TraceUnresolved {
            samples: 1,
            step: 3.125,
        };
        assert!(
            unresolved
                .to_string()
                .contains("has 1 sample at the march's 3.125e0 m step"),
            "{unresolved}"
        );
        assert!(single.to_string().contains(" 1 sample, "), "{single}");
        for (error, ending) in [
            (&short, KERNEL_DEFECT_ENDING.to_owned()),
            (&unresolved, super::TRACE_UNRESOLVED_RECOURSE.to_owned()),
            (
                &death,
                format!(
                    "{CROSS}, or, if this angle is intended, tighten the tolerance below 5e-11 m"
                ),
            ),
            (
                &pair,
                "Recourse: separate the sphere and the cylinder, or move one so they are \
                 clearly not tangent, or, if this near-tangency is intended, tighten the \
                 tolerance below 5e-11 m"
                    .to_owned(),
            ),
            (
                &budget,
                format!(
                    "Recourse: loosen the tolerance; over two rounds the refused residual \
                     stayed in band or its bound never fell when the step budget stopped \
                     refinement, {KERNEL_LIMIT_LAST_RESORT}"
                ),
            ),
            (&size, super::STEP_BUDGET_CURVATURE_RECOURSE.to_owned()),
        ] {
            let shown = error.to_string();
            assert!(!shown.contains("Recourse"), "payload only: {shown}");
            let rendered = error.render(Reading::Build);
            assert_eq!(rendered, format!("{shown}. {ending}"));
            assert!(!rendered.contains("declare"), "{rendered}");
        }
        let rendered = budget.render(Reading::Build);
        assert!(
            rendered.contains(
                "refined over 2 rounds to 640 spans, then the 20000-step budget stopped it"
            ),
            "the wall and the rounds before it: {rendered}"
        );
        let unrefined = SsiError::RefinementExhausted {
            stop: RefineStop::StepBudget {
                budget: SSI_MAX_STEPS,
                trend: ResidualTrend::Falling,
            },
            samples: 18_299,
            spans: 700,
            refusal: Box::new(SsiError::CertificateLimb {
                limb: SsiLimb::HullSupChart,
                margin: MarginDiag::value(1.17e-14),
            }),
            earlier: Vec::new(),
        };
        assert!(
            unrefined
                .to_string()
                .starts_with("ssi: refining the branch's 18299 samples would overrun its"),
            "no round refined it: {unrefined}"
        );
        assert_eq!(
            unrefined.ending(Reading::Build),
            super::STEP_BUDGET_CURVATURE_RECOURSE,
            "one round shows no refused residual stopping"
        );
        let SsiError::RefinementExhausted { stop, refusal, .. } = unrefined else {
            unreachable!()
        };
        let once = SsiError::RefinementExhausted {
            stop,
            samples: 19_000,
            spans: 900,
            refusal,
            earlier: vec![RefusedRound {
                samples: 18_299,
                spans: 700,
                limb: SsiLimb::HullSupChart,
                margin: RoundMargin::Over(MarginDiag::value(1.3e-14)),
            }],
        };
        assert!(
            once.to_string()
                .starts_with("ssi: refined over 1 round to 900 spans, then the 20000-step"),
            "one round, singular: {once}"
        );
        let halving = |earlier: usize| {
            SsiError::RefinementExhausted {
                stop: RefineStop::NothingToHalve {
                    in_band: 2,
                    unsettled: 0,
                    off_domain: 0,
                },
                samples: 348,
                spans: 44,
                refusal: Box::new(SsiError::CertificateLimb {
                    limb: SsiLimb::HullSupChart,
                    margin: MarginDiag::value(2.4e-9),
                }),
                earlier: (0..earlier)
                    .map(|_| RefusedRound {
                        samples: 346,
                        spans: 40,
                        limb: SsiLimb::HullSupChart,
                        margin: RoundMargin::Over(MarginDiag::value(3.1e-9)),
                    })
                    .collect(),
            }
            .to_string()
        };
        for (earlier, opens) in [
            (
                0,
                "ssi: no selected gap of the branch's 348 samples halves (",
            ),
            (
                1,
                "ssi: refined over 1 round to 44 spans, then no refused gap",
            ),
            (
                2,
                "ssi: refined over 2 rounds to 44 spans, then no refused gap",
            ),
        ] {
            let shown = halving(earlier);
            assert!(shown.starts_with(opens), "{earlier} rounds: {shown}");
        }

        // Sign-certain: the lever alone, never a tolerance.
        let tube_extent = format!("Recourse: {}", super::TUBE_EXTENT.lever);
        let roster = roster();
        let ending_of = |name: &str| {
            let (_, error) = roster.iter().find(|(n, _)| *n == name).unwrap();
            (error.ending(Reading::Build), error.ending(Reading::AtRest))
        };
        for (name, build, at_rest) in [
            (
                "exhaustiveness, r3",
                super::EXHAUSTIVENESS_RECOURSE,
                super::EXHAUSTIVENESS_RECOURSE,
            ),
            (
                "exhaustiveness, chart",
                super::EXHAUSTIVENESS_RECOURSE,
                super::EXHAUSTIVENESS_RECOURSE,
            ),
            (
                "cell budget",
                super::CELL_BUDGET_RECOURSE,
                super::CELL_BUDGET_RECOURSE,
            ),
            (
                "step budget, idealized",
                super::STEP_BUDGET_IDEALIZED_RECOURSE,
                super::STEP_BUDGET_IDEALIZED_RECOURSE,
            ),
            (
                "step budget, curvature",
                super::STEP_BUDGET_CURVATURE_RECOURSE,
                super::STEP_BUDGET_CURVATURE_RECOURSE,
            ),
            ("seed", super::SEED_RECOURSE, super::SEED_RECOURSE),
            (
                "seed off domain",
                super::SEED_OFF_DOMAIN_RECOURSE,
                super::SEED_OFF_DOMAIN_RECOURSE,
            ),
            (
                "seed in node",
                super::SEED_IN_NODE_RECOURSE,
                super::SEED_IN_NODE_RECOURSE,
            ),
            ("node unisolated", NOT_YET_ENDING, NOT_YET_ENDING),
            (
                "node touches",
                KERNEL_DEFECT_ENDING,
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            (
                "step refinement",
                KERNEL_LIMIT_RECOURSE,
                KERNEL_LIMIT_RECOURSE,
            ),
            // A settle stopped past K·ε is a sign-certain miss: a defect
            // at rest, the kernel's limit at a build.
            (
                "step refinement, missed",
                KERNEL_LIMIT_RECOURSE,
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            (
                "end not on locus, missed",
                KERNEL_LIMIT_RECOURSE,
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            (
                "march short of fit, missed",
                KERNEL_LIMIT_RECOURSE,
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            ("tube ladder", tube_extent.as_str(), tube_extent.as_str()),
            (
                "tube probe",
                KERNEL_DEFECT_ENDING,
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            ("tube probe, refused", NOT_YET_ENDING, NOT_YET_ENDING),
            // A foot that would not settle was never read: undecided, so
            // never a miss and never a defect, at either reading.
            ("foot point", NOT_YET_ENDING, NOT_YET_ENDING),
            (
                "fit, short",
                KERNEL_DEFECT_ENDING,
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            ("fit, chord", KERNEL_LIMIT_RECOURSE, KERNEL_LIMIT_RECOURSE),
            (
                "fit, tolerance",
                KERNEL_DEFECT_ENDING,
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            ("unsupported, routing", NOT_YET_ENDING, NOT_YET_ENDING),
            ("unsupported, pcurve", NOT_YET_ENDING, NOT_YET_ENDING),
            ("carrier enclosure", NOT_YET_ENDING, NOT_YET_ENDING),
            ("carrier domain", NOT_YET_ENDING, NOT_YET_ENDING),
            (
                "wall collapsed",
                super::WALL_COLLAPSED_RECOURSE,
                super::WALL_COLLAPSED_RECOURSE,
            ),
            (
                "pcurve tangent",
                KERNEL_DEFECT_ENDING,
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            (
                "wrong lane",
                super::WRONG_LANE_RECOURSE,
                super::WRONG_LANE_RECOURSE,
            ),
            (
                "side sign budget, side",
                super::SIDE_SIGN_BUDGET_RECOURSE,
                super::SIDE_SIGN_BUDGET_RECOURSE,
            ),
            (
                "side sign budget, curve",
                super::SIDE_SIGN_BUDGET_RECOURSE,
                super::SIDE_SIGN_BUDGET_RECOURSE,
            ),
            (
                "end not on locus",
                KERNEL_LIMIT_RECOURSE,
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                "crossing unmatched",
                KERNEL_LIMIT_RECOURSE,
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                "crossing unmatched, seed",
                KERNEL_LIMIT_RECOURSE,
                KERNEL_LIMIT_RECOURSE,
            ),
            (
                "march short of fit",
                KERNEL_LIMIT_RECOURSE,
                KERNEL_LIMIT_RECOURSE,
            ),
            // A miss read beside a gap that settled off the wall is not the
            // stop's whole reading: no single value states it, so it is no
            // defect at rest.
            (
                "march short of fit, missed off the wall",
                KERNEL_LIMIT_RECOURSE,
                KERNEL_LIMIT_RECOURSE,
            ),
            ("unsupported, side", NOT_YET_ENDING, NOT_YET_ENDING),
            (
                "chart row",
                KERNEL_DEFECT_ENDING,
                KERNEL_OR_FILE_DEFECT_ENDING,
            ),
            (
                "refinement exhausted, step budget, stall",
                super::STEP_BUDGET_STALL_RECOURSE,
                super::STEP_BUDGET_STALL_RECOURSE,
            ),
            (
                "refinement exhausted, step budget, size",
                super::STEP_BUDGET_CURVATURE_RECOURSE,
                super::STEP_BUDGET_CURVATURE_RECOURSE,
            ),
        ] {
            assert_eq!(
                ending_of(name),
                (build.to_owned(), at_rest.to_owned()),
                "{name}: at a build, then at rest"
            );
        }

        let mut reached = [false; ARMS];
        let mut problems = Vec::new();
        for (name, error) in &roster {
            reached[arm(error)] = true;
            let shown = error.to_string();
            let ending = error.ending(Reading::Build);
            let rendered = error.render(Reading::Build);
            assert_eq!(rendered, format!("{shown}. {ending}"), "{name}");
            assert!(
                !shown.contains("Recourse") && !shown.contains("no way through"),
                "{name}: payload only: {shown}"
            );
            problems.extend(test_utils::refusal::problems(
                name,
                &rendered,
                &["ssi"],
                false,
            ));
        }
        assert!(problems.is_empty(), "{problems:#?}");
        let missing: Vec<usize> = (0..ARMS).filter(|i| !reached[*i]).collect();
        assert!(missing.is_empty(), "arms with no roster row: {missing:?}");
    }

    /// **A chord the running total absorbs ties two parameters**, and
    /// the fit refuses the trace as `ParamCountMismatch`: finite, distinct
    /// points along a line, one chord of which (1e-17 m) is below the
    /// rounding of the running length. It ends in the last resort. The tie is
    /// beside the start, where one of the two is a knot of the cubic, and in
    /// the middle, where both are.
    ///
    /// Mutant: the parameters not checked before they are knots (`fit::dense`).
    /// Either tie answers `ParamOffSupport`, which ends as a defect.
    #[test]
    fn an_absorbed_chord_refuses_the_fit_in_the_last_resort() {
        for (tied, count) in [(1, 5), (4, 9)] {
            let points: Vec<[f64; 3]> = (0..count)
                .map(|i| match i {
                    i if i <= tied => [f64::from(i), 0.0, 0.0],
                    i if i == tied + 1 => [f64::from(tied), 1e-17, 0.0],
                    i => [f64::from(i - 1), 0.0, 0.0],
                })
                .collect();
            let error = super::fit::Followed::of(
                &super::march::tests::FixedSpeedR3::at_speed(1.0),
                &points,
                super::BranchEnd::Cut,
            )
            .err();
            assert!(
                matches!(
                    error,
                    Some(SsiError::Fit(geom::FitError::ParamCountMismatch { .. }))
                ),
                "tied after {tied}: {error:?}"
            );
            assert_eq!(
                error.map(|e| e.ending(Reading::Build)).as_deref(),
                Some(KERNEL_LIMIT_RECOURSE),
                "tied after {tied}"
            );
        }
    }

    /// How many arms [`SsiError`] has: [`arm`]'s numbering.
    const ARMS: usize = 56;

    /// Each arm's number. No wildcard: a new arm does not compile until
    /// it is numbered, and [`each_ssi_ending_is_its_decisions`] then
    /// asks the roster to reach it.
    fn arm(error: &SsiError) -> usize {
        match error {
            SsiError::TransversalityBand { .. } => 0,
            SsiError::PairTangent { .. } => 1,
            SsiError::OperandNotFinite { .. } => 2,
            SsiError::ExhaustivenessInconclusive(_) => 3,
            SsiError::FloorUnresolvable(_) => 4,
            SsiError::CellBudget { .. } => 5,
            SsiError::StepBudget { .. } => 6,
            SsiError::StepCollapsed { .. } => 7,
            SsiError::StepUnusable { .. } => 8,
            SsiError::SeedRefinementFailed { .. } => 9,
            SsiError::StepRefinementFailed { .. } => 10,
            SsiError::SelfCrossingLocus { .. } => 11,
            SsiError::CertificateLimb { .. } => 12,
            SsiError::TubeLadderEmpty { .. } => 13,
            SsiError::TubeProbeSilent { .. } => 14,
            SsiError::TubeStraddles { .. } => 15,
            SsiError::FootPointInconclusive { .. } => 16,
            SsiError::Fit(_) => 17,
            SsiError::TraceUnresolved { .. } => 18,
            SsiError::UnsupportedCertificate { .. } => 19,
            SsiError::ChartSpeed(_) => 20,
            SsiError::TubeDegenerate(_) => 21,
            SsiError::WrongLane { .. } => 22,
            SsiError::Escalated { .. } => 23,
            SsiError::CertificateEscalated { .. } => 24,
            SsiError::DomainUnusable { .. } => 25,
            SsiError::InvalidMarchTol { .. } => 26,
            SsiError::MarchTolMismatch { .. } => 27,
            SsiError::SeedOffDomain { .. } => 28,
            SsiError::BoundaryGraze { .. } => 29,
            SsiError::BoundaryTangent { .. } => 30,
            SsiError::EndNotOnLocus { .. } => 31,
            SsiError::CrossingUnmatched { .. } => 32,
            SsiError::ShortBranchUncertified { .. } => 33,
            SsiError::SeedOutsideChartTube { .. } => 34,
            SsiError::TubeNotOneArc { .. } => 35,
            SsiError::RefinementExhausted { .. } => 36,
            SsiError::MarchStepInBand { .. } => 37,
            SsiError::MarchShortOfFit { .. } => 38,
            SsiError::SideSignBudget { .. } => 39,
            SsiError::ChartRow { .. } => 40,
            SsiError::PairBoundaryUnresolved { .. } => 41,
            SsiError::SeedOutsideTube { .. } => 42,
            SsiError::CarrierEnclosure(_) => 43,
            SsiError::CoincidentTori => 44,
            SsiError::PairRowTangent => 45,
            SsiError::DegenerateCone { .. } => 46,
            SsiError::SideCoincidence { .. } => 47,
            SsiError::SeedInNode { .. } => 48,
            SsiError::NodeGradesExhausted { .. } => 49,
            SsiError::NodeUnisolated { .. } => 50,
            SsiError::NodeTouches { .. } => 51,
            SsiError::CarrierDomain(_) => 52,
            SsiError::WallImage(_) => 53,
            SsiError::HermiteCandidate { .. } => 54,
            SsiError::SectionSpent(_) => 55,
        }
    }

    /// One representative payload per arm, and both forms of an arm
    /// whose payload changes the sentence: the longest a door raises
    /// where the payload is a sentence of its own.
    fn roster() -> Vec<(&'static str, SsiError)> {
        use super::{
            ChartAxis, ChartSpeedRefusal, DomainField, ExhaustLane, ExhaustivenessRefusal,
            FloorFault, FloorKind, FloorRefusal, OperandDatum, RefineStop, SSI_MAX_CELLS,
            SSI_MAX_STEPS, StepBound, StepCap, StepFault, TubeDegeneracy,
        };
        use crate::ssi::BandVerdict;
        let zero = Refused::Zero(Classified {
            margin: MarginDiag::value(5e-10),
            band: band(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
        });
        let in_band = cause(MarginDiag::value(5e-9));
        let undecided = || {
            super::march::MarchTol::of(band())
                .unsettled(3.0 * band().zero(), super::SettleStop::Cap)
        };
        let missed = || {
            super::march::MarchTol::of(band())
                .unsettled(20.0 * band().zero(), super::SettleStop::Cap)
        };
        let inconclusive = |lane| {
            SsiError::ExhaustivenessInconclusive(ExhaustivenessRefusal {
                lane,
                cell_width: 6.25e-10,
                floor: 1e-9,
                examined: 199_999,
            })
        };
        let chart = ExhaustLane::Chart {
            speed: geom_core::SupSpeed::new(2.0),
        };
        let bottom = super::ChartSide {
            fixed: ChartAxis::V,
            end: super::ChartEnd::Low,
        };
        vec![
            (
                "transversality",
                SsiError::TransversalityBand {
                    sin_theta: 5e-10,
                    arm: 1.0,
                    lever: crate::ssi::PointLever::Extent,
                    sigma_min: 1e-10,
                    verdict: zero,
                },
            ),
            (
                "pair tangent",
                SsiError::PairTangent {
                    pair: super::TangentPair::CylinderSphere,
                    verdict: zero,
                },
            ),
            ("coincident tori", SsiError::CoincidentTori),
            (
                "cone",
                SsiError::DegenerateCone {
                    what: "the cone's half-angle is a right angle within the tolerance",
                },
            ),
            (
                "operand",
                SsiError::OperandNotFinite {
                    operand: "first operand",
                    datum: OperandDatum::Field(geom::SurfaceDatum::Origin),
                },
            ),
            ("exhaustiveness, r3", inconclusive(ExhaustLane::R3)),
            ("exhaustiveness, chart", inconclusive(chart)),
            (
                "floor",
                SsiError::FloorUnresolvable(FloorRefusal {
                    lane: chart,
                    floor: FloorKind::Accounting,
                    meters: 1e-9,
                    width: 5e-10,
                    fault: FloorFault::BelowResolution {
                        resolution: 2.2e-16,
                        reach: 1.0,
                    },
                }),
            ),
            (
                "cell budget",
                SsiError::CellBudget {
                    budget: SSI_MAX_CELLS,
                },
            ),
            (
                "step budget, idealized",
                SsiError::StepBudget {
                    mode: super::StepperMode::Idealized.name(),
                    budget: SSI_MAX_STEPS,
                    bound: StepBound::Cap(StepCap::Idealized),
                },
            ),
            (
                "step budget, diagonal",
                SsiError::StepBudget {
                    mode: super::StepperMode::Realized.name(),
                    budget: SSI_MAX_STEPS,
                    bound: StepBound::Cap(StepCap::Diagonal),
                },
            ),
            (
                "refinement exhausted, band",
                SsiError::RefinementExhausted {
                    stop: RefineStop::NothingToHalve {
                        in_band: 2,
                        unsettled: 0,
                        off_domain: 0,
                    },
                    samples: 348,
                    spans: 44,
                    refusal: Box::new(SsiError::CertificateLimb {
                        limb: SsiLimb::HullSupChart,
                        margin: MarginDiag::value(2.4e-9),
                    }),
                    earlier: vec![RefusedRound {
                        samples: 346,
                        spans: 40,
                        limb: SsiLimb::HullSupChart,
                        margin: RoundMargin::Over(MarginDiag::value(3.1e-9)),
                    }],
                },
            ),
            (
                "refinement exhausted, step budget, size",
                SsiError::RefinementExhausted {
                    stop: RefineStop::StepBudget {
                        budget: SSI_MAX_STEPS,
                        trend: ResidualTrend::Falling,
                    },
                    samples: 17_375,
                    spans: 640,
                    refusal: Box::new(SsiError::CertificateLimb {
                        limb: SsiLimb::HullSupChart,
                        margin: MarginDiag::value(2.15e-11),
                    }),
                    earlier: vec![RefusedRound {
                        samples: 10_337,
                        spans: 320,
                        limb: SsiLimb::HullSupChart,
                        margin: RoundMargin::Over(MarginDiag::value(1.30e-10)),
                    }],
                },
            ),
            (
                // The shape a stall takes: limb 2 in band
                // round after round, the longest the wall renders.
                "refinement exhausted, step budget, stall",
                SsiError::RefinementExhausted {
                    stop: RefineStop::StepBudget {
                        budget: SSI_MAX_STEPS,
                        trend: ResidualTrend::Stalled,
                    },
                    samples: 14_965,
                    spans: 640,
                    refusal: Box::new(SsiError::CertificateEscalated {
                        limb: SsiLimb::HullSupChart,
                        cause: in_band,
                    }),
                    earlier: (0..4)
                        .map(|k| RefusedRound {
                            samples: 4_245 << k,
                            spans: 80 << k,
                            limb: SsiLimb::HullSupChart,
                            margin: RoundMargin::InBand(MarginDiag::value(1.6e-14)),
                        })
                        .collect(),
                },
            ),
            (
                "step budget, curvature",
                SsiError::StepBudget {
                    mode: super::StepperMode::Realized.name(),
                    budget: SSI_MAX_STEPS,
                    bound: StepBound::Curvature,
                },
            ),
            (
                "step collapsed",
                SsiError::StepCollapsed {
                    mode: super::StepperMode::Realized.name(),
                    step_meters: 5e-10,
                    speed: 1.0,
                },
            ),
            (
                "step unusable",
                SsiError::StepUnusable {
                    mode: super::StepperMode::Realized.name(),
                    speed: 1e-300,
                    fault: StepFault::DoesNotMove,
                },
            ),
            (
                "seed",
                SsiError::SeedRefinementFailed {
                    mode: super::StepperMode::Idealized.name(),
                    unsettled: undecided(),
                },
            ),
            (
                "seed off domain",
                SsiError::SeedOffDomain {
                    mode: super::StepperMode::Realized.name(),
                    margin: -1.15e-3,
                },
            ),
            (
                "seed in node",
                SsiError::SeedInNode {
                    mode: super::StepperMode::Realized.name(),
                    node: 0,
                    depth: 1.05e-2,
                },
            ),
            (
                "node unisolated",
                SsiError::NodeUnisolated {
                    node: 1,
                    half: 1.6e-3,
                    reading: super::CrossingRefusal::PartnerUndecided,
                },
            ),
            (
                "node touches",
                SsiError::NodeTouches {
                    node: 1,
                    half: 1.6e-3,
                },
            ),
            (
                "step refinement",
                SsiError::StepRefinementFailed {
                    mode: super::StepperMode::Realized.name(),
                    step_meters: 1e-3,
                    unsettled: undecided(),
                },
            ),
            (
                "step refinement, missed",
                SsiError::StepRefinementFailed {
                    mode: super::StepperMode::Realized.name(),
                    step_meters: 1e-3,
                    unsettled: missed(),
                },
            ),
            (
                "self crossing",
                SsiError::SelfCrossingLocus {
                    cos_phi: -1.0,
                    arc_length: 1.0,
                },
            ),
            (
                "limb",
                SsiError::CertificateLimb {
                    limb: SsiLimb::HullSupChart,
                    margin: MarginDiag::value(3e-9),
                },
            ),
            (
                "tube ladder",
                SsiError::TubeLadderEmpty {
                    extent: 1e-8,
                    floor: 8e-9,
                },
            ),
            (
                "tube probe",
                SsiError::TubeProbeSilent {
                    rungs: 6,
                    refused: 0,
                },
            ),
            (
                "tube probe, refused",
                SsiError::TubeProbeSilent {
                    rungs: 6,
                    refused: 6,
                },
            ),
            (
                "node grades exhausted",
                SsiError::NodeGradesExhausted {
                    levels: 5,
                    refusal: Box::new(SsiError::TubeProbeSilent {
                        rungs: 6,
                        refused: 6,
                    }),
                },
            ),
            (
                "tube not one arc, count",
                SsiError::TubeNotOneArc {
                    rungs: 3,
                    cause: super::OneArcRefusal::Count { solutions: 4 },
                },
            ),
            (
                "tube not one arc, unlinked",
                SsiError::TubeNotOneArc {
                    rungs: 3,
                    cause: super::OneArcRefusal::Unlinked,
                },
            ),
            (
                "tube not one arc, short",
                SsiError::TubeNotOneArc {
                    rungs: 3,
                    cause: super::OneArcRefusal::Short,
                },
            ),
            (
                "tube straddles",
                SsiError::TubeStraddles {
                    verdict: zero,
                    boxes: 12,
                    stop: None,
                },
            ),
            (
                "foot point",
                SsiError::FootPointInconclusive {
                    t: 0.5,
                    last_distance: 1e-6,
                },
            ),
            (
                "fit, short",
                SsiError::Fit(geom::FitError::TooFewPoints { have: 3, need: 4 }),
            ),
            (
                "fit, chord",
                SsiError::Fit(geom::FitError::DegenerateChord { index: 5 }),
            ),
            (
                "fit, tolerance",
                SsiError::Fit(geom::FitError::InvalidTolerance { tolerance: -1.0 }),
            ),
            (
                "trace unresolved",
                SsiError::TraceUnresolved {
                    samples: 1,
                    step: 3.125,
                },
            ),
            (
                "unsupported, routing",
                SsiError::UnsupportedCertificate {
                    what: super::certify::CHART_TUBE_NEEDS_FORM,
                },
            ),
            (
                "unsupported, pcurve",
                SsiError::UnsupportedCertificate {
                    what: super::certify::NURBS_LIMBS_NEED_PCURVE,
                },
            ),
            (
                "carrier enclosure",
                SsiError::CarrierEnclosure(crate::CarrierEnclosureRefusal {
                    kind: geom::CurveKind::Spiric,
                    span: (3.1, 3.2),
                }),
            ),
            (
                "carrier domain",
                SsiError::CarrierDomain(crate::CarrierDomainRefusal {
                    lo: 1.0e300,
                    hi: 1.0e300 + 1.0e285,
                    fault: crate::CarrierDomainFault::Merge,
                }),
            ),
            (
                "hermite candidate",
                SsiError::HermiteCandidate {
                    what: super::ends::HERMITE_IMAGE_ENDS,
                },
            ),
            (
                "wall image, off the wall",
                SsiError::WallImage(crate::WallImageStop::OffWall {
                    t: 0.3,
                    distance: 1.0e-3,
                    margin: MarginDiag::value(1.0e-3),
                    every_sheet: true,
                }),
            ),
            (
                "wall image, ambiguous branch",
                SsiError::WallImage(crate::WallImageStop::AmbiguousBranch {
                    t: 0.5,
                    apart: 7.8e-9,
                }),
            ),
            (
                "wall image, out of rounds",
                SsiError::WallImage(crate::WallImageStop::Spent(
                    geom_core::work::Allowed::fixed(crate::carrier_image::IMAGE_ROUNDS).ran_out(24),
                )),
            ),
            (
                "section, out of cells",
                SsiError::SectionSpent(
                    geom_core::work::Allowed::fixed(crate::pair_section::ruling::CELLS)
                        .ran_out(1 << 15),
                ),
            ),
            (
                "chart speed",
                SsiError::ChartSpeed(ChartSpeedRefusal::NotFinite { axis: ChartAxis::V }),
            ),
            (
                "wall collapsed",
                SsiError::TubeDegenerate(TubeDegeneracy::WallConstantAcrossLocus),
            ),
            (
                "pcurve tangent",
                SsiError::TubeDegenerate(TubeDegeneracy::PcurveTangentUnusable),
            ),
            (
                "wrong lane",
                SsiError::WrongLane {
                    expected: "a plane and a NURBS surface traced on the wall's chart",
                },
            ),
            (
                "graze",
                SsiError::BoundaryGraze {
                    side: Some(bottom),
                    bracket: (0.4999, 0.5001),
                    verdict: BandVerdict::Refused(zero),
                },
            ),
            (
                "graze, curve",
                SsiError::BoundaryGraze {
                    side: None,
                    bracket: (0.4999, 0.5001),
                    verdict: BandVerdict::Undecided(cause(MarginDiag::value(5e-9))),
                },
            ),
            (
                "boundary tangent",
                SsiError::BoundaryTangent {
                    side: bottom,
                    verdict: BandVerdict::Refused(zero),
                },
            ),
            (
                "side coincidence",
                SsiError::SideCoincidence {
                    side: bottom,
                    verdict: BandVerdict::Undecided(in_band),
                },
            ),
            (
                "side sign budget, side",
                SsiError::SideSignBudget {
                    side: Some(bottom),
                    halvings: 200_000,
                },
            ),
            (
                "side sign budget, curve",
                SsiError::SideSignBudget {
                    side: None,
                    halvings: 200_000,
                },
            ),
            (
                "end not on locus",
                SsiError::EndNotOnLocus {
                    side: bottom,
                    bracket: (0.25, 0.25 + 1e-9),
                    unsettled: undecided(),
                },
            ),
            (
                "end not on locus, missed",
                SsiError::EndNotOnLocus {
                    side: bottom,
                    bracket: (0.25, 0.25 + 1e-9),
                    unsettled: missed(),
                },
            ),
            (
                "crossing unmatched",
                SsiError::CrossingUnmatched {
                    from: Some(super::BoundaryPoint {
                        chart: super::BoundaryChart::Second,
                        side: bottom,
                        t: 0.25,
                    }),
                },
            ),
            (
                "crossing unmatched, seed",
                SsiError::CrossingUnmatched { from: None },
            ),
            (
                "short branch",
                SsiError::ShortBranchUncertified {
                    length: 3e-8,
                    limb: Some(Box::new(SsiError::CertificateLimb {
                        limb: SsiLimb::OnLocus,
                        margin: MarginDiag::value(3e-9),
                    })),
                    verdict: BandVerdict::Undecided(cause(MarginDiag::value(6e-9))),
                    bounded_by: super::BranchBound::Wall,
                },
            ),
            (
                "short branch, zero",
                SsiError::ShortBranchUncertified {
                    length: 3e-9,
                    limb: None,
                    verdict: BandVerdict::Refused(zero),
                    bounded_by: super::BranchBound::Slab,
                },
            ),
            (
                "march short of fit",
                SsiError::MarchShortOfFit {
                    samples: 2,
                    in_band: 0,
                    unsettled: 1,
                    off_domain: 0,
                    reading: Some(undecided().verdict),
                },
            ),
            (
                "march short of fit, missed",
                SsiError::MarchShortOfFit {
                    samples: 2,
                    in_band: 0,
                    unsettled: 1,
                    off_domain: 0,
                    reading: Some(missed().verdict),
                },
            ),
            (
                "march short of fit, missed off the wall",
                SsiError::MarchShortOfFit {
                    samples: 2,
                    in_band: 0,
                    unsettled: 1,
                    off_domain: 1,
                    reading: Some(missed().verdict),
                },
            ),
            (
                "march step in band",
                SsiError::MarchStepInBand {
                    verdict: BandVerdict::Undecided(cause(MarginDiag::value(6e-9))),
                    limb: Box::new(SsiError::CertificateLimb {
                        limb: SsiLimb::OnLocus,
                        margin: MarginDiag::value(3e-9),
                    }),
                },
            ),
            (
                "unsupported, side",
                SsiError::UnsupportedCertificate {
                    what: super::exhaust::SIDE_ENCLOSURE_REFUSED,
                },
            ),
            (
                "chart row",
                SsiError::ChartRow {
                    source: geom_core::spline::Built::new(
                        geom_core::spline::SplineError::ControlCountMismatch {
                            control: 3,
                            expected: 4,
                        },
                    ),
                },
            ),
            (
                "pair boundary",
                SsiError::PairBoundaryUnresolved {
                    pieces: 262_144,
                    cause: super::PairBoundaryCause::Unresolved,
                },
            ),
            (
                "pair boundary budget",
                SsiError::PairBoundaryUnresolved {
                    pieces: 262_144,
                    cause: super::PairBoundaryCause::Budget,
                },
            ),
            (
                "pair boundary cover",
                SsiError::PairBoundaryUnresolved {
                    pieces: 262_144,
                    cause: super::PairBoundaryCause::CoverUnread,
                },
            ),
            (
                "pair boundary corner",
                SsiError::PairBoundaryUnresolved {
                    pieces: 262_144,
                    cause: super::PairBoundaryCause::CornerUnsigned,
                },
            ),
            ("pair row tangent", SsiError::PairRowTangent),
            (
                "seed outside tube",
                SsiError::SeedOutsideTube {
                    state: [0.25, 0.5, 0.75, 0.5],
                },
            ),
            (
                "seed outside chart tube",
                SsiError::SeedOutsideChartTube { state: [0.75, 0.5] },
            ),
            (
                "escalated",
                SsiError::Escalated {
                    decision: TraceDecision::TransversalityArm,
                    cause: in_band,
                },
            ),
            (
                "limb escalated",
                SsiError::CertificateEscalated {
                    limb: SsiLimb::Tube,
                    cause: in_band,
                },
            ),
            (
                "domain",
                SsiError::DomainUnusable {
                    field: DomainField::FloorScale,
                    value: -1.0,
                },
            ),
            ("march tol", SsiError::InvalidMarchTol { value: -1.0 }),
            (
                "march tol mismatch",
                SsiError::MarchTolMismatch {
                    marched: 1e-9,
                    band_zero: 2e-9,
                },
            ),
        ]
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod budget_tests {
    use geom::{NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Vec3};

    use super::{SsiDomain, SsiError, plane_nurbs_ssi_within, trace_plane_nurbs_within};

    /// **A chart-lane branch marched both ways from its seed holds no
    /// more steps than its budget.** The tilt cut of the dome `W(1)`
    /// through the seed `(0.5, 0.1464)`, at ε 1e-9, under budgets around
    /// the least it is traced under. On this lane a march that leaves the
    /// wall's rectangle does not store its last step, so the first half
    /// is charged its steps, not its stored samples: at the least budget
    /// the branch holds at most that many gaps, and one step fewer
    /// refuses, naming the branch's budget.
    #[test]
    fn a_chart_branch_marched_both_ways_holds_its_step_budget() {
        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control = (0..9)
            .map(|n| {
                let (i, j) = (n / 3, n % 3);
                let y = if (i, j) == (1, 1) { -1.0 } else { 0.0 };
                Point3::new(f64::from(i) / 2.0, y, f64::from(j) / 2.0)
            })
            .collect();
        let wall = NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap();
        let s2 = std::f64::consts::FRAC_1_SQRT_2;
        let at = Point3::new(0.5, -1.0 / 8.0, 0.5);
        let plane = Surface::Plane {
            frame: geom::Frame::new(at, Vec3::new(s2, s2, 0.0), Vec3::new(0.0, 0.0, 1.0)),
        };
        let dom = SsiDomain {
            center: at,
            half_extent: 2.0,
            extent: 1.0,
            floor_scale: 1.0,
        };
        let band = Band::new(1e-9, 1e-8).unwrap();
        let run = |budget| {
            trace_plane_nurbs_within(&plane, &wall, ((0.5, 0.1464), dom), 1e-9, band, budget)
        };
        let gaps = |budget| match run(budget) {
            Ok((carrier, _, _)) => Some(carrier.control().len() - 1),
            Err(SsiError::StepBudget { budget: named, .. }) => {
                assert_eq!(named, budget, "the branch's budget, named");
                None
            }
            Err(e) => panic!("under {budget} steps: {e}"),
        };
        // The least budget the branch is traced under.
        let (mut lo, mut hi) = (1usize, 4096usize);
        assert!(gaps(hi).is_some(), "traced under {hi} steps");
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if gaps(mid).is_some() {
                hi = mid
            } else {
                lo = mid
            }
        }
        assert!(hi > 100, "a marched branch, not a short one: {hi} steps");
        let held = gaps(hi).unwrap();
        assert!(held <= hi, "{held} gaps under a budget of {hi}");
        assert!(gaps(hi - 1).is_none(), "{} steps refuses", hi - 1);
    }

    /// The Bernstein coefficients on `[0, 1]` of degree `n` of the
    /// polynomial `Σ c[k]·tᵏ`, of at most that degree.
    fn bernstein(c: &[f64], n: usize) -> Vec<f64> {
        let binom = geom_core::spline::pieces::binomial_rounded;
        (0..=n)
            .map(|i| {
                (0..=i.min(c.len() - 1))
                    .map(|k| binom(i, k) / binom(n, k) * c[k])
                    .sum()
            })
            .collect()
    }

    /// The graph wall `(u, v, a·(a − g))`, `a = v − 0.4 − ψ(u)`, `ψ = 0` for
    /// `u ≤ ½` and `β(u − ½)²` after, in closed form: degree 4 in `u`
    /// with a triple knot at ½ (C¹, as `ψ` is), 2 in `v`. The plane
    /// `z = 0` cuts it in two branches `g` apart, straight and then
    /// bending, the wall's slope across them `g`.
    fn bend_pair(g: f64, beta: f64) -> NurbsSurface<f64> {
        // `a·(a − g)` in the piece's `s ∈ [0, 1]`, `ψ = b·s²` there, as
        // coefficients of `vʲ` per power of `s`: `a = v − w`, `w = 0.4 + b·s²`.
        let piece = |b: f64| -> Vec<[f64; 3]> {
            // (v − w)² − g(v − w) = v² − (2w + g)v + w(w + g)
            let w = [0.4, 0.0, b, 0.0, 0.0];
            let ww = [0.16, 0.0, 0.8 * b, 0.0, b * b];
            (0..5)
                .map(|k| {
                    [
                        ww[k] + g * w[k],
                        -2.0 * w[k] - if k == 0 { g } else { 0.0 },
                        if k == 0 { 1.0 } else { 0.0 },
                    ]
                })
                .collect()
        };
        let net = |b: f64| -> Vec<[f64; 3]> {
            let p = piece(b);
            let by_v: Vec<[f64; 3]> = p
                .iter()
                .map(|c| {
                    let r = bernstein(c, 2);
                    [r[0], r[1], r[2]]
                })
                .collect();
            let cols: Vec<Vec<f64>> = (0..3)
                .map(|j| bernstein(&by_v.iter().map(|r| r[j]).collect::<Vec<_>>(), 4))
                .collect();
            (0..5)
                .map(|i| [cols[0][i], cols[1][i], cols[2][i]])
                .collect()
        };
        let (left, right) = (net(0.0), net(beta * 0.25));
        let xs = [0.0, 0.125, 0.25, 0.375, 0.625, 0.75, 0.875, 1.0];
        let rows = left[..4].iter().chain(&right[1..]);
        let control = xs
            .iter()
            .zip(rows)
            .flat_map(|(&x, z)| (0..3).map(move |j| Point3::new(x, j as f64 / 2.0, z[j])))
            .collect();
        let ku = vec![
            0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.5, 0.5, 1.0, 1.0, 1.0, 1.0, 1.0,
        ];
        let wall = NurbsSurface::new(
            KnotVector::clamped(ku, 4).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            control,
            vec![1.0; 24],
        )
        .unwrap();
        for k in 0..=20 {
            for l in 0..=20 {
                let (u, v) = (f64::from(k) / 20.0, f64::from(l) / 20.0);
                let a = v
                    - 0.4
                    - if u <= 0.5 {
                        0.0
                    } else {
                        beta * (u - 0.5) * (u - 0.5)
                    };
                let miss = (wall.eval(u, v).z - a * (a - g)).abs();
                assert!(
                    miss < 1e-12,
                    "the bend pair is exact: {miss:e} at ({u}, {v})"
                );
            }
        }
        wall
    }

    /// **A sliver pair refuses on few tries.** The two branches of
    /// [`bend_pair`] 1e-4 m apart, straight and then bending by
    /// `−½(u − ½)²`: the wall's slope across them is 1e-4, so no tube
    /// around either is proved clear of the other: the tube's enclosure
    /// straddles, and the certificate escalates, at ε 1e-6. Each march's step is the curvature's, kept by
    /// its residual and restarted at twice the last kept, so the refusal
    /// comes under a budget of 40 tries a branch, every halving counted
    /// (20 spend it).
    #[test]
    fn a_sliver_bend_pair_refuses_on_few_tries() {
        let wall = bend_pair(1e-4, -0.5);
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let dom = SsiDomain {
            center: Point3::new(0.5, 0.5, 0.0),
            half_extent: 3.0,
            extent: 1.0,
            floor_scale: 1.0,
        };
        let band = Band::new(1e-6, 1e-5).unwrap();
        let run = |budget| plane_nurbs_ssi_within(&plane, &wall, dom, band, budget);
        assert!(
            matches!(run(20), Err(SsiError::StepBudget { .. })),
            "20 tries a branch spend the budget"
        );
        match run(40) {
            Err(e) if e.tube_enclosure_undecided() => {}
            other => {
                panic!("under 40 tries a branch: expected the tube's escalation, got {other:?}")
            }
        }
    }
}

/// The unit ball about the origin and the rod of radius 0.3 about the `z`
/// axis, a slab holding both, and the two circles they meet in as the ℝ³
/// march finds them at ε 1e-6, ball first.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
pub(crate) fn tests_of_two_loops() -> ([Surface<f64>; 2], SsiDomain, Vec<SsiBranch>) {
    let frame = geom::Frame::new(
        Point3::origin(),
        geom_core::Vec3::unit_z(),
        geom_core::Vec3::unit_x(),
    );
    let radius = |r| geom::Radius::fixture(r, geom_core::Tol::witness());
    let ball = Surface::Sphere {
        frame,
        radius: radius(1.0),
    };
    let rod = Surface::Cylinder {
        frame,
        radius: radius(0.3),
    };
    let domain = SsiDomain {
        center: Point3::origin(),
        half_extent: 1.2,
        extent: 1.0,
        floor_scale: 1.0,
    };
    let band = Band::new(1e-6, 1e-5).unwrap();
    let out = implicit_pair_r3(&ball, &rod, domain, band).unwrap();
    assert_eq!(out.branches.len(), 2, "two circles");
    ([ball, rod], domain, out.branches)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod finer_tests {
    use geom_core::Band;

    use super::{certify, finer_marched, tests_of_two_loops};
    use crate::locus_certificate::LocusCertificate;

    /// **A section read again on shorter spans is proved again**
    /// ([`finer_marched`]). Each finer circle has more control points and
    /// the certificate that its own carrier derives, and not the one the
    /// longer spans had; and the finer tubes are accounted for: handed one
    /// circle of the two, a section its march swept refuses the cells the
    /// other leaves over, while one its pose counted is the caller's to
    /// match.
    ///
    /// Red against the old certificate kept beside the finer carrier, and
    /// against no accounting after the halving.
    #[test]
    fn a_section_on_shorter_spans_is_proved_again() {
        let ([ball, rod], domain, branches) = tests_of_two_loops();
        let band = Band::new(1e-6, 1e-5).unwrap();
        let finer = |of: &[super::SsiBranch], swept| {
            finer_marched(of.to_vec(), |_| true, (&ball, &rod), (domain, swept), band)
        };
        let made = finer(&branches, true).unwrap().expect("spans to halve");
        for (old, new) in branches.iter().zip(&made) {
            let points = |b: &super::SsiBranch| b.locus().net().control().len();
            assert!(
                points(new) > points(old),
                "{} to {}",
                points(old),
                points(new)
            );
            let lane = certify::Lane::Spatial {
                pair: (&ball, &rod),
                slab: domain.slab(),
            };
            let own = LocusCertificate::searched(new.carrier().clone(), lane, domain.extent, band)
                .unwrap_or_else(|e| panic!("{:?}", e.error));
            assert_eq!(
                format!("{:?}", new.certificate()),
                format!("{:?}", own.limbs().unwrap()),
                "the finer carrier's own"
            );
            assert_ne!(
                format!("{:?}", new.certificate()),
                format!("{:?}", old.certificate()),
                "the longer spans' would read the same"
            );
        }
        let refused = finer(&branches[..1], true).expect_err("a circle left over");
        assert!(refused.unaccounted(), "{refused:?}");
        assert!(finer(&branches[..1], false).unwrap().is_some());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod crossing_cube_tests {
    use core::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_4};

    use geom::Surface;
    use geom_core::{Band, Point3, Vec3};

    use super::{SsiError, crossing_cube};

    /// **The march's point at a listed crossing is the tangency's zero,
    /// not the listed point** (`crossing_cube`): the 45° cone about `z`
    /// and the rod along `x` about `(0, 0, 1)` of radius `1/√2` cross at
    /// `(0, ½, ½)`; listed `10⁻⁶` off it, as the sweep's estimate may be,
    /// the point stands within `10⁻¹²` of the crossing, in either order.
    /// Listed at the touch of a rod of radius `0.3` resting on the cone at
    /// `(0, 1, 1)`, the widest cube reads a touch, and the refusal names
    /// the disagreement, the node and the reach; listed at a point of the
    /// graze's section clear of its crossings, no cube reads a tangency
    /// down to the seed floor, and the refusal names the node, the reach
    /// and what the narrowest cube read. Red under the point read off the
    /// listed one (the arcs' ends `10⁻⁶` apart from the node's, the
    /// carry's coincidence test), under a touch read as a node, under a
    /// touch refused as a reading not made, and under the cube never
    /// halved (the widest cube's no gradient).
    #[test]
    fn a_crossings_cube_is_about_its_zero() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(FRAC_PI_4),
        ));
        let rod = |origin: Point3<f64>, r: f64| Surface::Cylinder {
            frame: geom::Frame::new(origin, Vec3::unit_x(), Vec3::unit_y()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let graze = rod(Point3::new(0.0, 0.0, 1.0), FRAC_1_SQRT_2);
        let node = Point3::new(0.0, 0.5, 0.5);
        let listed = node + Vec3::new(1.0, -2.0, 2.0).normalize() * 1e-6;
        let half = super::march::node_cube_half(band.escalate(), 10.0);
        // The march's cube over a domain `10⁶` across reaches `1.6` about
        // the node, holding the cone's apex and the rod's axis, where no
        // constraint's gradient stands off zero: the cube halves to one
        // the operator reads.
        let widest = super::march::node_cube_half(band.escalate(), 1e6);
        for pair in [(&cone, &graze), (&graze, &cone)] {
            for half in [half, widest] {
                let point = crossing_cube(pair, (3, listed), half, band).unwrap();
                assert!(
                    (point - node).norm() <= 1e-12,
                    "the point stands {:e} from the crossing, {half:e} across half",
                    (point - node).norm()
                );
            }
        }
        let at = Point3::new(0.0, 1.0, 1.0);
        let normal = Vec3::new(0.0, 1.0, -1.0).normalize();
        let touching = rod(at + normal * 0.3, 0.3);
        let refused = crossing_cube((&cone, &touching), (3, at), half, band);
        assert!(
            matches!(refused, Err(SsiError::NodeTouches { node: 3, half: h }) if h == half),
            "{refused:?}"
        );
        // On the graze's section at `x = 0.3`: `z = ½ + x/√2`.
        let (x, z) = (0.3_f64, 0.5 + 0.3 * FRAC_1_SQRT_2);
        let clear = Point3::new(x, (z * z - x * x).sqrt(), z);
        let refused = crossing_cube((&cone, &graze), (2, clear), half, band);
        assert!(
            matches!(
                refused,
                Err(SsiError::NodeUnisolated {
                    node: 2,
                    half: h,
                    reading: super::CrossingRefusal::NoTangency,
                }) if h == half
            ),
            "{refused:?}"
        );
    }
}
