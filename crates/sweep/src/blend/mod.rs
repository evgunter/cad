//! **The edge blends** — constant-radius rolling-ball fillets
//! (CURVED-DESIGN C8, OQ6; M5 PR 12) and equal-setback chamfers over
//! the same machinery: the validity-predicate battery, the analytic
//! blend arms, and the typed refusal vocabulary for everything else.
//!
//! Since VERBS-CHAMFER this module is the shared home of BOTH edge
//! blends: `chamfer_edges` runs the same battery (minus the two
//! rolling-ball predicates), the same admission tokens, and the same
//! composition surgery, discriminated by [`BlendKind`] on the verdict
//! — and both doors refuse through the one verb-neutral
//! [`BlendError`], wrapped in a [`BlendRefusal`] that names the verb
//! once. The rolling-ball prose below is the fillet's arm of that
//! shared machinery.
//!
//! # The banked principle IS the API
//!
//! C8's ratified order is binding and it is the whole design: fillet
//! validity is a set of **named margined predicates over the
//! INPUTS**, evaluated BEFORE any construction. Not a post-hoc check
//! on a blend that was already built, not an assertion inside the
//! constructor — a battery that runs first, on the body and the
//! radius the caller handed in, and refuses typed with the offending
//! margin as payload. That ordering is what lets M6 certify fillet
//! validity over a whole parameter box (the banked payoff): the
//! predicates are Q1 trileans through `k_stats` from birth, so an
//! interval replay answers "valid for every radius in this box"
//! without ever constructing a surface.
//!
//! The six, in C8's order — see `battery` for each one's margin,
//! its units, and its lever arm — after the link-level decisions that
//! resolve each requested edge (its wedge, its arm, and whether its
//! ball exists at all: `BlendDecision::BallRoom` at a rim,
//! `BlendDecision::KnifeRoom` at a knife, so no predicate below reads an arm
//! whose ball has no centre):
//!
//! 1. [`radius_headroom`] — `BlendDecision::RadiusHeadroom`
//! 2. [`face_clearance`] — `BlendDecision::FaceClearance`; its
//!    reach arm (`reach`), every band against every face of its piece,
//!    and one that adds material against the body's other pieces, needs the
//!    plan's feet and runs in the surgery after 6, before any mutation
//! 3. [`spine_regularity`] — `BlendDecision::SpineRegularity` on a
//!    circular spine, `geom::RadiusMint::BlendCylinder` on a straight one
//! 4. [`chain_g1`] — `BlendDecision::ChainG1`
//! 5. the edge's wedge read whole (`topo::edge_wedge`) — at every
//!    station `geom_brep::WedgeRead::Wedge` and on a corner `geom_brep::WedgeRead::Sign`, on a
//!    tangency `geom_brep::WedgeRead::MaterialSide` and the end `geom_brep::WedgeRead::CuspSide`,
//!    the sign and the end read as choices
//! 6. [`corner_independence`] — `BlendDecision::CornerIndependence`; and,
//!    at a RULED link's end, [`cap_transverse`] —
//!    `BlendDecision::CapTransverse`, the same predicate's classification of
//!    the termination a ruled band has (a plane cap, not a corner):
//!    the picker of its section there, a circle or an ellipse
//!
//! **What "the offending margin as payload" means, exactly.** A
//! definite refusal carries a [`ClassifiedMargin`]: the reading the
//! classifier saw — a value at `f64`, the ENCLOSURE at the interval
//! scalar — plus the band it was judged against, the predicate that
//! judged it, and the sign it decided. An indeterminate one carries
//! `geom_core::Indeterminate` whole through
//! [`BlendError::Escalated`]. Neither is projected to a single
//! endpoint, because at the scalar the banked payoff runs on, one
//! endpoint of an enclosure is a number nothing measured. Only a
//! `ClassifiedMargin` is rendered as "the margin".
//!
//! **Which SHAPE a reading takes is a property of the SCALAR**, not of
//! the bracket's width: `f64` and `Interval` present a thin reading
//! identically (`lo == hi`) and spell it differently (`Value(m)` vs
//! `Enclosure { lo: m, hi: m }`), so a payload that guessed from the
//! width would disagree with its own escalated twin about one reading.
//! `battery::measured` reads both ends; `battery::holds_enclosures`
//! says which arm they go into, by asking whether the scalar brackets
//! anything at all — one division, no classifier, and therefore no
//! K-telemetry sample from a constructor that decides nothing.
//!
//! **The companion fields split two ways, and the split is the point.**
//! A quantity the refusal MEASURED and states as a fact — a gap
//! between two features, a folded lever arm — is a `MarginDiag` for
//! the same reason the margin is: it is an enclosure at the interval
//! scalar and stating one end of it as the distance is the same defect
//! one field over. A quantity the caller REQUESTED — a blend radius, a
//! chamfer size — is no measurement: it is thin by construction at
//! every scalar, there is no enclosure of it to report, so a companion
//! quoting it is a bare `f64`, and [`BlendError::Size`] tells it as
//! given.
//!
//! Beside them sits one **routing** decision, which is not a validity
//! predicate and is named apart for that reason:
//! `BlendDecision::SupportCoaxiality`, the departure of a CURVED support pair
//! from the shared axis (or shared ruling) its arm's spine is derived
//! from, in meters at the link's own lever arm. Every other fact a
//! curved arm needs — the surface kinds, the nappe, the material side —
//! is read structurally off stored data; "these two stored axes are the
//! same axis" is the one that is placed geometry and cannot be. A
//! definite miss refuses [`BlendError::SpineUnsupported`], because a
//! pair that is not coaxial has a spine that is neither line nor circle,
//! and the edge is then judged by its growth and its band fitted
//! ([`grown`], [`fitted`]).
//!
//! # Why the battery's decisions are its own family
//!
//! profile's `Gate` has fillet decisions too: a **profile-plane**
//! corner-fitting family, whose margins are 2-D leg setbacks and
//! offset-carrier intersections over a profile loop. [`BlendDecision`]'s
//! measure different quantities (3-D normal curvature headroom, face
//! extents, spine curvature, dihedral convexity sign, trihedral
//! independence) over a different input (a `Body`'s edges), so they are
//! a closed type of their own: a 3-D escalation cannot take a 2-D
//! recourse sentence, and the K-report's per-family buckets stay two.
//!
//! # Scope (OQ6, decided at #85)
//!
//! In: closed smooth chains; open chains whose ends are trivalent
//! vertices between planes, where the request decides the end by how
//! many of the vertex's three edges it names — all three, at a vertex
//! of one convexity, the corner patch (a sphere octant resting inside the material or in
//! the void with its ball, or the chamfer's flat patch); two, the MITRE
//! where the two bands' feet on the third edge are one point: the bands
//! meet along their intersection, a line for a chamfer and a planar ellipse
//! for a fillet, down to the third edge, and where the feet stand
//! clearly apart the far band runs past the mitre, cut off by the near
//! band's face of the third edge (the overrun); one, the
//! CUT-OFF in the end face's plane section of the band: a
//! chord at any angle for a chamfer, and for a fillet a circle at a
//! perpendicular end face and an ellipse at an oblique one; and the
//! RULED band — a straight edge between a cylinder and a plane or
//! cylinder sharing its ruling — cut off at its plane end faces the
//! same way, the circle or the ellipse picked by
//! `BlendDecision::CapTransverse` at the link's own extent.
//! Out, refused typed: every other band end ([`BlendError::UnbuiltEnd`],
//! one tag per reason, each carrying its own site), a corner whose edges
//! round both ways where the face the two that round alike share leans
//! off square to the third ([`BlendError::ObliqueMixedCorner`]), and
//! every link whose support pair is outside the analytic-arm table
//! ([`BlendError::Ungrown`] where its edge grows into no blend of the
//! size, and otherwise [`BlendError::SpineUnsupported`]) but a closed run
//! of a fillet's that does grow, which is fitted ([`fitted`]). An end
//! whose shape the cut-off does not build — a curved end face, a foot off
//! its rim's span (landing inside a support), two band ends' feet
//! crossing along one edge — refuses its own [`UnbuiltEnd`] tag before
//! any mutation.

mod admit;
pub mod arms;
pub(crate) mod band_end;
pub(crate) mod battery;
pub mod build;
pub(crate) mod chain;
mod closing;
mod consume;
mod contact;
mod cycle;
mod fitted;
mod grown;
mod junction;
pub mod naming;
mod open;
pub(crate) mod reach;
mod seam;
pub mod surgery;
mod trihedron;

use core::fmt;
use geom_core::decision::Escalation;

use geom_brep::recourse::{
    Classified, LeverOnly, RefusedArm, RefusedSide, SizedDecision, SizedPass,
};
use geom_core::{
    Band, BandError, Decide, Indeterminate, Margin, MarginDiag, MarginKind, Notation, Sign, Tell,
    Told,
};
use topo::{EdgeKey, EntityId, FaceKey, VertexKey};

pub use arms::{BlendArm, CornerBall, EdgeBlend, RimBlend};
pub use band_end::{CutOffs, EndSection, Overrun, Turn, TurnMeet, TurnRunOut};
pub use battery::{
    BatteryVerdict, BlendRequest, CHAIN_SAMPLES, arm_roster, ball_side, blend_sense,
    cap_transverse, chain_g1, corner_independence, face_clearance, radius_headroom, run_battery,
    run_battery_for, signed, spine_regularity,
};
pub use build::{Blended, Chamfered, Filleted, chamfer_edges, fillet_edges, what_builds};
pub use chain::{
    Chain, ChainClosure, ContactEnd, ContactLink, ContactSite, Crescent, EdgeSite, Junction, Link,
    LinkSite, Meet,
};
/// Which way the material wedge turns along a chain: the fold's verdict
/// on each link ([`geom_brep::WedgeVerdict::Crease`], or the end of a
/// cusp or slit), whose convex side is the material's.
pub use geom_brep::Convexity;
pub use geom_brep::growth::GrowthEnd;
pub use naming::{BandSense, BlendNaming, RimSide};
pub use trihedron::Trihedron;

/// **Which band a request grafts onto its edges.** The battery, the
/// admission doors and the composition surgery are shared by both
/// verbs; this is the one bit that says which one is running, and it
/// rides on the [`BatteryVerdict`] so no assembly step has to be told
/// twice.
///
/// Where the two differ is named on each arm that takes the bit
/// rather than counted here (a count in this doc has already gone
/// stale once): the analytic arm a link resolves to and which of
/// C8's predicates are facts about the request at all
/// ([`run_battery_for`]), the corner geometry the planar
/// open band grafts ([`open::planar`]) and its face-sense fold, the
/// closed-chain arm (the fillet's alone), and the carve's
/// contact-carrier kind ([`surgery`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendKind {
    /// The constant-radius rolling ball: cylinder/torus bands and
    /// sphere-octant corners. `radius` is the ball's.
    Fillet,
    /// The flat strip at equal setback along both supports, with a
    /// planar corner patch. `radius` is the SETBACK.
    Chamfer,
}

impl fmt::Display for BlendKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fillet => write!(f, "fillet"),
            Self::Chamfer => write!(f, "chamfer"),
        }
    }
}

/// **The refusal an edge-blend door returns**: the verb the caller
/// asked for, attached ONCE where the request entered, around the
/// shared error both verbs refuse through.
///
/// The two doors share one error vocabulary by design (the
/// near-parallel-enum failure class is what the reuse avoids), so the
/// inner [`BlendError`]'s prose is verb-neutral and the door is the
/// one place that knows the verb. This is the kernel-direct twin of
/// the recipe layer's `Blend { verb, error }` wrapper: one
/// discrimination point per layer, never a verb field threaded
/// through twenty variants and never a per-verb enum.
///
/// A consumer that re-renders the inner error under its own verb
/// wording (as the recipe layer does) reads [`BlendRefusal::verb`]
/// rather than re-deriving which door it called; the inner error
/// itself never names a verb, so no composition renders the verb
/// twice.
#[derive(Clone, Debug)]
pub struct BlendRefusal {
    /// Which verb the refusing door is.
    pub verb: BlendKind,
    /// The shared refusal, in verb-neutral prose.
    pub error: BlendError,
}

impl BlendRefusal {
    fn write(
        &self,
        f: &mut fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> fmt::Result {
        write!(
            f,
            "{}: {}",
            self.verb,
            geom_brep::recourse::read_at(&self.error, at)
        )
    }
}

geom_brep::ended_by_write!(BlendRefusal);

impl core::error::Error for BlendRefusal {}

geom_core::decisions! {
    /// **The question a blend gate asks**, closed (D4 ¶1 (i)): one variant
    /// per `k_stats` predicate whose verdict a [`BlendError`] reports. A
    /// refusal's subject and its one ending are exhaustive matches over
    /// this type, so a gate cannot escalate without naming the decision
    /// whose levers its reader is handed.
    pub enum BlendDecision {
        /// `BlendDecision::Size`: the request's radius or setback is a size the
        /// band decides positive, read at the door before any predicate
        /// that quotes it ([`BlendError::Size`]'s definite arm).
        Size,
        /// `BlendDecision::RadiusHeadroom`: the ball fits inside the tightest bend
        /// of a support face.
        RadiusHeadroom,
        /// `BlendDecision::FaceClearance`: a support face survives the setbacks on
        /// its sides.
        FaceClearance,
        /// `BlendDecision::SpineRegularity`: the ball's centre path does not fold.
        SpineRegularity,
        /// `BlendDecision::ChainG1`: two links meet tangentially. Passes only at
        /// zero; between two plane–plane links a definite reading is a turn,
        /// where the chain breaks into two ends rather than refusing.
        ChainG1,
        /// `BlendDecision::ChainArm`: a link is long enough to measure an angle
        /// over, gating [`Self::ChainG1`]. Its words also state a requested
        /// edge's wedge arm that escalated ([`Self::of_wedge`]): the same
        /// question of the link, which the fold asks under its own arm gate.
        ChainArm,
        /// `geom_brep::WedgeRead::Sign`: the edge is convex, concave, or neither at its
        /// lever, each corner's sign as the edge's wedge fold decides it
        /// (`topo::edge_wedge`). The blend builds from it, so it reads it as
        /// a choice; its words also state the fold's class step
        /// ([`Self::of_wedge`]).
        ConvexitySign,
        /// `geom_brep::WedgeRead::MaterialSide`: an edge whose faces meet smoothly is a
        /// smooth seam or a cusp or slit ([`geom_brep::MATERIAL_PAIRING`]).
        MaterialSide,
        /// `geom_brep::WedgeRead::SecondOrder`: whether the two faces of an edge that
        /// meet smoothly along it curve apart there or share their
        /// curvature — the fold's bend rung ([`Self::of_wedge`]).
        LinkBend,
        /// `geom_brep::WedgeRead::CuspSide`: a cusp's or slit's end, which side of the
        /// edge its material lies on, each station's end as the edge's wedge
        /// fold decides it (`topo::edge_wedge`). The end picks which side the
        /// ball rests on, so the blend reads it as a choice. Passes on either
        /// definite sign: a cusp's ball rests in the material, a slit's in
        /// the void.
        KnifeEnd,
        /// `BlendDecision::KnifeRoom`: a cusp's or slit's supports open wide
        /// enough for the ball, whose centre lies where their offsets
        /// cross away from the edge.
        KnifeRoom,
        /// `BlendDecision::BallRoom`: a rim's supports leave the ball a path along
        /// it, its centre running where their offsets cross.
        BallRoom,
        /// `BlendDecision::ChamferRoom`: a rim's supports leave a chamfer's band
        /// between them, each running the setback from the edge.
        ChamferRoom,
        /// `BlendDecision::ChamferForm`: the feet of a chamfer of revolution
        /// stand apart along their axis, and off it: a cone where both are
        /// definite, a plane or a cylinder where one is zero. It escalates in
        /// band.
        ChamferForm,
        /// `BlendDecision::ContactsApart`: a blend its edge grows into keeps
        /// its two contacts, or a chamfer its two feet, apart all along the
        /// edge.
        ContactsApart,
        /// `BlendDecision::SetbackRoom`: a chamfer's setback is within what
        /// each support reaches from the edge, square to it.
        SetbackRoom,
        /// `BlendDecision::SetbackFold`: a chamfer's flat does not fold
        /// where its edge bends.
        SetbackFold,
        /// `BlendDecision::RingClearance`: a trimline clears a ring or edge in its
        /// support face.
        RingClearance,
        /// `BlendDecision::ContactCapsOnePlane`: a line contact's two caps at an
        /// end are one plane over both their extents. One reading per end,
        /// of each cap's term: the touch's distance from the cap's plane and
        /// the sine of the cap's tilt off square, levered at the larger of
        /// the two caps' reaches from the touch. The reading is the sum of the
        /// two terms where the caps lie on two stored surfaces, and the larger
        /// where they lie on one. Zero puts every point of either cap within
        /// the band of the other's plane. Passes only at zero.
        ContactCapsOnePlane,
        /// `BlendDecision::SupportCoaxiality`: a curved support pair shares the
        /// axis or ruling its arm is derived from. Passes only at zero.
        SupportCoaxiality,
        /// `geom_brep::WedgeRead::Arm`: the must-carry rule's first-order arm gate at a
        /// contact edge the surgery is about to describe — whether the
        /// edge is [`geom_brep::DIHEDRAL_ARM_CLAUSE`]. Decided in
        /// `geom_brep` (`must_carry_over_edge`), whose in-band verdict names
        /// the rung ([`geom_brep::WedgeRung::Arm`]).
        ContactArm,
        /// `geom_brep::WedgeRead::Wedge`: the must-carry rule's first-order wedge at a
        /// contact edge — whether the faces meet smoothly or at an angle.
        /// The surgery routes only smooth joins here, so it passes only at
        /// zero: a wedge decided transverse refutes the routing.
        ContactWedge,
        /// `geom_brep::WedgeChartRead::Span`: whether the band meets a face it touches along
        /// all of a contact edge as it meets it at the stations the
        /// must-carry rule reads ([`geom_brep::WedgeRung::Span`]). No bound
        /// the kernel holds carries the stations' class across the edge: a
        /// limit of the kernel, which no move of the blend reaches.
        ContactSpan,
        /// `geom_brep::WedgeRead::SecondOrder`: the must-carry rule's second-order
        /// separation at a contact edge, read once every station is
        /// smooth first-order ([`geom_brep::WedgeRung::Bend`]).
        ContactSecondOrder,
        /// `BlendDecision::CornerIndependence`: a uniform trivalent corner's three
        /// support normals are independent.
        CornerIndependence,
        /// `BlendDecision::CapTransverse`: the kind a band's plane end face cuts from it.
        /// From a cylinder band — a ruled link's cap, or a plane–plane
        /// fillet's cut-off — a circle at zero, where the face is
        /// perpendicular to its spine, an ellipse at a definite
        /// departure. From a band about a circular rim the ball's circle
        /// or a frustum's generator at zero, where the face holds the
        /// rim's axis, and nothing at a definite departure
        /// ([`UnbuiltEnd::ObliqueEndFace`]). It escalates in band.
        CapTransverse,
        /// `BlendDecision::CutOffFeet`: two cut-offs at the two ends of one rim
        /// put their feet on it in order and definitely apart, so the
        /// second split lands on the piece the first leaves; and a straight
        /// link's two ends, one of them a junction, put theirs in order on
        /// each trimline, so the chord between them runs forward.
        CutOffFeet,
        /// `BlendDecision::TurnFeetGap`: at a turn, how far apart the two bands'
        /// feet on the unrequested edge stand, signed by which is further.
        /// Zero (with the chord) lands the mitre on that edge; definite
        /// (with the chord) is the overrun.
        TurnFeetGap,
        /// `BlendDecision::TurnOverrunChord`: at a turn, the overrun's one new
        /// short edge, from the mitre's end on the near band's trimline to
        /// the far band's foot, signed as the gap.
        TurnOverrunChord,
        /// `BlendDecision::TurnFeet`: a turn's gap and chord decided on different
        /// sides of the band — the two feet neither one point nor clearly
        /// apart. Reported through the straddle door, never decided itself.
        TurnFeet,
        /// `BlendDecision::TurnTrims`: at a turn onto a band about a
        /// circular rim, the two bands' trims on the face they share still
        /// cross: how far the two rims' offsets there overlap. It passes
        /// definitely positive; zero or less is
        /// [`UnbuiltEnd::BandsApart`].
        TurnTrims,
        /// `BlendDecision::TurnWallsLean`: at a turn onto a band about a
        /// circular rim, how far apart the two bands end on the seam. Zero
        /// lands them on the third edge at one point; a definite distance is
        /// [`UnbuiltEnd::WallsLeanApart`].
        TurnWallsLean,
        /// `BlendDecision::FaceTrims`: whether the trims on a face still go
        /// round it ([`UnbuiltEnd::FaceCloses`]). Its margin is how long a
        /// trim is, the way its edge runs, or how far short of crossing two
        /// of them stop.
        FaceTrims,
        /// `cylinder_cylinder_section`: a filleted turn's two cylinders
        /// meet in the two ellipses whose one in the trihedron's plane of
        /// symmetry is the mitre. Decided in `geom-brep` (the radii equal,
        /// the axes not parallel, the axes coplanar), whose in-band verdict
        /// is reported as this decision.
        MitreSection,
        /// `BlendDecision::CarrierFrame`: a band's or a patch's surface has a
        /// frame, its axis a definite direction and its seam reference
        /// definitely off that axis ([`geom_core::RigidMotion::from_aim_and_reference`],
        /// [`geom_core::RigidMotion::from_axis_and_reference`]). Each mint is
        /// reached past the gates that rule its degenerate input out, so a
        /// definite zero is the surgery contradicting itself
        /// ([`BlendError::SurgeryInvariant`]) and only the band refuses here.
        CarrierFrame,
        /// `BlendDecision::EdgeRun`: which way a new edge's stored carrier
        /// runs from its start to its end. Asked only where neither way is
        /// known to run forward, which over a box is one that holds both.
        EdgeRun,
    }
}

impl BlendDecision {
    /// The wording of the rung an edge's wedge fold escalated at
    /// ([`BlendError::WedgeUnsettled`]).
    pub const fn of_wedge(rung: geom_brep::WedgeRung) -> Self {
        match rung {
            geom_brep::WedgeRung::Arm => Self::ChainArm,
            geom_brep::WedgeRung::Normal
            | geom_brep::WedgeRung::Image
            | geom_brep::WedgeRung::Span
            | geom_brep::WedgeRung::Wedge
            | geom_brep::WedgeRung::Sign => Self::ConvexitySign,
            geom_brep::WedgeRung::Pairing => Self::MaterialSide,
            geom_brep::WedgeRung::Bend => Self::LinkBend,
            geom_brep::WedgeRung::End => Self::KnifeEnd,
        }
    }

    /// The contact-edge decision the rung a must-carry station escalated
    /// at asks: the first-order arm or wedge, or the second-order
    /// separation.
    pub(crate) const fn of_contact(rung: geom_brep::MustCarryRung) -> Self {
        match rung {
            geom_brep::MustCarryRung::Arm => Self::ContactArm,
            geom_brep::MustCarryRung::Wedge => Self::ContactWedge,
            // A limit of the kernel, whose question is the contact's.
            geom_brep::MustCarryRung::Span => Self::ContactSpan,
            geom_brep::MustCarryRung::Bend => Self::ContactSecondOrder,
        }
    }

    /// **The key the decision's verdict is metered under**: this type's
    /// own where the blend decides it, and the key of the rung that
    /// decided it where the verdict is geom-brep's and the blend reads it.
    #[must_use]
    pub const fn predicate(self) -> geom_core::Predicate {
        match self {
            Self::ConvexitySign => geom_brep::WedgeRead::Sign.erased(),
            Self::MaterialSide => geom_brep::WedgeRead::MaterialSide.erased(),
            Self::LinkBend | Self::ContactSecondOrder => geom_brep::WedgeRead::SecondOrder.erased(),
            Self::KnifeEnd => geom_brep::WedgeRead::CuspSide.erased(),
            Self::ContactArm => geom_brep::WedgeRead::Arm.erased(),
            Self::ContactWedge => geom_brep::WedgeRead::Wedge.erased(),
            Self::ContactSpan => geom_brep::WedgeChartRead::Span.erased(),
            Self::MitreSection
            | Self::Size
            | Self::RadiusHeadroom
            | Self::FaceClearance
            | Self::SpineRegularity
            | Self::ChainG1
            | Self::ChainArm
            | Self::KnifeRoom
            | Self::BallRoom
            | Self::ChamferRoom
            | Self::ChamferForm
            | Self::ContactsApart
            | Self::SetbackRoom
            | Self::SetbackFold
            | Self::RingClearance
            | Self::ContactCapsOnePlane
            | Self::SupportCoaxiality
            | Self::CornerIndependence
            | Self::CapTransverse
            | Self::CutOffFeet
            | Self::TurnFeetGap
            | Self::TurnOverrunChord
            | Self::TurnFeet
            | Self::TurnTrims
            | Self::TurnWallsLean
            | Self::FaceTrims
            | Self::CarrierFrame
            | Self::EdgeRun => self.erased(),
        }
    }

    /// What it decides, in words.
    #[must_use]
    pub fn subject(self) -> &'static str {
        match self {
            Self::Size => "whether the radius or setback is larger than the run's zero",
            Self::RadiusHeadroom => {
                "whether the radius fits inside the tightest bend of a support face"
            }
            Self::FaceClearance => {
                "whether a face is wide enough for the setbacks on both its sides"
            }
            Self::SpineRegularity => "whether the ball's centre path folds",
            Self::ChainG1 => "whether two links of the chain meet tangentially",
            Self::ChainArm => "whether a link of the chain is long enough to measure an angle over",
            Self::ConvexitySign => "whether the edge is convex or concave",
            Self::MaterialSide => geom_brep::material_pairing_clause!(),
            Self::LinkBend => {
                "whether the edge's two faces, meeting smoothly, curve apart along it or share \
                 their curvature"
            }
            Self::KnifeEnd => {
                "whether a cusp's or slit's material lies between its two faces or around them"
            }
            Self::KnifeRoom => {
                "whether a cusp or slit opens wide enough for the ball between its two faces"
            }
            Self::BallRoom => {
                "whether a ball of the radius rolls along the edge touching both faces"
            }
            Self::ChamferRoom => {
                "whether both faces run the setback from the edge and leave the chamfer between \
                 them"
            }
            Self::ChamferForm => {
                "whether a chamfer round an axis is a cone, or the plane or the cylinder it \
                 flattens to (the margin is the distance between its two edges along the axis, \
                 or off it)"
            }
            Self::ContactsApart => {
                "whether the blend's two contact lines stay apart all along the edge"
            }
            Self::SetbackRoom => {
                "whether both faces reach the chamfer's setback from the edge, square to it"
            }
            Self::SetbackFold => "whether the chamfer's flat folds where the edge bends",
            Self::RingClearance => "whether a trimline clears a hole in its support face",
            Self::SupportCoaxiality => "whether the two support faces share an axis or a ruling",
            Self::ContactArm => concat!(
                "whether an edge where the band touches a face is ",
                geom_brep::dihedral_arm_clause!()
            ),
            Self::ContactWedge => {
                "whether the band meets a face it touches smoothly or at an angle"
            }
            Self::ContactSpan => {
                "whether the band meets a face it touches along all of the contact as it meets \
                 it where the contact is read"
            }
            Self::ContactSecondOrder => "whether the faces curve apart",
            Self::CornerIndependence => {
                "whether the three face normals at the corner are independent"
            }
            Self::ContactCapsOnePlane => {
                "whether a line contact's two caps at an end are one plane over both their \
                 extents (each cap's term is the touch's distance from the cap's plane and the \
                 sine of the cap's tilt off square levered at the farther cap's reach from the \
                 touch; the margin is the two terms' sum where the caps lie on two stored \
                 surfaces, and the larger where they lie on one)"
            }
            Self::CapTransverse => {
                "whether a band's plane end face is perpendicular to its spine, cutting a \
                 circle from it, or tilted off it, cutting an ellipse from a cylinder band (the \
                 margin is the sine of the tilt, levered at a straight link's length or \
                 its ball's radius, or at \
                 the end section's reach from the vertex of a round edge)"
            }
            Self::CutOffFeet => {
                "whether a band's two ends put their feet in order and definitely apart: two \
                 cut-offs' on the rim they share, or a straight link's on each trimline where one \
                 end is a junction"
            }
            Self::TurnFeetGap => {
                "whether the two bands turning at a vertex meet its third edge at one point \
                 (the margin is the distance between their feet on it, signed by which is \
                 further)"
            }
            Self::TurnOverrunChord => {
                "whether the band reaching further down a turn's third edge runs on past the \
                 mitre (the margin is the overrun's chord, from the mitre's end to that band's \
                 foot, signed by which foot is further)"
            }
            Self::TurnFeet => {
                "whether a turn's two bands meet its third edge at one point or clearly apart \
                 (the distance between their feet and the overrun's chord read on different \
                 sides of the band)"
            }
            Self::TurnTrims => {
                "whether the two bands turning at a vertex still cross on the face they share \
                 (the margin is how far their edges there overlap)"
            }
            Self::TurnWallsLean => {
                "whether a round edge's band and the one it meets at a corner end at one point, \
                 their two walls leaning alike off the face they share (the margin is the \
                 distance between the two ends)"
            }
            Self::FaceTrims => {
                "whether the lines that a blend trims a face to still go round what is left of \
                 it (the margin is how long such a line is, or how far short of crossing \
                 another it stops)"
            }
            Self::MitreSection => {
                "whether a filleted turn's two bands meet in an ellipse (the margin is the \
                 section's: the radii's difference, the axes' parallelism or their coplanarity)"
            }
            Self::CarrierFrame => {
                "whether a band's or a corner patch's surface has an axis and a seam direction \
                 clearly off it (the margin is the shorter of the two before it is normalized)"
            }
            Self::EdgeRun => "which way round its curve a new edge runs from its start to its end",
        }
    }

