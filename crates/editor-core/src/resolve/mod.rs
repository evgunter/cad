//! Name resolution and diagnosis (M4 PR 4; NAMING-DESIGN N5 verbatim,
//! ratified #74).
//!
//! Resolution is a TABLE LOOKUP (N4), never a search: a name resolves
//! by reading the evaluation the replay just built. What this module
//! adds is the typed failure ladder around that lookup —
//! [`ResolveError`] exactly as N5 wrote it, with the [`Diagnosis`]
//! computed by the verdict-vector diff engine ([`vdiff`]), tombstones
//! for ghost rendering, and the hit-testing inversion ([`hit`]).
//!
//! # The candidate story (spec D1, reported choices)
//!
//! - A [`crate::names::Entry::Tied`] row IS the ambiguity: referencing
//!   it yields [`ResolveError::Ambiguous`] whose `candidates` are the
//!   distinct NAMES the tied set answers to (the tied entities are
//!   combinatorially indistinguishable — that is what a tie means — so
//!   the tied set expressed in names is the tie row itself, and the
//!   [`TieWitness`] carries the multiplicity and site).
//! - N3's offered candidates (a retired constituent's merged name; a
//!   vanished merged name's constituents) ride NEXT TO the N5 error,
//!   not inside it: [`ResolutionFailure::offers`] wraps the verbatim
//!   [`ResolveError`] (spec D9's sanctioned "wrapping" choice — N5's
//!   `Vanished` struct stays byte-verbatim).
//!
//! # The appearance hook (spec D9)
//!
//! PR 7's [`crate::appearance::AppearanceLoss`] rows carry the
//! coarse, evaluation-visible causes; [`enrich_appearance_loss`] (and
//! its with-prior form) maps each row onto this module's full ladder
//! — the per-arm table lives on that function. The banked
//! operand→final repair ergonomics (PR 7 review A1) are served by
//! [`appearance_rebind_suggestions`]: every appearance-carrying name
//! mapped to the derivations wrapping it, loss or no loss.
//!
//! # Low-evidence diagnosis (reported)
//!
//! `Vanished`'s diagnosis diffs the last-good run against the current
//! one. That diff can be silent about the name: the diff engine's
//! population-cancel blind spot (`vdiff` module docs), and **sweep
//! pruning** (ratified 2026-07-29, N5 as amended) — the realized
//! boolean sweep records no verdicts for pairs its candidate
//! generation pruned, so a vanish whose flip evidence lived on a
//! now-pruned pair has no recorded flip to cite.
//!
//! **After the path's flip and doc-diff lanes come up empty**, five
//! honest rungs remain, in order: `Cascade` when an embedded operand
//! name itself fails to resolve; the QUALIFIER-DELTA rung, which for a
//! face piece is the BORDER delta ([`border_delta`]): the divider walls
//! a vanished piece's name records against those its parent's nearest
//! piece borders now, read off the names themselves; with a prior run,
//! the same lanes UPSTREAM of the minting node ([`Diagnosis::Upstream`];
//! the scope rule is at [`upstream_nodes`]); with a prior run, the
//! PARTING rung, a node on the path whose two runs part where a query
//! handed on different candidates ([`Diagnosis::Parted`]); and, with a
//! prior run, the GROUP-SIZE rung ([`group_resized`], whose docs say why a fragment
//! name can vanish with no flip at all) answering
//! [`Diagnosis::GroupResized`]. If that too finds nothing, the total
//! fallback is [`Diagnosis::cause_not_in_evidence`], which carries
//! that reading at the value rather than in prose here.

mod hit;
mod pick;
mod vdiff;

use crate::say;
use crate::sentence;
pub use hit::{
    HitTestError, UnnamedEntity, body_name, edge_name, entity_name, face_name, vertex_name,
};
pub use pick::{
    BoundaryRim, Mark, MeshPick, MeshPickError, NameLookupError, NodePick, NodePickError, PickHit,
    PickMemo, PickTarget, RimNameFault, mark_in_front, pick_face, pick_front, ray_triangle,
};
// The door's own rule and posing, for the reference loops that pin it:
// test support.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub use pick::{Answer, FaceAnswer, Met, answer_of, posed_in_box, ray_triangle_from};
pub(crate) use vdiff::record_in;
pub use vdiff::{
    Comparison, FirstDifference, FirstTurn, FlipSet, NodeComparison, NodeVerdictDelta,
    NodeVerdicts, PairTurn, PartedAt, Parting, Path, RecordStep, RunStatus, SummaryDelta,
    SummaryDiff, SummaryDivergence, SummaryShift, VerdictFlip, VerdictRow, VerdictSummary,
    VerdictVector, VerdictVectorKey, compare, compare_at, diff_summaries, diff_verdicts,
    verdict_summary,
};

use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Decide, Sign};

use crate::Node;
use crate::appearance::{AppearanceLoss, AppearanceLossCause, AppearanceMap};
use crate::diff::NodeChange;
use crate::doc::Doc;
use crate::eval::{Evaluation, NodeStanding, Owed, Underway};
use crate::names::{
    EntityKey, EntityKind, EntityRef, Entry, Qualifier, RoleSeg, Sense, StableName,
    fragment_tail_start, locator_seg, name_free_seg,
};
use crate::node::{RecipeNodeId, SlotId};
use crate::program::{ProfileProgram, SlotPayload};
use crate::spoken::{Said, Speaker};
use crate::witness::WitnessBifurcation;
use geom_core::Tol;

/// Typed resolution failure — N5 VERBATIM (spec D1: the block is
/// normative, not indicative). Data in results, never a panic and
/// never a string.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolveError {
    /// The name's minting node is live but the table of the read it is
    /// resolved in no longer derives the name.
    Vanished {
        /// The unresolvable name.
        name: StableName,
        /// Why — computed from both evaluations' verdict logs, the
        /// structural doc diff, or upstream cascade (N5: "the
        /// diagnosis is computable").
        diagnosis: Diagnosis,
        /// The last-good table entry, when a prior evaluation still
        /// resolved the name (GQ7 ghost-rendering payload).
        last_good: Option<Tombstone>,
    },
    /// The name is tie-marked (N2): the reference cannot pick among
    /// equally-admissible candidates — a tied row is never auto-picked.
    Ambiguous {
        /// The referenced name.
        name: StableName,
        /// The distinct names the tied set answers to (module docs:
        /// the tie row itself).
        candidates: Vec<StableName>,
        /// The recorded tie's site and width.
        tie: TieWitness,
    },
    /// The read the reference is resolved in — its SITE — is no longer
    /// in the document: the operation defining it was deleted, or the
    /// document never minted it. The first rung, ahead of `NodeGone`:
    /// a reference with no read to be read in has no table to ask. The
    /// repair re-sites the reference in a live read, or removes it — a
    /// `Rebind` repairs a name, never a site. A read the NAME carries
    /// (`RoleSeg::From { read }`) is a fact of the name, not this.
    ReadGone {
        /// The stranded name.
        name: StableName,
        /// The read it was resolved in.
        read: crate::VarId,
        /// Whether the document deleted the read or never minted it.
        edit: ReadEdit,
    },
    /// The name's minting node is no longer in the document (N5
    /// dangling semantics: a later `DeleteNode` may strand a name;
    /// the repair is the explicit `Rebind`).
    NodeGone {
        /// The stranded name.
        name: StableName,
        /// The recipe edit that removed the node (derivable: ids are
        /// never reused, so a live-then-gone node was deleted).
        edit: RecipeEditRef,
    },
}

// The human-readable rendering (LIB-DOORS F6 shape): each arm states
// the PROBLEM in prose — the name said once, in full where no table
// holds it, the WHY forwarded from the payload's own rendering.
// `NodeGone` names the node that minted the name, and words its edit itself.
// A sentence that already names the reference (a node's slot, a pane's
// "this face") leads with that instead ([`AboutReference`]).
impl crate::spoken::Say for ResolveError {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        self.say_about(f, by, None)
    }
}

/// **A resolve refusal about a reference its sentence already names**:
/// the reference leads (`this fillet's edge 2 is stranded: …`, `this
/// face is stranded: …`) and the name is not said, so no line names its
/// subject twice.
pub struct AboutReference<'a, R>(pub &'a ResolveError, pub R);

impl<R: core::fmt::Display> crate::spoken::Say for AboutReference<'_, R> {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        self.0.say_about(f, by, Some(&self.1))
    }
}

impl ResolveError {
    /// The name that did not resolve.
    #[must_use]
    pub fn name(&self) -> &StableName {
        match self {
            Self::Vanished { name, .. }
            | Self::Ambiguous { name, .. }
            | Self::ReadGone { name, .. }
            | Self::NodeGone { name, .. } => name,
        }
    }

    /// The sentence, led by `reference` where the enclosing sentence
    /// names one, by the name otherwise.
    fn say_about(
        &self,
        f: &mut crate::Sentence,
        by: crate::spoken::Speaker<'_>,
        reference: Option<&dyn core::fmt::Display>,
    ) -> core::fmt::Result {
        let lead = |f: &mut crate::Sentence, name: &StableName| match reference {
            Some(reference) => write!(f, "{reference}"),
            None => say!(f, by.here().name(name)),
        };
        match self {
            Self::Vanished {
                name, diagnosis, ..
            } => {
                lead(f, name)?;
                say!(
                    f,
                    " no longer resolves in this evaluation: ",
                    Said(diagnosis, by)
                )?;
                diagnosis.end(f)
            }
            Self::Ambiguous { name, tie, .. } => {
                lead(f, name)?;
                write!(
                    f,
                    " is tie-marked: {} equally-admissible candidates at its recorded site — a \
                     tie is never broken by picking. {}",
                    tie.width,
                    crate::sentence::Recourse(crate::sentence::REFINE_THE_TIE)
                )
            }
            Self::ReadGone { name, read, edit } => {
                lead(f, name)?;
                say!(
                    f,
                    " is stranded: the read it is resolved in, ",
                    by.said_var(*read),
                    ", "
                )?;
                match edit {
                    ReadEdit::Deleted => f.write_str("went with the operation defining it")?,
                    ReadEdit::Foreign => f.write_str("was never minted by this document")?,
                }
                write!(
                    f,
                    ". {}",
                    crate::sentence::Recourse("re-site the reference in a live read, or remove it")
                )
            }
            Self::NodeGone { name, edit } => {
                lead(f, name)?;
                say!(f, " is stranded: ", by.node(name.node), " ")?;
                match edit {
                    RecipeEditRef::NodeDeleted { .. } => f.write_str("was deleted")?,
                    RecipeEditRef::ForeignNode { .. } => {
                        f.write_str("was never minted by this document")?;
                    }
                    other => say!(f, "is not in the document (", Said(other, by), ")")?,
                }
                write!(f, ". {}", crate::sentence::Recourse("rebind it"))
            }
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for ResolveError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl ResolveError {
    /// **The refusal as the frame holding the resolved document says it**:
    /// each node as `doc` holds it now ([`crate::Doc::spoken`]), a node it
    /// does not hold (a deleted one) by its tag, and each name within
    /// the table `evaluation` holds it in ([`crate::Speaker::within`]).
    /// Speak it from the document and evaluation of the run the
    /// resolution is about, never the prior run's.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
        evaluation: &dyn crate::NameTables,
    ) -> crate::Sentence {
        crate::spoken::spoken_within(self, doc, evaluation)
    }
}

impl core::error::Error for ResolveError {}

/// The two refusals every N5 ladder in this crate mints, minted in one
/// place.
///
/// Two ladders answer the same question at different scopes — this
/// module's whole-evaluation one and the mid-evaluation one the
/// evaluation doors resolve through (`eval::wire`'s `ladder`) — and
/// their rungs 1 and 2
/// are the SAME refusal, derived from the same facts. What differs
/// between them is rung order enforcement and the `Vanished` rung, so
/// those stay where they are and these do not: a payload shape is
/// held by one constructor rather than by two sites agreeing.
impl ResolveError {
    /// Rung 0: the read the reference is resolved in must still be in
    /// the document, or the reference is stranded with it. `None` while
    /// the document holds it. As for a node, ids are never reused: a
    /// read the document has minted and no longer holds went with the
    /// operation defining it, and one it never minted is not its own.
    pub(crate) fn read_gone(
        name: &StableName,
        read: crate::VarId,
        doc: &Doc<ProfileProgram>,
    ) -> Option<Self> {
        if doc.var(read).is_some() {
            return None;
        }
        Some(Self::ReadGone {
            name: name.clone(),
            read,
            edit: if doc.has_minted_var(read) {
                ReadEdit::Deleted
            } else {
                ReadEdit::Foreign
            },
        })
    }

    /// Rung 1: the minting node must still be in the document, or the
    /// name is stranded. `None` when it is live.
    ///
    /// Ids are never reused, so the two cases are derivable rather
    /// than recorded: an id the document has minted named a node it
    /// DELETED, and one it has not minted was never this document's
    /// at all.
    ///
    /// Neither case takes a refinement, and neither can: both are
    /// decided by the document in hand, and a prior run of the SAME
    /// document has nothing to add to either — ids are not reused, so
    /// a node the prior run held and this one does not is deleted,
    /// which is what `Doc::has_minted` already says.
    pub(crate) fn node_gone<P: crate::program::ProfilePayload>(
        name: &StableName,
        doc: &Doc<P>,
    ) -> Option<Self> {
        if doc.node(name.node).is_some() {
            return None;
        }
        Some(Self::NodeGone {
            name: name.clone(),
            edit: if doc.has_minted(name.node) {
                RecipeEditRef::NodeDeleted { node: name.node }
            } else {
                RecipeEditRef::ForeignNode { node: name.node }
            },
        })
    }

    /// **`name` is a part's, and does not say whose copy it is on**: `table`,
    /// that of the body it is read in, holds it with the marks that it leaves
    /// out, an instance's of this document among them. Asked of the table, wherever the copy's names went on
    /// to, and before rung 1, which would read the part's id as this
    /// document's ([`crate::names::left_out`]). With the refusal, the name
    /// that the table holds, to offer, where it is one.
    pub(crate) fn unmarked<P: crate::program::ProfilePayload>(
        name: &StableName,
        doc: &Doc<P>,
        table: &crate::names::NameTable,
    ) -> Option<(Self, Option<StableName>)> {
        let minted = |id| doc.has_minted(id);
        let crate::names::LeftOut { instance, marked } =
            crate::names::left_out(table, name, &minted)?;
        let refused = Self::Vanished {
            name: name.clone(),
            diagnosis: Diagnosis::RecipeEdit {
                edit: RecipeEditRef::Unmarked { instance },
            },
            last_good: None,
        };
        Some((refused, marked))
    }

    /// Rung 2: `name` landed on a tie row — `at`, recorded at `node`,
    /// `width` candidates wide.
    ///
    /// The tie row IS the ambiguity (N5), so the candidates are that
    /// row expressed in names and are derived from the witness here
    /// rather than restated per door: the referenced name itself.
    pub(crate) fn ambiguous(name: &StableName, node: RecipeNodeId, width: usize) -> Self {
        Self::Ambiguous {
            name: name.clone(),
            candidates: vec![name.clone()],
            tie: TieWitness {
                node,
                at: name.clone(),
                width,
            },
        }
    }

    /// Rung 3 for a door with no history: `name` is gone and nothing
    /// can be said about why.
    ///
    /// `last_good` is `None` because there is nothing to look it up
    /// in — a mid-evaluation door has no prior run — which is the same
    /// absence that makes the diagnosis
    /// [`Diagnosis::cause_not_in_evidence`]. The whole-evaluation
    /// ladder does not use this: it reaches the same diagnosis only
    /// after its own rungs come up empty, and it can still bank a
    /// tombstone.
    ///
    /// `body` is what the name is read in. The site that it states is the
    /// nearest operation below that decided whether the name goes on, for
    /// a name that one passed on, and otherwise the name's maker.
    pub(crate) fn vanished_fallback<P: crate::program::ProfilePayload>(
        name: &StableName,
        doc: &Doc<P>,
        body: crate::VarId,
    ) -> Self {
        let diagnosis = doc.last_passed_by(body, name).map_or_else(
            || Diagnosis::cause_not_in_evidence(name),
            Diagnosis::not_in_evidence_at,
        );
        Self::Vanished {
            name: name.clone(),
            diagnosis,
            last_good: None,
        }
    }
}

/// Why a name vanished.
///
/// N5's arms, including [`Self::GroupResized`] and the border delta
/// ([`Self::BorderDelta`]), plus one addition that is NOT N5's and is
/// marked as such wherever it is read: the reserved
/// `WitnessBifurcation` arm (SOLVER-DESIGN W3, constructed by the M6
/// solver). A consumer matching this enum is matching more than N5
/// wrote.
#[derive(Debug, Clone, PartialEq)]
pub enum Diagnosis {
    /// A recorded predicate flip on the name's derivation path — the
    /// pillar's promise.
    PredicateFlip {
        /// The flipped predicate's k_stats name.
        predicate: geom_core::Predicate,
        /// Its sign in the last-good run.
        from: Sign,
        /// Its sign now.
        to: Sign,
    },
    /// A face piece vanished and its parent is held, at the same node,
    /// as pieces bordering other divider walls ([`border_delta`]): the
    /// walls the vanished piece's name records against those of the
    /// piece nearest it now, read off the names.
    BorderDelta {
        /// The vanished name's minting node.
        node: RecipeNodeId,
        /// The walls the vanished piece bordered and that piece does
        /// not.
        gone: Vec<StableName>,
        /// The walls that piece borders and the vanished piece did not.
        new: Vec<StableName>,
    },
    /// At the vanished name's minting node, the group its emitter formed
    /// from the fragment's parent held `was` entities in the last-good
    /// run and holds `now` in this one, and no rung that names a cause
    /// found one ([`group_resized`], which is where the reading and its
    /// limits are stated).
    ///
    /// A statement about the groups the two runs recorded and the seams
    /// the two tables spell on the group's parent, nothing more: it
    /// states how many entities descend from the parent, and which
    /// seams on it only one run spells, not why either changed.
    GroupResized {
        /// The vanished name's minting node, whose two tables were
        /// counted.
        node: RecipeNodeId,
        /// The group's entity count in the last-good run.
        was: u32,
        /// The group's entity count now; never equal to `was`.
        now: u32,
        /// The seams on the group's parent only one of the two tables
        /// spells, by cutter, or why the tables cannot say
        /// ([`GroupCutters`]).
        cutters: GroupCutters,
    },
    /// At a node on the name's derivation path, the two runs part where
    /// one pruning query handed on different candidates (or one marked
    /// test answered otherwise, or one search's candidate stands in one
    /// run alone, [`vdiff::FirstTurn::Stood`]), and no rung that names a cause found
    /// one ([`vdiff::Parting::Mark`]). The log proves where the runs
    /// parted, not a turn: everything the node decided after `step` is
    /// about other candidates.
    Parted {
        /// The node whose two runs parted.
        node: RecipeNodeId,
        /// The query or test, at the one call that asked it: its name is
        /// routing, its words are what the sentence says.
        site: geom_core::k_stats::Site,
        /// The step it parted at, along the choices and candidates
        /// both runs walked alike ([`vdiff::Parting`]).
        step: usize,
    },
    /// A structural parameter changed on the derivation path.
    StructuralParam {
        /// The node whose structural parameter changed.
        node: RecipeNodeId,
        /// The structural slot.
        param: SlotId,
    },
    /// The count of an index a node on the derivation path is repeated
    /// over changed (D10 `[repetition]`): the family has other members.
    IndexCount {
        /// The node repeated over the index.
        node: RecipeNodeId,
        /// The index.
        index: crate::VarId,
    },
    /// A recipe edit touched the derivation path.
    RecipeEdit {
        /// The edit, by its structural effect.
        edit: RecipeEditRef,
    },
    /// An operand name embedded in the derivation vanished upstream;
    /// its own resolution failure carries the root cause.
    Cascade {
        /// The vanished upstream operand name.
        through: StableName,
    },
    /// A stable-name resolution failed through a sketch node whose
    /// branch selection refused (W3's payload verbatim; M6 constructs
    /// this arm).
    WitnessBifurcation(Box<WitnessBifurcation>),
    /// Evidence UPSTREAM of the vanished name's minting node that is
    /// NOT on its derivation path — a recorded flip, a
    /// structural-parameter change or a recipe edit at a node that fed
    /// the name without deciding it. A candidate cause, stated no more
    /// strongly than that; the scope rule, and what "upstream" means
    /// across the two runs, is stated once at [`upstream_nodes`].
    Upstream {
        /// The vanished name's minting node, which `cause` is upstream
        /// of.
        node: RecipeNodeId,
        /// What was found there.
        cause: UpstreamCause,
    },
}

/// The seams on a resized group's parent that only one of the two runs
/// spells, each named by the cutter on its other side, as
/// [`Diagnosis::GroupResized`] reads them off the minting node's two
/// name tables ([`group_cutters`] states the reading and its limits).
///
/// A CUTTER is the operand entity on the other side of a `Seam` row
/// spelled on the group's parent: the seam EDGES a face group's parent
/// meets, the seam VERTICES an edge group's parent meets. Matched on the
/// `Seam { a, b }` pair, never on the row, so a seam that is in pieces
/// or tied in one run and single in the other is the same cutter in both.
///
/// A seam is a crossing, not a division: a contact that only trims or
/// notches the parent spells one as well as a contact that divides it,
/// so a cutter listed here is one whose seam with the parent one run
/// spells and the other does not — which says nothing about whether
/// that seam was one of the group's boundaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GroupCutters {
    /// Both tables were read in full. `gone` are the cutters whose seam
    /// with the parent the last-good table spells and the current one
    /// does not; `new` the reverse. Each is sorted and holds every such
    /// cutter, so a list of two names two seams' cutters, and both lists
    /// empty says the two tables spell seams on the parent with the same
    /// cutters.
    ///
    /// A cutter is compared by NAME. One an upstream edit RENAMED — the
    /// same operand entity re-qualified — reads as one gone and one new;
    /// this is a statement about spelled seams, not a claim that an
    /// entity was withdrawn.
    Read {
        /// Cutters whose seam with the parent the last-good table spells
        /// and the current one does not.
        gone: Vec<StableName>,
        /// Cutters whose seam with the parent the current table spells
        /// and the last-good one did not.
        new: Vec<StableName>,
    },
    /// The group's emitter does not bound it with `Seam` rows on one
    /// parent name: a split's (face, side) group, whose one cutter is
    /// the tool; a pair boolean's own seam chain or merged face; any
    /// vertex group.
    NotSeamBounded,
    /// Tied parents (N2) share the name the seams are spelled on, in one
    /// run or both, so a seam on that name does not say which parent's
    /// group it bounds.
    TiedParents,
    /// The last-good table spells no seam on the parent, so the tables
    /// hold no cutter to compare against, and an empty comparison would
    /// read as "the same cutters".
    NoSeamOnRecord,
    /// A row of either table spells a seam on the parent in a shape the
    /// reading does not follow (anything but one `Seam` with only
    /// `Fragment`s after it), so a comparison would be over part of the
    /// seams and could name a cutter gone that is merely unread.
    SeamUnread,
}

// The cutter clause of [`Diagnosis::GroupResized`]'s sentence.
impl crate::spoken::Say for GroupCutters {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        fn list(
            f: &mut crate::Sentence,
            names: &[StableName],
            by: Speaker<'_>,
        ) -> core::fmt::Result {
            match names {
                [one] => say!(f, by.here().name(one)),
                many => {
                    write!(f, "{} cutters (", many.len())?;
                    for (i, n) in many.iter().enumerate() {
                        if i > 0 {
                            write!(f, "; ")?;
                        }
                        say!(f, by.here().name(n))?;
                    }
                    write!(f, ")")
                }
            }
        }
        match self {
            Self::Read { gone, new } if gone.is_empty() && new.is_empty() => {
                write!(f, "the parent's seams name the same cutters in both runs")
            }
            Self::Read { gone, new } => {
                if !gone.is_empty() {
                    write!(f, "the parent's seams with ")?;
                    list(f, gone, by)?;
                    write!(f, " are gone")?;
                }
                if !new.is_empty() {
                    if !gone.is_empty() {
                        write!(f, ", and ")?;
                    }
                    write!(f, "the parent has new seams with ")?;
                    list(f, new, by)?;
                }
                Ok(())
            }
            Self::NotSeamBounded => write!(
                f,
                "which cutter changed is not on record, because this group is not \
                 bounded by seams on one parent name"
            ),
            Self::TiedParents => write!(
                f,
                "which cutter changed is not on record, because tied parents share the \
                 name the seams are spelled on"
            ),
            Self::NoSeamOnRecord => write!(
                f,
                "which cutter changed is not on record, because the last-good run spells \
                 no seam on the parent"
            ),
            Self::SeamUnread => write!(
                f,
                "which cutter changed is not on record, because a seam on the parent is \
                 spelled in a shape this reading does not follow"
            ),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for GroupCutters {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

/// What [`Diagnosis::Upstream`] found upstream of the minting node —
/// the three with-history lanes, each carrying the node it is AT,
/// since that node is by construction not one the name mentions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpstreamCause {
    /// A recorded verdict flip (read out of both runs' logs).
    PredicateFlip {
        /// The flipped predicate's k_stats name.
        predicate: geom_core::Predicate,
        /// The node whose log recorded the flip.
        at: RecipeNodeId,
        /// Its sign in the last-good run.
        from: Sign,
        /// Its sign now.
        to: Sign,
    },
    /// A structural parameter changed.
    StructuralParam {
        /// The node whose structural parameter changed.
        node: RecipeNodeId,
        /// The structural slot.
        param: SlotId,
    },
    /// The count of an index a node is repeated over changed.
    IndexCount {
        /// The node repeated over the index.
        node: RecipeNodeId,
        /// The index.
        index: crate::VarId,
    },
    /// A recipe edit.
    RecipeEdit {
        /// The edit, by its structural effect.
        edit: RecipeEditRef,
    },
}

/// The subject of a flip report: the signed margin a predicate
/// decides on, named by what it decides (`crate::decision::words`).
/// What flips is that margin's sign, so "from negative to positive"
/// reads as the margin's, not as the decision's. The predicate's name
/// is routing and rides `Debug`; a predicate with no words reads as
/// `geom_core::UNNAMED_DECISION`.
struct FlipSubject<'a>(&'a geom_core::Predicate);

impl core::fmt::Display for FlipSubject<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let &Self(&predicate) = self;
        match crate::decision::words(predicate) {
            Some(words) => write!(f, "the margin deciding {words}"),
            None => write!(f, "the margin of {}", geom_core::UNNAMED_DECISION),
        }
    }
}

