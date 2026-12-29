//! **The in-place edge-blend composition surgery** (M6 unit 1): blend
//! a SUBSET of a body's edges by operating on the body itself — split
//! the support faces along the stored trimlines, excise the edge
//! strips, and graft the blend walls in — instead of rebuilding a
//! whole polyhedron from scratch.
//!
//! **Both verbs run this one surgery.** The verdict's
//! [`BlendKind`] is the single discriminant, read exactly where the
//! two differ: the corner geometry (`corner_plan` grafts the
//! fillet's sphere octant or the chamfer's flat patch through the
//! three trimline feet), the band's contact carrier (a fillet's
//! trimline arc, a chamfer's straight chord), and the closed-rim
//! band's sense (the torus folds the chain's convexity, the chamfer's
//! band of revolution reads it off its rim, `arms::chamfer_rim_side`). Everything else in this
//! module — the splits, the excisions, the ring carry-through, the
//! naming rows — is one shared walk. Prose below that speaks of the
//! ball or the octant is describing the fillet's arm of a shared
//! move, not a fillet-only module.
//!
//! This is the unit M5 banked at PR 12 (deviation 1's second door and
//! deviation 2), sized by that review at one reviewed unit, and
//! sequenced at the head of M6 by Ev's #169 ruling. It is what makes
//! the COMPOSED DIE possible: the filleted blank, the 21 pips and the
//! filleted pip rims in ONE body.
//!
//! **Where each carve lives.** This file holds the seam every carve
//! rests on — the door ([`blend_surgery`]), the refusal constructors,
//! the plans and their admission, the ring carry-through check, the
//! description pass ([`attach_contact`]) and the one face-destroying
//! door ([`SourceFaces::kef_minted`]) — and the two CLOSED-rim walks,
//! [`rim_phase`] and [`rim_phase_annulus`]. The two OPEN bands are
//! carved under `open/`: the plane–plane band with its trihedral
//! corners in [`super::open::planar`], the ruled band with its
//! transverse cut-off in [`super::open::ruled`].
//!
//! # What the surgery does, per chain kind
//!
//! **Open chains** are the two open bands, each carved by its own
//! module and narrated there, once: the plane–plane band between
//! trivalent corners in [`super::open::planar`], the ruled band cut off
//! at plane caps in [`super::open::ruled`]. Both are admitted here
//! ([`OpenBand`]) and carve on the clone this door makes. A planar band
//! may run across junctions (`admit::HostJunction`) onto links on other
//! supports, a torus or frustum link between two of them, and is then
//! carved one face per run of links ([`junction::runs`]): a link alone
//! where it meets its neighbours along sections, the section between
//! each two runs, and links on one support pair across the cut between
//! two faces of one curved record together, one face carried over the
//! cut ([`junction::carry_through`]). Two consecutive links on the same
//! two faces, a pinch, refuse ([`junction::admit`]).
//!
//! **Closed chains** come in THREE shapes, which are different
//! surgeries and not settings of one — see [`RimShape`]: the ladder and
//! the annulus, one torus band over a rim on one support pair, and the
//! MIXED rim, where the links' supports differ at a junction, one band
//! face per run of links as on an open band ([`rim_phase_mixed`]).
//!
//! The **LADDER** rim (the pip rims): the chain must be a ring of its
//! PLANE support and the entire boundary of its curved support (a
//! cap). The rim edges are replaced by a torus BAND:
//! struts and trim `mef`s on both supports carve the two annular
//! strips (the plane's hole widens from the rim circle to the trim
//! circle on EITHER material side — on a convex rim the band replaces
//! a strip of the flat face, on a concave one it rests on the flat face
//! beyond the rim and adds material; the curved side splits its
//! MERIDIAN seam edges at the trim circle instead of strutting into the
//! cap),
//! rim-edge `kef`s merge them and strut `kef`s fuse the pieces around
//! the ring. The band is an annulus and a curved face must be
//! RING-FREE (`props`' closed-form inventory; the donut's own
//! representation), so at the closure vertex the last strut dies by a
//! fan-merging `kev` that leaves one upper meridian remnant as the
//! band's SLIT — a double-traversed minor-circle `Seam` edge, with
//! the band's torus chart seamed at that azimuth (certification
//! demands a seam lie in its surface's `u_ref` half-plane; the chart
//! reference is conventional data, D2). The trim circles' carriers
//! are the rim carrier's own frame SCALED (same axis, same `u_ref`,
//! same parameter window), so the band's arcs inherit the rim's seam
//! structure exactly — no `atan2` reconstruction, no π-arc
//! ambiguity.
//!
//! The **ANNULUS** rim (a full solid of revolution's latitude rim):
//! ONE closed edge — or SEVERAL arcs of one rim meeting at chart-seam
//! vertices, on a body whose walls are half-bands of one surface — with
//! no ladder to walk
//! either way. The MATE side is a revolution WALL — a curved
//! full-revolve wall is one face whose single cycle carries its closed
//! latitude rims and a doubly-traversed seam meridian; a half-band wall
//! traverses each seam once. The HOST side is such a
//! wall too, or a PLANE: a full revolve mints each plane wall as one
//! face with no seam, a disc or an annulus whose circles are its outer
//! cycle and its ring. The band is minted as one more wall of the
//! one-face shape: per crossing, the MATE's seam split plus the HOST's
//! own foot, one closed-edge `mef` per support carving its strip, one
//! rim `kef` merging the strips, and the ladder's own closure `kev`
//! retiring the rim vertex and fan-merging the MATE seam's remnant into
//! the slit.
//!
//! **The HOST's foot comes one of two ways, and that is where the
//! annulus shapes part.** Where the host side is walls, a seam meets
//! the crossing and splitting it lands the foot on existing geometry —
//! the seam split taking the strut `mev`'s place. Where ONE plane face
//! carries every arc in one of its cycles — a full revolve's plane
//! wall, whose rim is its outer cycle or its ring, or what a
//! coplanar-face merge leaves of a pole-touching cap — the crossing is
//! TRIVALENT, there is no host seam, and the foot is minted by the
//! LADDER's strut instead. On a rim of one edge the host's kind decides
//! which: a plane carries no seam. Everything after it is the same six
//! moves, except that a rim of ONE arc has one strut and so no chord
//! between two feet: its host trim takes [`lone_host_trim`]'s route
//! through the host's own cycle.
//!
//! # What decides, and what does not
//!
//! The battery already judged every margin (the C8 ordering contract —
//! [`super::build::fillet_edges`] runs it first and hands the verdict
//! in). The surgery adds numeric decisions of its own, each before any
//! mutation but the last. The ring carry-through honesty check,
//! **`BlendDecision::RingClearance`**: a Q1
//! trilean whose margin (meters) is the closed-form clearance between
//! each edge of a support face's ring and a blend's trimline, exact,
//! never sampled — between each other outer-boundary edge of a closed
//! rim's support and that support's trim, and, on the end face of every
//! cut-off, convex or concave, between each edge the cut leaves on it
//! and a region enclosing the sliver it removes. The planar strip meter
//! decides under predicate 2's name, **`BlendDecision::FaceClearance`**, as
//! that screen's closed form ([`strip_clearance`]); two cut-offs' feet
//! on one rim under **`BlendDecision::CutOffFeet`**
//! ([`super::open::end_face::shared_rims_clear`]). A ring edge read
//! against a trimline must be a line or circle, and one of another
//! carrier refuses typed. An outer-boundary edge, and an edge of a ring
//! that carries a planar band's requested edge, is read exactly when it
//! is a line or circle and through a certified bound ([`boxed_reach`])
//! when it is an ellipse, spiric or NURBS curve, and the refusal says
//! which. An edge requested
//! in the same call is read at its own trim, and each cycle refuses at
//! its least margin. Positive
//! carries the ring or edge through; zero/negative refuses typed
//! ([`BlendError::RingClearance`]); in-band escalates with the same
//! recourse (two-tolerance, D4 ¶1 addendum). And the must-carry rule
//! over every contact edge at the description pass (`attach_contact`,
//! through [`geom_brep::must_carry_over_edge`]):
//! **`geom_brep::WedgeRead::SecondOrder`** at the certification schedule's seven
//! interior stations, each first gated by the first-order wedge
//! (`geom_brep::WedgeRead::Wedge` behind its `geom_brep::WedgeRead::Arm`) —
//! jet-determinate stores the intrinsic tangency, under-determined the
//! conventional chart image, in-band refuses [`BlendError::Escalated`]
//! at the link, and a transverse station refuses
//! [`BlendError::SurgeryInvariant`]: the routing sends every contact
//! whose surfaces cross at an angle to the plain intersection instead.
//! After the ring check and before any mutation it runs predicate 2's
//! reach (`blend::reach`), whose decisions are that module's. Everything
//! else in this module is structural: cycle walks, key equality, stored
//! senses.
//!
//! # Out of scope, refused typed
//!
//! A junction of an open or mixed chain whose two links lie on one
//! support pair (a seam crossing, or a pinch), or that is no host
//! junction ([`junction::admit`]),
//! the ends a straight band's cut-off does not build (an oblique end
//! face under a cylinder band, which the battery's
//! `BlendDecision::CapTransverse` refuses, a curved end face, a foot landing
//! inside a face — the run-outs; the turn, two of a vertex's three
//! edges requested),
//! closed rims that are neither a circle-carried ring of a PLANE
//! against ring-free caps nor a rim between two revolution walls (of
//! one edge, or of several arcs a chart seam split) nor a MIXED rim of
//! links on different supports around one shared face ([`MixedRim`]) —
//! each refuses through the frontier vocabulary
//! ([`BlendError::UnsupportedChain`],
//! [`BlendError::UnsupportedGeometry`], and
//! [`BlendError::UnbuiltEnd`] for a band's end), naming itself and carrying the offending entity. The refusals are the honest boundary of the unit,
//! not gates hiding reachable geometry.
//!
//! # The three refusal classes, and what is NOT one
//!
//! A frontier is one thing; an invalid input is another; an impossible
//! state is a third (D2 addendum, rows 2, 1 and 4). This module keeps
//! them apart at every site:
//!
//! - **Row 2**, above: valid input, unbuilt door, carries the
//!   recourse that is true of it.
//! - **Row 1**, [`BlendError::BodyNotIntact`]: a stored reference
//!   that did not resolve, a cycle that did not close, a verdict
//!   whose keys disagree with the body's own structure, or a chain or
//!   corner bounded by faces of two shells. These sites
//!   refuse typed, naming the entity. Every public door keeps a body
//!   tier-1 valid (D9), so a body that fails referential integrity
//!   here has met a kernel bug; D2's torn-body rule makes such a read
//!   row 4, and the conversion is
//!   `work/topo/stale-key-and-not-same-edge-answer-for-a-callers-key-and-a-torn-body.md`.
//! - **Row 4**, `unreachable!`: where the state is impossible on facts
//!   THIS call establishes — a key this call minted, a key a walk in
//!   this call returned, or a count this call checked. Each carries
//!   that proof in its message.
//!
//! # What this surgery may destroy
//!
//! A support shrinks; it does not die — enforced, not argued, at
//! [`SourceFaces::kef_minted`], the one face-destroying door of this
//! file and of the two open bands under `open/`.

use geom_brep::Convexity;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{OrthonormalizeError, RigidMotion, Size, UnitVec3};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use topo::construction::Construct;

use geom::Surface;
use geom::cover::{Cover, ParamWindow, Site};
use geom::{Conic as _, Curve3};
use geom_brep::{
    EdgeCurveSpec, EdgeDescriptionSpec, SmoothJoin, SurfacePair, must_carry_description,
};
use geom_core::k_stats::TestSite;
use geom_core::period::Within;
use geom_core::{Band, Bounds, Decide, Margin, Point3, Real, Sign, Vec3};
use topo::construction::{FaceSurface, MefSite, MekrSite};
use topo::{
    Body, EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, ShellKey, SurfaceKey, VertexKey,
};

use super::admit::{AdmittedOpen, CornerLinks, OpenBand, RequestedBoundary};
use super::arms::{BallSection, Banded, BlendArm, TrimShape, frame_about, frame_along};
use super::band_end::Turn;
use super::battery::{
    BatteryVerdict, SupportPairs, blend_sense, face_clearance_margin, junction_pairs,
};
use super::build::{Blended, face_cycle, face_cycle_edges, fan_at, outward_of};
use super::chain::{Chain, ChainClosure, ContactLink, Link, LinkAt, Meet};
use super::consume::Feature;
use super::junction::{
    self, Passage, RimCarrier, rim_carrier, rim_trim_circles, scaled, strut_foot,
};
use super::naming::{BlendNaming, RimSide, second_support_is_host};
use super::open::contact::ContactPlan;
use super::open::end_face::{CapSliver, CycleReading, EndCut, foot_param, shared_rims_clear};
use super::open::planar::{
    BlankPlan, Corner, CutOffPlan, JunctionPlan, MixedLinkPlan, TurnPlan, blank_phase, corner_plan,
    cut_off_plan, junction_plan, mixed_link_plans, own_trims, planned_stations, turn_plan,
};
use super::open::ruled::{RuledPlan, ruled_phase};
use super::reach::{Ask, RingOn, TakenRing, Unclear, sure};
use super::trihedron::faces_of;
use super::{
    BlendDecision, BlendError, BlendKind, BlendSite, Breach, UnbuiltEnd, carrier_frame_refused,
    classify, classify_reported,
};
use crate::blend::strips::Strips;
use geom_core::Tol;

// ------------------------------------------------------------------
// The three refusal classes this module can produce (D2 addendum).
// One named constructor each, so a site's class is greppable at the
// site and no site can inherit a class from a closure's name.
// ------------------------------------------------------------------

/// **Row 1** — the body or the verdict handed to the surgery does not
/// hold together where the plan read it. Invalid input, not a frontier.
/// One constructor per [`Breach`], so a site states which it met and
/// the refusal renders that, not another: a stored key that did not
/// resolve ([`unresolved`]), a walk that did not close ([`unwalked`]),
/// construction scaffolding ([`scaffolding`]), or keys that resolved
/// into a structure the plan's reading disagrees with ([`disagrees`]). The last is the one the
/// plan's own tokens use — a link offered to a corner it does not touch,
/// a chart offered another vertex's faces.
pub(super) fn unresolved(at: EntityId, detail: &'static str) -> BlendError {
    let breach = Breach::Unresolved;
    BlendError::BodyNotIntact { at, breach, detail }
}

/// **Row 1**, a walk from `at` — a loop's cycle, a vertex's orbit —
/// that did not close over keys that resolve.
pub(super) fn unwalked(at: EntityId, detail: &'static str) -> BlendError {
    let breach = Breach::Unwalked;
    BlendError::BodyNotIntact { at, breach, detail }
}

/// **Row 1**, keys that resolved and walk but disagree with the plan's
/// or the verdict's reading of the body there.
pub(super) fn disagrees(at: EntityId, detail: &'static str) -> BlendError {
    let breach = Breach::Disagrees;
    BlendError::BodyNotIntact { at, breach, detail }
}

/// **Row 1**, a face's surface that did not resolve at `face`: a stale
/// key is [`unresolved`], and a pending surface slot is construction
/// [`scaffolding`], each naming `detail`.
pub(super) fn surface_missed(
    face: FaceKey,
    detail: &'static str,
    miss: topo::SurfaceMiss,
) -> BlendError {
    let at = EntityId::Face(face);
    let breach = match miss {
        topo::SurfaceMiss::Stale => Breach::Unresolved,
        topo::SurfaceMiss::Pending => Breach::Scaffolding,
    };
    BlendError::BodyNotIntact { at, breach, detail }
}

/// **Row 1**, construction scaffolding at `at`: an edge with no
/// certified carrier, a lone-vertex cycle, or a face with no surface
/// yet. Tiers 2 and 3 refuse all three at rest, so the build doors never
/// reach it; a direct battery caller ([`super::battery::run_battery_for`])
/// reads a raw body and does.
pub(super) fn scaffolding(at: EntityId, detail: &'static str) -> BlendError {
    let breach = Breach::Scaffolding;
    BlendError::BodyNotIntact { at, breach, detail }
}

/// **Row 4, announced rather than panicked** — a step of this carve
/// reached a state its own earlier steps rule out. The input was fine;
/// the surgery contradicted itself. Row 4's other sites panic because
/// they are inside a walk with nothing to return; a DOOR returns
/// `Result` already and is on the caller's path, so it announces.
pub(super) fn invariant_broken(at: EntityId, detail: &'static str) -> BlendError {
    BlendError::SurgeryInvariant { at, detail }
}

/// **Row 2** — the chain's own shape is outside the built door.
pub(super) fn unbuilt_chain(edge: EdgeKey, detail: &'static str) -> BlendError {
    BlendError::UnsupportedChain { edge, detail }
}

/// **Row 2** — a band's end is not one the blend builds, for the reason
/// the tag names.
pub(super) fn unbuilt_end(end: UnbuiltEnd) -> BlendError {
    BlendError::UnbuiltEnd(end)
}

/// The one sentence for "a support of a corner is not a plane". Four
/// branches in two modules observe exactly this fact; sharing the
/// string is what stops them wording it four ways.
pub(super) const CORNER_SUPPORT_NOT_PLANAR: &str =
    "a corner support face is not a plane; the corner patch is built over three planes only";

/// **Row 2** — a stored carrier, trimline or surface is not a shape
/// the surgery's closed forms cover.
pub(super) fn unbuilt_geometry(at: EntityId, detail: &'static str) -> BlendError {
    BlendError::UnsupportedGeometry { at, detail }
}

/// **An Euler operator refused during assembly**, kept whole and
/// tagged with the surgery step that ran it.
///
/// A plain function, not a closure factory: the step name is an
/// argument at every call rather than a value captured once per phase,
/// so `BlendError::Op` cannot be constructed here without naming its
/// site, and the operator's own typed refusal travels intact
/// ([`topo::EulerOpError::from_driver`]).
pub(super) fn op(site: &'static str, source: topo::EulerOpError) -> BlendError {
    BlendError::Op {
        site,
        source: Box::new(source.from_driver()),
    }
}

// ------------------------------------------------------------------
// The plan: everything classified and derived before any mutation.
// ------------------------------------------------------------------

/// One closed chain resolved onto its supports.
///
/// # Rims of one call share faces freely
///
/// Every plan is read off the source body, and the rims are then carved
/// one after another on one clone, in edge order. A plan stays true
/// under another rim's carve, whatever the two shapes, because of what a
/// carve changes outside the faces it mints:
///
/// - **its own rim's edges and vertices**, which die. No other rim has
///   them: a rim vertex carries two of its rim's edge ends, and beside
///   them only edges off the rim, one where the vertex is trivalent, or
///   one chart seam per side, which is smooth and so in no request;
/// - **the cycles that held them**, where its trims take their place. The
///   support keeps its key, its other cycles, and which cycle is its
///   outer one. A walk reaches a cycle through its own rim's half-edges,
///   or through a ring that is its own rim whole ([`RimShape::Ladder`]);
/// - **each edge running off one of its vertices** (a seam, a meridian, an
///   edge between two mates), cut at the foot. Where the far end is a
///   vertex of a second rim, as on a wall between two rims, the piece
///   that is left meets that vertex, and every walk reads it there.
///
/// That the two bands' strips are apart on the shared face is geometry,
/// read before any carve by two meters: predicate 2's screen
/// ([`super::battery::face_clearance`]) takes both setbacks off the gap
/// between the two rims at its stations, which is what refuses bands
/// that have passed one another, and [`support_boundary_clearance`]
/// reads each rim's strip against the other rim's trim, exactly.
///
/// Both sides are per-arc. On a LADDER rim the host side repeats ONE
/// planar face while the mate arrives as one face per arc — a
/// revolve's half-caps split by meridian seams through the pole, or an
/// extruded wall's faces split by its seam lines — so each rim arc
/// bounds its own mate face and consecutive arcs meet at a rim vertex
/// where exactly one MERIDIAN edge descends into the cap. On an
/// ANNULUS rim the MATE side is revolution walls — one face, or the
/// half-band faces of one surface a chart seam left — while the HOST
/// side is either the same, or ONE plane face carrying every arc in
/// one of its cycles: its outer cycle, which is what a coplanar-face
/// merge leaves, or on a full revolve's plane wall its outer cycle or
/// its ring. [`HostFoot`] is the per-crossing consequence. [`RimShape`]
/// carries what is true of each shape beyond that.
struct RimPlan<'a, T: Real> {
    chain: &'a Chain<T>,
    /// The HOST support of each link, per chain-link order — the side
    /// whose strip is merged away and whose seam's rim-side piece dies
    /// at the closure. It is the PLANAR support whenever the rim has
    /// one (a ladder rim always does, and so does a plane–sphere
    /// annulus); a rim between two curved walls has no planar side and
    /// takes the link's own `face_a`, which is a slot and not a kind.
    hosts: Vec<FaceKey>,
    /// The other support of each link, per chain-link order.
    mates: Vec<FaceKey>,
    /// Which of the two closed-rim shapes this is.
    shape: RimShape,
}

/// The two shapes a closed rim's band takes, which are different
/// surgeries and not two settings of one.
enum RimShape {
    /// **The quad ladder.** The rim is a RING of its planar support and
    /// each link's curved face carries exactly that arc — a revolve's
    /// half-cap or an extruded cylinder's wall; the gate asks for the
    /// arc, not the kind:
    /// the band is carved as a ladder of struts and trim arcs around
    /// the ring, closed by one slit at the closure vertex.
    Ladder {
        /// The rim ring loop on the plane side.
        ring: LoopKey,
    },
    /// **The annulus.** The band has two closed boundary circles and no
    /// ladder to walk. The mate is a revolution WALL of ANY analytic
    /// kind — a full revolve mints each curved profile segment as a
    /// wall whose latitude rims are closed, and that shape is what the
    /// carve needs, not a plane and a sphere — and the host is such a
    /// wall or a plane. The band is minted as one more wall of the
    /// same shape.
    ///
    /// A body whose walls are half-bands of one surface (an import's
    /// half-turn pair) brings the rim as SEVERAL arcs meeting at
    /// chart-seam vertices. The band is still one annulus: the surface
    /// is smooth through such a vertex (the seam is a chart artifact,
    /// and the two extra edges there are co-surface meridians whose
    /// dihedral is zero by construction), so the carve walks THROUGH
    /// it. [`AnnulusRim::crossings`] is one entry per arc, and a
    /// one-edge rim is the one-entry case of it.
    ///
    /// **The host side may be ONE plane face carrying every arc** in
    /// one of its cycles: what a coplanar-face merge leaves of a
    /// pole-touching cap, its whole OUTER cycle, or a full revolve's
    /// plane wall, whose one-edge rim is its outer cycle or its ring.
    /// Its crossings are TRIVALENT, and each host foot is a strut
    /// instead of a seam split ([`HostFoot`]). Nothing else about the
    /// walk changes — the mate splits, both sides' trimlines, the
    /// excise, the crossing merges and the closure slit are the same
    /// six moves, which is why this is one shape and not a third; a
    /// one-edge rim's lone strut reaches its host trim by
    /// [`lone_host_trim`]'s route rather than a chord.
    Annulus(AnnulusRim),
    /// **The mixed rim** ([`MixedRim`]): links on different supports,
    /// one band face each.
    Mixed(MixedRim),
}

/// **A closed rim of links on different supports**: one band face per
/// link, consecutive faces meeting G1 along the section the battery
/// read shared at each junction (predicate 4's band reading). The host
/// is the one face every link shares, the rim exactly one of its
/// cycles; each link's mate is its own face carrying that one arc of
/// the chain, and consecutive mates meet along one edge running off the
/// rim at each junction. A mate's rings stay on it: the mate trim's
/// `mef` hands the strip to the new face, and the support-boundary
/// meter has read every ring clear of that strip.
struct MixedRim {
    /// One per link, keyed by the vertex the link's host-side traversal
    /// ENDS at, with the source edge between the two mates there.
    crossings: Vec<MixedCrossing>,
    /// The links each band face covers, as chain-link positions
    /// ([`junction::runs`]).
    runs: Vec<junction::Run<usize>>,
}

/// One junction of a [`MixedRim`].
struct MixedCrossing {
    vertex: VertexKey,
    /// The source edge between the junction's two mates (on an extruded
    /// outline, the wall's smooth vertical edge; across a cut, the cut),
    /// which the carve splits at the mate foot; its rim-side piece
    /// becomes the section, or dies as the band carries on across the
    /// cut.
    mate_edge: EdgeKey,
    /// How the band passes the junction.
    passage: Passage,
}

/// A closed rim resolved onto the two SURFACES it separates.
struct AnnulusRim {
    /// One crossing per rim arc — the vertices the rim's arcs meet at,
    /// each with the mate's seam meridian and the host's own foot
    /// source ([`HostFoot`]). A one-edge rim has exactly one: its own
    /// vertex, where the mate wall's doubly-traversed seam meets it, and
    /// the host's where the host is a wall.
    crossings: Vec<AnnulusSeam>,
    /// Which crossing carries the band's SLIT, and therefore the
    /// azimuth of the band chart's own seam. Every other crossing is
    /// walked through.
    closure: usize,
}

/// **Where a crossing's HOST foot comes from.** The two answers are
/// different moves, not two settings of one, and this is a VARIANT
/// rather than an `Option<EdgeKey>` so the phase matches on what it has
/// and no site can read a seam that is not there.
#[derive(Clone, Copy)]
enum HostFoot {
    /// The host is several half-band faces of one surface, so a seam
    /// meridian meets the crossing and splitting it lands the foot on
    /// EXISTING geometry. Its rim-side piece dies with the vertex.
    Seam(EdgeKey),
    /// ONE plane host face carries every arc in one of its cycles, so
    /// the crossing is TRIVALENT — the rim's two ends and the mate's
    /// seam — and no host seam exists to split. The foot is minted by the LADDER's own
    /// move, a strut `mev` out to the host trimline at this vertex's own
    /// parameter ([`strut_foot`]), and the strut dies at the crossing
    /// exactly as the ladder's do.
    Strut,
}

/// **What the HOST side of a closed rim carries**, decided once for the
/// whole rim by [`resolve_rim`]'s routing and handed to the resolution
/// so the gate there reads a decision rather than re-taking one.
///
/// It is the per-RIM mode; [`HostFoot`] is the per-CROSSING datum it
/// resolves to, and the two are separate because only one of them can
/// carry a key. Nothing derives this from the body inside the
/// resolution, because [`resolve_rim`] alone knows WHERE the rim sits in
/// its host's loop structure, which is the routing.
///
/// # One shape this door does not serve, measured
///
/// **A CURVED single face carrying every arc is construction state.**
/// It is authorable through `topo`'s public `kef_describing` — kill one
/// of a cylinder wall's two seam meridians and restate the other as the
/// wall's wrap edge, and the remaining face carries both rim arcs — and
/// through no sweep or boolean door. Each rim's two arcs then meet at
/// the killed meridian's end with nothing else there, a joinable vertex
/// tier 3's check 11 refuses at rest, so no blend door takes the body
/// (`fillet_h5_r2_probes::a_curved_single_face_carrying_both_arcs_is_construction_state`).
/// The half-band gate that refused it has no at-rest witness left
/// (`work/cleavetail/door-arms-only-a-hand-split-operand-reached.md`).
///
/// A RINGED host is served under [`Self::Struts`]: the band's host trim
/// becomes that face's new outer boundary, and each ring is admissible
/// exactly when the trim CONTAINS it — metered in closed form by
/// [`support_boundary_clearance`], never routed on.
#[derive(Clone, Copy)]
enum HostSide {
    /// Several half-band faces of one surface, one arc each, dropping a
    /// seam meridian at every crossing.
    Seams,
    /// ONE face carrying every arc in its own outer cycle, so no seam
    /// meets a crossing on this side.
    Struts,
}

/// One vertex a closed rim's arcs meet at, with the mate's seam meridian
/// and where the host's foot comes from.
struct AnnulusSeam {
    /// The vertex itself.
    vertex: VertexKey,
    /// What supplies the band's foot on the HOST side here.
    host: HostFoot,
    /// The MATE side's seam meridian at [`AnnulusSeam::vertex`]. Split
    /// at the mate trimline, its rim-side piece becomes the band's slit
    /// at the closure crossing and dies at every other.
    mate_seam: EdgeKey,
}

impl<T: Real> RimPlan<'_, T> {
    /// The host support of the chain's FIRST link — the one every
    /// per-rim quantity that is a property of the rim rather than of an
    /// arc is read against.
    fn host0(&self) -> FaceKey {
        let Some(&h) = self.hosts.first() else {
            unreachable!(
                "rim plan: `hosts` carries one face per chain link and a chain always \
                 carries its first link"
            )
        };
        h
    }
}

/// **The assembly front door + construction** — called by
/// [`super::build::fillet_edges`] AFTER the battery, for every
/// request. The verdict's chains are the input; nothing re-derives
/// what the battery already resolved.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
pub(super) fn blend_surgery<T: Decide + Bounds + topo::AtRestPolicy>(
    operand: &T::Finished,
    verdict: &BatteryVerdict<T>,
    ask: Ask,
    band: Band,
    tol: Tol,
) -> Result<Blended<T>, BlendError> {
    let source: &Body<T> = operand;
    // A contact's two crescents are planned together, before anything
    // is built ([`super::open::contact`]).
    let mut contact_plans: Vec<ContactPlan<'_, T>> = Vec::new();
    for [a, b] in &verdict.contacts {
        contact_plans.push(ContactPlan::plan([a, b], band)?);
    }
    // Every chain is carved inside the one shell its links lie in; the
    // body's other shells and solids are carried through untouched.
    let mut link_shells: BTreeMap<EdgeKey, ShellKey> = BTreeMap::new();
    for chain in &verdict.chains {
        let shell = chain_shell(source, chain)?;
        link_shells.extend(chain.links().map(|l| (l.edge(), shell)));
    }
    let shells: Vec<ShellKey> = link_shells
        .values()
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let radius = verdict.size;
    let kind = verdict.kind;

    // ---- Classify the verdict's chains (structural only). The open
    // chains go through the door as [`OpenBand`], which IS the
    // admission below. ----
    let mut bands: Vec<OpenBand<'_, T>> = Vec::new();
    let mut rims: Vec<RimPlan<'_, T>> = Vec::new();
    for chain in &verdict.chains {
        match chain.closure {
            ChainClosure::Open { .. } => bands.push(OpenBand::admit(
                source,
                chain,
                &verdict.end_faces,
                &verdict.turns,
            )?),
            ChainClosure::Closed => rims.push(resolve_rim(source, chain)?),
        }
    }
    // A band is keyed by its lowest link edge, the order its face takes
    // among the blend faces.
    bands.sort_by_key(|b| b.lowest().edge());
    let mut opens: Vec<AdmittedOpen<'_, T>> = bands.iter().flat_map(OpenBand::links).collect();
    opens.sort_by_key(AdmittedOpen::edge);
    rims.sort_by_key(|r| r.chain.first().edge());
    // The two open bands part here: a PLANAR link ends at corners,
    // turns, junctions and cut-offs and carves its supports locally (below); a
    // RULED link is cut off at both ends and carves in `ruled`. Both are
    // admitted opens.
    let (planar, ruled): (Vec<AdmittedOpen<'_, T>>, Vec<AdmittedOpen<'_, T>>) = opens
        .iter()
        .copied()
        .partition(|o| !o.link().arm.is_ruled());
    // A ruled chain is admitted with one link only, so its band is that
    // link's; the planar bands are carved by the blank phase.
    let planar_bands: Vec<&OpenBand<'_, T>> = bands
        .iter()
        .filter(|b| !b.first().link().arm.is_ruled())
        .collect();

    // ---- Junctions: each one's feet and section, and each link of a
    // band with junctions, read off the source. ----
    let mut junctions: Vec<JunctionPlan<'_, T>> = Vec::new();
    for junction in planar_bands.iter().flat_map(|b| b.junctions()) {
        junctions.push(junction_plan(source, junction, &planar)?);
    }
    let mut mixed: Vec<MixedLinkPlan<T>> = Vec::new();
    for open in planar_bands.iter().filter(|b| own_trims(b)) {
        mixed.extend(mixed_link_plans(source, open, &junctions, band)?);
    }
    let is_junction = |v: VertexKey| junctions.iter().any(|j| j.junction.vertex() == v);

    // ---- Ends: every planar open-link end that is not a junction is a
    // CUT-OFF where the verdict classified an end face, a
    // TURN where it decided one, and otherwise a fully-requested
    // trivalent corner. Each corner's incidence list is
    // seeded by the link that discovered it, so it is non-empty by
    // shape rather than by a check three functions deep. ----
    let mut ends: Vec<CornerLinks<'_, T>> = Vec::new();
    let mut cut_offs: Vec<CutOffPlan<'_, T>> = Vec::new();
    let mut turning: Vec<(&Turn<T>, Vec<AdmittedOpen<'_, T>>)> = Vec::new();
    for o in &planar {
        for v in [o.link().start(), o.link().end()] {
            if is_junction(v) {
                continue;
            }
            if let Some(section) = verdict.end_faces.at(o.edge(), v) {
                cut_offs.push(cut_off_plan(source, *o, v, section.clone(), band)?);
                continue;
            }
            if let Some(turn) = verdict.turns.iter().find(|t| t.vertex == v) {
                match turning.iter_mut().find(|(t, _)| t.vertex == v) {
                    Some((_, links)) => links.push(*o),
                    None => turning.push((turn, vec![*o])),
                }
                continue;
            }
            match ends.iter_mut().find(|c| c.vertex() == v) {
                Some(c) => c.also(*o)?,
                None => ends.push(CornerLinks::seed(v, *o)?),
            }
        }
    }
    ends.sort_by_key(CornerLinks::vertex);
    cut_offs.sort_by_key(|c| c.end.vertex);
    // ---- Turns: the verdict lists each once; both of its links end
    // here, in edge order since `planar` is. ----
    let mut turns: Vec<TurnPlan<'_, T>> = Vec::with_capacity(turning.len());
    for (turn, links) in turning {
        let [a, b] = links[..] else {
            return Err(disagrees(
                EntityId::Vertex(turn.vertex),
                "a turn the verdict admitted does not end exactly two admitted planar links",
            ));
        };
        let at = foot_param(source, turn.meet.trihedron.third, turn.vertex, turn.foot)?;
        turns.push(turn_plan(source, turn, [a, b], at, kind, band)?);
    }
    turns.sort_by_key(|t| t.turn.vertex);
    let mut corners: Vec<Corner<'_, T>> = Vec::new();
    for links in ends {
        let v = links.vertex();
        let Some(mut incident) = fan_at(source.edges_of_vertex(v)) else {
            return Err(unwalked(
                EntityId::Vertex(v),
                "a chain end's vertex orbit does not walk",
            ));
        };
        incident.sort_unstable();
        let (seed, others) = links.sorted();
        let mut here: Vec<EdgeKey> = core::iter::once(seed.edge())
            .chain(others.iter().map(AdmittedOpen::edge))
            .collect();
        here.dedup();
        // No tier-1-valid body refuses here: check 10 puts each link's
        // supports in one shell and check 6 gives the vertex one orbit,
        // so every chain meeting at it was found in the same shell.
        corner_shell(v, &here, &link_shells)?;
        // Predicate 6 refused every other valence, and admitted this end
        // with all three edges requested, so any other count is a
        // verdict the body disagrees with.
        if incident.len() != 3 {
            return Err(disagrees(
                EntityId::Vertex(v),
                "a chain ends at a corner the verdict admitted as trivalent, whose vertex \
                 carries another count of edges",
            ));
        }
        if here != incident {
            return Err(disagrees(
                EntityId::Vertex(v),
                "a chain ends at a trivalent corner the verdict admitted as a corner patch, \
                 whose three edges are not all requested",
            ));
        }
        let mixed = verdict.mixed.iter().find(|m| m.vertex == v).copied();
        corners.push(corner_plan(source, links, mixed, radius, kind, band)?);
    }

    // ---- The support faces, admitted before anything is carved: each
    // requested edge of one must end at two of its planned stations,
    // which is what makes the blank phase's local carve well-defined. ----
    let mut support_keys: Vec<FaceKey> = Vec::new();
    for o in &planar {
        for f in [o.link().face_a, o.link().face_b] {
            if !support_keys.contains(&f) {
                support_keys.push(f);
            }
        }
    }
    support_keys.sort_unstable();
    let planned = planned_stations(&corners, &cut_offs, &verdict.turns, &junctions);
    let mut supports: Vec<RequestedBoundary<T>> = Vec::with_capacity(support_keys.len());
    for f in support_keys {
        supports.push(RequestedBoundary::admit(source, f, &planar, &planned)?);
    }
    // ---- A straight link's two ends put their feet in order along it
    // where one is a junction ([`junction::feet_clear`]). ----
    let revolved = |e: EdgeKey| {
        planar
            .iter()
            .any(|o| o.edge() == e && o.link().arm.is_coaxial())
    };
    junction::feet_clear(source, &supports, |e| !revolved(e), band)?;

    // ---- The ruled bands' caps, read off the source before anything
    // is carved: each end's cap face, the two rim edges it shares with
    // the supports, and the feet the trimlines put on them. ----
    let mut ruled_plans: Vec<RuledPlan<'_, T>> = Vec::with_capacity(ruled.len());
    for o in &ruled {
        ruled_plans.push(RuledPlan::plan(
            source,
            *o,
            &opens,
            &verdict.end_faces,
            band,
        )?);
    }

    // ---- Two splits on one rim — two cut-offs', or a cut-off's and a
    // turn's on its third edge — the second must land on the piece the
    // first leaves. The support screen does not subsume this: a foot
    // stands `setback / sin φ` along the rim from its vertex, `φ` the
    // angle there between the rim and the band's edge, so at an oblique
    // angle the feet cross while the two edges are still further apart
    // than their setbacks
    // (`band_planar_mitre::a_turn_foot_and_a_cut_off_foot_cross_where_the_screen_passes`). ----
    shared_rims_clear(
        source,
        ruled_plans
            .iter()
            .flat_map(RuledPlan::ends)
            .chain(cut_offs.iter().map(|c| &c.end))
            .flat_map(EndCut::feet)
            .chain(
                turns
                    .iter()
                    .map(|t| (t.turn.meet.trihedron.third, t.turn.vertex, t.turn.foot)),
            ),
        band,
    )?;

    // ---- The ring carry-through honesty check (module docs). ----
    let cut_off = |sliver, l: &AdmittedOpen<'_, T>| CapMeter {
        sliver,
        convexity: l.convexity(),
        origin: SliverOrigin::CutOff { crease: l.edge() },
    };
    let slivers: Vec<CapMeter<'_, T>> = ruled_plans
        .iter()
        .flat_map(|p| {
            let l = p.link();
            p.slivers().map(move |s| cut_off(s, &l))
        })
        .chain(cut_offs.iter().map(|c| cut_off(&c.end.sliver, &c.link)))
        .chain(turns.iter().filter_map(|t| {
            let o = t.overrun()?;
            Some(CapMeter {
                sliver: &o.sliver,
                convexity: t.links[o.of.far].convexity(),
                origin: SliverOrigin::Overrun,
            })
        }))
        .collect();
    let unclear = ring_clearance_pass(source, &opens, &rims, &slivers, &supports, band)?;
    // ---- Predicate 2's reach: every band against every face of its
    // piece that is not a support of its chain, in any shell, and what it
    // adds against the other pieces (`reach::Neighbour`). After the
    // exact meters above, which judge a support's own rings and edges
    // where both would refuse; the end-face meter's three-way readings
    // and the reach's make one verdict (`reach::Unclear`).
    let super::reach::Reached {
        consumed,
        mut neighbours,
    } = super::reach::band_reach(
        source,
        (
            &verdict.chains,
            &verdict.contacts,
            &verdict.mixed,
            &verdict.turns,
        ),
        radius,
        kind,
        (band, tol),
        unclear.asked(ask),
    )
    .map_err(|e| super::closing::closes_first(e, source, &verdict.chains, radius.get(), band))?;
    // ---- A request whose verdict is inside takes each feature wholly
    // inside a straight band's material, whole, or refuses
    // (`consume::plan`). ----
    let features = match &consumed {
        Some(consumed) => super::consume::plan(source, consumed)?,
        None => Vec::new(),
    };

    // ---- The trims of the whole request go round every face that they
    // stand on, read once each corner, each edge and each reach has been:
    // past the size at which a face closes, every one of those can still
    // hold ([`super::closing`]). ----
    super::closing::stay_open(source, &verdict.chains, radius.get(), band)?;

    // ---- Mutation, on a clone. From here on every step is an Euler
    // operator or a certified setter; refusals map to Op. ----
    // **The one snapshot.** Every face the surgery may NOT kill is a
    // face of the body it was handed, so the set is read once, here,
    // before the clone — not re-assembled per phase from whatever that
    // phase happens to hold. It is the door's own argument, which is
    // what makes a narrower set unspellable.
    let consuming = SourceFaces::of(source, verdict, Feature::faces(&features))?;
    // One surgery scope for the whole blend (`topo::surgery`): tier 1
    // is this door's postcondition, and the tier-2 debug assertion
    // below subsumes it, so the close adds no second sweep. The guard
    // owns the borrow, so a refusal on the way closes the scope by
    // dropping it.
    let mut blended = source.clone();
    let mut body = blended.begin_surgery();
    let mut rec = BlendNaming::unwritten();
    for feature in &features {
        super::consume::consume(&mut body, feature, &consuming, &mut rec, tol)?;
    }
    let sources = consuming.after_consuming();
    let recorded = !topo::FinishedBody::records(operand).is_empty();
    let mut strips = Strips::of(recorded);
    let blank = BlankPlan {
        bands: &planar_bands,
        opens: &planar,
        corners: &corners,
        cut_offs: &cut_offs,
        turns: &turns,
        junctions: &junctions,
        mixed: &mixed,
        supports: &supports,
    };
    // One blend face per open band, paired with the link it is ordered
    // by — a band's lowest-keyed link, whose surface and convexity the
    // whole band carries where its links share both supports, or each
    // link of a band with junctions — and put back in that edge order
    // once both bands have carved.
    let (mut blend_rows, corner_faces, mut described) = blank_phase(
        &mut body,
        &blank,
        &sources,
        (&mut rec, &mut strips),
        tol,
        kind,
    )?;
    for plan in &ruled_plans {
        let (face, mut arcs) =
            ruled_phase(&mut body, plan, &sources, (&mut rec, &mut strips), tol)?;
        described.append(&mut arcs);
        let l = plan.link();
        blend_rows.push((l, face, l.link().blend.surface.clone()));
    }
    let mut contact_carves = Vec::with_capacity(contact_plans.len());
    for plan in &contact_plans {
        let foot_on_rim =
            |b: &Body<T>, rim: EdgeKey, foot: Point3<T>| split_param_in_span(b, rim, foot);
        contact_carves.push(plan.carve_ends(
            &mut body,
            source,
            &foot_on_rim,
            &mut rec,
            &mut described,
            tol,
        )?);
    }
    let mut contact_faces: Vec<(FaceKey, &ContactLink<T>)> = Vec::new();
    for (plan, carve) in contact_plans.iter().zip(&mut contact_carves) {
        let records = topo::FinishedBody::records(operand);
        carve.carve_bands(
            &mut body,
            (source, records),
            (plan, &mut described),
            &sources,
            &mut rec,
            tol,
        )?;
        contact_faces.extend(super::open::contact::band_links(plan, carve));
    }
    blend_rows.sort_by_key(|(o, _, _)| o.edge());
    let blend_faces: Vec<FaceKey> = blend_rows
        .iter()
        .map(|(_, f, _)| *f)
        .chain(contact_faces.iter().map(|(f, _)| *f))
        .collect();
    // **A face's sense bit, the face's and not the verb's.** A
    // rolling-ball band's or corner ball's chart normal is the radial
    // one, which is outward exactly on a convex chain, so it folds the
    // stored convexity verdict. A chamfer strip's and corner patch's
    // chart normals are minted as explicit positive combinations of the
    // supports' own outward normals (`arms::chamfer_strip`,
    // `arms::chamfer_corner_patch`), so they are outward whatever the
    // convexity is.
    let minted_sense = |convexity: Convexity| match kind {
        BlendKind::Fillet => blend_sense(convexity),
        BlendKind::Chamfer => geom_brep::FaceSense::ALONG,
    };
    // A coaxial chamfer has its surface's own chart normal, whichever
    // side the material is, so its bit is read off the side of the
    // generator the rim lies on, at the link's own middle on the source
    // body (`arms::chamfer_rim_side`).
    let link_sense = |link: &Link<T>| -> Result<geom_brep::FaceSense, BlendError> {
        match kind {
            BlendKind::Chamfer if link.arm == BlendArm::CoaxialChamfer => {
                let (carrier, t0, t1) = super::battery::carrier_of(source, link.edge())?;
                let at = carrier.eval(geom::mid_param(t0, t1));
                let side = super::arms::chamfer_rim_side(&link.blend, at)
                    .and_then(|x| x.ends())
                    .filter(|x| x.mig() > 0.0)
                    .ok_or_else(|| {
                        unbuilt_geometry(
                            EntityId::Edge(link.edge()),
                            "a chamfer's side of its rim is not certain",
                        )
                    })?;
                let minted = blend_sense(link.convexity);
                Ok(if side.lo() > 0.0 { minted } else { !minted })
            }
            _ => Ok(minted_sense(link.convexity)),
        }
    };
    let mut band_faces = Vec::with_capacity(rims.len());
    let mut band_surfaces = Vec::with_capacity(rims.len());
    for rim in &rims {
        let link = rim.chain.first();
        if let RimShape::Mixed(mixed) = &rim.shape {
            let (faces, mut arcs) = rim_phase_mixed(
                &mut body,
                rim,
                mixed,
                &sources,
                (&mut rec, &mut strips),
                (tol, band),
            )?;
            for (face, surface, edge) in faces {
                let l = rim
                    .chain
                    .links()
                    .find(|l| l.edge() == edge)
                    .ok_or_else(|| disagrees(EntityId::Edge(edge), "a mixed rim's band link"))?;
                band_faces.push(face);
                band_surfaces.push((surface, link_sense(l)?));
            }
            described.append(&mut arcs);
            continue;
        }
        let (band_face, band_surface, mut arcs) = match &rim.shape {
            RimShape::Ladder { ring } => rim_phase(
                &mut body,
                rim,
                *ring,
                &sources,
                (&mut rec, &mut strips),
                (tol, band),
            )?,
            RimShape::Annulus(ann) => rim_phase_annulus(
                &mut body,
                rim,
                ann,
                &sources,
                (&mut rec, &mut strips),
                (tol, band),
            )?,
            RimShape::Mixed(_) => unreachable!("a mixed rim is carved above"),
        };
        band_faces.push(band_face);
        band_surfaces.push((band_surface, link_sense(link)?));
        described.append(&mut arcs);
    }

    // ---- Surfaces and senses first (`set_face_surface` refuses a
    // swap under an edge already described against the face's chart),
    // then every new edge's intrinsic description, then the pcurve
    // re-mint: the faces the surgery builds carry no row until it runs,
    // and the descriptions it upgrades are what every image derives
    // from. The struts leave a complete input face they land on
    // complete or rowless, never half-minted, and this pass re-derives
    // that face with the rest. ----
    for (o, fk, surface) in &blend_rows {
        let fk = *fk;
        body.set_face_surface(
            fk,
            FaceSurface::New {
                surface: surface.clone(),
                sense: link_sense(o.link())?,
            },
        )
        .map_err(|e| op("blend face surface", e))?;
    }
    for &(fk, link) in &contact_faces {
        body.set_face_surface(
            fk,
            FaceSurface::New {
                surface: link.blend.surface.clone(),
                sense: minted_sense(link.convexity),
            },
        )
        .map_err(|e| op("contact band surface", e))?;
    }
    for (i, c) in corners.iter().enumerate() {
        let fk = corner_faces[i];
        body.set_face_surface(
            fk,
            FaceSurface::New {
                surface: c.surface.clone(),
                sense: minted_sense(c.convexity),
            },
        )
        .map_err(|e| op("corner patch surface", e))?;
    }
    for (fk, (surface, sense)) in band_faces.iter().zip(&band_surfaces) {
        body.set_face_surface(
            *fk,
            FaceSurface::New {
                surface: surface.clone(),
                sense: *sense,
            },
        )
        .map_err(|e| op("band face surface", e))?;
    }
    let trims: Vec<EdgeKey> = described.iter().map(|&(edge, ..)| edge).collect();
    for (edge, carrier, link) in described {
        let seam = match &carrier {
            ContactCarrier::Seam { turn, .. } => Some(*turn),
            _ => None,
        };
        attach_contact(&mut body, edge, carrier, link, band, tol).map_err(|e| {
            match (&e, seam) {
                (BlendError::Op { source, .. }, Some(vertex)) if seam_unread(source) => {
                    unbuilt_end(UnbuiltEnd::SeamUnread {
                        vertex,
                        kind: verdict.kind,
                    })
                }
                _ => e,
            }
        })?;
    }
    strips.shape(&body, &trims, tol);

    body.close_already_checked();
    let mut body = blended;
    for (plan, carve) in contact_plans.iter().zip(&contact_carves) {
        rec.contact_fates.extend(carve.fates(&body, plan.ends()));
        rec.contact_grown.extend(carve.grown());
        // One merged edge, one face: checked here, so the naming's
        // lineage states each substitution once.
        for (dead, by) in carve.substitutions() {
            if rec
                .contact_substitutions
                .iter()
                .any(|&(d, b)| d == dead && b != by)
            {
                return Err(disagrees(
                    super::chain::cell_entity(dead),
                    "two contacts' carves merge one edge into two faces",
                ));
            }
            if !rec.contact_substitutions.contains(&(dead, by)) {
                rec.contact_substitutions.push((dead, by));
            }
        }
    }
    let mut shells = shells;
    for &(fk, _) in &contact_faces {
        if let Some(shell) = body.get_face(fk).map(|f| f.shell)
            && !shells.contains(&shell)
        {
            shells.push(shell);
        }
    }
    shells.sort_unstable();

    // The records name only keys the caller handed in
    // (`records_rooted`), checked at the one place that still holds both
    // bodies.
    #[cfg(debug_assertions)]
    records_rooted(source, &rec);
    // The join (`docs/DESIGN.md`, maximal edges), over the carved
    // shells: every other shell is the source's, entity for entity.
    let carved: BTreeSet<VertexKey> = body
        .half_edges()
        .filter(|(k, _)| {
            body.face_of_half_edge(*k)
                .and_then(|f| body.get_face(f))
                .is_some_and(|f| shells.contains(&f.shell))
        })
        .map(|(_, h)| h.start)
        .collect();
    rec.edge_joins = body
        .join_edges_within(band, tol, &|v| carved.contains(&v))
        .map_err(|refusal| BlendError::Join {
            refusal: topo::JoinRefusal::of(&refusal),
        })?;
    rec.dead.edges.sort_unstable();
    rec.dead.edges.dedup();
    rec.dead.vertices.sort_unstable();
    rec.dead.vertices.dedup();
    rec.dead.faces.sort_unstable();
    rec.source = topo::SourceGeometry::of(source);
    // The operand's records ride the blended body through the blend's
    // lineage, and the door's finish confirms each where it lands.
    let of_contacts = rec.contact_fates.iter().filter_map(|(_, fate)| match fate {
        topo::Fate::Divided(division) => Some(division.removed.iter().copied()),
        _ => None,
    });
    let of_contacts: Vec<topo::Cell> = of_contacts.flatten().collect();
    let cut_in: Vec<(&Body<T>, Vec<topo::Cell>)> = (!contact_carves.is_empty())
        .then_some((source, of_contacts))
        .into_iter()
        .chain(strips.bodies())
        .collect();
    let (carried, unread) = rec
        .carry_contacts(
            topo::FinishedBody::records(operand),
            &body,
            &cut_in,
            band,
            T::region_lane(),
        )
        .map_err(|refusal| {
            // A record the carve carried onto a merged face (another
            // contact's touch on an edge step 6 merged across) that the
            // carry cannot read there is the contact's, typed.
            let rehomed_by = |record: u32| {
                let row = topo::FinishedBody::records(operand)
                    .rows()
                    .get(record as usize)?;
                contact_carves.iter().find_map(|carve| {
                    carve
                        .substitutions()
                        .iter()
                        .any(|(dead, _)| row.record.cells().contains(dead))
                        .then(|| carve.contact())
                })
            };
            match refusal {
                topo::CarryRefusal::Unread { record, .. } => match rehomed_by(record) {
                    Some(contact) => BlendError::ContactUnbuilt {
                        contact,
                        why: super::ContactUnbuilt::Held,
                    },
                    None => BlendError::Carry { refusal },
                },
                refusal => BlendError::Carry { refusal },
            }
        })?;
    // What still touches a strip that a band's added material covers, once
    // every carve has cut what it cuts, is in that material there, whatever the
    // reach read of it. A touch that does not read leaves what the reach read:
    // it reads every face of each other solid, and certifies it clear or notes
    // it.
    let lineage = rec.lineage();
    let covered = rec.strips.iter().filter(|strip| strip.covered);
    let covered: Vec<topo::Cell> = covered.map(|s| topo::Cell::Face(s.face)).collect();
    let records = topo::FinishedBody::records(operand);
    let asked = (&covered[..], &cut_in[..]);
    for (record, on) in records.resting_on(&lineage, &body, asked, band, T::region_lane()) {
        let strip = |s: &&super::strips::Strip| topo::Cell::Face(s.face) == on;
        if let Some(strip) = rec.strips.iter().find(strip) {
            let touch = records.rows()[record as usize].record;
            super::reach::covered(source, strip.crease, touch, &mut neighbours);
        }
    }
    // The cells the blend made are read against the other solids, and what
    // its added material reaches is stated with them.
    let made = topo::Made::of(
        source,
        &lineage.with_grown(unread),
        &body,
        verdict.coincidences().count(),
        added_material((source, &body), &rec, &neighbours, (band, tol))?,
    );
    let topo::FinishedMade { body, read } =
        T::finish_made(topo::Built::of(body).recording(carried), &made, tol)
            .map_err(|findings| BlendError::NotFinished { findings })?;
    Ok(Blended {
        body,
        shells,
        blend_faces,
        corner_faces,
        band_faces,
        naming: rec,
        coincidences: verdict.coincidences().copied().collect(),
        made: read,
    })
}

/// **What the material the blend added does to the other pieces of the
/// body** ([`super::reach::Neighbour`]), each named by the face the blend
/// minted there and one of the other piece that the blend left. Where the
/// band's clearance did not read, as beside a curved support or against a
/// piece the request blends too, the two are read as the blend left them: a
/// corner of the other piece, or the middle of an edge, that lies in the
/// `blended` body's own solid and outside the `source`'s is in what the blend
/// added, so the two overlap.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] for a band the record names no face of.
fn added_material<T: Decide + topo::AtRestPolicy>(
    (source, blended): (&Body<T>, &Body<T>),
    rec: &BlendNaming,
    neighbours: &[super::reach::Neighbour],
    (band, tol): (Band, Tol),
) -> Result<topo::AddedMaterial, BlendError> {
    // The solid that a solid of the source is of now: one of its faces that
    // the blend left says it.
    let now = |solid: topo::SolidKey| {
        let faces = source.faces_of_solid(solid).unwrap_or_default();
        faces.into_iter().find_map(|f| blended.solid_of_face(f))
    };
    // A place on `other` as the blend leaves it, which may round it too, in
    // what the blend added to `own`, both solids of the result: a face there.
    let place_in_added = |own: topo::SolidKey, other: topo::SolidKey| {
        let was: Vec<_> = source
            .solids()
            .map(|(solid, _)| solid)
            .filter(|&solid| now(solid) == Some(own))
            .collect();
        let read =
            |body: &Body<T>, solid, at| topo::point_in_solid_of(body, solid, at, band, tol).ok();
        let added = |at: Point3<T>| {
            read(blended, own, at) == Some(topo::SolidContainment::In)
                && was
                    .iter()
                    .all(|&solid| read(source, solid, at) == Some(topo::SolidContainment::Out))
        };
        let of_other = |cell| topo::census_cell_solid(blended, cell) == Some(other);
        let corner = || {
            blended
                .vertices()
                .filter(|&(v, _)| of_other(topo::Cell::Vertex(v)))
                .find(|(_, vertex)| blended.get_point(vertex.point).copied().is_some_and(added))
                .and_then(|(v, _)| blended.faces_of_vertex(v)?.first().copied())
        };
        let middle = |edge| {
            let (carrier, t0, t1) = super::battery::carrier_of(blended, edge).ok()?;
            Some(carrier.eval(geom::mid_param(t0, t1)))
        };
        corner().or_else(|| {
            blended
                .edges()
                .map(|(edge, _)| edge)
                .filter(|&edge| of_other(topo::Cell::Edge(edge)))
                .find(|&edge| middle(edge).is_some_and(added))
                .map(|edge| topo::edge_faces(blended, edge)[0])
        })
    };
    let mut overlaps = Vec::new();
    let mut undecided = Vec::new();
    for n in neighbours {
        let added = match n.band {
            Meet::Edge(edge) => {
                let own = rec.blends.iter().find(|(_, e)| *e == edge).map(|b| b.0);
                own.or_else(|| {
                    let of = rec.bands.iter().find(|(_, edges)| edges.contains(&edge));
                    of.map(|b| b.0)
                })
            }
            Meet::Contact(contact) => {
                let of = rec.contact_bands.iter().find(|(_, c)| *c == contact);
                of.map(|b| b.0)
            }
        };
        let added = added.ok_or_else(|| {
            disagrees(
                n.band.entity(),
                "a band that adds material is a face of its own",
            )
        })?;
        let own = blended.solid_of_face(added).ok_or_else(|| {
            disagrees(
                EntityId::Solid(n.solid),
                "a band's face is of a solid of the result",
            )
        })?;
        let other = now(n.solid).ok_or_else(|| {
            disagrees(
                EntityId::Solid(n.solid),
                "a solid beside a band keeps a face of its own",
            )
        })?;
        // The request may have taken the face the reach met.
        let left = |face: FaceKey| blended.solid_of_face(face) == Some(other);
        let reached = [n.face]
            .into_iter()
            .chain(source.faces_of_solid(n.solid).unwrap_or_default())
            .find(|&face| left(face))
            .ok_or_else(|| {
                disagrees(
                    EntityId::Solid(n.solid),
                    "a solid beside a band keeps a face of its own",
                )
            })?;
        let found = if n.overlaps {
            None
        } else {
            place_in_added(own, other)
        };
        let pair = topo::AddedPair {
            added,
            reached: found.unwrap_or(reached),
        };
        if n.overlaps || found.is_some() {
            overlaps.push(pair);
        } else {
            undecided.push(pair);
        }
    }
    Ok(topo::AddedMaterial::Reaching {
        overlaps,
        undecided,
    })
}

// ------------------------------------------------------------------
// Plan helpers (read-only).
// ------------------------------------------------------------------

/// The shell a face lies in, read off its back-pointer.
fn shell_of<T: Real>(source: &Body<T>, face: FaceKey) -> Result<ShellKey, BlendError> {
    source.get_face(face).map(|f| f.shell).ok_or_else(|| {
        unresolved(
            EntityId::Face(face),
            "a link's support face does not resolve",
        )
    })
}

/// **The one shell a chain lies in**: the shell of its first link's
/// `face_a`, which every support of every link must share.
fn chain_shell<T: Real>(source: &Body<T>, chain: &Chain<T>) -> Result<ShellKey, BlendError> {
    let shell = shell_of(source, chain.first().face_a)?;
    for l in chain.links() {
        for f in [l.face_a, l.face_b] {
            let there = shell_of(source, f)?;
            if there != shell {
                return Err(disagrees(
                    EntityId::Edge(l.edge()),
                    "a link's supports in the chain's one shell",
                ));
            }
        }
    }
    Ok(shell)
}

/// **A corner lies in one shell**: the chains that meet at `vertex`
/// (its requested edges `here`, each resolved in `link_shells`) were
/// each found in one shell, and they must all have been found in the
/// same one.
fn corner_shell(
    vertex: VertexKey,
    here: &[EdgeKey],
    link_shells: &BTreeMap<EdgeKey, ShellKey>,
) -> Result<(), BlendError> {
    let mut shells = here.iter().map(|e| {
        let Some(s) = link_shells.get(e) else {
            unreachable!("a corner's requested edges are links of the verdict's chains")
        };
        *s
    });
    let Some(first) = shells.next() else {
        unreachable!("a corner is seeded by the link that discovered it")
    };
    if shells.all(|s| s == first) {
        Ok(())
    } else {
        Err(disagrees(
            EntityId::Vertex(vertex),
            "the chains meeting at a corner in one shell",
        ))
    }
}

/// Resolve one closed chain onto its two supports, with every
/// structural precondition of the band replacement checked.
///
/// **Which gates are per-KIND and which are per-SHAPE.** The band a
/// closed rim replaces is a torus, and that is the only geometric claim
/// this resolution rests on — so the arm gate asks for a torus arm
/// ([`super::arms::BlendArm::is_coaxial_torus`]) and not for one pair of kinds. Below
/// it the two shapes part company:
///
/// - the ANNULUS needs no planar support: its mate is a revolution
///   WALL, its host a wall or a plane carrying the rim as a whole cycle,
///   its trimlines are latitude circles on each support, minted per
///   kind by the arm, and the carve reads the walls' seam meridians. The
///   one kind it asks is whether a one-edge rim's host is a plane, which
///   carries no seam ([`resolve_annulus`]);
/// - the LADDER is a ring-and-half-caps configuration, and its gates —
///   one shared PLANE support, the rim as a RING of it, ring-free mate
///   caps each carrying exactly one arc — are that configuration's own.
///   They stay, and the refusals name the shape rather than the kinds.
///
/// **What routes a MULTI-LINK chain between them is the host side, not
/// the link count**, and the host side answers in three ways rather than
/// two. When ONE planar face hosts every link, WHERE the rim sits in
/// that face's loop structure decides:
///
/// - the rim is a RING of it → **LADDER**. The face keeps a boundary of
///   its own outside the rim, the mate side is ring-free half-caps, and
///   the ladder's struts and trim arcs walk the ring.
/// - the rim is that face's own OUTER cycle → **ANNULUS with hostless
///   crossings**. This is what a coplanar-face merge leaves of a
///   pole-touching cap: the host has no seam at a crossing, so the
///   crossing is trivalent and the host foot is a strut
///   ([`HostFoot::Strut`]) rather than a seam split. The mate side is
///   what the annulus already serves.
///
/// When NO single planar face hosts every link — a rim a chart seam has
/// split, whose supports are half-band walls, several FACES of one
/// SURFACE per side — it is the annulus with SEAM crossings, as before.
/// A one-link chain is an annulus by shape, whichever cycle of its host
/// it is: a ring of ONE edge — a full revolve's plane annulus at its
/// inner circle — has no ladder to walk, and its host trim replaces that
/// ring ([`lone_host_trim`]).
///
/// **Neither shape asks which material side the rim is on.** The band
/// is a torus about the rim's own spine whichever side the ball rests
/// on; the walk below is struts or seam splits to the feet, a trimline
/// `mef` per support, a `kef` per arc and the crossing merges, none of
/// which is a material-side fact. A convex rim's carve REMOVES the two
/// support strips between the rim and the trimlines and a concave rim's
/// identical carve ADDS them; the one sense the band carries is its
/// face bit, folded from the chain's stored verdict at the door
/// ([`blend_sense`]).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn resolve_rim<'a, T: Decide + Bounds>(
    body: &Body<T>,
    chain: &'a Chain<T>,
) -> Result<RimPlan<'a, T>, BlendError> {
    let link0 = chain.first();
    // The battery read every link's two supports through
    // `surface_missed` before this verdict existed, so a pending support
    // never reaches here: the miss `.ok()?` folds is unreachable for it.
    let is_plane = |f: FaceKey| -> Option<bool> {
        Some(matches!(body.face_surface(f).ok()?, Surface::Plane { .. }))
    };
    // A junction on two support pairs makes the MIXED rim, one band
    // face per run of links; links all on one support pair are one torus
    // band.
    let links: Vec<&Link<T>> = chain.links().collect();
    for j in &chain.junctions {
        if junction_pairs(body, links[j.arriving], links[j.leaving])? == SupportPairs::Two {
            return resolve_mixed_rim(body, chain);
        }
    }
    for link in chain.links() {
        if !link.arm.is_coaxial() {
            return Err(unbuilt_chain(
                link.edge(),
                "a closed chain's band is not a torus or a cone, the only closed bands built",
            ));
        }
    }

    // A one-link rim is a different band and a different surgery: its
    // mate is a revolution WALL and its host a wall or a plane carrying
    // the rim as a whole cycle, never a ring-and-cap pair, so it
    // resolves against the wall shape. The host's kind decides only
    // whether its foot is a seam split or a strut.
    if chain.link_count() == 1 {
        let a_planar = is_plane(link0.face_a).ok_or_else(|| {
            unresolved(EntityId::Face(link0.face_a), "a rim link's first support")
        })?;
        let b_planar = is_plane(link0.face_b).ok_or_else(|| {
            unresolved(EntityId::Face(link0.face_b), "a rim link's second support")
        })?;
        let host = if second_support_is_host(a_planar, b_planar) {
            link0.face_b
        } else {
            link0.face_a
        };
        let mate = if host == link0.face_a {
            link0.face_b
        } else {
            link0.face_a
        };
        let host_half = host_side_half(body, link0, host)
            .ok_or_else(|| unresolved(EntityId::Edge(link0.edge()), "a rim edge"))?;
        let host_loop = body
            .get_half_edge(host_half)
            .map(|h| h.parent_loop)
            .ok_or_else(|| {
                unresolved(EntityId::HalfEdge(host_half), "a rim edge's host-side half")
            })?;
        let host_planar = if host == link0.face_a {
            a_planar
        } else {
            b_planar
        };
        let shape = resolve_annulus(body, link0, host_planar, mate, host_loop, host_half)?;
        return Ok(RimPlan {
            chain,
            hosts: vec![host],
            mates: vec![mate],
            shape,
        });
    }

    // ---- The LADDER's discriminant: ONE planar face hosting every
    // link. Anything else is a rim whose supports are half-band walls,
    // which is the annulus. ----
    // One link's (host, mate) split, or `None` where neither support
    // is a plane — the annulus's discriminant, not a refusal.
    let split = |link: &Link<T>| -> Result<Option<(FaceKey, FaceKey)>, BlendError> {
        let a_planar = is_plane(link.face_a)
            .ok_or_else(|| unresolved(EntityId::Face(link.face_a), "a rim link's first support"))?;
        // A support that does not RESOLVE is a broken body, not a
        // frontier: the two answers are different rows and the absent
        // one never borrows the refusal of the unbuilt one.
        let b_planar = is_plane(link.face_b).ok_or_else(|| {
            unresolved(EntityId::Face(link.face_b), "a rim link's second support")
        })?;
        // WHICH support is the host is the shared rule's answer, not a
        // third spelling of it. What stays here is the question the rule
        // cannot answer — whether the rim has a planar support AT ALL —
        // because `None` is this function's routing decision and not a
        // host pick.
        Ok((a_planar || b_planar).then(|| {
            if second_support_is_host(a_planar, b_planar) {
                (link.face_b, link.face_a)
            } else {
                (link.face_a, link.face_b)
            }
        }))
    };
    // The FIRST link fixes the shared plane, and a chain carries its
    // first link in a field rather than in a `Vec` — so the host
    // support is a VALUE here, and "the loop that must have run did
    // not" is a state this function no longer spells.
    let Some((plane, first_mate)) = split(link0)? else {
        return resolve_seam_split_rim(body, chain, HostSide::Seams);
    };
    let mut mates = Vec::with_capacity(chain.link_count());
    mates.push(first_mate);
    for link in chain.rest() {
        let Some((p, s)) = split(link)? else {
            return resolve_seam_split_rim(body, chain, HostSide::Seams);
        };
        if p != plane {
            return resolve_seam_split_rim(body, chain, HostSide::Seams);
        }
        mates.push(s);
    }
    let plane_half = host_side_half(body, link0, plane)
        .ok_or_else(|| unresolved(EntityId::Edge(link0.edge()), "a rim edge"))?;
    let plane_loop = body
        .get_half_edge(plane_half)
        .map(|h| h.parent_loop)
        .ok_or_else(|| {
            unresolved(
                EntityId::HalfEdge(plane_half),
                "a rim edge's plane-side half",
            )
        })?;

    // WHERE the rim sits in the one planar host's loop structure is the
    // routing (function docs). A ring is the LADDER; the face's own
    // outer cycle is the annulus with HOSTLESS crossings, whose plan is
    // built at the seam-split resolution's own host gate — the one site
    // that asks what the host side carries.
    let ring = plane_loop;
    let pd = body
        .get_face(plane)
        .ok_or_else(|| unresolved(EntityId::Face(plane), "a rim's plane support"))?;
    if !pd.rings.contains(&ring) {
        if pd.outer == plane_loop {
            return resolve_seam_split_rim(body, chain, HostSide::Struts);
        }
        // A half-edge's parent loop is a loop of the face it bounds, so
        // a loop that is neither the outer cycle nor a ring of that face
        // is a body whose loop set disagrees with its half-edges — Row
        // 1, not a frontier.
        return Err(disagrees(
            EntityId::Loop(plane_loop),
            "a rim's plane-side loop is neither that face's outer cycle nor one of its rings",
        ));
    }

    // The LADDER's remaining gates: each arc's mate face is a ring-free
    // piece carrying exactly that one chain arc on its boundary — a
    // revolve's half-cap or an extruded wall's face; the gate reads the
    // arc, not the kind.
    let chain_edges: Vec<EdgeKey> = chain.links().map(|l| l.edge()).collect();
    for (link, &s) in chain.links().zip(mates.iter()) {
        let sd = body
            .get_face(s)
            .ok_or_else(|| unresolved(EntityId::Face(s), "a rim's curved support"))?;
        if !sd.rings.is_empty() {
            return Err(unbuilt_chain(
                link.edge(),
                "a rim's curved support carries rings of its own",
            ));
        }
        let on_boundary: Vec<EdgeKey> = face_cycle_edges(body, s)
            .ok_or_else(|| {
                unwalked(
                    EntityId::Face(s),
                    "a rim's curved support has no boundary cycle that walks",
                )
            })?
            .into_iter()
            .filter(|e| chain_edges.contains(e))
            .collect();
        if on_boundary != [link.edge()] {
            return Err(unbuilt_chain(
                link.edge(),
                "a curved support does not carry exactly its own rim arc, as the band \
             replacement needs",
            ));
        }
    }
    // The ring cycle must be exactly the chain, and every rim vertex
    // must drop exactly ONE meridian into the cap (checked while
    // carving — structurally here: valence 3).
    let ring_len = loop_walk(body, ring)
        .ok_or_else(|| unwalked(EntityId::Loop(ring), "a rim's ring loop"))?
        .len();
    if ring_len != chain.link_count() {
        return Err(unbuilt_chain(
            link0.edge(),
            "a rim ring carries edges outside the requested chain",
        ));
    }
    Ok(RimPlan {
        chain,
        hosts: vec![plane; chain.link_count()],
        mates,
        shape: RimShape::Ladder { ring },
    })
}

/// Resolve a closed rim of SEVERAL arcs onto the two surfaces it
/// separates — the arcs a chart seam left behind, whose supports are
/// half-band faces, and equally the same rim after a coplanar-face
/// merge has made ONE of those sides a single face.
///
/// The band is still ONE annulus. What makes that true is the geometry
/// of a seam vertex: the rim arrives and leaves on the same two
/// surfaces (the surface is smooth through it), and the extra incident
/// edges are co-surface meridians whose dihedral is zero by
/// construction. So the walk carries THROUGH such a vertex; it never
/// stops at one, and nothing here adds a termination.
///
/// Every precondition is read off the SOURCE body, before any mutation:
///
/// - one support PAIR for the whole rim, and the two surfaces distinct
///   (a rim between two faces of one surface has no two sides to rest
///   on, and is a tangency the battery has already refused);
/// - each MATE face ring-free and carrying exactly ONE of the chain's
///   arcs — the half-band discipline the band replacement needs, the
///   annulus twin of the ladder's half-cap one;
/// - the HOST side per `host_side` ([`HostSide`]): the same half-band
///   discipline under [`HostSide::Seams`], or, under
///   [`HostSide::Struts`], ONE face whose OUTER CYCLE is exactly the
///   chain's arcs and nothing else — the analogue of the ladder's "a
///   rim ring carries edges outside the requested chain", and what
///   makes the strip carve well-defined when the trim chords run in
///   that cycle. Rings of that face are not a routing question: they
///   are metered against its host trim by [`ring_clearance_pass`];
/// - each arc's two ends met by exactly one other arc, so the arcs walk
///   one cycle in the host side's own traversal;
/// - at every such vertex, incidence is exactly the two arcs plus ONE
///   co-surface seam meridian per side that HAS one — both sides under
///   `Seams`, the mate alone under `Struts`, where the crossing is
///   trivalent because the merge consumed the host's seam.
///
/// **One rule, three readings.** This incidence is also spelled by
/// [`super::battery`]'s `is_seam_vertex` (the refusal classifier, which
/// reads incidence and NOTHING else — no convexity, no support
/// resolution, so it is strictly weaker than this) and by
/// [`resolve_annulus`]/[`wall_seam`] (the same shape on a rim of ONE
/// self-closed edge and its walls' doubly-traversed seams — none on a
/// plane host, whose crossing is trivalent). They are not
/// shared because each answers a different question at a different
/// phase; the intended relation is that the battery's ADMITS every site
/// these two do and more, which is why the seam tag's recourse has to
/// be true at every site the tag fires — and is, on either material
/// side, since the closed-rim band carves on both.
///
/// # Why this is not merged with the other annulus resolver
///
/// [`resolve_annulus`] (one self-closed edge) and this one (several
/// arcs) resolve the SAME band onto the same two surfaces, and a
/// unified resolver is structurally available: the one-edge case is
/// this one with a single crossing whose seams are its walls'
/// doubly-traversed ones (the mate's always, the host's where the host
/// is a wall). It is deliberately NOT taken here, and the
/// cost is stated so it is a decision rather than an oversight:
///
/// - the one-edge path's gates are load-bearing in a way this one's are
///   not — `wall_seam`'s "traversed exactly twice by ONE loop" is the
///   revolution-wall shape itself, and it has no counterpart here,
///   where a seam is traversed once by each of two half-band faces;
/// - its refusal strings are the ones several existing suites read, and
///   merging would either change them or freeze this resolver's
///   wording to theirs.
///
/// **The hazard the decline accepts is DRIFT**: two admissions of one
/// carve can diverge silently, since the phase below serves both from
/// one representation. What bounds it is that the representation is
/// shared — both produce [`AnnulusRim`] crossings, and
/// [`rim_phase_annulus`] has no branch on which resolver made them — so
/// a divergence has to be in what is ADMITTED, not in what is built.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn resolve_seam_split_rim<'a, T: Decide + Bounds>(
    body: &Body<T>,
    chain: &'a Chain<T>,
    host_side: HostSide,
) -> Result<RimPlan<'a, T>, BlendError> {
    let link0 = chain.first();
    let surface_of = |f: FaceKey| -> Option<SurfaceKey> { Some(body.get_face(f)?.surface) };
    let pair_of = |l: &Link<T>| -> Result<(SurfaceKey, SurfaceKey), BlendError> {
        let a = surface_of(l.face_a)
            .ok_or_else(|| unresolved(EntityId::Face(l.face_a), "a rim link's first support"))?;
        let b = surface_of(l.face_b)
            .ok_or_else(|| unresolved(EntityId::Face(l.face_b), "a rim link's second support"))?;
        Ok((a, b))
    };
    let (ka, kb) = pair_of(link0)?;
    if ka == kb {
        return Err(unbuilt_chain(
            link0.edge(),
            "a closed rim's two supports are ONE surface, so the band has no two sides",
        ));
    }
    let links: Vec<&Link<T>> = chain.links().collect();
    for j in &chain.junctions {
        if !junction_pairs(body, links[j.arriving], links[j.leaving])?.one() {
            return Err(unbuilt_chain(
                links[j.leaving].edge(),
                "a closed chain's arcs do not share ONE support pair, as a seam-split rim's \
             arcs do",
            ));
        }
    }
    // The HOST surface is the planar one when the rim has exactly one,
    // so a plane-and-curved rim keeps the roles a one-edge rim gives
    // it; between two curved walls the roles are the first link's own
    // slots, which is a slot and not a kind.
    let is_plane_surface = |k: SurfaceKey| -> Result<bool, BlendError> {
        let s = body
            .get_surface(k)
            .map_err(|miss| surface_missed(link0.face_a, "a rim support's surface", miss))?;
        Ok(matches!(s, Surface::Plane { .. }))
    };
    let host_surface = if second_support_is_host(is_plane_surface(ka)?, is_plane_surface(kb)?) {
        kb
    } else {
        ka
    };
    let mut hosts = Vec::with_capacity(chain.link_count());
    let mut mates = Vec::with_capacity(chain.link_count());
    for link in chain.links() {
        // NOT the host rule again: that was decided once, above, for
        // the whole chain. This asks which SLOT of this particular
        // link carries the surface already chosen — the links of one
        // seam-split rim do not agree on slot order.
        let a_is_host = surface_of(link.face_a)
            .ok_or_else(|| unresolved(EntityId::Face(link.face_a), "a rim link's first support"))?
            == host_surface;
        let (h, m) = if a_is_host {
            (link.face_a, link.face_b)
        } else {
            (link.face_b, link.face_a)
        };
        hosts.push(h);
        mates.push(m);
    }

    // The MATE face of every arc is a HALF-BAND of its wall: ring-free,
    // and carrying exactly the one arc it hosts. Under `Seams` the host
    // faces answer the same gate; under `Struts` the host is ONE face
    // whose whole outer cycle is the rim, checked below instead.
    let chain_edges: Vec<EdgeKey> = chain.links().map(|l| l.edge()).collect();
    let half_band = |f: FaceKey, link: &Link<T>| -> Result<(), BlendError> {
        let fd = body
            .get_face(f)
            .ok_or_else(|| unresolved(EntityId::Face(f), "a rim arc's support"))?;
        if !fd.rings.is_empty() {
            return Err(unbuilt_chain(
                link.edge(),
                "a seam-split rim's support carries rings of its own",
            ));
        }
        let carried: Vec<EdgeKey> = face_cycle_edges(body, f)
            .ok_or_else(|| {
                unwalked(
                    EntityId::Face(f),
                    "a rim arc's support has no boundary cycle that walks",
                )
            })?
            .into_iter()
            .filter(|e| chain_edges.contains(e))
            .collect();
        if carried != [link.edge()] {
            return Err(unbuilt_chain(
                link.edge(),
                "a seam-split rim's support does not carry exactly its own rim arc, as the band \
             needs",
            ));
        }
        Ok(())
    };
    for (i, link) in chain.links().enumerate() {
        half_band(mates[i], link)?;
        match host_side {
            HostSide::Seams => half_band(hosts[i], link)?,
            HostSide::Struts => {}
        }
    }
    // **The HOSTLESS host gate: ONE face whose outer cycle is
    // exactly the chain's arcs**, and the FRONTIER of this door. The
    // arm below refuses a body that satisfies "one face carries every
    // arc" and is still not carvable, so
    // [`super::FILLET3_ASSEMBLY_RECOURSE`]'s closed clause states that
    // condition — the rim as its host's whole outer cycle — rather than
    // promising the carve at a body that does not meet it. A RING of
    // that host is not a routing question: it is metered in closed form
    // by [`support_boundary_clearance`].
    if let HostSide::Struts = host_side {
        let Some(&host) = hosts.first() else {
            unreachable!(
                "rim plan: `hosts` carries one face per chain link and a chain always \
                 carries its first link"
            )
        };
        // NOT a gate: [`HostSide::Struts`] is only reached from
        // [`resolve_rim`]'s routing, which fixed ONE planar face as the
        // host of every link before choosing it. The invariant is
        // asserted rather than re-decided, because a refusal here would
        // hand out a recourse for a shape no caller can present.
        debug_assert!(
            hosts.iter().all(|&h| h == host),
            "hostless routing admits one host face for the whole rim"
        );
        let mut cycle: Vec<EdgeKey> = face_cycle_edges(body, host)
            .ok_or_else(|| {
                unwalked(
                    EntityId::Face(host),
                    "a rim's host support has no outer cycle that walks",
                )
            })?
            .into_iter()
            .collect();
        cycle.sort_unstable();
        cycle.dedup();
        let mut want = chain_edges.clone();
        want.sort_unstable();
        want.dedup();
        // **The frontier arm — an outer cycle wider than the request.**
        // "Exactly" is what the ladder's ring gate asks of its ring and
        // for the same reason: a trim chord runs between consecutive
        // feet IN this cycle, so an edge of it the request did not name
        // would end up inside a strip the carve excises. The recourse is
        // true at the site because its clause asks for the rim to be the
        // host's WHOLE outer cycle. A finished host pinched at a one-edge
        // rim (a pocket whose mouth has a corner at the rim's vertex)
        // refuses before it, at the one-edge rim door
        // (`fillet_h5_r2_probes::a_host_pinched_by_a_pocket_at_a_rim_vertex_refuses_at_the_one_edge_rim_door`),
        // so no finished fixture reaches this arm.
        if cycle != want {
            return Err(unbuilt_chain(
                link0.edge(),
                "a hostless-crossing rim's host face carries edges outside the requested \
                 chain in its outer cycle",
            ));
        }
    }

    // The arcs walk ONE cycle in the host side's traversal: every arc's
    // host-side start is some other arc's host-side end.
    let mut ends = Vec::with_capacity(chain.link_count());
    for (i, link) in chain.links().enumerate() {
        let half = host_side_half(body, link, hosts[i])
            .ok_or_else(|| unresolved(EntityId::Edge(link.edge()), "a rim arc's host-side half"))?;
        let (Some(s), Some(e)) = (
            body.get_half_edge(half).map(|h| h.start),
            body.half_edge_end(half),
        ) else {
            return Err(unresolved(
                EntityId::HalfEdge(half),
                "a rim arc's host-side traversal",
            ));
        };
        ends.push((s, e));
    }
    for (i, link) in chain.links().enumerate() {
        let starts = ends.iter().filter(|(s, _)| *s == ends[i].1).count();
        let finishes = ends.iter().filter(|(_, e)| *e == ends[i].1).count();
        if starts != 1 || finishes != 1 {
            return Err(unbuilt_chain(
                link.edge(),
                "a seam-split rim's arcs do not walk one cycle on the host side",
            ));
        }
    }

    // One crossing per arc, in chain-link order, keyed by the vertex
    // each arc's host-side traversal ENDS at.
    let mut crossings = Vec::with_capacity(chain.link_count());
    for (i, link) in chain.links().enumerate() {
        let vertex = ends[i].1;
        let mut incident = fan_at(body.edges_of_vertex(vertex))
            .ok_or_else(|| unwalked(EntityId::Vertex(vertex), "a rim vertex's edge orbit"))?;
        incident.sort_unstable();
        let (arcs, seams): (Vec<EdgeKey>, Vec<EdgeKey>) =
            incident.iter().partition(|e| chain_edges.contains(e));
        // One seam per side that HAS one: both under `Seams`, the mate
        // alone under `Struts`, where the coplanar merge consumed the
        // host's and left the crossing TRIVALENT.
        //
        // **The recourse audit at this arm.** Under `Seams` this is the
        // pre-existing site. Under `Struts` a crossing carrying a HOST
        // seam cannot reach it — the outer-cycle arm above admitted a
        // host whose cycle is exactly the chain's arcs (`cycle == want`,
        // however many), and a simple cycle meets a vertex exactly
        // twice, so that face has no third half-edge to give — and what
        // does reach it is a crossing with two MATE seams,
        // i.e. three mate faces meeting there. That is neither
        // "each support face carries one arc" nor "one face carries
        // every arc as its whole outer cycle", so the sentence does not
        // promise it and is true here.
        let want_seams = match host_side {
            HostSide::Seams => 2,
            HostSide::Struts => 1,
        };
        if arcs.len() != 2 || seams.len() != want_seams {
            return Err(unbuilt_chain(
                link.edge(),
                "a seam-split rim's vertex carries more than two arcs and one seam meridian per \
             side",
            ));
        }
        let (mut host_seam, mut mate_seam) = (None, None);
        for seam in seams {
            let (sp, sm) = topo::readback::edge_sides(body, seam)
                .map_err(|_| unresolved(EntityId::Edge(seam), "a seam meridian's two faces"))?
                .surfaces();
            // A CO-SURFACE edge is what a chart seam is, and it is what
            // makes the dihedral zero by construction rather than by a
            // sampled normal.
            if sp != sm {
                return Err(unbuilt_chain(
                    link.edge(),
                    "a rim vertex's extra edge is not a seam meridian, so the rim is not smooth",
                ));
            }
            let slot = if sp == host_surface {
                &mut host_seam
            } else {
                &mut mate_seam
            };
            if slot.replace(seam).is_some() {
                return Err(unbuilt_chain(
                    link.edge(),
                    "a rim vertex drops two seam meridians into ONE of its supports",
                ));
            }
        }
        let Some(mate_seam) = mate_seam else {
            return Err(unbuilt_chain(
                link.edge(),
                "a rim vertex does not drop one seam meridian into each of its supports",
            ));
        };
        // Under `Struts` the surviving seam is the MATE's by structure,
        // not by a further check: the count gate admitted exactly one
        // extra edge, the co-surface gate makes it a chart seam, and the
        // host gate above put every arc on ONE host face — so the three
        // faces at a trivalent crossing are that host and the arcs' two
        // mates, and the only pair a co-surface edge can separate is the
        // mates. A host-surface seam therefore leaves the mate slot
        // empty and refuses on the line above.
        let host = match (host_side, host_seam) {
            (HostSide::Seams, Some(seam)) => HostFoot::Seam(seam),
            (HostSide::Struts, None) => HostFoot::Strut,
            (HostSide::Seams, None) | (HostSide::Struts, Some(_)) => {
                return Err(unbuilt_chain(
                    link.edge(),
                    "a rim vertex does not drop one seam meridian into each of its supports",
                ));
            }
        };
        crossings.push(AnnulusSeam {
            vertex,
            host,
            mate_seam,
        });
    }
    Ok(RimPlan {
        chain,
        hosts,
        mates,
        shape: RimShape::Annulus(AnnulusRim {
            crossings,
            closure: 0,
        }),
    })
}

/// A closed mixed rim's junctions share no one host face.
const MIXED_RIM_NO_HOST: &str =
    "a closed chain of links on different supports shares no one support face";

/// **Resolve a closed chain whose links lie on different supports** onto
/// its one shared HOST face and each link's own MATE, with the edge the
/// carve splits at every junction ([`MixedRim`]). Every gate reads the
/// source body, before any mutation:
///
/// - every junction read as the open door reads one ([`junction::admit`]):
///   its links bands with a section on two support pairs, or on one
///   across a cut, sharing one plane, the vertex carrying one other edge
///   between the two mates;
/// - ONE host for every junction, whose rim cycle (its outer cycle or a
///   ring) is exactly the chain;
/// - each mate carrying exactly its own arc of the chain.
fn resolve_mixed_rim<'a, T: Decide>(
    body: &Body<T>,
    chain: &'a Chain<T>,
) -> Result<RimPlan<'a, T>, BlendError> {
    let link0 = chain.first();
    let links: Vec<&Link<T>> = chain.links().collect();
    // Each junction read once, as the open door reads it
    // ([`junction::admit_chain`]); every link of a closed chain meets two.
    let n = links.len();
    let junction::ChainPassages {
        junctions: shapes,
        runs,
    } = junction::admit_chain(body, chain, link0.edge())?;
    // Faces, not surfaces: the carve cuts the host's one cycle, so every
    // junction must share ONE face. Links sharing only the host's surface
    // over several faces refuse here.
    let host = shapes[0].1.shared;
    if shapes.iter().any(|(_, s, _)| s.shared != host) {
        return Err(unbuilt_chain(link0.edge(), MIXED_RIM_NO_HOST));
    }
    let mates: Vec<FaceKey> = links.iter().map(|l| l.across(host)).collect();
    let chain_edges: Vec<EdgeKey> = links.iter().map(|l| l.edge()).collect();

    // The host's rim cycle is exactly the chain: a trim chord runs
    // between consecutive feet IN it, so an edge it did not name would
    // end up inside a strip the carve excises.
    let half0 = host_side_half(body, link0, host)
        .ok_or_else(|| unresolved(EntityId::Edge(link0.edge()), "a rim arc's host-side half"))?;
    let lp = loop_of_half(body, half0)
        .ok_or_else(|| unresolved(EntityId::HalfEdge(half0), "a rim arc's host-side loop"))?;
    let mut cycle: Vec<EdgeKey> = loop_walk(body, lp)
        .ok_or_else(|| unwalked(EntityId::Loop(lp), "a rim's host cycle"))?
        .into_iter()
        .map(|(_, _, e)| e)
        .collect();
    cycle.sort_unstable();
    let mut want = chain_edges.clone();
    want.sort_unstable();
    if cycle != want {
        return Err(unbuilt_chain(
            link0.edge(),
            "a closed mixed chain is not a whole cycle of its shared face",
        ));
    }
    for (link, &m) in links.iter().zip(&mates) {
        let carried: Vec<EdgeKey> = face_cycle_edges(body, m)
            .ok_or_else(|| unwalked(EntityId::Face(m), "a rim arc's mate cycle"))?
            .into_iter()
            .filter(|e| chain_edges.contains(e))
            .collect();
        if carried != [link.edge()] {
            return Err(unbuilt_chain(
                link.edge(),
                "a mixed rim's mate support does not carry exactly its own arc of the chain",
            ));
        }
    }
    let mut crossings = Vec::with_capacity(links.len());
    for (i, link) in links.iter().enumerate() {
        let half = host_side_half(body, link, host)
            .ok_or_else(|| unresolved(EntityId::Edge(link.edge()), "a rim arc's host-side half"))?;
        let vertex = body
            .half_edge_end(half)
            .ok_or_else(|| unresolved(EntityId::HalfEdge(half), "a rim arc's host-side end"))?;
        let Some(next) = links.iter().position(|l| {
            host_side_half(body, l, host)
                .and_then(|h| body.get_half_edge(h))
                .is_some_and(|h| h.start == vertex)
        }) else {
            return Err(disagrees(
                EntityId::Vertex(vertex),
                "a rim arc's host-side end starts no other arc of the chain",
            ));
        };
        let Some((_, shape, passage)) = shapes.iter().find(|(v, _, _)| *v == vertex) else {
            return Err(disagrees(
                EntityId::Vertex(vertex),
                "a rim arc's host-side end is no junction of the chain",
            ));
        };
        let mut pair = [mates[i], mates[next]];
        pair.sort_unstable();
        let mut read = shape.others;
        read.sort_unstable();
        if read != pair {
            return Err(disagrees(
                EntityId::Vertex(vertex),
                "a mixed rim's junction reads other mates than its arcs' own",
            ));
        }
        crossings.push(MixedCrossing {
            vertex,
            mate_edge: shape.third,
            passage: *passage,
        });
    }
    Ok(RimPlan {
        chain,
        hosts: vec![host; n],
        mates,
        shape: RimShape::Mixed(MixedRim { crossings, runs }),
    })
}

/// **A band's identity in the birth record**: its closed chain's source
/// edges, in chain order. Every row that names the band — its face,
/// its seam splits, its slit — carries this one value, and its
/// consumer reads it as a SET.
fn band_identity<T: Real>(rim: &RimPlan<'_, T>) -> Vec<EdgeKey> {
    rim.chain.links().map(|l| l.edge()).collect()
}

/// Resolve a ONE-LINK closed rim onto the two revolution walls it
/// separates, with every structural precondition of the annulus band
/// checked.
///
/// A curved wall is what a full revolve mints for one profile segment:
/// a face whose single boundary cycle carries two closed latitude rims
/// and one seam meridian, traversed twice. That SHAPE is the hypothesis
/// on the MATE side, and on a curved host — neither kind enters, so a
/// sphere-and-cone rim resolves by exactly the checks a cylinder-and-
/// sphere one does — and those feet come from splitting the seams, so
/// each must be there and meet the rim at its one vertex.
///
/// A full revolve's PLANE wall has no seam: it is one face, a disc or
/// an annulus whose circles are its outer cycle and its ring. A plane
/// host whose cycle carrying the rim is the rim alone is the hostless
/// crossing ([`HostFoot::Strut`]), with the rim either that face's
/// outer cycle or one of its rings.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn resolve_annulus<T: Decide + Bounds>(
    body: &Body<T>,
    link0: &Link<T>,
    host_planar: bool,
    mate: FaceKey,
    host_loop: LoopKey,
    host_half: HalfEdgeKey,
) -> Result<RimShape, BlendError> {
    if link0.start() != link0.end() {
        return Err(unbuilt_chain(
            link0.edge(),
            "a one-link closed chain whose edge is not itself closed",
        ));
    }
    let vertex = link0.start();
    let sd = body
        .get_face(mate)
        .ok_or_else(|| unresolved(EntityId::Face(mate), "a rim's second support"))?;
    if !sd.rings.is_empty() {
        return Err(unbuilt_chain(
            link0.edge(),
            "a rim's second support carries rings of its own",
        ));
    }
    let ed = body
        .get_edge(link0.edge())
        .ok_or_else(|| unresolved(EntityId::Edge(link0.edge()), "a rim edge"))?;
    let mate_half = if ed.he_plus == host_half {
        ed.he_minus
    } else {
        ed.he_plus
    };
    let mate_loop = loop_of_half(body, mate_half)
        .ok_or_else(|| unresolved(EntityId::HalfEdge(mate_half), "a rim edge's mate-side half"))?;
    let hostless = host_planar && is_lone_rim(body, host_loop, link0.edge())?;
    let host_foot = if hostless {
        HostFoot::Strut
    } else {
        HostFoot::Seam(wall_seam(body, host_loop, link0.edge(), vertex)?)
    };
    let mate_seam = wall_seam(body, mate_loop, link0.edge(), vertex)?;
    // The rim vertex carries the rim, the mate seam and the host seam
    // where there is one, and nothing else: the band's slit is minted
    // from the MATE seam's rim-side piece and the HOST foot's edge dies
    // with this vertex, so a further incident edge would be left behind
    // by both.
    let mut incident = fan_at(body.edges_of_vertex(vertex))
        .ok_or_else(|| unwalked(EntityId::Vertex(vertex), "a rim vertex's edge orbit"))?;
    incident.sort_unstable();
    let mut expected = vec![link0.edge(), mate_seam];
    if let HostFoot::Seam(host_seam) = host_foot {
        expected.push(host_seam);
    }
    expected.sort_unstable();
    if incident != expected {
        return Err(unbuilt_chain(
            link0.edge(),
            "a one-edge rim's vertex carries more than the rim and its supports' seam \
             meridians",
        ));
    }
    Ok(RimShape::Annulus(AnnulusRim {
        crossings: vec![AnnulusSeam {
            vertex,
            host: host_foot,
            mate_seam,
        }],
        closure: 0,
    }))
}

/// Whether `lp`'s cycle is the one edge `rim` and nothing else — a
/// plane wall's circle, which carries no seam.
fn is_lone_rim<T: Decide>(body: &Body<T>, lp: LoopKey, rim: EdgeKey) -> Result<bool, BlendError> {
    let walk = loop_walk(body, lp)
        .ok_or_else(|| unwalked(EntityId::Loop(lp), "a rim support's boundary cycle"))?;
    Ok(matches!(walk[..], [(_, _, e)] if e == rim))
}

/// The seam meridian of a revolution wall's boundary cycle: the one
/// edge the cycle traverses TWICE and which meets the rim at `vertex`.
///
/// **One rule, three readings** — this is the ONE-EDGE reading of the
/// seam incidence that [`resolve_seam_split_rim`] spells for several
/// arcs, and that [`super::battery`]'s `is_seam_vertex` spells weakest
/// (a refusal classifier over incidence alone). See
/// [`resolve_seam_split_rim`] for the intended relation between them.
///
/// **Not merged with the multi-arc resolver, deliberately**, and the
/// drift hazard that decline accepts is stated at
/// [`resolve_seam_split_rim`]. The gate this function is here for —
/// a seam traversed exactly TWICE by one loop — is the
/// revolution-wall shape and has no counterpart on a seam-split body,
/// where each seam is traversed once by each of two half-band faces.
/// The rim itself must be carried once, so the wall really is the
/// one-rim-per-side shape the band replacement assumes.
fn wall_seam<T: Decide>(
    body: &Body<T>,
    lp: LoopKey,
    rim: EdgeKey,
    vertex: VertexKey,
) -> Result<EdgeKey, BlendError> {
    let walk = loop_walk(body, lp)
        .ok_or_else(|| unwalked(EntityId::Loop(lp), "a rim support's boundary cycle"))?;
    let count = |e: EdgeKey| walk.iter().filter(|(_, _, k)| *k == e).count();
    if count(rim) != 1 {
        return Err(unbuilt_chain(
            rim,
            "a one-edge rim is carried more than once by a support's boundary cycle",
        ));
    }
    let mut seams: Vec<EdgeKey> = Vec::new();
    for &(_, _, e) in &walk {
        if e != rim && count(e) == 2 && edge_touches(body, e, vertex) && !seams.contains(&e) {
            seams.push(e);
        }
    }
    let [seam] = seams[..] else {
        return Err(unbuilt_chain(
            rim,
            "a one-edge rim's support is not a revolution wall (no doubly-traversed seam \
             meridian)",
        ));
    };
    Ok(seam)
}

/// The half-edge of `link.edge` lying on face `host`'s side.
pub(super) fn host_side_half<T: Decide>(
    body: &Body<T>,
    link: &Link<T>,
    host: FaceKey,
) -> Option<HalfEdgeKey> {
    if link.face_a == host {
        Some(link.he_plus())
    } else {
        let e = body.get_edge(link.edge())?;
        Some(if e.he_plus == link.he_plus() {
            e.he_minus
        } else {
            e.he_plus
        })
    }
}

/// A loop's cycle as `(half-edge, start vertex, edge)` rows, in cycle
/// order (D9: the stored anchor's order, never re-sorted).
pub(super) fn loop_walk<T: Decide>(
    body: &Body<T>,
    lp: LoopKey,
) -> Option<Vec<(HalfEdgeKey, VertexKey, EdgeKey)>> {
    // loop-discard: unaudited — no arm that asks the same question of the same pair is named
    let topo::LoopBoundary::Cycle { first } = body.get_loop(lp)?.boundary else {
        return None;
    };
    let cycle = body.loop_cycle(first)?;
    let mut out = Vec::with_capacity(cycle.len());
    for he in cycle {
        let h = body.get_half_edge(he)?;
        out.push((he, h.start, h.edge));
    }
    Some(out)
}

// ------------------------------------------------------------------
// The ring carry-through check.
// ------------------------------------------------------------------

/// **One boundary edge of `face` as the piece the clearance meters**:
/// its stored carrier over its stored window, or, for an edge requested
/// in the same call, its own trim on `face` ([`co_requested_trim`]). An
/// edge with no certified carrier refuses.
fn metered_piece<'b, T: Decide>(
    body: &'b Body<T>,
    edge: EdgeKey,
    face: FaceKey,
    opens: &[AdmittedOpen<'_, T>],
    rims: &[RimPlan<'_, T>],
) -> Result<MeteredPiece<'b, T>, BlendError> {
    let (stored, window) = stored_piece(body, edge)?;
    Ok(
        match co_requested_trim(body, edge, face, stored, window, opens, rims)? {
            Some((trim, w)) => (Cow::Owned(trim), w),
            None => (Cow::Borrowed(stored), window),
        },
    )
}

/// A boundary piece as [`metered_piece`] reads it: the stored one, or a
/// co-requested edge's trim.
type MeteredPiece<'b, T> = (Cow<'b, Curve3<T>>, (T, T));

/// A ring edge and the piece it is metered as ([`metered_piece`]).
type RingPiece<'b, T> = (EdgeKey, Cow<'b, Curve3<T>>, (T, T));

/// **One ring of a support face `face` as its pieces**, in cycle order,
/// each a line or a circle: the ring carry-through pass's one reading
/// of a ring. A ring of one closed circle edge is its one piece. Read
/// piece by piece, the pass answers whether any edge of the ring meets
/// the strip the carve excises, which needs no side of the ring: two
/// rings of one face do not nest, so no ring encloses a ladder trim,
/// which encloses its rim. A piece of another carrier refuses typed
/// ([`ring_edge_unmetered`]).
fn ring_pieces<'b, T: Decide>(
    body: &'b Body<T>,
    ring: LoopKey,
    face: FaceKey,
    opens: &[AdmittedOpen<'_, T>],
    rims: &[RimPlan<'_, T>],
) -> Result<Vec<RingPiece<'b, T>>, BlendError> {
    let walk = loop_walk(body, ring)
        .ok_or_else(|| unwalked(EntityId::Loop(ring), "a support face's ring"))?;
    // Row 0 (`D96`): NO — the non-emptiness is `topo::loop_cycle`'s,
    // and carrying it locally means `loop_walk` returning a split
    // head/tail through six call sites that index and length it. The
    // cost is written up in `docs/SMELL-T-LOG.md`'s `T-c` record.
    assert!(
        !walk.is_empty(),
        "ring_pieces: `loop_walk` above returned a cycle, and a cycle always carries at least \
         its anchor half-edge"
    );
    walk.into_iter()
        .map(|(_, _, edge)| {
            let (carrier, window) = metered_piece(body, edge, face, opens, rims)?;
            match *carrier {
                Curve3::Line(_) | Curve3::Circle(..) => Ok((edge, carrier, window)),
                Curve3::Ellipse(..)
                | Curve3::Spiric { .. }
                | Curve3::Nurbs(_)
                | Curve3::Periodic(_) => Err(ring_edge_unmetered(edge)),
            }
        })
        .collect()
}

/// The refusal for a ring edge whose carrier has no closed form in the
/// per-piece meters.
fn ring_edge_unmetered(edge: EdgeKey) -> BlendError {
    unbuilt_geometry(
        EntityId::Edge(edge),
        "a ring edge's carrier is neither a line nor a circle, the ring edges the clearance \
         check covers",
    )
}

/// **The worse of two margins of one cycle**, each with whether it is a
/// bound: a cycle's refusal carries its least margin, never the first
/// one its walk reaches, so the payload does not hang on cycle order and
/// shrinking the radius by it is a recourse that reads clear.
// sole-bounds: selection — the worse of two margins of one ring cycle: the margin is `min`, value
// arithmetic, and the one bracket read (the `lo()` comparison) only SELECTS which input's `bounded`
// flag rides with it. Both go to `ring_clearance`, which decides the margin, so it inherits that
// door's DL5(b) disposition and no other
fn worse<T: Bounds>((a, a_bounded): (T, bool), (b, b_bounded): (T, bool)) -> (T, bool) {
    (
        a.min(b),
        if certified_lo(b) < certified_lo(a) {
            b_bounded
        } else {
            a_bounded
        },
    )
}

/// **`BlendDecision::RingClearance`** — decide one ring carry-through
/// margin (module docs): the exact closed-form clearance between a
/// support face's ring and a blend trimline, meters. Positive
/// carries the ring through; zero/negative refuses
/// [`BlendError::RingClearance`]; an in-band margin escalates with
/// the SAME recourse (two-tolerance, D4 ¶1 addendum — this arm is
/// trio-pinned like every [`BlendDecision`]). Crate-visible, and
/// reached from outside the crate only through the test-support door
/// ([`ring_clearance_for_tests`], re-exported as
/// `test_support::ring_clearance`) for exactly that trio: the margins
/// themselves are derived inside the surgery from stored trimlines and
/// ring carriers, never sampled, so no production caller exists.
///
/// Predicate 2's sampled screen meters the same gap first, and this
/// check is the EXACT form of it — the one the ring carry-through
/// soundness argument rests on, because sampling can overestimate a
/// gap and the closed form cannot.
///
/// **What that ordering does and does not give.** The screen samples
/// each boundary edge at `CHAIN_SAMPLES` places, so it reads a gap
/// that is never SMALLER than the true one. The invariant is therefore
/// one-sided: no request this check would pass is refused by the
/// screen, and any request the screen refuses would be refused here
/// too. It is NOT that the screen always answers first — when the
/// ring's closest approach to a requested edge lands between samples,
/// the sampled gap is strictly larger, and a setback in between passes
/// the screen and is refused HERE, at the front door. A 30°-turned
/// dimpled prism does exactly that
/// (`review_fillet_e2_probes::the_ring_recourse_reaches_the_front_door_off_the_sample_lattice_and_is_followable`);
/// the axis-aligned
/// fixtures this doc was written against do not, which is why it read
/// as "front-door screened".
///
/// # Errors
///
/// [`BlendError::RingClearance`] / [`BlendError::Escalated`].
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
pub(crate) fn ring_clearance<T: Decide + Bounds>(
    face: FaceKey,
    chain: Convexity,
    margin: T,
    bounded: bool,
    band: Band,
) -> Result<(), BlendError> {
    let decision = BlendDecision::RingClearance;
    match classify(BlendSite::Chain, decision, Margin::of(margin), band)? {
        Sign::Positive => Ok(()),
        sign => Err(BlendError::RingClearance {
            face,
            chain,
            margin: super::battery::classified(decision, margin, band, sign),
            bounded,
        }),
    }
}

/// **The frame of the strip a plane–plane link's band takes off its
/// support `face`**: the trimline's origin `o`, the unit `m` in the
/// support's plane from the edge towards the trimline, and the strip's
/// width `across`, so the strip is `−across ≤ (p − o)·m ≤ 0` across the
/// edge. `m` is square to the edge exactly, by shared construction
/// (arm (a) of [`ring_clearance_pass`] says why).
pub(super) fn strip_frame<T: Decide, B: Banded<T>>(
    body: &Body<T>,
    l: &Link<T, B>,
    face: FaceKey,
) -> Result<(Point3<T>, Vec3<T>, T), BlendError> {
    let mid = certified_curve(body, l.edge())?.mid_point();
    let origin = open_trimline(l, face)?.origin;
    let m = (origin - mid).normalize();
    Ok((origin, m, (origin - mid).dot(m)))
}

/// **A ring of a plane–plane link's support read against the strip the
/// band takes off that support** ([`strip_frame`]), three ways across
/// the edge, as a cap's cycle is read against its sliver
/// ([`CapSliver::read_cycle`]): `Inside` when every piece's closed-form
/// range along `m` ([`piece_along`]) lies within the strip by
/// `escalate`, its depth the least distance from the edge's line and the
/// trimline; `Crossing` when a witness of one piece lies certainly
/// within the strip and another certainly beyond the trimline or the
/// edge's line; `Bound` otherwise; `None` for a piece with no closed
/// form. The witnesses are [`strip_witnesses`]. Along the edge the ring
/// is not read: a ring of the support lies within the support's own
/// extent, which a band cut off at both ends spans, and the reach reads
/// the cup against the band's caps.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
pub(super) fn strip_reading<T: Decide + Bounds>(
    pieces: &[Piece<'_, T>],
    witnesses: &[Point3<T>],
    (o, m, across): (Point3<T>, Vec3<T>, T),
    band: Band,
) -> Option<CycleReading<T>> {
    let within = |lo: T, hi: T| (T::zero() - hi).min(lo + across);
    let mut depth: Option<T> = None;
    for &(carrier, window) in pieces {
        let (lo, hi) = piece_along(carrier, window, o, m)?;
        let d = within(lo, hi);
        depth = Some(depth.map_or(d, |x| x.min(d)));
    }
    if let Some(d) = depth.filter(|d| super::reach::sure(STRIP_DEPTH, *d, band)) {
        return Some(CycleReading::Inside(T::zero() - d));
    }
    let mut deepest: Option<T> = None;
    let mut out = false;
    for &p in witnesses {
        let x = (p - o).dot(m);
        let d = within(x, x);
        if super::reach::sure(WITNESS_DEPTH, d, band) {
            deepest = Some(deepest.map_or(d, |y| y.max(d)));
        }
        out |= super::reach::sure(WITNESS_OFFSET, x, band)
            || super::reach::sure(WITNESS_ACROSS, T::zero() - x - across, band);
    }
    Some(match deepest.filter(|_| out) {
        Some(d) => CycleReading::Crossing(T::zero() - d),
        None => CycleReading::Bound,
    })
}

/// **A support's ring as the strip is read through it**
/// ([`strip_reading`]), by the clearance screen and by arm (a) of
/// [`ring_clearance_pass`] alike: its edges, their stored pieces and the
/// witnesses along them ([`strip_witnesses`]).
pub(super) fn strip_ring<T: Decide>(
    body: &Body<T>,
    ring: LoopKey,
) -> Result<StripRing<'_, T>, BlendError> {
    let walk = loop_walk(body, ring)
        .ok_or_else(|| unwalked(EntityId::Loop(ring), "a support face's ring"))?;
    let edges: Vec<EdgeKey> = walk.into_iter().map(|(_, _, e)| e).collect();
    let pieces = edges
        .iter()
        .map(|&e| stored_piece(body, e))
        .collect::<Result<Vec<_>, _>>()?;
    let witnesses = strip_witnesses(&pieces);
    Ok((edges, pieces, witnesses))
}

/// A ring's edges, pieces and witnesses ([`strip_ring`]).
pub(super) type StripRing<'b, T> = (Vec<EdgeKey>, Vec<Piece<'b, T>>, Vec<Point3<T>>);

/// [`EDGE_SAMPLES`](super::reach::EDGE_SAMPLES) places along each piece,
/// ends included: the witnesses a three-way reading decides, exactly
/// where each is read.
pub(super) fn strip_witnesses<T: Decide>(pieces: &[Piece<'_, T>]) -> Vec<Point3<T>> {
    let n = super::reach::EDGE_SAMPLES;
    pieces
        .iter()
        .flat_map(|&(c, (ta, tb))| {
            (0..n).map(move |i| c.eval(geom_brep::schedule_param(ta, tb, i, n)))
        })
        .collect()
}

/// A boundary piece: a stored carrier and the window on it the piece
/// covers.
pub(super) type Piece<'b, T> = (&'b Curve3<T>, (T, T));

/// **An edge's certified carrier as stored** ([`Body::stored_curve`]),
/// each way of having none refused as itself: an edge that does not
/// resolve is [`unresolved`]; a null edge, which has no carrier by
/// type, is [`scaffolding`].
pub(super) fn certified_curve<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Result<&topo::EdgeCurve<T>, BlendError> {
    let at = EntityId::Edge(edge);
    body.stored_curve(edge).map_err(|e| match e {
        topo::EulerOpError::NoCarrierCurve { .. } => {
            scaffolding(at, "an edge carries no certified carrier")
        }
        topo::EulerOpError::Argument(topo::BadArgument::Stale { .. }) => {
            unresolved(at, "an edge the blend reads")
        }
        e => unreachable!("`Body::stored_curve` refuses only a stale or a null edge: {e}"),
    })
}

/// **An edge's stored carrier and window** ([`certified_curve`]): the
/// point set every clearance below reads is the carrier over that
/// window, never the whole carrier.
pub(super) fn stored_piece<T: Real>(
    body: &Body<T>,
    edge: EdgeKey,
) -> Result<Piece<'_, T>, BlendError> {
    certified_curve(body, edge).map(|c| (c.carrier(), c.params()))
}

/// **How near and how far one boundary piece comes to a point `c`**:
/// `(near, far)` with `near ≤ ‖p − c‖ ≤ far` for every point `p` of
/// `carrier` over the window `(ta, tb)`; `None` for a carrier read by
/// none of the arms here (neither a line, a circle nor an ellipse).
///
/// On a LINE the distance is convex, so `far` is the larger end and
/// `near` the distance to `c`'s foot clamped into the window, read on
/// the carrier, so a window of one point reads that point. On a
/// CIRCLE it is [`ArcReads::arc_distance`]. On an ELLIPSE it is its
/// distance from `c` over the window, read as a distance from the point
/// the ellipse stores ([`geom::Position::distance_over`]).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
pub(super) fn piece_distance<T: Decide + Bounds>(
    carrier: &Curve3<T>,
    (ta, tb): (T, T),
    c: Point3<T>,
) -> Option<(T, T)> {
    match *carrier {
        Curve3::Line(ref line) => Some((
            line.distance_within(c, (ta.min(tb), ta.max(tb))),
            (line.at(ta) - c).norm().max((line.at(tb) - c).norm()),
        )),
        Curve3::Ellipse(ref e) => Some(e.position().distance_over(c, (ta, tb))),
        _ => carrier.as_circle().map(|k| k.arc_distance((ta, tb), c)),
    }
}

/// **How low and how high one boundary piece reaches along a unit
/// direction `u`**. This is a support function, linear in `u`, and not
/// `geom::Line::height`: the ellipse arm below calls
/// [`ArcReads::arc_along`] with a lifted direction that is not unit, and
/// relies on that linearity. `(low, high)` with `low ≤ (p − c)·u ≤ high` for
/// every point `p` of `carrier` over the window `(ta, tb)`, in closed
/// form; `None` for a carrier with no closed form here. A linear
/// function is extreme at a segment's ends; on a CIRCLE it is
/// [`ArcReads::arc_along`], and on an ELLIPSE the same over the unit
/// circle of its frame, whose image it is: `(p − center)·u` at `t` is
/// the unit circle's height at `t` along
/// `major·(u_ref·u)·u_ref + minor·(v·u)·v`.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
#[expect(
    clippy::disallowed_methods,
    reason = "a conic's centre frame, derived where an ellipse is held on its arc: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub(super) fn piece_along<T: Decide + Bounds>(
    carrier: &Curve3<T>,
    (ta, tb): (T, T),
    c: Point3<T>,
    u: Vec3<T>,
) -> Option<(T, T)> {
    match *carrier {
        Curve3::Line(geom::Line { origin, dir }) => {
            let (la, lb) = (
                (origin + dir.get() * ta - c).dot(u),
                (origin + dir.get() * tb - c).dot(u),
            );
            Some((la.min(lb), la.max(lb)))
        }
        Curve3::Ellipse(ref e) => {
            let f = e.frame();
            let unit = geom::Circle::new(f, geom_core::Size::one());
            let (p, q) = geom::Conic::along(e, u);
            let lifted = f.u_ref() * p + f.v_ref() * q;
            let (low, high) = unit.arc_along((ta, tb), f.origin(), lifted);
            let mid = (f.origin() - c).dot(u);
            Some((mid + low, mid + high))
        }
        _ => carrier.as_circle().map(|k| k.arc_along((ta, tb), c, u)),
    }
}

/// **An arc's closed forms over a [`geom::Circle`]**: the piece meters
/// above read a circle carrier's own circle ([`Curve3::as_circle`]), and
/// their ellipse arm the unit circle of the ellipse's frame.
trait ArcReads<T: Real> {
    /// **The angle of the circle point `q` past parameter `t`**, read
    /// in `(0, τ]`: its direction read within half a turn of `t + π`
    /// ([`geom::Frame::azimuth`], [`geom::Azimuth::near`]), less `t`,
    /// where a full turn is `q` at `t` itself.
    fn arc_past(&self, t: T, q: Point3<T>) -> T;
    /// Whether the arc over `(ta, tb)` certainly misses the circle point
    /// `q` (its impl's docs).
    fn arc_misses(&self, window: (T, T), q: Point3<T>) -> bool;
    /// How near and how far the arc over `(ta, tb)` comes to `c`.
    fn arc_distance(&self, window: (T, T), c: Point3<T>) -> (T, T);
    /// How low and how high the arc over `(ta, tb)` reaches along `u`
    /// from `c`: `(p − c)·u`, linear in `u`, which need not be unit.
    fn arc_along(&self, window: (T, T), c: Point3<T>, u: Vec3<T>) -> (T, T);
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: an arc's
// closed-form extremes; arc_misses SELECTS between the ends and the whole circle (DL5(b), moved
// from the sole-bound roster)
impl<T: Decide + Bounds> ArcReads<T> for geom::Circle<T> {
    /// **Whether the arc over `(ta, tb)` certainly misses the circle
    /// point `q`**: `q`'s angle past `ta` ([`ArcReads::arc_past`], read in
    /// `(0, τ]` with its branch cut on the window's start) certainly
    /// lies outside the window `[0, tb − ta]` relative to that start —
    /// asked of [`geom::periodic_window_may_hold`]. In that frame the
    /// home's first translate is the bracket itself, so the answer is
    /// `past.lo > (tb − ta).hi` and `past.hi < τ` exactly: `ta`'s own
    /// bracket enters only through the window's width, never through
    /// the angle.
    ///
    /// **A bracket read whose branch reaches a decision, sound by
    /// value-channel delegation** (DL5(b), `geom_core::real`'s
    /// delegation rule, in substance). Its one use is to SELECT, for an
    /// extreme over the arc, between the arc's two ends and the whole
    /// circle's value, and that extreme is the margin
    /// [`ring_clearance`] decides — so the read is not inert, and what
    /// makes it sound is the shape of the selection:
    ///
    /// - **Both candidates are sound bounds.** The whole circle's
    ///   extreme bounds the arc's whichever way the truth lies, and the
    ///   ends' is the arc's own extreme whenever `q` is off the arc. So
    ///   `false` — the answer wherever the bracket is not certain, and
    ///   for a window of a full turn or more, which holds every point —
    ///   only ever loosens the bound, never falsifies it.
    /// - **The two coincide at the switch, to first order.** The branch
    ///   flips only as `q` crosses an end of the arc, and there the
    ///   end IS the point realising the whole circle's extreme, where
    ///   the extreme is stationary along the circle: the two values
    ///   agree, and so do their derivatives in every parameter that
    ///   moves them. A scalar that carries tangents (a `Dual`) reads
    ///   its branch off its value channel alone, and either branch then
    ///   hands on the same value and the same first-order tangent.
    ///   The branch is locally constant everywhere off the switch, and
    ///   on it the choice moves no tangent — what the locally-constant
    ///   condition of DL5(b) exists to guarantee.
    fn arc_misses(&self, (ta, tb): (T, T), q: Point3<T>) -> bool {
        past_misses(self.arc_past(ta, q), (ta, tb))
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn arc_past(&self, t: T, q: Point3<T>) -> T {
        self.frame().azimuth(q).near(t + T::pi()) - t
    }

    /// **How near and how far the arc over `(ta, tb)` comes to `c`**.
    /// The distance is a function of the angle from the circle's point
    /// nearest `c` alone, growing monotonically to that point's
    /// antipode, so each extreme is at an end unless the arc holds the
    /// point that realises it, where it is the whole circle's —
    /// [`Self::arc_misses`]' selection.
    ///
    /// With `c` on the axis every point of the circle is both nearest
    /// and farthest, and the whole circle's values are the answer. That
    /// bracket read guards the division by `ρ` below, and what it
    /// selects is the whole circle's pair, which bounds the arc's
    /// wherever `c` is — the side [`Self::arc_misses`] falls back to. A
    /// point scalar takes it only at `ρ` exactly zero, where the ends'
    /// values equal the whole circle's.
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn arc_distance(&self, (ta, tb): (T, T), c: Point3<T>) -> (T, T) {
        let (da, db) = (
            (self.point_at(ta) - c).norm(),
            (self.point_at(tb) - c).norm(),
        );
        let (o, radius) = (self.frame().origin(), self.radius());
        let axis = self.frame().axis_line();
        let h = (axis.foot(c) - o).norm();
        let plane = axis.offset(c);
        let rho = plane.norm();
        let whole_near = (h.powi(2) + (rho - radius).powi(2)).sqrt();
        let whole_far = (h.powi(2) + (rho + radius).powi(2)).sqrt();
        if !rho.ends().is_some_and(|x| x.lo() > 0.0) {
            return (whole_near, whole_far);
        }
        let toward = plane * (radius / rho);
        let near = if self.arc_misses((ta, tb), o + toward) {
            da.min(db)
        } else {
            whole_near
        };
        let far = if self.arc_misses((ta, tb), o - toward) {
            da.max(db)
        } else {
            whole_far
        };
        (near, far)
    }

    /// **How low and how high the arc over `(ta, tb)` reaches along
    /// the unit direction `u` from `c`**. The linear function is one of
    /// the angle from the point farthest along `u` alone, so each
    /// extreme is at an end unless the arc holds that point (for
    /// `high`) or its antipode (for `low`) — [`Self::arc_misses`]'
    /// selection. With `u` along the axis the function is constant on
    /// the circle, and the whole circle's pair is the answer: the same
    /// guard as [`Self::arc_distance`]'s on-axis read, selecting the pair
    /// that bounds the arc's wherever `u` points, and taken by a point
    /// scalar only where the two pairs are equal.
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn arc_along(&self, (ta, tb): (T, T), c: Point3<T>, u: Vec3<T>) -> (T, T) {
        let (la, lb) = (
            (self.point_at(ta) - c).dot(u),
            (self.point_at(tb) - c).dot(u),
        );
        let (o, radius) = (self.frame().origin(), self.radius());
        let mid = (o - c).dot(u);
        let plane = u - self.axis() * u.dot(self.axis());
        let nu = plane.norm();
        let (whole_low, whole_high) = (mid - radius * nu, mid + radius * nu);
        if !nu.ends().is_some_and(|x| x.lo() > 0.0) {
            return (whole_low, whole_high);
        }
        let toward = plane * (radius / nu);
        let low = if self.arc_misses((ta, tb), o - toward) {
            la.min(lb)
        } else {
            whole_low
        };
        let high = if self.arc_misses((ta, tb), o + toward) {
            la.max(lb)
        } else {
            whole_high
        };
        (low, high)
    }
}

/// [`ArcReads::arc_misses`] on the angle `past` already read: whether it
/// certainly lies outside `[0, tb − ta]` and short of a whole turn,
/// for a `past` bracket within `[0, τ]` — the range [`ArcReads::arc_past`]
/// reads, up to its own rounding at either end. On that domain the
/// home's first translate is `past` itself, and the answer is
/// exactly `past.lo > (tb − ta).hi` and `past.hi < τ`; outside it
/// a further translate is tried, which is no reading `past` gives.
// sole-bounds: selection — `ArcReads::arc_misses`' bracket read on the angle already taken, the
// selection whose DL5(b) disposition is at that impl's `// bounds:` marker in surgery.rs (`impl
// ArcReads for geom::Circle`, which gained `Decide`)
fn past_misses<T: Bounds>(past: T, (ta, tb): (T, T)) -> bool {
    // period: owed — should read its carrier's or chart's period; filed in
    // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
    !geom::periodic_window_may_hold(
        (certified_lo(past), certified_hi(past)),
        (0.0, certified_hi(tb - ta)),
        core::f64::consts::TAU,
    )
}

/// The test-support door to [`ring_clearance`]: the same function, made
/// nameable from this crate's `tests/` binaries for its two-tolerance
/// trio pin
/// (`m6_surgery::ring_clearance_trio_definite_pass_definite_refuse_in_band_escalate`)
/// and compiled into no shipped build.
/// It lives here rather than in `test_support` because its signature
/// carries the surgery's own `Decide + Bounds` compound, which the
/// `Bounds` scope rule ratifies for the edge-blend seam alone —
/// `battery.rs`, `build.rs`, `reach.rs`, this file and the two open
/// bands under `open/` — and for no other file in the crate.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
#[cfg(any(test, feature = "test-support"))]
pub fn ring_clearance_for_tests<T: Decide + Bounds>(
    face: FaceKey,
    chain: Convexity,
    margin: T,
    band: Band,
) -> Result<(), BlendError> {
    ring_clearance(face, chain, margin, false, band)
}

/// One end face's sliver for the end-face meter.
struct CapMeter<'a, T: Real> {
    sliver: &'a CapSliver<T>,
    /// The chain's, for the meter's refusals.
    convexity: Convexity,
    origin: SliverOrigin,
}

/// What cut a [`CapMeter`]'s sliver off its end face, which decides
/// where a cycle read wholly inside it goes.
#[derive(Clone, Copy)]
enum SliverOrigin {
    /// A cut-off's band: the cap carries its crease, and a cycle wholly
    /// inside the sliver goes with the material the band removes or
    /// fills (`reach::CapRing`).
    CutOff { crease: EdgeKey },
    /// A turn's overrun: a cycle read inside it is never consumed
    /// (`crates/sweep/README.md`, the planar cut-off, says why).
    Overrun,
}

/// The pre-mutation honesty pass (module docs): every ring of every
/// touched support face must clear every blend trimline by a definite
/// margin, in closed form, but a ring carrying a plane–plane link's
/// requested edge, which is metered against that link's strip rather
/// than its trimline; every other outer-boundary edge of a closed rim's
/// supports must clear that support's trim; every edge a cut-off
/// leaves on its end face must clear the sliver it removes; and every
/// edge a planar band's local carve leaves on a support's outer cycle,
/// or on a ring carrying a requested edge, must clear the strip it
/// removes. An end-face cycle that is not clear but neither crosses the
/// sliver, and a support's ring wholly inside the strip of a plane–plane
/// band cut off at both ends, are not refused here: their readings open
/// the request's three-way verdict, which predicate 2's reach completes.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn ring_clearance_pass<T: Decide + Bounds>(
    body: &Body<T>,
    opens: &[AdmittedOpen<'_, T>],
    rims: &[RimPlan<'_, T>],
    slivers: &[CapMeter<'_, T>],
    supports: &[RequestedBoundary<T>],
    band: Band,
) -> Result<Unclear<T>, BlendError> {
    // (a) Open links: every ring of each support face against the
    // link's straight trimline on that face. A ring that is itself a
    // requested rim is read at its trim circle, through
    // `ring_pieces`' co-requested read. Against a plane–plane link's
    // trimline, a ring carrying a planar band's requested edge is arm
    // (d)'s instead: its own edge sits on the trimline, so the unbounded
    // read would refuse it whatever the strip. A ruled link's trimline
    // still meters it, since arm (d) meters planar strips alone.
    //
    // Under a plane–plane band cut off at both ends, a ring is first
    // read against the strip itself, through the pieces the screen reads
    // it through ([`strip_ring`], [`strip_reading`]): one wholly
    // inside it is a cup's mouth the band may take, and joins the
    // request's three-way verdict as a cap's cycle does (`Unclear`); any
    // other is metered as below, so one crossing the trimline refuses.
    let carried: Vec<LoopKey> = supports
        .iter()
        .flat_map(|s| s.rings().iter().copied())
        .collect();
    let mut unclear = Unclear::new();
    let cut_off_at_both_ends = |edge: EdgeKey| {
        slivers
            .iter()
            .filter(|s| matches!(s.origin, SliverOrigin::CutOff { crease } if crease == edge))
            .count()
            == 2
    };
    for o in opens {
        let l = o.link();
        // A torus or frustum link's supports are arm (e)'s.
        if l.arm.is_coaxial() {
            continue;
        }
        let takes = l.arm.is_plane_plane() && cut_off_at_both_ends(l.edge());
        for face in [l.face_a, l.face_b] {
            // The inward unit `m`: from the sharp edge toward the trim,
            // in the support plane (perpendicular to the trim by
            // construction of the setback). The trimline is unbounded
            // within the face, so only the transverse clearance
            // matters: each piece's lowest reach along `m` past the
            // trimline. `m ⊥ dir` EXACTLY, not approximately: the
            // battery seeds `plane_plane_blend` with the carrier
            // evaluated at `(t0 + t1)/2`, the trim origin is that point
            // displaced by a combination of the two support normals
            // (both ⊥ the tangent `dir`), and [`strip_frame`]'s
            // `mid_point` reproduces the SAME `(t0 + t1)/2` construction
            // on the same stored carrier — so `origin - mid` is purely
            // transverse by shared construction, never by cancellation.
            let frame = strip_frame(body, l, face)?;
            let (origin, m, across) = frame;
            let fd = body
                .get_face(face)
                .ok_or_else(|| unresolved(EntityId::Face(face), "a link's support face"))?;
            let metered = |r: &&LoopKey| !l.arm.is_plane_plane() || !carried.contains(r);
            for &ring in fd.rings.iter().filter(metered) {
                let inside = if takes {
                    let (_, read, witnesses) = strip_ring(body, ring)?;
                    match strip_reading(&read, &witnesses, frame, band) {
                        Some(CycleReading::Inside(deep)) => Some(deep),
                        _ => None,
                    }
                } else {
                    None
                };
                if let Some(deep) = inside {
                    let decision = BlendDecision::RingClearance;
                    let sign = classify(BlendSite::Chain, decision, Margin::of(deep), band)?;
                    unclear.taken_ring(
                        TakenRing {
                            crease: l.edge(),
                            face,
                            ring,
                            on: RingOn::Strip,
                        },
                        deep,
                        BlendError::WhollyInside {
                            at: EntityId::Loop(ring),
                            chain: o.convexity(),
                            margin: super::battery::classified(decision, deep, band, sign),
                        },
                    );
                    continue;
                }
                let pieces = ring_pieces(body, ring, face, opens, rims)?;
                let ranges = pieces
                    .into_iter()
                    .map(|(edge, carrier, window)| {
                        piece_along(&carrier, window, origin, m)
                            .ok_or_else(|| ring_edge_unmetered(edge))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                // A support that wraps round the band's end (a plate's
                // top round a boss flush with its side) can hold a ring
                // wholly behind the sharp edge's line, which no strip
                // between that line and the trimline reaches. Only a
                // definite reading clears it: one in band falls through
                // to the ring's low reading, which decides it.
                if let Some(high) = ranges.iter().map(|(_, h)| *h).reduce(T::max) {
                    let behind = Margin::of(T::zero() - across - high);
                    let decision = BlendDecision::RingClearance;
                    if matches!(
                        classify(BlendSite::Chain, decision, behind, band),
                        Ok(Sign::Positive)
                    ) {
                        continue;
                    }
                }
                let Some((margin, bounded)) = ranges
                    .into_iter()
                    .map(|(low, _)| (low, false))
                    .reduce(worse)
                else {
                    unreachable!("ring_pieces: a ring carries at least its anchor edge")
                };
                ring_clearance(face, o.convexity(), margin, bounded, band)?;
            }
        }
    }
    // (b) Rims: each support's trim against the rest of that support's
    // boundary — its outer cycle and its rings.
    for rim in rims {
        support_boundary_clearance(body, rim, opens, rims, band)?;
    }
    // (c) Cut-offs: the cut-off `mef` runs one end curve across an end
    // face and moves the run from foot to foot through the old vertex off
    // it, so every OTHER edge of the end face — each edge of its other
    // cycles, and each edge of the cut cycle except the two rims the cut
    // shortens — stays on it and must be clear of the sliver the cut
    // removes. Each is metered, over its own window, against the region
    // [`CapSliver`] proves encloses that sliver. A cut-cycle edge clear
    // of the sliver cannot be crossed by the end curve, and a clear edge
    // of another cycle is neither crossed nor carried off with the
    // sliver. An edge whose carrier has no closed form here, one with no
    // certified geometry, or a lone-vertex cycle refuses rather than
    // being skipped: no sampled screen certifies an end-face edge clear.
    //
    // A cycle not clear of that region is read against the sliver `S`
    // itself, three ways. A cycle with a witness certainly inside `S` and
    // one certainly outside it crosses `S`'s boundary and refuses
    // `RingClearance` at once, its margin the inside witness's depth; the
    // cut cycle always has points outside, its rims running on past the
    // feet. Another cycle wholly inside `S`, in closed form, is read
    // inside; anything else is a bound, the enclosing region telling
    // neither. Those two readings are not refused here but join the
    // request's three-way verdict (`Unclear`), which the reach completes:
    // the witnesses are samples, so a cycle that crosses with no witness
    // on one side reads as a bound, never as inside.
    for &CapMeter {
        sliver: s,
        convexity,
        origin,
    } in slivers
    {
        let fd = body
            .face(s.cap)
            .ok_or_else(|| unresolved(EntityId::Face(s.cap), "a cut-off's end face"))?;
        let decision = BlendDecision::RingClearance;
        for (lp, lone, _) in fd.loops() {
            if let topo::LoopBoundary::Empty { .. } = lone.boundary {
                return Err(scaffolding(
                    EntityId::Loop(lp),
                    "an end face beside a cut-off carries a lone-vertex cycle",
                ));
            }
            let walk = loop_walk(body, lp)
                .ok_or_else(|| unwalked(EntityId::Loop(lp), "a cut-off end face's cycle"))?;
            let cut = walk.iter().any(|(_, _, edge)| s.rims.contains(edge));
            let mut pieces = Vec::with_capacity(walk.len());
            let mut least: Option<(T, Sign)> = None;
            for (_, _, edge) in walk {
                if s.rims.contains(&edge) {
                    continue;
                }
                let (carrier, window) = stored_piece(body, edge)?;
                let margin = s.clearance(carrier, window).ok_or_else(|| {
                    unbuilt_geometry(
                        EntityId::Edge(edge),
                        "an end-face edge beside a cut-off is neither a line, a circle nor \
                         an ellipse, which the sliver meter needs",
                    )
                })?;
                pieces.push((carrier, window));
                let sign = classify(BlendSite::Chain, decision, Margin::of(margin), band)?;
                if sign == Sign::Positive {
                    continue;
                }
                if least.is_none_or(|(l, _)| certified_hi(margin) < certified_hi(l)) {
                    least = Some((margin, sign));
                }
            }
            let Some((margin, sign)) = least else {
                continue;
            };
            match s.read_cycle(&pieces, cut, band) {
                CycleReading::Crossing(deep) => {
                    let sign = classify(BlendSite::Chain, decision, Margin::of(deep), band)?;
                    return Err(BlendError::RingClearance {
                        face: s.cap,
                        chain: convexity,
                        margin: super::battery::classified(decision, deep, band, sign),
                        bounded: false,
                    });
                }
                CycleReading::Inside(deep) => {
                    let sign = classify(BlendSite::Chain, decision, Margin::of(deep), band)?;
                    let refusal = BlendError::WhollyInside {
                        at: EntityId::Loop(lp),
                        chain: convexity,
                        margin: super::battery::classified(decision, deep, band, sign),
                    };
                    match origin {
                        SliverOrigin::CutOff { crease } => unclear.taken_ring(
                            TakenRing {
                                crease,
                                face: s.cap,
                                ring: lp,
                                on: RingOn::Cap { convex: s.convex() },
                            },
                            deep,
                            refusal,
                        ),
                        SliverOrigin::Overrun => unclear.unconsumed_inside(deep, refusal),
                    }
                }
                CycleReading::Bound => unclear.bound(
                    margin,
                    BlendError::RingClearance {
                        face: s.cap,
                        chain: convexity,
                        margin: super::battery::classified(decision, margin, band, sign),
                        bounded: true,
                    },
                ),
            }
        }
    }
    // (d) Planar strips: the local carve moves each requested edge's
    // strip off its support and leaves every other edge of the support
    // where it was, so each edge of the outer cycle, and of a ring
    // carrying a requested edge, that the carve neither replaces nor
    // shortens must be clear of the strip.
    // One screen over every support, so the bound it states clears them
    // all ([`super::battery::ClearanceScreen`]).
    let mut screen = super::battery::ClearanceScreen::default();
    for support in supports {
        strip_clearance(body, support, opens, band, &mut screen)?;
    }
    screen.finish()?;
    // (e) A torus or frustum link: each of its supports' cycles against
    // its strip there, within its own wedge, as a mixed rim's link is
    // read ([`support_boundary_clearance`]).
    for o in opens.iter().filter(|o| o.link().arm.is_coaxial()) {
        let l = o.link();
        let ends = [l.start(), l.end()];
        for face in [l.face_a, l.face_b] {
            let level = StripLevel::of(body, l, face, true)?;
            // The edges at the link's two ends, each a vertex of three
            // edges, are the other requested links and the edge the carve
            // splits there: between two mates at a junction, a cut-off's
            // rim. On a junction's host there is none. No ring is pinched
            // to such a vertex, so an edge there is replaced on a ring as
            // on the outer cycle.
            let replaced = |edge: EdgeKey, _outer: bool| {
                opens.iter().any(|op| op.edge() == edge)
                    || ends.iter().any(|&v| edge_touches(body, edge, v))
            };
            level_clearance(
                body,
                &level,
                face,
                replaced,
                (opens, rims),
                l.convexity,
                band,
            )?;
        }
    }
    Ok(unclear)
}

/// **A planar support's outer cycle, and each ring carrying one of its
/// requested edges, against the strips its local carve removes** — arm
/// (d) of [`ring_clearance_pass`].
///
/// One requested edge's strip on the support is the quadrilateral of
/// the edge's two stations and the band's feet there, lying between the
/// edge's line and the parallel trimline. It lies in the rectangle
/// `{ 0 ≤ (p − o)·m ≤ across } ∩ { low ≤ (p − o)·d ≤ high }` — `o` the
/// station the edge starts at, `d` the edge's unit direction, `m` the
/// unit in-plane direction towards the trimline, and `across`, `low`,
/// `high` the extremes over the four corners, a convex polygon's
/// extremes of a linear function being at its corners. An edge
/// whose range along `m` or `d` misses the rectangle's misses the strip;
/// the converse does not hold, which is the meter's conservative
/// direction.
///
/// **It is predicate 2's question, in closed form, and refuses as
/// predicate 2 does** ([`BlendError::FaceClearanceUncertified`], through
/// [`face_clearance_margin`]): whether a support survives a requested
/// edge's setback against another of its boundary features. The screen
/// reads `gap − setback` off `CHAIN_SAMPLES` points per edge, a gap
/// never smaller than the true one, so a feature whose closest approach
/// falls between samples — a spike's tip — passes it and is refused
/// here, which is [`ring_clearance`]'s relation to the screen for
/// rings. The screen cannot be the one home: it runs before predicate 6
/// has classified the band's ends, and the strip's extent along the
/// edge is set by their feet (a cut-off's foot on its rim, a corner's
/// on its trimline), which only the plan holds. The `gap` the refusal
/// reports is the margin plus `across`: how far the edge clears the
/// requested edge before the band's setback is taken off.
///
/// **Nor is arm (b) its home**, though both meter a support's outer
/// boundary against what a band removes: a closed rim's band removes an
/// annulus between the rim and a circular trim, read through the
/// support's latitude function, and an open band a rectangle-bounded
/// strip between two stations; one region serving both would be the
/// looser of the two on each.
///
/// **The outer cycle and every ring carrying a requested edge are
/// walked** ([`RequestedBoundary::rings`]). Every other ring is arm (a)'s, metered
/// piece by piece against each link's unbounded trimline, which
/// encloses the strip. A ring carrying a requested edge cannot be: its
/// own edge, read at its trimline ([`co_requested_trim`]), sits at
/// margin zero, so that read refuses however clear the strip
/// (`band_planar_cut_off_meters::a_requested_ring_edge_builds_at_its_strip`).
///
/// Not metered: requested edges, which their own strips replace and
/// predicate 2 meters pairwise, and the edges at the two stations. A
/// station's edge that is not requested is the one the carve splits at
/// the station's foot — a cut-off's rim, on the end face's plane, or a
/// turn's third edge, between two planar supports — so it is a line
/// through the station and its foot: the line of the strip's side
/// there, which meets the strip on that side alone, on whichever cycle
/// carries it. On the near band's face at an overrun the foot is the
/// mitre's end `q`, off the third edge, so the strip's side there is
/// the line through the station and `q`, and the rectangle is built
/// from `q`; the overrun between that side and the third edge is no part
/// of the strip but the far band's cut-off, whose material the reach
/// meters. A line or circle edge is read exactly ([`piece_along`]);
/// any other carrier through [`boxed_reach`], a certified bound.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn strip_clearance<T: Decide + Bounds>(
    body: &Body<T>,
    support: &RequestedBoundary<T>,
    opens: &[AdmittedOpen<'_, T>],
    band: Band,
    screen: &mut super::battery::ClearanceScreen,
) -> Result<(), BlendError> {
    let face = support.face();
    let revolved = |e: EdgeKey| {
        opens
            .iter()
            .any(|o| o.edge() == e && o.link().arm.is_coaxial())
    };
    // A curved support is admitted only for torus and frustum links whose
    // feet lie on its boundary (`RequestedBoundary::admit`), whose strips
    // arm (e) reads whole; anything else reaching here is a plan this
    // meter cannot read, refused rather than passed.
    if outward_of(body, face).is_none() {
        let mate = support.chords().iter().all(|c| revolved(c.edge))
            && support.stations().iter().all(|s| !s.kind.spins_a_strut());
        if mate {
            return Ok(());
        }
        return Err(screen.stopped(invariant_broken(
            EntityId::Face(face),
            "a curved support reached the planar strip meter other than as a torus or \
             frustum link's, its feet on its own boundary",
        )));
    }
    let outer = body
        .get_face(face)
        .ok_or_else(|| unresolved(EntityId::Face(face), "a planar support"))
        .map_err(|e| screen.stopped(e))?
        .outer;
    let mut boundary = Vec::new();
    for lp in core::iter::once(outer).chain(support.rings().iter().copied()) {
        let walk = loop_walk(body, lp)
            .ok_or_else(|| unwalked(EntityId::Loop(lp), "a planar support's cycle"))
            .map_err(|e| screen.stopped(e))?;
        boundary.extend(walk.into_iter().map(|(_, _, edge)| edge));
    }
    // A torus or frustum link's strip is no rectangle; arm (e) reads it.
    for chord in support.chords().iter().filter(|c| !revolved(c.edge)) {
        let o = point_of(body, chord.from)
            .ok_or_else(|| unresolved(EntityId::Vertex(chord.from), "a station's point"))
            .map_err(|e| screen.stopped(e))?;
        let t = point_of(body, chord.to)
            .ok_or_else(|| unresolved(EntityId::Vertex(chord.to), "a station's point"))
            .map_err(|e| screen.stopped(e))?;
        let [x, y] = chord.feet;
        let d = UnitVec3::along(t - o);
        let m = geom::Line { origin: o, dir: d }.offset(x).normalize();
        let corners = [o, t, x, y];
        let along = |u: Vec3<T>| {
            corners
                .iter()
                .map(|p| (*p - o).dot(u))
                .fold(T::zero(), |acc: T, h| acc.min(h))
        };
        let (low_d, high_d) = (along(d.get()), -along(-d.get()));
        let across = -along(-m);
        let size = opens
            .iter()
            .find(|o| o.edge() == chord.edge)
            .and_then(|o| super::battery::scaling_size(o.link().arm, &o.link().blend.record));
        for &edge in &boundary {
            if opens.iter().any(|op| op.edge() == edge)
                || edge_touches(body, edge, chord.from)
                || edge_touches(body, edge, chord.to)
            {
                continue;
            }
            let (carrier, window) = stored_piece(body, edge).map_err(|e| screen.stopped(e))?;
            let reach = |u: Vec3<T>| match carrier {
                Curve3::Line(_) | Curve3::Circle(..) => piece_along(carrier, window, o, u),
                Curve3::Ellipse(..)
                | Curve3::Spiric { .. }
                | Curve3::Nurbs(_)
                | Curve3::Periodic(_) => {
                    let ends = (carrier.eval(window.0), carrier.eval(window.1));
                    boxed_reach(carrier, window, ends, o, Some(u))
                }
            };
            let unread = || {
                unbuilt_geometry(
                    EntityId::Edge(edge),
                    "a boundary edge of a planar support beside a requested edge's strip has no \
                     finite certified box",
                )
            };
            let (lo_m, hi_m) = reach(m).ok_or_else(unread).map_err(|e| screen.stopped(e))?;
            let (lo_d, hi_d) = reach(d.get())
                .ok_or_else(unread)
                .map_err(|e| screen.stopped(e))?;
            let margin = (lo_m - across)
                .max(-hi_m)
                .max(lo_d - high_d)
                .max(low_d - hi_d);
            // The claim's room is the first term's, `lo_m`: the strip's
            // near side from the edge, against the setback `across`. Under
            // `size · (lo_m − escalate) / across` that term decides positive
            // ([`super::battery::ClearanceClaim::share`]); the other three
            // may still refuse there, so the bound is a candidate the blend
            // door tries just under before stating it.
            let claim = super::battery::ClearanceClaim {
                size: size.map(certified_lo),
                setback: certified_hi(across),
                room: certified_lo(lo_m),
                room_kind: super::Room::ToAnotherEdge,
            };
            screen.meter(
                face_clearance_margin(face, margin, margin + across, Some(claim), false, band),
                claim.share(band),
            )?;
        }
    }
    Ok(())
}

/// **Each support's boundary against that support's trim**, for one
/// closed rim: on every host and mate face, each edge of its outer cycle
/// and of its rings ([`ring_pieces`]) the carve does not replace, over
/// its own stored window. The carve excises the strip between the rim
/// and the trim, so every other boundary edge must lie wholly outside
/// it: on the trim's far side from the rim, or beyond the rim's own
/// level (a part of the face the strip does not reach), or past the
/// strip's window along its spine. Side and reach are read through a
/// LEVEL function of the support ([`StripLevel`]): a torus band's
/// latitudes (the distance from the trim's centre on a PLANE, the height
/// along the axis on a cylinder, cone or sphere, the place on the tube's
/// circle on a torus), a plane–plane band's
/// distance across its edge ([`strip_frame`]).
///
/// A rim on one support pair reads one level per face, over the whole
/// turn, since its links' strips make one band. A MIXED rim
/// ([`MixedRim`]) reads each link's level on each of its supports, within
/// that link's window: a straight link's slab between its end normals,
/// an arc's the union of its pieces' wedges, each under a half turn
/// ([`StripLevel::of`]).
///
/// Not metered, because the carve replaces them: the rim's arcs, and
/// the one seam or meridian each support's OUTER cycle drops into every
/// rim vertex (the incidence [`resolve_rim`]'s routes admit), which the
/// carve splits at the trim. A ring edge is replaced only as a rim arc,
/// so a ring pinched to the rim at a vertex is metered there. A line or circle edge is read exactly
/// ([`piece_distance`], [`piece_along`]); any other carrier through
/// [`boxed_reach`], a certified bound (an ellipse arc's box over its
/// window, a spiric oval's over its period, a NURBS curve's control
/// hull) whose refusal says it is a bound; a ring's edges are lines and
/// circles ([`ring_pieces`]). An edge with no certified carrier refuses.
/// Each cycle refuses at its least margin ([`worse`]).
///
/// An edge that is itself requested in the same call is read where its
/// own carve leaves this face's boundary — at its trim on this face
/// ([`metered_piece`]): another requested rim's ring is read at its
/// trim circle.
///
/// Its own function, and so a compound bound of its own in this file:
/// it is the edge-blend seam's ring carry-through pass split by arm,
/// reading brackets only where [`ring_clearance`] and the piece meters
/// already do, plus two selections: which side of the trim the rim lies
/// on, definite by a setback (DL5(b), as [`ArcReads::arc_misses`]'
/// selection), and whether an arc's pieces each sweep under a half turn,
/// read only to narrow (an uncertain read takes the whole circle).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn support_boundary_clearance<T: Decide + Bounds>(
    body: &Body<T>,
    rim: &RimPlan<'_, T>,
    opens: &[AdmittedOpen<'_, T>],
    rims: &[RimPlan<'_, T>],
    band: Band,
) -> Result<(), BlendError> {
    let arcs: Vec<EdgeKey> = rim.chain.links().map(|l| l.edge()).collect();
    let rim_vertices: Vec<VertexKey> = rim
        .chain
        .links()
        .flat_map(|l| [l.start(), l.end()])
        .collect();
    let drops_into_rim = |edge: EdgeKey| rim_vertices.iter().any(|&v| edge_touches(body, edge, v));
    let convexity = rim.chain.first().convexity;
    let per_link = matches!(rim.shape, RimShape::Mixed(_));
    let sides = rim
        .chain
        .links()
        .zip(rim.hosts.iter())
        .chain(rim.chain.links().zip(rim.mates.iter()));
    let mut seen: Vec<(EdgeKey, FaceKey)> = Vec::with_capacity(2 * rim.hosts.len());
    for (l, &face) in sides {
        // One read per face of a rim on one pair; per link of a mixed rim.
        let key = (if per_link { l.edge() } else { arcs[0] }, face);
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let level = StripLevel::of(body, l, face, per_link)?;
        let replaced =
            |edge: EdgeKey, outer: bool| arcs.contains(&edge) || outer && drops_into_rim(edge);
        let read = (opens, rims);
        if per_link {
            level_clearance(body, &level, face, replaced, read, convexity, band)?;
        } else {
            let fd = body
                .get_face(face)
                .ok_or_else(|| unresolved(EntityId::Face(face), "a rim's support"))?;
            let mut cycles = vec![(outer_pieces(body, face, read)?, true)];
            for &ring in &fd.rings {
                cycles.push((ring_pieces(body, ring, face, opens, rims)?, false));
            }
            cycles_clearance(face, &level, cycles, replaced, convexity, band)?;
        }
    }
    Ok(())
}

/// **One support's outer cycle as the pieces the clearance meters**
/// ([`metered_piece`]).
fn outer_pieces<'b, T: Decide>(
    body: &'b Body<T>,
    face: FaceKey,
    (opens, rims): (&[AdmittedOpen<'_, T>], &[RimPlan<'_, T>]),
) -> Result<Vec<RingPiece<'b, T>>, BlendError> {
    let outer = face_cycle(body, face).ok_or_else(|| {
        unwalked(
            EntityId::Face(face),
            "a band's support has no outer cycle that walks",
        )
    })?;
    let mut pieces = Vec::with_capacity(outer.len());
    for he in outer {
        let edge = body
            .get_half_edge(he)
            .ok_or_else(|| unresolved(EntityId::HalfEdge(he), "a band support's boundary"))?
            .edge;
        let (carrier, window) = metered_piece(body, edge, face, opens, rims)?;
        pieces.push((edge, carrier, window));
    }
    Ok(pieces)
}

/// **One support's every cycle against one link's strip on it, within
/// that link's window** ([`StripLevel`]): the outer cycle and each ring,
/// a ring's ellipse, spiric or NURBS edge read through its certified
/// box as the outer cycle's is. `replaced` names the edges the carve
/// replaces (with whether the cycle is the outer one), which are not
/// metered. A mixed rim's link and an open torus link are read so. A
/// ring that another rim of the call carries is read at that rim's
/// trim, a whole circle for a ladder's ring, clipped to the window as
/// any circle piece is ([`StripLevel::wedge_margin`]).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn level_clearance<T: Decide + Bounds>(
    body: &Body<T>,
    level: &StripLevel<T>,
    face: FaceKey,
    replaced: impl Fn(EdgeKey, bool) -> bool,
    (opens, rims): (&[AdmittedOpen<'_, T>], &[RimPlan<'_, T>]),
    convexity: Convexity,
    band: Band,
) -> Result<(), BlendError> {
    let fd = body
        .get_face(face)
        .ok_or_else(|| unresolved(EntityId::Face(face), "a band's support"))?;
    let mut cycles = vec![(outer_pieces(body, face, (opens, rims))?, true)];
    for &ring in &fd.rings {
        let walk = loop_walk(body, ring)
            .ok_or_else(|| unwalked(EntityId::Loop(ring), "a support face's ring"))?;
        let mut pieces = Vec::with_capacity(walk.len());
        for (_, _, edge) in walk {
            let (carrier, window) = metered_piece(body, edge, face, opens, rims)?;
            pieces.push((edge, carrier, window));
        }
        cycles.push((pieces, false));
    }
    cycles_clearance(face, level, cycles, replaced, convexity, band)
}

/// Each cycle of `face` against `level`, refusing at its least margin
/// ([`worse`]); a cycle the carve replaces whole (a hostless annulus's
/// cycle of rim arcs, outer or ring; a ladder's own ring) has nothing
/// left to meter. A touch that decides a piece's reading
/// ([`StripLevel::settle`]) is classified only once every cycle's
/// definite margin has read clear, so a refusal at depth anywhere on the
/// face wins over it.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn cycles_clearance<T: Decide + Bounds>(
    face: FaceKey,
    level: &StripLevel<T>,
    cycles: Vec<(Vec<RingPiece<'_, T>>, bool)>,
    replaced: impl Fn(EdgeKey, bool) -> bool,
    convexity: Convexity,
    band: Band,
) -> Result<(), BlendError> {
    let mut touch = None;
    for (cycle, outer) in cycles {
        let mut worst = None;
        for (edge, carrier, piece) in cycle {
            if replaced(edge, outer) {
                continue;
            }
            let (reading, bounded) = level.clearance(&carrier, piece, band).ok_or_else(|| {
                unbuilt_geometry(
                    EntityId::Edge(edge),
                    "an outer-boundary edge of a rim's support has no finite certified box",
                )
            })?;
            let definite = match reading {
                Reading::Margin(m) => Some(m),
                Reading::Touch { clear, touch: t } => {
                    touch = least(touch, t);
                    clear
                }
            };
            if let Some(m) = definite {
                worst = Some(worst.map_or((m, bounded), |w| worse(w, (m, bounded))));
            }
        }
        if let Some((margin, bounded)) = worst {
            ring_clearance(face, convexity, margin, bounded, band)?;
        }
    }
    match touch {
        Some(t) => ring_clearance(face, convexity, t, false, band),
        None => Ok(()),
    }
}

/// **An arc's window `(t0, t1)` cut into pieces each sweeping certainly
/// less than a half turn**: as many equal pieces as keep each below it,
/// so the union of the pieces' wedges about the arc's centre is the
/// arc's own angular extent. `None` where the sweep is not certainly
/// positive, or a piece not certainly under the half turn; a reader then
/// takes the whole circle. The count is read off the sweep's midpoint,
/// for selection only.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn arc_pieces<T: Decide + Bounds>(t0: T, t1: T) -> Option<Vec<(T, T)>> {
    let sweep = t1 - t0;
    let turned = sweep.ends().filter(|turned| turned.lo() > 0.0)?;
    let half_turns = 0.5 * (turned.lo() + turned.hi()) / core::f64::consts::PI;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let k = half_turns.floor().max(0.0) as usize + 1;
    let count = (0..k).fold(T::zero(), |n, _| n + T::one());
    let piece = sweep / count;
    if !(piece - T::pi()).ends().is_some_and(|x| x.hi() < 0.0) {
        return None;
    }
    let mut pieces = Vec::with_capacity(k);
    let mut ta = t0;
    for i in 0..k {
        let tb = if i + 1 == k { t1 } else { ta + piece };
        pieces.push((ta, tb));
        ta = tb;
    }
    Some(pieces)
}

/// **The wedge one piece of an arc sweeps about its circle's centre**:
/// the half-spaces through the axis ahead of the piece's start and behind
/// its end, each a point and the unit normal into the wedge, and the
/// piece's middle point.
pub(super) struct ArcWedge<T: Real> {
    pub(super) mid: Point3<T>,
    pub(super) sides: [(Point3<T>, Vec3<T>); 2],
}

/// **The wedges of an arc's pieces** ([`arc_pieces`]), in its own run,
/// whose union is the arc's angular extent. `None` for a carrier that is
/// no circle, and where the pieces do not read; a reader then takes the
/// whole circle.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub(super) fn arc_wedges<T: Decide + Bounds>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
) -> Option<Vec<ArcWedge<T>>> {
    let o = carrier.as_circle()?.frame().origin();
    let wedge = |(ta, tb): (T, T)| ArcWedge {
        mid: carrier.eval(geom::mid_param(ta, tb)),
        sides: [
            (o, carrier.deriv(ta).normalize()),
            (o, -carrier.deriv(tb).normalize()),
        ],
    };
    Some(arc_pieces(t0, t1)?.into_iter().map(wedge).collect())
}

/// **The strip one band takes off one support, as a level function**
/// ([`support_boundary_clearance`]): the function from `centre`
/// ([`Latitude`]), the trim's level and the rim's, which side of the trim
/// the rim lies on, and the strip's window along its spine, if it has one.
struct StripLevel<T: Real> {
    centre: Point3<T>,
    latitude: Latitude<T>,
    at_trim: T,
    rim_at: T,
    rim_above: bool,
    /// The window the strip lies within: a union of wedges, each the
    /// half-spaces `(origin, u)`, `(p − origin)·u ≥ 0`, it is the
    /// intersection of; empty where the strip is read whole.
    window: Vec<Vec<(Point3<T>, Vec3<T>)>>,
}

/// **What a support's latitudes are told apart by**, from
/// [`StripLevel::centre`]; each is 1-Lipschitz over the support.
#[derive(Clone, Copy)]
enum Latitude<T: Real> {
    /// The distance from the centre: a plane's.
    Radial,
    /// The height along this unit: a cylinder's, a cone's, a sphere's,
    /// and a straight strip's reach across its edge.
    Height(Vec3<T>),
    /// How far outside the strip's arc of the tube's circle: a torus's,
    /// where neither a height nor a distance tells two latitudes apart
    /// ([`TubeStrip`]).
    Tube(TubeStrip<T>),
}

/// **A strip on a torus, as the arc of the tube's circle it sweeps**, in
/// the coordinates `(x, z)` of any meridian half-plane about the tube's
/// centre: `x` off the axis, `z` along it.
///
/// The arc runs from the rim to the trim the short way round: a contact
/// or a foot is on the rim's own side of the tube
/// ([`super::arms::offset_room`]), so it turns less than a half turn.
#[derive(Clone, Copy)]
struct TubeStrip<T: Real> {
    axis: Vec3<T>,
    major: T,
    minor: T,
    /// The unit direction to the arc's middle.
    middle: [T; 2],
    /// Half the angle the arc turns through.
    half: T,
}

/// The length of a vector of the meridian half-plane.
fn length_of<T: Real>(x: T, z: T) -> T {
    (x.powi(2) + z.powi(2)).sqrt()
}

impl<T: Real> TubeStrip<T> {
    /// The arc between two points of the tube's circle.
    fn between(axis: Vec3<T>, (major, minor): (T, T), rim: [T; 2], trim: [T; 2]) -> Self {
        let sum = [rim[0] + trim[0], rim[1] + trim[1]];
        let run = length_of(trim[0] - rim[0], trim[1] - rim[1]);
        let length = length_of(sum[0], sum[1]);
        Self {
            axis,
            major,
            minor,
            middle: [sum[0] / length, sum[1] / length],
            // atan2: upper-half — half an arc from its chord and its middle, two lengths, so the
            // read lies clear of the cut
            half: run.atan2(length),
        }
    }

    /// The angle, in `[0, π]`, a direction makes with the arc's middle.
    fn away(&self, [x, z]: [T; 2]) -> T {
        let [mx, mz] = self.middle;
        // atan2: upper-half — the unsigned angle between two directions, its y a magnitude, so
        // the read lies clear of the cut
        (mx * z - mz * x).abs().atan2(mx * x + mz * z)
    }

    /// The arc's reach along a unit direction, least and most.
    fn reach(&self, u: [T; 2]) -> (T, T) {
        let away = self.away(u);
        let near = (away - self.half).max(T::zero());
        let far = (away + self.half).min(T::pi());
        (self.minor * far.cos(), self.minor * near.cos())
    }

    /// **At most how far a piece on the torus lies from the arc**, its
    /// distances from the torus's centre and its heights along the axis
    /// in `distance` and `height`, and `at` one of its points: the larger
    /// of two readings.
    ///
    /// - The piece's box in `(x, z)` clear of the arc's.
    /// - The chord from `at` to the arc's nearer end, less how far the
    ///   piece strays from `at`. On a circle about the axis, the piece's
    ///   box is a point, so this is its distance from the arc.
    ///
    /// On the torus `|p − o|² = R² + r² + 2R·x`, which reads `x` off the
    /// distance.
    fn clearance(&self, distance: (T, T), height: (T, T), (o, at): (Point3<T>, Point3<T>)) -> T {
        let off = |d: T| {
            (d.powi(2) - self.major.powi(2) - self.minor.powi(2)) / (self.major + self.major)
        };
        let x = (off(distance.0), off(distance.1));
        let (one, zero) = (T::one(), T::zero());
        let gap = |piece: (T, T), arc: (T, T)| (piece.0 - arc.1).max(arc.0 - piece.1);
        let boxed = gap(x, self.reach([one, zero])).max(gap(height, self.reach([zero, one])));
        let here = [off((at - o).norm()), (at - o).dot(self.axis)];
        let strays = |(lo, hi): (T, T), at: T| (hi - at).max(at - lo).max(zero);
        let two = one + one;
        let chord = two * self.minor * ((self.away(here) - self.half) / two).sin();
        boxed.max(chord - length_of(strays(x, here[0]), strays(height, here[1])))
    }
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: the strip
// level; its bracket reads are SELECTIONS between sound windows, ring_clearance decides
impl<T: Decide + Bounds> StripLevel<T> {
    /// The level of link `l`'s strip on `face`, windowed when `windowed`.
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn of(body: &Body<T>, l: &Link<T>, face: FaceKey, windowed: bool) -> Result<Self, BlendError> {
        let (rim_carrier, (t0, t1)) = stored_piece(body, l.edge())?;
        let (centre, latitude, at_trim, rim_at) = if l.arm.is_coaxial() {
            let ((ci, si), _) = rim_trim_circles(l.edge(), &l.blend, l.face_a == face)?;
            let Some(rim_circle) = rim_carrier.as_circle() else {
                return Err(unbuilt_geometry(
                    EntityId::Edge(l.edge()),
                    "a closed rim's arc is not a circle",
                ));
            };
            let fd = body
                .get_face(face)
                .ok_or_else(|| unresolved(EntityId::Face(face), "a rim's support"))?;
            match body.get_surface(fd.surface) {
                Ok(Surface::Plane { .. }) => (ci, Latitude::Radial, si.get(), rim_circle.radius()),
                Ok(Surface::Cylinder { .. } | Surface::Cone(_) | Surface::Sphere { .. }) => {
                    let u = rim_circle.axis();
                    (
                        ci,
                        Latitude::Height(u),
                        T::zero(),
                        (rim_circle.frame().origin() - ci).dot(u),
                    )
                }
                Ok(&Surface::Torus { frame, ring }) => {
                    let (o, axis, major) = (frame.origin(), frame.axis(), ring.major_radius());
                    let at = |centre: Point3<T>, radius| [radius - major, (centre - o).dot(axis)];
                    let rim = at(rim_circle.frame().origin(), rim_circle.radius());
                    let trim = at(ci, si.get());
                    (
                        o,
                        Latitude::Tube(TubeStrip::between(
                            axis,
                            (major, ring.minor_radius()),
                            rim,
                            trim,
                        )),
                        T::zero(),
                        length_of(rim[0] - trim[0], rim[1] - trim[1]),
                    )
                }
                Ok(_) => {
                    return Err(unbuilt_geometry(
                        EntityId::Face(face),
                        "a rim's support is not a plane, cylinder, cone, sphere or torus, \
                         whose latitudes the support-boundary meter reads",
                    ));
                }
                Err(miss) => return Err(surface_missed(face, "a rim support's surface", miss)),
            }
        } else {
            let (o, m, across) = strip_frame(body, l, face)?;
            (o, Latitude::Height(m), T::zero(), -across)
        };
        // The rim lies one setback off the trim, so this bracket read is
        // definite wherever the trim exists; it selects which end of an
        // edge's range is decided, and an indefinite read refuses.
        let rim_above = certified_lo(rim_at - at_trim) > 0.0;
        if !(rim_above || certified_hi(rim_at - at_trim) < 0.0) {
            return Err(unbuilt_geometry(
                EntityId::Edge(l.edge()),
                "a rim and its trim are not separated on their support",
            ));
        }
        let mut window = Vec::new();
        if windowed {
            match rim_carrier.as_circle() {
                Some(_) => {
                    let wedges = arc_wedges(rim_carrier, (t0, t1)).unwrap_or_default();
                    window.extend(wedges.iter().map(|w| w.sides.to_vec()));
                }
                None => {
                    let (a, b) = (rim_carrier.eval(t0), rim_carrier.eval(t1));
                    let tau = (b - a).normalize();
                    window.push(vec![(a, tau), (b, -tau)]);
                }
            }
        }
        Ok(Self {
            centre,
            latitude,
            at_trim,
            rim_at,
            rim_above,
            window,
        })
    }

    /// **A piece's reading against the strip, and whether it is a
    /// bound**: its least against any wedge of the window
    /// ([`StripLevel::wedge_margin`]), or its level margin where the strip
    /// is read whole. A wedge whose definite parts do not read clear
    /// decides the piece, whatever a touch in another reads
    /// ([`StripLevel::settle`]). `None` where the piece has no finite
    /// reading.
    fn clearance(
        &self,
        carrier: &Curve3<T>,
        piece: (T, T),
        band: Band,
    ) -> Option<(Reading<T>, bool)> {
        let (base, bounded) = self.level_margin(carrier, piece)?;
        let (mut definite, mut touch) = (None, None);
        for wedge in &self.window {
            match self.wedge_margin(wedge, carrier, piece, base, band) {
                Reading::Margin(m) => definite = least(definite, m),
                Reading::Touch { clear, touch: t } => {
                    definite = clear.map_or(definite, |c| least(definite, c));
                    touch = least(touch, t);
                }
            }
        }
        let reading = Self::settle(definite, touch, band).unwrap_or(Reading::Margin(base));
        Some((reading, bounded))
    }

    /// A piece's clearance of the level band alone — the most it lies on
    /// the trim's far side or beyond the rim's level — and whether it is
    /// a bound.
    fn level_margin(&self, carrier: &Curve3<T>, piece: (T, T)) -> Option<(T, bool)> {
        let range = |u: Option<Vec3<T>>| match carrier {
            Curve3::Line(_) | Curve3::Circle(..) => match u {
                None => piece_distance(carrier, piece, self.centre),
                Some(u) => piece_along(carrier, piece, self.centre, u),
            }
            .map(|r| (r, false)),
            Curve3::Ellipse(..)
            | Curve3::Spiric { .. }
            | Curve3::Nurbs(_)
            | Curve3::Periodic(_) => {
                let ends = (carrier.eval(piece.0), carrier.eval(piece.1));
                boxed_reach(carrier, piece, ends, self.centre, u).map(|r| (r, true))
            }
        };
        let ((low, high), bounded) = match self.latitude {
            Latitude::Radial => range(None)?,
            Latitude::Height(u) => range(Some(u))?,
            Latitude::Tube(tube) => {
                let ((distance, _), (height, _)) = (range(None)?, range(Some(tube.axis))?);
                let at = carrier.eval(geom::mid_param(piece.0, piece.1));
                // A bound but on a circle about the axis, which it reads
                // exactly; the refusal says the weaker of the two.
                return Some((tube.clearance(distance, height, (self.centre, at)), true));
            }
        };
        let (trim_side, far_side) = if self.rim_above {
            (self.at_trim - high, low - self.rim_at)
        } else {
            (low - self.at_trim, self.rim_at - high)
        };
        Some((trim_side.max(far_side), bounded))
    }

    /// **A piece's reading against the strip within one `wedge`.**
    /// `whole` is how far the piece lies outside one of the wedge's
    /// half-spaces, or clears the level band (`base`), read whole: every
    /// margin below is at least it, and it is the reading of a carrier
    /// that is neither a line nor a circle.
    ///
    /// A line or circle piece is clipped to the wedge
    /// ([`StripLevel::within`]). Where parts lie inside, each is
    /// connected, so one whose level range overlaps the band's meets the
    /// strip: the margin is the least of the parts' level margins. A part
    /// kept as a TOUCH decides only where every part that certainly
    /// exists reads clear and the touch does not
    /// ([`StripLevel::settle`]).
    ///
    /// Where no part lies inside, the reading is positive, the larger of
    /// two ([`StripLevel::missed`]).
    fn wedge_margin(
        &self,
        wedge: &[(Point3<T>, Vec3<T>)],
        carrier: &Curve3<T>,
        piece: (T, T),
        base: T,
        band: Band,
    ) -> Reading<T> {
        let outside = wedge.iter().fold(None::<T>, |m, &(o, u)| {
            match piece_along(carrier, piece, o, u) {
                Some((_, hi)) => Some(m.map_or(-hi, |m| m.max(-hi))),
                None => m,
            }
        });
        let whole = outside.map_or(base, |w| w.max(base));
        let Some(clipped) = Clippable::of(carrier) else {
            return Reading::Margin(whole);
        };
        let parts = Self::within(clipped, piece, wedge, band);
        if parts.is_empty() {
            return Reading::Margin(whole.max(self.missed(clipped, carrier, piece, wedge, band)));
        }
        let (mut definite, mut touch) = (None, None);
        for part in parts {
            let Some((m, _)) = self.level_margin(carrier, part.window) else {
                continue;
            };
            let m = whole.max(m);
            match part.touch {
                Some(t) if !sure(WEDGE_MARGIN, m, band) => touch = least(touch, m.max(t)),
                _ => definite = least(definite, m),
            }
        }
        Self::settle(definite, touch, band).unwrap_or(Reading::Margin(whole))
    }

    /// **The reading of a line or circle piece no part of which lies
    /// inside `wedge`** ([`StripLevel::wedge_margin`]): the larger of two
    /// readings.
    ///
    /// - The MISS: the least amount by which the piece's part inside all
    ///   but one half-space lies outside that one. It is not the
    ///   Euclidean distance to the strip and can exceed it, where the
    ///   piece grazes the strip's end edge from outside the wedge or
    ///   passes outside two half-spaces at once. On a G1 chain that is
    ///   safe: a strip's end edge is its neighbouring link's strip's
    ///   start edge, so a piece grazing it lies inside that link's wedge,
    ///   whose read meters it exactly.
    /// - The DISTANCE, a Euclidean bound that does not vanish at the
    ///   wedge's apex as the miss does. A point further than `τ` outside
    ///   one half-space lies further than `τ` from the strip in the wedge,
    ///   and one with level margin `m` at least `m` from it, the level
    ///   being 1-Lipschitz. So, with `τ₀` the strip's width, halved
    ///   [`MISSED_LAYERS`] times, and `mₖ` the level margin of the
    ///   piece's part within `τₖ` of every half-space, the piece lies
    ///   from it at least the least of `τ₀`, each `max(τₖ₊₁, mₖ)`, and
    ///   the last layer's `mₖ`. A layer with no part, or one reading
    ///   clear by its own width, ends the walk.
    fn missed(
        &self,
        clipped: Clippable<'_, T>,
        carrier: &Curve3<T>,
        piece: (T, T),
        wedge: &[(Point3<T>, Vec3<T>)],
        band: Band,
    ) -> T {
        let mut miss = None;
        for (i, &(o, u)) in wedge.iter().enumerate() {
            let others: Vec<_> = (wedge.iter().enumerate())
                .filter_map(|(j, &h)| (j != i).then_some(h))
                .collect();
            for part in Self::within(clipped, piece, &others, band) {
                if let Some((_, hi)) = piece_along(carrier, part.window, o, u) {
                    miss = least(miss, -hi);
                }
            }
        }
        let mut width = (self.rim_at - self.at_trim).abs();
        let mut distance = width;
        for layer in 1..=MISSED_LAYERS {
            let widened: Vec<_> = wedge.iter().map(|&(o, u)| (o - u * width, u)).collect();
            let Some(near) = Self::within(clipped, piece, &widened, band)
                .into_iter()
                .filter_map(|part| self.level_margin(carrier, part.window))
                .fold(None, |a, (m, _)| least(a, m))
            else {
                break;
            };
            let half = width / (T::one() + T::one());
            if layer == MISSED_LAYERS {
                distance = distance.min(near);
            } else {
                distance = distance.min(near.max(half));
            }
            // A narrower layer is a subset, its level no lower.
            if certified_lo(near - width) >= 0.0 {
                break;
            }
            width = half;
        }
        miss.map_or(distance, |m| m.max(distance))
    }

    /// **The reading of a piece's least `definite` margin and least
    /// `touch` clearance**: the definite margin where it does not read
    /// clear — a refusal at its depth, or its own escalation, wins over
    /// a touch's — and the touch where it does or there is none. `None`
    /// where there is neither.
    fn settle(definite: Option<T>, touch: Option<T>, band: Band) -> Option<Reading<T>> {
        match (definite, touch) {
            (Some(d), Some(t)) if sure(SETTLE_DEFINITE, d, band) => Some(Reading::Touch {
                clear: Some(d),
                touch: t,
            }),
            (None, Some(t)) => Some(Reading::Touch {
                clear: None,
                touch: t,
            }),
            (Some(d), _) => Some(Reading::Margin(d)),
            (None, None) => None,
        }
    }

    /// **The parts of a line or circle piece inside every half-space
    /// `(p − o)·u ≥ 0` of `wedge`**, as windows on its carrier, each a
    /// connected part. A line's crossing clips where its sign along `u`
    /// is decided; a line along the boundary within its enclosure is read
    /// at its window's ends. A circle's is [`StripLevel::arc_within`]'s.
    /// The parts hold every point of the piece inside the wedge, but for
    /// what an `f64` circle's clip angle can drop there.
    ///
    /// A part certainly short of a half-space's edge by more than the
    /// band — a window empty by more than it, its width times the
    /// carrier's speed, or a line along the edge reaching no nearer — is
    /// dropped ([`StripLevel::graze`]). One that may fall short by less
    /// is a TOUCH: kept, its ends in order, with how far it may fall
    /// short as its clearance there. These selections are bracket reads;
    /// [`StripLevel::settle`] decides which reading a touch is.
    fn within(
        carrier: Clippable<'_, T>,
        piece: (T, T),
        wedge: &[(Point3<T>, Vec3<T>)],
        band: Band,
    ) -> Vec<Clip<T>> {
        let speed = carrier.speed();
        let mut windows = vec![Clip {
            window: (piece.0.min(piece.1), piece.0.max(piece.1)),
            touch: None,
        }];
        for &(o, u) in wedge {
            windows = match carrier {
                Clippable::Line(line) => {
                    let (a, b) = ((line.origin - o).dot(u), line.dir.get().dot(u));
                    windows
                        .into_iter()
                        .filter_map(|clip| {
                            let (lo, hi) = clip.window;
                            if certified_lo(b) > 0.0 {
                                Some(Clip {
                                    window: (lo.max(-a / b), hi),
                                    ..clip
                                })
                            } else if certified_hi(b) < 0.0 {
                                Some(Clip {
                                    window: (lo, hi.min(-a / b)),
                                    ..clip
                                })
                            } else {
                                Self::graze(clip, (a + b * lo).max(a + b * hi), band)
                            }
                        })
                        .collect()
                }
                Clippable::Circle(c) => Self::arc_within(c, windows, (o, u), band),
            };
            windows = windows
                .into_iter()
                .filter_map(|clip| {
                    let (lo, hi) = clip.window;
                    let width = (hi - lo) * speed;
                    if certified_lo(width) >= 0.0 {
                        return Some(clip);
                    }
                    let ordered = Clip {
                        window: (lo.min(hi), lo.max(hi)),
                        ..clip
                    };
                    Self::graze(ordered, width, band)
                })
                .collect();
        }
        windows
    }

    /// **`clip` where it reaches `into` a half-space** (a window's width,
    /// or how far a line along the edge reaches past it): kept as it is
    /// where that is certainly not negative, dropped where it is
    /// certainly negative by more than the band, and otherwise a TOUCH
    /// whose clearance is `−into`.
    fn graze(clip: Clip<T>, into: T, band: Band) -> Option<Clip<T>> {
        if certified_lo(into) >= 0.0 {
            Some(clip)
        } else if sure(GRAZE_CLEAR, -into, band) {
            None
        } else {
            Some(Clip {
                touch: least(clip.touch, -into),
                ..clip
            })
        }
    }

    /// **A circle's windows clipped to the half-plane `(p − o)·u ≥ 0`**: on
    /// the circle `(p − o)·u = k + A·cos(θ − φ)`, `k` the centre's height
    /// and `A` the radius times `u`'s length in the circle's plane, so the
    /// inside is the arc `φ ± acos(−k/A)`, intersected with each window at
    /// every whole turn that may meet it.
    ///
    /// A circle that may lie wholly inside (`k ≥ A` not certainly false)
    /// keeps its windows, as does a piece already clipped away.
    /// Otherwise `k + A`, how far the circle reaches into the half-plane,
    /// is read against the band ([`sure`]): certainly short of the edge by
    /// more than it, every window is dropped. Within it, where `−k/A`
    /// nears `1` and the clip angle is ill-conditioned, the arc is a
    /// TOUCH ([`StripLevel::within`]), kept as its enclosure gives it,
    /// with `−(k + A)` as its clearance. `acos` reads the ratio clamped to
    /// `[−1, 1]`. At `Interval` its enclosure holds the true angle; at
    /// `f64` a ratio rounded within an ulp of `±1` moves the angle by up
    /// to `√(2·ulp)`, so an arc of length about `r·√(2·ulp)` at an end
    /// can be dropped. The turns tried are read off the brackets'
    /// midpoints, a selection only: a turn that meets no window is
    /// dropped as empty by [`StripLevel::within`].
    #[expect(
        clippy::disallowed_methods,
        reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
    )]
    fn arc_within(
        c: &geom::Circle<T>,
        windows: Vec<Clip<T>>,
        (o, u): (Point3<T>, Vec3<T>),
        band: Band,
    ) -> Vec<Clip<T>> {
        let plane = u - c.axis() * u.dot(c.axis());
        let reach = c.radius() * plane.norm();
        let k = (c.frame().origin() - o).dot(u);
        if windows.is_empty() || !(k - reach).ends().is_some_and(|x| x.hi() < 0.0) {
            return windows;
        }
        let into = k + reach;
        if sure(ARC_CLEAR, -into, band) {
            return Vec::new();
        }
        let touch = (!sure(ARC_INTO, into, band)).then_some(-into);
        let alpha = (-k / reach).max(-T::one()).min(T::one()).acos();
        let mid = |x: T| x.middle().unwrap_or(f64::NAN);
        // period: owed — should read its carrier's or chart's period; filed in
        // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
        let turns = |x: f64| x / core::f64::consts::TAU;
        let mut clipped = Vec::with_capacity(2 * windows.len());
        for clip in windows {
            let (lo, hi) = clip.window;
            let phi = c.frame().azimuth(c.frame().origin() + plane).near(lo);
            let (c0, c1) = (phi - alpha, phi + alpha);
            #[allow(clippy::cast_possible_truncation)]
            let (first, last) = (
                turns(mid(lo) - mid(c1)).floor() as i64,
                turns(mid(hi) - mid(c0)).ceil() as i64,
            );
            for n in first..=last {
                let whole = (0..n.unsigned_abs()).fold(T::zero(), |a, _| a + T::tau());
                let turn = if n < 0 { -whole } else { whole };
                clipped.push(Clip {
                    window: (lo.max(c0 + turn), hi.min(c1 + turn)),
                    touch: touch.map_or(clip.touch, |t| least(clip.touch, t)),
                });
            }
        }
        clipped
    }
}

/// **A piece's reading against a strip** ([`StripLevel::clearance`]).
#[derive(Clone, Copy, Debug)]
enum Reading<T> {
    /// The margin the parts that certainly exist decide, or the piece
    /// read whole.
    Margin(T),
    /// A TOUCH decides ([`StripLevel::within`]): every part that
    /// certainly exists reads clear, by `clear` (`None` where there is
    /// none), and the touch does not. `touch` is its clearance: the
    /// larger of its level margin and how far it may fall short of the
    /// edge it grazes, so a trimline-to-feature clearance in band.
    Touch { clear: Option<T>, touch: T },
}

/// **A part of a piece inside a wedge** ([`StripLevel::within`]): a
/// window on its carrier and, for a TOUCH, how far it may fall short of
/// the half-space edge it grazes.
#[derive(Clone, Copy)]
struct Clip<T> {
    window: (T, T),
    touch: Option<T>,
}

/// **A carrier [`StripLevel::within`] clips**: a line or a circle.
#[derive(Clone, Copy)]
enum Clippable<'a, T: Real> {
    Line(&'a geom::Line<T>),
    Circle(&'a geom::Circle<T>),
}

impl<'a, T: Real> Clippable<'a, T> {
    fn of(carrier: &'a Curve3<T>) -> Option<Self> {
        match carrier {
            Curve3::Line(line) => Some(Self::Line(line)),
            Curve3::Circle(c) => Some(Self::Circle(c)),
            Curve3::Ellipse(..)
            | Curve3::Spiric { .. }
            | Curve3::Nurbs(_)
            | Curve3::Periodic(_) => None,
        }
    }

    /// Length per unit of parameter.
    fn speed(self) -> T {
        match self {
            Self::Line(line) => line.dir.get().norm(),
            Self::Circle(c) => c.radius(),
        }
    }
}

/// How many layers about a wedge [`StripLevel::missed`] reads, each
/// half the width of the last: the last is `2⁻⁷` of the strip's width,
/// so a piece passing the wedge closer than that reads its level there.
// work-bound: cap — the margin stands looser, and a piece not shown clear is refused
const MISSED_LAYERS: u32 = 8;

/// The lesser of `a`, where there is one, and `m`.
fn least<T: Real>(a: Option<T>, m: T) -> Option<T> {
    Some(a.map_or(m, |a| a.min(m)))
}

/// A boundary piece built here rather than read off the body: a carrier
/// and its window, as [`stored_piece`] reads them.
type OwnedPiece<T> = (Curve3<T>, (T, T));

/// **Where an outer-boundary edge requested in the same call bounds
/// `face` once its own carve has run**: its trim on that face, as a
/// piece the support-boundary meter reads in place of the stored one;
/// `None` for an edge no chain of the call requests.
///
/// - An OPEN link reads its trimline over the stored window projected
///   onto it. On a ruled band that segment IS the trim: both run cap
///   to cap, between planes perpendicular to them. On a planar band it
///   is never the deciding read: a planar link can bound a rim's
///   support only as an edge of a LADDER host's outer cycle or rings
///   (walking an annulus host's cycle from one reaches its seam foot,
///   which no open chain admits), and there arm (a) has already read the
///   same trimline, unbounded, against the rim's widened ring — a margin
///   `dist(c, line) − R` no larger than any segment's.
/// - A ladder or annulus rim's arc, or an open torus link's, reads its WHOLE trim
///   circle on `face`,
///   in the closed forms every circle takes here. The whole circle
///   contains the part of it that bounds `face`, so the read bounds
///   that part's whatever the circle's frame. It decides where predicate
///   2's screen misses the closest approach: two rims on one support with
///   no vertex on a common azimuth there, as a cap's outer rim and an
///   off-centre hole's
///   (`band_rims_sharing_a_face::an_off_centre_holes_rim_is_read_at_its_trim`).
///   On a wall between two rims a seam joins a vertex of each, so the
///   screen has a station on both at the closest approach.
/// - A MIXED rim's link reads its own trim on `face` between its feet,
///   as its carve mints it ([`junction::mixed_trims`]); a straight link's over
///   the stored window projected onto it. A corner arc's whole trim
///   circle runs on through the neighbouring links' strips, where the
///   link cuts nothing, and would refuse a ladder rim's hole beside the
///   corner that clears the band.
fn co_requested_trim<T: Decide>(
    body: &Body<T>,
    edge: EdgeKey,
    face: FaceKey,
    stored: &Curve3<T>,
    (ta, tb): (T, T),
    opens: &[AdmittedOpen<'_, T>],
    rims: &[RimPlan<'_, T>],
) -> Result<Option<OwnedPiece<T>>, BlendError> {
    let projected = |line: geom::Line<T>| {
        let window = (line.param(stored.eval(ta)), line.param(stored.eval(tb)));
        (Curve3::Line(line), window)
    };
    // Each requested link with the host its own trims are read from:
    // a mixed rim's link alone has one.
    let mixed_host = |r: &RimPlan<'_, T>| matches!(r.shape, RimShape::Mixed(_)).then(|| r.host0());
    let Some((l, host)) = opens
        .iter()
        .map(|o| (o.link(), None))
        .chain(
            rims.iter()
                .flat_map(|r| r.chain.links().map(move |l| (l, mixed_host(r)))),
        )
        .find(|(l, _)| l.edge() == edge)
    else {
        return Ok(None);
    };
    let (trim, _) = l
        .trim_on(face)
        .ok_or_else(|| not_a_support(EntityId::Edge(edge)))?;
    if let Some(host) = host {
        let (on_host, on_mate) = junction::mixed_trims(body, l, host)?;
        return Ok(Some(
            match (if face == host { on_host } else { on_mate }).curve {
                junction::TrimCurve::Line(line) => projected(line),
                junction::TrimCurve::Arc(c, window) => (c, window),
            },
        ));
    }
    // A straight link reads its trimline over the stored window
    // projected onto it; an arc, its whole trim circle.
    Ok(Some(match trim {
        Curve3::Line(line) => projected(*line),
        _ => (trim.clone(), (T::zero(), T::tau())),
    }))
}

/// **An open link's trimline on its support `face`**, as its line.
/// Every open band's trims are lines
/// (`arms::plane_plane_blend` and the ruled arms mint them so), and
/// one that is not refuses here rather than being read as one.
pub(super) fn open_trimline<T: Real, B: Banded<T>, S: super::chain::LinkSite>(
    l: &Link<T, B, S>,
    face: FaceKey,
) -> Result<geom::Line<T>, BlendError> {
    match l.trim_record(face).map(|trim| trim.curve) {
        Some(TrimShape::Line(line)) => Ok(line),
        Some(_) => Err(unbuilt_geometry(
            l.meet().entity(),
            "an open link's trimline is not a line",
        )),
        None => Err(not_a_support(l.meet().entity())),
    }
}

/// A boundary edge read on a face it does not bound — a body whose
/// loops disagree with its edges, not a frontier.
fn not_a_support(at: EntityId) -> BlendError {
    disagrees(
        at,
        "an outer-boundary edge of a face does not have that face as a support",
    )
}

/// **A certified range of the latitude function over one piece whose
/// carrier has no windowed closed form here** — an ellipse, a spiric
/// oval or a NURBS curve: `(low, high)` bounding the distance from `c`
/// (`u` absent) or the height `(p − c)·u` along the unit `u`, for every
/// point `p` of `carrier` over `window`, whose ends are `ends`.
///
/// Read off the piece's cover ([`Curve3::cover_over`], hulled with its
/// ends): its distance range from `c`, or its support either way along
/// `u`. An ellipse arc's is its own over the window, a spiric oval's its
/// whole period's, a NURBS curve's its control hull's. Every range here
/// is a BOUND, not the piece's own. `None` for a carrier or an end with
/// no cover.
fn boxed_reach<T: geom_core::spline::SpanLocate>(
    carrier: &Curve3<T>,
    (ta, tb): (T, T),
    (end0, end1): (Point3<T>, Point3<T>),
    c: Point3<T>,
    u: Option<Vec3<T>>,
) -> Option<(T, T)> {
    let ends = Cover::points(vec![end0, end1])?;
    let cover = carrier
        .cover_over(ParamWindow::new(ta, tb))
        .ok()?
        .hull(ends);
    Some(match u {
        None => cover.distance_range(&Site::Point(c)),
        Some(u) => cover.range_along(c, u),
    })
}

// ------------------------------------------------------------------
// The description pass's vocabulary: what every phase — the two open
// bands in `open/` and the two rim phases below — records for
// `attach_contact`.
// ------------------------------------------------------------------

/// A recorded new edge awaiting its intrinsic description.
#[derive(Clone)]
pub(super) enum ContactCarrier<T: Real> {
    /// A straight trimline where the band meets its support
    /// TANGENTIALLY — the rolling ball's contact line, as the band's
    /// arm stored it (`open_trimline`): its direction is the band's
    /// axis, which the edge's two vertices only re-read to their own
    /// width.
    TrimLine(geom::Line<T>),
    /// A straight edge where two surfaces meet TRANSVERSALLY: every
    /// edge a chamfer mints, since a strip meets its supports and its
    /// corner patches at a definite angle, and two planes crossing at
    /// an angle intersect exactly in the line between the endpoints;
    /// and a line contact's trim across a plane wall that runs on past
    /// the band's end, where the stopping piece's cap crosses it.
    Chord,
    /// A corner arc about the corner ball's centre (sweep < π).
    CornerArc { center: Point3<T>, radius: T },
    /// A cylinder band's cut-off at a plane end face: the arc of that
    /// plane's section of the band — the circle or the ellipse the
    /// plan placed about the spine's crossing, run forward from one
    /// foot to the other (sweep < π) — where the band meets the cap
    /// TRANSVERSALLY, so it is described as the plain intersection
    /// locus, never a tangent one.
    Transverse(Curve3<T>),
    /// A line contact's trim across a cylinder wall that runs on past
    /// the band's end: the end plane's section of that wall, the arc
    /// between the trim's two feet that passes `via`, the touch where
    /// the line ends. Each foot stands less than a half turn from the
    /// touch, so `via` names the arc whatever its sweep: past a half
    /// turn where the ball is large against the wall's radius.
    /// Described as the plain intersection locus, as a
    /// [`Self::Transverse`] is.
    TransverseVia(Curve3<T>, Point3<T>),
    /// An exact stored arc (the rim trim circles — π-safe).
    Exact(Curve3<T>, T, T),
    /// An exact stored arc where the band meets its support
    /// TRANSVERSALLY: a chamfer frustum's trim circles, described as the
    /// plain intersection locus, as a [`Self::Chord`] is.
    Crossing(Curve3<T>, T, T),
    /// A turn's seam about a circular rim, its carrier over `[0, 1]`: the plain intersection locus, as a [`Self::Crossing`] is,
    /// which may run either way along its edge.
    Seam {
        /// The carrier.
        curve: Curve3<T>,
        /// The turn's vertex, which its refusal names.
        turn: VertexKey,
    },
    /// A torus band's SLIT: a double-traversed minor-circle arc
    /// described as the SEAM image of the band's own
    /// surface (sweep < π; the donut's representation).
    SeamArc { center: Point3<T>, radius: T },
    /// A frustum band's SLIT: a double-traversed generator, the segment
    /// between its two feet, described as the SEAM image of the band's
    /// own surface.
    SeamLine,
    /// A mixed rim's SECTION: the rolling ball's circle where two links'
    /// bands meet (sweep < π) — in exact arithmetic a row of both bands'
    /// charts, a cylinder's transverse circle and a torus's meridian.
    /// Computed, it is that only to rounding: its centre is one link's
    /// spine point, which predicate 4's band reading found within the band
    /// of the other's, and its frame is built from computed directions.
    /// So it is described as the two charts' shared row
    /// ([`geom_brep::analytic_shared_row`]), whose admission decides within
    /// the band whether the carrier is that row, and never as a tangency to
    /// be witnessed, which the meeting of both bands with the cap at its
    /// end puts out of any witness's reach.
    Section(BallSection<T>),
    /// A mixed chamfer chain's SECTION: the generator between the two
    /// feet where a strip and a frustum meet, in exact arithmetic a row
    /// of both bands' charts (the strip's plane, the cone's generator,
    /// along which the plane is the cone's tangent plane). Its carrier is
    /// the chord between the feet and it is described as the two charts'
    /// shared row, as a ball's section is.
    Generator,
}

/// The third element is the REQUESTED link the contact edge belongs
/// to — the site a refusal at the description pass names, since the
/// contact edge's own key is one no caller holds.
pub(super) type Described<T> = Vec<(EdgeKey, ContactCarrier<T>, LinkAt)>;

// ------------------------------------------------------------------
// The rim phase: one torus band per closed chain, in place.
// ------------------------------------------------------------------

/// The parameter at which a support's seam meridian meets `target`. A
/// representation pick, not a classification (the battery's
/// junction-end pick precedent): [`geom::Curve3::param_near`] about the
/// stored window's middle — a circle carrier's angle within half a turn
/// of it, a line carrier's the projection on its own direction — and a
/// parameter outside the stored span refuses typed rather than cutting
/// blind. `rim` names the requested edge the refusal carries.
///
/// The answer is a function of the point and the carrier alone: the
/// anchor enters only through the whole number of turns, never the
/// angle's bits, so two windows of one edge (carving one rim splits the
/// shared meridian and hands the next rim a narrower one) read a
/// crossing alike, and one-call composition agrees bitwise with
/// sequential composition
/// (`blend2_r2_probes::r2_p1_zone_pair_equality_off_the_fixture_radius`,
/// `…::r2_p2_lantern_triple_equality_off_the_fixture_radius`,
/// `verbs_arms1_r1_probes::both_zone_rims_in_one_call_match_the_sequential_composition`).
///
/// **The period guard.** A window under a period holds at most one copy
/// of a point, and the copy within half a turn of its middle is that
/// one. A window of a whole turn or more holds two, the answer aliases
/// by a turn inside the span, and nothing downstream could see it, so
/// it refuses typed.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
pub(super) fn seam_split_param<T: Decide + Bounds>(
    body: &Body<T>,
    seam: EdgeKey,
    rim: EdgeKey,
    target: Point3<T>,
) -> Result<T, BlendError> {
    split_param_in_span(body, seam, target)?.ok_or_else(|| {
        unbuilt_chain(
            rim,
            "a trimline does not cross the support edge it splits inside that edge's span",
        )
    })
}

/// **[`seam_split_param`]'s read, with its span test as the answer**:
/// the parameter at which `seam` would split at `target`, or `None`
/// when that parameter is not strictly inside the stored span — which
/// a plan reads as a fact about where a foot lands, in its own words,
/// rather than as the split's refusal.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when the edge does not resolve, or it
/// is a null edge;
/// [`BlendError::UnsupportedGeometry`] when its carrier has no
/// closed-form parameter, or a periodic window not under one period.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
pub(super) fn split_param_in_span<T: Decide + Bounds>(
    body: &Body<T>,
    seam: EdgeKey,
    target: Point3<T>,
) -> Result<Option<T>, BlendError> {
    let sc = certified_curve(body, seam)?;
    let (st0, st1) = sc.params();
    // THE PERIOD GUARD (function docs). The stored window's turn is the
    // edge's ([`geom_brep::SpanTurn`]), decided at its mint's band: a
    // window short of a turn proceeds, and a whole turn refuses typed
    // rather than cutting blind.
    //
    // A period is a CIRCLE's or an ELLIPSE's: a line carrier (a plane
    // end face's straight rim) has no branch to alias by, and its window
    // is a length that may exceed 2π without meaning anything.
    let periodic = matches!(sc.carrier(), Curve3::Circle(..) | Curve3::Ellipse(..));
    if periodic {
        let Some(turn) = sc.turn().copied() else {
            unreachable!("check 2 mints a turn for every circle and ellipse")
        };
        match turn.turn() {
            Within::Short => {}
            Within::Whole => {
                return Err(unbuilt_geometry(
                    EntityId::Edge(seam),
                    "a split edge's stored window is not under one period",
                ));
            }
        }
    }
    let t = sc
        .carrier()
        .param_near(target, geom::mid_param(st0, st1))
        .ok_or_else(|| {
            unbuilt_geometry(
                EntityId::Edge(seam),
                "a split edge's carrier has no closed-form parameter of a point on it",
            )
        })?;
    // The window test is the representation pick's other half, and it
    // stays a BOUNDS-lane read rather than a `decide` row (the
    // battery's junction-end pick precedent): a parameter whose whole
    // enclosure is not strictly inside the stored span refuses typed
    // rather than cutting blind. A box astride the window's antipode,
    // which `param_near` names whole on one copy, reads outside on that
    // copy and so refuses: the test never answers inside for a parameter
    // it holds a turn away, and the window is under one period (above).
    let inside = certified_lo(t - st0) > 0.0 && certified_lo(st1 - t) > 0.0;
    Ok(inside.then_some(t))
}

/// The two pieces a band's split leaves on a source edge, with the
/// source key they are both fragments of.
pub(super) struct SplitFragments {
    /// The piece still touching the vertex the split was taken beside:
    /// a cap rim's dying remnant, a ladder meridian's UPPER remnant.
    pub(super) near: EdgeKey,
    /// The other piece, recorded as a fragment of `source`.
    pub(super) far: EdgeKey,
    /// The ORIGINAL source edge both pieces are fragments of — the key
    /// the caller handed in, not the key that was split.
    pub(super) source: EdgeKey,
    /// The split's new vertex.
    pub(super) vertex: VertexKey,
}

/// **The source a caller already knows its split must recover** — a
/// junction's or an annulus crossing's plan key, resolved against the
/// body the caller handed in, where the split runs on the edge read live
/// off the vertex — and the chain a disagreement refuses.
pub(super) struct ExpectedSource {
    pub(super) source: EdgeKey,
    pub(super) chain: EdgeKey,
}

/// **An annulus crossing's seam on one side of the rim**, read live off
/// its vertex: the one edge off the `chain` that bounds a face of that
/// side's `supports`. An earlier band of the call may have cut the seam
/// from its other end; what is left of it still meets this vertex.
fn crossing_seam<T: Decide>(
    body: &Body<T>,
    vertex: VertexKey,
    chain: &[EdgeKey],
    supports: &[FaceKey],
) -> Result<EdgeKey, BlendError> {
    let orbit = fan_at(body.edges_of_vertex(vertex))
        .ok_or_else(|| unwalked(EntityId::Vertex(vertex), "a rim vertex's edge orbit"))?;
    let mut seams = Vec::with_capacity(1);
    for edge in orbit.into_iter().filter(|e| !chain.contains(e)) {
        if faces_of(body, edge)?.iter().any(|f| supports.contains(f)) {
            seams.push(edge);
        }
    }
    let [seam] = seams[..] else {
        return Err(invariant_broken(
            EntityId::Vertex(vertex),
            "an annulus rim's vertex carries other than one seam on one side of the rim",
        ));
    };
    Ok(seam)
}

/// **Split a source edge beside `vertex`, recording the far piece as a
/// fragment of the ORIGINAL source** — the one home of the band
/// surgery's split provenance, for the ruled band's cap rims, the
/// ladder rim phase's meridians and the annulus rim phase's seams
/// alike.
///
/// **The edge may already be a fragment.** Two creases on one cap share
/// the rim between them (the rod's two creases share the flat's chord),
/// so the second carve splits a piece the first one left — a key that
/// is either the SOURCE's or a fresh one, and in either case already
/// carrying a `meridian_remnants` row. Provenance is read off that row:
/// the surviving piece is recorded as a fragment of the ORIGINAL
/// source and the stale fragment row is retired, so the records name
/// one piece once and name it after a key the caller can resolve.
/// Without this the second split recorded the survivor twice, which the
/// document layer's emitter refuses as "the surgery recorded one entity
/// twice".
///
/// **That arm carries no assertion, and cannot.** It is reachable by
/// construction — the ruled band takes it whenever one cap carries two
/// creases, and the annulus rim phase whenever two of one call's bands
/// share a wall and so both split its seam — so a guard that it is
/// never taken would assert away the generality the lookup exists for.
/// A caller that wants its own arm pinned pins it with a body, not
/// here; the annulus's is `blend_tworims`' twice-split seam row.
///
/// **A caller that already knows the source passes it as `expected`**,
/// and a lookup that disagrees refuses BEFORE the split, naming the
/// sequential recourse. A junction's and an annulus's do: the plan key is the
/// edge resolved against the caller's body, so a lookup that disagrees
/// recovers some other key — one this call minted, where no earlier row
/// covers the piece (which [`blend_surgery`]'s postcondition catches at
/// rest) — and every row named from it would name that key instead.
/// NOT KNOWN REACHABLE (every live piece the suite meets is an
/// earlier band's far piece, recorded against that same key); a refusal
/// rather than an `unreachable!` because its premise is what earlier
/// carves in this call recorded, not a fact this split established.
///
/// **Which piece is `near` is the split's own answer, not the caller's
/// guess.** [`Body::split_edge`] hands the parent key to the child
/// carrying `start(he_plus)`, so the piece touching `vertex` is the
/// source key when the edge's `he_plus` starts there and a FRESH key
/// when it ends there. Both orientations are ordinary revolve and
/// boolean outputs, which is why neither is read off the key and why
/// [`retire_fragment`] exists.
#[allow(clippy::too_many_arguments)] // three call sites, each the split's own inputs.
pub(super) fn split_fragment<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    vertex: VertexKey,
    t: T,
    expected: Option<ExpectedSource>,
    rec: &mut BlendNaming,
    site: &'static str,
    tol: Tol,
) -> Result<SplitFragments, BlendError> {
    let source = rec
        .meridian_remnants
        .iter()
        .find(|(piece, _)| *piece == edge)
        .map_or(edge, |(_, source)| *source);
    if let Some(ExpectedSource {
        source: want,
        chain,
    }) = expected
        && want != source
    {
        return Err(unbuilt_chain(
            chain,
            "an earlier band recorded this rim's seam under another source; blend in \
             SEQUENTIAL calls",
        ));
    }
    let created = body.split_edge(edge, t, tol).map_err(|e| op(site, e))?;
    let (near, far) = if edge_touches(body, edge, vertex) {
        (edge, created.new_edge)
    } else {
        (created.new_edge, edge)
    };
    rec.meridian_remnants.retain(|(piece, _)| *piece != edge);
    rec.meridian_remnants.push((far, source));
    rec.splits.push(super::strips::Split {
        of: source,
        at: created.vertex,
        off: near,
    });
    Ok(SplitFragments {
        near,
        far,
        source,
        vertex: created.vertex,
    })
}

/// **Record the death of a split fragment**: only a SOURCE key is a
/// retirement, because [`Retired`](super::naming::Retired) names what
/// the blend took from the body the caller handed in. A piece this
/// carve minted and then killed reaches neither the output nor the
/// source and owes a row in neither direction — and a STRUT, which is
/// not a source key either, is the same case, which is why a strut's
/// death reaches no caller of this function.
///
/// The one home of that rule for all three band carves: the ladder's
/// meridian splits, the annulus's seam splits and the ruled band's cap
/// rims.
pub(super) fn retire_fragment(rec: &mut BlendNaming, dying: EdgeKey, source: EdgeKey) {
    if dying == source {
        rec.dead.edges.push(source);
    }
}

/// **A closed rim's band, seamed at its slit**, and the slit's own
/// carrier: the link's band surface with its chart reference turned to
/// the azimuth of `foot`, the host foot the slit starts at, which lies
/// on the host trim circle `(centre, radius)`. A torus band's slit is
/// its minor circle there, a cone's or a cylinder's its generator there
/// (a plane band has no slit: [`rim_phase_annulus`]). Certification
/// demands a seam lie in its surface's own `u_ref` half-plane, and the
/// reference is conventional data (D2), so it is fixed here, where the
/// closure is reached.
fn seamed_band<T: Decide>(
    link: &Link<T>,
    (centre, radius): (Point3<T>, T),
    foot: Point3<T>,
    band: Band,
) -> Result<(Surface<T>, ContactCarrier<T>), BlendError> {
    let radial = (foot - centre) / radius;
    let seamed = |origin: Point3<T>, axis| {
        frame_about(origin, axis, radial, band).map_err(carrier_frame_refused(
            BlendSite::edge(link.edge()),
            EntityId::Edge(link.edge()),
        ))
    };
    match link.blend.surface {
        Surface::Torus {
            frame: carrier_frame,
            ring: torus_ring,
            ..
        } => {
            let major_radius = torus_ring.major_radius();
            let minor_radius = torus_ring.minor_radius();
            let center = carrier_frame.origin();
            Ok((
                Surface::Torus {
                    frame: seamed(center, carrier_frame.axis_unit())?,
                    ring: torus_ring,
                },
                ContactCarrier::SeamArc {
                    center: center + radial * major_radius,
                    radius: minor_radius,
                },
            ))
        }
        Surface::Cone(cone) => Ok((
            Surface::Cone(cone.placed(seamed(cone.held_point(), cone.axis_unit())?)),
            ContactCarrier::SeamLine,
        )),
        Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => Ok((
            Surface::Cylinder {
                frame: seamed(carrier_frame.origin(), carrier_frame.axis_unit())?,
                radius,
            },
            ContactCarrier::SeamLine,
        )),
        _ => Err(unbuilt_geometry(
            EntityId::Edge(link.edge()),
            "a closed rim's band is not a torus, a cone or a cylinder",
        )),
    }
}

/// **A closed rim's trim arc as the description pass reads it**: a
/// tangential contact where the band is a rolling ball's, a transverse
/// crossing where it is a chamfer's
/// ([`super::arms::BlendArm::meets_supports_tangentially`]).
fn trim_contact<T: Real>(link: &Link<T>, curve: Curve3<T>, t0: T, t1: T) -> ContactCarrier<T> {
    if link.arm.meets_supports_tangentially() {
        ContactCarrier::Exact(curve, t0, t1)
    } else {
        ContactCarrier::Crossing(curve, t0, t1)
    }
}

// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn rim_phase<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    rim: &RimPlan<'_, T>,
    ring: LoopKey,
    sources: &SourceFaces,
    (rec, strips): (&mut BlendNaming, &mut Strips<T>),
    (tol, band): (Tol, Band),
) -> Result<(FaceKey, Surface<T>, Described<T>), BlendError> {
    let mut described: Described<T> = Vec::new();
    let link_of = |e: EdgeKey| -> Option<&Link<T>> { rim.chain.links().find(|l| l.edge() == e) };
    // Selected by the carve's ROLES, never by slot
    // (`rim_trim_circles` docs): `trim_a` is the MATE-side trim on any
    // link whose `he_plus` lies on the cap side. The ladder's gates
    // require the mate to be a ring-free half-cap, not a sphere.
    let l0 = rim.chain.first();
    let ((ca, sa), (cb, sb)) = rim_trim_circles(l0.edge(), &l0.blend, l0.face_a == rim.host0())?;

    // The rim edges' stored carriers, once.
    let carrier_of = |body: &Body<T>, e: EdgeKey| -> Result<RimCarrier<T>, BlendError> {
        let l = link_of(e)
            .ok_or_else(|| disagrees(EntityId::Edge(e), "a rim edge's link in the verdict"))?;
        rim_carrier(body, l, rim.host0())
    };

    // ---- (1) The plane walk: the rim ring's cycle, once. Everything
    // downstream keys off its order (D9: the stored anchor's order).
    let plane_walk =
        loop_walk(body, ring).ok_or_else(|| unwalked(EntityId::Loop(ring), "a rim's ring loop"))?;
    let n = plane_walk.len();

    // ---- (2) Meridian splits: at each rim vertex exactly one edge
    // descends into the cap (the revolve seam); split it where the
    // sphere trim circle crosses, minting the band's inner vertices
    // on EXISTING geometry rather than strutting into the cap. ----
    let chain_edges: Vec<EdgeKey> = rim.chain.links().map(|l| l.edge()).collect();
    let band_named = band_identity(rim);
    // Per plane-walk position: (rim vertex, upper remnant edge, the
    // SOURCE meridian it came from).
    let mut remnants: Vec<(VertexKey, EdgeKey, EdgeKey)> = Vec::with_capacity(n);
    for &(_, v, e) in &plane_walk {
        let incident = fan_at(body.edges_of_vertex(v))
            .ok_or_else(|| unwalked(EntityId::Vertex(v), "a rim vertex's edge orbit"))?;
        let meridians: Vec<EdgeKey> = incident
            .into_iter()
            .filter(|k| !chain_edges.contains(k))
            .collect();
        let [m] = meridians[..] else {
            return Err(unbuilt_chain(
                e,
                "a rim vertex does not drop exactly one meridian into the cap",
            ));
        };
        // The split target: the sphere trim circle at this vertex's
        // azimuth — evaluated on the SCALED rim frame at the vertex's
        // own rim parameter, so the azimuth is inherited, not
        // reconstructed.
        let rc = carrier_of(body, e)?;
        let (tb_curve, tb_t0, _) = scaled(&rc, cb, sb, rc.plus_on_host);
        let target = tb_curve.eval(tb_t0);
        // The UPPER remnant is the piece still touching the rim vertex;
        // the LOWER one survives as a fragment of the source. Which of
        // the two keeps the source key is `split_edge`'s to say, so
        // every row here reads the source off [`split_fragment`] rather
        // than off `m`.
        //
        // `m` is itself a fragment wherever an earlier band of this call
        // split the same meridian — a through-bore's wall seam runs from
        // one rim to the other, so both of its rims' bands split it — and
        // the split vertex is then named after the ORIGINAL source, the
        // way the annulus phase names its seam splits; the band in the
        // row is what tells the two splits of one meridian apart.
        let frag = junction::split_at(body, m, v, e, target, None, rec, "meridian split", tol)?;
        rec.meridian_splits
            .push((frag.vertex, frag.source, band_named.clone()));
        remnants.push((v, frag.near, frag.source));
    }

    // ---- (3) The plane side: struts to the widened trim circle and
    // the trim arcs, carving the annular strips off the ring. ----
    let mut struts_p: Vec<(VertexKey, EdgeKey)> = Vec::with_capacity(n);
    let mut strut_hes: Vec<(HalfEdgeKey, Point3<T>)> = Vec::with_capacity(n);
    let mut ta_carriers = Vec::with_capacity(n);
    for &(he, v, e) in &plane_walk {
        let rc = carrier_of(body, e)?;
        let (curve, t0, t1) = scaled(&rc, ca, sa, rc.plus_on_host);
        // The foot inherits the rim vertex's own parameter on the
        // scaled carrier — azimuth preserved exactly, no atan2. Same
        // reported finding as the support strut above: a radial chord of
        // the ring is a chord, not an image of the ring's chart, so it
        // reaches rest through the scaffolding door and the fence names
        // it.
        let fp = curve.eval(t0);
        let created = strut_foot(body, he, v, fp, "rim strut mev", tol)?;
        struts_p.push((v, created.edge));
        rec.rim_feet.push((created.vertex, v));
        rec.dead.vertices.push(v);
        strut_hes.push((created.he_minus, fp));
        ta_carriers.push((curve, t0, t1));
    }
    let mut first_trim: Option<HalfEdgeKey> = None;
    for i in 0..n {
        let (he1, fp_i) = strut_hes[i];
        let fp_j = strut_hes[(i + 1) % n].1;
        // The last chord closes onto the first trim, minted at `i = 0`,
        // so a ladder needs two links. It always has them:
        // [`resolve_rim`] routes every one-link chain to the ANNULUS,
        // whose single-foot host trim is [`lone_host_trim`].
        let he2 = if i + 1 < n {
            strut_hes[i + 1].0
        } else {
            let Some(first) = first_trim else {
                unreachable!("ladder rim: a one-link chain resolves to the annulus, not here")
            };
            first
        };
        // Scaffold chord now (the corner-arc precedent); the exact
        // scaled arc is attached in the description pass, once the
        // band's surface exists.
        let created = body
            .mef(
                MefSite::Chords { he1, he2 },
                EdgeCurveSpec::line_between(fp_i, fp_j),
                FaceSurface::Inherit,
                tol,
            )
            .map_err(|e| op("rim trim mef", e))?;
        first_trim.get_or_insert(created.he_plus);
        rec.rim_trims
            .push((created.edge, plane_walk[i].2, RimSide::Host));
        rec.strip(body, &created, (plane_walk[i].2, l0.convexity));
        let (curve, t0, t1) = ta_carriers[i].clone();
        described.push((
            created.edge,
            trim_contact(l0, curve, t0, t1),
            crate::blend::chain::LinkAt::edge(plane_walk[i].2),
        ));
    }

    // ---- (4) The MATE side: one trim chord per half-cap, hung
    // between the two meridian split vertices around that cap piece's
    // own rim arc. ----
    let mut tb_edges: Vec<EdgeKey> = Vec::with_capacity(n);
    for &(he_p, _, e) in &plane_walk {
        let rc = carrier_of(body, e)?;
        let s_half = {
            let ed = body
                .get_edge(e)
                .ok_or_else(|| unresolved(EntityId::Edge(e), "a rim edge"))?;
            if ed.he_plus == he_p {
                ed.he_minus
            } else {
                ed.he_plus
            }
        };
        let lp = loop_of_half(body, s_half)
            .ok_or_else(|| unresolved(EntityId::HalfEdge(s_half), "a rim edge's cap-side half"))?;
        let ((he1, v1), (he2, v2)) =
            flank(body, lp, |row| row.0 == s_half, 1, 2)?.ok_or_else(|| {
                disagrees(
                    EntityId::Loop(lp),
                    "a half-cap loop does not carry the half-edge whose parent it is",
                )
            })?;
        // Both run ends must be meridian split vertices (the half-cap
        // discipline): refuse rather than cut blind.
        if !remnants.iter().any(|(_, m, _)| edge_touches(body, *m, v1))
            || !remnants.iter().any(|(_, m, _)| edge_touches(body, *m, v2))
        {
            return Err(unbuilt_chain(
                e,
                "the rim arc on one half of the cap is not flanked by meridian split points",
            ));
        }
        let (p1, p2) = (
            point_of(body, v1)
                .ok_or_else(|| unresolved(EntityId::Vertex(v1), "a meridian split vertex"))?,
            point_of(body, v2)
                .ok_or_else(|| unresolved(EntityId::Vertex(v2), "a meridian split vertex"))?,
        );
        let created = body
            .mef(
                MefSite::Chords { he1, he2 },
                EdgeCurveSpec::line_between(p1, p2),
                FaceSurface::Inherit,
                tol,
            )
            .map_err(|e| op("rim mate trim mef", e))?;
        let (curve, t0, t1) = scaled(&rc, cb, sb, !rc.plus_on_host);
        described.push((
            created.edge,
            trim_contact(l0, curve, t0, t1),
            crate::blend::chain::LinkAt::edge(e),
        ));
        rec.rim_trims.push((created.edge, e, RimSide::Mate));
        rec.strip(body, &created, (e, l0.convexity));
        tb_edges.push(created.edge);
    }

    strips.hold(body, rec);
    // ---- (5) Excise: kill each rim edge across its two strips. ----
    for l in rim.chain.links() {
        let half = host_side_half(body, l, rim.host0())
            .ok_or_else(|| unresolved(EntityId::Edge(l.edge()), "a rim edge's plane-side half"))?;
        sources.kef_minted(body, half, "rim kef", tol)?;
        rec.dead.edges.push(l.edge());
    }

    // ---- (6) Fuse the pieces around the ring: kef every plane strut
    // that still separates two faces, retiring each vertex's upper
    // meridian remnant (now a spur) with the vertex by kev. At the
    // CLOSURE vertex — where the strut's two halves share one loop —
    // the band is an annulus, and a curved face must be RING-FREE
    // (`props`' inventory; the donut's own representation): so the
    // strut dies by a fan-merging kev that re-anchors the remnant to
    // the trim foot, leaving the remnant as the band's SLIT — a
    // double-traversed torus meridian, exactly the donut's shape. The
    // kill re-describes it as it merges it: the remnant would keep a
    // sphere-meridian carrier to the dying rim vertex, so the kill is
    // handed the chord foot → split point as scaffolding (the band's
    // surface does not exist yet), and the final pass states it as the
    // band's seam, the meridian arc. ----
    let remnant_at = |v: VertexKey| -> Option<(EdgeKey, EdgeKey)> {
        remnants
            .iter()
            .find(|(vv, _, _)| *vv == v)
            .map(|(_, e, m)| (*e, *m))
    };
    // The band's chart is SEAMED at the slit (certification demands a
    // Seam edge lie in the surface's own u_ref half-plane); the u_ref
    // is conventional data (D2), fixed when the closure vertex is
    // reached below.
    let mut band_surface: Option<Surface<T>> = None;
    for (idx, (v, sp)) in struts_p.iter().enumerate() {
        // Both are proven by this phase's own bookkeeping: every plane
        // strut was minted by step (3)'s `mev` and is killed at most
        // once, here; and `remnants` and `struts_p` are both filled by
        // one pass over `plane_walk`, so every strut's vertex has a
        // remnant row.
        let Some((hp, _)) = halves_of(body, *sp) else {
            unreachable!(
                "rim fusion: a plane strut was minted by this phase's strut `mev` and has \
                 not been killed"
            )
        };
        let spur = topo::readback::edge_sides(body, *sp).is_ok_and(|x| x.plus.face == x.minus.face);
        let Some((mr, msrc)) = remnant_at(*v) else {
            unreachable!(
                "rim fusion: `remnants` and `struts_p` are both one row per `plane_walk` \
                 position, keyed by the same rim vertex"
            )
        };
        if spur {
            // The closure vertex. Kill the strut from its FOOT side:
            // the rim vertex dies, and its remaining edge — the upper
            // meridian remnant — fan-merges onto the foot, becoming
            // the slit ([`junction::retire`]).
            // The slit's true carrier: the band's meridian at this
            // vertex's azimuth (radial read off the foot, which lies
            // on the trim circle).
            let (seamed, slit) =
                seamed_band(rim.chain.first(), (ca, sa.get()), strut_hes[idx].1, band)?;
            junction::retire(body, *sp, *v, mr, "rim closure kev", tol)?;
            // The slit SURVIVES as the band's own double-traversed
            // meridian: a birth row, not a death.
            rec.slits.push((mr, msrc, band_named.clone()));
            described.push((
                mr,
                slit,
                crate::blend::chain::LinkAt::edge(plane_walk[idx].2),
            ));
            band_surface = Some(seamed);
        } else {
            sources.kef_minted(body, hp, "rim strut kef", tol)?;
            // The upper meridian remnant at this vertex is now a spur
            // ending at the old rim vertex.
            let (shp, shm) = halves_of(body, mr).ok_or_else(|| {
                unresolved(EntityId::Edge(mr), "a rim vertex's upper meridian remnant")
            })?;
            let dying = if body.half_edge_end(shm) == Some(*v) {
                shm
            } else {
                shp
            };
            // A spur: the rim edges and the plane strut at `v` are
            // gone, so `v` has valence one and the keys-only kill merges
            // no fan.
            debug_assert!(
                body.kev_merged_members(dying).is_ok_and(|m| m.is_empty()),
                "rim kev: the remnant is a spur, so the kill merges no fan"
            );
            body.kev(dying).map_err(|e| op("rim kev", e))?;
            retire_fragment(rec, mr, msrc);
        }
    }

    // The band: the face on the non-cap side of the first sphere trim.
    // Row 0 (`D96`): NO — one row per `plane_walk` position, so the
    // non-emptiness is the cycle's, the same cause as `ring_pieces`'
    // (`docs/SMELL-T-LOG.md`, `T-c`).
    let Some(tb) = tb_edges.first() else {
        unreachable!(
            "rim phase: step (4) mints one sphere trim per `plane_walk` position, and a \
             cycle always carries at least its anchor half-edge"
        )
    };
    let Some((hp, hm)) = halves_of(body, *tb) else {
        unreachable!(
            "rim phase: the sphere trim was minted by step (4) and nothing between \
                      here and there kills it"
        )
    };
    let band_face = match (body.face_of_half_edge(hp), body.face_of_half_edge(hm)) {
        (Some(f1), Some(f2)) => {
            if rim.mates.contains(&f1) {
                f2
            } else {
                f1
            }
        }
        _ => unreachable!(
            "rim phase: both halves of a sphere trim this phase minted bound a face; \
             `mef` mints the trim into two loops and step (6) kills neither"
        ),
    };
    // Row 0 (`D96`): NO — "exactly one strut reaches the closure case"
    // is the outcome of a walk over the ring, not a shape a type can
    // carry to this line (`docs/SMELL-T-LOG.md`, `T-c`).
    let Some(band_surface) = band_surface else {
        unreachable!(
            "rim phase: the ring step (6) walks is closed, so exactly one strut reaches \
             the closure case that sets the band's seamed chart"
        )
    };
    rec.bands.push((band_face, band_named));
    Ok((band_face, band_surface, described))
}

/// The two half-edges a support's trim `mef` runs between: the one
/// starting the RIM-side seam piece at one of this support's feet, and
/// the one starting the FAR-side piece at a foot. The run between them
/// is the rim side, so it is what moves to the new strip face.
///
/// A one-edge rim's two halves start at the SAME foot, which is what
/// makes its trim a closed edge from that vertex to itself; a rim a
/// chart seam split has one foot per end of the arc, so its trim is an
/// arc between them.
///
/// This is the SEAM side's pick, keyed on the two pieces a split leaves
/// at a foot. A hostless host has no pieces and is picked by position
/// instead ([`flank`]); the two are not one because what they
/// key on is what differs.
fn trim_chords<T: Decide>(
    body: &Body<T>,
    lp: LoopKey,
    feet: &[(VertexKey, EdgeKey, EdgeKey)],
) -> Result<(HalfEdgeKey, HalfEdgeKey), BlendError> {
    let walk = loop_walk(body, lp)
        .ok_or_else(|| unwalked(EntityId::Loop(lp), "a support cycle a trim chord spans"))?;
    let pick = |rim_side: bool| {
        walk.iter()
            .find(|(_, v, k)| {
                feet.iter()
                    .any(|(f, r, x)| f == v && *k == if rim_side { *r } else { *x })
            })
            .map(|(h, _, _)| *h)
    };
    pick(true).zip(pick(false)).ok_or_else(|| {
        disagrees(
            EntityId::Loop(lp),
            "a split seam's rim-side and far-side halves at this support's feet",
        )
    })
}

/// A trimline's spec: the arc of the trim circle `curve` over `window`.
fn trim_spec<T: Decide>(
    curve: &Curve3<T>,
    window: (T, T),
    rim_edge: EdgeKey,
) -> Result<EdgeCurveSpec<T>, BlendError> {
    EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(curve.clone()),
        window.0,
        window.1,
    )
    .ok_or_else(|| {
        unbuilt_geometry(
            EntityId::Edge(rim_edge),
            "a rim band's trimline is not a circle, so it has no arc between its feet",
        )
    })
}

/// One `mef` for one support's trim: the arc of `curve` over `window`
/// between the two feet, or, at the one foot a rim the charts did not
/// split has, the whole trim circle from that foot round to it. The
/// carrier is the rim's own frame scaled to the trimline ([`scaled`]),
/// so the arc's azimuths are inherited rather than reconstructed; the
/// description pass restates it as the tangential contact locus once
/// the band's torus exists.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
#[allow(clippy::too_many_arguments)]
fn mef_trim<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    he1: HalfEdgeKey,
    he2: HalfEdgeKey,
    curve: &Curve3<T>,
    window: (T, T),
    rim_edge: EdgeKey,
    site: &'static str,
    tol: Tol,
) -> Result<topo::construction::MefCreated, BlendError> {
    let spec = trim_spec(curve, window, rim_edge)?;
    body.mef(
        MefSite::Chords { he1, he2 },
        spec,
        FaceSurface::Inherit,
        tol,
    )
    .map_err(|e| op(site, e))
}

/// **The host trim of a rim with ONE hostless crossing** — a plane
/// face carrying the one-edge rim as a whole cycle (outer or ring),
/// strutted at its one vertex. Returns the trim `mef`'s record and the
/// strut's key, re-minted.
///
/// The trim is a closed circle through the one foot, so no chord spans
/// two feet, and a `mef` from the foot to itself hands the LONE circle
/// to the new face: the source face would keep the strip and the new
/// face its remainder. The strip has to be the new face, so the moves
/// are taken so that the host's own cycle is what the trim enters:
///
/// 1. `kemr` the strut, the rim side becoming a ring and the host's
///    cycle (its outer/ring designation kept) the lone foot. Where that
///    cycle is the outer loop, the host is until step 2 a region whose
///    outline is not drawn yet ([`topo::NoOutline`]);
/// 2. a lone-vertex `mef` there: the host's cycle keeps the trim's plus
///    half, the new face — the strip — takes its minus half;
/// 3. move the rim's ring onto the strip;
/// 4. `mekr` the strut back across the strip, foot → rim vertex,
///    leaving the strip's one cycle as a strutted host trim leaves it.
///
/// The host keeps its key, its designations and its other rings, and
/// the plus half runs as the multi-crossing trim's does.
///
/// The trim is the whole circle `curve` over `window`, from the foot
/// round to it.
#[allow(clippy::too_many_arguments)]
fn lone_host_trim<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    rim_half: HalfEdgeKey,
    foot: VertexKey,
    strut: EdgeKey,
    (curve, window): (&Curve3<T>, (T, T)),
    rim_edge: EdgeKey,
    tol: Tol,
) -> Result<(topo::construction::MefCreated, EdgeKey), BlendError> {
    let Some((hp, hm)) = halves_of(body, strut) else {
        unreachable!("lone host trim: the strut was minted by this phase and nothing killed it")
    };
    let (out, back) = if body.half_edge_end(hp) == Some(foot) {
        (hp, hm)
    } else {
        (hm, hp)
    };
    let host_loop = loop_of_half(body, out)
        .ok_or_else(|| unresolved(EntityId::Edge(strut), "a hostless strut's loop"))?;
    let rim_ring = body
        .kemr(back, out)
        .map_err(|e| op("annulus lone host strut kemr", e))?
        .ring;
    let pf = point_of(body, foot)
        .ok_or_else(|| unresolved(EntityId::Vertex(foot), "a rim band's foot"))?;
    let trim = body
        .mef(
            MefSite::Lone { r#loop: host_loop },
            trim_spec(curve, window, rim_edge)?,
            FaceSurface::Inherit,
            tol,
        )
        .map_err(|e| op("annulus host trim mef", e))?;
    let strip = body
        .face_of_half_edge(trim.he_minus)
        .ok_or_else(|| unresolved(EntityId::Edge(trim.edge), "a lone host trim's new face"))?;
    body.ring_move(rim_ring, strip)
        .map_err(|e| op("annulus lone host ring move", e))?;
    let pv = body
        .get_half_edge(rim_half)
        .and_then(|h| point_of(body, h.start))
        .ok_or_else(|| unresolved(EntityId::HalfEdge(rim_half), "a rim vertex"))?;
    let joined = body
        .mekr(
            MekrSite::Cycles {
                target: trim.he_minus,
                ring: rim_half,
            },
            EdgeCurveSpec::line_between(pf, pv),
            tol,
        )
        .map_err(|e| op("annulus lone host strut mekr", e))?;
    Ok((trim, joined.edge))
}

/// **A plane band's slit killed**, which leaves the annulus its two
/// boundary circles: the outer the face's outer cycle, the inner its
/// ring. `kemr`'s first argument's side becomes the ring, and the half
/// arriving at the inner circle is followed by it. Which circle is the
/// inner is the sign the band's form was decided on
/// (`BlendDecision::ChamferForm`), read again off the trims.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads a
// bracket only to pick which trim circle is the inner, a sign ChamferForm has decided, and
// refuses where the bracket does not hold it
fn unslit_annulus<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    link: &Link<T>,
    slit: EdgeKey,
    mate_foot: VertexKey,
    host_foot: VertexKey,
    host: FaceKey,
) -> Result<(), BlendError> {
    let ((_, host_radius), (_, mate_radius)) =
        rim_trim_circles(link.edge(), &link.blend, link.face_a == host)?;
    let outward = (mate_radius.get() - host_radius.get())
        .ends()
        .filter(|x| x.mig() > 0.0)
        .ok_or_else(|| {
            unbuilt_geometry(
                EntityId::Edge(link.edge()),
                "which edge of a flat chamfer is the inner one is not certain",
            )
        })?;
    let inner = if outward.lo() > 0.0 {
        host_foot
    } else {
        mate_foot
    };
    let (hp, hm) = halves_of(body, slit)
        .ok_or_else(|| unresolved(EntityId::Edge(slit), "a flat chamfer's slit"))?;
    let (arriving, leaving) = if body.half_edge_end(hp) == Some(inner) {
        (hp, hm)
    } else {
        (hm, hp)
    };
    body.kemr(arriving, leaving)
        .map_err(|e| op("flat chamfer slit kemr", e))?;
    Ok(())
}

/// **One crossing's HOST foot as the carve holds it** — the mid-walk
/// twin of [`HostFoot`], which says where the foot COMES from; this says
/// what minting it left behind.
enum HostAnchor {
    /// The seam was split at the foot: its rim-side piece runs foot →
    /// crossing and dies there, its far-side piece survives as the
    /// support's remnant.
    Seam {
        foot: VertexKey,
        rim_side: EdgeKey,
        far_side: EdgeKey,
        /// The source seam both pieces are fragments of.
        source: EdgeKey,
    },
    /// A strut was minted from the crossing out to the foot. There is no
    /// far side — that is the whole difference at a hostless crossing —
    /// and the strut is a mid-call entity that never reaches rest, so it
    /// owes no birth or death row of its own.
    Strut { foot: VertexKey, strut: EdgeKey },
}

impl HostAnchor {
    /// The foot vertex, minted either way.
    fn foot(&self) -> VertexKey {
        match *self {
            Self::Seam { foot, .. } | Self::Strut { foot, .. } => foot,
        }
    }

    /// The edge running FOOT → crossing, which the crossing's `kev`
    /// kills from the foot side. A seam's rim-side piece and a strut
    /// play the same role here, which is why the closure step below has
    /// no branch.
    fn dying(&self) -> EdgeKey {
        match *self {
            Self::Seam { rim_side, .. } => rim_side,
            Self::Strut { strut, .. } => strut,
        }
    }
}

/// The two `(half-edge, start vertex)` rows a chord runs between.
type Flank = ((HalfEdgeKey, VertexKey), (HalfEdgeKey, VertexKey));

/// **The two half-edges flanking a position in a loop's cycle** — the
/// run a `mef` moves onto a new face, keyed by the half-edge `at`
/// picks: the one `back` positions before it (inclusive) and the one
/// `fwd` positions after it (exclusive), each with its start vertex.
/// ONE spelling for every chord the carve hangs between two existing
/// vertices — here, and in the two open bands under `open/` through
/// [`chord_site`]: the corner arc (`0, 2`, keyed on the half-edge ENDING at
/// the corner), the hostless host's rim arc (`1, 2`, keyed on the arc's
/// own half), and the ruled band's cap arc (`0, 2`) and trimlines
/// (`1, 2`).
///
/// **What is NOT shared is what a foot IS**, and that is deliberately
/// the caller's: the ladder's mate side asks for a meridian split
/// point, the hostless host for one of this phase's strut feet, the
/// ruled band for the rim split it just made — and each refuses in its
/// own words. Returning the vertices rather than taking a predicate
/// keeps each caller's check at its own site, where its refusal
/// sentence is.
///
/// Read LIVE, once per chord: each `mef` splits the face under it, so
/// by the last chord the half after it can be an earlier trim rather
/// than a foot edge — still starting at a foot, which is the property
/// that has to hold. Refuses where the loop does not walk; `None` where
/// it walks and does not carry the keyed half-edge.
pub(super) fn flank<T: Decide>(
    body: &Body<T>,
    lp: LoopKey,
    at: impl Fn(&(HalfEdgeKey, VertexKey, EdgeKey)) -> bool,
    back: usize,
    fwd: usize,
) -> Result<Option<Flank>, BlendError> {
    let walk = loop_walk(body, lp)
        .ok_or_else(|| unwalked(EntityId::Loop(lp), "a cycle a chord's flank is read from"))?;
    Ok(flank_in(&walk, at, back, fwd))
}

/// [`flank`]'s arithmetic on a walk already read: `None` exactly where
/// the walk does not carry the keyed half-edge.
fn flank_in(
    walk: &[(HalfEdgeKey, VertexKey, EdgeKey)],
    at: impl Fn(&(HalfEdgeKey, VertexKey, EdgeKey)) -> bool,
    back: usize,
    fwd: usize,
) -> Option<Flank> {
    let k = walk.len();
    let pos = walk.iter().position(at)?;
    let (h1, v1, _) = walk[(pos + k - back) % k];
    let (h2, v2, _) = walk[(pos + fwd) % k];
    Some(((h1, v1), (h2, v2)))
}

/// [`flank`] on the one cycle of `face` — its outer cycle or one of
/// its rings — that carries the keyed half-edge: the spelling of every
/// chord a carve hangs across a face. `mef` keeps that cycle's
/// outer/ring designation on the old face and leaves the face's other
/// cycles there.
///
/// Refuses typed where a cycle does not walk, or where not exactly one
/// cycle of the face carries the keyed half-edge — the key names one
/// position in one cycle, so none or several is a body that does not
/// hold together where the carve reads it.
pub(super) fn chord_site<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    at: impl Fn(&(HalfEdgeKey, VertexKey, EdgeKey)) -> bool,
    back: usize,
    fwd: usize,
) -> Result<(HalfEdgeKey, HalfEdgeKey, VertexKey, VertexKey), BlendError> {
    let fd = body
        .face(face)
        .ok_or_else(|| unresolved(EntityId::Face(face), "a face whose cycle a chord spans"))?;
    let mut carrying = Vec::with_capacity(1);
    for (lp, _, _) in fd.loops() {
        let walk = loop_walk(body, lp).ok_or_else(|| {
            unwalked(
                EntityId::Loop(lp),
                "a cycle of a face a chord spans does not walk",
            )
        })?;
        if let Some(site) = flank_in(&walk, &at, back, fwd) {
            carrying.push(site);
        }
    }
    let [((he1, v1), (he2, v2))] = carrying[..] else {
        return Err(disagrees(
            EntityId::Face(face),
            "not exactly one cycle of the face a chord spans carries the half-edge the carve \
             keys on",
        ));
    };
    Ok((he1, he2, v1, v2))
}

/// Where one crossing's two feet go, and the arc whose stored frame put
/// them there — which is the arc a refusal at that crossing names.
struct FootTarget<T: Real> {
    host: Point3<T>,
    mate: Point3<T>,
    named: EdgeKey,
}

/// One rim arc's two trimlines, in each support's own traversal, and
/// the crossings its host-side traversal runs between.
struct ArcPlan<T: Real> {
    /// The HOST trimline's carrier, oriented with the host loop, and
    /// its parameter window.
    host_curve: Curve3<T>,
    host_window: (T, T),
    /// The host trimline's circle, for the band chart's radial.
    host_circle: (Point3<T>, T),
    /// The MATE trimline's carrier, oriented with the mate loop, and
    /// its parameter window.
    mate_curve: Curve3<T>,
    mate_window: (T, T),
    /// The crossing indices this arc's HOST-side traversal starts and
    /// ends at. Equal on a rim of one closed edge.
    at: (usize, usize),
}

/// **The annulus band** — the closed rim's surgery, arc by arc.
///
/// The band between two revolution walls is one more wall: two closed
/// boundary circles (the trim circles on each support) joined by a
/// double-traversed SLIT at one azimuth, because a curved face must be
/// ring-free (`props`' closed-form inventory; the donut's own
/// representation). There is no strut-and-`kef` ladder to walk — every
/// arc of the rim carries the SAME support pair — so the band is minted
/// by moves at the rim's crossings:
///
/// 1. `split_edge` each crossing's MATE seam where the mate trimline
///    crosses it — the rim-side piece becomes the slit or dies;
/// 2. land each crossing's HOST foot, by whichever move its plan names
///    ([`HostFoot`]): `split_edge` its HOST seam where the host trimline
///    crosses it, the foot then lying on existing geometry; or, at a
///    HOSTLESS crossing, mint it with the ladder's strut `mev`
///    ([`strut_foot`]) — the two moves differ only in whether a seam
///    was there to split, and both leave one foot vertex joined to the
///    crossing by one edge that dies at step 6;
/// 3. `mef` on each host support between the halves at its feet that
///    start the rim-side and the far-side seam pieces — or, hostless,
///    the strut halves flanking the arc ([`flank`]) — the host
///    trim, carving that support's outer strip off the shrunk face;
/// 4. `mef` likewise on each mate support;
/// 5. `kef` each rim arc, merging its two strips into one sector;
/// 6. `kev` each crossing's host seam rim-side piece from the FOOT
///    side — the crossing vertex dies and the mate seam's rim-side
///    piece fan-merges onto the host foot;
/// 7. at every crossing but the CLOSURE one, `kef` that re-based mate
///    piece as well, merging the two sectors it separated: 6 and 7 are
///    the crossing move a mixed or open chain makes across a cut too
///    ([`junction::carry_through`]).
///
/// The closure crossing's mate piece survives as the band's SLIT,
/// exactly as the ladder's closure `kev` leaves one at its closure
/// vertex. A PLANE band has no chart to seam and keeps none: step 8
/// `kemr`s the slit, and the inner of the two trim circles becomes the
/// annulus's ring ([`unslit_annulus`]). Only this phase meets one: the
/// two feet of a chamfer with a plane support stand at two heights and
/// two radii, so its band is a cone.
///
/// A rim of ONE closed edge has one crossing, so steps 5–6 are its whole
/// closure and step 7 does not run; a rim a chart seam split walks
/// THROUGH its other crossings, which is sound because the
/// surface is smooth there — the seam is a chart artifact and the
/// meridians crossing it are co-surface, dihedral zero by construction.
/// A HOSTLESS crossing is walked through on the same ground: its host
/// side is one smooth face either way, and the strut is scaffolding
/// this call both mints and consumes.
/// A rim of one edge with a HOSTLESS crossing has no second foot for
/// step 3's chord to reach, so its host trim is taken through the
/// host's own cycle instead ([`lone_host_trim`]).
///
/// **The struts leave the body tier-2 invalid between steps 2 and 3**,
/// because a foot is valence-1 until its trim `mef` lands — measured,
/// and the LADDER's identical `mev`-then-`mef` gap, not something the
/// hostless arm introduces. The seam arm has no such window (a split
/// leaves both pieces attached). Validity is a claim about the body at
/// REST, which [`blend_surgery`]'s debug postcondition takes.
///
/// Both supports keep their `FaceKey`, their surface, their sense bit and
/// their rings; the surviving strip is the band. The trim arcs' and
/// the slit's carriers are attached in the caller's description pass,
/// once the band's torus exists.
/// A crossing's seams are read live off its vertex ([`crossing_seam`]),
/// and every naming row names the source the split recovers.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn rim_phase_annulus<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    rim: &RimPlan<'_, T>,
    ann: &AnnulusRim,
    sources: &SourceFaces,
    (rec, strips): (&mut BlendNaming, &mut Strips<T>),
    (tol, band): (Tol, Band),
) -> Result<(FaceKey, Surface<T>, Described<T>), BlendError> {
    let mut described: Described<T> = Vec::new();
    let l0 = rim.chain.first();
    let n = rim.chain.link_count();
    // ONE torus over the whole rim: the first arc's blend states it, and
    // every other arc's trimline is described against it, so an arc
    // whose own blend disagreed is reported at rest rather than blended
    // away here.
    //
    // **What that leaves unchecked AT THIS DOOR, said plainly.** The
    // arcs' tori are not compared to each other here, and nothing in
    // this phase re-derives geometry: the door checks STRUCTURE (the
    // plan's gates, all against the source body) and mints, while every
    // geometric claim it makes — each trimline lying on the tangential
    // contact locus of the band and its support, the slit lying in the
    // band chart's own `u_ref` half-plane, the band being a torus at
    // all — is re-derived by tier 3 at rest, on the caller's side of
    // `fillet_edges`. So a disagreement between two arcs' blends is
    // DETECTED, but by `validate_geometric` and not here, which is why
    // every fixture row for this door validates rather than trusting
    // the mint.

    // ---- Per ARC: its two trimlines, selected by support FACE and
    // never by slot (`rim_trim_circles` docs), in the rim's own frame
    // (`scaled`) so every azimuth is inherited rather than
    // reconstructed. ----
    let ix_of = |v: VertexKey| -> Result<usize, BlendError> {
        ann.crossings
            .iter()
            .position(|c| c.vertex == v)
            .ok_or_else(|| {
                disagrees(
                    EntityId::Vertex(v),
                    "a rim arc's end among the rim's own crossings",
                )
            })
    };
    let mut arcs: Vec<ArcPlan<T>> = Vec::with_capacity(n);
    for (i, l) in rim.chain.links().enumerate() {
        let host = rim.hosts[i];
        let ((ca, sa), (cb, sb)) = rim_trim_circles(l.edge(), &l.blend, l.face_a == host)?;
        let rc = rim_carrier(body, l, host)?;
        let (host_curve, hp0, hp1) = scaled(&rc, ca, sa, rc.plus_on_host);
        let (mate_curve, mp0, mp1) = scaled(&rc, cb, sb, !rc.plus_on_host);
        let half = host_side_half(body, l, host)
            .ok_or_else(|| unresolved(EntityId::Edge(l.edge()), "a rim arc's host-side half"))?;
        let (Some(s), Some(e)) = (
            body.get_half_edge(half).map(|h| h.start),
            body.half_edge_end(half),
        ) else {
            return Err(unresolved(
                EntityId::HalfEdge(half),
                "a rim arc's host-side traversal",
            ));
        };
        arcs.push(ArcPlan {
            host_curve,
            host_window: (hp0, hp1),
            host_circle: (ca, sa.get()),
            mate_curve,
            mate_window: (mp0, mp1),
            at: (ix_of(s)?, ix_of(e)?),
        });
    }

    // Each crossing's two feet, and the arc that names it in a refusal:
    // read off the arc whose host-side traversal STARTS there, so both
    // azimuths come from ONE arc's stored frame. The host trimline runs
    // with the host loop and the mate trimline against it, which is why
    // the mate foot is the mate window's FAR end.
    let mut targets: Vec<Option<FootTarget<T>>> =
        core::iter::repeat_with(|| None).take(n).collect();
    // Which arc's host traversal starts at each crossing — the same
    // correspondence, kept because a STRUT foot is minted into that
    // arc's own host half-edge and needs it by index.
    let mut starter: Vec<Option<usize>> = core::iter::repeat_with(|| None).take(n).collect();
    for (i, (a, l)) in arcs.iter().zip(rim.chain.links()).enumerate() {
        targets[a.at.0] = Some(FootTarget {
            host: a.host_curve.eval(a.host_window.0),
            mate: a.mate_curve.eval(a.mate_window.1),
            named: l.edge(),
        });
        starter[a.at.0] = Some(i);
    }
    let mut feet_targets = Vec::with_capacity(n);
    let mut starters = Vec::with_capacity(n);
    for ((slot, start), c) in targets
        .drain(..)
        .zip(starter.drain(..))
        .zip(ann.crossings.iter())
    {
        let (Some(t), Some(start)) = (slot, start) else {
            return Err(disagrees(
                EntityId::Vertex(c.vertex),
                "a rim crossing no arc's host-side traversal starts at",
            ));
        };
        feet_targets.push(t);
        starters.push(start);
    }

    // ---- (1)+(2) The seam splits. Each mints one foot vertex on
    // EXISTING geometry; the piece still touching the crossing vertex is
    // the rim-side one. ----
    //
    // The seam is read off the crossing ([`crossing_seam`]), and the
    // split must recover the plan's key as its source, which is what
    // every row of this band names.
    let link_edges: Vec<EdgeKey> = rim.chain.links().map(|l| l.edge()).collect();
    let split = |body: &mut Body<T>,
                 rec: &mut BlendNaming,
                 (plan, supports): (EdgeKey, &[FaceKey]),
                 ix: usize,
                 target: Point3<T>,
                 site: &'static str|
     -> Result<SplitFragments, BlendError> {
        let vertex = ann.crossings[ix].vertex;
        let seam = crossing_seam(body, vertex, &link_edges, supports)?;
        let named = feet_targets[ix].named;
        let expected = Some(ExpectedSource {
            source: plan,
            chain: link_edges[0],
        });
        junction::split_at(body, seam, vertex, named, target, expected, rec, site, tol)
    };
    let mut mate_feet: Vec<SplitFragments> = Vec::with_capacity(n);
    for (ix, c) in ann.crossings.iter().enumerate() {
        mate_feet.push(split(
            body,
            rec,
            (c.mate_seam, &rim.mates),
            ix,
            feet_targets[ix].mate,
            "annulus mate seam split",
        )?);
    }
    // The mate feet in the row shape `trim_chords` reads.
    let mate_chord_feet: Vec<(VertexKey, EdgeKey, EdgeKey)> = mate_feet
        .iter()
        .map(|f| (f.vertex, f.near, f.far))
        .collect();
    // The HOST foot, by whichever move this crossing's plan says. A seam
    // split lands it on existing geometry; a hostless crossing mints it
    // with the LADDER's strut, from the arc that starts here so the
    // parameter is that arc's own window start — the same point the
    // seam split targets, reached without a seam.
    let mut host_feet: Vec<HostAnchor> = Vec::with_capacity(n);
    for (ix, c) in ann.crossings.iter().enumerate() {
        let anchor = match c.host {
            HostFoot::Seam(seam) => {
                let frag = split(
                    body,
                    rec,
                    (seam, &rim.hosts),
                    ix,
                    feet_targets[ix].host,
                    "annulus host seam split",
                )?;
                HostAnchor::Seam {
                    foot: frag.vertex,
                    rim_side: frag.near,
                    far_side: frag.far,
                    source: frag.source,
                }
            }
            HostFoot::Strut => {
                let i = starters[ix];
                let l = rim.chain.links().nth(i).ok_or_else(|| {
                    disagrees(
                        EntityId::Vertex(c.vertex),
                        "a rim crossing's own starting arc among the chain's links",
                    )
                })?;
                let he = host_side_half(body, l, rim.hosts[i]).ok_or_else(|| {
                    unresolved(EntityId::Edge(l.edge()), "a rim arc's host-side half")
                })?;
                // The foot target this crossing already holds — the
                // arc that STARTS here, evaluated at its own window
                // start, which is exactly what the seam arm splits
                // toward.
                let created = strut_foot(
                    body,
                    he,
                    c.vertex,
                    feet_targets[ix].host,
                    "annulus host strut mev",
                    tol,
                )?;
                HostAnchor::Strut {
                    foot: created.vertex,
                    strut: created.edge,
                }
            }
        };
        host_feet.push(anchor);
    }
    let host_foot_vertices: Vec<VertexKey> = host_feet.iter().map(HostAnchor::foot).collect();
    // `trim_chords` keys on the two seam PIECES at a foot, which only a
    // seam anchor has; the rows it reads are built once here so the
    // pick below stays the seam path's own, untouched.
    let seam_chord_feet: Vec<(VertexKey, EdgeKey, EdgeKey)> = host_feet
        .iter()
        .filter_map(|a| match *a {
            HostAnchor::Seam {
                foot,
                rim_side,
                far_side,
                ..
            } => Some((foot, rim_side, far_side)),
            HostAnchor::Strut { .. } => None,
        })
        .collect();

    // ---- (3)+(4) The trimlines, one `mef` per support face. The run
    // that moves to the NEW face is the rim side, so each support keeps
    // its own key and the strips are the new faces. ----
    let host_trims = if let [HostAnchor::Strut { foot, strut }] = host_feet[..] {
        // ONE hostless crossing — a one-edge rim that is a whole cycle
        // of a plane: the host cycle is the rim and its one strut, so no
        // chord spans two feet ([`lone_host_trim`]).
        let half = host_side_half(body, l0, rim.hosts[0])
            .ok_or_else(|| unresolved(EntityId::Edge(l0.edge()), "a rim arc's host-side half"))?;
        let (trim, strut) = lone_host_trim(
            body,
            half,
            foot,
            strut,
            (&arcs[0].host_curve, arcs[0].host_window),
            l0.edge(),
            tol,
        )?;
        host_feet[0] = HostAnchor::Strut { foot, strut };
        vec![trim]
    } else {
        let mut host_trims = Vec::with_capacity(n);
        for (i, l) in rim.chain.links().enumerate() {
            let half = host_side_half(body, l, rim.hosts[i]).ok_or_else(|| {
                unresolved(EntityId::Edge(l.edge()), "a rim arc's host-side half")
            })?;
            let lp = loop_of_half(body, half).ok_or_else(|| {
                unresolved(EntityId::Edge(l.edge()), "a rim arc's host-side loop")
            })?;
            // A seam host is picked by the two pieces at its feet; a
            // hostless one has no pieces, so its two halves are the ones
            // FLANKING this arc in the live loop.
            let (he1, he2) = if seam_chord_feet.is_empty() {
                let ((h1, v1), (h2, v2)) =
                    flank(body, lp, |row| row.0 == half, 1, 2)?.ok_or_else(|| {
                        disagrees(
                            EntityId::Loop(lp),
                            "this arc's two strut feet around it in the host's loop",
                        )
                    })?;
                // DEFENSIVE, not a gate: by construction this loop carries
                // only the rim's arcs (the outer-cycle gate admitted exactly
                // those), this phase's own struts, and the trims it has
                // already minted between feet — so the halves flanking an
                // arc start at feet. Kept because the alternative to
                // checking is cutting the face blind, and a wrong `mef` site
                // is a wrong solid rather than a refusal.
                if !(host_foot_vertices.contains(&v1) && host_foot_vertices.contains(&v2)) {
                    return Err(disagrees(
                        EntityId::Loop(lp),
                        "this arc's two strut feet around it in the host's loop",
                    ));
                }
                (h1, h2)
            } else {
                trim_chords(body, lp, &seam_chord_feet)?
            };
            host_trims.push(mef_trim(
                body,
                he1,
                he2,
                &arcs[i].host_curve,
                arcs[i].host_window,
                l.edge(),
                "annulus host trim mef",
                tol,
            )?);
        }
        host_trims
    };
    let mut mate_trims = Vec::with_capacity(n);
    for (i, l) in rim.chain.links().enumerate() {
        let hhalf = host_side_half(body, l, rim.hosts[i])
            .ok_or_else(|| unresolved(EntityId::Edge(l.edge()), "a rim arc's host-side half"))?;
        let ed = body
            .get_edge(l.edge())
            .ok_or_else(|| unresolved(EntityId::Edge(l.edge()), "a rim arc"))?;
        let mhalf = if ed.he_plus == hhalf {
            ed.he_minus
        } else {
            ed.he_plus
        };
        let lp = loop_of_half(body, mhalf)
            .ok_or_else(|| unresolved(EntityId::HalfEdge(mhalf), "a rim arc's mate-side loop"))?;
        let (he1, he2) = trim_chords(body, lp, &mate_chord_feet)?;
        mate_trims.push(mef_trim(
            body,
            he1,
            he2,
            &arcs[i].mate_curve,
            arcs[i].mate_window,
            l.edge(),
            "annulus mate trim mef",
            tol,
        )?);
    }

    for (i, l) in rim.chain.links().enumerate() {
        for trim in [&host_trims[i], &mate_trims[i]] {
            rec.strip(body, trim, (l.edge(), l.convexity));
        }
    }
    strips.hold(body, rec);
    // ---- (5) Excise: kill each rim arc across its two strips, from the
    // HOST strip's side, so the mate strips survive as the band's
    // sectors (the ladder's excise convention). ----
    for (i, l) in rim.chain.links().enumerate() {
        let dying = host_side_half(body, l, rim.hosts[i])
            .ok_or_else(|| unresolved(EntityId::Edge(l.edge()), "a rim arc's host-side half"))?;
        sources.kef_minted(body, dying, "annulus rim kef", tol)?;
    }

    // ---- (6)+(7) The crossings. Carry-through ones first, so every
    // sector merge still has two sectors to merge; the closure crossing
    // runs last and keeps its mate piece as the slit. ----
    let order = (0..n)
        .filter(|ix| *ix != ann.closure)
        .chain(core::iter::once(ann.closure));
    for ix in order {
        let c = &ann.crossings[ix];
        // The host's foot→crossing edge — a seam's rim-side piece or a
        // strut — dies, and the merge re-bases the mate seam's rim-side
        // piece from the crossing onto the host foot, where it spans the
        // two feet ([`junction::retire`]); the closure's piece survives as
        // the slit, whose final description below states the band's
        // meridian, and every other crossing carries the band through
        // ([`junction::carry_through`]), its piece dying.
        let member = mate_feet[ix].near;
        if ix == ann.closure {
            junction::retire(
                body,
                host_feet[ix].dying(),
                c.vertex,
                member,
                "annulus closure kev",
                tol,
            )?;
        } else {
            junction::carry_through(body, host_feet[ix].dying(), c.vertex, member, sources, tol)?;
        }
    }

    // ---- The band's chart is SEAMED at the slit (certification demands
    // a Seam edge lie in its surface's own `u_ref` half-plane; the chart
    // reference is conventional data, D2). ----
    let Some(closure_arc) = arcs.iter().position(|a| a.at.0 == ann.closure) else {
        unreachable!(
            "annulus band: every crossing is the host-side START of exactly one arc — \
             the plan checked it (`resolve_seam_split_rim`'s one-cycle gate, and a \
             one-edge rim's single crossing is its arc's own two ends), and the feet \
             above were derived through that same correspondence"
        )
    };
    let (band_surface, slit) = match &l0.blend.surface {
        flat @ Surface::Plane { .. } => (flat.clone(), None),
        _ => {
            let (seamed, slit) = seamed_band(
                l0,
                arcs[closure_arc].host_circle,
                feet_targets[ann.closure].host,
                band,
            )?;
            (seamed, Some(slit))
        }
    };
    let Some(first_mate) = mate_trims.first() else {
        unreachable!(
            "annulus band: one mate trim is minted per chain link and a chain always \
             carries its first link"
        )
    };
    let Some(band_face) = body.face_of_half_edge(first_mate.he_minus) else {
        unreachable!(
            "annulus band: a mate trim's minus half bounds the strip `mef` minted for \
             it, and the `kef`s above kill the HOST strips"
        )
    };
    if rim.mates.contains(&band_face) || rim.hosts.contains(&band_face) {
        return Err(disagrees(
            EntityId::Face(band_face),
            "the annulus band merged back into one of its own supports",
        ));
    }

    for (i, link) in link_edges.iter().enumerate() {
        described.push((
            host_trims[i].edge,
            trim_contact(
                l0,
                arcs[i].host_curve.clone(),
                arcs[i].host_window.0,
                arcs[i].host_window.1,
            ),
            crate::blend::chain::LinkAt::edge(*link),
        ));
    }
    for (i, link) in link_edges.iter().enumerate() {
        described.push((
            mate_trims[i].edge,
            trim_contact(
                l0,
                arcs[i].mate_curve.clone(),
                arcs[i].mate_window.0,
                arcs[i].mate_window.1,
            ),
            crate::blend::chain::LinkAt::edge(*link),
        ));
    }
    // The slit is the band's own seam; the arc the closure crossing
    // starts is the link it belongs to. (8) A plane band's dies instead.
    let slit_edge = mate_feet[ann.closure].near;
    let keeps_slit = slit.is_some();
    if let Some(slit) = slit {
        described.push((
            slit_edge,
            slit,
            crate::blend::chain::LinkAt::edge(link_edges[closure_arc]),
        ));
    } else {
        unslit_annulus(
            body,
            l0,
            slit_edge,
            mate_feet[ann.closure].vertex,
            host_feet[ann.closure].foot(),
            rim.hosts[0],
        )?;
    }

    // Birth data. A host foot is the band's foot on the host support; a
    // mate foot is a split of that support's seam; the closure
    // crossing's mate piece SURVIVES as the band's own meridian, so it
    // is a birth row and not a death.
    //
    let band_named = band_identity(rim);
    for (ix, c) in ann.crossings.iter().enumerate() {
        junction::record_feet(
            rec,
            &mate_feet[ix],
            host_feet[ix].foot(),
            c.vertex,
            &band_named,
        );
    }
    // Each seam split's far piece is already recorded as its source's
    // remnant, by [`split_fragment`] at the split. A hostless crossing
    // leaves no host remnant: nothing of the host was subdivided, so
    // there is no fragment of a source meridian to name. The STRUT is
    // not one either — this call minted it and the closure `kev`
    // consumes it, so it reaches neither the output nor the source and
    // owes no row in either direction.
    for (i, l) in rim.chain.links().enumerate() {
        rec.rim_trims
            .push((host_trims[i].edge, l.edge(), RimSide::Host));
        rec.rim_trims
            .push((mate_trims[i].edge, l.edge(), RimSide::Mate));
    }
    if keeps_slit {
        rec.slits
            .push((slit_edge, mate_feet[ann.closure].source, band_named.clone()));
    } else {
        retire_fragment(rec, slit_edge, mate_feet[ann.closure].source);
    }
    for l in rim.chain.links() {
        rec.dead.edges.push(l.edge());
    }
    for (ix, c) in ann.crossings.iter().enumerate() {
        // The dying piece against the source seam it is a fragment of,
        // through [`retire_fragment`] — the one spelling of "only a
        // SOURCE key is a retirement", shared with the ladder's meridian
        // splits and the ruled band's cap rims. A STRUT is a mid-call
        // entity, not a fragment of anything, and owes no row.
        match host_feet[ix] {
            HostAnchor::Seam {
                rim_side, source, ..
            } => retire_fragment(rec, rim_side, source),
            HostAnchor::Strut { .. } => {}
        }
        if ix != ann.closure {
            retire_fragment(rec, mate_feet[ix].near, mate_feet[ix].source);
        }
        rec.dead.vertices.push(c.vertex);
    }
    rec.bands.push((band_face, band_named));
    Ok((band_face, band_surface, described))
}

/// A mixed rim's band faces with their surfaces and their links, in chain-link order.
type BandFaces<T> = Vec<(FaceKey, Surface<T>, EdgeKey)>;

/// **The mixed rim's carve** ([`MixedRim`]): the annulus walk's moves
/// with one band face per run of links ([`junction::runs`]).
///
/// 1. at each junction, split the edge off the rim between the two
///    mates where the mate trimlines cross it — its rim-side piece will
///    be the section;
/// 2. strut each junction out to its host foot ([`strut_foot`]);
/// 3. `mef` each link's host trim between the struts flanking its arc;
/// 4. `mef` each link's mate trim between the split points at its ends;
/// 5. `kef` each rim arc from the host strip's side, merging its two
///    strips into that link's band face;
/// 6. `kev` each strut from its foot, the junction vertex dying and the
///    split's rim-side piece re-basing onto the host foot, where it runs
///    between the two feet as the section the two bands share; across a
///    cut, the band carries through, that piece dying with the merge of
///    the two strips it separates ([`junction::carry_through`]).
///
/// The edge off the rim is read LIVE at each junction: another band of
/// the same call carving the same mates (the other rim of an extruded
/// wall) has split it already, and its fragment is what meets this rim.
/// Returns each band face with its surface and its run's first link's
/// edge, in run order.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
#[allow(clippy::too_many_lines)]
fn rim_phase_mixed<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    rim: &RimPlan<'_, T>,
    mixed: &MixedRim,
    sources: &SourceFaces,
    (rec, strips): (&mut BlendNaming, &mut Strips<T>),
    (tol, band): (Tol, Band),
) -> Result<(BandFaces<T>, Described<T>), BlendError> {
    let links: Vec<&Link<T>> = rim.chain.links().collect();
    let n = links.len();
    let host = rim.host0();
    let chain_edges: Vec<EdgeKey> = links.iter().map(|l| l.edge()).collect();
    let mut trims = Vec::with_capacity(n);
    let mut halves = Vec::with_capacity(n);
    for l in &links {
        trims.push(junction::mixed_trims(body, l, host)?);
        halves.push(
            host_side_half(body, l, host).ok_or_else(|| {
                unresolved(EntityId::Edge(l.edge()), "a rim arc's host-side half")
            })?,
        );
    }
    // The link whose host-side traversal STARTS at each junction reads
    // that junction (crossing `k` ends link `k`), as the annulus's do.
    let mut starters = Vec::with_capacity(n);
    for c in &mixed.crossings {
        let Some(i) = halves
            .iter()
            .position(|&h| body.get_half_edge(h).is_some_and(|h| h.start == c.vertex))
        else {
            return Err(disagrees(
                EntityId::Vertex(c.vertex),
                "a mixed rim's junction no arc's host-side traversal starts at",
            ));
        };
        starters.push(i);
    }
    let mut readings = Vec::with_capacity(n);
    for (k, (c, &i)) in mixed.crossings.iter().zip(&starters).enumerate() {
        let p = point_of(body, c.vertex)
            .ok_or_else(|| unresolved(EntityId::Vertex(c.vertex), "a rim junction"))?;
        readings.push(junction::read(p, links[i], &trims[i], links[k])?);
    }
    let mut surfaces = Vec::with_capacity(mixed.runs.len());
    for run in &mixed.runs {
        let i = *run.first();
        let at = starters.iter().position(|&s| s == i).map(|k| &readings[k]);
        surfaces.push(junction::band_chart(
            body,
            &run.map(|&i| links[i]),
            at,
            band,
        )?);
    }

    // ---- (1) The mate splits, on the live edge off the rim. ----
    let mut mate_feet: Vec<SplitFragments> = Vec::with_capacity(n);
    for (k, c) in mixed.crossings.iter().enumerate() {
        mate_feet.push(junction::split_mate(
            body,
            c.vertex,
            &chain_edges,
            links[starters[k]].edge(),
            readings[k].mate_foot,
            ExpectedSource {
                source: c.mate_edge,
                chain: chain_edges[0],
            },
            rec,
            tol,
        )?);
    }
    let mate_chord_feet: Vec<(VertexKey, EdgeKey, EdgeKey)> = mate_feet
        .iter()
        .map(|f| (f.vertex, f.near, f.far))
        .collect();

    // ---- (2) The host struts. ----
    let mut host_struts: Vec<(VertexKey, EdgeKey)> = Vec::with_capacity(n);
    for (k, c) in mixed.crossings.iter().enumerate() {
        let created = strut_foot(
            body,
            halves[starters[k]],
            c.vertex,
            readings[k].host_foot,
            "mixed rim host strut mev",
            tol,
        )?;
        host_struts.push((created.vertex, created.edge));
    }
    let host_feet: Vec<VertexKey> = host_struts.iter().map(|(v, _)| *v).collect();

    // ---- (3)+(4) The trims. ----
    let foot_point = |body: &Body<T>, v: VertexKey| {
        point_of(body, v).ok_or_else(|| unresolved(EntityId::Vertex(v), "a mixed rim's foot"))
    };
    let mut host_trims = Vec::with_capacity(n);
    for (i, l) in links.iter().enumerate() {
        let lp = loop_of_half(body, halves[i])
            .ok_or_else(|| unresolved(EntityId::Edge(l.edge()), "a rim arc's host-side loop"))?;
        let ((h1, v1), (h2, v2)) =
            flank(body, lp, |row| row.0 == halves[i], 1, 2)?.ok_or_else(|| {
                disagrees(
                    EntityId::Loop(lp),
                    "this arc's two strut feet around it in the host's loop",
                )
            })?;
        if !(host_feet.contains(&v1) && host_feet.contains(&v2)) {
            return Err(disagrees(
                EntityId::Loop(lp),
                "this arc's two strut feet around it in the host's loop",
            ));
        }
        let spec = trims[i]
            .0
            .spec(foot_point(body, v1)?, foot_point(body, v2)?)
            .ok_or_else(|| {
                unbuilt_geometry(EntityId::Edge(l.edge()), "a mixed rim's host trim arc")
            })?;
        host_trims.push(
            body.mef(
                MefSite::Chords { he1: h1, he2: h2 },
                spec,
                FaceSurface::Inherit,
                tol,
            )
            .map_err(|e| op("mixed rim host trim mef", e))?,
        );
    }
    let mut mate_trims = Vec::with_capacity(n);
    for (i, l) in links.iter().enumerate() {
        let ed = body
            .get_edge(l.edge())
            .ok_or_else(|| unresolved(EntityId::Edge(l.edge()), "a rim arc"))?;
        let mhalf = if ed.he_plus == halves[i] {
            ed.he_minus
        } else {
            ed.he_plus
        };
        let lp = loop_of_half(body, mhalf)
            .ok_or_else(|| unresolved(EntityId::HalfEdge(mhalf), "a rim arc's mate-side loop"))?;
        let (he1, he2) = trim_chords(body, lp, &mate_chord_feet)?;
        let at = |h: HalfEdgeKey| {
            body.get_half_edge(h)
                .and_then(|h| point_of(body, h.start))
                .ok_or_else(|| unresolved(EntityId::HalfEdge(h), "a mate trim's foot"))
        };
        let spec = trims[i].1.spec(at(he1)?, at(he2)?).ok_or_else(|| {
            unbuilt_geometry(EntityId::Edge(l.edge()), "a mixed rim's mate trim arc")
        })?;
        mate_trims.push(
            body.mef(
                MefSite::Chords { he1, he2 },
                spec,
                FaceSurface::Inherit,
                tol,
            )
            .map_err(|e| op("mixed rim mate trim mef", e))?,
        );
    }

    for (i, l) in links.iter().enumerate() {
        for trim in [&host_trims[i], &mate_trims[i]] {
            rec.strip(body, trim, (l.edge(), l.convexity));
        }
    }
    strips.hold(body, rec);
    // ---- (5) Excise each arc from the host strip's side. ----
    for (i, _) in links.iter().enumerate() {
        sources.kef_minted(body, halves[i], "mixed rim kef", tol)?;
    }

    // ---- (6) Each junction passes by its passage ([`junction::pass`]):
    // the strut retires, leaving the section, or the band carries through
    // the cut. Their sections are described after the links' trims
    // below: the description pass reads its certificates in that order,
    // which names the refusal where two would refuse. ----
    let mut sections: Described<T> = Vec::new();
    let band_named = band_identity(rim);
    for (k, c) in mixed.crossings.iter().enumerate() {
        let at = junction::AtJunction {
            vertex: c.vertex,
            strut: host_struts[k].1,
            host_foot: host_feet[k],
            split: &mate_feet[k],
            section: readings[k].section,
            reader: links[starters[k]].edge(),
        };
        junction::pass(
            body,
            c.passage,
            &at,
            &band_named,
            sources,
            &mut sections,
            rec,
            tol,
        )?;
    }

    let mut faces = Vec::with_capacity(mixed.runs.len());
    for (run, surface) in mixed.runs.iter().zip(&surfaces) {
        let face_of = |i: usize| {
            body.face_of_half_edge(mate_trims[i].he_minus)
                .unwrap_or_else(|| {
                    unreachable!(
                        "mixed rim: a mate trim's minus half bounds the strip its `mef` minted, \
                     and the `kef`s above kill the host strips"
                    )
                })
        };
        let face = face_of(*run.first());
        if rim.mates.contains(&face)
            || face == host
            || faces.iter().any(|(f, _, _)| *f == face)
            || run.iter().any(|&i| face_of(i) != face)
        {
            return Err(disagrees(
                EntityId::Face(face),
                "a mixed rim's band face merged into a support or another run's band, or a \
                 run's links into two faces",
            ));
        }
        faces.push((face, surface.clone(), links[*run.first()].edge()));
        junction::name_run(rec, face, &run.map(|&i| links[i].edge()));
    }

    let mut described: Described<T> = Vec::new();
    for (i, l) in links.iter().enumerate() {
        described.push((
            host_trims[i].edge,
            trims[i].0.contact(),
            crate::blend::chain::LinkAt::edge(l.edge()),
        ));
        described.push((
            mate_trims[i].edge,
            trims[i].1.contact(),
            crate::blend::chain::LinkAt::edge(l.edge()),
        ));
        rec.rim_trims
            .push((host_trims[i].edge, l.edge(), RimSide::Host));
        rec.rim_trims
            .push((mate_trims[i].edge, l.edge(), RimSide::Mate));
        rec.dead.edges.push(l.edge());
    }
    described.extend(sections);
    Ok((faces, described))
}

/// Whether `edge` has `v` as one of its endpoints.
pub(super) fn edge_touches<T: Decide>(body: &Body<T>, edge: EdgeKey, v: VertexKey) -> bool {
    halves_of(body, edge).is_some_and(|(hp, hm)| {
        body.get_half_edge(hp).map(|h| h.start) == Some(v)
            || body.get_half_edge(hm).map(|h| h.start) == Some(v)
    })
}

// ------------------------------------------------------------------
// Shared small lookups and the description pass.
// ------------------------------------------------------------------

pub(super) fn point_of<T: Decide>(body: &Body<T>, v: VertexKey) -> Option<Point3<T>> {
    body.get_point(body.get_vertex(v)?.point).copied()
}

pub(super) fn halves_of<T: Decide>(
    body: &Body<T>,
    e: EdgeKey,
) -> Option<(HalfEdgeKey, HalfEdgeKey)> {
    let ed = body.get_edge(e)?;
    Some((ed.he_plus, ed.he_minus))
}

pub(super) fn loop_of_half<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> Option<LoopKey> {
    Some(body.get_half_edge(he)?.parent_loop)
}

// ------------------------------------------------------------------
// The surgery's ONE face-destroying door. Every `kef` in this file and
// in `open/` is `kef_minted`; nothing else calls `Body::kef`
// (`review_fillet_t_r1_probes::every_kef_in_the_blend_surgery_goes_through_the_door`
// is the mechanical pin).
// ------------------------------------------------------------------

/// **Every face of the body the surgery was handed**, read once before
/// the clone is touched, and of those the faces the verdict consumes
/// ([`super::consume`]). It is the door's argument, so there is no
/// second set to build and no wrong one to spell.
pub(super) struct SourceFaces {
    faces: Vec<FaceKey>,
    consumed: Vec<FaceKey>,
}

impl SourceFaces {
    /// The one constructor. Refuses a face-less body under a verdict
    /// with chains: an empty snapshot would make
    /// [`SourceFaces::kef_minted`] vacuous, which is the one way past
    /// that door that shows nowhere. A verdict with no chains kills
    /// nothing, so an empty request on an empty body passes.
    ///
    /// # Errors
    ///
    /// [`BlendError::SurgeryInvariant`] on a body with no faces under a
    /// verdict with a chain — unreachable because the battery resolved
    /// every link's two supports as faces of this body, which is why
    /// the row is the surgery's own and not the input's.
    fn of<T: Decide>(
        source: &Body<T>,
        verdict: &BatteryVerdict<T>,
        consumed: Vec<FaceKey>,
    ) -> Result<Self, BlendError> {
        let mut faces: Vec<FaceKey> = source.faces().map(|(k, _)| k).collect();
        if faces.is_empty() && !verdict.chains.is_empty() {
            return Err(invariant_broken(
                EntityId::Face(FaceKey::default()),
                "the blend surgery snapshotted a source body with no faces",
            ));
        }
        faces.sort_unstable();
        Ok(Self { faces, consumed })
    }

    /// The door once the features are carved: it admits no source face
    /// at all, so only the consuming carve can kill one.
    fn after_consuming(self) -> Self {
        Self {
            faces: self.faces,
            consumed: Vec::new(),
        }
    }

    /// **Kill the face of `dying`, unless it is a face of the source
    /// the verdict does not consume.**
    ///
    /// `kef` kills the face of the half it is given, and every face this
    /// surgery kills is one it MINTED or one of a feature wholly inside
    /// a band's material, which goes with that material
    /// (`super::naming::Retired::faces`). A support shrinks; it does not
    /// die. WHICH half dies stays the carve step's own pick — at most
    /// sites both sides are minted — so what this door adds is the
    /// refusal.
    ///
    /// # Errors
    ///
    /// [`BlendError::SurgeryInvariant`] when the half's face is one the
    /// surgery neither minted nor consumes, or does not resolve;
    /// [`BlendError::Op`] tagged `site` when the operator refuses.
    pub(super) fn kef_minted<T: Decide>(
        &self,
        body: &mut Body<T>,
        dying: HalfEdgeKey,
        site: &'static str,
        tol: Tol,
    ) -> Result<(), BlendError> {
        let f = body.face_of_half_edge(dying).ok_or_else(|| {
            invariant_broken(
                EntityId::HalfEdge(dying),
                "a carve step's dying half does not resolve to a face",
            )
        })?;
        if self.faces.binary_search(&f).is_ok() && self.consumed.binary_search(&f).is_err() {
            return Err(invariant_broken(
                EntityId::Face(f),
                "a carve step was about to kill a face of the SOURCE body; this surgery \
                 kills only faces its own `mef`s minted and those of a feature it consumes",
            ));
        }
        body.kef_minting(dying, tol).map_err(|e| op(site, e))?;
        Ok(())
    }

    /// **Merge a face into its neighbour across one edge**, where the
    /// carve left the two on one stored surface facing one way: the one
    /// move besides [`Self::kef_minted`]'s that may kill a SOURCE face,
    /// since the face it kills is held whole by the one it joins.
    ///
    /// # Errors
    ///
    /// [`BlendError::SurgeryInvariant`] where the two faces are not on
    /// one surface facing one way, or the half does not resolve;
    /// [`BlendError::Op`] where the kill refuses.
    pub(super) fn kef_merging<T: Decide>(
        &self,
        body: &mut Body<T>,
        dying: HalfEdgeKey,
        site: &'static str,
        tol: Tol,
    ) -> Result<(), BlendError> {
        let broken = || {
            invariant_broken(
                EntityId::HalfEdge(dying),
                "a merge's two faces lie on one stored surface facing one way",
            )
        };
        let mate = body
            .get_half_edge(dying)
            .and_then(|h| halves_of(body, h.edge))
            .map(|(a, b)| if a == dying { b } else { a })
            .ok_or_else(broken)?;
        let face = |he| body.face_of_half_edge(he).and_then(|f| body.get_face(f));
        let dying_face = match (face(dying), face(mate)) {
            (Some(x), Some(y)) if x.surface == y.surface && x.sense == y.sense => {
                body.face_of_half_edge(dying).ok_or_else(broken)?
            }
            _ => return Err(broken()),
        };
        // The face the merge kills is the carve's to kill: it is held
        // whole by the one it joins.
        self.allowing(&[dying_face])
            .kef_minted(body, dying, site, tol)
    }

    /// **This door, also open to `faces`**: faces a carve may kill though
    /// they wear a source key, each held whole by what the carve makes of
    /// it (a face merged into its neighbour, or one lying wholly inside
    /// the annulus a contact's two bands replace).
    pub(super) fn allowing(&self, faces: &[FaceKey]) -> Self {
        let mut consumed = self.consumed.clone();
        for &f in faces {
            if let Err(at) = consumed.binary_search(&f) {
                consumed.insert(at, f);
            }
        }
        Self {
            faces: self.faces.clone(),
            consumed,
        }
    }
}

/// **A cut-off arc's window from `p0` to `p1`** on its carrier: `p0`'s
/// parameter within half a turn of the seam, then `p1`'s within half a
/// turn of it ([`Curve3::param_beside`], which reads an enclosure astride
/// the half turn both ways round). With `via`, `p1`'s
/// is read within half a turn of `via`'s, itself within half a turn of
/// `p0`'s: where each end lies less than a half turn from `via`, the
/// window holds `via` and runs one way, whatever its sweep. A read that
/// is not finite is no window.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
pub(super) fn arc_window<T: Decide + Bounds>(
    c: &Curve3<T>,
    p0: Point3<T>,
    via: Option<Point3<T>>,
    p1: Point3<T>,
) -> Option<(T, T)> {
    let t0 = c.param_near(p0, T::zero())?;
    let near = match via {
        Some(v) => c.param_beside(v, t0)?,
        None => t0,
    };
    let t1 = c.param_beside(p1, near)?;
    [t0, t1]
        .iter()
        .all(|t| {
            t.ends()
                .is_some_and(|t| t.lo().is_finite() && t.hi().is_finite())
        })
        .then_some((t0, t1))
}

/// **The stored carrier of `edge`, placed over it from `p0` to `p1`**:
/// windowed at the two ([`arc_window`], through `via` where there is one), and
/// run back where `p1` reads before `p0`, the same locus.
///
/// Where neither way is known to run forward, the gap from the one end to the
/// other is asked (`BlendDecision::EdgeRun`), metered at the carrier's least
/// speed, so its margin is a length. The chord over the gap is no speed here:
/// two ends at one place have neither. A spline reads no parameter at its ends
/// ([`Curve3::param_beside`]), so the least speed is a closed form's, and
/// positive.
///
/// # Errors
///
/// `unread` where an end has no parameter; [`BlendError::BodyNotIntact`] where
/// the two are decided at one place; [`BlendError::Escalated`] where
/// a box does not say which way the edge runs.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn run_between<T: Decide + Bounds>(
    curve: Curve3<T>,
    (p0, via, p1): (Point3<T>, Option<Point3<T>>, Point3<T>),
    edge: EdgeKey,
    unread: &dyn Fn() -> BlendError,
    band: Band,
) -> Result<(Curve3<T>, T, T), BlendError> {
    let window = |c: &Curve3<T>| arc_window(c, p0, via, p1).ok_or_else(unread);
    let forward = |(t0, t1): (T, T)| certified_lo(t1 - t0) > 0.0;
    let ahead = window(&curve)?;
    if forward(ahead) {
        return Ok((curve, ahead.0, ahead.1));
    }
    let back = curve.reversed();
    let behind = window(&back)?;
    if forward(behind) {
        return Ok((back, behind.0, behind.1));
    }
    let least = geom::carrier_speed::speed_inf(&curve);
    classify_reported(
        BlendSite::edge(edge),
        BlendDecision::EdgeRun,
        Margin::metered(ahead.1 - ahead.0, least),
        band,
    )?;
    Err(disagrees(
        EntityId::Edge(edge),
        "a new edge's carrier runs forward neither way between its ends",
    ))
}

/// **A contact arc's circle, and its end parameter from its start**: the
/// short arc (sweep under π) about `center` from foot `p0` to `p1`, the
/// end read as `p1`'s azimuth on the circle nearest a quarter turn.
///
/// A section lies in the plane normal to the spine at its centre (a
/// cylinder band's axis where the junction has one, else a torus band's
/// azimuth there), and its frame is stated in that plane rather than read
/// off the feet, so its normal is the stored axis `plane` where there is
/// one, turned to the arc's side, and the feet's turn otherwise; its seam
/// is the first foot's offset laid into that plane, so the carrier misses
/// the feet by rounding, which the attachment gate reads within the band.
/// The frame is minted, its seam (and, with no stored axis, its normal)
/// decided, each as a length: the seam the first foot's offset, `r`; the
/// normal the feet's turn over the radius, `r·sin` of the sweep, never
/// the turn itself, an area.
///
/// # Errors
///
/// The mint's [`OrthonormalizeError`]: under
/// [`geom_core::OrthoAxis::V`] a first foot at the centre, under
/// [`geom_core::OrthoAxis::U`], with no stored axis, feet in line with it.
pub(super) fn contact_arc_frame<T: Decide>(
    center: Point3<T>,
    radius: Size<T>,
    (p0, p1): (Point3<T>, Point3<T>),
    plane: Option<UnitVec3<T>>,
    band: Band,
) -> Result<(geom::Circle<T>, T), OrthonormalizeError> {
    let (d0, d1) = (p0 - center, p1 - center);
    let turn = d0.cross(d1);
    let frame = match plane {
        Some(n) => {
            let at = frame_about(center, n, d0, band)?.motion();
            geom::Frame::of_motion(&RigidMotion::select_le_zero(
                turn.dot(n.get()),
                at.reversed(),
                at,
            ))
        }
        None => frame_along(center, turn / radius.get(), d0, band)?,
    };
    let circle = geom::Circle::new(frame, radius);
    let end = geom::Conic::azimuth(&circle, p1).near(T::from_f64(core::f64::consts::FRAC_PI_2));
    Ok((circle, end))
}

/// Whether a seam's description is refused by its between-samples
/// certificate, which a seam owes for a fitted carrier: the limit
/// [`UnbuiltEnd::SeamUnread`] tells. Any other refusal of it contradicts
/// the plan and stands as it is.
fn seam_unread(source: &topo::EulerOpError) -> bool {
    matches!(
        source,
        topo::EulerOpError::DescriptionUncertified {
            error: geom_brep::CertifyError::AnalyticRung3(_),
            ..
        }
    )
}

/// The prefer-intrinsic upgrade for one new edge: rebuild the exact
/// carrier and describe it — over the rim arcs' stored carriers as
/// well as over the straight trimlines — as the geometry IS: a seam, a
/// transverse intersection, or a tangential contact locus whose
/// description the must-carry rule decides over the whole edge.
///
/// **A blend trimline is BORN with its intrinsic description**, never a
/// `MappedCurve` pushforward of the construction that happened to
/// produce it: the rolling ball supplies the witness and the initial
/// caches, and nothing else of the construction survives into the
/// geometry. That is what makes an imported fillet's trimline a
/// reconstruction into a variant this kernel already stores and
/// certifies, rather than a taxonomy scramble at adoption time
/// (the rule is `DESIGN.md`'s prefer-intrinsic paragraph under D2).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: reads brackets
// only where ring_clearance and the piece meters do, as selections (DL5(b))
fn attach_contact<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    carrier: ContactCarrier<T>,
    link: LinkAt,
    band: Band,
    tol: Tol,
) -> Result<(), BlendError> {
    let sides = topo::readback::edge_sides(body, edge)
        .map_err(|_| unresolved(EntityId::Edge(edge), "an edge awaiting its description"))?;
    let he_plus = sides.plus.half_edge;
    let (s1, s2) = sides.surfaces();
    let (p0, p1) = {
        let ends = body.edge_vertices(edge);
        let start = ends.and_then(|(v, _)| point_of(body, v));
        let end = ends.and_then(|(_, v)| point_of(body, v));
        match (start, end) {
            (Some(a), Some(b)) => (a, b),
            _ => {
                return Err(unresolved(
                    EntityId::HalfEdge(he_plus),
                    "a described edge's endpoints",
                ));
            }
        }
    };
    let is_seam = matches!(
        carrier,
        ContactCarrier::SeamArc { .. } | ContactCarrier::SeamLine
    );
    let is_section = matches!(
        carrier,
        ContactCarrier::Section { .. } | ContactCarrier::Generator
    );
    let plane = match &carrier {
        ContactCarrier::Section(section) => Some(section.normal),
        _ => None,
    };
    let transverse = matches!(
        carrier,
        ContactCarrier::Chord
            | ContactCarrier::Transverse(_)
            | ContactCarrier::TransverseVia(..)
            | ContactCarrier::Crossing(..)
            | ContactCarrier::Seam { .. }
    );
    let placed = |curve: Curve3<T>, via: Option<Point3<T>>, unread: &dyn Fn() -> BlendError| {
        run_between(curve, (p0, via, p1), edge, unread, band)
    };
    let (curve, t0, t1) = match carrier {
        ContactCarrier::TrimLine(line) => placed(Curve3::Line(line), None, &|| {
            disagrees(EntityId::Edge(edge), "a trimline's end parameter")
        })?,
        ContactCarrier::Chord | ContactCarrier::SeamLine | ContactCarrier::Generator => {
            let (chord, len) = geom::Line::chord(p0, p1);
            (Curve3::Line(chord), T::zero(), len)
        }
        // ONE construction for the three arc kinds, deliberately: a corner
        // arc, a band's slit and a section are the same short arc about a stored
        // centre (sweep < π, so the `atan2` turn is unambiguous), and
        // what differs is the DESCRIPTION they take below and, for a
        // section, the plane its frame is stated in. Byte-identical copies of the geometry would let one
        // drift from the other with nothing to say so.
        ContactCarrier::CornerArc { center, radius }
        | ContactCarrier::SeamArc { center, radius }
        | ContactCarrier::Section(BallSection {
            centre: center,
            radius,
            ..
        }) => {
            // The radius is a minted band's size (its tube, its ring's
            // minor, `r + r` at a corner) or the request's own, minted at
            // the door: a size by construction.
            let radius = Size::new(radius).map_err(|_| BlendError::SurgeryInvariant {
                at: EntityId::Edge(edge),
                detail: "a contact arc's radius is no size, though it is a minted band's or \
                         the request's",
            })?;
            let (circle, end) = contact_arc_frame(center, radius, (p0, p1), plane, band)
                .map_err(carrier_frame_refused(link.site(), EntityId::Edge(edge)))?;
            (Curve3::Circle(circle), T::zero(), end)
        }
        // The plan ran the section forward from one foot to the other;
        // the edge runs whichever way its `he_plus` does.
        ContactCarrier::Transverse(curve) => placed(curve, None, &|| {
            disagrees(EntityId::Edge(edge), "a cut-off arc's end parameter")
        })?,
        ContactCarrier::TransverseVia(curve, via) => placed(curve, Some(via), &|| {
            disagrees(EntityId::Edge(edge), "a wall trim's end parameter")
        })?,
        ContactCarrier::Exact(curve, t0, t1) | ContactCarrier::Crossing(curve, t0, t1) => {
            (curve, t0, t1)
        }
        ContactCarrier::Seam { curve, .. } => {
            let (t0, t1) = (T::zero(), T::one());
            // Which way the edge runs is structure: its ends stand a seam
            // apart, so the nearer one is certain.
            if certified_hi(curve.eval(t0).distance(p0) - curve.eval(t0).distance(p1)) < 0.0 {
                (curve, t0, t1)
            } else {
                (curve.reversed(), -t1, -t0)
            }
        }
    };
    let description = if is_seam {
        if s1 != s2 {
            return Err(disagrees(
                EntityId::Edge(edge),
                "a slit edge's two sides are not one face's surface, so the band did not \
                 close as an annulus",
            ));
        }
        EdgeDescriptionSpec::wrap(s1)
    } else if is_section {
        let (Ok(surf1), Ok(surf2)) = (body.get_surface(s1), body.get_surface(s2)) else {
            return Err(unresolved(EntityId::Edge(edge), "a section's two surfaces"));
        };
        let pair = SurfacePair::new(s1, s2);
        let selector = geom_brep::analytic_shared_row(
            pair,
            [(s1, surf1), (s2, surf2)],
            &curve,
            (t0, t1),
            band,
        )
        // The section IS a row of both charts; what can fail is the
        // pick's reading of it at this scalar, a capability of the
        // reading rather than a contradiction of the carve, so it
        // refuses at the requested link as an unbuilt geometry. The
        // row's certificate checks the pick where the edge is described.
        .ok_or_else(|| {
            unbuilt_geometry(
                link.entity(),
                "a junction's section is not read as a row of both its bands at this tolerance",
            )
        })?;
        EdgeDescriptionSpec::Intersection { pair, selector }
    } else if transverse {
        // The chamfer's edges and the ruled band's cut-off arcs: two
        // surfaces crossing at a definite angle, so the intrinsic
        // description is the plain intersection locus. Calling it a
        // TANGENT intersection would claim normal-parallelism along
        // the locus that the geometry does not have. The description
        // is chosen for what the geometry IS, not for what a later
        // gate would catch. Routed through the tangent branch below
        // instead, a cut-off arc reads `Transverse` at the must-carry
        // rule's first-order gate in either surface order, and that
        // branch refuses it as the surgery contradicting its own
        // routing.
        let witness = curve.mid_point(t0, t1);
        EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(s1, s2),
            selector: geom_brep::CurveSelector::Witness(witness),
        }
    } else {
        // The band meets its support tangentially along the contact
        // locus, and the corner ball meets the band the same way: a
        // definitely-smooth join, whose description is the must-carry
        // rule's to decide over the whole edge
        // (`geom_brep::must_carry_over_edge` — the lane gate, the
        // certification schedule's interior stations and the verdict,
        // in their one home). The rule decides; this site does not
        // argue. Jet-determinate stores the intrinsic tangency,
        // under-determined the conventional pair, in-band refuses
        // typed at the door (D4 ¶3) — never silently either side — and
        // a transverse station refutes this branch's smooth premise,
        // refused as the invariant it breaks.
        let witness = curve.mid_point(t0, t1);
        let (Ok(surf1), Ok(surf2)) = (body.get_surface(s1), body.get_surface(s2)) else {
            return Err(unresolved(
                EntityId::Edge(edge),
                "a described edge's two surfaces",
            ));
        };
        // In-band: a station certifiable as neither — a band a few K·ε
        // in radius, or a corner arc whose extent is the lever —
        // escalated typed as the decision its reading asks (the
        // first-order arm or wedge, or the second-order separation),
        // with that station's own diagnostics, at the link the contact
        // edge belongs to. Refuted: a station reads the join a corner, so this
        // branch's premise — a definitely-smooth join — is refuted by
        // the geometry. The carrier kind routed the edge here, and
        // every kind whose surfaces cross at an angle is routed to the
        // transverse branch above, so that is the surgery
        // contradicting its own routing, announced rather than
        // repaired by storing a description the routing did not
        // choose.
        let escalated = |escalation: geom_brep::MustCarryEscalation| BlendError::Escalated {
            site: link.site(),
            decision: BlendDecision::of_contact(escalation.rung()),
            source: escalation.diag(),
        };
        // Where the conventional description rests (`topo::rest_locus`):
        // a fillet and its support are never one carrier, so a reading
        // in band of one is the surgery contradicting its own routing,
        // as below.
        let rest = topo::rest_locus([s1, s2]);
        let reach = topo::wedge_reach(
            body,
            [sides.plus.face, sides.minus.face],
            &curve,
            (t0, t1),
            band,
        );
        must_carry_description(
            SmoothJoin {
                surfaces: [(s1, surf1), (s2, surf2)],
                carrier: &curve,
                interval: (t0, t1),
                reach: reach.bounds(),
                witness,
            },
            band,
            // No intrinsic tangency demanded (a zero-side station, or an
            // all-positive pair outside the certificate's lane) states
            // the conventional pair over the exact carrier above. Not
            // `Body::describe_at_rest`: that restates the STORED
            // carrier, and what the `mef` stored is the chord scaffold,
            // which for an arc is not the locus.
            escalated,
            |mixed| BlendError::SurgeryInvariant {
                at: EntityId::Edge(edge),
                detail: match mixed {
                    None => {
                        "a contact edge routed as a smooth join reads definitely transverse at \
                         every certification station"
                    }
                    Some(_) => {
                        "a contact edge routed as a smooth join reads definitely transverse at \
                         one certification station and smooth at its neighbour"
                    }
                },
            },
        )?
        .spec(rest)
    };
    body.set_edge_curve(
        edge,
        EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(curve),
            param_start: t0,
            param_end: t1,
        },
        tol,
    )
    // The attachment gate's certification failure reaches the caller
    // typed, as the operator refusal's `DescriptionUncertified` arm.
    .map_err(|e| op("surgery contact edge", e))?;
    Ok(())
}

/// **Every key the birth records name on their source side is a key the
/// caller's body carries** — the two postconditions below, checked on
/// every carve a debug build takes (and the release profile keeps debug
/// assertions on, `Cargo.toml`). Its inputs are the source body and a
/// record with public fields, so a row can hand it a record no carve
/// writes (the tests below).
#[cfg(debug_assertions)]
fn records_rooted<T: Real>(source: &topo::Body<T>, rec: &BlendNaming) {
    // **A retirement names a SOURCE key, in BOTH arenas** —
    // [`Retired`](super::naming::Retired)'s whole meaning, and the one
    // direction of the birth records no output-side walk can see: a key
    // this carve minted and then killed is absent from the result, so a
    // `dead` row naming one is invisible everywhere except against the
    // body the caller handed in. The surgery's epilogue calls this, the
    // one place that still holds both bodies.
    //
    // `test_support::assert_naming_totality`'s direction (b) opens with
    // the same predicate, and this is deliberately not its deletion:
    // that walk runs on the fixtures that call it, this one on EVERY
    // carve a debug build takes, the callers no suite reaches included.
    // The walk's second half — a retired edge does not survive — has no
    // twin here, being a question about the OUTPUT that the output-side
    // walk is the right home for.
    for e in &rec.dead.edges {
        assert!(
            source.get_edge(*e).is_some(),
            "surgery postcondition: a retirement names {e:?}, which the source body \
             does not carry (kernel bug)",
        );
    }
    for v in &rec.dead.vertices {
        assert!(
            source.get_vertex(*v).is_some(),
            "surgery postcondition: a retirement names {v:?}, which the source body \
             does not carry (kernel bug)",
        );
    }
    for f in &rec.dead.faces {
        assert!(
            source.get_face(*f).is_some(),
            "surgery postcondition: a retirement names {f:?}, which the source body \
             does not carry (kernel bug)",
        );
    }
    // **A birth row's SOURCE half names a SOURCE key** — the same
    // predicate over the birth records. A row says which entity of the
    // caller's body an output was minted for, so every key on its source
    // side is one the source body carries; a key this carve minted is
    // absent there, which is how a row naming a mid-call fragment (a
    // seam piece an earlier band of this call split, say) shows up. The
    // output-side walks cannot see it: the name such a row renders is
    // well-formed, just rooted at an entity the caller never had.
    // Exhaustive, so a new row kind cannot join the records without
    // saying here where its source half is; `dead`'s fields are the
    // walk above.
    let BlendNaming {
        blends,
        corners,
        trims,
        feet,
        arcs,
        mitres,
        turn_feet,
        host_feet,
        bands,
        rim_trims,
        rim_feet,
        meridian_splits,
        meridian_remnants,
        slits,
        sections,
        contact_bands,
        contact_trims,
        contact_arcs,
        contact_feet,
        // The fates name source cells by construction: each is a cell the
        // carve read off the source.
        contact_fates: _,
        contact_substitutions: _,
        // Faces of the result, which a cap that two pieces share can be.
        contact_grown: _,
        strips,
        splits,
        grown,
        dead:
            super::naming::Retired {
                faces: _,
                edges: _,
                vertices: _,
            },
        // Written by the epilogue, after these rows are checked.
        edge_joins: _,
        source: _,
    } = rec;
    let edge_sources = blends
        .iter()
        .map(|(_, e)| e)
        .chain(trims.iter().map(|(_, e, _)| e))
        .chain(arcs.iter().map(|(_, _, e)| e))
        .chain(bands.iter().flat_map(|(_, b)| b))
        .chain(rim_trims.iter().map(|(_, e, _)| e))
        .chain(
            meridian_splits
                .iter()
                .flat_map(|(_, e, b)| core::iter::once(e).chain(b)),
        )
        .chain(meridian_remnants.iter().map(|(_, e)| e))
        .chain(splits.iter().map(|s| &s.of))
        .chain(
            slits
                .iter()
                .flat_map(|(_, e, b)| core::iter::once(e).chain(b)),
        )
        .chain(sections.iter().map(|(_, e, _)| e))
        .chain(host_feet.iter().map(|(_, _, e)| e));
    for e in edge_sources {
        assert!(
            source.get_edge(*e).is_some(),
            "surgery postcondition: a birth row names {e:?} as its source, which the \
             source body does not carry (kernel bug)",
        );
    }
    let vertex_sources = corners
        .iter()
        .map(|(_, v)| v)
        .chain(feet.iter().map(|(_, v, _)| v))
        .chain(arcs.iter().map(|(_, v, _)| v))
        .chain(mitres.iter().map(|(_, v)| v))
        .chain(turn_feet.iter().map(|(_, v)| v))
        .chain(host_feet.iter().map(|(_, v, _)| v))
        .chain(rim_feet.iter().map(|(_, v)| v))
        .chain(sections.iter().map(|(_, _, v)| v));
    for support in strips.iter().map(|s| &s.of).chain(grown) {
        assert!(
            source.get_face(*support).is_some(),
            "surgery postcondition: a strip names {support:?} as its support, which the \
             source body does not carry (kernel bug)",
        );
    }
    for v in vertex_sources {
        assert!(
            source.get_vertex(*v).is_some(),
            "surgery postcondition: a birth row names {v:?} as its source, which the \
             source body does not carry (kernel bug)",
        );
    }
    let contact_sources = contact_bands
        .iter()
        .map(|(_, c)| c)
        .chain(contact_trims.iter().map(|(_, c, _)| c))
        .chain(contact_arcs.iter().map(|(_, c)| c))
        .chain(contact_feet.iter().map(|(_, c, _)| c));
    for c in contact_sources {
        assert!(
            c.cells().iter().all(|&cell| match cell {
                topo::Cell::Vertex(v) => source.get_vertex(v).is_some(),
                topo::Cell::Edge(e) => source.get_edge(e).is_some(),
                topo::Cell::Face(f) => source.get_face(f).is_some(),
            }),
            "surgery postcondition: a birth row names {c:?} as its source, whose cells the \
             source body does not carry (kernel bug)",
        );
    }
    let face_sources = trims
        .iter()
        .map(|(_, _, f)| f)
        .chain(feet.iter().map(|(_, _, f)| f))
        .chain(contact_trims.iter().map(|(_, _, f)| f))
        .chain(contact_feet.iter().map(|(_, _, f)| f));
    for f in face_sources {
        assert!(
            source.get_face(*f).is_some(),
            "surgery postcondition: a birth row names {f:?} as its source, which the \
             source body does not carry (kernel bug)",
        );
    }
}

/// The surgery's calls of `reach::sure`, one site per call.
const STRIP_DEPTH: TestSite = TestSite::new(
    "blend_surgery_strip_depth",
    "a cycle's every piece lies surely within the strip",
);
const WITNESS_DEPTH: TestSite = TestSite::new(
    "blend_surgery_witness_depth",
    "a cycle's witness lies surely within the strip",
);
const WITNESS_OFFSET: TestSite = TestSite::new(
    "blend_surgery_witness_offset",
    "a strip witness lies surely ahead of the strip's start",
);
const WITNESS_ACROSS: TestSite = TestSite::new(
    "blend_surgery_witness_across",
    "a strip witness lies surely past the strip's far side",
);
const WEDGE_MARGIN: TestSite = TestSite::new(
    "blend_surgery_wedge_margin",
    "a wedge part's margin reads surely clear",
);
const SETTLE_DEFINITE: TestSite = TestSite::new(
    "blend_surgery_settle_definite",
    "a definite reading beside a touch is surely positive",
);
const GRAZE_CLEAR: TestSite = TestSite::new(
    "blend_surgery_graze_clear",
    "a clip's clearance reads surely positive",
);
const ARC_CLEAR: TestSite = TestSite::new(
    "blend_surgery_arc_clear",
    "an arc lies surely clear of the reach",
);
const ARC_INTO: TestSite = TestSite::new(
    "blend_surgery_arc_into",
    "an arc reaches surely into the band",
);

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Tol;
    use geom_core::{Point3, Vec3};
    use topo::construction::Construct;

    use topo::EdgeKey;

    use super::{BlendError, Breach, rim_trim_circles};
    #[cfg(debug_assertions)]
    use super::{BlendNaming, records_rooted};
    use crate::blend::arms::plane_sphere_blend;
    use crate::test_support::{L, cube};
    use geom_brep::Convexity;

    /// **A half circle's window runs the way its two ends are named**, with
    /// no `via`: each parameter named once, the second about the first. Red
    /// where one is named again, which at half a turn takes the window round
    /// the other half of the circle.
    #[test]
    fn a_half_circles_window_names_each_end_once() {
        use geom::Curve3;
        use geom_core::Size;
        let c = Curve3::circle(
            Point3::new(0.3, -0.7, 1.1),
            Vec3::unit_z(),
            Size::fixture(0.8),
            Vec3::unit_x(),
        );
        let mut rng = test_utils::fuzz::Rng::from_seed(0x4a21);
        for _ in 0..20_000 {
            let v = rng.range(-3.1, 3.1);
            let (p0, p1) = (c.eval(v), c.eval(v + core::f64::consts::PI));
            let t0 = c.param_near(p0, 0.0).unwrap();
            let t1 = c.param_near(p1, t0).unwrap();
            let window = super::arc_window(&c, p0, None, p1).unwrap();
            assert_eq!(
                (window.0.to_bits(), window.1.to_bits()),
                (t0.to_bits(), t1.to_bits()),
                "from {v}"
            );
        }
    }

    /// **A box that does not say which way an arc runs escalates it**: its
    /// members run opposite ways round the circle, and each is placed. Red
    /// where whatever is not known to run forward is run back, and where the
    /// box is told that the body is broken.
    #[test]
    fn an_arc_that_runs_either_way_over_a_box_escalates() {
        use geom::Curve3;
        use geom_core::{Decide, Interval, Size};
        use topo::EdgeKey;
        // bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a row
        // of `run_between`, whose bound this is
        fn placed<T: Decide + geom_core::Bounds>(to: T) -> Result<bool, super::BlendError> {
            let size = Size::one();
            let c = Curve3::circle(Point3::origin(), Vec3::unit_z(), size, Vec3::unit_x());
            let ends = (c.eval(T::zero()), None, c.eval(to));
            let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
            let (edge, unread) = (EdgeKey::default(), || unreachable!("an end is read"));
            let (run, t0, t1) = super::run_between(c.clone(), ends, edge, &unread, band)?;
            assert!(super::certified_lo(t1 - t0) > 0.0, "a run is forward");
            let along = run.deriv(T::zero()).dot(c.deriv(T::zero()));
            Ok(super::certified_lo(along) > 0.0)
        }
        let half = core::f64::consts::PI;
        assert!(placed(half - 0.005).unwrap(), "a member short of it");
        assert!(!placed(half + 0.005).unwrap(), "a member past it");
        let over = |lo: f64, hi: f64| placed(Interval::from_bounds(half + lo, half + hi));
        assert!(over(-0.03, -0.02).unwrap(), "a box short of it");
        assert!(!over(0.02, 0.03).unwrap(), "a box past it");
        let both = over(-0.01, 0.01);
        assert!(
            matches!(
                both,
                Err(super::BlendError::Escalated {
                    decision: super::BlendDecision::EdgeRun,
                    source,
                    ..
                }) if source.margin != geom_core::MarginDiag::INVALID
            ),
            "the box of both: {both:?}"
        );
        let nowhere = placed(0.0);
        assert!(
            matches!(nowhere, Err(super::BlendError::BodyNotIntact { .. })),
            "two ends at one point: {nowhere:?}"
        );
    }

    /// **A contact arc's frame refuses typed where its arc degenerates**:
    /// a first foot at the centre has no seam (`V`), and with no stored
    /// axis no normal either, which is read first (`U`), as feet in line
    /// with the centre have none (`U`); a quarter
    /// arc clear of both mints, its end a quarter turn, with or without
    /// the stored axis, turned to the arc's side either way.
    #[test]
    fn a_contact_arcs_frame_refuses_a_degenerate_arc_and_mints_a_quarter() {
        use geom_core::{OrthoAxis, UnitVec3, UnitVec3Error};
        let band = geom_core::Band::linear(Tol::witness()).expect("the band");
        let c = Point3::new(0.0_f64, 0.0, 0.0);
        let (x, y) = (Point3::new(0.1, 0.0, 0.0), Point3::new(0.0, 0.1, 0.0));
        let refused_under = |r: Result<_, geom_core::OrthonormalizeError>, axis, what: &str| {
            let e = r.err().unwrap_or_else(|| panic!("{what}: minted"));
            assert_eq!(e.axis, axis, "{what}: the axis");
            assert!(
                matches!(e.error, UnitVec3Error::Degenerate),
                "{what}: {:?}",
                e.error
            );
        };
        let z = UnitVec3::exact_z();
        refused_under(
            super::contact_arc_frame(c, geom_core::Size::fixture(0.1), (c, y), Some(z), band),
            OrthoAxis::V,
            "foot at the centre",
        );
        refused_under(
            super::contact_arc_frame(c, geom_core::Size::fixture(0.1), (c, y), None, band),
            OrthoAxis::U,
            "foot at the centre, no axis",
        );
        let opposite = Point3::new(-0.1, 0.0, 0.0);
        refused_under(
            super::contact_arc_frame(c, geom_core::Size::fixture(0.1), (x, opposite), None, band),
            OrthoAxis::U,
            "feet in line",
        );
        for (plane, what) in [(Some(z), "on +z"), (Some(-z), "on -z"), (None, "no axis")] {
            let (circle, end) =
                super::contact_arc_frame(c, geom_core::Size::fixture(0.1), (x, y), plane, band)
                    .unwrap_or_else(|e| panic!("{what}: a quarter arc mints: {e:?}"));
            assert!(
                (end - core::f64::consts::FRAC_PI_2).abs() < 1e-15,
                "{what}: end {end}"
            );
            let w = circle.frame().axis_unit().get();
            assert!(
                w.z > 0.0,
                "{what}: the normal turned to the arc's side, {w:?}"
            );
            let at = geom::Curve3::Circle(circle).eval(end);
            assert!(
                (at - y).norm() < 1e-15,
                "{what}: the arc ends on the second foot, {at:?}"
            );
        }
    }

    /// **A chain or corner whose faces lie in two shells refuses as
    /// not intact, at its edge or vertex.** No valid body has such a
    /// link (tier 1 puts an edge's two faces in one shell), so the row
    /// hands `chain_shell` a link of one grafted cube whose second
    /// support is re-pointed at a face of the other; `corner_shell` is
    /// handed two chains found in different shells meeting at one
    /// vertex.
    #[test]
    fn a_chain_or_corner_across_two_shells_refuses_at_its_site() {
        let mut body = cube(L, Tol::witness());
        let first: Vec<topo::FaceKey> = body.faces().map(|(k, _)| k).collect();
        topo::instance::graft_disjoint_all(&mut body, &cube(L * 0.5, Tol::witness()))
            .expect("the public transplant door accepts a disjoint cube");
        let shell = |f: topo::FaceKey| body.get_face(f).expect("live").shell;
        let mut link = crate::test_support::all_links(&body, Tol::witness())
            .into_iter()
            .find(|l| first.contains(&l.face_a))
            .expect("the first cube has links");
        let foreign = body
            .faces()
            .map(|(k, _)| k)
            .find(|f| !first.contains(f))
            .expect("the graft added faces");
        let (here, there) = (shell(link.face_a), shell(foreign));
        assert_ne!(here, there, "the graft is a second shell");
        let edge = link.edge();
        assert_eq!(
            super::chain_shell(&body, &open_chain(link.clone())).ok(),
            Some(here),
            "an intact link lies in its first support's shell"
        );
        link.face_b = foreign;
        assert!(
            matches!(
                super::chain_shell(&body, &open_chain(link)),
                Err(BlendError::BodyNotIntact { at: topo::EntityId::Edge(e), .. }) if e == edge
            ),
            "the link across shells refuses at its edge"
        );

        let (a, b) = (EdgeKey::default(), edge);
        let v = topo::VertexKey::default();
        let found = |sa, sb| std::collections::BTreeMap::from([(a, sa), (b, sb)]);
        assert!(super::corner_shell(v, &[a, b], &found(here, here)).is_ok());
        assert!(
            matches!(
                super::corner_shell(v, &[a, b], &found(here, there)),
                Err(BlendError::BodyNotIntact { at: topo::EntityId::Vertex(at), .. }) if at == v
            ),
            "a corner met by chains of two shells refuses at its vertex"
        );
    }

    /// **Each breach is a real refusal, rendered as the cause it met.**
    /// A support key that resolves to nothing refuses `Unresolved` at
    /// `chain_shell`; a face whose only cycle is a lone vertex gives
    /// `chord_site` no walk (`Unwalked`); and a link whose second support
    /// sits in another shell resolves, walks, and disagrees with the
    /// chain (`Disagrees`). None is reachable through a public door,
    /// which keeps every body it hands the blend tier-1 and tier-2
    /// valid: these are the sites read on a body that is not.
    #[test]
    fn each_breach_refuses_and_renders_its_own_cause() {
        let tail = "so the body is not intact there. There is no way through";
        let mut body = cube(L, Tol::witness());
        let first: Vec<topo::FaceKey> = body.faces().map(|(k, _)| k).collect();
        let link = crate::test_support::all_links(&body, Tol::witness())
            .into_iter()
            .next()
            .expect("a cube has links");

        let mut stale = link.clone();
        stale.face_b = topo::FaceKey::default();
        let Err(e) = super::chain_shell(&body, &open_chain(stale)) else {
            panic!("a support that does not resolve refuses");
        };
        assert!(
            matches!(
                e,
                BlendError::BodyNotIntact {
                    breach: Breach::Unresolved,
                    ..
                }
            ),
            "a stale support is Unresolved: {e:?}"
        );
        assert!(
            e.render(geom_brep::recourse::Reading::Build)
                .ends_with(&format!("did not resolve, {tail}")),
            "{e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );

        let mut lone = topo::Body::<f64>::new();
        let seed = lone
            .mvfs(geom_core::Point3::origin(), geom_brep::FaceSense::ALONG)
            .expect("mvfs seeds a lone vertex");
        let Err(e) = super::chord_site(&lone, seed.face, |_| true, 0, 1) else {
            panic!("a lone-vertex cycle has no chord site");
        };
        assert!(
            matches!(
                e,
                BlendError::BodyNotIntact {
                    breach: Breach::Unwalked,
                    ..
                }
            ),
            "a cycle that does not walk is Unwalked: {e:?}"
        );
        assert!(
            e.render(geom_brep::recourse::Reading::Build)
                .contains("the walk from ")
                && e.render(geom_brep::recourse::Reading::Build)
                    .ends_with(tail),
            "{e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );

        topo::instance::graft_disjoint_all(&mut body, &cube(L * 0.5, Tol::witness()))
            .expect("the public transplant door accepts a disjoint cube");
        let mut across = link;
        across.face_b = body
            .faces()
            .map(|(k, _)| k)
            .find(|f| !first.contains(f))
            .expect("the graft added faces");
        let Err(e) = super::chain_shell(&body, &open_chain(across)) else {
            panic!("a link across two shells refuses");
        };
        assert!(
            matches!(
                e,
                BlendError::BodyNotIntact {
                    breach: Breach::Disagrees,
                    ..
                }
            ),
            "a link across shells is Disagrees: {e:?}"
        );
        let text = e.render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains("resolved, but its structure disagrees")
                && !text.contains("did not resolve"),
            "{text}"
        );
    }
    fn open_chain(link: super::Link<f64>) -> super::Chain<f64> {
        let (head, tail) = (link.start(), link.end());
        super::Chain::new(
            link,
            Vec::new(),
            Vec::new(),
            super::ChainClosure::Open { head, tail },
        )
    }

    /// The F1 pin: trim selection is by SUPPORT KIND, never by slot.
    /// `classify_arm`'s `(Sphere, Plane)` arm swaps `trim_a`/`trim_b`
    /// so the face↔trim pairing holds — a slot-blind read of `trim_a`
    /// takes the SPHERE circle whenever `he_plus` lies on the cap.
    /// Both slot orders must read back the SAME (plane, sphere)
    /// circles bit-for-bit, and the plane circle is the strictly
    /// wider one (`s` vs `R·s/(R + r)`, the blend's own construction).
    #[test]
    fn trim_selection_is_by_support_kind() {
        // The die's own pip numbers: plane z = 0, pip ball centred
        // 0.05 below it, R = 0.09, blend r = 0.02.
        let blend = crate::test_support::minted_arm(
            plane_sphere_blend(
                Point3::new(0.0_f64, 0.0, 0.0),
                geom_core::UnitVec3::exact_z(),
                Vec3::new(1.0, 0.0, 0.0),
                Point3::new(0.3, -0.2, -0.05),
                0.09,
                geom_core::Size::fixture(0.02),
                geom_brep::FaceSense::AGAINST,
                Convexity::Convex,
                geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
            ),
            crate::blend::BlendKind::Fillet,
            geom_core::Tol::witness(),
        );
        let mut swapped = blend.clone();
        core::mem::swap(&mut swapped.trim_a, &mut swapped.trim_b);
        core::mem::swap(&mut swapped.record.trim_a, &mut swapped.record.trim_b);
        // The edge only names the site of a refusal; this pin takes
        // the Ok arm, so a null key is the honest placeholder.
        let e = EdgeKey::default();
        let a = rim_trim_circles(e, &blend, true).expect("circles");
        let b = rim_trim_circles(e, &swapped, false).expect("circles");
        for ((pa, ra), (pb, rb)) in [(a.0, b.0), (a.1, b.1)] {
            assert_eq!(pa.x, pb.x);
            assert_eq!(pa.y, pb.y);
            assert_eq!(pa.z, pb.z);
            assert_eq!(ra.get(), rb.get());
        }
        assert!(
            a.0.1.get() > a.1.1.get(),
            "the plane trim is the widened (outer) circle: {} vs {}",
            a.0.1.get(),
            a.1.1.get()
        );
        // And the blind read on the swapped blend is exactly the bug
        // the selection retires: it would hand back the sphere trim.
        let blind = rim_trim_circles(e, &swapped, true).expect("circles");
        assert_eq!(
            blind.0.1.get(),
            a.1.1.get(),
            "slot-blind trim_a IS the sphere trim"
        );
    }

    /// **A boundary piece's extremes are its ends' unless the piece
    /// holds the point that realises one, and then the whole
    /// circle's** ([`super::piece_distance`], [`super::piece_along`]),
    /// on the unit circle about the origin in the `xy` plane. Each
    /// arm is reached both ways: an arc that misses the critical point
    /// reads its larger or smaller end, and one that holds it (or a
    /// window of a full turn) reads the whole circle's value — which is
    /// what a rim piece passing its circle's far point would read, a
    /// case no assembly fixture builds. A window stored a turn off the
    /// principal range reads the same as its principal twin.
    #[test]
    fn a_pieces_extremes_are_its_ends_unless_it_holds_the_critical_point() {
        use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
        use geom::Curve3;

        use super::{piece_along, piece_distance};

        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let at = |t: f64| Point3::new(t.cos(), t.sin(), 0.0);
        let close = |a: f64, b: f64, what: &str| {
            assert!((a - b).abs() <= 1e-14, "{what}: {a} vs {b}");
        };
        // Distance from (3, 0): nearest at angle 0 (2), farthest at π (4).
        let c = Point3::new(3.0, 0.0, 0.0);
        let d = |t: f64| (at(t) - c).norm();
        let (near, far) = piece_distance(&circle, (FRAC_PI_4, FRAC_PI_2), c).expect("circle");
        close(
            near,
            d(FRAC_PI_4),
            "an arc missing both reads its nearer end",
        );
        close(far, d(FRAC_PI_2), "and its farther end");
        let (near, far) = piece_distance(&circle, (-FRAC_PI_4, FRAC_PI_4), c).expect("circle");
        close(
            near,
            2.0,
            "an arc holding the nearest point reads the circle's",
        );
        close(far, d(FRAC_PI_4), "its farther end still reads the end");
        let (_, far) =
            piece_distance(&circle, (3.0 * FRAC_PI_4, 5.0 * FRAC_PI_4), c).expect("circle");
        close(
            far,
            4.0,
            "an arc holding the farthest point reads the circle's",
        );
        let (near, _) =
            piece_distance(&circle, (TAU + FRAC_PI_4, TAU + FRAC_PI_2), c).expect("circle");
        close(near, d(FRAC_PI_4), "a window a turn off reads as its twin");
        let (near, far) = piece_distance(&circle, (0.5, 0.5 + TAU), c).expect("circle");
        close(near, 2.0, "a full turn holds every point");
        close(far, 4.0, "a full turn holds every point");
        // Along +y from the origin: highest at π/2, lowest at 3π/2.
        let u = Vec3::new(0.0, 1.0, 0.0);
        let o = Point3::new(0.0, 0.0, 0.0);
        let (low, high) = piece_along(&circle, (0.0, FRAC_PI_4), o, u).expect("circle");
        close(low, 0.0, "an arc missing both reads its lower end");
        close(high, FRAC_PI_4.sin(), "and its higher end");
        let (low, high) = piece_along(&circle, (0.0, 3.0 * FRAC_PI_4), o, u).expect("circle");
        close(
            high,
            1.0,
            "an arc holding the highest point reads the circle's",
        );
        close(low, 0.0, "its lower end still reads the end");
        let (low, _) = piece_along(&circle, (PI, TAU), o, u).expect("circle");
        close(
            low,
            -1.0,
            "an arc holding the lowest point reads the circle's",
        );
        // A segment: the nearest point is the clamped foot, not the
        // carrier's.
        let line = Curve3::line(Point3::new(0.0, 0.0, 0.0), geom_core::UnitVec3::exact_x());
        let (near, far) =
            piece_distance(&line, (1.0, 2.0), Point3::new(0.0, 1.0, 0.0)).expect("line");
        close(near, 2.0_f64.sqrt(), "a segment's near is its clamped foot");
        close(far, 5.0_f64.sqrt(), "and its far its farther end");
        let (low, high) =
            piece_along(&line, (1.0, 2.0), o, Vec3::new(1.0, 0.0, 0.0)).expect("line");
        close(low, 1.0, "a segment's low is an end");
        close(high, 2.0, "and its high the other");
    }

    /// **The support meter reads a piece clipped to a wedge**
    /// ([`super::StripLevel::clearance`]): the quadrant `x, y ≥ 0` of the
    /// annulus `0.25 ≤ ‖p‖ ≤ 0.3`, read against circles of radius `0.1`
    /// and lines beside it, at each scalar.
    ///
    /// - A circle reaching `0.05` into the wedge across the annulus's
    ///   inner edge refuses at its clipped arc's depth, `0.05 − √0.0075`;
    ///   read whole, its depth past the edge `x = 0` is `−0.05`.
    /// - One passing beside the edge `x = 0` clears it by its distance,
    ///   `0.01`. One passing the apex, outside both half-planes, clears
    ///   by the strip's width, `0.05`, where read whole it overlaps the
    ///   annulus; a line passing within the band of the apex does too,
    ///   and one along the edge, `0.05` off the strip's end, by half of
    ///   it.
    /// - A touch of the edge within the band, in the annulus, is a
    ///   [`Reading::Touch`] at its clearance, and escalates; inside the
    ///   annulus it reads clear at its level.
    /// - A segment along `y = −0.27` ending in band short of `x = 0`
    ///   clears by `0.27`, its distance outside `y ≥ 0`, though it
    ///   grazes `x ≥ 0`.
    /// - With a second wedge `x ≤ 0, y ≥ 0` behind the first, the touch
    ///   of the first does not pre-empt the second's refusal at depth.
    /// - A segment ending exactly on `x = 0` reads its end point.
    #[test]
    fn a_piece_beside_a_wedge_reads_clipped_and_a_deciding_touch_escalates() {
        use geom::Curve3;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Band, Bounds, Decide, Interval};

        use super::super::BlendDecision;
        use super::{Latitude, Reading, StripLevel, ring_clearance};

        // bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a unit
        // row generic over the scalar StripLevel::clearance takes, reading brackets only for the
        // midpoint it quotes
        fn row<T: Decide + Bounds>(scalar: &str) {
            let p = |x: f64, y: f64| Point3::new(T::from_f64(x), T::from_f64(y), T::zero());
            let v = |x: f64, y: f64| Vec3::new(T::from_f64(x), T::from_f64(y), T::zero());
            let quadrant = vec![(p(0.0, 0.0), v(0.0, 1.0)), (p(0.0, 0.0), v(1.0, 0.0))];
            let behind = vec![(p(0.0, 0.0), v(0.0, 1.0)), (p(0.0, 0.0), v(-1.0, 0.0))];
            let level = |window| StripLevel {
                centre: p(0.0, 0.0),
                latitude: Latitude::Radial,
                at_trim: T::from_f64(0.25),
                rim_at: T::from_f64(0.3),
                rim_above: true,
                window,
            };
            let one = level(vec![quadrant.clone()]);
            let band = Band::new(1e-9, 1e-8).expect("a band");
            let mid = |m: T| geom_core::mid_param(m.lo(), m.hi());
            let circle = |x: f64, y: f64| {
                let z = Vec3::new(T::zero(), T::zero(), T::one());
                Curve3::circle(
                    p(x, y),
                    z,
                    geom_core::Size::fixture(T::from_f64(0.1)),
                    v(1.0, 0.0),
                )
            };
            let turn = (T::zero(), T::tau());
            let margin =
                |level: &StripLevel<T>, c: &Curve3<T>, w: (T, T), band: Band, what: &str| {
                    match level.clearance(c, w, band).expect("a line or circle reads") {
                        (Reading::Margin(m), false) => mid(m),
                        other => panic!("{scalar} {what}: a margin, got {other:?}"),
                    }
                };
            let close = |got: f64, want: f64, what: &str| {
                assert!(
                    (got - want).abs() < 1e-9,
                    "{scalar}: {what} reads {want}, got {got}"
                );
            };
            close(
                margin(&one, &circle(-0.05, 0.2), turn, band, "into"),
                0.05 - 0.0075_f64.sqrt(),
                "a circle into the annulus, at its clipped arc's depth",
            );
            close(
                margin(&one, &circle(-0.11, 0.275), turn, band, "beside"),
                0.01,
                "a circle beside the wedge, at its distance",
            );
            let apex = Curve3::circle(
                p(-0.1, -0.1),
                Vec3::new(T::zero(), T::zero(), T::one()),
                geom_core::Size::fixture(T::from_f64(0.13)),
                v(1.0, 0.0),
            );
            close(
                margin(&one, &apex, turn, band, "past the apex"),
                0.05,
                "a circle passing the apex, at the strip's width",
            );
            // `x + y = −8e-9`: `8e-9` below `x ≥ 0`'s part, in band, and
            // its window between the edges empty by `1.13e-8`, past it.
            let s = 0.5_f64.sqrt();
            let diagonal = Curve3::line(p(0.0, -8e-9), geom_core::UnitVec3::along(v(s, -s)));
            close(
                margin(
                    &one,
                    &diagonal,
                    (T::from_f64(-1.0), T::one()),
                    band,
                    "apex line",
                ),
                0.05,
                "a line passing within the band of the apex, at the strip's width",
            );
            // Along the edge `x = 0`, 0.05 off the strip's end there: the
            // half of the strip's width, the layer it clears by.
            let along = Curve3::line(p(-3e-9, -4e-9), geom_core::UnitVec3::along(v(-0.2, 1.0)));
            close(
                margin(
                    &one,
                    &along,
                    (T::from_f64(-0.3), T::from_f64(0.45)),
                    band,
                    "along",
                ),
                0.025,
                "a line along the edge past the apex, at half the strip's width",
            );
            let touch = one
                .clearance(&circle(-0.1 - 5e-9, 0.275), turn, band)
                .expect("a circle reads");
            let (
                Reading::Touch {
                    clear: None,
                    touch: t,
                },
                false,
            ) = touch
            else {
                panic!("{scalar}: a touch in the annulus is the reading, got {touch:?}");
            };
            close(mid(t), 5e-9, "the touch, at its clearance");
            let escalated =
                ring_clearance(topo::FaceKey::default(), Convexity::Convex, t, false, band);
            assert!(
                matches!(
                    escalated,
                    Err(BlendError::Escalated {
                        decision: BlendDecision::RingClearance,
                        ..
                    })
                ),
                "{scalar}: the touch escalates, got {escalated:?}"
            );
            close(
                margin(&one, &circle(-0.1 - 5e-9, 0.1), turn, band, "inner touch"),
                0.15,
                "a touch inside the annulus, at its level",
            );
            for (short, band) in [
                (1e-13, band),
                (1e-10, band),
                (1e-7, Band::new(1e-6, 1e-5).expect("the band at ε 1e-6")),
            ] {
                let below = Curve3::line(p(-0.2, -0.27), geom_core::UnitVec3::along(v(1.0, 0.0)));
                let w = (T::zero(), T::from_f64(0.2 - short));
                close(
                    margin(&one, &below, w, band, "below"),
                    0.27,
                    &format!("a segment ending {short} short of x = 0, outside y ≥ 0"),
                );
            }
            let two = level(vec![quadrant, behind]);
            let d = (0.1_f64 + 5e-9).hypot(0.275);
            close(
                margin(&two, &circle(-0.1 - 5e-9, 0.275), turn, band, "behind"),
                d - 0.4,
                "a touch of one wedge beside a refusal in the next, at the refusal's depth",
            );
            let to_edge = Curve3::line(p(-0.2, 0.1), geom_core::UnitVec3::along(v(1.0, 0.0)));
            let w = (T::zero(), T::from_f64(0.2));
            close(
                margin(&one, &to_edge, w, band, "to the edge"),
                0.15,
                "a segment ending on x = 0, at its end point's level",
            );
        }
        row::<f64>("f64");
        row::<Interval>("Interval");
    }

    /// **The boxed reach holds every point of its piece.** An
    /// enumeration over the carriers it serves — an ellipse in both
    /// spellings of its axes (tier 3 does not order `major` and
    /// `minor`, and a STEP `ELLIPSE` stores its semi-axes as given), a
    /// spiric oval and a NURBS curve — each sampled densely over a
    /// window, from a point and a direction in general position.
    #[test]
    fn boxed_reach_holds_every_point_of_its_piece() {
        use std::sync::Arc;

        use geom::{Curve3, NurbsCurve3};
        use geom_core::spline::KnotVector;

        use super::boxed_reach;
        use core::f64::consts::TAU;

        let c = Point3::new(0.3, -1.1, 0.7);
        let u = Vec3::new(1.0, 2.0, -2.0) * (1.0 / 3.0);
        let ellipse = |major: f64, minor: f64| {
            Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(1.0, 0.5, -0.2),
                    Vec3::new(0.0, 0.6, 0.8),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom_core::Size::fixture(major),
                geom_core::Size::fixture(minor),
            ))
        };
        let nurbs = Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(1.0, 2.0, 0.5),
                    Point3::new(2.5, -1.0, 1.0),
                    Point3::new(3.0, 0.5, -0.5),
                ],
                vec![1.0, 2.0, 0.5, 1.0],
            )
            .unwrap(),
        ));
        let spiric = Curve3::Spiric {
            frame: geom::Frame::new(
                Point3::new(-0.5, 0.2, 0.1),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            offset: 0.7,
        };
        for (name, carrier, window) in [
            ("ellipse", ellipse(2.0, 0.5), (0.3, 2.9)),
            ("swapped ellipse", ellipse(0.5, 2.0), (0.3, 2.9)),
            (
                "swapped ellipse, a whole turn",
                ellipse(0.5, 2.0),
                (0.0, TAU),
            ),
            ("spiric", spiric.clone(), (-0.4, 1.7)),
            ("nurbs", nurbs.clone(), (0.2, 0.9)),
        ] {
            let ends = (carrier.eval(window.0), carrier.eval(window.1));
            let (near, far) = boxed_reach(&carrier, window, ends, c, None).expect(name);
            let (low, high) = boxed_reach(&carrier, window, ends, c, Some(u)).expect(name);
            for i in 0..=4096 {
                let t = window.0 + (window.1 - window.0) * f64::from(i) / 4096.0;
                let p = carrier.eval(t);
                let (d, h) = ((p - c).norm(), (p - c).dot(u));
                assert!(
                    near <= d && d <= far,
                    "{name}: distance {d} within [{near}, {far}]"
                );
                assert!(
                    low <= h && h <= high,
                    "{name}: height {h} within [{low}, {high}]"
                );
            }
        }
    }

    /// **A boxed reach is a function of the data it reads**: the piece's
    /// cover is read at the carrier's own scalar, so at `Sym` each of a
    /// reach's four bounds about a parameterized centre re-values, and to
    /// the `f64` bound about the moved centre, never to the bound about
    /// the old centre.
    #[test]
    fn a_boxed_reach_revalues_with_its_centre() {
        use std::sync::Arc;

        use geom::{Curve3, NurbsCurve3};
        use geom_core::spline::KnotVector;
        use geom_core::sym::revalue::revalue;
        use geom_core::sym::with_session;
        use geom_core::{ParamSymbol, Real, Sym, SymBudget};

        use super::boxed_reach;

        type S = Sym<f64>;
        let nurbs = NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 2.0, 0.5),
                Point3::new(2.5, -1.0, 1.0),
            ],
            vec![1.0, 1.0, 1.0],
        )
        .unwrap();
        let sx = ParamSymbol::new(1);
        let budget = SymBudget {
            max_terms: 256,
            max_degree: 16,
        };
        let (revalued, _) = with_session(budget, || {
            let carrier = Curve3::Nurbs(Arc::new(nurbs.fixture_at(S::from_f64)));
            let ends = (carrier.eval(S::zero()), carrier.eval(S::one()));
            let c = Point3::new(
                S::from_f64(-3.0) + S::param(sx, 0.0),
                S::from_f64(0.5),
                S::from_f64(0.25),
            );
            let u = Vec3::new(S::one(), S::zero(), S::zero());
            let window = (S::zero(), S::one());
            let (near, far) = boxed_reach(&carrier, window, ends, c, None).expect("a finite box");
            let (low, high) =
                boxed_reach(&carrier, window, ends, c, Some(u)).expect("a finite box");
            let at = |_: ParamSymbol| Some(0.125);
            [near, far, low, high].map(|v| revalue(v.node(), &at))
        });
        let carrier = Curve3::Nurbs(Arc::new(nurbs));
        let ends = (carrier.eval(0.0), carrier.eval(1.0));
        let reach = |cx: f64| {
            let c = Point3::new(cx, 0.5, 0.25);
            let (near, far) = boxed_reach(&carrier, (0.0, 1.0), ends, c, None).unwrap();
            let (low, high) =
                boxed_reach(&carrier, (0.0, 1.0), ends, c, Some(Vec3::unit_x())).unwrap();
            [near, far, low, high]
        };
        let (moved, stayed) = (reach(-3.0 + 0.125), reach(-3.0));
        for k in 0..4 {
            let v = revalued[k].unwrap_or_else(|| panic!("bound {k} does not re-value"));
            assert!(
                (v - moved[k]).abs() <= 1e-12 && (v - stayed[k]).abs() > 1e-6,
                "bound {k} re-values to {v}, not the moved centre's {} (the old {})",
                moved[k],
                stayed[k]
            );
        }
    }

    /// Review probe (PR 3715): tier 3 certifies an ellipse whose
    /// `minor` exceeds its `major`, and a distance bound built on
    /// `major` alone misses most of the carrier.
    #[test]
    fn band_review_3715_swapped_ellipse_distance_ball_encloses() {
        use geom::Curve3;

        use super::boxed_reach;
        use core::f64::consts::TAU;

        let ellipse = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(0.5),
            geom_core::Size::fixture(2.0),
        ));
        let c = Point3::new(0.0, 0.0, 0.0);
        let ends = (ellipse.eval(0.0), ellipse.eval(TAU));
        let (near, far) = boxed_reach(&ellipse, (0.0, TAU), ends, c, None).expect("a finite box");
        let p = ellipse.eval(core::f64::consts::FRAC_PI_2);
        let d = (p - c).norm();
        assert!(
            near <= d && d <= far,
            "distance {d} of a carrier point outside the bound [{near}, {far}]"
        );
    }

    /// **`ArcReads::arc_misses` is the bracket read it always was**: the
    /// window's start enters only through the window's width, so the
    /// answer is exactly `(past − (tb − ta)).lo() > 0` and
    /// `(τ − past).lo() > 0`, at `f64` and at the interval scalar —
    /// on a far window start with `past` a whole turn (an angle read as
    /// `ta + past` rounds that to the window's far side), and over wide
    /// `ta` brackets (where `ta + past` carries `ta`'s width into the
    /// angle).
    #[test]
    fn misses_is_the_relative_bracket_read() {
        use super::past_misses;
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Bounds, Interval, Real};
        // The former predicate, the oracle every assertion below reads.
        // sole-bounds: payload — a test-side ORACLE inside `misses_is_the_relative_bracket_read`,
        // generic so the f64 and interval lanes are compared against one spelling: the former
        // `ArcReads::arc_misses` predicate, whose bracket reads become the bool one `assert_eq!`
        // compares and stop
        fn old_misses<T: Bounds>(past: T, (ta, tb): (T, T)) -> bool {
            (past - (tb - ta)).lo() > 0.0 && (T::tau() - past).lo() > 0.0
        }
        let tau = core::f64::consts::TAU;
        // The far window start with the point at it: `past` a whole
        // turn, which the arc holds.
        let (ta, tb) = (1e6, 1e6 + 2.0);
        assert!(!past_misses::<f64>(tau, (ta, tb)));
        assert!(!old_misses(tau, (ta, tb)));
        let (tai, tbi) = (Interval::from_f64(ta), Interval::from_f64(tb));
        assert!(!past_misses(Interval::tau(), (tai, tbi)));
        // The domain's ends, sharp and bracketed, against the oracle: a
        // whole turn, a hair short of it, zero and a hair past it.
        for w in [0.0, 1e-300, 2.0, tau.next_down(), tau] {
            let (ta, tb) = (1e6, 1e6 + w);
            for past in [0.0, 1e-300, tau.next_down(), tau] {
                assert_eq!(
                    past_misses::<f64>(past, (ta, tb)),
                    old_misses(past, (ta, tb)),
                    "width {w}, past {past}"
                );
            }
            let (tai, tbi) = (Interval::from_f64(ta), Interval::from_f64(tb));
            for pi in [
                Interval::from_bounds(0.0, 0.0),
                Interval::from_bounds(0.0, 1e-9),
                Interval::from_bounds(tau.next_down(), tau),
                Interval::tau(),
            ] {
                assert_eq!(
                    past_misses(pi, (tai, tbi)),
                    old_misses(pi, (tai, tbi)),
                    "width {w}, past {pi:?}"
                );
            }
        }
        // A deterministic spread of angles in `(0, τ]` and just past
        // either end, at both scalars, over sharp and wide window starts.
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            (seed >> 11) as f64 / (1u64 << 53) as f64
        };
        for i in 0..40_000 {
            let ta = (next() - 0.5) * 2e6;
            let w = next() * 7.0;
            // Every fourth angle sits within a few ulps of an end.
            let past = match i % 4 {
                0 => w * (1.0 + (next() - 0.5) * 1e-15),
                1 => tau * (1.0 - next() * 1e-15),
                _ => next() * tau,
            };
            let tb = ta + w;
            assert_eq!(
                past_misses::<f64>(past, (ta, tb)),
                old_misses(past, (ta, tb)),
                "ta {ta}, tb {tb}, past {past}"
            );
            let wide = next() * 1e-3;
            let tai = Interval::from_bounds(ta - wide, ta + wide);
            let tbi = tai + Interval::from_f64(w);
            let pi = Interval::from_bounds(past, past + next() * 1e-3);
            assert_eq!(
                past_misses(pi, (tai, tbi)),
                old_misses(pi, (tai, tbi)),
                "ta {ta} ±{wide}, width {w}, past {past}"
            );
        }
    }

    /// **The carve's closing postcondition goes red in each of its two
    /// directions** (`records_rooted`): a key of a second body stands
    /// for one the carve minted, which the source body does not carry.
    #[cfg(debug_assertions)]
    fn a_minted_edge() -> EdgeKey {
        cube::<f64>(L, Tol::witness())
            .edges()
            .next()
            .expect("a cube has edges")
            .0
    }

    /// A retirement of a key the carve minted and killed (BLEND unit
    /// 8's defect).
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "which the source body does not carry")]
    fn a_retirement_the_source_never_carried_is_red() {
        let mut rec = BlendNaming::unwritten();
        rec.dead.edges.push(a_minted_edge());
        records_rooted(&topo::Body::<f64>::new(), &rec);
    }

    /// A birth row rooted at a mid-call fragment.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "as its source, which the source body does not carry")]
    fn a_birth_row_rooted_at_a_minted_key_is_red() {
        let e = a_minted_edge();
        let rec = BlendNaming {
            meridian_remnants: vec![(e, e)],
            ..BlendNaming::unwritten()
        };
        records_rooted(&topo::Body::<f64>::new(), &rec);
    }

    /// **The mixed doors refuse a split on one support record and read
    /// one on two as a host junction.**
    ///
    /// A box whose top is split by a chord from the front rim to the back
    /// one, its front rim split there: built as construction state
    /// (`brick`, `split_edge`, `mef_chord`, `describe_at_rest`), never
    /// finished, so the doors are read whatever the at-rest gate says of
    /// a split top. On ONE plane record the two front halves lie on one
    /// support pair; with the chord's new face moved onto a record of its
    /// own (`Rechart`), on two. Predicate 4 reads the junction tangent
    /// both ways, and the open door admits it both ways as a host
    /// junction on the front wall, the two tops its mates: crossed
    /// ([`Passage::Crossing`]) on one record, sectioned on two. A stadium
    /// with the same split top, its closed top rim requested, is a mixed
    /// rim both ways, and both ways meets the mixed rim's own shared-face
    /// refusal, its lid being two faces. A front rim split with no
    /// chord leaves its halves on the same two faces, a pinch, which the
    /// open door refuses typed.
    #[test]
    fn the_mixed_doors_cross_a_split_on_one_record_and_section_it_on_two() {
        use super::super::BlendKind;
        use super::super::admit::OpenBand;
        use super::super::battery::{BlendRequest, run_battery_for};
        use super::super::junction::{JUNCTION_PINCH, Passage};
        use super::{MIXED_RIM_NO_HOST, resolve_rim};
        use geom_core::{Band, Point2};
        use profile::{SketchPlane, test_support::bulge_loop};
        use topo::construction::{MefSite, Rechart};
        use topo::{Body, FaceKey, VertexKey};

        let t = Tol::witness();
        let band = Band::linear(t).expect("the run's linear band");
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        let at = |b: &Body<f64>, v: VertexKey| {
            topo::readback::vertex_point(b, v).expect("a live vertex")
        };
        let faces = |b: &Body<f64>, e: EdgeKey| {
            let ed = b.get_edge(e).expect("a live edge");
            let f = |h| {
                b.get_loop(b.get_half_edge(h).expect("live").parent_loop)
                    .expect("live")
                    .face
            };
            (f(ed.he_plus), f(ed.he_minus))
        };
        // The edges whose two ends both satisfy `on`.
        let edges_on = |b: &Body<f64>, on: &dyn Fn(Point3<f64>) -> bool| -> Vec<EdgeKey> {
            b.edges()
                .map(|(e, _)| e)
                .filter(|&e| {
                    let (u, v) = b.edge_vertices(e).expect("live");
                    on(at(b, u)) && on(at(b, v))
                })
                .collect()
        };
        let split_mid = |b: &mut Body<f64>, e: EdgeKey| {
            let curve = b.get_edge(e).expect("live").curve;
            let (t0, t1) = b
                .get_curve_geom(curve)
                .and_then(|c| c.certified())
                .expect("a certified carrier")
                .params();
            b.split_edge(e, 0.5 * (t0 + t1), t).expect("the rim splits")
        };
        // A chord across `face` between two of its boundary vertices, and
        // the face that now holds the first one's half-edge.
        let chord = |b: &mut Body<f64>, face: FaceKey, va: VertexKey, vb: VertexKey| {
            let from = |b: &Body<f64>, v| {
                b.half_edges()
                    .find(|(_, he)| {
                        he.start == v && b.get_loop(he.parent_loop).expect("live").face == face
                    })
                    .map(|(h, _)| h)
                    .expect("the vertex bounds the face")
            };
            let (he1, he2) = (from(b, va), from(b, vb));
            let made = b
                .mef_chord(MefSite::Chords { he1, he2 }, t)
                .expect("the chord splits the face");
            b.describe_at_rest(made.edge, t)
                .expect("the chord is described");
            b.get_loop(b.get_half_edge(he1).expect("live").parent_loop)
                .expect("live")
                .face
        };
        let recharted = |mut b: Body<f64>, f: FaceKey| {
            let surface = b.face_surface(f).expect("a stored surface").clone();
            let sense = b.get_face(f).expect("live").sense;
            let charts = vec![Rechart::new(surface, f, sense)];
            let carried = b.carried_redescriptions(&charts).expect("the move plans");
            let carried = topo::construction::Redescription::keeping_curves(carried);
            b.set_face_surfaces_describing(charts, &carried, t)
                .expect("the face takes its own record");
            b
        };
        let surface = |b: &Body<f64>, f: FaceKey| b.get_face(f).expect("live").surface;
        let battery = |b: &Body<f64>, edges: &[EdgeKey], size: f64, kind: BlendKind| {
            let req = BlendRequest {
                body: b,
                records: &topo::ContactRecords::default(),
                meets: crate::blend::Meet::edges(edges.to_vec()),
                size: geom_core::Size::fixture(size),
            };
            run_battery_for(&req, band, kind).expect("the battery passes the request")
        };
        let split_vertex = |b: &Body<f64>, edges: &[EdgeKey]| -> VertexKey {
            let (a0, a1) = b.edge_vertices(edges[0]).expect("live");
            let (b0, b1) = b.edge_vertices(edges[1]).expect("live");
            [a0, a1]
                .into_iter()
                .find(|v| *v == b0 || *v == b1)
                .expect("the halves meet")
        };

        // ---- The split-top box, on one record and on two. ----
        let mut boxy: Body<f64> = crate::test_support::brick((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), t);
        let rim = |y: f64| move |p: Point3<f64>| near(p.y, y) && near(p.z, 2.0);
        let (front, back) = (edges_on(&boxy, &rim(0.0))[0], edges_on(&boxy, &rim(2.0))[0]);
        let top = {
            let (f, g) = faces(&boxy, front);
            let (u, v) = faces(&boxy, back);
            if f == u || f == v { f } else { g }
        };
        let (sa, sb) = (split_mid(&mut boxy, front), split_mid(&mut boxy, back));
        let new_top = chord(&mut boxy, top, sa.vertex, sb.vertex);
        let tops: Vec<FaceKey> = boxy
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| surface(&boxy, f) == surface(&boxy, top))
            .collect();
        assert_eq!(tops.len(), 2, "the chord splits the top on one record");
        let two = recharted(boxy.clone(), new_top);
        assert_ne!(
            surface(&two, tops[0]),
            surface(&two, tops[1]),
            "the moved half carries a record of its own"
        );
        for (label, body, one_record) in [("one record", &boxy, true), ("two records", &two, false)]
        {
            let halves = edges_on(body, &rim(0.0));
            assert_eq!(halves.len(), 2, "{label}: the front rim is split in two");
            let v = split_vertex(body, &halves);
            for kind in [BlendKind::Fillet, BlendKind::Chamfer] {
                let verdict = battery(body, &halves, 0.25, kind);
                let [chain] = &verdict.chains[..] else {
                    panic!("{label} {kind:?}: the halves walk into one chain");
                };
                assert_eq!(
                    chain.junctions[0].vertex, v,
                    "{label}: the junction is the split vertex"
                );
                assert_eq!(
                    verdict.joints.len(),
                    1,
                    "{label} {kind:?}: predicate 4 reads the junction tangent"
                );
                let band = OpenBand::admit(body, chain, &verdict.end_faces, &verdict.turns)
                    .expect("the open door admits a host junction");
                let [hj] = band.junctions() else {
                    panic!("{label} {kind:?}: one host junction");
                };
                let mut mates = hj.mates();
                mates.sort_unstable();
                let mut want = tops.clone();
                want.sort_unstable();
                assert_eq!(
                    (hj.vertex(), mates.to_vec()),
                    (v, want),
                    "{label} {kind:?}: hosted on the front wall, the tops its mates"
                );
                let passage = if one_record {
                    Passage::Crossing
                } else {
                    Passage::Section
                };
                assert!(
                    hj.passage() == passage,
                    "{label} {kind:?}: one record is crossed, two are sectioned"
                );
            }
        }

        // ---- The split-top stadium's closed top rim, at the closed door. ----
        let lp = |x: f64, y: f64, bulge: f64| (Point2::new(x, y), bulge);
        let mut stadium = crate::test_support::extruded(
            SketchPlane::xy(),
            vec![bulge_loop(vec![
                lp(-1.0, -0.5, 0.0),
                lp(1.0, -0.5, 1.0),
                lp(1.0, 0.5, 0.0),
                lp(-1.0, 0.5, 1.0),
            ])],
            1.0,
            t,
        );
        let side = |y: f64| move |p: Point3<f64>| near(p.y, y) && near(p.z, 1.0);
        let (south, north) = (
            edges_on(&stadium, &side(-0.5))[0],
            edges_on(&stadium, &side(0.5))[0],
        );
        let lid = {
            let (f, g) = faces(&stadium, south);
            let (u, v) = faces(&stadium, north);
            if f == u || f == v { f } else { g }
        };
        let (sa, sb) = (
            split_mid(&mut stadium, south),
            split_mid(&mut stadium, north),
        );
        let new_lid = chord(&mut stadium, lid, sa.vertex, sb.vertex);
        let lids: Vec<FaceKey> = stadium
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| surface(&stadium, f) == surface(&stadium, lid))
            .collect();
        let rim_of = |b: &Body<f64>| -> Vec<EdgeKey> {
            b.edges()
                .map(|(e, _)| e)
                .filter(|&e| {
                    let (f, g) = faces(b, e);
                    lids.contains(&f) != lids.contains(&g)
                })
                .collect()
        };
        let two = recharted(stadium.clone(), new_lid);
        for (label, body) in [("one record", &stadium), ("two records", &two)] {
            let rim = rim_of(body);
            assert_eq!(rim.len(), 6, "{label}: two arcs and four line halves");
            for kind in [BlendKind::Fillet, BlendKind::Chamfer] {
                let verdict = battery(body, &rim, 0.1, kind);
                let [chain] = &verdict.chains[..] else {
                    panic!("{label} {kind:?}: the rim is one closed chain");
                };
                let got = resolve_rim(body, chain).err();
                assert!(
                    matches!(
                        &got,
                        Some(BlendError::UnsupportedChain { detail, .. })
                            if *detail == MIXED_RIM_NO_HOST
                    ),
                    "{label} {kind:?}: a mixed rim with no one shared face, got {got:?}"
                );
            }
        }

        // ---- A pinch: the front rim split with no chord. ----
        let mut pinch: Body<f64> =
            crate::test_support::brick((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), t);
        let front = edges_on(&pinch, &rim(0.0))[0];
        split_mid(&mut pinch, front);
        let halves = edges_on(&pinch, &rim(0.0));
        for kind in [BlendKind::Fillet, BlendKind::Chamfer] {
            let verdict = battery(&pinch, &halves, 0.25, kind);
            let [chain] = &verdict.chains[..] else {
                panic!("{kind:?}: the halves walk into one chain");
            };
            let got = OpenBand::admit(&pinch, chain, &verdict.end_faces, &verdict.turns).err();
            assert!(
                matches!(
                    &got,
                    Some(BlendError::UnsupportedChain { detail, .. }) if *detail == JUNCTION_PINCH
                ),
                "{kind:?}: halves on the same two faces refuse as a pinch, got {got:?}"
            );
        }
    }
}