    /// The decision's own lever: the sentence every refused arm of it
    /// leads with, definite or in band (D4 ¶1 (i)/(iv)).
    ///
    /// [`BlendError::FaceClearanceUncertified`] alone ends in its own
    /// story's levers, which a search for what builds may have changed
    /// (`clearance_recourse`).
    #[must_use]
    pub fn lever(self) -> &'static str {
        match self {
            Self::Size => FILLET3_SIZE_RECOURSE,
            Self::RadiusHeadroom => FILLET3_RADIUS_RECOURSE,
            Self::FaceClearance => FILLET3_CLEARANCE_RECOURSE,
            Self::SpineRegularity => FILLET3_SPINE_RECOURSE,
            Self::ChainG1 | Self::ChainArm => FILLET3_CHAIN_RECOURSE,
            Self::ConvexitySign => FILLET3_WEDGE_RECOURSE,
            // Past the arm gate, the pairing refuses only an arm too
            // short to read a side over (`geom_brep::MATERIAL_PAIRING`):
            // the arm gate's own lever.
            Self::MaterialSide => FILLET3_CHAIN_RECOURSE,
            Self::LinkBend => FILLET3_LINK_BEND_RECOURSE,
            Self::KnifeEnd => FILLET3_KNIFE_END_RECOURSE,
            Self::KnifeRoom => FILLET3_KNIFE_RECOURSE,
            Self::BallRoom => FILLET3_BALL_ROOM_RECOURSE,
            Self::ChamferRoom => CHAMFER_ROOM_RECOURSE,
            Self::ChamferForm => CHAMFER_FORM_RECOURSE,
            Self::ContactsApart => GROWTH_CONTACTS_RECOURSE,
            Self::SetbackRoom => GROWTH_SETBACK_RECOURSE,
            Self::SetbackFold => GROWTH_FOLD_RECOURSE,
            Self::RingClearance => FILLET3_RING_RECOURSE,
            Self::SupportCoaxiality => FILLET3_SPINE_KIND_RECOURSE,
            Self::ContactArm => FILLET3_CONTACT_ARM_RECOURSE,
            Self::ContactWedge => FILLET3_CONTACT_WEDGE_RECOURSE,
            // No lever reaches a limit of the kernel: its one ending.
            Self::ContactSpan => geom_core::NOT_YET_ENDING,
            Self::ContactSecondOrder => FILLET3_CONTACT_RECOURSE,
            Self::CornerIndependence => FILLET3_CORNER_INDEPENDENCE_RECOURSE,
            Self::CapTransverse => FILLET3_CAP_TILT_RECOURSE,
            Self::ContactCapsOnePlane => CONTACT_CAPS_ONE_PLANE_RECOURSE,
            Self::CutOffFeet => FILLET3_CORNER_RECOURSE,
            Self::TurnFeetGap | Self::TurnOverrunChord | Self::TurnFeet | Self::MitreSection => {
                FILLET3_TURN_RECOURSE
            }
            Self::TurnTrims => BANDS_APART_RECOURSE,
            Self::TurnWallsLean => WALLS_LEAN_APART_RECOURSE,
            Self::FaceTrims => FACE_CLOSES_RECOURSE,
            Self::CarrierFrame => FILLET3_CARRIER_FRAME_RECOURSE,
            Self::EdgeRun => FILLET3_EDGE_RUN_RECOURSE,
        }
    }

    /// The size a smaller tolerance could decide passing, and what the
    /// decision passes on — `None` where no smaller tolerance is a true
    /// offer: a decision that passes only at zero, whose refused margin
    /// is a miss and not a size (D4 ¶1 (i)), and the contact edge's arm.
    fn sized(self) -> Option<(&'static str, SizedPass)> {
        match self {
            Self::Size => Some(("size", SizedPass::Positive)),
            Self::RadiusHeadroom | Self::SpineRegularity => {
                Some(("curvature headroom", SizedPass::Positive))
            }
            Self::FaceClearance | Self::RingClearance => Some(("clearance", SizedPass::Positive)),
            Self::KnifeRoom | Self::BallRoom | Self::ChamferRoom | Self::SetbackRoom => {
                Some(("room", SizedPass::Positive))
            }
            // Either definite sign, and zero, picks a surface.
            Self::ChamferForm => Some(("separation", SizedPass::AnySign)),
            Self::ContactsApart => Some(("distance between the contacts", SizedPass::Positive)),
            Self::SetbackFold => Some(("room before the fold", SizedPass::Positive)),
            // The levered sagitta between the two faces: a smaller
            // tolerance decides it a cusp or a slit.
            Self::KnifeEnd => Some(("opening", SizedPass::NonZero)),
            Self::ChainArm => Some(("link length", SizedPass::Positive)),
            Self::CutOffFeet => Some(("separation of the feet", SizedPass::Positive)),
            Self::TurnTrims => Some(("overlap", SizedPass::Positive)),
            Self::FaceTrims => Some(("length", SizedPass::Positive)),
            Self::ConvexitySign => Some(("wedge opening", SizedPass::NonZero)),
            // The pairing's own margin, over the folded arm; the wedge
            // it can quote instead is read in `sized_on`.
            Self::MaterialSide => Some(("length", SizedPass::NonZero)),
            Self::CornerIndependence => Some(("spread of the face normals", SizedPass::Positive)),
            Self::CarrierFrame => Some(("length", SizedPass::Positive)),
            // Either definite sign of the sagitta picks a description.
            Self::ContactSecondOrder | Self::LinkBend => Some(("separation", SizedPass::AnySign)),
            Self::ChainG1
            | Self::SupportCoaxiality
            | Self::ContactWedge
            | Self::ContactSpan
            | Self::CapTransverse
            | Self::ContactCapsOnePlane
            | Self::TurnFeetGap
            | Self::TurnOverrunChord
            | Self::TurnFeet
            | Self::TurnWallsLean
            | Self::MitreSection
            // A run that a box holds both ways round is no size.
            | Self::EdgeRun => None,
            // `geom_brep::DIHEDRAL_ARM`'s offer is withheld: a tolerance
            // that decides the arm decides the wedge it meters too
            // (`geom_brep`'s `at_wedge`), transverse unless the wedge
            // reads zero there, and the surgery refuses a transverse
            // contact edge. The escalation does not say whether its
            // margin is the arm's own or that wedge's, so the offer
            // would be false wherever the wedge reads nonzero.
            Self::ContactArm => None,
        }
    }

    /// [`Self::sized`], read for the margin `arm` actually carries.
    ///
    /// [`Self::MaterialSide`]'s refusal carries one of two margins: the
    /// pairing's, `cos θ · arm` over the folded arm (a length: an arm too
    /// short to read a side over), or, where the tolerance the pairing
    /// would offer leaves the smooth verdict's wedge in band, the wedge
    /// `sin θ · arm` it re-quotes under `geom_brep::WedgeRead::PairingWedge`
    /// (`geom_brep::Tangency::pairing`). A smaller tolerance
    /// decides that one positive, and reads the edge as a crease.
    fn sized_on(self, arm: &RefusedArm<'_>) -> Option<(&'static str, SizedPass)> {
        match (self, arm) {
            (Self::MaterialSide, RefusedArm::Undecided(source))
                if source.predicate == geom_brep::WedgeRead::PairingWedge.erased() =>
            {
                Some(("wedge opening", SizedPass::Positive))
            }
            _ => self.sized(),
        }
    }

    /// The one ending a refusal of this decision carries on `arm`
    /// ([`Self::recourse_with`] at the decision's own lever).
    #[must_use]
    pub fn recourse(
        self,
        arm: RefusedArm<'_>,
        at: impl Into<geom_brep::recourse::ReadAt>,
    ) -> String {
        match self {
            // A limit of the kernel: no lever of the blend reaches it.
            Self::ContactSpan => geom_brep::recourse::not_yet(arm, at),
            _ => self.recourse_with(self.lever(), arm, at),
        }
    }

    /// The one ending a refusal of this decision carries on `arm`, led
    /// by `lever`: through [`SizedDecision`] where the decision is
    /// sized, read at the build; otherwise the lever alone, with the
    /// unreadable-margin note on a poisoned reading.
    fn recourse_with(
        self,
        lever: &'static str,
        arm: RefusedArm<'_>,
        at: impl Into<geom_brep::recourse::ReadAt>,
    ) -> String {
        let at = at.into();
        match self.sized_on(&arm) {
            Some((size, passes)) => SizedDecision {
                lever,
                size,
                passes,
                side: RefusedSide::Lever,
                no_size: None,
            }
            .recourse(arm, at),
            None => LeverOnly { lever }.recourse(arm, at),
        }
    }
}

/// `escalation` reported at `site`: its decision is the one that asked.
fn escalated(site: BlendSite, escalation: Escalation<BlendDecision>) -> BlendError {
    BlendError::Escalated {
        site,
        decision: escalation.decision(),
        source: escalation.erased(),
    }
}

/// The one classification funnel of this module (the crate pattern):
/// [`geom_core::k_stats::decide`] under `decision`'s own name, with an
/// escalation reported at `site` as that decision's.
pub(crate) fn classify<T: Decide>(
    site: BlendSite,
    decision: BlendDecision,
    margin: Margin<T>,
    band: Band,
) -> Result<Sign, BlendError> {
    geom_core::k_stats::decide(decision, margin, band).map_err(|e| escalated(site, e))
}

/// **A carrier-frame mint's refusal, at `site` holding `at`**
/// ([`BlendDecision::CarrierFrame`]): in band, the escalation; a
/// definite zero, a non-finite or an underflowed length, the surgery's
/// own invariant, since the gates before every mint rule its degenerate
/// input out.
pub(crate) fn carrier_frame_refused(
    site: BlendSite,
    at: EntityId,
) -> impl Fn(geom_core::OrthonormalizeError) -> BlendError {
    move |e| match e.error {
        geom_core::UnitVec3Error::Escalated(source) => BlendError::Escalated {
            site,
            decision: BlendDecision::CarrierFrame,
            source,
        },
        geom_core::UnitVec3Error::Degenerate
        | geom_core::UnitVec3Error::NonFiniteLength
        | geom_core::UnitVec3Error::UnderflowedLength => BlendError::SurgeryInvariant {
            at,
            detail: match e.axis {
                geom_core::OrthoAxis::U => "a band's surface axis has no direction",
                geom_core::OrthoAxis::V => "a band's surface seam lies along its axis",
                geom_core::OrthoAxis::Origin => "a band's surface stands at no finite point",
            },
        },
    }
}

/// [`classify`], with the margin the sign was decided on.
pub(crate) fn classify_reported<T: Decide>(
    site: BlendSite,
    decision: BlendDecision,
    margin: Margin<T>,
    band: Band,
) -> Result<geom_core::Decided, BlendError> {
    geom_core::k_stats::decide_reported(decision, margin, band).map_err(|e| escalated(site, e))
}

/// **Two readings of one decision that disagree**: `lower` decided
/// below `upper`, Zero against a definite sign or the two definite
/// signs apart. Neither answers, so the pair escalates at `site` as
/// `decision`, its margin their hull, through the funnel's straddle door
/// ([`geom_core::k_stats::straddle`]), which records it on the frame
/// under `decision`'s own name.
pub(crate) fn straddle(
    site: BlendSite,
    decision: BlendDecision,
    lower: geom_core::Decided,
    upper: geom_core::Decided,
    band: Band,
) -> BlendError {
    escalated(
        site,
        geom_core::k_stats::straddle(decision, lower, upper, band),
    )
}

/// [`classify`] gated on a definitely positive margin
/// ([`geom_core::k_stats::decide_positive`]): a decided non-positive
/// margin escalates at `site` as `decision`, carrying the margin it was
/// decided on, on the frame's log beside the verdict.
pub(crate) fn classify_positive<T: Decide>(
    site: BlendSite,
    decision: BlendDecision,
    margin: Margin<T>,
    band: Band,
) -> Result<(), BlendError> {
    geom_core::k_stats::decide_positive(decision, margin, band).map_err(|e| escalated(site, e))
}

/// A margin one of the battery's [`BlendDecision`]s classified
/// **definitely**, carried with what the classifier saw, the band it
/// was judged against, and the sign it decided.
///
/// A bare `f64` in a refusal payload says none of that. It does not
/// say which predicate measured it, so the quantity has to be inferred
/// from the variant it arrived in; it does not say what band made the
/// reading a refusal, so the number is unscaled against the run that
/// produced it; and at the interval scalar a margin is an ENCLOSURE,
/// so projecting it to one end reports a bracket endpoint as though it
/// were the reading. This is the definite twin of [`Indeterminate`]:
/// the same three facts, plus the sign, for the case where the
/// classifier DID decide.
///
/// Only a value of this type is rendered as "the margin". A lever arm,
/// a gap, a radius or a requested size is a different number and keeps
/// its own field and its own word.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClassifiedMargin {
    /// The `k_stats` name of the predicate that classified it — the
    /// same name the telemetry corpus carries, and the same one an
    /// escalation out of that door reports.
    pub predicate: geom_core::Predicate,
    /// What the classifier saw: the value at the `f64` scalar, the
    /// enclosure at the interval scalar. Never a projection to one end
    /// of a bracket.
    pub reading: MarginDiag,
    /// The band the reading was judged against.
    pub band: Band,
    /// The sign the classifier decided. A definite decision is what
    /// separates this payload from [`BlendError::Escalated`]'s, so
    /// "decided Zero" and "decided Negative" stay distinguishable here
    /// instead of being inferred from the number.
    pub sign: Sign,
}

impl fmt::Display for ClassifiedMargin {
    /// Rendered as `geom_core::IndeterminatePayload` renders its twin:
    /// the same `{:e}` spelling for the reading and for both band
    /// thresholds, so the definite and the indeterminate halves of one
    /// predicate's vocabulary read alike in a log.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (zero, escalate) = (self.band.zero(), self.band.escalate());
        let reading = self.reading;
        match reading.kind() {
            MarginKind::Value => write!(f, "margin {reading:e} m")?,
            MarginKind::Enclosure => write!(f, "margin enclosure {reading:e} m")?,
            // Unreachable from a definite decision — the classifier
            // escalates poison instead of deciding it — and rendered
            // rather than asserted, because a payload that cannot be
            // printed is worse than one that prints an impossibility.
            MarginKind::Invalid => write!(f, "margin invalid (NaN or a refused enclosure)")?,
        }
        write!(
            f,
            " ({} decided {}; band ({zero:e}, {escalate:e}))",
            self.predicate, self.sign
        )
    }
}

impl ClassifiedMargin {
    /// What was `decided`, judged against `band`: the one place this
    /// module's deciders turn a verdict into a refusal payload.
    pub(crate) fn of(decided: geom_core::Decided, band: Band) -> Self {
        Self {
            predicate: decided.predicate,
            reading: decided.margin,
            band,
            sign: decided.sign,
        }
    }

    /// The refused arm this verdict is, for the decision's one ending
    /// ([`BlendDecision::recourse`]): a decided Zero is band-decided,
    /// carrying its reading and band; a definite sign is sign-certain.
    #[must_use]
    pub fn arm(self) -> RefusedArm<'static> {
        match self.sign {
            Sign::Zero => RefusedArm::Zero(Classified {
                margin: self.reading,
                band: self.band,
                predicate: self.predicate,
            }),
            Sign::Positive | Sign::Negative => RefusedArm::SignCertain(None),
        }
    }
}

/// **Why a link's support pair has no arm** in its verb's table
/// ([`BlendError::SpineUnsupported`], [`BlendError::ChamferArmUnsupported`]).
/// One recourse serves both, since each verb's names the kinds it covers
/// and the axis they must share; what differs is the fact the refusal
/// was decided on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PairMiss {
    /// The pair's surface kinds have no row in the table. Read off the
    /// stored kinds: nothing was measured.
    Kinds,
    /// The pair's kinds have a row, whose spine needs the two supports
    /// to share one axis of revolution or one ruling, and
    /// `BlendDecision::SupportCoaxiality` decided their departure from it
    /// nonzero.
    NotCoaxial(ClassifiedMargin),
}

impl fmt::Display for PairMiss {
    /// Empty for [`PairMiss::Kinds`], whose payload's `supports` says it
    /// all; the margin, after it, for a coaxiality refused.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kinds => Ok(()),
            Self::NotCoaxial(margin) => write!(f, "; {margin}"),
        }
    }
}

/// A companion quantity a refusal states as a FACT beside the margin —
/// a gap, a lever arm — rendered as the measurement it is.
///
/// A display adapter, not a payload type: the fields themselves stay
/// [`MarginDiag`], which is geom-core's own shape for "what a reading
/// looks like at this scalar". Plain (non-`{:e}`) numbers here on
/// purpose — these read inside an English sentence ("are 0.1 m
/// apart"), whereas the classified margin's `{:e}` belongs to the
/// predicate vocabulary it shares with its twin.
struct Measured(MarginDiag);

impl fmt::Display for Measured {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.kind() {
            MarginKind::Value | MarginKind::Enclosure => write!(f, "{}", self.0),
            MarginKind::Invalid => f.write_str("an invalid (NaN or refused)"),
        }
    }
}

/// Where a blend escalation happened — the payload half of the
/// two-tolerance shape (D4 ¶1 addendum): one message and one recourse
/// per user situation, margins riding along as data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendSite {
    /// At one link: where its faces meet, and at a contact which void
    /// crescent (the first on an edge).
    Link {
        /// Where the link's two faces meet.
        meet: Meet,
        /// Which crescent at a contact.
        crescent: Crescent,
    },
    /// At one junction between consecutive links.
    Joint {
        /// The junction vertex.
        vertex: VertexKey,
    },
    /// Over the chain as a whole (closure, spine).
    Chain,
}

/// The site names itself in prose.
///
/// Two of the three variants carry a field, so a `Debug` rendering of
/// this type carries the field-brace fingerprint `" { "` that
/// `pncad-py`'s prose gate rejects — and that gate is a live
/// `debug_assert` on every Python raise, in every profile. A refusal
/// that reaches a user through the bindings must therefore render the
/// site through this impl, never through `Debug`.
///
/// Each arm is the noun phrase that follows "at", so a composing
/// sentence supplies the preposition and nothing else.
impl BlendSite {
    /// The site of the link at `edge`.
    #[must_use]
    pub fn edge(edge: EdgeKey) -> Self {
        Self::Link {
            meet: Meet::Edge(edge),
            crescent: Crescent::First,
        }
    }
}

impl fmt::Display for BlendSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Link {
                meet: Meet::Edge(_),
                ..
            } => f.write_str("an edge"),
            Self::Link {
                meet: Meet::Contact(_),
                ..
            } => f.write_str("a line contact"),
            Self::Joint { .. } => f.write_str("a vertex"),
            Self::Chain => f.write_str("the chain"),
        }
    }
}

/// **Why a line contact's band is not built**
/// ([`BlendError::ContactUnbuilt`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactUnbuilt {
    /// The pair is not one of the body's contact records.
    Unrecorded,
    /// A cell of the pair is a vertex: the touch is at a point, not
    /// along a line.
    NotALine,
    /// A side is an edge between two surfaces, a crease: the touch is
    /// transverse, and its notches' carve is not built.
    Transverse,
    /// The touch is not along a straight line the arms read: two
    /// cylinders, a cylinder and a plane, or a straight edge on either
    /// side. (A skew pair touches at a point, and refuses as
    /// [`ContactUnbuilt::Ends`].)
    Line,
    /// The body does not record the touch's two ends: at each, a touch
    /// of the two sides' boundary cells where both pieces stop, or of the
    /// stopping side's boundary cell with the other side's face where
    /// that piece runs on past the end.
    Ends,
    /// A side that runs on past an end is an edge, a seam of its surface
    /// on the line: the trim across its wall would cross the seam at the
    /// touch, which is not built.
    RunsOnASeam,
    /// An end does not run into one plane face per side that stops
    /// there, a cap is
    /// decided oblique to the line, or the two caps are decided not one
    /// plane over their extent (`BlendDecision::ContactCapsOnePlane`). Caps
    /// that pass are one plane whichever stored planes they wear.
    Caps,
    /// A piece the contact touches is a piece of another meet in the
    /// same request; the contact's carve is planned on the body as it
    /// stands, and is not built on a body another carve has changed.
    Shared,
    /// A band's foot, or the touch where the line ends, falls on a
    /// vertex of a support's rim at a cap (a seam within the tolerance of
    /// it), where the rim is not split; or a seam of a wall running on
    /// past an end stands between the line and a foot of the band's trim
    /// across it, or within the tolerance of that foot
    /// (`BlendDecision::RingClearance`).
    Foot,
    /// Making a support one face again merges it across an edge another
    /// contact's record holds a touch on, and that record cannot be read
    /// on the merged face: a ball resting on the seam merged away touches
    /// the merged wall at a point. A line's record is read again there, so
    /// pieces in a row, every seam on a touch, blend in any order.
    Held,
}

impl ContactUnbuilt {
    /// The reason, as the clause after "the contact".
    #[must_use]
    pub const fn says(self) -> &'static str {
        match self {
            Self::Unrecorded => "is not one of the body's contact records",
            Self::NotALine => "touches at a point, not along a line",
            Self::Transverse => {
                "is a transverse touch, a crease on one side, whose notches' band is not built"
            }
            Self::Line => {
                "does not touch along a straight line between two cylinders, \
                 a cylinder and a plane, or a straight edge"
            }
            Self::Ends => "has no two recorded ends where its line leaves the two pieces' faces",
            Self::RunsOnASeam => {
                "runs on past an end along a seam of one piece, across which the trim over its \
                 wall is not built; draw that piece with its seam off the touch"
            }
            Self::Caps => {
                "does not end in one plane face on each side, the two caps one plane square to \
                 the line through the touch across their whole extent"
            }
            Self::Held => {
                "would merge a support across an edge another contact's record holds, and that \
                 record cannot be read on the merged face; blend that contact first, or, where it \
                 refuses too, draw a piece with its seam off the touch"
            }
            Self::Foot => {
                "has a band foot, or its touch's end, on a vertex of a support's rim (a seam within \
                 the tolerance of it), where no rim is split, or a seam of a wall running on past \
                 an end between the line and a foot of the trim across it; move the seam off it, \
                 or change the size"
            }
            Self::Shared => {
                "shares a piece with another contact or edge in the same request; \
                 blend them one request at a time"
            }
        }
    }
}