// The CAUSE clause of [`Diagnosis::Upstream`]'s sentence; the arm adds
// where it sits relative to the name.
impl crate::spoken::Say for UpstreamCause {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::PredicateFlip {
                predicate,
                at,
                from,
                to,
            } => say!(
                f,
                format_args!("{} flipped from {from} to {to} at ", FlipSubject(predicate)),
                by.node(*at)
            ),
            Self::StructuralParam { node, param } => say!(
                f,
                format_args!("a count changed: slot {} of ", by.slot(*node, *param)),
                by.node(*node)
            ),
            Self::IndexCount { node, index } => say!(
                f,
                "the count of ",
                by.read(*index),
                ", an index ",
                by.node(*node),
                " is repeated over, changed"
            ),
            Self::RecipeEdit { edit } => say!(f, "the recipe changed (", Said(edit, by), ")"),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for UpstreamCause {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl Diagnosis {
    /// [`Self::cause_not_in_evidence`] at `node`, an operation of this
    /// document that passed the name on or did not.
    pub(crate) fn not_in_evidence_at(node: RecipeNodeId) -> Self {
        Self::RecipeEdit {
            edit: RecipeEditRef::NodeChanged { node },
        }
    }

    /// The total fallback, honest about its limits: the recorded
    /// reference disagrees with the recipe as it stands and the CAUSE
    /// IS NOT IN EVIDENCE. `NodeChanged` names the minting node as the
    /// SITE of the disagreement, never a claim that an edit happened. A
    /// part's name was minted by none of this document's nodes, and its
    /// site is the part (`InAPart`).
    ///
    /// Reachable two ways, and the vocabulary is the same for both, so
    /// the value has one home: with no evidence to weigh — a
    /// mid-evaluation door, which has no prior run to diff — and with
    /// evidence that came up empty: no flip, doc delta, qualifier
    /// delta, parting at a mark or group-size change on record. SWEEP
    /// PRUNING (ratified 2026-07-29, NAMING-DESIGN N5 as amended)
    /// records no verdicts for pruned pairs, but the queries that prune
    /// mark what they hand on, so a pruning that moved is answered by
    /// the parting rung ([`Diagnosis::Parted`]) where it is on the
    /// path; a pruning no mark records, or a mark-free node, still
    /// lands here.
    pub(crate) fn cause_not_in_evidence(name: &StableName) -> Self {
        Self::RecipeEdit {
            edit: match name.copied() {
                Some((instance, _)) => RecipeEditRef::InAPart { instance },
                None => RecipeEditRef::NodeChanged { node: name.node },
            },
        }
    }
}

// Rendered as the WHY clause of [`ResolveError::Vanished`]'s message:
// each arm states its cause; payload-holding arms forward the
// payload's own rendering.
impl crate::spoken::Say for Diagnosis {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::PredicateFlip {
                predicate,
                from,
                to,
            } => write!(
                f,
                "{} flipped from {from} to {to} on the name's derivation path",
                FlipSubject(predicate)
            ),
            Self::BorderDelta { node, gone, new } => say!(
                f,
                "at ",
                by.node(*node),
                sentence!(
                    ", the piece of its face nearest it now no longer borders ",
                    Said(&Walls(gone, by), by),
                    sentence!(
                        " \
                 and borders ",
                        Said(&Walls(new, by), by),
                        " it did not"
                    )
                )
            ),
            Self::GroupResized {
                node,
                was,
                now,
                cutters,
            } => say!(
                f,
                "at ",
                by.node(*node),
                format_args!(
                    ", the group this fragment's parent was divided into held \
                 {was} entities in the last-good run and holds {now} now; "
                ),
                Said(cutters, by),
                "; and \
                 no verdict flip was found that explains the change"
            ),
            // The site is said by its words; its name and the step ride
            // `Debug`.
            Self::Parted { node, site, .. } => {
                say!(f, "at ", by.node(*node), ", the two runs part where ")?;
                match site.kind {
                    geom_core::k_stats::SiteKind::Query => {
                        write!(f, "the search for {} found other candidates", site.words)?;
                    }
                    geom_core::k_stats::SiteKind::Search => write!(
                        f,
                        "the search for {} comes to another answer at one candidate",
                        site.words
                    )?,
                    geom_core::k_stats::SiteKind::Test => {
                        write!(f, "the test whether {} answered otherwise", site.words)?;
                    }
                }
                write!(
                    f,
                    ", before any verdict flipped; which change made it do so is not on record"
                )
            }
            Self::StructuralParam { node, param } => say!(
                f,
                format_args!(
                    "a count changed on the derivation path: slot {} of ",
                    by.slot(*node, *param)
                ),
                by.node(*node)
            ),
            Self::IndexCount { node, index } => say!(
                f,
                "the count of ",
                by.read(*index),
                ", an index ",
                by.node(*node),
                " on the derivation path is repeated over, \
                 changed"
            ),
            // A SITE of difference, not a claim that an edit happened
            // (module docs: the total fallback arm reaches this on a
            // never-edited document pair).
            Self::RecipeEdit { edit } => say!(
                f,
                "the recorded reference disagrees with the recipe as it stands on the \
                 derivation path (",
                Said(edit, by),
                ")"
            ),
            // `through` is cited by the name this diagnoses, so it is
            // said by its kind: the name was said already.
            Self::Cascade { through } => write!(
                f,
                "{} {} it derives from vanished upstream first, and that is the root cause",
                through.kind.article(),
                through.kind.noun()
            ),
            Self::WitnessBifurcation(refusal) => {
                write!(f, "{}", crate::witness::BranchSelectionRefused(refusal))
            }
            Self::Upstream { node, cause } => say!(
                f,
                Said(cause, by),
                ", upstream of ",
                by.node(*node),
                ", which decided the name, but not on its derivation path"
            ),
        }
    }
}

