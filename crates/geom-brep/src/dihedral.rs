//! The dihedral classification predicate — the material wedge-angle
//! predicate's first arrival (tier 3's second half, D1's ratified tier
//! list; the classifier for construction, M2-PLAN PR 3).
//!
//! Given the two surfaces meeting at an edge and a point on the locus,
//! [`classify_dihedral`] classifies the wedge and returns the class as a
//! token that answers only its class's question:
//!
//! - **Transverse** ([`Dihedral::Corner`], a [`Corner`] whose one
//!   question is its sign, [`Corner::convexity`]) — tangent planes
//!   definitely distinct: the edge is a genuine corner, and an
//!   [`crate::EdgeDescription::Intersection`] description is
//!   well-conditioned there (the margin below *is* D2's transversality
//!   margin).
//! - **Smooth** ([`Dihedral::Tangent`], a [`Tangency`] whose one question
//!   is its material pairing, [`Tangency::pairing`]) — tangent planes
//!   coincide at tolerance. This is
//!   UNSIGNED and therefore not a legality verdict: the legal π seam
//!   (coplanar splits, smooth profile joins, seams), the cusp (wedge
//!   0) and the knife slit (2π) all classify `Smooth`, because
//!   coincident tangent planes are all this predicate sees. Signing it
//!   is the material section below. The construction stores a
//!   conventional description (`MappedCurve`/`Seam`).
//! - **Sliver** — the in-band remainder, surfaced as the typed
//!   [`Indeterminate`] escalation (D4 ¶3): near-tangent geometry is
//!   certifiable as neither intrinsic nor conventional, and a
//!   conventional description is not an escape hatch from
//!   ill-conditioned geometry (D2's ratified text).
//!
//! # The material side (D1's tier-3 verdict table)
//!
//! [`DihedralClass`] compares tangent PLANES, so it is unsigned: the
//! cusp (wedge 0), the seam (π) and the knife slit (2π) all read
//! `Smooth`. Signing it takes the faces' material sides — each face's
//! outward normal, its own `∇F` selected by the face's `Face::sense`
//! bit — and that is
//! [`Tangency::pairing`]: aligned normals mean one material
//! side and the legal π seam; opposed normals mean the wedge is one of
//! the two ends. Which end is a SECOND-order fact, and
//! [`crate::TangentJet::material_bend`] is the discriminant — the jet's
//! κ_rel signed into the plus face's outward frame. The whole-edge fold
//! ([`crate::edge_wedge_over`]) composes them over an edge's stations
//! into the table's one enum, [`crate::WedgeVerdict`], and its readers
//! decide legality from that verdict.
//!
//! # The margin and its lever arm (D4 ¶1)
//!
//! Angles mean nothing without a lever arm, so the classified margin is
//! a **displacement in meters**: `sin θ · r`, where θ is the angle
//! between the tangent planes (via implicit-form gradients — never chart
//! normals, so the cone-apex chart poison is unreachable; exactly *at* a
//! surface singularity the gradient is honestly poison and the
//! classification escalates) and `r` is the honest lever arm — the
//! smallest scale over which the angular defect accumulates into a gap:
//!
//! `r = min(curvature arm of s₁, curvature arm of s₂, reach)`
//!
//! The curvature arms ([`crate::curvature_lever_arm`]) are the D4/D2
//! `1/κ_rel` reasoning in conservative per-surface form (min over the
//! two surfaces bounds 1/(κ₁ + κ₂) within a factor 2 — inside the
//! K-band's policy noise); planes contribute `+∞` (no curvature scale).
//! `reach` is the **faces' extent** (D4 ¶1's "face extent for
//! parallelism decisions"): how far the farther of the edge's two faces
//! runs from the edge, which `topo` derives from the body
//! (`topo::wedge_reach`) and every reader of an edge's wedge passes —
//! certification, tier 3's check 4 and the must-carry rule. A dihedral
//! is how far the two faces separate as they leave the edge, so it is
//! bounded by how far the faces run and how they curve, never by how
//! long the edge is: an edge's own extent would read a short arc
//! between large faces at dihedral δ as δ², a wedge the faces open
//! at δ. That tells a tangency from two planes that differ. At a station of
//! an edge a corner is asked for more, that the faces part past the band
//! over the run of the *shorter* of them, however they bend
//! ([`crate::parting`]). `sin θ` is used rather
//! than θ itself: identical to first order where the band lives, exact
//! at the π-coincidence case (antiparallel normals also classify
//! Smooth — tangent *planes*, not oriented normals, are compared), and
//! computable branch-free as `|n₁ × n₂|/(|n₁||n₂|)`.
//!
//! The margin is classified against the run's **linear** band (ε, K·ε):
//! multiplying the angle through its arm in `T` is the profile crate's
//! ratified pattern — no second band, no f64 extraction from `T`.
//!
//! # The collapsed-arm gate (M2 PR 3 fix pass)
//!
//! The margin `sin θ · r` decides the *wedge* only when the arm `r` is
//! itself definitely positive. A collapsed arm (`r` coincident with
//! zero — a zero/sub-ε reach, the cone-apex limit ρ → 0) maps **every**
//! angle into the coincidence band, so classifying there would return a
//! *definite* `Smooth` at what may be a true 90° corner — a definite
//! wrong answer, worse than no answer. The classifier therefore decides
//! the arm first (predicate `geom_brep::WedgeRead::Arm`): definitely positive
//! proceeds; coincident-with-zero **escalates** with the margin the
//! funnel decided (with no displacement scale the wedge question is not
//! validly posed at this site); in-band or poisoned arms escalate
//! through the ordinary decide door. "Arm too small to say" is always
//! an escalation, never a classification, and every door ends it as
//! [`DIHEDRAL_ARM`], the arm's own decision, not the wedge's.
//!
//! # A seam with a spline face
//!
//! A spline face has no implicit form, so [`classify_dihedral`] reads
//! poison on it. [`classify_seam`] reads the same wedge, through the
//! same gate and predicates, with each face read by its kind
//! ([`SeamFace`]): an analytic face as above, a spline face at the
//! point's parameters on its own sheet, which the caller reads off the
//! edge's pcurve on that face (C4) and never off a projection foot,
//! since a foot can land on another sheet of the carrier. There the
//! normal is its chart's `S_u × S_v`, read only where the chart has
//! one ([`crate::regular_jet`], [`crate::chart_normal_at`]): within the
//! band of an irregular point or of a line the normal is not continuous
//! across, the seam escalates [`SeamEscalation::Crease`]. A closed
//! chart's own seam is such a line only where the chart turns a corner
//! there ([`mod@crate::dihedral_side`]'s module docs).
//!
//! Its curvature arm is bracketed, not read. Its upper end is the reach,
//! the fold's own ceiling. Its lower end is a certified lower bound on
//! the chart's length scale at the point ([`crate::NurbsLane::chart_arm`]),
//! whose slack has no bound: a certified curvature bound over-reads a
//! flat chart at uneven speed, a cell the bound refuses anywhere within
//! the arm stops it there, and curvature off the face's trim or near in
//! space but far along the sheet counts. A shorter arm shrinks the margin
//! toward Zero, so the seam reads smooth only where the wedge reads Zero
//! over the upper end, transverse only where it is decided past the band
//! over the lower end, and escalates at the arm between: the slack costs
//! an escalation, never a class. The two faces' arms and the reach are
//! folded in one place for both doors
//! ([`crate::ReachBounds::folded`]).
//!
//! # A spline face's jet
//!
//! The whole-edge fold reads a spline face beside an edge as it reads an
//! analytic one, off the face's jet at each station: an analytic face by
//! its carrier's implicit form at the point, a spline face by its chart's
//! jet at the station's parameters on the face's own sheet, read off the
//! edge's pcurve on that face (C4). Both are one `FaceJet`. Its normal is
//! the implicit gradient or the chart's `S_u × S_v`; its bend along a
//! direction `d̂` of its tangent plane is `d̂ᵀ∇²F d̂ / |∇F|` or
//! `−II(d̂,d̂)/I(d̂,d̂)`, one quantity — the normal curvature along `d̂`
//! toward the normal's negation — so `κ_rel` ([`crate::tangent_jet`]) and
//! the first-order wedge are one reading at a station whichever kinds
//! meet.
//!
//! What the stations read stands for the spans between them beside a
//! spline face only under a bound on how far the faces' normals turn
//! across each span: a spline chart's over its image's boxes of the span,
//! off its cells ([`crate::NurbsLane::window_normal_turn`]), an analytic
//! face's along the carrier by its least principal radius. The sine of a
//! crease the stations agree on keeps its sign across a span the faces'
//! turns and the carrier's own do not exhaust, decided at the stations'
//! arm (`geom_brep::WedgeChartRead::Span`, `crate::WedgeWalk`'s `covers`); where some
//! span is not carried the fold escalates at [`WedgeRung::Span`]. A
//! tangency is not carried: a seam or an end beside a spline face
//! escalates at [`WedgeRung::Span`] whatever the bound, since a bound on
//! how far the normals turn from a station read smooth does not hold the
//! dihedral within the band between stations
//! (`work/embedsmooth/a-tangency-beside-a-spline-face-is-not-carried-across-its-spans.md`).
//! No drift bound covers a walk beside a spline face either, so its
//! second-order walk never reads `Determinate`.
//!
//! The chart's normal is read only where the chart has one. A station
//! escalates at [`WedgeRung::Normal`] where its chart point is within the
//! band of an irregular point by a one-point estimate of the distance to
//! one (`geom_brep::SideRead::Regular`: the estimate extrapolates `S_u × S_v`
//! linearly and is no bound), or where `S_u` and `S_v` are within the
//! band of parallel over the reach (`geom_brep::WedgeChartRead::Conditioning`); a
//! spline face given no image of the edge escalates at
//! [`WedgeRung::Image`]. Where the station's own chart parameter lies on
//! a line the normal may break across (a crease run, a closed seam), it
//! reads the face at the line on the side the walk comes from and the
//! side it leaves on, and pairs the two faces side by side: an edge
//! crossing the line meets one normal on both sides, since both are
//! normal to the edge's tangent and the line's; an edge along it meets
//! the side its loop's material lies on. Its curvature arm is the radius
//! of the chart's largest principal curvature at the jet, read at the
//! point as an analytic face's is, not bracketed as the seam's door
//! brackets it: the arm meters the station's own wedge.

use core::ops::ControlFlow;

use crate::enters::{LeverEscalation, OutwardNormal};
use geom::Surface;
use geom_core::NonzeroSign;
use geom_core::decision::Escalation;
use geom_core::decision::Names;
use geom_core::k_stats::Magnitude;
use geom_core::{
    Band, Decide, Decided, Held, Indeterminate, Margin, MarginDiag, Point3, Real, Sign,
};

use crate::contact_certificate::ContactCertificate;
use crate::curvature_arm::curvature_lever_arm;
use crate::implicit::implicit_gradient;
use crate::reach::{EverySign, Levered, ReachBounds, ReachRows, decide_at_reach};
use crate::recourse::{RefusedSide, SizedDecision, SizedPass};

geom_core::decisions! {
    /// What two faces make at a point of their edge: a wedge, a smooth
    /// join, or a cusp.
    pub enum WedgeRead {
        /// The edge is convex or concave.
        ///
        /// The name a corner's sign is decided under
        /// ([`Corner::convexity`], read only through
        /// [`crate::edge_wedge_over`]).
        ///
        /// **One population, two roles.** Each verdict records
        /// which way one corner turns at one station. Tier 3's
        /// check 4 reads it off a body already built, under the
        /// at-rest doors' check scope; the boolean's shared-rim
        /// routing and the constructors that store an edge by its
        /// wedge (`topo::edge_wedge_description`) route a crease of
        /// either turn alike, so they record it as a check too
        /// ([`crate::edge_wedge_over_as`]'s side,
        /// [`crate::WedgeClass`]). The blend builds from it, since
        /// the sign picks the side its ball rolls on, and records
        /// it as a choice. Which one a verdict is, the verdict says
        /// (`geom_core::k_stats::Role`); the name does not.
        Sign,
        /// The faces' tangent planes differ: the first-order wedge.
        Wedge,
        /// The wedge's readings at the reach's two bounds disagree.
        WedgeStraddle,
        /// The two faces part past the band over the shorter one's run,
        /// however they bend.
        Parting,
        /// Two smoothly meeting faces part at second order.
        SecondOrder,
        /// The second order's readings at the reach's two bounds
        /// disagree.
        SecondOrderStraddle,
        /// Which end of the wedge, `0` or `2π`, opposed tangent faces
        /// make.
        CuspSide,
        /// The arm the wedge is levered at is positive.
        Arm,
        /// The wedge at the tolerance the arm's refusal offers is not
        /// zero.
        WedgeAtArm,
        /// The wedge the arm's refusal is quoted at.
        ArmWedge,
        /// The tangency's uniqueness tube is wider than the
        /// curvature's drift.
        TubeMargin,
        /// The tube's readings at the reach's two bounds disagree.
        TubeMarginStraddle,
        /// The lever a square pair of gradients is read over is
        /// positive.
        AlignmentLever,
        /// Two smooth faces' outward normals agree or oppose.
        MaterialSide,
        /// The wedge at the tolerance the pairing's refusal offers is
        /// not zero.
        PairingOfferWedge,
        /// The wedge the pairing's refusal is quoted at.
        PairingWedge,
        /// The faces' outward normals agree along the edge, so that the
        /// faces run on to opposite sides of it.
        RunsOn,
        /// The outward normals oppose along the edge, so that one face
        /// stands over the other beside it.
        Folded,
        /// What is between two faces, one over the other, is thicker than
        /// the band somewhere within the shorter one's run.
        Thickness,
        /// The two faces part along the edge, whether or not they are read to
        /// meet at a crease or a tangency.
        FacesPart,
        /// Somewhere along an edge whose faces part, one stands over the
        /// other.
        StandsOver,
        /// Which way an edge whose faces part turns, where it is told.
        TurnsAt,
        /// How deep the two faces pass each other before they part.
        SheetsPass,
        /// How far the shorter face runs from the edge, which its boundary
        /// does not say: it is not read, and no width is.
        Run,
    }
}

/// Whether the folded lever arm at a point of an edge is positive: the
/// width the wedge between the edge's faces is metered over, the
/// shorter of the faces' extent and their radii of curvature. It
/// passes only on a definitely positive arm; a zero-band one is a size
/// a smaller tolerance decides. Every door that reads the dihedral's
/// [`crate::LeverRung::Arm`] ends it here, since the arm is a width and
/// the wedge an angle, save a door that refuses a nonzero wedge, which
/// withholds the offer. Its margin is the wedge the arm meters,
/// `sin θ · arm` (the arm's own where that wedge reads zero at the
/// tolerance deciding the arm), so the tolerance it offers decides the
/// arm and the wedge both. Its note names both ways the arm reaches no
/// width: the faces' extent (faces of none) and a face's radius (a
/// cone's point). Its refused side is one the lever reaches: a wedge below
/// zero needs a stored radius below zero, which a profile refuses at a
/// build and the at-rest representability check reports first.
pub const DIHEDRAL_ARM: SizedDecision = SizedDecision {
    lever: geom_core::move_lever!(
        "so that edge's faces clearly run farther and none curves tightly \
            there"
    ),
    size: "width or the gap its faces open",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: Some("faces of no extent or a cone's point leave no angle to measure"),
};

/// The clause [`DIHEDRAL_ARM`] decides, of an edge: every door that asks
/// it, or answers that the arm is not there, composes its sentence
/// around this one spelling, so the decision is told in one shape
/// (D4 ¶1 (iv)).
pub const DIHEDRAL_ARM_CLAUSE: &str = crate::dihedral_arm_clause!();

/// [`DIHEDRAL_ARM_CLAUSE`] as a literal, for `concat!`.
#[doc(hidden)]
#[macro_export]
macro_rules! dihedral_arm_clause {
    () => {
        "between faces wide enough, for how they curve, to measure their angle"
    };
}

/// The width [`DIHEDRAL_ARM`] decides, as a noun, for a door that names
/// the quantity rather than the question: the same word as the
/// decision's size and its clause's "faces wide enough".
pub const DIHEDRAL_ARM_NOUN: &str = "the width the faces' angle is measured across";

/// **The material pairing** ([`Tangency::pairing`]) as a
/// decision a refusal ends: it passes on either definite sign and
/// refuses in band and at zero. It is asked past a definitely-smooth
/// dihedral at the same point and arm, where the wedge `sin θ · arm` is
/// at most `ε`, so its margin `|cos θ| · arm` lies between
/// `√(arm² − ε²)` and the arm: within `ε²/arm` of the folded arm, the
/// size [`DIHEDRAL_ARM`] decides. A refused pairing is an arm too short
/// to read a side over, a length the user may intend, so both
/// band-decided arms end in the arm's lever with the tolerance the
/// margin gives (D4 ¶1 (i)); the door quotes the wedge where that
/// tolerance would leave the wedge undecided
/// ([`Tangency::pairing`]). A zero margin needs
/// `arm ≤ √2·ε` past an arm gate that decided `arm ≥ K·ε`, so a decided
/// Zero is reached only at `K < √2`.
pub const MATERIAL_PAIRING: SizedDecision = SizedDecision {
    lever: DIHEDRAL_ARM.lever,
    size: "length",
    passes: SizedPass::NonZero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The question [`MATERIAL_PAIRING`] decides, of an edge: every door that
/// ends its refusal names it in this one spelling (D4 ¶1 (iv)).
pub const MATERIAL_PAIRING_CLAUSE: &str = crate::material_pairing_clause!();

/// [`MATERIAL_PAIRING_CLAUSE`] as a literal, for `concat!`.
#[doc(hidden)]
#[macro_export]
macro_rules! material_pairing_clause {
    () => {
        "which side of an edge the material of its two smoothly meeting faces lies on"
    };
}

/// A definite dihedral classification (the indeterminate outcome is the
/// typed [`Indeterminate`] error — the sliver escalation, D4 ¶3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DihedralClass {
    /// Tangent planes definitely distinct: a genuine corner; a witness
    /// `Intersection`'s transversality precondition holds here.
    Transverse,
    /// Tangent planes coincident at tolerance — and NOTHING more:
    /// this variant does not say the wedge is π, nor that the edge is
    /// legal. Tangent *planes* are all that is compared, so the seam
    /// (π), the cusp (0) and the knife slit (2π) all land here; which
    /// of the three it is takes the faces' material sides
    /// ([`Tangency::pairing`], [`crate::WedgeVerdict`]) and, for the
    /// two ends, the second-order jet.
    Smooth,
}

/// The dihedral and material-entry classifiers' funnel: delegates to
/// the unified recorder funnel [`geom_core::k_stats::decide`] (M2 PR 7),
/// which names the predicate for the margin-telemetry recorder,
/// classifies through the sanctioned [`Decide`] door, and tags any
/// escalation. It is not the crate's only decision site: other modules
/// (the curve-pair, pcurve-cache, SSI and props readers among them)
/// call the recorder funnel directly, which is the one door they all
/// share. The margin is a
/// [`Margin<T>`] by signature (D4's margin dimensional convention,
/// clause (i)): each call site states its dimensional argument by the
/// construction door it chooses; the per-site arguments are the rows of
/// `docs/predicate-dimension-audit.md`.
pub(crate) fn decide<N: Names, T: Decide, A: geom_core::MarginTerms>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Sign, N::Escalation> {
    geom_core::k_stats::decide(name, margin, band)
}

/// [`decide`], keeping the reporting margin
/// ([`geom_core::k_stats::decide_reported`]) on every outcome: for a
/// refusal whose words read it — a sized decision's quoting the
/// tolerance that would decide it, and a residual's definite miss read
/// against the file's ε_in at the import door.
pub(crate) fn decide_reported<N: Names, T: Decide, A: geom_core::MarginTerms>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Decided, N::Escalation> {
    geom_core::k_stats::decide_reported(name, margin, band)
}

/// The crate's **magnitude door**
/// ([`geom_core::k_stats::decide_magnitude`]): for a margin that is
/// nonnegative by construction, whose two signs are both verdicts.
pub(crate) fn decide_magnitude<N: Names, T: Decide, A: geom_core::MarginTerms>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<Magnitude, N::Escalation> {
    geom_core::k_stats::decide_magnitude(name, margin, band)
}

/// [`decide_magnitude`], keeping the reporting margin it decided on
/// ([`geom_core::k_stats::decide_magnitude_reported`]).
pub(crate) fn decide_magnitude_reported<N: Names, T: Decide, A: geom_core::MarginTerms>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(Magnitude, MarginDiag), N::Escalation> {
    geom_core::k_stats::decide_magnitude_reported(name, margin, band)
}

/// The crate's **collapsed-arm gate**, the same wrapper one door over
/// ([`geom_core::k_stats::decide_positive`]): for a predicate whose
/// question is only validly posed through a definitely-positive margin
/// — a folded lever arm, a metered span. The gate's refusal of a
/// definite non-positive sign is the funnel's escalation, recorded on
/// the open frame, so no caller here mints an [`Indeterminate`] the
/// verdict log cannot see.
pub(crate) fn decide_positive<N: Names, T: Decide, A: geom_core::MarginTerms>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(), N::Escalation> {
    geom_core::k_stats::decide_positive(name, margin, band)
}

/// The crate's **collapsed-discriminant gate**
/// ([`geom_core::k_stats::decide_nonzero`]): for a predicate that reads
/// a side off the margin's sign and has none to read at a definite
/// zero.
pub(crate) fn decide_nonzero<N: Names, T: Decide, A: geom_core::MarginTerms>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<NonzeroSign, N::Escalation> {
    geom_core::k_stats::decide_nonzero(name, margin, band)
}

/// [`decide_nonzero`], keeping the reporting margin the passing sign was
/// decided on ([`geom_core::k_stats::decide_nonzero_reported`]).
pub(crate) fn decide_nonzero_reported<N: Names, T: Decide, A: geom_core::MarginTerms>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Result<(NonzeroSign, MarginDiag), N::Escalation> {
    geom_core::k_stats::decide_nonzero_reported(name, margin, band)
}

/// **`WedgeRead::Wedge`** — classifies the wedge between `s1` and `s2` at
/// the on-locus point `p` (module docs) and hands back the reading as a
/// token of its class: a [`Corner`] where the tangent planes are
/// definitely distinct, a [`Tangency`] where they coincide. Margin:
/// `sin θ · r` in meters, θ the tangent-plane angle from implicit
/// gradients, `r` the folded lever arm `min(curvature arms, reach)`;
/// classified against the run's linear band. It reads no face sense
/// and no edge direction, so it is invariant under `revert` and under
/// the order of the walk; the sign of a corner and the material pairing
/// of a tangency are the tokens' own questions
/// ([`Corner::convexity`], [`Tangency::pairing`]), each asked only of
/// the class it belongs to.
///
/// `reach` is the faces' extent (module docs): how far the farther of
/// the edge's two faces runs from it, never the edge's own extent. A point
/// has no edge and so no shorter face's run: a corner here is two tangent
/// planes that differ over the reach.
///
/// # Errors
///
/// [`WedgeEscalation`]: [`WedgeRung::Wedge`], predicate
/// `geom_brep::WedgeRead::Wedge` — the margin landed in the sliver band, or was
/// poisoned (off-locus garbage, a surface singularity such as the cone
/// apex, an unimplemented `Nurbs` kind); [`WedgeRung::Arm`],
/// predicate `geom_brep::WedgeRead::Arm` — the folded lever arm is collapsed
/// (coincident with zero, in-band, or poisoned), so no angle can
/// classify at this site (the collapsed-arm gate, module docs) —
/// escalate-never-guess, D4 ¶3.
pub fn classify_dihedral<T: Decide>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    p: Point3<T>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<Dihedral<T>, WedgeEscalation> {
    read_dihedral(s1, s2, p, reach, band)
        .map(|(dihedral, _)| dihedral)
        .map_err(Into::into)
}

/// [`classify_dihedral`] with the wedge decision's reporting margin: a
/// caller that decides a coincidence from a smooth join records that
/// margin as the decision's row.
///
/// # Errors
///
/// As [`classify_dihedral`].
pub fn classify_dihedral_reported<T: Decide>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    p: Point3<T>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<(Dihedral<T>, geom_core::MarginDiag), WedgeEscalation> {
    read_dihedral(s1, s2, p, reach, band)
        .map(|(dihedral, decided)| (dihedral, decided.margin))
        .map_err(Into::into)
}

/// The first-order reading at `p` as its token, with the wedge
/// decision's reporting margin: the one reading [`classify_dihedral`],
/// [`classify_dihedral_reported`] and [`wedge_decided`] share.
fn read_dihedral<T: Decide>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    p: Point3<T>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<(Dihedral<T>, Decided), FirstOrderEscalation> {
    read_faces(
        FaceJet::Implicit(s1),
        FaceJet::Implicit(s2),
        p,
        None,
        reach,
        band,
    )
}

/// [`read_dihedral`] of two faces each read by its kind ([`FaceJet`]),
/// which is the whole-edge fold's class reading too: each face's chart
/// normal, levered over the reach folded with both faces' curvature arms
/// ([`folded_lever_arm`]'s fold).
///
/// **At a station of an edge** (`tangent`, over a reach that holds the
/// shorter face's run) a corner is one only where the faces part past the
/// band over that run ([`crate::parting`]); one whose tangent planes differ
/// over the reach and that does not is undecided. A tangency is its
/// certificate's to say, and is read over the reach.
pub(crate) fn read_faces<T: Decide>(
    f1: FaceJet<'_, T>,
    f2: FaceJet<'_, T>,
    p: Point3<T>,
    tangent: Option<geom_core::Vec3<T>>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<(Dihedral<T>, Decided), FirstOrderEscalation> {
    let [g1, g2] = FaceJet::normals_about([f1, f2], p, tangent);
    let arm = reach.folded(f1.arm(p)).folded(f2.arm(p));
    let (class, margin) = wedge_of(g1, g2, arm, band)?;
    if class == DihedralClass::Transverse
        && let (Some(tangent), Some(run)) = (tangent, reach.run())
    {
        let sin = g1.cross(g2).norm() / (g1.norm() * g2.norm());
        run.read(band)
            .and_then(|run| crate::parting::parts([f1, f2], p, tangent, sin, (run, band)))
            .map_err(|diag| FirstOrderEscalation::Lever(LeverEscalation::reading(diag)))?;
    }
    let reading = Reading {
        gradients: [g1, g2],
        arm: arm.below(),
    };
    let dihedral = match class {
        DihedralClass::Transverse => Dihedral::Corner(Corner(reading)),
        DihedralClass::Smooth => Dihedral::Tangent(Tangency(reading)),
    };
    Ok((dihedral, margin))
}

/// What a decided dihedral read at its point: each face's implicit
/// gradient as its carrier states it (no sense folded in, not
/// normalized), in the order the faces were given, and the folded lever
/// arm its class was metered over.
#[derive(Clone, Copy, Debug)]
struct Reading<T: Real> {
    gradients: [geom_core::Vec3<T>; 2],
    arm: geom_core::Lever<T>,
}

/// **A decided dihedral**, as its class's token: what
/// [`classify_dihedral`] returns. Each token carries the two faces' implicit
/// gradients and the folded arm the class was read over, and answers only
/// the question its class poses: a corner its sign, a tangency its
/// material pairing.
#[derive(Clone, Copy, Debug)]
pub enum Dihedral<T: Real> {
    /// Tangent planes definitely distinct: a corner.
    Corner(Corner<T>),
    /// Tangent planes coincident at tolerance: the seam, the cusp or the
    /// knife slit, which the faces' material sides and the jet tell apart.
    Tangent(Tangency<T>),
}

impl<T: Real> Dihedral<T> {
    /// The class, unsigned.
    #[must_use]
    pub const fn class(&self) -> DihedralClass {
        match self {
            Self::Corner(_) => DihedralClass::Transverse,
            Self::Tangent(_) => DihedralClass::Smooth,
        }
    }
}

/// **A corner**: two faces whose tangent planes [`classify_dihedral`]
/// decided definitely distinct at a point.
#[derive(Clone, Copy, Debug)]
pub struct Corner<T: Real>(Reading<T>);

/// **A tangency**: two faces whose tangent planes [`classify_dihedral`]
/// decided coincident at a point.
#[derive(Clone, Copy, Debug)]
pub struct Tangency<T: Real>(Reading<T>);

/// Which way a corner's material wedge turns.
///
/// **The convention** ([`Corner::convexity`]): the plus face is the face
/// of the edge's `he_plus`, `τ̂` the direction `he_plus` walks the edge,
/// which is the carrier's increasing parameter (`topo::entity`'s
/// orientation section: the curve's parameter direction agrees with
/// `he_plus`), and `n₊`, `n₋` the two faces' OUTWARD normals. The corner
/// is convex exactly where `(n₊ × n₋)·τ̂ > 0`. A floor whose outward
/// normal is `+z` (the plus face) meeting a wall whose outward normal is
/// `+y` along an edge the floor walks in `−x` is the top front edge of a
/// block: convex. The pair of faces and the walk are produced together
/// ([`WedgeWalk`](crate::WedgeWalk)), so no reader orders one against the other by hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Convexity {
    /// Material wedge below π.
    Convex,
    /// Material wedge above π.
    Concave,
}

impl core::fmt::Display for Convexity {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Convex => "convex",
            Self::Concave => "concave",
        })
    }
}

/// The signed wedge `((n₊ × n₋)·τ̂)·arm` in meters over two OUTWARD
/// normals and the direction `tau` the plus face's loop walks the edge:
/// positive convex, negative concave. Swapping the faces reverses the
/// walk too, so the sign is the edge's and not the order's.
fn signed_wedge<T: Real>(
    n_plus: geom_core::Vec3<T>,
    n_minus: geom_core::Vec3<T>,
    tau: geom_core::Vec3<T>,
    arm: geom_core::Lever<T>,
) -> Margin<T> {
    Margin::levered(n_plus.cross(n_minus).dot(tau.normalize()), arm)
}

/// The wedge's rows at its reach ([`decide_at_reach`]): a corner and a
/// tangency are two actions.
pub const DIHEDRAL_WEDGE_ROWS: ReachRows<WedgeRead, EverySign> = ReachRows {
    name: WedgeRead::Wedge,
    straddle: WedgeRead::WedgeStraddle,
    acts: EverySign,
};

/// The second order's rows at its reach ([`decide_at_reach`]): a
/// determinate bend and an osculation are two actions.
pub const TANGENT_SECOND_ORDER_ROWS: ReachRows<WedgeRead, EverySign> = ReachRows {
    name: WedgeRead::SecondOrder,
    straddle: WedgeRead::SecondOrderStraddle,
    acts: EverySign,
};