/// **A band end the blend does not build**, the refusal
/// [`BlendError::UnbuiltEnd`] carries: one tag per reason, each carrying
/// only its own site. What a band's end is where it IS built (the corner
/// patch, the cut-off, the mitre, the overrun) is the battery's private
/// verdict, so no tag here names a built end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UnbuiltEnd {
    /// The band ends at a vertex of valence other than three, where the
    /// rolling ball's contact set is not a spherical triangle and no end
    /// rule applies.
    Valence {
        /// The vertex the band ends at.
        vertex: VertexKey,
        /// Its edge valence.
        valence: usize,
    },
    /// The band ends at a trihedron whose support normals are
    /// definitely dependent (a flat or degenerate trihedron): its three
    /// distance conditions determine no centre, and its trimline
    /// crossings no patch.
    DependentNormals {
        /// The vertex the band ends at.
        vertex: VertexKey,
        /// `|det(n₁, n₂, n₃)|·r`, as `BlendDecision::CornerIndependence`
        /// decided it; `None` where the corner ball's chart found its
        /// feet dependent instead, whose frame door reports no reading.
        margin: Option<ClassifiedMargin>,
    },
    /// The band ends where a CHART SEAM crosses an otherwise smooth rim:
    /// the two edges continuing the rim carry the same support pair, and
    /// the others are co-surface seam meridians of those supports. Not a
    /// corner: the surface is smooth through the point, and what helps
    /// is asking for the rim whole.
    Seam {
        /// The seam vertex.
        vertex: VertexKey,
    },
    /// An edge at the band's end does not resolve as a link of this
    /// blend, so the end's configuration cannot be read.
    Indeterminate {
        /// The vertex the band ends at.
        vertex: VertexKey,
    },
    /// A band would end against a curved face.
    CurvedEndFace {
        /// The vertex the band ends at.
        vertex: VertexKey,
    },
    /// A band about a circular rim would end against a plane face that
    /// is not square to the rim there, so does not hold the rim's axis:
    /// it cuts the band in a curve with no stored carrier (a torus's
    /// spiric), or a frustum in a conic its feet's chord is not.
    ObliqueEndFace {
        /// The vertex the band ends at.
        vertex: VertexKey,
        /// The sine between the end face's normal and the rim's tangent,
        /// levered at the end section's reach from the vertex, as
        /// `BlendDecision::CapTransverse` decided it.
        margin: ClassifiedMargin,
    },
    /// A straight band's trimline meets its end face's plane past the
    /// rim, so its foot lands inside a face.
    FootInsideAFace {
        /// The vertex the band ends at.
        vertex: VertexKey,
    },
    /// Two band ends set their feet along one edge, which is too short
    /// for them: the feet cross or coincide.
    FeetCross {
        /// The edge both feet stand on.
        edge: EdgeKey,
        /// The feet's separation in metres, negative where they cross,
        /// as `BlendDecision::CutOffFeet` decided it: along a straight link's
        /// trimline, the distance from the first foot to the second; on
        /// a rim two cut-offs share, the parameter span between them
        /// times the rim carrier's speed floor, whose size bounds the
        /// distance along the rim from below (the distance itself on a
        /// line or a circle, whose speed is constant).
        margin: ClassifiedMargin,
    },
    /// Two bands turn at a vertex, one of them about a circular rim, and
    /// their trims on the face they share no longer cross at this size: the
    /// bands have come apart, and the face between them is gone.
    BandsApart {
        /// The vertex the two bands turn at.
        vertex: VertexKey,
        /// The size below which the trims cross here and go round the whole
        /// face, in metres: where another corner of it closes first, that.
        below: f64,
        /// How far the two rims' offsets overlap on the shared face, as
        /// `BlendDecision::TurnTrims` decided it.
        margin: ClassifiedMargin,
    },
    /// The trims on a face no longer go round what is left of it: one runs
    /// backwards, its two ends having passed one another, or two cross that
    /// are not turning there. The bands leave nothing of the face, or leave it in
    /// pieces (`closing`).
    FaceCloses {
        /// An edge whose trim runs backwards, or crosses another's.
        edge: EdgeKey,
        /// The size below which the trims go round the face.
        below: f64,
        /// How long the trim is, or how far short of crossing the other it
        /// stops, in metres, as `BlendDecision::FaceTrims` decided it.
        margin: ClassifiedMargin,
    },
    /// Two bands turn at a vertex, one of them about a circular rim, and
    /// the two edges cross there by no more than the tolerance: they are as
    /// good as tangent, though their directions say that they turn, and no
    /// size changes it.
    NearlyTangent {
        /// The vertex the two bands turn at.
        vertex: VertexKey,
    },
    /// Two bands turn at a vertex, one of them about a circular rim, and
    /// they cross there too close to tangent for the curve that they meet
    /// along to be certified at this tolerance: the two edges are nearly
    /// tangent at the vertex, or the bands are about to come apart at this
    /// size, or the tolerance is coarse. Where the trims cross two fillets
    /// touch, at any angle of the edges, and that angle is how fast they
    /// part from there; two chamfers cross at an angle all along.
    SeamUnread {
        /// The vertex the two bands turn at.
        vertex: VertexKey,
        /// Which verb's bands they are.
        kind: BlendKind,
    },
    /// Two bands turn at a vertex, one of them about a circular rim, and
    /// the walls below them lean differently off the face they share: one
    /// band would run on past the other's end.
    WallsLeanApart {
        /// The vertex the two bands turn at.
        vertex: VertexKey,
        /// The distance between the two bands' ends on the seam, as
        /// `BlendDecision::TurnWallsLean` decided it.
        margin: ClassifiedMargin,
    },
    /// All three edges of a vertex requested, one of them about a circular
    /// rim, and they do not round one way. Between flat faces that corner is
    /// built; here it is not.
    RoundMixedCorner {
        /// The vertex the three bands end at.
        vertex: VertexKey,
        /// The edge that rounds the other way.
        odd: OddEdge,
    },
    /// A band would have to stop where its edge runs on smoothly: into an
    /// unrequested edge tangent to its support, or, at a vertex whose
    /// edges round both ways, into the odd edge's cut-off arc.
    RunOut {
        /// The vertex the band would stop at.
        vertex: VertexKey,
        /// The unrequested edge it would run into.
        unrequested: EdgeKey,
        /// At a vertex whose edges round both ways, the edge that rounds
        /// the other way.
        odd: Option<OddEdge>,
    },
}

/// **The odd edge of a vertex whose three edges round both ways**: the
/// one whose convexity differs from the other two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OddEdge {
    /// The odd edge.
    pub edge: EdgeKey,
    /// Its convexity.
    pub convexity: Convexity,
}

impl UnbuiltEnd {
    /// The recourse sentence that is true of this tag.
    #[must_use]
    pub fn recourse(self) -> &'static str {
        match self {
            Self::Seam { .. } => FILLET3_SEAM_VERTEX_RECOURSE,
            Self::DependentNormals { .. } => FILLET3_CORNER_INDEPENDENCE_RECOURSE,
            Self::FeetCross { .. } => FEET_CROSS_RECOURSE,
            Self::FootInsideAFace { .. } => FOOT_INSIDE_A_FACE_RECOURSE,
            Self::ObliqueEndFace { .. } => OBLIQUE_END_FACE_RECOURSE,
            Self::BandsApart { .. } => BANDS_APART_RECOURSE,
            Self::FaceCloses { .. } => FACE_CLOSES_RECOURSE,
            Self::NearlyTangent { .. } => NEARLY_TANGENT_RECOURSE,
            Self::SeamUnread { kind, .. } => match kind {
                BlendKind::Fillet => FILLET_SEAM_UNREAD_RECOURSE,
                BlendKind::Chamfer => SEAM_UNREAD_RECOURSE,
            },
            Self::WallsLeanApart { .. } => WALLS_LEAN_APART_RECOURSE,
            Self::RoundMixedCorner { .. } => ROUND_MIXED_CORNER_RECOURSE,
            Self::RunOut { odd: Some(_), .. } => FILLET3_MIXED_CORNER_RECOURSE,
            Self::Valence { .. }
            | Self::Indeterminate { .. }
            | Self::CurvedEndFace { .. }
            | Self::RunOut { odd: None, .. } => FILLET3_CORNER_RECOURSE,
        }
    }

    /// The decision this tag was refused on and the margin it decided,
    /// where the tag carries one: its ending is that decision's, led by
    /// [`Self::recourse`]. The margin names its predicate too, and the
    /// two are held to one decision here.
    fn decided(self) -> Option<(BlendDecision, ClassifiedMargin)> {
        let (decision, margin) = match self {
            Self::DependentNormals {
                margin: Some(margin),
                ..
            } => (BlendDecision::CornerIndependence, margin),
            Self::FeetCross { margin, .. } => (BlendDecision::CutOffFeet, margin),
            Self::ObliqueEndFace { margin, .. } => (BlendDecision::CapTransverse, margin),
            Self::BandsApart { margin, .. } => (BlendDecision::TurnTrims, margin),
            Self::FaceCloses { margin, .. } => (BlendDecision::FaceTrims, margin),
            Self::WallsLeanApart { margin, .. } => (BlendDecision::TurnWallsLean, margin),
            Self::Valence { .. }
            | Self::DependentNormals { margin: None, .. }
            | Self::Seam { .. }
            | Self::Indeterminate { .. }
            | Self::CurvedEndFace { .. }
            | Self::FootInsideAFace { .. }
            | Self::NearlyTangent { .. }
            | Self::SeamUnread { .. }
            | Self::RoundMixedCorner { .. }
            | Self::RunOut { .. } => return None,
        };
        debug_assert_eq!(
            margin.predicate,
            decision.predicate(),
            "{self:?} ends as {decision:?}'s refusal"
        );
        Some((decision, margin))
    }
}

impl fmt::Display for UnbuiltEnd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Valence { valence, .. } => {
                write!(f, "a band would end at a valence-{valence} vertex")
            }
            Self::DependentNormals { margin, .. } => {
                f.write_str("a band would end at a trihedron with dependent support normals")?;
                match margin {
                    Some(margin) => write!(f, " ({margin})"),
                    None => Ok(()),
                }
            }
            Self::Seam { .. } => write!(
                f,
                "a band would end at a chart-seam vertex on a smooth rim, which is not a \
                 corner at all"
            ),
            Self::Indeterminate { .. } => write!(
                f,
                "an edge at a band's end does not resolve as a link of this blend, so the \
                 end's configuration cannot be read"
            ),
            Self::CurvedEndFace { .. } => f.write_str(END_FACE_CURVED),
            Self::ObliqueEndFace { margin, .. } => write!(
                f,
                "a blend along a round edge would have to stop against a flat face that does \
                 not hold the edge's axis ({margin})"
            ),
            // A cut-off whose trimline runs past the end face's rim into
            // the support: a band running into a wall or a step.
            Self::FootInsideAFace { .. } => f.write_str(
                "the band's trimline meets its end face's plane past the rim, so its foot \
                 lands inside a face",
            ),
            // Two cut-offs' feet on the rim they share, or a straight
            // link's two ends' feet along it.
            Self::FeetCross { margin, .. } => write!(
                f,
                "two band ends set their feet along one edge, which is too short for them: \
                 the feet cross or coincide ({margin})"
            ),
            Self::BandsApart { below, margin, .. } => write!(
                f,
                "the bands of two edges that meet at a corner come apart on the face they \
                 share: a whole face is left there only below {} ({margin})",
                Told::at_most_figures(below, geom_core::Dimension::Length, 3)
                    .told_in(Notation::CANONICAL)
            ),
            Self::FaceCloses { below, margin, .. } => write!(
                f,
                "the bands meet across a face that they stand on, so no whole face is left \
                 between them: one is left only below {} ({margin})",
                Told::at_most_figures(below, geom_core::Dimension::Length, 3)
                    .told_in(Notation::CANONICAL)
            ),
            Self::NearlyTangent { .. } => f.write_str(
                "the two edges that meet at a corner are too near tangent there to turn from one \
                 onto the other, and too far from it to run on as one",
            ),
            Self::SeamUnread { .. } => f.write_str(
                "the bands of two edges that meet at a corner cross there too close to tangent \
                 for the curve that they meet along to be certified at this tolerance",
            ),
            Self::WallsLeanApart { margin, .. } => write!(
                f,
                "the walls below a round edge and the one it meets at a corner lean differently \
                 off the face they share, so one band would run on past the other ({margin})"
            ),
            Self::RoundMixedCorner { .. } => f.write_str(
                "all three edges of a mixed corner with a round edge are requested: one of them \
                 rounds the opposite way to the other two",
            ),
            Self::RunOut { odd: None, .. } => f.write_str(PARTIAL_TANGENT_RUN),
            Self::RunOut { odd: Some(_), .. } => {
                f.write_str("the band would stop where its edge runs smoothly into a cut-off arc")
            }
        }
    }
}

/// The text of [`UnbuiltEnd::RunOut`] without an odd edge: part of a
/// tangent run, the band stopping where its edge runs on smoothly into
/// the next edge of its outline, which the request leaves out
/// (`work/band/a-smooth-outline-filleted-in-part-stops-at-a-tangent-junction.md`).
/// The tag names that edge, and the recourse asks for the whole run.
pub const PARTIAL_TANGENT_RUN: &str = "the band would stop where its edge runs smoothly on into \
     an edge the request leaves out, against a face tangent to its support";

/// The text of [`UnbuiltEnd::CurvedEndFace`]: a band, straight or about
/// an axis, ending at a curved end face.
pub const END_FACE_CURVED: &str = "a blend would have to stop against a curved \
     face, which is not supported yet; it can stop against a flat face";

/// The recourse sentence for every radius/curvature situation (D4 ¶1
/// addendum: one recourse per user situation, shared by the definite
/// and escalated arms so the text can never drift apart).
///
/// Ball language kept deliberately: curvature headroom is a
/// rolling-ball fact, metered on no chamfer run
/// ([`run_battery_for`] gates the predicate on the kind), so
/// only a fillet caller ever reads this sentence.
pub const FILLET3_RADIUS_RECOURSE: &str =
    "reduce the fillet radius, or blend a support with more curvature headroom";
/// The lever of `BlendDecision::Size`: a radius or setback the run's tolerance
/// cannot tell from zero builds no band, so the way out is a larger one.
pub const FILLET3_SIZE_RECOURSE: &str = "supply a larger radius or setback";
/// The recourse for a contact edge whose second-order separation the
/// must-carry rule finds in band (`geom_brep::WedgeRead::SecondOrder` at the
/// surgery's description pass). The margin the rule meters is
/// `|κ_rel|·arm²/2` with `arm = min(curvature arm of either surface,
/// the edge's extent)`, so the blend radius levers it three ways, and
/// the sentence names every branch because a recourse must be true at
/// every site its tag can fire: on a plane support the
/// arm is `r` and the margin `r/2`, growing with the radius; on a
/// support curving AWAY from the band (the sum branch) it is
/// `(1 + r/R)·r/2`, which also grows with `r` and has no peak; on a
/// support of curvature radius `R` curving the band's own way (the
/// difference branch) it is `(1 − r/R)·r/2`, which peaks at `r = R/2`
/// — and every ratio the clearance screen admits on a cylinder sits
/// PAST that peak, so there only a smaller radius raises it; on a slim
/// corner arc the arm is the arc's extent `r·θ`, the margin
/// `≈ θ²·r/2`, and a smaller radius drops it under ε, where the rule
/// stores the conventional description and the body builds — so the
/// sentence says "builds conventionally" there, never "raises it".
/// Measured, one row per site kind:
/// `contact_edge_must_carry::the_contact_recourse_is_followable_at_each_site_kind`,
/// `review_contact_edge_must_carry_r2_probes::r2_the_recourse_names_the_peak_and_the_smaller_radius_past_it`,
/// `review_contact_edge_must_carry_r1_probes::r1_a_sphere_supported_rim_in_the_octave_refuses_typed_at_the_annulus_door`.
/// Ball language kept: only a fillet mints a tangential contact.
pub const FILLET3_CONTACT_RECOURSE: &str = "change the radius: larger on a plane support or one curving away from the \
     band; smaller on one curving the band's way (past the margin's peak), or on a slim \
     corner arc, which builds conventionally; or blend a larger feature";
/// The recourse for a contact edge whose first-order arm the must-carry
/// rule finds in band (`geom_brep::WedgeRead::Arm`, `BlendDecision::ContactArm`):
/// the arm is the shorter of the edge's extent and its faces' radii of
/// curvature, and the band's radius is one of those radii and sets a
/// corner arc's extent.
pub const FILLET3_CONTACT_ARM_RECOURSE: &str = "enlarge the radius, or blend a longer edge, so \
     every edge where the band touches a face is clearly longer than the tolerance and no face \
     curves tightly beside it";
/// The recourse for a contact edge whose first-order wedge the
/// must-carry rule finds in band (`geom_brep::WedgeRead::Wedge`,
/// `BlendDecision::ContactWedge`): the band is built tangent to the
/// faces it touches, so a wedge it cannot call smooth is the
/// construction's precision against the faces' own.
pub const FILLET3_CONTACT_WEDGE_RECOURSE: &str = "change the radius, or blend a larger \
     feature, so the band meets every face it touches clearly tangentially";
/// **A blend lever's words** ([`BlendLever::words`]), as literals: the
/// one spelling the pane's lever and the text door's sentence
/// ([`clearance_recourse`]) are both made from.
macro_rules! lever_words {
    (size) => {
        "reduce the blend size"
    };
    (geometry) => {
        "enlarge the face, or move the face the band reaches clear of it"
    };
    (earlier) => {
        "blend before the feature it meets, re-picking the edges there"
    };
    (split) => {
        "blend the edges that touch one another in one blend, and the others in the next, made on \
         its result"
    };
    (rim) => {
        "pick every edge of this rim, so that the blend goes all the way round it"
    };
    (corner) => {
        "pick every edge at the corner where the band ends, or, where its edges round both ways, \
         the one that rounds unlike the other two alone"
    };
}

/// The recourse for a support face whose survival the clearance screen
/// cannot certify, or a face the band's material reaches. Both verbs
/// meter clearance (each on its own setbacks), so the sentence names the
/// blend size, which is the fillet's radius or the chamfer's setback.
/// The reorder leg is argued in `crates/sweep/README.md` (predicate 2).
pub const FILLET3_CLEARANCE_RECOURSE: &str = concat!(
    lever_words!(size),
    "; ",
    lever_words!(geometry),
    "; or ",
    lever_words!(earlier)
);

/// The split's words, where it was built and shown to work
/// ([`ClearanceFit::builds_apart`]): the screen meters both setbacks
/// against the SOURCE face at once, and blends made one after another
/// re-meter each chain against the face the carve before actually left,
/// which is exact where the one-call screen is conservative. Where the
/// geometry really collides the second is refused too, so it is not said
/// of a refusal it has not been shown of.
pub const FILLET3_CLEARANCE_SPLIT_RECOURSE: &str = lever_words!(split);
/// The recourse for a convexity sign in band: an edge whose supports
/// meet neither at a definite angle nor definitely tangent, so whether it is
/// a corner to blend is undecided. Such an edge is legal (DESIGN `[edges]`),
/// and a line typed a hair off an arc's tangent makes one. Both verbs
/// meter the dihedral, so it speaks of the blend, not the ball.
pub const FILLET3_WEDGE_RECOURSE: &str = "make the edge's faces meet exactly tangent, or turn the joint more so \
     that they meet at a definite corner, or leave the edge out of the request";
/// The recourse for a fillet at a cusp or slit whose supports do not
/// open wide enough for the ball ([`BlendDecision::KnifeRoom`]): the
/// ball's centre lies where the supports' offsets cross, away from the
/// edge, and a radius past the room the crescent opens to has no such
/// crossing.
pub const FILLET3_KNIFE_RECOURSE: &str = "reduce the fillet radius until the ball fits in the crescent between the \
     cusp's or slit's faces, or leave that edge out of the request";
/// The recourse for a rim whose supports leave the ball no path along
/// it ([`BlendDecision::BallRoom`]): the ball's centre lies where the
/// supports' offsets cross, and past some radius they do not. A smaller
/// one always has room, since at a radius near zero the offsets cross
/// near the rim, at the angle the faces meet at.
pub const FILLET3_BALL_ROOM_RECOURSE: &str = "reduce the fillet radius until a ball of it rolls along the edge \
     touching both faces, or leave that edge out of the request";
/// The recourse for a rim whose supports leave a chamfer's band no room
/// ([`BlendDecision::ChamferRoom`]). Where the faces meet at an angle a
/// smaller setback always has some, since near the rim both are nearly
/// flat. At a cusp they leave the rim together, and it is a larger one
/// that parts the two feet.
pub const CHAMFER_ROOM_RECOURSE: &str = "change the chamfer's setback until both faces run that \
     far from the edge with the chamfer between them: a smaller one, or at a cusp a larger one; \
     or leave that edge out of the request";
/// The recourse for a chamfer round an axis too nearly flat, or too
/// nearly a cylinder, to say which it is ([`BlendDecision::ChamferForm`]).
pub const CHAMFER_FORM_RECOURSE: &str = "change the chamfer's setback so its two edges stand \
     clearly apart along the axis and off it, or exactly level or one above the other";
/// The lever of `BlendDecision::ContactsApart`.
pub const GROWTH_CONTACTS_RECOURSE: &str =
    "reduce the radius or setback, or leave that edge out of the request";
/// The lever of `BlendDecision::SetbackFold`.
pub const GROWTH_FOLD_RECOURSE: &str = "reduce the chamfer setback until its flat no longer folds, or leave that edge out of the \
     request";
/// The lever of `BlendDecision::SetbackRoom`.
pub const GROWTH_SETBACK_RECOURSE: &str =
    "reduce the chamfer setback, or leave that edge out of the request";
/// The recourse for a requested edge whose two faces lie against each
/// other along it with their material on opposite sides, a lamina
/// ([`UnsettledWedge::Lamina`]): no radius has room between them. Tier 3
/// refuses such a body, so no valid operand reaches it.
pub const FILLET3_LAMINA_RECOURSE: &str = "leave that edge out of the request: its two faces lie against each other \
     along it, so no ball has room between them";
/// The recourse for a requested edge whose faces meet at a convex corner
/// along part of it and a concave one along the rest
/// ([`geom_brep::MixedStations::Sign`]): no constant-radius ball rolls
/// through the turn, and the request names the edge whole.
pub const FILLET3_WEDGE_TURN_RECOURSE: &str = "leave that edge out of the request: its faces turn from a convex corner to \
     a concave one along it, and no ball of one radius rolls through the turn";
/// The recourse for a requested edge whose faces meet smoothly along it
/// and whose second-order separation is in band
/// ([`BlendDecision::LinkBend`]): whether the faces curve apart there is
/// what is undecided, so the followable lever is the request itself.
pub const FILLET3_LINK_BEND_RECOURSE: &str = "leave that edge out of the request: its faces meet smoothly along it, and \
     whether they curve apart there is too near to read";
/// The recourse for a cusp or slit whose faces do not open measurably
/// apart ([`BlendDecision::KnifeEnd`]): no radius has room between
/// them, so it does not offer a smaller one. The fold refuses a definite
/// zero end as in band, so the sentence serves the reading where the
/// edge's side is not decided.
pub const FILLET3_KNIFE_END_RECOURSE: &str = "leave that cusp or slit out of the request: its faces do not open measurably \
     apart, so no ball has room between them";
/// The recourse for a spine the rolling ball's own envelope folds on.
/// Ball language kept deliberately: spine regularity is a rolling-ball
/// fact, metered on no chamfer run.
///
/// The followability suite does not follow this sentence yet: on its one
/// closed-form curved spine an earlier screen answers first
/// (`blend_recourse_followability::the_spine_recourse_has_no_witness_in_this_suite_the_clearance_screen_answers_first`).
pub const FILLET3_SPINE_RECOURSE: &str =
    "reduce the fillet radius below the spine's own curvature radius";
/// The recourse for a chain that is not G1 where a curved link meets
/// another at a definite turn that no plan builds — the two round
/// opposite ways, or the face they share is curved, any other definite
/// turn being two chain ends instead — and for an in-band reading at any
/// junction. Held to it by
/// `blend_recourse_followability::the_chain_recourse_is_followed_by_a_tangent_continuous_chain`,
/// which follows it to a whole smooth rim that carves.
pub const FILLET3_CHAIN_RECOURSE: &str = "supply a connected chain that is tangent-continuous \
     wherever a curved link meets another, a whole smooth rim for instance; split the request \
     only at a genuine tangent break";
/// The recourse for a convexity sign flip along a chain.
///
/// **No fixture in the followability suite reaches this sentence.**
/// Its PREMISE: every G1 chain the doors express is a rim, and a rim's
/// convexity is uniform, so a body that mixes convexity mixes it at a
/// CORNER — which answers with [`FILLET3_CORNER_RECOURSE`] first. The
/// premise is about what the DOORS can express today; a chain door that
/// admitted a non-rim G1 run would be where the witness comes from.
/// Measured by
/// `blend_recourse_followability::the_convexity_recourse_has_no_witness_in_this_suite`.
pub const FILLET3_CONVEXITY_RECOURSE: &str =
    "split the chain at the convexity flip and blend each run separately";
/// The recourse for an end no band builds. It names the ends that DO
/// carve: all three edges where they round alike, two that round alike
/// (meeting in the mitre where their feet on the third edge are one point,
/// the far band overrunning it where they stand clearly apart), and one
/// alone; and it asks for the whole of a smooth run, since a band that
/// stops where its edge runs on tangentially into an unrequested one stops
/// against a face tangent to it, which no end builds. "In one operation"
/// answers the four-edge vertex a mitre leaves where the third edge ends:
/// that edge blended in a later call ends at a valence-4 vertex, and
/// requested in the mitre's own call it builds the corner patch instead.
///
/// Both doors render it and it fires on either material side, so it names
/// the band's shape rather than either verb. Held to it by
/// `blend_recourse_followability::the_corner_recourse_names_a_fully_requested_uniform_corner_that_builds`
/// and `band_planar_cut_off`, which build each end it names.
pub const FILLET3_CORNER_RECOURSE: &str = "end the blend at a flat-faced corner, \
     blending all three edges where they round alike, two that round alike meeting on the third \
     or clearly apart, or one ending at a flat face, requesting its whole smooth run, in one \
     operation";
/// The recourse of [`UnbuiltEnd::FeetCross`]: the size is too large for
/// the edge the feet stand along, so a smaller one, or a longer edge,
/// parts them. A mixed corner's pair edge chamfered with its odd edge
/// is one such edge, its foot on `E` standing `s(1 + tan(φ/2))` along
/// it (`band_mixed_corner_odd_plus_one`).
pub const FEET_CROSS_RECOURSE: &str = "the size is too large for this edge: use a smaller size, \
     or a longer edge, so the band ends' feet along it stand apart";
/// The recourse of [`UnbuiltEnd::FootInsideAFace`]: the requests that
/// close the end instead. Every edge at the vertex ends the band in a
/// corner rather than a cut-off; followed vertex by vertex (each next
/// refusal names its own), it builds the corner's outline, as on an inset
/// boss's root edge. Where a corner whose edges round both ways leans,
/// the odd edge alone builds, and a pair edge's foot leaves the rim at any
/// size. A band's feet stand
/// off its vertex in proportion to its size, so a smaller one draws feet
/// that stand just past the rim back onto it. Held to it by
/// `blend_recourse_followability::the_foot_inside_a_face_recourse_names_a_request_that_builds`.
pub const FOOT_INSIDE_A_FACE_RECOURSE: &str = "request every edge at the vertex where the band \
     ends, or, at a corner whose edges round both ways, the edge rounding unlike the other two \
     alone; where its feet stand just past the rim, a smaller size draws them back onto it";
/// The recourse of [`UnbuiltEnd::ObliqueEndFace`]: a plane holding the
/// rim's axis cuts the band in the ball's own circle, or a frustum in a
/// generator, and there it builds.
pub const OBLIQUE_END_FACE_RECOURSE: &str = "end the round edge at a flat face that holds its \
     axis";

/// The recourse of [`UnbuiltEnd::BandsApart`] and the lever of
/// `BlendDecision::TurnTrims`: each band moves its trim in with its size,
/// so a smaller one brings the crossing back. Held to it by
/// `band_round_turn::the_bands_come_apart_at_the_size_the_refusal_names`.
pub const BANDS_APART_RECOURSE: &str = "use a smaller size, so the two bands still meet on the \
     face they share";
/// The recourse of [`UnbuiltEnd::FaceCloses`] and the lever of
/// `BlendDecision::FaceTrims`. Held to it by `band_face_closes`.
pub const FACE_CLOSES_RECOURSE: &str = "use a smaller size, so that some of the face is left \
     between the bands";
/// The recourse of [`UnbuiltEnd::SeamUnread`]: the bands cross at the
/// angle of their trims, which is the edges' own at size zero and closes
/// toward the largest size. No smaller size is offered: the sizes that
/// refuse at a coarse tolerance are scattered, and half the size built 5 of
/// 19 of them, where a chamfer and a tolerance of 1e-9 each built all 19. Held to it by
/// `band_round_turn::just_below_the_limit_the_seam_builds_or_says_it_is_unread`
/// and `band_round_turn::a_corner_nearly_tangent_builds_or_says_so`.
pub const SEAM_UNREAD_RECOURSE: &str = "make the two edges tangent at the corner, or turn them \
     more sharply there; where they turn sharply already, use a tighter tolerance";
/// [`SEAM_UNREAD_RECOURSE`] at two fillets: two chamfers there cross at an
/// angle all along, and build. Held to it by the same rows.
pub const FILLET_SEAM_UNREAD_RECOURSE: &str = "chamfer the two edges instead; or make them \
     tangent at the corner, or turn them more sharply there; where they turn sharply already, use \
     a tighter tolerance";
/// The recourse of [`UnbuiltEnd::NearlyTangent`]. Held to it by
/// `band_round_turn::a_corner_nearly_tangent_builds_or_says_so` and
/// `band_round_turn::an_arc_off_tangent_meets_its_sides_at_two_corners`.
pub const NEARLY_TANGENT_RECOURSE: &str = "make the two edges tangent at the corner, or turn \
     them more sharply there";