impl Diagnosis {
    /// How a vanished name's sentence ends after this diagnosis: a
    /// diagnosis that states its own repair has already ended it, a
    /// cascade's repair is the name upstream it derives from, and any
    /// other change to the derivation is repaired by rebinding the name.
    fn end(&self, f: &mut crate::Sentence) -> core::fmt::Result {
        use crate::sentence::Recourse;
        match self {
            Self::WitnessBifurcation(_) => Ok(()),
            Self::Cascade { through } => write!(
                f,
                ". {}",
                Recourse(format_args!(
                    "repair the {} it derives from first",
                    through.kind.noun()
                ))
            ),
            Self::PredicateFlip { .. }
            | Self::BorderDelta { .. }
            | Self::GroupResized { .. }
            | Self::Parted { .. }
            | Self::StructuralParam { .. }
            | Self::IndexCount { .. }
            | Self::RecipeEdit { .. }
            | Self::Upstream { .. } => write!(f, ". {}", Recourse("rebind it")),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for Diagnosis {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl Diagnosis {
    /// **The clause as the frame holding the resolved document says it**:
    /// each node as `doc` holds it now ([`crate::Doc::spoken`]).
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
    ) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

/// A list of divider walls as a clause: `the X and the Y`, or
/// `no wall`.
struct Walls<'a>(&'a [StableName], Speaker<'a>);

/// Said by its own speaker, the one it was made with.
impl crate::Say for Walls<'_> {
    fn say(&self, f: &mut crate::Sentence, _: crate::Speaker<'_>) -> core::fmt::Result {
        match self.0 {
            [] => write!(f, "no wall"),
            [one] => say!(f, self.1.here().name(one)),
            many => {
                for (i, w) in many.iter().enumerate() {
                    match i {
                        0 => say!(f, self.1.here().name(w))?,
                        _ if i + 1 == many.len() => say!(f, " and ", self.1.here().name(w))?,
                        _ => say!(f, ", ", self.1.here().name(w))?,
                    }
                }
                Ok(())
            }
        }
    }
}

/// A recipe edit, referenced by its structural effect on the node it
/// touched (N5's `RecipeEditRef`, concrete shape reported: edits are
/// not logged inside `Doc`, so the reference is derived from the
/// document pair — which is total, because node ids are never
/// reused).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecipeEditRef {
    /// The node was deleted (it once existed: the document's mint log
    /// holds its id).
    NodeDeleted {
        /// The deleted node.
        node: RecipeNodeId,
    },
    /// The node was inserted.
    NodeInserted {
        /// The inserted node.
        node: RecipeNodeId,
    },
    /// The node's payload changed.
    NodeChanged {
        /// The changed node.
        node: RecipeNodeId,
    },
    /// The name is a part's: whatever changed, changed in the part this
    /// instance copies.
    InAPart {
        /// The instance.
        instance: RecipeNodeId,
    },
    /// The name is spelled as the part that this instance copies spells
    /// it, without the mark that says which copy: no edit, but a document
    /// saved before an instance marked its copy's names.
    Unmarked {
        /// The instance.
        instance: RecipeNodeId,
    },
    /// The id was never minted by this document — no edit of THIS
    /// document produced the reference (a foreign or corrupt name,
    /// surfaced honestly rather than blamed on a delete).
    ForeignNode {
        /// The unknown id.
        node: RecipeNodeId,
    },
}

// Prose for the edit-reference parentheticals in [`ResolveError`]'s
// and [`Diagnosis`]'s messages.
impl crate::spoken::Say for RecipeEditRef {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::NodeDeleted { node } => say!(f, by.node(*node), " was deleted"),
            Self::NodeInserted { node } => say!(f, by.node(*node), " was inserted"),
            // A difference statement, not an edit claim — this arm is
            // the diff fallback's site vocabulary.
            Self::NodeChanged { node } => say!(f, by.node(*node), "'s definition differs"),
            Self::InAPart { instance } => {
                say!(
                    f,
                    "what changed is in the part ",
                    by.node(*instance),
                    " copies"
                )
            }
            Self::Unmarked { instance } => {
                say!(
                    f,
                    "the name does not say that it is on ",
                    by.node(*instance),
                    "'s copy"
                )
            }
            Self::ForeignNode { node } => {
                say!(f, by.node(*node), " was never minted by this document")
            }
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for RecipeEditRef {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

/// **What became of a reference's site read** ([`ResolveError::ReadGone`]),
/// derived from the document as a node's is: read ids are never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadEdit {
    /// The document minted the read and no longer holds it: it went
    /// with the operation defining it.
    Deleted,
    /// The document never minted the read: a foreign or corrupt
    /// reference.
    Foreign,
}

/// **A resolve the door refuses** — a question with no table to ask,
/// never an answer about a name: typed, and never a [`Resolution`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveRefusal {
    /// The read is the document's but is no output holding a body or a
    /// profile — a scalar, a selection, a pose output — so no table
    /// names what it holds. A reference is read in a body output.
    ReadNotAnOutput {
        /// The read named.
        read: crate::VarId,
    },
    /// The node a reference kept, rather than its read, is no longer
    /// in the document, and the name was not minted there: its read
    /// went with it, and the node handle cannot say which it was.
    /// Resolve in the read itself, which answers
    /// [`ResolveError::ReadGone`].
    NodeNotHeld {
        /// The node named.
        node: RecipeNodeId,
    },
}

impl crate::spoken::Say for ResolveRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::ReadNotAnOutput { read } => say!(
                f,
                by.said_var(*read),
                format_args!(
                    " is no output holding a body, so no table names what it holds. {}",
                    crate::sentence::Recourse("resolve the name in the body output it is read in")
                )
            ),
            Self::NodeNotHeld { node } => say!(
                f,
                by.node(*node),
                format_args!(
                    " is not in the document, and its outputs went with it. {}",
                    crate::sentence::Recourse("resolve the name in the read it was read in")
                )
            ),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for ResolveRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl core::error::Error for ResolveRefusal {}

impl ResolveRefusal {
    /// **The refusal as `doc` speaks it**: each node as the document
    /// holds it now, a node it does not hold by its tag.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
    ) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

/// The recorded tie a reference ran into (N2's tie mark, as evidence).
///
/// Interior (the pncad façade does not carry it): a consumer reads a tie
/// through the refusal's own words, and no carried door asks for this payload.
#[derive(Debug, Clone, PartialEq)]
pub struct TieWitness {
    /// The node whose table records the tie.
    pub node: RecipeNodeId,
    /// The tied table row.
    pub at: StableName,
    /// How many equally-admissible candidates tie there.
    pub width: usize,
}

/// The last-good table entry of a vanished name (N5: entity kind,
/// owning body name, and the mesh patch key of the last evaluation —
/// GQ7's ghost-rendering payload). Selection state holds name +
/// tombstone, never a bare arena key.
#[derive(Debug, Clone, PartialEq)]
pub struct Tombstone {
    /// The vanished entity's kind.
    pub kind: EntityKind,
    /// The owning body's stable name (in the last-good evaluation).
    pub body: StableName,
    /// Where the entity's render data lives in the last evaluation's
    /// tessellation.
    pub patch: MeshPatchKey,
}

/// Addresses one entity's tessellation patch in a specific
/// evaluation: the node whose value carried the entity, the output
/// body index, and the entity's arena key — exactly the mesh crate's
/// back-reference vocabulary (`FacePatch::face`,
/// `BoundaryPolyline::edge`/vertices), scoped to the evaluation the
/// mesh came from.
///
/// Interior (the pncad façade does not carry it): it holds an arena key, and
/// the seal on keys is a naming barrier, so a consumer is not handed its name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshPatchKey {
    /// The node whose evaluation exposed the entity.
    pub node: RecipeNodeId,
    /// The output body and entity key within that node's value.
    pub entity: EntityRef,
}

/// A successful resolution: the node whose output is the read the name
/// was resolved in, and the entity it denotes in that node's value.
///
/// Interior (the pncad façade does not carry it): its field is an
/// `EntityRef`, and a caller reads the node, body and kind by field access.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resolved {
    /// The carrying node.
    pub node: RecipeNodeId,
    /// The denoted entity in that node's value.
    pub entity: EntityRef,
}

/// A resolution failure: the N5 error VERBATIM plus the offered
/// repair candidates riding next to it (module docs — the spec D9
/// "wrapping" choice). Offers are suggestions for an explicit
/// `Rebind` and never an auto-repair (the policy menu is EMPTY).
#[derive(Debug, Clone, PartialEq)]
pub struct ResolutionFailure {
    /// The typed failure.
    pub error: ResolveError,
    /// N3-style structural offers (a constituent's merged name, a
    /// merged name's constituents, an over-tie group's collapse
    /// survivor). Empty when nothing structural offers itself.
    pub offers: Vec<StableName>,
}

/// A name whose minting node has no usable value in this evaluation:
/// the reference is INDETERMINATE, not vanished — it resolves again
/// when the node evaluates (kept outside [`ResolveError`], which is
/// N5's closed naming-verdict trio).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResolveIndeterminate {
    /// The minting node's standing.
    pub standing: NodeStanding,
}

// The subject is the reference, and what makes this vocabulary its own
// is that the reference is indeterminate rather than vanished, so the
// recourse is always to restore the node's value, never to rebind; the
// standing supplies which node, what state and where the repair is.
impl crate::spoken::Say for ResolveIndeterminate {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        say!(
            f,
            "the reference is indeterminate until its minting node evaluates: ",
            Said(&self.standing, by)
        )
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for ResolveIndeterminate {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl ResolveIndeterminate {
    /// **The clause as the frame holding the resolved document says it**:
    /// each node as `doc` holds it now ([`crate::Doc::spoken`]).
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
    ) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

impl core::error::Error for ResolveIndeterminate {}

/// One resolution's outcome (total: every input name gets exactly one
/// of these, never a panic).
#[derive(Debug, Clone, PartialEq)]
pub enum Resolution {
    /// The name denotes exactly one entity.
    Resolved(Resolved),
    /// The typed N5 failure (with offers).
    Failed(ResolutionFailure),
    /// The evaluation cannot answer (target failed/poisoned/missing).
    Indeterminate(ResolveIndeterminate),
}

/// One run's context: the document and its evaluation.
#[derive(Clone, Copy)]
pub struct RunCtx<'a, T: topo::AtRestPolicy + Decide> {
    /// The document the evaluation ran on.
    pub doc: &'a Doc<ProfileProgram>,
    /// The evaluation.
    pub eval: &'a Evaluation<T>,
}

/// **Resolves `name` in the table of the read `at`** (NAMES N1, the
/// scope: a name tells apart only what its variable holds), against a
/// single run, with no prior-run history (the diagnosis then rests on
/// current-run evidence only — module docs). Every reference is sited
/// by the read it is read in — a selection's body, a declaration's
/// [`crate::SitedRef`], an appearance key's body — and a name minted at
/// a node with one output is read in that output. The name a split's
/// other half carries is not this half's, so it does not resolve here.
/// Prefer [`resolve_with_prior`] whenever a last-good run exists.
///
/// # Errors
///
/// [`ResolveRefusal::ReadNotAnOutput`] when `at` is a live variable
/// that is no output holding a body: there is no table to ask.
pub fn resolve<T: topo::AtRestPolicy + Decide>(
    new: RunCtx<'_, T>,
    at: crate::VarId,
    name: &StableName,
) -> Result<Resolution, ResolveRefusal> {
    resolve_impl(new, NoPrior, at, name)
}

/// **[`resolve`] in a run that has not finished**: the same verdict
/// wherever what it is read off has settled.
///
/// A name whose read or whose minting node the document no longer holds
/// is said to be gone whatever the run reached, since no run could answer
/// it. Any other is read in the table at `at`, and one that is not there
/// is told vanished by the node that minted it: where the run owes either
/// node, the answer is that node, and why.
///
/// # Errors
///
/// [`resolve`]'s.
pub fn resolve_underway<T: topo::AtRestPolicy + Decide>(
    doc: &Doc<ProfileProgram>,
    run: &Underway<T>,
    at: crate::VarId,
    name: &StableName,
) -> Result<Result<Resolution, (RecipeNodeId, Owed)>, ResolveRefusal> {
    let minted = crate::names::resolves_as(name);
    let gone = ResolveError::node_gone(minted, doc).is_some();
    if !gone && doc.var(at).is_some() && doc.holds_body(at) {
        let owed = [run.read_port(at).map(|(node, _)| node), Some(minted.node)]
            .into_iter()
            .flatten()
            .find_map(|node| Some((node, run.owed(node)?)));
        if let Some(owed) = owed {
            return Ok(Err(owed));
        }
    }
    let eval = run.settled_alone();
    resolve(RunCtx { doc, eval: &eval }, at, name).map(Ok)
}

/// [`resolve`] with the last-good run as diagnosis context: `Vanished`
/// carries the verdict-diff diagnosis (N5's promise) and the tombstone
/// when the prior run still resolved the name. A piece whose split side
/// flips when the plane moves leaves its read's table, and N5 diagnoses
/// the flip from the split's recorded classification (NAMES N2, the
/// Split op's pieces). The two runs may use different scalars (verdict
/// logs are scalar-independent).
///
/// # Errors
///
/// [`resolve`]'s.
pub fn resolve_with_prior<T: topo::AtRestPolicy + Decide, U: Decide + topo::AtRestPolicy>(
    new: RunCtx<'_, T>,
    prior: RunCtx<'_, U>,
    at: crate::VarId,
    name: &StableName,
) -> Result<Resolution, ResolveRefusal> {
    resolve_impl(new, Prior { ctx: prior }, at, name)
}

/// **The verdict for a reference kept by `node`, once the document no
/// longer holds it** — `None` while `node` is live. A caller that keeps
/// a node rather than the read it was read in — a pick, a binding's
/// node handle — has no read left to name once the node is deleted,
/// since its outputs go with it. Where the name was minted at `node`,
/// the name itself is stranded: `NodeGone`, naming the recipe edit that
/// removed it. Otherwise the node handle cannot say which read is gone,
/// and `NodeGone` is about a name's minting node, never a read's, so
/// the door refuses ([`ResolveRefusal::NodeNotHeld`]): the read the
/// caller resolved in answers [`ResolveError::ReadGone`].
pub fn stranded_at(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    name: &StableName,
) -> Option<Result<Resolution, ResolveRefusal>> {
    if doc.node(node).is_some() {
        return None;
    }
    Some(match ResolveError::node_gone(name, doc) {
        Some(error) if name.node == node => Ok(Resolution::Failed(ResolutionFailure {
            error,
            offers: Vec::new(),
        })),
        _ => Err(ResolveRefusal::NodeNotHeld { node }),
    })
}

/// Enriches one appearance loss with the full N5 ladder (spec D9's
/// enrichment mapping), single-run form: no prior evaluation, so
/// `Vanished` diagnoses rest on current-run evidence only. Prefer
/// [`enrich_appearance_loss_with_prior`] when a last-good run exists.
///
/// The per-arm mapping ([`AppearanceLossCause`] → [`Resolution`]):
///
/// - `Ambiguous { at, .. }` → [`ResolveError::Ambiguous`] derived by
///   `table.lookup(name)` at node `at` (the loss recorded the first
///   carrying node; the Tied entry there IS the tie — its width and
///   site fill the [`TieWitness`], and the candidates are the tie row
///   expressed in names, module docs).
/// - `NodeGone` → [`ResolveError::NodeGone`] with the derived
///   [`RecipeEditRef`].
/// - `Vanished { candidates }` → [`ResolveError::Vanished`] with the
///   diagnosis ladder's verdict; the coarse structural candidates
///   reappear among [`ResolutionFailure::offers`] (the spec D9
///   wrapping choice: offers ride NEXT TO the byte-verbatim N5 error,
///   never inside it).
/// - `Indeterminate` → [`Resolution::Indeterminate`] (indeterminate,
///   not vanished — one standing on both sides of the hook).
///
/// Total and honest: a loss row whose recorded cause no longer
/// matches the evaluation (stale row against a different run) falls
/// through to the full ladder rather than fabricating the recorded
/// shape.
pub fn enrich_appearance_loss<T: topo::AtRestPolicy + Decide>(
    new: RunCtx<'_, T>,
    loss: &AppearanceLoss,
) -> Resolution {
    enrich_impl(new, NoPrior, loss)
}

/// [`enrich_appearance_loss`] with the last-good run as diagnosis
/// context: `Vanished` gains the verdict-diff diagnosis and the
/// tombstone (GQ7 ghost payload), exactly as [`resolve_with_prior`].
pub fn enrich_appearance_loss_with_prior<
    T: topo::AtRestPolicy + Decide,
    U: Decide + topo::AtRestPolicy,
>(
    new: RunCtx<'_, T>,
    prior: RunCtx<'_, U>,
    loss: &AppearanceLoss,
) -> Resolution {
    enrich_impl(new, Prior { ctx: prior }, loss)
}

fn enrich_impl<T: topo::AtRestPolicy + Decide, P: PriorCtx>(
    new: RunCtx<'_, T>,
    prior: P,
    loss: &AppearanceLoss,
) -> Resolution {
    // The Ambiguous arm maps DIRECTLY off the recorded site (spec D9:
    // candidates and witness by table lookup at `at`); everything
    // else — and any stale row — takes the full ladder below.
    // The tie is read where the loss read it: the entry's body read
    // when `at` is its operation, else the read downstream of it at
    // `at` whose table holds the tie.
    if let AppearanceLossCause::Ambiguous { at, .. } = &loss.cause
        && let Some(Entry::Tied(ents)) = core::iter::once(loss.body)
            .filter(|&body| {
                new.eval
                    .read_port(body)
                    .is_some_and(|(node, _)| node == *at)
            })
            .chain(new.eval.named_outputs(*at))
            .filter_map(|var| new.eval.table(var)?.lookup(&loss.name))
            .find(|entry| matches!(entry, Entry::Tied(_)))
    {
        return Resolution::Failed(ResolutionFailure {
            error: ResolveError::ambiguous(&loss.name, *at, ents.len()),
            offers: Vec::new(),
        });
    }
    // The entry's body read is its site (NAMES N1): rung 0 first, then
    // the rungs. The edit and load doors hold a key's read to a body
    // output while the document holds it, so a held read is one.
    if new.eval.read_port(loss.body).is_none()
        && let Some(error) = ResolveError::read_gone(&loss.name, loss.body, new.doc)
    {
        return Resolution::Failed(ResolutionFailure {
            error,
            offers: Vec::new(),
        });
    }
    resolve_rungs(new, prior, loss.body, &loss.name)
}

/// Re-attachment offers for every appearance entry (the spec D9
/// BANKED obligation, ruled at PR 7 review A1): the operand→final
/// paint gap means an attribute on an operand-node name resolves on
/// the intermediate body only — the final node's corresponding face
/// is a DIFFERENT derivation (`From(r, x)` ≠ `x`, N1 identity), showing
/// neither paint nor loss. The explicit repair must be ergonomic:
/// this maps EVERY appearance key (resolving or not — the gap is
/// silent by design, so offers cannot be gated on a loss) to the
/// evaluation's derivations wrapping its name ([`rebind_suggestions`]'s
/// ladder), each with every read whose table holds it — a name both of
/// a split's halves hold is offered in each. Total over the
/// store: a key with nothing wrapping its name maps to an empty list,
/// never a dropped row.
///
/// An offer names another body than the key's, so taking it is a
/// RE-ATTACHMENT — [`crate::edit::DocEdit::SetAppearance`] at the
/// offered read, [`crate::edit::DocEdit::ClearAppearance`] at the key's
/// — and not a [`crate::edit::DocEdit::Rebind`], which never moves a
/// key's read (an appearance key is a [`crate::SitedRef`], and a
/// rebind repairs only the name). Nothing follows automatically (the
/// ratified EMPTY policy menu).
pub fn appearance_rebind_suggestions<T: topo::AtRestPolicy + Decide>(
    appearance: &AppearanceMap,
    eval: &Evaluation<T>,
) -> BTreeMap<crate::appearance::AppearanceKey, Vec<crate::appearance::AppearanceKey>> {
    appearance
        .keys()
        .map(|key| {
            let offers = rebind_suggestions(eval, &key.name)
                .into_iter()
                .flat_map(|name| {
                    tables(eval)
                        .filter(|carrier| carrier.table.lookup(&name).is_some())
                        .filter_map(|carrier| eval.output_var(carrier.node, carrier.port))
                        .collect::<Vec<_>>()
                        .into_iter()
                        .map(move |read| crate::appearance::AppearanceKey::new(read, name.clone()))
                })
                .collect();
            (key.clone(), offers)
        })
        .collect()
}

/// The prior-run capability, monomorphized away: `NoPrior` for the
/// single-run entry, a [`RunCtx`] for the full ladder.
trait PriorCtx {
    fn diagnose<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        path: &BTreeSet<RecipeNodeId>,
    ) -> Option<Diagnosis>;
    /// The upstream lanes ([`Diagnosis::Upstream`]; the scope rule is
    /// stated at [`upstream_nodes`]).
    fn upstream<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        minter: RecipeNodeId,
        path: &BTreeSet<RecipeNodeId>,
    ) -> Option<Diagnosis>;
    /// The last-good entry of `name` in the read `site` (none without
    /// a prior run).
    fn tombstone<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        site: crate::VarId,
        name: &StableName,
    ) -> Option<Tombstone>;
    /// The parting rung ([`Diagnosis::Parted`]): with-prior only, since
    /// a parting is between two runs.
    fn parted<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        path: &BTreeSet<RecipeNodeId>,
    ) -> Option<Diagnosis>;
    /// The group-size rung ([`group_resized`]): with-prior only, since
    /// a size CHANGE needs a size to change from.
    fn group_resized<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        at: (crate::VarId, RecipeNodeId),
        name: &StableName,
    ) -> Option<Diagnosis>;
    /// **The operation at which `name`, read at `site`, went**, where
    /// operations passed it on ([`crate::names::VerbatimEdge::Continued`]):
    /// in this run the first above a table that still holds it, else the
    /// one that made it in the last-good run. `None` where neither run
    /// says one.
    fn went_at<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        site: crate::VarId,
        name: &StableName,
    ) -> Option<RecipeNodeId>;
    /// Whether the last-good run's table of the read `site` carries
    /// `name` (none without a prior run).
    fn carried(&self, site: crate::VarId, name: &StableName) -> bool;
}