impl<T: Decide> Corner<T> {
    /// **The corner's convexity** at `station`, decided as
    /// `WedgeRead::Sign`: the signed wedge `((n₊ × n₋)·τ̂)·arm` over the
    /// token's normals, each turned outward by its face's `Face::sense`
    /// bit (`senses`, the plus face's first), with `τ̂` the station's
    /// direction, under [`Convexity`]'s convention: the plus face is the
    /// face of `he_plus` and `τ̂` the way `he_plus` walks the edge. The
    /// corner is decided, so the sign has a side to read: a decided zero
    /// is refused with the margin, not read as either.
    ///
    /// **A direction is only as good as its convention.** A `τ̂` SKEW to
    /// the crease (a carrier that leaves the faces' crossing) shrinks the
    /// margin toward the band, where this escalates. A `τ̂` REVERSED, or
    /// the faces swapped against the walk, decides the opposite sign
    /// definitely: nothing here can tell. That is why the faces and the
    /// stations are built together ([`WedgeWalk`](crate::WedgeWalk)) and read only through
    /// the fold.
    ///
    /// **Read only inside the fold** ([`crate::edge_wedge_over`]), so no
    /// reader outside it composes a class with a sign: an edge's sign is
    /// its whole wedge's (`topo::edge_wedge`).
    ///
    /// Returns the margin the sign was decided on beside it: the record
    /// a crease's verdict carries ([`crate::WedgeVerdict::Crease`]).
    ///
    /// # Errors
    ///
    /// [`WedgeRung::Sign`] in band, decided zero, or poisoned.
    pub(crate) fn convexity(
        &self,
        station: &Station<T>,
        senses: [crate::FaceSense; 2],
        band: Band,
    ) -> Result<(Convexity, geom_core::MarginDiag), WedgeEscalation> {
        let [n_plus, n_minus] = self.0.outward(senses);
        decide_nonzero_reported(
            WedgeRead::Sign,
            signed_wedge(n_plus.vec(), n_minus.vec(), station.tau, self.0.arm),
            band,
        )
        .map(|(sign, margin)| {
            let convexity = match sign {
                NonzeroSign::Positive => Convexity::Convex,
                NonzeroSign::Negative => Convexity::Concave,
            };
            (convexity, margin)
        })
        .map_err(|diag| WedgeEscalation::at(WedgeRung::Sign, diag.erased()))
    }
}

impl<T: Decide> Tangency<T> {
    /// **`WedgeRead::MaterialSide`** — the tangency's material pairing:
    /// whether the faces' outward normals (the token's normals, each
    /// turned by its face's `Face::sense` bit, `senses` in the faces'
    /// order) are aligned, the π seam, or opposed, the cusp or the slit.
    /// Read by [`normals_alignment`], `cos θ · arm` over the arm the class
    /// was read on, as [`AlignmentReading::pairing`].
    ///
    /// # Errors
    ///
    /// [`WedgeRung::Pairing`]: in band, poisoned, or decided zero —
    /// normals that name no side. On a definitely-smooth point the
    /// margin is the folded arm, so either refusal is an arm too short to
    /// read a side over, ended by [`MATERIAL_PAIRING`]. Where the
    /// tolerance it would offer leaves the class's wedge in band, the
    /// refusal quotes the wedge instead, under `geom_brep::WedgeRead::PairingWedge`
    /// (`pairing_at_wedge`).
    ///
    /// **Read only inside the fold** ([`crate::edge_wedge_over`]), as
    /// [`Corner::convexity`] is: an edge's pairing is its whole wedge's.
    pub(crate) fn pairing(
        &self,
        senses: [crate::FaceSense; 2],
        band: Band,
    ) -> Result<MaterialPairing, WedgeEscalation> {
        let [n_plus, n_minus] = self.0.outward(senses);
        smooth_pairing(n_plus, n_minus, self.0.arm, band)
            .map_err(|diag| WedgeEscalation::at(WedgeRung::Pairing, diag))
    }
}

impl<T: Real> Reading<T> {
    /// The two unit normals turned outward by their faces' sense bits,
    /// as [`crate::implicit::implicit_outward_normal`] reads each.
    fn outward(&self, [plus, minus]: [crate::FaceSense; 2]) -> [OutwardNormal<T>; 2] {
        let [a, b] = self.gradients;
        [
            OutwardNormal::from_chart(a.normalize(), plus),
            OutwardNormal::from_chart(b.normalize(), minus),
        ]
    }
}

/// **Which way two faces that touch at `p` face each other**, read
/// without their class: their outward normals aligned or opposed
/// ([`smooth_pairing`]), for an edge whose touch is known and not measured
/// ([`crate::DescribedContact`]).
///
/// # Errors
///
/// As [`Tangency::pairing`].
pub(crate) fn faces_pairing<T: Decide>(
    [f1, f2]: [FaceJet<'_, T>; 2],
    senses: [crate::FaceSense; 2],
    p: Point3<T>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<MaterialPairing, WedgeEscalation> {
    Tangency(Reading {
        gradients: [f1.normal(p), f2.normal(p)],
        arm: reach.folded(f1.arm(p)).folded(f2.arm(p)).below(),
    })
    .pairing(senses, band)
}

/// **A station on an edge**: a point of its carrier and the carrier's
/// derivative there, which is the direction the edge's `he_plus` walks
/// it. Minted only by a carrier at a parameter ([`Station::on`]), so a
/// direction cannot be paired with a point it was not read at.
#[derive(Clone, Copy, Debug)]
pub struct Station<T: Real> {
    t: T,
    p: Point3<T>,
    tau: geom_core::Vec3<T>,
}

impl<T: Real> Station<T> {
    /// `carrier`'s point and derivative at parameter `t`.
    #[must_use]
    pub fn on(carrier: &geom::Curve3<T>, t: T) -> Self
    where
        T: Decide,
    {
        let (p, tau) = carrier.ders1(t);
        Self { t, p, tau }
    }

    /// The carrier's parameter at the point.
    #[must_use]
    pub const fn param(&self) -> T {
        self.t
    }

    /// The point.
    #[must_use]
    pub const fn point(&self) -> Point3<T> {
        self.p
    }

    /// The carrier's derivative at the point, unnormalized.
    #[must_use]
    pub const fn tangent(&self) -> geom_core::Vec3<T> {
        self.tau
    }
}

/// **One face of a wedge at a point**, as the wedge's readers take it
/// (module docs, "A spline face's jet"): an analytic face by its
/// carrier's implicit form at the point, a spline face by its chart's
/// jet at the point's parameters on its own sheet. Either reads the
/// face's chart normal, its curvature arm and its bend along a direction
/// of its tangent plane, so the first-order wedge and `κ_rel` are one
/// reading whichever kinds meet.
#[derive(Clone, Copy, Debug)]
pub(crate) enum FaceJet<'a, T: Real> {
    /// An analytic face, read off its implicit form at the point.
    Implicit(&'a Surface<T>),
    /// A spline face, read off its chart's jet at the point's parameters.
    Chart(geom::SurfaceJet<T>),
    /// A spline face the edge is a row of, read off the jet of the face
    /// that holds the edge exactly ([`crate::contact::EdgeOnRow`]), with
    /// its own chart's jet beside it.
    Row {
        /// The jet every reading of the edge's class takes.
        held: geom::SurfaceJet<T>,
        /// The chart's own, whose normal the chart's turn bound is of.
        stored: geom::SurfaceJet<T>,
    },
}

impl<T: Decide> FaceJet<'_, T> {
    /// A spline face at a station, off its chart's `jet`: where the edge is
    /// a `row` of the chart, as the face that holds the edge exactly.
    pub(crate) fn on_row(
        jet: geom::SurfaceJet<T>,
        row: Option<crate::contact::EdgeOnRow<T>>,
    ) -> Self {
        row.map_or(Self::Chart(jet), |row| Self::Row {
            held: row.held(&jet),
            stored: jet,
        })
    }
}

impl<T: Real> FaceJet<'_, T> {
    /// The face's chart normal at `p`, unnormalized: the implicit
    /// gradient, or `S_u × S_v`.
    pub(crate) fn normal(&self, p: Point3<T>) -> geom_core::Vec3<T> {
        match self {
            Self::Implicit(s) => implicit_gradient(s, p),
            Self::Chart(jet) | Self::Row { held: jet, .. } => jet.du.cross(jet.dv),
        }
    }

    /// The normal of the face as it is stored: [`Self::normal`], but the
    /// chart's own on a row.
    pub(crate) fn stored_normal(&self, p: Point3<T>) -> geom_core::Vec3<T> {
        match self {
            Self::Implicit(_) | Self::Chart(_) => self.normal(p),
            Self::Row { stored, .. } => stored.du.cross(stored.dv),
        }
    }

    /// **Two faces' normals about an edge along `tangent`** at `p`: each
    /// its own, but where one face holds the edge as a row, an analytic
    /// one's square to the edge. A row's is `C′ × D`, square to the edge
    /// already, and the edge can lean off an analytic face it lies within
    /// the band of, which is no angle between the faces
    /// ([`crate::contact`]).
    pub(crate) fn normals_about(
        faces: [Self; 2],
        p: Point3<T>,
        tangent: Option<geom_core::Vec3<T>>,
    ) -> [geom_core::Vec3<T>; 2] {
        let row = faces.iter().any(|f| matches!(f, Self::Row { .. }));
        faces.map(|face| match (face, tangent) {
            (Self::Implicit(_), Some(tangent)) if row => {
                let n = face.normal(p);
                n - tangent * (n.dot(tangent) / tangent.dot(tangent))
            }
            _ => face.normal(p),
        })
    }

    /// The face's curvature arm at `p`: its kind's own length scale
    /// ([`curvature_lever_arm`]), or the radius of a chart's largest
    /// principal curvature at the jet
    /// ([`crate::curvature_arm::chart_jet_arm`]).
    pub(crate) fn arm(&self, p: Point3<T>) -> geom_core::Lever<T> {
        match self {
            Self::Implicit(s) => curvature_lever_arm(s, p),
            Self::Chart(jet) | Self::Row { held: jet, .. } => {
                crate::curvature_arm::chart_jet_arm(jet, geom_core::Lever::session_box())
            }
        }
    }

    /// The face's bend at `p` along the unit direction `d_hat`, against
    /// its own normal ([`Self::normal`], of length `length`): on an
    /// implicit form `d̂ᵀ∇²F d̂ / |∇F|`, on a chart `−II(d̂,d̂)/I(d̂,d̂)`
    /// with `d̂` taken into the chart's tangent plane. The two are one
    /// quantity, the normal curvature along `d̂` measured toward the
    /// normal's negation, so a sphere read either way bends `+1/r` about
    /// its outward normal.
    pub(crate) fn bend(&self, p: Point3<T>, d_hat: geom_core::Vec3<T>, length: T) -> T {
        match self {
            Self::Implicit(s) => crate::implicit::implicit_hessian_form(s, p, d_hat) / length,
            Self::Chart(jet) | Self::Row { held: jet, .. } => {
                let forms = crate::shape_operator::FundamentalForms::of_jet(jet);
                let (along_u, along_v) = (d_hat.dot(jet.du), d_hat.dot(jet.dv));
                let a = (forms.g * along_u - forms.f * along_v) / forms.a;
                let b = (forms.e * along_v - forms.f * along_u) / forms.a;
                let two = T::from_f64(2.0);
                let (aa, bb) = (a.powi(2), b.powi(2));
                let second = aa * forms.l + two * a * b * forms.m + bb * forms.n;
                let first = aa * forms.e + two * a * b * forms.f + bb * forms.g;
                -(second / first)
            }
        }
    }
}

/// **Which decision of an edge's wedge could not be taken**: the one
/// rung vocabulary of [`classify_dihedral`], its tokens' questions and
/// the whole-edge fold ([`crate::edge_wedge_over`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WedgeRung {
    /// A spline face's normal at a station: the station's chart point
    /// within the band of an irregular point of the chart, its tangents
    /// too near parallel, a line the normal may break across read on no
    /// one side, or another sheet of the chart within the band
    /// ([`mod@crate::dihedral_side`]'s station reader).
    Normal,
    /// A spline face given no image of the station on its chart
    /// (`geom_brep::WedgeChartRead::Image`): the kernel holds no chart point to read
    /// its normal at, which no band decides.
    Image,
    /// What a spline face's stations agree on, carried across the spans
    /// between them (`geom_brep::WedgeChartRead::Span`): a crease's class and sign,
    /// read at every station beside a spline face, where the faces'
    /// normal bound does not carry it over some span (`crate::WedgeWalk`'s
    /// `covers`), with its margin, or unread where a face has no bound
    /// there; and a seam or a wedge end there, unread, which no span
    /// carries. Where a cap of the kernel's ran out first, the escalation
    /// holds it ([`WedgeEscalation::ran_out`])
    /// (`work/embedsmooth/a-tangency-beside-a-spline-face-is-not-carried-across-its-spans.md`).
    Span,
    /// The folded lever arm the wedge is metered over
    /// ([`DIHEDRAL_ARM`], `geom_brep::WedgeRead::Arm`).
    Arm,
    /// The unsigned first-order wedge `sin θ · arm`
    /// (`geom_brep::WedgeRead::Wedge`): a corner or a tangency.
    Wedge,
    /// A corner's sign (`geom_brep::WedgeRead::Sign`, [`Corner::convexity`]).
    Sign,
    /// A tangency's material pairing (`geom_brep::WedgeRead::MaterialSide`,
    /// [`Tangency::pairing`]; [`MATERIAL_PAIRING`]).
    Pairing,
    /// The second-order bend of two faces that meet smoothly
    /// (`geom_brep::WedgeRead::SecondOrder`).
    Bend,
    /// Which end of the wedge, 0 or 2π, opposed faces make
    /// (`geom_brep::WedgeRead::CuspSide`).
    End,
}

impl WedgeRung {
    /// **Whether the rung is a limit of the kernel's reading of a
    /// face** ([`Self::Normal`], [`Self::Image`], [`Self::Span`])
    /// rather than a decision on a margin of the wedge: no size of the
    /// wedge and no tolerance moves it, so a refusal at it ends in no
    /// way through yet, not in a sized or levered recourse.
    #[must_use]
    pub const fn is_chart_limit(self) -> bool {
        matches!(self, Self::Normal | Self::Image | Self::Span)
    }
}

/// **A cap of the walk that carries a crease's sign across the spans
/// between its stations** (`crate::WedgeWalk`'s `covers`). No factor
/// reaches either, so which one ran out is all there is to hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpanCap {
    /// The halvings of one span.
    Halvings,
    /// The stations read between the walk's own.
    Stations,
    /// The halvings of one span of a fitted band's edge.
    BandHalvings,
    /// The stations read between the walk's own on a fitted band's edge.
    BandStations,
}

impl SpanCap {
    /// The constant it is.
    pub(crate) const fn cap(self) -> geom_core::work::Cap {
        match self {
            Self::Halvings => crate::edge_wedge::SPAN_HALVINGS,
            Self::Stations => crate::edge_wedge::SPAN_STATIONS,
            Self::BandHalvings => crate::edge_wedge::BAND_HALVINGS,
            Self::BandStations => crate::edge_wedge::BAND_STATIONS,
        }
    }

    /// The cap run out: the walk stops with all of it spent.
    #[must_use]
    pub const fn ran_out(self) -> geom_core::work::RanOut {
        let cap = self.cap();
        geom_core::work::Allowed::fixed(cap).ran_out(cap.size())
    }
}

/// **What an edge's two faces want where it is not their angle that is in
/// question** ([`WedgeEscalation::wants`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WedgeWant {
    /// Room: over the width of the narrower face the two are not clearly
    /// apart ([`WedgeRead::Parting`], [`WedgeRead::Thickness`]).
    Room,
    /// To stay apart: one passes through the other before they part
    /// ([`WedgeRead::SheetsPass`]).
    Order,
    /// A width: how far one of them goes from the edge is not read
    /// ([`WedgeRead::Run`]), which no size of the wedge moves.
    Run,
}

/// An escalation of an edge's wedge, with the rung that raised it and,
/// where a station raised it, that station's sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WedgeEscalation {
    rung: WedgeRung,
    diag: Indeterminate,
    /// The sign the arm gate decided and refused, carried whole from the
    /// arm's reading: `Some` on the arm's rung alone.
    refused: Option<Sign>,
    /// The schedule sample of the station that raised it.
    station: Option<u32>,
    /// The cap that ran out: `Some` on [`WedgeRung::Span`] alone.
    spent: Option<SpanCap>,
}

impl WedgeEscalation {
    /// `rung` escalated with `diag`, carrying no refused arm: the arm's
    /// own verdict is minted only by its gate, through
    /// `From<LeverEscalation>`.
    #[must_use]
    pub const fn at(rung: WedgeRung, diag: Indeterminate) -> Self {
        Self {
            rung,
            diag,
            refused: None,
            station: None,
            spent: None,
        }
    }

    /// A crease that no reading gave one class along its span, with no
    /// margin to hand on ([`WedgeRung::Span`]).
    #[must_use]
    pub fn unread_span(band: Band) -> Self {
        Self::at(
            WedgeRung::Span,
            crate::dihedral_side::unread(crate::contact::ContactRead::Crossing, band),
        )
    }

    /// **A span whose turn is bounded and not carried yet when the cap
    /// `spent` ran out** ([`WedgeRung::Span`]): `diag` is the last cut's
    /// margin, which a finer cut would narrow.
    #[must_use]
    pub const fn spent(diag: Indeterminate, spent: SpanCap) -> Self {
        Self {
            spent: Some(spent),
            ..Self::at(WedgeRung::Span, diag)
        }
    }

    /// The cap of the kernel's that ran out, where one did
    /// ([`Self::spent`]).
    #[must_use]
    pub const fn ran_out(self) -> Option<geom_core::work::RanOut> {
        match self.spent {
            Some(cap) => Some(cap.ran_out()),
            None => None,
        }
    }

    /// What the two faces want of width, where that is what could not be
    /// decided; `None` for a question of their angle or of a chart.
    #[must_use]
    pub fn wants(&self) -> Option<WedgeWant> {
        [
            (WedgeRead::Parting, WedgeWant::Room),
            (WedgeRead::Thickness, WedgeWant::Room),
            (WedgeRead::SheetsPass, WedgeWant::Order),
            (WedgeRead::Run, WedgeWant::Run),
        ]
        .into_iter()
        .find_map(|(read, want)| (self.diag.predicate == read.erased()).then_some(want))
    }

    /// Whether it is a limit of the kernel's reading, of a chart
    /// ([`WedgeRung::is_chart_limit`]) or of a width ([`WedgeWant::Run`]).
    #[must_use]
    pub fn is_limit(&self) -> bool {
        self.rung.is_chart_limit() || self.wants() == Some(WedgeWant::Run)
    }

    /// **The ending at `at` of an escalation no lever of the wedge
    /// reaches** ([`Self::is_limit`]): the last resort where a cap ran out
    /// ([`Self::ran_out`]), no way through yet otherwise. A rung a lever
    /// reaches gives `None`.
    #[must_use]
    pub fn limit_ending(&self, at: impl Into<crate::recourse::ReadAt>) -> Option<String> {
        self.is_limit()
            .then(|| crate::recourse::span_ending(&self.diag, self.ran_out(), at))
    }

    /// The escalation, raised at the station of sample `station`.
    #[must_use]
    pub const fn at_station(self, station: u32) -> Self {
        Self {
            station: Some(station),
            ..self
        }
    }

    /// The schedule sample of the station that raised it, where one did.
    #[must_use]
    pub const fn station(self) -> Option<u32> {
        self.station
    }

    /// The rung that could not decide.
    #[must_use]
    pub const fn rung(self) -> WedgeRung {
        self.rung
    }

    /// Its diagnostics.
    #[must_use]
    pub const fn diag(self) -> Indeterminate {
        self.diag
    }

    /// The arm's verdict where its gate decided it not there, quoting the
    /// escalation's margin ([`LeverEscalation::collapsed_arm`]).
    #[must_use]
    pub fn collapsed_arm(&self) -> Option<crate::recourse::Refused> {
        crate::enters::collapsed_arm(self.refused, self.diag)
    }
}

impl From<LeverEscalation> for WedgeEscalation {
    /// The levered first-order reading's rungs: its arm, and the wedge it
    /// meters.
    fn from(lever: LeverEscalation) -> Self {
        Self {
            rung: match lever.rung() {
                crate::LeverRung::Arm => WedgeRung::Arm,
                crate::LeverRung::Reading => WedgeRung::Wedge,
            },
            diag: lever.diag(),
            refused: lever.refused(),
            station: None,
            spent: None,
        }
    }
}

/// **The rungs the must-carry rule can raise**
/// ([`must_carry_over_edge`]): the first-order arm and wedge, the
/// class over the span and the second-order bend. It reads no sign,
/// pairing or end, so a reader of its escalation matches these four and
/// no others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MustCarryRung {
    /// [`WedgeRung::Arm`].
    Arm,
    /// [`WedgeRung::Wedge`].
    Wedge,
    /// [`WedgeRung::Bend`].
    Bend,
    /// [`WedgeRung::Span`]: the stations' class not proved over the whole
    /// edge ([`crate::contact`]).
    Span,
}

impl From<MustCarryRung> for WedgeRung {
    fn from(rung: MustCarryRung) -> Self {
        match rung {
            MustCarryRung::Arm => Self::Arm,
            MustCarryRung::Wedge => Self::Wedge,
            MustCarryRung::Bend => Self::Bend,
            MustCarryRung::Span => Self::Span,
        }
    }
}

/// **An escalation of the must-carry rule**: the one [`WedgeEscalation`],
/// whole, held with the rung it was raised at among the rule's own
/// ([`MustCarryRung`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MustCarryEscalation {
    rung: MustCarryRung,
    escalation: WedgeEscalation,
}

impl MustCarryEscalation {
    /// `rung` escalated with `diag`, as [`WedgeEscalation::at`].
    #[must_use]
    pub fn at(rung: MustCarryRung, diag: Indeterminate) -> Self {
        Self {
            rung,
            escalation: WedgeEscalation::at(rung.into(), diag),
        }
    }

    /// A span not carried, as `escalation` was raised there
    /// ([`MustCarryRung::Span`]): its margin, and the cap that ran out
    /// where one did.
    #[must_use]
    pub const fn over_span(escalation: WedgeEscalation) -> Self {
        Self {
            rung: MustCarryRung::Span,
            escalation: WedgeEscalation {
                spent: escalation.spent,
                ..WedgeEscalation::at(WedgeRung::Span, escalation.diag)
            },
        }
    }

    /// The rung that could not decide.
    #[must_use]
    pub const fn rung(self) -> MustCarryRung {
        self.rung
    }

    /// The cap of the kernel's that ran out, where one did
    /// ([`WedgeEscalation::ran_out`]).
    #[must_use]
    pub const fn ran_out(self) -> Option<geom_core::work::RanOut> {
        self.escalation.ran_out()
    }

    /// The escalation, whole.
    #[must_use]
    pub const fn escalation(self) -> WedgeEscalation {
        self.escalation
    }

    /// Its diagnostics.
    #[must_use]
    pub const fn diag(self) -> Indeterminate {
        self.escalation.diag
    }

    /// The escalation, raised at the station of sample `station`.
    #[must_use]
    pub const fn at_station(self, station: u32) -> Self {
        Self {
            escalation: self.escalation.at_station(station),
            ..self
        }
    }
}

impl From<LeverEscalation> for MustCarryEscalation {
    /// The levered first-order reading's rungs: its arm, and the wedge it
    /// meters, the refused arm carried.
    fn from(lever: LeverEscalation) -> Self {
        Self {
            rung: match lever.rung() {
                crate::LeverRung::Arm => MustCarryRung::Arm,
                crate::LeverRung::Reading => MustCarryRung::Wedge,
            },
            escalation: lever.into(),
        }
    }
}

impl From<FirstOrderEscalation> for WedgeEscalation {
    /// The first-order reading's rungs: a missing tangent plane is the
    /// wedge reading's own invalid margin.
    fn from(escalation: FirstOrderEscalation) -> Self {
        match escalation {
            FirstOrderEscalation::Lever(lever) => lever.into(),
            FirstOrderEscalation::NoTangentPlane(diag) => LeverEscalation::reading(diag).into(),
        }
    }
}

impl From<FirstOrderEscalation> for MustCarryEscalation {
    /// As [`WedgeEscalation`]'s.
    fn from(escalation: FirstOrderEscalation) -> Self {
        match escalation {
            FirstOrderEscalation::Lever(lever) => lever.into(),
            FirstOrderEscalation::NoTangentPlane(diag) => LeverEscalation::reading(diag).into(),
        }
    }
}

impl From<MustCarryEscalation> for WedgeEscalation {
    fn from(escalation: MustCarryEscalation) -> Self {
        escalation.escalation
    }
}

/// **One face of a seam**, as [`classify_seam`] reads it at the seam's
/// point.
#[derive(Clone, Copy, Debug)]
pub enum SeamFace<'a, T: Real> {
    /// A face read off its carrier's implicit form at the point, as
    /// [`classify_dihedral`] reads both. A spline carrier has none, and is
    /// refused ([`SeamEscalation::SplineReadAsAnalytic`]).
    Analytic(&'a Surface<T>),
    /// A face on a spline chart, read at the point's chart parameters
    /// on the face's own sheet: the edge's pcurve on that face at the
    /// point's edge parameter (module docs).
    Spline {
        /// The face's chart.
        chart: &'a geom::NurbsSurface<T>,
        /// The point's parameters on it, in the chart's cover: past a
        /// closed chart's seam it is read a period back.
        uv: (T, T),
        /// What `uv` carries where it was read off a fit
        /// ([`crate::FitAllowance::of_image`] of the image it was read
        /// off): `None` for a stated image. At a fit the seam decides only
        /// what every admitted fit would: transverse past the escalation
        /// plus the allowance ([`crate::FitAllowance::positive_band`]),
        /// and no smooth verdict, which refuses as
        /// [`SeamEscalation::SmoothAtAFit`].
        allowance: Option<crate::FitAllowance>,
        /// The edge at the point as the row of the chart its image runs
        /// along ([`crate::contact::EdgeOnRow::at`]), where it is one.
        row: Option<crate::contact::EdgeOnRow<T>>,
    },
}

/// Why [`classify_seam`] read no class.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SeamEscalation {
    /// The arm gate or the wedge's own reading escalated, as
    /// [`classify_dihedral`]'s.
    Lever(LeverEscalation),
    /// A face's point was read off a fit and the wedge reads smooth there:
    /// another admitted fit's point may read otherwise, so no smooth
    /// verdict is every admitted fit's ([`crate::FitAllowance::admits_zero`]).
    SmoothAtAFit,
    /// A spline face's chart has no one normal at the point: it lies
    /// within the band of an irregular point of the chart or of a line
    /// its normal is not continuous across ([`crate::chart_normal_at`]).
    Crease(crate::CreaseReading),
    /// A spline carrier handed in as [`SeamFace::Analytic`], a caller's
    /// error: it has no implicit form to read, and no chart parameters
    /// were given to read its chart at.
    SplineReadAsAnalytic,
}

/// **`classify_seam`** — [`classify_dihedral`] for a seam whose faces
/// may be spline faces (module docs, "A seam with a spline face"): the
/// wedge between `faces` at the seam's point `p`, over the same arm
/// gate and wedge decision, with each face's normal and curvature arm
/// read by its kind. `lane` is this scalar's certification lane, `None`
/// where the scalar does not certify: it reads a certified lower bound on
/// a spline chart's arm at the seam's point over the reach
/// ([`crate::chart_curvature_arm`]); where it reads none, that lower end
/// is poison. The bound is an `f64`, so the fold's lower end is
/// [`Held`].
///
/// A spline face's arm is bracketed rather than read: it lies between
/// that lower bound and the reach, the fold's own ceiling. The seam reads
/// smooth only where the wedge reads Zero over the fold's upper end, and
/// transverse only where it is decided past the band over its lower end;
/// between, the arm decides the class, and the seam escalates at the arm
/// (`geom_brep::WedgeRead::Arm`, the wedge's margin over the lower end). So a lower
/// bound's slack can cost an escalation and never a class. On two
/// analytic faces the two ends are one arm, and it is
/// [`classify_dihedral`], bit for bit.
///
/// # Errors
///
/// [`SeamEscalation`]: the arm or the wedge undecided, or a spline
/// face's point on a crease or an irregular point of its chart, or a
/// spline carrier read as analytic.
pub fn classify_seam<T: Decide>(
    faces: [SeamFace<'_, T>; 2],
    p: Point3<T>,
    tangent: Option<geom_core::Vec3<T>>,
    reach: ReachBounds<'_, T>,
    lane: Option<impl crate::NurbsLaneOf<T>>,
    band: Band,
) -> Result<DihedralClass, SeamEscalation> {
    // The wedge is between the two faces' normals, each read at its own
    // face's point, so a fit on either side moves it by its own.
    let each = faces.map(|f| match f {
        SeamFace::Spline { allowance, .. } => allowance,
        SeamFace::Analytic(_) => None,
    });
    let allowance = crate::FitAllowance::together(each);
    #[cfg(test)]
    let allowance = if crate::pcurve_cache::mutants::seam_two_fits_as_one() {
        each.into_iter().flatten().next()
    } else {
        allowance
    };
    #[cfg(test)]
    let allowance = allowance.filter(|_| !crate::pcurve_cache::mutants::seam_fit_unpadded());
    let band = match allowance {
        #[cfg(test)]
        Some(a) if crate::pcurve_cache::mutants::seam_fit_symmetric_pad() => a.clearance_band(band),
        Some(a) => a.positive_band(band),
        None => band,
    };
    let [a, b] = [
        seam_face_reading(faces[0], p, reach, lane, band)?,
        seam_face_reading(faces[1], p, reach, lane, band)?,
    ];
    let arm = [a.hi, b.hi]
        .into_iter()
        .flatten()
        .fold(reach, ReachBounds::folded);
    // Where the edge is a row of either chart, about the edge.
    let row = [a.jet, b.jet]
        .iter()
        .any(|jet| matches!(jet, FaceJet::Row { .. }));
    let [n_a, n_b] = if row {
        FaceJet::normals_about([a.jet, b.jet], p, tangent)
    } else {
        [a.normal, b.normal]
    };
    let class = wedge_of(n_a, n_b, arm, band)
        .map(|(class, _)| class)
        .map_err(SeamEscalation::from)?;
    if class == DihedralClass::Smooth
        && allowance.is_some_and(|a| !a.admits_zero())
        && !seam_smooth_at_a_fit_mutant()
    {
        return Err(SeamEscalation::SmoothAtAFit);
    }
    if class == DihedralClass::Smooth || !(a.bracketed || b.bracketed) {
        return Ok(class);
    }
    let sin_theta = n_a.cross(n_b).norm() / (n_a.norm() * n_b.norm());
    // At the bound from below of the reach folded with each face's
    // bracketed lower arm.
    transverse_from_below(
        sin_theta,
        reach.below().held_read().min(a.lo).min(b.lo),
        band,
    )
    .map(|()| DihedralClass::Transverse)
    .map_err(|diag| SeamEscalation::Lever(LeverEscalation::arm(diag)))
}

/// Whether `sine` stands past the band at `arm`, its lever's bound from
/// below: a short bound shows nothing of the lever above it, so any other
/// reading of one is open.
fn transverse_from_below<T: Decide>(
    sine: T,
    arm: geom_core::Lever<Held<T>>,
    band: Band,
) -> Result<(), Indeterminate> {
    decide_positive(
        WedgeRead::Arm,
        Margin::held_levered(Held::read(sine), arm).lower_bound(),
        band,
    )
    .map_err(Escalation::erased)
}

impl From<FirstOrderEscalation> for SeamEscalation {
    fn from(escalation: FirstOrderEscalation) -> Self {
        match escalation {
            FirstOrderEscalation::Lever(lever) => Self::Lever(lever),
            FirstOrderEscalation::NoTangentPlane(diag) => {
                Self::Lever(LeverEscalation::reading(diag))
            }
        }
    }
}

/// The symmetric-pad mutant reads a smooth verdict at a fit as it reads
/// one at a stated point (`seam-fit-symmetric-pad`).
fn seam_smooth_at_a_fit_mutant() -> bool {
    #[cfg(test)]
    {
        crate::pcurve_cache::mutants::seam_fit_symmetric_pad()
    }
    #[cfg(not(test))]
    {
        false
    }
}

/// A seam face as [`classify_seam`] reads it: its normal at the seam's
/// point, unnormalized, and its arm's two ends, one value where the arm
/// is read rather than bracketed.
struct SeamFaceReading<'a, T: Real> {
    normal: geom_core::Vec3<T>,
    lo: geom_core::Lever<Held<T>>,
    /// The face's own arm the reach is folded with; `None` where the
    /// reach alone bounds it (a spline face's bracket).
    hi: Option<geom_core::Lever<T>>,
    /// The face's jet there, a row of its chart where the edge is one.
    jet: FaceJet<'a, T>,
    bracketed: bool,
}

