//! Profile validation: the trilean gate from raw [`Profile`] data to the
//! canonical [`ValidatedProfile`] that sweeps consume.
//!
//! # The checks, in order
//!
//! 1. **Arity** — every loop has a vertex (structural; D1's full turn
//!    is one arc segment at one vertex, so a closed carrier is one
//!    segment).
//! 2. **Degeneracy and consistency** — no zero-length segments, via
//!    the `Gate::VertexSeparation` distance predicate (chord-level vertex
//!    coincidence) or `Gate::FullTurnReach` (a full turn's reach), in-band
//!    ⇒ escalation (the Q1 sliver semantics); and, for a table's arcs,
//!    the three consistency checks of each stored carrier against its
//!    vertices, past the scene's resolution refused as unreadable
//!    rather than inconsistent (`seg::build_loop_seg`), and an
//!    ellipse's two semi-axes, each positive. A
//!    [`ConstructedProfile`]'s arcs were verified at their
//!    construction and skip them. Then a nearly round ellipse arc takes
//!    its form, a circle's arc where one stands in for it
//!    (`round_leg::circle_for`), off the joints as step 4 reads them on
//!    the legs as they were written. Every later step reads the form.
//! 3. **Simplicity** — pairwise closed-form segment/segment contact
//!    classification (line/line, line/arc, arc/arc; O(n²), fine at M2).
//!    A pair with an ellipse arc in it is read by the kernel's planar
//!    curve-pair reader (`meeting`), whose refusals are
//!    [`ProfileError::MeetingUndecided`] and
//!    [`ProfileError::MeetingUnread`]. *Not yet*: lines and circular arcs
//!    are read there too
//!    (`work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md`).
//!    An ellipse arc flat to the band is a line by then.
//!    Adjacent segments may share exactly their common vertex; any other
//!    contact is a typed error. Tangential contact (touching without
//!    crossing) is semantically indeterminate and escalates as
//!    [`ProfileError::TangentialContact`] (D4 ¶3: typed, actionable).
//!    A pair with an arc in it is clear where the carriers miss, or where
//!    either segment's span and ends show it clear of the other's whole
//!    carrier; past those, how the carriers meet is read, and an in-band
//!    clearance of theirs escalates. Where a span
//!    definitely misses a candidate contact, a tangency point or a
//!    crossing, the pair touches wherever a segment end stands within
//!    ε of the other segment (`Gate::CircleSide` or `Gate::ChordSide`, then its
//!    span): the carriers stay within ε for ≈ √(2rε) about a tangency,
//!    and for ≈ ε/sin φ about a crossing at angle φ. A span that reads
//!    a candidate in band settles it the same way when its end nearest
//!    the candidate (`Gate::NearerEnd`) stands within ε of the other carrier
//!    and definitely nearer that candidate than the carriers' other one
//!    (`Gate::OwnCandidate`), so inside the candidate's own stretch;
//!    otherwise the pair escalates. The pass reads where a loop meets
//!    itself, never how far two adjacent segments run within ε of each
//!    other past their joint: that neighbourhood is the joint's own,
//!    and its extent is not a number any pass reads
//!    (`[topology.census]`). An adjacent pair of lines and circular arcs
//!    is read beyond the vertex it shares — at a tangent cusp, by its far
//!    ends: within ε refuses, in band escalates, definite validates
//!    however long the stretch before it. A pair with an ellipse arc is
//!    read whole, and excused only the meeting at the two ends that are
//!    its shared vertex, where that took in nothing else
//!    ([`meeting`]). Last, a loop of two or three lines and
//!    circular arcs is read across, since there every pair is adjacent
//!    and the place opposite a segment may be in no pair's reading: a
//!    third corner within ε of the segment opposite it is a touch, and two
//!    arcs whose middles
//!    meet are an overlap. Whether a tangent cusp is a legal edge is the
//!    sweep's second-order question, asked where it becomes one.
//! 4. **Tangent joints** (D1's profile tangency) — every *joint*
//!    (adjacent-segment junction at its shared vertex) is classified by
//!    [`seg::joint_tangency`]: carrier identity first (`Gate::ChordSide` of
//!    a line/line joint's far endpoint, `Gate::CarrierCirclesIdentity` of
//!    an arc/arc one), then the joint's turn levered by the shorter of
//!    its two legs' arms (`Gate::PathJunctionTurn`, through
//!    [`seg::junction_turn`], the one reading and the one arm the path
//!    door asks of the same junction — no new ε). A joint whose turn reads Zero,
//!    or whose carriers are one, is a tangent joint: identity is a fact
//!    about carriers, tangency a fact about directions, and the
//!    directions agree there (Ev, in-chat, 2026-09-02). The tangent-joint set is
//!    derived here ([`ValidatedLoop::tangent_joints`]), from the
//!    joints a [`ConstructedLoop`]'s constructors made and these
//!    verdicts. A constructed joint that definitely turns ⇒
//!    [`ProfileError::TangencyContradicted`] (a construction is
//!    verified, never trusted); a Zero joint no constructor made is
//!    recorded as a tangency decided from values
//!    ([`ValidatedLoop::decided_joints`]), for the
//!    `unproven-coincidence` lint. A turn in band escalates at the
//!    joint's segment pair.
//! 5. **Containment forest** — trilean point-in-loop: against a loop
//!    of arcs on one circle, the point's side of that circle; otherwise
//!    by ray parity (rays through arc segments included); a grazing ray is refused and
//!    the next candidate ray tried deterministically (Mäntylä ch. 13's
//!    retry made principled); exhaustion is a typed escalation. A loop
//!    inside an even number of others bounds a region from outside; one
//!    inside an odd number bounds a hole in the region of the loop just
//!    outside it ([`crate::CanonicalStructure::regions`]). So a profile
//!    may hold several regions, and an island may stand in a hole.
//! 6. **Canonicalization** — see [`ValidatedProfile`] for the rules.
//!
//! # What this gate is asking, and what it is not
//!
//! `validate` is the data checker for MATERIALIZED loops. A
//! [`crate::ProfileLoop`] is a cache — the form an intensional recipe
//! evaluates into — and every field of it arrives here as data whose
//! author this gate does not know and does not ask about.
//!
//! The [`crate::path`] lattice asks a different question. It checks
//! AUTHORING: a declaration against the data being authored, at the
//! moment the verb is written, before any table exists. Issue 433
//! recorded the two as a disagreement — the lattice refusing a junction
//! `validate` accepted — and the disagreement was never about geometry.
//! They were answering different questions, and the authoring door was
//! missing a spelling. It has it now (the continuation verbs), so a
//! lattice-authored subdivided run reaches this gate with its zero-turn
//! joints constructed while a raw-authored one reaches it with none, and
//! **both are accepted**: the first's joints are verified, the
//! second's decided and recorded. That is what "the two doors agree" means: not
//! one rule with two answers, but two questions, each answered where it
//! is asked.
//!
//! What that costs, stated: nothing here can tell a hand-written table
//! from an emitted one that gave up its provenance, so nothing here
//! enforces the lattice's rules — what a [`ConstructedProfile`]
//! carries is that its arcs were verified at their construction, and
//! which joints its constructors made tangent. It is
//! not meant to. The enforcement is upstream, at the doors, and
//! [`crate::ProfileLoop`]'s own docs are the one home for what those
//! are — this gate re-checks whatever comes through them anyway.
//!
//! # Predicate inventory (margins in meters; lever arms named)
//!
//! Every decision goes through the [`geom_core::k_stats::decide`] funnel
//! with one of these names — the unit of the K-experiment margin
//! statistics:
//!
//! | predicate | margin | lever arm |
//! |---|---|---|
//! | `Gate::VertexSeparation` | chord length | direct displacement |
//! | `Gate::SegmentStraightness` | sagitta (L/2)·tan(Δθ/4); an ellipse arc's apex to its chord's midpoint, signed by the sweep | half-chord (tan(Δθ/4) → meters); direct |
//! | `Gate::FullTurnReach` | a full turn's reach 2r·\|Δθ\|/2π | diameter (an ellipse's lesser axis) |
//! | `Gate::FullTurnSense` | a full turn's signed reach 2r·Δθ/2π | diameter (an ellipse's lesser axis) |
//! | `Gate::ArcRadius` | a table arc's stored radius r, definitely positive | direct |
//! | `Gate::ArcStartOnCarrier` | ‖a − c‖ − r | direct |
//! | `Gate::ArcLanding` | ‖a turned by Δθ about c − b‖ | direct |
//! | `Gate::ArcSweepLength` | the arc length r·Δθ, definitely nonzero (its sign the turn sense) | radius |
//! | `Gate::ArcSweepRange` | the gap r·(2π − \|Δθ\|) to a full turn (the turn rule): definitely positive for a chord arc, zero for a full turn | radius |
//! | `Gate::EllipseSemiAxis` | each of a table ellipse's stored semi-axes, definitely positive | direct |
//! | `Gate::EllipseRound` | twice the difference g of an ellipse arc's semi-axes | direct |
//! | `Gate::EllipseRoundEnds` | how far the circle at their mean would miss the arc's ends: the greatest of each vertex's distance off it, its arc's landing's from the end, and 17/16 of the turn at a smooth joint with it in place and the vertex's distance off it, summed | direct; the turn at the mean radius, and at 1/\|κ₁ − κ₂\| between two carriers |
//! | `Gate::EllipseRoundCorner` | the turn at a corner beside such an arc, less 3g | as `Gate::PathJunctionTurn` |
//! | `Gate::EllipseEndsOnCarrier` | how far the farther of a and b is off the ellipse, from below ([`Ellipse2::off_carrier_at_least`]) and from above ([`Ellipse2::off_carrier`]) | direct |
//! | `Gate::EllipseEndsStraddle` | that distance, nothing from below and something from above | direct |
//! | `Gate::EllipseLanding` | the greater of ‖a carried by ΔE along the ellipse − b‖ and ‖b carried by −ΔE − a‖ | direct |
//! | `Gate::EllipseSweepLength` | min(semi-axes)·ΔE, definitely nonzero | lesser semi-axis |
//! | `Gate::EllipseSweepRange` | the gap 2π − \|ΔE\| to a full turn (the turn rule): definitely positive for a chord arc, zero for a full turn | the semi-axes, as the speed's bounds |
//! | `Gate::EllipseSweepStraddle` | the same gap, where the two bounds disagree | the semi-axes |
//! | `Gate::ArcDiameterClearance` | 2r − half-span chord | ≈ L²/16r near full arcs |
//! | `Gate::ChordSide` | ⟂ distance to chord line | direct |
//! | `Gate::CircleSide` | ‖q − c‖ − r | direct |
//! | `Gate::LineSpan` | min(t, L−t) along carrier | direct |
//! | `Gate::NearerEnd` | (q − a)·û − L/2 along the chord | direct |
//! | `Gate::OwnCandidate` | ‖e − q′‖ − ‖e − q‖ | direct |
//! | `Gate::ArcSpan` | chordal defect from apex | ×1/cos(θ/4) near full arcs |
//! | `Gate::CarrierLineCircle` | r − |h| clearance | tangency: r·φ²/2 |
//! | `Gate::CarrierCirclesIdentity` | d + |Δr| | direct |
//! | `Gate::CarrierEllipsesIdentity` | how far a point of either ellipse can lie from the other (`geom::Conic::pairing_gap`), its rounding charged | direct |
//! | `Gate::CarrierCirclesExternal` | d − (r₁+r₂) | direct |
//! | `Gate::CarrierCirclesInternal` | d − |Δr| | direct |
//! | `Gate::PathJunctionTurn` | sin φ · arm | the shorter of the two legs' arms, each a line's length, an arc's min(radius, chord), or an ellipse arc's min(conjugate semi-diameter at that end, chord) |
//! | `Gate::CarrierCirclesChord` | the radical foot's mean depth inside both circles, or zero outside them | direct |
//! | `Gate::ArcApexIdentity` | apex distance | direct |
//! | `Gate::SegmentGap` | gap between two segments' projections on either one's axis (`geom_core::one_line`) | direct |
//! | `Gate::CircleFootPastSegment` | min(t, L−t) at the foot of a circle's centre on a line | direct |
//! | `Gate::CircleEndClear` | ‖q − c‖ − r at a segment's end | direct |
//! | `Gate::CircleExtremePastArc` | r·sin of the turn from the point of an arc's circle nearest or farthest from another carrier to the arc's end | the radius |
//! | `Gate::SegmentsMeet` / `Gate::SegmentsMeetHow` | none: the pair's question, and how it meets where it does | — |
//! | `Gate::CollinearOverlap` | overlap length along the host's axis (`geom_core::one_line`) | direct |
//! | `Gate::ContactAtSharedVertex` | contact-to-vertex distance | direct |
//! | `Gate::PointInLoop` | none: the rays' question, a yes inside | — |
//! | `Gate::RaySide` | ⟂ distance to ray line | direct |
//! | `Gate::RayAdvance` | ray parameter | direct |
//! | `Gate::LoopOrientation` | twice the signed area, read for its sign alone | none: no length is claimed ([`geom_core::Band::enclosure_sign`]) |
//! | `Gate::CanonicalOrderX` / `Gate::CanonicalOrderY` | coordinate difference | exact-order band (see below) |
//! | `Gate::FilletLegFit` | leg length − tangent setback (the run) | linear band, the one `Gate::VertexSeparation` reads a segment on; fired in the fillet CONSTRUCTORS, not here |
//! | `Gate::FilletLegReach` | tangent setback from the corner | exact-order band; the constructor's corner-side extent test (M5 S2) |
//! | `Gate::FilletCornerArm` | min leg lever arm | linear band; the collapsed-arm gate (M5 S2) |
//! | `Gate::FilletCornerTurn` | sin φ · arm | linear band; φ the corner's turn, arm = min(leg extents, leg carrier radii) |
//! | `Gate::FilletOffsetLineCircle` | \|ρ\| − \|h\| clearance | linear band; offset-carrier intersection (M5 S2) |
//! | `Gate::FilletOffsetCirclesExternal` | \|ρ₁\|+\|ρ₂\| − d | linear band; offset-carrier intersection (M5 S2) |
//! | `Gate::FilletOffsetCirclesInternal` | d − \|\|ρ₁\|−\|ρ₂\|\| | linear band; offset-carrier intersection (M5 S2) |
//! | `Gate::FilletEnclosingCarrier` | ρ = R − σ·τ·r, one per circular leg | linear band; Negative is the permanently refused enclosing class and Zero the fillet circle that is the carrier itself (`crates/profile/README.md`) |
//!
//! Every `fillet_*` row above fires in
//! the arc-carrier fillet construction (construction sugar's one
//! documented decision site), never in validation; the two exact-order
//! rows are order/extent decisions on the same footing as
//! `canonical_order_*` and are excluded from the K lint's ratio rules
//! for the same reason.
//!
//! **How thin a loop may be is the simplicity pass's question alone.**
//! A loop within ε of itself throughout refuses there: a vertex of it
//! stands within ε of a segment that it does not end, or, where it has
//! two vertices alone, its arcs' middles meet. A gap in band there
//! escalates. A loop past both is real however thin, and may still run
//! within ε of itself for any length beside a joint, as at a cusp. Its
//! orientation is then a sign and is held against no tolerance.
//!
//! **The exact-order band.** Choosing each loop's containment
//! representative — its lexicographic-minimum vertex, the point the
//! containment forest casts its rays from — is a *representation*
//! choice, not a geometric coincidence question: it must be total,
//! transitive, and bit-deterministic, and a tolerance
//! band would make near-ties non-transitive (x-coordinates 1.5ε apart
//! are legitimate and must still order). It therefore classifies
//! against the documented hairline band (`geom_core::BandError::Empty`
//! docs): (min-subnormal, 2·min-subnormal), whose open interior
//! contains no representable `f64` — comparisons are exact and total at
//! `f64`, and a Zero (tie) means the coordinates differ by at most one
//! minimum subnormal (bit-identical, or exact ±min-subnormal
//! neighbors), which validated loops cannot exhibit in both
//! coordinates at once. At the interval scalar an enclosure straddling
//! the hairline escalates honestly.

use core::fmt;

use crate::gate::{Escalation, Gate};
use geom_core::k_stats::{
    Answer, Answered, AttemptEnd, Ended, Says, ask_of_several, decide, prove, read_in_turn_with,
};
use geom_core::ladder::{Answering, Refusal, Rung, climb};
use geom_core::{
    Arc2, ArcSweep, Band, BandError, COINCIDENCE_RECOURSE, Decide, Ellipse2, Indeterminate,
    KERNEL_DEFECT_ENDING, Margin, MarginDiag, Point2, Real, Sign, Tell, Tol, Told, UnitVec2, Vec2,
};

pub(crate) use scene::{ARC_SCENE_RESOLUTION_RECOURSE, ELLIPSE_SCENE_RESOLUTION_RECOURSE};

/// The scene-resolution lever, in a module of its own so this module's
/// public path does not carry it: the crate root re-exports it under
/// `test-support` alone.
pub(crate) mod scene {
    /// The recourse of [`crate::ProfileError::ArcBelowSceneResolution`],
    /// and of the path door's
    /// [`crate::PathError::ArcMissBelowSceneResolution`]: the arc's
    /// carrier is stored, or was read back, at a magnitude whose `f64`
    /// rounding the tolerance cannot see past, so bring the magnitude
    /// down or the tolerance up.
    #[cfg_attr(
        not(any(test, feature = "test-support")),
        allow(
            unreachable_pub,
            reason = "re-exported by the crate root only under \
         `test-support`; interior in every other build"
        )
    )]
    pub const ARC_SCENE_RESOLUTION_RECOURSE: &str = "move the profile nearer the origin, or author \
         the arc with a smaller radius (a flatter arc stores its centre farther out)";

    /// [`ARC_SCENE_RESOLUTION_RECOURSE`]'s lever for
    /// [`crate::ProfileError::EllipseBelowSceneResolution`].
    pub(crate) const ELLIPSE_SCENE_RESOLUTION_RECOURSE: &str =
        "move the profile nearer the origin, or author the ellipse arc smaller or less slender";
}

/// The recourse of an undecided read in the path door's read-back of a
/// constructed arc (`seg::read_back_arc`): the read sits inside the
/// band. Moving the profile nearer the origin shrinks the scale the read
/// resolves at, and at a magnitude the scene resolves a construction
/// should land well inside ε, so it may be a kernel defect. It names no
/// tolerance: it has a geometry lever, so D4 ¶1 (i)'s last resort does
/// not apply (`docs/DESIGN.md`, `[tolerance.recourse]`).
pub(crate) const ARC_READ_BACK_UNDECIDED_RECOURSE: &str = "move the profile nearer the origin; \
     where the scene resolves this size, an arc the path built should not miss by it, so report \
     it as a possible kernel defect";

use geom::StoresFoot;
use geom_brep::session_box::PastReach;

use crate::meeting::{Lowered, MEET_ENDING, PairUnread};
use crate::round_leg::Round;
use crate::seg::{
    self, CKind, Consistency, PairOutcome, PairRefusal, Seg, SegIssue, SegKind, ShapeIssue,
    build_loop_seg,
};
use crate::structure::{
    CanonicalStructure, Decision, DecisionValue, LoopCanonical, RegionLoops, SegmentShape,
    StructureRefusal, nest, role_at,
};
use crate::{
    ConstructedLoop, ConstructedSegment, Profile, ProfileLoop, Segment, SketchPlane, StoredSegment,
    Stride,
};

/// **The way out where two segments that share a corner meet again beside
/// it**: the corner, up to ε off one of the two curves, puts their crossing
/// that far from it over the angle they meet at, which at a shallow angle is
/// past the band. On both curves it is the crossing, so the words ask for that
/// only of a corner that is not. Empty where the two can share no corner. A
/// segment does not say how many its loop has, so the first and any later one
/// may be neighbours, and the words are conditional.
fn corner_recourse(first: SegmentRef, second: SegmentRef) -> &'static str {
    let (a, b) = (first.segment_index, second.segment_index);
    let may_share = a.abs_diff(b) == 1 || a.min(b) == 0;
    if first.loop_index == second.loop_index && a != b && may_share {
        ". If they share a corner that stands off either curve, put it exactly on both"
    } else {
        ""
    }
}

/// **How the refusal of an undecided pair ends where the two are on one
/// tangent at the corner they share.** Two kinds of pair come here. Curves
/// folded back along each other that bend alike part so slowly beside the
/// corner that they stay in the band of each other, at any size and any
/// tolerance, and wherever the corner stands: so it offers neither, and names
/// the radius. Two that run on through the corner are parted by a line across
/// it, however alike they bend, so they are here only where they come near each
/// other again farther along. The words ask for both, since the reader does not
/// say which it was.
const SMOOTH_JOINT_ENDING: &str = "They share a tangent at their corner, and come too close to \
     be told apart there or farther along. Recourse: where one folds back along the other, \
     change its radius at the corner by at least a per cent; else keep them from meeting again";

/// Identifies a segment of the *input* profile: `segment_index` k is the
/// segment from vertex k to vertex k+1 (mod n) of loop `loop_index`, in
/// the input's own ordering (errors always reference input indices —
/// canonical reindexing exists only on success).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentRef {
    /// Index of the loop in [`Profile::loops`].
    pub loop_index: usize,
    /// Index of the segment within the loop.
    pub segment_index: usize,
}

impl fmt::Display for SegmentRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "loop {} segment {}", self.loop_index, self.segment_index)
    }
}

/// How two segments illegally meet (the definite non-simplicity kinds;
/// tangential contact is its own error variant, being an escalation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactKind {
    /// A transversal crossing interior to both segments.
    Crossing,
    /// An isolated contact at a segment endpoint that is not the
    /// segments' shared vertex.
    Touch,
    /// A shared sub-locus of positive length (collinear or cocircular
    /// overlap).
    Overlap,
}

impl fmt::Display for ContactKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Crossing => "crossing",
            Self::Touch => "endpoint contact",
            Self::Overlap => "overlap",
        })
    }
}