struct NoPrior;

/// The last-good run — what a with-history diagnosis needs and a
/// single-run resolution does not.
#[derive(Clone, Copy)]
struct Prior<'a, U: Decide + topo::AtRestPolicy> {
    ctx: RunCtx<'a, U>,
}

impl<U: Decide + topo::AtRestPolicy> Prior<'_, U> {
    /// The document the prior run is OF.
    fn doc(&self) -> &Doc<ProfileProgram> {
        self.ctx.doc
    }
}

/// The reads `name` can have come up to `site` through in `run`, `site`
/// first, each with its operation and whether the name denotes something
/// there.
fn passings<T: topo::AtRestPolicy + Decide>(
    run: RunCtx<'_, T>,
    site: crate::VarId,
    name: &StableName,
) -> Vec<(RecipeNodeId, bool)> {
    let held = |read| {
        run.eval
            .table(read)
            .is_some_and(|t| t.denotes(name).is_some())
    };
    let reads = run.doc.passing_reads(site).into_iter();
    reads.map(|(read, op)| (op, held(read))).collect()
}

/// The operation of this run that `name` went at: the one just above the
/// first table, from `site` down, that holds it.
fn lost_at<T: topo::AtRestPolicy + Decide>(
    run: RunCtx<'_, T>,
    site: crate::VarId,
    name: &StableName,
) -> Option<RecipeNodeId> {
    let passings = passings(run, site, name);
    let held = passings.iter().position(|&(_, held)| held)?;
    let (op, _) = *passings.get(held.checked_sub(1)?)?;
    run.doc.continues(op).then_some(op)
}

impl PriorCtx for NoPrior {
    fn went_at<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        site: crate::VarId,
        name: &StableName,
    ) -> Option<RecipeNodeId> {
        lost_at(new, site, name)
    }

    fn carried(&self, _site: crate::VarId, _name: &StableName) -> bool {
        false
    }

    fn diagnose<T: topo::AtRestPolicy + Decide>(
        &self,
        _new: RunCtx<'_, T>,
        _path: &BTreeSet<RecipeNodeId>,
    ) -> Option<Diagnosis> {
        None
    }

    fn upstream<T: topo::AtRestPolicy + Decide>(
        &self,
        _new: RunCtx<'_, T>,
        _minter: RecipeNodeId,
        _path: &BTreeSet<RecipeNodeId>,
    ) -> Option<Diagnosis> {
        None
    }

    fn tombstone<T: topo::AtRestPolicy + Decide>(
        &self,
        _new: RunCtx<'_, T>,
        _site: crate::VarId,
        _name: &StableName,
    ) -> Option<Tombstone> {
        None
    }

    fn parted<T: topo::AtRestPolicy + Decide>(
        &self,
        _new: RunCtx<'_, T>,
        _path: &BTreeSet<RecipeNodeId>,
    ) -> Option<Diagnosis> {
        None
    }

    fn group_resized<T: topo::AtRestPolicy + Decide>(
        &self,
        _new: RunCtx<'_, T>,
        _at: (crate::VarId, RecipeNodeId),
        _name: &StableName,
    ) -> Option<Diagnosis> {
        None
    }
}

impl<U: Decide + topo::AtRestPolicy> Prior<'_, U> {
    /// The LANE TABLE: the three with-history lanes over one node set,
    /// in their fixed order — a recorded flip, then a structural
    /// parameter, then a recipe edit — answering the first evidence
    /// found. Both scopes run exactly this; what differs between them
    /// is the node set and the arm the evidence is wrapped in, and
    /// the path scope's extra rungs ahead of it (the name's own
    /// qualifier vocabulary), which this table deliberately does not
    /// know about: a discriminator's flip at an upstream node
    /// re-qualified some OTHER name.
    fn lanes<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        flips: &FlipSet,
        nodes: &BTreeSet<RecipeNodeId>,
    ) -> Option<Evidence> {
        if let Some((node, f)) = in_id_order(flips.flips_on_nodes(nodes)).into_iter().next() {
            return Some(Evidence::Flip(node, f));
        }
        let ddiff = self.doc().diff(new.doc);
        if let Some((node, param)) =
            structural_param_change(self.doc(), new.doc, &ddiff, Some(nodes))
        {
            return Some(Evidence::Param(node, param));
        }
        if let Some((node, index)) = index_count_change(new.doc, &ddiff, nodes) {
            return Some(Evidence::Index(node, index));
        }
        recipe_edit_change(self.doc(), new.doc, &ddiff, Some(nodes)).map(Evidence::Edit)
    }
}

/// `found` in the order the lanes read evidence: by its node's id, so
/// the node the author placed first answers first — the current and
/// the last-good document are one history, whose ids order as they
/// were minted. Stable, so one node's flips keep their own order.
fn in_id_order<V>(mut found: Vec<(RecipeNodeId, V)>) -> Vec<(RecipeNodeId, V)> {
    found.sort_by_key(|&(id, _)| id);
    found
}

/// One lane's find ([`Prior::lanes`]), before a scope wraps it in the
/// arm that states where it was found.
enum Evidence {
    Flip(RecipeNodeId, VerdictFlip),
    Param(RecipeNodeId, SlotId),
    Index(RecipeNodeId, crate::VarId),
    Edit(RecipeEditRef),
}

impl<U: Decide + topo::AtRestPolicy> PriorCtx for Prior<'_, U> {
    fn went_at<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        site: crate::VarId,
        name: &StableName,
    ) -> Option<RecipeNodeId> {
        lost_at(new, site, name).or_else(|| {
            let made = passings(self.ctx, site, name)
                .into_iter()
                .take_while(|&(_, held)| held)
                .last();
            let (op, _) = made?;
            (self.doc().continues(op) && new.doc.node(op).is_some()).then_some(op)
        })
    }

    fn carried(&self, site: crate::VarId, name: &StableName) -> bool {
        lookup_in(self.ctx.eval, site, name).is_some()
    }

    /// The PATH scope (the scope rule: [`upstream_nodes`]): the lane
    /// table over the nodes the name mentions, answering `PredicateFlip`,
    /// `StructuralParam` or `RecipeEdit`, with the name's own
    /// qualifier vocabulary ahead of it:
    ///
    /// 1. **A recorded discriminator's flip on the path wins** — those
    ///    predicates are the name's OWN qualifier vocabulary, so a
    ///    discriminator flip is definitionally the flip that
    ///    re-qualified the fragment.
    /// 2. The lane table ([`Prior::lanes`]) over the path.
    ///
    /// This is a consumer-side attribution choice — the diff engine
    /// itself stays cause-agnostic and unspecialized.
    fn diagnose<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        path: &BTreeSet<RecipeNodeId>,
    ) -> Option<Diagnosis> {
        let flips = diff_verdicts(self.ctx.eval, new.eval);
        let family = in_id_order(flips.flips_on_nodes(path))
            .into_iter()
            .find(|(_, f)| {
                <crate::names::NameRead as geom_core::decision::Decision>::of(f.predicate)
                    .is_some_and(crate::names::NameRead::discriminates)
            });
        let flip = |f: VerdictFlip| Diagnosis::PredicateFlip {
            predicate: f.predicate,
            from: f.from,
            to: f.to,
        };
        if let Some((_, f)) = family {
            return Some(flip(f));
        }
        Some(match self.lanes(new, &flips, path)? {
            Evidence::Flip(_, f) => flip(f),
            Evidence::Param(node, param) => Diagnosis::StructuralParam { node, param },
            Evidence::Index(node, index) => Diagnosis::IndexCount { node, index },
            Evidence::Edit(edit) => Diagnosis::RecipeEdit { edit },
        })
    }

    /// The UPSTREAM scope ([`upstream_nodes`]): the lane table over the
    /// minting node's ancestors that are not on the path, each find
    /// wrapped in [`Diagnosis::Upstream`] with the node it is at.
    fn upstream<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        minter: RecipeNodeId,
        path: &BTreeSet<RecipeNodeId>,
    ) -> Option<Diagnosis> {
        let nodes = upstream_nodes(self.doc(), new.doc, minter, path);
        let flips = diff_verdicts(self.ctx.eval, new.eval);
        let cause = match self.lanes(new, &flips, &nodes)? {
            Evidence::Flip(at, f) => UpstreamCause::PredicateFlip {
                predicate: f.predicate,
                at,
                from: f.from,
                to: f.to,
            },
            Evidence::Param(node, param) => UpstreamCause::StructuralParam { node, param },
            Evidence::Index(node, index) => UpstreamCause::IndexCount { node, index },
            Evidence::Edit(edit) => UpstreamCause::RecipeEdit { edit },
        };
        Some(Diagnosis::Upstream {
            node: minter,
            cause,
        })
    }

    /// The first node on the path, in id order, whose two runs' branch
    /// parts at a mark ([`vdiff::Parting::Mark`]). A parting of any other
    /// kind, or among the checks, names nothing (N5).
    fn parted<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        path: &BTreeSet<RecipeNodeId>,
    ) -> Option<Diagnosis> {
        path.iter().find_map(|&node| {
            let (site, step) = compare_at(self.ctx.eval, new.eval, node)
                .records?
                .branch
                .mark()?;
            Some(Diagnosis::Parted { node, site, step })
        })
    }

    fn group_resized<T: topo::AtRestPolicy + Decide>(
        &self,
        new: RunCtx<'_, T>,
        at: (crate::VarId, RecipeNodeId),
        name: &StableName,
    ) -> Option<Diagnosis> {
        group_resized(self.ctx.eval, new, at, name)
    }

    fn tombstone<T: topo::AtRestPolicy + Decide>(
        &self,
        _new: RunCtx<'_, T>,
        site: crate::VarId,
        name: &StableName,
    ) -> Option<Tombstone> {
        // The entry the reference had where it is read: the site's
        // table in the last-good run. A line is no row: its last-good
        // entry is the least row on it, as a union reads a cited line
        // (N5, "A cited line").
        let unique = |n: &StableName| match lookup_in(self.ctx.eval, site, n)? {
            (carrier, Entry::Unique(e)) => Some((carrier, *e)),
            _ => None,
        };
        let (carrier, entity) = unique(name).or_else(|| {
            line_rows_in(self.ctx.eval, site, name)
                .iter()
                .find_map(|row| unique(row))
        })?;
        let (node, table) = (carrier.node, carrier.table);
        let Some(body) = table.name_of(&EntityRef {
            body: entity.body,
            key: EntityKey::Body,
        }) else {
            // An Ok value whose table has no body row is an
            // emission-totality violation — the same event
            // hit-testing screams about (`HitTestError::Unnamed`,
            // spec D4). Scream in debug too (review Finding 4);
            // release degrades to no-tombstone (the ghost payload is
            // cosmetic, the resolution verdict is unaffected).
            debug_assert!(
                false,
                "emission totality violation: no body row for {entity:?} at {node:?}"
            );
            return None;
        };
        Some(Tombstone {
            kind: name.kind,
            body: body.clone(),
            patch: MeshPatchKey {
                node,
                entity: carrier.in_value(self.ctx.eval, entity),
            },
        })
    }
}

fn resolve_impl<T: topo::AtRestPolicy + Decide, P: PriorCtx>(
    new: RunCtx<'_, T>,
    prior: P,
    site: crate::VarId,
    name: &StableName,
) -> Result<Resolution, ResolveRefusal> {
    // 0. ReadGone: the site read is not the document's any more, and
    // the evaluation of it holds no table there (an evaluation is of
    // its document, so it holds a read the document does not only
    // where it was assembled by hand).
    if new.eval.read_port(site).is_none()
        && let Some(error) = ResolveError::read_gone(name, site, new.doc)
    {
        return Ok(Resolution::Failed(ResolutionFailure {
            error,
            offers: Vec::new(),
        }));
    }
    // A live read that is no output holding a body — a scalar, a
    // selection, a pose output — has no table to ask: the question is
    // refused, never answered.
    if new.doc.var(site).is_some() && !new.doc.holds_body(site) {
        return Err(ResolveRefusal::ReadNotAnOutput { read: site });
    }
    Ok(resolve_rungs(new, prior, site, name))
}

/// [`resolve_impl`]'s rungs from 1 on, for a site read the document
/// defines as an output.
fn resolve_rungs<T: topo::AtRestPolicy + Decide, P: PriorCtx>(
    new: RunCtx<'_, T>,
    prior: P,
    site: crate::VarId,
    name: &StableName,
) -> Resolution {
    let name = crate::names::resolves_as(name);
    if let Some(table) = new.eval.table(site)
        && let Some((error, marked)) = ResolveError::unmarked(name, new.doc, table)
    {
        return Resolution::Failed(ResolutionFailure {
            error,
            offers: marked.into_iter().collect(),
        });
    }
    // 1. NodeGone: the minting node is not live.
    if let Some(error) = ResolveError::node_gone(name, new.doc) {
        return Resolution::Failed(ResolutionFailure {
            error,
            offers: Vec::new(),
        });
    }
    // A read whose node has no value answers nothing either way.
    if let Some((node, _)) = new.eval.read_port(site)
        && let Err(standing) = new.eval.built(node)
    {
        return Resolution::Indeterminate(ResolveIndeterminate { standing });
    }
    // The name's own rows, in the read's table.
    let here = |n: &StableName| lookup_in(new.eval, site, n);

    // 2. What the name denotes in the table (N4: resolution IS this
    // read).
    match here(name) {
        Some((carrier, Entry::Unique(entity))) => {
            return Resolution::Resolved(Resolved {
                node: carrier.node,
                entity: carrier.in_value(new.eval, *entity),
            });
        }
        Some((carrier, Entry::Tied(ents))) => {
            return Resolution::Failed(ResolutionFailure {
                error: ResolveError::ambiguous(name, carrier.node, ents.len()),
                offers: Vec::new(),
            });
        }
        None => {}
    }

    // 3. A vanished piece's undivided survivor, offered.
    let mut offers = Vec::new();
    // An edge that is in several pieces, or a piece that is gone: the
    // surviving pieces of its line are offered (N5, "A cited line"), the
    // undivided edge among them where it is one row, what else is left
    // of it, under whatever name an operation gave that, and what shares its
    // line under another name.
    if name.kind == EntityKind::Edge
        && let Some(table) = new.eval.table(site)
    {
        let line = crate::names::edge_line(&crate::names::NameRef::new(name.clone()));
        let line = line.name();
        let rows = table.on_line(line).iter().map(|row| row.name());
        let left = [name, line]
            .into_iter()
            .flat_map(|edge| table.stretches_of(edge))
            .filter_map(|edge| table.name_of(edge));
        let faces = |ix, e| {
            let body = new.eval.read_body(site, ix).ok()?.ok()?.body();
            crate::names::shared_lines::beside(body, e)
        };
        let sharing = crate::names::shared_lines::rows_sharing(table, faces, name);
        for row in rows.chain(left).chain(sharing) {
            if matches!(table.lookup(row), Some(Entry::Unique(_))) && !offers.contains(row) {
                offers.push(row.clone());
            }
        }
    }
    if !offers.is_empty() {
        // They are what is left.
    } else if let Some(base) = fragment_base(name)
        // The same collapse for a face piece: the undivided survivor is
        // offered for an explicit `Rebind`, never bound. A `Borders` or
        // `Keeps` tie is a row of the QUALIFIED name, which step 2
        // already answered.
        && matches!(here(&base), Some((_, Entry::Unique(_))))
    {
        offers.push(base);
    }

    let minter = name.node;
    // The operation that decided the name: the one that it went at, for a
    // name that operations passed on, else the one that minted it.
    let decided = prior.went_at(new, site, name).unwrap_or(minter);

    // 4. The minting node's standing decides Vanished vs
    //    Indeterminate.
    if let Err(standing) = new.eval.built(minter) {
        return Resolution::Indeterminate(ResolveIndeterminate { standing });
    }

    // 5. Vanished. N3 structural offers first (merge/unmerge), then
    //    the diagnosis ladder.
    let base = (name.kind == EntityKind::Edge).then(|| fragment_base(name));
    for merged in std::iter::once(name).chain(base.flatten().as_ref()) {
        for offer in merge_offers(new.eval, merged) {
            if !offers.contains(&offer) {
                offers.push(offer);
            }
        }
    }

    // Cascade dominates: an embedded operand name that itself fails
    // to resolve carries the root cause (its own diagnosis chains).
    // A name cited by its line is present while any row lies on it, and
    // so is the line a name resolved here is, when it is one: an edge
    // spelled with no piece qualifier that neither run holds as a row.
    let whole_line = name.kind == EntityKind::Edge
        && *crate::names::edge_line(&crate::names::NameRef::new(name.clone())) == *name
        && !prior.carried(site, name);
    let lines = cited_lines(name, whole_line);
    let is_line = |inner: &StableName| lines.iter().any(|l| core::ptr::eq(*l, inner));
    let left = left_below(new, minter, name, &is_line);
    let cascade = first_vanished(name, |inner| {
        left.iter().any(|l| core::ptr::eq(*l, inner))
            || lookup(new.eval, inner).is_none()
                && !(is_line(inner) && !line_rows(new.eval, inner).is_empty())
                && !retired_into_a_live_merge(new.eval, inner)
    });
    // A sited reference's path runs on to the read's node, through the
    // operations that passed the name on: it left one of their tables (a
    // split piece whose side flipped, a face that a later cut removed).
    let mut path = new.doc.spells(name).nodes;
    path.insert(minter);
    path.extend(new.eval.read_port(site).map(|(node, _)| node));
    let passing = new.doc.passing_reads(site);
    path.extend(
        passing
            .iter()
            .take_while(|&&(_, op)| op != minter)
            .map(|&(_, op)| op),
    );
    let diagnosis = if let Some(through) = cascade {
        Diagnosis::Cascade { through }
    } else {
        prior
            .diagnose(new, &path)
            // The qualifier-delta rung (review Finding 1 ruling), for
            // a face piece the border delta: when the verdict-diff
            // and doc-diff lanes have no evidence — the
            // population-cancel blind spot, or a single-run resolve —
            // the N2 discriminators recorded IN the names themselves
            // are still evidence.
            .or_else(|| border_delta(new.eval, (site, decided), name, |n| prior.carried(site, n)))
            // The upstream scope ([`upstream_nodes`]): below every
            // rung that names a cause ON the path, qualifier delta
            // included, because a path cause decided the name and an
            // upstream one only fed it.
            .or_else(|| prior.upstream(new, decided, &path))
            // The parting rung: below every rung that names a cause,
            // since the log proves where the runs parted and not a turn,
            // and above the group-size rung, which states only the
            // result.
            .or_else(|| prior.parted(new, &path))
            // The group-size rung (`group_resized`'s docs).
            .or_else(|| prior.group_resized(new, (site, decided), name))
            // Every rung above came up empty: no verdict flip, no doc
            // delta, no recorded qualifier delta, no parting at a mark,
            // and no group-size
            // change the rung could state (unchanged, or too large to
            // count).
            // The site is the operation that the name went at, which
            // passed it on until then, and only failing that its maker.
            .unwrap_or_else(|| {
                if decided == minter {
                    Diagnosis::cause_not_in_evidence(name)
                } else {
                    Diagnosis::not_in_evidence_at(decided)
                }
            })
    };
    let last_good = prior.tombstone(new, site, name);
    Resolution::Failed(ResolutionFailure {
        error: ResolveError::Vanished {
            name: name.clone(),
            diagnosis,
            last_good,
        },
        offers,
    })
}

