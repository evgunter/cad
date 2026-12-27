//! Booleans, part 1 (M3 PR 4): **reduction + classification across two
//! bodies** — ch. 15 §§15.4–15.6 re-derived under our conventions, with
//! the TOG 1986 second witness supplying the unprinted on-edge
//! machinery (Tables II/III). Scope is BINDING (M3-PLAN PR item 4):
//! reduction sweep, the three ON-sets as contact records
//! (F1/F2), vertex-vertex sector classification, vertex-on-face
//! classification with the ring insertion, on-edge machinery, and
//! paired null-edge insertion with explicit cross-body correspondence
//! keys (F9/F12). [`boolean_reduce`] itself stops there: both operands
//! are functionally untouched and the annotated clones come back in
//! [`BooleanReduction`]. Joining, result generation and the
//! containment fallback are the module's too — they arrived with PR 5
//! and after, and [`BooleanError`] carries their refusals — so a
//! reader deciding what belongs in this file should read the pipeline
//! below, not this paragraph, as its boundary.
//!
//! Pipeline of [`boolean_reduce`]:
//!
//! 1. **Gates**: per-arm since M5 PR 9 (C12.1 —
//!    [`BooleanError::CurvedBooleanUnsupported`] retires per C5 table
//!    arm; every kind but `Approx` passes, `Nurbs` under ∪ only);
//!    each operand is a finished body, so no gate re-reads its tier 2;
//!    **maximal faces (F7)** via the
//!    coincidence ladder — adjacent faces sharing a surface key or with
//!    bit-equal oriented planes ([`geom_brep::plane_eq`]) refuse as
//!    [`BooleanError::NonMaximalFaces`]; *numeric* coplanarity never
//!    triggers the precondition (it is not coincidence; if it bites, it
//!    bites later as a typed escalation — the ladder's honest shape).
//! 2. **Reduction sweep** (`reduce`): edge×face, BOTH directions,
//!    candidate generation through the `bvh` tree since M5 PR 8 (the
//!    tree prunes, predicates decide — `reduce` module docs; the
//!    brute-force scan survives as `SweepStrategy::Idealized` under
//!    the differential suite, behind the `sweep-testing` feature, so
//!    the name is not a link), with `contfv`/`contfp` as typed
//!    trilean case codes. Proper
//!    crossings insert vertices via the certified `split_edge` lane;
//!    edge-on-edge crossings are discovered as edge-face events landing
//!    ON an edge (both edges split → a v-v pair); a line edge lying in
//!    a planar face is read at its ends, its edge-edge events caught
//!    when the edge meets the face's noncoplanar NEIGHBOR faces
//!    (tested), and each of its pieces the face holds is recorded once
//!    both directions have split it.
//!    Every contact the sweep discovers or creates is emitted as a
//!    **contact record** ([`ContactRecords`]), citing the coincidence
//!    that decided it; nothing is ever scanned-for after the fact.
//! 3. **Classification** (`sectors`/`recl`/`tables`/`vtxfac`): v-v
//!    pairs via the all-pairs sector intersection search (Programs
//!    15.7–15.9 re-derived), on-sector reclassification (15.10 in
//!    full), on-edge reclassification (TOG Tables II/III as typed
//!    decision tables); v-on-f pairs via the ch. 14 classifier deltas
//!    (plane := the pierced face's plane, OUT/IN from
//!    [`geom_brep::enters_material`] — never 15.7's printed labels)
//!    plus the null-edge **ring insertion** into the pierced face.
//! 4. **Paired null-edge insertion** (`insert`): per consecutive
//!    surviving crossing-record pair, one null edge in each solid, F9
//!    attributes ([`crate::null::NullEdge`], below ≙ IN, above ≙ OUT)
//!    and explicit A↔B correspondence keys as data
//!    ([`NullEdgePairRecord`]) — never correlated array order
//!    (`ssortnulledges` is engineered out). The 15.11
//!    consecutive-pairing invariant is guarded at runtime (no two pairs
//!    may cross in either neighborhood, and where one nests another in
//!    B's the inner mints after it, at the copy of the innermost fan
//!    that holds it) and stressed by the four-, six- and eight-crossing
//!    fixtures (F12).
//!
//! # The 15.7 sign resolution (F3)
//!
//! Program 15.7 prints `IN = +1` with `s = comp(dot(feq, ref))` — i.e.
//! positive dot ⇒ IN, coherent only for an INWARD feq. TOG §2/§6.1
//! fixes outward normals (our ratified convention), so the printed
//! labeling is the suspect side. We derive from `geom_brep::EntersRead::Enters`:
//! `dot(dir, n_outward) < 0 ⇒ Enters ⇒ IN`; positive ⇒ OUT. Mirror
//! tests pin both directions on brick fixtures.

mod arcs;
mod carrier_cross;
#[cfg(test)]
mod carrier_ladder_rows;
pub(crate) mod carrier_pair;
mod carrier_touch;
pub(crate) mod combine;
mod face_reading;
mod faces_first;
#[cfg(test)]
mod near_parallel_block_rows;
mod stretch_reading;
pub use arcs::ArcOrderRead;
pub use carrier_pair::CarrierWitnessRead;
pub use carrier_touch::CarrierTouchRead;
pub use combine::PlacedGraftError;
pub use edge_join::EdgeJoinRead;
pub use face_reading::FaceReadingRead;
pub use fan::{FanNappeRead, FanRead, FanUnraisedRead};
pub use insert::InsertRead;
pub use join::{GermJoinRead, GermJoinUnraisedRead};
pub use node::{NodeRead, NodeUnraisedRead};
pub use ops::BooleanOpsRead;
pub use ops::interior_cuts::InteriorCutRead;
pub use overlap::OverlapRead;
pub use point_touch::PairTouchRead;
pub use recl::ReclassifyRead;
pub use reduce::factored_crossing::{CrossingsApartRead, FactoredCrossingRead};
pub use reduce::{
    ConeNappeRead, JunctionRead, ReduceUnraisedRead, TouchSheetsRead, VertexFaceRead,
};
pub use section_cert::SectionCertRead;
pub use sectors::{DeclaredSectorRead, SectorPairRead, SectorUnaskedRead};
pub use shell_witness::ShellWitnessRead;
pub use spline_known::SplineKnownRead;
pub use stretch_reading::StretchReadingRead;
pub use trace::TraceRead;
pub use vtxfac::{VertexGlueRead, VertexGlueUnraisedRead};
pub use zip::ZipRead;

geom_core::decisions! {
    /// What the Boolean's own page reads beside its phases.
    pub enum BooleanSiteRead {
        /// A corner's side moved by its slack disagrees with itself.
        CornerSideSlackStraddle,
        /// An edge that the glue's record puts on a face stands clear of the
        /// shared line, in its own face, by more than its tangent stands off
        /// that face.
        RecordedEdgeClear,
        /// Which side of a carrier a face's boundary is on.
        CoverSide,
        /// Which side of a carrier one point of a face's boundary is on.
        CoverPoint,
        /// Two cuts of a tangent line are apart.
        TangentLineRun,
        /// A face's axis is along the contact's.
        TangentRunAxis,
    }
}
geom_core::decisions! {
    /// Whether two faces that touch hold any of the line or circle they
    /// touch along.
    pub enum TouchLocusRead {
        /// Two faces' extents overlap along a tangent line.
        LineOverlap,
        /// A face stands off the circle its carrier would touch the other
        /// along.
        OffTouch,
    }
}
impl refusal_routes::CoincidenceQuestion for crate::ContactVerifyRead {
    fn coincidence(self) -> Coincide {
        match self {
            Self::Touch
            | Self::SecondOrder
            | Self::Opposed
            | Self::Parallel
            | Self::Overlap
            | Self::Independent
            | Self::OffFirst
            | Self::OffSecond
            | Self::Gap => Coincide::Contact,
        }
    }
}
impl refusal_routes::CoincidenceQuestion for TouchLocusRead {
    fn coincidence(self) -> Coincide {
        match self {
            Self::LineOverlap | Self::OffTouch => Coincide::TangentLocus,
        }
    }
}
/// **A pierce's refusal as a rung of the pierce pass's ladder**, by its
/// own standing ([`BooleanError::refusal`]): kept by its kind, or, where
/// it refuses the whole query, stopping the pass with the refusal itself.
fn pierce_rung(e: BooleanError) -> Rung<BooleanError, BooleanError> {
    Rung::refused(e, BooleanError::refusal, core::convert::identity)
}

/// **The pierce pass's refusal after `operand`'s reads** (`boolean_reduce`'s
/// vertex-on-face pass, at its call): A's kept readings are ranked with
/// B's, read by `read` ([`pierces_refused`]); B's are the last run, ranked
/// alone. `read` is asked only for B, and only where A kept a refusal.
///
/// # Errors
///
/// As [`pierces_refused`].
fn pierces_refused_after(
    operand: Operand,
    kept: Evidence<BooleanError>,
    read: impl FnOnce(Operand) -> Result<Evidence<BooleanError>, BooleanError>,
) -> Result<(), BooleanError> {
    pierces_refused(kept, || match operand {
        Operand::A => read(Operand::B),
        Operand::B => Ok(Evidence::default()),
    })
}

/// **The pierce pass's refusal, A's pierces ranked with B's after
/// them** (`boolean_reduce`'s vertex-on-face pass): where one operand's
/// reads kept a refusal, the other's are read too before the pass
/// refuses, so an abort in them (`read_later`'s `Err`) ends the pass
/// first, and otherwise the pass refuses on the ranked one of both runs,
/// the earlier run's on a tie ([`Evidence::then`]). Where nothing was
/// kept the pass goes on, and `read_later` is not read: B's pierces are
/// read after A's are minted.
///
/// # Errors
///
/// The later run's abort, or the ranked kept refusal.
fn pierces_refused(
    kept: Evidence<BooleanError>,
    read_later: impl FnOnce() -> Result<Evidence<BooleanError>, BooleanError>,
) -> Result<(), BooleanError> {
    if kept.is_empty() {
        return Ok(());
    }
    match kept.then(read_later()?).refusal() {
        Some(refused) => Err(refused),
        None => Ok(()),
    }
}

#[cfg(test)]
mod cone_fuzz;
pub mod contact_verify;
mod descent;
#[cfg(test)]
mod describing_rows;
mod discard;
#[cfg(feature = "door-tier3-meter")]
mod door_meter;
pub(crate) mod edge_join;
mod fan;
mod fate;
mod finish;
mod fragments;
mod glue;
#[cfg(test)]
mod glued_pair_rows;
mod holdings;
#[cfg(test)]
mod holdings_rows;
pub(crate) mod insert;
mod join;
#[cfg(any(test, feature = "test-support"))]
pub mod levers;
mod nary;
mod node;
#[cfg(test)]
mod off_touch_rows;
mod ops;
mod overlap;
#[cfg(test)]
mod overlap_touch_rows;
mod pinch;
pub mod probe;
mod point_touch;
pub(crate) mod section_cert;
mod section_table;
#[cfg(test)]
mod section_unbuilt_rows;
#[cfg(test)]
mod shared_run_rows;
#[cfg(any(test, feature = "test-support"))]
mod spline_join_fixtures;
mod spline_known;
#[cfg(any(test, feature = "test-support"))]
pub(crate) use ops::{ChartCache, section_report};
pub(crate) use ops::{boundary_edges, describe_edges};
#[cfg(any(test, feature = "test-support"))]
pub(crate) use ops::{
    no_crossings_certificates, no_crossings_section_report, no_event_section_report,
};
mod material;
#[cfg(test)]
mod node_probe_rows;
#[cfg(test)]
mod parted_merge_rows;
#[cfg(test)]
mod plane_cone_carried_rows;
#[cfg(test)]
mod plane_torus_carried_rows;
#[cfg(test)]
mod r2_probes;
pub(crate) mod recl;
pub(crate) mod records;
pub(crate) mod reduce;
pub(crate) mod refusal_routes;
use refusal_routes::loop_turn_refused;
pub use refusal_routes::{
    AskedReading, BooleanDecision, Coincide, CrossingDecision, DeclarationRead, EndAtFace,
    LeverArm, SectorRung, SelfCheck, Settling, SphereQuestion, WallRung,
};
pub(crate) mod sectors;
mod shell_witness;
mod site;
mod slit;
mod solid_pairs;
pub use slit::EdgeInFaceGap;
#[cfg(test)]
mod standing_rows;
pub mod tables;
#[cfg(test)]
mod torn_hop_rows;
pub mod trace;
pub mod voids;
pub(crate) mod vtxfac;
#[cfg(test)]
mod working_set_rows;
pub(crate) mod zip;

use geom_core::decision::Escalation;
use geom_core::{
    Band, BandError, Bounds, Decide, Indeterminate, KERNEL_DEFECT_ENDING, Margin, MarginDiag,
    NOT_YET_ENDING, Point3, Real, Sign, Tol,
};

use crate::body::Body;
use crate::chord_join::JoinError;
use crate::coincidence::{Cited, Cites};
use crate::contact::GlueClass;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, ShellKey, VertexKey};
use crate::euler::EulerOpError;
use crate::face_boxes::Indexed;
use crate::faces_meet::{FacesMeet, faces_meet, meet_ball};
use crate::line_runs::{FaceUnread, LineRun, line_runs_through_faces, line_through_both_faces};
use crate::live::Proven;
use crate::meeting::{CONIC_EDGES_RECOURSE, CONIC_OUTLINE_RECOURSE, meeting_recourse};
use crate::merge_faces::MergeCoplanarError;
#[cfg(feature = "sweep-testing")]
use crate::sweep_trace::SweepPairs;
use crate::validate::ValidationError;
#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
use geom_brep::CoincidenceMeasure;
use geom_brep::{CarrierDesc, ConsumedExtent, PlaneRung};
use geom_core::ladder::{Answering, Evidence, Rung, climb_evidence};

pub use crate::contain::{
    ArcEndGaps, CONTAINMENT_RAISED, ContainDecision, ContainError, FaceContainment, contfp,
    curved_face_containment, placement_ending, placement_lever, placement_subject,
    unnamed_placement_ending,
};
// The containment component (`contain`, at the crate root) declares
// `CurvedPlacement` and the helper `one_vertex_at`; the engine reads
// them back here under their bare names.
use crate::contain::{CurvedPlacement, one_vertex_at};
pub use descent::{FaceDescent, FaceSource, PartedRegions};
pub use discard::{DiscardRow, LostRegion, LostRegions, LostStretch};
pub use fate::{SubstitutedFace, UncutFace};
// Crate-internal: tier 3's check 11 reads every vertex through the
// join's own predicate.
pub(crate) use edge_join::joinable_at_rest;
pub use edge_join::{
    EdgeJoin, JOIN_LEVER, JOIN_SUBJECT, JoinReading, JoinRefusal, JoinUndecided, SplineFaceUnread,
    is_conventional_vertex, join_covers, joinable_vertices, joined_cell, joined_edge,
};
pub use holdings::{Held, HeldRefusal, Holdings};
pub use join::CompletedPolygonPair;
#[cfg(feature = "sweep-testing")]
pub use join::join_segments_in_order;
pub use nary::{
    Apart, JudgedRow, LostParts, MemberFace, NaryEnd, NaryJudgement, NaryMember, NaryOp,
    NaryPlaced, NaryPlacedRun, NaryRefusal, NaryRun, NaryStep, NaryTaken, nary_boolean,
    nary_boolean_apart, nary_placed,
};
#[cfg(any(test, feature = "test-support"))]
pub use ops::refused_face_kind;
pub use ops::{
    BooleanBody, BooleanNaming, BooleanResult, BooleanResultKind, FusedTool, JoinedPieces,
    KilledSplits, OperandEdge, OperandKeys, PairTaken, Placed, PlacedBooleanError, SettleError,
    Settler, boolean_op_with, boolean_placed, intersect, subtract, union,
};
#[cfg(feature = "sweep-testing")]
pub use ops::{
    CarriedMinted, StagePoints, arm_carried_minted, arm_output_stage_points, take_carried_minted,
    take_output_stage_points,
};
pub use overlap::{
    CarrierRegion, HeldPart, HeldStretch, OverlapRefusal, OverlapUnread, RegionCell, RegionMeeting,
    RegionMeets, region_meeting,
};
pub(crate) use records::incident;
pub use records::{CarryRefusal, Contact, ContactKind, ContactPairError, ContactRecords};
#[cfg(feature = "sweep-testing")]
pub use reduce::PlantedDegradation;
pub use reduce::SweepStrategy;
pub use shell_witness::ShellOrientation;
pub use site::{NarySide, SiteEntry};
pub use zip::Fusions;
#[cfg(feature = "sweep-testing")]
pub use zip::{SharedClass, swap_split_roles, take_shared_points};
// LIB-SEL2 (SELECT-DESIGN §3b; #304 review MINOR-1): THE flush-pair
// verify door — descriptions, oriented sources and the verification
// arm in one function, shared by verify-at-use and the detector's
// candidate-generation mode BY CONSTRUCTION.
pub use crate::side_reader::AimedPair;
pub use crate::solid_contain::{
    PointInSolidError, SolidContainment, SolidFaces, point_in_solid, point_in_solid_faces,
    point_in_solid_of,
};
pub(in crate::boolean) use carrier_pair::{CarrierUse, OneCarrierGlue};
pub use carrier_pair::{
    PairUnread, PairVerdict, SameCarrier, carrier_pair_arm, carrier_pair_decided,
    carrier_pair_relation, cylinder_pair_data, flush_pair_relation, held_pair_decided,
    seated_pair_decided, seated_planes_over_ball,
};
pub use contact_verify::{rest_pair_verdict, tangent_pair_relation};
pub use voids::{
    VoidContainment, VoidEvidence, VoidInsertError, VoidInserted, insert_void, insert_voids,
};

/// **The questions this crate asks through the reader door, in words**
/// ([`geom_core::k_stats::asked`]). A question's answer is the one verdict
/// its readings leave on the record, so where a decision turns this is what
/// a flip report has to say. `geom::FootRead::Found` and
/// `geom_brep::PairWalkRead::Return` have no row: each has the one answer,
/// Zero, so no flip can name it.
const QUESTIONS: &[(geom_core::Predicate, &str)] = &[
    (
        crate::containment::LoopRead::OnPolygon.erased(),
        "whether a point lies on a loop's edges",
    ),
    (
        crate::containment::LoopRead::InPlane.erased(),
        "whether a loop and a point lie in one plane",
    ),
    (
        crate::chart_region::ChartRegionRead::OnBoundary.erased(),
        "whether a point lies on a face's outline",
    ),
    (
        crate::sphere_region::SphereRegionRead::OnBoundary.erased(),
        "whether a point lies on a sphere face's boundary",
    ),
    (
        crate::torus_region::TorusRegionRead::OnBoundary.erased(),
        "whether a point lies on a torus face's boundary",
    ),
    (
        crate::ruled_region::RuledRegionRead::OnBoundary.erased(),
        "whether a point lies on a cylinder or cone face's boundary",
    ),
    (
        crate::rim_wedge::RimWedgeRead::RimExists.erased(),
        "whether two faces end on one circle",
    ),
    (
        crate::offset_nappe::OffsetNappeRead::GroupNappe.erased(),
        "which side of its apex a cone's faces lie on",
    ),
    (
        crate::shell::ShellRead::SidesTurn.erased(),
        "whether both sides of a cut wind round the face's axis",
    ),
    (
        crate::shell::ShellRead::MeetsAxis.erased(),
        "whether a boundary passes through the face's axis",
    ),
    (
        carrier_touch::CarrierTouchRead::OffFace.erased(),
        "whether an edge's touches of a surface all lie off the face",
    ),
    (
        face_reading::FaceReadingRead::BallClear.erased(),
        "whether a face's boundary is clear of a crossing",
    ),
    (
        overlap::OverlapRead::CornerMeets.erased(),
        "whether a corner of one face meets an edge of the other",
    ),
    (
        overlap::OverlapRead::PartsMeet.erased(),
        "whether two lost parts of a face touch",
    ),
    (
        reduce::PieceHeldRead::Held.erased(),
        "whether a face holds a piece of an edge that lies in it",
    ),
    (
        crate::sector_shape::WithinSectorRead::RayWithin.erased(),
        "whether a direction lies within two corners at once",
    ),
    (
        sectors::SectorPairRead::Overlap.erased(),
        "whether two corners in one plane overlap",
    ),
    (
        sectors::SectorPairRead::CrescentOpens.erased(),
        "whether two corners overlap between edges that leave tangent",
    ),
    (
        sectors::SectorPairRead::EndsApart.erased(),
        "whether two edges that run together end apart",
    ),
    (
        insert::InsertRead::CutHeld.erased(),
        "whether one section's run at a corner holds another's cut, nested in it or crossing it",
    ),
    (
        crate::rows::SlitRead::EdgeInFace.erased(),
        "whether an edge on a face's surface runs through the face",
    ),
    (
        ops::interior_cuts::InteriorCutRead::LoopCrosses.erased(),
        "whether a section loop crosses a sphere's meridian",
    ),
    (
        face_reading::FaceReadingRead::WindowHeld.erased(),
        "whether a face reaches a stretch of an edge not placed against its surface",
    ),
    (
        crate::rows::FateRead::RingSide.erased(),
        "which side of a cut across its face a hole lies on",
    ),
    (
        crate::chord_join::ChordJoinRead::RingSide.erased(),
        "which side of a section across its face a hole lies on",
    ),
    (
        crate::rows::SplitFinishRead::ShellSide.erased(),
        "which side of the splitting plane a part lies on",
    ),
    (
        crate::stands::StandsRead::OnShell.erased(),
        "whether two shells of one solid touch",
    ),
    (
        crate::stands::StandsRead::InsideShell.erased(),
        "whether one shell of a solid lies inside another",
    ),
    (
        crate::census::CensusRead::LineHeld.erased(),
        "whether another straight edge overlaps one along its line",
    ),
    (
        crate::census::CensusRead::WedgesOverlap.erased(),
        "whether the solid beside one edge overlaps the solid beside another on the same curve",
    ),
    (
        crate::census::CensusRead::RunShared.erased(),
        "whether two faces' boundaries run together",
    ),
    (
        crate::census::CensusRead::PlanarShared.erased(),
        "whether two flat faces on one plane share interior",
    ),
    (
        crate::census::CensusRead::FacesShared.erased(),
        "whether two faces on one surface share interior",
    ),
    (
        crate::census::CensusRead::PiecesShared.erased(),
        "whether two faces on one surface share interior along their boundaries",
    ),
    (
        crate::census::CensusRead::PlaceMeets.erased(),
        "whether two faces on one surface are found to overlap at a point",
    ),
    (
        crate::census::CensusRead::VertexInside.erased(),
        "whether a corner of one solid lies inside another",
    ),
    (
        crate::census::CensusRead::VertexOutside.erased(),
        "whether a corner of one solid lies outside another",
    ),
    (
        crate::census::CensusRead::PlaceRests.erased(),
        "whether two flat faces are found to rest on each other over an area",
    ),
    (
        geom_brep::MeetRead::Ringed.erased(),
        "whether an edge's end stands where the edge is already found to meet a face's surface",
    ),
    (
        vtxfac::PartnerSideRead::Side.erased(),
        "which side of a face a vertex paired with one on it lies to",
    ),
    (
        vtxfac::PartnerSideRead::Along.erased(),
        "whether a paired vertex's edges run along the face",
    ),
    (
        vtxfac::PartnerSideRead::AlongHow.erased(),
        "how a paired vertex's edges run along the face",
    ),
    (
        geom_brep::SphereFaceRead::PoleSide.erased(),
        "which side of a sphere face's boundary a pole lies on",
    ),
    (
        crate::offset_derive::OffsetDeriveRead::SectionNearer.erased(),
        "which of two curves where two faces meet passes nearer the edge it replaces",
    ),
    (
        geom_brep::PairWalkRead::ReturnEnd.erased(),
        "at which end of an edge a curve comes back to a point of it",
    ),
    (
        shell_witness::ShellWitnessRead::Side.erased(),
        "which side of one solid's boundary part of the other lies on",
    ),
    (
        geom_core::k_stats::DoorRead::Unanswered.erased(),
        "whether a question had an answer at all",
    ),
];

/// What one of this crate's decisions decides, in the words a flip
/// report states in place of the predicate's name (which is routing,
/// kept to `Debug`): a clause with no colon or dash of its own. `None`
/// for a predicate this crate has no words for yet, or does not own.
///
/// A flip report has only the name, so this lookup is by name; a
/// refusal carries its decision and reads the words there
/// ([`BooleanDecision::subject`]). Each row is the words of the one
/// decision every raise of that name is routed to, read from that
/// decision's closed type where it has one. A name raised under two
/// decisions has no words here, since neither decision's words are
/// true of it: `ContainRead::Vertex` (containment's boundary pre-pass,
/// raised as containment's own, as a crossing's, and as a rim's) and
/// `SectorPairRead::Crescent` (the sectors'
/// coincidence where its crescent reads in band, and
/// [`BooleanDecision::ConicBend`] where a bound's bend carries no
/// bound).
#[must_use]
#[deny(clippy::wildcard_enum_match_arm)]
pub fn decision_words(predicate: geom_core::Predicate) -> Option<&'static str> {
    if let Some((_, words)) = QUESTIONS.iter().find(|(name, _)| *name == predicate) {
        return Some(words);
    }
    if let Some(words) = geom_brep::sector_shape::rung_words(predicate) {
        return Some(words);
    }
    if let Some(words) = geom_brep::carrier_pose::decision_words(predicate) {
        return Some(words);
    }
    if let Some(reading) = refusal_routes::PARALLELISMS
        .iter()
        .find(|reading| reading.predicate.erased() == predicate)
    {
        use refusal_routes::OneQuestion as _;
        return Some(reading.predicate.question().subject());
    }
    // `geom_core`'s lever on a dimensionless direction, which the narrow
    // phase's normals read.
    if let Some(arm) = geom_core::decision::Decision::of(predicate) {
        return Some(match arm {
            geom_core::UnitDirection::Arm => {
                "whether the reach a direction is read over has any length"
            }
        });
    }
    // `geom`'s one-carrier reading, the carrier half of a point on a span.
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom::CarrierRead as C;
        return match read {
            C::On | C::OnRestarted | C::Gap | C::Clear | C::Straddle | C::PieceClear | C::Piece => {
                Some("whether a point lies on an edge's carrier")
            }
            // The same walk with a radius, read by the pose alone: whether
            // the window about a crossing misses an edge's span.
            C::PieceClearBy => Some("how two edges' carriers meet"),
            C::Unadmitted | C::Speed | C::OneWay => None,
        };
    }
    // The storing door's admit side (`geom_brep::certify`'s `admit_stored`):
    // a searched crossing checked before it is stored, named for the door
    // that proposed it.
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::StoredRootRead as R;
        return match read {
            R::ConicOn => {
                Some("whether a crossing a conic's search found lies on the face's carrier")
            }
            R::SplineFaceOn => {
                Some("whether a line's crossing a spline face's search found lies on the face")
            }
            R::ConicBracket => Some(
                "whether a conic crosses the face's carrier between the two points its search \
                 closed on",
            ),
            R::SplineCompositeBracket | R::NurbsFoot => None,
        };
    }
    if predicate == VertexGlueRead::NodeCapsParallel.erased() {
        return Some(Coincide::Sectors.subject());
    }
    if predicate == VertexGlueRead::HeldOnCurved.erased() {
        return Some(Coincide::VertexOnFace.subject());
    }
    if predicate == TouchLocusRead::LineOverlap.erased() {
        return Some(Coincide::TangentLocus.subject());
    }
    if predicate == geom_brep::CarrierEqRead::CylAxisParallel.erased() {
        return Some(refusal_routes::CYLINDER_AXES_PARALLEL);
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::ContactRead as R;
        return Some(match read {
            // The one reading of how an edge's faces meet along all of it.
            R::Crossing => "whether an edge's faces cross one way along all of the edge",
            R::Touch => "whether an edge's faces touch along all of the edge",
            R::RulingApex => {
                "which side of a cone's apex an end of a straight edge on the cone lies"
            }
            R::Meridian => "whether a curved edge on a spindle face is one of its meridians",
            R::TouchStraddle => {
                "whether an edge's faces touch along all of the edge at every reach of it"
            }
            R::EndOrder => {
                "whether an edge's faces part one way from an end of the edge where they meet flush"
            }
            R::RowOnPlane => "whether a spline face's edge lies on the plane it meets",
            R::RowRegular => "whether a face leaves its edge in some direction all along it",
            R::ScrewCrossing => {
                "whether a screw's wall crosses its neighbour one way along an edge"
            }
            R::ChangeNormal => {
                "whether a face leaves its edge where the edge turns from convex to concave"
            }
            R::ChangePast => {
                "whether a face keeps to its edge from where the edge turns from convex to \
                 concave to the vertex beside it"
            }
            R::RowOrder => {
                "whether an edge's faces meet alike whichever order their spline pieces end in at \
                 one place on it"
            }
            R::RowPairings => {
                "whether an edge's faces are read where many of their spline pieces end together"
            }
            R::RowWay | R::RowSpan | R::RowSpanKept | R::ScrewWay => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::SessionBoxRead as R;
        return Some(match read {
            R::Reach => "whether a body lies inside the session box",
            R::Point => "whether a point of a body lies past the session box",
            R::StoredReach => {
                "whether a carrier's stored extent lies in the box the rounding reach reads"
            }
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::EdgeFacePose as R;
        return Some(match read {
            R::PlaneOffset | R::PlaneParallel => Coincide::EdgeOnPlane.subject(),
            // A straight edge's pose rung against a plane or a cylinder wall:
            // whether it runs along the plane, or along the wall's axis, and at
            // what offset.
            R::AxisParallel | R::AxisOffset | R::PlaneRun => {
                "whether a straight edge of one solid runs along a face of the other, flat or a \
             cylinder wall's axis"
            }
            R::Clearance
            | R::StoredFrameReach
            | R::GrazeReach
            | R::Kappa
            | R::BellyGraze
            | R::GrazeSide
            | R::Disc
            | R::ConeLead
            | R::ConeOnSurface
            | R::ConeApex
            | R::ConeApexSpread
            | R::ConeDepth
            | R::ConeGraze
            | R::SecondHarmonic
            | R::Noise
            | R::Coaxial
            | R::Constant
            | R::Extreme
            | R::ConicApex
            | R::ConicApexSpread
            | R::TorusTilt
            | R::TorusOffset
            | R::TorusConstant
            | R::Meridian
            | R::TorusPlaneHeight
            | R::ContourResidual
            | R::ContourSide => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::WallRead as R;
        return Some(match read {
            R::Kind => Coincide::Sectors.subject(),
            R::Frame | R::WindowAtEnd => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::PlaneEqRead as R;
        return Some(match read {
            R::Parallel => PlaneRung::Parallel.subject(),
            R::Orient => PlaneRung::Orientation.subject(),
            R::Offset => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::CrossRead as R;
        return Some(match read {
            R::Order | R::Apart => CrossingDecision::Order.subject(),
            R::EndReach => CrossingDecision::OnEdge.subject(),
            R::BracketScalarOrder => return None,
            // A meter, as `EndRunRead::Budget` is: no decision to name.
            R::EndOwed => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::SplineFaceRead as R;
        return Some(match read {
            R::RootsApart => CrossingDecision::Order.subject(),
            R::RootAtEnd => CrossingDecision::OnEdge.subject(),
            R::RootOn => "whether a meeting found on a spline face lies on it",
            R::PastTheBand | R::AtTheEnd | R::PastTheEnd | R::EndFoot => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::CompositeRead as R;
        return Some(match read {
            R::EndStretch | R::RootAtCrease => CrossingDecision::OnEdge.subject(),
            // A crossing's point, or an end's of the edge.
            R::RootOn => "whether a point of a spline edge lies on the face",
            R::PastTheBand
            | R::Divisor
            | R::Slope
            | R::Side
            | R::Weight
            | R::BracketSide
            | R::BracketBand
            | R::Posed => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::LiftRead as R;
        return Some(match read {
            // The storing door's dual side (`geom_brep::curve_face::store`).
            R::Slope => {
                "whether a searched crossing's curve leaves the face's carrier at a slope \
             its tangent can be lifted through"
            }
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::StretchRead as R;
        return Some(match read {
            // The order of a stretch's probes along the edge.
            R::Order => "the order of two places along an edge beside a crossing",
            R::Chord => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::SpanRead as R;
        return Some(match read {
            // `geom_brep::curve_pair`'s span half of the point-on-span reading,
            // which the on-carrier crossing and the boundary pass read
            // (`geom::CarrierRead` is its carrier half, above).
            // A searched crossing's chord to its edge's end, read for every
            // candidate within its reach (`geom_brep::curve_face::Along`).
            R::EndChord | R::EndSide | R::EndStraddle | R::On | R::At | R::Within => {
                CrossingDecision::OnEdge.subject()
            }
            R::WindowHalve
            | R::WindowSpeed
            | R::WindowClear
            | R::Restarted
            | R::Near
            | R::Clear
            | R::ArcNearest
            | R::ArcNoAngle
            | R::PastStraddle
            | R::PastReach
            | R::RunEnd
            | R::PastReachStraddle
            | R::WholeTurn
            | R::WholeTurnStraddle => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::EndRunRead as R;
        return Some(match read {
            // The end rule's run, read on the face's carrier
            // (`geom_brep::curve_face::carrier_distance::run_reading`): whether
            // a crossing is its edge's end's, or one meeting with a place
            // the edge meets the face's boundary
            // (`curve_face::Stored::until`).
            R::Run | R::Nearest | R::OffAxis | R::Plane => CrossingDecision::OnEdge.subject(),
            // A point's distance from the carrier, at an end of an edge or
            // of a run, or either of a run's two: whose it is, the refusal
            // says and not the predicate.
            R::At | R::Off => "whether a point of an edge lies on a face",
            // A run refused by its budget, and the choice of a cone's reading,
            // which refuses nothing.
            R::Budget | R::Apex => return None,
        });
    }
    if <geom_brep::EdgePairPose as geom_core::decision::Decision>::of(predicate).is_some()
        || <geom_brep::PolishRead as geom_core::decision::Decision>::of(predicate).is_some()
    {
        return Some("how two edges' carriers meet");
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use geom_brep::MeetRead as R;
        return Some(match read {
            R::Same | R::Stretch | R::Meets => "how two edges' carriers meet",
            R::Ringed
            | R::PairGap
            | R::EndOff
            | R::Window
            | R::WindowContact
            | R::OverGap
            | R::Order => {
                return None;
            }
            // What an answer says of two conics' meetings, which refuses
            // nothing.
            R::Alike
            | R::Whole
            | R::OnFirst
            | R::OnSecond
            | R::Crosses
            | R::FirstFlank
            | R::SecondFlank => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::solid_contain::SolidPointRead as R;
        return Some(match read {
            R::OnPlane => "which side of a face's plane a point lies on",
            R::Read => "which side of a solid's boundary a point clear of it lies on",
            R::OnSphere => "how far a point lies off a sphere face's carrier",
            R::Beside => "whether a face lies to one side of a ray along its plane",
            R::Clearance => "how far a point lies off the carrier of a face a ray runs along",
            R::Axis => geom_core::DIRECTION_LENGTH_SUBJECT,
            R::PastEveryReach => "whether a point stands past every face of the solid",
            R::WallOutlineReach | R::WallTurnTrue | R::RayConeNappe | R::ConePartialReach => {
                BooleanDecision::CONTAINMENT_UNNAMED.subject()
            }
            R::RayConeIncidence
            | R::RayTorusIncidence
            | R::Advance
            | R::Denom
            | R::Order
            | R::Vertex
            | R::Edge
            | R::EdgeSpan
            | R::Winding
            | R::MetEdgeRepresents
            | R::MetEdgeReaches
            | R::AtInfinityEnclosure => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::tied_vertex::TiedVertexRead as R;
        return Some(match read {
            // Tier 3's tied vertex, which every door's finish reads.
            R::Ray => "whether two edges leave a vertex along one direction",
            R::Sense => "whether two edges along one line leave a vertex the same way",
            R::Curved
            | R::Alike
            | R::LuneWidth
            | R::LuneWidthStraddle
            | R::Parting
            | R::PartingStraddle
            | R::Normal => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::touch_arc::TouchArcRead as R;
        return Some(match read {
            R::InArc => "whether a point of an edge of the body is within the arc of a touch",
            R::StopsInArc => "whether an edge of the body stops within the arc of a touch",
            R::Parts => "how far apart two edges of the body get that touch where they start",
            R::BendsSlowly => "whether two edges of the body bend slowly by the tolerance",
            R::Normal => {
                "whether a face of the body faces the way the plane of a touch on it is read about"
            }
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::boolean::overlap::OverlapRead as R;
        return Some(match read {
            R::CutOrder => "where along an edge its meetings with a face's boundary lie",
            R::Senses => "whether two faces on one carrier face one way",
            // `QUESTIONS`, above.
            R::CornerMeets | R::PartsMeet => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::boolean::reduce::VertexFaceRead as R;
        return Some(match read {
            R::Plane | R::Curved | R::Covered => Coincide::VertexOnFace.subject(),
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::boolean::reduce::TouchSheetsRead as R;
        return Some(match read {
            // The coincidence this name decides.
            R::Part => Coincide::Sectors.subject(),
            R::Straddle => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::FactoredCrossingRead as R;
        return Some(match read {
            R::PlaneSide | R::EndOnPartner => Coincide::VertexOnCurvedFace.subject(),
            R::InBisector => Coincide::EdgeOnCurvedFace.subject(),
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::vertex_section::VertexSectionRead as R;
        return Some(match read {
            R::Side => Coincide::VertexOnSection.subject(),
            R::Sine | R::SineStraddle => {
                "whether a face of the other solid is tangent at a vertex to a face its plane cuts there"
            }
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::euler::VertexJoinRead as R;
        return Some(match read {
            R::Join => "whether two stored points are one point",
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::boolean::vtxfac::VertexGlueUnraisedRead as R;
        return match read {
            R::PierceApexPlane => None,
        };
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::rows::SlitRead as R;
        return Some(match read {
            R::RiderOnCurved
            | R::RiderSpiricOffAxis
            | R::RiderSpiricTwoOvals
            | R::RiderSpiricTwoOvalsFloor => Coincide::EdgeOnCurvedFace.subject(),
            R::RiderWallSide | R::RiderWallBendAcross | R::RiderWallCoplanar => {
                Coincide::Sectors.subject()
            }
            R::PartingOrder | R::PartingOnePoint | R::PartingStraddle => {
                BooleanDecision::PartingOrder.subject()
            }
            R::ClosedDisc => BooleanDecision::ClosedDisc.subject(),
            R::PassAfterLeaving
            | R::PassBeforeArriving
            | R::PassTurn
            | R::PassStraight
            | R::PassStraddle
            | R::PassBend
            | R::PassBendStraddle => BooleanDecision::RiderPass.subject(),
            R::ClosePoleSide
            | R::RiderWallSideStraddle
            | R::RiderWallBendAcrossStraddle
            | R::EdgeInFace => {
                return None;
            }
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::boolean::sectors::SectorPairRead as R;
        return Some(match read {
            // Where an edge leaving a shared vertex goes past it against a face
            // of the other solid (`curve_face::carrier_distance::departure`), and
            // which way the face's carrier faces there.
            R::FaceDeparture | R::DepartureSense => Coincide::SectorSide.subject(),
            R::Wall | R::WallDeparture | R::CutOnRay | R::RunsIntoBend => {
                Coincide::Sectors.subject()
            }
            R::GermTiePlane
            | R::CrescentAcross
            | R::Crescent
            | R::RunAhead
            | R::BoundsParallel
            | R::EdgesCollinear
            | R::CrescentOpens
            | R::EndsApart
            | R::Overlap => return None,
        });
    }
    if let Some(sectors::SectorUnaskedRead::DividerSection) =
        geom_core::decision::Decision::of(predicate)
    {
        return Some(Coincide::Sectors.subject());
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::sector_shape::WithinSectorRead as R;
        return Some(match read {
            R::Within => Coincide::Sectors.subject(),
            R::RayWithin | R::PartnerTilt | R::PartnerTiltStraddle | R::WithinStraddle => {
                return None;
            }
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::boolean::insert::InsertRead as R;
        return Some(match read {
            R::MovedRay => Coincide::Sectors.subject(),
            R::BesideFlush | R::SharedCutOrder | R::GermLine | R::CutHeld => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::boolean::fan::FanRead as R;
        return Some(match read {
            R::Side | R::Coaxial | R::OneCone | R::Meet | R::BoundsAlong => {
                Coincide::Sectors.subject()
            }
            R::Parallel | R::SheetsParallel | R::ShareApex => return None,
        });
    }
    if let Some(fan::FanNappeRead::Nappe) = geom_core::decision::Decision::of(predicate) {
        return Some(Coincide::Sectors.subject());
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::boolean::join::GermJoinRead as R;
        return Some(match read {
            R::ConesShareApex | R::ApexCoaxial => Coincide::Section.subject(),
            R::FootSpeed
            | R::Chord
            | R::FootTravel
            | R::LineTravel
            | R::Nearest
            | R::OnRuling
            | R::ShareApex
            | R::FootHeading
            | R::FootAhead
            | R::EdgeHeading
            | R::Facing => return None,
        });
    }
    if let Some(read) = <BooleanOpsRead as geom_core::decision::Decision>::of(predicate) {
        return Some(refusal_routes::OneQuestion::question(read).subject());
    }
    if let Some(ReduceUnraisedRead::PieceMidpointAtEnd) =
        geom_core::decision::Decision::of(predicate)
    {
        return Some("whether a short piece of an edge has its midpoint at its end");
    }
    if let Some(join::GermJoinUnraisedRead::PlaneNormal) =
        geom_core::decision::Decision::of(predicate)
    {
        return Some(geom_core::DIRECTION_LENGTH_SUBJECT);
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::rows::FateRead as R;
        return Some(match read {
            R::Corner
            | R::WedgeAfterLeaving
            | R::WedgeBeforeArriving
            | R::WedgeTurn
            | R::WedgeStraight
            | R::WedgeStraddle
            | R::CornerStraddle
            | R::WedgeBend
            | R::WedgeBendStraddle => Coincide::Sectors.subject(),
            R::RingSide => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::census::CensusRead as R;
        return Some(match read {
            // The census's edge-edge reading, which the result gate takes of
            // the result and ∖ of an operand part it reverts unjoined
            // (`census::collinear_overlaps`).
            R::EdgesParallel => "whether two straight edges of one solid are parallel",
            R::EdgesLineGap => "whether two straight edges of one solid lie on one line",
            R::SpanOrder => "the order of two points along a straight edge",
            R::EdgesOverlap => "whether two edges on one line overlap along a length",
            R::EdgesShareRun | R::RunStart | R::RunStop => {
                "whether two straight edges lie along each other over a length"
            }
            R::EdgesMeet => "whether two straight edges meet between their ends",
            R::SharesInterior => "whether two faces on one carrier share interior",
            R::RestsOverArea => "whether two faces on one plane rest on each other over an area",
            R::OffSurface => "whether a point of one face lies off another face's surface",
            R::OneWay => "whether two faces near one surface face the same way",
            // The census's other readings, which a finish's tier 3′ takes of
            // the whole body.
            R::VertexVertex => "whether two vertices of the body lie at one point",
            R::VertexCurvedEnd => {
                "whether a vertex of the body lies at an end of a curved edge of it"
            }
            R::VertexFace => "how far a vertex of the body lies off the plane of a face of it",
            R::EdgeFace => {
                "how far an end of an edge of the body lies off the plane of a face of it"
            }
            R::EdgeFaceSide => "which side of a face's plane an end of an edge lies on",
            R::EdgesGap => "how near a straight edge of the body comes to the line of another",
            R::EdgesSpan => {
                "how far an end of a straight edge of the body stands from the line of another"
            }
            R::EdgesBeside => {
                "whether a straight edge of the body lies beyond an end of another along it"
            }
            R::BoundEnd => "whether a point on an edge of the body lies at one of its ends",
            R::BoundVertex => "whether a vertex of a face lies at a point on an edge of the body",
            R::SpanGap => "whether two cuts along an edge of the body lie apart",
            R::HeldRun | R::RunBeneath | R::CellHeld | R::CellSide => {
                "whether a face holds a run of an edge a contact record places in it"
            }
            R::ArcCutOrder => "the order of two points along a curved edge",
            R::ArcPiece => "whether a piece of a curved edge between two cuts has any length",
            R::CrossChord => "whether a boundary edge of a face has any length",
            R::CrossArcSpan | R::CrossArcStraddle | R::CrossArcWound => {
                "where an edge of the body crosses an arc bounding a face of it"
            }
            R::CurvedResidual => "whether a straight edge of the body lies on a curved face of it",
            R::SheetRun => {
                "whether a face of the body runs as far from a straight edge on it as the edge is long"
            }
            R::WallOver => {
                "which way over a face of the body a wall of a straight edge lying in that face leans"
            }
            R::WallSide => {
                "which side of a face of the body a wall of a straight edge lying in that face stands on"
            }
            R::WallParts => {
                "how far a wall of a straight edge lying in a face of the body parts from that face \
             before it bends back"
            }
            R::WallBack | R::WallBackOn | R::WallBackAt => {
                "whether a wall of a straight edge lying in a face of the body meets that face again"
            }
            R::PierceLever => {
                "where the line of an edge of the body crosses the plane of a face of it"
            }
            R::ConfinedCarrier => {
                "whether the point where two faces' boundary edges cross lies on the faces' shared \
             carrier"
            }
            R::UnreadShadow | R::UnreadShadowEnd => {
                "whether a reading left undecided lies where a touch already found lies"
            }
            R::OpposedSink | R::OpposedSinkCorner => {
                "how deep a flat face of the body sinks into a part it faces on near one plane"
            }
            R::CornerOffPlane => {
                "how far a corner of a flat face of the body lies off the plane of another"
            }
            R::UnreadSlab => {
                "whether two flat faces of the body on near one plane share area thicker than the \
             tolerance"
            }
            R::OverlapCornerAfterLeaving | R::OverlapCornerStraddle => {
                "how the corners of two faces of the body on one carrier overlap where they meet"
            }
            R::AlignedAxialOverlap => {
                "whether two faces of the body on one cylinder overlap along its axis"
            }
            R::RaysNear | R::RaysRound => "how two edges of the body leave a point",
            R::ConfirmVertices => "whether two vertices a contact record names lie at one point",
            R::ConfirmVertexFace => "whether a vertex a contact record names lies inside its face",
            R::ConfirmEdgeFace => {
                "whether an edge a contact record names meets its face where the record says"
            }
            R::BackstopGap
            | R::BackstopContainment
            | R::LineHeld
            | R::WedgesOverlap
            | R::RunShared
            | R::PlanarShared
            | R::FacesShared
            | R::PiecesShared
            | R::PlaceMeets
            | R::PlaceRests
            | R::VertexInside
            | R::VertexOutside => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::census::LineWedgeRead as R;
        // The line's wedges the result gate reads (`census::line_wedges`),
        // tier 3's pinch-corner reading under names of its own.
        return Some(match read {
            R::AfterLeaving
            | R::BeforeArriving
            | R::Turn
            | R::Straight
            | R::Straddle
            | R::Bend
            | R::BendStraddle => BooleanDecision::LineWedges.subject(),
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::census::point::PointTouchRead as R;
        return Some(match read {
            R::Gap | R::Centre | R::Radii | R::Kappa => {
                "whether two curved faces of the body touch at a point"
            }
            R::KappaOnLine => {
                "how sharply an edge of the body bends away from a face that it touches at a point"
            }
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::CensusSpeedRead as R;
        return Some(match read {
            R::Highest | R::Floor => {
                "whether a curved edge of the body is long enough to read along at this tolerance"
            }
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::query::PoseQueryRead as R;
        return Some(match read {
            R::UnitNorm => geom_core::DIRECTION_LENGTH_SUBJECT,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::separating::SeparatingRead as R;
        return Some(match read {
            R::Axis | R::Normal => geom_core::DIRECTION_LENGTH_SUBJECT,
            R::Gap | R::Apart | R::NoDeeper => {
                "how far apart two faces lie along a direction that turns with them"
            }
            // Off the log (ledger row F61): no refusal carries it.
            R::SameAxis => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::face_normal::FaceNormalRead as R;
        return Some(match read {
            R::OnChart | R::OnCone => BooleanDecision::PierceOnFace.subject(),
            R::OffAxis => "whether a point of a cone face stands clear of the cone's axis",
            R::AtApex => "whether a point of a cone face near its axis is the cone's apex",
            R::OffLocus => {
                "whether a point stands clear of the locus where a face's carrier has no one \
             nearest point: a cylinder's axis, a sphere's centre, or a cone's apex plane"
            }
            R::OnSpline => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::contain::ContainRead as R;
        return Some(match read {
            R::ArcEndVertex | R::CurvedCarrier => BooleanDecision::CONTAINMENT_UNNAMED.subject(),
            R::PlaneCarrier
            | R::Vertex
            | R::EdgeLength
            | R::Edge
            | R::EdgeSide
            | R::EdgeAdvance
            | R::ArcSpan
            | R::ArcStraddle
            | R::ArcWound
            | R::SpiricEnd
            | R::SpiricClear
            | R::SpiricOn
            | R::SpiricLeaf
            | R::SplineEnd
            | R::SplineClear
            | R::SplineOn
            | R::SplineLeaf => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::sphere_region::SphereRegionRead as R;
        return Some(match read {
            R::Read
            | R::Arm
            | R::Component
            | R::At
            | R::Order
            | R::Cross
            | R::ArcSpan
            | R::ArcStraddle
            | R::ArcWound
            | R::SplineEnd
            | R::SplineClear
            | R::SplineOn
            | R::SplineLeaf => BooleanDecision::CONTAINMENT_UNNAMED.subject(),
            R::Parallel | R::Corner | R::OnBoundary => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::torus_region::TorusRegionRead as R;
        return Some(match read {
            R::OnBoundary
            | R::Read
            | R::Component
            | R::At
            | R::Corner
            | R::Order
            | R::Cross
            | R::ArcSpan
            | R::ArcStraddle
            | R::ArcWound
            | R::SpiricEnd
            | R::SpiricClear
            | R::SpiricOn
            | R::SpiricLeaf
            | R::SplineEnd
            | R::SplineClear
            | R::SplineOn
            | R::SplineLeaf
            | R::FrameRadius => BooleanDecision::CONTAINMENT_UNNAMED.subject(),
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::ruled_region::RuledRegionRead as R;
        return Some(match read {
            R::OnBoundary
            | R::Read
            | R::SplineEnd
            | R::SplineClear
            | R::SplineOn
            | R::SplineLeaf
            | R::Frame
            | R::Nappe
            | R::Component
            | R::At
            | R::End
            | R::Corner
            | R::Order
            | R::Cross
            | R::ArcSpan
            | R::ArcStraddle
            | R::ArcWound
            | R::SplineNappe
            | R::EdgeLength
            | R::Edge => BooleanDecision::CONTAINMENT_UNNAMED.subject(),
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::containment::LoopRead as R;
        return Some(match read {
            R::PolygonRead
            | R::ArcRead
            | R::PolygonSegment
            | R::PolygonBoundary
            | R::PolygonSide
            | R::PolygonAdvance
            | R::PolygonArm
            | R::Segment
            | R::Boundary
            | R::Side
            | R::Advance
            | R::ArcArm
            | R::ConicSpan
            | R::ConicStraddle
            | R::ConicWound
            | R::ConicAdvance
            | R::SpiricEnd
            | R::SpiricClear
            | R::SpiricOn
            | R::SpiricLeaf
            | R::SplineEnd
            | R::SplineClear
            | R::SplineOn
            | R::SplineLeaf
            | R::SplineSide
            | R::SplineTurn
            | R::SplineAdvance => BooleanDecision::CONTAINMENT_UNNAMED.subject(),
            R::Plane | R::Query | R::OnPolygon | R::InPlane => return None,
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::spline_region::SplineRegionRead as R;
        return Some(match read {
            R::Carrier => "how far a point lies off a spline face's carrier",
            R::Ball => "how far a point lies from every point of a spline face",
        });
    }
    if let Some(read) = geom_core::decision::Decision::of(predicate) {
        use crate::spline_trim::SplineTrimRead as R;
        return Some(match read {
            R::Arm | R::Clear | R::Side => {
                "whether a point of a spline face's carrier lies clear of the face's trim"
            }
        });
    }
    if let Some(crate::side_reader::SideAtInfinityRead::Side) =
        geom_core::decision::Decision::of(predicate)
    {
        return Some("which side of a selection of faces lies outside every face");
    }
    None
}

/// Which regularized boolean is being computed — threaded through the
/// classifier because on-case lumping (Eq. 15.3) is op-dependent.
///
/// `Hash`/`Ord` are derived because this is also the DOCUMENT layer's
/// operation (re-exported, never re-minted), where a node's fields are
/// keyed and ordered. Ordering is declaration order and carries no
/// meaning — nothing may read it as a ranking of the operations.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BooleanOp {
    /// A ∪* B.
    Union,
    /// A ∩* B.
    Intersect,
    /// A ∖* B.
    Subtract,
}

impl BooleanOp {
    /// **Whether this operation's result holds `operand`'s faces turned
    /// inside out**: a subtract's holds its tool's (B's), since the cut
    /// keeps the tool's boundary with its material on the other side.
    /// The one rule every reading of a subtract's faces against a tool's
    /// follows: the pair's holdings, and the n-ary fold's holdings and
    /// given verdicts (`nary::NaryOp::holds_turned`).
    pub(in crate::boolean) fn holds_turned(self, operand: Operand) -> bool {
        self == Self::Subtract && operand == Operand::B
    }

    /// **Every operation this enum names**, in declaration order — the
    /// one enumeration, owned where the exhaustive matches live.
    ///
    /// A list cannot be derived from a match in safe Rust, so SOMEONE
    /// writes it by hand; the only question is where. Written here, it
    /// sits in the crate whose exhaustive matches over `BooleanOp`
    /// (`finish::kept_side`, `tables::lump_keeps_one`) fail to compile on
    /// a fourth operation — so the author adding one is already in this
    /// module with the list in front of them, and the
    /// `all_is_every_operation` census below puts a second visit right
    /// beside it. **Neither forces the edit**: what they force is that
    /// the author is here and has to decide, and the census's own doc
    /// measures how far short of forcing it stops. A copy in a
    /// downstream crate gets not even that. The enum is closed, so a
    /// consumer's own exhaustive match does fence THAT consumer; but
    /// nothing ties an array literal to a variant list, so a downstream
    /// list of three stays three with no error anywhere and no author
    /// standing over it.
    ///
    /// So this is the list downstream reads instead of writing its own
    /// — `crates/editor-core`'s wire table and the viewer's operation
    /// buttons both iterate it — and the ordering caveat on the type
    /// holds for it too: it is declaration order, and a consumer that
    /// renders it renders an arbitrary order, not a ranked one.
    pub const ALL: &'static [BooleanOp] =
        &[BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract];
}

/// Which operand a key belongs to (keys are body-lineage-scoped;
/// cross-body records must say which arena they index — F9).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Operand {
    /// The first operand (left of the op).
    A,
    /// The second operand.
    B,
}

/// A trilean side code against the *other* solid's boundary — the
/// boolean analogue of `PlaneSide`, derived from `geom_brep::EntersRead::Enters`
/// (module docs): `Enters ⇒ In`, `Exits ⇒ Out`, `Tangent ⇒ On`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SideCode {
    /// Definitely inside the other solid's material.
    In,
    /// Tangent/coincident (resolved away by reclassification).
    On,
    /// Definitely outside.
    Out,
}

impl SideCode {
    /// The transition partner (In ↔ Out); `On` has none.
    pub fn opposite(self) -> Self {
        match self {
            Self::In => Self::Out,
            Self::Out => Self::In,
            Self::On => Self::On,
        }
    }

    /// The side of a face's plane the code reads, as a cone is given it
    /// ([`crate::link::Cone::reads_given`]): out of the material, in
    /// front of the face, positive.
    pub(crate) fn plane_side(self) -> Sign {
        match self {
            Self::In => Sign::Negative,
            Self::On => Sign::Zero,
            Self::Out => Sign::Positive,
        }
    }
}

/// **One operand edge piece's side of the other operand, beside a
/// vertex the classification read**: the piece of operand `operand`'s
/// edge `edge` that starts or ends at `vertex`, and which side of the
/// other operand's boundary it lies on just beside it.
///
/// Two passes write rows, and only the first records a decision the
/// classification made:
/// - The vertex-on-face pass records every edge at the piercing vertex,
///   read against the pierced face: the side codes that pass decided
///   and acted on, recorded as it read them (D5's birth row), before
///   any reclassification lumps them. A vertex through a declared wall
///   records its edges once, against both faces: In where either face
///   reads them In, each face holding its piece's material on its own
///   side (`vtxfac::gathered`).
/// - The vertex-vertex pass records every edge at each vertex in a
///   pair, read through one cone of the other operand at the vertex's
///   point: every partner's faces, and the face the vertex touches where
///   it touches one, its pierce's side codes standing for the edges'
///   sides of that face (`vtxfac::cone_classes`). The classification
///   itself decides sector pairs, not edges, so these rows are a
///   measurement of their own, taken beside it from the same sectors,
///   not a record of what it decided. A vertex whose edges the cone
///   does not read records none: in one pair alone it names its partner
///   ([`UnreadPartner`]); touching a face, or beside several partners,
///   the boolean refuses ([`BooleanError::VertexReadTwice`]).
///
/// `In` and `On` both lie in the other operand's closed body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EdgePieceClass {
    /// The operand whose edge the piece is.
    pub operand: Operand,
    /// The vertex, in that operand's CLONE keys (as
    /// [`BooleanNaming::reduction_contacts`]).
    pub vertex: VertexKey,
    /// The operand edge the piece lies on: the reduction's splits read
    /// back to the edge they divided ([`Self::edge`]).
    edge: EdgeKey,
    /// Whether the piece starts at `vertex` as the edge is stored, so it
    /// lies after the vertex along the edge; `false` where it ends there.
    pub starts: bool,
    /// The piece's side of the other operand's boundary.
    pub class: SideCode,
}

impl EdgePieceClass {
    /// What the edge the piece lies on is of its operand, as `naming`, the
    /// boolean's own, reads it ([`BooleanNaming::operand_edge`]).
    #[must_use]
    pub fn edge<'n>(&self, naming: &'n BooleanNaming) -> OperandEdge<'n> {
        naming.operand_edge(self.operand, self.edge)
    }
}

/// **Two operand edges that run along one line from a point they share**: a
/// germ of the reduction ran along an edge of each. Both are in their
/// operand's own keys, the reduction's splits read back to the edge they
/// divided. How far the two run together is not said: each ends where it
/// ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SharedRim {
    /// A's edge.
    pub a: EdgeKey,
    /// B's edge.
    pub b: EdgeKey,
}

/// **A section edge that runs along an operand's edge**, from end to end of
/// a piece of it: the join minted it on a segment whose place on that
/// operand is the edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct RimChord {
    /// The operand.
    pub operand: Operand,
    /// The edge, in the operand's own keys, as [`SharedRim`]'s are.
    pub edge: EdgeKey,
    /// The section edge, in the operand's CLONE keys.
    pub chord: EdgeKey,
}

/// **A vertex in one pair whose partner the classification read
/// nothing of** (`vtxfac::cone_classes`): the vertex publishes no
/// [`EdgePieceClass`], and the result is built all the same. Its edges
/// meet the other operand only at the point, through its partner's
/// neighbourhood, and some edge of the vertex reads in band of the
/// partner's faces there, as one cone at the vertex's point
/// (`link::Cone::reads_tied`'s `None`), so the cone classes none of
/// them.
/// A reader that needs a class there reads why from here rather than
/// finding a row missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct UnreadPartner {
    /// The operand whose vertex it is.
    pub operand: Operand,
    /// The vertex, in that operand's CLONE keys (as [`EdgePieceClass`]),
    /// each null-edge copy of it listed too.
    pub vertex: VertexKey,
    /// Its partner, the other operand's vertex, in that operand's clone
    /// keys.
    pub partner: VertexKey,
    /// The edge the cone read in band, and why.
    pub in_band: EdgeInBand,
}

/// **An edge of a vertex the other solid's cone gathered at its point
/// read nothing of** (`vtxfac::cone_classes`), and why: the face of the
/// other solid whose sector's reading refused it, and the K row of the
/// gate that refused ([`crate::link`]'s `Unread`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EdgeInBand {
    /// The edge, by its half-edge leaving the vertex, a key of its
    /// operand's working copy.
    pub edge: HalfEdgeKey,
    /// The other solid's face, a key of its working copy, whose sector's
    /// reading refused: the edge's own reading of it, or the parity arc's
    /// crossing of it. `None` where the arc's half turn refused, or no
    /// reference was there to read by.
    pub face: Option<FaceKey>,
    /// The K row of the gate that refused: in band, or a decided zero
    /// where a side was needed. `None` where no gate's margin refused (the
    /// distance between two vertices moved a decided reading, an arc's
    /// crossing was left unplaced, or no reference read).
    pub predicate: Option<geom_core::Predicate>,
}

/// A coincident vertex pair in the reduction's working set (`sonvv`):
/// vertex `a` of operand A and vertex `b` of operand B, each in its
/// operand clone's keys ([`ReductionContacts`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VvContact {
    /// The A-side vertex (key into the A clone).
    pub a: VertexKey,
    /// The B-side vertex (key into the B clone).
    pub b: VertexKey,
}

/// A vertex on a face in the reduction's working set (`sonva`/`sonvb`):
/// `vertex`, of the operand the read names, lies within `face` of the
/// other operand ([`ReductionContacts`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VfContact {
    /// The piercing vertex.
    pub vertex: VertexKey,
    /// The pierced face of the other body.
    pub face: FaceKey,
}

/// Two edges whose interiors meet in the reduction's working set: `a`
/// an edge of A and `b` one of B, each in its operand clone's keys
/// ([`ReductionContacts`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EeContact {
    /// A's edge.
    pub a: crate::entity::EdgeKey,
    /// B's edge.
    pub b: crate::entity::EdgeKey,
}

/// An edge whose interior meets a face's in the reduction's working
/// set: the edge one operand's and the face the other's
/// ([`ReductionContacts`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EfContact {
    /// The edge.
    pub edge: crate::entity::EdgeKey,
    /// The face.
    pub face: FaceKey,
}

/// Two faces, `a` of operand A and `b` of operand B, tangent along a
/// line through both interiors: the reduction's face pair, each key in
/// its operand clone's arena ([`ReductionContacts`]). Two faces of one
/// operand carried into an op are a [`Contact`] instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TangentFaces {
    /// A's face.
    pub a: FaceKey,
    /// B's face.
    pub b: FaceKey,
}

/// One edge split a boolean's reduction made in an operand clone:
/// `parent` keeps its key and its leading span, from its start to the
/// new `vertex`, and `child` runs from `vertex` to the parent's old
/// end. In split order, these rows are the lineage a carried
/// `(vertex, edge)` record follows onto the piece it rests on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EdgeSplit {
    /// The operand whose clone was split.
    pub(crate) operand: Operand,
    /// The split edge, which keeps the leading piece.
    pub(crate) parent: crate::entity::EdgeKey,
    /// The vertex the split minted.
    pub(crate) vertex: VertexKey,
    /// The trailing piece.
    pub(crate) child: crate::entity::EdgeKey,
    /// The cell of the other operand's clone whose crossing minted
    /// `vertex`: the face, edge or vertex the split edge met there.
    pub(crate) by: Cell,
}

/// **A vertex of one operand decided inside an edge of the other**
/// ([`Mints::landed`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::boolean) struct Landed {
    /// The operand whose edge it is.
    pub(in crate::boolean) edge_of: Operand,
    /// The other operand's vertex.
    pub(in crate::boolean) vertex: VertexKey,
    /// The edge, `edge_of`'s own.
    pub(in crate::boolean) edge: crate::entity::EdgeKey,
}

/// **Where a Boolean reduction minted each vertex off its operands'
/// cells**, each operand's: on an edge it split ([`EdgeSplit`]), or
/// inside a face where a held pierce stands
/// (`vtxfac::faces_holding_pierce`). The splits are in split order, checked
/// where each is recorded ([`crate::lineage::EdgeSplits`]). A split mints
/// its child, so the rows cannot cycle, and the walk from a piece back to
/// the operand edge it lies on ([`Self::root`]) ends.
#[derive(Clone, Debug)]
pub(crate) struct Mints {
    splits: [crate::lineage::EdgeSplits; 2],
    /// The cell of the other operand whose crossing minted each vertex a
    /// split minted on an operand's edge ([`EdgeSplit::by`]).
    by: [std::collections::BTreeMap<VertexKey, Cell>; 2],
    /// Each operand's vertices minted inside faces, each with its face.
    in_faces: [Vec<(VertexKey, FaceKey)>; 2],
}

/// How many splits of one operand's clone [`Mints`] held at a moment
/// ([`Mints::mark`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SplitMark(usize);

impl Default for Mints {
    fn default() -> Self {
        let of = |operand| {
            crate::lineage::EdgeSplits::new(crate::lineage::LineageRows::EdgeDivisions(Some(
                operand,
            )))
        };
        Self {
            splits: [of(Operand::A), of(Operand::B)],
            by: Default::default(),
            in_faces: [Vec::new(), Vec::new()],
        }
    }
}

impl Mints {
    /// Records `split`.
    ///
    /// # Errors
    ///
    /// The division list's refusal where `split`'s child is not one the
    /// split minted: an earlier split names it.
    pub(crate) fn push(&mut self, split: EdgeSplit) -> Result<(), crate::lineage::RowRefusal> {
        let side = split.operand.index();
        self.splits[side].push((split.parent, split.vertex, split.child))?;
        self.by[side].insert(split.vertex, split.by);
        Ok(())
    }

    /// `operand`'s splits, in the order made: `(parent, vertex, child)`.
    fn of(
        &self,
        operand: Operand,
    ) -> impl Iterator<Item = (crate::entity::EdgeKey, VertexKey, crate::entity::EdgeKey)> + '_
    {
        self.splits[operand.index()].splits()
    }

    /// **Every vertex of an operand that an edge of the other was split
    /// at**, both operands', each with the other's input edge: the landings
    /// the sweep decided.
    pub(in crate::boolean) fn landed(&self) -> Vec<Landed> {
        [Operand::A, Operand::B]
            .into_iter()
            .flat_map(|edge_of| {
                self.of(edge_of).filter_map(move |(parent, on, _)| {
                    match self.minted_by(edge_of, on) {
                        Some(Cell::Vertex(vertex)) => Some(Landed {
                            edge_of,
                            vertex,
                            edge: self.root(edge_of, parent),
                        }),
                        Some(Cell::Edge(_) | Cell::Face(_)) | None => None,
                    }
                })
            })
            .collect()
    }

    /// The edge of `operand`'s input the piece `edge` of its clone lies
    /// on: read back through every split, each child to the parent it was
    /// split from. Total, since the rows cannot cycle.
    pub(crate) fn root(
        &self,
        operand: Operand,
        edge: crate::entity::EdgeKey,
    ) -> crate::entity::EdgeKey {
        self.splits[operand.index()].root(edge)
    }

    /// The edge of `operand`'s clone the piece `edge` was split from,
    /// where a split cut it off.
    pub(in crate::boolean) fn parent(
        &self,
        operand: Operand,
        edge: crate::entity::EdgeKey,
    ) -> Option<crate::entity::EdgeKey> {
        self.splits[operand.index()].from(edge)
    }

    /// Records `v`, minted inside face `face` of `operand`'s clone.
    pub(crate) fn push_in_face(&mut self, operand: Operand, v: VertexKey, face: FaceKey) {
        self.in_faces[operand.index()].push((v, face));
    }

    /// The face of `operand`'s clone `v` was minted inside, where it was.
    pub(crate) fn minted_in(&self, operand: Operand, v: VertexKey) -> Option<FaceKey> {
        self.in_faces[operand.index()]
            .iter()
            .find(|&&(w, _)| w == v)
            .map(|&(_, face)| face)
    }

    /// The edge of `operand`'s clone a split minted `v` on, where one did.
    pub(crate) fn minted_on(
        &self,
        operand: Operand,
        v: VertexKey,
    ) -> Option<crate::entity::EdgeKey> {
        self.of(operand)
            .find(|&(_, vertex, _)| vertex == v)
            .map(|(parent, _, _)| parent)
    }

    /// The cell of the other operand's clone whose crossing minted `v`
    /// on an edge of `operand`'s, where a split minted it.
    pub(crate) fn minted_by(&self, operand: Operand, v: VertexKey) -> Option<Cell> {
        self.by[operand.index()].get(&v).copied()
    }

    /// Where `operand`'s splits stand now: [`Self::pieces_since`] reads
    /// the splits made after it.
    pub(crate) fn mark(&self, operand: Operand) -> SplitMark {
        SplitMark(self.splits[operand.index()].rows().len())
    }

    /// The pieces of `edge` as it stood at `mark`, in order along it: the
    /// pieces `operand`'s splits made since cut it into, and the vertices
    /// they minted on it ([`crate::lineage::split_pieces`]).
    pub(crate) fn pieces_since(
        &self,
        operand: Operand,
        edge: crate::entity::EdgeKey,
        SplitMark(mark): SplitMark,
    ) -> (Vec<crate::entity::EdgeKey>, Vec<VertexKey>) {
        crate::lineage::split_pieces(edge, self.of(operand).skip(mark))
    }
}

pub use crate::cell::Cell;

/// **The boolean reduction's working contact set** (Mäntylä's ON-sets
/// `sonvv`, `sonva`, `sonvb`; the touches along a line the
/// classification reads; the touches of faces the glue door verifies;
/// and the pieces of line edges lying in planar faces), each row citing
/// the reduction's own decisions: one list of operand-tagged cell
/// pairs, every key in its operand clone's arena. It is the reduction's
/// vocabulary, read by kind and operand by the classification and the
/// insertion ([`Self::vv`], [`Self::on`], [`Self::lying_in`]), and it
/// is not a body's record: the result's
/// carry maps it onto the result's cells and drops the tags
/// ([`ContactRecords`]). Deterministic discovery order, deduplicated by
/// its writers.
///
/// Its rows are of seven shapes, each read by one of the per-kind reads:
/// coincident vertex pairs (`sonvv`, A's vertex then B's); a vertex of
/// one operand on a face of the other (`sonva`, `sonvb`, vertex first);
/// coincident line edges of A and B whose interiors meet with no germ
/// between them, both staying on the result's boundary, each citing the
/// vertex records at its two ends (`touch_rows`, written by the
/// classification, so absent at the sweep); faces of A and B tangent
/// along a line through both interiors, each citing the glue door's
/// tangency decision ([`verify_distinct`], written at the door, whatever
/// the op: the carry keeps a row where both faces survive); and pieces
/// of line edges of one operand lying in faces of the other, edge
/// first, each citing the records that placed the piece's two ends on
/// the face: inside it, or one with a vertex bounding it
/// (`reduce::settle_in_face`).
#[derive(Clone, Debug, Default)]
pub struct ReductionContacts {
    rows: Vec<Cited<[(Operand, Cell); 2]>>,
}

/// **One row of a per-kind read of [`ReductionContacts`]**: its pair as
/// that kind's type, and what backs it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KindRow<'a, R> {
    /// The row's cells.
    pub record: R,
    /// What backs it.
    pub cites: &'a Cites,
}

impl<R> core::ops::Deref for KindRow<'_, R> {
    type Target = R;

    fn deref(&self) -> &R {
        &self.record
    }
}

/// **A row of the reduction's working set, read by its kind**: the one
/// reading of a tagged pair's shape ([`row_kind`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowKind {
    Vv(VvContact),
    On(Operand, VfContact),
    Ee,
    Ff,
    In(Operand, EfContact),
}

impl RowKind {
    /// Where this kind stands in the order [`ReductionContacts::rows`]
    /// states.
    fn order(self) -> u8 {
        match self {
            Self::Vv(_) => 0,
            Self::On(Operand::A, _) => 1,
            Self::On(Operand::B, _) => 2,
            Self::Ee => 3,
            Self::Ff => 4,
            Self::In(Operand::A, _) => 5,
            Self::In(Operand::B, _) => 6,
        }
    }
}

/// The kind of `pair`, a row of the reduction's working set. Only the
/// writers of the seven shapes write one, so any other shape is a
/// defect.
fn row_kind(pair: [(Operand, Cell); 2]) -> RowKind {
    use Operand::{A, B};
    match pair {
        [(A, Cell::Vertex(a)), (B, Cell::Vertex(b))] => RowKind::Vv(VvContact { a, b }),
        [(x, Cell::Vertex(vertex)), (y, Cell::Face(face))] if y == x.other() => {
            RowKind::On(x, VfContact { vertex, face })
        }
        [(A, Cell::Edge(_)), (B, Cell::Edge(_))] => RowKind::Ee,
        [(A, Cell::Face(_)), (B, Cell::Face(_))] => RowKind::Ff,
        [(x, Cell::Edge(edge)), (y, Cell::Face(face))] if y == x.other() => {
            RowKind::In(x, EfContact { edge, face })
        }
        _ => unreachable!("the reduction's working set holds no row {pair:?}"),
    }
}

impl VvContact {
    /// The row, A's vertex then B's.
    #[must_use]
    pub const fn cells(self) -> [(Operand, Cell); 2] {
        [
            (Operand::A, Cell::Vertex(self.a)),
            (Operand::B, Cell::Vertex(self.b)),
        ]
    }
}

impl VfContact {
    /// The row, `piercing`'s vertex then the other operand's face.
    #[must_use]
    pub fn cells(self, piercing: Operand) -> [(Operand, Cell); 2] {
        [
            (piercing, Cell::Vertex(self.vertex)),
            (piercing.other(), Cell::Face(self.face)),
        ]
    }
}

impl EeContact {
    /// The row, A's edge then B's.
    #[must_use]
    pub const fn cells(self) -> [(Operand, Cell); 2] {
        [
            (Operand::A, Cell::Edge(self.a)),
            (Operand::B, Cell::Edge(self.b)),
        ]
    }
}

impl TangentFaces {
    /// The row, A's face then B's.
    #[must_use]
    pub const fn cells(self) -> [(Operand, Cell); 2] {
        [
            (Operand::A, Cell::Face(self.a)),
            (Operand::B, Cell::Face(self.b)),
        ]
    }
}

impl EfContact {
    /// The row, `x_is`'s edge then the other operand's face.
    #[must_use]
    pub fn cells(self, x_is: Operand) -> [(Operand, Cell); 2] {
        [
            (x_is, Cell::Edge(self.edge)),
            (x_is.other(), Cell::Face(self.face)),
        ]
    }
}

impl ReductionContacts {
    /// Every row as its two operand-tagged cells and its citations, in
    /// one fixed order: the vertex pairs (A's vertex, B's), then A's
    /// vertices on B's faces, then B's on A's, each vertex first, then
    /// the edge pairs (A's edge, B's), then the face pairs (A's face,
    /// B's), then A's edges in B's faces and B's in A's, each edge
    /// first; each kind in discovery order.
    pub fn rows(&self) -> impl Iterator<Item = ([(Operand, Cell); 2], &Cites)> + '_ {
        let mut order: Vec<&Cited<[(Operand, Cell); 2]>> = self.rows.iter().collect();
        order.sort_by_key(|c| row_kind(c.record).order());
        order.into_iter().map(|c| (c.record, &c.cites))
    }

    /// Whether there is no row.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Adds `row`. Each writer keeps its own kind deduplicated.
    pub(in crate::boolean) fn push(&mut self, row: Cited<[(Operand, Cell); 2]>) {
        let _ = row_kind(row.record);
        self.rows.push(row);
    }

    /// Each row in discovery order with its kind.
    fn touches(&self) -> impl Iterator<Item = (RowKind, &Cites)> + '_ {
        self.rows.iter().map(|c| (row_kind(c.record), &c.cites))
    }

    /// The rows `pick` reads as its kind, in discovery order.
    fn read<'s, R>(
        &'s self,
        pick: impl Fn(RowKind) -> Option<R> + 's,
    ) -> impl Iterator<Item = KindRow<'s, R>> + 's {
        self.touches()
            .filter_map(move |(t, cites)| pick(t).map(|record| KindRow { record, cites }))
    }

    /// The coincident vertex pairs (`sonvv`), in discovery order.
    pub fn vv(&self) -> impl Iterator<Item = KindRow<'_, VvContact>> + '_ {
        self.read(|t| match t {
            RowKind::Vv(record) => Some(record),
            _ => None,
        })
    }

    /// The vertices of `piercing` on faces of the other operand (`sonva`
    /// for A, `sonvb` for B), in discovery order.
    pub fn on(&self, piercing: Operand) -> impl Iterator<Item = KindRow<'_, VfContact>> + '_ {
        self.read(move |t| match t {
            RowKind::On(x, record) if x == piercing => Some(record),
            _ => None,
        })
    }

    /// The pieces of line edges of `x_is` lying in planar faces of the
    /// other operand, in discovery order.
    pub fn lying_in(&self, x_is: Operand) -> impl Iterator<Item = KindRow<'_, EfContact>> + '_ {
        self.read(move |t| match t {
            RowKind::In(x, record) if x == x_is => Some(record),
            _ => None,
        })
    }

    /// The citations of the row at `index` in discovery order.
    pub(in crate::boolean) fn cites_at(&self, index: usize) -> &Cites {
        &self.rows[index].cites
    }

    /// The citations of the row at `index` in discovery order, to add to.
    pub(in crate::boolean) fn cites_at_mut(&mut self, index: usize) -> &mut Cites {
        &mut self.rows[index].cites
    }

    /// The number of rows.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Every cell of `operand` re-keyed through `key`, which keeps each
    /// cell's kind.
    pub(in crate::boolean) fn rekey(
        &mut self,
        operand: Operand,
        mut key: impl FnMut(Cell) -> Cell,
    ) {
        for row in &mut self.rows {
            for (o, cell) in &mut row.record {
                if *o == operand {
                    let image = key(*cell);
                    debug_assert_eq!(
                        core::mem::discriminant(&image),
                        core::mem::discriminant(cell),
                        "a re-keyed cell keeps its kind"
                    );
                    *cell = image;
                }
            }
        }
    }
}

/// Two working sets are equal when their rows are, in the order
/// [`ReductionContacts::rows`] reads them.
impl PartialEq for ReductionContacts {
    fn eq(&self, other: &Self) -> bool {
        self.rows().eq(other.rows())
    }
}

impl Eq for ReductionContacts {}

#[cfg(test)]
impl ReductionContacts {
    /// A working set of `rows`, each of a shape the reduction writes.
    pub(in crate::boolean) fn of_rows(
        rows: impl IntoIterator<Item = Cited<[(Operand, Cell); 2]>>,
    ) -> Self {
        let mut out = Self::default();
        rows.into_iter().for_each(|row| out.push(row));
        out
    }
}

/// **One operand's own contact records, carried into an op**: the
/// coincidences WITHIN that operand, keyed in its arena. The op remaps
/// survivors into result keys (the strict drop rule discovered records
/// take: a record whose entity was consumed drops), each citing the
/// operand's record it is ([`Backing::Carried`](crate::Backing::Carried)).
///
/// One list, kept in the carry's kind order (vertex pairs, vertex–face,
/// vertex–edge, edge pairs, edge–face, face pairs), each kind in the
/// order its records were filed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OperandRecords {
    rows: Vec<CarriedRecord>,
}

/// A record of the operand's own list carried back in, and its index
/// in that list: the record the op's result cites for it
/// ([`Backing::Carried`](crate::Backing::Carried)).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarriedRecord {
    /// The record's cells.
    pub contact: Contact,
    /// Its index in the operand's records ([`ContactRecords::rows`]).
    pub record: u32,
}

impl OperandRecords {
    /// **These records as `body`'s own list**, in the order of the
    /// operand's list they index, each citing the operand's record it
    /// is as input `input`'s: what a door that built `body` to hold
    /// them hands its gate.
    ///
    /// # Errors
    ///
    /// [`ContactPairError`] for a record whose two cells are one cell or
    /// incident in `body`.
    pub(in crate::boolean) fn records<T: geom_core::Real>(
        &self,
        body: &crate::Body<T>,
        input: u32,
    ) -> Result<ContactRecords, ContactPairError> {
        let mut rows: Vec<(u32, [Cell; 2])> = self
            .rows
            .iter()
            .map(|c| (c.record, c.contact.cells()))
            .collect();
        rows.sort_by_key(|&(record, _)| record);
        let mut out = ContactRecords::default();
        for (record, [x, y]) in rows {
            out.push(Cited::new(
                Contact::new(body, x, y)?,
                Cites::one(crate::Backing::Carried { input, record }),
            ));
        }
        Ok(out)
    }

    /// True iff nothing is carried.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// Every record, in the carry's kind order.
    #[must_use]
    pub fn rows(&self) -> &[CarriedRecord] {
        &self.rows
    }

    /// Every record below the face–face kind, the kind that comes last.
    #[must_use]
    pub fn lower(&self) -> &[CarriedRecord] {
        &self.rows[..self.first_face_face()]
    }

    /// The face–face records, each with its two faces in canonical
    /// order.
    pub fn face_face(&self) -> impl Iterator<Item = (&CarriedRecord, FaceKey, FaceKey)> + '_ {
        self.rows[self.first_face_face()..]
            .iter()
            .map(|c| match c.contact.cells() {
                [Cell::Face(a), Cell::Face(b)] => (c, a, b),
                cells => unreachable!("a record past the lower kinds is face–face, not {cells:?}"),
            })
    }

    /// The index of the first face–face record, or the list's length.
    fn first_face_face(&self) -> usize {
        self.rows
            .partition_point(|r| !matches!(r.contact.cells(), [Cell::Face(_), Cell::Face(_)]))
    }

    /// Files `row` after the records of its kind.
    pub(in crate::boolean) fn push(&mut self, row: CarriedRecord) {
        records::file_by_kind(&mut self.rows, row, |r| r.contact);
    }
}

impl FromIterator<CarriedRecord> for OperandRecords {
    fn from_iter<I: IntoIterator<Item = CarriedRecord>>(iter: I) -> Self {
        let mut out = Self::default();
        iter.into_iter().for_each(|row| out.push(row));
        out
    }
}

/// **The records a pair boolean carries into its result**: each
/// operand's own, read off it ([`Self::of`]) at every public door; a
/// cut by a tool's material carries the material's records beside its
/// fused body (`nary::cut_by_material`).
///
/// Every key is validated at the op door (live) — a dangling key is a
/// typed refusal ([`BooleanError::InvalidInput`]), never a silent drop.
#[derive(Clone, Debug, Default)]
pub(in crate::boolean) struct BooleanInputs {
    /// Operand A's records, carried into the result.
    pub(in crate::boolean) records_a: OperandRecords,
    /// Operand B's records, carried into the result.
    pub(in crate::boolean) records_b: OperandRecords,
}

impl BooleanInputs {
    /// **The records two finished operands hold**
    /// ([`crate::FinishedBody::records`]), carried in as each one's own.
    #[must_use]
    pub(in crate::boolean) fn of<F: crate::FinishedBody>(a: &F, b: &F) -> Self {
        Self {
            records_a: a.records().carried(),
            records_b: b.records().carried(),
        }
    }
}

/// **A face pair a boolean glued on its own decision**: a face of
/// each operand, in that operation's operand keys, the class its
/// margin's relation glued them under, and that margin; for a tangency
/// verified along a line or a coaxial circle, that curve, as the
/// operation derived and placed it. Only the kernel mints one ([`BooleanBody::verdicts`]),
/// from the face-pair rows of the operation's own coincidences: it is
/// what an n-ary union's pairwise judgement hands its fold steps (DM4).
#[derive(Clone, Copy, Debug)]
pub struct GlueVerdict<T: Real = f64> {
    a: FaceKey,
    b: FaceKey,
    class: GlueClass,
    margin: MarginDiag,
    locus: Option<crate::rim_wedge::Locus<T>>,
    /// A tangency at one point ([`point_touch`]), with no locus.
    point: bool,
    /// The radius a coaxial circle's carriers part at, as the deciding
    /// reading read it ([`Tangency::parting`]); none for every other
    /// verdict.
    parting: Option<T>,
}

impl<T: Real> GlueVerdict<T> {
    /// The A-operand face.
    pub fn a(&self) -> FaceKey {
        self.a
    }

    /// The B-operand face.
    pub fn b(&self) -> FaceKey {
        self.b
    }

    /// The decided relation.
    pub fn relation(&self) -> crate::Relation {
        self.class.relation()
    }

    /// **This verdict as the decision a fold step is given**: its class
    /// and margin, a tangency's locus and parting radius with them. The
    /// n-ary door ([`nary`]) gives it on each accumulation face whose
    /// lineage holds the judged face, read through the lineage it
    /// advances itself.
    pub(in crate::boolean) fn decision(&self) -> GivenDecision<T> {
        let margin = Some(self.margin);
        match self.class {
            GlueClass::Rest => GivenDecision::Rest { margin },
            GlueClass::Continuation => GivenDecision::Continuation { margin },
            GlueClass::Tangent if self.point => GivenDecision::PointTouch {
                margin: self.margin,
            },
            GlueClass::Tangent => GivenDecision::Tangent {
                margin: self.margin,
                locus: self.locus,
                parting: self.parting,
            },
            GlueClass::Junction => GivenDecision::Junction {
                margin: self.margin,
            },
        }
    }

    /// The verdicts `rows` record: each row relating an A-operand face
    /// and a B-operand face under a relation that glues, in row order,
    /// a tangency with the locus `loci` holds for its pair, or at one
    /// point where `points` holds the pair, a coaxial circle with the
    /// parting radius `partings` holds for its pair.
    pub(in crate::boolean) fn of_rows(
        rows: &[crate::Coincidence],
        loci: &std::collections::BTreeMap<(FaceKey, FaceKey), crate::rim_wedge::Locus<T>>,
        points: &[(FaceKey, FaceKey)],
        partings: &std::collections::BTreeMap<(FaceKey, FaceKey), T>,
    ) -> Vec<Self> {
        rows.iter()
            .filter_map(|row| {
                let (a, b) = row.face_pair()?;
                let class = row.relation.glued_class()?;
                Some(Self {
                    a,
                    b,
                    class,
                    margin: row.margin,
                    locus: match class {
                        GlueClass::Tangent => loci.get(&(a, b)).copied(),
                        GlueClass::Rest | GlueClass::Continuation | GlueClass::Junction => None,
                    },
                    point: class == GlueClass::Tangent && points.contains(&(a, b)),
                    parting: match class {
                        GlueClass::Tangent => partings.get(&(a, b)).copied(),
                        GlueClass::Rest | GlueClass::Continuation | GlueClass::Junction => None,
                    },
                })
            })
            .collect()
    }
}

/// **The decision a given pair carries** ([`GlueVerdict::decision`],
/// or a face–face record's meaning, [`nary`]): the margin the deciding
/// operation decided it on, so a fold step handed it records the row
/// deciding it records. A one-carrier pair's use is its orientation
/// restated on the step's faces with no reading in the step
/// (`OneCarrierGlue::given`); a record's meaning carries no margin. A
/// tangency carries its line as derived and placed, which a fold step
/// places against its pieces' faces, and the radius a coaxial circle's
/// carriers part at, deciding nothing of the carriers.
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) enum GivenDecision<T: Real> {
    /// One carrier, senses opposed.
    Rest {
        /// The margin the face-pair door decided it on; none for a
        /// record's meaning.
        margin: Option<MarginDiag>,
    },
    /// One carrier, senses aligned.
    Continuation {
        /// The margin the face-pair door decided it on; none for a
        /// record's meaning.
        margin: Option<MarginDiag>,
    },
    /// Distinct carriers tangent along a locus.
    Tangent {
        /// The margin the deciding operation read.
        margin: MarginDiag,
        /// The locus as it derived and placed it, or none for a rim.
        locus: Option<crate::rim_wedge::Locus<T>>,
        /// The radius a coaxial circle's carriers part at, as read.
        parting: Option<T>,
    },
    /// Distinct carriers tangent at one point ([`point_touch`]): the
    /// margin the deciding operation read. A fold step places the
    /// carriers' nearest point against its own faces.
    PointTouch {
        /// The margin the deciding operation read.
        margin: MarginDiag,
    },
    /// Two faces joined on a rim both end on ([`GluedJunction`]).
    Junction {
        /// The rim's identity margin the deciding operation read.
        margin: MarginDiag,
    },
}

impl<T: Real> GivenDecision<T> {
    /// The same decision with one face's sense reversed: a one-carrier
    /// pair's senses swap between opposed and aligned; a tangency reads
    /// no sense. A rim junction has none: it is two faces whose outward
    /// normals are aligned on the rim, which one face turned is not.
    pub(in crate::boolean) fn reversed(self) -> Option<Self> {
        match self {
            Self::Rest { margin } => Some(Self::Continuation { margin }),
            Self::Continuation { margin } => Some(Self::Rest { margin }),
            tangent @ Self::Tangent { .. } => Some(tangent),
            // A point touch is two opposed faces; one turned is not one.
            Self::PointTouch { .. } | Self::Junction { .. } => None,
        }
    }

    /// The class the decision glues under.
    pub(crate) fn class(&self) -> GlueClass {
        match self {
            Self::Rest { .. } => GlueClass::Rest,
            Self::Continuation { .. } => GlueClass::Continuation,
            Self::Tangent { .. } | Self::PointTouch { .. } => GlueClass::Tangent,
            Self::Junction { .. } => GlueClass::Junction,
        }
    }

    /// The margin the decision was made on; none for a record's meaning.
    pub(in crate::boolean) fn margin(&self) -> Option<MarginDiag> {
        match self {
            Self::Rest { margin } | Self::Continuation { margin } => *margin,
            Self::Tangent { margin, .. }
            | Self::PointTouch { margin }
            | Self::Junction { margin, .. } => Some(*margin),
        }
    }
}

/// **The pairs one boolean glues**, and the records it carries: the
/// operation's own decisions ([`glue::decided_glue`]) or the
/// pairs it was given (a fold step of [`nary`]), in arena keys, each
/// pair under the class its relation makes it.
#[derive(Clone, Debug)]
pub(crate) struct Glue<T: geom_brep::ScalarLanes> {
    /// Cross-operand glued face pairs, each with its class:
    /// classification treats a `Rest` or continuation pair's carriers as
    /// the same carrier ([`mod@geom_brep::carrier_eq`] rung 2), and the result's
    /// merge stage glues the pair's surviving coplanar-adjacent
    /// material (N3 `Merged`).
    pub(crate) pairs: Vec<GluedPair<T>>,
    /// Operand A's records, carried.
    pub(crate) records_a: OperandRecords,
    /// Operand B's records, carried.
    pub(crate) records_b: OperandRecords,
    /// Each operand's solids, A's then B's: the solid each face lies in,
    /// where the operand holds two or more, and nothing where it holds one.
    /// The pipeline reads an operand as one solid, so this is what says
    /// which of its pieces a face of the result came from ([`ops::CameFrom`]).
    pub(crate) solids: [std::collections::BTreeMap<FaceKey, crate::entity::SolidKey>; 2],
    /// Whether the operation decides its own coincidences or is given
    /// them ([`Verdicts`]).
    pub(crate) verdicts: Verdicts,
}

/// **Where a boolean's coincidence verdicts come from.** An operation
/// decides every cross-operand coincidence it meets by its margin and
/// glues on Zero ([`Verdicts::Decided`]), except a step of an n-ary
/// union's fold, whose verdicts are the union's pairwise judgement's
/// (DM4), handed in ([`Verdicts::Given`]): a fold step decides no
/// carrier pair again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Verdicts {
    /// The operation decides its coincidences.
    #[default]
    Decided,
    /// The given pairs are the operation's verdicts, and it decides
    /// none of its own.
    Given,
}

impl<T: geom_brep::ScalarLanes> Glue<T> {
    /// Each operand's faces in a pair this glue leaves on one record, A's
    /// then B's ([`glue::GlueCensus`]).
    fn one_carrier_faces(&self) -> glue::Decided {
        let mut decided = glue::Decided::default();
        let one = |p: &&GluedPair<T>| p.one_carrier_glue().is_some();
        for pair in self.pairs.iter().filter(one) {
            decided[0].insert(pair.a);
            decided[1].insert(pair.b);
        }
        decided
    }

    /// Nothing glued and nothing carried.
    pub(crate) fn none() -> Self {
        Self {
            pairs: Vec::new(),
            records_a: OperandRecords::default(),
            records_b: OperandRecords::default(),
            solids: Default::default(),
            verdicts: Verdicts::Decided,
        }
    }

    /// The glue `inputs` carries between `operands`, with `given`'s pairs
    /// under their classes, or none, to be decided ([`glue::decided_glue`]).
    pub(in crate::boolean) fn of(
        inputs: &BooleanInputs,
        operands: [&Body<T>; 2],
        given: Option<&[GluedPair<T>]>,
    ) -> Self {
        let BooleanInputs {
            records_a,
            records_b,
        } = inputs;
        let (pairs, verdicts) = match given {
            None => (Vec::new(), Verdicts::Decided),
            Some(given) => (given.to_vec(), Verdicts::Given),
        };
        Self {
            pairs,
            records_a: records_a.clone(),
            records_b: records_b.clone(),
            solids: operands.map(|body| {
                if body.solids().nth(1).is_none() {
                    return std::collections::BTreeMap::new();
                }
                body.faces()
                    .filter_map(|(f, _)| Some((f, body.solid_of_face(f)?)))
                    .collect()
            }),
            verdicts,
        }
    }
}

/// **What the glue door decided of a pair it glued**, per class, which
/// the declaration door records ([`verify_glued_contacts`]): a pair is
/// decided once.
#[derive(Clone, Debug)]
enum Glued<T: geom_brep::ScalarLanes> {
    /// One carrier: the face-pair door's verdict
    /// ([`carrier_pair::carrier_pair_decided`]), which holds the margin
    /// that decided it.
    OneCarrier {
        verdict: SameCarrier<T>,
        /// The side whose record its moved faces are left on, which
        /// the census the verdict was read under took
        /// ([`glue::GlueCensus`]).
        kept: Operand,
    },
    /// **One carrier, and the two faces shown apart**
    /// ([`mod@crate::census::one_carrier`]): no meeting, so no coincidence. No
    /// record moves for the pair and it leaves no row. It is held for its
    /// fact, that an edge of either face lies on the other's carrier, which
    /// the crossing layer reads of an edge that also bounds a face that does
    /// meet the other's. Only the operation that decides its pairs holds
    /// one: a fold step is given the pairs that left a row.
    Parted(SameCarrier<T>),
    /// Distinct carriers tangent along a locus the witness lane
    /// certified ([`verify_distinct`]).
    Tangent(Tangency<T>),
    /// Two faces joined on a rim both end on ([`verify_distinct`]).
    Junction(GluedJunction<T>),
}

/// Where a glued pair's decision comes from: the glue door, or the fold
/// step's given verdict. The class is the decision's.
#[derive(Clone, Debug)]
enum Origin<T: geom_brep::ScalarLanes> {
    /// The glue door decided it.
    Decided(Glued<T>),
    /// A fold step was given it.
    Given(GivenDecision<T>),
    /// A test row's pair, under `class`, with no decision: an index row
    /// the declaration door never reads.
    #[cfg(test)]
    Bare(GlueClass),
}

/// **One glued cross-operand face pair and its decision**: a pair an
/// operation decided, or one an n-ary union's fold step was given
/// ([`GlueVerdict::decision`]). Its class is its decision's
/// ([`Self::class`]).
#[derive(Clone, Debug)]
pub(crate) struct GluedPair<T: geom_brep::ScalarLanes = f64> {
    /// The A-operand face.
    pub(crate) a: FaceKey,
    /// The B-operand face.
    pub(crate) b: FaceKey,
    /// What decided the pair.
    origin: Origin<T>,
}

impl<T: geom_brep::ScalarLanes> GluedPair<T> {
    /// A glued pair under `class` with no decision: an index row of a
    /// test the declaration door never reads.
    #[cfg(test)]
    pub(crate) fn new(a: FaceKey, b: FaceKey, class: impl Into<GlueClass>) -> Self {
        Self {
            a,
            b,
            origin: Origin::Bare(class.into()),
        }
    }

    /// The coincidence the pair glues as.
    pub(crate) fn class(&self) -> GlueClass {
        match self.origin {
            Origin::Decided(Glued::OneCarrier { ref verdict, .. } | Glued::Parted(ref verdict)) => {
                GlueClass::one_carrier(verdict.aligned())
            }
            Origin::Decided(Glued::Tangent(_)) => GlueClass::Tangent,
            Origin::Decided(Glued::Junction(_)) => GlueClass::Junction,
            Origin::Given(decision) => decision.class(),
            #[cfg(test)]
            Origin::Bare(class) => class,
        }
    }

    /// **What the pair is glued as one carrier on**: the face-pair door's
    /// verdict, for a pair the glue door decided; for a pair a fold step
    /// was given under a one-carrier class (and a test row's bare pair),
    /// the orientation the decision carries, with no reading in this
    /// operation. None for a tangency or a junction, and for two faces on one
    /// carrier that are shown apart, which are not glued ([`Glued::Parted`]).
    pub(in crate::boolean) fn one_carrier_glue(&self) -> Option<OneCarrierGlue<T>> {
        match &self.origin {
            Origin::Decided(Glued::OneCarrier { verdict, .. }) => {
                Some(OneCarrierGlue::read(verdict.clone()))
            }
            Origin::Decided(Glued::Parted(_) | Glued::Tangent(_) | Glued::Junction(_)) => None,
            Origin::Given(_) => self.class().aligned().map(OneCarrierGlue::given),
            #[cfg(test)]
            Origin::Bare(class) => class.aligned().map(OneCarrierGlue::given),
        }
    }

    /// The decision a given pair carries; none for a pair the operation
    /// decided.
    pub(in crate::boolean) fn given(&self) -> Option<GivenDecision<T>> {
        match self.origin {
            Origin::Given(decision) => Some(decision),
            _ => None,
        }
    }

    /// What a one-carrier glue of this pair keeps and moves, read off
    /// its operands' keys ([`glue::GlueCensus`]): the kept side its
    /// deciding reading took, or, for a pair a fold step was given, the
    /// census over `decided`.
    fn census(&self, a: &Body<T>, b: &Body<T>, decided: &glue::Decided) -> glue::GlueCensus {
        let kept = match self.origin {
            Origin::Decided(Glued::OneCarrier { kept, .. }) => Some(kept),
            _ => None,
        };
        glue::GlueCensus::of((a, self.a), (b, self.b), decided, kept)
    }

    /// What the glue door decided; none for a given pair.
    fn decided(&self) -> Option<Glued<T>> {
        match &self.origin {
            Origin::Decided(glued) => Some(glued.clone()),
            _ => None,
        }
    }

    /// A pair a fold step was given on `decision`.
    pub(in crate::boolean) fn given_as(a: FaceKey, b: FaceKey, decision: GivenDecision<T>) -> Self {
        Self {
            a,
            b,
            origin: Origin::Given(decision),
        }
    }

    /// The pair `fa`, `fb` under `class` as the glue door reads it: a
    /// one-carrier class on the margin the face-pair door decides it on,
    /// a tangency on what the witness lane certifies. For the rows that
    /// hand a pair to the declaration door themselves.
    ///
    /// # Panics
    ///
    /// Where the glue door would not glue the pair under `class`: the
    /// face-pair door does not decide it one carrier under `class`'s
    /// relation, or the witness lane does not certify the tangency.
    #[cfg(test)]
    #[allow(clippy::panic)]
    pub(crate) fn read(
        (a, fa): (&Body<T>, FaceKey),
        (b, fb): (&Body<T>, FaceKey),
        class: GlueClass,
        band: Band,
    ) -> Self
    where
        T: Decide + crate::props::AtRestPolicy,
    {
        if !class.is_one_carrier() {
            let glue = verify_distinct(a, fa, b, fb, DeclarationRead::Moot, band);
            return match glue {
                Ok(glue @ DistinctGlue::Tangent(_)) if class == GlueClass::Tangent => {
                    Self::distinct(fa, fb, glue)
                }
                Ok(glue @ DistinctGlue::Junction(_)) if class == GlueClass::Junction => {
                    Self::distinct(fa, fb, glue)
                }
                Ok(other) => {
                    panic!("the glue door glues {fa:?} and {fb:?} as {other:?}, not {class:?}")
                }
                Err(_) => panic!("the glue door glues no {class:?} of {fa:?} and {fb:?}"),
            };
        }
        let read = carrier_pair::carrier_pair_decided(a, fa, b, fb, band);
        match read {
            Ok(Ok(PairVerdict::One(verdict)))
                if Some(verdict.relation()) == class.carrier_relation() =>
            {
                let decided = [[fa].into(), [fb].into()];
                let census = glue::GlueCensus::of((a, fa), (b, fb), &decided, None);
                Self::one_carrier(fa, fb, verdict, census.kept)
            }
            _ => panic!("the glue door glues no {class:?} pair on {read:?}"),
        }
    }

    /// A one-carrier pair the glue door decided: the face-pair door's
    /// verdict on the two faces.
    pub(crate) fn one_carrier(
        a: FaceKey,
        b: FaceKey,
        verdict: SameCarrier<T>,
        kept: Operand,
    ) -> Self {
        Self {
            a,
            b,
            origin: Origin::Decided(Glued::OneCarrier { verdict, kept }),
        }
    }

    /// A pair on one carrier whose two faces are shown apart
    /// ([`Glued::Parted`]).
    pub(in crate::boolean) fn parted(a: FaceKey, b: FaceKey, verdict: SameCarrier<T>) -> Self {
        Self {
            a,
            b,
            origin: Origin::Decided(Glued::Parted(verdict)),
        }
    }

    /// A pair on distinct carriers the glue door glued: a tangency on
    /// what the witness lane certified, or a junction on its rim.
    pub(in crate::boolean) fn distinct(a: FaceKey, b: FaceKey, glue: DistinctGlue<T>) -> Self {
        Self {
            a,
            b,
            origin: Origin::Decided(match glue {
                DistinctGlue::Tangent(tangency) => Glued::Tangent(tangency),
                DistinctGlue::Junction(junction) => Glued::Junction(junction),
            }),
        }
    }

    /// Whether `row` restates this given pair's decision, as a fold step
    /// records it: its two faces, its class's relation, its margin.
    pub(crate) fn restated_by(&self, row: &crate::Coincidence) -> bool {
        self.given().is_some_and(|decision| {
            row.face_pair() == Some((self.a, self.b))
                && row.relation == decision.class().relation()
                && decision.margin() == Some(row.margin)
        })
    }
}

/// The classification stages' symmetric declared-face-pair index
/// (crate-internal): normalized `(A face, B face)` rows KEYED to their
/// class.
///
/// A map, not a set: the classification stages must be able to ask
/// "declared as WHAT", and a set can only answer "declared at all" —
/// which is the same erasure the payload change exists to remove. A
/// duplicate pair declared under two classes is a caller bug refused
/// at the door by an EXPLICIT check in `validate_declarations`, so the
/// last write here is never reached with disagreeing classes. (That
/// check exists because this sentence was measured vacuous: it held
/// only while every non-`Rest` class refused wholesale, and would have
/// become silent last-write-wins the day the op grew a second class
/// arm.)
#[derive(Debug)]
pub(crate) struct GluedPairs<T: crate::props::AtRestPolicy> {
    map: std::collections::BTreeMap<(FaceKey, FaceKey), GlueClass>,
    /// What the declaration door VERIFIED, `(A face, B face)`.
    verified: VerifiedGlue<T>,
    /// The ORDERED one-sided cover ([`Self::cover`]): `(parent,
    /// target)`, where the parent face's carrier is certified to lie in
    /// one closed side of the target's, and which side. C4 states the
    /// certificate one way, so the key is directed.
    one_sided: std::collections::BTreeMap<(OperandFace, OperandFace), CoverSide>,
    /// Each declared pair's consumed extent, measured on the operands
    /// at rest, `(A face, B face)`: a tangency's is the two faces' meet
    /// ([`tangent_extent`]), the extent its verdict is used over; every
    /// other class's the ball enclosing both
    /// ([`carrier_pair::pair_extent`]). Every
    /// declared pair has one: the production constructor
    /// ([`Self::build`]) refuses a pair whose extent does not read.
    extent: std::collections::BTreeMap<(FaceKey, FaceKey), carrier_pair::PairExtent<T>>,
    /// The operation's section table ([`section_table`]).
    pub(crate) sections: section_table::SectionTable<T>,
}

impl<T: crate::props::AtRestPolicy> Default for GluedPairs<T> {
    fn default() -> Self {
        Self {
            map: std::collections::BTreeMap::new(),
            verified: VerifiedGlue::default(),
            one_sided: std::collections::BTreeMap::new(),
            extent: std::collections::BTreeMap::new(),
            sections: section_table::SectionTable::default(),
        }
    }
}

/// The refusal of a declared face whose consumed extent cannot be read
/// ([`carrier_pair::PairUnread::Extent`]), at rest: an input condition, named
/// by the operand whose face it is.
pub(crate) fn unreadable_extent(face: geom_brep::PairSide) -> BooleanError {
    BooleanError::InvalidInput {
        operand: face.of(Operand::BOTH),
        what: crate::merge_faces::extent_unread!("a glued face's"),
    }
}

/// **What put a corner of one solid on a plane face of the other**, as
/// the reading that put it there carries it ([`unglued_corner`]).
#[derive(Debug)]
enum CornerOn {
    /// A bound's tie with the face's plane: a Zero, a side the reading's
    /// slack hid, or a charge's Zero whose jet read the bound back on the
    /// face ([`sectors::OnReading`]).
    Tie(sectors::OnReading),
    /// The glue's record that the corner's edge is on the face, through
    /// the edge's other face ([`sectors::BoundCurve::recorded`]).
    Recorded,
    /// A bound's side reading that refused, reading no side: its refusal
    /// (a line cone's representative handed to the face on it).
    Refused(BooleanError),
}

/// **A corner on a plane face of the other solid, of a pair the glue door
/// did not glue, refused on the reading that put it there**
/// ([`Coincide::CornerBound`], which either definite side passes). Carrier
/// identity is the glue door's alone: a corner reads only a glued pair as
/// one surface, and an unglued Zero acts over no extent, while a coplanar
/// lump speaks for both faces' whole spans.
///
/// - A Zero tie: the nonzero gate's rejection of it, under the predicate
///   that decided it, offering the tolerance that decides it a side.
/// - A side a slack hid: the slack's own reading, in band
///   ([`crate::bound_side::Hidden::Moved`]), or the distance moved down
///   and up by the slack straddling the band
///   ([`crate::bound_side::Hidden::Across`]).
/// - A side reading that refused: that refusal.
/// - The glue's record: [`BooleanError::RecordedEdgeUngluedFace`], which
///   quotes no margin, since nothing was measured.
///
/// `(operand, face, other)` is the corner's face and the other solid's.
fn unglued_corner(
    on: CornerOn,
    (operand, face, other): (Operand, FaceKey, FaceKey),
    band: Band,
) -> BooleanError {
    match on {
        CornerOn::Refused(refusal) => refusal,
        CornerOn::Recorded => BooleanError::RecordedEdgeUngluedFace {
            operand,
            face,
            other,
        },
        CornerOn::Tie(on) => AskedReading::of_corner_tie(on, band).raise(),
    }
}

/// An undecided coincidence measure between `pair` as the Boolean
/// reads it: its diagnostics where it read in band, and
/// [`BooleanError::PoisonedCarrierDatum`] where a datum it compares is
/// not finite. Every door of the Boolean that reads a
/// [`CoincidenceMeasure`] takes poison through here.
#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
pub(crate) fn readable_coincidence(
    coincidence: CoincidenceMeasure,
    pair: [(Operand, FaceKey); 2],
) -> Result<Indeterminate, BooleanError> {
    match coincidence {
        CoincidenceMeasure::Unreadable(diag) => Err(BooleanError::PoisonedCarrierDatum {
            pair,
            datum: PoisonedDatum::Coincidence,
            diag,
        }),
        CoincidenceMeasure::Undecided(diag) => Ok(diag),
    }
}

/// A face tagged with the operand it belongs to, ordered A before B;
/// the one-sided cover's key half.
type OperandFace = (bool, FaceKey);

/// `(o, f)` as a cover key half: `true` for A.
fn tagged(o: Operand, f: FaceKey) -> OperandFace {
    (o == Operand::A, f)
}

/// **Which tangencies along a rim certify a GLOBAL side.** C4's cover
/// records an edge's endpoints "only when the edge's parent carrier is
/// certified to lie in one closed side of that carrier". A glued
/// tangency along a rim, or a rim junction, certifies that two carriers
/// are tangent along a CURVE — a local fact.
/// The cover needs the global one: `parent`'s carrier in one closed side
/// of `partner`'s everywhere. Tangency along a curve fixes the geometry
/// enough that local implies global exactly for these pairs, both ways
/// round:
///
/// - **plane and cylinder**: the cylinder is convex, so it lies in the
///   closed half-space of any plane tangent to it; every point of that
///   plane is at least the radius from the axis, the plane's distance to
///   it, so the plane lies in the cylinder's closed exterior.
/// - **two cylinders**: tangent along a curve only with parallel axes,
///   along a ruling — externally each lies outside the other, internally
///   the smaller lies in the larger and the larger outside the smaller.
/// - **sphere and cylinder**: tangent along a circle only centred on the
///   axis with the cylinder's radius, so the sphere lies in the closed
///   solid cylinder, and the cylinder keeps at least the radius from the
///   centre.
/// - **sphere and torus**: tangent along a circle in two ways. Centred
///   on the torus's axis, at a centre `c` every point of the centre
///   circle `C` is equidistant from, at `d`: the torus is `{x : dist(x,
///   C) = r}`, so every point of it lies between `d − r` and `d + r` of
///   `c`, on one side of a sphere of radius `d ∓ r`, and that sphere
///   keeps at least `r` from `C`, outside the open solid torus. Or
///   centred ON the centre circle with the minor radius `r` (the
///   ball-ended elbow, tangent along a meridian): every torus point is
///   `r` from `C`, so at least `r` from the centre, outside the open
///   ball, and the sphere lies within `r` of `C`, inside the closed
///   solid torus. Both are a global side.
/// - **plane and torus**: tangent along a circle only at a top or bottom
///   plane, with the torus in one half-space and the plane at least the
///   minor radius from the centre circle.
///
/// The pairs are read off the kinds of curve they may share
/// ([`geom_brep::curve_kinds`]), by the kinds that only such a pair does.
///
/// Every other pair gives no cover, and its crossing stays a typed
/// frontier. Two tori, or a torus and a cylinder, joined G1 along a
/// meridian diverge quadratically past it, so each crosses the other's
/// continuation. **That exclusion is conservative**, since the table
/// answers by KIND: a cylinder coaxial with a torus, of radius `R ± r`,
/// is tangent to it along an equator and is a global side. A kind row
/// cannot tell the coaxial cylinder from the tube chain, and admitting
/// the chain would cover a crossing, so the row stays out. Where the two are
/// glued a junction, the pose tells them apart, and the coaxial pair is
/// covered by that ([`JunctionRim::alone`]), as a cone and a sphere are; a
/// circle glued on the two faces covers them read off the circle
/// ([`GluedPairs::index`]), as it does two coaxial tori. A cone's tangent plane
/// leaves its second nappe on the other side. An edge clear of the rim of such a
/// junction is read by its ends (`reduce::off_the_rim`) and does not reach the
/// end-root door (`reduce::junction_end_window`). A spline (STEP adoption,
/// blends) carries no global convexity. Two planes, two spheres or a plane and a
/// sphere are never tangent along a curve on distinct carriers.
///
/// A tangency along a line from the witness lane is a global side by
/// the lane's own contract, both ways, and needs no row, **unless one of the
/// two is an elliptic cylinder**: two such walls may touch along one ruling
/// and cross along others, so a pair with one has a kind of curve of its own
/// and gives no cover.
fn tangency_certifies_side(parent: geom::SurfaceKind, partner: geom::SurfaceKind) -> bool {
    use geom_brep::{CoaxialArm as Arm, CurveKind};
    let sided = |kind: &CurveKind| match kind {
        CurveKind::Ruling
        | CurveKind::Parallel(Arm::CylinderSphere | Arm::SphereTorus | Arm::PlaneTorus) => true,
        // Two walls of which one is elliptic may cross along other rulings.
        CurveKind::EllipticRuling
        | CurveKind::Parallel(
            Arm::CylinderTorus | Arm::TorusTorus | Arm::ConeSphere | Arm::ConeTorus,
        )
        | CurveKind::Leg
        | CurveKind::Joint
        | CurveKind::ConeRuling
        | CurveKind::ConesCircle => false,
    };
    geom_brep::curve_kinds(parent, partner).iter().any(sided)
}

/// **What the one-sided cover certifies** about a parent face's carrier
/// against a target face's: which closed side of the target's implicit
/// residual ([`geom_brep::implicit_residual`]) holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CoverSide {
    /// One carrier: the parent lies ON the target's carrier, residual ≡ 0.
    On,
    /// One closed side, of this sign: read off the parent face's
    /// boundary once the certificate (a kind fact) says one side holds
    /// it all.
    Off(Sign),
    /// One closed side, but no definite reading said which.
    Unread,
}

impl CoverSide {
    /// Whether a point of the parent whose target residual decided
    /// `sign` is consistent with the certificate: on the carrier always,
    /// off it only on the certified side. A point on the other side is a
    /// crossing the certificate rules out, so it keeps its door.
    pub(crate) fn admits(self, sign: Sign) -> bool {
        match (self, sign) {
            (_, Sign::Zero) => true,
            (Self::Off(side), sign) => side == sign,
            (Self::On | Self::Unread, _) => false,
        }
    }
}

/// The side of `target`'s carrier the parent face lies on: the sign of
/// the target's implicit residual at the parent's boundary arc ends and
/// midpoints, each a reading of one fact ([`side_of_all`]). The record
/// holds the side and no point's reading (`BooleanSiteRead::CoverSide`):
/// a member of a box may decide a point that the box leaves open.
///
/// **One decided point names the side, past any left undecided**, in the
/// band or by a box's width. Only consulted where a certificate already says
/// that one closed side holds the whole parent CARRIER, so every point of the
/// face lies there, and a point left open can decide no other side at any
/// member. What says it, by what glued the pair:
///
/// - a tangency along a line: the witness lane's own contract;
/// - a tangency along a coaxial circle, and a junction whose carriers meet at
///   its rim alone: their sections touch once, so neither crosses the other
///   ([`JunctionRim::alone`]). This is what holds a cylinder with a torus, and
///   a cone with a ball: the ball is within one nappe, so the cone's residual,
///   which reads the nearer nappe, is negative all over it, and the whole
///   double cone is outside the ball;
/// - any other tangency or junction along a rim: the kinds' own argument
///   ([`tangency_certifies_side`]).
///
/// It is not for a face that is on one side only near a locus. The seam's
/// departure read once sampled a face's boundary this way, and an outline that
/// reached round to the other bank of its locus fooled it: which side a face
/// leaves on AT a locus is local, and the far boundary says nothing of it.
///
/// [`CoverSide::Unread`] where no point decides a side: every one on the
/// carrier, which is an answer, or one left undecided, which stays open. Where
/// some are in the band and some open by the box's width alone, it is open on
/// one of the second, which a smaller box may decide. A face can have all its
/// boundary in the band, as a wall no taller than the stretch in which the two
/// surfaces part by that.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where two points decide opposite
/// sides, which the certificate rules out.
fn read_cover_side<T: Decide>(
    parent: &Body<T>,
    face: FaceKey,
    target: &geom::Surface<T>,
    band: Band,
) -> Result<CoverSide, BooleanError> {
    let arcs = crate::rim_wedge::face_boundary_arcs(parent, face);
    let points = arcs.into_iter().flat_map(|(_, curve)| {
        let (t0, t1) = curve.params();
        [t0, geom::mid_param(t0, t1), t1].map(|t| curve.carrier().eval(t))
    });
    side_of_all(
        points.map(|p| geom_brep::implicit_residual(target, p)),
        band,
    )
}

/// The one side that `residuals` are on, for points known to be all on one
/// closed side ([`read_cover_side`], which says why and what each outcome is).
///
/// **That premise is why this is no [`climb_agreeing`]**, which answers past an
/// undecided reading only where every member of a box leaves it undecided. It
/// has to: it knows nothing of what a member would read there. Here a member
/// that decides such a point reads the same side.
///
/// # Errors
///
/// [`read_cover_side`]'s.
///
/// [`climb_agreeing`]: geom_core::ladder::climb_agreeing
fn side_of_all<T: Decide>(
    residuals: impl Iterator<Item = T>,
    band: Band,
) -> Result<CoverSide, BooleanError> {
    use geom_core::Indeterminate;
    use geom_core::k_stats::{Answered, AttemptEnd, ask, decide, step};
    // Refused on what is open, or on `None` where two points disagree.
    let readings = || {
        let mut side = None;
        // The first point left open, or the first that a box's width leaves so
        // and not the band, which is what a smaller box may decide.
        let mut open = None::<Indeterminate>;
        for residual in residuals {
            match decide(BooleanSiteRead::CoverPoint, Margin::of(residual), band) {
                Ok(Sign::Zero) => {}
                Ok(read) if side.is_some_and(|side| side != read) => return Err(None),
                Ok(read) => side = Some(read),
                Err(left) => {
                    let left = left.erased();
                    if open.is_none_or(|first| first.in_band() && !left.in_band()) {
                        open = Some(left);
                    }
                }
            }
        }
        match (side, open) {
            (None, Some(open)) => Err(Some(open)),
            (side, _) => Ok(Answered::<Sign, ()>::bare(side.unwrap_or(Sign::Zero))),
        }
    };
    let why = "one closed side holds every point, so one that decides names it at every member";
    let read = ask(
        BooleanSiteRead::CoverSide,
        || step(why, readings, Result::is_ok),
        |open| open.map_or(AttemptEnd::Unread, AttemptEnd::Undecided),
    );
    match read {
        Ok(Answered {
            answer: side @ (Sign::Positive | Sign::Negative),
            ..
        }) => Ok(CoverSide::Off(side)),
        Ok(_) | Err(Some(_)) => Ok(CoverSide::Unread),
        Err(None) => Err(BooleanError::ClassificationInvariant {
            what: "a face on one closed side of a carrier has points decided on both",
        }),
    }
}

/// What [`verify_glued_contacts`] certified, per declared pair
/// `(A face, B face)`: the certificates, not the claims.
#[derive(Debug)]
pub(crate) struct VerifiedGlue<T: geom_brep::ScalarLanes> {
    /// `Rest` and continuation pairs the face-pair door decided ONE
    /// carrier, each with that verdict, and the pairs a fold step was
    /// given one carrier.
    pub(in crate::boolean) one_carrier:
        std::collections::BTreeMap<(FaceKey, FaceKey), OneCarrierGlue<T>>,
    /// Tangencies the witness lane verified, with what the cover reads
    /// of each.
    pub(crate) tangent: std::collections::BTreeMap<(FaceKey, FaceKey), TangentCert>,
    /// Rim junctions the glue door glued, with what their readers read
    /// of each.
    pub(in crate::boolean) junction:
        std::collections::BTreeMap<(FaceKey, FaceKey), JunctionCert<T>>,
    /// The verified tangencies whose locus runs through both faces'
    /// interiors: the reduction's face–face rows
    /// ([`OperandRecords::face_face`]).
    pub(crate) touches: Vec<GluedTouch>,
    /// The point touches the door decided ([`point_touch`]), each with
    /// where its point lies: the pairs the section certificates answer
    /// without their section. One both faces hold is a row of
    /// [`Self::touches`] too.
    pub(in crate::boolean) point_touches:
        std::collections::BTreeMap<(FaceKey, FaceKey), point_touch::Where>,
    /// The curve each tangency verified along a line or a coaxial circle
    /// was decided along ([`GlueVerdict`]).
    pub(crate) loci: std::collections::BTreeMap<(FaceKey, FaceKey), crate::rim_wedge::Locus<T>>,
    /// The span of each kept locus both faces' extents along it share,
    /// over which their shared run off it is read at rest
    /// ([`GluedPairs::shared_run`]).
    pub(in crate::boolean) spans: std::collections::BTreeMap<(FaceKey, FaceKey), (T, T)>,
    /// The radius each glued coaxial circle's carriers part at, as read
    /// ([`GlueVerdict`]).
    pub(in crate::boolean) partings: std::collections::BTreeMap<(FaceKey, FaceKey), T>,
    /// The one-carrier pairs a margin decided, one row each in
    /// declaration order: a declaration's verification is a value
    /// decision, so its glue is recorded like any other
    /// ([`crate::coincidence`]).
    pub(crate) coincidences: Vec<crate::Coincidence>,
}

impl<T: geom_brep::ScalarLanes> Default for VerifiedGlue<T> {
    fn default() -> Self {
        Self {
            one_carrier: std::collections::BTreeMap::new(),
            tangent: std::collections::BTreeMap::new(),
            junction: std::collections::BTreeMap::new(),
            touches: Vec::new(),
            point_touches: std::collections::BTreeMap::new(),
            loci: std::collections::BTreeMap::new(),
            spans: std::collections::BTreeMap::new(),
            partings: std::collections::BTreeMap::new(),
            coincidences: Vec::new(),
        }
    }
}

/// A glued tangency through both faces' interiors
/// ([`VerifiedGlue::touches`]): its faces, the margin that decided it,
/// and the index of the row recording that decision in
/// [`VerifiedGlue::coincidences`], which the face–face record cites.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GluedTouch {
    pub(crate) a: FaceKey,
    pub(crate) b: FaceKey,
    pub(crate) margin: MarginDiag,
    pub(crate) row: usize,
}

impl<T: crate::props::AtRestPolicy> GluedPairs<T> {
    /// The index over `decls`, with the door's certificates, the
    /// one-sided cover they derive ([`Self::one_sided`]), and each declared pair's consumed
    /// extent measured on the operands `a` and `b` at rest. Mid-operation
    /// a face is a piece of its rest self, so that extent still encloses
    /// it, while its own box may no longer read (null scaffolding on its
    /// boundary).
    ///
    /// # Errors
    ///
    /// [`unreadable_extent`] for a declared face whose extent does not
    /// read.
    pub(crate) fn build(
        decls: &Glue<T>,
        verified: VerifiedGlue<T>,
        a: &Body<T>,
        b: &Body<T>,
        sections: section_table::SectionTable<T>,
        band: Band,
    ) -> Result<Self, BooleanError> {
        let mut pairs = Self::index(decls, verified);
        pairs.sections = sections;
        let kept = |pair| {
            let locus = pairs.verified.loci.get(&pair)?;
            Some((locus.curve(), *pairs.verified.spans.get(&pair)?))
        };
        pairs.extent = decls
            .pairs
            .iter()
            .map(|d| {
                let extent = match d.class() {
                    GlueClass::Tangent => {
                        tangent_extent((a, d.a), (b, d.b), kept((d.a, d.b)), band)
                    }
                    GlueClass::Rest | GlueClass::Continuation | GlueClass::Junction => {
                        carrier_pair::pair_extent(a, d.a, b, d.b, band)
                    }
                };
                extent
                    .map(|extent| ((d.a, d.b), extent))
                    .map_err(unreadable_extent)
            })
            .collect::<Result<_, _>>()?;
        // Which side each one-sided certificate holds its parent on.
        let body = |(is_a, _): OperandFace| if is_a { a } else { b };
        for (&(parent, target), side) in &mut pairs.one_sided {
            if *side != CoverSide::Unread {
                continue;
            }
            // The door verified every face a certificate names.
            let surface = body(target).proven_face(target.1).expect_described();
            *side = read_cover_side(body(parent), parent.1, surface, band)?;
        }
        Ok(pairs)
    }
}

impl<T: crate::props::AtRestPolicy> GluedPairs<T> {
    /// [`Self::build`] over a one-carrier certificate set alone: no
    /// verified `Tangent`, no junction and no extents.
    ///
    /// # Panics
    ///
    /// Where a pair of the set is not declared under a one-carrier class.
    #[cfg(test)]
    #[allow(clippy::panic)]
    pub(crate) fn of_one_carrier(
        decls: &Glue<T>,
        one_carrier: std::collections::BTreeSet<(FaceKey, FaceKey)>,
    ) -> Self {
        let stated = |pair: (FaceKey, FaceKey)| {
            decls
                .pairs
                .iter()
                .find(|d| (d.a, d.b) == pair)
                .and_then(GluedPair::one_carrier_glue)
                .unwrap_or_else(|| panic!("{pair:?} is declared under no one-carrier class"))
        };
        Self::index(
            decls,
            VerifiedGlue {
                one_carrier: one_carrier
                    .into_iter()
                    .map(|pair| (pair, stated(pair)))
                    .collect(),
                ..VerifiedGlue::default()
            },
        )
    }

    /// The index over `decls` with the door's certificates and the
    /// cover they derive: [`Self::build`] without the extents and
    /// without reading which side an off-carrier certificate holds.
    fn index(decls: &Glue<T>, verified: VerifiedGlue<T>) -> Self {
        // Both directions for a verified one-carrier pair (one carrier:
        // each lies ON the other) and for a tangency along a line or a
        // coaxial circle (the witness lane's kinds, plane × cylinder along
        // a ruling and parallel cylinders, and a coaxial pair tangent
        // along a parallel, each lie in one closed side of the other —
        // the lane's own contract in `geom_brep::tangent_locus`). A
        // tangency along a rim gives each direction its kinds certify
        // ([`tangency_certifies_side`]). Which side an off-carrier
        // certificate holds is read in [`Self::build`], where the bodies
        // are.
        let both = |(fa, fb): (FaceKey, FaceKey), side| {
            let (x, y) = (tagged(Operand::A, fa), tagged(Operand::B, fb));
            [((x, y), side), ((y, x), side)]
        };
        let one_sided: std::collections::BTreeMap<(OperandFace, OperandFace), CoverSide> = verified
            .one_carrier
            .iter()
            .flat_map(|(&pair, _)| both(pair, CoverSide::On))
            .chain(verified.tangent.iter().flat_map(|(&(fa, fb), cert)| {
                let (x, y) = (tagged(Operand::A, fa), tagged(Operand::B, fb));
                let (ka, kb) = cert.kinds;
                [
                    (cert.curve || tangency_certifies_side(ka, kb))
                        .then_some(((x, y), CoverSide::Unread)),
                    (cert.curve || tangency_certifies_side(kb, ka))
                        .then_some(((y, x), CoverSide::Unread)),
                ]
                .into_iter()
                .flatten()
            }))
            // A junction reads the rim row too, and for the same reason: the
            // routing's π wedge holds the outward normals aligned at every
            // station round the rim, so the two carriers are tangent along
            // the circle, and the row is a fact of a carrier pair tangent
            // along a circle (each a global side of the other), whatever
            // the faces do there. Where the pose shows the two about one
            // axis they meet at the circle alone, each on one side of the
            // other, whatever the kinds ([`JunctionRim::alone`]). It claims
            // no touch.
            .chain(verified.junction.iter().flat_map(|(&(fa, fb), cert)| {
                let (x, y) = (tagged(Operand::A, fa), tagged(Operand::B, fb));
                let (ka, kb) = cert.kinds;
                let alone = cert.alone().is_some();
                [
                    (alone || tangency_certifies_side(ka, kb))
                        .then_some(((x, y), CoverSide::Unread)),
                    (alone || tangency_certifies_side(kb, ka))
                        .then_some(((y, x), CoverSide::Unread)),
                ]
                .into_iter()
                .flatten()
            }))
            .collect();
        Self {
            map: decls
                .pairs
                .iter()
                .map(|d| ((d.a, d.b), d.class()))
                .collect(),
            verified,
            one_sided,
            extent: std::collections::BTreeMap::new(),
            sections: section_table::SectionTable::default(),
        }
    }

    /// `(f1, f2)` as the `(A face, B face)` key, for a cross-operand
    /// pair; `None` for a same-operand one, which is never declared here
    /// (operand-internal coplanarity is the producing op's merge, not
    /// this op's).
    fn key(o1: Operand, f1: FaceKey, o2: Operand, f2: FaceKey) -> Option<(FaceKey, FaceKey)> {
        match (o1, o2) {
            (Operand::A, Operand::B) => Some((f1, f2)),
            (Operand::B, Operand::A) => Some((f2, f1)),
            _ => None,
        }
    }

    /// The (operand-tagged) declared pair's consumed extent, its faces
    /// in the order asked, as [`Self::build`] measured it.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] for a pair with no
    /// measured extent: every declared pair has one, so a miss is a
    /// pair the caller took for declared that is not.
    pub(crate) fn consumed(
        &self,
        o1: Operand,
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> Result<ConsumedExtent<T>, BooleanError> {
        Self::key(o1, f1, o2, f2)
            .and_then(|key| Some(self.extent.get(&key)?.consumed()))
            .ok_or(BooleanError::ClassificationInvariant {
                what: "a declared face pair's consumed extent was not measured at rest",
            })
    }

    /// The ball of [`Self::consumed`].
    ///
    /// # Errors
    ///
    /// As [`Self::consumed`].
    pub(crate) fn reach_of(
        &self,
        o1: Operand,
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> Result<geom_brep::ExtentBall<T>, BooleanError> {
        Ok(self.consumed(o1, f1, o2, f2)?.reach)
    }

    /// **How far the (operand-tagged) glued tangency's two faces both
    /// run off its kept locus**, read at rest over the span both faces'
    /// extents share along it ([`tangent_extent`]): the arm a sector
    /// reading levers its second order at ([`sectors::SecondArm`]). `None`
    /// where the door kept no locus: a tangency routed on a rim both
    /// faces end on, and a handed tangency with no locus.
    pub(in crate::boolean) fn shared_run(
        &self,
        o1: Operand,
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> Option<GluedRun<T>> {
        Self::key(o1, f1, o2, f2).and_then(|key| self.extent.get(&key)?.across)
    }

    /// **The (operand-tagged) pair as a glued touch**, for a bound of
    /// `f1`'s read against `f2` ([`sectors::touch_side`]): its shared
    /// run ([`Self::shared_run`]) and what the caller holds of it; `None`
    /// where the pair is not glued `Tangent` along a locus the door kept,
    /// or its faces share no length of it, whose bounds read as any
    /// pair's ([`sectors::SecondArm::OwnReach`]).
    pub(in crate::boolean) fn touch(
        &self,
        o1: Operand,
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> Option<sectors::TangentTouch<T>> {
        if self.class_of(o1, f1, o2, f2) != Some(GlueClass::Tangent) {
            return None;
        }
        let run = self.shared_run(o1, f1, o2, f2)?;
        if matches!(run, GluedRun::NoLength) {
            return None;
        }
        Some(sectors::TangentTouch {
            run,
            read: self.declared_read(&[(o1, f1, o2, f2)]),
        })
    }

    /// **The rim `f1` and `f2` were glued a junction on, and the side of
    /// `f2`'s carrier `f1` is on**, where the glue holds one
    /// ([`Self::cover`]): what an edge of `f1` leaves the rim by
    /// ([`crate::bound_side::BesideRim`]). Directed, as the cover is.
    pub(in crate::boolean) fn beside_rim(
        &self,
        o1: Operand,
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> Option<(crate::rim_wedge::Rim<T>, Sign)> {
        let rim = self.junction(o1, f1, o2, f2)?.rim()?;
        match self.cover(o1, f1, o2, f2)? {
            CoverSide::Off(side) => Some((rim, side)),
            CoverSide::On | CoverSide::Unread => None,
        }
    }

    /// Whether the (operand-tagged) pair is a `Rest` or continuation
    /// declaration the door VERIFIED as one carrier — the certificate,
    /// not the claim.
    pub(crate) fn verified_one_carrier(
        &self,
        o1: Operand,
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> bool {
        Self::key(o1, f1, o2, f2).is_some_and(|k| self.verified.one_carrier.contains_key(&k))
    }

    /// **Whether a cell of operand `x_is` that bounds `faces` lies on the
    /// carrier of `face`, the other's, by the glue's record** (C4): one of
    /// `faces` is glued one carrier with it. The one reading of the record
    /// for an edge, by its two faces, a vertex, by those of its corners, and
    /// a pierced face's sectors, each by its own.
    pub(in crate::boolean) fn bounded_on(
        &self,
        x_is: Operand,
        faces: impl IntoIterator<Item = FaceKey>,
        face: FaceKey,
    ) -> bool {
        faces
            .into_iter()
            .any(|f| self.verified_one_carrier(x_is, f, x_is.other(), face))
    }

    /// **The crossing layer's one-sided cover** (C4): is the PARENT
    /// face `f1`'s carrier certified to lie in one closed side of the
    /// target `f2`'s, and which side? Directed: the answer for
    /// `(f1, f2)` says nothing about `(f2, f1)`.
    ///
    /// The certificate has exactly these sources, and no value reading:
    /// a verified `Rest` or continuation (residual ≡ 0), a tangency
    /// along a line (the witness lane's separation invariant), a
    /// tangency or junction along a rim on kinds where a tangency along a
    /// curve is a global side ([`tangency_certifies_side`]), or a junction
    /// whose carriers meet at its rim alone ([`JunctionRim::alone`]). WHICH
    /// side is read off the
    /// parent's boundary once the certificate says one side holds it
    /// ([`CoverSide`]).
    pub(crate) fn cover(
        &self,
        o1: Operand,
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> Option<CoverSide> {
        if o1 == o2 {
            return None;
        }
        self.one_sided
            .get(&(tagged(o1, f1), tagged(o2, f2)))
            .copied()
    }

    /// **The locus the (operand-tagged) pair was glued `Tangent` along**,
    /// as a carrier: every point where the two faces' carriers meet, each
    /// carrier in one closed side of the other ([`Self::cover`]), so an
    /// edge on one meets the other exactly where it meets this curve: a
    /// line (a plane and a cylinder, or two parallel cylinders, meet along
    /// their tangent ruling alone) or a circle (coaxial surfaces of
    /// revolution meet where their meridian profiles touch, once, swept
    /// about the axis, [`geom_brep::coaxial_tangent`]). Exactly, not within the
    /// band: the carriers part to second order beside the curve, so a
    /// residual the band reads zero holds over a strip about it, which a
    /// reader of this curve leaves to the band's own readings. `None`
    /// where the pair was not glued tangent along a curve the glue
    /// certified.
    pub(in crate::boolean) fn tangent_locus(
        &self,
        o1: Operand,
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> Option<geom::Curve3<T>> {
        Self::key(o1, f1, o2, f2)
            .and_then(|k| self.verified.loci.get(&k))
            .map(|locus| locus.curve())
    }

    /// The junction the (operand-tagged) pair was glued as, if it was: its rim,
    /// where the two faces touch along it, and whether their carriers meet
    /// there alone ([`JunctionRim::alone`]).
    pub(in crate::boolean) fn junction(
        &self,
        o1: Operand,
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> Option<&JunctionCert<T>> {
        Self::key(o1, f1, o2, f2).and_then(|k| self.verified.junction.get(&k))
    }

    /// Whether the (operand-tagged) pair, `f1` a face at `o1`'s vertex
    /// `vertex`, is a point touch the door decided at that vertex
    /// ([`point_touch::Where::AtVertex`]).
    pub(in crate::boolean) fn touches_at_vertex(
        &self,
        (o1, vertex): (Operand, VertexKey),
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> bool {
        Self::key(o1, f1, o2, f2)
            .and_then(|k| self.verified.point_touches.get(&k))
            .is_some_and(|&at| at == point_touch::Where::AtVertex(o1, vertex))
    }

    /// The coincidence the (operand-tagged) face pair is declared under,
    /// if any.
    pub(crate) fn class_of(
        &self,
        o1: Operand,
        f1: FaceKey,
        o2: Operand,
        f2: FaceKey,
    ) -> Option<GlueClass> {
        Self::key(o1, f1, o2, f2).and_then(|k| self.map.get(&k).copied())
    }

    /// The pairs the declaration door verified one carrier, each with
    /// a use of its verdict on its two faces of `a` and `b`, the
    /// operands as read: a `Rest` contact opposed, a continuation
    /// aligned (rung 2 of the coincidence ladder).
    ///
    /// # Panics
    ///
    /// Where a verified pair's verdict is no use on its own two faces:
    /// the glue reads a pair's verdict over its two faces on the
    /// operands it is handed, and nothing moves a record before the
    /// result's act, so a miss is a kernel defect.
    pub(crate) fn settled<'s>(
        &'s self,
        a: &'s Body<T>,
        b: &'s Body<T>,
    ) -> impl Iterator<Item = SettledPair> + 's {
        self.verified
            .one_carrier
            .iter()
            .map(move |(&(fa, fb), glue)| {
                let used = match glue.verdict() {
                    Some(verdict) => verdict.used_on((a, fa), (b, fb)),
                    None => glue.unread_use_on((a, fa), (b, fb)),
                };
                let verdict = used.unwrap_or_else(|| {
                    unreachable!(
                        "the one-carrier glue of {fa:?} and {fb:?} is no use on those faces"
                    )
                });
                SettledPair {
                    a: fa,
                    b: fb,
                    verdict,
                }
            })
    }

    /// **A use of the verdict the (operand-tagged) pair was glued one
    /// carrier on**, `f1` a face of `b1` and `f2` of `b2`: the glue
    /// door's decision, read from its record, checked by keys against
    /// the two faces and the records they wear now, and measured nowhere
    /// again (`[coincidence.booleans]`). Its faces are in A's then B's
    /// order. `None` for a pair not glued one carrier. A pair is glued
    /// one carrier where the door verified it so, the set
    /// [`Self::settled`] reads too, so the two never part.
    ///
    /// # Panics
    ///
    /// Where the pair's verdict is no use on its two faces: as
    /// [`Self::settled`].
    pub(in crate::boolean) fn glued_use(
        &self,
        (o1, b1, f1): (Operand, &Body<T>, FaceKey),
        (o2, b2, f2): (Operand, &Body<T>, FaceKey),
    ) -> Option<CarrierUse> {
        let key = Self::key(o1, f1, o2, f2)?;
        let glue = self.verified.one_carrier.get(&key)?;
        let (a, b) = if o1 == Operand::A {
            ((b1, f1), (b2, f2))
        } else {
            ((b2, f2), (b1, f1))
        };
        let used = match glue.verdict() {
            Some(verdict) => verdict.used_on(a, b),
            None => glue.unread_use_on(a, b),
        };
        Some(used.unwrap_or_else(|| {
            unreachable!("the one-carrier glue of {key:?} is no use on those faces as they stand")
        }))
    }
}

/// The cell of one operand a section germ lies in. A germ ray running
/// along a real edge of the operand lies in both faces that edge
/// bounds, so a face does not name it; the edge does. The sweep splits
/// an edge at every crossing, so both ends of a section segment along
/// an edge name the same key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locus {
    /// Inside this face, off every edge of it.
    InFace(FaceKey),
    /// Along this edge.
    OnEdge(crate::entity::EdgeKey),
}

impl Locus {
    /// The edge a germ along an edge lies on; `None` inside a face.
    pub fn edge(self) -> Option<crate::entity::EdgeKey> {
        match self {
            Self::OnEdge(e) => Some(e),
            Self::InFace(_) => None,
        }
    }
}

/// The **germ** a null-edge half faces (F9 as data, PR 5): every
/// surviving crossing record — a section-polygon edge emanating from
/// the classified vertex — lies on the intersection line of one A-face
/// and one B-face, and each null edge's two halves are spliced facing
/// its two germs. The joining step matches halves across sites by the
/// germ's per-operand [`Locus`] (equal on both operands, opposite record
/// parity — the book's he1↔he2 "opposite roles" test carried as data),
/// never by slot position or dynamic face lookups.
#[derive(Clone, Copy, Debug)]
pub struct HalfGerm<T: Real> {
    /// The half-edge facing this germ.
    pub he: crate::entity::HalfEdgeKey,
    /// The A-body face whose carrier the join's chord lanes section
    /// against: the face of the sector the germ was attributed to.
    pub a_face: FaceKey,
    /// The B-body face, likewise.
    pub b_face: FaceKey,
    /// The cell of A the germ lies in: the germ's identity on A.
    pub a_locus: Locus,
    /// The cell of B the germ lies in.
    pub b_locus: Locus,
    /// The germ's outgoing direction along the line (unit; points away
    /// from the site toward the polygon edge's other end) — the datum
    /// the joining's mutual-facing test decides on (`GermJoinRead::Facing`).
    pub dir: geom_core::Vec3<T::Value>,
    /// The loop of its face pair's section the germ rides, decided once
    /// at the germ's site where the germ is minted. Every reader of the
    /// germ takes its loop from here: the join's matching and frames,
    /// and each side's chord. Both operands' germs of one slot carry
    /// the same branch, read at the A site.
    pub branch: geom_brep::SectionPick,
}

/// One minted boolean null edge with its F9 side attribute (below ≙ IN
/// copy, above ≙ OUT copy — identity derived from the F3 chain, never
/// slot position) and its two germ facings.
#[derive(Clone, Copy, Debug)]
pub struct BoolNullEdgeRecord<T: Real> {
    /// Which operand's clone the keys index.
    pub operand: Operand,
    /// The vertex this edge was minted at: the classified vertex whose
    /// neighborhood minted it, or, for a dangling null edge whose
    /// segment another's holds whole at a shared vertex, that one's tip.
    pub at_vertex: VertexKey,
    /// The null edge.
    pub edge: EdgeKey,
    /// F9 attribute: `below_end` = IN-side copy, `above_end` = OUT-side.
    pub attr: crate::null::NullEdge,
    /// A dangling strut (single-sector double crossing, or a pierced-
    /// face ring null edge).
    pub dangling: bool,
    /// The two germ facings ([`HalfGerm`]), in mint order (the from-
    /// germ first).
    pub germs: [HalfGerm<T>; 2],
}

/// **One operand's null-edge copies**: the vertices its null edges join,
/// each on one point by construction. A vertex's copies are read
/// transitively, since a dangling null edge can hang at another's tip.
#[derive(Clone, Debug, Default)]
pub(super) struct NullCopies(std::collections::BTreeMap<VertexKey, Vec<VertexKey>>);

impl NullCopies {
    /// `operand`'s null edges among `null_edges`.
    pub(super) fn of_operand<T: Real>(
        null_edges: &[BoolNullEdgeRecord<T>],
        operand: Operand,
    ) -> Self {
        let mut map: std::collections::BTreeMap<VertexKey, Vec<VertexKey>> =
            std::collections::BTreeMap::new();
        for r in null_edges.iter().filter(|r| r.operand == operand) {
            let (u, w) = (r.attr.below_end, r.attr.above_end);
            map.entry(u).or_default().push(w);
            map.entry(w).or_default().push(u);
        }
        Self(map)
    }

    /// `v`, then every vertex null edges join it to, transitively, in
    /// the order the walk meets them.
    pub(super) fn of(&self, v: VertexKey) -> Vec<VertexKey> {
        let mut out = vec![v];
        let mut i = 0;
        while let Some(&at) = out.get(i) {
            for &c in self.0.get(&at).into_iter().flatten() {
                if !out.contains(&c) {
                    out.push(c);
                }
            }
            i += 1;
        }
        out
    }
}

/// The site a corresponding null-edge pair was minted at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairSite {
    /// A vertex-vertex classification at this contact record.
    VertexVertex(VvContact),
    /// A vertex of A piercing a face of B.
    VertexAOnFaceB(VfContact),
    /// A vertex of B piercing a face of A.
    VertexBOnFaceA(VfContact),
}

/// **Explicit cross-body correspondence** (F9/F12): the A-side null
/// edge and the B-side null edge minted together for one section-
/// polygon vertex — as data, never correlated array order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NullEdgePairRecord {
    /// The A-clone null edge.
    pub a_edge: EdgeKey,
    /// The B-clone null edge.
    pub b_edge: EdgeKey,
    /// Where the pair was minted.
    pub site: PairSite,
}

/// A pierced-face ring insertion record: the lone ring vertex minted
/// inside the pierced face at the pierce point (the `vtxfacclassify`
/// delta 3 — see `vtxfac` module docs for the designed Euler sequence).
/// One ring serves every pierce of its face at its point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PierceRingRecord {
    /// Which operand's clone holds the pierced face.
    pub operand: Operand,
    /// The pierced face.
    pub face: FaceKey,
    /// The ring vertex at the pierce point.
    pub ring_vertex: VertexKey,
    /// The piercing vertices the ring serves, in the other operand's
    /// clone keys.
    pub pierces: Vec<VertexKey>,
    /// Each two of those pierces' germs that lie along one direction (two
    /// cones touching along a ray in the face), an order the ring broke
    /// by their chords (`vtxfac::germ_order`), leaving a corner of no
    /// angle between them: the strut halves facing them, the germ first
    /// clockwise about the face's outward normal first.
    pub ties: Vec<[HalfEdgeKey; 2]>,
}

/// **Two pierces of one face decided one point** (`vtxfac::ring_groups`):
/// the other operand's vertices `a` and `b`, which one ring serves. Where
/// they sit on two point keys the ledger records the decision, its
/// margin kept, beside a vertex-vertex record of that operand's
/// (`ops::ledger`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct RingTie {
    /// The piercing operand.
    pub operand: Operand,
    pub a: VertexKey,
    pub b: VertexKey,
    /// The margin `BooleanOpsRead::OneVertex` decided Zero.
    pub margin: geom_core::MarginDiag,
}

impl<T: crate::props::AtRestPolicy> BooleanReduction<T> {
    /// The ring serving `vertex`'s pierce of the `pierced` operand's
    /// face, as an index into [`Self::pierce_rings`].
    fn ring_of(&self, pierced: Operand, vertex: VertexKey) -> Option<usize> {
        self.pierce_rings
            .iter()
            .position(|r| r.operand == pierced && r.pierces.contains(&vertex))
    }
}

/// **The vertex of `body` at `p`**, the first in arena order (D9) that
/// [`one_vertex_at`] reads at `p`, with the margin that put it there.
///
/// # Errors
///
/// The band's escalation where a vertex sits in its gap.
pub(crate) fn vertex_at<T: Decide>(
    body: &crate::body::Body<T>,
    p: Point3<T>,
    band: Band,
) -> Result<Option<(crate::entity::VertexKey, MarginDiag)>, Escalation<BooleanOpsRead>> {
    for (v, q) in body.vertex_points() {
        // question-mark: which — vertex_at names which vertex is at the point.
        if let Some(margin) = one_vertex_at(BooleanOpsRead::OneVertex, p, q, band)? {
            return Ok(Some((v, margin)));
        }
    }
    Ok(None)
}

/// The result of [`boolean_reduce`]: both operands' annotated clones
/// plus every record the PR 5 joining step consumes.
#[derive(Debug)]
pub struct BooleanReduction<T: crate::props::AtRestPolicy> {
    /// The op the classification was performed for.
    pub op: BooleanOp,
    /// Each operand's slit and ring tips, A's then B's, read at rest
    /// ([`crate::sector_shape::SlitTips`]).
    pub(crate) slit_tips: [crate::sector_shape::SlitTips; 2],
    /// The annotated A clone (crossings split, null edges inserted).
    pub a: Body<T>,
    /// The annotated B clone.
    pub b: Body<T>,
    /// The reduction's working contact set (the three ON-sets). Each
    /// row cites the reduction's own decisions (`pending`), which the
    /// carry onto the result renumbers onto the result's coincidences.
    pub contacts: ReductionContacts,
    /// Every null edge minted, both operands, insertion order.
    pub null_edges: Vec<BoolNullEdgeRecord<T>>,
    /// Each operand's null-edge copies, checked as each null edge was
    /// recorded ([`NullEdges::extend`]).
    pub(crate) copies: [crate::lineage::NullEdgeCopies; 2],
    /// The cross-body correspondence pairs.
    pub null_pairs: Vec<NullEdgePairRecord>,
    /// Pierced-face ring insertions.
    pub pierce_rings: Vec<PierceRingRecord>,
    /// `(A face, B face)`, in clone keys, sorted and deduplicated: each
    /// pair of coincident faces whose Eq. 15.3 lump keeps one copy of
    /// a region they share and drops the other, so the result holds
    /// either face's region through the other ([`fate`]).
    pub covered: Vec<(FaceKey, FaceKey)>,
    /// What the covered pairs owe the dropped copies: the kept edges
    /// along which a dropped face's fate changes, and the dropped
    /// sectors held wholly ([`fate`]).
    pub(crate) fates: fate::Fates<T>,
    /// The `Rest` declarations `(A face, B face)` the declaration door
    /// verified one carrier with opposed senses: the REST-contact pairs
    /// the containment fallback's extent scans exempt, read rather than
    /// re-verified.
    pub(crate) rest_contacts: Vec<(FaceKey, FaceKey)>,
    /// The rim junctions the glue door glued, `(A face, B face)`
    /// (C4's `Junction`): the pairs the no-crossings section pass
    /// answers by the junction's arm where the section is one tangent
    /// loop ([`ops::Exempt::NoCrossings`]).
    pub(in crate::boolean) junction_contacts: Vec<(FaceKey, FaceKey)>,
    /// The point touches the declaration door decided, `(A face, B
    /// face)` ([`point_touch`]), held by both faces or at a vertex of
    /// one: the pairs the section certificates answer without their
    /// section, the touch being all of where they meet.
    pub(in crate::boolean) point_touches: Vec<(FaceKey, FaceKey)>,
    /// Every cross-operand face pair the declaration door verified ONE
    /// carrier on the operands at rest (rung 2), sorted and
    /// deduplicated. The whole-shell `On` verdict reads these
    /// (`shell_witness::on_verdict`).
    pub(crate) coincident: Vec<SettledPair>,
    /// Every vertex the reduction minted off its operands' cells, both
    /// clones ([`Mints`]).
    pub(crate) mints: Mints,
    /// Every operand edge piece the sector passes classified beside a
    /// vertex ([`EdgePieceClass`]), sorted.
    pub edge_classes: Vec<EdgePieceClass>,
    /// The operand edges the sector passes read along one line
    /// ([`SharedRim`]), sorted.
    pub shared_rims: Vec<SharedRim>,
    /// Every vertex in one pair whose partner the sector passes read
    /// nothing of ([`UnreadPartner`]), sorted.
    pub unread_partners: Vec<UnreadPartner>,
    /// The coincidences the declaration door decided from values whose
    /// faces the sweep found meeting ([`glue::touched`]), in operand
    /// keys ([`crate::coincidence`]).
    pub coincidences: Vec<crate::Coincidence>,
    /// The vertex identities the sweep decided, in decision order: the
    /// rows [`Self::contacts`] cite ([`crate::Backing::Decided`] names
    /// an index here), each one decided with a margin emitted into the
    /// result's coincidences ([`reduce::PendingRow`]).
    pub(crate) pending: Vec<reduce::PendingRow>,
    /// Each face–face row's decision in [`Self::pending`], with the
    /// index in [`Self::coincidences`] of the row the glue door
    /// recorded for it: one decision, one row.
    pub(crate) glued: Vec<(u32, u32)>,
    /// The line each glued tangency verified along a line was decided
    /// along, by its pair in operand keys ([`GlueVerdict::of_rows`]).
    pub(crate) tangent_loci:
        std::collections::BTreeMap<(FaceKey, FaceKey), crate::rim_wedge::Locus<T>>,
    /// The radius each glued coaxial circle's carriers part at, by its
    /// pair in operand keys ([`GlueVerdict::of_rows`]).
    pub(in crate::boolean) tangent_partings: std::collections::BTreeMap<(FaceKey, FaceKey), T>,
    /// Each pair of pierces one ring serves, decided one point
    /// ([`RingTie`]).
    pub(crate) ring_ties: Vec<RingTie>,
    /// The operation's section table, built at the glue door
    /// ([`section_table`]).
    pub(crate) sections: section_table::SectionTable<T>,
}

/// A cross-operand face pair the coincidence ladder settled one
/// carrier, with its orientation ([`BooleanReduction`]'s `coincident`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SettledPair {
    /// The A face, in A's keys.
    pub(crate) a: FaceKey,
    /// The B face, in B's keys.
    pub(crate) b: FaceKey,
    /// A use of the one-carrier verdict the pair was glued on.
    pub(in crate::boolean) verdict: CarrierUse,
}

impl<T: crate::props::AtRestPolicy> BooleanReduction<T> {
    /// Opens a surgery scope on each operand body — the join's
    /// declaration that tier 1 is paid once per operand at its end
    /// rather than once per Euler operator inside it
    /// ([`crate::surgery`]).
    ///
    /// **Guardless, and this is one of the two sites in the crate
    /// where it has to be.** A [`crate::construction::Surgery`] would borrow
    /// `self.a` for the scope's whole span, and the join takes the
    /// WHOLE reduction — both bodies, the contacts, the null-edge
    /// records — so the guard and the call cannot both exist. What
    /// makes the pair safe here is that the reduction is a local of
    /// the pipeline that opened it: a refusal on the way drops it, and
    /// no later call can reach a body a scope was left open on.
    pub(crate) fn enter_join_surgery(&mut self) {
        self.a.enter_surgery();
        self.b.enter_surgery();
    }

    /// Closes both scopes [`Self::enter_join_surgery`] opened, sweeping
    /// each operand **only if the join succeeded**.
    ///
    /// A refusal mid-join leaves a partially carved operand that no
    /// door undertook to certify, so the sweep is the success path's.
    pub(crate) fn leave_join_surgery(&mut self, joined: bool) {
        if joined {
            self.a.leave_surgery_and_sweep();
            self.b.leave_surgery_and_sweep();
        } else {
            self.a.leave_surgery();
            self.b.leave_surgery();
        }
    }

    /// The minted null edges of one operand's clone, insertion order —
    /// PR 5 (joining) walks each solid's scaffolding separately; this
    /// is the per-operand view of [`Self::null_edges`].
    pub fn null_edges_of(&self, operand: Operand) -> impl Iterator<Item = &BoolNullEdgeRecord<T>> {
        self.null_edges.iter().filter(move |r| r.operand == operand)
    }
}

/// Which site raised [`BooleanError::CurvedPairUnsupported`]. They
/// share one meaning — this pair of face kinds has no sound lane under
/// this op — and differ in when it is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PairRefusalSite {
    /// The operand gate, up front: a kind with no wired arm whose box
    /// may meet an undeclared face of the other operand.
    OperandGate,
    /// The operand gate, up front: a screw's wall and a face that neither
    /// keeps clear of it nor is a plane square to its axis
    /// ([`geom_brep::screw_stand`]).
    ScrewStand,
    /// The crossings path's interior-loop guard, after the reduction:
    /// the section certificate (`section_cert`) could not certify a face
    /// pair free of a closed loop interior to both faces — an
    /// intractable pose, a tangency, a certified interior loop, an
    /// undecided witness, or a face whose boundary walk could not be
    /// read (R-unread). The site carries no refusal reason; the
    /// no-crossings path's [`BooleanError::FallbackExtentUnsupported`]
    /// does. A pair whose section's reading ran out of a cap is not
    /// raised here: it refuses as its section does
    /// ([`BooleanError::GermSectionUnbuilt`]).
    InteriorLoopGuard,
}

/// Which lane raised [`BooleanError::EdgeCarrierUnsupported`]. Each
/// reads an edge's carrier and has a row for a line, a circle and an
/// ellipse; the site says what it could not do with a spiric or a
/// spline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EdgeCarrierSite {
    /// The sweep's crossing lane against a plane face of the other
    /// operand.
    PlanarCrossing,
    /// The sweep's crossing lane against a curved face of the other
    /// operand.
    CurvedCrossing,
    /// The join's section frame for a germ that runs along an edge of
    /// one solid alone. An edge of both has its two ends, on any carrier.
    GermFrame,
    /// The join's ring lane, winding the run of a face's loop that a new
    /// face is walled off along.
    RingRun,
}

impl EdgeCarrierSite {
    /// What the lane could not do with the edge, completing "the
    /// Boolean cannot yet".
    #[must_use]
    pub const fn clause(self) -> &'static str {
        match self {
            Self::PlanarCrossing => {
                "find whether or where such an edge crosses a plane face of the other operand"
            }
            Self::CurvedCrossing => {
                "find whether or where such an edge crosses a curved face of the other operand"
            }
            Self::GermFrame => "join the two solids along such an edge",
            Self::RingRun => "orient a new face whose boundary runs along such an edge",
        }
    }
}

/// **What stopped a reading of one operand's face against the other's
/// faces about a shared line** ([`BooleanError::LineMaterialUnread`]).
///
/// **The façade does not carry this rung, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// Every case ends in one recourse, parting the faces along the edge by
/// more than the input tolerance, so nothing a person does differs by
/// case, and the refusal's sentence names it. A Rust caller can already
/// name and match it, since `pncad` re-exports `topo` whole.
///
/// **The falsifier is a caller that acts on the case by itself**: a
/// driver that lifts a face off the line when it reads
/// [`LineUnread::Along`], say. Then carry it and delete this paragraph
/// and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineUnread {
    /// The face's bound runs along the line itself, or lies on two faces
    /// of the other operand at once (that operand touching itself along
    /// the line).
    Along,
    /// The other operand's faces about the line lie too close to each
    /// other or to the face for its side of them to be placed: a sliver
    /// or a thin wedge, within the input tolerance.
    Unplaced,
    /// A face's edge, which the glue's record puts on a face of the other
    /// operand, runs so near the line that the error of its own tangent
    /// could turn it across: the tangent stands as far off its own face as
    /// the edge stands from the line.
    EdgeByLine,
    /// A face's edge reads on one side of a face of the other operand
    /// along its own extent and on the other at its point there: the two
    /// stand within the input tolerance of each other near the line.
    Contradicted,
    /// The other operand's faces about the line give no reference to read
    /// the face's side by: they are whole planes about it, or every arc
    /// to a reference decidedly meets the line, whatever the band
    /// (`link::Unread::NoReference`). A limit.
    NoReference,
}

/// One sector read of a vertex, named in
/// [`BooleanError::VertexReadTwice`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectorRead {
    /// The vertex-on-face pass that classifies the vertex against this
    /// face of the other operand.
    Pierce(FaceKey),
    /// The vertex-vertex pass that pairs the vertex with this vertex of
    /// the other operand.
    Pair(VertexKey),
}

/// Why the pairs at a shared vertex took no choice of starts
/// ([`BooleanError::SharedVertexCrossings`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SharedStarts {
    /// Every choice of the pairs' starts leaves a run holding another
    /// pair's cut: a pair's curve with partner curves on both of its
    /// sides.
    NoneClear,
    /// More crossing pairs share the vertex than the choice reads
    /// (`insert::CHOICE_PAIRS`), and none was read.
    TooMany {
        /// How many crossing pairs share it.
        pairs: usize,
    },
}

/// How a partner whose link runs along a touched face meets it where
/// the side of the face its solid lies on is not read
/// ([`BooleanError::PartnerAlongFace`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AlongFace {
    /// The face is curved: an edge in its tangent plane leaves it only
    /// at second order, by the two carriers' relative curvature.
    Curved,
    /// A face of the partner lies on the face.
    FaceOnFace,
    /// A face of the touching vertex lies on the face.
    Flush,
    /// A face of the touching vertex and one of the partner lie in one
    /// plane.
    FacesInOnePlane,
}

/// **Whose record a [`BooleanError::CarryRefused`] refused**, which says
/// what the refusal's record index counts.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// A Rust caller can already name and match it — `pncad` re-exports
/// `topo` whole — and the refusal's sentence names whose record it was,
/// and the refusal it carries ([`super::CarryRefusal`]) says what went
/// wrong the same way for each. Carrying it
/// would add the CUR3 property row and a Python word with no reader that
/// acts on the difference.
///
/// **The falsifier is a caller that repairs its own records** — one that
/// drops or re-derives an operand's record the carry refused before
/// retrying: it must tell an operand's record from the op's own, and the
/// index from which list. Then carry it and delete this paragraph and the
/// disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefusedRow {
    /// One of the operand's carried records: the index is that
    /// operand's record list's.
    Carried(Operand),
    /// A ring tie the reduction decided on the operand, carried as its
    /// records are: the index counts the ties carried on that operand.
    RingTie(Operand),
    /// A record the reduction found: the index is its working set's.
    Found,
    /// A record of the result the parting read again on a face it parted
    /// an edge in, and refused (stale where it meets none of the face's
    /// cells after the parting): the index is the result's record list's
    /// as the parting's divisions rewrote it. No row reaches it with a
    /// valid input.
    PartingReread,
    /// A record of the result the merge after the parting carried onto
    /// the faces it merged: the index is the result's record list's as
    /// the parting left it. No row reaches it with a valid input.
    PartingMerge,
}

/// **Which construction a slit's line lacks**
/// ([`BooleanError::SlitLineCrossed`]): the other solid has an edge
/// along an operand's slit or ring, and the germs on the line are not
/// built where the material places them, for the reason each case
/// names.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// Every case is a construction gap with no lever, so nothing a person
/// does differs by case, and the refusal's sentence names it. A Rust
/// caller can already name and match it, since `pncad` re-exports
/// `topo` whole.
///
/// **The falsifier is a caller that acts on the case by itself**: a
/// driver that moves a part off the slit's line when it reads
/// [`SlitLineGap::CrossedTwice`], say. Then carry it and delete this paragraph
/// and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlitLineGap {
    /// One solid's material about the line, a wedge with a face of its
    /// own folded in, crosses the other's twice at the slit's tip.
    CrossedTwice,
}

impl SlitLineGap {
    /// The gap in the refusal's words.
    pub(super) const fn words(self) -> &'static str {
        match self {
            Self::CrossedTwice => {
                "one solid's material about the line crosses the other's twice at the tip"
            }
        }
    }
}

/// **Which of [`BooleanError::SlitFaceGlued`]'s constructions is not
/// built**: the face carrying a slit or ring is glued to a face of the
/// other solid, and the result along the slit is not built, for the
/// reason each case names.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// Every case is a construction gap with no lever, so nothing a person
/// does differs by case, and the refusal's sentence names it. A Rust
/// caller can already name and match it, since `pncad` re-exports
/// `topo` whole.
///
/// **The falsifier is a caller that acts on the case by itself**: a
/// driver that flattens a curved face carrying a slit when it reads
/// [`SlitFaceGap::TipUnread`], say. Then carry it and delete this
/// paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlitFaceGap {
    /// The join's ring run along the slit encloses no area, on a lane
    /// that does not read the sliver between the slit's two edges (a
    /// cylinder wall's, closed along a section plane)
    /// (`join::choose_roles`).
    RingRun,
    /// The join's run along the slit walls off the sliver from neither
    /// side without separating a pending pair (`join::best_arc`).
    ArcsSeparate,
    /// A fate cut through the dropped one of the two flush faces ends at
    /// the slit's tip, where the face's turn is not read: a curved face,
    /// a curved edge on the tip's loop, or half-turns both ways
    /// (`fate::tip_wraps`).
    TipUnread,
}

impl SlitFaceGap {
    /// The gap in the refusal's words.
    pub(super) const fn words(self) -> &'static str {
        match self {
            Self::RingRun => {
                "the join's run along it encloses no area on a lane that reads no sliver"
            }
            Self::ArcsSeparate => {
                "the join's run along it walls off the sliver from neither side without \
                 separating a pending pair"
            }
            Self::TipUnread => {
                "a cut through the dropped flush face ends at its tip, where the face's turn is \
                 not read"
            }
        }
    }
}

/// **Why a node of a pair's section is not built**
/// ([`BooleanError::NodeUnbuilt`]): an equal cylinder pair's, or a cone
/// face's crossing tangency, for every reason but
/// [`Self::SeamRaysUnparted`], which any node with an arc leaving and
/// returning to it can reach.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// A Rust caller can already name and match it — `pncad` re-exports
/// `topo` whole — and the refusal's sentence names the case and states
/// its own recourse, which is all a person acts on: move or turn the
/// parts. Carrying it would add the CUR3 property row and a Python word
/// with no reader that acts on the difference.
///
/// **The falsifier is a caller that acts on the case by itself**: a
/// placement driver that, reading `Corner`, turns the cornered part about
/// its own axis until the corner leaves the crossing point. Then carry it
/// and delete this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeWhy {
    /// A face round the operand's vertex at the node is neither a face
    /// of its wall nor a plane.
    CurvedNeighbour(Operand),
    /// A plane face round the operand's vertex at the node lies in the
    /// walls' tangent plane there.
    TangentNeighbour(Operand),
    /// Two transverse faces of the operand stand at the node: a second
    /// plane face beside a cap, or a cap whose two edges there do not
    /// leave it opposite.
    Corner(Operand),
    /// Two edges at the node lie in one of its sectors and their order is
    /// not read: every edge of the operand's in one sector, or an edge of
    /// the operand's in a sector the partner's rim cuts that is neither
    /// its rim's nor a line the sweep read on one side of the partner's
    /// cap or lying in it.
    EdgesInOneSector(Operand),
    /// Two rims through the node leave it tangent to each other, their
    /// caps' line lying in the walls' tangent plane: naming the operand
    /// whose rim is a straight ruling of its wall where one is, and both
    /// (`None`) otherwise.
    TangentRims(Option<Operand>),
    /// Two rims through the node end their walls at caps on one plane.
    CoplanarCaps,
    /// Two vertices of the operand stand at one node.
    TwoVertices(Operand),
    /// A vertex of the operand the node pass claims has contacts reaching
    /// past its node: a face of the other operand that is none of the
    /// node's, or a vertex the sweep did not tag at the same node.
    ContactsPastNode(Operand),
    /// The node lies on an edge or a vertex of the operand's face the
    /// sweep recorded no vertex at.
    UntaggedBoundary(Operand),
    /// The operand's face trim gives the node no verdict.
    Unplaced(Operand),
    /// A crossing of an edge of one operand with the other's wall lies
    /// at the node: its germ reads neither ellipse.
    GermOnNode,
    /// An edge of the operand leaves the node along one of the section's
    /// two ellipses.
    EdgeAlongBranch(Operand),
    /// A seam of the result closes at the node along an arc that leaves
    /// it and comes back along two rays the band does not part, so which
    /// way the seam runs is not read (`zip::one_vertex_sense`): a node
    /// whose two lines all but coincide, as at a cone's apex on a curved
    /// face near the tilt where the face's tangent plane leaves the cone.
    SeamRaysUnparted,
}

thread_local! {
    /// Whether the pierce pass reads none of the bisector planes the
    /// sweep recorded ([`forget_branches`]).
    static FORGET_BRANCHES: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Makes every boolean on this thread read its pierces as though the
/// sweep had recorded no bisector plane for any of them, until called with
/// `false`: each pierce then reads the pierced face's tangent plane, the
/// fallback a missing record takes (`vtxfac::read_vertex_on_face`).
/// `sweep-testing` only.
#[cfg(feature = "sweep-testing")]
pub fn forget_branches(on: bool) {
    FORGET_BRANCHES.with(|f| f.set(on));
}

/// **Why a germ pair's section was not built**
/// ([`BooleanError::GermSectionUnbuilt`]): the section's refusal at the
/// glue door, or its carry's, each held whole and rendered by its own
/// type, sentence and recourse together.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// A Rust caller can already name and match it — `pncad` re-exports
/// `topo` whole — and the refusal's sentence names the case and ends on
/// its payload's recourse: a geometry lever where the surfaces can be
/// moved off a tangency, `f64` where the scalar has no lane, and
/// otherwise the kernel's limit, its defect, the format's range, or "not
/// yet". Carrying it would add the CUR3 property row and a Python word
/// with no reader that acts on the difference.
///
/// **The falsifier is a caller that acts on the case by itself**: a
/// driver that re-runs an operation at `f64` when it reads `NoLane`,
/// or nudges a part when it reads a tangent `Unminted`. Then
/// carry it and delete this paragraph and the disposition row with it.
#[derive(Clone, Debug)]
#[cfg_attr(test, derive(strum::EnumDiscriminants))]
#[cfg_attr(
    test,
    strum_discriminants(name(SectionUnbuiltKind), derive(strum::EnumIter))
)]
pub enum SectionUnbuilt {
    /// The pair's section refused at the glue door with no margin in the
    /// band: an operand whose radius is not definitely positive, say, or a
    /// sweep out of the cells it may read.
    Refused(geom_brep::SectionError),
    /// The section's carry refused, decided. A carry that escalated or
    /// desynced is not this: it refuses as the decision and as the join's
    /// desync (`join::section_unbuilt`).
    Carry(geom_brep::CarryRefusal),
}

impl SectionUnbuilt {
    /// The cap of the kernel's that ran out reading the section or
    /// marching it, or `None` where no cap stopped it.
    const fn ran_out(&self) -> Option<geom_core::work::RanOut> {
        match self {
            Self::Refused(geom_brep::SectionError::Spent(cap)) => Some(*cap),
            Self::Refused(_) => None,
            Self::Carry(refusal) => refusal.ran_out(),
        }
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Refused(e) => write!(f, "{}", geom_brep::recourse::read_at(e, at)),
            Self::Carry(e) => write!(f, "{}", geom_brep::recourse::read_at(e, at)),
        }
    }
}

geom_brep::ended_by_write!(SectionUnbuilt);

/// The datum a [`BooleanError::PoisonedCarrierDatum`] could not read.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph as its home). A Rust
/// caller can already name and match it — `pncad` re-exports `topo`
/// whole — and the Python door says which refusal it rides in
/// (`poisoned_carrier_datum`) and carries its sentence, which names the
/// datum. Publishing it owes the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must tell a poisoned normal
/// from a poisoned coincidence datum** without reading the sentence.
/// When the façade carries the reading, delete this paragraph and the
/// disposition row with it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoisonedDatum {
    /// A plane's normal, read by the plane ladder's parallelism rung.
    Normal,
    /// A datum the pair's coincidence is measured on: a plane's offset,
    /// or a curved carrier's axis, centre or radius
    /// ([`geom_brep::CoincidenceMeasure::Unreadable`]).
    Coincidence,
}

/// What is not read where an edge crosses a face beside the face's boundary
/// ([`BooleanError::CurvedPierceUnsupported`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph as its home). A Rust
/// caller can already name and match it, since `pncad` re-exports `topo`
/// whole. The Python door says which refusal it rides in
/// (`curved_pierce_unsupported`) and carries its sentence, which says what
/// is not read. Publishing it owes the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must act on which of these
/// is not read** without reading the sentence. All four sentences end in
/// one recourse, `geom_core::MOVE_RECOURSE`. When the façade carries the
/// reading, delete this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrimUnread {
    /// The edge comes within the band of the boundary at two places decided
    /// apart, and the crossing is one meeting with at most one of them.
    TwoPlaces,
    /// The edge lies along the face's surface from its end to the crossing,
    /// and comes within the band of the boundary at places on the way that
    /// are decided apart and in no decided order.
    Order,
    /// Whether the edge stays on the face's surface from the crossing to
    /// the place it meets the boundary.
    Stretch,
    /// How the edge meets a curve of the boundary there.
    Member,
}

impl TrimUnread {
    /// What the refusal says of it, after the crossing it is beside.
    const fn said(self) -> &'static str {
        match self {
            Self::TwoPlaces => {
                "the edge comes that close to the boundary at two places there, and the \
                 Boolean cannot tell which of them it crosses at"
            }
            Self::Order => {
                "the edge comes that close to the boundary at several places on its way there, \
                 and the Boolean cannot tell which of them comes first"
            }
            Self::Stretch => {
                "the Boolean cannot yet settle whether the edge stays on that face from the \
                 crossing to the boundary"
            }
            Self::Member => {
                "the Boolean cannot yet settle whether the edge meets the boundary there"
            }
        }
    }
}

/// The way past an operation that joins two pieces resting on each other.
const JOINED_REST_RECOURSE: &str = "Recourse: do the operation with one of those pieces at a \
     time, or keep what joins them off one of them";

/// The way past two faces that stay within the tolerance of each other on two
/// surfaces: one piece at a time meets the same nearness, so the faces move
/// apart first, or onto one surface, where [`JOINED_REST_RECOURSE`] is the way.
const UNPARTED_REST_RECOURSE: &str = "Recourse: move those faces clearly apart, or make them one \
     surface and do the operation with one piece at a time";

/// The way past an operation that joins two pieces whose touch nothing states.
/// It does not say to unite the two first, or to act on one at a time: a
/// Boolean that meets the touch between its own operands may not build it
/// either.
const JOINED_TOUCH_RECOURSE: &str = "Recourse: move the two pieces clearly apart, or let the \
     operation take in the place where they meet";

/// **Why whether two faces rest on each other over an area was not read**
/// ([`BooleanError::JoinedRestUnread`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph as its home). A Rust
/// caller can already name and match it, since `pncad` re-exports `topo`
/// whole. The Python door says which refusal it rides in
/// (`joined_rest_unread`) and carries its sentence, which says what was
/// not read. Publishing it owes the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must tell two faces that no
/// reading parts from two on one surface** without reading the sentence:
/// their recourses differ, and each sentence ends in its own. When the
/// façade carries the reading, delete this paragraph and the disposition
/// row with it.
#[derive(Clone, Debug, PartialEq)]
pub enum RestUnread {
    /// Whether the two lie on one surface did not decide.
    Carriers(geom_brep::CarrierEqError),
    /// The face-pair door has no reading of the two.
    Pair(PairUnread),
    /// They lie on one surface, facing each other, and whether they share an
    /// area there was not read. The refusal's cells are the result's.
    Area(Box<crate::ChartRegionError>),
    /// No reading says that they share an area, and none proves that they do
    /// not: two faces on two surfaces, one of which stays within the band of
    /// the other's over every point of it read, or two spline faces.
    Unparted,
}

impl RestUnread {
    /// This cause's standing: the reading's own.
    fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::Refusal;
        match self {
            Self::Carriers(why) => Ok(Refusal::Margin(why.reported())),
            Self::Pair(_) | Self::Unparted => Ok(Refusal::Limit),
            Self::Area(why) => why.refusal(),
        }
    }
}

impl core::fmt::Display for RestUnread {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Carriers(why) => write!(
                f,
                "whether two of their faces lie on one surface is too close to call ({})",
                why.reported()
            ),
            Self::Pair(_) => f.write_str("two of their faces have no reading against each other"),
            Self::Area(_) => f.write_str(
                "two of their faces lie on one surface, and whether they share an area there \
                 could not be read",
            ),
            Self::Unparted => {
                f.write_str("whether two of their faces share an area could not be read")
            }
        }
    }
}

/// Typed failure of [`boolean_reduce`]; the operands are never touched.
#[derive(Debug, Clone)]
pub enum BooleanError {
    /// The run's tolerance cannot form a valid band (D4 residue).
    ///
    /// An abort: an invalid input (row 1(a)), a tolerance that forms no band.
    Band(BandError),
    /// A face's kind has no wired boolean arm at the classification
    /// site that met it (M5 PR 9: the F5 planar-only gate retired PER
    /// C5 TABLE ARM — every kind on the operand roster passes the
    /// gate and pair-level refusals fire where an arm is actually
    /// exercised, citing the table's routing; `Approx` keeps the gate
    /// refusal).
    ///
    /// What is missing at the raising site is the boolean's own
    /// crossing layer for the kind — edge×face sweep events, curved trim
    /// containment, and the fitted-chord join lane — even where
    /// `geom_brep::intersect::route` already implements the pair at the
    /// INTERSECTION layer (plane×NURBS). One raising site is the
    /// germ-pair JOIN dispatch's catch-all (`join::bool_connect`), so
    /// a `(Sphere, Sphere)` or `(Cylinder, Sphere)` germ reaches it too,
    /// not only a cone or torus one; the pairs that dispatch does wire
    /// are stated once, at `meeting_recourse`. The pair-general
    /// SECTION-FRAME dispatch beside it is wider, but a frame is not a
    /// join arm: it names the locus's centre and axis for the facing
    /// test and moves no seam lane.
    ///
    /// `kind` is one half of the pair and says nothing about the other,
    /// so the Display never reads as "this kind is unsupported": a
    /// sphere reaches here from a sphere×sphere germ while plane×sphere
    /// is live. The Display is written for the person holding the
    /// mouse: what could not be done and the recourse, never this
    /// routing.
    ///
    /// A limit: a face kind's arm at this site not built (row 2).
    CurvedBooleanUnsupported {
        /// The offending operand and face.
        operand: Operand,
        /// The face.
        face: FaceKey,
        /// Its surface kind — the C5 table row the refusal cites.
        kind: geom::SurfaceKind,
    },
    /// A pierce's FIRST-ORDER material verdict could not be resolved
    /// against the pierced face's curvature, and no second-order reading
    /// stands in for it: a held pierce's face leaves the pierced face
    /// within about `2·sqrt(band/R)` radians of tangent (`R` the curved
    /// face's smallest radius of curvature), so the largest separation
    /// its run certifies past the sagitta does not clear the band
    /// (`VertexGlueRead::HeldPierceCurved`, `vtxfac::faces_holding_pierce`); or a
    /// sector bound's charge (`BoundSideRead::SectorSideCurved`) was
    /// decided Zero at a lever that is read, which ties the bound
    /// (`bound_side::TiedBy::Charge`). At one that is a bound (a spline
    /// face's, or a curve's side of a bound, `sectors::charged_side`) a
    /// charge not past the band is undecided instead.
    /// A bound against a carried face that no departure reads
    /// (`sectors::side_read`'s `charged_read`, which the vertex-pair
    /// passes take, and `vtxfac::read_vertex_on_face`) refuses such a tie
    /// as it stands, never read one order down (`sectors::charge_tie`).
    /// A side handed to a cone
    /// (`sectors::given_side_read`) descends the tie by its jet, and
    /// refuses where the descent reads no side: its bend or the face's
    /// not certified (a bisector of a spline face), its parting from
    /// the face within the zero band (an osculating bound) or not decided
    /// off it, or its jet in the gap or within the slack
    /// (`bound_side::ReadFault::Charge`). The charge decided negative
    /// refuses here too; only rounding reaches it.
    /// The **definite** half of a two-tolerance pair on the predicate;
    /// an in-band charge escalates as [`BooleanError::Escalated`] on the
    /// same predicate instead.
    ///
    /// A refusal, never a guess: the slope's sign is one the band
    /// cannot resolve, and a side read from it would be a guess at the
    /// topology. The user's way through is the decision's lever
    /// ([`refusal_routes::PIERCE_CURVATURE`], shared with the in-band
    /// arm, [`BooleanDecision::PierceCurvature`]).
    ///
    /// A limit: the held pierce's second-order side not built (row 2).
    CurvedSectorSideUnsupported {
        /// The charge's decided verdict at the sector's arm.
        verdict: geom_brep::recourse::Refused,
    },
    /// **An edge of `operand` ends on a rim its face and `face` both end
    /// on, glued a smooth junction, and the end's touch with `face`'s
    /// carrier is not read**: the carrier and the surface have no lane
    /// that factors the end's root (`geom_brep::curve_face::end_root`),
    /// no window past it holds the root's order against the rest of the
    /// span or the edge's side of the rim over it, or the edge is closed.
    /// The parts meet there by construction; what a move can do is the
    /// gap's sentence.
    ///
    /// A limit: the end's lane not built (row 2).
    JunctionEndUnread {
        /// The operand whose edge ends on the rim.
        operand: Operand,
        /// The other operand's face the rim bounds.
        face: FaceKey,
        /// The edge.
        edge: EdgeKey,
        /// What is not read there.
        gap: JunctionEndGap,
    },
    /// A sweep event definitely lands on a face away from its boundary, a
    /// vertex sits ON a curved surface, or an edge cannot be cleared
    /// against a face, and no PIERCE door takes it. The face can be flat:
    /// an edge too far from the point its plane stores is not read against
    /// it (`geom_brep::AnalyticRung3Refusal::PastReach`), and a trim is
    /// unread beside a flat face's boundary too ([`TrimUnread`]). The
    /// curved door takes a LINE, a CIRCLE or an
    /// ELLIPSE carrier definitely crossing a cylinder wall, a sphere, a
    /// torus or a cone (away from its apex: [`Self::CrossingAtConeApex`]),
    /// whose
    /// crossing parameters come from the certified root lanes (the line
    /// quadratics and quartic, and `geom_brep::curve_face::circle_roots`' doors) and
    /// whose landing point the face's region
    /// places. What this variant reports is the rest: a tangency (not a
    /// crossing at any order the lanes see), a line parallel to a cone's
    /// generator, an edge or a conic lying on the face's carrier beside a
    /// face not read distinct from it, a root the band cannot place, or a
    /// trim the chart door declines to express (the M5 envelope's
    /// frontier; the C5 table routes the SECTIONS, this is the crossing
    /// layer). The
    /// **definite** half of a two-tolerance pair: the very same
    /// pose one band-width away escalates as [`BooleanError::Escalated`]
    /// on the crossing reading's rung instead (the pair's root decision,
    /// or [`Coincide::ArcOnCoveredFace`] on a covered arc), and both
    /// halves end on
    /// the coincidence's levers: the declared-cover rung takes a
    /// declaration of the edge's face against the curved one, and this
    /// definite half names no tolerance.
    ///
    /// A limit: a pierce the door takes not built (row 2).
    CurvedPierceUnsupported {
        /// The operand whose edge met the face.
        operand: Operand,
        /// The face, flat or curved (in the other operand).
        face: FaceKey,
        /// The edge.
        edge: EdgeKey,
        /// The band the clearance margins were classified against.
        band: Band,
        /// Where the pierce is read and its side of the face's boundary is
        /// not, on a flat face or a curved one, what is not read there.
        trim: Option<TrimUnread>,
    },
    /// An edge of the other operand crosses `face` of `operand` at a
    /// place a search found, and the storing door did not store it
    /// ([`geom_brep::curve_face::StoresCrossing`], DUAL-DESIGN DL5.2), as
    /// `why` says. From a spline span's reading: the candidate has no
    /// foot on a chart, this scalar's side of the door is not built for
    /// the door that proposed it
    /// ([`geom_brep::curve_face::StoreRefusal::NotBuilt`]: a line against
    /// a spline face at a dual), or the residual's slope is zero there
    /// at a dual (`FlatSlope`); a candidate read off the face is
    /// [`BooleanError::SplineCrossingUnsettled`] there instead. From the
    /// curved lane's conic spans: any of those, a candidate read off the
    /// face included. From an edge's meeting with a spline face's boundary:
    /// the two curves are parallel there, at a dual (`FlatSlope`). A
    /// refusal read in the band escalates instead.
    ///
    /// A limit: a crossing the door takes not stored (row 2).
    CrossingNotStored {
        /// The operand whose face is crossed.
        operand: Operand,
        /// The face.
        face: FaceKey,
        /// The door's refusal.
        why: geom_brep::curve_face::StoreRefusal,
    },
    /// An edge of `operand` meets a curved face of the other in band:
    /// a root door's decision falls in band (a classifying sign in the
    /// gap, or a root finder's touch) for a span the face may hold, or
    /// the curve-pair reading of the edge against the face's boundary
    /// does ([`BooleanDecision::CurveMeeting`] on the face's carrier,
    /// [`BooleanDecision::BoundaryMeeting`] off it). Its story is
    /// that question's.
    ///
    /// Ranked by its margin (row 1(b), in band).
    CurvedPierceEscalated {
        /// The operand whose edge met the curved face.
        operand: Operand,
        /// The curved face (in the other operand).
        face: FaceKey,
        /// The edge.
        edge: EdgeKey,
        /// The question the pair was read on, and the reading.
        asked: AskedReading,
    },
    /// An edge of `operand` meets a cone face of the other operand within
    /// the band of the cone's APEX, and the root doors cannot place its
    /// roots there: where the cone has no tangent plane and its quadric
    /// form's gradient vanishes, a carrier through the apex has its
    /// double root at the apex, placed on the face's apex vertex (the
    /// vertex pair reads it), but one whose roots spread along it past
    /// the band, or into the band's gap, has neither that incidence nor a
    /// crossing the band places (`Unsettled::AtApex`), so the crossing
    /// layer refuses rather than answer. The definite half: an in-band
    /// apex distance refuses the same way, with no tolerance named.
    ///
    /// In band, as every reading within the band of a cone's apex stands
    /// ([`geom_core::ladder::Refusal::of_apex`]).
    CrossingAtConeApex {
        /// The operand whose edge met the cone face.
        operand: Operand,
        /// The cone face (in the other operand).
        face: FaceKey,
        /// The edge.
        edge: EdgeKey,
        /// The band the apex distance was classified against.
        band: Band,
    },
    /// A vertex of the other operand pierces a cone face of `operand`
    /// within the band of the cone's APEX. The face has no tangent plane
    /// there, so the pierce has no datum to read the vertex's sectors
    /// against. The definite half: an in-band distance off the axis
    /// refuses the same way, with no tolerance named.
    ///
    /// In band, as every reading within the band of a cone's apex stands
    /// ([`geom_core::ladder::Refusal::of_apex`]).
    NormalAtConeApex {
        /// The operand the cone face belongs to.
        operand: Operand,
        /// The cone face.
        face: FaceKey,
        /// The band the distance off the axis was classified against.
        band: Band,
    },
    /// A vertex the boolean classifies is the apex of a cone face of
    /// `operand` and pairs with a vertex of the other operand, and a
    /// reading of the pair has no arm for a fan of the cone's rulings.
    /// The vertex–vertex lane reads a fan's side, membership and meeting
    /// against a plane or another fan (`boolean::fan`); what refuses here
    /// is a reader still built on a sector's plane
    /// (`boolean::sectors::BoolSector::plane`: the reclassification of a
    /// crossing record that a fan bounds), a fan's bound the edge rules
    /// leave `On` the partner's face (`boolean::recl::recl_edges`), and a
    /// whole-turn cone vertex whose partner is anything but the fans of one
    /// cone, on one nappe (`boolean::fan::nappe_classes`)
    /// (`work/splitdoor/a-cone-with-its-apex-against-its-copy-refuses-normal-at-cone-apex.md`).
    ///
    /// A limit: a fan reading not built (row 2).
    VertexPairAtConeApex {
        /// The operand the cone face belongs to.
        operand: Operand,
        /// The cone face.
        face: FaceKey,
    },
    /// A vertex the boolean classifies, a corner of a cone face of
    /// `operand`, lies within the band of the cone's axis: definitely
    /// off its apex, where the tangent plane is read ill-conditioned, or
    /// neither off it nor at it decided.
    ///
    /// In band, as every reading within the band of a cone's apex stands
    /// ([`geom_core::ladder::Refusal::of_apex`]).
    VertexNearConeAxis {
        /// The operand the cone face belongs to.
        operand: Operand,
        /// The cone face.
        face: FaceKey,
        /// The band the distance off the axis was classified against.
        band: Band,
    },
    /// A vertex of `operand` at the apex of its cone face pierces a planar
    /// face of the other operand, and the section table's reading of that
    /// plane against the cone disagrees with the walk, which read the
    /// plane crossing one of the face's sub-sectors at the apex: the
    /// split's refusal of the same reading
    /// ([`crate::SplitReduceError::ApexSection`]).
    ///
    /// The vertex-on-face climb reads it (`vtxfac::pierce_apex_germ`), so
    /// it stands by its reading ([`crate::ApexSectionReading::refusal`]):
    /// the table and the walk disagreeing on one apex is a kernel fault,
    /// and the table's own refusal stands as that refusal does.
    ApexSection {
        /// The operand the cone face belongs to.
        operand: Operand,
        /// The cone face.
        face: FaceKey,
        /// How the table disagrees.
        reading: crate::ApexSectionReading,
    },
    /// A vertex the sector walk reads, or a point the pierce pass reads a
    /// pierced face's normal at, sits within the band of a crease or an
    /// irregular point of a spline face of `operand`: a line its
    /// chart's normal is not continuous across (an interior knot run of
    /// multiplicity at least the degree, a closed chart's seam its two
    /// ends' normals are not decided one at), where the face has a normal on
    /// each side and the sector's side of the line is not read, or a point
    /// where `S_u × S_v` vanishes (a pole), where it has none. A vertex decided on the line or point and one
    /// whose distance from it the band cannot decide refuse alike: the
    /// arm has no escalating half, and the variant names no tolerance.
    ///
    /// No operand the boolean builds today reaches it: a crossing on a
    /// spline edge's own crease refuses first, at the crossing rung, and
    /// an at-rest body carries no pole. `sectors`' `spline_refusal_rows`
    /// pins the mapping on the shared walk's fixture, and `vtxfac`'s
    /// spline pierce rows on the pierce's.
    ///
    /// As its reading stands ([`geom_core::ladder::Refusal::of_crease`]): ranked by its margin in
    /// band, a limit decided zero.
    NormalAtSplineCrease {
        /// The operand the spline face belongs to.
        operand: Operand,
        /// The spline face.
        face: FaceKey,
        /// The band the reading was classified against.
        band: Band,
        /// The vertex's distance from the crease, as decided: zero, or in
        /// band; or, in band, the turn of the normal across it, over the
        /// reach.
        reading: geom_brep::CreaseReading,
    },
    /// A pierce of a spline face of `operand` read no bound on how
    /// sharply the face bends round the pierce point: the chart's
    /// certified arm ([`geom_brep::NurbsLane::chart_arm`]) refused, for
    /// the reason `cause` names. The side each sector bound reads is
    /// charged for the face's bend over that arm, so with no arm no side
    /// is read. A patch bound that refuses a whole integral chart with a
    /// C⁰ crease anywhere refuses here too, however far the crease lies
    /// (`work/encl/the-patch-bound-refuses-an-integral-chart-with-a-crease-anywhere`).
    ///
    /// A limit: the chart's certified arm unread, a precision limit of
    /// the chart (row 1(b)).
    PierceLeverUnread {
        /// The operand the spline face belongs to.
        operand: Operand,
        /// The spline face.
        face: FaceKey,
        /// Why no arm was read.
        cause: geom_brep::ChartArmRefusal,
    },
    /// A lane met an edge whose carrier is a spiric or a spline, and has
    /// no row for either kind; `site` names the lane. At a crossing lane
    /// the edge's endpoints' sides neither find its crossings (it can
    /// cross a face and come back between same-side ends) nor place them
    /// (a parameter interpolated between them is not a point on the
    /// face), and the face is the first of the other operand's whose box
    /// the edge's box meets (a spline's box is the whole space). At the
    /// join, the face is the one of `operand` the germ or the ring runs
    /// on.
    ///
    /// A limit: a lane's row for the carrier not built (row 2).
    EdgeCarrierUnsupported {
        /// The operand whose edge it is.
        operand: Operand,
        /// The edge: the operand's own, its split pieces' root.
        edge: EdgeKey,
        /// The face the lane read it against, as the lane holds it.
        face: FaceKey,
        /// The operand whose face it is: the other at a crossing lane,
        /// `operand` itself at the join.
        face_of: Operand,
        /// The lane.
        site: EdgeCarrierSite,
    },
    /// An edge of `operand` meets a face of `face_of` where a spline arm
    /// of the curve × face table cannot count its crossings (`why`): the
    /// ring composite for a spline edge against an analytic face
    /// ([`geom_brep::curve_face::cross()`]), or the
    /// spline-face arm for any edge against a spline face
    /// ([`geom_brep::NurbsLane::chart_meetings`]). The edge comes
    /// within the zero band of the face's carrier without a crossing the
    /// arm can tell apart (it touches it, runs along it, or crosses it
    /// more than once within the band), a piece at the arm's floor is not
    /// read past the band, it meets the face within the band of a crease
    /// of the spline, where the spline has no tangent, or a crossing it
    /// located cannot be placed to the band. The definite half: a
    /// decision the arm needs that falls in the band's gap escalates as
    /// [`Self::Escalated`] instead.
    ///
    /// As the root finder states its frontier (`geom_brep::roots::Unsettled::refusal`).
    SplineCrossingUnsettled {
        /// The operand whose edge it is.
        operand: Operand,
        /// The edge: the operand's own, its split pieces' root.
        edge: EdgeKey,
        /// The face it was read against.
        face: FaceKey,
        /// The operand whose face it is.
        face_of: Operand,
        /// What the arm could not settle.
        why: geom_brep::roots::Unsettled,
    },
    /// The both-edges-split point lane needs a carrier with a point
    /// parameter ([`geom::Curve3::param_near`]) and got a spline, which
    /// has none. It is the split lane's own precondition, narrower than
    /// a crossing lane's ([`Self::EdgeCarrierUnsupported`]), which is why
    /// it is its own variant: one doc and one message covering both
    /// could name neither.
    ///
    /// A limit: a point parameter on a spline not built (row 2).
    PointSplitCarrierUnsupported {
        /// The offending operand and edge.
        operand: Operand,
        /// The edge: the operand's own, its split pieces' root.
        edge: EdgeKey,
    },
    /// **Two edges along one germ whose identity no rule decides.**
    /// Where both operands' edges leave a vertex pair along the germ and
    /// the reduction paired their far ends, the join reads them as one
    /// segment for lines and circles, which meet a line or circle tangent
    /// to them at the site nowhere else, for two sections of one plane and
    /// one cylinder or cone, the faces either side of each edge on
    /// carriers the glue door verified one with the other's, and for two
    /// curves that read as one from end to end (`sectors::one_run`). Any
    /// other conic or spline can meet such a partner again, so the paired
    /// ends do not make the two edges one, and nothing here says that
    /// they are (`closed` false). And a closed edge along the germ, whose
    /// far end is the site itself, where nothing reads whether its
    /// carrier lies on the partner's faces around the site
    /// (`sectors::closed_reach`, `closed` true: a spline carrier the
    /// composite door does not read clear or crossing, a carrier a spline
    /// face's arm does not read meeting it at isolated points only, a fat
    /// torus whose samples cannot certify a conic on it).
    ///
    /// A limit: a rule for the identity not built (row 2).
    GermEdgeCarrierUnsupported {
        /// The operand whose edge is not read: for two edges, the first,
        /// A before B, that is neither a line nor a circle; for a
        /// closed edge, its own.
        operand: Operand,
        /// The edge: the operand's own, its split pieces' root.
        edge: EdgeKey,
        /// Whether the edge is one closed edge leaving the site along the
        /// germ, rather than one of two edges running together.
        closed: bool,
    },
    /// **Point-in-face on a loop no walk expresses at the point.** The
    /// in-plane walk reads each edge on its own carrier — a line as its
    /// chord, a circle or ellipse arc on its conic, a spiric or spline
    /// arc piece by piece. A point that a spiric's or spline's pieces
    /// ran out of depth or budget before placing is refused here rather
    /// than guessed.
    ///
    /// A limit: a walk that expresses the loop not built (row 2).
    ArcLoopContainmentUnsupported {
        /// The operand whose face carries the loop.
        operand: Operand,
        /// The loop, and the edge whose reading ran out.
        cause: crate::Uncrossable,
    },
    /// **A point-in-face read of an operand face refused.** The
    /// reduction and the sphere extent scan ask which side of an
    /// operand face's boundary a point lies on, and the face door
    /// ([`contfp`], or a curved face's chart read) refused; its
    /// refusal is carried whole. A sliver margin is
    /// [`BooleanError::Escalated`] and an edge the walk cannot cross is
    /// [`BooleanError::ArcLoopContainmentUnsupported`], not this.
    ///
    /// As the face door states it (`ContainError::refusal`).
    PointInFaceRefused {
        /// The operand whose face was read.
        operand: Operand,
        /// The face.
        face: FaceKey,
        /// The face door's refusal.
        refusal: ContainError,
    },
    /// An operand holds material wound negative: a solid whose signed
    /// volume tier 3's check 7 decides definitely negative
    /// ([`ValidationError::NegativeVolume`]), or a shell check 10 finds
    /// bounding a region of winding −1 inside a solid whose total is
    /// positive ([`ValidationError::ShellWinding`]), or a solid check 7
    /// passed in band that a ray reads inside-out
    /// ([`ValidationError::SliverInsideOut`]). Its faces bound the
    /// complement of the region they enclose. A finished body holds none
    /// of the first two at a certifying scalar. The third the door reads
    /// up front on each sliver the at-rest gate passed, where one point
    /// outside the solid's faces' reach boxes decides, and wherever a
    /// witness read of the operand meets its side at infinity inside its
    /// material. In each case it refuses rather than answering for the
    /// complement.
    ///
    /// An abort: an invalid input (row 1(a)), an operand the Boolean does not serve.
    InsideOutOperand {
        /// The offending operand.
        operand: Operand,
        /// The validator's findings, each naming its solid (and, for a
        /// shell, the shell).
        errors: Vec<ValidationError>,
    },
    /// F7: two adjacent faces of one operand are structurally or
    /// declaredly coplanar — the operand is not maximal-faced; run
    /// `merge_coplanar_faces` explicitly first.
    ///
    /// An abort: an invalid input (row 1(a)), an operand the Boolean does not serve.
    NonMaximalFaces {
        /// The offending operand.
        operand: Operand,
        /// The shared edge whose two faces coincide.
        edge: EdgeKey,
    },
    /// F7: two neighbouring faces of one operand lie on one plane or
    /// nearly, at an offset in band. The maximal-faces gate compares
    /// faces of ONE operand, which no face-pair declaration names, so
    /// the refusal ends in the gate's own lever
    /// ([`refusal_routes::NEIGHBOUR_OFFSET`]) and offers no declaration.
    ///
    /// Ranked by its margin (row 1(b), in band): the offset.
    CoplanarNeighbours {
        /// The operand both faces belong to.
        operand: Operand,
        /// The two faces.
        faces: [FaceKey; 2],
        /// The offset the plane ladder's offset rung could not decide.
        offset: Indeterminate,
    },
    /// A vertex sector's bounding chord has **no finite length**: its
    /// components overflow the norm (past ~1e154), or one of them is
    /// not a number. Distinct from [`BooleanError::Escalated`] on
    /// purpose: nothing about this is a band question, so no tolerance
    /// reaches it; the lever is the parts' scale.
    ///
    /// A limit: a precision limit the parts' scale cures (row 1(b)). The
    /// one cause is the format's scale: a chord, or a curved bound's
    /// extent or departure, past the norm's reach. A curved bound's
    /// direction never normalizes a stalled derivative: every certified
    /// carrier's speed floor is decided positive before the edge is
    /// minted (`geom_brep::certify`'s check 2, which refuses a spline's
    /// as `CertifyError::SpanMeterCollapsed`), and the floor bounds the
    /// derivative at the edge's ends.
    NonFiniteSectorChord {
        /// The vertex being classified.
        vertex: VertexKey,
        /// The sector's face.
        face: FaceKey,
    },
    /// A vertex sector's bounding chord has a length that **underflowed
    /// out of the format**: its components are too small for the norm
    /// to hold (below ~1e-162 at `f64`), so it measures exactly zero
    /// while still naming a direction. Distinct from
    /// [`BooleanError::Escalated`] on purpose: nothing about this is a
    /// band question, so no tolerance reaches it; the lever is the parts'
    /// scale.
    ///
    /// A limit: a precision limit the parts' scale cures (row 1(b)).
    UnderflowedSectorChord {
        /// The vertex being classified.
        vertex: VertexKey,
        /// The sector's face.
        face: FaceKey,
    },
    /// A reduction/classification predicate escalated (in-band margin):
    /// the operand pair is ill-conditioned at this ε — a genuine sliver
    /// (F6). Never a snap, never a guess.
    ///
    /// Ranked by its margin (row 1(b), in band).
    ///
    /// It holds the question, which the refusal's ending follows from, and
    /// the reading, paired by the maps of [`AskedReading`] alone.
    Escalated(AskedReading),
    /// A surface datum two faces are compared on is not finite (NaN or
    /// ±∞): poisoned input, which no declaration and no move of the
    /// parts reads. Both faces are operand faces, stored and read at
    /// rest, so the refusal is the kernel's or the file's the operand
    /// came from, as tier 3's [`ValidationError::PoisonedSurfaceDatum`]
    /// reads the same datum.
    ///
    /// An abort: a poisoned datum no lever cures, an invalid input from the operand's file (row
    /// 1(a)), or, at a scalar whose at-rest gate refuses it, a kernel fault (row 4).
    PoisonedCarrierDatum {
        /// The face pair compared, each face with its operand: a face of
        /// each, or two neighbours of one at the maximal-faces gate.
        pair: [(Operand, FaceKey); 2],
        /// Which datum the comparison could not read.
        datum: PoisonedDatum,
        /// The datum's predicate, with its poisoned margin.
        diag: Indeterminate,
    },
    /// A tangency the glue door reads in its lane that this op's
    /// classification cannot act on: a locus whose span bound the jet
    /// certificate's finest schedule leaves past the band, or a shared
    /// rim whose stations disagree on a material verdict or with a spline
    /// face the routing reads no wedge of. Refused at the door rather than carried into stages
    /// that would ignore it, so the gap is typed, not silent. A pair with
    /// no witness locus, or a rim whose junction the routing places outside
    /// what the zip builds, is not glued at all.
    ///
    /// A limit: an arm that acts on the tangency not built (row 2).
    TangencyUnsupported,
    /// **A shared rim whose carrier pair has no tangent-locus arm.**
    ///
    /// The rim routing reads the two faces' outward normals opposed
    /// across the rim (wedge 0 or 2π). Building that junction needs the
    /// tangent locus of the pair's two surface kinds. Nothing raises it
    /// today: the glue door leaves such a rim unglued
    /// ([`TangencyFailure::Unrouted`]), and the per-op routing that would
    /// refuse with it is
    /// `work/contacthold/a-touch-only-rim-with-no-derivable-locus-refuses-every-op-as-a-cusp.md`.
    ///
    /// A limit: a tangent-locus arm not built (row 2).
    RimCuspArmUnbuilt {
        /// The glued face pair that carries the rim, as a `Tangent`
        /// contact.
        pair: crate::contact::ContactPair,
        /// Which end of the wedge range the two faces' material
        /// subtends at the rim — the routing's own verdict, taken on the
        /// geometry.
        wedge: geom_brep::WedgeEnd,
    },
    /// **A shared rim two faces leave on one side, where one runs into
    /// the other beside it** (the glue door, [`verify_distinct`]). Both
    /// faces end on one circle, their outward normals aligned all round
    /// (the routing's seam) and both leaving it on the same side (a
    /// nested touch), and their relative curvature across the rim reads
    /// definitely positive at one station and definitely negative at
    /// another: the sheets cross beside the rim, from where the bend
    /// passes through zero, so the two operands' materials overlap there.
    /// A decided pose, which no tolerance makes one contact; building it
    /// needs the overlap arm, the branches of the section that leave the
    /// rim where the bend changes sign, which is not built.
    ///
    /// A limit: the overlap arm at a nested rim not built (row 2).
    RimOverlapArmUnbuilt {
        /// The two faces, A's first, each with its carrier's kind.
        faces: [(FaceKey, geom::SurfaceKind); 2],
    },
    /// **A pierce point that a curved face of the piercing operand may
    /// hold, where the Boolean cannot build a vertex**
    /// (`vtxfac::faces_holding_pierce`). An operand whose solids touch,
    /// one's edge lying in another's face, pierces the other operand's
    /// face where that face crosses its own, and the section of the two
    /// passes the point. The face holding the point takes a vertex
    /// there. Here the curved face's trim could not say whether it holds
    /// the point (a ringed wall, a spline face, an outline the chart door
    /// does not read), so nothing is guessed; or the two faces make a
    /// pose no row reaches (`placed` below). Refused
    /// before anything is built.
    ///
    /// A limit: a vertex at the pierce not built (row 2).
    HeldPierceUnbuilt {
        /// The piercing operand, whose face holds the point.
        operand: Operand,
        /// The face that holds the point.
        face: FaceKey,
        /// The other operand's face the point pierces.
        pierced: FaceKey,
        /// The holding face's surface kind.
        kind: geom::SurfaceKind,
        /// The pierced face's surface kind.
        pierced_kind: geom::SurfaceKind,
        /// Whether the holding face's trim placed the point inside it:
        /// `false` where it could not read its trim there; `true` where
        /// it did, in a pose no row reaches: both faces curved, a spline
        /// pierced face, a held face with no normal at the point, or two
        /// pierces of the operand holding one point in the face.
        placed: bool,
    },
    /// A boolean's input (a record it carries) references an entity that
    /// does not resolve in its operand (stale/foreign key, or a
    /// non-planar given face) — a caller bug, refused before any
    /// classification runs (M4 PR 5).
    ///
    /// An abort: an invalid input (row 1(a)), a caller's key that does not resolve.
    InvalidInput {
        /// The operand whose key failed.
        operand: Operand,
        /// What was wrong.
        what: &'static str,
    },
    /// The 15.11 consecutive-pairing invariant failed: two of the
    /// lead's consecutive crossing-record pairs cross in a solid's walk
    /// order, or a run's codes disagree at its two ends — readings no two simple
    /// links round one point give (F12's guarded refusal — see
    /// `insert`).
    ///
    /// An abort: an invariant failed, a kernel fault (row 4).
    PairingMismatch {
        /// The A-side vertex of the neighborhood.
        a_vertex: VertexKey,
        /// The B-side vertex.
        b_vertex: VertexKey,
    },
    /// Two vertex-vertex coincidences that share a vertex both cross
    /// there, in a way the insertion cannot place: an operand holds
    /// several vertices at one point (its own contact's) and the other
    /// operand's vertex there crosses into more than one of their
    /// neighborhoods, and no choice of the pairs' starts leaves every
    /// run in the shared vertex's orbit clear of the other pairs' cuts
    /// (`insert::reconcile_shared`): [`SharedStarts::NoneClear`]. That
    /// needs a pair's curve with other curves on both of its sides:
    /// three nested cones of one operand at an apex, or a shell beside a
    /// separate piece. No known pose reaches it. Or more crossing pairs
    /// share the vertex than the choice reads (`insert::CHOICE_PAIRS`):
    /// [`SharedStarts::TooMany`], which no known pose reaches either. A dangling null edge whose segment holds
    /// another's whole builds: the inner hangs at its tip, and of two
    /// with one segment the Out one holds (`insert::holds_whole`).
    /// Emitted by the insertion only.
    ///
    /// A limit: an insertion not built (row 2).
    SharedVertexCrossings {
        /// The operand whose vertex both pairs share.
        operand: Operand,
        /// That vertex: a key of the operand's working copy, which the
        /// sweep may have minted on one of its edges.
        vertex: VertexKey,
        /// Two of the other operand's vertices at its point that it
        /// crosses into: the partner of the pair whose plan the refusal
        /// read first, and the partner of the pair whose cut blocks it
        /// under the kept starts. Under [`SharedStarts::TooMany`] no
        /// choice was read, and both are the first. Keys of the other
        /// operand's working copy, as `vertex` is.
        partners: [VertexKey; 2],
        /// Why no choice of starts was taken.
        why: SharedStarts,
    },
    /// The operands meet along a ray where one or both hold coincident
    /// edges, pieces of that operand touching along it (a contact line),
    /// and more than one pair of the two operands' edges on the ray
    /// crosses: two or more edge-edge germs along one ray of one vertex
    /// pair (`recl::recl_edges`), whose sections along the line the
    /// insertion does not yet place apart. The operation applied to the
    /// pieces before they are joined meets no contact line there.
    ///
    /// A limit: an insertion not built (row 2).
    CrossingsAlongAContactLine {
        /// A's vertex on the line: a key of A's working copy.
        a_vertex: VertexKey,
        /// B's vertex there: a key of B's working copy.
        b_vertex: VertexKey,
    },
    /// Two vertices of the two operands share a line their edges run
    /// along, and where one operand's face leaves that line is not read
    /// against the other's faces holding it (`recl::resolve_edge_edge`,
    /// through the other's line cone): `why` says what stopped it.
    ///
    /// A limit where the bound runs along the line ([`LineUnread::Along`], row 2) or the
    /// other's faces give no reference to read by ([`LineUnread::NoReference`], row 2); in
    /// band otherwise (row 1(b)), a reading within the input tolerance.
    LineMaterialUnread {
        /// A's vertex on the line: a key of A's working copy.
        a_vertex: VertexKey,
        /// B's vertex there: a key of B's working copy.
        b_vertex: VertexKey,
        /// What stopped the reading.
        why: LineUnread,
    },
    /// Cones of one operand that touch along a ray lying in the other's
    /// face: the pierces of that face at one point read germs along one
    /// direction in a way the ring cannot order (`vtxfac::germ_order`):
    /// three or more of them, or a ray the join cannot wind round.
    ///
    /// A limit: an order the ring reads not built (row 2).
    PinchRaysInAFace {
        /// The operand whose cones touch.
        operand: Operand,
        /// The pierced face, a key of the other operand's working copy.
        face: FaceKey,
    },
    /// A vertex of `operand` is read by two sector passes where the
    /// first read cannot be taken with the second: it pierces two faces
    /// of the other solid, or pierces one and coincides with a vertex of
    /// it while crossing the face, or while that vertex's link does not
    /// lie on one side of the face. That other solid holds its own
    /// contact at the vertex's point: two of its faces meet there in
    /// their interiors, or a vertex of it rests on one of its faces. A
    /// vertex-on-face pass hangs struts at a vertex that crosses the
    /// face, so a later pass would read an orbit an earlier one wrote
    /// (`vtxfac::pierced_and_paired`, `vtxfac::partner_side`). Two faces
    /// an area record of the other solid's carries in are one wall, which
    /// a vertex crossing it is read against once (`vtxfac::Wall`); this
    /// is the refusal where no record declares them, or where the vertex
    /// touches the wall outside a cut by it, pairs on it, or reads the two
    /// faces other than as each other's mirror. A partner
    /// along the face where its side is not read is
    /// [`BooleanError::PartnerAlongFace`]. Neither piece of the other
    /// solid touches itself there alone, so the operation applied to
    /// each piece, with the results then combined, meets one read at the
    /// vertex.
    ///
    /// Or, touching a face beside a partner, or in pairs alone beside
    /// more than one, an edge of the vertex reads in band of the other
    /// solid's cone gathered at the point (`vtxfac::cone_classes`):
    /// within the input tolerance of one of its faces' planes or rays
    /// there, so the cone holds no class for it, and the vertex's edges
    /// are classed together or not at all (`in_band` names the edge).
    ///
    /// In band where an edge reads in band of the cone (`in_band`, row 1(b)); a limit otherwise
    /// (row 2).
    VertexReadTwice {
        /// The operand whose vertex is read twice.
        operand: Operand,
        /// That vertex: a key of the operand's working copy, which the
        /// sweep may have minted on one of its edges.
        vertex: VertexKey,
        /// Its first pierce, then its next read: a second pierce, or a
        /// pair; in pairs alone, its first two partners.
        reads: [SectorRead; 2],
        /// The vertex's edge the gathered cone read in band, and why,
        /// where that is what refuses; `None` where the two reads
        /// themselves are.
        in_band: Option<EdgeInBand>,
    },
    /// A vertex of `operand` touches `face` of the other solid and pairs
    /// with `partner`, a vertex of it whose link runs along that face,
    /// where the side of the face the partner's solid lies on is not
    /// read (`vtxfac::partner_side`): `along` says how the two meet.
    /// Lifted off the face, the partner reads strictly one side.
    ///
    /// A limit: a reading of the side not built (row 2).
    PartnerAlongFace {
        /// The operand whose vertex touches the face.
        operand: Operand,
        /// That vertex: a key of the operand's working copy.
        vertex: VertexKey,
        /// The face it touches.
        face: FaceKey,
        /// The other solid's vertex it pairs with.
        partner: VertexKey,
        /// How the partner meets the face.
        along: AlongFace,
    },
    /// **The result would touch itself over an area**: one shell of it
    /// holds both faces of a face–face record `operand` carried in,
    /// pieces of it that rested on each other and that the operation
    /// joined into one solid elsewhere, so the two faces lie on each
    /// other inside one shell (`crates/topo/README.md`, the conventions:
    /// until the census and tier 3′ read an area self-touch inside one
    /// shell, an operator whose result holds one refuses, naming the
    /// pair). Or one solid of it holds two faces, of two solids of
    /// `operand`, that the op found resting on each other with no record
    /// to say so. Raised where the result is sorted into solids.
    ///
    /// A limit: a reading of an area self-touch inside one solid, not built (row 2).
    TouchesItself {
        /// The operand whose pieces rest on each other.
        operand: Operand,
        /// The record that says so, its index in that operand's records;
        /// `None` where the operand holds none.
        record: Option<u32>,
        /// The two faces, keys of that operand.
        faces: [FaceKey; 2],
    },
    /// **Two solids of `operand` overlap where the answer holds each of
    /// them**: the operation acts on an assembly piece by piece
    /// (`docs/DESIGN.md`, `[operations.operators]`), so material of the
    /// other operand inside both belongs to the result twice, once with
    /// each piece, and one run keeps it once. So one run is not begun where
    /// two solids of a cut's target, or of either operand of a meet, overlap
    /// within the other operand's reach
    /// (`crates/topo/README.md`, `[topo.one-run]`). A union that made the two one
    /// solid would decide away the overlap that the assembly states, and is
    /// refused once it has run.
    ///
    /// A limit: a cut or a meet of overlapping pieces as one, not built
    /// (row 2). Where the two could not be told apart, `unread`'s own.
    SolidsOverlap {
        /// The operand whose solids overlap.
        operand: Operand,
        /// Two of them.
        solids: [crate::SolidKey; 2],
        /// Where whether they overlap is not decided, the refusal of its last
        /// reading, their own meet's: the first of the two is its operand A.
        unread: Option<Box<BooleanError>>,
    },
    /// **The result may touch itself over an area**: one solid of it holds
    /// two faces, of two solids of `operand`, that no record names,
    /// and whether they rest on each other was not read.
    /// [`Self::TouchesItself`] where they were read to.
    ///
    /// Classed as the reading's refusal is.
    JoinedRestUnread {
        /// The operand whose pieces the operation joins.
        operand: Operand,
        /// The two faces, keys of that operand.
        faces: [FaceKey; 2],
        /// What did not read.
        why: RestUnread,
    },
    /// **The operation makes one solid of two solids of `operand` and nothing
    /// says how they meet** (`docs/DESIGN.md`, `[topology.tiers]`): the
    /// operand's census found them to touch where no record states it, or could
    /// not read them apart, and nothing parts `faces` in the result. Two that
    /// stand within the band of each other refuse too, since that cannot be
    /// told from a touch.
    ///
    /// A limit where the finding is definite: a Boolean records no touch
    /// between two solids of one operand. Else the finding's own standing.
    JoinedTouchUnsettled {
        /// The operand whose solids the operation joins.
        operand: Operand,
        /// The two, keys of that operand.
        solids: [crate::SolidKey; 2],
        /// A face of each, keys of that operand.
        faces: [FaceKey; 2],
        /// What the operand's census left open between them.
        finding: Box<crate::ValidationError>,
    },
    /// **A cut's tool holds a meeting between two of its solids that
    /// its record does not say is an area**: the cut reads its tool as
    /// material, its solids fused on the face–face records between them
    /// (`crates/topo/README.md`, `[topo.cut-material]`), and a
    /// record of two planar faces is an area, one plane with the
    /// materials on its two sides. A record of curved faces may be an
    /// area or a tangency along a line, which the record does not tell
    /// apart, and a record of lower cells is no area; neither is taken
    /// as a glue the record never stated, and neither is decided again.
    /// Raised at the cut's door, before any pass writes.
    ///
    /// A limit: a cut by a tool whose pieces meet other than over a
    /// planar area, not built (row 2).
    ToolSeatUnread {
        /// The record's index in `B`'s records.
        record: u32,
        /// The record's two cells, keys of `B`.
        cells: [Cell; 2],
    },
    /// **A cut's tool's fuse refused**: the cut reads `B`, its solids
    /// resting on each other or overlapping, as their material, and the
    /// union of those solids refused, or what a face of that union holds of
    /// `B`'s faces could not be read (`crates/topo/README.md`,
    /// `[topo.cut-material]`).
    ///
    /// Classed as the union's refusal is; a holding unread is a limit.
    ToolFuseRefused {
        /// Why.
        why: Box<ToolFuseRefusal>,
    },
    /// The result would hold a non-manifold vertex: both operands hold
    /// several vertices at one point, and A's crosses into two of B's
    /// (two crossing pairs share both their vertices). Each solid's
    /// pinch line runs into the point, one from below with its pieces'
    /// corners at the far end, so its two coincident edges pair each
    /// piece's own faces, while the corners the union leaves empty at
    /// the point are each bounded by a face of both pieces: every
    /// such edge ends at one vertex whose orbit passes the line twice.
    /// That shared-entity wedge fan is unrepresentable
    /// (`docs/DESIGN.md`, D1 tier 3′, "Representability boundary"), so
    /// this refusal is permanent at any tolerance
    /// (`insert::reconcile_shared`).
    ///
    /// An abort: a result the kernel's model never represents, manifold only (row 1(a)).
    NonManifoldResult {
        /// A's vertex at the point.
        a_vertex: VertexKey,
        /// Two of B's vertices there that it crosses into.
        b_vertices: [VertexKey; 2],
    },
    /// **A crossing at a point runs between two vertices of one operand**,
    /// where a face of it passes the point at both: the crossing leaves the
    /// point inside a part of the face that runs from an edge at one to an
    /// edge at the other, or along an edge at each. A null edge is minted at
    /// one vertex, so the two would have to be joined across the face first,
    /// which is not built
    /// (`work/boxfinish/a-run-between-two-vertices-at-one-point-is-refused.md`).
    ///
    /// A limit.
    RunBetweenVertices {
        /// The operand.
        operand: Operand,
        /// Its face.
        face: FaceKey,
        /// The two vertices.
        vertices: [VertexKey; 2],
    },
    /// A classification invariant failed (e.g. a surviving record
    /// without one IN and one OUT code per side) — a kernel bug
    /// surfaced loudly, not silently mis-joined.
    ///
    /// An abort: a kernel fault (row 4).
    ClassificationInvariant {
        /// Human-oriented description of the violated invariant.
        what: &'static str,
    },
    /// `split_edge` refused while inserting a crossing (site attached,
    /// inner error whole).
    ///
    /// An abort: a kernel fault (row 4).
    CrossingInsertion {
        /// The operand whose edge was being split.
        operand: Operand,
        /// The edge.
        edge: EdgeKey,
        /// The underlying Euler refusal.
        source: EulerOpError,
    },
    /// **A germ PAIR with no boolean seam lane**, refused at the
    /// operand gate.
    ///
    /// The gate asks THREE questions, and this refusal is what a pair
    /// that answered wrong on all three earns: does this face's KIND
    /// have a wired arm; can this face REACH the other operand at all;
    /// and, failing both, do the caller's DECLARATIONS speak for this
    /// particular pair. Reach is decided at box-level conservatism
    /// (`reduce::first_unsupported_pair`), which is why the payload
    /// names a pair rather than a body: a face whose box clears every
    /// face of the other operand cannot enter a crossing,
    /// a section or a germ pair, so the operation does not depend on
    /// its kind and the gate says nothing about it.
    ///
    /// The third question is the newest and the narrowest. A
    /// declaration is the author supplying the verdict a germ arm would
    /// have supplied, verified at the front door before this gate runs;
    /// a pair it covers is one the pipeline has an answer for. What may
    /// be declared is bounded by the certified carrier inventory, so a
    /// kind with no rung there can never be covered here.
    ///
    /// **The overlap that DID fire is a may, not a does.** Boxes are
    /// supersets, so the two faces named here may in exact geometry
    /// be disjoint; the refusal claims only that the kernel cannot
    /// rule the meeting out, and that if they do meet it has no arm
    /// for the pair.
    ///
    /// The `op` field is `None` at the operand gate, whose roster is
    /// every op's, and names the op at the interior-loop guard, which
    /// refuses inside one op's pipeline.
    ///
    /// **What refuses, per class, and why it refuses HERE.** The
    /// blocker left is a JOIN lane, not `revert`:
    ///
    /// - **Sphere**: not gated here — the `(Plane, Sphere)` germ arm
    ///   (exact C5 Circle) plus the extent-certified fallback cut-in
    ///   against a plane or a sphere; on the fallback its pairs with a
    ///   cylinder, torus, cone or NURBS face are the section pass's.
    /// - **Torus**: not gated up front — its pairs meet the same typed
    ///   doors under ∖ and ∩ as under ∪: the crossing layer's, the
    ///   no-crossings section pass, the join catch-all below, and this
    ///   variant at [`PairRefusalSite::InteriorLoopGuard`] for a torus
    ///   pair the section certificate cannot clear.
    /// - **Cone**: not gated up front, as the torus. The germ-pair JOIN
    ///   dispatch — `join::bool_connect`'s match on the two germ faces'
    ///   surfaces — wires only the pairs `meeting_recourse` names: a
    ///   plane against a plane, cylinder, sphere or cone; a pair the
    ///   section table carries (two cylinders, a cylinder or a plane
    ///   and a sphere, two spheres, a plane and a cylinder or a cone)
    ///   rides its carried components. Its catch-all raises
    ///   [`BooleanError::CurvedBooleanUnsupported`], not this error,
    ///   and a torus germ the table does not carry lands there too; a
    ///   cone against a curved face refuses one door earlier, at its
    ///   germ frame ([`BooleanError::GermFrameUnsupported`]).
    ///
    ///   **A wider dispatch sits beside it and must not be confused
    ///   with it.** `join::pair_section_straight` — the pair-general
    ///   SECTION-FRAME dispatch — names the plane×plane and the two
    ///   cones through one apex; every pair the section value builds is
    ///   matched on its section (`boolean::section_table`), not on a
    ///   frame. But neither a frame nor a section is a join arm: they
    ///   place the germs for the matcher, which is a strictly smaller
    ///   thing than a seam lane, and do not move this refusal.
    ///
    ///   The cyl×sphere fitted-chord
    ///   window's blocker MOVED at M6-2: `Pcurve::Fitted` now exists
    ///   and certifies at rest (the SSI enclosure/certify stack is no
    ///   longer `f64`-only), so what is left is the JOIN LANE itself —
    ///   the C5 table has no cyl×sphere arm for the chord's carrier
    ///   (`chord_join::section_case`), and building one is still banked. **The exact coaxial
    ///   classification does not retire this**, and the sentence is
    ///   re-verified rather than moved: the coaxial arm's locus is two
    ///   exact CIRCLES and needs no fitted chord at all, so it gives
    ///   the window nothing to read. What would retire the sentence is
    ///   the window itself, for the TRANSVERSAL poses that march (the
    ///   section value, `geom_brep::pair_section`, carries them and does
    ///   not change this).
    /// - **NURBS**: not gated up front, as the torus. Its pairs meet
    ///   typed doors under every op — the spline crossing lanes', the
    ///   germ frame's, the held pierce's, and the fallback's section
    ///   pass ([`BooleanError::FallbackExtentUnsupported`]), which reads
    ///   a NURBS face against a plane, another spline face, a cylinder,
    ///   a sphere or a torus and refuses it against a cone — though not
    ///   always the same door under ∖ and ∩ as under ∪: the
    ///   classification is op-dependent (an on-sector's Eq. 15.3 lump),
    ///   so a cap shared with or stacked on the partner reaches the
    ///   crossings path under one op and the fallback under another.
    ///
    /// **[`PairRefusalSite`] says which site raised it.** The
    /// operand gate refuses UP FRONT, on the operands' kinds and boxes,
    /// and for a screw's wall on how the other face stands to it.
    /// The crossings path's interior-loop
    /// guard (`ops::guard_refusal`) refuses AFTER the pipeline
    /// would have answered: a face pair, one of them not a plane, that
    /// the section certificate cannot clear of a loop no edge event
    /// marks (the reduction saw crossings elsewhere, and the join and
    /// face-region propagation cannot see the loop).
    ///
    /// The up-front refusal exists because the downstream failure of a
    /// kind with no arm is **silent, not typed**: with no crossings
    /// found the pipeline falls through to vertex-probed containment,
    /// and a curved face can leave the other solid between its
    /// vertices without any vertex noticing.
    ///
    /// A limit: a seam lane for the pair not built (row 2).
    CurvedPairUnsupported {
        /// The op whose pipeline refused, at the interior-loop guard
        /// ([`PairRefusalSite::InteriorLoopGuard`]); `None` at the
        /// operand gate's sites, which ask the same of every op.
        op: Option<BooleanOp>,
        /// Which site refused.
        site: PairRefusalSite,
        /// The operand carrying the face whose kind has no arm.
        operand: Operand,
        /// That face — the first such in face-arena order.
        face: FaceKey,
        /// Its kind: the half of the germ pair with no arm.
        kind: geom::SurfaceKind,
        /// The other operand's face whose box it may meet.
        other_face: FaceKey,
        /// That face's kind: the other half of the germ pair.
        other_kind: geom::SurfaceKind,
    },
    /// The containment fallback's curved-extent scan (M5 S13) met a
    /// configuration it cannot certify: the no-crossings question
    /// ("which operand contains the other?") would otherwise be
    /// answered by vertex probes a curved boundary defeats (the S12
    /// finding), so anything the certified extents cannot clear is
    /// refused typed here — never guessed.
    ///
    /// A limit: a certified extent not built (row 2).
    FallbackExtentUnsupported {
        /// The operand whose sphere group (or face) the scan stopped at.
        operand: Operand,
        /// The face the refusal cites.
        face: FaceKey,
        /// The precise uncertifiable sub-configuration.
        what: &'static str,
    },
    /// **Two sphere faces of the two solids touch** at the curved-extent
    /// scan, which runs only where the crossing layer found no edge
    /// crossing a face: their spheres touch within the tolerance, the
    /// smaller inside the larger (a decided zero), at a touch the section
    /// certificate does not certify off either face. Whatever the faces
    /// share lies off every edge, so the join's carried lane
    /// (`join::bool_connect`) had no chord to run. Spheres
    /// that cross, in a circle the certificate certifies inside both
    /// faces (its R-loop), are not refused: the face holding the circle
    /// on each sphere is cut along its chart's meridian through the
    /// circle, so an edge of it reaches the circle
    /// (`ops::sphere_extent_scan`), and a crossing
    /// whose circle the certificate cannot place refuses with the
    /// certificate's own reason
    /// ([`BooleanError::FallbackExtentUnsupported`]). It is the decided
    /// refusal of [`SphereQuestion::Nested`], and ends as that question's
    /// escalation does ([`refusal_routes::SPHERES`]).
    /// One sphere touching the other on one carrier is not asked when
    /// every face of it is a verified `Rest` against the other face:
    /// such a pair touches without overlapping (`ops::Exempt::Rest`).
    ///
    /// A limit: a certificate of the touch not built (row 2).
    SpheresMeet {
        /// The operand whose sphere face the scan stopped at.
        operand: Operand,
        /// The sphere face.
        face: FaceKey,
        /// The nesting clearance's decided verdict: zero (band-decided,
        /// a smaller tolerance may decide it positive) or negative (the
        /// boundaries cross).
        verdict: geom_brep::recourse::Refused,
    },
    /// **A germ pair whose section frame has no arm.** The join's
    /// matcher asks each germ pair for the LOCUS its germ line rides,
    /// and the answer drives which facing test runs: a straight locus
    /// takes the chord test, a locus that turns about an axis (a conic,
    /// or a cylinder × sphere loop) the rotational-sense test.
    /// "No frame" therefore MEANS "the locus is straight", and a pair
    /// EARNS that answer only by proof: a plane×plane section is a line
    /// by construction, a plane×cylinder one is a line where the C5
    /// table says so, and a cylinder pair's is rulings exactly when its
    /// axes are parallel. Every other pair either has a section arm
    /// that names the centre and axis its locus turns about, or has no
    /// arm at all; the second case is
    /// refused here rather than defaulting into the straight-chord
    /// test, which would mint a wrong chord silently the moment the
    /// germ-pair dispatch widens.
    ///
    /// A limit: a frame not built (row 2).
    GermFrameUnsupported {
        /// The A-side germ face.
        a_face: FaceKey,
        /// Its kind — the A half of the germ pair.
        a_kind: geom::SurfaceKind,
        /// The B-side germ face.
        b_face: FaceKey,
        /// Its kind — the B half of the germ pair.
        b_kind: geom::SurfaceKind,
    },
    /// **A germ pair whose section the Boolean cannot build**: the pair's
    /// section is held by the operation's section table
    /// (`boolean::section_table`, the C5 section value), and either it
    /// refused at the glue door (an operand's radius not definitely
    /// positive) or it did not carry: a tangent component, which C7
    /// constructs and the section only classifies; a scalar at which the
    /// general rung is not marched; or the march's own refusal. A face pair
    /// whose section the certificates could not read whole for a cap of the
    /// kernel's refuses so too, germs or none (`boolean::section_cert`'s
    /// R-spent).
    ///
    /// A limit: a section not built (row 2); or the kernel's own, where a
    /// cap ran out ([`Self::refusal`]).
    GermSectionUnbuilt {
        /// The A-side germ face.
        a_face: FaceKey,
        /// Its kind.
        a_kind: geom::SurfaceKind,
        /// The B-side germ face.
        b_face: FaceKey,
        /// Its kind.
        b_kind: geom::SurfaceKind,
        /// Why.
        why: SectionUnbuilt,
    },
    /// **A germ pair whose section is an open conic**: a plane cutting a
    /// cone face in a parabola (parallel to a generator) or a hyperbola
    /// (meeting both nappes), with no arc to carry. The section value
    /// lists each branch as its exact arc over the operation's region
    /// (`geom_brep`'s C1), and the germs ride it. This is the pair whose
    /// arc did not mint (`join::section_unbuilt`), and the pair whose
    /// region reading refused and which reads the open conic at the cone
    /// face's own reach, off the value (`join::face_pair_straight`).
    ///
    /// A limit: a section not built (row 2).
    GermSectionOpenConic {
        /// The A-side germ face.
        a_face: FaceKey,
        /// Its kind.
        a_kind: geom::SurfaceKind,
        /// The B-side germ face.
        b_face: FaceKey,
        /// Its kind.
        b_kind: geom::SurfaceKind,
        /// The conic.
        conic: geom_brep::OpenConic,
    },
    /// **A node of a pair's section that the Boolean does not build.**
    /// Two equal cylinder walls whose axes meet cut each other in two
    /// ellipses that cross at two NODES, `p ± r·n̂`
    /// (`n̂ = unit(â₁ × â₂)`), where the walls are tangent. A node inside
    /// a face of each wall, on a seam of either, or on a rim whose wall
    /// ends at a plane cap, convex or reflex, is built
    /// (`vtxfac::mint_node`, reading each operand's vertex as a star).
    /// A cone face's crossing tangency with a cylinder, cone or sphere
    /// face (C5) is built where it lies inside both faces; on an edge or
    /// a vertex of either, or where a trim places it nowhere, it refuses
    /// here (`UntaggedBoundary`, `Unplaced`). No pose measured reaches
    /// that refusal for a cone node: a crossing on `K`'s base rim (the
    /// rod along `z`, and turned `0.6`), on a rod's end rim, or `10⁻⁶`
    /// from `K`'s rim refuses earlier, at the rim's pierce
    /// (`CurvedPierceEscalated { conic_quadric_sub_side }`, the second
    /// review's scan of PR 9749). Every other node refuses here, naming
    /// A's and B's faces and why ([`NodeWhy`]).
    ///
    /// Radius equality and coplanar axes are decided by their margins
    /// (`geom_brep::cylinder_cylinder_section`); at definitely unequal
    /// radii the locus is a space quartic, the skew pair's unbuilt
    /// class ([`Self::GermFrameUnsupported`]); a margin in band
    /// escalates rather than claim either class.
    ///
    /// A limit: a node not built (row 2).
    NodeUnbuilt {
        /// A's face the node was read in.
        a_face: FaceKey,
        /// B's face, likewise.
        b_face: FaceKey,
        /// Why the node is not built.
        why: NodeWhy,
    },
    /// An underlying Euler operation refused.
    ///
    /// An abort: a kernel fault (row 4).
    Euler(EulerOpError),
    /// The joining stage's chord machinery refused, nested whole
    /// (`UnpairedLooseEnds`, `SectionLoopMixed`, …): never a lineage row,
    /// which is [`Self::LineageRow`] ([`BooleanJoin`]).
    ///
    /// The vertex-on-face and held-pierce climbs read it, through a pierce
    /// germ's branch (`join::germ_branch`), so it stands by its cause
    /// ([`JoinError::refusal`]): a spline component's walk as the
    /// walk's refusal does, each other cause as its own doc states it, and
    /// a cause that mixes classes as an abort.
    Join(BooleanJoin),
    /// The output stage's join could not decide whether a valence-2
    /// vertex is a regular point of its edges' carrier: a reading in
    /// the margin band (D4 ¶3).
    ///
    /// Ranked by its margin where it carries one ([`edge_join::JoinUndecided::diag`], row 1(b)).
    /// Where the chart image's derivation refused, no ladder reads it (raised by the join's output
    /// stage, after the reduction where every reader of [`Self::refusal`] runs), so
    /// [`geom_core::ladder::Aborts`] stands in for a class it does not have: that refusal mixes
    /// capability gaps with a body defect. The first ladder that reads one splits it by cause.
    JoinUndecided(edge_join::JoinUndecided),
    /// **Two partners of a germ are decided equally near**, where no
    /// proof frees the join's choice of them (`join::find_match`): the
    /// join does not pick one by scan order. A precision limit (row
    /// 1(b)): the two lie within the band's zero along the germ line
    /// (`GermJoinRead::Nearest`, `GermJoinRead::FootTravel`,
    /// `GermJoinRead::LineTravel`), so a tighter tolerance may part them.
    JoinPartnersTied,
    /// **Two germs' nearest pairs are decided equally near**, in a round
    /// where committing either first can move the matching
    /// (`join::first_pair`): some germ's nearest lies in one of them
    /// without being mutual, so the join does not pick one by scan order.
    /// A precision limit (row 1(b)): the two pairs lie within the band's
    /// zero of each other (`GermJoinRead::Nearest`), so a tighter tolerance may
    /// part them.
    JoinPairsTied,
    /// **A curved join on a carrier the stage cannot run on.** The join
    /// restates the kept edge over both edges' span on its own carrier
    /// (`edge_join::joined_spec` says where the far parameter comes
    /// from). Every rung missed: the killed edge is on another carrier,
    /// and this one has no period, or reads no parameter at that edge's
    /// far end (a spline that ends before it), so the join refuses rather
    /// than leave the vertex standing
    /// (`work/splice/a-spline-join-beside-another-carrier-has-no-far-parameter`).
    ///
    /// A limit: a join on the carrier not built (row 2).
    JoinCarrierUnsupported {
        /// The edge the join keeps.
        edge: EdgeKey,
        /// Its carrier's kind.
        carrier: geom::CurveKind,
        /// Whether the join closes (it wants a period) or runs on (it
        /// wants the far end's parameter).
        closed: bool,
    },
    /// **A record the op carries, or found, could not be placed on the
    /// result** (D1): the one carry refused it
    /// (`ops::carried`, `records::landings`): a pair of its cells'
    /// images the census cannot read, or a record that lands on no pair
    /// with nothing removed to consume it.
    ///
    /// No ladder reads it (raised by the carry of records onto the result, after the reduction
    /// where every reader of [`Self::refusal`] runs), so [`geom_core::ladder::Aborts`] stands in
    /// for a class it does not have: the carry's refusal mixes limits and kernel faults. The first
    /// ladder that reads one splits it by cause.
    CarryRefused {
        /// Whose record it is, which says what the refusal's record
        /// index counts.
        row: RefusedRow,
        /// The carry's refusal.
        refusal: super::CarryRefusal,
    },
    /// A face a one-carrier glue moved onto the kept record has a
    /// boundary that does not certify there
    /// ([`crate::Body::one_record`]): the class reading held every cell
    /// it moves within ε of the kept record, read with the gate's own
    /// instruments, so where the two disagree this is the kernel's defect,
    /// an abort (row 4). Where the gate refused by a reading the class does
    /// not take ([`crate::Body::one_record`] lists them), as of an edge the
    /// merge left between two faces of one spline record
    /// ([`EulerOpError::OutlivesMerge`]), it is a limit (row 2).
    OneRecordUncertified {
        /// The re-chart's refusal.
        source: EulerOpError,
    },
    /// A class of faces the operation would leave on one record, read
    /// whole, where no record it wears holds every cell of the faces it
    /// moves within ε: a Boolean's glued classes with the output merge's
    /// runs they meet, or an n-ary fold's class across its members, read
    /// before any step (`NaryRefusal::Class`)
    /// ([`crate::one_record::ClassUnheld`]): the input's geometry,
    /// refused with the class's lever.
    ClassUnheld {
        /// The class reading's refusal.
        refusal: crate::one_record::ClassUnheld,
    },
    /// The A/B lockstep invariant failed during joining, finishing, or
    /// the combine door (a kernel bug or corrupt reduction, loudly).
    ///
    /// An abort: a kernel fault (row 4).
    JoinDesync {
        /// Which lockstep invariant broke.
        what: &'static str,
    },
    /// Surgery on a body the Boolean built refused: carving an
    /// operand's kept shells out of its cut clone
    /// ([`crate::carve::carve`]), or reading a body it built to hold one
    /// solid (a kernel bug).
    ///
    /// An abort: a kernel fault (row 4).
    Carve {
        /// Which of the Boolean's surgeries refused.
        step: CarveStep,
        /// What the surgery found.
        error: crate::CarveError,
    },
    /// An operand edge's `SplitEdge` provenance never reached a root:
    /// the walk back from an edge a germ runs along (`Body::split_root`),
    /// or the chain a discarded face's boundary edge records
    /// (`discard::discard_row`), came back to an edge it had passed. A
    /// kernel defect: `Body::split_edge` records each child's parent as
    /// it mints the child, so each record names an older key, and a
    /// graft forwards the records injectively onto keys it mints.
    ///
    /// An abort: a kernel fault (row 4).
    SplitLineage(crate::SplitLineageCycle),
    /// A lineage list refused a row where a stage added it: a vertex
    /// fusion, a substitution or a face division that maps a cell to
    /// itself, names a cell an earlier row retired, or mints a cell an
    /// earlier row already names. Each list checks its rows there, so
    /// none of its readers meets a corrupt one; reaching this is a
    /// kernel defect.
    ///
    /// An abort: a kernel fault (row 4).
    LineageRow {
        /// The list that refused the row.
        rows: crate::lineage::LineageRows,
        /// What is wrong with the row.
        defect: crate::lineage::RowDefect,
        /// The cell the defect is about.
        key: Cell,
    },
    /// An edge the Boolean minted, or a boundary edge of a face its
    /// merge left in place, could not be described against the two
    /// faces it lies between: its halves did not walk, or the
    /// attachment gate refused its description on a reading no move of
    /// the parts reaches. It ends in the defect ending (a kernel bug,
    /// loudly), or in the certification's own of a description the kernel
    /// built ([`geom_brep::CertifyError::built_ending`]): the last resort
    /// on a fitted carrier and where a bound would not clear, and the
    /// lever where a size of the two faces, their angle among them, was
    /// measured in band. A line chord read in band of one of its faces is an
    /// [`BooleanError::Escalated`] of
    /// [`BooleanDecision::EdgeOnFaces`].
    ///
    /// A limit on a fitted carrier, the certification's own last resort (row 1(b)); on an
    /// exact one, the certification's standing: a limit where a bound would not clear, the
    /// margin where a size was measured in band, and an abort otherwise, a kernel fault
    /// (row 4).
    EdgeUndescribed {
        /// The edge, diagnostic only: the result is never returned.
        edge: EdgeKey,
        /// What the describer could not do.
        failure: crate::merge_faces::EdgeDescribeFailure,
        /// The attachment gate's refusal, where a description was
        /// offered to it.
        cause: Option<Box<EulerOpError>>,
        /// Whether that description was offered on a fitted (spline)
        /// carrier.
        fitted: bool,
    },
    /// A seam of the result read smooth at its witness reads its two
    /// faces meeting at a corner at one station and smoothly at its
    /// neighbour: the dihedral passes through the ambiguous band between
    /// them, at a point no station read, so the seam is certifiable as
    /// neither a corner nor a smooth join (D2's mixed edge). Or it reads
    /// a corner at every station, refuting the smooth reading at its
    /// witness. Or the seam's contact reader decides over the whole seam a
    /// class its stations do not read ([`geom_brep::MixedStations::Contrary`]):
    /// two readings C7 makes one disagree.
    ///
    /// No ladder reads it (raised by the join's output stage and the finish, after the reduction
    /// where every reader of [`Self::refusal`] runs), so [`geom_core::ladder::Aborts`] stands in
    /// for a class it does not have: it holds a dihedral in band and a smooth reading refuted, a
    /// kernel fault. The first ladder that reads one splits it by cause.
    MixedSeam {
        /// The seam, diagnostic only: the result is never returned.
        edge: EdgeKey,
        /// The two stations that disagree; `None` where every station
        /// reads a corner.
        stations: Option<geom_brep::MixedStations>,
    },
    /// A smooth seam of the result reads smooth at every station of the
    /// must-carry rule, and the kernel does not carry that class across
    /// the seam between them ([`geom_brep::MustCarryRung::Span`]): it holds
    /// no bound that carries the class, a limit of the kernel which no move
    /// of the operands reaches.
    SeamUnspanned {
        /// The reading's diagnostic.
        diag: Indeterminate,
        /// The cap of the kernel's that ran out, where one did.
        spent: Option<geom_core::work::RanOut>,
    },
    /// A seam of the result has a face of a kind whose curvature is not
    /// read ([`geom_brep::MustCarryRung::Kind`]), so whether its faces
    /// cross or meet smoothly is not either. The geometry may be valid; a
    /// limit of the kernel.
    SeamKindUnbuilt {
        /// The face's kind.
        kind: geom::SurfaceKind,
    },
    /// One distributed component carries section faces of both sides
    /// (kernel bug, loudly).
    ///
    /// An abort: a kernel fault (row 4).
    TornComponent {
        /// The operand whose clone tore.
        operand: Operand,
        /// The offending shell.
        shell: ShellKey,
    },
    /// No witness of a shell the other operand's boundary does not cut
    /// — its vertices, its edges' midpoints, an interior point of each
    /// planar face — decides which side of that boundary the shell lies
    /// on: each lies ON it or too near it to say (`shell_witness`'s
    /// module docs). A shell whose every witness lies ON the other
    /// boundary is asked the `On` question instead, and answers or
    /// refuses [`BooleanError::CoincidentShell`]; this is the in-band
    /// arm.
    ///
    /// As its first in-band witness states it (`PointInSolidError::refusal`); in band where it
    /// carries none (row 1(b)).
    ShellWitnessExhausted {
        /// The operand whose shell was probed.
        operand: Operand,
        /// The shell, in that operand's working copy.
        shell: ShellKey,
        /// Witnesses that read `OnBoundary`.
        on_boundary: usize,
        /// Witnesses whose reading was in-band.
        in_band: usize,
        /// The first in-band reading: evidence about one witness, not
        /// the cause, which is that none decided.
        first_in_band: Option<PointInSolidError>,
    },
    /// A shell every witness of which lies ON the other operand's
    /// boundary, which the settled coincidence pairs do not certify
    /// as lying on one shell of the other operand
    /// (`shell_witness::on_verdict`): it has a face with no settled
    /// pair, its pairs disagree on orientation, or no shell of the
    /// other operand is covered back by it and reads `On` in turn.
    ///
    /// No ladder reads it (raised by the finish's shell classification, after the reduction where
    /// every reader of [`Self::refusal`] runs), so [`geom_core::ladder::Aborts`] stands in for a
    /// class it does not have: it holds pairs that disagree on orientation, a kernel fault, and
    /// pairs not settled, a limit. The first ladder that reads one splits it by cause.
    CoincidentShell {
        /// The operand whose shell was probed.
        operand: Operand,
        /// The shell, in that operand's working copy.
        shell: ShellKey,
        /// What the settled pairs said about orientation.
        orientation: ShellOrientation,
    },
    /// A read the Boolean put to the solid door (`solid_contain`) about
    /// an operand refused; the door's refusal, carried whole, says what
    /// stopped it.
    ///
    /// As the solid door states it (`PointInSolidError::refusal`).
    Containment(PointInSolidError),
    /// The two seam cycles of a polygon pair are not antiparallel —
    /// the orientation chain broke (kernel bug, loudly).
    ///
    /// An abort: a kernel fault (row 4).
    SeamOrientation {
        /// The A section face.
        a_face: FaceKey,
        /// The B section face (result key).
        b_face: FaceKey,
    },
    /// The seam zip's record-keyed correspondence could not be
    /// resolved (kernel bug or corrupt records, loudly).
    ///
    /// An abort: a kernel fault (row 4).
    ZipCorrespondence {
        /// What failed to resolve.
        what: &'static str,
    },
    /// The F7 output stage (`merge_coplanar_faces`) refused, nested
    /// whole: never its re-description of a kept boundary, which refuses
    /// as the Boolean's own description does ([`BooleanMerge`]).
    ///
    /// No ladder reads it (raised by the finish's coplanar merge, after the reduction where every
    /// reader of [`Self::refusal`] runs), so [`geom_core::ladder::Aborts`] stands in for a class it
    /// does not have: the merge's refusal mixes limits and kernel faults. The first ladder that
    /// reads one splits it by cause.
    Merge(BooleanMerge),
    /// The result is not a finished body ([`crate::AtRestPolicy::finish`]):
    /// every finding, each read through its family. The operands are
    /// finished bodies, so no finding is carried in from an operand:
    /// each is a defect in what the door built, a wrong verdict of the
    /// validator's own, a reading in band its family's lever reaches, or
    /// a reading the kernel has not built an act for. A refusal every
    /// finding of which is the census reading a recorded pair in band is
    /// not this but [`Self::Escalated`] with [`BooleanDecision::Census`]
    /// ([`crate::NotFinished::census_escalation`]).
    ///
    /// Its standing is its findings' ([`crate::NotFinished::refusal`],
    /// `[tolerance]`'s structural act refused at the result's gate), each
    /// finding standing as its ending at rest reads: any finding that
    /// aborts (a definite one, a defect) makes it an abort, whatever
    /// stands beside it; else any unbuilt one (a Zero with no act built,
    /// a kernel limit, a reading not yet made) makes it unbuilt, row 2;
    /// else readings in band are the operands' ill-conditioning, row 1,
    /// ranked by the binding margin where each offers a tolerance;
    /// else it is unsettled.
    ResultInvalid {
        /// The finish's findings.
        findings: crate::NotFinished,
    },
    /// The result would be unbounded (only reachable with complement
    /// operands, e.g. ∪ of a body with its own complement) — no
    /// boundary representation exists for it.
    ///
    /// An abort: a result the kernel's model never represents, unbounded (row 1(a)).
    UnrepresentableResult,
    /// Re-attaching a grafted edge description against the combined
    /// body's surfaces, through the scalar's edge door, refused (the
    /// combine door's `graft_solid`). The inputs are bitwise the
    /// source's, so a certifying scalar re-derives what the source
    /// already holds; what reaches here is a certificate the source
    /// should not have held. Loud, never a dangling reference.
    ///
    /// An abort: a kernel fault (row 4).
    GraftRecertify(geom_brep::CertifyError),
    /// A row two spline faces share, picked from a face's edges to hand
    /// the section reading as known (`spline_known`), whose image on one
    /// of the two walls does not certify there: the face's own image of
    /// the edge, or the image the side pick drew on the other wall. The
    /// pick decides that the row is shared; its certificate checks it,
    /// and a refusal is this finding, never a row left out (DL5.3).
    ///
    /// Classed by its payload, at the boolean's own reading, the one its
    /// text is ended at ([`geom_brep::PcurveCertifyError::standing`]): a
    /// reading in band ranks by its margin, a lane the certificate does
    /// not cover is a limit, and a definite miss stands as that read's
    /// defect ending stands.
    KnownRowUncertified {
        /// Operand A's face whose edge carries the row (the section
        /// certificate reads A's faces against B's).
        face: FaceKey,
        /// The half-edge of that face whose carrier the row is.
        half_edge: HalfEdgeKey,
        /// The image's certificate's refusal.
        error: geom_brep::PcurveCertifyError,
    },
    /// The result sort could not read which piece of material a shell
    /// of the result belongs to ([`crate::pieces`]): a solid is one
    /// piece, and the result is not handed back under a guessed
    /// grouping.
    ///
    /// No ladder reads it (raised by the result's gate, after the reduction where every reader of
    /// [`Self::refusal`] runs), so [`geom_core::ladder::Aborts`] stands in for a class it does not
    /// have: the sort's refusal mixes readings in band, limits and kernel faults. The first ladder
    /// that reads one splits it by cause.
    Pieces(crate::pieces::PieceSortError),
    /// ∖ reverts an operand's kept part, two of whose edges lie on one
    /// line, and nothing joins the reverted part afterwards: the
    /// complement pairs the faces meeting there differently, and the
    /// re-pairing is not built.
    ///
    /// A limit: a re-pairing not built (row 2).
    Revert {
        /// The operand reverted.
        operand: Operand,
        /// The refusal: two of the operand's edges, and where the line
        /// runs.
        source: crate::revert::RevertError,
    },
    /// An edge of the result lies in one of its own faces, and the
    /// material parts it into two edges, face | wall each
    /// ([`EdgeInFaceGap`]): a parting the kernel does not build there,
    /// or ([`EdgeInFaceGap::is_defect`]) a face crossing the edge's
    /// material, or a parting or division that left what it never
    /// makes, which are the kernel's own defects.
    ///
    /// An abort where the gap is the kernel's defect ([`EdgeInFaceGap::is_defect`], row 4);
    /// a limit otherwise, a parting not built (row 2).
    EdgeInFace {
        /// The edge, in the result's keys.
        edge: crate::entity::EdgeKey,
        /// The face it lies in.
        face: FaceKey,
        /// Why it is not parted.
        gap: EdgeInFaceGap,
    },
    /// The other solid's edges cross the two coincident edges of an
    /// operand's slit or zero-area ring where the solids meet along it
    /// (`recl::recl_edges`), and the germs on the line are not placed
    /// where [`SlitLineGap`] says. [`BooleanError::CrossingsAlongAContactLine`]
    /// where the line is the operand's own slit, which no piece of it
    /// makes: a construction gap, with no lever.
    ///
    /// A limit: a construction along the slit not built (row 2).
    SlitLineCrossed {
        /// The operand holding the slit.
        operand: Operand,
        /// The slit's tip, a key of the operand's working copy.
        vertex: VertexKey,
        /// The face carrying the slit.
        face: FaceKey,
        /// Which construction is missing.
        gap: SlitLineGap,
    },
    /// The face carrying an operand's slit or zero-area ring is glued to
    /// a face of the other solid, and the result along the slit is not
    /// built, where [`SlitFaceGap`] says. A construction gap, with no
    /// lever.
    ///
    /// A limit: a construction along the slit not built (row 2).
    SlitFaceGlued {
        /// The operand holding the slit.
        operand: Operand,
        /// The face carrying it, a key of the operand's working copy.
        face: FaceKey,
        /// Which construction is missing.
        gap: SlitFaceGap,
    },
    /// The result keeps a curved face on both sides of an operand's
    /// slit or zero-area ring, whose two edges the zip glued into one
    /// edge of that face with both ends free, a ring of its own
    /// (`slit::close_struts`, `crate::strut`'s `StrutRefusal::Curved`), or
    /// a chart cut's piece is one (`slit::close_cuts`). Deleting it leaves
    /// a lone vertex, whose bridge to the outline is a line chord, which
    /// lies in no curved face. A strut whose free end is a singular point of
    /// the face's chart stops here too: the chart needs its vertex there. A
    /// construction gap, with no lever.
    ///
    /// A limit: a lone strut's deletion from a curved face not built
    /// (row 2).
    CurvedFaceClosesAcrossSlit {
        /// The curved face, in the result's keys.
        face: FaceKey,
        /// The edge it lies on both sides of.
        edge: crate::entity::EdgeKey,
    },
    /// An edge of plane face `face` lies on the other operand's plane face
    /// `other` by the glue of the edge's other face to it, a flank there
    /// is read on `other` by that edge, and `face` and `other` are not
    /// glued: whether they are one plane is the glue door's to say
    /// ([`unglued_corner`]). Nothing was measured, so no margin is quoted.
    ///
    /// A limit: an unglued corner on a recorded edge is not read (row 2).
    RecordedEdgeUngluedFace {
        /// The operand `face` belongs to.
        operand: Operand,
        /// The corner's face.
        face: FaceKey,
        /// The other operand's face the edge lies on.
        other: FaceKey,
    },
    /// A chart cut's piece parts a sphere face bounded by section circles
    /// alone, and neither part has the chart's pole beyond one of its
    /// circles, so which part keeps the face's outline is not decided
    /// (`slit::close_cuts`, `slit::part_cut`): a circle through the
    /// chart's poles leaves none to read
    /// (`work/lathe/a-section-circle-through-both-chart-poles-leaves-a-cut-face-with-no-pole-to-read.md`).
    /// A crossings-path cut-in answering it leaves the op uncut, and the
    /// interior-loop guard's refusal stands (`ops::interior_cuts`); the
    /// no-crossings path's cut-ins hold the pole by construction. A
    /// construction gap, with no lever.
    ///
    /// A limit: the closing's outline read off the pole alone.
    CutOutlineUndecided {
        /// The cut face, in the result's keys.
        face: FaceKey,
    },
    /// The result keeps a face on both sides of part of an operand's
    /// slit or zero-area ring, between stretches of it the result keeps:
    /// the zip glues the slit's two edges into one edge of that face
    /// there, with the slit's edges running on past both its ends, and
    /// deleting it parts the slit in two, which is built only where the
    /// edge's two halves lie in one loop of the face and, of the face's
    /// outline, one side is the slit's run (`slit::part_mid_slit`). A
    /// construction gap, with no lever.
    ///
    /// A limit: a parting of the slit not built (row 2).
    SlitFaceClosesMidSlit {
        /// The face, in the result's keys.
        face: FaceKey,
        /// The edge it lies on both sides of.
        edge: crate::entity::EdgeKey,
    },
    /// **The result's edges on one line, where two or more lie, bound
    /// material the result gate cannot admit** ([`crate::census::line_wedges`]):
    /// each such edge classifies its own wedge (D1's
    /// coincident-distinct-edges class), so their wedges are disjoint.
    /// Where four or more sheets meet on a line the material decides
    /// which pair into edges, and the op's pairing is not that one; the
    /// re-pairing is not built.
    ///
    /// A definite finding at the finished-body gate is otherwise a kernel
    /// defect (`ResultInvalid`, DESIGN.md `[coincidence.booleans]`). This
    /// one is not: the operands are valid and their answer is defined,
    /// and the kernel has not built it, so it is the typed refusal naming
    /// its blocker that DESIGN.md `[loud-failure]` gives valid input the
    /// kernel has not built yet.
    ///
    /// A limit: a re-pairing not built (row 2).
    LineWedges {
        /// What the line's reading found.
        fault: LineWedgeFault,
        /// Where the line read begins.
        from: String,
        /// Where it ends.
        to: String,
    },
}

/// What [`BooleanError::LineWedges`] found on the result's line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineWedgeFault {
    /// The two edges' material wedges overlap: the line's material is
    /// counted twice.
    Overlap {
        /// The result's two edges, in arena order.
        edges: [EdgeKey; 2],
    },
    /// This edge's material wedge has no reading on the line: a face of
    /// it with no tangent plane there, its faces meeting at a zero angle
    /// or a full turn (a cusp or a knife slit, D1's wedge ends), or a
    /// length too long or too short to measure. Tier 3′ names the same
    /// reading of a body's own coincident edges
    /// ([`crate::ValidationError::CoincidentWedgesOverlapUndecided`]).
    Unread {
        /// The result's edge.
        edge: EdgeKey,
        /// Why its wedge has no reading.
        why: crate::link::TouchUnread,
    },
}

/// Which arm of [`BooleanError`] refused — the discriminant alone,
/// with no payload.
///
/// [`BooleanError`] derives `Debug` and nothing else: its arms carry
/// arena keys, nested kernel refusals and margin diagnostics whose
/// scalars are floats, so the error is neither `Clone` nor `PartialEq`
/// and a consumer that wants the CLASS of a refusal back out of it has
/// only the prose to substring-match. This projection drops exactly
/// the part that cannot be cloned or compared, so the class rides
/// where the error itself cannot: into a `Clone + PartialEq` finding
/// record, a hash key, a test assertion, an FFI tag map.
///
/// One variant per [`BooleanError`] arm, and [`BooleanError::kind`]
/// matches exhaustively — an arm added to the error reds `kind` itself,
/// here in this crate. Its consumer is pncad-py's `boolean_error_tag`,
/// which maps every variant to an FFI word and reads the class through
/// [`BooleanError::kind`], off the evaluation ladder's error and off the
/// `Refusal` an advisory check's separation finding shares whole.
///
/// A variant HERE with no arm behind it is a phantom: nothing
/// constructs it, so no test can reach it, and a downstream map gives
/// it a word as readily as any other, so the red is this module's
/// tests': an exhaustive match over this enum names the phantom at
/// compile time. The fix at that red is to delete the phantom, never
/// to give it a tag: a tag minted for a phantom publishes a name no
/// refusal can ever carry.
///
/// Deliberately NOT `Ord`. The declaration order mirrors
/// [`BooleanError`]'s for reading, and nothing depends on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(test, derive(strum::EnumIter))]
pub enum BooleanErrorKind {
    /// [`BooleanError::Band`].
    Band,
    /// [`BooleanError::CurvedBooleanUnsupported`].
    CurvedBooleanUnsupported,
    /// [`BooleanError::CurvedSectorSideUnsupported`].
    CurvedSectorSideUnsupported,
    /// [`BooleanError::CurvedPierceUnsupported`].
    CurvedPierceUnsupported,
    /// [`BooleanError::CrossingNotStored`].
    CrossingNotStored,
    /// [`BooleanError::JunctionEndUnread`].
    JunctionEndUnread,
    /// [`BooleanError::CurvedPierceEscalated`].
    CurvedPierceEscalated,
    /// [`BooleanError::CrossingAtConeApex`].
    CrossingAtConeApex,
    /// [`BooleanError::NormalAtConeApex`].
    NormalAtConeApex,
    /// [`BooleanError::VertexPairAtConeApex`].
    VertexPairAtConeApex,
    /// [`BooleanError::VertexNearConeAxis`].
    VertexNearConeAxis,
    /// [`BooleanError::ApexSection`].
    ApexSection,
    /// [`BooleanError::NormalAtSplineCrease`].
    NormalAtSplineCrease,
    /// [`BooleanError::PierceLeverUnread`].
    PierceLeverUnread,
    /// [`BooleanError::EdgeCarrierUnsupported`].
    EdgeCarrierUnsupported,
    /// [`BooleanError::SplineCrossingUnsettled`].
    SplineCrossingUnsettled,
    /// [`BooleanError::PointSplitCarrierUnsupported`].
    PointSplitCarrierUnsupported,
    /// [`BooleanError::GermEdgeCarrierUnsupported`].
    GermEdgeCarrierUnsupported,
    /// [`BooleanError::ArcLoopContainmentUnsupported`].
    ArcLoopContainmentUnsupported,
    /// [`BooleanError::PointInFaceRefused`].
    PointInFaceRefused,
    /// [`BooleanError::InsideOutOperand`].
    InsideOutOperand,
    /// [`BooleanError::NonMaximalFaces`].
    NonMaximalFaces,
    /// [`BooleanError::CoplanarNeighbours`].
    CoplanarNeighbours,
    /// [`BooleanError::NonFiniteSectorChord`].
    NonFiniteSectorChord,
    /// [`BooleanError::UnderflowedSectorChord`].
    UnderflowedSectorChord,
    /// [`BooleanError::Escalated`].
    Escalated,
    /// [`BooleanError::PoisonedCarrierDatum`].
    PoisonedCarrierDatum,
    /// [`BooleanError::TangencyUnsupported`].
    TangencyUnsupported,
    /// [`BooleanError::RimCuspArmUnbuilt`].
    RimCuspArmUnbuilt,
    /// [`BooleanError::RimOverlapArmUnbuilt`].
    RimOverlapArmUnbuilt,
    /// [`BooleanError::HeldPierceUnbuilt`].
    HeldPierceUnbuilt,
    /// [`BooleanError::InvalidInput`].
    InvalidInput,
    /// [`BooleanError::PairingMismatch`].
    PairingMismatch,
    /// [`BooleanError::SharedVertexCrossings`].
    SharedVertexCrossings,
    /// [`BooleanError::PinchRaysInAFace`].
    PinchRaysInAFace,
    /// [`BooleanError::CrossingsAlongAContactLine`].
    CrossingsAlongAContactLine,
    /// [`BooleanError::LineMaterialUnread`].
    LineMaterialUnread,
    /// [`BooleanError::VertexReadTwice`].
    VertexReadTwice,
    /// [`BooleanError::PartnerAlongFace`].
    PartnerAlongFace,
    /// [`BooleanError::TouchesItself`].
    TouchesItself,
    /// [`BooleanError::SolidsOverlap`].
    SolidsOverlap,
    /// [`BooleanError::JoinedRestUnread`].
    JoinedRestUnread,
    /// [`BooleanError::JoinedTouchUnsettled`].
    JoinedTouchUnsettled,
    /// [`BooleanError::ToolSeatUnread`].
    ToolSeatUnread,
    /// [`BooleanError::ToolFuseRefused`].
    ToolFuseRefused,
    /// [`BooleanError::NonManifoldResult`].
    NonManifoldResult,
    /// [`BooleanError::RunBetweenVertices`].
    RunBetweenVertices,
    /// [`BooleanError::ClassificationInvariant`].
    ClassificationInvariant,
    /// [`BooleanError::CrossingInsertion`].
    CrossingInsertion,
    /// [`BooleanError::CurvedPairUnsupported`].
    CurvedPairUnsupported,
    /// [`BooleanError::FallbackExtentUnsupported`].
    FallbackExtentUnsupported,
    /// [`BooleanError::SpheresMeet`].
    SpheresMeet,
    /// [`BooleanError::GermFrameUnsupported`].
    GermFrameUnsupported,
    /// [`BooleanError::GermSectionUnbuilt`].
    GermSectionUnbuilt,
    /// [`BooleanError::GermSectionOpenConic`].
    GermSectionOpenConic,
    /// [`BooleanError::NodeUnbuilt`].
    NodeUnbuilt,
    /// [`BooleanError::Euler`].
    Euler,
    /// [`BooleanError::Join`].
    Join,
    /// [`BooleanError::JoinUndecided`].
    JoinUndecided,
    /// [`BooleanError::JoinPartnersTied`].
    JoinPartnersTied,
    /// [`BooleanError::JoinPairsTied`].
    JoinPairsTied,
    /// [`BooleanError::JoinCarrierUnsupported`].
    JoinCarrierUnsupported,
    /// [`BooleanError::CarryRefused`].
    CarryRefused,
    /// [`BooleanError::OneRecordUncertified`].
    OneRecordUncertified,
    /// [`BooleanError::ClassUnheld`].
    ClassUnheld,
    /// [`BooleanError::JoinDesync`].
    JoinDesync,
    /// [`BooleanError::Carve`].
    Carve,
    /// [`BooleanError::LineageRow`].
    LineageRow,
    /// [`BooleanError::SplitLineage`].
    SplitLineage,
    /// [`BooleanError::EdgeUndescribed`].
    EdgeUndescribed,
    /// [`BooleanError::MixedSeam`].
    MixedSeam,
    /// [`BooleanError::SeamUnspanned`].
    SeamUnspanned,
    /// [`BooleanError::SeamKindUnbuilt`].
    SeamKindUnbuilt,
    /// [`BooleanError::TornComponent`].
    TornComponent,
    /// [`BooleanError::ShellWitnessExhausted`].
    ShellWitnessExhausted,
    /// [`BooleanError::CoincidentShell`].
    CoincidentShell,
    /// [`BooleanError::Containment`].
    Containment,
    /// [`BooleanError::SeamOrientation`].
    SeamOrientation,
    /// [`BooleanError::ZipCorrespondence`].
    ZipCorrespondence,
    /// [`BooleanError::Merge`].
    Merge,
    /// [`BooleanError::ResultInvalid`].
    ResultInvalid,
    /// [`BooleanError::UnrepresentableResult`].
    UnrepresentableResult,
    /// [`BooleanError::GraftRecertify`].
    GraftRecertify,
    /// [`BooleanError::KnownRowUncertified`].
    KnownRowUncertified,
    /// [`BooleanError::Pieces`].
    Pieces,
    /// [`BooleanError::Revert`].
    Revert,
    /// [`BooleanError::EdgeInFace`].
    EdgeInFace,
    /// [`BooleanError::SlitLineCrossed`].
    SlitLineCrossed,
    /// [`BooleanError::SlitFaceGlued`].
    SlitFaceGlued,
    /// [`BooleanError::CurvedFaceClosesAcrossSlit`].
    CurvedFaceClosesAcrossSlit,
    /// [`BooleanError::RecordedEdgeUngluedFace`].
    RecordedEdgeUngluedFace,
    /// [`BooleanError::CutOutlineUndecided`].
    CutOutlineUndecided,
    /// [`BooleanError::SlitFaceClosesMidSlit`].
    SlitFaceClosesMidSlit,
    /// [`BooleanError::LineWedges`].
    LineWedges,
}

impl BooleanError {
    /// The question an [`Self::Escalated`] refusal came from and the
    /// reading that came out in band; `None` for every other refusal, one
    /// that carries a reading of its own ([`Self::CurvedPierceEscalated`],
    /// [`Self::CoplanarNeighbours`]) included.
    #[must_use]
    pub const fn escalated(&self) -> Option<(BooleanDecision, Indeterminate)> {
        match self {
            Self::Escalated(asked) => Some((asked.decision(), asked.reading())),
            _ => None,
        }
    }

    /// The raise of a coincidence's reading: which coincidence is the
    /// reading's own ([`refusal_routes::CoincidenceQuestion`]), and `read`
    /// is what the site read of the pair's declaration ahead of it, `None`
    /// where the site takes no declaration.
    pub(in crate::boolean) fn with_read<D: refusal_routes::CoincidenceQuestion>(
        escalation: geom_core::Escalation<D>,
        read: Option<DeclarationRead>,
    ) -> Self {
        AskedReading::of_read(escalation, read).raise()
    }

    /// The raise of a margin a lower door left undecided, under the one
    /// coincidence the Boolean asks of that door
    /// ([`refusal_routes::MarginQuestion`]), with what the site read of the
    /// declaration ahead of it.
    pub(in crate::boolean) fn of_margin<M: refusal_routes::MarginQuestion>(
        margin: M,
        read: DeclarationRead,
    ) -> Self {
        AskedReading::of_margin(margin, read).raise()
    }

    /// [`Self::with_read`], the read looked up by `read` under the
    /// reading's own coincidence, for a site that reads the declaration
    /// only to refuse on it: the site names no coincidence.
    pub(in crate::boolean) fn reading<D: refusal_routes::CoincidenceQuestion>(
        escalation: geom_core::Escalation<D>,
        read: impl FnOnce(Coincide) -> DeclarationRead,
    ) -> Self {
        let which = escalation.decision().coincidence();
        Self::with_read(escalation, Some(read(which)))
    }

    /// A refusal escalated on `diag` under the question `decision`, for a
    /// row that compares or renders one without running the operation that
    /// raises it.
    #[cfg(any(test, feature = "test-support"))]
    #[doc(hidden)]
    #[must_use]
    pub const fn escalated_on(decision: BooleanDecision, diag: Indeterminate) -> Self {
        AskedReading::fixture(decision, diag).raise()
    }

    /// **A result its finish refused**: the census reading in band it is
    /// where every finding is one ([`crate::NotFinished::census_escalation`]),
    /// and otherwise every finding ([`Self::ResultInvalid`]).
    pub(in crate::boolean) fn result_refused(findings: crate::NotFinished) -> Self {
        match findings.census_escalation() {
            Some(escalation) => AskedReading::of_census(escalation).raise(),
            None => Self::ResultInvalid { findings },
        }
    }

    /// **A face's outward normal that aborted a reading**, by the abort's
    /// own row ([`crate::face_normal::NormalAtError::standing`]), which is
    /// all it takes, so a refusal that keeps its query cannot reach it: a
    /// kernel fault is the invariant `kernel` names.
    pub(in crate::boolean) const fn of_aborted_normal(
        abort: crate::face_normal::NormalAbort,
        kernel: &'static str,
    ) -> Self {
        use crate::face_normal::NormalAbort;
        match abort {
            NormalAbort::KernelFault => Self::ClassificationInvariant { what: kernel },
        }
    }

    /// **A face whose normal the point door declines at a point**
    /// ([`crate::face_normal::NoNormalAt`]), in the Boolean's words: a
    /// face of a kind with no arm at a point (a spline sheet; the boolean
    /// admits no approximating or spindle face it reads) is that reading's
    /// limit, [`Self::CurvedBooleanUnsupported`] naming the kind; a key
    /// that resolves to no face on a surface is the caller's defect,
    /// `gone`.
    pub(in crate::boolean) fn of_declined_normal(
        operand: Operand,
        face: FaceKey,
        why: crate::face_normal::NoNormalAt,
        gone: Self,
    ) -> Self {
        use crate::face_normal::NoNormalAt;
        match why {
            NoNormalAt::UnreadKind(kind) => Self::CurvedBooleanUnsupported {
                operand,
                face,
                kind,
            },
            NoNormalAt::Unresolved => gone,
        }
    }

    /// The refusal of a pierced face's outward normal at a pierce point
    /// (`face_normal::face_outward_normal_at`), in the Boolean's words.
    pub(crate) fn of_pierced_normal(
        refusal: crate::face_normal::NormalAtError,
        operand: Operand,
        face: FaceKey,
    ) -> Self {
        use crate::face_normal::NormalAtError;
        match refusal {
            NormalAtError::Escalated { .. } => {
                AskedReading::held(AskedReading::of_normal(&refusal))
            }
            NormalAtError::OffSurface => Self::ClassificationInvariant {
                what: "pierce point definitely off the pierced face's surface",
            },
            NormalAtError::AtConeApex { band } => Self::NormalAtConeApex {
                operand,
                face,
                band,
            },
            NormalAtError::SplineCrease { band, reading }
            | NormalAtError::SplineIrregular { band, reading } => Self::NormalAtSplineCrease {
                operand,
                face,
                band,
                reading,
            },
        }
    }

    /// **A vertex of `operand` read twice by two pierces**, of `faces`
    /// in pierce order ([`BooleanError::VertexReadTwice`]).
    pub(in crate::boolean) fn pierced_twice(
        operand: Operand,
        vertex: VertexKey,
        faces: [FaceKey; 2],
    ) -> Self {
        Self::VertexReadTwice {
            operand,
            vertex,
            reads: faces.map(SectorRead::Pierce),
            in_band: None,
        }
    }

    /// Which arm refused, without the payload.
    ///
    /// Exhaustive over [`BooleanError`]: adding an arm there is a
    /// compile error here and in every consumer that maps this enum.
    #[must_use]
    pub fn kind(&self) -> BooleanErrorKind {
        match self {
            Self::Band(_) => BooleanErrorKind::Band,
            Self::CurvedBooleanUnsupported { .. } => BooleanErrorKind::CurvedBooleanUnsupported,
            Self::CurvedSectorSideUnsupported { .. } => {
                BooleanErrorKind::CurvedSectorSideUnsupported
            }
            Self::CurvedPierceUnsupported { .. } => BooleanErrorKind::CurvedPierceUnsupported,
            Self::CrossingNotStored { .. } => BooleanErrorKind::CrossingNotStored,
            Self::JunctionEndUnread { .. } => BooleanErrorKind::JunctionEndUnread,
            Self::CurvedPierceEscalated { .. } => BooleanErrorKind::CurvedPierceEscalated,
            Self::CrossingAtConeApex { .. } => BooleanErrorKind::CrossingAtConeApex,
            Self::NormalAtConeApex { .. } => BooleanErrorKind::NormalAtConeApex,
            Self::VertexPairAtConeApex { .. } => BooleanErrorKind::VertexPairAtConeApex,
            Self::VertexNearConeAxis { .. } => BooleanErrorKind::VertexNearConeAxis,
            Self::ApexSection { .. } => BooleanErrorKind::ApexSection,
            Self::NormalAtSplineCrease { .. } => BooleanErrorKind::NormalAtSplineCrease,
            Self::PierceLeverUnread { .. } => BooleanErrorKind::PierceLeverUnread,
            Self::EdgeCarrierUnsupported { .. } => BooleanErrorKind::EdgeCarrierUnsupported,
            Self::SplineCrossingUnsettled { .. } => BooleanErrorKind::SplineCrossingUnsettled,
            Self::PointSplitCarrierUnsupported { .. } => {
                BooleanErrorKind::PointSplitCarrierUnsupported
            }
            Self::GermEdgeCarrierUnsupported { .. } => BooleanErrorKind::GermEdgeCarrierUnsupported,
            Self::ArcLoopContainmentUnsupported { .. } => {
                BooleanErrorKind::ArcLoopContainmentUnsupported
            }
            Self::PointInFaceRefused { .. } => BooleanErrorKind::PointInFaceRefused,
            Self::InsideOutOperand { .. } => BooleanErrorKind::InsideOutOperand,
            Self::NonMaximalFaces { .. } => BooleanErrorKind::NonMaximalFaces,
            Self::CoplanarNeighbours { .. } => BooleanErrorKind::CoplanarNeighbours,
            Self::NonFiniteSectorChord { .. } => BooleanErrorKind::NonFiniteSectorChord,
            Self::UnderflowedSectorChord { .. } => BooleanErrorKind::UnderflowedSectorChord,
            Self::Escalated(_) => BooleanErrorKind::Escalated,
            Self::PoisonedCarrierDatum { .. } => BooleanErrorKind::PoisonedCarrierDatum,
            Self::TangencyUnsupported => BooleanErrorKind::TangencyUnsupported,
            Self::RimCuspArmUnbuilt { .. } => BooleanErrorKind::RimCuspArmUnbuilt,
            Self::RimOverlapArmUnbuilt { .. } => BooleanErrorKind::RimOverlapArmUnbuilt,
            Self::HeldPierceUnbuilt { .. } => BooleanErrorKind::HeldPierceUnbuilt,
            Self::InvalidInput { .. } => BooleanErrorKind::InvalidInput,
            Self::PairingMismatch { .. } => BooleanErrorKind::PairingMismatch,
            Self::SharedVertexCrossings { .. } => BooleanErrorKind::SharedVertexCrossings,
            Self::PinchRaysInAFace { .. } => BooleanErrorKind::PinchRaysInAFace,
            Self::CrossingsAlongAContactLine { .. } => BooleanErrorKind::CrossingsAlongAContactLine,
            Self::LineMaterialUnread { .. } => BooleanErrorKind::LineMaterialUnread,
            Self::VertexReadTwice { .. } => BooleanErrorKind::VertexReadTwice,
            Self::PartnerAlongFace { .. } => BooleanErrorKind::PartnerAlongFace,
            Self::TouchesItself { .. } => BooleanErrorKind::TouchesItself,
            Self::SolidsOverlap { .. } => BooleanErrorKind::SolidsOverlap,
            Self::JoinedRestUnread { .. } => BooleanErrorKind::JoinedRestUnread,
            Self::JoinedTouchUnsettled { .. } => BooleanErrorKind::JoinedTouchUnsettled,
            Self::ToolSeatUnread { .. } => BooleanErrorKind::ToolSeatUnread,
            Self::ToolFuseRefused { .. } => BooleanErrorKind::ToolFuseRefused,
            Self::NonManifoldResult { .. } => BooleanErrorKind::NonManifoldResult,
            Self::RunBetweenVertices { .. } => BooleanErrorKind::RunBetweenVertices,
            Self::ClassificationInvariant { .. } => BooleanErrorKind::ClassificationInvariant,
            Self::CrossingInsertion { .. } => BooleanErrorKind::CrossingInsertion,
            Self::CurvedPairUnsupported { .. } => BooleanErrorKind::CurvedPairUnsupported,
            Self::FallbackExtentUnsupported { .. } => BooleanErrorKind::FallbackExtentUnsupported,
            Self::SpheresMeet { .. } => BooleanErrorKind::SpheresMeet,
            Self::GermFrameUnsupported { .. } => BooleanErrorKind::GermFrameUnsupported,
            Self::GermSectionUnbuilt { .. } => BooleanErrorKind::GermSectionUnbuilt,
            Self::GermSectionOpenConic { .. } => BooleanErrorKind::GermSectionOpenConic,
            Self::NodeUnbuilt { .. } => BooleanErrorKind::NodeUnbuilt,
            Self::Euler(_) => BooleanErrorKind::Euler,
            Self::Join(_) => BooleanErrorKind::Join,
            Self::JoinUndecided(_) => BooleanErrorKind::JoinUndecided,
            Self::JoinPartnersTied => BooleanErrorKind::JoinPartnersTied,
            Self::JoinPairsTied => BooleanErrorKind::JoinPairsTied,
            Self::JoinCarrierUnsupported { .. } => BooleanErrorKind::JoinCarrierUnsupported,
            Self::CarryRefused { .. } => BooleanErrorKind::CarryRefused,
            Self::OneRecordUncertified { .. } => BooleanErrorKind::OneRecordUncertified,
            Self::ClassUnheld { .. } => BooleanErrorKind::ClassUnheld,
            Self::JoinDesync { .. } => BooleanErrorKind::JoinDesync,
            Self::Carve { .. } => BooleanErrorKind::Carve,
            Self::LineageRow { .. } => BooleanErrorKind::LineageRow,
            Self::SplitLineage(_) => BooleanErrorKind::SplitLineage,
            Self::EdgeUndescribed { .. } => BooleanErrorKind::EdgeUndescribed,
            Self::MixedSeam { .. } => BooleanErrorKind::MixedSeam,
            Self::SeamUnspanned { .. } => BooleanErrorKind::SeamUnspanned,
            Self::SeamKindUnbuilt { .. } => BooleanErrorKind::SeamKindUnbuilt,
            Self::TornComponent { .. } => BooleanErrorKind::TornComponent,
            Self::ShellWitnessExhausted { .. } => BooleanErrorKind::ShellWitnessExhausted,
            Self::CoincidentShell { .. } => BooleanErrorKind::CoincidentShell,
            Self::Containment(_) => BooleanErrorKind::Containment,
            Self::SeamOrientation { .. } => BooleanErrorKind::SeamOrientation,
            Self::ZipCorrespondence { .. } => BooleanErrorKind::ZipCorrespondence,
            Self::Merge(_) => BooleanErrorKind::Merge,
            Self::ResultInvalid { .. } => BooleanErrorKind::ResultInvalid,
            Self::UnrepresentableResult => BooleanErrorKind::UnrepresentableResult,
            Self::GraftRecertify(_) => BooleanErrorKind::GraftRecertify,
            Self::KnownRowUncertified { .. } => BooleanErrorKind::KnownRowUncertified,
            Self::Pieces(_) => BooleanErrorKind::Pieces,
            Self::Revert { .. } => BooleanErrorKind::Revert,
            Self::EdgeInFace { .. } => BooleanErrorKind::EdgeInFace,
            Self::SlitLineCrossed { .. } => BooleanErrorKind::SlitLineCrossed,
            Self::SlitFaceGlued { .. } => BooleanErrorKind::SlitFaceGlued,
            Self::CurvedFaceClosesAcrossSlit { .. } => BooleanErrorKind::CurvedFaceClosesAcrossSlit,
            Self::RecordedEdgeUngluedFace { .. } => BooleanErrorKind::RecordedEdgeUngluedFace,
            Self::CutOutlineUndecided { .. } => BooleanErrorKind::CutOutlineUndecided,
            Self::SlitFaceClosesMidSlit { .. } => BooleanErrorKind::SlitFaceClosesMidSlit,
            Self::LineWedges { .. } => BooleanErrorKind::LineWedges,
        }
    }
}

impl BooleanError {
    /// What this refusal is to a ladder over the readings it is met at
    /// ([`geom_core::ladder::Refusal`]), as each variant's docs state it,
    /// delegating to each payload's own standing where it states one.
    /// Exhaustive with no catch-all arm, so an arm added to the error
    /// states its standing here before it compiles.
    ///
    /// **A variant's class is its `[failure.taxonomy]` class**, read as
    /// [`geom_core::ladder::Refusal`] defines it once, rows 1(a) and 1(b)
    /// included. Row 2 is valid input the kernel has not built: DESIGN
    /// names such a refusal `Unsupported*`, a naming rule many of these
    /// variants predate, so a row-2 variant here is one whose doc says
    /// what is not built, whatever its name. Whether a ladder stops early
    /// never decides the class.
    ///
    /// **Its readers**, every ladder that keeps or stops on a Boolean
    /// refusal, all in the reduction (`boolean_reduce_declared_strategy`):
    /// the sectors' crescent climb (`sectors::crescent`), the slit's piece
    /// rung (`slit::pieces_hold`), the held pierces' climb
    /// (`vtxfac::faces_holding_pierce`), the vertex-on-face climb, and the
    /// overlap's boundary and corner refusals (`overlap::OverlapRefusal`).
    /// A variant raised only after the reduction (the join's output stage,
    /// the finish and the gates) reaches none of them; its standing is
    /// what it is to the Boolean's caller, and a gate refusal's is its
    /// findings' ([`Self::ResultInvalid`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for an invalid input, a kernel fault,
    /// or the coplanar merge's refusal, which no ladder reads and which is
    /// not split by cause ([`Self::Merge`]); a gate refusal any of whose
    /// findings aborts ([`crate::NotFinished::refusal`]); and each other
    /// payload's own aborts.
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        match self {
            Self::Escalated(asked) | Self::CurvedPierceEscalated { asked, .. } => {
                Ok(Refusal::Margin(asked.reading()))
            }
            Self::CoplanarNeighbours { offset: diag, .. } => Ok(Refusal::Margin(*diag)),
            Self::SplineCrossingUnsettled { why, .. } => why.refusal(),
            Self::PointInFaceRefused { refusal, .. } => refusal.refusal(),
            Self::Containment(e) => e.refusal(),
            Self::ClassUnheld { refusal } => Ok(refusal.refusal()),
            Self::ApexSection { reading, .. } => reading.refusal(),
            Self::Join(j) => j.error().refusal(),
            Self::SolidsOverlap {
                unread: Some(why), ..
            } => why.refusal(),
            Self::ToolFuseRefused { why } => match why.as_ref() {
                ToolFuseRefusal::Step(error)
                | ToolFuseRefusal::Unread { error, .. }
                | ToolFuseRefusal::Class { error, .. } => error.refusal(),
                ToolFuseRefusal::Holding { .. } | ToolFuseRefusal::Touch { .. } => {
                    Ok(Refusal::Limit)
                }
            },
            Self::JoinedRestUnread { why, .. } => why.refusal(),
            Self::JoinedTouchUnsettled { finding, .. } => {
                Ok(finding.refusal().unwrap_or(Refusal::Limit))
            }
            Self::ResultInvalid { findings } => findings.refusal(),
            Self::ShellWitnessExhausted { first_in_band, .. } => first_in_band
                .as_ref()
                .map_or(Ok(Refusal::InBand), PointInSolidError::refusal),
            Self::JoinPartnersTied | Self::JoinPairsTied => Ok(Refusal::InBand),
            Self::JoinUndecided(u) => u.refusal(),
            Self::LineMaterialUnread { why, .. } => Ok(match why {
                LineUnread::Along | LineUnread::NoReference => Refusal::Limit,
                LineUnread::Unplaced | LineUnread::EdgeByLine | LineUnread::Contradicted => {
                    Refusal::InBand
                }
            }),
            Self::VertexReadTwice { in_band, .. } => Ok(if in_band.is_some() {
                Refusal::InBand
            } else {
                Refusal::Limit
            }),
            Self::EdgeUndescribed { fitted: true, .. } => Ok(Refusal::Limit),
            Self::OneRecordUncertified { source } if source.past_the_class_reading() => {
                Ok(Refusal::Limit)
            }
            Self::KnownRowUncertified { error, .. } => {
                // reads-at: build — a known row is certified at the Boolean that built it
                error.standing(geom_brep::recourse::Reading::Build)
            }
            Self::EdgeUndescribed {
                fitted: false,
                cause,
                ..
            } => crate::merge_faces::undescribed_standing(cause.as_deref()),
            Self::EdgeInFace { gap, .. } if gap.is_defect() => Err(Aborts),
            Self::EdgeInFace { .. } => Ok(Refusal::Limit),
            // A cap reached reading the section is never "not yet".
            Self::GermSectionUnbuilt { why, .. } => Ok(if why.ran_out().is_some() {
                Refusal::Unsettled
            } else {
                Refusal::Limit
            }),
            Self::CrossingAtConeApex { .. }
            | Self::NormalAtConeApex { .. }
            | Self::VertexNearConeAxis { .. } => Ok(Refusal::of_apex()),
            Self::NormalAtSplineCrease { reading, .. } => Ok(Refusal::of_crease(*reading)),
            Self::CurvedSectorSideUnsupported { .. }
            | Self::CurvedPierceUnsupported { .. }
            | Self::CrossingNotStored { .. }
            | Self::JunctionEndUnread { .. }
            | Self::CurvedBooleanUnsupported { .. }
            | Self::VertexPairAtConeApex { .. }
            | Self::PierceLeverUnread { .. }
            | Self::EdgeCarrierUnsupported { .. }
            | Self::PointSplitCarrierUnsupported { .. }
            | Self::GermEdgeCarrierUnsupported { .. }
            | Self::ArcLoopContainmentUnsupported { .. }
            | Self::NonFiniteSectorChord { .. }
            | Self::UnderflowedSectorChord { .. }
            | Self::TangencyUnsupported
            | Self::RimCuspArmUnbuilt { .. }
            | Self::RimOverlapArmUnbuilt { .. }
            | Self::HeldPierceUnbuilt { .. }
            | Self::SharedVertexCrossings { .. }
            | Self::PinchRaysInAFace { .. }
            | Self::CrossingsAlongAContactLine { .. }
            | Self::PartnerAlongFace { .. }
            | Self::CurvedPairUnsupported { .. }
            | Self::FallbackExtentUnsupported { .. }
            | Self::SpheresMeet { .. }
            | Self::GermFrameUnsupported { .. }
            | Self::GermSectionOpenConic { .. }
            | Self::NodeUnbuilt { .. }
            | Self::JoinCarrierUnsupported { .. }
            | Self::Revert { .. }
            | Self::SlitLineCrossed { .. }
            | Self::SlitFaceGlued { .. }
            | Self::CurvedFaceClosesAcrossSlit { .. }
            | Self::RecordedEdgeUngluedFace { .. }
            | Self::CutOutlineUndecided { .. }
            | Self::SlitFaceClosesMidSlit { .. }
            | Self::LineWedges { .. }
            | Self::TouchesItself { .. }
            | Self::SolidsOverlap { unread: None, .. }
            | Self::ToolSeatUnread { .. }
            | Self::RunBetweenVertices { .. }
            | Self::SeamKindUnbuilt { .. } => Ok(Refusal::Limit),
            Self::SeamUnspanned { spent, .. } => Ok(geom_brep::recourse::span_standing(*spent)),
            Self::Band(_)
            | Self::NonManifoldResult { .. }
            | Self::UnrepresentableResult
            | Self::InsideOutOperand { .. }
            | Self::NonMaximalFaces { .. }
            | Self::PoisonedCarrierDatum { .. }
            | Self::InvalidInput { .. }
            | Self::PairingMismatch { .. }
            | Self::ClassificationInvariant { .. }
            | Self::CrossingInsertion { .. }
            | Self::Euler(_)
            | Self::CarryRefused { .. }
            | Self::OneRecordUncertified { .. }
            | Self::JoinDesync { .. }
            | Self::Carve { .. }
            | Self::LineageRow { .. }
            | Self::SplitLineage(_)
            | Self::MixedSeam { .. }
            | Self::TornComponent { .. }
            | Self::CoincidentShell { .. }
            | Self::SeamOrientation { .. }
            | Self::ZipCorrespondence { .. }
            | Self::Merge(_)
            | Self::GraftRecertify(_)
            | Self::Pieces(_) => Err(Aborts),
        }
    }
}

/// The raise of a reading whose family asks one question: the question is
/// its key's own ([`refusal_routes::OneQuestion`]).
impl<D: refusal_routes::OneQuestion> From<geom_core::Escalation<D>> for BooleanError {
    fn from(escalation: geom_core::Escalation<D>) -> Self {
        AskedReading::of(escalation).raise()
    }
}

impl From<BandError> for BooleanError {
    fn from(e: BandError) -> Self {
        Self::Band(e)
    }
}

impl From<EulerOpError> for BooleanError {
    fn from(e: EulerOpError) -> Self {
        Self::Euler(e.from_driver())
    }
}

/// What the spline arm could not settle, as a clause for
/// [`BooleanError::SplineCrossingUnsettled`]'s sentence.
fn unsettled_crossing(why: geom_brep::roots::Unsettled) -> std::borrow::Cow<'static, str> {
    use geom_brep::roots::Unsettled as U;
    std::borrow::Cow::Borrowed(match why {
        U::Tangency => {
            "it comes within the tolerance of the face without a crossing the Boolean can \
             tell apart: it touches the face, runs along it, or crosses it more than once \
             within the tolerance"
        }
        U::Floor => {
            "it comes too near the face for the Boolean to resolve whether or where it \
             crosses: it may touch the face, run along it, or cross it more than once"
        }
        U::Crease => "it meets the face at a corner of the spline",
        U::Meter { .. } => {
            "a crossing it located cannot be placed on the face, or inside the edge, to \
             within the tolerance"
        }
        U::Spent(cap) => {
            return std::borrow::Cow::Owned(format!(
                "its crossings could not all be read, since {cap}"
            ));
        }
        U::Exhausted => "its crossings could not be counted within the walk's budget",
        U::Resolvent | U::CountDisagrees { .. } => "the count of its crossings did not certify",
        U::AtApex => "it meets the face within the tolerance of a cone's apex",
        U::Degenerate => "it runs along a ruling of the face",
        U::Reach => {
            "where the crossing lies along the edge is known only to a stretch that reaches a \
             boundary of the face, or another crossing, or has no bound (a crossing at so \
             shallow an angle that the stretch is long): move the edge off that boundary, or \
             steepen the crossing"
        }
        U::KernelLimit => {
            "the kernel cannot read whether it lies on the face to within the tolerance"
        }
    })
}

/// Which of the Boolean's surgeries a [`BooleanError::Carve`] refused in.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names
/// this rung; the disposition table cites this paragraph as its home).
/// A Rust caller can already name and match it — `pncad` re-exports
/// `topo` whole — and every step is a kernel defect that ends in one
/// ending: the step says where in the Boolean a bug report should look,
/// and no caller has a different recourse for one step than another.
///
/// **The falsifier is a caller that acts on the step by itself**: a
/// driver that retries or re-poses on `Recut` and not on `Kept`. Then
/// carry it and delete this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarveStep {
    /// An operand's kept component, carved out of its cut clone.
    Kept(Operand),
    /// The kept first operand's component, which the second's is
    /// grafted into.
    Combine,
    /// Operands whose boundaries do not cross: each one's kept shells.
    Fallback,
}

impl CarveStep {
    /// The step, as the clause that opens the refusal's sentence.
    fn clause(self) -> String {
        match self {
            Self::Kept(operand) => format!(
                "while the kept part of the {} solid was cut out",
                operand_word(operand)
            ),
            Self::Combine => "while the kept parts were put together".to_owned(),
            Self::Fallback => {
                "while the kept shells of solids that do not cross were taken".to_owned()
            }
        }
    }

    /// The refusal of this step for what the surgery found.
    pub(in crate::boolean) fn refused(self, error: impl Into<crate::CarveError>) -> BooleanError {
        BooleanError::Carve {
            step: self,
            error: error.into(),
        }
    }
}

/// How a refusal names an operand to the person who built it: by its
/// place in the operation, never by the enum spelling.
fn operand_word(operand: Operand) -> &'static str {
    match operand {
        Operand::A => "first",
        Operand::B => "second",
    }
}

/// The operation, as the noun a refusal sentence uses.
fn op_noun(op: BooleanOp) -> &'static str {
    match op {
        BooleanOp::Union => "union",
        BooleanOp::Intersect => "intersection",
        BooleanOp::Subtract => "subtraction",
    }
}

impl BooleanError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use geom_brep::recourse::read_at;
        let ended = |ending: Option<String>| ending.map(|e| format!(". {e}")).unwrap_or_default();
        match self {
            // The band's own refusal names itself and carries its recourse.
            Self::Band(e) => write!(f, "{e}"),
            // No operand is named: the raise sites disagree on whether
            // `operand` is the face's own operand or the operand of the
            // edge that met it.
            Self::CurvedBooleanUnsupported { kind, .. } => write!(
                f,
                "the Boolean cannot yet work out where one solid's {} face meets the \
                 face of the other solid it runs into: that pairing of faces is not \
                 supported yet. {}",
                kind.word(),
                meeting_recourse(kind.word()),
            ),
            Self::JunctionEndUnread {
                operand,
                gap: JunctionEndGap::NoLane { curve, surface },
                ..
            } => write!(
                f,
                "an edge of the {} operand ends on a rim where its face and a face of the other \
                 join smoothly, and the Boolean cannot yet read how a {} edge leaves a \
                 {} face there. There is no way through this in the kernel yet",
                operand_word(*operand),
                curve.name(),
                surface.word(),
            ),
            Self::JunctionEndUnread {
                operand,
                gap: JunctionEndGap::Window,
                ..
            } => write!(
                f,
                "an edge of the {} operand ends on a rim where its face and a face of the other \
                 join smoothly, and the Boolean cannot find a stretch past its end where the \
                 edge clearly leaves the other face's surface. Turning the parts so the edge \
                 leaves the rim more steeply, or ends farther from where the two faces curve \
                 alike across it, may let it through",
                operand_word(*operand),
            ),
            Self::JunctionEndUnread {
                operand,
                gap: JunctionEndGap::OpposedStretches,
                ..
            } => write!(
                f,
                "an edge of the {} operand ends on a rim where its face and a face of the other \
                 join smoothly, at a point where two stretches of that join meet running opposite \
                 ways, and the Boolean cannot read which side of the rim the edge leaves on. There \
                 is no way through this in the kernel yet",
                operand_word(*operand),
            ),
            Self::JunctionEndUnread {
                operand,
                gap: JunctionEndGap::ReflexCorner,
                ..
            } => write!(
                f,
                "an edge of the {} operand ends on a rim where its face and a face of the other \
                 join smoothly, at the point where that join stops, and the other face turns \
                 there through more than a straight angle (or not clearly less), so the Boolean \
                 cannot read that the edge leaves it. Moving the edge's end off that corner, or \
                 the corner off the rim, may let it through",
                operand_word(*operand),
            ),
            Self::JunctionEndUnread {
                operand,
                gap: JunctionEndGap::NearBoundary,
                ..
            } => write!(
                f,
                "an edge of the {} operand ends on a rim where its face and a face of the other \
                 join smoothly, and another edge or a lone vertex of the other face lies too \
                 near that end for the Boolean to read that the edge leaves that face there. \
                 Making the other face longer past the rim, or moving the edge's end away from \
                 that edge or vertex, may let it through",
                operand_word(*operand),
            ),
            Self::JunctionEndUnread {
                operand,
                gap: JunctionEndGap::Closed,
                ..
            } => write!(
                f,
                "a closed edge of the {} operand runs through a rim where its face and a face of \
                 the other join smoothly, and the Boolean cannot find a stretch past the edge's \
                 end where it clearly leaves the other face's surface. There is no way through \
                 this in the kernel yet",
                operand_word(*operand),
            ),
            Self::CurvedPierceUnsupported {
                operand,
                trim: Some(trim),
                ..
            } => write!(
                f,
                "an edge of the {} operand crosses a face of the other operand within the \
                 input tolerance of that face's boundary: {}. {}",
                operand_word(*operand),
                trim.said(),
                geom_core::MOVE_RECOURSE,
            ),
            Self::CurvedPierceUnsupported { operand, .. } => write!(
                f,
                "an edge of the {} operand touches or crosses a face of the \
                 other operand away from that face's edges, and the Boolean cannot yet \
                 settle where or whether it passes through. Recourse: \
                 {}",
                operand_word(*operand),
                geom_core::COINCIDENCE_RECOURSE,
            ),
            Self::CrossingNotStored { operand, why, .. } => write!(
                f,
                "an edge crosses a face of the {} operand at a point the Boolean found by \
                 search and could not keep: {}. There is no way through this in the kernel \
                 yet",
                operand_word(*operand),
                why.said(),
            ),
            Self::CurvedPierceEscalated { operand, asked, .. } => write!(
                f,
                "at an edge of the {} operand against a curved face of the other, {}",
                operand_word(*operand),
                asked.decision().written(asked, at)
            ),
            Self::CrossingAtConeApex { operand, .. } => write!(
                f,
                "an edge of the {} operand meets a cone face of the other operand at \
                 the cone's tip, where the face has no direction to cross it by. \
                 Recourse: move the parts so the edge clearly passes the tip",
                operand_word(*operand),
            ),
            Self::NormalAtConeApex { operand, .. } => write!(
                f,
                "a corner of one part sits at the tip of a cone face of the {} operand, \
                 where the face has no direction to read the other part's side by. \
                 Recourse: move the parts so nothing meets the cone's tip",
                operand_word(*operand),
            ),
            Self::VertexPairAtConeApex { operand, .. } => write!(
                f,
                "the tip of a cone face of the {} operand meets a vertex of the other part \
                 (a corner, a wedge's edge or another cone's tip) in a way the kernel cannot \
                 yet read around the tip. Recourse: move the parts so the tip is clear of it",
                operand_word(*operand),
            ),
            Self::ApexSection { reading, .. } => write!(
                f,
                "a face of one part passes through the tip of a cone face of the other, \
                 and {}. Recourse: move the parts so the face passes clear of the cone's \
                 tip, or through it clearly across the cone",
                reading.what(),
            ),
            Self::VertexNearConeAxis { operand, .. } => write!(
                f,
                "a corner of a cone face of the {} operand lies so near the cone's tip \
                 that the face's direction there cannot be read at this tolerance. \
                 Recourse: move the parts so the corner lies clear of the cone's tip, \
                 or tighten the tolerance",
                operand_word(*operand),
            ),
            Self::NormalAtSplineCrease { operand, .. } => write!(
                f,
                "a corner of one part sits on a crease or a pinch of a curved face of \
                 the {} operand, where the face has no single direction to read the \
                 other part's side by. Recourse: move the parts so the corner lies \
                 clear of the crease",
                operand_word(*operand),
            ),
            Self::PierceLeverUnread { operand, cause, .. } => write!(
                f,
                "a corner of one part sits on a curved face of the {} operand whose bend \
                 near the corner could not be bounded ({}), so the other part's side of \
                 it is not read. Recourse: move the parts so the corner lies clear of \
                 the face's creases and pinches",
                operand_word(*operand),
                match cause {
                    geom_brep::ChartArmRefusal::PatchBound =>
                        "the face's curvature bound refuses its whole surface",
                    geom_brep::ChartArmRefusal::CreaseWithinReach => "a crease lies nearby",
                    geom_brep::ChartArmRefusal::Unbounded =>
                        "the face's bend at the corner has no bound",
                    geom_brep::ChartArmRefusal::Poisoned =>
                        "the corner's position or its reach is not a finite number, or not one \
                         the scalar certifies",
                },
            ),
            Self::CurvedSectorSideUnsupported { verdict } => write!(
                f,
                "where an edge pierces a curved face, the Boolean cannot be sure which \
                 side of the face the material is on: {}{}",
                match verdict {
                    geom_brep::recourse::Refused::Zero(_) => {
                        "a direction leaving the pierce point runs too close to tangent to \
                         the face, or along too short an edge, for this tolerance to tell"
                    }
                    geom_brep::recourse::Refused::Negative { .. } => {
                        "the face bends away over the edge's length by more than the edge \
                         departs from it"
                    }
                },
                ended(at.map(|at| refusal_routes::PIERCE_CURVATURE.recourse(verdict.arm(), at)))
            ),
            Self::EdgeCarrierUnsupported { operand, site, .. } => write!(
                f,
                "an edge of the {} operand is a spiric or spline (NURBS) curve, and the \
                 Boolean cannot yet {}. Recourse: {CONIC_EDGES_RECOURSE}",
                operand_word(*operand),
                site.clause(),
            ),
            Self::SplineCrossingUnsettled { operand, why, .. } => write!(
                f,
                "an edge of the {} operand meets a face of the other, one of the two a \
                 spline (NURBS), where the Boolean cannot count its crossings: {}. \
                 Recourse: move the \
                 parts so that edge crosses the face cleanly or stays clear of it",
                operand_word(*operand),
                unsettled_crossing(*why),
            ),
            Self::PointSplitCarrierUnsupported { operand, .. } => write!(
                f,
                "a spline (NURBS) edge of the {} operand has to be split where the \
                 solids meet, and the Boolean cannot find a point's parameter on a \
                 spline. Recourse: move the parts so that edge does not meet the other \
                 solid",
                operand_word(*operand),
            ),
            Self::GermEdgeCarrierUnsupported {
                operand,
                closed: false,
                ..
            } => write!(
                f,
                "an edge of each solid runs between the same two points, and the Boolean \
                 cannot tell that the two are one curve: the {} operand's edge is neither a \
                 line nor a circle, and it does not read as the other's from end to end. \
                 Recourse: move the parts so those edges do not run together",
                operand_word(*operand),
            ),
            Self::GermEdgeCarrierUnsupported {
                operand,
                closed: true,
                ..
            } => write!(
                f,
                "a closed edge of the {} operand touches the other solid at its one vertex, \
                 and the Boolean cannot read whether the edge lies on the faces it touches \
                 there: their surface and its curve are a pair it does not read. Recourse: \
                 move the parts so the edge's vertex does not touch the other solid",
                operand_word(*operand),
            ),
            // No operand is named, for the same reason as above: some
            // raise sites carry the operand of the edge being placed, not
            // of the face whose loop has no walk.
            Self::ArcLoopContainmentUnsupported { cause, .. } => write!(
                f,
                "the Boolean cannot yet tell what lies inside a flat face whose outline \
                 has a {} edge near the point it asked about, so it refuses rather than \
                 guess. Recourse: {CONIC_OUTLINE_RECOURSE}",
                cause.carrier.word()
            ),
            // `ContainError`'s own text names the loop by arena key; the
            // arms the reduction carries are re-worded for a user here,
            // and a curved chart read's refusal is the solid door's text.
            Self::PointInFaceRefused {
                operand, refusal, ..
            } => {
                let operand = operand_word(*operand);
                let preamble = format_args!(
                    "the Boolean cannot tell which side of a face of the {operand} solid a \
                     point lies on"
                );
                match refusal {
                    ContainError::EmptyLoop(_) => write!(
                        f,
                        "{preamble}: one of the face's loops is a single point or not \
                         drawn yet, so it bounds no region"
                    ),
                    ContainError::LoopUnreadable(_) => write!(
                        f,
                        "{preamble}: one of the face's loops could not be walked as an \
                         outline (a whole-turn construction circle, or an arc wound past a \
                         full turn, is one it cannot read)"
                    ),
                    ContainError::RayExhausted(_)
                    | ContainError::Curved(PointInSolidError::RegionRayExhausted { .. }) => {
                        write!(f, "{preamble}: {}", crate::ray_walk::NoRaySettled)
                    }
                    ContainError::Uncrossable(u) => {
                        write!(f, "{preamble}: {u}. Recourse: {CONIC_OUTLINE_RECOURSE}")
                    }
                    ContainError::ArcEndClearOfCorners(gaps) => write!(
                        f,
                        "{preamble}: the point lies at an arc's end clear of its corners: \
                         {gaps}. Recourse: {}",
                        placement_lever(Some(ContainDecision::ArcEnd))
                    ),
                    ContainError::Curved(e) => write!(f, "the Boolean {}", read_at(e, at)),
                    ContainError::Escalated { .. } | ContainError::StaleFace(_) => {
                        write!(f, "{preamble}: {}", read_at(refusal, at))
                    }
                }
            }
            Self::InsideOutOperand { operand, .. } => write!(
                f,
                "the {} operand {}",
                operand_word(*operand),
                crate::validate::INSIDE_OUT_REFUSAL,
            ),
            Self::NonMaximalFaces { operand, .. } => write!(
                f,
                "the {} operand has two neighbouring faces that lie on one surface, so \
                 the Boolean refuses it. Recourse: merge those faces first \
                 (merge_coplanar_faces)",
                operand_word(*operand),
            ),
            Self::CurvedPairUnsupported {
                site: PairRefusalSite::InteriorLoopGuard,
                op,
                operand,
                kind,
                other_kind,
                ..
            } => write!(
                f,
                "the {} operand's {} face may meet the {} operand's {} face along a closed \
                 curve that crosses no edge of either solid, and the Boolean{} cannot yet \
                 see such a meeting, so it refuses rather than guess. Recourse: move the \
                 parts so every place they meet crosses an edge of one of them, or so the \
                 {} face stays clear of the other solid",
                operand_word(*operand),
                kind.word(),
                operand_word(operand.other()),
                other_kind.word(),
                op.map_or(String::new(), |op| format!(" {}", op_noun(op))),
                kind.word(),
            ),
            Self::CurvedPairUnsupported {
                site: PairRefusalSite::ScrewStand,
                operand,
                other_kind,
                ..
            } => write!(
                f,
                "a screw's wall of the {} operand may meet the {} operand's {} face, and the \
                 Boolean can only cut such a wall square to the screw's axis so far. Recourse: \
                 {}",
                operand_word(*operand),
                operand_word(operand.other()),
                other_kind.word(),
                match other_kind {
                    geom::SurfaceKind::Cylinder =>
                        "draw a shank or a hole about the thread's axis wider than the thread's \
                         crest, or thinner than its root, by a thousandth of its radius or more, \
                         or keep it clear of the thread's whole length",
                    geom::SurfaceKind::Plane =>
                        "turn or trim the other part so that its flat faces at the thread are \
                         square to the axis, or keep that face clear of the thread's whole length",
                    geom::SurfaceKind::Cone
                    | geom::SurfaceKind::Sphere
                    | geom::SurfaceKind::Spheroid
                    | geom::SurfaceKind::Torus
                    | geom::SurfaceKind::Spindle
                    | geom::SurfaceKind::EllipticCylinder =>
                        "end the thread short of that face, or keep the face clear of the \
                         thread's whole length",
                    geom::SurfaceKind::Nurbs | geom::SurfaceKind::Approx =>
                        "sweep two threads that meet as one, or keep the other part's curved face \
                         farther from the whole of the thread",
                },
            ),
            Self::CurvedPairUnsupported {
                op,
                operand,
                kind,
                other_kind,
                ..
            } => write!(
                f,
                "the {} operand's {} face may meet the {} operand's {} face, and the \
                 Boolean{} cannot yet work out where such a face meets another solid. \
                 {}",
                operand_word(*operand),
                kind.word(),
                operand_word(operand.other()),
                other_kind.word(),
                op.map_or(String::new(), |op| format!(" {}", op_noun(op))),
                meeting_recourse(kind.word()),
            ),
            // No operand is named: the raise sites pass the operand being
            // scanned, which is not always the one whose face the refusal cites.
            Self::FallbackExtentUnsupported { what, .. } => write!(
                f,
                "the solids' boundaries do not cross, and the Boolean cannot be sure \
                 whether one lies inside the other ({what}). {}",
                refusal_routes::EXTENT_LEVER,
            ),
            // No operand is named, as the scan's other refusals name none.
            Self::SpheresMeet { verdict, .. } => write!(
                f,
                "the two solids' spheres {}, and where they meet lies off every edge of both \
                 solids, so the Boolean finds no crossing to join them along{}",
                match verdict {
                    geom_brep::recourse::Refused::Zero(_) => {
                        "touch within the tolerance, the smaller inside the larger"
                    }
                    geom_brep::recourse::Refused::Negative { .. } => "cross",
                },
                ended(at.map(|at| refusal_routes::SPHERES.recourse(verdict.arm(), at)))
            ),
            Self::GermSectionUnbuilt {
                a_kind,
                b_kind,
                why,
                ..
            } => write!(
                f,
                "the Boolean cannot build the section where the first operand's {} face meets \
                 the second operand's {} face: {}",
                a_kind.word(),
                b_kind.word(),
                read_at(why, at),
            ),
            Self::GermFrameUnsupported { a_kind, b_kind, .. } => write!(
                f,
                "the Boolean cannot yet trace where the first operand's {} face meets \
                 the second operand's {} face, so it refuses rather than guess. {}",
                a_kind.word(),
                b_kind.word(),
                meeting_recourse(a_kind.word()),
            ),
            Self::GermSectionOpenConic { conic, .. } => write!(
                f,
                "a flat face of one part cuts a cone face of the other along a curve \
                 that never closes ({}), and the Boolean cannot yet write its arc there. \
                 Recourse: tilt the parts so the flat face cuts the cone all the \
                 way round, or keep it clear of the cone face",
                conic.named(),
            ),
            Self::NodeUnbuilt { why, .. } => {
                let (where_, recourse) = match why {
                    NodeWhy::CurvedNeighbour(_) => (
                        "where they cross, which a curved face of either part other than its \
                         wall meets",
                        "move or turn the parts so that no curved face of either part beside \
                         its wall stands at a crossing point",
                    ),
                    NodeWhy::TangentNeighbour(_) => (
                        "where they cross, which a flat face of either part touches there",
                        "move or turn the parts so that no flat face of either part lies \
                         tangent to the walls at a crossing point",
                    ),
                    NodeWhy::Corner(_) => (
                        "where they cross, which a corner of either part meets",
                        "move or turn the parts so that no corner of either part stands at \
                         a crossing point",
                    ),
                    NodeWhy::EdgesInOneSector(_) => (
                        "where they cross, which two edges of the parts leave between the same \
                         two curves",
                        "move or turn the parts so that fewer edges of either part meet at a \
                         crossing point",
                    ),
                    NodeWhy::TangentRims(_) => (
                        "where they cross, which both parts' rims leave tangent to each other",
                        "move or turn the parts so that their rims at a crossing point leave \
                         it in different directions",
                    ),
                    NodeWhy::CoplanarCaps => (
                        "where they cross, at which both parts end their walls in one flat \
                         face",
                        "move or turn the parts so that their flat ends at a crossing point \
                         do not lie in one plane",
                    ),
                    NodeWhy::TwoVertices(_) => (
                        "where they cross, which two corners of one part meet",
                        "move or turn the parts so that each crossing point holds at most one \
                         corner of each part",
                    ),
                    NodeWhy::ContactsPastNode(_) => (
                        "where they cross, at a corner of either part that also touches \
                         elsewhere",
                        "move or turn the parts so that a corner standing at a crossing point \
                         touches the other part there alone",
                    ),
                    NodeWhy::UntaggedBoundary(_) => (
                        "where they cross, on an edge of either part it found no crossing of",
                        "move or turn the parts so that no edge or corner of either part \
                         stands at a crossing point",
                    ),
                    NodeWhy::Unplaced(_) => (
                        "where they cross, which it cannot place inside or outside a face of \
                         either part",
                        "move or turn the parts so that each crossing point lies clearly \
                         inside a face of both parts or outside one of them",
                    ),
                    NodeWhy::GermOnNode => (
                        "where they cross, which an edge of the other part meets",
                        "move or turn the parts so that no edge of either part meets the \
                         other's curved face at a crossing point",
                    ),
                    NodeWhy::EdgeAlongBranch(_) => (
                        "where they cross, which an edge of either part leaves along one of \
                         the curves",
                        "move or turn the parts so that no edge of either part runs along \
                         the other's wall from a crossing point",
                    ),
                    NodeWhy::SeamRaysUnparted => {
                        return write!(
                            f,
                            "two faces meet along a curve that crosses itself at a point where \
                             its two branches all but touch, and the Boolean cannot yet tell \
                             which way the seam closing there runs. Recourse: move or turn the \
                             parts so that the branches cross at a clearer angle"
                        );
                    }
                };
                write!(
                    f,
                    "two curved faces are tangent where the curves they meet along cross \
                     each other, and the Boolean cannot yet build a point {where_}. \
                     Recourse: {recourse}"
                )
            }
            Self::NonFiniteSectorChord { .. } => write!(
                f,
                "a direction the Boolean measures where the solids meet has no finite \
                 length \u{2014} its components overflow, or one of them is not a \
                 number. Recourse: {}",
                geom_core::RANGE_ENDING
            ),
            Self::UnderflowedSectorChord { .. } => write!(
                f,
                "a direction the Boolean measures where the solids meet is too small \
                 for its length to be represented, so it measures exactly zero; no \
                 tolerance reaches this. {}",
                geom_core::RANGE_ENDING
            ),
            Self::Escalated(asked) => write!(f, "{}", asked.decision().written(asked, at)),
            Self::CoplanarNeighbours {
                operand, offset, ..
            } => write!(
                f,
                "two neighbouring faces of the {} operand lie on one plane, or nearly ({}). {}",
                operand_word(*operand),
                offset.payload(),
                refusal_routes::neighbour_ending(offset)
            ),
            Self::PoisonedCarrierDatum {
                pair: [(a, _), (b, _)],
                datum,
                ..
            } => {
                let faces = if a == b {
                    format!("two faces of the {} operand", operand_word(*a))
                } else {
                    "a face of each operand".to_owned()
                };
                match datum {
                    PoisonedDatum::Normal => {
                        write!(
                            f,
                            "{faces} are compared on a plane normal that is not finite"
                        )?;
                    }
                    PoisonedDatum::Coincidence => write!(
                        f,
                        "the coincidence of {faces} is measured on a datum that is not finite"
                    )?,
                }
                write!(
                    f,
                    ", so the faces describe no shape to compare. {}",
                    geom_core::KERNEL_OR_FILE_DEFECT_ENDING
                )
            }
            Self::TangencyUnsupported => write!(
                f,
                "a glued tangency lies outside the envelope this op's classification acts \
                 on (the closed-form witness lane — plane×cylinder along a ruling, parallel \
                 cylinders — or a rim circle the two faces share, as a smooth seam) — the pair \
                 is refused at the door rather than ignored inside"
            ),
            Self::RimCuspArmUnbuilt { pair, .. } => write!(
                f,
                "the faces glued {} meet along a rim circle with their outward normals \
                 opposed, and the Boolean cannot yet build that junction: it has no \
                 tangent locus for these two surfaces. There is no way through this in \
                 the kernel yet",
                pair.class.name()
            ),
            Self::RimOverlapArmUnbuilt {
                faces: [(_, ka), (_, kb)],
            } => write!(
                f,
                "a {} face of the first operand and a {} face of the second end on one rim \
                 and leave it on the same side, one running into the other beside it, and \
                 the Boolean cannot yet build that overlap. Recourse: bend one part the other \
                 way, so that its face leaves the rim away from the other part",
                ka.word(),
                kb.word()
            ),
            Self::HeldPierceUnbuilt {
                operand,
                kind,
                pierced_kind,
                placed,
                ..
            } => write!(
                f,
                "a solid of the {} operand has an edge lying in a {} face of another of its \
                 solids, and a {} face of the other operand crosses both there{}. Recourse: \
                 join that solid to the other operand first, cut any hole in that face after \
                 this join, or move the edge off the face",
                operand_word(*operand),
                kind.word(),
                pierced_kind.word(),
                if *placed {
                    "; the Boolean cannot build a vertex on that face"
                } else {
                    " (or may: the Boolean cannot read that face's outline there)"
                },
            ),
            Self::InvalidInput { operand, what } => write!(
                f,
                "an input on the {} operand is invalid: {what}",
                operand_word(*operand)
            ),
            Self::PairingMismatch { a_vertex, b_vertex } => write!(
                f,
                "null-edge pairing mismatch at vertex pair \
                 ({a_vertex}, {b_vertex}): two surviving crossing-record pairs cross in \
                 one neighborhood, or a run's side codes disagree at its ends (the 15.11 \
                 invariant's guarded refusal)"
            ),
            Self::SharedVertexCrossings { operand, .. } => write!(
                f,
                "a corner of the {} solid meets a point where the other solid holds \
                 several corners that only touch each other, and \
                 cuts into more than one of them in a way the Boolean cannot yet join. \
                 There is no way through this in the kernel yet",
                operand_word(*operand)
            ),
            Self::PinchRaysInAFace { operand, .. } => write!(
                f,
                "the {} solid has corners that touch along a line lying in a face of \
                 the other solid, in a way the Boolean cannot yet join. There is no \
                 way through this in the kernel yet",
                operand_word(*operand)
            ),
            Self::CrossingsAlongAContactLine { .. } => write!(
                f,
                "the solids meet along a line where pieces of one or both touch, and \
                 they cut into each other there across more than one piece, which the \
                 Boolean cannot yet join. Recourse: apply the operation to the pieces \
                 before they are joined to each other, or move one solid so its edges \
                 leave the line"
            ),
            Self::LineMaterialUnread { why, .. } => write!(
                f,
                "one line runs along the boundary of both solids at a point where they meet, \
                 and {}, so which side of the other solid a face there leaves on is unread. \
                 Recourse: part the faces about that line by more than ε_input (K·ε)",
                match why {
                    LineUnread::Along => {
                        "a face's edge runs along that line, or onto two faces of the other \
                         solid at once"
                    }
                    LineUnread::Unplaced => {
                        "one solid's faces about it lie within ε_input of each other or of the \
                         other solid's"
                    }
                    LineUnread::EdgeByLine => {
                        "a face's edge leaves the shared vertex too close to that line for \
                         its end direction to place"
                    }
                    LineUnread::Contradicted => {
                        "a face's edge reads on one side of a face of the other solid along \
                         itself and on the other at its end"
                    }
                    LineUnread::NoReference => {
                        "the other solid's faces about it give no direction to read that side \
                         by"
                    }
                }
            ),
            Self::VertexReadTwice {
                operand,
                reads,
                in_band: Some(_),
                ..
            } => write!(
                f,
                "a corner of the {} solid lands where {}, and one of its edges lies within \
                 the input tolerance (ε_input, K·ε) of a face of the other solid there, or of \
                 a line two of those faces meet in, so which side of the other solid that \
                 edge leaves on is unread. The Boolean classes every edge of the corner \
                 against the other solid there at once, or none. Recourse: move the parts so \
                 each edge of that corner lies clearly on or clearly off each face of the \
                 other solid at that point, by more than ε_input",
                operand_word(*operand),
                match reads[0] {
                    SectorRead::Pierce(_) =>
                        "it touches a face of the other solid beside a \
                                              corner of it",
                    SectorRead::Pair(_) =>
                        "two or more corners of the other solid meet at one \
                                            point",
                }
            ),
            Self::VertexReadTwice { operand, reads, .. } => write!(
                f,
                "a corner of the {} solid lands where the other solid touches itself \
                 ({}), and the Boolean cannot yet classify one corner against both. \
                 Recourse: apply the operation to each piece of the other solid that \
                 touches there, then combine the results",
                operand_word(*operand),
                match reads[1] {
                    SectorRead::Pierce(_) => "two of its faces meet there",
                    SectorRead::Pair(_) => "a corner of it rests on one of its faces",
                }
            ),
            Self::PartnerAlongFace { operand, along, .. } => write!(
                f,
                "a corner of the {} solid touches a face of the other solid beside one of \
                 its corners lying along that face ({}), on it or within ε_input (K·ε), so \
                 which side of the face that solid lies on is unread. Recourse: lift that \
                 corner's edges off the face by more than ε_input, or move the corners apart",
                operand_word(*operand),
                match along {
                    AlongFace::Curved => "the face is curved",
                    AlongFace::FaceOnFace => "a face of it on that face",
                    AlongFace::Flush => "a face of the first corner on that face",
                    AlongFace::FacesInOnePlane => "a face of each corner in one plane",
                }
            ),
            Self::TouchesItself {
                operand, record, ..
            } => {
                write!(
                    f,
                    "the result would be one solid touching itself over an area, where pieces \
                     of the {} solid rest on each other",
                    operand_word(*operand),
                )?;
                if let Some(record) = record {
                    write!(f, " (its contact record {record})")?;
                }
                write!(
                    f,
                    " and the operation joins them elsewhere; the Boolean cannot yet hold that. \
                     {JOINED_REST_RECOURSE}"
                )
            }
            // The margin's own recourse, and no other: with one of the two in
            // band of the other, one piece at a time meets the same margin.
            Self::JoinedRestUnread {
                operand,
                why: RestUnread::Carriers(why),
                ..
            } => write!(
                f,
                "the operation joins pieces of the {} solid that may rest on each other \
                 elsewhere, which the Boolean cannot yet hold; whether two of their faces lie on \
                 one surface is too close to call: {}",
                operand_word(*operand),
                why.reported(),
            ),
            Self::JoinedRestUnread { operand, why, .. } => write!(
                f,
                "the operation joins pieces of the {} solid that may rest on each other \
                 elsewhere over an area: {why}, and the Boolean cannot yet hold one solid \
                 touching itself. {}",
                operand_word(*operand),
                match why {
                    RestUnread::Unparted => UNPARTED_REST_RECOURSE,
                    RestUnread::Carriers(_) | RestUnread::Pair(_) | RestUnread::Area(_) => {
                        JOINED_REST_RECOURSE
                    }
                },
            ),
            Self::JoinedTouchUnsettled {
                operand, finding, ..
            } => write!(
                f,
                "the operation makes one solid of two pieces of the {} solid, and {}. \
                 {JOINED_TOUCH_RECOURSE}",
                operand_word(*operand),
                match **finding {
                    crate::ValidationError::UnrecordedContact { .. } => {
                        "they touch where no contact record says so"
                    }
                    _ => "whether they touch could not be read",
                },
            ),
            Self::SolidsOverlap {
                operand,
                unread: None,
                ..
            } => write!(
                f,
                "two pieces of the {} solid overlap where the other reaches them, and the \
                 result would hold what each of them leaves, or fuse the two, which one \
                 Boolean cannot build. \
                 Recourse: for a union, unite the two pieces first; for a cut or a meet, act on \
                 each piece in turn, and assemble the results",
                operand_word(*operand),
            ),
            Self::SolidsOverlap {
                operand,
                unread: Some(why),
                ..
            } => write!(
                f,
                "whether two pieces of the {} solid overlap where the other reaches them could \
                 not be read: {why}",
                operand_word(*operand),
            ),
            Self::ToolSeatUnread {
                record,
                cells: [Cell::Face(_), Cell::Face(_)],
            } => write!(
                f,
                "the cut's tool is pieces lying on each other along curved faces (its contact \
                 record {record}), which may meet over an area or along a line, and the \
                 record does not say which, so the Boolean cannot yet cut by the pieces' \
                 material. Recourse: unite the pieces first, or cut by each piece in turn",
            ),
            Self::ToolSeatUnread { record, .. } => write!(
                f,
                "the cut's tool is pieces resting on each other over an area that also meet \
                 elsewhere, at a point or along a line (its contact record {record}), and \
                 the Boolean cannot yet cut by the material of pieces that meet both ways. \
                 Recourse: unite the pieces first, or cut by each piece in turn",
            ),
            Self::ToolFuseRefused { why } => match why.as_ref() {
                ToolFuseRefusal::Step(error) => write!(
                    f,
                    "fusing the cut's tool pieces into one material refused: {}",
                    read_at(error, at),
                ),
                ToolFuseRefusal::Unread { error, .. } => write!(
                    f,
                    "whether two pieces of the cut's tool overlap could not be read, and those \
                     that do are fused first: {}",
                    read_at(error, at),
                ),
                ToolFuseRefusal::Class {
                    kept,
                    member,
                    error,
                } => write!(
                    f,
                    "fusing the cut's tool pieces into one material refused on the \
                     class their faces make, read across pieces {kept} and {member} of the \
                     fused group before any of them was joined: {}",
                    read_at(error, at),
                ),
                ToolFuseRefusal::Holding { .. } => write!(
                    f,
                    "the cut's tool is pieces that meet each other, which the Boolean fuses \
                     into one material before it cuts, and which of the pieces' faces one fused \
                     face holds could not be read, so the cut cannot name the tool's faces it \
                     would cut along",
                ),
                ToolFuseRefusal::Touch { .. } => write!(
                    f,
                    "the cut's tool is pieces that overlap, and their material touches itself \
                     where the tool records no touch, so the Boolean cannot yet carry that \
                     touch into the cut. Recourse: unite the pieces first, or cut by each \
                     piece in turn",
                ),
            },
            Self::NonManifoldResult { .. } => write!(
                f,
                "the result would meet itself in a fan of faces around one point, where \
                 both solids' pinch lines overlap: no boundary representation can hold \
                 that, at any tolerance. Recourse: move the parts so their pinch lines do \
                 not overlap along a length (meeting end to end at a point builds)"
            ),
            Self::RunBetweenVertices { operand, .. } => write!(
                f,
                "a face of the {} operand touches itself at a point, and the other \
                 operand's surface runs through that point across it. Building that is \
                 not supported yet. Recourse: move one operand so that its surface does \
                 not pass through the point where the face touches itself",
                operand_word(*operand)
            ),
            Self::ClassificationInvariant { what } => {
                write!(f, "classification invariant violated: {what}")
            }
            Self::CrossingInsertion {
                operand, source, ..
            } => write!(
                f,
                "the Boolean could not insert a crossing on an edge of the {} operand: \
                 {}",
                operand_word(*operand),
                read_at(source, at)
            ),
            Self::Euler(e) => write!(f, "euler operation refused: {}", read_at(e, at)),
            Self::Join(e) => write!(
                f,
                "the operands' sections could not be joined: {}",
                read_at(e.error(), at)
            ),
            Self::JoinUndecided(e) => write!(f, "{}", read_at(e, at)),
            Self::JoinPartnersTied => f.write_str(
                "the operands' sections meet where two of their ends lie equally near one \
                 another, so the Boolean cannot tell which to join. Recourse: move the parts \
                 so the sections' ends clearly part",
            ),
            Self::JoinPairsTied => f.write_str(
                "the operands' sections meet where two pairs of their ends lie equally near, \
                 and which is joined first changes how the rest join, so the Boolean cannot \
                 tell how to join them. Recourse: move the parts so the sections' ends \
                 clearly part",
            ),
            Self::JoinCarrierUnsupported {
                edge,
                carrier,
                closed,
            } => write!(
                f,
                "the Boolean cannot yet join edge {edge} across a vertex on its {} carrier: \
                 the join runs the edge on along its carrier {}, which this carrier has no \
                 reading beside the other edge's carrier \
                 (work/splice/a-spline-join-beside-another-carrier-has-no-far-parameter)",
                carrier.name(),
                if *closed {
                    "over a whole period"
                } else {
                    "through the other edge's far end"
                }
            ),
            Self::CarryRefused { row, refusal } => {
                let whose = match row {
                    RefusedRow::Carried(operand) => {
                        format!("a contact record of the {} operand", operand_word(*operand))
                    }
                    RefusedRow::RingTie(operand) => {
                        format!("a ring tie on the {} operand", operand_word(*operand))
                    }
                    RefusedRow::Found => "a contact record the Boolean found".to_owned(),
                    RefusedRow::PartingReread => {
                        "a contact record the parting read again on its face".to_owned()
                    }
                    RefusedRow::PartingMerge => {
                        "a contact record the merge after the parting carried".to_owned()
                    }
                };
                write!(
                    f,
                    "the Boolean could not carry {whose} onto its result: {refusal}"
                )
            }
            Self::OneRecordUncertified {
                source: source @ EulerOpError::OutlivesMerge { .. },
            } => write!(f, "{source}. {}", geom_core::NOT_YET_ENDING),
            Self::OneRecordUncertified { source } => write!(
                f,
                "a face the Boolean decided one carrier with its partner does not certify on \
                 the record they were left on: {source}. {}",
                if source.past_the_class_reading() {
                    geom_core::NOT_YET_ENDING
                } else {
                    KERNEL_DEFECT_ENDING
                }
            ),
            Self::ClassUnheld { refusal } => write!(
                f,
                "the class of faces the operation's one-carrier verdicts glue, read whole \
                 across its operands: {refusal}"
            ),
            Self::JoinDesync { what } if at.is_none_or(|at| at.is_file()) => {
                write!(f, "two bodies could not be joined into one: {what}")?;
                geom_brep::recourse::defect_ended(f, at)
            }
            Self::JoinDesync { what } => write!(
                f,
                "A/B lockstep invariant violated: {what} (kernel bug or corrupt \
                 reduction)"
            ),
            Self::Carve { step, error } => {
                write!(f, "{}, {error}", step.clause())?;
                geom_brep::recourse::defect_ended(f, at)
            }
            Self::SplitLineage(cycle) => write!(
                f,
                "the Boolean's split records of an operand edge are corrupt, so no body \
                 is returned: {cycle}. {KERNEL_DEFECT_ENDING}"
            ),
            Self::LineageRow { rows, defect, key } => write!(
                f,
                "{}, so no body is returned. {KERNEL_DEFECT_ENDING}",
                crate::lineage::RowRefusal::of(*rows, *defect, *key).refused_by("Boolean")
            ),
            Self::EdgeUndescribed {
                failure,
                cause,
                fitted,
                ..
            } => {
                write!(
                    f,
                    "an edge of the result cannot be described against the two faces it lies \
                     between: {}",
                    failure.clause()
                )?;
                if let Some(cause) = cause {
                    write!(f, " ({})", crate::merge_faces::refusal_payload(cause))?;
                }
                f.write_str(&crate::merge_faces::undescribed_ending(
                    cause.as_deref(),
                    *fitted,
                    at,
                ))
            }
            Self::MixedSeam {
                stations: Some(stations),
                ..
            } => {
                write!(
                    f,
                    "along a seam of the result, {stations}. {}",
                    stations.ending(
                        format_args!("Recourse: {}", refusal_routes::SEAM_WEDGE.lever),
                        KERNEL_DEFECT_ENDING,
                    )
                )
            }
            Self::MixedSeam { stations: None, .. } => write!(
                f,
                "a seam of the result reads smooth at its witness but a corner at every \
                 station along it. Recourse: {}",
                refusal_routes::SEAM_WEDGE.lever
            ),
            Self::SeamKindUnbuilt { kind } => write!(
                f,
                "how the faces at a seam of the result meet is not read yet: one of them is on a \
                 {}, whose curvature the kernel does not read. {}",
                kind.word(),
                geom_core::NOT_YET_ENDING
            ),
            Self::SeamUnspanned { diag, spent } => write!(
                f,
                "{}",
                geom_brep::recourse::undecided_at(
                    diag,
                    "whether a seam of the result stays smooth between the points it is read at",
                    at.map(|at| geom_brep::recourse::span_ending(diag, *spent, at)),
                )
            ),
            Self::TornComponent { operand, shell } => write!(
                f,
                "component {shell} of the {} operand carries section faces \
                 of both sides (kernel bug)",
                operand_word(*operand)
            ),
            Self::ShellWitnessExhausted {
                operand,
                on_boundary,
                in_band,
                ..
            } => write!(
                f,
                "the solids do not cross, and none of the {} points tried on the {} \
                 solid (corners, edge middles, flat-face interiors) tells whether it \
                 is inside the other: {on_boundary} lie on the other's boundary, \
                 {in_band} too near it to tell. Recourse: if they nearly touch, move \
                 them clearly together or apart",
                on_boundary + in_band,
                operand_word(*operand)
            ),
            Self::CoincidentShell {
                operand,
                orientation,
                ..
            } => {
                write!(
                    f,
                    "every point tried on a closed surface of the {} solid lies on the \
                     other's boundary, ",
                    operand_word(*operand)
                )?;
                match orientation {
                    ShellOrientation::Unpaired { .. } => write!(
                        f,
                        "but one of its faces is neither built from nor declared \
                         coincident with a face of the other. If that face lies on one, \
                         declare the pair; if it does not (a curved face the Boolean \
                         cannot probe inside), this is a kernel frontier"
                    ),
                    ShellOrientation::Mixed => write!(
                        f,
                        "but some of its faces face the same way as the other's faces \
                         they lie on and some the opposite way (kernel frontier)"
                    ),
                    ShellOrientation::Same | ShellOrientation::Opposite => write!(
                        f,
                        "but the faces it lies on are not one closed surface of the other \
                         lying back on it (kernel frontier)"
                    ),
                }
            }
            // The payload does not say which operand was being tested,
            // nor which question asked: the uncut-component probe asks it
            // of solids that do not cross, the reduction of ones that do.
            Self::Containment(e) => write!(f, "the Boolean {}", read_at(e, at)),
            Self::SeamOrientation { a_face, b_face } => write!(
                f,
                "seam cycles of faces {a_face}/{b_face} are not antiparallel \
                 (orientation chain broke — kernel bug)"
            ),
            Self::ZipCorrespondence { what } => {
                write!(f, "seam zip correspondence failed: {what} (kernel bug)")
            }
            Self::Merge(e) => write!(
                f,
                "coplanar-merge output stage refused: {}",
                read_at(e.error(), at)
            ),
            Self::ResultInvalid { findings } => write!(
                f,
                "the Boolean's result is not a finished body, so no body is returned: {}",
                read_at(findings, at)
            ),
            Self::UnrepresentableResult => write!(
                f,
                "the result would be unbounded (complement operands) — no boundary \
                 representation exists"
            ),
            Self::GraftRecertify(e) => {
                write!(
                    f,
                    "grafted edge description failed re-certification: {}",
                    read_at(e, at)
                )
            }
            Self::KnownRowUncertified {
                face,
                half_edge,
                error,
            } => write!(
                f,
                "a row two spline faces share, along half-edge {half_edge} of face {face}, \
                 was picked to hand the section reading as known, and its image on a wall \
                 does not certify there: {}",
                read_at(error, at)
            ),
            Self::Pieces(e) => write!(
                f,
                "the result could not be sorted into solids: {}",
                read_at(e, at)
            ),
            Self::Revert { operand, source } => {
                let operand = operand_word(*operand);
                write!(
                    f,
                    "the subtraction reverses the {operand} solid's kept part, and {source}. \
                     {NOT_YET_ENDING}"
                )
            }
            Self::EdgeInFace { edge, face, gap } => {
                if gap.is_defect() {
                    write!(
                        f,
                        "edge {edge} of the result lies in face {face}, and {}. {}",
                        gap.words(),
                        geom_core::KERNEL_DEFECT_ENDING
                    )
                } else {
                    write!(
                        f,
                        "edge {edge} of the result lies in face {face}, whose material parts \
                         it into two edges, and the parting is not built where {}. {}",
                        gap.words(),
                        geom_core::NOT_YET_ENDING
                    )
                }
            }
            Self::SlitLineCrossed {
                operand,
                vertex,
                face,
                gap,
            } => write!(
                f,
                "the {} solid holds a slit or zero-area ring in face {face} ending at vertex \
                 {vertex}, where the solids meet along it, and the other solid's edges cross \
                 its two coincident edges there where {}, which the Boolean does not yet build. \
                 {}",
                operand_word(*operand),
                gap.words(),
                geom_core::NOT_YET_ENDING
            ),
            Self::SlitFaceGlued { operand, face, gap } => write!(
                f,
                "a face of the other solid lies flush on face {face} of the {} solid, which \
                 carries a slit or zero-area ring, and the boolean does not build the result \
                 along it there: {}. {}",
                operand_word(*operand),
                gap.words(),
                geom_core::NOT_YET_ENDING
            ),
            Self::CurvedFaceClosesAcrossSlit { face, edge } => write!(
                f,
                "the result keeps curved face {face} on both sides of edge {edge}, where an \
                 operand's slit or zero-area ring lay, so the face closes across it, and \
                 an edge whose ends meet no other, or that ends at a pole of the face's \
                 chart, is not yet deleted from a curved face. {}",
                geom_core::NOT_YET_ENDING
            ),
            Self::RecordedEdgeUngluedFace {
                operand,
                face,
                other,
            } => write!(
                f,
                "an edge of the {} solid's face {face} lies on the other solid's face \
                 {other}, because the edge's other face is glued to it, and {face} and {other} \
                 are not glued to each other: a corner there is not read. {}",
                operand_word(*operand),
                geom_core::NOT_YET_ENDING
            ),
            Self::CutOutlineUndecided { face } => write!(
                f,
                "a cut the Boolean made across sphere face {face} parts a face bounded by \
                 section circles alone, and neither part is read with the face's chart pole \
                 beyond it, so which part keeps the face's outline is not decided. {}",
                geom_core::NOT_YET_ENDING
            ),
            Self::SlitFaceClosesMidSlit { face, edge } => write!(
                f,
                "the result keeps face {face} on both sides of edge {edge}, part of an \
                 operand's slit or zero-area ring whose edges run on past both its ends, so the \
                 face closes across that part and parts the slit in two, which the Boolean does \
                 not yet build where the edge's halves lie in two loops or the outline it parts \
                 has no side that is the slit's run. {}",
                geom_core::NOT_YET_ENDING
            ),
            Self::LineWedges { fault, from, to } => match fault {
                LineWedgeFault::Overlap { .. } => write!(
                    f,
                    "the result's edges on the line from {from} to {to} bound overlapping \
                     material: the Boolean pairs the faces meeting there as the material does \
                     not, and the re-pairing it needs is not built. {NOT_YET_ENDING}"
                ),
                LineWedgeFault::Unread { why, .. } => write!(
                    f,
                    "an edge on the line from {from} to {to}, where two or more of the \
                     result's edges lie, bounds material the check cannot read: {}",
                    why.sentence_on_line(at)
                ),
            },
        }
    }
}

geom_brep::ended_by_write!(BooleanError);

impl std::error::Error for BooleanError {}

/// **`boolean_reduce`** — reduction + classification + paired
/// null-edge insertion across two bodies (module docs for the
/// pipeline). Functional: both operands are cloned and never touched;
/// the annotated clones come back in [`BooleanReduction`]. Joining and
/// result generation are PR 5. The operands are finished bodies, as at
/// the boolean doors ([`crate::AtRestBody`]); one with no verdict (a
/// dual) passes the door's own operand gate and orientation read first.
///
/// A plain body is not an operand: it does not coerce to a finished
/// one, so this example must NOT compile.
///
/// ```compile_fail,E0308
/// use geom_core::Tol;
/// use topo::{Body, BooleanOp, boolean_reduce};
///
/// let body = Body::<f64>::new();
/// let _ = boolean_reduce(BooleanOp::Union, &body, &body, Tol::witness());
/// ```
///
/// The same call on finished bodies compiles:
///
/// ```no_run
/// use geom_core::Tol;
/// use topo::{AtRestBody, Body, BooleanOp, boolean_reduce};
///
/// let body = topo::finish(topo::Built::of(Body::<f64>::new()), Tol::witness()).unwrap();
/// let _ = boolean_reduce(BooleanOp::Union, &body, &body, Tol::witness());
/// ```
///
/// Determinism (D9): gates, sweeps, contact processing, and
/// per-neighborhood classification all run in arena/discovery order —
/// no hash iteration anywhere.
///
/// It takes finished operands, and a plain body does not coerce to
/// one, so this example must NOT compile:
///
/// ```compile_fail,E0308
/// use geom_core::Tol;
/// use topo::{Body, BooleanOp, boolean_reduce};
///
/// let body = Body::<f64>::new();
/// let _ = boolean_reduce(BooleanOp::Union, &body, &body, Tol::witness());
/// ```
///
/// The same call on finished bodies compiles:
///
/// ```no_run
/// use geom_core::Tol;
/// use topo::{AtRestBody, Body, BooleanOp, boolean_reduce};
///
/// let body = topo::finish(topo::Built::of(Body::<f64>::new()), Tol::witness()).unwrap();
/// let _ = boolean_reduce(BooleanOp::Union, &body, &body, Tol::witness());
/// ```
///
/// # Errors
///
/// [`BooleanError`] — see each variant; the first failure wins and the
/// operands are never mutated (the clones are dropped).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a door of the reduction, sweeping
// through the certified face boxes the driver reads
pub fn boolean_reduce<F: crate::FinishedBody>(
    op: BooleanOp,
    a_operand: &F,
    b_operand: &F,
    tol: Tol,
) -> Result<BooleanReduction<F::Scalar>, BooleanError>
where
    F::Scalar: Decide + Bounds,
{
    let band = Band::linear(tol)?;
    let none = Glue::none();
    let (a, b) = (
        &Indexed::finished(a_operand, band),
        &Indexed::finished(b_operand, band),
    );
    let decls = &*glue::decided_glue(a, b, &none, band)?;
    boolean_reduce_declared_strategy(op, a, b, decls, SweepStrategy::Realized, tol)
}

/// `operand`'s working clone, every shell under one solid: the reduction,
/// the join and the finish carve and keep shells (`ops` module docs). The
/// operand itself keeps its solids, which the readings of its material
/// ask one by one ([`crate::BodyMaterial`]).
fn one_solid<T: Decide>(operand: &Body<T>) -> Result<Body<T>, BooleanError> {
    let mut flat = operand.clone();
    if operand.solids().nth(1).is_some() {
        flat.merge_all_solids()?;
    }
    Ok(flat)
}

/// The differential suite's sweep-level door (PERF-PLAN §4.4 / C10,
/// pins i and iii): clones the operands, runs the gates and BOTH
/// reduction sweep directions under `strategy`, and returns the
/// per-direction traces `(A→B, B→A)` — `examined` (the candidate set)
/// and `accepted` (pairs where the exact predicates accepted an
/// event). The suite pins `Realized.examined ⊇ Idealized.accepted`
/// per direction.
///
/// `plant` is pin (iii)'s failure injection: it empties ONE face box
/// of `b_operand` in the A→B direction (candidate generation loses
/// that face's events), proving the superset pin can fail. Production
/// code never passes it.
///
/// # Errors
///
/// [`BooleanError`] — the same gates and sweep refusals as
/// [`boolean_reduce`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a door of the reduction, sweeping
// through the certified face boxes the driver reads
#[cfg(feature = "sweep-testing")]
#[allow(clippy::type_complexity)] // (A→B, B→A) traces
pub fn sweep_traces<T: Decide + Bounds + crate::props::AtRestPolicy>(
    a_operand: &Body<T>,
    b_operand: &Body<T>,
    strategy: SweepStrategy,
    plant: Option<PlantedDegradation>,
    tol: Tol,
) -> Result<
    (
        SweepPairs<(EdgeKey, FaceKey)>,
        SweepPairs<(EdgeKey, FaceKey)>,
    ),
    BooleanError,
> {
    sweep_traces_with_pad(a_operand, b_operand, strategy, plant, None, tol)
}

/// [`sweep_traces`] with a PAD OVERRIDE (fix-pass pin 1b): the suite
/// proves a too-small pad (e.g. `Some(0.0)`) LOSES accepted pairs and
/// the superset comparator catches it. A deliberately breakable knob —
/// `sweep-testing` only, never production surface.
///
/// The pairs glue as the boolean decides them, so a covered pair
/// reaches the settle stage and its accepted pairs reach the traces.
///
/// # Errors
///
/// [`BooleanError`] as [`sweep_traces`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a door of the reduction, sweeping
// through the certified face boxes the driver reads
#[cfg(feature = "sweep-testing")]
#[allow(clippy::type_complexity)] // (A→B, B→A) traces
pub fn sweep_traces_with_pad<T: Decide + Bounds + crate::props::AtRestPolicy>(
    a_operand: &Body<T>,
    b_operand: &Body<T>,
    strategy: SweepStrategy,
    plant: Option<PlantedDegradation>,
    pad_override: Option<f64>,
    tol: Tol,
) -> Result<
    (
        SweepPairs<(EdgeKey, FaceKey)>,
        SweepPairs<(EdgeKey, FaceKey)>,
    ),
    BooleanError,
> {
    let band = Band::linear(tol)?;
    let none = Glue::none();
    let (over_a, over_b) = (
        Indexed::fresh(a_operand, band),
        Indexed::fresh(b_operand, band),
    );
    let decls = &*glue::decided_glue(&over_a, &over_b, &none, band)?;
    validate_declarations(a_operand, b_operand, decls)?;
    let verified = verify_glued_contacts(a_operand, b_operand, decls, band)?;
    let (sections, _) = glue::section_door(&over_a, &over_b, decls, T::ssi_lane(), band);
    let declared = GluedPairs::build(decls, verified, a_operand, b_operand, sections, band)?;
    reduce::gate_operand_pairs(
        a_operand,
        b_operand,
        &declared,
        band,
        reduce::boolean_arm_exists,
    )?;
    reduce::gate_maximal_faces(a_operand, Operand::A, band, tol)?;
    reduce::gate_maximal_faces(b_operand, Operand::B, band, tol)?;

    let mut a = a_operand.clone();
    let mut b = b_operand.clone();
    let mut acc = reduce::ContactAcc::default();
    let mut ab = SweepPairs::default();
    let mut ba = SweepPairs::default();
    // The boxes production reads, except where a knob states others.
    let at_rest = pad_override.is_none();
    let ab_knobs = reduce::SweepKnobs {
        plant: plant.map(|p| p.face),
        pad_override,
        boxes: (at_rest && plant.is_none()).then(|| over_b.boxes().faces()),
    };
    // The plant names a face of `b_operand`, so it applies to the A→B
    // direction only; the pad override applies to both.
    let ba_knobs = reduce::SweepKnobs {
        plant: None,
        pad_override,
        boxes: at_rest.then(|| over_a.boxes().faces()),
    };
    reduce::sweep_and_settle(
        (&mut a, &mut b),
        &crate::sector_shape::SlitTips::of_operands(a_operand, b_operand),
        &declared,
        &mut acc,
        band,
        strategy,
        [&ab_knobs, &ba_knobs],
        [Some(&mut ab), Some(&mut ba)],
        tol,
    )?;
    Ok((ab, ba))
}

/// **The crossing sweep's split operands**: both sweep directions run
/// undeclared and realized, and the split operands they leave with
/// their traces. The one door that hands a suite the operands as the
/// SWEEP leaves them — [`sweep_traces`] returns the traces alone, and
/// `test_support::boolean_through_the_join` the operands after the
/// join has killed the null edges — so the crossing lanes' splits
/// are read on finished bodies; `sweep-testing` only.
///
/// # Errors
///
/// [`BooleanError`] as [`sweep_traces`].
#[cfg(feature = "sweep-testing")]
#[allow(clippy::type_complexity)] // (split A, split B, A→B trace, B→A trace)
pub fn sweep_split(
    a_operand: &Body<f64>,
    b_operand: &Body<f64>,
    tol: Tol,
) -> Result<
    (
        Body<f64>,
        Body<f64>,
        SweepPairs<(EdgeKey, FaceKey)>,
        SweepPairs<(EdgeKey, FaceKey)>,
    ),
    BooleanError,
> {
    let band = Band::linear(tol)?;
    let declared = GluedPairs::default();
    reduce::gate_operand_pairs(
        a_operand,
        b_operand,
        &declared,
        band,
        reduce::boolean_arm_exists,
    )?;
    reduce::gate_maximal_faces(a_operand, Operand::A, band, tol)?;
    reduce::gate_maximal_faces(b_operand, Operand::B, band, tol)?;
    let mut a = a_operand.clone();
    let mut b = b_operand.clone();
    let mut acc = reduce::ContactAcc::default();
    let (mut ab, mut ba) = (SweepPairs::default(), SweepPairs::default());
    let knobs = reduce::SweepKnobs::default();
    reduce::sweep_and_settle(
        (&mut a, &mut b),
        &crate::sector_shape::SlitTips::of_operands(a_operand, b_operand),
        &declared,
        &mut acc,
        band,
        SweepStrategy::Realized,
        [&knobs, &knobs],
        [Some(&mut ab), Some(&mut ba)],
        tol,
    )?;
    Ok((a, b, ab, ba))
}

/// **The sweep's contact records and the split operands' sizes** under
/// `strategy`: what both sweep directions recorded, and the
/// `[A vertices, A edges, B vertices, B edges]` they leave. The pruning
/// suites compare these across strategies — box pruning is sound when
/// the realized and idealized sweeps record the same contacts and make
/// the same splits, which a trace of examined pairs alone cannot show
/// (a face-free record is attributed to every face on its carrier). Runs
/// with no glue, where [`sweep_traces`] glues the pairs the boolean
/// decides, and at the recording scalar only: the comparison is of keys
/// and counts, not of brackets.
///
/// # Errors
///
/// [`BooleanError`] as [`sweep_traces`].
#[cfg(feature = "sweep-testing")]
pub fn sweep_records(
    a_operand: &Body<f64>,
    b_operand: &Body<f64>,
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<(ReductionContacts, [usize; 4]), BooleanError> {
    let band = Band::linear(tol)?;
    let declared = GluedPairs::default();
    reduce::gate_operand_pairs(
        a_operand,
        b_operand,
        &declared,
        band,
        reduce::boolean_arm_exists,
    )?;
    reduce::gate_maximal_faces(a_operand, Operand::A, band, tol)?;
    reduce::gate_maximal_faces(b_operand, Operand::B, band, tol)?;
    let mut a = a_operand.clone();
    let mut b = b_operand.clone();
    let mut acc = reduce::ContactAcc::default();
    let knobs = reduce::SweepKnobs::default();
    reduce::sweep_and_settle(
        (&mut a, &mut b),
        &crate::sector_shape::SlitTips::of_operands(a_operand, b_operand),
        &declared,
        &mut acc,
        band,
        strategy,
        [&knobs, &knobs],
        [None, None],
        tol,
    )?;
    let sizes = [
        a.vertices().count(),
        a.edges().count(),
        b.vertices().count(),
        b.edges().count(),
    ];
    Ok((acc.finish()?.0, sizes))
}

/// **The boolean pipeline through its join**, undeclared and realized:
/// the two operand clones as the join leaves them, every null edge
/// killed, before the finish and the zip — the
/// production sequence itself (`ops::through_the_join`), stopped there,
/// with the interior-loop guard's verdict the pipeline raises later.
/// `None` where the pipeline answers without a join to stop at. Test
/// vocabulary (`topo::test_support`), for the rows that read the rows
/// a face carries at that point.
///
/// # Errors
///
/// The pipeline's refusal on the way to its join.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn through_the_join(
    op: BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    tol: Tol,
) -> Result<Option<levers::JoinedOperands>, BooleanError> {
    let band = Band::linear(tol)?;
    Ok(
        match ops::through_the_join(
            op,
            &Indexed::fresh(a, band),
            &Indexed::fresh(b, band),
            &Glue::none(),
            SweepStrategy::Realized,
            &ops::Pass::First,
            tol,
        )? {
            ops::Joined::Answered(_) => None,
            ops::Joined::Connected {
                red,
                interior_loops,
                ..
            } => Some(levers::JoinedOperands {
                a: red.a,
                b: red.b,
                interior_loops,
            }),
        },
    )
}

/// The operand's maximal-faces gate (F7) alone, at `tol`'s band: the
/// rung a body with neighbouring faces on one surface ends at, asked of
/// a body whatever its tier.
///
/// # Errors
///
/// The gate's refusal; [`BooleanError::Band`] where `tol` yields no
/// band.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn maximal_faces_gate<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    operand: Operand,
    tol: Tol,
) -> Result<(), BooleanError> {
    reduce::gate_maximal_faces(body, operand, Band::linear(tol)?, tol)
}

/// **The join's own refusal** of `op`, its pairs glued as the
/// operation decides them: what its matching
/// or its surgery refuses on the reduction. `None` where the join
/// connects, or where the reduction leaves no null pair to join. Test
/// vocabulary (`topo::test_support`).
///
/// # Errors
///
/// The reduction's refusal.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn join_refusal(
    op: BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    tol: Tol,
) -> Result<Option<BooleanError>, BooleanError> {
    let band = Band::linear(tol)?;
    let none = Glue::none();
    let (a, b) = (&Indexed::fresh(a, band), &Indexed::fresh(b, band));
    let decls = &*glue::decided_glue(a, b, &none, band)?;
    let mut red = boolean_reduce_declared_strategy(op, a, b, decls, SweepStrategy::Realized, tol)?;
    if red.null_pairs.is_empty() {
        return Ok(None);
    }
    red.enter_join_surgery();
    let connected = join::bool_connect(&mut red, a, b, band, tol);
    red.leave_join_surgery(connected.is_ok());
    Ok(connected.err())
}

/// Every segment the join of `op` builds ([`join::join_segments`]):
/// how many pair records the reduction registered, and each segment's
/// two germ sites, read on the A clone (a one-site loop's twice). `None` where the reduction
/// registers no pair.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn section_segment_sites(
    op: BooleanOp,
    a: &crate::AtRestBody<f64>,
    b: &crate::AtRestBody<f64>,
    tol: Tol,
) -> Result<Option<SegmentSites>, BooleanError> {
    let band = Band::linear(tol)?;
    let red = boolean_reduce(op, a, b, tol)?;
    if red.null_pairs.is_empty() {
        return Ok(None);
    }
    join::segment_sites(&red, band).map(Some)
}

/// [`section_segment_sites`]' product: the pair-record count and the
/// segments' site pairs.
#[cfg(any(test, feature = "test-support"))]
pub type SegmentSites = (usize, Vec<[Point3<f64>; 2]>);

/// A wall's second face read with no first face read before it
/// (`vtxfac::WallRead`).
const UNREAD_FIRST_FACE: BooleanError = BooleanError::ClassificationInvariant {
    what: "a wall's second face is read before its first",
};

/// [`boolean_reduce_declared_strategy`]'s node pairs ([`node::holds_nodes`]).
const NODE_PAIRS: geom_core::k_stats::SearchSite = geom_core::k_stats::SearchSite::new(
    "bool_node_pairs",
    "the cylinder, cone and sphere face pairs whose boxes meet, read for their nodes",
);

/// [`boolean_reduce`] with an explicit [`SweepStrategy`] —
/// the idealized/realized door (PERF-PLAN §4.4): production always
/// runs `Realized`; the differential suite runs both and pins
/// bit-equality. Reached via [`boolean_op_with`] for full ops.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a door of the reduction, sweeping
// through the certified face boxes the driver reads
pub(crate) fn boolean_reduce_declared_strategy<T: Decide + Bounds + crate::props::AtRestPolicy>(
    op: BooleanOp,
    a_indexed: &Indexed<'_, T>,
    b_indexed: &Indexed<'_, T>,
    decls: &Glue<T>,
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<BooleanReduction<T>, BooleanError> {
    let band = Band::linear(tol)?;
    let (a_operand, b_operand) = (a_indexed.body(), b_indexed.body());
    validate_declarations(a_operand, b_operand, decls)?;
    let mut verified = verify_glued_contacts(a_operand, b_operand, decls, band)?;
    // The point touches ([`point_touch`]): decided over the pairs whose
    // boxes meet, or a given one placed against this step's faces. The
    // near band's reach is sized from a sphere's radius as its box
    // bounds it, so a looser box only glues less.
    let above = |center: Point3<T>, radius: T| {
        // cover-reader: refuses — the box of the smaller sphere of a point-touch pair bounds its radius from above, which sizes the near band the touch is placed on: a bigger box widens that band, so the door glues less and the stage that meets the pair refuses it, never a touch glued nearer a boundary
        let ball = crate::boxes::centred_box(center, radius, 0.0);
        0.5 * (ball.max_x - ball.min_x)
    };
    match decls.verdicts {
        Verdicts::Decided => {
            let pairs = glue::overlapping_pairs(
                point_touch::PAIRS,
                a_indexed,
                b_indexed,
                point_touch::on_lane,
            );
            for (place, (fa, fb)) in pairs {
                if decls.pairs.iter().any(|d| d.a == fa && d.b == fb) {
                    continue;
                }
                let touch = geom_core::k_stats::try_candidate(point_touch::PAIRS, place, || {
                    point_touch::touch_of((a_operand, fa), (b_operand, fb), above, band)
                })?;
                if let Some(touch) = touch {
                    verified.record_point_touch(touch);
                }
            }
        }
        Verdicts::Given => {
            for pair in &decls.pairs {
                let Some(GivenDecision::PointTouch { margin }) = pair.given() else {
                    continue;
                };
                let faces = ((a_operand, pair.a), (b_operand, pair.b));
                if let Some(at) = point_touch::given(faces.0, faces.1, above, band)? {
                    verified.record_point_touch(point_touch::PointTouch {
                        a: pair.a,
                        b: pair.b,
                        margin,
                        at,
                    });
                }
            }
        }
    }
    let (sections, rows) = glue::section_door(a_indexed, b_indexed, decls, T::ssi_lane(), band);
    verified.coincidences.extend(rows);
    let declared = GluedPairs::build(decls, verified, a_operand, b_operand, sections, band)?;
    reduce::gate_operand_pairs(
        a_operand,
        b_operand,
        &declared,
        band,
        reduce::boolean_arm_exists,
    )?;
    let mut coincident: Vec<SettledPair> = declared.settled(a_operand, b_operand).collect();
    coincident.sort_by_key(|p| (p.a, p.b));
    coincident.dedup();

    // The reduction carves both operand clones through the Euler
    // operators; tier 1 is paid once per clone at the end of the
    // phase rather than once per operator (`crate::surgery`). Two
    // guards over two locals: each owns its own borrow, so a refusal
    // on the way closes both scopes by dropping them.
    // The operands' slit and ring tips, read at rest: the reduction may
    // split a slit's two edges apart from its tip
    // ([`crate::sector_shape::SlitTips`]).
    let tips = crate::sector_shape::SlitTips::of_operands(a_operand, b_operand);
    let mut carved_a = one_solid(a_operand)?;
    let mut carved_b = one_solid(b_operand)?;
    let mut a = carved_a.begin_surgery();
    let mut b = carved_b.begin_surgery();

    // Reduction sweep, both directions (A's edges first — D9 order),
    // then the touches deferred for both directions' splits.
    let mut acc = reduce::ContactAcc::default();
    // Each direction sweeps one operand's edges over the other's faces.
    let over_b = reduce::SweepKnobs::over(b_indexed, strategy);
    let over_a = reduce::SweepKnobs::over(a_indexed, strategy);
    reduce::sweep_and_settle(
        (&mut *a, &mut *b),
        &tips,
        &declared,
        &mut acc,
        band,
        strategy,
        [&over_b, &over_a],
        [None, None],
        tol,
    )?;
    let mut mints = core::mem::take(&mut acc.splits);
    let node_tags = acc.take_nodes();
    let line_sides = acc.take_line_sides();
    let mut planes = acc.take_planes();
    if FORGET_BRANCHES.with(core::cell::Cell::get) {
        planes.clear();
    }
    let charts = acc.take_charts();
    let (mut contacts, mut pending) = acc.finish()?;
    let mut glued = Vec::with_capacity(declared.verified.touches.len());
    for touch in &declared.verified.touches {
        let k = reduce::pend(
            &mut pending,
            reduce::PendingRow::tangent(touch.a, touch.b, touch.margin),
        );
        glued.push((reduce::index(k), touch.row));
        contacts.push(Cited::new(
            TangentFaces {
                a: touch.a,
                b: touch.b,
            }
            .cells(),
            Cites::decided(reduce::index(k)),
        ));
    }

    let mut null_edges = NullEdges::default();
    let mut null_pairs = Vec::new();
    let mut pierce_rings = Vec::new();
    let mut ring_ties = Vec::new();
    let mut covered = Vec::new();
    let mut fates = fate::Fates::default();
    let mut edge_classes = Vec::new();
    let mut unread_partners = Vec::new();

    // The vertices the sweep recorded at a node are the node pass's
    // (`node::mint_nodes`): the two vertex passes below skip them.
    let claims = node::claims(&node_tags, &contacts)?;
    let (rereads, walls) = vtxfac::pierced_and_paired(
        &contacts,
        &claims,
        [&decls.records_a, &decls.records_b],
        [&a, &b],
    )?;
    // Each vertex that touches a face and pairs, its rows combined once
    // every pair is read, and each vertex in pairs alone, likewise
    // (`vtxfac::cone_classes`).
    let mut touches = std::collections::BTreeMap::new();
    // Each vertex's own sectors, with its pairs.
    let mut paired = std::collections::BTreeMap::new();
    // Vertex-on-face classification (sonva then sonvb, as 15.5). **Each
    // operand's pierces are read before any is minted**, and the reads
    // are one ladder that nothing answers: a refusal of the whole query
    // (`BooleanError::refusal`'s `Aborts`) stops the pass, and every
    // other refusal is kept until every later pierce of both operands is
    // read, the pass refusing on the ranked one (`Evidence`). So which
    // operand's vertices are read first does not choose the class of the
    // refusal reported (an abort anywhere outranks every kept refusal,
    // a limit anywhere one in band); it chooses only which refusal of
    // that class, the first in A-then-B order. The rings follow, one
    // per face and point (`vtxfac::mint_ring`).
    let read_pierces =
        |operand: Operand,
         a: &Body<T>,
         b: &Body<T>|
         -> Result<(Vec<vtxfac::PierceRead<T>>, Evidence<BooleanError>), BooleanError> {
            let (piercing_body, pierced_body) = match operand {
                Operand::A => (a, b),
                Operand::B => (b, a),
            };
            let pierced: Vec<_> = contacts
                .on(operand)
                .filter(|c| !claims.holds(operand, c.vertex))
                .collect();
            let mut reads = Vec::with_capacity(pierced.len());
            // Each wall's first face's read, which its second face reads
            // against (`vtxfac::WallRead`).
            let mut firsts: std::collections::BTreeMap<VertexKey, vtxfac::FirstFace> =
                std::collections::BTreeMap::new();
            // Each wall vertex whose first face's refusal was kept.
            let mut refused_firsts = std::collections::BTreeSet::new();
            let climbed = climb_evidence(Answering::First, pierced.iter().map(|c| c.record), |c| {
                let wall = walls.get(&(operand, c.vertex)).copied();
                let second = match wall {
                    Some(wall) if wall.faces[1] == c.face => match firsts.get(&c.vertex) {
                        Some(first) => Some(vtxfac::WallRead { wall, first }),
                        // Its first face's refusal is kept, so the pass
                        // refuses; the second face has nothing to read
                        // against.
                        None if refused_firsts.contains(&c.vertex) => return Rung::Passes,
                        // A first face never read: the pierce order is not
                        // the walls' own.
                        None => return Rung::Aborts(UNREAD_FIRST_FACE),
                    },
                    _ => None,
                };
                match vtxfac::read_vertex_on_face(
                    piercing_body,
                    pierced_body,
                    operand,
                    c,
                    op,
                    &declared,
                    &contacts,
                    rereads.get(&(operand, c.vertex)).copied(),
                    planes.get(&(operand, c.vertex)).copied(),
                    charts.get(&(operand, c.vertex, c.face)).copied(),
                    &tips[operand.index()],
                    band,
                    second,
                ) {
                    Ok(read) => {
                        if wall.is_some_and(|w| w.faces[0] == c.face) {
                            firsts.insert(c.vertex, read.first_face());
                        }
                        reads.push(read);
                        Rung::Passes
                    }
                    Err(e) => {
                        if wall.is_some_and(|w| w.faces[0] == c.face) {
                            refused_firsts.insert(c.vertex);
                        }
                        pierce_rung(e)
                    }
                }
            });
            match climbed {
                Ok((_, definite)) => Err(definite),
                Err(kept) => Ok((reads, kept)),
            }
        };
    for operand in Operand::BOTH {
        let (reads, kept) = read_pierces(operand, &a, &b)?;
        pierces_refused_after(operand, kept, |later| {
            read_pierces(later, &a, &b).map(|(_, kept)| kept)
        })?;
        let mut minted = Vec::with_capacity(reads.len());
        // Each wall's first face's moved halves and edge classes, which
        // its second face's classes gather.
        let mut first_faces: std::collections::BTreeMap<VertexKey, vtxfac::FirstFace> =
            std::collections::BTreeMap::new();
        for read in reads {
            let c = read.contact();
            let reread = rereads.get(&(operand, c.vertex)).copied();
            let wall = walls.get(&(operand, c.vertex)).copied();
            let piercing_body = match operand {
                Operand::A => &mut a,
                Operand::B => &mut b,
            };
            let out = vtxfac::mint_pierce(piercing_body, read)?;
            // `read_vertex_on_face` refuses a re-read vertex that
            // would write, so a re-read one touched: its orbit, and the
            // pierced face, are as the operands gave them.
            debug_assert!(
                reread.is_none() || (out.edges.is_empty() && out.ring.is_none()),
                "a re-read pierce wrote"
            );
            minted.push((out.edges, out.ring));
            covered.extend(out.covered);
            fates.edges.extend(out.fates.edges);
            fates.corners.extend(out.fates.corners);
            if reread.is_some() {
                touches.insert(
                    (operand, c.vertex),
                    Touch {
                        classes: out.classes,
                        read_against: out.read_against,
                        datum: out.datum,
                        flush: out.flush,
                        face: c.face,
                        own: None,
                        pairs: Vec::new(),
                    },
                );
            } else if let Some(w) = wall {
                if w.faces[0] == c.face {
                    first_faces.insert(
                        c.vertex,
                        vtxfac::FirstFace {
                            moved: out.moved,
                            classes: out.classes,
                        },
                    );
                } else {
                    let first = first_faces.remove(&c.vertex).ok_or(UNREAD_FIRST_FACE)?;
                    edge_classes.extend(piece_classes(
                        piercing_body,
                        operand,
                        c.vertex,
                        &vtxfac::gathered(&first.classes, &out.classes),
                        &mints,
                    )?);
                }
            } else {
                edge_classes.extend(piece_classes(
                    piercing_body,
                    operand,
                    c.vertex,
                    &out.classes,
                    &mints,
                )?);
            }
        }
        // A pierce point inside a face of the piercing body's own adds a
        // pierce there, which its ring serves (`vtxfac::faces_holding_pierce`).
        let (piercing_body, pierced_body) = match operand {
            Operand::A => (&mut a, &b),
            Operand::B => (&mut b, &a),
        };
        // Each curved face's box, read once: a pierce point is placed in
        // a curved face only where its box holds the point.
        let mut curved_boxes = std::collections::BTreeMap::new();
        if minted.iter().any(|(_, plan)| plan.is_some()) {
            let pad = crate::boxes::sweep_pad(band);
            let curved: Vec<FaceKey> = piercing_body
                .faces()
                .map(|(k, _)| k)
                .filter(|&k| crate::face_normal::face_plane(piercing_body, k).is_none())
                .collect();
            for face in curved {
                // cover-reader: prunes — the held-pierce read's curved face boxes: a face whose box clears the pierce point is not asked, any other is decided on its residual and trim
                curved_boxes.insert(face, crate::boxes::face_box(piercing_body, face, pad, band));
            }
        }
        let box_holds = |face: FaceKey, p: Point3<T>| {
            let point = bvh::Aabb::from_points([p]).unwrap_or_else(bvh::Aabb::poison);
            curved_boxes.get(&face).is_none_or(|b| b.overlaps(&point))
        };
        let plans: Vec<_> = minted
            .iter()
            .filter_map(|(_, plan)| plan.as_ref())
            .collect();
        let held = vtxfac::faces_holding_pierce(
            &declared.sections,
            piercing_body,
            pierced_body,
            &box_holds,
            &plans,
            band,
            tol,
        )?;
        let held_margin: std::collections::BTreeMap<_, _> =
            held.iter().map(|h| (h.plan.contact.vertex, h.on)).collect();
        for h in &held {
            mints.push_in_face(operand, h.plan.contact.vertex, h.face);
        }
        minted.extend(held.into_iter().map(|h| (vec![h.strut], Some(h.plan))));
        // Each ring is minted, and its records read, where its first
        // pierce was: a face pierced at one point alone mints as it
        // would beside its piercing side.
        let plans: Vec<(usize, &vtxfac::RingPlan<T>)> = minted
            .iter()
            .enumerate()
            .filter_map(|(i, (_, plan))| plan.as_ref().map(|plan| (i, plan)))
            .collect();
        let only: Vec<_> = plans.iter().map(|&(_, plan)| plan).collect();
        let pierced_body = match operand {
            Operand::A => &mut b,
            Operand::B => &mut a,
        };
        let mut rings = std::collections::BTreeMap::new();
        let (groups, ties) = vtxfac::ring_groups(&only, band)?;
        // A held pierce stands at its pierce's point because the point
        // lies on its face, so a tie to one cites that decision. Held
        // pierces follow every pierce the sweep found, and a tie's `j`
        // follows its `i`, so a tie holds one at `j` wherever it holds
        // one, and two held pierces tie by the later's.
        ring_ties.extend(ties.into_iter().map(|(i, j, margin)| {
            RingTie {
                operand,
                a: only[i].contact.vertex,
                b: only[j].contact.vertex,
                margin: held_margin
                    .get(&only[j].contact.vertex)
                    .copied()
                    .unwrap_or(margin),
            }
        }));
        for group in groups {
            let members: Vec<_> = group.iter().map(|&k| plans[k].1).collect();
            let ring = vtxfac::mint_ring(pierced_body, &members, band, tol)?;
            rings.insert(plans[group[0]].0, ring);
        }
        for (i, (edges, _)) in minted.into_iter().enumerate() {
            null_edges.extend(edges)?;
            if let Some(ring) = rings.remove(&i) {
                null_edges.extend(ring.edges)?;
                null_pairs.extend(ring.pairs);
                pierce_rings.push(ring.ring);
            }
        }
    }

    // The nodes of the equal cylinder pairs' sections and the cone pairs'
    // crossing tangencies, each minted in both faces (`node::mint_nodes`),
    // with the class of every edge of a claimed vertex.
    let node_pairs = glue::overlapping_pairs(NODE_PAIRS, a_indexed, b_indexed, node::holds_nodes);
    for minted in node::mint_nodes(
        &declared.sections,
        (&mut a, &mut b),
        (a_operand, b_operand),
        &node_pairs,
        (&claims, &line_sides, &mints),
        &tips,
        band,
        tol,
    )? {
        null_edges.extend(minted.edges)?;
        null_pairs.extend(minted.pairs);
        pierce_rings.extend(minted.ring);
        for (operand, vertex, classes) in minted.classes {
            let body = match operand {
                Operand::A => &a,
                Operand::B => &b,
            };
            edge_classes.extend(piece_classes(body, operand, vertex, &classes, &mints)?);
        }
    }

    // Vertex-vertex classification, every pair read before the first
    // insertion: a vertex may sit in more than one pair (an operand
    // whose own contact left two vertices at one point pairs both with
    // the other operand's vertex there), and an insertion moves its
    // vertices' orbits. A pair that crosses nowhere inserts nothing;
    // pairs that cross at one vertex are planned together
    // (`insert::reconcile_shared`), so no mint moves a half-edge another
    // pair's plan read.
    // A record of a claimed vertex is the node pass's; it holds A's
    // claimed vertex wherever it holds B's (`node::claims`).
    let vv: Vec<KindRow<'_, VvContact>> = contacts
        .vv()
        .filter(|c| !claims.holds(Operand::A, c.a))
        .collect();
    let joined: Vec<_> = vv.iter().map(|c| (c.record.a, c.record.b)).collect();
    let pair_stars = sectors::PairStars::of([(&a, &tips[0]), (&b, &tips[1])], &joined, band);
    let mut classified = Vec::with_capacity(vv.len());
    let mut line_touches = Vec::new();
    for (i, c) in vv.iter().map(|c| c.record).enumerate() {
        // Each vertex's sectors, cut where the other's faces turn their
        // side along them ([`sectors::PairStars::sectors`]).
        let [a_sectors, b_sectors] = pair_stars.sectors(
            [&a, &b],
            (c.a, c.b),
            |fa, fb| declared.verified_one_carrier(Operand::A, fa, Operand::B, fb),
            |own, f, other| declared.beside_rim(own, f, own.other(), other),
            band,
        )?;
        // A touching vertex whose partner runs along the face, which
        // refuses should the pair read a sector pair on one plane.
        let mut along = None;
        let (a_at, b_at) = (
            a.resolve_vertex_point(c.a, Proven),
            b.resolve_vertex_point(c.b, Proven),
        );
        for (operand, vertex, own, other, partner, at, own_at) in [
            (Operand::A, c.a, &a_sectors, &b_sectors, c.b, b_at, a_at),
            (Operand::B, c.b, &b_sectors, &a_sectors, c.a, a_at, b_at),
        ] {
            let pair = vtxfac::Partner {
                vertex: partner,
                at,
                sectors: other.clone(),
            };
            match touches.get_mut(&(operand, vertex)) {
                Some(touch) => {
                    let face = touch.face;
                    let along_face = |along| BooleanError::PartnerAlongFace {
                        operand,
                        vertex,
                        face,
                        partner,
                        along,
                    };
                    match vtxfac::partner_side(&pair, own_at, touch.datum, touch.flush, band)? {
                        vtxfac::PartnerRead::Side { along: on } => {
                            if on {
                                along.get_or_insert(along_face(AlongFace::FacesInOnePlane));
                            }
                            touch.own.get_or_insert_with(|| own.clone());
                            touch.pairs.push(pair);
                        }
                        vtxfac::PartnerRead::Across => {
                            return Err(BooleanError::VertexReadTwice {
                                operand,
                                vertex,
                                reads: [SectorRead::Pierce(face), SectorRead::Pair(partner)],
                                in_band: None,
                            });
                        }
                        vtxfac::PartnerRead::Along(how) => return Err(along_face(how)),
                    }
                }
                None => paired
                    .entry((operand, vertex))
                    .or_insert_with(|| (own.clone(), Vec::new()))
                    .1
                    .push(pair),
            }
        }
        let mut records = sectors::pair_search(
            ([&a, &b], [c.a, c.b]),
            [&a_sectors, &b_sectors],
            &contacts,
            |fa, fb| declared.glued_use((Operand::A, &a, fa), (Operand::B, &b, fb)),
            |fa, fb| declared.touch(Operand::A, fa, Operand::B, fb),
            &pair_stars.1,
            band,
        )?;
        // A partner along the touched face, its side unread, refuses
        // where a sector pair's every bound reads on the other's face
        // near the vertex (the records the coincidence lump reads among
        // them), before `recl_sectors` reads one.
        if let Some(refusal) = along
            && records.iter().any(sectors::PairRecord::all_on)
        {
            return Err(refusal);
        }
        // The codes as first read, which the germ loci are derived from.
        let mut raw = records.clone();
        recl::recl_sectors(
            (&pair_stars.1, [c.a, c.b]),
            &mut records,
            &mut raw,
            &a_sectors,
            &b_sectors,
            &a,
            &b,
            op,
            &declared,
            band,
            &mut covered,
            &mut fates,
        )?;
        let sector_read = (records.clone(), raw.clone());
        let mut touched = Vec::new();
        recl::recl_edges(
            &mut records,
            &mut raw,
            &a_sectors,
            &b_sectors,
            &a,
            &b,
            op,
            &declared,
            band,
            &recl::Reversed::default(),
            held_faces(&touches, c),
            &mut touched,
            &tips,
        )?;
        line_touches.extend(touched.into_iter().map(|he| (i, he)));
        // A crossing that runs between two vertices of one operand, across a
        // face that passes the point at both, is minted at neither: inside an
        // arc from one to the other, or along an edge at each, which leaves
        // each pair an odd count.
        let crossings = || records.iter().filter(|r| r.survives());
        probe::pair(
            (c.a, c.b),
            a_at,
            crossings().count(),
            records.iter().filter(|r| r.between.is_some()).count(),
            crossings().filter(|r| r.between.is_some()).count(),
            [(Operand::A, c.a), (Operand::B, c.b)].map(|(o, v)| pair_stars.1.between(o, v).map(|(_, e)| e)),
        );
        let between = crossings().find_map(|r| r.between).or_else(|| {
            let odd = !crossings().count().is_multiple_of(2);
            [(Operand::A, c.a), (Operand::B, c.b)]
                .into_iter()
                .filter(|_| odd)
                .find_map(|(operand, vertex)| {
                    let (face, ends) = pair_stars.1.between(operand, vertex)?;
                    Some((operand, face, ends))
                })
        });
        for r in records.iter().filter(|r| r.survives()) {
            let (x, y) = (&a_sectors[r.a], &b_sectors[r.b]);
            let m = x.tangent().vec().cross(y.tangent().vec());
            let raw_r = raw.iter().find(|q| (q.a, q.b) == (r.a, r.b));
            probe::say(format!(
                "REC {:?} {:?} secs {} {} faces {:?} {:?} ray {:?} m {:?} co {} sa {:?} sb {:?} raw {:?} bounds {:?} {:?} / {:?} {:?}",
                c.a, c.b, r.a, r.b, x.face, y.face, r.ray, probe::v(m), r.coincident.is_some(), r.sa, r.sb,
                raw_r.map(|q| (q.sa, q.sb)), probe::v(x.start), probe::v(x.end), probe::v(y.start), probe::v(y.end)
            ));
        }
        if probe::mutant() != 9
            && let Some((operand, face, vertices)) = between
        {
            return Err(BooleanError::RunBetweenVertices {
                operand,
                face,
                vertices,
            });
        }
        classified.push((c, a_sectors, b_sectors, records, raw, sector_read));
    }
    let mut read = Vec::with_capacity(touches.len() + paired.len());
    let own_point = |operand: Operand, vertex| match operand {
        Operand::A => a.resolve_vertex_point(vertex, Proven),
        Operand::B => b.resolve_vertex_point(vertex, Proven),
    };
    for (&(operand, vertex), touch) in &touches {
        // A touching vertex classes every edge or refuses, as it did
        // before its touch was read at all.
        let own = touch.own.as_deref().unwrap_or_default();
        let edges: Vec<_> = touch.classes.iter().map(|&(he, _)| he).collect();
        let classes = vtxfac::cone_classes(
            own_point(operand, vertex),
            own,
            &edges,
            (operand.other(), &touch.pairs),
            Some((touch.face, touch.datum.normal, &touch.read_against)),
            band,
        )?
        .map_err(|edge| BooleanError::VertexReadTwice {
            operand,
            vertex,
            reads: [
                SectorRead::Pierce(touch.face),
                SectorRead::Pair(touch.pairs[0].vertex),
            ],
            in_band: Some(edge),
        })?;
        read.push(((operand, vertex), classes));
    }
    for (&(operand, vertex), (own, pairs)) in &paired {
        let edges: Vec<_> = own.iter().filter(|s| s.end_edge()).map(|s| s.he).collect();
        let classes = vtxfac::cone_classes(
            own_point(operand, vertex),
            own,
            &edges,
            (operand.other(), pairs),
            None,
            band,
        )?;
        let classes = match (classes, pairs.as_slice()) {
            (Ok(classes), _) => classes,
            (Err(in_band), [one]) => {
                unread_partners.push(UnreadPartner {
                    operand,
                    vertex,
                    partner: one.vertex,
                    in_band,
                });
                Vec::new()
            }
            (Err(edge), pairs) => {
                return Err(BooleanError::VertexReadTwice {
                    operand,
                    vertex,
                    reads: [
                        SectorRead::Pair(pairs[0].vertex),
                        SectorRead::Pair(pairs[1].vertex),
                    ],
                    in_band: Some(edge),
                });
            }
        };
        read.push(((operand, vertex), classes));
    }
    for ((operand, vertex), classes) in read {
        let body = match operand {
            Operand::A => &a,
            Operand::B => &b,
        };
        edge_classes.extend(piece_classes(body, operand, vertex, &classes, &mints)?);
    }
    // An edge of a shared vertex that two crossing pairs' edge-edge
    // germs run along folds Out in each of them (`recl::Reversed`).
    // Read before the insertion moves any edge's end onto a copy.
    let ee = touch_rows(&a, &b, &vv, &line_touches)?;
    let both = |w: &_, a_s: &_, b_s: &_| {
        let bound = |a_side| recl::edge_edge_bound(w, a_s, b_s, a_side);
        bound(true).zip(bound(false))
    };
    // Every germ, those the pair folded away too: that it folds says what
    // becomes of the edges, and not whether they share the line.
    let germs = classified
        .iter()
        .flat_map(|(_, a_s, b_s, _, raw, _)| raw.iter().filter_map(|w| both(w, a_s, b_s)));
    let shared_rims = shared_rims(&a, &b, germs, &mints)?;
    let edge_germs: Vec<[Vec<HalfEdgeKey>; 2]> = classified
        .iter()
        .map(|(_, a_s, b_s, records, raw, _)| {
            [true, false].map(|a_side| {
                records
                    .iter()
                    .zip(raw)
                    .filter(|(r, _)| r.survives())
                    .filter_map(|(_, w)| recl::edge_edge_bound(w, a_s, b_s, a_side))
                    .collect()
            })
        })
        .collect();
    for i in 0..classified.len() {
        let mut reversed = recl::Reversed::default();
        for (slot, list) in [&mut reversed.a, &mut reversed.b].into_iter().enumerate() {
            let key = |c: &VvContact| if slot == 0 { c.a } else { c.b };
            list.extend(edge_germs[i][slot].iter().copied().filter(|he| {
                (0..vv.len()).any(|j| {
                    j != i && key(&vv[j]) == key(&vv[i]) && edge_germs[j][slot].contains(he)
                })
            }));
        }
        if reversed.a.is_empty() && reversed.b.is_empty() {
            continue;
        }
        let (_, a_sectors, b_sectors, records, raw, (sector_records, sector_raw)) =
            &mut classified[i];
        (*records, *raw) = (sector_records.clone(), sector_raw.clone());
        let mut retouched = Vec::new();
        recl::recl_edges(
            records,
            raw,
            a_sectors,
            b_sectors,
            &a,
            &b,
            op,
            &declared,
            band,
            &reversed,
            held_faces(&touches, vv[i].record),
            &mut retouched,
            &tips,
        )?;
        // A reversal moves a germ between flankers, after the touch is
        // read: the pass reads the touches the first did.
        let first = line_touches
            .iter()
            .filter(|(j, _)| *j == i)
            .map(|(_, he)| he);
        if !retouched.iter().eq(first) {
            return Err(BooleanError::ClassificationInvariant {
                what: "a reversed edge pass reads other touches than the first pass at its vertex pair",
            });
        }
    }
    let crossing: Vec<bool> = classified
        .iter()
        .map(|(_, _, _, records, ..)| records.iter().any(sectors::PairRecord::survives))
        .collect();
    let leads = insert::pairing_leads(
        &classified.iter().map(|(c, ..)| *c).collect::<Vec<_>>(),
        &crossing,
    );
    let mut plans = classified
        .iter()
        .zip(leads)
        .map(|((c, a_sectors, b_sectors, records, raw, _), lead)| {
            insert::plan_null_pairs(
                &a, &b, *c, a_sectors, b_sectors, records, raw, &declared, &contacts, op, lead,
                band,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    #[cfg_attr(not(any(test, feature = "test-support")), allow(unused_mut))]
    let mut orbits: Vec<_> = classified
        .iter()
        .map(|(_, a_sectors, b_sectors, ..)| (a_sectors.as_slice(), b_sectors.as_slice()))
        .collect();
    #[cfg(any(test, feature = "test-support"))]
    insert::reverse_when_asked(&mut plans, &mut orbits);
    insert::reconcile_shared(&mut plans, &orbits, band)?;
    let out = insert::mint_plans(&mut a, &mut b, &plans, &orbits, band)?;
    null_edges.extend(out.edges)?;
    null_pairs.extend(out.pairs);
    let NullEdges {
        records: null_edges,
        copies,
    } = null_edges;
    let fates = fate::border_fates(fates, &covered, &null_edges, (&a, &b), |body| {
        crate::census::collinear_overlaps(body, band)
            .map(|lines| lines.into_iter().map(|line| line.edges).collect())
            .map_err(ops::collinear_escalated)
    })?;
    let rest_contacts = decls
        .pairs
        .iter()
        .filter(|d| d.class() == GlueClass::Rest)
        .map(|d| (d.a, d.b))
        .filter(|pair| declared.verified.one_carrier.contains_key(pair))
        .collect();
    let junction_contacts = declared.verified.junction.keys().copied().collect();
    let point_touches = declared.verified.point_touches.keys().copied().collect();

    a.sweep_and_close();
    b.sweep_and_close();
    let edge_classes = with_copies(edge_classes, &null_edges);
    let unread_partners = with_copies(unread_partners, &null_edges);
    // A vertex read no partner of holds no class: naming reads the
    // list, never a missing row, as the reason. The copies keep it so
    // where a null edge's other end has no pair of its own, as an end
    // `insert::mint_plans` mints after the pair reading never does; an
    // end minted before it (a pierce ring's, `node::mint_nodes`') that
    // met a pair of its own would lend the listed vertex its classes,
    // and this says so in a debug build.
    debug_assert!(
        !edge_classes.iter().any(|c| unread_partners
            .iter()
            .any(|u| (u.operand, u.vertex) == (c.operand, c.vertex))),
        "a vertex read no partner of holds an edge class"
    );
    let kept = glue::touched(
        &declared.verified.coincidences,
        &pending,
        &mints,
        [a_operand, b_operand],
    );
    let coincidences = kept
        .iter()
        .map(|&i| declared.verified.coincidences[i])
        .collect();
    // A face–face row's tangency meets on the faces it names, so its
    // row is kept.
    let glued = glued
        .into_iter()
        .map(|(k, row)| {
            kept.binary_search(&row)
                .map(|at| (k, reduce::index(at)))
                .map_err(|_| BooleanError::JoinDesync {
                    what: "a face–face record's tangency row is not among the op's coincidences",
                })
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(BooleanReduction {
        op,
        slit_tips: tips,
        a: carved_a,
        b: carved_b,
        contacts: {
            let mut contacts = contacts;
            for row in ee {
                contacts.push(Cited::new(row.record.cells(), row.cites));
            }
            contacts
        },
        null_edges,
        copies,
        null_pairs,
        pierce_rings,
        ring_ties,
        covered: covered
            .into_iter()
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect(),
        fates,
        rest_contacts,
        junction_contacts,
        point_touches,
        coincident,
        mints,
        edge_classes,
        shared_rims,
        unread_partners,
        coincidences,
        glued,
        tangent_loci: declared.verified.loci.clone(),
        tangent_partings: declared.verified.partings.clone(),
        pending,
        sections: declared.sections,
    })
}

/// **The reduction's edge-edge rows**: for each touch the
/// classification read at vertex pair `vv[i]` (`recl::recl_edges`), the
/// two half-edges' edges, where both are lines, recorded as A's edge
/// and B's. The reduction split each edge at every vertex of the other
/// lying on it, so the two edges run between the same two points, each
/// a vertex pair the classification reads, and it reads the touch at
/// both. The row cites what C3's shortest chain asks of a pair two
/// vertex identities imply: the vertex records at its two ends, the two
/// pairs it was read at. Read before the insertion, while every edge
/// still ends at the vertex its row names. A touch along two curved
/// edges writes no row: two arcs leaving a vertex along one tangent
/// need not coincide.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] where a half-edge does not resolve or
/// its edge does not end at the pair's vertex;
/// [`BooleanError::ClassificationInvariant`] where a touch is read at
/// other than its two ends: an end with no vertex record is a bound D1
/// never infers.
fn touch_rows<T: Real>(
    a: &Body<T>,
    b: &Body<T>,
    vv: &[KindRow<'_, VvContact>],
    touches: &[(usize, [HalfEdgeKey; 2])],
) -> Result<Vec<Cited<EeContact>>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    // The edge `he` lies on, which ends at `near`.
    let edge = |body: &Body<T>, he: HalfEdgeKey, near: VertexKey| {
        let edge = body
            .get_half_edge(he)
            .map(|h| h.edge)
            .ok_or_else(|| desync("a touch's half-edge does not resolve"))?;
        match body.edge_vertices(edge) {
            Some((v, w)) if near == v || near == w => Ok(edge),
            Some(_) => Err(desync("a touch's edge does not end at its vertex pair")),
            None => Err(desync("a touch's edge does not resolve")),
        }
    };
    // Each pair of edges, and the vertex pairs it was read at.
    let mut read: Vec<(EeContact, Vec<usize>)> = Vec::new();
    for &(i, [ha, hb]) in touches {
        let ea = edge(a, ha, vv[i].a)?;
        let eb = edge(b, hb, vv[i].b)?;
        if !(crate::census::edge_is_line(a, ea) && crate::census::edge_is_line(b, eb)) {
            continue;
        }
        let pair = EeContact { a: ea, b: eb };
        match read.iter_mut().find(|(p, _)| *p == pair) {
            Some((_, ends)) if ends.contains(&i) => {}
            Some((_, ends)) => ends.push(i),
            None => read.push((pair, vec![i])),
        }
    }
    read.into_iter()
        .map(|(pair, ends)| match ends[..] {
            [here, there] => Ok(Cited::new(pair, vv[here].cites.union(vv[there].cites))),
            _ => Err(BooleanError::ClassificationInvariant {
                what: "two edges touching along a line are read at other than their two ends",
            }),
        })
        .collect()
}

/// **Each operand's face through a vertex pair's point** that the other
/// operand's vertex of the pair touches, A's then B's
/// ([`recl::HeldFace`]).
fn held_faces<T: Real>(
    touches: &std::collections::BTreeMap<(Operand, VertexKey), Touch<T>>,
    c: VvContact,
) -> [Option<recl::HeldFace<T>>; 2] {
    [(Operand::B, c.b, c.a), (Operand::A, c.a, c.b)].map(|(operand, vertex, partner)| {
        touches.get(&(operand, vertex)).map(|t| recl::HeldFace {
            datum: t.datum,
            operand,
            vertex,
            face: t.face,
            partner,
        })
    })
}

/// A vertex that touches a face and pairs ([`vtxfac::cone_classes`]).
struct Touch<T: Real> {
    /// Its pierce's classes, as first read.
    classes: Vec<(HalfEdgeKey, SideCode)>,
    /// The datum each of them was read against.
    read_against: Vec<(HalfEdgeKey, vtxfac::PierceDatum<T::Value>)>,
    /// The pierced face's datum.
    datum: vtxfac::PierceDatum<T::Value>,
    /// Whether a sector of its pierce lies in the face's plane.
    flush: bool,
    /// The pierced face.
    face: FaceKey,
    /// Its own sectors, as its first pair read them (`None` before it):
    /// a re-read pierce writes nothing, so its orbit is the operand's.
    own: Option<Vec<sectors::BoolSector<T>>>,
    /// Its partners, in pair order.
    pairs: Vec<vtxfac::Partner<T>>,
}

/// The reduction's null edges as it records them, both operands, in
/// insertion order, with each operand's copies: every end of a null
/// edge other than the vertex it was minted at, which the null edge
/// minted ([`mev_null_run`](crate::Body::mev_null_run)).
struct NullEdges<T: Real> {
    records: Vec<BoolNullEdgeRecord<T>>,
    copies: [crate::lineage::NullEdgeCopies; 2],
}

impl<T: Real> Default for NullEdges<T> {
    fn default() -> Self {
        Self {
            records: Vec::new(),
            copies: Operand::BOTH.map(|operand| {
                crate::lineage::NullEdgeCopies::new(crate::lineage::LineageRows::NullEdgeCopies(
                    operand,
                ))
            }),
        }
    }
}

impl<T: Real> NullEdges<T> {
    /// Records `minted`, each copy checked as it is added.
    ///
    /// # Errors
    ///
    /// [`BooleanError::LineageRow`] where a copy is not one the null edge
    /// minted: an earlier record names it.
    fn extend(
        &mut self,
        minted: impl IntoIterator<Item = BoolNullEdgeRecord<T>>,
    ) -> Result<(), BooleanError> {
        for r in minted {
            let copies = &mut self.copies[r.operand.index()];
            for end in [r.attr.below_end, r.attr.above_end] {
                if end != r.at_vertex {
                    copies.push((end, r.at_vertex))?;
                }
            }
            self.records.push(r);
        }
        Ok(())
    }
}

/// The two vertices each null edge joins, `(operand, below end, above
/// end)` in clone keys (`BooleanNaming::null_copies`).
pub(super) fn null_copy_rows<T: Real>(
    null_edges: &[BoolNullEdgeRecord<T>],
) -> Vec<(Operand, VertexKey, VertexKey)> {
    null_edges
        .iter()
        .map(|r| (r.operand, r.attr.below_end, r.attr.above_end))
        .collect()
}

/// A record kept at one operand vertex, which the null edges' copies
/// of that vertex hold too ([`with_copies`]).
trait AtVertex: Copy + Ord {
    /// The operand and vertex it is kept at.
    fn at(&self) -> (Operand, VertexKey);
    /// The same record kept at `vertex` instead.
    fn moved(self, vertex: VertexKey) -> Self;
}

impl AtVertex for EdgePieceClass {
    fn at(&self) -> (Operand, VertexKey) {
        (self.operand, self.vertex)
    }
    fn moved(self, vertex: VertexKey) -> Self {
        Self { vertex, ..self }
    }
}

impl AtVertex for UnreadPartner {
    fn at(&self) -> (Operand, VertexKey) {
        (self.operand, self.vertex)
    }
    fn moved(self, vertex: VertexKey) -> Self {
        Self { vertex, ..self }
    }
}

/// `rows`, kept at every vertex the null edges join a row's vertex to
/// as well: the copies lie on its point, and the join hands each of
/// them some of its edges. An edge class is so read at each copy, and
/// an unread partner listed at each. Sorted and deduplicated.
fn with_copies<T: Real, R: AtVertex>(
    mut rows: Vec<R>,
    null_edges: &[BoolNullEdgeRecord<T>],
) -> Vec<R> {
    loop {
        let mut copied = Vec::new();
        for r in null_edges {
            let (x, y) = (r.attr.below_end, r.attr.above_end);
            for row in rows.iter().filter(|row| row.at().0 == r.operand) {
                for (from, to) in [(x, y), (y, x)] {
                    if row.at().1 == from {
                        copied.push(row.moved(to));
                    }
                }
            }
        }
        let before = rows.len();
        rows.extend(copied);
        rows.sort();
        rows.dedup();
        if rows.len() == before {
            return rows;
        }
    }
}

/// The rows ([`EdgePieceClass`]) for one classified vertex of
/// `operand`'s clone `body`: each edge, by the half-edge leaving
/// `vertex` along it, with its class. The edge is read back through
/// `splits` to the operand edge it lies on.
fn piece_classes<T: Real>(
    body: &Body<T>,
    operand: Operand,
    vertex: VertexKey,
    classes: &[(HalfEdgeKey, SideCode)],
    splits: &Mints,
) -> Result<Vec<EdgePieceClass>, BooleanError> {
    let desync = |what| BooleanError::ClassificationInvariant { what };
    let mut out = Vec::with_capacity(classes.len());
    for &(he, class) in classes {
        let piece = body
            .get_half_edge(he)
            .ok_or_else(|| desync("a classified half-edge does not resolve in its clone"))?
            .edge;
        let starts = body
            .get_edge(piece)
            .ok_or_else(|| desync("a classified edge does not resolve in its clone"))?
            .he_plus
            == he;
        out.push(EdgePieceClass {
            operand,
            vertex,
            edge: splits.root(operand, piece),
            starts,
            class,
        });
    }
    Ok(out)
}

/// The pairs of operand edges that `germs`, the half-edges in A's clone and
/// B's of each germ that runs along an edge of both, say share a line
/// ([`SharedRim`]), sorted, each once.
fn shared_rims<T: Real>(
    a: &Body<T>,
    b: &Body<T>,
    germs: impl IntoIterator<Item = (HalfEdgeKey, HalfEdgeKey)>,
    splits: &Mints,
) -> Result<Vec<SharedRim>, BooleanError> {
    let edge = |body: &Body<T>, operand, he| {
        body.get_half_edge(he)
            .map(|h| splits.root(operand, h.edge))
            .ok_or(BooleanError::ClassificationInvariant {
                what: "a germ's half-edge does not resolve in its clone",
            })
    };
    let rims = germs
        .into_iter()
        .map(|(ha, hb)| {
            Ok(SharedRim {
                a: edge(a, Operand::A, ha)?,
                b: edge(b, Operand::B, hb)?,
            })
        })
        .collect::<Result<std::collections::BTreeSet<_>, BooleanError>>()?;
    Ok(rims.into_iter().collect())
}

/// **The declaration door**: EVERY glued pair's decision recorded
/// before the op runs, per class, on the margin that decided it, whether
/// this operation decided it ([`Glued`]) or a fold step was handed it
/// ([`GivenDecision`]): a `Rest` or continuation pair on the margin it
/// was decided one on ([`one_carrier_row`]), a tangency on the touch's
/// margin along its locus ([`verify_distinct`], routed along a rim by
/// [`route_rim`]), a junction on its rim's. No pair is read again: a
/// handed tangency's line is the deciding operation's, placed against
/// this step's faces ([`witness_span`]), and a handed one-carrier pair's
/// use is its orientation restated on the step's faces. Where a tangent
/// line runs through both faces' interiors ([`locus_through_both_faces`])
/// the touch is a face–face row too. A record's meaning, handed with no
/// deciding reading, records no row.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for a pair glued on no
/// decision; the placement's own refusal.
///
/// # Panics
///
/// Where a handed pair's face does not resolve: the operand gate
/// (`validate_declarations`) resolved every one.
fn verify_glued_contacts<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    b: &Body<T>,
    decls: &Glue<T>,
    band: Band,
) -> Result<VerifiedGlue<T>, BooleanError> {
    let invariant = |what| BooleanError::ClassificationInvariant { what };
    let kind = |body: &Body<T>, f| body.proven_face(f).expect_described().kind();
    let mut verified = VerifiedGlue::default();
    for pair in &decls.pairs {
        let (fa, fb) = (pair.a, pair.b);
        match (pair.decided(), pair.given()) {
            (Some(Glued::Tangent(tangency)), _) => verified.record_tangency(
                [(a, fa), (b, fb)],
                tangency.kinds,
                (tangency.curve, tangency.overlap),
                tangency.margin,
                tangency.parting,
                band,
            )?,
            // A handed line is placed against the step's own faces
            // ([`witness_span`]); a handed circle is read over its whole
            // turn.
            (
                None,
                Some(GivenDecision::Tangent {
                    margin,
                    locus,
                    parting,
                }),
            ) => {
                let overlap = match locus {
                    Some(crate::rim_wedge::Locus::Line(line)) => {
                        Some(witness_span(a, fa, b, fb, &line, band)?.1)
                    }
                    Some(crate::rim_wedge::Locus::Rim(_)) => {
                        Some(crate::rim_wedge::Locus::<T>::period())
                    }
                    None => None,
                };
                verified.record_tangency(
                    [(a, fa), (b, fb)],
                    (kind(a, fa), kind(b, fb)),
                    (locus, overlap),
                    margin,
                    parting,
                    band,
                )?;
            }
            (Some(Glued::Junction(junction)), _) => {
                verified
                    .coincidences
                    .push(junction_row(fa, fb, junction.margin));
                verified.junction.insert(
                    (fa, fb),
                    JunctionCert {
                        kinds: junction.kinds,
                        rim: Some(junction.rim),
                        touch: junction.touch,
                    },
                );
            }
            // A handed junction carries no rim and no touch: the rim's
            // placement is the deciding operation's own.
            (None, Some(GivenDecision::Junction { margin })) => {
                verified.coincidences.push(junction_row(fa, fb, margin));
                verified.junction.insert(
                    (fa, fb),
                    JunctionCert {
                        kinds: (kind(a, fa), kind(b, fb)),
                        rim: None,
                        touch: crate::rim_wedge::Touch::default(),
                    },
                );
            }
            (Some(Glued::OneCarrier { verdict, .. }), _) => {
                let margin = verdict.margin();
                verified
                    .one_carrier
                    .insert((fa, fb), OneCarrierGlue::read(verdict));
                verified
                    .coincidences
                    .push(one_carrier_row(a, fa, b, fb, pair.class(), margin));
            }
            // The fact, and no row.
            (Some(Glued::Parted(verdict)), _) => {
                verified
                    .one_carrier
                    .insert((fa, fb), OneCarrierGlue::read(verdict));
            }
            (
                None,
                Some(GivenDecision::Rest { margin } | GivenDecision::Continuation { margin }),
            ) => {
                let glue = pair
                    .one_carrier_glue()
                    .ok_or(invariant("a given one-carrier pair carries no verdict"))?;
                verified.one_carrier.insert((fa, fb), glue);
                if let Some(margin) = margin {
                    verified
                        .coincidences
                        .push(one_carrier_row(a, fa, b, fb, pair.class(), margin));
                }
            }
            // Placed by the declaration door against the step's own
            // faces ([`point_touch::given`]).
            (None, Some(GivenDecision::PointTouch { .. })) => {}
            (None, None) => {
                return Err(invariant(
                    "the declaration door: a glued pair carries no decision",
                ));
            }
        }
    }
    Ok(verified)
}

impl<T: geom_brep::ScalarLanes> VerifiedGlue<T> {
    /// **A glued tangency as the declaration door records it**, decided
    /// here or handed: where its locus and the faces' extents along it
    /// (`overlap`) are both known, the touch through both faces'
    /// interiors ([`record_touch`]) and the locus; its row on `margin`;
    /// what the cover reads of it; a coaxial circle's parting radius.
    ///
    /// # Errors
    ///
    /// The placement's own refusal.
    fn record_tangency(
        &mut self,
        faces: [(&Body<T>, FaceKey); 2],
        kinds: (geom::SurfaceKind, geom::SurfaceKind),
        (curve, overlap): (Option<crate::rim_wedge::Locus<T>>, Option<(T, T)>),
        margin: MarginDiag,
        parting: Option<T>,
        band: Band,
    ) -> Result<(), BooleanError> {
        let pair = (faces[0].1, faces[1].1);
        if let (Some(locus), Some(both)) = (curve, overlap) {
            record_touch(self, faces, kinds, (locus, both), margin, band)?;
            self.loci.insert(pair, locus);
            self.spans.insert(pair, both);
        }
        self.coincidences.push(tangent_row(pair.0, pair.1, margin));
        self.tangent.insert(
            pair,
            TangentCert {
                kinds,
                curve: curve.is_some(),
            },
        );
        if let Some(parting) = parting {
            self.partings.insert(pair, parting);
        }
        Ok(())
    }

    /// A point touch as the declaration door records it: its row, on
    /// the margin that decided it, the pair the certificates answer
    /// without its section, and the face–face touch that cites the row
    /// or the vertex the vertex pass reads it at.
    fn record_point_touch(&mut self, touch: point_touch::PointTouch) {
        if touch.at == point_touch::Where::Held {
            self.touches.push(GluedTouch {
                a: touch.a,
                b: touch.b,
                margin: touch.margin,
                row: self.coincidences.len(),
            });
        }
        self.coincidences
            .push(tangent_row(touch.a, touch.b, touch.margin));
        self.point_touches.insert((touch.a, touch.b), touch.at);
    }
}

/// **A glued tangency's touch**, where its locus runs through both faces'
/// interiors ([`locus_through_both_faces`], over where the faces' extents
/// along it meet): a face–face row ([`VerifiedGlue::touches`]) citing the
/// tangency's row, the next one recorded, on `margin`. Whether it does.
fn record_touch<T: geom_brep::ScalarLanes>(
    verified: &mut VerifiedGlue<T>,
    [(a, fa), (b, fb)]: [(&Body<T>, FaceKey); 2],
    kinds: (geom::SurfaceKind, geom::SurfaceKind),
    (locus, overlap): (crate::rim_wedge::Locus<T>, (T, T)),
    margin: MarginDiag,
    band: Band,
) -> Result<bool, BooleanError> {
    let through = locus_through_both_faces(
        [(a, fa, Operand::A, kinds.0), (b, fb, Operand::B, kinds.1)],
        &locus.curve(),
        overlap,
        DeclarationRead::Spent(GlueClass::Tangent),
        band,
    )?;
    if through {
        verified.touches.push(GluedTouch {
            a: fa,
            b: fb,
            margin,
            row: verified.coincidences.len(),
        });
    }
    Ok(through)
}

/// The row a glued tangency records: the tangency the witness lane
/// decided along its locus, or the point-touch door at its point
/// ([`point_touch`]), on the margin that decided it.
fn tangent_row(fa: FaceKey, fb: FaceKey, margin: MarginDiag) -> crate::Coincidence {
    crate::Coincidence {
        cells: [
            crate::RowCell::face(Operand::A, fa),
            crate::RowCell::face(Operand::B, fb),
        ],
        more: [None; 3],
        relation: crate::Relation::SurfaceTangent,
        site: crate::DecisionSite::TangentWitness,
        margin,
        discharge: crate::Discharge::of(margin),
    }
}

/// The row a glued rim junction records: the rim's identity, on which
/// the routed wedge, the departures and the convex rim edges were
/// decided with it ([`GluedJunction`]), never a touch along the rim.
fn junction_row(fa: FaceKey, fb: FaceKey, margin: MarginDiag) -> crate::Coincidence {
    crate::Coincidence {
        cells: [
            crate::RowCell::face(Operand::A, fa),
            crate::RowCell::face(Operand::B, fb),
        ],
        more: [None; 3],
        relation: crate::Relation::RimJunction,
        site: crate::DecisionSite::RimJunction,
        margin,
        discharge: crate::Discharge::of(margin),
    }
}

/// **The row a one-carrier pair the glue door decided records**: its
/// class's relation, on the margin the door decided it on, at the
/// ladder that read it.
fn one_carrier_row<T: Decide>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    class: GlueClass,
    margin: MarginDiag,
) -> crate::Coincidence {
    crate::Coincidence {
        cells: [
            crate::RowCell::face(Operand::A, fa),
            crate::RowCell::face(Operand::B, fb),
        ],
        more: [None; 3],
        relation: class.relation(),
        site: decided_site(a, fa, b, fb),
        margin,
        discharge: crate::Discharge::of(margin),
    }
}

/// Which ladder decided a one-carrier pair: the plane ladder where both
/// faces are planes, the carrier ladder otherwise.
fn decided_site<T: Decide>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
) -> crate::DecisionSite {
    let plane = |body: &Body<T>, f| {
        matches!(
            crate::face_normal::face_carrier_desc(body, f),
            Some(CarrierDesc::Plane(_))
        )
    };
    if plane(a, fa) && plane(b, fb) {
        crate::DecisionSite::PlaneLadder
    } else {
        crate::DecisionSite::CarrierLadder
    }
}

/// **Why the door's tangency check did not certify a pair.**
pub(crate) enum TangencyFailure {
    /// A definite verdict that the pair is not tangent along its locus
    /// (apart, crossing, normals independent, sides mixed, a bad
    /// witness), or that no curve is there for it to be tangent along (a
    /// plane across a cylinder's axis): the pair is not glued, at any
    /// member of a box that decides it.
    NotTangent,
    /// No reading says: no witness locus is built for the pair's kinds in
    /// its pose, or the jet certificate does not reach it.
    Unsupported,
    /// A refusal no reading of the pair settles: an in-band margin, an
    /// unreadable face.
    Refused(BooleanError),
    /// Along a rim, a junction the routing places outside what the zip
    /// builds (a cusp, or one it cannot place): the pair is not glued.
    Unrouted,
}

/// What [`BooleanError::JunctionEndUnread`] does not read.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph as its home). A Rust
/// caller can already name and match it — `pncad` re-exports `topo`
/// whole — and the Python door says which refusal it rides in
/// (`junction_end_unread`) and carries its sentence, which names the two
/// kinds or the window. Publishing it owes the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must tell a missing lane from
/// a missing window** without reading the sentence. When the façade
/// carries the reading, delete this paragraph and the disposition row
/// with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JunctionEndGap {
    /// The end-root door has no lane for the edge's carrier and the
    /// face's surface.
    NoLane {
        /// The edge's carrier.
        curve: geom::CurveKind,
        /// The face's surface.
        surface: geom::SurfaceKind,
    },
    /// No window past the end holds its root's order, none ends clear of
    /// the surface, or the edge does not hold its own face's side of the
    /// rim over the window's spread, or that spread reaches past where the
    /// side is read: the other face's carrier one sheet over it, the rim
    /// turning by at most half a radian.
    Window,
    /// The edge is closed and has no such window past one of its ends. The
    /// two leave the rim opposite ways, so no turn of the parts opens one.
    Closed,
    /// Some boundary of the other face, other than the rim, is not decided
    /// farther from the end than the window's spread: the face may reach a
    /// root of the edge on its carrier there.
    NearBoundary,
    /// The end lies where two stretches of the junction meet, ridden
    /// opposite ways: the rim names no side of it.
    OpposedStretches,
    /// The end lies where the junction's touch stops, at a corner of the
    /// other face not decided within π: the face may hold a sector on the
    /// edge's own side of the rim.
    ReflexCorner,
}

/// What the door's tangency check certified of a pair.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tangency<T: Real> {
    /// The two carriers' kinds, A's first.
    pub(crate) kinds: (geom::SurfaceKind, geom::SurfaceKind),
    /// The margin that decided the touch (the pair's separation along
    /// the witness, `contact_verify`'s `ContactVerifyRead::Touch`),
    /// standing jointly for the locus it was read along (the line's gap,
    /// or the shared rim's identity).
    pub(crate) margin: MarginDiag,
    /// The locus as decided, to be handed on: the witness lane's line or
    /// a coaxial pair's circle; none along a rim both faces end on.
    pub(crate) curve: Option<crate::rim_wedge::Locus<T>>,
    /// Where both faces' extents along the locus meet (a circle's whole
    /// turn); none along a rim.
    pub(crate) overlap: Option<(T, T)>,
    /// The radius a coaxial circle's carriers part at across it, read
    /// from above ([`geom_brep::CoaxialTangent::parting`]); none along a
    /// line or a rim.
    pub(in crate::boolean) parting: Option<T>,
}

/// What [`GluedPairs`] keeps of a glued rim junction: its carriers'
/// kinds, which the cover reads, and the rim the junction was certified
/// over, which its sector readers place their sites on
/// ([`GluedPairs::junction`]).
#[derive(Clone, Debug)]
pub(in crate::boolean) struct JunctionCert<T: Real> {
    /// The two carriers' kinds, A's first.
    pub(in crate::boolean) kinds: (geom::SurfaceKind, geom::SurfaceKind),
    /// The rim, and whether the carriers meet there alone; none for a given
    /// junction, whose record carries no circle.
    pub(in crate::boolean) rim: Option<JunctionRim<T>>,
    /// Where along the rim the junction was glued
    /// ([`crate::rim_wedge::Touch`]); empty for a given junction.
    pub(in crate::boolean) touch: crate::rim_wedge::Touch<T>,
}

impl<T: Real> JunctionCert<T> {
    /// The circle both faces end on.
    pub(in crate::boolean) fn rim(&self) -> Option<crate::rim_wedge::Rim<T>> {
        self.rim.map(|rim| rim.on)
    }

    /// That circle, where the two carriers meet along it and nowhere else
    /// ([`JunctionRim::alone`]).
    pub(in crate::boolean) fn alone(&self) -> Option<crate::rim_wedge::Rim<T>> {
        self.rim.filter(|rim| rim.alone).map(|rim| rim.on)
    }
}

/// What [`GluedPairs`] keeps of a glued tangency: its carriers' kinds
/// and whether its locus is a line or a coaxial circle the section
/// reading certifies, which is what the one-sided cover reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TangentCert {
    /// The two carriers' kinds, A's first.
    pub(crate) kinds: (geom::SurfaceKind, geom::SurfaceKind),
    /// The locus is the witness lane's line or a coaxial pair's circle
    /// ([`crate::rim_wedge::Locus`]), not a rim both faces end on.
    pub(crate) curve: bool,
}

/// **The closed-form tangent line of two faces' carriers** (DEV-1,
/// [`geom_brep::tangent_locus`]: plane × cylinder along a ruling,
/// parallel cylinders) and both faces' extents along it: the one witness
/// a glued tangency ([`verify_distinct`]) and a
/// face–face record on two carriers at rest ([`tangent_pair_at_rest`])
/// are verified along.
pub(crate) struct TangentLine<T: Real> {
    /// The line, `origin + t·dir` with `dir` unit.
    pub(crate) carrier: geom::Curve3<T>,
    /// The union of the two faces' extents along it, widened by the
    /// band's pad ([`crate::tangent_line::witness_pad`]).
    pub(crate) span: (T, T),
    /// Where both faces' extents along it meet: empty where `.0 > .1`.
    pub(crate) overlap: (T, T),
    /// The margin that decided the carriers tangent.
    pub(crate) gap: MarginDiag,
}

/// [`TangentLine`] of `fa` on `a` and `fb` on `b`, their surfaces given,
/// the carriers read across `reach` ([`crate::tangent_line::of_faces`]),
/// the two faces' meet ([`tangent_extent`]).
///
/// # Errors
///
/// The outer [`UnreadFace`] where a face's extent or boundary cannot be
/// read; the inner [`geom_brep::TangentLocusError`] where the carriers
/// derive no line.
fn tangent_line<T: geom_brep::ScalarLanes>(
    (a, fa, sa): (&Body<T>, FaceKey, &geom::Surface<T>),
    (b, fb, sb): (&Body<T>, FaceKey, &geom::Surface<T>),
    reach: geom_brep::ExtentBall<T>,
    band: Band,
) -> Result<Result<TangentLine<T>, geom_brep::TangentLocusError>, UnreadFace> {
    match crate::tangent_line::of_faces((a, fa, sa), (b, fb, sb), reach, band) {
        Ok(geom_brep::TangentLocus::Line { line, gap, .. }) => {
            let (span, overlap) = witness_span(a, fa, b, fb, &line, band)?;
            Ok(Ok(TangentLine {
                carrier: geom::Curve3::Line(line),
                span,
                overlap,
                gap,
            }))
        }
        Err(e) => Ok(Err(e)),
    }
}

/// What a face–face record on two carriers reads at rest
/// ([`tangent_pair_at_rest`]).
pub(crate) enum RestTangent<T: Real> {
    /// The two faces' extents along their tangent line are definitely
    /// disjoint or meet at one point, as the glue door reads them
    /// ([`locus_through_both_faces`]): no span of the line is in both,
    /// so their interiors do not meet along it. Or the two carriers are
    /// walls on parallel axes that meet nowhere
    /// ([`geom_brep::TangentLocusError::NoMeeting`]).
    Apart,
    /// The two carriers derive no closed-form tangent line
    /// ([`geom_brep::TangentLocusError::Unsupported`]) and no coaxial
    /// circle ([`geom_brep::coaxial_tangent`]), and the line's reading did
    /// not decide them crossed ([`geom_brep::Crossed`]). `skew`: they are two
    /// cylinders whose axes are definitely not parallel
    /// ([`geom_brep::Crossed::Skew`]), tangent, if anywhere, at one point
    /// of the axes' common perpendicular, which the point-touch lane
    /// reads; otherwise the pair is outside the locus lane.
    NoLocus {
        /// Two cylinders on skew axes.
        skew: bool,
    },
    /// The two carriers are definitely not tangent
    /// ([`geom_brep::TangentLocusError::NotTangent`]): what the census
    /// reads against a record ([`crate::ContactVerdict::NotTangent`]).
    NotTangent(crate::contact::ContactVerdict),
    /// The faces' extents along the locus meet over `overlap` (a coaxial
    /// circle's whole turn); whether the locus lies in the two faces there
    /// is the caller's to read ([`rest_line_in_both_faces`]), and only then
    /// whether the table holds along it ([`tangent_table_at_rest`]).
    Locus {
        /// The tangent line, or a coaxial pair's tangent circle.
        carrier: geom::Curve3<T>,
        /// The parameter span both faces' extents hold.
        overlap: (T, T),
        /// The extent the touch along it is read over ([`touch_reach_of`]).
        reach: contact_verify::TouchReach<T>,
    },
}

/// What a search for tangent lines makes of the pair: clear where the two
/// faces are decided to share no span of one, standing where one may lie in
/// both, and unread where no reading of the two carriers is built.
impl<T: Real> From<RestTangent<T>> for geom_core::k_stats::CandidateRead {
    fn from(rest: RestTangent<T>) -> Self {
        match rest {
            RestTangent::Apart
            | RestTangent::NotTangent(_)
            | RestTangent::NoLocus { skew: true } => Self::Clear,
            RestTangent::Locus { .. } => Self::Stands,
            RestTangent::NoLocus { skew: false } => Self::Unread,
        }
    }
}

/// **A face–face record on two carriers, read at rest** (C3): the
/// closed-form line their carriers derive ([`tangent_line`]) and the two
/// faces' extents along it. The `Tangent` table along it, material
/// sides included, is [`tangent_table_at_rest`], which reads only a
/// line known to run through both faces ([`RestLineInBothFaces`]): a
/// pair the line misses does not meet, whatever its sides.
///
/// # Errors
///
/// [`crate::contact::ContactRefusal::Escalated`] where a margin is in
/// band, and `NotCertifiable` where the tangent line cannot be read
/// (naming why).
///
/// # Panics
///
/// Where `fa` or `fb`, faces the census or a record names, does not
/// resolve.
pub(crate) fn tangent_pair_at_rest<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    fa: FaceKey,
    fb: FaceKey,
    band: Band,
) -> Result<RestTangent<T>, crate::contact::ContactRefusal> {
    use crate::contact::ContactRefusal;
    let ((sa, _), (sb, _)) = (record_face(body, fa), record_face(body, fb));
    // Read over the two faces' meet, the extent a touch is used over
    // (`[topology.tiers]`, tier 3′'s consumed extent): a face whose cover
    // does not read leaves no meet, and the pair is unread.
    let unmet = |_| MEET_UNREAD;
    let faces = faces_meet((body, fa), (body, fb), band).map_err(unmet)?;
    let reach = meet_ball(&faces.meet).map_err(unmet)?;
    // A face the line's reading could not read: a reading that failed,
    // not a pair outside every lane.
    let line = tangent_line((body, fa, sa), (body, fb, sb), reach, band).map_err(|e| {
        ContactRefusal::NotCertifiable {
            what: e.what,
            reach: crate::contact::ContactReach::Unread,
        }
    })?;
    let line = match line {
        Ok(line) => line,
        Err(geom_brep::TangentLocusError::Escalated(margin)) => {
            return Err(ContactRefusal::Escalated {
                diag: margin.reading(),
            });
        }
        Err(geom_brep::TangentLocusError::NotTangent { apart, decided, .. }) => {
            return Ok(RestTangent::NotTangent(
                crate::contact::ContactVerdict::NotTangent { apart, by: decided },
            ));
        }
        Err(geom_brep::TangentLocusError::NoMeeting) => return Ok(RestTangent::Apart),
        Err(geom_brep::TangentLocusError::Unread { what }) => {
            return Err(ContactRefusal::NotCertifiable {
                what,
                reach: crate::contact::ContactReach::Unread,
            });
        }
        Err(geom_brep::TangentLocusError::Unsupported { crossed, .. }) => {
            return match coaxial_pair_at_rest((sa, sb), &faces, reach, band)? {
                RestTangent::NoLocus { skew: false } => Ok(crossed_at_rest(crossed)),
                read => Ok(read),
            };
        }
    };
    let (t0, t1) = line.overlap;
    match tangent_extents_meet((t0, t1), band) {
        Ok(true) => {}
        Ok(false) => return Ok(RestTangent::Apart),
        Err(why) => return Err(ContactRefusal::Escalated { diag: why.erased() }),
    }
    Ok(RestTangent::Locus {
        reach: touch_reach_of(&faces, (&line.carrier, line.overlap), band).map_err(unmet)?,
        carrier: line.carrier,
        overlap: line.overlap,
    })
}

/// **A glued tangency's consumed extent at rest: the two faces' meet**,
/// the ball holding what both faces' covers share
/// ([`geom::cover::Cover::meet`]). A pair's number is read over the
/// extent its verdict is used over (`crates/topo/README.md`, tier 3′),
/// and a touch is used only where both faces are, so its carriers are
/// levered across this ball, not the ball enclosing both faces whole a
/// coincidence reads ([`carrier_pair::pair_extent`]). Where the door kept
/// the locus it decided and the span both faces' extents share along it
/// (`kept`), also how far both faces run off it ([`touch_reach_of`]), the
/// arm the sector readings lever its second order at
/// ([`sectors::SecondArm`]). The covers are read once, for both.
///
/// # Errors
///
/// The side whose face has no cover. Where both covers read and the ball
/// does not (a reach past overflow), no one face is at fault and the
/// second is named, as [`carrier_pair::pair_extent`] names it: the
/// refusal ([`unreadable_extent`]) names a face, not a pair.
fn tangent_extent<T: geom_brep::ScalarLanes>(
    (a, fa): (&Body<T>, FaceKey),
    (b, fb): (&Body<T>, FaceKey),
    kept: Option<(geom::Curve3<T>, (T, T))>,
    band: Band,
) -> Result<carrier_pair::PairExtent<T>, geom_brep::PairSide> {
    let faces = faces_meet((a, fa), (b, fb), band)?;
    let reach = meet_ball(&faces.meet)?;
    let across = match kept {
        Some((locus, span)) => Some(GluedRun::of(&touch_reach_of(&faces, (&locus, span), band)?)),
        None => None,
    };
    Ok(carrier_pair::PairExtent { reach, across })
}

/// The refusal of a face pair whose two faces' meet does not read: a
/// face with no cover or no surface, or a meet whose ball does not.
pub(in crate::boolean) const MEET_UNREAD: crate::contact::ContactRefusal =
    crate::contact::ContactRefusal::NotCertifiable {
        what: "the two faces' meet does not read: a face has no cover or no surface, or the \
               meet's ball does not read",
        reach: crate::contact::ContactReach::Unread,
    };

/// **The extent a face pair's touch along `locus` is read over**
/// ([`contact_verify::TouchReach`], tier 3′): the two faces' meet's
/// diameter, and how far both faces run off the locus, a line or a
/// coaxial circle ([`geom_brep::shared_run()`]), each face's run its own
/// sheet's ([`face_run`]). The one spelling of the rule, at the glue door,
/// at rest and at [`contact_verify::tangent_pair_relation`], each over the
/// faces' covers it has read ([`faces_meet`]).
///
/// The common normal is the first face's surface's at one point of the
/// locus, and the direction across it is read there. Neither varies along
/// the locus: along a tangent line the carriers it reads (a plane, a
/// cylinder whose ruling it is) keep one normal and one chart direction
/// across it, and round a coaxial circle every carrier it reads is a
/// surface of revolution about the circle's axis. A face's boundary may
/// vary along the locus (a trim that leans, a ring, a band beside a
/// complementary band): each face's run is the enclosure of its first exit
/// over the whole locus ([`geom_brep::FaceRun::of_chart`]), its nearest
/// boundary and its farthest, and the run answers only where the two ends
/// agree.
///
/// # Errors
///
/// [`geom_brep::PairSide::First`] where the first face's surface does not
/// resolve, and [`geom_brep::PairSide::Second`] where the meet's ball does
/// not read.
pub(in crate::boolean) fn touch_reach_of<T: geom_brep::ScalarLanes>(
    faces: &FacesMeet<'_, T>,
    (locus, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    band: Band,
) -> Result<contact_verify::TouchReach<T>, geom_brep::PairSide> {
    let whole = meet_ball(&faces.meet)?.diameter();
    let [(a, fa), (b, fb)] = faces.faces;
    let surface = a
        .proven_face(fa)
        .surface()
        .map_err(|_| geom_brep::PairSide::First)?;
    let at = locus.ders1(T::zero()).0;
    let normal = geom_brep::implicit_gradient(surface, at);
    let site = locus.as_line().map(|line| RunSite::Line(line)).or_else(|| {
        locus.as_circle().and_then(|circle| {
            match crate::rim_wedge::Rim::of_circle(circle).around() {
                geom::cover::Around::Circle(core) => Some(RunSite::Circle(core)),
                _ => None,
            }
        })
    });
    let [ca, cb] = &faces.covers;
    let mut sides = None;
    let across = match site {
        None => geom_brep::SharedRun::Unread(geom_brep::RunUnread::Locus),
        Some(site) => {
            let run_locus = match site {
                RunSite::Line(line) => geom_brep::RunLocus::line(line, normal),
                RunSite::Circle(core) => geom_brep::RunLocus::circle(core, at, normal),
            };
            // A tangent line's runs through both faces' interiors, between
            // each face's own boundary crossings of it, the reading the glue
            // door and the census's confirm make
            // ([`line_runs_through_faces`]); a coaxial circle is read
            // over its whole turn, and has no ends.
            let runs = match locus.as_line() {
                None => Ok(Vec::new()),
                Some(_) => line_runs_through_faces(
                    faces.faces,
                    locus,
                    (t0, t1),
                    (band, true),
                    |_, why: FaceUnread, held: &mut Vec<_>| held.push(why.reading()),
                )
                .map(|runs| {
                    runs.into_iter()
                        .map(|LineRun { span: (r0, r1), .. }| {
                            (locus.ders1(r0).0, locus.ders1(r1).0)
                        })
                        .collect::<Vec<_>>()
                }),
            };
            match runs {
                // A station or a crossing in band of a face's boundary: the
                // two faces run beside each other a sliver of the locus.
                Err(why) if why.iter().any(Option::is_some) => {
                    why.into_iter().flatten().next().map_or(
                        geom_brep::SharedRun::Unread(geom_brep::RunUnread::Crossings),
                        geom_brep::SharedRun::InBand,
                    )
                }
                Err(_) => geom_brep::SharedRun::Unread(geom_brep::RunUnread::Crossings),
                // A line the two faces hold no run of: they meet along no
                // length of it, only where they cross it.
                Ok(runs) if runs.is_empty() && locus.as_line().is_some() => {
                    geom_brep::SharedRun::NoLength
                }
                Ok(runs) => {
                    let read = |face, cover| {
                        face_run(face, cover, (&site, at, normal, &runs), whole, band)
                    };
                    match (read((a, fa), ca), read((b, fb), cb)) {
                        (Ok(ra), Ok(rb)) => {
                            sides = Some(RunSides {
                                across: run_locus.across(),
                                runs: geom_brep::shared_run_by_side((ra, rb), &run_locus, band),
                            });
                            geom_brep::shared_run((ra, rb), &run_locus, band)
                        }
                        (Err(why), _) | (_, Err(why)) => why,
                    }
                }
            }
        }
    };
    Ok(contact_verify::TouchReach {
        whole,
        across,
        sides,
    })
}

/// **How far a glued tangency's two faces both run off the locus the door
/// kept, side by side** ([`GluedPairs::shared_run`]): the arm a sector
/// reading of one direction off the locus is levered at
/// ([`sectors::SecondArm`]). The pair's own run, the greater side, is
/// the census's and the table's ([`contact_verify::TouchReach`]).
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) enum GluedRun<T: geom_core::Real> {
    /// The faces' runs read: each side's run.
    Sides(RunSides<T>),
    /// The faces share no length of the locus
    /// ([`geom_brep::SharedRun::NoLength`]).
    NoLength,
    /// The pair's run is in the sliver band where the faces' runs, or the
    /// line's crossings, are read.
    InBand(Indeterminate),
    /// The run does not read, or straddles.
    Unread,
}

impl<T: geom_core::Real> GluedRun<T> {
    /// The glued run a touch's reach reads ([`touch_reach_of`]).
    pub(in crate::boolean) fn of(reach: &contact_verify::TouchReach<T>) -> Self {
        match (reach.sides, reach.across) {
            (Some(sides), _) => Self::Sides(sides),
            (None, geom_brep::SharedRun::NoLength) => Self::NoLength,
            (None, geom_brep::SharedRun::InBand(diag)) => Self::InBand(diag),
            (None, _) => Self::Unread,
        }
    }
}

/// **How far two faces both run off a locus on each side of it**
/// ([`geom_brep::shared_run_by_side`]), read where the faces' runs read:
/// the arm a reading of one direction off the locus is levered at.
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) struct RunSides<T: geom_core::Real> {
    /// The unit direction across the locus, toward the first side.
    pub(in crate::boolean) across: geom_core::Vec3<T>,
    /// The run along `across`, then against it.
    pub(in crate::boolean) runs: [geom_brep::SharedRun<T>; 2],
}

/// A tangent line's runs through both faces' interiors, each by its two
/// ends ([`touch_reach_of`]); none for a coaxial circle, read over its
/// whole turn.
type LocusEnds<'r, T> = &'r [(Point3<T>, Point3<T>)];

/// The locus a shared run is read off ([`touch_reach_of`]).
#[derive(Clone, Copy)]
enum RunSite<T: geom_core::Real> {
    /// A tangent line.
    Line(geom::Line<T>),
    /// A coaxial circle's core.
    Circle(geom::cover::Core<T>),
}

/// **How far one face's own sheet runs off the locus**
/// ([`geom_brep::FaceRun`]), read at `at` on it with `normal` the pair's
/// common normal there:
///
/// - along a tangent line, a plane's support across it, and a cylinder's,
///   round or elliptic, first exit in `u` from the ruling the line is;
/// - round a coaxial circle, a plane's distance range from the axis, a
///   cylinder's support along the axis, a cone's along the ruling, and a
///   torus's or sphere's first exit in `v` from the circle, where its axis
///   is the circle's.
///
/// A first exit is read off the face's own boundary, each box widened by
/// its chord slack, the allowance it states
/// (`geom_brep::FaceRun::of_chart`).
///
/// # Errors
///
/// [`geom_brep::SharedRun::Unread`] for any other face (a spline; a face
/// whose axis is not decided along the locus's; one whose boundary does not
/// read), never its cover's support: a support or a row reads a curved
/// face's far side, not its run beside the locus.
fn face_run<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    cover: &geom::cover::Cover<T>,
    (site, at, normal, ends): (&RunSite<T>, Point3<T>, geom_core::Vec3<T>, LocusEnds<'_, T>),
    whole: geom_core::Lever<T>,
    band: Band,
) -> Result<geom_brep::FaceRun<T>, geom_brep::SharedRun<T>> {
    use geom::SurfaceKind;
    use geom_brep::RunUnread;
    let unread = |why| Err(geom_brep::SharedRun::Unread(why));
    let surface = body
        .proven_face(face)
        .surface()
        .map_err(|_| geom_brep::SharedRun::Unread(geom_brep::RunUnread::NoSurface))?;
    // Whether `axis` stands along `along`, decided at the meet's diameter.
    let along = |axis: geom_core::Vec3<T>, along: geom_core::Vec3<T>| {
        let sin = axis.normalize().cross(along.normalize()).norm();
        matches!(
            // A face's axis along the locus's (a cylinder's along a tangent
            // line, a surface of revolution's along a coaxial circle's),
            // before its first exit or row is read across it.
            crate::validate::decide(
                BooleanSiteRead::TangentRunAxis,
                geom_core::Margin::levered(sin, whole),
                band,
            ),
            Ok(geom_core::Sign::Zero)
        )
    };
    match (site, surface.kind()) {
        (RunSite::Line(line), SurfaceKind::Plane) => {
            let t = line.dir.get().cross(normal).normalize();
            Ok(geom_brep::FaceRun::of_support(cover, line.origin, t))
        }
        (RunSite::Line(line), SurfaceKind::Cylinder | SurfaceKind::EllipticCylinder) => {
            let Some(frame) = surface.frame() else {
                return unread(RunUnread::NoFrame);
            };
            if !along(frame.axis(), line.dir.get()) {
                return unread(RunUnread::AxisOff);
            }
            chart_first_exit((body, face), surface, (at, ends), ChartRow::U, band)
        }
        (RunSite::Circle(core), SurfaceKind::Plane) => {
            let Some(frame) = surface.frame() else {
                return unread(RunUnread::NoFrame);
            };
            if !along(frame.axis(), core.axis.dir.get()) {
                return unread(RunUnread::AxisOff);
            }
            let axis = core.axis.dir.get().normalize();
            let offset = at - core.axis.origin;
            let radial = (offset - axis * offset.dot(axis)).normalize();
            Ok(geom_brep::FaceRun::of_radial_row(cover, *core, radial))
        }
        (RunSite::Circle(core), SurfaceKind::Cylinder) => {
            let Some(frame) = surface.frame() else {
                return unread(RunUnread::NoFrame);
            };
            if !along(frame.axis(), core.axis.dir.get()) {
                return unread(RunUnread::AxisOff);
            }
            let axis = core.axis.dir.get().normalize();
            Ok(geom_brep::FaceRun::of_support(cover, at, axis))
        }
        (RunSite::Circle(core), SurfaceKind::Cone) => {
            let Some(frame) = surface.frame() else {
                return unread(RunUnread::NoFrame);
            };
            if !along(frame.axis(), core.axis.dir.get()) {
                return unread(RunUnread::AxisOff);
            }
            Ok(geom_brep::FaceRun::of_ruling_support(
                cover,
                core.axis.dir.get().normalize(),
                at - frame.origin(),
                at,
            ))
        }
        (RunSite::Circle(core), SurfaceKind::Torus | SurfaceKind::Sphere) => {
            let Some(frame) = surface.frame() else {
                return unread(RunUnread::NoFrame);
            };
            if !along(frame.axis(), core.axis.dir.get()) {
                return unread(RunUnread::AxisOff);
            }
            chart_first_exit((body, face), surface, (at, &[]), ChartRow::V, band)
        }
        _ => unread(RunUnread::Kind),
    }
}

/// Which chart parameter a face's run off the locus is read in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ChartRow {
    /// Round the axis: a cylinder's, across a ruling.
    U,
    /// Along the meridian: a torus's or a sphere's, across a parallel.
    V,
}

/// **A face's first exit from the locus at `at`**
/// ([`geom_brep::FaceRun::of_chart`]): the face's boundary in its chart
/// (`crate::cover::chart_boundary`, every step boxed on its loop's stored
/// lift, a seam read as one place of the turn), the locus's parameter across it in
/// `row`, and the chart's direction of increasing parameter there. The
/// allowance along the locus is the chord slack of the band's zero width
/// on the circle `u` turns on, or that width itself along a cylinder's
/// axis.
///
/// # Errors
///
/// [`geom_brep::SharedRun::Unread`] where the surface has no frame or
/// chart channel to read in, where a boundary step's chart image does not
/// box, and as `of_chart`.
fn chart_first_exit<T: geom_brep::ScalarLanes>(
    (body, face): (&Body<T>, FaceKey),
    surface: &geom::Surface<T>,
    (at, ends): (Point3<T>, LocusEnds<'_, T>),
    row: ChartRow,
    band: Band,
) -> Result<geom_brep::FaceRun<T>, geom_brep::SharedRun<T>> {
    use geom_brep::RunUnread;
    let unread = |why| geom_brep::SharedRun::Unread(why);
    let frame = surface.frame().ok_or(unread(RunUnread::NoFrame))?;
    let channels = crate::cover::ChartChannels::of(surface).ok_or(unread(RunUnread::Kind))?;
    let zero = band.zero_width().at::<T>();
    let (k, x) = (frame.axis_unit().get(), frame.u_ref());
    let d = at - frame.origin();
    let (px, py, h) = (d.dot(x), d.dot(k.cross(x)), d.dot(k));
    let (u_at, v_at, radius, along_tol) = match row {
        ChartRow::U => (
            {
                // An elliptic wall's chart angle is its unit circle's.
                let (x, y) = match surface {
                    geom::Surface::EllipticCylinder { section, .. } => section.unit_of(&frame, d),
                    _ => (px, py),
                };
                geom::Azimuth::of(y, x).near(T::zero())
            },
            h,
            channels.u.ok_or(unread(RunUnread::Kind))?,
            zero,
        ),
        ChartRow::V => {
            let major = match surface.kind() {
                geom::SurfaceKind::Torus => surface.revolved_radii().0,
                _ => T::zero(),
            };
            let rho = (px.powi(2) + py.powi(2)).sqrt();
            let around = channels.u.ok_or(unread(RunUnread::Kind))?;
            // cover-reader: namesake — the token is the cover module's chord_slack, which wraps geom_brep's one spelling: the allowance along the locus a step at an end of it is read within, no cover of a face
            let tol =
                crate::cover::chord_slack(zero, around).ok_or(unread(RunUnread::Allowance))?;
            (
                geom::Azimuth::of(py, px).near(T::zero()),
                geom::Azimuth::of(h, rho - major).near(T::zero()),
                channels.v.ok_or(unread(RunUnread::Kind))?,
                tol,
            )
        }
    };
    // The locus's runs along it, a cylinder's height at each end (only a
    // tangent line, along a ruling, has ends).
    let height = |p: Point3<T>| (p - frame.origin()).dot(k);
    let locus_runs = if row == ChartRow::U {
        ends.iter()
            .map(|&(e0, e1)| (height(e0), height(e1)))
            .collect()
    } else {
        Vec::new()
    };
    // cover-reader: two-sided — a curved face's boundary in its chart is how far its own sheet runs from the locus, the one face's side of the pair's shared run (geom_brep::shared_run) that levers the table's second order: a run read too long reads a sagitta definite sooner and a pair that meets only on the locus as running beside it; one read too short reads a definite sagitta in band, or a run Zero, and glues a touch the faces leave
    let boundary =
        crate::cover::chart_boundary(body, face, row == ChartRow::U, (along_tol, locus_runs))
            .ok_or(unread(RunUnread::Boundary))?;
    let (toward, at_param) = match row {
        ChartRow::U => (surface.deriv_u(u_at, v_at), u_at),
        ChartRow::V => (surface.deriv_v(u_at, v_at), v_at),
    };
    // Along an ellipse the chart's rate runs between the two semi-axes, the
    // lesser of which is the channel's.
    let rates = match surface {
        geom::Surface::EllipticCylinder { section, .. } => (radius, section.greatest()),
        _ => (radius, radius),
    };
    geom_brep::FaceRun::of_chart(toward, &boundary, (at_param, rates), band)
}

/// [`tangent_pair_at_rest`] of a pair outside both the line and the
/// coaxial circle: a plane across a cylinder's axis is tangent to it
/// nowhere and the carriers cross, two cylinders on skew axes are read
/// for a point touch, and any other pair is outside the lane.
fn crossed_at_rest<T: Real>(crossed: Option<geom_brep::Crossed>) -> RestTangent<T> {
    match crossed {
        Some(geom_brep::Crossed::Tilted(by)) => {
            RestTangent::NotTangent(crate::contact::ContactVerdict::NotTangent { apart: false, by })
        }
        Some(geom_brep::Crossed::Skew) => RestTangent::NoLocus { skew: true },
        None => RestTangent::NoLocus { skew: false },
    }
}

/// [`tangent_pair_at_rest`] of a pair outside the witness lane's line:
/// the circle a coaxial pair's pose reading certifies
/// ([`coaxial_circle`]), over its whole turn, or no locus.
fn coaxial_pair_at_rest<T: geom_brep::ScalarLanes>(
    (sa, sb): (&geom::Surface<T>, &geom::Surface<T>),
    faces: &FacesMeet<'_, T>,
    reach: geom_brep::ExtentBall<T>,
    band: Band,
) -> Result<RestTangent<T>, crate::contact::ContactRefusal> {
    use crate::contact::ContactRefusal;
    let read =
        coaxial_circle((sa, sb), reach, band).map_err(|_| ContactRefusal::NotCertifiable {
            what: "a face-face record's coaxial tangency reads a locus that is not a circle",
            reach: crate::contact::ContactReach::Unread,
        })?;
    match read {
        Ok(geom_brep::CoaxialRead::Along((circle, ..))) => {
            let carrier = geom::Curve3::Circle(circle);
            Ok(RestTangent::Locus {
                reach: touch_reach_of(
                    faces,
                    (&carrier, crate::rim_wedge::Locus::<T>::period()),
                    band,
                )
                .map_err(|_| MEET_UNREAD)?,
                carrier,
                overlap: crate::rim_wedge::Locus::<T>::period(),
            })
        }
        Ok(geom_brep::CoaxialRead::NoCurve | geom_brep::CoaxialRead::Unread) => {
            Ok(RestTangent::NoLocus { skew: false })
        }
        Err(geom_brep::SectionError::Escalated(margin)) => Err(ContactRefusal::Escalated {
            diag: margin.reading(),
        }),
        Err(_) => Err(ContactRefusal::NotCertifiable {
            what: "a face-face record's coaxial pose did not read",
            reach: crate::contact::ContactReach::Unread,
        }),
    }
}

/// A face of a face–face record on two carriers, a face of `body` a
/// record or the census names: its surface and sense.
#[track_caller]
fn record_face<T: Real>(body: &Body<T>, f: FaceKey) -> (&geom::Surface<T>, bool) {
    let face = body.proven_face(f);
    (face.expect_described(), face.sense().same_sense())
}

/// A record's tangent line known to run through both faces' interiors
/// ([`rest_line_in_both_faces`], the only constructor): what
/// [`tangent_table_at_rest`] reads, so the sides are never read for a
/// pair the line misses.
pub(crate) struct RestLineInBothFaces<'b, T: Real> {
    body: &'b Body<T>,
    faces: [FaceKey; 2],
    carrier: geom::Curve3<T>,
    overlap: (T, T),
    reach: contact_verify::TouchReach<T>,
}

/// [`line_through_both_faces`] for a face–face record's line at rest
/// ([`RestTangent::Locus`]): `Some` where the line runs through both
/// faces' interiors, `None` where it does not.
///
/// # Errors
///
/// What [`line_through_both_faces`] leaves unread.
pub(crate) fn rest_line_in_both_faces<'b, T: geom_brep::ScalarLanes, E>(
    body: &'b Body<T>,
    faces: [FaceKey; 2],
    (carrier, overlap, reach): (geom::Curve3<T>, (T, T), contact_verify::TouchReach<T>),
    band: Band,
    unread: impl Fn(usize, FaceUnread, &mut Vec<E>),
) -> Result<Option<RestLineInBothFaces<'b, T>>, Vec<E>> {
    let through =
        line_through_both_faces(faces.map(|f| (body, f)), &carrier, overlap, band, unread)?;
    Ok(through.then_some(RestLineInBothFaces {
        body,
        faces,
        carrier,
        overlap,
        reach,
    }))
}

/// The C4 `Tangent` table of two faces on two carriers along their
/// tangent line, where it runs through both faces
/// ([`RestLineInBothFaces`]) ([`contact_verify::tangent_locus_relation`]):
/// the touch and the material sides, read as the glue door reads a
/// tangency, whether a record cites the pair or the census discovers it,
/// its lever arms over the two faces' meet as the glue door's are
/// ([`RestTangent::Locus`]'s reach), whatever route the record reached
/// rest by.
pub(crate) fn tangent_table_at_rest<T: Decide + crate::props::AtRestPolicy>(
    line: &RestLineInBothFaces<'_, T>,
    band: Band,
) -> crate::contact::TangentVerdict {
    let [fa, fb] = line.faces;
    let ((sa, sense_a), (sb, sense_b)) = (record_face(line.body, fa), record_face(line.body, fb));
    contact_verify::tangent_locus_relation_within(
        sa,
        sense_a,
        sb,
        sense_b,
        &line.carrier,
        line.overlap,
        Some(line.reach),
        band,
    )
}

/// **The C4 `Tangent` table of two faces along a line both lie on**, over
/// `span` of it: the edge–face form of [`tangent_table_at_rest`], whose
/// locus is the edge's own carrier and not one the pair derives
/// (`crates/topo/README.md`, C3). Its lever arms are read as the face
/// pair's are, over the two faces' meet and their runs off the line
/// ([`touch_reach_of`]), one of them ending on it where it is a wall of
/// the edge.
///
/// # Errors
///
/// [`MEET_UNREAD`] where the two faces' meet does not read.
///
/// # Panics
///
/// Where a face, one the census names, does not resolve.
pub(crate) fn tangent_table_along<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    [fa, fb]: [FaceKey; 2],
    (line, span): (&geom::Curve3<T>, (T, T)),
    band: Band,
) -> Result<crate::contact::TangentVerdict, crate::contact::ContactRefusal> {
    let faces = faces_meet((body, fa), (body, fb), band).map_err(|_| MEET_UNREAD)?;
    let reach = touch_reach_of(&faces, (line, span), band).map_err(|_| MEET_UNREAD)?;
    let ((sa, sense_a), (sb, sense_b)) = (record_face(body, fa), record_face(body, fb));
    Ok(contact_verify::tangent_locus_relation_within(
        sa,
        sense_a,
        sb,
        sense_b,
        line,
        span,
        Some(reach),
        band,
    ))
}

/// A glued face's carrier and orientation bit, read off one lookup: a
/// key that does not resolve refuses typed here, so no later stage
/// answers from a sense it invented.
fn glued_face<T: Real>(
    body: &Body<T>,
    f: FaceKey,
    operand: Operand,
) -> Result<(geom::Surface<T>, bool), BooleanError> {
    let invalid = |what| BooleanError::InvalidInput { operand, what };
    let face = body
        .face(f)
        .ok_or_else(|| invalid("a glued face's key does not resolve"))?;
    Ok((face.expect_described().clone(), face.sense().same_sense()))
}

/// **What the glue door glues of two distinct carriers**
/// ([`verify_distinct`]): a tangency the table certified along its
/// locus, or a junction on a rim both faces end on.
#[derive(Clone, Debug)]
pub(in crate::boolean) enum DistinctGlue<T: Real> {
    /// C4's `Tangent`: the pair touches along the locus it was read on.
    Tangent(Tangency<T>),
    /// C4's `Junction`: the faces end on one rim and meet nowhere else
    /// near it.
    Junction(GluedJunction<T>),
}

/// **A rim junction the glue door glued** (C4's `Junction`): two faces
/// that both END on one circle, the outward normals aligned and the two
/// faces leaving it on opposite sides all round (the routing's π seam,
/// whatever its bend), each operand's own edge there a convex crease. The
/// interiors do not meet near the rim: each face leaves the rim along the
/// other face's backward direction, outside the other operand's
/// material, which its convex edge closes below π. What it owes is the
/// rim's identity and that wedge, decided once over the whole rim; it
/// claims no touch along a locus, and no reader of a tangency reads it.
#[derive(Clone, Debug)]
pub(in crate::boolean) struct GluedJunction<T: Real> {
    /// The two carriers' kinds, A's first.
    pub(in crate::boolean) kinds: (geom::SurfaceKind, geom::SurfaceKind),
    /// The circle both faces end on, and whether the carriers meet there
    /// alone.
    pub(in crate::boolean) rim: JunctionRim<T>,
    /// Where along it they both end, leaving it on opposite sides.
    pub(in crate::boolean) touch: crate::rim_wedge::Touch<T>,
    /// The rim's identity margin ([`crate::rim_wedge::shared_rim`]), the
    /// decision the record carries.
    pub(in crate::boolean) margin: MarginDiag,
}

/// **A junction's rim, and what the two carriers do off it.**
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) struct JunctionRim<T: Real> {
    /// The circle both faces end on.
    pub(in crate::boolean) on: crate::rim_wedge::Rim<T>,
    /// Whether the two carriers meet along it and nowhere else, which is
    /// where they are shown about one axis and tangent there
    /// ([`meet_at_the_rim_alone`]). So an edge on either meets the other's
    /// carrier where it meets the circle, or nowhere, however far round or
    /// past the rim the two faces run. `false` claims nothing: a tube that
    /// leaves a bend smoothly has another axis, and may cross the bend's
    /// carrier farther on.
    pub(in crate::boolean) alone: bool,
}

/// **The glue door's distinct-carrier check** (C4's `Tangent` and
/// `Junction`, claiming nothing of the materials beyond the junction's
/// wedge): whether `fa` and `fb`, faces the door read on distinct
/// carriers, glue, and as what.
///
/// 1. **The witness locus.** The DEV-1 closed-form line where it
///    derives ([`geom_brep::tangent_locus`]: plane×cylinder along a
///    ruling, parallel cylinders); a definitely-apart or crossing pair
///    is not tangent. Elsewhere, the rim circle the two faces both end
///    on ([`crate::rim_wedge::shared_rim`]); where there is none, the
///    circle a coaxial pair's pose reading certifies
///    ([`geom_brep::coaxial_tangent`]), read over its whole turn and
///    routed by no wedge, since the op reads what it leaves there, a
///    reading in band refusing only where both faces come to the circle
///    ([`coaxial_circle_typed`]). With none of the three the pair is
///    [`TangencyFailure::NotTangent`] where a definite reading of its pose
///    leaves no curve to be tangent along, and otherwise
///    [`TangencyFailure::Unsupported`]. Off a rim the witness is a line or
///    a circle that gives each carrier one side of the other whole
///    ([`geom_brep::SharedCurveTag::Sided`]), and the two types it comes in
///    say so: no other curve that two carriers share is taken here.
/// 2. **A rim's junction** ([`junction_of`]), tried first on a rim: the
///    routing's wedge π with the faces leaving on opposite sides, each
///    operand's own rim edge a convex crease. It reads the routing's
///    stations round the rim ([`crate::rim_wedge::classify_shared_rim`],
///    whose fold runs `second_order_walk` at each), the departures, and
///    each rim edge's wedge; nothing about a touch along the rim. A rim
///    it does not glue goes on exactly as it would without it: the
///    junction only ADDS a glue (`work/select/a-seam-decided-pi-refuses-where-only-its-bend-is-undecided.md`
///    is the bend the routing's fold still refuses on).
/// 3. **The tangency table** ([`contact_verify::tangency_reading`])
///    along the locus over the pair's honest extent (a rim's whole
///    turn): the touch, the witness on both surfaces, first-order
///    parallelism, one pair of sides along the locus and a definite
///    second-order margin. Which way the outward normals point, and
///    whether the crescent between the sheets is void or shared, are
///    claimed nowhere: the lump, the junction's wedge and the cover
///    derive what each needs (C7). A ruling is
///    [`TangencyFailure::NotTangent`]. A rim the table certifies is then
///    routed ([`route_rim`]). A rim it reads in band on its second-order
///    row, nested ([`nested_rim`]) with its bend decided both signs
///    ([`contact_verify::bend_changes_sign`]), refuses
///    [`BooleanError::RimOverlapArmUnbuilt`]: the faces cross beside it.
///
/// Escalations carry `read`, what the caller holds of the pair.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the tangency table along the witness, then the rim's overlap arm read only where the table is in band: one is superseded where the other answers"
)]
pub(in crate::boolean) fn verify_distinct<T: Decide + crate::props::AtRestPolicy>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    read: DeclarationRead,
    band: Band,
) -> Result<DistinctGlue<T>, TangencyFailure> {
    use TangencyFailure::{NotTangent, Refused, Unsupported};
    let (sa, sense_a) = glued_face(a, fa, Operand::A).map_err(Refused)?;
    let (sb, sense_b) = glued_face(b, fb, Operand::B).map_err(Refused)?;
    let kinds = (sa.kind(), sb.kind());
    // 1. The witness locus.
    let mut parting = None;
    let mut table_reach = None;
    // A touch is used only where both faces are: its carriers are read
    // over the two faces' meet (`[topology.tiers]`, tier 3′).
    // The meet is read once: its ball levers the locus reading, and the
    // cover itself the table's arms ([`touch_reach_of`]).
    let refused = |side| Refused(unreadable_extent(side));
    let shared = faces_meet((a, fa), (b, fb), band).map_err(refused)?;
    let meet = meet_ball(&shared.meet).map_err(refused)?;
    let (carrier, t0, t1, rimmed, located, overlap) = match tangent_line(
        (a, fa, &sa),
        (b, fb, &sb),
        meet,
        band,
    )
    .map_err(|e| Refused(e.into()))?
    {
        Ok(line) => {
            if line.carrier.as_line().is_none() {
                return Err(Refused(BooleanError::ClassificationInvariant {
                    what: "the glue door: a tangent line's carrier is not a line",
                }));
            }
            // The table reads the touch where both faces are (tier 3′),
            // where their extents along the line meet along a length, its
            // lever arms over the meet ([`touch_reach_of`]). Where they do
            // not, no touch along the line is recorded
            // ([`locus_through_both_faces`]): the class is used only by
            // readers of each face's own reach from where they meet, so
            // the table reads across both faces' reach.
            let (t0, t1) = if matches!(tangent_extents_meet(line.overlap, band), Ok(true)) {
                table_reach = Some(
                    touch_reach_of(&shared, (&line.carrier, line.overlap), band)
                        .map_err(refused)?,
                );
                line.overlap
            } else {
                line.span
            };
            (line.carrier, t0, t1, None, line.gap, Some(line.overlap))
        }
        Err(geom_brep::TangentLocusError::Escalated(margin)) => {
            return Err(Refused(BooleanError::of_margin(margin, read)));
        }
        Err(
            geom_brep::TangentLocusError::NotTangent { .. }
            | geom_brep::TangentLocusError::NoMeeting,
        ) => return Err(NotTangent),
        // The glue door asks it of no such pair ([`glue::ruled`]).
        Err(geom_brep::TangentLocusError::Unread { .. }) => return Err(Unsupported),
        Err(geom_brep::TangentLocusError::Unsupported { crossed, .. }) => {
            // An UNDECIDABLE rim identity escalates typed rather than
            // reading as "no rim here": only the second means the
            // geometry was examined and cleared.
            let rim = crate::rim_wedge::shared_rim(a, fa, b, fb, band)
                .map_err(|why| Refused(BooleanError::with_read(why, Some(read))))?;
            match rim {
                None => {
                    // No rim both faces end on: the pair's section reading
                    // certifies a coaxial tangency's circle, read over its
                    // whole turn. Whether the door glues it is its guard's
                    // (`glue::decided_glue`).
                    let tangent = match coaxial_circle_typed((&sa, &sb), &shared, meet, read, band)
                        .map_err(Refused)?
                    {
                        geom_brep::CoaxialRead::Along(tangent) => tangent,
                        geom_brep::CoaxialRead::NoCurve => return Err(NotTangent),
                        // Crossed carriers touch along no curve: a plane
                        // across a cylinder's axis nowhere, two cylinders on
                        // skew axes at a point of the axes' common
                        // perpendicular ([`geom_brep::Crossed`]).
                        geom_brep::CoaxialRead::Unread if crossed.is_some() => {
                            return Err(NotTangent);
                        }
                        geom_brep::CoaxialRead::Unread => return Err(Unsupported),
                    };
                    let (t0, t1) = crate::rim_wedge::Locus::<T>::period();
                    parting = Some(tangent.2);
                    let circle = geom::Curve3::Circle(tangent.0);
                    table_reach =
                        Some(touch_reach_of(&shared, (&circle, (t0, t1)), band).map_err(refused)?);
                    (circle, t0, t1, None, tangent.1, Some((t0, t1)))
                }
                Some((rim, identity)) => {
                    // 2. The junction, which only adds a glue.
                    let routing =
                        rim_routing((a, fa, &sa, sense_a), (b, fb, &sb, sense_b), rim, band);
                    let faces = [(fa, &sa), (fb, &sb)];
                    if let Some(junction) =
                        junction_of(a, b, faces, (rim, meet), &routing, identity, band)
                            .map_err(Refused)?
                    {
                        return Ok(DistinctGlue::Junction(junction));
                    }
                    let (t0, t1) = crate::rim_wedge::Locus::<T>::period();
                    (rim.circle(), t0, t1, Some((rim, routing)), identity, None)
                }
            }
        }
    };
    // 3. The tangency table along the witness.
    use crate::contact::{TangentVerdict, Uncertified};
    let table = geom_core::k_stats::sealed(|| {
        contact_verify::tangency_reading(
            &sa,
            sense_a,
            &sb,
            sense_b,
            &carrier,
            (t0, t1),
            table_reach,
            band,
        )
    });
    // A nested rim whose bend the stations decide both ways is the
    // overlap the Boolean does not build: a definite reading that renames
    // the table's in-band one, whose escalation the outcome then no longer
    // rests on. Where it is not, the readings that asked are superseded.
    let unbuilt = match (table.look(), &rimmed) {
        (TangentVerdict::InBand(in_band), Some((rim, routing))) => {
            geom_core::k_stats::sealed(|| {
                contact_verify::bend_changes_sign(in_band, &sa, &sb, &carrier, (t0, t1), band)
                    && nested_rim(a, fa, b, fb, *rim, routing, band)
            })
            .splice_where(|&unbuilt| unbuilt)
        }
        _ => false,
    };
    if unbuilt {
        let _in_band = table.superseded();
        return Err(Refused(BooleanError::RimOverlapArmUnbuilt {
            faces: [(fa, kinds.0), (fb, kinds.1)],
        }));
    }
    let margin = match table.splice() {
        // The reading is the touch's; it is a theorem only where the
        // locus it was read along is one too.
        TangentVerdict::Touch(touch) => touch.jointly(located),
        TangentVerdict::Ruled(_) => return Err(NotTangent),
        // A witness of no length reads every pair's normals square: the
        // alignment's lever gate refused it, which is the line's length
        // and not the contact.
        TangentVerdict::InBand(in_band) => {
            return Err(Refused(AskedReading::of_touch(in_band, read).raise()));
        }
        // A pair in the lane whose bound between samples does not reach
        // the band (the witness's limb 2, the touch, the drift on the
        // finest schedule), whose drift has no argument, whose faces' run
        // off the locus does not read, or whose scalar has no lane to read
        // the witness through, is the lane's to
        // refuse, typed, rather than no tangency: it never meets a later
        // stage unglued (C8).
        TangentVerdict::NotCertifiable(
            Uncertified::SagUnreached
            | Uncertified::WitnessUnbounded
            | Uncertified::DriftUnargued(_)
            | Uncertified::NoLane
            | Uncertified::RunUnread
            | Uncertified::RunStraddles,
        ) => {
            return Err(Refused(BooleanError::TangencyUnsupported));
        }
        TangentVerdict::NotCertifiable(Uncertified::OutsideLane | Uncertified::NoSpanBounds) => {
            return Err(Unsupported);
        }
    };
    let curve = match (&carrier, &rimmed) {
        (_, Some((rim, routing))) => {
            route_rim((a, fa, &sa), (b, fb, &sb), *rim, *routing, read, band)?;
            None
        }
        (geom::Curve3::Line(line), None) => Some(crate::rim_wedge::Locus::Line(*line)),
        (geom::Curve3::Circle(circle), None) => Some(crate::rim_wedge::Locus::Rim(
            crate::rim_wedge::Rim::of_circle(circle),
        )),
        (_, None) => {
            return Err(Refused(BooleanError::ClassificationInvariant {
                what: "the glue door: a tangency's locus is neither a rim, a line nor a circle",
            }));
        }
    };
    Ok(DistinctGlue::Tangent(Tangency {
        kinds,
        margin,
        curve,
        overlap,
        parting,
    }))
}

/// A coaxial tangency's circle, the margins that decided it and the
/// radius its carriers part at across it
/// ([`geom_brep::CoaxialTangent::parting`]), where the pose reading gives
/// one, and otherwise whether it says that there is none ([`coaxial_circle`]).
type CoaxialCircle<T> = geom_brep::CoaxialRead<(geom::Circle<T>, MarginDiag, T)>;

/// **The coaxial circle two faces' carriers are tangent along**
/// ([`geom_brep::coaxial_tangent`], read across `reach`, the two faces'
/// meet ([`tangent_extent`])),
/// with the margins that decided it, or why there is none.
///
/// # Errors
///
/// The outer [`BooleanError::ClassificationInvariant`] where the pose
/// reading's locus is not a circle; the inner
/// [`geom_brep::SectionError`], the pose reading's refusal.
pub(in crate::boolean) fn coaxial_circle<T: geom_brep::ScalarLanes>(
    (sa, sb): (&geom::Surface<T>, &geom::Surface<T>),
    reach: geom_brep::ExtentBall<T>,
    band: Band,
) -> Result<Result<CoaxialCircle<T>, geom_brep::SectionError>, BooleanError> {
    use geom_brep::CoaxialRead;
    Ok(
        match geom_brep::coaxial_tangent(sa, sb, reach.lever(), band) {
            Ok(CoaxialRead::Along(geom_brep::CoaxialTangent {
                circle: geom::Curve3::Circle(circle),
                margin,
                parting,
                ..
            })) => Ok(CoaxialRead::Along((circle, margin, parting))),
            Ok(CoaxialRead::Along(_)) => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a coaxial tangency's locus is not a circle",
                });
            }
            Ok(CoaxialRead::NoCurve) => Ok(CoaxialRead::NoCurve),
            Ok(CoaxialRead::Unread) => Ok(CoaxialRead::Unread),
            Err(e) => Err(e),
        },
    )
}

/// **Whether both faces come to a parallel their carriers would touch
/// along** ([`geom_brep::coaxial_touch_sites`]): neither cover is proved
/// past the strip about it, `2√(2ρm) + m` for the site's parting radius
/// `ρ` ([`second_order_strip`]). **The strip is a bound for a pair in the
/// band of touching alone**, which is the pair asked of here: past it the
/// carriers of such a pair stand apart by more than the band, so a face that
/// stays past it holds no point of the touch, and what the whole carriers
/// leave undecided there says nothing of the two faces. Carriers farther
/// from touching may cross at any distance from the site. A site or a cover
/// that does not read is come to.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: a face's distance past the strip, spliced where it is decided, superseded where it is not and the pair's own undecided pose refuses"
)]
fn both_reach_a_touch<T: geom_brep::ScalarLanes>(
    shared: &crate::faces_meet::FacesMeet<'_, T>,
    (sa, sb): (&geom::Surface<T>, &geom::Surface<T>),
    band: Band,
) -> bool {
    geom_brep::coaxial_touch_sites(sa, sb).iter().any(|site| {
        let strip = second_order_strip(site.parting, band);
        let around = geom::cover::Around::Circle(site.parallel);
        shared.covers.iter().all(|cover| {
            // A looser cover reads the face nearer, and keeps the refusal.
            let past = geom_core::DistanceFloor::of(cover.nearest_about(&around)).less(strip);
            let read = geom_core::k_stats::sealed(|| {
                geom_core::k_stats::decide_apart(TouchLocusRead::OffTouch, past, band)
            })
            .splice_where(Result::is_ok);
            !matches!(read, Ok(geom_core::k_stats::Apart::Shown(_)))
        })
    })
}

/// **The strip about a tangent circle within which carriers that part at
/// radius `parting` across it are not told apart**, `2√(2ρm) + m`, `m`
/// twice the band's escalation threshold: at a distance `s` past it they
/// stand `s²/2ρ` apart, at least four times `m`.
fn second_order_strip<T: geom_core::Real>(parting: T, band: Band) -> T {
    let two = T::from_f64(2.0);
    let m = two * band.escalate_width().at::<T>();
    two * (two * parting * m).sqrt() + m
}

/// [`coaxial_circle`] as the glue door reads it, of the two faces whose
/// covers are `shared`: a row in band is a coincidence in band, and any
/// other refusal of the pose reading a limit. The reading is of two whole
/// carriers, so in band it refuses only where both faces come to where
/// they would touch ([`both_reach_a_touch`]); elsewhere it is no circle of
/// theirs, and superseded. The pose is undecided there all the same, so
/// nothing says that the two touch along no curve.
///
/// # Errors
///
/// That refusal, typed.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the carriers' own pose, spliced where it answers and where both faces come to the touch it leaves undecided, superseded where the faces' covers clear them of it"
)]
fn coaxial_circle_typed<T: geom_brep::ScalarLanes>(
    carriers: (&geom::Surface<T>, &geom::Surface<T>),
    shared: &crate::faces_meet::FacesMeet<'_, T>,
    reach: geom_brep::ExtentBall<T>,
    read: DeclarationRead,
    band: Band,
) -> Result<CoaxialCircle<T>, BooleanError> {
    let pose = geom_core::k_stats::sealed(|| coaxial_circle(carriers, reach, band));
    let undecided = matches!(pose.look(), Ok(Err(geom_brep::SectionError::Escalated(_))));
    if undecided && !both_reach_a_touch(shared, carriers, band) {
        let _in_band = pose.superseded();
        return Ok(geom_brep::CoaxialRead::Unread);
    }
    match pose.splice()? {
        Ok(circle) => Ok(circle),
        Err(geom_brep::SectionError::Escalated(margin)) => {
            Err(AskedReading::of_coaxial_circle(margin, read).raise())
        }
        Err(_) => Err(BooleanError::TangencyUnsupported),
    }
}

/// **Whether two faces sharing `rim` make a nested touch there**: the
/// routing read the seam all round (outward normals aligned) and the two
/// faces leave the rim on the same side ([`crate::rim_wedge::departures`]).
/// A reading that does not decide is `false`.
fn nested_rim<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    rim: crate::rim_wedge::Rim<T>,
    routing: &RimRead,
    band: Band,
) -> bool {
    matches!(routing, Ok(crate::rim_wedge::RimRouting::Seam))
        && matches!(
            crate::rim_wedge::departures(a, fa, b, fb, rim, band),
            Ok(crate::rim_wedge::Departure::Same)
        )
}

/// What the glue door returns for one face pair, as a row outside the
/// crate names it ([`rim_door`]).
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RimDoor {
    /// Glued a rim junction.
    Junction,
    /// Glued a rim junction whose two carriers meet at the rim alone.
    AloneAtRim,
    /// Glued a tangency.
    Tangent,
    /// Read as no tangency (a crossing, a corner all round, a ruling).
    NotTangent,
    /// Outside the lane: no locus derives.
    Unsupported,
    /// Routed outside what the zip builds: not glued.
    Unrouted,
    /// Refused, of this kind.
    Refused(BooleanErrorKind),
}

/// **The glue door's reading of every cross pair of faces that share a
/// rim** ([`verify_distinct`]), in `a`'s face order and `b`'s within
/// each, with the faces' kinds: the row a fixture asserts its door
/// verdict by, so a mutant of the routing turns it red where the
/// union's outcome alone would not.
#[cfg(any(test, feature = "test-support"))]
///
/// # Panics
///
/// Where `tol` makes no band.
#[allow(clippy::panic)]
#[must_use]
pub fn rim_door<T: crate::props::AtRestPolicy>(
    a: &crate::AtRestBody<T>,
    b: &crate::AtRestBody<T>,
    tol: geom_core::Tol,
) -> Vec<((geom::SurfaceKind, geom::SurfaceKind), RimDoor)> {
    let Ok(band) = Band::linear(tol) else {
        panic!("a fixture's tolerance makes a band");
    };
    let (a, b): (&Body<T>, &Body<T>) = (a, b);
    let mut out = Vec::new();
    for fa in a.face_views().map(|f| f.key()).collect::<Vec<_>>() {
        for fb in b.face_views().map(|f| f.key()).collect::<Vec<_>>() {
            if !matches!(crate::rim_wedge::rim_exists(a, fa, b, fb, band), Ok(true)) {
                continue;
            }
            // Only the pairs the glue door asks: on distinct carriers, or
            // outside the carrier inventory (`glue::decided_glue`).
            if !matches!(
                carrier_pair::carrier_pair_decided(a, fa, b, fb, band),
                Ok(Ok(PairVerdict::Apart(_)
                    | PairVerdict::TwoKinds
                    | PairVerdict::NoOneRecord(_)
                    | PairVerdict::NetsUndecided(_)))
                    | Err(PairUnread::OutsideInventory)
            ) {
                continue;
            }
            let kinds = (
                a.proven_face(fa).expect_described().kind(),
                b.proven_face(fb).expect_described().kind(),
            );
            let door = match verify_distinct(a, fa, b, fb, DeclarationRead::Moot, band) {
                Ok(DistinctGlue::Junction(glued)) if glued.rim.alone => RimDoor::AloneAtRim,
                Ok(DistinctGlue::Junction(_)) => RimDoor::Junction,
                Ok(DistinctGlue::Tangent(_)) => RimDoor::Tangent,
                Err(TangencyFailure::NotTangent) => RimDoor::NotTangent,
                Err(TangencyFailure::Unsupported) => RimDoor::Unsupported,
                Err(TangencyFailure::Unrouted) => RimDoor::Unrouted,
                Err(TangencyFailure::Refused(e)) => RimDoor::Refused(e.kind()),
            };
            out.push((kinds, door));
        }
    }
    out
}

/// **A rim's junction** (C4's `Junction`, [`verify_distinct`]'s step 2):
/// the rim both faces end on glued where the routing reads the π seam
/// all round ([`crate::rim_wedge::classify_shared_rim`]), the two faces
/// leave it on opposite sides ([`crate::rim_wedge::departures`]), and
/// each operand's own edge on the rim is a convex crease of its own body
/// ([`crate::rim_wedge::rim_edges_convex`]). The last is what makes the
/// junction one: a face leaves the rim along the other face's backward
/// direction, and only the other operand's own wedge there, below π,
/// puts that direction outside its material. A concave edge (a flange
/// the other face lies inside) is no junction, nor is an edge whose sign
/// is undecided.
///
/// `None` wherever any of the three is not read so: an in-band reading,
/// a cusp, a crossing. The
/// door then reads the rim as it would without the junction, so nothing
/// here refuses: what an undecided routing means is the table's, and
/// the routing's after it ([`route_rim`]).
///
/// Of a junction, whether the two carriers meet at the rim alone is asked
/// here once, of their pose read across `meet` ([`meet_at_the_rim_alone`]). A
/// pose in band shows nothing, and stays open on the record.
///
/// # Errors
///
/// The pose reading's broken invariant ([`coaxial_circle`]).
fn junction_of<T: crate::props::AtRestPolicy>(
    a: &Body<T>,
    b: &Body<T>,
    [(fa, sa), (fb, sb)]: [(FaceKey, &geom::Surface<T>); 2],
    (rim, meet): (crate::rim_wedge::Rim<T>, geom_brep::ExtentBall<T>),
    routing: &RimRead,
    margin: MarginDiag,
    band: Band,
) -> Result<Option<GluedJunction<T>>, BooleanError> {
    if !matches!(routing, Ok(crate::rim_wedge::RimRouting::Seam)) {
        return Ok(None);
    }
    let Ok((crate::rim_wedge::Departure::Opposite, touch)) =
        crate::rim_wedge::touch(a, fa, b, fb, rim, band)
    else {
        return Ok(None);
    };
    if !crate::rim_wedge::rim_edges_convex(a, fa, rim, band)
        || !crate::rim_wedge::rim_edges_convex(b, fb, rim, band)
    {
        return Ok(None);
    }
    let alone = meet_at_the_rim_alone((sa, sb), meet, band)?;
    Ok(Some(GluedJunction {
        kinds: (sa.kind(), sb.kind()),
        rim: JunctionRim { on: rim, alone },
        touch,
        margin,
    }))
}

/// **Whether two carriers glued a junction round a rim meet along it and
/// nowhere else** ([`JunctionRim::alone`]).
///
/// Two surfaces turned about one axis meet where their sections by a half
/// plane through it do, and a line and a circle that touch, or two circles,
/// touch once. So the pair's pose answers where it has a reading
/// ([`geom_brep::coaxial_tangent`]).
///
/// A **cone and a sphere** need no pose of their own. The routing holds the
/// two normals aligned all round the rim, the cone's along a parallel meet at
/// one point of its axis and the sphere's at its centre, so the centre is on
/// the axis. A plane through the axis cuts the whole double cone in two lines,
/// each the other's mirror image, and the sphere in a circle that is its own.
/// One line touches the circle at the rim, so the other touches it there too,
/// and neither meets it again: the rim is the only place either nappe meets the
/// sphere. A **cone and a torus** are asked it: the other line may cross the
/// tube, and the pose claims the rim only where it decides that line clear.
///
/// All this is of a pair that touches exactly, and the readings hold it within
/// the band. The pose's are metered over `meet`, and the routing's angle over
/// the farther of the two faces' reaches ([`crate::rim_wedge::classify_shared_rim`]),
/// so a centre off the axis, or a sphere a little too large, parts the two
/// faces from a pair that does touch by about the band's zero at most,
/// anywhere on them. A second crossing that small stands within the band of the
/// first surface the whole way from the rim.
///
/// # Errors
///
/// The pose reading's broken invariant ([`coaxial_circle`]).
fn meet_at_the_rim_alone<T: geom_brep::ScalarLanes>(
    (a, b): (&geom::Surface<T>, &geom::Surface<T>),
    meet: geom_brep::ExtentBall<T>,
    band: Band,
) -> Result<bool, BooleanError> {
    use geom::SurfaceKind::{Cone, Sphere};
    if matches!((a.kind(), b.kind()), (Cone, Sphere) | (Sphere, Cone)) {
        return Ok(true);
    }
    Ok(matches!(
        coaxial_circle((a, b), meet, band)?,
        Ok(geom_brep::CoaxialRead::Along(_))
    ))
}

/// The ruling's table's routing of a shared rim, or the escalation that
/// stopped it ([`crate::rim_wedge::classify_shared_rim`]).
type RimRead = Result<crate::rim_wedge::RimRouting, geom_brep::WedgeEscalation>;

/// **The routing of the rim `fa` and `fb` share**, read once for the glue
/// door's junction, its nested touch and its routing after a touch: the
/// two surfaces with their sense bits, the wedge levered at the farther
/// of the two faces' extents, each read in its own operand
/// ([`fn@crate::wedge_reach`]) over the rim's whole turn.
#[allow(clippy::too_many_arguments)]
fn rim_routing<T: crate::props::AtRestPolicy>(
    (a, fa, sa, sense_a): (&Body<T>, FaceKey, &geom::Surface<T>, bool),
    (b, fb, sb, sense_b): (&Body<T>, FaceKey, &geom::Surface<T>, bool),
    rim: crate::rim_wedge::Rim<T>,
    band: Band,
) -> RimRead {
    let circle = rim.circle();
    let whole = (T::zero(), geom::conic_period::<T>().length());
    let (ra, rb) = (
        crate::wedge_reach(a, [fa; 2], &circle, whole, band),
        crate::wedge_reach(b, [fb; 2], &circle, whole, band),
    );
    let reach = crate::wedge_reach::Farther(&ra, &rb);
    let images = [
        crate::rim_wedge::rim_image(a, fa, rim, band),
        crate::rim_wedge::rim_image(b, fb, rim, band),
    ];
    crate::rim_wedge::classify_shared_rim(
        geom_brep::SideFace {
            surface: sa,
            sense: geom_brep::FaceSense::of_same_sense(sense_a),
        },
        geom_brep::SideFace {
            surface: sb,
            sense: geom_brep::FaceSense::of_same_sense(sense_b),
        },
        rim,
        images,
        T::nurbs_lane(),
        reach.bounds(),
        band,
    )
}

/// Every reading of the rim two faces are asked along, whether it is one
/// rim and how each face runs it, asks the rim's coincidence.
impl refusal_routes::CoincidenceQuestion for crate::rim_wedge::RimWedgeRead {
    fn coincidence(self) -> Coincide {
        match self {
            Self::RimExists
            | Self::Radius
            | Self::Center
            | Self::AxisParallel
            | Self::CoverPlace
            | Self::CoverOrder
            | Self::CoverTurn
            | Self::RimTraversal
            | Self::RimAxisSense => Coincide::Rim,
        }
    }
}

/// **What a rim's departures left unread, as the glue door refuses it**:
/// a margin of the rim's own in band is the rim's coincidence, and one of
/// another reader's says an edge is in band of the rim
/// ([`Coincide::RimEdge`]); a face whose containment
/// door read no verdict and no margin is that face's, as the tangent
/// line's own placement refuses it ([`locus_through_both_faces`]): its
/// door's refusal carried whole, or a curved trim the chart door does not
/// read ([`BooleanError::CurvedBooleanUnsupported`]); a fault is the
/// kernel's.
fn rim_unread<T: Real>(
    unread: crate::rim_wedge::RimUnread,
    read: DeclarationRead,
    faces: [(Operand, FaceKey, &geom::Surface<T>); 2],
) -> TangencyFailure {
    TangencyFailure::Refused(match unread {
        crate::rim_wedge::RimUnread::InBand(why) => BooleanError::with_read(why, Some(read)),
        crate::rim_wedge::RimUnread::ReaderInBand(margin) => {
            AskedReading::of_rim_reader(margin, read).raise()
        }
        crate::rim_wedge::RimUnread::Unplaced { side, why } => {
            let (operand, face, surface) = side.of(faces);
            match why {
                crate::rim_wedge::Unplaced::Door(e) => reduce::esc(e, operand, face),
                crate::rim_wedge::Unplaced::Trim => BooleanError::CurvedBooleanUnsupported {
                    operand,
                    face,
                    kind: surface.kind(),
                },
            }
        }
        crate::rim_wedge::RimUnread::Fault(what) => BooleanError::ClassificationInvariant { what },
    })
}

/// **The rim routing of a tangency along a circle** (C7), read after
/// the table certified the touch: the material wedge of the junction the
/// two faces make, read off the operands' outward normals and which way
/// each face leaves the rim ([`crate::rim_wedge::departures`]). Wedge π
/// with the faces leaving on opposite sides is the smooth seam, which the
/// zip mints, glued here as a tangency: the door's junction
/// ([`junction_of`]) took every such rim whose operands' own rim edges
/// are convex creases, so what reaches here is one it did not. A cusp (the cusp family has no locus arm for
/// a circle) and a junction the routing cannot place are not glued
/// ([`TangencyFailure::Unrouted`]), and a rim whose stations disagree is
/// refused ([`BooleanError::TangencyUnsupported`]),
/// no reading of the pair settling it. The reading is the
/// operands', the same under every op: the junction the result carries
/// per op needs the membership, which this stage does not hold (filed:
/// `work/contacthold/a-touch-only-rim-with-no-derivable-locus-refuses-every-op-as-a-cusp.md`).
/// The wedge is levered at the farther of the two faces' extents, each
/// read in its own operand ([`fn@crate::wedge_reach`]).
#[allow(clippy::too_many_arguments)]
fn route_rim<T: geom_brep::ScalarLanes>(
    (a, fa, sa): (&Body<T>, FaceKey, &geom::Surface<T>),
    (b, fb, sb): (&Body<T>, FaceKey, &geom::Surface<T>),
    rim: crate::rim_wedge::Rim<T>,
    routing: RimRead,
    read: DeclarationRead,
    band: Band,
) -> Result<(), TangencyFailure> {
    use TangencyFailure::{Refused, Unrouted};
    let in_band =
        |why: geom_brep::WedgeEscalation| Refused(AskedReading::of_rim_wedge(&why, read).raise());
    match routing.map_err(in_band)? {
        crate::rim_wedge::RimRouting::Seam => {
            match crate::rim_wedge::departures(a, fa, b, fb, rim, band)
                .map_err(|e| rim_unread(e, read, [(Operand::A, fa, sa), (Operand::B, fb, sb)]))?
            {
                crate::rim_wedge::Departure::Opposite => Ok(()),
                crate::rim_wedge::Departure::Same
                | crate::rim_wedge::Departure::Mixed
                | crate::rim_wedge::Departure::NoEdge
                | crate::rim_wedge::Departure::Untouched
                | crate::rim_wedge::Departure::Unread => Err(Unrouted),
            }
        }
        crate::rim_wedge::RimRouting::Cusp(_) => Err(Unrouted),
        // A rim whose stations disagree: no reading of the pair settles
        // it, so it is refused (`TangencyFailure::Refused`), not routed. The
        // mixed seam's own error (`BooleanError::MixedSeam`) names an
        // edge of the result, which a rim between two operands is not.
        // A rim whose spline face the kernel cannot read: the tangency
        // is unsupported, not a coincidence in band.
        crate::rim_wedge::RimRouting::Mixed(_) | crate::rim_wedge::RimRouting::ChartUnread => {
            Err(Refused(BooleanError::TangencyUnsupported))
        }
        // The table verified the pair tangent with a definite
        // second-order margin, so neither a crossing nor an osculating
        // lamina remains for the routing to find.
        crate::rim_wedge::RimRouting::Transverse | crate::rim_wedge::RimRouting::Lamina => {
            Err(Refused(BooleanError::ClassificationInvariant {
                what: "rim routing: a verified tangency read as a crossing or a lamina",
            }))
        }
    }
}

/// A face of a pair whose extent along a line does not read: its operand
/// and why ([`witness_span`]).
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) struct UnreadFace {
    operand: Operand,
    what: &'static str,
}

impl From<crate::tangent_line::ReaderFault> for BooleanError {
    fn from(crate::tangent_line::ReaderFault { what }: crate::tangent_line::ReaderFault) -> Self {
        Self::ClassificationInvariant { what }
    }
}

impl From<UnreadFace> for BooleanError {
    fn from(UnreadFace { operand, what }: UnreadFace) -> Self {
        Self::InvalidInput { operand, what }
    }
}

/// The parameter spans of the line `origin + t·dir` (`dir` unit) the
/// two faces reach along it: their union, and their overlap, where both
/// faces' extents meet ([`locus_through_both_faces`]), the extent the
/// glue door's table meters the witness over where it is a length. Each
/// face's span is its cover's range along the line
/// ([`crate::cover::face_cover`], [`geom::cover::Cover::range_along`]),
/// which holds every point of the face. The union is widened by the
/// band's pad ([`crate::tangent_line::witness_pad`], a tolerance: a witness point stands
/// within the band of each face, not on it), which can only meter the
/// witness over more. The overlap is not: widened, it would read extents
/// meeting at one point as meeting along a length, where no interiors
/// meet.
#[allow(clippy::type_complexity)]
fn witness_span<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    line: &geom::Line<T>,
    band: Band,
) -> Result<((T, T), (T, T)), UnreadFace> {
    let span = |body: &Body<T>, f, operand| -> Result<(T, T), UnreadFace> {
        let invalid = |what| UnreadFace { operand, what };
        body.face(f)
            .ok_or(invalid("declared face's boundary is unwalkable"))?;
        // cover-reader: examines — each face's cover's range along the tangent line bounds the witness span: a bigger range admits a pair to the exact line reading and lengthens the metered span, which only refuses more
        let cover = crate::cover::face_cover(body, f, band)
            .map_err(|_| invalid("a face of the pair has no cover to meter the tangent witness"))?;
        Ok(cover.range_along(line.origin, line.dir.get() / line.dir.get().norm_squared()))
    };
    let (sa, sb) = (span(a, fa, Operand::A)?, span(b, fb, Operand::B)?);
    let pad = crate::tangent_line::witness_pad::<T>(band);
    Ok((
        (sa.0.min(sb.0) - pad, sa.1.max(sb.1) + pad),
        (sa.0.max(sb.0), sa.1.min(sb.1)),
    ))
}

/// Whether two faces' extents along their tangent line meet along a
/// length: the one gate the op's interiors read
/// ([`locus_through_both_faces`]) and the census's face–face confirm
/// ([`tangent_pair_at_rest`]) pass before reading the line. Extents
/// meeting at one point meet at an end of each, on both faces'
/// boundaries, where the interiors do not meet: `false`, as for extents
/// apart.
///
/// # Errors
///
/// The overlap's length in band.
pub(crate) fn tangent_extents_meet<T: Decide>(
    overlap: (T, T),
    band: Band,
) -> Result<bool, Escalation<TouchLocusRead>> {
    Ok(crate::validate::decide(
        TouchLocusRead::LineOverlap,
        Margin::of(overlap.1 - overlap.0),
        band,
    )? == Sign::Positive)
}

/// Whether a verified tangent line runs through both faces' interiors
/// over `overlap`: the op's read, [`line_through_both_faces`] under the
/// op's refusals. A line along a face's boundary is the edge form of
/// the touch, which the edge records carry.
///
/// # Errors
///
/// The overlap's length in band ([`tangent_extents_meet`]), or what
/// [`line_through_both_faces`] leaves unread: a placement margin in
/// band, the containment door's own refusal, or a curved trim the chart
/// door gives no verdict for ([`BooleanError::CurvedBooleanUnsupported`]).
fn locus_through_both_faces<T: geom_brep::ScalarLanes>(
    faces: [(&Body<T>, FaceKey, Operand, geom::SurfaceKind); 2],
    locus: &geom::Curve3<T>,
    overlap: (T, T),
    read: DeclarationRead,
    band: Band,
) -> Result<bool, BooleanError> {
    if !tangent_extents_meet(overlap, band)
        .map_err(|why| BooleanError::with_read(why, Some(read)))?
    {
        return Ok(false);
    }
    line_through_both_faces(
        faces.map(|(body, face, ..)| (body, face)),
        locus,
        overlap,
        band,
        |i, why, held: &mut Vec<BooleanError>| {
            let (_, face, operand, kind) = faces[i];
            held.push(face_unread_refusal(why, (operand, face, kind), read));
        },
    )
    .map_err(|held| {
        held.into_iter()
            .next()
            .unwrap_or(BooleanError::ClassificationInvariant {
                what: "a held tangent-line station with nothing pushed",
            })
    })
}

/// **The op's refusal for a face that left a tangent line unread**
/// ([`locus_through_both_faces`]): the tangent locus's coincidence where the
/// boundary pass met the locus in band, a limit where a curved trim or
/// meeting has no reading, the door's own refusal, and the invariant a
/// broken premise names.
fn face_unread_refusal(
    why: FaceUnread,
    (operand, face, kind): (Operand, FaceKey, geom::SurfaceKind),
    read: DeclarationRead,
) -> BooleanError {
    use geom_brep::curve_face::BoundaryRefusal;
    use geom_brep::curve_pair::MeetKind;
    let unsupported = BooleanError::CurvedBooleanUnsupported {
        operand,
        face,
        kind,
    };
    match why {
        FaceUnread::Trim | FaceUnread::Boundary(BoundaryRefusal::Met(MeetKind::Unread(_))) => {
            unsupported
        }
        FaceUnread::Placement(e) => reduce::esc(e, operand, face),
        FaceUnread::Fault(what)
        | FaceUnread::Boundary(BoundaryRefusal::Met(MeetKind::Fault { what })) => {
            BooleanError::ClassificationInvariant { what }
        }
        FaceUnread::Boundary(
            why @ (BoundaryRefusal::Escalated(_)
            | BoundaryRefusal::Met(MeetKind::Escalated(_) | MeetKind::Touch(_))),
        ) => AskedReading::held(AskedReading::of_locus_boundary(&why, read)),
    }
}

fn validate_declarations<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    b: &Body<T>,
    decls: &Glue<T>,
) -> Result<(), BooleanError> {
    let bad = |operand, what| BooleanError::InvalidInput { operand, what };
    // THE C8 boundary, stated once: a declared face must sit on a
    // carrier the classification's certified ladder describes, its
    // `INVENTORY`, or be one of two spline faces declared one carrier,
    // which the face-pair door reads on their nets and refuses where they
    // do not settle it (`contact_verify`), or be a point touch a fold
    // step was given. Kinds outside it refuse typed
    // at this door; undeclared touching refuses forever at the
    // classification frontiers — the door only widens what a VERIFIED
    // declaration can unlock. Per-class
    // geometric admission (the `Tangent` witness lane) is
    // `verify_glued_contacts`' half of the door.
    //
    // This inventory is the ONE place a kind becomes declarable, and
    // that is what makes the operand gate's covered-pair admission
    // kind-generic without being kind-blind: a face whose carrier has
    // no rung here can never appear in a surviving declaration, so it
    // can never be covered there either. The one exception is a given
    // point touch, which is this operation's own decision and no
    // caller's, and which covers a point and no carrier.
    // A declared face key is the caller's input, so a stale one refuses
    // typed; every later read of it is proven.
    let kind_of = |body: &Body<T>, f: FaceKey, operand| {
        body.face(f)
            .map(|f| f.expect_described().kind())
            .ok_or_else(|| bad(operand, "declared face key does not resolve"))
    };
    let inventory_face = |kind, operand, glued_splines| -> Result<(), BooleanError> {
        if geom_brep::carrier_eq::in_inventory(kind) || glued_splines {
            Ok(())
        } else {
            Err(bad(operand, geom_brep::carrier_eq::OUTSIDE_REST_INVENTORY))
        }
    };
    for pair in &decls.pairs {
        let (fa, fb, class) = (pair.a, pair.b, pair.class());
        // A pair declared twice under DIFFERENT classes is a caller bug
        // refused here — the check the `GluedPairs` map's
        // last-write-wins build would otherwise resolve silently now
        // that the op holds two class arms.
        if decls
            .pairs
            .iter()
            .any(|d| (d.a, d.b) == (fa, fb) && d.class() != class)
        {
            return Err(bad(
                Operand::A,
                "one face pair is declared twice under different contact classes",
            ));
        }
        let kinds = (kind_of(a, fa, Operand::A)?, kind_of(b, fb, Operand::B)?);
        let glued_splines =
            class.is_one_carrier() && kinds == (geom::SurfaceKind::Nurbs, geom::SurfaceKind::Nurbs);
        // A point touch a fold step is given claims no carrier relation:
        // its door places the point again on its own lanes, one of which
        // is a spline wall's ([`point_touch::given`]).
        if matches!(pair.given(), Some(GivenDecision::PointTouch { .. })) {
            continue;
        }
        inventory_face(kinds.0, Operand::A, glued_splines)?;
        inventory_face(kinds.1, Operand::B, glued_splines)?;
    }
    validate_carried(a, &decls.records_a, Operand::A)?;
    validate_carried(b, &decls.records_b, Operand::B)
}

/// **Every key an operand's carried records name resolves in `body`**,
/// and each record names two cells neither of which bounds the other:
/// `BooleanInputs`' contract, a dangling key refused typed.
///
/// # Errors
///
/// [`BooleanError::InvalidInput`] for the first record that fails,
/// naming the kind of cell that does not resolve.
pub(in crate::boolean) fn validate_carried<T: Real>(
    body: &Body<T>,
    c: &OperandRecords,
    operand: Operand,
) -> Result<(), BooleanError> {
    let bad = |what| BooleanError::InvalidInput { operand, what };
    for carried in c.rows() {
        let cells = carried.contact.cells();
        for cell in cells {
            if !cell.held_by(body) {
                return Err(bad(match cell {
                    Cell::Vertex(_) => "a carried record's vertex key does not resolve",
                    Cell::Edge(_) => "a carried record's edge key does not resolve",
                    Cell::Face(_) => "a carried record's face key does not resolve",
                }));
            }
        }
        // A record's two cells' interiors meet, so neither bounds the other.
        if records::incident(body, cells) {
            return Err(bad("a carried record's one cell bounds the other"));
        }
    }
    Ok(())
}

/// **Why a cut's tool's fuse refused** ([`BooleanError::ToolFuseRefused`]).
#[derive(Debug, Clone)]
pub enum ToolFuseRefusal {
    /// The union's own refusal: at a fold step, its operands the fold's
    /// accumulation and the solid it joins, or where two of the solids are
    /// judged by their own union, its operands those two. Each is in the keys
    /// of `B`'s solids carved out of it: a seat the union has no glue arm
    /// for refuses here, naming the carrier pair.
    Step(BooleanError),
    /// No reading decided whether two of the solids overlap, so no union was
    /// begun.
    Unread {
        /// The two, in `B`'s keys.
        solids: [crate::SolidKey; 2],
        /// The refusal of the last reading, the two's own meet, the first its
        /// operand A.
        error: BooleanError,
    },
    /// The union's read of a class of the solids' faces its verdicts
    /// glue, before any fold step, refused ([`crate::NaryRefusal::Class`]):
    /// `kept` and `member` are the solids, by their places in the group
    /// of `B`'s solids the fuse joins (its solids in `B`'s solid order),
    /// whose face the refusal reads against and whose cell or face
    /// refused; `error` is in those solids' keys.
    Class {
        /// The solid whose face wears the description read against.
        kept: usize,
        /// The solid whose cell or face refused.
        member: usize,
        /// The refusal.
        error: BooleanError,
    },
    /// What `face`, a face of the union, holds of `B`'s faces could not
    /// be read, so the cut cannot name the tool's faces it cuts along.
    Holding {
        /// The union's face, in its keys.
        face: FaceKey,
        /// Why.
        refusal: HeldRefusal,
    },
    /// The union keeps a touch of its own boundary that no record of `B`
    /// states, so the cut cannot say whose touch it carries.
    Touch {
        /// The touch's two cells, in the union's keys.
        cells: [Cell; 2],
    },
}

pub use join_lift::BooleanJoin;

/// The one conversion of a chord-join refusal into the Boolean's, held
/// by the type: [`BooleanJoin`]'s field is private to this module, so
/// [`BooleanError::Join`] is built only here, and never around a
/// lineage row.
mod join_lift {
    use super::{BooleanError, JoinError};

    /// A chord-join refusal the Boolean nests whole: any
    /// [`JoinError`] but a lineage row.
    #[derive(Debug, Clone)]
    pub struct BooleanJoin(JoinError);

    impl BooleanJoin {
        /// The join's own refusal.
        #[must_use]
        pub fn error(&self) -> &JoinError {
            &self.0
        }
    }

    impl core::fmt::Display for BooleanJoin {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            self.0.fmt(f)
        }
    }

    /// Nested whole ([`BooleanError::Join`]), except a lineage row the
    /// join's division list refused, which is the Boolean's own
    /// [`BooleanError::LineageRow`], so one lineage refusal reaches a
    /// caller one way.
    impl From<JoinError> for BooleanError {
        fn from(error: JoinError) -> Self {
            match error {
                JoinError::LineageRow(refusal) => refusal.into(),
                other => Self::Join(BooleanJoin(other)),
            }
        }
    }
}

pub use merge_lift::BooleanMerge;

/// The one conversion of a merge-door refusal into the Boolean's, held
/// by the type: [`BooleanMerge`]'s field is private to this module, so
/// [`BooleanError::Merge`] is built only here, and never around the
/// door's re-description of a kept boundary.
mod merge_lift {
    use super::{BooleanError, MergeCoplanarError};

    /// A merge-door refusal the Boolean nests whole: any
    /// [`MergeCoplanarError`] but a kept boundary left undescribed.
    #[derive(Debug, Clone)]
    pub struct BooleanMerge(MergeCoplanarError);

    impl BooleanMerge {
        /// The merge door's own refusal.
        #[must_use]
        pub fn error(&self) -> &MergeCoplanarError {
            &self.0
        }
    }

    impl core::fmt::Display for BooleanMerge {
        fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            self.0.fmt(f)
        }
    }

    /// Nested whole ([`BooleanError::Merge`]), except the door's
    /// re-description of its kept faces' boundaries, which refuses as the
    /// Boolean's own description pass does (`ops::of_describe`), so one
    /// undescribed edge reaches a caller one way.
    impl From<MergeCoplanarError> for BooleanError {
        fn from(error: MergeCoplanarError) -> Self {
            // The output merge reads the glue's classes with its runs, so
            // its class reading and its act refuse as the Boolean's own.
            let error = match error {
                MergeCoplanarError::ClassUnheld { refusal } => {
                    return Self::ClassUnheld { refusal };
                }
                MergeCoplanarError::OneRecordUncertified { error } => {
                    return Self::OneRecordUncertified { source: error };
                }
                error => error,
            };
            match error.kept_boundary() {
                Some(described) => super::ops::of_describe(described),
                None => Self::Merge(BooleanMerge(error)),
            }
        }
    }
}

impl From<crate::lineage::RowRefusal> for BooleanError {
    fn from(refusal: crate::lineage::RowRefusal) -> Self {
        Self::LineageRow {
            rows: refusal.rows,
            defect: refusal.defect,
            key: refusal.key,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod two_tori_rows {
    //! Two tori glued a junction round a rim, read over a box of where their
    //! axes stand ([`super::meet_at_the_rim_alone`]).
    use geom_core::{Band, Interval, ParamSymbol, Point3, Real, Sym, SymBudget, Tol, Vec3};

    type Boxed = Sym<Interval>;

    /// An ogee's two tubes, radii 0.4 and 0.5, touching from outside at the
    /// circle of radius 1 about `y`, their axes moved along `x` by what `at`
    /// makes of one parameter known to `±half`: what is claimed of them, and how
    /// many readings stay open.
    fn ogee(half: f64, at: impl Fn(Boxed) -> [Boxed; 2]) -> (bool, usize) {
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        geom_core::sym::with_session(budget, || {
            let k = Boxed::from_f64;
            let by = Sym::param_over(
                ParamSymbol::new(test_utils::symbol_id("ogee_axis")),
                Interval::from_bounds(-half, half),
                -half,
                half,
            );
            let [x, y] = at(by);
            let tube = |x, major, minor| geom::Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(x, k(0.0), k(0.0)),
                    Vec3::unit_y(),
                    Vec3::unit_x(),
                ),
                ring: geom::RingTorus::fixture(k(major), k(minor), Tol::witness()),
            };
            let (barrel, bell) = (tube(x, 0.6, 0.4), tube(y, 1.5, 0.5));
            let meet = geom_brep::ExtentBall::fixture(Point3::origin(), k(1.5));
            let band = Band::linear(Tol::witness()).unwrap();
            let bracket = geom_core::k_stats::Bracket::open();
            let alone = super::meet_at_the_rim_alone((&barrel, &bell), meet, band).unwrap();
            (alone, bracket.finish().escalations.len())
        })
        .0
    }

    /// **Two axes that move together are one at every member**, however far
    /// they move. Red where each is read by its own box.
    #[test]
    fn two_axes_that_move_together_are_read_as_one() {
        for half in [0.0, 1e2 * Tol::witness().eps(), 1e-2] {
            assert_eq!(ogee(half, |by| [by, by]), (true, 0), "within {half}");
        }
    }

    /// **An offset between the axes is asked of every member**: one known to a
    /// box past the band is left open, and nothing is claimed; one within the
    /// zero throughout is claimed, and one past the band is not, with nothing
    /// open either way. Red where the box's middle answers.
    #[test]
    fn an_offset_between_two_axes_is_open_over_a_box_that_parts_them() {
        let eps = Tol::witness().eps();
        let k = Boxed::from_f64;
        let (alone, open) = ogee(1e2 * eps, |by| [k(0.0), by]);
        assert!(!alone && open > 0, "a box across the band: {alone}, {open}");
        assert_eq!(ogee(0.1 * eps, |by| [k(0.0), by]), (true, 0), "in the zero");
        let off = ogee(eps, |by| [k(0.0), k(1e3 * eps) + by]);
        assert_eq!(off, (false, 0), "past the band");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::contain::ContainRead;
    use crate::line_runs::{STATION_OFF_CARRIER, UNCERTIFIED_BOUNDARY, station_place};
    use geom_core::COINCIDENCE_RECOURSE;
    use geom_core::ladder::{Aborts, Refusal};

    /// Two cylinder-wall sheets on two bodies: a unit wall about the
    /// origin over angles `wall`, z in [0, 1], and a bore of radius 1 − `d`
    /// about (`d`, 0, 0) over `bore`, z in [0.2, 0.8], tangent inside it
    /// along the ruling at x = 1, both turned `turn` about z.
    fn near_equal_bore(
        d: f64,
        (wall, bore): ((f64, f64), (f64, f64)),
        turn: f64,
    ) -> ((Body<f64>, FaceKey), (Body<f64>, FaceKey)) {
        use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed};
        use geom_core::Vec3;
        let tol = Tol::witness();
        let (c, s) = (turn.cos(), turn.sin());
        let sheet = |x: f64, radius: f64, us: (f64, f64), zs: (f64, f64), sense: bool| {
            let mut body = Body::<f64>::new();
            let frame = CylFrame {
                origin: Point3::new(x * c, x * s, 0.0),
                axis: Vec3::unit_z(),
                radius,
                u_ref: Vec3::new(c, s, 0.0),
            };
            let (face, _) = cyl_wall_sheet_keyed(&mut body, frame, CylKey::Bare, us, zs, tol);
            crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
            crate::test_support_fixtures::set_sheet_sense(
                &mut body,
                face,
                geom_brep::FaceSense::of_same_sense(sense),
                tol,
            );
            (body, face)
        };
        (
            sheet(0.0, 1.0, wall, (0.0, 1.0), true),
            sheet(d, 1.0 - d, bore, (0.2, 0.8), false),
        )
    }

    /// What the glue door said of a pair, for a failing assertion.
    fn door_said(read: &Result<DistinctGlue<f64>, TangencyFailure>) -> String {
        match read {
            Ok(DistinctGlue::Tangent(_)) => "glued a tangency".to_owned(),
            Ok(DistinctGlue::Junction(_)) => "glued a junction".to_owned(),
            Err(TangencyFailure::Refused(e)) => format!("refused {e:?}"),
            Err(_) => "no tangency".to_owned(),
        }
    }

    /// The glue door on [`near_equal_bore`].
    fn bore_door(
        d: f64,
        windows: ((f64, f64), (f64, f64)),
        turn: f64,
    ) -> Result<DistinctGlue<f64>, TangencyFailure> {
        let band = Band::linear(Tol::witness()).unwrap();
        let ((a, fa), (b, fb)) = near_equal_bore(d, windows, turn);
        verify_distinct(&a, fa, &b, fb, DeclarationRead::Moot, band)
    }

    /// Whether the door refused the touch in band at the predicate
    /// `predicate`, or at any where `None`.
    fn refused_in_band(
        read: &Result<DistinctGlue<f64>, TangencyFailure>,
        predicate: Option<geom_core::Predicate>,
    ) -> bool {
        matches!(
            read,
            Err(TangencyFailure::Refused(BooleanError::Escalated(diag))) if matches!(diag.decision(), BooleanDecision::Coincidence(Coincide::Contact, _)) && predicate.is_none_or(|p| diag.predicate == p)
        )
    }

    /// **A refusal of the act by a reading the class does not take is the
    /// kernel's limit, and any other its defect**, in what each stands as
    /// and in how each ends, from the merge, from a Boolean and as a finding
    /// at rest. Red where all are typed alike, in any of the three.
    #[test]
    fn a_refusal_past_the_class_reading_is_a_limit_and_no_defect() {
        use geom_brep::{CertCheck, CertifyError};
        let edge = EdgeKey::default();
        let outlives = EulerOpError::OutlivesMerge {
            edge,
            faces: [FaceKey::default(); 2],
            error: Box::new(CertifyError::Unimplemented),
        };
        let gate = |error| EulerOpError::DescriptionUncertified {
            edge: crate::euler::EdgeSubject::Keyed(edge),
            error,
        };
        let one_arc = CertifyError::PlaneNurbs(geom_brep::PlaneNurbsRefusal::TubeNotOneArc {
            rungs: 1,
            cause: geom_brep::ssi::OneArcRefusal::Short,
        });
        let margin = geom_core::MarginDiag::value(2e-9);
        let past = |check| CertifyError::ResidualExceeded {
            check,
            sample: 0,
            margin,
        };
        let in_band = |check| CertifyError::Escalated {
            check,
            sample: 0,
            cause: Indeterminate {
                margin,
                terminal_sliver: false,
                band: Band::linear(Tol::witness()).unwrap(),
                predicate: geom_core::test_support::StandIn::Reading.erased(),
            },
        };
        let surface = CertCheck::SurfaceResidual {
            surface: crate::SurfaceKey::default(),
        };
        let limit = (Ok(Refusal::Limit), geom_core::NOT_YET_ENDING);
        let defect = (Err(Aborts), KERNEL_DEFECT_ENDING);
        for (error, (stands, ends)) in [
            (outlives, limit),
            (gate(one_arc), limit),
            (gate(in_band(CertCheck::Transversality)), limit),
            (gate(in_band(CertCheck::ChartResidual)), limit),
            (gate(in_band(CertCheck::GeneralLane)), limit),
            (
                gate(CertifyError::NoGeneralLane {
                    chart: geom::SurfaceKind::Sphere,
                    carrier: geom::CurveKind::Circle,
                    gap: geom_brep::LaneGap::Pose {
                        piece: 0,
                        channel: geom_brep::SectorChannel::Azimuth,
                    },
                }),
                limit,
            ),
            (gate(past(CertCheck::ChartResidual)), defect),
            (gate(past(surface)), defect),
            (gate(in_band(surface)), defect),
            (gate(CertifyError::Unimplemented), defect),
        ] {
            let merge = MergeCoplanarError::OneRecordUncertified { error };
            let build = geom_brep::recourse::ReadAt::Run(geom_brep::recourse::Reading::Build);
            let words = geom_brep::recourse::read_at(&merge, Some(build)).to_string();
            assert!(words.ends_with(ends), "{words}");
            let found = crate::ValidationError::MergeUndecidedAtRest {
                edge,
                refusal: Box::new(merge.clone()),
            };
            assert_eq!(found.refusal(), stands, "{found}");
            let said = BooleanError::from(merge);
            assert_eq!(said.refusal(), stands, "{said}");
            assert!(said.to_string().ends_with(ends), "{said}");
        }
    }

    /// **The glue door levers a tangency's second order at how far both
    /// faces run off the locus** (`crates/topo/README.md`, tier 3′): a
    /// unit wall and a bore of radius 1 − δ tangent inside it along a
    /// ruling ([`near_equal_bore`]), the wall over angles (−0.5, `shared`)
    /// and the bore over (−`shared`, 0.3), so on each side of the ruling
    /// they run beside each other `shared` radians. At δ a hundred bands,
    /// and at δ ten thousand bands sharing ±1e-3, the sheets part by under
    /// a band over that run, so the door's table reads the second order in
    /// band and refuses the pair rather than glue it. Red where the
    /// sagitta is levered at the meet's diameter, at its box, or at either
    /// sheet's own reach from the ruling. Nested, the bore over ±0.3
    /// inside the wall over ±0.5, the sheets part by four bands and the
    /// door glues the tangency.
    #[test]
    fn the_glue_door_reads_a_near_equal_bores_second_order_where_both_sheets_are() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (bands_100, bands_1e4) = (100.0 * band.escalate(), 1e4 * band.escalate());
        for (d, shared) in [
            (bands_100, 1e-3),
            (bands_100, 1e-2),
            (bands_100, 0.1),
            (bands_1e4, 1e-3),
        ] {
            let read = bore_door(d, ((-0.5, shared), (-shared, 0.3)), 0.0);
            assert!(
                refused_in_band(&read, None),
                "δ {d}, sharing ±{shared} rad: the second order is in band: {}",
                door_said(&read)
            );
        }
        let read = bore_door(bands_100, ((-0.5, 0.5), (-0.3, 0.3)), 0.0);
        assert!(
            matches!(read, Ok(DistinctGlue::Tangent(_))),
            "nested: the sheets part by four bands and the door glues: {}",
            door_said(&read)
        );
    }

    /// **The shared run reads the same arm however the pose is turned**
    /// ([`touch_reach_of`]): the near-equal bore at δ ten thousand bands,
    /// the sheets sharing ±1e-3 rad off the ruling, read upright and turned
    /// 45° about z. Each reads the run the sheets share, 1e-3 to within its
    /// covers. A box in aimed axes reads 0.045 upright and another arm
    /// turned.
    #[test]
    fn the_shared_run_reads_the_same_arm_however_the_bore_is_turned() {
        let band = Band::linear(Tol::witness()).unwrap();
        let d = 1e4 * band.escalate();
        let arm = |turn: f64| {
            let ((a, fa), (b, fb)) = near_equal_bore(d, ((-0.5, 1e-3), (-1e-3, 0.3)), turn);
            let faces = faces_meet((&a, fa), (&b, fb), band).unwrap();
            let line = geom::Curve3::Line(geom::Line {
                origin: Point3::new(turn.cos(), turn.sin(), 0.0),
                dir: geom_core::UnitVec3::exact_z(),
            });
            let reach = touch_reach_of(&faces, (&line, (0.2, 0.8)), band).unwrap();
            match reach.across {
                geom_brep::SharedRun::Arm(arm) => arm.beside().expect("a definite run").1.length(),
                other => panic!("turned {turn}: the run did not read: {other:?}"),
            }
        };
        let (upright, turned) = (arm(0.0), arm(core::f64::consts::FRAC_PI_4));
        assert!(
            (upright - 1e-3).abs() < 1e-6 + 4.0 * band.zero(),
            "upright: the run is the ±1e-3 the sheets share, from above by its chord \
             slack, read {upright}"
        );
        assert!(
            (upright - turned).abs() < 1e-12,
            "the same arm turned: {upright} upright, {turned} turned"
        );
    }

    /// **A sector's second order is levered where both faces are, not at
    /// a bound's own reach** (tier 3′;
    /// `work/heldrecords/the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach.md`).
    /// The near-equal bore at δ ten thousand bands: the wall runs half a
    /// radian each way off the ruling, the bore's sheet ±s, so the two run
    /// beside each other s, a definite run. At s the sagitta δ·s²/2 is in
    /// band; at the wall's bound across the ruling, half a radian long, it
    /// is definite. Read at the run the faces share
    /// ([`sectors::SecondArm::of`]), the bound's side is the sliver
    /// escalation (F6); read at its own reach it would be a side the
    /// faces' common region does not show.
    #[test]
    fn a_bound_past_the_other_face_reads_the_sliver_escalation_at_the_shared_run() {
        let band = Band::linear(Tol::witness()).unwrap();
        let d = 1e4 * band.escalate();
        // δ·s²/2 at the band's geometric middle.
        let sag = (band.zero() * band.escalate()).sqrt();
        let s = (2.0 * sag / d).sqrt();
        let ((a, fa), (b, fb)) = near_equal_bore(d, ((-0.5, 0.5), (-s, s)), 0.0);
        let faces = faces_meet((&a, fa), (&b, fb), band).unwrap();
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let reach = touch_reach_of(&faces, (&line, (0.2, 0.8)), band).unwrap();
        let run = GluedRun::of(&reach);
        let read = DeclarationRead::Spent(GlueClass::Tangent);
        let second = sectors::SecondArm::of(Some(run), read).expect("a definite run");
        let sectors::SecondArm::Sides { runs, .. } = second else {
            panic!("the sheets' runs read: {run:?}");
        };
        for side in runs {
            let sectors::SideArm::Beside { near, far } = side else {
                panic!("the sheets run beside each other on both sides: {side:?}");
            };
            assert!(
                near.length() <= far.length() && far.length() < 2.0 * s,
                "the run is the ±{s} the bore's sheet holds, not the wall's half radian: \
                 {near:?}..{far:?}"
            );
        }
        let wall = a.proven_face(fa).surface().unwrap();
        let bore = b.proven_face(fb).surface().unwrap();
        // The bore's material lies outside its sheet: its outward normal
        // points to the axis.
        let bore_out = geom_brep::OutwardNormal::from_chart(
            geom_core::Vec3::new(1.0, 0.0, 0.0),
            geom_brep::FaceSense::of_same_sense(false),
        );
        let p = Point3::new(1.0, 0.0, 0.5);
        let across = geom_core::Vec3::new(0.0, 1.0, 0.0);
        let side = |second| {
            sectors::tangent_relative_side(
                wall,
                bore,
                bore_out,
                p,
                across,
                (second, geom_core::test_support::fixture_lever(0.5)),
                read,
                band,
            )
        };
        match side(second) {
            Err(BooleanError::Escalated(diag))
                if matches!(
                    diag.decision(),
                    BooleanDecision::Coincidence(Coincide::TangentSide, _)
                ) =>
            {
                assert_eq!(diag.predicate, geom_brep::EntersRead::SectorOrder2.erased())
            }
            other => panic!("at the shared run the side is in band: {other:?}"),
        }
        let own_reach = sectors::SecondArm::<f64>::OwnReach;
        assert!(
            matches!(
                side(own_reach),
                Ok(sectors::SideRead::Side(SideCode::In | SideCode::Out))
            ),
            "at the bound's own reach the sagitta reads a side: {:?}",
            side(own_reach)
        );
    }

    /// **A bound reads its own side's run** (tier 3′; the delta review of
    /// PR 9565's probe). The near-equal bore at δ ten thousand bands, the
    /// wall on one side of the ruling only (u ∈ [0, 0.5]), the bore's sheet
    /// on both (±0.5): the sagitta at a half-radian run is definite. Across
    /// the ruling toward the wall's side both faces run: a side. Toward the
    /// other only the bore runs: the touch abstains. A swap of the two
    /// sides of `geom_brep::shared_run_by_side` turns both round.
    #[test]
    fn a_bound_reads_its_own_sides_run() {
        let band = Band::linear(Tol::witness()).unwrap();
        let d = 1e4 * band.escalate();
        let ((a, fa), (b, fb)) = near_equal_bore(d, ((0.0, 0.5), (-0.5, 0.5)), 0.0);
        let faces = faces_meet((&a, fa), (&b, fb), band).unwrap();
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let reach = touch_reach_of(&faces, (&line, (0.2, 0.8)), band).unwrap();
        let read = DeclarationRead::Spent(GlueClass::Tangent);
        let second =
            sectors::SecondArm::of(Some(GluedRun::of(&reach)), read).expect("the run reads");
        let wall = a.proven_face(fa).surface().unwrap();
        let bore = b.proven_face(fb).surface().unwrap();
        let bore_out = geom_brep::OutwardNormal::from_chart(
            geom_core::Vec3::new(1.0, 0.0, 0.0),
            geom_brep::FaceSense::of_same_sense(false),
        );
        let p = Point3::new(1.0, 0.0, 0.5);
        let at = |dir: f64| {
            sectors::tangent_relative_side(
                wall,
                bore,
                bore_out,
                p,
                geom_core::Vec3::new(0.0, dir, 0.0),
                (second, geom_core::test_support::fixture_lever(0.5)),
                read,
                band,
            )
        };
        assert!(
            matches!(
                at(1.0),
                Ok(sectors::SideRead::Side(SideCode::In | SideCode::Out))
            ),
            "+y: both faces run that way: {:?}",
            at(1.0)
        );
        assert_eq!(
            at(-1.0).unwrap(),
            sectors::SideRead::Abstains,
            "-y: only the bore runs"
        );
    }

    /// **A true Zero run gives a bound no side** (tier 3′; the FULL review
    /// of PR 9565's probe). The near-equal bore at δ ten thousand bands,
    /// the wall on one side of the ruling and the bore's sheet on the
    /// other: they share the ruling's length and run off it on opposite
    /// sides, so on either side the run is Zero. A bound across the ruling
    /// is not decided by the touch, at its own reach of half a radian or of
    /// 1e-4 alike: no carrier's second order stands in.
    #[test]
    fn a_true_zero_run_gives_a_bound_no_side_at_any_reach() {
        let band = Band::linear(Tol::witness()).unwrap();
        let d = 1e4 * band.escalate();
        let windows = ((0.0, 0.5), (-0.5, 0.0));
        let ((a, fa), (b, fb)) = near_equal_bore(d, windows, 0.0);
        let faces = faces_meet((&a, fa), (&b, fb), band).unwrap();
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let reach = touch_reach_of(&faces, (&line, (0.2, 0.8)), band).unwrap();
        assert!(
            matches!(reach.across, geom_brep::SharedRun::Arm(arm) if arm.beside().is_none()),
            "the sheets share the ruling and run off it on opposite sides: a Zero run, {:?}",
            reach.across
        );
        let read = DeclarationRead::Spent(GlueClass::Tangent);
        let second =
            sectors::SecondArm::of(Some(GluedRun::of(&reach)), read).expect("the run reads");
        let wall = a.proven_face(fa).surface().unwrap();
        let bore = b.proven_face(fb).surface().unwrap();
        let bore_out = geom_brep::OutwardNormal::from_chart(
            geom_core::Vec3::new(1.0, 0.0, 0.0),
            geom_brep::FaceSense::of_same_sense(false),
        );
        let p = Point3::new(1.0, 0.0, 0.5);
        for dir in [1.0, -1.0] {
            for own in [0.5, 1e-4] {
                let read = sectors::tangent_relative_side(
                    wall,
                    bore,
                    bore_out,
                    p,
                    geom_core::Vec3::new(0.0, dir, 0.0),
                    (second, geom_core::test_support::fixture_lever(own)),
                    read,
                    band,
                );
                assert_eq!(
                    read.unwrap(),
                    sectors::SideRead::Abstains,
                    "a bound across the ruling toward {dir}, its own reach {own}: no side"
                );
            }
        }
    }

    /// **The pose Ev's answer on the sliver run decides** (`[ev]` PR 9384,
    /// three-arm): the near-equal bore at δ a hundred bands, each sheet
    /// ending 0.6·Kε past the ruling on the side the other runs on, so the
    /// two run beside each other 0.6·Kε each way: a run in the sliver band.
    /// Under the three-arm form it is a margin like any other and refuses
    /// in band, here first where the line's runs are read: the station
    /// beside the wall's edge stands in band of it (`ContainRead::Edge`).
    /// Under the two-arm form it would read as meeting only on the locus
    /// and build.
    #[test]
    fn a_sliver_run_refuses_in_band_the_pose_evs_three_arm_answer_decides() {
        let band = Band::linear(Tol::witness()).unwrap();
        let s = 0.6 * band.escalate();
        let read = bore_door(100.0 * band.escalate(), ((-0.5, s), (-s, 0.3)), 0.0);
        assert!(
            refused_in_band(&read, Some(ContainRead::Edge.erased())),
            "a run of 0.6·Kε refuses in band, where the line's station stands in band \
             of the wall's edge: {}",
            door_said(&read)
        );
    }

    /// The shared run of [`near_equal_bore`]'s sheets off their ruling at
    /// x = 1 ([`touch_reach_of`]).
    fn bore_run(d: f64, windows: ((f64, f64), (f64, f64))) -> geom_brep::SharedRun<f64> {
        let band = Band::linear(Tol::witness()).unwrap();
        let ((a, fa), (b, fb)) = near_equal_bore(d, windows, 0.0);
        let faces = faces_meet((&a, fa), (&b, fb), band).unwrap();
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        touch_reach_of(&faces, (&line, (0.2, 0.8)), band)
            .unwrap()
            .across
    }

    /// **A wall wrapping past half a turn reads its own run beside the
    /// ruling, not its far side** ([`face_run`]; the delta review's P1): a
    /// unit wall over angles (−w, 1e-3) for w up to 5 rad, against the bore
    /// over (−1e-3, 0.3), δ a hundred and ten thousand bands. Each wall's
    /// run is its first exit from the ruling, so the sheets share at least
    /// the ±1e-3 they both hold; past half a turn the wall's far edge, read
    /// at its own copy on the bore's side, widens the run's far end, which
    /// only refuses. The door never glues.
    /// Red where a face's run is its cover's support across the ruling: a
    /// wall wrapping past half a turn holds the cylinder's far side there,
    /// and the door glues a tangency whose sheets part under a band.
    #[test]
    fn a_wall_wrapping_past_half_a_turn_reads_its_own_run_beside_the_ruling() {
        let band = Band::linear(Tol::witness()).unwrap();
        for bands in [100.0, 1e4] {
            let d = bands * band.escalate();
            for w in [0.5, 3.0, 4.0, 5.0] {
                let windows = ((-w, 1e-3), (-1e-3, 0.3));
                match bore_run(d, windows) {
                    geom_brep::SharedRun::Arm(arm) => {
                        let (near, far) = arm.beside().expect("a definite run");
                        // The far end holds the run's true far, 1e-3: the
                        // bore's reach on the wall's side and the wall's on
                        // the bore's.
                        assert!(
                            (near.length() - 1e-3).abs() < 1e-5 && far.length() >= 1e-3,
                            "δ {bands} bands, wall to −{w}: the run both sheets hold, read \
                             {near:?} to {far:?}"
                        );
                    }
                    // Past half a turn the wall's far edge, at its own copy,
                    // stands on the bore's side: the run's far end reads
                    // wider, and its two ends may decide apart, there only.
                    geom_brep::SharedRun::Straddles | geom_brep::SharedRun::InBand(_) => assert!(
                        w > core::f64::consts::PI,
                        "δ {bands} bands, wall to −{w}: short of half a turn the run is definite"
                    ),
                    other => panic!("δ {bands} bands, wall to −{w}: the run read {other:?}"),
                }
                let read = bore_door(d, windows, 0.0);
                assert!(
                    refused_in_band(&read, None)
                        || matches!(
                            read,
                            Err(TangencyFailure::Refused(BooleanError::TangencyUnsupported))
                        ),
                    "δ {bands} bands, wall to −{w}: the door refuses, in band or as a straddling \
                     run, and never glues: {}",
                    door_said(&read)
                );
            }
        }
    }

    /// **Two sheets meeting only on the ruling hold their tangency on the
    /// first order at both doors** (`[ev]` PR 9384; the delta review's P4):
    /// the near-equal bore with the wall over (−0.5, 0) and the bore over
    /// (0, 0.3), so each ends on the ruling and they run off it on opposite
    /// sides, at δ a hundred bands and at δ = 0.5. Each sheet's step on the
    /// ruling leaves it on its own side over the whole of the locus's run,
    /// so the side it does not hold reads Zero at both ends, and their
    /// shared run is Zero: no second order is read. The
    /// public contact door reads the touch, and the glue door glues the
    /// tangency. Red where a face's side is not read off its step on the
    /// locus (the run reads its far edge), and where a contact claim may not
    /// read a run that is Zero.
    #[test]
    fn sheets_meeting_only_on_the_ruling_hold_their_tangency_on_the_first_order() {
        let band = Band::linear(Tol::witness()).unwrap();
        for (what, d) in [
            ("δ a hundred bands", 100.0 * band.escalate()),
            ("δ 0.5", 0.5),
        ] {
            let windows = ((-0.5, 0.0), (0.0, 0.3));
            let run = bore_run(d, windows);
            assert!(
                matches!(run, geom_brep::SharedRun::Arm(arm) if arm.beside().is_none()),
                "{what}: the sheets meet only on the ruling: {run:?}"
            );
            let ((a, fa), (b, fb)) = near_equal_bore(d, windows, 0.0);
            let line = geom::Curve3::Line(geom::Line {
                origin: Point3::new(1.0, 0.0, 0.0),
                dir: geom_core::UnitVec3::exact_z(),
            });
            let verdict =
                contact_verify::tangent_pair_relation(&a, fa, &b, fb, &line, 0.2, 0.8, band);
            assert!(
                matches!(verdict, Ok(crate::contact::TangentVerdict::Touch(_))),
                "{what}: the contact door reads the touch: {verdict:?}"
            );
            let read = verify_distinct(&a, fa, &b, fb, DeclarationRead::Moot, band);
            assert!(
                matches!(read, Ok(DistinctGlue::Tangent(_))),
                "{what}: the glue door glues the tangency: {}",
                door_said(&read)
            );
        }
    }

    /// **A sphere whose axis is off the coaxial circle's reads no run
    /// along its meridian** ([`face_run`]; the delta review's P3): the unit sphere's
    /// cap below z = 0.5 in the coaxial unit wall, tangent along the
    /// equator, its frame turned about y so its own axis leaves the
    /// circle's (its pole at the circle's point, either way, and 45°). Its
    /// chart's meridian is not the circle's, so its first exit is not read
    /// across the circle: the run refuses as unread at the axis's reading
    /// ([`geom_brep::RunUnread::AxisOff`]), and the door refuses the pair
    /// typed rather than glue it. Upright, the cap has no boundary south of
    /// the circle and runs to the quarter turn there, so its run reads, and
    /// the shared run is the wall's own.
    #[test]
    fn a_sphere_whose_axis_is_off_the_circles_reads_no_run_along_its_meridian() {
        use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed, sphere_cap};
        use geom_core::Vec3;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let wall = |zs: (f64, f64)| {
            let mut body = Body::<f64>::new();
            let frame = CylFrame {
                origin: Point3::origin(),
                axis: Vec3::unit_z(),
                radius: 1.0,
                u_ref: Vec3::unit_x(),
            };
            let (face, _) =
                cyl_wall_sheet_keyed(&mut body, frame, CylKey::Bare, (-0.5, 0.5), zs, tol);
            crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
            crate::test_support_fixtures::set_sheet_sense(
                &mut body,
                face,
                geom_brep::FaceSense::AGAINST,
                tol,
            );
            (body, face)
        };
        let circle = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        for zs in [(0.0, 1e-2), (-1e-2, 0.0)] {
            let (cap, fcap) = sphere_cap(0.5, tol);
            let (w, fw) = wall(zs);
            let faces = faces_meet((&cap, fcap), (&w, fw), band).unwrap();
            let run = touch_reach_of(&faces, (&circle, (0.0, core::f64::consts::TAU)), band)
                .unwrap()
                .across;
            match run {
                geom_brep::SharedRun::Arm(arm) => {
                    let run = arm.beside().expect("a definite run").1.length();
                    assert!(
                        (run - 1e-2).abs() < 1e-6,
                        "upright, wall over z {zs:?}: the wall's run, read {run}"
                    );
                }
                other => panic!("upright, wall over z {zs:?}: the run read {other:?}"),
            }
        }
        for (what, turn, why) in [
            (
                "its pole at the circle's point",
                core::f64::consts::FRAC_PI_2,
                geom_brep::RunUnread::AxisOff,
            ),
            (
                "its pole at the circle's point, the other way",
                -core::f64::consts::FRAC_PI_2,
                geom_brep::RunUnread::AxisOff,
            ),
            (
                "tilted 45°",
                core::f64::consts::FRAC_PI_4,
                geom_brep::RunUnread::AxisOff,
            ),
        ] {
            let (cap, fcap) = sphere_cap(0.5, tol);
            let map =
                geom_core::Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), turn);
            let cap =
                crate::transform_rigid(&cap, &geom_core::test_support::rigid(&map, tol)).unwrap();
            for zs in [(0.0, 1e-2), (-1e-2, 0.0), (-1e-2, 1e-2)] {
                let (w, fw) = wall(zs);
                let faces = faces_meet((&cap, fcap), (&w, fw), band).unwrap();
                let run = touch_reach_of(&faces, (&circle, (0.0, core::f64::consts::TAU)), band)
                    .unwrap()
                    .across;
                assert!(
                    matches!(run, geom_brep::SharedRun::Unread(said) if said == why),
                    "{what}, wall over z {zs:?}: the run refuses as unread ({}): {run:?}",
                    why.what()
                );
                let door = verify_distinct(&cap, fcap, &w, fw, DeclarationRead::Moot, band);
                assert!(
                    matches!(
                        door,
                        Err(TangencyFailure::Refused(BooleanError::TangencyUnsupported))
                    ),
                    "{what}, wall over z {zs:?}: the door refuses typed: {}",
                    door_said(&door)
                );
            }
        }
    }

    /// A seamless zone of the unit sphere over `z ∈ [z0, z1]`: two full
    /// rims, each winding the turn, and no meridian edge.
    fn sphere_zone(z0: f64, z1: f64, tol: Tol) -> (Body<f64>, FaceKey) {
        use crate::construction::{FaceSurface, MefSite, MevSite};
        use geom::{Curve3, Surface};
        use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
        use geom_core::Vec3;
        let rad = |z: f64| (1.0 - z * z).sqrt();
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(rad(z0), 0.0, z0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let sphere = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: Surface::Sphere {
                        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                        radius: geom::Radius::fixture(1.0, tol),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        let rim = |body: &mut Body<f64>, z: f64, normal: Vec3<f64>| {
            let held = |axis: Vec3<f64>| {
                geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                    Point3::new(0.0, 0.0, z),
                    geom_core::UnitVec3::along(axis),
                    Vec3::unit_x(),
                ))
            };
            let rim_plane = body.add_surface(Surface::Plane {
                frame: held(normal),
            });
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(sphere, rim_plane),
                    selector: geom_brep::CurveSelector::Witness(Point3::new(-rad(z), 0.0, z)),
                },
                carrier: geom_brep::StatedCurve::new(Curve3::Circle(geom::Circle::new(
                    held(-normal),
                    geom_core::Size::fixture(rad(z)),
                ))),
                param_start: 0.0,
                param_end: core::f64::consts::TAU,
            };
            (spec, rim_plane)
        };
        let (bottom, bottom_plane) = rim(&mut body, z0, Vec3::new(0.0, 0.0, -1.0));
        let cap_b = body
            .mef(
                MefSite::Lone {
                    r#loop: seed.r#loop,
                },
                bottom,
                FaceSurface::Shared {
                    key: bottom_plane,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .unwrap();
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: cap_b.he_plus,
                    he2: cap_b.he_plus,
                },
                Point3::new(rad(z1), 0.0, z1),
                tol,
            )
            .unwrap();
        let (top, top_plane) = rim(&mut body, z1, Vec3::unit_z());
        body.mef(
            MefSite::Chords {
                he1: strut.he_minus,
                he2: strut.he_minus,
            },
            top,
            FaceSurface::Shared {
                key: top_plane,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap();
        body.kemr(strut.he_plus, strut.he_minus).unwrap();
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        (body, seed.face)
    }

    /// The wall of radius `radius` about z over angles `us` and heights
    /// `zs`, its sense `sense`.
    fn coaxial_wall(
        radius: f64,
        us: (f64, f64),
        zs: (f64, f64),
        sense: bool,
    ) -> (Body<f64>, FaceKey) {
        use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed};
        use geom_core::Vec3;
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let frame = CylFrame {
            origin: Point3::origin(),
            axis: Vec3::unit_z(),
            radius,
            u_ref: Vec3::unit_x(),
        };
        let (face, _) = cyl_wall_sheet_keyed(&mut body, frame, CylKey::Bare, us, zs, tol);
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        crate::test_support_fixtures::set_sheet_sense(
            &mut body,
            face,
            geom_brep::FaceSense::of_same_sense(sense),
            tol,
        );
        (body, face)
    }

    /// The near-equal bore ([`near_equal_bore`]) with the wall's chart turned
    /// `phi` about z, so its seam moves while its angles are stated in
    /// space.
    fn seamed_bore(
        d: f64,
        (wall, bore): ((f64, f64), (f64, f64)),
        phi: f64,
    ) -> ((Body<f64>, FaceKey), (Body<f64>, FaceKey)) {
        use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed};
        use geom_core::Vec3;
        let tol = Tol::witness();
        let sheet =
            |x: f64, radius: f64, turn: f64, us: (f64, f64), zs: (f64, f64), sense: bool| {
                let mut body = Body::<f64>::new();
                let frame = CylFrame {
                    origin: Point3::new(x, 0.0, 0.0),
                    axis: Vec3::unit_z(),
                    radius,
                    u_ref: Vec3::new(turn.cos(), turn.sin(), 0.0),
                };
                let (face, _) = cyl_wall_sheet_keyed(
                    &mut body,
                    frame,
                    CylKey::Bare,
                    (us.0 - turn, us.1 - turn),
                    zs,
                    tol,
                );
                crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
                crate::test_support_fixtures::set_sheet_sense(
                    &mut body,
                    face,
                    geom_brep::FaceSense::of_same_sense(sense),
                    tol,
                );
                (body, face)
            };
        (
            sheet(0.0, 1.0, phi, wall, (0.0, 1.0), true),
            sheet(d, 1.0 - d, 0.0, bore, (0.2, 0.8), false),
        )
    }

    /// The unit circle about z in the plane z = 0, a coaxial locus.
    fn unit_equator() -> geom::Curve3<f64> {
        geom::Curve3::circle(
            Point3::origin(),
            geom_core::Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            geom_core::Vec3::unit_x(),
        )
    }

    /// The run a pair reads across `locus`: a coaxial circle over its whole
    /// turn, a ruling over the bore's heights, z ∈ [0.2, 0.8].
    fn run_across(
        (a, fa): (&Body<f64>, FaceKey),
        (b, fb): (&Body<f64>, FaceKey),
        locus: &geom::Curve3<f64>,
    ) -> geom_brep::SharedRun<f64> {
        let band = Band::linear(Tol::witness()).unwrap();
        let faces = faces_meet((a, fa), (b, fb), band).unwrap();
        // A coaxial circle over its whole turn; a ruling over the bore's
        // heights.
        let span = locus
            .as_line()
            .map_or((0.0, core::f64::consts::TAU), |_| (0.2, 0.8));
        touch_reach_of(&faces, (locus, span), band).unwrap().across
    }

    /// The far end of a definite run, panicking on any other reading.
    fn far_end(what: &str, run: geom_brep::SharedRun<f64>) -> f64 {
        match run {
            geom_brep::SharedRun::Arm(arm) => arm
                .beside()
                .unwrap_or_else(|| panic!("{what}: a definite run, read LocusOnly"))
                .1
                .length(),
            other => panic!("{what}: a definite run, read {other:?}"),
        }
    }

    /// Whether a run reads that the faces meet only on the locus.
    fn locus_only(run: &geom_brep::SharedRun<f64>) -> bool {
        matches!(run, geom_brep::SharedRun::Arm(arm) if arm.beside().is_none())
    }

    /// **The door and the shared run read one line's crossings**
    /// ([`line_runs_through_faces`]): the near-equal bore, the wall
    /// over z ∈ [0, 1] and the bore over z ∈ [0.2, 0.8], read along the
    /// ruling over the span [0, 1]. The runs both interiors share are
    /// the bore's [0.2, 0.8], and the door's gate
    /// ([`line_through_both_faces`]) reads that the line runs through both.
    /// Over [0.85, 1] the interiors share no run: the gate reads none, and
    /// the shared run reads that the faces share no length of the line
    /// (`SharedRun::NoLength`), not a run that is Zero.
    #[test]
    fn the_door_and_the_shared_run_read_one_lines_crossings() {
        let band = Band::linear(Tol::witness()).unwrap();
        let d = 100.0 * band.escalate();
        let ((a, fa), (b, fb)) = near_equal_bore(d, ((-0.5, 0.5), (-0.3, 0.3)), 0.0);
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let faces = [(&a, fa), (&b, fb)];
        let unread = |_, _, held: &mut Vec<()>| held.push(());
        let runs = line_runs_through_faces(faces, &line, (0.0, 1.0), (band, true), unread).unwrap();
        assert!(
            matches!(runs[..], [LineRun { span: (r0, r1), interior: true }]
                if (r0 - 0.2).abs() < 1e-9 && (r1 - 0.8).abs() < 1e-9),
            "the bore's run: {runs:?}"
        );
        assert_eq!(
            line_through_both_faces(faces, &line, (0.0, 1.0), band, unread),
            Ok(true)
        );
        let runs =
            line_runs_through_faces(faces, &line, (0.85, 1.0), (band, true), unread).unwrap();
        assert!(runs.is_empty(), "no shared run: {runs:?}");
        assert_eq!(
            line_through_both_faces(faces, &line, (0.85, 1.0), band, unread),
            Ok(false)
        );
        let met = faces_meet((&a, fa), (&b, fb), band).unwrap();
        let across = touch_reach_of(&met, (&line, (0.85, 1.0)), band)
            .unwrap()
            .across;
        assert!(
            matches!(across, geom_brep::SharedRun::NoLength),
            "no length of the line: {across:?}"
        );
    }

    /// **A sphere zone between two rims runs to its rim, not to a pole**
    /// ([`geom_brep::FaceRun::of_chart`]; the delta review's Q2 and Q4): a
    /// seamless zone of the unit sphere over z ∈ [−0.5, top], its two
    /// rims each winding the turn, in the coaxial unit wall over
    /// z ∈ [0, 0.3], tangent along the equator. Both sheets hold `top`
    /// north of the circle, and the run is `top`: the zone has a boundary on
    /// both sides and reaches no pole. The cap below the same rim, one
    /// loop, reads the same run, and the door reads the two alike: where
    /// the sagitta, `top²/2`, is in band it refuses (5e-5 at the default
    /// ε), and where it is definite it glues. Against the wall over z ∈ [−0.3, 0] the run is the wall's.
    /// Red where a loop that winds the turn reads its pole: the zone runs
    /// the wall's 0.3 and glues a touch whose sheets part under a band.
    #[test]
    fn a_sphere_zone_between_two_rims_runs_to_its_rim_not_to_a_pole() {
        use crate::test_support_fixtures::sphere_cap;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let circle = unit_equator();
        for top in [5e-5, 1e-3] {
            for (what, (s, fs)) in [
                ("the zone", sphere_zone(-0.5, top, tol)),
                ("the cap", sphere_cap(top, tol)),
            ] {
                let (w, fw) = coaxial_wall(1.0, (-0.5, 0.5), (0.0, 0.3), false);
                let run = far_end(what, run_across((&s, fs), (&w, fw), &circle));
                assert!(
                    (run - top).abs() < 1e-6 + 4.0 * band.zero(),
                    "{what} to {top}: its rim's run, read {run}"
                );
                let door = verify_distinct(&s, fs, &w, fw, DeclarationRead::Moot, band);
                // The sagitta at the rim, top²/2 at κ_rel = 1: in band at
                // the default ε and at 1e-6, definite at 1e-12 and at 1e-3.
                if top.powi(2) / 2.0 < band.escalate() {
                    assert!(
                        refused_in_band(&door, None),
                        "{what} to {top}: the sagitta in band refuses: {}",
                        door_said(&door)
                    );
                } else {
                    assert!(
                        matches!(door, Ok(DistinctGlue::Tangent(_))),
                        "{what} to {top}: a definite sagitta glues: {}",
                        door_said(&door)
                    );
                }
                let (w, fw) = coaxial_wall(1.0, (-0.5, 0.5), (-0.3, 0.0), false);
                let run = far_end(what, run_across((&s, fs), (&w, fw), &circle));
                assert!(
                    (run - 0.3).abs() < 1e-6 + 4.0 * band.zero(),
                    "{what} to {top}, the wall below: {run}"
                );
            }
        }
    }

    /// **A torus patch and its complement each read the side they hold**
    /// ([`geom_brep::FaceRun::of_chart`]; the delta review's Q1): the
    /// torus R = 2, r = 0.5 about z, a patch over u ∈ [−0.5, 0.5] and
    /// v ∈ [0, 0.3] and its complement (the same loop, the other side),
    /// against the coaxial wall of radius 2.5 tangent on the outer equator,
    /// v = 0. The patch holds 0.15 north of the circle and the complement
    /// the tube south of it, and north of it too round the rest of the
    /// turn: against the wall over z ∈ [0, 0.2] the patch runs its 0.15,
    /// and the complement's run north reads from Zero (beside the patch)
    /// to the quarter turn (elsewhere round the circle), so the pair
    /// straddles. Below the circle the patch meets the wall only on it and
    /// the complement runs the wall's 0.2. A patch over
    /// v ∈ [0.1, 0.4] does not reach the circle and runs nowhere beside
    /// it, so the pair meets only on the circle; its complement holds the
    /// circle and runs from 0.05, where the patch stands, to the wall's 0.2.
    /// Red where the face's side is not read off its step on the locus: the
    /// complement reads the patch's run.
    #[test]
    fn a_torus_patch_and_its_complement_each_read_the_side_they_hold() {
        use crate::boxes::tests::{torus_wall, torus_wall_clockwise};
        use geom_core::Vec3;
        let band = Band::linear(Tol::witness()).unwrap();
        let circle = geom::Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(2.5),
            Vec3::unit_x(),
        );
        let face = |complement: bool, vs: (f64, f64)| {
            let make = if complement {
                torus_wall_clockwise
            } else {
                torus_wall
            };
            make(
                Point3::origin(),
                Vec3::unit_z(),
                Vec3::unit_x(),
                2.0,
                0.5,
                (-0.5, 0.5),
                vs,
            )
        };
        let above = coaxial_wall(2.5, (-0.3, 0.3), (0.0, 0.2), false);
        let below = coaxial_wall(2.5, (-0.3, 0.3), (-0.2, 0.0), false);
        let read = |complement, vs, (w, fw): &(Body<f64>, FaceKey)| {
            let (t, ft) = face(complement, vs);
            run_across((&t, ft), (w, *fw), &circle)
        };
        let near = |what: &str, run, want: f64| {
            let run = far_end(what, run);
            assert!(
                (run - want).abs() < 1e-6 + 4.0 * band.zero(),
                "{what}: {want}, read {run}"
            );
        };
        near("the patch above", read(false, (0.0, 0.3), &above), 0.15);
        let complement_above = read(true, (0.0, 0.3), &above);
        assert!(
            matches!(complement_above, geom_brep::SharedRun::Straddles),
            "the complement above: {complement_above:?}"
        );
        assert!(
            locus_only(&read(false, (0.0, 0.3), &below)),
            "the patch below"
        );
        near("the complement below", read(true, (0.0, 0.3), &below), 0.2);
        assert!(
            locus_only(&read(false, (0.1, 0.4), &above)),
            "a patch off the circle runs nowhere beside it"
        );
        match read(true, (0.1, 0.4), &above) {
            geom_brep::SharedRun::Arm(arm) => {
                let (lo, hi) = arm.beside().expect("a definite run");
                assert!(
                    (lo.length() - 0.05).abs() < 1e-6 + 4.0 * band.zero()
                        && (hi.length() - 0.2).abs() < 1e-6 + 4.0 * band.zero(),
                    "the complement of a patch off the circle: from 0.05 to 0.2, read {lo:?} {hi:?}"
                );
            }
            other => panic!("the complement of a patch off the circle: {other:?}"),
        }
    }

    /// **A wall wrapping back to just short of the ruling meets the bore
    /// only on it** ([`geom_brep::FaceRun::of_chart`]; the delta review's
    /// Q5): the unit wall over angles (−(2π − 0.0032), 0), which leaves the
    /// ruling, wraps, and comes back to 0.0032 rad short of it on the other side,
    /// against the bore over (0, 0.3) on that side, δ ten and a hundred
    /// bands, its seam turned 0 and 1 rad; and the mirror pose. The wall
    /// ends on the ruling and holds only the side away from the bore, so
    /// the two meet only on the ruling, at its first exit. Red where the
    /// wall's side next to the ruling reads its far end: a run beside the
    /// bore it does not have there.
    #[test]
    fn a_wall_wrapping_back_to_just_short_of_the_ruling_meets_the_bore_only_on_it() {
        let band = Band::linear(Tol::witness()).unwrap();
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        for bands in [10.0, 100.0] {
            let d = bands * band.escalate();
            let wrap = core::f64::consts::TAU - 3.2e-3;
            for windows in [((-wrap, 0.0), (0.0, 0.3)), ((0.0, wrap), (-0.3, 0.0))] {
                for phi in [0.0, 1.0] {
                    let ((a, fa), (b, fb)) = seamed_bore(d, windows, phi);
                    let run = run_across((&a, fa), (&b, fb), &line);
                    assert!(
                        locus_only(&run),
                        "{bands} bands, {windows:?}, seam at {phi}: only on the ruling: {run:?}"
                    );
                }
            }
        }
    }

    /// **A whole-turn wall runs on across its seam, wherever the seam
    /// stands** ([`geom_brep::FaceRun::of_chart`]; MINOR-3, the delta
    /// review's Q3): the unit wall over a whole turn, (0, 2π), its seam on
    /// the ruling, against the bore over 0.3 rad on one side of the ruling
    /// and then the other, δ a hundred and ten thousand bands, the seam
    /// turned to every phase; and the wall over (−1, 2π − 1), its seam
    /// 1 rad off the ruling, inside the quarter turn, against the bore over
    /// 1.4 rad past it. The seam's two sides are one place of the turn, and
    /// the sheet runs on across it: the run is the bore's, 0.3 and 1.4. Red
    /// where a seam's two sides bound the run: on the ruling, each side
    /// reads a step on the locus, the side the face holds is not decided,
    /// and the run straddles; off it, the run ends at the seam, 1 rad.
    #[test]
    fn a_whole_turn_wall_runs_on_across_its_seam_wherever_the_seam_stands() {
        use core::f64::consts::TAU;
        let band = Band::linear(Tol::witness()).unwrap();
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        for bands in [100.0, 1e4] {
            let d = bands * band.escalate();
            for (wall, bore, want) in [
                ((0.0, TAU), (-1e-3, 0.3), 0.3),
                ((0.0, TAU), (-0.3, 1e-3), 0.3),
                ((-1.0, TAU - 1.0), (-1.4, 1e-3), 1.4),
            ] {
                for phi in [0.0, 1.0, -2.0, core::f64::consts::PI] {
                    let ((a, fa), (b, fb)) = seamed_bore(d, (wall, bore), phi);
                    let what =
                        format!("{bands} bands, wall {wall:?}, bore {bore:?}, seam at {phi}");
                    let run = far_end(&what, run_across((&a, fa), (&b, fb), &line));
                    assert!(
                        (run - want * (1.0 - d)).abs() < 1e-3,
                        "{what}: the bore's run, read {run}"
                    );
                }
            }
        }
    }

    /// **A seam's two uses are named as one edge** (`cover::chart_boundary`,
    /// `geom_brep::ChartStep::edge`): a seamed drum's wall, its seam one
    /// edge both of whose uses bound it, reads a chart boundary holding
    /// exactly one edge named by two steps, standing a turn apart across
    /// the seam. Red where the boundary names no step's edge, and the seam
    /// is matched only on its ends' places.
    #[test]
    fn a_seams_two_uses_are_named_as_one_edge() {
        use core::f64::consts::TAU;
        let band = Band::linear(Tol::witness()).unwrap();
        let body = crate::test_support_fixtures::seamed_drum::<f64>(1.0, 2.0, Tol::witness());
        let wall = body
            .faces
            .keys()
            .find(|&f| {
                body.proven_face(f)
                    .surface()
                    .is_ok_and(|s| s.kind() == geom::SurfaceKind::Cylinder)
            })
            .expect("the wall");
        let boundary = crate::cover::chart_boundary(&body, wall, true, (band.zero(), Vec::new()))
            .expect("the wall's chart boundary");
        let steps: Vec<_> = boundary.loops.iter().flatten().collect();
        let named_twice: Vec<_> = steps
            .iter()
            .filter_map(|s| s.edge)
            .filter(|&e| steps.iter().filter(|t| t.edge == Some(e)).count() == 2)
            .collect();
        assert!(
            steps.iter().all(|s| s.edge.is_some()) && named_twice.len() == 2,
            "one edge, its two uses, named alike: {named_twice:?} of {} steps",
            steps.len()
        );
        let place = |s: &&geom_brep::ChartStep<f64>| 0.5 * (s.across.0 + s.across.1);
        let uses: Vec<f64> = steps
            .iter()
            .filter(|s| s.edge == Some(named_twice[0]))
            .map(place)
            .collect();
        assert!(
            ((uses[0] - uses[1]).abs() - TAU).abs() < 1e-9,
            "its two uses stand a turn apart: {uses:?}"
        );
    }

    /// **The table answers only where both ends of the run agree**
    /// ([`contact_verify`]'s `same_answer`; `[ev]` PR 9384 read as an
    /// enclosure): the near-equal bore at δ a hundred bands, the second
    /// order levered at a run whose enclosure is [0.05, 0.4], a wall
    /// whose far edge leans along the ruling (both sheets 0.01 past it the
    /// other way). The sagitta is in band at
    /// 0.05 and definite at 0.4, so the table refuses that the run
    /// straddles ([`crate::contact::Uncertified::RunStraddles`]). With the far edge
    /// square to the ruling at 0.4 the run is one length and the table
    /// answers. Red where the table reads one end of the run alone.
    #[test]
    fn the_table_answers_only_where_both_ends_of_the_run_agree() {
        use geom_brep::{AlongDomain, ChartBoundary, ChartStep, FaceRun, RunLocus};
        use geom_core::Vec3;
        let band = Band::linear(Tol::witness()).unwrap();
        let d = 100.0 * band.escalate();
        let ((a, fa), (b, fb)) = near_equal_bore(d, ((-0.5, 0.0), (-0.5, 0.0)), 0.0);
        let line = geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        };
        let carrier = geom::Curve3::Line(line);
        let faces = faces_meet((&a, fa), (&b, fb), band).unwrap();
        let whole = touch_reach_of(&faces, (&carrier, (0.2, 0.8)), band)
            .unwrap()
            .whole;
        // A sheet over the ruling, its near edge 0.01 past it toward
        // increasing `u` and its far edge over `far` across it the other
        // way.
        let sheet = |far: (f64, f64), radius: f64| {
            // Each step a straight run, its image's ends its box's along,
            // run forward or backward by the loop.
            let step = |across, along: (f64, f64), forward: bool| ChartStep {
                across,
                along,
                ends: geom_brep::loop_ends(along, forward),
                pieces: Vec::new(),
                edge: None,
            };
            let boundary = ChartBoundary {
                loops: vec![vec![
                    step((-0.5, 0.01), (0.0, 0.0), true),
                    step((0.01, 0.01), (0.0, 1.0), true),
                    step((-0.5, 0.01), (1.0, 1.0), true),
                    step(far, (0.0, 1.0), false),
                ]],
                across_periodic: true,
                along: AlongDomain::Hull,
                along_tol: band.zero(),
                left_is_plus: false,
                locus_runs: Vec::new(),
            };
            FaceRun::of_chart(
                Vec3::new(0.0, radius, 0.0),
                &boundary,
                (0.0, (radius, radius)),
                band,
            )
            .unwrap()
        };
        let (sa, sb) = (
            a.proven_face(fa).surface().unwrap(),
            b.proven_face(fb).surface().unwrap(),
        );
        let (ea, eb) = (
            a.proven_face(fa).sense().same_sense(),
            b.proven_face(fb).sense().same_sense(),
        );
        let table = |far: (f64, f64)| {
            let across = geom_brep::shared_run(
                (sheet(far, 1.0), sheet((-0.5, -0.5), 1.0 - d)),
                &RunLocus::line(line, Vec3::new(1.0, 0.0, 0.0)),
                band,
            );
            let reach = contact_verify::TouchReach {
                whole,
                across,
                sides: None,
            };
            contact_verify::tangent_locus_relation_within(
                sa,
                ea,
                sb,
                eb,
                &carrier,
                (0.2, 0.8),
                Some(reach),
                band,
            )
        };
        let leaning = table((-0.4, -0.05));
        assert!(
            matches!(
                leaning,
                crate::contact::TangentVerdict::NotCertifiable(
                    crate::contact::Uncertified::RunStraddles
                )
            ),
            "a run from 0.05 to 0.4 straddles: {leaning:?}"
        );
        let square = table((-0.4, -0.4));
        assert!(
            !matches!(
                square,
                crate::contact::TangentVerdict::NotCertifiable(
                    crate::contact::Uncertified::RunStraddles
                )
            ),
            "a run of one length answers: {square:?}"
        );
    }

    /// **The interiors read places the line on each face whatever its
    /// carrier** ([`locus_through_both_faces`]): two cylinder sheets
    /// tangent from outside along the ruling `x = 1, y = 0`. Where both
    /// sheets' trims hold that ruling the line runs through both
    /// interiors; where one sheet's trim stops short of it, it does not.
    /// A read of plane faces alone answers `false` for the first.
    #[test]
    fn the_interiors_read_places_a_tangent_line_on_two_curved_faces() {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
        use geom_core::Vec3;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        // `u = π/2` of each frame is the side facing the other cylinder.
        let sheet = |origin: Point3<f64>, u_ref: Vec3<f64>, u: (f64, f64)| {
            let mut body = Body::<f64>::new();
            let frame = CylFrame {
                origin,
                axis: Vec3::unit_z(),
                radius: 1.0,
                u_ref,
            };
            let face = cyl_wall_sheet(&mut body, frame, u, (0.0, 1.0), tol);
            crate::test_support_fixtures::set_sheet_sense(
                &mut body,
                face,
                geom_brep::FaceSense::ALONG,
                tol,
            );
            (body, face)
        };
        let near = (1.0, 2.1);
        let a = sheet(Point3::origin(), -Vec3::unit_y(), near);
        let b_in = sheet(Point3::new(2.0, 0.0, 0.0), Vec3::unit_y(), near);
        let b_short = sheet(Point3::new(2.0, 0.0, 0.0), Vec3::unit_y(), (2.2, 3.0));
        let line = geom::Curve3::line(Point3::new(1.0, 0.0, 0.0), geom_core::UnitVec3::exact_z());
        let kind = geom::SurfaceKind::Cylinder;
        for (what, b, want) in [
            ("both trims hold the ruling", &b_in, true),
            ("B's trim stops short of it", &b_short, false),
        ] {
            let got = locus_through_both_faces(
                [(&a.0, a.1, Operand::A, kind), (&b.0, b.1, Operand::B, kind)],
                &line,
                (0.2, 0.8),
                DeclarationRead::Moot,
                band,
            );
            assert_eq!(got.ok(), Some(want), "{what}");
        }
    }

    /// **A locus off a face's carrier breaks the read's premise**
    /// ([`line_through_both_faces`]): its stations are held on both
    /// faces' carriers, the locus a tangent line of the pair, so a line
    /// fed 0.5 off B's cylinder is a defect, not a reading: the invariant
    /// ([`STATION_OFF_CARRIER`]).
    #[test]
    fn a_tangent_locus_off_a_faces_carrier_is_a_defect() {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
        use geom_core::Vec3;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let sheet = |origin: Point3<f64>, u_ref: Vec3<f64>| {
            let mut body = Body::<f64>::new();
            let frame = CylFrame {
                origin,
                axis: Vec3::unit_z(),
                radius: 1.0,
                u_ref,
            };
            let face = cyl_wall_sheet(&mut body, frame, (1.0, 2.1), (0.0, 1.0), tol);
            crate::test_support_fixtures::set_sheet_sense(
                &mut body,
                face,
                geom_brep::FaceSense::ALONG,
                tol,
            );
            (body, face)
        };
        let a = sheet(Point3::origin(), -Vec3::unit_y());
        let b_apart = sheet(Point3::new(2.5, 0.0, 0.0), Vec3::unit_y());
        let line = geom::Curve3::line(Point3::new(1.0, 0.0, 0.0), geom_core::UnitVec3::exact_z());
        let kind = geom::SurfaceKind::Cylinder;
        let got = locus_through_both_faces(
            [
                (&a.0, a.1, Operand::A, kind),
                (&b_apart.0, b_apart.1, Operand::B, kind),
            ],
            &line,
            (0.2, 0.8),
            DeclarationRead::Moot,
            band,
        );
        assert!(
            matches!(
                got,
                Err(BooleanError::ClassificationInvariant {
                    what: STATION_OFF_CARRIER
                })
            ),
            "the invariant: {got:?}"
        );
    }

    /// **A station off a curved face's carrier reads as the op's
    /// invariant**, in every build: the station's reading
    /// ([`station_place`]) given the door's `OffCarrier`, mapped as the
    /// op maps a face that left the line unread
    /// ([`face_unread_refusal`]), with no held point to check first.
    #[test]
    fn a_station_off_a_curved_carrier_reads_as_the_invariant() {
        let why = station_place(Ok(crate::contain::CurvedPlacement::OffCarrier))
            .expect_err("a station off the carrier is unread");
        assert!(
            matches!(why, FaceUnread::Fault(STATION_OFF_CARRIER)),
            "the premise's fault"
        );
        let refusal = face_unread_refusal(
            why,
            (Operand::B, FaceKey::default(), geom::SurfaceKind::Cylinder),
            DeclarationRead::Moot,
        );
        assert!(
            matches!(
                refusal,
                BooleanError::ClassificationInvariant {
                    what: STATION_OFF_CARRIER
                }
            ),
            "the op's invariant: {refusal:?}"
        );
        assert!(
            matches!(
                face_unread_refusal(
                    FaceUnread::Fault(UNCERTIFIED_BOUNDARY),
                    (Operand::A, FaceKey::default(), geom::SurfaceKind::Plane),
                    DeclarationRead::Moot,
                ),
                BooleanError::ClassificationInvariant {
                    what: UNCERTIFIED_BOUNDARY
                }
            ),
            "an uncertified boundary is the same invariant arm"
        );
    }

    /// **A tangency along a rim gives cover only where it is a global
    /// side** ([`tangency_certifies_side`]). The table is exhaustive over both kinds, so a kind
    /// added to `SurfaceKind` fails here until someone decides its arm.
    #[test]
    fn only_tangencies_that_are_a_global_side_certify_one() {
        use geom::SurfaceKind::{
            self, Approx, Cone, Cylinder, EllipticCylinder, Nurbs, Plane, Sphere, Spheroid,
            Spindle, Torus,
        };
        let all = [
            Plane,
            Cylinder,
            EllipticCylinder,
            Cone,
            Sphere,
            Spheroid,
            Torus,
            Spindle,
            Nurbs,
            Approx,
        ];
        let visit = |k: SurfaceKind| match k {
            Plane | Cylinder | EllipticCylinder | Cone | Sphere | Spheroid | Torus | Spindle
            | Nurbs | Approx => k,
        };
        let admitted: Vec<(SurfaceKind, SurfaceKind)> = all
            .iter()
            .flat_map(|&p| all.iter().map(move |&q| (visit(p), q)))
            .filter(|&(p, q)| tangency_certifies_side(p, q))
            .collect();
        assert_eq!(
            admitted,
            [
                (Plane, Cylinder),
                (Plane, Torus),
                (Cylinder, Plane),
                (Cylinder, Cylinder),
                (Cylinder, Sphere),
                (Sphere, Cylinder),
                (Sphere, Torus),
                (Torus, Plane),
                (Torus, Sphere),
            ]
        );
    }

    /// **Every row of the table, measured rather than argued**: for each
    /// ordered kind pair, a G1 pair of carriers tangent along a curve,
    /// sampled over the whole parent carrier (a plane, cylinder or
    /// cylinder axis over ±4 m) against the partner's implicit residual.
    /// An admitted row must keep to one closed side on every fixture;
    /// each excluded torus row has a fixture reaching both sides. The
    /// fixtures cover every admitted row and every torus exclusion, so
    /// flipping any of them reds here:
    ///
    /// - plane `z = r` on a cylinder along `x`;
    /// - two parallel cylinders, tangent externally and internally;
    /// - a sphere on the axis of a cylinder of its radius;
    /// - a sphere centred on a torus's axis, tangent along its inner
    ///   equator, and the ball-ended elbow: a sphere of the minor radius
    ///   centred on the centre circle, tangent along a meridian;
    /// - the plane `z = r` on a torus;
    /// - excluded: the G1 tube chain, a straight tube leaving a torus's
    ///   end meridian, and the S-bend, two tori sharing a meridian and
    ///   bending opposite ways. Each carrier reaches both sides of the
    ///   other. (A cylinder coaxial with a torus, of radius `R ± r`, is
    ///   tangent along an equator and IS a global side: the row by kinds
    ///   leaves it out, and a junction's own pose covers it, see the
    ///   table's doc.)
    #[test]
    fn the_table_matches_which_carriers_keep_to_one_side() {
        use geom::Surface;
        use geom::SurfaceKind::{self, Cylinder, Plane, Sphere, Torus};
        use geom_core::{Point3, Vec3};
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let p = |a: f64, b: f64, c: f64| Point3::new(a, b, c);
        let (big, r) = (2.0_f64, 0.5_f64);
        let plane = |h: f64| Surface::Plane {
            frame: geom::Frame::new(p(0.0, 0.0, h), z, x),
        };
        let cyl =
            |o: Point3<f64>, axis: Vec3<f64>, radius: f64, u_ref: Vec3<f64>| Surface::Cylinder {
                frame: geom::Frame::new(o, axis, u_ref),
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            };
        let ball = |c: Point3<f64>, radius: f64| Surface::Sphere {
            frame: geom::Frame::new(c, z, x),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let torus = |c: Point3<f64>| Surface::Torus {
            frame: geom::Frame::new(c, z, x),
            ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
        };
        let samples = |s: &Surface<f64>| -> Vec<Point3<f64>> {
            let tau = core::f64::consts::TAU;
            let (us, vs): (Vec<f64>, Vec<f64>) = match s {
                Surface::Plane { .. } => (
                    (0..33).map(|i| -4.0 + f64::from(i) * 0.25).collect(),
                    (0..33).map(|i| -4.0 + f64::from(i) * 0.25).collect(),
                ),
                Surface::Cylinder { .. } => (
                    (0..48).map(|i| f64::from(i) * tau / 48.0).collect(),
                    (0..33).map(|i| -4.0 + f64::from(i) * 0.25).collect(),
                ),
                Surface::Sphere { .. } => (
                    (0..48).map(|i| f64::from(i) * tau / 48.0).collect(),
                    (1..24)
                        .map(|i| {
                            -core::f64::consts::FRAC_PI_2
                                + f64::from(i) * core::f64::consts::PI / 24.0
                        })
                        .collect(),
                ),
                _ => (
                    (0..96).map(|i| f64::from(i) * tau / 96.0).collect(),
                    (0..48).map(|i| f64::from(i) * tau / 48.0).collect(),
                ),
            };
            us.iter()
                .flat_map(|&u| vs.iter().map(move |&v| s.eval(u, v)))
                .collect()
        };
        let one_side = |parent: &Surface<f64>, partner: &Surface<f64>| {
            let rs: Vec<f64> = samples(parent)
                .into_iter()
                .map(|q| geom_brep::implicit_residual(partner, q))
                .collect();
            !(rs.iter().any(|&v| v > 1e-9) && rs.iter().any(|&v| v < -1e-9))
        };
        // The straight tube leaving the torus's end meridian at `+x`
        // (heading `+y`), and the torus bending the other way from it.
        let fixtures: Vec<(&str, Surface<f64>, Surface<f64>)> = vec![
            (
                "plane on a cylinder",
                plane(r),
                cyl(p(0.0, 0.0, 0.0), x, r, y),
            ),
            (
                "cylinders outside",
                cyl(p(0.0, 0.0, 0.0), z, 1.0, x),
                cyl(p(2.0, 0.0, 0.0), z, 1.0, x),
            ),
            (
                "cylinders inside",
                cyl(p(0.0, 0.0, 0.0), z, 1.0, x),
                cyl(p(0.5, 0.0, 0.0), z, 0.5, x),
            ),
            (
                "sphere in a cylinder",
                ball(p(0.0, 0.0, 0.0), r),
                cyl(p(0.0, 0.0, 0.0), z, r, x),
            ),
            (
                "sphere in a torus's hole",
                ball(p(0.0, 0.0, 0.0), big - r),
                torus(p(0.0, 0.0, 0.0)),
            ),
            (
                "the ball-ended elbow",
                ball(p(big, 0.0, 0.0), r),
                torus(p(0.0, 0.0, 0.0)),
            ),
            ("plane on a torus", plane(r), torus(p(0.0, 0.0, 0.0))),
            (
                "the tube chain",
                torus(p(0.0, 0.0, 0.0)),
                cyl(p(big, 0.0, 0.0), y, r, x),
            ),
            (
                "the S-bend",
                torus(p(0.0, 0.0, 0.0)),
                torus(p(2.0 * big, 0.0, 0.0)),
            ),
        ];
        let mut seen = std::collections::BTreeSet::new();
        for (label, s1, s2) in &fixtures {
            for (parent, partner) in [(s1, s2), (s2, s1)] {
                let kinds = (parent.kind(), partner.kind());
                let held = one_side(parent, partner);
                if tangency_certifies_side(kinds.0, kinds.1) {
                    assert!(
                        held,
                        "{label}: {kinds:?} is admitted, yet both sides are reached"
                    );
                } else {
                    assert!(!held, "{label}: {kinds:?} is excluded, yet one side holds");
                }
                seen.insert(kinds);
            }
        }
        let all = [Plane, Cylinder, Sphere, Torus];
        let rows: std::collections::BTreeSet<(SurfaceKind, SurfaceKind)> = all
            .iter()
            .flat_map(|&a| all.iter().map(move |&b| (a, b)))
            .filter(|&(a, b)| tangency_certifies_side(a, b))
            .chain([(Torus, Cylinder), (Cylinder, Torus), (Torus, Torus)])
            .collect();
        assert_eq!(seen, rows, "a fixture for every row and torus exclusion");
    }

    /// The unit brick's top face against the plane `x = at`, through whose
    /// normal its corners on `x = 0` stand `-at` off it and those on `x = 1`
    /// one more: the side, and how many readings stay open.
    fn side_of_the_top(at: f64) -> (Result<CoverSide, BooleanError>, usize) {
        use geom_core::{Point3, Tol, Vec3};
        let unit = (0.0, 1.0);
        let body: crate::Body<f64> =
            crate::test_support_fixtures::brick(unit, unit, unit, Tol::witness());
        let top = body
            .faces()
            .find(|(_, f)| {
                matches!(
                    body.get_surface(f.surface),
                    Ok(geom::Surface::Plane { frame, .. })
                        if frame.origin().z > 0.5 && frame.axis().z.abs() > 0.5
                )
            })
            .map(|(k, _)| k)
            .unwrap();
        let wall = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(at, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
        };
        let log = geom_core::k_stats::Bracket::open();
        let side = read_cover_side(&body, top, &wall, Band::linear(Tol::witness()).unwrap());
        (side, log.finish().escalations.len())
    }

    /// **A corner that decides names the side past one in the band**, and
    /// leaves nothing open: a face with an edge in the band's gap off a plane
    /// and the rest a metre off it, on either side of it, so the corner in the
    /// band is read before the one that decides on one and after it on the
    /// other. One with an edge on the plane reads its side as well. Red where
    /// the first point in the band ends the reading.
    #[test]
    fn a_decided_corner_names_the_side_past_one_in_band() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let gap = (band.zero() + band.escalate()) * 0.5;
        for (at, side) in [
            (-gap, Sign::Positive),
            (1.0 + gap, Sign::Negative),
            (0.0, Sign::Positive),
            (1.0, Sign::Negative),
            (-1.0, Sign::Positive),
        ] {
            let (read, open) = side_of_the_top(at);
            assert_eq!(read.unwrap(), CoverSide::Off(side), "the plane at {at}");
            assert_eq!(open, 0, "the plane at {at}");
        }
    }

    /// **Corners on both sides are a broken certificate**, and loud: a face
    /// that the plane cuts, which no pair that asks is.
    #[test]
    fn corners_decided_on_both_sides_are_a_kernel_fault() {
        let (read, _) = side_of_the_top(0.5);
        assert!(
            matches!(read, Err(BooleanError::ClassificationInvariant { .. })),
            "{read:?}"
        );
    }

    /// What `residuals` answer over a box, and what is left open.
    fn side_over(residuals: &[(f64, f64)]) -> (CoverSide, Vec<geom_core::Indeterminate>) {
        let ends = residuals.iter();
        let ends = ends.map(|&(lo, hi)| geom_core::Interval::from_bounds(lo, hi));
        let log = geom_core::k_stats::Bracket::open();
        let side = side_of_all(ends, Band::linear(geom_core::Tol::witness()).unwrap());
        let open = log.finish().escalations;
        (side.unwrap(), open.iter().map(|e| e.source).collect())
    }

    /// **Where no point decides, the side is open on one that a smaller box may
    /// decide**: a point in the band at every member and one that only the box's
    /// width leaves open, in either order. The one reading left open is the
    /// second's, and it is not final. With the first alone it is final. Red
    /// where the point asked first is the one named.
    #[test]
    fn a_side_no_point_decides_is_open_on_the_one_a_split_may_decide() {
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let gap = (band.zero() + band.escalate()) * 0.5;
        let (banded, wide) = ((gap, gap), (-0.25, 1.0));
        for points in [[banded, wide], [wide, banded]] {
            let (side, open) = side_over(&points);
            assert_eq!(side, CoverSide::Unread);
            assert_eq!(open.len(), 1, "one question: {open:?}");
            assert!(!open[0].terminal_sliver, "a split may decide it");
            assert!(!open[0].in_band(), "{:?}", open[0]);
            let named = format!("{:?}", open[0].margin);
            assert!(named.contains("-0.25"), "the wide one: {named}");
        }
        let (side, open) = side_over(&[banded, banded]);
        assert_eq!(side, CoverSide::Unread);
        assert!(open.len() == 1 && open[0].terminal_sliver, "{open:?}");
    }

    /// **A point that the box leaves open past the other side goes beside one
    /// that decides**, and the certificate is what carries it: a rod and a ball
    /// of one radius known to a thousand ε, about one axis. The rod's wall is
    /// outside the ball at every member. A little past the rim the box's reading
    /// of it reaches past the band inside the ball, and a radius past the rim it
    /// is decided outside. The box answers outside with nothing open, and so does
    /// each member drawn from it, none of whose points reads inside.
    #[test]
    fn a_point_open_past_the_other_side_goes_beside_one_that_decides() {
        fn residuals<T: Decide>(radius: T, near: f64) -> [T; 2] {
            let (origin, axis) = (geom_core::Point3::origin(), geom_core::Vec3::unit_z());
            let ball = geom::Surface::Sphere {
                frame: geom::Frame::new(origin, axis, geom_core::Vec3::unit_x()),
                radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
            };
            [near, 1.0].map(|z| {
                let p = geom_core::Point3::new(radius, T::zero(), T::from_f64(z));
                geom_brep::implicit_residual(&ball, p)
            })
        }
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        // The box's width reads past the band, and the near point stands
        // `near²/2` outside, a hundredth of it.
        let half = 1e3 * band.zero();
        let near = 0.1 * (2.0 * half).sqrt();
        let whole = residuals(
            geom_core::Interval::from_bounds(1.0 - half, 1.0 + half),
            near,
        );
        let ends = whole.map(|r| geom_core::Bounds::ends(r).unwrap());
        let ends = ends.map(|e| (e.lo(), e.hi()));
        assert!(
            ends[0].0 < -band.escalate(),
            "past the band inside: {ends:?}"
        );
        for order in [[0, 1], [1, 0]] {
            let (side, open) = side_over(&order.map(|k| ends[k]));
            assert_eq!(side, CoverSide::Off(Sign::Positive));
            assert!(open.is_empty(), "{open:?}");
        }
        let mut rng = test_utils::fuzz::start("cover-side-members");
        for _ in 0..test_utils::fuzz::scaled(500) {
            let member = residuals(1.0 + half * rng.range(-1.0, 1.0), near);
            assert!(
                member[0] > -band.zero(),
                "{member:?}\n{}",
                test_utils::fuzz::replay()
            );
            let side = side_of_all(member.into_iter(), band).unwrap();
            assert_eq!(side, CoverSide::Off(Sign::Positive), "{member:?}");
        }
    }

    /// **A face with every point in the band has no side read, and the reading
    /// stays open**: the brick's top against a plane the band's gap above it.
    /// One against its own plane has none either, and that is an answer.
    #[test]
    fn a_face_in_band_all_over_leaves_its_side_open() {
        use geom_core::{Point3, Tol, Vec3};
        let band = Band::linear(Tol::witness()).unwrap();
        let unit = (0.0, 1.0);
        let body: crate::Body<f64> =
            crate::test_support_fixtures::brick(unit, unit, unit, Tol::witness());
        let gap = (band.zero() + band.escalate()) * 0.5;
        for (above, open) in [(gap, 1), (0.0, 0)] {
            let level = geom::Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 1.0 + above),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
            };
            let top = body
                .faces()
                .map(|(k, _)| k)
                .find(|&k| {
                    let arcs = crate::rim_wedge::face_boundary_arcs(&body, k);
                    arcs.iter()
                        .all(|(_, c)| c.carrier().eval(c.params().0).z > 0.5)
                })
                .unwrap();
            let log = geom_core::k_stats::Bracket::open();
            let read = read_cover_side(&body, top, &level, band).unwrap();
            assert_eq!(read, CoverSide::Unread, "{above} above it");
            assert_eq!(log.finish().escalations.len(), open, "{above} above it");
        }
    }

    /// **The cover carries its side, and admits an off-carrier point
    /// only there** ([`CoverSide::admits`]): a cover certified Positive
    /// whose end reads Negative keeps its door, as does any off point
    /// under a one-carrier cover or an unread side.
    #[test]
    fn a_cover_admits_an_off_point_only_on_its_certified_side() {
        use CoverSide::{Off, On, Unread};
        for cover in [On, Unread, Off(Sign::Positive), Off(Sign::Negative)] {
            assert!(cover.admits(Sign::Zero), "{cover:?}: a touch");
        }
        assert!(Off(Sign::Positive).admits(Sign::Positive));
        assert!(!Off(Sign::Positive).admits(Sign::Negative));
        assert!(Off(Sign::Negative).admits(Sign::Negative));
        assert!(!Off(Sign::Negative).admits(Sign::Positive));
        for s in [Sign::Positive, Sign::Negative] {
            assert!(!On.admits(s), "one carrier, off it: {s:?}");
            assert!(!Unread.admits(s), "unread, off it: {s:?}");
        }
    }

    /// **The one-sided cover is directed** (C4 states it one way): a
    /// key inserted parent → target answers for that direction only,
    /// and a same-operand pair is never covered.
    #[test]
    fn the_one_sided_cover_is_keyed_parent_to_target() {
        let mut faces: slotmap::SlotMap<FaceKey, ()> = slotmap::SlotMap::with_key();
        let (f, g) = (faces.insert(()), faces.insert(()));
        let mut pairs = GluedPairs::<f64>::default();
        pairs.one_sided.insert(
            (tagged(Operand::A, f), tagged(Operand::B, g)),
            CoverSide::On,
        );
        assert_eq!(
            pairs.cover(Operand::A, f, Operand::B, g),
            Some(CoverSide::On)
        );
        assert_eq!(pairs.cover(Operand::B, g, Operand::A, f), None);
        assert_eq!(pairs.cover(Operand::A, f, Operand::A, g), None);
    }

    /// **[`BooleanOp::ALL`] holds each operation once, and an
    /// operation added to the enum cannot reach a release without
    /// someone reading this row** — the idiom `VerbKind::ALL`
    /// (`crates/verbs/src/verb.rs`) is held to.
    ///
    /// **What is forced**: the match below is exhaustive with no
    /// wildcard, so an operation added to the enum fails this file
    /// until it is visited here. And the no-repeats half is what makes
    /// the count a census rather than a length: with every entry
    /// distinct, a `len` equal to `ops` means `ALL` holds each of them
    /// exactly once.
    ///
    /// **What is NOT forced, measured**: `ops` itself. Every arm names
    /// the same total so that visiting means re-deciding it — but
    /// nothing checks that number against the enum, and the arm an
    /// author adds is the arm they copied. A fourth variant with the
    /// arm `Xor => 3` compiles and passes GREEN with `Xor` absent from
    /// `ALL`. The row forces the visit, not the edit. That is the
    /// idiom's hole and not this row's alone — it is inherited from the
    /// two censuses cited above — so it is filed as
    /// `work/bind/all-census-idiom-forces-the-visit-not-the-update`
    /// rather than patched here in one of three places.
    #[test]
    fn all_is_every_operation() {
        let ops = match BooleanOp::Union {
            BooleanOp::Union => 3,
            BooleanOp::Intersect => 3,
            BooleanOp::Subtract => 3,
        };
        for (i, op) in BooleanOp::ALL.iter().enumerate() {
            assert!(
                !BooleanOp::ALL[..i].contains(op),
                "{op:?} appears twice in BooleanOp::ALL"
            );
        }
        assert_eq!(
            BooleanOp::ALL.len(),
            ops,
            "BooleanOp::ALL has drifted from the declaration — it holds {} operations, the enum has {ops}",
            BooleanOp::ALL.len()
        );
    }

    /// **The glue door reads a carrier datum that is not finite as
    /// poison** and never hands the pair to the tangency lane: two
    /// stacked bricks' caps on `z = 1`, the lower one re-charted parallel
    /// through `z = +∞`.
    #[test]
    fn the_glue_door_keeps_an_infinite_offset_as_poison() {
        let tol = geom_core::Tol::witness();
        let mut a = crate::test_support_fixtures::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let b = crate::test_support_fixtures::brick((0.0, 1.0), (0.0, 1.0), (1.0, 2.0), tol);
        let cap = |body: &Body<f64>, sign: f64| {
            let hits: Vec<FaceKey> = crate::query::all_faces(body)
                .into_iter()
                .filter(|&f| {
                    matches!(crate::face_normal::face_carrier_desc(body, f), Some(CarrierDesc::Plane(geom_brep::PlaneDesc { origin, normal }))
                        if (origin.z - 1.0).abs() < 1e-12 && normal.z * sign > 0.5)
                })
                .collect();
            let [f] = hits[..] else {
                panic!("expected one cap on z = 1, got {hits:?}");
            };
            f
        };
        let (fa, fb) = (cap(&a, 1.0), cap(&b, -1.0));
        let face = a.get_face(fa).unwrap();
        let Ok(geom::Surface::Plane {
            frame: carrier_frame,
        }) = a.get_surface(face.surface).cloned()
        else {
            panic!("the cap is planar");
        };
        let (origin, normal, u_ref) = (
            carrier_frame.origin(),
            carrier_frame.axis(),
            carrier_frame.u_ref(),
        );
        let surface = crate::euler::FaceSurface::New {
            surface: geom::Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(origin.x, origin.y, f64::INFINITY),
                    normal,
                    u_ref,
                ),
            },
            sense: face.sense,
        };
        // Lifts both refusals: a cap whose offset datum is infinite is
        // the row's premise, and no edge certifies against it.
        a.set_face_surface_unvouched_for_tests(fa, surface).unwrap();
        let band = Band::linear(tol).unwrap();
        let none = Glue::none();
        let (ia, ib) = (Indexed::fresh(&a, band), Indexed::fresh(&b, band));
        let door = glue::decided_glue(&ia, &ib, &none, band).expect("the door reads every pair");
        assert!(
            !door.pairs.iter().any(|p| (p.a, p.b) == (fa, fb)),
            "the poisoned pair is glued under no class: {:?}",
            door.pairs
        );
        let read = carrier_pair::carrier_pair_decided(&a, fa, &b, fb, band);
        let Ok(Err(geom_brep::CarrierEqError::Undecided { coincidence, .. })) = read else {
            panic!("the door's reading of the pair is undecided: {read:?}");
        };
        let pair = [(Operand::A, fa), (Operand::B, fb)];
        let poisoned = readable_coincidence(coincidence, pair);
        let Err(BooleanError::PoisonedCarrierDatum { diag, .. }) = &poisoned else {
            panic!("the reading is the poisoned datum: {coincidence:?}");
        };
        assert_eq!(
            diag.predicate,
            geom_brep::PlaneEqRead::Offset.erased(),
            "{diag:?}"
        );
        let text = poisoned
            .expect_err("the poisoned datum")
            .render(geom_brep::recourse::Reading::Build);
        assert_eq!(
            text,
            format!(
                "the coincidence of a face of each operand is measured on a datum that is not \
                 finite, so the faces describe no shape to compare. {}",
                geom_core::KERNEL_OR_FILE_DEFECT_ENDING
            ),
            "a pair across the operands names a face of each"
        );
    }

    /// The non-finite chord arm gives the cause and a recourse that can
    /// WORK, and offers
    /// the coincidence recourse ZERO times — no tolerance lever
    /// reaches an overflowed chord, so naming one would offer
    /// a recourse that cannot work.
    ///
    /// This and the `SplitReduceError` twin are the only direct pins
    /// on the two wrapper arms: there is no end-to-end row that drives
    /// a real `Body` into `sector_shape`'s rung 0, because that needs
    /// an orbit chord past ~1e154 surviving body construction. The
    /// translation itself (`SectorFault::NonFiniteChord` to this arm)
    /// is held by the exhaustive `map_err` in `sectors.rs` and by
    /// nothing else.
    #[test]
    fn non_finite_sector_chord_names_the_cause_and_no_tolerance_recourse() {
        let msg = BooleanError::NonFiniteSectorChord {
            vertex: VertexKey::default(),
            face: FaceKey::default(),
        }
        .render(geom_brep::recourse::Reading::Build);
        assert!(msg.contains("has no finite length"), "{msg}");
        assert!(msg.contains(geom_core::RANGE_RECOURSE), "{msg}");
        assert_eq!(msg.matches(COINCIDENCE_RECOURSE).count(), 0, "{msg}");
        assert!(!msg.contains("zero length"), "{msg}");
        assert_eq!(
            BooleanError::NonFiniteSectorChord {
                vertex: VertexKey::default(),
                face: FaceKey::default(),
            }
            .kind(),
            BooleanErrorKind::NonFiniteSectorChord
        );
    }

    /// **A declared face key that resolves to no face refuses typed,
    /// naming what happened.** The `Tangent` verifier reads two facts
    /// off each declared face — its carrier and its orientation bit —
    /// and takes both from ONE resolution, so a key with no face
    /// behind it cannot reach a material verdict through a sense the
    /// door invented for it. The public entry refuses such a key
    /// earlier still, which is why this row calls the verifier
    /// directly: defence in depth is only depth if the inner layer is
    /// exercised.
    ///
    /// **This is a REGRESSION pin, not an anti-vacuity row**, and the
    /// distinction is worth having in writing: the refusal is not new
    /// — the carrier resolution at this position always refused a
    /// stale key — so nothing here goes red for the fold alone. Two
    /// things together would red it: the one resolution split back
    /// into two, AND a key that resolves to a face whose surface is
    /// missing rather than to no face at all. What it therefore pins
    /// is the `what` string, because that is the half that WAS wrong:
    /// a key with no face behind it used to report the face's surface
    /// as lost, conflating the two findings `validate_declarations`
    /// already distinguishes.
    #[test]
    fn a_declared_face_that_does_not_resolve_refuses_typed() {
        let empty = Body::<f64>::new();
        let read = verify_distinct(
            &empty,
            FaceKey::default(),
            &empty,
            FaceKey::default(),
            DeclarationRead::Moot,
            Band::new(1e-9, 1e-8).unwrap(),
        );
        assert!(
            matches!(
                read,
                Err(TangencyFailure::Refused(BooleanError::InvalidInput {
                    operand: Operand::A,
                    what: "a glued face's key does not resolve",
                }))
            ),
            "a missing declared face is a caller bug, not a classification, and the \
             refusal says which caller bug it is"
        );
    }

    /// One [`BooleanError`] per arm whose payload is keys, spans,
    /// enums and `&'static str` — everything the projection can be
    /// checked on without reaching into another crate's error type.
    /// Arms nesting a foreign refusal (`Euler`, `Join`, `Merge`,
    /// `GraftRecertify`, `CrossingInsertion`, `Pieces`) are absent by
    /// the same rule.
    fn sample_errors() -> Vec<BooleanError> {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let diag = Indeterminate {
            margin: MarginDiag::value(5e-9),
            band,
            predicate: geom_brep::PlaneEqRead::Offset.erased(),
            terminal_sliver: false,
        };
        let face = FaceKey::default();
        let edge = EdgeKey::default();
        vec![
            BooleanError::Band(Band::new(1.0, 1.0).unwrap_err()),
            BooleanError::CurvedBooleanUnsupported {
                operand: Operand::A,
                face,
                kind: geom::SurfaceKind::Cone,
            },
            BooleanError::CurvedSectorSideUnsupported {
                verdict: geom_brep::recourse::Refused::Negative {
                    margin: MarginDiag::value(-1e-3),
                },
            },
            BooleanError::NonFiniteSectorChord {
                vertex: VertexKey::default(),
                face,
            },
            BooleanError::CurvedPierceUnsupported {
                operand: Operand::A,
                face,
                edge,
                band,
                trim: None,
            },
            BooleanError::CrossingNotStored {
                operand: Operand::A,
                face,
                why: geom_brep::curve_face::StoreRefusal::NoFoot,
            },
            BooleanError::JunctionEndUnread {
                operand: Operand::A,
                face,
                edge,
                gap: JunctionEndGap::Window,
            },
            AskedReading::fixture(BooleanDecision::CurveMeeting, diag).at(Operand::A, face, edge),
            BooleanError::CrossingAtConeApex {
                operand: Operand::B,
                face,
                edge,
                band,
            },
            BooleanError::NormalAtConeApex {
                operand: Operand::A,
                face,
                band,
            },
            BooleanError::VertexPairAtConeApex {
                operand: Operand::B,
                face,
            },
            BooleanError::VertexNearConeAxis {
                operand: Operand::A,
                face,
                band,
            },
            BooleanError::ApexSection {
                operand: Operand::A,
                face,
                reading: crate::ApexSectionReading::NoRulingInside,
            },
            BooleanError::NormalAtSplineCrease {
                operand: Operand::B,
                face,
                band,
                reading: Ok(geom_core::MarginDiag::value(0.0)),
            },
            BooleanError::PierceLeverUnread {
                operand: Operand::B,
                face,
                cause: geom_brep::ChartArmRefusal::PatchBound,
            },
            BooleanError::EdgeCarrierUnsupported {
                operand: Operand::B,
                edge,
                face,
                face_of: Operand::B,
                site: EdgeCarrierSite::RingRun,
            },
            BooleanError::EdgeCarrierUnsupported {
                operand: Operand::A,
                edge,
                face,
                face_of: Operand::B,
                site: EdgeCarrierSite::PlanarCrossing,
            },
            BooleanError::SplineCrossingUnsettled {
                operand: Operand::A,
                edge,
                face,
                face_of: Operand::B,
                why: geom_brep::roots::Unsettled::Tangency,
            },
            BooleanError::PointSplitCarrierUnsupported {
                operand: Operand::A,
                edge,
            },
            BooleanError::GermEdgeCarrierUnsupported {
                operand: Operand::B,
                edge,
                closed: false,
            },
            BooleanError::GermEdgeCarrierUnsupported {
                operand: Operand::A,
                edge,
                closed: true,
            },
            BooleanError::ArcLoopContainmentUnsupported {
                operand: Operand::A,
                cause: crate::Uncrossable {
                    r#loop: crate::entity::LoopKey::default(),
                    edge,
                    carrier: crate::UncrossableCarrier::Spiric,
                },
            },
            BooleanError::PointInFaceRefused {
                operand: Operand::B,
                face,
                refusal: ContainError::RayExhausted(crate::entity::LoopKey::default()),
            },
            BooleanError::InsideOutOperand {
                operand: Operand::B,
                errors: vec![ValidationError::NegativeVolume {
                    solid: crate::entity::SolidKey::default(),
                }],
            },
            BooleanError::NonMaximalFaces {
                operand: Operand::A,
                edge,
            },
            BooleanError::CoplanarNeighbours {
                operand: Operand::A,
                faces: [face, face],
                offset: diag,
            },
            BooleanError::escalated_on(BooleanDecision::of_plane_rung(PlaneRung::Parallel), diag),
            BooleanError::TangencyUnsupported,
            BooleanError::RimOverlapArmUnbuilt {
                faces: [
                    (face, geom::SurfaceKind::Cylinder),
                    (face, geom::SurfaceKind::Torus),
                ],
            },
            BooleanError::InvalidInput {
                operand: Operand::A,
                what: "a stale key",
            },
            BooleanError::PairingMismatch {
                a_vertex: VertexKey::default(),
                b_vertex: VertexKey::default(),
            },
            BooleanError::SharedVertexCrossings {
                operand: Operand::B,
                vertex: VertexKey::default(),
                partners: [VertexKey::default(); 2],
                why: SharedStarts::NoneClear,
            },
            BooleanError::PinchRaysInAFace {
                operand: Operand::A,
                face,
            },
            BooleanError::CrossingsAlongAContactLine {
                a_vertex: VertexKey::default(),
                b_vertex: VertexKey::default(),
            },
            BooleanError::LineMaterialUnread {
                a_vertex: VertexKey::default(),
                b_vertex: VertexKey::default(),
                why: LineUnread::Unplaced,
            },
            BooleanError::VertexReadTwice {
                operand: Operand::A,
                vertex: VertexKey::default(),
                reads: [
                    SectorRead::Pierce(face),
                    SectorRead::Pair(VertexKey::default()),
                ],
                in_band: None,
            },
            BooleanError::PartnerAlongFace {
                operand: Operand::A,
                vertex: VertexKey::default(),
                face,
                partner: VertexKey::default(),
                along: AlongFace::Curved,
            },
            BooleanError::TouchesItself {
                operand: Operand::A,
                record: Some(0),
                faces: [face; 2],
            },
            BooleanError::JoinedRestUnread {
                operand: Operand::A,
                faces: [face; 2],
                why: RestUnread::Pair(PairUnread::OutsideInventory),
            },
            BooleanError::ToolSeatUnread {
                record: 0,
                cells: [Cell::Face(face); 2],
            },
            BooleanError::NonManifoldResult {
                a_vertex: VertexKey::default(),
                b_vertices: [VertexKey::default(); 2],
            },
            BooleanError::RunBetweenVertices {
                operand: Operand::A,
                face,
                vertices: [VertexKey::default(); 2],
            },
            BooleanError::ClassificationInvariant {
                what: "an invariant",
            },
            BooleanError::CurvedPairUnsupported {
                op: None,
                site: PairRefusalSite::OperandGate,
                operand: Operand::A,
                face,
                kind: geom::SurfaceKind::Cone,
                other_face: face,
                other_kind: geom::SurfaceKind::Plane,
            },
            BooleanError::CurvedPairUnsupported {
                op: None,
                site: PairRefusalSite::ScrewStand,
                operand: Operand::A,
                face,
                kind: geom::SurfaceKind::Approx,
                other_face: face,
                other_kind: geom::SurfaceKind::Sphere,
            },
            BooleanError::CurvedPairUnsupported {
                op: Some(BooleanOp::Union),
                site: PairRefusalSite::InteriorLoopGuard,
                operand: Operand::A,
                face,
                kind: geom::SurfaceKind::Torus,
                other_face: face,
                other_kind: geom::SurfaceKind::Plane,
            },
            BooleanError::FallbackExtentUnsupported {
                operand: Operand::A,
                face,
                what: "an uncertifiable pose",
            },
            BooleanError::SpheresMeet {
                operand: Operand::A,
                face,
                verdict: geom_brep::recourse::Refused::Negative {
                    margin: MarginDiag::value(-0.5),
                },
            },
            BooleanError::GermFrameUnsupported {
                a_face: face,
                a_kind: geom::SurfaceKind::Cone,
                b_face: face,
                b_kind: geom::SurfaceKind::Torus,
            },
            BooleanError::GermSectionOpenConic {
                a_face: face,
                a_kind: geom::SurfaceKind::Plane,
                b_face: face,
                b_kind: geom::SurfaceKind::Cone,
                conic: geom_brep::OpenConic::Hyperbola,
            },
            BooleanError::NodeUnbuilt {
                a_face: face,
                b_face: face,
                why: NodeWhy::Corner(Operand::A),
            },
            BooleanError::JoinDesync { what: "a lockstep" },
            BooleanError::Carve {
                step: CarveStep::Combine,
                error: crate::carve::NotOneSolid { solids: 2 }.into(),
            },
            BooleanError::SplitLineage(crate::SplitLineageCycle {
                edge: EdgeKey::default(),
            }),
            BooleanError::LineageRow {
                rows: crate::lineage::LineageRows::Substitutions,
                defect: crate::lineage::RowDefect::NamesRetired,
                key: Cell::Face(face),
            },
            BooleanError::EdgeUndescribed {
                edge: EdgeKey::default(),
                failure: crate::merge_faces::EdgeDescribeFailure::NotWalkable,
                cause: None,
                fitted: false,
            },
            BooleanError::MixedSeam {
                edge: EdgeKey::default(),
                stations: Some(geom_brep::MixedStations::Class {
                    transverse: 3,
                    smooth: 4,
                }),
            },
            BooleanError::MixedSeam {
                edge: EdgeKey::default(),
                stations: None,
            },
            BooleanError::MixedSeam {
                edge: EdgeKey::default(),
                stations: Some(geom_brep::MixedStations::Contrary { crossing: true }),
            },
            BooleanError::SeamKindUnbuilt {
                kind: geom::SurfaceKind::Spheroid,
            },
            BooleanError::SeamUnspanned {
                diag: Indeterminate {
                    margin: geom_core::MarginDiag::value(-0.5),
                    band: Band::new(1e-9, 1e-8).unwrap(),
                    predicate: geom_brep::WedgeChartRead::Span.erased(),
                    terminal_sliver: false,
                },
                spent: None,
            },
            mixed_seam(geom_brep::MixedStations::Contrary { crossing: true }),
            BooleanError::TornComponent {
                operand: Operand::A,
                shell: ShellKey::default(),
            },
            BooleanError::ShellWitnessExhausted {
                operand: Operand::B,
                shell: ShellKey::default(),
                on_boundary: 20,
                in_band: 6,
                first_in_band: None,
            },
            BooleanError::CoincidentShell {
                operand: Operand::A,
                shell: ShellKey::default(),
                orientation: ShellOrientation::Unpaired { face },
            },
            BooleanError::Containment(crate::solid_contain::PointInSolidError::RayExhausted),
            BooleanError::SeamOrientation {
                a_face: face,
                b_face: face,
            },
            BooleanError::ZipCorrespondence { what: "a record" },
            BooleanError::ResultInvalid {
                findings: crate::NotFinished::new(vec![ValidationError::NegativeVolume {
                    solid: crate::entity::SolidKey::default(),
                }]),
            },
            BooleanError::UnrepresentableResult,
            BooleanError::Revert {
                operand: Operand::B,
                source: crate::revert::RevertError::CoincidentEdges {
                    edges: [edge, edge],
                    from: "(0.0, 1.0, 2.0)".to_owned(),
                    to: "(3.0, 4.0, 5.0)".to_owned(),
                },
            },
            BooleanError::Revert {
                operand: Operand::B,
                source: crate::revert::RevertError::CoincidentArcs {
                    edges: [edge, edge],
                    at: "(0.0, 1.0, 2.0)".to_owned(),
                },
            },
            BooleanError::LineWedges {
                fault: LineWedgeFault::Overlap {
                    edges: [edge, edge],
                },
                from: "(0.0, 1.0, 2.0)".to_owned(),
                to: "(3.0, 4.0, 5.0)".to_owned(),
            },
        ]
        .into_iter()
        .chain(
            crate::census::WEDGE_UNREAD.map(|why| BooleanError::LineWedges {
                fault: LineWedgeFault::Unread { edge, why },
                from: "(0.0, 1.0, 2.0)".to_owned(),
                to: "(3.0, 4.0, 5.0)".to_owned(),
            }),
        )
        .collect()
    }

    /// **The phantom direction, closed by the compiler; the pairing
    /// direction, closed by construction.**
    ///
    /// [`BooleanError::kind`] is exhaustive over the ERROR, so an arm
    /// added there reds this crate. `label` below is exhaustive over
    /// the KIND, so a variant added to [`BooleanErrorKind`] alone reds
    /// HERE, by name, in the crate that owns both — rather than in
    /// whatever downstream crate next maps the enum, of which there are
    /// currently none. `path_error_tag`
    /// (`crates/pncad-py/src/tags.rs`) and the `VerbKind::ALL` census
    /// (`crates/verbs/src/verb.rs`) are the in-tree precedents for
    /// guarding a hand-written mirror with a compile-time visit.
    ///
    /// Neither exhaustiveness objects to an arm PROJECTED to the wrong
    /// kind, which type-checks. That is what the errors below are for:
    /// each is built, projected, and its kind's name compared with the
    /// variant name `Debug` prints for the error itself, so a
    /// mis-projected arm and a mis-labelled arm both fail here with no
    /// expected value written down twice.
    ///
    /// **The errors are spot checks, not a census.** They cover the
    /// arms whose payloads are keys, spans and `&'static str`; an arm
    /// whose payload is another module's or crate's typed refusal is
    /// not built here, so a mis-projection confined to one of those is
    /// not caught. Nothing reds when an arm is missing from this list —
    /// this row accuses no author of anything it has not measured.
    #[test]
    fn each_kind_has_an_arm_and_each_built_arm_projects_to_its_own_kind() {
        fn label(kind: BooleanErrorKind) -> &'static str {
            match kind {
                BooleanErrorKind::Band => "Band",
                BooleanErrorKind::CurvedBooleanUnsupported => "CurvedBooleanUnsupported",
                BooleanErrorKind::CurvedSectorSideUnsupported => "CurvedSectorSideUnsupported",
                BooleanErrorKind::CurvedPierceUnsupported => "CurvedPierceUnsupported",
                BooleanErrorKind::CrossingNotStored => "CrossingNotStored",
                BooleanErrorKind::JunctionEndUnread => "JunctionEndUnread",
                BooleanErrorKind::CurvedPierceEscalated => "CurvedPierceEscalated",
                BooleanErrorKind::CrossingAtConeApex => "CrossingAtConeApex",
                BooleanErrorKind::NormalAtConeApex => "NormalAtConeApex",
                BooleanErrorKind::VertexPairAtConeApex => "VertexPairAtConeApex",
                BooleanErrorKind::VertexNearConeAxis => "VertexNearConeAxis",
                BooleanErrorKind::ApexSection => "ApexSection",
                BooleanErrorKind::NormalAtSplineCrease => "NormalAtSplineCrease",
                BooleanErrorKind::PierceLeverUnread => "PierceLeverUnread",
                BooleanErrorKind::EdgeCarrierUnsupported => "EdgeCarrierUnsupported",
                BooleanErrorKind::SplineCrossingUnsettled => "SplineCrossingUnsettled",
                BooleanErrorKind::PointSplitCarrierUnsupported => "PointSplitCarrierUnsupported",
                BooleanErrorKind::GermEdgeCarrierUnsupported => "GermEdgeCarrierUnsupported",
                BooleanErrorKind::ArcLoopContainmentUnsupported => "ArcLoopContainmentUnsupported",
                BooleanErrorKind::PointInFaceRefused => "PointInFaceRefused",
                BooleanErrorKind::InsideOutOperand => "InsideOutOperand",
                BooleanErrorKind::NonMaximalFaces => "NonMaximalFaces",
                BooleanErrorKind::CoplanarNeighbours => "CoplanarNeighbours",
                BooleanErrorKind::NonFiniteSectorChord => "NonFiniteSectorChord",
                BooleanErrorKind::UnderflowedSectorChord => "UnderflowedSectorChord",
                BooleanErrorKind::Escalated => "Escalated",
                BooleanErrorKind::PoisonedCarrierDatum => "PoisonedCarrierDatum",
                BooleanErrorKind::TangencyUnsupported => "TangencyUnsupported",
                BooleanErrorKind::RimCuspArmUnbuilt => "RimCuspArmUnbuilt",
                BooleanErrorKind::RimOverlapArmUnbuilt => "RimOverlapArmUnbuilt",
                BooleanErrorKind::HeldPierceUnbuilt => "HeldPierceUnbuilt",
                BooleanErrorKind::InvalidInput => "InvalidInput",
                BooleanErrorKind::PairingMismatch => "PairingMismatch",
                BooleanErrorKind::SharedVertexCrossings => "SharedVertexCrossings",
                BooleanErrorKind::PinchRaysInAFace => "PinchRaysInAFace",
                BooleanErrorKind::CrossingsAlongAContactLine => "CrossingsAlongAContactLine",
                BooleanErrorKind::LineMaterialUnread => "LineMaterialUnread",
                BooleanErrorKind::VertexReadTwice => "VertexReadTwice",
                BooleanErrorKind::PartnerAlongFace => "PartnerAlongFace",
                BooleanErrorKind::TouchesItself => "TouchesItself",
                BooleanErrorKind::SolidsOverlap => "SolidsOverlap",
                BooleanErrorKind::JoinedTouchUnsettled => "JoinedTouchUnsettled",
                BooleanErrorKind::JoinedRestUnread => "JoinedRestUnread",
                BooleanErrorKind::ToolSeatUnread => "ToolSeatUnread",
                BooleanErrorKind::ToolFuseRefused => "ToolFuseRefused",
                BooleanErrorKind::NonManifoldResult => "NonManifoldResult",
                BooleanErrorKind::RunBetweenVertices => "RunBetweenVertices",
                BooleanErrorKind::ClassificationInvariant => "ClassificationInvariant",
                BooleanErrorKind::CrossingInsertion => "CrossingInsertion",
                BooleanErrorKind::CurvedPairUnsupported => "CurvedPairUnsupported",
                BooleanErrorKind::FallbackExtentUnsupported => "FallbackExtentUnsupported",
                BooleanErrorKind::SpheresMeet => "SpheresMeet",
                BooleanErrorKind::GermFrameUnsupported => "GermFrameUnsupported",
                BooleanErrorKind::GermSectionUnbuilt => "GermSectionUnbuilt",
                BooleanErrorKind::GermSectionOpenConic => "GermSectionOpenConic",
                BooleanErrorKind::NodeUnbuilt => "NodeUnbuilt",
                BooleanErrorKind::Euler => "Euler",
                BooleanErrorKind::Join => "Join",
                BooleanErrorKind::JoinUndecided => "JoinUndecided",
                BooleanErrorKind::JoinPartnersTied => "JoinPartnersTied",
                BooleanErrorKind::JoinPairsTied => "JoinPairsTied",
                BooleanErrorKind::JoinCarrierUnsupported => "JoinCarrierUnsupported",
                BooleanErrorKind::CarryRefused => "CarryRefused",
                BooleanErrorKind::OneRecordUncertified => "OneRecordUncertified",
                BooleanErrorKind::ClassUnheld => "ClassUnheld",
                BooleanErrorKind::JoinDesync => "JoinDesync",
                BooleanErrorKind::Carve => "Carve",
                BooleanErrorKind::LineageRow => "LineageRow",
                BooleanErrorKind::SplitLineage => "SplitLineage",
                BooleanErrorKind::EdgeUndescribed => "EdgeUndescribed",
                BooleanErrorKind::MixedSeam => "MixedSeam",
                BooleanErrorKind::SeamUnspanned => "SeamUnspanned",
                BooleanErrorKind::SeamKindUnbuilt => "SeamKindUnbuilt",
                BooleanErrorKind::TornComponent => "TornComponent",
                BooleanErrorKind::ShellWitnessExhausted => "ShellWitnessExhausted",
                BooleanErrorKind::CoincidentShell => "CoincidentShell",
                BooleanErrorKind::Containment => "Containment",
                BooleanErrorKind::SeamOrientation => "SeamOrientation",
                BooleanErrorKind::ZipCorrespondence => "ZipCorrespondence",
                BooleanErrorKind::Merge => "Merge",
                BooleanErrorKind::ResultInvalid => "ResultInvalid",
                BooleanErrorKind::UnrepresentableResult => "UnrepresentableResult",
                BooleanErrorKind::GraftRecertify => "GraftRecertify",
                BooleanErrorKind::KnownRowUncertified => "KnownRowUncertified",
                BooleanErrorKind::Pieces => "Pieces",
                BooleanErrorKind::Revert => "Revert",
                BooleanErrorKind::EdgeInFace => "EdgeInFace",
                BooleanErrorKind::SlitLineCrossed => "SlitLineCrossed",
                BooleanErrorKind::SlitFaceGlued => "SlitFaceGlued",
                BooleanErrorKind::CurvedFaceClosesAcrossSlit => "CurvedFaceClosesAcrossSlit",
                BooleanErrorKind::RecordedEdgeUngluedFace => "RecordedEdgeUngluedFace",
                BooleanErrorKind::CutOutlineUndecided => "CutOutlineUndecided",
                BooleanErrorKind::SlitFaceClosesMidSlit => "SlitFaceClosesMidSlit",
                BooleanErrorKind::LineWedges => "LineWedges",
            }
        }
        /// The variant name `Debug` opens with.
        fn variant_of(err: &BooleanError) -> String {
            format!("{err:?}")
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect()
        }
        for err in sample_errors() {
            assert_eq!(
                label(err.kind()),
                variant_of(&err),
                "kind() projects each arm to its own kind, and label names it"
            );
        }
    }

    /// **A rim piece a face's containment door left unread on no margin
    /// refuses as that face's** ([`rim_unread`]), as the tangent line's
    /// own placement refuses it: the door's refusal carried whole on the
    /// face and operand the departures named, or a curved trim the chart
    /// door does not read as the face's unsupported kind, never as the
    /// rim's coincidence.
    #[test]
    fn a_rim_piece_left_unread_refuses_as_its_faces() {
        let key = |n: u64| FaceKey::from(slotmap::KeyData::from_ffi((1 << 32) | n));
        let (fa, fb) = (key(1), key(2));
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let torus = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            ring: geom::RingTorus::fixture(2.0, 1.0, geom_core::Tol::witness()),
        };
        let faces = [(Operand::A, fa, &sphere), (Operand::B, fb, &torus)];
        let refused = |unread| match rim_unread(unread, DeclarationRead::Moot, faces) {
            TangencyFailure::Refused(e) => e,
            _ => panic!("a rim piece left unread is refused"),
        };
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let why = crate::validate::decide(
            crate::RimWedgeRead::CoverPlace,
            Margin::of(f64::midpoint(band.zero(), band.escalate())),
            band,
        )
        .expect_err("a margin inside the band");
        assert_eq!(
            refused(why.into()).escalated(),
            Some((
                BooleanDecision::Coincidence(Coincide::Rim, DeclarationRead::Moot),
                why.erased()
            )),
            "a reading of the rim's own in band"
        );
        let door = refused(crate::rim_wedge::RimUnread::Unplaced {
            side: geom_brep::PairSide::Second,
            why: crate::rim_wedge::Unplaced::Door(ContainError::RayExhausted(
                crate::entity::LoopKey::default(),
            )),
        });
        assert!(
            matches!(
                door,
                BooleanError::PointInFaceRefused {
                    operand: Operand::B,
                    face,
                    refusal: ContainError::RayExhausted(_),
                } if face == fb
            ),
            "the door's refusal on the B face: {door:?}"
        );
        let trim = refused(crate::rim_wedge::RimUnread::Unplaced {
            side: geom_brep::PairSide::First,
            why: crate::rim_wedge::Unplaced::Trim,
        });
        assert!(
            matches!(
                trim,
                BooleanError::CurvedBooleanUnsupported {
                    operand: Operand::A,
                    face,
                    kind: geom::SurfaceKind::Sphere,
                } if face == fa
            ),
            "the A face's unread trim: {trim:?}"
        );
    }

    /// A seam of the result whose readings disagree as `stations`.
    fn mixed_seam(stations: geom_brep::MixedStations) -> BooleanError {
        BooleanError::MixedSeam {
            edge: EdgeKey::default(),
            stations: Some(stations),
        }
    }

    /// **A seam whose disagreement no edit is known to reach ends as a
    /// kernel defect, with no recourse; a first-order one keeps the move
    /// of the operands** ([`geom_brep::MixedStations::ending`]). The
    /// contact reader against the stations
    /// ([`geom_brep::MixedStations::Contrary`], whose real path the
    /// describe pass's row `a_seam_off_its_carrier_aborts_as_two_readings_that_disagree`
    /// reads), and a pairing or an end that differs along a tangency, a
    /// material verdict tier 3 and the blend refuse with no recourse too,
    /// each say nothing undecided and offer no move. A class or a sign
    /// that differs ends with the seam's lever. Red where the Boolean
    /// offers its move for a disagreement no move settles, or withholds
    /// it from one a move does.
    #[test]
    fn a_seam_ends_by_whether_a_move_settles_its_disagreement() {
        use geom_brep::MixedStations;
        for stations in [
            MixedStations::Contrary { crossing: true },
            MixedStations::Contrary { crossing: false },
            MixedStations::Pairing {
                aligned: 1,
                opposed: 2,
            },
            MixedStations::End { cusp: 1, slit: 2 },
        ] {
            let error = mixed_seam(stations);
            let message = error.render(geom_brep::recourse::Reading::Build);
            assert!(message.ends_with(KERNEL_DEFECT_ENDING), "{message}");
            for word in ["undecided", "invalid", "could not be read", "Recourse"] {
                assert!(!message.contains(word), "{word}: {message}");
            }
        }
        for stations in [
            MixedStations::Class {
                transverse: 1,
                smooth: 2,
            },
            MixedStations::Sign {
                convex: 1,
                concave: 2,
            },
        ] {
            let message = mixed_seam(stations).render(geom_brep::recourse::Reading::Build);
            assert!(
                message.ends_with(&format!("Recourse: {}", refusal_routes::SEAM_WEDGE.lever)),
                "{message}"
            );
        }
    }

    /// A message string broken across source lines keeps its line
    /// continuation: no sample renders a run of spaces.
    #[test]
    fn no_sample_message_renders_a_run_of_spaces() {
        for err in sample_errors() {
            let message = err.render(geom_brep::recourse::Reading::Build);
            assert!(!message.contains("  "), "{message:?}");
        }
    }
}

/// **The result's finish refuses as the census's escalation through the
/// one reading** ([`crate::NotFinished::census_escalation`]).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod result_refused_rows {
    use super::{BooleanDecision, BooleanError};
    use crate::validate::{CensusSubject, CensusUnsupportedCause, ValidationError};
    use crate::{CensusDecision, NotFinished};

    /// Red where the Boolean's finish folds an in-band reading into
    /// [`BooleanError::ResultInvalid`], drops its decision or margin, or
    /// takes it over a fault beside it.
    #[test]
    fn a_finish_read_in_band_refuses_as_the_census_decision() {
        let diag = geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(3e-9),
            band: geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        };
        let faces = ValidationError::CensusUnsupported {
            subject: CensusSubject::FacePair(Default::default(), Default::default()),
            cause: CensusUnsupportedCause::ContactLane(crate::contact::ContactRefusal::Escalated {
                diag,
            }),
        };
        let refused = BooleanError::result_refused(NotFinished::for_tests(vec![faces.clone()]));
        assert!(
            matches!(
                refused,
                BooleanError::Escalated(d) if matches!(d.decision(), BooleanDecision::Census(CensusDecision::FacesTouch)) && d.reading() == diag
            ),
            "in band alone: the escalation: {refused:?}"
        );
        let fault = ValidationError::NegativeVolume {
            solid: Default::default(),
        };
        let refused = BooleanError::result_refused(NotFinished::for_tests(vec![faces, fault]));
        assert!(
            matches!(refused, BooleanError::ResultInvalid { ref findings } if findings.len() == 2),
            "a fault beside it: every finding: {refused:?}"
        );
    }
}