/// Which of validation's three consistency checks of a stored arc
/// against its vertices refused it ([`ProfileError::InconsistentArc`]).
/// The stored form is redundant (D1): an arc's carrier and sweep are
/// held beside its two vertices, and these are the conditions under
/// which the two describe one arc.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArcCheck {
    /// The stored radius is not definitely positive (`Gate::ArcRadius`): no
    /// carrier for a vertex to lie on.
    Radius,
    /// The start vertex does not lie on the stored carrier
    /// (`Gate::ArcStartOnCarrier`: ‖a − c‖ − r).
    OnCarrier,
    /// The start, turned by the stored sweep about the stored centre,
    /// does not land on the end vertex (`Gate::ArcLanding`).
    Landing,
    /// The stored sweep is not in 0 < |Δθ| < 2π, or, for a full turn,
    /// is not |Δθ| = 2π (`Gate::ArcSweepRange`).
    SweepRange,
}

impl ArcCheck {
    /// The gate the check decides under.
    #[must_use]
    pub fn gate(self) -> Gate {
        match self {
            Self::Radius => Gate::ArcRadius,
            Self::OnCarrier => Gate::ArcStartOnCarrier,
            Self::Landing => Gate::ArcLanding,
            Self::SweepRange => Gate::ArcSweepRange,
        }
    }
}

impl fmt::Display for ArcCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Radius => "its radius is not positive",
            Self::OnCarrier => "its start vertex is off its carrier circle",
            Self::Landing => "its sweep does not carry its start vertex onto its end vertex",
            Self::SweepRange => "its sweep is not between zero and a full turn",
        })
    }
}

/// Which consistency check of a stored ellipse arc refused it
/// ([`ProfileError::InconsistentEllipse`]): [`ArcCheck`]'s four, asked
/// of an ellipse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EllipseCheck {
    /// A stored semi-axis is not definitely positive
    /// (`Gate::EllipseSemiAxis`): no carrier for a vertex to lie on.
    SemiAxis,
    /// A vertex does not lie on the stored carrier
    /// (`Gate::EllipseEndsOnCarrier`).
    OnCarrier,
    /// The stored sweep does not carry one vertex along the ellipse onto
    /// the other (`Gate::EllipseLanding`).
    Landing,
    /// The stored sweep is not in 0 < |ΔE| < 2π, or, for a full turn,
    /// is not |ΔE| = 2π (`Gate::EllipseSweepRange`).
    SweepRange,
}

impl EllipseCheck {
    /// The gate the check decides under.
    #[must_use]
    pub fn gate(self) -> Gate {
        match self {
            Self::SemiAxis => Gate::EllipseSemiAxis,
            Self::OnCarrier => Gate::EllipseEndsOnCarrier,
            Self::Landing => Gate::EllipseLanding,
            Self::SweepRange => Gate::EllipseSweepRange,
        }
    }
}

impl fmt::Display for EllipseCheck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::SemiAxis => "a semi-axis is not positive",
            Self::OnCarrier => "a vertex is off its carrier ellipse",
            Self::Landing => "its sweep does not carry one vertex onto the other",
            Self::SweepRange => {
                "its sweep is not between zero and a full turn, or not a full turn where it is \
                 the loop's one segment"
            }
        })
    }
}

/// Where a classification escalated (in-band margin or poisoned value).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscalationSite {
    /// While classifying one segment.
    Segment(SegmentRef),
    /// While testing a segment pair for contact.
    SegmentPair(SegmentRef, SegmentRef),
    /// While orienting or canonicalizing a loop.
    Loop {
        /// Index of the loop in [`Profile::loops`].
        loop_index: usize,
    },
}

impl fmt::Display for EscalationSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Segment(s) => write!(f, "at {s}"),
            Self::SegmentPair(a, b) => write!(f, "between {a} and {b}"),
            Self::Loop { loop_index } => write!(f, "on loop {loop_index}"),
        }
    }
}

/// Which leg of a fillet corner a diagnostic refers to (the incoming
/// leg runs chain-head → corner; the outgoing leg corner → `next`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilletLeg {
    /// The leg arriving at the corner (chain head → corner).
    Incoming,
    /// The leg leaving the corner (corner → `next`).
    Outgoing,
}

impl fmt::Display for FilletLeg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Incoming => "incoming leg",
            Self::Outgoing => "outgoing leg",
        })
    }
}

/// Which legs of a fillet corner a trim overruns: one of them or both,
/// never neither, so an overrun that names no leg is unwritable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverrunLegs {
    /// Only this leg's anchor is eaten.
    One(FilletLeg),
    /// Both legs' anchors are eaten.
    Both,
}

impl OverrunLegs {
    /// The overrun of a corner whose `[incoming, outgoing]` legs are
    /// overrun as given, or `None` where neither is.
    #[must_use]
    pub const fn of(incoming: bool, outgoing: bool) -> Option<Self> {
        match (incoming, outgoing) {
            (true, true) => Some(Self::Both),
            (true, false) => Some(Self::One(FilletLeg::Incoming)),
            (false, true) => Some(Self::One(FilletLeg::Outgoing)),
            (false, false) => None,
        }
    }

    /// Whether `leg` is overrun.
    #[must_use]
    pub fn contains(self, leg: FilletLeg) -> bool {
        match self {
            Self::One(one) => one == leg,
            Self::Both => true,
        }
    }

    /// The overrun legs' `[incoming, outgoing]` indices, in that order.
    pub fn indices(self) -> impl Iterator<Item = usize> {
        [FilletLeg::Incoming, FilletLeg::Outgoing]
            .into_iter()
            .enumerate()
            .filter(move |(_, leg)| self.contains(*leg))
            .map(|(k, _)| k)
    }
}

/// What kind of carrier a fillet leg runs on, with the diagnostic
/// margin metered in that carrier's own currency (M5 S2): a straight
/// leg's setback and length are linear distances; a circular leg's are
/// **arc lengths** `R·Δθ`, and the same fit margin is also reported in
/// radians so the author can read the angular room directly.
#[derive(Debug, Clone, PartialEq)]
pub enum FilletLegCarrier {
    /// A straight leg: setback and length are linear distances (m).
    Line,
    /// A circular leg on a carrier of radius `radius`: setback and
    /// length are arc lengths, and `angular_margin` is the leg's fit
    /// margin `(length − setback)/radius` (negative when the tangent
    /// point overruns the leg's swept extent).
    Arc {
        /// The leg carrier's radius.
        radius: Told,
        /// The fit margin as an angle (see the variant docs).
        angular_margin: Told,
    },
}

impl fmt::Display for FilletLegCarrier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.tell(geom_core::Notation::CANONICAL, f)
    }
}

impl geom_core::Tell for FilletLegCarrier {
    fn tell(&self, notation: geom_core::Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Line => f.write_str("straight"),
            Self::Arc {
                radius,
                angular_margin,
            } => write!(
                f,
                "circular (carrier radius {}, angular margin {})",
                radius.told_in(notation),
                angular_margin.told_in(notation)
            ),
        }
    }
}

/// Why a fillet corner admits **no** tangent circle of the requested
/// radius (the finer split inside
/// [`crate::path::CornerReason::NoTangentCircle`], one entry of the
/// [`crate::PathError::NoCornerOfPair`] envelope — the situation
/// `docs/PATHS-DESIGN.md` §2 (the Fillet section) names for the
/// algebra's `.fillet(r)`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoCornerReason {
    /// The two offset carriers (each leg's carrier pushed `r` toward
    /// the corner's turn side) do not meet at all: no circle of radius
    /// `r` is tangent to both legs' carriers *anywhere*, so there is no
    /// corner of that radius to construct — the radius is too large for
    /// the corner's curvature, or the carriers are parallel /
    /// non-intersecting.
    OffsetCarriersDisjoint,
    /// Tangent circles of radius `r` exist, but every one of them
    /// touches a leg **past the corner** — the arc would round a corner
    /// the legs do not actually reach (the branch rule's corner-side
    /// extent test).
    ///
    /// The reach gate's own failure arm, kept deliberately (Ev's ruling,
    /// PR 1733): no known producer since the enclosing (ρ < 0) class
    /// refuses first (`crates/profile/README.md`), but the branch it
    /// names is real, so it stays typed rather than folded into a wrong
    /// reason or a panic.
    NoCornerSideCandidate,
}

impl fmt::Display for NoCornerReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OffsetCarriersDisjoint => {
                "no circle of that radius is tangent to both leg carriers"
            }
            Self::NoCornerSideCandidate => {
                "every tangent circle of that radius touches a leg past the corner"
            }
        })
    }
}

/// Typed validation failure — the closed error enum of
/// [`Profile::validate`] (D4 ¶3: every failure is typed and actionable;
/// D9: never a panic). All indices reference the *input* profile.
#[derive(Debug, Clone, PartialEq)]
pub enum ProfileError {
    /// The run's tolerance could not form a classification band, on
    /// the condition [`Band::linear`](geom_core::Band::linear)'s
    /// `# Errors` states.
    Band(BandError),
    /// The sketch plane's placement has a component that is not finite
    /// for every value it stands for (poison, an infinity, or an
    /// enclosure reaching one), so the profile has no place in space.
    PlaneNotFinite,
    /// A loop has no vertex. One is enough: D1's full turn is one
    /// segment at one vertex.
    EmptyLoop {
        /// Index of the offending loop.
        loop_index: usize,
    },
    /// Consecutive vertices coincide at tolerance: a zero-length
    /// segment.
    DegenerateSegment(SegmentRef),
    /// An arc segment is within tolerance of a full circle (its
    /// half-span chord reaches the carrier diameter at tolerance): the
    /// complement gap is a sliver and span classification would not be
    /// honest there (the `Gate::ArcDiameterClearance` predicate — M2 PR 2
    /// review fix). Split the arc at another vertex, or close it as a
    /// full circle: one arc at one vertex (D1's full turn).
    NearFullArc(SegmentRef),
    /// An arc's radius, or an ellipse arc's longer semi-axis, is past what the
    /// kernel reads at this tolerance: no placement of the profile brings its
    /// carrier within the bound that a body's faces and edges are held to, so
    /// nothing would build from it.
    ArcPastRoundingReach {
        /// The offending segment.
        at: SegmentRef,
        /// How far past, and the ε that would read it where one would.
        past: PastReach,
    },
    /// A stored arc disagrees with its own vertices: one of the three
    /// consistency checks ([`ArcCheck`]) decided it definitely off. The
    /// stored form is redundant and validation verifies it rather than
    /// trusting it (D1).
    InconsistentArc {
        /// The offending segment.
        at: SegmentRef,
        /// The check that refused it.
        check: ArcCheck,
    },
    /// A consistency check read a stored arc off its vertices, but at a
    /// magnitude where `f64` rounding alone is past the band
    /// (`Gate::ArcCarrierResolution`), which is past the run's rounding
    /// reach: the reading is the scene's
    /// resolution, not a statement about the input, so the arc is
    /// refused as unreadable here rather than as inconsistent.
    ArcBelowSceneResolution {
        /// The segment.
        at: SegmentRef,
        /// The check whose difference could not be read.
        check: ArcCheck,
        /// What that check classified.
        margin: MarginDiag,
        /// What `Gate::ArcCarrierResolution` classified: the run's rounding
        /// reach (`geom_core::Tol::rounding_reach`), one length for every
        /// check, less the magnitude that the check was read at, meters
        /// (not positive here).
        headroom: MarginDiag,
    },
    /// A stored ellipse arc has no carrier, or disagrees with its own
    /// vertices ([`EllipseCheck`]): [`ProfileError::InconsistentArc`] of
    /// an ellipse.
    InconsistentEllipse {
        /// The offending segment.
        at: SegmentRef,
        /// The check that refused it.
        check: EllipseCheck,
    },
    /// [`ProfileError::ArcBelowSceneResolution`] of an ellipse arc
    /// (`Gate::EllipseCarrierResolution`). A landing's magnitude counts
    /// how many times faster the ellipse is at one vertex than at the
    /// other, which a vertex's rounding grows by.
    EllipseBelowSceneResolution {
        /// The segment.
        at: SegmentRef,
        /// The check whose difference could not be read.
        check: EllipseCheck,
        /// What that check classified.
        margin: MarginDiag,
        /// What `Gate::EllipseCarrierResolution` classified, read as
        /// [`ProfileError::ArcBelowSceneResolution`]'s `headroom` is.
        headroom: MarginDiag,
    },
    /// Whether two segments meet could not be decided: a reading of the
    /// kernel's planar curve-pair reader landed in the band or was
    /// poisoned. What it tells that [`Self::Escalated`] does not is whose
    /// reading it was: that one names the [`Gate`] of this crate that was
    /// undecided, and no gate is asked here, so `source` names the reader's
    /// own predicate.
    MeetingUndecided {
        /// One segment of the pair.
        first: SegmentRef,
        /// The other.
        second: SegmentRef,
        /// Whether the two are neighbours at a joint with no turn: a cusp, whose
        /// curves cannot be told apart beside it where they bend alike, or a smooth
        /// joint, whose curves come near each other again farther along.
        smooth: bool,
        /// The predicate-layer escalation.
        source: Indeterminate,
    },
    /// How two segments meet was not read to an answer, and no margin
    /// says how far it was. The refusal says nothing about the profile,
    /// which may be valid.
    MeetingUnread {
        /// One segment of the pair.
        first: SegmentRef,
        /// The other.
        second: SegmentRef,
        /// Why the reading gave no answer.
        why: PairUnread,
    },
    /// Whether a loop lies inside one that holds an ellipse arc is not
    /// read yet. The refusal says nothing about the profile, which may
    /// be valid.
    EllipseContainmentUnbuilt {
        /// The loop whose containment was asked.
        loop_index: usize,
        /// The loop holding the ellipse arc.
        against_loop: usize,
    },
    /// Two segments meet where they may not (any contact other than
    /// adjacent segments' shared vertex).
    NonSimple {
        /// One offending segment.
        first: SegmentRef,
        /// The other.
        second: SegmentRef,
        /// How they meet.
        kind: ContactKind,
    },
    /// Two segments touch tangentially without crossing, interior to
    /// both — semantically indeterminate for simplicity (an arbitrarily
    /// small perturbation flips the region's interior status), so it is
    /// refused as its own typed escalation.
    TangentialContact {
        /// One offending segment.
        first: SegmentRef,
        /// The other.
        second: SegmentRef,
    },
    /// A constructed tangent joint
    /// ([`ConstructedLoop::constructed_joints`]) is not a vertex index of
    /// its loop.
    TangentJointOutOfRange {
        /// Index of the offending loop.
        loop_index: usize,
        /// The constructed (out-of-range) joint index.
        joint: usize,
        /// The loop's vertex count.
        count: usize,
    },
    /// A one-segment loop (D1's full turn) has its vertex among its
    /// constructed tangent joints. Its vertex joins the carrier to
    /// itself, not two segments, so there is no joint to construct.
    TangentJointOnFullTurn {
        /// Index of the offending loop.
        loop_index: usize,
    },
    /// A joint a constructor made tangent is definitely not: a
    /// construction is verified, never trusted.
    TangencyContradicted {
        /// The segment arriving at the joint.
        first: SegmentRef,
        /// The segment leaving the joint.
        second: SegmentRef,
        /// The joint's vertex index (input chain).
        joint: usize,
    },
    /// A loop that meets itself nowhere and whose area reads exactly
    /// zero. A simple loop bounds a region, so this is one whose
    /// coordinates cannot state it: they are past the size whose rounding
    /// ε resolves ([`geom_core::tolerance::rounding_reach`]), where three
    /// corners decided apart from each other's segments can still be
    /// stored on one line.
    SliverLoop {
        /// Index of the offending loop.
        loop_index: usize,
    },
    /// The containment verdicts put a loop inside loops that do not nest
    /// one in another, two that are apart from each other for one. Loops
    /// that neither meet nor touch nest, so verdicts that say this
    /// contradict each other, and no region is made from them.
    NestingContradicted {
        /// Index of the offending loop.
        loop_index: usize,
    },
    /// Every candidate ray grazed while testing loop containment — a
    /// typed escalation (the deterministic retry list is exhausted;
    /// the profile sits adversarially on every candidate ray).
    RayCastingExhausted {
        /// The loop whose representative point was tested.
        loop_index: usize,
        /// The loop tested against.
        against_loop: usize,
    },
    /// A gate could not decide: the margin landed in the ambiguity
    /// band (a genuine sliver configuration) or was poisoned (NaN
    /// coordinates). Its subject and ending are the gate's.
    Escalated {
        /// Where in the profile the decision was being made.
        site: EscalationSite,
        /// The gate that escalated.
        gate: Gate,
        /// The predicate-layer escalation (name, margin diagnostic,
        /// band).
        source: Indeterminate,
    },
    /// A GUIDED validation could not reproduce, at this scalar, a
    /// discrete decision the structure record hands it. Unreachable
    /// for an unguided validation, which has no record to disagree
    /// with.
    Structure(crate::structure::StructureRefusal),
}

/// **Where in the profile a refusal is** ([`ProfileError::places`]):
/// the segments it names, and the loops it names whole. Indices are the
/// refused profile's own.
///
/// Interior (the pncad façade does not carry it): the document layer reads
/// it to light a failed profile's loops, and a modeller reads those loops.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ErrorPlaces {
    /// Each segment named, in the refusal's order.
    pub segments: Vec<SegmentRef>,
    /// Each loop named whole, in the refusal's order.
    pub loops: Vec<usize>,
}

impl ErrorPlaces {
    /// Every loop the refusal touches, ascending: the loops it names
    /// whole and the loops of the segments it names.
    #[must_use]
    pub fn loops_touched(&self) -> Vec<usize> {
        let mut out: Vec<usize> = (self.loops.iter().copied())
            .chain(self.segments.iter().map(|at| at.loop_index))
            .collect();
        out.sort_unstable();
        out.dedup();
        out
    }
}

impl ProfileError {
    /// **The places this refusal names** ([`ErrorPlaces`]): the one
    /// projection from a refusal to where it is, which every reader
    /// that marks or counts its place reads. A refusal of the whole
    /// profile (its band, its plane, its structure) names none.
    #[must_use]
    pub fn places(&self) -> ErrorPlaces {
        let segments = |at: &[&SegmentRef]| ErrorPlaces {
            segments: at.iter().map(|&&at| at).collect(),
            loops: Vec::new(),
        };
        let loops = |at: &[usize]| ErrorPlaces {
            segments: Vec::new(),
            loops: at.to_vec(),
        };
        match self {
            Self::DegenerateSegment(at)
            | Self::NearFullArc(at)
            | Self::ArcPastRoundingReach { at, .. }
            | Self::InconsistentArc { at, .. }
            | Self::ArcBelowSceneResolution { at, .. }
            | Self::InconsistentEllipse { at, .. }
            | Self::EllipseBelowSceneResolution { at, .. }
            | Self::Escalated {
                site: EscalationSite::Segment(at),
                ..
            } => segments(&[at]),
            Self::NonSimple { first, second, .. }
            | Self::TangentialContact { first, second }
            | Self::MeetingUndecided { first, second, .. }
            | Self::MeetingUnread { first, second, .. }
            | Self::TangencyContradicted { first, second, .. }
            | Self::Escalated {
                site: EscalationSite::SegmentPair(first, second),
                ..
            } => segments(&[first, second]),
            Self::EmptyLoop { loop_index }
            | Self::TangentJointOutOfRange { loop_index, .. }
            | Self::TangentJointOnFullTurn { loop_index }
            | Self::SliverLoop { loop_index }
            | Self::NestingContradicted { loop_index }
            | Self::Escalated {
                site: EscalationSite::Loop { loop_index },
                ..
            } => loops(&[*loop_index]),
            Self::RayCastingExhausted {
                loop_index,
                against_loop,
            }
            | Self::EllipseContainmentUnbuilt {
                loop_index,
                against_loop,
            } => loops(&[*loop_index, *against_loop]),
            Self::Band(_) | Self::PlaneNotFinite | Self::Structure(_) => ErrorPlaces::default(),
        }
    }