/// The cascade rung's walk: the first name embedded in `name`, in
/// [`walk_names`] order with [`Partners::Cascade`], that `absent` says
/// the current run does not hold.
///
/// The rung blames an OPERAND name, and a name that retired into a
/// merge (N3) is none: it was never a row, so its absence is no
/// vanishing. Two kinds of name are retired. A `Merged` set's
/// constituents are, wherever the set sits, and the walk reads through
/// them without asking ([`Partners::Cascade`]). And a merge over a
/// merged face lists that face's constituents re-wrapped, so beneath a
/// constituent sits a name the inner merge retired, held by a `From`
/// rather than a set; the walk cannot tell it from a row by its shape,
/// so `absent` answers for it from the table, where a live merged row
/// covers it ([`retired_into_a_live_merge`]).
fn first_vanished<'a>(
    name: &'a StableName,
    mut absent: impl FnMut(&'a StableName) -> bool,
) -> Option<StableName> {
    let mut cascade = None;
    walk_names(name, Partners::Cascade, &mut |inner| {
        if cascade.is_none() && absent(inner) {
            cascade = Some(inner.clone());
        }
    });
    cascade
}

/// **The names that `name` cites and its minter's body has not**: where
/// `minter` continues a body, one of that body's names, which other
/// operations can have passed on to it, stands in its maker's table
/// though an operation in between took it. `is_line` says which are cited
/// by their line. By address, as [`cited_lines`]' are.
fn left_below<'n, T: topo::AtRestPolicy + Decide>(
    new: RunCtx<'_, T>,
    minter: RecipeNodeId,
    name: &'n StableName,
    is_line: &impl Fn(&StableName) -> bool,
) -> Vec<&'n StableName> {
    let Some(Some(body)) = new.doc.continued_body(minter) else {
        return Vec::new();
    };
    let body = new.doc.through_sources(body).read;
    let Some(table) = new.eval.table(body) else {
        return Vec::new();
    };
    let mut cited = Vec::new();
    embedded(name, Partners::Cascade, &mut cited);
    cited
        .into_iter()
        .filter(|&(inner, visited)| {
            visited
                && new.doc.brings_up(body, inner.node)
                && table.denotes(inner).is_none()
                && !(is_line(inner) && !table.on_line(inner).is_empty())
                && !table
                    .iter()
                    .any(|(row, _)| crate::names::merged::row_covers(row, inner))
        })
        .map(|(inner, _)| inner)
        .collect()
}

/// Whether a live merged row of `name`'s minting node covers it
/// (`names::merged::row_covers`): the name retired into that merge
/// (N3), so it is no row and did not vanish.
fn retired_into_a_live_merge<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    name: &StableName,
) -> bool {
    eval.named_outputs(name.node)
        .into_iter()
        .filter_map(|var| eval.table(var))
        .any(|table| {
            table
                .iter()
                .any(|(row, _)| crate::names::merged::row_covers(row, name))
        })
}

/// A fragment name's BASE: the name without its trailing `Fragment`
/// qualifier, of either kind — what its group's rows are spelled from.
/// `None` when the name has no fragment tail, or when popping it
/// would leave an empty path (never emitted: a qualifier always
/// follows a parent-bearing segment, N2).
///
/// What the SAME group is called once it stops being multi-fragment,
/// and therefore the current-run counterpart of a vanished piece.
fn fragment_base(name: &StableName) -> Option<StableName> {
    if !matches!(name.path.last(), Some(RoleSeg::Fragment(_))) {
        return None;
    }
    let mut base = name.clone();
    base.path.pop();
    (!base.path.is_empty()).then_some(base)
}

/// **The rows that lie on `line` in the read `site`** (N5, "A cited
/// line"): the edge rows of that read's table whose line it is, in key
/// order. Empty where the read has no table in this run or no row lies
/// on it.
fn line_rows_in<'a, T: topo::AtRestPolicy + Decide>(
    eval: &'a Evaluation<T>,
    site: crate::VarId,
    line: &StableName,
) -> &'a [crate::names::NameRef] {
    eval.table(site).map_or(&[], |table| table.on_line(line))
}

/// **Whether any row lies on `line`** in this run, in any output of
/// `line`'s node: the cascade asks whether an embedded line still
/// stands at all, not where a reference reads it. The first output
/// with rows on it answers.
fn line_rows<'a, T: topo::AtRestPolicy + Decide>(
    eval: &'a Evaluation<T>,
    line: &StableName,
) -> &'a [crate::names::NameRef] {
    eval.named_outputs(line.node)
        .into_iter()
        .filter_map(|var| eval.table(var))
        .map(|table| table.on_line(line))
        .find(|rows| !rows.is_empty())
        .unwrap_or(&[])
}

/// **Every name `name` cites by its line**, at every depth, `name`
/// itself read as a line where `is_line`: a crossing's
/// edges, a band crossing's, a seam vertex's, a `Keeps` entry, the parent an edge piece
/// wraps, and the parent a line wraps in turn (`names::role::edge_line`).
/// By address, so a reader can tell a name in a line position from an
/// equal one elsewhere in the tree.
fn cited_lines(name: &StableName, is_line: bool) -> Vec<&StableName> {
    let mut out: Vec<&StableName> = Vec::new();
    let mut stack: Vec<(&StableName, bool)> = vec![(name, is_line)];
    while let Some((n, is_line)) = stack.pop() {
        let mut lines: Vec<&StableName> = Vec::new();
        let tail = n
            .path
            .iter()
            .rposition(|s| !matches!(s, RoleSeg::Fragment(Qualifier::Ends(_))))
            .map_or(0, |i| i + 1);
        let piece = n.kind == EntityKind::Edge && tail < n.path.len();
        if (piece || is_line) && tail == 1 {
            lines.extend(crate::names::wrapped_edge(&n.path[0]).map(|w| &**w));
        }
        for seg in &n.path {
            match seg {
                RoleSeg::Crossing { edge, .. }
                | RoleSeg::CrossingVertex { edge, .. }
                | RoleSeg::BandCross { edge, .. } => {
                    lines.push(edge);
                }
                RoleSeg::EdgeCrossing(run) => lines.extend(run.iter().map(|l| &*l.line)),
                RoleSeg::Seam { a, b } if n.kind == EntityKind::Vertex => {
                    lines.extend([&**a, &**b]);
                }
                RoleSeg::Fragment(Qualifier::Keeps(kept)) => lines.extend(kept),
                _ => {}
            }
        }
        let mut children = Vec::new();
        embedded(n, Partners::Include, &mut children);
        for (c, _) in children {
            let line = lines.iter().any(|l| core::ptr::eq(*l, c));
            if line {
                out.push(c);
            }
            stack.push((c, line));
        }
    }
    out
}

/// The BORDER-DELTA rung — N5's qualifier-delta rung for a face piece
/// ([`Diagnosis::BorderDelta`]): a vanished piece's name records the
/// divider walls it bordered (`Qualifier::Borders`), and so does every
/// piece its parent is held as now, so the change is readable off the
/// names even when no log recorded it (the population-cancel blind
/// spot, a pruned pair, or no prior run at all).
///
/// The counterpart is a current piece under the same base that still
/// borders at least one of the vanished piece's walls — a piece sharing
/// none is another piece, not this one changed — and that the last-good
/// run did not already publish (`carried`: an untouched sibling is not
/// a counterpart). Among those, it is the one whose wall set differs
/// least from the vanished one's (the size of the symmetric
/// difference). It answers only when that nearest set is unique, and
/// says which walls the vanished piece bordered and that piece does
/// not, and the reverse; no candidate, or two equally near, and the
/// rung declines rather than pick. A group that stopped being divided
/// has no `Borders` sibling left, and a rung below answers it.
fn border_delta<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    (site, minter): (crate::VarId, RecipeNodeId),
    name: &StableName,
    carried: impl Fn(&StableName) -> bool,
) -> Option<Diagnosis> {
    let RoleSeg::Fragment(Qualifier::Borders(was)) = name.path.last()? else {
        return None;
    };
    let base = fragment_base(name)?;
    let was: BTreeSet<&StableName> = was.iter().collect();
    let mut now: BTreeSet<Vec<StableName>> = BTreeSet::new();
    // The site's own table: a sibling piece of another output (a
    // split's other half) is not where this reference reads.
    if let Some(table) = eval.table(site) {
        for (candidate, _) in table.iter() {
            if let Some(RoleSeg::Fragment(Qualifier::Borders(walls))) = candidate.path.last()
                && candidate.kind == name.kind
                && candidate.node == name.node
                && fragment_base(candidate).as_ref() == Some(&base)
                && walls.iter().any(|w| was.contains(w))
                && !carried(candidate)
            {
                now.insert(walls.clone());
            }
        }
    }
    let distance = |walls: &Vec<StableName>| {
        let walls: BTreeSet<&StableName> = walls.iter().collect();
        was.symmetric_difference(&walls).count()
    };
    let nearest = now.iter().map(distance).min()?;
    let mut at = now.iter().filter(|w| distance(w) == nearest);
    let walls = at.next()?;
    if at.next().is_some() {
        return None;
    }
    let walls: BTreeSet<&StableName> = walls.iter().collect();
    Some(Diagnosis::BorderDelta {
        node: minter,
        gone: was.difference(&walls).map(|&w| w.clone()).collect(),
        new: walls.difference(&was).map(|&w| w.clone()).collect(),
    })
}

/// The GROUP-SIZE rung ([`Diagnosis::GroupResized`]): the vanished
/// name's fragment group, counted in the minting node's table in the
/// last-good run and in this one, changed size.
///
/// # Why a fragment name can vanish with no flip
///
/// This is the one statement of it; the sites that need it point
/// here. A face fragment's qualifier exists only while its group has
/// two or more members (N2), and an edge piece's `Ends` while its parent
/// is divided. So a fragment name vanishes whenever its group stops
/// being divided, and that event need flip no discriminator: a
/// `Borders` group that stops being divided leaves no piece whose walls
/// could be compared — the walls still stand where they stood relative
/// to the survivor. What remains in evidence is the count. An edge
/// piece's `Ends` holds no count and a crossing's sense is its own, so a
/// cut elsewhere on its parent leaves the piece's name as it was, and so
/// do the crossings it ends at; a second crossing of the same sense by
/// a face that already crosses the parent ties with the first (N4), so
/// the first's name stays and reads `Ambiguous`; a piece whose own end
/// moves vanishes, and leaves its group's count as it was.
///
/// # What is counted
///
/// The group is the one the minting node's emitter FORMED, read from
/// the record it keeps beside its name table
/// ([`crate::names::FragmentGroups`]) under the name's BASE
/// ([`fragment_base`]): the entities of that node's output that descend
/// from the group's parent by the emitter's own descent, however each
/// is spelled. A member passing
/// through undivided under its upstream name counts, and so does an N3
/// `Merged` face the parent survives in. At a UNION the output is the
/// published body. Its faces, seam edges and vertices are grouped over
/// that body, each group its own members. A non-seam member edge, and a
/// member corner whose copies keep the name a fold step tied them under
/// (`names::groups::Rederived::by_fold`), read the fold instead: a group a fold
/// step formed counts the DISTINCT
/// published entities that descend from its parent within it, the
/// descent followed by entity through every later step: a member a
/// later step swallows counts 0, one it divides counts each piece, and
/// a later merged face holding two pieces counts once. Whichever step
/// spelled the base, the count is that one number. Both records are
/// the MINTING node's own (`name.node`), because the group is what
/// that node's emission divided. A piece a later step re-mints under a
/// seam name of its own (a `Seam` edge zipped along the piece's line)
/// is not the parent's descendant by that descent and is not counted.
///
/// Two TIED parents share one base. The emitter groups by parent
/// ENTITY — a face or an edge by the operand entity it descends from,
/// a seam edge by its two parents' entities, a joined edge by the
/// operand edges it lies along, a split face by its face and side — so
/// each forms its own group, the tie lane gives their members' rows one
/// set of names, and each group is counted on its own: `was` and `now`
/// are one parent's group, never the tie's sum.
///
/// `now == 0` says no entity of the node's output is in that group:
/// none descends from the parent there by the emitter's descent, or — for a split, whose group
/// is a face AND a side — none on that side.
///
/// # When it answers, and when it declines
///
/// It answers when the last-good minting table CARRIED the name — a
/// name the prior run never minted did not vanish by its group
/// changing — and the current count differs. It declines, to the
/// evidence-free fallback, when the name has no fragment tail, when
/// either run has no value at the minting node, when the prior record
/// holds no group under the base, when the groups a tie shares a base
/// among are not all one size (there is then no one parent's count to
/// state), when a union's record cannot be read in its published space
/// or two of one fold step's bases publish as one, when either count
/// does not fit the diagnosis's `u32` (a saturated size could make two
/// different groups read as one), and when the size did NOT change: a
/// group that re-qualified at the same size is a different event, about
/// which the records say nothing.
///
/// # Why it sits last: cause before effect
///
/// Every rung above it that answers names a CAUSE — a recorded flip
/// names a predicate whose verdict changed, the border delta names the
/// walls that moved, the doc-diff lanes
/// name an edit, and [`Diagnosis::Upstream`] names one of those three
/// at a node that fed the name. This rung states an EFFECT, a structural change whose
/// cause the evidence does not hold. When both are present — the bar
/// slid, a predicate flipped, and the group resized as a consequence —
/// the cause is the answer and the resize is its symptom, so this rung
/// runs only once every cause-naming rung has come up empty, and
/// before the fallback, which states nothing at all. Diagnosis-time
/// only; two record reads and, for the cutters ([`group_cutters`]),
/// two table scans; nothing reaches any log.
fn group_resized<U: Decide + topo::AtRestPolicy, T: Decide + topo::AtRestPolicy>(
    prior: &Evaluation<U>,
    RunCtx { eval: new, doc }: RunCtx<'_, T>,
    (site, decided): (crate::VarId, RecipeNodeId),
    name: &StableName,
) -> Option<Diagnosis> {
    let base = fragment_base(name)?;
    // The read whose table the group is counted in: the deciding
    // operation's own, where one passed the name on, else the read the
    // reference is read in. A variable keeps its id across the two runs.
    prior.table(site)?.denotes(name)?;
    let var = doc
        .passing_reads(site)
        .into_iter()
        .find_map(|(read, op)| (op == decided).then_some(read))
        .unwrap_or(site);
    let (prior_table, prior_groups) = (prior.table(var)?, prior.groups(var)?);
    let was = group_reading(prior_groups, &base)?;
    if was.size == 0 {
        return None;
    }
    let (new_table, new_groups) = (new.table(var)?, new.groups(var)?);
    let now = group_reading(new_groups, &base)?;
    (was.size != now.size).then(|| Diagnosis::GroupResized {
        node: decided,
        was: was.size,
        now: now.size,
        cutters: group_cutters(
            prior_table,
            new_table,
            (decided, &base),
            prior_groups.is_folded(),
            was.parents > 1 || now.parents > 1,
        ),
    })
}

/// One run's reading of the groups under a base: one parent's size, and
/// how many parents' groups share the base (more than one is a tie).
struct GroupReading {
    size: u32,
    parents: usize,
}