/// A seam face's [`SeamFaceReading`] (module docs).
fn seam_face_reading<'a, T: Decide>(
    face: SeamFace<'a, T>,
    p: Point3<T>,
    reach: ReachBounds<'_, T>,
    lane: Option<impl crate::NurbsLaneOf<T>>,
    band: Band,
) -> Result<SeamFaceReading<'a, T>, SeamEscalation> {
    let (chart, uv, row) = match face {
        SeamFace::Analytic(s) if s.spline_chart().is_some() => {
            return Err(SeamEscalation::SplineReadAsAnalytic);
        }
        SeamFace::Analytic(s) => {
            let arm = curvature_lever_arm(s, p);
            return Ok(SeamFaceReading {
                normal: implicit_gradient(s, p),
                lo: arm.held_read(),
                hi: Some(arm),
                jet: FaceJet::Implicit(s),
                bracketed: false,
            });
        }
        SeamFace::Spline { chart, uv, row, .. } => (
            chart,
            crate::chart_cover::named_in_domain(chart, uv, band),
            row,
        ),
    };
    // Where the chart's normal is defined is the chart's own question,
    // read over its control net's reach as the sector walk reads it; the
    // seam's reach is the arm's alone.
    let net = geom::cover::Cover::net(chart.control().to_vec());
    let net_reach = crate::ExtentBall::of_cover_from(net.as_ref(), p).lever();
    let jet =
        crate::regular_jet(chart, uv, net_reach.length(), band).map_err(SeamEscalation::Crease)?;
    // A smooth class is one over the farther face's reach, so what turn at the
    // chart's own seam is none is read there too: else the two ends of the
    // chart, one point, could answer apart. An analytic face's arm may cap
    // the class shorter, and the turn is then read the stricter. A Zero passes
    // there and a definite turn is a crease, refused.
    let turn_over = || {
        let far = reach.above(band).unwrap_or_else(|| reach.below());
        net_reach.max(far)
    };
    let (normal, _) = crate::dihedral_side::chart_normal_turning(
        chart,
        crate::FaceSense::ALONG,
        &jet,
        uv,
        (net_reach, turn_over),
        band,
    )
    .map_err(SeamEscalation::Crease)?;
    Ok(SeamFaceReading {
        normal: normal.vec(),
        lo: crate::curvature_arm::chart_arm_or_poison(lane, chart, p, reach.below()),
        hi: None,
        jet: FaceJet::on_row(jet, row),
        bracketed: true,
    })
}

/// Why [`wedge_decided`] could not classify: a rung of the levered
/// reading, or no tangent plane to read an angle between.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FirstOrderEscalation {
    /// The arm gate or the wedge's own reading escalated.
    Lever(LeverEscalation),
    /// The wedge's margin is invalid because a surface's implicit
    /// gradient is zero or undefined somewhere over the point's
    /// enclosure: the product of the two gradient magnitudes `sin θ`
    /// divides by is a readable value that reaches zero (a point on a
    /// cylinder's axis, a sphere's centre; a cone's apex is refused
    /// earlier, at the arm gate), so no tangent plane, and no
    /// angle, is defined there. Carries the wedge decision's own
    /// escalation, which is what [`classify_dihedral`] reports.
    NoTangentPlane(Indeterminate),
}

/// [`classify_dihedral`], keeping the wedge decision's reporting
/// margin for a refusal that quotes it (certification's
/// `NotTransverse`), and naming a missing tangent plane as its own
/// cause ([`FirstOrderEscalation::NoTangentPlane`]).
pub(crate) fn wedge_decided<T: Decide>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    p: Point3<T>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<(DihedralClass, Decided), FirstOrderEscalation> {
    read_dihedral(s1, s2, p, reach, band).map(|(dihedral, decided)| (dihedral.class(), decided))
}

/// The wedge between two faces whose normals at the point are `n1` and
/// `n2`, of any length, levered over the folded arm `arm`: the arm gate,
/// then the wedge decision ([`wedge_decided`]'s reading, whatever read
/// the normals).
fn wedge_of<T: Decide>(
    n1: geom_core::Vec3<T>,
    n2: geom_core::Vec3<T>,
    arm: ReachBounds<'_, T>,
    band: Band,
) -> Result<(DihedralClass, Decided), FirstOrderEscalation> {
    let magnitudes = n1.norm() * n2.norm();
    let sin_theta = n1.cross(n2).norm() / magnitudes;
    // The collapsed-arm gate (module docs): the wedge margin is only
    // meaningful through a definitely-positive arm, which the bound from
    // below proves ([`ReachBounds::below`]).
    let lo = arm.below();
    decide_positive(WedgeRead::Arm, Margin::of(lo.length()), band).map_err(|gate| {
        FirstOrderEscalation::Lever(at_wedge(
            LeverEscalation::arm(gate.erased()),
            lo,
            sin_theta,
            band,
        ))
    })?;
    // The cause of an invalid margin, read only once the decision has
    // refused, so no verdict can move. Past a certified arm, `sin θ` is
    // invalid only through the gradients: a poisoned one (no implicit
    // form, an off-locus point) poisons their magnitudes too; a
    // readable product of magnitudes means the quotient is undefined
    // because that product reaches zero, or a gradient is undefined
    // over the enclosure. Poison is a structure question
    // (`Real::is_poison`), not a decision on the value.
    let decided @ Decided { sign, .. } =
        decide_at_reach(DIHEDRAL_WEDGE_ROWS, Levered::first(sin_theta), arm, band).map_err(
            |diag| {
                if diag.source().margin.is_invalid() && !magnitudes.is_poison() {
                    FirstOrderEscalation::NoTangentPlane(diag.erased())
                } else {
                    FirstOrderEscalation::Lever(LeverEscalation::reading(diag.erased()))
                }
            },
        )?;
    let class = match sign {
        Sign::Positive => DihedralClass::Transverse,
        Sign::Zero => DihedralClass::Smooth,
        // Unreachable for a true magnitude (sin θ ≥ 0, arm ≥ 0): a
        // negative product would require poisoned inputs, which the
        // classifier already surfaced as Indeterminate. Kept total and
        // conservative: a definitely-negative "magnitude" still means
        // "definitely not coincident".
        Sign::Negative => DihedralClass::Transverse,
    };
    Ok((class, decided))
}

/// **The arm gate's escalation, quoted at the wedge it meters**: the arm
/// is in band or decided zero, and the reading it meters is the wedge
/// `sin θ · arm`, no longer than the arm up to the in-band excess of the
/// gradients' quotient over one (which
/// [`LeverEscalation::quoting_reading`] guards). A tolerance that decides the
/// arm but leaves that wedge in band reads no class, so the escalation
/// carries the wedge's own margin, through the arm gate's funnel
/// (`geom_brep::WedgeRead::ArmWedge`), and the tolerance it offers decides both.
/// Where the wedge reads zero at the tolerance the arm's refusal offers
/// ([`wedge_reads_zero_at_the_offer`]), it reads smooth at every tolerance
/// from there down to its own, so the arm binds and keeps its own margin:
/// an exactly zero wedge, and one that is only rounding on a tangent
/// seam, whose own value would offer a tolerance many decades below the
/// one that already decides the seam. An arm no smaller tolerance a run
/// admits decides positive — poisoned, decided negative, a zero on the
/// negative side, or one only a tolerance below `EPS_MIN` decides —
/// keeps its own too: there is no tolerance to quote
/// ([`LeverEscalation::re_quotes`]).
fn at_wedge<T: Decide>(
    escalation: LeverEscalation,
    arm: geom_core::Lever<T>,
    sin_theta: T,
    band: Band,
) -> LeverEscalation {
    let wedge = Margin::levered(sin_theta, arm);
    let Some(offered) = escalation.diag().offered_band() else {
        return escalation;
    };
    // `arm / wedge` is finite unless the wedge is exactly zero, or poison
    // (a gradient the arm's decided zero leaves unread, at a cone's apex).
    if !geom_core::is_finite_length(arm.length() / wedge.value())
        || wedge_reads_zero_at_the_offer(WedgeRead::WedgeAtArm, wedge, offered)
    {
        return escalation;
    }
    match decide_positive(WedgeRead::ArmWedge, Margin::of(wedge.value().abs()), band) {
        Err(diag) => escalation.quoting_reading(diag.erased()),
        // Only where `sin θ`'s in-band excess over one carries the wedge
        // past the band: the arm keeps its own margin, whose tolerance
        // decides that wedge too.
        Ok(()) => escalation,
    }
}

/// **Whether the wedge reads zero at the tolerance a refusal offers**:
/// the wedge `sin θ · arm`, at its own arm, decided under `name` in the
/// band at that tolerance ([`Indeterminate::offered_band`]), where the
/// refused margin (the arm, or the pairing's cosine at it) decides.
fn wedge_reads_zero_at_the_offer<N: geom_core::decision::Names, T: Decide>(
    name: N,
    wedge: Margin<T>,
    offered: Band,
) -> bool {
    matches!(
        decide_reported(name, wedge, offered),
        Ok(Decided {
            sign: Sign::Zero,
            ..
        })
    )
}

/// **The folded lever arm** of a surface pair at `p` (module docs):
/// `min(curvature arm of s1, curvature arm of s2, reach)` — the
/// smallest scale over which an angular or curvature defect between
/// the two accumulates into a gap, each arm a bound from above of the
/// reach ([`crate::ReachBounds::folded`], the fold's one home, which
/// [`classify_seam`] folds through too). Three sites must lever against
/// the SAME arm or their margins are not comparable: the first-order
/// wedge ([`classify_dihedral`]), the material pairing
/// ([`Tangency::pairing`]) and the second-order jet margin the tier-3
/// validator decides.
///
/// `crate::certify` reaches it directly and through
/// [`tangent_second_order`], the
/// smooth-join constructors through [`must_carry_over_edge`], which
/// composes it, and `topo::contact_verify` directly. The SSI
/// point decisions do not read it: their arm is
/// `crate::ssi::point_arm`'s, from the surfaces' largest principal
/// curvature, which this fold's [`curvature_lever_arm`] is not on a
/// cone or a torus. Nor do the two readers of [`gradient_alignment`]
/// before tangency, `contact_verify`'s `topo::ContactVerifyRead::Opposed` and
/// `crate::certify`'s `CertifyRead::TangentGapOrientation`: they lever the
/// normals' cosine by the faces' extent.
/// A new site levering against its own fold is a silent
/// non-comparability, so route new callers through this function. One
/// reader of the same sine does not: `topo`'s embedding question levers
/// it at how far the narrower face runs from the shared edge
/// (`docs/DESIGN.md` `[topology.tiers]`), on the class this fold's
/// reading gave the edge, which it reads from tier 3's verdict and never
/// decides. So the two agree on the class and differ in the margin
/// beside a face whose radius is far below its run
/// (`work/restfront/check-4-reads-an-edges-wedge-at-stations-where-the-embedding-question-reads-the-same-margin-over-the-whole-edge.md`).
pub fn folded_lever_arm<'r, T: Real>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    p: Point3<T>,
    reach: ReachBounds<'r, T>,
) -> ReachBounds<'r, T> {
    reach
        .folded(curvature_lever_arm(s1, p))
        .folded(curvature_lever_arm(s2, p))
}

/// [`folded_lever_arm`] of a length that is not a wedge's reach (an
/// edge's own extent, a caller's stated scale): the least of it and the
/// two faces' curvature arms.
#[must_use]
pub fn folded_lever<T: Real>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    p: Point3<T>,
    lever: geom_core::Lever<T>,
) -> geom_core::Lever<T> {
    folded_lever_arm(s1, s2, p, ReachBounds::exact(lever)).below()
}

/// **`WedgeRead::SecondOrder`** — the must-carry rule's one metered
/// spelling (D2/OQ7): at a point `p` where the tangent planes already
/// coincide ([`DihedralClass::Smooth`]), do the two surfaces still
/// DETERMINE the locus one order up?
///
/// The margin is the sagitta the relative transverse normal curvature
/// subtends over the pair's folded lever arm — `|κ_rel|·arm²/2` in
/// meters, `κ_rel` from [`crate::tangent_jet`] along `tangent` and
/// `arm` from [`folded_lever_arm`] — classified against the run's
/// linear band:
///
/// - **`Positive`** — jet-determinate: the surfaces determine the
///   locus, so prefer-intrinsic demands the intrinsic
///   [`crate::EdgeDescription::TangentIntersection`] and a constructor
///   that stores less is storing a description tier 3 will refuse.
/// - **`Zero`/`Negative`** — under-determined (a G2 join, a
///   same-surface split, coplanar planes): the conventional
///   description is the honest one, BY THIS PREDICATE.
/// - **`Err`** — in-band: near-osculating geometry that is certifiable
///   as neither, escalated typed at the caller (D4 ¶3).
///
/// **Why one home.** The constructor that stores the description and
/// the tier-3 arm that demands it must read the SAME quantity under
/// the SAME predicate name, or the demanded set and the stored set are
/// two sets and every disagreement is a spurious
/// `DescriptionNotAdjacent`. Every smooth-join arm in the sweep verbs,
/// the boolean rebuild's smooth seams and the split's section boundary
/// route here through [`must_carry_over_edge`], which is where the
/// gate and the verdict policy live; it and the whole-edge fold
/// ([`crate::edge_wedge_over`], which tier 3's check 4 and the boolean's
/// shared-rim routing read) read their stations through the one
/// [`second_order_walk`]. `Intersection`-tangency certification folds
/// this reading into a walk of its own, and `topo`'s contact table
/// decides the jet's same separation
/// ([`crate::TangentJet::separation_past`]) under its own name. A new
/// site spelling its own is a silent non-comparability.
///
/// The [`SecondOrder`] return carries the jet and the arm beside the
/// verdict, because the two callers that fold this into a longer walk
/// need the same numbers again a line later (the tangency certificate's
/// parallelism lever arm, the wedge's signed cusp side) and computing
/// them twice is how two spellings start.
pub fn tangent_second_order<T: Decide>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    p: Point3<T>,
    tangent: geom_core::Vec3<T>,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> SecondOrder<T> {
    let jet = crate::tangent::tangent_jet(s1, s2, p, tangent);
    let arm = folded_lever_arm(s1, s2, p, reach);
    let verdict = second_order_verdict(&jet, arm, band);
    SecondOrder {
        jet,
        arm: arm.below(),
        verdict,
    }
}

/// The one `geom_brep::WedgeRead::SecondOrder` decision: the sagitta `|κ_rel|`
/// subtends over `arm`, classified against `band`.
fn second_order_verdict<T: Decide>(
    jet: &crate::TangentJet<T>,
    arm: ReachBounds<'_, T>,
    band: Band,
) -> Result<Decided, Indeterminate> {
    decide_at_reach(TANGENT_SECOND_ORDER_ROWS, jet.separation(), arm, band)
        .map_err(Escalation::erased)
}

/// **The edge-level stations**: the certification schedule's interior
/// (`1..`[`crate::CERT_SAMPLES`]`-1`, through [`crate::sample_param`])
/// over `[t0, t1]`, as the carrier's point and tangent at each, each
/// numbered by its sample — the one home of the schedule, and of its
/// numbering, that the must-carry rule's first-order gate,
/// [`second_order_walk`] and tier 3's check 4 read.
///
/// An edge's wedge reads them through [`WedgeWalk::along_edge`](crate::WedgeWalk::along_edge), which
/// pairs them with the edge's faces.
pub(crate) fn interior_stations<T: Decide>(
    carrier: &geom::Curve3<T>,
    t0: T,
    t1: T,
) -> impl Iterator<Item = (u32, Station<T>)> + '_ {
    (1..crate::CERT_SAMPLES - 1)
        .map(move |i| (i, Station::on(carrier, crate::sample_param(t0, t1, i))))
}

/// One station of [`second_order_walk`]: the two quantities its
/// second-order margin is read from at the station's point.
#[derive(Clone, Copy, Debug)]
pub(crate) struct JetStation<T: Real> {
    /// The pair's jet at the point along the carrier tangent
    /// ([`crate::tangent_jet`], each face read by its kind).
    pub(crate) jet: crate::TangentJet<T>,
    /// The folded lever arm at the point ([`folded_lever_arm`]).
    pub(crate) arm: geom_core::Lever<T>,
}

/// A caller's per-station reads inside [`second_order_walk`]: one
/// before the station's second-order decision, one after a `Positive`
/// one. Either may stop the walk, which then answers
/// [`SecondOrderWalk::Stopped`] with the hook's break value. `()` is
/// the hook that reads nothing and never stops.
pub(crate) trait StationHook<T: Real> {
    /// What a stopped walk carries back.
    type Break;
    /// What the caller hands the hook with each station, beside it in
    /// the walk's schedule, so the hook never looks a station's reads up.
    type Item;
    /// Read at each station before its second-order decision.
    fn before_decision(
        &mut self,
        _station: &JetStation<T>,
        _item: &Self::Item,
    ) -> ControlFlow<Self::Break> {
        ControlFlow::Continue(())
    }
    /// Read at each station whose second-order decision was `Positive`.
    fn after_positive(
        &mut self,
        _station: &JetStation<T>,
        _item: &Self::Item,
    ) -> ControlFlow<Self::Break> {
        ControlFlow::Continue(())
    }
}

impl<T: Real> StationHook<T> for () {
    type Break = core::convert::Infallible;
    type Item = ();
}

/// [`second_order_walk`]'s answer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum SecondOrderWalk<B> {
    /// Every station read `Positive`, and `|κ_rel|` is certified bounded
    /// away from zero over the whole span ([`WalkSpan`]).
    Determinate,
    /// Every station read `Positive`, and the span is not certified: the
    /// stations' least `|κ_rel|` does not decide past the span's drift
    /// bound, or the pair has no drift bound over the carrier.
    Separated,
    /// A station read `Zero`/`Negative`.
    UnderDetermined,
    /// A station's bend was in band, none read `Zero`/`Negative`, and
    /// every station was read: the first in-band station's escalation.
    InBand(Indeterminate),
    /// The hook stopped the walk.
    Stopped(B),
}

/// **The span a [`second_order_walk`] certifies its bend over**: how far
/// `κ_rel` can drift between a station and the points it stands for, and
/// the span's end samples, which no station reads.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WalkSpan<'f, T: Real> {
    /// [`crate::TangentSpanBounds::kappa_drift`] at the walk's step;
    /// `None` outside the tangency certificate's lane.
    drift: Option<T>,
    /// The span's two ends with the faces read there, where it has ends.
    ends: Option<[ReadStation<'f, T>; 2]>,
}

/// A station with the two faces read at it.
type ReadStation<'f, T> = (Station<T>, [FaceJet<'f, T>; 2]);

impl<'f, T: Decide> WalkSpan<'f, T> {
    /// An edge's span `[t0, t1]` on `carrier`, read at the certification
    /// schedule ([`interior_stations`]), its two ends included.
    pub(crate) fn along(
        s1: &'f Surface<T>,
        s2: &'f Surface<T>,
        carrier: &geom::Curve3<T>,
        t0: T,
        t1: T,
    ) -> Self {
        let faces = [FaceJet::Implicit(s1), FaceJet::Implicit(s2)];
        Self {
            drift: crate::tangent_span_bounds(s1, s2, carrier, t0, t1).map(|b| b.kappa_drift),
            ends: Some([
                (Station::on(carrier, t0), faces),
                (Station::on(carrier, t1), faces),
            ]),
        }
    }

    /// A closed carrier read at stations `step` apart all the way round.
    pub(crate) fn around(
        s1: &Surface<T>,
        s2: &Surface<T>,
        carrier: &geom::Curve3<T>,
        step: T,
    ) -> Self {
        Self {
            drift: crate::tangent::tangent_step_bounds(s1, s2, carrier, step)
                .map(|b| b.kappa_drift),
            ends: None,
        }
    }

    /// A span no drift bound covers: a pair with a spline face, which
    /// the tangency certificate's lane declines
    /// ([`crate::tangent_span_bounds`]), so its bend is never certified
    /// along the span.
    pub(crate) const fn undrifted() -> Self {
        Self {
            drift: None,
            ends: None,
        }
    }
}

/// The tube margin's rows at its reach ([`decide_at_reach`]): separated
/// and not are two actions.
pub const TANGENT_TUBE_MARGIN_ROWS: ReachRows<WedgeRead, EverySign> = ReachRows {
    name: WedgeRead::TubeMargin,
    straddle: WedgeRead::TubeMarginStraddle,
    acts: EverySign,
};

/// **The tube decision**: whether `|κ_rel|`, read at least `kappa_min`
/// at samples whose drift bound is `drift`, is bounded away from zero
/// over the span they stand for. The one decision the tangency
/// certificate's tube check and [`second_order_walk`]'s determinacy both
/// read, so what the walk demands is what the certificate certifies.
pub(crate) fn tube_separation<T: Decide>(
    kappa_min: T,
    drift: T,
    arm: ReachBounds<'_, T>,
    band: Band,
) -> Result<Decided, Indeterminate> {
    decide_at_reach(
        TANGENT_TUBE_MARGIN_ROWS,
        crate::tangent::less_drift(kappa_min, drift),
        arm,
        band,
    )
    .map_err(Escalation::erased)
}

/// The least `|κ_rel|` and the least arm over the stations read so far
/// and one more ([`second_order_walk`]).
fn least_station<'r, T: Real>(
    least: Option<(T, ReachBounds<'r, T>)>,
    kappa: T,
    arm: ReachBounds<'r, T>,
) -> Option<(T, ReachBounds<'r, T>)> {
    Some(least.map_or((kappa, arm), |(k, least)| (k.min(kappa), least.least(arm))))
}

/// **The second-order walk** — [`tangent_second_order`]'s reading at
/// each of `stations` (a point on the contact and the tangent there),
/// in order, where the first station read `Zero`/`Negative` decides. A
/// station whose bend lands in the band does not stop the walk: the
/// stations after it are read too, and the walk answers `InBand` with the
/// first such station's escalation once none decided zero. Where every
/// station reads `Positive`, the bend is `Determinate` only where `|κ_rel|`
/// is certified bounded away from zero over the whole `span`: the least
/// `|κ_rel|` over the stations and the span's ends, less the drift bound
/// the tangency certificate reads over the same step, decided positive
/// under the certificate's own [`tube_separation`]. Otherwise it is
/// `Separated`. A `κ_rel` that changes sign between stations, or crosses
/// zero in an end gap, is a case of that rule: a sign change inside one
/// step leaves both neighbours within the drift of zero.
///
/// The one home of the walk's decision, which the must-carry rule
/// ([`must_carry_over_edge`]) and the whole-edge fold
/// ([`crate::edge_wedge_over`]) both ask: the constructor that stores a
/// description and the validators that demand it read one walk, so the
/// demanded set and the stored set are one set. The caller owns the
/// schedule — an edge passes [`interior_stations`], a closed rim its
/// every uniform phase — and a caller with reads of its own at each
/// station (the fold's material pairing and end) takes them through
/// `hook`, not a second loop.
///
/// The walk assumes the caller has established the contact as smooth
/// first-order at every station; it does not gate.
pub(crate) fn second_order_walk<'f, T: Decide, H: StationHook<T>>(
    stations: impl IntoIterator<Item = (Station<T>, [FaceJet<'f, T>; 2], H::Item)>,
    span: &WalkSpan<'f, T>,
    reach: ReachBounds<'_, T>,
    band: Band,
    hook: &mut H,
) -> SecondOrderWalk<H::Break> {
    let read = |station: &Station<T>, [f1, f2]: [FaceJet<'f, T>; 2]| {
        let arm = reach.folded(f1.arm(station.p)).folded(f2.arm(station.p));
        let jet = JetStation {
            jet: crate::tangent::jet_of(f1, f2, station.p, station.tau),
            arm: arm.below(),
        };
        (jet, arm)
    };
    // The least `|κ_rel|` and the least arm read so far.
    let mut least = None;
    // The first station whose bend read in band: the walk reads on past
    // it, so the stations after it are read too.
    let mut in_band = None;
    for (station, faces, item) in stations {
        let read_at = read(&station, faces);
        let station = &read_at.0;
        if let ControlFlow::Break(b) = hook.before_decision(station, &item) {
            return SecondOrderWalk::Stopped(b);
        }
        match second_order_verdict(&station.jet, read_at.1, band) {
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) => {}
            Ok(_) => return SecondOrderWalk::UnderDetermined,
            Err(source) => {
                in_band.get_or_insert(source);
                continue;
            }
        }
        least = least_station(least, read_at.0.jet.kappa_rel.abs(), read_at.1);
        if let ControlFlow::Break(b) = hook.after_positive(station, &item) {
            return SecondOrderWalk::Stopped(b);
        }
    }
    if let Some(source) = in_band {
        return SecondOrderWalk::InBand(source);
    }
    // No station at all reads nothing, the vacuous determinacy the
    // empty walk has always answered.
    if least.is_none() {
        return SecondOrderWalk::Determinate;
    }
    // Only a drift bound certifies the span, so the ends are read only
    // under one.
    let Some(drift) = span.drift else {
        return SecondOrderWalk::Separated;
    };
    for &(end, faces) in span.ends.iter().flatten() {
        let (station, arm) = read(&end, faces);
        least = least_station(least, station.jet.kappa_rel.abs(), arm);
    }
    match least {
        Some((kappa_min, arm)) => match tube_separation(kappa_min, drift, arm, band) {
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) => SecondOrderWalk::Determinate,
            Ok(_) | Err(_) => SecondOrderWalk::Separated,
        },
        None => SecondOrderWalk::Separated,
    }
}

/// [`tangent_second_order`]'s reading: the verdict, and the two
/// quantities it was read from.
#[derive(Clone, Copy, Debug)]
pub struct SecondOrder<T: geom_core::Real> {
    /// The pair's jet at the sample ([`crate::tangent_jet`]).
    pub jet: crate::TangentJet<T>,
    /// The folded lever arm the sagitta was subtended over
    /// ([`folded_lever_arm`]).
    pub arm: geom_core::Lever<T>,
    /// The classified sagitta — `Positive` jet-determinate,
    /// `Zero`/`Negative` under-determined, `Err` in-band (predicate
    /// `geom_brep::WedgeRead::SecondOrder`) — with its reporting margin.
    pub verdict: Result<Decided, Indeterminate>,
}

/// **The must-carry rule over an EDGE** — [`tangent_second_order`]'s
/// contract asked of a whole smooth join rather than one point, and
/// the one place a constructor decides what description such a join
/// carries.
///
/// The answer is typed: the metered predicate's own three ways, plus
/// the first-order refutation its premise needs:
///
/// - **[`MustCarryVerdict::JetDeterminate`]** — every station read
///   `Positive` and the pair is inside
///   [`crate::tangent_certificate_lane`]: the surfaces determine the
///   locus along the whole edge and the certificate can store it, so
///   prefer-intrinsic (D2/OQ7) demands the intrinsic
///   [`crate::EdgeDescription::TangentIntersection`].
/// - **[`MustCarryVerdict::UnderDetermined`]** — every station read
///   was smooth first-order and definite second-order, and no
///   intrinsic tangency is demanded: a station's second-order
///   separation read `Zero`/`Negative`, the separation is not certified
///   between the stations ([`second_order_walk`]'s span), or the pair
///   is outside the certificate's lane and cannot store one (see the
///   variant). The conventional description is the honest one either
///   way.
/// - **[`MustCarryVerdict::InBand`]** — a station was certifiable as
///   neither, carrying that station's escalation tagged with the rung
///   that raised it ([`WedgeEscalation`]): the caller refuses TYPED
///   (D4 ¶3). An in-band verdict is never silently either side, so no
///   caller may fold it into "conventional".
/// - **[`MustCarryVerdict::Transverse`]** — every station's tangent
///   planes are definitely distinct: the join is a corner, not a smooth
///   join, and the rule has no description to choose for it.
/// - **[`MustCarryVerdict::Mixed`]** — some stations read definitely
///   transverse and others definitely smooth, and none is in band. The
///   dihedral is continuous along the edge, so two neighbouring
///   stations that disagree bracket an in-band point the schedule did
///   not sample (D2): the edge is refused typed, naming those two
///   stations ([`MixedStations`]).
///
/// **Each station is gated first-order before it is metered
/// second-order.** [`tangent_second_order`]'s transverse direction
/// `n̂₁ × τ̂` is tangent to both surfaces only where their normals are
/// parallel, so off a smooth join its reading depends on the argument
/// order. Each station therefore asks [`classify_dihedral`] first —
/// symmetric in its two surfaces, levered against the same
/// [`folded_lever_arm`] — and only a `Smooth` station reaches the jet.
/// The arm is classified before any angle, so over a reach inside
/// the band's escalation threshold a genuine tangency answers `InBand`
/// under `geom_brep::WedgeRead::Arm`, not `UnderDetermined`.
///
/// **The verdict is the whole answer, and the only number that rides
/// with it is the DECIDING station's.** A reading taken beside the
/// verdict would be the first station's, which on a refusal is the one
/// station that did NOT fail — a caller reporting its margin as the
/// cause would report a margin that passed. The station that decided
/// is the one a caller has to name, and it is already inside
/// [`MustCarryVerdict::InBand`]'s [`MustCarryEscalation`]: the rung that
/// raised it (the first-order arm or wedge, or the second-order bend),
/// its margin, its band and the predicate it was classified
/// under. [`MustCarryVerdict::Mixed`] names the two stations that
/// bracket its unsampled in-band point. The three other verdicts carry
/// no cause, and a caller that wants the jet re-reads it at the station
/// it cares about through [`tangent_second_order`].
///
/// **The lane gates the DEMAND, and only that.**
/// [`crate::tangent_certificate_lane`] says whether the jet
/// certificate can store an intrinsic tangency for this carrier over
/// this pair, so an out-of-lane edge whose stations all read
/// `Positive` answers `UnderDetermined`, not `JetDeterminate`. Both
/// readings are every pair's: an in-band bend leaves the description
/// question open, which the rule refuses typed, lane or not. An
/// out-of-lane pair answers `UnderDetermined` only once every station
/// read is `Smooth` and definite second-order.
///
/// **A `Nurbs` or `Approx` surface answers `InBand` at the first
/// station, whatever its geometry.** Neither kind has an implicit
/// form, so [`implicit_gradient`] returns poison and
/// [`classify_dihedral`] escalates with an invalid margin — a
/// genuinely smooth join included. That refusal means "kind not
/// implemented", not ill-conditioned geometry, and the recourse an
/// [`Indeterminate`] renders for an invalid margin (check the inputs,
/// then the coincidence levers) names no lever that reaches it.
///
/// **The stations are the certification schedule's interior**
/// ([`interior_stations`]), read in two passes, in tier 3's order: the
/// first is the whole-edge fold's class pass, so the rule and the fold
/// read one class at one schedule ([`crate::edge_wedge_over`]).
/// Every station is classified first-order before any is metered
/// second-order: an in-band station anywhere answers `InBand`, else a
/// transverse one anywhere answers `Transverse` (every station) or
/// `Mixed` (some); only an edge smooth at every station descends into
/// [`second_order_walk`], where a station read `Zero`/`Negative` leaves
/// the bend under-determined, one in band refuses the description, and,
/// past every station, the span's certified bound decides.
/// The tier-3 must-carry arm re-asks
/// this question of the stored description through the same walk, and
/// that is what keeps the demanded set and the stored set ONE set: a
/// constructor reading a coarser schedule can store a description tier
/// 3 then refuses, and one reading a finer schedule can refuse what
/// tier 3 would have accepted. The order is part of that: tier 3
/// escalates at any first-order in-band station, so a walk that
/// answered `Transverse` or `Mixed` from an earlier station would
/// refuse an edge in other words than tier 3 does.
///
/// **The stations refute; the contact reader establishes** (C7). A
/// class the stations agree on is the edge's only where one reading of
/// the faces' contact over the whole edge proves it
/// ([`crate::WedgeWalk`]'s contact class, [`crate::contact`]): on a line
/// or a conic carrier the faces' gradients composed with it, an identity
/// that decides either class, and on a spline carrier the same identity
/// for a crease; elsewhere a crease's turn bound, and no reading of a
/// tangency, which answers `InBand` at [`MustCarryRung::Span`] as tier
/// 3's fold leaves it unread.
///
/// **The one home of the EDGE-level rule** — gate and verdict policy,
/// over the stations [`interior_stations`] owns and the walk
/// [`second_order_walk`] owns — as [`folded_lever_arm`] is of the fold
/// and [`tangent_second_order`] of the metered margin. A constructor
/// spelling its own is a second verdict policy, and the in-band case
/// is where such spellings have disagreed.
pub fn must_carry_over_edge<T: Decide>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    carrier: &geom::Curve3<T>,
    t0: T,
    t1: T,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> MustCarryVerdict {
    let faces = [FaceJet::Implicit(s1), FaceJet::Implicit(s2)];
    let stations = interior_stations(carrier, t0, t1).map(|(i, station)| (i, station, faces));
    let reads = match crate::edge_wedge::class_pass(stations, reach, band) {
        Ok(reads) => reads,
        Err((i, escalation)) => {
            return MustCarryVerdict::InBand(MustCarryEscalation::from(escalation).at_station(i));
        }
    };
    let class: Vec<_> = reads
        .iter()
        .map(|read| (read.sample, matches!(read.dihedral, Dihedral::Corner(_))))
        .collect();
    let crease = class.iter().any(|&(_, corner)| corner);
    if let Some(mixed) = MixedStations::class(&class) {
        return MustCarryVerdict::Mixed(mixed);
    }
    match pair_contact_class(s1, s2, carrier, (t0, t1), !crease, reach, band)
        .map_err(crate::edge_wedge::ContactRefusal::wedge)
    {
        Ok(_) if crease => return MustCarryVerdict::Transverse,
        Ok(_) => {}
        Err(crate::WedgeRefusal::Mixed(mixed)) => return MustCarryVerdict::Mixed(mixed),
        Err(crate::WedgeRefusal::InBand(escalation)) => {
            return MustCarryVerdict::InBand(MustCarryEscalation::over_span(escalation));
        }
    }
    let bend = match second_order_walk(
        reads.into_iter().map(|read| (read.station, read.faces, ())),
        &WalkSpan::along(s1, s2, carrier, t0, t1),
        reach,
        band,
        &mut (),
    ) {
        SecondOrderWalk::Determinate => crate::Bend::Determinate,
        SecondOrderWalk::Separated | SecondOrderWalk::UnderDetermined => {
            crate::Bend::UnderDetermined
        }
        SecondOrderWalk::InBand(source) => {
            return MustCarryVerdict::InBand(MustCarryEscalation::at(MustCarryRung::Bend, source));
        }
        SecondOrderWalk::Stopped(never) => match never {},
    };
    match Settled::tangency(bend, carrier, s1, s2) {
        Settled::Tangency { demanded: true } => MustCarryVerdict::JetDeterminate,
        _ => MustCarryVerdict::UnderDetermined,
    }
}