/// The recourse of [`UnbuiltEnd::WallsLeanApart`] and the lever of
/// `BlendDecision::TurnWallsLean`: walls square to the shared face end both
/// bands at one point of the edge between them, and that is the one lean the
/// corner builds over
/// (`work/band/a-round-corner-over-walls-that-lean-refuses.md`). Held to it
/// by `band_round_turn::walls_that_lean_differently_refuse`.
pub const WALLS_LEAN_APART_RECOURSE: &str = "stand both walls square to the face the edges share";
/// The recourse of [`UnbuiltEnd::RoundMixedCorner`]. Held to it by
/// `band_round_patch::a_mixed_corner_with_a_round_rim_says_so`.
pub const ROUND_MIXED_CORNER_RECOURSE: &str = "leave out the edge that rounds the opposite way";
/// The recourse of an [`UnbuiltRun`] that a support's seam makes. A seam
/// is where a wall's drawing starts, and no part of the solid, so any other
/// start gives the same solid.
pub const RUN_SEAM_RECOURSE: &str = "draw one of the two walls with its seam elsewhere round it";
/// The recourse of an [`UnbuiltRun`] that an edge beside the run makes.
pub const RUN_CUT_RECOURSE: &str = "make the feature that meets the edge there AFTER the blend \
     rather than before it";
/// The recourse of [`UnbuiltRun::Taken`].
pub const RUN_TAKEN_RECOURSE: &str = "leave that edge out of the request";
/// The recourse at a corner whose edges round both ways, requested in a
/// way that does not build ([`UnbuiltEnd::RunOut`] with its odd edge), or
/// built only square ([`BlendError::ObliqueMixedCorner`]). It names the requests
/// there that build: the odd edge alone (the cut-off; a pair edge alone
/// lands its foot inside the odd edge's face), the two edges that round
/// alike where the face they share is square to the odd edge (the
/// mitre; on an oblique one its foot lands inside a face too), and,
/// between flat faces, all three (the mixed corner) or a bevel of the
/// odd edge with one other (the other strip cut off in the odd strip's
/// plane). It says why the odd edge with one other cannot round: its
/// partner's band would have to stop where its edge runs smoothly into
/// the cut-off arc. It names neither verb, being the shared arm both
/// doors render. Measured on the flush and inset corners at 60°, 90° and
/// 120° and on an oblique `E` by
/// `band_mixed_corner_odd_plus_one::the_mixed_corner_recourse_builds_where_it_says`.
pub const FILLET3_MIXED_CORNER_RECOURSE: &str = "blend the edge that rounds the other way alone, \
     or the two that round alike where the face they share is square to it; where that face is \
     square and all are flat, blend all three, or bevel that edge with one other; it cannot round \
     with one other (a band would stop mid-run)";
/// The lever of a turn's two readings (`BlendDecision::TurnFeetGap`,
/// `BlendDecision::TurnOverrunChord`, and their straddle
/// `BlendDecision::TurnFeet`): in band, the two bands' feet on the third
/// edge are neither one point nor clearly apart, so the way out is one
/// point, clearly apart, or the corner patch, which the third edge
/// requested alongside builds. A chamfer's foot stands `d / sin φ` down
/// the third edge, so its feet also meet at supplementary face angles.
/// Feet clearly apart build the overrun, for either verb. Held to it by
/// `blend_recourse_followability::the_turn_recourse_builds_at_each_end_it_names`.
pub const FILLET3_TURN_RECOURSE: &str = "make the two bands' feet on the vertex's third edge meet \
     (equal face angles beside that edge, or for a chamfer supplementary ones), move them clearly \
     apart (a larger setback, or a more asymmetric corner), or request that edge too, which builds \
     the corner patch";
/// The lever of `BlendDecision::CapTransverse`: in band, the end is
/// between the kinds a straight edge's band builds, so the way out is
/// either kind, plainly; a round edge's band ends square alone
/// ([`UnbuiltEnd::ObliqueEndFace`]).
pub const FILLET3_CAP_TILT_RECOURSE: &str = "square the end face to the edge, where the band ends \
     in a circle, or, on a straight edge, tilt it clearly off square, where the band ends in an \
     ellipse";
/// The lever of `BlendDecision::CarrierFrame`: the band's or patch's axis or
/// seam direction is a difference that nearly cancels, which happens
/// only where its supports nearly take a configuration the gates before
/// it refuse (faces nearly opposed or nearly parallel, a rim nearly on
/// its axis), so the way out is to move them clearly off it.
pub const FILLET3_CARRIER_FRAME_RECOURSE: &str = "move the faces the blend rounds clearly off \
     meeting edge-on, back to back or along one line, so the band's surface has an axis and a \
     seam it can read";
/// The lever of `BlendDecision::EdgeRun`: the edge's two ends stand apart, but
/// over a range of parameters wide enough to hold them either side of half a
/// turn, or of each other.
pub const FILLET3_EDGE_RUN_RECOURSE: &str = "narrow the range the parameters are given over, so \
     that each new edge runs one way at every point of it";
/// The lever of `BlendDecision::CornerIndependence`, in band and on its
/// decided arm ([`UnbuiltEnd::DependentNormals`]) alike.
///
/// The corner it is read at is already trivalent and requested as some
/// end builds it, so the corner sentence's configuration clause is
/// satisfied and names nothing the decision turned on. Its margin is `|det(n₁, n₂, n₃)|·r`:
/// the determinant vanishes when the three support planes are all
/// parallel to one line, and the blend size levers it. Held to it by
/// `blend_recourse_followability::the_corner_independence_recourse_is_followed_by_each_of_its_levers`.
pub const FILLET3_CORNER_INDEPENDENCE_RECOURSE: &str = "tilt the faces meeting at the corner so the three are \
     clearly not all parallel to one line, or blend at a larger size, which the margin grows with";
/// The recourse for a chain that stops at a CHART SEAM on an otherwise
/// smooth rim. It names the request, the rim entire, and the door that
/// lists it, `topo::query::rim_of`, by its API name, since no user-facing
/// verb wraps it.
///
/// The tag's firing rule (`battery::is_seam_vertex`) is pure incidence and
/// never reads convexity, so the sentence conditions on no material side.
/// The rule must fire only where `rim_of` lists the rim through the vertex,
/// or the recourse names a door that is not there
/// (`seam_vertex_fires_only_where_rim_of_lists_the_rim`). Held to it by
/// `review_blend1_r2_probes::the_seam_vertex_recourse_is_true_at_every_site_the_tag_fires`,
/// which follows the sentence to a carve, convex and concave.
pub const FILLET3_SEAM_VERTEX_RECOURSE: &str = "request the rim whole, every arc the seam split it into (the rim query, `rim_of`, \
     lists them from any one arc), rather than stopping at the seam, a chart artifact; a \
     blend carves it as one band on either material side";
/// The recourse for a CHAIN whose shape is outside the front door of the
/// in-place composition surgery. What remains outside is an open chain with
/// a link that is neither plane–plane, ruled, nor a band of revolution
/// whose every end is a tangent junction or a plane face through its axis —
/// among them a link at a corner whose edges round both ways that is not
/// between two planes — and rims that are not circular between two coaxial
/// surfaces of revolution.
///
/// It names each termination the surgery carves: a plane–plane link
/// ends at a trivalent vertex between planes, an arc of a flat
/// face's rim at one between walls square to the face, a RULED link (a cylinder
/// with a plane or another cylinder, along the ruling they share) ends at
/// plane caps, and an arc of a latitude rim at flat faces that hold its
/// axis. The sentence rides refusals of both verbs and must not speak
/// as either (`blend6_verb_vocab`), and their closed-rim extents differ,
/// hence "where the verb covers it". Neither clause conditions on the
/// material side, which every band folds in.
///
/// "Whole" is load-bearing on a closed rim: where ONE face carries every arc of the rim,
/// the rim must be that face's whole outer cycle. A ring of that face does
/// not disqualify it, provided the band's trim contains the ring, which the
/// surgery meters under `BlendDecision::RingClearance`
/// (`ring_clearance_forms::the_bosss_top_outer_rim_carves_on_a_ringed_host`).
/// `blend_recourse_followability` follows the clause to a carve.
pub const FILLET3_ASSEMBLY_RECOURSE: &str = "blend chains of plane\u{2013}plane links and tangent \
     bands of revolution, ending at trivalent vertices between planes or upright walls, or single \
     cylinder-ruling links at TRANSVERSE CAPS. A whole latitude rim, or an arc between flat faces \
     through its axis, carves where the verb covers it, rings clear of the band's setback";
/// The recourse for a stored geometry the surgery's closed forms do not
/// cover. Everything the surgery decides is exact and stored, never
/// sampled, so a carrier outside the covered shapes refuses rather than
/// approximating.
///
/// The support forms it names are the arm table's own five kinds
/// ([`arms::BlendArm::kinds`]). The shape the surgery objects to is not
/// always one the caller requested: a support face's own ring has to be
/// carried through the blend too, and rings are read as lines and circles
/// only, which is why the sentence names the rings and the order of the
/// cuts. Witnessed by
/// `review_fillet_e2_probes::the_geometry_recourse_reaches_the_front_door_at_an_elliptical_ring`,
/// and followed to its build by
/// `blend_recourse_followability::the_geometry_recourse_names_a_ring_and_an_order_that_builds`.
pub const FILLET3_GEOMETRY_RECOURSE: &str = "the blend reads only planes, spheres, cylinders, cones \
     and tori whose edges are lines and circles \u{2014} a support face's own rings included; cut a \
     feature that leaves any other ring AFTER the blend rather \
     than before it";
/// The recourse for a ring or edge in the part of a face the blend
/// replaces: a support's strip between its edge and the trimline, or the
/// corner a convex cut-off removes from a cap (the surgery's ring
/// carry-through check). It names neither material side, because the check
/// refuses on both ([`BlendError::RingClearance`]'s `chain` says which): the
/// strip is cut away under a convex band and buried under a concave one.
///
/// A caller reaches it where the ring's closest approach to a requested
/// edge lands OFF the clearance screen's sample lattice: a sampled gap is
/// never smaller than the true one, so a setback between the two passes the
/// screen and meets this exact check
/// (`review_fillet_e2_probes::the_ring_recourse_reaches_the_front_door_off_the_sample_lattice_and_is_followable`,
/// which also follows the sentence to its build).
///
/// The reorder leg is [`FILLET3_CLEARANCE_RECOURSE`]'s.
pub const FILLET3_RING_RECOURSE: &str = "reduce the blend size, or move the feature clear of the part \
     of the face the blend replaces; if the feature came after the edge, blend before it, \
     re-picking the edges there";
/// The recourse for a feature wholly inside the material a band
/// removes or fills ([`BlendError::WhollyInside`]): the ruled outcome is
/// that the feature goes with that material, which the author can reach
/// today by deleting it; or the band can be made to clear it.
pub const FILLET3_INSIDE_RECOURSE: &str = "delete the feature, which the band's material wholly \
     contains, or reduce the blend size so the band clears it";
/// The recourse for a support pair outside the analytic-arm table. Only a
/// fillet caller reads it: the chamfer's arm table is its own early return
/// ([`BlendError::ChamferArmUnsupported`]), taken before any analytic-arm
/// classification.
///
/// The sentence names the KINDS and then the FAMILIES, in the order the
/// door tests them: kind membership first, then the shared-axis or
/// shared-ruling hypothesis (`BlendDecision::SupportCoaxiality`). Leading with
/// the symmetry would endorse a coaxial pair the table does not trace (a
/// spindle sheet's), which is refused on kind. The admitted PAIRS stay in the one roster
/// [`arm_roster`], which the payload carries where the kinds are the
/// blocker.
/// The last family is no arm's: a closed run that grows into a fillet
/// ([`grown`]), whose band is fitted.
/// `verbs_arms2_arms::the_spine_kind_recourse_names_a_family_for_every_arm`
/// ties the sentence to every fillet arm in [`arms::BlendArm::ALL`].
pub const FILLET3_SPINE_KIND_RECOURSE: &str = "use plane, sphere, cylinder, cone or ring torus supports; they must be coaxial surfaces of \
     revolution sharing a rim, or planes or cylinders sharing a ruling, or any two of them \
     sharing a closed rim; other pairs need the canal-surface blend (not implemented)";
/// The recourse for a CHAMFER over a support pair its arms do not
/// cover. Its own sentence rather than the fillet's: the chamfer's
/// missing door is its band over other curved supports, not the canal
/// surface, and the plane–sphere pair the fillet offers is not an
/// alternative here.
pub const CHAMFER_ARM_RECOURSE: &str = "chamfer edges between two planes; or, where planes, \
     spheres, cylinders, cones or ring tori share an axis, a whole rim, an arc of one between \
     flat faces through that axis, or a whole rounded outline; other curved pairs are not \
     implemented";

/// **The recourse a line contact's unbuilt band names**
/// ([`BlendError::ContactUnbuilt`]).
pub const CONTACT_UNBUILT_RECOURSE: &str = "fillet a line contact between two smooth sheets \
     (cylinders on parallel axes, or a cylinder on a plane) that ends in one plane cap on both \
     sides, square to the line, in a request of its own; or join the pieces and fillet the edge \
     between them";

/// **The recourse where a line contact's two caps at an end are not one
/// plane** (`BlendDecision::ContactCapsOnePlane` in band): a cap's plane
/// misses the touch, or is tilted off square by an angle its reach from
/// the touch makes a distance.
pub const CONTACT_CAPS_ONE_PLANE_RECOURSE: &str = "end both touching pieces flush, in one plane \
     square to the contact's line across the whole of each end face; or join the pieces and \
     fillet the edge between them";

/// **The recourse where a self-touching cap's two faces are not told
/// apart** ([`BlendError::CapTurnUnread`]): the void the touching pieces
/// enclose at the contact's end, or the cap round it, is so thin that
/// which way its loop turns is not read.
pub const CONTACT_CAP_RING_RECOURSE: &str = "widen the void the touching pieces enclose at the \
     contact's end, or the face round it, where it is thin, or join the pieces and fillet the \
     edge between them";

/// **How the body failed to hold together** where a
/// [`BlendError::BodyNotIntact`] read it, rendered by kind so the
/// refusal states only the cause its site met.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breach {
    /// The key does not resolve: the arena holds no live entity under it.
    Unresolved,
    /// A walk from the key — a loop's cycle, a vertex's orbit — did not
    /// close over keys that resolve.
    Unwalked,
    /// The keys resolved and walk, but the structure they form disagrees
    /// with the plan's or the verdict's reading of it: a cycle not flanked
    /// by the feet the plan split, a link offered to a corner it does not
    /// touch, a chain across two shells.
    Disagrees,
    /// The entity is construction scaffolding a finished body does not
    /// hold: an edge with no certified carrier (a null edge), a
    /// lone-vertex cycle, or a face with no surface yet. The one breach with a way through, and it is
    /// the advice every door gives an operand with scaffolding at rest
    /// ([`topo::SCAFFOLDING_RECOURSE`]): a direct battery
    /// caller hands in a body no door gated.
    Scaffolding,
}

/// **Why the request's radius or setback builds no band**
/// ([`BlendError::Size`]): the one mint's refusal, or the band's verdict
/// on the size it minted.
#[derive(Clone, Debug, PartialEq)]
pub enum BlendSizeRefusal {
    /// The number is no size ([`geom_core::Size::given`]): a zero, a
    /// negative, NaN or an unbounded value, told as given.
    Size(geom_core::SizeRefusal),
    /// A size the band decides zero (`BlendDecision::Size`): its reading, and
    /// the band it was judged by.
    Band(ClassifiedMargin),
}

/// **How a closed run that grows into a fillet meets its two supports in a
/// way that is not carved** ([`BlendError::UnbuiltRun`]). The solid does not
/// change with where a wall's seam is drawn, so of most of these another
/// drawing of the same solid builds.
///
/// Each reason about a seam is the first start's, where no crossing serves
/// as the slit's start.
///
/// Bodies are known for [`Self::SeamsPart`], [`Self::SeamsPass`],
/// [`Self::SeamUnread`] and [`Self::Taken`]. None is for the rest, each of
/// which says at its variant what refused or built where one was looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnbuiltRun {
    /// A vertex of the run where neither support has a seam. A wall drawn
    /// in several arcs is one face at rest, so its joints are no vertices.
    NoSeam,
    /// A vertex of the run met by an edge that is no seam of a support. A
    /// cut whose corner stands on the edge refuses at the boolean.
    OtherEdge,
    /// A vertex of the run where two seams of one support end. A seam that
    /// touches the edge there refuses at the boolean.
    TwoSeams,
    /// A seam of each support ends at one vertex, and they cross the band
    /// at two places round it, with no crossing elsewhere that one seam
    /// alone meets: the band's slit has nowhere to start.
    SeamsPart,
    /// The supports' seams cross the band in another order than they meet
    /// the edge, or two of them closer together than an edge can be long,
    /// wherever the slit starts.
    SeamsPass,
    /// The band's edge is found nowhere on a seam of its support: the seam
    /// ends before it, or no centre found for the ball is on the edge's own
    /// branch. A cut that ends a seam there is in the band's way, which the
    /// reach refuses first ([`BlendError::RingClearance`]).
    SeamShort,
    /// A seam crosses the band's edge on its support more than once beside
    /// one of its ends. Over 864 pairs of seams round a tee and a shaft every
    /// one crosses once. One that comes back to the edge at its other end, as
    /// a ring's do round a hole in it, crosses beside each, and builds.
    SeamTwice,
    /// A seam runs along the band's edge on its support, or touches it. A
    /// seam 0.1 µm short of touching the rim still crosses the band's edge.
    SeamAlong,
    /// Where a seam crosses the band's edge on its support is not read at
    /// this tolerance: a seam of the other support ends at the same vertex,
    /// and the two cross the band a few tolerances apart. The seams of
    /// [`Self::SeamAlong`] are all read.
    SeamUnread,
    /// Another band of the request takes the edge with its material.
    Taken,
}

impl UnbuiltRun {
    /// The recourse sentence that is true of this shape.
    #[must_use]
    pub fn recourse(self) -> &'static str {
        match self {
            Self::NoSeam | Self::OtherEdge => RUN_CUT_RECOURSE,
            Self::TwoSeams
            | Self::SeamsPart
            | Self::SeamsPass
            | Self::SeamShort
            | Self::SeamTwice
            | Self::SeamAlong
            | Self::SeamUnread => RUN_SEAM_RECOURSE,
            Self::Taken => RUN_TAKEN_RECOURSE,
        }
    }
}

impl fmt::Display for UnbuiltRun {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NoSeam => "the closed edge has a vertex where neither wall has a seam",
            Self::OtherEdge => "an edge that is no seam of either wall meets the closed edge",
            Self::TwoSeams => "two seams of one wall meet the closed edge at one point",
            Self::SeamsPart => {
                "the two walls' seams meet the closed edge at one point and cross the band at two"
            }
            Self::SeamsPass => {
                "the two walls' seams cross the band in another order than they meet the edge, \
                 or too close together"
            }
            Self::SeamShort => "the band's edge is found nowhere on a wall's seam",
            Self::SeamTwice => "a wall's seam crosses the band's edge more than once",
            Self::SeamAlong => "a wall's seam runs along the band's edge, or touches it",
            Self::SeamUnread => {
                "where a wall's seam crosses the band's edge is not read at this tolerance"
            }
            Self::Taken => "another band of the request takes this edge with its material",
        })
    }
}