/// One parent's group size under `base` in one run's record
/// ([`group_resized`]'s count), with the number of groups that share
/// the base: size `0` when no group is recorded there, `None` when the
/// groups sharing the base (a tie's) differ in size, when the record
/// cannot be read, or when the size does not fit the diagnosis's `u32`
/// — the rung declines rather than report a saturated size two
/// different groups would share.
fn group_reading(groups: &crate::names::FragmentGroups, base: &StableName) -> Option<GroupReading> {
    let sizes = groups.sizes(base)?;
    let size = match sizes.as_slice() {
        [] => 0,
        [one, rest @ ..] => {
            if !rest.iter().all(|s| s == one) {
                return None;
            }
            u32::try_from(*one).ok()?
        }
    };
    Some(GroupReading {
        size,
        parents: sizes.len(),
    })
}

/// [`Diagnosis::GroupResized`]'s cutters: the partners of the `Seam`
/// rows spelled on the group's parent at the minting node, in the
/// last-good table and in the current one, and which of them only one
/// table spells ([`GroupCutters`]). A statement about spelled seams: a
/// cutter listed is one whose seam with the parent only one run spells,
/// whether that seam divided the parent or only trimmed it.
///
/// # Which seams are read
///
/// The emitter spells each crossing of the op by the two operand
/// entities that made it (`names::emit_topo`, `name_boolean_edges` and
/// `name_boolean_vertices`): a seam EDGE by two faces, so a face
/// group's parent meets its cutters along seam edges; a seam VERTEX by
/// an edge and the face, edge or vertex it met (a `Crossing`, an
/// `EdgeCrossing` or a `Seam`), so an edge group's parent meets them at
/// seam vertices. So the rows read are the minting node's own rows of
/// the kind one down from the group's — an edge for a face group, a
/// vertex for an edge group — with such a segment one side of which is
/// on the parent, a `Crossing`'s edge being its one side that can be.
/// Such a row is read when it is one such segment with only
/// `Fragment`s after it, however many (the pair is matched, not the
/// row). Any other shape on the parent makes
/// the whole reading [`GroupCutters::SeamUnread`]: a comparison that
/// skipped it could name a cutter gone that was only not read. A face
/// group's seam VERTICES (a cutter's edge piercing the face) are of the
/// wrong kind and never read.
///
/// The parent is read off the group's base, per emitter: a pair
/// boolean's `From(r, p)`, or a union's `From { .. }`, carried
/// `Seam { .. }` line or `Merged(..)` face, with any fold-accumulated
/// `Fragment` tail. A seam's sides are the parents of the faces beside
/// it as the minting node's table names them, in name order (N3), so
/// either side may be the parent, and a side that is the base with only
/// `Fragment`s after it (a later fold step cutting one of the group's
/// own pieces) is on it. The cutter is the other side with ITS
/// `Fragment` tail dropped: a union's trailing fragments are the fold's,
/// not the member's, so a cutter a fold step divided or stopped
/// dividing is the same cutter, and a pair's sides carry none. A
/// `Seam`-headed base is the pair case's `From(r, Seam ..)` — a seam
/// line an earlier step minted, cut by a later step's seam vertices —
/// read the same way. Any other base — a split's `SplitFragment` (its
/// one cutter is the tool, which is no row), a pair boolean's own seam
/// chain (pieces of one crossing, not pieces a seam divided) or merged
/// face — is [`GroupCutters::NotSeamBounded`].
///
/// # When it names none
///
/// When the groups a tie shares the base among are more than one, in
/// either run ([`GroupCutters::TiedParents`]): the seam lanes spell a
/// crossing on the parent's NAME, which the tie shares, so which
/// parent's group a seam bounds is not on record. When the last-good
/// table spells no seam on the parent at all
/// ([`GroupCutters::NoSeamOnRecord`]): comparing an empty prior read
/// would state "the same cutters" on no evidence. And when a seam row
/// on the parent has a shape the reading does not follow
/// ([`GroupCutters::SeamUnread`]).
///
/// # What it does not see
///
/// A cutter VERTEX the kernel fuses onto the parent edge
/// (`vertex_merges`: a touch, not a crossing) is spelled as the pass-down
/// vertex it fused into, not as a `Seam` row, so a contact that went
/// from a crossing to a touch reads as the cutter gone. Telling the two
/// apart needs the body, which this reading does not consult.
fn group_cutters(
    prior_table: &crate::names::NameTable,
    new_table: &crate::names::NameTable,
    (decided, base): (RecipeNodeId, &StableName),
    union: bool,
    tied: bool,
) -> GroupCutters {
    let Some(parent) = SeamParent::of(decided, base, union) else {
        return GroupCutters::NotSeamBounded;
    };
    if tied {
        return GroupCutters::TiedParents;
    }
    let Some(before) = parent.cutters(base, prior_table) else {
        return GroupCutters::SeamUnread;
    };
    if before.is_empty() {
        return GroupCutters::NoSeamOnRecord;
    }
    let Some(after) = parent.cutters(base, new_table) else {
        return GroupCutters::SeamUnread;
    };
    GroupCutters::Read {
        gone: before.difference(&after).cloned().collect(),
        new: after.difference(&before).cloned().collect(),
    }
}

/// A group's parent, as the `Seam` rows of the operation that divided it
/// cite it ([`group_cutters`]).
struct SeamParent {
    /// That operation.
    at: RecipeNodeId,
}

impl SeamParent {
    fn of(at: RecipeNodeId, base: &StableName, union: bool) -> Option<Self> {
        // A face is divided by seam edges, an edge by seam vertices;
        // nothing divides a vertex or a body.
        if !matches!(base.kind, EntityKind::Face | EntityKind::Edge) {
            return None;
        }
        // A parent of the body that the operation continues is cited by
        // its own name, whatever minted it.
        if base.node != at {
            return Some(Self { at });
        }
        let head = &base.path[..fragment_tail_start(&base.path)];
        match (union, head) {
            (false, [RoleSeg::From { .. }]) if head.len() == base.path.len() => Some(Self { at }),
            (true, [RoleSeg::From { .. } | RoleSeg::Seam { .. } | RoleSeg::Merged(_)]) => {
                Some(Self { at })
            }
            _ => None,
        }
    }

    /// Whether `side`, one side of a seam, is on the parent of the group
    /// `base` names: the base, or the base with only `Fragment`s after it.
    fn holds(&self, base: &StableName, side: &StableName) -> bool {
        side.node == base.node
            && side.kind == base.kind
            && side.path.len() >= base.path.len()
            && side.path[..base.path.len()] == base.path[..]
            && fragment_tail_start(&side.path[base.path.len()..]) == 0
    }

    /// The cutter across a seam whose sides are `(a, b)`, or `None` when
    /// neither side is on the parent.
    fn across<'n>(
        &self,
        base: &StableName,
        a: &'n StableName,
        b: &'n StableName,
    ) -> Option<&'n StableName> {
        if self.holds(base, a) {
            Some(b)
        } else if self.holds(base, b) {
            Some(a)
        } else {
            None
        }
    }

    /// A cutter as the two runs are compared on it: its `Fragment` tail
    /// dropped.
    fn normalized(&self, cutter: &StableName) -> StableName {
        let mut c = cutter.clone();
        c.path.truncate(fragment_tail_start(&c.path));
        c
    }

    /// The cutters `table` spells a seam with the parent of the group
    /// `base` names against, or `None` when a seam row on the parent has
    /// a shape this reading does not follow.
    fn cutters(
        &self,
        base: &StableName,
        table: &crate::names::NameTable,
    ) -> Option<BTreeSet<StableName>> {
        let seam_kind = match base.kind {
            EntityKind::Face => EntityKind::Edge,
            _ => EntityKind::Vertex,
        };
        let mut out = BTreeSet::new();
        for (row, _) in table.iter() {
            if row.node != self.at || row.kind != seam_kind {
                continue;
            }
            let on_parent = row
                .path
                .iter()
                .any(|seg| !self.cut_by(base, seg).is_empty());
            if !on_parent {
                continue;
            }
            let (head, tail) = row.path.split_first()?;
            if fragment_tail_start(tail) != 0 {
                return None;
            }
            let cut = self.cut_by(base, head);
            if cut.is_empty() {
                return None;
            }
            out.extend(cut.into_iter().map(|c| self.normalized(c)));
        }
        Some(out)
    }

    /// The cutters across seam segment `seg` from the parent: across a
    /// `Seam`'s sides ([`SeamParent::across`]), every other line of an
    /// `EdgeCrossing` run one of whose lines is on the parent, and a
    /// `Crossing`'s face where its edge is on the parent; none for a
    /// segment of any other shape, or one not on the parent.
    fn cut_by<'n>(&self, base: &StableName, seg: &'n RoleSeg) -> Vec<&'n StableName> {
        match seg {
            RoleSeg::Seam { a, b } => self.across(base, a, b).into_iter().collect(),
            RoleSeg::EdgeCrossing(run) => {
                let Some(on) = run.iter().position(|l| self.holds(base, &l.line)) else {
                    return Vec::new();
                };
                run.iter()
                    .enumerate()
                    .filter(|&(i, _)| i != on)
                    .map(|(_, l)| &*l.line)
                    .collect()
            }
            RoleSeg::Crossing {
                edge,
                face,
                sense: _,
            } => self
                .holds(base, edge)
                .then_some(&**face)
                .into_iter()
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// Every Ok table of an evaluation, with its node, in EVALUATION
/// ORDER — the one scan this module resolves, offers and diagnoses
/// through.
///
/// The order is the determinism every consumer here leans on: "the
/// first carrying node wins", "the first honest evidence wins" and
/// the deterministic order of an offer list are all this iterator's
/// order and not four independent claims. Nodes that failed or were
/// never evaluated carry no table and are skipped — a resolution
/// reads what the run actually built.
fn tables<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
) -> impl Iterator<Item = Carrier<'_>> {
    // Each node's outputs in port order: a name is scoped by the
    // variable that holds its body (N1), so a split is two tables.
    eval.order.iter().flat_map(move |&id| {
        eval.named_outputs(id).into_iter().filter_map(move |var| {
            let (_, port) = eval.read_port(var)?;
            Some(Carrier {
                node: id,
                port,
                table: eval.table(var)?,
            })
        })
    })
}

/// One output's table as the resolution ladder reads it: the node, and
/// the port whose table it is, so an entity in it is said in the
/// node's value ([`Carrier::in_value`]).
#[derive(Clone, Copy)]
struct Carrier<'a> {
    node: RecipeNodeId,
    port: u8,
    table: &'a crate::names::NameTable,
}

impl Carrier<'_> {
    /// `entity` of this table, one of `eval`'s, as the node's value holds
    /// it: at its body's output-body index
    /// ([`Evaluation::output_index`]).
    fn in_value<T: topo::AtRestPolicy + Decide>(
        self,
        eval: &Evaluation<T>,
        entity: EntityRef,
    ) -> EntityRef {
        let body = eval
            .output_var(self.node, self.port)
            .and_then(|var| eval.output_index(var, entity.body))
            .unwrap_or_else(|| unreachable!("{:?} has a table, so it evaluated", self.node));
        EntityRef {
            body,
            key: entity.key,
        }
    }
}

/// The first (evaluation-order) Ok table carrying `name`.
fn lookup<'a, T: topo::AtRestPolicy + Decide>(
    eval: &'a Evaluation<T>,
    name: &StableName,
) -> Option<(Carrier<'a>, &'a Entry)> {
    tables(eval).find_map(|carrier| carrier.table.lookup(name).map(|entry| (carrier, entry)))
}

/// What a reference to `name` denotes in the one table of the read
/// `read` ([`crate::names::NameTable::denotes`]).
fn lookup_in<'a, T: topo::AtRestPolicy + Decide>(
    eval: &'a Evaluation<T>,
    read: crate::VarId,
    name: &StableName,
) -> Option<(Carrier<'a>, &'a Entry)> {
    let (node, port) = eval.read_port(read)?;
    let table = eval.table(read)?;
    table
        .denotes(name)
        .map(|entry| (Carrier { node, port, table }, entry))
}

/// N3's structural offers: the merged name a retired constituent
/// entered (scan for `Merged` rows containing `name`), or a vanished
/// merged name's own constituents.
///
/// # Why this reads one level and [`rebind_suggestions`] reads all
///
/// An OFFER is a name the user can rebind TO, so it has to be a name
/// that resolves — which is what fixes the depth here, and fixes it
/// differently for the two halves:
///
/// - **Unmerge.** The constituents of `name`'s own top-level `Merged`
///   segment are the names the merge retired; when the merge stops
///   happening they are live again, exactly as spelled. A merge nested
///   DEEPER — inside `From(r, m)`, where `m` is the merged row — is not
///   dropped by this scan, it is RE-POINTED: an embedded operand name
///   that does not itself resolve makes the whole resolution a
///   `Cascade { through: m }`, which names `m` as the root cause, and
///   resolving `m` runs this function with the `Merged` segment at ITS
///   top level. So the deep case is answered where it is answerable,
///   one name up, and answered with names that resolve — which is what
///   a scan through `From(r, m)` could not do, since the offer it would
///   collect is the bare constituent and the name that would be live
///   is `From(r, x)`.
/// - **Merge.** A retired name's merged row is offered from the table
///   that HOLDS it: a live `Merged` row whose flat set COVERS the name
///   (`names::merged::covers`). A constituent is covered outright. A
///   merged face that a WIDER merge consumed — the inner row of a
///   boolean over a boolean, carried into the outer as
///   `From(r, Merged(cs))` and never itself a constituent, since
///   the outer row lists `cs`'s faces re-wrapped — is covered by that
///   outer row, because every face it stood for is in the set. The
///   row is found whole and at its own depth; a candidate that merely
///   embeds it deeper (a seam across it) needs no separate offer, the
///   row itself still resolving at the node whose table minted it.
///   An edge set covers its edges the same way, and a PIECE of one of
///   them (a rim piece a join retired) is offered every set that lists
///   the edge it was a piece of. A rim that only partly overlaps a set's
///   edge is listed too, so the offers can include a set whose edge holds
///   another stretch of the rim rather than this piece; the offer is a
///   candidate for an explicit `Rebind`, never a binding.
/// - **Runs.** A sweep's run wall holds its pieces' walls the same way
///   (`names::merged::constituents`, the one view): a wall a station
///   joined into a run is offered the run wall that covers it, and a
///   run wall an edit broke is offered the live walls that cover its
///   pieces.
/// - **A side of a face's own loop, divided.** Its wall is said by its
///   edge's line until the face holds two parts of that edge, and then
///   each by its part's ends: either way the walls over the parts of one
///   line are offered for each other.
///
/// [`rebind_suggestions`] answers a different question — every
/// derivation WRAPPING a name, so a paint can follow the entity
/// forward — and every answer it gives is a whole table row, so
/// depth costs it nothing.
fn merge_offers<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    name: &StableName,
) -> Vec<StableName> {
    let rows: Vec<&StableName> = tables(eval)
        .flat_map(|carrier| carrier.table.iter().map(|(candidate, _)| candidate))
        .collect();
    crate::names::merged::offers(name, rows.iter().copied())
}

/// Rebind suggestions for a vanished-or-gapped name (spec D9's
/// suggestion ladder, general form): every SAME-KIND name in the
/// evaluation whose derivation STRUCTURALLY wraps `name` (embeds it
/// as an operand name at any depth — `From(r, x)`, `Instance{of: x}`,
/// seams, fragments of it), deterministically ordered (first carrying
/// node, then name order). These are SUGGESTIONS for an explicit
/// `Rebind` — nothing follows automatically (the ratified EMPTY
/// policy menu).
///
/// Two exclusions (review Finding 2): a name that merely MENTIONS
/// `name` as a discriminator PARTNER (a `Borders` wall, a slit's or
/// crossing's band) is not a derivation of
/// it — partners are the references fragments are classified
/// against, so painting a cutter wall must not suggest the other
/// body's fragments ([`walk_names`] with [`Partners::Skip`]); and
/// cross-kind candidates are excluded because `Rebind` itself
/// refuses them ([`crate::edit::EditError::RebindKindMismatch`]) —
/// offering un-rebindable names is not ergonomics.
pub fn rebind_suggestions<T: topo::AtRestPolicy + Decide>(
    eval: &Evaluation<T>,
    name: &StableName,
) -> Vec<StableName> {
    let mut out: Vec<StableName> = Vec::new();
    for Carrier { table, .. } in tables(eval) {
        for (candidate, _) in table.iter() {
            if candidate == name || candidate.kind != name.kind || out.contains(candidate) {
                continue;
            }
            let mut wraps = false;
            walk_names(candidate, Partners::Skip, &mut |inner| {
                if inner == name {
                    wraps = true;
                }
            });
            // A set-holding row wraps every face it holds, and so wraps
            // a merged face those faces came from, or a wall of fewer
            // of its pieces: its set covers it
            // (`names::merged::row_covers`) though no segment embeds
            // it.
            wraps |= crate::names::merged::row_covers(candidate, name);
            if wraps {
                out.push(candidate.clone());
            }
        }
    }
    out
}