/// **Two analytic faces' contact class over their whole edge** (C7):
/// [`crate::WedgeWalk`]'s contact class on the walk of `s1` and `s2`,
/// each read through its own implicit normal, along `carrier` over
/// `span`, at the stations [`interior_stations`] owns. `tangency` is
/// the class the stations read: a touch where `true`, a crease where
/// `false`. The must-carry rule and the edge certificate's
/// `Intersection` and `TangentIntersection` arms read an edge through
/// this one door.
///
/// # Errors
///
/// As [`crate::WedgeWalk`]'s contact class.
pub(crate) fn pair_contact_class<T: Decide>(
    s1: &Surface<T>,
    s2: &Surface<T>,
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    tangency: bool,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<Option<NonzeroSign>, crate::edge_wedge::ContactRefusal> {
    pair_contact_held(&[], [s1, s2], carrier, (t0, t1), tangency, reach, band).0
}

/// [`pair_contact_class`], the contact read off the first of `kept` that
/// covers it, with the certificate of it that the edge may hold
/// ([`crate::contact_certificate`]).
pub(crate) fn pair_contact_held<T: Decide>(
    kept: &[&ContactCertificate<T>],
    [s1, s2]: [&Surface<T>; 2],
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    tangency: bool,
    reach: ReachBounds<'_, T>,
    band: Band,
) -> (
    Result<Option<NonzeroSign>, crate::edge_wedge::ContactRefusal>,
    Option<ContactCertificate<T>>,
) {
    let faces = [FaceJet::Implicit(s1), FaceJet::Implicit(s2)];
    let stations: Vec<_> = interior_stations(carrier, t0, t1)
        .map(|(i, station)| (i, station, faces))
        .collect();
    let side = |surface| crate::SideFace {
        surface,
        sense: crate::FaceSense::ALONG,
    };
    let walk = crate::WedgeWalk::along_edge(side(s1), side(s2), carrier, t0, t1);
    let (read, certificate) = ContactCertificate::read_or_derive(
        kept,
        crate::contact_certificate::ContactSupport {
            faces: [s1, s2],
            carrier,
            span: (t0, t1),
            reach,
            band,
        },
    );
    let class = walk
        .class_of(read, tangency, &stations, reach, band)
        .map(|crossed| crossed.map(|c| c.sign));
    (class, certificate)
}

/// **What a settled reading of an edge stores**: the one map from a
/// settled verdict to the edge's description, read by the must-carry
/// rule ([`MustCarryVerdict::description`], [`reask_pair`]) and by the
/// whole-edge fold ([`crate::WedgeWalk::description`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Settled {
    /// A corner at every station: the pair's `Intersection`.
    Corner,
    /// Smooth at every station, the intrinsic tangency `demanded` or not.
    Tangency {
        /// Whether the surfaces determine the locus and the certificate
        /// can store it.
        demanded: bool,
    },
}

impl Settled {
    /// A tangency whose stations read `bend`: the intrinsic tangency is
    /// demanded where the bend is jet-determinate and the pair is inside
    /// the certificate's lane over `carrier`
    /// ([`crate::tangent_certificate_lane`]), the one place that reads
    /// the lane.
    pub(crate) fn tangency<T: Real>(
        bend: crate::Bend,
        carrier: &geom::Curve3<T>,
        s1: &Surface<T>,
        s2: &Surface<T>,
    ) -> Self {
        Self::Tangency {
            demanded: bend == crate::Bend::Determinate
                && crate::tangent::tangent_certificate_lane(carrier, s1, s2),
        }
    }

    /// The description it stores over `pair`, witnessed at `witness`: a
    /// corner's `Intersection`, a demanded tangency's
    /// `TangentIntersection`, else the conventional description.
    pub(crate) fn description<T: Real>(
        self,
        pair: crate::SurfacePair,
        witness: Point3<T>,
    ) -> MustCarryDescription<T> {
        match self {
            Self::Corner => {
                MustCarryDescription::Intrinsic(crate::EdgeDescriptionSpec::Intersection {
                    pair,
                    selector: crate::CurveSelector::Witness(witness),
                })
            }
            Self::Tangency { demanded: true } => {
                MustCarryDescription::Intrinsic(crate::EdgeDescriptionSpec::TangentIntersection {
                    pair,
                    witness,
                })
            }
            Self::Tangency { demanded: false } => MustCarryDescription::Conventional,
        }
    }
}

/// **Readings of an edge that disagree**: two neighbouring stations,
/// named by their indices
/// in the schedule they were read on (an edge's certification schedule,
/// `1..`[`crate::CERT_SAMPLES`]`-1`, the `sample` a certification refusal
/// names; a rim's uniform phases from `0`): one read a corner and the
/// other a tangency, two corners of opposite sign, or, along a tangency,
/// two pairings or two ends that differ. The signed dihedral is
/// continuous along the edge, so between a class or a sign that differ
/// it passes through the ambiguous band at a point no station read (D2):
/// the edge is certifiable as neither a corner nor a smooth join. A
/// pairing or an end that differs is a material verdict the stations
/// never established, not known to be reachable through certified
/// geometry. Or the stations against the contact reader's one reading
/// of the whole edge ([`Self::Contrary`]), as the reader's stretch
/// where the contact turns ([`Self::Turn`]) is a reading of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MixedStations {
    /// A corner beside a tangency.
    Class {
        /// The station that read the faces meeting at a corner.
        transverse: u32,
        /// Its neighbour, which read them meeting smoothly.
        smooth: u32,
    },
    /// A convex corner beside a concave one.
    Sign {
        /// The station that read the corner convex.
        convex: u32,
        /// Its neighbour, which read it concave.
        concave: u32,
    },
    /// A tangency whose outward normals read aligned beside one whose
    /// normals read opposed.
    Pairing {
        /// The station that read them aligned.
        aligned: u32,
        /// Its neighbour, which read them opposed.
        opposed: u32,
    },
    /// Opposed faces reading a cusp beside a slit.
    End {
        /// The station that read the cusp.
        cusp: u32,
        /// Its neighbour, which read the slit.
        slit: u32,
    },
    /// The contact reader ([`crate::contact`]) read the faces crossing on
    /// one side of a stretch of the edge and touching, or crossing the
    /// other way, on the other: the contact turns inside it, a point no
    /// station need have read.
    Turn {
        /// Where the stretch starts on the reader's cover.
        from: crate::contact::CoverPoint,
        /// Where it ends.
        to: crate::contact::CoverPoint,
        /// Crossings of opposite sign on its two sides, rather than a
        /// crossing beside a touch.
        sign: bool,
    },
    /// Two faces that touch along the edge go on across it on one side of a
    /// stretch of it, and lie folded back on each other on the other side: a
    /// face turns over inside it, at a point no station need have read
    /// (`crate::contact::sides_along`).
    Fold {
        /// Where the stretch starts on the reader's cover.
        from: crate::contact::CoverPoint,
        /// Where it ends.
        to: crate::contact::CoverPoint,
    },
    /// The contact reader ([`crate::contact`]) decided over the whole
    /// edge a class its stations do not read: a definite disagreement of
    /// two readings C7 makes one, not an edge either leaves undecided.
    Contrary {
        /// The reader decided a crossing: where the stations read a
        /// tangency, or a corner of the other convexity. Else a touch,
        /// where they read a corner.
        crossing: bool,
    },
}

/// **The first neighbouring readings that disagree**, over readings in
/// schedule order each with its sample: the reading `is` matches first,
/// then the other. The one home of every bracket [`MixedStations`] names.
fn bracket<R: Copy + PartialEq>(reads: &[(u32, R)], is: impl Fn(R) -> bool) -> Option<(u32, u32)> {
    let w = reads.windows(2).find(|w| w[0].1 != w[1].1)?;
    let ([a, b], first) = ([w[0].0, w[1].0], w[0].1);
    Some(if is(first) { (a, b) } else { (b, a) })
}

impl MixedStations {
    /// The first disagreeing class bracket (`true` = transverse).
    pub(crate) fn class(reads: &[(u32, bool)]) -> Option<Self> {
        bracket(reads, |t| t).map(|(transverse, smooth)| Self::Class { transverse, smooth })
    }

    /// The first disagreeing sign bracket.
    pub(crate) fn sign(reads: &[(u32, Convexity)]) -> Option<Self> {
        bracket(reads, |c| c == Convexity::Convex)
            .map(|(convex, concave)| Self::Sign { convex, concave })
    }

    /// The first disagreeing pairing bracket.
    pub(crate) fn pairing(reads: &[(u32, MaterialPairing)]) -> Option<Self> {
        bracket(reads, |p| p == MaterialPairing::Aligned)
            .map(|(aligned, opposed)| Self::Pairing { aligned, opposed })
    }

    /// The first disagreeing end bracket.
    pub(crate) fn end(reads: &[(u32, WedgeEnd)]) -> Option<Self> {
        bracket(reads, |e| e == WedgeEnd::Cusp).map(|(cusp, slit)| Self::End { cusp, slit })
    }

    /// Whether the disagreement is first-order — the class or a corner's
    /// sign, which the geometry can be moved to settle — rather than a
    /// material verdict along a tangency, or two readings of one class
    /// that disagree, which no edit is known to reach.
    #[must_use]
    pub const fn is_first_order(self) -> bool {
        matches!(
            self,
            Self::Class { .. } | Self::Sign { .. } | Self::Turn { .. }
        )
    }

    /// Whether two readings of the whole edge decide it two ways
    /// ([`Self::Contrary`]): no reading shows the edge changing along it, so
    /// which class it has is undecided ([`crate::WedgeVerdict::is_undecided`]).
    #[must_use]
    pub const fn is_undecided(self) -> bool {
        matches!(self, Self::Contrary { .. })
    }

    /// **What a refusal on these stations ends with**, the one recourse
    /// policy over them: `recourse`, the caller's edit, where the
    /// disagreement is first-order and moving the geometry can settle it
    /// ([`Self::is_first_order`]); else `defect`, the kernel's ending with
    /// no recourse, where no edit is known to reach it. `defect` is
    /// [`geom_core::KERNEL_DEFECT_ENDING`] over an edge the operation
    /// computed, [`geom_core::KERNEL_OR_FILE_DEFECT_ENDING`] over one it
    /// may have read. Every refusal that renders mixed stations ends
    /// through it.
    #[must_use]
    pub fn ending<R: core::fmt::Display>(
        self,
        recourse: R,
        defect: &'static str,
    ) -> impl core::fmt::Display {
        StationsEnding {
            recourse: self.is_first_order().then_some(recourse),
            defect,
        }
    }

    /// **Where a refusal on these stations stands on the ladder**, by the
    /// same policy as [`Self::ending`]: `first_order` where the geometry
    /// can be moved to settle it, else a kernel fault ([`Aborts`]).
    ///
    /// # Errors
    ///
    /// [`Aborts`] where the disagreement is not first-order.
    ///
    /// [`Aborts`]: geom_core::ladder::Aborts
    pub fn refusal(
        self,
        first_order: geom_core::ladder::Refusal,
    ) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        if self.is_first_order() {
            Ok(first_order)
        } else {
            Err(geom_core::ladder::Aborts)
        }
    }
}

/// [`MixedStations::ending`]'s words: the recourse, or the defect ending
/// where there is none.
struct StationsEnding<R> {
    recourse: Option<R>,
    defect: &'static str,
}

impl<R: core::fmt::Display> core::fmt::Display for StationsEnding<R> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match &self.recourse {
            Some(recourse) => recourse.fmt(f),
            None => f.write_str(self.defect),
        }
    }
}

impl core::fmt::Display for MixedStations {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match *self {
            Self::Class { transverse, smooth } => write!(
                f,
                "the faces meet at a corner at sample {transverse} and smoothly at sample \
                 {smooth}, so they turn tangent between them, too near to classify"
            ),
            Self::Sign { convex, concave } => write!(
                f,
                "the faces meet at a convex corner at sample {convex} and a concave one at \
                 sample {concave}, so they turn tangent between them, too near to classify"
            ),
            Self::Pairing { aligned, opposed } => write!(
                f,
                "the material of two smoothly meeting faces lies on one side at sample \
                 {aligned} and on opposite sides at sample {opposed}"
            ),
            Self::End { cusp, slit } => write!(
                f,
                "two smoothly meeting faces close a cusp at sample {cusp} and a slit at \
                 sample {slit}"
            ),
            Self::Contrary { crossing: true } => write!(
                f,
                "the edge's contact reading decides its faces cross along all of it, in a way \
                 its samples do not read: the two readings disagree"
            ),
            Self::Contrary { crossing: false } => write!(
                f,
                "the edge's contact reading decides its faces touch along all of it, where its \
                 samples read a corner: the two readings disagree"
            ),
            Self::Fold { from, to } => write!(
                f,
                "the faces go on across the edge on one side of the stretch of it from {from} \
                 to {to} of its contact reading, and are folded back on each other on the other: \
                 a face turns over inside it"
            ),
            Self::Turn { from, to, sign } => {
                let sides = if sign {
                    "at a convex corner on one side and a concave one on the other"
                } else {
                    "at a corner on one side and smoothly on the other"
                };
                write!(
                    f,
                    "the faces meet {sides} of the stretch of the edge from {from} to {to} of \
                     its contact reading, so they turn tangent inside it, too near to classify"
                )
            }
        }
    }
}

/// What a join stores, by the must-carry rule's verdict
/// ([`MustCarryVerdict::description`]) or by its whole wedge
/// ([`crate::WedgeWalk::description`]).
#[derive(Clone, Debug)]
pub enum MustCarryDescription<T: Real> {
    /// The intrinsic description over the pair the rule was asked about:
    /// a determinate tangency's
    /// [`crate::EdgeDescriptionSpec::TangentIntersection`], or a crease's
    /// [`crate::EdgeDescriptionSpec::Intersection`]; the caller stores it
    /// on its carrier.
    Intrinsic(crate::EdgeDescriptionSpec<T>),
    /// The conventional description: a locus the pair under-determines
    /// ([`crate::EdgeDescriptionSpec::OnPair`]). Whether the stored
    /// carrier is restated or the exact carrier stated is the caller's:
    /// a sweep-minted edge already stores its locus and restates it,
    /// while a blend contact edge stores a chord scaffold and states the
    /// locus fresh ([`MustCarryDescription::spec`]).
    Conventional,
}

impl<T: Real> MustCarryDescription<T> {
    /// The description stated fresh: the intrinsic tangency, or the
    /// conventional one where the edge rests (`rest`, which the body's
    /// one home decides: `topo::rest_locus`).
    #[must_use]
    pub fn spec(self, rest: RestLocus) -> crate::EdgeDescriptionSpec<T> {
        match self {
            Self::Intrinsic(description) => description,
            Self::Conventional => rest.spec(),
        }
    }

    /// The description restated over `curve`, an edge at rest whose
    /// description the rule demands anew: the intrinsic tangency, or the
    /// conventional one restated where the edge rests, its declaration
    /// carried ([`crate::EdgeCurve::restated_at`]).
    #[must_use]
    pub fn restated(
        self,
        curve: &crate::EdgeCurve<T>,
        rest: RestLocus,
    ) -> crate::EdgeDescriptionSpec<T> {
        match self {
            Self::Intrinsic(description) => description,
            Self::Conventional => curve.restated_at(rest).description,
        }
    }
}

/// **Where a conventional edge between two faces rests** (D2): in the
/// chart of the one surface record both faces wear, or as the pair of
/// two records, which at rest are two surfaces (DESIGN
/// `[coincidence.door]`). Decided by key in one home ([`rest_locus`]);
/// every door states what that home decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestLocus {
    /// The one surface's chart.
    Chart(crate::SurfaceKey),
    /// The pair of two distinct surfaces.
    Pair(crate::SurfacePair),
}

/// **Where a conventional edge between two surface records rests**, by
/// key ([`RestLocus`]): one record on both sides is one surface, and the
/// edge rests in its chart; two records are two surfaces at rest, and it
/// rests on their pair. Where an act decided two faces one carrier it
/// left them on one record (`topo`'s README `[topo.one-record]`), so no
/// value is read here.
///
/// The pair's certificate is incidence on both surfaces, which holds
/// whether or not they are one carrier, so the description is true under
/// either reading. **What a reader must not do with a pair**: an `OnPair`
/// may lie between two near-coincident surfaces whose intersection is
/// ill-conditioned or absent; the stored carrier is the pair's defining
/// data, and no reader derives the edge's geometry from the pair's
/// section. A door that moves such an edge carries or re-sections its
/// carrier and re-asks the rule over it ([`reask_pair`]).
#[must_use]
pub fn rest_locus([ka, kb]: [crate::SurfaceKey; 2]) -> RestLocus {
    if ka == kb {
        RestLocus::Chart(ka)
    } else {
        RestLocus::Pair(crate::SurfacePair::new(ka, kb))
    }
}

impl RestLocus {
    /// The conventional description resting there, derived from the
    /// carrier: an image the door derives, or the pair.
    #[must_use]
    pub fn spec<T: Real>(self) -> crate::EdgeDescriptionSpec<T> {
        match self {
            Self::Chart(surface) => crate::EdgeDescriptionSpec::chart(surface),
            Self::Pair(pair) => crate::EdgeDescriptionSpec::on_pair(pair),
        }
    }
}

/// A join entered as definitely smooth, as the must-carry rule is asked
/// about it ([`must_carry_description`]): its two surfaces with their
/// keys, in either order, and the edge between them — its carrier, its
/// parameter interval and its witness — with the faces' extent the
/// wedge is levered at ([`folded_lever_arm`]).
#[derive(Clone, Copy)]
pub struct SmoothJoin<'a, T: Real> {
    /// The two surfaces, each with its key.
    pub surfaces: [(crate::SurfaceKey, &'a Surface<T>); 2],
    /// The edge's carrier.
    pub carrier: &'a geom::Curve3<T>,
    /// The edge's parameter interval on the carrier.
    pub interval: (T, T),
    /// How far the farther of the edge's two faces runs from it
    /// (`topo::wedge_reach`), never the edge's own extent.
    pub reach: ReachBounds<'a, T>,
    /// The witness an intrinsic description stores.
    pub witness: Point3<T>,
}

/// **What a definitely-smooth join stores**, or the caller's typed
/// refusal: the surfaces put in their pair's key order
/// ([`crate::SurfacePair::sorted`]), the rule over the edge
/// ([`must_carry_over_edge`]), and its verdict mapped to a description
/// ([`MustCarryVerdict::description`]): the conventional one is the
/// pair itself ([`crate::EdgeDescriptionSpec::OnPair`]), so no caller
/// chooses a chart.
///
/// Each refusal is built by the caller: an in-band station's escalation,
/// tagged with the rung that raised it (the first-order arm or wedge, or
/// the second-order bend), through `escalated`, and a refuted smooth
/// premise through `refuted` — with the two bracketing stations where
/// the edge is mixed ([`MixedStations`]), `None` where every station
/// read a corner.
///
/// # Errors
///
/// What `escalated` or `refuted` builds, on an in-band, transverse or
/// mixed verdict.
pub fn must_carry_description<T: Decide, E>(
    join: SmoothJoin<'_, T>,
    band: Band,
    escalated: impl FnOnce(MustCarryEscalation) -> E,
    refuted: impl FnOnce(Option<MixedStations>) -> E,
) -> Result<MustCarryDescription<T>, E> {
    let [(ka, a), (kb, b)] = join.surfaces;
    let (pair, [sa, sb]) = crate::SurfacePair::sorted(ka, a, kb, b);
    let (t0, t1) = join.interval;
    match must_carry_over_edge(sa, sb, join.carrier, t0, t1, join.reach, band)
        .description(pair, join.witness)
    {
        Ok(description) => Ok(description),
        Err(MustCarryRefusal::InBand(escalation)) => Err(escalated(escalation)),
        Err(MustCarryRefusal::Refuted) => Err(refuted(None)),
        Err(MustCarryRefusal::Mixed(stations)) => Err(refuted(Some(stations))),
    }
}

/// Why a conventional pair re-asked the rule ([`reask_pair`]) has no
/// description.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PairRefusal {
    /// A station certifiable as neither, with its escalation.
    InBand(MustCarryEscalation),
    /// Readings of the edge that disagree ([`MixedStations`]): two
    /// neighbouring stations, or the stations and the contact reader.
    Mixed(MixedStations),
}

/// **A conventional pair re-asked the must-carry rule** after a door
/// changed its edge: its span (a split, a join, a re-anchored end), its
/// faces' extent `reach`, or its surfaces (an offset). The verdict reads
/// the stations over the span and the wedge at `reach` as well as the
/// pair, so an `OnPair` stays one only where the rule still reads the
/// join under-determined over the edge as it now stands. A corner
/// is the pair's `Intersection` and a determinate tangency its
/// `TangentIntersection`, each witnessed at the carrier's middle and
/// derived, so a declaration does not ride either; under-determined
/// keeps the pair with `declared`.
///
/// # Errors
///
/// [`PairRefusal`] on an in-band or mixed verdict.
pub fn reask_pair<T: Decide>(
    surfaces: [(crate::SurfaceKey, &Surface<T>); 2],
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    reach: ReachBounds<'_, T>,
    declared: Option<crate::mapped::MappedCurve<T>>,
    band: Band,
) -> Result<crate::EdgeDescriptionSpec<T>, PairRefusal> {
    let [(ka, a), (kb, b)] = surfaces;
    let (pair, [sa, sb]) = crate::SurfacePair::sorted(ka, a, kb, b);
    let witness = carrier.mid_point(t0, t1);
    let settled = match must_carry_over_edge(sa, sb, carrier, t0, t1, reach, band) {
        MustCarryVerdict::Transverse => Settled::Corner,
        MustCarryVerdict::JetDeterminate => Settled::Tangency { demanded: true },
        MustCarryVerdict::UnderDetermined => Settled::Tangency { demanded: false },
        MustCarryVerdict::Mixed(stations) => return Err(PairRefusal::Mixed(stations)),
        MustCarryVerdict::InBand(escalation) => return Err(PairRefusal::InBand(escalation)),
    };
    Ok(match settled.description(pair, witness) {
        MustCarryDescription::Intrinsic(description) => description,
        MustCarryDescription::Conventional => crate::EdgeDescriptionSpec::OnPair { pair, declared },
    })
}

/// **A chart image a door kept, re-asked the must-carry rule** over
/// the edge as the door leaves it: its extent (a split, a join, a
/// re-anchored end) or its surfaces (an offset). `surfaces` are the
/// edge's two sides after the door, each with its key, and `reach` the
/// wedge's lever ([`folded_lever_arm`]: the faces' extent).
///
/// A chart image is a conventional form: it claims the two surfaces
/// under-determine the locus, which the rule reads over the edge and
/// its faces' reach as well as its pair. So the door asks again, as it does an
/// `OnPair` ([`reask_pair`]): `Some` is the intrinsic description the
/// rule now demands — the pair's `Intersection` at a corner, its
/// `TangentIntersection` at a determinate tangency, each derived, so a
/// declaration does not ride either — and `None` keeps the image, where
/// the rule still reads the join under-determined or the edge falls
/// outside it (one surface on both sides, or a spline face beside it).
/// The caller leaves a wrap image alone: it bounds one face.
///
/// # Errors
///
/// [`PairRefusal`] on an in-band or mixed verdict.
pub fn reask_chart<T: Decide>(
    surfaces: [(crate::SurfaceKey, &Surface<T>); 2],
    carrier: &geom::Curve3<T>,
    interval: (T, T),
    reach: ReachBounds<'_, T>,
    band: Band,
) -> Result<Option<crate::EdgeDescriptionSpec<T>>, PairRefusal> {
    let [(ka, a), (kb, b)] = surfaces;
    if ka == kb || !must_carry_reads(a, b) {
        return Ok(None);
    }
    Ok(
        match reask_pair(surfaces, carrier, interval, reach, None, band)? {
            crate::EdgeDescriptionSpec::OnPair { .. } => None,
            intrinsic => Some(intrinsic),
        },
    )
}

/// **Whether the must-carry rule reads a pair**: both surfaces have an
/// implicit form. A spline surface (`Nurbs`, `Approx`) has none, so the
/// rule answers in band at its first station whatever the geometry
/// ([`must_carry_over_edge`]), and a door re-asking a description over
/// such a pair leaves it to the spline lanes ([`reask_chart`]).
#[must_use]
pub fn must_carry_reads<T: Real>(a: &Surface<T>, b: &Surface<T>) -> bool {
    a.spline_chart().is_none() && b.spline_chart().is_none()
}

/// Why a join entered as definitely smooth gets no description:
/// [`must_carry_description`] routes it to its caller's typed refusals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MustCarryRefusal {
    /// [`MustCarryVerdict::InBand`]: certifiable as neither, refused
    /// typed with the deciding station's escalation (D4 ¶3) — never
    /// folded into either description.
    InBand(MustCarryEscalation),
    /// [`MustCarryVerdict::Transverse`]: every station read the join a
    /// corner, refuting the smooth premise the caller entered on.
    Refuted,
    /// [`MustCarryVerdict::Mixed`]: the stations disagree, bracketing an
    /// unsampled in-band point (D2), refused typed with the two.
    Mixed(MixedStations),
}

impl MustCarryVerdict {
    /// The one mapping from the verdict to what the join stores:
    /// jet-determinate ⇒ the intrinsic `TangentIntersection { pair,
    /// witness }`, under-determined ⇒ conventional, in-band, transverse
    /// and mixed ⇒ a typed refusal. `pair` names the surfaces
    /// [`must_carry_over_edge`] was asked about.
    ///
    /// # Errors
    ///
    /// [`MustCarryRefusal`] on an in-band, transverse or mixed verdict.
    pub fn description<T: Real>(
        self,
        pair: crate::SurfacePair,
        witness: Point3<T>,
    ) -> Result<MustCarryDescription<T>, MustCarryRefusal> {
        match self {
            Self::JetDeterminate => {
                Ok(Settled::Tangency { demanded: true }.description(pair, witness))
            }
            Self::UnderDetermined => {
                Ok(Settled::Tangency { demanded: false }.description(pair, witness))
            }
            Self::InBand(source) => Err(MustCarryRefusal::InBand(source)),
            Self::Transverse => Err(MustCarryRefusal::Refuted),
            Self::Mixed(stations) => Err(MustCarryRefusal::Mixed(stations)),
        }
    }
}

/// [`must_carry_over_edge`]'s verdict.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MustCarryVerdict {
    /// Every interior station of the certification schedule read a
    /// definitely-positive second-order separation, `|κ_rel|` is
    /// certified bounded away from zero over the whole edge (the
    /// tangency certificate's own tube decision, [`tube_separation`]),
    /// and the pair is inside [`crate::tangent_certificate_lane`]: the
    /// intrinsic description is demanded, and its certificate certifies
    /// it.
    JetDeterminate,
    /// The join is smooth first-order at every station read, and no
    /// intrinsic tangency is demanded, for one of two reasons.
    ///
    /// - A station's second-order separation was definitely
    ///   `Zero`/`Negative` (a G2 join, a same-surface split, coplanar
    ///   planes), or every station's was positive and the separation
    ///   is not certified between them (a bend whose `κ_rel` crosses
    ///   zero off the stations): the conventional description is the
    ///   honest one, by this predicate.
    /// - The pair is outside [`crate::tangent_certificate_lane`]: every
    ///   interior station read `Smooth` first-order and `Positive`
    ///   second-order, and the certificate cannot store an intrinsic
    ///   tangency there. A transverse or in-band station out of lane,
    ///   at either order, answers `Transverse` or `InBand`, exactly as
    ///   in lane.
    UnderDetermined,
    /// A station was in-band: near-osculating geometry, certifiable as
    /// neither, carrying that station's escalation for the caller to
    /// refuse typed, tagged with the reading that raised it.
    InBand(MustCarryEscalation),
    /// Every station's tangent planes are definitely distinct
    /// ([`DihedralClass::Transverse`]): the join is not first-order
    /// smooth, so the second-order question was never posed and the
    /// rule has no description to choose. A caller whose premise was a
    /// smooth join has had that premise refuted:
    /// [`MustCarryVerdict::description`] refuses it
    /// ([`MustCarryRefusal::Refuted`]).
    Transverse,
    /// Readings of the edge that disagree, none in band
    /// ([`MixedStations`]): stations that read definitely transverse
    /// beside others that read definitely smooth, whose bracket encloses
    /// an in-band point the schedule did not sample, or the stations
    /// against the contact reader's one reading of the whole edge. The
    /// edge is certifiable as neither (D2), and every caller refuses it
    /// typed, tier 3 included.
    Mixed(MixedStations),
}