    /// The same refusal, each loop it names at `at` of its index: of
    /// loops validated apart from their profile's others, `at` where
    /// each is among them all.
    fn renumbered(mut self, at: impl Fn(usize) -> usize) -> Self {
        let seg = |s: &mut SegmentRef| s.loop_index = at(s.loop_index);
        match &mut self {
            Self::DegenerateSegment(s)
            | Self::NearFullArc(s)
            | Self::ArcPastRoundingReach { at: s, .. }
            | Self::InconsistentArc { at: s, .. }
            | Self::ArcBelowSceneResolution { at: s, .. }
            | Self::InconsistentEllipse { at: s, .. }
            | Self::EllipseBelowSceneResolution { at: s, .. }
            | Self::Escalated {
                site: EscalationSite::Segment(s),
                ..
            } => seg(s),
            Self::NonSimple { first, second, .. }
            | Self::TangentialContact { first, second }
            | Self::MeetingUndecided { first, second, .. }
            | Self::MeetingUnread { first, second, .. }
            | Self::TangencyContradicted { first, second, .. }
            | Self::Escalated {
                site: EscalationSite::SegmentPair(first, second),
                ..
            } => {
                seg(first);
                seg(second);
            }
            Self::EmptyLoop { loop_index }
            | Self::TangentJointOutOfRange { loop_index, .. }
            | Self::TangentJointOnFullTurn { loop_index }
            | Self::SliverLoop { loop_index }
            | Self::NestingContradicted { loop_index }
            | Self::Escalated {
                site: EscalationSite::Loop { loop_index },
                ..
            } => *loop_index = at(*loop_index),
            Self::RayCastingExhausted {
                loop_index,
                against_loop,
            }
            | Self::EllipseContainmentUnbuilt {
                loop_index,
                against_loop,
            } => {
                *loop_index = at(*loop_index);
                *against_loop = at(*against_loop);
            }
            // A guided validation's, which names loops of its record: a
            // profile with a loop missing is guided by none.
            Self::Band(_) | Self::PlaneNotFinite | Self::Structure(_) => {}
        }
        self
    }
}

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Band(e) => write!(f, "profile validation could not form a band: {e}"),
            Self::PlaneNotFinite => f.write_str(
                "the profile's sketch plane is not finite, so the profile has no place in \
                 space. Recourse: give the plane finite values",
            ),
            Self::EmptyLoop { loop_index } => write!(
                f,
                "loop {loop_index} has no vertex; a closed loop needs at least one \
                 (a full circle is one arc at one vertex)"
            ),
            Self::DegenerateSegment(s) => write!(
                f,
                "{s} is degenerate: consecutive vertices coincide at tolerance"
            ),
            Self::NearFullArc(s) => write!(
                f,
                "{s} is within tolerance of a full circle — split the arc at another \
                 vertex, or write the full circle as one arc at one vertex"
            ),
            Self::ArcPastRoundingReach { at, past } => {
                write!(f, "{at} cannot be read: {past}. {}", past.recourse())
            }
            Self::ArcBelowSceneResolution {
                at,
                check,
                margin,
                headroom,
            } => write!(
                f,
                "{at} stores an arc whose {check} reads {margin} off its vertices, a difference \
                 this scene's magnitude cannot resolve (the largest magnitude that the tolerance \
                 reads, less the one it was read at: {headroom}). Recourse: {ARC_SCENE_RESOLUTION_RECOURSE}"
            ),
            Self::InconsistentArc { at, check } => write!(
                f,
                "{at} stores an arc that disagrees with its vertices: {check} — author the \
                 arc through the path lattice, which stores a carrier consistent with its ends"
            ),
            Self::InconsistentEllipse { at, check } => write!(
                f,
                "{at} stores an ellipse arc that is not one: {check}. Recourse: store a \
                 centre, semi-axes and a sweep that agree with its two vertices"
            ),
            Self::EllipseBelowSceneResolution {
                at,
                check,
                margin,
                headroom,
            } => write!(
                f,
                "{at} stores an ellipse arc whose {} reads {margin} off its vertices, a \
                 difference too fine to resolve at this scene's magnitude (the largest \
                 that resolves it, less the one it was read at: {headroom}). Recourse: {ELLIPSE_SCENE_RESOLUTION_RECOURSE}",
                match check {
                    EllipseCheck::Landing => "sweep",
                    EllipseCheck::SemiAxis | EllipseCheck::OnCarrier | EllipseCheck::SweepRange =>
                        "carrier",
                }
            ),
            Self::MeetingUndecided {
                first,
                second,
                smooth,
                source,
            } => {
                let asked = format_args!("whether {first} and {second} meet");
                if *smooth {
                    let said = source.undecided(asked, SMOOTH_JOINT_ENDING);
                    return said.fmt(f);
                }
                let said = source.undecided(asked, MEET_ENDING.end(source));
                write!(f, "{said}{}", corner_recourse(*first, *second))
            }
            Self::MeetingUnread { first, second, why } => write!(
                f,
                "how {first} and {second} meet was not read, which says nothing about the \
                 profile: {}. {}{}",
                why.sentence(),
                why.recourse(),
                if why.is_defect() {
                    ""
                } else {
                    corner_recourse(*first, *second)
                }
            ),
            Self::EllipseContainmentUnbuilt {
                loop_index,
                against_loop,
            } => write!(
                f,
                "loop {against_loop} holds an ellipse arc, and the kernel does not yet read \
                 whether loop {loop_index} lies inside such a loop, so a valid profile refuses \
                 here too. Recourse: keep a loop with an ellipse arc alone in its profile"
            ),
            Self::NonSimple {
                first,
                second,
                kind,
            } => write!(
                f,
                "profile is not simple: {kind} between {first} and {second}{}",
                match kind {
                    ContactKind::Crossing => corner_recourse(*first, *second),
                    ContactKind::Touch | ContactKind::Overlap => "",
                }
            ),
            Self::TangentialContact { first, second } => write!(
                f,
                "tangential contact between {first} and {second}: touching without \
                 crossing is semantically indeterminate — {COINCIDENCE_RECOURSE}"
            ),
            Self::TangentJointOutOfRange {
                loop_index,
                joint,
                count,
            } => write!(
                f,
                "loop {loop_index} has a constructed tangent joint at vertex {joint}, but \
                 the loop has only {count} vertices. {KERNEL_DEFECT_ENDING}"
            ),
            Self::TangentJointOnFullTurn { loop_index } => write!(
                f,
                "loop {loop_index} is one full-turn arc with a constructed tangent joint at \
                 its vertex, which joins the arc to itself rather than two segments. \
                 {KERNEL_DEFECT_ENDING}"
            ),
            Self::TangencyContradicted {
                first,
                second,
                joint,
            } => write!(
                f,
                "joint {joint} between {first} and {second} was constructed tangent, but \
                 the carriers definitely meet transversally — author the corner sharp or \
                 make the tangency exact (a path's \"fillet corner\" (`fillet`) computes it); a \
                 constructed tangency is verified, never trusted"
            ),
            Self::SliverLoop { loop_index } => write!(
                f,
                "loop {loop_index} encloses no area that its coordinates can state. \
                 Recourse: draw it nearer the origin or smaller"
            ),
            Self::NestingContradicted { loop_index } => write!(
                f,
                "loop {loop_index} reads as inside loops that do not nest one in another, \
                 so it bounds no one region. \
                 Recourse: draw it nearer the origin or larger"
            ),
            Self::RayCastingExhausted {
                loop_index,
                against_loop,
            } => write!(
                f,
                "containment of loop {loop_index} in loop {against_loop}: every \
                 candidate ray grazed — escalating rather than guessing"
            ),
            Self::Escalated { site, gate, source } => {
                write!(
                    f,
                    "{}",
                    source.undecided(
                        format_args!("{site}, {}", gate.subject()),
                        gate.kind().end(source)
                    )
                )?;
                // The near-tangency site note: the levers ride the
                // ending; this adds only the mechanics of the construct
                // lever where the segment pair is the caller's own.
                let near_tangency = matches!(site, EscalationSite::SegmentPair(_, _))
                    && matches!(
                        gate,
                        Gate::CarrierLineCircle
                            | Gate::CarrierCirclesExternal
                            | Gate::CarrierCirclesInternal
                            | Gate::CarrierCirclesChord
                    );
                if near_tangency {
                    f.write_str(
                        " — near-tangency: a path's \"fillet corner\" (`fillet`) computes and \
                         constructs an exact tangency (a constructed tangency is verified)",
                    )?;
                }
                Ok(())
            }
            Self::Structure(r) => write!(f, "{r}"),
        }
    }
}

impl ProfileError {
    /// An escalation at `site`.
    pub(crate) fn escalated(site: EscalationSite, e: Escalation) -> Self {
        let (gate, source) = (e.decision(), e.erased());
        Self::Escalated { site, gate, source }
    }
}

impl std::error::Error for ProfileError {}

/// What a loop bounds, assigned by the containment forest
/// ([`crate::LoopCanonical::role`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopRole {
    /// A region's outer boundary (canonicalized counterclockwise in
    /// sketch coordinates).
    Outer,
    /// A hole in a region (canonicalized clockwise).
    Hole,
}

impl core::fmt::Display for LoopRole {
    /// The role as a prose noun — the one spelling a user-facing
    /// message uses, so a rendered role never leans on `Debug`.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::Outer => "outer",
            Self::Hole => "hole",
        })
    }
}

/// A validated segment's classified carrier, with the unit directions
/// the segment records, exposed read-only for sweeps (a sweep lowers
/// `Arc` to a circle carrier and `Line` to a line carrier, and refuses
/// `Ellipse`, whose walls none builds yet).
///
/// **A direction lives in the arm of its kind**: a line holds its
/// director beside its length ([`Stride`]), an arc its two radials, an
/// ellipse arc its two phases, so a line with radials or an arc
/// with a director cannot be written. Each is a [`UnitVec2`]: the one
/// the segment's construction made, carried, or for a segment that
/// recorded none (a table's, or an arc read as a line) decided once, at
/// validation, from its vertices. The sweep's traversal carries them.
///
/// An arc's turn is one of two senses, so an arc that turns neither way
/// cannot be written: the classifier reads a stored arc whose
/// straightness is `Zero` as a line, and refuses a full turn whose sense
/// is `Zero`, before an arc exists.
///
/// ```
/// use geom_core::{Arc2, ArcSweep, Point2, UnitVec2};
/// use profile::SegmentKind;
///
/// let _ = SegmentKind::Arc {
///     arc: Arc2 { centre: Point2::new(0.0, 0.0), radius: 1.0, sweep: -1.0 },
///     turn: ArcSweep::Cw,
///     radials: [UnitVec2::exact_x(), UnitVec2::exact_x()],
/// };
/// ```
///
/// ```compile_fail
/// use geom_core::{Arc2, Point2, Sign, UnitVec2};
/// use profile::SegmentKind;
///
/// let _ = SegmentKind::Arc {
///     arc: Arc2 { centre: Point2::new(0.0, 0.0), radius: 1.0, sweep: -1.0 },
///     turn: Sign::Zero,
///     radials: [UnitVec2::exact_x(), UnitVec2::exact_x()],
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub enum SegmentKind<T: Real> {
    /// A straight segment on its chord.
    Line {
        /// The unit director, start to end, and the signed length along
        /// it, minted together ([`Stride`]): the start plus the length
        /// along the director is the end.
        stride: Stride<T>,
    },
    /// A circular arc.
    Arc {
        /// The carrier (sketch coordinates) and the signed sweep Δθ from
        /// the segment's start to its end, positive counterclockwise.
        arc: Arc2<T>,
        /// Which way the arc winds about its centre: the sense the
        /// classifier decided off its sweep, one sense for the whole
        /// value at every scalar. At `f64` it is the sweep's sign, at
        /// `Dual` its value's; at an enclosure scalar (`Interval`) it is
        /// the sign of every point of the box, because a sagitta that
        /// straddles zero reads `Zero` and the segment is a line; at
        /// `Sym` it is the sense its value channel decided, so the same
        /// for every value the form stands for within that box.
        turn: ArcSweep,
        /// The unit radials, centre to vertex, at the start and at the
        /// end.
        radials: [UnitVec2<T>; 2],
    },
    /// An ellipse arc.
    Ellipse {
        /// The carrier (sketch coordinates) and the signed sweep in the
        /// eccentric anomaly.
        ellipse: Ellipse2<T>,
        /// Which way the arc winds about its centre, read per scalar as
        /// an arc's `turn` is.
        turn: ArcSweep,
        /// The phases ([`Ellipse2::phase_at`]) of the start and of the
        /// end: `(cos E, sin E)` of the vertex's eccentric anomaly. An
        /// ellipse's radials do not turn with its sweep and its phases
        /// do, so these are what an arc's radials are to it: the vertex
        /// ([`Ellipse2::on_phase`]), the tangent ([`Ellipse2::heading`])
        /// and the carrier's start are read off one with no root of the
        /// anomaly.
        phases: [UnitVec2<T>; 2],
    },
}

/// One segment of a validated loop, in canonical traversal order.
#[derive(Debug, Clone, Copy)]
pub struct ValidatedSegment<T: Real> {
    /// Start point.
    pub start: Point2<T>,
    /// End point.
    pub end: Point2<T>,
    /// The classified carrier and the directions it records — the
    /// decision sweeps consume.
    pub kind: SegmentKind<T>,
}

#[cfg(any(test, feature = "test-support"))]
impl ValidatedSegment<f64> {
    /// The `f64` segment embedded at `U`: the endpoints and an arc's
    /// carrier and sweep through `from_f64`, each recorded direction
    /// crossing as the witness does ([`UnitVec2::lifted`]), and the
    /// classification and turn carried. See
    /// [`ValidatedProfile::lift_onto`].
    fn lift<U: geom_core::PlaneUnitTarget>(self) -> ValidatedSegment<U> {
        let kind = match self.kind {
            SegmentKind::Line { stride } => SegmentKind::Line {
                stride: stride.lifted(),
            },
            SegmentKind::Arc { arc, turn, radials } => SegmentKind::Arc {
                arc: arc.fixture_at(geom_core::test_support::fixture::<U>),
                turn,
                radials: radials.map(UnitVec2::lifted),
            },
            SegmentKind::Ellipse {
                ellipse,
                turn,
                phases,
            } => SegmentKind::Ellipse {
                ellipse: Ellipse2 {
                    centre: ellipse.centre.map(geom_core::test_support::fixture::<U>),
                    principal: ellipse.principal.lifted(),
                    semi_u: geom_core::test_support::fixture(ellipse.semi_u),
                    semi_v: geom_core::test_support::fixture(ellipse.semi_v),
                    sweep: geom_core::test_support::fixture(ellipse.sweep),
                },
                turn,
                phases: phases.map(UnitVec2::lifted),
            },
        };
        ValidatedSegment {
            start: self.start.map(geom_core::test_support::fixture::<U>),
            end: self.end.map(geom_core::test_support::fixture::<U>),
            kind,
        }
    }
}

/// **Whether a loop is D1's full turn**: one segment at one vertex, a
/// closed carrier as one edge. The one home of the question, asked of
/// a loop's segments in any form — the stored table's
/// ([`crate::ProfileLoop::segments`], where validation then asks that
/// the one segment be an arc), a validated loop's, or anything a
/// builder holds one per segment. A loop of n ≥ 2 segments joins them
/// at n joints; a full turn has no joint, as its vertex joins its
/// carrier to itself.
#[must_use]
pub fn is_full_turn<S>(segments: &[S]) -> bool {
    segments.len() == 1
}

/// A canonicalized loop: chain and classified segments — read-only.
/// What it bounds is where it stands in its [`ValidatedRegion`].
#[derive(Debug, Clone)]
pub struct ValidatedLoop<T: Real> {
    vertices: Vec<Point2<T>>,
    segments: Vec<ValidatedSegment<T>>,
    tangent_joints: Vec<usize>,
    cusp_joints: Vec<usize>,
    decided_joints: Vec<DecidedJoint>,
}

/// **A tangent joint no constructor made**: validation decided it from
/// its carriers' values, and records it for the `unproven-coincidence`
/// lint (D1, D10). It holds at the current values; whether it holds
/// across the family is the coincidence door's question, not this
/// crate's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecidedJoint {
    /// The joint, as a canonical vertex index: the junction between
    /// canonical segment (joint − 1 mod n) and segment joint.
    pub joint: usize,
    /// What the carriers do there.
    pub carriers: JointCarriers,
    /// Whether the heading reverses there (a cusp); never on one
    /// carrier, whose retrace the simplicity pass refuses first.
    pub reverses: bool,
    /// The Zero margin the joint was decided on.
    pub margin: MarginDiag,
}

/// What a decided tangent joint's two carriers do at it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JointCarriers {
    /// Two distinct carriers in first-order contact.
    Tangent,
    /// One carrier continuing through the joint.
    Same,
}

impl<T: Real> ValidatedLoop<T> {
    /// The canonical vertices, verbatim (see [`ValidatedProfile`] for
    /// the canonical-form rules).
    pub fn vertices(&self) -> &[Point2<T>] {
        &self.vertices
    }

    /// The classified segments, segment k running from vertex k to
    /// vertex k+1 (mod n).
    pub fn segments(&self) -> &[ValidatedSegment<T>] {
        &self.segments
    }

    /// Whether this loop is D1's full turn ([`is_full_turn`]).
    #[must_use]
    pub fn is_full_turn(&self) -> bool {
        is_full_turn(&self.segments)
    }

    /// **The tangent joints**, derived here and never stored, as
    /// **canonical** vertex indices: joint v is the junction between
    /// segment (v − 1 mod n) and segment v. Every joint whose two
    /// segments leave it along one line: each a constructor made
    /// (verified — validation refuses otherwise), and each validation
    /// decided Zero from its carriers ([`Self::decided_joints`]).
    /// Sorted ascending, deduplicated.
    pub fn tangent_joints(&self) -> &[usize] {
        &self.tangent_joints
    }

    /// **The tangent joints no constructor made**, each decided Zero
    /// from its carriers' values ([`DecidedJoint`]), ascending by
    /// joint: the subset of [`Self::tangent_joints`] that is a
    /// coincidence recorded rather than a construction verified.
    pub fn decided_joints(&self) -> &[DecidedJoint] {
        &self.decided_joints
    }

    /// **The tangent joints that are CUSPS**: the subset of
    /// [`Self::tangent_joints`], canonical and ascending, at which the
    /// leaving segment departs along the arriving one's heading
    /// REVERSED — the `.cusp()` door's joint, or a raw-authored joint
    /// of the same shape. The rest of the tangent joints continue the
    /// heading (a smooth, G1 joint).
    ///
    /// Validation decides which, once per tangent joint between
    /// distinct carriers, with the question the path door asks of the
    /// same junction (`Gate::PathJunctionSide`); one carrier continuing
    /// never reverses. A swept wall pair meeting at a cusp
    /// joint subtends material wedge 0 (2π on a hole loop).
    pub fn cusp_joints(&self) -> &[usize] {
        &self.cusp_joints
    }

    /// **Which segment is the fillet at corner k?** — every arc
    /// segment TANGENT at both of its junctions, in
    /// CANONICAL segment order.
    ///
    /// **Authored order is not always preserved, and entry `k` is not
    /// always the k-th fillet you wrote.** Validation canonicalizes: it
    /// keeps the authored start, but it REVERSES a loop wound the wrong
    /// way for its role — so a hole authored with fillets `[r1, r2]`
    /// answers `[r2, r1]`. Correlate by
    /// [`BlendArc::segment`] (a canonical index, which is the only
    /// index this layer has) or by the arc data itself, which is
    /// self-identifying; do not index by authoring position.
    ///
    /// A corner fillet leaves exactly this shape behind: an arc that
    /// CONTINUES both legs' headings, with both junctions tangent. A
    /// tangent joint that reverses the heading is a cusp, not a
    /// continuation, so an arc with a cusp at either end (an arbelos's
    /// small arcs) is not listed. So the answer is STRUCTURAL — it reads
    /// [`ValidatedLoop::tangent_joints`] less
    /// [`ValidatedLoop::cusp_joints`], decides nothing, and compares no
    /// floats. That is what makes it
    /// a replacement for the alternative every caller wrote instead:
    /// scanning the segments for "the arc whose radius equals R",
    /// which finds the wrong arc as soon as two blends share a radius,
    /// and silently finds nothing when the stored radius drifts an
    /// ulp.
    ///
    /// **What it reports, exactly.** Any tangent-continuous arc
    /// answers, not only arcs an author reached through fillet sugar —
    /// a full circle lowered as two tangent semicircles presents the
    /// same shape and is listed too. This is a read of the loop's
    /// structure, not a verdict about intent, and the docs say so
    /// rather than the answer guessing.
    ///
    /// ```
    /// use geom_core::{Point2, Tol};
    /// use profile::{ArcSweep, Center, ConstructedProfile, Open, SegmentKind, SketchPlane, Start};
    ///
    /// let tol = Tol::witness();
    /// // The tour rocker's eye slot: two R = 1 lobes meeting tip to
    /// // tip, the TOP tip filleted at R = 1/4, the bottom left sharp.
    /// let tip = 0.75f64.sqrt();
    /// let eye = Open
    ///     .arc_fillet_arc(
    ///         Center {
    ///             c: Point2::new(-0.5, 0.0),
    ///             winding: ArcSweep::Ccw,
    ///             p: Point2::new(0.0, -tip),
    ///         },
    ///         0.25,
    ///         Center {
    ///             c: Point2::new(0.5, 0.0),
    ///             winding: ArcSweep::Ccw,
    ///             p: Start,
    ///         },
    ///         tol,
    ///     )
    ///     .expect("the near candidate resolves the tip");
    /// let slot = ConstructedProfile::new(SketchPlane::xy(), vec![eye.into()])
    ///     .validate(tol)
    ///     .expect("the eye slot validates");
    ///
    /// // One filleted corner, found by structure — no radius scan.
    /// let blends = slot.regions()[0].outer().blend_arcs();
    /// assert_eq!(blends.len(), 1);
    /// let arc = blends[0].arc;
    /// assert!((arc.radius - 0.25).abs() < 1e-12);
    /// assert!(arc.centre.x.abs() < 1e-12);
    /// ```
    #[must_use]
    pub fn blend_arcs(&self) -> Vec<BlendArc<T>> {
        let n = self.segments.len();
        let tangent_at = |v: usize| {
            self.tangent_joints.binary_search(&v).is_ok()
                && self.cusp_joints.binary_search(&v).is_err()
        };
        (0..n)
            .filter(|&j| tangent_at(j) && tangent_at((j + 1) % n))
            .filter_map(|j| match self.segments[j].kind {
                SegmentKind::Arc { arc, turn, radials } => Some(BlendArc {
                    segment: j,
                    arc,
                    turn,
                    radials,
                }),
                SegmentKind::Line { .. } | SegmentKind::Ellipse { .. } => None,
            })
            .collect()
    }
}

#[cfg(any(test, feature = "test-support"))]
impl ValidatedLoop<f64> {
    /// The `f64` loop embedded at `U`: each vertex through
    /// [`Point2::map`], the segments in place, the joint sets carried. See
    /// [`ValidatedProfile::lift_onto`].
    fn lift<U: geom_core::PlaneUnitTarget>(self) -> ValidatedLoop<U> {
        ValidatedLoop {
            vertices: self
                .vertices
                .into_iter()
                .map(|v| v.map(geom_core::test_support::fixture::<U>))
                .collect(),
            segments: self.segments.into_iter().map(|s| s.lift()).collect(),
            tangent_joints: self.tangent_joints,
            cusp_joints: self.cusp_joints,
            decided_joints: self.decided_joints,
        }
    }
}

/// One blend arc of a validated loop: which canonical segment it is,
/// and the fields of its [`SegmentKind::Arc`].
#[derive(Clone, Copy, Debug)]
pub struct BlendArc<T: Real> {
    /// The canonical segment index within the loop (segment `j` runs
    /// from vertex `j` to vertex `j + 1 mod n`).
    pub segment: usize,
    /// The carrier and the signed sweep from the segment's start to
    /// its end.
    pub arc: Arc2<T>,
    /// Which way the arc winds about its centre, read per scalar as
    /// [`SegmentKind::Arc`]'s `turn` is.
    pub turn: ArcSweep,
    /// The unit radials, centre to vertex, at the start and at the end.
    pub radials: [UnitVec2<T>; 2],
}