/// Name-level edit-time validation (PR 3's R6 obligation, landed
/// here): [`crate::edit::apply`] upgraded with resolution of the
/// edit's recorded [`StableName`]s against `eval`'s tables WHEN THEY
/// ARE EVALUABLE — a name whose minting node has an Ok value in
/// `eval` must be carried by some table (unique or tied; a tie is
/// recordable intent, refused only at reference-resolution time).
/// The documented carve-out for forward references stands: names
/// whose nodes are unevaluated, failed, or poisoned in `eval` are
/// not checkable here and defer to evaluation-time resolution.
///
/// Checked sites: every payload name an `InsertNode` carries
/// ([`crate::node::Node::payload_names`] is the list), every name a
/// selection it or a `SetParam` authors carries, and `Rebind`'s target. Every other
/// edit validates exactly as [`crate::edit::apply`] — including the
/// four appearance edits, which DO carry a name: theirs resolves at
/// evaluation, into a typed [`crate::appearance::AppearanceLoss`].
/// `Rebind`'s SOURCE is deliberately unchecked too: it is the
/// stranded name being repaired.
///
/// `eval` must be an evaluation OF `doc`: the tables this door reads
/// are the evaluation's, and node ids are minted per document, so an
/// evaluation of a twin recipe satisfies the carve-out on every name
/// and answers out of the wrong tables. The pairing goes through
/// [`crate::ident::mispaired`], the one predicate the pair doors
/// share, before any name is read.
///
/// # Errors
///
/// [`crate::edit::EditError::EvaluationOfAnotherDocument`] for a
/// mispaired `eval`;
/// [`crate::edit::EditError::NameUnresolvedInEvaluation`] on a
/// checkable-but-absent name; otherwise whatever [`crate::edit::apply`]
/// returns.
pub fn apply_with_names<T: topo::AtRestPolicy + Decide>(
    doc: &Doc<ProfileProgram>,
    edit: &crate::edit::DocEdit<ProfileProgram>,
    eval: &Evaluation<T>,
    tol: Tol,
) -> Result<crate::edit::Applied<ProfileProgram>, crate::edit::EditError> {
    use crate::edit::{DocEdit, EditError};
    // The pairing, before any name is read (why: this fn's docs).
    if let Some(m) = crate::ident::mispaired(doc.id(), eval.document) {
        return Err(m.into());
    }
    let mut names: Vec<&StableName> = Vec::new();
    // EXHAUSTIVE on purpose (the `walk_names` rule): the three groups
    // below are the doc's checked/unchecked split, and a future
    // `DocEdit` variant must join one of them or the compile breaks.
    // A wildcard here would enrol a new name-carrying edit in the
    // unchecked group silently, which is the one outcome the split is
    // there to prevent.
    let sited = |(_, name): (&crate::BodyRead<crate::Formula>, _)| name;
    match edit {
        DocEdit::InsertNode { node, .. } => {
            names.extend(node.payload_names());
            names.extend(node.selected_names().into_iter().map(sited));
        }
        DocEdit::SetParam {
            value: crate::SlotValue::Read(read),
            ..
        } => names.extend(read.parts().0.selected_names().into_iter().map(sited)),
        DocEdit::SetLoftSections { first, then, .. } => {
            names.extend(first.selected_names().into_iter().map(sited));
            for section in then {
                names.extend(section.profile.selected_names().into_iter().map(sited));
            }
        }
        DocEdit::SetDrawnOn { on: Some(on), .. } => {
            names.extend(on.frame.selected_names().into_iter().map(sited));
            for face in &on.faces {
                names.extend(face.selected_names().into_iter().map(sited));
            }
        }
        DocEdit::SetShellOpen { open, .. } => {
            if let Some(opening) = open.opening() {
                names.extend(opening.faces.selected_names().into_iter().map(sited));
            }
        }
        DocEdit::Rebind { to, .. } => names.push(to),
        DocEdit::AddConstraint { mate, .. } => {
            names.extend(mate.on.read.selected_names().into_iter().map(sited));
            names.extend(mate.to.read.selected_names().into_iter().map(sited));
        }
        DocEdit::SetConstraints { constraints, .. } => {
            for (_, read) in constraints.iter().flat_map(crate::mate::Constraint::reads) {
                names.extend(read.selected_names().into_iter().map(sited));
            }
        }
        // Name-carrying and deliberately unchecked here: an appearance
        // name resolves at evaluation, where a miss is a typed
        // `AppearanceLoss` rather than a silent drop, and clearing is
        // the repair path for a name that no longer resolves at all.
        // (`Rebind`'s `from` is the same carve-out, in the arm above:
        // it is the stranded name being repaired.)
        DocEdit::SetAppearance { .. }
        | DocEdit::ClearAppearance { .. }
        | DocEdit::SetAppearanceMeta { .. }
        | DocEdit::ClearAppearanceMeta { .. } => {}
        // Carry no `StableName` at all.
        DocEdit::DeleteNode { .. }
        | DocEdit::SetDrawnOn { on: None, .. }
        // A list of node ids carries no name.
        | DocEdit::SetMembers { .. }
        // A program and its step ids carry no name, and the door
        // rewrites none of the document's.
        | DocEdit::SetProgram { .. }
        | DocEdit::SetParam { .. }
        | DocEdit::SetStructuralParam { .. }
        | DocEdit::SetExpression { .. }
        | DocEdit::DeclareVar { .. }
        | DocEdit::DefineVar { .. }
        | DocEdit::SetVarValue { .. }
        | DocEdit::SetVarUnit { .. }
        | DocEdit::SetVarDistribution { .. }
        | DocEdit::RenameVar { .. }
        | DocEdit::DeleteVar { .. }
        | DocEdit::ReWitness { .. }
        | DocEdit::ReWitnessBulk { .. }
        | DocEdit::SetTolerance { .. }
        | DocEdit::RemoveConstraint { .. }
        | DocEdit::RemoveConstraints { .. }
        | DocEdit::SetLabel { .. }
        | DocEdit::SetBoundShape { .. }
        | DocEdit::SetProduct { .. }
        | DocEdit::SetYields { .. }
        | DocEdit::UpdateReference { .. } => {}
    }
    for name in names {
        // Checkable = the minting node evaluated Ok. (Node existence
        // itself is apply's own door.) A piece of the copy that it marks
        // has names that no output's table holds, since the copy's own keys
        // them by the piece; a pick reads them.
        let of_a_piece = || {
            let pieces = (eval.value(name.node)).and_then(|value| value.carry.pieces.as_ref());
            pieces.is_some_and(|pieces| pieces.names(name))
        };
        if eval.built(name.node).is_ok() && lookup(eval, name).is_none() && !of_a_piece() {
            return Err(EditError::NameUnresolvedInEvaluation {
                name: doc.spoken_name(name),
            });
        }
    }
    crate::edit::apply(doc, edit, tol)
}

/// The UPSTREAM node set of a name minted at `node`, and THE SCOPE
/// RULE of the with-history lanes, stated here once.
///
/// The lanes read two scopes, in order. The PATH is
/// the nodes the name mentions (N1), a part's levels aside; evidence
/// there is a cause that DECIDED the name, answered as
/// `PredicateFlip`, `StructuralParam` or `RecipeEdit`, whose sentences
/// say "on the derivation path". UPSTREAM is this set: every node
/// that is a strict ancestor of `node` in the last-good document OR
/// in the current one, each walked within its own document, minus the
/// path; evidence there FED the name without deciding it, answered as
/// [`Diagnosis::Upstream`], whose sentence says so. A node in neither
/// set is never read — no edit there reaches this name in either run.
///
/// The two documents are walked separately and then united, never
/// walked together: a chain that crosses from an old edge to a new
/// one reaches nodes that fed the minting node in NEITHER run.
fn upstream_nodes(
    old: &Doc<ProfileProgram>,
    new: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    path: &BTreeSet<RecipeNodeId>,
) -> BTreeSet<RecipeNodeId> {
    let mut nodes = crate::doc::strict_ancestors(old, node);
    nodes.append(&mut crate::doc::strict_ancestors(new, node));
    nodes.retain(|n| !path.contains(n));
    nodes
}

/// Whether a name walk visits discriminator PARTNERS: a `Borders`
/// qualifier's walls, the `band` of a [`RoleSeg::BandCross`] or
/// [`RoleSeg::BandSlit`], and a crossing's [`Sense::Through`] things. Partners are discrimination references — an
/// edit at a partner's node can re-qualify the name (N7 localization),
/// but the name is not DERIVED from the partner (suggestions must not
/// offer the other body's fragments for a painted cutter wall — review
/// Finding 2 — nor a band's slit for one of its rim edges).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Partners {
    /// Visit partner names (localization).
    Include,
    /// Visit a band, and not a piece's walls or a sense's things
    /// (cascade): each is cited by its whole name, which no table holds
    /// once it is itself cut, so one that does not resolve is no
    /// vanished operand; a change of walls is the border delta's to
    /// state. A
    /// `Merged` set's constituents are read through and not visited:
    /// each retired into the merge (N3), so none is an operand
    /// ([`first_vanished`] states the rest of that rule).
    Cascade,
    /// Skip partner positions (structural embedding only).
    Skip,
}

/// Visits every name embedded in `name`'s role path, at every depth,
/// in path order (operand names, seam pairs, pattern masters, merged
/// constituents unless `partners` is [`Partners::Cascade`], which reads
/// through them — and discriminator partners iff `partners` says so).
/// [`embedded`]'s match is EXHAUSTIVE on purpose, field by field: a
/// future [`RoleSeg`] or [`Qualifier`] variant or field embedding names
/// must be classified here or the compile breaks — or, if it embeds no name,
/// added to [`crate::names::name_free_seg`], which is the one place
/// that answer is written for every match that shares it.
/// (Review Finding 7 — no fail-quiet wildcard.)
///
/// The walk keeps the names still to visit on its own stack: a name
/// nests as deep as its derivation, with no bound.
fn walk_names<'a>(name: &'a StableName, partners: Partners, f: &mut impl FnMut(&'a StableName)) {
    let mut names = Vec::new();
    embedded(name, partners, &mut names);
    names.reverse();
    while let Some((n, visited)) = names.pop() {
        if visited {
            f(n);
        }
        let deeper = names.len();
        embedded(n, partners, &mut names);
        if let Some(held) = names.get_mut(deeper..) {
            held.reverse();
        }
    }
}

/// The names [`walk_names`] reaches one level down from `name`, in path
/// order, each with whether the walk visits it or only reads through it
/// to the names below.
fn embedded<'a>(name: &'a StableName, partners: Partners, f: &mut Vec<(&'a StableName, bool)>) {
    fn visit<'a>(n: &'a StableName, _: Partners, f: &mut Vec<(&'a StableName, bool)>) {
        f.push((n, true));
    }
    for seg in &name.path {
        match seg {
            // Structural embeddings: the entity derives from these.
            RoleSeg::From { of: n, read: _ }
            | RoleSeg::SectionEdge { face: n }
            | RoleSeg::SplitFragment { parent: n }
            | RoleSeg::OnToolVertex { of: n }
            | RoleSeg::Member { of: n, at: _ }
            // A conventional vertex is its closed edge's.
            | RoleSeg::ConventionalVertex(n)
            // The fillet vocabulary (M6-5): every argument is the
            // SOURCE entity the blend was born for — derivation, not
            // discrimination.
            | RoleSeg::BlendFace(n)
            | RoleSeg::CornerFace(n)
            | RoleSeg::Mitre { vertex: n }
            | RoleSeg::TurnFoot { vertex: n }
            | RoleSeg::BandSection { vertex: n }
            | RoleSeg::BandTrim { edge: n, support: _ }
            | RoleSeg::BandFoot(n)
            | RoleSeg::BandCut(n)
            // The shell vocabulary: each argument is the SOURCE entity
            // the twin or rim was born for — derivation, not
            // discrimination (a hole rim's index discriminates, and is
            // not a name).
            | RoleSeg::Inner(n)
            | RoleSeg::Rim(n)
            | RoleSeg::HoleRim { of: n, hole: _ } => visit(n, partners, f),
            RoleSeg::TrimEdge {
                edge: a,
                support: b,
            }
            | RoleSeg::FootVertex {
                vertex: a,
                support: b,
            }
            | RoleSeg::EndArc {
                vertex: a,
                edge: b,
            }
            | RoleSeg::HostFoot {
                vertex: a,
                edge: b,
            }
            | RoleSeg::RimCrossing {
                edge: a,
                hollow: b,
                enters: _,
            } => {
                visit(a, partners, f);
                visit(b, partners, f);
            }
            RoleSeg::BandFace(names) | RoleSeg::RimStrip(names) | RoleSeg::WallEnd(names) => {
                for n in names {
                    visit(n, partners, f);
                }
            }
            // The source edge is derivation; the band is a
            // DISCRIMINATOR — it says which of the bands on that edge
            // made the entity, and the entity does not replace any of
            // the band's rim edges — so it is a partner position.
            RoleSeg::BandCross { edge, band, .. } | RoleSeg::BandSlit { edge, band } => {
                visit(edge, partners, f);
                if partners != Partners::Skip {
                    for n in band {
                        visit(n, partners, f);
                    }
                }
                if let RoleSeg::BandCross { sense, .. } = seg {
                    sense_partners(sense, partners, f);
                }
            }
            RoleSeg::Seam { a, b } => {
                visit(a, partners, f);
                visit(b, partners, f);
            }
            RoleSeg::CrossingVertex { edge, sense } => {
                visit(edge, partners, f);
                sense_partners(sense, partners, f);
            }
            RoleSeg::Crossing { edge, face, sense } => {
                visit(edge, partners, f);
                visit(face, partners, f);
                sense_partners(sense, partners, f);
            }
            RoleSeg::EdgeCrossing(run) => {
                for crate::names::RunLine { line, sense } in run {
                    visit(line, partners, f);
                    sense_partners(sense, partners, f);
                }
            }
            RoleSeg::Merged(names) => {
                let visited = partners != Partners::Cascade;
                f.extend(names.iter().map(|n| (n, visited)));
            }
            // Discrimination references, not derivation.
            RoleSeg::Fragment(q) => match q {
                Qualifier::Borders(walls) | Qualifier::Keeps(walls) | Qualifier::Ends(walls) => {
                    if partners == Partners::Include {
                        for n in walls {
                            visit(n, partners, f);
                        }
                    }
                }
            },
            // A side of a face's own loop, cited as a line as a crossing
            // cites the edge it is on: what is swept from it derives from
            // it.
            locator_seg!() => {
                seg.each_locator(&mut |at| at.each_name(&mut |n| visit(n, partners, f)));
            }
            // What stands under an instance's mark is its part's, spelled in
            // the part's ids: no name of this document's, whose tables would
            // answer for another entity.
            RoleSeg::OfPart(_) | name_free_seg!() => {}
        }
    }
}

/// A crossing's sense's things: partners, since they say which way the
/// crossing runs and not what it derives from.
fn sense_partners<'a>(sense: &'a Sense, partners: Partners, f: &mut Vec<(&'a StableName, bool)>) {
    match sense {
        Sense::Through { entering } => {
            if partners == Partners::Include {
                f.extend(entering.iter().map(|n| (&**n, true)));
            }
        }
        Sense::Enters | Sense::Leaves | Sense::Outside | Sense::Inside => {}
    }
}

/// [`walk_names`] with partners included — the localization walk (N7:
/// a flip at a partner node re-qualifies the name).
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn for_each_inner<'a>(name: &'a StableName, f: &mut impl FnMut(&'a StableName)) {
    walk_names(name, Partners::Include, f);
}

/// The first structural-parameter change, restricted to `path` when
/// given: a path node whose Count-typed slot expression changed
/// bitwise, or whose Count slot references a Count doc-param that
/// changed.
fn structural_param_change(
    old: &Doc<ProfileProgram>,
    new: &Doc<ProfileProgram>,
    ddiff: &crate::diff::DocDiff,
    path: Option<&BTreeSet<RecipeNodeId>>,
) -> Option<(RecipeNodeId, SlotId)> {
    let changed_vars = &ddiff.vars;
    // In document order: a node both runs hold is in `new`'s order.
    let candidates: Vec<RecipeNodeId> = new
        .ids()
        .iter()
        .copied()
        .filter(|id| path.is_none_or(|p| p.contains(id)))
        .collect();
    for id in candidates {
        let (Some(a), Some(b)) = (old.node(id), new.node(id)) else {
            continue;
        };
        for slot in b.own_slots() {
            if !slot.is_structural() {
                continue;
            }
            let (ea, eb) = (a.expr(slot), b.expr(slot));
            if ea != eb {
                return Some((id, slot));
            }
            // A changed Count variable the slot reads, directly or
            // through a definition (`DocDiff::vars` closes over them).
            if eb.is_some_and(|var| changed_vars.contains(var)) {
                return Some((id, slot));
            }
        }
    }
    None
}

/// The first node of `path`, in document order, repeated over an index
/// whose definition changed, with that index (D10 `[repetition]`: a
/// count is an index's, not a node's slot). The node's own payload is
/// unchanged by it, so this is no recipe edit of the node.
fn index_count_change(
    new: &Doc<ProfileProgram>,
    ddiff: &crate::diff::DocDiff,
    path: &BTreeSet<RecipeNodeId>,
) -> Option<(RecipeNodeId, crate::VarId)> {
    new.ids()
        .iter()
        .copied()
        .filter(|id| path.contains(id))
        .find_map(|id| {
            let reached = new.node_reach(id);
            let index = reached
                .chain()?
                .iter()
                .copied()
                .find(|index| ddiff.vars.contains(index))?;
            Some((id, index))
        })
}

/// The first recipe edit touching the (optionally restricted) node
/// set, as a [`RecipeEditRef`]. A `Changed` node whose delta is
/// confined to CONTINUOUS slot expressions is NOT a recipe edit —
/// that is parameter motion, N7's site (i)/(ii) vocabulary (its
/// effects surface as verdict flips or structural-parameter
/// diagnoses), never site (iii).
fn recipe_edit_change(
    old: &Doc<ProfileProgram>,
    new: &Doc<ProfileProgram>,
    ddiff: &crate::diff::DocDiff,
    path: Option<&BTreeSet<RecipeNodeId>>,
) -> Option<RecipeEditRef> {
    for change in &ddiff.nodes {
        let (node, edit) = match *change {
            NodeChange::Added(n) => (n, RecipeEditRef::NodeInserted { node: n }),
            NodeChange::Removed(n) => (n, RecipeEditRef::NodeDeleted { node: n }),
            NodeChange::Changed(n) => {
                if let (Some(a), Some(b)) = (old.node(n), new.node(n))
                    && continuous_only_change(a, b)
                {
                    continue;
                }
                (n, RecipeEditRef::NodeChanged { node: n })
            }
        };
        if path.is_none_or(|p| p.contains(&node)) {
            return Some(edit);
        }
    }
    None
}

