//! The **chord-join core**: ch. 14 Program 14.10's `join`/`cut`
//! mechanics, and the section-chord geometry they mint with — one
//! implementation, shared by the two lanes that join null edges into
//! section polygons.
//!
//! # What the core is
//!
//! [`ChordJoiner`] connects two null-edge halves with up to two real
//! chord edges (head↔head and tail↔tail — each connecting edge's
//! endpoints lie on ONE side, pinned by test), and retires a
//! fully-joined null edge:
//!
//! `join(h1 = old end, h2 = new half)`:
//!
//! - same loop ⇒ `mef(Chords { he1: h1, he2: next(h2) })` (the book's
//!   `lmef(h1, h2->nxt)`; our [`MefSite::Chords`] documents the same
//!   run association, so the argument pair ports literally — and the
//!   mirror test pins the outcome, not the citation, tol), skipped
//!   where `prev(prev(h1)) == h2` AND the one edge between them is the
//!   section segment ([`SegmentEdge`]) — any other edge between needs
//!   its chord;
//! - different loops ⇒ `mekr` with the **ring chosen structurally**
//!   (the loop that is not the face's outer; the book's fixed
//!   `lmekr(h1, h2->nxt)` argument order assumes GWB's list layout —
//!   ours is explicit outer/ring data);
//! - then the second chord `mef(Chords { he1: h2, he2: next(h1) })`,
//!   skipped where `next(next(h1)) == h2` and the edge between is the
//!   segment; both chords are planned before either is minted
//!   ([`JoinPlan`]) and minted on the segment's one curve
//!   ([`SegmentCurve`]); if the first `mef` split a
//!   face that still owns rings, the rings are re-homed by trilean
//!   containment ([`crate::containment`] on a plane,
//!   [`path_ring_side`] on a cylinder, a sphere, a spheroid, a cone, a torus or a
//!   spline wall) +
//!   [`Body::ring_move`](crate::construction::Construct::ring_move) — the `laringmv` step (lkemr/ring-placement
//!   mirror site);
//! - two halves of one null edge making up a ring alone (a one-site
//!   section loop's pierce of a face [`reads_loop_side`] reads), or with the
//!   closed edge the segment runs along ⇒ the ring is promoted to a face
//!   and joined there, and the loop whose region holds the old face's
//!   outer loop goes back to it as a ring
//!   ([`ChordJoiner::join_lone_ring`]).
//!
//! `cut(edge)` retires a fully-joined null edge: halves in different
//! loops ⇒ `kef` (merge the two sliver faces — the killed side must be
//! a join-minted sliver, asserted); same loop ⇒ the section polygon is
//! COMPLETE and `kemr` leaves the 2-loop null face, which the core
//! hands back as [`CutOutcome::Completed`] with the roles UNRESOLVED.
//!
//! **Role resolution and side-specific certification are the callers'**
//! — that is what makes this core side-agnostic. The split lane
//! resolves roles by membership of its null edges' above-end set, reads
//! a slit trace and a polygon that bounds nothing
//! ([`JoinError::DegenerateSection`]) from the loops' topology; the
//! boolean lane resolves them from its own germ records.
//!
//! The [`JoinLane::BoolPlanar`] arm exists because the planar side of a
//! curved germ pair sections the OTHER operand's wall, which must arrive
//! by value.
//!
//! Its home follows `[topo.homes]` (`crates/topo/README.md`).
//!
//! # The apex vocabulary
//!
//! [`ApexSectionReading`] is how the section table's reading of a plane
//! against a cone disagrees with a walk that read the plane through the
//! cone's apex. It is declared here because [`apex_section_ruling`]
//! finds the disagreement and one of its arms carries the table's
//! [`JoinError`]; the split's reduction and the Boolean's pierce each
//! wrap it in their own refusal.
//!
//! # The section-chord geometry
//!
//! [`chord_spec`] answers what curve a chord between two vertices of a
//! divided face rides: `None` for planar faces (the straight-chord
//! lane), and for a curved face the section conic of the face's
//! carrier against the section plane — or, on the
//! [`JoinLane::BoolPlanar`] arm, of the plane against the partner wall.
//! Which of the conic's two arcs between the vertices is not asked of
//! the face: the lane that paired the chord's two ends already decided
//! it, and hands it over as the section's direction of departure at
//! each end ([`Leave`]) — the boolean's germ direction, the split's
//! conic walk. The chord only orients the arc along it
//! (`ChordJoinRead::ArcLeaveGerm`, `ChordJoinRead::ArcLeaveSection`), so a chord reads
//! no chart: every conic that reaches it takes its arc the same way. A
//! copy of an edge is the exception: it is that edge's curve, not a
//! section, oriented by the edge rather than by [`Leave`], and stated
//! in the chart of the face it divides where the edge's description is
//! not one a chord states ([`chord_description`]). An open edge's copy
//! ([`along_edge_spec`]) runs from whichever of the edge's ends null
//! edges tie the chord's start to. A closed edge's copy
//! ([`closed_edge_spec`]) runs beside the edge it copies, in a loop that
//! bounds no area, so it has to run against that edge's half there,
//! which is a question about the `mef` site, not the section
//! ([`closed_chord_runs_forward`]); it is always stated in the chart of
//! the face it divides. A transverse
//! whole-turn chord (a wrap edge's pierce) keeps [`Leave`]: each of its
//! two chords walls off a face bounded by one conic, and which of them
//! is the hole is read after the join, from the geometry ([`loop_holds_outer`]),
//! so either direction joins. A null strut's two chords run one way, so
//! that the face holding the strut bounds no area ([`Lone`]). A
//! section of two loops (a torus's) is first narrowed to the loop the
//! chord's sites lie on. What reaches it is bounded upstream, not here:
//! the boolean's planar side wires a cylinder, round or elliptic, a
//! sphere, spheroid, cone or torus partner, and the split's reduce refuses
//! a sphere and a torus.
//!
//! A **self-loop chord** (both ends one vertex) is a one-site section
//! loop's: a one-face closed wall cut across its one wrap edge, in the
//! split or the boolean, the chord being the whole section loop from the
//! vertex round to itself. Which one-site loops the boolean closes, and
//! as what (a lone ring [`ChordJoiner::join_lone_ring`], a null strut
//! [`Lone`] placed by [`ChordJoiner::place_piece`], a closed edge's copy
//! [`closed_edge_spec`]), is stated once, at
//! `boolean::join::closes_at_its_site`.
//! A chord between two copies of one site, which the null edges tie
//! ([`same_site`]), runs round the same way: a section loop that meets
//! a face's boundary at one site alone reaches it under whichever of
//! the site's copies the split's null edges leave there.
//! In the plane × plane
//! lane, on a planar face the split divides, or on a ruling section, a
//! self-loop is a lone site, and is `mef`'s self-loop with no carrier
//! ([`crate::null`]), which has no curve to bound anything with. A tangent ruling has no
//! self-loop: its two ends coincide along the ruling, which refuses. Nor
//! has a cone's parabola or hyperbola, which comes back to no point of it:
//! its arc of no length does not mint, which refuses.

use std::borrow::Cow;

use crate::loop_winding::turn::Region;
use crate::loop_winding::wall::{NoClosedForm, WallClosing, unrolled};
use geom::Conic;
use geom_brep::{EdgeCurveSpec, StatedCurve};
use geom_core::decision::Escalation;
use geom_core::k_stats::{Answer, Answered, AttemptEnd, Ended, Says, ask_in_turn, read_in_turn};
use geom_core::ladder::{Aborts, Refusal};
use geom_core::ladder::{Answering, Climb, Rung, climb, climb_agreeing};
use geom_core::{
    Band, Decide, Indeterminate, InfSpeed, Margin, Point3, Real, Sign, UnitVec3, Vec3,
};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::containment::{LoopContainment, PointInLoopError, point_in_loop};
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopBoundary, LoopKey, VertexKey};
use crate::euler::{EulerOpError, FaceSurface, MefSite, NewCurve};
use crate::euler_ring::MekrSite;
use crate::geometry::SurfaceKey;
use crate::live::Proven;
use crate::loop_side::{self, DivisionSide, ToCome};
use crate::loop_winding::LoopWinding;
use crate::null::CurveGeom;
#[cfg(test)]
use crate::ring_path::path_parity;
use crate::ring_path::{
    Carrier, CarrierPath, CertifiedArc, LoopArc, LoopSplit, PathRefusal, Quadric, RingPathRead,
};
use crate::unresolved::Unresolved;
use crate::validate::decide;
use geom_core::Tol;
use geom_core::scalar_map::MapScalar as _;

geom_core::decisions! {
    /// What a chord across a face is minted on: its section, its germs,
    /// and its sense.
    pub enum ChordJoinRead {
        /// A section's loop winds round the face.
        SectionLoop,
        /// A chord's arc leaves along its germ.
        ArcLeaveGerm,
        /// A chord's arc leaves its section's plane.
        ArcLeaveSection,
        /// An arc along its section leaves the same way.
        ArcLeaveSectionAligned,
        /// A carrier's own rounding is within its share of the band.
        ///
        /// A section chord's carrier's own resolution over its span
        /// ([`geom_brep::carrier_resolution::resolution`]) against
        /// the `ε/K` share of the band (metres), where the gate
        /// refuses one of its attachment pins: Zero reads an
        /// in-band pin as the input's
        /// ([`crate::validate::resolved_as`]).
        PinResolution,
        /// A chord's end is on its carrier but for the carrier's
        /// rounding.
        PinWithin,
        /// A carried chord's vertex is on the curve its two faces meet
        /// in, read off the faces and not the marched carrier
        /// (`off_the_section`).
        VertexOnSection,
        /// A tangent chord runs forward.
        Forward,
        /// A germ starts at a cone's apex.
        GermApex,
        /// The place of a chord's site on its component is the component's
        /// seat, or the end of the row of a screw's wall.
        CarriedAtSeat,
        /// A carried branch leaves along its germ.
        CarriedLeave,
        /// Which side of the run a ring that it does not cross lies on, asked
        /// of the ring's vertices together.
        RingSide,
        /// A carried branch runs forward.
        CarriedForward,
        /// An edge between two sites is the section.
        ConicInPlaneMid,
    }
}

/// Why a curved face's crossings could not be paired along the face's
/// section (`splitting::join`'s conic and ruling pairings): the
/// section's heading at a crossing — which way along it runs into the
/// face — is what pairs them, and here it did not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConicCrossingsCase {
    /// At a crossing the plane runs within the band of tangent to the
    /// face's wall (**`SplitJoinRead::ConicHeading`** Zero), so the
    /// crossing neither enters nor leaves the face definitely. No
    /// shipped fixture reaches it; the same sine read Zero at a chord's
    /// start is [`JoinError::SectionDepartureGrazes`].
    Grazing,
    /// Taken along the conic, the crossings do not alternate between
    /// entering the face and leaving it. Crossings closer along the
    /// conic than the band read as one point and keep their insertion
    /// order (`SplitJoinRead::LineGap` Zero), so two crossings of the face
    /// at one point — the plane through a vertex of it — can land
    /// here, as can every crossing of the face at one point, or up/down
    /// senses that disagree with the geometry. On a section of two
    /// rulings, a ruling whose crossings do not pair off along it lands
    /// here too. No shipped fixture reaches it.
    NotAlternating,
}

impl core::fmt::Display for ConicCrossingsCase {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Grazing => write!(
                f,
                "the plane grazes the face at one of its crossings, so the crossing neither \
                 enters nor leaves it definitely"
            ),
            Self::NotAlternating => write!(
                f,
                "along the section the face's crossings do not alternate between entering \
                 and leaving it"
            ),
        }
    }
}

/// Which reading of the input puts a section chord in band of what it is
/// pinned to ([`JoinError::SectionEndEscalated`]), by how the
/// section table read the plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionEndReading {
    /// The table cut the plane's own section: the miss is the offsets of
    /// the vertices the input put on the plane, each read in its zero
    /// band, at the end they meet. An edge on its faces: the Boolean
    /// refuses it as its own `EdgeOnFaces` decision, so this arm's words
    /// are the split's.
    OnPlane,
    /// The table read the plane square to a curved face's axis and stood
    /// the axis-normal circle in for its section, so the plane's tilt off
    /// square, read in its zero band, adds to the vertex's offset at an
    /// end, and is the circle's whole miss off the plane.
    SquareToAxis,
}

/// The lever of a piece of a section along which its two faces are not
/// shown to cross, at Zero and in band alike.
const STEEPER_CROSSING_LEVER: &str =
    geom_core::move_lever!("so the two faces cross more steeply along that curve");

/// The lever of a section read square to a curved face's axis that
/// misses its vertex in band, at both doors that join sections: either
/// reading of the input it adds clears it.
const SQUARE_TO_AXIS_LEVER: &str = concat!(
    geom_core::coincidence_move_arm!(),
    " so each plane that cuts a curved face runs clearly square to its axis or clearly off \
     square, and each vertex that meets it lies clearly on it or clearly off it"
);

/// What a section chord's pin read where its carrier's own rounding
/// leaves it no reading of the input ([`JoinError::SectionUnresolved`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SectionPinMiss {
    /// The pin read in band, on a carrier whose resolution is past the
    /// `ε/K` share of the band that rounding may take.
    Undecided {
        /// The pin.
        check: geom_brep::CertCheck,
        /// The pin's diagnostics.
        diag: Indeterminate,
        /// The carrier's resolution, as the band one K-step finer read it.
        resolution: geom_core::MarginDiag,
    },
    /// An end pin read past the band, by a miss the carrier's
    /// resolution covers to within the zero band.
    Past {
        /// The end.
        check: geom_brep::CertCheck,
        /// The sample the gate read.
        sample: u32,
        /// The miss, as the gate read it.
        margin: geom_core::MarginDiag,
    },
}

/// The cause an in-band [`SectionPinMiss::Undecided`] states before its
/// last resort.
const SECTION_UNRESOLVED_CAUSE: &str = "The section curve's own rounding over this edge is too coarse to read this miss as the model's.";

/// The cause a [`SectionPinMiss::Past`] states before its last resort.
const SECTION_WITHIN_CAUSE: &str =
    "The section curve's own rounding over this edge can account for this miss.";

/// Typed failure of the joining step.
#[derive(Debug, Clone)]
pub enum JoinError {
    /// The machinery that pairs a section's ends, or places a ring by
    /// containment, escalated.
    Escalated {
        /// The site face (the null face or the ring's face).
        face: FaceKey,
        /// Diagnostics.
        diag: Indeterminate,
    },
    /// A completed section polygon bounds nothing, read from its topology
    /// (`splitting::join`'s `section_kind` and `loops_have_extent`): no
    /// degenerate body is ever emitted.
    ///
    /// A section loop that closes on one vertex bounds nothing however
    /// large the section it should be
    /// (`a-revolved-tube-split-across-its-axis-refuses-a-degenerate-section` (closed with CLEAVE: `docs/doc-ledger/cleave-leaves-the-tracker.md`)).
    /// A pinch at a vertex does not reach it: the split's reduction keeps
    /// one vertex per piece round a vertex on each side, so pieces
    /// meeting there do not share one. A pinch along an edge in the
    /// plane, wrapped round at both ends by the other side's material,
    /// would: its trace is a polygon of its own, which the split reads as
    /// a slit trace from its topology first, and builds. A
    /// plane tangent to a curved wall does not reach it either: rule (b)
    /// classifies a convex graze with its material, and rule (a) refuses
    /// a concave one ([`crate::SplitReduceError::KnifeEdge`]).
    DegenerateSection {
        /// The completed null face.
        face: FaceKey,
    },
    /// Ring re-homing could not decide: the walk escalated, exhausted
    /// its schedule, or met an edge of the divided face's outline it
    /// cannot cross ([`PointInLoopError::Uncrossable`]).
    RingHoming(PointInLoopError),
    /// Nothing says which side of the run dividing its face a ring is on.
    /// Every point of it that is read, its vertices and then the middles of
    /// its edges, is on the run, or on a curved face no path from one says
    /// anything. The segments still to be joined connect it to no ring that is
    /// placed and to neither piece's outline, and on a plane their middles are
    /// on the run too, or they have none ([`ChordJoiner`]'s `rehome_rings`). A
    /// point left in band is an escalation and not this. A ring between two
    /// pieces that nothing tells apart waits, and refuses this way where no later
    /// division places it before the sweep is done.
    RingHomingAmbiguous {
        /// The undecidable ring.
        ring: LoopKey,
    },
    /// Loose ends survived the boolean's sweep — the null-edge set does
    /// not close into section polygons. A line edge's side is read at its
    /// far vertex, so a vertex's germs agree with the sections that reach
    /// it; what can still disagree is an edge leaving a vertex tangent to
    /// the surface it is read against (read to first order), a
    /// coincidence of the two solids the join has no rule for, a corrupt
    /// reduction, or a kernel defect.
    UnpairedLooseEnds {
        /// How many halves remained.
        count: usize,
    },
    /// A split's plane crosses a face's boundary where the section has no
    /// other end in the face: a crossing no other pairs with. The sides
    /// read at the face's vertices do not agree with one section through
    /// it: an edge leaving a vertex tangent to the plane, whose side is
    /// read to second order; a face within the band of the plane crossed
    /// more than twice, which has no section line to pair along; a
    /// corrupt reduction, or a kernel defect.
    UnpairedCrossings {
        /// The face, as the reduction left it.
        face: FaceKey,
        /// How many times the plane crosses its boundary.
        crossings: usize,
        /// How many of those have no partner.
        unpaired: usize,
    },
    /// An earlier chord of a split divided a face between two crossings
    /// that are the ends of one run of the section through it: the face's
    /// chords cross, which chords along one section do only where its
    /// crossings cluster within the band and are ordered apart from their
    /// places.
    PartedCrossings {
        /// The two crossings' faces now.
        faces: [FaceKey; 2],
    },
    /// A closed section loop has ONE site that the join does not close
    /// a loop at: the one vertex on the loop holds both its ends, and
    /// the site is none of the shapes `boolean::join::closes_at_its_site`
    /// states. Refused typed, before the loose ends are counted.
    SingleSiteSectionLoop {
        /// How many such loops.
        count: usize,
    },
    /// A section loop mixed above ends with below ends —
    /// the joining invariant (heads join heads, tails join tails)
    /// failed, loudly.
    ///
    /// The join's role probe reads each copy's side through
    /// `point_in_solid`, so a misread there arrives here too: a planar
    /// arm that took an arc-bounded cap for the polygon through its
    /// vertices would see the cap as transparent and return a mixed
    /// loop. A box driven through a cylinder cap and a pocket engraved
    /// in one (`editor-core/tests/pierce_ring_engraving.rs`) are the
    /// poses that pin that arm's arc crossing.
    SectionLoopMixed {
        /// The offending null face.
        face: FaceKey,
    },
    /// Neither section loop of a null face reads which side of the other
    /// solid it lies on: every witness the role probe holds for either
    /// loop's regions lies on the other solid's boundary or within its
    /// band of it, or is not read. A crossing's two flanks can both read the boundary only
    /// where no face of either offers a point of its interior, none of its
    /// candidates certifying (`crate::stands`, rungs 3 and 4), or where the
    /// one it offers lies on the other solid too — or where the two solids' faces lie
    /// within the band of each other (a settled in-band coincidence). A
    /// point inside a spline face is not read where a section loop may cross
    /// that face uncut: it may lie past it, and both loops' points on one side
    /// (`boolean::join`, `resolve_roles_geometric`). No kernel defect.
    SectionLoopUndecided {
        /// The null face whose loops' roles went unread.
        face: FaceKey,
    },
    /// `cut` found neither side of an interior null edge to be a
    /// join-minted sliver face (kernel bug, loudly).
    CutInvariant {
        /// The null edge being retired.
        edge: EdgeKey,
    },
    /// A traversal failed mid-join: the arena did not resolve a key the
    /// join was handed, or a cycle did not close on the half-edge it
    /// was walking to. `entity` is what the join was reading — the
    /// TOPOLOGICAL entity even when the lookup that failed was the
    /// geometry hanging off it (a vertex's point, a face's surface, an
    /// edge's curve), because that is the entity a caller can find in
    /// the body it holds.
    ///
    /// This arm is corruption ONLY. A state the join's own construction
    /// rules out is [`Self::SectionInvariant`], which says which.
    Corrupt(Unresolved),
    /// The join's face division list refused a row where a chord added
    /// it ([`crate::lineage::FaceDivisions::push`]): a kernel defect.
    LineageRow(crate::lineage::RowRefusal),
    /// An underlying Euler operation refused.
    Euler(EulerOpError),
    /// A section chord's end reads within the band of the vertex it
    /// meets, or a site the Boolean reads on a stood-in circle within the
    /// band of it (`boolean::join::carried_site_refusal`), and the miss
    /// is a reading of the input's ([`SectionEndReading`]): its carrier
    /// resolves the pin to within the share of the band rounding may
    /// take, so the miss is the input's.
    SectionEndEscalated {
        /// The face the chord divides; for a site on a stood-in circle,
        /// the plane's face.
        face: FaceKey,
        /// The reading that puts the pin in band.
        reading: SectionEndReading,
        /// The pin's diagnostics.
        diag: Indeterminate,
    },
    /// **A piece of a section curve along which its two faces read
    /// tangent**, which is not built. The case that reaches it: where two
    /// faces touch at a point of the curve they meet in (two equal
    /// cylinders' walls at a node of their section), the angle they cross
    /// at falls to zero with the distance from it, and a piece of the
    /// curve ending beside that point, where an edge of one part crosses
    /// the other's face just off it, does not certify
    /// (`work/sectarms/an-edge-within-root-band-of-a-tangency-node-has-its-transversality-escalate.md`).
    /// A limit, raised by the Boolean at a carried chord's mint. The split
    /// verb's chords keep the certification's own refusal.
    SectionArcTangent {
        /// The face the chord divides.
        face: FaceKey,
        /// The chord's two ends.
        ends: (VertexKey, VertexKey),
    },
    /// **[`Self::SectionArcTangent`]'s question, read in band**: the angle
    /// the two faces cross at along a piece of their section
    /// (`geom_brep::CertCheck::Transversality`). One decision, so one
    /// lever: a steeper crossing. No tolerance is offered, since the angle
    /// is metered at a width that moves with the band.
    SectionArcEscalated {
        /// The face the chord divides.
        face: FaceKey,
        /// The chord's two ends.
        ends: (VertexKey, VertexKey),
        /// Diagnostics.
        diag: Indeterminate,
    },
    /// **A piece of a section curve too short, in band, for the angle its
    /// faces cross at to be measured there**
    /// (`geom_brep::CertCheck::TransversalityArm`, ending as
    /// [`geom_brep::DIHEDRAL_ARM`] ends it at every door). It says nothing
    /// of the angle: the faces may cross squarely. Raised where
    /// [`Self::SectionArcTangent`] is.
    SectionArcWidthEscalated {
        /// The face the chord divides.
        face: FaceKey,
        /// The chord's two ends.
        ends: (VertexKey, VertexKey),
        /// Diagnostics.
        diag: Indeterminate,
    },
    /// A section chord's attachment pin misses where its carrier's own
    /// resolution over the edge
    /// ([`geom_brep::carrier_resolution::resolution`]) leaves no reading
    /// of the input ([`SectionPinMiss`]): a kernel limitation (D4 ¶1
    /// (i)'s last resort), with no lever.
    SectionUnresolved {
        /// The face the chord divides.
        face: FaceKey,
        /// What the pin read.
        miss: SectionPinMiss,
    },
    /// The C5 section classification refused while minting a curved
    /// face's section chord (M5 PR 5) — the typed table verdict nested
    /// whole (escalations carry the shared recourse through it).
    Section {
        /// The face being divided.
        face: FaceKey,
        /// The table's refusal.
        source: geom_brep::SectionError,
    },
    /// The plane cuts a cone face in a parabola or a hyperbola, and the
    /// chord's arc of it did not mint ([`geom_brep::ConicBranch::arc`]).
    /// A mint undecided at the band is [`Self::Escalated`].
    OpenConicChord {
        /// The face being divided.
        face: FaceKey,
        /// The conic.
        conic: geom_brep::OpenConic,
        /// The mint's refusal.
        source: geom_brep::ConicArcError,
    },
    /// A curved-section invariant failed. Two DISTINCT populations
    /// share this arm (M5 PR 9 fix pass — read `what` to tell them
    /// apart, it says which):
    ///
    /// - **kernel bugs, loudly**: states the lane's own construction
    ///   makes unreachable (an empty classification under a minted
    ///   chord, a section frame with no chart orientation, a run
    ///   edge with no chart image on the shipped carriers) — reaching
    ///   one means a lane invariant is broken, never user geometry;
    /// - **deliberate typed frontiers**: configurations the M5 lane
    ///   refuses BY DESIGN with the front door named in `what` (a
    ///   tangent germ pair inside the boolean join — a touching
    ///   configuration, the M5 envelope's frontier).
    SectionInvariant {
        /// The face being divided.
        face: FaceKey,
        /// What failed.
        what: &'static str,
    },
    /// A site's place on its section's spline component could not be
    /// read: the component's piece walk could not run
    /// ([`geom_brep::SiteRefusal::Unwalked`]), not a fault, and standing
    /// as the walk's refusal does ([`geom::PieceWalkRefusal::refusal`]).
    SectionUnwalked(geom::PieceWalkRefusal),
    /// A plane's section of a curved face the chord layer has no arm
    /// for: valid input whose lane is not yet built (D2 addendum row 2),
    /// refused typed. The chord is minted in the curved face itself
    /// (`divided` is `wall`), or in a plane face against it (`divided`
    /// is [`geom::SurfaceKind::Plane`]). The chord layer serves a plane
    /// against a cylinder, a sphere, a spheroid, a cone or a torus; every
    /// other curved kind is unarmed.
    SectionUnarmed {
        /// The face being divided.
        face: FaceKey,
        /// Its surface kind.
        divided: geom::SurfaceKind,
        /// The curved kind whose section has no arm.
        wall: geom::SurfaceKind,
    },
    /// A run edge of a curved face whose image on the face's chart is
    /// none of the chart's own curves: its class reading took the
    /// general lane, read in band or definite, or found none written
    /// for the pair ([`geom_brep::PcurveCertifyError::NoGeneralLane`]).
    /// The window walk reads a closed-form azimuth, so a general image
    /// is a lane it does not read yet: a lane choice (D3), refused
    /// lever-only "not yet", never an invariant break or a tolerance.
    RunImageNotYet {
        /// The face being divided.
        face: FaceKey,
        /// Its surface kind.
        kind: geom::SurfaceKind,
    },
    /// A run of a divided face turns on a singular point of its chart
    /// (a sphere's pole, a cone's apex), and nothing decides the turn
    /// there ([`crate::pcurves::SingularMiss`]): a limit of the face as
    /// it stands, with the miss's own recourse.
    SingularTurn {
        /// The face being divided.
        face: FaceKey,
        /// Why the turn is not decided.
        miss: crate::pcurves::SingularMiss,
    },
    /// A run edge's image refused on its incidence on the divided face's
    /// chart (`geom_brep::IncidenceRead::of`): decided off it, read at a
    /// pose, or undecided. It ends by the one map
    /// (`geom_brep::IncidenceRead::ending`): a definite miss is the
    /// kernel's defect (the join reads a body the kernel built), a read in
    /// band the geometry's lever.
    RunImageIncidence {
        /// The face being divided.
        face: FaceKey,
        /// Its surface kind.
        kind: geom::SurfaceKind,
        /// The image's refusal, verbatim (`Debug`), read for its ending.
        refusal: geom_brep::PcurveCertifyError,
    },
    /// A ring whose island the ring lane does not read: on a curved face
    /// it winds an island, and re-homes a ring, on a cylinder wall's
    /// chart and on a sphere, a spheroid, a cone, a torus or a spline wall by a
    /// path's parity (a spline wall's island where its chord's midpoint
    /// and an outer-loop point have feet on the wall and its edges are
    /// the wall's certified sections, and a ring re-homed on one where
    /// the new face's every edge is, on a net whose weights are constant
    /// along one parameter); on a
    /// plane, a run with an edge read by its enclosure alone (a spiric,
    /// a rational spline, a non-rational one past the exact rule's
    /// degrees) at a scalar that does not certify
    /// (`crate::loop_winding::Unwound::Uncertified`); and a ring's
    /// vertex the point-in-face door reads as a limit
    /// (`ring_in_run`). Valid input whose lane is not yet built (D2
    /// addendum row 2), refused typed.
    RingIslandUnread {
        /// The face carrying the ring.
        face: FaceKey,
        /// Its surface kind.
        kind: geom::SurfaceKind,
    },
    /// Which way a loop turns is not read
    /// ([`crate::LoopTurnUnread`]).
    LoopTurn {
        /// The face carrying the loop.
        face: FaceKey,
        /// Why, and how near.
        unread: crate::LoopTurnUnread,
    },
    /// **Every path a ring's side was asked of on a curved face is
    /// degenerate**: a piece of each names no frame (a parallel through a
    /// point on its axis, a meridian centred on the torus's axis), or one
    /// whose direction's length is out of the number format, and no path
    /// was in band or passed ([`crate::ring_path::PathRefusal`]). A path
    /// with a reading in band is the refusal where there is one
    /// ([`Self::Escalated`]): a finer tolerance may decide it, and no
    /// tolerance makes a degenerate piece a path. A path read in the zero
    /// band leaves the ring undecided rather than this. A limit: no
    /// tolerance moves it.
    DegeneratePath {
        /// The face carrying the ring.
        face: FaceKey,
        /// The decision that read the piece's direction.
        site: geom_core::Predicate,
        /// Why it names none.
        cause: geom_core::UnitVec3Error,
    },
    /// A run edge between two chords on a plane face is a spiric or a
    /// spline that meets the cut's plane at its middle and is not shown to
    /// ride it: whether it lies in the plane, which its midpoint's side
    /// does not say, has no reading.
    RunEdgeCarrierUnsupported {
        /// The plane face the run is on.
        face: FaceKey,
        /// The edge: its split pieces' root.
        edge: EdgeKey,
    },
    /// Whether a split plane is tangent to a curved face along the
    /// ruling it cuts the face on is in band, at a station of the
    /// must-carry rule over the ruling
    /// (a first-order [`geom_brep::WedgeRung`]).
    ///
    /// No shipped pose reaches it: a cut turned off tangent by an
    /// angle the rule's first order would leave in band refuses at the
    /// reduction first (`wedge_end_doors.rs`,
    /// `a_cut_turned_about_the_ruling_refuses_before_the_chord`).
    TangentChordEscalated {
        /// The curved face the ruling divides.
        face: FaceKey,
        /// The deciding station's diagnostic.
        diag: Indeterminate,
    },
    /// Whether a curved face curves away from a split plane tangent to
    /// it along a ruling, or shares its curvature there, is in band
    /// (`geom_brep::WedgeRead::SecondOrder`,
    /// [`geom_brep::WedgeRung::Bend`]): the ruling is
    /// certifiable as neither the intrinsic tangency nor a conventional
    /// image (D4 ¶3).
    TangentChordBendEscalated {
        /// The curved face the ruling divides.
        face: FaceKey,
        /// The sagitta's diagnostic.
        diag: Indeterminate,
    },
    /// Every station of the must-carry rule over the ruling reads the
    /// split plane tangent to the face, and the kernel holds no bound that
    /// carries that class across the ruling between them
    /// ([`geom_brep::MustCarryRung::Span`]): a limit of the kernel, which
    /// no move of the cut reaches.
    TangentChordUnspanned {
        /// The curved face the ruling divides.
        face: FaceKey,
        /// The reading's diagnostic.
        diag: Indeterminate,
        /// The cap of the kernel's that ran out, where one did.
        spent: Option<geom_core::work::RanOut>,
    },
    /// A station of the must-carry rule read the tangent ruling a
    /// corner ([`geom_brep::MustCarryRefusal::Refuted`]), against the
    /// section table's tangent verdict: the two readings disagree, so
    /// the split refuses rather than choose a description.
    ///
    /// Unreached like [`Self::TangentChordEscalated`], for the same
    /// reason.
    TangentChordRefuted {
        /// The curved face the ruling divides.
        face: FaceKey,
        /// The readings that disagree, where the ruling reads smooth at
        /// one station or the contact reader disagrees with them ([`geom_brep::MustCarryRefusal::Mixed`]);
        /// `None` where every station reads a corner.
        mixed: Option<geom_brep::MixedStations>,
    },
    /// A curved face crossed more than twice could not have its
    /// crossings paired along its section conic, or along each ruling
    /// of a two-ruling section, which is the only pairing that keeps
    /// each chord on an arc inside the face. The case says which way
    /// the pairing failed.
    SectionCrossings {
        /// The curved face whose crossings were being paired.
        face: FaceKey,
        /// Why they could not be.
        case: ConicCrossingsCase,
        /// The band the headings were decided against.
        band: Band,
    },
    /// A section chord's start could not say which way the section runs
    /// into the face: the plane lies within the band of tangent to the
    /// wall there, read as the sine between them times the wall's
    /// [`geom_brep::curvature_lever_arm`] (`ChordJoinRead::ArcLeaveSection`
    /// Zero, its datum along the section). On a cone that lever is the
    /// distance from the axis, so a cut a few band widths of radius from
    /// the apex reaches it at any angle the band cannot resolve there.
    SectionDepartureGrazes {
        /// The curved face the chord divides.
        face: FaceKey,
        /// The band the departure was decided against.
        band: Band,
    },
}

impl JoinError {
    /// **What this refusal is to a ladder** ([`Refusal`]), per cause and
    /// exhaustive, so a cause added here states its standing before it
    /// compiles. Each is its doc's class: an escalation by its margin, a
    /// cause the band may part in band, a lane or row not built a limit,
    /// and a kernel fault or corruption an abort.
    ///
    /// **A cause that mixes classes stands as an abort**, since a ladder
    /// must never read past what may be a fault or an in-band coincidence:
    /// [`Self::UnpairedLooseEnds`], [`Self::UnpairedCrossings`],
    /// [`Self::PartedCrossings`], [`Self::RingHomingAmbiguous`],
    /// [`Self::SectionLoopUndecided`],
    /// [`Self::SectionInvariant`] and [`Self::RunImageIncidence`] (its ending
    /// is rendered, not typed). [`Self::Section`] stands as the table's
    /// refusal does ([`geom_brep::SectionError::refusal`]).
    ///
    /// A ladder reads a join refusal in two places, both over the
    /// Boolean's pierce germs ([`crate::BooleanError::refusal`]'s readers):
    /// through a pierce germ's branch (`boolean::join::germ_branch`, whose
    /// join refusals are [`Self::SectionUnwalked`] and, for a site read in
    /// band of a stood-in circle, [`Self::SectionEndEscalated`]), and
    /// through the apex section's table refusal
    /// ([`ApexSectionReading::Refused`]).
    ///
    /// # Errors
    ///
    /// [`Aborts`] for a kernel fault, corruption or a mixed cause, and each
    /// payload's own aborts.
    pub(crate) fn refusal(&self) -> Result<Refusal, Aborts> {
        match self {
            Self::Escalated { diag, .. }
            | Self::SectionEndEscalated { diag, .. }
            | Self::SectionArcEscalated { diag, .. }
            | Self::SectionArcWidthEscalated { diag, .. }
            | Self::TangentChordEscalated { diag, .. }
            | Self::TangentChordBendEscalated { diag, .. } => Ok(Refusal::Margin(*diag)),
            Self::LoopTurn { unread, .. } if unread.why == crate::LoopTurnWhy::Crosses => {
                Err(Aborts)
            }
            Self::LoopTurn { unread, .. } => Ok(Refusal::Margin(unread.gap)),
            Self::SectionUnwalked(why) => Ok(why.refusal()),
            Self::RingHoming(why) => why.refusal(),
            // A tighter band may part each.
            Self::SectionDepartureGrazes { .. }
            | Self::SectionCrossings {
                case: ConicCrossingsCase::Grazing,
                ..
            } => Ok(Refusal::InBand),
            // No tolerance moves it: every path the ring was read along has
            // a piece with no frame.
            Self::DegeneratePath { .. } => Ok(Refusal::Limit),
            // A lane or row not built (row 2).
            Self::SectionUnarmed { .. }
            | Self::RingIslandUnread { .. }
            | Self::RunImageNotYet { .. }
            | Self::SingularTurn { .. }
            | Self::SectionUnresolved { .. }
            | Self::RunEdgeCarrierUnsupported { .. }
            | Self::SectionArcTangent { .. }
            | Self::SingleSiteSectionLoop { .. } => Ok(Refusal::Limit),
            Self::TangentChordUnspanned { spent, .. } => {
                Ok(geom_brep::recourse::span_standing(*spent))
            }
            // A kernel fault, a corruption, two readings that disagree.
            Self::SectionLoopMixed { .. }
            | Self::CutInvariant { .. }
            | Self::Corrupt(_)
            | Self::LineageRow(_)
            | Self::Euler(_)
            | Self::TangentChordRefuted { .. }
            // Its doc argues every pose the reduction admits reaches a
            // slit trace or a refusal first, so reaching it is the
            // reduction's fault.
            | Self::DegenerateSection { .. } => Err(Aborts),
            // Mixed: a zero gap the band may part beside senses that
            // disagree with the geometry.
            Self::SectionCrossings {
                case: ConicCrossingsCase::NotAlternating,
                ..
            }
            | Self::UnpairedLooseEnds { .. }
            | Self::UnpairedCrossings { .. }
            | Self::PartedCrossings { .. }
            // An ill-conditioned operand's ring, or a ray no band decides,
            // beside the structural causes its doc lists.
            | Self::RingHomingAmbiguous { .. }
            | Self::SectionLoopUndecided { .. }
            | Self::SectionInvariant { .. }
            | Self::RunImageIncidence { .. } => Err(Aborts),
            // The mint's own standing, per its cause.
            Self::OpenConicChord { source, .. } => source.refusal(),
            // The table's own standing, per its cause.
            Self::Section { source, .. } => source.refusal(),
        }
    }
}

impl From<EulerOpError> for JoinError {
    fn from(e: EulerOpError) -> Self {
        Self::Euler(e.from_driver())
    }
}

/// **The join's reading of the gate's refusal to mint a carried chord**
/// between the vertices `ends`, dividing `face`, where what refused is how
/// its two faces cross along it: at no angle
/// ([`JoinError::SectionArcTangent`]), at one read in band
/// ([`JoinError::SectionArcEscalated`]), or across a width read in band
/// ([`JoinError::SectionArcWidthEscalated`]). `None` for every other
/// refusal, a pin's among them ([`section_pin_refusal`]).
fn section_arc_refusal(
    face: FaceKey,
    ends: (VertexKey, VertexKey),
    refusal: &EulerOpError,
) -> Option<JoinError> {
    use geom_brep::{CertCheck as C, CertifyError};
    let EulerOpError::DescriptionUncertified { error, .. } = refusal else {
        return None;
    };
    match *error {
        CertifyError::NotTransverse { .. } => Some(JoinError::SectionArcTangent { face, ends }),
        CertifyError::Escalated {
            check: C::Transversality,
            cause: diag,
            ..
        } => Some(JoinError::SectionArcEscalated { face, ends, diag }),
        CertifyError::Escalated {
            check: C::TransversalityArm,
            cause: diag,
            ..
        } => Some(JoinError::SectionArcWidthEscalated { face, ends, diag }),
        _ => None,
    }
}

impl From<PointInLoopError> for JoinError {
    fn from(e: PointInLoopError) -> Self {
        Self::RingHoming(e)
    }
}

/// The lever the section join's refusals carry, under a split and a
/// Boolean alike: the geometry.
use geom_core::COINCIDENCE_RECOURSE as JOIN_RECOURSE;

/// **The join's refusal for a site its section could not place** on the
/// face the division divides: the one sort of a [`geom_brep::SiteRefusal`]
/// into the join's vocabulary. An escalation is the division's, a site off
/// its component a section invariant, a spline walk that could not run its
/// limit.
impl From<(FaceKey, geom_brep::SiteRefusal)> for JoinError {
    fn from((face, refused): (FaceKey, geom_brep::SiteRefusal)) -> Self {
        match refused {
            geom_brep::SiteRefusal::Escalated(margin) => Self::Escalated {
                face,
                diag: margin.reading(),
            },
            geom_brep::SiteRefusal::Desync(what) => Self::SectionInvariant { face, what },
            geom_brep::SiteRefusal::Unwalked(why) => Self::SectionUnwalked(why),
        }
    }
}

impl JoinError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use core::fmt::Display as _;
        use geom_brep::recourse::read_at;
        // The join keeps the carrier constructor's subject and offers its
        // own door's levers, for every escalation the carrier carries, a
        // frame's undecided length among them
        // ([`geom::EllipseInvalid::escalation`]).
        if let Self::Section {
            source: geom_brep::SectionError::Carrier(e),
            ..
        } = self
            && let Some(diag) = e.escalation()
        {
            return write!(
                f,
                "{} is undecided for the section through a curved face: {}. Recourse: \
                 {JOIN_RECOURSE}",
                geom::EllipseInvalid::escalated_subject(&diag),
                diag.payload()
            );
        }
        match self {
            // The section's sized decisions (a pose's gap, an apex's
            // offset, a tangent chord's advance) end as geom-brep ends
            // them: the escalation's whole ending.
            Self::Escalated { diag, .. } => write!(
                f,
                "{}",
                diag.undecided(
                    "where a section runs across a face",
                    diag.ending(JOIN_RECOURSE)
                )
            ),
            Self::LoopTurn { unread, .. } => unread.written(None, at).fmt(f),
            // A fault ([`Self::refusal`]): the reduction admits no pose that
            // reaches it, so its ending is the kernel's, not a lever.
            Self::DegenerateSection { .. } => write!(
                f,
                "a section is degenerate: its loops bound nothing, which no section the \
                 reduction admits does. {}",
                geom_core::KERNEL_DEFECT_ENDING
            ),
            Self::RingHoming(e) => e.render_as(
                f,
                "re-homing a hole loop",
                "which piece holds a hole loop",
                JOIN_RECOURSE,
            ),
            Self::RingHomingAmbiguous { .. } => write!(
                f,
                "which piece of a face being divided holds one of its hole loops cannot be \
                 decided: every vertex of the loop lies on the piece's boundary, or no reading \
                 of it settles. Recourse: {JOIN_RECOURSE}"
            ),
            Self::UnpairedLooseEnds { count } => write!(
                f,
                "{count} section ends found no partner: the sides read at the vertices do \
                 not close into section polygons. An edge leaving a vertex tangent to the \
                 surface it is read against, whose side is then read to finite order, can \
                 cause this, as can a coincidence of the two solids the join has no rule \
                 for yet"
            ),
            Self::UnpairedCrossings {
                crossings,
                unpaired,
                ..
            } => write!(
                f,
                "the plane crosses one face's boundary at {crossings} point(s), {unpaired} of \
                 them with no other to run to across the face. An edge that leaves a \
                 vertex tangent to the plane, or a face that lies nearly in the plane, can cause \
                 this. Recourse: {JOIN_RECOURSE}"
            ),
            Self::PartedCrossings { .. } => write!(
                f,
                "two points where the plane crosses one face's boundary, the ends of one piece of \
                 its section, lie on two pieces of the face: it is crossed at several points too \
                 close together to order. Recourse: {JOIN_RECOURSE}"
            ),
            Self::SectionArcTangent { .. } => write!(
                f,
                "two faces do not cross along a piece of the curve they meet in: they are so \
                 nearly tangent there that it cannot be certified, for example where an edge of \
                 one part crosses the other's face close to a point the faces touch at. \
                 Recourse: {STEEPER_CROSSING_LEVER}"
            ),
            Self::SectionArcEscalated { diag, .. } => diag
                .undecided(
                    "whether two faces cross along a piece of the curve they meet in",
                    diag.lever_ending(STEEPER_CROSSING_LEVER),
                )
                .fmt(f),
            Self::SectionArcWidthEscalated { diag, .. } => {
                let ending = at.map(|at| {
                    geom_brep::DIHEDRAL_ARM
                        .recourse(geom_brep::recourse::RefusedArm::Undecided(diag), at)
                });
                write!(
                    f,
                    "{}",
                    geom_brep::recourse::undecided_at(
                        diag,
                        concat!(
                            "whether a short edge is ",
                            geom_brep::dihedral_arm_clause!()
                        ),
                        ending
                    )
                )
            }
            Self::SingleSiteSectionLoop { count } => write!(
                f,
                "{count} section loop(s) close through a single vertex at a site the join \
                 does not close a loop at; this one is not built. {}",
                geom_core::NOT_YET_ENDING
            ),
            Self::SectionLoopUndecided { .. } => write!(
                f,
                "which of a section's two loops bounds the result cannot be read: every \
                 point it could be read at lies on a face's boundary or too near the other \
                 part, or may lie past another loop of the section. {}",
                geom_core::NOT_YET_ENDING
            ),
            Self::SectionLoopMixed { face } => write!(
                f,
                "null face {face} has a side-mixed section loop: its two copies do not \
                 read as one above and one below, so which one bounds the result is \
                 undecided"
            ),
            Self::CutInvariant { edge } => write!(
                f,
                "neither face flanking null edge {edge} is a sliver (kernel bug)"
            ),
            Self::Corrupt(unresolved) => write!(f, "{unresolved} (corrupt body)"),
            Self::LineageRow(refusal) => write!(
                f,
                "{}. {}",
                refusal.refused_by("join"),
                geom_core::KERNEL_DEFECT_ENDING
            ),
            Self::Euler(e) => write!(f, "an Euler operation refused: {}", read_at(e, at)),
            Self::SectionEndEscalated {
                reading: SectionEndReading::OnPlane,
                diag,
                ..
            } => crate::merge_faces::edge_on_plane_refusal(diag).fmt(f),
            Self::SectionEndEscalated {
                reading: SectionEndReading::SquareToAxis,
                diag,
                ..
            } => diag
                .undecided(
                    "whether a section read square to a curved face's axis ends at its vertex",
                    diag.lever_ending(SQUARE_TO_AXIS_LEVER),
                )
                .fmt(f),
            Self::SectionUnresolved {
                miss: SectionPinMiss::Undecided { check, diag, .. },
                ..
            } => {
                let subject = match check {
                    geom_brep::CertCheck::EndpointStart | geom_brep::CertCheck::EndpointEnd => {
                        "whether a section curve's end meets its vertex"
                    }
                    geom_brep::CertCheck::WitnessMidpoint => {
                        "whether a section curve passes the witness it was minted through"
                    }
                    _ => "whether a section curve lies on the surfaces it is cut from",
                };
                let ending = at.map(|at| {
                    let ending = geom_brep::recourse::Unsized::Fit
                        .recourse(geom_brep::recourse::RefusedArm::Undecided(diag), at);
                    format!("{SECTION_UNRESOLVED_CAUSE} {ending}")
                });
                write!(
                    f,
                    "{}",
                    geom_brep::recourse::undecided_at(diag, subject, ending)
                )
            }
            Self::SectionUnresolved {
                miss:
                    SectionPinMiss::Past {
                        check,
                        sample,
                        margin,
                    },
                ..
            } => {
                write!(
                    f,
                    "a section curve's end misses its vertex: {check} at sample {sample} is \
                     {margin:e}, definitely past the tolerance"
                )?;
                match at {
                    Some(at) => write!(
                        f,
                        ". {SECTION_WITHIN_CAUSE} {}",
                        geom_brep::recourse::Unsized::Fit.recourse(
                            geom_brep::recourse::RefusedArm::SignCertain(Some(*margin)),
                            at,
                        )
                    ),
                    None => Ok(()),
                }
            }
            Self::Section { source, .. } => {
                write!(
                    f,
                    "the section through a curved face refused: {}",
                    read_at(source, at)
                )
            }
            // A limit's way round is another plane; what no plane moves ends
            // as the mint ends it.
            Self::OpenConicChord { conic, source, .. } => {
                let ending = match source {
                    geom_brep::ConicArcError::Carrier(_) => source.recourse(),
                    _ => {
                        "Recourse: move the plane, or tilt it so it cuts the cone all the way \
                         round"
                    }
                };
                write!(
                    f,
                    "the plane cuts the cone face along {}, whose arc could not be made: \
                     {source}. {ending}",
                    conic.named()
                )
            }
            Self::SectionInvariant { face, what } => {
                write!(f, "curved-section invariant at face {face}: {what}")
            }
            Self::SectionUnwalked(why) => write!(
                f,
                "where a site lies on its section's fitted component could not be read: {why}. {}",
                why.recourse()
            ),
            Self::SectionUnarmed { divided, wall, .. } => {
                let wall = wall.word();
                write!(
                    f,
                    "the join cannot yet trace where a plane meets a {wall} face, so it cannot \
                     divide the {} face there. {}",
                    divided.word(),
                    crate::meeting::meeting_recourse(wall),
                )
            }
            Self::RunImageIncidence { kind, refusal, .. } => {
                use geom_brep::IncidenceRead as R;
                let kind = kind.word();
                // Worded by what was read and ended by the one map; a
                // refusal that carried no read is no incidence refusal.
                let Some(read) = R::of(refusal) else {
                    return write!(f, "{}", read_at(refusal, at));
                };
                let what = match read {
                    _ if read.is_definite() && !matches!(read, R::Off(_)) => {
                        "could not be read against it"
                    }
                    R::Off(_) => "does not lie on it",
                    R::AtPose(_) => "sits, within the band, where it holds no curve of its kind",
                    R::Undecided(_) => "is not shown on it",
                };
                write!(f, "an edge of a {kind} face the join divides {what}")?;
                match at {
                    Some(at) => write!(f, ". {}", read.ending(at)),
                    None => Ok(()),
                }
            }
            Self::SingularTurn { miss, .. } => write!(
                f,
                "a face's boundary turns on a singular point of its chart, and {miss}. {}",
                miss.recourse()
            ),
            Self::RunImageNotYet { kind, .. } => write!(
                f,
                "an edge of a {} face sits on the face as none of its own curves, and the \
                 join does not yet read such an edge's reach around the face. {}",
                kind.word(),
                geom_core::NOT_YET_ENDING
            ),
            Self::RingIslandUnread { kind, .. } => write!(
                f,
                "a cut passes through a curved face ({}) without reaching its boundary, leaving \
                 a ring whose island the join does not read there. Recourse: move the cut so \
                 it crosses the face's edge, or divide the face there first",
                kind.word()
            ),
            Self::DegeneratePath {
                site,
                cause: geom_core::UnitVec3Error::Degenerate,
                ..
            } => write!(
                f,
                "which side of a cut a loop on a curved face lies on is read along paths \
                 across the face, and every path asked runs a piece through a point on the \
                 surface's axis, where it has no direction ({site}). Recourse: move the loop \
                 or the cut off the axis"
            ),
            // A length that is not finite, or that underflowed: no point of
            // the face is the cause, the geometry's scale is.
            Self::DegeneratePath { site, .. } => write!(
                f,
                "which side of a cut a loop on a curved face lies on is read along paths \
                 across the face, and every path asked has a piece whose direction's length \
                 is out of the number format ({site}). {}",
                geom_core::predicate::RANGE_ENDING
            ),
            Self::RunEdgeCarrierUnsupported { .. } => write!(
                f,
                "a cut meets a spiric or spline (NURBS) edge on a face's boundary, and the \
                 join cannot yet read whether such an edge lies in the cut. Recourse: {}",
                crate::meeting::CONIC_EDGES_RECOURSE
            ),
            Self::TangentChordEscalated { diag, .. } => write!(
                f,
                "{}",
                diag.undecided(
                    "whether a cut is tangent to a curved face along a ruling",
                    diag.ending(JOIN_RECOURSE)
                )
            ),
            Self::TangentChordUnspanned { diag, spent, .. } => write!(
                f,
                "{}",
                geom_brep::recourse::undecided_at(
                    diag,
                    "whether a cut is tangent to a curved face along all of a ruling, between \
                     the points it is read at",
                    at.map(|at| geom_brep::recourse::span_ending(diag, *spent, at))
                )
            ),
            Self::TangentChordBendEscalated { diag, .. } => write!(
                f,
                "{}",
                diag.undecided(
                    "whether a curved face the cut touches along a ruling curves away from the \
                     cut there or shares its curvature",
                    diag.ending(JOIN_RECOURSE)
                )
            ),
            Self::TangentChordRefuted {
                mixed: Some(stations),
                ..
            } => write!(
                f,
                "along a cut's tangent ruling of a curved face, {stations}. {}",
                stations.ending(
                    format_args!("Recourse: {JOIN_RECOURSE}"),
                    geom_core::KERNEL_DEFECT_ENDING,
                )
            ),
            Self::TangentChordRefuted { mixed: None, .. } => write!(
                f,
                "a cut reads tangent to a curved face along a ruling but a corner at every \
                 station along it, so what that ruling is cannot be said. Recourse: \
                 {JOIN_RECOURSE}"
            ),
            Self::SectionCrossings { case, band, .. } => write!(
                f,
                "a curved face's crossings cannot be paired along the section: {case} \
                 ('topo::SplitJoinRead::ConicHeading', band ({:e}, {:e})). Recourse: {JOIN_RECOURSE}",
                band.zero(),
                band.escalate(),
            ),
            Self::SectionDepartureGrazes { band, .. } => write!(
                f,
                "a section chord's start reads the plane within the band of tangent to \
                 the wall: its angle to the wall times the wall's radius of curvature \
                 ('topo::ChordJoinRead::ArcLeaveSection', band ({:e}, {:e})). Recourse: cut where the \
                 wall curves less (on a cone, farther from its apex), or tighten the \
                 tolerance",
                band.zero(),
                band.escalate(),
            ),
        }
    }
}

geom_brep::ended_by_write!(JoinError);

impl std::error::Error for JoinError {}

/// The corruption refusal naming the half-edge the join was reading.
pub(crate) fn corrupt_he(he: HalfEdgeKey) -> JoinError {
    JoinError::Corrupt(Unresolved::Walk(EntityId::HalfEdge(he)))
}

/// The corruption refusal naming the loop the join was reading.
pub(crate) fn corrupt_loop(r#loop: LoopKey) -> JoinError {
    JoinError::Corrupt(Unresolved::Walk(EntityId::Loop(r#loop)))
}

/// The corruption refusal naming the face the join was reading.
pub(crate) fn corrupt_face(face: FaceKey) -> JoinError {
    JoinError::Corrupt(Unresolved::Walk(EntityId::Face(face)))
}

/// Where the section table reads a wall's pose, and how far `face`
/// reaches from there, measured from the base vertex `at`'s point off
/// the face's cover: on a cone the [`geom_brep::Reach::Face`] the cone
/// lane reads ([`crate::cover::cone_region_reach`]), on a cylinder of
/// either section the [`WallReach`] its arm reads, on a torus its farthest
/// distance. A sphere's lane reads none. `within` is a second face's
/// cover the consumed region also lies in: the partner wall face's,
/// where `face` is the plane the boolean cuts it with.
fn section_reach<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    at: VertexKey,
    face: FaceKey,
    (wall, within): (&geom::Surface<T>, Option<&geom::cover::Cover<T>>),
    band: Band,
) -> Result<SectionReach<T>, JoinError> {
    let p = body.resolve_vertex_point(at, Proven);
    // cover-reader: two-sided — the section table's plane-cylinder and plane-cone arms read the face's axial range and reach as the pose's lever, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one reads a decided tilt in band
    let cover = || crate::cover::face_cover(body, face, band).map_err(|_| uncovered(face));
    reach_over(cover, p, (wall, within))
}

/// [`section_reach`] of the region that `cover` holds, read from `p`. The
/// cover comes as a closure, since a sphere's and a torus's arms read none,
/// and a face of theirs with no cover is still cut.
fn reach_over<T: Decide>(
    cover: impl FnOnce() -> Result<geom::cover::Cover<T>, JoinError>,
    p: Point3<T>,
    (wall, within): (&geom::Surface<T>, Option<&geom::cover::Cover<T>>),
) -> Result<SectionReach<T>, JoinError> {
    let read = || {
        let cover = cover()?;
        let ball = geom_brep::ExtentBall::of_cover_from(Some(&cover), p);
        Ok::<_, JoinError>((cover, ball.lever()))
    };
    Ok(match wall {
        geom::Surface::Cylinder { frame, .. } | geom::Surface::EllipticCylinder { frame, .. } => {
            let axis = frame.axis_unit();
            let (cover, across) = read()?;
            // cover-reader: two-sided — the section table's plane-cylinder arm reads the region's axial range as the pose's lever, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one reads a decided tilt in band
            let (below, above) = crate::cover::axial_range(&cover, p, axis.get());
            SectionReach::Cylinder(WallReach {
                at: p,
                axis,
                below,
                above,
                across,
            })
        }
        geom::Surface::Cone(_) => {
            let (cover, across) = read()?;
            // cover-reader: two-sided — the section table's plane-cone arm reads the region's axial range and reach as the pose's lever, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one reads a decided tilt in band
            SectionReach::Cone(crate::cover::cone_region_reach(
                &cover,
                p,
                (wall, within),
                across,
            ))
        }
        _ => SectionReach::Unmeasured,
    })
}

/// A face with no cover as the join's typed frontier: it has no extent
/// to meter a section across.
fn uncovered(face: FaceKey) -> JoinError {
    JoinError::SectionInvariant {
        face,
        what: "the face has no cover, so no extent to meter the section across",
    }
}

/// The loop and face of `he`, a half the join reads out of its
/// working body: a miss of the half or of its loop refuses typed,
/// naming the key that went stale.
pub(crate) fn he_loop<T: Real>(
    body: &Body<T>,
    he: HalfEdgeKey,
) -> Result<(LoopKey, FaceKey), JoinError> {
    let l = body
        .get_half_edge(he)
        .ok_or_else(|| corrupt_he(he))?
        .parent_loop;
    Ok((l, body.get_loop(l).ok_or_else(|| corrupt_loop(l))?.face))
}

/// The face of `he` ([`he_loop`]).
pub(crate) fn he_face<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Result<FaceKey, JoinError> {
    Ok(he_loop(body, he)?.1)
}

/// The corruption refusal naming the edge the join was reading.
pub(crate) fn corrupt_edge(edge: EdgeKey) -> JoinError {
    JoinError::Corrupt(Unresolved::Walk(EntityId::Edge(edge)))
}

/// Chord-mef fragment rows: `(new face, divided-from face)` in mint
/// order (naming emission, M4 PR 3), checked as each is added
/// ([`crate::lineage::FaceDivisions`]).
pub(crate) type FragmentRows = crate::lineage::FaceDivisions;

/// The outcome of retiring a fully-joined null edge (`cut`):
/// either the section polygon completed (a 2-loop null face remains,
/// roles unresolved — the caller resolves them from its own role data)
/// or two in-progress slivers were merged.
#[derive(Clone, Copy, Debug)]
pub(crate) enum CutOutcome {
    /// The kemr completion: `face` is the 2-loop null face, `ring` the
    /// loop kemr demoted (the caller must not assume which side it is).
    Completed {
        /// The completed 2-loop null face.
        face: FaceKey,
        /// The loop kemr left as the ring.
        ring: LoopKey,
    },
    /// An interior null edge: kef merged two slivers.
    Merged,
}

/// The reusable chord-join core (ch. 14 Program 14.10's `join`/`cut`
/// mechanics), shared between the split sweep and the boolean joining
/// (M3 PR 5 — "the ch. 14 join reused"): chord `mef`/`mekr` insertion,
/// ring re-homing (`laringmv`), and null-edge retirement. Role
/// resolution and any side-specific certification stay with the
/// callers — the core is side-agnostic.
pub(crate) struct ChordJoiner {
    /// How the lane orders a join's halves.
    order: HalvesOrder,
    /// Faces minted by `join`'s mefs — the sliver (section-polygon-in-
    /// progress) faces `cut` may kill.
    slivers: SecondaryMap<FaceKey, ()>,
    /// Naming emission (M4 PR 3): every face the chord mefs minted, and
    /// the face [`Self::join_lone_ring`] promotes a ring to, paired with
    /// the face it was divided from, in mint order —
    /// `(new face, divided-from face)` at CALL-TIME keys. Rows are
    /// historical (a recorded face may later die — slivers killed by
    /// `cut`, discarded material at finish); consumers filter to the
    /// entities alive in the body they hold. This is mint-time wiring
    /// knowledge, recorded so the naming layer never reconstructs
    /// parentage by inspection (NAMING-DESIGN N4: no post-hoc scans).
    fragments: FragmentRows,
    /// Every face the join killed, paired with the face that holds its
    /// region now, at call-time keys: a sliver [`Self::cut_core`]'s kef
    /// merged into its neighbour, and the hole [`Self::join_lone_ring`]
    /// made a ring of the face it was divided from. With
    /// [`Self::fragments`] it states every face the join made and
    /// unmade, so a reader never takes a killed fragment for one the
    /// op lost. Checked where each row is added: the killed face dies
    /// with its row and its holder is live, so the list runs one way.
    absorbed: crate::lineage::Substitutions<FaceKey>,
    /// Every chord the join minted along a section segment an edge
    /// already lies on, where the adjacency skip let that edge stand in
    /// for the segment's other chord ([`JoinPlan`]), paired with that
    /// edge: `(copy, edge it copies)`, in mint order, at call-time keys.
    /// A slit's or a ring's two edges over an edge are both copies of it.
    copies: crate::lineage::EdgeCopies,
    /// Every other chord the join minted, with the face it divided, in
    /// mint order, at call-time keys: a chord is a copy or a section
    /// chord, never both ([`Self::log_mints`]).
    chords: crate::lineage::SectionChords,
    /// The run band (ring re-homing containment).
    band: Band,
    /// Rings a division left unplaced, each with why ([`Pending`]). Each
    /// stays in the face it was in until a join connects it to a ring that is
    /// placed, and it moves to that ring's face, or a later division places it.
    pending: SecondaryMap<LoopKey, Pending>,
    /// The 2-loop null faces [`Self::cut_core`] completed, which no later
    /// kef takes as a side.
    completed: SecondaryMap<FaceKey, ()>,
}

/// Whether a lane chose the order of a join's two halves by a reading of
/// their loop, which says which run the first chord walls off.
#[derive(Clone, Copy, PartialEq, Eq)]
enum HalvesOrder {
    /// It did: the run is a region off the face's outer loop.
    Read,
    /// It did not: where the halves lie on one ring, the join reads which
    /// piece holds the outer loop ([`ChordJoiner::place_piece`]).
    Unread,
}

/// Whether both halves lie on one loop of `face`, and it is a ring.
fn on_one_ring<T: Decide>(
    body: &Body<T>,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
    face: FaceKey,
) -> Result<bool, JoinError> {
    let (l1, l2) = (he_loop(body, h1)?.0, he_loop(body, h2)?.0);
    let outer = body.get_face(face).ok_or_else(|| corrupt_face(face))?.outer;
    Ok(l1 == l2 && l1 != outer)
}

impl ChordJoiner {
    /// A fresh core, for a lane that orders each join's halves by a
    /// reading of their loop.
    pub(crate) fn new(band: Band) -> Self {
        Self::ordered(band, HalvesOrder::Read)
    }

    /// A fresh core, for a lane whose halves come in no order it read.
    pub(crate) fn reading_sides(band: Band) -> Self {
        Self::ordered(band, HalvesOrder::Unread)
    }

    fn ordered(band: Band, order: HalvesOrder) -> Self {
        Self {
            order,
            slivers: SecondaryMap::new(),
            fragments: FragmentRows::new(crate::lineage::LineageRows::FaceDivisions),
            absorbed: crate::lineage::Substitutions::new(
                crate::lineage::LineageRows::Substitutions,
            ),
            copies: crate::lineage::EdgeCopies::new(crate::lineage::LineageRows::EdgeCopies),
            chords: crate::lineage::SectionChords::new(),
            band,
            pending: SecondaryMap::new(),
            completed: SecondaryMap::new(),
        }
    }

    /// A ring still unplaced, if any: asked once the sweep is
    /// quiescent, when every join that could have placed it has run.
    /// A pending key whose loop has died (a `mekr` merged it away) names
    /// nothing, and slotmap versions keep it from naming a new loop.
    pub(crate) fn unplaced_ring<T: Real>(&self, body: &Body<T>) -> Option<LoopKey> {
        self.pending
            .keys()
            .find(|&ring| body.get_loop(ring).is_some())
    }

    /// Whether `ring` waits and may lie in `face` ([`Pending`]),
    /// whichever of its pieces it was left on. A reader that asks which rings
    /// `face` holds takes such a one as held: dividing `face` places it.
    pub(crate) fn may_lie_in(&self, ring: LoopKey, face: FaceKey) -> bool {
        (self.pending.get(ring)).is_some_and(|waits| waits.between.contains(&face))
    }

    /// `ring` waiting between the pieces `between`.
    #[cfg(test)]
    pub(crate) fn tie(&mut self, ring: LoopKey, between: Vec<FaceKey>) {
        let unread = None;
        self.pending.insert(ring, Pending { between, unread });
    }

    /// The quiescence check both sweeps end with: a ring still pending
    /// was never reached by a join, so nothing placed it.
    pub(crate) fn finish<T: Real>(&self, body: &Body<T>) -> Result<(), JoinError> {
        let Some(ring) = self.unplaced_ring(body) else {
            return Ok(());
        };
        Err(match self.pending.get(ring) {
            Some(&Pending {
                unread: Some((face, refusal)),
                ..
            }) => refusal.at(face),
            _ => JoinError::RingHomingAmbiguous { ring },
        })
    }

    /// **Frees the rings tied between `oldf` and other pieces**
    /// ([`Pending`]), now that a chord has divided `oldf` into itself and
    /// `newf`. Where one of the two is decided no sliver, `oldf` had area and
    /// is the piece the rings lie in: the division homes them as any ring.
    /// Where both are slivers, or neither is decided otherwise, `newf` is one
    /// more piece they may lie in. No division shows a piece empty, so dividing
    /// the empty one frees nothing.
    ///
    /// **A ring waits on the piece it lies in.** It ties where a chord closes
    /// an edge by its copy: the edge stands in for one of the section's two
    /// chords ([`JoinPlan`]'s `stands_in`), and the other's `mef` walls off
    /// that edge alone. So the new face is the sliver between the section's
    /// two chords and has no area, and the ring stays on the old one.
    ///
    /// # Errors
    ///
    /// [`JoinError::SectionInvariant`] where a ring waits on another piece than
    /// the one with area.
    fn settle_ties<T: Decide>(
        &mut self,
        body: &Body<T>,
        (oldf, newf): (FaceKey, FaceKey),
    ) -> Result<(), JoinError> {
        let tied = |waits: &Pending| waits.between.contains(&oldf);
        let rings = self.pending.iter().filter(|(_, waits)| tied(waits));
        let rings: Vec<LoopKey> = rings
            .map(|(ring, _)| ring)
            .filter(|&ring| body.get_loop(ring).is_some())
            .collect();
        if rings.is_empty() {
            return Ok(());
        }
        let area = either_has_width(body, [oldf, newf], self.band)?;
        for ring in rings {
            if area == Ok(true) {
                self.pending.remove(ring);
                if body.get_loop(ring).is_some_and(|l| l.face != oldf) {
                    return Err(JoinError::SectionInvariant {
                        face: oldf,
                        what: "a ring waiting between two pieces is on the one with no area",
                    });
                }
            } else if let Some(waits) = self.pending.get_mut(ring) {
                waits.between.push(newf);
                let unread = area.err().map(|refusal| (oldf, refusal));
                waits.unread = unread.or(waits.unread);
            }
        }
        Ok(())
    }

    /// Whether `he` stands on a ring that waits to be placed ([`Pending`]).
    pub(crate) fn is_pending<T: Real>(
        &self,
        body: &Body<T>,
        he: HalfEdgeKey,
    ) -> Result<bool, JoinError> {
        Ok(self.pending.contains_key(he_loop(body, he)?.0))
    }

    /// Places a pending ring before `h1` and `h2` are joined: the join
    /// connects it to its own polygon, so it belongs in the face of
    /// the ring it meets. Refuses when that ring is pending in another
    /// face, or when the two halves share a pending loop (a polygon
    /// completing inside a ring nothing has placed). The move
    /// (`ring_move_minting`) mints the rows the destination owes.
    ///
    /// Every lane runs it on a match's halves before anything reads
    /// which loop or face they are in: the role order, the
    /// [`JoinPlan`], the segment's curve.
    pub(crate) fn place_pending<T: Decide>(
        &mut self,
        body: &mut Body<T>,
        (h1, h2): (HalfEdgeKey, HalfEdgeKey),
        tol: Tol,
    ) -> Result<(), JoinError> {
        let ((l1, f1), (l2, f2)) = (he_loop(body, h1)?, he_loop(body, h2)?);
        let (p1, p2) = (self.pending.contains_key(l1), self.pending.contains_key(l2));
        match (p1, p2) {
            // Halves on two faces with no pending ring between them are
            // the plan's to read ([`JoinPlan::of`]).
            (false, false) => {}
            (true, true) if l1 == l2 || f1 != f2 => {
                return Err(JoinError::RingHomingAmbiguous { ring: l1 });
            }
            // Two pending rings of one face merge into a ring still
            // pending: the join's mekr keeps one of the two loops, the
            // second chord walls a sliver off that ring's face, and the
            // dead loop's key stays in `pending` but resolves to nothing
            // ([`Self::unplaced_ring`]).
            (true, true) => {}
            (true, false) | (false, true) => {
                let (ring, to) = if p1 { (l1, f2) } else { (l2, f1) };
                if f1 != f2 {
                    body.ring_move_minting(ring, to, tol)?;
                }
                self.pending.remove(ring);
            }
        }
        Ok(())
    }

    /// Consumes the recorded `(new face, divided-from face)` rows
    /// (naming emission; see the field docs).
    pub(crate) fn take_fragments(&mut self) -> FragmentRows {
        core::mem::replace(
            &mut self.fragments,
            FragmentRows::new(crate::lineage::LineageRows::FaceDivisions),
        )
    }

    /// The `(copy, edge it copies)` rows logged so far (see the field
    /// docs).
    pub(crate) fn copies(&self) -> &crate::lineage::EdgeCopies {
        &self.copies
    }

    /// Consumes the recorded `(section chord, face it divided)` rows (see
    /// the field docs).
    pub(crate) fn take_chords(&mut self) -> crate::lineage::SectionChords {
        core::mem::take(&mut self.chords)
    }

    /// Consumes the recorded `(copy, edge it copies)` rows (see the
    /// field docs).
    pub(crate) fn take_copies(&mut self) -> crate::lineage::EdgeCopies {
        core::mem::replace(
            &mut self.copies,
            crate::lineage::EdgeCopies::new(crate::lineage::LineageRows::EdgeCopies),
        )
    }

    /// Consumes the recorded `(killed face, face holding its region)`
    /// rows (see the field docs).
    pub(crate) fn take_absorbed(&mut self) -> crate::lineage::Substitutions<FaceKey> {
        core::mem::replace(
            &mut self.absorbed,
            crate::lineage::Substitutions::new(crate::lineage::LineageRows::Substitutions),
        )
    }
}

/// The split lane's section-geometry context (M5 PR 5): the split
/// plane plus the lazily-minted auxiliary plane SURFACE the conic
/// section chords' `Intersection` descriptions resolve against (minted
/// once per split, at the first conic chord; the finish step's
/// promoted section faces carry their own oriented copies — this one
/// stays alive through description references, the carve orphan
/// sweep's rule). The boolean builds one per wall-side join of a
/// plane×curved germ pair, from the germ plane.
pub(crate) struct SectionCtx<T: Real> {
    /// A point on the section plane.
    pub(crate) origin: Point3<T>,
    /// The section plane's normal. Its sense is the caller's: the
    /// split's Above side, or a boolean germ plane's chart normal,
    /// which names no material side.
    pub(crate) normal: UnitVec3<T>,
    /// The minted auxiliary plane surface, once needed.
    pub(crate) plane_key: Option<SurfaceKey>,
}

/// Which curved-section lane a [`ChordJoiner::join`] call runs
/// (M5 PR 9 generalized the M3 `Option<&mut SectionCtx>`):
///
/// - [`JoinLane::Planar`] — the boolean's lane for a plane×plane germ
///   pair, and the split's on a planar face: straight chords only
///   (`chord_spec` returns `None` for the planar divided face, and refuses
///   a curved one). No section rides along.
/// - [`JoinLane::Split`] — the split lane's conic machinery, AND the
///   boolean's WALL-side chord (the germ pair's plane arrives as a
///   transient context).
/// - [`JoinLane::BoolPlanar`] — the boolean's PLANAR-side chord of a
///   curved germ pair: the divided face is the plane, and the partner
///   wall arrives by value from the OTHER operand.
///
/// Every lane takes its arc from the join's [`Leave`].
pub(crate) enum JoinLane<'a, T: Real> {
    /// Straight chords only.
    Planar,
    /// The split lane / boolean wall-side conic lane, with where the
    /// chord takes a curved face's section from.
    Split(&'a mut SectionCtx<T>, SectionSource<'a, T>),
    /// The boolean planar-side chord of a curved germ pair.
    BoolPlanar {
        /// The partner wall surface (value; from the other operand).
        wall: geom::Surface<T>,
        /// The partner wall face's cover (`crate::cover::face_cover`),
        /// which the section this face shares with it lies in; `None` off
        /// a cone.
        window: Option<geom::cover::Cover<T>>,
        /// The aux wall key in THIS body (minted once, caller-cached).
        partner_key: &'a mut Option<SurfaceKey>,
    },
    /// The boolean's chord on a germ pair whose section the operation's
    /// section table carries (`boolean::section_table`): an arc of the
    /// component's carrier between the two sites, on both sides
    /// ([`carried_chord_spec`]).
    Carried(&'a mut CarriedCtx<T>),
    /// A section segment that is an edge of this solid: this side's
    /// chord is a copy of that edge ([`along_edge_spec`]) and reads no
    /// section, since the germ's face pair there may be two faces on
    /// one carrier, or meet in no conic. Where the edge is this solid's
    /// alone, the other solid's chord may read one (the boolean's
    /// edge-plane lane cuts its face by the edge's plane).
    AlongEdge,
}

/// **Where a chord in a curved face takes its section from**
/// ([`JoinLane::Split`]).
#[derive(Clone, Copy)]
pub(crate) enum SectionSource<'a, T: Real> {
    /// The plane split's: the face's wall, whose one section every chord on
    /// it takes. A chord so asked reads no section of its own. A face with no
    /// wall takes no section: a plane's chords are straight
    /// ([`JoinLane::Planar`]), and a spline wall's carried.
    OfWall(&'a CutWall<T>),
    /// The Boolean's wall side: read for this chord, over its face
    /// ([`wall_section`]).
    OfChord,
}

/// **The component a carried chord is an arc of** ([`JoinLane::Carried`]):
/// the component as the section table seated it, the partner face's
/// surface, the copy of it this body holds once one is minted, and the
/// length a direction's angle to the component is levered by.
pub(crate) struct CarriedCtx<T: Real> {
    /// The component, seated: a closed one opened at its seat.
    pub(crate) component: geom_brep::CarriedComponent<T>,
    /// The other operand's germ face's surface slot, which this body's
    /// copy carries.
    pub(crate) partner: crate::SurfaceSlot<T>,
    /// The copy of `partner` in this body, once minted.
    pub(crate) partner_key: Option<SurfaceKey>,
    /// The section's own scale ([`geom_brep::CarriedSection::lever`]).
    pub(crate) lever: geom_core::Lever<T>,
    /// The section's nodes ([`geom_brep::CarriedSection::nodes`]), which a
    /// chord's ends are read at first.
    pub(crate) nodes: Vec<geom_brep::SectionNode<T>>,
    /// The joints the component's start and its end stand at
    /// ([`geom_brep::CarriedSection::joints_of`]).
    pub(crate) joints: geom_brep::EndJoints<T>,
}

/// The section conic — the curve both chord lanes take an arc
/// of.
#[derive(Clone)]
pub(crate) struct SectionConic<T: Real> {
    /// The carrier, a circle or an ellipse in the section plane, whose
    /// axis is the plane's normal and about which its parameter runs ccw.
    carrier: StatedCurve<T>,
    /// **The conic as its arcs state it**, once for them all: an ellipse
    /// seamed on the axis its numbers pick ([`geom::Ellipse::seam_across`]),
    /// which an arc reads from either end; a circle as `carrier`.
    arcs: StatedCurve<T>,
    /// Whether the table stood this circle in for the plane's own
    /// section, square to the wall's axis by a Zero of its trilean
    /// (`geom_brep::SectionPoseRead::PlaneCylinderRim`, `geom_brep::SectionPoseRead::PlaneSpheroidRim`, `geom_brep::SectionPoseRead::PlaneConeNormal`, `geom_brep::SectionPoseRead::PlaneTorusNormal`): the
    /// circle lies in the plane through `center` square to `normal`,
    /// which is the section plane only to within that Zero.
    square: bool,
}

impl<T: Decide> SectionConic<T> {
    /// The parameter of a point on the conic ([`closed_param`]).
    pub(crate) fn param(&self, p: Point3<T>) -> T {
        closed_param(&self.carrier, p)
    }
}

impl<T: Real> SectionConic<T> {
    /// The carrier read as a conic.
    pub(crate) fn conic(&self) -> &dyn Conic<T> {
        self.as_conic(geom::Curve3::conic)
    }

    /// The carrier's period ([`geom::Curve3::period`]), which every
    /// circle and ellipse states.
    pub(crate) fn period(&self) -> geom_core::period::Period<T> {
        self.as_conic(geom::Curve3::period)
    }

    /// The carrier read by `read`, a reading every circle and ellipse
    /// answers.
    fn as_conic<'a, R>(&'a self, read: impl FnOnce(&'a geom::Curve3<T>) -> Option<R>) -> R {
        read(&self.carrier)
            .unwrap_or_else(|| unreachable!("a section conic is a circle or an ellipse"))
    }

    /// The conic's derivative in `θ` (metres per radian).
    pub(crate) fn tangent(&self, theta: T) -> Vec3<T> {
        self.conic().derivative_at(theta)
    }

    /// **The conic as an arc about `theta` is minted on it**: seamed at the
    /// end nearer `theta` of one axis the conic alone decides
    /// ([`geom::Ellipse::seamed_across`]), the arcs' one statement read from
    /// that end. So any two arcs of one section are pieces of one curve by
    /// structure ([`StatedCurve`]). A circle's seam stays where it is: its
    /// parameter resolves to its radius everywhere; and an ellipse held on
    /// its arc has none to move.
    fn seamed_across(&self, theta: T) -> ArcCurve<T>
    where
        T: Decide,
    {
        let far = matches!(self.carrier.seam_across(theta), Some((_, true)));
        let arc = if far { self.arcs.half_turned() } else { None };
        ArcCurve(arc.unwrap_or_else(|| self.arcs.clone()))
    }
}

/// **The curve one arc is minted on**: a section's, seamed for that arc
/// ([`SectionConic::seamed_across`]). Its seam was picked by a parameter of
/// the section, so it is no section to pick a seam of again.
struct ArcCurve<T: Real>(StatedCurve<T>);

impl<T: Decide> ArcCurve<T> {
    /// The parameter of a point on it ([`closed_param`]).
    fn param(&self, p: Point3<T>) -> T {
        closed_param(&self.0, p)
    }
}

/// The parameter of a point on a section's closed curve: a conic's within
/// half a turn of zero ([`geom::Conic::param_in`]), on one held on its arc
/// the foot of its perpendicular, so a vertex reads back the point its own
/// rounding off the conic; an oval's minor angle `atan2(h, ρ − R)`.
fn closed_param<T: Decide>(curve: &geom::Curve3<T>, p: Point3<T>) -> T {
    match curve.conic() {
        Some(conic) => conic.param_in(p, (T::zero(), T::zero())),
        None => curve.param_near(p, T::zero()).unwrap_or_else(|| {
            unreachable!(
                "{curve:?} is the spiric an oval is built of, and a spiric has a closed-form \
                 parameter"
            )
        }),
    }
}

/// **A spiric oval of a plane × torus section**, as a chord takes an arc
/// of it: a `Curve3::Spiric`, whose parameter is the torus's own minor
/// angle `v`. The oval turns once in `v`, at a speed bounded away from
/// zero (the variant's docs), so its points and its parameters are one
/// to one, as a conic's are in its eccentric anomaly.
#[derive(Clone)]
pub(crate) struct SectionOval<T: Real> {
    /// The carrier.
    carrier: StatedCurve<T>,
    /// The oval's own extent: the larger of its half-widths across the
    /// plane, `r` along the axis and `(f_max − f_min)/2` along the trace
    /// (`geom::spiric_f_range`). At `offset = 0` it is the meridian
    /// circle's radius, as a conic's is its semi-major axis.
    extent: geom_core::Lever<T>,
}

/// The closed curve of a section a chord takes an arc of: a conic, or a
/// spiric oval. [`arc_leaving_as`] and [`oriented_arc`] read it through its
/// parameter, its tangent and its lever, the same rule for each.
#[derive(Clone)]
pub(crate) enum SectionCurve<T: Real> {
    /// A circle or an ellipse.
    Conic(SectionConic<T>),
    /// A spiric oval.
    Oval(SectionOval<T>),
}

impl<T: Decide> SectionCurve<T> {
    /// The parameter of a point on the curve ([`closed_param`]).
    pub(crate) fn param(&self, p: Point3<T>) -> T {
        closed_param(self.carrier(), p)
    }

    /// The curve's derivative in its parameter (metres per radian).
    pub(crate) fn tangent(&self, t: T) -> Vec3<T> {
        match self {
            Self::Conic(c) => c.tangent(t),
            Self::Oval(o) => o.carrier.deriv(t),
        }
    }
}

/// **The length a departure along `carrier` is levered by**: its whole
/// cover's ball, a conic's larger semi-axis whichever its seam lies along.
/// A chord's candidate and an edge that would stand in for it lie on one
/// curve, so the two read one lever.
fn carrier_lever<T: geom_core::spline::SpanLocate>(
    carrier: &geom::Curve3<T>,
) -> geom_core::Lever<T> {
    geom_brep::ExtentBall::of_covered(carrier.cover().as_ref().ok()).lever()
}

impl<T: geom_core::spline::SpanLocate> SectionCurve<T> {
    /// The length a departure's cosine is levered by: a conic's whole
    /// cover's ball ([`carrier_lever`]), an oval's own extent.
    fn lever(&self) -> geom_core::Lever<T> {
        match self {
            Self::Conic(c) => carrier_lever(&c.carrier),
            Self::Oval(o) => o.extent,
        }
    }
}

impl<T: Real> SectionCurve<T> {
    /// The carrier itself.
    fn carrier(&self) -> &StatedCurve<T> {
        match self {
            Self::Conic(c) => &c.carrier,
            Self::Oval(o) => &o.carrier,
        }
    }

    /// A direction in the section plane, for a minted plane's `u_ref`: a
    /// conic's seam direction (a principal one), an oval's torus axis.
    fn in_plane(&self) -> Vec3<T> {
        match self {
            Self::Conic(c) => c.conic().plane_basis().0,
            Self::Oval(o) => match *o.carrier {
                geom::Curve3::Spiric { frame, .. } => frame.axis(),
                _ => unreachable!(
                    "{:?} is the spiric an oval is built of, and a spiric's axis lies in its \
                     plane",
                    o.carrier
                ),
            },
        }
    }
}

/// What the C5 table made of `plane × wall`: the curve a chord rides,
/// and what the split pairs a curved face's crossings along.
///
/// `Straight` and `Tangent` are handed BACK rather than decided here:
/// the two chord lanes mean different things by them — the split lane
/// mints a tangent chord along the ruling, the boolean join refuses a
/// tangent germ pair as a touching frontier — and that difference is
/// the whole of what the two lanes do not share.
#[derive(Clone)]
pub(crate) enum SectionCase<T: Real> {
    /// A conic to select an arc of.
    Conic(SectionConic<T>),
    /// Two rulings, each a `Line`: a cone's pair through its apex or a
    /// cylinder's parallel pair. The split pairs a face's crossings
    /// along each, and a chord between two of them is straight, so the
    /// caller mints no spec.
    Straight([geom::Curve3<T>; 2]),
    /// The tangent locus, as the table constructed it.
    Tangent(StatedCurve<T>),
    /// A cone's parabola or hyperbola, whose chord is the one arc between
    /// its ends on their branch ([`open_conic_arc`]).
    Open(geom_brep::OpenConicSection<T>),
    /// Two closed curves, each a loop of its own: a torus's two meridian
    /// circles, its two concentric ones, or its two spiric ovals. A
    /// chord is an arc of the loop its sites lie on ([`section_loop`]).
    Loops {
        /// The loop on the split's positive side, then its negative one.
        loops: [SectionCurve<T>; 2],
        /// The margin that tells them apart.
        split: LoopSplit<T>,
    },
}

/// **The loop of a two-loop section a chord rides**: the loop its sites
/// lie on (**`ChordJoinRead::SectionLoop`**: the split's margin at each site, in
/// metres). The chord reads which side of the split a site is on,
/// not whether the site lies on that side's loop: the sites are
/// crossings placed on the section, and certification holds the arc
/// minted between them to both surfaces. On the meridian circles and the spiric ovals
/// the margin is `√(ρ² − d²) ≥ √((R − r)² − d²)` at every point of the
/// section, which the table decided positive (`d = 0` on the circles),
/// and on the concentric circles `√(r² − h²)`, likewise decided, so
/// a site whose margin falls in the band is no site of the section, an
/// invariant; an undecided one escalates. Sites on two sides are an
/// invariant too.
fn section_loop<T: Decide>(
    face: FaceKey,
    [positive, negative]: [SectionCurve<T>; 2],
    split: LoopSplit<T>,
    sites: [Point3<T>; 2],
    band: Band,
) -> Result<SectionCurve<T>, JoinError> {
    let side = |p| match decide(
        ChordJoinRead::SectionLoop,
        Margin::of(split.margin(p)),
        band,
    ) {
        Ok(Sign::Zero) => Err(JoinError::SectionInvariant {
            face,
            what: "a chord's site lies on neither loop of its section (its loop margin is in \
                   the band)",
        }),
        Ok(sign) => Ok(sign),
        Err(diag) => Err(JoinError::Escalated {
            face,
            diag: diag.erased(),
        }),
    };
    match (side(sites[0])?, side(sites[1])?) {
        (Sign::Positive, Sign::Positive) => Ok(positive),
        (Sign::Negative, Sign::Negative) => Ok(negative),
        _ => Err(JoinError::SectionInvariant {
            face,
            what: "a chord's two sites lie on different loops of its section",
        }),
    }
}

/// How far a region of a wall reaches, by the wall's kind: one face's
/// ([`section_reach`]), or the hull of every face a split cuts
/// ([`wall_reach`]).
#[derive(Clone, Debug)]
pub(crate) enum SectionReach<T: Real> {
    /// A cone wall's region, as the plane×cone arm reads it.
    Cone(geom_brep::Reach<T>),
    /// A cylinder wall's region, round or elliptic, as the plane×cylinder
    /// arms read it.
    Cylinder(WallReach<T>),
    /// Any other wall: the sphere and torus lanes read no reach.
    Unmeasured,
}

/// **How far a region of a cylinder's wall reaches from the one point it is
/// read from**, a face or the hull of several ([`SectionReach`]): how far
/// either way along the cylinder's axis from `at`
/// ([`crate::cover::axial_range`]), and its farthest distance from `at`, both
/// read off the region's cover.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WallReach<T: geom_core::Real> {
    /// The point the measures are taken from.
    pub(crate) at: Point3<T>,
    /// The wall's axis, which `below` and `above` are measured along.
    pub(crate) axis: geom_core::UnitVec3<T>,
    /// How far the region reaches from `at` against the axis.
    pub(crate) below: T,
    /// How far the region reaches from `at` along the axis.
    pub(crate) above: T,
    /// The region's farthest distance from `at`.
    pub(crate) across: geom_core::Lever<T>,
}

/// The section of the surface PAIR `(s1, s2)` under THE C5 table, as
/// the conic a chord takes an arc of — **one implementation for both
/// chord lanes** — this classification was written twice in this file,
/// once per lane, differing only in the wording of its refusals and in
/// what it did with the tangent arm.
///
/// **Pair-general, not plane-first.** The arms wired today are
/// plane×cylinder, plane×elliptic cylinder, plane×cone, plane×sphere,
/// plane×spheroid and plane×torus (its
/// meridian and concentric circles), and either order is accepted: the
/// caller hands over the pair it has, and which member is the plane is
/// this function's question rather than the caller's. A pair with no
/// arm — every curved×curved pair, today — refuses typed here, which
/// is the same discipline the germ-pair frame dispatch keeps
/// (`boolean::join::pair_section_straight`): a missing arm is never a
/// straight chord.
///
/// The sphere lane (M5 S13) classifies through `plane_sphere_section`
/// — an exact Circle, never a fitted chord — whatever the section's
/// tilt against the sphere's chart. The cylinder lane is PR 5/PR 9's
/// `plane_cylinder_section`; the elliptic cylinder lane is
/// `plane_elliptic_section`; the cone lane is `plane_cone_section`; the
/// torus lane is `plane_torus_section`: its meridian circles, its
/// concentric circles and its spiric ovals.
fn section_case<T: Decide>(
    face: FaceKey,
    band: Band,
    s1: &geom::Surface<T>,
    s2: &geom::Surface<T>,
    reach: SectionReach<T>,
) -> Result<SectionCase<T>, JoinError> {
    let invariant = |what: &'static str| JoinError::SectionInvariant { face, what };
    // The pair normalization: exactly one member must be the plane the
    // section rides. Two planes have no conic to select an arc of, and
    // a curved pair has no arm — both are named rather than folded
    // into the wall match below.
    let (plane_s, wall) = match (s1, s2) {
        (geom::Surface::Plane { .. }, geom::Surface::Plane { .. }) => {
            return Err(invariant(
                "a plane×plane pair reached the chord's section table — a planar pair's \
                 chord is straight and is minted by the planar lane, never here",
            ));
        }
        (geom::Surface::Plane { .. }, other) => (s1, other),
        (other, geom::Surface::Plane { .. }) => (s2, other),
        _ => {
            return Err(invariant(
                "a chord's section pair has no plane — the C5 arms this lane reads are \
                 plane×cylinder, plane×elliptic cylinder, plane×cone, plane×sphere, \
                 plane×spheroid and plane×torus, and a curved×curved pair has no conic \
                 to take an arc of; refused typed rather than defaulted to a straight chord. A \
                 sphere pair never arrives here: the operation's section table carries it",
            ));
        }
    };
    plane_wall_case(face, band, plane_s, wall, reach)
}

/// [`section_case`] past its pair normalization: the section of `wall`
/// by `plane`, of which the table reads a point and the normal and
/// never a chart ([`geom_brep::SectionPlane`]).
fn plane_wall_case<T: Decide>(
    face: FaceKey,
    band: Band,
    plane_s: &impl geom_brep::SectionPlane<T>,
    wall: &geom::Surface<T>,
    reach: SectionReach<T>,
) -> Result<SectionCase<T>, JoinError> {
    let invariant = |what: &'static str| JoinError::SectionInvariant { face, what };
    let table = |e: geom_brep::SectionError| match e {
        geom_brep::SectionError::Escalated(margin) => JoinError::Escalated {
            face,
            diag: margin.reading(),
        },
        other => JoinError::Section {
            face,
            source: other,
        },
    };
    if let geom::Surface::Sphere { .. } = wall {
        let sec = geom_brep::plane_sphere_section(plane_s, wall, band).map_err(table)?;
        let circle = match sec {
            geom_brep::PlaneSphereSection::Circle(c) => c,
            // C7: the tangent locus is a POINT — a touching
            // configuration, refused typed, never minted. (Both lanes
            // refuse it; only the cylinder's tangent LINE divides
            // them, which is why this arm is decided here.)
            geom_brep::PlaneSphereSection::TangentPoint(_) => {
                return Err(invariant(
                    "tangent plane×sphere germ pair under a minted chord — a touching \
                     configuration, the typed frontier of the supported envelope",
                ));
            }
            geom_brep::PlaneSphereSection::Empty => {
                return Err(invariant(
                    "empty plane×sphere classification under a minted chord",
                ));
            }
        };
        let geom::Curve3::Circle(_) = circle else {
            return Err(invariant(
                "plane×sphere classification carried a non-circle",
            ));
        };
        return section_conic(circle)
            .map(SectionCase::Conic)
            .ok_or_else(|| invariant("a circle did not read as a conic"));
    }
    let conic = |carrier: geom::Curve3<T>, square: bool| {
        section_conic(carrier)
            .map(|c| SectionCase::Conic(SectionConic { square, ..c }))
            .ok_or_else(|| {
                invariant(
                    "a conic classification carried a carrier that is neither ellipse nor circle",
                )
            })
    };
    if let geom::Surface::Spheroid { .. } = wall {
        return match geom_brep::plane_spheroid_section(plane_s, wall, band).map_err(table)? {
            // Stood in on the spheroid's own axis, as a cylinder's rim is.
            geom_brep::PlaneSpheroidSection::Parallel(c) => conic(c, true),
            geom_brep::PlaneSpheroidSection::Aslant(c) => conic(c, false),
            geom_brep::PlaneSpheroidSection::TangentPoint(_) => Err(invariant(
                "tangent plane×spheroid germ pair under a minted chord — a touching \
                 configuration, the typed frontier of the supported envelope",
            )),
            geom_brep::PlaneSpheroidSection::Empty => Err(invariant(
                "empty plane×spheroid classification under a minted chord",
            )),
        };
    }
    // The torus (C5's plane×torus arm): the meridian circles, the
    // concentric circles and the spiric ovals are two loops, a chord an
    // arc of the one its sites lie on, told apart by the section's
    // split ([`LoopSplit::plane_torus`]). The section is the closed form's
    // as the section value reads it, over the torus's ball
    // ([`geom_brep::plane_torus_closed_form`]), so a chord takes the
    // closed form exactly where the value does.
    if let geom::Surface::Torus { frame, ring, .. } = *wall {
        let (center, axis) = (frame.origin(), frame.axis());
        let Some(normal) = plane_s.site().map(|site| site.normal()) else {
            return Err(invariant("the pair normalization put no plane first"));
        };
        let section = geom_brep::plane_torus_closed_form(plane_s, wall, band).map_err(table)?;
        let carried = || {
            invariant(
                "a plane×torus classification carried a carrier that is not the circle or the \
                 spiric its row names",
            )
        };
        let loops = |l1, l2| {
            Ok(SectionCase::Loops {
                loops: [l1, l2],
                split: LoopSplit::plane_torus(
                    &section,
                    (center, axis, ring.major_radius()),
                    normal,
                )
                .ok_or_else(carried)?,
            })
        };
        // The concentric circles are stood in for a plane the table read
        // square to the axis, as a cylinder's rim is.
        let circle = |c: &geom::Curve3<T>, square: bool| {
            section_conic(c.clone())
                .map(|c| SectionCurve::Conic(SectionConic { square, ..c }))
                .ok_or_else(carried)
        };
        return match &section {
            geom_brep::PlaneTorusSection::MeridianCircles { c1, c2 } => {
                loops(circle(c1, false)?, circle(c2, false)?)
            }
            geom_brep::PlaneTorusSection::ConcentricCircles { c1, c2 } => {
                loops(circle(c1, true)?, circle(c2, true)?)
            }
            geom_brep::PlaneTorusSection::SpiricOvals { s1, s2 } => {
                let oval = |s: &geom::Curve3<T>| match *s {
                    geom::Curve3::Spiric { ring, offset, .. } => {
                        let major_radius = ring.major_radius();
                        let minor_radius = ring.minor_radius();
                        let (f_min, f_max) =
                            geom::spiric_f_range(major_radius, minor_radius, offset);
                        Ok(SectionCurve::Oval(SectionOval {
                            carrier: geom_brep::StatedCurve::new(s.clone()),
                            // Unsourced lever: the oval's larger half-width, short of the ball
                            // that encloses it (its half-widths' hypotenuse), which would move
                            // verdicts.
                            extent: geom_core::Lever::unsourced(
                                minor_radius.max((f_max - f_min) * T::from_f64(0.5)),
                            ),
                        }))
                    }
                    _ => Err(carried()),
                };
                loops(oval(s1)?, oval(s2)?)
            }
            // C7: the tangent locus is the tube's top or bottom circle,
            // classification data — a touching configuration.
            geom_brep::PlaneTorusSection::TangentCircle(_) => Err(invariant(
                "tangent plane×torus germ pair under a minted chord — a touching configuration, \
                 the typed frontier of the supported envelope",
            )),
            geom_brep::PlaneTorusSection::Empty => Err(invariant(
                "empty plane×torus classification under a minted chord",
            )),
        };
    }
    // The cone (C5's plane×cone arm): the tilted ellipse and the
    // axis-normal circle are conics to select an arc of; the apex lane's
    // generator pair is the ruling case, its tangent generator the
    // tangent one — the cylinder's parallel-axis lane, one kind over.
    // The reach names the wall it measured, and each arm refuses a wall
    // of another kind as its own wrong lane.
    let reach = match reach {
        SectionReach::Cylinder(reach) => reach,
        SectionReach::Unmeasured => {
            return Err(invariant(
                "a cone or cylinder wall's chord reached the section table with no reach \
                 measured of its face",
            ));
        }
        SectionReach::Cone(cone_reach) => {
            return match geom_brep::plane_cone_section(plane_s, wall, &cone_reach, band)
                .map_err(table)?
            {
                geom_brep::PlaneConeSection::TiltedEllipse(c) => conic(c, false),
                geom_brep::PlaneConeSection::AxisNormalCircle(c) => conic(c, true),
                geom_brep::PlaneConeSection::ApexLinePair { l1, l2 } => {
                    Ok(SectionCase::Straight([l1, l2]))
                }
                geom_brep::PlaneConeSection::ApexTangentLine(line) => {
                    Ok(SectionCase::Tangent(geom_brep::StatedCurve::new(line)))
                }
                geom_brep::PlaneConeSection::ApexPoint(_) => Err(invariant(
                    "apex-point plane×cone classification under a minted chord — the plane \
                 touches the cone at its apex alone",
                )),
                geom_brep::PlaneConeSection::OpenConic(section) => Ok(SectionCase::Open(section)),
            };
        }
    };
    let face_reach = geom_brep::Reach::of_face(
        reach.at,
        (reach.axis, (reach.below, reach.above)),
        reach.across,
    );
    // Either of an elliptic wall's conics is seated on the plane's own
    // normal, so neither is a circle stood in for a tilted plane: the
    // circle is off its section in the plane alone.
    if wall.kind() == geom::SurfaceKind::EllipticCylinder {
        return match geom_brep::plane_elliptic_section(plane_s, wall, &face_reach, band)
            .map_err(table)?
        {
            geom_brep::PlaneEllipticSection::Ellipse(c)
            | geom_brep::PlaneEllipticSection::Circle(c) => conic(c, false),
            geom_brep::PlaneEllipticSection::ParallelLines { l1, l2 } => {
                Ok(SectionCase::Straight([l1, l2]))
            }
            geom_brep::PlaneEllipticSection::TangentLine(line) => {
                Ok(SectionCase::Tangent(geom_brep::StatedCurve::new(line)))
            }
            geom_brep::PlaneEllipticSection::Empty => Err(invariant(
                "empty plane×elliptic cylinder classification under a minted chord",
            )),
        };
    }
    let sec = geom_brep::plane_cylinder_section(plane_s, wall, &face_reach, band).map_err(table)?;
    match sec {
        geom_brep::PlaneCylinderSection::TiltedEllipse(c) => conic(c, false),
        geom_brep::PlaneCylinderSection::Rim(c) => conic(c, true),
        geom_brep::PlaneCylinderSection::ParallelLines { l1, l2 } => {
            Ok(SectionCase::Straight([l1, l2]))
        }
        // C7 (M5 PR 9): the tangent locus is CONSTRUCTED by
        // classification, never marched. What it MEANS is the caller's
        // (see the enum).
        geom_brep::PlaneCylinderSection::TangentLine(line) => {
            Ok(SectionCase::Tangent(geom_brep::StatedCurve::new(line)))
        }
        geom_brep::PlaneCylinderSection::Empty => Err(invariant(
            "empty plane×cylinder classification under a minted chord",
        )),
    }
}

/// A section carrier as a [`SectionConic`]; `None` for any kind but a
/// circle or an ellipse.
pub(crate) fn section_conic<T: Decide>(carrier: geom::Curve3<T>) -> Option<SectionConic<T>> {
    carrier.conic()?;
    let carrier = StatedCurve::new(carrier);
    let arcs = match carrier.seam_across(T::zero()) {
        Some((axis, _)) => geom_brep::StatedCurve::new(axis),
        None => carrier.clone(),
    };
    Some(SectionConic {
        carrier,
        arcs,
        square: false,
    })
}

/// Where a chord's arc ends on its section conic.
#[derive(Clone, Copy, Debug)]
enum ArcEnd<T> {
    /// At the conic parameter of a vertex at a distinct site.
    At(T),
    /// Back at its start, a whole turn on: a self-loop chord's.
    WholeTurn,
}

/// The candidate arc of `curve` from `th1` (the exact parameter
/// of the chord's start) to `to`, running forward from the start: the
/// ccw arc as it stands, the cw arc on the axis-flipped carrier.
fn oriented_arc<T: Decide>(
    curve: &ArcCurve<T>,
    face: FaceKey,
    th1: T,
    to: ArcEnd<T>,
    ccw: bool,
) -> Result<(StatedCurve<T>, T, T), JoinError> {
    let Some(turn) = curve.0.period() else {
        return Err(JoinError::SectionInvariant {
            face,
            what: "a chord's section curve does not close",
        });
    };
    // The span forward from `th1` to a distinct end, in `[0, τ)`: a
    // chord may span more than half the conic. Its window jumps at a
    // span of zero, two ends sharing a conic parameter, which is either
    // a zero-length arc or a whole turn. A chord's two ends at one site
    // say which ([`far_end`]: `ArcEnd::WholeTurn`). That ends at distinct
    // sites lie at distinct points nothing here enforces: two that share
    // a parameter read a zero span, which the chord's mint refuses.
    // Each span is read forward from its own start, never as a turn
    // less the other's, which would carry `ulp(τ)` in a short arc.
    //
    // The arc ends at the conic's own reading of its end
    // ([`geom_core::period::Period::run_end`]), not at its start and a
    // rounded span: two arcs of one section that meet at a site then name it
    // by one parameter whichever way they run, so the edge that the join
    // makes of them ends where the farther one did, to the bit
    // (`edge_join`'s `carried_far`).
    if ccw {
        let t2 = match to {
            ArcEnd::At(th2) => turn.run_end(th1, th2),
            ArcEnd::WholeTurn => th1 + turn.length(),
        };
        Ok((curve.0.clone(), th1, t2))
    } else {
        // The cw arc: the carrier run back runs forward from p1, both ends
        // at their negated parameters.
        let flipped = curve.0.reversed();
        let th1f = T::zero() - th1;
        let t2 = match to {
            ArcEnd::At(th2) => turn.run_end(th1f, T::zero() - th2),
            ArcEnd::WholeTurn => th1f + turn.length(),
        };
        Ok((flipped, th1f, t2))
    }
}

/// **A chord's arc of `curve`**, from `p1` to `p2` (to `p1` again, a
/// whole turn, where `p2` is `None`), leaving `p1` counterclockwise
/// about the section's normal or against it: [`oriented_arc`] on a
/// conic seamed at the end of its one seam axis nearer the arc's middle
/// ([`SectionConic::seamed_across`]), a whole turn nearer its site; an
/// ellipse held on its arc keeps its parameter's zero at its anchor,
/// which no re-seam moves. An oval is taken as it stands, in the torus's
/// minor angle.
fn chord_arc<T: Decide>(
    curve: SectionCurve<T>,
    face: FaceKey,
    p1: Point3<T>,
    p2: Option<Point3<T>>,
    ccw: bool,
) -> Result<(StatedCurve<T>, T, T), JoinError> {
    let seamed = match curve {
        SectionCurve::Conic(conic) => {
            let half = T::from_f64(0.5);
            let Some(turn) = conic.carrier.period() else {
                return Err(JoinError::SectionInvariant {
                    face,
                    what: "a chord's section conic does not close",
                });
            };
            let th1 = conic.param(p1);
            let middle = match p2 {
                None => th1,
                Some(p2) if ccw => th1 + turn.run_from(th1, conic.param(p2)) * half,
                Some(p2) => th1 - turn.run_from(conic.param(p2), th1) * half,
            };
            conic.seamed_across(middle)
        }
        SectionCurve::Oval(oval) => ArcCurve(oval.carrier),
    };
    let to = p2.map_or(ArcEnd::WholeTurn, |p2| ArcEnd::At(seamed.param(p2)));
    oriented_arc(&seamed, face, seamed.param(p1), to, ccw)
}

/// **A chord's arc of an open conic**, from `p1` to `p2`: the exact arc
/// of the branch `p1` stands on ([`geom_brep::OpenConicSection::arc_beside`])
/// over its whole span, so no departure picks it.
///
/// # Errors
///
/// [`JoinError::Escalated`] where the branch or an end is read in the
/// band; [`JoinError::OpenConicChord`] for the mint's other refusals, two
/// ends on two branches among them.
pub(crate) fn open_conic_arc<T: Decide>(
    section: &geom_brep::OpenConicSection<T>,
    face: FaceKey,
    (p1, p2): (Point3<T>, Point3<T>),
    band: Band,
) -> Result<(StatedCurve<T>, T, T), JoinError> {
    let (arc, (t0, t1)) = section
        .arc_beside(p1, (p1, p2), band)
        .map_err(|e| open_conic_refusal(face, section, e))?;
    Ok((StatedCurve::new(arc), t0, t1))
}

/// The join's refusal of an open conic's branch or arc on `face`: an
/// escalation as its own, any other as [`JoinError::OpenConicChord`].
pub(crate) fn open_conic_refusal<T: Real>(
    face: FaceKey,
    section: &geom_brep::OpenConicSection<T>,
    source: geom_brep::ConicArcError,
) -> JoinError {
    match source {
        geom_brep::ConicArcError::Escalated(diag) => JoinError::Escalated { face, diag },
        source => JoinError::OpenConicChord {
            face,
            conic: section.conic(),
            source,
        },
    }
}

/// **Where a chord from `u1` to `u2` ends on its closed section**:
/// `u2`'s point, or `None`, back at its start a whole turn on, where the
/// two are one site ([`same_site`]). A chord leaves its start, and the
/// null edges already join a site's copies, so a chord between two of
/// them runs round its whole closed section.
fn far_end<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (u1, u2): (VertexKey, VertexKey),
) -> Result<Option<Point3<T>>, JoinError> {
    Ok((!same_site(body, face, (u1, u2))?).then(|| body.resolve_vertex_point(u2, Proven)))
}

/// **Whether `u2` is one site with `u1`**: `u1` itself or a copy of it
/// the null edges tie ([`null_site`]), the join's one reading of
/// site-ness. A site that does not resolve is the join's broken
/// invariant.
fn same_site<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (u1, u2): (VertexKey, VertexKey),
) -> Result<bool, JoinError> {
    let tied = null_site(body, &[u1]).map_err(|StaleSite| JoinError::SectionInvariant {
        face,
        what: StaleSite::WHAT,
    })?;
    Ok(tied.contains(&u2))
}

/// The direction the section leaves each of a join's two sites in,
/// toward the other: the datum the lane that paired the sites decided
/// the pairing on, handed to the chord so that it takes the arc the
/// pairing saw rather than deriving it again.
///
/// The boolean hands each matched half's germ direction
/// ([`crate::boolean::HalfGerm::dir`], [`Datum::Germ`]); the split hands
/// `±(n_plane × n_out)`, the way its conic walk enters the face at a
/// down crossing and leaves it at an up one (`splitting::join`'s
/// `split_leave`, [`Datum::Section`]). Either is tangent to the section
/// at the site, of any positive length.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leave<T: Real> {
    /// Each matched half and the direction at its site.
    pub(crate) at: [(HalfEdgeKey, Vec3<T::Value>); 2],
    /// Which quantity the directions are.
    pub(crate) datum: Datum,
}

/// What a [`Leave`]'s directions measure, and so how the chord decides
/// along them: two quantities, each under its own name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Datum {
    /// A boolean germ's unit direction: its component along the
    /// section's unit tangent is the cosine between them.
    Germ,
    /// The split's `±(n_plane × n_out)`: its component along the unit
    /// tangent is the sine between the plane and the wall times that
    /// cosine — the quantity, on the lever, its conic walk's
    /// `SplitJoinRead::ConicHeading` decides.
    Section,
}

/// One end's departure, as a chord reads it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Departure<T: Real> {
    /// The section's direction at the chord's start, on the value
    /// channel: a chord decides its candidate by it.
    pub(crate) dir: Vec3<T::Value>,
    /// What `dir` measures.
    pub(crate) datum: Datum,
}

impl<T: Real> Leave<T> {
    /// The departure at the site of matched half `he`; a half that is
    /// neither is the caller's broken invariant.
    fn from(&self, he: HalfEdgeKey, face: FaceKey) -> Result<Departure<T>, JoinError> {
        self.at
            .iter()
            .find(|(h, _)| *h == he)
            .map(|&(_, dir)| Departure {
                dir,
                datum: self.datum,
            })
            .ok_or(JoinError::SectionInvariant {
                face,
                what: "a chord starts at neither of the halves its departure datum names",
            })
    }
}

/// Whether the chord `p1 → p2` takes the conic's ccw candidate: the one
/// whose tangent at `p1` agrees with `leave`, the section's direction of
/// departure there ([`leaves_as`]).
fn arc_leaving_as<T: Decide>(
    face: FaceKey,
    band: Band,
    conic: &SectionCurve<T>,
    wall: &geom::Surface<T>,
    p1: Point3<T>,
    leave: Departure<T>,
) -> Result<bool, JoinError> {
    let tangent = conic.tangent(conic.param(p1));
    leaves_as(face, band, (tangent, conic.lever()), wall, p1, leave)
}

/// **Whether a curve in the section plane leaves `p1` as `leave` does**,
/// the section's direction of departure there ([`Leave`]), or against it:
/// `curve` is its tangent at `p1`, of any length, and its own extent. The
/// one reading of a section's arc, a chord's candidate's
/// ([`arc_leaving_as`]) and an edge's that would stand in for the chord
/// ([`edge_is_paired_section`]). Decided as `leave · Ĉ′(θ₁)`, per datum:
/// a germ's cosine levered by the curve's extent, on a conic its larger
/// semi-axis and on an oval its own (`ChordJoinRead::ArcLeaveGerm`); the split's sine on the wall's
/// [`geom_brep::curvature_lever_arm`] at `p1`
/// (`ChordJoinRead::ArcLeaveSection`), the lever its conic walk decides the
/// same sine on, so the two cannot disagree outside the band.
///
/// **A split Zero has two readings**, told apart by the datum's own
/// direction against the tangent (`ChordJoinRead::ArcLeaveSectionAligned`: the
/// cosine levered by the curve's extent, as the germ's is). Along the
/// section, the small product is the plane within the band of tangent to
/// the wall at `p1` — the sine small, or the lever short, as near a
/// cone's apex — and the chord refuses the graze. Across it, the datum
/// is not the section's departure at all: `±(n_plane × n_out)` is the
/// section's tangent wherever `p1` lies on the conic, so that is a
/// broken invariant, as is a germ with no component along the section.
///
/// # Errors
///
/// [`JoinError::SectionDepartureGrazes`] where the split's sine reads
/// Zero along the section; [`JoinError::SectionInvariant`] for a
/// datum normal to the section; [`JoinError::Escalated`] in the band.
fn leaves_as<T: Decide>(
    face: FaceKey,
    band: Band,
    (tangent, extent): (Vec3<T>, geom_core::Lever<T>),
    wall: &geom::Surface<T>,
    p1: Point3<T>,
    leave: Departure<T>,
) -> Result<bool, JoinError> {
    let escalated = |diag| JoinError::Escalated { face, diag };
    let off_section = JoinError::SectionInvariant {
        face,
        what: "the section's direction of departure handed to a chord end has no \
               component along the section there",
    };
    // Decided on the value channel, where the departure is.
    let tangent = tangent.map(Real::without_tangent);
    let along = leave.dir.dot(tangent) / tangent.norm();
    let extent = extent.projected();
    let (name, margin) = match leave.datum {
        Datum::Germ => (ChordJoinRead::ArcLeaveGerm, Margin::levered(along, extent)),
        Datum::Section => (
            ChordJoinRead::ArcLeaveSection,
            Margin::levered(along, geom_brep::curvature_lever_arm(wall, p1).projected()),
        ),
    };
    match decide(name, margin, band).map_err(|e| escalated(e.erased()))? {
        Sign::Positive => Ok(true),
        Sign::Negative => Ok(false),
        Sign::Zero => match leave.datum {
            Datum::Section => {
                let cosine = along / leave.dir.norm();
                match decide(
                    ChordJoinRead::ArcLeaveSectionAligned,
                    Margin::levered(cosine, extent),
                    band,
                )
                .map_err(|e| escalated(e.erased()))?
                {
                    Sign::Zero => Err(off_section),
                    Sign::Positive | Sign::Negative => {
                        Err(JoinError::SectionDepartureGrazes { face, band })
                    }
                }
            }
            Datum::Germ => Err(off_section),
        },
    }
}

/// The section the split's chord takes an arc of ([`chord_spec`]).
enum ChordSection<T: Real> {
    /// A closed curve, the arc of it the pairing's departure names.
    Closed(SectionCurve<T>),
    /// A parabola or a hyperbola ([`open_conic_arc`]).
    Open(geom_brep::OpenConicSection<T>),
}

/// A chord's curve as [`chord_spec`] mints it, with how the section
/// table read the plane where it is a section conic
/// ([`section_end_reading`]).
pub(crate) struct SectionChord<T: Real> {
    spec: EdgeCurveSpec<T>,
    ends: Option<SectionEndReading>,
    /// A carried chord's arc, with its evidence of lying on the face.
    arc: Option<CertifiedArc<T>>,
    /// The certificate of the component a carried chord is a piece of, or
    /// of the edge a chord along one copies.
    kept: Option<geom_brep::Kept<T>>,
}

impl<T: Real> SectionChord<T> {
    /// A chord that is no section conic: a ruling, or an edge's copy.
    const fn bare(spec: EdgeCurveSpec<T>) -> Self {
        Self {
            spec,
            ends: None,
            arc: None,
            kept: None,
        }
    }
}

/// **How the section table read the plane a chord on `curve` lies in**:
/// a stood-in circle's reading where the table read the plane square to
/// the wall's axis, the plane's own section otherwise; `None` for an
/// oval, whose carrier has no resolution bound.
fn section_end_reading<T: Real>(curve: &SectionCurve<T>) -> Option<SectionEndReading> {
    let SectionCurve::Conic(conic) = curve else {
        return None;
    };
    Some(if conic.square {
        SectionEndReading::SquareToAxis
    } else {
        SectionEndReading::OnPlane
    })
}

/// **Whether a pin's in-band escalation `cause` is the input's**, on a
/// carrier that resolves the pin to `rho`: `None` where the escalation is
/// no statement about the input (D9 row 1: an enclosure that straddles a
/// boundary, which subdividing may still decide, or a poisoned reading);
/// otherwise whether the carrier resolves the pin to within the `ε/K`
/// share of the band ([`crate::validate::resolved_as`]), past which the
/// miss may be the carrier's own rounding. The one test of a section's
/// pin and of a site read on a stood-in circle
/// (`boolean::join::carried_site_refusal`).
pub(crate) fn input_miss<T: Decide>(
    cause: &Indeterminate,
    rho: T,
    band: Band,
) -> Option<Result<(), geom_core::MarginDiag>> {
    cause
        .in_band()
        .then(|| crate::validate::resolved_as(ChordJoinRead::PinResolution, rho, band))
}

/// **The join's refusal of a section chord on `spec`, between vertices
/// at `at`, dividing `face`, whose minting the gate refused**, read by
/// how the table read the plane (`reading`, `None` for a chord carried
/// from two faces' section, which reads no plane) and against the
/// carrier's own resolution over the edge's span, `ρ`. The input is
/// blamed only for a size the input has.
///
/// - **In band.** Where `ρ` is within the `ε/K` share of the band
///   ([`crate::validate::resolved_as`]), the miss is the input's: an end
///   pin by either reading, a residual off the surfaces only on a
///   stood-in circle, whose plane is the section plane only to within
///   the tilt read Zero ([`JoinError::SectionEndEscalated`], with
///   its lever). A carried chord's end pin is the vertex's own distance
///   from the section ([`JoinError::Escalated`]). A residual on the
///   plane's own section, or a witness missed, has no reading of the
///   input in it, and keeps the gate's refusal. Past that share, the
///   carrier's rounding is more than the band was sized for: a kernel
///   limitation
///   ([`JoinError::SectionUnresolved`]), with no lever.
/// - **Past the band**, an end pin whose miss, moved toward zero by
///   `ρ`, reads Zero is the carrier's rounding: a kernel limitation
///   too. Any other definite miss keeps the gate's refusal.
///
/// An end pin reads `ρ` across the dihedral between the section plane
/// and the divided face at that end, `ρ / sin δ` (`sines`, start and
/// end; [`dihedral_sine`]): the carrier is minted off each surface by its
/// rounding, so it lies that over `sin δ` from their intersection, and at
/// a plane grazing the face the miss a vertex reads is that lever, not
/// the input's. To that it adds the read back's own remainder at the
/// miss ([`geom::Conic::readback_residual`]), which on a needle passes the
/// carrier's rounding.
///
/// **A marched section's fitted carrier has no bound**, and its own miss
/// of the curve at an end is what the crossing angle makes of its miss off
/// each surface. So an end pin on one is read again without it: `off`, how
/// far each end's vertex stands from the curve that the two faces meet in
/// ([`off_the_section`]). In band by itself, the vertex is what missed
/// ([`JoinError::Escalated`], with that distance). Otherwise the fit did,
/// and the gate's refusal stands, as it does where the distance is not
/// read.
///
/// Every other check, any other carrier with no bound, and an escalation
/// that is no statement about the input keep the gate's refusal. An
/// escalation that states nothing of the input is a margin
/// nobody could read, or an enclosure that straddles a boundary, which
/// subdividing may still decide (D9 row 1).
fn section_pin_refusal<T: Decide>(
    reading: Option<SectionEndReading>,
    face: FaceKey,
    (spec, at): (&EdgeCurveSpec<T>, (Point3<T>, Point3<T>)),
    sines: (T, T),
    off: impl FnOnce(Point3<T>) -> Option<T::Value>,
    refusal: EulerOpError,
    band: Band,
) -> JoinError {
    use geom_brep::CertCheck as C;
    let EulerOpError::DescriptionUncertified { error, .. } = &refusal else {
        return refusal.into();
    };
    // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
    let Some(rho) =
        geom_brep::carrier_resolution::resolution(&spec.carrier, spec.param_start, spec.param_end)
    else {
        let vertex = match *error {
            geom_brep::CertifyError::Escalated { check, cause, .. } if cause.in_band() => {
                match check {
                    C::EndpointStart => Some(at.0),
                    C::EndpointEnd => Some(at.1),
                    _ => None,
                }
            }
            _ => None,
        };
        return match vertex
            .and_then(off)
            .map_or(Ok(()), |d| on_the_section(face, d, band))
        {
            Ok(()) => refusal.into(),
            Err(input) => input,
        };
    };
    let tiny = T::from_f64(f64::MIN_POSITIVE);
    // At an end, the carrier's resolution across the dihedral, and the
    // read back's own remainder at the miss it reads.
    let read_at = |check: C| {
        let end = |t: T, vertex: Point3<T>, sine: T| {
            let miss = spec.carrier.eval(t).distance(vertex);
            let residual = spec
                .carrier
                .conic()
                .map_or(T::zero(), |k| k.readback_residual(miss));
            rho / sine.max(tiny) + residual
        };
        match check {
            C::EndpointStart => end(spec.param_start, at.0, sines.0),
            C::EndpointEnd => end(spec.param_end, at.1, sines.1),
            _ => rho,
        }
    };
    match *error {
        geom_brep::CertifyError::Escalated { check, cause, .. } => {
            let typed = match check {
                C::EndpointStart | C::EndpointEnd => Some(match reading {
                    Some(reading) => JoinError::SectionEndEscalated {
                        face,
                        reading,
                        diag: cause,
                    },
                    None => JoinError::Escalated { face, diag: cause },
                }),
                C::SurfaceResidual { .. } | C::WitnessSurfaceResidual { .. } => reading
                    .filter(|&reading| reading == SectionEndReading::SquareToAxis)
                    .map(|reading| JoinError::SectionEndEscalated {
                        face,
                        reading,
                        diag: cause,
                    }),
                C::WitnessMidpoint => None,
                _ => return refusal.into(),
            };
            match (input_miss(&cause, read_at(check), band), typed) {
                (None, _) | (Some(Ok(())), None) => refusal.into(),
                (Some(Err(resolution)), _) => JoinError::SectionUnresolved {
                    face,
                    miss: SectionPinMiss::Undecided {
                        check,
                        diag: cause,
                        resolution,
                    },
                },
                (Some(Ok(())), Some(typed)) => typed,
            }
        }
        geom_brep::CertifyError::ResidualExceeded {
            check: check @ (C::EndpointStart | C::EndpointEnd),
            sample,
            margin,
        } => {
            let (t, vertex) = if check == C::EndpointStart {
                (spec.param_start, at.0)
            } else {
                (spec.param_end, at.1)
            };
            let inward = (spec.carrier.eval(t).distance(vertex) - read_at(check)).max(T::zero());
            match decide(ChordJoinRead::PinWithin, Margin::of(inward), band) {
                Ok(Sign::Zero) => JoinError::SectionUnresolved {
                    face,
                    miss: SectionPinMiss::Past {
                        check,
                        sample,
                        margin,
                    },
                },
                _ => refusal.into(),
            }
        }
        _ => refusal.into(),
    }
}

/// Whether a vertex `off` the curve that `face` and its partner meet in is
/// decided, on it or off it: undecided, the vertex is the input's.
fn on_the_section<T: Decide>(face: FaceKey, off: T, band: Band) -> Result<(), JoinError> {
    decide(ChordJoinRead::VertexOnSection, Margin::of(off), band).map_err(|diag| {
        JoinError::Escalated {
            face,
            diag: diag.erased(),
        }
    })?;
    Ok(())
}

/// **How far `p` stands from the curve that two surfaces meet in**, in
/// metres: its distance from the line that their tangent planes at `p`'s
/// feet meet in. That line stands for the curve here because `p` is within
/// the band's reach of both: over so short a way the curve leaves the line
/// by the surfaces' bend times that way squared, over the sine they cross
/// at. `None` where a foot is not read, or where the two are parallel and
/// meet in no line. A dual's tangent is dropped: the distance says whose a
/// miss is, and no value is read off it.
fn off_the_section<T: Decide + crate::props::AtRestPolicy>(
    pair: &[geom::Surface<T>; 2],
    p: Point3<T>,
    band: Band,
) -> Option<T::Value> {
    use geom_brep::NurbsLaneOf as _;
    let at = p.map(Real::without_tangent);
    // The way from a surface to `p`, along its unit normal there.
    let off = |s: &geom::Surface<T>| -> Option<(T::Value, Vec3<T::Value>)> {
        let Some(chart) = s.spline_chart() else {
            let s = s.value_view();
            let n = geom_brep::implicit_gradient(&s, at).normalize();
            return Some((geom_brep::implicit_residual(&s, at), n));
        };
        let foot = T::nurbs_lane()?.surface_foot(chart, p, band).ok()?;
        let foot = foot.iterate();
        let jet = chart.value_view().ders_at(foot.u, foot.v);
        let n = jet.du.cross(jet.dv).normalize();
        Some(((at - foot.foot.map(Real::without_tangent)).dot(n), n))
    };
    let ((d, n), (e, m)) = (off(&pair[0])?, off(&pair[1])?);
    let (cos, sine) = (n.dot(m), n.cross(m).norm());
    // The shortest way off that crosses both: `d` along `n`, `e` along `m`.
    let way = n * (d - e * cos) + m * (e - d * cos);
    let off = way.norm() / sine.powi(2);
    geom_core::is_finite_length(off).then_some(off)
}

/// **The sine of the dihedral between a section conic's plane and the
/// divided face's surface at `p`**, `|n̂ × ĝ|` with `n̂` the carrier's axis
/// and `ĝ` the surface's unit gradient there: `1` where the face is a
/// plane or the carrier no conic, whose section the face does not
/// condition.
fn dihedral_sine<T: Decide>(
    carrier: &geom::Curve3<T>,
    surface: Option<&geom::Surface<T>>,
    p: Point3<T>,
) -> T {
    match (carrier.conic(), surface) {
        (Some(k), Some(s)) if !matches!(s, geom::Surface::Plane { .. }) => {
            let g = geom_brep::implicit_gradient(s, p);
            let n = k.axis();
            n.normalize().cross(g.normalize()).norm()
        }
        _ => T::one(),
    }
}

/// The chord spec for dividing `face` between vertices `u1 → u2`
/// (the mef/mekr `he_plus` direction): `None` for planar faces and
/// for ruling sections (the straight chord IS the honest carrier —
/// the M3 lane, bit-identical), `Some(spec)` with the C5 conic arc
/// for a curved face's closed section, and the exact arc of the branch
/// ([`open_conic_arc`]) for a cone's parabola or hyperbola.
///
/// The conic lane (M5 PR 5):
///
/// 1. Classify (plane × wall surface) through THE table
///    ([`section_case`]) — trileans before any rung; a conic proceeds,
///    a ruling falls back to the straight chord, a tangent ruling
///    stores what the must-carry rule over it demands
///    ([`geom_brep::must_carry_over_edge`]: the intrinsic tangency, or
///    an image in the section chart), escalations pass through whole.
/// 2. Orient: of the conic's two arcs from `u1` to `u2`, take the one
///    leaving `u1` along `leave`, the section's direction of departure
///    there as the lane that paired the chord's ends decided it
///    ([`Leave`], [`arc_leaving_as`]). Which arc lies in the face is the
///    pairing's answer; the chord does not ask the face again. An
///    open conic has one arc between two points, and reads no `leave`:
///    a chord on it from a vertex to itself or to a copy of its site is
///    an arc of no length, which the mint refuses
///    ([`JoinError::OpenConicChord`]). On a closed conic, a
///    chord from a vertex to itself or to a copy of its site
///    ([`same_site`]) is the whole conic, run the same way; on
///    a ruling section, and in the plane × plane and along-edge lanes,
///    a self-loop stays a lone site (`None`, a self-loop with no carrier). A
///    self-loop along a closed edge never reaches here: it copies the
///    edge ([`closed_edge_spec`]).
/// 3. Describe as `Intersection { wall, aux plane, witness }` with the
///    witness minted at the carrier's mid-parameter (the witness
///    contract) — certification then pins endpoints, residuals, and
///    transversality through the ordinary gate.
#[allow(clippy::too_many_arguments)] // one internal lane, each argument a named duty
fn chord_spec<T: geom_brep::ScalarLanes>(
    body: &mut Body<T>,
    band: Band,
    lane: JoinLane<'_, T>,
    face: FaceKey,
    u1: VertexKey,
    u2: VertexKey,
    leave: Departure<T>,
) -> Result<Option<SectionChord<T>>, JoinError> {
    // A self-loop chord that copies no closed edge is a lone site
    // (module docs) in the lanes that section no conic.
    if u1 == u2 && matches!(lane, JoinLane::Planar | JoinLane::AlongEdge) {
        return Ok(None);
    }
    body.get_vertex(u1)
        .ok_or(JoinError::Corrupt(Unresolved::Record(EntityId::Vertex(u1))))?;
    let view = body.face(face).ok_or_else(|| corrupt_face(face))?;
    let wall_key = view.record().surface;
    // The surface is a link of the face the join divides, mid-operation
    // ([`crate::live::OPERATORS_KEEP_LINKS`]): a torn one is not curved.
    if let geom::Surface::Plane { .. } = view.expect_described() {
        // The boolean's planar-side chord of a curved germ pair
        // takes its own lane (M5 PR 9); every other lane keeps
        // the straight chord BIT-IDENTICALLY.
        return match lane {
            JoinLane::BoolPlanar {
                wall,
                window,
                partner_key,
            } => bool_planar_chord_spec(
                body,
                band,
                face,
                wall_key,
                (&wall, window.as_ref()),
                partner_key,
                u1,
                u2,
                leave,
            ),
            JoinLane::Planar | JoinLane::Split(..) => Ok(None),
            // A plane against a spline wall: its chord is an arc of the
            // carried component, as the wall's is.
            JoinLane::Carried(ctx) => {
                carried_chord_spec(body, band, face, ctx, (u1, u2), leave).map(Some)
            }
            JoinLane::AlongEdge => Err(JoinError::SectionInvariant {
                face,
                what: "a chord along an edge asked for a section: it copies the edge",
            }),
        };
    }
    let (ctx, source) = match lane {
        JoinLane::Split(ctx, source) => (ctx, source),
        JoinLane::Carried(ctx) => {
            return carried_chord_spec(body, band, face, ctx, (u1, u2), leave).map(Some);
        }
        JoinLane::Planar | JoinLane::BoolPlanar { .. } | JoinLane::AlongEdge => {
            return Err(JoinError::SectionInvariant {
                face,
                what: "curved section chord outside the split/wall lane (the plane×plane lane \
                       divides only planar faces)",
            });
        }
    };
    let section = match source {
        SectionSource::OfWall(wall) => Some(wall.section(face)?.clone()),
        SectionSource::OfChord => wall_section(body, band, ctx.origin, ctx.normal, face, u1)?,
    };
    let Some(WallSection { wall, case }) = section else {
        return Err(JoinError::SectionInvariant {
            face,
            what: "a face read planar by its key reads curved by its section",
        });
    };
    let section = match case {
        // A two-ruling section: the straight chord is the honest carrier.
        SectionCase::Straight(_) => return Ok(None),
        // The tangent ruling stores what the must-carry rule over it
        // demands, and is pushed through the ordinary certification
        // gate by the mef/mekr caller. No arc-side rule applies: a line
        // has no complementary candidate.
        SectionCase::Tangent(line) => {
            let Some(ruling) = line.as_line() else {
                return Err(JoinError::SectionInvariant {
                    face,
                    what: "tangent classification carried a non-line",
                });
            };
            let p1 = body.resolve_vertex_point(u1, Proven);
            let p2 = body.resolve_vertex_point(u2, Proven);
            let (t1, t2) = (ruling.param(p1), ruling.param(p2));
            // The ruling's speed: it meters a parameter span in metres
            // and makes the plane's `u_ref` unit.
            let (ruling_hat, len) = ruling.dir.get().direction_and_length();
            // The spec must run u1 → u2 (the mef `he_plus` direction):
            // whether that is the classified direction or its reverse
            // is a named trilean (metered in metres), never a raw
            // comparison; a zero span is a degenerate chord site.
            let (carrier, s1, s2) = match decide(
                ChordJoinRead::Forward,
                // span-end-gap: exact-rate — the rate is the ruling's exact length, so inf and sup
                // are one reading
                Margin::metered(t2 - t1, InfSpeed::new(len)),
                band,
            )
            .map_err(|diag| JoinError::Escalated {
                face,
                diag: diag.erased(),
            })? {
                Sign::Positive => (line.clone(), t1, t2),
                Sign::Negative => (line.reversed(), T::zero() - t1, T::zero() - t2),
                Sign::Zero => {
                    return Err(JoinError::SectionInvariant {
                        face,
                        what: "tangent section chord endpoints coincide along the ruling",
                    });
                }
            };
            let plane_key = match ctx.plane_key {
                Some(k) => k,
                None => {
                    let k = body.add_plane(geom::Surface::Plane {
                        // The ruling lies in the section plane, square to its
                        // normal by construction: squared about it.
                        frame: geom::Frame::of_motion(
                            &geom_core::RigidMotion::squared_about_stated(
                                ctx.origin, ctx.normal, ruling_hat,
                            ),
                        ),
                    });
                    ctx.plane_key = Some(k);
                    k
                }
            };
            let witness = carrier.mid_point(s1, s2);
            // Jet-determinate ⇒ the intrinsic tangency; under-determined
            // (a sagitta decided Zero over a short ruling, or a carrier
            // outside the tangent certificate's lane) ⇒ the conventional
            // pair, as `describe_section_boundary` restates a smooth
            // section-boundary edge.
            let plane = body.get_surface(plane_key).unwrap_or_else(|_| {
                unreachable!(
                    "{plane_key:?} is the section plane this split minted into the body it is \
                     dividing, and no operator removes a surface a later chord still names"
                )
            });
            // The section face is not minted yet: only the face the
            // ruling divides names its region.
            let rest = crate::rest_locus([wall_key, plane_key]);
            let description = geom_brep::must_carry_description(
                geom_brep::SmoothJoin {
                    surfaces: [(wall_key, &wall), (plane_key, plane)],
                    carrier: &carrier,
                    interval: (s1, s2),
                    // The section face is not minted yet, so the wedge
                    // reads the face the ruling divides.
                    reach: crate::wedge_reach(body, [face; 2], &carrier, (s1, s2), band).bounds(),
                    witness,
                },
                band,
                |escalation: geom_brep::MustCarryEscalation| {
                    let diag = escalation.diag();
                    match escalation.rung() {
                        geom_brep::MustCarryRung::Bend => {
                            JoinError::TangentChordBendEscalated { face, diag }
                        }
                        geom_brep::MustCarryRung::Arm | geom_brep::MustCarryRung::Wedge => {
                            JoinError::TangentChordEscalated { face, diag }
                        }
                        geom_brep::MustCarryRung::Span => JoinError::TangentChordUnspanned {
                            face,
                            diag,
                            spent: escalation.ran_out(),
                        },
                    }
                },
                |mixed| JoinError::TangentChordRefuted { face, mixed },
            )?
            .spec(rest);
            return Ok(Some(SectionChord::bare(EdgeCurveSpec {
                description,
                carrier,
                param_start: s1,
                param_end: s2,
            })));
        }
        SectionCase::Conic(c) => ChordSection::Closed(SectionCurve::Conic(c)),
        SectionCase::Loops { loops, split } => ChordSection::Closed(section_loop(
            face,
            loops,
            split,
            [
                body.resolve_vertex_point(u1, Proven),
                body.resolve_vertex_point(u2, Proven),
            ],
            band,
        )?),
        SectionCase::Open(section) => ChordSection::Open(section),
    };
    let p1 = body.resolve_vertex_point(u1, Proven);
    let (in_plane, ends, (carrier, t_start, t_end)) = match section {
        ChordSection::Closed(conic) => {
            let ccw = arc_leaving_as(face, band, &conic, &wall, p1, leave)?;
            let (in_plane, ends) = (conic.in_plane(), section_end_reading(&conic));
            let far = far_end(body, face, (u1, u2))?;
            (in_plane, ends, chord_arc(conic, face, p1, far, ccw)?)
        }
        ChordSection::Open(section) => {
            let p2 = body.resolve_vertex_point(u2, Proven);
            let arc = open_conic_arc(&section, face, (p1, p2), band)?;
            (section.in_plane(), None, arc)
        }
    };
    // The aux plane surface (honest u_ref: a direction in the section
    // plane, ⊥ normal by construction), minted once per split.
    let plane_key = match ctx.plane_key {
        Some(k) => k,
        None => {
            let k = body.add_plane(geom::Surface::Plane {
                frame: geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                    ctx.origin, ctx.normal, in_plane,
                )),
            });
            ctx.plane_key = Some(k);
            k
        }
    };
    let witness = carrier.mid_point(t_start, t_end);
    Ok(Some(SectionChord {
        spec: EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(wall_key, plane_key),
                selector: geom_brep::CurveSelector::Witness(witness),
            },
            carrier,
            param_start: t_start,
            param_end: t_end,
        },
        ends,
        arc: None,
        kept: None,
    }))
}

/// **The plane through a cone face's apex against the cone**, read as the
/// C5 table's cone arm reads it for a chord ([`wall_section`]): the same
/// lane, `geom_brep::plane_cone_section`, at the same reach of the face
/// at `at`, its classification handed back whole. The vertex–vertex
/// pair search reads where a plane meets a fan of the cone's rulings by
/// it (`boolean::fan`), and a plane touching the cone at the apex alone
/// is no chord's case but a meeting there alone, which the chord reading
/// refuses as its invariant.
///
/// # Errors
///
/// [`JoinError::SectionInvariant`] for a face that is not a cone;
/// the face's reach's refusals; the lane's ([`JoinError::Escalated`]
/// on an escalation).
pub(crate) fn cone_apex_plane_section<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
    (origin, normal): (Point3<T>, UnitVec3<T>),
    face: FaceKey,
    at: VertexKey,
) -> Result<geom_brep::PlaneConeSection<T>, JoinError> {
    let wall = body
        .face(face)
        .map(|f| f.expect_described().clone())
        .ok_or_else(|| corrupt_face(face))?;
    let SectionReach::Cone(reach) = section_reach(body, at, face, (&wall, None), band)? else {
        return Err(JoinError::SectionInvariant {
            face,
            what: "a cone apex's plane section read on a face that is not a cone",
        });
    };
    let plane_s = geom_brep::PlaneSite::new(origin, normal);
    geom_brep::plane_cone_section(&plane_s, &wall, &reach, band).map_err(|e| match e {
        geom_brep::SectionError::Escalated(margin) => JoinError::Escalated {
            face,
            diag: margin.reading(),
        },
        other => JoinError::Section {
            face,
            source: other,
        },
    })
}

/// What a plane cuts a curved face in: the face's wall surface
/// and THE C5 table's verdict for the pair. `None` for a planar face;
/// a kind the split's gate refuses is refused typed. `at` is a vertex
/// of the face, the base of the extent the table levers its verdicts
/// by.
///
/// It reads one face, over that face's cover ([`section_reach`]): for a
/// site of the face, and for a Boolean's chord. The split's chords and the
/// pairing of its crossings read [`CutWall::section`] instead, one
/// for all the faces of the wall.
///
/// # Errors
///
/// [`JoinError::SectionUnarmed`] for a kind no section arm
/// reads; the table's refusals ([`section_case`]).
pub(crate) fn wall_section<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
    origin: Point3<T>,
    normal: UnitVec3<T>,
    face: FaceKey,
    at: VertexKey,
) -> Result<Option<WallSection<T>>, JoinError> {
    let wall = body
        .face(face)
        .map(|f| f.expect_described())
        .cloned()
        .ok_or_else(|| corrupt_face(face))?;
    if let geom::Surface::Plane { .. } = wall {
        return Ok(None);
    }
    armed(&wall, face)?;
    let plane_s = geom_brep::PlaneSite::new(origin, normal);
    let case = plane_wall_case(
        face,
        band,
        &plane_s,
        &wall,
        section_reach(body, at, face, (&wall, None), band)?,
    )?;
    Ok(Some(WallSection { wall, case }))
}

/// **The section ruling inside a sub-sector at a cone's apex**: of the
/// rulings the plane through `origin` along `normal` cuts `face`, a cone
/// at its apex `at`, in ([`wall_section`]: a line pair, or one line where
/// the plane is tangent), each turned onto the face's nappe, the one
/// strictly inside the sub-sector the face's sweep turns through from the
/// ruling along `from` to the one along `to`, which the walk read with the
/// plane's side turning across it. Which one is read as its turn from
/// each bound into the sweep ([`ConeApex::turn`](crate::sector_face::ConeApex::turn)), levered at the
/// sub-sector's `arm` (`ChordJoinRead::GermApex`).
///
/// The one trace both lanes read a germ at an apex by: the split's
/// section germ and the Boolean's pierce germ.
///
/// # Errors
///
/// [`ApexRulingFault`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn apex_section_ruling<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
    (origin, normal): (Point3<T>, UnitVec3<T>),
    (face, at): (FaceKey, VertexKey),
    apex: &crate::sector_face::ConeApex<T>,
    (from, to): (Vec3<T>, Vec3<T>),
    arm: geom_core::Lever<T>,
) -> Result<Vec3<T>, ApexRulingFault> {
    let lines = match wall_section(body, band, origin, normal, face, at) {
        Ok(Some(WallSection {
            case: SectionCase::Straight([l1, l2]),
            ..
        })) => vec![l1, l2],
        Ok(Some(WallSection {
            case: SectionCase::Tangent(l),
            ..
        })) => vec![l.curve().clone()],
        Err(JoinError::Escalated { diag, .. }) => {
            return Err(ApexRulingFault::Escalated(diag));
        }
        Err(section) => {
            return Err(ApexRulingFault::Disagrees(ApexSectionReading::Refused(
                Box::new(section),
            )));
        }
        Ok(Some(WallSection {
            case: SectionCase::Conic(_),
            ..
        })) => {
            return Err(ApexRulingFault::Disagrees(
                ApexSectionReading::clear_of_apex(false),
            ));
        }
        Ok(Some(WallSection {
            case: SectionCase::Open(_),
            ..
        })) => {
            return Err(ApexRulingFault::Disagrees(
                ApexSectionReading::clear_of_apex(true),
            ));
        }
        Ok(_) => unreachable!(
            "{face:?} carries a cone, whose section table reads a conic, a line pair or a \
             tangent line"
        ),
    };
    let mut inside = None;
    for line in lines {
        let Some(geom::Line { dir, .. }) = line.as_line() else {
            unreachable!("{face:?}: a cone's section ruling through its apex is a line")
        };
        let z = apex.onto_nappe_of(dir.get(), to);
        let into = apex.turn(from, z).min(apex.turn(z, to));
        // question-mark: not-a-search — both rulings are read: exactly one may lie inside.
        match decide(ChordJoinRead::GermApex, Margin::levered(into, arm), band)
            .map_err(|e| ApexRulingFault::Escalated(e.erased()))?
        {
            Sign::Positive if inside.is_none() => inside = Some(z),
            Sign::Positive => {
                return Err(ApexRulingFault::Disagrees(
                    ApexSectionReading::BothRulingsInside,
                ));
            }
            Sign::Zero | Sign::Negative => {}
        }
    }
    inside.ok_or(ApexRulingFault::Disagrees(
        ApexSectionReading::NoRulingInside,
    ))
}

/// How the section table's reading of a plane against a cone disagrees
/// with the walk, which read the plane crossing one of the cone's
/// sub-sectors at its apex: the split's
/// ([`crate::SplitReduceError::ApexSection`]) and the Boolean's pierce
/// ([`crate::BooleanError::ApexSection`]) one vocabulary and one
/// rating, a typed disagreement.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// A Rust caller can already name and match it — `pncad` re-exports
/// `topo` whole — and each refusal's sentence names the disagreement and
/// states its own recourse: move the face so it passes clear of the
/// cone's tip, or through it clearly across the cone. Every arm is the
/// section table and the walk disagreeing, a kernel limit no caller
/// steers by arm.
///
/// **The falsifier is a caller that acts on the arm by itself**: a
/// driver that nudges a part one way on `ClosedOffApex` and another on
/// `NoRulingInside`. Then carry it and delete this paragraph and the
/// disposition row with it.
#[derive(Debug, Clone)]
pub enum ApexSectionReading {
    /// The table reads the plane's section of the cone as a closed
    /// conic, standing off the apex.
    ClosedOffApex,
    /// The table reads the plane's section of the cone as an open conic
    /// (a parabola or a hyperbola), standing off the apex: the walk read
    /// the plane through it.
    OpenOffApex,
    /// The table refused the pair.
    Refused(Box<JoinError>),
    /// The table's section rulings through the apex: none of them lies
    /// inside the sub-sector the walk read the plane crossing.
    NoRulingInside,
    /// Both of the table's section rulings lie inside one sub-sector,
    /// across which the walk read the plane's side monotone.
    BothRulingsInside,
}

impl ApexSectionReading {
    /// **The table reads the plane's section of the cone as a conic clear
    /// of the apex**, which the walk read the plane through: one
    /// disagreement, open ([`Self::OpenOffApex`]) or closed
    /// ([`Self::ClosedOffApex`]), and its one home.
    #[must_use]
    pub const fn clear_of_apex(open: bool) -> Self {
        if open {
            Self::OpenOffApex
        } else {
            Self::ClosedOffApex
        }
    }

    /// **What this reading is to a ladder** (the Boolean's vertex-on-face
    /// climb reads it, [`crate::BooleanError::ApexSection`]): the table and
    /// the walk disagreeing on one apex is a kernel fault, and the table's
    /// own refusal stands as it does ([`JoinError::refusal`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a disagreement, and the table
    /// refusal's own aborts.
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        match self {
            Self::Refused(section) => section.refusal(),
            Self::ClosedOffApex
            | Self::OpenOffApex
            | Self::NoRulingInside
            | Self::BothRulingsInside => Err(geom_core::ladder::Aborts),
        }
    }

    /// The disagreement in words, completing "a plane passes through the
    /// tip of a cone, and …": the one wording the split's and the
    /// Boolean's refusals both read.
    pub(crate) fn what(&self) -> &'static str {
        match self {
            Self::ClosedOffApex => {
                "the section it cuts in the cone reads as a closed curve clear of the tip"
            }
            Self::OpenOffApex => {
                "the section it cuts in the cone reads as an open curve clear of the tip"
            }
            Self::Refused(_) => "the section it cuts in the cone does not read there",
            Self::NoRulingInside => {
                "no line of the section it cuts in the cone leaves the tip where the plane \
                 crosses the cone there"
            }
            Self::BothRulingsInside => {
                "both lines of the section it cuts in the cone leave the tip where the plane \
                 crosses the cone once there"
            }
        }
    }
}

/// Why [`apex_section_ruling`] names no ruling: an escalation, or the
/// table disagreeing with the walk, in the one vocabulary both lanes
/// refuse it by ([`ApexSectionReading`]; the split's
/// [`crate::SplitReduceError::ApexSection`], the Boolean's
/// [`crate::BooleanError::ApexSection`]).
#[derive(Debug)]
pub(crate) enum ApexRulingFault {
    /// The table or the turn escalated.
    Escalated(Indeterminate),
    /// The table disagrees with the walk on the apex.
    Disagrees(ApexSectionReading),
}

/// **One curved wall as a plane split cuts it**: a surface, and what the plane
/// cuts it in, chosen once over every face on it that the plane crosses, and
/// held (`[one-way.region]`). A face takes its part of that and does not choose
/// again.
///
/// Two faces on one surface meet along a seam, and the plane cuts one curve
/// in both. Read once, that curve is one statement
/// ([`geom_brep::StatedCurve`]), so two arcs of it that meet on the seam are
/// pieces of one curve at every scalar.
///
/// **It is held from one crossing**, the vertex of least key among those the
/// plane meets the wall's faces at: a fact of the body, the same at every
/// member of a box, which no walk of the faces picks. It is a vertex and not
/// the middle of the faces' window, since a conic is held on its arc level
/// with that point ([`geom_brep::Reach::foot_on`]), and a middle, half of a
/// least and a greatest, moves with every end that a box moves.
///
/// *Not yet*: a plane that runs nearly along a wall's rulings can be refused
/// (`crates/geom-brep/README.md` C12, its splitting clause).
pub(crate) struct CutWall<T: Real> {
    surface: geom::Surface<T>,
    /// The split's plane, a point on it and its normal.
    plane: (Point3<T>, UnitVec3<T>),
    band: Band,
    /// Measured before the join divides a face ([`wall_reach`]).
    reach: Result<SectionReach<T>, JoinError>,
    /// The choice, or its refusal, which names the face that asked first.
    section: core::cell::OnceCell<Result<WallSection<T>, JoinError>>,
}

impl<T: geom_brep::ScalarLanes> CutWall<T> {
    /// The wall `surface` with every one of `faces` on it that `plane`, a
    /// point and a normal, crosses, read from the crossing `at`.
    pub(crate) fn of(
        body: &Body<T>,
        surface: &geom::Surface<T>,
        plane: (Point3<T>, UnitVec3<T>),
        (faces, at): (&[FaceKey], VertexKey),
        band: Band,
    ) -> Self {
        Self {
            surface: surface.clone(),
            plane,
            band,
            reach: wall_reach(body, surface, (faces, at), band),
            section: core::cell::OnceCell::new(),
        }
    }
}

impl<T: Decide> CutWall<T> {
    /// The point that a cylinder's wall is read from.
    #[cfg(test)]
    pub(crate) fn read_from(&self) -> Point3<T> {
        match &self.reach {
            Ok(SectionReach::Cylinder(reach)) => reach.at,
            other => unreachable!("a cylinder's cover reads: {other:?}"),
        }
    }

    /// What the plane cuts this wall in: chosen on the first ask, by `face`,
    /// and held after.
    ///
    /// # Errors
    ///
    /// [`JoinError::SectionUnarmed`] for a kind no section arm reads; the
    /// refusal of the wall's reach; the table's ([`section_case`]).
    pub(crate) fn section(&self, face: FaceKey) -> Result<&WallSection<T>, JoinError> {
        let choose = || {
            armed(&self.surface, face)?;
            let plane = geom_brep::PlaneSite::new(self.plane.0, self.plane.1);
            let reach = self.reach.clone()?;
            let case = plane_wall_case(face, self.band, &plane, &self.surface, reach)?;
            let wall = self.surface.clone();
            Ok(WallSection { wall, case })
        };
        self.section
            .get_or_init(choose)
            .as_ref()
            .map_err(Clone::clone)
    }
}

/// **The reach a wall's section is chosen at** ([`CutWall`]): what
/// [`section_reach`] reads of one face, of the hull of `faces`, from the
/// vertex `at`.
///
/// # Errors
///
/// [`uncovered`], naming the face.
fn wall_reach<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    surface: &geom::Surface<T>,
    (faces, at): (&[FaceKey], VertexKey),
    band: Band,
) -> Result<SectionReach<T>, JoinError> {
    let hull = || {
        let mut covers = faces.iter().map(|&face| {
            // cover-reader: two-sided — the section table's plane-cylinder and plane-cone arms read the wall's reach as the pose's lever, read on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner, a shorter one reads a decided tilt in band
            crate::cover::face_cover(body, face, band).map_err(|_| uncovered(face))
        });
        let first = covers
            .next()
            .unwrap_or_else(|| unreachable!("a cut wall has a face the plane crosses"))?;
        covers.try_fold(first, |all, cover| Ok(all.hull(cover?)))
    };
    reach_over(hull, body.resolve_vertex_point(at, Proven), (surface, None))
}

/// Whether the section table has an arm for a plane against `wall`.
///
/// # Errors
///
/// [`JoinError::SectionUnarmed`], naming `face`, where it has none.
fn armed<T: Real>(wall: &geom::Surface<T>, face: FaceKey) -> Result<(), JoinError> {
    match wall {
        geom::Surface::Cylinder { .. }
        | geom::Surface::EllipticCylinder { .. }
        | geom::Surface::Sphere { .. }
        | geom::Surface::Spheroid { .. }
        | geom::Surface::Cone(_)
        | geom::Surface::Torus { .. } => Ok(()),
        _ => Err(JoinError::SectionUnarmed {
            face,
            divided: wall.kind(),
            wall: wall.kind(),
        }),
    }
}

/// What the plane cuts a curved wall in ([`wall_section`],
/// [`CutWall::section`]).
#[derive(Clone)]
pub(crate) struct WallSection<T: Real> {
    /// The face's wall surface.
    pub(crate) wall: geom::Surface<T>,
    /// What the table made of the plane against it.
    pub(crate) case: SectionCase<T>,
}

/// The boolean PLANAR-side chord of a curved germ pair (M5 PR 9): the
/// divided face IS the germ plane, and the section conic comes from the
/// C5 table against the partner wall (by value, from the other
/// operand). The arc is the one the germ's direction names
/// ([`arc_leaving_as`]), the same datum the wall side's chord reads, so
/// both operands' chords of one polygon side are one geometric arc —
/// which is what keeps the zip's seams antiparallel-congruent.
#[allow(clippy::too_many_arguments)]
fn bool_planar_chord_spec<T: geom_brep::ScalarLanes>(
    body: &mut Body<T>,
    band: Band,
    face: FaceKey,
    plane_key: SurfaceKey,
    (wall, partner_window): (&geom::Surface<T>, Option<&geom::cover::Cover<T>>),
    partner_key: &mut Option<SurfaceKey>,
    u1: VertexKey,
    u2: VertexKey,
    leave: Departure<T>,
) -> Result<Option<SectionChord<T>>, JoinError> {
    // The divided face is the plane (this is the planar side's lane),
    // and the arm holds the curved analytic walls: on one of those the
    // wall's copy in this body is a plain slot.
    let wall_slot = match wall {
        geom::Surface::Cylinder { .. }
        | geom::Surface::EllipticCylinder { .. }
        | geom::Surface::Sphere { .. }
        | geom::Surface::Spheroid { .. }
        | geom::Surface::Cone(_)
        | geom::Surface::Torus { .. } => crate::SurfaceSlot::plain(wall.clone()).ok(),
        geom::Surface::Plane { .. }
        | geom::Surface::Spindle { .. }
        | geom::Surface::Nurbs(_)
        | geom::Surface::Approx(_) => None,
    }
    .ok_or(JoinError::SectionUnarmed {
        face,
        divided: geom::SurfaceKind::Plane,
        wall: wall.kind(),
    })?;
    let plane_s = match body.get_surface(plane_key) {
        Ok(plane_s @ geom::Surface::Plane { .. }) => plane_s.clone(),
        // The two failures are different things and are typed apart: a
        // key that does not resolve is corruption, a key that resolves
        // to the wrong kind is this lane's invariant. A single `_` arm
        // would have called the first one an invariant.
        Err(crate::SurfaceMiss::Stale) => return Err(corrupt_face(face)),
        Err(crate::SurfaceMiss::Pending) => {
            unreachable!("{plane_key:?} is the section plane this split minted: it is described")
        }
        Ok(_) => {
            return Err(JoinError::SectionInvariant {
                face,
                what: "the section context's auxiliary plane key does not name a plane surface",
            });
        }
    };
    let conic = match section_case(
        face,
        band,
        &plane_s,
        wall,
        section_reach(body, u1, face, (wall, partner_window), band)?,
    )? {
        // A two-ruling section's chords are straight on the plane too.
        SectionCase::Straight(_) => return Ok(None),
        // A tangent germ pair in the boolean join means TOUCHING
        // operands: a germ tangent to a bound of its sector is read in
        // the face across it (`boolean::insert`), so reaching here is a
        // frontier configuration, refused typed. (The split lane mints
        // a chord on the same ruling; that difference is why
        // `section_case` hands the arm back instead of deciding.)
        SectionCase::Tangent(_) => {
            return Err(JoinError::SectionInvariant {
                face,
                what: "tangent plane×wall germ pair in the boolean join — a touching \
                       configuration, the typed frontier of the supported envelope",
            });
        }
        SectionCase::Conic(c) => SectionCurve::Conic(c),
        // An open conic is the section value's, and its germs ride its
        // carried component.
        SectionCase::Open(_) => {
            return Err(JoinError::SectionInvariant {
                face,
                what: "a cone's open conic reached the boolean's planar chord, whose germs ride \
                       the carried section",
            });
        }
        SectionCase::Loops { loops, split } => section_loop(
            face,
            loops,
            split,
            [
                body.resolve_vertex_point(u1, Proven),
                body.resolve_vertex_point(u2, Proven),
            ],
            band,
        )?,
    };
    let p1 = body.resolve_vertex_point(u1, Proven);
    let ccw = arc_leaving_as(face, band, &conic, wall, p1, leave)?;
    let ends = section_end_reading(&conic);
    let (carrier, t_start, t_end) =
        chord_arc(conic, face, p1, far_end(body, face, (u1, u2))?, ccw)?;
    // The aux WALL surface in this body (honest full copy of the
    // mate's wall; minted once per germ wall face, caller-cached).
    let wall_aux = match *partner_key {
        Some(k) => k,
        None => {
            let k = body.add_slot(wall_slot);
            *partner_key = Some(k);
            k
        }
    };
    let witness = carrier.mid_point(t_start, t_end);
    Ok(Some(SectionChord {
        spec: EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(plane_key, wall_aux),
                selector: geom_brep::CurveSelector::Witness(witness),
            },
            carrier,
            param_start: t_start,
            param_end: t_end,
        },
        ends,
        arc: None,
        kept: None,
    }))
}

/// The ray a site at node `n` is read leaving or arriving along, where
/// one is named, by its line and sense
/// ([`geom_brep::CarriedComponent::place_leaving`]).
type NodeRayOf<'r, T> = &'r dyn Fn(
    usize,
    &geom_brep::SectionNode<T>,
) -> Result<
    Option<(geom_brep::NodeLine, geom_brep::RaySense)>,
    geom_brep::SiteRefusal,
>;

/// The arc of a carried component that a chord takes ([`carried_arc`]), by its
/// ends' parameters on the component's carrier.
struct CarriedArc<T> {
    /// Whether the chord runs as the carrier does.
    up: bool,
    from: T,
    to: T,
}

/// **A seated component of a carried section, as an arc of it is read**
/// ([`carried_arc`]), with what its section holds for that.
#[derive(Clone, Copy)]
pub(crate) struct OnCarried<'a, T: Real> {
    /// The component, seated.
    pub(crate) component: &'a geom_brep::CarriedComponent<T>,
    /// As [`CarriedCtx::nodes`].
    pub(crate) nodes: &'a [geom_brep::SectionNode<T>],
    /// As [`CarriedCtx::joints`].
    pub(crate) joints: &'a geom_brep::EndJoints<T>,
    /// As [`CarriedCtx::lever`].
    pub(crate) lever: geom_core::Lever<T>,
}

/// **The arc of the seated component `on` from the site at `p1` to the one at
/// `p2`**, leaving `p1` as `leave` says: what [`carried_chord_spec`] mints a
/// chord on, and what a segment not yet joined is read on ([`point_inside`]).
fn carried_arc<T: geom::StoresFoot>(
    face: FaceKey,
    band: Band,
    on: OnCarried<'_, T>,
    (p1, p2): (Point3<T>, Point3<T>),
    leave: Departure<T>,
) -> Result<CarriedArc<T>, JoinError> {
    let invariant = |what| JoinError::SectionInvariant { face, what };
    let escalated = |diag| JoinError::Escalated { face, diag };
    let OnCarried {
        component,
        nodes,
        joints,
        lever,
    } = on;
    let carrier = component.carrier();
    let (lo, hi) = component.span();
    // A closed form's parameter is an angle: a foot on a closed one is
    // read in the turn its seat starts, `[lo, hi)`, as an open arc's is
    // read in the turn its span starts (`CarriedComponent::reads`). That
    // no chord on a closed loop crosses the seat rests on the seat being
    // one of the loop's sites, the least foot of any (`boolean::join`'s
    // `carried_seats`), not on anything read here: the forward reading
    // below refuses a chord that would cross it.
    let turn = carrier.period().filter(|_| component.closed());
    // Whether a site's place is the seat's: the travel between them, the
    // shorter way round, metered by the carrier's speed at the seat. It is
    // read between two places on the carrier, and not from the site's
    // point, which can stand off its own foot by up to the component's pad.
    // A point past the band from its foot is refused at the edge's
    // description, whose certificate checks each end
    // (`geom_brep::CertCheck::EndpointEnd`).
    let seat_speed = carrier.deriv(lo).norm();
    let at_seat = |place: &geom_brep::ArcPlace<T>| -> Result<bool, JoinError> {
        match *place {
            geom_brep::ArcPlace::At(t) if component.closed() => {
                let travel = Margin::metered((t - lo).min(hi - t), InfSpeed::new(seat_speed));
                Ok(decide(ChordJoinRead::CarriedAtSeat, travel, band)
                    .map_err(|e| escalated(e.erased()))?
                    == Sign::Zero)
            }
            _ => Ok(false),
        }
    };
    // How the ends of an open component joined to an arc stand to `p`.
    let at_joint = |p: Point3<T>| -> Result<geom_brep::EndsAt, JoinError> {
        let at = joints.at(p, band);
        at.map_err(|refused| (face, refused).into())
    };
    // The section's reading of a site, asked of this component: at a
    // node, its arc's end there, which fixes the way it leaves; off every
    // node, its foot.
    let place =
        |p: Point3<T>, ray: NodeRayOf<'_, T>| -> Result<geom_brep::ArcPlace<T>, JoinError> {
            match component.place_leaving(nodes, p, ray, band) {
                Ok(geom_brep::ArcPlace::At(t)) => Ok(geom_brep::ArcPlace::At(match turn {
                    Some(turn) => turn.at_or_above(t, lo),
                    None => t,
                })),
                Ok(end) => Ok(end),
                Err(refused) => Err((face, refused).into()),
            }
        };
    if leave.datum != Datum::Germ {
        return Err(invariant(
            "a carried chord's departure is not a germ's direction",
        ));
    }
    // At a node the chord leaves from the arc's end it leaves along,
    // which an arc with both ends there names by its ray.
    let leaving = |n: usize, node: &geom_brep::SectionNode<T>| match component.shape {
        geom_brep::ComponentShape::Open { ends } if ends.nodes.nodes() == [Some(n); 2] => Ok(node
            .ray_running(leave.dir, lever.projected(), band)?
            .map(|j| geom_brep::SectionNode::<T>::RAYS[j])),
        _ => Ok(None),
    };
    // Which way the chord leaves along the component, by its tangent at `t`.
    let leaves_up = |t: T| -> Result<bool, JoinError> {
        let tangent = carrier.deriv(t).map(Real::without_tangent);
        let along = leave.dir.dot(tangent) / tangent.norm();
        match decide(
            ChordJoinRead::CarriedLeave,
            Margin::levered(along, lever.projected()),
            band,
        )
        .map_err(|e| escalated(e.erased()))?
        {
            Sign::Positive => Ok(true),
            Sign::Negative => Ok(false),
            Sign::Zero => Err(invariant(
                "the section's direction of departure handed to a chord end has no \
                 component along the section there",
            )),
        }
    };
    // An arc both of whose ends are one joint is left there by its
    // direction, as a closed one is at its seat: the section runs on
    // through the joint, so its start's tangent is its end's.
    let joints1 = at_joint(p1)?;
    let (seat1, from, at_end) = match (joints1.beside(), joints1.at()) {
        // In the band of a joint the chord leaves from its site's own place
        // on the arc, by the end it leaves the joint from: the direction
        // first, then the foot, as `CarriedSection::left` reads a germ's
        // there, by its own decision of the direction.
        (Some(end), _) => {
            let end = match end {
                geom_brep::SpanEnd::Start => lo,
                geom_brep::SpanEnd::End => hi,
            };
            let up = leaves_up(end)?;
            let t = (joints1.foot(component, p1, up, band)).map_err(|refused| (face, refused))?;
            (false, t, Some(up))
        }
        (None, [true, true]) => (true, lo, None),
        (None, [true, false]) => (false, lo, Some(true)),
        (None, [false, true]) => (false, hi, Some(false)),
        (None, [false, false]) => {
            let left = place(p1, &leaving)?;
            match left {
                geom_brep::ArcPlace::AtEnd { t, end } => {
                    (false, t, Some(end == geom_brep::SpanEnd::Start))
                }
                geom_brep::ArcPlace::At(_) if at_seat(&left)? => (true, lo, None),
                geom_brep::ArcPlace::At(t) => (false, t, None),
            }
        }
    };
    let tangent = carrier.deriv(from);
    let up = match at_end {
        Some(up) => up,
        None => leaves_up(from)?,
    };
    let (start, stop) = if up { (lo, hi) } else { (hi, lo) };
    let t1 = if seat1 { start } else { from };
    // At a node the chord arrives at the arc's end it does not leave
    // from, which an arc with both ends there names by its ray.
    let arriving = |n: usize, _: &geom_brep::SectionNode<T>| {
        let geom_brep::ComponentShape::Open { ends } = component.shape else {
            return Ok(None);
        };
        let far = if up { ends.nodes.end } else { ends.nodes.start };
        Ok(far.filter(|e| e.node == n).map(|e| (e.line, e.sense)))
    };
    // The end the chord arrives at, where a joint stands there, and by it
    // where the site stands in the band of one: its germ there leaves the
    // other way.
    let joints2 = at_joint(p2)?;
    let t2 = if joints2.beside().is_some() {
        (joints2.foot(component, p2, !up, band)).map_err(|refused| (face, refused))?
    } else if joints2.at()[usize::from(up)] {
        stop
    } else {
        let arrived = place(p2, &arriving)?;
        if at_seat(&arrived)? {
            stop
        } else {
            match arrived {
                geom_brep::ArcPlace::AtEnd { t, .. } | geom_brep::ArcPlace::At(t) => t,
            }
        }
    };
    // A site that stands on an end of the line, on one of the two sides of
    // the wall's chart that the line runs between, is that end: a foot is
    // read to rounding, and a rim a rounding short of the wall's corner is
    // meshed as one that stops short of it.
    let line_end = |p: Point3<T>, t: T, end: T| -> Result<T, JoinError> {
        if component.chart_line().is_none() {
            return Ok(t);
        }
        let off = Margin::norm3(p - carrier.eval(end));
        let on = decide(ChordJoinRead::CarriedAtSeat, off, band);
        Ok(match on.map_err(|e| escalated(e.erased()))? {
            Sign::Zero => end,
            Sign::Positive | Sign::Negative => t,
        })
    };
    let (t1, t2) = (line_end(p1, t1, start)?, line_end(p2, t2, stop)?);
    // The travel in parameter, metered by the carrier's speed at the
    // chord's start. Only its sign is consumed, and the margin's sign is
    // the travel's own (the speed is positive): the point speed sets only
    // where the band's edge falls in parameter, so a speed off the
    // carrier's elsewhere can move a travel near zero across the band's
    // edge, a refusal or a chord a band long, and never turns a chord
    // round.
    let forward = if up { t2 - t1 } else { t1 - t2 };
    if decide(
        ChordJoinRead::CarriedForward,
        Margin::metered(forward, InfSpeed::new(tangent.norm())),
        band,
    )
    .map_err(|e| escalated(e.erased()))?
        != Sign::Positive
    {
        return Err(invariant(
            "a carried chord would cross its component's seat",
        ));
    }
    Ok(CarriedArc {
        up,
        from: t1,
        to: t2,
    })
}

/// **Where in a segment its side of a run is read once its middle has said
/// nothing**, as hundredths of its span: one of [`OFF_THE_MIDDLE`]. A segment may
/// touch the run between its ends, and says nothing where it does. A drawn fit is
/// symmetric, so that is its middle: the half of a round plug in a square hole
/// touches a side there. This one can be a touch too, and then says nothing
/// either.
// work-bound: unspendable — no loop: a share of a span, and any point off a touch says one side
const PAST_THE_MIDDLE: u32 = OFF_THE_MIDDLE[1];

/// **What is asked of the segments still to be joined**, in this order
/// ([`InsideAsked::IN_TURN`]): the next only where each point of the one before
/// is decided to be on the run ([`ToCome::OnDivision`]). So where the chords'
/// middles say a side, no other point is read, and none left open can refuse it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum InsideAsked {
    /// The middle of each that is a section of two planes, a chord.
    ChordMiddles,
    /// The middle of each other: of an edge, or of an arc.
    OtherMiddles,
    /// The point of every one at [`PAST_THE_MIDDLE`].
    PastTheMiddle,
}

impl InsideAsked {
    /// Every question, in the order that they are asked in.
    const IN_TURN: [Self; 3] = [Self::ChordMiddles, Self::OtherMiddles, Self::PastTheMiddle];

    /// The parameter that it asks for of a span.
    pub(crate) fn of_span<T: Real>(self, (t0, t1): (T, T)) -> T {
        match self {
            Self::ChordMiddles | Self::OtherMiddles => geom::mid_param(t0, t1),
            Self::PastTheMiddle => T::station(t0, t1, PAST_THE_MIDDLE, 100_u32),
        }
    }

    /// The point that it asks for of a chord.
    pub(crate) fn of_chord<T: Real>(self, (p, q): (Point3<T>, Point3<T>)) -> Point3<T> {
        match self {
            Self::ChordMiddles | Self::OtherMiddles => p.mid(q),
            Self::PastTheMiddle => p + (q - p) * self.of_span((T::zero(), T::one())),
        }
    }
}

/// **A point inside a segment not yet joined that rides a carried component**,
/// where `asked` says on its arc's parameter from the first of its `halves`'
/// sites.
///
/// The arc is read by the door that its own join reads it by ([`carried_arc`]),
/// and read again there, since that join picks the site its curve starts at and
/// the face it is minted in from the body as it is then. It is one arc both
/// times: of one component's carrier, between the same two sites, and of the two
/// arcs between them the one that the germs name. Each reading decides which way
/// the section leaves a site by the germ's direction there, a sign clear of the
/// band, so neither can name the other arc at any member.
///
/// # Errors
///
/// As that door refuses.
pub(crate) fn point_inside<T: geom::StoresFoot>(
    body: &Body<T>,
    band: Band,
    asked: InsideAsked,
    halves: [HalfEdgeKey; 2],
    on: OnCarried<'_, T>,
    leave: Leave<T>,
) -> Result<Point3<T>, JoinError> {
    let face = he_face(body, halves[0])?;
    let site = |he| {
        let half = body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?;
        Ok::<_, JoinError>(body.resolve_vertex_point(half.start, Proven))
    };
    let ends = (site(halves[0])?, site(halves[1])?);
    let leave = leave.from(halves[0], face)?;
    let arc = carried_arc(face, band, on, ends, leave)?;
    Ok(on
        .component
        .carrier()
        .eval(asked.of_span((arc.from, arc.to))))
}

/// **A carried chord** ([`JoinLane::Carried`]): the arc of the
/// component's carrier from `u1`'s site to `u2`'s, the way the section
/// leaves `u1` (`ChordJoinRead::CarriedLeave`, levered at the section's scale),
/// described as the intersection of the divided face's surface and this
/// body's copy of the partner's. A site's parameter is its foot on the
/// carrier, read on it. A closed component is seated at one of its
/// sites (`boolean::section_table`): its carrier runs from that site
/// round to it, so a chord leaving the seat starts at the span's start
/// when it runs forward and at its end when it runs back, one arriving
/// there the other way round, and a one-site loop's chord is the whole
/// loop. No chord straddles the seat: the arc runs forward from its
/// start's parameter to its end's (`ChordJoinRead::CarriedForward`).
///
/// **A chord is the component's whole carrier and the span between its
/// sites**, whatever the carrier's kind, run back where the chord leaves
/// backward ([`geom::Curve3::reversed`], `t ↦ −t`). So the two solids' chords
/// hold one curve, and the edge door reads the component's certificate for
/// each ([`geom_brep::Kept::Component`]). A fitted component's chord also
/// carries its arc with that evidence of lying on both surfaces
/// ([`CertifiedArc::of_section`]), which the ring lane's closing reads.
///
/// The one exception is an exact spline, an open conic's arc
/// (`SectionComponent::is_exact`), whose chord is cut to its span
/// ([`geom::NurbsCurve3::cut_to`]). It runs over the operation's whole
/// region, far past the face, at a speed that grows all the way, and the
/// chord's readers (the mesher's chord count, an image's envelope) bound it
/// over the whole of the carrier that they are given. A fitted component's
/// chord is its component's whole curve: a cut net is another curve, which
/// reads no certificate of the whole.
///
/// **On a screw's wall cut square to its axis, or by a cylinder about it,**
/// the chord is a line of the wall's chart, and is stated as that line on its
/// carrier's own parameter ([`geom_brep::CarriedComponent::chart_line`]), so
/// its certificate reads the line and no turn of the wall.
///
/// A closed-form component (a line, a circle, an ellipse or a spiric
/// oval) is its own evidence: it lies on both surfaces exactly, so its
/// chord has no spline arc; the ring lane reads its arc
/// as the curve it is. A site's foot on a closed loop of closed form
/// is read in the turn its seat starts, its angle reduced into the
/// span.
///
/// # Errors
///
/// [`JoinError::Escalated`] for a reading in the band;
/// [`JoinError::SectionInvariant`] for a component whose carrier is a
/// spline holding no certificate that covers the chord, a site off the
/// component, a departure across it or of the split's datum, and an arc
/// that would cross the seat.
fn carried_chord_spec<T: geom::StoresFoot>(
    body: &mut Body<T>,
    band: Band,
    face: FaceKey,
    ctx: &mut CarriedCtx<T>,
    (u1, u2): (VertexKey, VertexKey),
    leave: Departure<T>,
) -> Result<SectionChord<T>, JoinError> {
    let invariant = |what| JoinError::SectionInvariant { face, what };
    let own = body
        .get_face(face)
        .ok_or_else(|| corrupt_face(face))?
        .surface;
    let component = &ctx.component;
    let carrier = component.carrier();
    let (p1, p2) = (
        body.resolve_vertex_point(u1, Proven),
        body.resolve_vertex_point(u2, Proven),
    );
    let CarriedArc {
        up,
        from: t1,
        to: t2,
    } = carried_arc(
        face,
        band,
        OnCarried {
            component,
            nodes: &ctx.nodes,
            joints: &ctx.joints,
            lever: ctx.lever,
        },
        (p1, p2),
        leave,
    )?;
    let undescribed = |_| invariant("a carried chord's surface is not described");
    let mine = body.get_surface(own).map_err(undescribed)?;
    let theirs = ctx.partner.described().map_err(undescribed)?;
    // The line of the spline wall's chart that the component is, and whether
    // the wall is the divided face's.
    let line = (component.chart_line())
        .map(|(fixed, at)| {
            let on_own = mine.spline_chart().is_some();
            if !on_own && theirs.spline_chart().is_none() {
                return Err(invariant(
                    "a section known as a line of a chart is on no spline wall",
                ));
            }
            // from_f64: owed(a-screw-walls-certified-bounds-enter-as-t) — where the line
            // stands on the chart, as the section's own march-free certificate holds it
            Ok((on_own, fixed, T::from_f64(at)))
        })
        .transpose()?;
    let span = if up { (t1, t2) } else { (t2, t1) };
    let (forward, span) = match &**carrier {
        geom::Curve3::Nurbs(net) if component.is_exact() => {
            let (piece, ends) = net.cut_to(span).ok_or(invariant(
                "a carried chord's arc could not be cut from its component's carrier",
            ))?;
            let piece = geom::Curve3::Nurbs(std::sync::Arc::new(piece));
            (geom_brep::StatedCurve::new(piece), ends)
        }
        _ => (carrier.clone(), span),
    };
    let arc = match **carrier {
        geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => {
            Some(CertifiedArc::of_section(component, span).ok_or(invariant(
                "a carried chord's component holds no certificate of lying on its surfaces over \
                 the chord's span, or has no clamped view over it",
            ))?)
        }
        geom::Curve3::Line(_)
        | geom::Curve3::Circle(_)
        | geom::Curve3::Ellipse(_)
        | geom::Curve3::Spiric { .. } => None,
    };
    let (carrier, t_start, t_end) = if up {
        (forward, span.0, span.1)
    } else {
        (forward.reversed(), T::zero() - span.1, T::zero() - span.0)
    };
    let mut partner = || match ctx.partner_key {
        Some(k) => k,
        None => {
            let k = body.add_slot(ctx.partner.clone());
            ctx.partner_key = Some(k);
            k
        }
    };
    let description = match line {
        // The wall's own chart states it, and no slot of the partner's.
        Some((on_own, fixed, at)) => geom_brep::EdgeDescriptionSpec::chart_image(
            if on_own { own } else { partner() },
            match fixed {
                geom_brep::ssi::ChartAxis::V => {
                    geom_brep::Pcurve::iso_row(at, (t1, t2), (t_start, t_end))
                }
                geom_brep::ssi::ChartAxis::U => {
                    geom_brep::Pcurve::iso_column(at, (t1, t2), (t_start, t_end))
                }
            },
        ),
        None => geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(own, partner()),
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t_start, t_end)),
        },
    };
    Ok(SectionChord {
        spec: EdgeCurveSpec {
            description,
            carrier,
            param_start: t_start,
            param_end: t_end,
        },
        ends: None,
        arc,
        kept: component
            .certificate()
            .cloned()
            .map(geom_brep::Kept::Component),
    })
}

/// **A section segment's chord curve**: the curve both of its chords
/// are minted on, computed ONCE per join ([`ChordJoiner::segment_curve`])
/// and read by everything that needs the chord's geometry — the joiner's
/// `mef`/`mekr` ([`ChordJoiner::join`]) and the boolean join's role
/// resolution, whose ring lane winds the run the first chord closes
/// (`boolean::join::ring_run_turn`). A curve read in one place and
/// assumed in another is two answers to one question.
///
/// `spec` runs from the site of `halves.0` to the site of `halves.1` (the
/// two matched null halves, whose null edges tie each site's copies);
/// `None` is the straight chord, which `mef_chord`/`mekr_chord` mint
/// between the chord's own ends.
pub(crate) struct SegmentCurve<T: Real> {
    /// The matched halves the curve runs between, from the first's site.
    halves: (HalfEdgeKey, HalfEdgeKey),
    /// The curve, or `None` for the straight chord.
    spec: Option<EdgeCurveSpec<T>>,
    /// How the section table read the plane, where the curve is a
    /// section conic.
    ends: Option<SectionEndReading>,
    /// A carried chord's arc, with its evidence of lying on the face
    /// ([`CertifiedArc::of_section`]): the closing a ring-lane island on the
    /// carried lane reads.
    arc: Option<CertifiedArc<T>>,
    /// What is held of the curve: the certificate of the carried
    /// component it is a piece of or of the edge it copies, and of a chord
    /// the partner operand already minted on it ([`Self::keep`]). The edge door reads the
    /// locus of one that covers a chord here.
    kept: Vec<geom_brep::Kept<T>>,
    /// Whether the chord rides the carried lane ([`JoinLane::Carried`]):
    /// an arc of two faces' carried section.
    carried: bool,
}

#[cfg(test)]
impl<T: Real> SegmentCurve<T> {
    /// A segment curve as `segment_curve` would hand it over, for a row
    /// that winds a closing without a join.
    pub(crate) fn of(halves: (HalfEdgeKey, HalfEdgeKey), spec: Option<EdgeCurveSpec<T>>) -> Self {
        Self {
            halves,
            spec,
            ends: None,
            arc: None,
            kept: Vec::new(),
            carried: false,
        }
    }
}

impl<T: Real> SegmentCurve<T> {
    /// The curve from the site of `halves.0`, or `None` for the straight
    /// chord.
    pub(crate) fn spec(&self) -> Option<&EdgeCurveSpec<T>> {
        self.spec.as_ref()
    }

    /// The carried chord's arc with its evidence of lying on the face,
    /// where the curve is one.
    pub(crate) fn carried_arc(&self) -> Option<&CertifiedArc<T>> {
        self.arc.as_ref()
    }

    /// Hands the curve the certificate of a chord the partner operand
    /// minted on the same section, for this operand's chords.
    pub(crate) fn keep(&mut self, kept: geom_brep::Kept<T>) {
        self.kept.push(kept);
    }
}

impl<T: Decide + crate::props::AtRestPolicy> SegmentCurve<T> {
    /// The curve closing the ring-lane run `[h1 .. h2]` — the chord the
    /// joiner's first `mef` mints, run from `h2`'s site back to `h1`'s,
    /// as the run's new face walks it (`None`: the straight chord).
    pub(crate) fn run_closing(
        &self,
        h1: HalfEdgeKey,
        face: FaceKey,
    ) -> Result<Option<EdgeCurveSpec<T>>, JoinError> {
        let h2 = match self.halves {
            (a, b) if h1 == a => b,
            (a, b) if h1 == b => a,
            _ => {
                return Err(JoinError::SectionInvariant {
                    face,
                    what: "a ring run opens at neither of its segment's matched halves",
                });
            }
        };
        self.running_from(h2, face)
    }

    /// The join's refusal of a chord on `spec`, this curve run from one of
    /// its ends between the vertices `ends`, dividing `face`, where the
    /// gate refuses minting it: how a carried chord's faces cross
    /// ([`section_arc_refusal`]), a carried chord's or a section conic's
    /// own reading of its pin ([`section_pin_refusal`]), else the gate's.
    fn refusal(
        &self,
        body: &Body<T>,
        face: FaceKey,
        ends: (VertexKey, VertexKey),
        spec: Option<&EdgeCurveSpec<T>>,
        band: Band,
    ) -> impl FnOnce(EulerOpError) -> JoinError + use<T> {
        let carried = self.carried;
        let reading = self.ends;
        let read = spec.filter(|_| carried || reading.is_some()).cloned();
        let at = (
            body.resolve_vertex_point(ends.0, Proven),
            body.resolve_vertex_point(ends.1, Proven),
        );
        let sines = spec.map_or((T::one(), T::one()), |spec| {
            let surface = body.face(face).and_then(|view| view.surface().ok());
            (
                dihedral_sine(&spec.carrier, surface, at.0),
                dihedral_sine(&spec.carrier, surface, at.1),
            )
        });
        // The faces a carried chord is the section of.
        let pair = spec
            .filter(|_| carried)
            .and_then(|spec| match spec.description {
                geom_brep::EdgeDescriptionSpec::Intersection { pair, .. } => {
                    let [a, b] = pair.keys().map(|k| body.get_surface(k).ok().cloned());
                    Some([a?, b?])
                }
                _ => None,
            });
        let off = move |p| pair.and_then(|pair| off_the_section(&pair, p, band));
        move |refusal| {
            if carried && let Some(arc) = section_arc_refusal(face, ends, &refusal) {
                return arc;
            }
            match read {
                Some(spec) => {
                    section_pin_refusal(reading, face, (&spec, at), sines, off, refusal, band)
                }
                None => refusal.into(),
            }
        }
    }

    /// The chord's spec running from the site of matched half `at` to the
    /// other's: the curve as computed, or the same curve run back. A half
    /// that is neither of the two is the caller's broken invariant.
    fn running_from(
        &self,
        at: HalfEdgeKey,
        face: FaceKey,
    ) -> Result<Option<EdgeCurveSpec<T>>, JoinError> {
        let invariant = |what| JoinError::SectionInvariant { face, what };
        let Some(spec) = &self.spec else {
            return Ok(None);
        };
        if at == self.halves.0 {
            return Ok(Some(spec.clone()));
        }
        if at != self.halves.1 {
            return Err(invariant(
                "a chord starts at neither of its segment's matched halves",
            ));
        }
        run_back(spec, face, None).map(Some)
    }
}

/// An arc rim's image has no restatement on its carrier run back. No lane
/// hands one in: it is a row of a spline chart along a circle, and beside
/// a spline a circle is minted as the join's scaffold ([`along_edge_spec`]).
const ARC_RIM_BACK: &str = "a crossing stated as an arc rim of its walls, run back";

/// `spec` run back: the same locus from its other end
/// ([`geom::Curve3::reversed`]). A scaffold names its start point's trajectory, so it is
/// re-stated from the other end; any other description is read as
/// [`chord_description`] reads it. An image a crossing's selector states
/// is a function of the carrier's parameter, so it is run back with it
/// ([`geom_brep::Pcurve::run_back`]): an iso line and an analytic chart's
/// row restate, and an arc rim refuses ([`ARC_RIM_BACK`]).
fn run_back<T: Decide>(
    spec: &EdgeCurveSpec<T>,
    face: FaceKey,
    chart: Option<SurfaceKey>,
) -> Result<EdgeCurveSpec<T>, JoinError> {
    let invariant = |what| JoinError::SectionInvariant { face, what };
    let carrier = spec.carrier.reversed();
    let (t0, t1) = (T::zero() - spec.param_end, T::zero() - spec.param_start);
    match &spec.description {
        geom_brep::EdgeDescriptionSpec::Scaffold(_) => match carrier.curve() {
            geom::Curve3::Line(_) => EdgeCurveSpec::segment_of_line(carrier, t0, t1),
            _ => EdgeCurveSpec::arc_of_circle(carrier, t0, t1),
        }
        .ok_or(invariant(
            "a scaffold segment curve that is neither a line nor a circle (a body at rest \
             carries no scaffold, and only lines and circles are minted as one)",
        )),
        // One line of one chart, which a chord on a screw's wall states
        // ([`carried_chord_spec`]): the same line, run back.
        geom_brep::EdgeDescriptionSpec::Chart {
            surface,
            image: Some(image),
            wrap: false,
            declared: None,
        } if chart.is_none()
            && matches!(**image, geom_brep::Pcurve::IsoLine { .. })
            && let Some(back) = image.run_back() =>
        {
            Ok(EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::chart_image(*surface, back),
                carrier,
                param_start: t0,
                param_end: t1,
            })
        }
        description => Ok(EdgeCurveSpec {
            description: match chord_description(description, face, chart)? {
                geom_brep::EdgeDescriptionSpec::Intersection { pair, selector } => {
                    geom_brep::EdgeDescriptionSpec::Intersection {
                        pair,
                        selector: selector.try_map_images(
                            pair,
                            |_, image| image.run_back().ok_or(ARC_RIM_BACK).map_err(invariant),
                            geom_brep::BandRow::run_back,
                            || invariant("a shared row's image, run back, is no row"),
                        )?,
                    }
                }
                other => other,
            },
            carrier,
            param_start: t0,
            param_end: t1,
        }),
    }
}

/// `description` as a chord on the same locus may state it: one naming
/// its surface pair, a chart image the door derives, or a scaffold
/// (stated forward). A chord bounds two faces, so it is never a wrap
/// edge (D1), and no chord lane states a declaration or carries an image
/// of another curve's parameter. A copy of an edge stating any of those
/// lies in the face it divides, whose surface is `chart`: it is
/// re-stated there, its image derived from its own carrier. A section
/// chord (`chart` `None`) is computed, so it states none of them.
fn chord_description<T: Real>(
    description: &geom_brep::EdgeDescriptionSpec<T>,
    face: FaceKey,
    chart: Option<SurfaceKey>,
) -> Result<geom_brep::EdgeDescriptionSpec<T>, JoinError> {
    match (description, chart) {
        (
            geom_brep::EdgeDescriptionSpec::Intersection { .. }
            | geom_brep::EdgeDescriptionSpec::TangentIntersection { .. }
            | geom_brep::EdgeDescriptionSpec::OnPair { declared: None, .. }
            | geom_brep::EdgeDescriptionSpec::Chart {
                image: None,
                wrap: false,
                declared: None,
                ..
            }
            | geom_brep::EdgeDescriptionSpec::Scaffold(_),
            _,
        ) => Ok(description.clone()),
        (
            geom_brep::EdgeDescriptionSpec::OnPair { .. }
            | geom_brep::EdgeDescriptionSpec::Chart { .. },
            Some(surface),
        ) => Ok(geom_brep::EdgeDescriptionSpec::chart(surface)),
        (geom_brep::EdgeDescriptionSpec::OnPair { .. }, None) => Err(JoinError::SectionInvariant {
            face,
            what: "a section curve stating a declaration on a pair (no section lane states \
                       one)",
        }),
        (geom_brep::EdgeDescriptionSpec::Chart { .. }, None) => Err(JoinError::SectionInvariant {
            face,
            what: "a section curve stating a chart image, a declaration or a wrap (no \
                       section lane states one)",
        }),
    }
}

/// How a join knows the section segment it chords is an edge the face
/// already has: the adjacency skip's question, asked of the one edge
/// between two halves when a join is planned ([`JoinPlan::of`]).
#[derive(Clone, Copy)]
pub(crate) enum SegmentEdge<'a, T: Real> {
    /// A boolean match: the edge the matched germs' locus names on this
    /// solid, or `None` where the segment lies inside a face. The skip
    /// is structural ([`between_is_segment`]).
    Locus(Option<EdgeKey>),
    /// The plane split: the edge between the halves, where it is the
    /// section the pairing named ([`edge_is_paired_section`]). The plane
    /// is the one the split's chords are curved against
    /// ([`JoinLane::Split`]), and the [`Leave`] the one the chord would
    /// take its arc by.
    InPlane(&'a SectionCtx<T>, Leave<T>),
}

impl<T: Decide> SegmentEdge<'_, T> {
    /// The edge this segment is, where a locus names one.
    fn locus(self) -> Option<EdgeKey> {
        match self {
            Self::Locus(edge) => edge,
            Self::InPlane(..) => None,
        }
    }

    /// Whether the edge under `between` IS the section segment.
    fn is(
        self,
        body: &Body<T>,
        between: HalfEdgeKey,
        face: FaceKey,
        band: Band,
    ) -> Result<bool, JoinError> {
        match self {
            Self::Locus(edge) => between_is_segment(body, edge, between),
            Self::InPlane(ctx, leave) => {
                edge_is_paired_section(body, (ctx, &leave), between, face, band)?.ok_or(
                    JoinError::SectionInvariant {
                        face,
                        what: "section classification of the join-adjacent edge escalated",
                    },
                )
            }
        }
    }
}

/// **Whether the edge under `he` is the section segment the pairing
/// named**: it lies in the section plane over its whole span, and leaves
/// its start the way the section does. The split's adjacency-skip question
/// ([`SegmentEdge::InPlane`]); `None` = escalated in the plane.
///
/// Lying in the plane is not enough. A plane cuts a round wall in a closed
/// curve, and two arcs of it join the same two crossings. The wall's
/// boundary may run along either: along the section's own, where the plane
/// goes through the edge two walls meet in, and along the other, where it
/// is level with the floor of a pocket and the section runs on round the
/// wall from the mouth.
///
/// By the edge's carrier:
///
/// - null scaffolding and a line are the segment unread: a line between
///   two ON copies lies in the plane, and no second line joins them.
/// - a conic lies in the plane where its middle does
///   (`ChordJoinRead::ConicInPlaneMid`, the middle's distance in metres):
///   one that does not meets the plane in at most two points, and both its
///   ends are ON. One off by its middle is a belly arc, whose chord must be
///   minted or the section face inherits an edge off the plane.
/// - a spiric or a spline asks the same of its middle, which where it is
///   on the plane says nothing of the rest, so its whole reach along the
///   normal must be on the plane too ([`rides_plane`]); one that is not
///   refuses.
///
/// Every curved kind in the plane then leaves its start along its own
/// tangent there, read against the pairing's [`Leave`] as a chord's
/// candidate arc is ([`leaves_as`]). One closed at one site is the whole
/// section by structure and is not read, though the reading would agree.
///
/// A boolean match reads the segment's locus instead
/// ([`SegmentEdge::Locus`]).
///
/// Past `he`, the split's join's key, its edge and curve are links,
/// mid-operation ([`crate::live::OPERATORS_KEEP_LINKS`]): a miss panics,
/// and a torn curve is not null scaffolding.
///
/// # Errors
///
/// [`JoinError::RunEdgeCarrierUnsupported`] for a spiric or a spline on the
/// plane by its middle alone; [`leaves_as`]'s, where the direction is
/// undecided.
fn edge_is_paired_section<T: Decide>(
    body: &Body<T>,
    (ctx, leave): (&SectionCtx<T>, &Leave<T>),
    he: HalfEdgeKey,
    face: FaceKey,
    band: Band,
) -> Result<Option<bool>, JoinError> {
    let he_data = body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?;
    let edge = body.linked_edge(he_data.edge, EntityId::HalfEdge(he), "edge");
    let CurveGeom::Certified(curve) = edge.curve() else {
        return Ok(Some(true)); // null scaffolding: zero-length, ON
    };
    let conic = match curve.carrier() {
        geom::Curve3::Line(_) => return Ok(Some(true)),
        geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..) => true,
        geom::Curve3::Spiric { .. } | geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => false,
    };
    let margin = Margin::of(geom::plane_offset(
        ctx.origin,
        ctx.normal.get(),
        curve.mid_point(),
    ));
    let rides = decide(ChordJoinRead::ConicInPlaneMid, margin, band).and_then(|middle| {
        let rides = middle == Sign::Zero && (conic || rides_plane(body, ctx, he_data.edge, band)?);
        Ok((middle, rides))
    });
    match rides {
        Ok((Sign::Zero, true)) => {}
        Ok((Sign::Zero, false)) => {
            return Err(JoinError::RunEdgeCarrierUnsupported {
                face: body
                    .get_loop(he_data.parent_loop)
                    .map(|l| l.face)
                    .ok_or_else(|| corrupt_loop(he_data.parent_loop))?,
                edge: body
                    .split_root(he_data.edge, |_| false)
                    .map_err(|_| corrupt_edge(he_data.edge))?,
            });
        }
        Ok((Sign::Positive | Sign::Negative, _)) => return Ok(Some(false)),
        Err(_) => return Ok(None),
    }
    let end = body
        .get_half_edge(he_data.next)
        .ok_or_else(|| corrupt_he(he_data.next))?
        .start;
    if same_site(body, face, (he_data.start, end))? {
        return Ok(Some(true));
    }
    let (t0, t1) = curve.params();
    let forward = he == edge.record().he_plus;
    let tangent = if forward {
        curve.carrier().deriv(t0)
    } else {
        -curve.carrier().deriv(t1)
    };
    let view = body.face(face).ok_or_else(|| corrupt_face(face))?;
    leaves_as(
        face,
        band,
        (tangent, carrier_lever(curve.carrier())),
        view.expect_described(),
        body.resolve_vertex_point(he_data.start, Proven),
        leave.from(he_data.prev, face)?,
    )
    .map(Some)
}

/// Whether `edge`'s whole reach along the plane's normal is on the plane,
/// both bounds within the zero band.
///
/// # Errors
///
/// A bound's own escalation, where the band cannot tell and the other
/// bound is not off the plane.
fn rides_plane<T: Decide>(
    body: &Body<T>,
    ctx: &SectionCtx<T>,
    edge: EdgeKey,
    band: Band,
) -> Result<bool, geom_core::Escalation<ChordJoinRead>> {
    // cover-reader: refuses — an in-plane spline edge's cover along the plane's normal: a looser box reads it off the plane and refuses the join
    let Ok(cover) = crate::cover::edge_cover(body, edge) else {
        return Ok(false);
    };
    let (lo, hi) = cover.range_along(ctx.origin, ctx.normal.get());
    let on = |bound: T| decide(ChordJoinRead::ConicInPlaneMid, Margin::of(bound), band);
    match (on(lo), on(hi)) {
        (Ok(sign), _) | (_, Ok(sign)) if sign != Sign::Zero => Ok(false),
        (Err(e), _) | (_, Err(e)) => Err(e),
        (Ok(_), Ok(_)) => Ok(true),
    }
}

/// [`crate::live::FaceView::outer_cycle`] for `face`, the caller's key:
/// [`JoinError::Corrupt`] where it does not resolve.
fn outer_cycle<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Option<Vec<HalfEdgeKey>>, JoinError> {
    let face = body.face(face).ok_or_else(|| corrupt_face(face))?;
    Ok(face.outer_cycle())
}

/// The refusal of a ring-lane reading the lane has no arm for
/// ([`JoinError::RingIslandUnread`]).
fn ring_island_unread<T: Real>(face: FaceKey, surface: &geom::Surface<T>) -> JoinError {
    JoinError::RingIslandUnread {
        face,
        kind: surface.kind(),
    }
}

/// **The region of a ring-lane island on a cylinder wall, unrolled**
/// ([`crate::loop_winding::wall`]), for the reader of a loop's turn: the
/// open run `h1 → h2` (`next` order, through `h2`) closed by the chord from
/// `h2`'s end back to `h1`'s start, which lies in the section plane
/// through `origin` across `normal`. Its turn is about the wall's normal out
/// of the axis, so the face's sense turns it into the turn about its outward
/// normal.
///
/// The closing is the chord that the join mints ([`chord_spec`]): the curve
/// that the section table gives of the face and the plane ([`wall_section`],
/// which the chord asks too), a sinusoid on the unrolled wall, between the
/// feet on it of the run's two ends, which the chord is trimmed to
/// ([`SectionConic::param`]); or a ruling, straight there. **The exact curve
/// is load-bearing**: a straight chart segment differs by the lens between
/// the sinusoid and its chord, and on a thin bar turned about two axes that
/// lens outweighs the island and reverses its turn (38 of 658 islands in the
/// delta review's scan, −13.4× to 35×; pinned by
/// `verbs_germarms::a_thin_bar_turned_about_two_axes_gets_through_the_join`).
/// So is where it lies: laid through an end that stands a share of ε off the
/// plane, a steep section is off by many ε all along (pinned by
/// `boolean::join`'s `a_walls_island_is_closed_by_the_chord_on_its_own_plane`).
///
/// An elliptic cylinder, a sphere, a cone or a torus face winds without a
/// chart ([`path_island_winding`]), and so does a cylinder or a spline face
/// a carried chord closes; any other curved kind refuses typed
/// ([`ring_island_unread`]).
pub(crate) fn chart_island_region<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
    (origin, normal): (Point3<T>, UnitVec3<T>),
    band: Band,
) -> Result<Region<'static, T>, JoinError> {
    let view = body.face(face).ok_or_else(|| corrupt_face(face))?;
    let surface = view.expect_described().clone();
    let geom::Surface::Cylinder { frame, radius } = surface else {
        return Err(ring_island_unread(face, &surface));
    };
    let run = body.cycle_run(h1, h2).map_err(corrupt_he)?;
    // The run is no minted loop, so its lift is decided here, at the
    // join's band, by the mint's own walk.
    let lift = crate::pcurves::Lift::decided(body, face, &surface, &run, false, band)
        .map_err(|refusal| run_lift_refusal(face, &surface, refusal))?;
    if lift.is_empty() {
        return Err(JoinError::SectionInvariant {
            face,
            what: "a ring-lane island carries no charted edge",
        });
    }
    let run = body.wall_run(&lift);
    let (Some(first), Some(last)) = (run.first(), run.last()) else {
        unreachable!("the lift has a charted edge")
    };
    let at = body.get_half_edge(h1).ok_or_else(|| corrupt_he(h1))?.start;
    let closing = match wall_section(body, band, origin, normal, face, at)? {
        Some(WallSection {
            case: SectionCase::Conic(conic),
            ..
        }) => WallClosing::Section {
            normal: conic.conic().axis_unit(),
            feet: [last.to, first.from].map(|p| conic.carrier.eval(conic.param(p))),
        },
        Some(WallSection {
            case: SectionCase::Straight(_) | SectionCase::Tangent(_),
            ..
        }) => WallClosing::Ruling,
        Some(WallSection {
            case: SectionCase::Open(_) | SectionCase::Loops { .. },
            ..
        })
        | None => unreachable!("{face:?}: a plane cuts a cylinder in a conic or in rulings"),
    };
    unrolled(&run, (&frame, radius), closing, band).map_err(|NoClosedForm| {
        JoinError::SectionInvariant {
            face,
            what: "a ring-lane island edge's chart image is fitted — a cylinder's images are \
                   closed forms",
        }
    })
}

/// **How a refusal of the run's lift ends the island's winding**
/// ([`crate::pcurves::Lift::decided`]): an image's by
/// [`run_image_refusal`]; a joint's escalation as the join's own; and a
/// joint that names no branch as an invariant the ring lane's cylinder
/// runs keep; a run that turns on its chart's singular set where
/// nothing decides the turn as that limit, with its recourse
/// ([`JoinError::SingularTurn`]).
fn run_lift_refusal<T: Decide>(
    face: FaceKey,
    surface: &geom::Surface<T>,
    refusal: crate::pcurves::LiftRefusal,
) -> JoinError {
    use crate::pcurves::{LiftRefusal, PinMiss};
    match refusal {
        LiftRefusal::Image(error) => run_image_refusal(face, surface.kind(), error),
        LiftRefusal::Joint(PinMiss::Escalated(diag, _) | PinMiss::NetStretchUndecided(diag)) => {
            JoinError::Escalated { face, diag }
        }
        LiftRefusal::Joint(PinMiss::Discontinuity) => JoinError::SectionInvariant {
            face,
            what: "a run edge's chart entry sits half a period from the previous edge's exit — \
                   the two images name no common branch",
        },
        LiftRefusal::Joint(PinMiss::Singular(miss)) => JoinError::SingularTurn { face, miss },
        // A run's images are closed forms on an analytic chart, which
        // holds no fit; were one met, its gap is the lane's frontier, said
        // as the section's.
        LiftRefusal::Joint(PinMiss::FitGap) => JoinError::SectionInvariant {
            face,
            what: "a run edge's chart entry misses the previous edge's exit by no more than a \
                   fit on the joint was certified within: the gap is the drawn fit's",
        },
        LiftRefusal::NotClosed => {
            unreachable!("an open run checks no closure")
        }
    }
}

/// **How a run edge's chart-image refusal ends the island's winding**
/// (D3): a class reading or a lane not built "not yet"
/// ([`JoinError::RunImageNotYet`]); an incidence refusal by its read,
/// through the one map ([`JoinError::RunImageIncidence`]); another
/// escalation as the join's; anything else an invariant the shipped
/// carriers keep.
fn run_image_refusal(
    face: FaceKey,
    kind: geom::SurfaceKind,
    e: geom_brep::PcurveCertifyError,
) -> JoinError {
    match e {
        // The class reading is a lane choice (D3): in band, and
        // with no general lane written, it ends "not yet".
        geom_brep::PcurveCertifyError::Escalated {
            check: geom_brep::PcurveCheck::ChartClass | geom_brep::PcurveCheck::GeneralLane,
            ..
        }
        | geom_brep::PcurveCertifyError::NoGeneralLane { .. } => {
            JoinError::RunImageNotYet { face, kind }
        }
        // An incidence refusal ends by its read, through the one
        // map, never as an invariant break or the join's own lever.
        refusal if geom_brep::IncidenceRead::of(&refusal).is_some() => {
            JoinError::RunImageIncidence {
                face,
                kind,
                refusal,
            }
        }
        geom_brep::PcurveCertifyError::Escalated { cause, .. } => {
            JoinError::Escalated { face, diag: cause }
        }
        _ => JoinError::SectionInvariant {
            face,
            what: "a run edge has no closed-form chart image on the divided face's chart",
        },
    }
}

/// **A curved face's surface as the ring lane's paths read it**: the
/// surface itself, but an elliptic cylinder by the round one it shrinks to
/// ([`geom_brep::RoundWall::shrunk`]).
///
/// The paths run on arcs of circles, which an elliptic wall holds none of.
/// The map keeps what the lane asks, incidence and the side of a curve that
/// a point is on, and it turns nothing over, so the face's sense and a
/// curve's left are the image's too. Every point, tangent and curve that a
/// reading takes of the face goes through it. It lengthens no distance, so
/// a reading that decides on the image decides on the wall; one in the zero
/// band there says nothing, as a path's zero does everywhere in the lane.
#[derive(Clone)]
struct RingWall<'a, T: Real> {
    /// What the paths run on: the face's own surface, or the image.
    surface: Cow<'a, geom::Surface<T>>,
    carrier: Carrier<T>,
    shrunk: Option<geom_brep::RoundWall<T>>,
}

impl<'a, T: Decide> RingWall<'a, T> {
    /// `None` for a surface the lane reads no path on ([`Carrier::of`]).
    fn of(surface: &'a geom::Surface<T>) -> Option<Self> {
        let shrunk = match surface {
            geom::Surface::EllipticCylinder { .. } => geom_brep::RoundWall::shrunk(surface),
            _ => None,
        };
        let surface = shrunk.map_or(Cow::Borrowed(surface), |wall| Cow::Owned(wall.cylinder()));
        Some(Self {
            carrier: Carrier::of(&surface)?,
            surface,
            shrunk,
        })
    }
}

impl<T: Decide> RingWall<'_, T> {
    fn point(&self, p: Point3<T>) -> Point3<T> {
        self.shrunk.map_or(p, |wall| wall.point(p))
    }

    fn points(&self, points: Vec<Point3<T>>) -> Vec<Point3<T>> {
        match self.shrunk {
            None => points,
            Some(wall) => points.into_iter().map(|p| wall.point(p)).collect(),
        }
    }

    /// A point of a curve of the face and the curve's travel there.
    fn arrival(&self, (q, travel): Arrival<T>) -> Arrival<T> {
        (self.point(q), self.vector(travel))
    }

    fn vector(&self, v: Vec3<T>) -> Vec3<T> {
        self.shrunk.map_or(v, |wall| wall.vector(v))
    }

    /// The loop arc of a curve of the face held with its evidence
    /// ([`CertifiedArc`]): on an elliptic wall its image
    /// ([`CertifiedArc::shrunk`]). `None` on a spheroid, whose paths run on
    /// its image sphere, where such a curve has no image.
    fn certified_arc(&self, arc: Option<CertifiedArc<T>>, band: Band) -> Option<LoopArc<T>> {
        if let Carrier::Quadric(Quadric::Spheroid { .. }) = self.carrier {
            return None;
        }
        let arc = match self.shrunk {
            None => arc,
            Some(wall) => arc?.shrunk(&wall, band),
        };
        arc.map(LoopArc::Certified)
    }

    /// The loop arc of a closed-form curve of the face over `params`
    /// ([`quadric_loop_arc`]): `None` on a spline wall, and of a curve
    /// with no image ([`geom_brep::RoundWall::curve`]).
    fn closed_form_arc(
        &self,
        curve: &geom::Curve3<T>,
        params: (T, T),
        band: Band,
    ) -> Result<Option<LoopArc<T>>, Indeterminate> {
        let Carrier::Quadric(quadric) = &self.carrier else {
            return Ok(None);
        };
        match self.shrunk {
            None => quadric_loop_arc(quadric, curve, params, band),
            Some(wall) => match wall.curve(curve, band) {
                Some(image) => quadric_loop_arc(quadric, &image, params, band),
                None => Ok(None),
            },
        }
    }

    fn into_owned(self) -> RingWall<'static, T> {
        RingWall {
            surface: Cow::Owned(self.surface.into_owned()),
            carrier: self.carrier,
            shrunk: self.shrunk,
        }
    }
}

/// The loop arc of a closed-form edge on `quadric` over `params`; `None`
/// on a carrier its loops do not carry: on a sphere a line, an ellipse
/// or a spiric, on a spheroid any but a conic whose image is a circle to
/// within the band (**`RingPathRead::ImageRound`**,
/// [`crate::spheroid_region::ConicImage::miss`]), whose arc is the image's,
/// where the paths run; on a cylinder or a cone a spiric, on a torus any but a
/// meridian, a parallel ([`Quadric::torus_circle_arc`]) or a spiric oval
/// ([`Quadric::torus_spiric_arc`]). A spline is read with its evidence
/// of lying on the face ([`CertifiedArc`], [`run_loop_arcs`]), never here.
fn quadric_loop_arc<T: Decide>(
    quadric: &Quadric<T>,
    carrier: &geom::Curve3<T>,
    params: (T, T),
    band: Band,
) -> Result<Option<LoopArc<T>>, Indeterminate> {
    Ok(match (quadric, carrier) {
        (Quadric::Sphere { .. }, geom::Curve3::Circle(..))
        | (
            Quadric::Cylinder { .. } | Quadric::Cone { .. },
            geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..) | geom::Curve3::Line(_),
        ) => LoopArc::of(carrier, params),
        (Quadric::Torus { .. }, geom::Curve3::Spiric { .. }) => {
            quadric.torus_spiric_arc(carrier, params)
        }
        (Quadric::Torus { .. }, _) => quadric.torus_circle_arc(carrier, params, band)?,
        (Quadric::Spheroid { onto }, _) => {
            let Some(image) = crate::spheroid_region::conic_image(onto, carrier) else {
                return Ok(None);
            };
            let miss = Margin::of(image.miss);
            match decide(RingPathRead::ImageRound, miss, band).map_err(Escalation::erased)? {
                Sign::Zero => LoopArc::of(&image.circle, params),
                _ => None,
            }
        }
        _ => None,
    })
}

/// The curve of `he`'s edge where it gives a loop arc: one that is
/// certified. A null edge (a pierce point's scaffolding, no length) has none.
/// The one rule of which edges [`run_loop_arcs`] reads.
fn arc_curve<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Option<&geom_brep::EdgeCurve<T>> {
    let edge = body.get_half_edge(he)?.edge;
    body.linked_edge(edge, EntityId::HalfEdge(he), "edge")
        .certified()
}

/// The loop arcs of the half-edges `run` on the face `face` of
/// `surface`: a null edge (a pierce point's scaffolding, no length)
/// contributes none, and an edge on a carrier the surface's loops do
/// not carry ([`quadric_loop_arc`]) is a ring the lane does not read
/// ([`JoinError::RingIslandUnread`]). On a spline wall every edge, and on
/// the rest a spline edge, is read with its evidence ([`CertifiedArc`]), by the
/// side's record ([`CertifiedArc::of_side`]) or else a screw's column
/// ([`CertifiedArc::of_column`]), and is unread with neither.
fn run_loop_arcs<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (surface, wall): (&geom::Surface<T>, &RingWall<'_, T>),
    run: &[HalfEdgeKey],
    band: Band,
) -> Result<Vec<LoopArc<T>>, JoinError> {
    let own = body
        .get_face(face)
        .ok_or_else(|| corrupt_face(face))?
        .surface;
    let mut arcs = Vec::with_capacity(run.len());
    for &he in run {
        body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?;
        let Some(curve) = arc_curve(body, he) else {
            continue;
        };
        let arc = match curve.carrier() {
            geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => {
                let arc = CertifiedArc::of_side(curve, own, body.pcurve(he)).or_else(|| {
                    let geom_brep::EdgeDescription::Chart(row) = curve.description() else {
                        return None;
                    };
                    let wall = body.get_surface(row.surface).ok()?;
                    CertifiedArc::of_column(curve, wall, surface, band)
                });
                wall.certified_arc(arc, band)
            }
            // A spline wall, which is no elliptic one's image: only a cylinder is.
            _ if matches!(wall.carrier, Carrier::Wall(_)) => {
                wall.certified_arc(CertifiedArc::of_side(curve, own, body.pcurve(he)), band)
            }
            closed_form => wall
                .closed_form_arc(closed_form, curve.params(), band)
                .map_err(|diag| JoinError::Escalated { face, diag })?,
        };
        arcs.push(arc.ok_or_else(|| ring_island_unread(face, surface))?);
    }
    Ok(arcs)
}

/// The reference points a path may run to from `face`'s outer loop:
/// its vertices, then the midpoints of its edges other than `skip`. A
/// midpoint lies off a run that shares its edge's vertices but not the
/// edge, where every vertex reads on the run.
fn outer_references<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    skip: &[EdgeKey],
) -> Result<Vec<Point3<T>>, JoinError> {
    let outer = body.get_face(face).ok_or_else(|| corrupt_face(face))?.outer;
    loop_references(body, outer, skip)
}

/// [`outer_references`] of the loop `l`: its vertices, then the midpoints
/// of its edges other than `skip`.
fn loop_references<T: Decide>(
    body: &Body<T>,
    l: LoopKey,
    skip: &[EdgeKey],
) -> Result<Vec<Point3<T>>, JoinError> {
    let mut points = loop_points(body, l)?;
    let mut edges = loop_edges(body, l)?;
    edges.retain(|edge| !skip.contains(edge));
    points.extend(edge_midpoints(body, &edges)?);
    Ok(points)
}

/// The edges of the loop `l` in cycle order, one with the loop on both
/// sides twice.
fn loop_edges<T: Real>(body: &Body<T>, l: LoopKey) -> Result<Vec<EdgeKey>, JoinError> {
    let cycle = match body.get_loop(l).ok_or_else(|| corrupt_loop(l))?.boundary {
        LoopBoundary::Cycle { first } => body.loop_cycle(first).ok_or_else(|| corrupt_he(first))?,
        _ => Vec::new(),
    };
    cycle
        .into_iter()
        .map(|he| Ok(body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?.edge))
        .collect()
}

/// The midpoints of those of `edges` whose curve is certified; a null
/// edge, which has no length, has none, and an edge whose curve is not
/// yet certified is passed over.
fn edge_midpoints<T: Decide>(
    body: &Body<T>,
    edges: &[EdgeKey],
) -> Result<Vec<Point3<T>>, JoinError> {
    let mut points = Vec::with_capacity(edges.len());
    for &edge in edges {
        let data = body.proven_edge(edge);
        if let Some(curve) = data.certified() {
            points.push(curve.mid_point());
        }
    }
    Ok(points)
}

/// The points of a loop's vertices, in cycle order (an empty loop's
/// lone vertex).
fn loop_points<T: Decide>(body: &Body<T>, l: LoopKey) -> Result<Vec<Point3<T>>, JoinError> {
    Ok(body
        .loop_vertices(l)
        .ok_or_else(|| corrupt_loop(l))?
        .into_iter()
        .map(|v| body.resolve_vertex_point(v, Proven))
        .collect())
}

/// **The winding of a ring-lane island on a cylinder, a sphere, a
/// spheroid, a cone, a torus or a spline face**,
/// about the face's OUTWARD normal, read without a chart: whether the
/// open run `h1 → h2` (`next` order, through `h2`), closed by `closing`
/// (the chord from `h2`'s site back to `h1`'s; `None`, the straight
/// chord, which only a cone's ruling is), bounds on its left the patch
/// holding none of the face's outer loop — the island, since the ring is
/// a hole and the run's left is the face's side of it.
///
/// **Which edge a path aims at is no part of the question**: the closed
/// curve winds one way whichever segment closes it. The closing chord is
/// aimed at first and then each edge of the run in turn, so a chord too
/// short for any path to it to be read hands the question on. **Last, the
/// closing chord is aimed at off its middle** ([`IslandReading::beside_the_middle`]):
/// the curve has one side along the whole inside of its chord, so any point of
/// it that tells, tells for the chord. The record holds the answer once, under **`RingPathRead::Winds`**
/// ([`geom_core::k_stats::read_in_turn`]), and a refusal is the closing
/// chord's.
///
/// A path ([`Carrier::paths`]) runs from an outer-loop point `w` (a
/// vertex, or an edge midpoint: [`outer_references`]) to the midpoint `q`
/// of the edge aimed at, where it arrives across it. Its
/// crossings of the curve before `q` ([`CarrierPath::parity`])
/// say whether `w` lies on the side it arrives from, and the arrival
/// says which side that is: the left one exactly when the path arrives
/// against that edge's left normal `N × t` (`N` the outward normal at
/// `q`, `t` the edge's direction of travel), the lean
/// **`RingPathRead::Lean`** ([`CarrierPath::lean`]). CCW is `w` off
/// the left.
///
/// Positive for CCW, as the cylinder arm's chart sign. A path whose lean
/// or crossings land in the zero band or the escalation band says
/// nothing, and the next path or `w` is asked: the parity is the same on
/// every path, so the first decided one is the reading. The first
/// escalation escalates only where no path decides. A run
/// bounded by an edge the face's loops do not carry, a chord through
/// a cone's apex, or a spline wall no path is offered on (the chord's
/// midpoint, or every outer-loop point, has no foot there), is a ring
/// the lane does not read
/// ([`JoinError::RingIslandUnread`]); an outer loop no point of
/// which a path decides refuses typed.
pub(crate) fn path_island_winding<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    run: (HalfEdgeKey, HalfEdgeKey),
    closing: Option<&EdgeCurveSpec<T>>,
    band: Band,
) -> Result<Result<Sign, WindingMargin>, JoinError> {
    path_island_winding_closed_by(body, face, run, (closing, None), band)
}

/// **An island's winding left undecided**, by whichever of its lane's
/// readings refused it. Only this module builds one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct WindingMargin(Indeterminate);

impl WindingMargin {
    /// The reading.
    pub(crate) const fn reading(&self) -> Indeterminate {
        self.0
    }
}

/// [`path_island_winding`] closed by `closing`, whose arc, where it is a
/// spline, is `arc`: the carried chord's, with its evidence of lying on
/// the face ([`CertifiedArc::of_section`]).
pub(crate) fn path_island_winding_closed_by<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    run: (HalfEdgeKey, HalfEdgeKey),
    closing: (Option<&EdgeCurveSpec<T>>, Option<&CertifiedArc<T>>),
    band: Band,
) -> Result<Result<Sign, WindingMargin>, JoinError> {
    let island = match IslandReading::closed_by(body, face, run, closing, band)? {
        Ok(island) => island,
        Err(diag) => return Ok(Err(WindingMargin(diag))),
    };
    // What an aim leaves where it does not answer: the reading's
    // escalation, or nothing where every path to it passed.
    let left = |diag: Option<Indeterminate>| Ended {
        ending: diag.map_or(AttemptEnd::Unread, AttemptEnd::Undecided),
        report: diag,
    };
    let edges = body.cycle_run(run.0, run.1).map_err(corrupt_he)?;
    let aims = core::iter::once(Aim::Closing)
        .chain(edges.iter().map(|&he| Aim::Along(he)))
        .chain([Aim::BesideTheMiddle]);
    // The closing chord's refusal where no path to it was offered.
    let mut unoffered = None;
    let read = read_in_turn(
        RingPathRead::Winds,
        aims,
        |aim| -> Result<Result<Sign, Ended<Option<Indeterminate>>>, JoinError> {
            let wound = match aim {
                Aim::Closing => island.winding(body, face, band),
                Aim::Along(he) => match island.aimed_at((body, face), (&edges, he), band)? {
                    Some(island) => island.winding(body, face, band),
                    None => return Ok(Err(left(None))),
                },
                Aim::BesideTheMiddle => {
                    island.beside_the_middle((body, face), (run, closing.0), band)
                }
            };
            // Whether a path is offered turns on the foot of the point
            // aimed at, so an aim that none is offered to says nothing of
            // the next.
            if let Err(e @ JoinError::RingIslandUnread { .. }) = wound {
                if matches!(aim, Aim::Closing) {
                    unoffered = Some(e);
                }
                return Ok(Err(left(None)));
            }
            Ok(match wound? {
                Ok(Some(sign)) => Ok(sign),
                Ok(None) => Err(left(None)),
                Err(diag) => Err(left(Some(diag))),
            })
        },
    )?;
    let unanswered = match read {
        Ok(sign) => return Ok(Ok(sign)),
        Err(unanswered) => unanswered,
    };
    if let Some(e) = unoffered {
        return Err(e);
    }
    // reader_door: door — the closing chord's own reading refuses, where no aim answers
    match unanswered.into_attempts().into_iter().next() {
        Some((_, Some(diag))) => Ok(Err(WindingMargin(diag))),
        _ => Err(JoinError::SectionInvariant {
            face,
            what: "no outer-loop point of a cylinder, sphere, spheroid, cone, torus or spline face reads \
                   which side of a ring-lane island it is on (every path to the closing chord \
                   meets the island's boundary in the zero band)",
        }),
    }
}

/// Where on an island's closed curve the paths of one reading arrive.
#[derive(Clone, Copy)]
enum Aim {
    /// At the middle of its closing chord.
    Closing,
    /// At the middle of this half-edge of its run.
    Along(HalfEdgeKey),
    /// Off the middle of its closing chord.
    BesideTheMiddle,
}

/// [`path_island_winding`]'s question, asked of one path at a time: the
/// run's loop arcs closed by the chord, the point `q` that the paths
/// arrive at, the middle of the chord or of one of the run's edges, and
/// the face's sense and the curve's direction of travel there, which state
/// its left normal.
pub(crate) struct IslandReading<T: Real> {
    /// What the paths run on; every field below is of it.
    wall: RingWall<'static, T>,
    arcs: std::sync::Arc<[LoopArc<T>]>,
    /// The place in `arcs` of the arc that `q` lies on.
    arrives_on: usize,
    q: Point3<T>,
    sense: geom_brep::FaceSense,
    travel: Vec3<T>,
}

impl<T: Decide> IslandReading<T> {
    /// [`Self::closed_by`] with no spline arc.
    #[cfg(test)]
    pub(crate) fn new(
        body: &Body<T>,
        face: FaceKey,
        run: (HalfEdgeKey, HalfEdgeKey),
        closing: Option<&EdgeCurveSpec<T>>,
        band: Band,
    ) -> Result<Result<Self, Indeterminate>, JoinError> {
        Self::closed_by(body, face, run, (closing, None), band)
    }

    /// The reading of the run `h1 → h2` closed by `closing`, whose arc,
    /// where it is a spline, is `arc` ([`path_island_winding_closed_by`]);
    /// an escalation where `q` is not decided off a cone's apex or a
    /// torus's axis.
    pub(crate) fn closed_by(
        body: &Body<T>,
        face: FaceKey,
        (h1, h2): (HalfEdgeKey, HalfEdgeKey),
        (closing, arc): (Option<&EdgeCurveSpec<T>>, Option<&CertifiedArc<T>>),
        band: Band,
    ) -> Result<Result<Self, Indeterminate>, JoinError> {
        let invariant = |what| JoinError::SectionInvariant { face, what };
        let (surface, wall) = Self::wall(body, face)?;
        let run = body.cycle_run(h1, h2).map_err(corrupt_he)?;
        let mut arcs = run_loop_arcs(body, face, (surface, &wall), &run, band)?;
        let chord = match closing {
            Some(spec) => {
                let (t0, t1) = (spec.param_start, spec.param_end);
                match spec.carrier.curve() {
                    // The chord's locus, read in either sense: the arc
                    // its evidence was taken on.
                    geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_) => {
                        wall.certified_arc(arc.cloned(), band)
                    }
                    closed_form => wall
                        .closed_form_arc(closed_form, (t0, t1), band)
                        .map_err(|diag| JoinError::Escalated { face, diag })?,
                }
                .ok_or_else(|| ring_island_unread(face, surface))?
            }
            None if !matches!(
                wall.carrier,
                Carrier::Quadric(Quadric::Cylinder { .. } | Quadric::Cone { .. })
            ) =>
            {
                return Err(invariant(
                    "a sphere, spheroid, torus or spline ring run is closed by a straight chord \
                     (the section lanes mint an arc on each)",
                ));
            }
            None => {
                let (from, to) = Self::straight_chord(body, (h1, h2))?;
                LoopArc::segment(wall.point(from), wall.point(to))
            }
        };
        arcs.push(chord);
        let on = arcs.len() - 1;
        let at = wall.arrival(Self::along_chord(body, (h1, h2), closing, None)?);
        Self::arriving(body, face, (wall, arcs.into(), on), at, band)
    }

    /// The ends of the straight chord from `h2`'s site back to `h1`'s.
    fn straight_chord(
        body: &Body<T>,
        (h1, h2): (HalfEdgeKey, HalfEdgeKey),
    ) -> Result<(Point3<T>, Point3<T>), JoinError> {
        let half = |he| body.get_half_edge(he).ok_or_else(|| corrupt_he(he));
        let at = |v| body.resolve_vertex_point(v, Proven);
        Ok((at(half(half(h2)?.next)?.start), at(half(h1)?.start)))
    }

    /// [`Self::along`] of the chord that closes `run`: `closing`, or for
    /// `None` the straight one.
    fn along_chord(
        body: &Body<T>,
        run: (HalfEdgeKey, HalfEdgeKey),
        closing: Option<&EdgeCurveSpec<T>>,
        share: Option<u32>,
    ) -> Result<Arrival<T>, JoinError> {
        let Some(spec) = closing else {
            let (from, to) = Self::straight_chord(body, run)?;
            let q = match share {
                None => from.mid(to),
                Some(share) => from + (to - from) * (T::integer(share) / T::integer(100)),
            };
            return Ok((q, to - from));
        };
        let (t0, t1) = (spec.param_start, spec.param_end);
        let (t, q) = match share {
            None => (geom::mid_param(t0, t1), spec.carrier.mid_point(t0, t1)),
            Some(share) => {
                let t = T::station(t0, t1, share, 100_u32);
                (t, spec.carrier.eval(t))
            }
        };
        Ok((q, spec.carrier.deriv(t) * (t1 - t0)))
    }

    /// This reading with its paths arriving at the closing chord's point at
    /// `share` hundredths of its span ([`Self::beside_the_middle`]).
    fn aimed_beside(
        &self,
        (body, face): (&Body<T>, FaceKey),
        (run, closing): ((HalfEdgeKey, HalfEdgeKey), Option<&EdgeCurveSpec<T>>),
        share: u32,
        band: Band,
    ) -> Result<Result<Self, Indeterminate>, JoinError> {
        let at = Self::along_chord(body, run, closing, Some(share))?;
        // The closing chord's arc is the curve's last.
        let on = self.arcs.len() - 1;
        let curve = (self.wall.clone(), std::sync::Arc::clone(&self.arcs), on);
        Self::arriving(body, face, curve, self.wall.arrival(at), band)
    }

    /// **The winding read off the paths to the closing chord at each of
    /// [`OFF_THE_MIDDLE`]**, `run` and `closing` the ones this reading was made
    /// of ([`Self::closed_by`]). `Ok(None)` where neither place tells.
    ///
    /// Each place answers for the whole chord where the chord crosses its run
    /// nowhere between its ends. The callers' chords run from one site to the
    /// next along a section, which is meant to leave no crossing between, but
    /// nothing reads that here or there. So **both places are asked, and
    /// where both tell they must agree**: on a chord that crosses its run
    /// between them they tell the two sides.
    ///
    /// # Errors
    ///
    /// [`JoinError::SectionInvariant`] where they do not agree;
    /// [`JoinError::RingIslandUnread`] where a path is offered to neither.
    fn beside_the_middle(
        &self,
        (body, face): (&Body<T>, FaceKey),
        (run, closing): ((HalfEdgeKey, HalfEdgeKey), Option<&EdgeCurveSpec<T>>),
        band: Band,
    ) -> Result<Result<Option<Sign>, Indeterminate>, JoinError>
    where
        T: geom_brep::ScalarLanes,
    {
        let (mut told, mut undecided) = (None, None);
        let (mut unread, mut offered) = (None, false);
        for share in OFF_THE_MIDDLE {
            let wound = match self.aimed_beside((body, face), (run, closing), share, band) {
                Ok(Ok(island)) => island.winding(body, face, band),
                Ok(Err(diag)) => Ok(Err(diag)),
                Err(e) => Err(e),
            };
            match wound {
                Err(e @ JoinError::RingIslandUnread { .. }) => {
                    unread.get_or_insert(e);
                    continue;
                }
                Err(e) => return Err(e),
                Ok(Err(diag)) => {
                    undecided.get_or_insert(diag);
                }
                Ok(Ok(None)) => {}
                Ok(Ok(Some(sign))) if told.is_some_and(|before| before != sign) => {
                    return Err(JoinError::SectionInvariant {
                        face,
                        what: "an island's closing chord reads two sides at two places along it: \
                               it crosses the run it closes",
                    });
                }
                Ok(Ok(Some(sign))) => told = Some(sign),
            }
            offered = true;
        }
        match (told, undecided, unread) {
            (Some(sign), ..) => Ok(Ok(Some(sign))),
            (None, Some(diag), _) => Ok(Err(diag)),
            (None, None, Some(e)) if !offered => Err(e),
            (None, None, _) => Ok(Ok(None)),
        }
    }

    /// This reading with its paths arriving at the middle of `he`'s edge,
    /// `he` one of the half-edges `run` that it was made of
    /// ([`Self::closed_by`]). `None` where no path can arrive there: a null
    /// edge, or a middle not decided off a cone's apex or a torus's axis,
    /// or with no foot on a spline wall.
    fn aimed_at(
        &self,
        (body, face): (&Body<T>, FaceKey),
        (run, he): (&[HalfEdgeKey], HalfEdgeKey),
        band: Band,
    ) -> Result<Option<Self>, JoinError> {
        let Some(at) = Self::along(body, he, None)? else {
            return Ok(None);
        };
        // The run's arcs come first in the curve, the closing chord's last.
        let on = Self::arcs_before(body, run, he);
        let curve = (self.wall.clone(), std::sync::Arc::clone(&self.arcs), on);
        match Self::arriving(body, face, curve, self.wall.arrival(at), band) {
            Ok(Ok(island)) => Ok(Some(island)),
            Ok(Err(_)) | Err(JoinError::RingIslandUnread { .. }) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// `face`'s surface, and as the paths read it.
    fn wall(
        body: &Body<T>,
        face: FaceKey,
    ) -> Result<(&geom::Surface<T>, RingWall<'_, T>), JoinError> {
        let surface = body
            .face(face)
            .ok_or_else(|| corrupt_face(face))?
            .expect_described();
        let wall = RingWall::of(surface).ok_or_else(|| ring_island_unread(face, surface))?;
        Ok((surface, wall))
    }

    /// The reading of the closed curve `arcs`, the paths arriving at its
    /// point `q` on the arc `arrives_on`, where it travels along `travel`,
    /// all as `wall` holds them: the left normal there is `face`'s outward normal crossed with `travel`
    /// ([`CarrierPath::lean`]). An escalation where `q` is not decided
    /// off a cone's apex or a torus's axis.
    fn arriving(
        body: &Body<T>,
        face: FaceKey,
        (wall, arcs, arrives_on): (RingWall<'_, T>, std::sync::Arc<[LoopArc<T>]>, usize),
        (q, travel): Arrival<T>,
        band: Band,
    ) -> Result<Result<Self, Indeterminate>, JoinError> {
        let view = body.face(face).ok_or_else(|| corrupt_face(face))?;
        let unread = || ring_island_unread(face, view.expect_described());
        match &wall.carrier {
            Carrier::Quadric(quadric) => match quadric.off_apex(q, band) {
                Ok(true) => {}
                Ok(false) => return Err(unread()),
                Err(diag) => return Ok(Err(diag)),
            },
            Carrier::Wall(spline) => {
                if !spline.has_foot(q.map(Real::without_tangent)) {
                    return Err(unread());
                }
            }
        }
        Ok(Ok(Self {
            wall: wall.into_owned(),
            arcs,
            arrives_on,
            q,
            sense: view.sense(),
            travel,
        }))
    }

    /// **The reading of a walled-off face's outer loop as an island closed
    /// by itself**: the whole loop. The paths arrive at the chord's
    /// midpoint, away from every vertex, and the left normal is read there
    /// along the loop's direction of travel. An escalation where that point
    /// is not decided off a cone's apex or a torus's axis.
    ///
    /// # Errors
    ///
    /// [`JoinError::RingIslandUnread`] on a face [`RingWall::of`] does not
    /// read; [`JoinError::SectionInvariant`] where the outer loop does not
    /// run over `chord`, or it carries no certified curve.
    pub(crate) fn of_closed_loop(
        body: &Body<T>,
        WalledOff { face, chord }: WalledOff,
        band: Band,
    ) -> Result<Result<Self, Indeterminate>, JoinError> {
        let invariant = |what| JoinError::SectionInvariant { face, what };
        let (surface, wall) = Self::wall(body, face)?;
        let cycle = outer_cycle(body, face)?
            .ok_or(invariant("a face a chord walls off is bounded by no cycle"))?;
        let on = |&&he: &&HalfEdgeKey| body.get_half_edge(he).is_some_and(|h| h.edge == chord);
        let &he = cycle
            .iter()
            .find(on)
            .ok_or(invariant("a face a chord walls off is not bounded by it"))?;
        let at = Self::along(body, he, None)?
            .ok_or(invariant("a closed loop's edge carries no certified curve"))?;
        let arcs = run_loop_arcs(body, face, (surface, &wall), &cycle, band)?;
        let on = Self::arcs_before(body, &cycle, he);
        let at = wall.arrival(at);
        Self::arriving(body, face, (wall, arcs.into(), on), at, band)
    }

    /// The point of `he`'s edge at `share` hundredths of its span, its midpoint for
    /// `None`, and the loop's direction of travel there; `None` for an edge
    /// with no certified curve.
    fn along(
        body: &Body<T>,
        he: HalfEdgeKey,
        share: Option<u32>,
    ) -> Result<Option<Arrival<T>>, JoinError> {
        let h = body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?;
        let edge = body.linked_edge(h.edge, EntityId::HalfEdge(he), "edge");
        let Some(curve) = edge.certified() else {
            return Ok(None);
        };
        let (t0, t1) = curve.params();
        let forward = if he == edge.record().he_plus {
            T::one()
        } else {
            -T::one()
        };
        let (t, q) = match share {
            None => (geom::mid_param(t0, t1), curve.carrier().mid_point(t0, t1)),
            Some(share) => {
                let t = T::station(t0, t1, share, 100_u32);
                (t, curve.carrier().eval(t))
            }
        };
        let travel = curve.carrier().deriv(t) * ((t1 - t0) * forward);
        Ok(Some((q, travel)))
    }

    /// The place of `he`'s arc among [`run_loop_arcs`]' of `cycle`.
    fn arcs_before(body: &Body<T>, cycle: &[HalfEdgeKey], he: HalfEdgeKey) -> usize {
        cycle
            .iter()
            .take_while(|&&at| at != he)
            .filter(|&&at| arc_curve(body, at).is_some())
            .count()
    }

    /// **Every reading of `face`'s outer loop as an island closed by
    /// itself** ([`Self::of_closed_loop`]): one at the
    /// midpoint of each edge that bounds the face on one side alone, then one
    /// at each of [`OFF_THE_MIDDLE`] on each. An edge with the face on both
    /// sides has no side to tell. Each is an escalation where its point is
    /// not decided off a cone's apex or a torus's axis.
    ///
    /// # Errors
    ///
    /// [`JoinError::RingIslandUnread`] on a face or a loop the lane does not
    /// read, and where no edge's point has a foot on a spline wall;
    /// [`JoinError::SectionInvariant`] where no cycle bounds the face.
    fn of_each_edge(
        body: &Body<T>,
        face: FaceKey,
        band: Band,
    ) -> Result<Vec<Result<Self, Indeterminate>>, JoinError> {
        let (surface, wall) = Self::wall(body, face)?;
        let cycle = outer_cycle(body, face)?.ok_or(JoinError::SectionInvariant {
            face,
            what: "ring re-homing on a curved face: the run is not a cycle",
        })?;
        let arcs: std::sync::Arc<[LoopArc<T>]> =
            run_loop_arcs(body, face, (surface, &wall), &cycle, band)?.into();
        let edges = cycle
            .iter()
            .map(|&he| Ok(body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?.edge))
            .collect::<Result<Vec<_>, JoinError>>()?;
        let once: Vec<HalfEdgeKey> = cycle
            .iter()
            .zip(&edges)
            .filter(|(_, edge)| edges.iter().filter(|e| e == edge).count() == 1)
            .map(|(&he, _)| he)
            .collect();
        let shares = [None].into_iter().chain(OFF_THE_MIDDLE.map(Some));
        let mut readings = Vec::with_capacity(3 * once.len());
        let mut unread = None;
        for (share, he) in shares.flat_map(|share| once.iter().map(move |&he| (share, he))) {
            let Some(at) = Self::along(body, he, share)? else {
                continue;
            };
            let on = Self::arcs_before(body, &cycle, he);
            let closed = (wall.clone(), std::sync::Arc::clone(&arcs), on);
            match Self::arriving(body, face, closed, wall.arrival(at), band) {
                Ok(reading) => readings.push(reading),
                Err(refused @ JoinError::RingIslandUnread { .. }) => {
                    unread.get_or_insert(refused);
                }
                Err(refused) => return Err(refused),
            }
        }
        match unread {
            Some(refused) if readings.is_empty() => Err(refused),
            _ => Ok(readings),
        }
    }

    /// The winding read off the paths to `q` from every outer-loop point
    /// of `face` ([`Self::read_paths`]); `Ok(None)` where every path says
    /// nothing.
    ///
    /// # Errors
    ///
    /// [`JoinError::RingIslandUnread`] on a spline wall where no
    /// reference is offered a path (no end has a foot the wall's point
    /// is decided at): a ring the lane does not read, not a reading in
    /// which every path said nothing.
    pub(crate) fn winding(
        &self,
        body: &Body<T>,
        face: FaceKey,
        band: Band,
    ) -> Result<Result<Option<Sign>, Indeterminate>, JoinError>
    where
        T: geom_brep::ScalarLanes,
    {
        let mut offered = false;
        let wound = self.read_paths(body, face, band, |path| {
            offered = true;
            self.read(path, band)
        })?;
        if matches!(wound, Ok(None)) && !offered && matches!(self.wall.carrier, Carrier::Wall(_)) {
            return Err(JoinError::RingIslandUnread {
                face,
                kind: geom::SurfaceKind::Nurbs,
            });
        }
        Ok(wound)
    }

    /// The paths to `q` from every outer-loop point of `face`
    /// ([`outer_references`]), in the order they are asked, each
    /// reference's paths read by `read` until one decides ([`paths_rung`]).
    /// **Every reference is read and their answers must agree**
    /// ([`climb_agreeing`]): the island lies in the face, so every
    /// outer-loop point is on one side of it. That is the input's
    /// premise, not a theorem. The boolean's ring lane reads it
    /// mid-operation (`boolean::join`'s `ring_run_turn`), on a run of a ring
    /// of the operand's face closed by a section piece, where no gate has
    /// placed the island in the face, so the premise is read here rather
    /// than assumed. A reference set aside beside the answer is
    /// superseded.
    ///
    /// # Errors
    ///
    /// [`JoinError::SectionInvariant`] where two references decide
    /// different answers: the island leaves the face.
    pub(crate) fn read_paths<R: PartialEq>(
        &self,
        body: &Body<T>,
        face: FaceKey,
        band: Band,
        read: impl FnMut(CarrierPath<T>) -> Result<Option<R>, PathRefusal>,
    ) -> Result<Result<Option<R>, Indeterminate>, JoinError> {
        let references = outer_references(body, face, &[])?;
        self.read_paths_from(references, face, band, read)
    }

    /// [`Self::read_paths`] from the points `references`.
    fn read_paths_from<R: PartialEq>(
        &self,
        references: Vec<Point3<T>>,
        face: FaceKey,
        band: Band,
        mut read: impl FnMut(CarrierPath<T>) -> Result<Option<R>, PathRefusal>,
    ) -> Result<Result<Option<R>, Indeterminate>, JoinError> {
        let mut passed = false;
        // any-climb: pin — a_path_escalating_by_a_corner_hands_the_winding_to_the_next
        let reading = climb_agreeing::<T, _, _, _>(
            self.wall.points(references),
            |w| {
                let read = paths_rung(self.wall.carrier.paths((w, self.q), band), &mut read);
                passed |= matches!(read, Rung::Passes);
                read
            },
            |a, b| a == b,
        )
        .map(Climb::into_reading)
        .map_err(|_| JoinError::SectionInvariant {
            face,
            what: "an island's outer-loop references read different answers: the island leaves \
                   its face",
        })?;
        Ok(match settle_frames(reading, passed) {
            Ok(answer) => Ok(answer),
            Err(refusal) => Err(refusal.escalation_at(face)?),
        })
    }

    /// The winding `path` reads: its lean against the left normal
    /// (**`RingPathRead::Lean`**) and its parity across the closed
    /// curve; `None` where either is in the zero band.
    pub(crate) fn read(&self, path: CarrierPath<T>, band: Band) -> Result<Option<Sign>, PathRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        let lean = path.lean(
            &self.wall.surface,
            (self.sense.same_sense(), self.travel),
            band,
        )?;
        if lean == Sign::Zero {
            return Ok(None);
        }
        Ok(path
            .parity(&self.arcs, Some(self.arrives_on), band)?
            .map(|odd| {
                let w_left = (lean == Sign::Positive) != odd;
                if w_left {
                    Sign::Negative
                } else {
                    Sign::Positive
                }
            }))
    }
}

/// **Where on an edge a path arrives when its midpoint says nothing**, as
/// hundredths of the edge's span. A drawn hole is symmetric: from the middle of
/// the opening across the axis, every path to the midpoint of a round hole's
/// half grazes the hole's top or runs through its corners. A round hole square
/// to a ball's poles is too, at the middle of the chord that closes its rim:
/// the poles' meridians run along the rim there, and the ball's own seam sees
/// it only through the rim's one vertex. So the middle is silent just where the
/// poles or an axis stand in the edge's own symmetry. **These two points lie on no
/// symmetry of an edge, and neither is the other's mirror**, so a symmetry
/// that silences one leaves the other to tell. Thirty and sixty-three are the
/// current means: which such points are asked changes no answer ([`paths_rung`]'s
/// premise).
// work-bound: construction — where these places decide nothing, paths that turn on the way are asked, and then no side is said
const OFF_THE_MIDDLE: [u32; 2] = [30, 63];

/// The paths offered between two points ([`Carrier::paths`], or a
/// detour's [`Carrier::detours`]), read by `read` as one rung of a
/// **side ladder**: the first path that decides answers
/// ([`Rung::of_reading`]); an escalation choosing the paths is the
/// rung's kept reading.
///
/// **The premise**, which makes every side ladder [`Answering::Any`]:
/// the decided readings agree. Every reading answers one question —
/// which side of a curve a point lies on, the same whatever path or
/// point reads it. For a ring's paths it holds by construction (each
/// reads one point's side). For the points of a loop or the vertices of
/// a ring or cycle — every ladder that reads a loop's side point by
/// point cites this — it holds because the loop does not cross the
/// curve it is read against:
///
/// - **A touch switches no side.** A simple loop that meets the curve
///   only at touches that do not cross it lies on one side of it. A
///   touch at a vertex the loop shares with the curve, or at a copy of
///   one (a pinch, where the split's reduction keeps one vertex per
///   piece), reads on the curve and passes, and every other point reads
///   the one side.
/// - **A crossing would read both sides**, and the walk would answer
///   with the first. At rest that is excluded by the premise
///   `validate::ring_nesting` rests on, checked by check 9's contact
///   arms on a planar face's `Line`, `Circle` and `Ellipse` edges and
///   assumed elsewhere
///   (`work/restfront/check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges.md`).
///   Mid-operation it is excluded by the division: a vertex within the
///   zero of the cut is identified and the ring divided there, and one
///   in its band refuses (the boolean's `VertexOnFace` coincidence, the
///   split's `SliverVertex`), so a ring left a bystander ([`ChordJoiner`]'s
///   `rehome_rings`, fate's rehome) does not cross it. The premise is the
///   division's. The ladders do not check it, but for the point-in-face
///   door's ([`ring_in_run`])
///   (`work/onecopy/not-crossed-means-one-side-at-a-pinch.md`).
///
/// Under it, which decided reading is taken changes nothing.
fn paths_rung<T: Decide, R>(
    paths: Result<Vec<CarrierPath<T>>, PathRefusal>,
    mut read: impl FnMut(CarrierPath<T>) -> Result<Option<R>, PathRefusal>,
) -> Rung<R, PathRefusal> {
    let rung = |reading| Rung::of_option(reading, PathRefusal::rung);
    match paths {
        Ok(paths) => rung(climb_paths(paths, |path| rung(read(path)))),
        Err(refusal) => refusal.rung(),
    }
}

/// **A ladder over paths, or over offers of them** ([`climb`],
/// [`Answering::Any`]), whose degenerate refusal stands only where every
/// reading it rests on is degenerate. A path that passed (read in the
/// zero band) is unanswered but no degenerate path, and a degenerate one
/// adds nothing to what the others say: so where any reading passed, a
/// refusal resting on degenerate paths alone is the pass
/// ([`PathRefusal::Frame`]). An in-band refusal stands as it is.
fn climb_paths<I: IntoIterator, A>(
    items: I,
    mut rung: impl FnMut(I::Item) -> Rung<A, PathRefusal>,
) -> Result<Option<A>, PathRefusal> {
    let mut passed = false;
    // any-climb: pin — a_path_in_band_hands_the_rung_to_the_next_path
    let reading = climb(Answering::Any, items, |item| {
        let read = rung(item);
        passed |= matches!(read, Rung::Passes);
        read
    })
    .into_reading();
    settle_frames(reading, passed)
}

/// A reading resting on degenerate paths alone, where some reading
/// passed, as the pass ([`climb_paths`]).
fn settle_frames<A>(
    reading: Result<Option<A>, PathRefusal>,
    passed: bool,
) -> Result<Option<A>, PathRefusal> {
    match reading {
        Err(PathRefusal::Frame { .. }) if passed => Ok(None),
        reading => reading,
    }
}

impl PathRefusal {
    /// **This refusal as `face`'s**: an in-band reading its escalation
    /// ([`JoinError::Escalated`]), a degenerate path
    /// [`JoinError::DegeneratePath`].
    fn at(self, face: FaceKey) -> JoinError {
        match self {
            Self::Band(diag) => JoinError::Escalated { face, diag },
            Self::Frame { site, cause } => JoinError::DegeneratePath { face, site, cause },
        }
    }

    /// [`Self::ending`] for a question that a ladder of paths refuses: one
    /// path that has no length at every member says that of none of the
    /// others, and a narrower box may offer one of them. One degenerate beside
    /// a path that passed is no refusal ([`settle_frames`]), and leaves nothing
    /// open.
    fn ending_of_all(&self) -> AttemptEnd {
        match self.ending() {
            AttemptEnd::Decided => AttemptEnd::Unsettled,
            ending => ending,
        }
    }

    /// **This refusal as a reading's escalation, or `face`'s refusal**:
    /// an in-band reading is the reading's ([`Indeterminate`], which its
    /// caller routes), and a degenerate path refuses typed
    /// ([`JoinError::DegeneratePath`]), never as an in-band reading.
    fn escalation_at(self, face: FaceKey) -> Result<Indeterminate, JoinError> {
        match self {
            Self::Band(diag) => Ok(diag),
            frame @ Self::Frame { .. } => Err(frame.at(face)),
        }
    }
}

/// One edge of a loop, as the loop runs it.
struct Leg<T: Real> {
    edge: EdgeKey,
    carrier: geom_brep::StatedCurve<T>,
    params: (T, T),
    forward: bool,
}

impl<T: Decide> Leg<T> {
    /// Where the leg starts and ends.
    fn ends(&self) -> (Point3<T>, Point3<T>) {
        let (a, b) = (
            self.carrier.eval(self.params.0),
            self.carrier.eval(self.params.1),
        );
        if self.forward { (a, b) } else { (b, a) }
    }

    /// **How far `other` can lie from this leg's curve, and how far along it
    /// `other` runs, signed**: `None` where the two run along no one curve
    /// that is read here (**`RingPathRead::OneCurve`**). Two carriers of one
    /// statement are one curve; two lines are read at `other`'s ends, two
    /// conics by [`geom::Conic::pairing_gap`], and two splines of one basis by
    /// their poles ([`geom::NurbsCurve3::poles_apart`]), run the same way or one
    /// of them reversed: a line of a screw's wall's chart is stated once by the
    /// sweep that built it and once by a section along it, whose chord may run
    /// against the edge.
    fn along(&self, other: &Self, band: Band) -> Result<Option<(T, T)>, Indeterminate> {
        let read = self.gap_and_run(other);
        let Some((gap, run)) = read else {
            return Ok(None);
        };
        let apart =
            decide(RingPathRead::OneCurve, Margin::of(gap), band).map_err(Escalation::erased)?;
        Ok((apart != Sign::Positive).then_some((gap, run)))
    }

    /// [`Self::along`]'s two lengths; `None` for a pair of kinds it does not
    /// read as one curve.
    fn gap_and_run(&self, other: &Self) -> Option<(T, T)> {
        let signed = |run: T| if other.forward { run } else { -run };
        let (t0, t1) = other.params;
        let (one, two) = (self.carrier.curve(), other.carrier.curve());
        if let (Some(line), Some(_)) = (one.as_line(), two.as_line()) {
            let (a, b) = other.ends();
            let gap = line.distance(a).max(line.distance(b));
            return Some((gap, (b - a).dot(line.dir.get())));
        }
        if let (Some(c), Some(d)) = (one.conic(), two.conic()) {
            let gap = if self.carrier.states_as(&other.carrier) {
                T::zero()
            } else {
                c.pairing_gap(d)
            };
            let turn = c.axis().dot(d.axis());
            let way = turn.select_le_zero(-T::one(), T::one());
            return Some((gap, signed((t1 - t0) * way) * c.speed_hi()));
        }
        let (gap, (a, b)) = if self.carrier.states_as(&other.carrier) {
            let named = |t| self.carrier.param_of(&other.carrier, t);
            (T::zero(), (named(t0)?, named(t1)?))
        } else if let (geom::Curve3::Nurbs(one), geom::Curve3::Nurbs(two)) = (one, two) {
            // A copy of an edge that runs against it is its curve reversed. It
            // is asked only where the two have no one basis as they stand. On
            // knots even about nought both ways have one, and a copy run back
            // is then read as far off: the piece it bounds is not called thin,
            // and is kept. A screw's chart starts at nought, so none of its
            // lines has such knots.
            let as_stated = one.poles_apart(two).map(|gap| (gap, (t0, t1)));
            as_stated.or_else(|| {
                let gap = one.poles_apart(&two.reversed())?;
                Some((gap, (T::zero() - t0, T::zero() - t1)))
            })?
        } else {
            return None;
        };
        let (s0, s1) = self.params;
        let arc = geom_brep::extent::edge_arc_sup(one, s0, s1).length();
        Some((gap, signed(b - a) * arc / (s1 - s0).abs()))
    }

    /// How near the leg comes to `p`, from below; `None` where its arc has no
    /// cover.
    fn nearest(&self, p: Point3<T>) -> Option<T> {
        // cover-reader: refuses — a looser cover comes nearer, so a ring clear of a piece of no width is not read as clear, and no side is said
        crate::cover::arc_nearest(self.carrier.curve(), self.params, p)
    }
}

/// **A face's outer loop, read for its width.** A loop is thin where its edges
/// fall into curves along each of which it runs as far one way as the other. A
/// chord minted on a copy of the edge beside it walls off such a piece, and
/// so does one a hair from that edge, since the null edges at its ends have no
/// length.
///
/// On a sphere such a loop may as well bound all the rest: a whole ball's face
/// has one, its seam up and back. An edge the face has on both sides, alone or
/// clear of the others by more than the loop is wide, tells: a disc about its
/// middle is the face's but for the edge, so the face is not what lies between.
struct LoopLegs<T: Real>(Vec<Leg<T>>);

impl<T: Decide> LoopLegs<T> {
    /// The edges of `face`'s outer loop that have a length.
    fn of(body: &Body<T>, face: FaceKey) -> Result<Self, JoinError> {
        let cycle = outer_cycle(body, face)?.unwrap_or_default();
        let legs = cycle.into_iter().map(|he| {
            let edge = body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?.edge;
            let data = body.linked_edge(edge, EntityId::HalfEdge(he), "edge");
            Ok(data.certified().map(|curve| Leg {
                edge,
                carrier: curve.stored_carrier().clone(),
                params: curve.params(),
                forward: he == data.record().he_plus,
            }))
        });
        let legs = legs.filter_map(Result::transpose);
        Ok(Self(legs.collect::<Result<_, JoinError>>()?))
    }

    /// **How far a point of the face can lie from its edges, where the face is
    /// the piece between them**: how far apart the edges on one curve lie, and
    /// what is left of the runs along it. `None` where the loop is not thin
    /// (**`RingPathRead::RunsBack`**: that width is past the band), or an edge
    /// on both sides of the face says it is not that piece
    /// (**`RingPathRead::ClearOfThePiece`**).
    fn sliver_width(&self, band: Band) -> Result<Option<T>, Indeterminate> {
        // The first leg along each curve, the farthest another lies from it,
        // and the runs along it.
        let mut curves: Vec<(&Leg<T>, T, T)> = Vec::new();
        for leg in &self.0 {
            let mut place = None;
            for (at, &(first, ..)) in curves.iter().enumerate() {
                // question-mark: which — the curve that this edge runs along is the first that holds it, and one in band may be it
                if let Some(on) = first.along(leg, band)? {
                    place = Some((at, on));
                    break;
                }
            }
            match place {
                Some((at, (gap, run))) => {
                    let curve = &mut curves[at];
                    curve.1 = curve.1.max(gap);
                    curve.2 = curve.2 + run;
                }
                None => {
                    let Some((gap, run)) = leg.gap_and_run(leg) else {
                        return Ok(None);
                    };
                    curves.push((leg, gap, run));
                }
            }
        }
        if curves.is_empty() {
            return Ok(None);
        }
        let width = curves
            .iter()
            .fold(T::zero(), |width, &(_, gap, run)| width + gap + run.abs());
        let wide =
            decide(RingPathRead::RunsBack, Margin::of(width), band).map_err(Escalation::erased)?;
        if wide == Sign::Positive {
            return Ok(None);
        }
        // One edge up and back, both halves of it, has the face on either
        // side and nothing else on its outline: the face is all round it, a
        // whole ball's or a lemon's. A chord's sliver is not one: it runs back
        // along the chord, another edge. A cone's or a torus's one face has
        // more edges than its seam on its outline.
        if let [out, back] = &self.0[..]
            && out.edge == back.edge
        {
            return Ok(None);
        }
        let twice = self.0.iter().enumerate().filter(|&(i, leg)| {
            let again = |other: &Leg<T>| other.edge == leg.edge;
            self.0[..i].iter().any(again)
        });
        let round = twice.filter_map(|(_, leg)| {
            let (t0, t1) = leg.params;
            let middle = leg.carrier.curve().mid_point(t0, t1);
            Self::nearest(self.0.iter().filter(|other| other.edge != leg.edge), middle)
        });
        Ok(match round.reduce(Real::max) {
            Some(clear) if Self::clear(clear, width, band)? == Sign::Positive => None,
            _ => Some(width),
        })
    }

    /// How near `legs` come to `p`, from below; `None` for no leg, and where
    /// one is not read.
    fn nearest<'a>(legs: impl Iterator<Item = &'a Leg<T>>, p: Point3<T>) -> Option<T>
    where
        T: 'a,
    {
        let near: Option<Vec<T>> = legs.map(|leg| leg.nearest(p)).collect();
        near?.into_iter().reduce(Real::min)
    }

    /// Whether `near` is past `width` (**`RingPathRead::ClearOfThePiece`**).
    fn clear(near: T, width: T, band: Band) -> Result<Sign, Indeterminate> {
        decide(
            RingPathRead::ClearOfThePiece,
            Margin::of(near - width),
            band,
        )
        .map_err(Escalation::erased)
    }

    /// **Where a ring through `points` lies that is clear of this loop, a piece
    /// of no width**: [`RingSide::Out`] of it, or [`RingSide::Tied`] where
    /// `rest`, the face that was left, has no width either; `None` where
    /// nothing is said.
    fn side(
        &self,
        rest: &Self,
        points: &[Point3<T>],
        band: Band,
    ) -> Result<Option<RingSide>, Indeterminate> {
        let Some(width) = self.sliver_width(band)? else {
            return Ok(None);
        };
        let (side, width, more) = match rest.sliver_width(band)? {
            None => (RingSide::Out, width, &[][..]),
            Some(other) => (RingSide::Tied, width.max(other), &rest.0[..]),
        };
        let legs = || self.0.iter().chain(more);
        let near = points.iter().filter_map(|&p| Self::nearest(legs(), p));
        let Some(near) = near.reduce(Real::max) else {
            return Ok(None);
        };
        let clear = Self::clear(near, width, band)?;
        Ok((clear == Sign::Positive).then_some(side))
    }
}

/// **Whether one of two `pieces` is decided to have width**
/// ([`LoopLegs::sliver_width`]): `Ok(false)` where both are decided to have
/// none; the inner refusal is the ladder's.
fn either_has_width<T: Decide>(
    body: &Body<T>,
    pieces: [FaceKey; 2],
    band: Band,
) -> Result<Result<bool, PathRefusal>, JoinError> {
    let [a, b] = pieces.map(|piece| LoopLegs::of(body, piece));
    // any-climb: pin — a_width_in_band_is_passed_for_the_other_pieces
    let read = climb(Answering::Any, [a?, b?], |legs| {
        let width = legs.sliver_width(band).map_err(PathRefusal::Band);
        let wide = width.map(|width| width.is_none().then_some(()));
        Rung::of_option(wide, PathRefusal::rung)
    });
    Ok(read.into_reading().map(|wide| wide.is_some()))
}

/// A point of an edge that a path arrives at, and the loop's direction of
/// travel there.
type Arrival<T> = (Point3<T>, Vec3<T>);

/// The ways [`path_ring_side`] reads a ring's side, in the order they are
/// asked.
enum SideReading {
    /// On a spline wall, whether the new piece alone has no width and the ring
    /// is clear of it. It says what [`Self::Width`] would, before the paths,
    /// each of which is dear there and none of which decides beside such a
    /// piece. In band, or with the ring tied between two such pieces, it
    /// says nothing.
    Sliver,
    /// The paths from the ring's vertices to the new piece's edges
    /// ([`side_by_paths`]).
    Vertices,
    /// Those from the middles of the ring's own edges ([`ring_middles`]).
    Middles,
    /// Its having no width ([`LoopLegs::side`]).
    Width,
}

/// [`ring_side`] on a cylinder, a sphere, a spheroid, a cone, a torus or a spline
/// face, without a chart: whether `ring` lies inside `newf`'s outer loop
/// (the run a `mef` just walled off), read off that loop alone. A path
/// ([`Carrier::paths`]) from a ring vertex to a point of one of the
/// loop's edges, its midpoint first, says which side of the loop the vertex lies on, by the side
/// it arrives from and its parity across the loop on the way
/// ([`IslandReading::read`]), and the face lies on the loop's left under
/// its outward normal (S10, tier 3's check 6). A loop that ran the other way
/// would read as the mirror of its piece, every ring on the wrong side; the
/// join makes none (`boolean::join`'s `RoleLane::resolve`,
/// [`ChordJoiner::place_piece`]).
///
/// No point of the piece that was left is asked for: its whole boundary may
/// lie on `newf`'s, as a hole's half does whose wall seam runs through the
/// hole, and then no point of it is outside.
///
/// **A piece of no width holds no ring** ([`LoopLegs`]), asked where no path
/// decides, and on a spline wall before any path: every path to one of its
/// edges arrives on the edge beside it too, and says nothing. A tool's side on
/// a wall's seam walls one off, or a hair from it. A ring farther from its
/// edges than it is wide is on `oldf`, where `oldf` is not thin too. Where both
/// are (a ball cut from pole to pole along its seam) either may be the one
/// between the edges, and the other all the rest: a ring clear of both is
/// [`RingSide::Tied`] between them.
///
/// A path with a reading in the zero band says nothing and the next path,
/// vertex or edge is asked: one that starts on the run does, so a ring
/// vertex on the run never decides. A ring may have every vertex there, where
/// a tool's corners stand inside the run's edges, and then the paths start at
/// the middles of its own edges. A path with a reading in the escalation
/// band says nothing either; the first escalation escalates only where
/// nothing decides. After the plain paths from every point, the detours
/// ([`Carrier::detours`]) are asked, steered by the midpoint of each run edge
/// with a certified curve: where the ring's vertices and the loop's points
/// share every azimuth and height with run vertices, as on coaxial revolves'
/// walls, every plain path runs through one. A ring nothing decides is
/// [`RingSide::Unsaid`].
///
/// **The ring does not cross the run**, at any member of a box. That is the
/// division's premise ([`paths_rung`]), and nothing here checks it: a ring that
/// did cross would go by the first path that decides, and no reading would be
/// left open to say so. Under it the side is the ring's and not the path's, so
/// the first path that decides speaks for the whole ring.
///
/// **So it is one question, and the record holds its answer alone**
/// (**`RingPathRead::RingSide`**, [`ask_in_turn`]), and not what gave it: a
/// member decides by a path that its box leaves in band. A path left in band
/// is dropped for the answer behind it, so that answer has to be every
/// member's:
///
/// - **A side** is. A later path reads the same side, and a ring clear of a
///   piece of no width is outside it by any path.
/// - **A tie** is, since no path decides at any member where neither piece has
///   width. A point of either outline is then within the zero of another of its
///   edges, and so is the end that a path arrives at. The crossing reading gives
///   an end within the zero of an edge's surface the meeting that a run joins to
///   it, however aslant the path and however far back the crossing
///   ([`geom_brep::curve_face::cross()`]'s end rule), and a meeting at an end
///   says nothing.
/// - **No side said** is where every path and the width passed, none in band.
///
/// What a path that passed left undecided on the way stays beside the answer.
///
/// The parity does not depend on the path on any of these kinds
/// (`crate::ring_path`'s module docs: on a cylinder, an annulus, two closed
/// curves cross an even number of times), so a run edge of any carrier the
/// lane reads, a spline chord's included, is read as a loop arc and never
/// through a chart image.
fn path_ring_side<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (oldf, newf): (FaceKey, FaceKey),
    ring: LoopKey,
    band: Band,
) -> Result<RingSide, JoinError> {
    let points = loop_points(body, ring)?;
    let side = |side| match side {
        Sign::Negative => RingSide::In,
        _ => RingSide::Out,
    };
    let paths_from = |points: &[_]| {
        side_by_paths(body, newf, points, band).map(|read| read.map(|said| said.map(side)))
    };
    let [new, old] = [LoopLegs::of(body, newf)?, LoopLegs::of(body, oldf)?];
    let spline = (body.face(newf).ok_or_else(|| corrupt_face(newf))?)
        .expect_described()
        .spline_chart()
        .is_some();
    let read = || {
        // any-climb: pin — a_path_in_band_hands_the_side_to_the_width
        climb(
            Answering::Any,
            [
                SideReading::Sliver,
                SideReading::Vertices,
                SideReading::Middles,
                SideReading::Width,
            ],
            |reading| {
                let read = match reading {
                    SideReading::Sliver if !spline => return Rung::Passes,
                    SideReading::Sliver => {
                        let read = new.side(&old, &points, band);
                        Ok(Ok(read
                            .ok()
                            .flatten()
                            .filter(|&side| side == RingSide::Out)))
                    }
                    SideReading::Vertices => paths_from(&points),
                    SideReading::Middles => {
                        ring_middles(body, ring).and_then(|middles| paths_from(&middles))
                    }
                    SideReading::Width => {
                        Ok(new.side(&old, &points, band).map_err(PathRefusal::Band))
                    }
                };
                let read = match read {
                    Ok(read) => read,
                    Err(fault) => return Rung::Aborts(Err(fault)),
                };
                Rung::of_option(read.map(|side| side.map(Ok)), PathRefusal::rung)
            },
        )
        .into_reading()
    };
    let asked = |()| match read().map(Option::transpose) {
        Ok(Ok(side)) => Ok(Answered::<_, ()>::bare(side.unwrap_or(RingSide::Unsaid))),
        Ok(Err(fault)) => Err((Box::new(fault), Err(Aborts))),
        Err(refusal) => {
            let ending = refusal.ending_of_all();
            Err((Box::new(refusal.at(newf)), Ok(ending)))
        }
    };
    ask_in_turn(RingPathRead::RingSide, [()], asked, |&(_, ending)| ending)
        .map(|said| said.answer)
        .map_err(|(refusal, _)| *refusal)
}

/// **Whether `ring`, a loop of `oldf`, lies on `newf`'s side** of an edge
/// that just parted the two on a curved wall ([`path_ring_side`]); `None`
/// where no path decides.
///
/// # Errors
///
/// [`path_ring_side`]'s, and a wall it does not read.
pub(crate) fn ring_on_the_new_side<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (oldf, newf): (FaceKey, FaceKey),
    ring: LoopKey,
    band: Band,
) -> Result<Option<bool>, JoinError> {
    Ok(match path_ring_side(body, (oldf, newf), ring, band)? {
        RingSide::In => Some(true),
        RingSide::Out => Some(false),
        RingSide::Unsaid | RingSide::Tied => None,
    })
}

/// **A ring's side by the paths from its `points` to `newf`'s edges**
/// ([`path_ring_side`]): [`Sign::Negative`] for inside.
///
/// # Errors
///
/// [`IslandReading::of_each_edge`]'s; the inner refusal is the ladder's.
fn side_by_paths<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    newf: FaceKey,
    points: &[Point3<T>],
    band: Band,
) -> Result<Result<Option<Sign>, PathRefusal>, JoinError> {
    let islands = IslandReading::of_each_edge(body, newf, band)?;
    let run = body.get_face(newf).ok_or_else(|| corrupt_face(newf))?.outer;
    let guides = edge_midpoints(body, &loop_edges(body, run)?)?;
    let rung = |reading| Rung::of_option(reading, PathRefusal::rung);
    let plain = islands.iter().map(|island| (island, false));
    let round = islands.iter().map(|island| (island, true));
    Ok(climb_paths(plain.chain(round), |(island, detours)| {
        let island = match island {
            Ok(island) => island,
            Err(diag) if detours => return PathRefusal::Band(*diag).rung(),
            Err(_) => return Rung::Passes,
        };
        let read = |paths| paths_rung(paths, |path| island.read(path, band));
        rung(if detours {
            let steered = points.iter().flat_map(|&p| {
                guides.iter().flat_map(move |&guide| {
                    let (p, guide) = (island.wall.point(p), island.wall.point(guide));
                    island.wall.carrier.detours((p, island.q), guide, band)
                })
            });
            climb_paths(steered, read)
        } else {
            let straight = points.iter().map(|&p| {
                let ends = (island.wall.point(p), island.q);
                island.wall.carrier.paths(ends, band)
            });
            climb_paths(straight, read)
        })
    }))
}

/// **The chord of a section segment that is an edge of this solid**
/// ([`JoinLane::AlongEdge`], `segment` naming that edge): the other
/// copy of the edge, so its curve is the edge's own, from `u1` to `u2`
/// (the edge's endpoints' copies, at its endpoints' points) — never a
/// section the lane would compute from the germ's face pair, which may
/// be two faces on one carrier, or meet in no conic. Its spec is the
/// edge's own at rest, of every carrier kind, so the copy carries the
/// edge's description and not a construction's stand-in, except beside a
/// spline, where a line or a circle is minted as the join's scaffold (the
/// body below): it is run
/// back where the chord runs against the edge ([`run_back`]), and a
/// description no chord states is re-stated in the chart of the face it
/// divides ([`chord_description`]) (a closed edge's copy is
/// [`closed_edge_spec`]'s, in every lane). The boolean takes this lane on both
/// solids for an edge of both, and on the edge's solid alone for a
/// conic edge of one lying in a face of the other whose pair has no
/// section lane (a tube's rim on a ball). `None` on every other lane:
/// there a segment along an edge of one solid lies in a face of the
/// other, whose lane computes the section the chord takes (the rod's
/// ruling, a lens rim on a wall).
///
/// `segment`, `u1` and `u2` are keys the join carries, so one that no
/// longer resolves refuses typed. Past them, the
/// segment's curve and halves are links, mid-operation
/// ([`crate::live::OPERATORS_KEEP_LINKS`]): a miss panics, and a torn
/// curve is not an uncertified one.
fn along_edge_spec<T: Decide>(
    body: &Body<T>,
    lane: &JoinLane<'_, T>,
    segment: Option<EdgeKey>,
    face: FaceKey,
    u1: VertexKey,
    u2: VertexKey,
) -> Result<Option<EdgeCurveSpec<T>>, JoinError> {
    let (JoinLane::AlongEdge, Some(edge)) = (lane, segment) else {
        return Ok(None);
    };
    for v in [u1, u2] {
        body.get_vertex(v).ok_or(JoinError::SectionInvariant {
            face,
            what: "a chord end along the segment's edge no longer resolves",
        })?;
    }
    let e = body.edge(edge).ok_or(JoinError::SectionInvariant {
        face,
        what: "the segment's edge no longer resolves",
    })?;
    let CurveGeom::Certified(curve) = e.curve() else {
        return Err(JoinError::SectionInvariant {
            face,
            what: "the segment's edge carries no certified curve",
        });
    };
    // The chord starts at the copy of whichever end of the edge null
    // edges tie `u1` to; the curve runs from its `he_plus` start.
    let (e_start, e_end) = crate::query::edge_ends(body, edge);
    let forward = match (
        same_site(body, face, (u1, e_start))?,
        same_site(body, face, (u1, e_end))?,
    ) {
        (true, false) => true,
        (false, true) => false,
        _ => {
            return Err(JoinError::SectionInvariant {
                face,
                what: "a chord end along the segment's edge is tied to neither or both of the \
                       edge's ends",
            });
        }
    };
    let surface = body
        .get_face(face)
        .ok_or_else(|| corrupt_face(face))?
        .surface;
    // Beside a spline (a description naming a spline wall, or a chord
    // dividing a spline face) the mint certifies no pair or chart image
    // the copy could restate: there a line or a circle is still minted as
    // the join's scaffold. The describe pass re-states a scaffold only
    // between a recorded merge skip's faces; anywhere else tier 3 refuses
    // it (`ScaffoldAtRest`)
    // (`work/heldrecords/a-chord-beside-a-spline-wall-is-minted-on-a-scaffold.md`).
    let own = curve.restated_spec();
    let spline = |k: geom_brep::SurfaceKey| {
        body.get_surface(k)
            .is_ok_and(|s| !geom_brep::is_analytic(s))
    };
    let beside_spline = spline(surface)
        || match &own.description {
            geom_brep::EdgeDescriptionSpec::Intersection { pair, .. }
            | geom_brep::EdgeDescriptionSpec::TangentIntersection { pair, .. } => {
                pair.keys().iter().any(|&k| spline(k))
            }
            geom_brep::EdgeDescriptionSpec::Chart { surface, .. } => spline(*surface),
            _ => false,
        };
    let (t0, t1) = (own.param_start, own.param_end);
    let copy = match own.carrier.curve() {
        geom::Curve3::Line(_) if beside_spline => {
            EdgeCurveSpec::segment_of_line(own.carrier.clone(), t0, t1)
        }
        geom::Curve3::Circle(..) if beside_spline => {
            EdgeCurveSpec::arc_of_circle(own.carrier.clone(), t0, t1)
        }
        _ => Some(own),
    }
    .ok_or(JoinError::SectionInvariant {
        face,
        what: "a segment edge's scaffold does not state",
    })?;
    if forward {
        Ok(Some(EdgeCurveSpec {
            description: chord_description(&copy.description, face, Some(surface))?,
            ..copy
        }))
    } else {
        run_back(&copy, face, Some(surface)).map(Some)
    }
}

/// **A segment's chord along a closed edge** ([`JoinPlan`]'s `closed`):
/// the edge's whole turn on its own carrier, a circle or an ellipse, in
/// every lane — the segment is the edge, so no section is asked — run
/// the way the chord's `mef` `site` needs
/// ([`closed_chord_runs_forward`]). It is stated in the chart of the
/// face it divides, on which it lies.
fn closed_edge_spec<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    face: FaceKey,
    site: ChordSite,
) -> Result<Option<EdgeCurveSpec<T>>, JoinError> {
    let invariant = |what| JoinError::SectionInvariant { face, what };
    let e = body
        .edge(edge)
        .ok_or(invariant("the segment's edge no longer resolves"))?;
    let CurveGeom::Certified(curve) = e.curve() else {
        return Err(invariant("the segment's edge carries no certified curve"));
    };
    if !copies_closed_edge(curve.carrier()) {
        return Err(invariant(
            "a closed segment edge that is not a circle or an ellipse",
        ));
    }
    let forward = closed_chord_runs_forward(body, edge, site, face)?;
    let surface = body
        .get_face(face)
        .ok_or_else(|| corrupt_face(face))?
        .surface;
    let turn = EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::chart(surface),
        ..curve.restated_spec()
    };
    if forward {
        Ok(Some(turn))
    } else {
        run_back(&turn, face, Some(surface)).map(Some)
    }
}

/// What `edge` holds of its curve, for a chord that copies it.
fn edge_proof<T: Real>(body: &Body<T>, edge: EdgeKey) -> Option<geom_brep::Kept<T>> {
    match body.edge(edge)?.curve() {
        CurveGeom::Certified(curve) => Some(geom_brep::Kept::of_edge(curve)),
        _ => None,
    }
}

/// **The closed carriers [`closed_edge_spec`] copies whole**: a circle
/// or an ellipse. `boolean::join`'s `site_cell` reads a closed germ
/// edge's site through this, so a one-site loop is planned only along
/// an edge this module can copy.
pub(crate) fn copies_closed_edge<T: Real>(carrier: &geom::Curve3<T>) -> bool {
    matches!(
        carrier,
        geom::Curve3::Circle(..) | geom::Curve3::Ellipse(..)
    )
}

/// **Whether `edge` is closed at the site of `u`**: both of its ends
/// are copies of that site ([`same_site`]). The one test of a closed
/// segment edge ([`JoinPlan::of`]).
fn closed_at<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    u: VertexKey,
    face: FaceKey,
) -> Result<bool, JoinError> {
    let Some((a, b)) = body.edge_vertices(edge) else {
        return Err(JoinError::SectionInvariant {
            face,
            what: "the segment's edge no longer resolves",
        });
    };
    Ok(same_site(body, face, (u, a))? && same_site(body, face, (u, b))?)
}

/// **Which way a closed edge's chord runs**, where both ends of the
/// segment's `edge` are the chord's one site: the chord is the edge's
/// whole turn, and `mef` decides only which loop each of its halves joins
/// ([`MefSite::Chords`]: the minus half bounds the new face, the run
/// from `he1` up to `he2`, and the plus half, which runs along the
/// spec, stays in the old loop). The edge's own half is the one between
/// the null edge's two halves. The loop that keeps it bounds no area:
/// it is the edge's half and the chord's beside it, and, where the
/// chord's site is the copy across the null edge from the edge's
/// vertex, the null edge's two halves too. So the chord's half there
/// runs against the edge's half. The spec therefore runs along the
/// edge's half where that half is in the new face's run, and against it
/// where it stays in the old loop: forward along the carrier where that
/// agrees with the half being `he_plus`.
fn closed_chord_runs_forward<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    site: ChordSite,
    face: FaceKey,
) -> Result<bool, JoinError> {
    let invariant = |what| JoinError::SectionInvariant { face, what };
    let ChordSite::Mef(MefSite::Chords { he1, he2 }) = site else {
        return Err(invariant(
            "a closed edge's chord planned at a site that is not two halves of one loop",
        ));
    };
    let e = body.get_edge(edge).ok_or_else(|| corrupt_edge(edge))?;
    let loop_of = |he: HalfEdgeKey| {
        body.get_half_edge(he)
            .map(|h| h.parent_loop)
            .ok_or_else(|| corrupt_he(he))
    };
    let split = loop_of(he1)?;
    // The edge's half in the split loop between the null edge's two
    // halves: a wrap edge has both of its halves in that loop.
    let between_nulls = |h: HalfEdgeKey| -> Result<bool, JoinError> {
        let d = body.get_half_edge(h).ok_or_else(|| corrupt_he(h))?;
        let (prev, next) = (d.prev, d.next);
        let edge_of = |x: HalfEdgeKey| {
            body.get_half_edge(x)
                .map(|x| x.edge)
                .ok_or_else(|| corrupt_he(x))
        };
        let null = edge_of(next)?;
        let is_null = body.edge(null).is_some_and(|n| n.curve().has_no_carrier());
        Ok(d.parent_loop == split && is_null && edge_of(prev)? == null)
    };
    let own = match (between_nulls(e.he_plus)?, between_nulls(e.he_minus)?) {
        (true, false) => e.he_plus,
        (false, true) => e.he_minus,
        _ => {
            return Err(invariant(
                "a closed edge's chord splits a loop holding other than one of its halves \
                 between the null edge's",
            ));
        }
    };
    // The run from `he1` up to `he2`, empty where they are one half.
    let mut in_run = false;
    let mut he = he1;
    for _ in 0..=body.half_edges.len() {
        if he == he2 {
            return Ok(in_run == (own == e.he_plus));
        }
        in_run |= he == own;
        he = body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?.next;
    }
    Err(invariant("a closed edge's chord run never reaches its end"))
}

/// **The site of a vertex**: every vertex null edges tie it to, itself
/// included — the copies one crossing site was split into, however
/// many null edges it holds. A null edge's two ends are the same point,
/// so the site is one point held by several vertices.
///
/// The split states the same relation a second way once its null edges
/// are gone: each copy's row names the vertex it was minted at, and
/// [`crate::Minted::root`] over [`crate::splitting::SplitNaming::vertex_copies`] chases a copy
/// to the operand vertex. Two vertices one site ties here are two that
/// read back to one original there.
///
/// Runs on bodies mid-operation. [`StaleSite`]: a vertex of the site
/// does not resolve, one of `from`, the caller's keys, or a copy a null
/// edge's attribute names, whose currency is the minting and consuming
/// operators' and no tier-1 rule's ([`crate::null::NullEdge`]), so
/// neither is proven. Past a vertex that resolves, its orbit's edges
/// ([`Body::edges_of_vertex_linked`]) and their curves are links, and a
/// miss panics ([`crate::live::OPERATORS_KEEP_LINKS`]).
pub(crate) fn null_site<T: Decide>(
    body: &Body<T>,
    from: &[VertexKey],
) -> Result<Vec<VertexKey>, StaleSite> {
    let mut site: Vec<VertexKey> = from.to_vec();
    let mut i = 0;
    while i < site.len() {
        let v = site[i];
        body.get_vertex(v).ok_or(StaleSite)?;
        for k in body.edges_of_vertex_linked(v) {
            let e = body.proven_edge(k);
            let Some(attr) = e.curve().null_scaffold() else {
                continue;
            };
            for w in [attr.below_end, attr.above_end] {
                if !site.contains(&w) {
                    site.push(w);
                }
            }
        }
        i += 1;
    }
    Ok(site)
}

/// A site holds a vertex that does not resolve ([`null_site`]): a key
/// its caller carried, or a copy a null edge's attribute names. Either
/// is the minting and consuming operators' bookkeeping, so it is a
/// kernel bug, refused typed under each caller's invariant kind with
/// [`StaleSite::WHAT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StaleSite;

impl StaleSite {
    /// The refusal text every reader of a site gives it.
    pub(crate) const WHAT: &'static str = "a null site holds a vertex that no longer resolves";
}

/// Where one of [`ChordJoiner::join`]'s two chords is minted: the
/// `mef` or `mekr` site, the matched half whose site its spec runs
/// from, and its two end vertices as that site names them.
struct ChordPlan {
    site: ChordSite,
    from: HalfEdgeKey,
    ends: (VertexKey, VertexKey),
}

/// A chord's Euler site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ChordSite {
    /// A same-loop `mef`.
    Mef(MefSite),
    /// A cross-loop `mekr`.
    Mekr(MekrSite),
}

/// What a [`JoinPlan`] reads of `(h1, h2)`:
/// whether they share a loop, and whether `h2 → between → h1` holds.
struct JoinShape {
    same_loop: bool,
    prev_adjacent: bool,
}

/// Whether the edge under a half IS the section segment: the adjacency
/// skip's question ([`SegmentEdge::is`]).
type SkipTest<'s, T> = &'s mut dyn FnMut(&Body<T>, HalfEdgeKey) -> Result<bool, JoinError>;

fn join_shape<T: Decide>(
    body: &Body<T>,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
) -> Result<JoinShape, JoinError> {
    let half = |he: HalfEdgeKey| body.get_half_edge(he).ok_or_else(|| corrupt_he(he));
    let same_loop = half(h1)?.parent_loop == half(h2)?.parent_loop;
    Ok(JoinShape {
        same_loop,
        prev_adjacent: same_loop && half(half(h1)?.prev)?.prev == h2,
    })
}

/// The first chord's plan, or `None` where the adjacency skip drops
/// it. Same loop: `mef(Chords { he1: h1, he2: next(h2) })`, from `h1`,
/// or a null strut's leaving half ([`Lone::leaving`]). Two loops: the
/// `mekr` that kills the loop which is not the face's outer (both rings:
/// `h2`'s, the book's order), from the target's site.
fn first_chord<T: Decide>(
    body: &Body<T>,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
    face: FaceKey,
    (shape, strut): (&JoinShape, Option<Lone>),
    skip: SkipTest<'_, T>,
) -> Result<Option<ChordPlan>, JoinError> {
    let half = |he: HalfEdgeKey| body.get_half_edge(he).ok_or_else(|| corrupt_he(he));
    let (d1, d2) = (half(h1)?, half(h2)?);
    if shape.same_loop {
        if shape.prev_adjacent && skip(body, d1.prev)? {
            return Ok(None);
        }
        return Ok(Some(ChordPlan {
            site: ChordSite::Mef(MefSite::Chords {
                he1: h1,
                he2: d2.next,
            }),
            from: strut.map_or(h1, |lone| lone.leaving((h1, h2))),
            ends: (d1.start, half(d2.next)?.start),
        }));
    }
    let outer = body.get_face(face).ok_or_else(|| corrupt_face(face))?.outer;
    let (target, ring, from) = if d2.parent_loop == outer {
        (d2.next, h1, h2)
    } else {
        (h1, d2.next, h1)
    };
    Ok(Some(ChordPlan {
        site: ChordSite::Mekr(MekrSite::Cycles { target, ring }),
        from,
        ends: (half(target)?.start, half(ring)?.start),
    }))
}

/// The second chord's plan on the body as it stands — after the first
/// chord's surgery, or before it where the first was skipped — or `None`
/// where the adjacency skip drops it: `mef(Chords { he1: h2, he2:
/// next(h1) })`, from `h2`: the first chord's segment taken the other
/// way (the null edges are zero-length); a null strut's, from its
/// leaving half, the way the first runs ([`Lone::leaving`]).
fn second_chord<T: Decide>(
    body: &Body<T>,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
    strut: Option<Lone>,
    skip: SkipTest<'_, T>,
) -> Result<Option<ChordPlan>, JoinError> {
    let half = |he: HalfEdgeKey| body.get_half_edge(he).ok_or_else(|| corrupt_he(he));
    let d1 = half(h1)?;
    let adjacent2 = half(d1.next)?.next == h2;
    if adjacent2 && skip(body, d1.next)? {
        return Ok(None);
    }
    Ok(Some(ChordPlan {
        site: ChordSite::Mef(MefSite::Chords {
            he1: h2,
            he2: d1.next,
        }),
        from: strut.map_or(h2, |lone| lone.leaving((h1, h2))),
        ends: (half(h2)?.start, half(d1.next)?.start),
    }))
}

/// **Which of a null strut's two chords walls off a face alone**
/// ([`strut_of`]): where the joined halves are one null edge hanging
/// from a vertex of a ring into the face, exactly one of the two `mef`s
/// walls off an empty run (`he1 = he2`), the one at the strut's free
/// end. Each `mef` gives the run from its `he1` up to its `he2` to the
/// new face with the chord's minus half; the empty one walls off the
/// chord's minus half alone and keeps its plus half with the strut, the
/// other gives its minus half to the strut. So the face left holding
/// the strut, which bounds no area, holds the two chords' halves of
/// opposite signs, and both chords run one way, read at the ring's
/// vertex, the strut's only end with a sector ([`Self::leaving`]). The
/// lone face is placed after the join ([`ChordJoiner::place_piece`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lone {
    /// The first `mef`'s: `h1` starts at the strut's free end.
    First,
    /// The second `mef`'s: `h2` starts there.
    Second,
}

impl Lone {
    /// The half both chords run from: the strut's half leaving the
    /// ring's vertex, from the corner after the ring half arriving there,
    /// as the chord's plus half leaves it.
    fn leaving(self, (h1, h2): (HalfEdgeKey, HalfEdgeKey)) -> HalfEdgeKey {
        match self {
            Self::First => h2,
            Self::Second => h1,
        }
    }
}

/// The [`Lone`] chord of `halves`, where they could be a null strut's:
/// one null edge in one loop, `next(h2) = h1` or `next(h1) = h2` but not
/// both. Neither holds at two sites'; both at a pierce's lone ring
/// ([`ChordJoiner::join_lone_ring`], before and after its promotion). A
/// closed edge's lone ring, the edge and the null edge, holds one, but
/// the adjacency skip drops the chord the edge stands in for, so its
/// halves are no strut: a strut mints both chords ([`JoinPlan::of`]).
fn strut_of<T: Real>(
    body: &Body<T>,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
) -> Result<Option<Lone>, JoinError> {
    let half = |he: HalfEdgeKey| body.get_half_edge(he).ok_or_else(|| corrupt_he(he));
    let (d1, d2) = (half(h1)?, half(h2)?);
    if d1.parent_loop != d2.parent_loop {
        return Ok(None);
    }
    Ok(match (d2.next == h1, d1.next == h2) {
        (true, false) => Some(Lone::First),
        (false, true) => Some(Lone::Second),
        _ => None,
    })
}

/// **A join's two chords, planned once** — each one's site, end
/// vertices and the half its curve runs from, or `None` where the
/// adjacency skip drops it — read by everything that curves or mints
/// them: [`ChordJoiner::segment_curve`], [`ChordJoiner::join`] and the
/// boolean's role order ([`Self::sites`]).
///
/// Both chords are planned on the body before any surgery. The first
/// chord's surgery rewires only `prev(h1)` and `next(h2)`; the second's
/// plan reads `next(h1)`, the edge under it, and the half after it,
/// which is `next(h2)` only where `next(h1)` is `h2` itself — not
/// adjacent before the surgery or after it.
pub(crate) struct JoinPlan {
    halves: (HalfEdgeKey, HalfEdgeKey),
    /// The first half's face, which the plan, the curve and the join
    /// all read.
    face: FaceKey,
    first: Option<ChordPlan>,
    second: Option<ChordPlan>,
    /// The edge the segment is, where a locus names one.
    locus: Option<EdgeKey>,
    /// That edge, where it is closed at the site of the first half's
    /// start ([`closed_at`]): its chord is the whole edge
    /// ([`closed_edge_spec`]), and a ring that holds nothing but it and
    /// the null edge joins as a lone ring ([`lone_ring`]).
    closed: Option<EdgeKey>,
    /// Where the halves are a null strut's, the chord that walls off a
    /// face alone ([`Lone`]).
    strut: Option<Lone>,
    /// The edge the skip let stand in for a chord it dropped, where it
    /// dropped one and the edge is not null scaffolding: the chord the
    /// join mints in its place is a copy of it.
    stands_in: Option<EdgeKey>,
}

impl JoinPlan {
    /// The plan for joining `halves` in that order, `segment` answering
    /// the adjacency skip.
    pub(crate) fn of<T: Decide>(
        body: &Body<T>,
        halves: (HalfEdgeKey, HalfEdgeKey),
        segment: SegmentEdge<'_, T>,
        band: Band,
    ) -> Result<Self, JoinError> {
        // The second half can sit on another face: a boolean match can
        // take a germ's half from a sector on a face its ends do not
        // share (`a-boolean-match-takes-a-half-from-a-sector-on-a-face-its-ends-do-not-share`, JOIN, closed by PR 4364).
        // Such a plan stays on the first half's face, and what runs on
        // it answers: the curve's lane there, or the `mekr` across the
        // two faces (`NotSameFace`).
        let face = he_face(body, halves.0)?;
        let shape = join_shape(body, halves)?;
        let locus = segment.locus();
        let closed = match locus {
            Some(edge) => {
                let u = body
                    .get_half_edge(halves.0)
                    .ok_or_else(|| corrupt_he(halves.0))?
                    .start;
                closed_at(body, edge, u, face)?.then_some(edge)
            }
            None => None,
        };
        let mut skip = |b: &Body<T>, he| segment.is(b, he, face, band);
        let mut plan = |strut| {
            Ok::<_, JoinError>((
                first_chord(body, halves, face, (&shape, strut), &mut skip)?,
                second_chord(body, halves, strut, &mut skip)?,
            ))
        };
        // A chord the skip drops leaves no strut: the halves keep their
        // own sites' chords.
        let (strut, (first, second)) = match strut_of(body, halves)? {
            Some(lone) => match plan(Some(lone))? {
                (Some(first), Some(second)) => (Some(lone), (Some(first), Some(second))),
                _ => (None, plan(None)?),
            },
            None => (None, plan(None)?),
        };
        let (h1, _) = halves;
        let half = |he: HalfEdgeKey| body.get_half_edge(he).ok_or_else(|| corrupt_he(he));
        let skipped = match (&first, &second) {
            (None, Some(_)) => Some(half(half(h1)?.prev)?.edge),
            (Some(_), None) => Some(half(half(h1)?.next)?.edge),
            _ => None,
        };
        let stands_in = match skipped {
            Some(edge) => {
                let data = body.edge(edge).ok_or_else(|| corrupt_edge(edge))?;
                matches!(data.curve(), CurveGeom::Certified(_)).then_some(edge)
            }
            None => None,
        };
        Ok(Self {
            halves,
            face,
            first,
            second,
            locus,
            closed,
            strut,
            stands_in,
        })
    }

    /// The halves joined, in the plan's order.
    pub(crate) fn halves(&self) -> (HalfEdgeKey, HalfEdgeKey) {
        self.halves
    }

    /// The first half's face, the one the plan is made on.
    pub(crate) fn face(&self) -> FaceKey {
        self.face
    }

    /// The chords' sites, `(first, second)`.
    pub(crate) fn sites(&self) -> (Option<ChordSite>, Option<ChordSite>) {
        (
            self.first.as_ref().map(|p| p.site),
            self.second.as_ref().map(|p| p.site),
        )
    }
}

/// What a ring a one-site section loop's null edge lies in holds
/// besides that edge ([`lone_ring`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum LoneRing {
    /// Nothing: a pierce of the face's interior, joined to itself.
    Pierce,
    /// The segment's own closed edge: the loop runs along an edge of the
    /// face's ring, whose ends are both the site.
    Closed,
}

/// The ring `halves` make up, where they are the two halves of one null
/// edge and their loop is a ring of its face holding nothing else, or
/// nothing else but a half of the segment's `closed` edge
/// ([`ChordJoiner::join_lone_ring`]).
fn lone_ring<T: Real>(
    body: &Body<T>,
    (h1, h2): (HalfEdgeKey, HalfEdgeKey),
    closed: Option<EdgeKey>,
) -> Result<Option<(LoopKey, LoneRing)>, JoinError> {
    let half = |he: HalfEdgeKey| body.get_half_edge(he).ok_or_else(|| corrupt_he(he));
    let (d1, d2) = (half(h1)?, half(h2)?);
    if d1.edge != d2.edge || d1.parent_loop != d2.parent_loop {
        return Ok(None);
    }
    let kind = if d1.next == h2 && d2.next == h1 {
        LoneRing::Pierce
    } else {
        // One of the two runs between the halves is empty and the other
        // is the closed edge alone.
        let between =
            |from: &crate::entity::HalfEdge, to: HalfEdgeKey| -> Result<bool, JoinError> {
                let mid = half(from.next)?;
                Ok(Some(mid.edge) == closed && mid.next == to)
            };
        let closed = (d1.next == h2 && between(d2, h1)?) || (d2.next == h1 && between(d1, h2)?);
        if !closed {
            return Ok(None);
        }
        LoneRing::Closed
    };
    let l = d1.parent_loop;
    let face = body.get_loop(l).ok_or_else(|| corrupt_loop(l))?.face;
    let outer = body.get_face(face).ok_or_else(|| corrupt_face(face))?.outer;
    Ok((l != outer).then_some((l, kind)))
}

/// **How the side of a closed loop lying in a face is read**: a plane's
/// by its planar winding, any other face's by the island paths on the
/// carrier [`RingWall::of`] reads; `None` for a face neither reads.
enum LoopSide<T: Real> {
    /// A plane, its carrier's frame.
    Planar(geom::Frame<T>),
    Paths,
}

impl<T: Decide> LoopSide<T> {
    fn of(surface: &geom::Surface<T>) -> Option<Self> {
        match surface {
            geom::Surface::Plane { frame } => Some(Self::Planar(*frame)),
            _ => RingWall::of(surface).map(|_| Self::Paths),
        }
    }
}

/// **Whether the side of a closed loop lying in a face is read here**
/// ([`LoopSide`]). `boolean::join`'s `closes_at_its_site` admits a
/// one-site loop's pierce or boundary site only in a face this reads, and
/// [`loop_holds_outer`] answers for it.
pub(crate) fn reads_loop_side<T: Decide>(surface: &geom::Surface<T>) -> bool {
    LoopSide::of(surface).is_some()
}

/// A face a chord walled off, and the chord, which bounds it.
#[derive(Clone, Copy)]
pub(crate) struct WalledOff {
    pub(crate) face: FaceKey,
    pub(crate) chord: EdgeKey,
}

/// **Whether the region of `walled`, walled off in `oldf`, holds `outer`**, the loop of `oldf` that was its
/// outer: the one reader of which side of a loop in a face holds the
/// face's outer loop, for a one-site loop's lone ring, a null strut and a
/// divided ring alike ([`LoopSide`]).
///
/// On a plane, the walled-off face's outer loop and `outer` wind one way
/// about the plane's chart normal exactly when `outer` lies outside it.
/// Elsewhere the loop bounding the face is read as an island closed by
/// itself ([`IslandReading::of_closed_loop`]), from the points of `outer`
/// ([`loop_references`]: its vertices, then its edges' midpoints): the face
/// lies on the loop's left, so it holds `outer` exactly when the island
/// winds clockwise, `outer` on its left.
///
/// The paths arrive at the middle of the chord first, off every vertex of the
/// loop, and one that meets the loop's rest in band says nothing: another
/// reference's is read. Where none decides, the points of the loop's other
/// edges are arrived at in turn ([`IslandReading::of_each_edge`]), and where
/// none of those decides the join refuses.
///
/// No path here takes a detour. A path from a reference reads in band where
/// it runs through a vertex of the loop, or along its edge: on a sphere,
/// where the reference lies on the great circle through the vertex and the
/// point arrived at. A ball face's references are its two poles and its two
/// seam midpoints, and a one-face zone's lie in its seam meridian's plane: all
/// in one plane through the centre. A loop of one vertex has its plane meet
/// that one in one line, so at most two references are on it and another
/// decides. A chord that lies in that plane itself, a cut along the meridian
/// opposite the seam, is reached by no reference but along itself, and an edge
/// off the plane decides.
///
/// # Errors
///
/// [`JoinError::RingIslandUnread`] on a face [`reads_loop_side`] does not
/// read; [`JoinError::LoopTurn`] where a loop's turn on a plane does not
/// read; [`JoinError::Escalated`] where no reading decides;
/// [`JoinError::SectionInvariant`] where the readings disagree or every
/// path reads in the zero band.
pub(crate) fn loop_holds_outer<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    oldf: FaceKey,
    outer: LoopKey,
    walled: WalledOff,
    band: Band,
) -> Result<bool, JoinError> {
    let face = walled.face;
    let invariant = |what| JoinError::SectionInvariant { face: oldf, what };
    let surface = body
        .face(oldf)
        .ok_or_else(|| corrupt_face(oldf))?
        .expect_described();
    match LoopSide::of(surface).ok_or_else(|| ring_island_unread(oldf, surface))? {
        LoopSide::Planar(plane) => {
            let face_data = body.get_face(face).ok_or_else(|| corrupt_face(face))?;
            let winding =
                |l: LoopKey, normal: Vec3<T>| match body.planar_loop_winding(l, normal, band) {
                    LoopWinding::Wound(turn) => {
                        turn.map_err(|unread| JoinError::LoopTurn { face: oldf, unread })
                    }
                    LoopWinding::EnclosesNothing | LoopWinding::Unsupported(_) => {
                        Err(invariant("a walled-off loop encloses nothing on its plane"))
                    }
                };
            let normal = plane.axis();
            return Ok(winding(face_data.outer, normal)? != winding(outer, normal)?);
        }
        LoopSide::Paths => {}
    }
    let references = loop_references(body, outer, &[])?;
    let chord = IslandReading::of_closed_loop(body, walled, band)?;
    let edges = IslandReading::of_each_edge(body, face, band)?;
    let side = climb_paths([chord].into_iter().chain(edges), |island| {
        let read = island.map_or_else(
            |diag| Ok(Err(diag)),
            |island| {
                let read = |path| island.read(path, band);
                island.read_paths_from(references.clone(), face, band, read)
            },
        );
        match read {
            Ok(read) => Rung::of_option(
                read.map(|side| side.map(Ok)).map_err(PathRefusal::Band),
                PathRefusal::rung,
            ),
            Err(fault) => Rung::Aborts(Err(fault)),
        }
    });
    match side.map_err(|refusal| refusal.at(oldf))?.transpose()? {
        Some(sign) => Ok(sign == Sign::Negative),
        None => Err(invariant(
            "no point of a face's outer loop reads which side of a closed loop in it the loop \
             lies on (every path to the loop meets it in the zero band)",
        )),
    }
}

/// A boolean match's adjacency skip: the between edge is the edge the
/// segment's locus names.
fn between_is_segment<T: Real>(
    body: &Body<T>,
    segment: Option<EdgeKey>,
    between: HalfEdgeKey,
) -> Result<bool, JoinError> {
    let between = body
        .get_half_edge(between)
        .ok_or_else(|| corrupt_he(between))?;
    Ok(segment == Some(between.edge))
}

impl ChordJoiner {
    /// The [`JoinPlan`] for joining `halves` in that order.
    pub(crate) fn plan<T: Decide>(
        &self,
        body: &Body<T>,
        halves: (HalfEdgeKey, HalfEdgeKey),
        segment: SegmentEdge<'_, T>,
    ) -> Result<JoinPlan, JoinError> {
        JoinPlan::of(body, halves, segment, self.band)
    }

    /// **The segment's chord curve** ([`SegmentCurve`]) for a planned
    /// join, computed once, in the lane the caller selects: the edge's
    /// own copy on [`JoinLane::AlongEdge`] ([`along_edge_spec`]), else
    /// the section chord [`chord_spec`] mints in the plan's face. Both
    /// lanes that join — a boolean match and the plane split — take
    /// their chords' geometry here.
    ///
    /// It is computed for the chord the plan mints first: from that
    /// chord's end, leaving it along `leave`. The curve is computed only
    /// for a chord that is minted, so an aux surface it mints is always
    /// referenced; `None` is a join whose two chords are both skipped,
    /// which mints nothing.
    pub(crate) fn segment_curve<T: geom_brep::ScalarLanes>(
        &self,
        body: &mut Body<T>,
        plan: &JoinPlan,
        lane: JoinLane<'_, T>,
        leave: Leave<T>,
    ) -> Result<Option<SegmentCurve<T>>, JoinError> {
        let (halves, face) = (plan.halves, plan.face);
        let Some(chord) = plan.first.as_ref().or(plan.second.as_ref()) else {
            return Ok(None);
        };
        let to = if chord.from == halves.0 {
            halves.1
        } else {
            halves.0
        };
        let (u1, u2) = chord.ends;
        let carried = matches!(lane, JoinLane::Carried(_));
        let section = match plan.closed {
            Some(edge) => closed_edge_spec(body, edge, face, chord.site)?.map(SectionChord::bare),
            None => match along_edge_spec(body, &lane, plan.locus, face, u1, u2)? {
                Some(spec) => Some(SectionChord {
                    kept: plan.locus.and_then(|edge| edge_proof(body, edge)),
                    ..SectionChord::bare(spec)
                }),
                None => chord_spec(
                    body,
                    self.band,
                    lane,
                    face,
                    u1,
                    u2,
                    leave.from(chord.from, face)?,
                )?,
            },
        };
        let (spec, ends, arc, kept) = section.map_or((None, None, None, None), |c| {
            (Some(c.spec), c.ends, c.arc, c.kept)
        });
        Ok(Some(SegmentCurve {
            arc,
            halves: (chord.from, to),
            spec,
            ends,
            kept: kept.into_iter().collect(),
            carried,
        }))
    }

    /// `join` (module docs): connect the old loose end `h1` and the
    /// new half `h2` — `plan`'s halves — with the chords `plan` mints,
    /// both on `curve` (the segment's, [`Self::segment_curve`]); the
    /// minted chord edges come back (the boolean joining records their
    /// germ — M3 PR 5). `later` is each segment still to be joined, which a
    /// ring that no point of it places goes by
    /// ([`Self::rehome_rings`]).
    pub(crate) fn join<T: Decide + crate::props::AtRestPolicy>(
        &mut self,
        body: &mut Body<T>,
        plan: &JoinPlan,
        curve: &SegmentCurve<T>,
        later: &StillToJoin<'_, T>,
        tol: Tol,
    ) -> Result<Vec<EdgeKey>, JoinError> {
        if let Some(ring) = lone_ring(body, plan.halves, plan.closed)? {
            return self.join_lone_ring(body, plan, ring, curve, later, tol);
        }
        let (h2, oldf) = (plan.halves.1, plan.face);
        let divides_ring =
            self.order == HalvesOrder::Unread && on_one_ring(body, plan.halves, oldf)?;
        // Each chord minted, with the face it divided.
        let mut made: Vec<(EdgeKey, FaceKey)> = Vec::new();
        let mut newf = None;
        let mut second = None;
        if let Some(chord) = &plan.first {
            let spec = curve.running_from(chord.from, oldf)?;
            let refused = curve.refusal(body, oldf, chord.ends, spec.as_ref(), self.band);
            match chord.site {
                ChordSite::Mef(site) => {
                    // `outside` is the first half past the run; after the
                    // mef its parent loop is the split's REMAINDER — the
                    // loop ring re-homing must skip (a ring-lane remainder
                    // is geometrically coincident with the run and would
                    // land OnBoundary; issue #93).
                    let MefSite::Chords { he2: outside, .. } = site else {
                        return Err(JoinError::SectionInvariant {
                            face: oldf,
                            what: "a same-loop chord planned at a site that is not two halves",
                        });
                    };
                    // Both arms hand `mef` the parent's surface, so the
                    // fragment takes `oldf`'s bit (`Body::resolve_face_surface`).
                    // Guard: sweep's `m5_s12_curved_ops.rs`, the row named
                    // `a_boolean_that_splits_a_reversed_wall_inherits_the_parent_bit`.
                    let created = match spec {
                        None => body.mef_chord(site, tol)?,
                        Some(spec) => body
                            .mef(
                                site,
                                NewCurve::Kept(spec, curve.kept.clone()),
                                FaceSurface::Inherit,
                                tol,
                            )
                            .map_err(refused)?,
                    };
                    self.slivers.insert(created.face, ());
                    self.fragments
                        .push((created.face, oldf))
                        .map_err(JoinError::LineageRow)?;
                    made.push((created.edge, oldf));
                    newf = Some((created.face, outside));
                }
                ChordSite::Mekr(site) => {
                    let ring = match spec {
                        None => body.mekr_chord(site, tol)?,
                        Some(spec) => body
                            .mekr(site, NewCurve::Kept(spec, curve.kept.clone()), tol)
                            .map_err(refused)?,
                    };
                    made.push((ring.edge, oldf));
                }
            }
        }
        // The second chord divides the face `h2` sits on NOW — after a
        // first mef that is not necessarily `oldf` (`h2` may have landed
        // in the new face). Capture the owner at call time, BEFORE the
        // surgery moves loops.
        if let Some(chord) = &plan.second {
            let owner = he_face(body, h2)?;
            let ChordSite::Mef(site @ MefSite::Chords { he2: outside, .. }) = chord.site else {
                return Err(JoinError::SectionInvariant {
                    face: owner,
                    what: "a second chord planned at a site that is not two halves of one loop",
                });
            };
            let spec = curve.running_from(chord.from, owner)?;
            let refused = curve.refusal(body, owner, chord.ends, spec.as_ref(), self.band);
            let created = match spec {
                None => body.mef_chord(site, tol)?,
                Some(spec) => body
                    .mef(
                        site,
                        NewCurve::Kept(spec, curve.kept.clone()),
                        FaceSurface::Inherit,
                        tol,
                    )
                    .map_err(refused)?,
            };
            self.slivers.insert(created.face, ());
            self.fragments
                .push((created.face, owner))
                .map_err(JoinError::LineageRow)?;
            made.push((created.edge, owner));
            second = Some(created.face);
            // The segment's own edge stands in for the first chord: the
            // sliver between it and its copy is what is left of `owner`,
            // and the new face is the region beyond.
            if plan.first.is_none() {
                newf = Some((created.face, outside));
            }
        }
        let minted: Vec<EdgeKey> = made.iter().map(|&(e, _)| e).collect();
        // A lone site's strut (no carrier) keeps the re-homing below.
        if let Some(lone) = plan.strut
            && curve.spec.is_some()
            && let (Some((first, _)), Some(second), &[e1, e2]) = (newf, second, &minted[..])
        {
            let walled = |face, chord| WalledOff { face, chord };
            let (lone, kept) = match lone {
                Lone::First => (walled(first, e1), e2),
                Lone::Second => (walled(second, e2), e1),
            };
            self.log_mints(plan, &made)?;
            self.place_piece(body, oldf, lone, kept, later, tol)?;
            return Ok(minted);
        }
        self.log_mints(plan, &made)?;
        // A run of a ring walled off in an order nothing read: with both
        // chords minted, the new face is one of the ring's two pieces,
        // closed by the second chord, the first chord's plus half is on the
        // other, and the second face is the sliver between the chords.
        if divides_ring
            && let (Some((face, _)), Some(_), &[kept, chord]) = (newf, second, &minted[..])
        {
            self.place_piece(body, oldf, WalledOff { face, chord }, kept, later, tol)?;
            return Ok(minted);
        }
        // Ring re-homing (`laringmv`, the lkemr/ring-placement mirror
        // site): whenever a mef divided a face that still owns rings.
        // `newf` is the face of the first chord minted, whichever of the
        // plan's two it is. A second chord minted after a first walls off
        // the sliver between the two, which bounds no ring-holding
        // region, and re-homes nothing.
        if let Some((newf, outside)) = newf {
            let remainder = body
                .get_half_edge(outside)
                .ok_or_else(|| corrupt_he(outside))?
                .parent_loop;
            self.rehome_rings(body, (oldf, remainder), newf, later, tol)?;
        }
        Ok(minted)
    }

    /// **What a join minted, each stated once**: `made`, each chord with
    /// the face it divided. Where the plan's `stands_in` edge stood in for
    /// one chord, the one chord minted is a copy of that edge
    /// ([`Self::copies`]); otherwise every chord is a section chord
    /// ([`Self::chords`]).
    ///
    /// # Errors
    ///
    /// [`JoinError::LineageRow`] where a list refuses its row, and
    /// [`JoinError::SectionInvariant`] where the plan dropped a chord for
    /// an edge standing in and the join minted other than the one chord
    /// left.
    fn log_mints(&mut self, plan: &JoinPlan, made: &[(EdgeKey, FaceKey)]) -> Result<(), JoinError> {
        match (plan.stands_in, made) {
            (Some(edge), &[(copy, _)]) => self
                .copies
                .push((copy, edge))
                .map_err(JoinError::LineageRow),
            (Some(_), _) => Err(JoinError::SectionInvariant {
                face: plan.face,
                what: "a join whose plan let an edge stand in for one chord minted other than \
                       the one chord left",
            }),
            (None, _) => made
                .iter()
                .try_for_each(|&row| self.chords.push(row))
                .map_err(JoinError::LineageRow),
        }
    }

    /// **Which piece of a divided ring is the new face** ([`Self::join`]):
    /// `piece`, or the piece the loop holding `kept`'s plus half bounds.
    /// Where the region of `piece` holds `oldf`'s outer loop
    /// ([`loop_holds_outer`]), its loop is the hole the section cuts in
    /// `oldf` ([`Self::cut_hole`]), and `kept`'s loop bounds the region on
    /// the other side, promoted to a face of its own
    /// ([`Self::promote_ring`]). Otherwise `piece` is that region. The new
    /// face, which it returns, takes the rings of `oldf` it holds.
    fn place_piece<T: Decide + crate::props::AtRestPolicy>(
        &mut self,
        body: &mut Body<T>,
        oldf: FaceKey,
        piece: WalledOff,
        kept: EdgeKey,
        later: &StillToJoin<'_, T>,
        tol: Tol,
    ) -> Result<FaceKey, JoinError> {
        let invariant = |what| JoinError::SectionInvariant { face: oldf, what };
        let old = body.face(oldf).ok_or_else(|| corrupt_face(oldf))?;
        let outer = old.record().outer;
        let plus = body
            .get_edge(kept)
            .ok_or_else(|| corrupt_edge(kept))?
            .he_plus;
        let held = body
            .get_half_edge(plus)
            .ok_or_else(|| corrupt_he(plus))?
            .parent_loop;
        if !loop_holds_outer(body, oldf, outer, piece, self.band)? {
            self.rehome_rings(body, (oldf, held), piece.face, later, tol)?;
            return Ok(piece.face);
        }
        if held == outer {
            return Err(invariant(
                "a piece of a divided loop holds the outer loop that was divided",
            ));
        }
        let cut = self.cut_hole(body, oldf, piece.face, tol)?;
        let enclosed = self.promote_ring(body, oldf, held, tol)?;
        self.rehome_rings(body, (oldf, cut), enclosed, later, tol)?;
        Ok(enclosed)
    }

    /// **`ring` of `oldf` promoted to a face of its own**, a fragment of
    /// `oldf` lying in its region with its material on the same side:
    /// `mfkrh_piece_minting` keeps `oldf`'s sense, where `mfkrh` derives
    /// a promoted ring's face as facing the other way, and mints the
    /// rows the new face owes.
    fn promote_ring<T: Decide + crate::props::AtRestPolicy>(
        &mut self,
        body: &mut Body<T>,
        oldf: FaceKey,
        ring: LoopKey,
        tol: Tol,
    ) -> Result<FaceKey, JoinError> {
        body.get_face(oldf).ok_or_else(|| corrupt_face(oldf))?;
        let promoted = body.mfkrh_piece_minting(ring, tol)?.face;
        self.slivers.insert(promoted, ());
        self.fragments
            .push((promoted, oldf))
            .map_err(JoinError::LineageRow)?;
        Ok(promoted)
    }

    /// **`hole`, a face a conic walled off whose region holds `oldf`'s
    /// outer loop, made a ring of `oldf`** (`kfmrh_minting`, which re-mints
    /// `oldf` where the hole's rows do not stand on it): the ring.
    fn cut_hole<T: Decide + crate::props::AtRestPolicy>(
        &mut self,
        body: &mut Body<T>,
        oldf: FaceKey,
        hole: FaceKey,
        tol: Tol,
    ) -> Result<LoopKey, JoinError> {
        let cut = body.kfmrh_minting(oldf, hole, tol)?.ring;
        self.slivers.remove(hole);
        self.absorbed
            .push((hole, oldf))
            .map_err(JoinError::LineageRow)?;
        Ok(cut)
    }

    /// [`Self::join`] of a one-site section loop whose site is a pierce
    /// of a face's interior ([`reads_loop_side`]): the two halves are one
    /// null edge, and `ring`, a ring of the face, holds nothing else.
    /// Each chord is the whole section loop at one copy of the site, and the
    /// face they wall off is the null face, which holds both halves.
    /// `mef` walls off an empty run when its two halves are one, so the
    /// ring is first promoted to a face of its own (`mfkrh`) and joined
    /// there: the promoted face keeps both halves and each chord walls
    /// off a face bounded by one loop. The one of those two whose
    /// region holds the old face's outer loop ([`loop_holds_outer`]) bounds the
    /// hole the loop cuts in the old face, and becomes its ring
    /// (`kfmrh_minting`, which re-mints the old face where the hole's
    /// rows do not stand on it); the other is the region inside the loop,
    /// which takes the old face's rings it encloses.
    #[allow(clippy::too_many_arguments)] // the join's own inputs, and the ring
    fn join_lone_ring<T: Decide + crate::props::AtRestPolicy>(
        &mut self,
        body: &mut Body<T>,
        plan: &JoinPlan,
        (ring, kind): (LoopKey, LoneRing),
        curve: &SegmentCurve<T>,
        later: &StillToJoin<'_, T>,
        tol: Tol,
    ) -> Result<Vec<EdgeKey>, JoinError> {
        let oldf = plan.face;
        let invariant = |what| JoinError::SectionInvariant { face: oldf, what };
        let sided = match kind {
            LoneRing::Closed => false,
            LoneRing::Pierce => {
                let surface = body
                    .face(oldf)
                    .map(|f| f.expect_described())
                    .ok_or_else(|| corrupt_face(oldf))?;
                if !reads_loop_side(surface) {
                    return Err(invariant(
                        "a one-site loop's pierce ring on a face no closed loop is sided on",
                    ));
                }
                true
            }
        };
        let outer = body.get_face(oldf).ok_or_else(|| corrupt_face(oldf))?.outer;
        // Until the chords land the promoted face's one loop is the null
        // edge, a point loop, so it has no outline
        // (`crate::live::NoOutline`): what it covers is not said, and
        // every area reader refuses it. The loop winds no area to disagree with the sense set on it, and the seam zip reads each
        // wall-off face's conic against its partner's
        // (`boolean::zip::one_vertex_sense`).
        self.promote_ring(body, oldf, ring, tol)?;
        let replan = JoinPlan::of(body, plan.halves, SegmentEdge::Locus(plan.locus), self.band)?;
        let walled_from = self.fragments.rows().len();
        // The halves' loop is now the promoted face's outer, which
        // `lone_ring` never takes, so this `join` mints its chords: two
        // in a pierce, and in a closed edge's ring the one the edge does
        // not stand in for.
        let minted = self.join(body, &replan, curve, later, tol)?;
        let walled: Vec<FaceKey> = self.fragments.rows()[walled_from..]
            .iter()
            .map(|&(f, _)| f)
            .collect();
        let (disc, hole) = match (sided, &walled[..], &minted[..]) {
            (true, &[a, b], &[on_a, on_b]) => match (
                loop_holds_outer(
                    body,
                    oldf,
                    outer,
                    WalledOff {
                        face: a,
                        chord: on_a,
                    },
                    self.band,
                )?,
                loop_holds_outer(
                    body,
                    oldf,
                    outer,
                    WalledOff {
                        face: b,
                        chord: on_b,
                    },
                    self.band,
                )?,
            ) {
                (false, true) => (Some(a), b),
                (true, false) => (Some(b), a),
                _ => {
                    return Err(invariant(
                        "a one-site loop's two conics in a pierce ring bound one side alike",
                    ));
                }
            },
            // The chord copies the ring's own edge, and the face it walls
            // off holds it alone: the hole the edge bounded.
            (false, &[hole], _) => (None, hole),
            _ => {
                return Err(invariant(
                    "a one-site loop's join in a ring walled off other than its conics",
                ));
            }
        };
        let cut = self.cut_hole(body, oldf, hole, tol)?;
        if let Some(disc) = disc {
            self.rehome_rings(body, (oldf, cut), disc, later, tol)?;
        }
        Ok(minted)
    }

    /// `laringmv(oldf, newf)`: move every bystander ring of `oldf`
    /// enclosed by the mef run (`newf`'s outer) into `newf` — decided
    /// on the run's own edge carriers ([`point_in_loop`]),
    /// since a run bearing an arc does not bound the polygon through
    /// its vertices.
    ///
    /// The test is against the RUN, not `oldf`'s outer (issue #93):
    /// when the split loop was a RING of `oldf` (an island seam),
    /// `oldf`'s outer is untouched and still encloses everything — the
    /// old-outer test kept nested rings (an island inside an island)
    /// on the wrong face, silently. For an outer-loop split the two
    /// tests agree (the run and the remainder partition the old area).
    /// `remainder` — the split's own leftover cycle — is skipped, not
    /// tested: a ring-lane remainder is geometrically coincident with
    /// the run and would land `OnBoundary`.
    ///
    /// **A ring that no point of its own places goes with the rings it is
    /// still to be joined to** ([`Together`]): a strut at a pinch that the run
    /// passes through, or a ring whose corners all stand inside the run's
    /// edges. No crossing lies between a segment's ends, so all that segments
    /// still to be joined connect is on one side of the run. One ring of it
    /// that a point places, or one end on the outline of either piece, speaks
    /// for the rest. Where nothing in it is placed, every site of its polygon
    /// is on the run, and a point inside each of its segments says the side: the
    /// run goes round one side of the whole polygon. A ring that none of this
    /// places refuses: whatever it will be joined to has been asked.
    ///
    /// **One point of a segment speaks for all of it**, on an arc as on a
    /// chord, since it crosses the run nowhere between its ends. The run's
    /// edges are the face's own and the chords already joined. A segment that
    /// crossed one of the face's own would have a site there. A chord already
    /// joined and this segment lie both in the face and on the other solid's
    /// boundary: in two faces of that, they meet on its edge, where the edge
    /// pierces this face, a site again; and in one face of it, both are arcs of
    /// one section, which cross at a node of it alone, a site as well.
    /// It may touch the run, and that changes no side. A point that is the touch
    /// says nothing, as a site on the run says nothing: the polygon's other
    /// segments speak. Where every one that is asked is on the run, points off
    /// the middles are, since a drawn fit touches at those ([`InsideAsked`]), and
    /// where those are too, the ring refuses.
    ///
    /// **On a curved face the point-in-face door is asked where the paths do
    /// not decide** ([`ring_in_run`]): where none says anything, and where one
    /// is left in band, which is a fact about the paths. Both read the side of
    /// the one ring. A ring clear of two pieces that nothing tells apart
    /// ([`RingSide::Tied`]) goes with what it is still to be joined to as any
    /// other, and where that places nothing it waits until a division of one of
    /// them says which has area ([`Self::settle_ties`]).
    ///
    /// **What goes on to the segments is a ring whose every reading was
    /// decided**: each point of it on the run, each path of no direction. Any
    /// reading left open refuses first, so over a box no member stops at one
    /// that the box went past.
    ///
    /// A ring moves through `ring_move_minting`, which mints the rows
    /// `newf` owes where the ring's own rows do not stand on it.
    ///
    /// # Errors
    ///
    /// [`JoinError::RingHomingAmbiguous`] where nothing says a ring's side;
    /// [`JoinError::RingHoming`] and [`JoinError::Escalated`] where a reading
    /// is left open; [`JoinError::SectionInvariant`] where two of one polygon
    /// say two sides, so that the run would cross it.
    fn rehome_rings<T: geom_brep::ScalarLanes>(
        &mut self,
        body: &mut Body<T>,
        (oldf, remainder): (FaceKey, LoopKey),
        newf: FaceKey,
        later: &StillToJoin<'_, T>,
        tol: Tol,
    ) -> Result<(), JoinError> {
        self.settle_ties(body, (oldf, newf))?;
        let mut rings = body
            .get_face(oldf)
            .ok_or_else(|| corrupt_face(oldf))?
            .rings
            .clone();
        rings.retain(|&ring| ring != remainder && !self.pending.contains_key(ring));
        if rings.is_empty() {
            return Ok(());
        }
        let run = body.get_face(newf).ok_or_else(|| corrupt_face(newf))?.outer;
        // How a ring's side is read: off the plane, or by a path on a
        // cylinder, a sphere, a spheroid, a cone, a torus or a spline wall.
        let plane = match body
            .face(oldf)
            .ok_or_else(|| corrupt_face(oldf))?
            .expect_described()
        {
            geom::Surface::Plane { frame } => Some(*frame),
            _ => None,
        };
        // Where each ring goes, `None` until something says. Every ring is
        // read before any moves, so what `newf` is asked is what the run
        // walls off, and no ring already in it turns an answer.
        let mut homes: SecondaryMap<LoopKey, Option<FaceKey>> = SecondaryMap::new();
        let mut tied = Vec::new();
        for &ring in &rings {
            let side = match plane {
                Some(plane) => ring_side(body, ring, run, plane, self.band)?,
                None => curved_ring_side(body, (oldf, newf), ring, self.band)?,
            };
            let home = match side {
                RingSide::In => Some(newf),
                RingSide::Out => Some(oldf),
                RingSide::Tied => {
                    tied.push(ring);
                    None
                }
                RingSide::Unsaid => None,
            };
            homes.insert(ring, home);
        }
        let crossed = || JoinError::SectionInvariant {
            face: newf,
            what: RING_CROSSED,
        };
        let waits = |ring| self.pending.contains_key(ring);
        for together in Together::of(body, &rings, (oldf, newf), &homes, waits, later.halves)? {
            let ambiguous = JoinError::RingHomingAmbiguous {
                ring: together.rings[0],
            };
            let home = match (together.in_old, together.in_new, plane) {
                (true, true, _) => return Err(crossed()),
                (true, false, _) => oldf,
                (false, true, _) => newf,
                // It waits, each ring of it clear of both pieces.
                (false, false, None) if together.rings.iter().all(|r| tied.contains(r)) => {
                    continue;
                }
                (false, false, None) => return Err(ambiguous),
                (false, false, Some(plane)) => {
                    let margin = |e: &PointInLoopError| match e.refusal() {
                        Ok(Refusal::Margin(diag)) => Some(diag),
                        _ => None,
                    };
                    let place = side_of_run(body, run, plane, self.band);
                    let asked = ChordJoinRead::RingSide;
                    let questions = InsideAsked::IN_TURN.into_iter().map(|which| {
                        let inside = (together.segments.iter())
                            .map(|&at| (later.inside)(body, at, which))
                            .filter_map(Result::transpose)
                            .collect::<Result<Vec<_>, _>>()?;
                        let said = loop_side::side_of_what_is_to_come::<T, _, _>;
                        Ok::<_, JoinError>(said(asked, inside, &place, margin))
                    });
                    match loop_side::asked_in_turn(questions)? {
                        ToCome::Side(true) => newf,
                        ToCome::Side(false) => oldf,
                        ToCome::OnDivision => return Err(ambiguous),
                        ToCome::Parted => return Err(crossed()),
                        ToCome::Open(e) | ToCome::Refused(e) => {
                            return Err(JoinError::RingHoming(e));
                        }
                    }
                }
            };
            for ring in together.rings {
                homes.insert(ring, Some(home));
            }
        }
        for ring in rings {
            match homes.get(ring) {
                Some(Some(home)) if *home == newf => {
                    body.ring_move_minting(ring, newf, tol)?;
                }
                Some(Some(_)) => {}
                _ => {
                    let between = vec![oldf, newf];
                    let unread = None;
                    self.pending.insert(ring, Pending { between, unread });
                }
            }
        }
        Ok(())
    }

    /// **Homes the rings of `oldf`, whose outer loop a division that no join
    /// follows parted**: each ring that lies in `newf`, the piece divided off,
    /// moves there ([`Self::rehome_rings`]). `remainder` is the loop of
    /// `oldf` that the division left.
    ///
    /// # Errors
    ///
    /// [`Self::rehome_rings`]' and [`Self::finish`]'s: a ring that the
    /// division leaves waiting has no join after it to place it, and refuses.
    pub(crate) fn home_whole<T: Decide + crate::props::AtRestPolicy>(
        body: &mut Body<T>,
        (oldf, remainder): (FaceKey, LoopKey),
        newf: FaceKey,
        band: Band,
        tol: Tol,
    ) -> Result<(), JoinError> {
        let mut joiner = Self::new(band);
        joiner.rehome_rings(body, (oldf, remainder), newf, &StillToJoin::none(), tol)?;
        joiner.finish(body)
    }

    /// **The face a cut that is no section's chord made of `oldf`, with the
    /// rings it holds**: the cut's `mef` minted `edge` and `newf`. Where it
    /// parted the outer loop, `newf` is that face, and each ring of the two is
    /// homed ([`Self::rehome_rings`]). Where it parted a ring, `newf` may be
    /// the region about the outer loop, and the face is the other piece
    /// ([`Self::place_piece`]). No join follows to place a ring that the
    /// division leaves waiting, so one refuses.
    ///
    /// # Errors
    ///
    /// [`Self::rehome_rings`]', [`Self::place_piece`]'s and [`Self::finish`]'s.
    pub(crate) fn home_after_cut<T: Decide + crate::props::AtRestPolicy>(
        body: &mut Body<T>,
        oldf: FaceKey,
        (newf, edge): (FaceKey, EdgeKey),
        band: Band,
        tol: Tol,
    ) -> Result<FaceKey, JoinError> {
        let kept = body
            .get_edge(edge)
            .ok_or_else(|| corrupt_edge(edge))?
            .he_plus;
        let (remainder, _) = he_loop(body, kept)?;
        let outer = body.get_face(oldf).ok_or_else(|| corrupt_face(oldf))?.outer;
        let mut joiner = Self::new(band);
        let mut made = newf;
        if remainder == outer {
            joiner.rehome_rings(body, (oldf, remainder), newf, &StillToJoin::none(), tol)?;
        } else {
            let piece = WalledOff {
                face: newf,
                chord: edge,
            };
            made = joiner.place_piece(body, oldf, piece, edge, &StillToJoin::none(), tol)?;
        }
        joiner.finish(body)?;
        Ok(made)
    }

    /// `cut` (module docs): retire a fully-joined null edge. The
    /// completion outcome comes back unresolved — the caller assigns
    /// roles from its own side data. The kill is the band door, so a
    /// loop it releases from its last null edge is minted at `tol`.
    pub(crate) fn cut_core<T: Decide>(
        &mut self,
        body: &mut Body<T>,
        edge: EdgeKey,
        tol: Tol,
    ) -> Result<CutOutcome, JoinError> {
        let edge_data = body
            .get_edge(edge)
            .ok_or_else(|| corrupt_edge(edge))?
            .clone();
        let (l_plus, f_plus) = he_loop(body, edge_data.he_plus)?;
        let (l_minus, f_minus) = he_loop(body, edge_data.he_minus)?;
        if l_plus == l_minus {
            // The last null edge of a section polygon: kemr leaves the
            // 2-loop null face.
            let result = body.kemr_minting(edge_data.he_plus, edge_data.he_minus, tol)?;
            self.completed.insert(f_plus, ());
            Ok(CutOutcome::Completed {
                face: f_plus,
                ring: result.ring,
            })
        } else {
            // Interior null edge: kef merges the two slivers. Kill a
            // sliver side (never a real face), deterministically
            // preferring he_plus's side.
            if self.completed.contains_key(f_plus) || self.completed.contains_key(f_minus) {
                unreachable!(
                    "{} would kef a completed null face: the edge's sides are the slivers its \
                     own polygon's chords walled off at its two ends, and a completed face is \
                     bounded by another polygon's two copies, which kemr left once that \
                     polygon's last null edge was cut",
                    EntityId::Edge(edge)
                );
            }
            let (victim, survivor) = if self.slivers.contains_key(f_plus) {
                (edge_data.he_plus, f_minus)
            } else if self.slivers.contains_key(f_minus) {
                (edge_data.he_minus, f_plus)
            } else {
                return Err(JoinError::CutInvariant { edge });
            };
            let killed = body.kef_minting(victim, tol)?;
            self.slivers.remove(killed.killed_face);
            self.absorbed
                .push((killed.killed_face, survivor))
                .map_err(JoinError::LineageRow)?;
            Ok(CutOutcome::Merged)
        }
    }
}

/// **A bystander ring's side of the run that walled `newf` off `oldf`, on a
/// curved face**: the paths' ([`path_ring_side`]), and where they do not decide
/// the point-in-face door's ([`ring_in_run`]). The paths' escalation stands
/// where that door does not decide either.
fn curved_ring_side<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (oldf, newf): (FaceKey, FaceKey),
    ring: LoopKey,
    band: Band,
) -> Result<RingSide, JoinError> {
    let side = |inside| if inside { RingSide::In } else { RingSide::Out };
    let banded = match path_ring_side(body, (oldf, newf), ring, band) {
        Err(banded @ JoinError::Escalated { .. }) => banded,
        Ok(RingSide::Unsaid) => {
            let held = ring_in_run(body, ring, newf, band)?;
            return Ok(held.map_or(RingSide::Unsaid, side));
        }
        said => return said,
    };
    match ring_in_run(body, ring, newf, band) {
        Ok(Some(inside)) => Ok(side(inside)),
        Ok(None)
        | Err(
            JoinError::Escalated { .. }
            | JoinError::RingIslandUnread { .. }
            | JoinError::RingHomingAmbiguous { .. },
        ) => Err(banded),
        Err(defect) => Err(defect),
    }
}

/// **Whether `ring` lies inside `newf`**, the face a run just walled off
/// the face holding it, read by the point-in-face door
/// ([`crate::contain::placement_on_carrier`]) at the ring's vertices, the
/// reading `boolean::fate::rehome` re-homes its rings by: `Some(true)`
/// decided inside, `Some(false)` decided outside, and `None` where every
/// vertex is on `newf`'s boundary, or on a curved face whose region the door
/// does not read. A reading left open refuses where no vertex decides.
///
/// It answers where [`path_ring_side`]'s paths have no end to run to: a
/// run that walls off all but a piece it borders on every side leaves no
/// point of the old face's outer loop off the run.
///
/// The premise: the ring does not cross the run, so its vertices off the
/// run lie on one side of it. It is read and not assumed
/// ([`loop_side::side_every_vertex_agrees_on`]): a ring with a vertex
/// decided inside and another decided outside crosses the run, which no
/// reading here can place. Each vertex lies on the carrier of the face
/// holding the ring, the carrier `newf` shares: a strut's are copies of its
/// pierce point, and a joined chord's are its section's ends, each put on
/// that carrier by the contact or the section that decided it
/// ([`crate::held::Held::settled`]). A point the door reads off that carrier
/// contradicts the premise, so it is a defect, not an outside
/// (`fate::rehome` reads it as `Out`; this reads it as a kernel fault,
/// which is the louder choice).
///
/// A spline `newf` reads `None`: the door's in-trim foot speaks for one
/// sheet only, and a second in-trim sheet within the band is not ruled
/// out (`work/splice/the-spline-placement-read-certifies-no-second-in-trim-foot`),
/// where the path parity this stands in for is chart-free.
///
/// # Errors
///
/// - [`JoinError::Corrupt`] where `newf` or the ring does not resolve.
/// - Where no vertex decides, the door's own refusal by its class
///   ([`crate::contain::ContainError::refusal`]), a limit ahead of a
///   margin: a lane not built is [`JoinError::RingIslandUnread`], an
///   escalation is [`JoinError::Escalated`] on `newf`, and one left open on
///   no margin is [`JoinError::RingHomingAmbiguous`].
/// - [`JoinError::SectionInvariant`] on an abort, on a point off the
///   carrier, and on a ring whose vertices disagree. A face the door finds
///   stale panics ([`crate::contain::driver_face_stale`]): the joiner read
///   `newf` out of the body.
fn ring_in_run<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    ring: LoopKey,
    newf: FaceKey,
    band: Band,
) -> Result<Option<bool>, JoinError> {
    use crate::contain::{ContainError, CurvedPlacement, FaceContainment};
    use geom_core::ladder::Refusal;
    let surface = body
        .face(newf)
        .ok_or_else(|| corrupt_face(newf))?
        .expect_described()
        .clone();
    if surface.spline_chart().is_some() {
        return Ok(None);
    }
    let invariant = |what| JoinError::SectionInvariant { face: newf, what };
    let read = |v: VertexKey| {
        let p = body.resolve_vertex_point(v, Proven);
        let held = crate::held::Held::settled(p);
        match crate::contain::placement_on_carrier(body, newf, held, band) {
            Ok((CurvedPlacement::Trim(Some(FaceContainment::In)), _, _)) => Rung::Answers(Ok(true)),
            Ok((CurvedPlacement::Trim(Some(FaceContainment::Out)), _, _)) => {
                Rung::Answers(Ok(false))
            }
            Ok((CurvedPlacement::OffCarrier, _, _)) => Rung::Aborts(Err(invariant(
                "a ring's vertex reads off the carrier of the face it is re-homed against",
            ))),
            // On the boundary, or a curved region with no verdict.
            Ok(_) => Rung::Passes,
            Err(ContainError::StaleFace(face)) => crate::contain::driver_face_stale(face),
            Err(e) => match e.refusal() {
                Ok(Refusal::Margin(diag)) => {
                    Rung::InBand(JoinError::Escalated { face: newf, diag })
                }
                // Kept, as any reading left open: a pass with no margin would
                // leave nothing on the record, and a member may decide it.
                Ok(Refusal::InBand) => Rung::InBand(JoinError::RingHomingAmbiguous { ring }),
                Ok(Refusal::Unsettled) => Rung::Unsettled(JoinError::RingHomingAmbiguous { ring }),
                // A reached cap refuses as the limit does: read as no verdict it
                // would leave the ring to another reader, and a cap decides
                // whether there is an answer, never which.
                Ok(Refusal::Limit | Refusal::Capped(_)) => {
                    Rung::Blocked(ring_island_unread(newf, &surface))
                }
                Err(_) => Rung::Aborts(Err(invariant(
                    "the point-in-face door aborts at a ring's vertex",
                ))),
            },
        }
    };
    let vertices = body.loop_vertices(ring).ok_or_else(|| corrupt_loop(ring))?;
    match loop_side::side_every_vertex_agrees_on::<T, _, _>(vertices, read) {
        Ok(Climb::Answered { answer, .. }) => answer.map(Some),
        Ok(Climb::Passed) => Ok(None),
        Ok(Climb::Undecided(e)) => Err(e),
        Err(_) => Err(invariant(
            "a ring's vertices read on both sides of a run it does not cross",
        )),
    }
}

/// Which side of `run` a bystander ring lies on
/// ([`loop_side::side_of_a_loop_the_division_does_not_cross`]: the run
/// is the division, and the ring is one it does not cross). It may touch
/// the run at a vertex, a pinch where two sections meet at one point, or at
/// every one, where its corners stand inside the run's edges; then points of its
/// own edges are asked ([`ring_edge_points`]). [`RingSide::Unsaid`] only where
/// every point is decided to be on the run: a strut has no edge to ask, and one
/// joined along the run's own line has all of it there. A kept refusal refuses only
/// where no point decides; the premise's residual is [`paths_rung`]'s.
fn ring_side<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    ring: LoopKey,
    run: LoopKey,
    plane: geom::Frame<T>,
    band: Band,
) -> Result<RingSide, JoinError> {
    let points = loop_points(body, ring)?
        .into_iter()
        .chain(ring_edge_points(body, ring)?);
    let place = side_of_run(body, run, plane, band);
    let asked = ChordJoinRead::RingSide;
    match loop_side::side_of_a_loop_the_division_does_not_cross(asked, points, place) {
        Ok(DivisionSide::Inside) => Ok(RingSide::In),
        Ok(DivisionSide::Outside) => Ok(RingSide::Out),
        Ok(DivisionSide::Unsaid) => Ok(RingSide::Unsaid),
        Err(e) => Err(JoinError::RingHoming(e)),
    }
}

/// How a point of a face reads against `run`, a loop of its plane
/// ([`side_rung`]).
fn side_of_run<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    run: LoopKey,
    plane: geom::Frame<T>,
    band: Band,
) -> impl Fn(Point3<T>) -> Rung<Result<bool, PointInLoopError>, PointInLoopError> {
    // The point is one of the face's own, so it is held on the face's plane,
    // the one that [`point_in_loop`] reads.
    let face = geom::Surface::Plane { frame: plane };
    move |p| {
        crate::held::Held::in_band(p).check(&face, band);
        side_rung(point_in_loop(body, run, plane, p, band))
    }
}

/// Segments still to be joined to one ring, or to rings that they connect,
/// that stand on two sides of the run that divides the face.
const RING_CROSSED: &str =
    "what is still to be joined to one ring stands on two sides of a run that does not cross it";

/// The middles of `ring`'s edges, each edge once ([`edge_midpoints`]).
pub(crate) fn ring_middles<T: Decide>(
    body: &Body<T>,
    ring: LoopKey,
) -> Result<Vec<Point3<T>>, JoinError> {
    edge_midpoints(body, &ring_edges(body, ring)?)
}

/// `ring`'s edges, each once; none for a lone vertex.
fn ring_edges<T: Decide>(body: &Body<T>, ring: LoopKey) -> Result<Vec<EdgeKey>, JoinError> {
    // loop-discard: audited — the discarded variant is a lone vertex, which has no edge
    let LoopBoundary::Cycle { first } = body
        .get_loop(ring)
        .ok_or_else(|| corrupt_loop(ring))?
        .boundary
    else {
        return Ok(Vec::new());
    };
    let mut edges = Vec::new();
    for he in body.loop_cycle(first).ok_or_else(|| corrupt_he(first))? {
        let edge = body.get_half_edge(he).ok_or_else(|| corrupt_he(he))?.edge;
        if !edges.contains(&edge) {
            edges.push(edge);
        }
    }
    Ok(edges)
}

/// **Points of `ring`'s edges that say its side of a division it does not
/// cross**: the middle of each ([`ring_middles`]), then the point at
/// [`PAST_THE_MIDDLE`] of each, since a drawn fit touches the division at the
/// middles.
pub(crate) fn ring_edge_points<T: Decide>(
    body: &Body<T>,
    ring: LoopKey,
) -> Result<Vec<Point3<T>>, JoinError> {
    let edges = ring_edges(body, ring)?;
    let mut points = edge_midpoints(body, &edges)?;
    for edge in edges {
        if let Some(curve) = body.proven_edge(edge).certified() {
            let past = InsideAsked::PastTheMiddle.of_span(curve.params());
            points.push(curve.carrier().eval(past));
        }
    }
    Ok(points)
}

/// One ring vertex's reading against the run as [`ring_side`]'s rung
/// ([`loop_side::of_reading`], [`loop_side::sided`]): a decided side
/// answers, a vertex on the run passes, and a refusal stands by its own
/// standing ([`PointInLoopError::refusal`]).
pub(crate) fn side_rung(
    reading: Result<LoopContainment, PointInLoopError>,
) -> Rung<Result<bool, PointInLoopError>, PointInLoopError> {
    let placed = |at| match at {
        LoopContainment::In => loop_side::VertexPlaced::Inside,
        LoopContainment::Out => loop_side::VertexPlaced::Outside,
        LoopContainment::OnBoundary => loop_side::VertexPlaced::On(()),
    };
    loop_side::sided(loop_side::of_reading(
        reading.map(placed),
        PointInLoopError::refusal,
    ))
}

/// **The segments still to be joined**, as [`ChordJoiner::rehome_rings`] reads
/// them. No crossing lies between a segment's ends.
#[derive(Clone, Copy)]
pub(crate) struct StillToJoin<'a, T: Real> {
    /// Each one's two halves on this solid.
    pub(crate) halves: &'a [[HalfEdgeKey; 2]],
    /// The point inside the one of this index that a question asks for, on a
    /// planar face, read only where nothing else says a ring's side. `None` where
    /// the question is not of it, or none is known (`boolean::join`'s
    /// `point_to_come`).
    pub(crate) inside: &'a InsideToCome<'a, T>,
}

/// [`StillToJoin::inside`].
pub(crate) type InsideToCome<'a, T> =
    dyn Fn(&Body<T>, usize, InsideAsked) -> Result<Option<Point3<T>>, JoinError> + 'a;

impl<T: Real> StillToJoin<'_, T> {
    /// No segment: the plane split's, which joins a face's chords in turn and
    /// states none ahead.
    pub(crate) fn none() -> Self {
        Self {
            halves: &[],
            inside: &|_, _, _| Ok(None),
        }
    }
}

/// **Rings that nothing of their own places, and that segments still to be
/// joined connect** ([`ChordJoiner::rehome_rings`]).
struct Together {
    /// The rings, one at least.
    rings: Vec<LoopKey>,
    /// Whether one of those segments ends in the old face, on a ring that is
    /// placed there or on the face's outline.
    in_old: bool,
    /// The same in the new face.
    in_new: bool,
    /// Those segments, by index ([`StillToJoin`]).
    segments: Vec<usize>,
}

impl Together {
    /// Those of `rings` that `homes` leaves unsaid, by what connects them.
    /// An end on a third face says nothing: a match can take a germ's half
    /// from a sector on a face that the segment does not run in
    /// ([`JoinPlan::of`]). So does one on a ring that `waits`
    /// ([`Pending`]).
    fn of<T: Decide>(
        body: &Body<T>,
        rings: &[LoopKey],
        (oldf, newf): (FaceKey, FaceKey),
        homes: &SecondaryMap<LoopKey, Option<FaceKey>>,
        waits: impl Fn(LoopKey) -> bool,
        later: &[[HalfEdgeKey; 2]],
    ) -> Result<Vec<Self>, JoinError> {
        let unsaid = |ring| matches!(homes.get(ring), Some(None));
        let mut left: Vec<LoopKey> = rings.iter().copied().filter(|&r| unsaid(r)).collect();
        if left.is_empty() {
            return Ok(Vec::new());
        }
        let mut segments = Vec::with_capacity(later.len());
        for (at, &[x, y]) in later.iter().enumerate() {
            segments.push(([he_loop(body, x)?, he_loop(body, y)?], at));
        }
        let mut all = Vec::new();
        while let Some(first) = left.pop() {
            let mut together = Self {
                rings: vec![first],
                in_old: false,
                in_new: false,
                segments: Vec::new(),
            };
            loop {
                let holds = |ends: &[(LoopKey, FaceKey); 2]| {
                    ends.iter().any(|(ring, _)| together.rings.contains(ring))
                };
                let (its, others): (Vec<_>, Vec<_>) =
                    segments.into_iter().partition(|(ends, _)| holds(ends));
                segments = others;
                if its.is_empty() {
                    break;
                }
                for (ends, at) in its {
                    together.segments.push(at);
                    for (ring, face) in ends {
                        if let Some(at) = left.iter().position(|&r| r == ring) {
                            together.rings.push(left.swap_remove(at));
                        } else if !unsaid(ring) && !waits(ring) {
                            let home = homes.get(ring).copied().flatten().unwrap_or(face);
                            together.in_old |= home == oldf;
                            together.in_new |= home == newf;
                        }
                    }
                }
            }
            all.push(together);
        }
        Ok(all)
    }
}

/// Why a ring waits to be placed ([`ChordJoiner`]'s pending rings): it is
/// clear of pieces that nothing tells apart ([`RingSide::Tied`]). The joiner's
/// other records of pieces (`slivers`, `fragments`) say how a face came to be,
/// and no one of `between` is known to be empty. The ring lies in the one of
/// `between` that has area, and is left where it was; no reader takes it as
/// placed there. A later division of one of them into pieces of some width says
/// which ([`ChordJoiner::settle_ties`]).
#[derive(Clone, Debug)]
struct Pending {
    /// The pieces the ring may lie in.
    between: Vec<FaceKey>,
    /// The width of a divided piece that was read and not decided, with that
    /// piece.
    unread: Option<(FaceKey, PathRefusal)>,
}

/// Where ring re-homing puts a bystander ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RingSide {
    /// Inside the run: it moves to the new face.
    In,
    /// Outside the run: it stays.
    Out,
    /// No point of the ring says, and none was left open: every one is on
    /// the run ([`ring_side`]), or on a curved face no path from one says
    /// anything ([`path_ring_side`]).
    Unsaid,
    /// Clear of both pieces, which are bounded by copies of one curve and have
    /// no width: one is empty and the other all the rest, and neither's loop
    /// says which it is ([`LoopLegs`]).
    Tied,
}

impl Answer for RingSide {
    /// Negative inside and Positive outside. Zero where no side is said, and
    /// then whether the ring is tied between the pieces.
    fn says(self) -> Says {
        let tied = |sign| [Some((RingPathRead::RingTied.erased(), sign)), None];
        let (sign, beside) = match self {
            Self::In => (Sign::Negative, [None, None]),
            Self::Out => (Sign::Positive, [None, None]),
            Self::Unsaid => (Sign::Zero, tied(Sign::Negative)),
            Self::Tied => (Sign::Zero, tied(Sign::Positive)),
        };
        Says { sign, beside }
    }
}

/// A representative point of a loop (its anchor vertex).
///
/// # Errors
///
/// The loop's record, or its first half-edge's, where it does not
/// resolve.
pub(crate) fn ring_representative<T: Decide>(
    body: &Body<T>,
    ring: LoopKey,
) -> Result<Point3<T>, Unresolved> {
    let v = match body
        .get_loop(ring)
        .ok_or(Unresolved::Record(EntityId::Loop(ring)))?
        .boundary
    {
        LoopBoundary::Cycle { first } => {
            body.get_half_edge(first)
                .ok_or(Unresolved::Record(EntityId::HalfEdge(first)))?
                .start
        }
        LoopBoundary::Empty { vertex } => vertex,
    };
    Ok(body.resolve_vertex_point(v, Proven))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_loop_row {
    use geom_core::{Band, Tol};

    /// **A loop with a spline edge winds for the rim side's reading, by
    /// its bulge**: a crescent that is counter-clockwise only by its
    /// rational arc's bulge winds with a counter-clockwise triangle of
    /// lines on the same plane, so its face does not hold the triangle's
    /// loop as its outer, and the triangle's face does not hold the
    /// crescent's. With the arc read as its chord, or its bulge negated,
    /// the crescent winds against the triangle and both answers turn.
    #[test]
    fn a_loop_wound_by_its_spline_edge_reads_its_side() {
        let tol = Tol::witness();
        let (body, crescent, lines) = crate::merge_faces::winding_arm_tests::spline_crescent(tol);
        let face = |l| body.get_loop(l).unwrap().face;
        let edge = |l| {
            let he = body.loop_halves(l).unwrap()[0];
            body.get_half_edge(he).unwrap().edge
        };
        let band = Band::linear(tol).unwrap();
        for (old, new) in [(lines, crescent), (crescent, lines)] {
            let walled = super::WalledOff {
                face: face(new),
                chord: edge(new),
            };
            let held = super::loop_holds_outer(&body, face(old), old, walled, band);
            assert!(matches!(held, Ok(false)), "{held:?}");
        }
    }

    /// **Two edges along one spline wall off a piece of no width, whichever
    /// way the second states it**: a copy with its poles a rounding off, run
    /// up the first as it is stated and run back on its own reversal. Beside a
    /// spline of other poles the piece has width. Without the reversal, the
    /// second reads as another curve.
    #[test]
    fn a_spline_and_its_copy_run_back_bound_no_width() {
        use geom_core::spline::KnotVector;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let curve = |lift: f64| {
            let poles = [(0.0, 0.0), (1.0, 2.0), (3.0, 1.0), (4.0, 3.0)];
            let poles = poles.map(|(x, y)| geom_core::Point3::new(x, y + lift, 0.0));
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.4, 1.0, 1.0, 1.0], 2).unwrap();
            geom::NurbsCurve3::new(knots, poles.to_vec(), vec![1.0; 4]).unwrap()
        };
        let leg = |edge, curve: geom::NurbsCurve3<f64>, params, forward| super::Leg {
            edge: slotmap::KeyData::from_ffi(edge).into(),
            carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(curve.into())),
            params,
            forward,
        };
        let there = || leg(1, curve(0.0), (0.2, 0.7), true);
        for (off, thin) in [(1e-12, true), (0.1, false)] {
            let stated = leg(2, curve(off), (0.2, 0.7), false);
            let reversed = leg(2, curve(off).reversed(), (-0.7, -0.2), true);
            for back in [stated, reversed] {
                let width = super::LoopLegs(vec![there(), back]).sliver_width(band);
                assert_eq!(width.unwrap().is_some(), thin, "{off:e} off");
            }
        }
    }
}

/// The side ladders' ranking ([`Rung::of_reading`]): where no reading
/// decides, a reading whose margin cannot be read refuses ahead of an
/// in-band one read before it — `ladder::Evidence`'s order, where the
/// hand-rolled search these ladders replace kept the first escalation,
/// whichever it was.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod side_ladder_rows {
    use geom_core::ladder::{Answering, Rung, climb};
    use geom_core::{Band, Margin, Sign};

    #[test]
    fn an_unreadable_side_refuses_ahead_of_an_earlier_in_band_one() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let read = |m: f64| {
            crate::validate::decide(
                geom_core::test_support::StandIn::Reading,
                Margin::of(m),
                band,
            )
            .map_err(geom_core::Escalation::erased)
            .map(|sign| (sign != Sign::Zero).then_some(sign))
        };
        let side = |margins: [f64; 3]| {
            climb(Answering::Any, margins, |m| Rung::of_reading(read(m))).into_reading()
        };
        let cause = side([5e-9, f64::NAN, 0.0]).expect_err("no reading decides");
        assert!(cause.margin.is_invalid(), "the unreadable one: {cause:?}");
        assert_eq!(
            side([5e-9, 0.0, -1.0]),
            Ok(Some(Sign::Negative)),
            "a later decided side answers"
        );
    }

    /// **A path read in band hands the rung to the next path**
    /// ([`super::paths_rung`], `Any`): on a cylinder's two ruled paths, the
    /// first read in band and the second decided, the rung answers the
    /// second's side; read in band on both, it is kept. A first-refusal
    /// ladder kept the first. Read on the rung itself, since
    /// [`super::IslandReading::read_paths`]' agreeing ladder over the outer
    /// references would answer from another reference past it.
    #[test]
    fn a_path_in_band_hands_the_rung_to_the_next_path() {
        use crate::ring_path::Quadric;
        use geom_core::{Point3, Vec3};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let quadric = Quadric::of(&cylinder).unwrap();
        let ends = (Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.5));
        assert_eq!(
            quadric.paths(ends, band).unwrap().len(),
            2,
            "a cylinder offers two ruled paths"
        );
        let rung = |margins: [f64; 2]| {
            let mut next = margins.into_iter();
            super::paths_rung(super::Carrier::Quadric(quadric).paths(ends, band), |_| {
                let m = next.next().unwrap();
                Ok(crate::validate::decide(
                    geom_core::test_support::StandIn::Reading,
                    Margin::of(m),
                    band,
                )
                .map_err(geom_core::Escalation::erased)
                .map(|sign| (sign != Sign::Zero).then_some(sign))?)
            })
        };
        assert_eq!(
            rung([5e-9, -1.0]),
            Rung::Answers(Sign::Negative),
            "the second path answers past the first in band"
        );
        assert!(
            matches!(rung([5e-9, 5e-9]), Rung::InBand(_)),
            "both in band: kept"
        );
    }

    /// **A degenerate path is set aside, and named only where no path is
    /// in band** ([`crate::ring_path::PathRefusal`]). On a cylinder, a pair
    /// ending on the axis offers no paths: its turn's parallel has no
    /// radius, so no seam. Read as [`super::path_ring_side`] reads its
    /// offers: alone it refuses [`JoinError::DegeneratePath`]; beside a
    /// pair read in band, in either order, the refusal is the in-band
    /// one ([`JoinError::Escalated`]), since a finer tolerance may decide
    /// it; beside a pair read in the zero band the ring is undecided, as
    /// it was with that pair alone; and a pair that decides answers past
    /// it.
    #[test]
    fn a_degenerate_path_is_named_only_where_no_path_is_in_band() {
        use super::{FaceKey, JoinError};
        use crate::ring_path::{PathRefusal, Quadric};
        use geom_core::{Point3, UnitVec3Error, Vec3};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let carrier = super::Carrier::Quadric(Quadric::of(&cylinder).unwrap());
        let face = FaceKey::default();
        let fine = (Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.5));
        let on_axis = (Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 0.0, 0.5));
        let frame = carrier.paths(on_axis, band).err();
        assert!(
            matches!(
                frame,
                Some(PathRefusal::Frame {
                    site,
                    cause: UnitVec3Error::Degenerate,
                }) if site == crate::ring_path::RingPathRead::ParallelSeam.erased()),
            "a pair ending on the axis: {frame:?}"
        );
        let side = |offers: &[(Point3<f64>, Point3<f64>)], margin: f64| {
            super::climb_paths(
                offers.iter().map(|&ends| carrier.paths(ends, band)),
                |paths| {
                    super::paths_rung(paths, |_| {
                        Ok(crate::validate::decide(
                            geom_core::test_support::StandIn::Reading,
                            Margin::of(margin),
                            band,
                        )
                        .map_err(geom_core::Escalation::erased)
                        .map(|sign| (sign != Sign::Zero).then_some(sign))?)
                    })
                },
            )
            .map_err(|refusal| refusal.at(face))
        };
        let alone = side(&[on_axis], -1.0);
        assert!(
            matches!(
                alone,
                Err(JoinError::DegeneratePath {
                    site,
                    ..
                }) if site == crate::ring_path::RingPathRead::ParallelSeam.erased()),
            "only degenerate paths: {alone:?}"
        );
        for offers in [[on_axis, fine], [fine, on_axis]] {
            let mixed = side(&offers, 5e-9);
            assert!(
                matches!(mixed, Err(JoinError::Escalated { .. })),
                "a degenerate and an in-band pair: the in-band one, {mixed:?}"
            );
            let past = side(&offers, -1.0);
            assert!(
                matches!(past, Ok(Some(Sign::Negative))),
                "a degenerate pair is set aside: {past:?}"
            );
            let passed = side(&offers, 0.0);
            assert!(
                matches!(passed, Ok(None)),
                "a degenerate pair beside one read in the zero band: undecided, {passed:?}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod cone_ring_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod island_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod oval_wall_rows;
#[cfg(test)]
mod ring_side_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod seam_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod section_end_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod sibling_escalation_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod sphere_island_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_wall_ring_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torus_chord_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torus_ring_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod wall_ring_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// A section case's name, for a failed row's message.
    fn case_name<T: Decide>(case: &SectionCase<T>) -> &'static str {
        match case {
            SectionCase::Straight(_) => "straight",
            SectionCase::Tangent(_) => "tangent",
            SectionCase::Conic(_) => "conic",
            SectionCase::Open(_) => "open conic",
            SectionCase::Loops { .. } => "loops",
        }
    }
    use crate::entity::FaceKey;
    use geom_core::Tol;

    use geom_core::{Point3, Vec3};

    /// **A crossing run back restates its rows, and refuses an arc rim by
    /// name** ([`run_back`]): the shared row's images on an edge over
    /// `[0, 1]` are read at `−t` over `[−1, 0]`, in the pair's order, a
    /// witness stands, and an arc rim's image states no run back.
    #[test]
    fn a_crossing_run_back_restates_its_rows() {
        use geom_brep::{CurveSelector, EdgeDescriptionSpec, Pcurve, SharedRow, Structural};
        let key = |n: u64| SurfaceKey::from(slotmap::KeyData::from_ffi((1 << 32) | n));
        let (own, other) = (key(1), key(2));
        let pair = geom_brep::SurfacePair::new(own, other);
        let o = Point3::new(1.0, 2.0, 3.0);
        let run = |selector| {
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection { pair, selector },
                carrier: geom_brep::StatedCurve::new(geom::Curve3::line(
                    o,
                    geom_core::UnitVec3::along(Vec3::unit_z()),
                )),
                param_start: 0.0,
                param_end: 1.0,
            };
            run_back(&spec, FaceKey::default(), Some(own))
        };
        let row = |a, b| {
            let row = SharedRow::new(pair, (own, a), (other, b)).unwrap();
            CurveSelector::Structural(Structural::SharedRow(row))
        };
        let up = Pcurve::iso_column(0.0, (0.0, 1.0), (0.0, 1.0));
        let down = Pcurve::iso_column(1.0, (1.0, 0.0), (0.0, 1.0));
        let back = run(row(up.clone(), down.clone())).unwrap();
        assert_eq!((back.param_start, back.param_end), (-1.0, 0.0));
        let EdgeDescriptionSpec::Intersection {
            pair: kept,
            selector: CurveSelector::Structural(Structural::SharedRow(rows)),
        } = &back.description
        else {
            panic!("a shared row stays one: {:?}", back.description);
        };
        assert_eq!(*kept, pair);
        for (image, was) in [(own, &up), (other, &down)] {
            let image = rows.image_on(pair, image).unwrap();
            for t in [-1.0, -0.25, 0.0] {
                assert_eq!(
                    format!("{:?}", image.eval(t)),
                    format!("{:?}", was.eval(-t))
                );
            }
        }
        let back = run(CurveSelector::Witness(o)).unwrap();
        assert!(
            matches!(
                back.description,
                EdgeDescriptionSpec::Intersection {
                    selector: CurveSelector::Witness(p),
                    ..
                } if p.same_bits(o)
            ),
            "a witness is a point of the locus"
        );
        let rim = Pcurve::IsoArc {
            line: geom_brep::ChartLine::row(0.0),
            g0: 0.0,
            gd: 1.0,
            t0: 0.0,
            angle: 1.0,
            breaks: geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            ends: Box::default(),
        };
        let refused = run(row(rim.clone(), rim));
        assert!(
            matches!(&refused, Err(JoinError::SectionInvariant { what, .. }) if *what == ARC_RIM_BACK),
            "{refused:?}"
        );
    }

    /// A body with one cylinder face (unit radius about z) and two
    /// vertices on the tilted section ellipse this fixture's own plane
    /// cuts (tilt φ = 0.5 about y), at conic parameters θ = 0 and
    /// θ = π/2 — the chord endpoints `chord_spec` connects.
    fn cyl_fixture() -> (
        crate::Body<f64>,
        crate::entity::FaceKey,
        crate::entity::VertexKey,
        crate::entity::VertexKey,
        SectionCtx<f64>,
    ) {
        let phi = 0.5f64;
        let plane = crate::test_support::split_plane(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(phi.sin(), 0.0, phi.cos()),
            Tol::witness(),
        );
        let normal = plane.normal.get();
        // The section ellipse of (plane × unit cylinder about z):
        // center at the axis piercing (origin), minor dir ŵ =
        // normalize(ẑ×n̂) = ŷ… compute points directly from the
        // closed form: v̂ = ŷ, û = v̂×n̂; a = 1/cos φ, b = 1.
        let v_e = Vec3::new(0.0, 1.0, 0.0);
        let u_e = v_e.cross(normal);
        let a = 1.0 / phi.cos();
        let at = |theta: f64| -> Point3<f64> {
            let (s, c) = geom_core::Real::sin_cos(theta);
            Point3::origin() + u_e * (a * c) + v_e * s
        };
        let p1 = at(0.0);
        let p2 = at(core::f64::consts::FRAC_PI_2);
        let mut body = crate::Body::<f64>::new();
        let seed = body.mvfs(p1, geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Cylinder {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let mev = body
            .mev_line(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p2,
                Tol::witness(),
            )
            .unwrap();
        let ctx = SectionCtx {
            origin: plane.origin,
            normal: plane.normal,
            plane_key: None,
        };
        (body, seed.face, seed.vertex, mev.vertex, ctx)
    }

    /// Mints a certified rim arc (unit circle at z = 0 on the fixture's
    /// cylinder, parameter = chart azimuth because the circle's `u_ref`
    /// is the chart's) as an independent edge of `body`, and returns its
    /// forward half-edge — the RUN the window is derived from. The
    /// interval must be forward and shorter than a period (the ordinary
    /// certification gates).
    fn rim_run(body: &mut crate::Body<f64>, t0: f64, t1: f64) -> crate::entity::HalfEdgeKey {
        let carrier = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        // The seed solid first: `mvfs` asserts tier-1 validity, and a
        // surface nothing references yet is an orphan.
        let seed = body
            .mvfs(carrier.eval(t0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let cyl = body.add_surface(geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        });
        let plane = body.add_surface(geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        });
        let made = body
            .mev(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                carrier.eval(t1),
                EdgeCurveSpec {
                    description: geom_brep::EdgeDescriptionSpec::Intersection {
                        pair: geom_brep::SurfacePair::new(cyl, plane),
                        selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
                    },
                    carrier: geom_brep::StatedCurve::new(carrier),
                    param_start: t0,
                    param_end: t1,
                },
                Tol::witness(),
            )
            .unwrap();
        body.get_edge(made.edge).unwrap().he_plus
    }

    /// What two faces of one unit wall are cut in by the plane `x = 1/2`
    /// leaned by `lean`: each face's part of the wall's one section
    /// ([`CutWall::section`]), and what it reads over its own reach. The
    /// first stands over `[0, 1/8]` along the axis, the second over
    /// `[1, 4]`, so a lean can show over the wall and not over the first.
    fn cut_of_two_faces<T>(lean: T) -> [[Result<SectionCase<T>, JoinError>; 2]; 2]
    where
        T: crate::props::AtRestPolicy + geom_brep::ScalarLanes,
    {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let lift = |x: f64, y: f64, z: f64| Vec3::new(x, y, z).map(T::from_f64);
        let surface = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), lift(0.0, 0.0, 1.0), lift(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture_at(1.0, tol),
        };
        let mut body = crate::Body::<T>::new();
        let mut face = |azimuth: f64, from: f64, to: f64| {
            let at = |z: f64| Point3::origin() + lift(azimuth.cos(), azimuth.sin(), z);
            let seed = body.mvfs(at(from), geom_brep::FaceSense::ALONG).unwrap();
            let wall = crate::construction::FaceSurface::New {
                surface: surface.clone(),
                sense: geom_brep::FaceSense::ALONG,
            };
            body.set_face_surface(seed.face, wall).unwrap();
            let site = crate::construction::MevSite::Lone {
                r#loop: seed.r#loop,
            };
            body.mev_line(site, at(to), tol).unwrap();
            (seed.face, seed.vertex)
        };
        let faces = [face(1.0, 0.0, 0.125), face(2.0, 1.0, 4.0)];
        let normal = UnitVec3::along(Vec3::new(T::one(), T::zero(), lean));
        let origin = Point3::origin() + lift(0.5, 0.0, 0.0);
        let least = faces[0].1.min(faces[1].1);
        let on = faces.map(|(f, _)| f);
        let wall = CutWall::of(&body, &surface, (origin, normal), (&on, least), band);
        faces.map(|(face, at)| {
            let part = wall.section(face);
            let own = wall_section(&body, band, origin, normal, face, at);
            [
                part.map(|read| read.case.clone()),
                own.map(|read| read.unwrap().case),
            ]
        })
    }

    fn cut_kind<T: Real>(case: &Result<SectionCase<T>, JoinError>) -> &'static str {
        match case {
            Ok(SectionCase::Conic(_)) => "conic",
            Ok(SectionCase::Straight(_)) => "rulings",
            Err(JoinError::Escalated { .. }) => "open",
            Err(refused) => panic!("a lean off a cylinder's rulings: {refused:?}"),
            Ok(_) => panic!("a lean off a cylinder's rulings reads rulings or a conic"),
        }
    }

    /// **Both faces of a wall take one section**, for a lean from far under
    /// the band to far past it, at `f64` and over an enclosure: rulings, one
    /// conic of one statement, or one refusal. Red where each face reads over
    /// its own reach, which the row checks would choose otherwise for some of
    /// these leans.
    #[test]
    fn the_faces_of_a_wall_take_its_one_section() {
        fn series<T>()
        where
            T: crate::props::AtRestPolicy + geom_brep::ScalarLanes,
        {
            let zero = Band::linear(Tol::witness()).unwrap().zero();
            let mut seen = std::collections::BTreeSet::new();
            let mut parted = 0;
            for step in -12..36 {
                let lean = zero * 2.0_f64.powf(f64::from(step) / 3.0);
                let [[a, own_a], [b, own_b]] = cut_of_two_faces(T::from_f64(lean));
                assert_eq!(cut_kind(&a), cut_kind(&b), "{} at {lean:e}", T::NAME);
                if let (Ok(SectionCase::Conic(a)), Ok(SectionCase::Conic(b))) = (&a, &b) {
                    assert!(a.carrier.states_as(&b.carrier), "{} at {lean:e}", T::NAME);
                }
                seen.insert(cut_kind(&a));
                parted += usize::from(cut_kind(&own_a) != cut_kind(&own_b));
            }
            assert_eq!(
                Vec::from_iter(seen),
                ["conic", "open", "rulings"],
                "{}",
                T::NAME
            );
            assert!(parted > 0, "{}: a reach enters the choice", T::NAME);
        }
        series::<f64>();
        series::<geom_core::Interval>();
    }

    /// **One hyperbola is one section for faces on both nappes**: the wall
    /// holds the pair of its branches, and each face takes the arc of the one
    /// that its own ends stand on. Red where the held section is of the nappe
    /// that asked first.
    #[test]
    fn a_hyperbola_serves_a_walls_faces_on_both_nappes() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let surface = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        // Where the plane `x = 0.3` meets the cone at height `z`.
        let at = |z: f64| Point3::new(0.3, (z * z - 0.09).sqrt(), z);
        let mut body = crate::Body::<f64>::new();
        let mut face = |side: f64| {
            let seed = body.mvfs(at(side), geom_brep::FaceSense::ALONG).unwrap();
            let wall = crate::construction::FaceSurface::New {
                surface: surface.clone(),
                sense: geom_brep::FaceSense::ALONG,
            };
            body.set_face_surface(seed.face, wall).unwrap();
            let site = crate::construction::MevSite::Lone {
                r#loop: seed.r#loop,
            };
            // Out along the ruling through the seed.
            let out = Point3::origin() + (at(side) - Point3::origin()) * 2.0;
            body.mev_line(site, out, tol).unwrap();
            (seed.face, seed.vertex)
        };
        let faces = [face(1.0), face(-1.0)];
        let least = faces[0].1.min(faces[1].1);
        let plane = (Point3::new(0.3, 0.0, 0.0), UnitVec3::along(Vec3::unit_x()));
        let on = faces.map(|(f, _)| f);
        let wall = CutWall::of(&body, &surface, plane, (&on, least), band);
        for ((face, _), side) in faces.into_iter().zip([1.0, -1.0]) {
            let WallSection { case, .. } = wall.section(face).unwrap();
            let SectionCase::Open(section) = case else {
                panic!("a plane along the axis cuts a cone in a hyperbola")
            };
            let ends = (at(side), at(2.0 * side));
            let (arc, t0, t1) = open_conic_arc(section, face, ends, band).unwrap();
            assert!(arc.eval(t0).distance(ends.0) < 1e-12, "{side}");
            assert!(arc.eval(t1).distance(ends.1) < 1e-12, "{side}");
            let mid = arc.eval(0.5 * (t0 + t1));
            assert!(mid.z * side > 1.0, "{side}: on its own nappe");
        }
    }

    /// **A box of leans that the wall leaves open is refused, and its narrower
    /// parts choose**: rulings at the low end, a conic at the high end.
    #[test]
    fn a_box_of_leans_is_refused_whole_and_chosen_in_its_parts() {
        use geom_core::Interval;
        let zero = Band::linear(Tol::witness()).unwrap().zero();
        let over = |lo: f64, hi: f64| {
            let lean = Interval::from_bounds(lo * zero, hi * zero);
            let [[a, _], [b, _]] = cut_of_two_faces(lean);
            assert_eq!(cut_kind(&a), cut_kind(&b));
            cut_kind(&a)
        };
        assert_eq!(over(0.01, 40.0), "open");
        assert_eq!(over(0.01, 0.1), "rulings");
        assert_eq!(over(20.0, 40.0), "conic");
    }

    /// **A wall's section reads at its base vertex, wherever the wall's
    /// origin is stored.** Row C's unit wall and the plane `x = 1`
    /// tangent to it along the base vertex's ruling, the axis tilted
    /// half the zero band toward the plane and the wall's origin stored
    /// 1000 m out along it either way. Read at the base vertex's foot,
    /// the tilt is in the zero band at the face extent and the gap is the
    /// radius: the tangent ruling. Read 1000 m away, the gap moved by
    /// `1000·θ`, five hundred times the band: two rulings on one side, no
    /// section on the other.
    #[test]
    fn a_walls_section_reads_at_its_base_vertex_wherever_the_origin_is_stored() {
        let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
        let base = Point3::new(1.0, 0.0, 0.0);
        let sin_beta: f64 = 0.5 * band.zero();
        let axis = Vec3::new(-sin_beta, 0.0, (1.0 - sin_beta * sin_beta).sqrt());
        let normal = UnitVec3::new(
            Vec3::new(1.0, 0.0, 0.0),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        for along in [1000.0, -1000.0] {
            let mut body = crate::Body::<f64>::new();
            let seed = body.mvfs(base, geom_brep::FaceSense::ALONG).unwrap();
            body.set_face_surface(
                seed.face,
                crate::construction::FaceSurface::New {
                    surface: geom::Surface::Cylinder {
                        frame: geom::Frame::new(
                            Point3::origin() + axis * along,
                            axis,
                            Vec3::unit_x(),
                        ),
                        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
            body.mev_line(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(1.0, 0.0, 1.0),
                Tol::witness(),
            )
            .unwrap();
            let got = wall_section(&body, band, base, normal, seed.face, seed.vertex);
            assert!(
                matches!(
                    got,
                    Ok(Some(WallSection {
                        case: SectionCase::Tangent(_),
                        ..
                    }))
                ),
                "stored {along} m along: the tangent ruling, got {:?}",
                got.map(|w| w.map(|w| case_name(&w.case)))
            );
        }
    }

    /// **A face shorter than the radius is levered at its face extent,
    /// not the radius.** Row C's wall and plane with the second vertex at
    /// `(1, 0, h)`, `h < r`, the plane tilted so the axis meets it at
    /// `sin β = k·ε/h`. A tilt moves the section by the tilt times the
    /// AXIAL distance from the base vertex's foot, at most `h`, so
    /// `geom_brep::SectionPoseRead::PlaneCylinderParallel` reads `k·ε`: in the band, and the table
    /// escalates. Floored at the foot's distance from the vertex (the
    /// radius), the lever read `k·ε·r/h`, definite from `k = 6` at
    /// `h = 0.5` and from `k = 3` at `h = 0.2`, and served a tilted
    /// ellipse. `k = 1.2` reads Zero if the lever is cut below `h`.
    #[test]
    fn a_short_faces_pose_is_levered_at_its_face_extent_not_the_radius() {
        let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
        let base = Point3::new(1.0, 0.0, 0.0);
        for h in [0.5, 0.2] {
            let mut body = crate::Body::<f64>::new();
            let seed = body.mvfs(base, geom_brep::FaceSense::ALONG).unwrap();
            body.set_face_surface(
                seed.face,
                crate::construction::FaceSurface::New {
                    surface: geom::Surface::Cylinder {
                        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
            body.mev_line(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(1.0, 0.0, h),
                Tol::witness(),
            )
            .unwrap();
            for k in [1.2, 3.0, 6.0, 8.0, 9.0, 9.9] {
                let sin_beta: f64 = k * band.zero() / h;
                let normal = UnitVec3::new(
                    Vec3::new((1.0 - sin_beta * sin_beta).sqrt(), 0.0, sin_beta),
                    geom_core::test_support::StandIn::Reading,
                    band,
                )
                .unwrap();
                let got = wall_section(&body, band, base, normal, seed.face, seed.vertex);
                assert!(
                    matches!(
                        got,
                        Err(JoinError::Escalated { ref diag, .. })
                            if diag.predicate == geom_brep::SectionPoseRead::PlaneCylinderParallel.erased()
                    ),
                    "h = {h}, k = {k}: an in-band tilt must escalate, got {:?}",
                    got.map(|w| w.map(|w| case_name(&w.case)))
                );
            }
        }
    }

    /// **A wall's pose is levered at its face extent, not a ball about
    /// the base vertex** (row C). A unit cylinder face about `z` whose
    /// base vertex `(1, 0, 0)` lies on the ruling the plane `x = 1`
    /// touches, its other vertex `(1, 0, 2)` a face extent of 2 away, past
    /// the radius; the plane through the base vertex tilted so the axis
    /// meets it at `sin β = k·ε/2`. Levered at the face extent,
    /// `geom_brep::SectionPoseRead::PlaneCylinderParallel` reads `k·ε`, in the band, and the table
    /// escalates. Levered at a ball of that radius about the base vertex,
    /// the axis's foot stood `r` inside it and the lever read
    /// `r + 2 = 3`: `1.5·k·ε`, a definite tilt for `k ≥ 7`, and a tilted
    /// ellipse. `k = 1.2` is in the band too, and reads Zero if the lever
    /// is cut below the face extent (the extent is past the radius, so the
    /// pivot's distance from the vertex, the lever's floor, does not hide
    /// the cut).
    #[test]
    fn a_walls_pose_is_levered_at_its_face_extent() {
        let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
        let base = Point3::new(1.0, 0.0, 0.0);
        let mut body = crate::Body::<f64>::new();
        let seed = body.mvfs(base, geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Cylinder {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        body.mev_line(
            crate::construction::MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Point3::new(1.0, 0.0, 2.0),
            Tol::witness(),
        )
        .unwrap();
        for k in [1.2, 6.0, 8.0, 9.0, 9.9] {
            let sin_beta: f64 = k * band.zero() / 2.0;
            let normal = UnitVec3::new(
                Vec3::new((1.0 - sin_beta * sin_beta).sqrt(), 0.0, sin_beta),
                geom_core::test_support::StandIn::Reading,
                band,
            )
            .unwrap();
            let got = wall_section(&body, band, base, normal, seed.face, seed.vertex);
            assert!(
                matches!(
                    got,
                    Err(JoinError::Escalated { ref diag, .. })
                        if diag.predicate == geom_brep::SectionPoseRead::PlaneCylinderParallel.erased()
                ),
                "k = {k}: an in-band tilt must escalate, got {:?}",
                got.map(|w| w.map(|w| case_name(&w.case)))
            );
        }
    }

    /// **A wall's pose is levered at its axial extent, its rim's bulge
    /// included, not the distance round it.** A unit wall about `z`
    /// trimmed at `φ = ±45°`, its rim one closed ellipse on the seam vertex
    /// `(1, 0, ±1)` (`oblique_rim_wall`), the rim's highest point or its
    /// lowest, and the plane through the vertex tilted so the axis meets
    /// it at `sin β = k·ε/2`. The rim reaches `2·tan |φ| = 2` down or up
    /// the axis from the vertex's foot, at its low crest or its high one, so
    /// `geom_brep::SectionPoseRead::PlaneCylinderParallel` reads `k·ε` and escalates at every `k` in
    /// the band. The vertex alone levers nothing and reads Zero (the
    /// tangent ruling); the rim's Euclidean reach from the vertex,
    /// `2/cos φ`, reads `√2·k·ε`, definite from `k = K/√2`, and serves a
    /// tilted ellipse.
    #[test]
    fn a_rims_bulge_levers_the_pose_along_the_axis() {
        let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
        let quarter = core::f64::consts::FRAC_PI_4;
        for (phi, frac) in [quarter, -quarter]
            .into_iter()
            .flat_map(|phi| [0.12, 0.8, 0.9, 0.99].map(|frac| (phi, frac)))
        {
            let (body, face, vertex) = crate::test_support_fixtures::oblique_rim_wall(phi);
            let base = body.resolve_vertex_point(vertex, Proven);
            let k = frac * Tol::witness().k();
            let sin_beta: f64 = k * band.zero() / 2.0;
            let normal = UnitVec3::new(
                Vec3::new((1.0 - sin_beta * sin_beta).sqrt(), 0.0, sin_beta),
                geom_core::test_support::StandIn::Reading,
                band,
            )
            .unwrap();
            let got = wall_section(&body, band, base, normal, face, vertex);
            assert!(
                matches!(
                    got,
                    Err(JoinError::Escalated { ref diag, .. })
                        if diag.predicate == geom_brep::SectionPoseRead::PlaneCylinderParallel.erased()
                ),
                "φ = {phi}, k = {k}: an in-band tilt over the rim must escalate, got {:?}",
                got.map(|w| w.map(|w| case_name(&w.case)))
            );
        }
    }

    /// **A short face is never turned definite by its wall's size.** A
    /// wall of radius `r` whose face is the lone ruling `(r, 0, 0)` to
    /// `(r, 0, 10 µm)`, cut by the plane through the vertex and the axis
    /// tilted so the axis meets it at `sin β = k·ε/10 µm`: the ruling
    /// leaves the plane by at most `k·ε`, so the section over it is the
    /// ruling pair (`Straight`) at every `k < 1`, on a 1 km wall and a
    /// 1 m one. Levered across the whole cylinder (`r + |gap|`) the tilt's
    /// second-order turn read `r·sin² β`, which served an ellipse on the
    /// 1 km wall and escalated on the 1 m one; the face reaches 10 µm
    /// across the wall and reads nothing.
    #[test]
    fn a_short_face_is_never_turned_definite_by_its_walls_size() {
        let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
        let e = 1e-5;
        for r in [1000.0, 1.0] {
            let base = Point3::new(r, 0.0, 0.0);
            let mut body = crate::Body::<f64>::new();
            let seed = body.mvfs(base, geom_brep::FaceSense::ALONG).unwrap();
            body.set_face_surface(
                seed.face,
                crate::construction::FaceSurface::New {
                    surface: geom::Surface::Cylinder {
                        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
            body.mev_line(
                crate::construction::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(r, 0.0, e),
                Tol::witness(),
            )
            .unwrap();
            for k in [0.5, 0.8, 0.95] {
                let c: f64 = k * band.zero() / e;
                let normal = UnitVec3::new(
                    Vec3::new(0.0, (1.0 - c * c).sqrt(), c),
                    geom_core::test_support::StandIn::Reading,
                    band,
                )
                .unwrap();
                let got = wall_section(&body, band, base, normal, seed.face, seed.vertex);
                assert!(
                    matches!(
                        got,
                        Ok(Some(WallSection {
                            case: SectionCase::Straight(_),
                            ..
                        }))
                    ),
                    "r = {r}, k = {k}: the ruling pair, got {:?}",
                    got.map(|w| w.map(|w| case_name(&w.case)))
                );
            }
        }
    }

    /// **A short patch on a large wall never takes its rims' whole turn
    /// for a conic.** A `1e5·ε × 1e3·ε`
    /// patch (100 µm × 1 µm at ε = 1e-9) of a 1 km wall, bounded by two rim
    /// arcs and two rulings, read at a corner and cut by the plane through that corner and the axis
    /// tilted by `sin β = k·zero/e` about the radial: the patch stands
    /// within `k·zero` of the corner's ruling. Read over the patch's cover
    /// the turn is Zero, and the section is the rulings; round the arcs'
    /// whole turn (2 km across) it would read definite (a conic).
    #[test]
    fn a_rim_patchs_turn_is_levered_at_its_arcs_not_their_whole_turn() {
        // Pinned to limb 2's kernel limit at ε = 1e-12: the 1 km-radius rim rounds at its radius
        // (`work/shell/the-closed-form-net-builder-rounds-at-a-km-radius-not-at-the-span.md`).
        test_utils::kernel_limit::pinned_row(
            geom_core::Tol::witness().eps(),
            &[test_utils::least_eps()],
            "a_rim_patchs_turn_is_levered_at_its_arcs_not_their_whole_turn",
            || {
                let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
                let eps = Tol::witness().eps();
                let (r, e, w) = (1000.0, 1e3 * eps, 1e5 * eps);
                let mut body = crate::Body::<f64>::new();
                let face = crate::test_support_fixtures::cyl_wall_sheet(
                    &mut body,
                    crate::test_support_fixtures::CylFrame::canonical(r),
                    (0.0, w / r),
                    (0.0, e),
                    Tol::witness(),
                );
                let base = Point3::new(r, 0.0, 0.0);
                let corner = body
                    .vertex_points()
                    .find(|(_, p)| (*p - base).norm() < 1e-9)
                    .map(|(v, _)| v)
                    .expect("the patch's corner");
                for k in [0.5, 0.8, 0.95] {
                    let c: f64 = k * band.zero() / e;
                    let normal = UnitVec3::new(
                        Vec3::new(0.0, (1.0 - c * c).sqrt(), c),
                        geom_core::test_support::StandIn::Reading,
                        band,
                    )
                    .unwrap();
                    let got = wall_section(&body, band, base, normal, face, corner);
                    assert!(
                        matches!(
                            &got,
                            Ok(Some(WallSection {
                                case: SectionCase::Straight(_),
                                ..
                            }))
                        ),
                        "k = {k}: the patch's rulings, got {:?}",
                        got.map(|w| w.map(|w| case_name(&w.case)))
                    );
                }
            },
        );
    }

    /// **The Boolean's germ join reads a rim patch at its own cover.**
    /// The germ join's wall side mints its chord through the split lane
    /// ([`JoinLane::Split`], `boolean::join`'s `split_curve`). A
    /// `1e5·ε × 1e3·ε` patch on a wall of radius `3·zero/c²` is cut by
    /// the plane through a corner and the axis tilted by
    /// `c = 0.5·zero/e`. Round the rims' whole turn the turn would move
    /// the patch by about `c²·r = 3·zero`, in the band; over the patch's
    /// own cover it moves it by about `0.5·zero`, so the rulings serve,
    /// and so does the chord.
    #[test]
    fn the_germ_join_reads_a_rim_patch_at_its_cover() {
        let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
        let eps = Tol::witness().eps();
        let (e, w) = (1e3 * eps, 1e5 * eps);
        let c: f64 = 0.5 * band.zero() / e;
        let r = 3.0 * band.zero() / (c * c);
        let mut body = crate::Body::<f64>::new();
        let face = crate::test_support_fixtures::cyl_wall_sheet(
            &mut body,
            crate::test_support_fixtures::CylFrame::canonical(r),
            (0.0, w / r),
            (0.0, e),
            Tol::witness(),
        );
        let base = Point3::new(r, 0.0, 0.0);
        let corners: Vec<_> = body.vertex_points().collect();
        let corner = corners
            .iter()
            .find(|(_, p)| (*p - base).norm() < 1e-9 * r)
            .map(|(v, _)| *v)
            .expect("the patch's corner");
        let other = corners
            .iter()
            .find(|(v, _)| *v != corner)
            .map(|(v, _)| *v)
            .expect("a second corner");
        let normal = Vec3::new(0.0, (1.0 - c * c).sqrt(), c);
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(base, normal, Vec3::unit_x()),
        };
        let wall = crate::test_support_fixtures::CylFrame::canonical(r)
            .surface::<f64>(geom_core::Tol::witness());
        let cover = crate::cover::face_cover(&body, face, band).unwrap();
        let (below, above) = crate::cover::axial_range(&cover, base, Vec3::unit_z());
        let across = crate::cover::face_reach_from(&body, face, base, band).unwrap();
        let reach = geom_brep::Reach::of_face(
            base,
            (geom_core::UnitVec3::exact_z(), (below, above)),
            across,
        );
        assert!(
            matches!(
                geom_brep::plane_cylinder_section(&plane, &wall, &reach, band),
                Ok(geom_brep::PlaneCylinderSection::ParallelLines { .. }
                    | geom_brep::PlaneCylinderSection::TangentLine(_))
            ),
            "the patch's cover serves the rulings"
        );
        let mut ctx = SectionCtx {
            origin: base,
            normal: UnitVec3::new(normal, geom_core::test_support::StandIn::Reading, band).unwrap(),
            plane_key: None,
        };
        let leave = Departure {
            dir: Vec3::unit_z(),
            datum: Datum::Germ,
        };
        let got = chord_spec(
            &mut body,
            band,
            JoinLane::Split(&mut ctx, super::SectionSource::OfChord),
            face,
            corner,
            other,
            leave,
        );
        assert!(
            matches!(got, Ok(None)),
            "the germ join's chord reads the rulings, which are straight: got {:?}",
            got.map(|s| s.is_some())
        );
    }

    /// **A face at one station is cut by a plane across the axis in a
    /// conic.** A unit wall about `z` whose face is the rim arc at `z = 0`
    /// from `(1, 0, 0)` a quarter turn round: it reaches nothing along the
    /// axis, so a tilt levered along the axis alone moves it by nothing,
    /// read Zero and minted rulings for the plane `z = 0` (the merge
    /// later refused them). The plane turns about the rulings' hinge, and
    /// the face reaches across the wall from there by up to its distance
    /// from the base vertex: the plane `z = 0` and the planes 30° and 60°
    /// off it are conics.
    #[test]
    fn a_face_at_one_station_is_cut_by_a_plane_across_the_axis_in_a_conic() {
        let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
        let carrier = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let base = carrier.eval(0.0);
        let mut body = crate::Body::<f64>::new();
        let seed = body.mvfs(base, geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Cylinder {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let cyl = body.get_face(seed.face).unwrap().surface;
        let rim_plane = body.add_surface(geom::Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        });
        let quarter = core::f64::consts::FRAC_PI_2;
        body.mev(
            crate::construction::MevSite::Lone {
                r#loop: seed.r#loop,
            },
            carrier.eval(quarter),
            EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::Intersection {
                    pair: geom_brep::SurfacePair::new(cyl, rim_plane),
                    selector: geom_brep::CurveSelector::Witness(carrier.mid_point(0.0, quarter)),
                },
                carrier: geom_brep::StatedCurve::new(carrier),
                param_start: 0.0,
                param_end: quarter,
            },
            Tol::witness(),
        )
        .unwrap();
        for degrees in [90.0_f64, 60.0, 30.0] {
            let tilt = degrees.to_radians();
            let normal = UnitVec3::new(
                Vec3::new(0.0, tilt.cos(), tilt.sin()),
                geom_core::test_support::StandIn::Reading,
                band,
            )
            .unwrap();
            let got = wall_section(&body, band, base, normal, seed.face, seed.vertex);
            assert!(
                matches!(
                    got,
                    Ok(Some(WallSection {
                        case: SectionCase::Conic(_),
                        ..
                    }))
                ),
                "{degrees}° off the axis: a conic, got {:?}",
                got.map(|w| w.map(|w| case_name(&w.case)))
            );
        }
    }

    /// **A one-sided face is levered from the rulings' hinge station
    /// either way.** A wall of radius `r` whose face is the lone ruling
    /// `(r, 0, 0)` to `(r, 0, e)`, `e` = 1 mm (less at a fine band, where
    /// the wall would stand past the session box), cut by the plane through the
    /// vertex tilted to `sin β = c`. The rulings this lane mints stand on
    /// the hinge through the foot's projection, `r·c` up the axis: with
    /// `r·c = e/2` the face reaches `e/2` from that station either way, so
    /// the tilt moves it by `c·e/2 = 0.6·Kε`, in the band, and the table
    /// escalates. Read as reaching `e` both ways from the vertex, the
    /// lever was `e + r·c` and served an ellipse (main's face extent, `e`,
    /// read `1.2·Kε` and served one too).
    #[test]
    fn a_one_sided_face_is_levered_from_the_hinge_station_either_way() {
        let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
        // The wall's radius is `e² / (2.4·Kε)`; `e` is shortened where a
        // millimetre would put the wall past the session box (at 1e-12,
        // 42 km), so the wall stands within 800 m.
        let e = 1e-3_f64.min((800.0 * 2.4 * band.escalate()).sqrt());
        let c: f64 = 1.2 * band.escalate() / e;
        let r = e / (2.0 * c);
        let base = Point3::new(r, 0.0, 0.0);
        let mut body = crate::Body::<f64>::new();
        let seed = body.mvfs(base, geom_brep::FaceSense::ALONG).unwrap();
        body.set_face_surface(
            seed.face,
            crate::construction::FaceSurface::New {
                surface: geom::Surface::Cylinder {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        body.mev_line(
            crate::construction::MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Point3::new(r, 0.0, e),
            Tol::witness(),
        )
        .unwrap();
        let normal = UnitVec3::new(
            Vec3::new((1.0 - c * c).sqrt(), 0.0, c),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .unwrap();
        let got = wall_section(&body, band, base, normal, seed.face, seed.vertex);
        assert!(
            matches!(
                got,
                Err(JoinError::Escalated { ref diag, .. })
                    if diag.predicate == geom_brep::SectionPoseRead::PlaneCylinderParallel.erased()
            ),
            "the tilt over the face from the hinge station is in the band, got {:?}",
            got.map(|w| w.map(|w| case_name(&w.case)))
        );
    }

    /// **A hole loop's re-homing ends in the walk decision's lever
    /// alone.** The join asks the walk of many vertices, so no margin it
    /// carries binds the operation: no tolerance is offered on a read
    /// margin or a straddle, and no box to subdivide.
    #[test]
    fn ring_homing_ends_in_the_walks_decision() {
        use crate::{Escalation, LoopDecision};
        use geom_core::{Decided, MarginDiag};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let read = 3e-9_f64
            .sign_within(band)
            .unwrap_err()
            .named(geom_core::test_support::StandIn::Reading.erased());
        let straddle = geom_core::k_stats::straddle(
            geom_core::test_support::StandIn::Reading,
            Decided {
                sign: Sign::Zero,
                margin: MarginDiag::value(0.5e-9),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
            Decided {
                sign: Sign::Positive,
                margin: MarginDiag::value(3e-8),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
            band,
        )
        .erased();
        let cases = [
            (
                LoopDecision::Ray,
                "where a test ray from a point meets the loop's boundary",
                "nudge the point so no boundary corner lines up with it",
            ),
            (
                LoopDecision::Boundary,
                "whether a point lies on the loop's boundary or clear of it",
                "move the point exactly onto the boundary or clearly off it",
            ),
        ];
        for (decision, subject, lever) in cases {
            for (escalation, diag) in [(Escalation::Margin, read), (Escalation::Straddle, straddle)]
            {
                let text = JoinError::RingHoming(PointInLoopError::Escalated {
                    r#loop: LoopKey::default(),
                    decision,
                    escalation,
                    diag,
                })
                .render(geom_brep::recourse::Reading::Build);
                assert_eq!(
                    text,
                    format!(
                        "re-homing a hole loop: {subject} is undecided: {}. Recourse: {lever}",
                        diag.payload()
                    ),
                    "{decision:?}, {escalation:?}"
                );
            }
        }
    }

    /// The split lane's adjacency question on a conic between edge (a
    /// cylinder cap's rim, which a planar divided face carries): the
    /// belly verdict and the coplanar verdict. The rim is the upper
    /// semicircle of the unit circle in z = 0, from (1, 0, 0) to
    /// (−1, 0, 0).
    #[test]
    fn split_lane_decides_a_conic_between_edge_against_its_section_plane() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let mut body = crate::Body::<f64>::new();
        let rim = rim_run(&mut body, 0.0, core::f64::consts::PI);
        let face = body.face_of_linked(rim);
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        body.set_face_surface_unvouched_for_tests(
            face,
            crate::construction::FaceSurface::New {
                surface: wall,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let verdict = |normal: Vec3<f64>, leave: Vec3<f64>| {
            let plane = crate::test_support::split_plane(Point3::origin(), normal, Tol::witness());
            let ctx = SectionCtx {
                origin: plane.origin,
                normal: plane.normal,
                plane_key: None,
            };
            let before = body.get_half_edge(rim).unwrap().prev;
            let leave = Leave {
                at: [(before, leave); 2],
                datum: Datum::Germ,
            };
            edge_is_paired_section(&body, (&ctx, &leave), rim, face, band).unwrap()
        };
        // A section plane through the rim's two ends and the cap's
        // centre (y = 0): the rim bellies to y = 1, so it is no section
        // segment and the chord is minted.
        assert_eq!(verdict(Vec3::unit_y(), Vec3::unit_y()), Some(false));
        // The section plane holding the whole rim (z = 0): it is the
        // section where the pairing leaves (1, 0, 0) along it, and the
        // other half of the circle is where it leaves the other way.
        assert_eq!(verdict(Vec3::unit_z(), Vec3::unit_y()), Some(true));
        assert_eq!(verdict(Vec3::unit_z(), -Vec3::unit_y()), Some(false));
    }

    /// `chord_spec` on the fixture's chord, θ = 0 to θ = π/2, with the
    /// section leaving θ = 0 along `leave`.
    fn spec_leaving(leave: Vec3<f64>) -> Result<Option<EdgeCurveSpec<f64>>, JoinError> {
        let leave = super::Departure {
            dir: leave,
            datum: super::Datum::Section,
        };
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (mut body, face, u1, u2, mut ctx) = cyl_fixture();
        chord_spec(
            &mut body,
            band,
            JoinLane::Split(&mut ctx, super::SectionSource::OfChord),
            face,
            u1,
            u2,
            leave,
        )
        .map(|chord| chord.map(|c| c.spec))
    }

    /// **The datum orients the chord.** The fixture's ellipse is
    /// `û·a·cos θ + ŷ·sin θ`, so its tangent at θ = 0 is `ŷ`: leaving
    /// along `+ŷ` the chord is the quarter through θ = π/4, leaving along
    /// `−ŷ` the three quarters through θ = −3π/4. Either way it runs from
    /// the first vertex to the second, and a datum of any positive
    /// length reads the same.
    #[test]
    fn the_datum_orients_the_chord() {
        let phi = 0.5f64;
        let n = Vec3::new(phi.sin(), 0.0, phi.cos());
        let u_e = Vec3::unit_y().cross(n);
        let at = |theta: f64| -> Point3<f64> {
            Point3::origin() + u_e * (theta.cos() / phi.cos()) + Vec3::unit_y() * theta.sin()
        };
        let pi = core::f64::consts::PI;
        for (what, leave, mid) in [
            ("the quarter", Vec3::unit_y(), at(pi / 4.0)),
            (
                "the quarter, a short datum",
                Vec3::unit_y() * 1e-3,
                at(pi / 4.0),
            ),
            ("the three quarters", -Vec3::unit_y(), at(-0.75 * pi)),
        ] {
            let spec = spec_leaving(leave).unwrap().expect("a conic chord");
            let c = &spec.carrier;
            let close = |p: Point3<f64>, q: Point3<f64>| (p - q).norm() < 1e-12;
            assert!(
                close(c.eval(spec.param_start), at(0.0)),
                "{what}: starts at u1"
            );
            assert!(
                close(c.eval(spec.param_end), at(pi / 2.0)),
                "{what}: ends at u2"
            );
            assert!(
                close(c.mid_point(spec.param_start, spec.param_end), mid),
                "{what}: passes {mid:?}"
            );
        }
    }

    /// **A split datum's Zero is a graze only along the section.** The
    /// fixture's tangent at θ = 0 is `ŷ` and its lever the unit
    /// cylinder's radius. `ŷ·5e-10` lies along the section and reads half
    /// the zero band — the needle cone's shape, a short product, not a
    /// crooked datum — so it grazes; `û_e = ŷ × n`, in the plane and
    /// normal to the section, and `û_e + ŷ·5e-10`, nearly so, are no
    /// departure along the section and name the invariant; `ŷ·5e-9`
    /// escalates naming `ChordJoinRead::ArcLeaveSection`.
    #[test]
    fn a_datum_off_the_section_refuses() {
        let phi = 0.5f64;
        let n = Vec3::new(phi.sin(), 0.0, phi.cos());
        let u_e = Vec3::unit_y().cross(n);
        let err = spec_leaving(Vec3::unit_y() * 5e-10).unwrap_err();
        assert!(
            matches!(err, JoinError::SectionDepartureGrazes { .. }),
            "along the section, inside the zero band: {err:?}"
        );
        for (what, leave) in [
            ("normal to the section", u_e),
            ("nearly normal to the section", u_e + Vec3::unit_y() * 5e-10),
        ] {
            let err = spec_leaving(leave).unwrap_err();
            assert!(
                matches!(err, JoinError::SectionInvariant { .. }),
                "{what}: {err:?}"
            );
        }
        let err = spec_leaving(Vec3::unit_y() * 5e-9).unwrap_err();
        let JoinError::Escalated { diag, .. } = err else {
            panic!("expected an escalation, got {err:?}");
        };
        assert_eq!(diag.predicate, ChordJoinRead::ArcLeaveSection.erased());
    }

    #[test]
    fn section_area_pair_carries_the_shared_recourse() {
        let face = FaceKey::default();
        let msg = JoinError::DegenerateSection { face }.render(geom_brep::recourse::Reading::Build);
        assert_eq!(
            msg.matches(JOIN_RECOURSE).count(),
            0,
            "a fault offers no lever: {msg}"
        );
        assert!(msg.contains(geom_core::KERNEL_DEFECT_ENDING), "{msg}");

        let msg = JoinError::Escalated {
            face,
            diag: Indeterminate {
                margin: geom_core::MarginDiag::value(5e-9),
                band: Band::new(1e-9, 1e-8).unwrap(),
                predicate: ChordJoinRead::SectionLoop.erased(),
                terminal_sliver: false,
            },
        }
        .render(geom_brep::recourse::Reading::Build);
        assert_eq!(msg.matches(JOIN_RECOURSE).count(), 1, "{msg}");
        assert!(!msg.contains("declare"), "{msg}");
    }

    /// **The anti-re-fork row for the arc a chord takes.** Its rungs —
    /// `ChordJoinRead::ArcLeaveGerm` and `ChordJoinRead::ArcLeaveSection`, one per
    /// datum, in this file — and the split's own walk heading,
    /// `SplitJoinRead::ConicHeading` in `splitting/join.rs`, are each
    /// decided in exactly ONE place in this crate, counted, not merely
    /// located: for most of this module's life `chord_spec` and
    /// `bool_planar_chord_spec` sat 500 lines apart carrying
    /// line-identical copies of their arc selection, and a cross-file
    /// guard would have been green throughout.
    ///
    /// On the split the walk and the chord read one sine on one lever
    /// ([`leaves_as`]): that is the one duplicate this row admits, and
    /// it names both halves so a third cannot join them unseen.
    ///
    /// **What it cannot match** — three shapes:
    ///
    /// 1. **A second rule under a FRESH predicate name**, re-deriving the
    ///    arc from the face. It surfaces as new rows in
    ///    `docs/K-REPORT.md`'s census, which is the mechanism that
    ///    already exists for that.
    /// 2. **A reading of the arc from `leaves_as`'s RESULT** —
    ///    recomputing it from the returned carrier's axis, say. The rung
    ///    still fires once, and no string search can see it.
    /// 3. **A copy in another crate.** The count is scoped to
    ///    `topo/src`; `crate::validate::decide` is `pub(crate)`, so a
    ///    foreign crate would have to call `geom_core`'s directly.
    #[test]
    fn the_chord_arc_rung_is_decided_in_one_place() {
        let files = crate::source_walk::crate_sources();
        // Assembled rather than spelled, so this file is subject to the
        // count like any other.
        for (rung, home) in [
            (
                format!("ChordJoinRead::{}", "ArcLeaveGerm"),
                "chord_join.rs",
            ),
            (
                format!("ChordJoinRead::{}", "ArcLeaveSection"),
                "chord_join.rs",
            ),
            (
                format!("SplitJoinRead::{}", "ConicHeading"),
                "splitting/join.rs",
            ),
        ] {
            let home = crate::source_walk::src_root().join(home);
            assert!(
                files.contains(&home),
                "the walk did not find {}",
                home.display()
            );
            let mut sites = 0;
            for path in &files {
                let text = std::fs::read_to_string(path).expect("a readable source file");
                let code = test_utils::source::code_only(&text);
                // DECIDE sites, counted on a whitespace-stripped copy so
                // a call broken across lines counts the same as an
                // inline one.
                let stripped: String = code.chars().filter(|c| !c.is_whitespace()).collect();
                sites += stripped.matches(&format!("decide({rung},")).count();
                // A rung chosen from a `match` and decided under a bound
                // name still counts: its spelling lives in its home.
                sites += stripped.matches(&format!("=>({rung},")).count();
                assert!(
                    path == &home || !code.contains(rung.as_str()),
                    "{} names {rung}: the chord's arc has been re-forked out of {}, which \
                     must hold the only one. Call `leaves_as` instead.",
                    path.display(),
                    home.display()
                );
            }
            assert_eq!(sites, 1, "{rung} is decided at {sites} site(s)");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod section_case_pair_tests {
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::JoinError;
    use super::{
        Quadric, SectionCase, SectionConic, SectionCurve, SectionEndReading, SectionReach,
        WallReach, quadric_loop_arc, section_case, section_end_reading,
    };
    use crate::entity::FaceKey;

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("a linear band")
    }

    fn reach() -> SectionReach<f64> {
        let reach = WallReach {
            at: Point3::origin(),
            axis: geom_core::UnitVec3::exact_z(),
            below: 4.0,
            above: 4.0,
            across: geom_core::test_support::fixture_lever(4.0),
        };
        SectionReach::Cylinder(reach)
    }

    fn plane() -> geom::Surface<f64> {
        geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.5),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
    }

    fn cylinder() -> geom::Surface<f64> {
        geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    fn sphere() -> geom::Surface<f64> {
        geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        }
    }

    /// The dispatch reads a PAIR: which member carries the plane is
    /// this table's question, not the caller's, so both orders name the
    /// same conic.
    #[test]
    fn the_pair_is_order_free() {
        let f = FaceKey::default();
        for (a, b) in [(plane(), cylinder()), (cylinder(), plane())] {
            let got = section_case(f, band(), &a, &b, reach()).expect("the rim arm is wired");
            let SectionCase::Conic(c) = got else {
                panic!("a square cut names a rim circle");
            };
            let (sa, sb) = c.conic().semi_axes();
            assert!((sa - 1.0).abs() < 1e-12 && (sb - 1.0).abs() < 1e-12);
        }
    }

    fn spheroid((a, c): (f64, f64)) -> geom::Surface<f64> {
        geom::Surface::Spheroid {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radii: geom::SpheroidRadii::fixture(a, c, geom_core::Tol::witness()),
        }
    }

    /// The plane `up` the axis whose normal leans `lean` off it.
    fn leant(up: f64, lean: f64) -> geom::Surface<f64> {
        geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, up),
                Vec3::new(lean.sin(), 0.0, lean.cos()),
                Vec3::new(lean.cos(), 0.0, -lean.sin()),
            ),
        }
    }

    /// The conic a leaning plane cuts in a spheroid.
    fn cut(radii: (f64, f64), lean: f64) -> SectionConic<f64> {
        let (plane, wall) = (leant(0.3 * radii.1, lean), spheroid(radii));
        let f = FaceKey::default();
        match section_case(f, band(), &plane, &wall, reach()).unwrap() {
            SectionCase::Conic(c) => c,
            _ => panic!("{radii:?}, {lean}: no conic"),
        }
    }

    /// **A spheroid's section stands in for the plane's own only where the
    /// table read the plane square to its axis**, and there a chord's refusal
    /// is read as a stood-in circle's.
    ///
    /// Mutants: the parallel read as the plane's own section; an aslant
    /// section read as stood in.
    #[test]
    fn a_spheroids_section_is_stood_in_only_square_to_its_axis() {
        for radii in [(1.0, 1.5), (1.5, 1.0)] {
            for (lean, want) in [
                (0.0, SectionEndReading::SquareToAxis),
                (0.5 * band().zero(), SectionEndReading::SquareToAxis),
                (1e-3, SectionEndReading::OnPlane),
                (0.7, SectionEndReading::OnPlane),
            ] {
                let read = section_end_reading(&SectionCurve::Conic(cut(radii, lean)));
                assert_eq!(read, Some(want), "{radii:?}, {lean}");
            }
        }
    }

    /// **A spheroid's loop carries a conic of it and no other**, whose image
    /// is no circle.
    ///
    /// Mutant: how far the image is from its circle not asked.
    #[test]
    fn a_spheroids_loop_carries_only_its_own_conics() {
        for (radii, other) in [((1.0, 1.5), (1.0, 1.6)), ((1.5, 1.0), (1.6, 1.0))] {
            let quadric = Quadric::of(&spheroid(radii)).unwrap();
            for (of, want) in [(radii, true), (other, false)] {
                let conic = cut(of, 0.7);
                let arc = quadric_loop_arc(&quadric, &conic.carrier, (0.0, 1.0), band()).unwrap();
                assert_eq!(arc.is_some(), want, "{radii:?}, of {of:?}");
            }
        }
    }

    /// A pair with no arm refuses TYPED. It must never fall through to
    /// `Straight`, which the callers mint a straight chord from.
    #[test]
    fn a_pair_without_a_plane_refuses_typed() {
        let f = FaceKey::default();
        for (a, b) in [
            (cylinder(), cylinder()),
            (cylinder(), sphere()),
            (sphere(), sphere()),
        ] {
            match section_case(f, band(), &a, &b, reach()) {
                Err(JoinError::SectionInvariant { .. }) => {}
                Err(e) => panic!("a curved pair must refuse SectionInvariant, got {e:?}"),
                Ok(_) => panic!("a curved pair must refuse typed, never classify"),
            }
        }
        match section_case(f, band(), &plane(), &plane(), reach()) {
            Err(JoinError::SectionInvariant { .. }) => {}
            Err(e) => panic!("a planar pair must refuse SectionInvariant, got {e:?}"),
            Ok(_) => panic!("a planar pair must refuse typed here, never classify"),
        }
    }
}

/// Rings on the run on a hand-built face: a 2×2 top face divided along its
/// diagonal, with rings on and off that run and segments still to be joined
/// between them.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod ring_on_the_run_tests {
    use super::*;
    use crate::euler::{MefSite, MevSite};
    use crate::null::NewVertexSide;
    use crate::test_support_fixtures::prism_z;
    use geom_brep::EdgeCurveSpec;
    use geom_core::{Point3, Tol};

    fn tol() -> Tol {
        Tol::witness()
    }

    fn joiner() -> ChordJoiner {
        ChordJoiner::new(Band::linear(tol()).unwrap())
    }

    /// The slab `[0,2]² × [0,1]`, its top face and that face's four
    /// corners, counterclockwise from (0, 0).
    fn slab() -> (Body<f64>, FaceKey, Vec<VertexKey>) {
        let p = prism_z::<f64>(
            &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)],
            0.0,
            1.0,
            tol(),
        );
        (p.body, p.top_face, p.top)
    }

    /// The half of `face`'s outer starting at `v`.
    fn outer_from(body: &Body<f64>, face: FaceKey, v: VertexKey) -> HalfEdgeKey {
        let outer = body.get_face(face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("outer is a cycle");
        };
        body.loop_cycle(first)
            .unwrap()
            .into_iter()
            .find(|&he| body.get_half_edge(he).unwrap().start == v)
            .unwrap()
    }

    /// An empty ring of `face` at `p`, the pierce ring's first step.
    fn empty_ring(body: &mut Body<f64>, face: FaceKey, p: Point3<f64>) -> LoopKey {
        let outer = body.get_face(face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("outer is a cycle");
        };
        let u = body.half_edge_start_point(first).unwrap();
        let chord = body
            .mev(
                MevSite::Fan {
                    he1: first,
                    he2: first,
                },
                p,
                EdgeCurveSpec::line_between(u, p),
                tol(),
            )
            .unwrap();
        body.kemr(chord.he_plus, chord.he_minus).unwrap().ring
    }

    /// A pierce ring of `face` at `p` with `struts` null edges, and the
    /// minus half of each strut.
    fn pierce_ring(
        body: &mut Body<f64>,
        face: FaceKey,
        p: Point3<f64>,
        struts: usize,
    ) -> (LoopKey, Vec<HalfEdgeKey>) {
        let ring = empty_ring(body, face, p);
        let mut anchor = None;
        let mut halves = Vec::new();
        for _ in 0..struts {
            let site = match anchor {
                None => MevSite::Lone { r#loop: ring },
                Some(he) => MevSite::Fan { he1: he, he2: he },
            };
            let s = body.mev_null(site, NewVertexSide::Above).unwrap();
            anchor.get_or_insert(s.he_plus);
            halves.push(s.he_minus);
        }
        (ring, halves)
    }

    /// Divides `face` along the chord from its corner `a` to its corner
    /// `b`, re-homing its rings, and returns the new face.
    fn divide(
        j: &mut ChordJoiner,
        body: &mut Body<f64>,
        face: FaceKey,
        (a, b): (VertexKey, VertexKey),
        later: &[[HalfEdgeKey; 2]],
    ) -> Result<FaceKey, JoinError> {
        let later: Vec<_> = later.iter().map(|&halves| (halves, None)).collect();
        divide_before(j, body, face, (a, b), &later)
    }

    /// [`divide`], with the middle of each segment still to be joined, a chord.
    fn divide_before(
        j: &mut ChordJoiner,
        body: &mut Body<f64>,
        face: FaceKey,
        (a, b): (VertexKey, VertexKey),
        later: &[([HalfEdgeKey; 2], Option<Point3<f64>>)],
    ) -> Result<FaceKey, JoinError> {
        let halves: Vec<_> = later.iter().map(|&(halves, _)| halves).collect();
        divide_asking(j, body, face, (a, b), &halves, &|_, at, asked| {
            Ok(later[at].1.filter(|_| asked == InsideAsked::ChordMiddles))
        })
    }

    /// [`divide`], where the segments still to be joined, by their `halves`,
    /// give the points `inside`.
    fn divide_asking(
        j: &mut ChordJoiner,
        body: &mut Body<f64>,
        face: FaceKey,
        (a, b): (VertexKey, VertexKey),
        halves: &[[HalfEdgeKey; 2]],
        inside: &InsideToCome<'_, f64>,
    ) -> Result<FaceKey, JoinError> {
        let (he1, he2) = (outer_from(body, face, a), outer_from(body, face, b));
        let made = body.mef_chord(MefSite::Chords { he1, he2 }, tol()).unwrap();
        let remainder = body.get_half_edge(he2).unwrap().parent_loop;
        let later = StillToJoin { halves, inside };
        j.rehome_rings(body, (face, remainder), made.face, &later, tol())?;
        Ok(made.face)
    }

    /// Asserts `got` is the ambiguous-homing refusal naming `ring`.
    fn refuses_at<R: core::fmt::Debug>(got: Result<R, JoinError>, ring: LoopKey) {
        match got {
            Err(JoinError::RingHomingAmbiguous { ring: r }) => assert_eq!(r, ring),
            other => panic!("expected RingHomingAmbiguous at {ring:?}, got {other:?}"),
        }
    }

    fn face_of(body: &Body<f64>, ring: LoopKey) -> FaceKey {
        body.get_loop(ring).unwrap().face
    }

    /// **A strut on the run goes where the ring is that it is still to be
    /// joined to**, and refuses where nothing is to be joined to it; a ring off
    /// the run is placed by its own point. An end on a face that is neither
    /// piece says nothing.
    #[test]
    fn a_strut_on_the_run_goes_with_what_it_is_still_to_be_joined_to() {
        for beside in [(1.5, 0.5), (0.5, 1.5)] {
            let (mut body, top, c) = slab();
            let (strut, s) = pierce_ring(&mut body, top, Point3::new(1.0, 1.0, 1.0), 2);
            let at = Point3::new(beside.0, beside.1, 1.0);
            let (off, o) = pierce_ring(&mut body, top, at, 1);
            // A half of the side wall, across the top's own edge.
            let wall = body.mate(outer_from(&body, top, c[0])).unwrap();
            let mut j = joiner();
            let alone = body.clone();
            for later in [&[][..], &[[s[1], wall]]] {
                let got = divide(&mut j, &mut alone.clone(), top, (c[0], c[2]), later);
                refuses_at(got, strut);
            }
            let later = [[s[0], o[0]], [s[1], wall]];
            divide(&mut j, &mut body, top, (c[0], c[2]), &later).unwrap();
            assert_eq!(face_of(&body, strut), face_of(&body, off));
        }
    }

    /// **A ring that one run placed speaks for its partner at the next, and its
    /// partner for it**: the first run goes through the strut, whose partner is
    /// below it, and the second through the partner, below the strut.
    ///
    /// Red where the strut is left in the face that the first run divided.
    #[test]
    fn a_ring_a_run_placed_is_placed_by_its_partner_at_the_next() {
        let p = prism_z::<f64>(
            &[
                (0.0, 0.0),
                (2.0, 0.0),
                (3.0, 1.0),
                (2.0, 2.0),
                (0.0, 2.0),
                (-1.0, 1.0),
            ],
            0.0,
            1.0,
            tol(),
        );
        let (mut body, top, c) = (p.body, p.top_face, p.top);
        let (strut, s) = pierce_ring(&mut body, top, Point3::new(1.0, 1.0, 1.0), 1);
        let (below, b) = pierce_ring(&mut body, top, Point3::new(1.5, 0.5, 1.0), 1);
        let later = [[s[0], b[0]]];
        let mut j = joiner();
        divide(&mut j, &mut body, top, (c[5], c[2]), &later).unwrap();
        let under = face_of(&body, below);
        assert_eq!(face_of(&body, strut), under);
        divide(&mut j, &mut body, under, (c[0], c[2]), &later).unwrap();
        let over = face_of(&body, strut);
        assert_eq!(face_of(&body, below), over);
        let corners = body
            .loop_vertices(body.get_face(over).unwrap().outer)
            .unwrap();
        assert!(corners.contains(&c[5]), "above the second run");
    }

    /// **A strut ring on a curved face no path places is read by its
    /// point in the new face** ([`super::ring_in_run`], the
    /// point-in-face door `boolean::fate::rehome` trusts): on a cylinder
    /// sheet over azimuths `[0.2, 1.4]`, a strut at azimuth 0.8 is inside,
    /// one at 2.5 on the carrier is outside, and one on the sheet's edge at
    /// azimuth 0.2 reads nothing. On a spline face it reads nothing
    /// whatever the point: its in-trim foot speaks for one sheet only.
    ///
    /// Red where the door's In and Out are swapped, or a spline face is
    /// read.
    #[test]
    fn a_strut_ring_on_a_curved_face_is_read_by_its_point_in_the_new_face() {
        let band = Band::linear(tol()).unwrap();
        let mut body = Body::<f64>::new();
        let sheet = crate::test_support_fixtures::cyl_wall_sheet(
            &mut body,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            tol(),
        );
        crate::test_support_fixtures::set_sheet_sense(
            &mut body,
            sheet,
            geom_brep::FaceSense::ALONG,
            tol(),
        );
        // The rings are held by a second face, as a ring being re-homed is
        // held by the face being divided, not by the new face it is read in.
        let holder = crate::test_support_fixtures::cyl_wall_sheet(
            &mut body,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (3.0, 4.0),
            (0.0, 1.0),
            tol(),
        );
        let at = |u: f64| Point3::new(u.cos(), u.sin(), 0.5);
        for (u, want, what) in [
            (0.8, Some(true), "inside the sheet"),
            (2.5, Some(false), "on the carrier, outside the sheet"),
            (0.2, None, "on the sheet's edge"),
        ] {
            let (ring, _) = pierce_ring(&mut body, holder, at(u), 1);
            let got = super::ring_in_run(&body, ring, sheet, band);
            assert!(matches!(got, Ok(g) if g == want), "a strut {what}: {got:?}");
        }
        let (mut dome, top) = crate::test_support_fixtures::domed_cube();
        let p = crate::test_support_fixtures::dome().eval(0.5, 0.5);
        let side = dome.faces().map(|(k, _)| k).find(|&k| k != top).unwrap();
        let (ring, _) = pierce_ring(&mut dome, side, p, 1);
        let got = super::ring_in_run(&dome, ring, top, band);
        assert!(
            matches!(got, Ok(None)),
            "a strut on a spline face reads nothing: {got:?}"
        );
    }

    /// **A joined ring is read by the vertex that decides**, whichever
    /// stands first: on the sheet of
    /// [`a_strut_ring_on_a_curved_face_is_read_by_its_point_in_the_new_face`],
    /// a chord up a ruling from the sheet's edge, whose vertex there reads
    /// nothing, to a point inside it or past it. Red where the ring's
    /// first vertex alone is read.
    #[test]
    fn a_joined_ring_on_a_curved_face_is_read_past_its_vertex_on_the_run() {
        let band = Band::linear(tol()).unwrap();
        let mut body = Body::<f64>::new();
        let [sheet, holder] = [(0.2, 1.4), (3.0, 4.0)].map(|azimuths| {
            crate::test_support_fixtures::cyl_wall_sheet(
                &mut body,
                crate::test_support_fixtures::CylFrame::canonical(1.0),
                azimuths,
                (0.0, 1.0),
                tol(),
            )
        });
        crate::test_support_fixtures::set_sheet_sense(
            &mut body,
            sheet,
            geom_brep::FaceSense::ALONG,
            tol(),
        );
        let at = |u: f64, z: f64| Point3::new(u.cos(), u.sin(), z);
        for (edge, off, inside) in [
            (at(0.8, 1.0), at(0.8, 0.5), true),
            (at(0.8, 1.0), at(0.8, 1.5), false),
        ] {
            for (p, q) in [(edge, off), (off, edge)] {
                let ring = empty_ring(&mut body, holder, p);
                body.mev(
                    MevSite::Lone { r#loop: ring },
                    q,
                    EdgeCurveSpec::line_between(p, q),
                    tol(),
                )
                .unwrap();
                let got = super::ring_in_run(&body, ring, sheet, band);
                assert!(
                    matches!(got, Ok(Some(g)) if g == inside),
                    "{p:?} to {q:?}: {got:?}"
                );
            }
        }
    }

    /// **A ring's vertices are all read, and have to agree**: on the same
    /// sheet, a chord from a point in band of the sheet's edge is read by
    /// its other end, whichever stands first, and one from inside the sheet
    /// to outside it is refused as crossing the run. Red where a vertex in
    /// band ends the reading, or the first decided vertex speaks for the
    /// ring.
    #[test]
    fn a_ring_on_both_sides_of_the_run_is_refused_and_one_in_band_is_read_past() {
        let band = Band::linear(tol()).unwrap();
        let mut body = Body::<f64>::new();
        let [sheet, holder] = [(0.2, 1.4), (3.0, 4.0)].map(|azimuths| {
            crate::test_support_fixtures::cyl_wall_sheet(
                &mut body,
                crate::test_support_fixtures::CylFrame::canonical(1.0),
                azimuths,
                (0.0, 1.0),
                tol(),
            )
        });
        crate::test_support_fixtures::set_sheet_sense(
            &mut body,
            sheet,
            geom_brep::FaceSense::ALONG,
            tol(),
        );
        let at = |z: f64| Point3::new(0.8f64.cos(), 0.8f64.sin(), z);
        let near = 1.0 + 0.5 * (band.zero() + band.escalate());
        let read = |body: &mut Body<f64>, (p, q): (Point3<f64>, Point3<f64>)| {
            let ring = empty_ring(body, holder, p);
            body.mev(
                MevSite::Lone { r#loop: ring },
                q,
                EdgeCurveSpec::line_between(p, q),
                tol(),
            )
            .unwrap();
            super::ring_in_run(body, ring, sheet, band)
        };
        let (strut, _) = pierce_ring(&mut body, holder, at(near), 1);
        assert!(
            matches!(
                super::ring_in_run(&body, strut, sheet, band),
                Err(JoinError::Escalated { .. })
            ),
            "the near point is in band of the sheet's edge"
        );
        for (off, inside) in [(0.5, true), (1.5, false)] {
            for ends in [(at(near), at(off)), (at(off), at(near))] {
                let got = read(&mut body, ends);
                assert!(
                    matches!(got, Ok(Some(g)) if g == inside),
                    "{ends:?}: {got:?}"
                );
            }
        }
        for ends in [(at(0.5), at(1.5)), (at(1.5), at(0.5))] {
            let got = read(&mut body, ends);
            assert!(
                matches!(got, Err(JoinError::SectionInvariant { .. })),
                "a ring across the run: {got:?}"
            );
        }
    }

    /// **A pierce point half a band past the zero band off its carrier is
    /// read, not a premise broken** ([`super::ring_in_run`]): the contact
    /// that decided a pierce bounds its point, and decides no residual of
    /// it. A planar face and a cylinder alike place the point by the trim
    /// alone: a second reading of the carrier would refuse what the contact
    /// settled.
    ///
    /// Red (a panic in `Held::check`) where the point is held as
    /// constructed on the carrier.
    #[test]
    fn a_strut_a_hair_past_the_band_off_its_carrier_is_read() {
        let band = Band::linear(tol()).unwrap();
        let off = 1.5 * band.zero();
        let (mut body, top, _) = slab();
        let side = body.faces().map(|(k, _)| k).find(|&k| k != top).unwrap();
        for (x, want) in [(1.0, true), (3.0, false)] {
            let (ring, _) = pierce_ring(&mut body, side, Point3::new(x, 1.0, 1.0 + off), 1);
            let got = super::ring_in_run(&body, ring, top, band);
            assert!(matches!(got, Ok(Some(g)) if g == want), "x = {x}: {got:?}");
        }
        let [sheet, holder] = [(0.2, 1.4), (3.0, 4.0)].map(|window| {
            crate::test_support_fixtures::cyl_wall_sheet(
                &mut body,
                crate::test_support_fixtures::CylFrame::canonical(1.0),
                window,
                (0.0, 1.0),
                tol(),
            )
        });
        // The sheet's loop as its sense has it: the face is the window.
        let sense = geom_brep::FaceSense::ALONG;
        crate::test_support_fixtures::set_sheet_sense(&mut body, sheet, sense, tol());
        for (u, want) in [(0.8f64, true), (1.8, false)] {
            let r = 1.0 + off;
            let p = Point3::new(r * u.cos(), r * u.sin(), 0.5);
            let (ring, _) = pierce_ring(&mut body, holder, p, 1);
            let got = super::ring_in_run(&body, ring, sheet, band);
            assert!(
                matches!(got, Ok(Some(g)) if g == want),
                "on the cylinder at {u}: {got:?}"
            );
        }
    }

    /// **A tied ring is homed by the division of the piece with area, and one
    /// left on another piece refuses** ([`ChordJoiner::settle_ties`]): a
    /// hexagon cut across its middle, a ring in its upper half tied by hand
    /// between the two halves. The next chord divides that half. *Breaks if* a
    /// ring on the lower half's face is taken as homed there.
    #[test]
    fn a_tied_ring_is_homed_by_the_division_of_its_piece() {
        let corners = [
            (2.0, 0.0),
            (1.0, 2.0),
            (-1.0, 2.0),
            (-2.0, 0.0),
            (-1.0, -2.0),
            (1.0, -2.0),
        ];
        // The chord from (2, 0) to (-1, 2) leaves the first point above it and
        // the second below.
        let poses = [((0.0, 1.8), true), ((0.5, 0.2), false)];
        for ((x, y), is_above) in poses {
            for left_astray in [false, true] {
                let p = prism_z::<f64>(&corners, 0.0, 1.0, tol());
                let (mut body, top, c) = (p.body, p.top_face, p.top);
                let mut j = joiner();
                let half = divide(&mut j, &mut body, top, (c[0], c[3]), &[]).unwrap();
                let height = |body: &Body<f64>, f| {
                    let outer = body.get_face(f).unwrap().outer;
                    let points = loop_points(body, outer).unwrap();
                    points.iter().map(|p| p.y).sum::<f64>()
                };
                let (upper, lower) = if height(&body, half) > 0.0 {
                    (half, top)
                } else {
                    (top, half)
                };
                let on = if left_astray { lower } else { upper };
                let ring = empty_ring(&mut body, on, Point3::new(x, y, 1.0));
                j.tie(ring, vec![lower, upper]);
                let divided = divide(&mut j, &mut body, upper, (c[0], c[2]), &[]);
                if left_astray {
                    assert!(
                        matches!(
                            divided,
                            Err(JoinError::SectionInvariant { face, what })
                                if face == upper && what.contains("with no area")
                        ),
                        "{divided:?}"
                    );
                    continue;
                }
                let new = divided.unwrap();
                let new_is_above = height(&body, new) > height(&body, upper);
                let home = if new_is_above == is_above { new } else { upper };
                assert_eq!(body.get_loop(ring).unwrap().face, home, "({x}, {y})");
                assert!(j.finish(&body).is_ok(), "nothing pending");
            }
        }
    }

    /// A ring of `face` that is one straight edge from `p` to `q`, both on
    /// the slab's diagonal, and its half that starts at `p`.
    fn edge_ring(
        body: &mut Body<f64>,
        face: FaceKey,
        (p, q): (f64, f64),
    ) -> (LoopKey, HalfEdgeKey) {
        let [p, q] = [p, q].map(|x| Point3::new(x, x, 1.0));
        let ring = empty_ring(body, face, p);
        let site = MevSite::Lone { r#loop: ring };
        let line = EdgeCurveSpec::line_between(p, q);
        let edge = body.mev(site, q, line, tol()).unwrap();
        (ring, edge.he_plus)
    }

    /// **A ring on the run goes where the halves are that it is still to be
    /// joined to** ([`Together`]): two rings, each one
    /// edge along the diagonal the slab's top is divided on. The first is
    /// to be joined to a strut beside the diagonal, on either side of it,
    /// and the second to the first, so the second goes by the first,
    /// whichever the face lists first.
    ///
    /// Red where only the rings are asked that a placed one is joined to.
    #[test]
    fn a_ring_on_the_run_goes_where_its_partner_is() {
        for beside in [(1.8, 0.2), (0.2, 1.8)] {
            for first_listed in [true, false] {
                let (mut body, top, c) = slab();
                let ends = [(0.4, 0.8), (1.2, 1.6)];
                let ends = if first_listed {
                    ends
                } else {
                    [ends[1], ends[0]]
                };
                let rings = ends.map(|e| edge_ring(&mut body, top, e));
                let [near, far] = if first_listed {
                    rings
                } else {
                    [rings[1], rings[0]]
                };
                let at = Point3::new(beside.0, beside.1, 1.0);
                let (strut, s) = pierce_ring(&mut body, top, at, 1);
                let far_side = body.mate(near.1).unwrap();
                let later = [[near.1, s[0]], [far.1, far_side]];
                let mut j = joiner();
                divide(&mut j, &mut body, top, (c[0], c[2]), &later).unwrap();
                let home = face_of(&body, strut);
                assert_eq!([near.0, far.0].map(|r| face_of(&body, r)), [home; 2]);
            }
        }
    }

    /// **Partners in both pieces of the face are a defect**: no division
    /// crosses a segment.
    #[test]
    fn a_ring_on_the_run_has_one_home() {
        let (mut body, top, c) = slab();
        let ring = edge_ring(&mut body, top, (0.4, 0.8));
        let beside = [(1.8, 0.2), (0.2, 1.8)]
            .map(|(x, y)| pierce_ring(&mut body, top, Point3::new(x, y, 1.0), 1).1[0]);
        let later = beside.map(|s| [ring.1, s]);
        let got = divide(&mut joiner(), &mut body, top, (c[0], c[2]), &later);
        assert!(
            matches!(got, Err(JoinError::SectionInvariant { what, .. }) if what == super::RING_CROSSED),
            "{got:?}"
        );
    }

    /// **A polygon whose every site is on the run goes where the middles of
    /// its segments are** ([`ChordJoiner::rehome_rings`]), every ring of it,
    /// and two middles that say two sides are a defect. One on the run says
    /// nothing, and one in band is passed over beside one that decides, and
    /// escalates alone. None is asked where a placed ring reaches the polygon.
    ///
    /// Red where the middles are not asked, where they are asked of a polygon
    /// that a placed ring reaches, and where one speaks for all.
    #[test]
    fn a_polygon_with_every_site_on_the_run_goes_by_the_middles_of_its_segments() {
        let band = Band::linear(tol()).unwrap();
        let at = |x, y| Some(Point3::new(x, y, 1.0));
        // Whether each strut is beside the strut that is off the run, at
        // `(1.8, 0.2)`.
        let read = |middles: [Option<Point3<f64>>; 2], reached: bool| {
            let (mut body, top, c) = slab();
            let [a, b] =
                [0.5, 1.5].map(|x| pierce_ring(&mut body, top, Point3::new(x, x, 1.0), 2).1);
            let (low, l) = pierce_ring(&mut body, top, Point3::new(1.8, 0.2, 1.0), 1);
            let mut later = vec![([a[0], b[0]], middles[0]), ([a[1], b[1]], middles[1])];
            if reached {
                later.push(([b[1], l[0]], None));
            }
            divide_before(&mut joiner(), &mut body, top, (c[0], c[2]), &later)?;
            let low = face_of(&body, low);
            Ok::<_, JoinError>([a[0], b[0]].map(|he| {
                let ring = body.get_half_edge(he).unwrap().parent_loop;
                face_of(&body, ring) == low
            }))
        };
        let (beside, across, on) = (at(1.5, 0.5), at(0.5, 1.5), at(1.0, 1.0));
        let near = at(1.0 + 1.5 * band.zero() * 2f64.sqrt(), 1.0);
        for other in [beside, on, near, None] {
            for middles in [[beside, other], [other, beside]] {
                assert_eq!(read(middles, false).unwrap(), [true; 2], "{middles:?}");
            }
        }
        assert_eq!(read([across; 2], false).unwrap(), [false; 2]);
        assert_eq!(read([across; 2], true).unwrap(), [true; 2]);
        for middles in [[on; 2], [None; 2]] {
            let got = read(middles, false);
            assert!(
                matches!(got, Err(JoinError::RingHomingAmbiguous { .. })),
                "{middles:?}: {got:?}"
            );
        }
        for middles in [[near; 2], [near, on], [None, near]] {
            let got = read(middles, false);
            assert!(
                matches!(&got, Err(JoinError::RingHoming(e)) if matches!(e.refusal(), Ok(Refusal::Margin(_)))),
                "{middles:?}: {got:?}"
            );
        }
        for middles in [[beside, across], [across, beside]] {
            let got = read(middles, false);
            assert!(
                matches!(got, Err(JoinError::SectionInvariant { what, .. }) if what == super::RING_CROSSED),
                "{got:?}"
            );
        }
    }

    /// **A later question is asked only where every point of the ones before it is
    /// on the run** ([`InsideAsked`]): the middles of the chords, those of the
    /// other segments, and the points past them. The first that says a side is
    /// believed, whatever a later one would say, and one that is left in band
    /// refuses, though a later one would decide.
    ///
    /// Red where a later question is asked beside an earlier one or in its
    /// place, or where a point in band is gone past as one on the run.
    #[test]
    fn points_past_the_middles_are_asked_only_where_every_middle_is_on_the_run() {
        let band = Band::linear(tol()).unwrap();
        let at = |x, y| Some(Point3::new(x, y, 1.0));
        let (low, high, on) = (at(1.5, 0.5), at(0.5, 1.5), at(1.0, 1.0));
        let near = at(1.0 + 1.5 * band.zero() * 2f64.sqrt(), 1.0);
        // Whether the two struts of the polygon go to the side of `(2, 0)`, by
        // the points that its two segments give to each question.
        let read = |points: [[Option<Point3<f64>>; 2]; 3]| {
            let (mut body, top, c) = slab();
            let [a, b] =
                [0.5, 1.5].map(|x| pierce_ring(&mut body, top, Point3::new(x, x, 1.0), 2).1);
            let halves = [[a[0], b[0]], [a[1], b[1]]];
            let asked = |_: &Body<f64>, at: usize, asked| {
                let turn = InsideAsked::IN_TURN.iter().position(|&q| q == asked);
                Ok(points[turn.unwrap()][at])
            };
            let run = (c[0], c[2]);
            divide_asking(&mut joiner(), &mut body, top, run, &halves, &asked)?;
            let home = body.get_face(face_of(
                &body,
                body.get_half_edge(a[0]).unwrap().parent_loop,
            ));
            let corners = body.loop_vertices(home.unwrap().outer).unwrap();
            Ok::<_, JoinError>(corners.contains(&c[1]))
        };
        let none = [None; 2];
        for (points, want) in [
            ([[low; 2], [high; 2], [high; 2]], true),
            ([[low, on], [near; 2], [near; 2]], true),
            ([[on; 2], [high; 2], [low; 2]], false),
            ([none, [high; 2], [low; 2]], false),
            ([[on; 2], none, [low; 2]], true),
            ([[on, None], [None, on], [high, on]], false),
            ([none, [on; 2], [low; 2]], true),
        ] {
            assert_eq!(read(points).unwrap(), want, "{points:?}");
        }
        for points in [
            [[near; 2], [low; 2], [low; 2]],
            [[near, on], [low; 2], [low; 2]],
            [none, [on, near], [low; 2]],
        ] {
            let got = read(points);
            assert!(
                matches!(&got, Err(JoinError::RingHoming(e)) if matches!(e.refusal(), Ok(Refusal::Margin(_)))),
                "{points:?}: {got:?}"
            );
        }
        let got = read([[on; 2]; 3]);
        assert!(
            matches!(got, Err(JoinError::RingHomingAmbiguous { .. })),
            "{got:?}"
        );
    }

    /// **A ring with a real edge, every vertex on the run and nothing still
    /// to be joined to it, refuses**: nothing says its side.
    #[test]
    fn a_real_ring_on_the_run_still_refuses() {
        let (mut body, top, c) = slab();
        let mut j = joiner();
        let p = Point3::new(0.5, 0.5, 1.0);
        let q = Point3::new(1.5, 1.5, 1.0);
        let ring = empty_ring(&mut body, top, p);
        body.mev(
            MevSite::Lone { r#loop: ring },
            q,
            EdgeCurveSpec::line_between(p, q),
            tol(),
        )
        .unwrap();
        refuses_at(divide(&mut j, &mut body, top, (c[0], c[2]), &[]), ring);
        // An empty ring (a lone vertex, no edge) refuses the same way.
        let (mut body, top, c) = slab();
        let ring = empty_ring(&mut body, top, Point3::new(1.0, 1.0, 1.0));
        refuses_at(
            divide(&mut joiner(), &mut body, top, (c[0], c[2]), &[]),
            ring,
        );
    }
}

/// **[`null_site`] answers a site vertex that does not resolve typed,
/// and panics on a torn link past one that does.**
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod null_site_rows {
    use super::*;
    use crate::null::NewVertexSide;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};

    /// A declined cube with one null strut at its seed vertex: the
    /// body, the seed, the strut's copy and its curve.
    fn strut() -> (Body<f64>, VertexKey, VertexKey, crate::geometry::CurveKey) {
        let cube = crate::test_support_fixtures::declined_cube::<f64>(Tol::witness());
        let mut body = cube.body;
        let seed = cube.seed.vertex;
        let he = body.get_vertex(seed).unwrap().emanating.unwrap();
        let created = body
            .mev_null(
                crate::construction::MevSite::Fan { he1: he, he2: he },
                NewVertexSide::Above,
            )
            .unwrap();
        (body, seed, created.vertex, created.curve)
    }

    /// The root the caller passed, and a copy a null edge's attribute
    /// names, each answer `Err` when they do not resolve; a sound site is the seed and its copy. Read as absent,
    /// either would answer a site short of the vertex.
    #[test]
    fn a_site_vertex_that_does_not_resolve_answers_typed() {
        let (mut body, seed, copy, curve) = strut();
        assert_eq!(
            null_site(&body, &[seed]),
            Ok(vec![seed, copy]),
            "sound site"
        );
        let data = body.get_vertex(seed).unwrap().clone();
        let stale = body.vertices.insert(data);
        body.vertices.remove(stale);
        assert_eq!(null_site(&body, &[stale]), Err(StaleSite), "a stale root");
        let Some(CurveGeom::NoCarrier(crate::null::NoCarrier::Null(attr))) =
            body.curves.get_mut(curve)
        else {
            panic!("the strut's curve is null scaffolding");
        };
        attr.above_end = stale;
        assert_eq!(null_site(&body, &[seed]), Err(StaleSite), "a stale copy");
    }

    /// An edge at a resolved site vertex whose curve does not resolve
    /// panics naming it, where the read skipped it as no strut.
    #[test]
    fn a_torn_curve_at_a_site_vertex_panics() {
        let (mut body, seed, _, strut_curve) = strut();
        let (edge, curve) = body
            .edges_of_vertex_linked(seed)
            .into_iter()
            .map(|e| (e, body.get_edge(e).unwrap().curve))
            .find(|&(_, c)| c != strut_curve)
            .unwrap();
        body.curves.remove(curve);
        let named = format!("{}'s curve names", EntityId::Edge(edge));
        assert_torn_op_panics("null_site", &mut body, &[&named, ROW_FOUR], |b| {
            null_site(b, &[seed])
        });
    }

    /// A resolved site vertex whose `emanating` half was dropped panics
    /// naming it, where a read of the orbit as empty would answer a site
    /// short of the strut's copy.
    #[test]
    fn a_torn_orbit_at_a_site_vertex_panics() {
        let (mut body, seed, _, _) = strut();
        let first = body.get_vertex(seed).unwrap().emanating.unwrap();
        body.half_edges.remove(first);
        let named = format!(
            "{}'s emanating names {}",
            EntityId::Vertex(seed),
            EntityId::HalfEdge(first)
        );
        assert_torn_op_panics(
            "null_site",
            &mut body,
            &[&named, ROW_FOUR, crate::live::OPERATORS_KEEP_LINKS],
            |b| null_site(b, &[seed]),
        );
    }
}

/// **The chord join's hops past a resolved face, half-edge or edge
/// panic on a torn link; a key the caller carries keeps its typed
/// answer.** Each row reads the sound fixture's answer first, then tears
/// one record and asserts the panic names the link and the premise
/// (`OPERATORS_KEEP_LINKS`: the join runs mid-operation), with the
/// body deep-unchanged.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_hop_rows {
    use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

    use super::{Datum, Departure, JoinError, JoinLane, SectionCtx};
    use crate::body::Body;
    use crate::entity::{EntityId, FaceKey, GeomRef, HalfEdgeKey, LoopBoundary};
    use crate::live::OPERATORS_KEEP_LINKS;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn cyl_sheet() -> (Body<f64>, FaceKey) {
        let mut body = Body::<f64>::new();
        let face = crate::test_support_fixtures::cyl_wall_sheet(
            &mut body,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            Tol::witness(),
        );
        (body, face)
    }

    fn first_member(body: &Body<f64>, face: FaceKey) -> HalfEdgeKey {
        let outer = body.get_face(face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("the fixture's outer loop is a cycle");
        };
        first
    }

    /// Drops the curve of `he`'s edge, and names the link that dangles.
    fn drop_curve(body: &mut Body<f64>, he: HalfEdgeKey) -> String {
        let edge = body.get_half_edge(he).unwrap().edge;
        let curve = body.get_edge(edge).unwrap().curve;
        body.curves.remove(curve);
        format!(
            "{}'s curve names {}",
            EntityId::Edge(edge),
            GeomRef::Curve(curve)
        )
    }

    /// `edge_is_paired_section`: a torn edge panics, where it refused
    /// `Corrupt`, and a torn curve panics, where it read as null
    /// scaffolding, which lies in the plane (`Some(true)`). The sound rim
    /// lies off the plane.
    #[test]
    fn the_adjacency_skip_panics_on_a_torn_curve() {
        let (mut body, face) = cyl_sheet();
        let ctx = SectionCtx {
            origin: Point3::new(0.0, 0.0, 0.5),
            normal: UnitVec3::new(
                Vec3::unit_z(),
                geom_core::test_support::StandIn::Reading,
                band(),
            )
            .unwrap(),
            plane_key: None,
        };
        let he = body
            .loop_cycle(first_member(&body, face))
            .unwrap()
            .into_iter()
            .find(|&h| {
                let e = body.get_edge(body.get_half_edge(h).unwrap().edge).unwrap();
                body.get_curve_geom(e.curve)
                    .and_then(super::CurveGeom::certified)
                    .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Circle(..)))
            })
            .unwrap();
        // Unread: the rim is off the plane.
        let leave = super::Leave {
            at: [(he, Vec3::unit_x()); 2],
            datum: super::Datum::Germ,
        };
        assert_eq!(
            super::edge_is_paired_section(&body, (&ctx, &leave), he, face, band()).unwrap(),
            Some(false),
            "a sound rim lies off the plane z = 0.5"
        );
        let mut torn = body.clone();
        let edge = torn.get_half_edge(he).unwrap().edge;
        torn.edges.remove(edge);
        let named = format!(
            "{}'s edge names {}",
            EntityId::HalfEdge(he),
            EntityId::Edge(edge)
        );
        assert_torn_op_panics(
            "edge_is_paired_section (edge)",
            &mut torn,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| super::edge_is_paired_section(b, (&ctx, &leave), he, face, band()),
        );
        let named = drop_curve(&mut body, he);
        assert_torn_op_panics(
            "edge_is_paired_section (curve)",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| super::edge_is_paired_section(b, (&ctx, &leave), he, face, band()),
        );
    }

    /// `chord_spec`: a torn surface on the divided face panics, where it
    /// read as a curved face and refused as a curved chord outside the
    /// split's lane.
    #[test]
    fn the_chord_spec_panics_on_a_torn_surface() {
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let face = body.faces().next().map(|(k, _)| k).unwrap();
        let he = first_member(&body, face);
        let u1 = body.get_half_edge(he).unwrap().start;
        let u2 = body.half_edge_end(he).unwrap();
        let leave = Departure {
            dir: Vec3::unit_x(),
            datum: Datum::Germ,
        };
        let spec = |b: &mut Body<f64>| {
            super::chord_spec(b, band(), JoinLane::Planar, face, u1, u2, leave).map(|s| s.is_some())
        };
        assert!(
            !spec(&mut body).unwrap(),
            "a planar face's chord is the straight one"
        );
        let surface = body.get_face(face).unwrap().surface;
        body.surfaces.remove(surface);
        let named = format!(
            "{}'s surface names {}",
            EntityId::Face(face),
            GeomRef::Surface(surface)
        );
        assert_torn_op_panics(
            "chord_spec",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            spec,
        );
    }

    /// `along_edge_spec`: a torn curve on the segment's edge panics, where
    /// it refused typed; a stale segment edge or chord end, keys the join
    /// carries, refuses typed.
    #[test]
    fn the_along_edge_spec_panics_on_a_torn_curve_and_refuses_a_stale_edge() {
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let face = body.faces().next().map(|(k, _)| k).unwrap();
        let he = first_member(&body, face);
        let edge = body.get_half_edge(he).unwrap().edge;
        let u1 = body.get_half_edge(he).unwrap().start;
        let u2 = body.half_edge_end(he).unwrap();
        let spec = |b: &Body<f64>, segment| {
            super::along_edge_spec(b, &JoinLane::AlongEdge, Some(segment), face, u1, u2)
                .map(|s| s.is_some())
        };
        assert!(
            spec(&body, edge).unwrap(),
            "a line segment's chord is its own edge"
        );
        let data = body.get_edge(edge).unwrap().clone();
        let gone = body.edges.insert(data);
        body.edges.remove(gone);
        assert!(
            matches!(
                spec(&body, gone),
                Err(JoinError::SectionInvariant {
                    what: "the segment's edge no longer resolves",
                    ..
                })
            ),
            "a stale segment edge is the boolean's key, refused typed"
        );
        let mut stale = body.clone();
        stale.vertices.remove(u2);
        assert!(
            matches!(
                spec(&stale, edge),
                Err(JoinError::SectionInvariant {
                    what: "a chord end along the segment's edge no longer resolves",
                    ..
                })
            ),
            "a chord end that no longer resolves is the join's key, refused typed"
        );
        let named = drop_curve(&mut body, he);
        assert_torn_op_panics(
            "along_edge_spec (curve)",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| spec(b, edge),
        );
    }

    /// `along_edge_spec`'s circle arm, on a cylinder sheet's rim: the
    /// segment edge's `he_plus` and that half-edge's `next` are links
    /// ([`crate::query::edge_ends`]).
    #[test]
    fn the_along_edge_arc_panics_on_a_torn_half_edge() {
        let (body, face) = cyl_sheet();
        let edge = body
            .loop_cycle(first_member(&body, face))
            .unwrap()
            .into_iter()
            .map(|h| body.get_half_edge(h).unwrap().edge)
            .find(|&e| {
                body.get_curve_geom(body.get_edge(e).unwrap().curve)
                    .and_then(super::CurveGeom::certified)
                    .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Circle(..)))
            })
            .unwrap();
        let he = body.get_edge(edge).unwrap().he_plus;
        let (u1, u2) = body.edge_vertices(edge).unwrap();
        let spec = |b: &Body<f64>| {
            super::along_edge_spec(b, &JoinLane::AlongEdge, Some(edge), face, u1, u2)
                .map(|s| s.is_some())
        };
        assert!(spec(&body).unwrap(), "a rim segment's chord is its own arc");

        let mut torn = body.clone();
        torn.half_edges.remove(he);
        let named = format!(
            "{}'s he_plus names {}",
            EntityId::Edge(edge),
            EntityId::HalfEdge(he)
        );
        assert_torn_op_panics(
            "along_edge_spec (he_plus)",
            &mut torn,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| spec(b),
        );

        let mut torn = body.clone();
        let next = torn.get_half_edge(he).unwrap().next;
        torn.half_edges.remove(next);
        let named = format!(
            "{}'s next names {}",
            EntityId::HalfEdge(he),
            EntityId::HalfEdge(next)
        );
        assert_torn_op_panics(
            "along_edge_spec (end)",
            &mut torn,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| spec(b),
        );
    }
}

/// [`section_reach`] on a cone wall: the window along the axis it hands
/// the plane×cone arm holds every point the face consumes.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod cone_window_rows {
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{SectionReach, section_reach};

    /// **A cone wall's window holds its face, and no more where the face
    /// is a patch.** Patches `u ∈ [0, u1] × z ∈ [z0, z1]` of the cone of
    /// half-angle `1/2` about `z` from the origin
    /// (`boxes::tests::cone_wall`), read from a corner: the window is
    /// `[z0, z1]` to rounding at every span, past three quarters of a turn
    /// too, since the patch's loop closes in the chart and so leaves the
    /// apex out (`cover::cone_hull_may_miss_apex`). A window that
    /// misses any of the face lets the arm serve a line pair over points
    /// nearer the apex than it reads.
    #[test]
    fn a_cone_walls_window_holds_its_face() {
        let band = Band::linear(Tol::witness()).unwrap();
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        for (u1, (z0, z1)) in [
            (1.0, (0.5, 1.0)),
            (1.0, (0.01, 2.0)),
            (4.0, (0.25, 0.75)),
            (5.0, (0.25, 0.75)),
        ] {
            let label = format!("u ∈ [0, {u1}], z ∈ [{z0}, {z1}]");
            let (body, face) = crate::boxes::tests::cone_wall(0.5, 0.0, u1, z0, z1);
            for (at, _) in body.vertices() {
                let SectionReach::Cone(reach) =
                    section_reach(&body, at, face, (&cone, None), band).unwrap()
                else {
                    panic!("{label}: a cone wall's face is measured as one");
                };
                let (lo, hi) = reach.range_along(Point3::origin(), Vec3::unit_z());
                assert!(
                    lo <= z0 + 1e-12 && hi >= z1 - 1e-12,
                    "{label}, from {at:?}: the window [{lo}, {hi}] misses some of the face"
                );
                assert!(
                    lo >= z0 - 1e-12 && hi <= z1 + 1e-12,
                    "{label}, from {at:?}: the window [{lo}, {hi}] reaches past the face"
                );
            }
        }
    }
}

/// A segment curve run back from its other half.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod segment_curve_tests {
    use super::*;
    use slotmap::KeyData;

    /// **A tangent chord the must-carry rule describes conventionally
    /// runs back like an intrinsic one**: its chart image is derived
    /// from the carrier, so the reversed carrier carries it. **A stated line
    /// of the chart runs back as itself**, reaching at each end what the
    /// other end reached. Any other stated image and a declaration do not
    /// follow the carrier, and a chord is never a wrap edge, so each of
    /// those refuses.
    #[test]
    fn a_chart_line_runs_back_and_any_other_stated_image_refuses() {
        let he = |n: u64| HalfEdgeKey::from(KeyData::from_ffi(n));
        let face = FaceKey::from(KeyData::from_ffi(3));
        let surface = SurfaceKey::default();
        let line = geom::Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        );
        let spec = |description| EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(line.clone()),
            param_start: 0.25,
            param_end: 1.0,
        };
        let derived = SegmentCurve::of(
            (he(1), he(2)),
            Some(spec(geom_brep::EdgeDescriptionSpec::chart(surface))),
        );
        let back = derived
            .running_from(he(2), face)
            .expect("a derived chart image runs back")
            .expect("a curved chord");
        assert!(
            matches!(
                back.description,
                geom_brep::EdgeDescriptionSpec::Chart {
                    surface: s,
                    image: None,
                    declared: None,
                    ..
                } if s == surface
            ),
            "the description travels: {:?}",
            back.description
        );
        assert_eq!(
            (back.param_start, back.param_end),
            (-1.0, -0.25),
            "the interval runs back"
        );
        assert!(
            back.carrier.eval(-1.0).equals_exactly(line.eval(1.0)),
            "from the far end"
        );
        let row = geom_brep::ChartLine::row(0.375);
        let on_a_row = SegmentCurve::of(
            (he(1), he(2)),
            Some(spec(geom_brep::EdgeDescriptionSpec::chart_image(
                surface,
                geom_brep::Pcurve::IsoLine {
                    line: row,
                    at0: 0.125,
                    rate: 0.5,
                },
            ))),
        );
        let back = on_a_row
            .running_from(he(2), face)
            .expect("a line of the chart runs back")
            .expect("a curved chord");
        let geom_brep::EdgeDescriptionSpec::Chart {
            surface: s,
            image: Some(image),
            ..
        } = &back.description
        else {
            panic!("the description travels: {:?}", back.description)
        };
        let geom_brep::Pcurve::IsoLine { line, at0, rate } = **image else {
            panic!("the image is a line: {image:?}")
        };
        assert_eq!((*s, line.axis, line.value), (surface, row.axis, row.value));
        let at = |t: f64| at0 + rate * t;
        assert_eq!(
            (at(back.param_start), at(back.param_end)),
            (0.125 + 0.5 * 1.0, 0.125 + 0.5 * 0.25),
            "each end is the other's"
        );
        let free = |c: f64, l: f64| geom_brep::Channel::Free {
            c,
            a: 0.0,
            b: 0.0,
            l,
        };
        let stated = SegmentCurve::of(
            (he(1), he(2)),
            Some(spec(geom_brep::EdgeDescriptionSpec::chart_image(
                surface,
                geom_brep::Pcurve::Harmonic {
                    u: free(0.0, 1.0),
                    v: free(0.0, 0.0),
                },
            ))),
        );
        let declared = SegmentCurve::of(
            (he(1), he(2)),
            Some(spec(
                geom_brep::EdgeDescriptionSpec::chart(surface).declared_by(
                    geom_brep::MappedCurve {
                        source: geom_brep::MappedSource::ExtrudedPoint {
                            point: geom_core::Point2::new(0.0, 0.0),
                            place: geom_core::Affine3::identity(),
                            vec: Vec3::new(0.0, 0.0, 1.0),
                        },
                        range: geom_brep::SubRange::whole(),
                    },
                ),
            )),
        );
        let wrap = SegmentCurve::of(
            (he(1), he(2)),
            Some(spec(geom_brep::EdgeDescriptionSpec::wrap(surface))),
        );
        for (label, curve) in [
            ("a stated image", &stated),
            ("a declaration", &declared),
            ("a wrap", &wrap),
        ] {
            assert!(
                matches!(
                    curve.running_from(he(2), face),
                    Err(JoinError::SectionInvariant { .. })
                ),
                "{label} does not run back"
            );
            assert!(
                curve.running_from(he(1), face).is_ok(),
                "{label} runs forward as computed"
            );
        }
    }
}

/// **A run edge between two chords that is a spiric or a spline
/// refuses typed, naming the edge and its face**: its midpoint's side
/// of the cut's plane says nothing of the rest of it. The sweep rows'
/// sheets (`test_support_fixtures`), each cut by a
/// plane through the arc's ends, which a midpoint reading would call
/// off the plane.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod run_edge_carrier_rows {
    use super::{Datum, JoinError, Leave, SectionCtx, edge_is_paired_section};
    use crate::test_support_fixtures::{bezier_arc_sheet, spiric_cap};
    use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

    /// **A curved edge between two ON vertices is the section only where the
    /// whole of it is on the plane.** Off the plane by its middle it is not
    /// the section, and one whose middle alone is on refuses, naming the
    /// face and the edge. One in the plane is the section where the pairing
    /// leaves its start along it, from either end, and not where it leaves
    /// the other way.
    #[test]
    fn a_curved_run_edge_is_read_by_its_middle_and_its_reach() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (y, z) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let half_turn = core::f64::consts::FRAC_PI_2;
        let cuts = [
            ("spline", z, bezier_arc_sheet(1.0, 1.0, Tol::witness())),
            (
                "spiric",
                Vec3::new(1.0, 0.0, 0.0),
                spiric_cap(2.0, 1.0, 0.5, (-half_turn, half_turn), Tol::witness()),
            ),
        ];
        for (name, own_plane, (body, edge)) in cuts {
            let he = body.get_edge(edge).unwrap().he_plus;
            let face = body.face_of_linked(he);
            let start = body.half_edge_start_point(he).unwrap();
            let middle = body.stored_curve(edge).unwrap().mid_point();
            let read_half = |he, origin: Point3<f64>, normal: Vec3<f64>, leave: Vec3<f64>| {
                let ctx = SectionCtx {
                    origin,
                    normal: UnitVec3::new(normal, geom_core::test_support::StandIn::Reading, band)
                        .unwrap(),
                    plane_key: None,
                };
                let leave = Leave {
                    at: [(body.get_half_edge(he).unwrap().prev, leave); 2],
                    datum: Datum::Germ,
                };
                edge_is_paired_section(&body, (&ctx, &leave), he, face, band)
            };
            let read = |origin, normal| read_half(he, origin, normal, z);
            assert_eq!(
                read(start, y).unwrap(),
                Some(false),
                "{name}: off by its middle"
            );
            match read(middle, y) {
                Err(JoinError::RunEdgeCarrierUnsupported { face: f, edge: e }) => {
                    assert_eq!((f, e), (face, edge), "{name}: the face and the edge");
                }
                other => panic!("{name}: expected the run-edge refusal, got {other:?}"),
            }
            let curve = body.stored_curve(edge).unwrap();
            let (t0, t1) = curve.params();
            let (at0, at1) = (curve.carrier().deriv(t0), curve.carrier().deriv(t1));
            let back = body.get_edge(edge).unwrap().he_minus;
            for (he, along) in [(he, at0), (back, -at1)] {
                for (leave, want) in [(along, true), (-along, false)] {
                    assert_eq!(
                        read_half(he, start, own_plane, leave.normalize()).unwrap(),
                        Some(want),
                        "{name}: in the plane, left along {leave:?}"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod apex_section_standing_rows {
    use geom_core::ladder::{Aborts, Refusal};

    use super::{ApexSectionReading, JoinError};
    use crate::entity::FaceKey;

    /// **An apex section stands by its reading** (the Boolean's
    /// vertex-on-face climb reads it): the table and the walk disagreeing
    /// is a kernel fault, and the table's own refusal stands as it does.
    /// Red where a reading reverts to one standing for all.
    #[test]
    fn an_apex_section_stands_by_its_reading() {
        for disagrees in [
            ApexSectionReading::ClosedOffApex,
            ApexSectionReading::OpenOffApex,
            ApexSectionReading::NoRulingInside,
            ApexSectionReading::BothRulingsInside,
        ] {
            assert_eq!(disagrees.refusal(), Err(Aborts), "{disagrees:?}");
        }
        let unarmed = ApexSectionReading::Refused(Box::new(JoinError::SectionUnarmed {
            face: FaceKey::default(),
            divided: geom::SurfaceKind::Plane,
            wall: geom::SurfaceKind::Nurbs,
        }));
        assert_eq!(unarmed.refusal(), Ok(Refusal::Limit), "a section not built");
        let mixed =
            ApexSectionReading::Refused(Box::new(JoinError::UnpairedLooseEnds { count: 2 }));
        assert_eq!(mixed.refusal(), Err(Aborts), "a mixed cause");
    }

    /// **The plane-cone table's refusals stand by their own cause through
    /// the apex section** ([`geom_brep::SectionError::refusal`]): a carrier
    /// left undecided by its margin, a cone on its convention's edge in
    /// band, and a cone outside it an abort. Red where the table's refusal
    /// stands as one abort for all.
    #[test]
    fn the_cone_tables_refusals_stand_by_their_cause_through_the_apex() {
        let diag = geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(5e-9),
            band: geom_core::Band::new(1e-9, 1e-8).unwrap_or_else(|_| unreachable!("a band")),
            predicate: geom::EllipseFrame::Basis.erased(),
            terminal_sliver: false,
        };
        let table = |source| {
            ApexSectionReading::Refused(Box::new(JoinError::Section {
                face: FaceKey::default(),
                source,
            }))
            .refusal()
        };
        assert_eq!(
            table(geom_brep::SectionError::Carrier(
                geom::EllipseInvalid::Frame(geom_core::OrthonormalizeError {
                    axis: geom_core::OrthoAxis::V,
                    error: geom_core::UnitVec3Error::Escalated(diag),
                })
            )),
            Ok(Refusal::Margin(diag)),
            "a carrier in band, by its margin"
        );
        assert_eq!(
            table(geom_brep::SectionError::ConeAtTheBand {
                what: geom_brep::SectionPoseRead::PlaneConeSin.key()
            }),
            Ok(Refusal::InBand),
            "a cone on its convention's edge"
        );
        assert_eq!(
            table(geom_brep::SectionError::DegenerateOperand { what: "a guard" }),
            Err(Aborts),
            "an operand the arm's form does not read"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod run_back_rows {
    use geom_brep::{
        BandRow, BlendFoot, CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, Structural,
        SurfacePair,
    };
    use geom_core::{Point3, UnitVec3};

    use crate::entity::FaceKey;
    use crate::geometry::SurfaceKey;

    /// **A chord run back along a band's edge states the row run back**,
    /// as its carrier is: from `t` on the edge to `−t` on the chord.
    #[test]
    fn a_chord_run_back_along_a_bands_row_turns_the_row() {
        let mut arena = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
        let (band, across) = (arena.insert(()), arena.insert(()));
        let pair = SurfacePair::new(band, across);
        let row = BandRow::new(pair, band, BlendFoot::First).unwrap();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::BandRow(row)),
            },
            carrier: geom_brep::StatedCurve::new(geom::Curve3::line(
                Point3::new(0.0, 0.0, 0.0),
                UnitVec3::exact_x(),
            )),
            param_start: 0.25,
            param_end: 1.0,
        };
        let back = super::run_back(&spec, FaceKey::default(), None).unwrap();
        assert_eq!((back.param_start, back.param_end), (-1.0, -0.25));
        let EdgeDescriptionSpec::Intersection {
            selector: CurveSelector::Structural(Structural::BandRow(turned)),
            ..
        } = back.description
        else {
            panic!("the chord states the edge's row")
        };
        assert_eq!(turned, row.run_back());
    }
}