/// The shared edge-blend refusal — both verbs' one error vocabulary,
/// rendered verb-neutral (the door's [`BlendRefusal`] carries the
/// verb). Closed enum, D3 style. Every variant is one of
/// three things, and the D2 addendum row it belongs to is stated on
/// it: a battery verdict (refused BEFORE construction — the whole
/// point), a frontier naming a front door that does not exist yet
/// (row 2), or a statement that the input was invalid (row 1). A state
/// the surgery can prove impossible is not in this enum at all — it is
/// an `unreachable!` at the branch that would observe it (row 4).
///
/// # Which frontier variant a site takes
///
/// The rule is **what the branch READS**, never which noun the frame
/// happens to hold — otherwise one fact refuses two ways and ships two
/// different recourse sentences for it:
///
/// | The branch reads | Variant |
/// |---|---|
/// | a stored `Surface`, carrier or trimline | [`BlendError::UnsupportedGeometry`] |
/// | a band end: its vertex's valence, normals or seam, how many of its edges the request names, the shape of its end face or feet | [`BlendError::UnbuiltEnd`] |
/// | a corner whose edges round both ways, at the lean of the face the pair shares | [`BlendError::ObliqueMixedCorner`] |
/// | how a closed run with no closed form meets its supports' seams | [`BlendError::UnbuiltRun`] |
/// | any other property of the chain or how it sits on its supports | [`BlendError::UnsupportedChain`] |
#[derive(Clone, Debug)]
pub enum BlendError {
    /// The run's tolerance did not yield a valid band.
    Band(BandError),
    /// The chain's edges do not form a connected path, or an edge is
    /// not in the body at all — a structural precondition, checked
    /// before any margin.
    ChainNotConnected {
        /// The edge at which the walk broke.
        edge: EdgeKey,
    },
    /// **Predicate 1**: the rolling ball is definitely too big for a
    /// support's normal curvature along the chain — the blend would
    /// interfere with the very surface it blends.
    RadiusHeadroom {
        /// The support face whose curvature ran out.
        face: FaceKey,
        /// `(1 − r·κ)·r`, meters, `κ` the face's hardest bend toward
        /// the ball (the headroom at lever arm `r`), as
        /// `BlendDecision::RadiusHeadroom` classified it.
        margin: ClassifiedMargin,
        /// The blend radius, meters — the lever arm. A bare `f64`
        /// deliberately, as [`BlendError::Size`]'s told value
        /// is: this is the REQUEST, the number the caller handed in,
        /// thin by construction at every scalar. It is not a
        /// measurement and there is no enclosure of it to report.
        radius: f64,
    },
    /// **Predicate 2**: two boundary features of a support face are
    /// closer than their two blends' setbacks, so this screen cannot
    /// certify that the face survives.
    ///
    /// **This is a screen, not a verdict.** It is conservative BY
    /// DIRECTION: it compares a straight-line gap against two setbacks
    /// that in general eat along different directions, so a face whose
    /// boundary edges meet at an angle can be refused here while a
    /// direction-aware test would admit it, which is why the refusal
    /// says "cannot certify"
    /// (`m5_pr12_fix_pass::f1_the_clearance_screen_is_conservative_by_direction_on_the_hexagon`).
    /// It never goes the other way: it cannot pass a request whose face
    /// really is consumed, which the predicates' order depends on.
    FaceClearanceUncertified {
        /// The face whose survival is uncertified.
        face: FaceKey,
        /// `gap − setback_here − setback_there`, meters, as
        /// `BlendDecision::FaceClearance` classified it.
        margin: ClassifiedMargin,
        /// The straight-line gap between the two boundary features,
        /// meters — the MEASUREMENT, in the shape its scalar reports
        /// readings in. From the surgery's planar strip meter, the
        /// screen's closed form, it is the margin plus the setback: how
        /// far the edge clears the requested edge in the strip's frame. Nothing classified it (it is stated as a fact
        /// beside the margin that WAS classified), so it carries no
        /// predicate and no sign; at the interval scalar it is the
        /// enclosure the measurement produced, never one end of it.
        gap: MarginDiag,
        /// The setback against the room, in the blend's own terms, where
        /// the caller measured them ([`ClearanceFit`]).
        fit: Option<Box<ClearanceFit>>,
        /// Whether the two setbacks belong to two DIFFERENT requested
        /// chains. The screen metered both setbacks against the SOURCE
        /// face at once, and sequential calls re-meter each chain against
        /// the face the previous carve actually left, so splitting the
        /// request may build it: [`build::what_builds`] tries that, and only
        /// then is it named ([`ClearanceFit::builds_apart`]; pinned followably
        /// by `blend_tworims::colliding_bands_on_a_shared_wall_refuse_upfront`).
        cross_chain: bool,
    },
    /// **Predicate 2's reach**: a face that is not a support of the
    /// chain crosses the band's material — what a convex band removes,
    /// what a concave one adds — or could be certified neither clear of
    /// it, nor wholly inside it ([`BlendError::WhollyInside`]), nor
    /// crossing it (`blend::reach`).
    FaceClearance {
        /// The face the band reaches; or, where what it reaches is the
        /// band of another chain of the request (which has no face yet),
        /// that chain's first edge.
        at: EntityId,
        /// The convexity of the chain whose band reaches it: which of
        /// the two things the band does to the material there.
        chain: Convexity,
        /// The clearance in meters, as `BlendDecision::FaceClearance`
        /// classified it: the depth of a point of the face's boundary
        /// inside the band's material, or a lower bound on the face's
        /// clearance from a region enclosing it, as `bounded` says.
        margin: ClassifiedMargin,
        /// Whether `margin` is a BOUND: the face could be certified
        /// neither clear, nor crossing, nor wholly inside, and no more
        /// work would certify it ([`BlendError::ReachSpent`] where that is
        /// not known). A measurement (`false`) is a crossing: one point of
        /// the face's boundary inside the material, another outside.
        bounded: bool,
    },
    /// **Predicate 2's reach, out of work**: a face that is not a support
    /// of the chain was certified neither clear of the band's material,
    /// nor wholly inside it, nor crossing it, when a cap of the kernel's
    /// ran out, and no reading showed that more work would be in vain. It
    /// may be all the same: a face shallow in the band's material, or just
    /// touching it, can end here at some depths and not at others. The side
    /// that is proved is [`BlendError::FaceClearance`], `bounded`: no more
    /// work would certify that face.
    ///
    /// Of several faces that do not read clear, one at its floor is told
    /// before one out of work, with one exception: a clearance that is out
    /// of work within the tolerance band refuses at once, as an escalated
    /// one does, before the readings of that face as inside or crossing and
    /// before any later face.
    ReachSpent {
        /// The face, or the band's chain, as
        /// [`BlendError::FaceClearance`]'s `at`.
        at: EntityId,
        /// The convexity of the chain whose band is read.
        chain: Convexity,
        /// The lower bound on the face's clearance that had been reached,
        /// in meters. Where the work stopped, and no margin of the face's.
        reached: MarginDiag,
        /// The cap that ran out.
        out: geom_core::work::RanOut,
    },
    /// **A knife edge the fillet does not build**: the edge's wedge read
    /// whole is one end of the wedge range
    /// ([`geom_brep::WedgeVerdict::End`]), a cusp (wedge 0) or a knife
    /// slit (wedge 2π), and [`KnifeRefusal`] says why no band is made.
    ///
    /// The fillet builds a knife where its ball is defined: the ball
    /// rests in the crescent the supports open into, on the material
    /// side at a cusp and the void side at a slit, centred where their
    /// `r`-offsets cross away from the edge (the concave fill between
    /// two touching tubes, centre at `R + r` from both axes). It refuses
    /// only where that crossing does not exist ([`KnifeRefusal::NoRoom`]);
    /// faces that never open at all are a lamina
    /// ([`UnsettledWedge::Lamina`]).
    /// The chamfer does not reach this refusal: its band has no ball, so
    /// a knife's room is read as any rim's is
    /// ([`BlendError::SetbackDoesNotFit`]).
    /// (Zero with the normals aligned is the smooth seam, which the verb
    /// leaves as it is.) Distinct from [`BlendError::ConvexitySignFlip`]:
    /// a knife does not disagree with the chain's convexity — its side
    /// is read from the jet, not the dihedral.
    KnifeEdge {
        /// Where the faces meet in a cusp or a slit: an edge, or a
        /// contact whose crescent is one.
        meet: Meet,
        /// The reading the refusal was decided on, meters: the room
        /// `BlendDecision::KnifeRoom` decided Zero or negative.
        margin: ClassifiedMargin,
        /// Why the knife is not built.
        refusal: KnifeRefusal,
    },
    /// **No ball of this radius rolls along a rim touching both
    /// supports**: their offsets, where the ball's centre would run, do
    /// not cross (`BlendDecision::BallRoom` decided Zero or negative). Past
    /// the room no ball rests on both; at its Zero one does, but only
    /// where its path has shrunk to a point (a spine of radius zero).
    /// A ball inside a sphere and on the plane through its centre is
    /// the witness: its path closes on the axis at half the sphere's
    /// radius.
    BallDoesNotFit {
        /// Where the faces meet whose ball does not exist.
        meet: Meet,
        /// The offsets' room, meters ([`arms::offset_room`],
        /// [`arms::plane_sphere_room`]), as `BlendDecision::BallRoom`
        /// classified it.
        margin: ClassifiedMargin,
        /// The fillet radius, meters — the REQUEST quantity, a bare
        /// `f64` for the reason [`BlendError::RadiusHeadroom`]'s is.
        radius: f64,
    },
    /// **The band of a blend with no closed form could not be fitted**
    /// within the tolerance, or its fit not certified
    /// (`geom_brep::blend_fit`). The edge grows into the blend; what
    /// failed is the surface that stands for it.
    Unfitted {
        /// The requested edge, the first of its run where it is one of
        /// several.
        edge: EdgeKey,
        /// The fit's typed refusal, which words its own recourse.
        refusal: Box<geom_brep::BlendFitError>,
    },
    /// **A closed run that grows into a fillet is not carved**, for how the
    /// seams of its two supports, or another edge, meet it ([`fitted`]).
    UnbuiltRun {
        /// An edge of the run.
        edge: EdgeKey,
        /// The vertex, the seam or the edge that `why` is about.
        at: EntityId,
        /// How they meet.
        why: UnbuiltRun,
    },
    /// **A chamfer of this setback does not fit between a rim's two
    /// supports** (`BlendDecision::ChamferRoom` decided Zero or negative):
    /// one of them, a circle in the plane square to the edge, has no
    /// point as far from the edge as the setback, or the band between the
    /// two feet has grown into one of them.
    SetbackDoesNotFit {
        /// Where the faces meet.
        meet: Meet,
        /// The supports' room, meters ([`arms::setback_room`]), as
        /// `BlendDecision::ChamferRoom` classified it.
        margin: ClassifiedMargin,
        /// The setback, meters — the REQUEST quantity, a bare `f64` for
        /// the reason [`BlendError::RadiusHeadroom`]'s radius is.
        setback: f64,
    },
    /// **The blend the edge would grow into does not exist at this size**,
    /// or was not settled: an edge no arm covers, judged by growing the
    /// ball or the flat from nothing along it (`geom_brep::growth`). An
    /// edge that does grow into one, and whose band is not carved yet,
    /// refuses as not built ([`BlendError::SpineUnsupported`],
    /// [`BlendError::ChamferArmUnsupported`]).
    Ungrown(Box<Ungrown>),
    /// **Predicate 3**: the spine (the rolling-ball centre locus, an
    /// offset locus) folds on itself at this radius.
    SpineIrregular {
        /// `(1 − r·κ_spine)·r`, meters, as `BlendDecision::SpineRegularity`
        /// classified it on a circular spine; on a straight spine, `r`
        /// as `geom::RadiusMint::BlendCylinder` classified it.
        margin: ClassifiedMargin,
        /// The blend radius, meters — the lever arm, and the REQUEST
        /// quantity, so a bare `f64` for the reason
        /// [`BlendError::RadiusHeadroom`]'s `radius` is.
        radius: f64,
    },
    /// **Predicate 4**: consecutive links do not meet tangentially at a
    /// junction that involves a curved link, so no constant-radius spine
    /// runs through it. (Between two plane–plane links a definite turn
    /// is not this refusal: the chain breaks there into two ends.)
    ChainNotG1 {
        /// The junction vertex.
        vertex: VertexKey,
        /// `sin θ · arm`, meters, as `BlendDecision::ChainG1` classified it.
        /// The polarity is inverted here: a definitely POSITIVE margin
        /// is the corner this refuses on, and only a `Zero` one passes.
        margin: ClassifiedMargin,
        /// The folded lever arm, meters — the MEASUREMENT, as
        /// [`BlendError::FaceClearanceUncertified`]'s `gap`: computed
        /// from the carrier rather than requested, so at the interval
        /// scalar it is an enclosure and is carried as one.
        arm: MarginDiag,
    },
    /// **Predicate 5**: the dihedral's convexity sign is not constant
    /// along the chain. (An edge whose sign decided Zero is not a
    /// flip — it is a smooth seam, or refuses as
    /// [`BlendError::KnifeEdge`].)
    ///
    /// No fixture reaches this arm through a `Body`: a sign flip between
    /// two links implies the kink predicate 4 (`BlendDecision::ChainG1`)
    /// refuses first over the same chain. The arm is kept because that
    /// order is a property of the battery and not of the geometry: a
    /// chain resolved without the G1 screen would reach here.
    ConvexitySignFlip {
        /// The edge whose sign disagrees with the chain's.
        edge: EdgeKey,
        /// Meters; positive = convex. This is the link's OWN
        /// classified margin, the one its convexity was decided from
        /// when the link resolved (`chain::Link::convexity_margin`):
        /// `((n₊ × n₋)·τ̂)·arm` under `geom_brep::WedgeRead::Sign` at the
        /// fold's first station on a crease, and on a knife link the end's
        /// levered sagitta under `geom_brep::WedgeRead::CuspSide` (a cusp convex, a slit
        /// concave) — the reading whose sign is the disagreement,
        /// carried from the decision rather than re-derived at the
        /// refusal.
        margin: ClassifiedMargin,
        /// The chain's own convexity, as established by its first
        /// definitely-classified link.
        chain: Convexity,
    },
    /// **Predicate 6**: a band's end is not one the blend builds, for the
    /// reason the tag names, at the site it carries.
    UnbuiltEnd(UnbuiltEnd),
    /// **A corner whose edges round both ways, requested where the pair's
    /// chain runs through it, with the face the pair shares leaning off
    /// square to the odd edge.** The corner is built where that face is
    /// square to the odd edge: there the fillet's link through it is a
    /// torus and the chamfer's a strip; oblique, the fillet's would be a
    /// canal surface and the chamfer's is not built. Not an
    /// [`UnbuiltEnd`]: the pair's chain through the corner is a link, not
    /// an end.
    ObliqueMixedCorner {
        /// The corner's vertex.
        vertex: VertexKey,
        /// The edge that rounds the other way.
        odd: EdgeKey,
        /// The face's lean off square to the odd edge, `|n̂ × τ̂|` at the
        /// odd link's extent, as `BlendDecision::CapTransverse` decided it.
        margin: ClassifiedMargin,
    },
    /// The link's support pair has no analytic blend arm in the
    /// battery's table (whose rows the payload's own roster names).
    /// The refusal is minted from the PAIR, not from
    /// the spine the pair would trace — a coaxial curved pair's spine
    /// can be a perfectly good circle and still land here. A closed
    /// run that grows into a fillet over planes, cylinders and spheres is
    /// carved without an arm ([`fitted`]) and does not refuse so.
    SpineUnsupported {
        /// Where the link's support pair meets.
        meet: Meet,
        /// The support pair, as text (the honest blocker).
        supports: &'static str,
        /// Whether the kinds missed the table or their coaxiality was
        /// refused, with the margin it was refused on.
        miss: PairMiss,
    },
    /// **The CHAMFER's arm table**: the link's support pair is neither
    /// plane–plane, the strip's pair, nor two surfaces of revolution about
    /// the axis of the circle they meet in. Its own variant rather than
    /// [`BlendError::SpineUnsupported`] because the two name
    /// different missing doors — a chamfer over a curved support is
    /// VERBS-ARMS' machinery, not the canal-surface
    /// blend — and one recourse per user situation is the rule
    /// (D4 ¶1 addendum).
    ChamferArmUnsupported {
        /// Where the link's support pair, which the strip does not
        /// cover, meets.
        meet: Meet,
        /// The support pair, as text (the honest blocker).
        supports: &'static str,
        /// Whether the kinds missed the table or their coaxiality was
        /// refused, with the margin it was refused on.
        miss: PairMiss,
    },
    /// **An edge whose wedge, read whole, settles no side for the band**
    /// (`topo::edge_wedge`, the reading tier 3 accepts a body by): a
    /// decision at a station in band, stations that disagree, or the
    /// lamina, whose faces never open. Carries the fold's reading whole.
    WedgeUnsettled {
        /// The requested edge.
        edge: EdgeKey,
        /// What the fold read.
        wedge: UnsettledWedge,
    },
    /// A margin landed in the band, or was poisoned: the same user
    /// situation as the definite arm above it, reported with the
    /// margin as data (two-tolerance, D4 ¶1 addendum).
    Escalated {
        /// Where.
        site: BlendSite,
        /// The decision that could not be taken, which alone chooses
        /// what the refusal says.
        decision: BlendDecision,
        /// The margin diagnosis and the predicate that produced it.
        source: Indeterminate,
    },
    /// **Which face a line contact's end arcs leave of a cap that touches
    /// itself is the cap, and which the loop round the void it encloses,
    /// is not read**: each is told by the way its outer loop turns about
    /// the cap's plane, and one loop's turn a movement of its points by
    /// less than the tolerance could reverse, or comes near enough to that
    /// ([`topo::LoopTurnUnread`]).
    CapTurnUnread {
        /// The contact whose band ends in the cap.
        contact: topo::Contact,
        /// Why the turn is not read, and how near.
        unread: topo::LoopTurnUnread,
    },
    /// The request names one edge or contact twice, so it would
    /// double a link.
    Repeated {
        /// The meet the request repeats.
        meet: Meet,
    },
    /// **A line contact the blend does not build**: the request names a
    /// contact whose band this door has no carve for, or that is no
    /// line contact of the body ([`ContactUnbuilt`] says which).
    ContactUnbuilt {
        /// The contact the request names.
        contact: topo::Contact,
        /// Why its band is not built.
        why: ContactUnbuilt,
    },
    /// **The band's size is not one the run can build**: the request's
    /// radius or setback refused at the one mint, as given
    /// ([`geom_core::Size::given`]), or a size the band decides zero
    /// (`BlendDecision::Size`, [`BlendDecision::Size`]), at the door before
    /// anything resolves. A zero, a negative (at an enclosure scalar, an
    /// enclosure at or below zero at every point), NaN and a size under
    /// the band's zero are invalid input (D2 addendum row 1); a size
    /// past the float range is a limit (row 1(b)), whose lever is the
    /// size itself. A size the band cannot sign — in band, or an
    /// enclosure straddling zero — is [`BlendError::Escalated`] at
    /// [`BlendDecision::Size`].
    ///
    /// It is refused at the door because a size the band cannot tell
    /// from zero LEVERS the margins that quote it into false facts about
    /// the body: `BlendDecision::RadiusHeadroom`'s `r − r²/arm` saturates at
    /// `r` on a plane, so a sub-band radius reads as one that exceeds a
    /// plane's curvature headroom, and `BlendDecision::CornerIndependence`'s
    /// `|det(n₁,n₂,n₃)|·d` collapses with `d`, so a cube corner whose
    /// normals are exactly orthonormal reads as dependent. The arms also
    /// build their conics from the size and from sums of it, which no
    /// unbounded length is.
    Size {
        /// Which read refused it.
        refusal: BlendSizeRefusal,
    },
    /// **A size of the band is not a size** (DESIGN `[sizes]`), refused
    /// at the one mint ([`geom_core::Size`]), and where:
    ///
    /// - a circular spine's radius, where predicate 3 decides it
    ///   `Positive` and it is past the float range;
    /// - a trim circle's radius, at the post-battery mint, where every
    ///   predicate on the link has passed it;
    /// - a mixed corner's `r + r`, at the corner's plan, past the float
    ///   range.
    ///
    /// A limit (D2 addendum row 1(b)) whose lever is the size.
    ComputedSize {
        /// Where: the link's edge, or the corner's vertex.
        at: EntityId,
        /// Which size.
        size: arms::ArmSize,
        /// The mint's refusal, its value told as computed.
        refusal: geom_core::SizeRefusal,
    },
    /// **Frontier** (D2 addendum row 2): a property of the requested
    /// CHAIN puts it outside the built door.
    ///
    /// Two families, and the second is not a shape of the chain in
    /// isolation: (a) the chain's own form — an open chain's link that
    /// neither open carve takes, a junction that is no host junction,
    /// support pairs no arm covers, one-edge
    /// chains (a closed rim on EITHER material side is inside the door:
    /// the band adds material on a concave rim through the same carve);
    /// and (b) how the chain sits on its
    /// supports — a rim that is not a whole ring of its plane, a
    /// sphere support carrying rings of its own or more than its own
    /// arc, a rim vertex that does not drop exactly one meridian, a
    /// half-cap arc not flanked by split points, a trimline that does
    /// not cross a meridian inside its span.
    UnsupportedChain {
        /// An edge of the chain that names the site.
        edge: EdgeKey,
        /// Which chain shape is not built.
        detail: &'static str,
    },
    /// **Frontier** (D2 addendum row 2): a stored carrier, trimline or
    /// surface is not one of the shapes the surgery's closed forms
    /// cover (a circle rim carrier, a straight open trimline, a planar
    /// support, a torus band). A carrier that is absent is no shape at
    /// all, and refuses [`BlendError::BodyNotIntact`]
    /// ([`Breach::Scaffolding`]): the shape recourse does not reach it.
    UnsupportedGeometry {
        /// The entity whose stored geometry is not covered.
        at: EntityId,
        /// Which stored shape was found instead.
        detail: &'static str,
    },
    /// **The body handed to the surgery does not hold together where
    /// the plan read it** (D2 addendum row 1), in one of the ways a
    /// [`Breach`] names: a stored reference that did not resolve, a
    /// walk that did not close, construction scaffolding, a degenerate
    /// stored carrier, or keys that disagree with the body's own
    /// structure — among them a
    /// requested chain or corner bounded by faces of two shells, which
    /// tier 1 rules out (`EdgeAcrossShells`, one orbit per vertex).
    /// This is not a blend frontier and carries no blend recourse — the
    /// input is invalid, and the surgery refuses rather than building
    /// on it; scaffolding alone ends in topo's advice to finish the
    /// edit.
    BodyNotIntact {
        /// The entity the plan was reading.
        at: EntityId,
        /// Which way the body failed to hold together at `at`.
        breach: Breach,
        /// What the plan was reading there.
        detail: &'static str,
    },
    /// **The blended body is not a finished body**
    /// ([`topo::AtRestPolicy::finish`] at the door's end): every finding,
    /// each read through its family. The operand was finished, so each
    /// finding is a defect in what the blend built or a reading in band
    /// its family's lever reaches.
    NotFinished {
        /// The finish's findings.
        findings: topo::NotFinished,
    },
    /// **A contact record of the operand does not carry onto the
    /// blended body** through the blend's lineage
    /// ([`topo::ContactRecords::carried_through`]).
    Carry {
        /// The carry's refusal.
        refusal: topo::CarryRefusal,
    },
    /// **The surgery's OWN invariant did not hold** (D2 addendum row 4,
    /// announced instead of panicked): a carve step reached a state its
    /// own earlier steps rule out.
    ///
    /// Not [`BlendError::BodyNotIntact`], and the distinction is the
    /// whole point of the separate variant: that one says the body or
    /// the verdict that ARRIVED does not hold together, which is a fact
    /// about the input and true of bodies a caller can really produce.
    /// This one says the input was fine and the surgery contradicted
    /// itself, which is a kernel defect. Rendering the second as the
    /// first tells a caller to go fix a body that is not wrong.
    ///
    /// **Why it is not an `unreachable!`.** Row 4's other sites are
    /// panics because they are reached from inside a walk that has
    /// nothing to return. A DOOR does not panic: it is on the caller's
    /// path, it already returns `Result`, and a panic there takes the
    /// process down over a state the caller cannot have caused and
    /// cannot see. So the row is announced through this channel.
    ///
    /// Carries no recourse, for the reason `BodyNotIntact` carries
    /// none and a stronger one: there is nothing the caller can change.
    SurgeryInvariant {
        /// The entity the step was holding when its premise failed.
        at: EntityId,
        /// The invariant that did not hold.
        detail: &'static str,
    },
    /// **The surgery's ring carry-through check**
    /// (`BlendDecision::RingClearance`): a ring of a support face sits
    /// within (or in band of) a blend trimline, so splitting the face
    /// along that trimline would consume the ring's feature instead
    /// of carrying it through — or a cycle of an end face that a
    /// cut-off leaves on it (a ring, or the cycle the cut runs in, less
    /// the two rims it shortens) has an edge not definitely clear of a
    /// region enclosing the sliver the cut removes, and is not wholly
    /// inside the sliver ([`BlendError::WhollyInside`]): the cut would
    /// cross it. Clearance is read in exact closed form over the stored
    /// carriers and windows; at a cap, telling a crossing from a bound
    /// rests on sampled witnesses, a point of the cycle certainly inside
    /// the sliver and another certainly outside, each decided exactly.
    ///
    /// The ring or edge lies in the part of the face the blend
    /// replaces, and what happens to that part is the chain's
    /// convexity: a convex band cuts it away, a concave one buries it
    /// under the material it adds. The support meters refuse on both
    /// sides; the cap meter only on the convex one, since a concave
    /// cut-off's sliver is void of the source.
    RingClearance {
        /// The face — a support, or a ruled band's cap — whose ring
        /// or edge is too close.
        face: FaceKey,
        /// The convexity of the chain whose blend reaches the ring or
        /// edge — which of the two things the blend does to the part
        /// of the face it lies in, and so which sentence renders.
        chain: Convexity,
        /// The clearance in meters, as `BlendDecision::RingClearance`
        /// classified it — of the ring from the trimline on a support,
        /// of the edge from the region enclosing the sliver on a cap:
        /// definitely negative, or decided Zero — which is the ring or
        /// edge touching it, unless `bounded` says otherwise. A crossing
        /// at a cap reports its inside witness's depth in the sliver.
        margin: ClassifiedMargin,
        /// Whether `margin` is a BOUND rather than a measurement: on a
        /// support, the edge is an ellipse, a spiric oval or a NURBS
        /// curve, whose reach the surgery reads off a certified bound
        /// rather than its own window; at a cap, the cycle was certified
        /// neither inside the sliver nor crossing it. Either way a
        /// refusal says only that the edge could not be certified clear
        /// — not that it reaches the part the blend replaces.
        bounded: bool,
    },
    /// **A feature wholly inside the material a band removes or fills.**
    /// Predicate 2 reads each face three ways — clear of the band's
    /// material, wholly inside it, or crossing it — and a cut-off's end
    /// face meter reads each of its cycles the same three ways against
    /// the sliver the cut removes. This is the request's verdict when
    /// every face and cycle not clear is certified wholly inside, on a
    /// region that is the band's material (or the sliver) exactly: a
    /// crossing anywhere refuses as a crossing, and a face or cycle
    /// certified none of the three refuses as a bound. The feature goes
    /// with that material, as a feature wholly inside a Boolean's tool
    /// goes with the tool (C8). The carve takes a through-feature
    /// between a straight band's two caps (`blend::consume`): a bore
    /// under a convex band, a bar under a concave one; a
    /// request whose inside readings are anything else refuses.
    WhollyInside {
        /// The face wholly inside a band's reach, or the cycle of a
        /// cut-off's end face (a ring) wholly inside the sliver, that is
        /// the shallowest of those read.
        at: EntityId,
        /// The convexity of the chain whose band holds it: whether the
        /// band removes that material or fills it.
        chain: Convexity,
        /// How deep inside, as `BlendDecision::FaceClearance` (a face in a
        /// reach) or `BlendDecision::RingClearance` (a ring in a sliver)
        /// classified it: definitely negative, its size a lower bound on
        /// the depth of every face and cycle read inside, each from its
        /// own region's boundary.
        margin: ClassifiedMargin,
    },
    /// **An Euler operator refused during assembly.**
    ///
    /// The operator's own refusal is nested whole — `Argument`,
    /// `DescriptionUncertified`, and the rest of its vocabulary reach the caller
    /// typed rather than as prose. `site` names the surgery step that
    /// ran the operator.
    Op {
        /// The surgery step that ran the operator.
        site: &'static str,
        /// The operator's typed refusal (boxed: it is the largest
        /// payload any blend refusal carries).
        source: Box<topo::EulerOpError>,
    },
    /// **The join the blend ends with refused**
    /// (`Body::join_edges_within`, scoped to the shells the surgery
    /// carved; `docs/DESIGN.md`, maximal edges), typed and keyless; it
    /// words its own recourse.
    Join {
        /// Why the join refused.
        refusal: topo::JoinRefusal,
    },
}

/// **Why an edge grows into no blend of the size asked for, and where**
/// ([`BlendError::Ungrown`]).
#[derive(Clone, Debug)]
pub struct Ungrown {
    /// The requested edge the place lies on or nearest to.
    pub meet: Meet,
    /// The verb asked.
    pub kind: BlendKind,
    /// The radius or setback asked for, meters: the REQUEST quantity, a
    /// bare `f64` for the reason [`BlendError::RadiusHeadroom`]'s is.
    pub size: f64,
    /// Where it fails: the ball's centre, or for a chamfer the point of the
    /// edge. Where it is not known where the growth stops, a place that the
    /// proof stood at.
    pub at: geom_core::Point3<f64>,
    /// What fails.
    pub why: UngrownWhy,
}

/// What fails of a blend grown from its edge ([`Ungrown`]).
#[derive(Clone, Debug, PartialEq)]
pub enum UngrownWhy {
    /// The growth stops short of the size asked for.
    Stops {
        /// Why it does not go past [`by`](UngrownWhy::Stops::by).
        stop: GrowthEnd<FaceKey>,
        /// A size that no blend grows past.
        by: Told,
        /// The size that one is proved to grow to: every smaller one does,
        /// though its band may still fold.
        grown: Told,
        /// Whether the growth stops at `by`, being proved to just short of
        /// it. Otherwise it may stop anywhere from `grown` to there, and
        /// [`Ungrown::at`] is no place of the stop's.
        first: bool,
        /// `by` less the size asked for, as the stop's own decision
        /// ([`growth_decision`]) classified it.
        margin: ClassifiedMargin,
    },
    /// It grows to the size asked for, and its two contact lines meet
    /// there, as `BlendDecision::ContactsApart` classified their least
    /// distance.
    ContactsMeet {
        /// The least distance between them.
        margin: ClassifiedMargin,
    },
    /// It grows to the size asked for, and the band folds over itself
    /// there: `(1 − size·κ)·size`, `κ` the hardest bend of the path toward
    /// the band itself, as `BlendDecision::SpineRegularity` classified it
    /// for a ball and `BlendDecision::SetbackFold` for a flat.
    Folds {
        /// The room before the fold.
        margin: ClassifiedMargin,
    },
    /// **A limit of the reading, and no fact about the edge**: the growth
    /// is proved up to a size short of the one asked for, and neither
    /// proved nor refuted past it.
    Undecided {
        /// The size it is proved to.
        proved: Told,
    },
}

/// The decision that a stop's margin is classified under.
#[must_use]
pub const fn growth_decision(stop: GrowthEnd<FaceKey>) -> BlendDecision {
    match stop {
        GrowthEnd::BallDoesNotFit => BlendDecision::BallRoom,
        GrowthEnd::ContactsMeet => BlendDecision::ContactsApart,
        GrowthEnd::Headroom { .. } => BlendDecision::RadiusHeadroom,
        GrowthEnd::FootRunsOut { .. } => BlendDecision::SetbackRoom,
    }
}

impl Ungrown {
    /// The decision that refused, `None` where none was reached.
    #[must_use]
    pub const fn decision(&self) -> Option<(BlendDecision, ClassifiedMargin)> {
        match &self.why {
            UngrownWhy::Stops { stop, margin, .. } => Some((growth_decision(*stop), *margin)),
            UngrownWhy::ContactsMeet { margin } => Some((BlendDecision::ContactsApart, *margin)),
            UngrownWhy::Folds { margin } => Some((
                match self.kind {
                    BlendKind::Fillet => BlendDecision::SpineRegularity,
                    BlendKind::Chamfer => BlendDecision::SetbackFold,
                },
                *margin,
            )),
            UngrownWhy::Undecided { .. } => None,
        }
    }
}

impl Tell for Ungrown {
    /// The fact alone: the refusal that carries it adds the ending. The
    /// place is told round, to find it by; [`Ungrown::at`] holds it.
    fn tell(&self, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let given = Told::given(&self.size, geom_core::Dimension::Length);
        let size = given.told_in(notation);
        let [x, y, z] = [self.at.x, self.at.y, self.at.z]
            .map(|c| if c.abs() < 1e-6 * self.size { 0.0 } else { c })
            .map(|c| Told::about(&c, geom_core::Dimension::Length, 4));
        let (x, y, z) = (
            x.told_in(notation),
            y.told_in(notation),
            z.told_in(notation),
        );
        let (what, size_of) = match self.kind {
            BlendKind::Fillet => ("ball", "radius"),
            BlendKind::Chamfer => ("chamfer", "setback"),
        };
        match &self.why {
            UngrownWhy::Stops {
                stop,
                by,
                grown,
                first,
                margin,
            } => {
                let (by, grown) = (by.told_in(notation), grown.told_in(notation));
                let why = match stop {
                    GrowthEnd::BallDoesNotFit => "it is caught between the two faces",
                    GrowthEnd::ContactsMeet => "its two edges meet",
                    GrowthEnd::Headroom { .. } => "it fills a face's bend",
                    GrowthEnd::FootRunsOut { .. } => "a face reaches no farther from the edge",
                };
                if *first {
                    write!(
                        f,
                        "no {what} of {size_of} {size} grows from the edge: at {by} {why}, near \
                         ({x}, {y}, {z}) ({margin})"
                    )
                } else {
                    write!(
                        f,
                        "no {what} of {size_of} {size} grows from the edge: none does past {by}, \
                         where {why}, and it may stop sooner, being proved to grow to {grown} \
                         ({margin})"
                    )
                }
            }
            UngrownWhy::ContactsMeet { margin } => write!(
                f,
                "the two contact lines of the {what} of {size_of} {size} meet near \
                 ({x}, {y}, {z}) ({margin})"
            ),
            UngrownWhy::Folds { margin } => write!(
                f,
                "the band of the {what} of {size_of} {size} folds over itself near \
                 ({x}, {y}, {z}) ({margin})"
            ),
            UngrownWhy::Undecided { proved } => {
                let proved = proved.told_in(notation);
                write!(
                    f,
                    "whether a {what} of {size_of} {size} grows from the edge was not settled: \
                     the kernel's reading proves it to {proved} and stops near ({x}, {y}, {z})"
                )
            }
        }
    }
}

/// Why a [`BlendError::KnifeEdge`] is not built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KnifeRefusal {
    /// The supports' offsets do not cross away from the edge at this
    /// radius (`BlendDecision::KnifeRoom`), so the ball is not defined there.
    NoRoom {
        /// The fillet radius, meters — the REQUEST quantity, a bare
        /// `f64` for the reason [`BlendError::RadiusHeadroom`]'s is.
        radius: f64,
    },
}

/// The lever a requested edge's stations that disagree leave its reader
/// ([`BlendError::WedgeUnsettled`]), where the disagreement is first-order
/// ([`geom_brep::MixedStations::ending`], which ends any other with no
/// recourse) or the class is undecided
/// ([`geom_brep::MixedStations::is_undecided`], a joint a hair off tangent):
/// a class that changes along it is an edge neither at a definite angle nor
/// definitely tangent, and a sign that changes is a turn no ball rolls
/// through.
const fn mixed_recourse(stations: geom_brep::MixedStations) -> &'static str {
    match stations {
        geom_brep::MixedStations::Sign { .. } => FILLET3_WEDGE_TURN_RECOURSE,
        geom_brep::MixedStations::Class { .. }
        | geom_brep::MixedStations::Turn { .. }
        | geom_brep::MixedStations::Pairing { .. }
        | geom_brep::MixedStations::End { .. }
        | geom_brep::MixedStations::Contrary { .. } => FILLET3_WEDGE_RECOURSE,
    }
}