/// A validated, canonicalized profile — the only thing sweeps accept.
///
/// A profile with no loops validates: it is the empty region, and
/// every sweep refuses it at its own door.
///
/// # Canonical form (deterministic, D9-load-bearing)
///
/// - **Regions**: one [`ValidatedRegion`] per loop that an even number
///   of the others contain, in the input order of those loops. Each
///   holds that loop as its outer boundary, and as its holes the loops
///   directly inside it, in input order. A loop directly inside a hole
///   is an island: the outer boundary of a region of its own.
/// - **Traversal**: outer loops run counterclockwise, holes run
///   clockwise, *in sketch coordinates* (reversal negates sweeps — the
///   involution of the crate docs).
/// - **Starting vertex**: each loop starts at its AUTHORED vertex 0.
///   Reversal keeps vertex 0 in place ([`ProfileLoop::reversed`]), so
///   canonical vertex `k` is the author's vertex `k` counted along the
///   canonical traversal.
///
/// The canonical form is invariant under the input's traversal
/// direction (under test, byte-level) and follows its starting vertex:
/// a loop authored from another vertex is the same point set with a
/// different canonical start. That is deliberate. Where a loop starts
/// is information a consumer can need and no per-loop rule can
/// recover — a loft matched in order joins vertex `k` of every section,
/// so the authored start is what says which vertices join — and a
/// geometric start (the lexicographic minimum, say) jumps to another
/// vertex when a vertex moves. Stated honestly, the direction
/// invariance is *decision* invariance: the output values are exact
/// reindexings of the input, but the predicate margins deciding them
/// are computed in traversal-dependent order (e.g. `Gate::LoopOrientation`
/// anchors its shoelace at the chain's first vertex), so a margin
/// within an ulp of a band edge could in principle classify
/// differently across directions — a measure-zero configuration,
/// stated rather than hidden. It is **not** invariant under reordering
/// the input's loop *list*: regions and holes keep input order, and D9
/// recipes replay that order — see the crate docs. The order lists
/// them and decides nothing: which loops make a region is the
/// containment forest's answer, the same in any order.
///
/// **Its mints**, the one list of them: [`Profile::validate`],
/// [`Profile::validate_recording`] and [`Profile::validate_guided`] from
/// a raw profile; [`ConstructedProfile`]'s three validations from a
/// replayed one; [`ValidatedProfile::value_channel`] from one at
/// another scalar; and [`ValidatedProfile::on_plane`] from one at the
/// same scalar. Nothing else mints one in a shipped build; a fixture
/// lifts an `f64` one (`lift_onto`, behind `test-support`).
#[derive(Debug, Clone)]
pub struct ValidatedProfile<T: Real> {
    plane: crate::SketchPlane<T>,
    regions: Vec<ValidatedRegion<T>>,
}

/// **One region of material** in a [`ValidatedProfile`]: the area
/// inside one outer boundary and outside each of its holes. The type
/// says which loop is the outer one.
#[derive(Debug, Clone)]
pub struct ValidatedRegion<T: Real> {
    outer: ValidatedLoop<T>,
    holes: Vec<ValidatedLoop<T>>,
}

impl<T: Real> ValidatedRegion<T> {
    /// The outer boundary, counterclockwise in sketch coordinates.
    pub fn outer(&self) -> &ValidatedLoop<T> {
        &self.outer
    }

    /// The holes, each clockwise in sketch coordinates, in input order.
    pub fn holes(&self) -> &[ValidatedLoop<T>] {
        &self.holes
    }

    /// The region's whole boundary: the outer loop, then its holes.
    pub fn loops(&self) -> impl Iterator<Item = &ValidatedLoop<T>> {
        core::iter::once(&self.outer).chain(&self.holes)
    }
}

impl<T: Real> ValidatedProfile<T> {
    /// The sketch plane, passed through from the input (validation is
    /// 2-D; the plane is conventional data).
    pub fn plane(&self) -> &crate::SketchPlane<T> {
        &self.plane
    }

    /// **The same canonical form on `plane`**, at the same scalar:
    /// validation is 2-D and reads nothing of the plane
    /// ([`ValidatedProfile::plane`]), so every decision it made holds on
    /// any plane. Nothing is computed, and no scalar is crossed.
    #[must_use]
    pub fn on_plane(self, plane: crate::SketchPlane<T>) -> Self {
        Self { plane, ..self }
    }

    /// The regions of material, in the input order of their outer
    /// loops.
    pub fn regions(&self) -> &[ValidatedRegion<T>] {
        &self.regions
    }

    /// Every canonicalized loop, region by region and each region's
    /// outer loop first. **Canonical loop `k`** is the `k`-th of these:
    /// the number a sweep's per-loop records and refusals count by.
    pub fn loops(&self) -> impl Iterator<Item = &ValidatedLoop<T>> {
        self.regions.iter().flat_map(ValidatedRegion::loops)
    }

    /// **Which canonical loops bound each region**, in
    /// [`Self::regions`]' order, by the numbers [`Self::loops`] counts.
    #[must_use]
    pub fn region_loops(&self) -> Vec<RegionLoops> {
        let mut next = 0;
        self.regions
            .iter()
            .map(|r| {
                let outer = next;
                next += 1 + r.holes.len();
                RegionLoops {
                    outer,
                    holes: (outer + 1..next).collect(),
                }
            })
            .collect()
    }
}

/// Where a canonical form holds a value with no single point (poison,
/// or an enclosure wider than a point): [`ValidatedProfile::value_channel`]'s
/// refusal. Indices are the canonical form's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueNotAPoint {
    /// A component of the sketch plane's placement.
    Plane,
    /// Vertex `vertex` of canonical loop `loop_index`.
    Vertex {
        /// The canonical loop.
        loop_index: usize,
        /// The vertex.
        vertex: usize,
    },
    /// Segment `segment` of canonical loop `loop_index`: an endpoint,
    /// an arc's carrier or sweep, or an ellipse's principal direction.
    Segment {
        /// The canonical loop.
        loop_index: usize,
        /// The segment.
        segment: usize,
    },
}

impl fmt::Display for ValueNotAPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self {
            Self::Plane => "the sketch plane".to_owned(),
            Self::Vertex { loop_index, vertex } => format!("vertex {vertex} of loop {loop_index}"),
            Self::Segment {
                loop_index,
                segment,
            } => {
                format!("segment {segment} of loop {loop_index}")
            }
        };
        write!(
            f,
            "{what} of the profile holds a value with no single point, so the profile has no \
             f64 value channel"
        )
    }
}

impl std::error::Error for ValueNotAPoint {}

impl<T: geom_core::spline::SpanLocate> ValidatedProfile<T> {
    /// **This canonical form's value channel**: every stored scalar —
    /// the plane, each vertex, each segment's endpoints, each arc's
    /// carrier and sweep — read as its one `f64`
    /// ([`SpanLocate::point_value`](geom_core::spline::SpanLocate::point_value)),
    /// and everything else — the regions, the segment classifications
    /// and turns, the joint sets — carried. The decisions were made along
    /// this channel (C6), so they hold of it as they hold of the form.
    ///
    /// **A recorded direction is the one exception to "no single point
    /// refuses".** Where its components are points they are read as
    /// they are. Where they are not (validation's own mint of a quotient
    /// over points, or a verb's direction over a box), the channel's
    /// direction is minted again at the channel's own points by the one
    /// mint validation uses (`seg::mint_stride`, `seg::mint_radial`,
    /// `seg::mint_phase`), so it agrees with what the `f64` witness
    /// stores to that mint's rounding. An ellipse's principal direction
    /// is carrier data and not one of them: no vertex mints it, so it
    /// refuses as a scalar does.
    ///
    /// # Errors
    ///
    /// [`ValueNotAPoint`] naming the first stored scalar other than a
    /// direction with no single point (poison, or an enclosure wider
    /// than a point): a canonical form's values are validated ones, so
    /// there is no `f64` form to mint.
    pub fn value_channel(&self) -> Result<ValidatedProfile<f64>, ValueNotAPoint> {
        let point2 =
            |p: Point2<T>, site: ValueNotAPoint| match (p.x.point_value(), p.y.point_value()) {
                (Some(x), Some(y)) => Ok(Point2::new(x, y)),
                _ => Err(site),
            };
        let plane = self.plane.point_value().ok_or(ValueNotAPoint::Plane)?;
        let channel = |loop_index: usize, lp: &ValidatedLoop<T>| {
            let vertices = lp
                .vertices
                .iter()
                .enumerate()
                .map(|(vertex, p)| point2(*p, ValueNotAPoint::Vertex { loop_index, vertex }))
                .collect::<Result<Vec<_>, _>>()?;
            let segments = lp
                .segments
                .iter()
                .enumerate()
                .map(|(segment, s)| {
                    let site = ValueNotAPoint::Segment {
                        loop_index,
                        segment,
                    };
                    let (start, end) = (point2(s.start, site)?, point2(s.end, site)?);
                    // A direction is a point where its construction held
                    // one; one validation minted from points is their
                    // quotient's enclosure, and its channel is that mint
                    // at the channel's points, as validation at `f64`
                    // makes it.
                    let vec2 = |v: UnitVec2<T>, mint: UnitVec2<f64>| {
                        let point = v.value_channel();
                        if point.get().x.is_nan() || point.get().y.is_nan() {
                            mint
                        } else {
                            point
                        }
                    };
                    let kind = match s.kind {
                        SegmentKind::Line { stride } => {
                            let point = stride.value_channel();
                            let (d, l) = (point.director().get(), point.length());
                            SegmentKind::Line {
                                stride: if d.x.is_nan() || d.y.is_nan() || l.is_nan() {
                                    let Ok(mint) = seg::mint_stride(end - start);
                                    mint
                                } else {
                                    point
                                },
                            }
                        }
                        SegmentKind::Arc {
                            arc,
                            turn,
                            radials: [rs, re],
                        } => {
                            let arc = Arc2 {
                                centre: point2(arc.centre, site)?,
                                radius: arc.radius.point_value().ok_or(site)?,
                                sweep: arc.sweep.point_value().ok_or(site)?,
                            };
                            let Ok(at_start) = seg::mint_radial(arc, start);
                            let Ok(at_end) = seg::mint_radial(arc, end);
                            SegmentKind::Arc {
                                arc,
                                turn,
                                radials: [vec2(rs, at_start), vec2(re, at_end)],
                            }
                        }
                        SegmentKind::Ellipse {
                            ellipse,
                            turn,
                            phases: [ps, pe],
                        } => {
                            let ellipse = ellipse.value_channel();
                            let u = ellipse.principal.get();
                            if [ellipse.centre.x, ellipse.centre.y, u.x, u.y]
                                .into_iter()
                                .chain([ellipse.semi_u, ellipse.semi_v, ellipse.sweep])
                                .any(f64::is_nan)
                            {
                                return Err(site);
                            }
                            let Ok(at_start) = seg::mint_phase(ellipse, start);
                            let Ok(at_end) = seg::mint_phase(ellipse, end);
                            SegmentKind::Ellipse {
                                ellipse,
                                turn,
                                phases: [vec2(ps, at_start), vec2(pe, at_end)],
                            }
                        }
                    };
                    Ok(ValidatedSegment { start, end, kind })
                })
                .collect::<Result<Vec<_>, ValueNotAPoint>>()?;
            Ok(ValidatedLoop {
                vertices,
                segments,
                tangent_joints: lp.tangent_joints.clone(),
                cusp_joints: lp.cusp_joints.clone(),
                decided_joints: lp.decided_joints.clone(),
            })
        };
        let regions = self
            .regions
            .iter()
            .zip(self.region_loops())
            .map(|(r, at)| {
                Ok(ValidatedRegion {
                    outer: channel(at.outer, &r.outer)?,
                    holes: r
                        .holes
                        .iter()
                        .zip(at.holes)
                        .map(|(h, k)| channel(k, h))
                        .collect::<Result<_, _>>()?,
                })
            })
            .collect::<Result<_, ValueNotAPoint>>()?;
        Ok(ValidatedProfile { plane, regions })
    }
}

/// **The fixture door for a canonical form**: an `f64` one read as if a
/// validation at `U` had made it. It exists for the rows that need a
/// validated profile at a lane scalar holding exactly the `f64` form's
/// points and decisions. Absent from every shipped build: no
/// construction takes its sections' canonical form from `f64`.
#[cfg(any(test, feature = "test-support"))]
impl ValidatedProfile<f64> {
    /// The `f64` canonical form embedded at `U`, on `plane`: every
    /// stored scalar — each vertex's position, each segment's endpoints,
    /// each arc's carrier and sweep — through [`Real::from_f64`], and
    /// each recorded direction by the witness's own crossing
    /// ([`geom_core::UnitVec2::lifted`]: at `Interval` the enclosure of
    /// the unit it rounds, at `Dual<f64>` its numbers as a constant), at
    /// the scalars [`geom_core::PlaneUnitTarget`] admits; the
    /// plane taken as given once it is finite (validation is 2-D and
    /// decides nothing of it — [`ValidatedProfile::plane`]); everything
    /// else carried. No
    /// predicate runs and no verdict is logged. One of the mints
    /// [`ValidatedProfile`] lists.
    ///
    /// # What is carried, and on whose authority
    ///
    /// The canonical form is two kinds of fact. The COMBINATORIAL ones
    /// — loop order (region by region), the loop
    /// count, each loop's vertex count, segment `k` running from vertex
    /// `k` to `k + 1 mod n`, the tangent-joint set as sorted canonical
    /// vertex indices — are index structure; the lift maps no index,
    /// so they hold at `U` by construction. The DECIDED ones — each
    /// loop's role, its traversal sense (outer counterclockwise, holes
    /// clockwise), its start at the authored vertex, each segment's
    /// `Line`/`Arc` classification and turn, each joint's verified
    /// tangency, the absence of contact — are the verdicts `validate`
    /// made at `f64`. They are carried AS THE `f64` DECISIONS, and that
    /// is the design of this door rather than a claim that a validation
    /// at `U` would agree: the door is for a fixture whose structure is
    /// the `f64` one by construction, while a profile elaborated at its
    /// own scalar re-verifies every decision there through
    /// [`ConstructedProfile::validate_guided`]. What a validation at `U`
    /// would say, for the record: at `Dual64` the value channel is bit
    /// for bit the `f64` computation, so every predicate would decide
    /// the same; at `Interval` every margin is an enclosure of the
    /// `f64` margin, so a predicate would decide the same or escalate
    /// as indeterminate — and that escalation is deliberately the
    /// guided validation's job, not re-consulted here. The one bit the two
    /// forms can differ in is a `Dual64` derivative channel: constants
    /// embed with `+0.0` where a negated constant's derivative at `U`
    /// would be `-0.0` — equal as numbers, read by no predicate.
    ///
    /// # Errors
    ///
    /// [`ProfileError::PlaneNotFinite`] for a `plane` with a component
    /// that is not finite, as [`Profile::validate`] refuses one.
    pub fn lift_onto<U: geom_core::PlaneUnitTarget>(
        self,
        plane: crate::SketchPlane<U>,
    ) -> Result<ValidatedProfile<U>, ProfileError> {
        if !plane.is_finite() {
            return Err(ProfileError::PlaneNotFinite);
        }
        Ok(ValidatedProfile {
            plane,
            regions: self
                .regions
                .into_iter()
                .map(|r| ValidatedRegion {
                    outer: r.outer.lift(),
                    holes: r.holes.into_iter().map(ValidatedLoop::lift).collect(),
                })
                .collect(),
        })
    }
}

/// The number of candidate rays for containment parity before
/// exhaustion escalates.
const N_RAYS: usize = 16;

/// Ray-direction schedule: ray `k` points along the angle
/// `RAY_BASE + k·RAY_STEP` radians ([`RAYS`]).
/// Arbitrary fixed constants (D9: documented, deterministic), chosen so
/// no candidate aligns with axis-parallel or 45° human-scale data (the
/// golden angle is as far from every low-order rational multiple of τ
/// as an angle gets); the retry sequence is the same for every
/// containment question.
#[cfg(test)]
const RAY_BASE: f64 = 0.5;
/// The golden angle ([`geom_core::GOLDEN_ANGLE`]).
#[cfg(test)]
const RAY_STEP: f64 = geom_core::GOLDEN_ANGLE;

/// **The candidate rays' directions**, `(cos, sin)` of the schedule's
/// angles, written out: a ray is scratch whose direction no formula has
/// to agree with, so each is a number the source fixes and enters as a
/// point at every scalar. `every_ray_of_the_table_is_its_schedule_angles`
/// holds the table to the angles.
pub(crate) const RAYS: [(geom_core::Lit, geom_core::Lit); N_RAYS] = {
    use geom_core::lit;
    [
        (lit!(0.8775825618903728), lit!(0.479425538604203)),
        (lit!(-0.9709493672304443), lit!(0.2392850314474345)),
        (lit!(0.5543131292807617), lit!(-0.8323082089628635)),
        (lit!(0.1534828667467691), lit!(0.9881513090692101)),
        (lit!(-0.7806601077953798), lit!(-0.6249558353171094)),
        (lit!(0.99778606894439), lit!(-0.06650534279665746)),
        (lit!(-0.6908126806440232), lit!(0.7230337753254814)),
        (lit!(0.02098147363313225), lit!(-0.9997798646523054)),
        (lit!(0.6598705092974407), lit!(0.7513793389224488)),
        (lit!(-0.9941174278683776), lit!(-0.1083076156526445)),
        (lit!(0.8061919956333807), lit!(-0.5916540088401895)),
        (lit!(-0.19480434680343645), lit!(0.9808421210707086)),
        (lit!(-0.5189066703389213), lit!(-0.8548308999315444)),
        (lit!(0.9600556054737684), lit!(0.2798092821876998)),
        (lit!(-0.8969235790630707), lit!(0.4421855869662551)),
        (lit!(0.36267146095768266), lit!(-0.9319170625151254)),
    ]
};

impl<T: StoresFoot> Profile<T> {
    /// Validates the profile and produces its canonical form — the gate
    /// everything downstream builds on (module docs: the checks, the
    /// predicate inventory; [`ValidatedProfile`]: the canonical-form
    /// rules).
    ///
    /// `tol` is the run's tolerance (normally
    /// `geom_core::Tolerance::get()`); the classification band (ε, K·ε)
    /// is built from it once at entry — the geom-core calling
    /// convention.
    ///
    /// # Errors
    ///
    /// [`ProfileError`] — closed, typed, actionable; every predicate
    /// escalation (in-band margin, poisoned coordinate) surfaces as
    /// [`ProfileError::Escalated`] with the named predicate's
    /// diagnostic, never a guess.
    ///
    /// A `Profile` is read as a table: whatever built its loops, their
    /// arcs' three consistency checks are decided here (D1). A profile
    /// of loops the path lattice constructed, kept as
    /// [`ConstructedLoop`]s, validates through
    /// [`ConstructedProfile::validate`] instead.
    pub fn validate(&self, tol: Tol) -> Result<ValidatedProfile<T>, ProfileError> {
        self.validate_with(
            tol,
            &mut CanonGuide::Recording(Vec::new()),
            Consistency::Decide,
        )
    }

    /// [`validate`](Self::validate) keeping the structure record it
    /// built: the containment forest, the roles, and every loop's
    /// reversal and segment shapes.
    ///
    /// Recording asks no predicate a different question, so this is
    /// [`validate`](Self::validate)'s canonical form bit for bit, plus
    /// the account of how it was reached.
    ///
    /// # Errors
    ///
    /// [`ProfileError`], exactly as [`validate`](Self::validate).
    pub fn validate_recording(
        &self,
        tol: Tol,
    ) -> Result<(ValidatedProfile<T>, CanonicalStructure), ProfileError> {
        recording_loops(self.plane, &self.loops, tol, Consistency::Decide)
    }

    /// **Guided validation** of a table:
    /// [`ConstructedProfile::validate_guided`]'s pass, consuming
    /// `structure`'s decisions at this scalar, except that a table's
    /// arcs were verified by nothing, so their three consistency checks
    /// are decided here, at this scalar, as [`validate`](Self::validate)
    /// decides them.
    ///
    /// # Errors
    ///
    /// [`ProfileError`], as [`ConstructedProfile::validate_guided`].
    pub fn validate_guided(
        &self,
        tol: Tol,
        structure: &CanonicalStructure,
    ) -> Result<ValidatedProfile<T>, ProfileError> {
        if structure.loops.len() != self.loops.len() {
            return Err(ProfileError::Structure(StructureRefusal::shape(
                structure.loops.len(),
                self.loops.len(),
            )));
        }
        self.validate_with(
            tol,
            &mut CanonGuide::Guided(structure.clone()),
            Consistency::Decide,
        )
    }

    fn validate_with(
        &self,
        tol: Tol,
        guide: &mut CanonGuide,
        consistency: Consistency,
    ) -> Result<ValidatedProfile<T>, ProfileError> {
        validate_loops(self.plane, &self.loops, tol, guide, consistency)
    }
}

/// A loop as validation reads it: its vertices, its segments as it
/// stores them ([`StoredSegment`]: a table's record no direction), and
/// the joints its constructors made tangent — none for a table.
trait LoopInput<T: Real> {
    /// How the loop stores a segment.
    type Stored: StoredSegment<T>;
    /// The vertices, in traversal order.
    fn vertices(&self) -> &[Point2<T>];
    /// The segments, segment `k` leaving vertex `k`.
    fn stored(&self) -> &[Self::Stored];
    /// The joints the loop's constructors made tangent.
    fn constructed_joints(&self) -> &[usize];
}

impl<T: Real> LoopInput<T> for ProfileLoop<T> {
    type Stored = Segment<T>;
    fn vertices(&self) -> &[Point2<T>] {
        &self.vertices
    }
    fn stored(&self) -> &[Segment<T>] {
        &self.segments
    }
    fn constructed_joints(&self) -> &[usize] {
        &[]
    }
}

impl<T: Real> LoopInput<T> for ConstructedLoop<T> {
    type Stored = ConstructedSegment<T>;
    fn vertices(&self) -> &[Point2<T>] {
        ConstructedLoop::vertices(self)
    }
    fn stored(&self) -> &[ConstructedSegment<T>] {
        ConstructedLoop::segments(self)
    }
    fn constructed_joints(&self) -> &[usize] {
        ConstructedLoop::constructed_joints(self)
    }
}