/// **Which end of the wedge range** two tangent faces with opposed
/// outward normals make (D1's tier-3 table, [`crate::WedgeVerdict`]): the
/// material in the vanishing crescent between them, or everywhere but.
///
/// The two ends are one verdict under `revert`: reverting a body negates
/// every face's outward normal, which negates the material κ_rel and maps
/// `Cusp` ↔ `Slit` — so the pair is legal together or not at all, exactly
/// as the ruling states.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WedgeEnd {
    /// Wedge = 0: a cusp, material in the vanishing crescent between
    /// two tangent faces.
    Cusp,
    /// Wedge = 2π: a knife slit, the cusp's `revert` image — material
    /// everywhere but the vanishing crescent.
    Slit,
}

impl WedgeEnd {
    /// **Which side of a half turn the end is on**, by the angle of
    /// material: a cusp's is the least there is, so it is convex, and a
    /// slit's the greatest, so it is concave.
    #[must_use]
    pub const fn side(self) -> Convexity {
        match self {
            Self::Cusp => Convexity::Convex,
            Self::Slit => Convexity::Concave,
        }
    }

    /// The verdict's name, for messages.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Cusp => "cusp (wedge 0)",
            Self::Slit => "slit (wedge 2π)",
        }
    }
}

/// The **material pairing** at a tangency sample: which way the two
/// faces' material sides face each other across their shared tangent
/// plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaterialPairing {
    /// Outward normals definitely aligned: one material side, so the
    /// two faces continue one another — the legal π seam.
    Aligned,
    /// Outward normals definitely opposed: the material sides face
    /// each other and the wedge is one of the two ends, 0 or 2π.
    Opposed,
}

/// **How two faces' outward normals stand at a point** ([`normals_alignment`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientAlignment {
    /// The cosine decided positive: the normals point one way.
    Same,
    /// The cosine decided negative: they point opposite ways.
    Reversed,
    /// The cosine decided zero past a lever decided positive: the normals
    /// stand so near square that their cosine, metered at the lever, is
    /// inside the band's zero (`|cos θ| < zero / lever`).
    Perpendicular,
}

/// **Two normals' alignment, with the reading that decided it**
/// ([`normals_alignment`]). The material pairing of the two faces is read
/// off it ([`AlignmentReading::pairing`]), never off the cosine again.
#[derive(Clone, Copy, Debug)]
pub struct AlignmentReading<N> {
    alignment: GradientAlignment,
    decided: Decided,
    name: N,
    band: Band,
}

impl<N: geom_core::decision::Names> AlignmentReading<N> {
    /// The verdict.
    #[must_use]
    pub const fn alignment(&self) -> GradientAlignment {
        self.alignment
    }

    /// The reading the cosine was decided on.
    #[must_use]
    pub const fn decided(&self) -> Decided {
        self.decided
    }

    /// **The two faces' material pairing**: one material side where their
    /// outward normals point one way, facing each other where they point
    /// opposite ways. That it is a pairing at all, the faces' tangent
    /// planes coinciding, is the caller's proof, not this reading's.
    ///
    /// # Errors
    ///
    /// A [`GradientAlignment::Perpendicular`] reading names no side: it is
    /// refused under the reading's name as the nonzero gate refuses a
    /// decided zero.
    pub fn pairing(&self) -> Result<MaterialPairing, N::Escalation> {
        match self.alignment {
            GradientAlignment::Same => Ok(MaterialPairing::Aligned),
            GradientAlignment::Reversed => Ok(MaterialPairing::Opposed),
            GradientAlignment::Perpendicular => Err(geom_core::k_stats::gate_rejection(
                self.name,
                self.decided,
                self.band,
                SizedPass::NonZero,
            )),
        }
    }
}

/// **`gradient_alignment`** — [`normals_alignment`] of `s1`'s and `s2`'s
/// implicit gradients at `p`, each turned outward by its face's
/// `Face::sense` bit (`senses`, in the surfaces' order; `[true, true]`
/// reads the carriers' own gradients).
///
/// # Errors
///
/// As [`normals_alignment`].
#[allow(clippy::too_many_arguments)] // two faces read at a point, the lever and the name
pub fn gradient_alignment<N: geom_core::decision::Names, T: Decide>(
    name: N,
    s1: &Surface<T>,
    s2: &Surface<T>,
    p: Point3<T>,
    [sense1, sense2]: [crate::FaceSense; 2],
    lever: geom_core::Lever<T>,
    band: Band,
) -> Result<AlignmentReading<N>, AlignmentUnread<N::Escalation>> {
    normals_alignment(
        name,
        OutwardNormal::from_chart(implicit_gradient(s1, p).normalize(), sense1),
        OutwardNormal::from_chart(implicit_gradient(s2, p).normalize(), sense2),
        lever,
        band,
    )
}

/// **Why two normals' alignment did not read** ([`gradient_alignment`]):
/// which of its two margins is undecided.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AlignmentUnread<E> {
    /// The normals' cosine, under the caller's decision.
    Cosine(E),
    /// The cosine decided zero over a lever not decided to have any
    /// length, which reads every pair of normals square.
    Lever(Escalation<WedgeRead>),
}

impl<E> AlignmentUnread<E> {
    /// The undecided reading, the caller's own through `erase`.
    pub fn erased(self, erase: impl FnOnce(E) -> Indeterminate) -> Indeterminate {
        match self {
            Self::Cosine(why) => erase(why),
            Self::Lever(why) => why.erased(),
        }
    }
}

/// **The one reading of two faces' outward normals against each other**:
/// their cosine levered at `lever`, decided as `name`. Every pairing of
/// two faces at a point is read here: a tangency's
/// ([`Tangency::pairing`]), two parallel planes'
/// ([`crate::carrier_pose()`]), and a contact's or a certificate's
/// orientation before tangency ([`gradient_alignment`]). The normals are
/// [`OutwardNormal`]s, so the faces' senses were folded in where they
/// were minted.
///
/// A cosine decided zero is [`GradientAlignment::Perpendicular`] only
/// once `lever` is decided positive (`WedgeRead::AlignmentLever`): a
/// collapsed lever reads every pair zero, and refuses here.
///
/// The lever is the caller's, as [`classify_dihedral`]'s reach is: a
/// reader before tangency meters the cosine over the faces' extent, and
/// a tangency over the arm its class was decided on.
///
/// # Errors
///
/// [`AlignmentUnread`]: the cosine under `name`, in band or poisoned, or
/// the lever where the cosine decided zero over one not decided positive.
pub(crate) fn normals_alignment<N: geom_core::decision::Names, T: Decide>(
    name: N,
    n1: OutwardNormal<T>,
    n2: OutwardNormal<T>,
    lever: geom_core::Lever<T>,
    band: Band,
) -> Result<AlignmentReading<N>, AlignmentUnread<N::Escalation>> {
    let cosine = n1.vec().dot(n2.vec());
    let decided = decide_reported(name, Margin::levered(cosine, lever), band)
        .map_err(AlignmentUnread::Cosine)?;
    let alignment = match decided.sign {
        Sign::Positive => GradientAlignment::Same,
        Sign::Negative => GradientAlignment::Reversed,
        Sign::Zero => {
            decide_positive(WedgeRead::AlignmentLever, Margin::of(lever.length()), band)
                .map_err(AlignmentUnread::Lever)?;
            GradientAlignment::Perpendicular
        }
    };
    Ok(AlignmentReading {
        alignment,
        decided,
        name,
        band,
    })
}