/// What the edge's wedge fold read of an edge the band takes no side
/// from ([`BlendError::WedgeUnsettled`]): its verdicts that are neither a
/// crease, a seam nor an end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum UnsettledWedge {
    /// A decision at a station escalated, with the rung that raised it.
    InBand(geom_brep::WedgeEscalation),
    /// Neighbouring stations disagree.
    Mixed(geom_brep::MixedStations),
    /// Tangent faces with opposed material whose jets osculate: they
    /// never open, so no ball has room between them at any radius. Tier 3
    /// refuses it (`topo::ValidationError::LaminaWedge`), so no valid
    /// body reaches it.
    Lamina,
}

impl BlendError {
    /// **The one edge this refusal is about**, where it names one: the
    /// first edge of [`BlendError::site`], which puts the entity an arm
    /// is about before the ones it stands beside. A consumer that holds
    /// names for the operand's edges says it by name; the key itself is
    /// the operand's arena slot.
    #[must_use]
    pub fn edge(&self) -> Option<EdgeKey> {
        self.site().into_iter().find_map(|entry| match entry.key {
            EntityId::Edge(edge) => Some(edge),
            _ => None,
        })
    }

    /// **The operand entities this refusal cites**, each once: every
    /// face, edge and vertex an arm names, the one it is about first
    /// (an oblique corner's odd edge before its vertex, a run-out's
    /// unrequested edge before the vertex it leaves and the odd edge
    /// beside it). A blend has one operand, so the side is `()`.
    ///
    /// Empty where the refusal names no entity: a band or size refusal,
    /// a chain-wide fault, and the arms that carry another layer's
    /// refusal (`NotFinished`, `Carry`, `Op`, `Join`). An `at` is cited
    /// as an operand key wherever an arm carries one, `SurgeryInvariant`
    /// and `BodyNotIntact` included: the surgery carves a copy keyed as
    /// the operand, so an entity it held there is the operand's, and
    /// one the carve minted is no key of the operand and reaches the
    /// reader unnamed.
    #[must_use]
    pub fn site(&self) -> Vec<topo::SiteEntry<()>> {
        let cited: Vec<EntityId> = match self {
            Self::KnifeEdge { meet, .. }
            | Self::BallDoesNotFit { meet, .. }
            | Self::SetbackDoesNotFit { meet, .. }
            | Self::SpineUnsupported { meet, .. }
            | Self::ChamferArmUnsupported { meet, .. }
            | Self::Repeated { meet }
            | Self::Escalated {
                site: BlendSite::Link { meet, .. },
                ..
            } => meet.cited(),
            Self::Ungrown(ungrown) => ungrown.meet.cited(),
            Self::ContactUnbuilt { contact, .. } | Self::CapTurnUnread { contact, .. } => {
                Meet::Contact(*contact).cited()
            }
            Self::ChainNotConnected { edge }
            | Self::ConvexitySignFlip { edge, .. }
            | Self::WedgeUnsettled { edge, .. }
            | Self::UnsupportedChain { edge, .. }
            | Self::Unfitted { edge, .. }
            | Self::UnbuiltRun {
                edge,
                why: UnbuiltRun::Taken,
                ..
            }
            | Self::UnbuiltEnd(
                UnbuiltEnd::FeetCross { edge, .. } | UnbuiltEnd::FaceCloses { edge, .. },
            ) => vec![EntityId::Edge(*edge)],
            // Where a band end is what refuses every smaller size, the
            // lever is what is picked at that corner, so it is cited
            // first and the face the size does not fit after it.
            Self::FaceClearanceUncertified { face, fit, .. } => fit
                .as_deref()
                .and_then(ClearanceFit::end_unbuilt)
                .map(|end| Self::UnbuiltEnd(end).site())
                .unwrap_or_default()
                .into_iter()
                .map(|entry| entry.key)
                .chain([EntityId::Face(*face)])
                .collect(),
            Self::RadiusHeadroom { face, .. } | Self::RingClearance { face, .. } => {
                vec![EntityId::Face(*face)]
            }
            Self::ChainNotG1 { vertex, .. }
            | Self::UnbuiltEnd(
                UnbuiltEnd::Valence { vertex, .. }
                | UnbuiltEnd::DependentNormals { vertex, .. }
                | UnbuiltEnd::Seam { vertex }
                | UnbuiltEnd::Indeterminate { vertex }
                | UnbuiltEnd::CurvedEndFace { vertex }
                | UnbuiltEnd::ObliqueEndFace { vertex, .. }
                | UnbuiltEnd::BandsApart { vertex, .. }
                | UnbuiltEnd::NearlyTangent { vertex }
                | UnbuiltEnd::SeamUnread { vertex, .. }
                | UnbuiltEnd::WallsLeanApart { vertex, .. }
                | UnbuiltEnd::FootInsideAFace { vertex },
            )
            | Self::Escalated {
                site: BlendSite::Joint { vertex },
                ..
            } => vec![EntityId::Vertex(*vertex)],
            Self::ObliqueMixedCorner { vertex, odd, .. } => {
                vec![EntityId::Edge(*odd), EntityId::Vertex(*vertex)]
            }
            Self::UnbuiltEnd(UnbuiltEnd::RoundMixedCorner { vertex, odd }) => {
                vec![EntityId::Edge(odd.edge), EntityId::Vertex(*vertex)]
            }
            Self::UnbuiltEnd(UnbuiltEnd::RunOut {
                vertex,
                unrequested,
                odd,
            }) => {
                let mut cited = vec![EntityId::Edge(*unrequested), EntityId::Vertex(*vertex)];
                cited.extend(odd.as_ref().map(|o| EntityId::Edge(o.edge)));
                cited
            }
            Self::UnbuiltRun { edge, at, .. } => vec![EntityId::Edge(*edge), *at],
            Self::FaceClearance { at, .. }
            | Self::ReachSpent { at, .. }
            | Self::ComputedSize { at, .. }
            | Self::UnsupportedGeometry { at, .. }
            | Self::BodyNotIntact { at, .. }
            | Self::SurgeryInvariant { at, .. }
            | Self::WhollyInside { at, .. } => vec![*at],
            Self::Band(_)
            | Self::SpineIrregular { .. }
            | Self::Escalated {
                site: BlendSite::Chain,
                ..
            }
            | Self::Size { .. }
            | Self::NotFinished { .. }
            | Self::Carry { .. }
            | Self::Op { .. }
            | Self::Join { .. } => Vec::new(),
        };
        let mut site: Vec<topo::SiteEntry<()>> = Vec::with_capacity(cited.len());
        for key in cited {
            if !site.iter().any(|e| e.key == key) {
                site.push(topo::SiteEntry {
                    side: (),
                    key,
                    point: None,
                });
            }
        }
        site
    }
}

impl From<BandError> for BlendError {
    fn from(source: BandError) -> Self {
        Self::Band(source)
    }
}

/// **The clearance screen's failure in the blend's own terms**
/// ([`BlendError::FaceClearanceUncertified`]): what the blend takes from
/// the face beside the room the face has for it, where the caller that
/// metered it measured them, and what [`build::what_builds`] found that
/// builds in the refused request's place, where it was asked
/// ([`ClearanceFit::builds`], [`ClearanceFit::builds_apart`]).
#[derive(Clone, Debug, Default)]
pub struct ClearanceFit {
    /// The blend size the request set, where the setback scales with it.
    pub size: Option<Told>,
    /// The setback, first, beside the room the face has for it, and what
    /// the room is measured to. `None` where the refused margin is no
    /// such difference.
    pub measured: Option<(geom_core::Compared, Room)>,
    /// The share of the request's size the screen that refused names as
    /// the place to start from: the least of its failing pairs' own,
    /// shown by nothing. Only the search for what builds reads it, as
    /// where it begins ([`build::Search`]).
    pub(crate) share: Option<f64>,
    /// What was built in the refused request's place, and how it was
    /// searched for: filled by [`build::what_builds`] alone
    /// (`build::Search` has no other maker), so what a refusal offers
    /// here was built. `None` from a blend door, which does not search.
    pub(crate) search: Option<build::Search>,
}

impl ClearanceFit {
    /// **A size that was built where the requested one was refused**: the
    /// size tried, three figures of the unit the search was given,
    /// told as the number tried, so typed back it is the size that built.
    /// Only that size: a smaller one can be refused where it builds (a far
    /// feature met only at middling sizes, a ring a larger blend swallows
    /// and a smaller one crosses). `None` where none was built, or none
    /// was searched for.
    #[must_use]
    pub fn builds(&self) -> Option<Told> {
        Some(length(self.search.as_ref()?.built()?))
    }

    /// **Whether the request was built, at the size asked, as
    /// blends made one after another**: one for each set of its edges
    /// that share no vertex with the rest, in the order asked and in the
    /// reverse. `false` where it did not try.
    #[must_use]
    pub fn builds_apart(&self) -> bool {
        self.search.as_ref().is_some_and(build::Search::apart)
    }

    /// **The least size tried, and refused, where none that was
    /// tried built**.
    #[must_use]
    pub fn none_down_to(&self) -> Option<Told> {
        Some(length(self.search.as_ref()?.none_down_to()?))
    }

    /// **The band end that refuses the least size tried, where none
    /// built and that end's own recourse is what helps**: every tag but
    /// [`UnbuiltEnd::FeetCross`], [`UnbuiltEnd::BandsApart`] and
    /// [`UnbuiltEnd::FaceCloses`], whose recourse is the size's.
    #[must_use]
    pub fn end_unbuilt(&self) -> Option<UnbuiltEnd> {
        self.search.as_ref()?.end().filter(|end| {
            !matches!(
                end,
                UnbuiltEnd::FeetCross { .. }
                    | UnbuiltEnd::BandsApart { .. }
                    | UnbuiltEnd::FaceCloses { .. }
            )
        })
    }

    /// **How many sizes the search built**, the refusal's own run not
    /// counted; zero where there was none.
    #[must_use]
    pub fn tries(&self) -> usize {
        self.search.as_ref().map_or(0, build::Search::tries)
    }

    /// **How many edges the search blended, over every build it made**,
    /// of a size or of a split's part: at most [`build::MOST_EDGES`].
    #[must_use]
    pub fn edges_tried(&self) -> usize {
        self.search.as_ref().map_or(0, build::Search::edges)
    }

    /// Whether the search tried every size it had to try and none built,
    /// so that a smaller one is no answer: not where it stopped at its
    /// bound with sizes left.
    fn no_size(&self) -> bool {
        self.search.as_ref().is_some_and(build::Search::through)
    }

    /// **The step of the search that first built**, an index
    /// into its fractions of the candidate, before any halving; `None`
    /// where none built or it did not search.
    #[must_use]
    pub fn landed_on(&self) -> Option<usize> {
        self.search.as_ref()?.landed()
    }
}

/// What a band's reach met, in words: a face, or another chain's band,
/// which has no face yet and is named by the chain's first edge.
fn reached_words(at: EntityId) -> &'static str {
    match at {
        EntityId::Edge(_) => "the band of another chain of the request",
        _ => "a face the blend does not round",
    }
}

/// A size tried, told as the number tried.
fn length(metres: f64) -> Told {
    Told::given(&metres, geom_core::Dimension::Length)
}

/// **What a clearance screen's room is measured to** ([`ClearanceFit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    /// Between the two boundary features of the face the screen paired:
    /// their closest approach, which both their setbacks must fit in.
    BetweenEdges,
    /// Across the strip the blend replaces, from the blended edge to
    /// another edge of the face.
    ToAnotherEdge,
}

impl Room {
    /// The room's words after its length.
    fn words(self) -> &'static str {
        match self {
            Self::BetweenEdges => "between this face's edges",
            Self::ToAnotherEdge => "to another edge of this face",
        }
    }
}

/// **What a person changes to answer a blend refusal**: the closed set
/// of a blend decision's levers ([`geom_core::Story`]), as data each door
/// offers with its own controls, and whose words are
/// [`Self::words`] where it has none.
#[derive(Clone, Debug)]
pub enum BlendLever {
    /// The blend size: the fillet's radius or the chamfer's setback,
    /// with a size that was built in its place, where one was.
    Size {
        /// A size that was built, where one was
        /// ([`ClearanceFit::builds`]).
        builds: Option<Told>,
    },
    /// The support face at the site, made larger, or the face the band
    /// reaches, moved clear.
    Geometry,
    /// The blend, made before the feature it collides with, its edges
    /// re-picked there.
    Earlier,
    /// The request split into sequential blends, each on the one
    /// before's result. Named only where it was built that way
    /// ([`ClearanceFit::builds_apart`]).
    Split,
    /// Which edges are asked for, where a band end is what refuses every
    /// smaller size tried ([`ClearanceFit::end_unbuilt`]):
    /// what to pick at the end helps.
    End(UnbuiltEnd),
}

impl BlendLever {
    /// **The act in words**, for a door with no control for it; the
    /// refusal's own text ([`BlendError::render`]) is made of the same.
    #[must_use]
    pub fn words(&self) -> &'static str {
        match self {
            Self::Size { .. } => lever_words!(size),
            Self::Geometry => lever_words!(geometry),
            Self::Earlier => lever_words!(earlier),
            Self::Split => lever_words!(split),
            // These two ends' own recourses are written for a caller
            // naming edges by query, and offer a smaller size too, which
            // has just been tried.
            Self::End(UnbuiltEnd::Seam { .. }) => lever_words!(rim),
            Self::End(UnbuiltEnd::FootInsideAFace { .. }) => lever_words!(corner),
            Self::End(end) => end.recourse(),
        }
    }
}

/// The clearance screen's headline ([`BlendError::story`]): what the
/// person typed first, the setback it makes where that differs, and
/// that no smaller size tried builds, where a search found none.
#[derive(Debug)]
struct ClearanceHeadline {
    fit: ClearanceFit,
    cross_chain: bool,
}

impl Tell for ClearanceHeadline {
    fn tell(&self, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fit = &self.fit;
        match &fit.measured {
            None => {
                f.write_str("the material the blend removes reaches a boundary of this face")?
            }
            Some((setback_beside_room, room_kind)) => {
                let (setback, room) = (setback_beside_room.first(), setback_beside_room.second());
                let (setback, room) = (setback.told_in(notation), room.told_in(notation));
                let words = room_kind.words();
                match &fit.size {
                    _ if self.cross_chain => write!(
                        f,
                        "the two blends' setbacks, {setback} together, do not fit in the {room} \
                         {words}"
                    )?,
                    // The size typed, and the setback it makes where that
                    // reads otherwise.
                    Some(size) => {
                        let size = size.told_in(notation);
                        if size.to_string() == setback.to_string() {
                            write!(f, "a {size} blend does not fit in the {room} {words}")?;
                        } else {
                            write!(
                                f,
                                "a {size} blend sets back {setback}, more than the {room} {words}"
                            )?;
                        }
                    }
                    None => write!(
                        f,
                        "the {setback} setback does not fit in the {room} {words}"
                    )?,
                }
            }
        }
        none_builds(fit, notation, f)
    }
}

/// That no smaller size tried builds, where none did.
fn none_builds(fit: &ClearanceFit, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match fit.none_down_to() {
        Some(least) => write!(
            f,
            "; no smaller size tried, down to {}, builds either",
            least.told_in(notation)
        ),
        None => Ok(()),
    }
}

/// What the search found of sizes, for a text with no lever to say it
/// beside: the size that builds, or that none tried does.
fn size_found(fit: &ClearanceFit, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match fit.builds() {
        Some(size) => write!(f, "; a {} blend builds", size.told_in(notation)),
        None => none_builds(fit, notation, f),
    }
}

/// **The clearance screen's account**: its mechanism, the setback and
/// the room in its reader's notation where the caller measured them.
/// The one home of the sentence: the refusal's text and its story both
/// say it through this.
#[derive(Debug)]
struct ClearanceAccount<'a>(Option<&'a ClearanceFit>);

impl Tell for ClearanceAccount<'_> {
    fn tell(&self, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.and_then(|fit| fit.measured.as_ref()) {
            Some((setback_beside_room, room)) => write!(
                f,
                "the clearance screen cannot certify that this face survives: the {} the \
                 blend sets back is more than the {} {}; the screen is conservative by \
                 direction",
                setback_beside_room.first().told_in(notation),
                setback_beside_room.second().told_in(notation),
                room.words()
            )?,
            None => f.write_str(UNMEASURED_CLEARANCE)?,
        }
        match self
            .0
            .and_then(|fit| Some((fit.none_down_to()?, fit.end_unbuilt()?)))
        {
            Some((least, end)) => write!(f, "; at {}, {end}", least.told_in(notation)),
            None => Ok(()),
        }
    }
}

/// **What answers a clearance refusal**, the lever that helps first: the
/// split where it was built; else, where a band end refuses every
/// smaller size, what to pick there, and nothing beside it; else the
/// size and the geometry. The size is left out where a search tried
/// every size it had and none built.
fn clearance_levers(fit: Option<&ClearanceFit>, cross_chain: bool) -> Vec<BlendLever> {
    let apart = fit.is_some_and(ClearanceFit::builds_apart);
    if let (false, Some(end)) = (apart, fit.and_then(ClearanceFit::end_unbuilt)) {
        return vec![BlendLever::End(end)];
    }
    let mut levers = Vec::new();
    if apart {
        levers.push(BlendLever::Split);
    }
    if !fit.is_some_and(ClearanceFit::no_size) {
        levers.push(BlendLever::Size {
            builds: fit.and_then(ClearanceFit::builds),
        });
    }
    levers.push(BlendLever::Geometry);
    // Two bands of one request collide with each other, and not with a
    // feature that came after them.
    if !cross_chain {
        levers.push(BlendLever::Earlier);
    }
    levers
}

/// The recourse sentence a clearance refusal ends with: the words of its
/// story's levers ([`clearance_levers`], which makes no other list than
/// these).
fn clearance_recourse(levers: &[BlendLever]) -> &'static str {
    use BlendLever::{Earlier, End, Geometry, Size, Split};
    match levers {
        [Size { .. }, Geometry, Earlier] => FILLET3_CLEARANCE_RECOURSE,
        [Size { .. }, Geometry] => {
            concat!(lever_words!(size), "; or ", lever_words!(geometry))
        }
        [Geometry, Earlier] => {
            concat!(lever_words!(geometry), "; or ", lever_words!(earlier))
        }
        [Split, Size { .. }, Geometry] => concat!(
            lever_words!(split),
            "; ",
            lever_words!(size),
            "; or ",
            lever_words!(geometry)
        ),
        [Split, Geometry] => concat!(lever_words!(split), "; or ", lever_words!(geometry)),
        [lever @ (Geometry | End(_))] => lever.words(),
        other => unreachable!("a clearance refusal offers no such levers: {other:?}"),
    }
}

/// The clearance screen's mechanism where its caller measured no setback
/// against a room ([`ClearanceAccount`]).
const UNMEASURED_CLEARANCE: &str = "the clearance screen cannot certify that a support face \
     survives: the material the blend removes reaches a boundary of the face; the screen is \
     conservative by direction";

/// The account kept for a story, owning its fit.
#[derive(Debug)]
struct OwnedAccount(Option<ClearanceFit>);

impl Tell for OwnedAccount {
    fn tell(&self, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        ClearanceAccount(self.0.as_ref()).tell(notation, f)
    }
}

impl BlendError {
    /// **The decision's story** ([`geom_core::Story`]): its headline in
    /// the blend's size, its mechanism, and its levers, the one that helps
    /// first.
    /// `None` for a decision whose story is not yet written apart from
    /// its sentence ([`BlendError::render`] says it whole).
    #[must_use]
    pub fn story(&self) -> Option<geom_core::Story<BlendLever>> {
        match self {
            Self::FaceClearanceUncertified {
                fit, cross_chain, ..
            } => Some(geom_core::Story {
                headline: geom_core::Sentence::new(ClearanceHeadline {
                    fit: fit.as_deref().cloned().unwrap_or_default(),
                    cross_chain: *cross_chain,
                }),
                account: geom_core::Sentence::new(OwnedAccount(fit.as_deref().cloned())),
                levers: clearance_levers(fit.as_deref(), *cross_chain),
            }),
            _ => None,
        }
    }
}

/// **Verb-neutral by contract.** No arm here names a verb: the door
/// that raised the refusal attaches it once ([`BlendRefusal`]), and a
/// consumer that renders this error under its own verb wording (the
/// recipe layer) composes it after a verb of its own. An arm that
/// wrote "fillet" here would render the verb twice on one path and
/// the WRONG verb on the other. Ball facts are the exception that
/// proves the rule: an arm only a fillet run can mint (the rolling
/// ball's headroom and spine) speaks of the ball, because the ball is
/// the fact, not the verb.
impl BlendError {
    /// **This refusal read at `at`, kept to be told** in its reader's
    /// notation: [`BlendError::render`]'s text, its told quantities
    /// unformatted.
    #[must_use]
    pub fn told_at(&self, at: impl Into<geom_brep::recourse::ReadAt>) -> BlendToldAt {
        BlendToldAt {
            error: self.clone(),
            at: at.into(),
        }
    }

    /// [`Self::write`] in `notation`: the arms whose numbers are told
    /// quantities say them in it, the rest in metres and radians.
    fn write_in(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        door: Option<geom_brep::recourse::ReadAt>,
        notation: Notation,
    ) -> core::fmt::Result {
        match self {
            Self::FaceClearanceUncertified {
                fit,
                margin,
                cross_chain,
                ..
            } => {
                let levers = clearance_levers(fit.as_deref(), *cross_chain);
                let lever = clearance_recourse(&levers);
                let ending = door.map(|door| {
                    BlendDecision::FaceClearance.recourse_with(lever, margin.arm(), door)
                });
                ClearanceAccount(fit.as_deref()).tell(notation, f)?;
                if let Some(fit) = fit {
                    size_found(fit, notation, f)?;
                }
                match ending {
                    Some(ending) => f.write_str(". ").and_then(|()| f.write_str(&ending)),
                    None => Ok(()),
                }
            }
            Self::Ungrown(ungrown) => {
                ungrown.tell(notation, f)?;
                match ungrown.decision() {
                    Some((decision, margin)) => door.map_or(Ok(()), |door| {
                        write!(f, ". {}", decision.recourse(margin.arm(), door))
                    }),
                    None => write!(f, ". {}", geom_core::NOT_YET_ENDING),
                }
            }
            _ => self.write(f, door),
        }
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        door: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        let ended = |ending: Option<String>| ending.map(|e| format!(". {e}")).unwrap_or_default();
        match self {
            Self::Band(e) => write!(f, "{e}"),
            Self::ChainNotConnected { .. } => write!(
                f,
                "the requested edges do not form one connected chain. Recourse: \
                 {FILLET3_CHAIN_RECOURSE}"
            ),
            Self::RadiusHeadroom { margin, radius, .. } => write!(
                f,
                "radius {radius} m exceeds a support face's curvature headroom \
                 ({margin} at lever arm {radius} m){}",
                ended(door.map(|door| BlendDecision::RadiusHeadroom.recourse(margin.arm(), door)))
            ),
            Self::FaceClearanceUncertified { .. } => self.write_in(f, door, Notation::CANONICAL),
            Self::FaceClearance {
                at,
                margin,
                chain,
                bounded,
            } => {
                let what = match chain {
                    Convexity::Convex => "removes",
                    Convexity::Concave => "adds",
                };
                let how = if *bounded {
                    "cannot be certified clear of"
                } else {
                    "lies in"
                };
                let whom = reached_words(*at);
                write!(
                    f,
                    "{whom} {how} the material its band {what} ({margin}){}",
                    ended(
                        door.map(|door| BlendDecision::FaceClearance.recourse(margin.arm(), door))
                    )
                )
            }
            Self::ReachSpent { at, chain, out, .. } => {
                let what = match chain {
                    Convexity::Convex => "removes",
                    Convexity::Concave => "adds",
                };
                write!(
                    f,
                    "{} was not certified clear of the material its band {what}: {out} with \
                     the reading unfinished{}",
                    reached_words(*at),
                    ended(door.map(|_| format!("Recourse: {FILLET3_CLEARANCE_RECOURSE}")))
                )
            }
            Self::WedgeUnsettled {
                wedge: UnsettledWedge::InBand(escalation),
                ..
            } => {
                let diag = escalation.diag();
                let decision = BlendDecision::of_wedge(escalation.rung());
                let at_station = escalation
                    .station()
                    .map_or_else(String::new, |i| format!(" at sample {i}"));
                // A limit of the kernel's chart reading is no margin of
                // the wedge's: no size or tolerance is offered for it.
                let ending = door.map(|door| {
                    escalation
                        .limit_ending(door)
                        .unwrap_or_else(|| decision.recourse(RefusedArm::Undecided(&diag), door))
                });
                write!(
                    f,
                    "{}",
                    geom_brep::recourse::undecided_at(
                        &diag,
                        format_args!("{}{at_station}", decision.subject()),
                        ending,
                    )
                )
            }
            Self::WedgeUnsettled {
                wedge: UnsettledWedge::Mixed(stations),
                ..
            } if stations.is_undecided() => write!(
                f,
                "whether the requested edge's faces meet at a corner or run on smoothly is \
                 undecided: they lean apart by less than their width shows. Recourse: \
                 {FILLET3_WEDGE_RECOURSE}"
            ),
            Self::WedgeUnsettled {
                wedge: UnsettledWedge::Mixed(stations),
                ..
            } => write!(
                f,
                "along the requested edge, {stations}. {}",
                stations.ending(
                    format_args!("Recourse: {}", mixed_recourse(*stations)),
                    geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
                )
            ),
            Self::WedgeUnsettled {
                wedge: UnsettledWedge::Lamina,
                ..
            } => write!(
                f,
                "the requested edge's two faces lie against each other along it, their \
                 material on opposite sides (a lamina). Recourse: {FILLET3_LAMINA_RECOURSE}"
            ),
            Self::KnifeEdge {
                margin,
                refusal: KnifeRefusal::NoRoom { radius },
                ..
            } => write!(
                f,
                "a cusp's or slit's faces do not open wide enough for a ball of radius \
                 {radius} m between them ({margin}){}",
                ended(door.map(|door| BlendDecision::KnifeRoom.recourse(margin.arm(), door)))
            ),
            Self::BallDoesNotFit { margin, radius, .. } => write!(
                f,
                "no ball of radius {radius} m rolls along the edge touching both faces: \
                 their offsets, where its centre would run, do not cross ({margin}){}",
                ended(door.map(|door| BlendDecision::BallRoom.recourse(margin.arm(), door)))
            ),
            Self::Unfitted { refusal, .. } => write!(f, "{refusal}"),
            Self::UnbuiltRun { why, .. } => write!(f, "{why}. Recourse: {}", why.recourse()),
            Self::SetbackDoesNotFit {
                margin, setback, ..
            } => write!(
                f,
                "a chamfer of setback {setback} m does not fit between the edge's two faces \
                 ({margin}){}",
                ended(door.map(|door| BlendDecision::ChamferRoom.recourse(margin.arm(), door)))
            ),
            Self::Ungrown(_) => self.write_in(f, door, Notation::CANONICAL),
            Self::SpineIrregular { margin, radius } => write!(
                f,
                "the rolling-ball spine folds at radius {radius} m ({margin} at lever \
                 arm {radius} m){}",
                ended(door.map(|door| BlendDecision::SpineRegularity.recourse(margin.arm(), door)))
            ),
            Self::ChainNotG1 { margin, arm, .. } => write!(
                f,
                "the chain is not tangent-continuous at a vertex ({margin} at lever arm \
                 {} m){}",
                Measured(*arm),
                ended(door.map(|door| BlendDecision::ChainG1.recourse(margin.arm(), door)))
            ),
            Self::ConvexitySignFlip { margin, chain, .. } => write!(
                f,
                "an edge is not {chain} like the rest of the chain ({margin}). Recourse: \
                 {FILLET3_CONVEXITY_RECOURSE}"
            ),
            Self::UnbuiltEnd(end) => match end.decided() {
                Some((decision, margin)) => write!(
                    f,
                    "{end}{}",
                    ended(door.map(|door| decision.recourse_with(
                        end.recourse(),
                        margin.arm(),
                        door
                    )))
                ),
                None => write!(f, "{end}. Recourse: {}", end.recourse()),
            },
            // The lean is carried, not quoted: a definite lean offers no
            // tolerance, and the text is at the word budget.
            Self::ObliqueMixedCorner { .. } => write!(
                f,
                "the corner's shared face leans off square to the edge rounding oppositely. \
                 Recourse: {FILLET3_MIXED_CORNER_RECOURSE}"
            ),
            Self::SpineUnsupported { supports, miss, .. } => write!(
                f,
                "an edge's support pair has no analytic blend ({supports}{miss}). Recourse: \
                 {FILLET3_SPINE_KIND_RECOURSE}"
            ),
            Self::ChamferArmUnsupported { supports, miss, .. } => write!(
                f,
                "an edge's support pair has no chamfer band ({supports}{miss}). Recourse: \
                 {CHAMFER_ARM_RECOURSE}"
            ),
            // The payload view, without the shared coincidence tail: no
            // blend door takes a declaration, so the decision's own
            // ending is the only recourse.
            Self::Escalated {
                decision, source, ..
            } => write!(
                f,
                "{}",
                geom_brep::recourse::undecided_at(
                    source,
                    decision.subject(),
                    door.map(|door| decision.recourse(RefusedArm::Undecided(source), door)),
                )
            ),
            Self::CapTurnUnread { unread, .. } => {
                write!(
                    f,
                    "{}",
                    unread.written(Some(CONTACT_CAP_RING_RECOURSE), door)
                )
            }
            Self::Repeated { .. } => write!(
                f,
                "the request names one edge or contact twice. Recourse: request each edge or \
                 contact once"
            ),
            Self::ContactUnbuilt { why, .. } => write!(
                f,
                "the contact {}. Recourse: {CONTACT_UNBUILT_RECOURSE}",
                why.says()
            ),
            Self::Size {
                refusal: BlendSizeRefusal::Size(refusal),
            } => write!(
                f,
                "the band's {refusal}. Recourse: supply a {supply} radius or setback",
                supply = refusal.wanted(),
            ),
            Self::Size {
                refusal: BlendSizeRefusal::Band(margin),
            } => write!(
                f,
                "the requested radius or setback is not larger than the run's zero ({margin}){}",
                ended(door.map(|door| BlendDecision::Size.recourse(margin.arm(), door)))
            ),
            Self::ComputedSize { size, refusal, .. } => write!(
                f,
                "{} is not a size the band can be built from: {refusal}. Recourse: supply \
                 another radius or setback",
                size.name()
            ),
            Self::UnsupportedChain { detail, .. } => {
                write!(f, "{detail}. Recourse: {FILLET3_ASSEMBLY_RECOURSE}")
            }
            Self::UnsupportedGeometry { detail, .. } => {
                write!(f, "{detail}. Recourse: {FILLET3_GEOMETRY_RECOURSE}")
            }
            Self::BodyNotIntact { at, breach, detail } => {
                let what = match breach {
                    Breach::Unresolved => format!("{at} did not resolve"),
                    Breach::Unwalked => format!("the walk from {at} did not close"),
                    Breach::Disagrees => {
                        format!(
                            "{at} resolved, but its structure disagrees with the blend's reading"
                        )
                    }
                    Breach::Scaffolding => {
                        format!("{at} is construction scaffolding a finished body does not hold")
                    }
                };
                write!(f, "{detail} — {what}, so the body is not intact there. ")?;
                match breach {
                    Breach::Scaffolding => {
                        write!(f, "Recourse: {}", topo::SCAFFOLDING_RECOURSE)
                    }
                    _ => write!(f, "There is no way through"),
                }
            }
            Self::NotFinished { findings } => {
                write!(
                    f,
                    "the blended body is not a finished body: {}",
                    geom_brep::recourse::read_at(findings, door)
                )
            }
            Self::Carry { refusal } => refusal.write_at_a_door(f),
            Self::SurgeryInvariant { at, detail } => write!(
                f,
                "{detail} — at {at}: the blend surgery contradicted its own earlier \
                 steps (a kernel bug); nothing about the body needs changing"
            ),
            Self::RingClearance {
                margin,
                chain,
                bounded,
                ..
            } => {
                let fate = match chain {
                    Convexity::Convex => "cuts away with the material it removes",
                    Convexity::Concave => "buries under the material it adds",
                };
                let what = if *bounded {
                    "an edge cannot be certified clear of"
                } else {
                    "a ring or edge lies in"
                };
                let how = if *bounded {
                    " — a bound over the edge, not a measurement of it"
                } else {
                    ""
                };
                write!(
                    f,
                    "{what} the part of a face the blend {fate} ({margin}{how}){}",
                    ended(
                        door.map(|door| BlendDecision::RingClearance.recourse(margin.arm(), door))
                    )
                )
            }
            Self::WhollyInside { at, chain, margin } => {
                let what = match chain {
                    Convexity::Convex => "removes",
                    Convexity::Concave => "adds",
                };
                let whom = match at {
                    EntityId::Loop(_) => "a ring of an end face",
                    _ => "a face the blend does not round",
                };
                write!(
                    f,
                    "{whom} lies wholly inside the material its band {what} ({margin}); it \
                     goes with that material, and consuming it is not built yet. Recourse: \
                     {FILLET3_INSIDE_RECOURSE}"
                )
            }
            Self::Op { site, source } => {
                write!(
                    f,
                    "assembly refused at {site} — {}",
                    geom_brep::recourse::read_at(source.as_ref(), door)
                )
            }
            Self::Join { refusal } => write!(f, "{}", geom_brep::recourse::read_at(refusal, door)),
        }
    }
}