/// [`validate_loops`] keeping the structure record it built
/// ([`Profile::validate_recording`]).
fn recording_loops<T: StoresFoot, L: LoopInput<T>>(
    plane: SketchPlane<T>,
    loops_in: &[L],
    tol: Tol,
    consistency: Consistency,
) -> Result<(ValidatedProfile<T>, CanonicalStructure), ProfileError> {
    let mut guide = CanonGuide::Recording(Vec::new());
    let vp = validate_loops(plane, loops_in, tol, &mut guide, consistency)?;
    let CanonGuide::Recording(loops) = guide else {
        unreachable!("the guide was constructed Recording two lines above")
    };
    Ok((vp, CanonicalStructure { loops }))
}

/// The validation of `loops` on `plane` ([`Profile::validate`]'s body),
/// over either kind of loop (`LoopInput`): a table, or a
/// [`ConstructedLoop`] whose provenance its caller carries.
fn validate_loops<T: StoresFoot, L: LoopInput<T>>(
    plane: SketchPlane<T>,
    loops_in: &[L],
    tol: Tol,
    guide: &mut CanonGuide,
    consistency: Consistency,
) -> Result<ValidatedProfile<T>, ProfileError> {
    {
        let band = Band::linear(tol).map_err(ProfileError::Band)?;
        if !plane.is_finite() {
            return Err(ProfileError::PlaneNotFinite);
        }

        // No loops is the empty region: there is nothing to decide.
        if loops_in.is_empty() {
            return Ok(ValidatedProfile {
                plane,
                regions: Vec::new(),
            });
        }

        // 1 + 2: arity, then per-segment degeneracy + kind
        // classification.
        let mut loop_segs: Vec<Vec<Seg<T>>> = Vec::with_capacity(loops_in.len());
        for (li, input) in loops_in.iter().enumerate() {
            loop_segs.push(build_loop_segs(
                input.vertices(),
                input.stored(),
                li,
                consistency,
                band,
            )?);
            // Constructed joints must name vertices of their loop.
            // Checked after the loop's structural pass so
            // arity/degeneracy refusals keep their established
            // precedence.
            let constructed = input.constructed_joints();
            if let Some(&joint) = constructed.iter().find(|&&j| j >= input.vertices().len()) {
                return Err(ProfileError::TangentJointOutOfRange {
                    loop_index: li,
                    joint,
                    count: input.vertices().len(),
                });
            }
            if is_full_turn(input.stored()) && !constructed.is_empty() {
                return Err(ProfileError::TangentJointOnFullTurn { loop_index: li });
            }
        }

        // 2b: the joints of the legs as they were written, read once,
        // and off them the form of each nearly round ellipse arc. What
        // the joint pass refuses is held for step 3b.
        let mut input_joints: Vec<Result<JointVerdicts, ProfileError>> =
            Vec::with_capacity(loops_in.len());
        let mut rounded: Vec<Vec<Option<Round<T>>>> = Vec::with_capacity(loops_in.len());
        for (li, input) in loops_in.iter().enumerate() {
            let mut joints = judge_joints(input.constructed_joints(), &loop_segs[li], li, band);
            rounded.push(match &mut joints {
                Ok(joints) => round_legs(&mut loop_segs[li], joints, guide.loop_at(li), li, band)?,
                Err(_) => vec![None; loop_segs[li].len()],
            });
            input_joints.push(joints);
        }

        // 3: simplicity — every unordered segment pair, adjacency
        // discounted only at the shared vertex. Two that stand apart, an
        // ellipse arc among them, are not read. The spans are of the legs
        // as the joint pass left them, an ellipse arc made a circle's there
        // (`round_legs`).
        let lowered = Lowered::of(&loop_segs);
        for li in 0..loops_in.len() {
            for si in 0..loop_segs[li].len() {
                // Same-loop partners after si, then every segment of
                // later loops (deterministic order, first error wins).
                for sj in (si + 1)..loop_segs[li].len() {
                    let pair = [(li, si), (li, sj)];
                    let judge = || judge_pair(&lowered, pair, band);
                    lowered.ask(pair, band, judge).map_err(|mut refused| {
                        if let ProfileError::MeetingUndecided { smooth, .. } = &mut refused {
                            let n = loop_segs[li].len();
                            *smooth = input_joints[li]
                                .as_ref()
                                .is_ok_and(|joints| joints.joins_smoothly(n, si, sj));
                        }
                        refused
                    })?;
                }
                for (lj, later) in loop_segs.iter().enumerate().skip(li + 1) {
                    for sj in 0..later.len() {
                        let pair = [(li, si), (lj, sj)];
                        let judge = || judge_pair(&lowered, pair, band);
                        lowered.ask(pair, band, judge)?;
                    }
                }
            }
        }

        // 3b: the tangent joints, as `judge_joints` classified them
        // (INPUT indices; canonicalization remaps them): what it refused
        // is refused here, after simplicity, so a pair that meets away
        // from its joint is refused as a contact first.
        let input_joints = input_joints
            .into_iter()
            .collect::<Result<Vec<JointVerdicts>, _>>()?;

        // 3c: a loop of two or three segments, read across. After every
        // other reading of the loop against itself, so what those refuse
        // they name.
        for (li, segs) in loop_segs.iter().enumerate() {
            judge_opposite(segs, li, band)?;
        }

        // Representative point per loop: the lexicographic minimum
        // vertex (rotation/reversal invariant), the point containment
        // is decided from. PINNED under guidance
        // — see `validate_guided` for why `lex_min` is not a predicate
        // a lane scalar can be asked.
        let mut rep: Vec<Point2<T>> = Vec::with_capacity(loops_in.len());
        let mut rep_index: Vec<usize> = Vec::with_capacity(loops_in.len());
        for (li, input) in loops_in.iter().enumerate() {
            let vertices = input.vertices();
            let idx = match guide.loop_at(li) {
                Some(rec) => rec.representative,
                None => lex_min_index(vertices, li)?,
            };
            // A recorded index out of range describes another program.
            let Some(v) = vertices.get(idx) else {
                return Err(ProfileError::Structure(StructureRefusal::out_of_range(
                    idx,
                    vertices.len(),
                )));
            };
            rep.push(*v);
            rep_index.push(idx);
        }

        // 4: containment forest — RE-RUN under guidance, containment
        // being an ordinary decided predicate, and compared.
        let n = loops_in.len();
        let mut within: Vec<Vec<usize>> = vec![Vec::new(); n];
        for i in 0..n {
            for (j, other) in loop_segs.iter().enumerate() {
                if i == j {
                    continue;
                }
                let inside = point_in_loop(rep[i], other, band, i, j).map_err(|e| {
                    // Under guidance this ray parity IS a consumed
                    // decision, so an escalation names the pair rather
                    // than surfacing as a bare loop-site refusal.
                    // `RayCastingExhausted` is deliberately left alone:
                    // it is not an `Indeterminate` at all — no single
                    // predicate went unclassified — and it already
                    // names both loops in its own vocabulary.
                    match (guide.loop_at(i), &e) {
                        (Some(_), ProfileError::Escalated { gate, source, .. }) => {
                            ProfileError::Structure(StructureRefusal::indeterminate(
                                Decision::Containment {
                                    loop_: i,
                                    against: j,
                                },
                                *gate,
                                *source,
                            ))
                        }
                        _ => e,
                    }
                })?;
                if let Some(rec) = guide.loop_at(i)
                    && inside != rec.inside.contains(&j)
                {
                    return Err(ProfileError::Structure(StructureRefusal::flipped(
                        Decision::Containment {
                            loop_: i,
                            against: j,
                        },
                        // The recorded answer, read from the record
                        // rather than derived by negating this pass's.
                        // The two are equal here — a boolean that
                        // disagrees has exactly one other value — but
                        // `!found` is a restatement of the FINDING and
                        // this is supposed to report the RECORD; the
                        // difference stops being cosmetic the moment
                        // the decision grows a third outcome, and a
                        // reader cannot tell a derived value from a
                        // read one without being told.
                        DecisionValue::Inside(rec.inside.contains(&j)),
                        DecisionValue::Inside(inside),
                    )));
                }
                if inside {
                    within[i].push(j);
                }
            }
        }
        let nest =
            nest(&within).map_err(|loop_index| ProfileError::NestingContradicted { loop_index })?;

        // 5: canonicalize each loop, in input order, so what a loop
        // refuses is named before what a later one does; then assemble
        // the regions.
        let mut canonical: Vec<Option<ValidatedLoop<T>>> = Vec::with_capacity(n);
        for (li, input) in loops_in.iter().enumerate() {
            let role = role_at(within[li].len());
            let (validated, shapes) = canonicalize_loop(
                input.vertices(),
                input.stored(),
                &loop_segs[li],
                &input_joints[li],
                &rounded[li],
                role,
                li,
                consistency,
                band,
                guide.loop_at(li),
            )?;
            guide.record(LoopCanonical {
                inside: core::mem::take(&mut within[li]),
                representative: rep_index[li],
                reversed: shapes.reversed,
                segments: shapes.segments,
                tangent_joints: validated.tangent_joints.clone(),
                cusp_joints: validated.cusp_joints.clone(),
            });
            canonical.push(Some(validated));
        }
        let mut take = |li: usize| {
            canonical[li]
                .take()
                .unwrap_or_else(|| unreachable!("`nest` puts loop {li} in one region, once"))
        };
        let regions = nest
            .into_iter()
            .map(|r| ValidatedRegion {
                outer: take(r.outer),
                holes: r.holes.into_iter().map(&mut take).collect(),
            })
            .collect();
        Ok(ValidatedProfile { plane, regions })
    }
}

/// A profile whose loops the path lattice constructed
/// ([`ConstructedLoop`]: the builder's closing, or a replay's).
///
/// The type is the provenance. Its validations do not decide an arc's
/// three consistency checks, because D1 verifies a constructed arc at
/// its construction, at that scalar; a table's arcs have had no
/// construction, so a [`Profile`] of them cannot reach these doors and
/// goes through [`Profile::validate`], which decides the checks.
#[derive(Clone, Debug)]
pub struct ConstructedProfile<T: Real> {
    plane: SketchPlane<T>,
    loops: Vec<ConstructedLoop<T>>,
}

impl<T: Real> ConstructedProfile<T> {
    /// Builds the profile from a plane and loops the lattice
    /// constructed (under guidance, in the record's loop order).
    pub fn new(plane: SketchPlane<T>, loops: Vec<ConstructedLoop<T>>) -> Self {
        Self { plane, loops }
    }

    /// The plane.
    pub fn plane(&self) -> &SketchPlane<T> {
        &self.plane
    }

    /// The loops, keeping their provenance.
    pub fn loops(&self) -> &[ConstructedLoop<T>] {
        &self.loops
    }

    /// The plane and the loops, keeping their provenance.
    pub fn into_parts(self) -> (SketchPlane<T>, Vec<ConstructedLoop<T>>) {
        (self.plane, self.loops)
    }

    /// The profile, giving up the provenance: a `Profile` validates as
    /// a table.
    pub fn into_profile(self) -> Profile<T> {
        Profile::new(
            self.plane,
            self.loops
                .into_iter()
                .map(ConstructedLoop::into_loop)
                .collect(),
        )
    }
}

impl<T: StoresFoot> ConstructedProfile<T> {
    /// [`Profile::validate`] of loops the lattice constructed: the same
    /// checks, except an arc's three consistency checks, which its
    /// construction verified (D1) and which are not decided again
    /// ([`Consistency::ByConstruction`]).
    ///
    /// # Errors
    ///
    /// [`ProfileError`], as [`Profile::validate`].
    pub fn validate(&self, tol: Tol) -> Result<ValidatedProfile<T>, ProfileError> {
        validate_loops(
            self.plane,
            &self.loops,
            tol,
            &mut CanonGuide::Recording(Vec::new()),
            Consistency::ByConstruction,
        )
    }

    /// **What refuses these loops whatever their profile's others
    /// become**, of a profile whose others are not finished:
    /// [`validate`](Self::validate)'s refusal, its loops numbered as the
    /// profile's (`at` the place there of each of these, in order), or
    /// `None` where they pass. A refusal is of a loop alone, of two
    /// against each other, or of a loop and those around it whose
    /// verdicts contradict. Loops still to come change none of those, so
    /// none of them settles a refusal.
    #[must_use]
    pub fn wrong_among(&self, at: &[usize], tol: Tol) -> Option<ProfileError> {
        (self.validate(tol).err()).map(|refused| refused.renumbered(|i| at[i]))
    }

    /// [`Profile::validate_recording`] of loops the lattice constructed,
    /// deciding no consistency check ([`validate`](Self::validate)):
    /// the evaluator's f64 pass 1.
    ///
    /// # Errors
    ///
    /// [`ProfileError`], as [`Profile::validate`].
    pub fn validate_recording(
        &self,
        tol: Tol,
    ) -> Result<(ValidatedProfile<T>, CanonicalStructure), ProfileError> {
        recording_loops(self.plane, &self.loops, tol, Consistency::ByConstruction)
    }

    /// **Guided validation**: canonicalize at this scalar while
    /// CONSUMING `structure`'s decisions instead of remaking them.
    ///
    /// The pinned predicates are STRUCTURALLY ABSENT here, not merely
    /// expected to agree. `lex_min`'s ordering (the containment
    /// representative) runs against a band an ulp wide — total at `f64`
    /// by that band's design, and indeterminate at an interval scalar
    /// on essentially every input, because two enclosures of
    /// nearly-equal coordinates overlap. `Gate::LoopOrientation` is the same
    /// story at a sliver. Re-running either at a lane scalar would
    /// therefore refuse almost everything it was asked, so the
    /// representative, the start and the reversal are taken from the
    /// record, and what this pass verifies
    /// instead is the VALUE channel that hangs off them: the segments
    /// the recorded permutation produces, classified here, must have
    /// the recorded shapes, and the tangent joints must land where the
    /// record says.
    ///
    /// The containment forest is a different case and IS re-run: ray
    /// parity is an ordinary decided predicate, so a lane can honestly
    /// answer it, and the answers are compared against the record.
    ///
    /// An arc's three consistency checks are not decided at all
    /// ([`Consistency::ByConstruction`]): each arc was checked at its
    /// construction in the guided replay, at this scalar (D1). At an
    /// exact scalar the check is the exact witness of the endpoint
    /// identities its lowering registers, or the door's inline decision
    /// (a `Center` arc's `Gate::PathArcCenterEquidistant`); at a point
    /// scalar it is the door's read-back of the stored arc against what
    /// was authored (`seg::read_back_arc`).
    ///
    /// # Errors
    ///
    /// [`ProfileError`] — validation's own refusals as ever, plus
    /// [`ProfileError::Structure`] for a decision this scalar cannot
    /// reproduce.
    pub fn validate_guided(
        &self,
        tol: Tol,
        structure: &CanonicalStructure,
    ) -> Result<ValidatedProfile<T>, ProfileError> {
        if structure.loops.len() != self.loops.len() {
            return Err(ProfileError::Structure(StructureRefusal::shape(
                structure.loops.len(),
                self.loops.len(),
            )));
        }
        validate_loops(
            self.plane,
            &self.loops,
            tol,
            &mut CanonGuide::Guided(structure.clone()),
            Consistency::ByConstruction,
        )
    }
}

/// **The predicates a guided validation does not run**: the
/// containment representative's lexicographic order and each loop's
/// orientation, which guidance takes from the record rather than asking
/// a lane scalar (`lex_min_index`, `Gate::LoopOrientation`). Each is decided
/// at that site and nowhere else, so where the guided pass decides what
/// the recording one did, its log is the recording's less these.
pub const PINNED_UNDER_GUIDANCE: [geom_core::Predicate; 3] = [
    Gate::CanonicalOrderX.erased(),
    Gate::CanonicalOrderY.erased(),
    Gate::LoopOrientation.erased(),
];

/// How a validation treats its own discrete decisions: selecting
/// freely and writing them down, or consuming a prior pass's and
/// re-verifying what can be re-verified.
enum CanonGuide {
    /// Per-loop records so far.
    Recording(Vec<LoopCanonical>),
    /// A prior pass's decisions.
    Guided(CanonicalStructure),
}

impl CanonGuide {
    /// The decisions recorded for one input loop, or `None` when this
    /// pass is selecting freely.
    fn loop_at(&self, li: usize) -> Option<&LoopCanonical> {
        match self {
            Self::Recording(_) => None,
            Self::Guided(s) => s.loops.get(li),
        }
    }

    /// Writes one loop's decisions down (a no-op under guidance, where
    /// they came from the record).
    fn record(&mut self, rec: LoopCanonical) {
        if let Self::Recording(loops) = self {
            loops.push(rec);
        }
    }
}

/// Arity check + segment construction for one input loop. One vertex
/// is enough: D1's full turn is one segment at one vertex
/// ([`seg::build_loop_seg`]).
pub(crate) fn build_loop_segs<T: Decide, S: StoredSegment<T>>(
    vertices: &[Point2<T>],
    segments: &[S],
    loop_index: usize,
    consistency: Consistency,
    band: Band,
) -> Result<Vec<Seg<T>>, ProfileError> {
    let n = vertices.len();
    if n == 0 {
        return Err(ProfileError::EmptyLoop { loop_index });
    }
    let mut segs = Vec::with_capacity(n);
    for k in 0..n {
        let at = SegmentRef {
            loop_index,
            segment_index: k,
        };
        let refuse = |issue| {
            seg_refusal(issue, at, |source| {
                ProfileError::escalated(EscalationSite::Segment(at), source)
            })
        };
        segs.push(
            build_loop_seg(vertices, segments, k, consistency, band)
                .map_err(refuse)?
                .seg,
        );
    }
    Ok(segs)
}

/// The refusal of the segment at `at` for `issue`, with `escalated`
/// naming where an escalation is reported — the one map from a
/// segment's refusal to the profile's.
fn seg_refusal<T: Real>(
    issue: SegIssue<T>,
    at: SegmentRef,
    escalated: impl FnOnce(Escalation) -> ProfileError,
) -> ProfileError {
    match issue {
        SegIssue::Shape(ShapeIssue::Degenerate { .. } | ShapeIssue::DegenerateTurn { .. }) => {
            ProfileError::DegenerateSegment(at)
        }
        SegIssue::Shape(ShapeIssue::NearFull { .. }) => ProfileError::NearFullArc(at),
        SegIssue::Shape(ShapeIssue::Escalated(source)) => escalated(source),
        SegIssue::Shape(ShapeIssue::PastRoundingReach(past)) => {
            ProfileError::ArcPastRoundingReach { at, past }
        }
        SegIssue::Inconsistent { check } => ProfileError::InconsistentArc { at, check },
        SegIssue::BelowSceneResolution {
            check,
            margin,
            headroom,
        } => ProfileError::ArcBelowSceneResolution {
            at,
            check,
            margin,
            headroom,
        },
        SegIssue::InconsistentEllipse { check } => ProfileError::InconsistentEllipse { at, check },
        SegIssue::EllipseBelowSceneResolution {
            check,
            margin,
            headroom,
        } => ProfileError::EllipseBelowSceneResolution {
            at,
            check,
            margin,
            headroom,
        },
    }
}

/// The ends of segments `si < sj` of one `n`-segment loop that are a
/// vertex they share: consecutive mod `n`, and both vertices for a
/// two-vertex loop's pair.
pub(crate) fn shared_ends(n: usize, si: usize, sj: usize) -> &'static [seg::SharedEnds] {
    use seg::SharedEnds::{EndToStart, StartToEnd};
    match (sj == si + 1, si == 0 && sj == n - 1) {
        (true, true) => &[EndToStart, StartToEnd],
        (true, false) => &[EndToStart],
        (false, true) => &[StartToEnd],
        (false, false) => &[],
    }
}

/// **What one pair of segments answers**: whether they meet anywhere but
/// at a corner they share, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Meeting {
    /// Nowhere.
    Clear,
    /// At a point, as [`ContactKind::Crossing`].
    Crossing,
    /// At a point, as [`ContactKind::Touch`].
    Touch,
    /// At a point, their carriers tangent there
    /// ([`ProfileError::TangentialContact`]).
    Tangency,
    /// Along a length, as [`ContactKind::Overlap`].
    Overlap,
}

impl Answer for Meeting {
    /// `Gate::SegmentsMeet`, and `Gate::SegmentsMeetHow` beside it for a
    /// meeting at a point.
    fn says(self) -> Says {
        let (sign, how) = match self {
            Self::Clear => (Sign::Negative, None),
            Self::Overlap => (Sign::Zero, None),
            Self::Crossing => (Sign::Positive, Some(Sign::Positive)),
            Self::Tangency => (Sign::Positive, Some(Sign::Zero)),
            Self::Touch => (Sign::Positive, Some(Sign::Negative)),
        };
        Says {
            sign,
            beside: [how.map(|how| (Gate::SegmentsMeetHow.erased(), how)), None],
        }
    }
}

