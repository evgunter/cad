//! `merge_coplanar_faces` — the maximal-faces normalization (M3 PR 1,
//! fork F7; Ev's PR 7891 ruling): merge maximal runs of adjacent faces
//! that are one carrier — by one key, or by the margins the ladder
//! reads — killing the shared edges and re-homing rings.
//!
//! **What it leaves is the definition of maximal faces.** Tier 3's
//! check 12 refuses at rest exactly the pairs this merge would glue
//! or cannot read ([`unmerged_pairs`]), read by its own test
//! ([`Body::pair_continues`]) over its own enumeration
//! ([`Body::adjacent_pairs`]). Every door that can leave such a pair
//! ends with this merge, reported, never silent (the M2
//! no-automatic-face-merging ratification): a Boolean's output stage,
//! STEP import, the half revolve. The boolean's operand gate is the
//! same reading, asked of raw bodies only, since a finished operand
//! has passed check 12.
//!
//! **Coincidence discipline (D10, booleans glue on Zero)**: two
//! adjacent faces merge iff they share a `sense` and one surface key,
//! or their carriers' margins decide them one carrier facing the same
//! way across the edge they share — a continuation
//! ([`Body::faces_continue`]). Every pair on two records is read by the
//! face-pair door ([`crate::carrier_pair::carrier_pair_decided`]) and
//! continues only on the door's aligned one-carrier verdict
//! ([`Continuation`]); a pair whose margin lies in band refuses. A
//! Boolean's glue hands the merge the classes its verdicts
//! propose: a class and every run one of its faces lies in are one class,
//! read whole once on the faces as the operands handed them, and two
//! faces of one class continue as two faces of one record do. The pairs
//! only propose a run; a run across distinct keys acts only where its
//! class reading holds ([`Body::class_token`]): some record the run
//! wears holds every cell the merge moves, its interior vertices
//! included, within ε. The act leaves the run on the first such record
//! in its listed order, then the surgery runs; a curved run whose surgery the
//! inventory stops is left on that record unmerged. A run no record
//! holds refuses typed ([`MergeCoplanarError::ClassUnheld`]). Which face survives the surgery does not enter: a plug in
//! another member's hole is read like any other member
//! ([`MergedGroup::kept`]). A face whose surface slot is pending
//! is a THIRD kind ([`MergeKind::Pending`]): the door
//! takes a census of them ([`MergeCoplanarOutcome::pending`]) and
//! glues none.
//!
//! Serves the ch. 15 boolean pipeline's output stage (M3 PRs 4–5) and
//! tier 3's check 12.

use crate::one_record::Withheld;
use std::collections::{BTreeMap, BTreeSet};

use geom::Surface;
use geom::SurfaceKind;
use geom_brep::recourse::{
    LeverOnly, Reading, RefusedArm, RefusedSide, SizedDecision, SizedPass, Unsized,
};
use geom_core::k_stats::{AttemptEnd, Ended, detached, read_in_turn, splice};
use geom_core::{Band, BandError, Indeterminate, NonzeroSign, Sign, Tol};
use slotmap::SecondaryMap;

use crate::Cell;
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, LoopKey, VertexKey};
use crate::euler::EulerOpError;
use crate::face_balls::FaceBalls;
use crate::face_boxes::Subject;
use crate::face_normal::{face_outward_normal, face_plane};
use crate::geometry::SurfaceKey;
use crate::live::{BoundaryMember, linked, proven};
use crate::loop_winding::LoopWinding;
use crate::pcurves::{RingPlaceRead, RingPlacementError};
use crate::validate::{ValidationError, validate_closed};
use geom_brep::one_net::NetsUndecided;
use geom_brep::{CarrierEqError, PlaneRung};

/// **Why a face's consumed extent does not read** (`carrier_pair::pair_extent`),
/// after the words naming whose face it is (`$whose`, such as
/// `"a glued face's"`): the one spelling every refusal of an unread
/// extent states.
macro_rules! extent_unread {
    ($whose:literal) => {
        concat!(
            $whose,
            " consumed extent cannot be read (its box has no claim to make, or its boundary \
             cannot be walked)"
        )
    };
}
pub(crate) use extent_unread;

/// **Whether no closed curve on `surface`'s sheet winds**: a sphere, a
/// spheroid or a spindle sheet by its kind, and a spline chart where its net is decided
/// open in both channels ([`geom_brep::spline_net_opens`]), its sheet then
/// the image of a rectangle none of whose sides is another. A net whose
/// sides stand in the band of each other is not decided open, and answers
/// no. A cylinder, a cone, a torus and every other kind answer no
/// (`work/lathe`'s row on a wall whose carrier is not simply connected
/// keeps them on the period skip).
fn simply_connected<T: geom_core::Decide>(surface: &Surface<T>, band: Band) -> bool {
    matches!(
        surface,
        Surface::Sphere { .. } | Surface::Spheroid { .. } | Surface::Spindle { .. }
    ) || surface.spline_chart().is_some_and(|net| {
        [geom_brep::ChartAxis::U, geom_brep::ChartAxis::V]
            .into_iter()
            .all(|channel| geom_brep::spline_net_opens(net, channel, band))
    })
}

/// Whether a loop of a run on `surface` is placed by the survivor's own lift
/// ([`Doubled::InTheChart`]): a plane, a cylinder of
/// either kind, a cone or a ring torus,
/// on which a part of a run is asked and a whole run is not
/// ([`Doubled::PeriodCut`]). Its dangling edges go, but for one whose free end is a cone's apex
/// ([`Body::plan_strut_prune`]).
fn charted<T: geom_core::Real>(surface: &Surface<T>) -> bool {
    match surface {
        Surface::Plane { .. }
        | Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Cone(_)
        | Surface::Torus { .. } => true,
        Surface::Sphere { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs { .. }
        | Surface::Approx { .. } => false,
    }
}

/// **What an edge with both halves on the survivor means** once its run is
/// absorbed ([`Body::merge_group`]): the one answer the surgery and the
/// read ahead of it ([`Body::closes_its_period`]) go by.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Doubled {
    /// A plane's: a seam the glue left. One that dangles goes with its free
    /// end, any other parts a ring from the outline.
    Plane,
    /// On a carrier with no closed curve that winds
    /// ([`simply_connected`]): as a plane's, but for a wrap edge, which
    /// is the seam the author wrote (DESIGN `[topology]`) and stays.
    Windless,
    /// On a spline not decided open, and in a whole run on a torus
    /// ([`on_a_torus`]): it may be the cut that keeps the face's period
    /// open, and refuses the run ([`MergeCoplanarError::PeriodClosure`]). One
    /// that dangles goes on a torus, and is passed over on a spline.
    PeriodCut,
    /// On a cylinder or a cone, and in a part of a run on a torus
    /// ([`charted`]): whether the run
    /// winds is read in the chart. One that dangles goes, but for one at an
    /// apex, which refuses the run. Any other parts the loop it lies in, and
    /// the survivor's own lift places each loop
    /// ([`Body::curved_outline_ring`]): it does where the last edge closed
    /// round a hole, and refuses where a loop goes round the period or one
    /// edge joins two loops. The edges held here stay: in a part of a
    /// skipped run ([`Body::one_face_parts`]), those a face closes on itself
    /// across before the glue. A whole run holds none.
    InTheChart(BTreeSet<EdgeKey>),
}

impl Doubled {
    /// Whether `edge` stays on `body`'s survivor, no seam of the glue's.
    fn stays<T: geom_core::Real>(&self, body: &Body<T>, edge: EdgeKey) -> bool {
        match self {
            Self::Plane | Self::PeriodCut => false,
            Self::Windless => crate::validate::wraps(body, edge),
            Self::InTheChart(own) => own.contains(&edge),
        }
    }

    /// Whether an edge that does not dangle refuses the run, as the cut
    /// that keeps its period open.
    fn refuses_a_cut(&self) -> bool {
        matches!(self, Self::PeriodCut)
    }

    /// Whether a survivor that lost such an edge has its loops read in the
    /// chart though no ring was made.
    fn asks_the_chart(&self) -> bool {
        matches!(self, Self::Windless)
    }

    /// Whether a strut the survivor cannot lose is passed over for the next
    /// doubled edge, where it would refuse the run otherwise.
    fn passes_over_struts(&self) -> bool {
        match self {
            Self::Plane | Self::Windless => false,
            Self::PeriodCut | Self::InTheChart(_) => true,
        }
    }
}

/// **Whether a body's curved walls have the cuts they end with.**
///
/// Whether a wall winds round its carrier, and so keeps the cuts that
/// authors wrote on it, is known of the finished body alone
/// (`crates/topo/README.md`, `[topo.seams]`): a wall that is open after one
/// step of a fold can be closed by a later member. So the merge glues
/// across those cuts at a fold's last step, and a step before it leaves
/// them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum WallCuts {
    /// They are settled: the merge glues a wall that does not wind whole.
    #[default]
    Settled,
    /// They wait for the fold's last step.
    Wait,
}

/// Whether `face` lies on a torus, whose walls the merge still glues or
/// leaves step by step, so where they keep a seam can turn on the order of
/// the members
/// (`work/borders/a-post-across-a-ring-caps-seam-gives-other-faces-by-tool-order.md`).
fn on_a_torus<T: geom_core::Real>(body: &Body<T>, face: FaceKey) -> bool {
    matches!(body.proven_face(face).surface(), Ok(Surface::Torus { .. }))
}

/// Each face of a Boolean's result with the input faces, by operand, whose
/// area it holds: the one it is a piece of, and each whose dropped copy it
/// was kept for.
pub(crate) type HeldInputs = BTreeMap<FaceKey, BTreeSet<(crate::Operand, FaceKey)>>;

/// Whether two faces of a result hold area of one input face, which makes
/// them two pieces of one face: the edge between them is where a copy of it
/// ends, or a cut through it, and no cut that an author wrote.
fn one_input_face(holds: &HeldInputs, f: FaceKey, g: FaceKey) -> bool {
    holds
        .get(&f)
        .zip(holds.get(&g))
        .is_some_and(|(f, g)| !f.is_disjoint(g))
}

/// What absorbing a run does with the edges between its faces
/// ([`Body::absorption`]).
struct Absorption {
    /// The edges killed, one for each face absorbed, in order.
    kills: Vec<EdgeKey>,
    /// The edges it leaves, both halves on the survivor, in arena order
    /// (those that stay last, [`Doubled::stays`]).
    left: Vec<EdgeKey>,
}

/// One merged run: the surviving face and what was consumed into it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MergedGroup {
    /// The surviving face: the group's first face in face-arena order
    /// that lies in no other member's hole (`outermost_survivor`) —
    /// the arena-first face, unless that face plugs a hole of another
    /// member. It wears the group's kept description
    /// (`kept_description`), whichever member's that is.
    pub kept: FaceKey,
    /// The absorbed faces (dead keys), in kill order.
    pub absorbed: Vec<FaceKey>,
    /// The killed shared edges (dead keys), in kill order.
    pub killed_edges: Vec<EdgeKey>,
    /// Rings minted by intra-face shared-edge kills (`kemr` — a merged
    /// run that surrounds a hole grows a genuine ring), in mint order.
    pub rings_made: Vec<LoopKey>,
    /// Vertices deleted by the dangling-seam pruning, in kill order:
    /// each the free end of a shared edge the glue left dangling inside
    /// the merged face (the argument that this changes no region is
    /// stated once, at the pruning in `merge_group`), or the vertex of a
    /// closed shared edge the glue killed. It lay in the merged face's
    /// interior, so a contact record citing one is carried onto
    /// [`Self::kept`] ([`Self::substitutions`]).
    ///
    /// Recorded rather than left implicit because this is the one
    /// thing the op destroys that no other field names: `absorbed`
    /// carries the dead faces and `killed_edges` the dead edges, and
    /// without this a caller reconciling the Euler delta would find a
    /// `v −1` with nothing accounting for it.
    pub killed_vertices: Vec<VertexKey>,
}

impl MergedGroup {
    /// This group with `parts`, runs merged before it whose survivors it
    /// took in or kept: one record of what one face holds.
    fn taking_in(self, parts: Vec<Self>) -> Self {
        let mut whole = Self {
            kept: self.kept,
            absorbed: Vec::new(),
            killed_edges: Vec::new(),
            rings_made: Vec::new(),
            killed_vertices: Vec::new(),
        };
        for mut group in parts.into_iter().chain([self]) {
            whole.absorbed.append(&mut group.absorbed);
            whole.killed_edges.append(&mut group.killed_edges);
            whole.rings_made.append(&mut group.rings_made);
            whole.killed_vertices.append(&mut group.killed_vertices);
        }
        whole
    }

    /// **The merge's lineage**: each cell the group killed — an absorbed
    /// face, a killed shared edge, a killed seam vertex — with the cell
    /// holding its interior now, the kept face. The one home both the
    /// boolean's descendant map and [`MergeCoplanarOutcome::carry_contacts`]
    /// read.
    pub fn substitutions(&self) -> impl Iterator<Item = (Cell, Cell)> + '_ {
        let kept = Cell::Face(self.kept);
        self.absorbed
            .iter()
            .map(|&f| Cell::Face(f))
            .chain(self.killed_edges.iter().map(|&e| Cell::Edge(e)))
            .chain(self.killed_vertices.iter().map(|&v| Cell::Vertex(v)))
            .map(move |dead| (dead, kept))
    }
}

/// One record: a curved merge GROUP that was NOT glued (its shape is
/// outside the merge's Euler inventory — loud in the record, never a
/// silent drop, never a partial commit). A consumer that walks `faces`
/// reads faces the door left as they were.
///
/// **The scope statements below are the KERNEL's, not the type's.**
/// Both fields are public and there is no private constructor, so
/// anything outside this crate can build a `SkippedMerge` holding any
/// [`MergeCoplanarError`] at all. What the kernel guarantees is about
/// the values IT produces — the ones reached through
/// [`MergeCoplanarOutcome::skipped`]; a record an external caller
/// mints carries no such promise and none is claimed for it.
#[derive(Clone, Debug, PartialEq)]
pub struct SkippedMerge {
    /// The faces the record is about: a group's live faces in group
    /// order, or every live face on either surface of a glued pair in
    /// face-arena order. Never empty for a kernel-minted
    /// record.
    pub faces: Vec<FaceKey>,
    /// The inventory refusal that stopped the glue, carried whole:
    /// the same [`MergeCoplanarError`] vocabulary the door refuses
    /// with, so a caller matches this exactly as it would match an
    /// `Err` ([`Body::merge_coplanar_faces`] states which
    /// group gets which regime). Two variants are scope-specific and
    /// tell the reader which gate spoke:
    /// [`MergeCoplanarError::GroupNotClosed`] reaches a caller only
    /// here, and [`MergeCoplanarError::ResultNotClosed`] — the whole
    /// run's after-gate — only as an `Err`.
    pub reason: MergeCoplanarError,
}

/// The outcome of one [`Body::merge_coplanar_faces`] call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MergeCoplanarOutcome {
    /// The merged runs, in group order (first face's arena order).
    pub groups: Vec<MergedGroup>,
    /// The joins the public doors end with ([`Body::join_edges`](crate::construction::Construct::join_edges)), in
    /// the order made, on the merged body: each killed `vertex` and
    /// `gone` edge, and the `kept` edge that holds them. Empty from the
    /// boolean's own merge, which joins in its output stage.
    pub joins: Vec<crate::EdgeJoin>,
    /// Curved groups left unmerged as outside the inventory, with the
    /// refusal that stopped each, less the faces absorbed across a wrap
    /// edge inside one (those are in [`Self::groups`]); a planar group
    /// never lands here (it refuses the call). Non-empty needs no
    /// declaration: a curved run that would close its chart's full period
    /// is recorded here through either entry point.
    pub skipped: Vec<SkippedMerge>,
    /// Faces whose surface is pending
    /// ([`MergeKind::Pending`]), in face-arena order — named so a
    /// caller holding a body still under construction can see why
    /// nothing happened to them, instead of reading `Ok` as "nothing
    /// to merge". None is a merge candidate; the rule is
    /// [`Body::merge_coplanar_faces`]'s *A pending face is
    /// a third kind, not a curved one*.
    pub pending: Vec<FaceKey>,
}

impl MergeCoplanarOutcome {
    /// `records`, the body's before the merge, carried onto `result`, the
    /// body after it, through [`Self::lineage`]
    /// ([`crate::ContactRecords::carried_through`], at `band` through `region`).
    ///
    /// # Errors
    ///
    /// As [`crate::ContactRecords::carried_through`].
    pub fn carry_contacts<T: crate::props::AtRestPolicy>(
        &self,
        records: &crate::ContactRecords,
        result: &Body<T>,
        band: geom_core::Band,
        region: Option<T::RegionLane>,
    ) -> Result<crate::ContactRecords, crate::CarryRefusal> {
        records.carried_through(0, &self.lineage(), result, band, region)
    }

    /// **What the merge made of each cell** (D1): each cell a group
    /// killed is held by the face it kept
    /// ([`MergedGroup::substitutions`]), every image read through the
    /// joins; every other cell is held by itself.
    #[must_use]
    pub fn lineage(&self) -> crate::Lineage {
        let mut lineage = crate::Lineage::new().through_joins(&self.joins);
        for (dead, by) in self.groups.iter().flat_map(MergedGroup::substitutions) {
            lineage = lineage
                .with(dead, crate::Fate::Held(crate::Holders::one(by)))
                .unwrap_or_else(|e| unreachable!("a cell dies in one group: {e:?}"));
        }
        lineage
    }
}

/// One half-edge resolved to the facts the merge's scans read through
/// it, taken in a single walk (see [`Body::edge_halves`]).
#[derive(Clone, Copy, Debug)]
struct HalfEdgeFacts {
    /// The parent loop.
    r#loop: LoopKey,
    /// The parent loop's face.
    face: FaceKey,
}

/// The door's one kind question, asked of every live face
/// ([`Body::kind_census`]).
struct KindCensus<'a> {
    /// Each live face's kind.
    kinds: SecondaryMap<FaceKey, MergeKind>,
    /// Each live face's record: the adjacency scan hands the pair's two
    /// to the merge test ([`Body::pair_continues`]), which reads their
    /// surface keys and senses off them.
    records: FaceRecords<'a>,
    /// The faces whose surface is pending, in face-arena order.
    pending: Vec<FaceKey>,
}

/// [`KindCensus::records`]'s map.
type FaceRecords<'a> = SecondaryMap<FaceKey, &'a crate::entity::Face>;

/// What becomes of one group's INVENTORY refusal — the door's two
/// failure regimes, named so the boundary between them is a value
/// rather than a condition spelled inline.
///
/// Both regimes raise the SAME [`MergeCoplanarError`], which is why
/// nothing here duplicates that enum. Which regime a group runs under
/// is a property of the group: whether its surface is curved.
///
/// **The regime governs inventory failures and nothing else.** An
/// arena fault says nothing about the group, so it refuses the call
/// under BOTH regimes and never becomes a skip record. The split is
/// over inventory refusals; the escape is a class of refusal, not a
/// third regime. What puts a refusal in that class is stated once, in
/// [`Body::merge_coplanar_faces`]'s *Two failure regimes*
/// section, and applied by
/// [`MergeCoplanarError::is_arena_fault`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroupRegime {
    /// An inventory refusal is the CALL's refusal: nothing commits
    /// and the body is untouched. Planar runs, structural and glued
    /// alike: a planar group left unglued is two coplanar neighbours,
    /// which no boolean accepts as an operand, so a boolean whose
    /// output stage cannot glue one refuses its own step rather than
    /// ship a body the next boolean refuses.
    RefusesTheCall,
    /// An inventory refusal is recorded in
    /// [`MergeCoplanarOutcome::skipped`] and the remaining groups
    /// commit. Curved runs: a full-period closure keeps the operands'
    /// cut-carrying canonical form, which stands at rest (check 12 reads
    /// a pair the merge records as skipped as maximal). A group that closes
    /// its period is read so before any write. Any other is staged on a
    /// clone and adopted only after a tier-2 gate, so a recorded skip is
    /// never a partial commit: its own clone and gate, or its class's
    /// where the act withheld an edge (`[topo.one-record.withheld]`).
    RecordsASkip,
}

impl GroupRegime {
    /// Whether one group's refusal is RECORDED (`true`) or refuses
    /// the whole call (`false`).
    ///
    /// This is the whole of the regime split, in one place with one
    /// production call site, so the rule and the code that applies it
    /// cannot drift: a refusal is recorded only under
    /// [`GroupRegime::RecordsASkip`] and only when it is an inventory
    /// refusal rather than an arena fault
    /// ([`MergeCoplanarError::is_arena_fault`], the class stated in
    /// [`Body::merge_coplanar_faces`]).
    fn records(self, reason: &MergeCoplanarError) -> bool {
        self == Self::RecordsASkip && !reason.is_arena_fault()
    }
}

/// What a slot's own lift reads ([`outline_slots`]).
enum SlotRead {
    /// It places every ring.
    Places,
    /// It places some ring nowhere, or more than once, or a loop of the
    /// face closes in no lift.
    Misses,
    /// It does not tell, for this reason.
    Unread(AttemptEnd),
}

impl SlotRead {
    fn of(lifted: Result<(), RingPlacementError>, band: Band) -> Self {
        use RingPlacementError as R;
        match lifted {
            Ok(()) => Self::Places,
            Err(
                R::OuterOpen { .. }
                | R::RingOpen { .. }
                | R::OuterEmpty
                | R::RingEmpty { .. }
                | R::NoShift { .. }
                | R::Shifts { .. },
            ) => Self::Misses,
            Err(R::Undecided { cause, .. }) => Self::Unread(
                cause
                    .in_band()
                    .map_or(AttemptEnd::Unsettled, AttemptEnd::Undecided),
            ),
            // A work bound on the shifts, a lift with no rows, a trim no
            // reader read: nothing said of where the rings lie. The
            // attempt's frame then holds an unread place, which the door
            // ends it on.
            Err(R::Copies { .. } | R::Gap(_) | R::SplineTrimUnread { .. }) => {
                let _ = crate::pcurves::unread::<f64>(band);
                Self::Unread(AttemptEnd::Unsettled)
            }
        }
    }
}

/// **The slots that are the outline**, each of `slots` asked
/// [`RingPlaceRead::Outline`] through the reader door ([`Body::curved_outline_ring`]
/// says why another slot's lift answers for one that does not settle):
/// `lifted` is a slot's lift placing every ring, or why it does not. Each
/// slot is lifted once, its run held for its own question's first attempt.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, inside the attempt: a slot's one lift, read ahead of the questions and spliced into its own attempt"
)]
fn outline_slots(
    slots: &[Option<usize>],
    lifted: impl Fn(Option<usize>) -> Result<(), RingPlacementError>,
    band: Band,
) -> Vec<Option<usize>> {
    let (reads, runs): (Vec<_>, Vec<_>) = slots
        .iter()
        .map(|&slot| detached(|| SlotRead::of(lifted(slot), band)))
        .unzip();
    let placed_beside = |at: usize| {
        reads
            .iter()
            .enumerate()
            .any(|(other, read)| other != at && matches!(read, SlotRead::Places))
    };
    let ended = |ending| Err(Ended { ending, report: () });
    let mut outlines = Vec::new();
    for (at, run) in runs.into_iter().enumerate() {
        // Its own lift, then the others'.
        let read = read_in_turn(RingPlaceRead::Outline, [Some(run), None], |own| {
            Ok::<_, core::convert::Infallible>(match own {
                Some(run) => {
                    splice(run);
                    match reads[at] {
                        SlotRead::Places => Ok(Sign::Positive),
                        SlotRead::Misses => Ok(Sign::Negative),
                        SlotRead::Unread(ending) => ended(ending),
                    }
                }
                None if placed_beside(at) => Ok(Sign::Negative),
                None => ended(AttemptEnd::Unread),
            })
        });
        let Ok(read) = read;
        if read == Ok(Sign::Positive) {
            outlines.push(slots[at]);
        }
    }
    outlines
}

/// The surface kind the merge asks of a face — three answers, because
/// the two regimes are written for two kinds and the `mvfs` seed's
/// surface is neither. What the door does with each kind is stated
/// once, in [`Body::merge_coplanar_faces`]'s *A pending face
/// is a third kind, not a curved one*.
///
/// A pending slot is the pending kind. A net that is not finite
/// ([`geom::NurbsSurface::is_finite`]) has NO kind at this door: it is
/// corrupt geometry, and the merge's curved arm evaluates nothing, so
/// it could not fail on its own — it would commit surgery over a
/// description tier 3 refuses at rest — and the door refuses the face
/// instead ([`MergeCoplanarError::PoisonedSurfaceDescription`]).
///
/// Ordered so a refusal naming two members of different kinds names
/// them the same way whichever was the group's seed
/// ([`MergeCoplanarError::GroupKindSplit`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MergeKind {
    /// [`Surface::Plane`].
    Plane,
    /// Any described surface that is not a plane — the analytic
    /// kinds, a described NURBS, a fitted stand-in.
    Curved,
    /// A pending slot ([`crate::SurfaceSlot::pending`]): no surface yet.
    Pending,
}

/// A net that is not finite, which has no [`MergeKind`]
/// ([`MergeKind`]'s docs say why).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PoisonedNet;

impl MergeKind {
    /// The kind of one surface slot. The plane question is
    /// [`geom::Surface::kind`]'s — the crate's one carrier-kind read.
    fn of<T: geom_core::Real>(slot: &crate::SurfaceSlot<T>) -> Result<Self, PoisonedNet> {
        match slot.described() {
            Err(_) => Ok(Self::Pending),
            Ok(Surface::Nurbs(net)) if !net.is_finite() => Err(PoisonedNet),
            Ok(s) if s.kind() == SurfaceKind::Plane => Ok(Self::Plane),
            Ok(_) => Ok(Self::Curved),
        }
    }

    /// The kind's name, for a rendered refusal: one adjective each.
    fn name(self) -> &'static str {
        match self {
            Self::Plane => "planar",
            Self::Curved => "curved",
            Self::Pending => "pending",
        }
    }
}

/// What the door does with one group, decided from its members'
/// kinds — every member's, because the hard rungs glue on identity
/// and never ask the kind ([`Body::group_contract`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GroupContract {
    /// Described faces of one kind: the surgery runs, its inventory
    /// refusals placed by `regime`, and `kind` — [`MergeKind::Plane`]
    /// or [`MergeKind::Curved`], never pending — tells it what
    /// a same-face duplicate on the survivor means: a ring on a plane,
    /// a closed period on a chart.
    Runs {
        regime: GroupRegime,
        kind: MergeKind,
    },
    /// Every member is a pending face: no surgery, no skip
    /// ([`Body::merge_coplanar_faces`], *A pending face is a
    /// third kind, not a curved one*).
    SetAside,
}

/// A refused [`Body::merge_coplanar_faces`] call (closed enum, D3
/// style). **Returned as an `Err`, the body is untouched on every
/// variant** — the op stages its work on a clone and commits only a
/// tier-2-valid result. The same values also ride
/// [`SkippedMerge::reason`], where they are not refusals of the call
/// and carry no such promise: the call succeeded and the groups that
/// merged are in the body.
#[derive(Clone, Debug, PartialEq)]
pub enum MergeCoplanarError {
    /// The input is not a tier-2 closed solid — normalization is
    /// defined on at-rest bodies ("tier-valid before").
    InputNotClosed {
        /// The tier-1/2 failures.
        errors: Vec<ValidationError>,
    },
    /// The WHOLE run's merged result failed tier 2 ("tier-valid
    /// after") — the configuration is outside what this op can safely
    /// merge (e.g. a kill sequence that would strand scaffolding);
    /// refused whole, nothing commits. Its scope is the run: every
    /// group that merged is in the abandoned body. One group's own
    /// trial failing is the separate [`MergeCoplanarError::GroupNotClosed`],
    /// so a consumer holding either always knows which gate spoke.
    ResultNotClosed {
        /// The tier-1/2 failures of the abandoned attempt.
        errors: Vec<ValidationError>,
    },
    /// ONE staged trial failed tier 2, so what it staged is not adopted:
    /// a single group, or every group of a class whose act withheld an
    /// edge, each named by a record that carries this
    /// ([`SkippedMerge::faces`]); the run continues and
    /// `work` is exactly as it was before the trial. The kernel
    /// raises it only under [`GroupRegime::RecordsASkip`] — the
    /// refusing regime runs no sub-stage gate — so it never appears
    /// as an `Err` of the door. That is a fact about where the kernel
    /// constructs it, not something the type enforces.
    GroupNotClosed {
        /// The tier-1/2 failures of the abandoned trial.
        errors: Vec<ValidationError>,
    },
    /// A merge group's members are not all of one surface KIND
    /// ([`MergeKind`]), so the run is neither a planar run nor a
    /// curved one and there is no regime to give it.
    ///
    /// The one-key rung glues on identity, not on kind, so no one pair
    /// settles the group's kind. Deciding it off one member would let
    /// arena order pick its contract; this refuses instead. The two members
    /// are named in [`MergeKind`] order, so the same pair reads the
    /// same way whichever face seeded the group.
    GroupKindSplit {
        /// A member.
        face: FaceKey,
        /// Its kind.
        kind: MergeKind,
        /// A member of another kind.
        other: FaceKey,
        /// That member's kind.
        other_kind: MergeKind,
    },
    /// A face's surface is a `Nurbs` net that is not finite:
    /// corrupt geometry that cannot evaluate. Tier 3 refuses such a
    /// body at rest ([`ValidationError::PoisonedSurfaceDescription`]);
    /// this door's entry gate is tier 2, so it refuses the face itself,
    /// before any group forms — its curved arm would otherwise commit
    /// surgery over a description nothing certified ([`MergeKind`]).
    /// Distinct from the pending face, which is set aside and named,
    /// never refused.
    PoisonedSurfaceDescription {
        /// The face whose surface net carries the poison.
        face: FaceKey,
    },
    /// A shared edge's two halves lie in **different loops of one
    /// face** after absorption (a ring-adjacent merge shape) — outside
    /// the M2+PR-7 inventory this op handles; refused rather than
    /// guessed at (the kev/ring bookkeeping for it arrives with the
    /// pipeline that produces it, if any does).
    UnsupportedConfiguration {
        /// The edge the op cannot safely kill.
        edge: EdgeKey,
    },
    /// A CURVED cosurface run's absorption left an edge with both halves
    /// on the survivor, which the merge does not take away (M5 PR 9,
    /// C12.5). The driver records a loud skip, and the operands'
    /// cut-carrying form stays; sub-period re-merges (the through-cut
    /// case) commit normally. Which edges those are:
    ///
    /// - on a carrier that is not simply connected (a cylinder, a cone, a
    ///   torus, a spline chart not decided open both ways), any that does
    ///   not dangle, since it may be the cut that keeps the face's period
    ///   open, and one that dangles too but on a cylinder or a torus;
    /// - on one that is, any whose delete leaves loops that do not close in
    ///   the chart, so that the face's lift does not single out the run's
    ///   outline: the rims of a sphere's zone, once its meridian is gone, or
    ///   a ball with a pocket filled again across its seam, a stretch of
    ///   which went with the piece
    ///   (`work/sectarms/a-pocket-filled-again-on-a-whole-turn-wall-keeps-its-rim.md`).
    PeriodClosure {
        /// The shared edge whose kill would close the period.
        edge: EdgeKey,
    },
    /// A run at a fold step before the last, where the cuts that authors
    /// wrote on its walls wait for the last one ([`WallCuts::Wait`]).
    /// Always a recorded skip.
    CutsWait {
        /// The first such cut in the run.
        edge: EdgeKey,
    },
    /// A curved run whose last edge would take with it a vertex that is not
    /// shown to stand off every singular point of the face's chart (a pole,
    /// an apex, a collapsed side): a strut's end, or the one vertex of a
    /// closed edge. A face over such a point holds it at a vertex
    /// ([`crate::strut`]), so the edge stays. Always a recorded skip.
    ChartVertex {
        /// The edge that stays.
        edge: EdgeKey,
    },
    /// An edge that the merge would remove is the last of its face's
    /// outline. Without it the outline would be a lone vertex, which bounds
    /// no area, or the face a closed surface that no edge bounds.
    WholeOutline {
        /// The edge that stays.
        edge: EdgeKey,
    },
    /// A run on a torus that would glue into a cap with no vertex on its
    /// outline is left in its pieces: a later Boolean starts its section of
    /// the cap from the edges that stay, and has no other way in yet
    /// (`work/secttorus/a-cut-round-a-torus-cap-crosses-no-edge-and-refuses.md`).
    /// Always a recorded skip. No period closes.
    CapWithNoVertex {
        /// The first edge that the run keeps inside the cap.
        edge: EdgeKey,
    },
    /// A curved run whose glue would leave a hole of no width: a slit
    /// closed at both ends, two coincident edges between one vertex pair,
    /// or a chain of such pairs. No reader takes a face with such a hole
    /// (`geom_brep::props::PropsError::DegenerateFace`), so the run keeps
    /// its edges, which join the slit to the wall's outline
    /// (`work/borders/a-wall-with-a-slit-closed-at-both-ends-keeps-the-cuts-of-its-members.md`).
    /// Always a recorded skip. No period closes.
    HoleOfNoWidth {
        /// The last edge that the glue would have taken out.
        edge: EdgeKey,
    },
    /// A run whose class is staged whole, since its act withheld an edge
    /// (`[topo.one-record.withheld]`), is one that the merge would hold
    /// back for its cap or glue in parts. Those two take a run on its own,
    /// so the merge has no answer for both at once. It refuses the call.
    ///
    /// Nothing reaches it today: an edge is withheld on a spline record
    /// alone, a cap is held back on a torus, and a run is glued in parts on
    /// a cylinder or a torus.
    WithheldRunNotWhole {
        /// The run's survivor.
        face: FaceKey,
    },
    /// An internal Euler step refused — surfaced typed (unreachable on
    /// tier-2 input in the supported inventory). One that reports the
    /// arena refuses the call under both failure regimes; the class is
    /// stated in [`Body::merge_coplanar_faces`].
    Op {
        /// The refusing operator's error.
        error: EulerOpError,
    },
    /// A face of a run has a boundary that does not certify on the
    /// record the run is left on ([`Body::class_token`]): the class
    /// reading held every cell of every moved face within ε of that
    /// record, read with the gate's own instruments, so where the two
    /// disagree this is a kernel defect. Where the gate refused by a
    /// reading the class does not take ([`Body::one_record`] lists them) it
    /// is a limit and no defect, as where the surgery left an edge between
    /// two faces of one spline record ([`EulerOpError::OutlivesMerge`]).
    /// So is a blend whose support the act would move and which does not
    /// certify there ([`EulerOpError::BandUnrestated`]). Refused under both
    /// failure regimes.
    OneRecordUncertified {
        /// The re-chart's refusal.
        error: EulerOpError,
    },
    /// A run whose every link reads one carrier, where no record the run
    /// wears holds every cell the merge would move within ε (or a record
    /// worn outside the run does not): in band or definite, the input's
    /// geometry, refused before either failure regime applies, since which link
    /// to leave unglued would be a guess
    /// ([`crate::one_record::ClassUnheld`]).
    ClassUnheld {
        /// The class reading's refusal.
        refusal: crate::one_record::ClassUnheld,
    },
    /// A face either side of a shared edge has no extent to compare the
    /// pair's carriers over: its box has no claim to make, or its
    /// boundary cannot be walked. Tier 2 does not read either, and the
    /// merge's own entry gate is tier 2. It ends in the defect ending,
    /// and whether only the kernel can build such a face, or a stored
    /// body can carry one, is open
    /// (`work/topo/merge-faces-undescribed-ending-is-a-typed-kernel-defect.md`).
    PairExtentUnread {
        /// The face whose extent does not read.
        face: FaceKey,
    },
    /// Two faces either side of a shared edge lie on splines, and neither
    /// their nets nor their points decide whether one record holds both
    /// ([`geom_brep::one_net::NetsUndecided`]): one surface on two
    /// nets that the kernel does not compare yet reads so. Nets that a band
    /// alone leaves open are [`MergeCoplanarError::Escalated`] with
    /// [`MergeDecision::NeighbourCoincidence`]. Refused under both failure
    /// regimes, since the merge would else pass the pair as two faces.
    NeighbourNetsUndecided {
        /// The two faces.
        faces: [FaceKey; 2],
        /// Why the nets do not decide.
        why: geom_brep::one_net::NetsUndecided,
    },
    /// After absorbing a group, the survivor's loops admit no unique
    /// positively-wound outline, so the outer/ring roles cannot be
    /// assigned; refused rather than guessed. The intra-face `kemr`
    /// designates its ring provisionally and the winding resolves it.
    /// A loop whose turn is not read is not this variant: it is
    /// [`MergeCoplanarError::Escalated`] with
    /// [`MergeDecision::LoopTurn`].
    MergedFaceRoleAmbiguous {
        /// The merged survivor face.
        face: FaceKey,
        /// Why no loop is the unique outline.
        verdict: OutlineVerdict,
    },
    /// A decision of the merge could not be taken at this tolerance —
    /// typed, never guessed.
    Escalated {
        /// The decision, which the refusal's ending follows from.
        decision: MergeDecision,
        /// Its diagnostics: the margin in band, or the one a rung
        /// decided at zero where zero does not pass.
        diag: Indeterminate,
    },
    /// The run's tolerance cannot form a valid band.
    Band {
        /// The band construction failure.
        error: BandError,
    },
    /// The curved role pass's completion of a face's rows refused: a
    /// join that re-cut the face's loops dropped them, and the pass
    /// reads the face's lift off a copy completed afresh
    /// ([`crate::pcurves`]' completion). The completion's first refusal,
    /// escalations included, is carried as it is. The body is untouched,
    /// exactly as on every other variant.
    Pcurve {
        /// The completion's typed refusal.
        source: crate::pcurves::PcurveMintError,
    },
    /// The join the public merge door ends with ([`Body::join_edges`](crate::construction::Construct::join_edges))
    /// refused on the merged body: a reading in the band, a carrier the
    /// joined edge cannot be run on, or the kill's own refusal. The
    /// body is untouched, exactly as on every other variant.
    Join {
        /// Why the join refused.
        refusal: crate::JoinRefusal,
    },
    /// A kept face's boundary edge could not be re-described against
    /// the two faces the merge left it between.
    KeptBoundaryUndescribed {
        /// The kept face.
        face: FaceKey,
        /// Its boundary edge.
        edge: EdgeKey,
        /// What could not be done.
        failure: EdgeDescribeFailure,
        /// The attachment gate's refusal of the description, where one
        /// was offered.
        cause: Option<Box<EulerOpError>>,
        /// Whether that description was offered on a fitted (spline)
        /// carrier, whose miss may be the fit's limit
        /// ([`undescribed_ending`]).
        fitted: bool,
    },
    /// A kept face's boundary edge read smooth at its witness reads its
    /// two faces meeting at a corner at one station and smoothly at its
    /// neighbour, so it is certifiable as neither (D2's mixed edge), or
    /// a corner at every station, refuting the smooth reading. Refused,
    /// never guessed.
    KeptBoundaryMixed {
        /// The kept face.
        face: FaceKey,
        /// Its boundary edge.
        edge: EdgeKey,
        /// The two stations that disagree; `None` where every station
        /// reads a corner.
        stations: Option<geom_brep::MixedStations>,
    },
    /// Whether a kept face's boundary edge lies on both faces it bounds
    /// could not be decided at this tolerance: its line chord reads
    /// within the band of one of their surfaces and not clearly on it
    /// ([`edge_on_faces_reading`]),
    /// so the edge has no certified description. Refused, never
    /// guessed.
    KeptBoundaryOffFace {
        /// The kept face.
        face: FaceKey,
        /// Its boundary edge.
        edge: EdgeKey,
        /// Its diagnostics.
        diag: Indeterminate,
    },
    /// Whether the two faces at a kept face's boundary edge cross or
    /// meet smoothly could not be decided at this tolerance, so the edge
    /// has no honest description: refused, never guessed.
    KeptBoundaryUndecided {
        /// The kept face.
        face: FaceKey,
        /// Its boundary edge.
        edge: EdgeKey,
        /// The must-carry rule's escalation, whole.
        escalation: geom_brep::MustCarryEscalation,
    },
}

/// What the edge describer could not do at one edge
/// ([`MergeCoplanarError::KeptBoundaryUndescribed`],
/// [`crate::BooleanError::EdgeUndescribed`]).
///
/// **Not carried by the façade.** Every refusal it rides ends in the
/// kernel's own ending ([`undescribed_ending`]): the defect ending or the
/// last resort; or, where the gate measured a size of the two faces in
/// band, in that decision's lever, which rides `cause` and not this arm. So nothing branches on the arm. Falsifier:
/// an arm a move of the geometry reaches with no `cause`, which would owe
/// its own decision and lever rather than a carry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeDescribeFailure {
    /// The edge carries no certified curve to re-describe, or its
    /// halves, faces, vertices or surfaces do not resolve.
    NotWalkable,
    /// The two faces' intersection does not certify on the edge's
    /// carrier.
    Intersection,
    /// Their tangency does not certify on the edge's carrier.
    Tangency,
    /// Its curve's image in its face's chart does not certify.
    Chart,
    /// Its curve does not certify as the pair its two faces'
    /// surfaces under-determine (incidence on both).
    Pair,
    /// A spline face it bounds has no one normal where its dihedral is
    /// read: the point lies on a crease of the face's chart, on the line
    /// where a closed chart's two ends meet at a corner, or on a point
    /// where the chart's normal vanishes ([`geom_brep::SeamEscalation::Crease`]).
    Crease,
    /// A spline face it bounds has no image of it in its chart to read
    /// the face's normal at: [`crate::pcurves::pcurve_of`] derives none, or
    /// it is a null edge, which has no carrier.
    Unplaced,
    /// Its faces read as meeting smoothly where a spline face's point was
    /// read off a fit, which no smooth reading is every admitted fit's
    /// ([`geom_brep::SeamEscalation::SmoothAtAFit`]): the lane's frontier.
    SmoothAtAFit,
}

impl EdgeDescribeFailure {
    /// The failure, as a clause with no colon or dash of its own.
    pub(crate) const fn clause(self) -> &'static str {
        match self {
            Self::NotWalkable => {
                "it carries no certified curve, or its faces, vertices or surfaces do not resolve"
            }
            Self::Intersection => "its two faces' intersection does not certify on its curve",
            Self::Tangency => "its two faces' tangency does not certify on its curve",
            Self::Chart => "its curve does not certify as an image in its face's chart",
            Self::Pair => "its curve does not certify as lying on both its faces' surfaces",
            Self::Crease => {
                "it meets a crease, a closed seam or a pinch in the parameterization of a \
                 spline face it bounds, where that face has no single direction to read the \
                 angle between its faces by"
            }
            Self::Unplaced => {
                "it has no image in the parameterization of a spline face it bounds to read \
                 that face's direction at"
            }
            Self::SmoothAtAFit => {
                "its faces read as meeting smoothly at a point a fitted boundary placed, and \
                 another fit the boundary's certificate admits could read otherwise"
            }
        }
    }
}

/// Why the edge describer refused one edge, before a door words it:
/// the merge door as [`MergeCoplanarError::KeptBoundaryUndescribed`] /
/// [`MergeCoplanarError::KeptBoundaryUndecided`], the boolean in its
/// own vocabulary.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum DescribeRefusal {
    /// The edge could not be described, with the attachment gate's
    /// refusal where a description was offered to it.
    Failed {
        edge: EdgeKey,
        failure: EdgeDescribeFailure,
        cause: Option<Box<EulerOpError>>,
        fitted: bool,
    },
    /// A reading of its two faces could not decide.
    Undecided {
        edge: EdgeKey,
        escalation: geom_brep::MustCarryEscalation,
    },
    /// Its line chord reads within the band of one of its two faces'
    /// surfaces, and not clearly on it ([`edge_on_faces_reading`]).
    OffFace { edge: EdgeKey, diag: Indeterminate },
    /// Read smooth at its witness, its faces meet at a corner at one
    /// station and smoothly at its neighbour
    /// ([`geom_brep::MustCarryVerdict::Mixed`]), or at a corner at every
    /// station (`None`, [`geom_brep::MustCarryVerdict::Transverse`]).
    Mixed {
        edge: EdgeKey,
        stations: Option<geom_brep::MixedStations>,
    },
}

/// The question an edge read in band of a face it bounds asks, about
/// `$edge` as its door names it: the Boolean's `EdgeOnFaces`, the merge
/// door's [`MergeCoplanarError::KeptBoundaryOffFace`], the split's
/// `EdgeOnFacesEscalated`.
macro_rules! edge_on_faces_subject {
    ($edge:literal) => {
        concat!("whether ", $edge, " lies on both faces it bounds")
    };
}
pub(crate) use edge_on_faces_subject;

/// Its lever, after the door's own mover, about `$meets`: the residual
/// passes only at zero, so no tolerance is its recourse. An edge that
/// ends on the face cannot lie clearly off it, so the clearance it needs
/// there is an angle.
macro_rules! edge_on_faces_lever {
    ($mover:expr, $meets:literal) => {
        concat!(
            $mover,
            " so each edge and vertex that meets ",
            $meets,
            " lies clearly on it or clearly off it, and an edge that ends on it leaves it at a \
             clear angle"
        )
    };
}

/// [`edge_on_faces_lever!`] at the Boolean and the merge door.
pub(crate) const EDGE_ON_FACES_LEVER: &str =
    edge_on_faces_lever!(geom_core::coincidence_move_arm!(), "a face");

/// [`edge_on_faces_lever!`] at the split, whose plane is the first lever.
pub(crate) const EDGE_ON_PLANE_LEVER: &str =
    edge_on_faces_lever!(geom_core::split_plane_recourse!(), "the plane");

/// An edge along the split's cut read in band of a face it bounds, in
/// the split's words: its finish's describer and its join's section chord
/// end.
pub(crate) fn edge_on_plane_refusal(diag: &Indeterminate) -> String {
    diag.undecided(
        edge_on_faces_subject!("an edge along the cut"),
        diag.lever_ending(EDGE_ON_PLANE_LEVER),
    )
    .to_string()
}

/// **Whether an attachment refusal is an edge's own reading on its
/// faces**, the input's (D9 row 1), at every door that describes an edge
/// between vertices an earlier reading placed: its carrier's residual
/// against a surface it lies on, or its chart image's, read in band, on a
/// line carrier. A line is the chord between those vertices, so its miss
/// is their offset plus a few ulp of coordinates, within the share of
/// the band K's headroom presumes (`crate::validate::resolved`'s
/// premise). A line against a plane is read at the line's two ends and
/// nowhere else (`geom_brep`'s within-band reader): an end whose enclosure
/// excludes zero is a measured value
/// (`geom_brep::AnalyticRung3Refusal::Escalated` on its `HullValue`
/// limb), which reads as the input's like the sampled one; an end whose
/// enclosure holds zero is only an upper bound, and the refusal stays
/// the kernel's limit (`geom_brep::AnalyticRung3Refusal::KernelLimit`).
pub(crate) fn edge_on_faces_reading(
    carrier: geom::CurveKind,
    refusal: &EulerOpError,
) -> Option<Indeterminate> {
    let EulerOpError::DescriptionUncertified { error, .. } = refusal else {
        return None;
    };
    match (carrier, error) {
        (
            geom::CurveKind::Line,
            geom_brep::CertifyError::Escalated {
                check:
                    geom_brep::CertCheck::SurfaceResidual { .. }
                    | geom_brep::CertCheck::ChartResidual
                    | geom_brep::CertCheck::StatedImage,
                cause,
                ..
            },
        ) => Some(*cause),
        (
            geom::CurveKind::Line,
            geom_brep::CertifyError::AnalyticRung3(geom_brep::AnalyticRung3Refusal::Escalated {
                operand: Some(geom::SurfaceKind::Plane),
                limb: geom_brep::Rung3Limb::HullValue,
                cause,
            }),
        ) => Some(*cause),
        _ => None,
    }
}

/// An attachment refusal's payload without its ending: a definite
/// residual's check, sample and miss; any other certification
/// refusal's own words ([`geom_brep::CertifyError`]'s `Display`); any
/// other refusal's whole text. The door reporting it gives the ending.
pub(crate) fn refusal_payload(cause: &EulerOpError) -> String {
    match cause {
        EulerOpError::DescriptionUncertified {
            error:
                geom_brep::CertifyError::ResidualExceeded {
                    check,
                    sample,
                    margin,
                },
            ..
        } if *sample != geom_brep::certify::NOT_A_SAMPLE => {
            format!("{check} at sample {sample} is {margin:e}, definitely past the tolerance")
        }
        EulerOpError::DescriptionUncertified { error, .. } => error.to_string(),
        other => other.to_string(),
    }
}

/// The certification refusal of an undescribed edge, where the gate gave
/// one.
fn uncertified(cause: Option<&EulerOpError>) -> Option<&geom_brep::CertifyError> {
    match cause {
        Some(EulerOpError::DescriptionUncertified { error, .. }) => Some(error),
        _ => None,
    }
}

/// The ending of an edge the describer could not describe, at every run
/// door: the certification's own of a description the kernel built, on a
/// `fitted` carrier or an exact one
/// ([`geom_brep::CertifyError::built_ending`]); with no certification
/// refusal, the defect ending, since the describer's walk broke. At the
/// import door a defect is the file's. After its joint, and empty where the
/// refusal is read at no door.
pub(crate) fn undescribed_ending(
    cause: Option<&EulerOpError>,
    fitted: bool,
    at: Option<geom_brep::recourse::ReadAt>,
) -> String {
    // reads-at: build — the merge built the description, so its ending is a build's
    let Some(door) = geom_brep::recourse::at_build(at) else {
        return String::new();
    };
    let ending = uncertified(cause).map_or_else(
        || geom_brep::recourse::defect_ending(door).to_owned(),
        |error| error.built_ending(fitted, door),
    );
    format!(". {ending}")
}

/// The class of [`undescribed_ending`] on an exact carrier.
///
/// # Errors
///
/// [`geom_core::ladder::Aborts`] where it is the defect ending.
pub(crate) fn undescribed_standing(cause: Option<&EulerOpError>) -> geom_brep::recourse::Standing {
    uncertified(cause).map_or(Err(geom_core::ladder::Aborts), |error| {
        error.built_standing(false)
    })
}

impl DescribeRefusal {
    pub(crate) const fn failed(edge: EdgeKey, failure: EdgeDescribeFailure) -> Self {
        Self::Failed {
            edge,
            failure,
            cause: None,
            fitted: false,
        }
    }

    pub(crate) fn refused(
        edge: EdgeKey,
        failure: EdgeDescribeFailure,
        cause: EulerOpError,
        fitted: bool,
    ) -> Self {
        Self::Failed {
            edge,
            failure,
            cause: Some(Box::new(cause)),
            fitted,
        }
    }

    pub(crate) const fn off_face(edge: EdgeKey, diag: Indeterminate) -> Self {
        Self::OffFace { edge, diag }
    }

    pub(crate) const fn undecided(
        edge: EdgeKey,
        escalation: geom_brep::MustCarryEscalation,
    ) -> Self {
        Self::Undecided { edge, escalation }
    }

    const fn edge(&self) -> EdgeKey {
        match *self {
            Self::Failed { edge, .. }
            | Self::Undecided { edge, .. }
            | Self::OffFace { edge, .. }
            | Self::Mixed { edge, .. } => edge,
        }
    }
}

/// The recourse of the decision whether the faces at a kept face's
/// boundary edge cross or meet smoothly, shared by its refused arms.
const CROSS_OR_SMOOTH: &str =
    geom_core::move_recourse!("so the faces at that edge clearly cross or are clearly smooth");

impl MergeCoplanarError {
    /// The door's refusal for `refusal` at one of `boundary`'s edges,
    /// naming the kept face it was walked from.
    pub(crate) fn of_kept_boundary(
        boundary: &[(FaceKey, EdgeKey)],
        refusal: DescribeRefusal,
    ) -> Self {
        let Some(&(face, _)) = boundary.iter().find(|(_, e)| *e == refusal.edge()) else {
            unreachable!(
                "merge_coplanar_faces: the describer refused edge {:?}, which is not on the \
                 worklist it was handed — it describes only the edges it is given",
                refusal.edge()
            )
        };
        match refusal {
            DescribeRefusal::Failed {
                edge,
                failure,
                cause,
                fitted,
            } => Self::KeptBoundaryUndescribed {
                face,
                edge,
                failure,
                cause,
                fitted,
            },
            DescribeRefusal::Undecided { edge, escalation } => Self::KeptBoundaryUndecided {
                face,
                edge,
                escalation,
            },
            DescribeRefusal::OffFace { edge, diag } => {
                Self::KeptBoundaryOffFace { face, edge, diag }
            }
            DescribeRefusal::Mixed { edge, stations } => Self::KeptBoundaryMixed {
                face,
                edge,
                stations,
            },
        }
    }

    /// The describer's refusal this one words, for a caller that words
    /// it in its own vocabulary; `None` for every other refusal.
    pub(crate) fn kept_boundary(&self) -> Option<DescribeRefusal> {
        match self {
            Self::KeptBoundaryUndescribed {
                edge,
                failure,
                cause,
                fitted,
                ..
            } => Some(DescribeRefusal::Failed {
                edge: *edge,
                failure: *failure,
                cause: cause.clone(),
                fitted: *fitted,
            }),
            Self::KeptBoundaryUndecided {
                edge, escalation, ..
            } => Some(DescribeRefusal::undecided(*edge, *escalation)),
            Self::KeptBoundaryOffFace { edge, diag, .. } => {
                Some(DescribeRefusal::off_face(*edge, *diag))
            }
            Self::KeptBoundaryMixed { edge, stations, .. } => Some(DescribeRefusal::Mixed {
                edge: *edge,
                stations: *stations,
            }),
            _ => None,
        }
    }
}

/// Why the merge test could not read the two faces either side of an
/// edge ([`Body::faces_continue`]).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ContinuationUnread {
    /// The carrier ladder's refusal of the pair.
    Carrier(CarrierEqError),
    /// The face whose consumed extent does not read, so the pair has
    /// no reach to settle its margins over.
    Extent(FaceKey),
    /// Two spline faces whose nets and points decide nothing of the pair.
    Nets([FaceKey; 2], NetsUndecided),
}

impl ContinuationUnread {
    /// The merge's refusal of the pair: the one map from the
    /// test's refusal to the door's, which check 12 carries too.
    pub(crate) fn merge_refusal(self) -> MergeCoplanarError {
        match self {
            Self::Carrier(error) => carrier_refusal(error),
            Self::Extent(face) => MergeCoplanarError::PairExtentUnread { face },
            Self::Nets(_, NetsUndecided::InBand(diag)) => MergeCoplanarError::Escalated {
                decision: MergeDecision::NeighbourCoincidence,
                diag,
            },
            Self::Nets(faces, why) => MergeCoplanarError::NeighbourNetsUndecided { faces, why },
        }
    }
}

pub(crate) use continuation::Continuation;

/// **Why two faces either side of an edge continue**, and its only three
/// grounds: the module keeps them private, so the merge's grouping
/// proposes a run on nothing else.
mod continuation {
    use super::NetsUndecided;
    use crate::carrier_pair::{PairVerdict, SameCarrier};

    /// **Two faces either side of an edge that continue** (the merge
    /// test, [`crate::Body::faces_continue`]): they wear one surface
    /// record with one `sense`, or the face-pair door decided their
    /// carriers one facing the same way over both faces ([`SameCarrier`],
    /// aligned), or they are faces of one glued class whose senses, each
    /// turned where its record faces apart, agree. A proposal only: the
    /// run it joins acts on its own class reading
    /// ([`crate::Body::class_token`]).
    #[derive(Clone, Debug)]
    pub(crate) struct Continuation<T: geom_brep::ScalarLanes>(Grounds<T>);

    #[derive(Clone, Debug)]
    enum Grounds<T: geom_brep::ScalarLanes> {
        OneKey,
        Read(SameCarrier<T>),
        /// Faces of one glued class of the act.
        Glued,
    }

    impl<T: geom_brep::ScalarLanes> Continuation<T> {
        /// The one-key rung on two faces' records: one surface and one
        /// `sense` continue, one surface and two senses are a slit, and
        /// two surfaces are not this rung's (`None` outside).
        pub(super) fn one_key([r1, r2]: [&crate::entity::Face; 2]) -> Option<Option<Self>> {
            (r1.surface == r2.surface)
                .then(|| (r1.sense == r2.sense).then_some(Self(Grounds::OneKey)))
        }

        /// The face-pair door's verdict on two faces as a continuation:
        /// one carrier facing the same way; none for two carriers or a
        /// slit.
        ///
        /// # Errors
        ///
        /// Why, where two splines' nets and points decide nothing.
        pub(super) fn read(verdict: PairVerdict<T>) -> Result<Option<Self>, NetsUndecided> {
            Ok(verdict
                .settled()?
                .one()
                .filter(SameCarrier::aligned)
                .map(|same| Self(Grounds::Read(same))))
        }

        /// Two faces of one glued class: they continue where their
        /// senses, each turned where its record faces apart from the
        /// class's, agree (`agree`).
        pub(super) fn glued(agree: bool) -> Option<Self> {
            agree.then_some(Self(Grounds::Glued))
        }

        /// The door's verdict this continuation stands on; none on the
        /// one-key and glued rungs.
        pub(crate) fn verdict(&self) -> Option<&SameCarrier<T>> {
            match &self.0 {
                Grounds::OneKey | Grounds::Glued => None,
                Grounds::Read(same) => Some(same),
            }
        }
    }
}

/// What check 12 reads of a pair the merge does not leave standing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum UnmergedReading {
    /// The merge glues the pair.
    Glued,
    /// The merge test does not read the pair.
    Unread(ContinuationUnread),
    /// The merge test continues a curved pair, and the merge, run on a
    /// copy of the body to learn whether it glues or records it as
    /// skipped, refuses the call.
    Refused(MergeCoplanarError),
}

/// A pair the merge does not leave standing at rest.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UnmergedPair {
    /// The shared edge.
    pub(crate) edge: EdgeKey,
    /// The faces either side of it, `he_plus`'s first.
    pub(crate) faces: [FaceKey; 2],
    /// What the merge makes of it.
    pub(crate) reading: UnmergedReading,
}

impl UnmergedPair {
    /// The merge's refusal of the pair, where it has one.
    pub(crate) fn refusal(&self) -> Option<MergeCoplanarError> {
        match &self.reading {
            UnmergedReading::Glued => None,
            UnmergedReading::Unread(unread) => Some(unread.clone().merge_refusal()),
            UnmergedReading::Refused(error) => Some(error.clone()),
        }
    }
}

/// **Maximal faces at rest** (`docs/DESIGN.md`, maximal faces; Ev's
/// PR 7891 ruling): every pair either side of an edge, in edge-arena
/// order, that [`Body::merge_coplanar_faces`] would glue or cannot
/// read, so a body with none is exactly one the merge leaves as it is.
///
/// Every pair is read by the merge's own test ([`Body::faces_continue`])
/// over the merge's own enumeration ([`Body::adjacent_pairs`]). A planar
/// pair that continues is glued: a planar run's inventory refusal
/// refuses the merge's call, never stands. A curved pair that continues
/// stands at rest where the merge records its run as skipped (a period
/// cut, a shape outside its inventory), and only there, so the merge is
/// run on a copy of the body to learn which, where any curved pair
/// continues ([`Body::merged_copy`]); a curved pair it glues is
/// reported, and where that run refuses its call, every continuing curved
/// pair is reported with the refusal, except on a body that is not a
/// closed solid, which tier 2 names and the merge does not read.
pub(crate) fn unmerged_pairs<'b, T: crate::props::AtRestPolicy>(
    body: impl Into<Subject<'b, T>>,
    band: Band,
    tol: Tol,
) -> Vec<UnmergedPair> {
    let subject = body.into();
    let body = subject.body();
    let mut found = Vec::new();
    let mut curved = Vec::new();
    let mut balls = FaceBalls::of(subject, band);
    for (at, (edge, plus, minus)) in body.adjacent_pairs().enumerate() {
        let faces = [plus.face, minus.face];
        let records = faces.map(|f| body.proven_face(f).record());
        let reading = match Body::pair_continues(&mut balls, faces, records) {
            Ok(None) => continue,
            Ok(Some(_)) if faces.iter().all(|&f| face_plane(body, f).is_some()) => {
                UnmergedReading::Glued
            }
            Ok(Some(_)) => {
                curved.push((at, edge, faces));
                continue;
            }
            Err(unread) => UnmergedReading::Unread(unread),
        };
        found.push((
            at,
            UnmergedPair {
                edge,
                faces,
                reading,
            },
        ));
    }
    if !curved.is_empty() {
        let outcome = Body::merged_copy(subject, tol, (&[], &HeldInputs::new()), body.wall_cuts)
            .map(|(outcome, _)| outcome);
        for (at, edge, faces) in curved {
            let reading = match &outcome {
                Ok(outcome) => {
                    let glued = outcome.groups.iter().any(|g| {
                        faces
                            .iter()
                            .all(|&f| g.kept == f || g.absorbed.contains(&f))
                    });
                    if !glued {
                        continue;
                    }
                    UnmergedReading::Glued
                }
                // A body that is not a closed solid is named by tier 2's
                // own findings; the merge, which runs on closed solids
                // only, says nothing about its pairs.
                Err(MergeCoplanarError::InputNotClosed { .. }) => continue,
                Err(error) => UnmergedReading::Refused(error.clone()),
            };
            found.push((
                at,
                UnmergedPair {
                    edge,
                    faces,
                    reading,
                },
            ));
        }
    }
    found.sort_by_key(|&(at, _)| at);
    found.into_iter().map(|(_, pair)| pair).collect()
}

/// The merge's refusal of the ladder's `error` on the pair `faces`.
fn carrier_refusal(error: CarrierEqError) -> MergeCoplanarError {
    match error {
        CarrierEqError::Undecided { coincidence, .. } => MergeCoplanarError::Escalated {
            decision: MergeDecision::NeighbourCoincidence,
            diag: coincidence.reported(),
        },
        CarrierEqError::Escalated { rung, diag } => MergeCoplanarError::Escalated {
            decision: MergeDecision::Neighbours(rung),
            diag,
        },
    }
}

/// Why a merged face has no unique outline
/// ([`MergeCoplanarError::MergedFaceRoleAmbiguous`]), each loop's
/// winding read about the face's outward normal.
///
/// `SeveralPositive` and `AllNegative` are the ROLE decision's
/// verdicts, not the winding's: every loop's turn was read, and it is
/// the count of outlines among them that is wrong. A turn that is not
/// read is its own refusal ([`MergeDecision::LoopTurn`]), never one of
/// these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutlineVerdict {
    /// Several loops wind positively: each bounds a region of its own,
    /// and one face bounds one connected region.
    SeveralPositive {
        /// The positively-wound loops, outline slot first.
        loops: Vec<LoopKey>,
    },
    /// No loop winds positively or zero, and this one has no winding
    /// (`crate::loop_winding`'s `Unwound`: a spiric or spline edge whose
    /// area has no certified enclosure, or a self-loop whose curve has
    /// not arrived): it may be the outline, and
    /// which loop is cannot be read.
    UnsupportedWinding {
        /// The first such loop, outline slot first.
        r#loop: LoopKey,
    },
    /// Every loop winds negatively or is one point (which bounds
    /// no area): none bounds the face, so the face's sense disagrees
    /// with its boundary.
    AllNegative,
}

/// Which decision [`MergeCoplanarError::Escalated`] could not take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MergeDecision {
    /// A rung of the plane identity reading two unglued planar
    /// faces either side of an edge, as the Boolean's maximal-faces
    /// gate reads an operand's
    /// ([`crate::BooleanDecision::Neighbours`]).
    Neighbours(PlaneRung),
    /// Whether two unglued faces either side of an edge lie on one
    /// carrier: their coincidence margin, or the bound of their
    /// displacement over both faces (two planes' gap over the faces'
    /// boundaries, any other kind's over a ball enclosing both), lies in
    /// band, where the face-pair door decides neither one carrier nor
    /// two.
    NeighbourCoincidence,
    /// Which way a loop of the merged face turns about its normal,
    /// which decides the outline among its loops, and why that is not read
    /// ([`crate::LoopTurnUnread`]).
    LoopTurn(crate::LoopTurnWhy),
}

/// The maximal-faces gate's lever: the one move that takes two
/// neighbouring faces off the question, whichever rung asked it.
pub(crate) const NEIGHBOUR_LEVER: &str = "merge the two faces into one \
                               (merge_coplanar_faces), or \
                               tilt one to meet at a clear angle along an edge spanning \
                               clearly more than the tolerance";

/// Whether two neighbouring faces meet at an angle: the margin is the
/// normals' sine over the shared edge's extent, and a definitely positive
/// one (a clear angle) passes.
pub(crate) const NEIGHBOUR_BEND: SizedDecision = SizedDecision {
    lever: NEIGHBOUR_LEVER,
    size: "bend across their shared edge",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// Whether two neighbouring faces of one operand lie on one plane, as
/// the maximal-faces gate reads the offset between their planes (F7):
/// either definite sign passes, a decided zero is a pair the producing
/// operation should have merged (`crate::BooleanError::NonMaximalFaces`), and
/// an offset in band refuses (`BooleanError::CoplanarNeighbours`).
/// Declarations name pairs across the operands, so none settles it.
pub(crate) const NEIGHBOUR_OFFSET: SizedDecision = SizedDecision {
    lever: NEIGHBOUR_LEVER,
    size: "offset between the two faces' planes",
    passes: SizedPass::NonZero,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The maximal-faces gate's ending for an offset in band: the lever,
/// and the tolerance its margin gives.
pub(crate) fn neighbour_ending(offset: &Indeterminate) -> String {
    // reads-at: build — the maximal-faces gate runs inside the Boolean's build
    NEIGHBOUR_OFFSET.recourse(RefusedArm::Undecided(offset), Reading::Build)
}

impl MergeDecision {
    /// What the decision decides, as a clause with no colon or dash of
    /// its own.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::Neighbours(_) => "whether the two faces either side of an edge lie on one plane",
            Self::NeighbourCoincidence => {
                "whether the two faces either side of an edge lie on one surface"
            }
            Self::LoopTurn(why) => why.subject(),
        }
    }

    /// The one ending an escalation of this decision carries, read at
    /// `at`.
    pub(crate) fn ending(self, diag: &Indeterminate, at: geom_brep::recourse::ReadAt) -> String {
        match self {
            Self::Neighbours(rung) => {
                let arm = RefusedArm::Undecided(diag);
                // reads-at: build — both doors that ask it build
                let built = Reading::Build;
                match rung {
                    PlaneRung::Parallel => NEIGHBOUR_BEND.recourse(arm, built),
                    PlaneRung::Orientation => LeverOnly {
                        lever: NEIGHBOUR_LEVER,
                    }
                    .recourse(arm, built),
                    PlaneRung::Norm => Unsized::Defect.recourse(arm, built),
                }
            }
            Self::NeighbourCoincidence => neighbour_ending(diag),
            Self::LoopTurn(why) => why.end(diag, None).render(at),
        }
    }
}

impl MergeCoplanarError {
    pub(crate) fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        use geom_brep::recourse::read_at;
        // The ending a refusal of the merge's own structure gets where it
        // is read at a door: the kernel built the body it merges, or the
        // body it built, wrong (the shared defect ending at that door);
        // nothing where it is read at no door (its `Display`).
        let defect = || {
            at.map(|at| format!(". {}", geom_brep::recourse::defect_ending(at)))
                .unwrap_or_default()
        };
        // A configuration the merge does not take yet: row 2.
        let not_yet = || {
            at.map(|_| format!(". {}", geom_core::NOT_YET_ENDING))
                .unwrap_or_default()
        };
        match self {
            Self::InputNotClosed { errors } => write!(
                f,
                "the body the coplanar merge was handed is not structurally sound ({} \
                 findings){}",
                errors.len(),
                defect()
            ),
            Self::ResultNotClosed { errors } => write!(
                f,
                "the body the coplanar merge produced is not structurally sound ({} \
                 findings), so the merge is refused{}",
                errors.len(),
                defect()
            ),
            Self::GroupNotClosed { errors } => write!(
                f,
                "one group of faces the coplanar merge joined is not structurally sound once \
                 joined ({} findings), so that group is left unmerged and the run continues{}",
                errors.len(),
                defect()
            ),
            Self::GroupKindSplit {
                face,
                kind,
                other,
                other_kind,
            } => {
                write!(
                    f,
                    "merge_coplanar_faces: group members {face} ({}) and {other} ({}) are \
                     one group but not one surface kind — the run is neither planar nor \
                     curved; re-check the shared surface key that joined them",
                    kind.name(),
                    other_kind.name()
                )?;
                if [*kind, *other_kind].contains(&MergeKind::Pending) {
                    write!(
                        f,
                        " (a pending face describes no locus and is never one recipe surface \
                         with a described face)"
                    )?;
                }
                Ok(())
            }
            // A caller handing the merge an unevaluable surface can give
            // it a real one; at rest the body holding it is damaged.
            Self::PoisonedSurfaceDescription { .. } => write!(
                f,
                "a face's surface is a spline net with a control point that is not a finite \
                 number, so it cannot be evaluated{}",
                at.map(|at| if at.is_build() {
                    ". Recourse: give the face a surface whose control points are finite \
                     (Body::set_face_surface) before merging"
                        .to_owned()
                } else {
                    format!(". {}", geom_brep::recourse::defect_ending(at))
                })
                .unwrap_or_default()
            ),
            Self::UnsupportedConfiguration { .. } => write!(
                f,
                "an edge the coplanar merge would remove runs between two loops of one face, \
                 which the merge does not take{}",
                not_yet()
            ),
            Self::PeriodClosure { .. } => write!(
                f,
                "removing an edge between curved faces would close their surface's full \
                 period, which the coplanar merge does not do: such a run keeps its cut{}",
                not_yet()
            ),
            Self::CutsWait { .. } => write!(
                f,
                "faces of a curved wall keep the edges between them until the last step of the \
                 operation, which alone sees whether the wall closes round its surface{}",
                not_yet()
            ),
            Self::ChartVertex { .. } => write!(
                f,
                "an edge between curved faces ends where the parametrization of their \
                 surface comes to a point (a sphere's pole, a cone's apex), and the merged \
                 face needs a vertex there: the coplanar merge keeps the edge{}",
                not_yet()
            ),
            Self::WholeOutline { .. } => write!(
                f,
                "an edge the coplanar merge would remove is all that is left of the merged \
                 face's outline, and a face with no outline is not one it makes{}",
                not_yet()
            ),
            Self::CapWithNoVertex { .. } => write!(
                f,
                "faces of a ring that meet inside a cap keep the edges between them, since a \
                 later cut round the cap starts from those: the coplanar merge does not take \
                 them out{}",
                not_yet()
            ),
            Self::HoleOfNoWidth { .. } => write!(
                f,
                "faces of a curved wall keep the edges between them, since without those a slit \
                 in the wall would be a hole of no width, which no face may have{}",
                not_yet()
            ),
            Self::WithheldRunNotWhole { .. } => write!(
                f,
                "faces that the coplanar merge moved onto one surface together would also \
                 merge in parts, or stay apart round a cap, and it does not take the two at \
                 once{}",
                not_yet()
            ),
            Self::Op { error } => write!(f, "merge_coplanar_faces: {}", read_at(error, at)),
            Self::OneRecordUncertified {
                error: error @ EulerOpError::BandUnrestated { .. },
            } => write!(f, "merge_coplanar_faces: {error}"),
            Self::OneRecordUncertified {
                error: error @ EulerOpError::OutlivesMerge { .. },
            } => write!(f, "merge_coplanar_faces: {error}{}", not_yet()),
            Self::OneRecordUncertified { error } => {
                write!(
                    f,
                    "merge_coplanar_faces: a face the merge decided one carrier with its run \
                     does not certify on the record the run was left on: {error}"
                )?;
                if error.past_the_class_reading() {
                    write!(f, "{}", not_yet())
                } else {
                    // reads-at: build — the merge built the record, at a build
                    let at = geom_brep::recourse::at_build(at);
                    write!(f, "{}", geom_brep::recourse::defect_after(at))
                }
            }
            Self::ClassUnheld { refusal } => write!(f, "merge_coplanar_faces: {refusal}"),
            Self::PairExtentUnread { face } => write!(
                f,
                concat!(
                    "merge_coplanar_faces: ",
                    crate::merge_faces::extent_unread!("a face's"),
                    ", so face {}'s carrier is not compared with its neighbour's{}"
                ),
                face,
                at.map(|at| format!(
                    ". {}",
                    Unsized::Defect.recourse(RefusedArm::SignCertain(None), at)
                ))
                .unwrap_or_default()
            ),
            Self::NeighbourNetsUndecided { why, .. } => write!(
                f,
                "two faces either side of an edge lie on spline surfaces that the coplanar \
                 merge cannot tell to be one or two: {}{}",
                match why {
                    NetsUndecided::NoBasis => {
                        "their control nets are on two bases, and no point it tried \
                         of one face stands off the other's surface"
                    }
                    NetsUndecided::InBand(_) => {
                        "their control nets are within the tolerance band of each other, \
                         and not decided the same"
                    }
                    NetsUndecided::Past(_) => {
                        "their control nets stand apart, and no point it tried of one \
                         face stands off the other's surface"
                    }
                    NetsUndecided::Folded(_) => {
                        "the surface lies on itself folded over, so which way each \
                         face looks is not decided"
                    }
                },
                not_yet()
            ),
            Self::MergedFaceRoleAmbiguous { face, verdict } => match verdict {
                OutlineVerdict::SeveralPositive { loops } => write!(
                    f,
                    "{} loops of the merged face {face} each wind counterclockwise about its \
                     outward normal ({}), so each bounds a region of its own and one \
                     face cannot bound them all. Recourse: reshape the merged faces so their \
                     union is one connected region",
                    loops.len(),
                    geom_core::prose::List(loops)
                ),
                OutlineVerdict::UnsupportedWinding { r#loop } => write!(
                    f,
                    "no loop of the merged face {face} winds counterclockwise about its \
                     outward normal, and the kernel does not read loop {loop}'s winding \
                     (spiric edges pinched near a torus's inner equator, or a spline edge \
                     whose area it cannot enclose), so \
                     which loop is the outline is not known. Recourse: bound the merged faces \
                     with line, circle, ellipse or spiric edges, whose winding the kernel reads"
                ),
                OutlineVerdict::AllNegative => write!(
                    f,
                    "every loop of the merged face {face} winds clockwise about its outward \
                     normal or is a single point, so none bounds the face; its sense disagrees \
                     with its boundary. Recourse: orient the faces being merged so each outline \
                     winds counterclockwise about its outward normal, as tier 3 requires at rest"
                ),
            },
            Self::Escalated { decision, diag } => write!(
                f,
                "{}",
                geom_brep::recourse::undecided_at(
                    diag,
                    decision.subject(),
                    at.map(|at| decision.ending(diag, at))
                )
            ),
            Self::Band { error } => write!(f, "{error}"),
            Self::Pcurve { source } => write!(
                f,
                "the coplanar merge could not complete a merged face's pcurve rows, and left \
                 the body untouched: {}",
                read_at(source, at)
            ),
            Self::Join { refusal } => {
                write!(f, "merging coplanar faces: {}", read_at(refusal, at))
            }
            Self::KeptBoundaryUndescribed {
                face,
                edge,
                failure,
                cause,
                fitted,
            } => {
                write!(
                    f,
                    "merge_coplanar_faces: kept face {face}'s boundary edge {edge} cannot be \
                     re-described against the two faces it now lies between: {}",
                    failure.clause()
                )?;
                if let Some(cause) = cause {
                    write!(f, " ({})", refusal_payload(cause))?;
                }
                f.write_str(". The body is untouched")?;
                f.write_str(&undescribed_ending(cause.as_deref(), *fitted, at))
            }
            Self::KeptBoundaryOffFace { diag, .. } => write!(
                f,
                "{}",
                geom_brep::recourse::undecided_at(
                    diag,
                    edge_on_faces_subject!("an edge of a face the merge keeps"),
                    at.map(|at| {
                        geom_brep::recourse::LeverOnly {
                            lever: EDGE_ON_FACES_LEVER,
                        }
                        .recourse(RefusedArm::Undecided(diag), at)
                    })
                )
            ),
            Self::KeptBoundaryUndecided {
                face,
                edge,
                escalation,
            } => {
                let diag = &escalation.diag();
                let (question, ending) = match escalation.rung() {
                    geom_brep::MustCarryRung::Arm => (
                        concat!("whether the edge is ", geom_brep::dihedral_arm_clause!()),
                        at.map(|at| {
                            geom_brep::DIHEDRAL_ARM.recourse(RefusedArm::Undecided(diag), at)
                        }),
                    ),
                    geom_brep::MustCarryRung::Wedge => (
                        "whether the faces at it cross or meet smoothly",
                        Some(CROSS_OR_SMOOTH.to_owned()),
                    ),
                    // The stations' class not carried across the edge: a
                    // limit of the kernel, which no move of the faces
                    // reaches.
                    geom_brep::MustCarryRung::Span => (
                        "whether the faces at it meet along all of it as they meet where it is \
                         read",
                        at.map(|at| {
                            geom_brep::recourse::span_ending(diag, escalation.ran_out(), at)
                        }),
                    ),
                    geom_brep::MustCarryRung::Bend => (
                        "whether the faces at it bend apart",
                        Some(CROSS_OR_SMOOTH.to_owned()),
                    ),
                };
                write!(
                    f,
                    "merge_coplanar_faces: re-describing kept face {face}'s boundary edge \
                     {edge}, {}",
                    geom_brep::recourse::undecided_at(diag, question, ending)
                )
            }
            Self::KeptBoundaryMixed {
                stations: Some(stations),
                ..
            } => write!(
                f,
                "along an edge of a face the merge keeps, {stations}{}",
                // reads-at: at_rest — a stored body is at rest at every run door
                geom_brep::recourse::at_rest(at)
                    .map(|at| format!(
                        ". {}",
                        stations.ending(CROSS_OR_SMOOTH, geom_brep::recourse::defect_ending(at))
                    ))
                    .unwrap_or_default()
            ),
            Self::KeptBoundaryMixed { stations: None, .. } => write!(
                f,
                "an edge of a face the merge keeps reads smooth at its witness but a corner \
                 at every station along it. {CROSS_OR_SMOOTH}"
            ),
        }
    }
}

geom_brep::ended_by_write!(MergeCoplanarError);

impl MergeCoplanarError {
    /// Why the run keeps `edge`, where its delete is refused.
    fn strut_stays(refusal: crate::strut::StrutRefusal, edge: EdgeKey) -> Self {
        use crate::strut::StrutRefusal;
        match refusal {
            StrutRefusal::Singular => Self::ChartVertex { edge },
            StrutRefusal::Curved | StrutRefusal::LoneOutline => Self::WholeOutline { edge },
        }
    }
}

impl std::error::Error for MergeCoplanarError {}

impl From<EulerOpError> for MergeCoplanarError {
    fn from(error: EulerOpError) -> Self {
        Self::Op {
            error: error.from_driver(),
        }
    }
}

// ---- Test-only tear points -------------------------------------
//
// `merge_group` RE-CHECKS each fact it relies on immediately before
// the operator call that could contradict it (the `debug_assert!`
// rows in the surgery), so a refusal of a contradicted variant on a
// production build means the arena moved in the instruction window
// between the proof and the call. Nothing outside a test build can
// reach that window — the door's entry gate refuses a torn INPUT
// before any group is staged — so a test arms one of these points,
// which sit AFTER the re-check and immediately before the call, and
// mutate exactly the fact the re-check just proved. That placement is
// the point: the tear models the window the re-check cannot cover.

/// One falsifiable fact of `merge_group`'s surgery, named where it is
/// established, re-checked and torn.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TearPoint {
    /// Before `ring_move`: makes the ring its own face's outer loop.
    RingBecomesItsFacesOuter,
    /// Before `ring_move`: bends the ring's face onto a foreign shell.
    RingsFaceLeavesTheShell,
    /// Before `kef`: re-parents the dying half onto its mate's loop.
    DyingHalfJoinsItsMatesLoop,
    /// Before `kef`: puts a ring back onto the drained face.
    DrainedFaceRegainsARing,
    /// Before `kev`: collapses the strut edge onto one vertex.
    StrutBecomesASelfLoop,
    /// Before `kemr`: re-parents the duplicate's minus half elsewhere.
    DuplicateHalvesPartCompany,
    /// Before the role pass: drops the survivor's surface. Not a
    /// re-checked fact: a key the role pass looks up after the surgery
    /// has mutated the arena, torn where no input can tear it.
    SurvivorLosesItsSurface,
    /// Before the role pass: drops the point of the survivor's
    /// outline's first vertex (a lookup tear, as above).
    OutlineLosesAPoint,
    /// Before a gate read over several runs of one class: takes the curve
    /// of an edge of the first run's survivor.
    SharedGateMeetsAnEdgeWithNoCurve,
}

#[cfg(test)]
thread_local! {
    static ARMED_TEAR: std::cell::Cell<Option<TearPoint>> = const { std::cell::Cell::new(None) };
}

/// Arms one tear point for the guard's lifetime and disarms on drop,
/// so a panic inside the door — an assertion in the row itself, or a
/// `debug_assert!` in the surgery — cannot leave it armed for the
/// next row on this thread.
#[cfg(test)]
pub(crate) struct ArmedTear;

#[cfg(test)]
impl ArmedTear {
    fn at(point: TearPoint) -> Self {
        ARMED_TEAR.with(|c| c.set(Some(point)));
        Self
    }
}

#[cfg(test)]
impl Drop for ArmedTear {
    fn drop(&mut self) {
        ARMED_TEAR.with(|c| c.set(None));
    }
}

#[cfg(test)]
fn armed_tear() -> Option<TearPoint> {
    ARMED_TEAR.with(std::cell::Cell::get)
}

/// The tear offered before a gate read over several runs.
#[cfg(test)]
fn tear_before_a_shared_gate<T: geom_core::Decide>(body: &mut Body<T>, stage: &[StagedRun]) {
    let ([first, _, ..], Some(TearPoint::SharedGateMeetsAnEdgeWithNoCurve)) = (stage, armed_tear())
    else {
        return;
    };
    let half = body.proven_face(first.rep).half_edges()[0];
    let Some(edge) = body.get_half_edge(half).map(|h| h.edge) else {
        return;
    };
    let halves = {
        let e = body.proven_edge(edge).record();
        [e.he_plus, e.he_minus]
    };
    body.drop_rows(halves);
    let curve = body.proven_edge(edge).record().curve;
    if let Some(slot) = body.curves.get_mut(curve) {
        *slot = crate::null::CurveGeom::NoCarrier(crate::null::NoCarrier::Joint);
    }
}

/// The tear points offered immediately before `ring_move`.
#[cfg(test)]
fn tear_before_ring_move<T: geom_core::Real>(body: &mut Body<T>, ring: LoopKey) {
    let Some(point) = armed_tear() else { return };
    let Some(face_key) = body.get_loop(ring).map(|l| l.face) else {
        return;
    };
    let Some(face) = body.faces.get_mut(face_key) else {
        return;
    };
    match point {
        TearPoint::RingBecomesItsFacesOuter => face.outer = ring,
        TearPoint::RingsFaceLeavesTheShell => face.shell = crate::entity::ShellKey::default(),
        _ => {}
    }
}

/// The tear points offered immediately before `kef`.
#[cfg(test)]
fn tear_before_kef<T: geom_core::Real>(
    body: &mut Body<T>,
    dying_he: crate::entity::HalfEdgeKey,
    edge: EdgeKey,
    dying_face: FaceKey,
) {
    match armed_tear() {
        Some(TearPoint::DyingHalfJoinsItsMatesLoop) => {
            let Some(e) = body.get_edge(edge).cloned() else {
                return;
            };
            let mate = if e.he_plus == dying_he {
                e.he_minus
            } else {
                e.he_plus
            };
            let Some(mates_loop) = body.get_half_edge(mate).map(|h| h.parent_loop) else {
                return;
            };
            if let Some(h) = body.half_edges.get_mut(dying_he) {
                h.parent_loop = mates_loop;
            }
        }
        Some(TearPoint::DrainedFaceRegainsARing) => {
            let Some(outer) = body.get_face(dying_face).map(|f| f.outer) else {
                return;
            };
            if let Some(face) = body.faces.get_mut(dying_face) {
                face.rings.push(outer);
            }
        }
        _ => {}
    }
}

/// The tear point offered immediately before `kev`.
#[cfg(test)]
fn tear_before_kev<T: geom_core::Real>(
    body: &mut Body<T>,
    from_rim: crate::entity::HalfEdgeKey,
    edge: EdgeKey,
) {
    if armed_tear() != Some(TearPoint::StrutBecomesASelfLoop) {
        return;
    }
    let Some(e) = body.get_edge(edge).cloned() else {
        return;
    };
    let mate = if e.he_plus == from_rim {
        e.he_minus
    } else {
        e.he_plus
    };
    let Some(start) = body.get_half_edge(from_rim).map(|h| h.start) else {
        return;
    };
    if let Some(h) = body.half_edges.get_mut(mate) {
        h.start = start;
    }
}

/// The tear point offered immediately before `kemr`.
#[cfg(test)]
fn tear_before_kemr<T: geom_core::Real>(body: &mut Body<T>, he_minus: crate::entity::HalfEdgeKey) {
    if armed_tear() != Some(TearPoint::DuplicateHalvesPartCompany) {
        return;
    }
    if let Some(h) = body.half_edges.get_mut(he_minus) {
        h.parent_loop = LoopKey::default();
    }
}

/// The lookup tears offered immediately before the role pass.
#[cfg(test)]
fn tear_before_role_pass<T: geom_core::Real>(body: &mut Body<T>, survivor: &crate::entity::Face) {
    match armed_tear() {
        Some(TearPoint::SurvivorLosesItsSurface) => {
            body.surfaces.remove(survivor.surface);
        }
        Some(TearPoint::OutlineLosesAPoint) => {
            let point = body
                .get_loop(survivor.outer)
                .and_then(|l| match l.boundary {
                    crate::entity::LoopBoundary::Cycle { first } => body.get_half_edge(first),
                    crate::entity::LoopBoundary::Empty { .. } => None,
                })
                .and_then(|h| body.get_vertex(h.start))
                .map(|v| v.point);
            if let Some(point) = point {
                body.points.remove(point);
            }
        }
        _ => {}
    }
}

/// A fact `merge_group` establishes, **re-checks immediately before**
/// the operator call that could contradict it, and therefore owns.
///
/// A fact the door merely read earlier is worth nothing here: the
/// door's own mutations run in between, and a fact the surgery
/// invalidates itself is not contradicted by an operator reporting
/// it. `kef`'s [`EulerOpError::SameFace`] is the case that taught it —
/// the absorption's `ring_move` drain re-homes the dying loop onto
/// the survivor, so on a nested (membrane-in-a-ring) group the two
/// halves legitimately end up in one face and `SameFace` is an
/// INVENTORY refusal, not a contradiction. Each fact below is
/// re-derived from the arena at the call, so a refusal naming it can
/// only be a tear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EstablishedFact {
    /// The ring being re-homed is not its own face's outer loop
    /// (tier 1 keeps `outer` out of `rings`, and the ring came out of
    /// `rings`).
    RingIsNotItsFacesOuter,
    /// The ring's face and the survivor lie in one shell (they were
    /// found across one edge, and tier 1's edge-adjacency coherence
    /// keeps an edge's two faces in one shell).
    RingAndSurvivorShareAShell,
    /// The absorbed face is ring-free: the drain above re-homed every
    /// ring it had onto the survivor.
    AbsorbedFaceIsRingFree,
    /// The dying half-edge and its mate are in different loops.
    DyingHalvesAreInDifferentLoops,
    /// The strut edge's two halves start at distinct vertices: the
    /// valence-one answer `strut_tip` gives immediately before the
    /// call is that fact's one spelling, so no second re-check
    /// restates it.
    StrutHalvesHaveDistinctEnds,
    /// The duplicate edge's two halves share a loop, which the
    /// intra-face pass verified before choosing `kemr`.
    DuplicateHalvesShareALoop,
}

impl EstablishedFact {
    /// The sentence the re-check proves, for its assertion message.
    fn what(self) -> &'static str {
        match self {
            Self::RingIsNotItsFacesOuter => {
                "the ring being re-homed is not its own face's outer loop"
            }
            Self::RingAndSurvivorShareAShell => "the ring's face and the survivor lie in one shell",
            Self::AbsorbedFaceIsRingFree => "the drain leaves the absorbed face ring-free",
            Self::DyingHalvesAreInDifferentLoops => {
                "the dying half-edge and its mate are in different loops"
            }
            Self::StrutHalvesHaveDistinctEnds => {
                "the strut edge's two halves start at distinct vertices"
            }
            Self::DuplicateHalvesShareALoop => "the duplicate edge's two halves share a loop",
        }
    }
}

/// Where one [`EulerOpError`] falls **at this door**: an inventory
/// refusal, or one that contradicts a fact the door RE-CHECKS at the
/// call ([`Body::merge_coplanar_faces`]'s arena-fault rule),
/// one arm per [`EstablishedFact`]. No other caller of the operator
/// can answer the second question, so it is enumerated here.
///
/// # Which site raises which
///
/// The sites in `merge_group` that can return an [`EulerOpError`],
/// and the whole of what they raise. `R` marks a refusal that is
/// reachable on a tier-1-valid body — the regime's to place — and
/// `C` one this door contradicts. The survivor's kind is not a site:
/// the contract reads it, of every member, before the surgery is
/// handed the group ([`Body::group_contract`]), and the surgery's own
/// re-check of what it was told is a `debug_assert!`, not a lookup
/// that can return. Every key the surgery hands an operator it read
/// from the body, so no site raises [`EulerOpError::Argument`].
///
/// | site | can return |
/// | --- | --- |
/// | `ring_move_unasked` | `RingIsOuter` (C), `CrossShell` (C); its site mint's `Band` (a `tol` that forms no band), never `PcurveMint`: a moved loop is left as found on a spline chart, and a minting door owes no keys-only row |
/// | `kef_minting` | `SameLoop` (C), `SameFace` (**R**), `FaceHasRings` (C); its site mint's, as `ring_move_unasked`'s |
/// | `kev` | `SelfLoopEdge` (C); not its fan-merge refusals, which need a fan that a strut's free end does not have |
/// | `kemr` | `NotSameLoop` (C) |
///
/// The variants the table does not name are inventory refusals like
/// any other variant this door does not contradict; they belong to
/// operators this door does not call: the attachment and split gates
/// (`set_edge_curve`, `split_edge`), the make-side sites (`mev`,
/// `mef`), `kvfs`, `kfmrh`'s cross-solid form, the shell-move door and
/// the null-face door. An arm the door cannot reach cannot be pinned,
/// so the table is documentation; the match below is the census.
///
/// The match producing this is exhaustive on purpose: a new
/// [`EulerOpError`] variant does not compile until someone places it
/// here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OpPlacement {
    /// A statement about the group's mergeability.
    Inventory,
    /// The refusal contradicts a fact this door re-checks immediately
    /// before the call it came back from, so it reports the arena
    /// whatever the variant means elsewhere.
    Contradicts(EstablishedFact),
}

impl OpPlacement {
    /// Places one operator refusal against the facts `merge_group`
    /// re-checks at its calls (the table in [`OpPlacement`]).
    ///
    /// # Panics
    ///
    /// On [`EulerOpError::Argument`]: every key the surgery hands an
    /// operator it read from a tier-1-valid body.
    fn of(error: &EulerOpError) -> Self {
        use EstablishedFact as F;
        use EulerOpError as E;
        match error {
            // ---- Contradicts a re-checked fact. Each arm's re-check
            // is the `debug_assert!` that carries the same
            // `EstablishedFact` in the surgery, or, for the strut,
            // `strut_tip`'s answer just before `kev`. ----
            E::RingIsOuter { .. } => Self::Contradicts(F::RingIsNotItsFacesOuter),
            E::CrossShell { .. } => Self::Contradicts(F::RingAndSurvivorShareAShell),
            E::FaceHasRings { .. } => Self::Contradicts(F::AbsorbedFaceIsRingFree),
            E::SameLoop { .. } => Self::Contradicts(F::DyingHalvesAreInDifferentLoops),
            E::SelfLoopEdge { .. } => Self::Contradicts(F::StrutHalvesHaveDistinctEnds),
            E::NotSameLoop { .. } => Self::Contradicts(F::DuplicateHalvesShareALoop),
            E::Argument(bad) => unreachable!(
                "merge_group handed an operator a stale argument ({bad:?}): every key the \
                 surgery passes it read from the body, which every operator keeps \
                 tier-1-valid"
            ),
            // ---- Inventory. `SameFace` is here and not above: the
            // absorption's own drain re-homes the dying loop onto the
            // survivor, so a nested group meets it on a body that was
            // never torn. ----
            E::SameFace { .. }
            | E::DescriptionUncertified { .. }
            | E::RebasedCarrier { .. }
            | E::RebasedNoCarrier { .. }
            | E::MergeRebasesCarriers { .. }
            | E::NotMergedMember { .. }
            | E::DuplicateRedescription { .. }
            | E::DescriptionNotAdjacent { .. }
            | E::RechartStrandsDescriptions { .. }
            | E::RechartUnvouched { .. }
            | E::RechartUndescribed { .. }
            | E::RechartOffBoundary { .. }
            | E::RechartBoundaryEscalated { .. }
            | E::ClassUnheld { .. }
            | E::OutlivesMerge { .. }
            | E::NotMovedEdge { .. }
            | E::FaceMovedTwice { .. }
            | E::Band(_)
            | E::FanStartMismatch { .. }
            | E::LoopNotEmpty { .. }
            | E::NotSameFace { .. }
            | E::NullPairForeignLoop { .. }
            | E::SolidNotSingleShell { .. }
            | E::ShellNotSingleFace { .. }
            | E::NoCarrierCurve { .. }
            | E::SplitParamNotInterior { .. }
            | E::SplitParamEscalated { .. }
            | E::SplitSmoothEscalated { .. }
            | E::SplitSmoothBendEscalated { .. }
            | E::SplitSmoothUnspanned { .. }
            | E::SplitSmoothRefuted { .. }
            | E::RestJoinUndecided { .. }
            | E::RestJoinMixed { .. }
            | E::KillTurnUndecided { .. }
            | E::JointAcrossPoints { .. }
            | E::PointsApart { .. }
            | E::PointsUndecided { .. }
            | E::SplitJointUndecided { .. }
            | E::PcurveSplit { .. }
            | E::PcurveMint { .. }
            | E::CrossSolid { .. }
            | E::NoShellsNamed
            | E::ShellRepeated { .. }
            | E::ShellsAcrossSolids { .. }
            | E::SolidWouldEmpty { .. }
            | E::SenseContradictsChart { .. }
            | E::BandUnrestated { .. }
            | E::ApproxUncertified => Self::Inventory,
        }
    }
}

impl MergeCoplanarError {
    /// Whether this refusal reports a torn ARENA rather than a fact
    /// about the group's mergeability: an operator refusal that
    /// contradicts a fact this door re-checks at the call
    /// ([`OpPlacement`], [`EstablishedFact`]). The rule is stated once,
    /// in [`Body::merge_coplanar_faces`].
    fn is_arena_fault(&self) -> bool {
        match self {
            Self::Op { error } => matches!(OpPlacement::of(error), OpPlacement::Contradicts(_)),
            Self::OneRecordUncertified { error } => {
                !matches!(error, EulerOpError::BandUnrestated { .. })
            }
            _ => false,
        }
    }
}

/// The scan's context: the band its decisions run in.
struct MergeCtx {
    band: Band,
}

/// What the merge's scan of a body found.
struct Continuing<T: geom_brep::ScalarLanes> {
    ctx: MergeCtx,
    /// Each face's kind.
    kinds: SecondaryMap<FaceKey, MergeKind>,
    /// Each mergeable edge's two faces, each listed at the other, with the
    /// continuation the edge stands on.
    neighbors: BTreeMap<FaceKey, Vec<(FaceKey, Continuation<T>)>>,
}

/// The root of `i`'s set in the union-find `parent`, each link it walks
/// halved.
fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// Why a stage of runs is not adopted.
struct StageRefused {
    /// The run whose own surgery refused, by its place in the stage, or
    /// `None` where what refused was read over every run of it.
    run: Option<usize>,
    reason: Box<MergeCoplanarError>,
}

impl StageRefused {
    fn of(run: Option<usize>, reason: MergeCoplanarError) -> Self {
        let reason = Box::new(reason);
        Self { run, reason }
    }
}

/// A curved run as its trial takes it: the survivor and the faces it
/// absorbs.
struct StagedRun {
    /// Its place in the group order.
    at: usize,
    rep: FaceKey,
    rest: Vec<FaceKey>,
    kind: MergeKind,
}

impl StagedRun {
    /// Its record as left unmerged for `reason`.
    fn skipped(&self, reason: MergeCoplanarError) -> SkippedMerge {
        SkippedMerge {
            faces: self.faces().collect(),
            reason,
        }
    }

    /// Its faces, the survivor first.
    fn faces(&self) -> impl Iterator<Item = FaceKey> {
        core::iter::once(self.rep).chain(self.rest.iter().copied())
    }
}

impl<T: crate::props::AtRestPolicy> Body<T> {
    /// Merges every maximal run of adjacent same-plane faces (module
    /// docs: one key, or a coincidence decided by its margins), killing shared
    /// edges (`kef`; intra-face duplicates via `kemr`, whose new ring
    /// takes the plus half's side — a **provisional designation, not
    /// truth**: which loop is "the" ring is a containment question this
    /// op does not ask, so a region-sensitive consumer must re-home the
    /// ring via containment — PR 2+ machinery, `ring_move` the
    /// mechanism. Until then the convention is simply not detected
    /// wrong) and re-homing absorbed faces' rings onto the survivor.
    ///
    /// **Dangling seam edges are pruned (`kev`).** An intra-face
    /// duplicate is not always a ring. A shared edge left with a free
    /// end once the faces are joined — the second leg of a seam that
    /// bends at a corner, a spoke of a junction where several absorbed
    /// faces met, the last edge of a doubled cycle — is deleted with
    /// its free end, at any angle and repeatedly along a chain; only a
    /// doubled edge with no free end separates a ring, which `kemr`
    /// mints. The decision is topological and reads no coordinate; the
    /// deleted vertices are recorded in
    /// [`MergedGroup::killed_vertices`], whose docs say where the
    /// region argument lives.
    ///
    /// **A closed shared edge goes with its vertex.** Where the dying
    /// face's whole outline is one closed edge (a disc in a hole of its
    /// survivor), `kef` leaves the edge's vertex as a lone-vertex ring of
    /// the survivor, which goes with its ring (`Body::delete_lone_ring`).
    ///
    /// **The merged face keeps a record that holds every face of its
    /// run.** The adjacent pairs only propose the run. Its class reading
    /// ([`Body::class_token`]) reads every cell the merge moves
    /// (each member's vertices, the interior ones the pruning deletes
    /// included, and its edges) against each record the run wears, and
    /// the run is left on the first listed that holds (module docs)
    /// before the surgery, so a deleted vertex was read
    /// against the description that replaces it. A run no record holds
    /// refuses ([`MergeCoplanarError::ClassUnheld`]). The survivor wears
    /// that record, with its arena-first member's sense.
    ///
    /// **The kept faces' boundaries are re-described.** An absorbed
    /// face's boundary edges end on its survivor still described
    /// against the absorbed face's surface. Before it returns, the door
    /// describes every boundary edge of each kept face again from the
    /// two faces it now lies between — definitely transverse ⇒
    /// `Intersection`, definitely smooth ⇒ the must-carry rule, or the
    /// conventional description where the old one no longer cites those
    /// faces — certified in `Band::linear(tol)`, so no such edge comes
    /// back with tier 3's `DescriptionNotAdjacent`. An edge it cannot
    /// describe refuses ([`MergeCoplanarError::KeptBoundaryUndescribed`],
    /// [`MergeCoplanarError::KeptBoundaryUndecided`],
    /// [`MergeCoplanarError::KeptBoundaryMixed`]).
    ///
    /// **Atomic and deterministic (D9)**: the op stages on a clone —
    /// on any refusal `self` is untouched; on success the staged body
    /// replaces `self` wholesale. All scans are arena-order; the
    /// surviving face of each group is its first face in face-arena
    /// order that lies in no other member's hole
    /// ([`MergedGroup::kept`]); edges die in edge-arena order. Composite Euler delta per
    /// group: `f −(n−1)`, `e −k`, plus `r +m` for intra-face `kemr`
    /// kills, and `v −1` for each pruning `kev` (which is what
    /// keeps χ conserved when a ring is NOT minted: `kemr` trades an
    /// edge for a ring, `kev` trades an edge for a vertex), plus
    /// `v −1, r −1` for each lone vertex deleted with its ring. Each step
    /// keeps the Euler–Poincaré count, so tier 1 holds throughout and χ is
    /// conserved at every step.
    ///
    /// No caller states a coincidence to this door: two faces on two
    /// keys glue on their margins, and a pair a Boolean glued reaches
    /// it on one key.
    ///
    /// ```compile_fail,E0599
    /// let mut body = topo::Body::<f64>::new();
    /// let _ = body.merge_coplanar_faces_declared(&[], geom_core::Tol::witness());
    /// ```
    ///
    /// A body with nothing to merge returns `Ok` with no merge groups,
    /// and is changed only by the join the door ends with (reported in
    /// [`MergeCoplanarOutcome::joins`]); a body that also has nothing to
    /// join is untouched (deterministic no-op).
    ///
    /// # Two failure regimes, one refusal vocabulary
    ///
    /// A group's **inventory** refusal — *this group cannot be
    /// merged* — either refuses the call or is recorded as a
    /// [`SkippedMerge`] while the remaining groups commit, and which
    /// of the two is a property of the GROUP: curved runs record,
    /// planar runs refuse, whether their adjacency was structural or
    /// glued. A planar group left unglued is two coplanar
    /// neighbours, which the boolean's maximal-faces gate refuses as
    /// an operand, so the boolean that
    /// licensed the merge refuses its own step instead of shipping
    /// that body; a curved run's cut form is an operand that gate
    /// accepts. Both raise
    /// the same [`MergeCoplanarError`] and a recorded one is carried
    /// whole in [`SkippedMerge::reason`], so the diagnosis a caller
    /// can make does not depend on which side of the boundary a group
    /// fell.
    ///
    /// **A refusal that reports a torn ARENA is not an inventory
    /// refusal and never becomes a record**: it says nothing about
    /// the group, so it refuses the call under both regimes rather
    /// than returning `Ok` from a door that has just observed a
    /// kernel bug. **This is the rule's one statement in this
    /// module** — everything else that applies it points here.
    ///
    /// What puts a refusal in that class is that it **contradicts a
    /// fact the surgery re-checks at the call** it came back from.
    /// `kef` reporting that the dying face still has rings, on a face
    /// whose rings the surgery re-homed and re-checked a statement
    /// earlier, reports the arena and not the group's mergeability,
    /// whatever that variant means at another door. A torn link or
    /// walk is not a refusal at all: the door and its operators panic
    /// on it.
    ///
    /// **Re-checked, not merely established.** A fact the door read
    /// before its own next mutation says nothing about the call:
    /// `kef`'s [`EulerOpError::SameFace`] is the case that settles
    /// it. The absorption's ring drain re-homes the dying loop onto
    /// the survivor, so on a nested group — a membrane face covering
    /// a ring of its neighbour — the two halves legitimately end up
    /// in one face, and `SameFace` there is an INVENTORY refusal on a
    /// body that was never torn. Only the facts the surgery
    /// re-derives from the arena immediately before the call are the
    /// door's to contradict.
    ///
    /// [`MergeCoplanarError::GroupKindSplit`] also refuses under both
    /// regimes, but for a different reason and with a cost worth
    /// stating: it is raised while the regime is being COMPUTED, so
    /// there is no regime yet to record it under. A group that
    /// straddles two surface kinds therefore refuses even where a
    /// curved group of the same shape would have been recorded. That
    /// is the honest outcome of having no contract to give such a
    /// group, not a decision to refuse licensed work.
    ///
    /// # A pending face is a third kind, not a curved one
    ///
    /// A face whose surface slot is pending
    /// ([`MergeKind::Pending`]) describes no locus, so it is
    /// neither a planar run nor a curved one: the door names every
    /// such face in [`MergeCoplanarOutcome::pending`], a run of
    /// them on one key is SET ASIDE — no surgery, no group, no skip —
    /// and a group that joins one to a described face refuses
    /// [`MergeCoplanarError::GroupKindSplit`] like any other straddle.
    /// No rung joins them: the one-key rung reads one key as one
    /// surface, so a pending face shares a key only with pending faces,
    /// and a pending face is outside both ladders' inventory.
    ///
    /// The census is taken before the adjacency scan, so the record is
    /// complete whether or not anything merges. A POISONED net is not
    /// a pending face and is not set aside: it refuses the call
    /// ([`MergeCoplanarError::PoisonedSurfaceDescription`]) before any
    /// group forms, for the reason [`MergeKind`] gives.
    ///
    /// The recording side is bounded the same way the refusing side
    /// is: each such group is refused before any write, or staged on a
    /// clone behind a tier-2 gate, its own or its class's where the act
    /// withheld an edge. So a recorded skip is never a partial commit: the
    /// run keeps every face, edge and vertex it had, in the cut-carrying
    /// form the operands already carried. A run of a class that was moved
    /// onto one record stays on it, its cut described there and its cut's
    /// rows left to the finish.
    /// The parts of a skipped run that a wrap edge divides are then
    /// staged each as a group of its own (`one_face_parts`), so
    /// a cut an operand's face does not need once it is open goes, and
    /// the author's cuts stay.
    ///
    /// The door ends with the join ([`Body::join_edges`](crate::construction::Construct::join_edges), recorded in
    /// [`MergeCoplanarOutcome::joins`]), so the body it leaves has
    /// maximal faces and maximal edges (`docs/DESIGN.md`, maximal
    /// edges); a body with nothing to merge is still joined.
    ///
    /// # Panics
    ///
    /// On a kernel bug: an edge the body stores, re-minted or restated on its
    /// own carrier and interval, whose span or winding reads certainly
    /// refused at the run's band.
    ///
    /// # Errors
    ///
    /// [`MergeCoplanarError`], the body untouched in every case.
    // pcurve-posture: Transfers — calls `merge_coplanar_faces_staged`, which drops the merged
    // faces' rows (their loops are rebuilt from fragments walked apart), and ends with
    // `join_edges`, on that entry's terms
    // tier1: survives — a pipeline of asserting operators: runs `merge_coplanar_faces_staged`,
    // which asserts tier 1 through its surgery scope and runs `join_edges` on its staging clone
    // before adopting it
    pub fn merge_coplanar_faces(
        &mut self,
        tol: Tol,
    ) -> Result<MergeCoplanarOutcome, MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        self.merge_coplanar_faces_staged(tol, true, (&[], &HeldInputs::new()), WallCuts::Settled)
    }

    /// [`Body::merge_coplanar_faces`] over a Boolean's result, without
    /// the join: the boolean's merge, whose output stage re-describes
    /// what it minted and joins after (`boolean::ops::finish_output`).
    /// Its result is construction state a later step must join.
    pub(crate) fn merge_coplanar_faces_unjoined(
        &mut self,
        wall_cuts: WallCuts,
        tol: Tol,
    ) -> Result<MergeCoplanarOutcome, MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        self.merge_coplanar_faces_staged(tol, false, (&[], &HeldInputs::new()), wall_cuts)
    }

    /// [`Body::merge_coplanar_faces_unjoined`] reading the classes a
    /// Boolean's glue proposed (`glued`, each the records of one class in
    /// its operands' order, with the result faces each moves) with its
    /// runs: a class and every run one of its faces lies in are one class,
    /// read whole once over the faces as the operands handed them
    /// ([`Body::class_token`]), and two faces of one glued class continue
    /// across an edge as two faces of one record do.
    pub(crate) fn merge_coplanar_faces_glued_unjoined(
        &mut self,
        glued: &[Vec<crate::one_record::Wearer>],
        holds: &HeldInputs,
        wall_cuts: WallCuts,
        tol: Tol,
    ) -> Result<MergeCoplanarOutcome, MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        self.merge_coplanar_faces_staged(tol, false, (glued, holds), wall_cuts)
    }

    /// [`Body::merge_coplanar_faces`] reading each pair of `glued`, two
    /// faces facing the same way, as a class a glue proposed
    /// ([`Body::merge_coplanar_faces_glued_unjoined`]): the first's record
    /// listed first, each face with its closure under same-record
    /// adjacency. The merge rows' stand-in for a Boolean's glue. A body
    /// that is not tier-2 valid is refused as the door's entry gate
    /// refuses it ([`MergeCoplanarError::InputNotClosed`]).
    #[cfg(test)]
    pub(crate) fn merge_coplanar_faces_glued(
        &mut self,
        glued: &[(FaceKey, FaceKey)],
        tol: Tol,
    ) -> Result<MergeCoplanarOutcome, MergeCoplanarError> {
        let classes: Vec<Vec<crate::one_record::Wearer>> = glued
            .iter()
            .map(|&(kept, other)| {
                // A face that does not resolve is the entry gate's to
                // refuse; the class is read only past the gate.
                [kept, other]
                    .into_iter()
                    .filter_map(|f| {
                        let face = self.get_face(f)?;
                        Some(crate::one_record::Wearer {
                            record: face.surface,
                            face: f,
                            facing: face.sense.same_sense(),
                            moves: crate::one_record::moved_closure(self, &[f]),
                        })
                    })
                    .collect()
            })
            .collect();
        self.merge_coplanar_faces_staged(
            tol,
            true,
            (&classes, &HeldInputs::new()),
            WallCuts::Settled,
        )
    }

    /// [`Body::merge_coplanar_faces`]'s body: [`Body::merged_copy`], ending with
    /// the join where `join` is set: on the merged copy before it is
    /// adopted, so a refusal of either leaves the body untouched.
    fn merge_coplanar_faces_staged(
        &mut self,
        tol: Tol,
        join: bool,
        (glued, holds): (&[Vec<crate::one_record::Wearer>], &HeldInputs),
        wall_cuts: WallCuts,
    ) -> Result<MergeCoplanarOutcome, MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        let joined = |body: &mut Self| -> Result<Vec<crate::EdgeJoin>, MergeCoplanarError> {
            if !join {
                return Ok(Vec::new());
            }
            let band = Band::linear(tol).map_err(|error| MergeCoplanarError::Band { error })?;
            body.join_edges(band, tol)
                .map_err(|refusal| MergeCoplanarError::Join {
                    refusal: crate::JoinRefusal::of(&refusal),
                })
        };
        let (mut outcome, merged) =
            Self::merged_copy((&*self).into(), tol, (glued, holds), wall_cuts)?;
        match merged {
            Some(mut merged) => {
                outcome.joins = joined(&mut merged)?;
                self.adopt(merged);
            }
            // Nothing merged, so `self` is as found: the join door
            // stages its own clone.
            None => outcome.joins = joined(self)?,
        }
        Ok(outcome)
    }

    /// **What the merge makes of `subject`**, which it leaves as it is,
    /// reading `glued` with its runs
    /// ([`Body::merge_coplanar_faces_glued_unjoined`]), and what its faces
    /// `holds` and the authors' cuts as `wall_cuts` says: the merged copy,
    /// unjoined, or `None` where nothing merges.
    ///
    /// **What a finish read of a face is never read of it glued.** The scan
    /// here takes `subject`, whose body it borrows and cannot change;
    /// [`Body::glued_copy`], which changes a copy, is handed the body alone,
    /// and an edited copy is no [`Subject`] of the finish.
    fn merged_copy(
        subject: Subject<'_, T>,
        tol: Tol,
        (glued, holds): (&[Vec<crate::one_record::Wearer>], &HeldInputs),
        wall_cuts: WallCuts,
    ) -> Result<(MergeCoplanarOutcome, Option<Self>), MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        let this = subject.body();
        // ---- Gate: tier-valid before. ----
        if let Err(errors) = validate_closed(this) {
            return Err(MergeCoplanarError::InputNotClosed { errors });
        }
        let ctx = MergeCtx {
            band: Band::linear(tol).map_err(|error| MergeCoplanarError::Band { error })?,
        };
        // ---- The kind census (read-only, face-arena order). ----
        //
        // Every face's kind, asked once: the contract reads it for
        // each group's members, and the pending record is its
        // by-product. Taken before the adjacency scan so the record is
        // complete whether or not anything merges, and so a poisoned
        // net refuses before any group forms.
        let KindCensus {
            kinds,
            records,
            pending,
        } = this.kind_census()?;
        let outcome = MergeCoplanarOutcome {
            pending,
            ..MergeCoplanarOutcome::default()
        };
        // ---- Mergeable adjacency (read-only, edge-arena order). ----
        //
        // Two faces of one glued class continue as two faces of the
        // record they are left on would: where their senses, each turned
        // where its record's chart faces apart from the other's, agree.
        let glued_at: BTreeMap<FaceKey, (usize, bool)> = glued
            .iter()
            .enumerate()
            .flat_map(|(i, class)| {
                class
                    .iter()
                    .flat_map(move |w| w.moves.iter().map(move |&f| (f, (i, w.facing))))
            })
            .collect();
        let mut neighbors: BTreeMap<FaceKey, Vec<(FaceKey, Continuation<T>)>> = BTreeMap::new();
        let mut any = false;
        let mut balls = FaceBalls::of(subject, ctx.band);
        for (_, hp, hm) in this.adjacent_pairs() {
            let (fp, fm) = (hp.face, hm.face);
            let continues = match (glued_at.get(&fp), glued_at.get(&fm)) {
                (Some(&(i, p)), Some(&(j, m))) if i == j => {
                    let sense = |f| this.proven_face(f).record().sense;
                    Continuation::glued((sense(fp) == sense(fm)) == (p == m))
                }
                _ => Self::faces_continue(&mut balls, hp, hm, &records)?,
            };
            if let Some(continuation) = continues {
                // A door's verdict groups the two faces it was read over.
                debug_assert!(continuation.verdict().is_none_or(|v| {
                    v.read_over() == [&BTreeSet::from([fp]), &BTreeSet::from([fm])]
                }));
                neighbors
                    .entry(fp)
                    .or_default()
                    .push((fm, continuation.clone()));
                neighbors.entry(fm).or_default().push((fp, continuation));
                any = true;
            }
        }
        if !any && glued.is_empty() {
            return Ok((outcome, None));
        }
        let found = Continuing {
            ctx,
            kinds,
            neighbors,
        };
        let (outcome, merged) = this.glued_copy(found, outcome, tol, (glued, holds), wall_cuts)?;
        Ok((outcome, Some(merged)))
    }

    /// [`Body::merged_copy`] past its scan: a copy of the body with what the
    /// scan `found` glued, and the class of every one of `glued` on one
    /// record; `outcome` filled in.
    fn glued_copy(
        &self,
        found: Continuing<T>,
        mut outcome: MergeCoplanarOutcome,
        tol: Tol,
        (glued, holds): (&[Vec<crate::one_record::Wearer>], &HeldInputs),
        wall_cuts: WallCuts,
    ) -> Result<(MergeCoplanarOutcome, Self), MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        let Continuing {
            ctx,
            kinds,
            neighbors,
        } = found;
        // ---- Group labeling (face-arena order seeds, DFS worklist). ----
        //
        // A group is (seed, rest) rather than one list: the seed is
        // the survivor and every later step needs it, so carrying it
        // separately is what stops an empty group from being
        // spellable at all.
        let mut label: SecondaryMap<FaceKey, usize> = SecondaryMap::new();
        let mut groups: Vec<(FaceKey, Vec<FaceKey>)> = Vec::new();
        for (face_key, _) in self.faces() {
            if !neighbors.contains_key(&face_key) || label.contains_key(face_key) {
                continue;
            }
            let id = groups.len();
            let mut rest = Vec::new();
            label.insert(face_key, id);
            let mut pending = vec![face_key];
            while let Some(next) = pending.pop() {
                let Some(adjacent) = neighbors.get(&next) else {
                    unreachable!(
                        "merge_coplanar_faces: face {next:?} was queued from the adjacency map, \
                         and every face that map lists is one of its keys (each mergeable edge \
                         enters both of its faces)"
                    )
                };
                for &(n, _) in adjacent {
                    if !label.contains_key(n) {
                        label.insert(n, id);
                        rest.push(n);
                        pending.push(n);
                    }
                }
            }
            groups.push((face_key, rest));
        }
        // ---- The classes, each read whole on the body as handed in. ----
        //
        // A glued class and every run one of its faces lies in are one
        // class (`[verdicts.closeness]`), read once here, before any act
        // or surgery, so no act reads what another left. A class with a
        // run acts at its first run, after the run's contract; one with
        // none acts first.
        let mut parent: Vec<usize> = (0..groups.len() + glued.len()).collect();
        for (i, class) in glued.iter().enumerate() {
            for f in class.iter().flat_map(|w| w.moves.iter()) {
                if let Some(&g) = label.get(*f) {
                    let (a, b) = (root(&mut parent, groups.len() + i), root(&mut parent, g));
                    parent[a] = b;
                }
            }
        }
        let roots: Vec<usize> = (0..parent.len()).map(|i| root(&mut parent, i)).collect();
        // Each class's faces in face-arena order, taken in one pass.
        let mut runs: BTreeMap<usize, Vec<FaceKey>> = BTreeMap::new();
        for (face, _) in self.faces() {
            if let Some(&g) = label.get(face) {
                runs.entry(roots[g]).or_default().push(face);
            }
        }
        let mut tokens: BTreeMap<usize, Result<Option<crate::one_record::OneRecord>, _>> =
            BTreeMap::new();
        for &r in &roots {
            if tokens.contains_key(&r) {
                continue;
            }
            let run = runs.remove(&r).unwrap_or_default();
            let classes: Vec<&[crate::one_record::Wearer]> = glued
                .iter()
                .zip(&roots[groups.len()..])
                .filter(|&(_, &c)| c == r)
                .map(|(class, _)| class.as_slice())
                .collect();
            tokens.insert(r, self.class_token(&run, &classes, ctx.band));
        }
        let act =
            |body: &mut Self, token: Option<Result<Option<crate::one_record::OneRecord>, _>>| {
                let Some(token) = token
                    .transpose()
                    .map_err(|refusal| MergeCoplanarError::ClassUnheld { refusal })?
                    .flatten()
                else {
                    return Ok(Withheld::default());
                };
                body.one_record_before_surgery(
                    crate::policy_lane::KernelSite::OneRecord,
                    &token,
                    tol,
                )
                .map_err(|error| MergeCoplanarError::OneRecordUncertified { error })
            };
        // ---- Staged surgery on a clone. ----
        //
        // One refusal vocabulary; [`GroupRegime`] places the INVENTORY
        // refusals and an arena fault escapes it under both regimes.
        // The recording arm additionally clones a trial and runs its
        // own tier-2 gate, for every group not read beforehand as closing
        // its period: the price of letting the rest of the run commit. The
        // groups of a class whose act withheld an edge share one trial and
        // one gate. A pending run has no regime and no surgery: it is set
        // aside here, its faces already named.
        //
        // One surgery scope over `work` for the whole run: the ring
        // surgery inside every `merge_group` is this door's, and the
        // closing gate is what certifies the run's result.
        //
        // The accepted mid-sequence cost of one scope: tier 1 is not
        // re-derived between groups, so a tier-1 tear a kernel bug
        // leaves in group k is not caught before group k + 1. If a
        // later group then refuses typed (`group_contract(..)?`,
        // `merge_group(..)?`), the scope drops unswept and that bug
        // surfaces as the typed refusal, not as the panic a per-group
        // sweep used to raise. The body is untouched either way (the
        // run is staged on `work`); a run that reaches the closing
        // gate still panics on the tear there.
        // The edges' arena order, which the surgery below only thins.
        let edge_order = self.edge_order();
        // The edges that no author wrote ([`Body::one_face_parts`]). On a
        // torus they are the wrap edges alone ([`on_a_torus`]). Read before
        // any act: one that moves a run onto its class's record describes a
        // parted wrap edge where it rests, without the flag.
        let parted: BTreeSet<EdgeKey> = self
            .adjacent_pairs()
            .filter(|(edge, plus, minus)| {
                crate::validate::wraps(self, *edge)
                    || (!on_a_torus(self, plus.face)
                        && one_input_face(holds, plus.face, minus.face))
            })
            .map(|(edge, ..)| edge)
            .collect();
        let mut work = self.clone();
        let mut surgery = work.begin_surgery();
        let runless: Vec<usize> = tokens
            .keys()
            .copied()
            .filter(|&r| !roots[..groups.len()].contains(&r))
            .collect();
        // **No edge is withheld past the class whose act withheld it**: each
        // class's are settled before its gate, and before any other class
        // is staged, so no gate and no other run reads one.
        let settle = |body: &mut Self, withheld: Withheld<T>| -> Result<(), MergeCoplanarError> {
            body.settle_withheld(crate::policy_lane::KernelSite::OneRecord, withheld, tol)
                .map_err(|error| MergeCoplanarError::OneRecordUncertified { error })?;
            debug_assert!(
                !body.holds_a_withheld_edge(),
                "merge_coplanar_faces: an edge is withheld past its own class's surgery"
            );
            Ok(())
        };
        // The runs' ends by their place in the group order: a class's
        // later runs may be staged at its first, and a run may end as
        // several groups, its parts.
        let mut merged_at: BTreeMap<usize, Vec<MergedGroup>> = BTreeMap::new();
        let mut skipped_at: BTreeMap<usize, SkippedMerge> = BTreeMap::new();
        for r in runless {
            let withheld = act(&mut surgery, tokens.remove(&r))?;
            settle(&mut surgery, withheld)?;
        }
        let mut groups: Vec<Option<(FaceKey, Vec<FaceKey>)>> =
            groups.into_iter().map(Some).collect();
        for g in 0..groups.len() {
            let Some((seed, members)) = groups[g].take() else {
                continue;
            };
            let group: BTreeSet<FaceKey> = core::iter::once(seed)
                .chain(members.iter().copied())
                .collect();
            let (rep, rest) = surgery.outermost_survivor(seed, members, &neighbors);
            let (regime, kind) = match Self::group_contract(rep, &rest, &kinds)? {
                GroupContract::Runs { regime, kind } => (regime, kind),
                GroupContract::SetAside => continue,
            };
            // The run's class leaves its faces on one record first
            // (`[coincidence.door]`): the act, then the surgery, which a
            // curved run's inventory may stop and record as skipped.
            let withheld = act(&mut surgery, tokens.remove(&roots[g]))?;
            match regime {
                GroupRegime::RefusesTheCall => {
                    let description = surgery.kept_description(&group);
                    surgery.rechart_survivor(rep, description);
                    merged_at.insert(g, vec![surgery.merge_group(rep, &rest, kind, tol)?]);
                    // Empty on a plane, whose edges need no withholding.
                    settle(&mut surgery, withheld)?;
                }
                // No edge is withheld, so the run is staged on its own.
                GroupRegime::RecordsASkip if withheld.is_empty() => {
                    let mut faces: Vec<FaceKey> =
                        core::iter::once(rep).chain(rest.iter().copied()).collect();
                    if let Some(edge) = surgery.held_cap(rep, &rest, &edge_order) {
                        let reason = MergeCoplanarError::CapWithNoVertex { edge };
                        skipped_at.insert(g, SkippedMerge { faces, reason });
                        continue;
                    }
                    let held = surgery.held_cuts((rep, &rest), &parted, wall_cuts, kind, ctx.band);
                    let mut parts = Vec::new();
                    let mut whole = match &held {
                        Some(reason) => Err(reason.clone()),
                        None => surgery.adopt_run(&faces, &neighbors, kind, &edge_order, tol)?,
                    };
                    if whole.is_err() {
                        // The run stays, and the parts of it that are one
                        // face each glue on their own.
                        for part in surgery.one_face_parts(&faces, &parted) {
                            for group in surgery.adopt_most(part, &parted, &neighbors, kind, tol)? {
                                faces.retain(|f| !group.absorbed.contains(f));
                                parts.push(group);
                            }
                        }
                        // What is left is asked again: a part closed round
                        // a hole can leave a run that merges, and the
                        // reason names an edge still live.
                        if held.is_none() && !parts.is_empty() && faces.len() > 1 {
                            whole =
                                surgery.adopt_run(&faces, &neighbors, kind, &edge_order, tol)?;
                        }
                    }
                    match whole {
                        Ok(group) => {
                            merged_at.insert(g, vec![group.taking_in(parts)]);
                        }
                        Err(reason) => {
                            merged_at.insert(g, parts);
                            if faces.len() > 1 {
                                skipped_at.insert(g, SkippedMerge { faces, reason });
                            }
                        }
                    }
                }
                GroupRegime::RecordsASkip => {
                    // The class's later runs are staged with this one where
                    // its act withheld an edge: this run's gate would read
                    // theirs.
                    let mut runs = vec![StagedRun {
                        at: g,
                        rep,
                        rest,
                        kind,
                    }];
                    for later in g + 1..groups.len() {
                        if roots[later] != roots[g] {
                            continue;
                        }
                        let Some((seed, members)) = groups[later].take() else {
                            continue;
                        };
                        let (rep, rest) = surgery.outermost_survivor(seed, members, &neighbors);
                        match Self::group_contract(rep, &rest, &kinds)? {
                            GroupContract::Runs { kind, .. } => {
                                runs.push(StagedRun {
                                    at: later,
                                    rep,
                                    rest,
                                    kind,
                                });
                            }
                            GroupContract::SetAside => {}
                        }
                    }
                    // A run whose absorption is known to end closed round
                    // its period needs no trial to be refused by.
                    let mut stage = Vec::new();
                    for run in runs {
                        surgery.refuse_unless_whole(run.rep, &run.rest, &edge_order, &parted)?;
                        match surgery.closes_its_period(run.rep, &run.rest, &edge_order, ctx.band) {
                            Some(edge) => {
                                let reason = MergeCoplanarError::PeriodClosure { edge };
                                skipped_at.insert(run.at, run.skipped(reason));
                            }
                            None => stage.push(run),
                        }
                    }
                    // The sub-stage's own gate: the runs are adopted
                    // only if their trial validates, so a recorded skip
                    // leaves `work` as the act left it. The gate is the
                    // SUCCESS path's. A refusal here is the trial's
                    // own — the run is recorded as skipped and the
                    // trial thrown away — and the state a refusal
                    // leaves behind was never this door's to certify.
                    // A run whose surgery refuses is skipped alone, and
                    // the rest are staged again; a gate that refuses
                    // names no run, so it skips every one it was read over.
                    let mut adopted = false;
                    while !stage.is_empty() {
                        let mut trial = (*surgery).clone();
                        let staged = {
                            let mut scope = trial.begin_surgery();
                            let merged: Result<Vec<_>, StageRefused> = stage
                                .iter()
                                .enumerate()
                                .map(|(k, run)| {
                                    let group = run.faces().collect();
                                    let description = scope.kept_description(&group);
                                    scope.rechart_survivor(run.rep, description);
                                    scope
                                        .merge_group(run.rep, &run.rest, run.kind, tol)
                                        .map_err(|reason| StageRefused::of(Some(k), reason))
                                })
                                .collect();
                            merged.and_then(|merged| {
                                settle(&mut scope, withheld.clone())
                                    .map_err(|reason| StageRefused::of(None, reason))?;
                                #[cfg(test)]
                                tear_before_a_shared_gate(&mut scope, &stage);
                                scope
                                    .close_gated("merge_coplanar_faces")
                                    .map(|()| merged)
                                    .map_err(|errors| {
                                        let reason = MergeCoplanarError::GroupNotClosed { errors };
                                        StageRefused::of(None, reason)
                                    })
                            })
                        };
                        match staged {
                            Ok(merged) => {
                                surgery.adopt(trial);
                                let merged = merged.into_iter().map(|group| vec![group]);
                                merged_at.extend(stage.iter().map(|run| run.at).zip(merged));
                                adopted = true;
                                break;
                            }
                            Err(StageRefused { run, reason }) => {
                                let reason = *reason;
                                // An arena fault is not this group's
                                // failure to be recorded; it reports the
                                // body, so it refuses here too.
                                if !GroupRegime::RecordsASkip.records(&reason) {
                                    return Err(reason);
                                }
                                let skipped = match run {
                                    Some(k) => vec![stage.remove(k)],
                                    None => core::mem::take(&mut stage),
                                };
                                skipped_at.extend(
                                    skipped
                                        .into_iter()
                                        .map(|run| (run.at, run.skipped(reason.clone()))),
                                );
                            }
                        }
                    }
                    if !adopted {
                        settle(&mut surgery, withheld)?;
                    }
                }
            }
        }
        // A class whose only runs were set aside still acts.
        for token in core::mem::take(&mut tokens).into_values() {
            let withheld = act(&mut surgery, Some(token))?;
            settle(&mut surgery, withheld)?;
        }
        outcome.groups = merged_at.into_values().flatten().collect();
        outcome.skipped = skipped_at.into_values().collect();
        // ---- Gate: tier-valid after. ----
        surgery
            .close_gated("merge_coplanar_faces")
            .map_err(|errors| MergeCoplanarError::ResultNotClosed { errors })?;
        // ---- The kept faces' boundaries, re-described. ----
        //
        // An absorbed face's boundary edges now lie on its survivor,
        // and their descriptions still name the absorbed face's
        // surface: each is described again from the two faces it lies
        // between. After the gate, so a torn result reports its tier-2
        // errors, never a walk the describer could not make. That
        // ordering is why this is a second scope, and a second tier-1
        // derivation, rather than more work inside the gated one: the
        // describer needs the gate's verdict before it runs, and the
        // descriptions it writes need the sweep after
        // (`work/shell/staging-doors-gated-at-tier-3-still-derive-tier-1-twice`).
        if !outcome.groups.is_empty() {
            let band = Band::linear(tol).map_err(|error| MergeCoplanarError::Band { error })?;
            // An edge beside a pending face keeps the description it has:
            // that face states no surface to read it against, and it is
            // set aside whole.
            let mut boundary =
                crate::describe::boundary_edges(&work, outcome.groups.iter().map(|g| g.kept));
            boundary.retain(|&(_, edge)| {
                let record = proven(&work.edges, edge, EntityId::Edge);
                let (p, m) = crate::readback::edge_sides_of(&work, edge, record).faces();
                !outcome.pending.contains(&p) && !outcome.pending.contains(&m)
            });
            // The describer reads the records for the scaffold a
            // recorded skip leaves between its faces.
            let records: Vec<SkippedMerge> = outcome.skipped.clone();
            let mut surgery = work.begin_surgery();
            crate::describe::describe_edges(
                &mut surgery,
                boundary.iter().map(|&(_, edge)| edge),
                &records,
                band,
                tol,
            )
            .map_err(|refusal| MergeCoplanarError::of_kept_boundary(&boundary, refusal))?;
            surgery.sweep_and_close();
            // The describer's postcondition: every edge it described is
            // coherent with its two faces (tier 3's naming check, exact).
            #[cfg(debug_assertions)]
            for &(face, edge) in &boundary {
                debug_assert!(
                    work.stored_description_adjacent(edge),
                    "merge_coplanar_faces: kept face {face:?}'s boundary edge {edge:?} was \
                     described and is not coherent with its sides {:?}",
                    crate::readback::edge_sides(&work, edge)
                );
            }
        }
        // The merge rebuilds the kept faces' loops from fragments whose
        // walks were anchored apart, so their rows go, for the finish to
        // derive on the merged loops.
        let merged: Vec<crate::entity::HalfEdgeKey> = outcome
            .groups
            .iter()
            .flat_map(|g| work.proven_face(g.kept).half_edges())
            .collect();
        work.drop_rows(merged);
        Ok((outcome, work))
    }

    /// **Merges the curved run `faces` into `self`, or says why it is left
    /// as it is.** A run whose absorption is known to end closed round its
    /// period needs no trial to be refused by.
    ///
    /// # Errors
    ///
    /// A refusal that is not the run's to record ([`GroupRegime::records`]):
    /// an arena fault.
    fn adopt_run<C>(
        &mut self,
        faces: &[FaceKey],
        neighbors: &BTreeMap<FaceKey, Vec<(FaceKey, C)>>,
        kind: MergeKind,
        edge_order: &SecondaryMap<EdgeKey, usize>,
        tol: Tol,
    ) -> Result<Result<MergedGroup, MergeCoplanarError>, MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        let band = Band::linear(tol).map_err(|error| MergeCoplanarError::Band { error })?;
        let (rep, rest) = self.survivor_of(faces, neighbors);
        if let Some(edge) = self.closes_its_period(rep, &rest, edge_order, band) {
            return Ok(Err(MergeCoplanarError::PeriodClosure { edge }));
        }
        let doubled = self.doubled(rep, kind, band);
        self.adopt_group((rep, &rest), kind, &doubled, tol)
    }

    /// **Glues a part of a skipped run ([`Body::one_face_parts`]) into as few
    /// faces as it goes.** A part that goes round its carrier's period does
    /// not glue whole, since the last edge closes it. Its faces are then taken
    /// in one at a time, while they glue, and what is left is glued by itself.
    /// So a ring of pieces ends as two faces, however many steps made it. The
    /// order of the members can say which two.
    ///
    /// # Errors
    ///
    /// As [`Body::adopt_run`].
    fn adopt_most<C>(
        &mut self,
        part: Vec<FaceKey>,
        parted: &BTreeSet<EdgeKey>,
        neighbors: &BTreeMap<FaceKey, Vec<(FaceKey, C)>>,
        kind: MergeKind,
        tol: Tol,
    ) -> Result<Vec<MergedGroup>, MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        let mut glued = Vec::new();
        let mut pending = vec![part];
        while let Some(part) = pending.pop() {
            if let Ok(group) = self.adopt_part(&part, neighbors, kind, tol)? {
                glued.push(group);
                continue;
            }
            if on_a_torus(self, part[0]) {
                continue;
            }
            let [first, left @ ..] = &part[..] else {
                unreachable!("a part holds two faces or more")
            };
            let (mut grown, mut left) = (*first, left.to_vec());
            let mut taken: Option<MergedGroup> = None;
            'grow: loop {
                for at in 0..left.len() {
                    let pair = [grown, left[at]];
                    if self.one_face_parts(&pair, parted).is_empty() {
                        continue;
                    }
                    if let Ok(group) = self.adopt_part(&pair, neighbors, kind, tol)? {
                        left.remove(at);
                        grown = group.kept;
                        taken = Some(group.taking_in(taken.into_iter().collect()));
                        continue 'grow;
                    }
                }
                break;
            }
            glued.extend(taken);
            // The first face is out of what is left, so this ends.
            pending.extend(self.one_face_parts(&left, parted));
        }
        Ok(glued)
    }

    /// [`Body::adopt_run`] for a part of a skipped run
    /// ([`Body::one_face_parts`]).
    ///
    /// # Errors
    ///
    /// As [`Body::adopt_run`].
    fn adopt_part<C>(
        &mut self,
        faces: &[FaceKey],
        neighbors: &BTreeMap<FaceKey, Vec<(FaceKey, C)>>,
        kind: MergeKind,
        tol: Tol,
    ) -> Result<Result<MergedGroup, MergeCoplanarError>, MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        let (rep, rest) = self.survivor_of(faces, neighbors);
        let doubled = Doubled::InTheChart(
            self.edges()
                .filter(|&(e, edge)| {
                    let (plus, minus) = self.edge_halves(e, edge);
                    plus.face == minus.face && faces.contains(&plus.face)
                })
                .map(|(e, _)| e)
                .collect(),
        );
        self.adopt_group((rep, &rest), kind, &doubled, tol)
    }

    /// The faces of a run as its survivor and the rest
    /// ([`Body::outermost_survivor`]).
    fn survivor_of<C>(
        &self,
        faces: &[FaceKey],
        neighbors: &BTreeMap<FaceKey, Vec<(FaceKey, C)>>,
    ) -> (FaceKey, Vec<FaceKey>) {
        let [seed, members @ ..] = faces else {
            unreachable!("a run holds a face: the labeling seeds each with one")
        };
        self.outermost_survivor(*seed, members.to_vec(), neighbors)
    }

    /// The staged merge, adopted where it holds. It is adopted only if its
    /// trial validates, so a recorded skip leaves the body exactly as it
    /// was. The gate is the SUCCESS path's: a refusal is the trial's own,
    /// which is thrown away, and the state a refusal leaves behind was
    /// never this door's to certify.
    fn adopt_group(
        &mut self,
        (rep, rest): (FaceKey, &[FaceKey]),
        kind: MergeKind,
        doubled: &Doubled,
        tol: Tol,
    ) -> Result<Result<MergedGroup, MergeCoplanarError>, MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        match self.staged_group(rep, rest, kind, doubled, tol) {
            Ok((trial, group)) => {
                self.adopt(trial);
                Ok(Ok(group))
            }
            // An arena fault is not this group's failure to be recorded;
            // it reports the body, so it refuses here too.
            Err(reason) if !GroupRegime::RecordsASkip.records(&reason) => Err(reason),
            Err(reason) => Ok(Err(reason)),
        }
    }

    /// One curved run's merge on a clone of its own, through its own
    /// tier-2 gate: the merged clone and its record, or the refusal,
    /// `self` untouched.
    ///
    /// # Errors
    ///
    /// As [`Self::merge_group`]; [`MergeCoplanarError::GroupNotClosed`]
    /// where the gate refuses the clone.
    fn staged_group(
        &self,
        rep: FaceKey,
        rest: &[FaceKey],
        kind: MergeKind,
        doubled: &Doubled,
        tol: Tol,
    ) -> Result<(Self, MergedGroup), MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        let run: BTreeSet<FaceKey> = core::iter::once(rep).chain(rest.iter().copied()).collect();
        let description = self.kept_description(&run);
        let mut trial = self.clone();
        let group = {
            let mut scope = trial.begin_surgery();
            scope.rechart_survivor(rep, description);
            let group = scope.merge_group_doubled((rep, rest), kind, doubled, tol)?;
            scope
                .close_gated("merge_coplanar_faces")
                .map_err(|errors| MergeCoplanarError::GroupNotClosed { errors })?;
            group
        };
        Ok((trial, group))
    }

    /// **A run staged with its whole class is one that nothing takes on its
    /// own**: it is not held back for its cap ([`Body::held_cap`]) and has
    /// no parts to glue ([`Body::one_face_parts`]). So it is today, by the kind
    /// of its carrier: the stage is for a class whose act withheld an edge,
    /// which is on a spline record. Either reading may come to answer on a
    /// spline, and then the stage has to take it in. Such a run does not wait
    /// for a fold's last step ([`WallCuts::Wait`]): the edge that was withheld
    /// would have to be certified again, and a spline chart may have no
    /// description to give it.
    ///
    /// # Errors
    ///
    /// [`MergeCoplanarError::WithheldRunNotWhole`] where either answers.
    fn refuse_unless_whole(
        &self,
        rep: FaceKey,
        rest: &[FaceKey],
        edge_order: &SecondaryMap<EdgeKey, usize>,
        parted: &BTreeSet<EdgeKey>,
    ) -> Result<(), MergeCoplanarError> {
        let run: Vec<FaceKey> = core::iter::once(rep).chain(rest.iter().copied()).collect();
        if self.held_cap(rep, rest, edge_order).is_none()
            && self.one_face_parts(&run, parted).is_empty()
        {
            return Ok(());
        }
        Err(MergeCoplanarError::WithheldRunNotWhole { face: rep })
    }

    /// **The parts of a skipped run whose faces are one face**: the faces of
    /// `run` connected across `parted`, the edges between two faces that no
    /// author wrote as a cut, each part of two faces or more, in `run`'s
    /// order. They are of two kinds:
    ///
    /// - a wrap edge ([`crate::validate::wraps`]), one face's seam with both
    ///   its halves on that face, which a cut has opened: no reader needs it;
    /// - an edge between two faces of a Boolean's result that hold area of
    ///   one input face ([`one_input_face`]). Two operands' walls overlap
    ///   there, and the edge is where the kept copy ends.
    ///
    /// The cuts an author wrote stay with the run, and so does the rim where
    /// two members' walls meet and share no area.
    ///
    /// Empty on a spline or a sphere ([`charted`]). A run is skipped
    /// only where what bounds its region is more than one loop, whichever way
    /// it is absorbed, or at an apex: the edges that merely dangle go, and
    /// gluing a part of the run changes neither its region nor what bounds
    /// it, unless the part closes round a hole, after which what is left is
    /// asked again. So a run skipped here is skipped at rest.
    fn one_face_parts(&self, run: &[FaceKey], parted: &BTreeSet<EdgeKey>) -> Vec<Vec<FaceKey>> {
        let charted = |f: FaceKey| self.proven_face(f).surface().is_ok_and(charted);
        if !run.iter().all(|&f| charted(f)) {
            return Vec::new();
        }
        let mut across: BTreeMap<FaceKey, Vec<FaceKey>> = BTreeMap::new();
        for (edge, plus, minus) in self.adjacent_pairs() {
            if run.contains(&plus.face) && run.contains(&minus.face) && parted.contains(&edge) {
                across.entry(plus.face).or_default().push(minus.face);
                across.entry(minus.face).or_default().push(plus.face);
            }
        }
        let mut seen: BTreeSet<FaceKey> = BTreeSet::new();
        let mut parts = Vec::new();
        for &seed in run {
            if !across.contains_key(&seed) || !seen.insert(seed) {
                continue;
            }
            let mut members = vec![seed];
            let mut pending = vec![seed];
            while let Some(f) = pending.pop() {
                for &n in across.get(&f).into_iter().flatten() {
                    if seen.insert(n) {
                        members.push(n);
                        pending.push(n);
                    }
                }
            }
            parts.push(members);
        }
        parts
    }

    /// The other half of `edge`, resolved — the re-checks' shared
    /// lookup. `None` when a key does not resolve or `edge` does not
    /// claim `he` ([`crate::entity::Edge::claim`]), which the re-checks
    /// read as "nothing to prove here": the operator they guard panics
    /// on it.
    fn edge_mate(
        &self,
        he: crate::entity::HalfEdgeKey,
        edge: EdgeKey,
    ) -> Option<&crate::entity::HalfEdge> {
        self.get_half_edge(self.get_edge(edge)?.claim(he)?.mate)
    }

    /// The [`MergeKind`] of one face's surface, announcing both
    /// lookups.
    ///
    /// # Errors
    ///
    /// [`MergeCoplanarError::PoisonedSurfaceDescription`] for a net
    /// that has no kind here.
    fn merge_kind(&self, face: FaceKey) -> Result<MergeKind, MergeCoplanarError> {
        self.described_kind(self.proven_face(face))
    }

    /// The [`MergeKind`] of `face`'s surface:
    /// [`Body::merge_kind`]'s errors past the face lookup.
    fn described_kind(
        &self,
        face: crate::live::FaceView<'_, T>,
    ) -> Result<MergeKind, MergeCoplanarError> {
        MergeKind::of(face.slot()).map_err(|PoisonedNet| {
            MergeCoplanarError::PoisonedSurfaceDescription { face: face.key() }
        })
    }

    /// Every live face's [`MergeKind`], in one pass — the one place
    /// the door asks the kind question of the arena — with each
    /// face's record and the pending faces that pass met, in face-arena order.
    ///
    /// # Errors
    ///
    /// [`Body::merge_kind`]'s, for the first face (arena order) that
    /// raises one.
    fn kind_census(&self) -> Result<KindCensus<'_>, MergeCoplanarError> {
        let mut census = KindCensus {
            kinds: SecondaryMap::new(),
            records: SecondaryMap::new(),
            pending: Vec::new(),
        };
        for face in self.face_views() {
            let (face_key, record) = (face.key(), face.record());
            let kind = self.described_kind(face)?;
            if kind == MergeKind::Pending {
                census.pending.push(face_key);
            }
            census.kinds.insert(face_key, kind);
            census.records.insert(face_key, record);
        }
        Ok(census)
    }

    /// The group's survivor: its first member in face-arena order that
    /// lies in no other member's HOLE, with the rest of the members. It
    /// decides which face holds the merged region, not the description
    /// it wears ([`Body::kept_description`]).
    ///
    /// A member lies in another's hole when that member's ring borders
    /// it — a coplanar face plugging a hole of a group face — or when it
    /// meets a member in that hole across a mergeable edge (`across`, the
    /// group adjacency the labeling read), the plug being several faces,
    /// of which the ring borders some. The
    /// absorption keeps the survivor and kills every other member with
    /// `kef` across a shared edge, after re-homing the dying face's
    /// rings onto the survivor; a survivor inside the dying face's ring
    /// would receive that very ring, leave both halves of the shared
    /// edge on itself, and `kef` could not kill anything (`SameFace`).
    /// The outermost member has no such ring around it, so every other
    /// member dies into it. `seed`, the arena-first member, is the
    /// survivor whenever it is not nested, which is every group without
    /// a plug; a group whose every member is nested (not a planar region
    /// a merge can reach) keeps `seed`, and the absorption refuses as
    /// before.
    ///
    /// # Panics
    ///
    /// Where a member's rings, a ring walk, a ring member's edge or a
    /// lone ring vertex's point reach a record that does not resolve, a
    /// ring walk does not close, or it meets a half-edge its
    /// edge does not claim: the staged body is tier-1-valid, since every operator
    /// the earlier groups ran keeps it so.
    fn outermost_survivor<C>(
        &self,
        seed: FaceKey,
        members: Vec<FaceKey>,
        across: &BTreeMap<FaceKey, Vec<(FaceKey, C)>>,
    ) -> (FaceKey, Vec<FaceKey>) {
        let group: BTreeSet<FaceKey> = core::iter::once(seed)
            .chain(members.iter().copied())
            .collect();
        let mut nested: BTreeSet<FaceKey> = BTreeSet::new();
        for &f in &group {
            // The members `f`'s rings border, then every member they
            // meet across a mergeable edge but `f`: a plug lies wholly
            // in the hole.
            let mut inside: Vec<FaceKey> = Vec::new();
            let face = proven(&self.faces, f, EntityId::Face);
            for &lk in &face.rings {
                let ring = linked(&self.loops, lk, EntityId::Loop, EntityId::Face(f), "rings");
                for member in self.loop_members_linked(lk, ring) {
                    // A lone-vertex ring borders no face.
                    // loop-discard: audited — the discarded variant is a lone-vertex ring, which
                    // has no half-edge and so borders no face; the question the walk asks (which
                    // member sits in this ring) has the answer none for it
                    let BoundaryMember::Edge { he, edge: e, .. } = member else {
                        continue;
                    };
                    let edge = e.key();
                    let Some(claim) = e.record().claim(he) else {
                        unreachable!(
                            "{he:?}'s edge {edge:?} does not claim it: on a tier-1-valid body \
                             an edge claims the two half-edges that name it"
                        )
                    };
                    let facts =
                        self.half_edge_facts(claim.mate, EntityId::Edge(edge), claim.mate_field());
                    if facts.face != f && group.contains(&facts.face) {
                        inside.push(facts.face);
                    }
                }
            }
            let mut seen = BTreeSet::new();
            while let Some(g) = inside.pop() {
                if g != f && seen.insert(g) {
                    inside.extend(across.get(&g).into_iter().flatten().map(|&(n, _)| n));
                }
            }
            nested.extend(seen);
        }
        if !nested.contains(&seed) {
            return (seed, members);
        }
        match self.first_in_arena(&group, |k| !nested.contains(&k)) {
            Some(kept) => {
                let rest = core::iter::once(seed)
                    .chain(members)
                    .filter(|&f| f != kept)
                    .collect();
                (kept, rest)
            }
            None => (seed, members),
        }
    }

    /// The first face of `group` in face-arena order that `admits`: the
    /// one scan both the survivor ([`Body::outermost_survivor`]) and the
    /// description it wears ([`Body::kept_description`]) are read by.
    fn first_in_arena(
        &self,
        group: &BTreeSet<FaceKey>,
        admits: impl Fn(FaceKey) -> bool,
    ) -> Option<FaceKey> {
        self.faces()
            .map(|(k, _)| k)
            .find(|&k| group.contains(&k) && admits(k))
    }

    /// **The description a group's merged face keeps**, `(surface,
    /// sense)`: the record the run's class reading kept, which every
    /// member wears once the act has run ([`Body::class_token`]),
    /// with its arena-first member's sense.
    ///
    /// # Panics
    ///
    /// Where no member is live: every member is, on the staged body
    /// the earlier groups left tier-1-valid.
    fn kept_description(&self, group: &BTreeSet<FaceKey>) -> (SurfaceKey, bool) {
        let Some(face) = self.first_in_arena(group, |_| true) else {
            unreachable!("kept_description: the group {group:?} holds a live face")
        };
        let face = proven(&self.faces, face, EntityId::Face);
        (face.surface, face.sense.same_sense())
    }

    /// **Re-charts the survivor `rep` onto the group's kept description**
    /// ([`Body::kept_description`]) before the surgery, so the surface
    /// stays named while the faces that held it die: its rows go where
    /// the chart changes ([`Body::drop_rows_on_chart_change`]), and the
    /// re-chart is [`Body::rechart_in_place`]'s. Its boundary edges
    /// still name the surface it leaves, as an absorbed face's do, and
    /// are described again after the gate, so no vouching is asked.
    ///
    /// # Panics
    ///
    /// Where `rep` does not resolve, or a loop of it is not whole: the
    /// group was read off the staged body, tier-1-valid.
    fn rechart_survivor(&mut self, rep: FaceKey, description: (SurfaceKey, bool)) {
        let survivor = self.proven_face(rep);
        let old = survivor.record().surface;
        let halves = self.half_edges_proven_whole([survivor]).concat();
        self.drop_rows_on_chart_change(halves, old, description.0);
        self.rechart_in_place(rep, description);
    }

    /// One group's [`GroupContract`]: whether it runs, and under which
    /// failure regime its INVENTORY refusals fall.
    ///
    /// A curved group records a skip: its refusal is a statement
    /// about the merge's inventory rather than about the body, and its
    /// unglued adjacency is a legal output the operands already
    /// carried — the boolean's maximal-faces gate accepts a curved
    /// run's cut form. A planar group refuses the call, however its
    /// adjacency was licensed: two unglued coplanar neighbours are a
    /// body no boolean accepts as an operand, and no glue can make
    /// them one, so a planar group the merge cannot glue
    /// is the caller's refusal, never a record. A pending run is
    /// set aside ([`GroupContract::SetAside`]).
    ///
    /// **The kind question is asked of EVERY member.** The one-key
    /// rung glues on surface-key identity and does not test the
    /// surface's kind, so no one pair settles the group's kind;
    /// answering off one member would let arena order decide which
    /// contract the group is handed. A straddling group refuses
    /// ([`MergeCoplanarError::GroupKindSplit`]), a pending face among
    /// described faces included.
    ///
    /// The kinds are read from the census ([`Body::kind_census`]), not
    /// from the arena: the census asked every face once.
    ///
    /// # Errors
    ///
    /// [`MergeCoplanarError::GroupKindSplit`] where the members
    /// disagree.
    ///
    /// # Panics
    ///
    /// Where the census does not hold a member: every member is a face
    /// the adjacency scan met live, and the census holds every face
    /// live when the door started.
    fn group_contract(
        rep: FaceKey,
        rest: &[FaceKey],
        kinds: &SecondaryMap<FaceKey, MergeKind>,
    ) -> Result<GroupContract, MergeCoplanarError> {
        let kind_of = |f: FaceKey| {
            let Some(&kind) = kinds.get(f) else {
                unreachable!(
                    "group member {f:?} is not in the kind census: every member is a face the \
                     adjacency scan met live, and the census holds every live face"
                )
            };
            kind
        };
        let rep_kind = kind_of(rep);
        for &f in rest {
            let kind = kind_of(f);
            if kind != rep_kind {
                let ((face, kind), (other, other_kind)) = if rep_kind < kind {
                    ((rep, rep_kind), (f, kind))
                } else {
                    ((f, kind), (rep, rep_kind))
                };
                return Err(MergeCoplanarError::GroupKindSplit {
                    face,
                    kind,
                    other,
                    other_kind,
                });
            }
        }
        Ok(match rep_kind {
            MergeKind::Pending => GroupContract::SetAside,
            MergeKind::Plane => GroupContract::Runs {
                regime: GroupRegime::RefusesTheCall,
                kind: MergeKind::Plane,
            },
            MergeKind::Curved => GroupContract::Runs {
                regime: GroupRegime::RecordsASkip,
                kind: MergeKind::Curved,
            },
        })
    }

    /// One resolved half of an edge — every fact the merge's scans
    /// read through a half-edge, taken in the one walk that proves
    /// the keys, so no later step looks a proven key up again.
    ///
    /// `he` is `holder`'s field `field`.
    ///
    /// # Panics
    ///
    /// Where `he` or its parent loop does not resolve: on a
    /// tier-1-valid body every link resolves.
    #[track_caller]
    fn half_edge_facts(
        &self,
        he: crate::entity::HalfEdgeKey,
        holder: EntityId,
        field: &'static str,
    ) -> HalfEdgeFacts {
        let hd = linked(&self.half_edges, he, EntityId::HalfEdge, holder, field);
        let parent = hd.parent_loop;
        let face = linked(
            &self.loops,
            parent,
            EntityId::Loop,
            EntityId::HalfEdge(he),
            "parent_loop",
        )
        .face;
        HalfEdgeFacts {
            r#loop: parent,
            face,
        }
    }

    /// The two halves of `edge` (`data` is its record), resolved.
    ///
    /// It carries the parent loop beside the face because the scans
    /// need it too: returning it from the walk
    /// that proved the keys is what leaves the later steps with
    /// nothing to look up.
    ///
    /// # Panics
    ///
    /// Where a link it walks does not resolve: on a tier-1-valid body
    /// every one does.
    #[track_caller]
    fn edge_halves(
        &self,
        edge: EdgeKey,
        data: &crate::entity::Edge,
    ) -> (HalfEdgeFacts, HalfEdgeFacts) {
        (
            self.half_edge_facts(data.he_plus, EntityId::Edge(edge), "he_plus"),
            self.half_edge_facts(data.he_minus, EntityId::Edge(edge), "he_minus"),
        )
    }

    /// **The merge test** (the coincidence ladder, D10): the two faces
    /// share a `sense` and one surface key, or their carriers' margins decide
    /// them one carrier facing the same way across it — a continuation.
    /// A pair whose margin lies in band refuses, since two faces whose
    /// carriers decide neither one nor two may not stand either side of
    /// an edge unread.
    ///
    /// Two records are read by the face-pair door
    /// ([`crate::carrier_pair::carrier_pair_decided`]) on every kind the
    /// ladder holds, and on two splines' nets; any other pair with a
    /// spline or an `Approx` in it glues on one key only.
    ///
    /// **Shared sense is a precondition of the one-key rung** (S10). Two
    /// faces on one surface whose `sense` bits differ have OPPOSITE
    /// outward normals: they are the two sides of a slit, not one
    /// region cut in two, and gluing them would mint a face that is
    /// its own reverse: a slit is legal geometry, and not a merge
    /// candidate.
    ///
    /// `plus` and `minus` are the shared edge's two halves as the
    /// adjacency scan resolved them: their faces are the pair, and
    /// their start vertices are the edge's two ends.
    ///
    /// `balls` are the scanned body's faces', at the band the scan decides
    /// in, and `records` the kind census's record of every live face.
    ///
    /// # Errors
    ///
    /// A pair's in-band reading
    /// ([`MergeDecision::Neighbours`], [`MergeDecision::NeighbourCoincidence`]);
    /// a pair whose extent does not read ([`MergeCoplanarError::PairExtentUnread`]).
    ///
    /// # Panics
    ///
    /// Where the census does not hold either face: the scan reads the
    /// body the census was taken of, through its own links.
    fn faces_continue(
        balls: &mut FaceBalls<'_, T>,
        plus: HalfEdgeFacts,
        minus: HalfEdgeFacts,
        records: &FaceRecords<'_>,
    ) -> Result<Option<Continuation<T>>, MergeCoplanarError> {
        let faces = [plus.face, minus.face];
        let resolved = |f: FaceKey| {
            let Some(&entry) = records.get(f) else {
                unreachable!(
                    "{f:?}, read off a loop's face link, is not in the kind census: the census \
                     holds every live face of the body the scan reads"
                )
            };
            entry
        };
        Self::pair_continues(balls, faces, faces.map(resolved))
            .map_err(|unread| unread.merge_refusal())
    }

    /// [`Body::faces_continue`] on the pair `faces` whose records are
    /// `records`: the test itself, which check 12 asks of a body at rest
    /// ([`unmerged_pairs`]). One surface continues where its two faces
    /// share a sense and is a slit where they do not; two surfaces are
    /// read by the face-pair door where both kinds are in the ladder's
    /// inventory or both are splines
    /// ([`crate::carrier_pair::carrier_pair_decided`]), and do not glue
    /// elsewhere. Two splines that the door leaves undecided refuse
    /// ([`ContinuationUnread::Nets`]). *Not yet*: a spline beside an analytic
    /// surface is not read, and passes as two
    /// (`work/censusread/a-spline-and-an-analytic-surface-are-not-seen-as-one-surface.md`).
    fn pair_continues(
        balls: &mut FaceBalls<'_, T>,
        faces: [FaceKey; 2],
        records: [&crate::entity::Face; 2],
    ) -> Result<Option<Continuation<T>>, ContinuationUnread> {
        if let Some(one_key) = Continuation::one_key(records) {
            return Ok(one_key);
        }
        let [f1, f2] = faces;
        match crate::carrier_pair::held_pair_decided(balls, f1, f2) {
            Ok(Ok(verdict)) => {
                Continuation::read(verdict).map_err(|why| ContinuationUnread::Nets(faces, why))
            }
            Ok(Err(error)) => Err(ContinuationUnread::Carrier(error)),
            Err(crate::carrier_pair::PairUnread::OutsideInventory) => Ok(None),
            Err(crate::carrier_pair::PairUnread::Extent(side)) => {
                Err(ContinuationUnread::Extent(side.of(faces)))
            }
        }
    }

    /// **Every edge between two faces**, with its two halves resolved
    /// (`he_plus`'s first), in edge-arena order: the one enumeration the
    /// merge's adjacency scan and check 12 read. An edge whose two
    /// halves lie on one face (a period cut, a slit's seam inside a
    /// face) is no pair.
    ///
    /// # Panics
    ///
    /// As [`Body::edge_halves`].
    fn adjacent_pairs(&self) -> impl Iterator<Item = (EdgeKey, HalfEdgeFacts, HalfEdgeFacts)> + '_ {
        self.edges().filter_map(|(edge_key, edge)| {
            let (hp, hm) = self.edge_halves(edge_key, edge);
            (hp.face != hm.face).then_some((edge_key, hp, hm))
        })
    }

    /// Each edge's rank in the arena.
    fn edge_order(&self) -> SecondaryMap<EdgeKey, usize> {
        self.edges().enumerate().map(|(i, (e, _))| (e, i)).collect()
    }

    /// **The order a run is absorbed in**: `rep` takes in the faces of
    /// `rest` one at a time, each across the first edge in arena order
    /// (`edge_order`) between the faces taken in and the rest, on a run
    /// whose doubled edges are bridges a wrap edge last ([`Doubled`]). The
    /// one home of that order: [`Body::merge_group`] kills by it, and
    /// [`Body::closes_its_period`] reads what it leaves.
    ///
    /// It is read whole before the first kill. A kill moves the absorbed
    /// face's edges onto `rep` and takes no other edge of the run, and
    /// whether an edge is a wrap edge is its own description's, so no kill
    /// moves a later choice.
    ///
    /// # Panics
    ///
    /// As [`Body::edge_halves`], and where `edge_order` does not rank an
    /// edge of the run: it ranks every edge live when it was taken, and
    /// the surgery leaves none it made.
    fn absorption(
        &self,
        rep: FaceKey,
        rest: &[FaceKey],
        doubled: &Doubled,
        edge_order: &SecondaryMap<EdgeKey, usize>,
    ) -> Absorption {
        let run: BTreeSet<FaceKey> = core::iter::once(rep).chain(rest.iter().copied()).collect();
        // The edges between the run's faces, a wrap edge after the rest,
        // each part in arena order.
        let mut inner: BTreeMap<(bool, usize), (EdgeKey, [FaceKey; 2])> = BTreeMap::new();
        for &f in &run {
            for member in self.proven_face(f).boundary() {
                // loop-discard: audited — the discarded variant is a lone-vertex ring, which has
                // no edge, and this asks for the edges between two faces
                let BoundaryMember::Edge { edge, .. } = member else {
                    continue;
                };
                let (plus, minus) = self.edge_halves(edge.key(), edge.record());
                if run.contains(&plus.face) && run.contains(&minus.face) {
                    let Some(&at) = edge_order.get(edge.key()) else {
                        unreachable!(
                            "{:?} bounds a face of the run and was not live when the edges were \
                             ranked",
                            edge.key()
                        )
                    };
                    let last = doubled.stays(self, edge.key());
                    inner.insert((last, at), (edge.key(), [plus.face, minus.face]));
                }
            }
        }
        let mut taken = BTreeSet::from([rep]);
        let mut kills = Vec::new();
        while let Some((&at, &(edge, [a, b]))) = inner
            .iter()
            .find(|(_, (_, [a, b]))| taken.contains(a) != taken.contains(b))
        {
            taken.extend([a, b]);
            kills.push(edge);
            inner.remove(&at);
        }
        let left = inner.into_values().map(|(edge, _)| edge).collect();
        Absorption { kills, left }
    }

    /// `left` less each edge the surgery prunes from a survivor on a
    /// regular chart, once `kills` are gone: the first, again and again,
    /// that dangles ([`crate::strut`]), at one end, or at both where it is
    /// not the whole of `rep`'s outline.
    ///
    /// The surgery ([`Body::merge_group`]) is the authority, and this
    /// foretells it. Were the two to differ, no body would be wrong: an
    /// edge named here that the surgery would prune leaves the run skipped
    /// in its pieces, and one missed here is refused by the surgery on the
    /// run's own trial, which is thrown away.
    fn undangled(&self, rep: FaceKey, kills: &[EdgeKey], mut left: Vec<EdgeKey>) -> Vec<EdgeKey> {
        let ends = |e: EdgeKey| {
            let edge = proven(&self.edges, e, EntityId::Edge);
            [edge.he_plus, edge.he_minus]
        };
        let mut gone: BTreeSet<EdgeKey> = kills.iter().copied().collect();
        // The loops that the kills join into `rep`'s outline.
        let loops = |e: EdgeKey| {
            ends(e).map(|h| proven(&self.half_edges, h, EntityId::HalfEdge).parent_loop)
        };
        let mut outline = BTreeSet::from([self.proven_face(rep).record().outer]);
        while let Some(joined) = kills
            .iter()
            .map(|&e| loops(e))
            .find(|[p, m]| outline.contains(p) != outline.contains(m))
        {
            outline.extend(joined);
        }
        loop {
            // The half's start holds no other half of a live edge.
            let free = |h: crate::entity::HalfEdgeKey| {
                self.orbit_walk(h)
                    .closed("orbit", h)
                    .iter()
                    .filter(|&&k| {
                        !gone.contains(&proven(&self.half_edges, k, EntityId::HalfEdge).edge)
                    })
                    .count()
                    == 1
            };
            let Some(at) = left.iter().position(|&e| {
                let [p, m] = ends(e);
                match (free(p), free(m)) {
                    (false, false) => false,
                    (true, true) => !outline.contains(&loops(e)[0]),
                    _ => true,
                }
            }) else {
                return left;
            };
            gone.insert(left.remove(at));
        }
    }

    /// **The edge [`Body::merge_group`] would refuse the curved run `rep`
    /// and `rest` on as closing its period**, read without a write: the
    /// first its absorption leaves ([`Body::absorption`]), which ends with
    /// both halves on the survivor.
    ///
    /// `None` says only that this read does not know: the run may merge,
    /// or the surgery may refuse it otherwise. It is `None` wherever the
    /// surgery can stop before it reads what the absorption left:
    /// - on a cylinder, a cone or a torus, no loop of the run that winds
    ///   ([`Body::run_loop_winds`]), where the survivor's lift answers;
    /// - a ring to re-home, whose move can refuse;
    /// - a face bounded by one closed edge alone, whose kill leaves a lone
    ///   vertex where `rep`'s loop is that edge alone too
    ///   ([`Body::refuse_lone_outline`]). No other kill does: it takes the
    ///   dying face's outline, whole as the run found it, and a loop of
    ///   one edge is a closed edge's.
    ///
    /// and on a carrier the surgery bridges, where such an edge is no
    /// closure. Every edge has a certified curve, by the merge's entry gate
    /// (tier 2), or is one the class's act withholds
    /// (`[topo.one-record.withheld]`), and the surgery reads neither kind
    /// before it reads what the absorption left.
    ///
    /// # Panics
    ///
    /// As [`Body::absorption`].
    fn closes_its_period(
        &self,
        rep: FaceKey,
        rest: &[FaceKey],
        edge_order: &SecondaryMap<EdgeKey, usize>,
        band: Band,
    ) -> Option<EdgeKey> {
        let doubled = self.doubled(rep, MergeKind::Curved, band);
        let stops = |&f: &FaceKey| {
            let face = self.proven_face(f);
            !face.record().rings.is_empty() || face.boundary().nth(1).is_none()
        };
        if doubled == Doubled::Windless || rest.iter().any(stops) {
            return None;
        }
        let Absorption { kills, left } = self.absorption(rep, rest, &doubled, edge_order);
        if kills.len() != rest.len() {
            return None;
        }
        let left = if self.prunes(rep) {
            self.undangled(rep, &kills, left)
        } else {
            left
        };
        let first = left.first().copied()?;
        (doubled.refuses_a_cut() || self.run_loop_winds(rep, rest)).then_some(first)
    }

    /// **Whether a loop that bounds the run `rep` and `rest` goes round
    /// their chart's period**, read off the joints they store: the elements
    /// of the joints from one of the run's bounding halves to the next, over
    /// the run's inner edges between them, which have one image in one
    /// chart, summed once round as the kills sum them ([`crate::joint`],
    /// "Kills are sums"). It is what the survivor's lift reads once they are
    /// gone. `false` where a joint is not stored: the surgery asks then.
    fn run_loop_winds(&self, rep: FaceKey, rest: &[FaceKey]) -> bool {
        let halves: BTreeSet<crate::entity::HalfEdgeKey> = core::iter::once(rep)
            .chain(rest.iter().copied())
            .flat_map(|f| self.proven_face(f).half_edges())
            .collect();
        let half = |h| proven(&self.half_edges, h, EntityId::HalfEdge);
        let mate = |h| {
            let edge = proven(&self.edges, half(h).edge, EntityId::Edge);
            if edge.he_plus == h {
                edge.he_minus
            } else {
                edge.he_plus
            }
        };
        let bounds = |h: &crate::entity::HalfEdgeKey| !halves.contains(&mate(*h));
        let mut left: BTreeSet<_> = halves.iter().copied().filter(bounds).collect();
        while let Some(&start) = left.first() {
            let mut elements = Vec::new();
            let mut at = start;
            loop {
                left.remove(&at);
                let mut next = half(at).next;
                loop {
                    let Some(joint) = self.joint(next) else {
                        return false;
                    };
                    elements.push(joint);
                    if bounds(&next) {
                        break;
                    }
                    next = half(mate(next)).next;
                }
                if next == start {
                    break;
                }
                at = next;
            }
            if !crate::joint::Winding::of(elements).is_zero() {
                return true;
            }
        }
        false
    }

    /// **The run on a torus that is held back though it would merge**: the
    /// first edge its absorption leaves, where the glue would take a vertex
    /// out of the face's inside and leave the face one closed outline with
    /// no vertex that stays on it.
    ///
    /// The Boolean finds where a curved face meets a plane from the face's
    /// edges, and cannot yet section such a face round its cap, where the
    /// section crosses none. So the run keeps the edges that a second cut
    /// or union starts from. It reads the run and not the finished face:
    /// a cap whose pieces meet round no vertex still glues, and such a
    /// section of it refuses. This goes when the Boolean has the section
    /// (`work/secttorus/a-cut-round-a-torus-cap-crosses-no-edge-and-refuses.md`).
    ///
    /// A vertex of the outline stays where an edge outside the run ends at
    /// it. Read without a write, so check 12, which asks the merge of the
    /// finished body, holds the run again.
    ///
    /// # Panics
    ///
    /// As [`Body::absorption`].
    fn held_cap(
        &self,
        rep: FaceKey,
        rest: &[FaceKey],
        edge_order: &SecondaryMap<EdgeKey, usize>,
    ) -> Option<EdgeKey> {
        if !matches!(self.proven_face(rep).surface(), Ok(Surface::Torus { .. })) {
            return None;
        }
        let Absorption { kills, left } =
            self.absorption(rep, rest, &Doubled::PeriodCut, edge_order);
        // Each edge left goes with a vertex of the face's inside.
        let first = *left.first()?;
        if kills.len() != rest.len() || !self.undangled(rep, &kills, left.clone()).is_empty() {
            return None;
        }
        let inner: BTreeSet<EdgeKey> = kills.into_iter().chain(left).collect();
        let outline: BTreeMap<crate::entity::HalfEdgeKey, EdgeKey> = core::iter::once(rep)
            .chain(rest.iter().copied())
            .flat_map(|f| self.proven_face(f).half_edges())
            .map(|h| (h, proven(&self.half_edges, h, EntityId::HalfEdge).edge))
            .filter(|(_, e)| !inner.contains(e))
            .collect();
        // Round the outline from one of its halves: the next is the one
        // that starts where this one ends.
        let (&start, _) = outline.first_key_value()?;
        let mut at = start;
        let mut walked = 0;
        loop {
            walked += 1;
            let end = self.half_edge_end(at)?;
            let leaving: Vec<_> = self
                .vertex_orbit_linked(end)
                .into_iter()
                .filter(|&h| !inner.contains(&proven(&self.half_edges, h, EntityId::HalfEdge).edge))
                .collect();
            let [a, b] = leaving[..] else {
                return None;
            };
            at = match (outline.contains_key(&a), outline.contains_key(&b)) {
                (true, false) => a,
                (false, true) => b,
                _ => return None,
            };
            if at == start {
                break;
            }
        }
        (walked == outline.len()).then_some(first)
    }

    /// **Why the run `rep` and `rest` keeps the cuts that authors wrote on
    /// it, though it may not wind**, or `None` where the merge asks the
    /// surgery: they wait for a fold's last step ([`WallCuts::Wait`]).
    /// `parted` are the edges that no author wrote, which go
    /// ([`Body::one_face_parts`]).
    ///
    /// On a carrier with no closed curve that winds ([`Doubled::Windless`])
    /// nothing waits: no later member can make such a wall wind. On a torus
    /// nothing waits either ([`on_a_torus`]).
    ///
    /// # Panics
    ///
    /// As [`Body::absorption`].
    fn held_cuts(
        &self,
        (rep, rest): (FaceKey, &[FaceKey]),
        parted: &BTreeSet<EdgeKey>,
        wall_cuts: WallCuts,
        kind: MergeKind,
        band: Band,
    ) -> Option<MergeCoplanarError> {
        if wall_cuts == WallCuts::Settled
            || on_a_torus(self, rep)
            || self.doubled(rep, kind, band) == Doubled::Windless
        {
            return None;
        }
        let within = |f: FaceKey| f == rep || rest.contains(&f);
        self.adjacent_pairs()
            .find(|(e, plus, minus)| within(plus.face) && within(minus.face) && !parted.contains(e))
            .map(|(edge, ..)| MergeCoplanarError::CutsWait { edge })
    }

    /// Whether `rep`, the survivor of a run on a carrier that is not simply
    /// connected, loses an edge that dangles: on a [`charted`] chart.
    fn prunes(&self, rep: FaceKey) -> bool {
        self.proven_face(rep).surface().is_ok_and(charted)
    }

    /// What an edge a whole run leaves with both halves on `rep` means.
    fn doubled(&self, rep: FaceKey, kind: MergeKind, band: Band) -> Doubled {
        if kind != MergeKind::Curved {
            Doubled::Plane
        } else if self
            .proven_face(rep)
            .surface()
            .is_ok_and(|surface| simply_connected(surface, band))
        {
            Doubled::Windless
        } else if self.prunes(rep) && !on_a_torus(self, rep) {
            Doubled::InTheChart(BTreeSet::new())
        } else {
            Doubled::PeriodCut
        }
    }

    /// Refuses, before any write, a surgery that would leave `rep`'s
    /// outline a lone vertex: `ring` is the loop the surgery is about
    /// to reduce to one, and an outline bounds the face's area, so it
    /// is never one ([`MergeCoplanarError::WholeOutline`]
    /// on `edge`, the edge whose kill would do it).
    fn refuse_lone_outline(
        &self,
        rep: FaceKey,
        ring: crate::entity::LoopKey,
        edge: EdgeKey,
    ) -> Result<(), MergeCoplanarError> {
        let outline = proven(&self.faces, rep, EntityId::Face).outer;
        if ring == outline {
            return Err(MergeCoplanarError::WholeOutline { edge });
        }
        Ok(())
    }

    /// Merges one group into `rep`, its survivor (see the
    /// public op's docs for order and refusals). Runs on the staged
    /// clone.
    ///
    /// The survivor is a parameter rather than `members[0]` so that a
    /// group with no survivor cannot be spelled: every caller has the
    /// seed in hand, and a bare index here would be a panic path for
    /// a state the labeling never produces.
    ///
    /// `kind` is the group's kind as the contract decided it of every
    /// member ([`GroupContract::Runs`]): [`MergeKind::Plane`] or
    /// [`MergeKind::Curved`], never pending, which is set
    /// aside before the surgery. It says what a same-face duplicate on
    /// the survivor means after the absorption. The surgery is told
    /// rather than reading the survivor's surface again, so the one
    /// kind question has one site — and it re-checks what it was told
    /// against the survivor's surface before it mutates anything,
    /// because a curved run told "planar" MERGES where the truthful
    /// call refuses `PeriodClosure`, and nothing downstream of the
    /// surgery would notice.
    fn merge_group(
        &mut self,
        rep: FaceKey,
        rest: &[FaceKey],
        kind: MergeKind,
        tol: Tol,
    ) -> Result<MergedGroup, MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        let band = Band::linear(tol).map_err(|error| MergeCoplanarError::Band { error })?;
        let doubled = self.doubled(rep, kind, band);
        self.merge_group_doubled((rep, rest), kind, &doubled, tol)
    }

    /// [`Body::merge_group`], `doubled` saying what an edge left with both
    /// halves on the survivor means.
    fn merge_group_doubled(
        &mut self,
        (rep, rest): (FaceKey, &[FaceKey]),
        kind: MergeKind,
        doubled: &Doubled,
        tol: Tol,
    ) -> Result<MergedGroup, MergeCoplanarError>
    where
        T: crate::props::AtRestPolicy,
    {
        debug_assert!(
            kind != MergeKind::Pending && self.merge_kind(rep).ok().is_none_or(|k| k == kind),
            "merge_group: the survivor's kind is the contract's ({kind:?})"
        );
        let mut group = MergedGroup {
            kept: rep,
            absorbed: Vec::new(),
            killed_edges: Vec::new(),
            rings_made: Vec::new(),
            killed_vertices: Vec::new(),
        };
        let band = Band::linear(tol).map_err(|error| MergeCoplanarError::Band { error })?;
        // Absorption: each face in turn, across the edge the run's one
        // order names.
        let order = self.absorption(rep, rest, doubled, &self.edge_order());
        for edge_key in order.kills {
            let edge = proven(&self.edges, edge_key, EntityId::Edge);
            let (hp, hm) = self.edge_halves(edge_key, edge);
            let (dying_he, dying_facts) = if hp.face == rep {
                (edge.he_minus, hm)
            } else {
                (edge.he_plus, hp)
            };
            // Re-home the dying face's rings onto the survivor, then
            // kill the shared edge and the face together (kef).
            let other = dying_facts.face;
            let dying = linked(
                &self.faces,
                other,
                EntityId::Face,
                EntityId::Loop(dying_facts.r#loop),
                "face",
            );
            for ring in dying.rings.clone() {
                // The two facts `ring_move` could contradict, RE-READ
                // from the arena here rather than carried down from
                // the scan: the drain's own earlier iterations have
                // mutated ring lists and loop back-pointers in
                // between, and a fact from before a mutation proves
                // nothing about this call.
                debug_assert!(
                    self.get_loop(ring)
                        .and_then(|l| self.get_face(l.face))
                        .is_none_or(|f| f.outer != ring),
                    "merge_group: {}",
                    EstablishedFact::RingIsNotItsFacesOuter.what()
                );
                debug_assert!(
                    self.get_loop(ring)
                        .and_then(|l| self.get_face(l.face))
                        .zip(self.get_face(rep))
                        .is_none_or(|(from, to)| from.shell == to.shell),
                    "merge_group: {}",
                    EstablishedFact::RingAndSurvivorShareAShell.what()
                );
                #[cfg(test)]
                tear_before_ring_move(self, ring);
                self.ring_move_unasked(ring, rep, tol)?;
            }
            // The two facts `kef` could contradict. The drain above is
            // exactly the mutation that invalidates a fact read before
            // it — it is why `SameFace` is NOT one of these — so both
            // are re-derived here, after it.
            debug_assert!(
                self.get_half_edge(dying_he)
                    .zip(self.edge_mate(dying_he, edge_key))
                    .is_none_or(|(dying, mate)| dying.parent_loop != mate.parent_loop),
                "merge_group: {}",
                EstablishedFact::DyingHalvesAreInDifferentLoops.what()
            );
            debug_assert!(
                self.get_face(other).is_none_or(|f| f.rings.is_empty()),
                "merge_group: {}",
                EstablishedFact::AbsorbedFaceIsRingFree.what()
            );
            // The loop the kef leaves on the survivor: across a closed
            // edge that is the whole of both its loops, a lone vertex,
            // which goes with its ring, unless the chart needs it.
            let Some(claim) = proven(&self.edges, edge_key, EntityId::Edge).claim(dying_he) else {
                unreachable!(
                    "{dying_he:?}'s edge {edge_key:?} does not claim it: on a tier-1-valid body \
                     an edge claims the two half-edges that name it"
                )
            };
            let mate_key = claim.mate;
            let dying = proven(&self.half_edges, dying_he, EntityId::HalfEdge);
            let mate = linked(
                &self.half_edges,
                mate_key,
                EntityId::HalfEdge,
                EntityId::Edge(edge_key),
                claim.mate_field(),
            );
            let kept_loop = mate.parent_loop;
            if dying.next == dying_he && mate.next == mate_key {
                self.refuse_lone_outline(rep, kept_loop, edge_key)?;
                let at =
                    self.linked_vertex_point(dying.start, EntityId::HalfEdge(dying_he), "start");
                if !self.chart_spares_vertex(rep, at, band) {
                    return Err(MergeCoplanarError::ChartVertex { edge: edge_key });
                }
            }
            #[cfg(test)]
            tear_before_kef(self, dying_he, edge_key, other);
            self.kef_minting(dying_he, tol)?;
            group.absorbed.push(other);
            group.killed_edges.push(edge_key);
            let Some(kept) = self.get_loop(kept_loop) else {
                unreachable!(
                    "kef removed loop {kept_loop:?}, which its kept half {mate_key:?} claimed: \
                     kef removes only the dying face's loop"
                )
            };
            if let crate::entity::LoopBoundary::Empty { .. } = kept.boundary {
                group.killed_vertices.push(self.delete_lone_ring(kept_loop));
            }
        }
        // Intra-face duplicates: edges now occurring twice within the
        // survivor's loops, those that stay aside ([`Doubled`]). On a
        // curved survivor whose carrier is not simply connected (C12.5, M5
        // PR 9) a same-face duplicate that does not dangle means the
        // cosurface run CLOSED THE FULL PERIOD, and the run's pieces are
        // the ones an author wrote on a closed wall, which it keeps
        // (`docs/DESIGN.md`, `[edges]`: the kernel adds no cut, so none it
        // made reaches here; the Boolean closes its own chart cuts first,
        // `boolean::slit::close_cuts`). Refused typed here; the driver
        // records it as a LOUD skip, so sub-period re-merges (the C12.5
        // through-cut case) proceed and full closures stay unmerged exactly
        // as the operands arrived.
        //
        // On a PLANAR survivor, and on a bridging run's, every duplicate
        // is one of two things, told apart by topology alone (a curved
        // strut that stays, an end of it where the chart is singular or the
        // strut the whole outline, refuses at its plan):
        //
        // - **A dangling seam edge** — one end has no other edge (a
        //   valence-one vertex). It encloses no area: deleting it and
        //   its free end leaves the merged face's region exactly as it
        //   was, whatever the edge's direction or the angle the seam
        //   turned there. `kev` deletes both. A shared chain of `k`
        //   edges loses its `k − 1` interior junctions this way, one
        //   free end at a time, and a junction where several absorbed
        //   faces met goes with the last of its spokes. An edge with
        //   BOTH ends free is a ring holding nothing but itself (the
        //   last edge of a doubled cycle, say the rim of a hole a
        //   coplanar face plugged exactly): both ends go, the second
        //   with the ring, which by then is a lone vertex and encloses
        //   nothing either. Every vertex deleted here is the free end
        //   of a seam edge the glue left dangling, none is on the
        //   merged face's boundary, none is fused into another, and
        //   each is recorded in `killed_vertices`.
        // - **A doubled edge with no free end** separates a genuine
        //   ring from the outline: `kemr` mints it. Dangling edges are
        //   pruned first, and again after every ring, so `kemr` only
        //   ever sees an edge whose two ends both still bound
        //   something.
        let mut closed_through = false;
        let prunes = self.prunes(rep);
        loop {
            let mut duplicates = Vec::new();
            for (edge_key, edge) in self.edges() {
                let (hp, hm) = self.edge_halves(edge_key, edge);
                if hp.face == rep && hm.face == rep {
                    if doubled.stays(self, edge_key) {
                        continue;
                    }
                    duplicates.push((edge_key, (edge.he_plus, hp), (edge.he_minus, hm)));
                }
            }
            let Some(&(first_key, _, _)) = duplicates.first() else {
                break;
            };
            closed_through = true;
            // The first dangling edge in edge-arena order, deleted with
            // its free end (`crate::strut`); one with BOTH ends free is
            // a ring of the survivor holding nothing but itself, the
            // last edge of a doubled cycle the pruning has taken the
            // rest of, and goes with its ring. A ring that is the
            // survivor's outline is refused before any write.
            // On a curved run it is the first a curved face can lose
            // ([`crate::strut::StrutRefusal`]).
            let strut = duplicates.iter().find_map(|&(edge_key, _, _)| {
                self.toward_free_end(edge_key)
                    .filter(|&toward| {
                        !doubled.passes_over_struts()
                            || prunes && self.plan_strut_prune(rep, toward, band).is_ok()
                    })
                    .map(|toward| (edge_key, toward))
            });
            if let Some((edge_key, toward_free)) = strut {
                // question-mark: not-a-search — every edge left twice has to go, and a strut that
                // stays leaves the run as it is.
                let plan = self
                    .plan_strut_prune(rep, toward_free, band)
                    .map_err(|refusal| MergeCoplanarError::strut_stays(refusal, edge_key))?;
                #[cfg(test)]
                tear_before_kev(self, toward_free, edge_key);
                let deleted = self.prune_strut(&plan)?;
                group.killed_edges.push(edge_key);
                group.killed_vertices.extend(deleted);
                continue;
            }
            if doubled.refuses_a_cut() {
                return Err(MergeCoplanarError::PeriodClosure { edge: first_key });
            }
            // One left dangling has its free end at an apex, which the face
            // holds at a vertex: it stays, so the run does.
            if kind == MergeKind::Curved
                && let Some(&(edge, ..)) = duplicates
                    .iter()
                    .find(|&&(edge, ..)| self.toward_free_end(edge).is_some())
            {
                return Err(MergeCoplanarError::PeriodClosure { edge });
            }
            let (edge_key, (he_plus, hp), (he_minus, hm)) = duplicates[0];
            if hp.r#loop != hm.r#loop {
                return Err(MergeCoplanarError::UnsupportedConfiguration { edge: edge_key });
            }
            // The fact `kemr` could contradict, re-read at the call.
            debug_assert!(
                self.get_half_edge(he_plus)
                    .zip(self.get_half_edge(he_minus))
                    .is_none_or(|(a, b)| a.parent_loop == b.parent_loop),
                "merge_group: {}",
                EstablishedFact::DuplicateHalvesShareALoop.what()
            );
            #[cfg(test)]
            tear_before_kemr(self, he_minus);
            let result = self.kemr(he_plus, he_minus)?;
            group.killed_edges.push(edge_key);
            group.rings_made.push(result.ring);
        }
        // Role normalization: the intra-face `kemr` above designates its ring PROVISIONALLY
        // (the plus half's side — the module docs' documented
        // containment question). A group absorbed across TWO disjoint
        // shared runs closes a genuine hole, and the provisional side
        // can put the OUTLINE in the ring slot and the hole in the
        // outer slot — every downstream volume gate is role-invariant,
        // but tessellation is not (the silent-corrupt-export class).
        // Resolve by winding: the outline is the unique cycle winding
        // POSITIVELY around the face's outward normal (the same
        // Newell-functional predicate the boolean join's ring lane
        // decides on); swap it into the outer slot if the kemr put it
        // elsewhere; no unique positive cycle refuses with the verdict
        // that left none ([`Body::merged_outline_ring`]).
        //
        // A bridging run ([`Doubled::Windless`]) is read here after any same-face kill, ring or
        // none: its loops must still close in the chart. A spline net
        // open at one height may meet itself at another, and an edge
        // along that meeting has its two halves on two sides of the
        // chart, so its kill leaves a loop that closes in space alone.
        if !group.rings_made.is_empty() || (doubled.asks_the_chart() && closed_through) {
            // The survivor is resolved HERE, where its liveness is
            // proven in this call: a same-face kill ran (`kemr` or a
            // strut's), which requires the duplicate's loop's face —
            // `rep`, the face both halves were found on through that
            // loop — to be live and kills no face.
            // The role pass reads `rep` proven; the surface, loop and
            // walk lookups it makes read the arena the surgery has just
            // mutated, and announce what they cannot resolve.
            #[cfg(test)]
            {
                let survivor = self.proven_face(rep).record().clone();
                tear_before_role_pass(self, &survivor);
            }
            let outline = if kind == MergeKind::Curved {
                self.curved_outline_ring(rep, &group, tol)?
            } else {
                self.merged_outline_ring(rep, tol)?
            };
            if let Some(i) = outline {
                let Some(fm) = self.faces.get_mut(rep) else {
                    unreachable!(
                        "merge_group: `rep` resolved a few lines above and the winding \
                         pass between is read-only"
                    )
                };
                core::mem::swap(&mut fm.outer, &mut fm.rings[i]);
            }
            if matches!(doubled, Doubled::InTheChart(_))
                && let Some(&edge) = group.killed_edges.last()
                && self.has_a_hole_of_no_width(rep, band)
            {
                return Err(MergeCoplanarError::HoleOfNoWidth { edge });
            }
        }
        Ok(group)
    }

    /// Whether `face`, on a cylinder or a cone, has a ring of no width: the
    /// reading of a face's side ([`geom_brep::props::boundary_material_sign_loops`])
    /// refuses one, and with it the face's area and volume. A width in band
    /// is none here, since that reading would not settle on the face either.
    ///
    /// The face is asked whole, and then each ring alone. A ring of
    /// rulings has no rim, so alone a cylinder's says nothing of its width;
    /// and a cone's outline with a slit in it refuses before its rings are
    /// read.
    ///
    /// **It is this one property of the glued face that holds a run back**,
    /// and no failure of the face or the body at large: a refusal of any
    /// other kind is left to the readers of the face.
    fn has_a_hole_of_no_width(&self, face: FaceKey, band: Band) -> bool {
        use geom_brep::props::{LoopEdge, PropsError};
        let view = self.proven_face(face);
        let Ok(surface) = view.surface() else {
            return false;
        };
        let record = view.record();
        let image = |l: LoopKey| -> Option<Vec<LoopEdge<T>>> {
            let (edges, _) = crate::props::chart_image_edges(self.cycle_loop(l).ok()?).ok()?;
            // The readers leave out a loop that is all spurs.
            geom_brep::chart_image::bounds_area(&edges).then_some(edges)
        };
        let rings: Vec<_> = record.rings.iter().filter_map(|&l| image(l)).collect();
        if rings.is_empty() {
            return false;
        }
        let no_width = |loops: &[&[LoopEdge<T>]]| {
            matches!(
                geom_brep::props::boundary_material_sign_loops(surface, loops, band),
                Err(PropsError::DegenerateFace | PropsError::Escalated { .. })
            )
        };
        let outline = image(record.outer);
        let whole: Vec<&[LoopEdge<T>]> = outline.iter().chain(&rings).map(Vec::as_slice).collect();
        no_width(&whole) || rings.iter().any(|ring| no_width(&[ring]))
    }

    /// **Which of a bridging survivor's rings is its outline**
    /// ([`Self::merge_group`]'s role pass on a simply connected carrier),
    /// each loop asked in the outline slot as the face's lift
    /// reads it ([`Body::face_lift`], the reading the mesh places rings
    /// by): the one slot whose lift places every ring. Each loop is asked
    /// through [`crate::pcurves::face_lift_as`], the record untouched until
    /// one is chosen. `Some(i)` is ring `i`; `None` the loop already there.
    ///
    /// **One question per slot, through the reader door**
    /// ([`RingPlaceRead::Outline`]): does this slot place every ring? The slot's own
    /// lift reads it, and where that does not settle, another slot that
    /// places every ring answers it no. So the record holds one answer per
    /// slot and nothing of the readings, and where no slot answers for one
    /// that could not be read, one escalation.
    ///
    /// **Why another slot answers it.** Two slots cannot both place every
    /// ring. A lift is closed in the chart's cover, and a ring is moved by
    /// whole periods alone. Where slot `A` places `B`, a point of `B` lies
    /// strictly inside `A`'s lift, and two loops of a face do not cross, so
    /// the region `B` bounds lies in the region `A` bounds and has strictly
    /// less area. Were slot `B` to place `A` too, `A`'s would have strictly
    /// less than `B`'s, and a move by whole periods keeps area. Loops that
    /// touch without crossing are covered, and any chart whose closed
    /// channels repeat by a period. A slot's answer is decided, so it holds
    /// at every member of the run's box, and so does the no it gives the
    /// others. A loop that winds closes in no lift, so while a face has one
    /// every slot answers no by its own reading.
    ///
    /// **It rests on the face's loops not crossing**, which this pass takes
    /// as given: the merge's entry gate is tier 2, which reads no geometry.
    /// Tier 3's check 9 reads it on the finished body, off a plane at the
    /// loops' vertices alone ([`crate::one_region`]), so a crossing that no
    /// vertex shows passes
    /// (`work/restfront/check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges.md`).
    /// On a face whose loops do cross, the slot chosen is the one its own
    /// lift places, as on any face, and only the no recorded for an
    /// unsettled slot could be wrong; and points of a ring that crosses the
    /// outline may be placed by different shifts under one record.
    ///
    /// # Errors
    ///
    /// [`MergeCoplanarError::PeriodClosure`], naming the last edge the
    /// run killed, where no slot places every ring, or more than one does,
    /// which only loops that cross can: the
    /// run is left unmerged, and a slot that did not settle leaves its
    /// undecided reading on the log beside the skip, at every scalar
    /// ([`crate::pcurves::RingPlacementError::Undecided`]). A sphere zone whose last meridian the
    /// absorption killed is one: neither rim closes in the chart
    /// ([`crate::pcurves::RingPlacementError::OuterOpen`]), so no slot
    /// places the other, and the meridian stays.
    /// [`MergeCoplanarError::Pcurve`] where the face's rows, dropped by a
    /// join that re-cut its loops, do not mint again, its escalation
    /// carried as it is.
    fn curved_outline_ring(
        &self,
        face: FaceKey,
        group: &MergedGroup,
        tol: Tol,
    ) -> Result<Option<usize>, MergeCoplanarError> {
        let band = Band::linear(tol).map_err(|error| MergeCoplanarError::Band { error })?;
        let record = self.proven_face(face).record();
        // The lift reads stored rows. A join that re-cut the face's loops
        // drops theirs until the result is minted whole, after the merge:
        // such a face is read off a copy with its own rows minted, which
        // read its loops in whichever roles they stand.
        let unminted = self
            .proven_face(face)
            .loops()
            .flat_map(|(l, _, _)| crate::pcurves::loop_rows(self, l))
            .any(|h| self.pcurve(h).is_none() || self.joint(h).is_none());
        let minted;
        let read = if unminted {
            let mut copy = self.clone();
            crate::pcurves::complete_faces(&mut copy, &[face], tol).map_err(|refusals| {
                MergeCoplanarError::Pcurve {
                    source: refusals.into_iter().next().unwrap_or_else(|| {
                        unreachable!("a refused completion carries its refusals")
                    }),
                }
            })?;
            minted = copy;
            &minted
        } else {
            self
        };
        // The lift with `slot` asked as the outline: ring `i` trades places
        // with the outer loop, the rest in their order, the record as it
        // would read with that slot chosen.
        let lifted = |slot: Option<usize>| {
            let mut rings = record.rings.clone();
            let outer = match slot {
                Some(i) => core::mem::replace(&mut rings[i], record.outer),
                None => record.outer,
            };
            crate::pcurves::face_lift_as(read, face, outer, rings, band).map(|_| ())
        };
        let slots: Vec<Option<usize>> = core::iter::once(None)
            .chain((0..record.rings.len()).map(Some))
            .collect();
        let placed = outline_slots(&slots, lifted, band);
        match placed[..] {
            [slot] => Ok(slot),
            _ => Err(MergeCoplanarError::PeriodClosure {
                edge: *group
                    .killed_edges
                    .last()
                    .unwrap_or_else(|| unreachable!("a role pass runs after a kill")),
            }),
        }
    }

    /// Which of the merged survivor's rings is its outline, decided by
    /// winding (doc at the call site): the unique positively-wound
    /// cycle is the outer loop. `Some(i)` means ring `i` must swap into
    /// the outer slot; `None` means the roles are already correct, or
    /// the survivor is not a plane, which has no winding question here
    /// (a curved run refuses `PeriodClosure` before any `kemr`, so the
    /// survivor is a plane at every call).
    ///
    /// Takes the survivor's resolved face record: the caller holds its
    /// liveness proof. `face` is the refusal's payload only.
    ///
    /// # Errors
    ///
    /// A face has one outline, so the one loop read as positive is it,
    /// whatever another is not read as. When no loop is the unique outline,
    /// the verdict that left none, in this order:
    ///
    /// - several positive windings:
    ///   [`MergeCoplanarError::MergedFaceRoleAmbiguous`]
    ///   ([`OutlineVerdict::SeveralPositive`]);
    /// - no positive winding and a loop whose turn is not read:
    ///   [`MergeCoplanarError::Escalated`] ([`MergeDecision::LoopTurn`]),
    ///   since it may be the outline;
    /// - no positive winding and a loop the kernel does not wind, which
    ///   counts as not positive: [`OutlineVerdict::UnsupportedWinding`];
    /// - otherwise every loop is negative or encloses nothing:
    ///   [`OutlineVerdict::AllNegative`].
    ///
    /// # Panics
    ///
    /// Where `face` (which the caller proved live), a surface or walk
    /// key does not resolve, a walk does not close, or a half-edge's edge
    /// does not claim it: the surgery's operators keep the body
    /// tier-1-valid.
    fn merged_outline_ring(
        &self,
        face: FaceKey,
        tol: Tol,
    ) -> Result<Option<usize>, MergeCoplanarError> {
        let band = Band::linear(tol).map_err(|error| MergeCoplanarError::Band { error })?;
        let survivor = self.proven_face(face);
        // The face's OUTWARD normal (S10): "positively wound" means
        // CCW seen from OUTSIDE the material, so on a reversed face
        // the chart normal names the opposite convention and every
        // role assignment below would come out inverted.
        let Some(normal) = face_outward_normal(self, face) else {
            return Ok(None);
        };
        let normal = normal.vec();
        // Every loop's verdict, outline slot first (`None`). A negative
        // winding and a loop that encloses nothing are not positive and
        // name nothing.
        let mut positive: Vec<(Option<usize>, LoopKey)> = Vec::new();
        let (mut unread, mut unsupported) = (None, None);
        let slots = survivor.loops().map(|(lk, _, role)| (role.ring(), lk));
        for (slot, l) in slots {
            match self.planar_loop_winding(l, normal, band) {
                LoopWinding::Wound(Ok(NonzeroSign::Positive)) => positive.push((slot, l)),
                LoopWinding::Wound(Err(why)) => {
                    unread.get_or_insert(why);
                }
                LoopWinding::Wound(Ok(NonzeroSign::Negative)) | LoopWinding::EnclosesNothing => {}
                LoopWinding::Unsupported(_) => {
                    unsupported.get_or_insert(l);
                }
            }
        }
        let verdict = match (&positive[..], unread, unsupported) {
            (&[(slot, _)], _, _) => return Ok(slot),
            ([_, _, ..], _, _) => OutlineVerdict::SeveralPositive {
                loops: positive.iter().map(|&(_, l)| l).collect(),
            },
            ([], Some(crate::LoopTurnUnread { why, gap: diag }), _) => {
                return Err(MergeCoplanarError::Escalated {
                    decision: MergeDecision::LoopTurn(why),
                    diag,
                });
            }
            ([], None, Some(r#loop)) => OutlineVerdict::UnsupportedWinding { r#loop },
            ([], None, None) => OutlineVerdict::AllNegative,
        };
        Err(MergeCoplanarError::MergedFaceRoleAmbiguous { face, verdict })
    }
}

#[cfg(test)]
#[path = "merge_faces_kept_rows.rs"]
pub(crate) mod kept_rows;

#[cfg(test)]
#[path = "merge_faces_spline_rows.rs"]
mod spline_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::test_support_fixtures::{declined_cube, plant_ring_face};

    /// A shared edge of the ops cube, as the pair of faces meeting
    /// there — addressed exactly as the absorption scan addresses it,
    /// through the loops' `face` back-pointers.
    fn adjacent_pair(body: &Body<f64>) -> (FaceKey, FaceKey) {
        body.edges()
            .find_map(|(k, e)| {
                let (hp, hm) = body.edge_halves(k, e);
                (hp.face != hm.face).then_some((hp.face, hm.face))
            })
            .expect("a cube has adjacent faces")
    }

    /// **The survivor search panics on a ring link that does not
    /// resolve**, where it stepped over it.
    #[test]
    fn the_survivor_search_panics_on_a_torn_ring_link() {
        use crate::live::OPERATORS_KEEP_LINKS;
        use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};
        let mut body = structural_planar_cube(Tol::witness());
        let face = body.faces().next().map(|(k, _)| k).expect("a face");
        assert_eq!(
            body.outermost_survivor(
                face,
                Vec::new(),
                &BTreeMap::<FaceKey, Vec<(FaceKey, ())>>::new()
            )
            .0,
            face,
            "no nest"
        );
        let named = crate::review_d18::tear_ring(&mut body, face);
        let premise = [named.as_str(), ROW_FOUR, OPERATORS_KEEP_LINKS];
        assert_torn_op_panics("outermost_survivor", &mut body, &premise, |b| {
            b.outermost_survivor(
                face,
                Vec::new(),
                &BTreeMap::<FaceKey, Vec<(FaceKey, ())>>::new(),
            )
        });
    }

    /// **A dangling absorbed-face key panics naming the face**: the
    /// absorption reads every face of the run, and on a tier-1-valid body
    /// each resolves.
    #[test]
    fn a_dangling_absorbed_face_key_panics_naming_the_face() {
        let tol = Tol::witness();
        let mut body = structural_planar_cube(tol);
        let (rep, other) = adjacent_pair(&body);
        body.faces
            .remove(other)
            .expect("the pair's second face is live before the tear");

        let message = crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| {
            let _ = body.merge_group(rep, &[other], MergeKind::Plane, tol);
        }))
        .expect("the torn link panics");
        assert!(
            message.contains(&format!("{}, which", EntityId::Face(other)))
                && message.contains("does not resolve"),
            "{message}"
        );
    }

    /// The control: with the arena intact the same call absorbs, so
    /// the row above pins the tear and not the fixture.
    #[test]
    fn absorption_of_the_same_pair_runs_on_an_intact_arena() {
        let tol = Tol::witness();
        let mut body = structural_planar_cube(tol);
        let (rep, other) = adjacent_pair(&body);

        let group = body
            .merge_group(rep, &[other], MergeKind::Plane, tol)
            .expect("an intact adjacent pair absorbs");
        assert_eq!(group.kept, rep);
        assert_eq!(group.absorbed, vec![other]);
    }

    // ---- Fixtures whose REGIME is a property of the fixture ----
    //
    // A group's regime must be asserted, never inherited from an
    // accident of the fixture: `declined_cube`'s faces sit on the `mvfs`
    // pending slot, which has no regime at all — the door sets
    // the whole cube aside and no surgery runs. These two build the
    // regime deliberately, out of planes.

    /// The unit cube with the `mvfs` pending slot described IN PLACE
    /// as a real plane, so every face shares one plane key: the
    /// structural rung groups the whole cube and, being planar and
    /// undeclared, it runs under [`GroupRegime::RefusesTheCall`].
    fn structural_planar_cube(tol: Tol) -> Body<f64> {
        let mut body = declined_cube::<f64>(tol).body;
        describe_shared_key(&mut body);
        body
    }

    /// One plane description, used for the faces of the planar
    /// fixtures a row means to glue: one description on distinct keys
    /// is one plane by its margins, declared or not.
    fn flat_plane() -> Surface<f64> {
        flat_plane_at(0.0)
    }

    /// A plane parallel to [`flat_plane`] at height `z`: definitely
    /// another plane wherever `z` is not in band of `0`, so a face on
    /// it is no merge candidate of a face on [`flat_plane`].
    fn flat_plane_at(z: f64) -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.0, 0.0, z),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
        }
    }

    /// Moves every key of `body` that no pair of `declared` names, and
    /// that its faces do not share with a declared key, onto a plane of
    /// its own height: the faces a row leaves undeclared stay apart by
    /// their margins.
    fn separate_undeclared(body: &mut Body<f64>, declared: &[(SurfaceKey, SurfaceKey)]) {
        let named = |k: SurfaceKey| declared.iter().any(|&(a, b)| a == k || b == k);
        let keys: Vec<SurfaceKey> = body
            .faces()
            .map(|(_, f)| f.surface)
            .filter(|&k| !named(k))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        for (i, k) in keys.into_iter().enumerate() {
            *body.surface_mut(k).expect("a live key") = flat_plane_at(10.0 * (i + 1) as f64);
        }
    }

    /// The face wearing each record of `pairs`, where each record is
    /// one face's ([`declare_planes_pairwise`]).
    fn worn_by(body: &Body<f64>, pairs: &[(SurfaceKey, SurfaceKey)]) -> Vec<(FaceKey, FaceKey)> {
        let face = |k: SurfaceKey| {
            body.faces()
                .find(|(_, f)| f.surface == k)
                .map(|(f, _)| f)
                .expect("a face wears the record")
        };
        pairs.iter().map(|&(a, b)| (face(a), face(b))).collect()
    }

    /// Gives every face of `body` its OWN plane key carrying one
    /// description, and returns the declared pairs that glue them:
    /// planar and licensed only by the declaration.
    fn declare_planes_pairwise(body: &mut Body<f64>) -> Vec<(SurfaceKey, SurfaceKey)> {
        describe_shared_key(body);
        let key = body.faces().next().expect("faces").1.surface;
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let mut keys = vec![key];
        for f in &faces[1..] {
            let plane = body.add_surface(flat_plane());
            body.faces.get_mut(*f).expect("live").surface = plane;
            keys.push(plane);
        }
        keys[1..].iter().map(|&k| (keys[0], k)).collect()
    }

    /// The declared planar cube: a group licensed by declarations
    /// alone, with no curved face anywhere.
    fn declared_planar_cube(tol: Tol) -> (Body<f64>, Vec<(SurfaceKey, SurfaceKey)>) {
        let mut body = declined_cube::<f64>(tol).body;
        let declared = declare_planes_pairwise(&mut body);
        (body, declared)
    }

    /// The contract of the group holding every face of `body`, asked
    /// the way the door asks it.
    fn contract_of(body: &Body<f64>) -> GroupContract {
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        contract_over(body, &faces)
    }

    /// The contract of the group holding `faces`, asked the way the
    /// door asks it.
    fn contract_over(body: &Body<f64>, faces: &[FaceKey]) -> GroupContract {
        let kinds = body
            .kind_census()
            .expect("the fixture's faces resolve")
            .kinds;
        Body::<f64>::group_contract(faces[0], &faces[1..], &kinds)
            .expect("the census holds every face")
    }

    /// A planar run's contract: the refusing regime, whatever
    /// licensed the adjacency.
    const PLANAR: GroupContract = GroupContract::Runs {
        regime: GroupRegime::RefusesTheCall,
        kind: MergeKind::Plane,
    };

    /// A curved run's contract: the recording regime.
    const CURVED: GroupContract = GroupContract::Runs {
        regime: GroupRegime::RecordsASkip,
        kind: MergeKind::Curved,
    };

    /// Describes the fixture's one shared pending key as the
    /// unit cylinder, in place: one curved same-key run over the whole
    /// body, the recording regime's fixture.
    fn describe_shared_key_curved(body: &mut Body<f64>) {
        let key = body.faces().next().expect("faces").1.surface;
        *body
            .surfaces
            .get_mut(key)
            .expect("the pending key resolves") =
            crate::SurfaceSlot::plain(unit_cylinder()).unwrap();
    }

    /// Puts two faces across one edge on the unit cylinder, the rest
    /// left pending: a curved run that merges.
    fn curve_an_adjacent_pair(body: &mut Body<f64>) {
        let (first, second) = adjacent_pair(body);
        let sense = geom_brep::FaceSense::ALONG;
        let surface = unit_cylinder();
        body.set_face_surface(first, crate::euler::FaceSurface::New { surface, sense })
            .expect("a live face takes a surface");
        let key = surface_of(body, first);
        body.set_face_surface(second, crate::euler::FaceSurface::Shared { key, sense })
            .expect("a live face takes a shared key");
    }

    /// Re-describes the fixture's shared key as the unit sphere, in
    /// place, as [`describe_shared_key_curved`] does.
    /// The record is the one two faces wear, or every face.
    fn describe_shared_key_sphere(body: &mut Body<f64>) {
        let records: Vec<_> = body.faces().map(|(_, f)| f.surface).collect();
        let key = *records
            .iter()
            .find(|&&k| {
                let wearers = records.iter().filter(|&&j| j == k).count();
                wearers == 2 || wearers == records.len()
            })
            .expect("two faces share a record, or all do");
        *body
            .surfaces
            .get_mut(key)
            .expect("the pending key resolves") = crate::SurfaceSlot::plain(Surface::Sphere {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        })
        .unwrap();
    }

    /// Describes the fixture's one shared pending key as a real plane,
    /// in place — the key is described rather than replaced because a
    /// fresh key would orphan the pending slot and
    /// the entry gate refuses an orphaned surface.
    fn describe_shared_key(body: &mut Body<f64>) {
        let key = body.faces().next().expect("faces").1.surface;
        *body
            .surfaces
            .get_mut(key)
            .expect("the pending key resolves") = crate::SurfaceSlot::plain(flat_plane()).unwrap();
    }

    /// Runs the public door with one tear point armed, and returns
    /// the operator refusal it escaped with. The guard disarms on
    /// drop, so a failing assertion cannot leave the point armed.
    fn escaped_refusal(
        point: TearPoint,
        body: &mut Body<f64>,
        declared: &[(FaceKey, FaceKey)],
        tol: Tol,
    ) -> EulerOpError {
        let outcome = {
            let _armed = ArmedTear::at(point);
            body.merge_coplanar_faces_glued(declared, tol)
        };
        match outcome {
            Err(MergeCoplanarError::Op { error }) => error,
            other => panic!("{point:?}: expected the refusal to escape as Err(Op), got {other:?}"),
        }
    }

    /// **Every planar run refuses and every curved run records** —
    /// the regime is the kind's, whatever licensed the adjacency, so
    /// a declared planar group the merge cannot glue refuses the
    /// call (and the boolean step that ran it) exactly as a
    /// structural one does. Every row below states which fixture
    /// carries which regime instead of inheriting one.
    #[test]
    fn planar_runs_refuse_and_curved_runs_record() {
        let tol = Tol::witness();
        assert_eq!(contract_of(&structural_planar_cube(tol)), PLANAR);
        let (declared_body, _) = declared_planar_cube(tol);
        assert_eq!(contract_of(&declared_body), PLANAR);
        let mut curved = curved_same_key_cube(tol);
        assert_eq!(contract_of(&curved), CURVED);
        // ...and the recording fixture closes its period, whose
        // refusal comes back as a record, not an `Err`.
        let outcome = curved
            .merge_coplanar_faces(tol)
            .expect("a curved run's inventory refusal is recorded");
        let [skipped] = &outcome.skipped[..] else {
            panic!("one recorded skip: {:?}", outcome.skipped)
        };
        assert!(
            matches!(skipped.reason, MergeCoplanarError::PeriodClosure { .. }),
            "{:?}",
            skipped.reason
        );
    }

    /// The fixture a tear point needs: the two `ring_move` tears need
    /// a group whose absorption has a ring to re-home, and `kemr`
    /// needs a merged face with a genuine hole — a doubled edge with
    /// no free end — which a bare cube has not (its seven doubled
    /// edges form a tree, and the pruning takes them all).
    fn fixture_for(point: TearPoint, tol: Tol) -> Body<f64> {
        match point {
            TearPoint::RingBecomesItsFacesOuter | TearPoint::RingsFaceLeavesTheShell => {
                crate::fixtures::ops_holed_box(tol).body
            }
            TearPoint::DuplicateHalvesPartCompany => split_ringed_top(tol),
            _ => declined_cube::<f64>(tol).body,
        }
    }

    /// The half-edge of `face`'s outer loop that starts at `(x, y, z)`.
    fn outer_he_at(body: &Body<f64>, face: FaceKey, at: [f64; 3]) -> crate::entity::HalfEdgeKey {
        let outer = body.get_face(face).expect("live").outer;
        loop_he_at(body, outer, at)
    }

    /// The half-edge of `l` that starts at `(x, y, z)`.
    fn loop_he_at(body: &Body<f64>, l: LoopKey, at: [f64; 3]) -> crate::entity::HalfEdgeKey {
        let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(l).expect("live").boundary
        else {
            panic!("the loop is a cycle")
        };
        body.loop_cycle(first)
            .expect("the cycle closes")
            .into_iter()
            .find(|&he| {
                let v = body.get_half_edge(he).expect("live").start;
                let p = body
                    .get_point(body.get_vertex(v).expect("live").point)
                    .expect("live");
                p.equals_exactly(geom_core::Point3::from_array(at))
            })
            .expect("a half-edge starts there")
    }

    /// **Two U-shaped faces around a hole**, the only same-key pair
    /// of the body: the membrane cube's ringed top, bridged to its
    /// ring from the corner (0, 0) and cut again from the corner
    /// (1, 1) to the ring's far corner, so its two halves share two
    /// straight seams, each running from the outline to the hole.
    /// Every other face — the membrane included — is on a plane key
    /// of its own. Merging the halves `kef`s one seam and leaves the
    /// other doubled with no free end, which is `kemr`'s case.
    fn split_ringed_top(tol: Tol) -> Body<f64> {
        let (mut body, top, _membrane) = cube_with_membrane(tol);
        describe_shared_key(&mut body);
        let ring = body.get_face(top).expect("live").rings[0];
        body.mekr_chord(
            crate::construction::MekrSite::Cycles {
                target: outer_he_at(&body, top, [0.0, 0.0, 1.0]),
                ring: loop_he_at(&body, ring, [0.25, 0.25, 1.0]),
            },
            tol,
        )
        .expect("the bridge joins the ring to the outline");
        let half = body
            .mef_chord(
                crate::construction::MefSite::Chords {
                    he1: outer_he_at(&body, top, [1.0, 1.0, 1.0]),
                    he2: outer_he_at(&body, top, [0.75, 0.75, 1.0]),
                },
                tol,
            )
            .expect("the second cut splits the top in two")
            .face;
        let others: Vec<FaceKey> = body
            .faces()
            .map(|(k, _)| k)
            .filter(|&k| k != top && k != half)
            .collect();
        for (i, f) in others.into_iter().enumerate() {
            body.set_face_surface(
                f,
                crate::euler::FaceSurface::New {
                    surface: flat_plane_at(10.0 * (i + 1) as f64),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .expect("a live face takes a surface");
        }
        assert_eq!(
            validate_closed(&body),
            Ok(()),
            "the fixture is tier-2 legal"
        );
        body
    }

    /// The split ringed top merges back into one face carrying the
    /// hole as a ring: `kef` on one seam, `kemr` on the other, nothing
    /// pruned.
    #[test]
    fn a_seam_with_no_free_end_mints_a_ring() {
        let tol = Tol::witness();
        let mut body = split_ringed_top(tol);
        let outcome = body.merge_coplanar_faces(tol).expect("the halves merge");
        let [group] = &outcome.groups[..] else {
            panic!("one group: {:?}", outcome.groups)
        };
        assert_eq!(group.absorbed.len(), 1);
        assert_eq!(group.rings_made.len(), 1, "{group:?}");
        assert!(group.killed_vertices.is_empty(), "{group:?}");
        assert_eq!(body.get_face(group.kept).expect("live").rings.len(), 1);
        assert_eq!(validate_closed(&body), Ok(()));
    }

    /// **Every key the adjacency test reads that does not resolve
    /// panics naming it** — not `false`, which drops a mergeable
    /// adjacency without a word, and not an extent read over a boundary
    /// the ladder could not walk. The kind census reads a face's surface
    /// link; the adjacency test reads the census for each face and, for
    /// an unglued pair, the boundary's vertex and point links its extent
    /// is read over. Asked of the census and the helper directly: the
    /// door's entry gate refuses each of these tears first
    /// (`the_entry_gate_refuses_every_tear_the_adjacency_scan_reads`).
    /// The first row is the control: the intact pair, two keys of one
    /// plane, reads one plane, so each torn row pins its tear and not the
    /// fixture.
    #[test]
    fn a_torn_adjacency_lookup_panics_naming_its_key() {
        let tol = Tol::witness();
        // Each row tears through the edge's two halves' facts and its
        // two end vertices, plus half's then minus half's start.
        type Tear =
            fn(&mut Body<f64>, HalfEdgeFacts, HalfEdgeFacts, [VertexKey; 2]) -> Option<String>;
        let rows: [(&str, Tear); 5] = [
            ("nothing", |_, _, _, _| None),
            ("a face", |b, _, hm, _| {
                b.faces.remove(hm.face);
                Some(format!(
                    "{:?}, read off a loop's face link, is not in the kind census",
                    hm.face
                ))
            }),
            ("a face's surface", |b, _, hm, _| {
                let k = b.get_face(hm.face).expect("live").surface;
                b.surfaces.remove(k);
                Some(format!(
                    "{}'s surface names {}, which does not resolve",
                    EntityId::Face(hm.face),
                    crate::entity::GeomRef::Surface(k)
                ))
            }),
            ("an end vertex", |b, _, _, [start, _]| {
                b.vertices.remove(start);
                Some(format!(
                    "'s start names {}, which does not resolve",
                    EntityId::Vertex(start)
                ))
            }),
            ("an end point", |b, _, _, [_, start]| {
                let p = b.get_vertex(start).expect("live").point;
                b.points.remove(p);
                Some(format!(
                    "{}'s point names {}, which does not resolve",
                    EntityId::Vertex(start),
                    crate::entity::GeomRef::Point(p)
                ))
            }),
        ];
        for (what, tear) in rows {
            let (mut body, _) = declared_planar_cube(tol);
            let band = Band::linear(tol).expect("the witness tolerance forms a band");
            let (edge_key, edge) = body.edges().next().expect("an edge");
            let (hp, hm) = body.edge_halves(edge_key, edge);
            let starts = <[_; 2]>::from(crate::query::edge_ends(&body, edge_key));
            let want = tear(&mut body, hp, hm, starts);
            let mut got = None;
            let panicked = crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| {
                let mut balls = FaceBalls::of(&body, band);
                got = Some(
                    body.kind_census()
                        .and_then(|census| {
                            Body::faces_continue(&mut balls, hp, hm, &census.records)
                        })
                        .map(|continued| continued.is_some()),
                );
            }));
            match (want, panicked) {
                (None, None) => assert_eq!(got, Some(Ok(true)), "tearing {what}"),
                (Some(want), Some(message)) => {
                    assert!(message.contains(&want), "tearing {what}: {message}");
                }
                (want, panicked) => {
                    panic!("tearing {what}: wanted a panic {want:?}, got {panicked:?} / {got:?}")
                }
            }
        }
    }

    /// **The entry gate refuses every tear the adjacency scan's
    /// helpers read** — the measurement behind their docs' claim that
    /// no input reaches a failed lookup there. Each row tears a
    /// declared planar cube the way one of `planes_declared_equal`'s
    /// lookups would fail (a face a loop points at, that face's
    /// surface, a vertex a half-edge starts at, that vertex's point)
    /// and drives the public door: tier 2 refuses the input, and the
    /// body comes back exactly as it went in.
    #[test]
    fn the_entry_gate_refuses_every_tear_the_adjacency_scan_reads() {
        let tol = Tol::witness();
        type Tear = fn(&mut Body<f64>);
        let tears: [(&str, Tear); 4] = [
            ("a face", |b| {
                let (_, f) = adjacent_pair(b);
                b.faces.remove(f);
            }),
            ("a face's surface", |b| {
                let (f, _) = adjacent_pair(b);
                let k = b.get_face(f).expect("live").surface;
                b.surfaces.remove(k);
            }),
            ("a vertex", |b| {
                let v = b.vertices().next().expect("a vertex").0;
                b.vertices.remove(v);
            }),
            ("a vertex's point", |b| {
                let p = b.vertices().next().expect("a vertex").1.point;
                b.points.remove(p);
            }),
        ];
        for (what, tear) in tears {
            let (mut body, declared) = declared_planar_cube(tol);
            let declared = worn_by(&body, &declared);
            tear(&mut body);
            let before = format!("{body:?}");
            let got = body.merge_coplanar_faces_glued(&declared, tol);
            assert!(
                matches!(got, Err(MergeCoplanarError::InputNotClosed { .. })),
                "tearing {what}: {got:?}"
            );
            assert_eq!(
                format!("{body:?}"),
                before,
                "tearing {what}: the refusal leaves the body as it was"
            );
        }
    }

    /// **A slot that does not settle is answered by the one that places
    /// every ring**, whichever is asked first: the record holds one answer
    /// per slot and no escalation. Where no slot places them, an unsettled
    /// one is chosen by nobody and leaves one escalation, at a slot
    /// decided out beside it or none.
    #[test]
    fn an_unsettled_outline_slot_is_answered_by_the_one_that_places_every_ring() {
        use super::{RingPlaceRead, RingPlacementError as R, outline_slots};
        use geom_core::{Band, Margin, Sign, Tol};
        let band = Band::linear(Tol::witness()).unwrap();
        let ring = crate::entity::LoopKey::default();
        // A slot's lift: `p`laced, `n`owhere, `u`ndecided on a margin its
        // reading logs, or stopped at the bound on `c`opies, which does
        // not tell.
        let read = |script: &'static [u8]| {
            let slots: Vec<_> = core::iter::once(None)
                .chain((1..script.len()).map(|i| Some(i - 1)))
                .collect();
            let bracket = geom_core::k_stats::Bracket::open();
            let placed = outline_slots(
                &slots,
                |slot| match script[slot.map_or(0, |i| i + 1)] {
                    b'p' => Ok(()),
                    b'n' => Err(R::NoShift { ring }),
                    b'c' => Err(R::Copies { ring }),
                    _ => {
                        let margin = Margin::of(0.5 * (band.zero() + band.escalate()));
                        let cause = crate::validate::decide(
                            geom_core::test_support::StandIn::Reading,
                            margin,
                            band,
                        )
                        .map_err(geom_core::Escalation::erased)
                        .map(|sign| panic!("in band, read {sign:?}"))
                        .unwrap_err();
                        Err(R::Undecided {
                            ring,
                            cause: crate::pcurves::ChainSideUnread::InBand(cause),
                        })
                    }
                },
                band,
            );
            let log = bracket.finish();
            let signs: Vec<_> = log
                .verdicts
                .iter()
                .map(|v| {
                    assert_eq!(v.predicate, RingPlaceRead::Outline.erased());
                    v.sign == Sign::Positive
                })
                .collect();
            let escalated: Vec<_> = log.escalations.iter().map(|e| e.source.predicate).collect();
            (placed, signs, escalated)
        };
        let (yes, no) = (true, false);
        assert_eq!(read(b"pn"), (vec![None], vec![yes, no], vec![]));
        assert_eq!(read(b"pu"), (vec![None], vec![yes, no], vec![]));
        assert_eq!(read(b"up"), (vec![Some(0)], vec![no, yes], vec![]));
        assert_eq!(read(b"unp"), (vec![Some(1)], vec![no, no, yes], vec![]));
        assert_eq!(
            read(b"un"),
            (vec![], vec![no], vec![RingPlaceRead::Outline.erased()])
        );
        assert_eq!(read(b"nn"), (vec![], vec![no, no], vec![]));
        assert_eq!(read(b"cp"), (vec![Some(0)], vec![no, yes], vec![]));
        assert_eq!(
            read(b"cn"),
            (vec![], vec![no], vec![RingPlaceRead::Outline.erased()])
        );
    }

    /// Runs the public door on the split ringed top — whose merge
    /// mints a ring and so reaches the role pass — with one lookup
    /// tear armed there, checks the body comes back as it went in (the
    /// door stages on a clone), and returns the body and the panic's
    /// message.
    fn role_pass_tear(point: TearPoint) -> (Body<f64>, String) {
        let tol = Tol::witness();
        let mut body = split_ringed_top(tol);
        let before = format!("{body:?}");
        let message = crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| {
            let _armed = ArmedTear::at(point);
            let _ = body.merge_coplanar_faces(tol);
        }))
        .unwrap_or_else(|| panic!("{point:?}: the torn lookup panics"));
        assert_eq!(
            format!("{body:?}"),
            before,
            "{point:?}: the panic leaves the caller's body as it was"
        );
        (body, message)
    }

    /// **The survivor's surface, torn under the role pass, panics
    /// naming that surface** — not read as "not a plane", which would
    /// leave the roles as the `kemr` put them. The role pass reads the
    /// arena after the surgery has mutated it, so the entry gate's
    /// proof does not reach it.
    #[test]
    fn a_torn_survivor_surface_in_the_role_pass_panics_naming_it() {
        let (body, message) = role_pass_tear(TearPoint::SurvivorLosesItsSurface);
        let shared = body
            .faces()
            .map(|(_, f)| f.surface)
            .find(|&k| body.faces().filter(|(_, f)| f.surface == k).count() == 2)
            .expect("the merged pair shares one surface");
        assert!(
            message.contains(&format!(
                "'s surface names {}, which does not resolve",
                crate::entity::GeomRef::Surface(shared)
            )),
            "names the surface the merged pair shares: {message}"
        );
    }

    /// **A point torn under the winding walk panics naming the
    /// point**, not the loop the walk started from alone.
    #[test]
    fn a_torn_outline_point_in_the_role_pass_panics_naming_it() {
        let (body, message) = role_pass_tear(TearPoint::OutlineLosesAPoint);
        assert!(
            body.vertices().any(|(k, v)| message.contains(&format!(
                "{}'s point names {}, which does not resolve",
                EntityId::Vertex(k),
                crate::entity::GeomRef::Point(v.point)
            ))),
            "names a vertex's point: {message}"
        );
    }

    /// Every fact the surgery re-checks, each with the tear that reaches
    /// its operator. A planar run reaches them all under the REFUSING
    /// regime. Under the RECORDING one a run on any curved carrier
    /// reaches the absorption's four, and one on a simply connected
    /// carrier `kev`'s and `kemr`'s too; any other refuses
    /// `PeriodClosure` at its first same-face duplicate, before either.
    const EVERY_FACT: [(TearPoint, EstablishedFact); 6] = [
        (
            TearPoint::RingBecomesItsFacesOuter,
            EstablishedFact::RingIsNotItsFacesOuter,
        ),
        (
            TearPoint::RingsFaceLeavesTheShell,
            EstablishedFact::RingAndSurvivorShareAShell,
        ),
        (
            TearPoint::DyingHalfJoinsItsMatesLoop,
            EstablishedFact::DyingHalvesAreInDifferentLoops,
        ),
        (
            TearPoint::DrainedFaceRegainsARing,
            EstablishedFact::AbsorbedFaceIsRingFree,
        ),
        (
            TearPoint::StrutBecomesASelfLoop,
            EstablishedFact::StrutHalvesHaveDistinctEnds,
        ),
        (
            TearPoint::DuplicateHalvesPartCompany,
            EstablishedFact::DuplicateHalvesShareALoop,
        ),
    ];

    /// **A refusal that contradicts a re-checked fact escapes under
    /// the RECORDING regime.** One row-body per [`EstablishedFact`]
    /// the surgery re-checks and a curved run can reach, driven
    /// through the PUBLIC door with the matching tear point armed.
    ///
    /// Each tear sits immediately after the `debug_assert!` that
    /// proves the fact and immediately before the operator call, so
    /// it exercises exactly the window the re-check cannot cover —
    /// which is the whole of what "contradicts a fact this door
    /// re-checks" claims. A torn INPUT cannot reach any of these
    /// arms: the entry gate refuses one before a group is staged.
    /// Every variant here is a legal refusal elsewhere, so under
    /// [`GroupRegime::RecordsASkip`] only the door's placement keeps
    /// it from being filed as an inventory skip.
    #[test]
    fn every_contradicted_fact_escapes_the_recording_regime() {
        let tol = Tol::witness();
        for (point, want) in EVERY_FACT {
            let mut body = fixture_for(point, tol);
            match point {
                // `kev` and `kemr` are reached on a curved run only by one
                // on a simply connected carrier, here a sphere's.
                TearPoint::StrutBecomesASelfLoop | TearPoint::DuplicateHalvesPartCompany => {
                    describe_shared_key_sphere(&mut body);
                }
                // A ring to re-home is read by the surgery alone.
                TearPoint::RingBecomesItsFacesOuter | TearPoint::RingsFaceLeavesTheShell => {
                    describe_shared_key_curved(&mut body);
                }
                // The whole cube closes its period, which is read before
                // any surgery; two faces across one edge merge.
                _ => curve_an_adjacent_pair(&mut body),
            }
            let kinds = body
                .kind_census()
                .expect("the fixture's faces resolve")
                .kinds;
            let curved: Vec<FaceKey> = body
                .faces()
                .map(|(k, _)| k)
                .filter(|&k| kinds.get(k) == Some(&MergeKind::Curved))
                .collect();
            assert_eq!(contract_over(&body, &curved), CURVED, "{point:?}");
            let error = escaped_refusal(point, &mut body, &[], tol);
            assert_eq!(
                OpPlacement::of(&error),
                OpPlacement::Contradicts(want),
                "{point:?} produced {error_at}",
                error_at = error.render(geom_brep::recourse::Reading::Build)
            );
            assert!(MergeCoplanarError::Op { error }.is_arena_fault());
        }
    }

    /// Every tear under [`GroupRegime::RefusesTheCall`], where the
    /// escape changes no outcome and the row's value is that each
    /// operator is reached and its refusal still names the operator's
    /// own variant — `kev` on the cube's pruned seam tree, `kemr` on
    /// the holed box's ring.
    #[test]
    fn every_contradicted_fact_refuses_the_refusing_regime() {
        let tol = Tol::witness();
        for (point, want) in EVERY_FACT {
            let mut body = fixture_for(point, tol);
            describe_shared_key(&mut body);
            assert_eq!(contract_of(&body), PLANAR, "{point:?}");
            let error = escaped_refusal(point, &mut body, &[], tol);
            assert_eq!(
                OpPlacement::of(&error),
                OpPlacement::Contradicts(want),
                "{point:?} produced {error_at}",
                error_at = error.render(geom_brep::recourse::Reading::Build)
            );
        }
    }

    // ---- The nested (membrane) group: `SameFace` is INVENTORY ----
    //
    // The reviewer's falsification, adopted. The absorption's own
    // `ring_move` drain re-homes the dying loop onto the survivor, so
    // a fact the scan read before it proves nothing at the `kef`
    // after it — which is why `SameFace` is placed by the enum and
    // not contradicted here.

    /// The unit cube whose TOP face carries a square inner ring, with
    /// a coplanar membrane face covering the opening — the holed
    /// box's construction stopped one step before the tube is grown.
    /// Built entirely by Euler operators, so it is a tier-1/tier-2
    /// valid body. Its faces stay on the `mvfs` pending key; a row
    /// that runs the surgery on it describes that key first.
    ///
    /// The shared rim edges have their top-face half in the top
    /// face's RING and their membrane half in the membrane's outer
    /// loop, which is the nesting the drain re-homes.
    fn cube_with_membrane(tol: Tol) -> (Body<f64>, FaceKey, FaceKey) {
        let crate::test_support_fixtures::CubeOps {
            mut body,
            seed,
            mefs,
            ..
        } = declined_cube::<f64>(tol);
        let membrane = plant_ring_face(
            &mut body,
            mefs[1].he_plus,
            &[
                geom_core::Point3::new(0.25, 0.25, 1.0),
                geom_core::Point3::new(0.75, 0.25, 1.0),
                geom_core::Point3::new(0.75, 0.75, 1.0),
                geom_core::Point3::new(0.25, 0.75, 1.0),
            ],
            tol,
        )
        .membrane;
        (body, seed.face, membrane.face)
    }

    /// The membrane fixture is a valid closed body with the nesting
    /// the row below depends on.
    #[test]
    fn the_membrane_fixture_is_valid_and_nested() {
        let tol = Tol::witness();
        let (body, top, membrane) = cube_with_membrane(tol);
        assert_eq!(crate::validate::validate(&body), Ok(()));
        assert_eq!(validate_closed(&body), Ok(()));
        assert_eq!(body.get_face(top).expect("live").rings.len(), 1);
        assert!(body.get_face(membrane).expect("live").rings.is_empty());
        assert_eq!(
            body.get_face(top).expect("live").surface,
            body.get_face(membrane).expect("live").surface
        );
    }

    /// **A ring half-edge its own edge does not claim panics in the
    /// survivor search**, naming both, rather than reading the edge's
    /// plus half as its mate and asking about the wrong face.
    #[test]
    fn an_unclaimed_ring_half_edge_panics_in_the_survivor_search() {
        let tol = Tol::witness();
        let (mut body, top, membrane) = cube_with_membrane(tol);
        let ring = body.get_face(top).expect("live").rings[0];
        let crate::entity::LoopBoundary::Cycle { first } =
            body.get_loop(ring).expect("live").boundary
        else {
            panic!("the ring is a cycle")
        };
        let own = body.get_half_edge(first).expect("live").edge;
        let other = body
            .edges()
            .map(|(k, _)| k)
            .find(|&k| k != own)
            .expect("another edge");
        body.half_edges.get_mut(first).expect("live").edge = other;
        let message = crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| {
            let _ = body.outermost_survivor(
                top,
                vec![membrane],
                &BTreeMap::<FaceKey, Vec<(FaceKey, ())>>::new(),
            );
        }))
        .expect("an unclaimed ring half-edge panics");
        assert!(
            message.contains(&format!("{first:?}'s edge {other:?} does not claim it")),
            "{message}"
        );
    }

    /// **`kef` reports [`EulerOpError::SameFace`] on a body that was
    /// never torn.** With the survivor the face INSIDE the ring, the
    /// absorption's own drain re-homes the dying half-edge's parent
    /// loop onto the survivor, and the `kef` that follows reads one
    /// face on both sides.
    ///
    /// This is why the fact the scan reads is not the fact the call
    /// can be held to: `SameFace` takes the enum's verdict and stays
    /// an inventory refusal.
    #[test]
    fn kef_reports_same_face_on_an_untorn_nested_group() {
        let tol = Tol::witness();
        let (mut body, top, membrane) = cube_with_membrane(tol);
        describe_shared_key(&mut body);
        assert_eq!(
            body.merge_group(membrane, &[top], MergeKind::Plane, tol),
            Err(MergeCoplanarError::Op {
                error: EulerOpError::SameFace { face: membrane },
            }),
        );
        assert!(
            !MergeCoplanarError::Op {
                error: EulerOpError::SameFace { face: membrane },
            }
            .is_arena_fault(),
            "an inventory refusal on an untorn body must not escape the regime"
        );
    }

    /// **A face plugging a hole of a coplanar neighbour merges into
    /// it, and the merged face wears the description the glued pair
    /// records first, whichever of the two that is.** The nested fixture
    /// with the inner face (the membrane) arena-FIRST, licensed by glued
    /// pairs alone. Kept as the survivor, the membrane would receive the
    /// top face's ring in the absorption's drain and leave `kef` one
    /// face on both sides (`SameFace`,
    /// `kef_reports_same_face_on_an_untorn_nested_group`); the door
    /// keeps the OUTER face instead, absorbs the membrane across its
    /// rim, and the hole's rim — a doubled cycle — is cut off as a ring
    /// and pruned away. One face, no ring, tier 2 green, on the
    /// membrane's surface where the pair records it first and on the
    /// host's own where the pair records the host first.
    #[test]
    fn a_face_plugging_a_neighbours_hole_merges_into_it() {
        let tol = Tol::witness();
        for membrane_first in [true, false] {
            let (mut body, membrane) = cube_with_arena_first_membrane(tol);
            let first = body.faces().map(|(k, _)| k).next().expect("faces");
            assert_eq!(first, membrane, "the plug is arena-first");
            // Every face on its own plane key; ONE pair glued: the plug
            // against the face whose ring it fills.
            let host = body
                .faces()
                .find(|(_, f)| !f.rings.is_empty())
                .map(|(k, _)| k)
                .expect("a face carries the ring");
            let mut glued = declare_planes_pairwise(&mut body);
            let host_key = surface_of(&body, host);
            let membrane_key = surface_of(&body, membrane);
            glued.retain(|&(_, k)| k == host_key);
            assert_eq!(glued, vec![(membrane_key, host_key)]);
            separate_undeclared(&mut body, &glued);
            // The plug and its host lie at z = 0: the glue reads their
            // cells against the record it keeps.
            for k in [host_key, membrane_key] {
                *body.surface_mut(k).expect("a live key") = flat_plane_at(0.0);
            }
            if !membrane_first {
                glued = vec![(host_key, membrane_key)];
            }
            assert_eq!(validate_closed(&body), Ok(()));
            let outcome = body
                .merge_coplanar_faces_glued(&worn_by(&body, &glued), tol)
                .expect("the plug merges into the face it plugs");
            let [group] = &outcome.groups[..] else {
                panic!("one group: {:?}", outcome.groups)
            };
            assert_eq!(group.kept, host, "the outer face survives");
            assert_eq!(group.absorbed, vec![membrane]);
            assert!(outcome.skipped.is_empty(), "{:?}", outcome.skipped);
            assert!(
                body.get_face(group.kept).expect("live").rings.is_empty(),
                "the hole is gone"
            );
            assert_eq!(
                surface_of(&body, group.kept),
                glued[0].0,
                "membrane first {membrane_first}: the merged face wears the description \
                 its glued pair records first"
            );
            assert_eq!(validate_closed(&body), Ok(()));
        }
    }

    /// The membrane fixture with the inner face arena-first: a `kef`
    /// before the rim is grown frees the seed face's slot, which the
    /// membrane's `add_face` then reuses.
    fn cube_with_arena_first_membrane(tol: Tol) -> (Body<f64>, FaceKey) {
        let cube = declined_cube::<f64>(tol);
        let mut body = cube.body;
        let seed_face = cube.seed.face;
        let victim = body
            .edges()
            .find_map(|(k, e)| {
                let (hp, hm) = body.edge_halves(k, e);
                if hp.face == seed_face && hm.face != seed_face {
                    Some(e.he_plus)
                } else if hm.face == seed_face && hp.face != seed_face {
                    Some(e.he_minus)
                } else {
                    None
                }
            })
            .expect("the seed face has a neighbour");
        body.kef(victim).expect("the seed face is absorbed");
        // The bottom cap hosts the ring: the `kef` absorbs the seed (the
        // top cap) into a side, so the bottom is the cap left on one
        // plane, and the glue's class reading reads the plug and its
        // host there.
        let host = cube.mefs[0].face;
        let host_he = {
            let outer = body.get_face(host).expect("live").outer;
            let crate::entity::LoopBoundary::Cycle { first } =
                body.get_loop(outer).expect("live").boundary
            else {
                panic!("an outer loop is a cycle")
            };
            first
        };
        let membrane = plant_ring_face(
            &mut body,
            host_he,
            &[
                geom_core::Point3::new(0.25, 0.25, 0.0),
                geom_core::Point3::new(0.25, 0.75, 0.0),
                geom_core::Point3::new(0.75, 0.75, 0.0),
                geom_core::Point3::new(0.75, 0.25, 0.0),
            ],
            tol,
        )
        .membrane;
        (body, membrane.face)
    }

    /// **The door's placement is exhaustive, and an arm it
    /// contradicts escapes the regime.**
    ///
    /// Over the crate's shared sample array
    /// ([`crate::euler::every_euler_op_error_once`], which carries
    /// the coverage and discriminant-order assertions), so a variant
    /// added without a placement fails by name. A contradicted
    /// variant names its fact and escapes; an inventory one does not;
    /// an `Argument` panics, since every key the surgery hands an
    /// operator it read from the body.
    #[test]
    fn the_doors_placement_is_exhaustive() {
        for error in crate::euler::every_euler_op_error_once() {
            if matches!(error, EulerOpError::Argument(_)) {
                let message = crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| {
                    let _ = OpPlacement::of(&error);
                }))
                .unwrap_or_else(|| {
                    panic!(
                        "{error_at}: an argument refusal is placed nowhere",
                        error_at = error.render(geom_brep::recourse::Reading::Build)
                    )
                });
                assert!(
                    message.contains("merge_group handed an operator a stale argument"),
                    "{message}"
                );
                continue;
            }
            let escapes = MergeCoplanarError::Op {
                error: error.clone(),
            }
            .is_arena_fault();
            match OpPlacement::of(&error) {
                OpPlacement::Contradicts(fact) => {
                    assert!(!fact.what().is_empty());
                    assert!(
                        escapes,
                        "{error_at}",
                        error_at = error.render(geom_brep::recourse::Reading::Build)
                    );
                }
                OpPlacement::Inventory => assert!(
                    !escapes,
                    "{error_at}",
                    error_at = error.render(geom_brep::recourse::Reading::Build)
                ),
            }
        }
    }

    /// **The regime split, wired.** `records` is the whole of it and
    /// has one production call site, so this reds if the arena-fault
    /// conjunct is deleted from it — which pinning the classifier
    /// alone did not.
    ///
    /// No INPUT can pin this behaviourally — the door's tier-2 entry
    /// gate refuses a torn body before any group is staged, so no
    /// valid input reaches a corruption refusal under either regime.
    /// The behavioural pins go through the door's own tear points
    /// instead ([`TearPoint`],
    /// `every_contradicted_fact_escapes_the_recording_regime`); this
    /// row states that the regime applies the rule, over a variant
    /// the door contradicts.
    #[test]
    fn only_inventory_refusals_are_ever_recorded() {
        let arena = MergeCoplanarError::Op {
            error: EulerOpError::NotSameLoop {
                he1: crate::entity::HalfEdgeKey::default(),
                he2: crate::entity::HalfEdgeKey::default(),
            },
        };
        let inventory = MergeCoplanarError::GroupNotClosed { errors: Vec::new() };
        assert!(
            GroupRegime::RecordsASkip.records(&inventory),
            "the recording regime records an inventory refusal"
        );
        assert!(
            !GroupRegime::RecordsASkip.records(&arena),
            "a torn arena refuses the call even where the group would record"
        );
        assert!(
            !GroupRegime::RefusesTheCall.records(&inventory),
            "the refusing regime records nothing"
        );
        assert!(!GroupRegime::RefusesTheCall.records(&arena));
    }

    /// **The arena-fault class is the facts the door contradicts.**
    /// The door's docs promise that a refusal reporting a torn arena
    /// never becomes a record; this pins the membership that promise
    /// needs, at the sample the merge can actually raise.
    ///
    /// Each contradicted variant is a legal fact about an operation
    /// elsewhere, but an operator at THIS door raises it only against a
    /// fact the surgery re-checked immediately before the call, so it
    /// reports the arena and escapes.
    #[test]
    fn the_arena_fault_class_is_the_contradicted_facts() {
        let he = crate::entity::HalfEdgeKey::default();
        let contradicted = [
            EulerOpError::FaceHasRings {
                face: FaceKey::default(),
            },
            EulerOpError::SameLoop {
                r#loop: LoopKey::default(),
            },
            EulerOpError::NotSameLoop { he1: he, he2: he },
            EulerOpError::SelfLoopEdge {
                edge: EdgeKey::default(),
                vertex: VertexKey::default(),
            },
            EulerOpError::RingIsOuter {
                r#loop: LoopKey::default(),
            },
            EulerOpError::CrossShell {
                f1: FaceKey::default(),
                f2: FaceKey::default(),
            },
        ];
        for error in contradicted {
            assert!(
                MergeCoplanarError::Op {
                    error: error.clone()
                }
                .is_arena_fault(),
                "{error_at} contradicts a fact merge_group established, so it escapes",
                error_at = error.render(geom_brep::recourse::Reading::Build)
            );
            assert!(matches!(
                OpPlacement::of(&error),
                OpPlacement::Contradicts(_)
            ));
        }
        // `SameFace` is inventory: the absorption's own drain can
        // re-home the dying loop onto the survivor and leave `kef`
        // reading one face on both sides, on a body that was never
        // torn (`kef_reports_same_face_on_an_untorn_nested_group`).
        assert!(
            !MergeCoplanarError::Op {
                error: EulerOpError::SameFace {
                    face: FaceKey::default()
                }
            }
            .is_arena_fault()
        );
        // A merge-local refusal is never an arena fault.
        assert!(!MergeCoplanarError::GroupNotClosed { errors: Vec::new() }.is_arena_fault());
        assert!(
            !MergeCoplanarError::PeriodClosure {
                edge: EdgeKey::default()
            }
            .is_arena_fault()
        );
    }

    /// **`edge_halves` panics on a torn link; it does not skip the
    /// edge.** Skipping would pass the poisoned edge over, find
    /// nothing to absorb, and merge nothing while reporting `Ok`.
    #[test]
    fn a_torn_parent_loop_link_panics_rather_than_skipping_the_edge() {
        let tol = Tol::witness();
        let mut body = structural_planar_cube(tol);
        let (rep, other, he_plus) = body
            .edges()
            .find_map(|(k, e)| {
                let (hp, hm) = body.edge_halves(k, e);
                (hp.face != hm.face).then_some((hp.face, hm.face, e.he_plus))
            })
            .expect("a cube has adjacent faces");
        body.half_edges
            .get_mut(he_plus)
            .expect("the shared edge's plus half is live")
            .parent_loop = LoopKey::default();

        let message = crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| {
            let _ = body.merge_group(rep, &[other], MergeKind::Plane, tol);
        }))
        .expect("a torn parent-loop link panics, never passed over");
        assert!(
            message.contains(&format!(
                "{}'s parent_loop names {}, which does not resolve",
                EntityId::HalfEdge(he_plus),
                EntityId::Loop(LoopKey::default())
            )),
            "{message}"
        );
    }

    /// **A broken orbit panics, not read as "no tip".** A `false`
    /// would route the pruning from `kev` to `kemr` and change the
    /// group's Euler delta on a torn arena.
    ///
    /// It pins `strut_tip` rather than the surgery: reaching the tip
    /// search with a broken orbit needs the arena torn BETWEEN the
    /// absorption and the free-end test, and the surgery offers no
    /// tear point there. `strut_tip` is that decision and has one
    /// production call site.
    #[test]
    fn a_broken_vertex_orbit_panics_rather_than_answering_no_tip() {
        let tol = Tol::witness();
        let mut body = declined_cube::<f64>(tol).body;
        let he = body
            .edges()
            .map(|(_, e)| e.he_plus)
            .next()
            .expect("a cube has edges");
        assert!(
            !body.strut_tip(he),
            "an intact cube's half-edge has a two-member orbit"
        );

        // Tear the edge back-pointer so the orbit's `mate` step
        // cannot resolve; the half-edge itself stays live.
        body.half_edges
            .get_mut(he)
            .expect("the half-edge is live")
            .edge = EdgeKey::default();
        let message = crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| {
            let _ = body.strut_tip(he);
        }))
        .expect("a broken orbit panics, not a `false`");
        assert!(
            message.contains(&format!("the orbit walk from {he:?} breaks at")),
            "{message}"
        );
    }

    /// **The kind question is asked of every member.** A group whose
    /// members are not all of one surface kind has no regime, and the
    /// refusal names both sides rather than letting arena order pick
    /// the contract.
    ///
    /// The mixed group is built at the arena: every rung of the door
    /// joins two faces of one kind, so none mints one.
    #[test]
    fn a_group_that_straddles_two_surface_kinds_has_no_regime() {
        let tol = Tol::witness();
        let mut body = declined_cube::<f64>(tol).body;
        let (rep, other) = adjacent_pair(&body);
        // Both surfaces are set here: the fixture's faces are pending
        // since mvfs, and the row is about KINDS, not about
        // which kind a fixture happens to leave behind.
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
        });
        let cylinder = body.add_surface(Surface::Cylinder {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        });
        body.faces
            .get_mut(rep)
            .expect("the pair's first face is live")
            .surface = plane;
        body.faces
            .get_mut(other)
            .expect("the pair's second face is live")
            .surface = cylinder;

        let split = Err(MergeCoplanarError::GroupKindSplit {
            face: rep,
            kind: MergeKind::Plane,
            other,
            other_kind: MergeKind::Curved,
        });
        let contract = |body: &Body<f64>, a: FaceKey, b: FaceKey| {
            let kinds = body
                .kind_census()
                .expect("the fixture's faces resolve")
                .kinds;
            Body::<f64>::group_contract(a, &[b], &kinds)
        };
        assert_eq!(contract(&body, rep, other), split);
        // Both orders answer, and both name the same two faces the
        // same way.
        assert_eq!(contract(&body, other, rep), split);

        // The pending face is the third kind, and a group holding one
        // beside a described face of EITHER kind has no contract.
        let pending = body.add_pending_surface();
        body.faces
            .get_mut(other)
            .expect("the pair's second face is live")
            .surface = pending;
        let split = Err(MergeCoplanarError::GroupKindSplit {
            face: rep,
            kind: MergeKind::Plane,
            other,
            other_kind: MergeKind::Pending,
        });
        assert_eq!(contract(&body, rep, other), split);
        assert_eq!(contract(&body, other, rep), split);
        body.faces
            .get_mut(rep)
            .expect("the pair's first face is live")
            .surface = cylinder;
        let split = Err(MergeCoplanarError::GroupKindSplit {
            face: rep,
            kind: MergeKind::Curved,
            other,
            other_kind: MergeKind::Pending,
        });
        assert_eq!(contract(&body, rep, other), split);
        assert_eq!(contract(&body, other, rep), split);
    }

    /// **A run of pending faces is set aside, not run.** The contract
    /// of [`crate::test_support_fixtures::declined_cube`]'s six faces on their one pending key is
    /// [`GroupContract::SetAside`] — no regime, because a pending face
    /// is neither of the two kinds the regimes are written for — and
    /// the door names the faces.
    #[test]
    fn a_pending_run_has_no_regime_and_is_set_aside() {
        let tol = Tol::witness();
        let body = declined_cube::<f64>(tol).body;
        assert_eq!(contract_of(&body), GroupContract::SetAside);
    }

    /// The unit cylinder about `z`.
    fn unit_cylinder() -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    /// A bilinear net over the unit square with every `x` poisoned:
    /// A net that is not finite: corrupt geometry that cannot
    /// evaluate.
    fn poisoned_net() -> Surface<f64> {
        let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1)
            .expect("a clamped linear knot vector");
        let net = geom::NurbsSurface::new(
            kv.clone(),
            kv,
            (0..4)
                .map(|i| geom_core::Point3::new(f64::NAN, f64::from(i % 2), f64::from(i / 2)))
                .collect(),
            vec![1.0; 4],
        )
        .expect("four control points on a 2x2 net");
        assert!(!net.is_finite());
        Surface::Nurbs(std::sync::Arc::new(net))
    }

    /// **The answers of [`MergeKind::of`] at the values that decide
    /// them** — a plane, an analytic curved surface, a pending slot,
    /// and the arm that could be got wrong either way: a POISONED net
    /// has no kind, and through [`Body::merge_kind`] that is the typed
    /// refusal naming the face — never the pending kind's benign answer
    /// and never the curved arm.
    #[test]
    fn merge_kind_answers_each_surface_state() {
        let tol = Tol::witness();
        let of = |s: Surface<f64>| MergeKind::of(&crate::SurfaceSlot::plain(s).unwrap());
        assert_eq!(of(flat_plane()), Ok(MergeKind::Plane));
        assert_eq!(of(unit_cylinder()), Ok(MergeKind::Curved));
        assert_eq!(
            MergeKind::of(&crate::SurfaceSlot::<f64>::pending()),
            Ok(MergeKind::Pending)
        );
        assert_eq!(of(poisoned_net()), Err(PoisonedNet));
        let mut body = declined_cube::<f64>(tol).body;
        let face = body.faces().next().expect("a cube has faces").0;
        body.set_face_surface(
            face,
            crate::euler::FaceSurface::New {
                surface: poisoned_net(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("a live face takes a surface");
        assert_eq!(
            body.merge_kind(face),
            Err(MergeCoplanarError::PoisonedSurfaceDescription { face })
        );
        assert!(
            MergeKind::Plane < MergeKind::Curved && MergeKind::Curved < MergeKind::Pending,
            "the refusal's naming order"
        );
    }

    /// **A poisoned net refuses the call before any surgery.** Two
    /// adjacent faces of the cube share one key carrying a net in
    /// that is not finite; the other four are pending. The
    /// door refuses [`MergeCoplanarError::PoisonedSurfaceDescription`]
    /// naming the arena-first poisoned face and leaves the body
    /// byte-identical — the pending faces are not set aside into an
    /// `Ok`, because the call never gets past its census.
    ///
    /// Reds against the described arm: the pair groups as a curved
    /// same-key run, `kef` kills their shared edge on the trial, the
    /// tier-2 gate passes (it reads no surface), and the door returns
    /// `Ok` with the group committed — surgery over a description
    /// tier 3 refuses at rest.
    #[test]
    fn a_poisoned_net_refuses_before_any_surgery() {
        let tol = Tol::witness();
        let mut body = declined_cube::<f64>(tol).body;
        let (first, second) = adjacent_pair(&body);
        body.set_face_surface(
            first,
            crate::euler::FaceSurface::New {
                surface: poisoned_net(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("a live face takes a surface");
        body.set_face_surface(
            second,
            crate::euler::FaceSurface::Shared {
                key: surface_of(&body, first),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("a live face takes a shared key");
        let named = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| k == first || k == second)
            .expect("the pair is live");
        let before = crate::fixtures::deep_snapshot(&body);
        assert_eq!(
            body.merge_coplanar_faces(tol),
            Err(MergeCoplanarError::PoisonedSurfaceDescription { face: named })
        );
        assert_eq!(crate::fixtures::deep_snapshot(&body), before);
    }

    /// [`crate::test_support_fixtures::declined_cube`] with its one shared key re-described as a
    /// cylinder: one curved same-key run over the whole cube.
    fn curved_same_key_cube(tol: Tol) -> Body<f64> {
        let mut body = declined_cube::<f64>(tol).body;
        describe_shared_key_curved(&mut body);
        body
    }

    /// [`curved_same_key_cube`] on a cone, a kind whose chart has a
    /// singular point.
    fn cone_same_key_cube(tol: Tol) -> Body<f64> {
        let mut body = curved_same_key_cube(tol);
        let key = body.faces().next().expect("a cube has faces").1.surface;
        let Surface::Cylinder { frame, .. } = unit_cylinder() else {
            unreachable!("the fixture is a cylinder")
        };
        body.surfaces[key] = crate::SurfaceSlot::plain(Surface::Cone(geom::Cone::at_apex(
            frame,
            geom::ConeSlope::fixture(0.5),
        )))
        .unwrap();
        body
    }

    /// [`curved_same_key_cube`] on a torus.
    fn torus_same_key_cube(tol: Tol) -> Body<f64> {
        let mut body = curved_same_key_cube(tol);
        let key = body.faces().next().expect("a cube has faces").1.surface;
        let Surface::Cylinder { frame, .. } = unit_cylinder() else {
            unreachable!("the fixture is a cylinder")
        };
        body.surfaces[key] = crate::SurfaceSlot::plain(Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(1.0, 0.3, tol),
        })
        .unwrap();
        body
    }

    /// **A cap on a torus keeps the edges that meet inside it**: the five
    /// faces of the cube beside a sixth meet round four vertices, and the
    /// outline they would glue into lies on that sixth face alone. The
    /// three round one corner glue, since an edge of the rest ends at each
    /// second vertex of their outline. On a cylinder both glue. *Breaks if*
    /// the hold-back goes, or holds more than such a cap.
    #[test]
    fn a_torus_cap_is_held_back_and_a_torus_corner_is_not() {
        let tol = Tol::witness();
        let held = |body: &Body<f64>, run: &[FaceKey]| {
            body.held_cap(run[0], &run[1..], &body.edge_order())
        };
        let (torus, cylinder) = (torus_same_key_cube(tol), curved_same_key_cube(tol));
        let faces: Vec<FaceKey> = torus.faces().map(|(k, _)| k).collect();
        for side in 0..faces.len() {
            let mut cap = faces.clone();
            let left_out = cap.remove(side);
            assert!(held(&torus, &cap).is_some(), "all but {left_out:?}");
            assert_eq!(held(&cylinder, &cap), None, "a cylinder's cap");
        }
        for (v, corner) in cube_corners(&torus) {
            assert_eq!(held(&torus, &corner), None, "the corner at {v:?}");
        }

        let (side, outcome) = merged_beside_a_pending_face(torus, tol);
        assert!(outcome.groups.is_empty(), "{:?}", outcome.groups);
        let [skipped] = &outcome.skipped[..] else {
            panic!("one recorded skip: {:?}", outcome.skipped)
        };
        assert!(
            matches!(skipped.reason, MergeCoplanarError::CapWithNoVertex { .. }),
            "{:?}",
            skipped.reason
        );
        assert_eq!(skipped.faces.len(), 5);
        assert_eq!(outcome.pending, vec![side]);
    }

    /// **A run staged with its class refuses where it would be held back
    /// for its cap or glued in parts**: five faces of the cube on a torus
    /// are a cap, and two faces of the cube on a cylinder are parts of
    /// their run where the edge between them was a wrap edge. The same two
    /// with no such edge pass. The runs are handed in, since no class that
    /// withholds an edge is on either carrier. *Breaks if* either reading
    /// is dropped from the stage.
    #[test]
    fn a_run_staged_with_its_class_refuses_what_takes_a_run_on_its_own() {
        let tol = Tol::witness();
        let torus = torus_same_key_cube(tol);
        let cap: Vec<FaceKey> = torus.faces().map(|(k, _)| k).take(5).collect();
        assert_eq!(
            torus.refuse_unless_whole(cap[0], &cap[1..], &torus.edge_order(), &BTreeSet::new()),
            Err(MergeCoplanarError::WithheldRunNotWhole { face: cap[0] })
        );

        let cylinder = curved_same_key_cube(tol);
        let (one, two) = adjacent_pair(&cylinder);
        let between = cylinder
            .adjacent_pairs()
            .find(|(_, p, m)| BTreeSet::from([p.face, m.face]) == BTreeSet::from([one, two]))
            .map(|(edge, ..)| edge)
            .expect("the pair is adjacent");
        let read =
            |parted| cylinder.refuse_unless_whole(one, &[two], &cylinder.edge_order(), &parted);
        assert_eq!(
            read(BTreeSet::from([between])),
            Err(MergeCoplanarError::WithheldRunNotWhole { face: one })
        );
        assert_eq!(read(BTreeSet::new()), Ok(()));
    }

    /// Each vertex of a cube with the three faces at it.
    fn cube_corners(body: &Body<f64>) -> Vec<(VertexKey, Vec<FaceKey>)> {
        let corners: Vec<_> = body
            .vertices()
            .map(|(v, _)| {
                let at: BTreeSet<FaceKey> = body
                    .half_edges()
                    .filter(|(_, he)| he.start == v)
                    .map(|(h, _)| body.face_of_half_edge(h).unwrap())
                    .collect();
                assert_eq!(at.len(), 3, "a cube's corner");
                (v, at.into_iter().collect())
            })
            .collect();
        assert_eq!(corners.len(), 8, "a cube has eight");
        corners
    }

    /// **A run whose faces meet round a vertex merges, but round an apex**:
    /// absorbing the three faces at a cube's corner leaves one shared edge
    /// dangling at the corner. It bounds nothing and goes with the corner,
    /// on a cylinder and on a cone, but where the corner is the cone's apex,
    /// which a face over it holds at a vertex. *Breaks if* a cone keeps a
    /// dangling edge that no apex needs, or loses the one that does.
    #[test]
    fn a_run_round_a_vertex_merges_but_round_an_apex() {
        let tol = Tol::witness();
        let (cylinder, cone) = (curved_same_key_cube(tol), cone_same_key_cube(tol));
        for (v, faces) in cube_corners(&cylinder) {
            let group = cylinder
                .clone()
                .merge_group(faces[0], &faces[1..], MergeKind::Curved, tol)
                .expect("the corner's run is a disc");
            assert_eq!(group.absorbed.len(), 2);
            assert_eq!(group.killed_edges.len(), 3);
            assert_eq!(group.killed_vertices, vec![v]);
            assert!(group.rings_made.is_empty());
        }
        let mut kept = Vec::new();
        for (v, faces) in cube_corners(&cone) {
            match cone
                .clone()
                .merge_group(faces[0], &faces[1..], MergeKind::Curved, tol)
            {
                Ok(group) => assert_eq!(group.killed_vertices, vec![v]),
                Err(MergeCoplanarError::PeriodClosure { .. }) => kept.push(v),
                Err(other) => panic!("{v:?}: {other:?}"),
            }
        }
        let [apex] = kept[..] else {
            panic!("the apex's run alone stays: {kept:?}")
        };
        let p = crate::readback::vertex_point(&cone, apex).unwrap();
        assert_eq!([p.x, p.y, p.z], [0.0; 3], "the cone's apex");
    }

    /// **The surgery re-checks the kind it is told — the truthful
    /// call.** A curved same-key cube told `Curved` refuses
    /// `PeriodClosure`: the absorption closes the cylinder's full
    /// period on the survivor.
    #[test]
    fn a_curved_run_told_its_own_kind_refuses_the_period_closure() {
        let tol = Tol::witness();
        let mut body = curved_same_key_cube(tol);
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        assert!(matches!(
            body.merge_group(faces[0], &faces[1..], MergeKind::Curved, tol),
            Err(MergeCoplanarError::PeriodClosure { .. })
        ));
    }

    /// **A run is absorbed across the first edge in arena order**, whichever
    /// of its faces survives.
    #[test]
    fn a_run_is_absorbed_across_its_first_edge() {
        let body = curved_same_key_cube(Tol::witness());
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let order = body.edge_order();
        for choice in 0_u32..1 << faces.len() {
            let run: Vec<FaceKey> = (0..faces.len())
                .filter(|i| choice >> i & 1 == 1)
                .map(|i| faces[i])
                .collect();
            for &rep in &run {
                let rest: Vec<FaceKey> = run.iter().copied().filter(|&f| f != rep).collect();
                let first = body.adjacent_pairs().find(|(_, plus, minus)| {
                    let across = |a, b| a == rep && rest.contains(&b);
                    across(plus.face, minus.face) || across(minus.face, plus.face)
                });
                assert_eq!(
                    body.absorption(rep, &rest, &Doubled::PeriodCut, &order)
                        .kills
                        .first(),
                    first.map(|(edge, ..)| edge).as_ref(),
                    "{rep:?} takes in the first of {rest:?} in arena order"
                );
            }
        }
    }

    /// **A run winds where the joints round one of its loops sum to a
    /// period**: the four faces round a cube, with every stored joint the
    /// identity, close in the chart. A period on one of the joints that a
    /// loop of the run passes, on its rim or across an edge inside it, is
    /// that loop's turn, and the run is left before any trial. With a joint
    /// missing the read does not know. *Breaks if* the walk leaves a joint
    /// out, or takes a turn for none.
    #[test]
    fn a_run_winds_where_its_joints_sum_to_a_period() {
        use crate::joint::{Deck, JointElement};
        let tol = Tol::witness();
        let mut body = curved_same_key_cube(tol);
        let halves: Vec<_> = body.half_edges().map(|(h, _)| h).collect();
        for &h in &halves {
            body.joints.insert(h, JointElement::IDENTITY);
        }
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let beside = |f: FaceKey, g: FaceKey| {
            body.adjacent_pairs()
                .any(|(_, p, m)| [p.face, m.face] == [f, g] || [p.face, m.face] == [g, f])
        };
        let (cap, floor) = (
            faces[0],
            *faces[1..]
                .iter()
                .find(|&&g| !beside(faces[0], g))
                .expect("a cube's faces have opposites"),
        );
        let round: Vec<FaceKey> = faces
            .into_iter()
            .filter(|&f| f != cap && f != floor)
            .collect();
        let (rep, rest) = (round[0], &round[1..]);
        let left = |body: &Body<f64>| {
            body.closes_its_period(rep, rest, &body.edge_order(), Band::linear(tol).unwrap())
        };
        assert_eq!(left(&body), None, "every loop closes in the chart");
        // chart-branch: maker — a row that states a turn on one joint, for the walk to find
        let turn = JointElement(Deck {
            u: 1,
            ..Deck::IDENTITY
        });
        for h in body.proven_face(rep).half_edges() {
            let mut turned = body.clone();
            turned.joints.insert(h, turn);
            let edge = left(&turned).expect("a loop goes round the period");
            assert!(
                turned.adjacent_pairs().any(|(e, p, m)| e == edge
                    && round.contains(&p.face)
                    && round.contains(&m.face)),
                "an edge inside the run"
            );
            turned.joints.remove(h);
            assert_eq!(left(&turned), None, "a joint that is not stored");
        }
    }

    /// **A face bounded by one closed edge alone leaves the refusal to the
    /// surgery**: a survivor whose outline is a closed edge, a disc across
    /// it, and a digon in its ring sharing two edges with it. The digon
    /// leaves an edge over, as a run closing its period does, but the kill
    /// across the outline would leave it a lone vertex, and that is what
    /// the surgery refuses on. *Breaks if* `closes_its_period` answers for
    /// such a run.
    #[test]
    fn a_disc_across_the_survivors_closed_outline_is_the_surgerys_to_refuse() {
        let tol = Tol::witness();
        let pillow = crate::fixtures::ngon_pillow(1, tol);
        let (mut body, survivor, disc) = (pillow.body, pillow.face_a, pillow.face_b);
        let at = |x: f64| geom_core::Point3::new(x, 0.0, 0.0);
        let rim = pillow.hes_a[0];
        let strut = body
            .mev_line(
                crate::euler::MevSite::Fan { he1: rim, he2: rim },
                at(2.0),
                tol,
            )
            .expect("a strut off the rim");
        let ring = body
            .kemr(strut.he_plus, strut.he_minus)
            .expect("its kill leaves a ring")
            .ring;
        let grown = body
            .mev_line(crate::euler::MevSite::Lone { r#loop: ring }, at(3.0), tol)
            .expect("an edge on the ring");
        let chords = crate::euler::MefSite::Chords {
            he1: grown.he_plus,
            he2: grown.he_minus,
        };
        let digon = body.mef_chord(chords, tol).expect("a digon").face;
        crate::fixtures::describe_pending_as(&mut body, &unit_cylinder());
        let rest = [disc, digon];
        assert_eq!(
            body.closes_its_period(
                survivor,
                &rest,
                &body.edge_order(),
                Band::linear(tol).unwrap()
            ),
            None
        );
        assert_eq!(
            body.merge_group(survivor, &rest, MergeKind::Curved, tol),
            Err(MergeCoplanarError::WholeOutline {
                edge: pillow.edges[0]
            })
        );
    }

    /// **Told "planar", the same cube is caught before any mutation.**
    /// Reds against a surgery that believes its caller: the curved
    /// cube then MERGES — five faces absorbed, seven rings minted —
    /// where the truthful call refuses, and nothing downstream of the
    /// surgery notices.
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "merge_group: the survivor's kind is the contract's")]
    fn a_curved_run_told_planar_is_caught_before_any_surgery() {
        let tol = Tol::witness();
        let mut body = curved_same_key_cube(tol);
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let _ = body.merge_group(faces[0], &faces[1..], MergeKind::Plane, tol);
    }

    /// **Told "curved", a planar nested group is caught the same
    /// way.** On this fixture the lie would change no outcome — the
    /// absorption runs first and refuses `SameFace` — and the re-check
    /// does not depend on that.
    #[test]
    #[cfg(debug_assertions)]
    #[should_panic(expected = "merge_group: the survivor's kind is the contract's")]
    fn a_planar_group_told_curved_is_caught_before_any_surgery() {
        let tol = Tol::witness();
        let (mut body, top, membrane) = cube_with_membrane(tol);
        describe_shared_key(&mut body);
        let _ = body.merge_group(membrane, &[top], MergeKind::Curved, tol);
    }

    /// `body` with its arena-last face put back on a pending face, that
    /// face, and what the merge makes of it.
    fn merged_beside_a_pending_face(
        mut body: Body<f64>,
        tol: Tol,
    ) -> (FaceKey, MergeCoplanarOutcome) {
        let side = body
            .faces()
            .map(|(k, _)| k)
            .last()
            .expect("a cube has faces");
        body.set_face_surface(
            side,
            crate::euler::FaceSurface::Pending {
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("a live face takes a surface");
        let outcome = body
            .merge_coplanar_faces(tol)
            .expect("a run beside a set-aside face is not refused for it");
        (side, outcome)
    }

    /// **A run glued beside a pending face leaves that face aside**: on the
    /// cylinder the five faces are a disc and merge, and every edge of
    /// their boundary lies on the pending face, which has no surface to
    /// describe it against.
    #[test]
    fn a_run_glues_beside_a_pending_face_and_leaves_it_aside() {
        let tol = Tol::witness();
        let (side, outcome) = merged_beside_a_pending_face(curved_same_key_cube(tol), tol);
        assert!(outcome.skipped.is_empty(), "{:?}", outcome.skipped);
        let [group] = &outcome.groups[..] else {
            panic!("one run: {:?}", outcome.groups)
        };
        assert_eq!(group.absorbed.len(), 4);
        assert_eq!(outcome.pending, vec![side]);
    }

    /// [`crate::test_support_fixtures::declined_cube`] with its arena-first face re-described as a real
    /// plane on its OWN key, the other five still on the shared
    /// pending face.
    fn cube_with_one_described_face(tol: Tol) -> (Body<f64>, FaceKey) {
        let mut body = declined_cube::<f64>(tol).body;
        let face = body.faces().next().expect("a cube has faces").0;
        body.set_face_surface(
            face,
            crate::euler::FaceSurface::New {
                surface: flat_plane(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("a live face takes a surface");
        (body, face)
    }

    /// The surface key of one face.
    fn surface_of(body: &Body<f64>, face: FaceKey) -> SurfaceKey {
        body.get_face(face).expect("live").surface
    }

    /// **A described face beside pending neighbours is left
    /// alone, and the neighbours are set aside.** Nothing joins the
    /// plane to the pending faces — a different key, no source, no
    /// declaration — so the door returns `Ok` with no group and no
    /// skip, names exactly the five pending faces in arena order, and
    /// leaves the body byte-identical. The mixed case's quiet side:
    /// nothing here claimed the two kinds were one surface.
    #[test]
    fn a_described_face_beside_pending_faces_is_untouched_and_they_are_named() {
        let tol = Tol::witness();
        let (mut body, plane) = cube_with_one_described_face(tol);
        let expected: Vec<FaceKey> = body
            .faces()
            .map(|(k, _)| k)
            .filter(|&k| k != plane)
            .collect();
        assert_eq!(expected.len(), 5);
        let before = crate::fixtures::deep_snapshot(&body);
        let outcome = body
            .merge_coplanar_faces(tol)
            .expect("a described face with nothing to glue is not a refusal");
        assert!(outcome.groups.is_empty(), "{:?}", outcome.groups);
        assert!(outcome.skipped.is_empty(), "{:?}", outcome.skipped);
        assert_eq!(outcome.pending, expected);
        assert_eq!(crate::fixtures::deep_snapshot(&body), before);
    }

    /// The two-face digon pillow — two vertices, two chord edges —
    /// with its split face on a real plane and its seed face left on
    /// the pending face, each on its own key: a pending cap.
    fn pillow_with_a_pending_cap(tol: Tol) -> (Body<f64>, FaceKey, FaceKey) {
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_brep::FaceSense::ALONG,
            )
            .expect("mvfs has no preconditions");
        let seg = body
            .mev_line(
                crate::euler::MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                geom_core::Point3::new(1.0, 0.0, 0.0),
                tol,
            )
            .expect("the first edge grows");
        let split = body
            .mef_chord(
                crate::euler::MefSite::Chords {
                    he1: seg.he_plus,
                    he2: seg.he_minus,
                },
                tol,
            )
            .expect("the chord closes a second face");
        body.set_face_surface(
            split.face,
            crate::euler::FaceSurface::New {
                surface: flat_plane(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("a live face takes a surface");
        (body, seed.face, split.face)
    }

    /// **The pillow with a pending cap**: the cap is named and the
    /// pillow is untouched — no rung joins a pending face to a described
    /// face.
    #[test]
    fn a_pillow_with_a_pending_cap_is_set_aside() {
        let tol = Tol::witness();
        let (mut body, cap, _) = pillow_with_a_pending_cap(tol);
        assert_eq!(validate_closed(&body), Ok(()));
        let before = crate::fixtures::deep_snapshot(&body);
        let outcome = body
            .merge_coplanar_faces(tol)
            .expect("an unjoined cap is not a refusal");
        assert!(outcome.groups.is_empty() && outcome.skipped.is_empty());
        assert_eq!(outcome.pending, vec![cap]);
        assert_eq!(crate::fixtures::deep_snapshot(&body), before);
    }

    /// **A pair the merge cannot compare refuses as the fact it is**: a
    /// face with no extent ends in the defect ending, on no margin (it
    /// read none).
    #[test]
    fn an_unread_pair_refuses_on_its_structural_arm() {
        use geom_brep::recourse::{Reading, defect_ending};
        let face = FaceKey::default();
        let unread = MergeCoplanarError::PairExtentUnread { face }.render(Reading::Build);
        assert!(
            unread.contains("extent cannot be read")
                && unread.ends_with(defect_ending(Reading::Build)),
            "the face with no extent, a kernel defect: {unread}"
        );
        assert!(!unread.contains("margin"), "no margin was read: {unread}");
    }

    /// **Two records continue on the face-pair door's aligned verdict
    /// alone.** Two adjacent faces of the declared planar cube, each its
    /// own record of one plane description, facing one way: they
    /// continue on the door's one-carrier verdict, read over both faces.
    /// The same pair with one sense turned is one carrier opposed, a
    /// slit, and does not continue.
    #[test]
    fn two_records_continue_on_the_doors_aligned_verdict_alone() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness tolerance forms a band");
        let (mut body, _) = declared_planar_cube(tol);
        let (_, hp, hm) = body
            .adjacent_pairs()
            .next()
            .expect("an edge between two faces");
        let faces = [hp.face, hm.face];
        let read = |body: &Body<f64>| {
            Body::pair_continues(
                &mut FaceBalls::of(body, band),
                faces,
                faces.map(|f| body.proven_face(f).record()),
            )
            .expect("the pair reads")
        };
        for f in faces {
            body.set_face_sense(f, geom_brep::FaceSense::ALONG)
                .expect("a live face");
        }
        let continued = read(&body).expect("one plane facing one way continues");
        let verdict = continued
            .verdict()
            .expect("two records continue on the door's verdict");
        assert!(verdict.aligned(), "the verdict is aligned");
        assert_eq!(
            verdict.read_over(),
            faces.map(|f| BTreeSet::from([f])).each_ref(),
            "the verdict is read over both faces"
        );
        body.set_face_sense(faces[1], geom_brep::FaceSense::AGAINST)
            .expect("a live face");
        assert!(read(&body).is_none(), "a slit does not continue");
    }

    /// **The merge names the face a pair's refusal is about, in either
    /// order.** Two faces of a brick whose surfaces are swapped for
    /// spheres, one with a centre that is not finite, so its extent does
    /// not read (`PairExtentUnread`). Tier 2 does not read it, so the
    /// brick passes the merge's gate; the rows read the two comparisons
    /// directly.
    #[test]
    fn the_merge_names_the_face_a_pair_refusal_is_about() {
        let tol = geom_core::Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let mut body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let keys: Vec<FaceKey> = body.faces().map(|(k, _)| k).take(2).collect();
        let (bad, good) = (keys[0], keys[1]);
        let mut set = |f: FaceKey, surface: Surface<f64>| {
            let key = body.faces[f].surface;
            *body.surface_mut(key).unwrap() = surface;
        };
        let sphere = |x: f64| Surface::Sphere {
            frame: geom::Frame::new(
                geom_core::Point3::new(x, 0.0, 0.0),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        set(bad, sphere(f64::NAN));
        set(good, sphere(0.0));
        for (f1, f2) in [(bad, good), (good, bad)] {
            assert_eq!(
                Body::pair_continues(
                    &mut FaceBalls::of(&body, band),
                    [f1, f2],
                    [f1, f2].map(|f| body.proven_face(f).record()),
                )
                .map(|continued| continued.is_some())
                .map_err(|u| u.merge_refusal()),
                Err(MergeCoplanarError::PairExtentUnread { face: bad }),
                "the carriers of ({f1:?}, {f2:?})"
            );
        }
    }

    /// The crate's one executable pin on this door's rendered
    /// refusals: `DESIGN.md`'s D4 ¶2(ii) names them as the in-repo
    /// precedent for message-level recourse, so the recourse sentence
    /// is asserted rather than left to a reader.
    #[test]
    fn the_refusals_render_their_recourse() {
        let rendered = |e: &MergeCoplanarError| e.render(geom_brep::recourse::Reading::Build);
        assert!(
            rendered(&MergeCoplanarError::ResultNotClosed { errors: Vec::new() })
                .contains("refused"),
            "the whole run's after-gate says the call is refused"
        );
        let group = rendered(&MergeCoplanarError::GroupNotClosed { errors: Vec::new() });
        assert!(
            group.contains("unmerged") && group.contains("run continues"),
            "a group's own gate says the run survives it: {group}"
        );
        let split = |other_kind| {
            rendered(&MergeCoplanarError::GroupKindSplit {
                face: FaceKey::default(),
                kind: MergeKind::Plane,
                other: FaceKey::default(),
                other_kind,
            })
        };
        let with_pending = split(MergeKind::Pending);
        assert!(
            with_pending.contains("(planar)")
                && with_pending.contains("(pending)")
                && with_pending.contains("re-check the shared surface key")
                && with_pending.contains("describes no locus"),
            "a split on a pending face names both kinds and the pending face's recourse: \
             {with_pending}"
        );
        let two_described = split(MergeKind::Curved);
        assert!(
            two_described.contains("(curved)")
                && two_described.contains("re-check the shared surface key")
                && !two_described.contains("describes no locus"),
            "a split between two described kinds carries no pending-face recourse: \
             {two_described}"
        );
        let poisoned = rendered(&MergeCoplanarError::PoisonedSurfaceDescription {
            face: FaceKey::default(),
        });
        assert!(
            poisoned.contains("not a finite number") && poisoned.contains("Body::set_face_surface"),
            "the poisoned refusal names its recourse: {poisoned}"
        );
    }

    /// **The pending cube forms no merge group.** Every face of
    /// `declined_cube` carries the `mvfs` seed's surface on one key, and
    /// the structural rung reads one key as one surface — but that
    /// surface describes no locus, so there is nothing to glue: the
    /// door returns `Ok` with no group and no skip, names the six
    /// faces as pending, and leaves the body byte-identical.
    ///
    /// Reds against reading the pending face as curved: the whole cube
    /// then groups as one curved run, the absorption kills five edges
    /// on the trial clone, the survivor's duplicates read as a period
    /// closure, and the door returns `Ok` with a `PeriodClosure` skip
    /// over six faces that were never a cosurface run.
    #[test]
    fn the_pending_cube_forms_no_group_and_its_faces_are_named() {
        let tol = Tol::witness();
        let mut body = declined_cube::<f64>(tol).body;
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let before = crate::fixtures::deep_snapshot(&body);
        let outcome = body
            .merge_coplanar_faces(tol)
            .expect("nothing to glue is not a refusal");
        assert!(outcome.groups.is_empty(), "{:?}", outcome.groups);
        assert!(
            outcome.skipped.is_empty(),
            "a pending run is not a curved run: {:?}",
            outcome.skipped
        );
        assert_eq!(outcome.pending, faces);
        assert_eq!(crate::fixtures::deep_snapshot(&body), before);
    }
}

/// **The winding arm's own rows** (`loop_winding`): the carriers the
/// functional answers about, decided directly rather than through the
/// merge that consumes them.
///
/// The fixtures are built through the euler doors as chord polygons and
/// then RETYPED onto their real carriers — the same two-step
/// `tier3_tests` uses — because the arm is about what a cycle's edges
/// carry, not about how the face was minted.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(crate) mod winding_arm_tests {
    use super::*;
    use crate::euler::{FaceSurface, MefSite, MevSite};
    use crate::loop_winding::RunClosing::{self, Straight};
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Point3, Vec3};

    /// The plane every fixture here lives on, and the outward normal
    /// every winding is asked about.
    fn plane() -> geom::Surface<f64> {
        geom::Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        }
    }

    /// A triangle `a → b → d` on the z = 0 plane, as ONE face's outer
    /// loop, with the `a → b` edge handed back so a row can retype it.
    /// The loop's stored order is `a → b → d`, so `a → b` is traversed
    /// by that edge's `he_plus`.
    pub(crate) struct Tri {
        pub(crate) body: Body<f64>,
        pub(crate) r#loop: LoopKey,
        surface: geom_brep::SurfaceKey,
        ab: crate::entity::EdgeKey,
    }

    pub(crate) fn tri(a: Point3<f64>, b: Point3<f64>, d: Point3<f64>, tol: Tol) -> Tri {
        let mut body = Body::<f64>::new();
        let (r#loop, surface, ab) = tri_into(&mut body, [a, b, d], tol);
        Tri {
            body,
            r#loop,
            surface,
            ab,
        }
    }

    /// [`tri`]'s triangle, added to `body` as a shell of its own:
    /// the `a → b → d` loop, its surface and the `a → b` edge.
    pub(crate) fn tri_into(
        body: &mut Body<f64>,
        [a, b, d]: [Point3<f64>; 3],
        tol: Tol,
    ) -> (LoopKey, geom_brep::SurfaceKey, crate::entity::EdgeKey) {
        let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
        let surface = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: plane(),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        let e_ab = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                b,
                tol,
            )
            .unwrap();
        let e_bd = body
            .mev_line(
                MevSite::Fan {
                    he1: e_ab.he_minus,
                    he2: e_ab.he_minus,
                },
                d,
                tol,
            )
            .unwrap();
        let new = body
            .mef_chord(
                MefSite::Chords {
                    he1: e_bd.he_minus,
                    he2: e_ab.he_plus,
                },
                tol,
            )
            .unwrap();
        body.set_face_surface(
            new.face,
            FaceSurface::New {
                surface: plane(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
        let r#loop = body.get_face(seed.face).unwrap().outer;
        let ab = body_edge(body, e_ab.he_plus);
        (r#loop, surface, ab)
    }

    fn body_edge(body: &Body<f64>, he: crate::HalfEdgeKey) -> crate::entity::EdgeKey {
        body.get_half_edge(he).unwrap().edge
    }

    fn band(tol: Tol) -> Band {
        Band::linear(tol).unwrap()
    }

    /// **The Line-only path, unchanged.** A chord triangle is decided
    /// by the chord Newell sum and nothing else: the arc correction
    /// block is structurally skipped for it, so every decision this
    /// site made before the conic arm existed it still makes, from the
    /// same arithmetic in the same order. This row is what a mutation
    /// inside that block must leave green.
    #[test]
    fn a_line_only_cycle_is_decided_by_the_chord_sum_alone() {
        let tol = Tol::witness();
        let t = tri(
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
            tol,
        );
        assert_eq!(
            t.body
                .planar_loop_winding(t.r#loop, Vec3::unit_z(), band(tol)),
            LoopWinding::Wound(Ok(NonzeroSign::Positive)),
            "the chord triangle winds positively about +z"
        );
        assert_eq!(
            t.body
                .planar_loop_winding(t.r#loop, -Vec3::unit_z(), band(tol)),
            LoopWinding::Wound(Ok(NonzeroSign::Negative)),
            "and negatively about the opposite normal"
        );
    }

    /// **The pure-arc pair**: a disc bounded by two semicircles, and
    /// the same boundary traversed the other way. Its CHORD Newell sum
    /// is exactly zero — the two vertices and the base point are
    /// collinear, so every cross product vanishes — which is the whole
    /// reason the bulge term exists: without it a two-semicircle 2-gon
    /// reads as no region at all. With it, one traversal is Positive
    /// about the outward normal and its counterpart Negative, which is
    /// exactly the outer-loop/ring statement the role pass reads.
    #[test]
    fn a_two_arc_cycle_winds_positively_and_its_counterpart_negatively() {
        let tol = Tol::witness();
        let (body, disc, anti) = two_semicircle_disc(tol);
        let outward = Vec3::unit_z();
        assert_eq!(
            body.planar_loop_winding(disc, outward, band(tol)),
            LoopWinding::Wound(Ok(NonzeroSign::Positive)),
            "the disc's own boundary encloses material about the outward normal"
        );
        assert_eq!(
            body.planar_loop_winding(anti, outward, band(tol)),
            LoopWinding::Wound(Ok(NonzeroSign::Negative)),
            "the same boundary reversed anti-encloses — a ring's signature"
        );
    }

    /// The unit disc on the z = 0 plane bounded by two semicircles
    /// meeting at `(±1, 0, 0)`: the disc face's own loop, which winds
    /// counterclockwise about `+z`, and the seed face's counterpart.
    fn two_semicircle_disc(tol: Tol) -> (Body<f64>, LoopKey, LoopKey) {
        let (a, b) = (Point3::new(1.0, 0.0, 0.0), Point3::new(-1.0, 0.0, 0.0));
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
        let surface = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: plane(),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        let arc = |axis: Vec3<f64>| EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart(surface),
            carrier: geom_brep::StatedCurve::new(geom::Curve3::circle(
                Point3::new(0.0, 0.0, 0.0),
                axis,
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )),
            param_start: 0.0,
            param_end: core::f64::consts::PI,
        };
        // Upper semicircle a → b, then the lower one, minted so that
        // BOTH run a → b under their own `he_plus` — the axis flip is
        // what turns the second one around, not a backwards parameter
        // range (the `he_plus` forward contract).
        let e1 = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                b,
                arc(Vec3::unit_z()),
                tol,
            )
            .unwrap();
        let e2 = body
            .mef(
                MefSite::Chords {
                    he1: e1.he_plus,
                    he2: e1.he_minus,
                },
                arc(-Vec3::unit_z()),
                FaceSurface::Inherit,
                tol,
            )
            .unwrap();
        let disc = body.get_face(e2.face).unwrap().outer;
        let anti = body.get_face(seed.face).unwrap().outer;
        (body, disc, anti)
    }

    /// **The mixed Line + Circle cycle**, and the reason the bulge is a
    /// CORRECTION rather than a case split: this triangle's chord
    /// polygon winds positively (`2A = 1`), and its `a → b` side is a
    /// quarter arc bulging INTO it, worth `−(π/2 − 1)`. The verdict is
    /// the sum — `+0.43` — and no arm of the code ever asks whether
    /// the cycle is "an arc cycle" or "a chord cycle".
    #[test]
    fn a_mixed_line_and_circle_cycle_decides_on_chord_plus_bulge() {
        let tol = Tol::witness();
        let mut t = tri(
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
            tol,
        );
        t.body
            .set_edge_curve(
                t.ab,
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::chart(t.surface),
                    carrier: geom_brep::StatedCurve::new(geom::Curve3::circle(
                        Point3::new(0.0, 0.0, 0.0),
                        -Vec3::unit_z(),
                        geom_core::Size::fixture(1.0),
                        Vec3::unit_x(),
                    )),
                    param_start: -core::f64::consts::FRAC_PI_2,
                    param_end: 0.0,
                },
                tol,
            )
            .unwrap();
        assert_eq!(
            t.body
                .planar_loop_winding(t.r#loop, Vec3::unit_z(), band(tol)),
            LoopWinding::Wound(Ok(NonzeroSign::Positive)),
            "chord 2A = 1 minus the bite the arc takes out of it"
        );
    }

    /// Twice the area and the length of `t`'s loop about `+z`, `a → b`
    /// retyped onto `carrier` over the quarter that ends at `b`.
    fn measured_on(t: &mut Tri, carrier: geom::Curve3<f64>, tol: Tol) -> (f64, f64) {
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart(t.surface),
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: -core::f64::consts::FRAC_PI_2,
            param_end: 0.0,
        };
        t.body.set_edge_curve(t.ab, spec, tol).unwrap();
        t.body
            .planar_loop_region(t.r#loop, Vec3::unit_z())
            .measure()
            .expect("a line and a conic have a closed form")
    }

    /// **A circle's edge enters by its own area and its own length**: the
    /// `a → b` side is a unit quarter arc, whose bulge bites `π/2 − 1` out
    /// of the chord triangle and whose length is `π/2`, not its chord's
    /// `√2`.
    #[test]
    fn a_circle_arc_is_metered_on_its_own_length() {
        let tol = Tol::witness();
        let (a, b, d) = (
            Point3::new(0.0, 1.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
        );
        let mut t = tri(a, b, d, tol);
        let circle = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            -Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let (area, length) = measured_on(&mut t, circle, tol);
        let quarter = core::f64::consts::FRAC_PI_2;
        let want = quarter + (d - b).norm() + (a - d).norm();
        assert!(
            (area - (2.0 - quarter)).abs() <= 1e-14,
            "chord 1 less the bite: {area}"
        );
        assert!((length - want).abs() <= 1e-14, "{length} against {want}");
    }

    /// **The Ellipse arm: its area's two semi-axes, and its own arc's
    /// length**: the bulge takes `sa·sb`, the affine area factor, and the
    /// length term is an upper bound within 4% of the arc's own, where
    /// the larger semi-axis times the span is 30% over this quarter's.
    #[test]
    fn an_ellipse_arc_is_metered_on_its_own_length_and_takes_both_semi_axes_for_area() {
        let tol = Tol::witness();
        const MAJOR: f64 = 1.0;
        const MINOR: f64 = 0.5;
        // `a` sits at the ellipse's own semi-minor tip, `b` at its
        // semi-major tip — the two points the arc below runs between.
        let (a, b, d) = (
            Point3::new(0.0, MINOR, 0.0),
            Point3::new(MAJOR, 0.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
        );
        let mut t = tri(a, b, d, tol);
        let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.0, 0.0, 0.0), -Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(MAJOR),
            geom_core::Size::fixture(MINOR),
        ));
        let (area, length) = measured_on(&mut t, ellipse, tol);
        // The bulge is `major·minor·(Δ − sin Δ)` about −ẑ.
        let want = MINOR - MAJOR * MINOR * (core::f64::consts::FRAC_PI_2 - 1.0);
        assert!((area - want).abs() <= 1e-14, "{area} against {want}");
        let sides = (d - b).norm() + (a - d).norm();
        // The quarter's length, as an inscribed polygon of 4096 chords.
        let at = |k: u32| {
            let t = core::f64::consts::FRAC_PI_2 * f64::from(k) / 4096.0;
            Point3::new(MAJOR * t.cos(), MINOR * t.sin(), 0.0)
        };
        let arc: f64 = (0..4096).map(|k| (at(k + 1) - at(k)).norm()).sum();
        assert!(
            (arc..1.04 * arc).contains(&(length - sides)),
            "the arc's length term {} against its length {arc}",
            length - sides
        );
    }

    /// Retypes [`tri`]'s `a → b` edge, for `a = (2,0)` and `b = (0,2)`,
    /// as the rational quadratic quarter circle between them.
    fn fit_a_nurbs_quarter(t: &mut Tri, tol: Tol) {
        // The rational quadratic quarter circle `a → b`, described as
        // the plane chart's own image of itself: the chart is
        // `origin + u·x̂ + v·ŷ` here, so the 2-D control net is the
        // 3-D one with `z` dropped.
        let knots = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
        };
        let weights = || vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0];
        t.body
            .set_edge_curve(
                t.ab,
                EdgeCurveSpec {
                    description: EdgeDescriptionSpec::chart_image(
                        t.surface,
                        geom_brep::pcurve_cache::Pcurve::General(std::sync::Arc::new(
                            geom::NurbsCurve2::new(
                                knots(),
                                vec![
                                    geom_core::Point2::new(2.0, 0.0),
                                    geom_core::Point2::new(2.0, 2.0),
                                    geom_core::Point2::new(0.0, 2.0),
                                ],
                                weights(),
                            )
                            .unwrap(),
                        )),
                    ),
                    carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(
                        geom::NurbsCurve3::new(
                            knots(),
                            vec![
                                Point3::new(2.0, 0.0, 0.0),
                                Point3::new(2.0, 2.0, 0.0),
                                Point3::new(0.0, 2.0, 0.0),
                            ],
                            weights(),
                        )
                        .unwrap(),
                    ))),
                    param_start: 0.0,
                    param_end: 1.0,
                },
                tol,
            )
            .unwrap();
    }

    /// Two triangles on `z = 0`, each a shell of its own with one side a
    /// span of one cubic, which crosses itself at about `0.067` and `0.933`:
    /// the body, the two sides, and the face each triangle's loop bounds.
    pub(crate) fn two_sides_on_a_looped_cubic(
        spans: [(f64, f64); 2],
        tol: Tol,
    ) -> (Body<f64>, [crate::entity::EdgeKey; 2], [FaceKey; 2]) {
        let knots = || {
            let ends = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
            geom_core::spline::KnotVector::clamped(ends, 3).unwrap()
        };
        let control = [[0.0, 0.0], [3.0, 2.0], [-2.0, 2.0], [1.0, 0.0]];
        let net = control.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec();
        let cubic = geom::Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots(), net, vec![1.0; 4]).unwrap(),
        ));
        let net = control.map(|[x, y]| geom_core::Point2::new(x, y)).to_vec();
        let image =
            std::sync::Arc::new(geom::NurbsCurve2::new(knots(), net, vec![1.0; 4]).unwrap());
        let mut body = Body::<f64>::new();
        let made = spans.map(|(t0, t1)| {
            let (a, b) = (cubic.eval(t0), cubic.eval(t1));
            let apex = Point3::new(0.5, -2.0, 0.0);
            let (l, surface, side) = tri_into(&mut body, [a, b, apex], tol);
            let image = geom_brep::pcurve_cache::Pcurve::General(image.clone());
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::chart_image(surface, image),
                carrier: geom_brep::StatedCurve::new(cubic.clone()),
                param_start: t0,
                param_end: t1,
            };
            body.set_edge_curve(side, spec, tol).unwrap();
            (side, body.get_loop(l).unwrap().face)
        });
        (body, made.map(|m| m.0), made.map(|m| m.1))
    }

    /// Two shells on `z = 0`: the crescent `(2,0) → (0,2) → (1.2,1.2)`
    /// with its first edge the rational quarter circle
    /// ([`fit_a_nurbs_quarter`]), and a triangle of lines beside it. The
    /// crescent's third corner lies between the arc and its chord, so its
    /// chord triangle is clockwise about `+z` and the loop is
    /// counter-clockwise by the arc's bulge alone; the triangle is
    /// counter-clockwise. The body, the crescent's loop and the
    /// triangle's.
    pub(crate) fn spline_crescent(tol: Tol) -> (Body<f64>, LoopKey, LoopKey) {
        let mut t = tri(
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(0.0, 2.0, 0.0),
            Point3::new(1.2, 1.2, 0.0),
            tol,
        );
        let lines = [(5.0, 0.0), (6.0, 0.0), (5.0, 1.0)].map(|(x, y)| Point3::new(x, y, 0.0));
        let (reference, _, _) = tri_into(&mut t.body, lines, tol);
        fit_a_nurbs_quarter(&mut t, tol);
        (t.body, t.r#loop, reference)
    }

    /// **A cycle carrying a spline edge winds by its own area, and every
    /// reader of the sum says so.** The triangle `a → b → d` with `a → b`
    /// retyped as the rational quarter circle of radius 2 encloses the
    /// triangle's 4 and the circular segment's `π − 2`. The chord
    /// triangle winds positively too, so the area is what tells them
    /// apart.
    ///
    /// The readers: the merge's assigner keeps the loop as the outline;
    /// the join's ring lane winds the run `a → b → d` closed straight;
    /// and tier 3's check 6 passes the front face and refuses the back
    /// one, whose stored sense has its loop clockwise about its outward
    /// normal. The splitter's `loop_sense` and the chord joiner's
    /// `holds_outer` read [`spline_crescent`] in rows beside them.
    #[test]
    fn a_spline_carrying_cycle_winds_alike_for_every_reader() {
        let tol = Tol::witness();
        let b = band(tol);
        let n = Vec3::unit_z();
        let mut t = tri(
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(0.0, 2.0, 0.0),
            Point3::new(-1.0, -1.0, 0.0),
            tol,
        );
        let ccw = LoopWinding::Wound(Ok(NonzeroSign::Positive));
        assert_eq!(t.body.planar_loop_winding(t.r#loop, n, b), ccw);
        let he_ab = t.body.get_edge(t.ab).unwrap().he_plus;
        let run = (he_ab, t.body.get_half_edge(he_ab).unwrap().next);
        fit_a_nurbs_quarter(&mut t, tol);
        assert_eq!(
            t.body.planar_loop_winding(t.r#loop, n, b),
            ccw,
            "the assigner's reading"
        );
        let (area, _) = t
            .body
            .planar_loop_region(t.r#loop, n)
            .enclosure(16)
            .expect("a rational edge is read by its enclosure, at the interval scalar");
        let twice = 2.0 * (4.0 + core::f64::consts::PI - 2.0);
        assert!(
            area.lo() <= twice && twice <= area.hi() && area.hi() - area.lo() < 1e-3,
            "{area:?} against {twice}"
        );

        let face = t.body.get_loop(t.r#loop).unwrap().face;
        assert_eq!(
            t.body.merged_outline_ring(face, tol),
            Ok(None),
            "the merge keeps the loop as the outline"
        );
        assert_eq!(
            t.body.planar_run_winding(run, Straight, n, b),
            Ok(ccw),
            "the join's ring lane winds a run holding the spline"
        );
        let back = t.body.faces().map(|(k, _)| k).find(|&k| k != face).unwrap();
        let inverted: Vec<_> = crate::validate::validate_geometric(&t.body, tol)
            .err()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|e| match e {
                crate::ValidationError::LoopRoleInverted { face, .. } => Some(face),
                _ => None,
            })
            .collect();
        assert_eq!(
            inverted,
            vec![back],
            "check 6 reads both faces and refuses the one wound against its sense"
        );
    }

    /// **Check 6 reads a loop 2.5 ε thin**: of the two faces a triangle
    /// bounds, back to back, the one that it turns the right way about
    /// passes, and the other is refused as inverted. Red where a thin loop
    /// is passed unread, and where a sound one is refused.
    #[test]
    fn check_6_reads_a_thin_loop_both_ways_round() {
        let tol = Tol::witness();
        let t = tri(
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(1.0, 2.5 * band(tol).zero(), 0.0),
            tol,
        );
        let sound = t.body.get_loop(t.r#loop).unwrap().face;
        let over = t.body.faces().map(|(k, _)| k).find(|&k| k != sound);
        let inverted: Vec<_> = crate::validate::validate_geometric(&t.body, tol)
            .expect_err("one face is turned over")
            .into_iter()
            .filter_map(|e| match e {
                crate::ValidationError::LoopRoleInverted { face, .. } => Some(face),
                _ => None,
            })
            .collect();
        assert_eq!(inverted, Vec::from_iter(over));
    }

    /// **The one loop that turns as an outline is the outline, whatever a
    /// thinner ring reads**: a triangle with a triangular hole `h` ε high,
    /// whose turn a movement could reverse. Beside an outline that turns
    /// the other way the same hole may be the outline, so it refuses.
    #[test]
    fn an_unread_ring_refuses_only_where_no_loop_is_the_outline() {
        let tol = Tol::witness();
        let eps = band(tol).zero();
        for h in [0.5, 0.9, 1.5] {
            for ccw in [true, false] {
                let mut corners = [
                    Point3::new(0.0, 0.0, 0.0),
                    Point3::new(4.0, 0.0, 0.0),
                    Point3::new(0.0, 4.0, 0.0),
                ];
                if !ccw {
                    corners.swap(1, 2);
                }
                let mut body = Body::<f64>::new();
                let (outer, _, _) = tri_into(&mut body, corners, tol);
                let rim = [
                    Point3::new(0.5, 1.0, 0.0),
                    Point3::new(1.0, 1.0 + h * eps, 0.0),
                    Point3::new(1.5, 1.0, 0.0),
                ];
                let (ring, _, _) = tri_into(&mut body, rim, tol);
                let face = body.get_loop(outer).unwrap().face;
                body.faces.get_mut(face).unwrap().rings = vec![ring];
                let read = body.merged_outline_ring(face, tol);
                if ccw {
                    assert!(matches!(read, Ok(None)), "{h}: {read:?}");
                } else {
                    let unread = matches!(
                        read,
                        Err(MergeCoplanarError::Escalated {
                            decision: MergeDecision::LoopTurn(_),
                            ..
                        })
                    );
                    assert!(unread, "{h}: {read:?}");
                }
            }
        }
    }

    /// The refusal-shape guard every outline ending passes: one
    /// recourse, no stage prefix, no subjectless escalation, and no
    /// offer of a declaration the merge cannot take.
    fn assert_one_story(text: &str) {
        assert_eq!(test_utils::refusal::recourse_markers(text), 1, "{text}");
        assert!(
            test_utils::refusal::subjectless_escalations(text).is_empty()
                && test_utils::refusal::stage_prefixes(text, &[]).is_empty()
                && !text.contains("declare"),
            "{text}"
        );
    }

    /// **A loop whose turn is not read refuses naming its two edges**,
    /// with the tolerance their distance gives, and is the one escalation
    /// on the frame's log.
    ///
    /// The fixture: one triangle `(0,0) → (2,0) → (1,h)`, the merged
    /// face's only loop, with `h` within ε. Its middles stand `h/2` or
    /// less off its other edges, so a tolerance `K` times smaller than
    /// that tells them apart, which is what the ending offers.
    #[test]
    fn an_unread_turn_that_leaves_no_outline_names_its_two_edges() {
        let tol = Tol::witness();
        let band = band(tol);
        for h in [0.25, 0.5, 1.0].map(|f| f * band.zero()) {
            let t = tri(
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(2.0, 0.0, 0.0),
                Point3::new(1.0, h, 0.0),
                tol,
            );
            let face = t.body.get_loop(t.r#loop).unwrap().face;
            let bracket = geom_core::k_stats::Bracket::open();
            let err = t
                .body
                .merged_outline_ring(face, tol)
                .expect_err("a face whose one loop is not read has no outline");
            let log = bracket.finish();
            let MergeCoplanarError::Escalated {
                decision: MergeDecision::LoopTurn(crate::LoopTurnWhy::Together([one, other])),
                diag,
            } = &err
            else {
                panic!("h {h:e}: the turn refuses: {err:?}");
            };
            assert_ne!(one, other, "h {h:e}: two edges");
            assert_eq!(
                diag.margin.rejected_sign(),
                Some(geom_core::Sign::Zero),
                "h {h:e}: the two edges are decided within ε"
            );
            assert_eq!(
                log.escalations.iter().map(|e| e.source).collect::<Vec<_>>(),
                vec![*diag],
                "h {h:e}: the refusal is the one escalation on the log"
            );
            let text = err.render(geom_brep::recourse::Reading::Build);
            assert_one_story(&text);
            assert!(
                text.starts_with(
                    "which way a loop of a face turns where two of its edges come near each \
                     other is undecided: margin "
                ) && text.contains("lies within the zero band")
                    && text.contains(crate::loop_winding::turn::TURN_GAP.lever),
                "{text}"
            );
            let gap = h / (1.0 + h * h).sqrt();
            let Some(want) = band.offer_deciding(gap) else {
                assert!(
                    !text.contains("tighten"),
                    "no offer quotes a tolerance at or below EPS_MIN: {text}"
                );
                continue;
            };
            let offered: f64 = text
                .split_once("tighten the tolerance below ")
                .and_then(|(_, tail)| tail.strip_suffix(" m"))
                .and_then(|v| v.parse().ok())
                .unwrap_or_else(|| panic!("a valued tolerance offer ends the text: {text}"));
            assert!(
                (0.4 * want..=want).contains(&offered),
                "the offer is the two edges' distance over K: offered {offered:e}, \
                 want {want:e}: {text}"
            );
        }
    }

    /// **Several positive windings end in their own story**: two
    /// counterclockwise triangles as one merged face's outline and
    /// ring. Each bounds a region of its own, so the merge would make
    /// one face of two separate regions; the refusal names both loops
    /// and the move that makes the union one region.
    #[test]
    fn several_positive_windings_name_their_loops_and_the_move() {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let (first, _, _) = tri_into(
            &mut body,
            [
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            tol,
        );
        let (second, _, _) = tri_into(
            &mut body,
            [
                Point3::new(3.0, 0.0, 0.0),
                Point3::new(4.0, 0.0, 0.0),
                Point3::new(3.0, 1.0, 0.0),
            ],
            tol,
        );
        let face = body.get_loop(first).unwrap().face;
        body.faces.get_mut(face).unwrap().rings = vec![second];
        let text = body
            .merged_outline_ring(face, tol)
            .expect_err("two outlines are not one face's")
            .render(geom_brep::recourse::Reading::Build);
        assert_one_story(&text);
        assert!(
            text.contains(&format!("{first}"))
                && text.contains(&format!("{second}"))
                && text.contains(
                    "Recourse: reshape the merged faces so their union is one connected region"
                ),
            "{text}"
        );
    }

    /// **Every loop negative ends in the orientation story**: the
    /// triangle's second face, whose one loop winds clockwise about
    /// its outward normal, taken as a merged face. Nothing about the
    /// margin is band-decided, so no tolerance is offered.
    #[test]
    fn every_loop_negative_names_the_face_and_offers_no_tolerance() {
        let tol = Tol::witness();
        let t = tri(
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            tol,
        );
        let face = t
            .body
            .faces()
            .find(|(_, f)| f.outer != t.r#loop)
            .map(|(k, _)| k)
            .expect("the triangle's second face");
        let err = t
            .body
            .merged_outline_ring(face, tol)
            .expect_err("a face of holes has no outline");
        let text = err.render(geom_brep::recourse::Reading::Build);
        assert_one_story(&text);
        assert!(!text.contains("tighten"), "{text}");
        assert_eq!(
            err,
            MergeCoplanarError::MergedFaceRoleAmbiguous {
                face,
                verdict: OutlineVerdict::AllNegative,
            }
        );
    }

    /// The triangle `(0,0) → (2,0) → (1,h)`, `h` the band's zero
    /// threshold, shifted by `dx` and added to `body`: a movement of its
    /// apex turns it over.
    fn thin_into(body: &mut Body<f64>, dx: f64, tol: Tol) -> LoopKey {
        let h = band(tol).zero();
        tri_into(
            body,
            [
                Point3::new(dx, 0.0, 0.0),
                Point3::new(dx + 2.0, 0.0, 0.0),
                Point3::new(dx + 1.0, h, 0.0),
            ],
            tol,
        )
        .0
    }

    /// Whether `err` is an unread turn's refusal.
    fn is_unread(err: &MergeCoplanarError) -> bool {
        matches!(
            err,
            MergeCoplanarError::Escalated {
                decision: MergeDecision::LoopTurn(_),
                diag,
            } if diag.margin.kind() == geom_core::MarginKind::Value
        ) && err
            .render(geom_brep::recourse::Reading::Build)
            .contains("lies within the zero band")
    }

    /// **An empty loop bounds no area, so it is not positive and names
    /// nothing**: beside an outline whose turn is not read that
    /// one refuses, and beside a clockwise outline every loop reads as a
    /// hole. An empty loop is not a carrier the kernel does not wind.
    /// (The first row is adopted from the review's `probe_winding.rs`.)
    #[test]
    fn an_empty_ring_is_not_positive_and_names_nothing() {
        let tol = Tol::witness();
        // An unread outline beside an empty ring.
        let mut body = Body::<f64>::new();
        let thin = thin_into(&mut body, 0.0, tol);
        let lone = body
            .mvfs(Point3::new(5.0, 5.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap()
            .r#loop;
        let face = body.get_loop(thin).unwrap().face;
        body.faces.get_mut(face).unwrap().rings = vec![lone];
        let err = body
            .merged_outline_ring(face, tol)
            .expect_err("an unread outline is no outline");
        assert!(
            is_unread(&err),
            "unread beside empty: {err:?}: {err_at}",
            err_at = err.render(geom_brep::recourse::Reading::Build)
        );
        // A clockwise outline beside an empty ring.
        let t = tri(
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
            tol,
        );
        let mut body = t.body;
        let face = body
            .faces()
            .find(|(_, f)| f.outer != t.r#loop)
            .map(|(k, _)| k)
            .expect("the triangle's second face");
        let lone = body
            .mvfs(Point3::new(5.0, 5.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap()
            .r#loop;
        body.faces.get_mut(face).unwrap().rings = vec![lone];
        let err = body
            .merged_outline_ring(face, tol)
            .expect_err("a face of holes has no outline");
        assert_one_story(&err.render(geom_brep::recourse::Reading::Build));
        assert_eq!(
            err,
            MergeCoplanarError::MergedFaceRoleAmbiguous {
                face,
                verdict: OutlineVerdict::AllNegative,
            },
            "clockwise beside empty"
        );
    }

    /// **A torn winding walk panics naming what it could not read**:
    /// each row tears the triangle's loop one way and reads the winding
    /// through the door's vocabulary. A stale `next` names the half-edge
    /// the walk breaks at, and any other stale link the record it points
    /// at; a link that resolves but never returns names the loop's first
    /// half-edge; a half-edge its own edge does not claim panics rather than
    /// being read as the minus half. The first row is the control.
    #[test]
    fn a_torn_winding_walk_panics_naming_what_it_could_not_read() {
        use crate::entity::GeomRef;
        type Tear = fn(&mut Body<f64>, crate::HalfEdgeKey) -> Option<String>;
        let rows: [(&str, Tear); 8] = [
            ("nothing", |_, _| None),
            ("a next link", |b, first| {
                let next = b.get_half_edge(first).unwrap().next;
                b.half_edges.remove(next);
                Some(format!("breaks at {first:?}"))
            }),
            ("the loop's closure", |b, first| {
                let second = b.get_half_edge(first).unwrap().next;
                b.half_edges.get_mut(second).unwrap().next = second;
                Some(format!("the loop walk from {first:?} does not close"))
            }),
            ("an edge", |b, first| {
                let edge = b.get_half_edge(first).unwrap().edge;
                b.edges.remove(edge);
                Some(format!(
                    "{}'s edge names {}, which does not resolve",
                    EntityId::HalfEdge(first),
                    EntityId::Edge(edge)
                ))
            }),
            ("the edge's claim", |b, first| {
                let own = b.get_half_edge(first).unwrap().edge;
                let other = b.edges().map(|(k, _)| k).find(|&k| k != own).unwrap();
                b.half_edges.get_mut(first).unwrap().edge = other;
                Some(format!(
                    "{}'s edge {} does not claim it in either slot",
                    EntityId::HalfEdge(first),
                    EntityId::Edge(other)
                ))
            }),
            ("a curve", |b, first| {
                let edge = b.get_half_edge(first).unwrap().edge;
                let curve = b.get_edge(edge).unwrap().curve;
                b.curves.remove(curve);
                Some(format!(
                    "{}'s curve names {}, which does not resolve",
                    EntityId::Edge(edge),
                    GeomRef::Curve(curve)
                ))
            }),
            ("a vertex", |b, first| {
                let v = b.get_half_edge(first).unwrap().start;
                b.vertices.remove(v);
                Some(format!(
                    "{}'s start names {}, which does not resolve",
                    EntityId::HalfEdge(first),
                    EntityId::Vertex(v)
                ))
            }),
            ("a point", |b, first| {
                let v = b.get_half_edge(first).unwrap().start;
                let p = b.get_vertex(v).unwrap().point;
                b.points.remove(p);
                Some(format!(
                    "{}'s point names {}, which does not resolve",
                    EntityId::Vertex(v),
                    GeomRef::Point(p)
                ))
            }),
        ];
        let tol = Tol::witness();
        for (what, tear) in rows {
            let mut t = tri(
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                tol,
            );
            let crate::entity::LoopBoundary::Cycle { first } =
                t.body.get_loop(t.r#loop).unwrap().boundary
            else {
                panic!("the triangle's loop is a cycle")
            };
            let want = tear(&mut t.body, first);
            let mut got = None;
            let panicked = crate::surgery::tests::caught(std::panic::AssertUnwindSafe(|| {
                got = Some(
                    t.body
                        .planar_loop_winding(t.r#loop, Vec3::unit_z(), band(tol)),
                );
            }));
            match (want, panicked) {
                (None, None) => assert_eq!(
                    got,
                    Some(LoopWinding::Wound(Ok(NonzeroSign::Positive))),
                    "tearing {what}"
                ),
                (Some(want), Some(message)) => {
                    assert!(message.contains(&want), "tearing {what}: {message}");
                }
                (want, panicked) => {
                    panic!("tearing {what}: wanted a panic {want:?}, got {panicked:?} / {got:?}")
                }
            }
        }
    }

    /// **A run is the loop's sum with its closing chord added**, and
    /// nothing else (`crate::loop_winding`, the boolean join's ring
    /// lane): the open run `a → b → d` closed by the chord `d → a` is
    /// the triangle, with the loop's area and length bit for bit;
    /// a null-edge strut on the run is left out, on the loop and the
    /// run alike; and the run reads the loop's claim,
    /// so a half its edge does not claim is refused rather than read as
    /// a minus half.
    #[test]
    fn a_run_is_the_loop_sum_with_its_closing_chord() {
        let tol = Tol::witness();
        let b = band(tol);
        let n = Vec3::unit_z();
        let fresh = || {
            tri(
                Point3::new(2.0, 0.0, 0.0),
                Point3::new(0.0, 2.0, 0.0),
                Point3::new(-1.0, -1.0, 0.0),
                tol,
            )
        };
        // The run from `a → b` to `b → d`: the loop's first two halves.
        let run_of = |t: &Tri| {
            let he_ab = t.body.get_edge(t.ab).unwrap().he_plus;
            (he_ab, t.body.get_half_edge(he_ab).unwrap().next)
        };
        let loop_margin = |t: &Tri| t.body.planar_loop_region(t.r#loop, n).measure();
        let run_margin = |t: &Tri, run| t.body.planar_run_measure(run, Straight, n);

        let t = fresh();
        let whole = loop_margin(&t);
        for wound in [
            Ok(t.body.planar_loop_winding(t.r#loop, n, b)),
            t.body.planar_run_winding(run_of(&t), Straight, n, b),
        ] {
            assert_eq!(
                wound,
                Ok(LoopWinding::Wound(Ok(NonzeroSign::Positive))),
                "a → b → d is counterclockwise"
            );
        }
        assert_eq!(run_margin(&t, run_of(&t)), whole, "the run is the loop");

        let mut t = fresh();
        let (h1, _) = run_of(&t);
        t.body
            .mev_null(
                MevSite::Fan { he1: h1, he2: h1 },
                crate::null::NewVertexSide::Above,
            )
            .unwrap();
        assert_eq!(
            loop_margin(&t),
            whole,
            "a strut on the loop is wound as nothing"
        );
        let first = t.body.get_half_edge(h1).unwrap().prev;
        let first = t.body.get_half_edge(first).unwrap().prev;
        assert_eq!(
            run_margin(&t, (first, t.body.get_half_edge(h1).unwrap().next)),
            whole,
            "a run opening on the strut is the same region"
        );

        let mut t = fresh();
        let (h1, h2) = run_of(&t);
        let own = t.body.get_half_edge(h2).unwrap().edge;
        let other = t.body.edges().map(|(k, _)| k).find(|&k| k != own).unwrap();
        t.body.half_edges.get_mut(h2).unwrap().edge = other;
        let message = crate::surgery::tests::panic_message(std::panic::AssertUnwindSafe(|| {
            let _ = t.body.planar_run_winding((h1, h2), Straight, n, b);
        }));
        assert!(
            message.contains(&format!(
                "{}'s edge {} does not claim it in either slot",
                EntityId::HalfEdge(h2),
                EntityId::Edge(other)
            )),
            "a half its edge does not claim is not read as a minus half: {message}"
        );
    }

    /// **A run's conic bulge is read, closing curve and all**: one
    /// semicircle of [`two_semicircle_disc`] closed by its diameter is
    /// a half-disc whose chord Newell sum is exactly zero, so only the
    /// run's bulge can decide it, and it winds counterclockwise like the
    /// disc; the run over both semicircles closes on a zero-length chord
    /// and is the disc's own loop, measure for measure. A closing CURVE is
    /// one more edge: a semicircle closed by the other semicircle is the
    /// disc, measure for measure, and closed by itself run back it encloses
    /// nothing — which a closing read as its straight chord would call
    /// the half-disc.
    #[test]
    fn a_run_on_arcs_is_decided_by_its_bulge() {
        let tol = Tol::witness();
        let b = band(tol);
        let n = Vec3::unit_z();
        let (body, disc, _) = two_semicircle_disc(tol);
        let crate::entity::LoopBoundary::Cycle { first } = body.get_loop(disc).unwrap().boundary
        else {
            panic!("the disc's loop is a cycle");
        };
        let second = body.get_half_edge(first).unwrap().next;
        let ccw = LoopWinding::Wound(Ok(NonzeroSign::Positive));
        let run = |h1, h2| {
            (
                body.planar_run_winding((h1, h2), Straight, n, b),
                body.planar_run_measure((h1, h2), Straight, n),
            )
        };
        for half in [first, second] {
            assert_eq!(
                run(half, half).0,
                Ok(ccw),
                "a semicircle closed by its diameter is a counterclockwise half-disc"
            );
        }
        let whole = (Ok(ccw), body.planar_loop_region(disc, n).measure());
        assert_eq!(body.planar_loop_winding(disc, n, b), ccw, "the disc");
        assert_eq!(run(first, second), whole, "the whole run is the disc");
        // The one-half run `opens` closed by a chord curve, as the ring
        // lane reads it: a [`SegmentCurve`] between `opens` and the other
        // half, standing for the match's, whose spec is the edge under
        // `he`, computed running the way that edge's plus half runs;
        // `with_traversal` says whether the closing (from the run's end
        // back to its start) runs the way `he` does. Both edges' plus
        // halves run a → b, so the closing of `first` (b → a's half, its
        // edge's minus) is the curve as computed, and the closing of
        // `second` is the curve run back.
        let closed = |opens: crate::HalfEdgeKey, he: crate::HalfEdgeKey, with_traversal: bool| {
            let other = if opens == first { second } else { first };
            let edge = body.get_edge(body.get_half_edge(he).unwrap().edge).unwrap();
            let curve = body
                .get_curve_geom(edge.curve)
                .unwrap()
                .certified()
                .unwrap();
            let (t0, t1) = curve.params();
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(
                        body.get_face(body.get_loop(disc).unwrap().face)
                            .unwrap()
                            .surface,
                        body.get_face(body.get_loop(disc).unwrap().face)
                            .unwrap()
                            .surface,
                    ),
                    selector: geom_brep::CurveSelector::Witness(curve.carrier().mid_point(t0, t1)),
                },
                carrier: curve.stored_carrier().clone(),
                param_start: t0,
                param_end: t1,
            };
            let forward = with_traversal == edge.claim(he).unwrap().plus;
            let halves = if forward {
                (other, opens)
            } else {
                (opens, other)
            };
            let segment = crate::chord_join::SegmentCurve::of(halves, Some(spec));
            let face = body.get_loop(disc).unwrap().face;
            let closing = segment.run_closing(opens, face).unwrap();
            let closing = RunClosing::of(closing.as_ref());
            (
                body.planar_run_winding((opens, opens), closing, n, b),
                body.planar_run_measure((opens, opens), closing, n),
            )
        };
        for (opens, other) in [(first, second), (second, first)] {
            assert_eq!(
                closed(opens, other, true),
                whole,
                "a semicircle closed by the other one is the disc"
            );
            let back = closed(opens, opens, false).0;
            assert!(
                matches!(
                    &back,
                    Ok(LoopWinding::Wound(Err(unread))) if unread.why != crate::LoopTurnWhy::Crosses
                ),
                "a semicircle closed by itself run back turns no way: {back:?}"
            );
        }
    }

    /// **The ring lane's own shape**: a run that opens AND closes on a
    /// null half, as every ring-lane run does (the match's two halves
    /// are null). Struts at `a` and `d` of the triangle; the run from
    /// the strut half entering `a` through `a → b → d` to the strut half
    /// leaving `d` ends at that null half's far vertex — a copy of `d` —
    /// and its closing chord `d → a` makes it the triangle, measure for
    /// measure.
    #[test]
    fn a_run_between_two_null_halves_is_the_region_they_bracket() {
        let tol = Tol::witness();
        let b = band(tol);
        let n = Vec3::unit_z();
        let mut t = tri(
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(0.0, 2.0, 0.0),
            Point3::new(-1.0, -1.0, 0.0),
            tol,
        );
        let whole = t.body.planar_loop_region(t.r#loop, n).measure();
        let he_ab = t.body.get_edge(t.ab).unwrap().he_plus;
        let he_bd = t.body.get_half_edge(he_ab).unwrap().next;
        let he_da = t.body.get_half_edge(he_bd).unwrap().next;
        for at in [he_ab, he_da] {
            t.body
                .mev_null(
                    MevSite::Fan { he1: at, he2: at },
                    crate::null::NewVertexSide::Above,
                )
                .unwrap();
        }
        let h1 = t.body.get_half_edge(he_ab).unwrap().prev;
        let h2 = t.body.get_half_edge(he_bd).unwrap().next;
        let is_null = |he: crate::HalfEdgeKey| {
            let edge = t.body.get_half_edge(he).unwrap().edge;
            let curve = t.body.get_edge(edge).unwrap().curve;
            t.body.get_curve_geom(curve).unwrap().certified().is_none()
        };
        assert!(
            is_null(h1) && is_null(h2),
            "the run opens and closes on null halves"
        );
        assert_ne!(
            t.body.half_edge_end(h2),
            Some(t.body.get_half_edge(h2).unwrap().start),
            "the run ends at the null half's far vertex, not at `d` itself"
        );
        assert_eq!(
            t.body.planar_run_measure((h1, h2), Straight, n),
            whole,
            "the bracketed run is the triangle"
        );
        assert_eq!(
            t.body.planar_run_winding((h1, h2), Straight, n, b),
            Ok(LoopWinding::Wound(Ok(NonzeroSign::Positive)))
        );
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod simply_connected_rows {
    use super::simply_connected;
    use geom_core::{Point3, Tol, Vec3};

    /// **No loop winds on a spheroid**, as none does on a sphere, and one
    /// does on a cylinder.
    #[test]
    fn no_loop_winds_on_a_spheroid() {
        let (tol, frame) = (
            Tol::witness(),
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        );
        let band = geom_core::Band::linear(tol).expect("a band");
        let radius = geom::Radius::<f64>::fixture(1.0, tol);
        assert!(simply_connected(
            &geom::Surface::Spheroid {
                frame,
                radii: geom::SpheroidRadii::fixture(1.0, 0.5, tol),
            },
            band
        ));
        assert!(simply_connected(
            &geom::Surface::Sphere { frame, radius },
            band
        ));
        assert!(!simply_connected(
            &geom::Surface::Cylinder { frame, radius },
            band
        ));
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod declared_reach_rows {
    use crate::body::Body;
    use crate::entity::{FaceKey, LoopBoundary, VertexKey};
    use crate::euler::{FaceSurface, MefSite};
    use crate::test_support_fixtures::{line, prism_z};
    use geom_core::{Band, Point3, Tol, Vec3};

    /// The half-edge of `face`'s outer loop that starts at `v`.
    fn leaving(
        body: &Body<f64>,
        face: FaceKey,
        v: VertexKey,
    ) -> Option<crate::entity::HalfEdgeKey> {
        let f = body.get_face(face).expect("a live face");
        let LoopBoundary::Cycle { first } = body.get_loop(f.outer).expect("a loop").boundary else {
            panic!("a cycle");
        };
        body.loop_cycle(first)
            .expect("the loop walks")
            .into_iter()
            .find(|&he| body.get_half_edge(he).expect("live").start == v)
    }

    /// **A pair glues only where both faces lie in band of one plane**,
    /// read through the public merge: a dart prism whose top is split
    /// along its 1 cm inner diagonal, one half re-described as a plane
    /// tilted about that diagonal by 10, 50 and 90 Kε per metre. The
    /// other half's far tip stands 10 m off the hinge, so the tilted
    /// plane passes it 100 to 900 Kε away. Read over the shared edge's
    /// chord (1 cm), the tilt reads at or under the band; read over a
    /// ball enclosing both faces it is definite, and the two halves stay
    /// two faces.
    #[test]
    fn a_tilt_in_band_at_the_shared_edge_but_past_it_across_the_faces_is_two_planes() {
        let tol = Tol::witness();
        let k_eps = Band::linear(tol).expect("the witness band").escalate();
        for per_metre in [10.0, 50.0, 90.0] {
            let theta = per_metre * k_eps;
            // A(0,0) → D(10,−10) → C(1 cm, 0) → B(10,10): reflex at C,
            // so A–C is an interior diagonal.
            let prism = prism_z::<f64>(
                &[(0.0, 0.0), (10.0, -10.0), (0.01, 0.0), (10.0, 10.0)],
                0.0,
                1.0,
                tol,
            );
            let mut body = prism.body;
            let (top, a, c) = (prism.top_face, prism.top[0], prism.top[2]);
            let at = |body: &Body<f64>, v: VertexKey| {
                *body
                    .get_point(body.get_vertex(v).expect("live").point)
                    .expect("live")
            };
            let (pa, pc) = (at(&body, a), at(&body, c));
            let flat = body.proven_face(top).expect_described().clone();
            let he1 = leaving(&body, top, a).expect("A is on the top");
            let he2 = leaving(&body, top, c).expect("C is on the top");
            // Lifts RechartStrandsDescriptions: the half on a key of its own is the declared pair; its rim's descriptions are not the row.
            let split = body
                .lifting_rechart_refusals_for_tests(|body| {
                    body.mef(
                        MefSite::Chords { he1, he2 },
                        line(pa, pc),
                        FaceSurface::New {
                            surface: flat,
                            sense: geom_brep::FaceSense::ALONG,
                        },
                        tol,
                    )
                })
                .expect("the diagonal splits the top");
            // The half holding B (+y) turns about the x-axis hinge at
            // z = 1; the half holding D stays flat.
            let b_side = if leaving(&body, split.face, prism.top[3]).is_some() {
                split.face
            } else {
                top
            };
            let tilted = body.get_face(b_side).expect("live").surface;
            *body.surface_mut(tilted).expect("live") = geom::Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 1.0),
                    Vec3::new(0.0, -theta, 1.0).normalize(),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
            };
            let got = body.merge_coplanar_faces(tol);
            assert!(
                got.as_ref().is_ok_and(|outcome| outcome.groups.is_empty()),
                "{per_metre} Kε/m: {got:?}"
            );
        }
    }
}