geom_brep::ended_by_write!(BlendError);

/// **A blend refusal read at a door, kept to be told**
/// ([`BlendError::told_at`]).
#[derive(Clone, Debug)]
pub struct BlendToldAt {
    error: BlendError,
    at: geom_brep::recourse::ReadAt,
}

impl Tell for BlendToldAt {
    fn tell(&self, notation: Notation, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.write_in(f, Some(self.at), notation)
    }
}

impl core::error::Error for BlendError {}

/// **Every recourse sentence this module can append, with the short
/// name assertions use.** The ONE home for that list: every consumer
/// reads this array, so a constant added below is added once and no
/// checker can be looking at a stale copy of the roster. Behind
/// `test-support` for the same reason `test_support` is — a `tests/`
/// file cannot name a `#[cfg(test)]` item.
#[cfg(any(test, feature = "test-support"))]
pub const ALL_RECOURSES: [(&str, &str); 56] = [
    ("contact-unbuilt", CONTACT_UNBUILT_RECOURSE),
    ("contact-cap-ring", CONTACT_CAP_RING_RECOURSE),
    ("contact-caps-one-plane", CONTACT_CAPS_ONE_PLANE_RECOURSE),
    ("size", FILLET3_SIZE_RECOURSE),
    ("radius", FILLET3_RADIUS_RECOURSE),
    ("contact", FILLET3_CONTACT_RECOURSE),
    ("contact-arm", FILLET3_CONTACT_ARM_RECOURSE),
    ("contact-wedge", FILLET3_CONTACT_WEDGE_RECOURSE),
    // Each clearance lever apart: a clearance refusal ends in the ones
    // its story offers, `FILLET3_CLEARANCE_RECOURSE` where none was
    // searched for.
    ("clearance-size", lever_words!(size)),
    ("clearance-geometry", lever_words!(geometry)),
    ("clearance-earlier", lever_words!(earlier)),
    ("clearance-split", FILLET3_CLEARANCE_SPLIT_RECOURSE),
    ("clearance-rim", lever_words!(rim)),
    ("clearance-corner", lever_words!(corner)),
    ("wedge", FILLET3_WEDGE_RECOURSE),
    ("knife", FILLET3_KNIFE_RECOURSE),
    ("ball-room", FILLET3_BALL_ROOM_RECOURSE),
    ("chamfer-room", CHAMFER_ROOM_RECOURSE),
    ("chamfer-form", CHAMFER_FORM_RECOURSE),
    ("knife-end", FILLET3_KNIFE_END_RECOURSE),
    ("lamina", FILLET3_LAMINA_RECOURSE),
    ("wedge-turn", FILLET3_WEDGE_TURN_RECOURSE),
    ("link-bend", FILLET3_LINK_BEND_RECOURSE),
    ("spine", FILLET3_SPINE_RECOURSE),
    ("chain", FILLET3_CHAIN_RECOURSE),
    ("convexity", FILLET3_CONVEXITY_RECOURSE),
    ("corner", FILLET3_CORNER_RECOURSE),
    ("corner-independence", FILLET3_CORNER_INDEPENDENCE_RECOURSE),
    ("turn", FILLET3_TURN_RECOURSE),
    ("cap-tilt", FILLET3_CAP_TILT_RECOURSE),
    ("oblique-end-face", OBLIQUE_END_FACE_RECOURSE),
    ("bands-apart", BANDS_APART_RECOURSE),
    ("seam-unread", SEAM_UNREAD_RECOURSE),
    ("fillet-seam-unread", FILLET_SEAM_UNREAD_RECOURSE),
    ("face-closes", FACE_CLOSES_RECOURSE),
    ("nearly-tangent", NEARLY_TANGENT_RECOURSE),
    ("walls-lean-apart", WALLS_LEAN_APART_RECOURSE),
    ("round-mixed-corner", ROUND_MIXED_CORNER_RECOURSE),
    ("seam-vertex", FILLET3_SEAM_VERTEX_RECOURSE),
    ("mixed-corner", FILLET3_MIXED_CORNER_RECOURSE),
    ("run-seam", RUN_SEAM_RECOURSE),
    ("run-cut", RUN_CUT_RECOURSE),
    ("run-taken", RUN_TAKEN_RECOURSE),
    ("assembly", FILLET3_ASSEMBLY_RECOURSE),
    ("geometry", FILLET3_GEOMETRY_RECOURSE),
    ("growth-contacts", GROWTH_CONTACTS_RECOURSE),
    ("growth-fold", GROWTH_FOLD_RECOURSE),
    ("growth-setback", GROWTH_SETBACK_RECOURSE),
    ("ring", FILLET3_RING_RECOURSE),
    ("inside", FILLET3_INSIDE_RECOURSE),
    ("spine-kind", FILLET3_SPINE_KIND_RECOURSE),
    ("chamfer-arm", CHAMFER_ARM_RECOURSE),
    ("feet-cross", FEET_CROSS_RECOURSE),
    ("foot-inside", FOOT_INSIDE_A_FACE_RECOURSE),
    ("carrier-frame", FILLET3_CARRIER_FRAME_RECOURSE),
    ("edge-run", FILLET3_EDGE_RUN_RECOURSE),
];