/// Whether two payloads differ ONLY in continuous slot expressions and
/// the points a program's steps read (checked by copying the new ones
/// over the old payload and comparing bitwise).
fn continuous_only_change(
    old: &crate::node::Node<ProfileProgram>,
    new: &crate::node::Node<ProfileProgram>,
) -> bool {
    let mut patched = old.clone();
    for slot in new.own_slots() {
        if slot.is_structural() {
            continue;
        }
        let (Some(dst), Some(src)) = (patched.expr_mut(slot), new.expr(slot)) else {
            return false; // slot sets disagree: structural change
        };
        *dst = *src;
    }
    if let (Node::Profile(dst) | Node::Path(dst), Node::Profile(src) | Node::Path(src)) =
        (&mut patched, new)
    {
        let points: BTreeMap<_, _> = src
            .read_rows()
            .into_iter()
            .filter(|(seat, _)| matches!(seat, crate::OperandSlot::Point { .. }))
            .collect();
        for (seat, dst) in dst.read_rows_mut() {
            if let Some(&&src) = points.get(&seat) {
                *dst = src;
            }
        }
    }
    patched.bit_eq(new)
}

#[cfg(test)]
mod tests {
    //! [`group_cutters`]'s reading on hand tables: which rows it reads
    //! as a seam on the parent, how it compares a cutter across runs,
    //! and the places it names none.
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::names::{CapEnd, FragmentGroups, NameRef, NameTable, ProfileEdgeRef};
    use topo::{EdgeKey, FaceKey, VertexKey};

    const NODE: RecipeNodeId = RecipeNodeId::new(0, 7);

    /// **A point written again is a value moved, and a step that joins a
    /// point, or a loop more, is not**: the program reads another
    /// variable, and what it draws changes by the point's numbers alone.
    #[test]
    fn a_point_written_again_is_a_continuous_change() {
        use crate::{DocEdit, Formula, LoopProgram};
        let tol = geom_core::Tol::witness();
        let length = |v| Formula::literal(v, crate::Dimension::Length).expect("finite");
        let circle = |x: f64| LoopProgram::Circle {
            centre: [x, 0.0].map(|v| length(v)).into(),
            radius: length(1.0),
        };
        let doc = Doc::<ProfileProgram>::empty_derived("a_point_written_again", tol);
        let written: crate::AuthoredNode = Node::Profile(ProfileProgram {
            loops: vec![circle(0.0).into()],
            ids: Vec::new(),
            on: None,
        });
        let edit = DocEdit::InsertNode {
            node: Box::new(written),
            fresh: Vec::new(),
        };
        let made = crate::apply(&doc, &edit, tol).expect("inserted");
        let node = made.record.minted.expect("a profile");
        let was = made.doc.node(node).expect("held").clone();
        let ids = match &was {
            Node::Profile(program) => program.ids.clone(),
            other => panic!("{other:?}"),
        };
        let kept: Vec<Vec<_>> = (ids.iter())
            .map(|loop_| loop_.iter().copied().map(Some).collect())
            .collect();
        let again = |loops: Vec<LoopProgram<Formula>>, ids| {
            let edit = DocEdit::SetProgram {
                node,
                loops: loops.into_iter().map(Into::into).collect(),
                ids,
                fresh: Vec::new(),
            };
            let made = crate::apply(&made.doc, &edit, tol).expect("written again");
            made.doc.node(node).expect("held").clone()
        };
        let moved = again(vec![circle(3.0)], kept.clone());
        assert!(moved != was, "it reads another point");
        assert!(continuous_only_change(&was, &moved));
        let more = [kept, vec![vec![None]]].concat();
        let more = again(vec![circle(3.0), circle(9.0)], more);
        assert!(!continuous_only_change(&was, &more));
    }

    fn face(node: u64, seg: u32) -> StableName {
        StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, node),
            path: vec![RoleSeg::Lateral(
                ProfileEdgeRef::Piece {
                    step: crate::node::StepId::new(0, u64::from(seg)),
                    role: crate::names::PieceRole::Leg,
                    member: Vec::new(),
                }
                .into(),
            )],
        }
    }

    /// The parent: operand A's top.
    fn top() -> StableName {
        StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, 2),
            path: vec![RoleSeg::Cap(CapEnd::End, crate::RegionRef::Section)],
        }
    }

    /// A pair boolean's group of `top()`'s pieces.
    fn base() -> StableName {
        StableName {
            kind: EntityKind::Face,
            node: NODE,
            path: vec![RoleSeg::From {
                read: crate::names::FOLD_A,
                of: NameRef::new(top()),
            }],
        }
    }

    /// Operand A's face other than the parent, as the pair's table names
    /// it.
    fn other() -> StableName {
        let mut other = base();
        other.path = vec![RoleSeg::From {
            read: crate::names::FOLD_A,
            of: NameRef::new(face(2, 9)),
        }];
        other
    }

    /// Operand B's face `seg` of node 5, as the pair's table names it.
    fn tool(seg: u32) -> StableName {
        StableName {
            kind: EntityKind::Face,
            node: NODE,
            path: vec![RoleSeg::From {
                read: crate::names::FOLD_B,
                of: NameRef::new(face(5, seg)),
            }],
        }
    }

    /// `inner` as union member `member`'s entity, with `tail` after it.
    fn member(member: u64, inner: StableName, tail: &[RoleSeg]) -> StableName {
        StableName {
            kind: inner.kind,
            node: NODE,
            path: core::iter::once(RoleSeg::From {
                read: crate::VarId::new(1, member),
                of: NameRef::new(inner),
            })
            .chain(tail.iter().cloned())
            .collect(),
        }
    }

    fn seam(kind: EntityKind, a: StableName, b: StableName, tail: &[RoleSeg]) -> StableName {
        StableName {
            kind,
            node: NODE,
            path: core::iter::once(RoleSeg::Seam {
                a: NameRef::new(a),
                b: NameRef::new(b),
            })
            .chain(tail.iter().cloned())
            .collect(),
        }
    }

    /// A piece qualifier between vertices `v0` and `v1` of node 5.
    fn ends(v0: u32, v1: u32) -> RoleSeg {
        let end = |v: u32| StableName {
            kind: EntityKind::Vertex,
            node: NODE,
            path: vec![RoleSeg::From {
                read: crate::names::FOLD_B,
                of: NameRef::new(face(5, v)),
            }],
        };
        RoleSeg::Fragment(Qualifier::Ends(vec![end(v0), end(v1)]))
    }

    fn table(rows: Vec<StableName>) -> NameTable {
        let mut t = NameTable::new();
        for (i, row) in rows.into_iter().enumerate() {
            let key = match row.kind {
                EntityKind::Face => EntityKey::Face(FaceKey::default()),
                EntityKind::Edge => EntityKey::Edge(EdgeKey::default()),
                _ => EntityKey::Vertex(VertexKey::default()),
            };
            t.insert(
                row,
                EntityRef {
                    body: u32::try_from(i).unwrap(),
                    key,
                },
            )
            .unwrap();
        }
        t
    }

    /// A pair boolean's reading of `prior` against `now`.
    fn pair(prior: Vec<StableName>, now: Vec<StableName>) -> GroupCutters {
        group_cutters(
            &table(prior),
            &table(now),
            (base().node, &base()),
            false,
            false,
        )
    }

    fn read(gone: Vec<StableName>, new: Vec<StableName>) -> GroupCutters {
        GroupCutters::Read { gone, new }
    }

    /// A cutter is its `Seam` pair: in pieces in one run and whole in the
    /// other, it is the same cutter. A seam between two other faces and
    /// a seam of the wrong kind (a face group's seam VERTEX) are not
    /// seams on this parent: the current table alone carries them,
    /// so a reading that took either would name its cutter new.
    #[test]
    fn a_cutter_is_its_seam_pair_on_the_parents_side_and_kind() {
        let prior = vec![
            seam(EntityKind::Edge, base(), tool(1), &[ends(0, 2)]),
            seam(EntityKind::Edge, base(), tool(1), &[ends(1, 2)]),
        ];
        let now = vec![
            seam(EntityKind::Edge, base(), tool(1), &[]),
            seam(EntityKind::Edge, base(), tool(0), &[]),
            seam(EntityKind::Edge, tool(2), other(), &[]),
            seam(EntityKind::Vertex, base(), tool(3), &[]),
        ];
        assert_eq!(pair(prior, now), read(vec![], vec![tool(0)]));
    }

    /// A seam row with more than one `Fragment` after its pair is read
    /// like any other: a cutter in one piece in one run and two in the
    /// other is not gone.
    #[test]
    fn a_seam_with_a_deep_fragment_tail_is_read() {
        let prior = vec![seam(EntityKind::Edge, base(), tool(1), &[ends(0, 2)])];
        let now = vec![seam(
            EntityKind::Edge,
            base(),
            tool(1),
            &[ends(0, 2), ends(1, 2)],
        )];
        assert_eq!(pair(prior, now), read(vec![], vec![]));
    }

    /// A seam row on the parent in a shape the reading does not follow —
    /// here a run of seam lines — makes the whole reading unread, in
    /// either run, rather than a comparison over the rest.
    #[test]
    fn an_unread_seam_on_the_parent_names_none() {
        let mut run = seam(EntityKind::Edge, base(), tool(3), &[]);
        run.path.push(RoleSeg::Seam {
            a: NameRef::new(base()),
            b: NameRef::new(tool(2)),
        });
        let plain = || seam(EntityKind::Edge, base(), tool(1), &[]);
        assert_eq!(
            pair(vec![plain(), run.clone()], vec![plain()]),
            GroupCutters::SeamUnread
        );
        assert_eq!(
            pair(vec![plain()], vec![plain(), run]),
            GroupCutters::SeamUnread
        );
    }

    /// A prior table with no seam on the parent names no cutter, rather
    /// than state that the cutters are the same.
    #[test]
    fn no_seam_on_the_parent_in_the_prior_table_names_none() {
        let now = vec![seam(EntityKind::Edge, base(), tool(1), &[])];
        assert_eq!(pair(vec![], now), GroupCutters::NoSeamOnRecord);
    }

    /// Two groups under one base are two tied parents, whichever run
    /// records them, read once per run.
    #[test]
    fn two_groups_under_one_base_read_as_tied_parents() {
        let one = FragmentGroups::from_sizes([(base(), 2)]);
        let tied = FragmentGroups::from_sizes([(base(), 2), (base(), 2)]);
        assert_eq!(group_reading(&one, &base()).unwrap().parents, 1);
        assert_eq!(group_reading(&tied, &base()).unwrap().parents, 2);
        let rows = || table(vec![seam(EntityKind::Edge, base(), tool(1), &[])]);
        assert_eq!(
            group_cutters(&rows(), &rows(), (base().node, &base()), false, true),
            GroupCutters::TiedParents
        );
    }

    /// In a union a seam's sides are in name order, the parent may be
    /// either, and a cutter's fold-accumulated `Fragment` tail is the
    /// fold's: a wall another member divided in one run and not in the
    /// other, or divided differently, is the same cutter.
    #[test]
    fn a_union_cutter_is_compared_without_its_fold_tail() {
        let base = member(1, top(), &[]);
        let wall = |tail: &[RoleSeg]| member(3, face(5, 1), tail);
        let prior = vec![
            seam(EntityKind::Edge, wall(&[ends(0, 2)]), base.clone(), &[]),
            seam(
                EntityKind::Edge,
                base.clone(),
                member(3, face(5, 3), &[]),
                &[],
            ),
        ];
        let now = vec![seam(
            EntityKind::Edge,
            base.clone(),
            wall(&[ends(0, 3)]),
            &[],
        )];
        assert_eq!(
            group_cutters(&table(prior), &table(now), (base.node, &base), true, false),
            read(vec![member(3, face(5, 3), &[])], vec![])
        );
    }

    /// A union group whose base is a seam line an earlier fold step
    /// minted is read like a pair's `From { of: Seam .. }`: the later step's
    /// seam vertices on that line, and a piece of it, name its cutters.
    #[test]
    fn a_union_seam_line_group_is_read() {
        let line = seam(
            EntityKind::Edge,
            member(1, top(), &[]),
            member(3, face(5, 1), &[]),
            &[],
        );
        let vertex = |on: StableName, cutter: StableName| seam(EntityKind::Vertex, on, cutter, &[]);
        let mut piece = line.clone();
        piece.path.push(ends(1, 2));
        let cutter = |seg| member(4, face(6, seg), &[]);
        let prior = vec![vertex(line.clone(), cutter(0)), vertex(cutter(1), piece)];
        let now = vec![vertex(line.clone(), cutter(0))];
        assert_eq!(
            group_cutters(&table(prior), &table(now), (line.node, &line), true, false),
            read(vec![cutter(1)], vec![])
        );
    }
}

#[cfg(test)]
mod walk_tests {
    //! [`walk_names`] visits every embedded name, depth first in path
    //! order, from its own stack.
    #![allow(clippy::expect_used)]

    use super::*;
    use crate::names::{CapEnd, NameRef};

    fn leaf(node: u64) -> StableName {
        StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, node),
            path: vec![RoleSeg::Cap(CapEnd::End, crate::RegionRef::Section)],
        }
    }

    /// `inner` under a segment holding it and a partner beside it.
    fn over(inner: StableName, node: u64) -> StableName {
        StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, node),
            path: vec![
                RoleSeg::From {
                    read: crate::names::FOLD_A,
                    of: NameRef::new(inner),
                },
                RoleSeg::Fragment(Qualifier::Borders(vec![leaf(node + 1000)])),
            ],
        }
    }

    #[test]
    fn a_walk_visits_depth_first_in_path_order() {
        let name = over(over(leaf(1), 2), 3);
        let mut seen = Vec::new();
        walk_names(&name, Partners::Include, &mut |n| {
            seen.push(n.node.0.digest())
        });
        assert_eq!(seen, [2, 1, 1002, 1003], "partners included");
        seen.clear();
        walk_names(&name, Partners::Skip, &mut |n| seen.push(n.node.0.digest()));
        assert_eq!(seen, [2, 1], "partners skipped");
    }

    /// What stands under an instance's mark is in the part's ids, so no
    /// walk reads it: this document's node of such an id is another.
    #[test]
    fn a_walk_goes_on_to_nothing_under_a_mark() {
        let marked = crate::names::PlacedPart {
            instance: RecipeNodeId::new(0, 5),
        }
        .marked(over(leaf(1), 2));
        let name = over(marked, 3);
        for partners in [Partners::Include, Partners::Skip, Partners::Cascade] {
            let mut seen = Vec::new();
            walk_names(&name, partners, &mut |n| seen.push(n.node.0.digest()));
            let partner = (partners == Partners::Include).then_some(1003);
            let want: Vec<u64> = [5].into_iter().chain(partner).collect();
            assert_eq!(seen, want, "{name}");
        }
    }

    /// A name whose only mention of node 3 is the thing a `Through`
    /// sense enters along, in each segment that carries a sense: the
    /// localization walk, and so the derivation path, reach it as a
    /// partner, and the structural and cascade walks do not.
    #[test]
    fn a_walk_reaches_the_things_a_through_sense_enters_along() {
        use crate::names::{RunLine, Sense};
        let through = || Sense::Through {
            entering: vec![NameRef::new(leaf(3))],
        };
        let segs = [
            RoleSeg::Crossing {
                edge: NameRef::new(leaf(1)),
                face: NameRef::new(leaf(2)),
                sense: through(),
            },
            RoleSeg::CrossingVertex {
                edge: NameRef::new(leaf(1)),
                sense: through(),
            },
            RoleSeg::EdgeCrossing(vec![RunLine {
                line: NameRef::new(leaf(1)),
                sense: through(),
            }]),
        ];
        for seg in segs {
            let name = StableName {
                kind: EntityKind::Vertex,
                node: RecipeNodeId::new(0, 9),
                path: vec![seg],
            };
            let walked = |partners| {
                let mut seen = Vec::new();
                walk_names(&name, partners, &mut |n| seen.push(n.node.0.digest()));
                seen
            };
            assert_eq!(
                walked(Partners::Include).last(),
                Some(&3),
                "{name:?}: included"
            );
            for partners in [Partners::Skip, Partners::Cascade] {
                assert!(
                    !walked(partners).contains(&3),
                    "{name:?}: a partner, not derivation"
                );
            }
            assert!(
                crate::test_support::derivation_nodes(&name).contains(&RecipeNodeId::new(0, 3)),
                "{name:?}: on the derivation path"
            );
        }
    }

    /// A merged face at node 9 whose constituents wrap the operand caps
    /// of nodes 1 and 3. The constituents are never rows, so absence is
    /// asked only of the caps they wrap.
    #[test]
    fn the_cascade_walk_asks_through_a_merged_set_and_never_of_it() {
        let wrap = |of: u64| StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, 9),
            path: vec![RoleSeg::From {
                read: crate::names::FOLD_A,
                of: NameRef::new(leaf(of)),
            }],
        };
        let merged = StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, 9),
            path: vec![RoleSeg::Merged(vec![wrap(1), wrap(3)])],
        };
        // Absent: every name but the caps of `live`.
        let held = |live: &'static [u64]| {
            move |n: &StableName| !live.iter().any(|&k| n.node == RecipeNodeId::new(0, k))
        };
        assert_eq!(
            first_vanished(&merged, held(&[1, 3])),
            None,
            "both caps held: a constituent, which is no row, is never blamed"
        );
        assert_eq!(
            first_vanished(&merged, held(&[1])),
            Some(leaf(3)),
            "the walk reaches the vanished cap through its constituent"
        );
    }

    #[test]
    fn a_walk_over_a_name_nested_past_every_stack_runs_on_the_smallest_stack() {
        const DEEP: u64 = 20_000;
        let seen = test_utils::own_thread::on_the_smallest_stack(|| {
            let name = (2..DEEP + 2).fold(leaf(1), over);
            let mut seen = 0usize;
            walk_names(&name, Partners::Include, &mut |_| seen += 1);
            seen
        });
        assert_eq!(seen, 2 * DEEP as usize, "every level's operand and partner");
    }
}