/// Judges one segment pair: classifies contacts and applies the
/// adjacency discount (adjacent segments may touch exactly at their
/// shared vertex/vertices; everything else is an error).
///
/// **One question a pair** (`Gate::SegmentsMeet`), and the record holds its
/// answer alone ([`Meeting`]). Which reading settles a pair follows from
/// where its spans and carriers lie: it turns over a box as two walls draw
/// level, with nothing meeting, and `f64` stops at a screen that a box
/// reads past.
///
/// **The pass does not ask it of every pair, and does not keep every answer**
/// (`crate::meeting::Lowered::ask`): with an ellipse arc among the two, one that their
/// boxes part is clear unasked, and one found clear leaves nothing on the record, so
/// that the two are recorded alike.
///
/// **A box that answers [`Meeting::Clear`] of two lines or circular arcs,
/// with nothing left undecided, answers so at every member.** It is clear by a screen, which holds of the
/// real segments at each member; by one segment's ends to one side of the
/// other, which each member reads too unless a screen of its own shows it
/// clear first; or by readings that are all definite, which each member
/// takes alike. A box that answers a meeting names one that is there, but
/// its kind may not be every member's: two lines a few bands long on one
/// line may overlap along the one and touch along the other, and a member
/// may read the other. Both refuse.
///
/// **Inside the session box**, neither order of the two segments reads clear
/// what the other reads a meeting: every carrier here is one that the kernel
/// reads at this tolerance (`seg::length_within_reach`), so it rounds apart by
/// less than the band. A profile may lie past the box, and there this promises
/// nothing (the geom-core README, "Float rounding"). At the band's
/// very edge the two orders may name the kind of a meeting differently, and
/// one may leave undecided what the other answers, as over a box.
pub(crate) fn judge_pair<T: StoresFoot>(
    lowered: &Lowered<'_, T>,
    pair @ [(li, si), (lj, sj)]: [(usize, usize); 2],
    band: Band,
) -> Result<(), ProfileError> {
    let first = SegmentRef {
        loop_index: li,
        segment_index: si,
    };
    let second = SegmentRef {
        loop_index: lj,
        segment_index: sj,
    };
    let ends = if li == lj {
        shared_ends(lowered.loops()[li].len(), si, sj)
    } else {
        &[]
    };
    let read = ask_of_several(
        Gate::SegmentsMeet,
        || meeting(lowered, pair, ends, band).map(Answered::<Meeting, ()>::bare),
        PairRefusal::ended,
        PairRefusal::softened,
    );
    let non_simple = |kind| {
        Err(ProfileError::NonSimple {
            first,
            second,
            kind,
        })
    };
    match read {
        Ok(read) => match read.answer {
            Meeting::Clear => Ok(()),
            Meeting::Crossing => non_simple(ContactKind::Crossing),
            Meeting::Touch => non_simple(ContactKind::Touch),
            Meeting::Overlap => non_simple(ContactKind::Overlap),
            Meeting::Tangency => Err(ProfileError::TangentialContact { first, second }),
        },
        Err(PairRefusal::Escalated { gate, source }) => Err(ProfileError::Escalated {
            site: EscalationSite::SegmentPair(first, second),
            gate,
            source,
        }),
        Err(PairRefusal::Undecided(source)) => Err(ProfileError::MeetingUndecided {
            first,
            second,
            smooth: false,
            source,
        }),
        Err(PairRefusal::Unread(why)) => Err(ProfileError::MeetingUnread { first, second, why }),
    }
}

/// [`judge_pair`]'s readings: how the pair meets away from a corner it
/// shares (`ends`). Where it meets in several places, a crossing names it
/// before a tangency and that before a touch, so the answer does not follow
/// from which segment is named first.
///
/// **Which reader a pair goes to is by its kinds**: the planar reader
/// ([`crate::meeting`]) where one is an ellipse arc, and `seg`'s closed
/// forms for lines and circular arcs ([`seg::Closed`]). *Not yet* one
/// reader: the pairs of the second move onto the first by
/// `work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md`.
/// Each says by its own rule that a contact is the shared corner's: the
/// planar reader by the names of the ends that meet, and the closed forms,
/// whose contacts carry no name, by the contact's distance from it
/// (`Gate::ContactAtSharedVertex`).
pub(crate) fn meeting<T: StoresFoot>(
    lowered: &Lowered<'_, T>,
    pair: [(usize, usize); 2],
    ends: &[seg::SharedEnds],
    band: Band,
) -> Result<Meeting, PairRefusal> {
    // Reviewer's probe: the switch, where a probe asks for it.
    #[cfg(test)]
    if crate::boxed_joint_fuzz::rev_k4_probes::SWITCH.get() {
        return crate::meeting::read(lowered.spans(pair)?, ends, band);
    }
    let [s1, s2] = pair.map(|(l, s)| &lowered.loops()[l][s]);
    let (Some(c1), Some(c2)) = (seg::Closed::of(s1), seg::Closed::of(s2)) else {
        return crate::meeting::read(lowered.spans(pair)?, ends, band);
    };
    let contacts = match seg::closed_contacts(c1, c2, ends, band).map_err(PairRefusal::from)? {
        PairOutcome::Overlap => return Ok(Meeting::Overlap),
        PairOutcome::Contacts(contacts) => contacts,
    };
    let any = |kind| contacts.iter().any(|c| c.kind == kind);
    if any(CKind::Crossing) {
        return Ok(Meeting::Crossing);
    }
    if any(CKind::Tangency) {
        return Ok(Meeting::Tangency);
    }
    let touches = contacts
        .iter()
        .filter(|c| c.kind == CKind::Touch)
        .map(|c| c.point);
    let corners: Vec<Point2<T>> = ends.iter().map(|e| e.point(s1)).collect();
    let past = touches_past_corners(touches, &corners, band).map_err(PairRefusal::from)?;
    Ok(if past { Meeting::Touch } else { Meeting::Clear })
}

/// Whether some touch is at none of the shared `corners`: any one is, past
/// a touch in band of its corner.
///
/// Each distance is a reading of its own, never the farthest touch's from
/// its nearest corner as one margin: a touch that is a corner by
/// construction reads zero whatever the box, and a `min` over the corners
/// would leave only its enclosure.
fn touches_past_corners<T: Decide>(
    touches: impl IntoIterator<Item = Point2<T>>,
    corners: &[Point2<T>],
    band: Band,
) -> Result<bool, Escalation> {
    // An `Escalation` wraps exactly one margin's refusal, so it stands by
    // that margin.
    let kept = |e: Escalation| Refusal::Margin(*e.source()).rung(e);
    let at_a_corner = |touch: Point2<T>| {
        // any-climb: pin — a_touch_at_one_corner_answers_past_the_other_in_band
        climb(Answering::Any, corners, |&corner| {
            match seg::coincident(Gate::ContactAtSharedVertex, touch, corner, band) {
                Ok(Sign::Zero) => Rung::Answers(()),
                Ok(Sign::Positive | Sign::Negative) => Rung::Passes,
                Err(e) => kept(e),
            }
        })
        .into_reading()
    };
    // any-climb: pin — a_touch_past_the_corners_answers_past_one_in_band
    climb(Answering::Any, touches, |touch| match at_a_corner(touch) {
        Ok(None) => Rung::Answers(()),
        Ok(Some(())) => Rung::Passes,
        Err(e) => kept(e),
    })
    .into_reading()
    .map(|past| past.is_some())
}

/// **The place opposite each segment of a loop of two or three**, read
/// against that segment.
///
/// A segment's far neighbour and its near one are its only partners
/// there, and the pair of two neighbours reads where they meet past
/// their joint, not how far they run within ε of each other from it
/// (`[topology.census]`). In a longer loop the far end of a neighbour is
/// an end of a segment that is no neighbour, whose pair reads it. Here
/// it is either the loop's third corner, which both neighbours share and
/// neither pair need read, or the corner the two arcs of a two-vertex
/// loop share. So the loop reads it: a third corner on the segment
/// opposite is a touch, and where there is none, two arcs whose middles
/// meet are an overlap ([`seg::arcs_lie_along`]).
///
/// **A loop that holds an ellipse arc needs none of it.** Each corner is an
/// end of a segment whose pair with the one opposite holds that arc, and the
/// planar reader reads every end of such a pair against the other segment,
/// and says where a joint's stretch runs to an end ([`meeting`]).
fn judge_opposite<T: Decide>(
    segs: &[Seg<T>],
    loop_index: usize,
    band: Band,
) -> Result<(), ProfileError> {
    let Some(closed) = segs.iter().map(seg::Closed::of).collect::<Option<Vec<_>>>() else {
        return Ok(());
    };
    let read = |si: usize, sj: usize, kind, met: Result<bool, Escalation>| {
        let at = |segment_index| SegmentRef {
            loop_index,
            segment_index,
        };
        let (first, second) = (at(si.min(sj)), at(si.max(sj)));
        match met {
            Ok(false) => Ok(()),
            Ok(true) => Err(ProfileError::NonSimple {
                first,
                second,
                kind,
            }),
            Err(source) => Err(ProfileError::escalated(
                EscalationSite::SegmentPair(first, second),
                source,
            )),
        }
    };
    match closed[..] {
        [out, back] => read(
            0,
            1,
            ContactKind::Overlap,
            seg::arcs_lie_along(&out, &back, band),
        ),
        [_, _, _] => (0..3).try_for_each(|si| {
            let leaving = (si + 2) % 3;
            let corner = seg::touches(closed[si], closed[leaving].a, band);
            read(si, leaving, ContactKind::Touch, corner)
        }),
        _ => Ok(()),
    }
}

/// **A table's tangent joints**, in its own vertex indices, ascending:
/// what validation derives for a loop no constructor built — every
/// joint its carriers' verdicts decide Zero. Only the per-segment and
/// joint passes run, so a loop that passes here may still refuse
/// [`Profile::validate`]'s other checks. A refusal names the loop as
/// `loop_index`.
pub(crate) fn table_tangent_joints<T: Decide>(
    lp: &ProfileLoop<T>,
    loop_index: usize,
    tol: Tol,
) -> Result<Vec<usize>, ProfileError> {
    let band = Band::linear(tol).map_err(ProfileError::Band)?;
    let segs = build_loop_segs(
        &lp.vertices,
        &lp.segments,
        loop_index,
        Consistency::Decide,
        band,
    )?;
    Ok(judge_joints(&[], &segs, loop_index, band)?.tangent)
}

/// One loop's joint verdicts, in INPUT indices, ascending
/// ([`judge_joints`]); canonicalization remaps them.
struct JointVerdicts {
    /// Every tangent joint, constructed or decided.
    tangent: Vec<usize>,
    /// The tangent joints that reverse the heading.
    cusps: Vec<usize>,
    /// The tangent joints no constructor made, each with its verdict.
    decided: Vec<DecidedJoint>,
}

impl JointVerdicts {
    /// Whether segments `si` and `sj` of a loop of `n` are neighbours at a
    /// joint with no turn. Joint `k` is where segment `k` starts.
    fn joins_smoothly(&self, n: usize, si: usize, sj: usize) -> bool {
        let joins = |&joint: &usize| {
            let before = (joint + n - 1) % n;
            (before, joint) == (si, sj) || (before, joint) == (sj, si)
        };
        self.tangent.iter().any(joins)
    }
}

/// The per-loop joint pass of D1's profile tangency: joint v is the
/// junction between segment (v − 1 mod n) (arriving) and segment v
/// (leaving) at vertex v. Each joint is classified by
/// [`seg::joint_tangency`] (module docs, step 4):
///
/// - `Transversal` and constructed ⇒
///   [`ProfileError::TangencyContradicted`] (a construction is
///   verified, never trusted);
/// - `Tangent` or `SameCarrier` ⇒ a **tangent joint**, constructed or
///   not: every zero-turn joint is a tangent joint (Ev, in-chat,
///   2026-09-02), identity being a fact about the carriers and
///   tangency a fact about the directions, which agree here. One no
///   constructor made is decided from values and recorded
///   ([`DecidedJoint`]);
/// - in-band / poisoned ⇒ [`ProfileError::Escalated`] at the pair site.
///
/// Every tangent joint between distinct carriers is then asked which
/// way it departs ([`seg::junction_reverses`], `Gate::PathJunctionSide` —
/// the question the path door asks of the same junction): the ones that
/// reverse the heading are the cusps.
fn judge_joints<T: Decide>(
    constructed: &[usize],
    segs: &[Seg<T>],
    loop_index: usize,
    band: Band,
) -> Result<JointVerdicts, ProfileError> {
    let n = segs.len();
    let mut verdicts = JointVerdicts {
        tangent: Vec::new(),
        cusps: Vec::new(),
        decided: Vec::new(),
    };
    if is_full_turn(segs) {
        // A full turn has no joint: its vertex is its carrier
        // continuing into itself, and a constructed joint there was
        // refused with the loop's segments.
        return Ok(verdicts);
    }
    for joint in 0..n {
        let prev = (joint + n - 1) % n;
        let first = SegmentRef {
            loop_index,
            segment_index: prev,
        };
        let second = SegmentRef {
            loop_index,
            segment_index: joint,
        };
        let escalated =
            |source| ProfileError::escalated(EscalationSite::SegmentPair(first, second), source);
        let reading = seg::joint_tangency(&segs[prev], &segs[joint], Gate::PathJunctionTurn, band)
            .map_err(escalated)?;
        let carriers = match reading.class {
            seg::JointClass::Transversal if constructed.contains(&joint) => {
                return Err(ProfileError::TangencyContradicted {
                    first,
                    second,
                    joint,
                });
            }
            seg::JointClass::Transversal => continue,
            seg::JointClass::Tangent => JointCarriers::Tangent,
            seg::JointClass::SameCarrier => JointCarriers::Same,
        };
        verdicts.tangent.push(joint);
        // One carrier continuing never reverses: that would retrace the
        // carrier, an overlap the simplicity pass has already refused.
        let (arriving, leaving) = (&segs[prev], &segs[joint]);
        let reverses = carriers == JointCarriers::Tangent
            && seg::junction_reverses(
                arriving.heading_at(arriving.b),
                leaving.heading_at(leaving.a),
                arriving.arm(arriving.b).min(leaving.arm(leaving.a)),
                band,
            )
            .map_err(escalated)?;
        if reverses {
            verdicts.cusps.push(joint);
        }
        if !constructed.contains(&joint) {
            verdicts.decided.push(DecidedJoint {
                joint,
                carriers,
                reverses,
                margin: reading.diag,
            });
        }
    }
    Ok(verdicts)
}

/// **The form of each ellipse arc of a loop** ([`crate::round_leg`]),
/// written into `segs` where it is a circle's arc: the arc each leg took.
/// Each choice reads the legs as they were written, so it does not depend
/// on the order they are asked in.
///
/// Undecided, the ellipse arc stays. A `recorded` loop's form is its
/// record's: an ellipse arc is kept with nothing asked, and a circle's arc
/// has to stand in over the whole box, or the replay refuses
/// ([`Decision::SegmentShape`]).
///
/// **What was asked is on the log where the circle's arc was taken, and only
/// there** (audit row F103). Its form rests on that answer, and a replay asks
/// it again. An ellipse arc's does not: it is exact at every ratio of its
/// semi-axes. So a choice made here and its replay log alike.
///
/// A joint between two arcs of one circle, where the form of one of them
/// is chosen here, is one carrier continuing, as it is between any two.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F103): what a kept ellipse arc's form was asked, which its replay does not ask; where the circle's arc is taken, spliced whole"
)]
fn round_legs<T: Decide>(
    segs: &mut [Seg<T>],
    joints: &mut JointVerdicts,
    recorded: Option<&LoopCanonical>,
    loop_index: usize,
    band: Band,
) -> Result<Vec<Option<Round<T>>>, ProfileError> {
    use crate::round_leg::{Meets, circle_for, joints_of};
    let n = segs.len();
    let meets = |j: usize| match (joints.tangent.contains(&j), joints.cusps.contains(&j)) {
        (false, _) => Meets::Corner,
        (true, false) => Meets::Smooth,
        (true, true) => Meets::Cusp,
    };
    let mut round: Vec<Option<Round<T>>> = Vec::with_capacity(n);
    for (k, leg) in segs.iter().enumerate() {
        let SegKind::Ellipse(ellipse) = &leg.kind else {
            round.push(None);
            continue;
        };
        let beside = if is_full_turn(segs) {
            Vec::new()
        } else {
            let Some(beside) = joints_of(k, n, true, |j| segs.get(j), meets) else {
                unreachable!("every leg of a loop is read before its joints")
            };
            beside
        };
        let Some(rec) = recorded else {
            let chosen = geom_core::k_stats::sealed(|| circle_for(leg, &beside, band));
            round.push(if matches!(chosen.look(), Ok(Some(_))) {
                chosen.splice().unwrap_or(None)
            } else {
                let _kept = chosen.dropped_under("F103");
                None
            });
            continue;
        };
        let canonical = if rec.reversed { n - 1 - k } else { k };
        let was = match rec.segments.get(canonical) {
            Some(&was @ SegmentShape::Arc { .. }) => was,
            _ => {
                round.push(None);
                continue;
            }
        };
        let site = Decision::SegmentShape {
            loop_: loop_index,
            segment: canonical,
        };
        round.push(match circle_for(leg, &beside, band) {
            Ok(Some(arc)) => Some(arc),
            Ok(None) => {
                let turn = if rec.reversed {
                    ellipse.turn.reversed()
                } else {
                    ellipse.turn
                };
                return Err(ProfileError::Structure(StructureRefusal::flipped(
                    site,
                    DecisionValue::Shape(was),
                    DecisionValue::Shape(SegmentShape::Ellipse { turn }),
                )));
            }
            Err(source) => {
                return Err(ProfileError::Structure(StructureRefusal::escalated(
                    site, source,
                )));
            }
        });
    }
    for (k, (leg, arc)) in segs.iter_mut().zip(&round).enumerate() {
        if let Some(arc) = arc {
            *leg = arc.stand_in(leg, band).map_err(|issue| {
                let at = SegmentRef {
                    loop_index,
                    segment_index: k,
                };
                seg_refusal(seg::SegIssue::Shape(issue), at, |source| {
                    ProfileError::escalated(EscalationSite::Segment(at), source)
                })
            })?;
        }
    }
    for joint in &mut joints.decided {
        let (before, after) = ((joint.joint + n - 1) % n, joint.joint);
        if (round[before].is_some() || round[after].is_some())
            && !joint.reverses
            && let (SegKind::Arc(g1), SegKind::Arc(g2)) = (&segs[before].kind, &segs[after].kind)
        {
            let [first, second] = [before, after].map(|segment_index| SegmentRef {
                loop_index,
                segment_index,
            });
            let (same, _) = seg::one_circle(g1, g2, band).map_err(|source| {
                ProfileError::escalated(EscalationSite::SegmentPair(first, second), source)
            })?;
            if same.sign != Sign::Positive {
                joint.carriers = JointCarriers::Same;
            }
        }
    }
    Ok(round)
}

/// Containment of point `p` in the loop with segments `segs`. A loop
/// whose segments are all arcs of one circle (**`Gate::CarrierCirclesIdentity`**
/// between each arc and the next, the question the simplicity pass
/// asked of each such pair) bounds that circle's disc, and `p` is inside
/// it where it stands nearer the centre than the radius
/// (**`Gate::CircleSide`**): decisions about the loops themselves, with no ray
/// chosen whose own carrier question can turn over a box while the
/// containment does not. Either undecided escalates, as a touch the
/// simplicity pass let through would. Every other loop is read by ray
/// parity, retrying grazing rays deterministically (module docs), and the
/// record holds that side alone (**`Gate::PointInLoop`**). A loop that
/// holds an ellipse arc refuses as unbuilt.
fn point_in_loop<T: Decide>(
    p: Point2<T>,
    segs: &[Seg<T>],
    band: Band,
    loop_index: usize,
    against_loop: usize,
) -> Result<bool, ProfileError> {
    let escalated = |e| ProfileError::escalated(EscalationSite::Loop { loop_index }, e);
    if let Some(disc) = one_circle(segs, band).map_err(escalated)? {
        match seg::circle_side(disc, p, band).map_err(escalated)? {
            Sign::Negative => return Ok(true),
            Sign::Positive => return Ok(false),
            Sign::Zero => {}
        }
    }
    // One question, its rays the attempts: which ray answers is on no
    // record, since a box sets a ray aside that its members read. A ray
    // answers from readings definite at every member, and every such ray
    // reads the one side.
    let read = read_in_turn_with(Gate::PointInLoop, RAYS, |(c, s), _| {
        let dir = Vec2::new(T::lit(c), T::lit(s));
        let crossings: Result<usize, seg::RayRefusal> = segs
            .iter()
            .map(|seg| seg::ray_crossings(p, dir, seg, band))
            .sum();
        match crossings {
            Ok(crossings) => Ok(Ok(Answered::<bool, ()>::bare(crossings % 2 == 1))),
            // An undecided reading is on the attempt's frame, which the
            // door reads the ending off; a decided graze says nothing at
            // any member.
            Err(seg::RayRefusal::Graze) => Ok(Err(Ended {
                ending: AttemptEnd::Unread,
                report: (),
            })),
            Err(seg::RayRefusal::EllipseUnbuilt) => Err(ProfileError::EllipseContainmentUnbuilt {
                loop_index,
                against_loop,
            }),
        }
    })?;
    match read {
        Ok(inside) => Ok(inside.answer),
        Err(_) => Err(ProfileError::RayCastingExhausted {
            loop_index,
            against_loop,
        }),
    }
}

/// The circle a loop of arcs lies on, where every arc and the next
/// decide one carrier; `None` for a loop with a line, or arcs on
/// circles that differ.
///
/// Only the open chain's pairs are asked: identity is transitive, so
/// arcs that each share the next one's carrier all lie on the first's,
/// and the wrap pair (last, first) would decide nothing new. Every pair
/// asked here is a joint step 4 (`judge_joints`) already asked the same
/// question of, at the same band, and a loop reaches containment only
/// where each of those answers was definite: the re-ask reproduces them
/// and cannot escalate. It is asked again rather than threaded through
/// because the joint verdicts keep no carrier class past step 4.
fn one_circle<T: Decide>(
    segs: &[Seg<T>],
    band: Band,
) -> Result<Option<&seg::ArcGeom<T>>, Escalation> {
    let Some(arcs) = segs
        .iter()
        .map(|s| match &s.kind {
            SegKind::Arc(g) => Some(g),
            SegKind::Line | SegKind::Ellipse(_) => None,
        })
        .collect::<Option<Vec<&seg::ArcGeom<T>>>>()
    else {
        return Ok(None);
    };
    for w in arcs.windows(2) {
        let identity = seg::carrier_pair(w[0], w[1]).pair().identity();
        // question-mark: not-a-search — each arc and the next must decide one carrier for the loop to be one circle, and step 4 (`judge_joints`) already decided each of these joints at this band
        if decide(Gate::CarrierCirclesIdentity, Margin::of(identity), band)? == Sign::Positive {
            return Ok(None);
        }
    }
    Ok(arcs.first().copied())
}

/// Compares two points in the canonical lexicographic order (least x,
/// then least y) through the exact-order band (module docs) — the
/// **`Gate::CanonicalOrderX`** / **`Gate::CanonicalOrderY`** predicates.
fn lex_less<T: Decide>(p: Point2<T>, q: Point2<T>) -> Result<bool, Escalation> {
    match prove(Gate::CanonicalOrderX, Margin::of(p.x - q.x))? {
        Sign::Negative => Ok(true),
        Sign::Positive => Ok(false),
        Sign::Zero => Ok(prove(Gate::CanonicalOrderY, Margin::of(p.y - q.y))? == Sign::Negative),
    }
}