#[cfg(test)]
#[allow(clippy::panic)]
#[allow(clippy::expect_used)]
mod recourse_tests {
    use geom_core::{Band, BandError, Dimension, Indeterminate, MarginDiag, Sign, Told};
    use topo::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, VertexKey};

    use super::{
        BlendDecision, BlendError, BlendSite, BlendSizeRefusal, Breach, CHAMFER_ARM_RECOURSE,
        CONTACT_UNBUILT_RECOURSE, ClassifiedMargin, Convexity, FILLET3_ASSEMBLY_RECOURSE,
        FILLET3_CHAIN_RECOURSE, FILLET3_CONVEXITY_RECOURSE, FILLET3_GEOMETRY_RECOURSE,
        FILLET3_INSIDE_RECOURSE, FILLET3_MIXED_CORNER_RECOURSE, FILLET3_RADIUS_RECOURSE,
        FILLET3_RING_RECOURSE, FILLET3_SIZE_RECOURSE, FILLET3_SPINE_KIND_RECOURSE,
        FILLET3_SPINE_RECOURSE, OddEdge, PairMiss, UnbuiltEnd,
    };
    use super::{
        FILLET3_BALL_ROOM_RECOURSE, FILLET3_KNIFE_RECOURSE, FILLET3_LAMINA_RECOURSE, KnifeRefusal,
        UnsettledWedge,
    };

    /// **A contact edge's must-carry escalation ends as the decision its
    /// reading asks**: the first-order arm and wedge each on their own
    /// lever with no tolerance (a smaller one decides a wedge
    /// transverse, which the surgery refuses), and the second-order
    /// separation on its lever with the tolerance that decides it, which
    /// either definite sign passes. A span no bound carries ends as a
    /// limit of the kernel, with no lever and no tolerance.
    #[test]
    fn a_contact_escalation_ends_as_the_decision_its_reading_asks() {
        use crate::swept::must_carry_fixtures::{arm, second_order, span, wedge};
        // At the least ε the second-order separation's tolerance stands
        // down; the decisions, levers and subjects still run.
        let tightens = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "a_contact_escalation_ends_as_the_decision_its_reading_asks",
        );
        for (escalation, want, offers) in [
            (arm(), BlendDecision::ContactArm, false),
            (wedge(), BlendDecision::ContactWedge, false),
            (span(), BlendDecision::ContactSpan, false),
            (second_order(), BlendDecision::ContactSecondOrder, true),
        ] {
            let source = escalation.diag();
            let decision = BlendDecision::of_contact(escalation.rung());
            assert_eq!(
                (decision, source),
                (want, escalation.diag()),
                "{escalation:?}"
            );
            let text = BlendError::Escalated {
                site: BlendSite::Link {
                    meet: crate::blend::Meet::Edge(EdgeKey::default()),
                    crescent: super::Crescent::First,
                },
                decision,
                source,
            }
            .render(geom_brep::recourse::Reading::Build);
            assert!(text.contains(want.lever()), "{want:?}: {text}");
            assert!(text.contains(want.subject()), "{want:?}: {text}");
            assert_eq!(
                text.contains(geom_core::NOT_YET_ENDING),
                want == BlendDecision::ContactSpan,
                "{want:?}: {text}"
            );
            assert_eq!(
                text.contains("tighten the tolerance below "),
                offers && tightens,
                "{want:?}: {text}"
            );
        }
    }

    /// **A requested edge's wedge whose walk spent its cap ends as the
    /// kernel's limit**, and one no bound reads as no way through yet.
    /// Mutant: the spent arm taken out of `WedgeEscalation::limit_ending`.
    #[test]
    fn a_wedge_whose_walk_spent_its_cap_is_the_kernels_limit() {
        use crate::swept::must_carry_fixtures::{span, spent_span};
        for (escalation, ending) in [
            (spent_span(), geom_core::KERNEL_LIMIT_RECOURSE),
            (span().escalation(), geom_core::NOT_YET_ENDING),
        ] {
            let text = BlendError::WedgeUnsettled {
                edge: EdgeKey::default(),
                wedge: UnsettledWedge::InBand(escalation),
            }
            .render(geom_brep::recourse::Reading::Build);
            assert!(text.ends_with(ending), "{text}");
        }
    }

    /// What a variant's `Display` is allowed to append.
    enum Recourse {
        /// This sentence, and no other.
        Exactly(&'static str),
        /// These sentences, and no other: a clearance refusal's levers.
        Each(Vec<&'static str>),
        /// None at all: the variant reports invalid input, or forwards
        /// another error's own text.
        None,
    }

    /// What [`FILLET3_CLEARANCE_RECOURSE`] is made of.
    fn clearance() -> Vec<&'static str> {
        use super::BlendLever::{Earlier, Geometry, Size};
        [Size { builds: None }, Geometry, Earlier]
            .iter()
            .map(super::BlendLever::words)
            .collect()
    }

    /// **The recourse contract, as one exhaustive table.**
    ///
    /// A recourse is advice, so it must be TRUE of the variant that
    /// appends it.
    ///
    /// **What `Recourse::None` means, exactly.** It says the variant
    /// appends no named CONSTANT — not that it offers the caller
    /// nothing. `Size` and `Repeated` both route here
    /// and both end their own `Display` arm in a second request
    /// ("supply a positive radius or setback", "request each edge or contact
    /// once"), which is a recourse by the definition issue 1278 uses.
    /// That advice is owed a followability pin exactly like a named
    /// sentence, and has one:
    /// `blend_recourse_followability::a_nonpositive_size_gives_advice_the_recourse_table_says_it_has_none_of`
    /// and
    /// `blend_recourse_followability::a_repeated_edge_gives_advice_the_recourse_table_says_it_has_none_of`
    /// execute both requests. `NotFinished` routes here too: each of its
    /// findings ends in its family's recourse, as `BodyNotIntact`'s
    /// scaffolding breach ends in its recourse, whose advice
    /// `blend_operand_gate::the_counterclockwise_wedge_blends_outward_at_both_doors`
    /// follows. Reading this row as "no advice" is what made an
    /// inventory keyed on the constants miss them.
    ///
    /// **What the match enforces, and what it does not.** The match is
    /// exhaustive, so a new variant is a compile error here: no
    /// variant can be missing a DECISION. Nothing in the match makes
    /// that variant *render*, and Rust cannot enumerate a type's
    /// variants, so `seeds` is hand-written and carries one value of
    /// every variant this table names. Nothing compiles that list
    /// against this one: a variant added here and not there loses its
    /// rendering silently.
    ///
    /// **The blind spot this module cannot close from inside**:
    /// [`ALL_RECOURSES`]
    /// is hand-written for the same reason (Rust cannot enumerate a
    /// module's constants), so a recourse constant that appears in
    /// neither [`ALL_RECOURSES`] nor any `Display` arm is invisible to every row
    /// here. The D2 site suite reads this same array and reaches
    /// refusals through `fillet_edges`, which is the check on whether a
    /// SITE picks the right class —
    /// `review_d2_recourse_at_the_site::a_run_out_refusal_gives_corner_advice_and_no_assembly_advice`
    /// is the row that check rides on; neither suite enumerates the
    /// constants.
    fn contract(err: &BlendError) -> Recourse {
        match err {
            BlendError::Band(_) => Recourse::None,
            BlendError::ChainNotConnected { .. } => Recourse::Exactly(FILLET3_CHAIN_RECOURSE),
            BlendError::RadiusHeadroom { .. } => Recourse::Exactly(FILLET3_RADIUS_RECOURSE),
            BlendError::FaceClearanceUncertified { .. } => Recourse::Each(
                (err.story().expect("a clearance story").levers.iter())
                    .map(super::BlendLever::words)
                    .collect(),
            ),
            BlendError::FaceClearance { .. } | BlendError::ReachSpent { .. } => {
                Recourse::Each(clearance())
            }
            BlendError::WedgeUnsettled {
                wedge: UnsettledWedge::InBand(escalation),
                ..
            } if escalation.rung().is_chart_limit() => Recourse::None,
            BlendError::WedgeUnsettled {
                wedge: UnsettledWedge::InBand(escalation),
                ..
            } => Recourse::Exactly(BlendDecision::of_wedge(escalation.rung()).lever()),
            BlendError::WedgeUnsettled {
                wedge: UnsettledWedge::Mixed(stations),
                ..
            } if !stations.is_first_order() && !stations.is_undecided() => Recourse::None,
            BlendError::WedgeUnsettled {
                wedge: UnsettledWedge::Mixed(stations),
                ..
            } => Recourse::Exactly(super::mixed_recourse(*stations)),
            BlendError::WedgeUnsettled {
                wedge: UnsettledWedge::Lamina,
                ..
            } => Recourse::Exactly(FILLET3_LAMINA_RECOURSE),
            BlendError::KnifeEdge {
                refusal: KnifeRefusal::NoRoom { .. },
                ..
            } => Recourse::Exactly(FILLET3_KNIFE_RECOURSE),
            BlendError::BallDoesNotFit { .. } => Recourse::Exactly(FILLET3_BALL_ROOM_RECOURSE),
            BlendError::SetbackDoesNotFit { .. } => {
                Recourse::Exactly(crate::blend::CHAMFER_ROOM_RECOURSE)
            }
            BlendError::SpineIrregular { .. } => Recourse::Exactly(FILLET3_SPINE_RECOURSE),
            BlendError::Ungrown(ungrown) => {
                ungrown.decision().map_or(Recourse::None, |(decision, _)| {
                    Recourse::Exactly(decision.lever())
                })
            }
            // The fit's refusal carries its own ending.
            BlendError::Unfitted { .. } => Recourse::None,
            BlendError::UnbuiltRun { why, .. } => Recourse::Exactly(why.recourse()),
            BlendError::ChainNotG1 { .. } => Recourse::Exactly(FILLET3_CHAIN_RECOURSE),
            BlendError::ConvexitySignFlip { .. } => Recourse::Exactly(FILLET3_CONVEXITY_RECOURSE),
            BlendError::UnbuiltEnd(end) => Recourse::Exactly(end.recourse()),
            BlendError::ObliqueMixedCorner { .. } => {
                Recourse::Exactly(FILLET3_MIXED_CORNER_RECOURSE)
            }
            BlendError::SpineUnsupported { .. } => Recourse::Exactly(FILLET3_SPINE_KIND_RECOURSE),
            BlendError::ChamferArmUnsupported { .. } => Recourse::Exactly(CHAMFER_ARM_RECOURSE),
            // A limit of the kernel: its one ending, and no lever.
            BlendError::Escalated {
                decision: BlendDecision::ContactSpan,
                ..
            } => Recourse::None,
            BlendError::Escalated {
                decision: BlendDecision::FaceClearance,
                ..
            } => Recourse::Each(clearance()),
            BlendError::Escalated { decision, .. } => Recourse::Exactly(decision.lever()),
            // The surgery's own frontiers (D2 addendum row 2).
            BlendError::UnsupportedChain { .. } => Recourse::Exactly(FILLET3_ASSEMBLY_RECOURSE),
            BlendError::UnsupportedGeometry { .. } => Recourse::Exactly(FILLET3_GEOMETRY_RECOURSE),
            BlendError::RingClearance { .. } => Recourse::Exactly(FILLET3_RING_RECOURSE),
            BlendError::WhollyInside { .. } => Recourse::Exactly(FILLET3_INSIDE_RECOURSE),
            // Invalid input (row 1), and the two forwarding variants.
            BlendError::Repeated { .. } => Recourse::None,
            BlendError::CapTurnUnread { .. } => Recourse::Exactly(super::CONTACT_CAP_RING_RECOURSE),
            BlendError::ContactUnbuilt { .. } => Recourse::Exactly(CONTACT_UNBUILT_RECOURSE),
            // Invalid input or a limit, whose own Display ends on its
            // lever, the size.
            BlendError::Size {
                refusal: BlendSizeRefusal::Size(_),
            } => Recourse::None,
            BlendError::Size {
                refusal: BlendSizeRefusal::Band(_),
            } => Recourse::Exactly(FILLET3_SIZE_RECOURSE),
            BlendError::ComputedSize { .. } => Recourse::None,
            BlendError::BodyNotIntact { .. } => Recourse::None,
            BlendError::NotFinished { .. } => Recourse::None,
            BlendError::Carry { .. } => Recourse::Exactly(topo::CarryRefusal::RECOURSE),
            // The surgery's own invariant (row 4, announced).
            BlendError::SurgeryInvariant { .. } => Recourse::None,
            BlendError::Op { .. } => Recourse::None,
            // The join's refusal carries its own ending.
            BlendError::Join { .. } => Recourse::None,
        }
    }

    /// **One value of every `BlendError` variant**, in the enum's
    /// own declaration order so the two lists read side by side.
    ///
    /// Rust cannot enumerate a type's variants, so this list is
    /// hand-written and nothing compiles it against the enum: adding a
    /// variant is caught by `contract`'s exhaustive match, adding it
    /// HERE is not. Every row below is rendered by
    /// `a_recourse_is_appended_only_where_the_table_allows_it`, and
    /// the sentences they render are checked against [`ALL_RECOURSES`] by
    /// `every_recourse_sentence_is_rendered_by_some_variant`.
    ///
    /// A variant whose sentence is chosen by a payload field appears
    /// once per choice: `UnbuiltEnd` once per tag (the run-out with and
    /// without its odd edge),
    /// `FaceClearanceUncertified` per what its door found, `RingClearance` per
    /// `chain`, `BodyNotIntact` per [`Breach`], and `Escalated` once per
    /// [`BlendDecision`], from the closed set itself.
    fn seeds() -> Vec<BlendError> {
        let band = Band::new(1e-9, 1e-6).expect("a band");
        let decided = |decision: BlendDecision, m: f64, sign| ClassifiedMargin {
            predicate: decision.predicate(),
            reading: MarginDiag::value(m),
            band,
            sign,
        };
        let coaxiality = decided(
            crate::blend::BlendDecision::SupportCoaxiality,
            1e-3,
            Sign::Positive,
        );
        // A clearance refusal a search answered so.
        let searched = |apart, none_down_to, cross_chain| BlendError::FaceClearanceUncertified {
            face: FaceKey::default(),
            margin: decided(
                crate::blend::BlendDecision::FaceClearance,
                -1e-3,
                Sign::Negative,
            ),
            gap: MarginDiag::value(0.2),
            fit: Some(Box::new(super::ClearanceFit {
                search: Some(super::build::Search::stated(apart, none_down_to)),
                ..super::ClearanceFit::default()
            })),
            cross_chain,
        };
        let mut seeds = vec![
            BlendError::Band(BandError::Empty {
                zero: 1.0,
                escalate: 0.5,
            }),
            BlendError::ChainNotConnected {
                edge: EdgeKey::default(),
            },
            BlendError::RadiusHeadroom {
                face: FaceKey::default(),
                margin: decided(
                    crate::blend::BlendDecision::RadiusHeadroom,
                    -1e-3,
                    Sign::Negative,
                ),
                radius: 0.5,
            },
            BlendError::FaceClearanceUncertified {
                face: FaceKey::default(),
                margin: decided(
                    crate::blend::BlendDecision::FaceClearance,
                    -1e-3,
                    Sign::Negative,
                ),
                gap: MarginDiag::value(0.2),
                fit: Some(Box::new(super::ClearanceFit {
                    size: None,
                    measured: Some((
                        Told::computed(&0.25, Dimension::Length)
                            .beside(&Told::computed(&0.2, Dimension::Length)),
                        super::Room::BetweenEdges,
                    )),
                    share: Some(0.8),
                    search: None,
                })),
                cross_chain: false,
            },
            BlendError::FaceClearanceUncertified {
                face: FaceKey::default(),
                margin: decided(
                    crate::blend::BlendDecision::FaceClearance,
                    -1e-3,
                    Sign::Negative,
                ),
                gap: MarginDiag::value(0.2),
                fit: Some(Box::new(super::ClearanceFit {
                    size: None,
                    measured: Some((
                        Told::computed(&0.25, Dimension::Length)
                            .beside(&Told::computed(&0.2, Dimension::Length)),
                        super::Room::BetweenEdges,
                    )),
                    share: None,
                    search: Some(super::build::Search::stated(true, None)),
                })),
                cross_chain: true,
            },
            BlendError::FaceClearanceUncertified {
                face: FaceKey::default(),
                margin: decided(
                    crate::blend::BlendDecision::FaceClearance,
                    -1e-3,
                    Sign::Negative,
                ),
                gap: MarginDiag::value(0.2),
                fit: Some(Box::new(super::ClearanceFit {
                    size: None,
                    measured: Some((
                        Told::computed(&0.25, Dimension::Length)
                            .beside(&Told::computed(&0.2, Dimension::Length)),
                        super::Room::BetweenEdges,
                    )),
                    share: None,
                    search: Some(super::build::Search::stated(
                        false,
                        Some((
                            0.05,
                            Some(UnbuiltEnd::Seam {
                                vertex: VertexKey::default(),
                            }),
                        )),
                    )),
                })),
                cross_chain: false,
            },
            searched(false, Some((0.05, None)), false),
            searched(false, Some((0.05, None)), true),
            searched(true, Some((0.05, None)), true),
            searched(
                false,
                Some((
                    0.05,
                    Some(UnbuiltEnd::FootInsideAFace {
                        vertex: VertexKey::default(),
                    }),
                )),
                false,
            ),
            BlendError::FaceClearance {
                at: EntityId::Face(FaceKey::default()),
                chain: Convexity::Convex,
                margin: decided(
                    crate::blend::BlendDecision::FaceClearance,
                    -1e-3,
                    Sign::Negative,
                ),
                bounded: false,
            },
            BlendError::FaceClearance {
                at: EntityId::Face(FaceKey::default()),
                chain: Convexity::Concave,
                margin: decided(
                    crate::blend::BlendDecision::FaceClearance,
                    -1e-3,
                    Sign::Negative,
                ),
                bounded: true,
            },
            BlendError::ReachSpent {
                at: EntityId::Face(FaceKey::default()),
                chain: Convexity::Convex,
                reached: MarginDiag::value(-1e-3),
                out: geom_core::work::Allowed::fixed(geom_core::work::Cap::new(
                    &geom_core::work::Counted {
                        name: "a_rows_cells",
                        unit: "cells",
                    },
                    8,
                ))
                .ran_out(8),
            },
            BlendError::WedgeUnsettled {
                edge: EdgeKey::default(),
                wedge: UnsettledWedge::Lamina,
            },
            BlendError::WedgeUnsettled {
                edge: EdgeKey::default(),
                wedge: UnsettledWedge::Mixed(geom_brep::MixedStations::Sign {
                    convex: 1,
                    concave: 2,
                }),
            },
            BlendError::WedgeUnsettled {
                edge: EdgeKey::default(),
                wedge: UnsettledWedge::Mixed(geom_brep::MixedStations::Class {
                    transverse: 1,
                    smooth: 2,
                }),
            },
            BlendError::WedgeUnsettled {
                edge: EdgeKey::default(),
                wedge: UnsettledWedge::Mixed(geom_brep::MixedStations::End { cusp: 1, slit: 2 }),
            },
            BlendError::WedgeUnsettled {
                edge: EdgeKey::default(),
                wedge: UnsettledWedge::Mixed(geom_brep::MixedStations::Contrary { crossing: true }),
            },
            BlendError::KnifeEdge {
                meet: crate::blend::Meet::Edge(EdgeKey::default()),
                margin: decided(
                    crate::blend::BlendDecision::KnifeRoom,
                    -1e-3,
                    Sign::Negative,
                ),
                refusal: KnifeRefusal::NoRoom { radius: 1.2 },
            },
            BlendError::BallDoesNotFit {
                meet: crate::blend::Meet::Edge(EdgeKey::default()),
                margin: decided(crate::blend::BlendDecision::BallRoom, -0.2, Sign::Negative),
                radius: 0.6,
            },
            BlendError::SetbackDoesNotFit {
                meet: crate::blend::Meet::Edge(EdgeKey::default()),
                margin: decided(
                    crate::blend::BlendDecision::ChamferRoom,
                    -0.2,
                    Sign::Negative,
                ),
                setback: 0.6,
            },
            BlendError::Ungrown(Box::new(crate::blend::Ungrown {
                meet: crate::blend::Meet::Edge(EdgeKey::default()),
                kind: crate::blend::BlendKind::Fillet,
                size: 0.4,
                at: geom_core::Point3::new(0.0, 0.6, 0.0),
                why: crate::blend::UngrownWhy::Folds {
                    margin: decided(
                        crate::blend::BlendDecision::SpineRegularity,
                        -1e-3,
                        Sign::Negative,
                    ),
                },
            })),
            BlendError::Ungrown(Box::new(crate::blend::Ungrown {
                meet: crate::blend::Meet::Edge(EdgeKey::default()),
                kind: crate::blend::BlendKind::Chamfer,
                size: 0.4,
                at: geom_core::Point3::new(0.0, 0.6, 0.0),
                why: crate::blend::UngrownWhy::Undecided {
                    proved: Told::computed(&0.3, Dimension::Length),
                },
            })),
            BlendError::Unfitted {
                edge: EdgeKey::default(),
                refusal: Box::new(geom_brep::BlendFitError::SpineLost {
                    at: [0.0, 0.01, 0.0],
                }),
            },
            BlendError::UnbuiltRun {
                edge: EdgeKey::default(),
                at: EntityId::Vertex(VertexKey::default()),
                why: crate::blend::UnbuiltRun::SeamsPart,
            },
            BlendError::UnbuiltRun {
                edge: EdgeKey::default(),
                at: EntityId::Vertex(VertexKey::default()),
                why: crate::blend::UnbuiltRun::NoSeam,
            },
            BlendError::UnbuiltRun {
                edge: EdgeKey::default(),
                at: EntityId::Edge(EdgeKey::default()),
                why: crate::blend::UnbuiltRun::Taken,
            },
            BlendError::SpineIrregular {
                margin: decided(
                    crate::blend::BlendDecision::SpineRegularity,
                    -1e-3,
                    Sign::Negative,
                ),
                radius: 0.5,
            },
            BlendError::ChainNotG1 {
                vertex: VertexKey::default(),
                margin: decided(crate::blend::BlendDecision::ChainG1, 1e-3, Sign::Positive),
                arm: MarginDiag::value(0.5),
            },
            BlendError::ConvexitySignFlip {
                edge: EdgeKey::default(),
                margin: decided(BlendDecision::ConvexitySign, -1e-3, Sign::Negative),
                chain: Convexity::Convex,
            },
            BlendError::ObliqueMixedCorner {
                vertex: VertexKey::default(),
                odd: EdgeKey::default(),
                margin: decided(
                    crate::blend::BlendDecision::CapTransverse,
                    1e-3,
                    Sign::Positive,
                ),
            },
            BlendError::SpineUnsupported {
                meet: crate::blend::Meet::Edge(EdgeKey::default()),
                supports: "a support pair with no analytic arm",
                miss: PairMiss::Kinds,
            },
            BlendError::SpineUnsupported {
                meet: crate::blend::Meet::Edge(EdgeKey::default()),
                supports: "a curved support pair off one axis",
                miss: PairMiss::NotCoaxial(coaxiality),
            },
            BlendError::ChamferArmUnsupported {
                meet: crate::blend::Meet::Edge(EdgeKey::default()),
                supports: "non-(plane–plane)",
                miss: PairMiss::Kinds,
            },
            BlendError::ChamferArmUnsupported {
                meet: crate::blend::Meet::Edge(EdgeKey::default()),
                supports: "non-(plane–plane)",
                miss: PairMiss::NotCoaxial(coaxiality),
            },
            BlendError::CapTurnUnread {
                contact: topo::Contact::new(
                    &topo::Body::<f64>::new(),
                    topo::Cell::Edge(EdgeKey::default()),
                    topo::Cell::Face(FaceKey::default()),
                )
                .expect("two cells of an empty body bound nothing"),
                unread: topo::LoopTurnUnread::fixture(Indeterminate {
                    margin: MarginDiag::value(0.0),
                    band,
                    predicate: topo::LoopTurnRead::Gap.erased(),
                    terminal_sliver: false,
                }),
            },
            BlendError::Repeated {
                meet: crate::blend::Meet::Edge(EdgeKey::default()),
            },
            BlendError::ContactUnbuilt {
                contact: topo::Contact::new(
                    &topo::Body::<f64>::new(),
                    topo::Cell::Edge(EdgeKey::default()),
                    topo::Cell::Face(FaceKey::default()),
                )
                .expect("two cells of an empty body bound nothing"),
                why: super::ContactUnbuilt::Transverse,
            },
            BlendError::Size {
                refusal: BlendSizeRefusal::Size(
                    geom_core::Size::given(0.0).expect_err("zero refuses"),
                ),
            },
            BlendError::Size {
                refusal: BlendSizeRefusal::Size(
                    geom_core::Size::given(f64::INFINITY).expect_err("an infinite size refuses"),
                ),
            },
            BlendError::Size {
                refusal: BlendSizeRefusal::Band(decided(BlendDecision::Size, 1e-12, Sign::Zero)),
            },
            BlendError::ComputedSize {
                at: EntityId::Edge(EdgeKey::default()),
                size: super::arms::ArmSize::Trim,
                refusal: geom_core::Size::new(f64::INFINITY).expect_err("an infinite size refuses"),
            },
            BlendError::UnsupportedChain {
                edge: EdgeKey::default(),
                detail: "a chain shape that is not built",
            },
            BlendError::UnsupportedGeometry {
                at: EntityId::Face(FaceKey::default()),
                detail: "a stored shape the closed forms do not cover",
            },
            BlendError::BodyNotIntact {
                at: EntityId::HalfEdge(HalfEdgeKey::default()),
                breach: Breach::Unresolved,
                detail: "a reference the plan followed",
            },
            BlendError::BodyNotIntact {
                at: EntityId::Loop(LoopKey::default()),
                breach: Breach::Unwalked,
                detail: "a cycle the plan walked",
            },
            BlendError::BodyNotIntact {
                at: EntityId::Vertex(VertexKey::default()),
                breach: Breach::Disagrees,
                detail: "a corner the verdict classified",
            },
            BlendError::BodyNotIntact {
                at: EntityId::Edge(EdgeKey::default()),
                breach: Breach::Scaffolding,
                detail: "a rim edge carries no certified carrier",
            },
            BlendError::NotFinished {
                findings: topo::NotFinished::for_tests(vec![
                    topo::ValidationError::NegativeVolume {
                        solid: topo::entity::SolidKey::default(),
                    },
                ]),
            },
            BlendError::SurgeryInvariant {
                at: EntityId::Face(FaceKey::default()),
                detail: "an invariant this carve's own earlier steps establish",
            },
            BlendError::RingClearance {
                face: FaceKey::default(),
                chain: Convexity::Convex,
                margin: decided(
                    crate::blend::BlendDecision::RingClearance,
                    -1e-3,
                    Sign::Negative,
                ),
                bounded: false,
            },
            BlendError::RingClearance {
                face: FaceKey::default(),
                chain: Convexity::Concave,
                margin: decided(
                    crate::blend::BlendDecision::RingClearance,
                    -1e-3,
                    Sign::Negative,
                ),
                bounded: false,
            },
            BlendError::WhollyInside {
                at: EntityId::Face(FaceKey::default()),
                chain: Convexity::Convex,
                margin: decided(
                    crate::blend::BlendDecision::FaceClearance,
                    -1e-3,
                    Sign::Negative,
                ),
            },
            BlendError::Op {
                site: "strut mev",
                source: Box::new(topo::EulerOpError::DescriptionNotAdjacent {
                    edge: topo::EdgeSubject::Minted,
                }),
            },
            BlendError::Join {
                refusal: topo::JoinRefusal::CarrierUnsupported {
                    carrier: geom::CurveKind::Nurbs,
                    closed: false,
                },
            },
        ];
        seeds.extend(
            BlendDecision::ALL
                .iter()
                .map(|&decision| BlendError::Escalated {
                    site: BlendSite::Chain,
                    decision,
                    source: Indeterminate {
                        margin: MarginDiag::value(0.0),
                        band,
                        predicate: decision.predicate(),
                        terminal_sliver: false,
                    },
                }),
        );
        let (vertex, edge) = (VertexKey::default(), EdgeKey::default());
        seeds.extend(
            [
                UnbuiltEnd::Valence { vertex, valence: 4 },
                UnbuiltEnd::DependentNormals {
                    vertex,
                    margin: None,
                },
                UnbuiltEnd::DependentNormals {
                    vertex,
                    margin: Some(decided(
                        crate::blend::BlendDecision::CornerIndependence,
                        1e-12,
                        Sign::Zero,
                    )),
                },
                // Above the floor at this band's K, so the tolerance is
                // offered rather than named out of reach.
                UnbuiltEnd::DependentNormals {
                    vertex,
                    margin: Some(decided(
                        crate::blend::BlendDecision::CornerIndependence,
                        5e-10,
                        Sign::Zero,
                    )),
                },
                UnbuiltEnd::Seam { vertex },
                UnbuiltEnd::Indeterminate { vertex },
                UnbuiltEnd::CurvedEndFace { vertex },
                UnbuiltEnd::ObliqueEndFace {
                    vertex,
                    margin: decided(
                        crate::blend::BlendDecision::CapTransverse,
                        1e-3,
                        Sign::Positive,
                    ),
                },
                UnbuiltEnd::FootInsideAFace { vertex },
                UnbuiltEnd::NearlyTangent { vertex },
                UnbuiltEnd::SeamUnread {
                    vertex,
                    kind: crate::blend::BlendKind::Fillet,
                },
                UnbuiltEnd::SeamUnread {
                    vertex,
                    kind: crate::blend::BlendKind::Chamfer,
                },
                UnbuiltEnd::BandsApart {
                    vertex,
                    below: 0.5,
                    margin: decided(
                        crate::blend::BlendDecision::TurnTrims,
                        -1e-3,
                        Sign::Negative,
                    ),
                },
                UnbuiltEnd::WallsLeanApart {
                    vertex,
                    margin: decided(
                        crate::blend::BlendDecision::TurnWallsLean,
                        1e-3,
                        Sign::Positive,
                    ),
                },
                UnbuiltEnd::FeetCross {
                    edge,
                    margin: decided(
                        crate::blend::BlendDecision::CutOffFeet,
                        -1e-3,
                        Sign::Negative,
                    ),
                },
                UnbuiltEnd::FeetCross {
                    edge,
                    margin: decided(crate::blend::BlendDecision::CutOffFeet, 1e-12, Sign::Zero),
                },
                UnbuiltEnd::FaceCloses {
                    edge,
                    below: 0.5,
                    margin: decided(
                        crate::blend::BlendDecision::FaceTrims,
                        -1e-3,
                        Sign::Negative,
                    ),
                },
                UnbuiltEnd::RoundMixedCorner {
                    vertex,
                    odd: OddEdge {
                        edge,
                        convexity: Convexity::Concave,
                    },
                },
                UnbuiltEnd::RunOut {
                    vertex,
                    unrequested: edge,
                    odd: None,
                },
                UnbuiltEnd::RunOut {
                    vertex,
                    unrequested: edge,
                    odd: Some(OddEdge {
                        edge,
                        convexity: Convexity::Concave,
                    }),
                },
            ]
            .map(BlendError::UnbuiltEnd),
        );
        seeds
    }

    /// Which of [`ALL_RECOURSES`] appear in `text`, one that is part of
    /// another there left to the other: a ring's sentence begins with
    /// the size lever's words.
    fn recourses_in(text: &str) -> Vec<&'static str> {
        let found: Vec<&'static str> = super::ALL_RECOURSES
            .into_iter()
            .map(|(_, r)| r)
            .filter(|r| text.contains(r))
            .collect();
        (found.iter().copied())
            .filter(|r| !found.iter().any(|other| other != r && other.contains(r)))
            .collect()
    }

    /// **`BodyNotIntact` states the cause its breach names, and no
    /// other**: only an unresolved key is rendered as one that did not
    /// resolve, and only scaffolding — which a door refuses with the
    /// same advice — has a way through.
    #[test]
    fn body_not_intact_renders_each_breach_as_its_own_cause() {
        let at = EntityId::Face(FaceKey::default());
        let render = |breach| {
            BlendError::BodyNotIntact {
                at,
                breach,
                detail: "a support",
            }
            .render(geom_brep::recourse::Reading::Build)
        };
        let none = "There is no way through".to_owned();
        let finish = format!("Recourse: {}", topo::SCAFFOLDING_RECOURSE);
        for (breach, cause, way) in [
            (Breach::Unresolved, format!("{at} did not resolve"), &none),
            (
                Breach::Unwalked,
                format!("the walk from {at} did not close"),
                &none,
            ),
            (
                Breach::Disagrees,
                format!("{at} resolved, but its structure disagrees with the blend's reading"),
                &none,
            ),
            (
                Breach::Scaffolding,
                format!("{at} is construction scaffolding a finished body does not hold"),
                &finish,
            ),
        ] {
            assert_eq!(
                render(breach),
                format!("a support — {cause}, so the body is not intact there. {way}"),
                "{breach:?}"
            );
        }
    }

    /// **A decided-dependent corner whose spread a run's tolerance can
    /// decide offers that tolerance**, after the decision's own lever;
    /// one under the floor names it out of reach instead.
    #[test]
    fn a_decided_dependent_corner_offers_the_tolerance_that_decides_it() {
        let band = Band::new(1e-9, 1e-6).expect("a band");
        let render = |m: f64| {
            let decided = geom_core::Decided {
                sign: Sign::Zero,
                margin: MarginDiag::value(m),
                predicate: BlendDecision::CornerIndependence.predicate(),
            };
            BlendError::UnbuiltEnd(UnbuiltEnd::DependentNormals {
                vertex: VertexKey::default(),
                margin: Some(ClassifiedMargin::of(decided, band)),
            })
            .render(geom_brep::recourse::Reading::Build)
        };
        let (offered, floor) = (render(5e-10), render(1e-12));
        for text in [&offered, &floor] {
            assert!(
                text.contains(super::FILLET3_CORNER_INDEPENDENCE_RECOURSE),
                "led by the decision's lever: {text}"
            );
        }
        assert!(
            offered.ends_with(
                "if this spread of the face normals is intended, tighten the tolerance below \
                 5e-13 m"
            ),
            "a spread of 5e-10 m at K = 1000 offers m/K: {offered}"
        );
        assert!(
            floor.contains("no tolerance a run admits decides this spread"),
            "a spread of 1e-12 m at K = 1000 is under the floor: {floor}"
        );
    }

    #[test]
    fn a_recourse_is_appended_only_where_the_table_allows_it() {
        for seed in seeds() {
            let text = seed.render(geom_brep::recourse::Reading::Build);
            let found = recourses_in(&text);
            match contract(&seed) {
                Recourse::Exactly(one) => assert!(
                    found == [one],
                    "{seed:?} must carry exactly its own recourse, found {} — {text}",
                    found.len()
                ),
                Recourse::Each(mut each) => {
                    let mut found = found;
                    each.sort_unstable();
                    found.sort_unstable();
                    assert_eq!(found, each, "{seed:?} must carry its levers — {text}");
                }
                Recourse::None => assert!(
                    found.is_empty(),
                    "{seed:?} reports invalid input and must give no recourse: \
                     {text}"
                ),
            }
        }
    }

    /// **Every sentence in [`ALL_RECOURSES`] is appended by some variant.** A
    /// recourse constant no refusal renders is advice the kernel never
    /// gives, and a seed list that reaches only some of the constants
    /// leaves the rest asserted by nothing anywhere: the row above
    /// checks what a seeded variant appends, never that a constant is
    /// appended at all.
    ///
    /// This is the completeness the suites in `tests/` defer to, and
    /// it is completeness over [`ALL_RECOURSES`] — not over the module's
    /// constants, which nothing enumerates (see `contract`).
    #[test]
    fn every_recourse_sentence_is_rendered_by_some_variant() {
        let rendered: Vec<&'static str> = seeds()
            .iter()
            .flat_map(|seed| recourses_in(&seed.render(geom_brep::recourse::Reading::Build)))
            .collect();
        for (_, sentence) in super::ALL_RECOURSES {
            assert!(
                rendered.contains(&sentence),
                "no seeded variant appends {sentence:?} — either the constant is dead or \
                 the variant that appends it is unseeded"
            );
        }
    }

    /// **`RingClearance` says what the blend does to the part of the
    /// face the ring or edge lies in, per material side**: cuts it away
    /// under a convex chain, buries it under a concave one — and never
    /// the other side's verb, since both sides refuse through this one
    /// variant.
    #[test]
    fn the_ring_clearance_sentence_follows_the_chains_convexity() {
        for (chain, says, never) in [
            (
                Convexity::Convex,
                "cuts away with the material it removes",
                "adds",
            ),
            (
                Convexity::Concave,
                "buries under the material it adds",
                "removes",
            ),
        ] {
            let text = BlendError::RingClearance {
                face: FaceKey::default(),
                chain,
                margin: ClassifiedMargin {
                    predicate: crate::blend::BlendDecision::RingClearance.erased(),
                    reading: MarginDiag::value(-1e-3),
                    band: Band::new(1e-9, 1e-6).expect("a band"),
                    sign: Sign::Negative,
                },
                bounded: false,
            }
            .render(geom_brep::recourse::Reading::Build);
            assert!(text.contains(says), "{chain}: {text}");
            assert!(!text.contains(never), "{chain}: {text}");
        }
    }

    /// **A `bounded` ring clearance says it could not certify the edge
    /// clear, never that the edge reaches the part the blend replaces**
    /// — the margin it carries is a bound, not a measurement.
    #[test]
    fn a_bounded_ring_clearance_says_it_could_not_certify() {
        let render = |bounded| {
            BlendError::RingClearance {
                face: FaceKey::default(),
                chain: Convexity::Convex,
                margin: ClassifiedMargin {
                    predicate: crate::blend::BlendDecision::RingClearance.erased(),
                    reading: MarginDiag::value(-1e-3),
                    band: Band::new(1e-9, 1e-6).expect("a band"),
                    sign: Sign::Negative,
                },
                bounded,
            }
            .render(geom_brep::recourse::Reading::Build)
        };
        let (bound, measured) = (render(true), render(false));
        assert!(
            bound.contains("cannot be certified clear") && bound.contains("a bound over the edge"),
            "{bound}"
        );
        assert!(!bound.contains("lies in"), "{bound}");
        assert!(measured.contains("a ring or edge lies in"), "{measured}");
        assert!(!measured.contains("certified clear"), "{measured}");
    }

    /// **No refusal this enum can render carries a `Debug` field
    /// dump.**
    ///
    /// A `BlendError` reaches Python as its text rendered at a build, and
    /// `pncad-py`'s prose gate asserts on every raise that the text
    /// carries no `" { "` — the fingerprint `Debug` puts on a
    /// named-field struct or struct variant. That assertion is live in
    /// every profile, so a payload rendered through `Debug` here does
    /// not degrade the message: it panics the binding at the arm that
    /// means to refuse.
    ///
    /// The check is over [`seeds`] rather than over the payload types,
    /// so it holds for whatever a new arm renders; what it cannot see
    /// is a variant, or a payload variant, that [`seeds`] does not
    /// carry.
    #[test]
    fn no_refusal_renders_a_field_brace_dump() {
        for seed in seeds() {
            let text = seed.render(geom_brep::recourse::Reading::Build);
            assert!(
                !text.contains(" { "),
                "{seed:?} renders a payload through `Debug`, which panics the \
                 binding's prose gate instead of raising: {text}"
            );
        }
    }

    /// **A refusal's site cites what it is about first**, and every
    /// other entity it names after: an oblique corner's odd edge before
    /// its vertex, a run-out's unrequested edge before the vertex it
    /// leaves, and a clearance screen's face, which `edge` cannot carry.
    #[test]
    fn a_site_cites_the_entity_an_arm_is_about_first() {
        let keys = |e: &BlendError| e.site().into_iter().map(|s| s.key).collect::<Vec<_>>();
        let seed = |is: fn(&BlendError) -> bool| {
            seeds()
                .into_iter()
                .find(is)
                .expect("the seeds hold the arm")
        };
        let (vertex, edge) = (VertexKey::default(), EdgeKey::default());
        let corner = seed(|s| matches!(s, BlendError::ObliqueMixedCorner { .. }));
        assert_eq!(
            keys(&corner),
            [EntityId::Edge(edge), EntityId::Vertex(vertex)],
            "the odd edge, then its corner"
        );
        assert_eq!(corner.edge(), Some(edge), "`edge` is the site's first edge");
        let run_out = BlendError::UnbuiltEnd(UnbuiltEnd::RunOut {
            vertex,
            unrequested: edge,
            odd: None,
        });
        assert_eq!(
            keys(&run_out),
            [EntityId::Edge(edge), EntityId::Vertex(vertex)],
            "the unrequested edge, then the vertex it leaves"
        );
        let screen = seed(|s| matches!(s, BlendError::FaceClearanceUncertified { .. }));
        assert_eq!(keys(&screen), [EntityId::Face(FaceKey::default())]);
        assert_eq!(screen.edge(), None, "a face-cited refusal is about no edge");
    }

    /// **A carrier frame's refusal is its decision's**, fed the
    /// degenerate input at the two mint doors every private band seam
    /// routes through (`arms::frame_about`, `arms::frame_along`): a
    /// residual in band escalates `BlendDecision::CarrierFrame`; a zero axis
    /// or a non-finite reference is the surgery's own invariant. A
    /// corner chart's, at the same doors, is the corner independence's.
    #[test]
    fn a_carrier_frame_refuses_as_its_decision_at_both_mint_doors() {
        use geom_core::{Point3, Tol, UnitVec3, Vec3};
        let band = Band::linear(Tol::witness()).expect("the band");
        let o = Point3::new(0.0, 0.0, 0.0);
        let aim = UnitVec3::exact_z();
        let mid = (band.zero() + band.escalate()) / 2.0;
        let edge = EdgeKey::default();
        let refused = super::carrier_frame_refused(BlendSite::edge(edge), EntityId::Edge(edge));
        let in_band = super::arms::frame_about(o, aim, Vec3::new(mid, 0.0, 1.0), band)
            .expect_err("a seam in band of the axis");
        match refused(in_band) {
            BlendError::Escalated {
                decision: BlendDecision::CarrierFrame,
                source,
                ..
            } => assert_eq!(
                source.predicate,
                crate::blend::BlendDecision::CarrierFrame.erased()
            ),
            other => panic!("an in-band seam escalates the carrier frame: {other:?}"),
        }
        let clear = super::arms::frame_about(o, aim, Vec3::new(1.0, 0.0, 1.0), band)
            .expect("a seam clear of the axis mints");
        let u = clear.u_ref();
        assert_eq!([u.x, u.y, u.z], [1.0, 0.0, 0.0], "the seam, bit for bit");
        let zero =
            super::arms::frame_along(o, Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), band)
                .expect_err("a zero axis");
        assert!(
            matches!(refused(zero), BlendError::SurgeryInvariant { .. }),
            "a zero axis is the surgery's invariant"
        );
        let poison = super::arms::frame_about(o, aim, Vec3::new(f64::NAN, 0.0, 0.0), band)
            .expect_err("a non-finite seam");
        assert!(
            matches!(refused(poison), BlendError::SurgeryInvariant { .. }),
            "a non-finite seam is the surgery's invariant"
        );
        let vertex = VertexKey::default();
        let corner = super::build::corner_frame_refused(vertex);
        let feet = |c: Vec3<f64>| {
            super::arms::corner_chart(
                o,
                [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), c],
                super::battery::corner_arm(1.0),
                band,
            )
        };
        match corner(feet(Vec3::new(1.0, 0.0, mid)).expect_err("a turn in band")) {
            BlendError::Escalated {
                decision: BlendDecision::CornerIndependence,
                ..
            } => {}
            other => panic!("an in-band corner turn escalates the independence: {other:?}"),
        }
        assert!(
            matches!(
                corner(feet(Vec3::new(1.0, 1.0, 0.0)).expect_err("dependent feet")),
                BlendError::UnbuiltEnd(super::UnbuiltEnd::DependentNormals { .. })
            ),
            "dependent feet are the dependent-normals end"
        );
    }
}