/// **A smooth point's material pairing** ([`normals_alignment`] as a
/// pairing): the refusal quoted at the wedge where its tolerance would
/// not decide the wedge ([`pairing_at_wedge`]).
pub(crate) fn smooth_pairing<T: Decide>(
    n_plus: OutwardNormal<T>,
    n_minus: OutwardNormal<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<MaterialPairing, Indeterminate> {
    // A gate that passes only a definite sign: a Zero is `Perpendicular`,
    // which [`AlignmentReading::pairing`] refuses whichever bound of the
    // reach reads it, so it is levered at the bound from below the class
    // was read on, alone ([`crate::gate_at_reach`]).
    normals_alignment(WedgeRead::MaterialSide, n_plus, n_minus, arm, band)
        .map_err(|why| why.erased(Escalation::erased))
        .and_then(|reading| reading.pairing().map_err(Escalation::erased))
        .map_err(|refusal| {
            let (a, b) = (n_plus.vec(), n_minus.vec());
            pairing_at_wedge(refusal, a.cross(b).norm(), arm, band)
        })
}

/// **The pairing's refusal, quoted at the wedge where its tolerance would
/// not decide the wedge.** At the tolerance its refusal offers the
/// pairing decides, but the same smaller tolerance re-reads the wedge
/// `sin θ · arm` the smooth verdict was read on, and where that lands in
/// band the edge refuses on its dihedral instead. So where the wedge does
/// not read zero at the pairing's offered tolerance
/// ([`wedge_reads_zero_at_the_offer`]), the refusal carries the wedge's
/// own margin through its funnel (`geom_brep::WedgeRead::PairingWedge`), and the
/// tolerance it offers decides the wedge positive: the edge reads as a
/// crease, and the pairing is not asked. A refusal that offers no
/// tolerance keeps its margin, as does a wedge decided positive, whose
/// crease every smaller tolerance keeps.
fn pairing_at_wedge<T: Decide>(
    refusal: Indeterminate,
    sin_theta: T,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Indeterminate {
    let Some(offered) = refusal.offered_band() else {
        return refusal;
    };
    let wedge = Margin::levered(sin_theta, arm);
    if wedge_reads_zero_at_the_offer(WedgeRead::PairingOfferWedge, wedge, offered) {
        return refusal;
    }
    match decide_positive(WedgeRead::PairingWedge, wedge, band) {
        Err(wedge) => wedge.erased(),
        Ok(()) => refusal,
    }
}

/// `kappa_rel` signed into the plus face's outward frame, by the two sign
/// steps of [`crate::TangentJet::material_bend`].
pub(crate) fn material_kappa_rel<T: Real>(kappa_rel: T, sense_plus: crate::FaceSense) -> T {
    (!sense_plus).signed(kappa_rel)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Tol;
    use geom_core::{Point3, Vec3};

    use geom_core::test_support::fixture_lever;

    use super::*;
    use crate::LeverRung;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn eps() -> f64 {
        Tol::witness().get().eps
    }

    /// An in-band extent escalates the arm gate, named as the arm,
    /// before any angle is read (the reading's row is
    /// `near_tangent_planes_escalate`).
    #[test]
    fn an_in_band_arm_escalates_as_the_arm() {
        // At the least ε the arm offers no tolerance, so it quotes no
        // wedge: only the predicate's quoting stands down.
        let offers = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "an_in_band_arm_escalates_as_the_arm",
        );
        let b = band();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let floor = plane(Vec3::unit_z(), Vec3::unit_x());
        let wall = plane(Vec3::unit_x(), Vec3::unit_y());
        let err = classify_dihedral(
            &floor,
            &wall,
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(mid)),
            b,
        )
        .map(|d| d.class())
        .unwrap_err();
        let quoting = if offers {
            WedgeRead::ArmWedge.erased()
        } else {
            WedgeRead::Arm.erased()
        };
        assert_eq!(
            (err.rung(), err.diag().predicate),
            (WedgeRung::Arm, quoting)
        );
    }

    /// **The arm's own verdict is the gate's, not the wedge it quotes**
    /// (`LeverEscalation::collapsed_arm`): an in-band arm whose wedge
    /// reads zero escalates quoting the wedge's decided zero, a tagged
    /// rejection, yet the arm itself was not decided, so it is not
    /// collapsed; an arm decided zero (a sub-tolerance extent, a cone's
    /// apex) is, whichever margin it quotes.
    #[test]
    fn the_arm_is_collapsed_only_where_its_own_gate_decided_it() {
        // At the least ε the arm offers no tolerance and quotes no wedge:
        // only the quoted wedge's decided zero stands down.
        let offers = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "the_arm_is_collapsed_only_where_its_own_gate_decided_it",
        );
        let b = band();
        let floor = plane(Vec3::unit_z(), Vec3::unit_x());
        let arm = (b.zero() + b.escalate()) / 2.0;
        // A wedge that reads zero over the in-band arm, but not at the
        // arm's own tolerance (`wedge_reads_zero_at_the_offer`).
        let sin = (b.zero() / b.escalate() + b.zero() / arm) / 2.0;
        let leaning = plane(
            Vec3::new(0.0, sin, (1.0 - sin * sin).sqrt()),
            Vec3::unit_x(),
        );
        let undecided = classify_dihedral(
            &floor,
            &leaning,
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(arm)),
            b,
        )
        .map(|d| d.class())
        .unwrap_err();
        assert_eq!(undecided.rung(), WedgeRung::Arm);
        if offers {
            assert_eq!(
                undecided.diag().margin.rejected_sign(),
                Some(Sign::Zero),
                "the quoted wedge is a decided zero: {undecided:?}"
            );
        }
        assert_eq!(undecided.collapsed_arm(), None, "{undecided:?}");
        let wall = plane(Vec3::unit_x(), Vec3::unit_y());
        let collapsed = classify_dihedral(
            &floor,
            &wall,
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(0.5 * b.zero())),
            b,
        )
        .map(|d| d.class())
        .unwrap_err();
        assert!(
            matches!(
                collapsed.collapsed_arm(),
                Some(crate::recourse::Refused::Zero(_))
            ),
            "{collapsed:?}"
        );
    }

    /// **A gate's rejection ends by its reading on either arm**
    /// (`SizedDecision::recourse`): a reader that routes
    /// the arm gate's rejection as `RefusedArm::Undecided` ends it as the
    /// Zero arm does, at a build, at rest and at the import door. A
    /// reading that shows no size — a read or proved zero, or an untagged
    /// in-band margin on the refused side — takes the note at a build and
    /// at rest; a positive rounding whose tolerance lies below `EPS_MIN`
    /// takes the floor's sentence instead, at the import door too; a
    /// rejected zero a smaller tolerance decides passing is offered that
    /// tolerance; a rejected Negative, wholly on the refused side, takes
    /// the note as an in-band one does, at every door, on the
    /// sign-certain arm alike, since the lever reaches the refused side;
    /// and at the import door no reading within ε_in takes the note.
    #[test]
    fn a_gates_rejection_ends_by_its_reading_on_either_arm() {
        use geom_core::sym::with_session;
        use geom_core::{FileCoincidence, ParamSymbol, Sym, SymBudget};

        use crate::recourse::{ReadAt, Reading, Refused, RefusedArm};

        let b = Band::new(1e-9, 1e-8).unwrap();
        let reject = |margin| decide_positive(WedgeRead::Arm, margin, b).unwrap_err();
        let read = reject(Margin::of(0.0));
        // `0.1·3/3 − 0.1` rounds to a positive reading in the zero band,
        // 1.39e-17 m, whose `|m|/K` lies below `EPS_MIN`.
        let rounded = reject(Margin::of(0.1_f64 * 3.0 / 3.0 - 0.1));
        let small = reject(Margin::of(5e-10));
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let (proved, _) = with_session(budget, || {
            let x = Sym::param(ParamSymbol::new(0xa7), 0.1_f64);
            let three = Sym::from_f64(3.0);
            decide_positive(WedgeRead::Arm, Margin::of(x * three / three - x), b).unwrap_err()
        });
        assert_eq!(
            (
                proved.source().margin.rejected_sign(),
                proved.source().margin.marked_proven()
            ),
            (Some(Sign::Zero), true),
            "the proved zero is a gate's rejection: {proved:?}"
        );
        assert_eq!(
            proved.source().margin.diagnostic_f64_for_error_text(),
            rounded.source().margin.diagnostic_f64_for_error_text(),
            "the proof is the only difference from the rounded reading"
        );
        let in_band = Indeterminate {
            margin: MarginDiag::value(-5e-9),
            band: b,
            predicate: WedgeRead::Arm.erased(),
            terminal_sliver: false,
        };
        let negative = reject(Margin::of(-1e-3));
        assert_eq!(
            negative.source().margin.rejected_sign(),
            Some(Sign::Negative)
        );

        let lever = "Recourse: move the geometry so that edge's faces clearly run farther and none \
                     curves tightly there";
        let noted =
            format!("{lever}; faces of no extent or a cone's point leave no angle to measure");
        let untold = "This width or the gap its faces open is within the file's declared \
                        coincidence distance ε_in = 1e-8 m, so the file cannot tell it from \
                        zero. ";
        let offer = format!(
            "{lever}, or, if this width or the gap its faces open is intended, tighten the \
             tolerance below 5e-11 m"
        );
        let floor = format!(
            "{lever}; {}",
            geom_core::floor_note("width or the gap its faces open")
        );
        let file = FileCoincidence::new(1e-8);
        let rows: [(&str, &Indeterminate, [String; 3]); 6] = [
            (
                "a read zero",
                &read.erased(),
                [noted.clone(), noted.clone(), format!("{untold}{lever}")],
            ),
            (
                "a proved zero",
                &proved.erased(),
                [noted.clone(), noted.clone(), format!("{untold}{lever}")],
            ),
            (
                "a rounded zero",
                &rounded.erased(),
                [floor.clone(), floor.clone(), format!("{untold}{floor}")],
            ),
            (
                "a small size",
                &small.erased(),
                [
                    offer.clone(),
                    offer,
                    format!(
                        "{untold}{lever}, or, if this width or the gap its faces open is \
                         intended, re-export the file with its uncertainty declared below \
                         5e-10 m and tighten the tolerance below 5e-11 m"
                    ),
                ],
            ),
            (
                "an untagged in-band margin on the refused side",
                &in_band,
                [noted.clone(), noted.clone(), format!("{untold}{lever}")],
            ),
            (
                "a rejected Negative",
                &negative.erased(),
                [noted.clone(), noted.clone(), noted.clone()],
            ),
        ];
        for (what, cause, want) in rows {
            let doors = [
                ReadAt::Run(Reading::Build),
                ReadAt::Run(Reading::AtRest),
                ReadAt::File(file),
            ];
            for (at, want) in doors.into_iter().zip(want) {
                let got = DIHEDRAL_ARM.recourse(RefusedArm::Undecided(cause), at);
                assert_eq!(got, want, "{what}, undecided arm, {at:?}");
                if let Some(zero @ Refused::Zero(_)) = Refused::rejected(cause) {
                    assert_eq!(
                        DIHEDRAL_ARM.recourse(zero.arm(), at),
                        got,
                        "{what}: the Zero arm and the undecided arm agree at {at:?}"
                    );
                }
            }
        }
        // The same negative wedge decided on the sign-certain arm ends as
        // the undecided route does at every door.
        let definite = Refused::Negative {
            margin: negative.source().margin,
        };
        for at in [
            ReadAt::Run(Reading::Build),
            ReadAt::Run(Reading::AtRest),
            ReadAt::File(file),
        ] {
            assert_eq!(
                DIHEDRAL_ARM.recourse(definite.arm(), at),
                DIHEDRAL_ARM.recourse(RefusedArm::Undecided(&negative.erased()), at),
                "a definite Negative: the sign-certain arm and the undecided arm agree at {at:?}"
            );
        }
    }

    /// **The arm's escalation quotes the wedge it meters** (`at_wedge`):
    /// two planes at an angle θ over an in-band extent escalate the arm
    /// with the margin `sin θ · extent`, the value whose tolerance decides
    /// the arm and the wedge both (the coincfr4 review's MINOR-1: at one
    /// radian the arm's own offer met the wedge in band); in the zero
    /// band alike; and two coincident planes, whose wedge is exactly zero
    /// at every tolerance that decides the arm, keep the arm's own.
    #[test]
    fn an_arm_escalation_quotes_the_wedge_it_meters() {
        let b = band();
        let mid = (b.zero() + b.escalate()) / 2.0;
        let floor = plane(Vec3::unit_z(), Vec3::unit_x());
        let theta = 1.0_f64;
        let leaning = plane(Vec3::new(0.0, theta.sin(), theta.cos()), Vec3::unit_x());
        for extent in [mid, 0.5 * b.zero()] {
            let err = classify_dihedral(
                &floor,
                &leaning,
                Point3::origin(),
                crate::ReachBounds::exact(fixture_lever(extent)),
                b,
            )
            .map(|d| d.class())
            .unwrap_err();
            let geom_core::ErrorTextReading::Value(m) =
                err.diag().margin.diagnostic_f64_for_error_text()
            else {
                panic!("a point margin: {err:?}");
            };
            assert_eq!(err.rung(), WedgeRung::Arm);
            if b.offer_deciding(extent).is_none() {
                // The arm offers no tolerance (D4 ¶4), so there is none
                // to decide the wedge by: the arm keeps its own margin.
                assert_eq!(err.diag().predicate, WedgeRead::Arm.erased(), "{extent:e}");
                assert_eq!(m, extent, "{extent:e}");
                continue;
            }
            assert_eq!(err.diag().predicate, WedgeRead::ArmWedge.erased());
            assert!((m - theta.sin() * extent).abs() <= 1e-6 * m, "{m:e}");
        }
        let err = classify_dihedral(
            &floor,
            &floor,
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(mid)),
            b,
        )
        .map(|d| d.class())
        .unwrap_err();
        assert_eq!(
            (err.rung(), err.diag().predicate),
            (WedgeRung::Arm, WedgeRead::Arm.erased())
        );
        assert_eq!(
            err.diag().margin.diagnostic_f64_for_error_text(),
            geom_core::ErrorTextReading::Value(mid)
        );
    }

    /// The band `b`'s `K` puts at the tolerance `0.9 ×` what `margin`
    /// offers: the first rung below the offer, as the offer rows run it.
    fn just_below_the_offer(b: Band, margin: f64) -> Band {
        let eps = 0.9 * b.tolerance_deciding(margin);
        Band::new(eps, eps * b.k()).unwrap()
    }

    /// **A wedge that reads zero at the arm's own tolerance leaves the arm
    /// binding** (`wedge_reads_zero_at_the_offer`; the coincv5 review's
    /// NF-1, whose poses these are): over an in-band arm, a tangent
    /// cylinder and plane turned generically (`sin θ` is rounding, about
    /// `1.5e-16`), and plane pairs at 3e-3, 1e-7 and 1e-9 rad, quote the
    /// arm, and a tolerance just below its offer classifies them smooth.
    /// Quoting the wedge offered `1.05e-25 m` on the tangent pair at
    /// `ε = 1e-9`. Past `sin θ = 1/K` the wedge is quoted, and just below
    /// its offer it classifies transverse.
    #[test]
    fn a_wedge_in_the_zero_band_at_the_arms_tolerance_leaves_the_arm_binding() {
        // At the least ε no offer is quoted or followed: the arm keeps
        // its own margin past 1/K too, and the rows below an offer stand down.
        let offers = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "a_wedge_in_the_zero_band_at_the_arms_tolerance_leaves_the_arm_binding",
        );
        let b = band();
        let extent = 7.0 * eps();
        let quoted = |s1: &Surface<f64>, s2: &Surface<f64>, p: Point3<f64>| {
            let err = classify_dihedral(
                s1,
                s2,
                p,
                crate::ReachBounds::exact(fixture_lever(extent)),
                b,
            )
            .map(|d| d.class())
            .unwrap_err();
            let geom_core::ErrorTextReading::Value(m) =
                err.diag().margin.diagnostic_f64_for_error_text()
            else {
                panic!("a point margin: {err:?}");
            };
            assert_eq!(err.rung(), WedgeRung::Arm, "{err:?}");
            (err.diag().predicate, m)
        };
        // The coincv5 review's tangent pose (`seam_tangent_noise`).
        let k = Vec3::new(0.37, -0.81, 0.45).normalize();
        let a = 0.913_f64;
        let r =
            |v: Vec3<f64>| v * a.cos() + k.cross(v) * a.sin() + k * (k.dot(v) * (1.0 - a.cos()));
        let c0 = Point3::new(0.4, -1.3, 2.2);
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(
                c0 + r(Vec3::new(0.0, 1.0, 0.0)),
                r(Vec3::unit_z()),
                r(Vec3::unit_x()),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let pl = Surface::Plane {
            frame: geom::Frame::new(c0, r(Vec3::new(0.0, -1.0, 0.0)), r(Vec3::unit_x())),
        };
        let p = c0 + r(Vec3::new(0.0, 0.0, 0.3));
        assert_eq!(quoted(&cyl, &pl, p), (WedgeRead::Arm.erased(), extent));
        if offers {
            assert_eq!(
                classify_dihedral(
                    &cyl,
                    &pl,
                    p,
                    crate::ReachBounds::exact(fixture_lever(extent)),
                    just_below_the_offer(b, extent)
                )
                .map(|d| d.class())
                .unwrap(),
                DihedralClass::Smooth
            );
        }
        let floor = plane(Vec3::unit_z(), Vec3::unit_x());
        let at = |theta: f64| plane(Vec3::new(0.0, theta.sin(), theta.cos()), Vec3::unit_x());
        for theta in [3e-3, 1e-7, 1e-9] {
            let o = Point3::origin();
            assert_eq!(
                quoted(&floor, &at(theta), o),
                (WedgeRead::Arm.erased(), extent),
                "{theta:e}"
            );
            if !offers {
                continue;
            }
            let below = just_below_the_offer(b, extent);
            assert_eq!(
                classify_dihedral(
                    &floor,
                    &at(theta),
                    o,
                    crate::ReachBounds::exact(fixture_lever(extent)),
                    below
                )
                .map(|d| d.class())
                .unwrap(),
                DihedralClass::Smooth,
                "{theta:e}"
            );
        }
        // Past 1/K, the wedge binds: just below the arm's offer it would
        // still be in band.
        let theta = 0.15_f64;
        let (predicate, m) = quoted(&floor, &at(theta), Point3::origin());
        if !offers {
            // No offer to decide the wedge by: the arm keeps its own margin.
            assert_eq!((predicate, m), (WedgeRead::Arm.erased(), extent));
            return;
        }
        assert_eq!(predicate, WedgeRead::ArmWedge.erased());
        assert!((m - theta.sin() * extent).abs() <= 1e-6 * m, "{m:e}");
        let o = Point3::origin();
        assert!(
            classify_dihedral(
                &floor,
                &at(theta),
                o,
                crate::ReachBounds::exact(fixture_lever(extent)),
                just_below_the_offer(b, extent)
            )
            .map(|d| d.class())
            .is_err()
        );
        assert_eq!(
            classify_dihedral(
                &floor,
                &at(theta),
                o,
                crate::ReachBounds::exact(fixture_lever(extent)),
                just_below_the_offer(b, m)
            )
            .map(|d| d.class())
            .unwrap(),
            DihedralClass::Transverse
        );
    }

    /// The one verdict-to-description mapping every smooth-join caller
    /// stores by: each verdict lands on its own answer, and the
    /// intrinsic one names the pair the rule was asked about.
    #[test]
    fn must_carry_description_maps_each_verdict() {
        let mut keys = slotmap::SlotMap::<crate::SurfaceKey, ()>::with_key();
        let (a, b) = (keys.insert(()), keys.insert(()));
        let pair = crate::SurfacePair::new(a, b);
        let witness = Point3::new(1.0, 2.0, 3.0);
        match MustCarryVerdict::JetDeterminate.description(pair, witness) {
            Ok(MustCarryDescription::Intrinsic(
                crate::EdgeDescriptionSpec::TangentIntersection {
                    pair: got,
                    witness: w,
                },
            )) => assert!(got == pair && w.equals_exactly(witness), "{got:?} {w:?}"),
            other => panic!("jet-determinate must be the intrinsic tangency: {other:?}"),
        }
        assert!(matches!(
            MustCarryVerdict::UnderDetermined.description::<f64>(pair, witness),
            Ok(MustCarryDescription::Conventional)
        ));
        let source = MustCarryEscalation::at(
            MustCarryRung::Bend,
            Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: band(),
                predicate: WedgeRead::SecondOrder.erased(),
                terminal_sliver: false,
            },
        );
        assert!(matches!(
            MustCarryVerdict::InBand(source).description::<f64>(pair, witness),
            Err(MustCarryRefusal::InBand(s)) if s == source
        ));
        assert!(matches!(
            MustCarryVerdict::Transverse.description::<f64>(pair, witness),
            Err(MustCarryRefusal::Refuted)
        ));
        let stations = MixedStations::Class {
            transverse: 3,
            smooth: 4,
        };
        assert!(matches!(
            MustCarryVerdict::Mixed(stations).description::<f64>(pair, witness),
            Err(MustCarryRefusal::Mixed(s)) if s == stations
        ));
    }

    /// **The class bracket over a station row**, as an enumeration: a
    /// row of one class reads none, and a row that changes names the
    /// first neighbouring pair that disagrees, as schedule samples, each
    /// in its role whichever way the row turns.
    #[test]
    fn mixed_stations_name_the_first_disagreeing_neighbours() {
        let (t, s) = (true, false);
        let mixed = |transverse, smooth| Some(MixedStations::Class { transverse, smooth });
        let rows: [(&[bool], Option<MixedStations>); 6] = [
            (&[s, s, s, s], None),
            (&[t, t, t, t], None),
            (&[t, s, s, s], mixed(1, 2)),
            (&[s, s, s, t], mixed(4, 3)),
            (&[s, t, s, t], mixed(2, 1)),
            (&[t, t, s, t], mixed(2, 3)),
        ];
        for (row, want) in rows {
            let reads: Vec<_> = (1_u32..).zip(row.iter().copied()).collect();
            assert_eq!(MixedStations::class(&reads), want, "{row:?}");
        }
        let text = MixedStations::Class {
            transverse: 2,
            smooth: 3,
        }
        .to_string();
        assert!(
            text.contains("sample 2")
                && text.contains("sample 3")
                && text.ends_with("too near to classify"),
            "a mixed reading names both stations, and leaves the recourse to its decision: {text}"
        );
    }

    /// **The shared chain answers each verdict with the caller's own
    /// pieces, and the same answer in either surface order**: an
    /// under-determined join is conventional, naming no chart; a
    /// jet-determinate one is the
    /// tangency over the pair in key order; and each refusal comes from
    /// the constructor for its own reading — an in-band dihedral from
    /// the first-order one, with the rung that raised it, an in-band
    /// sagitta from the second-order one as the bend, a corner from the
    /// refuted one. Every answer, diagnostics included, is the same
    /// whichever surface the caller lists first, which only the sort
    /// makes so: each order reads the transverse curvature along its
    /// first surface's normal, and on the sphere in its sleeve the two
    /// readings differ in their last bit.
    #[test]
    fn must_carry_description_answers_with_the_callers_constructors() {
        #[derive(Debug, PartialEq)]
        enum Refused {
            Escalated(MustCarryRung, Indeterminate),
            Refuted(Option<MixedStations>),
        }
        let mut keys = slotmap::SlotMap::<crate::SurfaceKey, ()>::with_key();
        let (a, b) = (keys.insert(()), keys.insert(()));
        let ask = |sa: &Surface<f64>, sb: &Surface<f64>, carrier, interval: (f64, f64)| {
            let (t0, t1) = interval;
            let answers = [[(a, sa), (b, sb)], [(b, sb), (a, sa)]].map(|surfaces| {
                let answer = must_carry_description(
                    SmoothJoin {
                        surfaces,
                        carrier,
                        interval,
                        // Faces that reach no farther than the edge.
                        reach: crate::ReachBounds::exact(fixture_lever(
                            carrier.eval(t0).distance(carrier.eval(t1)),
                        )),
                        witness: carrier.mid_point(t0, t1),
                    },
                    band(),
                    |e: MustCarryEscalation| Refused::Escalated(e.rung(), e.diag()),
                    Refused::Refuted,
                );
                format!("{answer:?}")
            });
            assert_eq!(
                answers[0], answers[1],
                "the two surface orders answer alike"
            );
            let [answer, _] = answers;
            answer
        };
        let along = |dir| geom::Curve3::line(Point3::origin(), dir);
        let floor = plane(Vec3::unit_z(), Vec3::unit_x());
        let (x_axis, y_axis) = (
            along(geom_core::UnitVec3::exact_x()),
            along(geom_core::UnitVec3::exact_y()),
        );

        let coplanar = plane(Vec3::unit_z(), Vec3::unit_y());
        assert_eq!(
            ask(&floor, &coplanar, &x_axis, (0.0, 1.0)),
            format!(
                "{:?}",
                Ok::<_, Refused>(MustCarryDescription::<f64>::Conventional)
            ),
            "coplanar planes are conventional"
        );

        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 2.0), Vec3::unit_y(), Vec3::unit_x()),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        let pair = crate::SurfacePair::new(a, b);
        assert!(
            ask(&floor, &cylinder, &y_axis, (0.0, 10.0)).starts_with(&format!(
                "Ok(Intrinsic(TangentIntersection {{ pair: {pair:?}"
            )),
            "a plane on a cylinder's generator is the intrinsic tangency over the pair"
        );

        let theta = 3.0 * eps();
        let near = plane(Vec3::new(theta.sin(), 0.0, theta.cos()), Vec3::unit_y());
        assert!(
            ask(&floor, &near, &y_axis, (0.0, 1.0)).starts_with("Err(Escalated(Wedge, "),
            "an in-band dihedral escalates at its rung"
        );

        let (sin, cos) = std::f64::consts::FRAC_PI_4.sin_cos();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(std::f64::consts::FRAC_PI_4),
        ));
        let ruling = Vec3::new(sin, 0.0, cos);
        let tangent = plane(Vec3::new(cos, 0.0, -sin), ruling);
        let len = (2.0 * (band().zero() * band().escalate()).sqrt() / 0.01).sqrt();
        let generator = along(geom::stated_direction(ruling));
        let bend = ask(&cone, &tangent, &generator, (100.0, 100.0 + len));
        assert!(
            bend.starts_with("Err(Escalated(Bend, ") && bend.contains(WedgeRead::SecondOrder.key()),
            "an in-band sagitta escalates as the bend: {bend}"
        );

        // A sphere in a cylinder of its own radius, touching along the
        // equator, on a tilted axis: the two orders read `κ_rel` apart in
        // its last bit at some stations, and this interval's deciding
        // station is one of them.
        let axis = Vec3::new(0.3, 0.7, 0.2).normalize();
        let u_ref = Vec3::new(1.0, -0.2, -0.3);
        let u_ref = (u_ref - axis * u_ref.dot(axis)).normalize();
        let (center, radius) = (Point3::new(0.37, -1.21, 2.9), 1.7);
        let sleeve = Surface::Cylinder {
            frame: geom::Frame::new(center, axis, u_ref),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let ball = Surface::Sphere {
            frame: geom::Frame::new(center, axis, u_ref),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let equator = geom::Curve3::Circle(geom::Circle::new(
            geom::Frame::new(center, axis, u_ref),
            geom_core::Size::fixture(radius),
        ));
        let turn = (2.0 * (band().zero() * band().escalate()).sqrt() * radius).sqrt() / radius;
        let bend = ask(&sleeve, &ball, &equator, (0.15, 0.15 + turn));
        assert!(
            bend.starts_with("Err(Escalated(Bend, "),
            "the equator's sagitta is in band: {bend}"
        );

        let wall = plane(Vec3::unit_x(), Vec3::unit_y());
        assert_eq!(
            ask(&floor, &wall, &y_axis, (0.0, 1.0)),
            format!(
                "{:?}",
                Err::<MustCarryDescription<f64>, _>(Refused::Refuted(None))
            ),
            "a corner is the refuted constructor's"
        );
    }

    /// **The lane gates the demand, never the in-band refusal.** The
    /// plane tangent to a 45° cone (apex at the origin, axis `z`) along
    /// the ruling `(sin 45°, 0, cos 45°)`, over `[100, 100 + L]`: a
    /// `Line` carrier on a cone, which
    /// [`crate::tangent_certificate_lane`] refuses. `κ_rel` is the
    /// cone's transverse curvature `1/t ≈ 0.01` and the folded arm is
    /// the extent `L`, so `L` sets the sagitta `κ_rel·L²/2`: at the
    /// band's geometric mean every station is in band, and the rule
    /// answers `InBand` lane or not; at ten times the escalation edge every
    /// station reads `Positive` and the lane leaves nothing to demand, and
    /// at a hundredth of the zero edge the first station reads `Zero`.
    #[test]
    fn an_out_of_lane_in_band_sagitta_escalates_and_a_definite_one_is_under_determined() {
        let b = band();
        let (s, c) = std::f64::consts::FRAC_PI_4.sin_cos();
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(std::f64::consts::FRAC_PI_4),
        ));
        let ruling = Vec3::new(s, 0.0, c);
        let tangent = plane(Vec3::new(c, 0.0, -s), ruling);
        let carrier = geom::Curve3::line(Point3::origin(), geom_core::UnitVec3::along(ruling));
        assert!(
            !crate::tangent_certificate_lane(&carrier, &cone, &tangent),
            "the witness is out of lane"
        );
        let length_at = |sagitta: f64| (2.0 * sagitta / 0.01).sqrt();
        let verdicts = |len: f64| {
            [(&cone, &tangent), (&tangent, &cone)].map(|(a, z)| {
                must_carry_over_edge(
                    a,
                    z,
                    &carrier,
                    100.0,
                    100.0 + len,
                    crate::ReachBounds::exact(fixture_lever(len)),
                    b,
                )
            })
        };
        let mean = (b.zero() * b.escalate()).sqrt();
        for (order, verdict) in verdicts(length_at(mean)).into_iter().enumerate() {
            assert!(
                matches!(
                    verdict,
                    MustCarryVerdict::InBand(e)
                        if e.rung() == MustCarryRung::Bend
                            && e.diag().predicate == WedgeRead::SecondOrder.erased()
                ),
                "order {order}: an in-band sagitta out of lane escalates, got {verdict:?}"
            );
        }
        for (label, sagitta) in [
            ("positive", 10.0 * b.escalate()),
            ("zero", b.zero() / 100.0),
        ] {
            for (order, verdict) in verdicts(length_at(sagitta)).into_iter().enumerate() {
                assert_eq!(
                    verdict,
                    MustCarryVerdict::UnderDetermined,
                    "order {order}: a definitely {label} sagitta out of lane demands nothing"
                );
            }
        }
    }

    /// A scripted [`StationHook`]: logs the index of every station it
    /// is shown, before and after the decision, and breaks where told.
    #[derive(Default)]
    struct Script {
        break_before: Option<usize>,
        break_after: Option<usize>,
        next: usize,
        before: Vec<usize>,
        after: Vec<usize>,
    }

    impl<T: Real> StationHook<T> for Script {
        type Break = usize;
        type Item = ();

        fn before_decision(&mut self, _: &JetStation<T>, (): &()) -> ControlFlow<usize> {
            let i = self.next;
            self.next += 1;
            self.before.push(i);
            match self.break_before {
                Some(k) if k == i => ControlFlow::Break(i),
                _ => ControlFlow::Continue(()),
            }
        }

        fn after_positive(&mut self, _: &JetStation<T>, (): &()) -> ControlFlow<usize> {
            let i = self.next - 1;
            self.after.push(i);
            match self.break_after {
                Some(k) if k == i => ControlFlow::Break(i),
                _ => ControlFlow::Continue(()),
            }
        }
    }

    /// Two cylinders of radii 1 and `r2` kissing along the y axis, and
    /// the unit stretch of that axis: `r2 = 2` reads `Positive` at every
    /// station (sagitta 1/4 over the unit arm), `r2 = 1` osculates.
    fn walk<T: Decide>(r2: f64, script: &mut Script) -> SecondOrderWalk<usize> {
        let f = T::from_f64;
        let cylinder = |radius: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(f(0.0), f(0.0), f(radius)),
                Vec3::new(f(0.0), f(1.0), f(0.0)),
                Vec3::new(f(1.0), f(0.0), f(0.0)),
            ),
            radius: geom::Radius::fixture(f(radius), geom_core::Tol::witness()),
        };
        let axis = geom::Curve3::line(
            Point3::new(f(0.0), f(0.0), f(0.0)),
            geom_core::UnitVec3::exact_y(),
        );
        let (s1, s2) = (cylinder(1.0), cylinder(r2));
        let faces = [FaceJet::Implicit(&s1), FaceJet::Implicit(&s2)];
        second_order_walk(
            interior_stations(&axis, f(0.0), f(1.0)).map(|(_, station)| (station, faces, ())),
            &WalkSpan::along(&s1, &s2, &axis, f(0.0), f(1.0)),
            crate::ReachBounds::exact(fixture_lever(f(1.0))),
            band(),
            script,
        )
    }

    /// **The walk's stop paths.** A break before a station's decision
    /// answers `Stopped` and nothing after it is read; a break after a
    /// `Positive` decision likewise; `after_positive` is never shown a
    /// station that did not read `Positive`.
    #[test]
    fn the_walk_stops_where_its_hook_breaks_and_reads_on_only_past_positive() {
        let interior = usize::try_from(crate::CERT_SAMPLES - 2).expect("a small count");
        let all: Vec<usize> = (0..interior).collect();

        let mut s = Script::default();
        assert!(matches!(
            walk::<f64>(2.0, &mut s),
            SecondOrderWalk::Determinate
        ));
        assert_eq!((&s.before, &s.after), (&all, &all), "an unbroken walk");

        let mut s = Script {
            break_before: Some(3),
            ..Script::default()
        };
        assert_eq!(walk::<f64>(2.0, &mut s), SecondOrderWalk::Stopped(3));
        assert_eq!(
            (s.before, s.after),
            (vec![0, 1, 2, 3], vec![0, 1, 2]),
            "a break before station 3's decision: station 3 is not decided, and none after it is read"
        );

        let mut s = Script {
            break_after: Some(2),
            ..Script::default()
        };
        assert_eq!(walk::<f64>(2.0, &mut s), SecondOrderWalk::Stopped(2));
        assert_eq!(
            (s.before, s.after),
            (vec![0, 1, 2], vec![0, 1, 2]),
            "a break after station 2's decision: none after it is read"
        );

        let mut s = Script::default();
        assert_eq!(walk::<f64>(1.0, &mut s), SecondOrderWalk::UnderDetermined);
        assert_eq!(
            (s.before, s.after),
            (vec![0], vec![]),
            "a zero-side station decides the walk, and is never shown to after_positive"
        );
    }

    /// **The walk's stop paths, metered**: a break before station k's
    /// decision spends k `WedgeRead::SecondOrder` samples, not k + 1; a
    /// break after it spends k + 1.
    #[cfg(feature = "probe")]
    #[test]
    fn a_stopped_walk_meters_only_the_stations_it_decided() {
        use geom_core::k_stats::{self, Probe};
        let metered = |script: &mut Script| {
            k_stats::start_recording();
            let answer = walk::<Probe>(2.0, script);
            let n = k_stats::take_samples()
                .iter()
                .filter(|s| s.predicate == WedgeRead::SecondOrder.erased())
                .count();
            (answer, n)
        };
        let interior = usize::try_from(crate::CERT_SAMPLES - 2).expect("a small count");
        let (answer, n) = metered(&mut Script::default());
        assert!(
            matches!(answer, SecondOrderWalk::Determinate) && n == interior,
            "an unbroken walk decides every station"
        );
        assert_eq!(
            metered(&mut Script {
                break_before: Some(3),
                ..Script::default()
            }),
            (SecondOrderWalk::Stopped(3), 3),
            "a break before station 3 decides stations 0..3 only"
        );
        assert_eq!(
            metered(&mut Script {
                break_after: Some(2),
                ..Script::default()
            }),
            (SecondOrderWalk::Stopped(2), 3),
            "a break after station 2 decides stations 0..=2 only"
        );
    }

    fn plane(normal: Vec3<f64>, u_ref: Vec3<f64>) -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), normal, u_ref),
        }
    }

    /// **An in-band arm's wedge is read in the band the arm's refusal
    /// offers.** An arm of `1.5` bands offers `0.15` of one: a wedge at
    /// half the arm is within the run's zero and past the offer's, so
    /// the offered tolerance would leave it in band, and the refusal
    /// quotes it. The offer is the told one: a wedge between the told
    /// tolerance and the raw `arm/K` is quoted too, and one below the
    /// told tolerance leaves the arm binding. On both lanes.
    #[test]
    fn the_arms_wedge_is_read_in_the_band_the_arms_refusal_offers() {
        fn row<T: Decide>(lane: &str) {
            let b = Band::new(1e-9, 1e-8).unwrap();
            let lean = |sin: f64| Surface::<T>::Plane {
                frame: geom::Frame::new(
                    Point3::origin(),
                    Vec3::new(0.0, sin, (1.0 - sin * sin).sqrt()).map(T::from_f64),
                    Vec3::unit_x().map(T::from_f64),
                ),
            };
            let quoted = |arm: f64, sin: f64| {
                classify_dihedral(
                    &lean(0.0),
                    &lean(sin),
                    Point3::origin(),
                    crate::ReachBounds::exact(fixture_lever(T::from_f64(arm))),
                    b,
                )
                .map(|d| d.class())
                .unwrap_err()
                .diag()
                .predicate
            };
            assert_eq!(quoted(1.5e-9, 0.5), WedgeRead::ArmWedge.erased(), "{lane}");
            let arm = 7.123_456_789e-9;
            let (told, raw) = (b.offer_deciding(arm).unwrap(), b.tolerance_deciding(arm));
            assert!(
                told < raw,
                "the fixture's offer is told below {raw:e}: {told:e}"
            );
            assert_eq!(
                quoted(arm, 0.5 * (told + raw) / arm),
                WedgeRead::ArmWedge.erased(),
                "{lane}: between the told offer and the raw one"
            );
            assert_eq!(
                quoted(arm, 0.999 * told / arm),
                WedgeRead::Arm.erased(),
                "{lane}: below the told offer"
            );
        }
        row::<f64>("f64");
        row::<geom_core::Interval>("Interval");
    }

    /// **A pairing's refusal reads the wedge in the band it offers.**
    /// Over an arm of `4` bands, normals `0.2 rad` apart read a cosine
    /// of `3.92` bands, in band, offering `0.392`: the wedge, `0.795`
    /// bands, is within the run's zero and past the offer's, and is
    /// quoted. At `0.05 rad` the wedge is `0.2` bands, zero at the
    /// offer, and the pairing keeps its own margin. The offer is the
    /// told one, as at the arm. On both lanes.
    #[test]
    fn a_pairings_wedge_is_read_in_the_band_the_pairings_refusal_offers() {
        fn row<T: Decide>(lane: &str) {
            let b = Band::new(1e-9, 1e-8).unwrap();
            let refused = |theta: f64, arm: f64| {
                smooth_pairing(
                    OutwardNormal::from_chart(
                        Vec3::unit_z().map(T::from_f64),
                        crate::FaceSense::ALONG,
                    ),
                    OutwardNormal::from_chart(
                        Vec3::new(0.0, theta.sin(), theta.cos()).map(T::from_f64),
                        crate::FaceSense::ALONG,
                    ),
                    fixture_lever(T::from_f64(arm)),
                    b,
                )
                .unwrap_err()
                .predicate
            };
            assert_eq!(
                refused(0.2, 4e-9),
                WedgeRead::PairingWedge.erased(),
                "{lane}"
            );
            assert_eq!(
                refused(0.05, 4e-9),
                WedgeRead::MaterialSide.erased(),
                "{lane}"
            );
            let arm = 7.123_456_789e-9;
            let k = b.k();
            let cosine = (1.0 / k).atan().cos() * arm;
            let share = b.offer_deciding(cosine).unwrap() / b.tolerance_deciding(cosine);
            assert!(
                share < 1.0,
                "the fixture's offer is told below the raw one: {share}"
            );
            let theta = (0.5 * (1.0 + share) / k).atan();
            let (wedge, cosine) = (theta.sin() * arm, theta.cos() * arm);
            assert!(
                b.offer_deciding(cosine).unwrap() < wedge && wedge < b.tolerance_deciding(cosine),
                "the wedge lies between the told offer and the raw one"
            );
            assert_eq!(
                refused(theta, arm),
                WedgeRead::PairingWedge.erased(),
                "{lane}"
            );
        }
        row::<f64>("f64");
        row::<geom_core::Interval>("Interval");
    }

    /// **Two faces' outward normals read one way, opposite ways or
    /// square, the square verdict only past a lever decided positive, and
    /// the pairing only off a side.** Two planes through the origin, their
    /// normals at 0°, 180° and 90°, over a lever of 2, the faces' senses
    /// each way: `Same` where the outward normals point one way (the
    /// gradients one way and the senses equal, or opposite and the senses
    /// differing), `Reversed` otherwise, `Perpendicular` at 90° whatever
    /// the senses; the pairing `Aligned`, `Opposed`, and refused at square
    /// under the reading's own name. The square pair over a lever at the
    /// band's geometric middle refuses on the lever's gate, and over a
    /// lever under the band's zero too: a collapsed lever reads every
    /// cosine zero. Red if a collapsed lever reads a pair perpendicular, a
    /// sense bit turns the wrong way, or a square pair names a side.
    #[test]
    fn outward_normals_align_reverse_or_stand_square_past_a_positive_lever() {
        use GradientAlignment::{Perpendicular, Reversed, Same};
        use MaterialPairing::{Aligned, Opposed};
        let b = band();
        let up = plane(Vec3::unit_z(), Vec3::unit_x());
        let down = plane(-Vec3::unit_z(), Vec3::unit_x());
        let wall = plane(Vec3::unit_x(), Vec3::unit_y());
        let at = |s2: &Surface<f64>, senses: [crate::FaceSense; 2], lever: f64| {
            gradient_alignment(
                geom_core::test_support::StandIn::Reading,
                &up,
                s2,
                Point3::origin(),
                senses,
                fixture_lever(lever),
                b,
            )
        };
        for (what, s2, senses, alignment, pairing) in [
            (
                "one way",
                &up,
                [crate::FaceSense::ALONG, crate::FaceSense::ALONG],
                Same,
                Some(Aligned),
            ),
            (
                "one way, both reversed",
                &up,
                [crate::FaceSense::AGAINST, crate::FaceSense::AGAINST],
                Same,
                Some(Aligned),
            ),
            (
                "one way, one reversed",
                &up,
                [crate::FaceSense::ALONG, crate::FaceSense::AGAINST],
                Reversed,
                Some(Opposed),
            ),
            (
                "opposite",
                &down,
                [crate::FaceSense::ALONG, crate::FaceSense::ALONG],
                Reversed,
                Some(Opposed),
            ),
            (
                "opposite, one reversed",
                &down,
                [crate::FaceSense::AGAINST, crate::FaceSense::ALONG],
                Same,
                Some(Aligned),
            ),
            (
                "square",
                &wall,
                [crate::FaceSense::ALONG, crate::FaceSense::ALONG],
                Perpendicular,
                None,
            ),
            (
                "square, one reversed",
                &wall,
                [crate::FaceSense::ALONG, crate::FaceSense::AGAINST],
                Perpendicular,
                None,
            ),
        ] {
            let reading = at(s2, senses, 2.0).expect("a lever of 2 decides");
            assert_eq!(reading.alignment(), alignment, "{what}");
            match (reading.pairing(), pairing) {
                (Ok(got), Some(want)) => assert_eq!(got, want, "{what}"),
                (Err(refused), None) => assert_eq!(
                    refused.decision(),
                    geom_core::test_support::StandIn::Reading,
                    "{what}"
                ),
                (got, want) => panic!("{what}: {got:?}, not {want:?}"),
            }
        }
        for lever in [(b.zero() * b.escalate()).sqrt(), b.zero() * 0.5] {
            let refused = at(
                &wall,
                [crate::FaceSense::ALONG, crate::FaceSense::ALONG],
                lever,
            )
            .expect_err("a lever not decided positive");
            assert!(
                matches!(refused, AlignmentUnread::Lever(_)),
                "the lever {lever:e} refuses on its gate"
            );
        }
    }

    /// The fold propagates poison from either arm and from the extent:
    /// a NURBS operand folds to poison, never to the plane's arm or the
    /// extent that would otherwise win.
    #[test]
    fn the_folded_arm_is_poison_when_any_operand_is() {
        let p = plane(Vec3::unit_z(), Vec3::unit_x());
        let n = geom::test_support::unit_patch();
        let o = Point3::origin();
        assert!(
            folded_lever_arm(&p, &n, o, crate::ReachBounds::exact(fixture_lever(1.0)))
                .below()
                .length()
                .is_nan()
        );
        assert!(
            folded_lever_arm(&n, &p, o, crate::ReachBounds::exact(fixture_lever(1.0)))
                .below()
                .length()
                .is_nan()
        );
        assert!(
            folded_lever_arm(
                &p,
                &p,
                o,
                crate::ReachBounds::exact(fixture_lever(f64::NAN))
            )
            .below()
            .length()
            .is_nan()
        );
        assert_eq!(
            folded_lever_arm(&p, &p, o, crate::ReachBounds::exact(fixture_lever(1.0)))
                .below()
                .length(),
            1.0
        );
    }

    #[test]
    fn perpendicular_planes_are_transverse() {
        let s1 = plane(Vec3::unit_z(), Vec3::unit_x());
        let s2 = plane(Vec3::unit_x(), Vec3::unit_y());
        let c = classify_dihedral(
            &s1,
            &s2,
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        )
        .map(|d| d.class())
        .unwrap();
        assert_eq!(c, DihedralClass::Transverse);
    }

    #[test]
    fn identical_and_antiparallel_planes_are_smooth() {
        let s1 = plane(Vec3::unit_z(), Vec3::unit_x());
        let s2 = plane(Vec3::unit_z(), Vec3::unit_y());
        let c = classify_dihedral(
            &s1,
            &s2,
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        )
        .map(|d| d.class())
        .unwrap();
        assert_eq!(c, DihedralClass::Smooth);
        // Tangent PLANES are compared: the sign of the normal is a
        // chart artifact, and the antiparallel pair is smooth too.
        let s3 = plane(-Vec3::unit_z(), Vec3::unit_x());
        let c = classify_dihedral(
            &s1,
            &s3,
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        )
        .map(|d| d.class())
        .unwrap();
        assert_eq!(c, DihedralClass::Smooth);
    }

    /// The ε-parameterized sliver: an angle chosen from the RUN's ε so
    /// the displacement margin lands strictly inside (ε, K·ε) at arm 1,
    /// at every CI ε row.
    #[test]
    fn near_tangent_planes_escalate() {
        let theta = 3.0 * eps(); // sin θ ≈ θ; margin ≈ 3ε ∈ (ε, 10ε)
        let n = Vec3::new(theta.sin(), 0.0, theta.cos());
        let s1 = plane(Vec3::unit_z(), Vec3::unit_x());
        let s2 = plane(n, Vec3::unit_y());
        let err = classify_dihedral(
            &s1,
            &s2,
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        )
        .map(|d| d.class())
        .unwrap_err();
        assert_eq!(
            (err.rung(), err.diag().predicate),
            (WedgeRung::Wedge, WedgeRead::Wedge.erased())
        );
    }

    /// Cylinder tangent to a plane: exactly tangent classifies smooth at
    /// the contact line; tilting the plane by a definite angle flips it
    /// to transverse — the curvature arm (the radius) is what scales the
    /// band.
    #[test]
    fn plane_cylinder_tangency_and_corner() {
        let r = 2.0;
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, r), Vec3::unit_y(), Vec3::unit_x()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        // The plane z = 0 touches the cylinder along the x…no: along
        // the line through the origin parallel to y (lowest generator).
        let s1 = plane(Vec3::unit_z(), Vec3::unit_x());
        let p = Point3::origin();
        let c = classify_dihedral(
            &s1,
            &cyl,
            p,
            crate::ReachBounds::exact(fixture_lever(10.0)),
            band(),
        )
        .map(|d| d.class())
        .unwrap();
        assert_eq!(c, DihedralClass::Smooth);
        // A definitely-tilted plane through the same line: transverse.
        let tilt = std::f64::consts::FRAC_PI_4;
        let s2 = plane(Vec3::new(tilt.sin(), 0.0, tilt.cos()), Vec3::unit_y());
        let c = classify_dihedral(
            &s2,
            &cyl,
            p,
            crate::ReachBounds::exact(fixture_lever(10.0)),
            band(),
        )
        .map(|d| d.class())
        .unwrap();
        assert_eq!(c, DihedralClass::Transverse);
    }

    /// At the cone apex the radius of curvature, and with it the folded
    /// lever arm, is zero: the arm gate escalates with that decided zero
    /// before the poisoned gradient is read — never a guess, never a
    /// chart normal.
    #[test]
    fn cone_apex_escalates_at_the_arm_gate() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(std::f64::consts::FRAC_PI_6),
        ));
        let s1 = plane(Vec3::unit_z(), Vec3::unit_x());
        let err = classify_dihedral(
            &cone,
            &s1,
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        )
        .map(|d| d.class())
        .unwrap_err();
        assert_eq!(
            (
                err.rung(),
                err.diag().predicate,
                err.diag().margin.diagnostic_f64_for_error_text(),
                err.diag().margin.rejected_sign()
            ),
            (
                WedgeRung::Arm,
                WedgeRead::Arm.erased(),
                geom_core::ErrorTextReading::Value(0.0),
                Some(Sign::Zero)
            )
        );
    }

    /// **A cone's apex at the import door ends in the door's sentence and
    /// the lever, without the arm's zero note** — the accepted cost of
    /// one message below ε_in: the door cannot tell an apex the file
    /// states exactly from a rounded zero, so the note that names the
    /// apex rides only away from the door. The apex arm reads exactly
    /// 0.0 on the `f64` lane; both routes a reader takes end alike. Red
    /// if the note returns at the door or leaves the at-rest ending.
    #[test]
    fn a_cone_apex_at_the_import_door_keeps_its_lever_and_loses_its_note() {
        use geom_core::FileCoincidence;

        use crate::recourse::{Reading, RefusedArm};

        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(std::f64::consts::FRAC_PI_6),
        ));
        let s1 = plane(Vec3::unit_z(), Vec3::unit_x());
        let err = classify_dihedral(
            &cone,
            &s1,
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        )
        .map(|d| d.class())
        .unwrap_err();
        let diag = err.diag();
        let geom_core::ErrorTextReading::Value(m) = diag.margin.diagnostic_f64_for_error_text()
        else {
            panic!("the apex arm is a point reading: {err:?}");
        };
        assert_eq!(
            m.to_bits(),
            0.0_f64.to_bits(),
            "the apex arm reads exactly +0.0"
        );
        let collapsed = err.collapsed_arm().expect("the apex's arm is decided zero");
        let note = "a cone's point leave no angle to measure";
        let lever = "Recourse: move the geometry so that edge's faces clearly run farther and none \
                     curves tightly there";
        let file = FileCoincidence::new(1e-6);
        for arm in [RefusedArm::Undecided(&diag), collapsed.arm()] {
            let at_rest = DIHEDRAL_ARM.recourse(arm, Reading::AtRest);
            assert!(
                at_rest.starts_with(lever) && at_rest.ends_with(note),
                "{arm:?} at rest: {at_rest}"
            );
            assert_eq!(
                DIHEDRAL_ARM.recourse(arm, file),
                format!(
                    "This width or the gap its faces open is within the file's declared \
                     coincidence distance ε_in = 1e-6 m, so the file cannot tell it from \
                     zero. {lever}"
                ),
                "{arm:?} at the import door"
            );
        }
    }

    /// The material pairing of two faces read tangent at `p` over
    /// `reach`, through the tangency token, the one door that asks it.
    fn pairing(
        s1: &Surface<f64>,
        sense1: bool,
        s2: &Surface<f64>,
        sense2: bool,
        p: Point3<f64>,
    ) -> Result<MaterialPairing, WedgeEscalation> {
        match classify_dihedral(
            s1,
            s2,
            p,
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        )
        .unwrap()
        {
            Dihedral::Tangent(t) => t.pairing(
                [
                    crate::FaceSense::of_same_sense(sense1),
                    crate::FaceSense::of_same_sense(sense2),
                ],
                band(),
            ),
            Dihedral::Corner(_) => panic!("the faces read a corner at {p:?}"),
        }
    }

    /// Two coplanar faces on one tangent plane: material sides agree
    /// (both senses set on the same normal) ⇒ the legal π seam; flip
    /// one face's sense and the same geometry is the 0/2π pair. The
    /// FIRST-order data is identical in both rows — that is the whole
    /// content of "the dihedral classification is unsigned".
    #[test]
    fn coplanar_faces_pair_by_their_senses_not_their_geometry() {
        let s1 = plane(Vec3::unit_z(), Vec3::unit_x());
        let s2 = plane(Vec3::unit_z(), Vec3::unit_y());
        let p = Point3::origin();
        assert_eq!(
            classify_dihedral(
                &s1,
                &s2,
                p,
                crate::ReachBounds::exact(fixture_lever(1.0)),
                band()
            )
            .map(|d| d.class())
            .unwrap(),
            DihedralClass::Smooth
        );
        assert_eq!(
            pairing(&s1, true, &s2, true, p).unwrap(),
            MaterialPairing::Aligned
        );
        assert_eq!(
            pairing(&s1, true, &s2, false, p).unwrap(),
            MaterialPairing::Opposed
        );
        // Antiparallel STORED normals with agreeing senses are the
        // same aligned pairing read through the other encoding: a
        // plane carries its reversal in the datum, a curved chart in
        // the sense bit, and the pairing sees only the product.
        let s3 = plane(-Vec3::unit_z(), Vec3::unit_x());
        assert_eq!(
            pairing(&s1, true, &s3, false, p).unwrap(),
            MaterialPairing::Aligned
        );
    }

    /// The cusp/slit discriminant on the ruling's own figure: two
    /// kissing cylinders (radii 1 and 2, internally tangent at the
    /// origin along the y axis). The material crescent between them is
    /// the cusp; negating the plus face's material side — what
    /// `revert` does to every face at once — is the slit.
    #[test]
    fn kissing_cylinders_discriminate_cusp_from_slit() {
        let inner = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_y(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let outer = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 2.0), Vec3::unit_y(), Vec3::unit_x()),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        let p = Point3::origin();
        assert_eq!(
            classify_dihedral(
                &inner,
                &outer,
                p,
                crate::ReachBounds::exact(fixture_lever(1.0)),
                band()
            )
            .map(|d| d.class())
            .unwrap(),
            DihedralClass::Smooth
        );
        // Material between them: the inner cylinder bounds it from
        // inside (outward normal points INTO the inner cylinder, so
        // its sense bit is clear against the outward-pointing implicit
        // gradient), the outer from outside (sense bit set).
        assert_eq!(
            pairing(&inner, false, &outer, true, p).unwrap(),
            MaterialPairing::Opposed
        );
        let jet = crate::tangent_jet(&inner, &outer, p, Vec3::unit_y());
        // Plus = the inner cylinder, whose outward normal (sense bit
        // clear) points down: the crescent is the material ⇒ cusp.
        assert!(
            material_kappa_rel(jet.kappa_rel, crate::FaceSense::AGAINST) > 0.0,
            "kappa_rel {} in the material frame",
            material_kappa_rel(jet.kappa_rel, crate::FaceSense::AGAINST)
        );
        // Revert: every outward normal negates, the crescent becomes
        // the void, and the same edge is the slit.
        assert!(material_kappa_rel(jet.kappa_rel, crate::FaceSense::ALONG) < 0.0);
    }

    /// Osculation: one surface against a coincident copy of itself.
    /// The pairing is opposed (a zero-thickness sheet), and the
    /// discriminant collapses exactly — no side to pick, which is the
    /// lamina the material arm refuses.
    #[test]
    fn coincident_surfaces_osculate_with_no_side() {
        let s1 = plane(Vec3::unit_z(), Vec3::unit_x());
        let s2 = plane(Vec3::unit_z(), Vec3::unit_y());
        let p = Point3::origin();
        assert_eq!(
            pairing(&s1, true, &s2, false, p).unwrap(),
            MaterialPairing::Opposed
        );
        let jet = crate::tangent_jet(&s1, &s2, p, Vec3::unit_y());
        assert_eq!(
            material_kappa_rel(jet.kappa_rel, crate::FaceSense::ALONG),
            0.0
        );
        // **The bit SELECTS a negation; it does not scale by a `±1`**,
        // and a zero is where the two spellings part: `-(κ · ±1.0)`
        // answers `-0.0` on the clear bit and `+0.0` on the set one,
        // the opposite of both rows below. No verdict reads a zero's
        // sign — this collapse is `Zero` either way — so what these
        // pin is the exactness the door's contract claims, on the one
        // input where an inexact spelling is visible.
        assert_eq!(
            material_kappa_rel(0.0_f64, crate::FaceSense::AGAINST).to_bits(),
            0.0_f64.to_bits(),
            "the clear bit returns its argument unchanged, sign bit included"
        );
        assert_eq!(
            material_kappa_rel(0.0_f64, crate::FaceSense::ALONG).to_bits(),
            (-0.0_f64).to_bits(),
            "the set bit negates, and negating +0.0 gives -0.0"
        );
    }

    /// A NURBS operand (no implicit form) escalates as poison too.
    #[test]
    fn nurbs_escalates() {
        let s1 = plane(Vec3::unit_z(), Vec3::unit_x());
        let err = classify_dihedral(
            &s1,
            &geom::test_support::unit_patch(),
            Point3::origin(),
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        )
        .map(|d| d.class())
        .unwrap_err();
        assert_eq!(err.diag().margin, geom_core::MarginDiag::INVALID);
    }

    /// **A cylinder's gradient enclosure that reaches zero leaves no
    /// tangent plane, and the wedge says so.** The point and the
    /// cylinder's axis are enclosed apart, each `±δ` across the radial
    /// direction, as two images of one widened rigid map are: the radial
    /// vector `p − origin` is then enclosed `r ± 2δ` wide, and once
    /// `2δ ≥ r` the enclosures admit a point on the axis, where the
    /// gradient vanishes. `sin θ` divides by the gradients' magnitudes,
    /// whose enclosure then reaches zero, so the margin is undefined
    /// (`Trv`): [`WedgeEscalation::NoTangentPlane`], which
    /// [`classify_dihedral`] still reports as the wedge reading's
    /// invalid margin. Below half the radius the same pair is a definite
    /// corner; a poisoned gradient stays the reading's own invalid margin.
    #[test]
    fn a_cylinder_gradient_reaching_zero_leaves_no_tangent_plane() {
        use geom_core::Interval;
        let i = |lo: f64, hi: f64| Interval::from_bounds(lo, hi);
        let pt = |x: f64, y: Interval| Point3::new(Interval::from_f64(x), y, Interval::zero());
        let unit = |x: f64, y: f64, z: f64| {
            Vec3::new(
                Interval::from_f64(x),
                Interval::from_f64(y),
                Interval::from_f64(z),
            )
        };
        let r = 1.0;
        let cap = Surface::Plane {
            frame: geom::Frame::new(
                pt(0.0, Interval::zero()),
                unit(0.0, 0.0, -1.0),
                unit(1.0, 0.0, 0.0),
            ),
        };
        let cyl = |delta: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                pt(0.0, i(-delta, delta)),
                unit(0.0, 0.0, 1.0),
                unit(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture_at(r, geom_core::Tol::witness()),
        };
        let p = |delta: f64| pt(0.0, i(r - delta, r + delta));
        let extent = Interval::from_f64(2.0 * r);
        let wedge = |delta: f64| {
            wedge_decided(
                &cap,
                &cyl(delta),
                p(delta),
                crate::ReachBounds::exact(fixture_lever(extent)),
                band(),
            )
        };
        assert_eq!(
            wedge(0.49 * r).unwrap().0,
            DihedralClass::Transverse,
            "2δ = 0.98 r: the radial enclosure excludes zero"
        );
        let Err(FirstOrderEscalation::NoTangentPlane(diag)) = wedge(0.51 * r) else {
            panic!(
                "2δ = 1.02 r: the radial enclosure reaches zero, so the tangent plane is \
                 undefined: {:?}",
                wedge(0.51 * r)
            );
        };
        assert_eq!(diag.predicate, WedgeRead::Wedge.erased(), "{diag:?}");
        assert_eq!(diag.margin, geom_core::MarginDiag::INVALID, "{diag:?}");
        let public = classify_dihedral(
            &cap,
            &cyl(0.51 * r),
            p(0.51 * r),
            crate::ReachBounds::exact(fixture_lever(extent)),
            band(),
        )
        .map(|d| d.class())
        .unwrap_err();
        assert_eq!(
            public,
            WedgeEscalation::from(LeverEscalation::reading(diag)),
            "classify_dihedral reports the same escalation it always did"
        );
        let off_locus = wedge_decided(
            &plane(Vec3::unit_z(), Vec3::unit_x()),
            &Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            Point3::new(f64::NAN, 1.0, 0.0),
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        );
        assert!(
            matches!(off_locus, Err(FirstOrderEscalation::Lever(e)) if e.rung() == LeverRung::Reading),
            "a poisoned point poisons the gradient, which is not a missing tangent plane: \
             {off_locus:?}"
        );
    }

    /// **`reask_chart` asks only where the rule applies.** Two planes at
    /// a right angle along the `x` axis: as two keys the rule reads a
    /// corner and demands the section; as one key, or with one side a
    /// spline face (the same plane as a bilinear net), the edge falls
    /// outside the rule and the image is kept unasked.
    #[test]
    fn reask_chart_asks_only_where_the_rule_applies() {
        use geom::NurbsSurface;
        use geom_core::spline::KnotVector;
        let band = Band::linear(Tol::witness()).unwrap();
        let mut keys: slotmap::SlotMap<crate::SurfaceKey, ()> = slotmap::SlotMap::with_key();
        let (ka, kb) = (keys.insert(()), keys.insert(()));
        let floor = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let wall = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
        };
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let spline_wall = Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(
                kv.clone(),
                kv,
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(0.0, 0.0, 1.0),
                    Point3::new(1.0, 0.0, 0.0),
                    Point3::new(1.0, 0.0, 1.0),
                ],
                vec![1.0; 4],
            )
            .unwrap(),
        ));
        let edge = geom::Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let ask = |a: (crate::SurfaceKey, &Surface<f64>), b| {
            reask_chart(
                [a, b],
                &edge,
                (0.0, 1.0),
                crate::ReachBounds::exact(fixture_lever(1.0)),
                band,
            )
            .unwrap()
        };
        assert!(
            matches!(
                ask((ka, &floor), (kb, &wall)),
                Some(crate::EdgeDescriptionSpec::Intersection { .. })
            ),
            "two keys at a corner: the section"
        );
        assert!(ask((ka, &floor), (ka, &wall)).is_none(), "one key: kept");
        assert!(
            ask((ka, &floor), (kb, &spline_wall)).is_none(),
            "beside a spline face: kept"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod seam_rows {
    use super::*;
    use crate::NurbsLane;
    use geom::NurbsSurface;
    use geom_core::Tol;
    use geom_core::Vec3;
    use geom_core::spline::KnotVector;

    use geom_core::test_support::fixture_lever;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The band's geometric middle: a length no row's band decides.
    fn in_band() -> f64 {
        let b = band();
        (b.zero() * b.escalate()).sqrt()
    }

    /// **A seam's lower arm shows a transverse edge and never a smooth
    /// one**: at a length within the zero band a read arm rejects, and one
    /// that is a bound leaves the edge open, its lever being no shorter.
    /// Red where the gate reads the side the bound does not show.
    #[test]
    fn a_seams_lower_arm_rejects_only_where_it_is_read() {
        let short = fixture_lever(0.5 * band().zero());
        let read = transverse_from_below(1.0, short.held_read(), band()).unwrap_err();
        assert_eq!(read.margin.rejected_sign(), Some(Sign::Zero), "{read:?}");
        let open = transverse_from_below(1.0, short.held_bound(), band()).unwrap_err();
        assert_eq!(open.margin.rejected_sign(), None, "{open:?}");
        assert!(!open.terminal_sliver, "{open:?}");
        for arm in [
            fixture_lever(1.0).held_read(),
            fixture_lever(1.0).held_bound(),
        ] {
            assert_eq!(transverse_from_below(1.0, arm, band()), Ok(()));
        }
    }

    fn chart_arm(chart: &NurbsSurface<f64>, p: Point3<f64>, reach: f64) -> Option<f64> {
        NurbsLane::certified().chart_arm(chart, p, reach).ok()
    }

    /// The certified curvature bound over every cell of `chart`: the
    /// whole-chart reading the arm once was, which the far-bend rows choose
    /// their angles against, so that reading would read them smooth.
    fn whole_chart_curvature(chart: &NurbsSurface<f64>) -> f64 {
        let splits = crate::patch_bound::RATIONAL_CERT_SPLITS;
        let cells = crate::patch_bound::patch_cells_refined(chart, splits).unwrap();
        let (lo, hi) = crate::offset_meters::patch_curvature(&cells);
        (-lo).max(hi)
    }

    /// A chart ruled along the `x` axis, `u ∈ [0, 1]` running `x` from
    /// −1 to 1, through the `(y, z)` profile with its weights on `kv`.
    fn ruled(kv: KnotVector, profile: &[(f64, f64)], weights: &[f64]) -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [-1.0, 1.0]
            .into_iter()
            .flat_map(|x| profile.iter().map(move |&(y, z)| Point3::new(x, y, z)))
            .collect();
        let w = [weights, weights].concat();
        NurbsSurface::new(ku, kv, control, w).unwrap()
    }

    fn integral(kv: KnotVector, profile: &[(f64, f64)]) -> NurbsSurface<f64> {
        ruled(kv, profile, &vec![1.0; profile.len()])
    }

    fn linear() -> KnotVector {
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap()
    }

    fn quadratic() -> KnotVector {
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
    }

    /// The floor strip `z = 0`, `y ∈ [0, 1]`, as a spline chart.
    fn floor() -> NurbsSurface<f64> {
        integral(linear(), &[(0.0, 0.0), (1.0, 0.0)])
    }

    /// A spline face at `(½, v)`, on the seam `x = 0` of every chart here.
    fn at(chart: &NurbsSurface<f64>, v: f64) -> SeamFace<'_, f64> {
        SeamFace::Spline {
            chart,
            uv: (0.5, v),
            allowance: None,
            row: None,
        }
    }

    const ORIGIN: Point3<f64> = Point3::new(0.0, 0.0, 0.0);

    /// **A seam read at a fit's point decides what every admitted fit
    /// would** (DL5.2): a floor and a wall at a wedge just past the band read
    /// transverse at a point the boundary states, and escalate at one a fit
    /// placed, whose check bounded it within the band's zero of the model's
    /// point. Built with `PCERT_RADIAL_PAIR_MUTANT=seam-fit-unpadded`, the
    /// fitted read is transverse too.
    #[test]
    fn a_seam_read_at_a_fits_point_carries_its_allowance() {
        let b = band();
        let sin = b.escalate() + 0.5 * b.zero();
        let cos = (1.0 - sin * sin).sqrt();
        let floor = floor();
        let wall = integral(linear(), &[(0.0, 0.0), (cos, sin)]);
        let fitted = |chart| SeamFace::Spline {
            chart,
            uv: (0.5, 0.0),
            allowance: Some(crate::FitAllowance::of(b)),
            row: None,
        };
        let exact = seam(at(&floor, 0.0), at(&wall, 0.0));
        assert_eq!(
            exact,
            Ok(DihedralClass::Transverse),
            "the stated read decides: {exact:?}"
        );
        let read = seam(fitted(&floor), fitted(&wall));
        assert!(
            matches!(read, Err(SeamEscalation::Lever(_))),
            "a fit's read is within its allowance of the band: {read:?}"
        );
    }

    /// **Two fits on one seam are charged as two** (DL5.2): each face's
    /// normal is read at its own fit's point, so either fit moves the
    /// wedge. A wedge past the escalation by one and a half allowances
    /// reads transverse where one face's point is a fit's, on either
    /// side, and escalates where both are. Built with
    /// `PCERT_RADIAL_PAIR_MUTANT=seam-two-fits-as-one`, both read
    /// transverse.
    #[test]
    fn a_seam_between_two_fits_carries_both_allowances() {
        let b = band();
        let sin = b.escalate() + 1.5 * b.zero();
        let cos = (1.0 - sin * sin).sqrt();
        let floor = floor();
        let wall = integral(linear(), &[(0.0, 0.0), (cos, sin)]);
        let fitted = |chart| SeamFace::Spline {
            chart,
            uv: (0.5, 0.0),
            allowance: Some(crate::FitAllowance::of(b)),
            row: None,
        };
        for (side, one) in [
            ("the floor", seam(fitted(&floor), at(&wall, 0.0))),
            ("the wall", seam(at(&floor, 0.0), fitted(&wall))),
        ] {
            assert_eq!(
                one,
                Ok(DihedralClass::Transverse),
                "past one fit's allowance, {side}'s: {one:?}"
            );
        }
        let both = seam(fitted(&floor), fitted(&wall));
        assert!(
            matches!(both, Err(SeamEscalation::Lever(_))),
            "within the two fits' allowances: {both:?}"
        );
    }

    /// **A fit's read is never smooth where the stated read refuses**
    /// (review R1, probe A1): a wedge whose margin is 1.5 of the band's
    /// zero refuses as stated, and a fit's point, within the band's zero of
    /// the model's, could be on either side of smooth, so it refuses too.
    /// Built with `PCERT_RADIAL_PAIR_MUTANT=seam-fit-symmetric-pad`, the
    /// fitted read is smooth.
    #[test]
    fn a_fit_reads_no_smooth_where_the_stated_read_refuses() {
        let b = band();
        let sin = 1.5 * b.zero();
        let cos = (1.0 - sin * sin).sqrt();
        let floor = floor();
        let wall = integral(linear(), &[(0.0, 0.0), (cos, sin)]);
        let fitted = |chart| SeamFace::Spline {
            chart,
            uv: (0.5, 0.0),
            allowance: Some(crate::FitAllowance::of(b)),
            row: None,
        };
        let exact = seam(at(&floor, 0.0), at(&wall, 0.0));
        assert!(exact.is_err(), "the stated read refuses: {exact:?}");
        let read = seam(fitted(&floor), fitted(&wall));
        assert!(
            matches!(
                read,
                Err(SeamEscalation::SmoothAtAFit | SeamEscalation::Lever(_))
            ),
            "a fit's read refuses too: {read:?}"
        );
    }

    /// **Two points a fit could place read no two answers** (review R1,
    /// probe A2): on a tight quarter cylinder leaving the floor
    /// tangentially, two chart points within 0.9 of the band's zero of each
    /// other in model space are each a point some admitted fit places, so
    /// neither may read smooth and no two answers they give differ. Built
    /// with `PCERT_RADIAL_PAIR_MUTANT=seam-fit-symmetric-pad`, the tangent
    /// point reads smooth.
    #[test]
    fn two_points_a_fit_could_place_read_no_two_answers() {
        let b = band();
        let h = core::f64::consts::FRAC_1_SQRT_2;
        for r in [1e-2, 1e-3, 1e-4] {
            let quarter = ruled(quadratic(), &[(0.0, 0.0), (r, 0.0), (r, r)], &[1.0, h, 1.0]);
            let floor = floor();
            let dist = |v: f64| (quarter.eval(0.5, v) - quarter.eval(0.5, 0.0)).norm();
            let (mut lo, mut hi) = (0.0_f64, 0.5_f64);
            for _ in 0..200 {
                let mid = 0.5 * (lo + hi);
                if dist(mid) < 0.9 * b.zero() {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            let fit = |chart, v| SeamFace::Spline {
                chart,
                uv: (0.5, v),
                allowance: Some(crate::FitAllowance::of(b)),
                row: None,
            };
            let here = seam(fit(&quarter, 0.0), fit(&floor, 0.0));
            let there = seam(fit(&quarter, lo), fit(&floor, 0.0));
            for read in [&here, &there] {
                assert_ne!(
                    read,
                    &Ok(DihedralClass::Smooth),
                    "r = {r:e}: {here:?} {there:?}"
                );
            }
            if let (Ok(a), Ok(c)) = (&here, &there) {
                assert_eq!(a, c, "r = {r:e}: two answers");
            }
        }
    }

    fn seam(a: SeamFace<'_, f64>, b: SeamFace<'_, f64>) -> Result<DihedralClass, SeamEscalation> {
        seam_over(a, b, 1.0)
    }

    fn seam_over(
        a: SeamFace<'_, f64>,
        b: SeamFace<'_, f64>,
        reach: f64,
    ) -> Result<DihedralClass, SeamEscalation> {
        classify_seam(
            [a, b],
            ORIGIN,
            None,
            crate::ReachBounds::exact(fixture_lever(reach)),
            Some(NurbsLane::certified()),
            band(),
        )
    }

    /// A plane through the seam point with normal `n`.
    fn plane(n: Vec3<f64>) -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(ORIGIN, n.normalize(), Vec3::new(1.0, 0.0, 0.0)),
        }
    }

    /// A wall leaving the seam along `(c, s)` in the `(y, z)` plane, its
    /// first rows collinear out to `flat` and a tight bend past them: flat
    /// out to about `flat`, bending hard beyond.
    fn bent(flat: f64, c: f64, s: f64) -> NurbsSurface<f64> {
        let rot = |(y, z): (f64, f64)| (c * y - s * z, s * y + c * z);
        let rows = [
            (0.0, 0.0),
            (flat / 3.0, 0.0),
            (2.0 * flat / 3.0, 0.0),
            (flat, 0.0),
            (flat + 0.005, 0.005),
        ];
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        integral(kv, &rows.map(rot))
    }

    fn arm_refused(got: Result<DihedralClass, SeamEscalation>) -> bool {
        matches!(got, Err(SeamEscalation::Lever(e))
            if e.diag().predicate == WedgeRead::Arm.erased() && e.diag().margin.is_invalid())
    }

    /// Two spline walls meeting along the `x` axis at a right angle read
    /// transverse, and a wall leaving the floor tangent to it reads
    /// smooth: each normal is its chart's at the seam, and the arm is the
    /// charts' certified curvature, so both decide.
    #[test]
    fn two_spline_walls_read_transverse_or_smooth() {
        let floor = floor();
        let rising = integral(quadratic(), &[(0.0, 0.0), (0.0, 0.5), (-0.2, 1.0)]);
        assert_eq!(
            seam(at(&rising, 0.0), at(&floor, 0.0)),
            Ok(DihedralClass::Transverse),
            "a wall rising off the floor"
        );
        let tangent = integral(quadratic(), &[(0.0, 0.0), (-0.5, 0.0), (-1.0, 0.5)]);
        assert_eq!(
            seam(at(&tangent, 0.0), at(&floor, 0.0)),
            Ok(DihedralClass::Smooth),
            "a wall leaving the floor along it"
        );
    }

    /// A rational chart on one side: a quarter cylinder of radius one
    /// leaving the seam along `+y`, smooth against the floor and
    /// transverse against the wall `y = 0`.
    #[test]
    fn a_rational_chart_reads_its_seam() {
        let h = core::f64::consts::FRAC_1_SQRT_2;
        let quarter = ruled(
            quadratic(),
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
            &[1.0, h, 1.0],
        );
        let wall = integral(linear(), &[(0.0, 0.0), (0.0, 1.0)]);
        assert_eq!(
            seam(at(&quarter, 0.0), at(&wall, 0.0)),
            Ok(DihedralClass::Transverse),
            "against the wall"
        );
        assert_eq!(
            seam(at(&quarter, 0.0), at(&floor(), 0.0)),
            Ok(DihedralClass::Smooth),
            "against the floor"
        );
    }

    /// A seam point on a C⁰ crease of a chart, or on a point where its
    /// `S_u × S_v` vanishes, reads no normal there and escalates as a
    /// crease, whatever the other face.
    #[test]
    fn a_seam_on_a_crease_or_a_pinch_escalates() {
        let floor = floor();
        // Folded along the `x` axis at the degree-1 knot `v = ½`.
        let creased = integral(
            KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
            &[(-1.0, 1.0), (0.0, 0.0), (1.0, 1.0)],
        );
        // The same fold with no knot crease: the middle rows coincide,
        // so `S_v` vanishes on it.
        let pinched = integral(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
            &[(-1.0, 1.0), (0.0, 0.0), (0.0, 0.0), (1.0, 1.0)],
        );
        for (what, chart) in [("a crease", &creased), ("a pinch", &pinched)] {
            let got = seam(at(chart, 0.5), at(&floor, 0.0));
            assert!(
                matches!(got, Err(SeamEscalation::Crease(_))),
                "{what}: {got:?}"
            );
        }
    }

    /// **A seam point on a closed chart's own seam reads its one normal
    /// where the chart is smooth there**: a full circle in nine rational
    /// points about `(0, 1)`, tangent to the floor at its seam and square to
    /// the wall `y = 0`. A closed chart that comes back to its seam at a
    /// corner escalates.
    #[test]
    fn a_point_on_a_closed_charts_seam_reads_where_the_seam_is_smooth() {
        let h = core::f64::consts::FRAC_1_SQRT_2;
        let knots = vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ];
        let square = [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
            (-1.0, 2.0),
            (-1.0, 1.0),
            (-1.0, 0.0),
            (0.0, 0.0),
        ];
        let round = ruled(
            KnotVector::clamped(knots, 2).unwrap(),
            &square,
            &[1.0, h, 1.0, h, 1.0, h, 1.0, h, 1.0],
        );
        let drop = integral(quadratic(), &[(0.0, 0.0), (1.0, 1.0), (0.0, 0.0)]);
        let (floor, wall) = (floor(), integral(linear(), &[(0.0, 0.0), (0.0, 1.0)]));
        // The circle's knot creases are a quarter turn off.
        let near = |a, b| seam_over(a, b, 0.5);
        for v in [0.0, 1.0] {
            assert_eq!(
                near(at(&round, v), at(&floor, 0.0)),
                Ok(DihedralClass::Smooth),
                "against the floor at {v}"
            );
            assert_eq!(
                near(at(&round, v), at(&wall, 0.0)),
                Ok(DihedralClass::Transverse),
                "against the wall at {v}"
            );
            let got = near(at(&drop, v), at(&floor, 0.0));
            assert!(
                matches!(got, Err(SeamEscalation::Crease(_))),
                "{v}: {got:?}"
            );
        }
    }

    /// **A closed chart's seam answers alike from its two ends, however far
    /// the other face runs**: the loop comes back to its seam turned by 0.8
    /// of a zero over 4 m, more than its own net reaches, and lies on the
    /// floor. Over a metre it is smooth from both ends. Over 10 m the turn is
    /// two zeros and refuses in band, and over 100 m it is a crease, from both
    /// ends: levered at the net alone the first end reads smooth and the
    /// second refuses at the wedge. The far reach is the one that counts where
    /// the seam knows it from both sides.
    #[test]
    fn a_closed_charts_seam_answers_alike_from_both_ends_at_any_reach() {
        struct Above(f64);
        impl crate::ReadAbove<f64> for Above {
            fn above(&self) -> Option<geom_core::Lever<f64>> {
                Some(fixture_lever(self.0))
            }
        }
        let b = band();
        let (sin, cos) = (0.8 * b.zero() / 4.0).sin_cos();
        let loop_ = integral(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap(),
            &[
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 2.0),
                (-1.0, 2.0),
                (-cos, -sin),
                (0.0, 0.0),
            ],
        );
        let net = geom::cover::Cover::net(loop_.control().to_vec());
        let reach = crate::ExtentBall::of_cover_from(net.as_ref(), ORIGIN).lever();
        assert!(reach.length() < 4.0, "the net's reach is {reach:?}");
        let floor = plane(Vec3::new(0.0, 0.0, 1.0));
        for (far, want) in [(1.0, "smooth"), (10.0, "in band"), (100.0, "crease")] {
            let above = Above(far);
            for v in [0.0, 1.0] {
                let got = classify_seam(
                    [at(&loop_, v), SeamFace::Analytic(&floor)],
                    ORIGIN,
                    None,
                    crate::ReachBounds::lazy(fixture_lever(1.0), &above),
                    Some(NurbsLane::certified()),
                    b,
                );
                let says = match got {
                    Ok(DihedralClass::Smooth) => "smooth",
                    Err(SeamEscalation::Crease(Err(_))) => "in band",
                    Err(SeamEscalation::Crease(Ok(_))) => "crease",
                    _ => "another",
                };
                assert_eq!(says, want, "{far} m from {v}: {got:?}");
            }
        }
    }

    /// **A seam point past a closed chart's seam reads the chart a period
    /// back**, and not the last span's extension: at two places of a rounded
    /// loop the point a turn on reads the class the point itself
    /// does against the plane tangent there, which is smooth, and against
    /// the plane square to it.
    #[test]
    fn a_point_past_a_closed_charts_seam_reads_as_its_copy_in_the_domain() {
        let loop_ = integral(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap(),
            &[
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 2.0),
                (-1.0, 2.0),
                (-1.0, 0.0),
                (0.0, 0.0),
            ],
        );
        for v in [0.125, 0.75] {
            let jet = loop_.ders(0.5, v);
            let n = jet.du.cross(jet.dv);
            let plane = |n: Vec3<f64>| Surface::Plane {
                frame: geom::Frame::new(jet.point, n.normalize(), Vec3::new(1.0, 0.0, 0.0)),
            };
            for turn in [-1.0, 1.0] {
                for (n, want) in [
                    (n, DihedralClass::Smooth),
                    (jet.dv, DihedralClass::Transverse),
                ] {
                    let got = classify_seam(
                        [at(&loop_, v + turn), SeamFace::Analytic(&plane(n))],
                        jet.point,
                        None,
                        crate::ReachBounds::exact(fixture_lever(1.0)),
                        Some(NurbsLane::certified()),
                        band(),
                    );
                    assert_eq!(got, Ok(want), "{v} a turn {turn} on");
                }
            }
        }
    }

    /// **No curvature is read across a crease within the reach**: the
    /// crease of a rational degree-2 chart (an interior knot of
    /// multiplicity two) a unit from the seam bounds the cells the unit
    /// reach covers, so the arm is poison and escalates; over half that
    /// reach the crease is past every cell read, and the seam decides.
    #[test]
    fn a_crease_within_the_reach_reads_no_arm() {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let creased = ruled(
            kv,
            &[(0.0, 0.0), (0.0, 0.5), (0.0, 1.0), (0.5, 1.5), (1.0, 2.0)],
            &[1.0, 0.8, 1.0, 0.8, 1.0],
        );
        assert_eq!(
            chart_arm(&creased, ORIGIN, 1.0),
            None,
            "the arm with the crease in reach"
        );
        let got = seam(at(&creased, 0.0), at(&floor(), 0.0));
        assert!(arm_refused(got), "the arm: {got:?}");
        assert_eq!(
            seam_over(at(&creased, 0.0), at(&floor(), 0.0), 0.5),
            Ok(DihedralClass::Transverse),
            "the crease past the reach"
        );
    }

    /// **The arm's lower end charges a bend it reaches, and no bend past
    /// it**: a wall flat for 0.05 m that bends hard beyond reads a lower
    /// arm stopping at the bend over a unit reach, so an angle whose sine
    /// over that arm lies in the band, transverse over the reach, cannot be
    /// decided and escalates at the arm; over a reach of 0.02, short of the
    /// bend, the lower arm is the reach.
    #[test]
    fn a_bend_within_the_arm_is_charged_and_one_past_it_is_not() {
        let flat = 0.05;
        let wall = bent(flat, 1.0, 0.0);
        let arm = chart_arm(&wall, ORIGIN, 1.0).expect("an arm");
        assert!(arm <= flat, "the arm stops at the bend: {arm}");
        assert_eq!(
            chart_arm(&wall, ORIGIN, 0.02),
            Some(0.02),
            "short of the bend, the reach"
        );
        let sin = in_band() / arm;
        let got = seam(
            at(&bent(flat, (1.0 - sin * sin).sqrt(), sin), 0.0),
            at(&floor(), 0.0),
        );
        assert!(
            matches!(got, Err(SeamEscalation::Lever(e))
                if e.rung() == crate::LeverRung::Arm
                    && e.diag().predicate == WedgeRead::Arm.erased()),
            "in band over the lower arm, transverse over the reach: {got:?}"
        );
    }

    /// A lever `length` long, read off a segment of that length from
    /// the origin.
    fn reach_of(length: f64) -> geom_core::Lever<f64> {
        let run = geom::cover::Cover::segment(ORIGIN, Point3::new(length, 0.0, 0.0)).unwrap();
        crate::ExtentBall::of_cover_from(Some(&run), ORIGIN).lever()
    }

    /// **A spline face's lower arm is the lane's bound on its own chart,
    /// at the point and over the reach it is asked at.** On the wall that
    /// bends 0.05 m out: over a reach of 0.02, short of the bend, the arm
    /// is the reach (red against the reach doubled); and at a point 0.04
    /// out, a centimetre from the bend, the arm is under half what it is
    /// at the seam (red against the chart read at the world origin in
    /// place of the point).
    #[test]
    fn a_charts_arm_is_read_at_its_point_over_its_reach() {
        let wall = bent(0.05, 1.0, 0.0);
        let arm = |p: Point3<f64>, reach: f64| {
            crate::chart_curvature_arm(Some(NurbsLane::certified()), &wall, p, reach_of(reach))
                .expect("an arm")
                .length()
        };
        assert_eq!(arm(ORIGIN, 0.02), 0.02, "short of the bend, the reach");
        let (at_seam, near_bend) = (arm(ORIGIN, 1.0), arm(Point3::new(0.0, 0.04, 0.0), 1.0));
        assert!(
            at_seam > 0.02 && at_seam <= 0.05,
            "the arm stops at the bend: {at_seam}"
        );
        assert!(
            near_bend > 0.0 && near_bend < 0.5 * at_seam,
            "a centimetre from the bend: {near_bend} against {at_seam} at the seam"
        );
    }

    /// **A spline face has no lower arm where no bound is read.** A
    /// crease within the reach is the lane's refusal (red against a
    /// refusal read as a long arm). With no lane there is no bound, and a
    /// seam steep over the reach escalates at the arm, never transverse
    /// (red against a lane-less arm read as the reach).
    #[test]
    fn a_charts_arm_is_none_where_no_bound_is_read() {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let creased = ruled(
            kv,
            &[(0.0, 0.0), (0.0, 0.5), (0.0, 1.0), (0.5, 1.5), (1.0, 2.0)],
            &[1.0, 0.8, 1.0, 0.8, 1.0],
        );
        let lane = Some(NurbsLane::certified());
        assert!(
            crate::chart_curvature_arm(lane, &creased, ORIGIN, reach_of(1.0)).is_none(),
            "a crease in reach, no bound"
        );
        let wall = bent(0.05, 1.0, 0.0);
        assert!(
            crate::chart_curvature_arm(None::<geom_core::NoLane>, &wall, ORIGIN, reach_of(1.0))
                .is_none(),
            "no lane, no bound"
        );
        let (steep, ground) = (bent(0.05, 0.6, 0.8), floor());
        let unread = classify_seam(
            [at(&steep, 0.0), at(&ground, 0.0)],
            ORIGIN,
            None,
            crate::ReachBounds::exact(reach_of(1.0)),
            None::<geom_core::NoLane>,
            band(),
        );
        assert!(
            matches!(unread, Err(SeamEscalation::Lever(e))
                if e.rung() == crate::LeverRung::Arm),
            "with no lane there is no lower arm: {unread:?}"
        );
    }

    /// **A seam in band is final only where its arm is read**, over
    /// enclosures one rounding wide: a cylinder of radius 0.05 against a
    /// plane has its arm at the point, so the angle in band there is the
    /// wedge's own and no smaller box decides it. A spline wall whose arm is
    /// a bound of about that length may have a longer one, and stays open: its
    /// reading runs up without end, so it does not lie in the band either.
    /// Red where the bound is taken for a reading, and where a reading is
    /// taken for a bound.
    #[test]
    fn a_seam_in_band_is_final_only_where_its_arm_is_read() {
        type I = geom_core::Interval;
        let boxed = I::from_f64;
        let refused = |faces: [SeamFace<'_, I>; 2]| match classify_seam(
            faces,
            Point3::new(boxed(0.0), boxed(0.0), boxed(0.0)),
            None,
            crate::ReachBounds::exact(fixture_lever(boxed(1.0))),
            Some(NurbsLane::<I>::certified()),
            band(),
        ) {
            Err(SeamEscalation::Lever(e)) => {
                (e.rung(), e.diag().in_band(), e.diag().terminal_sliver)
            }
            other => panic!("the premise, in band at the lower arm: {other:?}"),
        };
        let lean = |arm: f64| {
            let s = in_band() / arm;
            ((1.0 - s * s).sqrt(), s)
        };

        let radius = 0.05;
        let (c, s) = lean(radius);
        let out = Vec3::new(0.0, -s, c);
        let tube = Surface::Cylinder {
            frame: geom::Frame::new(ORIGIN - out * radius, Vec3::new(1.0, 0.0, 0.0), out),
            radius: geom::Radius::fixture(radius, Tol::witness()),
        }
        .fixture_at(geom_core::lift::Stated(boxed));
        let ground = plane(Vec3::new(0.0, 0.0, 1.0)).fixture_at(geom_core::lift::Stated(boxed));
        assert_eq!(
            refused([SeamFace::Analytic(&tube), SeamFace::Analytic(&ground)]),
            (crate::LeverRung::Reading, true, true),
            "every arm read: final"
        );

        let arm = chart_arm(&bent(radius, 1.0, 0.0), ORIGIN, 1.0).expect("an arm");
        let (c, s) = lean(arm);
        let (wall, floor) = (
            bent(radius, c, s).fixture_at(boxed),
            floor().fixture_at(boxed),
        );
        let at = |chart| SeamFace::Spline {
            chart,
            uv: (boxed(0.5), boxed(0.0)),
            allowance: None,
            row: None,
        };
        assert_eq!(
            refused([at(&wall), at(&floor)]),
            (crate::LeverRung::Arm, false, false),
            "an arm that is a bound: open"
        );
    }

    /// **Smooth stays reachable**: a wall leaving the floor along it and
    /// bending hard 0.05 m out has a short lower arm, and its seam still
    /// reads smooth, Zero over the reach.
    #[test]
    fn a_tangent_seam_with_a_short_lower_arm_reads_smooth() {
        let wall = bent(0.05, 1.0, 0.0);
        assert!(
            chart_arm(&wall, ORIGIN, 1.0).expect("an arm") <= 0.05,
            "the lower arm is short"
        );
        assert_eq!(
            seam(at(&wall, 0.0), at(&floor(), 0.0)),
            Ok(DihedralClass::Smooth)
        );
    }

    /// **A bend past the reach does not shrink the arm** (review r1): the
    /// floor and a wall planar over every point within the reach of 0.1,
    /// bent only 0.4 m out, read as two planes at that angle read, at an
    /// angle whose sine over the whole chart's curvature radius is under
    /// the band.
    #[test]
    fn a_bend_past_the_reach_reads_as_the_planes_do() {
        let reach = 0.1;
        let kappa = whole_chart_curvature(&bent(1.2, 1.0, 0.0));
        let b = band();
        let sin = 0.5 * b.zero() * kappa;
        assert!(
            sin * reach > 2.0 * b.escalate(),
            "κ̄ {kappa} too small for the row"
        );
        let planes = classify_dihedral(
            &plane(Vec3::new(0.0, 0.0, 1.0)),
            &plane(Vec3::new(0.0, -sin, (1.0 - sin * sin).sqrt())),
            ORIGIN,
            crate::ReachBounds::exact(fixture_lever(reach)),
            b,
        )
        .map(|d| d.class());
        assert_eq!(planes, Ok(DihedralClass::Transverse), "the two planes");
        let wall = bent(1.2, (1.0 - sin * sin).sqrt(), sin);
        assert_eq!(
            seam_over(at(&wall, 0.0), at(&floor(), 0.0), reach),
            Ok(DihedralClass::Transverse),
            "the spline seam, κ̄ {kappa}, sin θ {sin}"
        );
    }

    /// **A bend within the reach but past the arm is not charged**
    /// (review r2): a wall leaving the floor flat for three quarters of a
    /// meter, bending hard only at its far end inside the unit reach,
    /// stands hundreds of bands off the floor across its flat run and reads
    /// transverse, as a plane at its angle does. The whole chart's
    /// curvature radius would read the corner smooth.
    #[test]
    fn a_far_bend_within_the_reach_reads_a_corner_transverse() {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let wall_at = |c: f64, s: f64| {
            let rot = |(y, z): (f64, f64)| (c * y - s * z, s * y + c * z);
            let rows = [(0.0, 0.0), (0.5, 0.0), (1.0, 0.0), (1.0, 0.004)];
            integral(kv.clone(), &rows.map(rot))
        };
        let kappa = whole_chart_curvature(&wall_at(1.0, 0.0));
        let sin = 0.5 * band().zero() * kappa;
        let (c, s) = ((1.0 - sin * sin).sqrt(), sin);
        let wall = wall_at(c, s);
        let out = wall.ders(0.5, 0.5).point;
        assert!(
            out.z > 100.0 * band().escalate(),
            "the wall stands {} off the floor at {out:?}; κ̄ {kappa}, sin {sin}",
            out.z
        );
        assert_eq!(
            classify_dihedral(
                &plane(Vec3::new(0.0, -s, c)),
                &plane(Vec3::new(0.0, 0.0, 1.0)),
                ORIGIN,
                crate::ReachBounds::exact(fixture_lever(1.0)),
                band()
            )
            .map(|d| d.class()),
            Ok(DihedralClass::Transverse),
            "the same angle between planes"
        );
        assert_eq!(
            seam(at(&wall, 0.0), at(&floor(), 0.0)),
            Ok(DihedralClass::Transverse),
            "the spline wall at that angle (κ̄ {kappa}, sin {sin})"
        );
    }

    /// **The reading is the sheet its parameters name**: a chart whose
    /// profile leaves the seam along `+z` and comes back through it along
    /// `+y` passes through the seam point twice, on two sheets. Against
    /// the floor, the first is transverse and the second smooth; a foot
    /// of the point would land on one of the two whichever was asked.
    #[test]
    fn the_seam_reads_the_sheet_its_parameters_name() {
        let kv =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap();
        let hairpin = integral(
            kv,
            &[
                (0.0, 0.0),
                (0.0, 0.5),
                (-0.5, 0.0),
                (0.5, 0.0),
                (1.0, -0.5),
                (1.0, -1.0),
            ],
        );
        let floor = floor();
        assert!(
            (hairpin.ders(0.5, 0.5).point - ORIGIN).norm() < in_band(),
            "the second pass is through the seam point"
        );
        assert_eq!(
            seam(at(&hairpin, 0.0), at(&floor, 0.0)),
            Ok(DihedralClass::Transverse),
            "the sheet leaving along +z"
        );
        assert_eq!(
            seam(at(&hairpin, 0.5), at(&floor, 0.0)),
            Ok(DihedralClass::Smooth),
            "the sheet crossing along +y"
        );
    }

    /// A general bilinear chart over the rows `rows[i_u][i_v]`.
    fn general(rows: &[Vec<Point3<f64>>]) -> NurbsSurface<f64> {
        let control: Vec<Point3<f64>> = rows.iter().flatten().copied().collect();
        let n = control.len();
        NurbsSurface::new(linear(), linear(), control, vec![1.0; n]).unwrap()
    }

    /// **A planar wall at uneven speed never reads smooth** (re-review): an
    /// exactly planar cubic wall, its control rows collinear and bunched
    /// toward the seam, tilted 0.3 rad, meets a plane 100ε off it. Two
    /// planes at that angle read transverse over the unit reach; the
    /// chart's certified curvature over-reads the plane at uneven speed, so
    /// its lower arm is short, and the seam may escalate, never read
    /// smooth.
    #[test]
    fn a_flat_wall_with_uneven_speed_never_reads_smooth() {
        let cubic = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let (s, c) = 0.3_f64.sin_cos();
        let rows = [(0.0, 0.0), (0.01, 0.0), (0.02, 0.0), (1.0, 0.0)];
        let wall = integral(cubic, &rows.map(|(y, z)| (c * y - s * z, s * y + c * z)));
        let (sd, cd) = (100.0 * band().zero()).sin_cos();
        let other = plane(Vec3::new(0.0, -(s * cd + c * sd), c * cd - s * sd));
        assert_eq!(
            classify_dihedral(
                &plane(Vec3::new(0.0, -s, c)),
                &other,
                ORIGIN,
                crate::ReachBounds::exact(fixture_lever(1.0)),
                band()
            )
            .map(|d| d.class()),
            Ok(DihedralClass::Transverse),
            "the two planes"
        );
        let got = seam(at(&wall, 0.0), SeamFace::Analytic(&other));
        assert_ne!(got, Ok(DihedralClass::Smooth), "the planar spline wall");
    }

    /// **A flat wall beside a pole never reads smooth** (re-review): a
    /// planar triangle whose far edge collapses to an apex 0.02 m from the
    /// seam, against a plane 50ε off it. The cells at the apex read no
    /// curvature bound, which stops the lower arm there; the seam may
    /// escalate, never read smooth.
    #[test]
    fn a_flat_triangle_near_its_apex_never_reads_smooth() {
        let apex = Point3::new(0.0, 0.02, 0.0);
        let wall = general(&[
            vec![Point3::new(-1.0, 0.0, 0.0), apex],
            vec![Point3::new(1.0, 0.0, 0.0), apex],
        ]);
        let delta = 50.0 * band().zero();
        let other = plane(Vec3::new(0.0, -delta.sin(), delta.cos()));
        assert_eq!(
            classify_dihedral(
                &plane(Vec3::new(0.0, 0.0, 1.0)),
                &other,
                ORIGIN,
                crate::ReachBounds::exact(fixture_lever(1.0)),
                band()
            )
            .map(|d| d.class()),
            Ok(DihedralClass::Transverse),
            "the two planes"
        );
        let got = seam(at(&wall, 0.0), SeamFace::Analytic(&other));
        assert_ne!(got, Ok(DihedralClass::Smooth), "the flat triangle");
    }

    /// **A class beside a spheroid is read, and by its own curvature**, on
    /// either side of the pair, at a point, at a seam and by the must-carry
    /// rule over an edge: its equator's plane crosses it, and a cylinder
    /// about its axis touches it all round. Red where a face's arm is
    /// poison, which reads as an invalid margin.
    #[test]
    fn every_class_beside_a_spheroid_is_read() {
        let up = |o| geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x());
        let spheroid = Surface::Spheroid {
            frame: up(ORIGIN),
            radii: geom::SpheroidRadii::fixture(1.0, 0.5, geom_core::Tol::witness()),
        };
        let across = Surface::Plane { frame: up(ORIGIN) };
        let along = Surface::Cylinder {
            frame: up(ORIGIN),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let rim = geom::Curve3::circle(
            ORIGIN,
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let p = rim.eval(0.0);
        let reach = || crate::ReachBounds::exact(fixture_lever(1.0));
        for (other, class) in [
            (&across, DihedralClass::Transverse),
            (&along, DihedralClass::Smooth),
        ] {
            for [a, b] in [[&spheroid, other], [other, &spheroid]] {
                assert_eq!(
                    classify_dihedral(a, b, p, reach(), band()).map(|d| d.class()),
                    Ok(class)
                );
                let seam = classify_seam(
                    [SeamFace::Analytic(a), SeamFace::Analytic(b)],
                    p,
                    None,
                    reach(),
                    Some(NurbsLane::certified()),
                    band(),
                );
                assert_eq!(seam, Ok(class));
                let rule = must_carry_over_edge(a, b, &rim, 0.0, 1.0, reach(), band());
                assert!(!matches!(rule, MustCarryVerdict::InBand(_)), "{rule:?}");
            }
        }
    }

    /// Two analytic faces read as [`classify_dihedral`] reads them, the
    /// in-band escalation included.
    #[test]
    fn two_analytic_faces_read_as_classify_dihedral() {
        // A cylinder of radius ρ through the seam point, its normal there
        // `θ` off the floor's: its arm ρ binds the fold.
        let cylinder = |rho: f64, sin: f64| {
            let n = Vec3::new(0.0, -sin, (1.0 - sin * sin).sqrt());
            Surface::Cylinder {
                frame: geom::Frame::new(
                    ORIGIN - n * rho,
                    Vec3::new(1.0, 0.0, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                ),
                radius: geom::Radius::fixture(rho, geom_core::Tol::witness()),
            }
        };
        let rho = 0.01;
        let floor = plane(Vec3::new(0.0, 0.0, 1.0));
        let others = [
            ("transverse", plane(Vec3::new(0.0, 1.0, 1.0))),
            ("in band", plane(Vec3::new(0.0, in_band(), 1.0))),
            ("tangent", plane(Vec3::new(0.0, 0.0, 1.0))),
            ("opposite sense", plane(Vec3::new(0.0, 0.0, -1.0))),
            ("a unit cylinder", cylinder(1.0, 0.5)),
            ("its own arm in band", cylinder(rho, in_band() / rho)),
        ];
        for (what, other) in &others {
            for (a, b) in [(&floor, other), (other, &floor)] {
                assert_eq!(
                    classify_seam(
                        [SeamFace::Analytic(a), SeamFace::Analytic(b)],
                        ORIGIN,
                        None,
                        crate::ReachBounds::exact(fixture_lever(1.0)),
                        Some(NurbsLane::certified()),
                        band()
                    ),
                    wedge_decided(
                        a,
                        b,
                        ORIGIN,
                        crate::ReachBounds::exact(fixture_lever(1.0)),
                        band()
                    )
                    .map(|(class, _)| class)
                    .map_err(SeamEscalation::from),
                    "{what}, {a:?} against {b:?}"
                );
            }
        }
        // The cylinder's arm decides the row: over the unit reach alone its
        // angle would read transverse.
        assert!(
            in_band() / rho > band().escalate(),
            "the row's angle is past the band over the reach"
        );
    }

    /// A spline carrier handed in as analytic is refused, not read as
    /// poison.
    #[test]
    fn a_spline_carrier_read_as_analytic_is_refused() {
        let wall = Surface::Nurbs(std::sync::Arc::new(floor()));
        let flat = plane(Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(
            classify_seam(
                [SeamFace::Analytic(&wall), SeamFace::Analytic(&flat)],
                ORIGIN,
                None,
                crate::ReachBounds::exact(fixture_lever(1.0)),
                Some(NurbsLane::certified()),
                band()
            ),
            Err(SeamEscalation::SplineReadAsAnalytic)
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod bend_rows {
    //! The must-carry rule over a bend whose `κ_rel` crosses zero: the
    //! elbow's rim, a cylinder `r = 1` about `z` against a torus
    //! `R = 3, r = 1` about the `y`-parallel line through `(3, 0, 2)`,
    //! tangent along the circle `z = 2`. The torus's normal curvature
    //! across the rim is `cos t/(3 − cos t)` and the cylinder's zero, so
    //! `κ_rel` crosses zero at the neutral points `t = ±π/2`.
    use super::*;
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom_core::test_support::fixture_lever;
    use geom_core::{Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn rim() -> geom::Curve3<f64> {
        geom::Curve3::circle(
            Point3::new(0.0, 0.0, 2.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )
    }

    fn pipe() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    fn bend() -> Surface<f64> {
        Surface::Torus {
            frame: geom::Frame::new(Point3::new(3.0, 0.0, 2.0), Vec3::unit_y(), Vec3::unit_z()),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        }
    }

    /// The rule in both argument orders, which must agree.
    fn verdict(a: &Surface<f64>, b: &Surface<f64>, t0: f64, t1: f64) -> MustCarryVerdict {
        let rim = rim();
        let reach = fixture_lever(1.0);
        let ab = must_carry_over_edge(a, b, &rim, t0, t1, crate::ReachBounds::exact(reach), band());
        let ba = must_carry_over_edge(b, a, &rim, t0, t1, crate::ReachBounds::exact(reach), band());
        assert_eq!(ab, ba, "the rule is symmetric over [{t0}, {t1}]");
        ab
    }

    /// The sign of `κ_rel` at every interior station of `[t0, t1]`.
    fn station_signs(t0: f64, t1: f64) -> Vec<bool> {
        let rim = rim();
        interior_stations(&rim, t0, t1)
            .map(|(_, st)| {
                crate::tangent::tangent_jet(&pipe(), &bend(), st.p, st.tau).kappa_rel > 0.0
            })
            .collect()
    }

    /// **A bend crossing zero where no station reads it is not
    /// jet-determinate.** Every station reads `|κ_rel|` decided
    /// positive, and the must-carry rule would demand a
    /// `TangentIntersection` its certificate refuses: the stations' least
    /// `|κ_rel|` does not clear the span's drift bound. Over an arc just
    /// past π with both neutral points in its end gaps, every interior
    /// station reads one sign; over one with a zero in the start gap
    /// alone, likewise; over an arc that changes sign between two
    /// interior stations, the sign changes.
    #[test]
    fn a_bend_whose_kappa_crosses_zero_off_its_stations_is_under_determined() {
        let rows = [
            (
                "both zeros in the end gaps",
                FRAC_PI_2 - 0.05,
                3.0 * FRAC_PI_2 + 0.05,
                true,
            ),
            (
                "both zeros in the wide end gaps",
                FRAC_PI_2 - 0.3,
                3.0 * FRAC_PI_2 + 0.3,
                true,
            ),
            ("one zero in the start gap", FRAC_PI_2 - 0.15, PI, true),
            ("a zero between two stations", 0.1, PI + 0.1, false),
        ];
        for (why, t0, t1, one_signed) in rows {
            let signs = station_signs(t0, t1);
            assert_eq!(
                signs.iter().all(|&s| s == signs[0]),
                one_signed,
                "{why}: the stations' signs {signs:?}"
            );
            assert_eq!(
                verdict(&pipe(), &bend(), t0, t1),
                MustCarryVerdict::UnderDetermined,
                "{why}: no bound away from zero over [{t0}, {t1}]"
            );
        }
    }

    /// **The material fold still reads the stations** (no `Mixed` →
    /// `Lamina` move): over an arc whose `κ_rel` changes sign between two
    /// stations, the faces facing each other (an opposed contact) read a
    /// cusp on one side of the neutral point and a slit on the other, and
    /// the fold names the two stations; facing one way, the seam stands,
    /// its bend under-determined.
    #[test]
    fn a_bend_crossing_zero_keeps_its_material_verdict() {
        let rim = rim();
        let (t0, t1) = (0.1, PI + 0.1);
        let side = |surface, sense| crate::SideFace { surface, sense };
        let (pipe, bend) = (pipe(), bend());
        let read = |sense| {
            let walk = crate::WedgeWalk::along_edge(
                side(&pipe, crate::FaceSense::ALONG),
                side(&bend, sense),
                &rim,
                t0,
                t1,
            );
            crate::edge_wedge_over(&walk, crate::ReachBounds::exact(fixture_lever(1.0)), band())
        };
        assert!(
            matches!(
                read(crate::FaceSense::AGAINST),
                crate::WedgeVerdict::Mixed(MixedStations::End { .. })
            ),
            "opposed, the end flips at the neutral point: {:?}",
            read(crate::FaceSense::AGAINST)
        );
        assert!(
            matches!(
                read(crate::FaceSense::ALONG),
                crate::WedgeVerdict::Seam {
                    bend: crate::Bend::UnderDetermined,
                    ..
                }
            ),
            "aligned, the seam: {:?}",
            read(crate::FaceSense::ALONG)
        );
    }

    /// **A drift between samples only takes from the separation**: a jet's
    /// separation less a drift short of `|κ_rel|`, equal to it and past it
    /// reads positive, zero and negative, by the tangency table's reading
    /// ([`crate::TangentJet::separation_past`]) and by the certificate's
    /// tube at that one sample, on one margin; with no drift it is the
    /// sample's own ([`crate::TangentJet::separation`]). `κ_rel` is
    /// negative, so the magnitude is what is read.
    #[test]
    fn a_drift_only_takes_from_the_separation() {
        let jet = crate::TangentJet {
            sin_theta: 0.0,
            kappa_rel: -2.0,
        };
        let arm = fixture_lever(1.0);
        let at_one_sample = |drift: f64| {
            let table = jet
                .separation_past(drift)
                .decide(WedgeRead::TubeMargin, arm, band())
                .unwrap();
            let tube = tube_separation(2.0, drift, crate::ReachBounds::exact(arm), band()).unwrap();
            assert_eq!(table, tube, "drift {drift}: the table's, then the tube's");
            table
        };
        assert_eq!(at_one_sample(1.0).sign, Sign::Positive, "short of |κ_rel|");
        assert_eq!(at_one_sample(2.0).sign, Sign::Zero, "equal to it");
        assert_eq!(at_one_sample(3.0).sign, Sign::Negative, "past it");
        let own = jet
            .separation()
            .decide(WedgeRead::TubeMargin, arm, band())
            .unwrap();
        assert_eq!(own, at_one_sample(0.0), "no drift");
    }

    /// **A bend in band at a station is an undecided bend, not an
    /// undecided seam**: the arc's middle station sits `off` past a
    /// neutral point, where `κ_rel ≈ −off/3` and the sagitta over the
    /// unit arm is `off/6`, set to the band's geometric mean. Facing one way,
    /// the routing's fold reads the π seam, its bend under-determined,
    /// while every reader of the description (the must-carry rule, the
    /// whole-edge fold) refuses typed on the bend; facing each other, the
    /// bend decides between an end and the lamina, and the routing refuses
    /// it too.
    #[test]
    fn a_bend_in_band_at_a_station_leaves_the_seam_under_determined() {
        let rim = rim();
        let b = band();
        let off = 6.0 * (b.zero() * b.escalate()).sqrt();
        let (t0, t1) = (off, PI + off);
        let mid = interior_stations(&rim, t0, t1)
            .find(|&(i, _)| i == crate::CERT_SAMPLES / 2)
            .map(|(_, st)| st)
            .unwrap();
        let jet = crate::tangent::tangent_jet(&pipe(), &bend(), mid.p, mid.tau);
        assert!(
            second_order_verdict(&jet, crate::ReachBounds::exact(fixture_lever(1.0)), band())
                .is_err(),
            "the middle station's sagitta is in band: κ_rel {}",
            jet.kappa_rel
        );
        assert!(
            matches!(
                verdict(&pipe(), &bend(), t0, t1),
                MustCarryVerdict::InBand(e) if e.rung() == MustCarryRung::Bend
            ),
            "the description question refuses on the bend"
        );
        let (pipe, bend) = (pipe(), bend());
        let side = |surface, sense| crate::SideFace { surface, sense };
        let walk = |sense| {
            crate::WedgeWalk::along_edge(
                side(&pipe, crate::FaceSense::ALONG),
                side(&bend, sense),
                &rim,
                t0,
                t1,
            )
        };
        let routed = |sense| {
            crate::rim_routing_wedge(
                &walk(sense),
                crate::ReachBounds::exact(fixture_lever(1.0)),
                band(),
            )
        };
        let folded = crate::edge_wedge_over(
            &walk(crate::FaceSense::ALONG),
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        );
        assert!(
            matches!(
                routed(crate::FaceSense::ALONG),
                crate::WedgeVerdict::Seam {
                    bend: crate::Bend::UnderDetermined,
                    ..
                }
            ),
            "aligned, the routing's seam: {:?}",
            routed(crate::FaceSense::ALONG)
        );
        assert!(
            matches!(folded, crate::WedgeVerdict::InBand(e) if e.rung() == crate::WedgeRung::Bend),
            "aligned, the description's fold refuses on the bend: {folded:?}"
        );
        assert!(
            matches!(
                routed(crate::FaceSense::AGAINST),
                crate::WedgeVerdict::InBand(e) if e.rung() == crate::WedgeRung::Bend
            ),
            "opposed, undecided on the bend: {:?}",
            routed(crate::FaceSense::AGAINST)
        );
    }

    /// **Today's reading of a wedge end over a bend crossing zero off
    /// its stations** (R1's probe arc): over the converse arc, both
    /// neutral points in its end gaps, the faces facing each other read
    /// one end at every station, so the fold hands out a legal `End`
    /// whose bend is under-determined, and tier 3 accepts it. MATE-7 makes
    /// a wedge end legal only where it is jet-determinate; this pins the
    /// stations' reading of that until the drift bound lets the certified
    /// walk decide it
    /// (`work/select/a-wedge-end-is-legal-by-its-stations-not-certified-along-the-edge.md`).
    #[test]
    fn an_opposed_bend_crossing_zero_off_its_stations_reads_one_uncertified_end() {
        let rim = rim();
        let (pipe, bend) = (pipe(), bend());
        let side = |surface, sense| crate::SideFace { surface, sense };
        for (t0, t1) in [
            (FRAC_PI_2 - 0.05, 3.0 * FRAC_PI_2 + 0.05),
            (FRAC_PI_2 - 0.3, 3.0 * FRAC_PI_2 + 0.3),
        ] {
            let walk = crate::WedgeWalk::along_edge(
                side(&pipe, crate::FaceSense::ALONG),
                side(&bend, crate::FaceSense::AGAINST),
                &rim,
                t0,
                t1,
            );
            let v = crate::edge_wedge_over(
                &walk,
                crate::ReachBounds::exact(fixture_lever(1.0)),
                band(),
            );
            assert!(
                matches!(
                    v,
                    crate::WedgeVerdict::End {
                        bend: crate::Bend::UnderDetermined,
                        ..
                    }
                ),
                "[{t0}, {t1}]: one end, its bend uncertified: {v:?}"
            );
        }
    }

    /// The certificate's half of the same rows: what the rule leaves
    /// undemanded is what the tangency certificate's tube cannot certify,
    /// read through the one [`tube_separation`].
    #[test]
    fn the_rows_the_rule_leaves_undemanded_are_the_tubes_refusals() {
        let rim = rim();
        for (t0, t1) in [
            (FRAC_PI_2 - 0.05, 3.0 * FRAC_PI_2 + 0.05),
            (FRAC_PI_2 - 0.15, PI),
        ] {
            let drift = crate::tangent_span_bounds(&pipe(), &bend(), &rim, t0, t1)
                .expect("the pair is in the certificate's lane")
                .kappa_drift;
            let least = interior_stations(&rim, t0, t1)
                .map(|(_, st)| {
                    crate::tangent::tangent_jet(&pipe(), &bend(), st.p, st.tau)
                        .kappa_rel
                        .abs()
                })
                .fold(f64::MAX, f64::min);
            let tube = tube_separation(
                least,
                drift,
                crate::ReachBounds::exact(fixture_lever(1.0)),
                band(),
            );
            assert!(
                !matches!(
                    tube,
                    Ok(Decided {
                        sign: Sign::Positive,
                        ..
                    })
                ),
                "[{t0}, {t1}]: the tube must not certify (least {least}, drift {drift}): {tube:?}"
            );
        }
    }

    /// **A coaxial tangency stays jet-determinate**: a ball and a
    /// cylinder of one radius about one axis kiss along the equator,
    /// `κ_rel = 1` all the way round and no drift, over any arc.
    #[test]
    fn a_coaxial_kiss_is_jet_determinate_over_any_arc() {
        let ball = Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 2.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        for (t0, t1) in [
            (0.0, PI),
            (0.1, PI + 0.1),
            (FRAC_PI_2 - 0.05, 3.0 * FRAC_PI_2 + 0.05),
        ] {
            assert_eq!(
                verdict(&pipe(), &ball, t0, t1),
                MustCarryVerdict::JetDeterminate,
                "[{t0}, {t1}]"
            );
        }
    }

    /// **A dome on the elbow's end**: the ball of the tube's radius
    /// centred on the end's circle, a meridian of the torus, kisses the
    /// torus along it with `κ_rel` bounded away from zero, but the circle
    /// is no symmetry of the torus, so the span's drift bound is not
    /// beaten and no intrinsic tangency is demanded.
    #[test]
    fn a_dome_on_the_elbows_end_is_not_demanded_intrinsic() {
        let torus = Surface::Torus {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        let ball = Surface::Sphere {
            frame: geom::Frame::new(Point3::new(3.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let end = geom::Curve3::circle(
            Point3::new(3.0, 0.0, 0.0),
            Vec3::unit_y(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let (t0, t1) = (0.1, 2.0 * PI + 0.1);
        let least = interior_stations(&end, t0, t1)
            .map(|(_, st)| {
                crate::tangent::tangent_jet(&torus, &ball, st.p, st.tau)
                    .kappa_rel
                    .abs()
            })
            .fold(f64::MAX, f64::min);
        let drift = crate::tangent_span_bounds(&torus, &ball, &end, t0, t1).map(|b| b.kappa_drift);
        let v = must_carry_over_edge(
            &torus,
            &ball,
            &end,
            t0,
            t1,
            crate::ReachBounds::exact(fixture_lever(1.0)),
            band(),
        );
        assert_eq!(
            v,
            MustCarryVerdict::UnderDetermined,
            "least {least}, drift {drift:?}"
        );
    }
}