/// The index of a chain's lexicographically minimal vertex — the
/// containment representative point.
///
/// **Not the decided argmin** (`argmin-folds.sh`, class lex-total):
/// the order is strict and total on what this fold reads, so
/// the fold's n − 1 reads find the minimum the door's every-pair read
/// would. Its band is `prove`'s hairline (the exact-order band, module
/// docs), not the tolerance band: a tie there is two coordinates at most
/// a minimum subnormal apart. Validation's simplicity pass runs first
/// and refuses two vertices of one loop that close (a contact), so no
/// two vertices tie in both x and y; every undecided read
/// escalates (`?`); and a strict total order's minimum is unique and the
/// same in every order of the vertices. What can depend on the vertices'
/// order is *which* undecided read refuses, since the fold reads n − 1
/// pairs and not all of them; no answer rests on that. The door would
/// read about n²/2 pairs, and abort on an undecided pair between two
/// vertices both beaten, a validation the kernel passes today.
fn lex_min_index<T: Decide>(
    vertices: &[Point2<T>],
    loop_index: usize,
) -> Result<usize, ProfileError> {
    // argmin-fold: lex-total — a strict total order on what the fold reads, so its n − 1 reads
    // find the door's minimum (the doc above)
    let mut best = 0;
    for i in 1..vertices.len() {
        if lex_less(vertices[i], vertices[best]).map_err(|source| {
            ProfileError::escalated(EscalationSite::Loop { loop_index }, source)
        })? {
            best = i;
        }
    }
    Ok(best)
}

/// Orients and re-derives one loop into its canonical form.
///
/// The canonical start is the AUTHORED start: reversing a chain keeps
/// its vertex 0 at position 0 ([`ProfileLoop::reversed`]), so the
/// oriented chain already starts where the author started it. A loop's
/// start is information no per-loop canonicalization can recover — a
/// loft's correspondence between sections is carried by it — so it is
/// kept rather than replaced by a geometric choice that jumps when a
/// vertex moves.
///
/// Orientation is the **`Gate::LoopOrientation`** predicate: the sign of the
/// loop's signed area ([`loop_orientation`]). Positive = the input chain
/// runs counterclockwise.
#[allow(clippy::too_many_arguments)] // one call site; the arguments are
// the loop's own validation results, not a configuration surface.
fn canonicalize_loop<T: Decide, S: StoredSegment<T>>(
    vertices: &[Point2<T>],
    stored: &[S],
    segs: &[Seg<T>],
    joints: &JointVerdicts,
    rounded: &[Option<Round<T>>],
    role: LoopRole,
    loop_index: usize,
    consistency: Consistency,
    band: Band,
    recorded: Option<&LoopCanonical>,
) -> Result<(ValidatedLoop<T>, LoopPermutation), ProfileError> {
    // The permutation is PINNED under guidance: `Gate::LoopOrientation` does
    // not run at all, because it is not a question a lane scalar can be
    // trusted to answer the f64 way. What the guided pass verifies is
    // the value channel the recorded permutation produces, below.
    let reversed = match recorded {
        Some(rec) => rec.reversed,
        None => {
            let orientation = loop_orientation(segs).map_err(|source| {
                ProfileError::escalated(EscalationSite::Loop { loop_index }, source)
            })?;
            let want_ccw = matches!(role, LoopRole::Outer);
            match orientation {
                Sign::Zero => return Err(ProfileError::SliverLoop { loop_index }),
                Sign::Positive => !want_ccw,
                Sign::Negative => want_ccw,
            }
        }
    };
    // The canonical start is the authored vertex 0, which `reversed()`
    // keeps in place: no rotation runs, so the oriented chain IS the
    // canonical one.
    let (vertices, chain) = if reversed {
        crate::retraced_chain(vertices, stored)
    } else {
        (vertices.to_vec(), stored.to_vec())
    };
    let n = vertices.len();
    // The joints `judge_joints` decided on the INPUT chain, carried to
    // the canonical one by the reindexing `reversed()` applies (joint
    // j ↦ (n − j) mod n). Whether a joint is tangent, and whether it
    // reverses its heading, are reversal-invariant — reversing the
    // chain negates both headings — so nothing is re-decided. Sorted:
    // canonical.
    let canonical = |j: usize| {
        if reversed {
            crate::structure::reversed_joint(j, n)
        } else {
            j
        }
    };
    let canonical_set = |input: &[usize]| {
        let mut set: Vec<usize> = input.iter().map(|&j| canonical(j)).collect();
        set.sort_unstable();
        set
    };
    let tangent_joints = canonical_set(&joints.tangent);
    let cusp_joints = canonical_set(&joints.cusps);
    let mut decided_joints: Vec<DecidedJoint> = joints
        .decided
        .iter()
        .map(|d| DecidedJoint {
            joint: canonical(d.joint),
            ..*d
        })
        .collect();
    decided_joints.sort_unstable_by_key(|d| d.joint);

    // Re-derive classified segments on the canonical chain. The
    // classifications are reversal/rotation-symmetric (distances are
    // symmetric, negation is exact), so this cannot fail for a chain
    // whose input just passed — mapped defensively all the same.
    let mut segments = Vec::with_capacity(n);
    let mut shapes = Vec::with_capacity(n);
    for k in 0..n {
        let c = build_loop_seg(&vertices, &chain, k, consistency, band);
        // The arc the input's leg took, turned round with the chain.
        let took = if reversed {
            rounded[n - 1 - k].map(Round::reversed)
        } else {
            rounded[k]
        };
        let c = match took {
            Some(arc) => c.and_then(|c| {
                Ok(seg::Classified {
                    seg: arc.stand_in(&c.seg, band)?,
                    stored: c.stored,
                })
            }),
            None => c,
        };
        let c = c.map_err(|issue| {
            let at = SegmentRef {
                loop_index,
                segment_index: k,
            };
            // The recorded shape is a consumed decision, so a guided
            // pass names the segment whose classification went
            // unconfirmed instead of the bare segment site.
            seg_refusal(issue, at, |source| match recorded {
                Some(_) => ProfileError::Structure(StructureRefusal::escalated(
                    Decision::SegmentShape {
                        loop_: loop_index,
                        segment: k,
                    },
                    source,
                )),
                None => ProfileError::escalated(EscalationSite::Segment(at), source),
            })
        })?;
        // The value-channel check the pinned permutation earns: the
        // segments the recorded rotation and reversal produce must
        // classify HERE the way they classified there. A line where an
        // arc was recorded, or an arc turning the other way, is a
        // structure the lane is watching change under it. Read off the
        // classification before the directions are minted, so a flipped
        // shape refuses without the mint's readings.
        let s = &c.seg;
        let shape = match &s.kind {
            seg::SegKind::Line => SegmentShape::Line,
            seg::SegKind::Arc(g) => SegmentShape::Arc { turn: g.turn },
            seg::SegKind::Ellipse(g) => SegmentShape::Ellipse { turn: g.turn },
        };
        if let Some(rec) = recorded
            && rec.segments.get(k) != Some(&shape)
        {
            let site = Decision::SegmentShape {
                loop_: loop_index,
                segment: k,
            };
            return Err(ProfileError::Structure(match rec.segments.get(k) {
                Some(&was) => StructureRefusal::flipped(
                    site,
                    DecisionValue::Shape(was),
                    DecisionValue::Shape(shape),
                ),
                None => StructureRefusal::shape(rec.segments.len(), n),
            }));
        }
        let kind = seg::validated_kind(&c).map_err(|unsigned| {
            ProfileError::escalated(
                EscalationSite::Segment(SegmentRef {
                    loop_index,
                    segment_index: k,
                }),
                unsigned.source,
            )
        })?;
        shapes.push(shape);
        segments.push(ValidatedSegment {
            start: s.a,
            end: s.b,
            kind,
        });
    }
    if let Some(rec) = recorded
        && rec.tangent_joints != tangent_joints
    {
        return Err(ProfileError::Structure(StructureRefusal::flipped(
            Decision::TangentJoints { loop_: loop_index },
            DecisionValue::Set(rec.tangent_joints.clone()),
            DecisionValue::Set(tangent_joints.clone()),
        )));
    }
    // The heading decision is re-run under guidance (an ordinary
    // decided predicate a lane can answer, like the containment
    // forest), so its answer is compared against the record.
    if let Some(rec) = recorded
        && rec.cusp_joints != cusp_joints
    {
        return Err(ProfileError::Structure(StructureRefusal::flipped(
            Decision::CuspJoints { loop_: loop_index },
            DecisionValue::Set(rec.cusp_joints.clone()),
            DecisionValue::Set(cusp_joints.clone()),
        )));
    }
    Ok((
        ValidatedLoop {
            vertices,
            segments,
            tangent_joints,
            cusp_joints,
            decided_joints,
        },
        LoopPermutation {
            reversed,
            segments: shapes,
        },
    ))
}

/// The permutation one canonicalization applied, and what it produced —
/// the part of a [`LoopCanonical`] only `canonicalize_loop` knows.
struct LoopPermutation {
    reversed: bool,
    segments: Vec<SegmentShape>,
}

/// **`Gate::LoopOrientation`**: which way round a loop runs, by the sign of
/// its arc-polygon area alone.
///
/// The loop is simple by now, but for a lobe within ε that a corner's own crossing
/// closes (`meeting::read`), so it bounds a region and its area has a sign however thin
/// the region is. A sign is no distance, so no
/// tolerance governs it (DESIGN `[tolerance.margins]`): it is read by
/// its enclosure ([`Band::enclosure_sign`]), and only an enclosure
/// holding zero is undecided. An area of exactly zero is one the
/// coordinates cannot state ([`ProfileError::SliverLoop`]).
///
/// Twice the area is the shoelace sum about the loop's first vertex plus
/// each arc's circular segment, `r²·(θ − sin θ)` for the sweep `θ`. Read
/// about a point of the loop, its terms are the size of the loop and not
/// of its distance from the origin.
fn loop_orientation<T: Decide>(segs: &[Seg<T>]) -> Result<Sign, Escalation> {
    let origin = segs[0].a;
    let mut twice_area = T::zero();
    for s in segs {
        twice_area = twice_area + (s.a - origin).perp_dot(s.b - origin);
        match &s.kind {
            SegKind::Line => {}
            SegKind::Arc(g) => {
                let theta = g.arc.sweep;
                // Circular-segment correction: (r²/2)(θ − sin θ),
                // doubled here since we accumulate 2A, the difference read
                // conditioned (`Real::less_sin`). `r²` is the tight
                // square, and here it is the tight square of something
                // already known nonnegative: a stored radius is positive
                // in value (`Arc2::radius`; a table's is decided so at
                // its door, `Gate::ArcRadius`), so at `Interval` the enclosure
                // has `lo >= 0` and the plain product's four-corner
                // minimum IS the tight square. The conversion changes no
                // bound at any instantiation — it is here so the file
                // spells a square the one way the rule names, not
                // because this site was wide.
                twice_area = twice_area + g.arc.radius.powi(2) * theta.less_sin();
            }
            // The unit circle's segment, its area scaled by the
            // stretch's determinant.
            SegKind::Ellipse(g) => {
                let e = &g.ellipse;
                twice_area = twice_area + e.semi_u * e.semi_v * e.sweep.less_sin();
            }
        }
    }
    decide(
        Gate::LoopOrientation,
        Margin::sign_of(twice_area),
        Band::enclosure_sign(),
    )
}

/// The candidate rays' directions as `f64`, `(cos, sin)`: what a test
/// that lays a vertex on a ray reads, so no test keeps a schedule of
/// its own.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn ray_directions() -> [(f64, f64); N_RAYS] {
    RAYS.map(|(c, s)| (c.get(), s.get()))
}

#[cfg(test)]
mod ray_table_tests {
    use super::{RAY_BASE, RAY_STEP, ray_directions};
    use geom_core::{Interval, Real};

    /// Each written direction lies in the enclosure of `(cos, sin)` of
    /// its schedule angle (`Interval::sin_cos` of the angle's point,
    /// the angle formed as the schedule writes it), so the table is the
    /// schedule's to the enclosure's width on every platform, whichever
    /// way a platform's own `sin_cos` rounds. Red if an entry is
    /// another angle's or is mistyped past that width.
    #[test]
    fn every_ray_of_the_table_is_its_schedule_angles() {
        for (k, (c, s)) in ray_directions().into_iter().enumerate() {
            #[allow(clippy::cast_precision_loss)] // k < 16
            let angle = RAY_BASE + (k as f64) * RAY_STEP;
            let (sin, cos) = Interval::from_f64(angle).sin_cos();
            assert!(
                geom_core::test_support::RawEnds::lo(cos) <= c
                    && c <= geom_core::test_support::RawEnds::hi(cos),
                "ray {k}: cos {c} outside [{}, {}]",
                geom_core::test_support::RawEnds::lo(cos),
                geom_core::test_support::RawEnds::hi(cos)
            );
            assert!(
                geom_core::test_support::RawEnds::lo(sin) <= s
                    && s <= geom_core::test_support::RawEnds::hi(sin),
                "ray {k}: sin {s} outside [{}, {}]",
                geom_core::test_support::RawEnds::lo(sin),
                geom_core::test_support::RawEnds::hi(sin)
            );
            // The enclosure is narrow enough to tell a mistyped digit.
            assert!(
                geom_core::test_support::RawEnds::hi(cos)
                    - geom_core::test_support::RawEnds::lo(cos)
                    < 1e-12,
                "ray {k}"
            );
        }
    }
}

#[cfg(test)]
mod ellipse_containment_tests {
    use super::{ProfileError, Segment, point_in_loop};
    use crate::seg::{Consistency, build_seg};
    use geom_core::{Band, Ellipse2, Point2, Tol, UnitVec2};

    /// Containment in a loop with an ellipse arc is refused as unbuilt,
    /// naming the loop asked about and the loop that holds the arc, each
    /// in its own place. Asked here of `point_in_loop` itself: the pair
    /// pass refuses such a profile before its containment.
    #[test]
    #[allow(clippy::panic)]
    fn the_refusal_names_the_loop_that_holds_the_arc() {
        let band = Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("band: {e}"));
        let ellipse = Ellipse2 {
            centre: Point2::new(0.0, 0.0),
            principal: UnitVec2::exact_x(),
            semi_u: 2.0,
            semi_v: 1.0,
            sweep: 1.5,
        };
        let a = Point2::new(2.0, 0.0);
        let segment = Segment::Ellipse(ellipse);
        let arc = build_seg(a, ellipse.landing(a), segment, Consistency::Decide, band)
            .unwrap_or_else(|e| panic!("a sound arc: {}", e.decision()));
        let got = point_in_loop(Point2::new(0.0, 0.0), &[arc], band, 3, 7);
        assert_eq!(
            got,
            Err(ProfileError::EllipseContainmentUnbuilt {
                loop_index: 3,
                against_loop: 7
            })
        );
    }
}

#[cfg(test)]
mod round_legs_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::{Consistency, build_loop_seg, judge_joints, round_legs};
    use crate::Segment;
    use core::f64::consts::FRAC_PI_4;
    use geom_core::{Band, Ellipse2, Point2, Tol, UnitVec2};

    /// Which vertices' leaving legs, by their places, take a circle's arc.
    fn round(chain: &[(Point2<f64>, Segment<f64>)], band: Band) -> Vec<bool> {
        let (vertices, stored): (Vec<_>, Vec<_>) = chain.iter().copied().unzip();
        let mut segs: Vec<_> = (0..chain.len())
            .map(
                |k| match build_loop_seg(&vertices, &stored, k, Consistency::Decide, band) {
                    Ok(c) => c.seg,
                    Err(_) => panic!("leg {k} is sound"),
                },
            )
            .collect();
        let mut joints = judge_joints(&[], &segs, 0, band).expect("each joint is decided");
        let took = round_legs(&mut segs, &mut joints, None, 0, band).expect("nothing is recorded");
        took.iter().map(Option::is_some).collect()
    }

    /// **Each leg's form is its own**: two nearly round legs in a row, bent
    /// opposite ways and the second turned at the joint they share, take the
    /// same forms wherever the loop starts and whichever way it runs. The
    /// joint is an eighth of a turn from the axes, where a leg `g` from round
    /// turns its tangent by `g`, and each leg reads the other's in both of
    /// its forms.
    ///
    /// Red where a leg is asked on a neighbour already changed, where the
    /// neighbour is read in one form alone, or where one of its two joints is
    /// left out.
    #[test]
    fn two_round_legs_in_a_row_choose_alike_from_any_start() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = Tol::witness().eps();
        for (gaps, turn, want) in [
            ([0.0, 0.0], 0.0, [true, true]),
            ([0.3, 0.3], 0.0, [true, true]),
            ([0.05, 0.05], 0.85, [true, true]),
            // The first's arc reads past 1 against the second as written, and
            // the second's at most 0.85 against the first either way.
            ([0.05, 0.3], 0.85, [false, true]),
            // Each reads past 1 against the other in one of its forms.
            ([0.3, 0.05], 0.85, [false, false]),
            ([0.3, 0.05], -0.85, [true, false]),
            ([0.3, -0.3], 0.85, [false, false]),
        ] {
            let leg = |gap: f64, turn: f64, sweep| Ellipse2 {
                centre: Point2::new(0.0, 0.0),
                principal: UnitVec2::of_angle(turn),
                semi_u: 1.0 + gap * eps,
                semi_v: 1.0,
                sweep,
            };
            let at = |leg: Ellipse2<f64>, phase: f64| leg.on_phase(UnitVec2::of_angle(phase));
            let first = leg(gaps[0], 0.0, FRAC_PI_4);
            let shared = at(first, FRAC_PI_4);
            let next = leg(gaps[1], turn * eps, -FRAC_PI_4);
            let next = Ellipse2 {
                centre: shared - (at(next, 5.0 * FRAC_PI_4) - next.centre),
                ..next
            };
            let start = at(first, 0.0);
            let line = |x, y| (Point2::new(x, y), Segment::Line);
            let chain = [
                (start, Segment::Ellipse(first)),
                (shared, Segment::Ellipse(next)),
                (at(next, 4.0 * FRAC_PI_4), Segment::Line),
                line(-3.0, 5.0),
                line(4.0, 5.0),
                line(4.0, -2.0),
                line(start.x, -2.0),
            ];
            let n = chain.len();
            // Leg `k` runs from vertex `k` to `k + 1`; backwards it leaves
            // vertex `k + 1`.
            let back: Vec<_> = (0..n)
                .map(|i| {
                    let k = n - 1 - i;
                    (
                        chain[(k + 1) % n].0,
                        crate::StoredSegment::retraced(chain[k].1),
                    )
                })
                .collect();
            for start in 0..n {
                let mut along = chain.to_vec();
                along.rotate_left(start);
                let mut against = back.clone();
                against.rotate_left(start);
                let (along, against) = (round(&along, band), round(&against, band));
                let what = format!("gaps {gaps:?}, turn {turn}, from {start}");
                let leg = |k: usize| (k + n - start) % n;
                assert_eq!([0, 1].map(|k| along[leg(k)]), want, "{what}");
                let leg = |k: usize| (n - 1 - k + n - start) % n;
                assert_eq!([0, 1].map(|k| against[leg(k)]), want, "{what}, backwards");
            }
        }
    }
}

