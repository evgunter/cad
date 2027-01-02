//! The public boolean set operations (M3 PR 5): [`union`],
//! [`intersect`], [`subtract`] — functional (operands untouched),
//! composing reduce → classify (PR 4) → join → `setopfinish` → the
//! combine door → seam zip → the `merge_coplanar_faces` output stage
//! (F7) → the edge join (maximal edges) → the records' carriage → tier
//! gates. Every stage's refusal passes through typed as a
//! [`BooleanError`] variant.
//!
//! # Results (F8)
//!
//! ∅ is a typed SUCCESS ([`BooleanResult::Empty`]) — GQ2's per-node
//! result DAG wants a value, not an error. Real results carry a
//! [`BooleanResultKind`]:
//!
//! - [`Seamed`](BooleanResultKind::Seamed): boundaries intersected;
//!   the seam was zipped. Or they meet along coincident edges alone, whose
//!   sheets the material pairs across the operands ([`super::sheets`]).
//! - [`OperandA`](BooleanResultKind::OperandA) /
//!   [`OperandB`](BooleanResultKind::OperandB): one operand's material
//!   is the whole answer (disjoint ∖, nested ∩, …).
//! - [`Assembly`](BooleanResultKind::Assembly): components of both
//!   operands without a seam, each piece a solid — the disjoint union
//!   (∪ of separated bodies), including assemblies touching at vertex,
//!   edge and face contacts (the carried
//!   [`ContactRecords`] say where; genuinely 3′, certified by PR 6's
//!   validator), a tangent line through two faces' interiors among them.
//! - [`Voided`](BooleanResultKind::Voided): **legitimate voids** —
//!   A∖B with B strictly inside A yields the outer shell plus the
//!   reverted inner shell, a tier-2-legal multi-shell body. The
//!   insertion itself is [`crate::voids::insert_void`] — the shared
//!   void-insertion door every cavity is born through (this fallback,
//!   the holed full revolve, and `shell`'s sealed hollow), with this
//!   fallback's probe verdicts as the door's containment evidence. A
//!   hollow B's cavities land as pieces inside the void B leaves.
//!
//! **Bodies in, bodies out** (`docs/DESIGN.md`, "A solid is one piece
//! of material"). An operand may hold any number of solids: the
//! pipeline works on a clone of each with every shell under one solid
//! ([`Body::merge_all_solids`]), since it classifies, keeps and grafts
//! shells, and places a point in an operand solid by solid
//! ([`crate::BodyMaterial`]); every result leaves [`boolean_op_with`] sorted
//! into pieces ([`crate::pieces`]) — one `Outer` per solid, each `Void`
//! under the piece whose material surrounds it.
//!
//! When operand boundaries do not intersect, classification falls back
//! to per-shell containment against the pristine other operand: the
//! uncut-shell witness ([`super::shell_witness`]) probes the shell's
//! points with [`crate::solid_contain::point_in_solid`] (F8's ray design
//! promoted to 3-D) until one lies off the other boundary.
//!
//! # The merge output stage (F7)
//!
//! The seam zip manufactures coplanar same-surface-key face pairs by
//! construction (a cut face's fragments), so each op runs the merge
//! (`Body::merge_coplanar_faces_unjoined`, through [`finish_output`]) as
//! a documented final stage — part of the
//! op's contract, not hidden healing (the recipe records ONE boolean
//! node). The mergeable pairs are structural/declared by construction;
//! cross-operand *numeric* coplanarity is honestly left unmerged (the
//! coincidence ladder has no numeric rung).
//!
//! After the merge and its re-description, every output stage (the
//! seamed path, the graft and single-operand fallbacks, all through
//! [`finish_output`]) runs the edge join
//! ([`super::join_stage`]): every joinable vertex is joined
//! away, so every result has maximal edges (`docs/DESIGN.md`, the
//! merge stage). Each join writes its substitution rows into the
//! op's descendant map before the records are carried.
//!
//! # Carried contacts
//!
//! Result bodies carry the contact records, discovered and carried, in
//! result keys, through one substitution door ([`carry`]): B-side keys
//! cross by the combine door's graft map, and a record whose cell an op
//! replaced names the replacement: a zip's survivor, the merge's kept
//! face, the edge a join made, or the chord the join minted along an
//! edge it then dropped. A record leaves only where its cell left the
//! result with no such row (a contact between A and B is only
//! meaningful in a result holding both sides), or where its two cells
//! became one or incident, which is structure ([`record`]).
//!
//! # Known limitations (PR 5.5 — the honest envelope)
//!
//! The seam lane's WORKING envelope (all exact-oracle-verified):
//! transversal boundary crossings; single-ring pockets/bosses on ALL
//! six face orientations (PR 5's R1 closed); double-ring single-face
//! seams (through-pillar tunnel, inset-leg union); multi-collinear-
//! site seams (R2) and crossing-polygon disconnections (R3),
//! including mixed collinear+transversal channel cuts (the PR 5.5
//! review's E-2, closed by the degenerate-segment fix in
//! `ray_walk::on_segment_margin`); interior-rest flush contacts (pillar standing on
//! a face); and the Fig 15.1 coplanar-overlap ∩ (seam partly on
//! shared cap planes) — the `join` module's derived sense/role
//! discipline is the consistency theorem behind all of them.
//!
//! Still refusing — typed, deterministic, operands untouched; never a
//! silent wrong body:
//!
//! - **Boundary-on-boundary seams**: declared unions of pure REST
//!   contacts (the full-overlap stacked union, corner-flush rests, the
//!   mated cross-lap, a shaft in a bore, a plate on a rounded plate)
//!   build through the join, which discards each contact side whole
//!   and fuses along the seam. What still refuses, typed: undeclared
//!   mates (the coincidence door, ladder rung (b)), and the join's own
//!   refusals. The ∩ and ∖ of a
//!   pure REST contact leave no null pair, so they take the
//!   no-crossings fallback, which keeps or drops whole shells; its
//!   certificates answer a verified `Rest` pair as a touch
//!   ([`Exempt::Rest`]), and a settled one-carrier pair between two
//!   shells that lie on each other by their `On` verdict, or that read
//!   sides ([`OnDeferred::answered`] states the rule).

use crate::boolean::ops::interior_cuts::InteriorCutRead;
use geom_core::decision::Escalation;
use geom_core::k_stats::{
    CandidateRead, SearchSite, mark_search, read_candidate, screen_candidate,
};
use geom_core::{Band, Bounds, Decide, Margin, Point3, Real, Sign, Tol, Vec3};

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use super::SphereQuestion;
use super::finish::setopfinish;
use super::holdings::Holdings;
use super::join::{UncutLoops, bool_connect};
use super::join_stage::join_stage;
use super::reduce::PendingRow;
use super::refusal_routes::AskedReading;
use super::section_cert::Refusal as SectionRefusal;
use super::section_cert::Sheet;
use super::shell_witness::{
    Settled, ShellVerdict, check_mutual, debug_assert_contacts_undecisive, kept_shells,
    shell_verdict,
};
use super::zip::{Fusions, Seam, SeamCorrespondence, zip_seam, zip_split};
use crate::face_boxes::Indexed;
use crate::graft::{GraftMap, graft_solids_disjoint};
use crate::separating::PairHolds;
use crate::voids;

pub(super) mod interior_cuts;
use super::{BooleanDecision, WedgeFault, WedgeRun};
use super::{
    BooleanError, BooleanInputs, BooleanOp, BooleanReduction, Cell, Glue, GlueVerdict, Operand,
    OperandRecords, ReductionContacts, SweepStrategy,
};
use crate::body::Body;
use crate::boxes;
use crate::carve::{carve, single_solid};
use crate::census::Restated;
use crate::chart_region::RegionLaneOf;
use crate::coincidence::{Backing, Cited, Cites};
use crate::contain::{ContainError, FaceContainment, contfp};
#[cfg(test)]
use crate::describe::{SeamReading, SeamRefusal, must_carry_reading, of_attachment};
use crate::describe::{boundary_edges, describe_edges};
use crate::entity::{EdgeKey, EntityId, FaceKey, LoopBoundary, ShellKey, VertexKey};
use crate::geometry::{PointKey, SurfaceKey};
use crate::live::{BoundaryMember, proven};
use crate::merge_faces::DescribeRefusal;
use crate::props::AtRestPolicy;
use crate::solid_contain::SolidContainment;
use crate::validate::decide;
use crate::{Contact, ContactRecords};
use geom_brep::recourse::Refused;
use geom_core::NonzeroSign;

geom_core::decisions! {
    /// What the operation reads of whole faces and records.
    pub enum BooleanOpsRead {
        /// A ball stands off a plane.
        SphereExtentGap,
        /// Two records' points are one.
        SharedRecordPoints,
        /// Which side of a crossing the pole is on.
        SphereCutHitPole,
        /// A crossing is at a vertex.
        SphereCutVertex,
        /// Two spheres are apart.
        SphereSphereGap,
        /// One sphere is inside the other.
        SphereSphereNested,
        /// The cut's low end has a direction from the centre.
        SphereCutArcSeam,
        /// Which of two crossings is above the other.
        SphereCutOrder,
        /// A point is at the pole.
        SphereCutPole,
        /// Two minted vertices are at one point.
        CarriedMintedMeeting,
        /// A point is at a vertex of the other body, or two pierces of
        /// one face are at one point.
        OneVertex,
    }
}

/// Each reading asks one question: how a ball stands to a plane or to
/// another ball, whether two vertices are one, or where the cut a sphere
/// is given runs.
impl super::refusal_routes::OneQuestion for BooleanOpsRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::SphereExtentGap => BooleanDecision::Sphere(SphereQuestion::AgainstPlane),
            Self::SphereSphereGap => BooleanDecision::Sphere(SphereQuestion::Apart),
            Self::SphereSphereNested => BooleanDecision::Sphere(SphereQuestion::Nested),
            Self::SharedRecordPoints | Self::CarriedMintedMeeting | Self::OneVertex => {
                BooleanDecision::VertexOnVertex
            }
            Self::SphereCutHitPole
            | Self::SphereCutVertex
            | Self::SphereCutArcSeam
            | Self::SphereCutOrder
            | Self::SphereCutPole => BooleanDecision::Sphere(SphereQuestion::CutIn),
        }
    }
}

/// How a boolean result body came to be (module docs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BooleanResultKind {
    /// The result holds an edge between a face of each operand: a seam that
    /// was joined and zipped, or coincident edges whose sheets the material
    /// pairs across the operands.
    Seamed,
    /// The result is operand A's material.
    OperandA,
    /// The result is operand B's material.
    OperandB,
    /// A multi-shell combination of components from both operands
    /// without a seam (disjoint, or touching, each touch a contact
    /// record).
    Assembly,
    /// A∖B with B inside A: outer shell + reverted inner void shell.
    Voided,
}

/// A real (non-empty) boolean result.
///
/// # Validity-class carriage (D2 — the F1 contract)
///
/// The validity class rides the finished type, never a mutable field on
/// [`Body`]: `body` is the scalar's finished body
/// ([`AtRestPolicy::Finished`]), which the door's finish made of these
/// bits ([`AtRestPolicy::finish`]) and which holds the result's contact
/// records ([`Self::contacts`]): at a certifying scalar an
/// [`AtRestBody`](crate::AtRestBody) whose gate confirmed each, at a dual
/// the base's over the result copied out ([`crate::OverBase`]).
#[derive(Debug)]
pub struct BooleanBody<T: AtRestPolicy> {
    /// The result body: one solid per piece of material
    /// ([`crate::pieces`]), finished by the door that built it.
    pub body: T::Finished,
    /// How it was produced.
    pub kind: BooleanResultKind,
    /// Naming emission (M4 PR 3, NAMING-DESIGN N4): the mint-time
    /// wiring facts the naming layer consumes — recorded as the
    /// pipeline runs, never reconstructed by post-hoc inspection.
    pub naming: BooleanNaming,
    /// The coincidences the op decided from values, in decision order
    /// and operand keys ([`crate::coincidence`]).
    pub coincidences: Vec<crate::Coincidence>,
    /// The face pairs those coincidences glue, in their order
    /// ([`GlueVerdict`]).
    pub verdicts: Vec<GlueVerdict<T>>,
    /// The face pairs on one carrier that the op showed apart, which no
    /// row records ([`super::PartedPair`]).
    pub parted: Vec<super::PartedPair>,
    /// Per face of [`Self::body`], and per discard row of
    /// [`Self::naming`], exactly the operand faces whose area it holds,
    /// operand A at place 0 and B at place 1, read from the naming's
    /// records ([`Holdings::of_records`]).
    pub holdings: Holdings,
    /// The region each discard row of [`Self::naming`] lost, read by its
    /// row ([`super::LostRegions::of`]). An n-ary run's pairwise judgement
    /// keeps none ([`super::NaryJudgement`]).
    pub lost: super::LostRegions<T>,
    /// The point of each vertex the output stage took out, result keys:
    /// one a glue left inside a face, or a join inside an edge
    /// ([`BooleanNaming::substitutions`]). An operand edge crossed the
    /// other operand there all the same, so its
    /// [`BooleanNaming::edge_classes`] rows hold at the point.
    pub dissolved: BTreeMap<VertexKey, Point3<T>>,
    /// **The solids of an operand that the operation joined**, once each two.
    pub joined: Vec<JoinedPieces>,
}

/// **Two solids of one operand that one solid of the result holds faces of**.
#[derive(Clone, Debug)]
pub struct JoinedPieces {
    /// The operand.
    pub operand: Operand,
    /// The two, in its keys.
    pub solids: [crate::SolidKey; 2],
    /// Each two faces of theirs that end in one solid and that nothing parts
    /// there, for [`settles_the_pieces_it_joins`].
    unparted: Vec<UnpartedFaces>,
}

impl JoinedPieces {
    /// Whether a tie states how `pair` meets: one on the two pieces
    /// themselves, or one record of the operand's that the op cut into parts,
    /// one part on the first piece and another on the second.
    ///
    /// Such a record is of a line, and a tie counts on a piece only where a
    /// part of the line borders it. So each of the two pieces ends on the
    /// recorded line, in different stretches of it, and what the operand's
    /// census could not tell of the two faces beside that line is the touch on
    /// record. A piece that no part borders may hold a touch that nothing
    /// states, and answers for itself.
    ///
    /// *Not yet*: two pieces that a tie does state may touch a second time,
    /// unsaid
    /// (`work/importgate/two-joined-faces-recorded-at-one-place-may-touch-unsaid-at-another.md`).
    fn states(&self, pair: &UnpartedFaces) -> bool {
        let parts_on = |side: usize| {
            (self.unparted.iter())
                .filter(move |of| of.faces == pair.faces && of.pieces[side] == pair.pieces[side])
                .flat_map(|of| of.carried.iter().copied())
        };
        pair.stated || parts_on(0).any(|record| parts_on(1).any(|other| other == record))
    }
}

/// A face of each of a [`JoinedPieces`]' solids, in their order and the
/// operand's keys.
#[derive(Clone, Debug)]
struct UnpartedFaces {
    faces: [FaceKey; 2],
    /// The two of the result's faces that hold them, in the same order.
    pieces: [FaceKey; 2],
    /// [`crate::census::UnpartedPair::stated`].
    stated: bool,
    /// The operand's records ([`Backing::Carried`]) that a record naming a
    /// cell on each of the two pieces cites.
    carried: Vec<u32>,
}

impl<T: AtRestPolicy> BooleanBody<T> {
    /// **The result's contact records**, as its finished body holds
    /// them ([`crate::FinishedBody::records`]): each touch, declared or
    /// glued on a decided Zero, that survives into the result, in result
    /// keys (module docs).
    #[must_use]
    pub fn contacts(&self) -> &ContactRecords {
        crate::FinishedBody::records(&self.body)
    }
}

/// How one operand's keys relate to the result body's keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OperandKeys {
    /// The result arena IS this operand's clone: operand keys resolve
    /// directly (surviving entities keep their keys).
    #[default]
    Direct,
    /// This operand was grafted in: its surviving keys appear as the
    /// source column of the corresponding `graft_*` rows.
    Grafted,
    /// No material of this operand is in the result.
    Absent,
}

/// Mint-time naming facts of one boolean result (M4 PR 3). Rows are
/// historical: a listed key may have been consumed by a later stage
/// (zip scaffolding, merge absorption, discarded material) — consumers
/// filter against the entities alive in `body` / chase the rows.
#[derive(Debug)]
pub struct BooleanNaming {
    /// How operand A's keys map into the result.
    pub a_keys: OperandKeys,
    /// How operand B's keys map into the result.
    pub b_keys: OperandKeys,
    /// B-side graft lineage, `(B key, result key)` in arena slot
    /// order (empty unless `b_keys` is `Grafted`). Source keys are
    /// B-CLONE keys: operand keys for surviving operand entities plus
    /// reduction-minted keys.
    pub graft_vertices: Vec<(VertexKey, VertexKey)>,
    /// B-side edge graft lineage (see `graft_vertices`).
    pub graft_edges: Vec<(EdgeKey, EdgeKey)>,
    /// B-side edges the grafted body's records name but that died in
    /// B before the graft, `(B key, result key)` in B-key order: the
    /// result key is dead on arrival and stands for the B key in every
    /// forwarded record (a split's parent), so a lineage chased in the
    /// result reads back to the B ancestor through this row.
    pub graft_dead_edges: Vec<(EdgeKey, EdgeKey)>,
    /// B-side face graft lineage (see `graft_vertices`).
    pub graft_faces: Vec<(FaceKey, FaceKey)>,
    /// Seam edges surviving the zips, each once, in the zip/cycle order
    /// that first reports it, then the edges that changed sheets where the
    /// material pairs them otherwise ([`super::sheets`]), result keys. One that a join ended may be
    /// listed still: `edge_joins` says which edge holds it now.
    pub seam_edges: Vec<EdgeKey>,
    /// Vertex fusions `(dead, kept)` in mint order, result keys: the
    /// zips', then the partings' joined ends
    /// (`boolean::slit`, an end joined to the vertex of the face's loop
    /// on its point).
    pub vertex_merges: Fusions,
    /// Face absorption groups `(kept, absorbed…)`, result keys:
    /// `merge_coplanar_faces`'.
    pub merge_groups: Vec<(FaceKey, Vec<FaceKey>)>,
    /// What each region holds that a key's history leaves open: a piece of a
    /// merged face that was parted, a line it was parted along, and of a cut by
    /// several solids, a region under a face that several of them made. Asked
    /// of [`super::FaceDescent`].
    pub parted: super::PartedRegions,
    /// The output stage's substitutions, `(dead, by)` in stage order,
    /// result keys: first the merge's lineage, each cell a group killed
    /// (an absorbed face, a killed shared edge, a pruned vertex) with the
    /// kept face holding its interior
    /// ([`MergedGroup::substitutions`](crate::merge_faces::MergedGroup::substitutions));
    /// then the join's, each joined-away vertex and edge with the kept
    /// edge holding its interior ([`Self::edge_joins`]). Checked where
    /// each row is added, so a chase through it ends
    /// ([`Self::settler`]).
    pub substitutions: crate::lineage::Substitutions,
    /// Curved merge groups the output stage did NOT glue, as outside
    /// the merge's Euler inventory (M4 PR 5), and declared surface pairs
    /// the door has no rung for (a non-planar carrier) — the record's
    /// faces plus the typed
    /// [`MergeCoplanarError`](crate::merge_faces::MergeCoplanarError)
    /// that stopped each, carried whole. WHICH groups are recorded
    /// here rather than refusing the whole call is the regime's own
    /// statement, at
    /// [`MergeCoplanarOutcome::skipped`](crate::merge_faces::MergeCoplanarOutcome::skipped),
    /// and is not restated here. The skip is visible HERE — a
    /// consumer can see what was not glued and why; the skipped
    /// faces' in-plane descriptions are re-checked against the
    /// actual adjacency before the result ships (review F1/F2).
    pub merge_skipped: Vec<crate::merge_faces::SkippedMerge>,
    /// A-side chord-mef fragment rows `(new face, divided-from face)`
    /// in mint order — A-clone keys, which ARE result keys when
    /// `a_keys` is `Direct`.
    pub face_fragments_a: crate::lineage::FaceDivisions,
    /// B-side chord-mef fragment rows, in B-CLONE keys (translate the
    /// new-face column through `graft_faces` for result keys). On an
    /// `Absent` side they divide only the dropped coincident faces the
    /// `substituted` and `discards` rows name.
    pub face_fragments_b: crate::lineage::FaceDivisions,
    /// The reduction's working contact set BEFORE result
    /// remapping ([`ReductionContacts`]): each row's A column in A-CLONE keys and its B column
    /// in B-CLONE keys — the result's keys on whichever side is
    /// `Direct`, the graft's source keys on a `Grafted` side, and keys
    /// of no body in the result on an `Absent` side. The mint-time
    /// crossing correspondences the
    /// naming layer reads even when one side's key was consumed
    /// (`BooleanBody::contacts` drops such rows by design). Its cells
    /// are the reading: each record's [`crate::Backing::Decided`]
    /// names a decision of the reduction's own, which the result
    /// renumbers onto its rows ([`carry`]), so its citations index no
    /// list a reader holds.
    pub reduction_contacts: ReductionContacts,
    /// Every face an operand lost to the result, with the kept faces it
    /// bordered (`boolean::discard`, which says how each path records
    /// its rows), except the dropped coincident faces in [`Self::uncut`];
    /// every face the material parted along an edge lying in it, which lost
    /// that line, whether or not it divided the face (`boolean::slit`); and,
    /// where a cut read its tool as material, each region of a tool face that
    /// lay over a seat or inside another of the tool's solids
    /// (`boolean::material`), its `face` the tool's own.
    pub discards: Vec<super::DiscardRow>,
    /// Every fragment of a coincident face the result holds through the
    /// other operand's copy ([`super::SubstitutedFace`]), sorted and
    /// deduplicated. Each is a fragment as cut where the held region
    /// ends, on the section path and in the containment fallback alike.
    ///
    /// The rows are in clone keys, which
    /// [`substitutions`](Self::substitutions) cannot hold: those are result keys,
    /// and the dropped fragment is never in the result. In a
    /// containment fallback its whole operand is absent
    /// ([`OperandKeys::Absent`]), so no key of the result names it. A
    /// path that never classifies (disjoint boxes) has none.
    pub substituted: Vec<super::SubstitutedFace>,
    /// Every dropped coincident face a containment fallback could not
    /// divide where the region its kept face holds ends, one row per face
    /// and kept face, with the refusal of that face's own cut
    /// ([`super::UncutFace`]); sorted by operand, face and kept face. Such
    /// a face has neither a [`Self::substituted`] nor a [`Self::discards`]
    /// row. The section path records none: there the same cut refuses
    /// the boolean, so the other operand order of a pose recorded here
    /// can refuse where this order builds.
    pub uncut: Vec<super::UncutFace>,
    /// Every operand edge piece the classification read beside a vertex,
    /// with its side of the other operand
    /// ([`EdgePieceClass`](super::EdgePieceClass)), sorted: the vertex in
    /// clone keys, as `reduction_contacts`. Read off the classification,
    /// so a path that never classifies has none.
    pub edge_classes: Vec<super::EdgePieceClass>,
    /// The pairs of operand edges along one line ([`super::SharedRim`]),
    /// sorted. A path that never classifies has none.
    pub shared_rims: Vec<super::SharedRim>,
    /// The section edges along an operand's edge ([`super::RimChord`]), A's
    /// then B's, each in the order minted. A path with no join has none.
    pub rim_chords: Vec<super::RimChord>,
    /// The section edges the zip fused, `(dead, kept)` in the order fused, in
    /// result keys: `kept` lies along what each lay along.
    pub zipped_edges: Vec<(EdgeKey, EdgeKey)>,
    /// Every vertex in one pair whose partner the classification read
    /// nothing of, so it holds no [`Self::edge_classes`] row, with why
    /// ([`UnreadPartner`](super::UnreadPartner)), sorted: the vertex in
    /// clone keys as `edge_classes`. A reader that needs a class there
    /// refuses naming the partner, not a missing row.
    pub unread_partners: Vec<super::UnreadPartner>,
    /// The two vertices each of the classification's null edges joins,
    /// `(operand, below end, above end)` in clone keys as
    /// `edge_classes`: one point by construction, so a vertex and its
    /// copies are one place on the operand, and an operand edge ending at
    /// one ends at all of them. A path that never classifies has none.
    pub null_copies: Vec<(super::Operand, VertexKey, VertexKey)>,
    /// The splits of a vertex per cone, `(new, split)` in the order made, in
    /// result keys: `new` is a copy of `split` on its point, holding one cone
    /// of the result's boundary there, so it is the operand vertex
    /// `split` is ([`Settler::settle_cones`]). The zip splits each pinch
    /// before it fuses anything (`zip::split_cones`), and after the zips a
    /// parting splits an end into one vertex per wedge
    /// (`boolean::slit`). Each copy says how many rows of
    /// [`Self::vertex_merges`] were made before it
    /// ([`ConeCopies::copies`](crate::lineage::ConeCopies::copies)): those had
    /// fused into the vertex it copies, so they are the copy's as much as that
    /// vertex's, and a later one is of the one cone it was made in. Each copy
    /// was checked new to the list as the split was made, so the copies of a
    /// vertex form a tree. A path that neither zips nor parts has none.
    pub cone_splits: crate::lineage::ConeCopies,
    /// Each vertex that a parting made where vertices had stood before →
    /// those, dead: the output stage joined an edge through each
    /// ([`Self::edge_joins`]), and the parting divided that edge there again
    /// (`boolean::slit`). They are one point, and the new vertex is what each
    /// of them was. A vertex that a parting made of two edges' own meeting,
    /// where none stood, has no row.
    pub restood: BTreeMap<VertexKey, Vec<VertexKey>>,
    /// The output stage's joins in the order made, result keys: each
    /// row's vertex and `gone` edge are dead, and its `kept` edge holds
    /// their interiors (maximal edges, `docs/DESIGN.md`'s merge stage).
    pub edge_joins: Vec<crate::EdgeJoin>,
    /// Killed edge → the edge it was split from, for each edge the
    /// output stage killed that held a `SplitEdge` record: an edge the
    /// merge of coplanar faces killed, and each `gone` edge of
    /// [`Self::edge_joins`]. A kill takes its edge's birth record with
    /// it, so an edge this op split and then merged or joined away leads
    /// to its parent only through this copy, taken before the kills. The
    /// Split, which runs no merge, keeps the same copy of its join kills
    /// alone (`SplitNaming::joined_lineage`).
    pub killed_lineage: BTreeMap<EdgeKey, EdgeKey>,
    /// Killed edge → the edge it was split from, for each edge an
    /// operand's carve of its discarded shells killed that held a
    /// `SplitEdge` record, A's then B's, in each operand's clone keys as
    /// [`Self::discards`] (`boolean::discard`'s `carved_lineage`). Only
    /// the section path carves. Where a cut fused its tool, B's holds each
    /// piece that the fusing split off as well, under the edge it was split
    /// from: the piece before it, or the tool's edge
    /// ([`Self::operand_edge`] says the tool's edge of every one).
    pub carved_lineage: [BTreeMap<EdgeKey, EdgeKey>; 2],
    /// Where a cut read its tool as material (`crates/topo/README.md`,
    /// `[topo.cut-material]`), what the fusing of the tool's solids made
    /// of its edges; `None` where the tool was read as it stands. A key of
    /// B's clone in any other field may be an edge that the fusing made, so
    /// it is read by [`Self::operand_edge`].
    pub fused_tool: Option<FusedTool>,
}

/// **Each edge that the fusing of a cut's tool made**, in B's clone keys,
/// and what it is of the tool: every edge of the fused body that is none
/// of the tool's own has an entry, one that no reading tells
/// ([`FusedEdge::Unread`]) included. Empty where the solids fused with no
/// edge made.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FusedTool {
    pub(super) edges: BTreeMap<EdgeKey, FusedEdge>,
}

/// What an edge that the fusing made is of the tool ([`FusedTool`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum FusedEdge {
    /// A piece of this edge of the tool, running the same way.
    Piece(EdgeKey),
    /// [`OperandEdge::Seam`], with its sides.
    Seam([Vec<FaceKey>; 2]),
    /// [`OperandEdge::Unread`].
    Unread,
}

/// What an edge of an operand's clone is of the operand
/// ([`BooleanNaming::operand_edge`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum OperandEdge<'n> {
    /// This edge of the operand, or a piece of it, running the same way.
    Of(EdgeKey),
    /// A seam along which a cut fused two of its tool's solids, between
    /// faces that share no edge of the tool.
    Seam {
        /// The seam, by its own key in the clone.
        seam: EdgeKey,
        /// The tool's faces that the face on each side of it holds, the
        /// side whose loop runs the seam as stored first.
        sides: &'n [Vec<FaceKey>; 2],
    },
    /// An edge that the fusing made and that is neither: a join ran one of
    /// the tool's edges and a seam together, and the edge kept the seam's
    /// key.
    Unread,
}

impl OperandEdge<'_> {
    /// The operand's edge it is or is a piece of. `None` for an edge that
    /// the fusing of the tool made of no one edge.
    #[must_use]
    pub fn of(self) -> Option<EdgeKey> {
        match self {
            Self::Of(edge) => Some(edge),
            Self::Seam { .. } | Self::Unread => None,
        }
    }
}

impl Default for BooleanNaming {
    // Each lineage list names itself where it is made (`LineageRows`).
    fn default() -> Self {
        Self {
            a_keys: Default::default(),
            b_keys: Default::default(),
            graft_vertices: Default::default(),
            graft_edges: Default::default(),
            graft_dead_edges: Default::default(),
            graft_faces: Default::default(),
            seam_edges: Default::default(),
            vertex_merges: Fusions::new(crate::lineage::LineageRows::Fusions),
            merge_groups: Default::default(),
            parted: Default::default(),
            substitutions: crate::lineage::Substitutions::new(
                crate::lineage::LineageRows::Substitutions,
            ),
            merge_skipped: Default::default(),
            face_fragments_a: crate::lineage::FaceDivisions::new(
                crate::lineage::LineageRows::FaceDivisions,
            ),
            face_fragments_b: crate::lineage::FaceDivisions::new(
                crate::lineage::LineageRows::FaceDivisions,
            ),
            reduction_contacts: Default::default(),
            discards: Default::default(),
            substituted: Default::default(),
            uncut: Default::default(),
            edge_classes: Default::default(),
            shared_rims: Default::default(),
            rim_chords: Default::default(),
            zipped_edges: Default::default(),
            unread_partners: Default::default(),
            null_copies: Default::default(),
            cone_splits: crate::lineage::ConeCopies::new(crate::lineage::LineageRows::ConeCopies),
            restood: Default::default(),
            edge_joins: Default::default(),
            killed_lineage: Default::default(),
            carved_lineage: Default::default(),
            fused_tool: None,
        }
    }
}

/// **The split hops a boolean's kills took out of the provenance**:
/// edge → the edge it was split from, for each edge that bounded a
/// face the boolean discarded and died with it, and each edge its
/// output stage merged or joined away. A kill drops the edge's birth
/// record, so a live piece split off a killed one has a lineage that
/// stops at the killed key; the discard rows keep each such edge's
/// chain ([`super::DiscardRow::boundary_chains`]) and the output stage
/// its hop ([`BooleanNaming::killed_lineage`]), and these are its
/// hops, with those of every edge an operand's carve killed
/// ([`BooleanNaming::carved_lineage`]). `arena` holds the hops in
/// result keys (the output stage's, and an operand's whose clone is the
/// result arena); `graft_b` a grafted B's, in B's clone keys.
#[derive(Clone, Debug, Default)]
pub struct KilledSplits {
    /// The hops in result keys.
    pub arena: BTreeMap<EdgeKey, EdgeKey>,
    /// A grafted B's, in B's clone keys.
    pub graft_b: BTreeMap<EdgeKey, EdgeKey>,
}

impl KilledSplits {
    /// The hops of the boolean that `naming` names.
    #[must_use]
    pub fn of(naming: &BooleanNaming) -> Self {
        let mut out = Self::default();
        for row in &naming.discards {
            if let Some(hops) = out.space(naming, row.operand) {
                for chain in &row.boundary_chains {
                    for w in chain.windows(2) {
                        hops.insert(w[0], w[1]);
                    }
                }
            }
        }
        for (operand, carved) in Operand::BOTH.into_iter().zip(&naming.carved_lineage) {
            if let Some(hops) = out.space(naming, operand) {
                hops.extend(carved);
            }
        }
        out.arena.extend(&naming.killed_lineage);
        out
    }

    /// The hops of `operand`'s clone keys: the arena's where its clone
    /// is the result arena, `graft_b` for a grafted B; `None` for an
    /// absent operand.
    fn space(
        &mut self,
        naming: &BooleanNaming,
        operand: Operand,
    ) -> Option<&mut BTreeMap<EdgeKey, EdgeKey>> {
        match (operand, naming.a_keys, naming.b_keys) {
            (Operand::A, OperandKeys::Direct, _) | (Operand::B, _, OperandKeys::Direct) => {
                Some(&mut self.arena)
            }
            (Operand::B, _, OperandKeys::Grafted) => Some(&mut self.graft_b),
            _ => None,
        }
    }
}

impl BooleanNaming {
    /// **The one read of an operand's edge out of its clone's keys**: what
    /// edge `edge` of `operand`'s clone is of the operand. A seam of a
    /// fused tool may keep the key of the tool's edge it lies along, and is
    /// no less a seam, so a key is asked here and never of the operand.
    /// `edge` is an edge the reduction began with, and not a piece the
    /// reduction split off one.
    #[must_use]
    pub fn operand_edge(&self, operand: Operand, edge: EdgeKey) -> OperandEdge<'_> {
        match self.fused(operand, edge) {
            None => OperandEdge::Of(edge),
            Some(&FusedEdge::Piece(of)) => OperandEdge::Of(of),
            Some(FusedEdge::Seam(sides)) => OperandEdge::Seam { seam: edge, sides },
            Some(FusedEdge::Unread) => OperandEdge::Unread,
        }
    }

    /// Whether the fusing of a cut's tool made `edge` of `operand`'s clone,
    /// so that [`Self::operand_edge`] alone says what it is.
    #[must_use]
    pub fn made_by_fusing(&self, operand: Operand, edge: EdgeKey) -> bool {
        self.fused(operand, edge).is_some()
    }

    fn fused(&self, operand: Operand, edge: EdgeKey) -> Option<&FusedEdge> {
        match operand {
            Operand::A => None,
            Operand::B => self.fused_tool.as_ref()?.edges.get(&edge),
        }
    }

    /// **The one read of a result key back to its operand**: which
    /// operand the result key `k` belongs to, its key in that operand's
    /// space, and whether it was read back through the graft rows (`inv`,
    /// the graft's destination → source keys of `k`'s kind). A result key
    /// is an A key only where A's clone is the arena, and a B key either
    /// through the graft rows or because B's clone is the arena itself.
    /// Reading the other way, an operand's key into the result, matches
    /// on [`Self::a_keys`] and [`Self::b_keys`] where it is read.
    ///
    /// # Panics
    ///
    /// On a layout the boolean never records: it builds its result as
    /// A's clone with B grafted in, or as one operand's clone with the
    /// other absent ([`Self::a_keys`], [`Self::b_keys`]).
    #[track_caller]
    pub fn operand_of<K: Copy + Ord>(&self, inv: &BTreeMap<K, K>, k: K) -> (Operand, K, bool) {
        match (self.a_keys, self.b_keys) {
            (OperandKeys::Direct, OperandKeys::Grafted) => match inv.get(&k) {
                Some(&kb) => (Operand::B, kb, true),
                None => (Operand::A, k, false),
            },
            (OperandKeys::Direct, OperandKeys::Absent) => (Operand::A, k, false),
            (OperandKeys::Absent, OperandKeys::Direct) => (Operand::B, k, false),
            (a_keys, b_keys) => unreachable!(
                "a boolean's naming records operand keys {a_keys:?} and {b_keys:?}: the boolean \
                 builds its result as A's clone with B grafted in, or as one operand's clone with \
                 the other absent"
            ),
        }
    }

    /// Each result vertex a zip or a parting fused away → the live cell
    /// of `body` its point lies in ([`Self::settler`]).
    ///
    /// # Errors
    ///
    /// [`SettleError`], as [`Settler::settle`].
    pub fn fused_into<T: Real>(
        &self,
        body: &Body<T>,
    ) -> Result<BTreeMap<VertexKey, Cell>, SettleError> {
        let settler = self.settler(body);
        self.vertex_merges
            .rows()
            .iter()
            .map(|&(dead, _)| Ok((dead, settler.settle(dead)?)))
            .collect()
    }

    /// Settles result vertices on the live cells of `body` their points
    /// lie in, read off this naming's rows ([`Settler::settle`]).
    #[must_use]
    pub fn settler<'a, T: Real>(&'a self, body: &'a Body<T>) -> Settler<'a, T> {
        Settler {
            body,
            fusions: &self.vertex_merges,
            splits: &self.cone_splits,
            rows: &self.substitutions,
        }
    }

    /// The live edge `edge` is part of after the output stage's joins:
    /// itself, or the edge a join killed it into, followed through
    /// every later join.
    #[must_use]
    pub fn joined_edge(&self, edge: EdgeKey) -> EdgeKey {
        crate::edge_join::joined_edge(&self.edge_joins, edge)
    }

    /// The live edge a stretch lies along when a join removed either
    /// end, its ends settled ([`Settler::settle`]): the edge holding the
    /// joined-away end ([`Cell::Edge`]), where the other end is one of its
    /// ends or is held by it too. An end inside a face lies on no edge.
    /// `None` where neither end was joined away, or the two do not lie
    /// along one edge.
    #[must_use]
    pub fn stretch_through_joins<T: Real>(
        &self,
        body: &Body<T>,
        (u, w): (Cell, Cell),
    ) -> Option<EdgeKey> {
        let on = |c: Cell, e: EdgeKey| match c {
            Cell::Vertex(v) => body.get_edge(e).is_some_and(|d| {
                [d.he_plus, d.he_minus]
                    .into_iter()
                    .any(|h| body.get_half_edge(h).is_some_and(|h| h.start == v))
            }),
            Cell::Edge(x) => x == e,
            Cell::Face(_) => false,
        };
        [u, w]
            .into_iter()
            .filter_map(|c| match c {
                Cell::Edge(e) => Some(e),
                Cell::Vertex(_) | Cell::Face(_) => None,
            })
            .find(|&e| on(u, e) && on(w, e))
    }
}

/// [`BooleanNaming::settler`]: result vertices settled on live cells.
#[derive(Debug)]
pub struct Settler<'a, T: Real> {
    body: &'a Body<T>,
    fusions: &'a Fusions,
    /// The splits per cone ([`BooleanNaming::cone_splits`]).
    splits: &'a crate::lineage::ConeCopies,
    /// The output stage's substitutions: the merge's, then the join's.
    rows: &'a crate::lineage::Substitutions,
}

impl<T: Real> Settler<'_, T> {
    /// The live cell `vertex`'s point lies in: the vertex it finally
    /// fused into, following the zips' and the partings' fusions
    /// ([`BooleanNaming::vertex_merges`]) through every hop, while
    /// that lives. A later stage can delete it without moving its point,
    /// and both such stages record the kill: the merge's pruning leaves
    /// the point inside its group's kept face ([`Cell::Face`]), and the
    /// output stage's join inside the joined edge ([`Cell::Edge`]), each
    /// a row of [`BooleanNaming::substitutions`]. The rows were checked
    /// where they were added, so the chase ends.
    ///
    /// # Errors
    ///
    /// [`SettleError::Dead`] where the chase ends on a cell `body` does
    /// not hold: a stage deleted it without its row.
    pub fn settle(&self, vertex: VertexKey) -> Result<Cell, SettleError> {
        crate::lineage::settle_through(
            self.fusions,
            Cell::Vertex(vertex),
            |c| self.rows.get(c),
            |c| c.held_by(self.body),
        )
        .map_err(|reached| SettleError::Dead { vertex, reached })
    }

    /// The live cells `vertex`'s point lies in, one per cone of the
    /// result's boundary there: `vertex`, each vertex it fused into and
    /// each copy the splits per cone made of any of them, through the
    /// fusions and splits of those (its [`crate::lineage::Descent`] over
    /// both), each settled ([`Self::settle`]), each once and in key order.
    /// Fusions and splits interleave: a zip fuses one operand's vertex into
    /// the other's, which a later parting splits. A vertex that neither it
    /// nor its fusions had split settles on one cell. An edge that ended at
    /// `vertex` before the split ends at one of these after it.
    ///
    /// # Errors
    ///
    /// [`SettleError`], as [`Self::settle`].
    pub fn settle_cones(&self, vertex: VertexKey) -> Result<Vec<Cell>, SettleError> {
        let fused = self.fusions.rows().iter().map(|&(dead, kept)| (kept, dead));
        let rows: Vec<_> = self.splits.rows().iter().copied().chain(fused).collect();
        let cells: BTreeSet<Cell> = crate::lineage::Descent::of(vertex, &rows)
            .cells()
            .map(|v| self.settle(v))
            .collect::<Result<_, _>>()?;
        Ok(cells.into_iter().collect())
    }
}

/// A result vertex the naming's rows cannot settle on a live cell
/// ([`Settler::settle`]): a corrupt record, which a reader must not
/// take for a stale key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettleError {
    /// The chase ended on a cell the result does not hold: a stage
    /// deleted it without appending its row.
    Dead {
        /// The vertex asked about.
        vertex: VertexKey,
        /// The dead cell the chase reached.
        reached: Cell,
    },
}

impl core::fmt::Display for SettleError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let what = match self {
            Self::Dead { .. } => "settles on a cell the result does not hold",
        };
        write!(f, "a vertex of a Boolean's result {what}")
    }
}

impl std::error::Error for SettleError {}

/// The typed result of a boolean op: a body, or the typed empty
/// success (F8: ∅ is a value, not an error).
// Size skew vs `Empty` is inherent (same posture as `SplitPart`).
#[allow(clippy::large_enum_variant)]
#[derive(Debug)]
pub enum BooleanResult<T: AtRestPolicy> {
    /// The regularized result is empty.
    Empty,
    /// A real result body.
    Body(BooleanBody<T>),
}

impl<T: AtRestPolicy> BooleanResult<T> {
    /// The result body, if non-empty.
    pub fn body(&self) -> Option<&BooleanBody<T>> {
        match self {
            Self::Body(b) => Some(b),
            Self::Empty => None,
        }
    }
}

/// A ∪* B (module docs; functional). Surface kinds are gated per arm,
/// not wholesale — see `reduce::gate_operand_pairs`.
///
/// # Panics
///
/// On a kernel bug: an edge the body stores, re-minted or restated on its
/// own carrier and interval, whose span or winding reads certainly
/// refused at the run's band.
///
/// # Errors
///
/// [`BooleanError`] — every stage's typed refusals pass through.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
pub fn union<F: crate::FinishedBody>(
    a: &F,
    b: &F,
    tol: Tol,
) -> Result<BooleanResult<F::Scalar>, BooleanError>
where
    F::Scalar: Decide + Bounds,
{
    boolean_op_with(BooleanOp::Union, a, b, SweepStrategy::Realized, tol)
}

/// A ∩* B (module docs).
///
/// # Panics
///
/// On a kernel bug: an edge the body stores, re-minted or restated on its
/// own carrier and interval, whose span or winding reads certainly
/// refused at the run's band.
///
/// # Errors
///
/// [`BooleanError`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
pub fn intersect<F: crate::FinishedBody>(
    a: &F,
    b: &F,
    tol: Tol,
) -> Result<BooleanResult<F::Scalar>, BooleanError>
where
    F::Scalar: Decide + Bounds,
{
    boolean_op_with(BooleanOp::Intersect, a, b, SweepStrategy::Realized, tol)
}

/// A ∖* B (module docs).
///
/// # Panics
///
/// On a kernel bug: an edge the body stores, re-minted or restated on its
/// own carrier and interval, whose span or winding reads certainly
/// refused at the run's band.
///
/// # Errors
///
/// [`BooleanError`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
pub fn subtract<F: crate::FinishedBody>(
    a: &F,
    b: &F,
    tol: Tol,
) -> Result<BooleanResult<F::Scalar>, BooleanError>
where
    F::Scalar: Decide + Bounds,
{
    boolean_op_with(BooleanOp::Subtract, a, b, SweepStrategy::Realized, tol)
}

/// The shared pipeline (module docs), each operand's own records
/// ([`crate::FinishedBody::records`]) carried into the result, with an
/// explicit [`SweepStrategy`] — the idealized/realized door (PERF-PLAN §4.4):
/// the tree only changes candidate GENERATION, so both strategies
/// produce bit-identical results; the differential suite runs full
/// ops through both and pins exactly that. Production wrappers pass
/// [`SweepStrategy::Realized`]. It is the placed door
/// ([`boolean_placed`]) over two operands already in the computing
/// frame, so the two are one implementation.
///
/// # The records are the operands'
///
/// No caller hands the op a record: the door takes none, and the type
/// the op carries them in is the boolean engine's own.
///
/// ```compile_fail,E0603
/// let _: Option<topo::boolean::BooleanInputs> = None;
/// ```
///
/// ```compile_fail,E0061
/// fn op(a: &topo::AtRestBody<f64>, records: &topo::OperandRecords) {
///     let _ = topo::boolean_op_with(
///         topo::BooleanOp::Union,
///         a,
///         a,
///         records,
///         topo::SweepStrategy::Realized,
///         geom_core::Tol::witness(),
///     );
/// }
/// ```
///
/// The same call without the records compiles:
///
/// ```
/// fn op(a: &topo::AtRestBody<f64>) {
///     let _ = topo::boolean_op_with(
///         topo::BooleanOp::Union,
///         a,
///         a,
///         topo::SweepStrategy::Realized,
///         geom_core::Tol::witness(),
///     );
/// }
/// ```
///
/// # Panics
///
/// On a kernel bug: an edge the body stores, re-minted or restated on its
/// own carrier and interval, whose span or winding reads certainly
/// refused at the run's band.
///
/// # Errors
///
/// [`BooleanError`] — identical to [`union`] and friends.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
pub fn boolean_op_with<F: crate::FinishedBody>(
    op: BooleanOp,
    a: &F,
    b: &F,
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<BooleanResult<F::Scalar>, BooleanError>
where
    F::Scalar: Decide + Bounds,
{
    boolean_placed(op, (Placed::own(a), Placed::own(b)), strategy, tol)
        .map(|(result, _)| result)
        .map_err(|refusal| match refusal {
            PlacedBooleanError::Boolean(error) => error,
            PlacedBooleanError::Placed { .. } => {
                unreachable!("an operand in the computing frame is taken unmoved")
            }
        })
}

/// **A finished operand where it stands** (`[placement.frame]`): its
/// seat ([`crate::Seat`]: its body untouched and the motion into the
/// operation's computing frame, `None` where it is in that frame), and
/// the finished body the seat reads. The door that takes it is the one
/// that moves it ([`Placed::taken`]), so a caller reads no operand into
/// another's frame itself.
///
/// The placement is the seat's: a seat holds the body as construction
/// data (`&Body`), which a reader needs and a move does not carry, so
/// the finished body whose verdicts the move carries
/// ([`crate::FinishedBody::moved`]) rides beside it, the seat reading
/// that same body.
#[derive(Debug)]
pub struct Placed<'a, F: crate::FinishedBody> {
    held: &'a F,
    seat: crate::Seat<'a, F::Scalar>,
}

impl<F: crate::FinishedBody> Clone for Placed<'_, F> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<F: crate::FinishedBody> Copy for Placed<'_, F> {}

impl<'a, F: crate::FinishedBody> Placed<'a, F> {
    /// `held` in the computing frame already.
    #[must_use]
    pub fn own(held: &'a F) -> Self {
        Self::new(held, None)
    }

    /// `held` under `motion` into the computing frame.
    #[must_use]
    pub fn at(held: &'a F, motion: geom_core::RigidMotion<F::Scalar>) -> Self {
        Self::new(held, Some(motion))
    }

    /// `held` under `motion` into the computing frame, `None` where it is
    /// in that frame.
    #[must_use]
    pub fn new(held: &'a F, motion: Option<geom_core::RigidMotion<F::Scalar>>) -> Self {
        Self {
            held,
            seat: crate::Seat::from_motion(held, motion),
        }
    }

    /// The finished body as it is held.
    #[must_use]
    pub fn body(&self) -> &'a F {
        self.held
    }

    /// **The operand in the computing frame**: its body as it is held
    /// where it is in that frame, else moved once through its seat's
    /// motion ([`crate::FinishedBody::moved`]: its verdict carried, the
    /// session box asked of the image).
    ///
    /// # Errors
    ///
    /// The move's refusal: the image reaches past the session box.
    pub fn taken(&self, tol: Tol) -> Result<std::borrow::Cow<'a, F>, crate::NotFinished> {
        match self.seat.motion() {
            None => Ok(std::borrow::Cow::Borrowed(self.held)),
            Some(motion) => self.held.moved(motion, tol).map(std::borrow::Cow::Owned),
        }
    }
}

impl<'a, F: crate::FinishedBody> From<&'a F> for Placed<'a, F> {
    fn from(body: &'a F) -> Self {
        Self::own(body)
    }
}

/// **The two operands a placed pair Boolean read**, each in the computing frame ([`boolean_placed`]): an operand in that
/// frame as it is held, else its image there. A namer that compares the
/// result's geometry with an operand's reads it here, where the run
/// read it.
#[derive(Debug)]
pub struct PairTaken<'p, F: crate::FinishedBody> {
    /// `a` as the pair read it.
    pub a: std::borrow::Cow<'p, F>,
    /// `b` as the pair read it.
    pub b: std::borrow::Cow<'p, F>,
}

/// **Why a placed Boolean did not run** ([`boolean_placed`]).
#[derive(Debug)]
pub enum PlacedBooleanError {
    /// An operand's image in the computing frame reaches past the
    /// session box ([`Placed::taken`]).
    Placed {
        /// Which operand.
        operand: super::Operand,
        /// The move's findings.
        findings: crate::NotFinished,
    },
    /// The Boolean refused ([`boolean_op_with`]).
    Boolean(BooleanError),
}

/// **The pair Boolean over two placed operands**: each taken into the
/// computing frame by its placement ([`Placed::taken`], `a` first), then
/// the shared pipeline over the two, each one's own records carried
/// (module docs; a subtract whose tool
/// is cut by material first, `nary::cut_by_material`), returned with the
/// two it read ([`PairTaken`]). The moves are the
/// door's, so an operand's data is read into another's frame here and
/// nowhere in its caller; [`boolean_op_with`] is this door over two
/// operands in the computing frame.
///
/// # Panics
///
/// On a kernel bug: an edge the body stores, re-minted or restated on its
/// own carrier and interval, whose span or winding reads certainly
/// refused at the run's band.
///
/// # Errors
///
/// [`PlacedBooleanError::Placed`]: an operand's image past the box;
/// [`PlacedBooleanError::Boolean`]: as [`boolean_op_with`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
pub fn boolean_placed<'p, F: crate::FinishedBody>(
    op: BooleanOp,
    (a, b): (Placed<'p, F>, Placed<'p, F>),
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<(BooleanResult<F::Scalar>, PairTaken<'p, F>), PlacedBooleanError>
where
    F::Scalar: Decide + Bounds,
{
    let taken = |placed: Placed<'p, F>, operand| {
        placed
            .taken(tol)
            .map_err(|findings| PlacedBooleanError::Placed { operand, findings })
    };
    let read = PairTaken {
        a: taken(a, super::Operand::A)?,
        b: taken(b, super::Operand::B)?,
    };
    let (a, b) = (&*read.a, &*read.b);
    let inputs = &BooleanInputs::of(a, b);
    one_run_reads::<F::Scalar>(op, (a, b), inputs, strategy, tol)
        .map_err(PlacedBooleanError::Boolean)?;
    let result = pair_run(op, a, b, inputs, strategy, tol).map_err(PlacedBooleanError::Boolean)?;
    Ok((result, read))
}

/// One run of the pair Boolean over two operands in the computing frame, a
/// cut's tool read as its material (`nary::cut_by_material`).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
pub(super) fn pair_run<T: Decide + Bounds + crate::props::AtRestPolicy>(
    op: BooleanOp,
    a: &T::Finished,
    b: &T::Finished,
    inputs: &BooleanInputs,
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<BooleanResult<T>, BooleanError> {
    if op == BooleanOp::Subtract
        && let Some(cut) = super::nary::cut_by_material(a, b, inputs, strategy, tol)?
    {
        return Ok(cut);
    }
    boolean_op_given(op, a, b, inputs, None, strategy, tol)
}

/// **Whether one run may read `a` and `b` whole for `op`**: whether no two
/// solids of a cut's target, or of either operand of a meet, overlap within
/// the other operand's reach ([`super::solid_pairs::refuse_overlaps`]). A
/// cut's tool is its material. Which solids a union joins is known once it has
/// run, so its overlaps are asked after ([`fuses_no_overlap`]).
///
/// # Errors
///
/// [`BooleanError::SolidsOverlap`]; those readings'.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: reads solid pairs through SolidPairs,
// no bracket of its own
fn one_run_reads<T: Decide + Bounds + crate::props::AtRestPolicy>(
    op: BooleanOp,
    (a, b): (&T::Finished, &T::Finished),
    inputs: &BooleanInputs,
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<(), BooleanError> {
    use super::solid_pairs::{refuse_overlaps, solid_boxes};
    if op == BooleanOp::Union {
        return Ok(());
    }
    let several = |body: &T::Finished| body.solids().nth(1).is_some();
    if several(a) {
        let of_a = (Operand::A, a, &inputs.records_a);
        refuse_overlaps::<T>(of_a, &solid_boxes(b, tol)?, strategy, tol)?;
    }
    if op == BooleanOp::Intersect && several(b) {
        let of_b = (Operand::B, b, &inputs.records_b);
        refuse_overlaps::<T>(of_b, &solid_boxes(a, tol)?, strategy, tol)?;
    }
    Ok(())
}

impl<T: AtRestPolicy> BooleanBody<T> {
    /// **The result's face pairs read back to other operands**, each face
    /// through `read`: its verdicts, and its pairs shown apart.
    /// [`Self::coincidences`] is read back first. Where two pieces of one face
    /// were read apart they are one face here, and a face meets another where
    /// any piece of it does, so a pair that a row holds is no longer one shown
    /// apart.
    ///
    /// # Errors
    ///
    /// `read`'s.
    pub(in crate::boolean) fn respell_face_pairs(
        &mut self,
        read: impl Fn(Operand, FaceKey) -> Result<FaceKey, BooleanError>,
    ) -> Result<(), BooleanError> {
        for v in &mut self.verdicts {
            (v.a, v.b) = (read(Operand::A, v.a)?, read(Operand::B, v.b)?);
        }
        for pair in &mut self.parted {
            (pair.a, pair.b) = (read(Operand::A, pair.a)?, read(Operand::B, pair.b)?);
        }
        let mut held: BTreeSet<(FaceKey, FaceKey)> = (self.coincidences.iter())
            .filter_map(crate::Coincidence::face_pair)
            .collect();
        self.parted.retain(|pair| held.insert((pair.a, pair.b)));
        Ok(())
    }
}

/// [`boolean_op_with`], its coincidences `given` where they are a fold
/// step's of the n-ary door ([`super::nary`]): `Some` makes those pairs
/// the operation's only coincidences, and it decides none of its own.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
pub(in crate::boolean) fn boolean_op_given<T: Decide + Bounds + crate::props::AtRestPolicy>(
    op: BooleanOp,
    a: &T::Finished,
    b: &T::Finished,
    inputs: &BooleanInputs,
    given: Option<&[super::GluedPair<T>]>,
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<BooleanResult<T>, BooleanError> {
    #[cfg(feature = "door-tier3-meter")]
    let door_from = std::time::Instant::now();
    let glue = Glue::of(inputs, [a, b], given);
    let mut result = boolean_door(op, a, b, &glue, strategy, tol);
    // The one place a result leaves the door: its naming is final here,
    // past every rewrite (the merge after the parting, a sphere cut-in's
    // re-entry), so what its faces hold is read here and nowhere else.
    if let Ok(BooleanResult::Body(out)) = &mut result {
        let band = Band::linear(tol)?;
        let operands: [&Body<T>; 2] = [a, b];
        out.naming.parted =
            super::PartedRegions::read(op, &out.naming, &out.body, operands, &out.lost, band);
        out.holdings = Holdings::of_records(op, &out.naming, &out.body, operands, band);
        out.lost
            .read_parts(op, &out.naming.discards, &out.holdings, operands, band);
        holdings_name_input_faces(&out.holdings, [a, b]);
    }
    #[cfg(feature = "door-tier3-meter")]
    super::door_meter::record(op, &result, door_from.elapsed());
    if let Ok(BooleanResult::Body(out)) = &result {
        rows_name_input_cells(&out.coincidences, [a, b]);
    }
    if op == BooleanOp::Union {
        fuses_no_overlap::<T>([a, b], inputs, &result, strategy, tol)?;
    }
    if let Ok(BooleanResult::Body(out)) = &result {
        settles_the_pieces_it_joins::<T>([a, b], inputs, &out.joined, strategy, tol)?;
    }
    result
}

/// **An op answers for how the pieces it joins meet** (`docs/DESIGN.md`,
/// `[topology.tiers]`): what the operand left open between two of its solids is
/// harmless while they are two, and is inside one solid once an op has made one
/// of them.
///
/// Two joined solids are settled by the first of these that says so:
///
/// 1. every two faces of theirs in one solid of the result are parted there,
///    or meet where a tie states it. The op may have taken in the place
///    that the operand left open;
/// 2. the operand's own census leaves nothing open between the two. It reads
///    some pairs apart that the faces' own reading does not;
/// 3. where the census says no more than that it could not look, a union of
///    the two alone reads them to meet nowhere
///    ([`super::solid_pairs::SolidPairs::a_union_reads_apart`]): a rod's end
///    coped to a rod that it clears.
///
/// Each is asked only where the one before does not settle the two, and the
/// third not where the census names a cell of each: a union of the two finds
/// what it found.
///
/// A finding at a cell of two such faces is open whatever else states that they
/// meet. One that says only that the two faces were not read is closed by any
/// tie of theirs, or by a record that the op cut, where a part of it lies on
/// each ([`JoinedPieces::states`]): a slab across a recorded line leaves one
/// part above it and one below, and a piece of one face from above and one of
/// the other from below hold a part each. *Not yet*: such a pair may touch
/// again elsewhere
/// (`work/importgate/two-joined-faces-recorded-at-one-place-may-touch-unsaid-at-another.md`).
///
/// # Errors
///
/// [`BooleanError::JoinedTouchUnsettled`].
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: reads solid pairs through SolidPairs,
// no bracket of its own
fn settles_the_pieces_it_joins<T: Decide + Bounds + crate::props::AtRestPolicy>(
    operands: [&T::Finished; 2],
    inputs: &BooleanInputs,
    joined: &[JoinedPieces],
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<(), BooleanError> {
    use super::solid_pairs::SolidPairs;
    use crate::census::LeftOpen;
    for operand in Operand::BOTH {
        let asked = |of: &&JoinedPieces| of.operand == operand && !of.unparted.is_empty();
        let mut asked = joined.iter().filter(asked).peekable();
        if asked.peek().is_none() {
            continue;
        }
        let body = operands[operand.index()];
        let records = [&inputs.records_a, &inputs.records_b][operand.index()];
        let findings = T::census_at_rest(body, crate::FinishedBody::records(body), tol);
        let mut pairs = None;
        for pieces in asked {
            // What is open, a finding at cells of the two faces first.
            let mut open = None;
            for finding in &findings {
                let Some(left) = crate::census::left_open(body, pieces.solids, finding) else {
                    continue;
                };
                let at = |pair: &&UnpartedFaces| match left {
                    LeftOpen::At(cells) => crate::census::cells_on_faces(body, cells, pair.faces),
                    LeftOpen::Unread => false,
                };
                if let Some(pair) = pieces.unparted.iter().find(at) {
                    open = Some((finding, pair, true));
                    break;
                }
                let unstated = pieces.unparted.iter().find(|pair| !pieces.states(pair));
                open = open.or(unstated.map(|pair| (finding, pair, false)));
            }
            let Some((finding, pair, at_cells)) = open else {
                continue;
            };
            if !at_cells {
                let of = match &pairs {
                    Some(of) => of,
                    None => pairs.insert(SolidPairs::<T>::of(body, records, strategy, tol)?),
                };
                if of.a_union_reads_apart(pieces.solids)? {
                    continue;
                }
            }
            return Err(BooleanError::JoinedTouchUnsettled {
                operand,
                solids: pieces.solids,
                faces: pair.faces,
                finding: Box::new(finding.clone()),
            });
        }
    }
    Ok(())
}

/// **A `∪` makes one solid of no two solids of an operand that overlap**: the
/// overlap is a finding of the assembly that holds them, which no operator
/// above it decides away (`docs/DESIGN.md`, `[operations.operators]`), and the
/// solid would cross itself where they do.
///
/// `result` is the run's. Asked are the two solids that the gate found joined
/// ([`BooleanBody::joined`]) or refused for resting on each other; two that one
/// solid of the result holds faces of, which the gate does not follow where a
/// face is kept as the other operand's copy; and any two of which one has no
/// face left, since the other operand holds such a solid whole, so whatever
/// overlaps it is joined with it. A pair that both rests and
/// overlaps refuses as this: to unite its two pieces first, which the refusal
/// of a rest advises, would decide the overlap away.
///
/// # Errors
///
/// [`BooleanError::SolidsOverlap`], of a pair that no reading decides too,
/// but where the run refused the pair already; the reading's.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: reads solid pairs through SolidPairs,
// no bracket of its own
fn fuses_no_overlap<T: Decide + Bounds + crate::props::AtRestPolicy>(
    operands: [&T::Finished; 2],
    inputs: &BooleanInputs,
    result: &Result<BooleanResult<T>, BooleanError>,
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<(), BooleanError> {
    use super::solid_pairs::{PairStands, SolidPairs};
    let records = [&inputs.records_a, &inputs.records_b];
    for operand in Operand::BOTH {
        let body = operands[operand.index()];
        if body.solids().nth(1).is_none() {
            continue;
        }
        let asked: Vec<[crate::SolidKey; 2]> = match result {
            Ok(BooleanResult::Body(out)) => {
                // Each solid of the operand → the result's that hold faces of it.
                let mut held_in: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
                for (f, held) in out.holdings.faces() {
                    let of = held.faces().into_iter().flatten();
                    for &(_, g) in of.filter(|&&(at, _)| at == operand.index()) {
                        let (within, solid) = (out.body.solid_of_face(f), body.solid_of_face(g));
                        held_in.entry(solid).or_default().extend(within);
                    }
                }
                let solids: Vec<_> = body.solids().map(|(solid, _)| solid).collect();
                let pairs = (0..solids.len()).flat_map(|j| (0..j).map(move |i| [i, j]));
                let pairs = pairs.map(|at| at.map(|k| solids[k]));
                let joined = |pair: &[crate::SolidKey; 2]| {
                    out.joined.iter().any(|of| {
                        of.operand == operand && of.solids.iter().all(|solid| pair.contains(solid))
                    })
                };
                let one = |pair: &[crate::SolidKey; 2]| {
                    let [x, y] = pair.map(|solid| held_in.get(&Some(solid)));
                    x.zip(y).is_none_or(|(x, y)| !x.is_disjoint(y))
                };
                pairs.filter(|pair| joined(pair) || one(pair)).collect()
            }
            Err(
                BooleanError::TouchesItself {
                    operand: of, faces, ..
                }
                | BooleanError::JoinedRestUnread {
                    operand: of, faces, ..
                },
            ) if *of == operand => {
                let [x, y] = faces.map(|f| body.solid_of_face(f));
                x.zip(y).map(|(x, y)| [x, y]).into_iter().collect()
            }
            Ok(BooleanResult::Empty) | Err(_) => Vec::new(),
        };
        if asked.is_empty() {
            continue;
        }
        let pairs = SolidPairs::<T>::of(body, records[operand.index()], strategy, tol)?;
        for solids in asked {
            let unread = match pairs.read_of(solids)? {
                PairStands::Apart | PairStands::Touching => continue,
                PairStands::Overlapping => None,
                PairStands::Undecided(_) if result.is_err() => continue,
                PairStands::Undecided(why) => Some(why),
            };
            return Err(BooleanError::SolidsOverlap {
                operand,
                solids,
                unread,
            });
        }
    }
    Ok(())
}

/// **Every operand face a boolean's holdings name is a face of its
/// operand**, and every finished face holds one.
///
/// # Panics
///
/// For a face that is not: the holdings are read from the naming's
/// final rows, each read back to its operand ([`Holdings::of_records`]).
fn holdings_name_input_faces<T: Real>(holdings: &Holdings, inputs: [&Body<T>; 2]) {
    for (place, f) in holdings.named() {
        if inputs[place].get_face(f).is_none() {
            unreachable!(
                "a boolean's holdings name operand {place}'s face {f:?}, which that operand does \
                 not hold, though they are read from the naming's final rows"
            );
        }
    }
    for (f, held) in holdings.faces() {
        if held.faces().is_some_and(BTreeSet::is_empty) {
            unreachable!(
                "finished face {f:?} holds no operand face, though every finished face is a \
                 piece of one"
            );
        }
    }
}

/// **Every input cell a row names is live in its input**, a meeting's
/// further cells included: a row is keyed in the op's inputs
/// (`crate::coincidence`), never in the clones the op minted cells in.
///
/// # Panics
///
/// For a row naming a cell its input does not hold: every cell the op
/// minted is read back to an input cell before its row leaves the op
/// ([`input_cell`], [`respell_through_cuts`]), so a correct kernel
/// names none.
fn rows_name_input_cells<T: Real>(rows: &[crate::Coincidence], inputs: [&Body<T>; 2]) {
    for row in rows {
        for cell in row.every_cell() {
            if let crate::RowCell::Input { input, cell } = cell
                && !cell.held_by(inputs[input.index()])
            {
                unreachable!(
                    "row {row:?} names {input:?}'s {cell:?}, which that input does not hold, \
                     though every cell the op minted is read back to an input cell before its \
                     row leaves the op"
                );
            }
        }
    }
}

/// [`boolean_op_with`]'s body.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
fn boolean_door<T: Decide + Bounds + crate::props::AtRestPolicy>(
    op: BooleanOp,
    a: &T::Finished,
    b: &T::Finished,
    decls: &Glue<T>,
    strategy: SweepStrategy,
    tol: Tol,
) -> Result<BooleanResult<T>, BooleanError> {
    let band = Band::linear(tol)?;
    let (a, b) = (Indexed::finished(a, band), Indexed::finished(b, band));
    boolean_pipeline(op, &a, &b, decls, strategy, Pass::First, tol)
}

/// **∖'s check on an operand part it reverts and nothing joins
/// afterwards**: the single-operand fallback's B whole, and the
/// containment fallback's cavity. Each line where two of its edges lie
/// ([`crate::census::collinear_overlaps`]), and each curve two of its
/// curved edges overlap along ([`crate::census::curved_overlaps`]),
/// reaches the result as the reversal leaves it, so each is refused:
/// where four or more sheets meet along one carrier, reversing each
/// face's side always mis-pairs them. A curved pair whose one-curve
/// reading escalates in band is not read as one here, so it is reverted;
/// tier 3 refuses it where the two tie at a vertex (`CurveAlike`), and
/// nothing else does.
///
/// # Errors
///
/// [`BooleanError::Revert`]: such a line or curve. [`BooleanError::Escalated`]
/// ([`BooleanDecision::LineEdges`]): a pair the band cannot read, an
/// in-band reading of the input.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
fn no_unjoined_coincidence<T: geom::StoresFoot + Bounds>(
    body: &crate::body::Body<T>,
    band: Band,
) -> Result<(), BooleanError> {
    let lines = crate::census::collinear_overlaps(body, band).map_err(collinear_escalated)?;
    if let Some(line) = lines.first() {
        return Err(BooleanError::Revert {
            operand: Operand::B,
            source: line.refusal(),
        });
    }
    let pad = crate::boxes::sweep_pad(band);
    // cover-reader: prunes — the curved edges' padded boxes pick the pairs the one-curve reading is asked of before ∖ reverts its operand part: a loose box only asks more pairs
    let boxed = |e| crate::boxes::edge_box(body, e, pad);
    match crate::census::curved_overlaps(body, band, boxed).first() {
        Some(arcs) => Err(BooleanError::Revert {
            operand: Operand::B,
            source: crate::revert::RevertError::CoincidentArcs {
                edges: arcs.edges,
                at: crate::census::witness(arcs.at()),
            },
        }),
        None => Ok(()),
    }
}

/// An in-band reading of whether two straight edges lie on one line
/// ([`BooleanDecision::LineEdges`]), of the subtracted solid's or of the
/// result's: a reading of the input, which moving its geometry reaches.
pub(super) fn collinear_escalated(
    (_, margin): ([EdgeKey; 2], crate::census::CollinearMargin),
) -> BooleanError {
    AskedReading::of_collinear(&margin).raise()
}

/// **The result's coincident edges bound disjoint material**: on each
/// line and each curve where two or more of the result's edges lie along a
/// length ([`crate::census::collinear_overlaps`],
/// [`crate::census::curved_overlaps`]), their material wedges
/// ([`crate::census::line_wedges`], [`crate::census::curved_wedges`]) do not
/// overlap. D1 admits coincident
/// distinct edges only as each classifying its own wedge; where four or
/// more sheets meet on a line the material decides which pair into
/// edges, and an op that pairs them otherwise (a join that pairs each
/// solid's faces with the other's, ∖'s reversal that keeps its
/// operand's pairing) counts the line's material twice, with the
/// volume still right and every tier passing.
///
/// An overlap anywhere is answered ahead of a reading not taken. What is
/// not read is answered by the kind of edge:
///
/// - Two straight edges in band of one line refuse, though they be a
///   bystander's.
/// - Two curved edges whose meeting is not read pass, as
///   [`no_unjoined_coincidence`] passes them: most are two curves close
///   beside each other, which overlap nowhere, and a refusal would lose a
///   body that is right.
/// - Two curved edges read to run along one curve, one of whose wedges is
///   not read or is in band at a point of the run, refuse.
/// - Two curved edges whose wedges are disjoint at every point read pass
///   ([`crate::census::curved_wedges`]), with no proof between the points.
///
/// *Not yet*: a pair that passes unread may lie along one curve all the same
/// (`work/sectarms/the-result-gate-passes-two-curved-edges-whose-meeting-is-not-read.md`),
/// and a straight edge beside a curved edge that runs straight is not
/// read (`work/sectarms/the-result-gate-reads-no-straight-edge-against-a-curve-that-runs-straight.md`).
///
/// # Errors
///
/// [`BooleanError::CoincidentWedges`]: an overlap, which the pairing by the
/// material left ([`super::sheets`]); or a wedge the reading cannot take, a face with no sheet on
/// the line, a cusp or slit edge (D1: a consumer with no wedge-end
/// answer refuses typed), or an edge too long or short to measure.
/// [`BooleanError::Escalated`]: a reading in band, of whether two of the
/// result's straight edges lie on one line ([`BooleanDecision::LineEdges`]),
/// or of the wedges of two that lie along one line or curve
/// ([`BooleanDecision::CoincidentWedges`]). Both read where
/// the operands' faces meet: the result carries their surfaces
/// unchanged, and a vertex minted where they meet carries the rounding
/// of its computation, far inside the band (where a minted pair's gap is
/// in band the reduction reads it first, at the operands' own gap:
/// `a_doubled_line_does_not_revert::a_minted_edges_in_band_gap_is_the_operands_own`).
/// So a reading in band is a near-coincidence of the operands' geometry,
/// and moving it reaches the reading.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
fn coincident_wedges_disjoint<T: geom::StoresFoot + Bounds>(
    result: &Body<T>,
    band: Band,
) -> Result<(), BooleanError> {
    let on_lines = crate::census::collinear_overlaps(result, band)
        .map_err(collinear_escalated)
        .and_then(|lines| {
            wedges_disjoint(crate::census::line_wedges(result, &lines, band), |i| {
                let [from, to] = lines[i].ends.map(crate::census::witness);
                (lines[i].edges, WedgeRun::Line { from, to })
            })
        });
    // An overlap on a curve outranks what is not read on a line.
    if matches!(&on_lines, Err(refused) if refused.is_wedge_overlap()) {
        return on_lines;
    }
    let pad = crate::boxes::sweep_pad(band);
    // cover-reader: prunes — the curved edges' padded boxes pick the pairs the one-curve reading is asked of: a loose box only asks more pairs
    let boxed = |e| crate::boxes::edge_box(result, e, pad);
    let overlaps = crate::census::curved_overlaps(result, band, boxed);
    let on_curves = wedges_disjoint(crate::census::curved_wedges(result, &overlaps, band), |i| {
        let at = crate::census::witness(overlaps[i].at());
        (overlaps[i].edges, WedgeRun::Curve { at })
    });
    match on_curves {
        Err(refused) if refused.is_wedge_overlap() => Err(refused),
        on_curves => on_lines.and(on_curves),
    }
}

/// A wedge test of coincident pairs as the result gate answers it, `pair`
/// naming a pair's edges and the run they lie along.
fn wedges_disjoint(
    read: crate::census::WedgeTest,
    pair: impl Fn(usize) -> ([EdgeKey; 2], WedgeRun),
) -> Result<(), BooleanError> {
    let (fault, run) = match read {
        Ok(None) => return Ok(()),
        Ok(Some(i)) => {
            let (edges, run) = pair(i);
            (WedgeFault::Overlap { edges }, run)
        }
        Err((_, crate::census::WedgeRefusal::Inside(why))) => return Err(why.into()),
        Err((_, crate::census::WedgeRefusal::Undecided(margin))) => {
            return Err(AskedReading::of_line_wedges(margin).raise());
        }
        Err((i, crate::census::WedgeRefusal::Unread(edge, why))) => {
            (WedgeFault::Unread { edge, why }, pair(i).1)
        }
    };
    Err(BooleanError::CoincidentWedges { fault, run })
}

/// Which side of a line's wedge a direction leaves to: whether the
/// result's coincident edges bound disjoint material.
impl super::refusal_routes::OneQuestion for crate::census::LineWedgeRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::AfterLeaving
            | Self::BeforeArriving
            | Self::Turn
            | Self::Straight
            | Self::Straddle
            | Self::Bend
            | Self::BendStraddle => BooleanDecision::CoincidentWedges,
        }
    }
}

/// The seam edges surviving a boolean's zips, each once, in the order
/// first reported: an edge two zips each glue one of its half-edges
/// along is one edge of the result.
#[derive(Default)]
pub(super) struct SeamEdges {
    listed: Vec<EdgeKey>,
    held: BTreeSet<EdgeKey>,
}

impl SeamEdges {
    fn extend(&mut self, edges: impl IntoIterator<Item = EdgeKey>) {
        for e in edges {
            if self.held.insert(e) {
                self.listed.push(e);
            }
        }
    }

    /// Each piece divided off a seam edge, as `(new piece, divided edge)`,
    /// is a seam edge. So is one divided off an edge that `joins` made of a
    /// seam and another edge. That edge need not be listed: the seam still is,
    /// by the key it had before the join, and a reader finds the joined edge
    /// from that key by the joins. No join leads to the piece, so the piece
    /// has to be listed itself.
    fn divided(
        &mut self,
        joins: &[crate::EdgeJoin],
        pieces: impl Iterator<Item = (EdgeKey, EdgeKey)>,
    ) {
        let holds: BTreeSet<EdgeKey> = (self.listed.iter())
            .map(|&e| crate::edge_join::joined_edge(joins, e))
            .collect();
        for (piece, of) in pieces {
            if self.held.contains(&of) || holds.contains(&of) {
                self.extend([piece]);
            }
        }
    }

    fn retain(&mut self, keep: impl Fn(&EdgeKey) -> bool) {
        self.listed.retain(&keep);
        self.held.retain(keep);
    }
}

/// **The sphere cut-ins' cuts in the result's keys**, which the output
/// stage closes ([`super::slit::close_cuts`]): a cut the kernel makes for
/// its own reasons is no edge of the result (`docs/DESIGN.md`, `[edges]`).
///
/// Each cut's meridian is read with every edge split off it in its
/// operand's clone as the join left it, A's directly, B's through the
/// graft. That is every piece: a piece the op keeps is in the clone, and
/// one split after the graft is split in the result off a piece it keeps
/// ([`super::slit::CutRoots::pieces`]), so a piece the carve killed
/// before the graft, which the graft forwards as a dead stand-in, is no
/// edge of the result and parents none the clone does not already name.
/// The operands' own edges are read the same way
/// ([`super::slit::CutRoots::authored`]). No join
/// chord runs along a cut: the no-crossings path cuts in only where the
/// first pass found no crossing, and the crossings path only where no
/// first-pass section on a face it cuts lies in the plane its cut runs
/// in, chosen before it cuts in ([`interior_cuts::closing_meridians`]);
/// and the meridian crosses each
/// circle it cuts through transversally (`apply_cut_ins` refuses a
/// circle in its own meridian plane), so the re-entered op's sections
/// cross the cut at points.
fn cuts_in_result<T: crate::props::AtRestPolicy>(
    cuts: &CutsPerOperand,
    fin: &super::finish::FinishOut<T>,
) -> super::slit::CutRoots {
    let graft = &fin.graft;
    let b_edge = |e: EdgeKey| graft.edges.get(e).copied();
    let in_result = |seeds: [&[EdgeKey]; 2]| -> BTreeSet<EdgeKey> {
        let [a, b] = [(0, &fin.clone_a), (1, &fin.clone_b)].map(|(side, clone)| {
            super::slit::split_descent(&crate::lineage::split_records(clone), seeds[side])
        });
        a.into_iter()
            .chain(b.into_iter().filter_map(b_edge))
            .collect()
    };
    let [ca, cb] = cuts;
    let held = |made: &ChartCuts| -> Vec<FaceKey> {
        made.divisions
            .iter()
            .map(|&(_, from)| from)
            .filter(|from| !made.divisions.iter().any(|&(new, _)| new == *from))
            .collect()
    };
    super::slit::CutRoots {
        edges: in_result([&ca.edges, &cb.edges]),
        authored: in_result([&ca.inputs, &cb.inputs]),
        held: held(ca)
            .into_iter()
            .chain(
                held(cb)
                    .into_iter()
                    .filter_map(|f| graft.faces.get(f).copied()),
            )
            .collect(),
        surfaces: ca
            .surfaces
            .iter()
            .copied()
            .chain(
                cb.surfaces
                    .iter()
                    .filter_map(|&s| graft.surfaces.get(s).copied()),
            )
            .collect(),
    }
}

/// The pipeline behind the front door, on the caller's operands or on
/// the ones the no-crossings sphere cut-in (M5 S13) made ([`Pass`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
pub(super) fn boolean_pipeline<T: Decide + Bounds + crate::props::AtRestPolicy>(
    op: BooleanOp,
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    decls: &Glue<T>,
    strategy: SweepStrategy,
    pass: Pass<'_>,
    tol: Tol,
) -> Result<BooleanResult<T>, BooleanError> {
    let band = Band::linear(tol)?;
    let (red, connected, interior_loops, glued) =
        match through_the_join(op, a, b, decls, strategy, &pass, tol)? {
            Joined::Answered(result) => return Ok(*result),
            Joined::Connected {
                red,
                connected,
                interior_loops,
                decls,
            } => (*red, *connected, interior_loops, decls),
        };
    let decls = &*glued;
    let at_rest = pass.uncut([a.body(), b.body()]);
    let reduction_contacts = red.contacts.clone();
    let edge_classes = red.edge_classes.clone();
    let shared_rims = red.shared_rims.clone();
    let rim_chords = Operand::BOTH
        .into_iter()
        .flat_map(|operand| {
            let mints = &red.mints;
            let along = &connected.along[operand.index()];
            along.iter().map(move |&(edge, chord)| super::RimChord {
                operand,
                edge: mints.root(operand, edge),
                chord,
            })
        })
        .collect();
    let unread_partners = red.unread_partners.clone();
    let null_copies = super::null_copy_rows(&red.null_edges);
    let copies = Descendants::null_copies(&red.null_edges);
    let along = connected.along.clone();
    let scaffold = [
        connected.completed.iter().map(|p| p.a_face).collect(),
        connected.completed.iter().map(|p| p.b_face).collect(),
    ];
    let ledger = ledger(&red, decls, ([&scaffold[0], &scaffold[1]], [a, b]), &along)?;
    let substituted = connected.fates.substituted.clone();
    let tangent_loci = red.tangent_loci.clone();
    let point_touches = red.point_touches.clone();
    let tangent_partings = red.tangent_partings.clone();
    let shown_apart = red.parted.clone();
    let fin = setopfinish(op, red, &connected, a, b, band, tol)?;
    let cut_roots = match &pass {
        Pass::First => super::slit::CutRoots::default(),
        Pass::CutIn(cuts) => cuts_in_result(cuts, &fin),
    };
    // The zip, the merge and the re-description are one door's surgery
    // (`crate::surgery`): the operators inside them do not each
    // re-derive the whole body, and `gate` below — tier 3
    // over the result, on every build — is what this door pays instead.
    // The guard owns the borrow, so a refusal on the way closes the
    // scope by dropping it.
    let mut finished = fin.body;
    let mut body = finished.begin_surgery();
    let mut seam_edges = SeamEdges::default();
    let mut zipped_edges = Vec::new();
    let mut struts = Vec::new();
    let mut desc = Descendants::default()
        .with_copies(copies)
        .with_along(along)
        .with_fragments([connected.a_fragments.clone(), connected.b_fragments.clone()])
        .with_absorbed(connected.absorbed.clone());
    if let Pass::CutIn(cuts) = pass {
        desc = desc.with_cut_ins(cuts);
    }
    // A vertex several seams meet is fused by the first: each later zip
    // reads the correspondence through the fusions made.
    let mut vertex_map = fin.vertex_map.clone();
    let points = super::zip::point_classes(&body, &vertex_map)?;
    let (seams, cones) = super::zip::split_cones(&mut body, &fin.seams, &mut vertex_map, tol)?;
    for seam in &seams {
        let rep = match seam {
            Seam::Faces(a_face, b_face) => zip_seam(&mut body, *a_face, *b_face, &vertex_map, tol)?,
            Seam::Split {
                a_faces,
                b_faces,
                edges,
            } => zip_split(&mut body, (a_faces, b_faces), edges, tol)?,
        };
        desc.absorb_zip(&rep)?;
        seam_edges.extend(rep.seam_edges);
        zipped_edges.extend(rep.edge_merges);
        struts.extend(rep.struts);
        vertex_map = fused_through(&vertex_map, &rep.vertex_merges);
    }
    let views = [&KeyView::Direct, &KeyView::Graft(&fin.graft)];
    super::zip::share_points(&mut body, &points, &PointOwners::of(views), tol)?;
    // A pinch keeps one vertex per cone, so lumps that met only there
    // share no edge: each connected piece of a shell becomes a shell.
    let shells: Vec<crate::entity::ShellKey> = body
        .solids()
        .flat_map(|(_, solid)| solid.shells.clone())
        .collect();
    for shell in shells {
        body.movefac(shell)?;
    }
    let mut cone_splits = cones.splits().clone();
    let paired = super::sheets::pair_by_material(&mut body, band, tol)?;
    desc.absorb_pairing(&paired, &mut cone_splits)?;
    seam_edges.extend(paired.edges);
    let mut vertex_merges = desc.vertex_merges();
    let glued_pairs = GluedClasses::of_result(op, &body, (a, b), decls, (&desc, &fin.graft))?;
    let mut discarded = [BTreeSet::new(), BTreeSet::new()];
    // A substituted fragment leaves the result as a discard does.
    for (operand, face) in fin
        .discards
        .iter()
        .map(|r| (r.operand, r.face))
        .chain(substituted.iter().map(|s| (s.operand, s.face)))
    {
        discarded[operand.index()].insert(face);
    }
    let recorded = carried_vertices(
        &body,
        &ledger,
        views,
        &desc,
        ([&discarded[0], &discarded[1]], [&fin.clone_a, &fin.clone_b]),
        band,
    )?;
    let OutputStage {
        points,
        closed,
        merged,
        slivers,
        mut edge_joins,
        mut killed_lineage,
        class_zeros,
    } = finish_output(
        &mut body,
        &mut desc,
        &glued_pairs,
        (&mut seam_edges, &struts, &cut_roots),
        &recorded,
        band,
        tol,
    )?;
    let mut output = output_substitutions(&closed, &merged, &slivers, &edge_joins)?;
    let (contacts, mut coincidences) = carry(
        &body,
        &ledger,
        views,
        &desc,
        [&discarded[0], &discarded[1]],
        [&fin.clone_a, &fin.clone_b],
        band,
    )?;
    let mut read_back = ReadBack::new(|c| output_input_end(c, &ledger, views, &desc, [a, b]));
    coincidences.extend(join_rows(&class_zeros, &read_back));
    share_recorded_points(&mut body, (contacts.records(), &coincidences), views, tol)?;
    let mut split_from = crate::lineage::split_records(&body);
    let (one_cycle, contacts) = contacts
        .read_again(|records| super::one_cycle::one_cycle(&mut body, records, band, tol))?;
    for row in one_cycle.pieces() {
        read_back.minted_edge(row)?;
    }
    // A seam edge that a join ended stays listed, here as after the output
    // stage's joins: the naming reads it as the edge that holds it now.
    seam_edges.divided(&edge_joins, one_cycle.pieces());
    split_from.extend(one_cycle.pieces());
    let gone = one_cycle.joins.iter().map(|j| j.gone);
    crate::lineage::record_killed_lineage(&mut killed_lineage, &split_from, gone);
    joined_over(&one_cycle.joins, &mut output)?;
    edge_joins.extend(&one_cycle.joins);
    let (parted, contacts, stood) = super::slit::part_riders(
        &mut body,
        (&contacts, &points),
        (&mut coincidences, &mut read_back),
        super::slit::kept_material(op, [a, b]),
        band,
        tol,
    )?;
    let lines = parted_body(&parted, &body);
    // Each parted edge now bounds a face of each operand, as a seam does.
    seam_edges.extend(parted.iter().flat_map(|p| [p.kept, p.minted]));
    let (mut contacts, remerge) = merge_after_parting(
        &mut body,
        &parted,
        contacts,
        &seam_edges,
        &mut killed_lineage,
        band,
        tol,
    )?;
    let joined_so_far = Remerge::joins(remerge.as_ref(), &edge_joins);
    let mut apart = divide_cut_apart(
        &mut body,
        &mut contacts,
        &coincidences,
        &mut read_back,
        (&mut seam_edges, &joined_so_far),
        views,
        tol,
    )?;
    let joined = CameFrom::of(
        decls,
        views,
        &desc,
        (&parted, remerge.as_ref()),
        &apart.faces,
    );
    let (merged, output, edge_joins) = Remerge::fold(
        remerge,
        (merged, output, edge_joins),
        &mut coincidences,
        &read_back,
    )?;
    body.sweep_and_close();
    let held = Held::of((&contacts, &coincidences), decls, joined, at_rest);
    let body = apart.or_unread(gate(finished, &held, band, tol))?;
    let joined = held.pieces(&body, band);
    interior_loops?;
    let (graft_vertices, graft_edges, graft_dead_edges, mut graft_faces) = graft_rows(&fin.graft);
    // The naming's face divisions: the cut-ins', then the join's.
    let [mut face_fragments_a, face_fragments_b] =
        pass.face_divisions([&connected.a_fragments, &connected.b_fragments])?;
    let mut discards = fin.discards;
    vertex_merges.extend(&one_cycle.fused)?;
    name_parted(
        &parted,
        &mut graft_faces,
        &mut face_fragments_a,
        &mut cone_splits,
        &mut vertex_merges,
        &mut discards,
    )?;
    name_cut_apart(
        &apart,
        &mut graft_faces,
        &mut face_fragments_a,
        &mut vertex_merges,
    )?;
    let restood = restood_rows(stood);
    let mut clones = [Some(fin.clone_a), Some(fin.clone_b)];
    let clone_of = |operand: Operand| {
        clones[operand.index()]
            .take()
            .unwrap_or_else(|| unreachable!("each operand's clone is asked for once"))
    };
    let lost = super::LostRegions::new(op, &discards, clone_of, lines);
    let mut naming = BooleanNaming {
        a_keys: OperandKeys::Direct,
        b_keys: OperandKeys::Grafted,
        graft_vertices,
        graft_edges,
        graft_dead_edges,
        graft_faces,
        seam_edges: seam_edges.listed,
        vertex_merges,
        merge_groups: merge_rows(&merged, &output)?,
        parted: divisions_of(&parted, &apart.faces),
        substitutions: output.clone(),
        merge_skipped: merged.skipped.clone(),
        face_fragments_a,
        face_fragments_b,
        reduction_contacts,
        discards,
        carved_lineage: fin.carved_lineage,
        fused_tool: None,
        substituted,
        uncut: Vec::new(),
        edge_classes,
        shared_rims,
        rim_chords,
        zipped_edges,
        unread_partners,
        null_copies,
        cone_splits,
        restood,
        edge_joins,
        killed_lineage,
    };
    // Each step's divisions, in the order the two steps made them.
    one_cycle.border_each_piece(&mut naming, &body)?;
    super::cut_apart::restate_discards(&mut naming, &lost, &body, &apart.edges, band)?;
    Ok(BooleanResult::Body(BooleanBody {
        holdings: Holdings::unread(),
        lost,
        dissolved: dissolved(points, &body),
        joined,
        body,
        kind: BooleanResultKind::Seamed,
        naming,
        verdicts: GlueVerdict::of_rows(
            &coincidences,
            &tangent_loci,
            &point_touches,
            &tangent_partings,
        ),
        parted: shown_apart,
        coincidences,
    }))
}

/// **The naming rows of the partings [`super::slit::part_riders`]
/// made.** An end the material parted is held as one copy per wedge, as
/// the zip's per-cone splits are, with how many fusions came before it
/// (`cone_splits`); an end joined to the
/// vertex of the face's loop on its point is fused into it, as the zip
/// fuses a seam pair (`vertex_merges`). The KEY of a face it divided along
/// an edge lying in it descends from the face it was divided off, on that
/// face's side (`graft_faces` for B's, `face_fragments_a` for A's). Which
/// operand faces the piece and the line lie in is [`super::PartedRegions`]'.
///
/// Every parting's line is region that the face it lay in lost, whether or
/// not it divided the face: a discard row whose stretch is the line. A line
/// that leaves the face whole is a slit in it. Which parting of several
/// completes a division is a fact of the order they come in, and not of what
/// the face lost.
///
/// # Errors
///
/// [`BooleanError::LineageRow`] where a row would make a list cycle.
fn name_parted(
    parted: &[super::slit::Parted],
    graft_faces: &mut Vec<(FaceKey, FaceKey)>,
    face_fragments_a: &mut crate::lineage::FaceDivisions,
    cone_splits: &mut crate::lineage::ConeCopies,
    vertex_merges: &mut Fusions,
    discards: &mut Vec<super::DiscardRow>,
) -> Result<(), BooleanError> {
    for p in parted {
        for c in &p.copies {
            cone_splits.push((c.copy, c.end), vertex_merges.rows().len() + c.after)?;
        }
        vertex_merges.extend(&p.fused)?;
        let grafted = graft_faces.iter().find(|&&(_, r)| r == p.face);
        let (operand, face) = match grafted {
            Some(&(from, _)) => (Operand::B, from),
            None => (Operand::A, p.face),
        };
        if let Some(piece) = p.divided {
            match operand {
                Operand::A => face_fragments_a.push((piece, face))?,
                Operand::B => graft_faces.push((face, piece)),
            }
        }
        discards.push(super::DiscardRow {
            operand,
            face,
            region: super::RegionCell::Line(p.kept),
            bordered: vec![super::LostStretch {
                edge: p.kept,
                ends: p.ends,
                reaches: (true, true),
            }],
            bordered_through: Vec::new(),
            boundary_chains: Vec::new(),
        });
    }
    Ok(())
}

/// [`BooleanNaming::restood`] of the partings' `stood`, each vertex made with
/// the dead vertices it stands for.
fn restood_rows(stood: Vec<(VertexKey, Vec<VertexKey>)>) -> BTreeMap<VertexKey, Vec<VertexKey>> {
    stood.into_iter().collect()
}

/// The faces the partings divided off, and those divided where their boundary
/// cut them apart, for the reading of what each holds.
fn divisions_of(
    parted: &[super::slit::Parted],
    apart: &[(FaceKey, FaceKey)],
) -> super::PartedRegions {
    super::PartedRegions::of_divisions(
        parted
            .iter()
            .filter_map(|p| p.divided.map(|piece| (piece, p.face)))
            .chain(apart.iter().copied())
            .collect(),
    )
}

/// **The output stage's last division** ([`super::cut_apart::divide`]),
/// after the merges, which can leave a face that its boundary cuts apart.
/// A piece of a seam edge is a seam edge, and two vertices that a record
/// read on the pieces puts at one point sit on one point key
/// ([`share_recorded_points`]).
///
/// # Errors
///
/// [`super::cut_apart::divide`]'s, and [`share_recorded_points`]'s.
fn divide_cut_apart<T: Decide + AtRestPolicy, F: Fn(Cell) -> Result<End, Unspelled>>(
    body: &mut Body<T>,
    contacts: &mut ContactRecords,
    coincidences: &[crate::Coincidence],
    read_back: &mut ReadBack<F>,
    (seam_edges, joins): (&mut SeamEdges, &[crate::EdgeJoin]),
    views: [&KeyView<'_>; 2],
    tol: Tol,
) -> Result<super::cut_apart::Divided<T>, BooleanError> {
    let band = Band::linear(tol)?;
    let apart = super::cut_apart::divide(body, contacts, read_back, (band, tol))?;
    seam_edges.divided(
        joins,
        apart
            .edges
            .iter()
            .map(|divided| (divided.piece, divided.edge)),
    );
    if !apart.edges.is_empty() {
        share_recorded_points(body, (contacts, coincidences), views, tol)?;
    }
    Ok(apart)
}

/// **The naming rows of the faces divided where their boundary cut them
/// apart** ([`super::cut_apart`]), as [`name_parted`] writes a parting's: the
/// piece descends from the face it was divided off, and of the two vertices
/// joined, one is fused into the other. Two regions that met at a point lost
/// nothing there, so no discard row is written. The rows that
/// there are, of an edge divided, are read on its pieces once the naming is
/// whole ([`super::cut_apart::restate_discards`]).
///
/// # Errors
///
/// [`BooleanError::LineageRow`] where a row would make a list cycle.
fn name_cut_apart<T: Real>(
    apart: &super::cut_apart::Divided<T>,
    graft_faces: &mut Vec<(FaceKey, FaceKey)>,
    face_fragments_a: &mut crate::lineage::FaceDivisions,
    vertex_merges: &mut Fusions,
) -> Result<(), BooleanError> {
    vertex_merges.extend(&apart.fused)?;
    for &(piece, face) in &apart.faces {
        match graft_faces.iter().find(|&&(_, r)| r == face) {
            Some(&(from, _)) => graft_faces.push((from, piece)),
            None => face_fragments_a.push((piece, face))?,
        }
    }
    Ok(())
}

/// `body` as the partings left it, where there were any: the body the lines
/// they parted it along stand in ([`super::LostRegion`]).
fn parted_body<T: Real>(parted: &[super::slit::Parted], body: &Body<T>) -> Option<Arc<Body<T>>> {
    (!parted.is_empty()).then(|| Arc::new(body.clone()))
}

/// The regions of `discards`, a containment fallback's, in the reduction's
/// clones as its cuts left them and in `parted` ([`parted_body`]).
fn fallback_lost<T: Decide + AtRestPolicy>(
    op: BooleanOp,
    red: &BooleanReduction<T>,
    discards: &[super::DiscardRow],
    parted: Option<Arc<Body<T>>>,
) -> super::LostRegions<T> {
    let clone_of = |operand| match operand {
        Operand::A => red.a.clone(),
        Operand::B => red.b.clone(),
    };
    super::LostRegions::new(op, discards, clone_of, parted)
}

/// **The output stage's merge and join, again after the parting**
/// ([`super::slit::part_riders`]). The merge is the op's final stage
/// (`docs/DESIGN.md`, the merge stage), and a parting comes after the
/// output's first one: dividing a face along an edge lying in it can
/// leave pieces the merge glues, a curved wall's run round its period
/// opened along the parted edge among them. And each of the two edges that a
/// parting makes of one can run on past an end into an edge that was there
/// before, where a cut goes on along a line that an earlier one parted.
/// Where anything was parted, the faces are merged again.
///
/// The edges are joined again there, and wherever the result's records tie
/// two vertices on one point ([`crate::edge_join::tied`]): they are in the
/// result's keys only now, so the first join passes such vertices over. The
/// join leaves every vertex a record names, where the first stage leaves
/// those its carry lands records on, and the records are carried onto what
/// was merged and joined with their own citations. The op's rows name its
/// inputs' cells, which no merge moves.
///
/// Of `seam_edges`, one that is gone after this stage stays listed, as the
/// first stage leaves one: a reader of [`BooleanNaming::seam_edges`] follows
/// it to the edge that a join made of it.
///
/// Returns the records, and the second stage where it merged a group or
/// joined an edge.
///
/// # Errors
///
/// The merge's, the description's and the join's, as
/// [`finish_output`]'s; [`BooleanError::CarryRefused`]
/// ([`super::RefusedRow::PartingMerge`]) for a record the carry onto
/// the merged faces cannot place; [`BooleanError::JoinDesync`] for a
/// record landing on two cells the merge minted.
#[allow(clippy::too_many_arguments)] // the stage's inputs, as `finish_output`'s
fn merge_after_parting<T: Decide + AtRestPolicy>(
    body: &mut Body<T>,
    parted: &[super::slit::Parted],
    contacts: ContactRecords,
    seam_edges: &SeamEdges,
    killed_lineage: &mut BTreeMap<EdgeKey, EdgeKey>,
    band: Band,
    tol: Tol,
) -> Result<(ContactRecords, Option<Remerge>), BooleanError> {
    let remerged = !parted.is_empty();
    if !remerged && crate::edge_join::tied(body, &contacts).is_empty() {
        return Ok((contacts, None));
    }
    let split_from = crate::lineage::split_records(body);
    let mut merged = if remerged {
        body.merge_coplanar_faces_unjoined(tol)?
    } else {
        crate::merge_faces::MergeCoplanarOutcome::default()
    };
    crate::lineage::record_killed_lineage(
        killed_lineage,
        &split_from,
        merged
            .groups
            .iter()
            .flat_map(|g| g.killed_edges.iter().copied()),
    );
    describe_minted_edges(body, &seam_edges.listed, &merged, band, tol)?;
    let recorded: BTreeSet<VertexKey> = contacts
        .rows()
        .iter()
        .flat_map(|r| r.record.cells())
        .filter_map(|c| match c {
            Cell::Vertex(v) => Some(v),
            Cell::Edge(_) | Cell::Face(_) => None,
        })
        .collect();
    let (joins, class_zeros) = join_stage(
        body,
        &mut Descendants::default(),
        (&recorded, crate::edge_join::tied(body, &contacts)),
        &split_from,
        killed_lineage,
        band,
        tol,
    )?;
    merged.joins = joins;
    if merged.groups.is_empty() && merged.joins.is_empty() {
        return Ok((contacts, None));
    }
    let lineage = merged.lineage();
    let cells: Vec<[Cell; 2]> = contacts.rows().iter().map(|r| r.record.cells()).collect();
    let landed = crate::contact_records::landings(
        &cells,
        &lineage,
        (&[&*body], &[]),
        &mut crate::contact_records::Confirms::new(1),
        band,
        T::region_lane(),
    )
    .map_err(|refusal| BooleanError::CarryRefused {
        row: super::RefusedRow::PartingMerge,
        refusal,
    })?;
    let mut carried = ContactRecords::default();
    for l in landed {
        // A merge's lineage mints nothing, so no landing reads as a
        // minted meeting: a guard, failing loud.
        if l.minted {
            return Err(BooleanError::JoinDesync {
                what: "a record carried onto the faces merged after the parting landed on two \
                       cells the merge minted",
            });
        }
        carried.push(Cited::new(l.pair, contacts.rows()[l.row].cites.clone()));
    }
    Ok((
        carried,
        Some(Remerge {
            made: if remerged {
                Remade::Merged(merged)
            } else {
                Remade::Joined(merged.joins)
            },
            class_zeros,
        }),
    ))
}

/// What [`merge_after_parting`] did to the body.
enum Remade {
    /// It read every face again: its groups, with the joins after it in
    /// [`MergeCoplanarOutcome::joins`](crate::merge_faces::MergeCoplanarOutcome::joins).
    Merged(crate::merge_faces::MergeCoplanarOutcome),
    /// Nothing was parted, so it read no face and only joined edges: the
    /// output stage's merge stands.
    Joined(Vec<crate::EdgeJoin>),
}

/// **What the merge after the parting made** ([`merge_after_parting`]),
/// and the class Zeros its joins acted on ([`join_rows`]).
struct Remerge {
    made: Remade,
    class_zeros: Vec<crate::edge_join::ClassZero>,
}

/// The output stage's naming rows: its merge, its substitutions and its
/// joins ([`BooleanNaming`]).
type OutputRows = (
    crate::merge_faces::MergeCoplanarOutcome,
    crate::lineage::Substitutions,
    Vec<crate::EdgeJoin>,
);

impl Remerge {
    /// Every join up to here, in the order made: `first`, the output stage's,
    /// then `remerge`'s.
    fn joins(remerge: Option<&Self>, first: &[crate::EdgeJoin]) -> Vec<crate::EdgeJoin> {
        let after = remerge.map_or(&[][..], |remerge| match &remerge.made {
            Remade::Merged(merged) => &merged.joins,
            Remade::Joined(joins) => joins,
        });
        [first, after].concat()
    }

    /// The groups that it merged.
    fn groups(&self) -> &[crate::merge_faces::MergedGroup] {
        match &self.made {
            Remade::Merged(merged) => &merged.groups,
            Remade::Joined(_) => &[],
        }
    }

    /// `first`, the output stage's rows, with the merge after the
    /// parting's after them where it ran ([`Self::after`]); the rows of
    /// the class Zeros its joins acted on ([`join_rows`]), read by the
    /// op's read-back as the parting left it, added to `coincidences`.
    ///
    /// # Errors
    ///
    /// As [`Self::after`].
    fn fold<F: Fn(Cell) -> Result<End, Unspelled>>(
        remerge: Option<Self>,
        (merged, mut output, mut joins): OutputRows,
        coincidences: &mut Vec<crate::Coincidence>,
        read_back: &ReadBack<F>,
    ) -> Result<OutputRows, BooleanError> {
        let Some(remerge) = remerge else {
            return Ok((merged, output, joins));
        };
        coincidences.extend(join_rows(&remerge.class_zeros, read_back));
        let merged = remerge.after(merged, &mut output, &mut joins)?;
        Ok((merged, output, joins))
    }

    /// The output stage's naming rows with this stage's after them:
    /// `first`'s groups, each one this stage absorbed or kept again
    /// folded into this stage's group, so each live face's group names
    /// every face it holds; `output`'s substitutions, then this stage's
    /// ([`output_substitutions`]); `joins`, then this stage's. The skips
    /// are this stage's where it read the faces again.
    ///
    /// # Errors
    ///
    /// [`BooleanError::LineageRow`] at the first row the substitutions
    /// refuse.
    fn after(
        self,
        first: crate::merge_faces::MergeCoplanarOutcome,
        output: &mut crate::lineage::Substitutions,
        joins: &mut Vec<crate::EdgeJoin>,
    ) -> Result<crate::merge_faces::MergeCoplanarOutcome, BooleanError> {
        let merged = match self.made {
            Remade::Merged(merged) => merged,
            Remade::Joined(made) => {
                let none = crate::merge_faces::MergeCoplanarOutcome::default();
                output.extend(&output_substitutions(&[], &none, &[], &made)?)?;
                joins.extend(made);
                return Ok(first);
            }
        };
        output.extend(&output_substitutions(&[], &merged, &[], &merged.joins)?)?;
        joins.extend(merged.joins.iter().copied());
        let mut earlier = first.groups;
        let mut groups = Vec::new();
        for mut g in merged.groups {
            let (into, rest): (Vec<_>, Vec<_>) = earlier
                .into_iter()
                .partition(|f| f.kept == g.kept || g.absorbed.contains(&f.kept));
            earlier = rest;
            for f in into.into_iter().rev() {
                g.absorbed.splice(0..0, f.absorbed);
                g.killed_edges.splice(0..0, f.killed_edges);
                g.rings_made.splice(0..0, f.rings_made);
                g.killed_vertices.splice(0..0, f.killed_vertices);
            }
            groups.push(g);
        }
        earlier.extend(groups);
        Ok(crate::merge_faces::MergeCoplanarOutcome {
            groups: earlier,
            joins: Vec::new(),
            skipped: merged.skipped,
            pending: merged.pending,
        })
    }
}

/// `map` with each vertex on either side read as the vertex a zip's
/// fusions `(dead, kept)` left in its place.
fn fused_through(map: &SeamCorrespondence, merges: &Fusions) -> SeamCorrespondence {
    let mut out = SeamCorrespondence::new();
    for (&a, bs) in map {
        out.entry(merges.survivor(a))
            .or_default()
            .extend(bs.iter().map(|&b| merges.survivor(b)));
    }
    out
}

/// **Which pass of the pipeline runs** ([`boolean_pipeline`]).
pub(super) enum Pass<'a> {
    /// The caller's operands, which the no-crossings sphere scan may
    /// cut in.
    First,
    /// The re-entry over the cut operands, with what the cut-ins made in
    /// each: they divided faces and split arcs before the join did, so a
    /// cell of the op's input is read through both
    /// ([`Descendants::cut_fragments`], [`Descendants::arcs`]). It cuts
    /// nothing in: a cut-in's meridian runs through its circle's two
    /// crossings, so cut operands that meet in no crossing are a loud
    /// invariant failure rather than a loop.
    CutIn(&'a CutsPerOperand),
}

/// **The operands an op was given, as [`Held::apart_at_rest`] asks them.** A
/// cut-in divides their faces, so a pass that carries one
/// ([`Pass::CutIn`]) has none to give: [`Pass::uncut`] alone makes one.
mod uncut {
    use super::{Body, Operand, Pass, Real};

    #[derive(Clone, Copy)]
    pub(in crate::boolean) struct Uncut<'a, T: Real>([&'a Body<T>; 2]);

    impl Pass<'_> {
        /// `operands`, this pass's own, where nothing has cut them in.
        pub(in crate::boolean) fn uncut<'a, T: Real>(
            &self,
            operands: [&'a Body<T>; 2],
        ) -> Option<Uncut<'a, T>> {
            match self {
                Self::First => Some(Uncut(operands)),
                Self::CutIn(_) => None,
            }
        }
    }

    impl<'a, T: Real> Uncut<'a, T> {
        pub(in crate::boolean) fn of(&self, side: Operand) -> &'a Body<T> {
            self.0[side.index()]
        }
    }
}
use uncut::Uncut;

impl Pass<'_> {
    /// Each operand's face divisions: the cut-ins', then `join`'s.
    fn face_divisions(
        &self,
        join: [&crate::lineage::FaceDivisions; 2],
    ) -> Result<[crate::lineage::FaceDivisions; 2], BooleanError> {
        let [a, b] = join;
        let cut = |s: usize| match self {
            Self::First => &[][..],
            Self::CutIn(cuts) => &cuts[s].divisions[..],
        };
        Ok([
            crate::lineage::FaceDivisions::from_rows(cut(0).iter().chain(a.rows()).copied())?,
            crate::lineage::FaceDivisions::from_rows(cut(1).iter().chain(b.rows()).copied())?,
        ])
    }
}

/// What the pipeline reaches through its join ([`through_the_join`]).
pub(super) enum Joined<T: crate::props::AtRestPolicy> {
    /// The pipeline's answer, reached without a join to finish: the
    /// no-crossings path (the cut-in or the containment fallback).
    Answered(Box<BooleanResult<T>>),
    /// The join, done: the reduction with both operands as it leaves
    /// them, every null edge killed, what it completed (never empty),
    /// and the interior-loop verdict, which the pipeline raises on the
    /// built body.
    Connected {
        /// The reduction, its operands joined.
        red: Box<BooleanReduction<T>>,
        /// The completed polygons and the fragments the join made.
        connected: Box<super::join::Connected>,
        /// The interior-loop guard's answer ([`guard_refusal`]), not yet raised.
        interior_loops: Result<(), BooleanError>,
        /// The declarations the pipeline ran on: the caller's, and the
        /// pairs the glue door decided ([`super::glue`]).
        decls: Box<Glue<T>>,
    },
}

/// **The pipeline through its join**: the glue door over the caller's
/// declarations `decls`, the reduction, then the no-crossings path where
/// there is no null pair, and otherwise the join.
/// [`boolean_pipeline`] finishes what it returns, and the test hook
/// that stops at the join (`boolean::through_the_join`) reads it, so
/// the two run one sequence. A cut-in re-enters ([`Pass::CutIn`]) with
/// the caller's declarations, and the glue door reads the cut operands
/// afresh.
///
/// # Errors
///
/// The reduction's, the no-crossings path's and the join's refusals.
///
/// The reduction sweeps by `strategy`.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
pub(super) fn through_the_join<T: Decide + Bounds + crate::props::AtRestPolicy>(
    op: BooleanOp,
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    decls: &Glue<T>,
    strategy: SweepStrategy,
    pass: &Pass<'_>,
    tol: Tol,
) -> Result<Joined<T>, BooleanError> {
    let band = Band::linear(tol)?;
    let glued = super::glue::decided_glue(a, b, decls, band)?;
    let mut red = super::boolean_reduce_declared_strategy(op, a, b, &glued, strategy, tol)?;

    if red.null_pairs.is_empty() {
        if !red.null_edges.is_empty() {
            return Err(BooleanError::ClassificationInvariant {
                what: "null edges without pairs reached the op",
            });
        }
        let Some(at_rest) = pass.uncut([a.body(), b.body()]) else {
            return Err(BooleanError::ClassificationInvariant {
                what: "cut-in sphere operands still produced no crossings",
            });
        };
        // M5 S13, the containment-fallback cut-in. Before any vertex
        // is probed, the curved-EXTENT scan certifies the sphere class
        // structurally: every sphere's true extent (center ± r) is
        // consulted against every face of the other
        // operand — exact structure and certified enclosures, never a
        // sampled normal. Three outcomes:
        //
        // - **no escape**: the boundaries are certified disjoint
        //   (sphere-involved pairs), or meet only across a verified
        //   `Rest` pair, which touches without overlapping
        //   ([`Exempt::Rest`]), so the vertex-probe fallback's
        //   whole-shell answer is sound — proceed.
        // - **escape** (a sphere definitely leaves the other solid
        //   through a plane face — the S12 finding's
        //   poking-but-not-crossing shape — or two sphere faces cross
        //   in a circle no edge reaches): the operand is CUT IN —
        //   the face holding each circle is cut along its chart's
        //   meridian through the circle ([`SphereCutIn`]), one cut per
        //   circle, and the pipeline re-enters once; the ordinary crossing layer then
        //   finds the section circles and the carried lane joins them
        //   exactly on the section value's circle. Both spheres
        //   of a crossing pair are cut in, so the circle lands as
        //   chords on both and neither keeps it as a ring.
        // - **uncertifiable** (a pair the section certificate refuses,
        //   a circle it does not place inside one face, sphere faces
        //   meeting other than across a verified `Rest`, tangency,
        //   boundary-grazing circles, a cut its face cannot take):
        //   typed refusal — the S12 silence never re-opens.
        let (cut_ins, otherwise) = match no_crossings_pass(a, b, &red, band)? {
            NoCrossings::Certified(deferred) => {
                return fallback(op, &mut red, (a, b), at_rest, &glued, deferred, band, tol)
                    .map(|result| Joined::Answered(Box::new(result)));
            }
            NoCrossings::CutIn { cut_ins, otherwise } => (cut_ins, otherwise),
        };
        let (mut a2, mut b2) = (a.body().clone(), b.body().clone());
        // A cut-in the section pass asked for an interior loop
        // ([`interior_cuts`]) that cannot be made answers the section
        // pass's refusal; an escalation answers as itself.
        let cuts = match (
            cut_in_made(apply_cut_ins(&mut a2, &mut b2, &cut_ins, band, tol))?,
            otherwise,
        ) {
            (Ok(cuts), _) => cuts,
            (Err(e), None) => return Err(e),
            (Err(_), Some(refusal)) => return Err(refusal),
        };
        let result = reenter_cut_in(op, (&a2, &b2), decls, strategy, &cuts, tol)?;
        return Ok(Joined::Answered(Box::new(result)));
    }

    let pairs = crossings_section_pairs(a, b, &red, &glued, band);
    let first_refusing = |pairs: &[PairOutcome]| pairs.iter().position(|p| p.verdict.is_err());
    // An interior loop the guard proves on a sphere face is cut in as
    // the no-crossings path cuts one in ([`interior_cuts`]), and the
    // pipeline re-enters once on the cut operands ([`Pass::CutIn`]).
    // Where the cut-in cannot be made the pipeline goes on, and the
    // guard's refusal is raised on the built body as it would be. A
    // decision of the cut-in's in band escalates as itself: the guard's
    // refusal stands for a cut that cannot be made, not for one the
    // band could not read.
    if matches!(pass, Pass::First)
        && let Ok(pairs) = &pairs
        && first_refusing(pairs).is_some()
    {
        let cut_ins = cut_in_made(interior_cuts::cut_ins(a, b, pairs, &red.sections, band))?
            .ok()
            .flatten();
        let cut_ins = match cut_ins {
            Some(cut_ins) => {
                interior_cuts::closing_meridians((a, b), cut_ins, &event_pairs(&red), band)?
            }
            None => None,
        };
        if let Some(cut_ins) = cut_ins {
            let (mut a2, mut b2) = (a.body().clone(), b.body().clone());
            if let Ok(cuts) = cut_in_made(apply_cut_ins(&mut a2, &mut b2, &cut_ins, band, tol))? {
                let reentered = reenter_cut_in(op, (&a2, &b2), decls, strategy, &cuts, tol);
                return reentered.map(|result| Joined::Answered(Box::new(result)));
            }
        }
    }

    // `shell_witness::complex_side` rests on this refusal: the join and the
    // finish read the side of a complex that such a loop may cross.
    let interior_loops = pairs.and_then(|pairs| match first_refusing(&pairs) {
        None => Ok(()),
        Some(i) => Err(guard_refusal(op, &pairs[i])),
    });
    // The join carves both reduction operands through the Euler
    // operators; one scope per operand body, and what certifies the
    // result is `gate` below, over the body they are finished into.
    // The pair is guardless because the join takes the whole
    // reduction — `BooleanReduction::enter_join_surgery` carries the
    // argument — and `red` is a local of this pipeline, so a refusal
    // on the way drops it.
    red.enter_join_surgery();
    let uncut = match interior_loops {
        Ok(()) => UncutLoops::Excluded,
        Err(_) => UncutLoops::Possible,
    };
    let connected = bool_connect(&mut red, a, b, uncut, band, tol).and_then(|mut c| {
        c.fates = super::fate::cut(
            &mut red,
            [&mut c.a_fragments, &mut c.b_fragments],
            band,
            tol,
        )?;
        Ok(c)
    });
    red.leave_join_surgery(connected.is_ok());
    let connected = connected?;
    if connected.completed.is_empty() {
        return Err(BooleanError::JoinDesync {
            what: "null pairs joined into no completed polygon",
        });
    }
    Ok(Joined::Connected {
        red: Box::new(red),
        connected: Box::new(connected),
        interior_loops,
        decls: Box::new(glued.into_owned()),
    })
}

/// **A cut-in's making, read the one way both paths read it**: the
/// cut-in, or `Ok(Err(_))` where it cannot be made, which leaves the
/// caller's refusal standing (the section pass's on the no-crossings
/// path, the interior-loop guard's on the crossings path). A decision
/// of the cut-in's own in band escalates as itself, a cap that ran out
/// reading the loop's section refuses as itself ([`spent_section`]), and
/// a kernel fault ([`BooleanError::ClassificationInvariant`]) is raised as
/// itself: a refusal standing in for any of them would hide it.
///
/// # Errors
///
/// [`BooleanError::Escalated`], [`spent_section`]'s refusal and
/// [`BooleanError::ClassificationInvariant`], as the cut-in raised them.
fn cut_in_made<C>(made: Result<C, BooleanError>) -> Result<Result<C, BooleanError>, BooleanError> {
    match made {
        Ok(cut) => Ok(Ok(cut)),
        Err(
            e @ (BooleanError::Escalated(..)
            | BooleanError::ClassificationInvariant { .. }
            | BooleanError::GermSectionUnbuilt { .. }),
        ) => Err(e),
        Err(e) => Ok(Err(e)),
    }
}

/// **The pipeline re-entered once on cut-in operands** `a2` and `b2`
/// ([`Pass::CutIn`]): the output stage closes every cut
/// ([`super::slit`]), each row's cells read back to the op's inputs
/// ([`respell_through_cuts`]), and no row reads a cut as an edge.
///
/// # Errors
///
/// The re-entered op's refusals, and the respelling's.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
fn reenter_cut_in<T: Decide + Bounds + crate::props::AtRestPolicy>(
    op: BooleanOp,
    (a2, b2): (&Body<T>, &Body<T>),
    decls: &Glue<T>,
    strategy: SweepStrategy,
    cuts: &CutsPerOperand,
    tol: Tol,
) -> Result<BooleanResult<T>, BooleanError> {
    // The re-entry's operands are not finished (the cut-ins leave
    // joinable vertices), but they hold tiers 1 and 2: cut from
    // finished operands by an operator that keeps both. A finding
    // here is a kernel defect.
    for (what, body) in [("A", a2), ("B", b2)] {
        debug_assert_eq!(
            crate::validate_closed(body),
            Ok(()),
            "cut-in operand {what} fails tier 1 or 2, though the cut that made it keeps \
             both on a finished operand (kernel bug)"
        );
    }
    #[cfg(any(test, feature = "test-support"))]
    crate::note_cut_ins(cuts.each_ref().map(|m| m.edges.len()));
    let band = Band::linear(tol)?;
    // The cut operands are other bodies than the caller's, with boxes of
    // their own.
    let (a2, b2) = (Indexed::fresh(a2, band), Indexed::fresh(b2, band));
    let mut result = boolean_pipeline(op, &a2, &b2, decls, strategy, Pass::CutIn(cuts), tol)?;
    if let BooleanResult::Body(out) = &mut result {
        // A row names the cells of the op's inputs, not of the
        // cut operands ([`crate::coincidence`]), through the one
        // door ([`spell`]).
        respell_through_cuts(&mut out.coincidences, cuts)?;
        out.respell_face_pairs(|operand, face| {
            match cuts[operand.index()].input_cell(Cell::Face(face)) {
                Cell::Face(f) => Ok(f),
                Cell::Edge(_) | Cell::Vertex(_) => Err(BooleanError::JoinDesync {
                    what: "a cut operand's face lies in no face of the op's input",
                }),
            }
        })?;
        name_the_inputs_edges(&mut out.naming, cuts);
    }
    Ok(result)
}

/// **The operand edges that `naming`'s rows name, read back from the cut
/// operands to the op's inputs** ([`ChartCuts::input_cell`]): a row on a piece
/// that a cut's end split off an input's edge is on that edge, and a row on a
/// cut's own edge goes, since the output stage closed every cut and that edge
/// runs in a face.
///
/// Three tables stay in the cut clone's keys, which no reader takes for an
/// operand's:
/// - [`BooleanNaming::null_copies`] and [`BooleanNaming::unread_partners`] hold
///   vertices alone. A cut's end is a vertex on an edge's inside, as the
///   reduction itself makes one wherever the other operand crosses an edge.
/// - [`BooleanNaming::reduction_contacts`] can hold a face that a cut made, with
///   a vertex on it. The naming reads its vertex pairs and nothing else.
fn name_the_inputs_edges(naming: &mut BooleanNaming, cuts: &CutsPerOperand) {
    // Every field by name, so that a list added to the naming is placed here too.
    let BooleanNaming {
        a_keys: _,
        b_keys: _,
        graft_vertices: _,
        graft_edges: _,
        graft_dead_edges: _,
        graft_faces: _,
        seam_edges: _,
        vertex_merges: _,
        merge_groups: _,
        parted: _,
        substitutions: _,
        merge_skipped: _,
        face_fragments_a: _,
        face_fragments_b: _,
        reduction_contacts: _,
        discards: _,
        substituted: _,
        uncut: _,
        edge_classes,
        shared_rims,
        rim_chords,
        zipped_edges: _,
        unread_partners: _,
        null_copies: _,
        restood: _,
        cone_splits: _,
        edge_joins: _,
        killed_lineage: _,
        carved_lineage: _,
        fused_tool: _,
    } = naming;
    let input = |operand: Operand, edge: &mut EdgeKey| {
        let Cell::Edge(of) = cuts[operand.index()].input_cell(Cell::Edge(*edge)) else {
            return false;
        };
        *edge = of;
        true
    };
    edge_classes.retain_mut(|row| input(row.operand, &mut row.edge));
    shared_rims.retain_mut(|row| input(Operand::A, &mut row.a) && input(Operand::B, &mut row.b));
    rim_chords.retain_mut(|row| input(row.operand, &mut row.edge));
    // Sorted by key, and two pieces of one edge can share one other edge's line.
    edge_classes.sort_unstable();
    shared_rims.sort_unstable();
    shared_rims.dedup();
}

/// **The crossings path's guard for the interior-loop class: the
/// section certificate, per pair** ([`super::section_cert`], whose
/// module docs carry the argument).
///
/// Every undeclared cross-operand pair whose certified boxes overlap,
/// where either face is not a plane, is classified and certified. A GLUED pair is exempt: its contact is
/// the carrier the glue door verified, which the covered rungs walk along its edges. The
/// first refusing pair, in arena order (A's faces, then B's), refuses
/// the operation as the operand gate refuses a pair with no arm —
/// [`BooleanError::CurvedPairUnsupported`] with the op named — and its
/// `face` is the pair's A face when that face is curved, else its B
/// face.
///
/// Decided on the unmutated reduction and raised on the built body,
/// so every refusal the join and the build meet first stands verbatim.
/// It is raised after `gate`, whose tiers hold for a correct surgery
/// whatever the classification.
///
/// A pair whose section's reading ran out of a cap is no pair with no
/// arm: it refuses as its section does ([`spent_section`]).
fn guard_refusal(op: BooleanOp, p: &PairOutcome) -> BooleanError {
    if let Err(SectionRefusal::Spent(cap)) = p.verdict {
        return spent_section((p.a_face, p.a_kind), (p.b_face, p.b_kind), cap);
    }
    let (operand, face, kind, other_face, other_kind) = p.named();
    BooleanError::CurvedPairUnsupported {
        op: Some(op),
        site: super::PairRefusalSite::InteriorLoopGuard,
        operand,
        face,
        kind,
        other_face,
        other_kind,
    }
}

/// **A face pair whose section's reading ran out of the cap `cap`**, A's
/// face then B's with their kinds: the refusal the join gives a germ pair
/// whose held section refused so, standing and told by the cap
/// ([`BooleanError::GermSectionUnbuilt`]).
pub(super) fn spent_section(
    (a_face, a_kind): (FaceKey, geom::SurfaceKind),
    (b_face, b_kind): (FaceKey, geom::SurfaceKind),
    cap: geom_core::work::RanOut,
) -> BooleanError {
    BooleanError::GermSectionUnbuilt {
        a_face,
        a_kind,
        b_face,
        b_kind,
        why: super::SectionUnbuilt::Refused(geom_brep::SectionError::Spent(cap)),
    }
}

/// **The crossings path's section pairs**, as the interior-loop guard
/// reads them: the reduction's sections and events, the glued pairs
/// exempt, every pair walked.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
fn crossings_section_pairs<T: Decide + Bounds + crate::props::AtRestPolicy>(
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    red: &BooleanReduction<T>,
    decls: &Glue<T>,
    band: Band,
) -> Result<Vec<PairOutcome>, BooleanError> {
    let events = event_pairs(red);
    let glued: Vec<(FaceKey, FaceKey)> = decls
        .pairs
        .iter()
        .map(|d| (d.a, d.b))
        .chain(red.point_touches.iter().copied())
        .collect();
    section_pairs(
        a,
        b,
        &red.sections,
        band,
        SectionPath::Crossings,
        Exempt::Glued(&glued),
        |fa, fb| events.contains(&(fa, fb)),
        false,
    )
}

/// **W2's verdict per face, asked once.** Keyed by the operand as well
/// as the face: the two operands' arenas mint their keys independently,
/// so A's face and B's face can share a key. (The map keys the operand
/// as "is B", `Operand` carrying no order.)
#[derive(Default)]
pub(in crate::boolean) struct ChartCache(
    BTreeMap<(bool, FaceKey), crate::kept_reading::Kept<Result<Sheet, BooleanError>>>,
);

impl ChartCache {
    /// Does `operand`'s `face` of `body` lift to one sheet — does every
    /// closed curve in its interior lift to a closed curve with zero
    /// winding (W2's premise)? Asked only of a cylinder, cone or torus
    /// face: no section arm marks a component essential on a plane, a
    /// sphere or a spline, and a plane and a sphere carry no essential
    /// curve at all. Read off the loop walk
    /// ([`crate::pcurves::loop_windings`]), [`Sheet::One`] when
    ///
    /// 1. every loop off the chart's singular set (a cone's apex) winds
    ///    the identity,
    /// 2. at most one loop meets that set, and
    /// 3. a cone face's corners lie on one nappe
    ///    ([`crate::offset_nappe::face_nappe`]).
    ///
    /// **Why that is enough.** Its premises: `int F` is the face less
    /// its edges, seams included, because the sweep examines every edge
    /// of `F` against `G`, a seam's two halves among them, so a section
    /// crossing any edge carries an event (L1, premise S); and `F`
    /// carries no lone-vertex loop, which [`pair_verdict`] refuses
    /// (`Refusal::LoneVertex`) before W2 is asked, so every loop the walk
    /// reads is a cycle. Then, on
    /// a cylinder or a cone a closed curve `γ` off the apex winds by its
    /// class in the first homology of the carrier less the apex, and `γ`
    /// in `int F` is homologous there to a sum over every boundary
    /// circle of `F` but one, and over a small circle about the apex
    /// where `int F` holds it: `F` is planar, since it lies on a planar
    /// carrier. Each loop off the apex lies off it, so its term is its
    /// winding, zero by (1); the loop through the apex, if any, is the
    /// one left out (2); and an apex in `int F` sits on no loop, so the
    /// sum over all of them would be ±1, which (1) excludes. The nappe
    /// clause excludes a loop that crosses the apex inside an edge,
    /// whose term is not its walk's winding. A pinched face (two sectors
    /// meeting at the apex) reads the same of each sector. A torus has
    /// no singular set, and (1) is enough while its face is planar, as a
    /// face its seams cut open is.
    ///
    /// A walk that refuses for a numerical or unbuilt reason is
    /// [`Sheet::Unread`], never `Not`.
    ///
    /// # Errors
    ///
    /// [`BooleanError::ClassificationInvariant`] for a torn face
    /// ([`WalkRefusal::Torn`]: a state the at-rest pass refuses) or one
    /// the walk cannot be asked of, and for a face on a plane, a sphere
    /// or a spline, which no section arm asks about.
    pub(in crate::boolean) fn describes<T: crate::props::AtRestPolicy>(
        &mut self,
        operand: Operand,
        body: &Body<T>,
        face: FaceKey,
        surface: &geom::Surface<T>,
        band: Band,
    ) -> Result<Sheet, BooleanError> {
        let kept = self.0.entry((operand == Operand::B, face)).or_default();
        kept.get(|| one_sheet(body, face, surface, band)).clone()
    }
}

/// [`ChartCache::describes`]'s reading, uncached.
fn one_sheet<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Sheet, BooleanError> {
    use geom::Surface as S;
    match surface {
        S::Cylinder { .. } | S::EllipticCylinder { .. } | S::Cone(_) | S::Torus { .. } => {}
        S::Plane { .. }
        | S::Sphere { .. }
        | S::Spheroid { .. }
        | S::Spindle { .. }
        | S::Nurbs(_)
        | S::Approx(_) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "the section certificate's W2 was asked of a face on a plane, a sphere, \
                       a spheroid, a spindle sheet or a spline, on which no section arm marks a component \
                       essential",
            });
        }
    }
    let torn = || BooleanError::ClassificationInvariant {
        what: "an operand face's loop walk reads it torn (a stale key, an edge with no carrier, \
               a missing or misstated row, a row that is not its edge's on the face, or a walk \
               that does not close), which the at-rest pass refuses",
    };
    let loops = match crate::pcurves::loop_windings(body, face, surface, band) {
        Ok(loops) => loops,
        Err(e) => {
            return match walk_refusal(&e) {
                WalkRefusal::Torn => Err(torn()),
                WalkRefusal::Unread => Ok(Sheet::Unread),
                WalkRefusal::NotRaised => Err(BooleanError::ClassificationInvariant {
                    what: "W2's loop walk answered a refusal only the chart description or the \
                           at-rest pass raises",
                }),
            };
        }
    };
    if !loops_lift(&loops) {
        return Ok(Sheet::Not);
    }
    if matches!(surface, S::Cone(_)) {
        use crate::offset_nappe::NappeRefusal;
        match crate::offset_nappe::face_nappe_reading(body, face, band) {
            Ok(_) => {}
            Err(NappeRefusal::Straddles { .. }) => return Ok(Sheet::Not),
            Err(NappeRefusal::Escalated(_)) => return Ok(Sheet::Unread),
            Err(NappeRefusal::Stale) => return Err(torn()),
        }
    }
    Ok(Sheet::One)
}

/// How [`ChartCache::describes`] reads a refusal of the loop walk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WalkRefusal {
    /// The face is not what its rest certificate says: a kernel defect.
    Torn,
    /// A numerical or unbuilt refusal: W2 reads nothing of the face.
    Unread,
    /// A refusal [`crate::pcurves::loop_windings`] never returns: only
    /// the at-rest pass raises it.
    NotRaised,
}

/// [`WalkRefusal`] of `e`, matched whole so a new refusal is read here
/// before it is folded anywhere. A certification refusal is torn where
/// it says the stored rows are not the face's (a malformed or misstated
/// row, a span or a winding past its gate, a carrier decided off its
/// chart: a definite contradiction the kernel holds), and unread where
/// it is a precision limit, a lane not built or a read in band (a
/// carrier at a pose where its chart holds no curve of its kind, D3): a
/// face whose rows are not owed (`pcurves::not_owed`) is legal at rest,
/// and its fresh derivation can meet one. An incidence refusal is read
/// by the one classifier ([`geom_brep::IncidenceRead::of`]) and its one
/// policy ([`geom_brep::IncidenceRead::is_definite`]), as its ending is.
fn walk_refusal(e: &crate::pcurves::PcurveMintError) -> WalkRefusal {
    use crate::pcurves::PcurveMintError as M;
    match e {
        M::Stale { .. }
        | M::PendingChart { .. }
        | M::NoCarrier { .. }
        | M::LoopDiscontinuity { .. }
        | M::LoopNotClosed { .. }
        | M::MissingCache { .. }
        | M::RowInterval { .. } => WalkRefusal::Torn,
        M::Escalated { .. }
        | M::NetStretchUndecided { .. }
        | M::SingularTurn { .. }
        | M::JointWithoutRoom { .. }
        | M::FitGap { .. }
        | M::Band(_) => WalkRefusal::Unread,
        M::Unminted { .. } => WalkRefusal::NotRaised,
        M::Certify { error, .. } => walk_certify_refusal(error),
    }
}

/// [`walk_refusal`] of a certification refusal.
fn walk_certify_refusal(error: &geom_brep::PcurveCertifyError) -> WalkRefusal {
    use geom_brep::PcurveCertifyError as C;
    match error {
        // By the one incidence policy: a definite read (decided off, or a
        // margin that could not be read) is torn, a read in band unread.
        C::Incidence(refusal) if refusal.read().is_definite() => WalkRefusal::Torn,
        C::Incidence(_) => WalkRefusal::Unread,
        C::ChartRow { .. }
        | C::ImageMismatch { .. }
        | C::ChannelKindMismatch { .. }
        | C::WindingMismatch { .. }
        | C::FittedCertificate { .. }
        | C::IntervalNotForward
        | C::AzimuthPeriodExceeded
        | C::TubePeriodExceeded => WalkRefusal::Torn,
        C::UnsupportedChart { .. }
        | C::IsoUnsupported { .. }
        | C::ChartWindingUnsupported
        | C::NoGeneralLane { .. }
        | C::SectorRefused { .. }
        | C::FittedLaneUnsupported { .. }
        | C::FittedGradeAtClosedFormDoor { .. }
        | C::CarrierDomain(_)
        | C::PlacementTurnsExceeded
        | C::CarrierEnclosure(_)
        | C::ResidualExceeded { .. }
        | C::MissLocated { .. }
        | C::FittedLimb { .. }
        | C::WallImage(_)
        | C::FittedEscalated { .. }
        | C::Escalated { .. }
        | C::Band(_) => WalkRefusal::Unread,
    }
}

/// Clauses (1) and (2) of [`ChartCache::describes`]: every loop off the
/// singular set winds the identity, and at most one loop meets it.
pub(in crate::boolean) fn loops_lift(loops: &[crate::pcurves::ChartWinding]) -> bool {
    loops.iter().filter(|l| l.singular).count() <= 1 && loops.iter().all(|l| l.singular || l.zero)
}

/// Which path a section scan serves; the two differ in which pairs
/// they examine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::boolean) enum SectionPath {
    /// The crossings path: every pair with a face that is not a plane.
    Crossings,
    /// The no-crossings fallback: every pair with a face that is not a
    /// plane, except a sphere against a face [`section_pass_takes`]
    /// does not take (a plane, a sphere, a spindle or an approximated
    /// face) — those are the extent scan's ([`sphere_extent_scan`]),
    /// which runs first and keeps its cut-in. A sphere against a
    /// cylinder, an elliptic cylinder, a torus, a cone or a NURBS face is
    /// certified here: none is ever an escape face, so the
    /// scan's only question of the pair is disjointness, and with no
    /// event anywhere "every component cleared" is disjointness.
    Fallback,
}

impl SectionPath {
    fn scope<T: Real>(self, x: &geom::Surface<T>, y: &geom::Surface<T>) -> bool {
        use geom::Surface as S;
        let curved = |s: &geom::Surface<T>| !matches!(s, S::Plane { .. });
        let sphere = |s: &geom::Surface<T>| matches!(s, S::Sphere { .. });
        let scanned =
            (sphere(x) && !section_pass_takes(y)) || (sphere(y) && !section_pass_takes(x));
        (curved(x) || curved(y)) && !(self == Self::Fallback && scanned)
    }

    /// Is `s` a face this path's refusal names?
    fn names<T: Real>(self, s: &geom::Surface<T>) -> bool {
        self.scope(s, s)
    }
}

/// **The kinds whose pairs with a sphere the section pass certifies on
/// the no-crossings path**, rather than the extent scan
/// ([`sphere_extent_scan`]): none is ever an escape face, so the scan's
/// only question of the pair is disjointness, which the pass answers per
/// face pair.
fn section_pass_takes<T: Real>(s: &geom::Surface<T>) -> bool {
    use geom::Surface as S;
    match s {
        S::Cylinder { .. }
        | S::EllipticCylinder { .. }
        | S::Torus { .. }
        | S::Cone(_)
        | S::Nurbs(_) => true,
        S::Plane { .. }
        | S::Sphere { .. }
        | S::Spheroid { .. }
        | S::Spindle { .. }
        | S::Approx(_) => false,
    }
}

/// One pair's certificate outcome.
#[derive(Clone, Debug)]
pub(in crate::boolean) struct PairOutcome {
    /// The pair's face of A.
    pub a_face: FaceKey,
    /// Its kind.
    pub a_kind: geom::SurfaceKind,
    /// The pair's face of B.
    pub b_face: FaceKey,
    /// Its kind.
    pub b_kind: geom::SurfaceKind,
    /// A's face is one the path names in its refusal.
    pub a_named: bool,
    /// Each component's witness, or the pair's refusal.
    pub verdict: Result<Vec<super::section_cert::Cleared>, super::section_cert::Refusal>,
}

impl PairOutcome {
    /// `(operand, face, kind, other_face, other_kind)`, the named face
    /// first.
    fn named(
        &self,
    ) -> (
        Operand,
        FaceKey,
        geom::SurfaceKind,
        FaceKey,
        geom::SurfaceKind,
    ) {
        if self.a_named {
            (
                Operand::A,
                self.a_face,
                self.a_kind,
                self.b_face,
                self.b_kind,
            )
        } else {
            (
                Operand::B,
                self.b_face,
                self.b_kind,
                self.a_face,
                self.a_kind,
            )
        }
    }
}

/// Does the face, which the caller read out of `body`, carry a
/// lone-vertex loop?
#[track_caller]
fn has_lone_vertex<T: Real>(body: &Body<T>, face: FaceKey) -> bool {
    let view = body.proven_face(face);
    view.loops()
        .any(|(_, l, _)| matches!(l.boundary, LoopBoundary::Empty { .. }))
}

/// **Places a witness point in one face.** A section witness is built on
/// its two carriers to within the band (a near-tangent pair's witness
/// lies in band of a sphere's), so it is held in band
/// ([`crate::held::Held::in_band`]) and placed with no on-plane decision
/// ([`crate::contain::on_carrier_by_value`]), a curved face reading its
/// carrier, since nothing decided the witness's own offset. `None` is no
/// verdict: a curved trim the door does not read, or the door's own refusal.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] where the witness reads
/// definitely off a curved face's carrier (a planar face's placement
/// never says so): the section did not put it there
/// ([`witness_reads`]).
pub(in crate::boolean) fn place_witness<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T::Value>,
    band: Band,
) -> Result<Option<FaceContainment>, BooleanError> {
    let held = crate::held::Held::in_band(p);
    witness_reads(crate::contain::on_carrier_by_value(body, face, held, band).map(|(at, ..)| at))
}

/// [`place_witness`]'s reading of the door: a trim's verdict, or none; a
/// stale face the driver's; a witness off a curved carrier the
/// section's defect.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] on `OffCarrier`.
fn witness_reads(
    read: Result<crate::contain::CurvedPlacement, ContainError>,
) -> Result<Option<FaceContainment>, BooleanError> {
    use crate::contain::CurvedPlacement;
    match read {
        Ok(CurvedPlacement::Trim(at)) => Ok(at),
        Ok(CurvedPlacement::OffCarrier) => Err(BooleanError::ClassificationInvariant {
            what: WITNESS_OFF_CARRIER,
        }),
        Err(ContainError::StaleFace(face)) => crate::contain::driver_face_stale(face),
        Err(_) => Ok(None),
    }
}

/// [`witness_reads`]' invariant where a section witness reads off a
/// curved face's carrier.
const WITNESS_OFF_CARRIER: &str = "a section witness reads off a curved face's carrier";

/// One face as the section certificate reads it: its key, its surface's
/// key and description, and the cover and certified box its operand
/// holds of it.
pub(in crate::boolean) struct FaceRow<'r, T: Real> {
    face: FaceKey,
    key: SurfaceKey,
    surface: &'r geom::Surface<T>,
    cover: &'r crate::cover::FaceCovered<T>,
    bbox: &'r bvh::Aabb,
}

impl<T: Real> Clone for FaceRow<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Real> Copy for FaceRow<'_, T> {}

impl<'r, T: Real> FaceRow<'r, T> {
    /// `body`'s `face`.
    ///
    /// # Panics
    ///
    /// On a face that is not the body's.
    pub(super) fn of(body: &'r Indexed<'_, T>, face: FaceKey) -> Self
    where
        T: geom_brep::ScalarLanes,
    {
        let view = body.body().proven_face(face);
        // A loose box sends a separated pair through the classification and
        // lengthens its reach lever.
        let (cover, bbox) = body.boxes().of_face(face);
        Self {
            face,
            key: view.record().surface,
            surface: view.expect_described(),
            cover,
            bbox,
        }
    }

    /// Its surface.
    pub(super) fn surface(&self) -> &'r geom::Surface<T> {
        self.surface
    }

    /// Where the face, `body`'s, ends along its surface's own coordinates.
    pub(super) fn ends(&self, body: &Body<T>, band: Band) -> Option<geom_brep::FaceEnds<T>>
    where
        T: Decide + geom_brep::ScalarLanes,
    {
        // cover-reader: refuses — the faces-first stage's ends of the partner's face: a looser range sets less of the wall aside and declines, to the pair's own reading
        crate::cover::face_ends(body, self.face, self.cover, band)
    }

    /// What the guard reads of the face, `body`'s, against another implicit
    /// one.
    pub(super) fn implicit(&self, body: &Body<T>, band: Band) -> Option<geom_brep::ImplicitFace<T>>
    where
        T: Decide + geom_brep::ScalarLanes,
    {
        // cover-reader: refuses — the faces-first stage's rectangle and ends of an implicit face: a looser one sets less aside and declines, to the pair's own reading
        crate::cover::implicit_face(body, self.face, self.cover, band)
    }
}

/// Every face of `body` as a [`FaceRow`], in face-arena order.
fn face_rows<'r, T: geom_brep::ScalarLanes>(body: &'r Indexed<'_, T>) -> Vec<FaceRow<'r, T>> {
    let faces = body.body().faces();
    faces.map(|(face, _)| FaceRow::of(body, face)).collect()
}

/// The section certificate's [`Reach`](geom_brep::Reach) of two faces
/// whose boxes overlap: the ball where their covers meet, within the
/// band's sweep tolerance ([`crate::cover::meet_within`]).
fn overlap_reach<T: Real>(
    a: &crate::cover::FaceCovered<T>,
    b: &crate::cover::FaceCovered<T>,
    band: Band,
) -> geom_brep::Reach<T> {
    // cover-reader: two-sided — two faces' covers met within the band are the section certificate's reach, which pivots and levers the angular margins the classification reads on either sign: Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner; a narrower one misses the section
    geom_brep::Reach::Ball(crate::cover::meet_within(
        a,
        b,
        boxes::sweep_pad_width(band),
    ))
}

/// **The section certificate's per-pair rule** for A's face `fa` (the
/// section's `F`) against B's face `fb` (its `G`), whose boxes overlap:
/// the pair's classified section and every component's witness, or the
/// pair's refusal. The reach — the ball about the two boxes' overlap,
/// which pivots and levers the angular margins — is built here
/// ([`super::section_cert`]'s module docs).
///
/// # Errors
///
/// The first refusal the certificate's two readers meet, in the order it
/// asks them (per component, a side's description before the witness):
/// [`ChartCache::describes`]'s, for a torn face; or
/// [`BooleanError::ClassificationInvariant`] (`WITNESS_OFF_CARRIER`),
/// where a witness reads off a curved face's carrier ([`witness_pair`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the surfaces' own reading, spliced where it answers and superseded where the two faces' clears the pair it refused"
)]
fn pair_verdict<T: Decide + Bounds + crate::props::AtRestPolicy>(
    (a, fa): (&Body<T>, &FaceRow<'_, T>),
    (b, fb): (&Body<T>, &FaceRow<'_, T>),
    sections: &super::section_table::SectionTable<T>,
    band: Band,
    evented: bool,
    charts: &mut ChartCache,
) -> Result<Result<Vec<super::section_cert::Cleared>, SectionRefusal>, BooleanError> {
    if has_lone_vertex(a, fa.face) || has_lone_vertex(b, fb.face) {
        return Ok(Err(SectionRefusal::LoneVertex));
    }
    let clears = || super::faces_first::clears((a, fa), (b, fb), band);
    let faces = || Ok(Ok(vec![super::section_cert::Cleared::Faces]));
    if fa.surface.spline_chart().is_some() || fb.surface.spline_chart().is_some() {
        if clears() {
            return faces();
        }
        return surfaces_verdict((a, fa), (b, fb), sections, band, evented, charts, &|| false);
    }
    let asked = core::cell::OnceCell::new();
    let clears = || *asked.get_or_init(clears);
    let read = geom_core::k_stats::sealed(|| {
        surfaces_verdict((a, fa), (b, fb), sections, band, evented, charts, &clears)
    });
    // A certified loop is one the two faces hold, so they are not asked.
    if matches!(read.look(), Ok(Err(why)) if *why != SectionRefusal::Loop) && clears() {
        let _refused = read.superseded();
        return faces();
    }
    read.splice()
}

/// [`pair_verdict`] by the two surfaces' section, `clears` whether the two
/// faces' own reading clears the pair, asked before a march
/// ([`super::section_cert::unless_cleared`]).
///
/// # Errors
///
/// [`pair_verdict`]'s.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built, [`pair_verdict`]'s own body; forwards and reads no
// bracket of its own
fn surfaces_verdict<T: Decide + Bounds + crate::props::AtRestPolicy>(
    (a, fa): (&Body<T>, &FaceRow<'_, T>),
    (b, fb): (&Body<T>, &FaceRow<'_, T>),
    sections: &super::section_table::SectionTable<T>,
    band: Band,
    evented: bool,
    charts: &mut ChartCache,
    clears: &dyn Fn() -> bool,
) -> Result<Result<Vec<super::section_cert::Cleared>, SectionRefusal>, BooleanError> {
    use super::section_cert::{
        Side, certify_section_pair, classify_known, of_carried, of_pair_section,
    };
    use super::section_table::Uncarried;
    // A face past an end of a screw's wall meets it on its boundary alone,
    // whose edges the sweep reads.
    {
        use super::screw_parts::{Part, screw_heights};
        let past = |wall, part| {
            screw_heights(wall, part, band)
                .map(|heights| heights != geom_brep::screw_stand::Heights::Shared)
                .map_err(|diag| BooleanError::Escalated(AskedReading::of_screw_stand(diag)))
        };
        if past((a, fa.face), (b, Part::Face(fb.face)))?
            || past((b, fb.face), (a, Part::Face(fa.face)))?
        {
            return Ok(Ok(Vec::new()));
        }
    }
    let spline = |s: &geom::Surface<T>| s.spline_chart().is_some();
    // Plane × cone is held for the join (its germs ride the carried
    // lane), and certified on the certificate's own cone × plane
    // classifier, which reads no apex offset
    // (`section_cert::cone_pair`): the value's touch at an apex in band of
    // the plane is no component count the certificate can clear with no
    // crossing event.
    let plane_cone = super::join::plane_cone(fa.surface.kind(), fb.surface.kind());
    // A cone pair the value reads elsewhere and the table holds through
    // its door (`geom_brep::ClosedDoor::on_the_value`) is read on that
    // section, the one the join carries: its circles, or the parallel
    // cones' plane conic with the plane's rounding charged
    // (`geom_brep` `cones::parallel_plane`), so the guard derives no pose
    // of its own. A pair no door lists (an unheld one, a sweep-only
    // door's) keeps the certificate's own classifier
    // (`section_cert::classify_known`).
    if let Some(e) = sections.uncertified((a, fa.face), (b, fb.face)) {
        return Err(e.clone());
    }
    let held = sections
        .held((a, fa.face), (b, fb.face))
        .filter(|_| !plane_cone);
    let section = match held {
        // Two spline walls are read whole, with what their faces share
        // handed in (`SectionReader::hold_splines`), so their components
        // are listed and no march is asked.
        Some(held) if spline(fa.surface) && spline(fb.surface) => {
            of_pair_section(held, band, |_| super::section_cert::Section::Unmarched)
        }
        // A spline wall against an implicit partner is read off its
        // listing, as an unheld one is: the table's whole reading, which
        // the join carries.
        Some(held) if spline(fa.surface) || spline(fb.surface) => {
            super::section_cert::of_listed(held, band, |_| {
                sections.listed((a, fa.face), (b, fb.face))
            })
        }
        Some(held) => of_pair_section(held, band, |_| {
            super::section_cert::unless_cleared(clears, || {
                match sections.carried((a, fa.face), (b, fb.face)) {
                    Some(Ok(carried)) => of_carried(Ok(carried)),
                    Some(Err(Uncarried::Carry(e))) => of_carried(Err(e)),
                    Some(Err(Uncarried::Section(_) | Uncarried::Component)) | None => {
                        super::section_cert::Section::Unmarched
                    }
                }
            })
        }),
        // A glue door holds every pair of spline walls whose faces' boxes
        // meet, and the walk ([`section_pairs`]) asks the same boxes of the
        // same operands, which no split has touched: the reduction cuts its
        // own copies. The walk's one door with an empty table reads a
        // sphere's pairs alone (`sphere_faces_apart`).
        None if spline(fa.surface) && spline(fb.surface) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "the section table holds no section for two spline walls whose faces' \
                       boxes meet",
            });
        }
        None => classify_known(
            fa.surface,
            fb.surface,
            &overlap_reach(fa.cover, fb.cover, band),
            // The held pair's region's ball (plane × cone, held for the
            // join), and a pair the table does not hold the operation's.
            sections.pair_ball((a, fa.face), (b, fb.face)),
            T::ssi_lane(),
            band,
            clears,
        ),
    };
    let torn = core::cell::RefCell::new(None);
    let verdict = certify_section_pair(
        &section,
        evented,
        band,
        |side| {
            let (operand, body, row) = match side {
                Side::F => (Operand::A, a, fa),
                Side::G => (Operand::B, b, fb),
            };
            charts
                .describes(operand, body, row.face, row.surface, band)
                .unwrap_or_else(|e| {
                    tear(&torn, e);
                    Sheet::Unread
                })
        },
        |p, band| {
            #[cfg(any(test, feature = "test-support"))]
            crate::contain::witnesses::note();
            witness_pair(
                [
                    place_witness(a, fa.face, p, band),
                    place_witness(b, fb.face, p, band),
                ],
                &torn,
            )
        },
    );
    match torn.into_inner() {
        Some(e) => Err(e),
        None => Ok(verdict),
    }
}

/// Keeps `e` for [`pair_verdict`] to return, if it is the first refusal
/// either of the certificate's readers met: the first one met wins.
fn tear(torn: &core::cell::RefCell<Option<BooleanError>>, e: BooleanError) {
    torn.borrow_mut().get_or_insert(e);
}

/// The witness pair's placements as the certificate reads them: a
/// placement, or no verdict where the witness's placement refused, that
/// refusal kept ([`tear`]) for [`pair_verdict`] to return.
fn witness_pair(
    placed: [Result<Option<FaceContainment>, BooleanError>; 2],
    torn: &core::cell::RefCell<Option<BooleanError>>,
) -> [Option<FaceContainment>; 2] {
    placed.map(|placed| {
        placed.unwrap_or_else(|e| {
            tear(torn, e);
            None
        })
    })
}

/// **Whether a boundary edge of `face` may meet `circle`**: some edge of
/// one of its loops has a certified box, padded by `pad`, overlapping
/// `region` (the circle's box), and the two are not apart along a
/// direction that turns with them ([`crate::separating::apart`]).
/// `face` is one the caller read out of `body`.
///
/// # Panics
///
/// Where a boundary hop past `face` (a loop, a member's edge, a lone vertex's
/// point) does not resolve, or a loop walk does not close
/// ([`crate::live::NAMES_ONLY_LIVE`] / [`crate::body::WALKS_CLOSE`];
/// [`crate::live::OPERATORS_KEEP_LINKS`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
#[track_caller]
fn face_boundary_meets<T: geom_brep::ScalarLanes + Bounds>(
    body: &Body<T>,
    face: FaceKey,
    (circle, region): (crate::separating::Item<T>, &bvh::Aabb),
    axes: &[geom_core::UnitVec3<T>],
    pad: f64,
    band: Band,
) -> bool {
    let view = body.proven_face(face);
    mark_search(CIRCLE_BOUNDARY);
    for (at, member) in view.boundary().enumerate() {
        // loop-discard: unaudited — no arm that asks the same question of the same pair is named
        let BoundaryMember::Edge { edge, .. } = member else {
            continue;
        };
        let ek = edge.key();
        // cover-reader: refuses — a plane face's boundary edge boxes against the section circle's box: a bigger box sends the pair to FallbackExtentUnsupported unless the narrow phase parts it
        if boxes::edge_box(body, ek, pad).overlaps(region) {
            let meets = screen_candidate(CIRCLE_BOUNDARY, [0, at], || {
                let apart = crate::separating::parted(
                    (body, crate::separating::Item::Edge(ek)),
                    (body, circle),
                    axes,
                    pad,
                    band,
                );
                (apart, apart != Some(true))
            });
            if meets {
                return true;
            }
        }
    }
    false
}

/// [`sphere_extent_scan`]'s search of the faces with no arm of its own.
const SPHERE_REACHES: SearchSite =
    SearchSite::new("bool_sphere_reaches", "the faces a sphere's ball may reach");
/// [`face_boundary_meets`]' search.
const CIRCLE_BOUNDARY: SearchSite = SearchSite::new(
    "bool_circle_boundary",
    "a face's boundary edges whose boxes meet a section circle's",
);
/// [`walk_pairs`]' search.
const WALK_PAIRS: SearchSite = SearchSite::new(
    "bool_walk_pairs",
    "the face pairs whose boxes meet, read for the section certificate",
);

/// **The section certificate over pairs of rows**: every `(A row, B
/// row)` pair of `pairs`, whose certified boxes overlap, which the narrow
/// phase ([`crate::separating::apart`]) does not part, whose two faces are not
/// shown apart where one is on a spline ([`crate::census::spline_faces_apart`]),
/// and which `admit` takes, in the order given, each [`pair_verdict`]'s. A
/// pair comes with its place in the caller's search [`WALK_PAIRS`].
/// `coincident` is the face pairs the operation settled one carrier.
/// `evented` says whether
/// the reduction recorded an event on the pair `(A face, B face)`;
/// `named` says whether A's face is the one a refusal names. With
/// `stop` the walk returns at the first refusing pair.
///
/// # Errors
///
/// [`pair_verdict`]'s.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
#[allow(clippy::too_many_arguments)]
fn walk_pairs<'r, T: Decide + Bounds + crate::props::AtRestPolicy + 'r>(
    (a, b): (&Body<T>, &Body<T>),
    pairs: impl IntoIterator<Item = ([usize; 2], (FaceRow<'r, T>, FaceRow<'r, T>))>,
    sections: &super::section_table::SectionTable<T>,
    band: Band,
    charts: &mut ChartCache,
    admit: impl Fn(&FaceRow<'_, T>, &FaceRow<'_, T>) -> bool,
    evented: impl Fn(FaceKey, FaceKey) -> bool,
    named: impl Fn(&geom::Surface<T>) -> bool,
    stop: bool,
    axes: &crate::separating::OperandAxes<T>,
) -> Result<Vec<PairOutcome>, BooleanError> {
    let pad = boxes::sweep_pad(band);
    let one_surface = super::section_cert::SectionCertRead::PairCoincident.erased();
    let mut out = Vec::new();
    for (place, (fa, fb)) in pairs {
        let (fa, fb) = (&fa, &fb);
        if !admit(fa, fb) {
            continue;
        }
        // Clear where the pair hides nothing the sweep did not see:
        // the narrow phase parts it, or its certificate passes. Every
        // reader of the walk goes by the pairs that refuse, so one
        // that passes is to it as one the boxes pass by.
        let verdict = read_candidate(WALK_PAIRS, place, || {
            // The overlap is a world-axis one; a pair apart along a
            // direction that turns with the operands has no section.
            let apart = |axes: &[geom_core::UnitVec3<T>]| {
                crate::separating::apart(
                    (a, crate::separating::Item::Face(fa.face)),
                    (b, crate::separating::Item::Face(fb.face)),
                    axes,
                    pad,
                    band,
                )
            };
            let Some(pair) = crate::separating::unparted(axes, (a, b), band, apart) else {
                return (CandidateRead::Clear, Ok(None));
            };
            // Two kinds with no arm have no section to read, and the operand
            // gate let the pair in on this proof that the two are apart
            // ([`super::reduce::gate_operand_pairs`]). An elliptic wall's is
            // asked whatever its partner: the proof is a closed form, where the
            // section may have no reading in the pose, or none at the scalar.
            let kinds = [fa.surface.kind(), fb.surface.kind()];
            if (!super::reduce::boolean_arm_exists(kinds[0], kinds[1])
                || kinds.contains(&geom::SurfaceKind::EllipticCylinder))
                && crate::census::faces_apart(
                    (a, fa.face),
                    (b, fb.face),
                    axes.of(a, b, band),
                    pad,
                    band,
                )
            {
                return (CandidateRead::Clear, Ok(None));
            }
            // Two faces that stand apart hold no point of a section. A spline
            // face's cover is its whole wall's, so the narrow phase leaves two
            // that do. Here each is read by a part of its wall that holds it,
            // and a gap parts them past the band's escalation width. The
            // question only clears: a pair not shown apart, or not read, has its
            // section read. A pair the reduction settled one carrier that clears
            // is not held for the shells' verdicts ([`OnDeferred`]): they are
            // read as they would be, and a held pair only adds a refusal.
            if T::region_lane().is_some_and(|lane| lane.spline_apart(a, fa.face, b, fb.face, band))
            {
                return (CandidateRead::Clear, Ok(None));
            }
            let certify = || {
                let verdict = pair_verdict(
                    (a, fa),
                    (b, fb),
                    sections,
                    band,
                    evented(fa.face, fb.face),
                    charts,
                );
                let holds = match &verdict {
                    Ok(Ok(_)) => PairHolds::Clear,
                    // A loop that the two faces share.
                    Ok(Err(SectionRefusal::Loop)) => PairHolds::SharesAPoint,
                    // The certificate stopped short of an answer, or gives
                    // one of the carriers alone, below.
                    Ok(Err(_)) | Err(_) => PairHolds::Unanswered,
                };
                // The two carriers are decided one surface, on no margin left
                // in band: a definite answer, at every member of a box that
                // decides it. Its reader is the walk's caller, which holds the
                // pair for the `On` verdict where the reduction settled the two
                // as one carrier ([`OnDeferred::hold`]) and refuses on it where
                // it did not. The faces may lie apart on that surface, so what
                // the test left open stays.
                let one = matches!(&verdict,
                    Ok(Err(SectionRefusal::Tangent(by))) if *by == one_surface);
                let read = if one {
                    CandidateRead::Stands
                } else {
                    holds.read()
                };
                (holds, read, verdict.map(Some))
            };
            let (_, read, verdict) = pair.read(certify, |(holds, ..)| *holds);
            (read, verdict)
        })?;
        let Some(verdict) = verdict else { continue };
        let refused = verdict.is_err();
        out.push(PairOutcome {
            a_face: fa.face,
            a_kind: fa.surface.kind(),
            b_face: fb.face,
            b_kind: fb.surface.kind(),
            a_named: named(fa.surface),
            verdict,
        });
        if stop && refused {
            return Ok(out);
        }
    }
    Ok(out)
}

/// **The section certificate over every in-scope pair** of `a` × `b`
/// whose certified boxes overlap, which the narrow phase does not part
/// and which `exempt` does not answer, in arena order ([`walk_pairs`]). `evented` says whether the reduction
/// recorded an event on the pair `(A face, B face)`. With `stop` the
/// scan returns at the first refusing pair. W2's question is asked once
/// per face and cached ([`ChartCache`]).
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for a face whose surface
/// or loops do not resolve, or whose loop walk reads it torn
/// ([`ChartCache::describes`]), and the box builder's own errors.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
#[allow(clippy::too_many_arguments)]
pub(in crate::boolean) fn section_pairs<T: Decide + Bounds + crate::props::AtRestPolicy>(
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    sections: &super::section_table::SectionTable<T>,
    band: Band,
    path: SectionPath,
    exempt: Exempt<'_>,
    evented: impl Fn(FaceKey, FaceKey) -> bool,
    stop: bool,
) -> Result<Vec<PairOutcome>, BooleanError> {
    let meeting = a
        .boxes()
        .faces()
        .meeting_pairs(WALK_PAIRS, b.boxes().faces(), |_, _| true);
    walk_pairs(
        (a, b),
        meeting
            .into_iter()
            .map(|(place, (fa, fb))| (place, (FaceRow::of(a, fa), FaceRow::of(b, fb)))),
        sections,
        band,
        &mut ChartCache::default(),
        |fa, fb| path.scope(fa.surface, fb.surface) && !exempt.answers(fa.face, fb.face),
        evented,
        |s| path.names(s),
        stop,
        &crate::separating::OperandAxes::new(),
    )
}

/// **The pairs a section walk answers without their section**, one per
/// path, each keyed to its exact `(A face, B face)` pair: a face
/// exempted against one partner meets every other partner as any face
/// does.
#[derive(Clone, Copy, Debug)]
pub(in crate::boolean) enum Exempt<'r> {
    /// Every in-scope pair is classified: the certificate's own rows'
    /// spelling, which no production path takes.
    #[cfg(test)]
    Nothing,
    /// The crossings path: the GLUED pairs, `(A face, B face)`, whose
    /// contact is the carrier the glued rungs walk along their edges. A
    /// glued pair covers itself and no other: a face glued to one
    /// partner meets every other partner as any face does.
    Glued(&'r [(FaceKey, FaceKey)]),
    /// The no-crossings path: a `Rest` declaration the declaration door
    /// verified one carrier with opposed senses and did not show apart
    /// (the reduction's `rest_contacts`). Its section lies on the one carrier, where
    /// each operand's material stands on its own side, so every point
    /// the two faces share is a touch of the two boundaries and none is
    /// a point of both interiors: the pair hides no overlap from the
    /// vertex probe, whatever its section's component count. A
    /// continuation puts both materials on one side and is not such a
    /// pair.
    Rest(&'r [(FaceKey, FaceKey)]),
    /// The no-crossings section pass: the `Rest` pairs ([`Self::Rest`]),
    /// and the rim junctions the glue door glued whose section the value
    /// reads as the one parallel the carriers are tangent along
    /// ([`super::section_cert::lone_tangent_parallel`]). That parallel is
    /// the rim both faces end on, which lies on both carriers, and the
    /// junction's departures place every point of it the two faces share
    /// on an edge of each, with the interiors leaving it on opposite
    /// sides (`[topo]` README, C4's `Junction`): no point of it lies in
    /// both interiors. And the pairs the glue door glued tangent along a
    /// coaxial circle ([`geom_brep::coaxial_tangent`]): the circle is every
    /// point the two carriers share, each carrier in one closed side of
    /// the other, so the faces touch there and cross nowhere, and no
    /// interior point of either lies past the other's carrier. Which
    /// circles the glue door glues, and what that leans on, is its guard's
    /// (`glue::decided_glue`).
    NoCrossings {
        /// The `Rest` pairs.
        rest: &'r [(FaceKey, FaceKey)],
        /// The pairs glued along one parallel: a rim junction whose held
        /// section is that lone parallel, and a tangency glued along a
        /// coaxial circle the guard admits.
        parallels: &'r [(FaceKey, FaceKey)],
        /// The point touches the declaration door decided
        /// (`point_touch`), held by both faces or at a vertex of one:
        /// the touch is all of where the pair meets, glued on its
        /// decision.
        touches: &'r [(FaceKey, FaceKey)],
    },
}

impl Exempt<'_> {
    /// Does this exemption answer the pair `(A face, B face)`?
    pub(in crate::boolean) fn answers(self, fa: FaceKey, fb: FaceKey) -> bool {
        match self {
            #[cfg(test)]
            Self::Nothing => false,
            Self::Glued(pairs) => pairs.contains(&(fa, fb)),
            Self::Rest(pairs) => pairs.contains(&(fa, fb)),
            Self::NoCrossings {
                rest,
                parallels,
                touches,
            } => {
                rest.contains(&(fa, fb))
                    || parallels.contains(&(fa, fb))
                    || touches.contains(&(fa, fb))
            }
        }
    }
}

/// **What the reduction hands the no-crossings certificates**
/// ([`sphere_extent_scan`], [`section_extent_pass`]).
struct Evidence<'r> {
    /// The verified `Rest` pairs ([`Exempt::Rest`]), answered without
    /// their section.
    rest: &'r [(FaceKey, FaceKey)],
    /// The rim junctions the glue door glued, which the section pass
    /// answers where the section is their lone tangent parallel
    /// ([`Exempt::NoCrossings`]).
    junctions: &'r [(FaceKey, FaceKey)],
    /// The tangencies the glue door glued along a coaxial circle, which
    /// the section pass answers ([`Exempt::NoCrossings`]).
    circles: Vec<(FaceKey, FaceKey)>,
    /// The point touches the declaration door decided (`point_touch`),
    /// held by both faces or at a vertex of one, answered without their
    /// section.
    touches: &'r [(FaceKey, FaceKey)],
    /// The pairs the reduction settled one carrier, whose refusals are
    /// held for the fallback's shell verdicts ([`OnDeferred`]).
    settled: &'r [super::SettledPair],
    /// The pairs the sweep recorded a contact on ([`event_pairs`]):
    /// touches, since no crossing was found. W4 reads them.
    events: &'r BTreeSet<(FaceKey, FaceKey)>,
}

impl<'r> Evidence<'r> {
    /// What `red` holds for the certificates, its touches read once
    /// into `events` ([`event_pairs`]).
    fn of<T: crate::props::AtRestPolicy>(
        red: &'r BooleanReduction<T>,
        events: &'r BTreeSet<(FaceKey, FaceKey)>,
    ) -> Self {
        Self {
            rest: &red.rest_contacts,
            junctions: &red.junction_contacts,
            circles: red
                .tangent_loci
                .iter()
                .filter(|(_, locus)| matches!(locus, crate::rim_wedge::Locus::Rim(_)))
                .map(|(&pair, _)| pair)
                .collect(),
            touches: &red.point_touches,
            settled: &red.coincident,
            events,
        }
    }
}

/// **What the no-crossings certificates answer** ([`no_crossings_pass`]).
enum NoCrossings<T: Real> {
    /// The extent scan, or the section pass for its interior loops
    /// ([`interior_cuts`]), asks for cut-ins; the pipeline re-enters on
    /// the cut operands.
    CutIn {
        /// The cuts.
        cut_ins: Vec<SphereCutIn<T>>,
        /// The section pass's refusal, where the cut-ins are its
        /// interior loops': what the op answers where one of them
        /// cannot be made.
        otherwise: Option<BooleanError>,
    },
    /// Every pair is certified, or held for the `On` verdict.
    Certified(OnDeferred),
}

/// **The no-crossings path's certificates, in the order the path runs
/// them**: the sphere extent scan, then, where it asks for no cut-in,
/// the section pass, both over what the reduction holds
/// ([`Evidence::of`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
fn no_crossings_pass<T: Decide + Bounds + crate::props::AtRestPolicy>(
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    red: &BooleanReduction<T>,
    band: Band,
) -> Result<NoCrossings<T>, BooleanError> {
    let events = event_pairs(red);
    let evidence = Evidence::of(red, &events);
    let (cut_ins, deferred) = sphere_extent_scan(a, b, &evidence, band)?;
    if !cut_ins.is_empty() {
        return Ok(NoCrossings::CutIn {
            cut_ins,
            otherwise: None,
        });
    }
    let pairs = fallback_section_pairs(a, b, &red.sections, &evidence, band)?;
    // An interior loop on a sphere face is cut in ([`interior_cuts`]);
    // a pair the reduction settled one carrier is held, not cut.
    let raised: Vec<PairOutcome> = pairs
        .iter()
        .filter(|p| {
            !evidence
                .settled
                .iter()
                .any(|q| q.a == p.a_face && q.b == p.b_face)
        })
        .cloned()
        .collect();
    if raised
        .iter()
        .any(|p| p.verdict == Err(SectionRefusal::Loop))
        && let Some(cut_ins) = interior_cuts::cut_ins(a, b, &raised, &red.sections, band)?
    {
        return Ok(NoCrossings::CutIn {
            cut_ins,
            otherwise: section_extent_pass(&pairs, evidence.settled, deferred).err(),
        });
    }
    section_extent_pass(&pairs, evidence.settled, deferred).map(NoCrossings::Certified)
}

impl Evidence<'static> {
    /// No reduction behind the certificates: no `Rest` pair, no settled
    /// pair, no event.
    #[cfg(test)]
    const NONE: Self = Self {
        rest: &[],
        junctions: &[],
        circles: Vec::new(),
        touches: &[],
        settled: &[],
        events: &BTreeSet::new(),
    };
}

/// **The no-crossings path's section pass.** Each pair the vertex probe
/// could not see into is certified here, with the sweep's touches as
/// its events, or refused. W4 clears a lone component a touch lies on,
/// and with no crossing anywhere such a component meets neither face's
/// interior ([`super::section_cert`]'s W4 says why). A refusal is
/// typed as the fallback's extent refusal
/// ([`BooleanError::FallbackExtentUnsupported`]) naming the pair's
/// curved face, or as the pair's section's where a cap ran out reading it
/// ([`spent_section`]). A verified `Rest` pair is answered without its section,
/// and a refusing pair the reduction settled one carrier is held
/// ([`OnDeferred::hold`]).
fn section_extent_pass(
    pairs: &[PairOutcome],
    settled: &[super::SettledPair],
    mut deferred: OnDeferred,
) -> Result<OnDeferred, BooleanError> {
    for p in pairs {
        let Err(refusal) = p.verdict else {
            continue;
        };
        let (operand, face, ..) = p.named();
        deferred.hold(
            settled,
            (p.a_face, p.b_face),
            extent_refusal(
                refusal,
                (operand, face),
                (p.a_face, p.a_kind),
                (p.b_face, p.b_kind),
            ),
        )?;
    }
    Ok(deferred)
}

/// **The fallback's refusal of a pair the certificate refused**, `refusal`,
/// naming `named`'s face: the extent refusal with the certificate's
/// sentence, or the pair's section's own where a cap ran out reading it
/// ([`spent_section`]).
fn extent_refusal(
    refusal: SectionRefusal,
    (operand, face): (Operand, FaceKey),
    of_a: (FaceKey, geom::SurfaceKind),
    of_b: (FaceKey, geom::SurfaceKind),
) -> BooleanError {
    match refusal.what() {
        Ok(what) => BooleanError::FallbackExtentUnsupported {
            operand,
            face,
            what,
        },
        Err(cap) => spent_section(of_a, of_b, cap),
    }
}

/// **The no-crossings path's section pairs, every one**, as
/// [`section_extent_pass`] reads them: a verified `Rest` pair, and a
/// glued junction whose held section is its lone tangent parallel, exempt
/// ([`Exempt::NoCrossings`]); the sweep's touches as events.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
fn fallback_section_pairs<T: Decide + Bounds + crate::props::AtRestPolicy>(
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    sections: &super::section_table::SectionTable<T>,
    evidence: &Evidence<'_>,
    band: Band,
) -> Result<Vec<PairOutcome>, BooleanError> {
    let parallels: Vec<(FaceKey, FaceKey)> = evidence
        .junctions
        .iter()
        .copied()
        .filter(|&(fa, fb)| {
            sections
                .held((a, fa), (b, fb))
                .is_some_and(super::section_cert::lone_tangent_parallel)
        })
        .chain(evidence.circles.iter().copied())
        .collect();
    section_pairs(
        a,
        b,
        sections,
        band,
        SectionPath::Fallback,
        Exempt::NoCrossings {
            rest: evidence.rest,
            parallels: &parallels,
            touches: evidence.touches,
        },
        |fa, fb| evidence.events.contains(&(fa, fb)),
        false,
    )
}

/// **The no-crossings certificates' refusals on settled one-carrier
/// pairs**, each `(A face, B face, refusal)` in the order they were
/// raised, held for the fallback's shell verdicts.
#[derive(Debug, Default)]
struct OnDeferred(Vec<(FaceKey, FaceKey, BooleanError)>);

impl OnDeferred {
    /// Holds `refusal` on the pair `(fa, fb)` where the reduction
    /// settled the pair one carrier, and returns it otherwise. A settled
    /// pair's section is not a curve but the part of the one carrier
    /// the two faces share, so no certificate reads it; the fallback
    /// answers it from both faces' shells' verdicts ([`Self::answered`]).
    fn hold(
        &mut self,
        settled: &[super::SettledPair],
        (fa, fb): (FaceKey, FaceKey),
        refusal: BooleanError,
    ) -> Result<(), BooleanError> {
        if settled.iter().any(|q| q.a == fa && q.b == fb) {
            self.0.push((fa, fb, refusal));
            Ok(())
        } else {
            Err(refusal)
        }
    }

    /// **Each deferred pair answered, or the first one's refusal**: the
    /// one home of the rule (`working` the shells' verdicts, `pristine`
    /// the operands their partners are named in, `kept` each operand's
    /// kept shells, `parted` the pairs shown apart). Nothing here reads the
    /// pair's patch. A pair is answered
    ///
    /// - where its two faces are shown apart ([`super::PartedPair`]): they
    ///   share no patch, so there is no section, whichever shells the op
    ///   keeps;
    /// - where each face's shell reads `On` the other's
    ///   ([`super::shell_witness`]): every vertex and edge midpoint of each
    ///   lies on the other solid's boundary, and every face of each is
    ///   settled one carrier with a face of the other. An edge running off
    ///   the other's boundary sides its shell instead (a torus lens inside
    ///   the union of its tori);
    /// - or where both shells read a side and the op keeps at most one of
    ///   them. The fallback runs with no null pair, and the vertex
    ///   classifier mints one, or refuses, wherever an in-face vertex's
    ///   sectors, the on-sectors lumped by Eq. 15.3, read two classes
    ///   (`vtxfac`, Delta 2). So a face leaving the shared carrier inside
    ///   the other's face lies to its operand's lump's side. A face running
    ///   on past the other's leaving edge lies there too, since the side it
    ///   takes and Eq. 15.3's lumps both flip together between aligned and
    ///   opposed senses. No shell then lies on both sides of the other's
    ///   boundary, and keeping a shell keeps its patch where Eq. 15.3
    ///   does. Eq. 15.3 keeps one copy of a patch at most, so a pair whose
    ///   two shells are both kept means the premise failed, and it keeps
    ///   its refusal.
    fn answered<T: Decide>(
        self,
        working: [(&Body<T>, &[super::shell_witness::Verdict]); 2],
        pristine: [&Body<T>; 2],
        kept: [&[ShellKey]; 2],
        parted: &[super::PartedPair],
    ) -> Result<(), BooleanError> {
        // `f`'s shell, in `body`'s keys.
        let shell = |body: &Body<T>, f: FaceKey| body.get_face(f).map(|face| face.shell);
        let verdict = |i: usize, f: FaceKey| {
            let (body, sides) = working[i];
            let mine = shell(body, f)?;
            sides.iter().find(|&&(s, _)| s == mine).map(|&(_, v)| v)
        };
        // `f`'s shell of `working[i]` reads `On` the shell of `g` in
        // `pristine[1 − i]`.
        let on = |i: usize, f: FaceKey, g: FaceKey| {
            let Some(theirs) = shell(pristine[1 - i], g) else {
                return false;
            };
            matches!(verdict(i, f), Some(ShellVerdict::On { partner, .. }) if partner == theirs)
        };
        let sided = |i: usize, f: FaceKey| matches!(verdict(i, f), Some(ShellVerdict::Side(_)));
        let keeps = |i: usize, f: FaceKey| {
            shell(working[i].0, f).is_some_and(|mine| kept[i].contains(&mine))
        };
        let by_sides = |fa: FaceKey, fb: FaceKey| {
            sided(0, fa) && sided(1, fb) && !(keeps(0, fa) && keeps(1, fb))
        };
        let shown_apart =
            |fa: FaceKey, fb: FaceKey| parted.iter().any(|pair| (pair.a(), pair.b()) == (fa, fb));
        match self.0.into_iter().find(|(fa, fb, _)| {
            !shown_apart(*fa, *fb) && !by_sides(*fa, *fb) && !(on(0, *fa, *fb) && on(1, *fb, *fa))
        }) {
            None => Ok(()),
            Some((.., refusal)) => Err(refusal),
        }
    }
}

/// **The section certificate's per-pair report, for the verdict rows:**
/// the reduction `op` would run, and every in-scope pair's outcome on
/// the crossings path with that reduction's events.
///
/// # Errors
///
/// The reduction's own refusals, and [`section_pairs`]'.
#[cfg(any(test, feature = "test-support"))]
pub(in crate::boolean) fn section_report(
    op: BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    tol: Tol,
) -> Result<Vec<PairOutcome>, BooleanError> {
    let band = Band::linear(tol)?;
    let (a, b) = (&Indexed::fresh(a, band), &Indexed::fresh(b, band));
    let (red, glued) = reduced_as_the_op_does(op, a, b, band, tol)?;
    crossings_section_pairs(a, b, &red, &glued, band)
}

/// **The glue door and the reduction, run as the op runs them** on
/// undeclared operands: the test doors' road to the pipeline's own
/// readings.
#[cfg(any(test, feature = "test-support"))]
fn reduced_as_the_op_does(
    op: BooleanOp,
    a: &Indexed<'_, f64>,
    b: &Indexed<'_, f64>,
    band: Band,
    tol: Tol,
) -> Result<(BooleanReduction<f64>, Glue<f64>), BooleanError> {
    let none = Glue::none();
    let glued = super::glue::decided_glue(a, b, &none, band)?.into_owned();
    let red =
        super::boolean_reduce_declared_strategy(op, a, b, &glued, SweepStrategy::Realized, tol)?;
    Ok((red, glued))
}

/// **The section pass's per-pair report on the no-crossings path**:
/// every pair the pass examines, read as the pass reads it
/// ([`fallback_section_pairs`]) over `op`'s glue door and reduction,
/// whatever the crossing layer found. A pair the reduction
/// settled one carrier reports its refusal, which the pass holds.
///
/// # Errors
///
/// The glue door's and the reduction's refusals, and [`section_pairs`]'.
#[cfg(any(test, feature = "test-support"))]
pub(in crate::boolean) fn no_crossings_section_report(
    op: BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    tol: Tol,
) -> Result<Vec<PairOutcome>, BooleanError> {
    let band = Band::linear(tol)?;
    let (a, b) = (&Indexed::fresh(a, band), &Indexed::fresh(b, band));
    let (red, _) = reduced_as_the_op_does(op, a, b, band, tol)?;
    let events = event_pairs(&red);
    fallback_section_pairs(a, b, &red.sections, &Evidence::of(&red, &events), band)
}

/// **The section certificate as if the sweep had found nothing**: every
/// pair the no-crossings pass would examine, no event, a section table
/// that holds the pairs of spline walls alone
/// ([`super::glue::spline_section_door`]), with `coincident` the face pairs
/// taken as settled one carrier and glued, so exempt, and no other. No production path reads this; it is the reading
/// a certificate arm's own rows take on a pose the crossing layer would
/// see, to reach the no-event decision.
///
/// # Errors
///
/// [`section_pairs`]'.
#[cfg(any(test, feature = "test-support"))]
pub(in crate::boolean) fn no_event_section_report(
    a: &Body<f64>,
    b: &Body<f64>,
    coincident: &[(FaceKey, FaceKey)],
    tol: Tol,
) -> Result<Vec<PairOutcome>, BooleanError> {
    let band = Band::linear(tol)?;
    let (a, b) = (&Indexed::fresh(a, band), &Indexed::fresh(b, band));
    section_pairs(
        a,
        b,
        &super::glue::spline_section_door(a, b, coincident, band),
        band,
        SectionPath::Fallback,
        Exempt::Glued(coincident),
        |_, _| false,
        false,
    )
}

/// **The no-crossings path's two certificates**, the path's own
/// [`no_crossings_pass`] over `op`'s glue door and reduction, whatever
/// the crossing layer found. `Ok` with the number of cut-ins the scan
/// asked for and the number of refusals held for the `On` verdict,
/// which this door does not run.
///
/// # Errors
///
/// The glue door's and the reduction's refusals, and either
/// certificate's.
#[cfg(any(test, feature = "test-support"))]
pub(in crate::boolean) fn no_crossings_certificates(
    op: BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    tol: Tol,
) -> Result<(usize, usize), BooleanError> {
    let band = Band::linear(tol)?;
    let (a, b) = (&Indexed::fresh(a, band), &Indexed::fresh(b, band));
    let (red, _) = reduced_as_the_op_does(op, a, b, band, tol)?;
    Ok(match no_crossings_pass(a, b, &red, band)? {
        NoCrossings::CutIn { cut_ins, .. } => (cut_ins.len(), 0),
        NoCrossings::Certified(held) => (0, held.0.len()),
    })
}

/// **A ball against a plane's CARRIER: the one home of that gap.**
/// Decides `r − |s|` under `BooleanOpsRead::SphereExtentGap`, where `s` is the
/// centre's signed distance to the plane along its stored normal, which
/// the plane convention makes unit (and which is read as stored rather
/// than re-normalised, because at the interval scalar a division by the
/// normal's own norm widens `s` and moves the scan's escalations):
/// `Negative` is a ball definitely clear of the carrier, `Zero` a
/// tangency, `Positive` a ball the carrier cuts in a circle of radius
/// `√((r − |s|)(r + |s|))` about `centre − n̂·s` ([`sphere_plane_circle`]).
/// Returns the sign and `s`. Read by the no-crossings sphere scan
/// ([`sphere_extent_scan`]) and the crossings path's cut-in
/// ([`interior_cuts`]).
fn ball_against_plane<T: Decide>(
    center: Point3<T>,
    radius: T,
    origin: Point3<T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<(NonzeroSign, T), Escalation<BooleanOpsRead>> {
    let s = geom::plane_offset(origin, normal, center);
    let sign = crate::validate::decide_nonzero(
        BooleanOpsRead::SphereExtentGap,
        Margin::of(radius - s.abs()),
        band,
    )?;
    Ok((sign, s))
}

/// **The circle a plane cuts a ball in, the one home of it**: about the
/// foot `centre − n̂·s` of the centre on the plane, of radius
/// `√((r − |s|)(r + |s|))`, where `s` is [`ball_against_plane`]'s
/// signed distance along the stored normal `n̂`. Its foot and radius.
fn sphere_plane_circle<T: Real>(
    center: Point3<T>,
    radius: T,
    normal: Vec3<T>,
    s: T,
) -> (Point3<T>, T) {
    (
        center - normal * s,
        ((radius - s.abs()) * (radius + s.abs())).sqrt(),
    )
}

/// The (A face, B face) pairs the reduction recorded an event on: a
/// vertex-on-face contact pairs every face the vertex bounds with the
/// face it lies on, and a vertex-on-vertex contact pairs every face
/// each vertex bounds.
///
/// "The faces a vertex bounds" are read at the contact point, not at
/// one key: the classification's null edges split a contact vertex into
/// copies at that point, and which copy keeps which face's corner is
/// the scaffolding's choice (the side each null edge's new vertex
/// took), so every copy the vertex's null edges reach, transitively (a
/// strut nested in another's segment hangs at its tip), is read with it.
fn event_pairs<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
) -> BTreeSet<(FaceKey, FaceKey)> {
    contact_face_pairs(&red.a, &red.b, &red.contacts, &red.null_edges)
}

/// [`event_pairs`] over its parts: the split operands, the sweep's
/// contacts, and the classification's null edges (none before it runs).
pub(in crate::boolean) fn contact_face_pairs<T: Real>(
    a: &Body<T>,
    b: &Body<T>,
    contacts: &ReductionContacts,
    null_edges: &[super::BoolNullEdgeRecord<T>],
) -> BTreeSet<(FaceKey, FaceKey)> {
    let a_faces = faces_by_vertex(a);
    let b_faces = faces_by_vertex(b);
    let desc = Descendants::default().with_copies(Descendants::null_copies(null_edges));
    let around = |operand: Operand, v: VertexKey| {
        let m = match operand {
            Operand::A => &a_faces,
            Operand::B => &b_faces,
        };
        let mut faces: Vec<FaceKey> = desc
            .copies_of(operand, v)
            .into_iter()
            .flat_map(|u| m.get(&u).cloned().unwrap_or_default())
            .collect();
        faces.sort();
        faces.dedup();
        faces
    };
    let mut out = BTreeSet::new();
    for c in contacts.on(Operand::A) {
        for fa in around(Operand::A, c.vertex) {
            out.insert((fa, c.face));
        }
    }
    for c in contacts.on(Operand::B) {
        for fb in around(Operand::B, c.vertex) {
            out.insert((c.face, fb));
        }
    }
    for c in contacts.vv() {
        for fa in around(Operand::A, c.a) {
            for fb in around(Operand::B, c.b) {
                out.insert((fa, fb));
            }
        }
    }
    out
}

/// Every face each vertex bounds, from the faces' own loops.
///
/// # Panics
///
/// Where a face's boundary hop (a loop, a member's edge, a lone vertex's
/// point) does not resolve, or a loop walk does not close
/// ([`crate::live::NAMES_ONLY_LIVE`] / [`crate::body::WALKS_CLOSE`];
/// [`crate::live::OPERATORS_KEEP_LINKS`]).
fn faces_by_vertex<T: Real>(body: &Body<T>) -> BTreeMap<VertexKey, Vec<FaceKey>> {
    let mut out: BTreeMap<VertexKey, Vec<FaceKey>> = BTreeMap::new();
    for view in body.face_views() {
        let face = view.key();
        for member in view.boundary() {
            // A lone-vertex loop's vertex bounds the face as much as a
            // cycle's do.
            let faces = out.entry(member.vertex()).or_default();
            if !faces.contains(&face) {
                faces.push(face);
            }
        }
    }
    out
}

/// The graft map as sorted-order row vectors (naming emission).
type GraftRows = (
    Vec<(VertexKey, VertexKey)>,
    Vec<(EdgeKey, EdgeKey)>,
    Vec<(EdgeKey, EdgeKey)>,
    Vec<(FaceKey, FaceKey)>,
);

pub(super) fn graft_rows(g: &GraftMap) -> GraftRows {
    (
        g.vertices.iter().map(|(k, &v)| (k, v)).collect(),
        g.edges.iter().map(|(k, &v)| (k, v)).collect(),
        g.dead_edges.iter().map(|(&k, &v)| (k, v)).collect(),
        g.faces.iter().map(|(k, &v)| (k, v)).collect(),
    )
}

/// The merge's groups as naming rows, `(kept, absorbed…)`.
///
/// # Errors
///
/// [`BooleanError::LineageRow`] where a group's kept face is one the
/// output stage's substitutions retire (`output`): the kept face would
/// be absorbed, by its own group or a later one, whatever order the
/// groups come in. A face absorbed twice is refused where `output`
/// takes its second row.
pub(super) fn merge_rows(
    m: &crate::merge_faces::MergeCoplanarOutcome,
    output: &crate::lineage::Substitutions,
) -> Result<Vec<(FaceKey, Vec<FaceKey>)>, BooleanError> {
    m.groups
        .iter()
        .map(|g| match output.get(Cell::Face(g.kept)) {
            None => Ok((g.kept, g.absorbed.clone())),
            Some(_) => Err(crate::lineage::RowRefusal::of(
                output.tag(),
                crate::lineage::RowDefect::NamesRetired,
                Cell::Face(g.kept),
            )
            .into()),
        })
        .collect()
}

/// The output stage's substitutions as naming rows
/// ([`BooleanNaming::substitutions`]): each closed strut's edge and
/// vertices onto its face, the merge's lineage
/// ([`MergedGroup::substitutions`](crate::merge_faces::MergedGroup::substitutions)),
/// then each join's joined-away vertex and edge onto its kept edge.
///
/// # Errors
///
/// [`BooleanError::LineageRow`] at the first row the list refuses.
pub(super) fn output_substitutions(
    closed: &[super::slit::ClosedStrut],
    m: &crate::merge_faces::MergeCoplanarOutcome,
    slivers: &[super::slit::Sliver],
    joins: &[crate::EdgeJoin],
) -> Result<crate::lineage::Substitutions, BooleanError> {
    let mut rows = crate::lineage::Substitutions::new(crate::lineage::LineageRows::Substitutions);
    let merged = m
        .groups
        .iter()
        .flat_map(crate::merge_faces::MergedGroup::substitutions);
    let joined = joins.iter().flat_map(|j| {
        let kept = Cell::Edge(j.kept);
        [
            Some(Cell::Vertex(j.vertex)),
            Some(Cell::Edge(j.gone)),
            j.conventional.map(Cell::Vertex),
        ]
        .into_iter()
        .flatten()
        .map(move |dead| (dead, kept))
    });
    closed
        .iter()
        .flat_map(super::slit::ClosedStrut::substitutions)
        .chain(merged)
        .chain(slivers.iter().flat_map(super::slit::Sliver::substitutions))
        .chain(joined)
        .try_for_each(|row| rows.push(row))?;
    Ok(rows)
}

/// Adds to `output` what the joins after the output stage took
/// ([`super::one_cycle`]): each vertex and edge onto the edge that holds it.
/// A vertex the stage left conventional is on its closed edge already.
///
/// # Errors
///
/// As [`output_substitutions`].
fn joined_over(
    joins: &[crate::EdgeJoin],
    output: &mut crate::lineage::Substitutions,
) -> Result<(), BooleanError> {
    for j in joins {
        for dead in [Cell::Vertex(j.vertex), Cell::Edge(j.gone)] {
            if !output.rows().iter().any(|&(from, _)| from == dead) {
                output.push((dead, Cell::Edge(j.kept)))?;
            }
        }
    }
    Ok(())
}

/// What [`finish_output`] made.
pub(super) struct OutputStage<T: Real> {
    /// Each vertex's point as the stage found it.
    points: BTreeMap<VertexKey, Point3<T>>,
    /// The struts closed away ([`super::slit::close_struts`]).
    pub(super) closed: Vec<super::slit::ClosedStrut>,
    /// The merge of coplanar faces.
    pub(super) merged: crate::merge_faces::MergeCoplanarOutcome,
    /// The slivers merged away
    /// ([`super::slit::merge_slivers`]).
    pub(super) slivers: Vec<super::slit::Sliver>,
    /// The joins, in the order made ([`BooleanNaming::edge_joins`]).
    pub(super) edge_joins: Vec<crate::EdgeJoin>,
    /// The parents of the edges the closing, the merge, the slivers'
    /// merge and the join killed ([`BooleanNaming::killed_lineage`]).
    pub(super) killed_lineage: BTreeMap<EdgeKey, EdgeKey>,
    /// The class Zeros the joins acted on ([`join_rows`]).
    pub(super) class_zeros: Vec<crate::edge_join::ClassZero>,
}

/// **The boolean's output stage**, the one every result path takes
/// (`docs/DESIGN.md`, the merge stage): the closing of a face across
/// each of the zip's `struts` and `seam_edges` that it lies on both
/// sides of ([`super::slit::close_struts`]), the merge of coplanar faces over the
/// `declared` surface pairs (none where one operand is absent from the
/// result), the re-description of the edges the op minted (`seam_edges`,
/// plus the boundaries of groups the merge skipped), the merge of each
/// sliver's two edges where its line holds no other edge
/// ([`super::slit::merge_slivers`]), and the join
/// ([`super::join_stage`]), each writing its rows into the
/// op's one `desc`. The result then has maximal faces and maximal edges,
/// and its records are carried over `desc` after; where a parting then
/// divides a face, [`merge_after_parting`] merges and joins again, and
/// only after it are the faces maximal. `seam_edges` loses the
/// edges the closing and the slivers' merge kill.
///
/// # Errors
///
/// The closing's ([`super::slit::close_struts`]), the merge's
/// ([`BooleanError::Merge`]), the description's, the slivers' merge's,
/// or the join's.
pub(super) fn finish_output<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    desc: &mut Descendants,
    glued: &GluedClasses,
    (seam_edges, struts, cuts): (&mut SeamEdges, &[EdgeKey], &super::slit::CutRoots),
    recorded: &BTreeSet<VertexKey>,
    band: Band,
    tol: Tol,
) -> Result<OutputStage<T>, BooleanError> {
    let points = body
        .vertices()
        .map(|(v, data)| (v, body.point_of(v, data)))
        .collect();
    #[cfg(feature = "sweep-testing")]
    OUTPUT_STAGE_POINTS.with(|s| {
        if let Some(stages) = s.borrow_mut().as_mut() {
            stages.push(
                body.vertices()
                    .map(|(v, data)| {
                        let p = body.point_of(v, data);
                        (v, [p.x, p.y, p.z].map(|c| format!("{c:?}")))
                    })
                    .collect(),
            );
        }
    });
    // One snapshot of the records serves every stage: nothing between
    // the closing and the join mints an edge that survives it.
    let split_from = crate::lineage::split_records(body);
    // The zip names the section struts it keeps (`ZipReport::struts`),
    // not a seam edge its gluing leaves with one face on both sides,
    // which the closing deletes as well: each candidate once, the named
    // struts first.
    let mut seen = BTreeSet::new();
    let candidates: Vec<EdgeKey> = struts
        .iter()
        .chain(&seam_edges.listed)
        .copied()
        .filter(|&e| seen.insert(e))
        .collect();
    let mut closed = super::slit::close_struts(body, &candidates, tol)?;
    seam_edges.retain(|e| !closed.iter().any(|c| c.edge() == *e));
    let pieces = cuts.pieces(body, &split_from);
    closed.extend(super::slit::close_cuts(
        body,
        &pieces,
        &cuts.held,
        &seam_edges.held,
        band,
        tol,
    )?);
    // Read in every profile: a cut the chase into the result's keys
    // missed would otherwise ship as an edge no author wrote.
    if !cuts
        .left_standing(body, &split_from, &seam_edges.held)
        .is_empty()
    {
        return Err(BooleanError::JoinDesync {
            what: "an edge between two pieces of a face a chart cut divided survives the \
                   closing, no seam and no author's edge: a cut the chase into the result's \
                   keys missed",
        });
    }
    let mut killed_lineage = BTreeMap::new();
    crate::lineage::record_killed_lineage(
        &mut killed_lineage,
        &split_from,
        closed.iter().map(super::slit::ClosedStrut::edge),
    );
    for row in closed
        .iter()
        .flat_map(super::slit::ClosedStrut::substitutions)
    {
        desc.substitute(row)?;
    }
    // The closing sweeps the arena, so a glued surface no face held (a
    // dropped copy's) is gone now and offers nothing.
    let merged = body.merge_coplanar_faces_glued_unjoined(glued.classes(), tol)?;
    crate::lineage::record_killed_lineage(
        &mut killed_lineage,
        &split_from,
        merged
            .groups
            .iter()
            .flat_map(|g| g.killed_edges.iter().copied()),
    );
    desc.absorb_merge(&merged)?;
    describe_minted_edges(body, &seam_edges.listed, &merged, band, tol)?;
    let slivers = super::slit::merge_slivers(body, band, tol)?;
    crate::lineage::record_killed_lineage(
        &mut killed_lineage,
        &split_from,
        slivers.iter().map(|s| s.killed),
    );
    for row in slivers.iter().flat_map(super::slit::Sliver::substitutions) {
        desc.substitute(row)?;
    }
    seam_edges.retain(|e| !slivers.iter().any(|s| s.killed == *e));
    let (edge_joins, class_zeros) = join_stage(
        body,
        desc,
        (recorded, BTreeSet::new()),
        &split_from,
        &mut killed_lineage,
        band,
        tol,
    )?;
    Ok(OutputStage {
        points,
        closed,
        merged,
        slivers,
        edge_joins,
        killed_lineage,
        class_zeros,
    })
}

/// The vertices of `points` that `body` no longer holds
/// ([`BooleanBody::dissolved`]).
fn dissolved<T: Real>(
    mut points: BTreeMap<VertexKey, Point3<T>>,
    body: &Body<T>,
) -> BTreeMap<VertexKey, Point3<T>> {
    points.retain(|&v, _| body.get_vertex(v).is_none());
    points
}

/// One output stage's vertices, each with its point rendered
/// ([`take_output_stage_points`]).
#[cfg(feature = "sweep-testing")]
pub type StagePoints = Vec<(VertexKey, [String; 3])>;

#[cfg(feature = "sweep-testing")]
thread_local! {
    /// Each vertex's point as the output stage found it, one list per
    /// [`finish_output`] call, while this thread is armed
    /// ([`arm_output_stage_points`]); `None` unarmed, and nothing is
    /// recorded.
    static OUTPUT_STAGE_POINTS: core::cell::RefCell<Option<Vec<StagePoints>>> =
        const { core::cell::RefCell::new(None) };
}

/// Arms this thread to record, at the start of every output stage, each
/// vertex's key and point before the stage's merge and join delete any
/// ([`take_output_stage_points`]), dropping anything recorded before.
/// Unarmed, the stage records nothing: only the row that asks pays for
/// it. `sweep-testing` only.
#[cfg(feature = "sweep-testing")]
pub fn arm_output_stage_points() {
    OUTPUT_STAGE_POINTS.with(|s| *s.borrow_mut() = Some(Vec::new()));
}

/// Drains what the output stages recorded on this armed thread since
/// the last drain or arming, one list per stage, and stays armed: what
/// a row needs to check that the cell a deleted vertex settles on
/// ([`Settler::settle`]) holds its point, which the result no longer
/// stores. Each coordinate is its `{:?}` rendering, as
/// [`super::zip::take_shared_points`] gives it and for its reason.
/// `None` on an unarmed thread, where nothing could have been recorded.
#[cfg(feature = "sweep-testing")]
pub fn take_output_stage_points() -> Option<Vec<StagePoints>> {
    OUTPUT_STAGE_POINTS.with(|s| s.borrow_mut().as_mut().map(core::mem::take))
}

/// One carried cell's division as the carry states it, each cell by its
/// points, each coordinate its `{:?}` rendering
/// ([`take_carried_minted`]): a vertex by its point, an edge by its two
/// ends, a face by the vertices of its boundary.
#[cfg(feature = "sweep-testing")]
#[derive(Clone, Debug)]
pub struct CarriedMinted {
    /// Every point of the division's pieces.
    pub pieces: Vec<[String; 3]>,
    /// Each minted cell's points.
    pub minted: Vec<Vec<[String; 3]>>,
}

#[cfg(feature = "sweep-testing")]
thread_local! {
    /// Each divided cell's division as the carry ([`carried`],
    /// [`place_found`]) stated them, while this thread is armed
    /// ([`arm_carried_minted`]); `None` unarmed, and nothing is
    /// recorded.
    static CARRIED_MINTED: core::cell::RefCell<Option<Vec<CarriedMinted>>> =
        const { core::cell::RefCell::new(None) };
}

/// Arms this thread to record, for every cell a boolean's carry finds
/// divided, its division's pieces and minted cells
/// ([`take_carried_minted`]), dropping anything recorded before.
/// `sweep-testing` only.
#[cfg(feature = "sweep-testing")]
pub fn arm_carried_minted() {
    CARRIED_MINTED.with(|s| *s.borrow_mut() = Some(Vec::new()));
}

/// Drains what the carries recorded on this armed thread since the last
/// drain or arming, one list per divided cell, and stays armed. `None`
/// on an unarmed thread.
#[cfg(feature = "sweep-testing")]
pub fn take_carried_minted() -> Option<Vec<CarriedMinted>> {
    CARRIED_MINTED.with(|s| s.borrow_mut().as_mut().map(core::mem::take))
}

/// Records `fate`'s division on an armed thread
/// ([`arm_carried_minted`]), its cells' points read in `body`.
#[cfg(feature = "sweep-testing")]
fn record_carried_minted<T: Real>(body: &Body<T>, fate: &crate::Fate) {
    let Some(division) = fate.division() else {
        return;
    };
    CARRIED_MINTED.with(|s| {
        if let Some(out) = s.borrow_mut().as_mut() {
            let point = |v: VertexKey| {
                body.get_vertex(v).map(|data| {
                    let p = body.point_of(v, data);
                    [p.x, p.y, p.z].map(|c| format!("{c:?}"))
                })
            };
            let points = |c: Cell| -> Vec<[String; 3]> {
                match c {
                    Cell::Vertex(v) => point(v).into_iter().collect(),
                    Cell::Edge(e) => body.edge_vertices(e).map_or_else(Vec::new, |(a, b)| {
                        [a, b].into_iter().filter_map(point).collect()
                    }),
                    Cell::Face(f) => body
                        .face_views()
                        .filter(|view| view.key() == f)
                        .flat_map(|view| view.boundary().map(|m| m.vertex()).collect::<Vec<_>>())
                        .filter_map(point)
                        .collect(),
                }
            };
            out.push(CarriedMinted {
                pieces: division.pieces.iter().flat_map(|&c| points(c)).collect(),
                minted: division.minted.iter().map(|&c| points(c)).collect(),
            });
        }
    });
}

/// D6 (M3 PR 6a): honest descriptions on boolean-minted edges AT MINT
/// TIME — the worklist is tracked lineage (the zips' surviving seam
/// edges plus every boundary edge of a face whose merge group the
/// merge door SKIPPED), never a post-hoc scan of the body. The
/// merge-kept faces' boundaries are the door's own: it re-describes
/// them before it returns ([`Body::merge_coplanar_faces`]).
/// Each worklist edge is described by [`describe_edges`].
pub(super) fn describe_minted_edges<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    seam_edges: &[crate::entity::EdgeKey],
    merged: &crate::merge_faces::MergeCoplanarOutcome,
    band: Band,
    tol: Tol,
) -> Result<(), BooleanError> {
    let worklist = describe_worklist(body, seam_edges, merged);
    // A cut wall lies in a slot of its own, and its faces are completed off
    // what the edges state of that slot.
    crate::describe::move_screw_statements(body, &worklist, tol).map_err(of_describe)?;
    // What may continue a row that stood already is a seam edge alone: the
    // worklist holds old edges too, whose rows are the ones to keep.
    crate::describe::state_one_row_a_side(body, seam_edges, tol).map_err(of_describe)?;
    // So that an edge's image on a spline wall is made and proved once: the
    // describer reads the wall beside the edge through it, and the finish
    // keeps the row.
    let spline = |surface: &geom::Surface<T>| surface.spline_chart().is_some();
    crate::describe::complete_faces_beside(body, &worklist, spline, tol);
    describe_edges(body, worklist, &merged.skipped, band, tol).map_err(of_describe)
}

/// [`describe_minted_edges`]' worklist: the seam edges that survived
/// the merge, then the skipped groups' faces' boundaries.
fn describe_worklist<T: Real>(
    body: &Body<T>,
    seam_edges: &[crate::entity::EdgeKey],
    merged: &crate::merge_faces::MergeCoplanarOutcome,
) -> Vec<crate::entity::EdgeKey> {
    let mut worklist: Vec<crate::entity::EdgeKey> = Vec::new();
    for &e in seam_edges {
        if body.get_edge(e).is_some() {
            worklist.push(e); // merge may have consumed flush seam edges
        }
    }
    // SKIPPED groups' faces' boundaries (M4 PR 5 F1: the glue those
    // groups' classification anticipated did NOT happen, so their
    // in-plane cut edges may carry descriptions citing no-longer-
    // adjacent surfaces — they must be re-checked against the ACTUAL
    // adjacency). A declared pair the door declined (a non-planar
    // carrier) enters this worklist through the same field: its faces
    // were left as the zip shipped them, and their boundaries are
    // re-checked here for the same reason.
    let skipped = boundary_edges(
        body,
        merged.skipped.iter().flat_map(|s| s.faces.iter().copied()),
    );
    worklist.extend(skipped.into_iter().map(|(_, edge)| edge));
    worklist
}

/// The boolean's refusal for an edge its describer could not describe.
/// Its line chord read in band of one of its faces is the input's (D9
/// row 1, [`crate::merge_faces::edge_on_faces_reading`]); every other
/// failure is the kernel's.
pub(super) fn of_describe(refusal: DescribeRefusal) -> BooleanError {
    match refusal {
        DescribeRefusal::Failed {
            edge,
            failure,
            cause,
            fitted,
        } => BooleanError::EdgeUndescribed {
            edge,
            failure,
            cause,
            fitted,
        },
        DescribeRefusal::Undecided { escalation, .. } => seam_refusal(escalation),
        DescribeRefusal::OffFace { .. } => AskedReading::held(AskedReading::of_off_face(&refusal)),
        DescribeRefusal::Mixed { edge, stations } => BooleanError::MixedSeam { edge, stations },
    }
}

/// **A seam edge of the result, as its re-description reads it**: the
/// dihedral of its two surfaces at `witness` over the ball of radius
/// `reach` about it, its faces' extent, whose arm rung is the seam's own
/// lever and whose reading is the seam's wedge.
#[cfg(test)]
pub(super) fn seam_class<T: Decide + crate::props::AtRestPolicy>(
    surf1: &geom::Surface<T>,
    surf2: &geom::Surface<T>,
    witness: Point3<T>,
    reach: T,
    band: Band,
) -> Result<geom_brep::DihedralClass, BooleanError> {
    let faces = [surf1, surf2].map(|s| {
        crate::pcurves::SeamSide::analytic(s)
            .unwrap_or_else(|| unreachable!("seam_class reads analytic pairs: {s:?}"))
    });
    let reach = geom_core::test_support::fixture_lever(reach);
    crate::pcurves::seam_reading(
        faces,
        witness,
        None,
        geom_brep::ReachBounds::exact(reach),
        band,
    )
    .map_err(|refusal| match refusal {
        crate::pcurves::SeamUnread::Lever(e) => seam_refusal(e.into()),
        crate::pcurves::SeamUnread::Crease(_) | crate::pcurves::SeamUnread::SmoothAtAFit => {
            unreachable!("seam_class reads analytic pairs: {surf1:?} {surf2:?}")
        }
    })
}

/// The boolean's refusal for an undecided seam reading: the seam's
/// first-order arm or wedge, by rung, or its second-order bend; a span
/// no bound carries is a limit of the kernel. The
/// boolean's decision reads the rung and the margin alone, so no
/// [`geom_brep::LeverEscalation`] is rebuilt from the two: the arm's
/// verdict is the gate's to mint.
pub(super) fn seam_refusal(escalation: geom_brep::MustCarryEscalation) -> BooleanError {
    AskedReading::of_seam(&escalation).map_or_else(
        |diag| BooleanError::SeamUnspanned {
            diag,
            spent: escalation.ran_out(),
        },
        AskedReading::raise,
    )
}

/// **A smooth seam edge of the result, one order down**: whether its
/// two surfaces determine the locus along it, by the must-carry rule
/// over the edge ([`geom_brep::must_carry_over_edge`]), at the
/// stations tier 3's must-carry arm reads.
///
/// - jet-determinate ⇒ `true`: the intrinsic `TangentIntersection` is
///   demanded;
/// - under-determined ⇒ `false`: the conventional description is the
///   honest one (coplanar planes' exact-zero jet lands here, so a planar
///   split keeps its chord description);
/// - a station that reads the seam a corner ⇒ [`SeamRefusal::Mixed`]
///   with the two stations that disagree, which the describe pass words
///   as [`BooleanError::MixedSeam`] naming its edge: the seam is smooth
///   at its witness and a corner elsewhere, so the dihedral passes
///   through the band at a point no station read, and the seam is
///   certifiable as neither (D2);
/// - every station a corner ⇒ [`SeamRefusal::Mixed`] with no stations:
///   the corner refutes the smooth reading at the witness, which is not
///   a station on every carrier (a line's is its vertices' midpoint), as
///   the smooth-premise doors refuse it;
/// - in band at a station ⇒ [`SeamRefusal::Undecided`], worded as the
///   typed escalation of the reading that raised it
///   ([`seam_refusal`]): the seam's first-order arm or wedge, by rung,
///   as [`seam_class`] ends it, or its second-order bend
///   ([`BooleanDecision::SeamJet`]). Certifiable as neither, so never
///   folded into either description (D4 ¶3).
///
/// Edge-free: the describe pass names the edge where it words a refusal.
#[cfg(test)]
pub(super) fn seam_must_carry<T: Decide>(
    surf1: &geom::Surface<T>,
    surf2: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    t0: T,
    t1: T,
    reach: T,
    band: Band,
) -> Result<SeamReading, SeamRefusal> {
    let reach = geom_core::test_support::fixture_lever(reach);
    must_carry_reading(
        surf1,
        surf2,
        carrier,
        t0,
        t1,
        geom_brep::ReachBounds::exact(reach),
        band,
    )
}

/// How one operand's keys map into the result body.
#[derive(Clone, Copy)]
pub(super) enum KeyView<'a> {
    /// Keys carried through unchanged (carve preserves keys).
    Direct,
    /// Keys bridged by the combine door's graft.
    Graft(&'a GraftMap),
    /// The operand is not part of the result.
    Absent,
}

impl KeyView<'_> {
    fn vertex(&self, v: VertexKey) -> Option<VertexKey> {
        match self {
            Self::Direct => Some(v),
            Self::Graft(g) => g.vertices.get(v).copied(),
            Self::Absent => None,
        }
    }

    fn face(&self, f: FaceKey) -> Option<FaceKey> {
        match self {
            Self::Direct => Some(f),
            Self::Graft(g) => g.faces.get(f).copied(),
            Self::Absent => None,
        }
    }

    fn edge(&self, e: EdgeKey) -> Option<EdgeKey> {
        match self {
            Self::Direct => Some(e),
            Self::Graft(g) => g.edges.get(e).copied(),
            Self::Absent => None,
        }
    }

    /// The clone edge whose image is `e`, the inverse of [`Self::edge`].
    fn edge_from(&self, e: EdgeKey) -> Option<EdgeKey> {
        match self {
            Self::Direct => Some(e),
            Self::Graft(g) => g
                .edges
                .iter()
                .find_map(|(from, &to)| (to == e).then_some(from)),
            Self::Absent => None,
        }
    }

    /// The clone face whose image is `f`, the inverse of [`Self::face`].
    fn face_from(&self, f: FaceKey) -> Option<FaceKey> {
        match self {
            Self::Direct => Some(f),
            Self::Graft(g) => g
                .faces
                .iter()
                .find_map(|(from, &to)| (to == f).then_some(from)),
            Self::Absent => None,
        }
    }
}

/// **Whose keys a cell the carry reads is in.** On a re-entry
/// ([`Pass::CutIn`]) the two differ by the cut-ins: a carried record
/// names a cell of the op's input, and a row the op found or decided
/// names one of the re-cut operand; outside a re-entry they agree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Keys {
    /// The op's input's.
    Input,
    /// The re-cut operand's.
    Recut,
}

/// The D5 descendant map (M3 PR 6a, PR 5 review R5): what the op made
/// of each operand cell before the result's keys (a re-entry's sphere
/// cut-ins, then the join's divisions, chords and null-edge copies) and
/// the result-stage entity replacement — seam-zip vertex fusions and
/// `merge_coplanar_faces` face absorption — as old key → surviving
/// key rows, extending the graft's key lineage so a contact record
/// drops ONLY when its coincidence is consumed (entity gone, not
/// renamed). Re-derivation at the 3′ gate is rejected as
/// scan-to-bless (F1); the descendants ARE the mint-time knowledge.
pub(super) struct Descendants {
    /// The vertex fusions, in mint order, result keys: the zips'
    /// ([`Self::absorb_fusions`]).
    vertices: Fusions,
    /// Each operand's null-edge copies, in its clone keys: the vertices
    /// one null edge joins, on one point by construction.
    copies: [Vec<(VertexKey, VertexKey)>; 2],
    /// Each operand's chords along its own edges, `(edge, chord)` in
    /// its clone keys, read before its key view: the join minted
    /// `chord` on a segment that IS `edge` (`join::Connected::along`),
    /// so where the op drops `edge`, the chord holds its interior.
    /// Read forward only where `edge` left the result
    /// ([`Self::live`]); read backward, a chord as the edge it lies
    /// along, wherever it is ([`output_input_end`]).
    along: [Vec<(EdgeKey, EdgeKey)>; 2],
    /// Each operand's face divisions, `(new face, divided-from face)` in
    /// its clone keys, read before its key view: the join's chord-mef
    /// fragments, read after [`Self::cut_fragments`] where a face is the
    /// op's input's ([`Self::divisions`]). A division keeps the divided
    /// face's key on one piece, whichever piece that is, so a record
    /// naming the face is read through all of its pieces
    /// ([`operand_fate`], [`place_found`]).
    fragments: [crate::lineage::FaceDivisions; 2],
    /// Each operand's arcs a re-entry's sphere cut-ins split, `(new
    /// vertex, new edge, split edge)` in its clone keys and mint order
    /// ([`Pass::CutIn`]): read before the reduction's own splits, so an
    /// edge of the op's input is read through both ([`edge_pieces`]).
    arcs: [Vec<(VertexKey, EdgeKey, EdgeKey)>; 2],
    /// Each operand's face divisions a re-entry's sphere cut-ins made
    /// before the join, `(new face, divided-from face)` in its clone keys
    /// and mint order ([`Pass::CutIn`], [`Self::divisions`]).
    cut_fragments: [Vec<(FaceKey, FaceKey)>; 2],
    /// Each operand's faces the join killed, `(killed face, face
    /// holding its region)` in its clone keys: a division's fragment the
    /// join merged back (`join::Connected::absorbed`). Checked where each
    /// row is added, so it cannot cycle.
    absorbed: [crate::lineage::Substitutions<FaceKey>; 2],
    /// Every other substitution, dead cell → the cell that holds its
    /// interior now, result keys: a zipped ring edge → its seam edge, a
    /// cell the merge swallowed → the kept face, a joined vertex or
    /// edge → the joined edge. Checked where each row is added, so it
    /// cannot cycle.
    cells: crate::lineage::Substitutions,
    /// The vertices that the pairing of the sheets on one run parted per cone
    /// ([`super::sheets::pair_by_material`]), `(copy, vertex)`, result keys,
    /// on one point key each ([`parted_ends`]).
    parted: Vec<(VertexKey, VertexKey)>,
    /// The edges of each run that it paired again, result keys
    /// ([`along_runs`]).
    runs: Vec<Vec<EdgeKey>>,
}

impl Default for Descendants {
    // Each lineage list names itself where it is made (`LineageRows`).
    fn default() -> Self {
        Self {
            vertices: Fusions::new(crate::lineage::LineageRows::Fusions),
            copies: Default::default(),
            along: Default::default(),
            fragments: [(); 2].map(|()| {
                crate::lineage::FaceDivisions::new(crate::lineage::LineageRows::FaceDivisions)
            }),
            arcs: Default::default(),
            cut_fragments: Default::default(),
            absorbed: [(); 2].map(|()| {
                crate::lineage::Substitutions::new(crate::lineage::LineageRows::Substitutions)
            }),
            cells: crate::lineage::Substitutions::new(crate::lineage::LineageRows::Substitutions),
            parted: Vec::new(),
            runs: Vec::new(),
        }
    }
}

impl Descendants {
    /// The two ends of each of the reduction's null edges, per operand.
    pub(super) fn null_copies<T: Real>(
        null_edges: &[super::BoolNullEdgeRecord<T>],
    ) -> [Vec<(VertexKey, VertexKey)>; 2] {
        let mut copies = [Vec::new(), Vec::new()];
        for r in null_edges {
            copies[r.operand.index()].push((r.attr.below_end, r.attr.above_end));
        }
        copies
    }

    /// The map that also reaches each v-v group's null-edge copies
    /// ([`carry`]).
    pub(super) fn with_copies(self, copies: [Vec<(VertexKey, VertexKey)>; 2]) -> Self {
        Self { copies, ..self }
    }

    /// The map that also reaches the chords the join minted along each
    /// operand's own edges ([`Self::along`]).
    pub(super) fn with_along(self, along: [Vec<(EdgeKey, EdgeKey)>; 2]) -> Self {
        Self { along, ..self }
    }

    /// The map that also reads each operand's face divisions
    /// ([`Self::fragments`]).
    pub(super) fn with_fragments(self, fragments: [crate::lineage::FaceDivisions; 2]) -> Self {
        Self { fragments, ..self }
    }

    /// The map that also reads what a re-entry's cut-ins made in each
    /// operand ([`Self::cut_fragments`], [`Self::arcs`]).
    pub(super) fn with_cut_ins(self, cuts: &CutsPerOperand) -> Self {
        Self {
            cut_fragments: [cuts[0].divisions.clone(), cuts[1].divisions.clone()],
            arcs: [cuts[0].arc_splits.clone(), cuts[1].arc_splits.clone()],
            ..self
        }
    }

    /// `side`'s face divisions a face in `keys` is read through: the
    /// cut-ins' and then the join's for a face of the op's input, the
    /// join's alone for one of the re-cut operand, which the cut-ins had
    /// already divided.
    fn divisions(&self, side: Operand, keys: Keys) -> impl Iterator<Item = &(FaceKey, FaceKey)> {
        let cut: &[(FaceKey, FaceKey)] = match keys {
            Keys::Input => &self.cut_fragments[side.index()],
            Keys::Recut => &[],
        };
        cut.iter().chain(self.fragments[side.index()].rows())
    }

    /// The map that also reads the faces the join killed
    /// ([`Self::absorbed`]).
    pub(super) fn with_absorbed(
        self,
        absorbed: [crate::lineage::Substitutions<FaceKey>; 2],
    ) -> Self {
        Self { absorbed, ..self }
    }

    /// The clone face holding `f`'s region: `f`, or the face the join
    /// merged it into, followed while that one was merged too.
    fn holding(&self, side: Operand, f: FaceKey) -> FaceKey {
        self.absorbed[side.index()].survivor(f)
    }

    /// `v` and every vertex null edges join it to, transitively, in
    /// `side`'s clone keys. Not a [`crate::lineage::Descent`]: a null
    /// edge's two ends are a pair, not a row from one to the other, so
    /// the walk follows each row both ways and stops at a vertex it has
    /// met (the null-copy closure's other spellings are
    /// `emit/crossing-sense-carries-five-copies-of-the-null-copy-closure`).
    fn copies_of(&self, side: Operand, v: VertexKey) -> Vec<VertexKey> {
        let rows = &self.copies[side.index()];
        let mut out = vec![v];
        let mut i = 0;
        while let Some(&at) = out.get(i) {
            for &(x, y) in rows {
                let other = if x == at {
                    y
                } else if y == at {
                    x
                } else {
                    continue;
                };
                if !out.contains(&other) {
                    out.push(other);
                }
            }
            i += 1;
        }
        out
    }

    /// The cells, result keys, that hold others' interiors beside their own
    /// ([`Self::cells`]).
    fn grown(&self) -> impl Iterator<Item = Cell> + '_ {
        self.cells.rows().iter().map(|&(_, by)| by)
    }

    /// Every vertex fusion in result keys, in mint order.
    pub(super) fn vertex_merges(&self) -> Fusions {
        self.vertices.clone()
    }

    /// A zip's fusions ([`Self::absorb_fusions`]) and edge merges.
    ///
    /// # Errors
    ///
    /// As [`Self::absorb_fusions`].
    pub(super) fn absorb_zip(&mut self, rep: &super::zip::ZipReport) -> Result<(), BooleanError> {
        self.absorb_fusions(&rep.vertex_merges)?;
        for &(dead, kept) in &rep.edge_merges {
            if dead != kept {
                self.substitute((Cell::Edge(dead), Cell::Edge(kept)))?;
            }
        }
        Ok(())
    }

    /// What the pairing of the sheets on one run made of the vertices
    /// ([`super::sheets::pair_by_material`]), its copies into `copies`.
    ///
    /// # Errors
    ///
    /// As [`Self::absorb_fusions`].
    fn absorb_pairing(
        &mut self,
        paired: &super::sheets::Paired,
        copies: &mut crate::lineage::ConeCopies,
    ) -> Result<(), BooleanError> {
        let before = self.vertices.rows().len();
        for &(row, after) in &paired.copies {
            copies.push(row, before + after)?;
            self.parted.push(row);
        }
        self.runs.extend_from_slice(&paired.runs);
        self.absorb_fusions(&paired.fused)
    }

    /// Vertex fusions `(dead, kept)`, result keys: a zip's.
    ///
    /// # Errors
    ///
    /// [`BooleanError::LineageRow`] where `merges` names a key the
    /// fusions before it killed ([`Fusions::extend`]).
    fn absorb_fusions(&mut self, merges: &Fusions) -> Result<(), BooleanError> {
        self.vertices.extend(merges)?;
        Ok(())
    }

    /// The merge's lineage, each cell a group killed onto its kept face
    /// ([`MergedGroup::substitutions`](crate::merge_faces::MergedGroup::substitutions)).
    ///
    /// # Errors
    ///
    /// As [`Self::substitute`], at the first row that refuses.
    pub(super) fn absorb_merge(
        &mut self,
        merged: &crate::merge_faces::MergeCoplanarOutcome,
    ) -> Result<(), BooleanError> {
        // The boolean merges unjoined (`finish_output`): its joins are
        // written by its own join stage, after the re-description.
        debug_assert!(
            merged.joins.is_empty(),
            "absorb_merge: the boolean's merge is the unjoined one, so it reports no join"
        );
        merged
            .groups
            .iter()
            .flat_map(crate::merge_faces::MergedGroup::substitutions)
            .try_for_each(|row| self.substitute(row))
    }

    /// Records that `by` holds `dead`'s interior now, as `(dead, by)`.
    ///
    /// # Errors
    ///
    /// [`BooleanError::LineageRow`] of the list's refusal: a row that maps a cell to
    /// itself, or names a cell an earlier row retired.
    pub(super) fn substitute(&mut self, row: (Cell, Cell)) -> Result<(), BooleanError> {
        self.cells.push(row).map_err(Into::into)
    }

    /// Operand `side`'s cell, read through its key `view`, the zips'
    /// fusions (a vertex), then the substitution rows (an absorbed face
    /// among them) until live: `None` where
    /// the chain ends at a dead cell with no row (the cell left the
    /// result). An edge whose chain ends so is read on through the
    /// chords the join minted along it ([`Self::along`]), each by the
    /// same chain: the one that is live holds it.
    ///
    /// # Errors
    ///
    /// [`BooleanError::JoinDesync`] where two chords along one edge both
    /// reach a live cell, and they are not one: two edges cannot both
    /// hold one edge's interior. The rows themselves cannot cycle: each
    /// was checked where it was added ([`crate::lineage::Substitutions`]).
    pub(super) fn live<T: Real>(
        &self,
        body: &Body<T>,
        side: Operand,
        view: &KeyView<'_>,
        cell: Cell,
    ) -> Result<Option<Cell>, BooleanError> {
        if let Some(c) = self.chained(body, view, cell) {
            return Ok(Some(c));
        }
        let Cell::Edge(edge) = cell else {
            return Ok(None);
        };
        let mut held = None;
        let rows = &self.along[side.index()];
        for &(_, chord) in rows.iter().filter(|&&(e, _)| e == edge) {
            // A chord is minted, never an `along` row's edge, so one
            // hop ends the read.
            match (held, self.chained(body, view, Cell::Edge(chord))) {
                (_, None) => {}
                (None, Some(c)) => held = Some(c),
                (Some(h), Some(c)) if h == c => {}
                (Some(_), Some(_)) => {
                    return Err(BooleanError::JoinDesync {
                        what: "two live edges hold one edge's interior through the join's chords",
                    });
                }
            }
        }
        Ok(held)
    }

    /// [`Self::live`] without the chord rows.
    fn chained<T: Real>(&self, body: &Body<T>, view: &KeyView<'_>, cell: Cell) -> Option<Cell> {
        let start = match cell {
            Cell::Vertex(v) => view
                .vertex(v)
                .map(|k| Cell::Vertex(self.vertices.survivor(k))),
            Cell::Edge(e) => view.edge(e).map(Cell::Edge),
            Cell::Face(f) => view.face(f).map(Cell::Face),
        };
        self.cells.chase(start?, |c| c.held_by(body)).ok()
    }
}

/// What [`piece_reading`] read of one piece.
#[derive(Debug)]
pub(super) enum PieceRead {
    /// The point is strictly inside the piece.
    In,
    /// The point is off the piece's carrier, or outside its region.
    NotIn,
    /// The point is on the piece's boundary, which says nothing of the
    /// points beside it.
    OnBoundary,
    /// The read failed: the containment door's refusal, or `None` where
    /// a curved face's region gives no verdict.
    Unread(Option<ContainError>),
}

/// How [`piece_reading`] types an in-band margin of the containment door.
#[derive(Clone, Copy)]
pub(super) enum DoorInBand {
    /// A first reading of a point against the face: the door's own
    /// decision, whose margin is the operands' geometry.
    Containment,
}

/// Whether `face` holds `q` strictly inside it, typing an in-band margin
/// of the containment door as `door` says. `q` is the midpoint of a
/// piece of an edge whose carrier the slit's parting decided lies on the
/// face's surface (`slit::holding`, after `carrier_on_surface` read
/// `Placed::On`), on it to within the band with no margin carried here,
/// so `q` is settled there ([`crate::held::Held::settled`]) and placed
/// with no on-plane decision ([`crate::contain::placement_on_carrier`]).
/// A reading definitely off a curved face's carrier (a planar face's
/// placement never says so) contradicts that decision, a kernel defect
/// ([`piece_reads`]).
///
/// # Errors
///
/// [`BooleanError::Escalated`] on the door's margin in band, typed as
/// `door` says; [`BooleanError::ClassificationInvariant`] where the point
/// reads off the carrier.
pub(super) fn piece_reading<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
    door: DoorInBand,
) -> Result<PieceRead, BooleanError> {
    let held = crate::held::Held::settled(q);
    piece_reads(
        crate::contain::placement_on_carrier(body, face, held, band).map(|(at, ..)| at),
        door,
    )
}

/// [`piece_reading`]'s reading of the door's answer.
///
/// # Errors
///
/// As [`piece_reading`].
fn piece_reads(
    read: Result<crate::contain::CurvedPlacement, ContainError>,
    door: DoorInBand,
) -> Result<PieceRead, BooleanError> {
    use crate::contain::CurvedPlacement;
    match read {
        Ok(CurvedPlacement::Trim(Some(FaceContainment::In))) => Ok(PieceRead::In),
        Ok(CurvedPlacement::Trim(Some(FaceContainment::Out))) => Ok(PieceRead::NotIn),
        Ok(CurvedPlacement::Trim(Some(
            FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_),
        ))) => Ok(PieceRead::OnBoundary),
        Ok(CurvedPlacement::OffCarrier) => Err(BooleanError::ClassificationInvariant {
            what: PIECE_OFF_CARRIER,
        }),
        Ok(CurvedPlacement::Trim(None)) => Ok(PieceRead::Unread(None)),
        Err(why @ ContainError::Escalated { .. }) => Err(match door {
            DoorInBand::Containment => AskedReading::held(AskedReading::of_contain(&why)),
        }),
        Err(ContainError::StaleFace(face)) => crate::contain::driver_face_stale(face),
        // Listed rather than wildcarded: a new door refusal is routed
        // here deliberately.
        Err(
            refusal @ (ContainError::RayExhausted(_)
            | ContainError::EmptyLoop(_)
            | ContainError::LoopUnreadable(_)
            | ContainError::Uncrossable(_)
            | ContainError::Curved(_)
            | ContainError::ArcEndClearOfCorners(_)),
        ) => Ok(PieceRead::Unread(Some(refusal))),
    }
}

/// [`piece_reading`]'s invariant where a piece's midpoint reads off the
/// curved face's carrier the slit's parting decided its edge lies on.
const PIECE_OFF_CARRIER: &str = "a piece of an edge reads off the curved face's carrier its edge \
     was decided to lie on";

/// **What a result's records are carried from**, read off the reduction
/// before its finish: each operand's carried records as the cell pairs
/// of its input, citing the operand's record each is
/// ([`Backing::Carried`]); and each tie two pierces of one ring make, a
/// vertex pair the ring joined by a value decision of this op's, on two
/// point keys (a pair on one point key is structure and is not listed).
/// Neither is placed here: the one carry places both on the result
/// ([`carry`]).
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] where a ring tie's vertex does not
/// resolve in its clone.
pub(super) fn ledger<T: crate::props::AtRestPolicy>(
    red: &BooleanReduction<T>,
    decls: &Glue<T>,
    (scaffold, cut): ([&BTreeSet<FaceKey>; 2], [&Body<T>; 2]),
    along: &[Vec<(EdgeKey, EdgeKey)>; 2],
) -> Result<Ledger, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let mut carried = [
        carried_rows(&decls.records_a, Operand::A),
        carried_rows(&decls.records_b, Operand::B),
    ];
    let mut pending = red.pending.clone();
    let mut pierced = Vec::new();
    for tie in &red.ring_ties {
        let clone = match tie.operand {
            Operand::A => &red.a,
            Operand::B => &red.b,
        };
        let key = |v: VertexKey| {
            clone
                .get_vertex(v)
                .map(|d| d.point)
                .ok_or_else(|| desync("a ring tie's vertex does not resolve in its clone"))
        };
        if key(tie.a)? == key(tie.b)? {
            continue;
        }
        let ring = red
            .ring_of(tie.operand.other(), tie.a)
            .ok_or_else(|| desync("a ring tie's pierce is served by no ring"))?;
        let k = decide_one(
            &mut pending,
            (tie.operand, Cell::Vertex(tie.a)),
            (tie.operand, Cell::Vertex(tie.b)),
            tie.margin,
        );
        pierced.push((
            k,
            (tie.operand.other(), Cell::Face(red.pierce_rings[ring].face)),
        ));
        carried[tie.operand.index()].push((
            [Cell::Vertex(tie.a), Cell::Vertex(tie.b)],
            Cites::decided(k),
        ));
    }
    Ok(Ledger {
        discovered: red.contacts.clone(),
        carried,
        pending,
        pierced,
        mints: red.mints.clone(),
        recorded: red.coincidences.clone(),
        glued: red.glued.clone(),
        incidence: [
            Incidence::of(&red.a, scaffold[0], cut[0], &along[0]),
            Incidence::of(&red.b, scaffold[1], cut[1], &along[1]),
        ],
        copies: red.copies.clone(),
    })
}

/// One operand's carried records as input cell pairs, each citing the
/// operand's record it is.
fn carried_rows(records: &OperandRecords, side: Operand) -> Vec<([Cell; 2], Cites)> {
    let input = side.input();
    records
        .rows()
        .iter()
        .map(|c| {
            (
                c.contact.cells(),
                Cites::one(Backing::Carried {
                    input,
                    record: c.record,
                }),
            )
        })
        .collect()
}

/// Records a decision `first` and `second` are one, by `margin`, as a
/// pending row ([`super::reduce::pend`]), and returns its index.
fn decide_one(
    pending: &mut Vec<PendingRow>,
    first: End,
    second: End,
    margin: geom_core::MarginDiag,
) -> u32 {
    crate::coincidence::index(super::reduce::pend(
        pending,
        PendingRow::on(first, second, Some(margin)),
    ))
}

/// **Everything a result's records are carried from**: the reduction's
/// own records, each operand's carried records and ring ties
/// ([`ledger`]), every decision a record may cite, in decision order,
/// and what the reduction made of each operand's cells.
pub(super) struct Ledger {
    /// The reduction's working set, citing rows of `pending`.
    discovered: ReductionContacts,
    /// Each operand's carried records and ring ties, input cell pairs.
    carried: [Vec<([Cell; 2], Cites)>; 2],
    /// The reduction's decisions, then the ring ties'.
    pending: Vec<PendingRow>,
    /// Each ring tie's decision in `pending`, with the face its two
    /// pierces pierced ([`super::PierceRingRecord::face`]).
    pierced: Vec<(u32, End)>,
    /// Where the reduction minted each vertex, which reads it back to the
    /// input cell it lies in ([`super::Mints`]).
    mints: super::Mints,
    /// The coincidences the op recorded before its records were carried.
    recorded: Vec<crate::Coincidence>,
    /// Each pending row the op recorded already, with its index in
    /// `recorded` ([`super::BooleanReduction::glued`]).
    glued: Vec<(u32, u32)>,
    /// Each operand clone's faces around each vertex and edge, before
    /// the finish discards any.
    incidence: [Incidence; 2],
    /// Each operand's null-edge copies.
    copies: [crate::lineage::NullEdgeCopies; 2],
}

impl Ledger {
    /// `refusal` of a row of `side`'s carried list, whose index it holds,
    /// as the op states it. A carried record cites the operand's record it
    /// is; a ring tie, listed after them, cites the reduction's decision.
    fn refused(&self, side: Operand, refusal: crate::CarryRefusal) -> BooleanError {
        let rows = &self.carried[side.index()];
        let k = refusal.record() as usize;
        match rows.get(k).and_then(|(_, cites)| operand_record(cites)) {
            Some(record) => BooleanError::CarryRefused {
                row: super::RefusedRow::Carried(side),
                refusal: refusal.renumbered(record),
            },
            None => {
                let ties = rows
                    .iter()
                    .take(k)
                    .filter(|(_, cites)| operand_record(cites).is_none())
                    .count();
                BooleanError::CarryRefused {
                    row: super::RefusedRow::RingTie(side),
                    refusal: refusal.renumbered(crate::coincidence::index(ties)),
                }
            }
        }
    }
}

/// **The faces around each cell of an operand's clone**, read before
/// the finish, the join's null faces (`scaffold`, which the zip
/// consumes) left out: a vertex or edge the finish deleted is one it
/// removed where every face around it was discarded.
#[derive(Default)]
pub(super) struct Incidence {
    vertex: BTreeMap<VertexKey, Vec<FaceKey>>,
    edge: BTreeMap<EdgeKey, Vec<FaceKey>>,
    /// The cells the cut minted beside a null face: the section the join
    /// cut along, each with every cell of its kind in the clone on the
    /// same points, itself among them: a vertex on its point, an edge
    /// between its two. They are read from where the cells lie, not from
    /// the op's records, so they are whatever lies there: the section's
    /// copy across a null face, a cell of the operand's own that the cut
    /// left whole, or, between an edge's two points, an edge that runs
    /// another way, which [`Interior::is_copy`] tells apart.
    section: BTreeMap<Cell, Vec<Cell>>,
    /// The join's null faces: a division's fragment that became one
    /// holds none of the divided face's region.
    scaffold: BTreeSet<FaceKey>,
    /// Each pair of edges a division asked of, the lesser key first, and
    /// whether the two are one path: `None` where that did not read
    /// ([`Interior::is_copy`]).
    paths: std::cell::RefCell<BTreeMap<[EdgeKey; 2], Option<bool>>>,
    /// Each chord the join minted along an edge of the operand's own,
    /// with that edge (`join::Connected::along`), still whole. That the
    /// chord runs the edge from end to end is decided before the join: the
    /// sector reading puts each end's germ on the edge
    /// ([`super::Locus::OnEdge`]), the matcher joins two germs on one edge
    /// alone (`join::partners`), and each stands at an end of it
    /// (`join::locus_end`). Each is decided to the band, and so is the
    /// record: the chord can stand off the edge by what a reading calls
    /// zero.
    ///
    /// A row is of the two as they were at the mint. A chord split since
    /// has no row, and an edge split since no longer ends where its chord
    /// does, so no piece is read as the whole. Without the first, a closed
    /// edge and its chord, each split at one point, could pair two halves
    /// that share both ends.
    along: BTreeMap<EdgeKey, EdgeKey>,
}

/// **Whether a section edge is a copy of an edge between its two points
/// did not read**, so whether the face its cut divided holds it inside is
/// not known. The record that asked refuses
/// ([`crate::CarryRefusal::DivisionUnread`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PathUnread;

/// **What reads the cells a face's division minted inside it**: the
/// clone's [`Incidence`], and the clone itself, whose curves tell a copy
/// of a section edge from an edge that joins the same two points another
/// way. Only a division a record asks for reads a curve.
struct Interior<'a, T: Real> {
    incidence: &'a Incidence,
    clone: &'a Body<T>,
    band: Band,
}

impl<T: Real> Clone for Interior<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Real> Copy for Interior<'_, T> {}

impl<T: geom::StoresFoot> Interior<'_, T> {
    /// The cells the division of one face into `fragments` minted in
    /// its interior: each edge between two of them (a chord) or between
    /// one and a null face (the section the cut ran along), and each
    /// vertex no face but them bounds (where chords meet inside it), or
    /// them and null faces (the section's). A section cell is in the
    /// interior only where every copy of it in the clone
    /// ([`Self::is_copy`]) also bounds only fragments: a section along the
    /// face's boundary has a copy that bounds the neighbouring face, the
    /// cut's own or the operand's boundary edge, and is none of the
    /// divided face's cells.
    ///
    /// # Errors
    ///
    /// [`PathUnread`] where the answer for a section edge turns on a copy
    /// that did not read.
    fn chords(self, fragments: &[FaceKey]) -> Result<Vec<Cell>, PathUnread> {
        let Incidence { vertex, edge, .. } = self.incidence;
        let only_fragments =
            |fs: &[FaceKey]| !fs.is_empty() && fs.iter().all(|f| fragments.contains(f));
        let elsewhere = |c: Cell| {
            !match c {
                Cell::Edge(e) => edge.get(&e),
                Cell::Vertex(v) => vertex.get(&v),
                Cell::Face(_) => None,
            }
            .is_some_and(|fs| only_fragments(fs))
        };
        let cells = edge
            .iter()
            .map(|(&e, fs)| (Cell::Edge(e), fs))
            .chain(vertex.iter().map(|(&v, fs)| (Cell::Vertex(v), fs)));
        let mut inside = Vec::new();
        for (c, fs) in cells.filter(|(_, fs)| only_fragments(fs)) {
            if fs.iter().any(|f| f != &fs[0]) {
                inside.push(c);
                continue;
            }
            let Some(there) = self.incidence.section.get(&c) else {
                continue;
            };
            // One copy that bounds another face settles it, whatever did
            // not read beside it.
            let (mut on_boundary, mut unread) = (false, false);
            for t in there.iter().copied().filter(|&t| elsewhere(t)) {
                match self.is_copy(c, t) {
                    Ok(copy) => on_boundary |= copy,
                    Err(PathUnread) => unread = true,
                }
                if on_boundary {
                    break;
                }
            }
            match (on_boundary, unread) {
                (true, _) => {}
                (false, true) => return Err(PathUnread),
                (false, false) => inside.push(c),
            }
        }
        Ok(inside)
    }

    /// Whether `t`, a cell on section cell `c`'s points, is a copy of it:
    /// a vertex always, and an edge where the two run one path
    /// ([`crate::census::edges_are_one_path`]). The halves of a circle
    /// join the same two points and are no copies. Each pair of edges is
    /// read once.
    ///
    /// A chord the join minted along the operand's own edge is that edge's
    /// copy by the join's record ([`Incidence::along`]), and so are two
    /// along one edge: no curve is read for them. Two splines fitted apart
    /// to one rim run together all the way, which the census's walk for
    /// their meetings does not settle.
    fn is_copy(self, c: Cell, t: Cell) -> Result<bool, PathUnread> {
        let (Cell::Edge(e), Cell::Edge(t)) = (c, t) else {
            return Ok(true);
        };
        let of = |e: EdgeKey| self.incidence.along.get(&e).copied().unwrap_or(e);
        if of(e) == of(t) {
            return Ok(true);
        }
        let pair = if e <= t { [e, t] } else { [t, e] };
        let known = self.incidence.paths.borrow().get(&pair).copied();
        let read = known.unwrap_or_else(|| {
            let read = crate::census::edges_are_one_path(self.clone, (e, t), self.band).ok();
            self.incidence.paths.borrow_mut().insert(pair, read);
            read
        });
        read.ok_or(PathUnread)
    }
}

impl Incidence {
    /// The incidence of `clone`, the operand `cut` as the cut left it.
    /// A cell `cut` holds is the operand's own, never section, even
    /// where a null face lies beside it. `along` is the join's chords
    /// along the operand's edges, `(edge, chord)` in clone keys.
    fn of<T: Real>(
        clone: &Body<T>,
        scaffold: &BTreeSet<FaceKey>,
        cut: &Body<T>,
        along: &[(EdgeKey, EdgeKey)],
    ) -> Self {
        let real = |fs: Vec<FaceKey>| -> Vec<FaceKey> {
            fs.into_iter().filter(|f| !scaffold.contains(f)).collect()
        };
        let mut section = Vec::new();
        let edge = clone
            .edges()
            .filter_map(|(e, _)| {
                let (f0, f1) = crate::readback::edge_sides(clone, e).ok()?.faces();
                if (scaffold.contains(&f0) || scaffold.contains(&f1)) && cut.get_edge(e).is_none() {
                    section.push(Cell::Edge(e));
                }
                Some((e, real(vec![f0, f1])))
            })
            .collect();
        let vertex = faces_by_vertex(clone)
            .into_iter()
            .map(|(v, fs)| {
                if fs.iter().any(|f| scaffold.contains(f)) && cut.get_vertex(v).is_none() {
                    section.push(Cell::Vertex(v));
                }
                (v, real(fs))
            })
            .collect();
        // Each cell's points: a vertex's, an edge's two ends'.
        let point = |v: VertexKey| clone.get_vertex(v).map(|d| d.point);
        let points = |c: Cell| match c {
            Cell::Vertex(v) => point(v).map(|p| (p, p)),
            Cell::Edge(e) => clone.edge_vertices(e).and_then(|(a, b)| {
                let (p, q) = (point(a)?, point(b)?);
                Some(if p <= q { (p, q) } else { (q, p) })
            }),
            Cell::Face(_) => None,
        };
        let mut on: BTreeMap<(bool, (PointKey, PointKey)), Vec<Cell>> = BTreeMap::new();
        for c in clone
            .edges()
            .map(|(e, _)| Cell::Edge(e))
            .chain(clone.vertices().map(|(v, _)| Cell::Vertex(v)))
        {
            if let Some(at) = points(c) {
                on.entry((matches!(c, Cell::Edge(_)), at))
                    .or_default()
                    .push(c);
            }
        }
        let section = section
            .into_iter()
            .map(|c| {
                let there = points(c)
                    .and_then(|at| on.get(&(matches!(c, Cell::Edge(_)), at)))
                    .cloned()
                    .unwrap_or_else(|| vec![c]);
                (c, there)
            })
            .collect();
        Self {
            vertex,
            edge,
            section,
            scaffold: scaffold.clone(),
            paths: Default::default(),
            along: {
                let split: BTreeSet<EdgeKey> =
                    crate::lineage::split_records(clone).into_values().collect();
                along
                    .iter()
                    .filter(|(_, chord)| !split.contains(chord))
                    .map(|&(edge, chord)| (chord, edge))
                    .collect()
            },
        }
    }
}

/// One operand's own records re-entering an op, in its keys: the cell
/// pairs alone, each citing the operand's record it is
/// ([`Backing::Carried`]), in the carry's kind order. A carried row's
/// class is the recipe's and stays there; what an op carries through its
/// cells is the record.
#[derive(Clone, Debug, Default)]
pub(super) struct Rows {
    rows: Vec<Cited<Contact>>,
}

impl Rows {
    /// Adds a landing in clone keys, filed after the rows of its kind, or
    /// where its pair is already here adds its citations.
    ///
    /// # Errors
    ///
    /// [`BooleanError::JoinDesync`] where `x` and `y` are one cell.
    fn push(&mut self, x: Cell, y: Cell, cites: Cites) -> Result<(), BooleanError> {
        let pair = Contact::of(x, y).map_err(|_| BooleanError::JoinDesync {
            what: "a carried record landed on one cell of its operand's clone twice",
        })?;
        match self.rows.iter_mut().find(|r| r.record == pair) {
            Some(r) => r.cites = r.cites.union(&cites),
            None => {
                crate::contact_records::file_by_kind(&mut self.rows, Cited::new(pair, cites), |r| {
                    r.record
                })
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn of(carried: &OperandRecords, side: Operand) -> Self {
        let input = side.input();
        Self {
            rows: carried
                .rows()
                .iter()
                .map(|c| {
                    Cited::new(
                        c.contact,
                        Cites::one(Backing::Carried {
                            input,
                            record: c.record,
                        }),
                    )
                })
                .collect(),
        }
    }
}

/// One end of a record entering [`carry`]: the arena it is keyed in
/// and the cell.
pub(super) type End = (Operand, Cell);

/// A record entering [`carry`], operand-tagged: its two ends and what
/// it cites.
type Tagged<'a> = ([End; 2], &'a Cites);

/// The reduction's working set as tagged rows
/// ([`ReductionContacts::rows`]).
fn tagged(d: &ReductionContacts) -> Vec<Tagged<'_>> {
    d.rows().collect()
}

/// **The substitution door**: every contact record an op holds, in
/// result keys. Each operand's carried records go through the one carry
/// ([`carried`]): placed on the result by what the op made of each input
/// cell, by lineage where the op kept both cells and by the census's own
/// record confirm where it divided one (D1). The reduction's own
/// records are rewritten through the operand views and the descendant
/// map: a record whose cell an op replaced now names the replacement (a
/// fused vertex its survivor, an absorbed face its kept face, a zipped
/// ring edge its seam edge, a cell the merge swallowed the face it lies
/// in, a joined vertex or edge the edge the join made, an edge the op
/// dropped the chord the join minted along it, [`Descendants::live`]);
/// a face the join divided after the record was written, the pairs of
/// its pieces and chords whose interiors meet ([`place_found`]). Such a
/// record leaves only where its cell left the result with no such row,
/// or where its two cells became one or incident, which is structure
/// ([`record`]).
///
/// **Vertex records are carried as groups.** Records that share a
/// vertex end, discovered and carried alike, are one group, closed
/// transitively: every cell in it lies at one point, the shared
/// key's. A vertex end stands for itself and its null-edge copies, and
/// an edge end a `(vertex, edge)` record attaches to its vertex's group.
/// Every two distinct, non-incident cells the group's ends map to are
/// recorded, though no single record named that pair: what the ops'
/// own coincidences imply, read from keys and never from positions.
/// A pair landing on two edges is an edge-edge record (two joined
/// vertices that coincided: the edges cross or overlap there), and one
/// landing on an edge and a face an edge-face record.
///
/// **A vertex a zip fused** is read as any other. Where the seam cut the
/// face a vertex-on-face record named, the vertex bounds a piece of it
/// now, and the record is structure ([`place_found`]); elsewhere it rests
/// on the face still, and the record lands.
///
/// **Every record cites the decisions that back it** (D1 (ii)). A
/// record one input record became cites what that record cited; a pair
/// a group implies cites every record on every shortest chain of
/// records joining its two cells in the group, so no chain is picked
/// over another; a pair of two copies of one vertex cites the records
/// that put the vertex in its group.
///
/// **Every decision the op took with a margin is a row**, cited or
/// not (D10 `[coincidence.door]`): emitted in decision order after the
/// op's own coincidences, the records renumbered onto them, each
/// spelled in its inputs' cells ([`spell`]). A decision
/// with no margin (a transverse pierce's landing) placed topology and
/// is not a coincidence (D1); a surviving record whose decisions all
/// decided no margin is a touch without a decision, which the op
/// refuses rather than ship.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] where two chords along one edge both
/// hold its interior ([`Descendants::live`]);
/// [`BooleanError::ClassificationInvariant`] on a surviving record no
/// decision backs.
pub(super) fn carry<T: Decide + AtRestPolicy>(
    body: &Body<T>,
    ledger: &Ledger,
    views: [&KeyView<'_>; 2],
    desc: &Descendants,
    discarded: [&BTreeSet<FaceKey>; 2],
    clones: [&Body<T>; 2],
    band: Band,
) -> Result<Carried, BooleanError> {
    let mut pending = ledger.pending.clone();
    let ([a, b], owned) = carried(
        body,
        ledger,
        views,
        desc,
        (discarded, clones),
        &mut pending,
        band,
    )?;
    let joint = std::cell::OnceCell::new();
    let mut records = carry_rows(
        body,
        &tagged(&ledger.discovered),
        [&a, &b],
        views,
        (desc, &ledger.incidence, discarded),
        Some(Clones {
            bodies: clones,
            mints: &ledger.mints,
            joint: &joint,
        }),
        false,
        band,
    )?;
    for row in owned {
        records.push(row, CrossingOf::Edges);
    }
    along_runs(body, desc, &mut records);
    parted_ends(body, desc, &mut records);
    let (cited, coincidences) = cite_rows(records.records, ledger, &pending)?;
    records.records = cited;
    Ok((records, coincidences))
}

/// **The touches along each run whose sheets were paired again**
/// ([`super::sheets`]), added to `records`. Every edge of a run passes one
/// point of it, so every two of the cells that hold them now touch there. A
/// pairing leaves two edges on a run where the reduction read one of them
/// against a third, so a touch can be implied by others and be no record of
/// its own. It cites what the records on every shortest chain between the two
/// cite, as a pair that a vertex group implies does ([`carry`]). Where no chain
/// joins them nothing is said, and tier 3′ finds the touch.
fn along_runs<T: Real>(body: &Body<T>, desc: &Descendants, records: &mut OpContacts) {
    for run in &desc.runs {
        let cells: BTreeSet<Cell> = (run.iter())
            .filter_map(|&e| {
                desc.cells
                    .chase(Cell::Edge(e), |c| c.held_by(body))
                    .ok()
                    .filter(|c| !matches!(c, Cell::Vertex(_)))
            })
            .collect();
        let links: Vec<([Cell; 2], Cites)> = (records.records().rows().iter())
            .map(|r| (r.record.cells(), r.cites.clone()))
            .filter(|(pair, _)| pair.iter().all(|c| cells.contains(c)))
            .collect();
        let steps = |from: Cell| {
            let mut steps = BTreeMap::from([(from, 0_usize)]);
            let mut reached = vec![from];
            let mut next = 0;
            while let Some(&at) = reached.get(next) {
                next += 1;
                for ([x, y], _) in &links {
                    let to = match (*x == at, *y == at) {
                        (true, false) => *y,
                        (false, true) => *x,
                        _ => continue,
                    };
                    if !steps.contains_key(&to) {
                        steps.insert(to, steps[&at] + 1);
                        reached.push(to);
                    }
                }
            }
            steps
        };
        let steps: BTreeMap<Cell, _> = cells.iter().map(|&c| (c, steps(c))).collect();
        for (&x, from_x) in &steps {
            for (&y, from_y) in steps.range(x..).skip(1) {
                let Some(&length) = from_x.get(&y).filter(|&&n| n > 1) else {
                    continue;
                };
                let between = |p: &Cell, q: &Cell| {
                    (from_x.get(p).zip(from_y.get(q))).is_some_and(|(a, b)| a + 1 + b == length)
                };
                let cites = (links.iter())
                    .filter(|([p, q], _)| between(p, q) || between(q, p))
                    .map(|(_, cites)| cites.clone())
                    .reduce(|a, b| a.union(&b));
                if let Some(cites) = cites {
                    // Either operand names the pair: both cells are the result's.
                    records.record(body, (Operand::A, x), (Operand::A, y), cites);
                }
            }
        }
    }
}

/// **The touches of the vertices that a pairing of sheets parted**
/// ([`super::sheets`]), added to `records`: of two copies of one vertex, one
/// whose cell the output stage took into a face or an edge leaves the other
/// touching that cell. Two that are both vertices are one point by their key,
/// which is structure.
///
/// The vertex ends an edge that lies along the run, and the record of that
/// edge in the cell says that the vertex is on it: a record of the vertex
/// cites what that one cites. Where no record names such an edge nothing is
/// said of the vertex, and tier 3′ finds the touch.
fn parted_ends<T: Real>(body: &Body<T>, desc: &Descendants, records: &mut OpContacts) {
    let now = |v: VertexKey| {
        let at = Cell::Vertex(desc.vertices.survivor(v));
        desc.cells.chase(at, |c| c.held_by(body)).ok()
    };
    // Every two copies of one vertex, by the vertex each row leads back to.
    let root = |v: VertexKey| {
        let mut v = v;
        while let Some(&(_, of)) = desc.parted.iter().find(|&&(copy, _)| copy == v) {
            v = of;
        }
        v
    };
    let mut classes: BTreeMap<VertexKey, BTreeSet<Cell>> = BTreeMap::new();
    for &(copy, of) in &desc.parted {
        let class = classes.entry(root(of)).or_default();
        class.extend([copy, of].into_iter().filter_map(now));
    }
    for class in classes.values() {
        for &vertex in class {
            let Cell::Vertex(v) = vertex else { continue };
            for &cell in class.iter().filter(|c| !matches!(c, Cell::Vertex(_))) {
                let ends = |c: Cell| match c {
                    Cell::Edge(e) => (body.edge_vertices(e)).is_some_and(|(x, y)| x == v || y == v),
                    Cell::Vertex(_) | Cell::Face(_) => false,
                };
                let backing = (records.records().rows().iter())
                    .filter(|r| {
                        let [x, y] = r.record.cells();
                        (x == cell && ends(y)) || (y == cell && ends(x))
                    })
                    .map(|r| r.cites.clone())
                    .reduce(|a, b| a.union(&b));
                if let Some(cites) = backing {
                    // Either operand names the pair: both cells are the result's.
                    records.record(body, (Operand::A, vertex), (Operand::A, cell), cites);
                }
            }
        }
    }
}

/// **The one carry, for the boolean** (D1): each operand's carried
/// records ([`Ledger::carried`]) placed on the result through what the
/// op made of each input cell ([`operand_fate`]), by the one carry's
/// placement ([`crate::contact_records::landings`]), each landing restated
/// in its operand's clone keys so the vertex groups read it as they
/// read the reduction's records ([`carry_rows`]). The members a
/// division names removed are the operand clone's discarded cells, read
/// in `clones`, the operand clones as the cuts left them, against every
/// clone cell of the record's other cell. Two cells the op
/// minted on a record's two cells that meet at a point are decided at
/// this door ([`minted_meeting`]): the tool has many faces, so a
/// meeting one face did not make is a value coincidence (D10), and the
/// landing cites the decision beside the record: the meeting of the
/// record's own two input cells, one row however many such points they
/// meet at.
///
/// Beside them, the landings on the cells that own a touch a join
/// restated ([`crate::contact_records::Landing::owned`]), in result keys: no input
/// cell's image names such a cell, so it has no clone key, and it needs
/// none, since its pair is placed.
///
/// # Errors
///
/// [`BooleanError::CarryRefused`] for a record the carry refuses;
/// [`BooleanError::JoinDesync`] for a cell that left the result with no
/// row stating its removal, or a minted meeting this door has no
/// decision for; [`BooleanError::Escalated`] (`VertexOnVertex`) where a
/// minted meeting of two vertices is in band.
fn carried<T: Decide + AtRestPolicy>(
    body: &Body<T>,
    ledger: &Ledger,
    views: [&KeyView<'_>; 2],
    desc: &Descendants,
    (discarded, clones): ([&BTreeSet<FaceKey>; 2], [&Body<T>; 2]),
    pending: &mut Vec<PendingRow>,
    band: Band,
) -> Result<([Rows; 2], Vec<Cited<Contact>>), BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let mut out = [Rows::default(), Rows::default()];
    let mut owned = Vec::new();
    let mut confirms = crate::contact_records::Confirms::new(1);
    for (s, side) in Operand::BOTH.into_iter().enumerate() {
        let rows = &ledger.carried[s];
        if rows.is_empty() {
            continue;
        }
        let mut lineage = crate::Lineage::new().glued().with_grown(desc.grown());
        let mut back: Vec<Back> = Vec::new();
        // Each cell with the first row that names it.
        let mut cells: BTreeMap<Cell, usize> = BTreeMap::new();
        for (row, (pair, _)) in rows.iter().enumerate() {
            for &c in pair {
                cells.entry(c).or_insert(row);
            }
        }
        let mut removed = crate::contact_records::RemovedIn {
            body: clones[s],
            members: None,
            cells: BTreeMap::new(),
        };
        for (x, row) in cells {
            let (fate, all) = operand_fate(
                body,
                ledger,
                (side, views[s]),
                desc,
                (discarded[s], clones[s], band),
                (row, x),
                &mut back,
            )?;
            removed.cells.insert(x, all);
            #[cfg(feature = "sweep-testing")]
            record_carried_minted(body, &fate);
            lineage = lineage
                .with(x, fate)
                .unwrap_or_else(|e| unreachable!("each cell is stated once: {e:?}"));
        }
        let pairs: Vec<[Cell; 2]> = rows.iter().map(|&(c, _)| c).collect();
        let landed = crate::contact_records::landings(
            &pairs,
            &lineage,
            (&[body], core::slice::from_ref(&removed)),
            &mut confirms,
            band,
            T::region_lane(),
        )
        .map_err(|refusal| ledger.refused(side, refusal))?;
        for l in landed {
            let (cells, cites) = &rows[l.row];
            if l.owned {
                owned.push(Cited::new(l.pair, cites.clone()));
                continue;
            }
            let clone = |i: usize| {
                back.iter()
                    .find(|b| {
                        b.input == cells[i]
                            && crate::contact_records::conventional_edge(body, b.result) == l.at[i]
                    })
                    .map(|b| b.clone)
                    .ok_or_else(|| desync("a carried record landed on a cell no image names"))
            };
            let (x, y) = (clone(0)?, clone(1)?);
            let mut cites = cites.clone();
            if l.minted {
                match decided_already(ledger, pending, side, [x, y]) {
                    Some(Already::Structure) => {}
                    Some(Already::Decided(k)) => cites = cites.union(&Cites::decided(k)),
                    None => {
                        let (margin, site) = match l.meeting {
                            Some(met) => (met.margin, crate::DecisionSite::MintedEdgesMeet),
                            None => (
                                minted_meeting(body, l.at, band)?,
                                crate::DecisionSite::VertexFusion,
                            ),
                        };
                        let k = met_at_the_door(
                            pending,
                            [(side, cells[0]), (side, cells[1])],
                            margin,
                            site,
                        );
                        cites = cites.union(&Cites::decided(k));
                    }
                }
            }
            out[s].push(x, y, cites)?;
        }
    }
    Ok((out, owned))
}

/// **The operand clones as the cuts left them**, where the boolean
/// reads the members a division names removed: each clone, the edge
/// splits that read a cell's pieces there ([`clone_cells`]), and the two
/// clones in one body (A's copied, B's grafted in), made the first time
/// a row across the two operands reads one.
#[derive(Clone, Copy)]
struct Clones<'b, T: Real> {
    bodies: [&'b Body<T>; 2],
    mints: &'b super::Mints,
    joint: &'b std::cell::OnceCell<(Body<T>, GraftMap)>,
}

impl<'b, T: geom_brep::ScalarLanes> Clones<'b, T> {
    /// The two clones in one body, and B's keys there.
    ///
    /// # Errors
    ///
    /// As the graft.
    fn joint(self) -> Result<&'b (Body<T>, GraftMap), BooleanError> {
        if let Some(joint) = self.joint.get() {
            return Ok(joint);
        }
        let mut body = self.bodies[0].clone();
        let (map, _) = crate::graft::graft_solids_minted(&mut body, self.bodies[1])?;
        Ok(self.joint.get_or_init(|| (body, map)))
    }
}

/// `side`'s clone cell `c` in the joint body ([`Clones::joint`]).
fn in_joint(map: &GraftMap, side: Operand, c: Cell) -> Option<Cell> {
    let view = match side {
        Operand::A => KeyView::Direct,
        Operand::B => KeyView::Graft(map),
    };
    match c {
        Cell::Vertex(v) => view.vertex(v).map(Cell::Vertex),
        Cell::Edge(e) => view.edge(e).map(Cell::Edge),
        Cell::Face(f) => view.face(f).map(Cell::Face),
    }
}

/// The operand's record a carried row is: the one it cites.
fn operand_record(cites: &Cites) -> Option<u32> {
    match cites.iter().collect::<Vec<_>>()[..] {
        [Backing::Carried { record, .. }] => Some(record),
        _ => None,
    }
}

/// One image of a carried record's input cell: the result cell, and the
/// operand clone's cell it is the live image of.
struct Back {
    input: Cell,
    result: Cell,
    clone: Cell,
}

/// **What the boolean made of operand `side`'s input cell `x`** (D1), in
/// result keys, each image's clone cell logged in `back`. The cell's
/// clone cells are the vertex and its null-edge copies
/// ([`Descendants::copies_of`]); an edge's pieces after a re-entry's
/// cut-ins and the reduction's splits, with the vertices they minted
/// between them ([`edge_pieces`]); a face's fragments after the
/// cut-ins' and the join's divisions ([`Descendants::fragments`]), with
/// the chords between them. Each is read through the key view and
/// the descendant map ([`Descendants::live`]). One the result does not
/// hold is removed only where the op discarded it: a face the finish
/// discarded, or an edge or vertex every face around which it
/// discarded (`discarded`, [`Incidence`]); it is a removed member of
/// the cell's division, in clone keys. Beside the fate, every clone
/// cell of `x`, kept or removed. `row` is the row of
/// [`Ledger::carried`] that asks, which a refusal names, and `clone` the
/// operand clone as the cuts left it.
///
/// # Errors
///
/// [`BooleanError::CarryRefused`] ([`crate::CarryRefusal::DivisionUnread`])
/// for a face whose division does not read ([`Interior::chords`]);
/// [`BooleanError::JoinDesync`] for a clone cell the result does not hold
/// and the op did not discard, or a division minting a face
/// ([`fate_of`]); as [`Descendants::live`].
fn operand_fate<T: geom::StoresFoot>(
    body: &Body<T>,
    ledger: &Ledger,
    (side, view): (Operand, &KeyView<'_>),
    desc: &Descendants,
    (discarded, clone, band): (&BTreeSet<FaceKey>, &Body<T>, Band),
    (row, x): (usize, Cell),
    back: &mut Vec<Back>,
) -> Result<(crate::Fate, Vec<Cell>), BooleanError> {
    let incidence = &ledger.incidence[side.index()];
    let interior = Interior {
        incidence,
        clone,
        band,
    };
    let CloneCells {
        pieces,
        minted,
        divided,
    } = clone_cells(desc, interior, &ledger.mints, (side, Keys::Input), x).map_err(
        |PathUnread| {
            let record = crate::coincidence::index(row);
            ledger.refused(
                side,
                crate::CarryRefusal::DivisionUnread { record, cell: x },
            )
        },
    )?;
    let removed = |c: Cell| stated_removed(incidence, discarded, c);
    let all: Vec<Cell> = pieces.iter().chain(&minted).copied().collect();
    let mut gone = Vec::new();
    let pieces = imaged(
        body,
        desc,
        (side, view),
        &removed,
        x,
        pieces,
        &mut gone,
        back,
    )?;
    let minted = imaged(
        body,
        desc,
        (side, view),
        &removed,
        x,
        minted,
        &mut gone,
        back,
    )?;
    Ok((fate_of(pieces, minted, divided, gone)?, all))
}

/// A cell's fate from its live pieces and minted cells and the clone
/// cells it lost: removed where none is left, held by its pieces where it
/// is neither divided nor lost any part, and otherwise divided, the lost cells its
/// removed members. Minted cells are read as a division's are
/// ([`crate::contact_records::minted_read`]): one whose live image is one of the
/// pieces is that piece. A face reaches `minted` only that way, where
/// the output stage's merge took a chord into the fragment it divides;
/// what the merge leaves is the cell's interior between its pieces.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] where a face is left among the minted
/// cells: a chord imaged to a face that is none of the pieces.
fn fate_of(
    pieces: Vec<Cell>,
    minted: Vec<Cell>,
    divided: bool,
    gone: Vec<Cell>,
) -> Result<crate::Fate, BooleanError> {
    use crate::lineage::Division;
    let mut division = Division {
        pieces,
        minted,
        removed: gone,
    };
    division.minted = crate::contact_records::minted_read(&division, |c| c);
    if division.minted.iter().any(|c| matches!(c, Cell::Face(_))) {
        return Err(BooleanError::JoinDesync {
            what: "a division mints a face that is none of its pieces",
        });
    }
    let Division {
        pieces,
        minted,
        removed: gone,
    } = division;
    Ok(match (pieces.is_empty(), !divided && gone.is_empty()) {
        (true, _) if minted.is_empty() => crate::Fate::Removed,
        (false, true) => crate::Fate::Held(
            crate::Holders::of(pieces)
                .unwrap_or_else(|| unreachable!("a cell with a piece is held by one")),
        ),
        _ => crate::Fate::Divided(Division {
            pieces,
            minted,
            removed: gone,
        }),
    })
}

/// What one operand cell became in its clone: its pieces, the cells
/// minted between them, and whether it is divided.
struct CloneCells {
    pieces: Vec<Cell>,
    minted: Vec<Cell>,
    divided: bool,
}

impl CloneCells {
    /// Every clone cell of the cell, pieces then minted.
    fn all(&self) -> Vec<Cell> {
        self.pieces.iter().chain(&self.minted).copied().collect()
    }
}

/// **Operand cell `x`'s clone cells** in `side`'s clone, read in `keys`:
/// a vertex and its null-edge copies ([`Descendants::copies_of`]); an
/// edge's pieces and the vertices minted between them ([`edge_pieces`]);
/// a face's fragments and the chords and section between them
/// ([`face_fragments`], [`Interior::chords`]).
///
/// # Errors
///
/// As [`Interior::chords`], for a face.
fn clone_cells<T: geom::StoresFoot>(
    desc: &Descendants,
    interior: Interior<'_, T>,
    mints: &super::Mints,
    (side, keys): (Operand, Keys),
    x: Cell,
) -> Result<CloneCells, PathUnread> {
    let copies = |v: VertexKey| desc.copies_of(side, v).into_iter().map(Cell::Vertex);
    Ok(match x {
        Cell::Vertex(v) => CloneCells {
            pieces: copies(v).collect(),
            minted: Vec::new(),
            divided: false,
        },
        Cell::Edge(e) => {
            let (keys, ms) = edge_pieces(desc, mints, side, e);
            CloneCells {
                divided: keys.len() > 1,
                pieces: keys.into_iter().map(Cell::Edge).collect(),
                minted: ms.into_iter().flat_map(copies).collect(),
            }
        }
        Cell::Face(f) => {
            let scaffold = &interior.incidence.scaffold;
            let fragments = face_fragments(desc, scaffold, (side, keys), f);
            CloneCells {
                divided: fragments.len() > 1,
                minted: interior.chords(&fragments)?,
                pieces: fragments.into_iter().map(Cell::Face).collect(),
            }
        }
    })
}

/// Face `f`'s pieces in `side`'s clone keys: the fragments the
/// divisions `f`'s `keys` read ([`Descendants::divisions`]) left of it,
/// each read through the faces the join merged back
/// ([`Descendants::holding`]), the join's null faces (`scaffold`) left
/// out. It is divided where they are more than one.
fn face_fragments(
    desc: &Descendants,
    scaffold: &BTreeSet<FaceKey>,
    (side, keys): (Operand, Keys),
    f: FaceKey,
) -> Vec<FaceKey> {
    let mut fragments: Vec<FaceKey> = Vec::new();
    for g in crate::lineage::Descent::of(f, desc.divisions(side, keys)).cells() {
        let g = desc.holding(side, g);
        if !scaffold.contains(&g) && !fragments.contains(&g) {
            fragments.push(g);
        }
    }
    fragments
}

/// Input edge `e`'s pieces in `side`'s clone keys, in order along it,
/// and the vertices minted between them ([`crate::lineage::split_pieces`]): the
/// arcs a re-entry's cut-ins split ([`Descendants::arcs`]), then the
/// reduction's splits ([`super::Mints`]).
fn edge_pieces(
    desc: &Descendants,
    mints: &super::Mints,
    side: Operand,
    e: EdgeKey,
) -> (Vec<EdgeKey>, Vec<VertexKey>) {
    let arcs = desc.arcs[side.index()]
        .iter()
        .map(|&(vertex, new, split)| (split, vertex, new));
    crate::lineage::split_pieces(e, arcs.chain(mints.of(side)))
}

/// Whether the op stated the removal of `c`, a clone cell: a face it
/// discarded, or an edge or vertex every real face around which it
/// discarded ([`Incidence`]).
fn stated_removed(incidence: &Incidence, discarded: &BTreeSet<FaceKey>, c: Cell) -> bool {
    let all_discarded = |fs: Option<&Vec<FaceKey>>| {
        fs.is_some_and(|fs| !fs.is_empty() && fs.iter().all(|f| discarded.contains(f)))
    };
    match c {
        Cell::Face(f) => discarded.contains(&f),
        Cell::Edge(e) => all_discarded(incidence.edge.get(&e)),
        Cell::Vertex(v) => all_discarded(incidence.vertex.get(&v)),
    }
}

/// The live images of `cells`, clone cells of input cell `x`, each
/// logged in `back`; one the result does not hold is pushed on `gone`
/// where its removal is stated.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] for a cell the result does not hold
/// whose removal is not stated; as [`Descendants::live`].
#[allow(clippy::too_many_arguments)]
fn imaged<T: Real>(
    body: &Body<T>,
    desc: &Descendants,
    (side, view): (Operand, &KeyView<'_>),
    removed: &dyn Fn(Cell) -> bool,
    x: Cell,
    cells: Vec<Cell>,
    gone: &mut Vec<Cell>,
    back: &mut Vec<Back>,
) -> Result<Vec<Cell>, BooleanError> {
    let mut out: Vec<Cell> = Vec::new();
    for c in cells {
        match desc.live(body, side, view, c)? {
            Some(r) => {
                back.push(Back {
                    input: x,
                    result: r,
                    clone: c,
                });
                if !out.contains(&r) {
                    out.push(r);
                }
            }
            None if removed(c) => {
                if !gone.contains(&c) {
                    gone.push(c);
                }
            }
            None => {
                return Err(BooleanError::JoinDesync {
                    what: "a carried record's cell left the result with no row stating its \
                           removal",
                });
            }
        }
    }
    Ok(out)
}

/// The result's vertices an operand's carried vertex-vertex records
/// name, read through [`operand_fate`] as [`carried`] reads them, before
/// the output stage's join: the vertices whose touch a record of the
/// result will name though the join runs an edge through it
/// (`edge_join::free_vertices`).
///
/// # Errors
///
/// As [`operand_fate`].
fn carried_vertices<T: geom::StoresFoot>(
    body: &Body<T>,
    ledger: &Ledger,
    views: [&KeyView<'_>; 2],
    desc: &Descendants,
    (discarded, clones): ([&BTreeSet<FaceKey>; 2], [&Body<T>; 2]),
    band: Band,
) -> Result<BTreeSet<VertexKey>, BooleanError> {
    let mut back: Vec<Back> = Vec::new();
    for (s, side) in Operand::BOTH.into_iter().enumerate() {
        for (row, &(pair, _)) in ledger.carried[s].iter().enumerate() {
            if let [x @ Cell::Vertex(_), y @ Cell::Vertex(_)] = pair {
                for c in [x, y] {
                    let _ = operand_fate(
                        body,
                        ledger,
                        (side, views[s]),
                        desc,
                        (discarded[s], clones[s], band),
                        (row, c),
                        &mut back,
                    )?;
                }
            }
        }
    }
    Ok(back
        .iter()
        .filter_map(|b| match b.result {
            Cell::Vertex(v) => Some(v),
            _ => None,
        })
        .collect())
}

/// **The output stage's one key rule**: the vertices of every
/// vertex-vertex record of the result move onto one point key
/// ([`record_classes`]), on every path a boolean builds by. Run
/// after [`carry`], on the records the result ships; `views` say
/// which operand's point each key holds ([`PointOwners`]).
///
/// # Errors
///
/// As [`record_classes`] and `zip::share_points`.
fn share_recorded_points<T: Decide + AtRestPolicy>(
    body: &mut Body<T>,
    (contacts, coincidences): (&ContactRecords, &[crate::Coincidence]),
    views: [&KeyView<'_>; 2],
    tol: Tol,
) -> Result<(), BooleanError> {
    let band = Band::linear(tol)?;
    let classes = record_classes(body, contacts, coincidences, band)?;
    super::zip::share_points(body, &classes, &PointOwners::of(views), tol)
}

/// **Which operand's point each of the result's point keys holds**:
/// the operand whose graft put a point there, and otherwise the
/// operand whose keys the result holds directly. `zip::share_points`
/// reads it to keep the first-written side's point
/// ([`super::glue::FIRST_WRITTEN`]).
pub(super) struct PointOwners {
    grafted: BTreeMap<PointKey, Operand>,
    direct: Option<Operand>,
}

impl PointOwners {
    pub(super) fn of([a, b]: [&KeyView<'_>; 2]) -> Self {
        let mut grafted = BTreeMap::new();
        let mut direct = None;
        for (operand, view) in [(Operand::A, a), (Operand::B, b)] {
            match view {
                KeyView::Graft(g) => grafted.extend(g.points.values().map(|&k| (k, operand))),
                KeyView::Direct => direct = direct.or(Some(operand)),
                KeyView::Absent => {}
            }
        }
        Self { grafted, direct }
    }

    /// Whether `k` holds the first-written side's point.
    pub(super) fn is_first_written(&self, k: PointKey) -> bool {
        self.grafted.get(&k).copied().or(self.direct) == Some(super::glue::FIRST_WRITTEN)
    }
}

/// **Two vertices a record says touch sit on one point key.** A
/// boolean that decides from values that two vertices of its operands
/// coincide puts them on one point key in its result, whether they are
/// cones of one solid's pinch or touching corners of two solids in an
/// assembly. A vertex-vertex record of the result states that the two
/// are one point: the op decided it (the carry refuses a record no
/// decision backs, and every decision it emits decided its margin
/// Zero), or an operand carried it in, landed by lineage on vertices
/// the op kept or confirmed by the census where it divided one
/// (`contact_records::landings`). Moving a vertex onto another's key moves
/// geometry on the record's word, so each pair on two keys has its gap
/// decided Zero at `band` first (D10): a carried pair apart is the
/// caller's stale record, refused, and never moves a vertex. Every key
/// the records reach, through their pairs and through the keys their
/// vertices share, then names one point, and the classes of two or more
/// keys are returned for `zip::share_points`.
/// The records themselves stay, citing their decisions, which is what
/// the `unproven-coincidence` lint reads.
///
/// # Errors
///
/// [`BooleanError::CarryRefused`] ([`crate::CarryRefusal::Stale`]) for a
/// carried pair whose two points are apart, and
/// [`BooleanError::JoinDesync`] for a decided one;
/// [`BooleanError::Escalated`] (`VertexOnVertex`) where a gap is in
/// band; [`BooleanError::JoinDesync`] where a record's vertex does not
/// resolve in `body`.
fn record_classes<T: Decide>(
    body: &Body<T>,
    contacts: &crate::ContactRecords,
    coincidences: &[crate::Coincidence],
    band: Band,
) -> Result<Vec<super::zip::PointClass>, BooleanError> {
    let key = |v: VertexKey| {
        body.get_vertex(v)
            .map(|d| d.point)
            .ok_or(BooleanError::JoinDesync {
                what: "a vertex-vertex record names a vertex the result does not hold",
            })
    };
    let mut roots = crate::union_find::Roots::new();
    for row in contacts.rows() {
        let crate::ContactKind::VertexVertex(a, b) = row.kind() else {
            continue;
        };
        let (ka, kb) = (key(a)?, key(b)?);
        if ka != kb && !vertices_meet(body, [a, b], BooleanOpsRead::SharedRecordPoints, band)?.0 {
            let carried = row.cites.iter().find_map(|b| match b {
                Backing::Carried { input, record } => Some((input, record)),
                Backing::Decided(_) => None,
            });
            return Err(match carried {
                Some((input, record)) => BooleanError::CarryRefused {
                    row: super::RefusedRow::Carried(Operand::of_input(input).unwrap_or_else(
                        || {
                            unreachable!(
                                "a boolean's row cites a record carried in by input {input}, \
                                 though a boolean's inputs are its two operands"
                            )
                        },
                    )),
                    refusal: crate::CarryRefusal::Stale { record },
                },
                None => BooleanError::JoinDesync {
                    what: "a decided vertex-vertex record names two points apart",
                },
            });
        }
        roots.join(ka, kb);
    }
    #[cfg_attr(not(feature = "sweep-testing"), allow(unused_mut))]
    let mut classes = super::zip::classes(&roots);
    // The margins each class's records cite, for the test witness
    // (`take_shared_points`).
    #[cfg(feature = "sweep-testing")]
    for row in contacts.rows() {
        let crate::ContactKind::VertexVertex(a, _) = row.kind() else {
            continue;
        };
        let Some(class) = classes.get_mut(&roots.find(key(a)?)) else {
            continue;
        };
        for cite in row.cites.iter() {
            if let crate::Backing::Decided(k) = cite
                && let Some(c) = coincidences.get(k as usize)
            {
                class.margins.push(c.margin);
            }
        }
    }
    #[cfg(not(feature = "sweep-testing"))]
    let _ = coincidences;
    Ok(classes.into_values().collect())
}

/// The records `carry_rows` left and every decision the op took with a
/// margin, each spelled in its inputs' cells ([`spell`]) and emitted
/// after the op's own coincidences in decision order, the records'
/// citations renumbered onto them ([`carry`]).
fn cite_rows(
    records: ContactRecords,
    ledger: &Ledger,
    pending: &[PendingRow],
) -> Result<(ContactRecords, Vec<crate::Coincidence>), BooleanError> {
    let decided = records.decided();
    if decided.last().is_some_and(|&k| k as usize >= pending.len()) {
        return Err(BooleanError::JoinDesync {
            what: "a contact record cites a decision the reduction did not make",
        });
    }
    // A row the op recorded already (a tangency the glue door decided)
    // is cited where it stands: one decision, one row.
    let mut coincidences = ledger.recorded.clone();
    let mut used = Vec::new();
    let mut at = Vec::new();
    for (k, row) in pending.iter().enumerate() {
        // A decision with no margin (a transverse pierce's landing) is
        // not a coincidence, and a record citing only such is refused
        // below.
        let Some(margin) = row.margin else { continue };
        let k = crate::coincidence::index(k);
        let mut faces = ledger.pierced.iter().filter(|&&(p, _)| p == k);
        let through = faces.next().map(|&(_, face)| face);
        debug_assert!(
            faces.all(|&(_, face)| Some(face) == through),
            "decision {k} is tied against two pierced faces: {:?}",
            ledger.pierced
        );
        let (cells, more, relation) = spell(row.cells, through.as_slice(), row.relation, |end| {
            input_read(end, &ledger.mints)
        })?;
        used.push(k);
        if let Some(&(_, c)) = ledger.glued.iter().find(|&&(p, _)| p == k) {
            let recorded = &coincidences[c as usize];
            if recorded.cells != cells || recorded.more != more || recorded.relation != relation {
                return Err(BooleanError::JoinDesync {
                    what: "a decision the op recorded already names other cells than its row",
                });
            }
            at.push(c);
            continue;
        }
        at.push(crate::coincidence::index(coincidences.len()));
        coincidences.push(crate::Coincidence {
            cells,
            more,
            relation,
            site: row.site,
            margin,
            discharge: crate::Discharge::of(margin),
        });
    }
    let records = records
        .renumbered(|k| used.binary_search(&k).ok().map(|rank| at[rank]))
        .map_err(|_| BooleanError::ClassificationInvariant {
            what: "a contact record surviving into the result cites no decision",
        })?;
    Ok((records, coincidences))
}

/// **The rows of the class Zeros the joins acted on**
/// (`[coincidence.door]`): one [`crate::DecisionSite::CarrierJoin`] row per
/// join made on an iso-family or a carrier reading, naming the two
/// edges as the input edges they lie on ([`join_input_edge`]), `gone`
/// first, decided one carrier continuing through the joined vertex
/// ([`crate::Relation::SameOriented`]). A chord the join minted along an
/// input edge reads as that edge ([`Descendants::along`]), so a join onto
/// it is a row. Two pieces of one input edge are one construction read
/// twice, and an edge the op minted on no input edge (a section edge, a
/// chord across a face) lies on no input edge, so neither is a row: the
/// first is structure, the second is
/// `work/pcert/a-join-onto-an-op-minted-edge-records-no-row.md`. Each
/// edge is read by the op's one read-back `read`, which after a parting
/// reads a cell the parting minted as the cell it was minted from
/// ([`ReadBack`]).
fn join_rows<F: Fn(Cell) -> Result<End, Unspelled>>(
    zeros: &[crate::edge_join::ClassZero],
    read: &ReadBack<F>,
) -> Vec<crate::Coincidence> {
    zeros
        .iter()
        .filter_map(|z| {
            let gone = join_input_edge(z.gone, read)?;
            let kept = join_input_edge(z.kept, read)?;
            (gone != kept).then_some(crate::Coincidence {
                cells: [gone, kept],
                more: [None; 3],
                relation: crate::Relation::SameOriented,
                site: crate::DecisionSite::CarrierJoin,
                margin: z.margin,
                discharge: crate::Discharge::of(z.margin),
            })
        })
        .collect()
}

/// The input edge the edge `e` lies on, by the op's one read-back
/// ([`ReadBack::input_end`]); `None` for an edge the op minted, or one
/// whose lineage that reading does not follow.
fn join_input_edge<F: Fn(Cell) -> Result<End, Unspelled>>(
    e: EdgeKey,
    read: &ReadBack<F>,
) -> Option<crate::RowCell> {
    read.input_end(Cell::Edge(e))
        .ok()
        .map(|(input, cell)| crate::RowCell::Input { input, cell })
}

/// **The op's one read-back from the result's cells to its input's**:
/// `read` takes a cell of the body as it came to the parting to the cell
/// of the op's input it lies in ([`output_input_end`]), and the parting
/// writes into it each cell it mints ([`super::slit::part_riders`]), so
/// every reading after the parting takes a cell the parting minted to the
/// cell it was minted from first. The rows read cells only through
/// [`Self::input_end`], so no reading after a parting can leave the
/// parting's lineage out.
pub(super) struct ReadBack<F> {
    read: F,
    /// Each edge the parting minted, to the edge of the body as it came
    /// in that it was minted from, on its carrier: each division's pieces
    /// of the edge and of every loop edge it crossed, each piece of a
    /// boundary edge an end rests on, each parting's twin.
    edges: crate::lineage::Minted<EdgeKey>,
    /// Each face the parting divided off another, to that face.
    faces: crate::lineage::Minted<FaceKey>,
}

impl<F: Fn(Cell) -> Result<End, Unspelled>> ReadBack<F> {
    /// The read-back `read`, before any parting.
    pub(super) fn new(read: F) -> Self {
        Self {
            read,
            edges: crate::lineage::Minted::new(crate::lineage::LineageRows::EdgeDivisions(None)),
            faces: crate::lineage::Minted::new(crate::lineage::LineageRows::FaceDivisions),
        }
    }

    /// The cell of the op's input `cell` lies in: a cell the parting
    /// minted read as the cell it was minted from, then by `read`. A
    /// vertex is read as given: the parting's lineage holds no vertex,
    /// and no row reads one back here (a parting's row is an edge and a
    /// face, a join's two edges).
    ///
    /// # Errors
    ///
    /// `read`'s ([`Unspelled`]).
    pub(super) fn input_end(&self, cell: Cell) -> Result<End, Unspelled> {
        (self.read)(match cell {
            Cell::Edge(e) => Cell::Edge(self.edges.root(e)),
            Cell::Face(f) => Cell::Face(self.faces.root(f)),
            Cell::Vertex(_) => cell,
        })
    }

    /// Records that the parting minted edge `new` from `from`.
    ///
    /// # Errors
    ///
    /// [`crate::lineage::Minted::push`]'s.
    pub(super) fn minted_edge(
        &mut self,
        row: (EdgeKey, EdgeKey),
    ) -> Result<(), crate::lineage::RowRefusal> {
        self.edges.push(row)
    }

    /// Records that the parting divided face `new` off `from`.
    ///
    /// # Errors
    ///
    /// [`crate::lineage::Minted::push`]'s.
    pub(super) fn minted_face(
        &mut self,
        row: (FaceKey, FaceKey),
    ) -> Result<(), crate::lineage::RowRefusal> {
        self.faces.push(row)
    }

    /// **Every edge of `body` reads back to an input edge or as one the op
    /// minted, and every face to an input face**, where debug assertions
    /// are on: each stage before the reading hands its mints to it, or
    /// keeps a surviving cell's key where it kills one. The parting reads
    /// it on the body as it comes in and as it leaves.
    ///
    /// # Panics
    ///
    /// Where debug assertions are on and an edge reads back
    /// [`Unspelled::Lineage`] or a face reads back to none: a stage
    /// minted the cell and handed the read-back no lineage.
    pub(super) fn debug_every_cell_reads_back<T: Real>(&self, body: &Body<T>) {
        if !cfg!(debug_assertions) {
            return;
        }
        for (e, _) in body.edges() {
            let read = self.input_end(Cell::Edge(e));
            debug_assert!(
                read != Err(Unspelled::Lineage),
                "edge {e:?} reads back to no input cell: a stage minted it without handing its \
                 lineage to the read-back (provenance {:?})",
                body.edge_provenance_of(self.edges.root(e))
            );
        }
        for (f, _) in body.faces() {
            let read = self.input_end(Cell::Face(f));
            debug_assert!(
                read.is_ok(),
                "face {f:?} reads back to no input face ({read:?}): a stage minted it without \
                 handing its lineage to the read-back (provenance {:?})",
                body.face_provenance_of(self.faces.root(f))
            );
        }
    }
}

/// **Why [`output_input_end`] reads a cell back to no input cell.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Unspelled {
    /// An edge the op minted in an operand's clone (a chord or a section
    /// edge the insertion minted, which the ledger's [`Incidence`]
    /// holds): it lies on no input edge.
    Minted,
    /// A cell no clone holds and no lineage this reading follows takes
    /// back to one: a cell a later stage minted on an input cell, whose
    /// mint is not read here.
    Lineage,
}

/// **The cell of the op's input an edge or a face of the output stage
/// lies in**, for the parting's row ([`super::slit::part_riders`]) and
/// the join's ([`join_input_edge`]): the cell read through each
/// operand's view ([`KeyView`]) into its clone; an edge the join minted
/// along an operand's edge as that edge ([`Descendants::along`]), a face
/// through the join's divisions to the face it was divided from
/// ([`Descendants::fragments`]); and back to the input by the one reader
/// a row's cells take ([`input_end`]), kept only where that input, as it
/// entered, holds the cell read. A merge or a division leaves a cell's
/// carrier as it was, so the input cell carries the carrier the parting
/// read.
///
/// The output stage's arena is operand A's clone's ([`KeyView::Direct`]),
/// which B's cells were grafted into: so a key A's view reads is A's only
/// where A's input, as it entered, holds it, every key the clone or the
/// graft minted being one A's input never held. A key B's input holds is
/// read only through the graft's own map, never compared with A's keys.
///
/// # Errors
///
/// [`Unspelled::Minted`] for an edge the op minted in a clone,
/// [`Unspelled::Lineage`] for any other cell read back to none.
pub(super) fn output_input_end<T: Real>(
    cell: Cell,
    ledger: &Ledger,
    views: [&KeyView<'_>; 2],
    desc: &Descendants,
    inputs: [&Body<T>; 2],
) -> Result<End, Unspelled> {
    let mut minted = false;
    let read = Operand::BOTH.into_iter().find_map(|input| {
        let view = views[input.index()];
        let key = match cell {
            Cell::Edge(e) => {
                let e = view.edge_from(e)?;
                let along = desc.along[input.index()]
                    .iter()
                    .find_map(|&(edge, chord)| (chord == e).then_some(edge));
                Cell::Edge(along.unwrap_or(e))
            }
            Cell::Face(f) => Cell::Face(desc.fragments[input.index()].root(view.face_from(f)?)),
            Cell::Vertex(_) => return None,
        };
        let end = input_end((input, key), &ledger.mints);
        if end.1.held_by(inputs[end.0.index()]) {
            return Some(end);
        }
        if let Cell::Edge(e) = key {
            minted |= ledger.incidence[input.index()].edge.contains_key(&e);
        }
        None
    });
    read.ok_or(if minted {
        Unspelled::Minted
    } else {
        Unspelled::Lineage
    })
}

/// What [`carry`] hands the result: its records and its rows.
type Carried = (OpContacts, Vec<crate::Coincidence>);

/// **A contact between two vertices, restated on two edges**: the output
/// stage joined an edge through each, or through one of them. Each edge, with
/// every such vertex that stood in what is its interior now, result keys:
/// dead, and one point. Never none on both.
pub(super) type VertexContact = [(EdgeKey, Vec<VertexKey>); 2];

/// **What a record of two edges is of** ([`OpContacts::crossing`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum CrossingOf {
    /// The two edges' own meeting: no vertex the op held stood there.
    Edges,
    /// Contacts between vertices, each at a point of its own: several where
    /// the two edges meet more than once.
    Vertices(Vec<VertexContact>),
    /// Contacts of both kinds, so the record says of no one meeting what it
    /// is of.
    Mixed,
}

impl CrossingOf {
    /// What the record of two cells is of where these vertices stood in
    /// them.
    fn vertices([(x, xs), (y, ys)]: [(Cell, Vec<VertexKey>); 2]) -> Self {
        match (x, y) {
            (Cell::Edge(e), Cell::Edge(f)) if !(xs.is_empty() && ys.is_empty()) => {
                Self::Vertices(vec![[(e, xs), (f, ys)]])
            }
            _ => Self::Edges,
        }
    }

    /// What one record of both is of.
    fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::Edges, Self::Edges) => Self::Edges,
            (Self::Vertices(mut all), Self::Vertices(more)) => {
                for one in more {
                    if !all.contains(&one) {
                        all.push(one);
                    }
                }
                Self::Vertices(all)
            }
            _ => Self::Mixed,
        }
    }
}

/// **An op's contact records in result keys, as [`carry`] placed them**: the
/// records, and of each between two edges what it is of ([`CrossingOf`]).
/// The parting reads the two together
/// ([`super::slit::part_riders`]), since it divides both edges at such a
/// record's point, and the vertices it makes there stand for those that did.
#[derive(Clone, Debug, Default)]
pub(super) struct OpContacts {
    records: ContactRecords,
    /// Each record of two edges that is not [`CrossingOf::Edges`], by its
    /// cells.
    stood: BTreeMap<[Cell; 2], CrossingOf>,
}

impl OpContacts {
    /// The records.
    pub(super) fn records(&self) -> &ContactRecords {
        &self.records
    }

    /// What the record of `cells`, two edges, is of.
    pub(super) fn crossing(&self, cells: [Cell; 2]) -> CrossingOf {
        self.stood.get(&cells).cloned().unwrap_or(CrossingOf::Edges)
    }

    /// What `read` makes of the records, and the contacts after it. What a
    /// record is of is kept where one still names the same two cells. An edge
    /// that `read` divided can hold fewer of the crossings than were its
    /// own, and then its record is of more vertices than it has crossings, and
    /// the parting says nothing of them ([`super::slit::part_riders`]).
    fn read_again<X>(
        self,
        read: impl FnOnce(ContactRecords) -> Result<(X, ContactRecords), BooleanError>,
    ) -> Result<(X, Self), BooleanError> {
        let Self { records, mut stood } = self;
        let (made, records) = read(records)?;
        stood.retain(|cells, _| records.rows().iter().any(|r| r.record.cells() == *cells));
        Ok((made, Self { records, stood }))
    }

    /// The records alone.
    #[cfg(test)]
    fn into_records(self) -> ContactRecords {
        self.records
    }

    /// `records`, every one of its cells' own.
    #[cfg(test)]
    pub(super) fn of_edges(records: ContactRecords) -> Self {
        Self {
            records,
            stood: BTreeMap::new(),
        }
    }

    /// No records, and what the record of `cells`, two edges, is of.
    #[cfg(test)]
    pub(super) fn of_crossing(cells: [Cell; 2], of: CrossingOf) -> Self {
        Self {
            records: ContactRecords::default(),
            stood: BTreeMap::from([(cells, of)]),
        }
    }

    /// Adds `row`, which is of `of`: a record of the same pair already here
    /// takes its citations, and is of both.
    fn push(&mut self, row: Cited<Contact>, of: CrossingOf) {
        let cells = row.record.cells();
        let was = self
            .records
            .rows()
            .iter()
            .any(|r| r.record == row.record)
            .then(|| self.crossing(cells));
        let of = match was {
            Some(was) => was.and(of),
            None => of,
        };
        if of != CrossingOf::Edges {
            self.stood.insert(cells, of);
        }
        self.records.push(row);
    }

    /// Adds the record of two cells of the result, theirs alone
    /// ([`record`]).
    fn record<T: Real>(&mut self, body: &Body<T>, x: End, y: End, cites: Cites) {
        let mut one = ContactRecords::default();
        record(body, &mut one, x, y, cites);
        for row in one.rows() {
            self.push(row.clone(), CrossingOf::Edges);
        }
    }
}

/// **The one door a decision's cells pass to become a row's**: `read`
/// takes each cell to the cell of the op's input it lies in, and, for a
/// vertex the op minted on an edge, to the cell of the other input whose
/// crossing minted it ([`input_read`]). A cell read as one of higher
/// dimension (a vertex minted on an edge read as that edge, a vertex
/// minted inside a face read as that face, a chart cut read as the face
/// it runs in) is widened. The row keeps the relation decided where
/// widening cannot change what it says: no cell widened; or no minting
/// cell beyond the two read and, for a cell decided on another's
/// carrier, the second widened under a first that is a point, which
/// lies on whatever the second lies in, or two points decided one with
/// the first widened, spelled the other way round. Any other spelling
/// of a point decided on a cell states the point as the
/// [`crate::Relation::Meet`] of the cells read, of the cells whose
/// crossings minted them, and of `through` (the face a ring tie's two
/// pierces pierced, which it was decided against, or a meeting's cells
/// read again), each once and sorted. A vertex a crossing alone put on a
/// face was decided on it by no margin, and has no row to spell.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] for a widened cell of any other
/// relation: only a point is decided on a cell; and for a meeting of
/// more cells than a row holds, which no reading makes: two cells read
/// with a minting cell each and one `through`, or two read with none
/// and a meeting's three.
pub(super) fn spell(
    cells: [End; 2],
    through: &[End],
    relation: crate::Relation,
    read: impl Fn(End) -> Read,
) -> Result<Spelled, BooleanError> {
    let dim = |c: Cell| match c {
        Cell::Vertex(_) => 0,
        Cell::Edge(_) => 1,
        Cell::Face(_) => 2,
    };
    let row_cell = |(input, cell): End| crate::RowCell::Input { input, cell };
    let reads = cells.map(&read);
    let read_cells = reads.map(|(at, _)| at);
    let widened = [0, 1].map(|i| dim(read_cells[i].1) > dim(cells[i].1));
    let row = |[x, y]: [End; 2]| Ok(([x, y].map(row_cell), [None; 3], relation));
    let point = |c: Cell| matches!(c, Cell::Vertex(_));
    let two = read_cells.map(row_cell);
    let bys = reads.iter().filter_map(|&(_, by)| by);
    let minted = bys.clone().any(|by| !two.contains(&row_cell(by)));
    let throughs = through.iter().flat_map(|&end| {
        let (at, by) = read(end);
        std::iter::once(at).chain(by)
    });
    let mut further: Vec<crate::RowCell> = Vec::new();
    for c in bys.chain(throughs).map(row_cell) {
        if !two.contains(&c) && !further.contains(&c) {
            further.push(c);
        }
    }
    // A meeting is unordered: its cells sorted, each beyond the two read
    // once.
    let meet = || {
        let mut all: Vec<crate::RowCell> = two.into_iter().chain(further.iter().copied()).collect();
        all.sort();
        let (x, y, rest) = match all.as_slice() {
            [x, y, rest @ ..] if rest.len() <= 3 => (*x, *y, rest),
            _ => {
                return Err(BooleanError::JoinDesync {
                    what: "a meeting holds more cells than a row does",
                });
            }
        };
        let mut more = [None; 3];
        for (slot, &c) in more.iter_mut().zip(rest) {
            *slot = Some(c);
        }
        Ok(([x, y], more, crate::Relation::Meet))
    };
    let on = relation == crate::Relation::OnCarrier;
    match widened {
        _ if relation == crate::Relation::Meet => meet(),
        [false, false] => row(read_cells),
        _ if on && minted => meet(),
        [false, true] if on && point(cells[0].1) => row(read_cells),
        [true, false] if on && point(cells[0].1) && point(cells[1].1) => {
            row([read_cells[1], read_cells[0]])
        }
        _ if on => meet(),
        _ => Err(BooleanError::JoinDesync {
            what: "a decision other than a point's on a cell reads a cell it lies in",
        }),
    }
}

/// What [`spell`]'s `read` makes of a cell: the cell of the op's input
/// it lies in, and the cell of the other input whose crossing minted it,
/// where the op minted it on an edge.
pub(super) type Read = (End, Option<End>);

/// What [`spell`] makes of a decision: its row's two cells, its further
/// ones ([`crate::Coincidence::more`]) and its relation.
pub(super) type Spelled = (
    [crate::RowCell; 2],
    [Option<crate::RowCell>; 3],
    crate::Relation,
);

/// A pending row's cell as the deciding op's input holds it
/// ([`super::Mints`]): a vertex the reduction minted by splitting an
/// edge is read as the input edge it was minted on, through every split
/// of that edge's pieces ([`super::Mints::root`], total), and one it
/// minted inside a face as that face.
pub(super) fn input_cell(end: End, mints: &super::Mints) -> crate::RowCell {
    let (input, cell) = input_end(end, mints);
    crate::RowCell::Input { input, cell }
}

/// [`input_end`], and for a vertex the reduction minted on an edge the
/// cell of the other operand whose crossing minted it
/// ([`super::Mints::minted_by`]), read the same way.
fn input_read((input, cell): End, mints: &super::Mints) -> Read {
    let by = match cell {
        Cell::Vertex(v) => mints
            .minted_by(input, v)
            .map(|by| input_end((input.other(), by), mints)),
        Cell::Edge(_) | Cell::Face(_) => None,
    };
    (input_end((input, cell), mints), by)
}

/// [`input_cell`], as an operand and its cell.
fn input_end((input, cell): End, mints: &super::Mints) -> End {
    let root = |edge: EdgeKey| mints.root(input, edge);
    let cell = match cell {
        Cell::Vertex(v) => match (mints.minted_on(input, v), mints.minted_in(input, v)) {
            (Some(parent), _) => Cell::Edge(root(parent)),
            (None, Some(face)) => Cell::Face(face),
            (None, None) => cell,
        },
        Cell::Edge(e) => Cell::Edge(root(e)),
        // The sweep splits edges and never a face: every pending row is
        // written before the insertion mints a face, so a face key in the
        // clone is the input's.
        Cell::Face(_) => cell,
    };
    (input, cell)
}

/// [`carry`] for records already keyed in the body's own arena, through
/// an op that replaced cells in place (the join): one arena, so two
/// records naming one vertex on either side are one group. Citations
/// are carried as given.
///
/// # Errors
///
/// As [`carry`].
#[cfg(test)]
pub(super) fn carry_in_place<T: Decide + AtRestPolicy>(
    body: &Body<T>,
    records: &ContactRecords,
    desc: &Descendants,
    band: Band,
) -> Result<ContactRecords, BooleanError> {
    let none = Rows::default();
    let rows: Vec<Tagged<'_>> = records
        .rows()
        .iter()
        .map(|c| {
            let [x, y] = c.cells();
            ([(Operand::A, x), (Operand::A, y)], &c.cites)
        })
        .collect();
    let incidence = [
        Incidence::of(body, &BTreeSet::new(), body, &[]),
        Incidence::of(body, &BTreeSet::new(), body, &[]),
    ];
    let none_discarded = BTreeSet::new();
    carry_rows(
        body,
        &rows,
        [&none, &none],
        [&KeyView::Direct, &KeyView::Direct],
        (desc, &incidence, [&none_discarded, &none_discarded]),
        None,
        true,
        band,
    )
    .map(OpContacts::into_records)
}

/// A node of a vertex group's graph ([`carry_rows`]): a vertex end, by
/// its index among the group's ends, or the edge end of a
/// `(vertex, edge)` row, by the row's index.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Node {
    End(usize),
    VeEdge(usize),
}

/// The vertex groups' graph: one link per vertex record (between its two
/// ends) and per `(vertex, edge)` record (between its vertex end and
/// its edge end), each with the record's citations.
struct Chains {
    links: Vec<(Node, Node, Cites)>,
}

impl Chains {
    /// Hops from `from` to every node it reaches.
    fn hops(&self, from: &[Node]) -> std::collections::BTreeMap<Node, usize> {
        let mut dist: std::collections::BTreeMap<Node, usize> =
            from.iter().map(|&n| (n, 0)).collect();
        let mut frontier: Vec<Node> = from.to_vec();
        while !frontier.is_empty() {
            let mut next = Vec::new();
            for n in frontier {
                let d = dist[&n] + 1;
                for &(x, y, _) in &self.links {
                    let other = if x == n {
                        y
                    } else if y == n {
                        x
                    } else {
                        continue;
                    };
                    if let std::collections::btree_map::Entry::Vacant(slot) = dist.entry(other) {
                        slot.insert(d);
                        next.push(other);
                    }
                }
            }
            frontier = next;
        }
        dist
    }

    /// What a pair joined from `xs` and `ys` cites: every link on every
    /// shortest chain between them, or, where they share a node (two
    /// copies of one vertex), every link at a shared node.
    fn cites(&self, xs: &[Node], ys: &[Node]) -> Option<Cites> {
        let shared: Vec<Node> = xs.iter().filter(|n| ys.contains(n)).copied().collect();
        if !shared.is_empty() {
            return Cites::of(
                self.links
                    .iter()
                    .filter(|(x, y, _)| shared.contains(x) || shared.contains(y))
                    .flat_map(|(_, _, c)| c.iter()),
            );
        }
        let (dx, dy) = (self.hops(xs), self.hops(ys));
        let length = ys.iter().filter_map(|n| dx.get(n)).min()?;
        let on_chain = |u: &Node, v: &Node| matches!((dx.get(u), dy.get(v)), (Some(a), Some(b)) if a + 1 + b == *length);
        Cites::of(
            self.links
                .iter()
                .filter(|(x, y, _)| on_chain(x, y) || on_chain(y, x))
                .flat_map(|(_, _, c)| c.iter()),
        )
    }
}

#[cfg(test)]
mod met_at_the_door_rows {
    use super::{Cell, Operand, PendingRow, met_at_the_door};
    use crate::DecisionSite;
    use geom_core::MarginDiag;

    /// **The door folds a meeting into a row only within one site.** The
    /// same two cells met twice at one site are one row, whichever order
    /// they come in; met at another site they are a row of their own.
    /// Red where a minted edges' meeting folds into a vertex fusion of
    /// the same cells, which would cite it under the wrong site.
    #[test]
    fn a_meeting_folds_into_a_row_only_at_its_own_site() {
        let mut keys = slotmap::SlotMap::<crate::FaceKey, ()>::with_key();
        let (f, g) = (keys.insert(()), keys.insert(()));
        let cells = [(Operand::A, Cell::Face(f)), (Operand::A, Cell::Face(g))];
        let swapped = [cells[1], cells[0]];
        let margin = MarginDiag::value(0.0);
        let mut pending: Vec<PendingRow> = Vec::new();
        let a = met_at_the_door(&mut pending, cells, margin, DecisionSite::MintedEdgesMeet);
        let b = met_at_the_door(&mut pending, swapped, margin, DecisionSite::MintedEdgesMeet);
        let c = met_at_the_door(&mut pending, cells, margin, DecisionSite::VertexFusion);
        assert_eq!(a, b, "one site, either order: one row");
        assert_ne!(a, c, "another site: a row of its own");
        assert_eq!(pending.len(), 2, "two rows: {pending:?}");
        assert_eq!(pending[a as usize].site, DecisionSite::MintedEdgesMeet);
        assert_eq!(pending[c as usize].site, DecisionSite::VertexFusion);
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod chain_rows {
    use super::{Chains, Node};
    use crate::{Backing, Cites};

    fn link(x: usize, y: usize, k: u32) -> (Node, Node, Cites) {
        (Node::End(x), Node::End(y), Cites::decided(k))
    }

    fn cited(c: Option<Cites>) -> Vec<u32> {
        c.expect("a chain")
            .iter()
            .map(|b| match b {
                Backing::Decided(k) => k,
                Backing::Carried { .. } => unreachable!("decided links only"),
            })
            .collect()
    }

    /// Two ends each decided one with a third: the pair the group
    /// implies cites both decisions, and a longer detour cites nothing.
    /// Red if one link of the chain is dropped, or the detour is taken.
    #[test]
    fn a_pair_two_decisions_imply_cites_both() {
        let chains = Chains {
            links: vec![
                link(0, 2, 0),
                link(1, 2, 1),
                link(0, 3, 2),
                link(3, 4, 3),
                link(4, 1, 4),
            ],
        };
        assert_eq!(
            cited(chains.cites(&[Node::End(0)], &[Node::End(1)])),
            [0, 1]
        );
    }

    /// Two shortest chains of one length between the pair: the record
    /// cites both, whichever was listed first. Red if a tie is broken by
    /// list order (one chain's links are missing).
    #[test]
    fn tied_chains_are_cited_together() {
        let one = Chains {
            links: vec![link(0, 2, 0), link(2, 1, 1), link(0, 3, 2), link(3, 1, 3)],
        };
        let other = Chains {
            links: vec![link(0, 3, 2), link(3, 1, 3), link(0, 2, 0), link(2, 1, 1)],
        };
        let ends = |c: &Chains| cited(c.cites(&[Node::End(0)], &[Node::End(1)]));
        assert_eq!(ends(&one), [0, 1, 2, 3]);
        assert_eq!(
            ends(&other),
            ends(&one),
            "the order of the links is not read"
        );
    }

    /// Two copies of one vertex share their node: the pair cites the
    /// records that put the vertex in its group.
    #[test]
    fn copies_of_one_vertex_cite_the_vertexs_records() {
        let chains = Chains {
            links: vec![link(0, 1, 5), link(2, 3, 6)],
        };
        assert_eq!(cited(chains.cites(&[Node::End(0)], &[Node::End(0)])), [5]);
    }
}

/// The door's one body, over records in two arenas (`one_arena`
/// false, the operands') or one.
#[allow(clippy::too_many_arguments)]
fn carry_rows<'b, T: Decide + AtRestPolicy>(
    body: &'b Body<T>,
    discovered: &[Tagged<'_>],
    carried: [&Rows; 2],
    views: [&KeyView<'_>; 2],
    (desc, incidence, discarded): (&Descendants, &[Incidence; 2], [&BTreeSet<FaceKey>; 2]),
    clones: Option<Clones<'b, T>>,
    one_arena: bool,
    band: Band,
) -> Result<OpContacts, BooleanError> {
    let sides = Operand::BOTH;
    let view = |side: Operand| views[side.index()];
    let mut out = OpContacts::default();
    // The rows by the kinds of their two cells, each vertex end first.
    let mut vv_rows: Vec<Tagged<'_>> = Vec::new();
    let mut ve_rows: Vec<Tagged<'_>> = Vec::new();
    // A vertex-on-face or two-cell row of the reduction's, with its
    // index in the working set, is placed where the join divided its
    // face ([`place_found`]); a carried one was placed by the carry.
    let mut vf_rows: Vec<(Tagged<'_>, Option<usize>)> = Vec::new();
    let mut cell_rows: Vec<(Tagged<'_>, Option<usize>)> = Vec::new();
    let found = discovered
        .iter()
        .enumerate()
        .map(|(k, &(pair, cites))| (pair, cites, Some(k)));
    let carried = sides.into_iter().zip(carried).flat_map(|(side, rows)| {
        rows.rows.iter().map(move |c| {
            let [x, y] = c.cells();
            ([(side, x), (side, y)], &c.cites, None)
        })
    });
    for ([x, y], cites, k) in found.chain(carried) {
        match (x.1, y.1) {
            (Cell::Vertex(_), Cell::Vertex(_)) => vv_rows.push(([x, y], cites)),
            (Cell::Vertex(_), Cell::Edge(_)) => ve_rows.push(([x, y], cites)),
            (Cell::Edge(_), Cell::Vertex(_)) => ve_rows.push(([y, x], cites)),
            (Cell::Vertex(_), Cell::Face(_)) => vf_rows.push((([x, y], cites), k)),
            (Cell::Face(_), Cell::Vertex(_)) => vf_rows.push((([y, x], cites), k)),
            (Cell::Edge(_) | Cell::Face(_), Cell::Edge(_) | Cell::Face(_)) => {
                cell_rows.push((([x, y], cites), k));
            }
        }
    }
    // Groups over vertex ends, closed transitively; `ends` holds each
    // end once, in the order the rows first name it.
    let mut ends: Vec<End> = Vec::new();
    let mut group: Vec<usize> = Vec::new();
    let arena = |(side, cell): End| (if one_arena { Operand::A } else { side }, cell);
    let slot = |end: End, ends: &mut Vec<End>, group: &mut Vec<usize>| {
        let end = arena(end);
        ends.iter().position(|&e| e == end).unwrap_or_else(|| {
            ends.push(end);
            group.push(group.len());
            ends.len() - 1
        })
    };
    let mut chains = Chains { links: Vec::new() };
    for ([x, y], cites) in &vv_rows {
        let (i, j) = (
            slot(*x, &mut ends, &mut group),
            slot(*y, &mut ends, &mut group),
        );
        chains
            .links
            .push((Node::End(i), Node::End(j), (*cites).clone()));
        let (gi, gj) = (group[i], group[j]);
        if gi != gj {
            group.iter_mut().filter(|g| **g == gi).for_each(|g| *g = gj);
        }
    }
    let mut attached: Vec<usize> = Vec::new();
    for (r, ([v, _], cites)) in ve_rows.iter().enumerate() {
        let i = slot(*v, &mut ends, &mut group);
        attached.push(i);
        chains
            .links
            .push((Node::End(i), Node::VeEdge(r), (*cites).clone()));
    }
    let mut confirms = crate::contact_records::Confirms::new(1);
    // Every group's live cells: its vertex ends with their copies, in
    // end order, then the edges attached to it; each with the nodes it
    // stands for. A result cell is one entry whichever side reaches it
    // (named by the first), so a pair it joins cites the shortest chain
    // from any of its nodes rather than each side's own.
    let mut live: Vec<(usize, End, Vec<Node>)> = Vec::new();
    let push = |live: &mut Vec<(usize, End, Vec<Node>)>,
                g: usize,
                side: Operand,
                c: Option<Cell>,
                node: Node| {
        if let Some(c) = c {
            match live.iter_mut().find(|(h, e, _)| (*h, e.1) == (g, c)) {
                Some((_, _, nodes)) => {
                    if !nodes.contains(&node) {
                        nodes.push(node);
                    }
                }
                None => live.push((g, (side, c), vec![node])),
            }
        }
    };
    for (i, &(side, cell)) in ends.iter().enumerate() {
        let Cell::Vertex(v) = cell else {
            continue;
        };
        for k in desc.copies_of(side, v) {
            push(
                &mut live,
                group[i],
                side,
                desc.live(body, side, view(side), Cell::Vertex(k))?,
                Node::End(i),
            );
        }
    }
    for (r, (&i, ([_, (side, e)], _))) in attached.iter().zip(&ve_rows).enumerate() {
        let c = desc.live(body, *side, view(*side), *e)?;
        push(&mut live, group[i], *side, c, Node::VeEdge(r));
    }
    for (i, (g, x, xs)) in live.iter().enumerate() {
        for (_, y, ys) in live[i + 1..].iter().filter(|(h, _, _)| h == g) {
            let Some(cites) = chains.cites(xs, ys) else {
                return Err(BooleanError::JoinDesync {
                    what: "two cells of one vertex group have no chain of records between them",
                });
            };
            // A cell that the op grew holds the group's point, and not
            // always its touch ([`crate::contact_records::landings`]).
            let grew = |cell: Cell, nodes: &[Node]| {
                desc.grown().any(|by| by == cell)
                    || nodes.iter().any(|n| {
                        let was = match *n {
                            Node::End(i) => ends[i].1,
                            Node::VeEdge(r) => ve_rows[r].0[1].1,
                        };
                        crate::lineage::larger(cell, was)
                    })
            };
            let at = [x.1, y.1].map(|c| crate::contact_records::conventional_edge(body, c));
            let Ok(pair) = Contact::new(body, at[0], at[1]) else {
                continue;
            };
            // Beside no touching faces: only an edge–face record is read
            // beside them, and every pair the touch can be handed to is of
            // vertices and edges, or of a vertex and a face. So each is
            // confirmed whatever faces touch, and where none is, the gate
            // reads the edge–face record beside them.
            let beside = crate::census::TouchingFaces::new();
            let restated = confirms.restated(
                (0, body),
                grew(x.1, xs) || grew(y.1, ys),
                (pair, &beside),
                (band, T::region_lane()),
            );
            // The vertices of the group that each cell holds in its
            // interior now, in result keys: those that left the result.
            let stood = |at: Cell, nodes: &[Node]| -> Vec<VertexKey> {
                nodes
                    .iter()
                    .filter_map(|n| match *n {
                        Node::End(i) => Some(ends[i]),
                        Node::VeEdge(_) => None,
                    })
                    .filter_map(|(side, cell)| match cell {
                        Cell::Vertex(v) => view(side).vertex(v),
                        _ => None,
                    })
                    .filter(|&v| at != Cell::Vertex(v) && body.get_vertex(v).is_none())
                    .collect()
            };
            let of = CrossingOf::vertices([(at[0], stood(at[0], xs)), (at[1], stood(at[1], ys))]);
            match restated {
                Ok(Restated::Held(pairs)) => {
                    for p in pairs {
                        // Held at another cell, the touch is not at the
                        // point the group's vertices stood at.
                        let of = if p == pair {
                            of.clone()
                        } else {
                            CrossingOf::Edges
                        };
                        out.push(Cited::new(p, cites.clone()), of);
                    }
                }
                Ok(Restated::Stands) => out.push(Cited::new(pair, cites), of),
                // A pair no cell is confirmed to hold, or that did not read:
                // a chain of records implies it and no one row, so there is
                // no row for the carry to refuse. It is recorded, and the
                // gate, which reads it again, refuses it by its cells.
                Ok(Restated::Unheld) | Err(_) => out.push(Cited::new(pair, cites), of),
            }
        }
    }
    // Vertex-on-face records: the vertex's own key, the face chased.
    for (([(vs, vc), (fs, fc)], cites), found) in vf_rows {
        for (x, y) in place_found(
            body,
            (desc, incidence, discarded),
            views,
            [(vs, vc), (fs, fc)],
            (found, clones),
            &mut confirms,
            band,
        )? {
            out.record(body, (vs, x), (fs, y), cites.clone());
        }
    }
    // Records of two edges or faces: the reduction's touches along a
    // line, the joins' and each operand's carried ones, both cells
    // chased.
    for (([(xs, xc), (ys, yc)], cites), found) in cell_rows {
        for (x, y) in place_found(
            body,
            (desc, incidence, discarded),
            views,
            [(xs, xc), (ys, yc)],
            (found, clones),
            &mut confirms,
            band,
        )? {
            out.record(body, (xs, x), (ys, y), cites.clone());
        }
    }
    Ok(out)
}

/// A face of a row the reduction found, divided after the row was
/// written ([`place_found`]): its live pieces and chords, its removed
/// clone cells, and every clone cell of it.
struct FoundDivision {
    pieces: Vec<Cell>,
    chords: Vec<Cell>,
    gone: Vec<Cell>,
    all: Vec<Cell>,
}

/// **A record's cells in result keys**, placed by the one carry
/// ([`crate::contact_records::landings`]): each cell chased through
/// [`Descendants::live`] lands there by lineage, unread, but for a touch
/// restated on a cell that a join or a merge grew. A row of the
/// reduction's own (`found`, its index in the working set) on a face the
/// join divided after the row was written (the re-cut operand's face,
/// [`Keys::Recut`]) has that face, or each of its two, divided into its live pieces and the
/// chords between them ([`face_fragments`], [`Interior::chords`]), each piece whose removal the
/// op stated ([`stated_removed`]) a removed member read in the face's
/// operand clone (`clones`) against the other cell where that operand
/// holds it, and lands on every pair of images the census's record
/// confirm reads as meeting; but a vertex on the boundary of one of the
/// pieces is structure, and its row is consumed. A row whose every pair is
/// structure is consumed, as structural sharing needs no record (D1,
/// [`crate::Lineage::glued`]). None where the other cell left the
/// result: a row of the reduction's own leaves with its cell.
///
/// # Errors
///
/// [`BooleanError::CarryRefused`] ([`super::RefusedRow::Found`]) for a
/// row the carry refuses, or whose face's division does not read
/// ([`crate::CarryRefusal::DivisionUnread`]); [`BooleanError::JoinDesync`] for a piece the
/// result does not hold whose removal is not stated, or a division
/// minting a face ([`fate_of`]); as [`Descendants::live`].
fn place_found<'b, T: Decide + AtRestPolicy>(
    body: &'b Body<T>,
    (desc, incidence, discarded): (&Descendants, &[Incidence; 2], [&BTreeSet<FaceKey>; 2]),
    views: [&KeyView<'_>; 2],
    ends: [End; 2],
    (found, clones): (Option<usize>, Option<Clones<'b, T>>),
    confirms: &mut crate::contact_records::Confirms<'b, T>,
    band: Band,
) -> Result<Vec<(Cell, Cell)>, BooleanError> {
    let at = |side: Operand| side.index();
    // The operand clones, or, for records already in the body's own arena,
    // that body, which no cut left a section in.
    let sources = clones.map_or([body, body], |c| c.bodies);
    let interior = |side: Operand| Interior {
        incidence: &incidence[at(side)],
        clone: sources[at(side)],
        band,
    };
    let refused = |refusal: crate::CarryRefusal| match found {
        Some(row) => BooleanError::CarryRefused {
            row: super::RefusedRow::Found,
            refusal: refusal.renumbered(crate::coincidence::index(row)),
        },
        None => BooleanError::JoinDesync {
            what: "the carry refused a row it places by lineage",
        },
    };
    let unread = |cell| refused(crate::CarryRefusal::DivisionUnread { record: 0, cell });
    // Each of the row's cells that the join divided. Two faces that touch along
    // a line are both divided where each operand cuts the other's.
    let mut divided: [Option<FoundDivision>; 2] = [None, None];
    if found.is_some() {
        for (i, &(side, cell)) in ends.iter().enumerate() {
            let Cell::Face(f) = cell else { continue };
            let scaffold = &incidence[at(side)].scaffold;
            let fragments = face_fragments(desc, scaffold, (side, Keys::Recut), f);
            if fragments.len() < 2 {
                continue;
            }
            let chords = interior(side)
                .chords(&fragments)
                .map_err(|PathUnread| unread(cell))?;
            let pieces: Vec<Cell> = fragments.into_iter().map(Cell::Face).collect();
            let removed = |c: Cell| stated_removed(&incidence[at(side)], discarded[at(side)], c);
            let (view, mut gone, mut back) = (views[at(side)], Vec::new(), Vec::new());
            let all: Vec<Cell> = pieces.iter().chain(&chords).copied().collect();
            let pieces = imaged(
                body,
                desc,
                (side, view),
                &removed,
                cell,
                pieces,
                &mut gone,
                &mut back,
            )?;
            let chords = imaged(
                body,
                desc,
                (side, view),
                &removed,
                cell,
                chords,
                &mut gone,
                &mut back,
            )?;
            divided[i] = Some(FoundDivision {
                pieces,
                chords,
                gone,
                all,
            });
        }
    }
    let live = |i: usize| {
        let (side, cell) = ends[i];
        desc.live(body, side, views[at(side)], cell)
    };
    // The row in the keys the lineage reads: a divided cell in its
    // operand's, a kept one as the result holds it.
    let mut removed: Option<crate::contact_records::RemovedIn<'b, T>> = None;
    // The row's cells as the lineage and the removed members key them, by
    // bare cell: one cell per operand, so where the two keys are equal, cell
    // `i` is keyed by its kind's null key, which names no cell of either.
    let mut relabelled = None;
    let mut keyed = |i: usize| {
        let mut cells = ends.map(|(_, c)| c);
        if cells[0] == cells[1] {
            cells[i] = match cells[i] {
                Cell::Vertex(_) => Cell::Vertex(VertexKey::default()),
                Cell::Edge(_) => Cell::Edge(EdgeKey::default()),
                Cell::Face(_) => Cell::Face(FaceKey::default()),
            };
            relabelled = Some((cells[i], ends[i].1));
        }
        cells
    };
    let twice = |_| BooleanError::JoinDesync {
        what: "a row the reduction found names one cell twice",
    };
    let held = |c| crate::Fate::Held(crate::Holders::one(c));
    // Each cell the join kept whole, as the result holds it; a row leaves
    // with its cell.
    let mut whole: [Option<Cell>; 2] = [None, None];
    for i in 0..2 {
        if divided[i].is_none() {
            let Some(c) = live(i)? else {
                return Ok(Vec::new());
            };
            whole[i] = Some(c);
        }
    }
    // A vertex on the boundary of a piece of the face now rests on
    // none of it: the pieces are parts of one surface with no
    // interior in common, so its point is inside no other. It is a
    // vertex of that boundary, or a merge took it into an edge
    // there. What else of the face is there is a pinch's other
    // cone, which the point key ties.
    for (d, i) in divided.iter().zip(0..2) {
        if let (Some(d), Some(other), Cell::Vertex(_)) = (d, whole[1 - i], ends[1 - i].1)
            && d.pieces
                .iter()
                .any(|&p| crate::cell::incident(body, [other, p]))
        {
            return Ok(Vec::new());
        }
    }
    let row = keyed(usize::from(divided[0].is_none() && divided[1].is_some()));
    // The removed fragments are the divided faces' operand clones',
    // read with the other cell in the two clones' one body.
    if let Some(clones) = clones
        && divided.iter().flatten().any(|d| !d.gone.is_empty())
    {
        let (joint, map) = clones.joint()?;
        let there = |side: Operand, cs: &[Cell]| -> Result<Vec<Cell>, BooleanError> {
            cs.iter()
                .map(|&c| {
                    in_joint(map, side, c).ok_or(BooleanError::JoinDesync {
                        what: "an operand clone's cell is missing from the clones' graft",
                    })
                })
                .collect()
        };
        let mut in_clones = BTreeMap::new();
        for (i, d) in divided.iter_mut().enumerate() {
            let (side, cell) = ends[i];
            let all = match d {
                Some(d) => {
                    d.gone = there(side, &d.gone)?;
                    there(side, &d.all)?
                }
                None => there(
                    side,
                    &clone_cells(
                        desc,
                        interior(side),
                        clones.mints,
                        (side, Keys::Recut),
                        cell,
                    )
                    .map_err(|PathUnread| unread(cell))?
                    .all(),
                )?,
            };
            in_clones.insert(row[i], all);
        }
        removed = Some(crate::contact_records::RemovedIn {
            body: joint,
            members: None,
            cells: in_clones,
        });
    }
    let mut lineage = crate::Lineage::new().glued();
    let mut images: Vec<Cell> = Vec::new();
    for ((d, whole), cell) in divided.into_iter().zip(whole).zip(row) {
        let fate = match (d, whole) {
            (Some(d), _) => {
                let fate = fate_of(d.pieces, d.chords, true, d.gone)?;
                #[cfg(feature = "sweep-testing")]
                record_carried_minted(body, &fate);
                fate
            }
            (None, Some(c)) => held(c),
            (None, None) => unreachable!("a cell the join did not divide was read live above"),
        };
        images.extend(fate.images());
        lineage = lineage.with(cell, fate).map_err(twice)?;
    }
    let lineage = lineage.with_grown(desc.grown().filter(|by| images.contains(by)));
    let landed = crate::contact_records::landings(
        &[row],
        &lineage,
        (&[body], removed.as_slice()),
        confirms,
        band,
        T::region_lane(),
    )
    .map_err(|refusal| {
        refused(relabelled.map_or(refusal, |(label, cell)| refusal.relabelled(label, cell)))
    })?;
    landed
        .into_iter()
        .map(|l| {
            if l.minted {
                return Err(BooleanError::JoinDesync {
                    what: "a row the reduction found lands on two cells the join minted",
                });
            }
            Ok((l.at[0], l.at[1]))
        })
        .collect()
}

/// Whether vertices `a` and `b` of `body` are one point: their gap
/// decided Zero at `band` by `predicate`, with the margin read.
///
/// # Errors
///
/// [`BooleanError::JoinDesync`] where a vertex has no point, and
/// [`BooleanError::Escalated`] (`VertexOnVertex`) where the gap is in
/// band.
fn vertices_meet<T: Decide>(
    body: &Body<T>,
    [a, b]: [VertexKey; 2],
    predicate: BooleanOpsRead,
    band: Band,
) -> Result<(bool, geom_core::MarginDiag), BooleanError> {
    let gap = match (vertex_point(body, a), vertex_point(body, b)) {
        (Some(p), Some(q)) => Margin::norm3(p - q),
        _ => {
            return Err(BooleanError::JoinDesync {
                what: "a vertex the carry or the output stage reads has no point",
            });
        }
    };
    let (magnitude, margin) = geom_core::k_stats::decide_magnitude_reported(predicate, gap, band)?;
    Ok((magnitude == geom_core::k_stats::Magnitude::Zero, margin))
}

/// What the reduction already holds of a minted meeting of two
/// vertices, in `side`'s clone keys, each read back through its null-edge
/// copies ([`crate::lineage::Minted::root`]).
enum Already {
    /// Copies of one vertex: they share its point by construction.
    Structure,
    /// The reduction's decision `k` that the two are one (a ring tie):
    /// one decision, one row.
    Decided(u32),
}

/// [`Already`] of the clone cells `[x, y]` the boolean minted, where
/// they are two vertices; `None` where the door decides the meeting.
fn decided_already(
    ledger: &Ledger,
    pending: &[PendingRow],
    side: Operand,
    [x, y]: [Cell; 2],
) -> Option<Already> {
    let (Cell::Vertex(u), Cell::Vertex(w)) = (x, y) else {
        return None;
    };
    let copies = &ledger.copies[side.index()];
    let (u, w) = (copies.root(u), copies.root(w));
    if u == w {
        return Some(Already::Structure);
    }
    let pair = [(side, Cell::Vertex(u)), (side, Cell::Vertex(w))];
    pending
        .iter()
        .position(|p| p.margin.is_some() && (p.cells == pair || p.cells == [pair[1], pair[0]]))
        .map(|k| Already::Decided(crate::coincidence::index(k)))
}

/// **The door's row of a minted meeting**: the meeting
/// ([`crate::Relation::Meet`]) of the carried record's own two cells
/// `cells`, by `margin`, and its index in `pending`. A record whose two
/// cells meet at several such points has one row, at the worst of their
/// margins ([`geom_core::MarginDiag::worst`]).
fn met_at_the_door(
    pending: &mut Vec<PendingRow>,
    cells: [End; 2],
    margin: geom_core::MarginDiag,
    site: crate::DecisionSite,
) -> u32 {
    let same = |p: &PendingRow| {
        p.relation == crate::Relation::Meet
            && p.site == site
            && (p.cells == cells || p.cells == [cells[1], cells[0]])
    };
    let k = match pending.iter().position(same) {
        Some(k) => {
            let row = &mut pending[k];
            row.margin = geom_core::MarginDiag::worst_of(row.margin, Some(margin));
            k
        }
        None => {
            pending.push(PendingRow {
                cells,
                relation: crate::Relation::Meet,
                margin: Some(margin),
                minted: None,
                site,
            });
            pending.len() - 1
        }
    };
    crate::coincidence::index(k)
}

/// **The margin two cells the boolean minted on a carried record's two
/// cells meet by**, decided at the carry's door: two vertices by their
/// gap ([`vertices_meet`]), a vertex inside an edge by the census's own
/// reading of a vertex on an edge's interior
/// ([`crate::census::on_edge_interior_margin`]). Two minted edges the
/// carry read meeting at one point take the margin that reading decided
/// ([`crate::contact_records::Landing::meeting`]) and do not come here. Two that
/// reach here are a conventional vertex read as its closed edge beside
/// an edge the reading put along it, a minted meeting by the vertex
/// alone with no point the reading names: no arm reads them, and they
/// refuse `JoinDesync` (`work/heldrecords/a-conventional-vertex-read-along-a-minted-edge-refuses-as-a-kernel-defect.md`).
///
/// # Errors
///
/// As [`vertices_meet`]; [`BooleanError::JoinDesync`] for a meeting
/// that is none of these, or one this reading does not put where the
/// carry did.
/// The carry's placement confirmed the landing by this same reading at
/// `band`, and refused it `Unread` wherever the reading escalated, so a
/// vertex on an edge the door reads otherwise is a kernel defect.
fn minted_meeting<T: geom::StoresFoot>(
    body: &Body<T>,
    at: [Cell; 2],
    band: Band,
) -> Result<geom_core::MarginDiag, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    match at {
        [Cell::Vertex(u), Cell::Vertex(w)] => {
            match vertices_meet(body, [u, w], BooleanOpsRead::CarriedMintedMeeting, band)? {
                (true, margin) => Ok(margin),
                (false, _) => Err(desync(
                    "the census confirms two minted vertices meeting that the door reads apart",
                )),
            }
        }
        [Cell::Vertex(v), Cell::Edge(e)] | [Cell::Edge(e), Cell::Vertex(v)] => {
            let q = vertex_point(body, v).ok_or_else(|| {
                desync("a vertex the carry or the output stage reads has no point")
            })?;
            match crate::census::on_edge_interior_margin(body, e, q, band) {
                Ok(Some(margin)) => Ok(margin),
                Ok(None) => Err(desync(
                    "the census confirms a minted vertex inside a minted edge that the door \
                     reads off it",
                )),
                Err(crate::census::EdgeUnread::Undecided(_)) => Err(desync(
                    "the census confirms a minted vertex inside a minted edge that the door \
                     reads in band",
                )),
                Err(crate::census::EdgeUnread::Refused(..)) => Err(desync(
                    "the census confirms a minted vertex inside a minted edge whose edge the \
                     door does not read",
                )),
            }
        }
        _ => Err(desync(
            "two cells the boolean minted on a carried record meet at a point that is \
             neither two vertices, a vertex inside an edge, nor two edges the carry read",
        )),
    }
}

/// A vertex's point.
pub(super) fn vertex_point<T: Real>(body: &Body<T>, v: VertexKey) -> Option<Point3<T>> {
    body.get_vertex(v)
        .and_then(|d| body.get_point(d.point))
        .copied()
}

/// Records the cell pair `x`, `y` (result keys), once, backed by
/// `cites` (a second record of the pair adds its citations). Two cells
/// that are one, or one of which bounds the other, are structure and
/// record nothing ([`Contact::new`]); every other pair is recorded,
/// whatever its kind: how the census confirms it is read from its two
/// cells' carriers, not decided here.
fn record<T: Real>(body: &Body<T>, out: &mut ContactRecords, x: End, y: End, cites: Cites) {
    let cell = |c: Cell| crate::contact_records::conventional_edge(body, c);
    if let Ok(contact) = Contact::new(body, cell(x.1), cell(y.1)) {
        out.push(Cited::new(contact, cites));
    }
}

/// **A pair's one-carrier glue, used on every operand face its census
/// moves**, each against the kept side's decided face: a read verdict was
/// read over every one ([`super::glue::decided_glue`] reads it again over
/// the faces it moves), and each wears the record read.
///
/// # Panics
///
/// Where the glue is no use on a face its census moves: the glue's census
/// and the one-record act's are one computation on one pair of bodies, so
/// a miss is a kernel defect.
pub(super) fn used_on_every_moved_face<T: geom_brep::ScalarLanes>(
    glue: &super::OneCarrierGlue<T>,
    (a, b): (&Body<T>, &Body<T>),
    (fa, fb): (FaceKey, FaceKey),
    census: &super::glue::GlueCensus,
) {
    for &f in &census.moved {
        let (x, y) = match census.moving() {
            Operand::A => ((a, f), (b, fb)),
            Operand::B => ((a, fa), (b, f)),
        };
        let used = match glue.verdict() {
            Some(verdict) => verdict.used_on(x, y),
            None => glue.unread_use_on(x, y),
        };
        if used.is_none() {
            unreachable!(
                "the one-carrier glue of {:?} is no use on {f:?}, a face its census moves: the \
                 glue reads a verdict over every face it moves",
                (fa, fb)
            );
        }
    }
}

/// **The classes a Boolean's glue proposed**, lowered to its result's
/// faces, which its output merge reads with its runs, each class whole
/// once ([`Body::merge_coplanar_faces_glued_unjoined`]). Only the
/// Boolean's result lowering builds them ([`Self::of_result`]).
#[derive(Clone, Debug, Default)]
pub(super) struct GluedClasses {
    classes: Vec<Vec<crate::one_record::Wearer>>,
}

/// **One glued pair, lowered**: its two records in the result's keys,
/// A's then B's, whether their charts face one way, and the result faces
/// each side moves where the other's record is kept.
struct Link {
    records: [SurfaceKey; 2],
    agree: bool,
    moves: [BTreeSet<FaceKey>; 2],
}

impl GluedClasses {
    /// No class.
    pub(in crate::boolean) fn none() -> Self {
        Self::default()
    }

    /// The classes, each its records in the operands' order.
    pub(super) fn classes(&self) -> &[Vec<crate::one_record::Wearer>] {
        &self.classes
    }

    /// **Each class the glue's one-carrier pairs make, lowered to the
    /// result's faces through the Boolean's face lineage**, never through
    /// records ([`lowered_faces`]). Pairs that share a record are one
    /// class: pair verdicts propose which faces may be one and never
    /// compose, so the class is read whole, every record it wears offered
    /// (DESIGN `[operations.operators]`). Its records are listed A's
    /// first, then B's, each side in the order of the pairs, and each
    /// record moves every result face the decided face on its side and
    /// that face's closure under same-record adjacency
    /// ([`crate::one_record::moved_closure`], read on the operand) left
    /// that still wears it: their fragments, read through the faces the
    /// join merged back. A pair one of whose records the result does not
    /// hold licenses nothing; a pair whose two faces share a record asks
    /// nothing.
    ///
    /// The record's relation says whether the two operand faces'
    /// material sides agree, and each face's sense turns its material
    /// side to its chart's normal, so the two glued faces' own senses
    /// say how the two operands' charts face. ∖ reads B reverted: its
    /// material side is the other one, and its face's sense on the
    /// record the result holds is the one revert leaves it
    /// ([`crate::revert::reverted_sense`]). `b` is therefore B as the
    /// caller gave it, never the reverted copy the result was built
    /// from, whose senses revert has already turned. A class's first
    /// record faces as a result face wearing it does, and each other as
    /// its pairs say against it.
    ///
    /// # Errors
    ///
    /// [`BooleanError::JoinDesync`] where a result face an edge joins on
    /// one record to a face a class moves is no lowered face (the lineage
    /// lost a fragment of a face the verdict was read over), or where two
    /// pairs state two chart relations between one class's records: a
    /// kernel defect.
    pub(super) fn of_result<T: geom_brep::ScalarLanes>(
        op: BooleanOp,
        result: &Body<T>,
        (a, b): (&Body<T>, &Body<T>),
        decls: &Glue<T>,
        (desc, graft): (&Descendants, &GraftMap),
    ) -> Result<Self, BooleanError> {
        let views = [KeyView::Direct, KeyView::Graft(graft)];
        let decided = decls.one_carrier_faces();
        let wears = |f: FaceKey, record: SurfaceKey| {
            result.get_face(f).is_some_and(|g| g.surface == record)
        };
        let links: Vec<Link> = decls
            .pairs
            .iter()
            .filter_map(|pair| {
                let glue = pair.one_carrier_glue()?;
                let (fa, fb) = (a.get_face(pair.a)?, b.face(pair.b)?);
                // A-clone surface keys ARE result keys (carve/clone
                // preserve them); B bridges through the graft.
                let ka = fa.surface;
                let kb = graft.surfaces.get(fb.record().surface).copied()?;
                (ka != kb && result.get_surface(ka).is_ok() && result.get_surface(kb).is_ok())
                    .then_some(())?;
                used_on_every_moved_face(
                    &glue,
                    (a, b),
                    (pair.a, pair.b),
                    &pair.census(a, b, &decided),
                );
                let subtracts = op == BooleanOp::Subtract;
                let b_sense = if subtracts {
                    crate::revert::reverted_sense(fb.expect_described(), fb.sense())
                } else {
                    fb.sense()
                };
                let agree = crate::one_record::charts_agree(
                    glue.aligned() != subtracts,
                    [fa.sense, b_sense],
                );
                let lowered = |side: Operand, operand: &Body<T>, f: FaceKey, record| {
                    crate::one_record::moved_closure(operand, &[f])
                        .into_iter()
                        .flat_map(|g| lowered_faces(result, desc, (side, &views[side.index()]), g))
                        .filter(|&g| wears(g, record))
                        .collect::<BTreeSet<FaceKey>>()
                };
                Some(Link {
                    records: [ka, kb],
                    agree,
                    moves: [
                        lowered(Operand::A, a, pair.a, ka),
                        lowered(Operand::B, b, pair.b, kb),
                    ],
                })
            })
            .collect();
        let listed: Vec<SurfaceKey> = links
            .iter()
            .map(|l| l.records[0])
            .chain(links.iter().map(|l| l.records[1]))
            .fold(Vec::new(), |mut out, r| {
                if !out.contains(&r) {
                    out.push(r);
                }
                out
            });
        let desync = |what| Err(BooleanError::JoinDesync { what });
        let mut facing: BTreeMap<SurfaceKey, bool> = BTreeMap::new();
        let mut classes = Vec::new();
        for &first in &listed {
            if facing.contains_key(&first) {
                continue;
            }
            let sense = result
                .faces()
                .find(|(_, g)| g.surface == first)
                .is_none_or(|(f, _)| result.proven_face(f).record().sense.same_sense());
            facing.insert(first, sense);
            let mut members = vec![first];
            let mut pending = vec![first];
            while let Some(r) = pending.pop() {
                for link in links.iter().filter(|l| l.records.contains(&r)) {
                    let other = if link.records[0] == r {
                        link.records[1]
                    } else {
                        link.records[0]
                    };
                    let stated = facing[&r] == link.agree;
                    match facing.get(&other) {
                        Some(&had) if had != stated => {
                            return desync(
                                "two one-carrier verdicts state two chart relations between \
                                 the records of one glued class",
                            );
                        }
                        Some(_) => {}
                        None => {
                            facing.insert(other, stated);
                            members.push(other);
                            pending.push(other);
                        }
                    }
                }
            }
            let moves = |r: SurfaceKey| -> BTreeSet<FaceKey> {
                links
                    .iter()
                    .flat_map(|l| {
                        (0..2)
                            .filter(move |&i| l.records[i] == r)
                            .map(move |i| &l.moves[i])
                    })
                    .flatten()
                    .copied()
                    .collect()
            };
            let class: Vec<crate::one_record::Wearer> = listed
                .iter()
                .filter(|r| members.contains(r))
                .filter_map(|&record| {
                    let moves = moves(record);
                    let face = moves.first().copied().or_else(|| {
                        result
                            .faces()
                            .find(|(_, g)| g.surface == record)
                            .map(|(f, _)| f)
                    })?;
                    Some(crate::one_record::Wearer {
                        record,
                        face,
                        facing: facing[&record],
                        moves,
                    })
                })
                .collect();
            for w in &class {
                let moved: Vec<FaceKey> = w.moves.iter().copied().collect();
                if crate::one_record::moved_closure(result, &moved).len() != moved.len() {
                    return desync(
                        "a result face an edge joins on one record to a face a glued class \
                         moves is no fragment of a face its verdicts were read over",
                    );
                }
            }
            if class.len() > 1 {
                classes.push(class);
            }
        }
        Ok(Self { classes })
    }
}

/// **The result faces operand face `f` left**, in `side`'s view: its
/// fragments through the join's divisions ([`crate::lineage::Descent`],
/// `f` a face of the re-cut operand, [`Keys::Recut`]),
/// each read through the faces the join merged back
/// ([`Descendants::holding`]), carried into the result's keys, and live.
fn lowered_faces<T: Real>(
    result: &Body<T>,
    desc: &Descendants,
    (side, view): (Operand, &KeyView<'_>),
    f: FaceKey,
) -> Vec<FaceKey> {
    let mut out: Vec<FaceKey> = Vec::new();
    for g in crate::lineage::Descent::of(f, desc.divisions(side, Keys::Recut)).cells() {
        let Some(g) = view.face(desc.holding(side, g)) else {
            continue;
        };
        if result.get_face(g).is_some() && !out.contains(&g) {
            out.push(g);
        }
    }
    out
}

/// **Which pieces of an operand each face of a result came from**: the
/// faces each operand face became, read through everything that names one
/// (the cut-ins' and the join's divisions, the key view, the output
/// stage's substitutions, the partings and the merge after them), each
/// with the solid it lay in. A face merged from several holds them all.
/// Empty where each operand holds one solid ([`Glue::solids`]), since the
/// question it serves is of two solids of one operand ([`Held::joined`]).
///
/// No row needs the faces the join merged back ([`Descendants::holding`]) or
/// those the merge after the partings took in: no scene was found that loses
/// a seat without them. They are read all the same, since each names a face
/// of the result by another key, and a face left out is a seat not asked
/// about.
#[derive(Default)]
pub(super) struct CameFrom {
    from: BTreeMap<FaceKey, Vec<(Operand, crate::entity::SolidKey, FaceKey)>>,
}

impl CameFrom {
    /// The pieces `decls`' operands' faces became, in the body as `parted`,
    /// `remerge` and, after them, `apart` left it, the faces divided where
    /// their boundary cut them apart, each `(piece, face)`.
    fn of<T: geom_brep::ScalarLanes>(
        decls: &Glue<T>,
        views: [&KeyView<'_>; 2],
        desc: &Descendants,
        (parted, remerge): (&[super::slit::Parted], Option<&Remerge>),
        apart: &[(FaceKey, FaceKey)],
    ) -> Self {
        let merged_later: BTreeMap<FaceKey, FaceKey> = remerge
            .iter()
            .flat_map(|r| r.groups())
            .flat_map(|g| g.absorbed.iter().map(|&f| (f, g.kept)))
            .collect();
        let mut from: BTreeMap<FaceKey, Vec<_>> = BTreeMap::new();
        for side in Operand::BOTH {
            for (&f, &solid) in &decls.solids[side.index()] {
                let pieces = crate::lineage::Descent::of(f, desc.divisions(side, Keys::Input));
                let mut held: BTreeSet<FaceKey> = pieces
                    .cells()
                    .filter_map(|g| views[side.index()].face(desc.holding(side, g)))
                    .filter_map(|g| match desc.cells.survivor(Cell::Face(g)) {
                        Cell::Face(g) => Some(g),
                        Cell::Edge(_) | Cell::Vertex(_) => None,
                    })
                    .collect();
                for p in parted {
                    if held.contains(&p.face) {
                        held.extend(p.divided);
                    }
                }
                let mut held: BTreeSet<FaceKey> = held
                    .into_iter()
                    .map(|mut g| {
                        while let Some(&kept) = merged_later.get(&g) {
                            g = kept;
                        }
                        g
                    })
                    .collect();
                for &(piece, face) in apart {
                    if held.contains(&face) {
                        held.insert(piece);
                    }
                }
                for g in held {
                    let row = (side, solid, f);
                    let rows = from.entry(g).or_default();
                    if !rows.contains(&row) {
                        rows.push(row);
                    }
                }
            }
        }
        Self { from }
    }

    /// Two faces of one operand, of two of its solids, that `x` and `y`
    /// came from: the first of [`Self::every_two_pieces`].
    fn two_pieces(&self, x: FaceKey, y: FaceKey) -> Option<(Operand, [FaceKey; 2])> {
        (self.every_two_pieces(x, y).next()).map(|(side, _, faces)| (side, faces))
    }

    /// Each two faces of one operand, of two of its solids, that `x` and `y`
    /// came from, with those solids.
    fn every_two_pieces(
        &self,
        x: FaceKey,
        y: FaceKey,
    ) -> impl Iterator<Item = (Operand, [crate::SolidKey; 2], [FaceKey; 2])> {
        let of = |face| self.from.get(&face).into_iter().flatten();
        of(x).flat_map(move |&(side, solid, f)| {
            of(y)
                .filter(move |&&(other, s, _)| other == side && s != solid)
                .map(move |&(_, s, g)| (side, [solid, s], [f, g]))
        })
    }

    /// Each two solids of one operand that a solid of `body` holds faces of,
    /// once.
    fn joined<T: Real>(&self, body: &Body<T>) -> Vec<(Operand, [crate::SolidKey; 2])> {
        let mut held: BTreeMap<_, BTreeSet<crate::SolidKey>> = BTreeMap::new();
        for (&f, rows) in &self.from {
            for &(side, piece, _) in rows {
                if let Some(solid) = body.solid_of_face(f) {
                    held.entry((solid, side)).or_default().insert(piece);
                }
            }
        }
        let mut pairs = BTreeSet::new();
        for ((_, side), pieces) in held {
            let pieces: Vec<_> = pieces.into_iter().collect();
            for (k, &q) in pieces.iter().enumerate() {
                pairs.extend(pieces[..k].iter().map(|&p| (side.index(), [p, q])));
            }
        }
        let pairs = pairs.into_iter();
        pairs
            .map(|(side, pair)| (Operand::BOTH[side], pair))
            .collect()
    }
}

/// **What the result gate reads of the pieces an operand held apart**,
/// once the result is sorted into solids ([`gate`]): the face–face records
/// carried in, each record's two faces to lie in two shells
/// ([`Self::apart`]); and which pieces each face came from, no two of
/// which are to rest on each other inside one solid ([`Self::joined`]).
pub(super) struct Held<'a, T: Real> {
    contacts: &'a ContactRecords,
    /// How many rows the op returns beside the body, which `contacts`
    /// cite ([`crate::Backing::Decided`]).
    rows: usize,
    records: [&'a OperandRecords; 2],
    joined: CameFrom,
    /// The operands whose faces `joined` names, where the pass has them to
    /// ask.
    operands: Option<Uncut<'a, T>>,
}

#[cfg(test)]
impl<T: Real> Held<'static, T> {
    /// No record carried: a row that gates a body built by hand.
    fn nothing() -> Self {
        Self {
            contacts: Box::leak(Box::default()),
            rows: 0,
            records: [Box::leak(Box::default()), Box::leak(Box::default())],
            joined: CameFrom::default(),
            operands: None,
        }
    }
}

impl<'a, T: geom_brep::ScalarLanes> Held<'a, T> {
    /// The records `contacts` carries from `decls`' operands, citing
    /// `rows`, the rows the op returns, and the pieces the result's faces
    /// came from, with the operands that they were faces of.
    fn of(
        (contacts, rows): (&'a ContactRecords, &[crate::Coincidence]),
        decls: &'a Glue<T>,
        joined: CameFrom,
        operands: Option<Uncut<'a, T>>,
    ) -> Self {
        Self {
            contacts,
            rows: rows.len(),
            records: [&decls.records_a, &decls.records_b],
            joined,
            operands,
        }
    }

    /// **No two pieces of one operand rest on each other inside one solid
    /// of the result.** Two solids of an operand may lie on each other with
    /// no record to say so, where the reading of their contact refused, so
    /// an op that makes one solid of them asks it of their faces
    /// ([`crate::census::joined_rest`]). By solid and not by shell: two
    /// pieces cut from the inside of a target leave two cavities of one
    /// solid, with a sheet of no thickness between them. Two pieces that
    /// stay two solids are not asked about.
    ///
    /// A pair left unread is asked again of the operand's own faces that the
    /// two came from ([`Self::apart_at_rest`]).
    ///
    /// # Errors
    ///
    /// [`BooleanError::TouchesItself`]; [`BooleanError::JoinedRestUnread`]
    /// where the reading does not decide. Where a dual's base refuses the
    /// body's copy nothing is refused here: the finish copies the same
    /// body and refuses with the copy's reason.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
    // certified face boxes the sweep built; forwards and reads no bracket of its own
    fn joined(&self, body: &Body<T>, band: Band, tol: Tol) -> Result<(), BooleanError>
    where
        T: Decide + Bounds + AtRestPolicy,
    {
        use crate::census::JoinedRests;
        if self.joined.joined(body).is_empty() {
            return Ok(());
        }
        let asked = |x, y| self.joins(body, x, y);
        let Ok(found) = crate::census::joined_rest(body, asked, band, tol) else {
            return Ok(());
        };
        let two_pieces = |[x, y]: [FaceKey; 2]| {
            (self.joined.two_pieces(x, y)).unwrap_or_else(|| {
                unreachable!("a pair is asked about only where its faces came from two pieces")
            })
        };
        let unread = match found {
            JoinedRests::Rests(pair) => {
                let (operand, faces) = two_pieces(pair);
                return Err(BooleanError::TouchesItself {
                    operand,
                    record: self.records[operand.index()]
                        .face_face()
                        .find(|&(_, a, b)| [a, b] == faces || [b, a] == faces)
                        .map(|(c, ..)| c.record),
                    faces,
                });
            }
            JoinedRests::Unread(unread) => unread,
        };
        let apart = self.apart_at_rest(unread.iter().map(|&(pair, _)| pair), band, tol);
        match (unread.into_iter()).find(|(pair, _)| !apart.contains(pair)) {
            None => Ok(()),
            Some((pair, why)) => {
                let (operand, faces) = two_pieces(pair);
                Err(BooleanError::JoinedRestUnread {
                    operand,
                    faces,
                    why,
                })
            }
        }
    }

    /// **Those of `pairs`, faces of the result, whose pieces an operand holds
    /// apart**: every two faces that the pair came from, of one operand and
    /// two of its solids, are certified to share no area there.
    ///
    /// A face merged from two pieces and the material between them borders
    /// faces of both. What is left of a face lies in it, so an area that two
    /// faces of the result share, some two that they were made of share: two
    /// of these, or two of one solid, whose area the operand already held and
    /// the op does not make; or one of either operand, which the op reads as
    /// it takes the two together. One left open leaves the pair unread.
    fn apart_at_rest(
        &self,
        pairs: impl Iterator<Item = [FaceKey; 2]>,
        band: Band,
        tol: Tol,
    ) -> BTreeSet<[FaceKey; 2]>
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
    // certified face boxes the sweep built; forwards and reads no bracket of its own
    where
        T: Decide + Bounds + AtRestPolicy,
    {
        let Some(operands) = self.operands else {
            return BTreeSet::new();
        };
        let sorted = |[f, g]: [FaceKey; 2]| if f <= g { [f, g] } else { [g, f] };
        let came: Vec<_> = pairs
            .map(|pair| {
                let from: Vec<_> = (self.joined.every_two_pieces(pair[0], pair[1]))
                    .map(|(side, _, faces)| (side, faces))
                    .collect();
                (pair, from)
            })
            .collect();
        // Every pair of the operand's faces left open; none where one of
        // them rests, which ends the reading before the rest are read.
        let open = Operand::BOTH.map(|side| {
            let asked: BTreeSet<[FaceKey; 2]> = (came.iter())
                .flat_map(|(_, from)| from)
                .filter(|&&(operand, _)| operand == side)
                .map(|&(_, faces)| sorted(faces))
                .collect();
            let of = |f, g| asked.contains(&sorted([f, g]));
            match crate::census::joined_rest(operands.of(side), of, band, tol) {
                Ok(crate::census::JoinedRests::Unread(open)) => {
                    Some(open.into_iter().map(|(f, _)| sorted(f)).collect())
                }
                Ok(crate::census::JoinedRests::Rests(_)) | Err(_) => None::<BTreeSet<_>>,
            }
        });
        came.into_iter()
            .filter(|(_, from)| {
                from.iter().all(|&(side, faces)| {
                    (open[side.index()].as_ref()).is_some_and(|open| !open.contains(&sorted(faces)))
                })
            })
            .map(|(pair, _)| pair)
            .collect()
    }

    /// Whether one solid of `body` holds `x` and `y`, of two pieces of one
    /// operand.
    fn joins(&self, body: &Body<T>, x: FaceKey, y: FaceKey) -> bool {
        let solid = body.solid_of_face(x);
        solid.is_some() && solid == body.solid_of_face(y) && self.joined.two_pieces(x, y).is_some()
    }

    /// **The pieces that `body` joins**, each two with the faces of theirs
    /// that nothing parts in it ([`crate::census::unparted`]).
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
    // certified face boxes the sweep built; forwards and reads no bracket of its own
    fn pieces(&self, body: &Body<T>, band: Band) -> Vec<JoinedPieces>
    where
        T: Decide + Bounds + AtRestPolicy,
    {
        let mut joined: Vec<JoinedPieces> = (self.joined.joined(body).into_iter())
            .map(|(operand, solids)| JoinedPieces {
                operand,
                solids,
                unparted: Vec::new(),
            })
            .collect();
        if joined.is_empty() {
            return joined;
        }
        let asked = |x, y| self.joins(body, x, y);
        for pair in crate::census::unparted(body, self.contacts, asked, band) {
            let [x, y] = pair.faces;
            for (operand, solids, faces) in self.joined.every_two_pieces(x, y) {
                let of = (joined.iter_mut())
                    .find(|p| p.operand == operand && solids.iter().all(|s| p.solids.contains(s)));
                let Some(of) = of else {
                    unreachable!("two faces of one solid came from two pieces that it joins")
                };
                let [f, g] = faces;
                let (faces, pieces) = if solids == of.solids {
                    ([f, g], [x, y])
                } else {
                    ([g, f], [y, x])
                };
                let cites = (pair.by.iter()).flat_map(|&at| self.contacts.rows()[at].cites.iter());
                let carried = cites.filter_map(|backing| match backing {
                    Backing::Carried { input, record }
                        if Operand::of_input(input) == Some(operand) =>
                    {
                        Some(record)
                    }
                    Backing::Carried { .. } | Backing::Decided(_) => None,
                });
                of.unparted.push(UnpartedFaces {
                    faces,
                    pieces,
                    stated: pair.stated,
                    carried: carried.collect(),
                });
            }
        }
        joined
    }

    /// **No shell holds both faces of a carried area record**
    /// ([`crate::contact::area_record`]). Two pieces an operand held
    /// apart over an area, joined into one solid elsewhere, lie on each
    /// other inside one shell, which the census and tier 3′ do not read:
    /// [`BooleanError::TouchesItself`].
    fn apart(&self, body: &Body<T>) -> Result<(), BooleanError> {
        let shell = |f: FaceKey| body.get_face(f).map(|d| d.shell);
        for row in self.contacts.rows() {
            let crate::ContactKind::FaceFace(x, y) = row.record.kind() else {
                continue;
            };
            if shell(x).is_none()
                || shell(x) != shell(y)
                || !crate::contact::area_record(body, x, y)
            {
                continue;
            }
            for backing in row.cites.iter() {
                let Backing::Carried { input, record } = backing else {
                    continue;
                };
                let Some(operand) = Operand::of_input(input) else {
                    unreachable!(
                        "a boolean's row cites a record carried in by input {input}, though a \
                         boolean's inputs are its two operands"
                    );
                };
                let Some(faces) = self.records[operand.index()]
                    .face_face()
                    .find(|(c, ..)| c.record == record)
                    .map(|(_, a, b)| [a, b])
                else {
                    continue;
                };
                return Err(BooleanError::TouchesItself {
                    operand,
                    record: Some(record),
                    faces,
                });
            }
        }
        Ok(())
    }
}

/// **The result gate every [`BooleanBody`] passes**, at the site that
/// built it: the body is sorted one solid per piece of material
/// ([`crate::pieces`]), and no shell holds both faces of a face–face
/// record an operand carried in ([`Held::apart`]), and no solid two pieces
/// of an operand that rest on each other ([`Held::joined`]). A pair of those
/// pieces that is not read gives way to the refusal of the line read below.
/// The edges on every line where two or more lie are then read for disjoint
/// material
/// ([`coincident_wedges_disjoint`]), at every scalar. Two that overlap
/// are sheets that the pairing by the material does not exchange
/// ([`super::sheets`]), and refuse as that limit
/// at once, whether or not a record backs them. A reading that did not
/// decide waits for the finish: a body tier 3 refuses (a lamina's
/// degenerate wedge) answers with tier 3's finding. The body is then
/// finished ([`AtRestPolicy::finish`]) holding the records the op
/// decided, each confirmed there, so the finish rides the result and is
/// taken on the bits the caller receives. A solid whose only shell
/// check 7 certified in band passes: how thin a result is gets judged by
/// its pairs alone (D10, Booleans).
///
/// # Errors
///
/// [`BooleanError::Pieces`] where the body's pieces cannot be read;
/// [`BooleanError::TouchesItself`] where two joined pieces rest on each other;
/// [`coincident_wedges_disjoint`]'s overlap; [`BooleanError::JoinedRestUnread`]
/// where whether two joined pieces do was not read, unless
/// [`coincident_wedges_disjoint`] refuses; [`BooleanError::ResultInvalid`]
/// carrying the gate's findings; [`coincident_wedges_disjoint`]'s other
/// refusals.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
pub(super) fn gate<T: Decide + Bounds + AtRestPolicy>(
    body: Body<T>,
    held: &Held<'_, T>,
    band: Band,
    tol: Tol,
) -> Result<T::Finished, BooleanError> {
    // A record cites a row the op hands back beside the body, which the
    // carry renumbered it onto.
    if held.contacts.cites_past(held.rows).is_some() {
        return Err(BooleanError::JoinDesync {
            what: "a contact record cites a row the op does not return",
        });
    }
    let mut body = body;
    // The sort reads stored rows on a spline face, which no closed-form
    // lift derives, so it reads them completed. A face completion leaves
    // short is the finish's to report: the gate answers with the finish's
    // finding set, the refusals beside every other finding, sorted where
    // the sort reads the body whole and unsorted where its probe met the
    // unfilled face.
    let pad = crate::boxes::sweep_pad(band);
    // cover-reader: refuses — the cylinder-face arm clears a face box against the ball's extent before refusing by kind: a bigger box refuses an operation whose faces never meet
    let face_box = |body: &Body<T>, f| Some(crate::boxes::face_box(body, f, pad, band));
    crate::finish::fed(&mut body, Some(held.contacts), tol, |body| {
        // cover-reader: refuses — the cylinder-face arm clears a face box against the ball's extent before refusing by kind: a bigger box refuses an operation whose faces never meet
        crate::pieces::sort_into_pieces(body, band, tol, T::quad_lane(), Some(&face_box), None)
    })
    .map_err(|fed| match fed {
        crate::finish::Fed::NotFinished(findings) => BooleanError::ResultInvalid { findings },
        crate::finish::Fed::Read(e) => BooleanError::Pieces(e),
    })?;
    held.apart(&body)?;
    // Two pieces found to rest on each other refuse at once. A pair that is
    // not read waits for the wedges' read below, whose own refusal names the
    // edges in the way: two pieces a few ε apart along a line are in band of
    // each other for both.
    let unread = match held.joined(&body, band, tol) {
        Err(unread @ BooleanError::JoinedRestUnread { .. }) => Some(unread),
        read => {
            read?;
            None
        }
    };
    // A wrong-side pair the wedges' read finds refuses as the limit it is
    // (`CoincidentWedges`) ahead of the finish, which would read the same pair
    // where it is recorded and report only a body it refuses.
    let line = match coincident_wedges_disjoint(&body, band) {
        Err(overlap) if overlap.is_wedge_overlap() => {
            return Err(overlap);
        }
        line => line,
    };
    if let Some(unread) = unread {
        line?;
        return Err(unread);
    }
    #[cfg(feature = "door-tier3-meter")]
    let from = std::time::Instant::now();
    #[cfg(any(test, feature = "test-support"))]
    let kinds = refused_faces::kinds(&body);
    let finished = T::finish(crate::Built::of(body).recording(held.contacts.clone()), tol);
    #[cfg(any(test, feature = "test-support"))]
    if let Err(findings) = &finished {
        refused_faces::note(&kinds, findings.as_slice());
    }
    #[cfg(feature = "door-tier3-meter")]
    super::door_meter::note_gate(super::door_meter::GateReading::of(
        from.elapsed(),
        finished
            .as_ref()
            .map(|_| ())
            .map_err(crate::NotFinished::as_slice),
    ));
    let finished = finished.map_err(BooleanError::result_refused)?;
    line?;
    Ok(finished)
}

/// **The face the result gate last refused a volume on, and its surface
/// kind**: the record [`refused_face_kind`] reads, so a row pinning a
/// refusal on a chart can read that chart off the face itself rather
/// than off its message alone. Each refusing gate of this thread
/// overwrites it.
#[cfg(any(test, feature = "test-support"))]
mod refused_faces {
    use crate::body::Body;
    use crate::entity::FaceKey;
    use crate::props::MassPropsError;
    use crate::validate::ValidationError;
    use geom_core::Real;

    std::thread_local! {
        static LAST: core::cell::Cell<Option<(FaceKey, geom::SurfaceKind)>> =
            const { core::cell::Cell::new(None) };
    }

    /// Every face of `body` and its surface kind, read before the gate
    /// takes the body.
    pub(super) fn kinds<T: Real>(body: &Body<T>) -> Vec<(FaceKey, geom::SurfaceKind)> {
        body.face_views()
            .map(|face| (face.key(), face.expect_described().kind()))
            .collect()
    }

    /// The face a validation finding refuses the volume of.
    pub(super) fn of(error: &ValidationError) -> Option<FaceKey> {
        match error {
            ValidationError::VolumeUncomputable {
                source:
                    MassPropsError::Face { face, .. } | MassPropsError::RingOnCurvedFace { face },
                ..
            } => Some(*face),
            _ => None,
        }
    }

    /// Records the first face `errors` refuse a volume on, with its kind.
    pub(super) fn note(kinds: &[(FaceKey, geom::SurfaceKind)], errors: &[ValidationError]) {
        if let Some(face) = errors.iter().find_map(of)
            && let Some(&(_, kind)) = kinds.iter().find(|(f, _)| *f == face)
        {
            LAST.with(|l| l.set(Some((face, kind))));
        }
    }

    /// The recorded face's kind, where it is `face`.
    pub(super) fn kind_of(face: FaceKey) -> Option<geom::SurfaceKind> {
        LAST.with(core::cell::Cell::get)
            .and_then(|(f, kind)| (f == face).then_some(kind))
    }
}

/// **The surface kind of the face whose volume `e` refuses**: where `e`
/// is the result gate's single volume finding on one face
/// ([`ValidationError::VolumeUncomputable`](crate::ValidationError::VolumeUncomputable) on a face's closed form or
/// quadrature, or a ring on a curved face), that face's kind as the gate
/// was handed it. Read it right after the boolean that refused: the
/// record is this thread's last refusing gate's.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn refused_face_kind(e: &BooleanError) -> Option<geom::SurfaceKind> {
    let BooleanError::ResultInvalid { findings } = e else {
        return None;
    };
    let [error] = findings.as_slice() else {
        return None;
    };
    refused_faces::of(error).and_then(refused_faces::kind_of)
}

/// A sphere face that a plane face's carrier or a sphere face's
/// carrier cuts in a circle certified inside both faces with no event (the section
/// certificate's R-loop). The face is cut along the meridian of its own
/// sphere's chart through the circle's centre (through a point of the
/// circle, `u_ref`'s, where the centre's direction is a pole of the
/// chart), from its boundary below the circle to its boundary above: a
/// new seam of the face, which the circle crosses twice inside the plane
/// face. Both pieces keep the
/// surface key (the maximal form a curved operand takes), a meridian
/// and the face's own edges bound each, and the re-entered crossing
/// layer meets the circle at the two crossings. A section loop the
/// interior-loop guards prove inside a sphere face ([`interior_cuts`])
/// is cut in the same way, across its marched tube
/// ([`CutSection::Loop`]).
///
/// **A spheroid's face is cut so too**, across a plane's section of it.
/// The section is stated on the image that [`geom::ToSphere`] maps the
/// spheroid to, where it is a circle: the centre, the radius and the
/// section here are the image's ([`plane_cut_of_spheroid`]), the meridian
/// plane is both's, and [`apply_cut_ins`] runs the cut on the spheroid.
struct SphereCutIn<T: Real> {
    /// The operand holding the face.
    operand: Operand,
    /// The face the section lies inside, on a sphere or a spheroid.
    face: FaceKey,
    /// The sphere's center.
    center: Point3<T>,
    /// Its radius, the sphere's witness's size.
    radius: geom_core::Size<T>,
    /// The section the cut is across.
    section: CutSection<T>,
    /// The normal of the meridian plane the cut runs in, where the
    /// crossings path chose one clear of the face's first-pass sections
    /// ([`interior_cuts::closing_meridians`]). `None`: the section's
    /// own, the plane through its centre's direction ([`CutSection`]).
    meridian: Option<Vec3<T>>,
    /// The planes that a meridian the cut is turned to stands clear of, each
    /// by a point of it and its unit normal: those of the face's first-pass
    /// sections and of its other cuts ([`interior_cuts::closing_meridians`]).
    clear_of: Vec<(Point3<T>, Vec3<T>)>,
    /// Where the turns that are left to try start
    /// (`interior_cuts::meridian_turns`).
    turn: usize,
}

/// **The section a cut-in runs across** ([`SphereCutIn`]).
enum CutSection<T: Real> {
    /// A circle: the cut's meridian runs through its centre's direction,
    /// and it crosses the meridian at two points.
    Circle {
        /// The circle's center.
        foot: Point3<T>,
        /// Its radius.
        rho: T,
        /// Its axis.
        normal: Vec3<T>,
        /// A unit direction across the circle, which places a point of
        /// it where `foot` lies on the chart's polar axis.
        u_ref: Vec3<T>,
    },
    /// A marched loop ([`interior_cuts`]): the cut's meridian runs
    /// through `toward`'s direction from the centre, and the cut-in reads
    /// where the loop lies off its tube.
    Loop {
        /// A direction across the chart's axis, from the centre.
        toward: Vec3<T>,
        /// The loop's tube, each piece's least and greatest corners: the
        /// pieces hold every point of the loop, and each piece a piece of
        /// it.
        tube: Vec<([f64; 3], [f64; 3])>,
    },
}

/// The sphere extent scan's reading of a refused [`contfp`] on `face`, a
/// plane face of the operand facing the sphere's (`sphere_is`). The
/// operands are AT REST, past the operand gate, whose tier 2 refuses a
/// lone-vertex loop: meeting one here is a kernel bug. Every other
/// refusal reads as the reduction reads it ([`super::reduce::esc`]).
/// Two test-support doors run the scan on ungated bodies
/// (`test_support::boolean_through_the_join` and
/// [`no_crossings_certificates`]); there a lone-vertex loop is the
/// fixture's, and still answers this typed invariant.
fn extent_scan_refusal(e: ContainError, sphere_is: Operand, face: FaceKey) -> BooleanError {
    match e {
        ContainError::EmptyLoop(_) => BooleanError::ClassificationInvariant {
            what: "extent scan: a gated operand face has a lone-vertex loop",
        },
        e => super::reduce::esc(e, sphere_is.other(), face),
    }
}

/// The curved-EXTENT scan (fn-level story on the call site in
/// [`boolean_pipeline`]). Sound because every CURVED-involved boundary
/// pair is either **certified disjoint** (so a connected shell shares
/// its witness vertex's side — the vertex probe's missing
/// certificate), **an escape** (cut in and re-entered), or **refused
/// typed**. Plane-only configurations run zero new predicates.
///
/// Two classes, and they get different answers because different
/// evidence exists for them:
///
/// - **Sphere**: a sphere's true extent is `center ± r`, so the pairs
///   it can meet are enumerable exactly, and an escape through a plane
///   face is repairable by a cut of the face holding the circle. Two
///   spheres whose carriers
///   cross or touch, and a sphere touching a plane's carrier, are asked
///   whether their FACES meet ([`sphere_faces_apart`]); a crossing
///   circle inside both faces is an escape of each sphere through the
///   other, and both are cut in.
/// - **Torus, cylinder, cone and spline**: no closed-group extent
///   exists, so their pairs are certified per pair by the section
///   certificate ([`section_extent_pass`]), which runs after this scan.
///   A sphere's pairs with a cylinder, torus, cone or spline face are
///   the pass's too: none is an escape face, so disjointness is all the
///   scan would ask of them.
///
/// Determinism (D9): face-arena order throughout, so the cuts come in
/// arena order.
///
/// # Panics
///
/// Where an arena face's surface does not resolve (D2 row 4): a torn
/// surface is no sphere. The operands are at rest
/// (gated).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
fn sphere_extent_scan<T: Decide + Bounds + crate::props::AtRestPolicy>(
    a: &Indexed<'_, T>,
    b: &Indexed<'_, T>,
    evidence: &Evidence<'_>,
    band: Band,
) -> Result<(Vec<SphereCutIn<T>>, OnDeferred), BooleanError> {
    let rest = evidence.rest;
    let mut deferred = OnDeferred::default();
    // Every surface is read through its link first: a torn surface is a
    // broken at-rest operand, which panics (D2 row 4).
    for body in [a.body(), b.body()] {
        for face in body.face_views() {
            let _ = face.slot();
        }
    }
    let pad = boxes::sweep_pad(band);
    let axes = crate::separating::OperandAxes::new();
    let mut section_charts = ChartCache::default();
    let rows = [face_rows(a), face_rows(b)];
    let (a, b) = (a.body(), b.body());
    let mut cut_ins: Vec<SphereCutIn<T>> = Vec::new();
    for (x_is, x, x_rows, y, y_rows) in [
        (Operand::A, a, &rows[0], b, &rows[1]),
        (Operand::B, b, &rows[1], a, &rows[0]),
    ] {
        let mut seen: Vec<SurfaceKey> = Vec::new();
        for view in x.face_views() {
            let face = view.key();
            let x_surface = view.expect_described();
            let &geom::Surface::Sphere { frame, radius } = x_surface else {
                continue;
            };
            let center = frame.origin();
            if seen.contains(&view.record().surface) {
                continue;
            }
            let spheres = seen.len();
            seen.push(view.record().surface);
            // The certificate this scan spends is `center ± r`, which
            // over-claims for a trimmed group: the sound direction for
            // every SEPARATION test below, since a box that proves the
            // whole sphere clear proves every face on it clear. An
            // ESCAPE is read off the group's faces, closed or trimmed
            // alike: the section certificate places the circle inside
            // one face (R-loop), and that face takes the cut
            // ([`SphereCutIn`]).
            // cover-reader: refuses — the sphere ball's box and each section circle's box decide the extent fallback: a bigger box turns a separated pair into a typed refusal
            let ball_box = boxes::centred_box(center, radius.get(), pad);
            mark_search(SPHERE_REACHES);
            for (at, &y_row) in y_rows.iter().enumerate() {
                let yf = y_row.face;
                // Each pair of a face on this sphere with `yf` the
                // section certificate refuses, with its refusal; empty
                // when it clears every one ([`sphere_faces_apart`]). A
                // carrier margin decided zero is a touch, no event where
                // this comes back empty; one in the band asks too, and
                // the certificate, reading it undecided, refuses.
                let mut faces = || {
                    sphere_faces_apart(
                        (x_is, x, x_rows),
                        view.record().surface,
                        (y, (at, y_row)),
                        evidence,
                        band,
                        &mut section_charts,
                        &axes,
                    )
                };
                let sphere_refusal = |holder, refusal| {
                    let ours = (holder, x_surface.kind());
                    let theirs = (yf, y_row.surface.kind());
                    let (of_a, of_b) = match x_is {
                        Operand::A => (ours, theirs),
                        Operand::B => (theirs, ours),
                    };
                    extent_refusal(refusal, (x_is, face), of_a, of_b)
                };
                match y_row.surface {
                    &geom::Surface::Plane { frame } => {
                        let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                        let (side, s) =
                            match ball_against_plane(center, radius.get(), origin, normal, band) {
                                Ok(read) => read,
                                Err(why) => {
                                    if !faces()?.is_empty() {
                                        return Err(why.into());
                                    }
                                    continue;
                                }
                            };
                        match side {
                            // Clear of the whole carrier plane.
                            NonzeroSign::Negative => {}
                            NonzeroSign::Positive => {
                                // Faces certified apart from this face
                                // pose no escape through it. Otherwise
                                // `held` is the first face on the sphere
                                // the certificate refused, with its
                                // reason.
                                let Some(&held) = faces()?.first() else {
                                    continue;
                                };
                                // The sphere definitely crosses the
                                // CARRIER in a circle; classify the
                                // circle against the FACE. Certified
                                // enclosure first: a circle box clear
                                // of every boundary-edge box cannot
                                // cross the boundary, so one exact
                                // witness extends to the whole circle.
                                let (foot, rho) =
                                    sphere_plane_circle(center, radius.get(), normal, s);
                                let circle = crate::separating::Circle {
                                    frame: frame.with_origin(foot),
                                    radius: rho,
                                };
                                // cover-reader: refuses — the sphere ball's box and each section circle's box decide the extent fallback: a bigger box turns a separated pair into a typed refusal
                                if face_boundary_meets(
                                    y,
                                    yf,
                                    (
                                        crate::separating::Item::Circle(circle),
                                        &boxes::circle_box(&circle, pad),
                                    ),
                                    axes.of(a, b, band),
                                    pad,
                                    band,
                                ) {
                                    return Err(BooleanError::FallbackExtentUnsupported {
                                        operand: x_is,
                                        face,
                                        what: "the sphere's section circle runs near the \
                                               plane face's boundary — whole-circle \
                                               membership cannot be certified from the \
                                               enclosures, and no crossing layer saw an \
                                               event",
                                    });
                                }
                                let witness = foot + u_ref * rho;
                                match contfp(y, yf, normal, witness, band)
                                    .map_err(|e| extent_scan_refusal(e, x_is, yf))?
                                {
                                    // The circle misses this face
                                    // (it crosses the carrier plane
                                    // elsewhere).
                                    FaceContainment::Out => {}
                                    // The whole-circle membership just
                                    // decided is the plane CARRIER's. The
                                    // sphere escapes where the certificate
                                    // placed the circle inside one of its
                                    // faces (R-loop), and that face takes
                                    // the cut ([`SphereCutIn`]).
                                    FaceContainment::In => match held {
                                        (holder, SectionRefusal::Loop) => {
                                            cut_ins.push(plane_circle_cut_in(
                                                (x_is, holder),
                                                (center, radius.size()),
                                                (foot, rho),
                                                (normal, u_ref),
                                            ));
                                        }
                                        (holder, refusal) => {
                                            return Err(sphere_refusal(holder, refusal));
                                        }
                                    },
                                    // Boxes cleared yet the witness is
                                    // ON the boundary: contradictory
                                    // enclosures, loudly.
                                    FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_) => {
                                        return Err(BooleanError::ClassificationInvariant {
                                            what: "extent scan: witness on a boundary the \
                                                   certified boxes cleared",
                                        });
                                    }
                                }
                            }
                        }
                    }
                    &geom::Surface::Sphere {
                        frame, radius: r2, ..
                    } => {
                        let c2 = frame.origin();
                        // Every face this sphere carries is a verified
                        // `Rest` against `yf` ([`Exempt::Rest`]): the
                        // carriers are one and every face of the pair
                        // only touches, so nothing of it is the scan's.
                        // The carrier's faces include `face`, so the
                        // set is never empty.
                        let rest_pair = |r: &FaceRow<'_, T>| match x_is {
                            Operand::A => Exempt::Rest(rest).answers(r.face, yf),
                            Operand::B => Exempt::Rest(rest).answers(yf, r.face),
                        };
                        if x_rows
                            .iter()
                            .filter(|r| r.key == view.record().surface)
                            .all(rest_pair)
                        {
                            continue;
                        }
                        let d = (c2 - center).norm();
                        // A decided zero is band-decided: the spheres
                        // touch within the tolerance, and a positive gap
                        // there is one a smaller tolerance decides apart.
                        // Where the faces may meet at the touch, it refuses
                        // as the question's in-band arm does, with its
                        // decided margin.
                        let gap = match crate::validate::decide_nonzero(
                            BooleanOpsRead::SphereSphereGap,
                            Margin::of(d - (radius.get() + r2.get())),
                            band,
                        ) {
                            Ok(gap) => gap,
                            Err(why) => {
                                if !faces()?.is_empty() {
                                    return Err(why.into());
                                }
                                continue;
                            }
                        };
                        match gap {
                            // Definitely separated.
                            NonzeroSign::Positive => {}
                            NonzeroSign::Negative => {
                                // Nested (one strictly inside the
                                // other) is boundary-disjoint too;
                                // anything else is the sphere×sphere
                                // seam frontier.
                                let big = radius.get().max(r2.get());
                                let small = radius.get().min(r2.get());
                                // Neither separated nor strictly nested:
                                // the CARRIERS cross in a circle while the
                                // crossing layer found no edge crossing a
                                // face. Whether the FACES meet is the
                                // section certificate's question, asked
                                // of every face on this sphere against
                                // `yf`: with no crossing anywhere, a circle
                                // certified out of one face of each pair,
                                // or evidenced by a touch on it (W4),
                                // leaves the two boundaries disjoint. A
                                // circle certified inside both faces is
                                // an escape off every edge, of each
                                // sphere through the other: the face
                                // holding it is cut in
                                // ([`sphere_pair_cut`]), and the other
                                // pass serves the other sphere; any
                                // other refusal of the certificate is
                                // its own reason, raised as the pass
                                // raises it. A touch (a decided zero)
                                // refuses as spheres that meet where the
                                // faces are not certified apart, unless the
                                // reduction settled the pair one carrier
                                // ([`OnDeferred::hold`]).
                                let nested = crate::validate::decide_reported(
                                    BooleanOpsRead::SphereSphereNested,
                                    Margin::of(big - (d + small)),
                                    band,
                                )?;
                                match Refused::of(nested, band) {
                                    None => {}
                                    Some(verdict @ Refused::Zero(_)) => {
                                        for (held, _) in faces()? {
                                            let pair = match x_is {
                                                Operand::A => (held, yf),
                                                Operand::B => (yf, held),
                                            };
                                            deferred.hold(
                                                evidence.settled,
                                                pair,
                                                BooleanError::SpheresMeet {
                                                    operand: x_is,
                                                    face,
                                                    verdict,
                                                },
                                            )?;
                                        }
                                        continue;
                                    }
                                    Some(Refused::Negative { .. }) => {
                                        match faces()?.first().copied() {
                                            None => {}
                                            Some((holder, SectionRefusal::Loop)) => {
                                                let cut = sphere_pair_cut(
                                                    (x_is, holder),
                                                    x_surface,
                                                    y_row.surface,
                                                    band,
                                                )?;
                                                cut_ins.push(cut);
                                            }
                                            Some((holder, refusal)) => {
                                                return Err(sphere_refusal(holder, refusal));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    // The section pass's: never an escape face, so the one
                    // question is disjointness. [`section_pass_takes`] names
                    // every kind, so a new one is placed there or does not
                    // compile.
                    other if section_pass_takes(other) => {}
                    // Neither the scan nor the section pass has a section
                    // for the rest: an approximated face (the pair-scoped
                    // operand gate refuses it by kind before this scan
                    // runs), a spindle and a spheroid.
                    _ => {
                        // REACH FIRST, kind second. This arm asks
                        // whether the ball can escape past THIS face;
                        // a face whose box cannot meet the ball's
                        // certified extent bounds no escape route
                        // through it, and its kind is then no more
                        // relevant here than it is at the operand
                        // gate. Only a face the ball may actually
                        // reach costs the operation its answer.
                        let reached = screen_candidate(SPHERE_REACHES, [spheres, at], || {
                            let clear = ball_out_of_reach(
                                (y, yf, y_row.bbox),
                                (center, radius.get(), &ball_box),
                                axes.of(a, b, band),
                                pad,
                                band,
                            );
                            (clear, clear != Some(true))
                        });
                        if !reached {
                            continue;
                        }
                        return Err(BooleanError::CurvedBooleanUnsupported {
                            operand: x_is.other(),
                            face: yf,
                            kind: y_row.surface.kind(),
                        });
                    }
                }
            }
        }
    }
    Ok((cut_ins, deferred))
}

/// **The cut-in across a plane's circle on a sphere**, the one
/// construction of it: `holder` of `operand`'s sphere (centre, radius)
/// cut across the circle about `foot` of radius `rho`
/// ([`sphere_plane_circle`]), on the plane's `normal` and `u_ref`.
fn plane_circle_cut_in<T: Real>(
    (operand, holder): (Operand, FaceKey),
    (center, radius): (Point3<T>, geom_core::Size<T>),
    (foot, rho): (Point3<T>, T),
    (normal, u_ref): (Vec3<T>, Vec3<T>),
) -> SphereCutIn<T> {
    SphereCutIn {
        operand,
        face: holder,
        center,
        radius,
        section: CutSection::Circle {
            foot,
            rho,
            normal,
            u_ref,
        },
        meridian: None,
        clear_of: Vec::new(),
        turn: 1,
    }
}

/// **The cut a plane crossing a sphere asks of `holder`**, the face of
/// `operand`'s sphere about `center` of `radius` that holds the circle
/// the plane `plane` cuts it in: the circle's foot and radius
/// ([`sphere_plane_circle`]), the plane's normal and `u_ref`. `None` where the
/// ball is read clear of the plane ([`ball_against_plane`]), which
/// leaves the caller's refusal standing.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where the ball's gap to the plane is in
/// band ([`SphereQuestion::AgainstPlane`], as the extent scan asks it).
fn plane_cut_of_sphere<T: Decide>(
    (operand, holder): (Operand, FaceKey),
    center: Point3<T>,
    radius: geom_core::Size<T>,
    plane: geom::Frame<T>,
    band: Band,
) -> Result<Option<SphereCutIn<T>>, BooleanError> {
    let normal = plane.axis();
    match ball_against_plane(center, radius.get(), plane.origin(), normal, band) {
        Ok((NonzeroSign::Positive, s)) => Ok(Some(plane_circle_cut_in(
            (operand, holder),
            (center, radius),
            sphere_plane_circle(center, radius.get(), normal, s),
            (normal, plane.u_ref()),
        ))),
        Ok((NonzeroSign::Negative, _)) => Ok(None),
        Err(why) => Err(why.into()),
    }
}

/// **The cut a plane crossing a spheroid asks of `holder`**: the cut the
/// plane's image asks of the spheroid's image sphere
/// ([`geom::ToSphere`]), whose circle is the section's. The map keeps the
/// meridian planes and draws points together, so a circle that is read
/// crossing one there is crossed on the spheroid by no less.
///
/// # Errors
///
/// As [`plane_cut_of_sphere`].
fn plane_cut_of_spheroid<T: Decide>(
    at: (Operand, FaceKey),
    frame: geom::Frame<T>,
    radii: geom::SpheroidRadii<T>,
    plane: geom::Frame<T>,
    band: Band,
) -> Result<Option<SphereCutIn<T>>, BooleanError> {
    let onto = geom::ToSphere::of(frame, radii);
    let image = geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
        onto.point(plane.origin()),
        geom_core::UnitVec3::along(onto.normal(plane.axis())),
        onto.vector(plane.u_ref()),
    ));
    let radius = radii.least_radius().size();
    plane_cut_of_sphere(at, onto.centre(), radius, image, band)
}

/// **The cut a sphere pair's crossing asks of `holder`**, the face of
/// `operand`'s sphere `x` that holds the circle `x` crosses the sphere
/// `y` in. The circle is the pair's radical-plane section, read from
/// its owner ([`geom_brep::sphere_sphere_section`]): its centre on the
/// centre line, its axis the unit centre line from `x` toward `y`, and
/// a unit `u_ref` across it.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn sphere_pair_cut<T: Decide>(
    (operand, holder): (Operand, FaceKey),
    x: &geom::Surface<T>,
    y: &geom::Surface<T>,
    band: Band,
) -> Result<SphereCutIn<T>, BooleanError> {
    let corrupt = |what| BooleanError::ClassificationInvariant { what };
    let &geom::Surface::Sphere {
        frame: carrier_frame,
        radius,
        ..
    } = x
    else {
        return Err(corrupt(
            "extent scan: a sphere pair's cut on a face not on a sphere",
        ));
    };
    let center = carrier_frame.origin();
    match geom_brep::sphere_sphere_section(x, y, band) {
        Ok(geom_brep::SphereSphereSection::Circle(geom::Curve3::Circle(circle))) => {
            let (foot, normal, u_ref) = (circle.frame().origin(), circle.axis(), circle.u_ref());
            let rho = circle.radius();
            Ok(SphereCutIn {
                operand,
                face: holder,
                center,
                radius: radius.size(),
                section: CutSection::Circle {
                    foot,
                    rho,
                    normal,
                    u_ref,
                },
                meridian: None,
                clear_of: Vec::new(),
                turn: 1,
            })
        }
        Err(geom_brep::SectionError::Escalated(margin)) => {
            Err(AskedReading::of_cut_in_section(&margin).raise())
        }
        Ok(_) | Err(_) => Err(corrupt(
            "extent scan: spheres the scan decided cross have no section circle",
        )),
    }
}

/// **Whether the ball about `center` of radius `radius` is out of reach of
/// `y`'s face `yf`**: their boxes (`face_box`, the ball's `ball_box`) do not
/// overlap, or the narrow phase parts the face from the WHOLE
/// ball ([`crate::separating::Item::Ball`]), `None` where it could not be
/// read. The question is the ball's
/// escape, so it is asked of the ball whatever part of the sphere the
/// faces on it keep: a reach of those faces is a subset of the ball, and
/// a face clear of that subset may still lie inside the ball.
fn ball_out_of_reach<T: geom_brep::ScalarLanes>(
    // cover-reader: refuses — the approximated or spindle face's fallback refuses unless the ball's extent clears the face box: a bigger box refuses a separated pair as CurvedBooleanUnsupported
    (y, yf, face_box): (&Body<T>, FaceKey, &bvh::Aabb),
    (center, radius, ball_box): (Point3<T>, T, &bvh::Aabb),
    axes: &[geom_core::UnitVec3<T>],
    pad: f64,
    band: Band,
) -> Option<bool> {
    // cover-reader: refuses — the approximated or spindle face's fallback refuses unless the ball's extent clears the face box: a bigger box refuses a separated pair as CurvedBooleanUnsupported
    if !face_box.overlaps(ball_box) {
        return Some(true);
    }
    crate::separating::parted(
        (y, crate::separating::Item::Face(yf)),
        (y, crate::separating::Item::Ball { center, radius }),
        axes,
        pad,
        band,
    )
}

/// **Whether every face on `x`'s sphere `surface` is certified apart
/// from `y`'s face `y_row`**, whose carrier the sphere crosses or
/// touches: the section certificate's walk ([`walk_pairs`]) over those
/// pairs but `evidence`'s decided point touches (`point_touch`), with
/// the sweep's touches as its events. Each refusing pair's
/// face of `x` and its refusal, in arena order: empty when every pair
/// clears, and the first is the cause.
///
/// # Errors
///
/// [`walk_pairs`]'.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
fn sphere_faces_apart<T: Decide + Bounds + crate::props::AtRestPolicy>(
    (x_is, x, x_rows): (Operand, &Body<T>, &[FaceRow<'_, T>]),
    surface: SurfaceKey,
    (y, (at, y_row)): (&Body<T>, (usize, FaceRow<'_, T>)),
    evidence: &Evidence<'_>,
    band: Band,
    charts: &mut ChartCache,
    axes: &crate::separating::OperandAxes<T>,
) -> Result<Vec<(FaceKey, SectionRefusal)>, BooleanError> {
    mark_search(WALK_PAIRS);
    // The two faces in the operands' order, and their places, where their
    // boxes meet.
    let pairs = x_rows.iter().enumerate().filter(|(_, r)| r.key == surface);
    let pairs = pairs.filter(|(_, r)| r.bbox.overlaps(y_row.bbox));
    let pairs = pairs.map(|(i, &r)| match x_is {
        Operand::A => ([i, at], (r, y_row)),
        Operand::B => ([at, i], (y_row, r)),
    });
    let (events, touches) = (evidence.events, evidence.touches);
    let admit = |fa: &FaceRow<'_, T>, fb: &FaceRow<'_, T>| !touches.contains(&(fa.face, fb.face));
    let operands = match x_is {
        Operand::A => (x, y),
        Operand::B => (y, x),
    };
    let pairs = walk_pairs(
        operands,
        pairs,
        &super::section_table::SectionTable::default(),
        band,
        charts,
        admit,
        |fa, fb| events.contains(&(fa, fb)),
        |_| true,
        false,
        axes,
    )?;
    Ok(pairs
        .into_iter()
        .filter_map(|p| {
            let held = match x_is {
                Operand::A => p.a_face,
                Operand::B => p.b_face,
            };
            p.verdict.err().map(|refusal| (held, refusal))
        })
        .collect())
}

/// **The cut's meridian arc's frame**: about `w`, the meridian plane's
/// decided normal reversed, its seam the low end's
/// offset `from` the centre. The offset's raw part square to `w` is
/// decided a direction (`BooleanOpsRead::SphereCutArcSeam`), and the frame is
/// the one `w` and the seam state
/// ([`geom_core::RigidMotion::from_aim_and_reference`]), its stated-point
/// read at an enclosure scalar kept.
///
/// # Errors
///
/// The seam's refusal: the low end on the meridian's axis, or an offset
/// not a finite direction, or in the band.
fn meridian_arc<T: Decide>(
    center: Point3<T>,
    w: geom_core::UnitVec3<T>,
    from: Vec3<T>,
    band: Band,
) -> Result<geom::Frame<T>, geom_core::UnitVec3Error> {
    geom_core::RigidMotion::from_aim_and_reference(
        center,
        w,
        from,
        BooleanOpsRead::SphereCutArcSeam,
        band,
    )
    .map(|motion| geom::Frame::of_motion(&motion))
    .map_err(|refusal| refusal.error)
}

/// **The cut's arc on a spheroid's meridian**, from the low end to the
/// high, and its span from zero: the ellipse held at the low end, about
/// the meridian plane's normal `k` reversed, its first semi-axis toward
/// the lower pole and its second along `h`, the cut's half-plane. Both
/// ends lie on the closed half-meridian, so each one's part along `h` is
/// not negative and the turn between them is in `(0, π]`.
fn spheroid_meridian_arc<T: Real>(
    (center, axis): (Point3<T>, Vec3<T>),
    radii: geom::SpheroidRadii<T>,
    (k, h): (geom_core::UnitVec3<T>, Vec3<T>),
    [lo, hi]: [Point3<T>; 2],
) -> (geom::Curve3<T>, T) {
    let (polar, equatorial) = (radii.polar(), radii.equatorial());
    let phase = |p: Point3<T>| {
        let d = p - center;
        let (cos, sin) = (
            -axis.dot(d) / polar.get(),
            (h.dot(d) / equatorial.get()).abs(),
        );
        let norm = (cos.powi(2) + sin.powi(2)).sqrt();
        (cos / norm, sin / norm)
    };
    let ((c0, s0), (c1, s1)) = (phase(lo), phase(hi));
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    let span = (c0 * s1 - s0 * c1).abs().atan2(c0 * c1 + s0 * s1);
    let frame = geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
        lo,
        k.reversed(),
        -axis,
    ));
    let arc = geom::Ellipse::anchored_at(frame, (polar, equatorial), (c0, s0));
    (geom::Curve3::Ellipse(arc), span)
}

/// **The sphere cut's meridian plane** on its normal `k`, which the
/// cut decided a direction (`InteriorCutRead::Meridian`) and holds, and
/// `h` square to it: the frame they state about the held normal
/// ([`geom_core::RigidMotion::squared_about_stated`]), whose stated-point
/// read at an enclosure scalar a mint at the scalar would widen. The
/// decision is the cut's own, so nothing is decided again here.
fn meridian_plane<T: Real>(
    center: Point3<T>,
    k: geom_core::UnitVec3<T>,
    h: Vec3<T>,
) -> geom::Frame<T> {
    geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(center, k, h))
}

/// The half-meridian a cut-in runs along, on its face's sphere or spheroid.
struct CutHalf<T: Real> {
    center: Point3<T>,
    /// The chart's axis, a unit.
    axis: Vec3<T>,
    /// The unit across the axis toward the half-meridian.
    toward: Vec3<T>,
    /// The half-meridian as a curve on the sphere, a spheroid's image sphere:
    /// its plane and its half are both's.
    meridian: geom_brep::curve_pair::on_surface::SurfaceCurve<T>,
    /// The meridian's plane, which an arc is read across and its crossing
    /// stored on.
    plane: geom::Surface<T>,
}

impl<T: Decide> CutHalf<T> {
    /// A point of the half-meridian by its coordinates across and along
    /// the axis: `r·(cos φ, sin φ)` on a sphere, and
    /// `(a·cos φ, c·sin φ)` on a spheroid.
    fn latitude(&self, p: Point3<T>) -> (T, T) {
        let from = p - self.center;
        (self.toward.dot(from), self.axis.dot(from))
    }

    /// How far a point stands from the axis.
    fn off_axis(&self, p: Point3<T>) -> T {
        self.axis.cross(p - self.center).norm()
    }
}

/// Where a cut-in's half-meridian meets the boundary of its face.
struct Hit<T> {
    /// The hit's coordinates across and along the axis
    /// ([`CutHalf::latitude`]).
    s: (T, T),
    /// Whether the hit is at a pole of the chart
    /// (`BooleanOpsRead::SphereCutPole`).
    pole: bool,
    /// The vertex the hit is at; `None` inside an arc.
    vertex: Option<VertexKey>,
    /// Where the hit splits its arc; `None` at a vertex.
    split: Option<ArcSplit<T>>,
}

/// Where a hit inside an arc splits it.
#[derive(Clone, Copy)]
struct ArcSplit<T> {
    edge: EdgeKey,
    /// The arc's parameter there, as the body stores it.
    t: T,
    /// The hit's place among the crossings of this arc with the meridian's
    /// plane, ascending along it: it orders two hits on one arc and says
    /// nothing of hits on two.
    rank: usize,
}

/// **Where one boundary arc of a cut-in's face meets its half-meridian**
/// (`half`; `on` is the face's surface record): its crossings of the meridian's plane at a pole or on the
/// half-plane, each at the arc's vertex where the arc's end holds it and
/// where the arc is to be split otherwise. An arc whose region is clear of
/// the half-meridian ([`interior_cuts::clear_of_meridian`]) has none, and is
/// not read further.
///
/// # Errors
///
/// A reading in band, as the cut-in's; `refuse`d typed, an arc whose
/// crossings the table does not read or that lies in the meridian's plane
/// on the half.
fn arc_hits<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    on: SurfaceKey,
    (hd, ed): (&crate::entity::HalfEdge, crate::live::EdgeView<'_, T>),
    half: &CutHalf<T>,
    refuse: &impl Fn(&'static str) -> BooleanError,
    band: Band,
) -> Result<Vec<Hit<T>>, BooleanError> {
    let corrupt = |what| BooleanError::ClassificationInvariant { what };
    let sign_as =
        |name: BooleanOpsRead, m: Margin<T>| decide(name, m, band).map_err(BooleanError::from);
    let edge = ed.key();
    let Some(curve) = ed.certified() else {
        return Err(corrupt("cut-in: a boundary edge has no carrier"));
    };
    let (t0, t1) = curve.params();
    let carrier = curve.carrier();
    // The region says so of an arc that runs beside the meridian's plane on
    // its far half, where the crossing reading may leave a touch. A plane
    // section of the face's surface is read by its closed form alone.
    if carrier.conic().is_none()
        && crate::cover::edge_cover_linked(body, ed).is_ok_and(|cover| {
            let (_, k) = half.meridian.plane();
            interior_cuts::clear_of_meridian(&cover, (half.center, half.toward, k), band)
                == Ok(true)
        })
    {
        return Ok(Vec::new());
    }
    let uncertified = || {
        refuse(
            "a boundary arc of the face meets the cut's meridian plane where \
             its roots are not certified",
        )
    };
    // The canonical reading of a co-surface pair is
    // `OnSurface::meet`. The cut-in reads the edge across the
    // meridian's plane by `across`, which the direction table
    // reads the same way, and decides the section itself,
    // because a root at a pole lies on every half-meridian:
    // the pole is read before the section, where `meet`
    // decides the section first.
    let roots = match geom_brep::curve_pair::on_surface::OnSurface::edge(on, carrier, (t0, t1))
        .across(&half.meridian, band)
    {
        Ok(geom_brep::curve_pair::on_surface::CoSurface::Roots(roots)) => roots,
        // An arc lying in the meridian's plane on the far
        // half-plane, a seam of the chart the cut is on (a
        // full revolve's wrap edge runs there pole to pole),
        // meets the half-meridian at most at a pole it ends
        // at. Its middle and both its ends read off the half
        // say so: an arc of the plane reaching the half
        // between its ends holds the whole half, middle and
        // all.
        Ok(geom_brep::curve_pair::on_surface::CoSurface::InPlane) => {
            let end = proven(&body.half_edges, hd.next, EntityId::HalfEdge).start;
            let mut poles = Vec::new();
            for v in [hd.start, end] {
                let q = body.resolve_vertex_point(v, crate::live::Proven);
                if sign_as(BooleanOpsRead::SphereCutPole, Margin::of(half.off_axis(q)))?
                    == Sign::Zero
                {
                    poles.push((v, q));
                } else if half
                    .meridian
                    .section_of(q, None, InteriorCutRead::Half, band)
                    .map_err(|diag| AskedReading::of_cut_in_half(diag).raise())?
                    != Sign::Negative
                {
                    return Err(uncertified());
                }
            }
            if half
                .meridian
                .section_of(carrier.mid_point(t0, t1), None, InteriorCutRead::Half, band)
                .map_err(|diag| AskedReading::of_cut_in_half(diag).raise())?
                != Sign::Negative
            {
                return Err(uncertified());
            }
            return Ok(poles
                .into_iter()
                .map(|(v, q)| Hit {
                    s: half.latitude(q),
                    pole: true,
                    vertex: Some(v),
                    split: None,
                })
                .collect());
        }
        Ok(geom_brep::curve_pair::on_surface::CoSurface::Touch(_)) => {
            return Err(uncertified());
        }
        // A stretch of the arc read in band: the cut-in's own
        // question, on its margin where it has one.
        Err(geom_brep::curve_pair::on_surface::AcrossRefusal::Windows(refusal)) => {
            if refusal.windows.iter().any(|w| w.why.fault().is_some()) {
                return Err(corrupt(
                    "cut-in: the crossing reading of a boundary arc against the \
                         cut's meridian plane is a kernel fault",
                ));
            }
            return Err(refusal
                .windows
                .iter()
                .find_map(|w| AskedReading::of_cut_in_crossing(&w.why))
                .map_or_else(uncertified, AskedReading::raise));
        }
        // The table reads every edge across a meridian's plane
        // but a spiric, which lies on no sphere and no spheroid.
        Err(
            geom_brep::curve_pair::on_surface::AcrossRefusal::NoPlane
            | geom_brep::curve_pair::on_surface::AcrossRefusal::AgainstTheTable,
        ) => {
            return Err(refuse(
                "a boundary edge of the face is of a kind that lies on no sphere and \
                     no spheroid",
            ));
        }
        // Every piece inherits the cut face's record (the
        // `mef` below): a piece on another is a fault here.
        Err(geom_brep::curve_pair::on_surface::AcrossRefusal::OffRecord { edge, curve }) => {
            unreachable!(
                "cut-in: a piece of the face on another record than the \
                     face's: the piece's {edge:?}, the face's {curve:?}"
            )
        }
    };
    let mut hits = Vec::new();
    let span = geom_brep::curve_pair::Span::new(carrier, (t0, t1));
    for (rank, meeting) in roots.into_iter().enumerate() {
        // The hit as the cut splits the arc there: a root through
        // the storing door, and an end's meeting at that end.
        let end = meeting.on_span.end();
        let hit = match end {
            Some(end) => geom_brep::curve_face::Stored::at_end(&span, end),
            None => meeting
                .place
                .stored(&span, &half.plane, band)
                .map_err(|why| {
                    if let Some(what) = why.fault() {
                        return corrupt(what);
                    }
                    AskedReading::of_cut_in_store(&why)
                        .map_or_else(uncertified, AskedReading::raise)
                })?,
        };
        let (t, p, candidates) = hit.into_parts();
        // How far along the arc the crossing may stand from `p`, which
        // guards a crossing that may stand on either side of a pole. No
        // body is known to reach the difference. Its reach is as long as it
        // stands from the pole only where the arc passes the pole within
        // the band, or grazes the meridian's plane there. The first is
        // refused where the arc is made, the pole being a vertex of the
        // face, and the second is no root of `across`.
        //
        // The hit's height, against the section and against another hit, is
        // read at `p`. The section crosses no arc. Two arcs meet at a
        // shared vertex alone, and there both hits are the vertex. So the
        // crossing is on the side of each that `p` is.
        let reach = match candidates {
            geom_brep::curve_face::Candidates::Model => None,
            geom_brep::curve_face::Candidates::Within(bound) => bound.along(),
        };
        let at_pole = geom_core::solved::decide_lengthened(
            BooleanOpsRead::SphereCutPole,
            Margin::of(half.off_axis(p)),
            reach,
            band,
        )?
        .sign
            == Sign::Zero;
        // A crossing on the far half is no hit. A loop is placed by height
        // alone, and one there may stand within its heights. Against a
        // circle a far crossing is never the nearest: a pole in the face is
        // a vertex of it, and comes before the far half.
        // question-mark: not-a-search — every crossing of the arc is a hit or
        // none by its own reading, and the nearest is picked over them all.
        if !at_pole
            && half
                .meridian
                .section_of(p, reach, InteriorCutRead::Half, band)
                .map_err(|diag| AskedReading::of_cut_in_half(diag).raise())?
                != Sign::Positive
        {
            continue;
        }
        let vertex = if end.is_some() {
            let start = hd.start;
            let end = proven(&body.half_edges, hd.next, EntityId::HalfEdge).start;
            let at = |v| {
                let q = body.resolve_vertex_point(v, crate::live::Proven);
                sign_as(BooleanOpsRead::SphereCutVertex, Margin::of((q - p).norm()))
            };
            match (at(start)?, at(end)?) {
                (Sign::Zero, _) => Some(start),
                (_, Sign::Zero) => Some(end),
                _ => {
                    return Err(refuse(
                        "the cut's meridian meets a boundary arc at its end, off \
                         its vertices",
                    ));
                }
            }
        } else {
            None
        };
        hits.push(Hit {
            s: half.latitude(p),
            pole: at_pole,
            vertex,
            split: vertex.is_none().then_some(ArcSplit { edge, t, rank }),
        });
    }
    Ok(hits)
}

/// Applies the scan's cut-ins ([`SphereCutIn`]): each face is cut along
/// the meridian half-plane of its sphere's chart that holds the section
/// circle's centre direction.
///
/// The circle meets that half-plane in two points (latitudes `s₁ < s₂`,
/// as sines). Every boundary arc of the face is read across the meridian's
/// plane by the curve × face table
/// ([`geom_brep::curve_pair::on_surface::OnSurface::across`]); its
/// crossings on the half-plane (or at a pole) are the face's boundary
/// hits, each at the parameter a body stores it at
/// ([`geom_brep::curve_face::Place::stored`], [`arc_hits`]). The cut runs
/// from the highest hit below `s₁` to the lowest above `s₂`, so nothing of
/// the boundary lies between and the arc is inside the face. A hit at an
/// arc's end is that vertex; one inside an arc splits it there. A hit
/// between `s₁` and `s₂` (a hole inside the circle), no hit on a side, an
/// arc whose crossings the table does not read, or ends on different loops
/// of the face refuses typed.
///
/// A marched loop names no crossings ([`CutSection::Loop`]): its tube
/// is read instead. Every piece lies in the half-plane, a piece lies
/// wholly on each side of the meridian's plane, so the loop crosses the
/// half-meridian, and each hit off the axis is placed below or above
/// every piece; a hit at a pole, the half-meridian's end, is placed by its
/// own height, past every crossing.
/// Anything else refuses typed, as does a loop on a face a cut divided.
///
/// A face an earlier cut split is read piece by piece: the later cut
/// runs on the piece holding both its circle's crossings
/// ([`crate::sphere_region`]), and a circle whose crossings lie on an
/// earlier cut's meridian takes no cut of its own, the crossing layer
/// meeting it there as it meets a seam.
///
/// Each cut's two pieces keep the face's holes, each in the piece it lies in,
/// and a cut from a hole to itself, about the circle, makes the piece it walls
/// off the new face ([`crate::chord_join::ChordJoiner::home_after_cut`]). A
/// hole read on neither side refuses typed, and one read in band escalates.
///
/// **Where the section's own meridian does not take the cut, others do**: a
/// hole may stand in its way that a meridian beside it passes. They are tried in
/// one fixed order (`interior_cuts::meridian_turns`) and the first that takes
/// it is the cut. The closing deletes the cut again, so the result has the same
/// faces and edges whichever it is. What is left of it is where the circle's one
/// conventional vertex stands, if no other edge ends on the circle: at a crossing
/// of the cut. Where none takes it, the refusal is the own meridian's.
///
/// Returns what the cuts made in each operand, A's then B's.
fn apply_cut_ins<T: Decide + crate::props::AtRestPolicy>(
    a: &mut Body<T>,
    b: &mut Body<T>,
    cut_ins: &[SphereCutIn<T>],
    band: Band,
    tol: Tol,
) -> Result<CutsPerOperand, BooleanError> {
    use geom_core::ladder::{Answering, Rung, climb};
    let corrupt = |what| BooleanError::ClassificationInvariant { what };
    // The faces each scanned face has been cut into so far, beside its
    // own key: `(operand, scanned face, piece)`.
    let mut pieces: Vec<(Operand, FaceKey, FaceKey)> = Vec::new();
    let mut made: CutsPerOperand = Default::default();
    for (side, body) in made.iter_mut().zip([&*a, &*b]) {
        side.inputs = body.edges().map(|(e, _)| e).collect();
    }
    for cut in cut_ins {
        let body = match cut.operand {
            Operand::A => &mut *a,
            Operand::B => &mut *b,
        };
        let whole = body.clone();
        let mut own = None;
        let so_far = &pieces[..];
        // The first meridian that takes the cut, in the fixed order of the
        // turns: one that decidedly does not hands on to the next, and one
        // read in band ahead of the answer refuses, so which one is taken does
        // not turn on the band.
        let taken = climb(
            Answering::First,
            0..=interior_cuts::turns_left(cut),
            |tried| {
                let meridian = match tried.checked_sub(1) {
                    None => cut.meridian,
                    Some(at) => {
                        body.clone_from(&whole);
                        match interior_cuts::turned_meridian(cut, at, body, band) {
                            Ok(Some(turned)) => Some(turned),
                            Ok(None) => return Rung::Passes,
                            Err(why) => return Rung::InBand(BooleanError::from(why)),
                        }
                    }
                };
                match cut_in_made(cut_in_along(body, cut, meridian, so_far, band, tol)) {
                    Ok(Ok(made)) => Rung::Answers(Ok(made)),
                    Ok(Err(refused)) => {
                        own.get_or_insert(refused);
                        Rung::Passes
                    }
                    Err(e @ BooleanError::Escalated(_)) => Rung::InBand(e),
                    Err(e) => Rung::Aborts(Err(e)),
                }
            },
        )
        .into_reading()?
        .transpose()?;
        // Where no meridian takes it, the refusal is the cut's own meridian's.
        let Some(taken) = taken else {
            return Err(own.unwrap_or_else(|| corrupt("cut-in: a cut with no meridian to try")));
        };
        let Some(one) = taken else {
            continue;
        };
        pieces.push((cut.operand, cut.face, one.piece));
        let side = &mut made[cut.operand.index()];
        side.divisions.push((one.piece, one.face));
        side.edges.push(one.edge);
        side.arc_splits.extend(one.arc_splits);
        side.surfaces.push(one.surface);
    }
    Ok(made)
}

/// One cut [`cut_in_along`] made.
struct OneCut {
    /// The face it divided.
    face: FaceKey,
    /// The piece it made of it.
    piece: FaceKey,
    /// Its meridian's edge.
    edge: EdgeKey,
    /// The arcs its ends split ([`ChartCuts::arc_splits`]).
    arc_splits: Vec<(VertexKey, EdgeKey, EdgeKey)>,
    /// The record of the face's surface, a sphere or a spheroid.
    surface: SurfaceKey,
}

/// **One cut-in along one meridian** ([`apply_cut_ins`]): the plane on the
/// normal `along`, or the section's own for `None`, on `body`, whose face was
/// cut into `pieces` so far. `None` where the section crosses an earlier cut of
/// the face and takes none of its own. Where it refuses, `body` may hold a split
/// of an arc that the cut would have ended on.
fn cut_in_along<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    cut: &SphereCutIn<T>,
    along: Option<Vec3<T>>,
    pieces: &[(Operand, FaceKey, FaceKey)],
    band: Band,
    tol: Tol,
) -> Result<Option<OneCut>, BooleanError> {
    let corrupt = |what| BooleanError::ClassificationInvariant { what };
    let refuse_at = |face, what| BooleanError::FallbackExtentUnsupported {
        operand: cut.operand,
        face,
        what,
    };
    let sign_as =
        |name: BooleanOpsRead, m: Margin<T>| decide(name, m, band).map_err(BooleanError::from);
    let face = body.proven_face(cut.face);
    let surface = face.record().surface;
    // A spheroid's meridian planes and half-planes are its image
    // sphere's, so the meridian is charted on that sphere and the
    // face's own edges are read against it.
    let (axis, record, onto, r) = match face.expect_described() {
        on @ geom::Surface::Sphere { frame, .. } => (
            frame.axis(),
            geom_brep::curve_pair::on_surface::Charted::record(surface, on),
            None,
            cut.radius.get(),
        ),
        &geom::Surface::Spheroid { frame, radii } => {
            let onto = geom::ToSphere::of(frame, radii);
            (
                frame.axis(),
                geom_brep::curve_pair::on_surface::Charted::held(surface, onto.sphere()),
                Some((onto, radii)),
                radii.equatorial_radius().max(radii.polar_radius()),
            )
        }
        _ => return Err(corrupt("cut-in: the face is on no sphere and no spheroid")),
    };
    let axis = axis.normalize();
    let read = |name: InteriorCutRead, m: T| decide(name, Margin::of(m), band);
    // A loop's tube along a direction from the centre.
    let tube_along = |tube: &[_], along: Vec3<T>| {
        interior_cuts::tube_along(tube, (cut.center, along))
            .ok_or_else(|| corrupt("cut-in: a marched loop at a scalar with no march"))
    };
    // The meridian plane through the circle's centre direction, or
    // through a point of it where the circle is a rim of the chart
    // ([`interior_cuts::circle_meridian`]); the one the crossings path
    // chose clear of the face's sections, where it chose one.
    let k = match (along, &cut.section) {
        (Some(chosen), _) => chosen,
        (
            None,
            CutSection::Circle {
                foot, rho, u_ref, ..
            },
        ) => interior_cuts::circle_meridian((cut.center, axis), (*foot, *rho, *u_ref), read)?
            .ok_or_else(|| {
                refuse_at(
                    cut.face,
                    "the section circle has no meridian of the face's chart",
                )
            })?,
        (None, CutSection::Loop { toward: d, .. }) => {
            let k = axis.cross(*d);
            if decide(InteriorCutRead::Meridian, Margin::of(k.norm()), band)? == Sign::Zero {
                return Err(refuse_at(
                    cut.face,
                    "the section loop has no meridian of the face's chart",
                ));
            }
            k
        }
    };
    // The meridian normal's direction: the arc's
    // and the plane's frames are stated about it.
    let k_dir = geom_core::UnitVec3::along(k);
    let k = k_dir.get();
    let h = k.cross(axis);
    // The cut's half-meridian, a curve on the face's sphere: its chart
    // framed on `h`, its meridian at azimuth `0`. A boundary arc lies
    // on the same sphere, so it meets the meridian where it crosses
    // the meridian's plane on the half-plane `h`
    // ([`geom_brep::curve_pair::on_surface`]).
    let meridian = match geom_brep::curve_pair::on_surface::SurfaceCurve::meridian(
        &record.turned(h),
        geom_core::Point2::new(T::zero(), T::zero()),
        true,
    ) {
        Ok(meridian) => meridian,
        // A sphere has meridians; one whose seam the band leaves open
        // (a radius in band of zero, at the interval scalar) escalates,
        // and one decided a point refuses, typed.
        Err(why @ geom_brep::curve_pair::on_surface::FamilyRefusal::Escalated { .. }) => {
            return Err(AskedReading::held(AskedReading::of_cut_in_seam(&why)));
        }
        Err(geom_brep::curve_pair::on_surface::FamilyRefusal::PointCircle { .. }) => {
            return Err(refuse_at(cut.face, "the cut's meridian is a point"));
        }
        Err(geom_brep::curve_pair::on_surface::FamilyRefusal::NoFrame { .. }) => {
            return Err(refuse_at(cut.face, "the cut's meridian has no plane"));
        }
        // The meridian's radius is the sphere's witness, a size.
        Err(geom_brep::curve_pair::on_surface::FamilyRefusal::Size { .. }) => {
            return Err(corrupt("cut-in: the meridian's radius is no size"));
        }
        Err(geom_brep::curve_pair::on_surface::FamilyRefusal::NoSuchFamily(refused)) => {
            unreachable!("a sphere has meridians: {refused:?}")
        }
    };
    let half = CutHalf {
        center: cut.center,
        axis,
        toward: h,
        plane: meridian.plane_surface(),
        meridian,
    };
    // The circle's two crossings, both on the half-plane `h`. A loop
    // names none: where every piece of its tube lies in the half-plane
    // and a piece lies wholly on each side of the meridian's plane, it
    // crosses the half-meridian, and only between its tube's heights.
    let crossings = match &cut.section {
        CutSection::Circle {
            foot, rho, normal, ..
        } => {
            // Through the foot where the cut runs in the section's own
            // meridian, which no crossings-path choice moved.
            match interior_cuts::meridian_chord(
                (cut.center, axis),
                (*foot, *rho, *normal),
                k,
                along.is_none(),
                read,
            )? {
                // The section is read on the image, and what it
                // names on the face.
                Ok(crossings) => Some(match onto {
                    Some((onto, _)) => crossings.map(|p| onto.point_back(p)),
                    None => crossings,
                }),
                Err(miss) => {
                    return Err(refuse_at(
                        cut.face,
                        match miss {
                            interior_cuts::ChordMiss::InItsPlane => {
                                "the section circle lies in its own meridian plane"
                            }
                            interior_cuts::ChordMiss::NotTwice => {
                                "the cut's meridian plane is not read crossing the section \
                                 circle twice"
                            }
                            interior_cuts::ChordMiss::OffHalf => {
                                "the section circle holds a pole of the face's chart"
                            }
                        },
                    ));
                }
            }
        }
        CutSection::Loop { tube, .. } => {
            match interior_cuts::read_loop_tube::<T>(
                &tube_along(tube, h)?,
                &tube_along(tube, k)?,
                band,
            )? {
                Ok(()) => {}
                Err(interior_cuts::LoopTubeRefusal::OffHalf) => {
                    return Err(refuse_at(
                        cut.face,
                        "the section loop is not read inside one half of a meridian \
                         plane of the face's chart",
                    ));
                }
                Err(interior_cuts::LoopTubeRefusal::NoCrossing) => {
                    return Err(refuse_at(
                        cut.face,
                        "the section loop is not read crossing the meridian the face \
                         would be cut along",
                    ));
                }
            }
            None
        }
    };
    // The piece of the scanned face that holds the circle: the face
    // itself until a cut splits it, then the piece both crossings
    // lie inside. Both on one piece's boundary is the circle across
    // an earlier cut's meridian, which the re-entered crossing layer
    // meets as it meets a seam: no cut of its own.
    let face = {
        let candidates: Vec<FaceKey> = core::iter::once(cut.face)
            .chain(
                pieces
                    .iter()
                    .filter(|&&(o, f, _)| o == cut.operand && f == cut.face)
                    .map(|&(_, _, piece)| piece),
            )
            .collect();
        if let [only] = candidates[..] {
            only
        } else {
            // A loop names no crossing to place it on one piece by.
            let Some([lo, hi]) = crossings else {
                return Err(refuse_at(
                    cut.face,
                    "a marched section loop on a face that a cut divided, whose piece \
                     is not read",
                ));
            };
            let mut holder = None;
            let mut across_a_cut = false;
            for &piece in &candidates {
                let unread = || {
                    refuse_at(
                        piece,
                        "a piece of the cut face cannot be read against the section \
                         circle's crossings",
                    )
                };
                let read = |e: crate::solid_contain::PointInSolidError| {
                    AskedReading::of_cut_in_piece(&e).map_or_else(unread, AskedReading::raise)
                };
                let region = crate::solid_contain::globe_region(body, piece)
                    .map_err(read)?
                    .ok_or_else(unread)?;
                // The region's own refusal: in band of an arc, or no
                // ray of its walk settled, or an arc that bounds
                // nothing — each a piece not read against the circle.
                let read_region = |e: crate::region::RegionRefusal| {
                    AskedReading::of_cut_in_region(&e).map_or_else(unread, AskedReading::raise)
                };
                match (
                    region.contains(lo, band).map_err(read_region)?,
                    region.contains(hi, band).map_err(read_region)?,
                ) {
                    (Some(true), Some(true)) if holder.is_none() => holder = Some(piece),
                    (Some(false), Some(false)) => {}
                    (None, None) => across_a_cut = true,
                    _ => return Err(unread()),
                }
            }
            match holder {
                Some(piece) if !across_a_cut => piece,
                None if across_a_cut => return Ok(None),
                _ => {
                    return Err(corrupt(
                        "cut-in: the section circle lies in no one piece of its face",
                    ));
                }
            }
        }
    };
    let refuse = |what| refuse_at(face, what);
    let view = body.proven_face(face);
    // `x` lies above `y` by `r·sin(φx − φy)`, a length linear in the
    // arc between them (both lie on the closed half-meridian, so the
    // angle between them is short of π). On a spheroid `r` is the
    // greater radius, and the length the lesser's times that sine, no
    // more than the two are apart.
    let above = |x: (T, T), y: (T, T)| {
        sign_as(
            BooleanOpsRead::SphereCutOrder,
            Margin::of((x.1 * y.0 - x.0 * y.1) / r),
        )
    };
    // What a boundary hit is placed against: the circle's two
    // crossings, low first, or the heights of the loop's tube.
    enum Against<T: Real> {
        Circle([(T, T); 2]),
        Tube(Vec<(f64, f64)>),
    }
    let bounds = match crossings {
        Some(crossings) => {
            let mut circle = crossings.map(|p| half.latitude(p));
            if above(circle[0], circle[1])? == Sign::Positive {
                circle.swap(0, 1);
            }
            Against::Circle(circle)
        }
        None => {
            let CutSection::Loop { tube, .. } = &cut.section else {
                return Err(corrupt("cut-in: a circle with no crossings"));
            };
            Against::Tube(tube_along(tube, axis)?)
        }
    };
    // A boundary hit's place against the section: `Negative` below
    // it, `Positive` above it, `Zero` between. Along the half-meridian
    // height orders latitude, and a loop's heights lie within its
    // tube's.
    let place = |s: (T, T), pole: bool| -> Result<Sign, BooleanError> {
        match &bounds {
            Against::Circle([s1, s2]) => Ok(match (above(s, *s1)?, above(s, *s2)?) {
                (Sign::Negative, _) => Sign::Negative,
                (_, Sign::Positive) => Sign::Positive,
                _ => Sign::Zero,
            }),
            Against::Tube(heights) => {
                // A hit at a pole (read so where it is made,
                // `BooleanOpsRead::SphereCutPole`) is an end of the
                // half-meridian. The tube lies decidedly in the open
                // half-plane `h` (`interior_cuts::read_loop_tube`'s
                // half, read above), so the loop meets the meridian
                // off the axis, between the poles: a pole is past every
                // crossing, by its own height. The tube's heights are
                // not read for it, since a piece's box near the pole
                // can reach past the sphere's own height.
                if pole {
                    sign_as(BooleanOpsRead::SphereCutHitPole, Margin::of(s.1))
                } else {
                    interior_cuts::height_against_tube(heights, s.1, band)
                        .map_err(BooleanError::from)
                }
            }
        }
    };
    // The face's boundary hits on the half-meridian.
    let mut hits: Vec<Hit<T>> = Vec::new();
    let on = view.record().surface;
    // A point loop on the meridian would be a hit no arc reads.
    let point = || refuse("the face carries a loop with no extent");
    let area = view.area_loops().map_err(|_| point())?;
    if !area.point_rings().is_empty() {
        return Err(point());
    }
    for (lp, _) in area.cycles() {
        for crate::live::EdgeMember {
            half: hd, edge: ed, ..
        } in lp.cycle_loop().edges()
        {
            hits.extend(arc_hits(body, on, (hd, ed), &half, &refuse, band)?);
        }
    }
    // Two hits naming one vertex are one point of the boundary: each
    // arc meeting the meridian there ends at that vertex, decided
    // `Zero` from it, so the first stands for the others (and a tie
    // between them is no tie of the order).
    let mut at_vertex = BTreeSet::new();
    hits.retain(|h| h.vertex.is_none_or(|v| at_vertex.insert(v)));
    let (mut belows, mut overs): (Vec<usize>, Vec<usize>) = (Vec::new(), Vec::new());
    for (k, hit) in hits.iter().enumerate() {
        match place(hit.s, hit.pole)? {
            Sign::Negative => belows.push(k),
            Sign::Positive => overs.push(k),
            Sign::Zero => {
                return Err(refuse(
                    "the face's boundary meets the cut's meridian inside the section",
                ));
            }
        }
    }
    // The boundary hit nearest the section circle on each side, through
    // the decided argmin, free of nothing: two hits at one latitude
    // (one point the face's boundary passes twice) are no nearer either
    // way, and neither is chosen in their order.
    let order = |x: &Hit<T>, y: &Hit<T>| {
        decide(
            BooleanOpsRead::SphereCutOrder,
            Margin::of((x.s.1 * y.s.0 - x.s.0 * y.s.1) / r),
            band,
        )
        .map_err(|why| {
            geom_core::ladder::Undecided::of(why.erased())
                .map(|_| Box::new(BooleanError::from(why)))
        })
    };
    let next_hit = |set: Vec<usize>, below: bool| {
        let cmp = |&a: &usize, &b: &usize| {
            if below {
                order(&hits[b], &hits[a])
            } else {
                order(&hits[a], &hits[b])
            }
        };
        geom_core::ladder::argmin_decided(set, cmp, geom_core::ladder::FreeOf::Nothing).map_err(
            |unpicked| {
                *unpicked.refusal(
                    || {
                        Box::new(refuse(
                            "the cut's meridian meets the face's boundary at two \
                             points of one latitude, so which one the cut runs to is not \
                             determined",
                        ))
                    },
                    // One latitude against another along the
                    // half-meridian, which ranks in no cycle.
                    || unreachable!("cut-in: the boundary hits' latitudes rank in no cycle"),
                )
            },
        )
    };
    let (below, over) = (
        next_hit(belows, true)?.map(|k| &hits[k]),
        next_hit(overs, false)?.map(|k| &hits[k]),
    );
    let (Some(below), Some(over)) = (below, over) else {
        return Err(refuse(
            "the cut's meridian leaves the face through no boundary",
        ));
    };
    let (below_split, below_vertex) = (below.split, below.vertex);
    let (over_split, over_vertex) = (over.split, over.vertex);
    let mut arc_splits = Vec::new();
    let mut end = |split: Option<ArcSplit<T>>, vertex: Option<VertexKey>| match (split, vertex) {
        (_, Some(v)) => Ok(v),
        (Some(ArcSplit { edge, t, .. }), None) => {
            let created = body.split_edge(edge, t, tol)?;
            arc_splits.push((created.vertex, created.new_edge, edge));
            Ok(created.vertex)
        }
        (None, None) => Err(corrupt(
            "cut-in: a boundary hit with neither vertex nor arc",
        )),
    };
    // Two ends on one arc: the split keeps the arc's key on its
    // first child, so the end farther along the arc is
    // split first and the nearer one still lies on the key.
    let below_first = match (below_split, over_split) {
        (Some(lo), Some(hi)) if lo.edge == hi.edge => lo.rank > hi.rank,
        _ => true,
    };
    let (v_lo, v_hi) = if below_first {
        let v_lo = end(below_split, below_vertex)?;
        (v_lo, end(over_split, over_vertex)?)
    } else {
        let v_hi = end(over_split, over_vertex)?;
        (end(below_split, below_vertex)?, v_hi)
    };
    // The two ends' half-edges in the face's one loop.
    let view = body.proven_face(face);
    let mut ends = [None, None];
    for (lp, _) in view.cycle_loops() {
        let lk = lp.key();
        for crate::live::EdgeMember { he, half, .. } in lp.edges() {
            let start = half.start;
            for (slot, v) in ends.iter_mut().zip([v_lo, v_hi]) {
                if start == v {
                    if slot.is_some() {
                        return Err(refuse("the cut's end vertex recurs on the face's loops"));
                    }
                    *slot = Some((lk, he));
                }
            }
        }
    }
    let [Some((l_lo, he_lo)), Some((l_hi, he_hi))] = ends else {
        return Err(corrupt("cut-in: a cut end is not on the face's loops"));
    };
    if l_lo != l_hi {
        return Err(refuse("the cut's meridian joins two loops of the face"));
    }
    let p_lo = body.resolve_vertex_point(v_lo, crate::live::Proven);
    let p_hi = body.resolve_vertex_point(v_hi, crate::live::Proven);
    let (carrier, span) = match onto {
        Some((_, radii)) => {
            spheroid_meridian_arc((cut.center, axis), radii, (k_dir, h), [p_lo, p_hi])
        }
        None => {
            let u_arc = (p_lo - cut.center) / r;
            let w = -k;
            let to_hi = (p_hi - cut.center) / r;
            // Both ends lie on the closed half-meridian `h`, the low one
            // below, so the turn about `w` from one to the other is in
            // `(0, π]`: the cross term's sign is known, and where both ends
            // are poles it is a rounded zero of either sign.
            // atan2: turn — the angle between two directions, atan2(cross, dot)
            let span = w.dot(u_arc.cross(to_hi)).abs().atan2(u_arc.dot(to_hi));
            let circle = geom::Curve3::Circle(geom::Circle::new(
                meridian_arc(cut.center, k_dir.reversed(), p_lo - cut.center, band).map_err(
                    |refusal| {
                        AskedReading::of_cut_in_arc(&refusal).map_or_else(
                            || {
                                refuse(
                                    "the cut's low end stands on its meridian's axis: its arc has \
                             no seam",
                                )
                            },
                            AskedReading::raise,
                        )
                    },
                )?,
                cut.radius,
            ));
            (circle, span)
        }
    };
    let plane = body.add_plane(geom::Surface::Plane {
        frame: meridian_plane(cut.center, k_dir, h),
    });
    let created = body.mef(
        crate::euler::MefSite::Chords {
            he1: he_lo,
            he2: he_hi,
        },
        geom_brep::EdgeCurveSpec {
            description: geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(surface, plane),
                selector: geom_brep::CurveSelector::Witness(carrier.mid_point(T::zero(), span)),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: T::zero(),
            param_end: span,
        },
        crate::euler::FaceSurface::Inherit,
        tol,
    )?;
    // Each ring goes to the piece that holds it, read off the new piece's
    // boundary: the meridian met none of them between its ends.
    let made_face = (created.face, created.edge);
    let piece = crate::chord_join::ChordJoiner::home_after_cut(body, face, made_face, band, tol)
        .map_err(|unplaced| {
            use crate::chord_join::JoinError;
            let unread = || match &unplaced {
                JoinError::RingHomingAmbiguous { .. } | JoinError::DegeneratePath { .. } => {
                    refuse("a hole of the face is read on neither side of the cut")
                }
                JoinError::SectionInvariant { what, .. } => corrupt(what),
                _ => corrupt("cut-in: a face's holes do not go to the cut's pieces"),
            };
            AskedReading::of_cut_in_hole(&unplaced).map_or_else(unread, AskedReading::raise)
        })?;
    Ok(Some(OneCut {
        face,
        piece,
        edge: created.edge,
        arc_splits,
        surface,
    }))
}

/// **The re-entry's rows read through the cut-ins** ([`spell`]): each row
/// whose cells the cuts made is spelled in the op's inputs' cells, one
/// row for one, so the records cite the rows they cited.
///
/// # Errors
///
/// As [`spell`].
fn respell_through_cuts(
    rows: &mut [crate::Coincidence],
    cuts: &CutsPerOperand,
) -> Result<(), BooleanError> {
    let read = |(input, cell): End| ((input, cuts[input.index()].input_cell(cell)), None);
    let end = |cell| match cell {
        crate::RowCell::Input { input, cell } => Some((input, cell)),
        crate::RowCell::Tool => None,
    };
    for row in rows {
        let [Some(x), Some(y)] = row.cells.map(end) else {
            continue;
        };
        let through = row
            .more
            .into_iter()
            .flatten()
            .map(|cell| {
                end(cell).ok_or(BooleanError::JoinDesync {
                    what: "a meeting's further cell is no cell of the op's input",
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        (row.cells, row.more, row.relation) = spell([x, y], &through, row.relation, read)?;
    }
    Ok(())
}

/// What [`apply_cut_ins`] made in each operand, A's then B's.
pub(super) type CutsPerOperand = [ChartCuts; 2];

/// What [`apply_cut_ins`] made in one operand.
#[derive(Default)]
pub(super) struct ChartCuts {
    /// `(new face, divided-from face)`, in mint order.
    divisions: Vec<(FaceKey, FaceKey)>,
    /// The meridian edge each cut minted, beside its division.
    edges: Vec<EdgeKey>,
    /// `(new vertex, new edge, split edge)` for each arc a cut's end
    /// split, in mint order.
    arc_splits: Vec<(VertexKey, EdgeKey, EdgeKey)>,
    /// The operand's edges before any cut: an author's, which the closing
    /// leaves ([`super::slit::CutRoots::authored`]).
    inputs: Vec<EdgeKey>,
    /// The surface of each face a cut divided.
    surfaces: Vec<SurfaceKey>,
}

impl ChartCuts {
    /// The input cell `cell` of the cut operand lies in: a division's
    /// face is the face it was cut from, a meridian the face it runs
    /// in, and an arc split's vertex or second piece the arc it split.
    fn input_cell(&self, mut cell: Cell) -> Cell {
        // One step at a time to a fixed point, so a cell a later cut
        // made of an earlier cut's (an arc split of a meridian) reads
        // through both.
        loop {
            let next = match cell {
                Cell::Face(f) => self
                    .divisions
                    .iter()
                    .find(|&&(new, _)| new == f)
                    .map(|&(_, from)| Cell::Face(from)),
                Cell::Edge(e) => self
                    .edges
                    .iter()
                    .position(|&m| m == e)
                    .map(|i| Cell::Face(self.divisions[i].1))
                    .or_else(|| {
                        self.arc_splits
                            .iter()
                            .find(|&&(_, new, _)| new == e)
                            .map(|&(_, _, split)| Cell::Edge(split))
                    }),
                Cell::Vertex(v) => self
                    .arc_splits
                    .iter()
                    .find(|&&(w, _, _)| w == v)
                    .map(|&(_, _, split)| Cell::Edge(split)),
            };
            match next {
                Some(next) => cell = next,
                None => return cell,
            }
        }
    }
}

/// Per-shell classification of one operand's clone against the other
/// pristine operand (containment fallback), by the uncut-shell witness
/// ([`super::shell_witness`]).
///
/// **The witness is not the certificate** (M5 S13). A curved boundary
/// can leave the other solid strictly between a shell's witnesses (the
/// S12 finding), so for the sphere class the answer is only sound
/// because [`sphere_extent_scan`] ran first and certified every
/// sphere-involved boundary pair disjoint (or cut in / refused): a
/// connected shell whose surface avoids the other boundary lies in one
/// component, and the witness names it.
fn classify_shells<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    other: &Indexed<'_, T>,
    operand: Operand,
    settled: Settled<'_, T>,
    band: Band,
    tol: Tol,
) -> Result<Vec<(ShellKey, ShellVerdict)>, BooleanError> {
    body.shells()
        .map(|(shell, _)| {
            let verdict = shell_verdict((body, shell, operand), other, settled, band, tol)?;
            Ok((shell, verdict))
        })
        .collect()
}

/// The containment fallback (F8): no crossings — classify whole
/// shells, keep per Eq. 15.1's sides, and assemble the typed result.
/// It runs only where the reduction minted no null pair, which is what
/// certifies a deferred pair's sides ([`OnDeferred::answered`]).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
#[allow(clippy::too_many_arguments)]
fn fallback<T: Decide + Bounds + crate::props::AtRestPolicy>(
    op: BooleanOp,
    red: &mut BooleanReduction<T>,
    (a_pristine, b_pristine): (&Indexed<'_, T>, &Indexed<'_, T>),
    at_rest: Uncut<'_, T>,
    decls: &Glue<T>,
    deferred: OnDeferred,
    band: Band,
    tol: Tol,
) -> Result<BooleanResult<T>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    debug_assert_contacts_undecisive(
        &red.contacts,
        (&red.a, b_pristine),
        (&red.b, a_pristine),
        band,
        tol,
    );
    let settled = |working| {
        let (pairs, riding) = (&red.coincident[..], &red.riding[..]);
        Settled {
            pairs,
            riding,
            working,
            uncut: UncutLoops::Excluded,
        }
    };
    let a_sides = classify_shells(&red.a, b_pristine, Operand::A, settled(&red.b), band, tol)?;
    let b_sides = classify_shells(&red.b, a_pristine, Operand::B, settled(&red.a), band, tol)?;
    check_mutual(
        [(&red.a, &a_sides), (&red.b, &b_sides)],
        [a_pristine, b_pristine],
    )?;
    let a_keep = kept_shells(op, Operand::A, &a_sides);
    let b_keep = kept_shells(op, Operand::B, &b_sides);
    deferred.answered(
        [(&red.a, &a_sides), (&red.b, &b_sides)],
        [a_pristine, b_pristine],
        [&a_keep, &b_keep],
        &red.parted,
    )?;

    let carve_kept = |body: &Body<T>, keep: &[ShellKey]| -> Result<Body<T>, BooleanError> {
        let solid = single_solid(body).map_err(|e| super::CarveStep::Fallback.refused(e))?;
        carve(body, solid, keep).map_err(|e| super::CarveStep::Fallback.refused(e))
    };

    match (a_keep.is_empty(), b_keep.is_empty()) {
        (true, true) => {
            if op == BooleanOp::Union {
                // ∪ can never be empty; only complement operands (both
                // boundaries inside the other's material) reach here.
                Err(BooleanError::UnrepresentableResult)
            } else {
                Ok(BooleanResult::Empty)
            }
        }
        (false, true) => {
            let body = carve_kept(&red.a, &a_keep)?;
            finish_fallback(
                op,
                (body, &a_keep),
                red,
                [a_pristine, b_pristine],
                at_rest,
                decls,
                BooleanResultKind::OperandA,
                band,
                tol,
            )
        }
        (true, false) => {
            let body = carve_kept(&red.b, &b_keep)?;
            finish_fallback(
                op,
                (body, &b_keep),
                red,
                [a_pristine, b_pristine],
                at_rest,
                decls,
                BooleanResultKind::OperandB,
                band,
                tol,
            )
        }
        (false, false) => {
            let mut body = carve_kept(&red.a, &a_keep)?;
            let a_kept: BTreeSet<VertexKey> = body.vertices().map(|(v, _)| v).collect();
            let b_body = carve_kept(&red.b, &b_keep)?;
            if op == BooleanOp::Subtract {
                // Read here: the void door decides nothing, so its own
                // reading is structural.
                no_unjoined_coincidence(&b_body, band)?;
            }
            let solid = single_solid(&body).map_err(|e| super::CarveStep::Fallback.refused(e))?;
            let graft = if op == BooleanOp::Subtract {
                // ∖ with disjoint boundaries and kept B shells: every
                // kept shell classified strictly `In` A, so this is
                // the cavity case, routed through THE void-insertion
                // door (`voids` module — the one birthplace of
                // cavities), with this fallback's own probe verdicts
                // supplied as the door's containment evidence. The
                // evidence-shape refusals are unreachable from here
                // (the kept set IS the evidence set), mapped to the
                // desync they would represent.
                let evidence = voids::VoidEvidence {
                    shells: b_keep
                        .iter()
                        .map(|&s| (s, voids::VoidContainment::Probed(SolidContainment::In)))
                        .collect(),
                };
                voids::insert_hollow_voids(&mut body, &[solid], b_body, &evidence)
                    .map_err(|e| match e {
                        voids::VoidInsertError::StaleSolid { .. }
                        | voids::VoidInsertError::SolidCount { .. } => unreachable!(
                            "the void fallback grafts a one-solid B carve into the one solid \
                             of the A carve it holds: {e:?}"
                        ),
                        voids::VoidInsertError::Revert(source) => BooleanError::Revert {
                            operand: Operand::B,
                            source,
                        },
                        voids::VoidInsertError::MissingEvidence { .. }
                        | voids::VoidInsertError::NotStrictlyContained { .. }
                        | voids::VoidInsertError::ForeignShell { .. }
                        | voids::VoidInsertError::DuplicateEvidence { .. }
                        | voids::VoidInsertError::HollowCavity { .. } => {
                            desync("void evidence desynced from the kept B shells")
                        }
                    })?
                    .graft
            } else {
                // The kept B shells cross whole, as the reduction left
                // them: any edge it split at a contact was certified
                // there through the policy's lane, and nothing touches
                // them since, so they keep their certificates, as at the
                // void door above.
                graft_solids_disjoint(&mut body, &[solid], &b_body)?
            };
            let kind = match op {
                BooleanOp::Subtract => BooleanResultKind::Voided,
                _ => BooleanResultKind::Assembly,
            };
            let mut desc = Descendants::default();
            let mut cone_splits =
                crate::lineage::ConeCopies::new(crate::lineage::LineageRows::ConeCopies);
            let paired = super::sheets::pair_by_material(&mut body, band, tol)?;
            desc.absorb_pairing(&paired, &mut cone_splits)?;
            // An edge that joins a face of each operand is a seam.
            let kind = if paired.edges.is_empty() {
                kind
            } else {
                BooleanResultKind::Seamed
            };
            let mut seam_edges = SeamEdges::default();
            seam_edges.extend(paired.edges);
            let mut vertex_merges = desc.vertex_merges();
            let glued_pairs = GluedClasses::of_result(
                op,
                &body,
                (a_pristine, b_pristine),
                decls,
                (&desc, &graft),
            )?;
            let none = BTreeSet::new();
            let ledger = ledger(
                red,
                decls,
                ([&none, &none], [&red.a, &red.b]),
                &Default::default(),
            )?;
            let views = [&KeyView::Direct, &KeyView::Graft(&graft)];
            let discarded = [
                faces_outside(&red.a, &a_keep),
                faces_outside(&red.b, &b_keep),
            ];
            let recorded = carried_vertices(
                &body,
                &ledger,
                views,
                &desc,
                ([&discarded[0], &discarded[1]], [&red.a, &red.b]),
                band,
            )?;
            let OutputStage {
                points,
                closed,
                merged,
                slivers,
                edge_joins,
                mut killed_lineage,
                class_zeros,
            } = finish_output(
                &mut body,
                &mut desc,
                &glued_pairs,
                (&mut seam_edges, &[], &super::slit::CutRoots::default()),
                &recorded,
                band,
                tol,
            )?;
            let output = output_substitutions(&closed, &merged, &slivers, &edge_joins)?;
            let (contacts, mut coincidences) = carry(
                &body,
                &ledger,
                views,
                &desc,
                [&discarded[0], &discarded[1]],
                [&red.a, &red.b],
                band,
            )?;
            let mut read_back = ReadBack::new(|c| {
                output_input_end(c, &ledger, views, &desc, [a_pristine, b_pristine])
            });
            coincidences.extend(join_rows(&class_zeros, &read_back));
            share_recorded_points(&mut body, (contacts.records(), &coincidences), views, tol)?;
            let (parted, contacts, stood) = super::slit::part_riders(
                &mut body,
                (&contacts, &points),
                (&mut coincidences, &mut read_back),
                super::slit::kept_material(op, [a_pristine, b_pristine]),
                band,
                tol,
            )?;
            let lines = parted_body(&parted, &body);
            seam_edges.extend(parted.iter().flat_map(|p| [p.kept, p.minted]));
            let (mut contacts, remerge) = merge_after_parting(
                &mut body,
                &parted,
                contacts,
                &seam_edges,
                &mut killed_lineage,
                band,
                tol,
            )?;
            let joined_so_far = Remerge::joins(remerge.as_ref(), &edge_joins);
            let mut apart = divide_cut_apart(
                &mut body,
                &mut contacts,
                &coincidences,
                &mut read_back,
                (&mut seam_edges, &joined_so_far),
                views,
                tol,
            )?;
            let joined = CameFrom::of(
                decls,
                views,
                &desc,
                (&parted, remerge.as_ref()),
                &apart.faces,
            );
            let (merged, output, edge_joins) = Remerge::fold(
                remerge,
                (merged, output, edge_joins),
                &mut coincidences,
                &read_back,
            )?;
            let held = Held::of((&contacts, &coincidences), decls, joined, Some(at_rest));
            let body = apart.or_unread(gate(body, &held, band, tol))?;
            let joined = held.pieces(&body, band);
            let FallbackFates {
                substituted,
                uncut,
                mut discards,
                divisions: [_, face_fragments_b],
            } = fallback_fates(
                red,
                [&discarded[0], &discarded[1]],
                [&|v| a_kept.contains(&v).then_some(v), &|v| {
                    graft.vertices.get(v).copied()
                }],
                band,
                tol,
            )?;
            let (graft_vertices, graft_edges, graft_dead_edges, mut graft_faces) =
                graft_rows(&graft);
            let mut face_fragments_a =
                crate::lineage::FaceDivisions::new(crate::lineage::LineageRows::FaceDivisions);
            name_parted(
                &parted,
                &mut graft_faces,
                &mut face_fragments_a,
                &mut cone_splits,
                &mut vertex_merges,
                &mut discards,
            )?;
            name_cut_apart(
                &apart,
                &mut graft_faces,
                &mut face_fragments_a,
                &mut vertex_merges,
            )?;
            let restood = restood_rows(stood);
            let lost = fallback_lost(op, red, &discards, lines);
            let mut naming = BooleanNaming {
                a_keys: OperandKeys::Direct,
                b_keys: OperandKeys::Grafted,
                graft_vertices,
                graft_edges,
                graft_dead_edges,
                graft_faces,
                merge_groups: merge_rows(&merged, &output)?,
                parted: divisions_of(&parted, &apart.faces),
                substitutions: output.clone(),
                merge_skipped: merged.skipped.clone(),
                reduction_contacts: red.contacts.clone(),
                substituted,
                uncut,
                edge_classes: red.edge_classes.clone(),
                shared_rims: red.shared_rims.clone(),
                unread_partners: red.unread_partners.clone(),
                null_copies: super::null_copy_rows(&red.null_edges),
                edge_joins,
                killed_lineage,
                seam_edges: seam_edges.listed,
                face_fragments_a,
                face_fragments_b,
                cone_splits,
                restood,
                vertex_merges,
                discards,
                ..BooleanNaming::default()
            };
            super::cut_apart::restate_discards(&mut naming, &lost, &body, &apart.edges, band)?;
            Ok(BooleanResult::Body(BooleanBody {
                holdings: Holdings::unread(),
                lost,
                dissolved: dissolved(points, &body),
                joined,
                body,
                kind,
                naming,
                verdicts: GlueVerdict::of_rows(
                    &coincidences,
                    &red.tangent_loci,
                    &red.point_touches,
                    &red.tangent_partings,
                ),
                parted: red.parted.clone(),
                coincidences,
            }))
        }
    }
}

/// Every face of `clone` outside the shells `keep`: what a containment
/// fallback discards of that operand.
fn faces_outside<T: Real>(clone: &Body<T>, keep: &[ShellKey]) -> BTreeSet<FaceKey> {
    clone
        .shells()
        .filter(|(shell, _)| !keep.contains(shell))
        .flat_map(|(_, shell)| shell.faces.iter().copied())
        .collect()
}

/// What a containment fallback records of its coincident faces: each
/// substituted fragment, each discard, and each operand's face
/// divisions, A's then B's.
struct FallbackFates {
    substituted: Vec<super::SubstitutedFace>,
    uncut: Vec<super::UncutFace>,
    discards: Vec<super::DiscardRow>,
    divisions: [crate::lineage::FaceDivisions; 2],
}

/// **A containment fallback divides its dropped coincident faces as the
/// section path does** (`fate::cut`), once its result is built: it keeps
/// or drops whole shells, so a dropped face is a discard and its clone
/// is free to divide, and the cut changes only how the rows describe it.
/// `discarded` is each operand's faces outside the kept shells, A's then
/// B's; `kept` maps each operand's vertex to the result's, before the
/// output stage. A pair whose faces the result holds both or neither of
/// owes nothing and is not cut. Every other face of a discarded shell is
/// a discard (`discard::discard_row`): no face of its own operand across
/// it is kept, so it borders a kept face only through a substituted
/// fragment.
///
/// Each dropped face is cut on its own. Where its cut meets one of the
/// cut's placement limits (`fate::Limit`), that face alone
/// is restored as it stood and recorded as uncut
/// ([`super::UncutFace`]), with neither a substituted nor a discard row;
/// the result holds nothing of the dropped clone, so no body moves.
///
/// # Errors
///
/// Every other refusal of the cut, as it is: a key that no longer
/// resolves, a reading in band but one left open where a ring is placed
/// (`fate::CutError::Open`), an Euler operator's refusal. A pair
/// whose kept copy the result drops while it keeps the copy the lump
/// dropped, or a cut in operand A's clone (the lump keeps the
/// first-written side's copy, [`super::glue::FIRST_WRITTEN`]), refuses
/// [`BooleanError::ClassificationInvariant`]; a discard row's reading
/// (`discard::discard_row`) refuses as it does.
fn fallback_fates<T: Decide + AtRestPolicy>(
    red: &mut BooleanReduction<T>,
    discarded: [&BTreeSet<FaceKey>; 2],
    kept: [super::discard::InResult<'_>; 2],
    band: Band,
    tol: Tol,
) -> Result<FallbackFates, BooleanError> {
    let gone = |o: Operand, f: FaceKey| discarded[o.index()].contains(&f);
    // Whether the pair is cut: its kept copy held, its dropped one not.
    let owed = |holder: Operand, kept: FaceKey, dropped: FaceKey| match (
        gone(holder, kept),
        gone(holder.other(), dropped),
    ) {
        (false, true) => Ok(true),
        (true, false) => Err(BooleanError::ClassificationInvariant {
            what: "a containment fallback drops the coincident copy the lump keeps",
        }),
        _ => Ok(false),
    };
    let mut edges = Vec::new();
    for fe in std::mem::take(&mut red.fates.edges) {
        if owed(fe.holder, fe.kept, fe.face)? {
            edges.push(fe);
        }
    }
    let across = std::mem::take(&mut red.fates.across);
    let mut corners = Vec::new();
    for fc in std::mem::take(&mut red.fates.corners) {
        if owed(fc.holder, fc.kept.face(), fc.dropped.face)? {
            corners.push(fc);
        }
    }
    if edges.iter().any(|fe| fe.holder == Operand::B)
        || corners.iter().any(|fc| fc.holder == Operand::B)
    {
        return Err(BooleanError::ClassificationInvariant {
            what: "a containment fallback cuts operand A's copy of a coincident pair",
        });
    }
    let fresh = || crate::lineage::FaceDivisions::new(crate::lineage::LineageRows::FaceDivisions);
    let mut divisions = [fresh(), fresh()];
    let mut cuts = super::fate::FateCuts::default();
    let mut uncut = Vec::new();
    let faces: BTreeSet<FaceKey> = edges
        .iter()
        .map(|fe| fe.face)
        .chain(corners.iter().map(|fc| fc.dropped.face))
        .collect();
    for &face in &faces {
        red.fates = super::fate::Fates {
            edges: edges.iter().filter(|fe| fe.face == face).copied().collect(),
            corners: corners
                .iter()
                .filter(|fc| fc.dropped.face == face)
                .copied()
                .collect(),
            across: across.iter().filter(|a| a.1 == face).copied().collect(),
        };
        // A face no fate edge lies in is held whole, and its cut divides
        // nothing; any other is kept as it stands, for a cut that meets a
        // placement limit part way.
        let before = (!red.fates.edges.is_empty()).then(|| (red.b.clone(), divisions[1].clone()));
        red.b.enter_surgery();
        let [div_a, div_b] = &mut divisions;
        let got = super::fate::cut(red, [div_a, div_b], band, tol);
        match (got, before) {
            (Ok(c), _) => {
                red.b.leave_surgery_and_sweep();
                let super::fate::FateCuts {
                    substituted,
                    chords,
                    broken,
                } = c;
                cuts.substituted.extend(substituted);
                cuts.chords.extend(chords);
                // One solid lies clear of the other's boundary here, and no section
                // runs: the face is whole when it is cut. So a broken edge is a
                // chord of the cut's own, and none is across a section.
                cuts.broken.extend(broken);
            }
            (
                Err(super::fate::CutError::Limit(limit) | super::fate::CutError::Open(limit, _)),
                Some((b, div_b)),
            ) => {
                red.b.leave_surgery();
                red.b = b;
                divisions[1] = div_b;
                let e = BooleanError::from(super::fate::CutError::Limit(limit));
                uncut.extend(red.fates.edges.iter().map(|fe| super::UncutFace {
                    operand: Operand::B,
                    face,
                    by: fe.kept,
                    kind: e.kind(),
                    // reads-at: build — an uncut face's cause is the Boolean's, read at its build
                    what: e.render(geom_brep::recourse::Reading::Build),
                }));
            }
            (Err(e), _) => {
                red.b.leave_surgery();
                return Err(e.into());
            }
        }
    }
    red.fates = super::fate::Fates {
        edges,
        corners,
        across,
    };
    cuts.substituted.sort();
    cuts.substituted.dedup();
    uncut.sort_by_key(|u: &super::UncutFace| (u.operand, u.face, u.by));
    uncut.dedup();
    let refuse = |_, _| {
        Err(BooleanError::JoinDesync {
            what: "a containment fallback's discard borders a kept face of its own operand",
        })
    };
    let mut discards = Vec::new();
    for (operand, [own, theirs], div) in [
        (Operand::A, [kept[0], kept[1]], &divisions[0]),
        (Operand::B, [kept[1], kept[0]], &divisions[1]),
    ] {
        let own_to_result =
            |v: VertexKey| super::discard::own_in_result(red, operand, (own, theirs), v);
        let chords = super::discard::ChordsAcross {
            cuts: &cuts,
            to_result: theirs,
            own_to_result: &own_to_result,
        };
        let body = match operand {
            Operand::A => &red.a,
            Operand::B => &red.b,
        };
        for view in body.face_views() {
            let face = view.key();
            let root = div.root(face);
            let whole = uncut.iter().any(|u| (u.operand, u.face) == (operand, root));
            if gone(operand, root) && !whole && !cuts.is_substituted(operand, face) {
                discards.push(super::discard::discard_row(
                    body,
                    view,
                    operand,
                    &|_| false,
                    &refuse,
                    Some(&chords),
                )?);
            }
        }
    }
    Ok(FallbackFates {
        substituted: cuts.substituted,
        uncut,
        discards,
        divisions,
    })
}

/// Finishes a single-operand fallback result (the merge output stage
/// is a documented no-op on a maximal-faced operand but runs anyway —
/// the contract is uniform), applying ∖'s B-side revert when needed.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the driver seam reading the
// certified face boxes the sweep built; forwards and reads no bracket of its own
#[allow(clippy::too_many_arguments)]
fn finish_fallback<T: Decide + Bounds + AtRestPolicy>(
    op: BooleanOp,
    (body, keep): (Body<T>, &[ShellKey]),
    red: &mut BooleanReduction<T>,
    inputs: [&Body<T>; 2],
    at_rest: Uncut<'_, T>,
    decls: &Glue<T>,
    kind: BooleanResultKind,
    band: Band,
    tol: Tol,
) -> Result<BooleanResult<T>, BooleanError> {
    let contacts = &red.contacts;
    let reduction_contacts = contacts.clone();
    let mut body = body;
    if kind == BooleanResultKind::OperandB && op == BooleanOp::Subtract {
        no_unjoined_coincidence(&body, band)?;
        body = body.revert().map_err(|source| BooleanError::Revert {
            operand: Operand::B,
            source,
        })?;
    }
    // No cross-operand pair merges here: one operand is absent from the
    // result. A coincident pair that held the absent operand's region
    // through the kept one is a `substituted` row (`fallback_fates`); the
    // surviving operand's CARRIED records still apply.
    let mut desc = Descendants::default();
    let (a_view, b_view) = match kind {
        BooleanResultKind::OperandA => (KeyView::Direct, KeyView::Absent),
        _ => (KeyView::Absent, KeyView::Direct),
    };
    let none = BTreeSet::new();
    let ledger = ledger(
        red,
        decls,
        ([&none, &none], [&red.a, &red.b]),
        &Default::default(),
    )?;
    let discarded = match kind {
        BooleanResultKind::OperandA => [faces_outside(&red.a, keep), faces_outside(&red.b, &[])],
        _ => [faces_outside(&red.a, &[]), faces_outside(&red.b, keep)],
    };
    let carved: BTreeSet<VertexKey> = body.vertices().map(|(v, _)| v).collect();
    let recorded = carried_vertices(
        &body,
        &ledger,
        [&a_view, &b_view],
        &desc,
        ([&discarded[0], &discarded[1]], [&red.a, &red.b]),
        band,
    )?;
    let OutputStage {
        points,
        closed,
        merged,
        slivers,
        edge_joins,
        killed_lineage,
        class_zeros,
    } = finish_output(
        &mut body,
        &mut desc,
        &GluedClasses::none(),
        (
            &mut SeamEdges::default(),
            &[],
            &super::slit::CutRoots::default(),
        ),
        &recorded,
        band,
        tol,
    )?;
    let output = output_substitutions(&closed, &merged, &slivers, &edge_joins)?;
    let (contacts, mut coincidences) = carry(
        &body,
        &ledger,
        [&a_view, &b_view],
        &desc,
        [&discarded[0], &discarded[1]],
        [&red.a, &red.b],
        band,
    )?;
    coincidences.extend(join_rows(
        &class_zeros,
        &ReadBack::new(|c| output_input_end(c, &ledger, [&a_view, &b_view], &desc, inputs)),
    ));
    share_recorded_points(
        &mut body,
        (contacts.records(), &coincidences),
        [&a_view, &b_view],
        tol,
    )?;
    let joined = CameFrom::of(decls, [&a_view, &b_view], &desc, (&[], None), &[]);
    let held = Held::of(
        (contacts.records(), &coincidences),
        decls,
        joined,
        Some(at_rest),
    );
    let body = gate(body, &held, band, tol)?;
    let joined = held.pieces(&body, band);
    let own = |v: VertexKey| carved.contains(&v).then_some(v);
    let absent = |_: VertexKey| None;
    let kept: [super::discard::InResult<'_>; 2] = match kind {
        BooleanResultKind::OperandA => [&own, &absent],
        _ => [&absent, &own],
    };
    let FallbackFates {
        substituted,
        uncut,
        discards,
        divisions: [face_fragments_a, face_fragments_b],
    } = fallback_fates(red, [&discarded[0], &discarded[1]], kept, band, tol)?;
    let naming = match kind {
        BooleanResultKind::OperandA => BooleanNaming {
            a_keys: OperandKeys::Direct,
            b_keys: OperandKeys::Absent,
            merge_groups: merge_rows(&merged, &output)?,
            substitutions: output.clone(),
            merge_skipped: merged.skipped.clone(),
            reduction_contacts: reduction_contacts.clone(),
            substituted,
            uncut,
            edge_classes: red.edge_classes.clone(),
            shared_rims: red.shared_rims.clone(),
            unread_partners: red.unread_partners.clone(),
            null_copies: super::null_copy_rows(&red.null_edges),
            edge_joins,
            killed_lineage,
            face_fragments_a,
            face_fragments_b,
            discards,
            ..BooleanNaming::default()
        },
        // The result arena IS the B clone: B keys direct, A absent.
        _ => BooleanNaming {
            a_keys: OperandKeys::Absent,
            b_keys: OperandKeys::Direct,
            merge_groups: merge_rows(&merged, &output)?,
            substitutions: output.clone(),
            merge_skipped: merged.skipped.clone(),
            reduction_contacts: reduction_contacts.clone(),
            substituted,
            uncut,
            edge_classes: red.edge_classes.clone(),
            shared_rims: red.shared_rims.clone(),
            unread_partners: red.unread_partners.clone(),
            null_copies: super::null_copy_rows(&red.null_edges),
            edge_joins,
            killed_lineage,
            face_fragments_a,
            face_fragments_b,
            discards,
            ..BooleanNaming::default()
        },
    };
    let lost = fallback_lost(op, red, &naming.discards, None);
    Ok(BooleanResult::Body(BooleanBody {
        holdings: Holdings::unread(),
        lost,
        dissolved: dissolved(points, &body),
        joined,
        body,
        kind,
        naming,
        verdicts: GlueVerdict::of_rows(
            &coincidences,
            &red.tangent_loci,
            &red.point_touches,
            &red.tangent_partings,
        ),
        parted: red.parted.clone(),
        coincidences,
    }))
}

#[cfg(test)]
#[path = "ops_gate_finding_set_rows.rs"]
mod gate_finding_set_rows;

/// **The sphere cut-in refuses a face holding a point ring**
/// ([`crate::live`]): the ring's point can lie on the cut's meridian, and
/// no arc of the boundary would read it there.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod cut_in_point_ring_rows {
    use super::*;
    use crate::live::point_loop_rows::{SHAPES, grow, ringed};

    #[test]
    fn a_cut_in_refuses_a_sphere_face_with_a_point_ring() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        // A cap off its chart's poles, so that the cut's meridian leaves it
        // both ways, and a circle inside it.
        let across = geom::Frame::new(Point3::origin(), Vec3::unit_x(), -Vec3::unit_z());
        let (bare, face) = crate::test_support_fixtures::sphere_cap_framed(-0.5, across, tol);
        let toward = Vec3::new(0.0, 0.28, -0.96);
        let cut = |body: &Body<f64>| {
            let (mut a, mut b) = (body.clone(), Body::new());
            let cut_in = plane_circle_cut_in(
                (Operand::A, face),
                (Point3::origin(), geom_core::Size::fixture(1.0)),
                (Point3::origin() + toward * 0.96, 0.28),
                (toward, Vec3::unit_x()),
            );
            apply_cut_ins(&mut a, &mut b, &[cut_in], band, tol).map(drop)
        };
        assert!(cut(&bare).is_ok(), "the premise: {:?}", cut(&bare));
        for shape in SHAPES {
            let mut body = bare.clone();
            let ring = ringed(&mut body, face, Point3::new(0.0, 0.8, -0.6));
            grow(&mut body, ring, shape);
            let got = cut(&body);
            assert!(
                matches!(
                    got,
                    Err(BooleanError::FallbackExtentUnsupported { face: f, what, .. })
                        if f == face && what.contains("a loop with no extent")
                ),
                "{shape:?}: {got:?}"
            );
        }
    }
}

/// The result gate's reading of curved edges along one curve.
#[cfg(test)]
mod coincident_wedge_rows;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    /// **∖ refuses a part holding two spline edges along one curve**, the
    /// check whole: a brick less two cubes inside it that meet along one
    /// vertical edge, each one's edge there one degree-1 spline. Red where
    /// the meeting reader reads no run of the two.
    #[test]
    fn a_part_with_two_spline_edges_along_one_curve_is_not_subtracted() {
        use crate::test_support_fixtures::{brick, two_cubes_on_one_spline_edge};
        let tol = geom_core::Tol::witness();
        let (cubes, _) = two_cubes_on_one_spline_edge(tol);
        let around = brick::<f64>((-1.0, 3.0), (-1.0, 3.0), (-1.0, 2.0), tol);
        let said = crate::subtract(
            &finished("the brick", around, tol),
            &finished("the cubes", cubes, tol),
            tol,
        )
        .map(drop);
        assert!(
            matches!(
                said,
                Err(crate::BooleanError::Revert {
                    source: crate::RevertError::CoincidentArcs { .. },
                    ..
                })
            ),
            "∖ whole: {said:?}"
        );
    }

    /// **∖ refuses a part with two straight edges in band of one line**,
    /// naming the line: two bricks whose edges along `z` stand `4 ε` apart.
    /// Clearly apart, it reads no line. (Through the cut's door the bricks
    /// are two solids of the tool, whose own union reads the gap first.)
    #[test]
    fn a_part_with_two_edges_in_band_of_one_line_is_not_subtracted() {
        use crate::test_support_fixtures::brick;
        let tol = geom_core::Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let read = |gap: f64| {
            let unit = (0.0, 1.0);
            let mut bricks = brick::<f64>(unit, unit, unit, tol);
            let other = brick::<f64>((-1.0, -gap), (-1.0, 0.0), unit, tol);
            crate::graft_disjoint_all_keyed(&mut bricks, &other).unwrap();
            super::no_unjoined_coincidence(&bricks, band)
        };
        let near = read(4.0 * tol.eps());
        assert!(
            matches!(
                near.as_ref().err().and_then(crate::BooleanError::escalated),
                Some((crate::BooleanDecision::LineEdges, _))
            ),
            "{near:?}"
        );
        assert!(read(0.25).is_ok());
    }

    /// **A pair whose section ran out of a cap refuses as its section at
    /// every door that reads the certificate**: the interior-loop guard,
    /// the no-crossings fallback, and a cut-in made, which a refusal of the
    /// construction alone turns into no cut.
    #[test]
    fn a_pair_whose_section_ran_out_refuses_so_at_every_door() {
        use geom_core::work::{Allowed, Cap, Counted};
        const CAP: Cap = Cap::new(
            &Counted {
                name: "a_rows_cells",
                unit: "cells",
            },
            8,
        );
        let out = Allowed::fixed(CAP).ran_out(8);
        let a = (crate::FaceKey::default(), geom::SurfaceKind::Sphere);
        let b = (crate::FaceKey::default(), geom::SurfaceKind::Cone);
        let is_the_sections = |e: &BooleanError| {
            matches!(
                e,
                BooleanError::GermSectionUnbuilt {
                    a_kind: geom::SurfaceKind::Sphere,
                    b_kind: geom::SurfaceKind::Cone,
                    why: super::super::SectionUnbuilt::Refused(geom_brep::SectionError::Spent(cap)),
                    ..
                } if *cap == out
            )
        };
        let pair = |refusal| super::PairOutcome {
            a_face: a.0,
            a_kind: a.1,
            b_face: b.0,
            b_kind: b.1,
            a_named: false,
            verdict: Err(refusal),
        };
        let spent = super::SectionRefusal::Spent(out);
        let guard = |refusal| super::guard_refusal(super::BooleanOp::Union, &pair(refusal));
        let fallback = |refusal| super::extent_refusal(refusal, (super::Operand::B, b.0), a, b);
        assert!(is_the_sections(&guard(spent)));
        assert!(is_the_sections(&fallback(spent)));
        let made = super::cut_in_made::<()>(Err(fallback(spent)));
        assert!(matches!(&made, Err(e) if is_the_sections(e)), "{made:?}");
        let reach = super::SectionRefusal::Reach;
        assert!(matches!(
            guard(reach),
            BooleanError::CurvedPairUnsupported { .. }
        ));
        assert!(matches!(
            super::cut_in_made::<()>(Err(fallback(reach))),
            Ok(Err(BooleanError::FallbackExtentUnsupported { .. }))
        ));
    }

    /// **The loop walk reads a carrier decided off its chart as torn, and
    /// one read in band at a pose as unread** (D3): only a definite miss
    /// is a contradiction the kernel holds; a read in band is never a
    /// defect, so W2 reads nothing of the face rather than claiming one.
    /// It reads through the one classifier and its one policy, so it
    /// agrees with the ending on every read: the test's residual exceeded
    /// and a poisoned margin are definite, an undecided read in band is
    /// not (review on PR 5844, H7).
    #[test]
    fn the_walk_tears_only_on_a_definite_incidence_miss() {
        use super::{WalkRefusal, walk_refusal};
        use geom_brep::{OffMargin, PcurveCertifyError};
        let off = |margin| crate::pcurves::PcurveMintError::Certify {
            half_edge: crate::HalfEdgeKey::default(),
            error: PcurveCertifyError::Incidence(geom_brep::IncidenceRefusal::off_chart(
                geom::SurfaceKind::Cone,
                geom::CurveKind::Circle,
                "a circle no cone holds here",
                margin,
            )),
        };
        let m = geom_core::MarginDiag::value(4e-10);
        let poisoned = geom_core::MarginDiag::INVALID;
        for (margin, want) in [
            (None, WalkRefusal::Torn),
            (Some(OffMargin::Past(m)), WalkRefusal::Torn),
            (Some(OffMargin::InBand(m)), WalkRefusal::Unread),
            // A margin that could not be read is definite, as its ending.
            (Some(OffMargin::InBand(poisoned)), WalkRefusal::Torn),
        ] {
            assert_eq!(walk_refusal(&off(margin)), want, "{margin:?}");
        }
        // The rest of the classifier's reads, each by the same policy.
        let certify = |error| crate::pcurves::PcurveMintError::Certify {
            half_edge: crate::HalfEdgeKey::default(),
            error,
        };
        let undecided = |margin| {
            PcurveCertifyError::Incidence(geom_brep::IncidenceRefusal::undecided(
                0,
                geom_core::Indeterminate {
                    margin,
                    band: geom_core::Band::new(1e-9, 1e-8).unwrap(),
                    predicate: geom_brep::ChartIncidence::Cone.erased(),
                    terminal_sliver: false,
                },
            ))
        };
        for (error, want) in [
            (
                PcurveCertifyError::Incidence(geom_brep::IncidenceRefusal::exceeded(0, None)),
                WalkRefusal::Torn,
            ),
            (
                undecided(geom_core::MarginDiag::value(5e-9)),
                WalkRefusal::Unread,
            ),
            (undecided(poisoned), WalkRefusal::Torn),
        ] {
            let read = geom_brep::IncidenceRead::of(&error).expect("an incidence refusal");
            assert_eq!(read.is_definite(), want == WalkRefusal::Torn, "{error:?}");
            assert_eq!(walk_refusal(&certify(error.clone())), want, "{error:?}");
        }
    }

    #[test]
    fn every_non_incident_edge_face_pair_is_recorded_whatever_its_carriers() {
        use crate::ContactRecords;
        use crate::boolean::{Cell, Operand};
        use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet};
        let tol = geom_core::Tol::witness();
        let block = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let mut out = ContactRecords::default();
        for (e, _) in block.edges() {
            for (f, _) in block.faces() {
                super::record(
                    &block,
                    &mut out,
                    (Operand::A, Cell::Edge(e)),
                    (Operand::B, Cell::Face(f)),
                    crate::Cites::decided(0),
                );
            }
        }
        assert_eq!(
            out.edge_face().count(),
            12 * 4,
            "each edge against the four faces it does not bound"
        );
        let mut sheet = crate::Body::<f64>::new();
        let wall = cyl_wall_sheet(
            &mut sheet,
            CylFrame::canonical(1.0),
            (0.2, 1.4),
            (0.0, 1.0),
            tol,
        );
        let own: Vec<crate::EdgeKey> = sheet.edges().map(|(e, _)| e).collect();
        let mut out = ContactRecords::default();
        let mut put = |sheet: &crate::Body<f64>, edge| {
            super::record(
                sheet,
                &mut out,
                (Operand::A, Cell::Edge(edge)),
                (Operand::B, Cell::Face(wall)),
                crate::Cites::decided(0),
            );
        };
        for &edge in &own {
            put(&sheet, edge);
        }
        cyl_wall_sheet(
            &mut sheet,
            CylFrame::canonical(1.0),
            (2.0, 3.0),
            (0.0, 1.0),
            tol,
        );
        let other: Vec<crate::EdgeKey> = sheet
            .edges()
            .map(|(e, _)| e)
            .filter(|e| !own.contains(e))
            .collect();
        for &edge in &other {
            put(&sheet, edge);
        }
        assert_eq!(
            out.edge_face().map(|(e, _)| e).collect::<Vec<_>>(),
            other,
            "the other sheet's edges are recorded and the wall's own are not"
        );
    }
    /// The door over discovered records alone.
    fn found<T: geom_core::Decide + crate::props::AtRestPolicy>(
        body: &crate::Body<T>,
        contacts: &crate::boolean::ReductionContacts,
        views: [&super::KeyView<'_>; 2],
        desc: &super::Descendants,
    ) -> Result<crate::ContactRecords, crate::boolean::BooleanError> {
        let none = super::Rows::default();
        let rows = super::tagged(contacts);
        super::carry_rows(
            body,
            &rows,
            [&none, &none],
            views,
            (
                desc,
                &Default::default(),
                [&Default::default(), &Default::default()],
            ),
            None,
            false,
            band(),
        )
        .map(super::OpContacts::into_records)
    }

    /// The door over carried records alone.
    fn carried_in<T: geom_core::Decide + crate::props::AtRestPolicy>(
        body: &crate::Body<T>,
        decls: &crate::boolean::Glue<T>,
        views: [&super::KeyView<'_>; 2],
        desc: &super::Descendants,
    ) -> Result<crate::ContactRecords, crate::boolean::BooleanError> {
        super::carry_rows(
            body,
            &[],
            [
                &super::Rows::of(&decls.records_a, crate::boolean::Operand::A),
                &super::Rows::of(&decls.records_b, crate::boolean::Operand::B),
            ],
            views,
            (
                desc,
                &Default::default(),
                [&Default::default(), &Default::default()],
            ),
            None,
            false,
            band(),
        )
        .map(super::OpContacts::into_records)
    }

    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{Held, gate, seam_class, seam_must_carry};

    /// **A merge group's kept face is never one the output rows retire,
    /// in either order the groups come in.** `(K1, [F])` then
    /// `(K2, [K1])` is a chain the substitution list takes (`F` onto
    /// `K1`, `K1` onto `K2`), so the kept-face check is what refuses it.
    /// The other order is refused by the list itself: `F` onto `K1`
    /// names the face the first row retired. Red if the kept-face check
    /// is dropped.
    #[test]
    fn a_kept_face_another_group_absorbs_refuses_in_either_order() {
        use super::{merge_rows, output_substitutions};
        use crate::boolean::Cell;
        use crate::entity::FaceKey;
        use crate::lineage::{LineageRows, RowDefect};
        use crate::merge_faces::{MergeCoplanarOutcome, MergedGroup};
        let key = |n: u64| slotmap::KeyData::from_ffi((1u64 << 32) | n);
        let (k1, k2, f): (FaceKey, FaceKey, FaceKey) =
            (key(1).into(), key(2).into(), key(3).into());
        let group = |kept, absorbed: Vec<FaceKey>| MergedGroup {
            kept,
            absorbed,
            killed_edges: Vec::new(),
            rings_made: Vec::new(),
            killed_vertices: Vec::new(),
        };
        let refused_at = |r: Result<(), BooleanError>| match r {
            Err(BooleanError::LineageRow {
                rows: LineageRows::Substitutions,
                defect: RowDefect::NamesRetired,
                key: Cell::Face(k),
            }) => k,
            other => panic!("a kept face absorbed must refuse, got {other:?}"),
        };

        let chained = MergeCoplanarOutcome {
            groups: vec![group(k1, vec![f]), group(k2, vec![k1])],
            ..MergeCoplanarOutcome::default()
        };
        let rows = output_substitutions(&[], &chained, &[], &[]).expect("a chain is no cycle");
        assert_eq!(
            refused_at(merge_rows(&chained, &rows).map(|_| ())),
            k1,
            "K1 kept, then absorbed"
        );

        let reversed = MergeCoplanarOutcome {
            groups: vec![group(k2, vec![k1]), group(k1, vec![f])],
            ..MergeCoplanarOutcome::default()
        };
        assert_eq!(
            refused_at(output_substitutions(&[], &reversed, &[], &[]).map(|_| ())),
            k1,
            "F onto K1, which the first row retired"
        );

        let sound = MergeCoplanarOutcome {
            groups: vec![group(k1, vec![f])],
            ..MergeCoplanarOutcome::default()
        };
        let rows = output_substitutions(&[], &sound, &[], &[]).unwrap();
        assert_eq!(merge_rows(&sound, &rows).unwrap(), [(k1, vec![f])]);
    }

    /// **A cycle in either chase's rows refuses where the row is added,
    /// and both chases end.** The descendant map's substitution row back
    /// onto a retired face refuses at append. The naming's output rows
    /// take the joins too, so a join-only cycle refuses there:
    /// `e0` joined into `e1`, `e2` into `e0`, then `e1` into `e2` refuses
    /// at the second join, whose kept edge `e0` the first retired. What
    /// is left of the settler's chase is a dead end, here, since nothing
    /// is live in an empty body.
    #[test]
    fn a_cycle_refuses_at_append_in_both_chases_and_each_ends() {
        use super::{BooleanNaming, Descendants, KeyView, SettleError, output_substitutions};
        use crate::EdgeJoin;
        use crate::boolean::Cell;
        use crate::entity::{EdgeKey, FaceKey, VertexKey};
        use crate::lineage::{LineageRows, RowDefect};
        let key = |n: u64| slotmap::KeyData::from_ffi((1u64 << 32) | n);
        let (u, v, w): (VertexKey, VertexKey, VertexKey) =
            (key(1).into(), key(2).into(), key(7).into());
        let (a, b): (FaceKey, FaceKey) = (key(3).into(), key(4).into());
        let (e0, e1, e2): (EdgeKey, EdgeKey, EdgeKey) =
            (key(5).into(), key(6).into(), key(8).into());
        let body = crate::Body::<f64>::new();

        let mut desc = Descendants::default();
        desc.substitute((Cell::Face(a), Cell::Face(b))).unwrap();
        assert!(matches!(
            desc.substitute((Cell::Face(b), Cell::Face(a))),
            Err(BooleanError::LineageRow { .. })
        ));
        assert_eq!(desc.chained(&body, &KeyView::Direct, Cell::Face(a)), None);

        let join = |vertex, gone, kept| EdgeJoin {
            vertex,
            gone,
            kept,
            conventional: None,
        };
        let merged = crate::merge_faces::MergeCoplanarOutcome::default();
        let cycle = [join(u, e0, e1), join(v, e2, e0), join(w, e1, e2)];
        assert!(
            matches!(
                output_substitutions(&[], &merged, &[], &cycle),
                Err(BooleanError::LineageRow {
                    rows: LineageRows::Substitutions,
                    defect: RowDefect::NamesRetired,
                    key: Cell::Edge(k),
                }) if k == e0
            ),
            "the second join keeps the edge the first retired"
        );

        let joins = [join(u, e0, e1)];
        let naming = BooleanNaming {
            substitutions: output_substitutions(&[], &merged, &[], &joins).unwrap(),
            edge_joins: joins.to_vec(),
            ..BooleanNaming::default()
        };
        let settler = naming.settler(&body);
        assert_eq!(
            settler.settle(u),
            Err(SettleError::Dead {
                vertex: u,
                reached: Cell::Edge(e1),
            }),
            "a joined vertex is chased to its kept edge, dead in an empty body"
        );
        assert_eq!(
            settler.settle(w),
            Err(SettleError::Dead {
                vertex: w,
                reached: Cell::Vertex(w),
            })
        );
    }
    use crate::boolean::{BooleanDecision, BooleanError, LeverArm};
    use crate::test_support::finished;
    use crate::test_support_fixtures::quad_prism;

    /// The result gate refuses a scaffold at rest: a box whose chords
    /// were never described is a closed solid (tiers 1 and 2 pass), and
    /// tier 3 refuses it with one `ScaffoldAtRest` per edge among its
    /// findings; the same box described passes.
    #[test]
    fn the_result_gate_refuses_a_scaffold_at_rest() {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let raw = quad_prism(&square, 1.0, tol);
        assert_eq!(
            crate::validate_closed(&raw),
            Ok(()),
            "the raw box is closed"
        );
        let band = Band::linear(tol).unwrap();
        let Err(BooleanError::ResultInvalid { findings: errors }) =
            gate(raw.clone(), &Held::nothing(), band, tol)
        else {
            panic!("the raw box's chords are scaffolds at rest");
        };
        let mut named: Vec<_> = errors
            .iter()
            .filter_map(|e| match e {
                crate::ValidationError::ScaffoldAtRest { edge } => Some(*edge),
                _ => None,
            })
            .collect();
        named.sort();
        let mut edges: Vec<_> = raw.edges().map(|(k, _)| k).collect();
        edges.sort();
        assert_eq!(named, edges, "one finding per edge, each edge once");
        let described =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        assert_eq!(
            gate(described, &Held::nothing(), band, tol)
                .map(|_| ())
                .map_err(|e| e.render(geom_brep::recourse::Reading::Build)),
            Ok(()),
            "the described box passes"
        );
    }

    /// The findings `gate` refuses `body` with, each matching `want`.
    fn refused_by_gate(
        what: &str,
        body: crate::Body<f64>,
        want: fn(&crate::ValidationError) -> bool,
    ) -> usize {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let Err(BooleanError::ResultInvalid { findings: errors }) =
            gate(body, &Held::nothing(), band, tol)
        else {
            panic!("{what}: the result gate refuses it");
        };
        assert!(errors.iter().all(want), "{what}: {errors:?}");
        errors.len()
    }

    /// **The result gate is tier 3, not tiers 1 and 2 with the scaffold
    /// fence.** Three bodies that pass tiers 1 and 2 and carry no
    /// scaffold, each refused for a tier-3 reason of its own: a lamina
    /// (the coplanar digon pillow with one face's material side flipped,
    /// one `LaminaWedge` per edge), an inside-out brick (its revert, one
    /// `NegativeVolume`), and a stranded split top (one half lifted
    /// `1000 ε` off its neighbour's plane, planar residuals only).
    #[test]
    fn the_result_gate_refuses_what_only_tier_3_sees() {
        use crate::ValidationError as V;
        let tol = Tol::witness();
        let (pillow, split) = crate::tier3_tests::coplanar_pillow(tol);
        let lamina = pillow
            .flipped_face_sense_for_tests(split.face, geom_core::Tol::witness())
            .unwrap();
        let inside_out =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol)
                .revert()
                .unwrap();
        let up = Vec3::new(0.0, 0.0, 1.0);
        let offset = 1e3 * tol.get().eps;
        let stranded =
            crate::boolean::refusal_routes::tests::top_split_redescribed(|p0, along, _| {
                crate::test_support_fixtures::plane(
                    &[
                        p0 + up * offset,
                        p0 + up * offset + along,
                        p0 + up * offset + up.cross(along),
                    ],
                    tol,
                )
            });
        for (what, body) in [
            ("lamina", &lamina),
            ("inside-out", &inside_out),
            ("stranded", &stranded),
        ] {
            assert_eq!(
                crate::validate_closed(body),
                Ok(()),
                "{what}: tiers 1 and 2 pass"
            );
        }
        assert_eq!(
            refused_by_gate("lamina", lamina, |e| matches!(e, V::LaminaWedge { .. })),
            2,
            "one per edge of the digon"
        );
        assert_eq!(
            refused_by_gate("inside-out", inside_out, |e| matches!(
                e,
                V::NegativeVolume { .. }
            )),
            1,
            "its one solid"
        );
        assert!(
            refused_by_gate("stranded", stranded, |e| matches!(
                e,
                V::PlanarFaceResidual { .. }
                    | V::PlanarBoundaryResidual { .. }
                    | V::DescriptionNotAdjacent { .. }
            )) > 0
        );
    }

    /// **The result gate asks check 11.** No boolean output reaches this
    /// arm: the output stage ends with the join, which takes every vertex
    /// the same predicate reads, and nothing between the join and the
    /// gate makes a vertex (`sort_into_pieces` only sorts faces into
    /// solids). So the arm is the output's postcondition, witnessed here
    /// on the described box with one edge split by hand: the gate refuses
    /// it with exactly the split vertex, and the box passes once joined.
    #[test]
    fn the_result_gate_refuses_a_joinable_vertex() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let (edge, curve) = body.edges().next().map(|(k, d)| (k, d.curve)).unwrap();
        let (t0, t1) = body
            .get_curve_geom(curve)
            .and_then(crate::CurveGeom::certified)
            .unwrap()
            .params();
        let split = body.split_edge(edge, (t0 + t1) * 0.5, tol).unwrap().vertex;
        let Err(BooleanError::ResultInvalid { findings }) =
            gate(body.clone(), &Held::nothing(), band, tol)
        else {
            panic!("a split vertex is no output's");
        };
        assert_eq!(
            findings.into_findings(),
            vec![crate::ValidationError::JoinableVertexAtRest { vertex: split }]
        );
        let joins = body
            .join_edges(band, tol)
            .expect("the split edge joins back");
        assert_eq!(joins.len(), 1, "the split vertex, joined");
        gate(body, &Held::nothing(), band, tol).expect("the joined box passes");
    }

    /// An operand's own scaffold never reaches the door: the undescribed
    /// box is refused at the at-rest gate that finishes it, naming its
    /// twelve chords, and the described box answers through the door.
    #[test]
    fn an_operand_carried_scaffold_is_refused_at_the_at_rest_gate() {
        let tol = Tol::witness();
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let raw = quad_prism(&square, 1.0, tol);
        let errors = crate::finish(crate::Built::of(raw.clone()), tol)
            .expect_err("the box's chords are scaffolds at rest");
        let mut named: Vec<_> = errors
            .iter()
            .filter_map(|e| match e {
                crate::ValidationError::ScaffoldAtRest { edge } => Some(*edge),
                _ => None,
            })
            .collect();
        named.sort();
        let mut edges: Vec<_> = raw.edges().map(|(k, _)| k).collect();
        edges.sort();
        assert_eq!(named, edges, "one finding per chord: {errors:?}");
        let far = finished(
            "far brick",
            crate::test_support_fixtures::brick::<f64>((5.0, 6.0), (0.0, 1.0), (0.0, 1.0), tol),
            tol,
        );
        let described = finished(
            "described box",
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
            tol,
        );
        assert!(
            crate::boolean::subtract(&described, &far, tol).is_ok(),
            "the described box answers"
        );
    }

    /// **A NURBS face reaches the section certificate on the fallback, and
    /// a pending face reaches no boolean.** A body whose faces are still
    /// pending is not a finished body: the at-rest gate refuses each of
    /// its faces, by the session box, as having no surface described yet.
    /// A finite NURBS face that may meet a face of the other operand is
    /// left by the extent scan, which reads spheres alone, to the section
    /// pass ([`SectionPath::Fallback`]), which reads the pair before any
    /// vertex is probed. What neither may become is a silent assembly.
    #[test]
    fn a_nurbs_face_reaches_the_section_pass_and_a_pending_one_no_door() {
        use crate::test_support_fixtures::{FaceGeometry, UNIT_SQUARE, declined_cube, prism_ops};
        use geom_core::Point3;

        // `declined_cube`, x-shifted: the same builder under one
        // translating map. The fixture is anchored at the origin, and
        // this operand needs a disjoint certified box so the realized
        // sweep examines no pair at all.
        let far_cube = |dx: f64, faces: FaceGeometry| {
            let mut body = crate::Body::<f64>::new();
            prism_ops(
                &mut body,
                &UNIT_SQUARE,
                (0.0, 1.0),
                |x, y, z| Point3::new(x + dx, y, z),
                faces,
                Tol::witness(),
            );
            body
        };

        let a = declined_cube::<f64>(Tol::witness()).body;
        let b = far_cube(10.0, FaceGeometry::Declined);
        // Door 1 — a body with pending faces is not a finished body: the
        // at-rest gate that would hand it to the boolean refuses each of
        // its faces, by the session box, which bounds no face with no
        // surface described yet, so no pending face reaches a pair.
        for (what, body) in [("the declined cube", &a), ("the far declined cube", &b)] {
            let errors = crate::finish(crate::Built::of(body.clone()), Tol::witness())
                .expect_err("a body with pending faces is not a finished body");
            let mut named: Vec<_> = errors
                .iter()
                .filter_map(|e| match e {
                    crate::ValidationError::SessionBoxUncovered {
                        face,
                        cause: crate::UncoveredCause::NotDescribed,
                        ..
                    } => Some(*face),
                    _ => None,
                })
                .collect();
            named.sort();
            let mut faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
            faces.sort();
            assert!(
                named == faces && errors.len() == faces.len(),
                "{what}: every face named as not described, alone: {errors:?}"
            );
        }

        // Door 2 — the fallback's section pass, at the mechanism: two
        // certified cubes, one face of `a` re-described as a finite NURBS
        // patch whose net reaches past `b`'s near face, so its box meets
        // `b`'s. The extent scan cuts nothing in and leaves the patch to
        // the section pass, which reads a verdict on each pair it may
        // meet.
        let mut a = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let b = far_cube(10.0, FaceGeometry::Certified);
        let wall = a.faces().next().map(|(k, f)| (k, f.surface)).unwrap();
        assert!(a.describe_slot_for_tests(
            wall.1,
            crate::fixtures::patch_spanning(
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(11.0, 1.0, 1.0),
            )
        ));
        let band = Band::linear(Tol::witness()).unwrap();
        let indexed = |body| crate::face_boxes::Indexed::fresh(body, band);
        let (ia, ib) = (indexed(&a), indexed(&b));
        let (cut_ins, _) = super::sphere_extent_scan(&ia, &ib, &super::Evidence::NONE, band)
            .expect("the extent scan reads no sphere here");
        assert!(cut_ins.is_empty(), "no sphere to cut in");
        let read = super::section_pairs(
            &ia,
            &ib,
            &crate::boolean::section_table::SectionTable::default(),
            band,
            super::SectionPath::Fallback,
            super::Exempt::Nothing,
            |_, _| false,
            false,
        )
        .expect("the section pass reads the pairs");
        assert!(
            read.iter().any(|p| p.a_face == wall.0),
            "the NURBS patch's pairs with the far cube are the section pass's: {read:?}"
        );
    }

    /// The D5 descendant chase, pinned at the mechanism level (M3
    /// PR 6a): a v-on-f record whose FACE key is dead (an absorbed
    /// merge fragment — realized here with a foreign-arena key, the
    /// same dead-key shape) survives [`super::carry`] when the
    /// descendant map names its surviving fragment, and drops without
    /// the row — record loss over a live coincidence is exactly what
    /// the map exists to prevent (PR 5 review R5). The v-v lane's
    /// consumed-pair rule is pinned too: a pair fused into ONE vertex
    /// drops.
    #[test]
    fn descendant_chase_wiring() {
        use super::{Descendants, KeyView};
        use crate::ContactKind;
        use crate::boolean::{ReductionContacts, VfContact, VvContact};

        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let mut body = quad_prism(&square, 1.0, Tol::witness());
        let live_vertex = body.vertices().next().map(|(k, _)| k).unwrap();
        let live_face = body.faces().next().map(|(k, _)| k).unwrap();
        // Dead keys: arena entries removed in place (the test only
        // exercises key lookups; tier validity is irrelevant here).
        let dead_face = body.faces().map(|(k, _)| k).nth(5).unwrap();
        body.faces.remove(dead_face);
        assert!(body.get_face(dead_face).is_none(), "key is dead");

        let contacts = ReductionContacts::of_rows([crate::Cited::new(
            VfContact {
                vertex: live_vertex,
                face: dead_face,
            }
            .cells(crate::boolean::Operand::A),
            crate::Cites::decided(0),
        )]);
        // Without the descendant row: the record drops (pre-D5 loss).
        let out = found(
            &body,
            &contacts,
            [&KeyView::Direct; 2],
            &Descendants::default(),
        )
        .unwrap();
        assert!(out.is_empty());
        // With the row: the record survives, renamed to the survivor.
        let mut desc = Descendants::default();
        desc.substitute((
            crate::boolean::Cell::Face(dead_face),
            crate::boolean::Cell::Face(live_face),
        ))
        .unwrap();
        let out = found(&body, &contacts, [&KeyView::Direct; 2], &desc).unwrap();
        assert_eq!(
            out.kinds().collect::<Vec<_>>(),
            [ContactKind::VertexFace(live_vertex, live_face)]
        );

        // v-v consumed-pair rule: both sides chased into one vertex ⇒
        // the coincidence is structural now, the record drops.
        let dead_vertex = body.vertices().map(|(k, _)| k).nth(3).unwrap();
        assert_ne!(dead_vertex, live_vertex);
        body.vertices.remove(dead_vertex);
        let contacts = ReductionContacts::of_rows([crate::Cited::new(
            VvContact {
                a: dead_vertex,
                b: live_vertex,
            }
            .cells(),
            crate::Cites::decided(0),
        )]);
        let mut desc = Descendants::default();
        desc.vertices.push((dead_vertex, live_vertex)).unwrap();
        let out = found(&body, &contacts, [&KeyView::Direct; 2], &desc).unwrap();
        assert!(out.is_empty(), "fused-into-one pair is consumed");
    }

    /// **A fusion chase that ends on a key dead in the body drops the
    /// record, and a fusion the map refuses fails its absorb.** The row
    /// `(c, a)` is sound as a list, but `a` is gone from the body: both
    /// remaps drop the record. Red if a dead end refuses or keeps it, or
    /// if [`Descendants::absorb_fusions`] swallows its list's refusal of
    /// a row keeping the killed `a`.
    #[test]
    fn a_dead_end_drops_and_a_refused_fusion_fails_its_absorb() {
        use super::{Descendants, KeyView};
        use crate::boolean::{CarriedRecord, Glue, OperandRecords, ReductionContacts, VvContact};
        use crate::entity::VertexKey;

        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let mut body = quad_prism(&square, 1.0, Tol::witness());
        let keys: Vec<VertexKey> = body.vertices().map(|(k, _)| k).collect();
        let (a, b, c, partner) = (keys[0], keys[1], keys[2], keys[3]);
        body.vertices.remove(a);
        body.vertices.remove(c);
        let pair = VvContact { a: c, b: partner };
        let contacts =
            ReductionContacts::of_rows([crate::Cited::new(pair.cells(), crate::Cites::decided(0))]);
        let decls = Glue {
            records_a: OperandRecords::from_iter([CarriedRecord {
                contact: crate::Contact::of(
                    crate::boolean::Cell::Vertex(c),
                    crate::boolean::Cell::Vertex(partner),
                )
                .unwrap(),
                record: 0,
            }]),
            ..Glue::none()
        };

        let mut dead_end = Descendants::default();
        dead_end.vertices.push((c, a)).unwrap();
        let dropped = found(&body, &contacts, [&KeyView::Direct; 2], &dead_end)
            .expect("a well-ordered list remaps");
        assert!(dropped.is_empty(), "dead end: {dropped:?}");
        let carried = carried_in(&body, &decls, [&KeyView::Direct; 2], &dead_end)
            .expect("a well-ordered list remaps");
        assert!(carried.is_empty(), "carried dead end: {carried:?}");

        let mut corrupt = Descendants::default();
        corrupt.vertices.push((a, b)).unwrap();
        let mut later = super::Fusions::new(crate::lineage::LineageRows::Fusions);
        later.push((c, a)).unwrap();
        assert!(
            matches!(
                corrupt.absorb_fusions(&later),
                Err(BooleanError::LineageRow {
                    rows: crate::lineage::LineageRows::Fusions,
                    defect: crate::lineage::RowDefect::NamesRetired,
                    ..
                })
            ),
            "absorbing a row that keeps the killed a refuses"
        );
    }

    /// **An absorption row that would close a cycle refuses where it is
    /// added; a chain that ends at a dead key drops the record.** The
    /// second row names `d0`, which the first retired, so the list never
    /// holds a cycle for a chase to meet. A dead end is no corrupt
    /// record: the record left the result with its face.
    #[test]
    fn an_absorption_row_closing_a_cycle_refuses_at_append_where_a_dead_end_drops() {
        use super::{Descendants, KeyView};
        use crate::boolean::{CarriedRecord, Glue, OperandRecords, ReductionContacts, VfContact};
        use crate::entity::FaceKey;

        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let mut body = quad_prism(&square, 1.0, Tol::witness());
        let vertex = body.vertices().next().map(|(k, _)| k).unwrap();
        let keys: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let (d0, d1) = (keys[4], keys[5]);
        body.faces.remove(d0);
        body.faces.remove(d1);
        let contacts = ReductionContacts::of_rows([crate::Cited::new(
            VfContact { vertex, face: d0 }.cells(crate::boolean::Operand::A),
            crate::Cites::decided(0),
        )]);
        let remap = |desc: &Descendants| found(&body, &contacts, [&KeyView::Direct; 2], desc);

        let mut dead_end = Descendants::default();
        dead_end
            .substitute((
                crate::boolean::Cell::Face(d0),
                crate::boolean::Cell::Face(d1),
            ))
            .unwrap();
        let dropped = remap(&dead_end).expect("a chain that ends is not corrupt");
        assert!(dropped.is_empty(), "dead end: {dropped:?}");

        let mut cycle = Descendants::default();
        cycle
            .substitute((
                crate::boolean::Cell::Face(d0),
                crate::boolean::Cell::Face(d1),
            ))
            .unwrap();
        assert!(
            matches!(
                cycle.substitute((
                    crate::boolean::Cell::Face(d1),
                    crate::boolean::Cell::Face(d0)
                )),
                Err(BooleanError::LineageRow {
                    rows: crate::lineage::LineageRows::Substitutions,
                    defect: crate::lineage::RowDefect::NamesRetired,
                    key: crate::boolean::Cell::Face(k),
                }) if k == d0
            ),
            "the row back onto a retired face refuses"
        );
        assert_eq!(cycle.cells, dead_end.cells, "the list is left as it was");

        // The carried lane reads the same chase.
        let decls = Glue {
            records_a: OperandRecords::from_iter([CarriedRecord {
                contact: crate::Contact::of(
                    crate::boolean::Cell::Vertex(vertex),
                    crate::boolean::Cell::Face(d0),
                )
                .unwrap(),
                record: 0,
            }]),
            ..Glue::none()
        };
        let carry = |desc: &Descendants| carried_in(&body, &decls, [&KeyView::Direct; 2], desc);
        let carried = carry(&dead_end).expect("a chain that ends is not corrupt");
        assert!(carried.is_empty(), "carried dead end: {carried:?}");
    }

    /// **A record citing a vertex the merge pruned lands on the face
    /// that swallowed it, through the merge's REAL outcome.** The records cannot reach this point in a
    /// boolean by construction, so the row drives the rule itself with
    /// a real pruning merge instead:
    ///
    /// - A vertex the pruning deletes is a junction of the seam the
    ///   zip laid in the merged plane — a vertex interior to the other
    ///   operand's coplanar face, where its cut turns. A vertex-on-face
    ///   rest there names a vertex that bounds a piece of the cut face,
    ///   so it is structure before the merge runs.
    /// - A vertex-vertex record there names the other operand's vertex
    ///   at the same point, which the zip fuses into it too, so the
    ///   pair is one vertex and consumed.
    ///
    /// What is left for the merge to get wrong is the descendant
    /// chase: a fusion row whose survivor the pruning then deletes. So
    /// the row takes a prism whose top is split by a seam bent at an
    /// interior vertex, runs the real `merge_coplanar_faces`, absorbs
    /// its outcome into [`Descendants`] exactly as the boolean does,
    /// adds the fusion row a zip would have written into the deleted
    /// vertex, and requires a v-v record citing either key to become
    /// the other vertex resting on the kept face. Red when the merge's
    /// pruned vertices are left out of the substitution rows (the
    /// record drops) or mapped to a vertex.
    /// **Two live chords for one edge refuse.** The join's chords along
    /// an edge each hold its interior where the op drops it
    /// ([`Descendants::live`]); two live ones that are not one edge
    /// would mean two edges hold one interior. Red when the read takes
    /// the first live chord, or panics.
    #[test]
    fn two_live_chords_along_one_dropped_edge_refuse_typed() {
        use super::{Cell, Descendants, KeyView, Operand};
        use crate::entity::EdgeKey;

        let tol = Tol::witness();
        let body = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol,
        )
        .body;
        let mut edges = body.edges().map(|(k, _)| k);
        let (c1, c2) = (edges.next().unwrap(), edges.next().unwrap());
        // A key no live edge has: the dropped edge.
        let gone = EdgeKey::default();
        assert!(body.get_edge(gone).is_none());
        let one = Descendants::default().with_along([vec![(gone, c1)], Vec::new()]);
        assert_eq!(
            one.live(&body, Operand::A, &KeyView::Direct, Cell::Edge(gone))
                .unwrap(),
            Some(Cell::Edge(c1)),
            "one live chord holds the dropped edge"
        );
        let two = Descendants::default().with_along([vec![(gone, c1), (gone, c2)], Vec::new()]);
        assert!(
            matches!(
                two.live(&body, Operand::A, &KeyView::Direct, Cell::Edge(gone)),
                Err(BooleanError::JoinDesync { .. })
            ),
            "two live chords refuse typed"
        );
    }

    /// **A vertex a merge took into an edge of a piece's boundary rests on
    /// no piece, and nothing more is read to say so.** A cube's face stands
    /// for the piece a cut left of a face, one of whose sides is the edge
    /// the vertex went into; the cut's other piece was discarded. The row
    /// is structure, and it is consumed before the two operands are put in
    /// one body to read the discarded piece ([`super::Clones::joint`]).
    ///
    /// The second vertex is the control: on no boundary of the piece, so
    /// its row does read the discarded one.
    ///
    /// Red where only a vertex the result still holds is read as on the
    /// boundary. The bodies that reach this are balls the op cuts along a
    /// meridian itself (`sweep`'s `two_pips_cut_under_the_group_arm`, which
    /// counts the grafts).
    #[test]
    fn a_vertex_merged_into_a_pieces_edge_rests_on_none_without_a_graft() {
        use super::{Cell, Clones, Descendants, KeyView, Operand, place_found};
        use crate::entity::{FaceKey, VertexKey};
        use std::collections::BTreeSet;

        let body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let piece = body.faces().map(|(f, _)| f).next().unwrap();
        let bounds = |c| crate::cell::incident(&body, [c, Cell::Face(piece)]);
        let side = body
            .edges()
            .map(|(e, _)| Cell::Edge(e))
            .find(|&e| bounds(e))
            .unwrap();
        let off = body
            .vertices()
            .map(|(v, _)| Cell::Vertex(v))
            .find(|&v| !bounds(v))
            .unwrap();
        // The null keys, which no arena holds: the discarded piece, and the
        // vertex the merge took into `side`.
        let (gone, merged) = (FaceKey::default(), VertexKey::default());
        let mut desc = Descendants::default();
        desc.fragments[0].push((gone, piece)).unwrap();
        desc.cells.push((Cell::Vertex(merged), side)).unwrap();
        let (discarded, none) = (BTreeSet::from([gone]), BTreeSet::new());
        let grafted = |vertex: Cell| {
            let (joint, mints) = (std::cell::OnceCell::new(), crate::boolean::Mints::default());
            let clones = Clones {
                bodies: [&body, &body],
                mints: &mints,
                joint: &joint,
            };
            let landed = place_found(
                &body,
                (&desc, &Default::default(), [&discarded, &none]),
                [&KeyView::Direct; 2],
                [(Operand::B, vertex), (Operand::A, Cell::Face(piece))],
                (Some(0), Some(clones)),
                &mut crate::contact_records::Confirms::new(1),
                band(),
            );
            (landed.ok(), joint.get().is_some())
        };
        assert_eq!(
            grafted(Cell::Vertex(merged)),
            (Some(Vec::new()), false),
            "the merged vertex: no landing, and no graft"
        );
        assert!(
            grafted(off).1,
            "a vertex off the piece reads the discarded one"
        );
    }

    /// **A vertex a join dissolved hands its touch on another edge to the
    /// joined edge's end, where that end owns it** (C5's end rule), through
    /// its vertex group. Two bricks touch along two nearly parallel edges
    /// that cross a hundred ε from one's end, which is a tenth of ε off the
    /// other: a record of the vertex that the join took into that edge lands
    /// on its end. With the end definitely off, the two edges cross.
    ///
    /// Red where the group records the joined edge unread.
    #[test]
    fn a_dissolved_vertexs_touch_on_an_edge_is_the_joined_edges_ends() {
        use super::{Cell, Descendants};
        use crate::entity::VertexKey;
        use crate::{Contact, ContactRecords};
        use geom_core::Point3;

        let tol = Tol::witness();
        let at = |body: &crate::Body<f64>, v| {
            let q = body.get_vertex(v).unwrap().point;
            *body.get_point(q).unwrap()
        };
        let between = |body: &crate::Body<f64>, p: Point3<f64>, q: Point3<f64>| {
            let near = |v, p: Point3<f64>| (at(body, v) - p).norm() < 1e-12;
            let mut edges = body.edges().map(|(e, _)| e);
            edges
                .find(|&e| {
                    let (a, b) = body.edge_vertices(e).unwrap();
                    near(a, p) && near(b, q) || near(a, q) && near(b, p)
                })
                .unwrap()
        };
        for (off, owned) in [(0.1 * band().zero(), true), (0.1, false)] {
            // The second brick's edge starts `off` past the first's, and
            // crosses it.
            let slope = if owned { 1e-3 } else { 0.4 };
            let mut body = crate::test_support::brick((0.0, 4.0), (0.0, 1.0), (0.0, 1.0), tol);
            let outline = [(1.0, off), (1.0, -1.0), (2.0, -1.0), (2.0, off - slope)];
            let over = crate::test_support_fixtures::prism_z::<f64>(&outline, 1.0, 2.0, tol);
            crate::graft_disjoint_all_keyed(&mut body, &over.body).unwrap();
            let p = |x, y| Point3::new(x, y, 1.0);
            let on = between(&body, p(0.0, 0.0), p(4.0, 0.0));
            let joined = between(&body, p(1.0, off), p(2.0, off - slope));
            let (a, b) = body.edge_vertices(joined).unwrap();
            let end = if at(&body, a).x == 1.0 { a } else { b };
            // The vertex the join dissolved: the null key, which no arena
            // holds.
            let gone = VertexKey::default();
            let mut desc = Descendants::default();
            desc.cells
                .push((Cell::Vertex(gone), Cell::Edge(joined)))
                .unwrap();
            let records: ContactRecords = [crate::Cited::new(
                Contact::of(Cell::Vertex(gone), Cell::Edge(on)).unwrap(),
                crate::Cites::decided(0),
            )]
            .into_iter()
            .collect();
            let carried = super::carry_in_place(&body, &records, &desc, band()).unwrap();
            let holder = if owned {
                Cell::Vertex(end)
            } else {
                Cell::Edge(joined)
            };
            let want = Contact::new(&body, holder, Cell::Edge(on)).unwrap();
            let got: Vec<_> = carried.rows().iter().map(|r| r.record).collect();
            assert_eq!(got, [want], "the end {off} off");
        }
    }

    #[test]
    fn a_record_citing_a_pruned_free_end_lands_on_the_face_that_swallowed_it() {
        use super::{Cell, Descendants, KeyView, Operand};
        use crate::boolean::{ReductionContacts, VfContact, VvContact};
        use crate::construction::{MefSite, MevSite};
        use crate::entity::VertexKey;
        use crate::{Contact, ContactKind, ContactRecords};
        use geom_core::Point3;

        let tol = Tol::witness();
        let p = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)],
            0.0,
            1.0,
            tol,
        );
        let mut body = p.body;
        let corner = |body: &crate::Body<f64>, x: f64, y: f64| {
            let outer = body.get_face(p.top_face).unwrap().outer;
            let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
            else {
                panic!("the top is a cycle")
            };
            body.loop_cycle(first)
                .unwrap()
                .into_iter()
                .find(|&he| {
                    let v = body.get_half_edge(he).unwrap().start;
                    let q = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                    (q.x, q.y) == (x, y)
                })
                .unwrap()
        };
        let he1 = corner(&body, 0.0, 0.0);
        let strut = body
            .mev_line(
                MevSite::Fan { he1, he2: he1 },
                Point3::new(0.9, 0.6, 1.0),
                tol,
            )
            .unwrap();
        let he2 = corner(&body, 2.0, 2.0);
        body.mef_chord(
            MefSite::Chords {
                he1: strut.he_minus,
                he2,
            },
            tol,
        )
        .unwrap();
        let bend = strut.vertex;

        let merged = body
            .merge_coplanar_faces(tol)
            .expect("the bent seam repairs");
        let killed: Vec<VertexKey> = merged
            .groups
            .iter()
            .flat_map(|g| g.killed_vertices.iter().copied())
            .collect();
        assert_eq!(killed, vec![bend], "the bend is the pruned free end");
        assert!(body.get_vertex(bend).is_none());

        let mut desc = Descendants::default();
        desc.absorb_merge(&merged)
            .expect("the merge's rows are a lineage");
        // The row the zip writes when it fuses a coincident vertex
        // into the one the merge later deletes; the fused-in key is
        // dead (the null key, which no arena holds).
        let fused_in = VertexKey::default();
        // A floor vertex: on no boundary of the kept top.
        let survivor = body
            .vertices()
            .find(|(_, v)| body.get_point(v.point).unwrap().z == 0.0)
            .map(|(k, _)| k)
            .unwrap();
        let kept = merged.groups[0].kept;
        let face = body.faces().map(|(k, _)| k).find(|&f| f != kept).unwrap();
        // The seam edges the glue killed land on the kept face too: a
        // `(vertex, edge)` record naming one becomes the vertex resting
        // on that face. Red when the merge's killed edges get no
        // substitution row (the record drops).
        let killed_edges = &merged.groups[0].killed_edges;
        assert!(!killed_edges.is_empty(), "the glue killed the seam's edges");
        for &edge in killed_edges {
            let on_edge: ContactRecords = [crate::Cited::new(
                Contact::of(Cell::Vertex(survivor), Cell::Edge(edge)).unwrap(),
                crate::Cites::decided(0),
            )]
            .into_iter()
            .collect();
            assert_eq!(
                super::carry_in_place(&body, &on_edge, &desc, band())
                    .unwrap()
                    .kinds()
                    .collect::<Vec<_>>(),
                [ContactKind::VertexFace(survivor, kept)],
                "{edge:?}: the record lands on the kept face"
            );
        }
        desc.vertices.push((fused_in, bend)).unwrap();
        let lands = |v| desc.live(&body, Operand::A, &KeyView::Direct, Cell::Vertex(v));
        assert_eq!(
            lands(bend).unwrap(),
            Some(Cell::Face(kept)),
            "{bend:?} lands on the kept face"
        );

        let records = |v: VertexKey| {
            ReductionContacts::of_rows([
                crate::Cited::new(
                    VvContact { a: v, b: survivor }.cells(),
                    crate::Cites::decided(0),
                ),
                crate::Cited::new(
                    VfContact { vertex: v, face }.cells(crate::boolean::Operand::A),
                    crate::Cites::decided(0),
                ),
                crate::Cited::new(
                    VfContact { vertex: v, face }.cells(crate::boolean::Operand::B),
                    crate::Cites::decided(0),
                ),
            ])
        };
        let remap = |c: &ReductionContacts| {
            found(&body, c, [&KeyView::Direct; 2], &desc)
                .unwrap()
                .kinds()
                .collect::<Vec<_>>()
        };
        assert_eq!(
            lands(fused_in).unwrap(),
            Some(Cell::Face(kept)),
            "the chase through the fusion lands too"
        );
        // The pruned vertex and the key fused into it are read alike: the
        // partner rests on the face that swallowed the vertex, and the
        // chased rest is the two faces meeting at its point.
        for v in [bend, fused_in] {
            assert_eq!(
                remap(&records(v)),
                [
                    ContactKind::VertexFace(survivor, kept),
                    ContactKind::FaceFace(kept.min(face), kept.max(face)),
                ],
                "{v:?}"
            );
        }
        // The control: the same records on a live vertex carry.
        let other = body
            .vertices()
            .map(|(k, _)| k)
            .find(|&k| {
                k != survivor && Contact::new(&body, Cell::Vertex(k), Cell::Face(face)).is_ok()
            })
            .unwrap();
        assert_eq!(
            remap(&records(other)),
            [
                ContactKind::VertexVertex(other.min(survivor), other.max(survivor)),
                ContactKind::VertexFace(other, face),
            ]
        );
    }

    /// **A face pair's zip is the reassembly oracle's sequence**: the
    /// seams of brick pairs (a pierce, a corner overlap, a slot through)
    /// under every op, each zipped by `zip_seam` and, on a copy, by the
    /// splitting oracle's `reglue_pair`, which aligns the cycles by
    /// bit-equal points and runs the loopglue sequence itself. The two
    /// bodies' topology (faces, loops, half-edges, vertices) is the
    /// same, key for key. Red if `glue`'s joints or kills drift from that
    /// sequence.
    #[test]
    fn a_face_pair_zip_is_the_reassembly_oracles_sequence() {
        use super::{Joined, SweepStrategy, fused_through, through_the_join, zip_seam};
        use crate::boolean::BooleanOp;
        use crate::test_support_fixtures::brick;
        let tol = Tol::witness();
        let topology = |body: &crate::Body<f64>| {
            format!(
                "{:?}{:?}{:?}{:?}",
                body.faces, body.loops, body.half_edges, body.vertices
            )
        };
        let mut seams = 0;
        for (label, a, b) in [
            (
                "pierce",
                brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
                brick::<f64>((0.5, 1.5), (0.2, 0.8), (0.2, 0.8), tol),
            ),
            (
                "corner",
                brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
                brick::<f64>((0.5, 1.5), (0.5, 1.5), (0.5, 1.5), tol),
            ),
            (
                "slot",
                brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
                brick::<f64>((-0.5, 1.5), (0.3, 0.6), (0.4, 1.5), tol),
            ),
        ] {
            for op in [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract] {
                let decls = super::Glue::none();
                let Joined::Connected { red, connected, .. } = through_the_join(
                    op,
                    &crate::face_boxes::Indexed::fresh(&a, band()),
                    &crate::face_boxes::Indexed::fresh(&b, band()),
                    &decls,
                    SweepStrategy::Realized,
                    &super::Pass::First,
                    tol,
                )
                .unwrap() else {
                    panic!("{label} {op:?}: the op joins");
                };
                let fin = super::setopfinish(
                    op,
                    *red,
                    &connected,
                    &crate::face_boxes::Indexed::fresh(&a, band()),
                    &crate::face_boxes::Indexed::fresh(&b, band()),
                    band(),
                    tol,
                )
                .unwrap();
                let mut body = fin.body;
                let mut vertex_map = fin.vertex_map.clone();
                for &(a_face, b_face) in &fin.seams {
                    let mut oracle = body.clone();
                    crate::fixtures::reglue_pair(&mut oracle, a_face, b_face, tol);
                    let rep = zip_seam(&mut body, a_face, b_face, &vertex_map, tol).unwrap();
                    assert_eq!(
                        topology(&body),
                        topology(&oracle),
                        "{label} {op:?}: seam ({a_face:?}, {b_face:?}) zips as the oracle does"
                    );
                    vertex_map = fused_through(&vertex_map, &rep.vertex_merges);
                    seams += 1;
                }
            }
        }
        assert!(seams >= 9, "a seam per op at least: {seams}");
    }

    /// **Each zip edge row pairs a ring edge with the seam edge it lies
    /// on.** The real pipeline up to the zips, on a pierce and on a
    /// flush overlap: before each zip, every row's two edges span one
    /// segment (the same two end points). Red when a ring edge is
    /// paired with the seam edge of its own index: `align` runs `rs[j]`
    /// between the correspondents of `ob[j]`'s start and `ob[j − 1]`'s,
    /// so its segment is `ob[j − 1]`'s, and a record naming the ring
    /// edge would land on a neighbouring edge.
    #[test]
    fn every_zip_edge_row_pairs_a_ring_edge_with_the_seam_edge_it_lies_on() {
        use super::{Joined, SweepStrategy, fused_through, through_the_join, zip_seam};
        use crate::boolean::BooleanOp;
        use crate::test_support_fixtures::brick;
        let tol = Tol::witness();
        let ends = |body: &crate::Body<f64>, e: crate::entity::EdgeKey| {
            let d = body.get_edge(e).unwrap();
            let mut ps = [d.he_plus, d.he_minus].map(|h| {
                let v = body.get_half_edge(h).unwrap().start;
                let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                [p.x, p.y, p.z]
            });
            ps.sort_by(|p, q| p.partial_cmp(q).unwrap());
            ps
        };
        let near = |p: [[f64; 3]; 2], q: [[f64; 3]; 2]| {
            p.iter()
                .flatten()
                .zip(q.iter().flatten())
                .all(|(x, y)| (x - y).abs() < 1e-9)
        };
        let mut rows = 0;
        for (label, a, b) in [
            (
                "pierce",
                brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
                brick::<f64>((0.5, 1.5), (0.2, 0.8), (0.2, 0.8), tol),
            ),
            (
                "corner",
                brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
                brick::<f64>((0.5, 1.5), (0.5, 1.5), (0.5, 1.5), tol),
            ),
        ] {
            let decls = super::Glue::none();
            let Joined::Connected { red, connected, .. } = through_the_join(
                BooleanOp::Union,
                &crate::face_boxes::Indexed::fresh(&a, band()),
                &crate::face_boxes::Indexed::fresh(&b, band()),
                &decls,
                SweepStrategy::Realized,
                &super::Pass::First,
                tol,
            )
            .unwrap() else {
                panic!("{label}: the union joins");
            };
            let fin = super::setopfinish(
                BooleanOp::Union,
                *red,
                &connected,
                &crate::face_boxes::Indexed::fresh(&a, band()),
                &crate::face_boxes::Indexed::fresh(&b, band()),
                band(),
                tol,
            )
            .unwrap();
            let mut body = fin.body;
            let mut vertex_map = fin.vertex_map.clone();
            for &(a_face, b_face) in &fin.seams {
                let before = body.clone();
                let rep = zip_seam(&mut body, a_face, b_face, &vertex_map, tol).unwrap();
                assert!(
                    !rep.edge_merges.is_empty(),
                    "{label}: the zip kills ring edges"
                );
                for &(dead, kept) in &rep.edge_merges {
                    assert!(
                        near(ends(&before, dead), ends(&before, kept)),
                        "{label}: ring edge {dead:?} {:?} paired with seam edge {kept:?} {:?}",
                        ends(&before, dead),
                        ends(&before, kept)
                    );
                    rows += 1;
                }
                vertex_map = fused_through(&vertex_map, &rep.vertex_merges);
            }
        }
        assert!(
            rows >= 8,
            "two section polygons of four edges each at least: {rows}"
        );
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A margin inside the band at every ε row: its two edges'
    /// geometric mean.
    fn in_band() -> f64 {
        (band().zero() * band().escalate()).sqrt()
    }

    /// The floor `z = 0` and a unit cylinder resting on it along the
    /// `y` axis, which is their tangency ruling: `κ_rel = 1` across it.
    fn resting() -> (geom::Surface<f64>, geom::Surface<f64>, geom::Curve3<f64>) {
        let floor = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let cylinder = geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let ruling = geom::Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom::stated_direction(Vec3::new(0.0, 1.0, 0.0)),
        );
        (floor, cylinder, ruling)
    }

    /// The seam's answer over `[0, extent]` of `carrier`, in both
    /// argument orders, with its witness read smooth first (the arm the
    /// rule is asked from).
    fn both_orders(
        s1: &geom::Surface<f64>,
        s2: &geom::Surface<f64>,
        carrier: &geom::Curve3<f64>,
        (t0, t1): (f64, f64),
        extent: f64,
    ) -> [Result<super::SeamReading, super::SeamRefusal>; 2] {
        let witness = carrier.eval((t0 + t1) / 2.0);
        [(s1, s2), (s2, s1)].map(|(a, b)| {
            assert!(
                matches!(
                    seam_class(a, b, witness, extent, band()),
                    Ok(geom_brep::DihedralClass::Smooth)
                ),
                "the row's seam reads smooth at its witness"
            );
            seam_must_carry(a, b, carrier, t0, t1, extent, band())
        })
    }

    /// A seam refusal undecided at a station, worded as the describe pass
    /// words it ([`super::seam_refusal`]); any other answer, as read.
    fn worded(
        got: Result<super::SeamReading, super::SeamRefusal>,
    ) -> Result<super::SeamReading, Result<BooleanError, super::SeamRefusal>> {
        got.map_err(|refusal| match refusal {
            super::SeamRefusal::Undecided(escalation) => Ok(super::seam_refusal(escalation)),
            mixed @ super::SeamRefusal::Mixed(_) => Err(mixed),
        })
    }

    /// **A smooth seam whose bend is in band refuses as `SeamJet`, in
    /// both orders**: its stations' second-order sagitta is certifiable
    /// as neither the intrinsic tangency nor the conventional posture,
    /// so it is never stored as either (tier 3 refuses such an edge
    /// `SliverDihedral`).
    #[test]
    fn a_seam_bending_apart_in_band_refuses_as_its_second_order_decision() {
        let (floor, cylinder, ruling) = resting();
        // `κ_rel · extent² / 2` with `κ_rel = 1` and the arm the extent.
        let extent = (2.0 * in_band()).sqrt();
        for (order, got) in both_orders(&floor, &cylinder, &ruling, (0.0, extent), extent)
            .into_iter()
            .enumerate()
        {
            match worded(got) {
                Err(Ok(BooleanError::Escalated(diag)))
                    if matches!(diag.decision(), BooleanDecision::SeamJet) =>
                {
                    assert_eq!(
                        diag.predicate,
                        geom_brep::WedgeRead::SecondOrder.erased(),
                        "order {order}: the escalation is the station's sagitta"
                    )
                }
                other => panic!("order {order}: an in-band bend must refuse typed, got {other:?}"),
            }
        }
    }

    /// **A station whose first-order dihedral is in band refuses as the
    /// seam's own lever**, the rung `seam_class` gives the same reading
    /// at the witness: over an extent in band the arm cannot measure the
    /// angle.
    #[test]
    fn a_seam_whose_station_arm_is_in_band_refuses_as_the_seam_lever() {
        let (floor, cylinder, ruling) = resting();
        let extent = in_band();
        for (a, b) in [(&floor, &cylinder), (&cylinder, &floor)] {
            let got = worded(seam_must_carry(a, b, &ruling, 0.0, 1.0, extent, band()));
            assert!(
                matches!(
                    got,
                    Err(Ok(BooleanError::Escalated(asked))) if matches!(asked.decision(), BooleanDecision::LeverArm(LeverArm::Seam))
                ),
                "an in-band arm is the seam lever's refusal, got {got:?}"
            );
        }
    }

    /// **A determinate seam is intrinsic, a flush one conventional**:
    /// the resting cylinder over a unit extent bends apart definitely,
    /// and two coplanar planes split along a line bend apart not at
    /// all — exactly zero, so the conventional chord stays.
    #[test]
    fn a_determinate_seam_is_intrinsic_and_a_flush_one_conventional() {
        let (floor, cylinder, ruling) = resting();
        for (order, got) in both_orders(&floor, &cylinder, &ruling, (0.0, 1.0), 1.0)
            .into_iter()
            .enumerate()
        {
            assert!(
                matches!(got, Ok(super::SeamReading::Intrinsic)),
                "order {order}: a definite bend demands the intrinsic tangency, got {got:?}"
            );
        }
        let split = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 5.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
        };
        for (order, got) in both_orders(&floor, &split, &ruling, (0.0, 1.0), 1.0)
            .into_iter()
            .enumerate()
        {
            assert!(
                matches!(got, Ok(super::SeamReading::Conventional)),
                "order {order}: coplanar planes keep the conventional chord, got {got:?}"
            );
        }
    }

    /// **A corner at every station maps to the seam's typed refusal, with
    /// no stations.** What this row shows is the mapping: the floor and a
    /// plane through its ruling at 45° read a corner at every station
    /// (and at the witness too, so the describe pass's smooth arm would
    /// not ask these surfaces). The arm asks the rule of a seam it read
    /// smooth at the witness, which is not a station on every carrier (a
    /// line's is its vertices' midpoint); where such a seam reads a corner
    /// at every station, this is the refusal it gets, as the
    /// smooth-premise doors refuse it, rather than a panic.
    #[test]
    fn a_corner_at_every_station_maps_to_the_seams_typed_refusal() {
        let (floor, _, ruling) = resting();
        let s = std::f64::consts::FRAC_1_SQRT_2;
        let tilted = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(s, 0.0, s),
                Vec3::new(0.0, 1.0, 0.0),
            ),
        };
        for (a, b) in [(&floor, &tilted), (&tilted, &floor)] {
            let got = seam_must_carry(a, b, &ruling, 0.0, 1.0, 1.0, band());
            assert!(
                matches!(got, Err(super::SeamRefusal::Mixed(None))),
                "a corner at every station refuses typed, got {got:?}"
            );
        }
    }

    /// A torus (`R = 2`, `r = 1`) about `z`, its bitangent plane, and the
    /// Villarceau circle they share through the plane's point of
    /// tangency, which is the circle's `θ = 0`: the plane touches the
    /// torus there and crosses it everywhere else on the circle.
    fn villarceau() -> (geom::Surface<f64>, geom::Surface<f64>, geom::Curve3<f64>) {
        let (big, r) = (2.0_f64, 1.0_f64);
        let (sin, cos) = (r / big, (1.0 - (r / big).powi(2)).sqrt());
        let torus = geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
        };
        let normal = Vec3::new(sin, 0.0, -cos);
        let bitangent = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), normal, Vec3::new(0.0, 1.0, 0.0)),
        };
        let center = Point3::new(0.0, r, 0.0);
        let touch = Point3::new(big - r * sin, 0.0, r * cos);
        let circle = geom::Curve3::circle(
            center,
            normal,
            geom_core::Size::fixture(big),
            (touch - center) / big,
        );
        for i in 0..geom_brep::CERT_SAMPLES {
            let p = circle.eval(geom_brep::sample_param(-1.0, 1.0, i));
            let on = |s: &geom::Surface<f64>| geom_brep::implicit_residual(s, p).abs() < 1e-12;
            assert!(
                on(&torus) && on(&bitangent),
                "the circle lies on both surfaces at {p:?}"
            );
        }
        (torus, bitangent, circle)
    }

    /// **A seam smooth at its witness and a corner at a station refuses
    /// as a mixed seam, in both orders**, on [`villarceau`]'s arc a
    /// radian either side of the tangency. Each station's jet read off a
    /// smooth join measures a transverse direction tangent to the first
    /// surface alone, so the per-station sagitta reads definitely
    /// positive in both orders here, at values that differ with the
    /// order; the rule reads the corner first-order instead, and the
    /// stations disagreeing bracket a point no station read in band, so
    /// the seam is certifiable as neither (D2).
    #[test]
    fn a_seam_smooth_at_its_witness_and_a_corner_at_a_station_refuses_as_mixed() {
        let (torus, bitangent, arc) = villarceau();
        let span = (-1.0, 1.0);
        assert!(
            matches!(
                seam_class(&torus, &bitangent, arc.eval(span.0), 1.0, band()),
                Ok(geom_brep::DihedralClass::Transverse)
            ),
            "the arc's end is a corner"
        );
        for (a, b) in [(&torus, &bitangent), (&bitangent, &torus)] {
            assert_eq!(
                geom_brep::must_carry_over_edge(
                    a,
                    b,
                    &arc,
                    span.0,
                    span.1,
                    geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
                    band()
                ),
                geom_brep::MustCarryVerdict::Mixed(geom_brep::MixedStations::Class {
                    transverse: 3,
                    smooth: 4
                }),
                "the stations beside the tangency read a corner, the one at it smooth"
            );
        }
        for (order, got) in both_orders(&torus, &bitangent, &arc, span, 1.0)
            .into_iter()
            .enumerate()
        {
            assert!(
                matches!(
                    got,
                    Err(super::SeamRefusal::Mixed(Some(
                        geom_brep::MixedStations::Class {
                            transverse: 3,
                            smooth: 4
                        }
                    )))
                ),
                "order {order}: a seam that is a corner somewhere refuses as mixed, got {got:?}"
            );
        }
    }

    /// **A station whose wedge is in band refuses as `SeamWedge`, even
    /// behind a station that reads a corner.** [`villarceau`]'s arc over
    /// a span short enough that the stations beside the tangency open a
    /// wedge in band while those further out read definitely
    /// transverse: the stations read corner, corner, in band, smooth,
    /// in band, corner, corner. Tier 3 classifies every station and
    /// refuses an in-band one `SliverDihedral` wherever it sits, so the
    /// seam is never stored as either description; a walk that answered
    /// from the first station would keep it conventional.
    #[test]
    fn an_in_band_wedge_behind_a_corner_refuses_as_the_seam_wedge() {
        let (torus, bitangent, arc) = villarceau();
        let extent = geom_core::test_support::fixture_lever(1.0);
        // The wedge's margin, `sin θ` levered over the folded arm, at
        // the arc's `t`: linear in `t` beside the tangency.
        let wedge = |t: f64| {
            let p = arc.eval(t);
            let n = |s: &geom::Surface<f64>| geom_brep::implicit_gradient(s, p).normalize();
            n(&torus).cross(n(&bitangent)).norm()
                * geom_brep::folded_lever(&torus, &bitangent, p, extent).length()
        };
        let slope = wedge(1e-4) / 1e-4;
        // The stations sit a quarter of the half-span apart: the inner
        // two read 0.7 of the band's escalation edge, the next 1.4.
        let half = 4.0 * 0.7 * band().escalate() / slope;
        let span = (-half, half);
        let classes: Vec<_> = (1..geom_brep::CERT_SAMPLES - 1)
            .map(|i| {
                let p = arc.eval(geom_brep::sample_param(span.0, span.1, i));
                match geom_brep::classify_dihedral(
                    &torus,
                    &bitangent,
                    p,
                    geom_brep::ReachBounds::exact(extent),
                    band(),
                ) {
                    Ok(geom_brep::Dihedral::Corner(_)) => 'T',
                    Ok(geom_brep::Dihedral::Tangent(_)) => 'S',
                    Err(_) => 'E',
                }
            })
            .collect();
        assert_eq!(
            classes.iter().collect::<String>(),
            "TTESETT",
            "the fixture's stations (half-span {half:e})"
        );
        for (a, b) in [(&torus, &bitangent), (&bitangent, &torus)] {
            let verdict = geom_brep::must_carry_over_edge(
                a,
                b,
                &arc,
                span.0,
                span.1,
                geom_brep::ReachBounds::exact(extent),
                band(),
            );
            assert!(
                matches!(
                    verdict,
                    geom_brep::MustCarryVerdict::InBand(escalation)
                        if escalation.rung() == geom_brep::MustCarryRung::Wedge
                ),
                "an in-band wedge anywhere escalates, got {verdict:?}"
            );
        }
        for (order, got) in both_orders(&torus, &bitangent, &arc, span, extent.length())
            .into_iter()
            .enumerate()
        {
            assert!(
                matches!(
                    worded(got),
                    Err(Ok(BooleanError::Escalated(asked))) if matches!(asked.decision(), BooleanDecision::SeamWedge)
                ),
                "order {order}: the in-band wedge refuses as the seam's wedge, got {got:?}"
            );
        }
    }

    /// **The rebuild's smooth arm decides through [`must_carry_reading`]
    /// — the verdict [`seam_must_carry`] words — and spells no
    /// second-order reading of its own**, so the rows above, which call
    /// the helper, speak for the boolean's seams: a loop inlined back
    /// into `describe_edges` reds here.
    #[test]
    fn the_smooth_seam_arm_routes_through_the_must_carry_rule() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/describe.rs");
        let source = test_utils::source::code_only(&std::fs::read_to_string(path).unwrap());
        let start = source
            .find("fn describe_edges")
            .expect("the rebuild's description pass");
        let body = &source[start..start + source[start..].find("\n}\n").expect("its end")];
        assert_eq!(
            body.matches("must_carry_reading(").count(),
            1,
            "the smooth arm asks the rule once"
        );
        for spelling in [
            "tangent_jet",
            geom_brep::WedgeRead::SecondOrder.key(),
            "must_carry_over_edge",
            "Margin::sagitta",
            "lever_arm(",
            "decide(",
        ] {
            assert!(
                !body.contains(spelling),
                "describe_edges spells `{spelling}` beside the rule"
            );
        }
    }

    /// **The kept faces' boundaries are the merge door's, not this
    /// worklist's.** For a merge outcome that kept one face and skipped
    /// nothing, the boolean's description worklist over no seam edges
    /// is empty: the door re-describes a kept face's boundary before it
    /// returns, and the boolean does not describe it a second time.
    #[test]
    fn the_description_worklist_carries_no_kept_boundary() {
        let prism = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            Tol::witness(),
        );
        let kept = prism.side_faces[0];
        let mut merged = crate::merge_faces::MergeCoplanarOutcome::default();
        merged.groups.push(crate::merge_faces::MergedGroup {
            kept,
            absorbed: Vec::new(),
            killed_edges: Vec::new(),
            rings_made: Vec::new(),
            killed_vertices: Vec::new(),
        });
        assert_eq!(
            crate::describe::boundary_edges(&prism.body, [kept]).len(),
            4,
            "the kept wall has four boundary edges for the worklist to leave out"
        );
        assert!(
            super::describe_worklist(&prism.body, &[], &merged).is_empty(),
            "the boolean's worklist holds none of the kept face's boundary"
        );
    }

    /// **A boundary edge both of whose sides are listed is walked once**,
    /// so the describer is handed it once.
    #[test]
    fn a_boundary_edge_between_two_listed_faces_is_listed_once() {
        let prism = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            Tol::witness(),
        );
        let faces = [prism.side_faces[0], prism.side_faces[1]];
        let edges = crate::describe::boundary_edges(&prism.body, faces);
        assert_eq!(
            edges.len(),
            7,
            "two quads sharing one edge: 4 + 4 - 1 = {edges:?}"
        );
        assert_eq!(
            edges.iter().filter(|&&(face, _)| face == faces[1]).count(),
            3,
            "the shared edge is listed with the first face that holds it"
        );
    }

    /// **The door's refusal comes back to the boolean as the boolean's
    /// own**: every refusal the describer can raise, worded by the merge
    /// door and handed through `BooleanError`'s
    /// `From<MergeCoplanarError>`, is the very `BooleanError` the
    /// boolean's own description pass raises for it.
    #[test]
    fn a_kept_boundary_refusal_comes_back_as_the_booleans_own() {
        use crate::merge_faces::{DescribeRefusal, EdgeDescribeFailure};
        use geom_brep::{MustCarryEscalation, MustCarryRung};
        let (kept, strut) = (
            crate::entity::FaceKey::default(),
            crate::entity::EdgeKey::default(),
        );
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let diag = geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value((band.zero() * band.escalate()).sqrt()),
            band,
            predicate: geom_brep::WedgeRead::Arm.erased(),
            terminal_sliver: false,
        };
        let text = BooleanError::from(crate::merge_faces::MergeCoplanarError::of_kept_boundary(
            &[(kept, strut)],
            DescribeRefusal::undecided(strut, MustCarryEscalation::at(MustCarryRung::Bend, diag)),
        ))
        .render(geom_brep::recourse::Reading::Build);
        assert!(
            text.contains("seam") && !text.contains("kept face"),
            "the boolean words it as its own seam's: {text}"
        );
        let mut every = vec![
            DescribeRefusal::undecided(strut, MustCarryEscalation::at(MustCarryRung::Arm, diag)),
            DescribeRefusal::undecided(strut, MustCarryEscalation::at(MustCarryRung::Wedge, diag)),
            DescribeRefusal::undecided(strut, MustCarryEscalation::at(MustCarryRung::Bend, diag)),
        ];
        let residual = crate::euler::EulerOpError::DescriptionUncertified {
            edge: crate::EdgeSubject::Minted,
            error: geom_brep::CertifyError::ResidualExceeded {
                check: geom_brep::CertCheck::SurfaceResidual {
                    surface: crate::geometry::SurfaceKey::default(),
                },
                sample: 8,
                margin: geom_core::MarginDiag::value(3.0 * band.escalate()),
            },
        };
        for failure in [
            EdgeDescribeFailure::NotWalkable,
            EdgeDescribeFailure::Intersection,
            EdgeDescribeFailure::Tangency,
            EdgeDescribeFailure::Chart,
        ] {
            every.push(DescribeRefusal::failed(strut, failure));
            for fitted in [false, true] {
                every.push(DescribeRefusal::refused(
                    strut,
                    failure,
                    residual.clone(),
                    fitted,
                ));
            }
        }
        every.push(DescribeRefusal::off_face(strut, diag));
        for described in every {
            let worded = crate::merge_faces::MergeCoplanarError::of_kept_boundary(
                &[(kept, strut)],
                described.clone(),
            );
            assert_eq!(
                format!("{:?}", BooleanError::from(worded)),
                format!("{:?}", super::of_describe(described.clone())),
                "{described:?} passes through as the boolean's own"
            );
        }
    }

    /// **An attachment refusal at the describe pass tells its own
    /// story, the same at both doors.** A line chord's residual against
    /// one of its faces read in band (the near-tangent census's 12
    /// witnesses, `sweep`'s `near_tangent_pierce_poses`) is the input's,
    /// ending in the lever. The witness's residual, a definite miss, a
    /// circle's residual in band and any other refusal are the kernel's,
    /// ending in the defect ending with the check, the sample and the miss
    /// and no arena key; a fitted carrier's ends as the certification's
    /// table gives it.
    #[test]
    fn a_describe_refusal_carries_its_certification() {
        use crate::euler::EulerOpError;
        use crate::merge_faces::{EdgeDescribeFailure, MergeCoplanarError};
        use geom_brep::{CertCheck, CertifyError};
        use geom_core::{KERNEL_DEFECT_ENDING, KERNEL_LIMIT_RECOURSE, MarginDiag};
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let (edge, face, surface) = (
            crate::entity::EdgeKey::default(),
            crate::entity::FaceKey::default(),
            crate::geometry::SurfaceKey::default(),
        );
        let line = geom::Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        );
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let fitted = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
                vec![1.0, 1.0],
            )
            .unwrap(),
        ));
        let in_band = geom_core::Indeterminate {
            margin: MarginDiag::value(band.zero() * (1.0 + 5e-8)),
            band,
            predicate: geom_brep::CertifyRead::OnSurface2.erased(),
            terminal_sliver: false,
        };
        let certification = |error| EulerOpError::DescriptionUncertified {
            edge: crate::EdgeSubject::Minted,
            error,
        };
        let escalated = |check| {
            certification(CertifyError::Escalated {
                check,
                sample: 8,
                cause: in_band,
            })
        };
        let definite = certification(CertifyError::ResidualExceeded {
            check: CertCheck::SurfaceResidual { surface },
            sample: 8,
            margin: MarginDiag::value(3e-8),
        });
        // Each door's text, the merge door's first.
        let said = |carrier: &geom::Curve3<f64>, cause| {
            let refusal = super::of_attachment(
                edge,
                EdgeDescribeFailure::Intersection,
                carrier.kind(),
                cause,
            );
            let merged = MergeCoplanarError::of_kept_boundary(&[(face, edge)], refusal.clone());
            let own = super::of_describe(refusal);
            assert_eq!(
                format!("{:?}", BooleanError::from(merged.clone())),
                format!("{own:?}"),
                "the merge door's refusal comes back as the boolean's own"
            );
            (merged.render(geom_brep::recourse::Reading::Build), own)
        };
        let lever = "Recourse: move the geometry so each edge and vertex that meets a face lies \
                     clearly on it or clearly off it, and an edge that ends on it leaves it at a \
                     clear angle";

        let (merged, err) = said(&line, escalated(CertCheck::SurfaceResidual { surface }));
        assert!(
            matches!(
                err,
                BooleanError::Escalated(diag) if matches!(diag.decision(), BooleanDecision::EdgeOnFaces) && diag.reading() == in_band
            ),
            "a line chord read in band of its face is the edge's reading: {err:?}"
        );
        assert_eq!(
            err.render(geom_brep::recourse::Reading::Build),
            format!(
                "whether an edge of the result lies on both faces it bounds is undecided: {}. \
                 {lever}",
                in_band.payload()
            ),
            "the Boolean: the decision's one sentence, ending in the lever alone"
        );
        assert_eq!(
            merged,
            format!(
                "whether an edge of a face the merge keeps lies on both faces it bounds is \
                 undecided: {}. {lever}",
                in_band.payload()
            ),
            "the merge door: the same reading and lever"
        );

        let undescribed = |payload: &str, ending: &str| {
            (
                format!(
                    "merge_coplanar_faces: kept face {face}'s boundary edge {edge} cannot \
                     be re-described against the two faces it now lies between: its two faces' \
                     intersection does not certify on its curve ({payload}). The body is \
                     untouched. {ending}"
                ),
                format!(
                    "an edge of the result cannot be described against the two faces it lies \
                     between: its two faces' intersection does not certify on its curve \
                     ({payload}). {ending}"
                ),
            )
        };
        let witness_payload = format!(
            "the witness point's residual against one of the edge's surfaces at sample 8 \
             escalated: {}",
            in_band.payload()
        );
        let miss_payload = "the residual against one of the edge's surfaces at sample 8 is \
                            3e-8, definitely past the tolerance";
        let surface_payload = format!(
            "the residual against one of the edge's surfaces at sample 8 escalated: {}",
            in_band.payload()
        );
        for (label, carrier, cause, payload, ending) in [
            (
                "the witness's residual, an exact construction",
                &line,
                escalated(CertCheck::WitnessSurfaceResidual { surface }),
                witness_payload.as_str(),
                KERNEL_DEFECT_ENDING,
            ),
            (
                "a definite miss",
                &line,
                definite,
                miss_payload,
                KERNEL_DEFECT_ENDING,
            ),
            (
                "a circle read in band, a construction whose own error the band may hold",
                &circle,
                escalated(CertCheck::SurfaceResidual { surface }),
                surface_payload.as_str(),
                KERNEL_DEFECT_ENDING,
            ),
            (
                "a fitted carrier read in band, the fit's limit",
                &fitted,
                escalated(CertCheck::SurfaceResidual { surface }),
                surface_payload.as_str(),
                KERNEL_LIMIT_RECOURSE,
            ),
        ] {
            let (merged, err) = said(carrier, cause);
            let text = err.render(geom_brep::recourse::Reading::Build);
            assert!(
                matches!(err, BooleanError::EdgeUndescribed { .. }),
                "{label}: {err:?}"
            );
            assert_eq!(
                (merged, text.clone()),
                undescribed(payload, ending),
                "{label}"
            );
            assert!(!text.contains("Key("), "{label}: no arena key: {text}");
        }
    }

    /// **The `Approx` arm asks after the BALL, not the sphere face**
    /// (`ball_out_of_reach`). The face here keeps a small cap of its
    /// sphere near the north pole; the brick inside the ball near the
    /// south pole is clear of any honest reach of that cap and still
    /// in the ball, which is where the escape it guards runs. So it is
    /// reached, face by face, whatever the cap's own reach. A brick past
    /// the ball on the diagonal, inside the ball's world box, is parted
    /// by the narrow phase. Asking after the face instead, the inside
    /// brick reads apart the day a sphere face's reach is tighter than
    /// its ball.
    #[test]
    fn the_approx_arm_asks_whether_the_ball_reaches_the_face() {
        use super::ball_out_of_reach;
        use crate::boxes;
        use crate::test_support::brick;
        let tol = geom_core::Tol::witness();
        let band = Band::linear(tol).unwrap();
        let pad = boxes::sweep_pad(band);
        // The operators' chords, not described as intersections, so the
        // cap's carrier can be swapped for the sphere's.
        let mut capped = crate::Body::<f64>::new();
        crate::test_support::prism_ops(
            &mut capped,
            &[(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)],
            (0.9, 0.98),
            Point3::new,
            crate::test_support::FaceGeometry::Certified,
            tol,
        );
        let top = capped
            .faces()
            .map(|(f, _)| f)
            .find(|&f| {
                crate::face_normal::face_outward_normal(&capped, f).is_some_and(|n| n.vec().z > 0.5)
            })
            .unwrap();
        capped
            .set_face_surface(
                top,
                crate::construction::FaceSurface::New {
                    surface: geom::Surface::Sphere {
                        frame: geom::Frame::new(
                            Point3::new(0.0, 0.0, 0.0),
                            geom_core::Vec3::new(0.0, 0.0, 1.0),
                            geom_core::Vec3::new(1.0, 0.0, 0.0),
                        ),
                        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        let &geom::Surface::Sphere { frame, radius, .. } =
            capped.proven_face(top).expect_described()
        else {
            panic!("the cap's carrier is the sphere");
        };
        let center = frame.origin();
        let ball_box = boxes::centred_box(center, radius.get(), pad);
        for (what, (x, y, z), reached) in [
            (
                "inside the ball, off the cap",
                ((-0.1, 0.1), (-0.1, 0.1), (-0.9, -0.7)),
                true,
            ),
            (
                "past the ball on the diagonal",
                ((0.8, 0.9), (0.8, 0.9), (0.8, 0.9)),
                false,
            ),
        ] {
            let other = brick::<f64>(x, y, z, tol);
            // Each brick its own cell: the axes are read off this pair.
            let axes = crate::separating::OperandAxes::new();
            for (yf, _) in other.faces() {
                let face_box = boxes::face_box(&other, yf, pad, band);
                assert!(face_box.overlaps(&ball_box), "{what}: the boxes overlap");
                assert_eq!(
                    ball_out_of_reach(
                        (&other, yf, &face_box),
                        (center, radius.get(), &ball_box),
                        axes.of(&capped, &other, band),
                        pad,
                        band,
                    ),
                    Some(!reached),
                    "{what}: face {yf:?}"
                );
            }
        }
    }

    /// **The sphere extent scan answers `ContainError`'s reachable
    /// refusals typed, on the face's own operand.** It runs on operands
    /// AT REST: a refusal the face door owns is carried whole with the
    /// face and the operand facing the sphere's — decided, not
    /// forwarded — and only a lone-vertex loop, which the gate's tier 2
    /// rules out, stays a kernel-bug claim.
    #[test]
    fn extent_scan_refusals_name_the_faces_operand() {
        use crate::boolean::Operand;
        use crate::contain::ContainError;
        use crate::entity::{FaceKey, LoopKey};
        use crate::solid_contain::PointInSolidError;
        let key = |n: u64| slotmap::KeyData::from_ffi((1 << 32) | n);
        let (face, lk) = (FaceKey::from(key(7)), LoopKey::from(key(9)));
        for (sphere_is, face_is) in [(Operand::A, Operand::B), (Operand::B, Operand::A)] {
            for e in [
                ContainError::LoopUnreadable(lk),
                ContainError::RayExhausted(lk),
                ContainError::Curved(PointInSolidError::CorruptFace { face }),
            ] {
                let got = super::extent_scan_refusal(e.clone(), sphere_is, face);
                assert!(
                    matches!(
                        &got,
                        BooleanError::PointInFaceRefused { operand, face: f, refusal }
                            if *operand == face_is && *f == face && *refusal == e
                    ),
                    "sphere on {sphere_is:?}: {e:?} answered {got:?}"
                );
            }
        }
        assert!(
            matches!(
                super::extent_scan_refusal(ContainError::EmptyLoop(lk), Operand::A, face),
                BooleanError::ClassificationInvariant { .. }
            ),
            "a lone-vertex loop past the gate is a kernel bug"
        );
    }

    /// **A seam whose two readings disagree aborts the Boolean as a
    /// kernel defect, through the seam's own reading.** A sphere and a
    /// cylinder of one radius about one axis, read along a meridian
    /// circle that lies on the sphere and leaves the cylinder past its
    /// equator: the stations read a corner where the contact reader reads
    /// a touch over the carrier ([`geom_brep::MixedStations::Contrary`]).
    /// The must-carry reading the describe pass takes refuses it, and the
    /// Boolean's wording of that refusal ([`super::of_describe`]) is a
    /// kernel fault that ends with no recourse. Red where a decided
    /// disagreement reads as a seam the kernel cannot span, or offers the
    /// mixed seam's move of the operands.
    #[test]
    fn a_seam_off_its_carrier_aborts_as_two_readings_that_disagree() {
        let frame = || {
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            )
        };
        let sphere = geom::Surface::Sphere {
            frame: frame(),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let cylinder = geom::Surface::Cylinder {
            frame: frame(),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let meridian = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let extent = (2.0 * in_band()).sqrt();
        let got = super::seam_must_carry(
            &sphere,
            &cylinder,
            &meridian,
            core::f64::consts::FRAC_PI_2,
            0.0,
            extent,
            band(),
        );
        let Err(super::SeamRefusal::Mixed(Some(stations))) = got else {
            panic!("the seam's two readings disagree, got {got:?}");
        };
        assert_eq!(
            stations,
            geom_brep::MixedStations::Contrary { crossing: false },
            "the stations' corner against the reader's touch"
        );
        let error = super::of_describe(crate::merge_faces::DescribeRefusal::Mixed {
            edge: crate::entity::EdgeKey::default(),
            stations: Some(stations),
        });
        assert!(
            matches!(error, BooleanError::MixedSeam { .. }),
            "a mixed seam, not one the kernel cannot span: {error:?}"
        );
        assert_eq!(error.refusal(), Err(geom_core::ladder::Aborts));
        let message = error.render(geom_brep::recourse::Reading::Build);
        assert!(
            message.contains("the two readings disagree")
                && message.ends_with(geom_core::KERNEL_DEFECT_ENDING),
            "{message}"
        );
        for word in ["undecided", "could not be read", "Recourse", "move"] {
            assert!(!message.contains(word), "{word}: {message}");
        }
    }
}

/// **`sphere_extent_scan`: a torn surface panics**, where it read as a
/// face that is no sphere; **the face boundary walks
/// panic on a ring link that does not resolve**, where they stepped
/// over it.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_hop_rows {
    use super::*;
    use crate::entity::GeomRef;
    use crate::live::OPERATORS_KEEP_LINKS;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};

    #[test]
    fn the_extent_scan_panics_on_a_torn_surface() {
        let band = Band::linear(Tol::witness()).unwrap();
        let cube = || crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let (mut a, b) = (cube(), cube());
        assert!(
            {
                let (a, b) = (Indexed::fresh(&a, band), Indexed::fresh(&b, band));
                let (r, _) = sphere_extent_scan(&a, &b, &Evidence::NONE, band).unwrap();
                r.is_empty()
            },
            "two cubes carry no sphere"
        );
        let (face, fd) = a.faces().next().map(|(k, d)| (k, d.clone())).unwrap();
        a.surfaces.remove(fd.surface);
        let named = format!(
            "{}'s surface names {}",
            EntityId::Face(face),
            GeomRef::Surface(fd.surface)
        );
        assert_torn_op_panics(
            "sphere_extent_scan",
            &mut a,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |a| {
                let (a, b) = (Indexed::fresh(a, band), Indexed::fresh(&b, band));
                sphere_extent_scan(&a, &b, &Evidence::NONE, band).map(|(r, _)| r.len())
            },
        );
    }

    #[test]
    fn the_face_boundary_walks_panic_on_a_torn_ring_link() {
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let face = body.faces().next().map(|(k, _)| k).unwrap();
        let far = bvh::Aabb {
            min_x: 10.0,
            min_y: 10.0,
            min_z: 10.0,
            max_x: 11.0,
            max_y: 11.0,
            max_z: 11.0,
        };
        let circle = crate::separating::Item::Circle(crate::separating::Circle {
            frame: geom::Frame::new(
                Point3::new(10.5, 10.5, 10.5),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: 0.5,
        });
        let band = Band::linear(Tol::witness()).unwrap();
        assert!(
            !face_boundary_meets(&body, face, (circle, &far), &[], 0.0, band),
            "a far box"
        );
        assert!(!has_lone_vertex(&body, face), "a cube face has none");
        assert_eq!(faces_by_vertex(&body).len(), 8, "eight corners");
        let named = crate::review_d18::tear_ring(&mut body, face);
        let premise = [named.as_str(), ROW_FOUR, OPERATORS_KEEP_LINKS];
        assert_torn_op_panics("face_boundary_meets", &mut body, &premise, |b| {
            face_boundary_meets(b, face, (circle, &far), &[], 0.0, band)
        });
        assert_torn_op_panics("has_lone_vertex", &mut body, &premise, |b| {
            has_lone_vertex(b, face)
        });
        assert_torn_op_panics("faces_by_vertex", &mut body, &premise, |b| {
            faces_by_vertex(b).len()
        });
    }
}

#[cfg(test)]
mod from_computed_rows {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::overlap_reach;
    use crate::revalue_pin::S;
    use geom_core::Real;

    /// **The reach is the meet of the two faces' covers, within the
    /// band, read in the body's scalar**: built at `Sym<f64>` from two
    /// corner sets the parameter moves, its centre and radius re-value
    /// to the `p1` build's own bits, and none is laundered through an
    /// `f64` box. Two unit cubes overlapping in `[0.5, 1]` along `x`
    /// read the overlap's ball, centre `(0.75, 0.5, 0.5)` and radius
    /// `0.75` widened by the sweep's pad. One face with no cover leaves
    /// the other's ball; both leave no ball. Red where the reach is read
    /// off the two `f64` boxes, or off one face's cover alone, or where a
    /// refusal poisons the meet.
    #[test]
    fn the_reach_is_the_covers_meet_in_the_bodys_scalar() {
        use geom::cover::Cover;
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let pad = crate::boxes::sweep_pad(band);
        let found = crate::revalue_pin::revalued([1.0, 1.0 + 1.0e-3], |_, p| {
            let cube = |lo: S, hi: S| {
                Cover::points(vec![
                    geom_core::Point3::new(lo, lo, lo),
                    geom_core::Point3::new(hi, hi, hi),
                ])
                .unwrap()
            };
            let half = S::from_f64(0.5);
            let two = S::from_f64(2.0);
            let reach =
                overlap_reach::<S>(&Ok(cube(S::zero(), p)), &Ok(cube(half * p, two * p)), band);
            let ball = reach.ball();
            vec![ball.center().x, ball.radius()]
        });
        assert_eq!(found.laundered, 0, "{found:?}");
        assert_eq!(found.kept, 2, "{found:?}");
        let brick = |x0: f64, x1: f64| {
            Cover::points(vec![
                geom_core::Point3::new(x0, 0.0, 0.0),
                geom_core::Point3::new(x1, 1.0, 1.0),
            ])
            .unwrap()
            .convex()
        };
        let cube = brick(0.0, 1.0);
        let met = overlap_reach::<f64>(&Ok(cube.clone()), &Ok(brick(0.5, 1.5)), band).ball();
        assert!(
            (met.center().x - 0.75).abs() < 1e-15 && (met.radius() - (0.75 + pad)).abs() < 1e-15,
            "the overlap's ball within the band: {met:?}"
        );
        let uncovered = || {
            Err(crate::cover::FaceUncovered::of_carrier(
                geom::cover::Uncovered::new(
                    geom::cover::Entity::Surface(geom::SurfaceKind::Plane),
                    geom::cover::Unknown::Unbounded,
                ),
            ))
        };
        let one = overlap_reach::<f64>(&Ok(cube.clone()), &uncovered(), band).ball();
        assert!(
            one.center().x == 0.5 && (one.radius() - (0.75f64.sqrt() + pad)).abs() < 1e-15,
            "one face uncovered: the other's ball, {one:?}"
        );
        let none = overlap_reach::<f64>(&uncovered(), &uncovered(), band).ball();
        assert!(none.radius().is_nan(), "both uncovered: no ball");
    }
}

/// **Rows for [`place_found`] on a divided face**, each through
/// [`carry_in_place`] on a 2×2×1 prism whose top face a diagonal chord
/// divides, with the division logged as a fragment row. The record's
/// vertex is a lone vertex ([`Body::mvfs`](crate::construction::Construct::mvfs)) set where the row needs it,
/// so it bounds no piece and only the placement decides.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod found_on_a_divided_face {
    use super::{Cell, Descendants, carry_in_place};
    use crate::Body;
    use crate::boolean::BooleanError;
    use crate::construction::{MefSite, MevSite};
    use crate::entity::{FaceKey, VertexKey};
    use crate::{Contact, ContactKind, ContactRecords};
    use geom_core::{Band, Point3, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The prism, its top face (the key piece, holding the corner
    /// `(0, 2)`) and the piece the chord walls off (holding `(2, 0)`).
    fn divided() -> (Body<f64>, FaceKey, FaceKey) {
        let tol = Tol::witness();
        let p = crate::test_support_fixtures::prism_z::<f64>(
            &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)],
            0.0,
            1.0,
            tol,
        );
        let mut body = p.body;
        let corner = |body: &Body<f64>, x: f64, y: f64| {
            let outer = body.get_face(p.top_face).unwrap().outer;
            let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
            else {
                panic!("the top is a cycle")
            };
            body.loop_cycle(first)
                .unwrap()
                .into_iter()
                .find(|&he| {
                    let v = body.get_half_edge(he).unwrap().start;
                    let q = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                    (q.x, q.y) == (x, y)
                })
                .unwrap()
        };
        let (he1, he2) = (corner(&body, 0.0, 0.0), corner(&body, 2.0, 2.0));
        let made = body.mef_chord(MefSite::Chords { he1, he2 }, tol).unwrap();
        (body, p.top_face, made.face)
    }

    /// Whether `face` holds the top's point `(x, y)`.
    fn holds(body: &Body<f64>, face: FaceKey, x: f64, y: f64) -> bool {
        super::piece_reading(
            body,
            face,
            Point3::new(x, y, 1.0),
            band(),
            super::DoorInBand::Containment,
        )
        .is_ok_and(|r| matches!(r, super::PieceRead::In))
    }

    /// A lone vertex at `(x, y, z)`.
    fn lone(body: &mut Body<f64>, x: f64, y: f64, z: f64) -> VertexKey {
        body.mvfs(Point3::new(x, y, z), geom_brep::FaceSense::ALONG)
            .unwrap()
            .vertex
    }

    /// `vertex` recorded resting on `top`, carried with `top`'s division
    /// logged as `rows`.
    fn carried(
        body: &Body<f64>,
        vertex: VertexKey,
        top: FaceKey,
        rows: Vec<(FaceKey, FaceKey)>,
    ) -> Result<Vec<ContactKind>, BooleanError> {
        let records: ContactRecords = [crate::Cited::new(
            Contact::of(Cell::Vertex(vertex), Cell::Face(top)).unwrap(),
            crate::Cites::decided(0),
        )]
        .into_iter()
        .collect();
        let mut divisions =
            crate::lineage::FaceDivisions::new(crate::lineage::LineageRows::FaceDivisions);
        for row in rows {
            divisions.push(row).unwrap();
        }
        let desc = Descendants::default().with_fragments([divisions.clone(), divisions]);
        carry_in_place(body, &records, &desc, band()).map(|r| r.kinds().collect())
    }

    /// A vertex inside the walled-off piece lands on it, not on the
    /// key piece. Red when the record follows the key.
    #[test]
    fn an_interior_rest_lands_on_the_piece_that_holds_it() {
        let (mut body, top, other) = divided();
        let (x, y) = if holds(&body, other, 1.5, 0.5) {
            (1.5, 0.5)
        } else {
            (0.5, 1.5)
        };
        assert!(
            holds(&body, other, x, y),
            "the fixture's walled-off piece holds ({x}, {y})"
        );
        let v = lone(&mut body, x, y, 1.0);
        assert_eq!(
            carried(&body, v, top, vec![(other, top)]).unwrap(),
            [ContactKind::VertexFace(v, other)]
        );
    }

    /// A vertex on the chord meets the edge both pieces share, and no
    /// piece's interior: the record lands on the chord, which the
    /// division minted between the pieces. Red when the placement reads
    /// the pieces alone (the record drops) or counts a piece's boundary
    /// as holding (two pieces would hold it).
    #[test]
    fn a_rest_on_the_dividing_chord_lands_on_the_chord() {
        let (mut body, top, other) = divided();
        let v = lone(&mut body, 1.0, 1.0, 1.0);
        let chord = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                crate::readback::edge_sides(&body, e).is_ok_and(|s| {
                    let (f0, f1) = s.faces();
                    [f0, f1] == [top, other] || [f1, f0] == [top, other]
                })
            })
            .expect("the chord between the pieces");
        assert_eq!(
            carried(&body, v, top, vec![(other, top)]).unwrap(),
            [ContactKind::VertexEdge(v, chord)]
        );
    }

    /// A vertex whose margin from the top's plane is in band cannot be
    /// read by the census's confirm, and the placement refuses it,
    /// naming the pair. Red when an in-band margin is read as off the
    /// plane, or as on it.
    #[test]
    fn a_rest_in_band_of_the_plane_refuses_unread() {
        let (mut body, top, other) = divided();
        let v = lone(&mut body, 1.5, 0.5, 1.0 + 3.0 * band().zero());
        let got = carried(&body, v, top, vec![(other, top)]);
        assert!(
            matches!(
                got,
                Err(BooleanError::CarryRefused {
                    refusal: crate::CarryRefusal::Unread {
                        cells: [Cell::Vertex(u), Cell::Face(_)],
                        ..
                    },
                    ..
                }) if u == v
            ),
            "{got:?}"
        );
    }

    /// A lone-vertex ring bounds no area and is a point of its piece's
    /// boundary, so the piece is read past it and holds the rest. Red
    /// where the face door refused the whole piece as a lone loop.
    #[test]
    fn a_lone_ring_leaves_its_piece_read() {
        let tol = Tol::witness();
        let (mut body, top, other) = divided();
        let (x, y) = if holds(&body, other, 1.5, 0.5) {
            (1.5, 0.5)
        } else {
            (0.5, 1.5)
        };
        // A strut from a corner of `other` into it, killed: its far end
        // is stranded as a lone-vertex ring of `other`.
        let outer = body.get_face(other).unwrap().outer;
        let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("the piece is a cycle")
        };
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: first,
                    he2: first,
                },
                Point3::new((x + 1.0) / 2.0, (y + 1.0) / 2.0, 1.0),
                tol,
            )
            .unwrap();
        body.kemr(strut.he_plus, strut.he_minus).unwrap();
        let v = lone(&mut body, x, y, 1.0);
        let got = carried(&body, v, top, vec![(other, top)]);
        assert!(
            matches!(
                got.as_deref(),
                Ok([ContactKind::VertexFace(held, piece)]) if *held == v && *piece == other
            ),
            "the piece holds the vertex: {got:?}"
        );
    }

    /// A vertex a later stage took, as the join takes one: the record's
    /// vertex is killed, and its interior is held now by an edge that
    /// lies in the walled-off piece (the bottom edge of a small prism
    /// standing on that piece, grafted in as a second shell). The record
    /// lands on the edge and the piece it lies in, not on the key piece.
    /// Red when the face of a taken vertex's row is read by its key.
    #[test]
    fn a_taken_vertexs_row_lands_on_the_piece_its_edge_lies_in() {
        let tol = Tol::witness();
        let (mut body, top, other) = divided();
        assert!(
            holds(&body, other, 1.5, 0.5),
            "the walled-off piece holds the x > y half"
        );
        let stand = crate::test_support_fixtures::prism_z::<f64>(
            &[(1.2, 0.2), (1.8, 0.2), (1.8, 0.8)],
            1.0,
            1.5,
            tol,
        );
        let solid = body.solids().next().unwrap().0;
        crate::graft::graft_solids_disjoint(&mut body, &[solid], &stand.body).unwrap();
        let at = |p: Point3<f64>, x: f64, y: f64| (p.x, p.y, p.z) == (x, y, 1.0);
        let edge = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let d = body.get_edge(e).unwrap();
                let ends = [d.he_plus, d.he_minus].map(|h| {
                    let v = body.get_half_edge(h).unwrap().start;
                    *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
                });
                (at(ends[0], 1.2, 0.2) && at(ends[1], 1.8, 0.2))
                    || (at(ends[1], 1.2, 0.2) && at(ends[0], 1.8, 0.2))
            })
            .expect("the stand's edge along y = 0.2 on the top's plane");
        let taken = body
            .mvfs(Point3::new(1.5, 0.2, 1.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        body.kvfs(taken.solid).unwrap();
        let records: ContactRecords = [crate::Cited::new(
            Contact::of(Cell::Vertex(taken.vertex), Cell::Face(top)).unwrap(),
            crate::Cites::decided(0),
        )]
        .into_iter()
        .collect();
        let mut divisions =
            crate::lineage::FaceDivisions::new(crate::lineage::LineageRows::FaceDivisions);
        divisions.push((other, top)).unwrap();
        let mut desc = Descendants::default();
        desc.substitute((Cell::Vertex(taken.vertex), Cell::Edge(edge)))
            .unwrap();
        let desc = desc.with_fragments([divisions.clone(), divisions]);
        assert_eq!(
            carry_in_place(&body, &records, &desc, band())
                .unwrap()
                .kinds()
                .collect::<Vec<_>>(),
            [ContactKind::EdgeFace(edge, other)]
        );
    }

    /// **A found row on a face only a cut-in divided is not divided
    /// again.** The row names a face of the re-cut operand, which the
    /// cut-in had already divided before the reduction read it: it lands
    /// by lineage, unread, as on a kept face. The vertex touches neither
    /// piece, so a reading refuses it, as it does where the same division
    /// is the join's. Red where a found row reads the cut-ins' divisions
    /// ([`super::Keys::Recut`]).
    #[test]
    fn a_found_row_on_a_face_a_cut_in_divided_lands_unread() {
        let (mut body, top, other) = divided();
        let v = lone(&mut body, 0.5, 1.5, 3.0);
        let records: ContactRecords = [crate::Cited::new(
            Contact::of(Cell::Vertex(v), Cell::Face(top)).unwrap(),
            crate::Cites::decided(0),
        )]
        .into_iter()
        .collect();
        let mut cut = super::ChartCuts::default();
        cut.divisions.push((other, top));
        let cuts = [cut, super::ChartCuts::default()];
        let desc = Descendants::default().with_cut_ins(&cuts);
        assert_eq!(
            carry_in_place(&body, &records, &desc, band())
                .unwrap()
                .kinds()
                .collect::<Vec<_>>(),
            [ContactKind::VertexFace(v, top)],
            "a cut-in's division: the row lands by lineage"
        );
        let got = carried(&body, v, top, vec![(other, top)]);
        assert!(
            matches!(got, Err(BooleanError::CarryRefused { .. })),
            "the join's division: the row is read and refused, got {got:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_seam_rows {
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol};

    use super::DescribeRefusal;
    use crate::{Body, EdgeKey, FaceKey};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn spline((ku, kv): (KnotVector, KnotVector), control: Vec<Point3<f64>>) -> geom::Surface<f64> {
        let n = control.len();
        geom::Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, vec![1.0; n]).unwrap(),
        ))
    }

    fn linear() -> KnotVector {
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap()
    }

    fn quadratic() -> KnotVector {
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
    }

    /// The bilinear chart through the four corners, `u` from `o` along
    /// `du`, `v` along `dv`.
    fn flat(o: [f64; 3], du: [f64; 3], dv: [f64; 3]) -> geom::Surface<f64> {
        let at = |a: f64, b: f64| {
            Point3::new(
                o[0] + a * du[0] + b * dv[0],
                o[1] + a * du[1] + b * dv[1],
                o[2] + a * du[2] + b * dv[2],
            )
        };
        let control = vec![at(0.0, 0.0), at(0.0, 1.0), at(1.0, 0.0), at(1.0, 1.0)];
        spline((linear(), linear()), control)
    }

    /// The flat top `z = 1`, `u` along `x` and `v` along `y`.
    fn flat_top() -> geom::Surface<f64> {
        flat([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0])
    }

    /// A biquadratic top on the same unit square, its boundary rows the
    /// square's sides, whose middle control point drops under the `y = 0`
    /// side: along that side it leaves flat at the two corners and turns
    /// to stand vertical at the middle.
    fn turning_top() -> geom::Surface<f64> {
        let mut control = Vec::new();
        for (i, x) in [0.0, 0.5, 1.0].into_iter().enumerate() {
            for (j, y) in [0.0, 0.5, 1.0].into_iter().enumerate() {
                control.push(if (i, j) == (1, 1) {
                    Point3::new(x, -0.5, 1.4)
                } else {
                    Point3::new(x, y, 1.0)
                });
            }
        }
        spline((quadratic(), quadratic()), control)
    }

    /// The unit cube with its top on `top` and its `y = 0` side on a flat
    /// spline chart, and the two faces and the edge they share.
    fn two_spline_faces(top: geom::Surface<f64>) -> (Body<f64>, [FaceKey; 2], EdgeKey) {
        let cube = crate::test_support_fixtures::prism::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            1.0,
            Tol::witness(),
        );
        let mut body = cube.body;
        let side = cube.side_faces[0];
        for (face, surface) in [
            (cube.top_face, top),
            (
                side,
                flat([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ),
        ] {
            body.set_face_surface_unvouched_for_tests(
                face,
                crate::euler::FaceSurface::New {
                    surface,
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        }
        let faces = [cube.top_face, side];
        let edge = body
            .edges()
            .map(|(e, _)| e)
            .find(|&e| {
                let sides = crate::readback::edge_sides_of(&body, e, body.get_edge(e).unwrap());
                let (a, b) = sides.faces();
                faces.contains(&a) && faces.contains(&b) && a != b
            })
            .expect("the top's edge on the side");
        (body, faces, edge)
    }

    /// The seam reading of `edge`, each face read as `describe_edges`
    /// reads it, its curve read through `curve`.
    fn reading(
        body: &Body<f64>,
        edge: EdgeKey,
    ) -> Result<geom_brep::DihedralClass, crate::pcurves::SeamUnread> {
        let sides = crate::readback::edge_sides_of(body, edge, body.get_edge(edge).unwrap());
        let surface = |side: crate::readback::EdgeSide| body.get_surface(side.surface).unwrap();
        let curve = body.stored_curve(edge).unwrap();
        let face = |side: crate::readback::EdgeSide| {
            crate::pcurves::seam_face(body, side.half_edge, surface(side), Some(curve), band())
                .unwrap()
        };
        crate::pcurves::seam_reading(
            [face(sides.plus), face(sides.minus)],
            curve.mid_point(),
            None,
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
        )
    }

    /// **A seam between two spline faces reads its dihedral**: each
    /// face's normal is its chart's at the edge's pcurve on it, so the
    /// cube's top edge between two flat spline faces reads transverse,
    /// where the two carriers' implicit forms read no arm.
    #[test]
    fn a_seam_between_two_spline_faces_reads_transverse() {
        let (body, _, edge) = two_spline_faces(flat_top());
        assert_eq!(
            reading(&body, edge),
            Ok(geom_brep::DihedralClass::Transverse),
            "the spline seam"
        );
        let sides = crate::readback::edge_sides_of(&body, edge, body.get_edge(edge).unwrap());
        let surface = |side: crate::readback::EdgeSide| body.get_surface(side.surface).unwrap();
        let analytic = geom_brep::classify_dihedral(
            surface(sides.plus),
            surface(sides.minus),
            body.stored_curve(edge).unwrap().mid_point(),
            geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
        );
        assert!(
            matches!(analytic, Err(e) if e.diag().predicate == geom_brep::WedgeRead::Arm.erased()),
            "the carriers' implicit forms: {analytic:?}"
        );
    }

    /// **The normal is read at the witness's own parameter**: along the
    /// `y = 0` side the turning top leaves flat at the corners, a corner
    /// against the side, and stands vertical at the middle, tangent to it.
    /// The seam reads smooth at the witness, the middle of the edge's
    /// interval; read at either end of the interval, it would read
    /// transverse.
    #[test]
    fn the_seam_is_read_at_its_witness_on_a_turning_chart() {
        let (body, _, edge) = two_spline_faces(turning_top());
        assert_eq!(
            reading(&body, edge),
            Ok(geom_brep::DihedralClass::Smooth),
            "tangent at the witness"
        );
        let top = turning_top();
        let chart = top.spline_chart().unwrap();
        let normal = |u: f64| {
            let j = chart.ders(u, 0.0);
            j.du.cross(j.dv).normalize()
        };
        assert!(
            normal(0.0).z > 0.9 && normal(1.0).z > 0.9,
            "flat at the corners: {:?} {:?}",
            normal(0.0),
            normal(1.0)
        );
    }

    /// **A seam between two spline faces reads the same class on the
    /// reverted body.** `Body::revert` flips both faces' `sense` and
    /// reverses the edge's half-edges; the dihedral's class is read from
    /// `|n₁ × n₂|` alone (`geom_brep::SeamFace` carries no sense), so the
    /// reverted seam reads the original's class: transverse on the flat
    /// top, smooth at the turning top's witness. The reading reverses
    /// with the body's material, not with its class.
    #[test]
    fn a_seam_between_two_spline_faces_reads_its_class_reverted() {
        for (top, want) in [
            (flat_top(), geom_brep::DihedralClass::Transverse),
            (turning_top(), geom_brep::DihedralClass::Smooth),
        ] {
            let (body, faces, edge) = two_spline_faces(top);
            let reverted = body.revert().unwrap();
            assert!(
                faces
                    .iter()
                    .all(|&f| (!reverted.get_face(f).unwrap().sense).same_sense()),
                "both reverted faces are sense-false"
            );
            assert_eq!(reading(&body, edge), Ok(want), "as built");
            assert_eq!(reading(&reverted, edge), Ok(want), "reverted");
        }
    }

    /// **A null edge is refused unplaced**: a null edge minted at the
    /// cube's corner between the two spline faces has no carrier and no
    /// image to read either face at, and the describer says so rather than
    /// placing it. Placed, it would stop at its arm, its zero-length chord
    /// giving the wedge no reach.
    #[test]
    fn a_null_edge_between_two_spline_faces_is_refused_unplaced() {
        let (mut body, [top, side], edge) = two_spline_faces(flat_top());
        let he_of = |body: &Body<f64>, face: FaceKey| {
            let e = body.get_edge(edge).unwrap();
            [e.he_plus, e.he_minus]
                .into_iter()
                .find(|&h| {
                    let l = body.get_half_edge(h).unwrap().parent_loop;
                    body.get_loop(l).unwrap().face == face
                })
                .unwrap()
        };
        let (on_top, on_side) = (he_of(&body, top), he_of(&body, side));
        let corner = body.get_half_edge(on_top).unwrap().start;
        let leaving = |body: &Body<f64>, he: crate::entity::HalfEdgeKey| {
            let h = body.get_half_edge(he).unwrap();
            if h.start == corner { he } else { h.next }
        };
        let (he1, he2) = (leaving(&body, on_top), leaving(&body, on_side));
        let null = body
            .mev_null(
                crate::euler::MevSite::Fan { he1, he2 },
                crate::null::NewVertexSide::Above,
            )
            .unwrap();
        let got =
            crate::describe::describe_edges(&mut body, [null.edge], &[], band(), Tol::witness());
        assert_eq!(
            got,
            Err(DescribeRefusal::failed(
                null.edge,
                crate::merge_faces::EdgeDescribeFailure::Unplaced
            )),
            "the null edge"
        );
    }
}

#[cfg(test)]
mod join_row_rows {
    //! **[`join_rows`]**: a class Zero the join acted on between two
    //! input edges is one [`crate::DecisionSite::CarrierJoin`] row naming
    //! both, `gone` first, at its margin; one between two pieces of one
    //! input edge, or onto an edge the op minted, is none. The ledger is
    //! one brick's clone as operand A's, B absent from the result.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::collections::BTreeSet;

    use geom_core::{MarginDiag, Tol};

    use super::{Incidence, KeyView, Ledger, join_rows};
    use crate::boolean::{Cell, EdgeSplit, Mints, Operand};
    use crate::edge_join::ClassZero;
    use crate::lineage::{LineageRows, Minted};

    fn band() -> geom_core::Band {
        geom_core::Band::linear(Tol::witness()).unwrap()
    }

    fn ledger(a: &crate::Body<f64>, mints: Mints) -> Ledger {
        Ledger {
            discovered: Default::default(),
            carried: [Vec::new(), Vec::new()],
            pending: Vec::new(),
            pierced: Vec::new(),
            mints,
            recorded: Vec::new(),
            glued: Vec::new(),
            incidence: [
                Incidence::of(a, &BTreeSet::new(), a, &[]),
                Incidence::default(),
            ],
            copies: Operand::BOTH.map(|o| Minted::new(LineageRows::NullEdgeCopies(o))),
        }
    }

    #[test]
    fn a_join_of_two_input_edges_is_one_row_and_of_one_edges_pieces_none() {
        let tol = Tol::witness();
        let a = crate::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let edges: Vec<_> = a.edges().map(|(e, _)| e).collect();
        let (e1, e2) = (edges[0], edges[1]);
        let views = [&KeyView::Direct, &KeyView::Absent];
        let desc = super::Descendants::default();
        let (a, desc) = (&a, &desc);
        let read = |ledger: Ledger| {
            super::ReadBack::new(move |c| super::output_input_end(c, &ledger, views, desc, [a, a]))
        };
        let margin = MarginDiag::value(2e-10);
        let zero = |gone, kept| ClassZero { gone, kept, margin };

        let rows = join_rows(&[zero(e1, e2)], &read(ledger(a, Mints::default())));
        let [row] = rows.as_slice() else {
            panic!("one row for one join of two input edges, got {rows:?}");
        };
        assert_eq!(
            row.cells,
            [e1, e2].map(|e| crate::RowCell::edge(Operand::A, e)),
            "the row names both input edges, gone first"
        );
        assert_eq!(
            (row.relation, row.site, row.margin),
            (
                crate::Relation::SameOriented,
                crate::DecisionSite::CarrierJoin,
                margin
            ),
            "one carrier continuing, at the join's site and the readings' margin"
        );

        // `e2` as a piece the reduction split off `e1`: one input edge.
        let mut mints = Mints::default();
        mints
            .push(EdgeSplit {
                operand: Operand::A,
                parent: e1,
                vertex: a.vertices().next().unwrap().0,
                child: e2,
                by: Cell::Face(a.faces().next().unwrap().0),
            })
            .unwrap();
        assert!(
            join_rows(&[zero(e1, e2)], &read(ledger(a, mints))).is_empty(),
            "two pieces of one input edge are one construction: no row"
        );

        // An edge no operand's clone holds: one the op minted after it.
        let mut later = a.clone();
        let (t0, t1) = later
            .get_curve_geom(later.get_edge(e2).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap()
            .params();
        let minted =
            crate::construction::Construct::split_edge(&mut later, e2, 0.5 * (t0 + t1), tol)
                .unwrap()
                .new_edge;
        assert!(
            !edges.contains(&minted),
            "the split mints a key A's clone does not hold"
        );
        assert!(
            join_rows(&[zero(e1, minted)], &read(ledger(a, Mints::default()))).is_empty(),
            "an edge the op minted names no input cell: no row"
        );
    }

    /// **The joins after the parting read its mints through the op's one
    /// read-back** ([`super::Remerge::fold`]): a class Zero the merge after
    /// the parting joined, `gone` an edge the parting minted along input
    /// edge `e2` (its twin, here a key the clone never held) and `kept`
    /// input edge `e1`, is no row while the read-back holds no parting
    /// lineage, and is the row `[e2, e1]` once the parting has written
    /// the twin's ([`super::ReadBack::minted_edge`]). No suite fixture
    /// reaches a class Zero in the merge after a parting, so the fold is
    /// pinned here. *Breaks if* the fold reads its class Zeros by any
    /// reader but the one the parting wrote into.
    #[test]
    fn the_joins_after_the_parting_read_its_twin_as_the_edge_it_parted() {
        let tol = Tol::witness();
        let a = crate::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let edges: Vec<_> = a.edges().map(|(e, _)| e).collect();
        let (e1, e2) = (edges[0], edges[1]);
        let mut later = a.clone();
        let (t0, t1) = later
            .get_curve_geom(later.get_edge(e2).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap()
            .params();
        let twin = crate::construction::Construct::split_edge(&mut later, e2, 0.5 * (t0 + t1), tol)
            .unwrap()
            .new_edge;
        let views = [&KeyView::Direct, &KeyView::Absent];
        let desc = super::Descendants::default();
        let l = ledger(&a, Mints::default());
        let mut read_back =
            super::ReadBack::new(|c| super::output_input_end(c, &l, views, &desc, [&a, &a]));
        let margin = MarginDiag::value(2e-10);
        let fold = |read_back: &super::ReadBack<_>| {
            let remerge = super::Remerge {
                made: super::Remade::Merged(Default::default()),
                class_zeros: vec![ClassZero {
                    gone: twin,
                    kept: e1,
                    margin,
                }],
            };
            let first = (
                Default::default(),
                super::output_substitutions(&[], &Default::default(), &[], &[]).unwrap(),
                Vec::new(),
            );
            let mut rows = Vec::new();
            super::Remerge::fold(Some(remerge), first, &mut rows, read_back).unwrap();
            rows
        };
        assert!(
            fold(&read_back).is_empty(),
            "before the parting writes its twin, the twin reads back to no input edge: no row"
        );
        read_back.minted_edge((twin, e2)).unwrap();
        let rows = fold(&read_back);
        let [row] = rows.as_slice() else {
            panic!("one row once the twin reads back as the edge it parted, got {rows:?}");
        };
        assert_eq!(
            row.cells,
            [e2, e1].map(|e| crate::RowCell::edge(Operand::A, e)),
            "the twin reads as the input edge it was parted from, gone first"
        );
    }

    /// **A row on a piece that a cut split off an edge names the edge**, in each
    /// list that names an operand's edges, and a row on the cut's own edge goes.
    /// The lists stay sorted, and two rows that a split alone told apart are one.
    #[test]
    fn a_row_on_a_split_edge_names_the_edge_it_was_split_from() {
        use super::ChartCuts;
        use crate::boolean::{EdgePieceClass, RimChord, SharedRim, SideCode};
        let tol = Tol::witness();
        let body = crate::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let edges: Vec<_> = body.edges().map(|(e, _)| e).collect();
        let [rim, half, cut, other] = edges[..4] else {
            unreachable!("a brick has twelve edges")
        };
        let (v, _) = body.vertices().next().unwrap();
        let faces: Vec<_> = body.faces().map(|(f, _)| f).collect();
        let cuts = [
            ChartCuts {
                divisions: vec![(faces[1], faces[0])],
                edges: vec![cut],
                arc_splits: vec![(v, half, rim)],
                ..ChartCuts::default()
            },
            ChartCuts::default(),
        ];
        let class = |operand, edge, starts| EdgePieceClass {
            operand,
            vertex: v,
            edge,
            starts,
            class: SideCode::Out,
        };
        let chord = |operand, edge| RimChord {
            operand,
            edge,
            chord: other,
        };
        let (a, b) = (Operand::A, Operand::B);
        let mut naming = super::BooleanNaming {
            // B's own `half` is no piece of a cut.
            edge_classes: vec![
                class(a, rim, true),
                class(a, half, false),
                class(a, cut, true),
                class(b, half, true),
            ],
            shared_rims: vec![
                SharedRim { a: rim, b: other },
                SharedRim { a: half, b: other },
                SharedRim { a: cut, b: other },
            ],
            rim_chords: vec![chord(a, half), chord(a, cut), chord(b, half)],
            ..super::BooleanNaming::default()
        };
        super::name_the_inputs_edges(&mut naming, &cuts);
        let mut classes = vec![
            class(a, rim, false),
            class(a, rim, true),
            class(b, half, true),
        ];
        classes.sort_unstable();
        assert_eq!(naming.edge_classes, classes);
        assert_eq!(naming.shared_rims, [SharedRim { a: rim, b: other }]);
        assert_eq!(naming.rim_chords, [chord(a, rim), chord(b, half)]);
    }

    /// **The parting's read-back takes each mint to the input cell it
    /// came from** ([`super::output_input_end`]): a chord the join minted
    /// along an input edge reads as that edge, a fragment of an input
    /// face as that face; an edge the clone minted on no input edge is
    /// [`super::Unspelled::Minted`], and a key no clone and no lineage
    /// holds [`super::Unspelled::Lineage`]. *Breaks if* an arm drops its
    /// lineage or reads a minted edge as a lineage gap.
    #[test]
    fn the_read_back_takes_each_mint_to_its_input_cell() {
        use super::{Descendants, Unspelled, output_input_end};
        use crate::lineage::FaceDivisions;
        let tol = Tol::witness();
        let a = crate::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let e1 = a.edges().next().unwrap().0;
        let f1 = a.faces().next().unwrap().0;
        // An edge a clone of A minted by a split whose mint the reduction
        // did not record, and a face key A does not hold: each stands for
        // a cell a later stage minted.
        let mut clone = a.clone();
        let (t0, t1) = clone
            .get_curve_geom(clone.get_edge(e1).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap()
            .params();
        let chord =
            crate::construction::Construct::split_edge(&mut clone, e1, 0.5 * (t0 + t1), tol)
                .unwrap()
                .new_edge;
        let fresh = crate::test_support_fixtures::brick_with_fresh_keys::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            tol,
        );
        let fragment = fresh
            .faces()
            .map(|(f, _)| f)
            .find(|&f| a.get_face(f).is_none())
            .expect("the premise: a fresh face key A does not hold");
        assert!(
            a.get_edge(chord).is_none(),
            "the premise: A does not hold the split's edge"
        );
        let views = [&KeyView::Direct, &KeyView::Absent];
        let l = ledger(&a, Mints::default());
        let read = |cell, desc: &Descendants| output_input_end(cell, &l, views, desc, [&a, &a]);

        let along = Descendants::default().with_along([vec![(e1, chord)], Vec::new()]);
        assert_eq!(
            read(Cell::Edge(chord), &along),
            Ok((Operand::A, Cell::Edge(e1))),
            "a chord the join minted along an input edge reads as that edge"
        );
        assert_eq!(
            read(Cell::Edge(chord), &Descendants::default()),
            Err(Unspelled::Lineage),
            "without the join's row, a key the ledger's clone does not hold is a lineage gap"
        );

        let mut divisions = FaceDivisions::new(LineageRows::FaceDivisions);
        divisions.push((fragment, f1)).unwrap();
        let fragments = Descendants::default()
            .with_fragments([divisions, FaceDivisions::new(LineageRows::FaceDivisions)]);
        assert_eq!(
            read(Cell::Face(fragment), &fragments),
            Ok((Operand::A, Cell::Face(f1))),
            "a fragment of an input face reads as that face"
        );

        // The same edge where the ledger's clone holds it: minted.
        let mut l = ledger(&a, Mints::default());
        l.incidence[0] = Incidence::of(&clone, &BTreeSet::new(), &clone, &[]);
        assert_eq!(
            output_input_end(
                Cell::Edge(chord),
                &l,
                views,
                &Descendants::default(),
                [&a, &a]
            ),
            Err(Unspelled::Minted),
            "an edge the clone holds and no input does is minted"
        );
    }

    /// **A division that turns on a pair of edges that does not read
    /// refuses the record that asked, by its own index**: the section runs
    /// inside a face or along its boundary by whether another edge between
    /// its two points runs its path, and neither is taken where that is
    /// not known. The pair that does not read is a section edge and a key
    /// the clone does not hold. A copy that does read, bounding another
    /// face, settles it whatever did not, in either order. A record that
    /// names no divided face reads no pair.
    ///
    /// Mutants: the unread pair taken as another path, red: the chord is
    /// named inside the face. The copy's answer taken only where every
    /// pair reads, red: the last assertions refuse.
    #[test]
    fn a_division_that_does_not_read_refuses_the_record_that_asks_for_it() {
        use super::{Interior, PathUnread, carried, place_found};
        use crate::CarryRefusal;
        use crate::boolean::{BooleanError, Cites, RefusedRow};
        use crate::{Backing, EdgeKey};
        let a =
            crate::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
        let mut edges = a.edges().map(|(e, _)| e);
        let (e, copy, dead) = (
            edges.next().unwrap(),
            edges.next().unwrap(),
            EdgeKey::default(),
        );
        let mut faces = a.faces().map(|(f, _)| f);
        let (f, other) = (faces.next().unwrap(), faces.next().unwrap());
        let v = Cell::Vertex(a.vertices().next().unwrap().0);
        // `e` a section edge inside `f`, by the faces beside it alone, with
        // `there` on its two points.
        let section = |there: &[EdgeKey]| Incidence {
            edge: [(e, vec![f]), (copy, vec![other])].into(),
            section: [(
                Cell::Edge(e),
                there.iter().map(|&t| Cell::Edge(t)).collect(),
            )]
            .into(),
            ..Default::default()
        };
        let chords = |incidence: &Incidence| {
            let interior = Interior {
                incidence,
                clone: &a,
                band: band(),
            };
            interior.chords(&[f])
        };
        assert_eq!(chords(&section(&[e])), Ok(vec![Cell::Edge(e)]));
        assert_eq!(chords(&section(&[e, dead])), Err(PathUnread));
        assert_eq!(chords(&section(&[e, dead, copy])), Ok(Vec::new()));
        assert_eq!(chords(&section(&[e, copy, dead])), Ok(Vec::new()));

        // The join's record settles the pair no curve reads: `dead` along
        // `e`, `e` along it, or both along a third edge. One along another
        // edge says nothing of the pair.
        let by_record = |rows: &[(EdgeKey, EdgeKey)]| {
            let mut i = section(&[e, dead]);
            i.along = rows.iter().map(|&(edge, chord)| (chord, edge)).collect();
            let got = chords(&i);
            let read = i.paths.borrow().len();
            (got, read)
        };
        for rows in [
            vec![(e, dead)],
            vec![(dead, e)],
            vec![(copy, e), (copy, dead)],
        ] {
            assert_eq!(by_record(&rows), (Ok(Vec::new()), 0), "{rows:?}");
        }
        assert_eq!(by_record(&[(copy, dead)]), (Err(PathUnread), 1));

        // A chord split since the join made it has no row.
        let along =
            |b: &crate::Body<f64>| Incidence::of(b, &BTreeSet::new(), b, &[(e, copy)]).along;
        assert_eq!(along(&a), [(copy, e)].into(), "a whole chord");
        let mut cut = a.clone();
        cut.split_edge(copy, 0.5, Tol::witness()).unwrap();
        assert_eq!(along(&cut), Default::default(), "a chord cut in two");

        let views = [&KeyView::Direct, &KeyView::Absent];
        let (none, desc) = (BTreeSet::new(), super::Descendants::default());
        // The operand's record 5 of a vertex and the face.
        let on = |c: Cell| {
            let mut l = ledger(&a, Mints::default());
            l.incidence[0] = section(&[e, dead]);
            let cites = Cites::one(Backing::Carried {
                input: Operand::A.input(),
                record: 5,
            });
            l.carried[0].push(([v, c], cites));
            let out = carried(
                &a,
                &l,
                views,
                &desc,
                ([&none, &none], [&a, &a]),
                &mut Vec::new(),
                band(),
            );
            (out.map(|_| ()), l.incidence[0].paths.borrow().len())
        };
        let (got, read) = on(Cell::Face(f));
        assert_eq!(read, 1, "the one pair is read");
        assert!(
            matches!(
                got,
                Err(BooleanError::CarryRefused {
                    row: RefusedRow::Carried(Operand::A),
                    refusal: CarryRefusal::DivisionUnread { record: 5, cell },
                }) if cell == Cell::Face(f)
            ),
            "the operand's record: {got:?}"
        );
        assert_eq!(on(Cell::Edge(copy)).1, 0, "an edge's record reads no pair");

        // The reduction's third row, on the face the join divided.
        let mut divisions = crate::lineage::FaceDivisions::new(LineageRows::FaceDivisions);
        divisions.push((other, f)).unwrap();
        let desc = super::Descendants::default().with_fragments([
            divisions,
            crate::lineage::FaceDivisions::new(LineageRows::FaceDivisions),
        ]);
        let incidence = [section(&[e, dead]), Incidence::default()];
        let got = place_found(
            &a,
            (&desc, &incidence, [&none, &none]),
            [&KeyView::Direct; 2],
            [(Operand::B, v), (Operand::A, Cell::Face(f))],
            (Some(2), None),
            &mut crate::contact_records::Confirms::new(1),
            band(),
        );
        assert!(
            matches!(
                got,
                Err(BooleanError::CarryRefused {
                    row: RefusedRow::Found,
                    refusal: CarryRefusal::DivisionUnread { record: 2, cell },
                }) if cell == Cell::Face(f)
            ),
            "the reduction's row: {got:?}"
        );
    }

    /// **A chord the boolean minted reads as no input edge**: the
    /// pierce union's reduction, through the join, holds the chords its
    /// insertion minted in each clone, and its ledger is taken there
    /// (`boolean_pipeline`). Every clone edge reads back to an edge its
    /// input holds or to none, and the chords to none.
    #[test]
    fn a_chord_the_boolean_minted_reads_as_no_input_edge() {
        use super::{Joined, SweepStrategy, through_the_join};
        let tol = Tol::witness();
        let brick = |x, y, z| crate::test_support::brick::<f64>(x, y, z, tol);
        let band = geom_core::Band::linear(tol).unwrap();
        let a = brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        let b = brick((0.5, 1.5), (0.2, 0.8), (0.2, 0.8));
        let Joined::Connected {
            red,
            connected,
            decls,
            ..
        } = through_the_join(
            crate::boolean::BooleanOp::Union,
            &crate::face_boxes::Indexed::fresh(&a, band),
            &crate::face_boxes::Indexed::fresh(&b, band),
            &super::super::Glue::none(),
            SweepStrategy::Realized,
            &super::Pass::First,
            tol,
        )
        .unwrap()
        else {
            panic!("the pierce union joins");
        };
        let scaffold: [BTreeSet<_>; 2] = [
            connected.completed.iter().map(|p| p.a_face).collect(),
            connected.completed.iter().map(|p| p.b_face).collect(),
        ];
        let ledger = super::ledger(
            &red,
            &decls,
            ([&scaffold[0], &scaffold[1]], [&a, &b]),
            &connected.along,
        )
        .unwrap();
        let views = [&KeyView::Direct, &KeyView::Absent];
        let desc = super::Descendants::default();
        let (mut chords, mut read) = (0, 0);
        for (e, _) in red.a.edges() {
            assert!(
                ledger.incidence[0].edge.contains_key(&e),
                "the ledger's incidence holds every clone edge, chords too"
            );
            match super::join_input_edge(
                e,
                &super::ReadBack::new(|c| {
                    super::output_input_end(c, &ledger, views, &desc, [&a, &b])
                }),
            ) {
                Some(crate::RowCell::Input {
                    input: Operand::A,
                    cell: Cell::Edge(root),
                }) => {
                    assert!(a.get_edge(root).is_some(), "{e:?} reads an edge A holds");
                    read += 1;
                }
                None => {
                    assert!(a.get_edge(e).is_none(), "{e:?}, an edge of A, reads none");
                    chords += 1;
                }
                other => panic!("{e:?} reads {other:?}"),
            }
        }
        assert!(chords > 0, "the pierce mints chords in A's clone");
        assert!(
            read >= a.edges().count(),
            "every edge of A, or a piece of it, reads A's"
        );
    }
}

/// **A section witness off a curved face's carrier is the section's
/// defect** ([`witness_reads`]), in every build: the door's `OffCarrier`
/// read with no held point to check first.
#[cfg(test)]
mod witness_rows {
    use super::{WITNESS_OFF_CARRIER, witness_reads};
    use crate::boolean::BooleanError;
    use crate::contain::{ContainError, CurvedPlacement, FaceContainment};

    #[test]
    fn a_witness_off_a_curved_carrier_reads_as_the_invariant() {
        assert!(
            matches!(
                witness_reads(Ok(CurvedPlacement::OffCarrier)),
                Err(BooleanError::ClassificationInvariant {
                    what: WITNESS_OFF_CARRIER
                })
            ),
            "off the carrier: the defect"
        );
        assert!(
            matches!(
                witness_reads(Ok(CurvedPlacement::Trim(Some(FaceContainment::Out)))),
                Ok(Some(FaceContainment::Out))
            ),
            "a trim's verdict"
        );
        assert!(
            matches!(
                witness_reads(Err(ContainError::RayExhausted(
                    crate::entity::LoopKey::default()
                ))),
                Ok(None)
            ),
            "a door's refusal is no verdict"
        );
    }

    /// **A witness's defect leaves the pair's verdict**
    /// ([`super::witness_pair`]): the witness reads no verdict and the
    /// defect is kept for `pair_verdict` to return, the first one met
    /// winning.
    #[test]
    fn a_witness_defect_is_kept_for_the_pairs_verdict() {
        let torn = core::cell::RefCell::new(None);
        let defect = || {
            Err(BooleanError::ClassificationInvariant {
                what: WITNESS_OFF_CARRIER,
            })
        };
        assert!(
            matches!(
                super::witness_pair([defect(), Ok(Some(FaceContainment::In))], &torn),
                [None, Some(FaceContainment::In)]
            ),
            "the torn witness reads no verdict, its partner its own"
        );
        super::witness_pair(
            [
                Err(BooleanError::ClassificationInvariant { what: "later" }),
                Ok(None),
            ],
            &torn,
        );
        assert!(
            matches!(
                torn.into_inner(),
                Some(BooleanError::ClassificationInvariant {
                    what: WITNESS_OFF_CARRIER
                })
            ),
            "the first defect met is the one kept"
        );
    }

    /// **A piece off a curved face's carrier is the parting's defect**
    /// ([`super::piece_reads`]), in every build: never `NotIn`.
    #[test]
    fn a_piece_off_a_curved_carrier_reads_as_the_invariant() {
        assert!(
            matches!(
                super::piece_reads(
                    Ok(CurvedPlacement::OffCarrier),
                    super::DoorInBand::Containment
                ),
                Err(BooleanError::ClassificationInvariant {
                    what: super::PIECE_OFF_CARRIER
                })
            ),
            "off the carrier: the defect"
        );
        assert!(
            matches!(
                super::piece_reads(
                    Ok(CurvedPlacement::Trim(Some(FaceContainment::Out))),
                    super::DoorInBand::Containment
                ),
                Ok(super::PieceRead::NotIn)
            ),
            "a trim's Out is NotIn"
        );
    }
}

/// **The sphere cut's arc decides its seam off the raw offset**
/// ([`meridian_arc`], `BooleanOpsRead::SphereCutArcSeam`): a low end square to the
/// meridian's axis states the frame `w` and `from / r` give, bit for bit;
/// one on the axis refuses as degenerate; and one whose offset stands off
/// the axis by less than the band does not decide, on a sphere small
/// enough (`r = 0.01`) that the same offset normalized first would stand
/// off it by fifty times as much, past the band. Mutants: the decision
/// dropped (the on-axis end mints a poisoned frame) reds both rows; the
/// offset normalized before it is decided, `from.normalize()` or
/// `from / r`, reds the in-band row on the small sphere.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod meridian_arc_rows {
    use super::meridian_arc;
    use geom_core::{Band, Point3, Tol, UnitVec3, UnitVec3Error, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    #[test]
    fn the_cut_arcs_seam_is_its_raw_offset_decided() {
        let (center, w, r) = (
            Point3::new(1.0, -2.0, 0.5),
            UnitVec3::along(Vec3::new(0.0, 0.0, -1.0)),
            2.0,
        );
        let from = Vec3::new(0.0, 2.0, 0.0);
        let Ok(frame) = meridian_arc(center, w, from, band()) else {
            panic!("a seam square to the axis is a direction");
        };
        let bits = |v: Vec3<f64>| [v.x, v.y, v.z].map(f64::to_bits);
        assert_eq!(
            [
                frame.origin() - Point3::origin(),
                frame.axis(),
                frame.u_ref()
            ]
            .map(bits),
            [center - Point3::origin(), w.get(), from / r].map(bits),
            "the frame the axis and the seam state"
        );
        assert!(
            matches!(
                meridian_arc(center, w, Vec3::new(0.0, 0.0, 2.0), band()),
                Err(UnitVec3Error::Degenerate)
            ),
            "a low end on the axis has no seam"
        );
    }

    #[test]
    fn a_low_end_off_the_axis_inside_the_band_is_not_a_seam() {
        let (center, w) = (
            Point3::new(1.0, -2.0, 0.5),
            UnitVec3::along(Vec3::new(0.0, 0.0, -1.0)),
        );
        let near = Vec3::new(0.0, 0.5 * band().zero(), 2.0);
        assert!(
            meridian_arc(center, w, near, band()).is_err(),
            "a low end off the axis inside the band is not decided a seam"
        );
        let small = 0.01;
        let near = Vec3::new(0.0, 0.5 * band().zero(), small);
        assert!(
            0.5 * band().zero() / small > band().escalate(),
            "normalized, the offset would stand past the band"
        );
        assert!(
            meridian_arc(center, w, near, band()).is_err(),
            "on a small sphere the raw offset, not its direction, is decided"
        );
    }
}

/// The refusals that tell an edge's class not carried between its stations.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod span_ending_rows {
    use geom_brep::recourse::Reading;
    use geom_brep::{MustCarryEscalation, SpanCap, WedgeEscalation, WedgeRung};
    use geom_core::ladder::Refusal;
    use geom_core::{Band, Indeterminate, KERNEL_LIMIT_RECOURSE, MarginDiag, NOT_YET_ENDING};

    use super::seam_refusal;
    use crate::chord_join::JoinError;
    use crate::entity::{EdgeKey, FaceKey};
    use crate::euler::EulerOpError;
    use crate::merge_faces::MergeCoplanarError;

    /// **A span whose cap ran out is told as the kernel's limit, and one no
    /// bound reads as no way through yet**, by every refusal that holds one,
    /// and the two that state a standing state each its own. Mutant: the
    /// spent arm taken out of any one of them.
    #[test]
    fn a_spent_span_is_told_as_the_kernels_limit() {
        let (edge, face) = (EdgeKey::default(), FaceKey::default());
        let diag = Indeterminate {
            margin: MarginDiag::value(-0.5),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: geom_brep::WedgeChartRead::Span.erased(),
            terminal_sliver: false,
        };
        for (escalation, ending, standing) in [
            (
                WedgeEscalation::spent(diag, SpanCap::Halvings),
                KERNEL_LIMIT_RECOURSE,
                Refusal::Unsettled,
            ),
            (
                WedgeEscalation::at(WedgeRung::Span, diag),
                NOT_YET_ENDING,
                Refusal::Limit,
            ),
        ] {
            let spent = escalation.ran_out();
            let carried = MustCarryEscalation::over_span(escalation);
            assert_eq!(carried.ran_out(), spent);
            let seam = seam_refusal(carried);
            let join = JoinError::TangentChordUnspanned { face, diag, spent };
            assert_eq!(seam.refusal(), Ok(standing), "{seam:?}");
            assert_eq!(join.refusal(), Ok(standing), "{join:?}");
            for text in [
                EulerOpError::SplitSmoothUnspanned { edge, diag, spent }.render(Reading::Build),
                MergeCoplanarError::KeptBoundaryUndecided {
                    face,
                    edge,
                    escalation: carried,
                }
                .render(Reading::Build),
                seam.render(Reading::Build),
                join.render(Reading::Build),
            ] {
                assert!(text.ends_with(ending), "{spent:?}: {text}");
            }
        }
    }
}