/// **A pair's question** ([`judge_pair`]).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod pair_question_rows {
    use super::*;
    use geom_core::Interval;
    use geom_core::k_stats::Bracket;

    #[test]
    fn a_change_of_meeting_turns_a_verdict() {
        let all = [
            Meeting::Clear,
            Meeting::Crossing,
            Meeting::Touch,
            Meeting::Tangency,
            Meeting::Overlap,
        ];
        assert_eq!(geom_core::test_support::first_parting(&all), None);
    }

    /// The least admitted band: its bound on a radius is 1,002 m.
    fn least_band() -> Band {
        let eps = test_utils::least_eps();
        Band::new(eps, 10.0 * eps).unwrap()
    }

    fn seg<T: Decide>(a: (T, T), b: (T, T), kind: Segment<T>, band: Band) -> Seg<T> {
        let p = |(x, y)| Point2::new(x, y);
        let built = seg::build_seg(p(a), p(b), kind, seg::Consistency::ByConstruction, band);
        built.ok().unwrap()
    }

    /// The pair of a lone segment each, and what it leaves.
    fn judged<T: StoresFoot>(
        a: Seg<T>,
        b: Seg<T>,
        band: Band,
    ) -> (Result<(), ProfileError>, geom_core::k_stats::Recorded) {
        // What a span rests on is the pass's, and not the pair's.
        let loops = [vec![a], vec![b]];
        let lowered = Lowered::of(&loops);
        let bracket = Bracket::open();
        let got = judge_pair(&lowered, [(0, 0), (1, 0)], band);
        (got, bracket.finish())
    }

    /// **A pair one segment's sides settle leaves nothing of the other's.**
    /// `(1, 1)–(2, 2 + s)` stands 1 m above `(0, 0)–(2, 0)`, and its line
    /// passes the other's start within the box.
    ///
    /// Red with an undecided side on the record before the sides answer.
    #[test]
    fn a_pair_one_segment_settles_leaves_nothing_of_the_others_sides() {
        let band = Band::linear(Tol::witness()).unwrap();
        let k = Interval::from_f64;
        let floor = seg((k(0.0), k(0.0)), (k(2.0), k(0.0)), Segment::Line, band);
        let end = k(2.0) + Interval::from_bounds(-1e-3, 1e-3);
        let above = seg((k(1.0), k(1.0)), (k(2.0), end), Segment::Line, band);
        let (got, left) = judged(floor, above, band);
        assert!(
            got.is_ok() && left.escalations.is_empty(),
            "{got:?} {left:?}"
        );
    }

    /// **A pair answered past an undecided side keeps it.** `(0, 0)–(1, 0)`
    /// into `(1, 0)–(2, 5ε)` meet at their corner alone, whichever way the
    /// joint turns, and the turn is in band.
    ///
    /// Red with the sides' readings dropped.
    #[test]
    fn a_corner_that_answers_past_a_side_in_band_leaves_the_side() {
        let band = Band::linear(Tol::witness()).unwrap();
        let points = [(0.0, 0.0), (1.0, 0.0), (2.0, 5.0 * band.zero()), (1.0, 1.0)];
        let line = |i: usize| seg(points[i], points[(i + 1) % 4], Segment::Line, band);
        let bracket = Bracket::open();
        let got = judge_pair(
            &Lowered::of(&[(0..4).map(line).collect()]),
            [(0, 0), (0, 1)],
            band,
        );
        let left = bracket.finish();
        assert!(
            got.is_ok() && left.escalations.len() == 1,
            "{got:?} {left:?}"
        );
    }

    /// Points on the x axis, in the default band's units (`ε`).
    fn past_corners(touches: &[f64], corners: &[f64]) -> Option<bool> {
        let band = Band::linear(Tol::witness()).unwrap();
        let at = |x: &f64| Point2::new(x * band.zero(), 0.0);
        let corners: Vec<_> = corners.iter().map(at).collect();
        touches_past_corners(touches.iter().map(at), &corners, band).ok()
    }

    /// **A circle is clear of itself wherever it stands**: two half turns
    /// that share both corners, the centre and the radius each a parameter
    /// over a millimetre. Each touch is a corner by construction, so its
    /// distance from it is zero as an expression, whatever the box.
    ///
    /// Red with the touches read as one margin, the farthest's distance from
    /// its nearest corner: the `min` and `max` leave its enclosure alone.
    #[test]
    fn a_circle_whose_centre_and_radius_move_is_clear_of_itself() {
        type Lane = geom_core::Sym<Interval>;
        let band = Band::linear(Tol::witness()).unwrap();
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let read = || {
            let param = |name: &str, at: f64| {
                Lane::param(
                    geom_core::ParamSymbol::new(test_utils::symbol_id(name)),
                    Interval::from_bounds(at - 1e-3, at + 1e-3),
                )
            };
            let centre = Point2::new(param("cx", 0.3), param("cy", 0.2));
            let radius = param("r", 0.05);
            let at = |x: Lane| Point2::new(centre.x + x, centre.y);
            let half = |a: Lane, b: Lane| {
                let kind = Segment::Arc(Arc2 {
                    centre,
                    radius,
                    sweep: Lane::from_f64(core::f64::consts::PI),
                });
                let made = seg::Consistency::ByConstruction;
                seg::build_seg(at(a), at(b), kind, made, band).ok().unwrap()
            };
            let circle = vec![half(radius, -radius), half(-radius, radius)];
            let bracket = Bracket::open();
            let got = judge_pair(&Lowered::of(&[circle]), [(0, 0), (0, 1)], band);
            (got.is_ok(), bracket.finish().escalations.len())
        };
        let rules = geom_core::SymRules::shipped();
        let (got, _) = geom_core::sym::with_session_rules(budget, rules, read);
        assert_eq!(got, (true, 0));
    }

    /// Two corners 5ε apart, the touch on the second.
    #[test]
    fn a_touch_at_one_corner_answers_past_the_other_in_band() {
        assert_eq!(past_corners(&[5.0], &[0.0]), None);
        assert_eq!(past_corners(&[5.0], &[0.0, 5.0]), Some(false));
    }

    /// One touch 5ε off the one corner, the next far from it.
    #[test]
    fn a_touch_past_the_corners_answers_past_one_in_band() {
        assert_eq!(past_corners(&[5.0], &[0.0]), None);
        assert_eq!(past_corners(&[5.0, 1e6], &[0.0]), Some(true));
        assert_eq!(past_corners(&[0.0], &[0.0]), Some(false));
        assert_eq!(past_corners(&[0.0], &[]), Some(true));
    }

    /// **A refusal is final only where the screen was too.** Two lines 5ε
    /// apart, which no box parts by their sides, the second starting `s`
    /// past the first's end, `s` within `±100ε`: on the part of the box where
    /// they stand apart the gap shows it.
    ///
    /// Red with the screen's undecided reading dropped, on the record and in
    /// the refusal's own reading.
    #[test]
    fn a_refusal_a_split_may_settle_is_not_final() {
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let read = |lo: f64, hi: f64| {
            let k = Interval::from_f64;
            let y = k(5.0 * eps);
            let start = k(1.0) + Interval::from_bounds(lo * eps, hi * eps);
            let first = seg((k(0.0), k(0.0)), (k(1.0), k(0.0)), Segment::Line, band);
            let next = seg((start, y), (k(2.0), y), Segment::Line, band);
            judged(first, next, band)
        };
        let (whole, left) = read(-100.0, 100.0);
        let Err(ProfileError::Escalated { source, .. }) = whole else {
            panic!("the whole box: {whole:?}");
        };
        assert!(
            !source.terminal_sliver && !left.escalations[0].source.terminal_sliver,
            "{source:?} {left:?}"
        );
        let (part, left) = read(50.0, 100.0);
        assert!(
            part.is_ok() && left.escalations.is_empty(),
            "{part:?} {left:?}"
        );
    }

    /// **Two nearly concentric arcs are told apart by the few ε that part
    /// them**, at the least band and up to its bound on a radius. The centres
    /// stand `apart` from each other and the radii differ by `wider`, both in
    /// ε. Where `wider` is the more, the circles are nested and part by the
    /// difference; where it is the less they cross twice, both times on these
    /// arcs, each of which turns nearly all the way round.
    ///
    /// Read both ways round and with either arc turned back. Arcs that stand
    /// apart round the circle are the next row's.
    #[test]
    fn nearly_concentric_arcs_are_told_apart_by_a_few_eps() {
        let (band, eps) = (least_band(), least_band().zero());
        for r in [1.0, 100.0, 1000.0] {
            for (apart, wider) in [
                (5.0, 25.0),
                (0.0, 13.0),
                (25.0, 1e6),
                (40.0, 3.0),
                (60.0, 30.0),
                (1e6, 5.0),
            ] {
                let arc = |c: (f64, f64), r: f64, from: f64, turn: f64| {
                    let at = |t: f64| (c.0 + r * t.cos(), c.1 + r * t.sin());
                    let centre = Point2::new(c.0, c.1);
                    let kind = Segment::Arc(Arc2 {
                        centre,
                        radius: r,
                        sweep: turn,
                    });
                    (at(from), at(from + turn), kind)
                };
                let one = arc((3.0, -2.0), r, 0.3, 5.9);
                let two = arc((3.0 + apart * eps, -2.0), r + wider * eps, 0.2, 5.9);
                let back = |(a, b, kind): ((f64, f64), (f64, f64), Segment<f64>)| match kind {
                    Segment::Arc(arc) => (
                        b,
                        a,
                        Segment::Arc(Arc2 {
                            sweep: -arc.sweep,
                            ..arc
                        }),
                    ),
                    other => (a, b, other),
                };
                for (x, y) in [
                    (one, two),
                    (back(one), two),
                    (one, back(two)),
                    (back(one), back(two)),
                ] {
                    for (x, y) in [(x, y), (y, x)] {
                        let (got, _) =
                            judged(seg(x.0, x.1, x.2, band), seg(y.0, y.1, y.2, band), band);
                        assert_eq!(got.is_ok(), wider > apart, "{r} {apart} {wider}: {got:?}");
                    }
                }
            }
        }
    }

    /// **Two arcs of nearly one circle are clear of each other where they stand
    /// apart round it**, whatever parts the circles: the centres by `apart` and
    /// the radii by `wider`, both in ε, as arcs drawn on one circle with their
    /// points rounded are. The second starts 0.7 radians past the first's end,
    /// and one of them has both its ends past the band on one side of the
    /// other's circle.
    ///
    /// **And they are never clear where they meet**: the second starts before
    /// the first ends, the centres part square to where they cross, and the
    /// radii are one.
    ///
    /// Red with the miss measured over a length that counts the radius, so that
    /// it shrinks with the centres' distance.
    #[test]
    fn arcs_of_nearly_one_circle_are_clear_where_they_stand_apart_round_it() {
        let (band, eps) = (least_band(), least_band().zero());
        let arc = |c: (f64, f64), r: f64, from: f64| {
            let at = |t: f64| (c.0 + r * t.cos(), c.1 + r * t.sin());
            let kind = Segment::Arc(Arc2 {
                centre: Point2::new(c.0, c.1),
                radius: r,
                sweep: 1.0,
            });
            seg(at(from), at(from + 1.0), kind, band)
        };
        let both = |r: f64, (apart, wider): (f64, f64), toward: f64, from: f64| {
            let c = (0.3, -0.2);
            let (x, y) = (toward.cos(), toward.sin());
            let off = (c.0 + apart * eps * x, c.1 + apart * eps * y);
            let other = r + wider * eps;
            [
                judged(arc(c, r, 0.3), arc(off, other, from), band).0,
                judged(arc(off, other, from), arc(c, r, 0.3), band).0,
            ]
        };
        let mut read = 0;
        for r in [3e7 * eps, 1.0, 100.0, 1000.0] {
            for apart in [15.0, 50.0, 300.0] {
                for wider in [0.0, apart - 3.0, apart, apart + 3.0, 3.0 - apart, -apart] {
                    for k in 0..12 {
                        let toward = f64::from(k) * 0.52;
                        // How far off the other circle an arc's ends stand,
                        // in ε: past the band, on one side of it.
                        let off = |t: f64| wider + apart * (t - toward).cos();
                        let apart_from = |[one, two]: [f64; 2]| {
                            one.abs().min(two.abs()) > 11.0 && one * two > 0.0
                        };
                        if !apart_from([off(0.3), off(1.3)]) && !apart_from([off(2.0), off(3.0)]) {
                            continue;
                        }
                        read += 1;
                        let got = both(r, (apart, wider), toward, 2.0);
                        assert!(
                            got.iter().all(Result::is_ok),
                            "{r} {apart} {wider} {toward}: {got:?}"
                        );
                    }
                }
                let across = 1.2 + core::f64::consts::FRAC_PI_2;
                for toward in [across, across + core::f64::consts::PI] {
                    let got = both(r, (apart, 0.0), toward, 1.1);
                    assert!(got.iter().all(Result::is_err), "{r} {apart}: {got:?}");
                }
            }
        }
        assert!(read > 500, "{read} read");
    }

    /// **What a pair leaves open is kept, or a box answers for a member that
    /// refuses.** Loops of two, a near-full arc and what closes it, read at
    /// `f64` and over the box of that one point: the two tangents at a corner
    /// part by less than the arc's own end resolves, so a side that the box
    /// leaves open is the only sign that a member may read a second touch.
    ///
    /// Red with everything left undecided dropped: the first loop at an ε of
    /// 10⁻⁹, the others at the least.
    #[test]
    fn a_loop_of_two_the_box_answers_reads_so_at_its_member() {
        let band = Band::linear(Tol::witness()).unwrap();
        type At = (f64, f64);
        fn read<T: StoresFoot>(ends: [(At, f64); 2], band: Band) -> Option<(String, usize)> {
            let k = T::from_f64;
            let side = |i: usize| {
                let ((from, turn), (to, _)) = (ends[i], ends[1 - i]);
                let [a, b] = [from, to].map(|p: At| Point2::new(k(p.0), k(p.1)));
                let (chord, middle) = (b - a, a.mid(b));
                let off = k(0.5 / (turn / 2.0).tan());
                let kind = if turn == 0.0 {
                    Segment::Line
                } else {
                    Segment::Arc(Arc2 {
                        centre: Point2::new(middle.x - chord.y * off, middle.y + chord.x * off),
                        radius: chord.norm() * k(0.5 / (turn / 2.0).sin().abs()),
                        sweep: k(turn),
                    })
                };
                seg::build_seg(a, b, kind, seg::Consistency::ByConstruction, band).ok()
            };
            let bracket = Bracket::open();
            let got = judge_pair(
                &Lowered::of(&[vec![side(0)?, side(1)?]]),
                [(0, 0), (0, 1)],
                band,
            );
            Some((format!("{got:?}"), bracket.finish().escalations.len()))
        }
        let short = |deficit: f64| {
            let turn = core::f64::consts::TAU - deficit;
            [
                ((0.1, 0.1), turn),
                ((0.1 + 0.6 * 0.02, 0.1 + 0.8 * 0.02), 0.0),
            ]
        };
        let drawn = [
            (
                (0.020_379_526_169_636_96, -0.005_897_764_076_564),
                6.283_097_747_107_916,
            ),
            (
                (0.028_481_784_316_415_293, 0.031_813_144_324_576_326),
                6.283_169_973_050_485,
            ),
        ];
        for ends in [drawn, short(2e-4), short(5e-4)] {
            let both = read::<Interval>(ends, band).zip(read::<f64>(ends, band));
            // A turn so near a full one is refused as it is built: at a wide ε
            // for its gap, and at the least for its radius.
            let radius = |i: usize| {
                let (((x, y), turn), ((u, v), _)) = (ends[i], ends[1 - i]);
                let turned = if turn == 0.0 {
                    1.0
                } else {
                    (turn / 2.0).sin().abs()
                };
                (x - u).hypot(y - v) * 0.5 / turned
            };
            let past = radius(0).max(radius(1)) > band.stored_extent_width().get();
            assert!(both.is_some() || past || band.zero() > 1e-9, "{ends:?}");
            let Some(((said, open), (own, _))) = both else {
                test_utils::vacuity::stood_down(
                    "the loops of two",
                    "a turn this near a full one does not build at this ε",
                );
                continue;
            };
            assert!(open > 0 || said == own, "{ends:?}: {said}, and {own}");
        }
    }

    /// `(2, 1)–(x, 1)` and `(x, 2)–(0, 2)`, an L's shelf and its top: they
    /// stand 1 m apart and end level at `x`, so their projections on the
    /// shelf are a gap of zero apart at every `x`. Over a box that gap is
    /// undecided, and the pair is clear by its sides.
    ///
    /// Red with the gap's reading on the record.
    #[test]
    fn two_walls_that_end_level_leave_one_answer() {
        let band = Band::linear(Tol::witness()).unwrap();
        fn record<T: StoresFoot>(x: T, band: Band) -> geom_core::k_stats::Recorded {
            let p = |x: T, y: f64| Point2::new(x, T::from_f64(y));
            let line = |a, b| {
                let kind = Segment::Line;
                seg::build_seg(a, b, kind, seg::Consistency::Decide, band)
                    .ok()
                    .unwrap()
            };
            let shelf = line(p(T::from_f64(2.0), 1.0), p(x, 1.0));
            let top = line(p(x, 2.0), p(T::zero(), 2.0));
            let bracket = Bracket::open();
            judge_pair(
                &Lowered::of(&[vec![shelf], vec![top]]),
                [(0, 0), (1, 0)],
                band,
            )
            .unwrap();
            bracket.finish()
        }
        for half in [1e-7, 1e-3, 0.05] {
            let over = record(Interval::from_bounds(1.0 - half, 1.0 + half), band);
            assert!(over.escalations.is_empty(), "±{half:e}: {over:?}");
            for x in [1.0 - half, 1.0, 1.0 + half] {
                assert_eq!(over.verdicts, record(x, band).verdicts, "±{half:e} at {x}");
            }
        }
    }

    /// **An ellipse arc's pair leaves the pair's own verdict and none of the
    /// planar reader's**, over a box as at a member: half an ellipse and a
    /// line that is clear of it; and one that crosses it, which says how
    /// beside. *Not yet*: a line known to a box wider than about a zero that
    /// crosses it at every member is undecided
    /// (`work/ovoid/a-boxed-crossing-is-undecided-because-its-root-is-held-as-two-boxes.md`).
    ///
    /// Red with the reader asked outside the question.
    #[test]
    fn an_ellipse_arcs_pair_leaves_one_answer() {
        let band = Band::linear(Tol::witness()).unwrap();
        fn record<T: StoresFoot>(x: T, band: Band) -> (bool, geom_core::k_stats::Recorded) {
            let k = T::from_f64;
            let half = Segment::Ellipse(geom_core::Ellipse2 {
                centre: Point2::new(k(0.0), k(0.0)),
                principal: geom_core::UnitVec2::exact_x(),
                semi_u: k(2.0),
                semi_v: k(1.0),
                sweep: T::pi(),
            });
            let arc = seg((k(2.0), k(0.0)), (k(-2.0), k(0.0)), half, band);
            let line = seg((x, k(0.5)), (x, k(3.0)), Segment::Line, band);
            let (got, left) = judged(arc, line, band);
            (got.is_ok(), left)
        }
        for wide in [0.0, 1e-12, 1e-8, 1e-6, 1e-3, 0.1] {
            let boxed = Interval::from_bounds(3.0 - wide, 3.0 + wide);
            let (clear, over) = record(boxed, band);
            assert!(clear && over.verdicts.len() == 1, "{wide}: {over:?}");
            assert!(over.escalations.is_empty(), "{wide}: {over:?}");
            for x in [3.0 - wide, 3.0, 3.0 + wide] {
                let (clear, left) = record(x, band);
                assert!(clear && left.escalations.is_empty(), "{x}: {left:?}");
                assert_eq!(over.verdicts, left.verdicts, "{x}");
            }
        }
        let (clear, left) = record(0.5, band);
        assert!(
            !clear && left.verdicts.len() == 2 && left.escalations.is_empty(),
            "{left:?}"
        );
    }
}

/// **A box that places a point in a loop leaves every member's answer and
/// record** ([`point_in_loop`]): star
/// polygons with some corners about the first rays' lines, some sides bowed
/// to arcs, the point moving with one parameter; and any two rays that
/// answer at a member read one side.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod point_in_loop_rows {
    use super::*;
    use geom_core::Interval;
    use geom_core::k_stats::Bracket;

    #[derive(Clone, Copy, Debug)]
    struct Corner {
        at: (f64, f64),
        bulge: f64,
    }

    fn segs<T: Decide>(corners: &[Corner], band: Band) -> Option<Vec<Seg<T>>> {
        let pt = |(x, y): (f64, f64)| Point2::new(T::from_f64(x), T::from_f64(y));
        (0..corners.len())
            .map(|i| {
                let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
                let kind = if a.bulge == 0.0 {
                    Segment::Line
                } else {
                    let c = centre(a.at, b.at, a.bulge);
                    Segment::Arc(Arc2 {
                        centre: pt(c),
                        radius: T::from_f64((a.at.0 - c.0).hypot(a.at.1 - c.1)),
                        sweep: T::from_f64(a.bulge),
                    })
                };
                seg::build_seg(pt(a.at), pt(b.at), kind, seg::Consistency::Decide, band).ok()
            })
            .collect()
    }

    /// The centre of the arc from `a` to `b` turning by `sweep`.
    fn centre(a: (f64, f64), b: (f64, f64), sweep: f64) -> (f64, f64) {
        let k = 0.5 / (sweep / 2.0).tan();
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        ((a.0 + b.0) / 2.0 - dy * k, (a.1 + b.1) / 2.0 + dx * k)
    }

    #[test]
    fn point_in_loop_records_what_every_member_records() {
        let mut state = 0x1050_1006_u64;
        let mut unit = || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            (z ^ (z >> 31)) as f64 / u64::MAX as f64
        };
        let band = Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let rays = ray_directions();
        let (mut answered, mut inside, mut parted, mut wrong, mut split) = (0, 0, 0, 0, 0);
        let mut shown = Vec::new();
        for _ in 0..4000 {
            let n = 3 + (unit() * 5.0) as usize;
            let shift = if unit() < 0.4 { 1.6 } else { 0.0 };
            let mut corners: Vec<Corner> = (0..n)
                .map(|i| {
                    let a = core::f64::consts::TAU * (i as f64 + 0.8 * unit()) / n as f64;
                    let r = 0.6 + unit();
                    let bulge = if unit() < 0.3 {
                        0.8 * unit() + 0.1
                    } else {
                        0.0
                    };
                    Corner {
                        at: (r * a.cos() + shift, r * a.sin()),
                        bulge,
                    }
                })
                .collect();
            // Some corners stand about one of the first rays' lines.
            for corner in &mut corners {
                if unit() < 0.5 {
                    let (c, s) = rays[(unit() * 3.0) as usize];
                    let along = corner.at.0 * c + corner.at.1 * s;
                    let off =
                        [0.0, 0.3 * eps, 5.0 * eps, 40.0 * eps, 3e-5][(unit() * 5.0) as usize];
                    corner.at = (along * c - off * s, along * s + off * c);
                }
            }
            let half = [1e-9, 1e-7, 1e-4][(unit() * 3.0) as usize];
            let (Some(over), Some(own)) = (
                segs::<Interval>(&corners, band),
                segs::<f64>(&corners, band),
            ) else {
                continue;
            };
            let bracket = Bracket::open();
            let origin = Point2::new(Interval::zero(), Interval::from_bounds(-half, half));
            let got = point_in_loop(origin, &over, band, 0, 1);
            let log = bracket.finish();
            let (Ok(got), true) = (got, log.escalations.is_empty()) else {
                continue;
            };
            answered += 1;
            inside += usize::from(got);
            let (mut apart, mut other) = (false, false);
            for k in -4..=4 {
                let p = Point2::new(0.0, half * f64::from(k) / 4.0);
                let bracket = Bracket::open();
                let one = point_in_loop(p, &own, band, 0, 1).ok();
                let said = bracket.finish();
                other |= one != Some(got);
                apart |= said.verdicts != log.verdicts;
                for (c, s) in rays {
                    let count: Result<usize, seg::RayRefusal> = own
                        .iter()
                        .map(|s_| seg::ray_crossings(p, Vec2::new(c, s), s_, band))
                        .sum();
                    if count.is_ok_and(|n| (n % 2 == 1) != got) {
                        split += 1;
                        if shown.len() < 2 {
                            shown.push(format!("{corners:?} at {p:?}: ray ({c}, {s})"));
                        }
                    }
                }
            }
            parted += usize::from(apart);
            wrong += usize::from(other);
        }
        eprintln!(
            "point_in_loop: answered {answered}, inside {inside}, parted {parted}, wrong {wrong}, \
             rays that disagree {split}"
        );
        assert!(answered > 500, "{answered}");
        assert_eq!((wrong, parted, split), (0, 0, 0), "{shown:?}");
    }
}
