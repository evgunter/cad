//! The evaluation service (M4 PR 2; ratified F2 shape, spec D2–D6):
//! `evaluate(doc) → Evaluation<T>` — the result DAG, memoized
//! incremental recompute on content keys, cooperative cancelation with
//! epochs, and D9-addendum idiom-1 parallelism over independent nodes.
//!
//! Layering (spec D1): this module is where editor-core joins the
//! kernel op crates (`profile`, `sweep`, `topo`) — editor-core sits
//! ABOVE the kernel (G1); the kernel crates gain no editor-core
//! dependency.
//!
//! Failure semantics (spec D2, GQ2 ratified): a node failure poisons
//! its DESCENDANTS ONLY; independent subgraphs complete. Kernel errors
//! are wrapped UNALTERED (no stringification) with (node, slot)
//! context — including PR 1's banked `NonFiniteResult` obligation:
//! every expression evaluated during node evaluation carries the node
//! and slot it came from. Two kernel errors are generic over the lane
//! scalar, the shell's and the draft's, and each crosses through a TOTAL
//! fold to `f64` (`NodeErrorKind::Shell`, `NodeErrorKind::Draft`): every arm and every number kept, each
//! number at the bracket end the lane declares — never rendered, never
//! dropped, and at `f64` the identity.

mod anchor;
mod carry;
pub(crate) mod class;
mod counters;
mod crew;
mod failure;
mod framed;
pub use failure::{DECLARE_A_CUSP, Failure, FailureLever, WrittenUnits, failure_notation};
pub mod measure;
pub mod members;
mod memo;
pub(crate) mod parts;
mod ports;

use crate::say;
use crate::sentence;
pub use parts::PartFault;
mod kept;
mod resident;
mod results;
pub(crate) mod schedule;
mod site;
pub(crate) mod slots;
pub(crate) mod store;
mod underway;
pub(crate) use results::Results;
mod wire;
pub(crate) use wire::Arrivals;
pub(crate) use wire::DECISION_WORDS;
pub use wire::EvalRead;
pub(crate) use wire::no_body;
pub(crate) use wire::pose::{
    entity_pose, entity_pose_beside, read_directly_off, read_off_cell, read_pose,
};
#[cfg(any(test, feature = "test-support"))]
pub(crate) use wire::projected_table;
#[doc(hidden)]
pub use wire::{loft_section_planes, loft_struts};

pub(crate) use wire::unit as unit_direction;
pub(crate) use wire::{View, measure_between, reference_body_in, resolve_name};

pub use anchor::{
    CanonicalSegment, LoopAnchor, PathValue, ProfileNaming, ProfilePieces, ProfileValue,
};
pub(crate) use anchor::{PieceLines, derive_naming, validated_naming};
pub use carry::{Carry, Citing};
pub use class::NodeErrorClass;
pub use counters::EvalCounters;
pub(crate) use framed::{DecidedPairs, Frame, GraftIn};
pub use framed::{Framed, Held};
pub use kept::RunOf;
pub use memo::{ContentBits, ContentKey, KeyHasher, NamingKey};
pub(crate) use ports::{NodePorts, OutputPorts};
pub use resident::KeptResults;
pub use site::{NaryAt, NotNamed, Site, SiteEntry, SiteName, SiteOn, SiteOperand};
pub(crate) use topo::Seat;
use underway::Left;
pub use underway::{Halted, NotStanding, Owed, PriorRun, RunWatch, Underway};
pub use wire::DirectionRefusal;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

use geom_core::{Decide, Indeterminate};
use profile::ProfileError;
use sweep::{ExtrudeError, RevolveError, SkinError, TubeError};
use topo::splitting::SplitError;
use topo::transform::TransformError;
use topo::{BooleanError, BooleanResultKind};

use crate::appearance::{self, AppearanceResolution};
use crate::doc::Doc;
use crate::expr::EvalError;
use crate::ident::Mispaired;
use crate::names::{NameTable, NamingError, ProfileEdgeRef, SegTag};
use crate::node::{RecipeNodeId, SlotId, StableName};
use crate::program::ProfileProgram;
use geom_core::Tol;

/// The result DAG (F2 verbatim, spec D2): a deterministic order plus a
/// per-node result map, with the run's epoch, the id of the document
/// it is OF, and the D4-acceptance recompute counters.
///
/// **Every node of the document has its result here.** A run that has
/// not got that far, or stopped before it did, is an [`Underway`].
#[derive(Debug)]
pub struct Evaluation<T: topo::AtRestPolicy + Decide> {
    /// This evaluation's identity token (spec D5) — the caller's
    /// stale-result discrimination hook.
    pub epoch: Epoch,
    /// **Which document this is an evaluation OF** (DI3): the id
    /// [`Doc::id`] answered when the run started. Identity only: the
    /// version half is [`Self::pin`], recorded only when asked, since
    /// within one document the per-node content keys decide reuse.
    ///
    /// The pairing doors read this field to refuse a mispairing typed,
    /// before reading anything of the value; the memo reads it too and
    /// refuses differently, below. Node ids alone could not decide any
    /// of it: they are minted from the edits that inserted them, so two
    /// documents built from one recipe carry the SAME ids for the same
    /// nodes, and every lookup would hit.
    ///
    /// Which doors those are, and which doors taking such a pair do
    /// not check it yet, is `crates/editor-core/ASSEMBLY.md`'s A2a —
    /// one place for a set that grows as each door is built.
    ///
    /// The field is `pub` like most fields of this struct, so a
    /// caller CAN restamp it. That is a deliberate act, not a slip, and
    /// nothing downstream re-derives it.
    pub document: crate::ident::DocumentId,
    /// **Which version of the document this run read** ([`Self::pin`]).
    /// Not `pub`, unlike [`Self::document`]: the E4/E5 report binds a
    /// build of record by it (DUAL-DESIGN DL3), so only an evaluation
    /// door sets it.
    pub(crate) pin: Option<Result<crate::ident::ContentPin, crate::persist::PersistError>>,
    /// The tolerance every predicate of this run decided at
    /// ([`Self::tolerance`]); crate-private for the same reason.
    pub(crate) tolerance: geom_core::Tolerance,
    /// The options this run's value bits read beyond the document and
    /// the tolerance ([`RunLane`]): what a dual bound to it compares.
    pub(crate) lane: RunLane,
    /// The candidate generation its booleans ran
    /// ([`EvalOptions::boolean_sweep`]), which no key hashes: what a run
    /// holds its prior to ([`PriorRefusal::Options`]).
    pub(crate) boolean_sweep: topo::SweepStrategy,
    /// The allowance its refusals were made at ([`refusals_hold_at`]).
    pub(crate) allowance: geom_core::WorkAllowance,
    /// **The run refused before building anything** ([`Self::refused_whole`]):
    /// every node carries one refusal the run raised up front — a
    /// tolerance conflict, a parameter box or a seed its scalar cannot
    /// carry — and its `env` is the nominal one, not what it was asked
    /// to bind. Such a run is an evaluation like any other, so this is the
    /// one place that says it is no build.
    pub(crate) whole_refusal: bool,
    /// **The prior this run was handed and took nothing from**
    /// ([`PriorRefusal`]): one of another document (DI3), or one that ran
    /// under other options than this run's, among those an op reads and
    /// no key hashes. The run then had NO memo: every node recomputed,
    /// no part row was carried, and [`Evaluation::reused`] is zero.
    ///
    /// A prior refused stops nothing, so the refusal is recorded on the
    /// value the caller already reads and is no error of the run's:
    /// `evaluate`'s error is a run that stopped. `None` is both "no
    /// prior" and "a prior this run could read".
    pub prior_refused: Option<PriorRefusal>,
    /// Deterministic topological order of the live nodes (spec D2:
    /// a pure function of the document; Kahn's algorithm, ties to the
    /// lesser id, the node inserted first): order is data, not
    /// schedule.
    pub order: Vec<RecipeNodeId>,
    /// Per-node results, one for every node of [`Self::order`]. Held
    /// inside the evaluator: a reader outside it reads a node through
    /// [`Self::usable`], [`Self::stand`], [`Self::stands`] or
    /// [`Self::node_error`].
    pub(in crate::eval) nodes: results::Settled<T>,
    /// **What each failed profile wrote**, beside its refusal in
    /// [`Self::nodes`] ([`Self::written`]); filled by profile evaluation
    /// alone. **Not persisted.**
    pub(crate) written: BTreeMap<RecipeNodeId, Arc<WrittenLoops>>,
    /// The outlines that are only unfinished and that nothing reads
    /// ([`Self::unfinished`]). **Not persisted.**
    pub(crate) unfinished: BTreeSet<RecipeNodeId>,
    /// How many nodes actually ran their op this evaluation (spec D4's
    /// acceptance counter: the downstream cone of an edit).
    pub recomputed: usize,
    /// How many nodes were reused from the prior evaluation by
    /// content-key match.
    pub reused: usize,
    /// How many REFERENCED documents this evaluation actually
    /// evaluated across the document seam (ASM-2A D-3's sharing
    /// evidence). N instances of one part contribute 1; a part the
    /// prior evaluation carried contributes 0, however its instances
    /// changed; and a nested crossing — a part that instantiates a
    /// part — contributes to THIS count too, so the number is the whole
    /// run's seam traffic rather than one level's.
    pub part_evaluations: usize,
    /// The document's appearance store resolved against THIS
    /// evaluation's name tables (M4 PR 7): per node, entity →
    /// attributes, so a renderer/exporter consumes appearance without
    /// touching tables; unresolved entries are LOUD typed losses.
    /// Appearance never enters content keys (presentation metadata):
    /// an appearance-only edit re-resolves this field and recomputes
    /// zero nodes.
    pub appearance: AppearanceResolution,
    /// The lane environment this run read its slots from: what
    /// [`Self::reading`] reads a variable's free inputs from.
    pub env: crate::expr::VarEnv<T>,
    /// Each output variable of the evaluated document and the port that
    /// defines it: what [`Self::table`] reads a variable through.
    reads: Arc<OutputPorts>,
    /// Each source of the evaluated document reading an output whole, and
    /// that output's port ([`crate::Doc::source_ports`]): a source's table
    /// is its body's.
    sourced: Arc<BTreeMap<crate::VarId, (RecipeNodeId, u8)>>,
    /// **Each node's space, as the recipe derives it**
    /// ([`crate::Doc::spaces`]): what [`Self::across_spaces`] reads.
    spaces: Arc<BTreeMap<RecipeNodeId, crate::VarId>>,
    /// **What each part run this evaluation made left in the symbolic
    /// session** ([`geom_core::sym::NodeRecord`]), under the reference
    /// it ran, in the order run. A document's parts are run once
    /// however many of its nodes instantiate them, so a part's
    /// decisions are counted here and not on a node; a part two
    /// documents of one replay instantiate is run under each, and is
    /// here once per run. A replay's receipt is its nodes' records,
    /// these, and its product's ([`crate::product::Product::sym`]).
    pub parts_sym: Vec<(crate::DocRef, Arc<geom_core::sym::NodeRecord>)>,
    /// Which symbolic expression table this evaluation's values were
    /// built under ([`geom_core::sym::table`]); `None` outside a
    /// symbolic session. A prior is read only under the table it was
    /// built under ([`PriorRefusal::Table`]).
    sym_table: Option<u64>,
    /// The parts this run entered and evaluated, carried for the run
    /// that names it as its prior.
    parts: Arc<parts::Carried<T>>,
    /// **The nominal `f64` evaluation this run built beside itself**, for
    /// a clearance's verifier or a profile's traces, at a lane that is
    /// not that evaluation: the prior of the one the next run builds.
    rebuild: Option<Arc<underway::Ran<f64>>>,
    /// The resolver this run crossed the document seam with: what a
    /// replay of the same document at another scalar resolves its parts
    /// through ([`Self::resolver`]). Asserted unwind-safe: the evaluation
    /// only hands it on to a later run, never calls it itself, so no
    /// unwind across an evaluation can interrupt the resolver or leave
    /// the evaluation's own state torn.
    resolver: Option<std::panic::AssertUnwindSafe<Arc<dyn crate::part::PartResolver>>>,
}

impl<T: topo::AtRestPolicy + Decide> Evaluation<T> {
    /// **Which parameter each slot of this run's tangent carries**
    /// ([`EvalOptions::seeding`]): a derivative is read by parameter,
    /// through [`crate::Seeding::tangent`].
    #[must_use]
    pub fn seeding(&self) -> &crate::analysis::Seeding {
        &self.lane.seeding
    }
}

impl<T: topo::AtRestPolicy + Decide> Evaluation<T> {
    /// **Which version of the document this run read**: its content pin,
    /// when the run was asked for one ([`EvalOptions::pin`]), or the
    /// document's refusal to canonicalize; `None` for a run that was not
    /// asked.
    #[must_use]
    pub fn pin(&self) -> Option<&Result<crate::ident::ContentPin, crate::persist::PersistError>> {
        self.pin.as_ref()
    }

    /// The tolerance every predicate of this run decided at.
    #[must_use]
    pub fn tolerance(&self) -> geom_core::Tolerance {
        self.tolerance
    }

    /// **Whether the run refused before building anything**: every node
    /// carries the one refusal the run raised up front (a tolerance
    /// conflict, a parameter box or a seed its scalar cannot carry).
    #[must_use]
    pub fn refused_whole(&self) -> bool {
        self.whole_refusal
    }

    /// This evaluation restamped as having decided at `tolerance` — a
    /// test's stand-in for a run of another process's ε, which no run
    /// of this process can be.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn restamped_tolerance(mut self, tolerance: geom_core::Tolerance) -> Self {
        self.tolerance = tolerance;
        self
    }

    /// **The parts this run resolved**: each reference it entered and
    /// evaluated, with the ε it was entered at — the pin says which
    /// content (A4), so this is which part versions the build read.
    pub(crate) fn resolved_parts(&self) -> impl Iterator<Item = (crate::ident::DocRef, u64)> + '_ {
        self.parts.keys()
    }

    /// **The version `doc_ref` pins, as this run holds it**: the document
    /// a part it built read for that reference, at any depth, checked
    /// against the pin here. `None` where it built none of that
    /// reference. A resolver may answer a pin with other content (A4's
    /// premise), so a document whose canonical bytes do not hash to the
    /// pin is [`HeldVersion::OffPin`], never that version.
    #[must_use]
    pub fn held_version(&self, doc_ref: &crate::ident::DocRef, tol: Tol) -> Option<HeldVersion> {
        let doc = self.parts.documents().remove(doc_ref)?;
        Some(match crate::persist::Version::of(&doc, tol) {
            Ok(version) if version.pin() == doc_ref.pin => HeldVersion::Version(version),
            Ok(_) | Err(_) => HeldVersion::OffPin,
        })
    }

    /// **The resolver this run crossed the document seam with**
    /// ([`EvalOptions::resolver`]), `None` for a run that resolved no
    /// part.
    #[must_use]
    pub fn resolver(&self) -> Option<&Arc<dyn crate::part::PartResolver>> {
        self.resolver.as_ref().map(|r| &r.0)
    }

    /// **The parts as this run read them**, for a run that must answer
    /// beside this one: a resolver holding the document of every part
    /// this run built, at any depth, that asks [`Self::resolver`] only
    /// for a reference this run built none of. A part's file written over
    /// since is then read by neither. `None` for a run with no resolver.
    #[must_use]
    pub fn parts_as_read(&self) -> Option<Arc<dyn crate::part::PartResolver>> {
        let beside = Arc::clone(self.resolver()?);
        Some(Arc::new(parts::AsRead {
            read: self.parts.documents(),
            beside,
        }))
    }

    /// **The document of the part `part` as this run read it**, at any
    /// depth; `None` where this run built none of it.
    #[must_use]
    pub fn part_read(
        &self,
        part: &crate::ident::DocRef,
    ) -> Option<&std::sync::Arc<crate::ProfileDoc>> {
        self.parts.document(part)
    }

    /// **The name table of the variable `var`** (NAMES N1, the scope):
    /// the names of the bodies that variable holds, a split's half its
    /// own. The one door to a table: a name is scoped by the variable
    /// that holds its body, so nothing reads a node's names as one set.
    /// `None` for a variable no output defines, one whose node has no
    /// value in this run, and a port that carries no names (a revolve's
    /// axis).
    pub fn table(&self, var: crate::VarId) -> Option<&NameTable> {
        self.output_names(var).map(OutputNames::table)
    }

    /// [`Self::table_at`], shared: for a reader that keeps the table
    /// beside the value it read (the product's gather).
    pub(crate) fn shared_table_at(&self, at: impl Into<At>) -> Option<Arc<NameTable>> {
        self.output_names(self.at_var(at)?)
            .map(OutputNames::shared_table)
    }

    /// The fragment groups minted beside [`Self::table`]'s table.
    pub fn groups(&self, var: crate::VarId) -> Option<&crate::names::FragmentGroups> {
        self.output_names(var).map(OutputNames::groups)
    }

    /// The output and the port `var` reads, as the evaluated document
    /// defined it.
    pub fn read_port(&self, var: crate::VarId) -> Option<(RecipeNodeId, u8)> {
        self.reads
            .get(&var)
            .or_else(|| self.sourced.get(&var))
            .copied()
    }

    /// The variable `node`'s port `port` defines, in the evaluated
    /// document.
    pub fn output_var(&self, node: RecipeNodeId, port: u8) -> Option<crate::VarId> {
        self.reads
            .of_node(node)
            .iter()
            .find(|(at, _)| *at == port)
            .map(|&(_, var)| var)
    }

    /// **The variables of `node` that carry names**, in port order: one
    /// for a node with one body output, two for a split — a family's at
    /// each port its members hold bodies at, the family of bodies its
    /// read gathers there ([`FamilyResult::bodies`]).
    pub fn named_outputs(&self, node: RecipeNodeId) -> Vec<crate::VarId> {
        self.reads
            .of_node(node)
            .iter()
            .map(|&(_, var)| var)
            .filter(|&var| self.output_names(var).is_some())
            .collect()
    }

    /// **The variable `at` names**: a read as it is; a node named alone
    /// its one output that carries names (`None` for a split, whose
    /// halves are two, and for a node with no value).
    pub fn at_var(&self, at: impl Into<At>) -> Option<crate::VarId> {
        match at.into() {
            At::Read(var) => Some(var),
            At::Node(node) => match self.named_outputs(node).as_slice() {
                [one] => Some(*one),
                _ => None,
            },
        }
    }

    /// [`Self::table`] of the variable `at` names ([`Self::at_var`]).
    pub fn table_at(&self, at: impl Into<At>) -> Option<&NameTable> {
        self.table(self.at_var(at)?)
    }

    /// **The body entity `index` of `var`'s table is in**: a split's half
    /// at its port (its table's one body), any other output's body at
    /// `index` — a family's member at its place, among the bodies its
    /// read gathers at its port through the one door
    /// ([`FamilyResult::bodies`]).
    ///
    /// # Errors
    ///
    /// The node's standing when it has no value; a
    /// [`crate::InterrogateError`] when the value holds no such body (a
    /// family holds none at a port its members hold no body at).
    pub fn read_body(
        &self,
        var: crate::VarId,
        index: u32,
    ) -> Result<Result<&Framed<T>, crate::InterrogateError>, NodeStanding> {
        let Some((node, port)) = self.read_port(var) else {
            return Ok(Err(crate::InterrogateError::NoSuchBody { index }));
        };
        if let Some(NodeResult::Members(family)) = self.result(node) {
            let Ok(bodies) = family.bodies(port) else {
                return Ok(Err(crate::InterrogateError::NoBodies {
                    payload: family.kind_name(),
                }));
            };
            return Ok(bodies
                .body_at(index)
                .ok_or(crate::InterrogateError::NoSuchBody { index }));
        }
        let value = self.usable(node)?;
        Ok(match &value.payload {
            ValuePayload::Split { .. } if index == 0 => value.payload.output_body(u32::from(port)),
            ValuePayload::Split { .. } => Err(crate::InterrogateError::NoSuchBody { index }),
            payload => payload.output_body(index),
        })
    }

    /// **The read and the table entity an entity of `node`'s value
    /// is** — [`Self::read_body`]'s inverse: a split's body `i` is its
    /// half at port `i`, body 0 of that half's table; any other node's
    /// entity is its one named output's as it stands.
    pub fn entity_read(
        &self,
        node: RecipeNodeId,
        entity: crate::names::EntityRef,
    ) -> Option<(crate::VarId, crate::names::EntityRef)> {
        let (var, body) = self.body_read_of(node, entity.body)?;
        Some((
            var,
            crate::names::EntityRef {
                body,
                key: entity.key,
            },
        ))
    }

    /// **The read body `body` of `node`'s value is in, and its index
    /// in that read's table**: a split's body `i` is its half at port
    /// `i`, body 0 there; a family's body is at its member's place in the
    /// read of the port it is at ([`FamilyResult::read_at`]); any other
    /// node's body is its one named output's at the same index. `None`
    /// for a family whose members hold no body.
    pub fn body_read_of(&self, node: RecipeNodeId, body: u32) -> Option<(crate::VarId, u32)> {
        let payload = match self.result(node)? {
            NodeResult::Members(family) => {
                let (port, place) = family.read_at(body)?;
                return Some((self.output_var(node, port)?, place));
            }
            result => &result.value()?.payload,
        };
        match payload {
            ValuePayload::Split { .. } => {
                Some((self.output_var(node, u8::try_from(body).ok()?)?, 0))
            }
            _ => Some((self.at_var(node)?, body)),
        }
    }

    /// **The output-body index of the body `body` of `var`'s table**, in
    /// the node `var` reads: [`Self::body_read_of`]'s inverse.
    pub(crate) fn output_index(&self, var: crate::VarId, body: u32) -> Option<u32> {
        let (node, port) = self.read_port(var)?;
        self.result(node)?.output_index(port, body)
    }

    /// **Whether `node`'s value has a place for the output body `body`**,
    /// whether or not a body is in it: a member's of its family, a half's
    /// of a split, and body 0 of any other value of one body. An empty
    /// half, or an empty boolean, holds its place.
    pub(crate) fn has_body_place(&self, node: RecipeNodeId, body: u32) -> bool {
        match self.result(node) {
            Some(NodeResult::Members(family)) => family
                .read_at(body)
                .and_then(|(port, place)| Some((family.bodies(port).ok()?, place)))
                .is_some_and(|(bodies, place)| {
                    usize::try_from(place).is_ok_and(|place| place < bodies.places.len())
                }),
            Some(result) => result.value().is_some_and(|value| match &value.payload {
                ValuePayload::Split { .. } => {
                    crate::names::SplitHalf::of_output_body(body).is_some()
                }
                payload => payload.one_body().is_some() && body == 0,
            }),
            None => false,
        }
    }

    fn output_names(&self, var: crate::VarId) -> Option<&OutputNames> {
        let (node, port) = self.read_port(var)?;
        match self.result(node)? {
            // A family's variable names the family of bodies its port
            // yields, gathered through the one door. A port its members
            // hold no body at names nothing, as a value's missing output
            // does: the door refuses there by kind alone, since a family
            // whose names do not gather failed when it was made
            // (`FamilyResult::ports`).
            NodeResult::Members(family) => family.bodies(port).ok().map(|bodies| &bodies.names),
            result => result.value()?.output(port),
        }
    }

    /// **The family of bodies the variable `var` reads** (D10
    /// `[repetition]`, the one door [`FamilyResult::bodies`]): `None` where
    /// `var` reads no family; the door's refusal where its family holds no
    /// body at the port.
    pub fn family_bodies(
        &self,
        var: crate::VarId,
    ) -> Option<Result<&FamilyBodies<T>, NodeErrorKind>> {
        let (node, port) = self.read_port(var)?;
        Some(self.result(node)?.family()?.bodies(port))
    }

    /// **Whether the node built, or its standing**: a value, or a family
    /// evaluated once per member ([`NodeResult::Members`]), which builds
    /// as its members do and whose reads answer through the one door
    /// ([`FamilyResult::bodies`]). The read a door makes that asks only
    /// whether a node stands — its names, its pick, a resolution — rather
    /// than for its one value ([`Self::usable`]).
    ///
    /// # Errors
    ///
    /// As [`Self::usable`], but never [`NodeStanding::Members`].
    pub fn built(&self, id: RecipeNodeId) -> Result<(), NodeStanding> {
        match self.usable(id) {
            Ok(_) | Err(NodeStanding::Members { .. }) => Ok(()),
            Err(standing) => Err(standing),
        }
    }

    /// **What stands for the node**: its value, or the family it is
    /// where it is no one value ([`stand_in`], the ladder the evaluator
    /// reads its own results through).
    ///
    /// # Errors
    ///
    /// As [`Self::usable`], but never [`NodeStanding::Members`].
    pub fn stand(&self, id: RecipeNodeId) -> Result<Stand<'_, T>, NodeStanding> {
        stand_in(self.result(id), id, || self.absent(id))
    }

    /// **Every node, and what stands for it** ([`Self::stand`]), in id
    /// order; no item is [`NodeStanding::NotInDocument`]. A failed node's own error is
    /// [`Self::node_error`]'s.
    pub fn stands(
        &self,
    ) -> impl Iterator<Item = (RecipeNodeId, Result<Stand<'_, T>, NodeStanding>)> + '_ {
        stands_of(&self.nodes)
    }

    /// **The least work factor at which every answer this evaluation
    /// holds would have been given** ([`EvalOptions::allowance`]): the
    /// largest need of a node with a value ([`Stand::need`] is one
    /// node's, and Python's `needed_work_factor` reads both), and 1 for
    /// almost every document. The document records
    /// no factor, so one that needs more than 1 is refused at the default
    /// wherever it is opened next.
    ///
    /// It is of the answers alone, whatever factor each was made at. A
    /// refused node adds nothing: it may answer at a larger factor, and
    /// its refusal names the cap it reached ([`NodeErrorKind::capped`]).
    #[must_use]
    pub fn work_need(&self) -> geom_core::WorkNeed {
        need_of(&self.nodes)
    }

    /// The standing of the first node of the document that this run was not
    /// asked for, for a door that answers for a whole document.
    pub(crate) fn partial(&self) -> Option<NodeStanding> {
        (self.order.iter())
            .find(|id| !self.nodes.contains_key(id))
            .map(|&id| self.absent(id))
    }

    /// Why an id has no result here: it is no node of the document, or
    /// this is a run of some readers alone that did not ask for it.
    fn absent(&self, id: RecipeNodeId) -> NodeStanding {
        if self.order.contains(&id) {
            NodeStanding::NotAsked { node: id }
        } else {
            NodeStanding::NotInDocument { node: id }
        }
    }

    /// **The node's value, or its standing** — the one read every door
    /// that needs a node's value makes, so the ways to have none
    /// are spelled once, here, and a door's refusal carries the
    /// [`NodeStanding`] rather than re-spelling it.
    ///
    /// # Errors
    ///
    /// The node's [`NodeStanding`]: not in the document, a family,
    /// failed, or poisoned through its nearest failed ancestor; and not
    /// asked for, in a run of some readers alone.
    pub fn usable(&self, id: RecipeNodeId) -> Result<&NodeValue<T>, NodeStanding> {
        usable_in(self.result(id), id, || self.absent(id))
    }

    /// **Whether two nodes' bodies are in different spaces** (D10
    /// `[placement.spaces]`), as the recipe this run evaluated derives
    /// them ([`crate::Doc::across_spaces`]): `Some` naming the two,
    /// `None` when both are in one or either builds no body.
    pub fn across_spaces(
        &self,
        a: RecipeNodeId,
        b: RecipeNodeId,
    ) -> Option<(crate::VarId, crate::VarId)> {
        crate::doc::two_spaces(self.spaces.get(&a).copied(), self.spaces.get(&b).copied())
    }

    /// **The second computing frame this run built its constructions
    /// in**, by bits ([`EvalOptions::computing_twist`]); `None` for a
    /// run as built. No key hashes it, so a reader that reuses a body on
    /// equal keys compares it too.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn computing_frame(&self) -> Option<[u64; 7]> {
        self.lane.twist
    }

    /// The node's successful value, if it has one — [`Evaluation::usable`]
    /// for a reader to whom every standing is the same answer.
    pub fn value(&self, id: RecipeNodeId) -> Option<&NodeValue<T>> {
        self.usable(id).ok()
    }

    /// The node's result as the evaluator holds it. `None` means the id
    /// has no entry at all. A reader outside the evaluator reads
    /// [`Evaluation::stand`] and [`Evaluation::node_error`] instead.
    pub(in crate::eval) fn result(&self, id: RecipeNodeId) -> Option<&NodeResult<T>> {
        self.nodes.get(&id).map(|result| &**result)
    }

    /// **What the failed profile or path `id` wrote** ([`WrittenLoops`]),
    /// kept beside its refusal so a surface draws it in the node's place
    /// rather than replaying the program itself. `Some` for one
    /// refused by resolving its program at the nominal, or by its
    /// replay or validation, on the `f64` lane that is the first pass
    /// ([`ProfileLane::is_first_pass`]); `None` for everything else,
    /// a profile refused after it validates included (its frame's
    /// carriage, a lane's second pass).
    #[must_use]
    pub fn written(&self, id: RecipeNodeId) -> Option<&WrittenLoops> {
        self.written.get(&id).map(|loops| &**loops)
    }

    /// **Whether `id` is an outline that is only unfinished, and that
    /// nothing reads**: a node with no value because its steps have not
    /// made a loop, or a path, yet ([`NodeErrorKind::is_unfinished`]),
    /// or a profile with no loop written, whose value is the empty
    /// region. A surface says it quietly. Once
    /// something in the document reads it, it is a failure: this node's,
    /// where it has no value, and the reader's, where the region it reads
    /// is empty.
    #[must_use]
    pub fn unfinished(&self, id: RecipeNodeId) -> bool {
        self.unfinished.contains(&id)
    }

    /// **A scalar variable's value in this run** (D10): at this run's
    /// scalar, each measured value under it the one its measure computed
    /// here, every other input the lane environment's
    /// ([`measure::observe`]). A variable no measure is under is that
    /// environment's reading of it.
    ///
    /// # Errors
    ///
    /// [`measure::ObservedRefusal`]: a measure under it with no value in
    /// this run, or an evaluation that refuses — a variable of no scalar
    /// kind, or one `doc` does not hold, among them.
    pub fn reading<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
        var: crate::VarId,
    ) -> Result<T, measure::ObservedRefusal> {
        let dim = doc.var(var).and_then(|v| v.kind().dimension()).ok_or(
            measure::ObservedRefusal::Expr(EvalError::UnresolvedVar { var }),
        )?;
        measure::observe(doc, &self.env, &Results::of(&self.nodes), var, dim)
    }

    /// **`formula` read in this evaluation**, measured values bound:
    /// [`Self::reading`] for a formula no variable holds, such as a
    /// recorded measurement's `value` (`Recording::measure`).
    ///
    /// # Errors
    ///
    /// As [`Self::reading`].
    pub fn reading_formula<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
        formula: &crate::Formula,
    ) -> Result<T, measure::ObservedRefusal> {
        measure::observe_formula(doc, &self.env, &Results::of(&self.nodes), formula)
    }

    /// [`Self::reading`], its refusal rendered with the node it came
    /// from: a failed measure's own error spoken from `doc`, a poisoned
    /// one's failed ancestor's, and otherwise the standing; an
    /// evaluation's refusal is said at the first measure under `var`,
    /// or none when no measure is. The one ladder every reader of a
    /// value outside an assertion takes.
    pub(crate) fn reading_spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
        var: crate::VarId,
    ) -> Result<T, (Option<RecipeNodeId>, crate::Sentence)>
    where
        T: Copy,
    {
        self.reading(doc, var).map_err(|refusal| match refusal {
            measure::ObservedRefusal::Measure(standing) => {
                self.node_error(standing.node()).map_or_else(
                    || (Some(standing.node()), standing.spoken(doc)),
                    |e| (Some(e.node), e.kind_spoken(doc, self)),
                )
            }
            measure::ObservedRefusal::Expr(source) => (
                doc.observed_outputs(var)
                    .first()
                    .and_then(|out| doc.operation_of(*out)),
                crate::spoken::spoken_by(&source, doc),
            ),
        })
    }

    /// The typed root cause behind a node that produced no value:
    /// `Failed` answers its own error; `Poisoned` answers the nearest
    /// failed ancestor's (one `through` hop: every `through` names a
    /// failed node). `None` for a node that succeeded or has no entry.
    pub fn node_error(&self, id: RecipeNodeId) -> Option<&NodeError> {
        match self.usable(id) {
            Ok(_) | Err(NodeStanding::NotInDocument { .. } | NodeStanding::NotAsked { .. }) => None,
            // Every `through` names a `Failed` entry (the poison
            // propagation writes nothing else there); answering `None`
            // on a broken invariant is fail-honest — the caller sees
            // "no root cause", not a wrong one.
            Err(standing) => self.nodes.get(&standing.failed_node()?)?.error(),
        }
    }
}

/// **Why a node has no value in an evaluation** — its standing, the
/// one vocabulary every door that reads a node's value refuses in.
///
/// Answered by [`Evaluation::usable`]. A door carries it as its
/// refusal's payload under its own subject; its `Display` names the
/// standing — which node, what state, where the repair is — and no
/// door.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeStanding {
    /// The id is not a node of the document this evaluation ran over.
    NotInDocument {
        /// The id asked about.
        node: RecipeNodeId,
    },
    /// **The node is one of the document's that this run was not asked
    /// for**: the evaluation is of some readers and what they read
    /// ([`ReadEvaluation`]), and the door reads past them. Nothing is
    /// known of the node, and a run that is asked for it answers. Never a
    /// standing of an evaluation of the whole document.
    NotAsked {
        /// The node.
        node: RecipeNodeId,
    },
    /// **The node is a family of members and no one value**
    /// ([`Stand::Family`]), bodies included: a reader outside its
    /// binder reads a yield — a member of it, or the family of bodies
    /// it gathers ([`FamilyResult::bodies`]); [`Evaluation::stand`]
    /// holds the members.
    Members {
        /// The node.
        node: RecipeNodeId,
    },
    /// The node itself failed ([`Evaluation::node_error`] answers the
    /// typed cause).
    Failed {
        /// The failed node.
        node: RecipeNodeId,
    },
    /// An ancestor failed, so the node never ran.
    Poisoned {
        /// The node.
        node: RecipeNodeId,
        /// Its nearest failed ancestor, itself [`Self::Failed`].
        through: RecipeNodeId,
    },
}

/// **A block member's place in a loop refusal**: ` at member m` for the
/// one member of a block a refusal names ([`crate::LoopEntry::Each`]),
/// and nothing outside any block.
struct AtMember<'a>(&'a crate::names::MemberAt);

impl core::fmt::Display for AtMember<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.0.as_slice() {
            [] => Ok(()),
            [(_, value)] => write!(f, " at member {value}"),
            several => {
                f.write_str(" at member (")?;
                for (i, (_, value)) in several.iter().enumerate() {
                    if i > 0 {
                        f.write_str(", ")?;
                    }
                    write!(f, "{value}")?;
                }
                f.write_str(")")
            }
        }
    }
}

impl NodeStanding {
    /// The node the standing is of.
    #[must_use]
    pub fn node(self) -> RecipeNodeId {
        match self {
            Self::NotInDocument { node }
            | Self::NotAsked { node }
            | Self::Members { node }
            | Self::Failed { node }
            | Self::Poisoned { node, .. } => node,
        }
    }

    /// The nearest failed ancestor, if the node was poisoned.
    #[must_use]
    pub fn through(self) -> Option<RecipeNodeId> {
        match self {
            Self::Poisoned { through, .. } => Some(through),
            Self::NotInDocument { .. }
            | Self::NotAsked { .. }
            | Self::Members { .. }
            | Self::Failed { .. } => None,
        }
    }

    /// The node whose failure explains the standing, which is where
    /// the repair is: the node itself when it failed, its nearest
    /// failed ancestor when it was poisoned, and `None` when the node
    /// has no entry.
    #[must_use]
    pub fn failed_node(self) -> Option<RecipeNodeId> {
        match self {
            Self::Failed { node } | Self::Poisoned { through: node, .. } => Some(node),
            Self::NotInDocument { .. } | Self::NotAsked { .. } | Self::Members { .. } => None,
        }
    }

    /// The standing of a body the connectedness check counts, as the
    /// checks state it: `a counted body:`, then the standing.
    pub(crate) fn of_counted(self) -> SubjectStanding {
        SubjectStanding("a counted body:", self)
    }

    /// The standing of the node the product slot reads, as the gather
    /// states it: `the body the slot reads:`, then the standing.
    pub(crate) fn of_read(self) -> SubjectStanding {
        SubjectStanding("the body the slot reads:", self)
    }
}

/// [`NodeStanding::of_counted`]'s and [`NodeStanding::of_read`]'s
/// rendering: the one sentence for a subject with no value.
pub(crate) struct SubjectStanding(&'static str, NodeStanding);

impl crate::spoken::Say for SubjectStanding {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        say!(
            f,
            format_args!("{} ", self.0),
            crate::spoken::Said(&self.1, by)
        )
    }
}

impl core::fmt::Display for SubjectStanding {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl crate::spoken::Say for NodeStanding {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        use crate::sentence::Recourse;
        match *self {
            Self::NotInDocument { node } => say!(
                f,
                by.node(node),
                format_args!(
                    " is not a node of the document this evaluation ran over. {}",
                    Recourse(
                        "ask about one of that document's nodes, or evaluate the document the \
                     node is in"
                    )
                )
            ),
            Self::NotAsked { node } => say!(
                f,
                by.node(node),
                format_args!(
                    " was not asked for in this evaluation, which holds what some nodes read \
                     and no more. {}",
                    Recourse("evaluate the whole document, or what this node reads as well")
                )
            ),
            Self::Members { node } => say!(
                f,
                by.node(node),
                format_args!(
                    " is evaluated once per member, so it is no one value. {}",
                    Recourse(
                        "read its members, each one value, one at a time, or read it whole \
                     where a seat takes a family of bodies (a splice, `…xs`)"
                    )
                )
            ),
            Self::Failed { node } => say!(
                f,
                by.node(node),
                " failed, so it has no value — fix the node's own failure"
            ),
            Self::Poisoned { node, through } => say!(
                f,
                by.node(node),
                " is poisoned by the failure at ",
                by.node(through),
                ", so it has no value — the repair is upstream, at ",
                by.node(through)
            ),
        }
    }
}

/// The standing where no document is at hand: each node by its tag.
impl core::fmt::Display for NodeStanding {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl NodeStanding {
    /// **The standing as the frame holding the evaluated document says
    /// it**: each node as `doc` holds it now ([`Doc::spoken`]). A
    /// standing is answered by an evaluation and carried inside values
    /// the evaluation memo reuses, so it holds ids, never a label.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(&self, doc: &Doc<P>) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

impl core::error::Error for NodeStanding {}

/// [`Evaluation::usable`]'s ladder over `node`'s entry in a reader's
/// results, `found`, for the readers that hold them before the
/// [`Evaluation`] exists: the op wiring's input read and the appearance
/// pass. `absent` answers an id the results have no entry for, because
/// only the caller knows whether that id is in the run's order.
pub(in crate::eval) fn usable_in<T: topo::AtRestPolicy + Decide>(
    found: Option<&NodeResult<T>>,
    node: RecipeNodeId,
    absent: impl FnOnce() -> NodeStanding,
) -> Result<&NodeValue<T>, NodeStanding> {
    match found {
        Some(NodeResult::Ok(value)) => Ok(value),
        Some(NodeResult::Members(_)) => Err(NodeStanding::Members { node }),
        Some(NodeResult::Failed(_)) => Err(NodeStanding::Failed { node }),
        Some(NodeResult::Poisoned { through }) => Err(NodeStanding::Poisoned {
            node,
            through: *through,
        }),
        None => Err(absent()),
    }
}

/// **An assertion's evaluated expressions** ([`crate::Claim::exprs`]):
/// a value claim's value and bound, or a clearance's bounds low to
/// high, in that order.
#[derive(Debug)]
pub(crate) struct Payload<T> {
    /// The expressions' values.
    pub(crate) values: Vec<T>,
}

/// One node's outcome (F2 verbatim, spec D2), as the evaluator holds
/// it. Visible inside the evaluator alone: a reader outside it reads
/// what stands for a node ([`Stand`], [`Evaluation::stand`]), why none
/// does ([`NodeStanding`]), and a failure's own error
/// ([`Evaluation::node_error`]).
#[derive(Debug, Clone)]
pub(in crate::eval) enum NodeResult<T: topo::AtRestPolicy + Decide> {
    /// The node evaluated to a value.
    Ok(NodeValue<T>),
    /// **The node evaluated once per member, and is no one value** (D10
    /// `[repetition]`): a node inside a binder, whatever its members are.
    /// It holds its members and nothing whole. A reader of one member
    /// reads that member; a reader of a yield of bodies gathers the
    /// family of bodies its port yields ([`FamilyResult::bodies`]). One
    /// family is shared by every view of it (a member's
    /// [`NodeValue::family`], a reader's [`wire::View`]) and never copied.
    Members(Arc<FamilyResult<T>>),
    /// The node itself failed — the typed root cause.
    Failed(NodeError),
    /// An ancestor failed; this node never ran (GQ2: descendants
    /// only). `through` names the NEAREST FAILED ancestor — not
    /// necessarily the root cause of a longer chain, but every
    /// `through` points at a `Failed` entry, so the chain is walkable
    /// in one hop per poisoned run.
    Poisoned {
        /// The nearest failed ancestor.
        through: RecipeNodeId,
    },
}

impl<T: topo::AtRestPolicy + Decide> NodeResult<T> {
    /// **The output-body index of the body `body` of its port `port`'s
    /// table**: a family's body at its member's place
    /// ([`FamilyResult::index_of`]), a split's half at its own, any other
    /// value's as it stands. `None` where it has no value.
    pub(crate) fn output_index(&self, port: u8, body: u32) -> Option<u32> {
        Some(match self {
            Self::Members(family) => family.index_of(port, body),
            result => match &result.value()?.payload {
                ValuePayload::Split { .. } => u32::from(port),
                _ => body,
            },
        })
    }

    /// The successful value, if this result is `Ok`.
    pub(in crate::eval) fn value(&self) -> Option<&NodeValue<T>> {
        match self {
            Self::Ok(v) => Some(v),
            Self::Members(_) | Self::Failed(_) | Self::Poisoned { .. } => None,
        }
    }

    /// The family of members, if the node is no one value
    /// ([`Self::Members`]).
    pub(in crate::eval) fn family(&self) -> Option<&Arc<FamilyResult<T>>> {
        match self {
            Self::Members(family) => Some(family),
            Self::Ok(_) | Self::Failed(_) | Self::Poisoned { .. } => None,
        }
    }

    /// **The node's content key**, if it evaluated: its value's, or a
    /// family's, over its members' ([`NodeValue::content_key`]).
    pub(in crate::eval) fn content_key(&self) -> Option<ContentKey> {
        match self {
            Self::Ok(v) => Some(v.content_key),
            Self::Members(family) => Some(family.content_key),
            Self::Failed(_) | Self::Poisoned { .. } => None,
        }
    }

    /// The typed failure, if this node ITSELF failed. A poisoned
    /// node answers `None` — its own entry carries no error; the root
    /// cause lives at its `through` (or ask [`Evaluation::node_error`],
    /// which walks the hop).
    pub(in crate::eval) fn error(&self) -> Option<&NodeError> {
        match self {
            Self::Failed(e) => Some(e),
            Self::Ok(_) | Self::Members(_) | Self::Poisoned { .. } => None,
        }
    }
}

/// **Where a name table is read** (NAMES N1, the scope): a read of an
/// output variable, or a node named alone, which is its one output
/// that carries names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum At {
    /// A node named alone: its one named output.
    Node(RecipeNodeId),
    /// An output variable.
    Read(crate::VarId),
}

impl From<RecipeNodeId> for At {
    fn from(node: RecipeNodeId) -> Self {
        Self::Node(node)
    }
}

impl From<crate::VarId> for At {
    fn from(var: crate::VarId) -> Self {
        Self::Read(var)
    }
}

/// **The names one output variable carries** (N1, N4): its name
/// table — every boundary entity of the output's bodies,
/// `StableName ↔` (body, arena key) — and the fragment groups the
/// emitter formed beside it ([`crate::names::FragmentGroups`], the
/// membership the diagnosis ladder's group-size rung counts; not
/// persisted, like the verdict log).
#[derive(Debug, Clone, Default)]
pub struct OutputNames {
    table: Arc<NameTable>,
    groups: Arc<crate::names::FragmentGroups>,
}

impl OutputNames {
    /// An output's names and groups.
    pub(crate) fn new(table: Arc<NameTable>, groups: Arc<crate::names::FragmentGroups>) -> Self {
        Self { table, groups }
    }

    /// The output's name table.
    pub fn table(&self) -> &NameTable {
        &self.table
    }

    /// The fragment groups minted beside it.
    pub fn groups(&self) -> &crate::names::FragmentGroups {
        &self.groups
    }

    /// The table, shared.
    pub(crate) fn shared_table(&self) -> Arc<NameTable> {
        Arc::clone(&self.table)
    }

    /// The groups, shared.
    pub(crate) fn shared_groups(&self) -> Arc<crate::names::FragmentGroups> {
        Arc::clone(&self.groups)
    }
}

/// **A family of members, which is no one value** (D10 `[repetition]`,
/// [`Stand::Family`]): each member's value, and what the family
/// carries of them together. It has no payload and no output of its own.
/// A reader of one member reads that member (`xs[i]`); a reader of the
/// family of bodies one of its ports yields gathers them through
/// [`Self::bodies`], the one door.
#[derive(Debug)]
pub struct FamilyResult<T: topo::AtRestPolicy + Decide> {
    /// The node evaluated once per member.
    pub node: RecipeNodeId,
    /// Each member's value, in index order.
    pub members: Arc<members::Members<T>>,
    /// Its members' carries, each its own ([`Carry::of_family`]).
    pub carry: Carry<T>,
    /// Its members' coincidences, in member order.
    pub coincidences: Arc<[crate::coincide::NamedCoincidence]>,
    /// Its members' verdict logs, in member order.
    pub verdicts: Arc<VerdictLog>,
    /// Its members' escalation logs, in member order.
    pub escalations: Arc<EscalationLog>,
    /// Its members' marks, in member order.
    pub marks: Arc<MarkLog>,
    /// Its content key, over its members' ([`NodeValue::content_key`]).
    pub content_key: ContentKey,
    /// Its naming key, over its members' ([`NodeValue::naming_key`]).
    pub naming_key: NamingKey,
    /// What its scope registered and decided, its members' with it
    /// ([`NodeValue::sym`]).
    pub sym: Arc<geom_core::sym::NodeRecord>,
    /// The family of bodies each port gathers, once ([`Self::bodies`]).
    /// A family is shared, never cloned ([`Stand::Family`]), so
    /// every reader of one run gathers it once.
    pub(crate) gathered: Gathered<T>,
    /// Its last gather as a product ([`NodeValue`]'s `whole`).
    pub(crate) whole: Arc<crate::product::KeptGather<T>>,
}

/// **A family's gather memo** ([`FamilyResult::bodies`]): each port's
/// family of bodies, gathered at most once. A cache, not a part of the
/// result: its `Debug` says nothing of what it holds, so a result reads
/// the same whether or not a reader has gathered it yet.
#[derive(Clone)]
pub(crate) struct Gathered<T: topo::AtRestPolicy + Decide>(
    [std::sync::OnceLock<FamilyBodies<T>>; 2],
);

impl<T: topo::AtRestPolicy + Decide> Default for Gathered<T> {
    fn default() -> Self {
        Self(Default::default())
    }
}

impl<T: topo::AtRestPolicy + Decide> std::fmt::Debug for Gathered<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Gathered")
    }
}

impl<T: topo::AtRestPolicy + Decide> FamilyResult<T> {
    /// **This family served again**, where a run reused every member of
    /// it: its own members, names and kept gathers, for the run to write
    /// its scope's record on.
    fn served(&self) -> Self {
        Self {
            node: self.node,
            members: Arc::clone(&self.members),
            carry: self.carry.clone(),
            coincidences: Arc::clone(&self.coincidences),
            verdicts: Arc::clone(&self.verdicts),
            escalations: Arc::clone(&self.escalations),
            marks: Arc::clone(&self.marks),
            content_key: self.content_key,
            naming_key: self.naming_key,
            sym: Arc::clone(&self.sym),
            gathered: self.gathered.clone(),
            whole: Arc::clone(&self.whole),
        }
    }

    /// The family word it lands in, for typed operand mismatches, as
    /// [`ValuePayload::kind_name`] says a value's: `family`.
    pub fn kind_name(&self) -> &'static str {
        family::FAMILY
    }

    /// **Whether it is a family of bodies**: each member one body (a
    /// `Body` value or a boolean's result, empty or not), so its read
    /// is its port 0's bodies — as a split's members, two halves at two
    /// ports, and a measure's, no body, are not.
    pub fn of_bodies(&self) -> bool {
        self.members
            .members
            .iter()
            .all(|(_, member)| member.payload.one_body().is_some())
    }

    /// **The ports its members hold bodies at**: port 0 for a family
    /// of bodies, ports 0 and 1 (a split's two halves) for a family of
    /// splits, none for a family of anything else. Each is gathered when
    /// the family is made ([`members::family_value`]), so a naming
    /// refusal fails the node then, as one value's would.
    pub fn ports(&self) -> &'static [u8] {
        let splits = |(_, member): &(Vec<u32>, NodeValue<T>)| {
            matches!(member.payload, ValuePayload::Split { .. })
        };
        if self.of_bodies() {
            &[0]
        } else if self.members.members.iter().all(splits) {
            &[0, 1]
        } else {
            &[]
        }
    }

    /// **The family of bodies its output `port` yields** (D10
    /// `[repetition]`): each member's body at that port, at its place in
    /// index order, `None` at a place that holds none (a boolean's empty
    /// result, a split's empty half), with each place's carry and own
    /// names, and the one name table over them all. The one door a reader
    /// of a family's bodies takes; gathered when the family is made, at
    /// each of its [`Self::ports`], and kept.
    ///
    /// # Errors
    ///
    /// A port its members hold no body at (a measure's, an assertion's,
    /// a profile's or a datum's family, or an axis or a space beside its
    /// members' bodies) refuses as the operand it is not, in its own word.
    /// Nothing else refuses here: a family whose names do not gather
    /// failed when it was made.
    pub fn bodies(&self, port: u8) -> Result<&FamilyBodies<T>, NodeErrorKind> {
        let slot = self.gathered.0.get(usize::from(port));
        if let Some(bodies) = slot.and_then(|slot| slot.get()) {
            return Ok(bodies);
        }
        // Beside its members' bodies: a revolve's axis, a split's tool, an
        // operation's space.
        let ports = self.ports();
        let beside = !ports.is_empty() && !ports.contains(&port);
        let Some(slot) = slot.filter(|_| !beside) else {
            return Err(wire::not_of_bodies(self));
        };
        let gathered = wire::gather_bodies(self, port)?;
        Ok(slot.get_or_init(|| gathered))
    }

    /// **Its bodies, as a family of bodies**: [`Self::bodies`] at port 0,
    /// where each member is one body ([`Self::of_bodies`]). The door a
    /// reader takes that wants one body per member, which a family of
    /// splits, two halves at two ports, does not answer: a `(node, index)`
    /// body address reads that through [`Self::read_at`].
    ///
    /// # Errors
    ///
    /// A family that is not of bodies refuses as the operand it is not.
    pub fn bodies_of_family(&self) -> Result<&FamilyBodies<T>, NodeErrorKind> {
        if !self.of_bodies() {
            return Err(wire::not_of_bodies(self));
        }
        self.bodies(0)
    }

    /// **The port and the place that output body `index` of this family is
    /// at**, the index a `(node, index)` body address carries: a family of
    /// bodies' at place `index` of port 0, a family of splits' at its
    /// member's place of its half's port, the members in index order and
    /// each member's two halves in turn
    /// ([`crate::names::SplitHalf::of_member_body`]). `None` for a family
    /// whose members hold no body. A place past the family's is answered
    /// here and holds none in [`FamilyBodies::body_at`].
    pub fn read_at(&self, index: u32) -> Option<(u8, u32)> {
        match self.ports() {
            [] => None,
            [port] => Some((*port, index)),
            _ => {
                let (member, half) = crate::names::SplitHalf::of_member_body(index);
                Some((half.port(), member))
            }
        }
    }

    /// **The output body at place `place` of port `port`**: the inverse of
    /// [`Self::read_at`].
    pub fn index_of(&self, port: u8, place: u32) -> u32 {
        match crate::names::SplitHalf::of_output_body(u32::from(port)) {
            Some(half) if self.ports().len() > 1 => half.member_body(place),
            _ => place,
        }
    }

    /// **Every body it holds, with its output-body index**
    /// ([`Self::index_of`]), in index order: an empty place holds none and
    /// shifts no other's index. `None` for a family whose members hold no
    /// body.
    pub(crate) fn indexed(&self) -> Option<Vec<IndexedBody<'_, T>>> {
        let ports = self.ports();
        if ports.is_empty() {
            return None;
        }
        let mut held: Vec<_> = ports
            .iter()
            .flat_map(|&port| {
                let bodies = self
                    .bodies(port)
                    .unwrap_or_else(|_| unreachable!("a family holds bodies at each of its ports"));
                bodies
                    .places
                    .iter()
                    .zip(0_u32..)
                    .map(move |(place, at)| (port, at, place))
            })
            .filter_map(|(port, at, place)| {
                Some((self.index_of(port, at), place.body.as_ref()?, &place.carry))
            })
            .collect();
        held.sort_unstable_by_key(|&(index, ..)| index);
        Some(held)
    }
}

/// **One body of a family with its output-body index**, and what it
/// carries ([`FamilyResult::indexed`]).
pub(crate) type IndexedBody<'a, T> = (u32, &'a Framed<T>, &'a Carry<T>);

/// **One place of a family of bodies** ([`FamilyBodies`]).
#[derive(Debug, Clone)]
pub struct FamilyPlace<T: topo::AtRestPolicy + Decide> {
    /// Its index values, one per index of the family, outermost first.
    pub at: Vec<u32>,
    /// Its body, `None` at a place that holds none.
    pub body: Option<Framed<T>>,
    /// What its body carries ([`Carry`]), as its member keyed it.
    pub carry: Carry<T>,
    /// Its own names, as its member named its body (at body 0).
    pub(crate) names: OutputNames,
}

/// **A family of bodies, as a read of one port gathers it** (D10
/// `[repetition]`, [`FamilyResult::bodies`]): one place per member, in
/// index order, and the family's one name table, each body named at its
/// place `Member { at, of }`. Total: a place that holds no body is
/// `None`, and each reader states its own rule for it.
#[derive(Debug, Clone)]
pub struct FamilyBodies<T: topo::AtRestPolicy + Decide> {
    /// The indices the family reaches, outermost first.
    pub over: Arc<[crate::VarId]>,
    /// Each place, in index order.
    pub places: Vec<FamilyPlace<T>>,
    /// The family's one name table, each body at its place.
    pub(crate) names: OutputNames,
    /// Its places' carries together, each its own ([`Carry::of_family`]).
    pub carry: Carry<T>,
}

impl<T: topo::AtRestPolicy + Decide> FamilyBodies<T> {
    /// Its bodies, `None` at a place that holds none, in place order.
    pub fn bodies(&self) -> impl Iterator<Item = Option<&Framed<T>>> {
        self.places.iter().map(|place| place.body.as_ref())
    }

    /// **The body at place `k`**, `None` where the place holds none or
    /// is past the family's places: the body a `(node, k)` address reads.
    pub fn body_at(&self, k: u32) -> Option<&Framed<T>> {
        usize::try_from(k)
            .ok()
            .and_then(|k| self.places.get(k))
            .and_then(|place| place.body.as_ref())
    }

    /// The family's one name table.
    pub fn table(&self) -> &NameTable {
        self.names.table()
    }

    /// The index values at `place`, each with its index.
    pub fn member_at(&self, place: usize) -> crate::names::MemberAt {
        self.over
            .iter()
            .copied()
            .zip(self.places[place].at.iter().copied())
            .collect()
    }
}

/// **What stands for a node that built**: one value, or a family that
/// is no one value (D10 `[repetition]`, a node evaluated once per
/// member). The read [`Evaluation::stand`] and [`Evaluation::stands`]
/// answer, a node with neither answering its [`NodeStanding`]; what a
/// node's keys and its scope's record read of its upstream
/// ([`wire::SeenRead`]). Its keys, logs, carry and coincidences are each
/// a value's own or a family's, its members' in member order.
#[derive(Debug)]
pub enum Stand<'v, T: topo::AtRestPolicy + Decide> {
    /// One value.
    Value(&'v NodeValue<T>),
    /// A family that is no one value.
    Family(&'v FamilyResult<T>),
}

impl<T: topo::AtRestPolicy + Decide> Clone for Stand<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: topo::AtRestPolicy + Decide> Copy for Stand<'_, T> {}

impl<'v, T: topo::AtRestPolicy + Decide> Stand<'v, T> {
    /// The one value, if it is one ([`Self::Value`]).
    #[must_use]
    pub fn value(self) -> Option<&'v NodeValue<T>> {
        match self {
            Self::Value(v) => Some(v),
            Self::Family(_) => None,
        }
    }

    /// The family, if it is one ([`Self::Family`]).
    #[must_use]
    pub fn family(self) -> Option<&'v FamilyResult<T>> {
        match self {
            Self::Value(_) => None,
            Self::Family(f) => Some(f),
        }
    }

    /// Its content key.
    #[must_use]
    pub fn content_key(self) -> ContentKey {
        match self {
            Self::Value(v) => v.content_key,
            Self::Family(f) => f.content_key,
        }
    }

    /// Its naming key.
    #[must_use]
    pub fn naming_key(self) -> NamingKey {
        match self {
            Self::Value(v) => v.naming_key,
            Self::Family(f) => f.naming_key,
        }
    }

    /// What its scope registered and decided ([`NodeValue::sym`]).
    #[must_use]
    pub fn sym(self) -> &'v Arc<geom_core::sym::NodeRecord> {
        match self {
            Self::Value(v) => &v.sym,
            Self::Family(f) => &f.sym,
        }
    }

    /// What it carries ([`NodeValue::carry`]; a family's, each member's
    /// its own, [`Carry::of_family`]).
    #[must_use]
    pub fn carry(self) -> &'v Carry<T> {
        match self {
            Self::Value(v) => &v.carry,
            Self::Family(f) => &f.carry,
        }
    }

    /// The least work factor at which it would have been answered
    /// ([`NodeValue::need`]; a family's, what its members needed
    /// together). The whole run's is [`Evaluation::work_need`].
    #[must_use]
    pub fn need(self) -> geom_core::WorkNeed {
        match self {
            Self::Value(v) => v.need,
            Self::Family(f) => f.members.members.iter().map(|(_, v)| v.need).collect(),
        }
    }

    /// Its coincidences ([`NodeValue::coincidences`]).
    #[must_use]
    pub fn coincidences(self) -> &'v Arc<[crate::coincide::NamedCoincidence]> {
        match self {
            Self::Value(v) => &v.coincidences,
            Self::Family(f) => &f.coincidences,
        }
    }

    /// What its door could not read of the cells it made
    /// ([`NodeValue::unread`]), a family's members' in member order.
    pub(crate) fn unread(self) -> Vec<(u8, topo::ValidationError)> {
        match self {
            Self::Value(v) => v.unread.to_vec(),
            Self::Family(f) => {
                let members = f.members.members.iter();
                members.flat_map(|(_, v)| v.unread.to_vec()).collect()
            }
        }
    }

    /// What material its door added does to its result's other solids
    /// ([`NodeValue::added`]), a family's members' in member order, each its member's copy.
    pub(crate) fn added(self) -> Vec<crate::checks::at_rest::AddedReading> {
        match self {
            Self::Value(v) => v.added.to_vec(),
            Self::Family(f) => (0u32..)
                .zip(&f.members.members)
                .flat_map(|(k, (_, v))| v.added.iter().map(move |o| o.clone().of_member(k)))
                .collect(),
        }
    }

    /// Its verdict log ([`NodeValue::verdicts`]).
    #[must_use]
    pub fn verdicts(self) -> &'v Arc<VerdictLog> {
        match self {
            Self::Value(v) => &v.verdicts,
            Self::Family(f) => &f.verdicts,
        }
    }

    /// Its escalation log ([`NodeValue::escalations`]).
    #[must_use]
    pub fn escalations(self) -> &'v Arc<EscalationLog> {
        match self {
            Self::Value(v) => &v.escalations,
            Self::Family(f) => &f.escalations,
        }
    }

    /// Its marks ([`NodeValue::marks`]).
    #[must_use]
    pub fn marks(self) -> &'v Arc<MarkLog> {
        match self {
            Self::Value(v) => &v.marks,
            Self::Family(f) => &f.marks,
        }
    }
}

/// A successful node value (spec D2): the op-appropriate payload plus
/// the reserved witness slot and the node's content key.
#[derive(Debug, Clone)]
pub struct NodeValue<T: topo::AtRestPolicy + Decide> {
    /// What the node's op produced.
    pub payload: ValuePayload<T>,
    /// **The names each output carries** (NAMES N1, the scope), by
    /// port: a name is scoped by the variable that holds its body, so
    /// a split's two halves are two tables and an operation with one
    /// body output has one. Reached only through
    /// [`Evaluation::table`] (and, in the evaluator, the read it
    /// resolves to): a table is the variable's, never the node's.
    /// Rides the value, so memo reuse transfers names with geometry
    /// (the content key is the proof).
    outputs: Arc<[OutputNames]>,
    /// **What its body carries from its source** ([`Carry`]): its
    /// records, the findings of the documents below, its pieces and
    /// their door's census, and how many parts it is. Rides the value,
    /// so memo reuse transfers them with the geometry they are keyed
    /// into.
    pub carry: Carry<T>,
    /// **The coincidences the node's op decided from values**
    /// ([`crate::coincide`]), in decision order, each cell named in the
    /// table of the input the decision read, so a row survives a later
    /// merge or split of its cells. The one home of every row its
    /// evaluation decided, and of every row its records cite
    /// ([`topo::Backing::Decided`]`(k)` is row `k`): a `⊔`'s census
    /// rows, each cell named by the read its member entered through; a
    /// cut of a `⊔`'s pieces lists each piece's rows, then its census's.
    /// At a family it is each member's own: a member's records cite its
    /// own list, and the family's ([`FamilyResult::coincidences`]) is
    /// the members' lists one after another. A function of the evaluation, as
    /// the verdicts are, so no content key reads it; it rides the value
    /// with the names it is spelled in.
    pub coincidences: Arc<[crate::coincide::NamedCoincidence]>,
    /// **A placement's solved motion** (D10): where its copy sits
    /// relative to its source, `None` for a copy the identity
    /// bundle places by no map and for every value that is no
    /// placement's. A carried
    /// pose reads it ([`crate::pose::PoseDef::Carried`]).
    pub motion: Option<geom_core::RigidMotion<T>>,
    /// **The least work factor at which the node's op would have
    /// answered** ([`geom_core::WorkNeed`]): the op's own, and none of
    /// what it reads. An instance's is what its part's run needed, whose
    /// findings it holds as well as its product. A function of what the op
    /// answered and not of the factor the run was given, so it rides the
    /// value: one taken from a prior or a store brings the need it was
    /// made with. No key reads it. **Not persisted.**
    pub need: geom_core::WorkNeed,
    /// **What the node's door could not read of the cells it made**
    /// against its result's other solids (`docs/DESIGN.md`
    /// `[topology.tiers]`), each with the output it is of: the at-rest
    /// check reports them against that output
    /// ([`crate::checks::at_rest`]). They are this node's, so no copy of
    /// its body carries them. **Not persisted.**
    pub(crate) unread: Arc<[(u8, topo::ValidationError)]>,
    /// **What material the node's door added does to its result's other
    /// solids** (`docs/DESIGN.md` `[topology.tiers]`), reported and kept
    /// as [`Self::unread`] is. **Not persisted.**
    pub(crate) added: Arc<[crate::checks::at_rest::AddedReading]>,
    /// **The family a member stands for**, in one member's view of its
    /// family ([`members`]): what a read of the family whole sees. Its
    /// family opens in `wire::reads` alone, where the node's list of
    /// reads is resolved.
    /// `None` on every value an evaluation keeps.
    pub(crate) family: Option<wire::FamilyOf<T>>,
    /// The node's verdict log (M4 PR 4, N5): every definite predicate
    /// decision made evaluating the node — those made before its
    /// content key (a profile's f64 precompute: the plane read, the
    /// replay, the validation) and the op's alike — in the order made,
    /// recorded through the one
    /// `k_stats` funnel. Scalar-independent data —
    /// same verdicts at f64 and Interval — and the diff-engine
    /// substrate ("both evaluations' verdict logs exist"). Rides the
    /// value, so memo reuse transfers the log with the geometry it
    /// certified (same content key ⇒ same decisions, D9).
    ///
    /// **This log is not persisted, and neither is the strict form
    /// derived from it.** The one persisted projection is
    /// [`crate::resolve::VerdictSummary`] — per-predicate sign
    /// populations, written by [`crate::resolve::verdict_summary`] and
    /// carried by the strict codecs in `crate::persist::strict` — so a
    /// consumer that needs a run's decisions across a process boundary
    /// summarizes; one that needs them in hand reads this.
    pub verdicts: Arc<VerdictLog>,
    /// The node's escalation log: every INDETERMINATE predicate outcome
    /// met evaluating the node, in decision order, recorded in the same
    /// `k_stats` frame as the verdicts. Non-empty on a value only when
    /// the node absorbed an escalation and built anyway — a leaf the
    /// subdivision driver must not certify (E6: every predicate
    /// definite), which is what it reads this for. Rides the value with
    /// the verdicts, for the same reason.
    ///
    /// **Not persisted**, like the verdicts and unlike their summary:
    /// an escalation is a fact about one run at one box, read in hand.
    pub escalations: Arc<EscalationLog>,
    /// **What the node left in the symbolic session**
    /// ([`geom_core::sym::NodeRecord`]): the identities it registered,
    /// which the nodes it feeds read, and what its decisions came to,
    /// which a leaf's receipt sums. Empty at every scalar but a
    /// symbolic one. Rides the value: a function of the node's inputs,
    /// like the verdicts. **Not persisted.**
    pub sym: Arc<geom_core::sym::NodeRecord>,
    /// The candidates the node's pruning queries handed on, placed among
    /// its verdicts ([`geom_core::k_stats::Mark`]): what the comparison
    /// of two runs ([`crate::resolve::compare`]) reads to tell two runs on
    /// one path from two whose pruning parted. No verdict, so no part of
    /// the strict form or the summary. **Not persisted**.
    pub marks: Arc<MarkLog>,
    /// RESERVED empty slot, from the earlier form of the sketch
    /// contract; it goes when `docs/DESIGN.md` `[sketches]` is built.
    pub witness: WitnessSlot,
    /// The node's input-content hash (spec D4) — the memo currency.
    pub content_key: ContentKey,
    /// The node's recursive NAMING key (issue #95 disposition 2, M4
    /// PR 5): memo reuse of the whole value requires BOTH keys to
    /// match — content certifies the geometry, naming certifies the
    /// node-id-embedding names half (see [`NamingKey`]).
    pub naming_key: NamingKey,
    /// **Its last gather as a product read whole**, or as the holder of
    /// a picked piece ([`crate::product::KeptGather`]), kept for the
    /// evaluations that reuse the value.
    pub(crate) whole: Arc<crate::product::KeptGather<T>>,
}

impl<T: topo::AtRestPolicy + Decide> NodeValue<T> {
    /// **The names output `port` carries**: the one indexer of
    /// [`NodeValue::outputs`], private to the evaluator. Everything
    /// outside it reads a table by the variable that holds its body
    /// ([`Evaluation::table`]).
    pub(crate) fn output(&self, port: u8) -> Option<&OutputNames> {
        self.outputs.get(usize::from(port))
    }

    /// **The contact records of a value of one body**, read off the
    /// body that holds them and cited as the value cites them
    /// ([`Carry::contacts`]); none for a value of no body or of
    /// several, whose members carry their own.
    #[must_use]
    pub fn contacts(&self) -> topo::ContactRecords {
        match self.payload.one_body() {
            Some(Some(body)) => self.carry.contacts(body.holding().records()).into_owned(),
            _ => topo::ContactRecords::default(),
        }
    }
}

impl<T: topo::AtRestPolicy + Decide> NodeValue<T> {
    /// **A value read for one pose and never kept**: an op's output with
    /// no log, no key and no space, which a placement's fold reads its
    /// own copy before placement through and drops.
    pub(crate) fn scratch(out: wire::OpOut<T>) -> Self {
        out.assert_cites_listed();
        Self {
            payload: out.payload,
            outputs: out.outputs.into(),
            carry: out.carry,
            coincidences: out.coincidences,
            unread: out.unread,
            added: out.added,
            family: None,
            verdicts: Arc::new(Vec::new()),
            escalations: Arc::new(Vec::new()),
            marks: Arc::default(),
            motion: None,
            need: out.need,
            witness: WitnessSlot::default(),
            content_key: ContentKey(0),
            naming_key: NamingKey(0),
            sym: Arc::default(),
            whole: Arc::default(),
        }
    }
}

/// **Hand-built values and evaluations** (`test-support`): for rows that
/// probe a door on a table no evaluation mints. Each node's names are
/// its one output's, read through a variable minted from its id.
#[cfg(any(test, feature = "test-support"))]
impl NodeValue<f64> {
    /// An empty boolean's value whose one output carries `table` and
    /// `groups`, with `verdicts` as its log.
    #[must_use]
    pub fn hand_built(
        table: NameTable,
        groups: crate::names::FragmentGroups,
        verdicts: VerdictLog,
    ) -> Self {
        Self {
            payload: ValuePayload::Boolean(BooleanValue::Empty),
            outputs: vec![OutputNames::new(Arc::new(table), Arc::new(groups))].into(),
            carry: Carry::default(),
            coincidences: Arc::new([]),
            unread: Arc::new([]),
            added: Arc::new([]),
            verdicts: Arc::new(verdicts),
            escalations: Arc::new(vec![]),
            marks: Arc::default(),
            motion: None,
            need: geom_core::WorkNeed::ONE,
            family: None,
            witness: WitnessSlot::default(),
            content_key: ContentKey(0),
            naming_key: NamingKey(0),
            sym: Arc::default(),
            whole: Arc::default(),
        }
    }

    /// The value with output `port`'s table replaced by `table`.
    ///
    /// # Panics
    ///
    /// If the value has no output `port`.
    pub fn replace_table(&mut self, port: u8, table: NameTable) {
        let mut outputs = self.outputs.to_vec();
        let at = &mut outputs[usize::from(port)];
        *at = OutputNames::new(Arc::new(table), Arc::clone(&at.groups));
        self.outputs = outputs.into();
    }
}

#[cfg(any(test, feature = "test-support"))]
impl<T: topo::AtRestPolicy + Decide> Evaluation<T> {
    /// **A refusal planted in this run's build of a part**: `node` of the
    /// part `part` names refused, as a tier-3 refusal inside the part at
    /// this scalar would leave it, so a dual bound to this run refuses it
    /// inside that part ([`evaluate_recorded`]). `false` where the run
    /// carries no row for the part at `tol`'s ε.
    pub fn plant_part_refusal(
        &mut self,
        part: crate::DocRef,
        tol: Tol,
        node: RecipeNodeId,
    ) -> bool {
        Arc::make_mut(&mut self.parts).plant_refusal((part, tol.eps().to_bits()), node)
    }

    /// **This run, holding no build of the part `part` names**, as a run
    /// that never entered it: a dual bound to it refuses every instance of
    /// that part before the part is entered. `false` where it held none.
    pub fn forget_part(&mut self, part: crate::DocRef, tol: Tol) -> bool {
        Arc::make_mut(&mut self.parts).forget((part, tol.eps().to_bits()))
    }

    /// **The node's value, to doctor in place**: `None` where the node
    /// holds no one value.
    pub fn value_mut(&mut self, id: RecipeNodeId) -> Option<&mut NodeValue<T>> {
        match Arc::make_mut(self.nodes.get_mut(&id)?) {
            NodeResult::Ok(value) => Some(value),
            NodeResult::Members(_) | NodeResult::Failed(_) | NodeResult::Poisoned { .. } => None,
        }
    }

    /// **Every value this run holds, to doctor in place**, by id; a
    /// node that holds no one value is passed over.
    pub fn values_mut(&mut self) -> impl Iterator<Item = (RecipeNodeId, &mut NodeValue<T>)> {
        self.nodes
            .iter_mut()
            .filter_map(|(&id, result)| match Arc::make_mut(result) {
                NodeResult::Ok(value) => Some((id, value)),
                NodeResult::Members(_) | NodeResult::Failed(_) | NodeResult::Poisoned { .. } => {
                    None
                }
            })
    }

    /// **A failure planted in this run** at `error.node`, as the run
    /// would leave it had the node itself refused with `error`.
    pub fn plant_failure(&mut self, error: NodeError) {
        self.nodes
            .insert(error.node, Arc::new(NodeResult::Failed(error)));
    }

    /// **A value planted in this run** at `id`, as the run would leave
    /// it had the node built `value`.
    pub fn plant_value(&mut self, id: RecipeNodeId, value: NodeValue<T>) {
        self.nodes.insert(id, Arc::new(NodeResult::Ok(value)));
    }
}

#[cfg(any(test, feature = "test-support"))]
impl Evaluation<f64> {
    /// A completed evaluation of `document` at `tol`, holding the values
    /// `nodes` in `order`, each node's one output read through the
    /// variable [`Self::hand_read`] mints for it.
    #[must_use]
    pub fn hand_built(
        document: crate::DocumentId,
        order: Vec<RecipeNodeId>,
        nodes: BTreeMap<RecipeNodeId, NodeValue<f64>>,
        tol: Tol,
    ) -> Self {
        let nodes: results::Settled<f64> = nodes
            .into_iter()
            .map(|(id, value)| (id, Arc::new(NodeResult::Ok(value))))
            .collect();
        let reads = OutputPorts::hand_built(
            nodes
                .keys()
                .map(|&node| (Self::hand_read(node), (node, 0)))
                .collect(),
        );
        Self {
            epoch: crate::eval::Epoch::mint(),
            document,
            pin: None,
            tolerance: tolerance_of(tol),
            lane: RunLane::default(),
            boolean_sweep: topo::SweepStrategy::Realized,
            allowance: geom_core::WorkAllowance::ONE,
            whole_refusal: false,
            prior_refused: None,
            recomputed: order.len(),
            order,
            nodes,
            written: BTreeMap::new(),
            unfinished: BTreeSet::new(),
            reused: 0,
            part_evaluations: 0,
            appearance: AppearanceResolution::default(),
            env: crate::expr::VarEnv::default(),
            reads: Arc::new(reads),
            sourced: Arc::default(),
            spaces: Arc::default(),
            parts_sym: Vec::new(),
            sym_table: geom_core::sym::table(),
            parts: Arc::new(parts::Carried::none()),
            rebuild: None,
            resolver: None,
        }
    }

    /// The variable a hand-built evaluation reads `node`'s output by.
    #[must_use]
    pub fn hand_read(node: RecipeNodeId) -> crate::VarId {
        crate::VarId(node.0)
    }
}

/// One evaluation's per-node verdict vector (the [`NodeValue::verdicts`]
/// payload): [`geom_core::k_stats::Verdict`]s in decision order.
pub type VerdictLog = Vec<geom_core::k_stats::Verdict>;

/// One node's candidate marks ([`NodeValue::marks`]).
pub type MarkLog = Vec<geom_core::k_stats::Mark>;

/// One node's escalations (the [`NodeValue::escalations`] and
/// [`NodeError::escalations`] payload):
/// [`geom_core::k_stats::Escalation`]s in decision order.
pub type EscalationLog = Vec<geom_core::k_stats::Escalation>;

/// The sketch solver's solved-assignment slot, as a type stub (spec
/// D2): no solver is in the tree, and the stub goes when
/// `docs/DESIGN.md` `[sketches]` is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WitnessSlot {}

/// The op-appropriate value a node evaluates to (spec D2's
/// "`Vec<Body<T>>`-shaped output (op-appropriate)", made typed per op
/// family; spec D3 fixes each node's semantics).
#[derive(Debug, Clone)]
pub enum ValuePayload<T: topo::AtRestPolicy + Decide> {
    /// A validated profile (D3: replayed from the node's program
    /// through the driver, then the profile crate's validation door),
    /// its naming anchor, and the radius expression each
    /// of its edges is authored at ([`ProfileValue`]).
    Profile(Arc<ProfileValue<T>>),
    /// A path (D10 `[variables.kinds]`, `Path`): the planar open chain
    /// its program replays to (`profile::replay_open`), in its own
    /// coordinates.
    Path(Arc<PathValue<T>>),
    /// A single body: every one-body op (extrude, revolve, the tubes,
    /// loft, sweep, blends, shell, union, assemble, instantiate) and a
    /// `Place` of one body (a placement over a family is evaluated once per
    /// member, each one body).
    Body(Framed<T>),
    /// A boolean's result: a body with its contact records, or the
    /// typed empty success (F8; D3).
    Boolean(BooleanValue<T>),
    /// Split's BOTH parts, role-tagged by field (D3).
    Split {
        /// Material on the tool plane's normal side.
        above: SplitSide<T>,
        /// Material on the opposite side.
        below: SplitSide<T>,
    },
    /// A `Measure` node's typed F1 quantity (E3): the measured value
    /// in kernel units with the dimension it was measured in. Not
    /// body-denoting — the product gather skips it exactly as it skips
    /// a declaration.
    Measure {
        /// The measured value, in canonical kernel units.
        value: T,
        /// Its F1 dimension, carried FROM the expression rather than
        /// re-derived: the quantity kind rides the expression (E3), so
        /// a reader never has to reconstruct it from the number.
        dim: crate::expr::Dimension,
    },
    /// An `Assertion` node's verdict (E10). REPORT-ONLY: no op in the
    /// vocabulary takes a verdict as an operand, so this payload is
    /// consumed by reports and by nothing else.
    Assertion(crate::measure::AssertionVerdict<T>),
    /// A [`crate::Node::Datum`]'s frame, in its target's coordinates: the
    /// target's axes moved by the motion its bundle solved to
    /// ([`NodeValue::motion`]), its chart left to its readers. Not
    /// body-denoting.
    Datum(crate::mate::DatumFrame<T>),
}

/// **One family word, as a literal** — so [`concat!`] can compose a
/// phrase out of it at compile time, which a `const` cannot be fed
/// to. [`family`]'s consts are defined FROM this macro and
/// [`phrase`]'s are composed from it, so each word is spelled once in
/// the tree and a composed phrase cannot drift from the `found:` word
/// that answers beside it.
// OPERAND-VOCABULARY BEGIN — the region
// `every_family_word_has_exactly_one_const` reads. An arm with no
// const, or a const with no arm, reds that row.
macro_rules! family_word {
    (pose) => {
        "pose"
    };
    (profile) => {
        "profile"
    };
    (path) => {
        "path"
    };
    (body) => {
        "body"
    };
    (boolean) => {
        "boolean"
    };
    (split) => {
        "split"
    };
    (measure) => {
        "measure"
    };
    (assertion) => {
        "assertion"
    };
    (family) => {
        "family"
    };
    (datum) => {
        "datum"
    };
}

/// **The family words** — the vocabulary a typed operand mismatch
/// speaks ([`NodeErrorKind::WrongOperand`]'s `found` and `expected`),
/// written once. [`ValuePayload::kind_name`] says them over a value,
/// and `eval::wire`'s operand door says them in the refusals it builds.
pub(crate) mod family {
    pub(crate) const POSE: &str = family_word!(pose);
    pub(crate) const PROFILE: &str = family_word!(profile);
    pub(crate) const PATH: &str = family_word!(path);
    pub(crate) const BODY: &str = family_word!(body);
    pub(crate) const BOOLEAN: &str = family_word!(boolean);
    pub(crate) const SPLIT: &str = family_word!(split);
    pub(crate) const MEASURE: &str = family_word!(measure);
    pub(crate) const ASSERTION: &str = family_word!(assertion);
    pub(crate) const FAMILY: &str = family_word!(family);
    pub(crate) const DATUM: &str = family_word!(datum);
}
// OPERAND-VOCABULARY END

/// **The composed phrases** — every `expected:` a refusal names that is
/// not exactly one family word.
///
/// # The rule
///
/// An `expected:` names what to author, and it comes from a const:
/// [`family`] when it is exactly a value family, this module when it is
/// anything else. **No `expected:` is a literal written at a call
/// site.** The reason is not that two copies of a two-word phrase are
/// expensive to keep in step — they are not — it is that the phrases a
/// document author has to learn are then enumerable in one screen,
/// instead of being the set you get by grepping every refusal that
/// speaks one.
///
/// `found:` never appears here. The door computes it from the value it
/// was handed ([`ValuePayload::kind_name`]), so no site can answer it with the negation of
/// its own `expected:` and leave a reader told twice what the input is
/// not and never what it is.
///
/// # Their shape, and how it is composed
///
/// - **Narrower than a family** ([`phrase::FRAME_POSE`], [`phrase::AXIS_POSE`],
///   [`phrase::PLANE_POSE`]): a variant WITHIN a family. The family word is
///   still in the phrase — and is exactly the word `found:` answers
///   beside it — so it is composed from `family_word!` rather than
///   respelled.
///
/// # What this module is NOT, and where the neighbouring words live
///
/// The rule above governs `expected:` and nothing else. A second
/// user-visible vocabulary sits beside it — the DIRECTION-ROLE words a
/// [`NodeErrorKind::DegenerateDirection`] or
/// [`NodeErrorKind::NonFiniteDirection`] refusal carries, which name the SLOT
/// whose vector would not normalize rather than the kind an operand
/// had to be. They keep their own home beside the arithmetic that
/// raises them (`eval::wire`'s `*_ROLE` consts, `pub(crate)` because
/// the mate solve re-derives the same refusals), and every one of them
/// is a named const rather than a literal at its call site — that half
/// of the rule they do follow.
///
/// They name a vector's role (`"frame x axis"`, `"plane normal"`,
/// `"axis direction"`), not a value family, so they share no word with
/// this module.
pub(crate) mod phrase {
    /// A frame pose: a read that carries a [`super::PoseValue::Frame`].
    pub(crate) const FRAME_POSE: &str = concat!("frame ", family_word!(pose));
    /// An axis pose ([`super::PoseValue::Axis`]).
    pub(crate) const AXIS_POSE: &str = concat!("axis ", family_word!(pose));
    /// A plane pose ([`super::PoseValue::Plane`]).
    pub(crate) const PLANE_POSE: &str = concat!("plane ", family_word!(pose));
    /// A profile drawn on no frame: a loft's section after the first
    /// stands at its station in the first section's axes, and reads no
    /// frame of its own.
    pub(crate) const FREE_PROFILE: &str = concat!("free ", family_word!(profile));
}

impl<T: topo::AtRestPolicy + Decide> ValuePayload<T> {
    /// **Whether this is a profile with no loop written**: the outline
    /// nobody has started, whose value is the empty region.
    #[must_use]
    pub fn is_empty_outline(&self) -> bool {
        matches!(
            self,
            Self::Profile(profile) if profile.written.written_steps().is_empty()
        )
    }

    /// **This value as one body**: its body (a `Body` value or a
    /// boolean's non-empty result), `Some(None)` for a boolean's empty
    /// result, `None` for a value that is no body. The one rule for
    /// "is this one body" every reader of one body asks.
    #[must_use]
    pub fn one_body(&self) -> Option<Option<&Framed<T>>> {
        match self {
            Self::Body(body) | Self::Boolean(BooleanValue::Body { body, .. }) => Some(Some(body)),
            Self::Boolean(BooleanValue::Empty) => Some(None),
            _ => None,
        }
    }

    /// **Whether this value is ∅**, the empty value: the one predicate
    /// every seat that reads ∅ by its algebra asks (`docs/DESIGN.md`
    /// `[topology.conventions]`).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Boolean(BooleanValue::Empty))
    }

    /// **The body at output `index`**: a one-body value's at 0, a
    /// split's half at its port ([`crate::SplitHalf::output_body`]), a
    /// family's member at its place.
    ///
    /// # Errors
    ///
    /// [`crate::InterrogateError::NoSuchBody`] for an index the value
    /// has no body at (an empty half or an empty member among them),
    /// [`crate::InterrogateError::NoBodies`] for a value that holds none.
    pub fn output_body(&self, index: u32) -> Result<&Framed<T>, crate::InterrogateError> {
        crate::names::interrogate::output_body(self, index)
    }

    /// The payload family, for typed operand mismatches: the `family`
    /// word the value lands in.
    pub fn kind_name(&self) -> &'static str {
        match self {
            Self::Profile(_) => family::PROFILE,
            Self::Path(_) => family::PATH,
            Self::Body(_) => family::BODY,
            Self::Boolean(_) => family::BOOLEAN,
            Self::Split { .. } => family::SPLIT,
            Self::Measure { .. } => family::MEASURE,
            Self::Assertion(_) => family::ASSERTION,
            Self::Datum(_) => family::DATUM,
        }
    }
}

/// A boolean node's typed result (F8: ∅ is a value, not an error).
#[derive(Debug, Clone)]
pub enum BooleanValue<T: topo::AtRestPolicy + Decide> {
    /// The regularized result is empty — typed success.
    Empty,
    /// A real result body.
    Body {
        /// The result body.
        body: Framed<T>,
        /// How the kernel produced it. Its contacts, declared or glued
        /// on a decided Zero, surviving into the result (the
        /// `BooleanBody` contract, spec D2), ride the value's carry
        /// ([`Carry::contacts`]) as every body's do.
        kind: BooleanResultKind,
    },
}

/// **The pieces of a body** (D10 `[operations.operators]`): what a
/// `⊔` grafted, one piece per member, each by the variable it read,
/// with its own bodies and names. A placement's copy and an instance
/// carry their source's pieces under their motion, so a pick reads one
/// piece of a copy ([`crate::VarDef::Pick`]) without the copy being
/// cut apart.
#[derive(Debug, Clone)]
pub struct Pieces<T: topo::AtRestPolicy + Decide> {
    /// The node whose names key them, for a `⊔`'s: each piece's names are
    /// spelled in the holder's table under this node, keyed by the
    /// piece's read ([`crate::names::RoleSeg::From`]). `None` for the
    /// pieces of a cut `⊔`, whose own tables spell them as the holder's
    /// does.
    pub by: Option<RecipeNodeId>,
    /// **The instances the holder came in through since it took these**,
    /// innermost first: each marks the holder's names, and so what the
    /// holder calls a piece's ([`Self::spelled`]). A piece's own pieces say
    /// theirs, against the piece, so what is read out of the holder is read
    /// through [`Reached`], which puts the holder's on.
    pub marks: Vec<RecipeNodeId>,
    /// The pieces, in member order.
    pub pieces: Vec<Piece<T>>,
}

/// **One piece of a body** ([`Pieces`]).
#[derive(Debug, Clone)]
pub struct Piece<T: topo::AtRestPolicy + Decide> {
    /// The variable the `⊔` read it through.
    pub read: crate::VarId,
    /// **The instance it entered this document through**, where it is
    /// a part's piece: its `read`, its names and its rows are then
    /// spelled in the part's document, which this one does not resolve
    /// them in. `None` for a piece of this document.
    pub through: Option<crate::RecipeNodeId>,
    /// Its bodies in the holder's space, each at its place: one, or a
    /// family's, `None` at a place that is ∅. A copy holds its source's
    /// pieces under its own map ([`Framed::moved`]).
    pub bodies: Vec<Option<Framed<T>>>,
    /// Whether it is a family, whatever its count, and less the members
    /// the `⊔` leaves out: its names say which member each body is.
    pub family: bool,
    /// Its names, indexing `bodies` by position: the member's own, as the
    /// document that listed it spells them.
    pub table: Arc<crate::names::NameTable>,
    /// What it carries from its member ([`Carry`]): its records,
    /// keyed in `bodies[0]`'s arena, what the census at the `⊔`'s door
    /// carries for it, its own pieces and their door's census.
    pub carry: Carry<T>,
}

impl<T: topo::AtRestPolicy + Decide> Pieces<T> {
    /// `table`, a piece's, with the holder's marks on it: whose names they
    /// are where the piece is read out of the holder.
    pub(crate) fn marked(
        &self,
        table: &Arc<crate::names::NameTable>,
    ) -> Result<Arc<crate::names::NameTable>, crate::names::NamingError> {
        crate::names::marked_through(table, &self.marks)
    }

    /// `table`, the names of the piece read through `read`, as the holder's
    /// own table spells them: keyed by the piece, under the holder's marks.
    pub(crate) fn spelled(
        &self,
        read: crate::VarId,
        table: &Arc<crate::names::NameTable>,
    ) -> Result<Arc<crate::names::NameTable>, crate::names::NamingError> {
        match self.by {
            Some(by) => self.marked(&Arc::new(crate::names::member_view(by, read, table)?)),
            None => self.marked(table),
        }
    }

    /// Whether a piece of the holder's, or a piece within one, has `name`,
    /// as a read of that piece spells it.
    pub(crate) fn names(&self, name: &crate::names::StableName) -> bool {
        let mut own = std::borrow::Cow::Borrowed(name);
        for &instance in self.marks.iter().rev() {
            match (crate::names::PlacedPart { instance }).unmarked(&own) {
                Some(of) => own = std::borrow::Cow::Owned(of),
                None => return false,
            }
        }
        self.pieces.iter().any(|piece| {
            piece.table.denotes(&own).is_some()
                || (piece.carry.pieces.as_ref()).is_some_and(|within| within.names(&own))
        })
    }

    /// The one piece read through `read`; `None` where no piece is, and
    /// where two are (a `⊔` reading one body twice), which a read
    /// cannot tell apart.
    #[must_use]
    pub fn piece(&self, read: crate::VarId) -> Option<&Piece<T>> {
        let mut held = self.pieces.iter().filter(|p| p.read == read);
        let one = held.next()?;
        held.next().is_none().then_some(one)
    }
}

/// **A piece that a path reaches** ([`crate::VarDef::Pick`]), as this
/// document reads it: its names, and what it carries, are the piece's with
/// the marks of the holders gone down through, which the piece alone does
/// not have. So it hands out the two, and not the piece.
pub(crate) struct Reached<'v, T: topo::AtRestPolicy + Decide> {
    piece: &'v Piece<T>,
    /// Every instance on the way to it, innermost first.
    marks: Vec<RecipeNodeId>,
}

impl<'v, T: topo::AtRestPolicy + Decide> Reached<'v, T> {
    /// The piece `path` reaches in `pieces`; the place of the first step
    /// that names none, where one does. An empty path names none.
    pub(crate) fn along(
        pieces: Option<&'v Pieces<T>>,
        path: &[crate::VarId],
    ) -> Result<Self, usize> {
        let mut pieces = pieces;
        let mut marks = Vec::new();
        let mut reached = None;
        for (at, &step) in path.iter().enumerate() {
            let held = pieces.ok_or(at)?;
            let piece = held.piece(step).ok_or(at)?;
            marks.splice(0..0, held.marks.iter().copied());
            pieces = piece.carry.pieces.as_deref();
            reached = Some(piece);
        }
        let piece = reached.ok_or(0usize)?;
        Ok(Self { piece, marks })
    }

    /// **The piece's names as this document spells them**: with the mark of
    /// every instance on the way to it, so that they say which copy it is
    /// of, and in that copy which piece.
    pub(crate) fn names(&self) -> Result<Arc<crate::names::NameTable>, crate::names::NamingError> {
        crate::names::marked_through(&self.piece.table, &self.marks)
    }

    /// **What the piece carries**, its own pieces with the same marks.
    pub(crate) fn carry(&self) -> Carry<T> {
        self.piece.carry.marked(&self.marks)
    }

    /// The read that its `⊔` took it through.
    pub(crate) fn read(&self) -> crate::VarId {
        self.piece.read
    }

    /// Whether it is a family ([`Piece::family`]).
    pub(crate) fn family(&self) -> bool {
        self.piece.family
    }

    /// Its bodies ([`Piece::bodies`]).
    pub(crate) fn bodies(&self) -> &'v [Option<Framed<T>>] {
        &self.piece.bodies
    }
}

/// One side of a split's output (both parts are the node's output,
/// role-tagged — spec D3).
#[derive(Debug, Clone)]
pub enum SplitSide<T: topo::AtRestPolicy + Decide> {
    /// No material on this side.
    Empty,
    /// This side's material as an independent body.
    Body(Framed<T>),
}

// An evaluated pose lives in the pose module (`crate::pose`), beside
// its symmetry; it is re-exported here, where a value payload is read.
pub use crate::pose::PoseValue;

/// A node's typed failure: the wrapped cause plus the node it happened
/// at (spec D2's context contract; slot context lives in
/// [`NodeErrorKind::Expr`] — the PR 1 `NonFiniteResult` obligation).
#[derive(Debug, Clone)]
pub struct NodeError {
    /// The node that failed.
    pub node: RecipeNodeId,
    /// The typed cause.
    pub kind: NodeErrorKind,
    /// Every indeterminate predicate outcome met evaluating the node
    /// before it failed, in decision order (the same frame
    /// [`NodeValue::escalations`] reads on success), whether the
    /// failure came from the op or from a pass before its content key.
    /// This is how a consumer learns that a failure IS an escalation —
    /// and on which margin — without matching on whichever op error
    /// enum `kind` wrapped it in: a kernel refusal that carries an
    /// `Indeterminate` inside its own variant is recorded here too,
    /// because the funnel saw it first. Empty when nothing had decided
    /// yet (an input, a cycle, a slot that does not evaluate).
    ///
    /// **Not persisted**, like [`NodeValue::escalations`]: a failure's
    /// escalations are a fact about one run at one box, read in hand
    /// by the subdivision driver.
    pub escalations: Arc<EscalationLog>,
    /// The definite decisions the node made before it failed, in
    /// decision order ([`NodeValue::verdicts`]'s frame). Not a verdict
    /// vector row: a failed node's row is its standing. The drive reads
    /// it to name a decision a leaf answered otherwise on its way to a
    /// failure. **Not persisted.**
    pub verdicts: Arc<VerdictLog>,
    /// The candidates the node's queries handed on before it failed
    /// ([`NodeValue::marks`]). **Not persisted.**
    pub marks: Arc<MarkLog>,
    /// What the node left in the symbolic session on the way to its
    /// failure ([`NodeValue::sym`]). **Not persisted.**
    pub sym: Arc<geom_core::sym::NodeRecord>,
    /// **The keys the node failed under**: its content and naming keys
    /// where the op ran and refused, as [`NodeValue::content_key`] and
    /// [`NodeValue::naming_key`] name a value; `None` for a failure
    /// before them (an input, a slot, a cycle). A drive serves a refusal
    /// under them and counts it once. **Not persisted.**
    pub keys: Option<(ContentKey, NamingKey)>,
}

/// **What a failed profile, or a failed path, wrote, as far as it got**
/// (a path's one chain is its one loop): each kernel loop
/// replayed at the nominal, on the plane the profile is drawn on, and
/// the places its refusal names on them ([`Evaluation::written`]).
#[derive(Debug, Clone)]
pub struct WrittenLoops {
    /// The frame the profile is drawn on, in its space's coordinates;
    /// `None` for a free profile, whose loops stand on its own `xy`.
    pub frame: Option<geom_core::RigidMotion<f64>>,
    /// One per kernel loop, in the order a refusal's indices count them,
    /// where the program resolved; one per written loop that did not
    /// resolve ([`WrittenLoop::Unresolved`]) where it did not.
    pub loops: Vec<WrittenLoop>,
    /// The places on [`Self::loops`] the refusal names, in its order.
    pub named: Vec<WrittenPlace>,
}

/// One loop of a failed profile ([`WrittenLoops`]).
#[derive(Debug, Clone)]
pub enum WrittenLoop {
    /// The loop replayed whole; validation is what refused, if anything
    /// did.
    Closed(profile::ConstructedLoop<f64>),
    /// The loop's replay refused at a step. `drawn` is the prefix before
    /// it the edit preview draws too
    /// ([`profile::path::prefix::Short`]), `None` where no
    /// leg before it draws; `anchor` is where the loop starts
    /// ([`profile::path::prefix::loop_anchor`]), the place a loop that
    /// drew nothing is at.
    Cut {
        /// The prefix drawn.
        drawn: Option<profile::path::prefix::Prefix>,
        /// Where the loop starts.
        anchor: Option<geom_core::Point2<f64>>,
    },
    /// A written loop some expression of which did not resolve. `drawn`
    /// is what a chain's steps before the first such draw, as
    /// [`Self::Cut`]'s, `None` where they draw no leg and for a whole
    /// loop; `anchor` is where the loop is as far as it resolves (a whole
    /// loop's centre, a chain's start), `None` where that place itself did
    /// not.
    Unresolved {
        /// The prefix drawn.
        drawn: Option<profile::path::prefix::Prefix>,
        /// Where the loop is.
        anchor: Option<geom_core::Point2<f64>>,
    },
}

impl WrittenLoop {
    /// `steps` as read by [`profile::path::prefix::read_loop`].
    pub(crate) fn of(
        read: Result<profile::path::prefix::LoopRead, Box<profile::path::prefix::Short>>,
        steps: &[profile::Step<f64>],
    ) -> Self {
        match read {
            Ok((lp, ..)) => Self::Closed(lp),
            Err(short) => Self::Cut {
                drawn: short.prefix,
                anchor: profile::path::prefix::loop_anchor(steps),
            },
        }
    }
}

/// **A place a refusal names on the loops a failed profile wrote**
/// ([`WrittenLoops::named`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WrittenPlace {
    /// A segment of a whole loop ([`profile::validate::ErrorPlaces::segments`]).
    Segment(profile::SegmentRef),
    /// A whole loop ([`profile::validate::ErrorPlaces::loops`]).
    Loop(usize),
    /// Where a loop refused by its replay or its resolve stops: the tip
    /// of what it drew, or its anchor where it drew none.
    Stop(usize),
}

/// **An evaluation refusal, carried into a document-layer
/// vocabulary** ([`crate::Refusal`]) — [`MateFault::PlacerRefused`](crate::MateFault),
/// [`EditError::PlacementAxis`](crate::EditError),
/// [`PartFault::PartProductFailed`](crate::PartFault) and
/// [`PartFault::PartProductPoisoned`](crate::PartFault) hold one.
pub type NodeRefusal = crate::refusal::Refusal<NodeErrorKind>;

impl NodeRefusal {
    /// The refusal, as the evaluation layer typed it.
    #[must_use]
    pub fn kind(&self) -> &NodeErrorKind {
        self.get()
    }

    /// The refusal as `node`'s own [`NodeError`] renders it, said by
    /// `by`: the line a surface draws for a carried refusal
    /// ([`NodeErrorKind::carried_chain`]), the same words that node's own
    /// tree draws.
    #[must_use]
    pub fn line_at(&self, node: RecipeNodeId, by: crate::spoken::Speaker<'_>) -> crate::Sentence {
        failed_line(node, self.get(), by)
    }
}

/// A node's failure as one line: the node, then its kind's prose, each
/// node said by `by`, and the failing node named once. The one
/// spelling [`NodeError`]'s renderings and [`NodeRefusal::line_at`]
/// share.
fn failed_line(
    node: RecipeNodeId,
    kind: &NodeErrorKind,
    by: crate::spoken::Speaker<'_>,
) -> crate::Sentence {
    sentence!(
        by.node(node),
        " failed: ",
        crate::spoken::Said(kind, by.about(node))
    )
}

/// **What stood a body where the session box refused it**
/// ([`NodeErrorKind::PastSessionBox`]): each door that moves a body
/// says which of these moved it, so the refusal names the value whose
/// edit brings the body in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoodBy {
    /// A placement's map: a place, an instance, or a pattern's placement
    /// at one member ([`NodeErrorKind::MemberRefused`] around it).
    Placement {
        /// The placement.
        placement: RecipeNodeId,
    },
    /// The frame the sweep's profile is drawn on.
    ProfileFrame {
        /// The datum that frame is, where it reads one datum plainly;
        /// `None` for a face's chart or a frame built from poses.
        datum: Option<RecipeNodeId>,
    },
    /// The sweep's own lift along its profile's `z`.
    Lift,
    /// The mirror's reflection across its plane.
    Reflection,
    /// **The computing frame of an operation over copies**: one copy
    /// read into another's frame, where its image is past the box though
    /// each copy stands inside it.
    ComputingFrame {
        /// The operand read, and the operand whose frame it was read
        /// into, where the operation names them; `None` for a gather
        /// (a `⊔`, a distribute's assembly), which reads each copy into
        /// its first's frame.
        operands: Option<[RecipeNodeId; 2]>,
    },
}

impl StoodBy {
    /// **What brings the body in**: the recourse the refusal states, and
    /// the words a client says where it offers no control for it, one
    /// spelling for both.
    #[must_use]
    pub const fn recourse(self) -> &'static str {
        match self {
            Self::Placement { .. } => {
                "edit the placement to stand the copy nearer the origin, or model it at a \
                 smaller size"
            }
            Self::ProfileFrame { datum: Some(_) } => {
                "edit the datum's placement to stand it nearer the origin, or model it at a \
                 smaller size"
            }
            Self::ProfileFrame { datum: None } => {
                "draw the profile on a frame nearer the origin, or model it at a smaller size"
            }
            Self::Lift => {
                "lift it less far, or draw its profile on a frame nearer the origin, or model it \
                 at a smaller size"
            }
            Self::Reflection => {
                "move the mirror's plane, or its source, so the image stands nearer the origin, \
                 or model it at a smaller size"
            }
            Self::ComputingFrame { .. } => "stand the copies nearer one another",
        }
    }
}

/// **Where along its path a path sweep refused**: a leg the path
/// draws, or a corner between two of them. Drawn legs count from zero
/// in the order the path draws them, corners not counted, and are
/// spelled from one; the chain sweep's own count makes each corner a
/// leg of its own (a turn of radius zero), as the sweep's names do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathPlace {
    /// Drawn leg `leg`.
    Leg {
        /// The drawn leg, from zero.
        leg: usize,
    },
    /// The corner where drawn leg `after` ends and the next begins.
    CornerAfter {
        /// The drawn leg before the corner, from zero.
        after: usize,
    },
}

impl PathPlace {
    /// This place spelled in the author's count, with the sweep's own
    /// leg `sweep` (from zero) beside it where corners before it make
    /// the two counts differ: the sweep's names number its legs that
    /// way ([`crate::RoleSeg::Leg`]).
    fn spelled(self, sweep: usize) -> String {
        match self {
            Self::Leg { leg } if leg == sweep => format!("leg {}", leg + 1),
            Self::Leg { leg } => format!("leg {} (the sweep's leg {})", leg + 1, sweep + 1),
            Self::CornerAfter { after } => format!(
                "the corner after leg {} (the sweep's leg {})",
                after + 1,
                sweep + 1
            ),
        }
    }
}

/// **A path sweep's refusal** ([`NodeErrorKind::PathSweep`]). A leg is
/// spelled in the author's count, from one, corners not counted
/// ([`PathPlace`]).
#[derive(Debug, Clone)]
pub enum PathSweepRefusal {
    /// The path doubles back on itself at a cusp, where it has no side
    /// for the section to pivot toward.
    Cusp {
        /// The drawn leg the path doubles back into, from zero.
        leg: usize,
    },
    /// The path has an ellipse arc, and the chain sweep carries a section
    /// along lines and circles' arcs alone: an ellipse turns the section
    /// about no one axis.
    EllipseLeg {
        /// The drawn leg that is an ellipse arc, from zero.
        leg: usize,
    },
    /// The section is not wholly outside a corner's bend: the corner
    /// pivots the section about the axis through the path there, and
    /// the section reaches across it, touches it, or lies wholly inside
    /// the bend. A fillet of a radius past the section's reach inside
    /// the bend turns it clear (DESIGN `[variables.kinds]`, a path
    /// sweep).
    Corner {
        /// The drawn leg before the corner, from zero.
        after: usize,
        /// The chain sweep's refusal at the corner's turn.
        source: Arc<sweep::PathSweepError>,
    },
    /// The section is not wholly outside an arc's bend: it reaches to or
    /// across the axis through the arc's centre, about which the arc
    /// turns it, or lies wholly past it.
    Bend {
        /// The drawn arc leg, from zero.
        leg: usize,
        /// The arc's radius, as drawn.
        radius: geom_core::Told,
        /// The radius that the sweep turns the section at, where it is told
        /// apart from the drawn one ([`profile::Course::Turn`]).
        turned: Option<geom_core::Told>,
        /// How far the section reaches toward the arc's centre from where
        /// the path runs through it.
        reach: geom_core::Told,
        /// The chain sweep's refusal at the arc's turn.
        source: Arc<sweep::PathSweepError>,
    },
    /// The kernel's chain sweep refused ([`sweep::path_sweep()`]), at
    /// `place` where its refusal names a leg.
    Build {
        /// Where along the path, if the refusal names a leg.
        place: Option<PathPlace>,
        /// The chain sweep's refusal.
        source: Arc<sweep::PathSweepError>,
    },
}

impl PathSweepRefusal {
    /// [`Self::Bend`]'s sentence, its lengths in `notation`; nothing for
    /// another arm.
    fn write_bend(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        notation: geom_core::Notation,
    ) -> core::fmt::Result {
        use geom_core::Tell;
        let Self::Bend {
            leg,
            radius,
            turned,
            reach,
            source,
        } = self
        else {
            return Ok(());
        };
        if let Some(turned) = turned {
            return write!(
                f,
                "the arc of {} is drawn with a radius of {}, but it starts off the path's \
                 direction there, within the tolerance, and is so short that the section \
                 turns at a radius of {} to follow the path, and it reaches {} toward the \
                 inside of the bend. Recourse: start the arc along the path's direction, or \
                 make the section smaller",
                PathPlace::Leg { leg: *leg }.spelled(source.leg().unwrap_or(*leg)),
                radius.told_in(notation),
                turned.told_in(notation),
                reach.told_in(notation),
            );
        }
        write!(
            f,
            "the arc of {} bends too tightly for the section: its radius is {}, and the section \
             reaches {} toward the inside of the bend. Recourse: give the arc a radius greater \
             than that reach, or make the section smaller",
            PathPlace::Leg { leg: *leg }.spelled(source.leg().unwrap_or(*leg)),
            radius.told_in(notation),
            reach.told_in(notation),
        )
    }

    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Cusp { leg } => write!(
                f,
                "the path turns back on itself into leg {}, a cusp, so the section has no \
                 side to turn toward there. Recourse: turn the path by a corner or an arc \
                 instead",
                leg + 1
            ),
            Self::EllipseLeg { leg } => write!(
                f,
                "leg {} of the path is an ellipse arc, and a section is swept along lines and \
                 circular arcs only. Recourse: draw the leg as a line or a circular arc",
                leg + 1
            ),
            Self::Corner { after, source } => write!(
                f,
                "the section is not wholly outside the bend of {}: a corner pivots the \
                 section about the axis through the path there, and the section reaches to \
                 or across it. Recourse: go on there by {} and {}, or round \
                 the corner by {}, at a radius past the section's reach inside the \
                 bend",
                PathPlace::CornerAfter { after: *after }.spelled(source.leg().unwrap_or(*after)),
                profile::Verb::Tangent.noun(),
                profile::Verb::ArcTo.noun(),
                profile::Verb::Fillet.noun(),
            ),
            Self::Bend { .. } => self.write_bend(f, geom_core::Notation::CANONICAL),
            Self::Build { place, source } => match place {
                Some(place) => source.write_labelled(f, at, &|k| place.spelled(k)),
                None => match at {
                    Some(at) => f.write_str(&source.render(at)),
                    None => write!(f, "{source}"),
                },
            },
        }
    }
}

/// **One section of a loft, as a refusal of its skin names it**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkinSection {
    /// The profile the section is.
    pub profile: RecipeNodeId,
    /// What the author drew at each of its canonical sides and vertices.
    pub pieces: ProfilePieces,
}

/// **Why a strut of a loft's match has no place on the profiles it is
/// read on** ([`NodeErrorKind::LoftStrut`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StrutFault {
    /// It ends on a piece its section's profile does not draw, as an edit
    /// that dropped the piece's step, or that kept the step and dropped the
    /// piece, leaves it. The end is never pointed at another.
    NotDrawn {
        /// The section, in skin order.
        section: usize,
        /// Its profile.
        profile: RecipeNodeId,
        /// The piece.
        piece: crate::DrawnPiece,
    },
    /// Its ends are on loops that do not pair: outer with outer, and
    /// holes in written order.
    LoopsApart {
        /// The first section's profile, and the first that differs.
        profiles: [RecipeNodeId; 2],
    },
}

/// **A part of a loft's section as its author drew it**: the profile, with
/// the loop where it has more than one, or the piece in it.
fn say_match_site(
    f: &mut crate::Sentence,
    by: crate::Speaker<'_>,
    sections: &[SkinSection],
    site: sweep::MatchSite,
) -> core::fmt::Result {
    use sweep::MatchSite as M;
    // Said of no feature, so that a piece says its profile.
    let piece = |piece: &ProfileEdgeRef| crate::names::words::piece(piece, RecipeNodeId::WORLD, by);
    match site {
        M::Section { section } => f.node(by.node(sections[section].profile)),
        M::Loop {
            section,
            loop_index,
        } => {
            let SkinSection { profile, pieces } = &sections[section];
            let written = pieces.edges[loop_index][0]
                .step()
                .and_then(|step| by.step(step));
            if pieces.edges.len() > 1 {
                let number = written
                    .and_then(crate::spoken::StepAt::loop_)
                    .unwrap_or(loop_index);
                write!(f, "loop {number} of ")?;
            }
            f.node(by.node(*profile))?;
            // The document's word for it is one curve, and the count said
            // of it is of the arcs it is read as.
            if written.is_some_and(crate::spoken::StepAt::whole_circle) {
                f.write_str(" (a circle, read as two arcs)")?;
            }
            Ok(())
        }
        M::Vertex {
            section,
            loop_index,
            vertex,
        } => {
            f.write_str("the start of ")?;
            let at = &sections[section].pieces.vertices[loop_index][vertex];
            f.append(piece(&at.piece()));
            Ok(())
        }
        M::Side {
            section,
            loop_index,
            side,
        } => {
            f.append(piece(&sections[section].pieces.edges[loop_index][side]));
            Ok(())
        }
    }
}

geom_brep::ended_by_write!(PathSweepRefusal);

/// **A screw sweep's refusal** ([`NodeErrorKind::ScrewSweep`]). The
/// kernel counts the section's segments in its canonical order, which
/// nobody wrote, so the refusal holds the piece each one it names is,
/// and is said by the step that draws it.
#[derive(Debug, Clone)]
pub struct ScrewSweepRefusal {
    /// The kernel's refusal.
    pub source: sweep::ScrewSweepError,
    /// The profile or path swept.
    pub section: RecipeNodeId,
    /// Each segment the refusal names, and the piece it is.
    pub segments: Vec<(sweep::LoopSegment, crate::names::ProfileEdgeRef)>,
}

impl ScrewSweepRefusal {
    /// The kernel's sentence, each segment it names written as the piece
    /// it is.
    ///
    /// # Panics
    ///
    /// For a segment whose piece `segments` does not hold: the door that
    /// built the refusal lists each one its sentence names.
    fn say_source(
        &self,
        f: &mut crate::Sentence,
        by: crate::spoken::Speaker<'_>,
    ) -> core::fmt::Result {
        // reads-at: build — a node's refusal is read at the build that ran it
        let at = Some(geom_brep::recourse::Reading::Build.into());
        for part in self.source.parts(at) {
            match part {
                sweep::RefusalPart::Words(words) => f.write_str(&words)?,
                sweep::RefusalPart::Segment(named) => {
                    let Some((_, piece)) = self.segments.iter().find(|(at, _)| *at == named) else {
                        unreachable!("the refusal names {named} and holds no piece for it")
                    };
                    f.append(crate::names::words::piece(piece, self.section, by));
                }
            }
        }
        Ok(())
    }
}

/// Its lengths in the reader's notation, read at the build that ran it.
impl geom_core::Tell for PathSweepRefusal {
    fn tell(
        &self,
        notation: geom_core::Notation,
        f: &mut core::fmt::Formatter<'_>,
    ) -> core::fmt::Result {
        match self {
            Self::Bend { .. } => self.write_bend(f, notation),
            // reads-at: build — a node's refusal is read at the build that ran it
            other => f.write_str(&other.render(geom_brep::recourse::Reading::Build)),
        }
    }
}

/// **Why a list cannot leave a member out** ([`NodeErrorKind::MemberLeftOut`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeftOutFault {
    /// The family has no member at the key, as a member read's index
    /// leaves its range ([`NodeErrorKind::MemberOutOfRange`]).
    NoSuchMember,
    /// The entry reads one row of the family, and the key is in another
    /// (`…g[1] less g[0, 2]`): the entry holds no such member to leave out.
    OutsideTheRow,
    /// Two keys came to one value (`…xs less xs[a], xs[b]`): each is one
    /// member's, so two that agree are refused, never read as one. A key
    /// written twice is refused at the doors
    /// ([`crate::InputFault::LeftOutTwice`]).
    Twice,
}

/// The closed set of node-evaluation failures. Kernel errors are
/// carried UNALTERED (spec D2: no stringification).
#[derive(Debug, Clone)]
pub enum NodeErrorKind {
    /// An expression slot failed to evaluate — (node, slot) context
    /// around [`EvalError`], including `NonFiniteResult` (the PR 1
    /// banked obligation).
    Expr {
        /// The slot whose expression failed.
        slot: SlotId,
        /// The expression evaluator's refusal, unaltered.
        source: EvalError,
    },
    /// Profile validation refused the replayed loops.
    Profile(ProfileError),
    /// Profile validation refused the replayed loops of a program with
    /// a block ([`crate::LoopEntry::Each`]) or a text
    /// ([`crate::LoopEntry::Text`]), whose kernel loops are not its
    /// written ones: `error` counts loops as the kernel draws
    /// them, and `at` gives each kernel loop it names its written
    /// address.
    RepeatedProfile {
        /// The refusal, its loop indices the kernel's.
        error: Box<ProfileError>,
        /// Each kernel loop `error` names, ascending: its index, the
        /// written loop it draws, and the member it draws.
        at: Vec<(u32, u32, crate::names::MemberAt)>,
        /// The letter that each of those loops draws, by the loop's index,
        /// where its written loop is a text.
        letters: Vec<(u32, crate::Letters)>,
    },
    /// A profile loop's program refused at REPLAY (LIB-SWITCH §4b) —
    /// the driver's typed refusal carried unaltered, with the loop
    /// coordinate ([`profile::ReplayError`] carries the step): a step
    /// that does not follow the one before it, a chain that ends before
    /// it closes ([`Self::is_unfinished`]), or geometry that refuses
    /// under this binding. Every one is legal at rest. Of several loops
    /// refused, the first refused for more than being unfinished.
    ProfileReplay {
        /// The refusing loop (program order).
        loop_: u32,
        /// The member of the block it is that refused
        /// ([`crate::LoopEntry::Each`]); empty outside any block.
        /// Boxed, so a refusal stays small.
        member: Box<crate::names::MemberAt>,
        /// The driver's refusal, unaltered.
        error: profile::ReplayError<f64>,
    },
    /// **The lift's second pass**: one profile loop's program refused
    /// its GUIDED elaboration at the lane scalar.
    ///
    /// `structure` is the load-bearing half and names the consumed
    /// decision that could not be honoured — indeterminate here (the
    /// cue to narrow the parameter box) or classified definitely
    /// otherwise (this binding leaves the elaborated structure).
    /// `None` means the lane's own geometry refused at this binding;
    /// that refusal's payloads are scalar-valued and stay in the lane,
    /// the f64 pass being the one whose refusals carry numbers.
    ProfileLaneReplay {
        /// The refusing loop (program order).
        loop_: u32,
        /// The member of the block it is that refused
        /// ([`crate::LoopEntry::Each`]); empty outside any block.
        /// Boxed, so a refusal stays small.
        member: Box<crate::names::MemberAt>,
        /// The step it refused at.
        step: usize,
        /// The consumed decision, when the wall was the record.
        structure: Option<profile::StructureRefusal>,
    },
    /// A profile step reading a face's trace refused (D10,
    /// "Constructing a coincidence"; [`crate::trace`]), naming the step
    /// and the traced face.
    Trace(crate::trace::TraceRefusal),
    /// A text of the profile ([`crate::LoopEntry::Text`]) draws nothing.
    Text {
        /// The written loop the text is.
        loop_: u32,
        /// Why.
        fault: crate::TextFault,
    },
    /// The extrude op refused. A loop it names is the profile's written
    /// one ([`ProfilePieces::written_loop`]).
    Extrude(ExtrudeError),
    /// The revolve op refused, its loops as [`Self::Extrude`]'s.
    Revolve(RevolveError),
    /// A TUBE door refused — the solid door's or the hollow door's.
    ///
    /// ONE arm for both kinds, because the kernel's two doors carry
    /// one error type and that type already says which door it came
    /// from: the three wall arms are reachable only through
    /// `tube_along_arc_hollow`, and its own `Display` names the door
    /// on every arm. Splitting this into `Tube`/`HollowTube` here
    /// would put the door's identity in a payload for the arms that
    /// do not depend on it, and then state it twice for the arms that
    /// do — the shape [`NodeErrorKind::Blend`] needs a `verb` for
    /// precisely because `FilletError` does NOT carry one.
    ///
    /// Carried UNALTERED like every other kernel refusal; the node
    /// never substitutes a body for one that did not build.
    Tube(Box<TubeError>),
    /// The split op refused.
    Split(SplitError),
    /// **Its operand's contact records do not carry onto what it
    /// built**: the carry its door ran before finishing
    /// ([`topo::SplitFinishError::Carry`], [`topo::ShellError::Carry`],
    /// [`topo::DraftError::Carry`],
    /// [`sweep::blend::BlendError::Carry`]) refused, and this is that
    /// refusal, unaltered, citing the operand's record.
    ContactCarry {
        /// The carry's refusal.
        refusal: topo::CarryRefusal,
    },
    /// A BLEND op refused — the fillet's (M5 PR 12) or the chamfer's:
    /// a structural precondition on the requested chain, one of the
    /// numbered predicates, a corner or spine class the in-place
    /// surgery has not been built for, or an escalation. Which door
    /// refused, and what it refused about, is stated on
    /// [`sweep::blend::BlendError`]'s own variants and rendered by
    /// its `Display` — this doc names no predicate of its own, so it
    /// cannot drift from one.
    ///
    /// `verb` is which blend asked, because the two share one kernel
    /// error type and a reader must not be told a chamfer's refusal
    /// was a fillet's.
    ///
    /// Carried UNALTERED like every other kernel refusal; the node
    /// never passes its input body through.
    Blend {
        /// Which blend the refusing node is.
        verb: sweep::blend::BlendKind,
        /// The kernel's own refusal.
        error: sweep::blend::BlendError,
        /// Where it stands: every face, edge and vertex the refusal
        /// cites ([`sweep::blend::BlendError::site`]), the one it is
        /// about first, in the operand's names or said unnamed; empty
        /// where it cites none.
        site: Box<Site>,
    },
    /// The boolean op refused.
    Boolean {
        /// The kernel's own refusal.
        error: Box<BooleanError>,
        /// Where it stands ([`topo::BooleanError::site`]), in the
        /// operands' names, and which of a combine's runs refused.
        site: Box<Site>,
    },
    /// The rigid-transform op refused.
    Transform(TransformError),
    /// The mirror refused: the kernel's reflection door
    /// (`topo::mirror_body`), its refusal verbatim.
    Mirror(TransformError),
    /// A placement's rigid motion was not minted: a part of it, or of a
    /// motion the mate solve composed, is not a finite number.
    Motion(geom_core::RigidMotionError),
    /// The §10.3/§10.4 construction refused (M5 PR 10 §2's typed
    /// compatibility door): section shapes that do not correspond,
    /// open/closed mixing, degenerate sections, an unusable v-degree,
    /// a path whose frame does not exist.
    Skin {
        /// The construction's own refusal.
        error: Box<SkinError>,
        /// The profiles the loft reads, in section order: what a refusal
        /// that sets two sections against each other names them by.
        sections: Vec<SkinSection>,
    },
    /// **A strut of the loft's match is none of the profiles it is read
    /// on**, refused before the skin is asked.
    LoftStrut {
        /// The strut's place in the match's list.
        strut: usize,
        /// Why.
        fault: StrutFault,
    },
    /// The loft BODY assembly refused (M6-3): every door named on
    /// [`sweep::LoftError`] — geometry, section-profile validation,
    /// Euler assembly, pcurve mint, stacking orientation. A loop it
    /// names is one of every section, and is numbered as the first
    /// section's profile writes it.
    Loft(sweep::LoftError),
    /// The path sweep refused ([`PathSweepRefusal`]), its loops as
    /// [`Self::Extrude`]'s.
    PathSweep(PathSweepRefusal),
    /// The screw sweep refused ([`ScrewSweepRefusal`]).
    ScrewSweep(Box<ScrewSweepRefusal>),
    /// An input id names no live node (a dangling reference —
    /// unreachable through `apply`, refused typed anyway).
    MissingInput {
        /// The dangling id.
        input: RecipeNodeId,
    },
    /// **An operand reads a variable no live operation defines** (D10:
    /// deleting an operation leaves its readers unresolved, typed, never
    /// re-pointed). The delete reported it
    /// ([`crate::Maintenance::StrandedRead`]); the repair is an edit
    /// naming a new read for the slot.
    UnresolvedRead {
        /// The operand.
        slot: crate::OperandSlot,
        /// The read: the variable that is gone, or the named source the
        /// operand reads it through.
        var: crate::VarId,
    },
    /// **The piece a revolve's axis runs along is not drawn**: the
    /// profile's program no longer holds its step, or the block it is a
    /// member of has fewer members. The line follows its piece and is
    /// never pointed at another (PATHS-DESIGN §1b); the repair is an edit
    /// naming the axis again.
    AxisPiece {
        /// The piece.
        piece: crate::DrawnPiece,
    },
    /// **A name of a selection the node reads failed to resolve** (D10:
    /// the N5 ladder runs in the selection, [`crate::VarDef::Select`]).
    /// A selection is a commitment, so a name that no longer resolves
    /// refuses every reader loudly instead of silently shrinking the
    /// set. The repair is `Rebind`.
    SelectResolve {
        /// The operand reading the selection.
        slot: crate::OperandSlot,
        /// The selection.
        var: crate::VarId,
        /// Which of its names failed, by place.
        reference: usize,
        /// The resolution failure (N5's closed trio).
        error: Box<crate::resolve::ResolveError>,
    },
    /// The document's recorded ε disagrees with the process's
    /// committed ambient ε (M4 PR 6 spec D4: one process = one ε —
    /// the kernel's every predicate reads the committed tolerance, so
    /// evaluating this document here would silently use the wrong ε;
    /// refused loudly on EVERY node instead). The repair is
    /// persist-grade: save, and replay in a process whose ε matches
    /// (load commits the recorded ε when the process is fresh).
    ToleranceConflict {
        /// The document's recorded ε.
        document_eps: f64,
        /// The process's committed ε.
        process_eps: f64,
    },
    /// The evaluation's parameter box could not bind an environment at
    /// this scalar (E6's leaf-replay door): the box names a parameter
    /// the document does not carry, or the scalar cannot represent a
    /// widened axis. Refused on EVERY node, like the ε conflict above
    /// and for the same reason — the alternative is answering a
    /// different question in the same shape.
    ParamBox {
        /// The door's refusal, unaltered.
        source: crate::analysis::ParamBoxError,
    },
    /// The evaluation's E4 seed could not bind (the seed door, the
    /// [`NodeErrorKind::ParamBox`] shape): the seed names a parameter
    /// the document does not carry, names a structural `Count`
    /// parameter, or this scalar has no tangent channel to carry it.
    /// Refused on EVERY node, before any node runs, and for the same
    /// reason as the box arm — a dropped seed is a different question
    /// answered in the same shape.
    Seed {
        /// The door's refusal, unaltered.
        source: crate::analysis::SeedError,
    },
    /// **The build of record built no value at this node** (DUAL-DESIGN
    /// DL3): a dual evaluation is bound to the base-scalar evaluation of
    /// record ([`evaluate_recorded`]), which ran the certified gates a
    /// dual does not, and a node that evaluation did not build is refused
    /// here before it runs. That is a node it refused, whose cause is the
    /// record's own refusal at the same node, kept there unaltered (kernel
    /// errors are not copied, spec D2); a node a record that did not
    /// complete never reached; or an instance of a part the record holds
    /// no build of. So no reading a dual reaches leans on a gate the
    /// record did not pass: tier 3's premises hold at a dual because only
    /// what the record finished is evaluated there, inside its parts as
    /// at the top.
    RecordRefused,
    /// **The build of record is not a build of this run's input**
    /// ([`RecordMispairing`]): refused on EVERY node, before any node
    /// runs, so no node is bound to a record that is not its own.
    RecordMispaired(RecordMispairing),
    /// An input's value family does not fit this operand (e.g. a
    /// boolean fed a split's two-part value — selecting a part needs
    /// PR 3's naming layer).
    WrongOperand {
        /// The offending input node.
        input: RecipeNodeId,
        /// What the operand needed.
        expected: &'static str,
        /// What the input's value is.
        found: &'static str,
    },
    /// **A read of a cell or a point of ∅**: a seat that reads the body
    /// for its geometry (a pose read off a face, a traced face, a
    /// selection's or a blend's cells) found the typed empty value,
    /// which has none. Every body seat reads ∅ by its algebra instead
    /// (`docs/DESIGN.md` `[topology.conventions]`).
    EmptyOperand {
        /// The empty input node.
        input: RecipeNodeId,
    },
    /// The body this operation produced is not a finished body: an
    /// operation that assembles a body itself (a graft of pieces)
    /// finishes it at its own end ([`topo::AtRestPolicy::finish`]), and
    /// one that moves a finished body (a placement's read into a frame,
    /// a mirror, the twist) asks the session box again and derives again
    /// the rows its map does not carry ([`topo::FinishedBody::moved`]).
    /// Every finding, each read through
    /// its family.
    NotFinished {
        /// The finish's findings.
        findings: topo::NotFinished,
    },
    /// **A body the session box refused where a door that moves it
    /// stood it** (D4 ¶4): the box's finding, a body or the kernel's
    /// bound on its faces past one or more of the box's faces, and what
    /// put it there, the value whose edit brings it in. A construction
    /// refused at its own finish, in its own coordinates, is
    /// [`Self::NotFinished`].
    PastSessionBox {
        /// What stood the body where the box refused it.
        stood: StoodBy,
        /// The box's finding.
        found: topo::BoxFinding,
    },
    /// **An operand that does not finish where this operation takes a
    /// finished body**: a leaf ([`topo::AtRestPolicy::leaf`], the switch:
    /// tier 2 alone at the box scalars); the operation that takes it
    /// finishes it ([`super::Held::finished`]).
    ///
    /// Where the operation placed the operand in another operand's frame
    /// (a union's or an intersect's fold, or a subtract, computes in one
    /// operand's frame and places the others in it), `into` names the
    /// operand whose frame that is, and the findings are those of
    /// `input`'s image there: the placed door's move refusing it at the
    /// session box (`topo::Placed::taken`). The subject is still `input`;
    /// the frame is the context its findings were read in.
    UnfinishedLeaf {
        /// The operand's node: the node whose value this operation took.
        input: RecipeNodeId,
        /// The operand whose frame `input` was read into, where the read
        /// moved it; `None` where it was taken in its own frame.
        into: Option<RecipeNodeId>,
        /// The finish's findings.
        findings: topo::NotFinished,
    },
    /// An indexed read `xs[i, j]` whose index leaves the family's
    /// range (D10 `[repetition]`): the read is unresolved, typed. A
    /// negative index lands here too — the index is neither wrapped nor
    /// clamped, because either would be a member the author did not
    /// name.
    MemberOutOfRange {
        /// The operation whose family was read.
        input: RecipeNodeId,
        /// The index values as authored, one per index of the family.
        at: Vec<i64>,
    },
    /// **A family spliced into a list leaves out a member it cannot**
    /// (`…xs less xs[k]`): one the family has not, or one it leaves out
    /// already ([`LeftOutFault`]).
    MemberLeftOut {
        /// The operation whose family was read.
        input: RecipeNodeId,
        /// The member's index values, one per index of the family.
        at: Vec<i64>,
        /// Why.
        fault: LeftOutFault,
    },
    /// **A family that refused at one value of its indices**, naming
    /// the member (D10 `[repetition]`): a definer that refused there.
    MemberRefused {
        /// Each index the definer reaches, at the member's value.
        at: Vec<(crate::VarId, i64)>,
        /// The member's refusal.
        source: Box<NodeErrorKind>,
    },
    /// **The indices of two binders read in one reader** (D10
    /// `[repetition]`): no binder holds it.
    TwoBinders {
        /// One index.
        a: crate::VarId,
        /// The other.
        b: crate::VarId,
    },
    /// **A binder that yields nothing and holds no assertion** (D10
    /// `[repetition]`): what reads its indices is refused, since nothing
    /// outside it could read what it builds.
    YieldsNothing {
        /// The binder, by its first index.
        binder: crate::VarId,
    },
    /// **An index's count did not evaluate** where its reader is
    /// evaluated once per value.
    IndexCount {
        /// The index.
        index: crate::VarId,
        /// Why its count did not evaluate.
        source: EvalError,
    },
    /// **An index's count evaluated outside the counts an index holds**:
    /// below zero, or past `u32::MAX`, which no member index can be.
    /// A fact about the document, not about any run's cost.
    IndexCountOutOfRange {
        /// The index.
        index: crate::VarId,
        /// The evaluated count; the counts it is outside are
        /// [`crate::MemberCountFault::ADMITS`].
        count: i64,
    },
    /// A pick ([`crate::VarDef::Pick`]) whose path names no piece of
    /// its copy: the source no longer holds that piece, or never did.
    /// Unresolved, typed, never re-pointed.
    NoSuchPiece {
        /// The pick.
        pick: crate::VarId,
        /// The step of its path that names no piece.
        at: usize,
    },
    /// A read of a picked piece at the other shape: an index into a
    /// piece that is one body, or no index into one that is a family.
    PieceShape {
        /// The pick.
        pick: crate::VarId,
        /// Whether the piece is a family.
        family: bool,
    },
    /// A direction-valued vector decided to zero length. Which
    /// vectors those are is the ROLE constants' to say, not this
    /// doc's — every `*_ROLE` const in `wire` and in `placement`, as a
    /// CLASS rather than as a list, because a list here is a second
    /// copy of a set those modules already hold and it went stale the
    /// first time one of them was added.
    DegenerateDirection {
        /// Which vector, by role.
        role: &'static str,
    },
    /// A direction-valued vector whose LENGTH is not a finite number:
    /// components large enough to overflow the norm, or a poisoned
    /// one. A separate fact from a zero length and a separate
    /// recourse — the model is outside the range its own arithmetic
    /// can measure, and the fix is scale, not direction. A frame's origin
    /// that is not finite is told here too, under its own role.
    NonFiniteDirection {
        /// Which vector, or the frame's origin, by role.
        role: &'static str,
    },
    /// A direction-valued vector whose LENGTH underflowed to zero:
    /// components small enough (`≲1e-162` at `f64`) that their
    /// squares are not representable, so the vector has a direction
    /// and no measurable length. A separate fact from a zero length
    /// and the same recourse as
    /// [`NodeErrorKind::NonFiniteDirection`] — the model is outside
    /// the range its own arithmetic can measure, and the fix is
    /// scale, not direction. Which vectors those are is the ROLE
    /// constants' to say, as for the two arms above.
    UnderflowedDirection {
        /// Which vector, by role.
        role: &'static str,
    },
    /// The ambient tolerance could not form a classification band.
    Band(geom_core::BandError),
    /// A slot the wiring expected was absent from the node's evaluated
    /// values, which only a kernel bug reaches (`Doc::slots` and its
    /// wire disagreeing). Raised by the slot readers of the patterns,
    /// the loft's stations and the instance picks; every other reader panics on the same state
    /// (`wire`'s `declared`).
    MissingSlot {
        /// The absent slot.
        slot: SlotId,
    },
    /// A decided predicate escalated (in-band indeterminacy).
    Escalated {
        /// The escalation, unaltered: the decision's name is the one
        /// its funnel recorded ([`Indeterminate::predicate`]).
        source: Indeterminate,
    },
    /// **A measurement's parallelism read escalated** (D10's Measure
    /// ground): the measure door's own sentence, which [`Self::Escalated`]'s
    /// does not speak for. Its class is [`NodeErrorClass::Escalated`].
    MeasureEscalated {
        /// The escalation, unaltered, naming its decision as
        /// [`Self::Escalated`]'s does.
        source: Indeterminate,
    },
    /// **A placement frame's rotation axis escalated** (D10's placement
    /// ground): the sentence `EditError::PlacementAxis` carries, which
    /// [`Self::Escalated`]'s does not speak for. Its class is
    /// [`NodeErrorClass::Escalated`].
    PlacementAxisEscalated {
        /// The escalation, unaltered, naming its decision as
        /// [`Self::Escalated`]'s does.
        source: Indeterminate,
    },
    /// **A pose's direction escalated** (D10's pose ground): a pose's
    /// axis, normal or frame axis, or a pose construction's
    /// direction, in its own sentence,
    /// which [`Self::Escalated`]'s does not speak for. Its class is
    /// [`NodeErrorClass::Escalated`].
    PoseDirectionEscalated {
        /// The escalation, unaltered, naming its decision as
        /// [`Self::Escalated`]'s does.
        source: Indeterminate,
    },
    /// **A pose read off geometry found none of its kind** (D10): a
    /// face read as a plane on a curved carrier (DM1b), an axis read
    /// off a carrier that has no axis (a plane, a sphere), a point read
    /// off one that has no centre (a cylinder, a straight edge), or an
    /// entity its body could not read back. A tag read, never a
    /// predicate.
    PoseRead {
        /// The pose kind read.
        pose: crate::VarKind,
        /// Why there is none.
        fault: crate::pose::PoseReadFault,
    },
    /// **A pose construction met its degenerate case** (FORK-1b), as
    /// the decided length that names it found zero: a frame through a
    /// point on its axis, the meeting line of parallel planes. Refused,
    /// never joined by an arbitrary choice.
    PoseDegenerate {
        /// The construction.
        construction: crate::pose::PoseConstruction,
    },
    /// **A scalar a pose definition reads did not evaluate**: a slide's
    /// length or a spin's angle.
    PoseScalar {
        /// The scalar variable.
        var: crate::VarId,
        /// Why.
        source: crate::expr::EvalError,
    },
    /// A `Count` slot evaluated outside the range it admits: below its
    /// least value, or past the largest value the integer it is read
    /// into holds.
    CountOutOfRange {
        /// The slot read.
        slot: SlotId,
        /// The evaluated count.
        count: i64,
        /// The values the slot admits, both ends included.
        admits: core::ops::RangeInclusive<i64>,
    },
    /// The node is in (or downstream of) a dependency cycle — Kahn
    /// never released it (unreachable through `apply`, refused typed).
    UnschedulableCycle,
    /// Name emission failed (M4 PR 3, spec D4's loud door): an
    /// emission bug, a kernel-emission gap, or an in-band N2
    /// discriminator escalation — carried unaltered.
    Naming(NamingError),
    /// **A step of a boolean's n-ary fold refused** (DM4) — a union's,
    /// an intersect's, or a subtract's of two or more tools: the step
    /// folding `member` into the accumulation of the members listed
    /// before it, with the step's own refusal. The pairwise judgement
    /// decides every pair of members before the fold in every member
    /// order; a refusal
    /// only a fold step raises names the step, so it is never read as a
    /// pair's.
    FoldStep {
        /// The position, in the node's member list, of the member the
        /// refusing step folds in: members of one family share a read.
        member: u32,
        /// That member's read.
        read: crate::VarId,
        /// The step's refusal.
        refusal: Box<NodeErrorKind>,
    },
    /// **The shell op refused** — the thickness gate, the wall-clearance
    /// gate, a face's inward offset, a designation gate (a chart named
    /// in part, every face of a shell named, a designation that cuts
    /// the boundary in two), the rim surgery, or a result that does not
    /// validate. Which, and about what, is stated on
    /// [`topo::ShellError`]'s own variants and rendered by its
    /// `Display`; this doc names no predicate of its own.
    ///
    /// Carried at its `f64` WITNESS rather than at the lane scalar:
    /// this enum is scalar-free by construction, and the kernel's
    /// refusal is generic, so it crosses through a total fold
    /// (`crate::verbs::shell::fold_shell_error`) that keeps every arm
    /// and every number — at `f64` the fold is the identity, and at a
    /// bracket scalar each number is the infimum the kernel's own gates
    /// meter. The node never passes its input body through.
    Shell {
        /// The op's refusal.
        error: Box<topo::ShellError<f64>>,
        /// The faces its sentence names ([`topo::ShellError::site`]), in
        /// the operand's names. Boxed, as the other sites are.
        site: Box<Site>,
    },
    /// **This evaluation scalar cannot form the shell door's call.**
    /// The door validates what it built with a certified claim, so it
    /// is formed only at a scalar with certification rights; a dual
    /// does not certify (the DL3 ruling), and rather than hollow a
    /// body it cannot validate the node refuses, naming the scalar. The
    /// base-scalar evaluation beside this one is where the shell is
    /// built and validated.
    ///
    /// **The NAME names the refusal, not a trait.** What the scalar
    /// has no door for is read off `topo::AtRestPolicy::shell_door`,
    /// the per-scalar policy seam; there is no `ShellLane` and the
    /// variant is not renamed for the mechanism behind it — the
    /// spelling crosses the Python boundary as the
    /// `shell_lane_unsupported` tag.
    ShellLaneUnsupported {
        /// The scalar that has no door ([`geom_core::Real::NAME`]).
        scalar: &'static str,
    },
    /// **The draft refused**: which way, and about which wall, is on
    /// [`topo::DraftError`]'s own variants. It is carried at its `f64`
    /// witness through a total fold, as [`Self::Shell`]'s is, and said
    /// with each cell under its document name. The node never passes its
    /// input body through.
    Draft {
        /// The kernel's own refusal.
        error: Box<topo::DraftError<f64>>,
        /// Where it stands ([`topo::DraftError::site`]), in the operand's
        /// names, the wall it is about first; empty where it cites none.
        site: Box<Site>,
    },
    /// **This evaluation scalar cannot form the draft door's call**
    /// (`topo::AtRestPolicy::draft_door`), for
    /// [`Self::ShellLaneUnsupported`]'s reason.
    DraftLaneUnsupported {
        /// The scalar that has no door ([`geom_core::Real::NAME`]).
        scalar: &'static str,
    },
    /// **A least draft claim asks nothing** ([`crate::Claim::LeastDraft`]):
    /// it is of no face, or at an angle that no face can be asked. It is
    /// no verdict, so it is never read as one that holds.
    LeastDraft {
        /// Which.
        error: Box<crate::mould::LeastDraftRefusal>,
    },
    /// A sketch node's branch selection refused (SOLVER-DESIGN W3;
    /// M4 PR 4 pins the document semantics — a per-node failure
    /// poisoning descendants only, GQ2/W5). NEVER constructed while no
    /// sketch solver is in the tree. The arm is the earlier form of the
    /// refusal that `docs/DESIGN.md` `[sketches.drawing]` asks for.
    WitnessBifurcation(crate::witness::WitnessBifurcation),
    /// An `InstantiatePart` node could not produce its part's placed
    /// body (ASM-2A D-3). The reference names WHICH document was being
    /// crossed to; the fault says what stopped it — including A4's pin
    /// gate and A2's ε seam, observed here at evaluation rather than
    /// assumed at authoring.
    Part {
        /// The reference that was being resolved.
        doc_ref: crate::ident::DocRef,
        /// Why it did not yield a part body.
        fault: parts::PartFault,
    },
    /// The mate solve refused for this node (ASM-R2a D-4): the mate
    /// itself, or an instance whose group the refusal left without a
    /// pose. The fault names its own subject — the pair, the residual
    /// subgroup, the failed predicate and its measured clash.
    Mate(Box<crate::mate::MateFault>),
    /// **A read across two spaces** (D10 `[placement.spaces]`): a node
    /// whose reads lie in two spaces would relate two coordinate
    /// systems, which only a placement does. Decided from the recipe
    /// ([`crate::Doc::space_fault`]): the edit door refuses writing such
    /// a node, so it is one a re-target or a load left so, and it
    /// refuses before it reads anything.
    SpaceMismatch {
        /// One space the node reads.
        a: crate::VarId,
        /// Another.
        b: crate::VarId,
    },
    /// A crossing declaration on this instance no longer resolves
    /// against the pinned part (ASM-R2b D-4/D-5; A4's "does it
    /// actually fit", A13 clause 4). The seam asserted a contact at a
    /// part entity the pinned document's product does not name — the
    /// swap is refused, never accepted with the declaration quietly
    /// dropped.
    CrossingUnverified {
        /// The instance carrying the record.
        instance: RecipeNodeId,
        /// WHICH crossing: its remainder-side reference, the one the
        /// remainder's mate keeps. A record is keyed by nothing else
        /// — a crossing carries no provenance — and this is a name in
        /// the reader's own document, which a mate id never was.
        outer: Box<crate::names::FaceName>,
        /// The part-side reference that did not resolve.
        name: Box<crate::names::StableName>,
    },
    /// A `Node::Measure` reference resolved into a value that carries
    /// no bodies, or into an output body its value does not have — the
    /// naming emission and the value disagree, or the reference names
    /// a pose. Carries the interrogation layer's own words.
    MeasureRefUnreadable {
        /// The reference.
        slot: crate::OperandSlot,
        /// What it reads.
        var: crate::VarId,
        /// Why it could not be read back.
        error: crate::names::InterrogateError,
    },
    /// A measured expression evaluated to a NON-FINITE value — the
    /// same ruled door `expr::eval` applies to a document expression,
    /// applied to the measurement sublanguage's own arithmetic.
    ///
    /// It is its own arm rather than a reuse of
    /// [`NodeErrorKind::Expr`] because there is no SLOT to name: a
    /// measured expression has no slot vocabulary, and the honest
    /// address is the node.
    MeasureNonFinite {
        /// The expression evaluator's refusal, unaltered.
        source: EvalError,
    },
    /// A measured pair IS in the v1 table, but the arm needs its two
    /// carriers PARALLEL and they are decidedly not. Distinct from
    /// [`NodeErrorKind::MeasureUnsupported`] on purpose: telling an
    /// author that two cylinder walls are an unsupported pair is
    /// false, and sends them looking for a missing feature instead of
    /// at their tilt.
    MeasureNotParallel {
        /// Which primitive was asked.
        verb: &'static str,
        /// The first operand's carrier class.
        a: &'static str,
        /// The second operand's carrier class.
        b: &'static str,
        /// The funnel predicate that decided them non-parallel.
        predicate: geom_core::Predicate,
    },
    /// The measured expression has no closed form for the carrier pair
    /// it was asked about (E3's honest v1 scope).
    MeasureUnsupported(measure::MeasureUnsupported),
    /// A node's PAYLOAD expression failed to evaluate — a value
    /// claim's value ([`crate::node::payload_expr`]), which has no slot
    /// address. A claim's bound is a slot, and fails as [`Self::Expr`]
    /// at it.
    PayloadExpr {
        /// The expression, for the message.
        what: &'static str,
        /// The expression evaluator's refusal, unaltered.
        source: EvalError,
    },
    /// An `Assertion`'s bound is dimensioned differently from the
    /// measure it constrains — comparing metres with radians is a
    /// document fault, refused rather than compared.
    AssertionDimension {
        /// The measure's dimension.
        measured: crate::expr::Dimension,
        /// The bound's.
        bound: crate::expr::Dimension,
    },
}

impl NodeErrorKind {
    /// **A taker's refusal** ([`Held::finished`]):
    /// `input`'s body does not finish where a node takes it. A node's
    /// own finish of what it produced names [`NodeErrorKind::NotFinished`].
    pub(crate) fn unfinished(input: RecipeNodeId) -> impl FnOnce(topo::NotFinished) -> Self {
        Self::unfinished_in(input, None)
    }

    /// **A taker's refusal of an operand it read into `into`'s frame**
    /// ([`NodeErrorKind::UnfinishedLeaf`]): `input`'s image there does
    /// not finish; `None` where it was read in its own frame.
    pub(crate) fn unfinished_in(
        input: RecipeNodeId,
        into: Option<RecipeNodeId>,
    ) -> impl FnOnce(topo::NotFinished) -> Self {
        move |findings| match into {
            Some(into) => Self::past_or(
                StoodBy::ComputingFrame {
                    operands: Some([input, into]),
                },
                findings,
                |findings| Self::UnfinishedLeaf {
                    input,
                    into: Some(into),
                    findings,
                },
            ),
            None => Self::UnfinishedLeaf {
                input,
                into,
                findings,
            },
        }
    }

    /// **A door's refusal of the body it moved**: where it is the
    /// session box's finding alone, [`Self::PastSessionBox`] naming what
    /// `stood` it; otherwise [`Self::NotFinished`].
    pub(crate) fn stood(stood: StoodBy) -> impl FnOnce(topo::NotFinished) -> Self {
        move |findings| Self::past_or(stood, findings, |findings| Self::NotFinished { findings })
    }

    /// [`Self::PastSessionBox`] where `findings` is the session box's
    /// finding alone, `or` of them otherwise.
    fn past_or(
        stood: StoodBy,
        findings: topo::NotFinished,
        or: impl FnOnce(topo::NotFinished) -> Self,
    ) -> Self {
        match findings.into_box_finding() {
            Ok(found) => Self::PastSessionBox { stood, found },
            Err(findings) => or(findings),
        }
    }

    /// **Whether the node is an outline that is only unfinished**: a
    /// profile or path that ends before it makes the loop or the path,
    /// whose steps, at every member, follow one another and can each be
    /// drawn, and whose closed loops have no fault that stands whatever
    /// the open ones become. A fault of
    /// these is said first, so an outline refused for being unfinished
    /// has none. **Whether an open chain's sides cross, or cross a loop
    /// beside it, is asked once it closes**, and not here. The answer
    /// depends on values: a step whose geometry refuses, refuses at this
    /// binding ([`profile::path::prefix::Short`]). Whether it is said as
    /// a failure is [`Evaluation::unfinished`]'s.
    #[must_use]
    pub fn is_unfinished(&self) -> bool {
        match self.raised() {
            Self::ProfileReplay { error, .. } => error.is_unfinished(),
            _ => false,
        }
    }

    /// **Where this refusal stands**, in its operands' names
    /// ([`SiteEntry`]): a boolean's, a blend's, a shell's and a draft's own
    /// site, read through a refusal that quotes one ([`Self::raised`]). Empty for every
    /// other arm, and for a refusal that cites no entity.
    #[must_use]
    pub fn site(&self) -> &[SiteEntry] {
        match self.raised() {
            Self::Blend { site, .. }
            | Self::Boolean { site, .. }
            | Self::Shell { site, .. }
            | Self::Draft { site, .. } => &site.entries,
            _ => &[],
        }
    }
}

/// A family's member said by the values of its indices: `k = 1`.
pub(crate) fn member_at(at: &[(crate::VarId, i64)], by: crate::Speaker<'_>) -> crate::Sentence {
    crate::Sentence::joined(
        at.iter()
            .map(|&(index, value)| sentence!(by.read(index), format_args!(" = {value}"))),
        ", ",
    )
}

/// Whether `slot` is a text's seat, which a value fills and no operation
/// defines.
fn is_lettering(slot: crate::OperandSlot) -> bool {
    matches!(
        slot,
        crate::OperandSlot::Text(_) | crate::OperandSlot::Font(_)
    )
}

/// What a person does about a deleted read at `slot`.
fn point_again(slot: crate::OperandSlot) -> String {
    match slot {
        crate::OperandSlot::Text(_) => {
            "write a string there, or read a text variable that is still there".to_owned()
        }
        crate::OperandSlot::Font(_) => {
            "write a font there, or read a font variable that is still there".to_owned()
        }
        _ => format!("point the {slot} at a live operation"),
    }
}

// LIB-DOORS F6 (reopened on review): the human-readable rendering the
// bindings' exception messages consume. Each arm names the failing op
// and then FORWARDS its payload's own sentence — the kernel refusal
// still rides the variant unaltered (D2) for callers who match, but
// this string is the only channel a caller who cannot match has, and
// the bindings' `kind` tag carries the discriminant alone. An arm that
// re-states a payload it holds in its own words invents a second
// vocabulary for a refusal that already has one.
//
// Owning a recourse the payload cannot spell buys an arm PROSE, never
// the right to drop the payload.
//
// Every payload-holding arm forwards its payload's own sentence (its
// `Say` written as a piece, or the `Display` of a payload that names no
// node) —
// `EvalError`, `resolve::ResolveError`, `WitnessBifurcation` and
// `PlacementRuleFault` (D54's four) all carry one, and
// `PlacementRuleFault`'s is that fault set's ONE prose vocabulary (the
// edit door's rule arms forward the same impl).
//
// The one exception is a CARRIED refusal: another node's refusal, with
// its own recourse, held as a `NodeRefusal` (`PartFault::PartProductFailed`
// and `PartProductPoisoned`, `MateFault::PlacerRefused`). It is not this refusal's payload, so it is
// never rendered inside this sentence, which names that node and points
// at it; it is drawn as its own line, read off
// [`NodeErrorKind::carried_chain`].
//
// Each node the sentence names is said by the speaker the frame handing
// the refusal out passes ([`crate::spoken::Say`]): the kind lives in the
// evaluation memo, so it holds ids and never a label its key does not
// fix. A part's fault is numbered in the part and holds the part's nodes
// as its pin fixes them, so it says them itself ([`PartFault::held`]).
impl crate::spoken::Say for NodeErrorKind {
    #[allow(clippy::too_many_lines)] // one arm per variant, each short
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        use crate::spoken::Said;
        match self {
            Self::Expr { slot, source } => say!(
                f,
                format_args!(
                    "the expression at slot {} failed to evaluate: ",
                    by.slot_here(*slot)
                ),
                Said(source, by)
            ),
            Self::Profile(e) => write!(f, "the replayed profile failed validation: {e}"),
            Self::RepeatedProfile { error, at, letters } => {
                write!(f, "the replayed profile failed validation: {error}")?;
                if !at.is_empty() {
                    f.write_str(", counting loops as drawn")?;
                }
                for (i, (kernel, loop_, member)) in at.iter().enumerate() {
                    let lead = if i == 0 { ", where" } else { "," };
                    match letters.iter().find(|(drawn, _)| drawn == kernel) {
                        Some((_, letters)) => write!(
                            f,
                            "{lead} loop {kernel} is {letters} of the text at written loop {loop_}"
                        )?,
                        None => write!(
                            f,
                            "{lead} loop {kernel} is written loop {loop_}{}",
                            AtMember(member)
                        )?,
                    }
                }
                if letters.is_empty() {
                    return Ok(());
                }
                // The outlines of one text are apart as they are drawn, so
                // only its size brings them together.
                let one_text =
                    letters.len() == at.len() && at.iter().all(|(_, loop_, _)| *loop_ == at[0].1);
                let recourse = if one_text {
                    "make the text taller"
                } else {
                    "set the text apart from the loop that it meets, or cut or join the two as \
                     bodies"
                };
                write!(f, ". {}", crate::sentence::Recourse(recourse))
            }
            Self::ProfileLaneReplay {
                loop_,
                member,
                step,
                structure,
            } => match structure {
                Some(r) => write!(
                    f,
                    "profile loop {loop_}{}'s lane elaboration refused at step {step}: {r}",
                    AtMember(member)
                ),
                None => write!(
                    f,
                    "profile loop {loop_}{}'s lane elaboration refused at step {step} on its \
                     own geometry under this binding (the f64 pass is the one whose \
                     refusals carry numbers). {}",
                    AtMember(member),
                    crate::sentence::Recourse(
                        "narrow the parameter box until the profile builds across it, or move \
                         the nominal off this binding"
                    )
                ),
            },
            Self::ProfileReplay {
                loop_,
                member,
                error,
            } => {
                let read = error.vocabulary().read_as();
                let chain = match read {
                    profile::ReadAs::Loops => {
                        format!("profile {}{}", read.chain_at(loop_), AtMember(member))
                    }
                    profile::ReadAs::Path => read.chain_at(loop_),
                };
                // The step order in the words of the person who writes
                // it; the geometry in its own sentence.
                if let Some(order) = profile::path::words::Order::of(error) {
                    return write!(
                        f,
                        "{chain}{order}. {}",
                        crate::sentence::Recourse(order.recourse())
                    );
                }
                let told = crate::spoken::ToldText::new(error.clone());
                say!(f, format_args!("{chain} refused at "), told)
            }
            Self::Trace(refusal) => write!(f, "the profile's trace refused at {refusal}"),
            Self::Text { loop_, fault } => {
                write!(f, "{}", crate::program::TextRefused(*loop_, fault))
            }
            Self::Mate(fault) => say!(f, "the mate solve refused: ", Said(&**fault, by)),
            Self::SpaceMismatch { a, b } => say!(
                f,
                "this reads ",
                by.space(*a),
                sentence!(
                    " and ",
                    by.space(*b),
                    format_args!(
                        ", and {}. {}",
                        crate::sentence::ONLY_A_PLACEMENT_RELATES_TWO_SPACES,
                        crate::sentence::Recourse(crate::sentence::place_into_one_space(
                            "read only"
                        ))
                    )
                )
            ),
            Self::CrossingUnverified {
                instance,
                outer,
                name,
            } => say!(
                f,
                by.node_as(*instance, "instance"),
                "'s seam declaration crosses at ",
                by.minted().name(outer),
                sentence!(
                    " on the remainder and claims ", // The part's own nodes and steps are another document's
                    // ids, so its name is said by tag.
                    crate::spoken::Speaker::TAG.unread().name(name),
                    format_args!(
                        " in \
                 the part, which this version of the part does not name. {}",
                        crate::sentence::Recourse(
                            "update the reference to a version of the part that names it"
                        )
                    )
                )
            ),
            // Every node is read at the build that ran it.
            Self::Extrude(e) => write!(
                f,
                "the extrude op refused: {}",
                // reads-at: build — a node's refusal is read at the build that ran it
                e.render(geom_brep::recourse::Reading::Build)
            ),
            Self::Revolve(e) => write!(
                f,
                "the revolve op refused: {}",
                // reads-at: build — a node's refusal is read at the build that ran it
                e.render(geom_brep::recourse::Reading::Build)
            ),
            // The kernel error says which tube it is (solid or
            // hollow), so this line names neither: a wrapper that did
            // would read a hollow refusal as a solid one half the time.
            Self::Tube(e) => write!(
                f,
                "the tube op refused: {}",
                // reads-at: build — a node's refusal is read at the build that ran it
                e.render(geom_brep::recourse::Reading::Build)
            ),
            Self::Split(e) => write!(
                f,
                "the split op refused: {}",
                // reads-at: build — a node's refusal is read at the build that ran it
                e.render(geom_brep::recourse::Reading::Build)
            ),
            Self::ContactCarry { refusal } => refusal.write_at_a_door(f),
            // Said at the first entry of its site that has a name: the
            // site puts the entity the refusal is about first, and an
            // entry with no name has nothing to say it by. A surface that
            // draws the site on lines of its own draws the failure value
            // instead (`NodeError::failure`), whose headline spells none.
            Self::Blend { verb, error, site } => {
                let told = crate::spoken::ToldText::new(
                    // reads-at: build — a node's refusal is read at the build that ran it
                    error.told_at(geom_brep::recourse::Reading::Build),
                );
                match site.entries.iter().find_map(|e| match &e.cited {
                    SiteName::Named(name) => Some(name),
                    _ => None,
                }) {
                    Some(name) => say!(
                        f,
                        format_args!("the {verb} op refused at "),
                        by.here().name(name),
                        ": ",
                        told
                    ),
                    None => say!(f, format_args!("the {verb} op refused: "), told),
                }
            }
            // No cause is guessed here: the kernel's refusal names its
            // own, and a coincidence refusal carries its own recourse.
            Self::Boolean { error: e, .. } => write!(
                f,
                "the Boolean op refused: {}",
                // reads-at: build — a node's refusal is read at the build that ran it
                e.render(geom_brep::recourse::Reading::Build)
            ),
            Self::Transform(e) => write!(
                f,
                "the transform op refused: {}",
                // reads-at: build — a node's refusal is read at the build that ran it
                e.render(geom_brep::recourse::Reading::Build)
            ),
            Self::Mirror(e) => write!(
                f,
                "the mirror refused: {}",
                // reads-at: build — a node's refusal is read at the build that ran it
                e.render(geom_brep::recourse::Reading::Build)
            ),
            Self::Motion(e) => write!(f, "the placement's motion refused: {e}"),
            // What a match says of the sections is said of what their
            // author drew.
            Self::Skin { error, sections } => match &**error {
                SkinError::Match(refusal) => {
                    refusal.write_naming(f, |f, site| say_match_site(f, by, sections, site))
                }
                error => write!(f, "the skin construction refused: {error}"),
            },
            Self::LoftStrut { strut, fault } => match fault {
                StrutFault::NotDrawn {
                    section,
                    profile,
                    piece,
                } => {
                    say!(
                        f,
                        format_args!(
                            "strut {} of its match ends on section {} at {}, which ",
                            geom_core::ordinal(*strut),
                            geom_core::ordinal(*section),
                            crate::names::words::role_np(piece.role)
                        ),
                        by.node(*profile),
                        " does not draw. ",
                    )?;
                    write!(
                        f,
                        "{}",
                        crate::sentence::Recourse(
                            "write the match again, the strut ending on a piece the profile draws"
                        )
                    )
                }
                StrutFault::LoopsApart { profiles: [a, b] } => {
                    say!(
                        f,
                        format_args!(
                            "strut {} of its match is on one loop of ",
                            geom_core::ordinal(*strut)
                        ),
                        by.node(*a),
                        " and on another of ",
                        by.node(*b),
                        ", and a loft joins outline to outline and hole to hole in written \
                         order. ",
                    )?;
                    write!(
                        f,
                        "{}",
                        crate::sentence::Recourse("end the strut on the loops that pair")
                    )
                }
            },
            Self::Loft(e) => write!(
                f,
                "the loft assembly refused: {}",
                // reads-at: build — a node's refusal is read at the build that ran it
                e.render(geom_brep::recourse::Reading::Build)
            ),
            Self::PathSweep(e) => say!(
                f,
                "the path sweep refused: ",
                crate::spoken::ToldText::new(e.clone())
            ),
            Self::ScrewSweep(refusal) => {
                f.write_str("the screw sweep refused: ")?;
                refusal.say_source(f, by)
            }
            Self::MissingInput { input } => {
                say!(f, by.node_as(*input, "input"), " names no live node")
            }
            Self::AxisPiece { piece } => write!(
                f,
                "its axis runs along a {} that is no longer drawn. {}",
                piece.role,
                crate::sentence::Recourse(
                    "turn it about another straight piece, or about the profile's x or y axis"
                )
            ),
            // What was read has gone, and an unnamed source of it has
            // nothing of its own to be called by. A document keeps no
            // word of what a deleted variable was, so a body seat says
            // both: the body, or a source whose body may still stand.
            Self::UnresolvedRead { slot, var } if by.nameless(*var) => write!(
                f,
                "its {slot} {} {} that was deleted. {}",
                slot.agree("reads", "read"),
                match slot.kind() {
                    crate::SlotKind::Is(crate::VarKind::Body)
                    | crate::SlotKind::Placeable
                    | crate::SlotKind::Cleared
                    | crate::SlotKind::Leaning => "a body or a source",
                    crate::SlotKind::Is(crate::VarKind::Profile) => "a profile",
                    crate::SlotKind::Is(crate::VarKind::Path) => "a path",
                    crate::SlotKind::Is(crate::VarKind::Text) => "a string",
                    crate::SlotKind::Is(crate::VarKind::Font) => "a font",
                    _ => "something",
                },
                crate::sentence::Recourse(point_again(*slot))
            ),
            Self::UnresolvedRead { slot, var } if is_lettering(*slot) => say!(
                f,
                format_args!("its {slot} {} ", slot.agree("reads", "read")),
                by.said_var(*var),
                format_args!(
                    ", which was deleted. {}",
                    crate::sentence::Recourse(point_again(*slot))
                )
            ),
            Self::UnresolvedRead { slot, var } => say!(
                f,
                format_args!("its {slot} {} ", slot.agree("reads", "read")),
                by.said_var(*var),
                format_args!(
                    ", which no live operation defines: what it read was deleted. {}",
                    crate::sentence::Recourse(point_again(*slot))
                )
            ),
            Self::SelectResolve {
                slot,
                var,
                reference,
                error,
            } => match by.selection_reference(*slot, *var, *reference, error.name()) {
                Some(at) => say!(
                    f,
                    crate::spoken::Said(&crate::resolve::AboutReference(error, at), by)
                ),
                None => say!(
                    f,
                    "a selected name failed to resolve: ",
                    crate::spoken::Said(error.as_ref(), by)
                ),
            },
            Self::ToleranceConflict {
                document_eps,
                process_eps,
            } => write!(
                f,
                "document ε {document_eps:e} conflicts with the process ε {process_eps:e} \
                 (one process, one ε)"
            ),
            Self::ParamBox { source } => say!(f, Said(&source, by)),
            Self::Seed { source } => say!(f, Said(&source, by)),
            Self::RecordRefused => f.write_str(
                "the build of record built no value at this node; where it refused the node, \
                 its refusal is the record's own, at the same node. Recourse: answer the \
                 record's refusal there",
            ),
            Self::RecordMispaired(mispairing) => write!(
                f,
                "{mispairing}. Recourse: hand the base-scalar evaluation of this document, \
                 built over this run's options with no seed, as its build of record"
            ),
            Self::WrongOperand {
                input,
                expected,
                found,
            } => say!(
                f,
                by.node_as(*input, "input"),
                format_args!(" carries kind {found}; the operand needs kind {expected}")
            ),
            Self::EmptyOperand { input } => say!(
                f,
                by.node_as(*input, "input"),
                " is the empty value, which has no cell or point to read"
            ),
            // The findings are the at-rest gate's.
            Self::NotFinished { findings } => write!(
                f,
                "the body this operation produced is not a finished body: {}",
                // reads-at: at_rest — the findings are the at-rest gate's
                findings.render(geom_brep::recourse::Reading::AtRest)
            ),
            Self::PastSessionBox { stood, found } => {
                use crate::sentence::Recourse;
                // The door stood the body past the box where a point of
                // it is shown past; where only the kernel's bound on its
                // faces is, the door may have.
                let (stands, stand, are) = match found {
                    topo::BoxFinding::Outside(_) => ("stands", "stands", "are"),
                    topo::BoxFinding::Unshown(_) => ("may stand", "may stand", "may be"),
                };
                let recourse = Recourse(stood.recourse());
                match stood {
                    StoodBy::Placement { placement } => say!(
                        f,
                        by.node_as(*placement, "placement"),
                        format_args!(
                            " {stands} its copy past the session box: {found}. {recourse}"
                        )
                    ),
                    StoodBy::ProfileFrame { datum: Some(datum) } => say!(
                        f,
                        "the frame its profile is drawn on, ",
                        by.node_as(*datum, "datum"),
                        format_args!(
                            ", {stands} the body past the session box: {found}. {recourse}"
                        )
                    ),
                    StoodBy::ProfileFrame { datum: None } => write!(
                        f,
                        "the frame its profile is drawn on {stands} the body past the session \
                         box: {found}. {recourse}"
                    ),
                    StoodBy::Lift => write!(
                        f,
                        "the sweep's lift along its profile's z {stands} the body past the \
                         session box: {found}. {recourse}"
                    ),
                    StoodBy::Reflection => write!(
                        f,
                        "the mirror's reflection {stands} the image past the session box: \
                         {found}. {recourse}"
                    ),
                    StoodBy::ComputingFrame { operands } => {
                        write!(f, "the copies {are} too far apart to combine: ")?;
                        match operands {
                            Some([input, into]) => say!(
                                f,
                                by.node_as(*input, "input"),
                                sentence!(", read into ", by.node(*into), "'s frame, ")
                            )?,
                            None => f.write_str("a copy read into the first copy's frame ")?,
                        }
                        write!(f, "{stand} past the session box there: {found}. {recourse}")
                    }
                }
            }
            Self::UnfinishedLeaf {
                input,
                into,
                findings,
            } => {
                let input = by.node_as(*input, "input");
                match into {
                    None => say!(f, input, " does not finish where this operation takes it: ")?,
                    Some(into) => say!(
                        f,
                        input,
                        sentence!(
                            ", read into ",
                            by.node(*into),
                            "'s frame, does not finish there: "
                        )
                    )?,
                }
                write!(
                    f,
                    "{}",
                    // reads-at: at_rest — the findings are the at-rest gate's
                    findings.render(geom_brep::recourse::Reading::AtRest)
                )
            }
            Self::NoSuchPiece { pick, at } => say!(
                f,
                by.var_as("pick", *pick),
                format_args!(
                    " names no piece at step {} of its path: its copy's source holds none \
                     there. {}",
                    at + 1,
                    crate::sentence::Recourse("pick a piece the source holds")
                )
            ),
            Self::PieceShape { pick, family } => {
                let (is, recourse) = if *family {
                    (
                        "a family",
                        "read the copy whole, or place that member by itself and read its copy",
                    )
                } else {
                    ("one body", "read it without an index")
                };
                say!(
                    f,
                    "the piece that ",
                    by.var_as("pick", *pick),
                    format_args!(" picks is {is}. {}", crate::sentence::Recourse(recourse))
                )
            }
            Self::MemberOutOfRange { input, at } => {
                let at: Vec<String> = at.iter().map(i64::to_string).collect();
                say!(
                    f,
                    by.node(*input),
                    format_args!(
                        " has no member at [{}], which is outside its indices' range. {}",
                        at.join(", "),
                        crate::sentence::Recourse("read a member each index's count holds")
                    )
                )
            }
            Self::MemberLeftOut { input, at, fault } => {
                let at: Vec<String> = at.iter().map(i64::to_string).collect();
                let (why, recourse) = match fault {
                    LeftOutFault::NoSuchMember => (
                        "and it has none there: that is outside its indices' range",
                        "leave out a member each index's count holds, or none",
                    ),
                    LeftOutFault::OutsideTheRow => (
                        "and reads another row of its members, which that is not in",
                        "leave out a member of the row it reads, or none",
                    ),
                    LeftOutFault::Twice => ("twice", "leave each member out once"),
                };
                say!(
                    f,
                    "a list leaves out the member of ",
                    by.node(*input),
                    format_args!(
                        " at [{}] {why}. {}",
                        at.join(", "),
                        crate::sentence::Recourse(recourse)
                    )
                )
            }
            Self::MemberRefused { at, source } => {
                let at = member_at(at, by);
                say!(f, "the member at ", at, " refused: ", Said(&**source, by))
            }
            Self::TwoBinders { a, b } => say!(
                f,
                "the node reads the indices ",
                by.read(*a),
                " and ",
                by.read(*b),
                format_args!(
                    ", which are of two binders, and a reader repeats inside one binder. {}",
                    crate::sentence::Recourse(
                        "bind both indices in one binder, or read what one binder yields"
                    )
                )
            ),
            Self::YieldsNothing { binder } => say!(
                f,
                "the node reads the index ",
                by.read(*binder),
                format_args!(
                    ", whose binder yields nothing. {}",
                    crate::sentence::Recourse("name what the binder yields")
                )
            ),
            Self::IndexCount { index, source } => {
                say!(
                    f,
                    "the count of index ",
                    by.read(*index),
                    " did not evaluate: ",
                    Said(source, by)
                )
            }
            Self::IndexCountOutOfRange { index, count } if *count < 0 => say!(
                f,
                "the count of index ",
                by.read(*index),
                format_args!(
                    " evaluated to {count}, below zero. Recourse: make it \
                 evaluate to zero or more"
                )
            ),
            Self::IndexCountOutOfRange { index, count } => say!(
                f,
                "the count of index ",
                by.read(*index),
                format_args!(
                    " evaluated to {count}, and a member index is a 32-bit \
                 value, so no count past {} can name its members. Recourse: lower the count",
                    crate::MemberCountFault::ADMITS.end()
                )
            ),
            // Every role word is already a complete noun phrase for
            // the vector (the `*_ROLE` constants are where they are
            // written), so the sentence names the role and nothing
            // after it.
            Self::DegenerateDirection { role } => {
                write!(f, "the {role} has zero length")
            }
            Self::UnderflowedDirection { role } => write!(
                f,
                "the {role} underflowed to zero length, though it still names a \
                 direction. {}",
                geom_core::RANGE_ENDING
            ),
            // A point has no length to speak of.
            Self::NonFiniteDirection { role } if *role == wire::FRAME_ORIGIN_ROLE => write!(
                f,
                "the {role} is not a finite point. {}",
                geom_core::RANGE_ENDING
            ),
            Self::NonFiniteDirection { role } => write!(
                f,
                "the {role} has no finite length (a component overflows the norm or is \
                 not a number). {}",
                geom_core::RANGE_ENDING
            ),
            Self::Band(e) => write!(
                f,
                "the ambient tolerance could not form a classification band: {e}"
            ),
            Self::MissingSlot { slot } => {
                write!(
                    f,
                    "the node's wiring expected its {} input, which is absent. {}",
                    by.slot_here(*slot),
                    geom_core::KERNEL_DEFECT_ENDING
                )
            }
            Self::Escalated { source } => {
                // What the decision was deciding, in words; the name is
                // routing and rides `Debug`.
                write!(
                    f,
                    "{}",
                    source.undecided(
                        crate::decision::subject(source),
                        crate::decision::ending(source.predicate, source)
                    )
                )
            }
            Self::MeasureEscalated { source }
            | Self::PlacementAxisEscalated { source }
            | Self::PoseDirectionEscalated { source } => {
                let what = crate::decision::subject(source);
                write!(f, "{what} is too close to call: {source}")
            }
            Self::PoseRead { pose, fault } => write!(
                f,
                "{} {pose} read off geometry found none: {fault}. Recourse: {}",
                crate::sentence::article(&pose.to_string()),
                fault.recourse()
            ),
            Self::PoseDegenerate { construction } => say!(f, Said(&construction, by)),
            Self::PoseScalar { var: _, source } => say!(
                f,
                "a scalar the pose reads did not evaluate: ",
                Said(source, by)
            ),
            Self::CountOutOfRange {
                slot,
                count,
                admits,
            } => {
                let (least, most) = (*admits.start(), *admits.end());
                write!(
                    f,
                    "the {} input evaluated to {count}, and it admits ",
                    by.slot_here(*slot)
                )?;
                if most == i64::MAX {
                    write!(f, "at least {least}")?;
                } else {
                    write!(f, "{least} to {most}")?;
                }
                f.write_str(". Recourse: make it evaluate within that range")
            }
            Self::UnschedulableCycle => {
                f.write_str("the node is in, or downstream of, a dependency cycle")
            }
            // #380: the payload is editor-core's OWN diagnostic, not a
            // kernel refusal riding the variant — it has no other route
            // to a human, so it is carried through rather than dropped.
            Self::Naming(e) => say!(f, "name emission failed: ", Said(e, by)),
            Self::FoldStep {
                member,
                read,
                refusal,
            } => say!(
                f,
                format_args!("the fold refused at the step that folds in member {member} ("),
                by.read(*read),
                "): ",
                Said(refusal.as_ref(), by)
            ),
            Self::Shell { error, site } => crate::verbs::shell::say_refusal(f, by, error, site),
            Self::ShellLaneUnsupported { scalar } => write!(
                f,
                "the shell door has no lane at the {scalar} scalar: hollowing validates what it \
                 built with a certified claim, and this scalar does not certify — the \
                 base-scalar evaluation beside this one is where the shell is built"
            ),
            Self::Draft { error, site } => crate::verbs::draft::say_refusal(f, by, error, site),
            Self::LeastDraft { error } => write!(f, "{error}"),
            Self::DraftLaneUnsupported { scalar } => write!(
                f,
                "a draft certifies what it built, and the {scalar} scalar certifies nothing. \
                 Recourse: read the draft in the plain evaluation of this document"
            ),
            Self::MeasureRefUnreadable {
                slot,
                var: _,
                error,
            } => {
                say!(
                    f,
                    format_args!("the measure's {slot} could not be read back: "),
                    Said(&error, by)
                )
            }
            Self::MeasureUnsupported(refusal) => write!(f, "{refusal}"),
            // The predicate is routing, and rides `Debug`.
            Self::MeasureNotParallel {
                verb,
                a,
                b,
                predicate: _,
            } => {
                let [needs, these, pick] = measure::needs_parallel(a, b);
                write!(
                    f,
                    "{} {verb} needs {needs}, {these}. {}",
                    crate::sentence::article(verb),
                    crate::sentence::Recourse(pick)
                )
            }
            Self::MeasureNonFinite { source } => say!(
                f,
                "the measured expression did not evaluate to a finite value: ",
                Said(source, by)
            ),
            Self::PayloadExpr { what, source } => say!(
                f,
                format_args!("{what} failed to evaluate: "),
                Said(source, by)
            ),
            Self::AssertionDimension { measured, bound } => write!(
                f,
                "the assertion's bound is {} {bound} and the measure it constrains is \
                 {} {measured} — an assertion compares like with like or not at all",
                bound.article(),
                measured.article()
            ),
            Self::WitnessBifurcation(refusal) => {
                write!(f, "{}", crate::witness::BranchSelectionRefused(refusal))
            }
            // The reference is data, not prose: the typed arm keeps it,
            // and a surface names the part by what it knows it as.
            Self::Part { fault, .. } => say!(f, "instantiating the part: ", Said(&fault, by)),
        }
    }
}

/// The kind where no document is at hand: each node by its tag.
impl core::fmt::Display for NodeErrorKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl NodeErrorKind {
    /// **What this refusal holds of another**: the one list of the arms
    /// that wrap a refusal. [`Self::raised`], [`Self::capped`] and
    /// [`Self::carried`] read it, and what looks past a member or a step
    /// reads [`Self::raised`], so nothing lists the arms again.
    ///
    /// Exhaustive, and a row reads each arm that is declared with a
    /// refusal in it against what is answered here
    /// (`wrapped_rows::every_arm_that_wraps_a_refusal_says_so`).
    fn holds(&self) -> Holds<'_> {
        match self {
            Self::MemberRefused { source, .. } => Holds::Quoted(source),
            Self::FoldStep { refusal, .. } => Holds::Quoted(refusal),
            Self::Part { doc_ref, fault } => {
                fault
                    .carried_held()
                    .map_or(Holds::Own(None), |(node, refusal, held)| {
                        Holds::Carried(CarriedLevel {
                            document: CarriedIn::Part { doc_ref, held },
                            node,
                            refusal,
                        })
                    })
            }
            Self::Mate(fault) => fault.carried().map_or(Holds::Own(None), |(node, refusal)| {
                Holds::Carried(CarriedLevel {
                    document: CarriedIn::ThisDocument,
                    node,
                    refusal,
                })
            }),
            // The operation that an allowance reaches
            // (`verbs::VerbOut::need`).
            Self::Shell { error, .. } => Holds::Own(error.capped()),
            Self::NotFinished { findings } | Self::UnfinishedLeaf { findings, .. } => {
                Holds::Own(findings.capped())
            }
            Self::Expr { .. }
            | Self::Profile(_)
            | Self::RepeatedProfile { .. }
            | Self::ProfileReplay { .. }
            | Self::ProfileLaneReplay { .. }
            | Self::Trace(_)
            | Self::Text { .. }
            | Self::Extrude(_)
            | Self::Revolve(_)
            | Self::Tube(_)
            | Self::Split(_)
            | Self::ContactCarry { .. }
            | Self::Blend { .. }
            | Self::Boolean { .. }
            | Self::Transform(_)
            | Self::Mirror(_)
            | Self::Motion(_)
            | Self::Skin { .. }
            | Self::Loft(_)
            | Self::LoftStrut { .. }
            | Self::PathSweep(_)
            | Self::ScrewSweep(_)
            | Self::MissingInput { .. }
            | Self::UnresolvedRead { .. }
            | Self::SelectResolve { .. }
            | Self::ToleranceConflict { .. }
            | Self::ParamBox { .. }
            | Self::Seed { .. }
            | Self::RecordRefused
            | Self::RecordMispaired(_)
            | Self::WrongOperand { .. }
            | Self::EmptyOperand { .. }
            | Self::PastSessionBox { .. }
            | Self::MemberOutOfRange { .. }
            | Self::MemberLeftOut { .. }
            | Self::TwoBinders { .. }
            | Self::YieldsNothing { .. }
            | Self::IndexCount { .. }
            | Self::IndexCountOutOfRange { .. }
            | Self::NoSuchPiece { .. }
            | Self::PieceShape { .. }
            | Self::DegenerateDirection { .. }
            | Self::NonFiniteDirection { .. }
            | Self::UnderflowedDirection { .. }
            | Self::Band(_)
            | Self::MissingSlot { .. }
            | Self::Escalated { .. }
            | Self::MeasureEscalated { .. }
            | Self::PlacementAxisEscalated { .. }
            | Self::PoseDirectionEscalated { .. }
            | Self::PoseRead { .. }
            | Self::PoseDegenerate { .. }
            | Self::PoseScalar { .. }
            | Self::CountOutOfRange { .. }
            | Self::UnschedulableCycle
            | Self::Naming(_)
            | Self::ShellLaneUnsupported { .. }
            | Self::Draft { .. }
            | Self::DraftLaneUnsupported { .. }
            | Self::LeastDraft { .. }
            | Self::WitnessBifurcation(_)
            | Self::SpaceMismatch { .. }
            | Self::CrossingUnverified { .. }
            | Self::MeasureRefUnreadable { .. }
            | Self::MeasureNonFinite { .. }
            | Self::MeasureNotParallel { .. }
            | Self::MeasureUnsupported(_)
            | Self::PayloadExpr { .. }
            | Self::AssertionDimension { .. }
            | Self::AxisPiece { .. } => Holds::Own(None),
        }
    }

    /// **The refusal itself, where this one quotes it**: a family's at
    /// one member and a fold's at one step are the same node's refusal
    /// with the place added, so what repairs them, or answers them, is
    /// read off the refusal inside. Any other kind is its own.
    #[must_use]
    pub fn raised(&self) -> &Self {
        let mut kind = self;
        while let Holds::Quoted(inner) = kind.holds() {
            kind = inner;
        }
        kind
    }

    /// **The cap this refusal reached** (DESIGN `[failure]`), or `None`
    /// where more work is not what it lacks: what a caller reads to run
    /// again at a larger [`EvalOptions::allowance`]. A refusal that holds
    /// another answers for it, whether it quotes it ([`Self::raised`]) or
    /// carries another node's ([`Self::carried_chain`]), since a part is
    /// evaluated under its instancing run's allowance.
    #[must_use]
    pub fn capped(&self) -> Option<geom_core::descent::Capped> {
        let mut kind = self;
        loop {
            kind = match kind.holds() {
                Holds::Own(capped) => return capped,
                Holds::Quoted(inner) => inner,
                Holds::Carried(level) => level.refusal.kind(),
            };
        }
    }

    /// **The refusal this one carries, when it carries one**: the node
    /// that raised it and the refusal itself — the exception written
    /// over this type's `Display`, as a value.
    ///
    /// Two arms carry one. A part whose product failed carries the failed
    /// node's refusal, and one whose product was poisoned carries the refusal of
    /// the node that poisoned it, in the REFERENCED document's id space; a
    /// placement of which a mate's pose, or what a value reads, did not
    /// evaluate carries that refusal, in its own document
    /// ([`crate::MateFault::carried`]). A refusal that quotes one of the two
    /// ([`Self::raised`], a family of instances at one member) carries
    /// what it carries. One step only: a surface reads the whole
    /// chain through [`NodeErrorKind::carried_chain`].
    #[must_use]
    pub fn carried(&self) -> Option<(RecipeNodeId, &NodeRefusal)> {
        self.carries().map(|level| (level.node, level.refusal))
    }

    /// The level this refusal carries. A mate's is in the document this
    /// refusal was raised in, said as [`CarriedIn::ThisDocument`].
    fn carries(&self) -> Option<CarriedLevel<'_>> {
        match self.raised().holds() {
            Holds::Carried(level) => Some(level),
            Holds::Own(_) | Holds::Quoted(_) => None,
        }
    }

    /// **The reference this node could not resolve, and the seam rule
    /// that refused it**: `None` for every arm but a part whose
    /// resolver refused ([`PartFault::Unresolved`]). A part that
    /// resolved and then failed inside, or was never tried, did not fail
    /// on its reference.
    #[must_use]
    pub fn unresolved_reference(
        &self,
    ) -> Option<(&crate::ident::DocRef, crate::part::ResolveFault)> {
        match self {
            Self::Part {
                doc_ref,
                fault: parts::PartFault::Unresolved { fault, .. },
            } => Some((doc_ref, *fault)),
            _ => None,
        }
    }

    /// **Whether this node failed on its pin**: the store holds no
    /// version the reference pins ([`crate::ResolveFault::NotHeld`]).
    #[must_use]
    pub fn fails_on_its_pin(&self) -> bool {
        matches!(
            self.unresolved_reference(),
            Some((_, crate::part::ResolveFault::NotHeld))
        )
    }

    /// **Every refusal this one carries, outermost first**, each with
    /// the document its node is in: the one reading every surface draws
    /// a traceback from. A part inside a part yields one level per
    /// document, and the last level is the node that refused.
    pub fn carried_chain(&self) -> CarriedChain<'_> {
        CarriedChain {
            next: CarriedChain::step(self, CarriedIn::ThisDocument),
        }
    }
}

/// **What a refusal holds of another** ([`NodeErrorKind::holds`]).
enum Holds<'a> {
    /// None: the refusal is its own, with the cap it reached, if it
    /// reached one.
    Own(Option<geom_core::descent::Capped>),
    /// The same node's, at one part of its work, which its sentence
    /// quotes.
    Quoted(&'a NodeErrorKind),
    /// Another node's, which its sentence points at.
    Carried(CarriedLevel<'a>),
}

/// **Which document a carried refusal's node is in.** A node number
/// means nothing without it: a part's node is numbered in the part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarriedIn<'a> {
    /// The document whose evaluation raised the outermost refusal.
    ThisDocument,
    /// The part `doc_ref` names, whose nodes the level names are `held`
    /// as the version it pins holds them ([`PartFault::held`]).
    Part {
        /// The reference crossed into the part.
        doc_ref: &'a crate::ident::DocRef,
        /// The part's nodes, as its fault keeps them.
        held: &'a crate::spoken::HeldNodes,
    },
}

impl<'a> CarriedIn<'a> {
    /// The reference crossed into the part the level is in; `None` for
    /// the outermost document.
    #[must_use]
    pub fn doc_ref(&self) -> Option<&'a crate::ident::DocRef> {
        match self {
            CarriedIn::ThisDocument => None,
            CarriedIn::Part { doc_ref, .. } => Some(doc_ref),
        }
    }
}

/// **One level of a carried chain**: the node that refused, the
/// document it is in, and its refusal.
#[derive(Clone, Copy, Debug)]
pub struct CarriedLevel<'a> {
    /// The document [`CarriedLevel::node`] is numbered in.
    pub document: CarriedIn<'a>,
    /// The node that raised the refusal.
    pub node: RecipeNodeId,
    /// Its refusal.
    pub refusal: &'a NodeRefusal,
}

impl<'a> CarriedLevel<'a> {
    /// What says the level's nodes, `here` being the speaker for the
    /// document the outermost refusal was raised in: a part's nodes are
    /// said as its fault holds them, never from `here`, which may hold the
    /// same id as another node.
    pub(crate) fn speaker(&self, here: crate::spoken::Speaker<'a>) -> crate::spoken::Speaker<'a> {
        match self.document {
            CarriedIn::ThisDocument => here,
            CarriedIn::Part { held, .. } => crate::spoken::Speaker::held(held),
        }
    }

    /// The level as its node's own tree draws it
    /// ([`NodeRefusal::line_at`]), its nodes said by `here`, the speaker
    /// for the document the outermost refusal was raised in, when the
    /// level is in it, and as the part's fault holds them when it is in a
    /// part.
    #[must_use]
    pub fn line_in(&self, here: crate::spoken::Speaker<'a>) -> crate::Sentence {
        self.refusal.line_at(self.node, self.speaker(here))
    }

    /// The level where no document is at hand: a node of the outermost
    /// document by its tag, a part's as its fault holds it.
    #[must_use]
    pub fn line(&self) -> crate::Sentence {
        self.line_in(crate::spoken::Speaker::TAG)
    }
}

/// The iterator [`NodeErrorKind::carried_chain`] and
/// [`crate::MateFault::carried_chain`] answer.
#[derive(Clone, Debug)]
pub struct CarriedChain<'a> {
    next: Option<CarriedLevel<'a>>,
}

impl<'a> CarriedChain<'a> {
    /// The chain whose first level is `first`, in `document`.
    pub(crate) fn from_first(
        first: Option<(RecipeNodeId, &'a NodeRefusal)>,
        document: CarriedIn<'a>,
    ) -> Self {
        Self {
            next: first.map(|(node, refusal)| CarriedLevel {
                document,
                node,
                refusal,
            }),
        }
    }

    /// The level `kind` carries, when it carries one. A part's level is
    /// in the part; a mate's is in `outer`, the document `kind` itself
    /// was raised in.
    fn step(kind: &'a NodeErrorKind, outer: CarriedIn<'a>) -> Option<CarriedLevel<'a>> {
        let level = kind.carries()?;
        Some(match level.document {
            CarriedIn::ThisDocument => CarriedLevel {
                document: outer,
                ..level
            },
            CarriedIn::Part { .. } => level,
        })
    }
}

impl<'a> Iterator for CarriedChain<'a> {
    type Item = CarriedLevel<'a>;

    fn next(&mut self) -> Option<CarriedLevel<'a>> {
        let level = self.next.take()?;
        self.next = Self::step(level.refusal.kind(), level.document);
        Some(level)
    }
}

impl NodeError {
    /// **The failure as the frame that owns the node's document speaks
    /// it**: the node as `doc` holds it now ([`Doc::spoken`]), then its
    /// kind's prose, each name it forwards within the table
    /// `evaluation`, the evaluation that raised it, holds it in
    /// ([`crate::Speaker::within`]). The error lives in the
    /// [`Evaluation`], which a frame holds across edits (and a label edit
    /// recomputes nothing), so it holds the id and never a label a rename
    /// could leave stale.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
        evaluation: &dyn crate::NameTables,
    ) -> crate::Sentence {
        failed_line(
            self.node,
            &self.kind,
            crate::spoken::Speaker::of(doc).within(evaluation),
        )
    }

    /// **The kind's prose alone, spoken from `doc`**: each node and
    /// each formula's reader as `doc` holds them now, each name within
    /// its table in `evaluation`, the one that raised it, and the failing
    /// node as `this <noun>` where the prose names one of its seats.
    /// What a consumer that names the node itself quotes as the cause,
    /// in place of the kind's documentless `Display`, which writes a
    /// reader `#<ordinal>:<hex>`.
    #[must_use]
    pub fn kind_spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
        evaluation: &dyn crate::NameTables,
    ) -> crate::Sentence {
        let by = crate::spoken::Speaker::of(doc).within(evaluation);
        crate::spoken::Said(&self.kind, by.about(self.node)).sentence()
    }
}

/// The [`NodeError`] rendering where no document is at hand: each node
/// by its tag, then its kind's prose.
impl core::fmt::Display for NodeError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{}",
            failed_line(self.node, &self.kind, crate::spoken::Speaker::TAG)
        )
    }
}

impl core::error::Error for NodeError {}

/// An evaluation's identity token (spec D5, GQ2): callers tag each
/// launched evaluation and discriminate stale results by comparing the
/// epoch a result carries against the newest one they minted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Epoch(pub u64);

static EPOCH_COUNTER: AtomicU64 = AtomicU64::new(1);

impl Epoch {
    /// Mints a process-unique epoch (monotone).
    pub fn mint() -> Self {
        Self(EPOCH_COUNTER.fetch_add(1, Ordering::Relaxed))
    }
}

/// The cooperative cancel token (spec D5): checked before each node
/// starts and before each member of a family; tokens are never threaded
/// into kernel ops, so a node that has started finishes.
///
/// **A run is stopped in one of two ways.** Canceled, it begins nothing
/// more ([`Self::cancel`]). Given up for a newer run, it goes on to the one
/// thing that costs next to nothing and that a window draws: the copy of a
/// body that it was working out ([`Self::give_up`]). To every reader but
/// that schedule the two are one. Either way what is held is still handed
/// out. `evaluate_at_descent` says, in one place, which steps a stop does
/// not reach.
#[derive(Clone, Default)]
pub struct CancelToken(Arc<Canceling>);

/// How a token was stopped, the later the stronger.
#[derive(Clone, Copy)]
enum StopOf {
    GivenUp = 1,
    Canceled = 2,
}

#[derive(Default)]
struct Canceling {
    /// 0 until it is stopped, then a [`StopOf`].
    stop: AtomicU8,
    /// Who waits, to be told ([`CancelToken::wakes`]).
    waiting: std::sync::Mutex<Vec<std::sync::Weak<dyn kept::Wake>>>,
}

impl core::fmt::Debug for CancelToken {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("CancelToken")
            .field(&self.is_canceled())
            .finish()
    }
}

impl CancelToken {
    /// A fresh, un-canceled token.
    pub fn new() -> Self {
        Self::default()
    }

    /// Requests cancelation (any thread, any time), of a run given up
    /// too.
    pub fn cancel(&self) {
        self.stop(StopOf::Canceled);
    }

    /// Gives the run up for a newer one of the same document: over kept
    /// results ([`evaluate_kept`]) it still places each body that it was
    /// working out. Of a run without them it is [`Self::cancel`].
    pub fn give_up(&self) {
        self.stop(StopOf::GivenUp);
    }

    fn stop(&self, how: StopOf) {
        // Set before anyone is told, so that whoever wakes sees it.
        self.0.stop.fetch_max(how as u8, Ordering::SeqCst);
        let waiting = std::mem::take(&mut *self.waiting());
        for wake in waiting.iter().filter_map(std::sync::Weak::upgrade) {
            wake.wake();
        }
    }

    /// Whether the run is stopped, either way.
    pub fn is_canceled(&self) -> bool {
        self.0.stop.load(Ordering::SeqCst) != 0
    }

    /// Whether it is given up, and not canceled since.
    fn is_given_up(&self) -> bool {
        self.0.stop.load(Ordering::SeqCst) == StopOf::GivenUp as u8
    }

    fn waiting(&self) -> std::sync::MutexGuard<'_, Vec<std::sync::Weak<dyn kept::Wake>>> {
        (self.0.waiting.lock()).unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// `wake` is called when cancelation is requested, as long as something
    /// else holds it.
    fn wakes(&self, wake: Arc<dyn kept::Wake>) {
        let mut waiting = self.waiting();
        waiting.retain(|wake| wake.strong_count() > 0);
        waiting.push(Arc::downgrade(&wake));
    }
}

/// What a scalar must satisfy to be evaluated: decided predicates, the
/// memo's content bits, the certification brackets the props lane
/// needs, the scalar's at-rest gate policy (`topo::AtRestPolicy`,
/// which answers the four injected doors — the offset fit's, the
/// fitted pcurves', the plane × NURBS lane's and the shell verb's — and
/// names the scalar; the
/// part seam gathers a referenced document's product, so evaluation
/// owns a gate policy per scalar), the two per-scalar
/// analysis capabilities
/// (`crate::analysis::AxisScalar` for the parameter box,
/// `crate::analysis::SeedScalar` for the E4 seed — both scalar-free
/// options whose capability lives at the scalar), whether its lane is
/// the profile's first pass ([`ProfileLane`]), and `Send + Sync` for
/// the rayon schedule.
/// ONE name for the set, stated at the evaluation-service seam that
/// owns it — so the modules below this one (`parts`) name the
/// requirement rather than restate it, and the compound `Bounds` bound
/// stays inside the seam the 2026-07-29 Bounds scope rule ratified.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the evaluation-service seam's
// scalar, confined to eval/{mod,parts}.rs by its doc (evalscalar-allowlist.sh)
pub trait EvalScalar:
    Decide
    + ContentBits
    + geom_core::Bounds
    + Send
    + Sync
    + topo::AtRestPolicy
    + crate::analysis::AxisScalar
    + crate::analysis::SeedScalar
    + crate::mate::SolveScalar
    + ProfileLane
    + crate::checks::at_rest::LocalizeLane
{
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: EvalScalar's blanket impl, the
// declaration's bound set spelled once
impl<T> EvalScalar for T where
    T: Decide
        + ContentBits
        + geom_core::Bounds
        + Send
        + Sync
        + topo::AtRestPolicy
        + crate::analysis::AxisScalar
        + crate::analysis::SeedScalar
        + crate::mate::SolveScalar
        + ProfileLane
        + crate::checks::at_rest::LocalizeLane
{
}

/// **The certified-leaf replay door** (ERROR-DESIGN E12): a leaf
/// replays at the certified scalar. It lives inside `eval/mod.rs` because it names
/// `EvalScalar`, which the evaluation-service seam confines to this file
/// and `parts.rs`.
pub(crate) mod leaf {
    use super::{
        CancelToken, ContentKey, EvalOptions, EvalScalar, Evaluation, ValuePayload, evaluate,
    };

    // ------------------------------------------- the certified-leaf replay
    //
    // A leaf replays at the certified scalar, the one `crate::drive`
    // certified it at.

    /// **The lane a certified leaf is replayed on** (ERROR-DESIGN E12):
    /// `Sym<Interval>` inside a fresh session at this budget, with
    /// these atom-algebra rules and this retry ladder
    /// (`geom_core::SymRetry`) — the three dials `drive::SymbolicDials`
    /// carries, so a leaf read back here runs the tier the drive
    /// certified at and not a narrower one. The lane rides
    /// `ParamBoxVerdict::symbolic` from the drive to the consumer.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub(crate) struct LeafLane {
        /// The freezing budget.
        pub budget: geom_core::SymBudget,
        /// The atom-algebra rules.
        pub rules: geom_core::SymRules,
        /// The retry ladder.
        pub retry: geom_core::SymRetry,
    }

    /// What a consumer wants read off a leaf's replay.
    #[derive(Debug, Clone, Copy, Default)]
    pub(crate) struct LeafRequest {
        /// Read the per-node content keys (the content tie's currency).
        pub keys: bool,
        /// Read this observed variable's value.
        pub measure: Option<crate::VarId>,
        /// Read this assertion node's verdict.
        pub assertion: Option<crate::node::RecipeNodeId>,
    }

    /// What a measure node's replay came to: the certified bracket, `None`
    /// inside the `Ok` when the value carries a domain violation, and the
    /// node with its reason when there was no measured value at all.
    ///
    /// A named type because the nesting is three deep and each layer means
    /// something different — a consumer reading it should meet the three
    /// states by name rather than by unwrapping.
    pub(crate) type MeasureRead =
        Result<Option<(f64, f64)>, (Option<crate::node::RecipeNodeId>, crate::Sentence)>;

    /// What came back.
    #[derive(Debug, Clone, Default)]
    pub(crate) struct LeafReadback {
        /// Per-node content keys, in evaluation order (empty unless asked).
        pub keys: Vec<(crate::node::RecipeNodeId, ContentKey)>,
        /// The measure node's CERTIFIED bracket — `Ok(None)` when the value
        /// carries a domain violation, `Err` when the node has no measured
        /// value at all (with the node and its reason).
        pub measure: Option<MeasureRead>,
        /// The assertion node's verdict, its two numbers each read as its
        /// ends over the leaf.
        pub assertion: Option<crate::measure::AssertionVerdict<geom_core::Interval>>,
    }

    /// **Replays one leaf on `lane` and reads back what `want` asks for** —
    /// the ONE door every certified-leaf consumer goes through
    /// ([`LeafLane`]).
    ///
    /// It lives here rather than at each consumer because the lane is the
    /// evaluation service's own fact: a consumer that set up its own
    /// session would be deciding, per file, which build it is reading —
    /// which is exactly the drift that made a perfectly good verdict
    /// report as "not of this build".
    ///
    /// # Errors
    ///
    /// How the replay stopped short, where it did: there is nothing to
    /// read.
    pub(crate) fn replay_leaf(
        doc: &crate::doc::Doc<crate::program::ProfileProgram>,
        opts: &EvalOptions,
        lane: LeafLane,
        cancel: &CancelToken,
        want: LeafRequest,
        tol: geom_core::Tol,
    ) -> Result<LeafReadback, super::Stopped> {
        let (out, _) =
            geom_core::sym::with_session_retry(lane.budget, lane.rules, lane.retry, || {
                let ev: Evaluation<geom_core::Sym<geom_core::Interval>> =
                    evaluate(doc, None, cancel, opts, tol)?;
                Ok(read_leaf(doc, &ev, want))
            });
        out
    }

    /// **A consumer that reads a leaf's replay at the scalar its lane
    /// runs**, for a read [`LeafRequest`] does not name: the clearance
    /// query, which hands the replay's bodies to the engine's door.
    pub(crate) trait AtLeaf {
        /// What the read answers.
        type Out;

        /// The read, over the leaf's replay at `T`, with the clearance
        /// engine's door at `T`: every leaf lane is a certifying
        /// scalar, so the door is held rather than asked for.
        fn at<T: geom_core::Certifies + topo::AtRestPolicy>(
            self,
            ev: &Evaluation<T>,
            clearance: topo::ClearanceLane<T>,
        ) -> Self::Out;
    }

    /// **Replays one leaf on `lane` and hands the replay to `read`**:
    /// [`replay_leaf`]'s replay, for a read that has to run inside the
    /// symbolic session the replay ran in.
    ///
    /// # Errors
    ///
    /// How the replay stopped short, where it did: `read` is not asked.
    pub(crate) fn read_leaf_with<A: AtLeaf>(
        doc: &crate::doc::Doc<crate::program::ProfileProgram>,
        opts: &EvalOptions,
        lane: LeafLane,
        cancel: &CancelToken,
        tol: geom_core::Tol,
        read: A,
    ) -> Result<A::Out, super::Stopped> {
        let (out, _) =
            geom_core::sym::with_session_retry(lane.budget, lane.rules, lane.retry, || {
                let ev: Evaluation<geom_core::Sym<geom_core::Interval>> =
                    evaluate(doc, None, cancel, opts, tol)?;
                Ok(read.at(&ev, topo::ClearanceLane::certified()))
            });
        out
    }

    /// The reads themselves, at whatever scalar the lane ran, inside the
    /// session it ran in: every number a consumer sees is a value's ends,
    /// read through its expression where it moves over the leaf
    /// (ERROR-DESIGN E12).
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the evaluation-service seam
    fn read_leaf<T: EvalScalar + geom_core::CertifiedEnclosure>(
        doc: &crate::doc::Doc<crate::program::ProfileProgram>,
        ev: &Evaluation<T>,
        want: LeafRequest,
    ) -> LeafReadback {
        let mut out = LeafReadback::default();
        if want.keys {
            out.keys = ev
                .order
                .iter()
                .filter_map(|&id| ev.result(id)?.content_key().map(|key| (id, key)))
                .collect();
        }
        if let Some(var) = want.measure {
            out.measure = Some(
                ev.reading_spoken(doc, var)
                    .map(|value| geom_core::Bounds::ends(value).map(geom_core::Ends::pair)),
            );
        }
        if let Some(id) = want.assertion {
            out.assertion = match ev.value(id).map(|v| &v.payload) {
                Some(ValuePayload::Assertion(a)) => Some(a.clone().map(T::bracket_read)),
                _ => None,
            };
        }
        out
    }
}

pub(crate) use leaf::{AtLeaf, LeafLane, LeafRequest, read_leaf_with, replay_leaf};

/// Evaluation options (spec D5/D6).
#[derive(Debug, Clone)]
pub struct EvalOptions {
    /// The identity token to carry (spec D5). [`EvalOptions::default`]
    /// mints a fresh one.
    pub epoch: Epoch,
    /// Whether nodes that do not wait for one another may run at once
    /// (spec D6), each starting once everything it reads has settled
    /// ([`crew`]). A RUNTIME switch so the D9 determinism cross-check can
    /// compare both schedules in one test run; results land by node
    /// id either way — order is data, not schedule.
    ///
    /// The `k_stats` recordings (verdicts, escalations, `probe`
    /// samples) are the serial walk's at any thread count, in the
    /// serial walk's order.
    ///
    /// A request, not a guarantee: while the calling thread has a
    /// symbolic session or shape report installed
    /// (`geom_core::sym::decisions_are_thread_portable`) the run is the
    /// serial walk.
    pub parallel: bool,
    /// Which candidate-generation path boolean nodes run (M5 PR 8) —
    /// a runtime switch in the `parallel` mold so the BVH differential
    /// suite can compare a tree-backed and a brute-force evaluation of
    /// the SAME document in one test run. Results are bit-identical
    /// either way (the tree prunes, predicates decide — the suite pins
    /// it), which is also why the strategy is deliberately NOT part of
    /// any content key. What does depend on the strategy is the verdict
    /// LOG (`NodeValue::verdicts`): pruning runs strictly fewer
    /// predicates, so logs are only comparable within one strategy (the
    /// diff engine always compares production runs), and a pair the
    /// tree prunes can refuse where the brute-force sweep examines it.
    /// So a prior that ran the other strategy is no memo for this run
    /// ([`PriorRefusal::Options`]). Production default: `Realized`.
    pub boolean_sweep: topo::SweepStrategy,
    /// The document seam (ASM-2A D-3): how an `InstantiatePart` node
    /// reaches the document it pins. `None` — the default — crosses no
    /// seam: a part the prior evaluation carried is served from it (the
    /// pin says which content, A4), and every other instantiate node
    /// refuses typed rather than pretending a part is empty.
    pub resolver: Option<Arc<dyn crate::part::PartResolver>>,
    /// The PARAMETER BOX this evaluation runs over (E6's leaf replay):
    /// each named axis binds `nominal + [lo, hi]` instead of the
    /// nominal. `None` — the default — is the nominal build, and is
    /// what every build-path evaluation passes.
    ///
    /// Scalar-free by construction: the box is offsets, and the
    /// evaluation's own scalar decides whether it can carry them
    /// ([`crate::analysis::AxisScalar`]). A scalar that cannot refuses
    /// the whole evaluation, node by node, rather than quietly
    /// evaluating at the nominals.
    pub param_box: Option<Arc<crate::analysis::ParamBox>>,
    /// The E4 SEEDING: which parameter each slot of the tangent carries
    /// in this evaluation — the `param_box` seam's twin. Empty — the
    /// default — is every build-path evaluation, bit for bit: the
    /// environment is left exactly as the box door (or the nominal
    /// door) built it.
    ///
    /// At most as many parameters as the scalar has slots (DUAL-DESIGN
    /// DL1: more parameters are more evaluations). Scalar-free like the
    /// box: the seeding names variables, and the evaluation's scalar
    /// decides whether it can carry them
    /// ([`crate::analysis::SeedScalar`]) — a tangentless scalar, or one
    /// with fewer slots, refuses every node typed rather than silently
    /// dropping a seed, and an unknown or `Count` variable refuses at env
    /// construction, before any node runs. Seeding composes with
    /// `param_box` exactly where both capabilities meet
    /// (`Dual<Interval>` over a box of no width: value channel the box's
    /// point, tangent the seeds; a span of width refuses at the axis door).
    pub seeding: crate::analysis::Seeding,
    /// **Every continuous free variable a symbol**
    /// ([`crate::analysis::var_env_symbolic`]): the environment the
    /// coincidence door replays a document in. `false` — the default —
    /// is every other evaluation. Exclusive with `param_box`, which
    /// widens named variables over a box instead: an evaluation asked
    /// for both refuses every node. A part it resolves binds its own
    /// variables as symbols of its own document, so a prior that ran
    /// under the other setting is no memo for this run
    /// ([`PriorRefusal::Options`]).
    pub symbols: bool,
    /// **Record the document's content pin** ([`Evaluation::pin`]):
    /// the run canonicalizes the document it read once, after the walk.
    /// `false` — the default — records none, because a canonicalization
    /// costs a sizeable fraction of a build and the memo needs no pin.
    /// The run a sensitivity report is bound to asks for it (DL3).
    pub pin: bool,
    /// **A second computing frame** (D10 `[placement.frame]`, test 13):
    /// each construction's body mapped by a rotation and translation of
    /// its own ([`ComputingTwist::for_node`], this twist varied
    /// irrationally by the node's identity, a part's nodes too) and
    /// framed by its inverse, so every operation computes in a frame the
    /// twist turned, its operands in frames turned apart, while every
    /// body stands where it did in its space. Answer-preserving up to the
    /// rounding of the frames, and test-facing as [`Self::parallel`] is:
    /// the row that holds the frame no part of meaning compares both.
    /// It enters no key, and a prior that ran under another frame is no
    /// memo for this run ([`PriorRefusal::Options`]).
    /// `None` — the default — is the evaluation as built. A test's
    /// setting: only test builds compile it.
    #[cfg(any(test, feature = "test-support"))]
    pub computing_twist: Option<ComputingTwist>,
    /// **How a test sets the run's schedule** ([`Rehearsal`]). `None` —
    /// the default — is the machine's. No result, record or refusal reads
    /// it. A test's setting: only test builds compile it.
    #[cfg(any(test, feature = "test-support"))]
    pub rehearsal: Option<Rehearsal>,
    /// **The run's member budget** (D9): the listing steps every family
    /// of the run may take together, a listing step being one index
    /// value bound while a family's members are listed, memo-served or
    /// not. Families are charged at admission in the schedule's order,
    /// before anything is built; the first whose charge passes what
    /// remains stops the run as [`Halted::Exhausted`]. The budget
    /// enters no key: a run under it is the same run at any budget.
    /// [`DEFAULT_MEMBER_BUDGET`] by default.
    pub member_budget: u64,
    /// **What the run lets each of the kernel's questions spend**
    /// (DESIGN `[failure]`): a work factor, at least 1, times every cap
    /// it reaches, which today are the offset fit's two
    /// (`geom_brep::offset_fit::OFFSET_FIT_SAMPLE_CAP` and
    /// `OFFSET_FIT_WORK`). A node that reached a cap says so
    /// ([`NodeErrorKind::capped`]), and a run at a larger factor may
    /// answer it. What the answers needed of it is
    /// [`Evaluation::work_need`].
    ///
    /// It decides whether a node has a value, never which, so it enters
    /// no key and the document records none: a run at one factor reads a
    /// prior made at another. A node that a prior refused is asked again
    /// under this run's allowance, unless kept results ([`KeptResults`])
    /// hold the refusal at this very allowance; and a node it answered
    /// keeps its answer at a smaller one. A
    /// build of record ([`evaluate_recorded`]) is no prior: what it
    /// refused stays refused in the run bound to it, so one that refused
    /// anything is the record of runs at its own allowance alone
    /// ([`RecordMispairing::Options`]), and one that answered everything
    /// is the record of a run at any.
    ///
    /// [`geom_core::WorkAllowance::ONE`] by default.
    pub allowance: geom_core::WorkAllowance,
    /// **Whether a refused operation is asked what builds in its place**:
    /// a blend too big for its face then says the size that fits
    /// ([`crate::FailureLever::Slot`]), found by building blends, up to
    /// [`sweep::blend::build::MOST_EDGES`] edges of them. For a run whose
    /// refusals a person reads: `true` by default, and `false` in every
    /// run a door makes for its own answer ([`Stop::options`]), a drive's
    /// leaves among them. The cancel token is polled between two builds, and
    /// a refusal whose search was cut short is no run's result.
    /// It enters no key: only a refusal reads it, and what keeps refusals
    /// ([`KeptResults`]) serves one to runs that ask the same.
    pub remedies: bool,
}

/// **A schedule a test sets** ([`EvalOptions::rehearsal`]).
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Default)]
pub struct Rehearsal {
    /// The word that draws which ready step a free seat takes, on one
    /// seat too; `None` takes the earliest in the serial order.
    pub draw: Option<u64>,
    /// Called on the thread that runs a node, just before the node's
    /// operation: one that does not return holds that operation, and only
    /// what needs it. The nodes of a part, or of the rebuild a clearance
    /// is verified on, do not call it.
    pub before: Option<Arc<dyn Fn(RecipeNodeId) + Send + Sync>>,
}

#[cfg(any(test, feature = "test-support"))]
impl core::fmt::Debug for Rehearsal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { draw, before } = self;
        f.debug_struct("Rehearsal")
            .field("draw", draw)
            .field("before", &before.is_some())
            .finish()
    }
}

/// **The member budget a run has unless its caller states another**
/// ([`EvalOptions::member_budget`]). A member costs about 17.5 KB and
/// 1.1 ms in a debug build (a ring of copies of one block), so the
/// default admits about 1.1 GB and a minute and a quarter of members:
/// well within a desktop's memory, and short enough that a run nobody
/// can cancel answers in about a minute.
pub const DEFAULT_MEMBER_BUDGET: u64 = 65_536;

/// **What stops a run the kernel starts on its caller's behalf**: the
/// caller's cancel token, member budget and work allowance together
/// ([`EvalOptions::member_budget`], [`EvalOptions::allowance`]). A door that builds the options of
/// the evaluations it runs (a drive's leaves, a stackup's passes, a
/// clearance replay) takes one from its caller, so what
/// the caller set reaches every evaluation inside it. A door handed
/// whole [`EvalOptions`] takes the token alone: its options carry the
/// rest.
#[derive(Debug, Clone)]
pub struct Stop {
    /// The caller's token: canceling it cancels every evaluation the
    /// door runs.
    pub cancel: CancelToken,
    /// The member budget each evaluation the door runs is held to.
    pub member_budget: u64,
    /// What each evaluation the door runs lets a question spend.
    pub allowance: geom_core::WorkAllowance,
}

impl Default for Stop {
    /// A token nobody else holds, [`DEFAULT_MEMBER_BUDGET`], and every
    /// cap as its question states it: a run whose caller states none of
    /// them.
    fn default() -> Self {
        Self {
            cancel: CancelToken::new(),
            member_budget: DEFAULT_MEMBER_BUDGET,
            allowance: geom_core::WorkAllowance::ONE,
        }
    }
}

impl Stop {
    /// `cancel`, at the one default budget ([`DEFAULT_MEMBER_BUDGET`])
    /// and allowance.
    #[must_use]
    pub fn canceled_by(cancel: &CancelToken) -> Self {
        Self {
            cancel: cancel.clone(),
            member_budget: DEFAULT_MEMBER_BUDGET,
            allowance: geom_core::WorkAllowance::ONE,
        }
    }

    /// The stop of a caller that evaluates under `opts` with `cancel`.
    #[must_use]
    pub fn of(cancel: &CancelToken, opts: &EvalOptions) -> Self {
        Self {
            cancel: cancel.clone(),
            member_budget: opts.member_budget,
            allowance: opts.allowance,
        }
    }

    /// `opts`, held to this stop's budget and allowance, and searching for no
    /// remedy ([`EvalOptions::remedies`]): the door reads its runs for its own
    /// answer, and a refused blend's size is said by the run that draws it.
    ///
    /// *Not yet* where only the door's run refuses the blend: a certified
    /// clearance's sentence is read by a person, and names no size
    /// (`work/ux/a-blend-refused-only-by-the-certifying-run-names-no-size.md`).
    #[must_use]
    pub fn options(&self, opts: EvalOptions) -> EvalOptions {
        EvalOptions {
            member_budget: self.member_budget,
            allowance: self.allowance,
            remedies: false,
            ..opts
        }
    }
}

/// **An evaluation a door ran stopped short of its schedule**: canceled
/// by its caller, or out of its member budget. The door refuses with it
/// rather than read what had settled as an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stopped {
    /// The caller's token was canceled.
    Canceled,
    /// An evaluation ran out of its member budget.
    Exhausted {
        /// The budget it ran out of.
        budget: u64,
    },
}

impl core::fmt::Display for Stopped {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Canceled => write!(
                f,
                "it was canceled before it finished. {}",
                crate::sentence::Recourse("ask again, and let it finish")
            ),
            Self::Exhausted { budget } => write!(
                f,
                "an evaluation inside it ran out of its member budget of {budget} listing steps. {}",
                crate::sentence::Recourse(crate::sentence::RAISE_THE_MEMBER_BUDGET)
            ),
        }
    }
}

impl core::error::Error for Stopped {}

/// **A rigid motion stated in `f64`**, lifted to an evaluation's scalar
/// ([`EvalOptions::computing_twist`]): a turn of `angle` radians about
/// the unit `axis` through the origin, then the translation `by`. A
/// test's setting, compiled by test builds only: its numbers are the
/// test's, and enter through the test's door.
#[cfg(any(test, feature = "test-support"))]
#[derive(Debug, Clone, Copy)]
pub struct ComputingTwist {
    /// The turn's axis, unit.
    pub axis: [f64; 3],
    /// The turn, in radians.
    pub angle: f64,
    /// The translation after it.
    pub by: [f64; 3],
}

#[cfg(any(test, feature = "test-support"))]
impl ComputingTwist {
    /// **This twist varied for one construction**, a deterministic and
    /// irrational function of the node's identity (its ordinal and its
    /// mint digest, which differs between documents, so a part's nodes
    /// turn apart from the host's): its angle advanced, its axis tipped
    /// and its translation moved by sines of irrational multiples of a
    /// number the identity reads. Two constructions of one run compute in
    /// frames turned apart, so an operation that read an operand's body
    /// as its own coordinates would compare bodies in two frames.
    #[must_use]
    pub fn for_node(self, id: crate::RecipeNodeId) -> Self {
        // Reduced so the sines stay well conditioned; any spread works.
        #[allow(clippy::cast_precision_loss)]
        let k = f64::from(id.0.ordinal()) + (id.0.digest() % 10_007) as f64;
        let (s2, s3, s5, s7) = (
            2.0_f64.sqrt(),
            3.0_f64.sqrt(),
            5.0_f64.sqrt(),
            7.0_f64.sqrt(),
        );
        let tipped = [
            self.axis[0] + 0.5 * geom_core::Real::sin(k * s3),
            self.axis[1] + 0.5 * geom_core::Real::cos(k * s5),
            self.axis[2] + 0.5 * geom_core::Real::sin(k * s7),
        ];
        let norm = tipped.iter().map(|c| c.powi(2)).sum::<f64>().sqrt();
        let axis = if norm > 0.25 {
            tipped.map(|c| c / norm)
        } else {
            self.axis
        };
        Self {
            // period: angle — an angle by construction at f64, where Period::angle() would read the
            // same τ
            axis,
            // An exact `fmod` into `[0, τ)` of any magnitude, read only as
            // a turn's angle: `Period::at_or_above` would name the same
            // copy, but reads NaN past `i32::MAX` turns, which an advanced
            // angle may reach.
            angle: (self.angle + k * (s2 - 1.0)).rem_euclid(std::f64::consts::TAU),
            by: [
                self.by[0] + geom_core::Real::cos(k * s3 * s5),
                self.by[1] + geom_core::Real::sin(k * s5 * s7),
                self.by[2] + geom_core::Real::cos(k * s2 * s7),
            ],
        }
    }

    /// The motion at scalar `T`.
    ///
    /// # Errors
    ///
    /// An axis no unit direction decides (refused as the motion's linear
    /// part, which it states no number for), or a part that is not finite.
    pub(crate) fn at<T: Decide>(
        &self,
        tol: Tol,
    ) -> Result<geom_core::RigidMotion<T>, geom_core::RigidMotionError> {
        let number = geom_core::test_support::fixture::<T>;
        let lift = |v: [f64; 3]| geom_core::Vec3::new(number(v[0]), number(v[1]), number(v[2]));
        let not_unit = geom_core::RigidMotionError::NonFinite(geom_core::MotionPart::Linear);
        let band = geom_core::Band::linear(tol).map_err(|_| not_unit)?;
        let axis = geom_core::UnitVec3::new(
            lift(self.axis),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .map_err(|_| not_unit)?;
        geom_core::RigidMotion::rotation_then_translation(axis, number(self.angle), lift(self.by))
    }
}

/// **Whether this scalar's lane IS the profile's first pass** — the
/// one per-scalar fact the profile lift turns on.
///
/// Every evaluation elaborates profile geometry twice. The first pass
/// runs at `f64` whatever the evaluation's scalar: it resolves the
/// program at the nominal, replays it and validates it, and records
/// every structure decision it made (C6: structure is selected once,
/// identically for every lane). The second pass resolves the same
/// program at the evaluation's scalar, over its own environment, and
/// elaborates it GUIDED by that record: every decision is consumed and
/// re-verified there and none is remade, so a `Dual` seed on a profile
/// dimension carries its tangent and a parameter over a span of width
/// (at `Sym<Interval>`) widens the loop it describes. A decision the lane cannot confirm refuses the
/// node typed rather than quietly keeping the nominal structure.
///
/// At `f64`, over an environment that binds the nominal bit for bit,
/// the second pass is the first, bit for bit (the PP6 fence), so that
/// lane takes the first pass's validated form instead of running it
/// again. In its place the node logs what that pass decides there: the
/// first pass's decisions less those guidance pins
/// ([`profile::validate::PINNED_UNDER_GUIDANCE`]), so its log is the one running
/// the pass would have left, and an `f64` log compares with any lane's. A box at `f64` whose
/// degenerate axis binds `nominal + c` is not the first pass's
/// environment, so the second pass runs there. Which
/// scalar is `f64` is a fact about the TYPE, decided by the impl and
/// never by a number; it carries no value across scalars (`Self` is
/// `f64` where it answers). Sealed: no scalar outside this crate can
/// claim it.
pub trait ProfileLane: profile_lane::Sealed {
    /// The first pass's validated form, and the lines along its straight
    /// pieces, as this lane's, where this lane
    /// is the first pass: `f64`, with `params` binding every variable
    /// to `nominal`'s bits. `None` on every other scalar.
    fn pass_one<'p>(
        _first: (&'p profile::ValidatedProfile<f64>, &'p PieceLines<f64>),
        _params: &crate::expr::VarEnv<Self>,
        _nominal: &crate::expr::VarEnv<f64>,
    ) -> Option<(&'p profile::ValidatedProfile<Self>, &'p PieceLines<Self>)> {
        None
    }

    /// **Whether this lane is the first pass** ([`Self::pass_one`]'s
    /// condition): `f64`, with `params` binding every variable to
    /// `nominal`'s bits. The lane a failed profile's written loops are
    /// kept on ([`Evaluation::written`]).
    fn is_first_pass(
        _params: &crate::expr::VarEnv<Self>,
        _nominal: &crate::expr::VarEnv<f64>,
    ) -> bool {
        false
    }

    /// **A motion at this lane as `f64`**, where this lane is `f64`;
    /// `None` on every other scalar.
    fn motion_f64(_motion: &geom_core::RigidMotion<Self>) -> Option<geom_core::RigidMotion<f64>> {
        None
    }

    /// [`Self::pass_one`] for a path's chain.
    fn path_pass_one<'p>(
        _chain: &'p profile::PlanarChain<f64>,
        _params: &crate::expr::VarEnv<Self>,
        _nominal: &crate::expr::VarEnv<f64>,
    ) -> Option<&'p profile::PlanarChain<Self>> {
        None
    }

    /// **`nominal`, sharing what it holds with `env`** where the two bind
    /// alike ([`crate::shared_map::SharedMap`]), so that each node asks
    /// whether they do ([`Self::is_first_pass`]) of what its member bound,
    /// and not of the document's variables. `nominal` as it is on every
    /// scalar that is never the first pass.
    fn nominal_env(
        _env: &crate::expr::VarEnv<Self>,
        nominal: crate::expr::VarEnv<f64>,
    ) -> crate::expr::VarEnv<f64> {
        nominal
    }

    /// **This lane's results as the nominal document's**, where this
    /// lane is the first pass ([`Self::pass_one`]'s condition): what a
    /// profile reading a trace resolves its first pass off
    /// (`wire::trace`). `None` on every other scalar, which reads an
    /// `f64` evaluation of the nominal built beside it, which
    /// `eval_node` is handed apart from what its op is.
    #[allow(private_interfaces)] // sealed: no reader outside the crate holds results
    fn nominal_results<'r>(
        _results: &'r results::Results<'_, Self>,
        _params: &crate::expr::VarEnv<Self>,
        _nominal: &crate::expr::VarEnv<f64>,
    ) -> Option<&'r results::Results<'r, f64>>
    where
        Self: Decide + topo::AtRestPolicy,
    {
        None
    }
}

mod profile_lane {
    /// The seal on [`super::ProfileLane`], over the scalars this crate
    /// evaluates at.
    pub trait Sealed: geom_core::Real {}
    impl Sealed for f64 {}
    #[cfg(feature = "probe")]
    impl Sealed for geom_core::Probe {}
    impl Sealed for geom_core::Interval {}
    impl<T> Sealed for geom_core::Sym<T> where geom_core::Sym<T>: geom_core::Real {}
    impl<T, D> Sealed for geom_core::Dual<T, D> where geom_core::Dual<T, D>: geom_core::Real {}
}

impl ProfileLane for f64 {
    fn pass_one<'p>(
        first: (&'p profile::ValidatedProfile<f64>, &'p PieceLines<f64>),
        params: &crate::expr::VarEnv<f64>,
        nominal: &crate::expr::VarEnv<f64>,
    ) -> Option<(&'p profile::ValidatedProfile<f64>, &'p PieceLines<f64>)> {
        binds_nominal(params, nominal).then_some(first)
    }

    fn is_first_pass(
        params: &crate::expr::VarEnv<f64>,
        nominal: &crate::expr::VarEnv<f64>,
    ) -> bool {
        binds_nominal(params, nominal)
    }

    fn motion_f64(motion: &geom_core::RigidMotion<f64>) -> Option<geom_core::RigidMotion<f64>> {
        Some(*motion)
    }

    fn path_pass_one<'p>(
        chain: &'p profile::PlanarChain<f64>,
        params: &crate::expr::VarEnv<f64>,
        nominal: &crate::expr::VarEnv<f64>,
    ) -> Option<&'p profile::PlanarChain<f64>> {
        binds_nominal(params, nominal).then_some(chain)
    }

    fn nominal_env(
        env: &crate::expr::VarEnv<f64>,
        nominal: crate::expr::VarEnv<f64>,
    ) -> crate::expr::VarEnv<f64> {
        if binds_nominal(env, &nominal) {
            env.clone()
        } else {
            nominal
        }
    }

    #[allow(private_interfaces)] // the trait's own
    fn nominal_results<'r>(
        results: &'r results::Results<'_, f64>,
        params: &crate::expr::VarEnv<f64>,
        nominal: &crate::expr::VarEnv<f64>,
    ) -> Option<&'r results::Results<'r, f64>> {
        binds_nominal(params, nominal).then_some(results)
    }
}

/// Whether `params` binds every variable to `nominal`'s bits.
fn binds_nominal(params: &crate::expr::VarEnv<f64>, nominal: &crate::expr::VarEnv<f64>) -> bool {
    use crate::expr::ParamValue;
    let same = |a: &ParamValue<f64>, b: &ParamValue<f64>| match (a, b) {
        (
            ParamValue::Continuous { dim, value },
            ParamValue::Continuous {
                dim: other,
                value: at,
            },
        ) => dim == other && value.to_bits() == at.to_bits(),
        (ParamValue::Count(n), ParamValue::Count(m)) => n == m,
        _ => false,
    };
    params.bindings.same_by(&nominal.bindings, same)
        && params.refused.same_by(&nominal.refused, |a, b| a == b)
        && params.written.same_by(&nominal.written, |(), ()| true)
}

/// `f64` wearing a counter, and a lane of its own: its second pass
/// runs, so the profile's decisions are recorded at it.
#[cfg(feature = "probe")]
impl ProfileLane for geom_core::Probe {}

impl ProfileLane for geom_core::Interval {}

impl<T: geom_core::Real> ProfileLane for geom_core::Sym<T> where geom_core::Sym<T>: geom_core::Real {}

impl<T: geom_core::Real, D> ProfileLane for geom_core::Dual<T, D> where
    geom_core::Dual<T, D>: geom_core::Real
{
}

/// **[`evaluate`] with the profile's second pass run at `f64` too** —
/// the pass an `f64` lane over the nominal skips ([`ProfileLane`]),
/// run by the evaluator's own path so a row can hold the skipping
/// evaluation's profile values and verdict logs against it. A part the
/// document instantiates is evaluated with the skip.
#[cfg(any(test, feature = "test-support"))]
pub fn evaluate_running_pass_two<T: OwnRecord>(
    doc: &Doc<ProfileProgram>,
    opts: &EvalOptions,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>> {
    let request = Request {
        pass_two: PassTwo::Run,
        ..Request::default()
    };
    let ran = evaluate_at_descent(doc, request, &CancelToken::new(), opts, tol);
    pinned(doc, opts, ran, tol)
}

/// The interval lane's solve: a refusal quotes an enclosure's midpoint,
/// the one `f64` read the lane makes of what it measured (the bracket
/// door, at the evaluation-service seam), and the angle is the
/// certified enclosure.
impl crate::mate::SolveScalar for geom_core::Interval {
    fn quoted(self) -> f64 {
        geom_core::SpanLocate::middle(self).unwrap_or(f64::NAN)
    }

    fn upper(self) -> f64 {
        geom_core::interval::certified_hi(self)
    }

    fn spins_by_frames() -> bool {
        true
    }

    fn exactly_zero(self) -> bool {
        geom_core::Bounds::ends(self).and_then(geom_core::Ends::point) == Some(0.0)
    }

    /// The point enclosure `[0, 0]`, as `exactly_zero` reads it: an
    /// enclosure's midpoint rounds to zero for `[−5e−324, 0]`, which is no
    /// zero everywhere it stands for.
    fn zero_everywhere(self) -> bool {
        self.exactly_zero()
    }

    fn solve_atan2(y: Self, x: Self) -> Self {
        crate::mate::solve::box_atan2(y, x)
    }
}

/// The seed lane's solve: a refusal quotes the value channel — its
/// lane's own number — and the angle's value channel is its lane's
/// `solve_atan2` (the platform's over `f64`, `box_atan2` over an
/// interval) with the dual's own tangent beside it.
impl<T, D> crate::mate::SolveScalar for geom_core::Dual<T, D>
where
    T: crate::mate::SolveScalar,
    D: geom_core::Tangent<T>,
    geom_core::Dual<T, D>: geom_core::Decide,
{
    fn quoted(self) -> f64 {
        self.value.quoted()
    }

    fn upper(self) -> f64 {
        self.value.upper()
    }

    fn spins_by_frames() -> bool {
        T::spins_by_frames()
    }

    /// As the value channel's. A point box is one value of the parameter,
    /// so a coordinate exactly zero over it may still move with it: what
    /// tightens a reading keeps the tangent
    /// ([`SpanLocate::read_exactly`](geom_core::SpanLocate::read_exactly)).
    fn exactly_zero(self) -> bool {
        self.value.exactly_zero()
    }

    /// As the value channel's: its readers select a construction with it,
    /// which a dual does on its value alone (DL5.3), and each construction
    /// carries the tangent.
    fn zero_everywhere(self) -> bool {
        self.value.zero_everywhere()
    }

    fn solve_atan2(y: Self, x: Self) -> Self {
        // atan2: user — an angle the user states or reads
        let angle = geom_core::Real::atan2(y, x);
        Self {
            value: T::solve_atan2(y.value, x.value),
            deriv: angle.deriv,
        }
    }
}

/// The symbolic tier's solve: its lane scalar's quote, and the tier's
/// own `atan2`, which records the expression. Its value channel is
/// `Real::atan2` (`libm`'s at `f64`), the one the `f64` lane reads. A chart's
/// spin is set from its frames, as on the interval lane, so a chart's map
/// differs from the `f64` lane's by its rounding.
impl<T: crate::mate::SolveScalar> crate::mate::SolveScalar for geom_core::Sym<T>
where
    geom_core::Sym<T>: geom_core::Decide,
{
    #[expect(
        clippy::disallowed_methods,
        reason = "proposal: the solver's f64 proposal reads the value's number; its admitting check runs at the lane"
    )]
    fn quoted(self) -> f64 {
        self.value().quoted()
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "sign: the solver reads the value's upper end, and `mate::solve::on_an_axis` reads it as a sign past the read door (work/msolve/a-mate-on-an-axis-reads-an-upper-end-as-a-sign-past-the-read-door.md)"
    )]
    fn upper(self) -> f64 {
        self.value().upper()
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "exact zero: an enclosure of exactly [0, 0] is zero at every member, a definite answer of the value, which the door never re-asks"
    )]
    fn exactly_zero(self) -> bool {
        self.value().exactly_zero()
    }

    /// **A box lane's point zero, never a point lane's number**: at
    /// `Sym<Interval>` the enclosure `[0, 0]`, which holds over the whole
    /// box the lane claims over; at `Sym<f64>` never, since the replay's
    /// claim ranges over every value of the symbols and the number is the
    /// nominal's alone (DESIGN `[scalars]`). The form's own zero is the
    /// follow-up (BOXFINISH's EX1, `Expression::proves_zero`).
    #[expect(
        clippy::disallowed_methods,
        reason = "exact zero: an enclosure of exactly [0, 0] is zero at every member, a definite answer of the value, which the door never re-asks"
    )]
    fn zero_everywhere(self) -> bool {
        self.value().exactly_zero()
    }

    /// A chart's map is set from its frames, `rot(a, θ)·S·O`: a
    /// polynomial in the chart's inputs, with no `atan2` of the folded
    /// map and no renormalized axes for the tier to see through. It is
    /// the measured spelling's map over the reals because `S` is the least
    /// turn as a function of its directions: neither the least turn nor
    /// the chart's aligned axis reads an exact value off the nominal at
    /// `Sym` (`SolveScalar::zero_everywhere`), so `S` carries every
    /// variable the face's normal does.
    fn spins_by_frames() -> bool {
        true
    }

    fn solve_atan2(y: Self, x: Self) -> Self {
        crate::mate::solve::box_atan2(y, x)
    }
}

impl Default for EvalOptions {
    fn default() -> Self {
        Self {
            epoch: Epoch::mint(),
            parallel: false,
            boolean_sweep: topo::SweepStrategy::Realized,
            resolver: None,
            param_box: None,
            seeding: crate::analysis::Seeding::default(),
            symbols: false,
            pin: false,
            #[cfg(any(test, feature = "test-support"))]
            computing_twist: None,
            #[cfg(any(test, feature = "test-support"))]
            rehearsal: None,
            member_budget: DEFAULT_MEMBER_BUDGET,
            allowance: geom_core::WorkAllowance::ONE,
            remedies: true,
        }
    }
}

/// **A pose variable bound against an evaluation**, as a reader at
/// `slot` binds it ([`wire::pose`]): a definition at the evaluation's
/// lane scalar from the results it reads, an operation's output from
/// that operation's value. Pose values are bound at their readers and
/// held nowhere, so this is how a test reads one without a reader.
///
/// # Errors
///
/// The refusal the reader at `slot` would carry.
#[doc(hidden)]
pub fn bound_pose<T: EvalScalar>(
    doc: &crate::ProfileDoc,
    ev: &Evaluation<T>,
    slot: crate::OperandSlot,
    read: impl Into<crate::pose::RoleRead<crate::VarId>>,
    tol: Tol,
) -> Result<PoseValue<T>, NodeErrorKind> {
    let view = wire::View::of_evaluation(ev);
    wire::pose::eval_pose(doc, &view, slot, read.into(), &probe_env(doc, ev), tol)
}

/// **The faces `program` traces, read against an evaluation** as its
/// own resolution reads them ([`wire::trace`]): each carrier in its
/// body's coordinates, with the maps between the sketch's and the
/// body's. Empty for a profile drawn on no frame. `program` need not be
/// a node of `doc`: its frame and faces are read off `doc`'s variables,
/// and the bodies they select off `ev`'s results.
///
/// # Errors
///
/// The refusal the profile would carry for its frame's or a face's
/// read.
pub fn traced_faces<T: EvalScalar + crate::mate::SolveScalar>(
    doc: &crate::ProfileDoc,
    ev: &Evaluation<T>,
    program: &ProfileProgram,
    tol: Tol,
) -> Result<Vec<crate::trace::TracedFace<T>>, NodeErrorKind> {
    traced_faces_in(doc, ev, program, None, tol)
}

/// **The faces the profile node `profile` traces, read through the frame
/// its own carriage decided** ([`ProfileValue::drawn_frame`]): what a
/// reader after the profile reads, never selecting the frame again.
/// `None` where the profile has no value.
fn traced_faces_of<T: EvalScalar + crate::mate::SolveScalar>(
    doc: &crate::ProfileDoc,
    ev: &Evaluation<T>,
    profile: RecipeNodeId,
    tol: Tol,
) -> Option<Result<Vec<crate::trace::TracedFace<T>>, NodeErrorKind>> {
    let crate::Node::Profile(program) = doc.node(profile)? else {
        return None;
    };
    let ValuePayload::Profile(value) = &ev.value(profile)?.payload else {
        return None;
    };
    Some(traced_faces_in(doc, ev, program, value.frame.as_ref(), tol))
}

/// [`traced_faces`], through `decided` where it is in hand.
fn traced_faces_in<T: EvalScalar + crate::mate::SolveScalar>(
    doc: &crate::ProfileDoc,
    ev: &Evaluation<T>,
    program: &ProfileProgram,
    decided: Option<&wire::trace::DrawnFrame<T>>,
    tol: Tol,
) -> Result<Vec<crate::trace::TracedFace<T>>, NodeErrorKind> {
    let env = probe_env(doc, ev);
    Ok(wire::trace::drawn_in(
        doc,
        &wire::Seats::Whole(&wire::View::of_evaluation(ev)),
        program,
        decided,
        &env,
        tol,
    )?
    .map_or_else(Vec::new, |d| d.faces))
}

/// **`ev`'s environment, with what a probe lowered into `doc` reads
/// bound**: `doc` may be `ev`'s document with a probe lowered into it
/// (a draft's bundle, a profile's program), whose member reads mint
/// their indices as counts `ev` never bound, and whose values (a face's
/// chart's spin and slides, a mate's typed offset) are definitions it
/// never bound. They are bound in the run's order: each count as the
/// document holds it (`edit::written_count`), then the definitions over
/// them (`Doc::bind_definitions`). `ev`'s own where nothing is unbound.
fn probe_env<'e, T: EvalScalar>(
    doc: &crate::ProfileDoc,
    ev: &'e Evaluation<T>,
) -> std::borrow::Cow<'e, crate::expr::VarEnv<T>> {
    let unbound: Vec<crate::VarId> = doc
        .var_ids()
        .into_iter()
        .filter(|var| !ev.env.bindings.contains_key(var) && !ev.env.refused.contains_key(var))
        .filter(|&var| ev.env.size(var).is_err())
        .collect();
    let defined = unbound.iter().any(|&var| {
        let computed = doc.var(var).and_then(|held| held.def().computed());
        computed == Some(crate::var::Computed::ByFormula)
    });
    let counts: Vec<(crate::VarId, crate::expr::ParamValue<T>)> = unbound
        .into_iter()
        .filter_map(|var| {
            // A free variable the probe minted (a typed offset) at its
            // nominal, as the run binds every free one (`Doc::var_env`).
            let value = match doc.free(var) {
                Some(&crate::doc::FreeVar::Continuous { dim, value, .. }) => {
                    crate::expr::ParamValue::Continuous {
                        dim,
                        value: crate::expr::authored(value),
                    }
                }
                Some(&crate::doc::FreeVar::Count { value }) => {
                    crate::expr::ParamValue::Count(value)
                }
                None => crate::expr::ParamValue::Count(crate::edit::written_count(doc, var)?),
            };
            Some((var, value))
        })
        .collect();
    match (defined, counts.is_empty()) {
        (false, true) => std::borrow::Cow::Borrowed(&ev.env),
        _ => {
            let mut env = ev.env.clone();
            env.bindings.extend(counts);
            if defined {
                doc.bind_definitions(&mut env);
            }
            std::borrow::Cow::Owned(env)
        }
    }
}

/// **[`crate::mate::solve_document`] at a run's own scalar** — a box
/// run's poses enclosing each copy's over the box, a seed run's
/// carrying their tangents — under `opts`, whose box or seed the run
/// reads, and `cancel` cancels: a placement the run stopped before has
/// no answer. Here, at the evaluation seam, because
/// it reads an evaluation at a run's scalar.
pub fn solve_document_at<T>(
    doc: &Doc<ProfileProgram>,
    opts: &EvalOptions,
    cancel: &CancelToken,
    tol: Tol,
) -> crate::mate::SolvedPoses<T>
where
    T: crate::mate::SolveScalar + OwnRecord,
{
    let evaluation = evaluate::<T>(doc, None, cancel, opts, tol)
        .unwrap_or_else(|stopped| stopped.settled_alone());
    crate::mate::SolvedPoses::of(doc, &evaluation)
}

impl<T: crate::mate::SolveScalar + EvalScalar> crate::mate::SolvedPoses<T> {
    /// **Every placement's answer in `evaluation`**, the evaluation of
    /// `doc`: a placement that evaluated, its target and motion; one
    /// that refused its bundle, the fault.
    pub fn of(doc: &Doc<ProfileProgram>, evaluation: &Evaluation<T>) -> Self {
        let mut placed = BTreeMap::new();
        for id in doc.ids() {
            if doc
                .node(id)
                .and_then(crate::mate::solve::bundle_of)
                .is_none()
            {
                continue;
            }
            match evaluation.result(id) {
                Some(NodeResult::Ok(value)) => {
                    let Some(space) = doc.node_space(id) else {
                        unreachable!("a placement is in its target")
                    };
                    placed.insert(id, Ok((space, value.motion)));
                }
                // A family of placements placed its members, each by its
                // own motion: the family is one placement in its target,
                // carrying no one motion of its own, as its value did.
                Some(NodeResult::Members(_)) => {
                    let Some(space) = doc.node_space(id) else {
                        unreachable!("a placement is in its target")
                    };
                    placed.insert(id, Ok((space, None)));
                }
                Some(NodeResult::Failed(error)) => {
                    if let NodeErrorKind::Mate(fault) = &error.kind {
                        placed.insert(id, Err((**fault).clone()));
                    }
                }
                _ => {}
            }
        }
        Self {
            document: doc.id(),
            placed,
        }
    }
}

/// **A pose read bound against an evaluation, with no reader seat**
/// — a report's read of a pose variable ([`crate::mate::unobservable()`]).
pub(crate) fn read_pose_in<T: EvalScalar>(
    doc: &crate::ProfileDoc,
    ev: &Evaluation<T>,
    read: crate::pose::RoleRead<crate::VarId>,
    tol: Tol,
) -> Result<PoseValue<T>, NodeErrorKind> {
    wire::pose::read_pose(doc, &wire::View::of_evaluation(ev), read, &ev.env, tol)
}

/// **Why an evaluation is not a dual run's build of record**
/// ([`NodeErrorKind::RecordMispaired`]): the first input the record
/// read otherwise than the run, checked in this order by
/// [`evaluate_recorded`]. A record is a build of the run's input when
/// it is of the same document, at the same version (its content pin),
/// at the same tolerance and over the same options, the seed aside,
/// and built something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordMispairing {
    /// The record is of another document (DI3, the pairing predicate).
    Document {
        /// The document evaluated.
        expected: crate::ident::DocumentId,
        /// The document the record is of.
        found: crate::ident::DocumentId,
    },
    /// The record refused before building anything
    /// ([`Evaluation::refused_whole`]).
    NotABuild,
    /// The record carries no content pin ([`EvalOptions::pin`]), or one of
    /// the record and the document refused to canonicalize, so which
    /// version the record read is not known.
    Unpinned,
    /// The record read another version of the document, or, inside a
    /// part, a document of other content under the part's pin.
    Revision,
    /// The record decided at another tolerance.
    Tolerance,
    /// The record was built over other options: another parameter box,
    /// symbols, a seed, another computing frame, or, where it refused
    /// anything, another [`EvalOptions::allowance`].
    Options,
    /// The document instantiates a part, and the record crossed the
    /// document seam over no resolver where the run has one, or over one
    /// where the run has none: the parts it built are not the run's.
    Resolver,
}

impl RecordMispairing {
    /// Which options [`Self::Options`] is about, as every sentence that
    /// says it does.
    pub(crate) const WHICH_OPTIONS: &str = "(a parameter box, symbols, a seed, a computing \
        frame, or another work factor, larger or smaller, where the record refused anything)";
}

impl core::fmt::Display for RecordMispairing {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            // The ids stay on the payload: the sentence names the mismatch.
            Self::Document { .. } => {
                f.write_str("the build of record is of another document than the one evaluated")
            }
            Self::NotABuild => f.write_str("the build of record refused before building anything"),
            Self::Unpinned => f.write_str(
                "the build of record carries no content pin to say which version of the \
                 document it read",
            ),
            Self::Revision => f.write_str(
                "the build of record read another version of the document, or of a part, \
                 another document under the part's pin",
            ),
            Self::Tolerance => f.write_str("the build of record decided at another tolerance"),
            Self::Options => write!(
                f,
                "the build of record was built over other options {}",
                Self::WHICH_OPTIONS
            ),
            Self::Resolver => f.write_str(
                "the build of record crossed the document seam over no resolver where this \
                 run has one, or over one where it has none",
            ),
        }
    }
}

/// **Why a run took nothing from the prior it was handed**
/// ([`Evaluation::prior_refused`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriorRefusal {
    /// The prior is an evaluation of another document (DI3).
    Document(Mispaired),
    /// The prior ran under another second computing frame
    /// (`EvalOptions::computing_twist`, a test build's), another boolean
    /// candidate generation ([`EvalOptions::boolean_sweep`]) or the other setting
    /// of [`EvalOptions::symbols`]. An op reads each (a construction its
    /// frame, a boolean its strategy, whose verdict log and refusals
    /// differ, a part's own run all three) and no key hashes any, so a
    /// node of the prior with this run's keys need not hold this run's
    /// value. They are the run's, the same at every node, so the prior
    /// is refused whole rather than each written into every key.
    ///
    /// A caller that wants its prior read hands one made under the same
    /// three; a run handed another recomputes every node.
    Options,
    /// The prior was built under another expression table than the one
    /// this run's symbolic session is on, or under none
    /// ([`Evaluation::sym_table`]): its values name nodes this table
    /// does not hold, and a result reused from it would be read as
    /// unknowns. Another leaf of the same drive is another session on
    /// the same table, and its prior is read.
    ///
    /// A deferring session (`geom_core::sym::deferred`) is on a table of
    /// its own, so a prior from any other session is this refusal: a
    /// margin it calls `Zero` names an entry of its session's list, and
    /// a node's deferred entries do not ride its value. A prior built
    /// in the same deferring session names that session's entries, and
    /// is read.
    Table,
}

/// **Whether refusals made at `made_at` are a run's at `run`**: at the
/// same allowance alone. The allowance decides whether a node has a
/// value and never which, so an answer serves a run at any, and a
/// refusal, of whatever kind, serves none at another: which refusal a
/// node ends in can move with the work it was allowed, and a refusal's
/// reader is told the factor it was made at. The one spelling for a store that
/// serves refusals ([`PriorRefusal::of`]), for a build of record, whose
/// refused nodes its runs refuse unasked ([`RecordBinding::of`]), and for
/// a prior's part, whose row holds what the part refused
/// ([`parts::PartStore::enter`]).
fn refusals_hold_at(made_at: geom_core::WorkAllowance, run: geom_core::WorkAllowance) -> bool {
    made_at == run
}

/// **What a run holds its prior to** ([`PriorRefusal::of`]): the
/// document it is of, the options an op reads and no key hashes, and the
/// expression table its values were built under. An evaluation's own
/// ([`Evaluation`]), or a drive's store's, made from the options its
/// leaves run at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PriorSeat {
    document: crate::ident::DocumentId,
    #[cfg(any(test, feature = "test-support"))]
    twist: Option<[u64; 7]>,
    symbols: bool,
    boolean_sweep: topo::SweepStrategy,
    /// The allowance its refusals were made at, where it serves any: a
    /// drive's store does, and a refusal holds only for the allowance
    /// that made it. `None` for an evaluation, which serves values alone.
    refused_at: Option<geom_core::WorkAllowance>,
    table: Option<u64>,
}

impl PriorSeat {
    /// The seat of a store that serves runs of `doc` at `opts` under the
    /// table `table`, their refusals among what it serves.
    pub(crate) fn of(doc: &Doc<ProfileProgram>, opts: &EvalOptions, table: Option<u64>) -> Self {
        Self {
            document: doc.id(),
            #[cfg(any(test, feature = "test-support"))]
            twist: RunLane::of(opts).twist,
            symbols: opts.symbols,
            boolean_sweep: opts.boolean_sweep,
            refused_at: Some(opts.allowance),
            table,
        }
    }
}

/// **What an evaluation holds for one pinned version**
/// ([`Evaluation::held_version`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HeldVersion {
    /// The version, of that pin.
    Version(crate::persist::Version),
    /// A document read for the pin whose canonical bytes do not hash to
    /// it, or that does not serialize: no version of that pin.
    OffPin,
}

impl PriorRefusal {
    /// Why a run of `doc` at `opts` reads nothing of `prior`, if it
    /// does not.
    fn of(doc: &Doc<ProfileProgram>, prior: &PriorSeat, opts: &EvalOptions) -> Option<Self> {
        if let Some(mispaired) = crate::ident::mispaired(doc.id(), prior.document) {
            return Some(Self::Document(mispaired));
        }
        // Every option, by name: one added compiles only once it is
        // said here whether a key hashes it, this door compares it, or
        // no value reads it.
        let EvalOptions {
            // The run's identity token; no value reads it.
            epoch: _,
            // The schedule; results are the serial walk's either way.
            parallel: _,
            // Compared: a boolean's log and refusals read it.
            boolean_sweep,
            // Not compared: a version cannot change, so a reused part is
            // the pinned content under any store (IDENTITY DI2).
            resolver: _,
            // Keyed: the box and the seeding are in every node's input bits.
            param_box: _,
            seeding: _,
            // Compared: a part's own run binds its variables by it.
            symbols,
            // Read after the walk.
            pin: _,
            // Compared, by bits: a construction is built in its frame.
            #[cfg(any(test, feature = "test-support"))]
                computing_twist: _,
            // The schedule, as `parallel` is.
            #[cfg(any(test, feature = "test-support"))]
                rehearsal: _,
            // Decides how far the run gets, never a value.
            member_budget: _,
            // Compared where the prior serves refusals: it decides
            // whether there is a value, never which.
            allowance,
            // Read by a refusal alone, and no value is one.
            remedies: _,
        } = opts;
        #[cfg(any(test, feature = "test-support"))]
        if prior.twist != RunLane::of(opts).twist {
            return Some(Self::Options);
        }
        if (prior.symbols, prior.boolean_sweep) != (*symbols, *boolean_sweep) {
            return Some(Self::Options);
        }
        if prior
            .refused_at
            .is_some_and(|made_at| !refusals_hold_at(made_at, *allowance))
        {
            return Some(Self::Options);
        }
        (!prior_under_this_table(prior.table)).then_some(Self::Table)
    }
}

/// **The options a run's value bits read beyond the document and the
/// tolerance**: its parameter box, its symbols and its seed, and in a
/// test build its second computing frame, by bits. What
/// [`evaluate_recorded`] holds a record to: the dual run's own, with no
/// seed.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct RunLane {
    param_box: Option<Arc<crate::analysis::ParamBox>>,
    symbols: bool,
    seeding: crate::analysis::Seeding,
    #[cfg(any(test, feature = "test-support"))]
    twist: Option<[u64; 7]>,
}

impl RunLane {
    fn of(opts: &EvalOptions) -> Self {
        Self {
            param_box: opts.param_box.clone(),
            symbols: opts.symbols,
            seeding: opts.seeding.clone(),
            #[cfg(any(test, feature = "test-support"))]
            twist: opts.computing_twist.map(|t| {
                let [a0, a1, a2] = t.axis;
                let [b0, b1, b2] = t.by;
                [a0, a1, a2, t.angle, b0, b1, b2].map(f64::to_bits)
            }),
        }
    }
}

impl EvalOptions {
    /// **The options of the build of record a dual run at `self` is
    /// bound to** ([`evaluate_recorded`]): the same run with no seed, its
    /// content pin recorded. The one spelling of that record's options,
    /// for every caller that builds one.
    #[must_use]
    pub fn of_record(&self) -> Self {
        Self {
            seeding: crate::analysis::Seeding::default(),
            pin: true,
            ..self.clone()
        }
    }
}

/// **A scalar whose evaluation is its own build of record**: one with
/// certification rights, whose finished body is [`topo::AtRestBody`]
/// ([`topo::AtRestPolicy::Finished`]), so its bodies passed tier 3
/// ([`topo::AtRestPolicy::finish`]). Every reading such an evaluation
/// reaches may lean on tier 3's premises, because the body it reads was
/// finished at this scalar. Derived from `Finished` alone, so the
/// scalar's own policy is the one list of who certifies.
pub trait OwnRecord: EvalScalar {}

impl<T> OwnRecord for T where T: EvalScalar + topo::AtRestPolicy<Finished = topo::AtRestBody<T>> {}

/// **A scalar bound to a build of record** (DUAL-DESIGN DL3): a dual,
/// whose finished body is the base scalar's over the dual body's copy
/// ([`topo::OverBase`]). It evaluates only through [`evaluate_recorded`],
/// which takes the base-scalar evaluation of record and refuses every
/// node the record refused ([`NodeErrorKind::RecordRefused`]), while the
/// sensitivity request still reads the record beside the dual run.
pub trait BoundToRecord: EvalScalar {
    /// The base scalar whose evaluation is this one's build of record.
    type Record: OwnRecord;
}

/// The scalar whose finished body is the base's beside it
/// ([`topo::OverBase`]): bounded on that `Finished`, so a scalar is bound
/// to a record exactly where its own finish is its base's, and never also
/// its own record.
impl<B, D> BoundToRecord for geom_core::Dual<B, D>
where
    geom_core::Dual<B, D>: EvalScalar
        + topo::AtRestPolicy<Finished = topo::OverBase<geom_core::Dual<B, D>, topo::AtRestBody<B>>>,
    B: OwnRecord,
{
    type Record = B;
}

/// **A dual evaluation, bound to its build of record** (DUAL-DESIGN
/// DL3): [`evaluate`]'s run at a [`BoundToRecord`] scalar, where every node
/// `record` built no value at is refused before it runs
/// ([`NodeErrorKind::RecordRefused`]), so no node evaluates on a body
/// the record's gates refused. Inside a part the same holds: each part
/// is entered bound to the record's own build of it, and an instance of
/// a part the record holds no build of is refused before its part is
/// entered.
///
/// `record` is a build of this run's input: the base-scalar evaluation
/// of the same document, at the same version (its content pin, so it
/// was run with [`EvalOptions::pin`]), at the same tolerance, over the
/// same options with no seed ([`EvalOptions::of_record`]), the
/// allowance aside where the record refused nothing, that built
/// something. A record that is not refuses every node
/// ([`NodeErrorKind::RecordMispaired`], naming the first input it read
/// otherwise).
///
/// # Errors
///
/// As [`evaluate`]: the run as far as it got, where it stopped.
pub fn evaluate_recorded<T>(
    doc: &Doc<ProfileProgram>,
    prior: Option<&dyn PriorRun<T>>,
    record: &Evaluation<T::Record>,
    cancel: &CancelToken,
    opts: &EvalOptions,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>>
where
    T: BoundToRecord,
{
    let binding = RecordBinding::of(doc, record, opts, tol);
    let left = prior.map(|prior| prior.left());
    let request = Request {
        prior: Prior::run(left.as_ref()),
        record: Some(binding.as_ref()),
        ..Request::default()
    };
    pinned(
        doc,
        opts,
        evaluate_at_descent(doc, request, cancel, opts, tol),
        tol,
    )
}

/// `ran`, its document's content pin recorded where `opts` asks for it.
fn pinned<T: topo::AtRestPolicy + Decide>(
    doc: &Doc<ProfileProgram>,
    opts: &EvalOptions,
    ran: Result<Evaluation<T>, Underway<T>>,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>> {
    ran.map(|mut ev| {
        ev.pin = opts.pin.then(|| crate::persist::content_pin(doc, tol));
        ev
    })
}

/// **A dual evaluation bound to no record**: [`evaluate_recorded`]'s run
/// with nothing refused before it runs, so every node's refusal is its own
/// build's. A test door only (`crate::test_support::evaluate_unbound`):
/// the comparison of a dual build's own gate with its record's.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn evaluate_unbound<T: BoundToRecord>(
    doc: &Doc<ProfileProgram>,
    cancel: &CancelToken,
    opts: &EvalOptions,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>> {
    evaluate_at_descent(doc, Request::default(), cancel, opts, tol)
}

/// **Whether `record` is a build of the input a dual run of `doc` at
/// `opts` reads** ([`evaluate_recorded`]'s pairing, the one spelling of
/// it): `stackup`'s driver asks before it builds a pass, so a handed
/// record is refused in its own binding's words.
pub(crate) fn record_pairing<B: topo::AtRestPolicy + Decide>(
    doc: &Doc<ProfileProgram>,
    record: &Evaluation<B>,
    opts: &EvalOptions,
    tol: Tol,
) -> Result<(), RecordMispairing> {
    RecordBinding::of(doc, record, opts, tol).map(|_| ())
}

/// **Whether the content the record read is the run's**, by content pin:
/// `theirs` is the record's pin (none where it was not pinned), `ours`
/// the run's document's. The one spelling, for a whole evaluation's
/// pairing ([`RecordBinding::of`]) and a part's ([`content_pairing`]).
fn pin_pairing(
    theirs: Option<&Result<crate::ident::ContentPin, crate::persist::PersistError>>,
    ours: Result<crate::ident::ContentPin, crate::persist::PersistError>,
) -> Result<(), RecordMispairing> {
    match (theirs, ours) {
        (Some(Ok(theirs)), Ok(ours)) if *theirs == ours => Ok(()),
        (Some(Ok(_)), Ok(_)) => Err(RecordMispairing::Revision),
        _ => Err(RecordMispairing::Unpinned),
    }
}

/// **Whether two runs of a part read one content**: `theirs` the
/// document the record's build read, `ours` the document this run
/// resolved under the same key ([`pin_pairing`]). One document is one
/// content without a canonicalization.
pub(crate) fn content_pairing(
    theirs: &Arc<Doc<ProfileProgram>>,
    ours: &Arc<Doc<ProfileProgram>>,
    tol: Tol,
) -> Result<(), RecordMispairing> {
    if Arc::ptr_eq(theirs, ours) {
        return Ok(());
    }
    pin_pairing(
        Some(&crate::persist::content_pin(theirs, tol)),
        crate::persist::content_pin(ours, tol),
    )
}

/// **What a dual evaluation reads of its build of record**: the nodes
/// it built no value at, and its build of each part, which the run's
/// part store binds each part's own run to.
pub(crate) struct RecordBinding {
    refused: std::collections::BTreeSet<RecipeNodeId>,
    parts: Arc<parts::PartRecords>,
}

impl RecordBinding {
    /// `record`, bound for a dual run of `doc` at `opts`, or the first
    /// input it read otherwise ([`RecordMispairing`]).
    fn of<B: topo::AtRestPolicy + Decide>(
        doc: &Doc<ProfileProgram>,
        record: &Evaluation<B>,
        opts: &EvalOptions,
        tol: Tol,
    ) -> Result<Self, RecordMispairing> {
        if let Some(m) = crate::ident::mispaired(doc.id(), record.document) {
            return Err(RecordMispairing::Document {
                expected: m.expected,
                found: m.found,
            });
        }
        if record.whole_refusal {
            return Err(RecordMispairing::NotABuild);
        }
        pin_pairing(record.pin.as_ref(), crate::persist::content_pin(doc, tol))?;
        let ours = tolerance_of(tol);
        if (record.tolerance.eps.to_bits(), record.tolerance.k.to_bits())
            != (ours.eps.to_bits(), ours.k.to_bits())
        {
            return Err(RecordMispairing::Tolerance);
        }
        if record.lane
            != RunLane::of(&EvalOptions {
                seeding: crate::analysis::Seeding::default(),
                ..opts.clone()
            })
        {
            return Err(RecordMispairing::Options);
        }
        let instantiates = doc
            .ids()
            .into_iter()
            .any(|id| parts::instantiated(doc, id).is_some());
        if instantiates && record.resolver.is_some() != opts.resolver.is_some() {
            return Err(RecordMispairing::Resolver);
        }
        let parts = Arc::new(record.parts.records());
        // What the record refused, here or in a part, this run refuses
        // before asking.
        let refused_any = record
            .nodes
            .values()
            .any(|r| matches!(**r, NodeResult::Failed(_)))
            || parts::refused_any(&parts);
        if refused_any && !refusals_hold_at(record.allowance, opts.allowance) {
            return Err(RecordMispairing::Options);
        }
        let failed = record
            .nodes
            .iter()
            .filter(|(_, r)| matches!(***r, NodeResult::Failed(_)))
            .map(|(&id, _)| id);
        let refused = failed
            .chain(Self::partless(doc, &parts, tol.eps().to_bits()))
            .collect();
        Ok(Self { refused, parts })
    }

    /// `doc`'s run inside a part, bound to `tree`, the build of record's
    /// run of the same part ([`parts::Refusals`]), or why `tree` is not a
    /// build of it. The row's key says one pin and one ε; the pairing
    /// also reads the content, since the record's resolver and the run's
    /// each answered the pin, and a resolver that answered it with other
    /// content handed the two runs different documents
    /// ([`RecordMispairing::Revision`]).
    pub(crate) fn of_part(
        doc: &Arc<Doc<ProfileProgram>>,
        tree: &parts::Refusals,
        tol: Tol,
    ) -> Result<Self, RecordMispairing> {
        content_pairing(&tree.doc, doc, tol)?;
        let refused = tree
            .nodes
            .iter()
            .copied()
            .chain(Self::partless(doc, &tree.parts, tol.eps().to_bits()))
            .collect();
        Ok(Self {
            refused,
            parts: Arc::clone(&tree.parts),
        })
    }

    /// The instances of `doc` whose part the record holds no build of:
    /// refused before the part is entered.
    fn partless<'a>(
        doc: &'a Doc<ProfileProgram>,
        parts: &'a parts::PartRecords,
        eps_bits: u64,
    ) -> impl Iterator<Item = RecipeNodeId> + 'a {
        doc.ids().into_iter().filter(move |&id| {
            parts::instantiated(doc, id)
                .is_some_and(|part| !matches!(parts.get(&(part, eps_bits)), Some(Ok(_))))
        })
    }

    /// The step of a node the record built no value at.
    fn refusal<T: topo::AtRestPolicy + Decide>(&self, id: RecipeNodeId) -> Option<NodeStep<T>> {
        self.refused.contains(&id).then(|| NodeStep {
            result: NodeResult::Failed(NodeError {
                node: id,
                kind: NodeErrorKind::RecordRefused,
                escalations: Arc::default(),
                verdicts: Arc::default(),
                marks: Arc::default(),
                sym: Arc::default(),
                keys: None,
            }),
            reused: false,
            written: None,
        })
    }
}

/// **A memo** (spec D4): none, an earlier result `R` held for the run
/// or for one node of it, or a drive's node results
/// ([`store::NodeStore`]) at the leaf's box. One door
/// ([`PriorRefusal::of`]) and one lookup, at a node's keys
/// (`eval_node_in`), for each. A run is handed a [`Prior`], and each of
/// its nodes a [`NodePrior`].
pub(crate) enum Memo<'a, T: topo::AtRestPolicy + Decide, R> {
    None,
    /// An earlier result: an evaluation for a run, its value for a node,
    /// served where its keys are this run's. A node of a run that stopped
    /// short may have two ([`Left::remembered`]), the newer first.
    Held(&'a R, Option<&'a R>),
    /// A drive's store, at this leaf's box.
    Store(&'a store::NodeStore<T>, &'a crate::analysis::ParamBox),
    /// The document's kept results, and what wakes the step that asks
    /// ([`resident`]).
    Kept(&'a resident::KeptRun<T>, &'a Arc<dyn kept::Wake>),
}

impl<T: topo::AtRestPolicy + Decide, R> Clone for Memo<'_, T, R> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: topo::AtRestPolicy + Decide, R> Copy for Memo<'_, T, R> {}

/// The memo a run is handed.
pub(crate) type Prior<'a, T> = Memo<'a, T, Left<'a, T>>;

/// The memo one node of a run is handed.
pub(crate) type NodePrior<'a, T> = Memo<'a, T, NodeValue<T>>;

/// The memo a family is handed: an earlier evaluation's members, each
/// served at its own keys, or the drive's store, where each member is an
/// entry of its own.
pub(crate) type FamilyPrior<'a, T> = Memo<'a, T, Arc<FamilyResult<T>>>;

impl<'a, T: topo::AtRestPolicy + Decide, R> Memo<'a, T, R> {
    /// The memo of whichever of the two is held.
    fn either(newer: Option<&'a R>, older: Option<&'a R>) -> Self {
        newer
            .or(older)
            .map_or(Self::None, |first| Self::Held(first, newer.and(older)))
    }

    /// The held results, the newer first.
    fn each(self) -> impl Iterator<Item = &'a R> {
        match self {
            Self::Held(newer, older) => Some(newer).into_iter().chain(older),
            Self::None | Self::Store(..) | Self::Kept(..) => None.into_iter().chain(None),
        }
    }
}

impl<'a, T: topo::AtRestPolicy + Decide> Prior<'a, T> {
    fn run(prior: Option<&'a Left<'a, T>>) -> Self {
        prior.map_or(Self::None, |prior| Self::Held(prior, None))
    }

    fn seat(&self) -> Option<PriorSeat> {
        match self {
            // The kept results are asked as the run begins over them.
            Self::None | Self::Kept(..) => None,
            Self::Held(prior, _) => Some(prior.seat),
            Self::Store(store, _) => Some(*store.seat()),
        }
    }

    /// The part rows the prior carried (`parts::PartStore`): an
    /// evaluation's; a store carries none, and a part's run is entered
    /// in each replay.
    fn parts(&self) -> Option<&'a parts::Carried<T>> {
        match self {
            Self::Held(prior, _) => Some(prior.parts()),
            Self::Kept(over, _) => Some(over.charges()),
            Self::None | Self::Store(..) => None,
        }
    }
}

/// **A leaf of a drive over `box_`, served from the drive's store**
/// (`store`): a node whose keys an earlier leaf holds is that leaf's
/// result, and one it computes is published there. `opts`' own box is
/// replaced by `box_`, so the store is read at the box the run binds.
pub(crate) fn evaluate_served<T: OwnRecord>(
    doc: &Doc<ProfileProgram>,
    store: &store::NodeStore<T>,
    box_: &Arc<crate::analysis::ParamBox>,
    cancel: &CancelToken,
    opts: &EvalOptions,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>> {
    let opts = EvalOptions {
        param_box: Some(Arc::clone(box_)),
        ..opts.clone()
    };
    let request = Request {
        prior: Prior::Store(store, box_),
        ..Request::default()
    };
    evaluate_at_descent(doc, request, cancel, &opts, tol)
}

/// Evaluates the document (spec D2–D6). Every failure is a per-node typed
/// result, never a top-level error or a panic, so the evaluation holds a
/// result for every node of the document.
///
/// `prior` is the memo (spec D4): nodes whose content key matches the
/// prior evaluation reuse the prior value without re-running the op;
/// only the downstream cone of changed keys re-evaluates. A prior of
/// ANOTHER document is not a memo for this one (DI3): it is refused
/// whole, recorded on [`Evaluation::prior_refused`], and the run
/// recomputes every node.
///
/// **No node waits for one it does not read.** Under
/// [`EvalOptions::parallel`] a node starts once everything it reads has
/// its result ([`crew`]), and no result, record or refusal depends on
/// what finished first: each is the serial walk's.
///
/// `cancel` is asked before each node starts and before each member of a
/// family ([`members::eval_family`]) — spec D5's cooperative yield
/// points; what runs finishes, but for a family, which holds no result
/// where it was canceled part-way.
///
/// A scalar that is not its own build of record, a dual, evaluates
/// through [`evaluate_recorded`] instead (DUAL-DESIGN DL3): `T` is
/// bounded on [`OwnRecord`], so no dual evaluation is record-free.
///
/// # Errors
///
/// The run as far as it got, where it stopped before its last node: it
/// was canceled, or its member budget ran out ([`Underway::halted`]).
/// Handed on as a prior, it serves what it finished and what the runs
/// before it left, each at its own keys.
pub fn evaluate<T>(
    doc: &Doc<ProfileProgram>,
    prior: Option<&dyn PriorRun<T>>,
    cancel: &CancelToken,
    opts: &EvalOptions,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>>
where
    T: OwnRecord,
{
    evaluate_whole(doc, prior, cancel, opts, None, tol)
}

/// **[`evaluate`], seen while it goes on**: `watch` holds the run from its
/// first step to its last, one run at a time, and is looked at from any
/// thread.
///
/// A run shown as stopped may still have nodes running, and is then shown
/// again: the last word is what this returns.
///
/// A run refused before any node ([`Evaluation::refused_whole`]) shows
/// nothing.
///
/// # Errors
///
/// As [`evaluate`].
pub fn evaluate_seen<T>(
    doc: &Doc<ProfileProgram>,
    prior: Option<&dyn PriorRun<T>>,
    cancel: &CancelToken,
    opts: &EvalOptions,
    watch: &RunWatch<'_, T>,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>>
where
    T: OwnRecord,
{
    evaluate_whole(doc, prior, cancel, opts, Some(watch), tol)
}

/// **[`evaluate_seen`] over a document's kept results** ([`KeptResults`]),
/// which the run is served from and adds to: `of` says whether the document
/// is a state to go back to.
///
/// **An operation belongs to what it reads, and not to the run that began
/// it.** A run may begin while an earlier one of the document still goes. It
/// takes what that one made; it waits for what that one is making, and
/// starts none of it again; and of each node at most two versions run at
/// once for the document's runs, the newest beside one that it replaced
/// (trials are not counted, [`RunOf::Trial`]). So a caller cancels the
/// run it no longer wants and begins the next at once, on another thread:
/// the operations that the first had running finish, and what they make is
/// kept.
///
/// # Errors
///
/// As [`evaluate`].
#[allow(clippy::too_many_arguments)] // `evaluate_seen`'s, and what its document is
pub fn evaluate_kept<T>(
    doc: &Doc<ProfileProgram>,
    (kept, of): (&KeptResults<T>, RunOf),
    cancel: &CancelToken,
    opts: &EvalOptions,
    watch: &RunWatch<'_, T>,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>>
where
    T: OwnRecord,
{
    counters::evaluation();
    let (over, unkept) = if geom_core::sym::decisions_are_thread_portable() {
        match kept.run(doc, opts, of) {
            Ok(over) => (Some(over), None),
            Err(refused) => (None, Some(refused)),
        }
    } else {
        (None, None)
    };
    // Each step is handed a wake of its own.
    let nobody: Arc<dyn kept::Wake> = Arc::new(kept::Nobody);
    let request = Request {
        prior: over
            .as_ref()
            .map_or(Prior::None, |over| Prior::Kept(over, &nobody)),
        watch: Some(watch),
        unkept,
        ..Request::default()
    };
    let ran = pinned(
        doc,
        opts,
        evaluate_at_descent(doc, request, cancel, opts, tol),
        tol,
    );
    // One that its budget halted stands as it is until the next edit; one
    // that was canceled made way for another.
    let ended = match &ran {
        Ok(_) => true,
        Err(run) => matches!(run.halted(), Some(Halted::Exhausted { .. })),
    };
    if let (true, Some(over)) = (ended, over) {
        over.finish();
    }
    ran
}

fn evaluate_whole<T>(
    doc: &Doc<ProfileProgram>,
    prior: Option<&dyn PriorRun<T>>,
    cancel: &CancelToken,
    opts: &EvalOptions,
    watch: Option<&RunWatch<'_, T>>,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>>
where
    T: OwnRecord,
{
    counters::evaluation();
    let _watching = watch.map(RunWatch::watching);
    let left = prior.map(|prior| prior.left());
    let request = Request {
        prior: Prior::run(left.as_ref()),
        watch,
        ..Request::default()
    };
    pinned(
        doc,
        opts,
        evaluate_at_descent(doc, request, cancel, opts, tol),
        tol,
    )
}

/// **What some nodes of a document read, evaluated, and nothing else of
/// it** ([`evaluate_reads`]): each of those nodes and every operation it
/// reads, directly or through others, holds the result [`evaluate`]
/// gives it.
///
/// A type of its own because it is no [`Evaluation`] of the document,
/// which holds a result for every node.
#[derive(Debug)]
pub struct ReadEvaluation<T: topo::AtRestPolicy + Decide>(
    /// Its nodes those asked for and what they read; its order the
    /// document's.
    Evaluation<T>,
    /// What the runs before it left that it was not asked for
    /// ([`Self::remembering`]).
    Option<Arc<underway::Unreached<T>>>,
);

impl<T: topo::AtRestPolicy + Decide> ReadEvaluation<T> {
    /// **This run, which as a memo holds what `before` does beside its
    /// own**: the next run may ask for nodes this one was not asked for
    /// and an earlier one was. No reader sees them.
    pub(crate) fn remembering(mut self, before: &dyn PriorRun<T>) -> Self {
        self.1 = (before.left())
            .unreached_by(&self.0.nodes, &self.0.parts)
            .map(Arc::new);
        self
    }

    /// [`Evaluation::stand`].
    ///
    /// # Errors
    ///
    /// The node's [`NodeStanding`], [`NodeStanding::NotAsked`] among them.
    pub fn stand(&self, id: RecipeNodeId) -> Result<Stand<'_, T>, NodeStanding> {
        self.0.stand(id)
    }

    /// **What stands for each node the run evaluated**, by id
    /// ([`Evaluation::stands`]): those asked for and what they read.
    pub fn stands(
        &self,
    ) -> impl Iterator<Item = (RecipeNodeId, Result<Stand<'_, T>, NodeStanding>)> + '_ {
        self.0.stands()
    }

    /// **This, for a door that takes an evaluation**: it reads the nodes
    /// asked for, and what those read, and no others.
    ///
    /// The evaluation answers for those alone: a door that reads another
    /// node of the document refuses it as [`NodeStanding::NotAsked`].
    #[must_use]
    pub fn into_evaluation(self) -> Evaluation<T> {
        self.0
    }

    /// The run of the nodes asked for, for the name tables a speaker
    /// reads: no door may take it for a whole document's.
    pub(crate) fn evaluated(&self) -> &Evaluation<T> {
        &self.0
    }

    /// [`Evaluation::node_error`].
    pub fn node_error(&self, id: RecipeNodeId) -> Option<&NodeError> {
        self.0.node_error(id)
    }

    /// [`Evaluation::prior_refused`].
    pub fn prior_refused(&self) -> Option<PriorRefusal> {
        self.0.prior_refused
    }

    /// **The check every read below makes**, for a reader in this crate
    /// that asked for every node it reads: this holds a result for each node asked for,
    /// so one it holds none for was left out of the ask, and answering its
    /// absence would pass a reader's mistake off as the document's.
    ///
    /// # Panics
    ///
    /// When nothing asked for `id`, a node of the document.
    fn asked(&self, id: RecipeNodeId) {
        assert!(
            self.0.nodes.contains_key(&id) || !self.0.order.contains(&id),
            "a node is read that nothing asked this run for: {id:?}"
        );
    }

    /// [`Self::asked`], of the node whose output `var` reads.
    fn asked_of(&self, var: crate::VarId) {
        if let Some((at, _)) = self.0.read_port(var) {
            self.asked(at);
        }
    }

    /// [`Stand::coincidences`], of a node asked for
    /// ([`Self::asked`]); `None` where it did not evaluate.
    pub(crate) fn coincidences(
        &self,
        id: RecipeNodeId,
    ) -> Option<&Arc<[crate::coincide::NamedCoincidence]>> {
        self.asked(id);
        self.0.stand(id).ok().map(Stand::coincidences)
    }

    /// [`Evaluation::read_port`]: the recipe's, for a node not asked for
    /// too.
    pub(crate) fn read_port(&self, var: crate::VarId) -> Option<(RecipeNodeId, u8)> {
        self.0.read_port(var)
    }

    /// [`Evaluation::table`], of a node asked for ([`Self::asked`]).
    pub(crate) fn table(&self, var: crate::VarId) -> Option<&NameTable> {
        self.asked_of(var);
        self.0.table(var)
    }

    /// [`Evaluation::read_body`], of a node asked for ([`Self::asked`]).
    pub(crate) fn read_body(
        &self,
        var: crate::VarId,
        index: u32,
    ) -> Result<Result<&Framed<T>, crate::InterrogateError>, NodeStanding> {
        self.asked_of(var);
        self.0.read_body(var, index)
    }

    /// **The pose variable `pose` in the coordinates of `body`**, bound
    /// as a reader binds it ([`wire::pose::eval_posed`]) under `env`.
    /// `None` where it refuses, or the two frames' relative motion does.
    pub(crate) fn pose_beside(
        &self,
        (doc, env): (&crate::ProfileDoc, &crate::expr::VarEnv<T>),
        pose: crate::VarId,
        body: &Framed<T>,
        tol: Tol,
    ) -> Option<PoseValue<T>>
    where
        T: EvalScalar + crate::mate::SolveScalar,
    {
        for node in doc.port_reaches(pose) {
            self.asked(node);
        }
        let view = wire::View::of_evaluation(&self.0);
        let read = crate::pose::RoleRead::plain(pose);
        let slot = crate::OperandSlot::Tool;
        let band = geom_core::Band::linear(tol).ok()?;
        wire::pose::eval_posed(doc, &view, slot, read, env, tol)
            .and_then(|posed| posed.read_into(body.frame(), band))
            .ok()
    }

    /// [`traced_faces_of`], of a profile asked for ([`Self::asked`]): the
    /// bodies its faces are on are the profile's own reads, so asking for
    /// it asked for them.
    pub(crate) fn traced_faces_of(
        &self,
        doc: &crate::ProfileDoc,
        profile: RecipeNodeId,
        tol: Tol,
    ) -> Option<Result<Vec<crate::trace::TracedFace<T>>, NodeErrorKind>>
    where
        T: EvalScalar + crate::mate::SolveScalar,
    {
        self.asked(profile);
        traced_faces_of(doc, &self.0, profile, tol)
    }
}

/// **[`evaluate`], of `readers` and what they read alone**: a node runs
/// where it is a reader or a reader reads it, directly or through others
/// ([`Doc::upstream`]). The `f64` rebuild a clearance is verified on is
/// held to the same nodes.
///
/// `prior` is the memo, as [`evaluate`]'s: an earlier run of this
/// document, whichever readers it was asked for. The rebuild's memo is
/// the rebuild `prior` built. [`EvalOptions::pin`] records nothing here:
/// this is no build of record.
///
/// # Errors
///
/// As [`evaluate`], of the nodes asked for and what they read: a member
/// budget is charged for those alone.
pub fn evaluate_reads<T>(
    doc: &Doc<ProfileProgram>,
    readers: &[RecipeNodeId],
    prior: Option<&dyn PriorRun<T>>,
    cancel: &CancelToken,
    opts: &EvalOptions,
    tol: Tol,
) -> Result<ReadEvaluation<T>, Underway<T>>
where
    T: OwnRecord,
{
    counters::evaluation();
    let scope = crate::doc::with_ancestors(doc, readers);
    let left = prior.map(|prior| prior.left());
    let request = Request {
        scope: Some(&scope),
        prior: Prior::run(left.as_ref()),
        ..Request::default()
    };
    evaluate_at_descent(doc, request, cancel, opts, tol).map(|ev| ReadEvaluation(ev, None))
}

/// **Whether an `f64` lane over the nominal takes the first pass's
/// form** ([`ProfileLane`]). Every evaluation does; the second pass is
/// run there only for a row that holds the skip against it
/// ([`evaluate_running_pass_two`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PassTwo {
    /// The `f64` lane over the nominal takes the first pass's form.
    SkippedAtF64,
    /// Every lane runs the second pass.
    #[cfg(any(test, feature = "test-support"))]
    Run,
}

/// An instantiated document's own evaluation (ASM-2A D-3), one level
/// deeper than its instantiator's. `reached` holds the parts the
/// document instantiates, already evaluated by the descent (see
/// [`parts`] on why it runs bottom-up). No prior: a referenced document
/// is resolved fresh, and the memo that keeps THAT from costing
/// anything is the top's part rows, carried from its prior.
///
/// `record` binds the run to the build of record's run of the same
/// document, where the descent is a dual's, or refuses every node where
/// that run was not a build of this one ([`RecordBinding::of_part`]).
pub(crate) fn evaluate_nested<T>(
    doc: &Doc<ProfileProgram>,
    cancel: &CancelToken,
    opts: &EvalOptions,
    reached: parts::Reached<T>,
    record: Option<Result<&RecordBinding, &RecordMispairing>>,
    pin: &crate::ident::ContentPin,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>>
where
    T: EvalScalar,
{
    let request = Request {
        reached: Some((reached, pin)),
        record,
        ..Request::default()
    };
    evaluate_at_descent(doc, request, cancel, opts, tol)
}

/// **What a run is asked for beyond its document and options**: by
/// default every node, over no memo and bound to no record, its parts
/// its own to enter.
struct Request<'a, T: topo::AtRestPolicy + Decide> {
    /// The nodes to run, holding every node its own read; `None` for the
    /// document's.
    scope: Option<&'a BTreeSet<RecipeNodeId>>,
    prior: Prior<'a, T>,
    /// The parts of a document that is itself a part, entered by the
    /// descent, and the pin it was reached by.
    reached: Option<(parts::Reached<T>, &'a crate::ident::ContentPin)>,
    record: Option<Result<&'a RecordBinding, &'a RecordMispairing>>,
    pass_two: PassTwo,
    watch: Option<&'a RunWatch<'a, T>>,
    /// Why the run is over none of the kept results it was handed.
    unkept: Option<PriorRefusal>,
}

impl<T: topo::AtRestPolicy + Decide> Default for Request<'_, T> {
    fn default() -> Self {
        Self {
            scope: None,
            prior: Prior::None,
            reached: None,
            record: None,
            pass_two: PassTwo::SkippedAtF64,
            watch: None,
            unkept: None,
        }
    }
}

/// Whether `doc` was recorded at the process's ε — the D4 door below.
/// A document that was not refuses every node before any of them runs,
/// so its evaluation reaches none of its parts.
pub(crate) fn recorded_at_process_eps<P>(doc: &Doc<P>, tol: Tol) -> bool {
    doc.epsilon().to_bits() == tol.eps().to_bits()
}

/// One step of a run, in the serial order ([`crew`]).
#[derive(Clone, Copy)]
enum Step {
    /// A distinct part, entered: ahead of every node.
    Part(crate::DocRef),
    Node(RecipeNodeId),
}

/// What a step hands back.
struct Done<T: topo::AtRestPolicy + Decide> {
    out: Settles<T>,
    /// What it recorded and counted, where the run may take its steps out
    /// of the serial order; written on the run in that order at its end.
    aside: Option<(geom_core::k_stats::Detached, counters::EvalCounters)>,
}

enum Settles<T: topo::AtRestPolicy + Decide> {
    /// A look at a part that nobody holds.
    PartWorks,
    Part(parts::EnteredPart<T>),
    Node(Result<NodeStep<T>, Unsettled>),
    /// A part that another run is building.
    PartWaits(kept::Working),
}

/// **The run as its steps go by**: where it is kept while they do, and the
/// places its nodes read one another's results in.
struct Walk<'a, T: topo::AtRestPolicy + Decide> {
    run: &'a RunWatch<'a, T>,
    steps: &'a [Step],
    /// Those that may work: any other is taken where it is held, and is
    /// otherwise past what the run admitted.
    admitted: BTreeSet<usize>,
    /// The nodes that instantiate each part.
    instances: &'a BTreeMap<crate::DocRef, Vec<RecipeNodeId>>,
    slots: &'a results::Slots<T>,
    reached: &'a parts::Reached<T>,
    asides: BTreeMap<usize, (geom_core::k_stats::Detached, counters::EvalCounters)>,
    /// The nodes that only place one body, or one part, that they read, in a
    /// run whose results are kept.
    places: BTreeSet<RecipeNodeId>,
    cancel: &'a CancelToken,
    tol: Tol,
}

impl<T: topo::AtRestPolicy + Decide> crew::Account for Walk<'_, T> {
    type Done = Done<T>;

    fn started(&mut self, step: usize) {
        self.run.steps(|run| match self.steps[step] {
            Step::Part(part) => run.runs(self.instances[&part].iter().copied()),
            Step::Node(id) => run.runs([id]),
        });
    }

    fn ran(&mut self, step: usize, done: Done<T>) -> crew::After {
        let works = if self.admitted.contains(&step) {
            crew::After::Works
        } else {
            crew::After::Dropped
        };
        let after = match (self.steps[step], done.out) {
            (Step::Part(part), Settles::Part(entered)) => {
                let carried = match &entered.row {
                    Ok(Ok(row)) if entered.carried => {
                        Some(((part, self.tol.eps().to_bits()), row.clone()))
                    }
                    _ => None,
                };
                self.run.steps(|run| {
                    run.entered(&self.instances[&part], step, entered.built, carried);
                });
                match entered.row {
                    Ok(row) => {
                        self.reached.fill(part, self.tol, row);
                        crew::After::Settled
                    }
                    Err(Canceled) => crew::After::Stopped,
                }
            }
            (Step::Part(_), Settles::PartWorks)
            | (Step::Node(_), Settles::Node(Err(Unsettled::Works))) => works,
            (Step::Part(part), Settles::PartWaits(on)) => {
                self.run.steps(|run| run.waits(&self.instances[&part], on));
                crew::After::Aside
            }
            (Step::Node(id), Settles::Node(Ok(node))) => {
                let result = Arc::new(node.result);
                self.slots.settle(id, Arc::clone(&result));
                (self.run).steps(|run| run.settles(id, result, node.reused, node.written));
                crew::After::Settled
            }
            (Step::Node(id), Settles::Node(Err(Unsettled::Waits(on)))) => {
                self.run.steps(|run| run.waits(&[id], on));
                crew::After::Aside
            }
            (Step::Node(id), Settles::Node(Err(Unsettled::Canceled))) => {
                self.run.steps(|run| run.abandons(id));
                crew::After::Stopped
            }
            (Step::Part(_), Settles::Node(_))
            | (Step::Node(_), Settles::Part(_) | Settles::PartWaits(_) | Settles::PartWorks) => {
                unreachable!("a step hands back what it is")
            }
        };
        // What a step recorded before it stood aside, it records again when
        // it runs, and a look that settled nothing recorded nothing.
        if matches!(after, crew::After::Settled | crew::After::Stopped) {
            self.asides.extend(done.aside.map(|aside| (step, aside)));
        }
        after
    }

    fn stopped(&mut self) {
        self.run.steps(|run| run.halts(Halted::Canceled));
    }

    /// The copy of a body that a run given up has: it
    /// costs next to nothing beside that body, and is what a window draws of
    /// it. A family of copies may cost any amount, and does not.
    fn follows(&self, step: usize) -> bool {
        match self.steps[step] {
            Step::Node(id) => self.cancel.is_given_up() && self.places.contains(&id),
            Step::Part(_) => false,
        }
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: each step runs under a frame of its own, spliced onto the run in the serial order; the nominal and midpoint f64 evaluations built beside a leaf are dropped (their log is the witness's, not the leaf's)"
)]
fn evaluate_at_descent<T>(
    doc: &Doc<ProfileProgram>,
    request: Request<'_, T>,
    cancel: &CancelToken,
    opts: &EvalOptions,
    tol: Tol,
) -> Result<Evaluation<T>, Underway<T>>
where
    T: EvalScalar,
{
    let Request {
        scope,
        prior,
        reached,
        record,
        pass_two,
        watch,
        unkept,
    } = request;
    // The memo's own door: a prior is a prior OF a document (DI3), and
    // node ids are minted per document, so an evaluation of another
    // document can collide on them and be mined for hits that are
    // about other geometry; and it is a prior UNDER the options an op
    // reads and no key hashes ([`PriorRefusal::Options`]). Refused
    // HERE, once, before the schedule is even built, which is what
    // makes the per-node lookup below ([`Left::remembered`]) and
    // the part rows carried from the prior
    // (`parts::PartStore::enter`) reads of a run this one could have
    // been, rather than a check repeated per node.
    let (prior, prior_refused) = match prior
        .seat()
        .and_then(|seat| PriorRefusal::of(doc, &seat, opts))
    {
        Some(refused) => (Prior::None, Some(refused)),
        None => (prior, unkept),
    };
    // The scope this document's nodes mint inside: the caller's, and
    // for an instantiated document its pin under that, because two
    // documents' node ids are minted apart and can coincide.
    let mints = geom_core::sym::MintScope::current();
    let mints = reached
        .as_ref()
        .map_or(mints, |(_, pin)| mints.child(&pin.words()));
    let sched = schedule::schedule(doc);
    // D4 door (M4 PR 6): the recorded ε must BE the committed process
    // ε — otherwise every predicate below would silently decide at
    // the wrong tolerance. Refuse loudly, per node, staying total.
    if !recorded_at_process_eps(doc, tol) {
        return Ok(refuse_tolerance_conflict(
            doc,
            sched,
            opts,
            prior_refused,
            tol,
        ));
    }
    // The lane environment, built ONCE and shared by every reader
    // below (slot evaluation, the lift's second pass, the two profile
    // ladders): one environment per evaluation is what makes "this run
    // evaluated over that box" a fact about the run rather than about
    // each call site.
    let env = match (opts.param_box.as_deref(), opts.symbols) {
        (None, false) => Ok(doc.var_env::<T>()),
        (None, true) => {
            crate::analysis::var_env_symbolic_pinned::<T, _>(doc, reached.as_ref().map(|r| r.1))
        }
        (Some(b), false) => crate::analysis::var_env_over::<T, _>(doc, b),
        (Some(_), true) => Err(crate::analysis::ParamBoxError::SymbolsOverABox),
    };
    let env = match env {
        Ok(env) => env,
        Err(source) => {
            return Ok(refuse_param_box(
                doc,
                sched,
                opts,
                prior_refused,
                source,
                tol,
            ));
        }
    };
    // The E4 seeding rides the SAME environment (a seed is a separate
    // act on the environment the box door built, never a property of the
    // box — `AxisScalar`'s dual impl states the boundary): each seeded
    // parameter's binding gains a unit tangent in its slot, checked
    // here, before any node runs; an empty seeding leaves it as built.
    let env = match crate::analysis::seed_env(doc, env, &opts.seeding) {
        Ok(env) => env,
        Err(source) => {
            return Ok(refuse_seed(doc, sched, opts, prior_refused, source, tol));
        }
    };
    // The build of record's pairing, once the run's own up-front doors
    // have passed: a dual bound to a record that is not a build of this
    // run's input is bound to nothing of it.
    let record = match record {
        None => None,
        Some(Ok(binding)) => Some(binding),
        Some(Err(mispairing)) => {
            return Ok(refuse_every_node(
                doc,
                sched,
                opts,
                prior_refused,
                tol,
                || NodeErrorKind::RecordMispaired(mispairing.clone()),
            ));
        }
    };
    // The NOMINAL environment, built beside the lane one and carried
    // with it as `wire::LaneEnv::nominal` — what it is and who reads
    // it is stated there; why the key owes it, at `tag::slot`.
    let nominal_env = T::nominal_env(&env, doc.var_env::<f64>());
    // A profile reading a face's trace resolves its first pass off the
    // nominal document's bodies (`wire::trace`), as every program
    // expression resolves off the nominal environment: a lane that is
    // not the nominal `f64` one reads them from an evaluation of it,
    // built once here, its decisions its own and not this run's. A
    // certifying lane over no box whose document asserts a clearance
    // reads it too: it is the rebuild that verifies the sweep's pairs.
    // It is a run of its own under the same member budget: at the top a
    // second pot, so such a document at a lane other than the nominal
    // one lists up to twice the budget; inside a part, under exactly
    // what the part's build was charged, which its own admission (the
    // same charge) fits. Its admission is this
    // run's (families are listed over the nominal environment either
    // way), so it runs out at the node this run runs out at.
    let asserts_clearance = T::clearance_lane().is_some() && doc_asserts_a_clearance(doc);
    // Its memo is the rebuild the prior built.
    let rebuilt = match prior {
        Prior::Held(prior, _) => prior.rebuild.map(|rebuilt| match rebuilt {
            Ok(whole) => underway::left(whole),
            Err(stopped) => underway::left(stopped),
        }),
        Prior::None | Prior::Store(..) | Prior::Kept(..) => None,
    };
    let nominal_ev = ((doc_reads_a_trace(doc) || (asserts_clearance && opts.param_box.is_none()))
        && T::nominal_results(&results::Results::of(&BTreeMap::new()), &env, &nominal_env)
            .is_none())
    .then(|| {
        let nominal_opts = EvalOptions {
            param_box: None,
            seeding: crate::analysis::Seeding::default(),
            symbols: false,
            pin: false,
            #[cfg(any(test, feature = "test-support"))]
            rehearsal: None,
            // Read for its values beside this run's, which is the one shown.
            remedies: false,
            ..opts.clone()
        };
        let request = Request {
            scope,
            prior: Prior::run(rebuilt.as_ref()),
            ..Request::default()
        };
        geom_core::k_stats::sealed(|| {
            evaluate_at_descent::<f64>(doc, request, cancel, &nominal_opts, tol)
        })
        .dropped_under("F83")
    })
    .map(Arc::new);
    // Over a box, a clearance's pairs are verified at the box's
    // midpoint, which is a point of the box where the nominal need not
    // be: an `f64` evaluation there, built once.
    let midpoint_ev = opts
        .param_box
        .as_ref()
        .filter(|_| asserts_clearance)
        .map(|leaf| {
            let midpoint_opts = EvalOptions {
                param_box: Some(Arc::new(crate::clearance::midpoint_of(leaf))),
                seeding: crate::analysis::Seeding::default(),
                symbols: false,
                pin: false,
                #[cfg(any(test, feature = "test-support"))]
                rehearsal: None,
                remedies: false,
                ..opts.clone()
            };
            let request = Request {
                scope,
                ..Request::default()
            };
            let ev = geom_core::k_stats::sealed(|| {
                evaluate_at_descent::<f64>(doc, request, cancel, &midpoint_opts, tol)
            })
            .dropped_under("F83");
            (ev, crate::clearance::witness_point(leaf))
        });
    let witness = match (&midpoint_ev, &nominal_ev) {
        _ if !asserts_clearance => None,
        (Some((ev, param)), _) => Some(wire::Witnessing {
            results: results::Results::of(settled_of(ev)),
            param: param.clone(),
        }),
        (None, Some(ev)) => Some(wire::Witnessing {
            results: results::Results::of(settled_of(ev)),
            param: crate::clearance::ParamWitness::nominal(),
        }),
        (None, None) => None,
    };
    // Which indices each node reaches, read once off the recipe: a node
    // reaching any is evaluated once per member of them ([`members`]).
    let chains = chains_of(doc, &sched.order);
    // The whole document is scheduled and its indices read, and then only
    // what `scope` holds runs: a node's place and its members are the
    // document's, whichever of it is asked for.
    let order: Vec<RecipeNodeId> = sched
        .order
        .iter()
        .chain(&sched.unschedulable)
        .copied()
        .collect();
    let sched = match scope {
        Some(scope) => sched.within(scope),
        None => sched,
    };
    // **Admission**, before anything is built: every node charged, in
    // `sched.order`, its listing steps: a family its own, listed over the
    // NOMINAL environment whatever the lane (so the charge is the
    // document's; a lane whose own count disagrees refuses that family
    // when it evaluates, which no budget decides), and an instance the
    // charge of building its part, wherever the build builds one
    // ([`parts::PartStore::admit`]). Only then is any part built, and
    // only those the admission admitted. A part's own run (`reached`)
    // charges its own families alone, under exactly what its instancing
    // run charged it: its parts were charged with it.
    // The token of the steps that a stop does not reach.
    let to_the_end = CancelToken::new();
    // Steps run at once only where a decision is thread-portable
    // (`geom_core::sym::decisions_are_thread_portable`): under an
    // installed symbolic session or shape report a node decided on
    // another thread would decide, count and report differently from one
    // decided here, so the run is the serial walk, exactly.
    let portable = geom_core::sym::decisions_are_thread_portable();
    // Whether what a memo holds is taken before anything works ([`crew`]).
    let looks = portable && matches!(prior, Prior::Held(..) | Prior::Kept(..));
    let mut admission = Admission::new(&sched.order, opts.member_budget);
    let mut store = reached.is_none().then(|| {
        let store = parts::PartStore::<T>::new(opts.resolver.as_ref(), opts.boolean_sweep, tol)
            .with_symbols(opts.symbols)
            .with_allowance(opts.allowance);
        #[cfg(any(test, feature = "test-support"))]
        let store = store.with_twist(opts.computing_twist);
        store
            .with_costs(prior.parts())
            .with_record(record.map(|r| Arc::clone(&r.parts)))
    });
    let admitted = admission.admit(|id, remaining| {
        let parted = match (parts::instantiated(doc, id), &mut store) {
            (Some(part), Some(store)) => {
                let mut own = |part: &Doc<ProfileProgram>, room| own_steps(part, room, cancel);
                match store.admit(part, remaining, cancel, tol, &mut own)? {
                    Some(steps) => steps,
                    None => return Ok(None),
                }
            }
            _ => 0,
        };
        let listed = match chains.get(&id).and_then(Chained::chain) {
            Some(chain) if !chain.is_empty() => {
                members::listing_steps(doc, &nominal_env, chain, remaining - parted, cancel)?
            }
            _ => Some(0),
        };
        Ok(listed.map(|listed| listed + parted))
    });
    let mut ran: Vec<RecipeNodeId> = (sched.order.iter().copied())
        .take_while(|&id| admitted.is_ok() && admission.admits(id))
        .collect();
    let past = ran.len();
    // What a memo holds of the nodes past those is still the document's, and
    // costs nothing: each is taken where it is held, and never worked out. A
    // family lists its members to know them, which what remains of the budget
    // bounds for all of them together: the one that passed the budget is not
    // listed again, nor is any after the first that passes what remains.
    if looks {
        let mut taken: BTreeSet<RecipeNodeId> = ran.iter().copied().collect();
        let mut remaining = Some(opts.member_budget - admission.held);
        for &id in &sched.order[past..] {
            let reads = sched.reads.get(&id).into_iter().flatten();
            if !reads.into_iter().all(|read| taken.contains(read)) {
                continue;
            }
            let listed = match chains.get(&id).and_then(Chained::chain) {
                Some(chain) if !chain.is_empty() => {
                    if admission.crossed_at(id) {
                        continue;
                    }
                    let Some(room) = remaining else { continue };
                    remaining = members::listing_steps(doc, &nominal_env, chain, room, &to_the_end)
                        .unwrap_or(None)
                        .map(|listed| room - listed);
                    remaining.is_some()
                }
                _ => true,
            };
            if listed {
                taken.insert(id);
                ran.push(id);
            }
        }
    }
    // The steps of the run, in the serial order: at the top each distinct
    // part its admitted instances read, then the nodes. A part's own run
    // is handed its parts (`reached`), and has only nodes.
    let mut instances: BTreeMap<crate::DocRef, Vec<RecipeNodeId>> = BTreeMap::new();
    let mut steps: Vec<Step> = Vec::new();
    if store.is_some() {
        for &id in &ran {
            if let Some(part) = parts::instantiated(doc, id) {
                let of = instances.entry(part).or_default();
                if of.is_empty() {
                    steps.push(Step::Part(part));
                }
                of.push(id);
            }
        }
    }
    let part_steps: BTreeMap<crate::DocRef, usize> = (steps.iter().enumerate())
        .filter_map(|(at, step)| match step {
            Step::Part(part) => Some((*part, at)),
            Step::Node(_) => None,
        })
        .collect();
    let (reached, store) = match (reached, store) {
        (Some((reached, _)), _) => (reached, None),
        (None, store) => (
            parts::Reached::awaiting(instances.keys().copied(), tol),
            store,
        ),
    };
    // A placement's bundle is folded where the placement evaluates
    // (INTENT stage 3 C): every pose a mate reads is then a value of
    // this run, at its scalar over the lane environment (A11 (5)), so a
    // seed or a box that binds what a mate reads moves the copy with it.
    // The nominal document's results, where this lane is not its
    // evaluation: what a profile's first pass reads its traces off,
    // ahead of its keys, and no op reads.
    let beside = nominal_ev
        .as_ref()
        .map(|ev| results::Results::of(settled_of(ev)));
    let op_env = |looks: bool| wire::OpEnv {
        #[cfg(any(test, feature = "test-support"))]
        twist: opts.computing_twist,
        boolean_sweep: opts.boolean_sweep,
        allowance: opts.allowance,
        // A look asks for none, and what it serves was not cut short.
        remedies: (opts.remedies && !looks).then_some(cancel),
        looks,
        parts: &reached,
        lane: wire::LaneEnv {
            params: &env,
            nominal: &nominal_env,
            witness: witness.as_ref(),
            pass_two,
        },
        mints,
    };
    let (looking, op_env): (wire::OpEnv<'_, T>, wire::OpEnv<'_, T>) = (op_env(true), op_env(false));
    // What each node reads, of the nodes this run schedules.
    let upstream: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>> = (sched.reads.iter())
        .filter(|(id, _)| scope.is_none_or(|scope| scope.contains(id)))
        .map(|(&id, reads)| (id, reads.clone()))
        .collect();
    let slots = results::Slots::new(
        (ran.iter()).map(|&id| (id, upstream.get(&id).cloned().unwrap_or_default())),
    );
    let first_node = steps.len();
    steps.extend(ran.iter().map(|&id| Step::Node(id)));
    let place: BTreeMap<RecipeNodeId, usize> = (ran.iter().zip(first_node..))
        .map(|(&id, at)| (id, at))
        .collect();
    let plan = crew::Plan::new(steps.iter().map(|step| {
        match step {
            Step::Part(_) => Vec::new(),
            Step::Node(id) => (parts::instantiated(doc, *id).iter())
                .filter_map(|part| part_steps.get(part))
                .chain((upstream.get(id).into_iter().flatten()).filter_map(|read| place.get(read)))
                .copied()
                .collect(),
        }
    }));

    // One walk of the document answers for every node.
    let readers = doc.read_index();
    let mut underway = Underway::start(
        underway::Of {
            epoch: opts.epoch,
            document: doc.id(),
            tolerance: tolerance_of(tol),
            lane: RunLane::of(opts),
            boolean_sweep: opts.boolean_sweep,
            allowance: opts.allowance,
            prior_refused,
            upstream,
            exhausted: (admission.exhausted()).map(|why| {
                let past = (sched.order.iter().copied())
                    .filter(|&id| !admission.admits(id))
                    .collect();
                (why, past)
            }),
            unread: (order.iter().copied())
                .filter(|&id| readers.read_by(id).is_empty())
                .collect(),
            order,
            env: env.clone(),
            reads: Arc::new(OutputPorts::of(doc)),
            sourced: Arc::new(doc.source_ports()),
            spaces: Arc::new(doc.spaces()),
            sym_table: geom_core::sym::table(),
            rebuild: nominal_ev.clone(),
            resolver: opts.resolver.clone().map(std::panic::AssertUnwindSafe),
        },
        // Cycle leftovers (unreachable through `apply`): typed refusals.
        (sched.unschedulable.iter())
            .map(|&id| (id, Arc::new(refused(id, NodeErrorKind::UnschedulableCycle))))
            .collect(),
        (store.as_ref()).map_or_else(parts::Carried::none, parts::PartStore::charges),
    );
    if let (Prior::Kept(over, _), Some(store)) = (prior, &store) {
        over.charged(&store.charges());
    }
    if admitted.is_err() {
        underway.halts(Halted::Canceled);
    }

    let seats = if opts.parallel && portable {
        crew::Seats::here()
    } else {
        crew::Seats::ONE
    };
    // Runs over kept results go beside one another.
    let seats = crew::Seats {
        lent: matches!(prior, Prior::Kept(..)),
        ..seats
    };
    let choice = crew::Choice::Earliest;
    #[cfg(any(test, feature = "test-support"))]
    let choice = (opts.rehearsal.as_ref())
        .and_then(|rehearsal| rehearsal.draw)
        .filter(|_| portable)
        .map_or(choice, crew::Choice::Drawn);
    // Where the steps may leave the serial order, what each records
    // outside its own bracket (its `probe` samples, and anything its
    // bracket did not take) is held until the run ends and spliced in
    // that order.
    let in_order = seats.most == 1 && matches!(choice, crew::Choice::Earliest) && !looks;
    let places = |id: &RecipeNodeId| {
        matches!(
            doc.node(*id),
            Some(crate::Node::Place { .. } | crate::Node::InstantiatePart { .. })
        )
    };
    let of_members = |id: &RecipeNodeId| {
        let chain = chains.get(id).and_then(Chained::chain);
        chain.is_some_and(|chain| !chain.is_empty())
    };
    let admitted_steps = (steps.iter().enumerate())
        .filter(|(_, step)| {
            let may = |id: &RecipeNodeId| place[id] < first_node + past;
            match step {
                Step::Part(part) => instances[part].iter().any(may),
                Step::Node(id) => may(id),
            }
        })
        .map(|(at, _)| at)
        .collect();
    let run_step =
        |(step, looks): (usize, bool), prior: Prior<'_, T>, cancel: &CancelToken| match steps[step]
        {
            Step::Part(part) => {
                let Some(store) = &store else {
                    unreachable!("a run handed its parts enters none")
                };
                let enter = |prior| store.enter(part, prior, cancel, tol);
                let Prior::Kept(over, wake) = prior else {
                    let prior = prior.parts();
                    return if looks {
                        (store.carried(part, prior, tol)).map_or(Settles::PartWorks, Settles::Part)
                    } else {
                        Settles::Part(enter(prior))
                    };
                };
                match over.part(part, (looks, wake)) {
                    kept::Asked::Held(row) => Settles::Part(parts::EnteredPart::held(row)),
                    kept::Asked::Wait(on) => Settles::PartWaits(on),
                    kept::Asked::Start(None) => Settles::PartWorks,
                    kept::Asked::Start(Some(claim)) => {
                        let entered = enter(None);
                        if let Ok(Ok(row)) = &entered.row
                            && row.lasts()
                        {
                            claim.built(row.clone());
                        }
                        Settles::Part(entered)
                    }
                }
            }
            Step::Node(id) => {
                #[cfg(any(test, feature = "test-support"))]
                if let Some(before) = opts.rehearsal.as_ref().and_then(|r| r.before.as_ref())
                    && !matches!(prior, Prior::Kept(..))
                    && !looks
                {
                    before(id);
                }
                let settled = match record.and_then(|r| r.refusal(id)) {
                    Some(refused) => Ok(refused),
                    None => eval_any(
                        doc,
                        &env,
                        id,
                        &chains,
                        &slots,
                        prior,
                        cancel,
                        (if looks { &looking } else { &op_env }, beside.as_ref()),
                        tol,
                    ),
                };
                if let Ok(step) = &settled
                    && !step.reused
                    && !matches!(step.result, NodeResult::Poisoned { .. })
                {
                    counters::node_run();
                }
                Settles::Node(settled)
            }
        };
    let unwatched = RunWatch::new();
    let run = watch.unwrap_or(&unwatched);
    run.starts(underway);
    let walk = crew::run(
        plan,
        seats,
        (looks, choice),
        Walk {
            run,
            steps: &steps,
            admitted: admitted_steps,
            instances: &instances,
            slots: &slots,
            reached: &reached,
            asides: BTreeMap::new(),
            places: match prior {
                Prior::Kept(..) => (doc.ids().iter().copied())
                    .filter(|id| places(id) && !of_members(id))
                    .collect(),
                _ => BTreeSet::new(),
            },
            cancel,
            tol,
        },
        |at| {
            // A step over the kept results is woken by its own wake.
            let wake = at.wake();
            let prior = match prior {
                Prior::Kept(over, _) => Prior::Kept(over, &wake),
                prior => prior,
            };
            // **The steps that the run's stop does not reach**, and all of
            // them: a look, which works nothing out, and the placement of one
            // body in a run given up ([`crew::Account::follows`]).
            let cancel = if at.follows || at.looks {
                &to_the_end
            } else {
                cancel
            };
            let run_step = || run_step((at.step, at.looks), prior, cancel);
            if in_order {
                return Done {
                    out: run_step(),
                    aside: None,
                };
            }
            let ((out, counted), recorded) =
                geom_core::k_stats::detached(|| counters::aside(run_step));
            Done {
                out,
                aside: Some((recorded, counted)),
            }
        },
        (|wake| cancel.wakes(wake), || cancel.is_canceled()),
    );
    for (recorded, counted) in walk.asides.into_values() {
        geom_core::k_stats::splice(recorded);
        counters::count(counted);
    }
    let left = match prior {
        Prior::Held(prior, _) => Some(*prior),
        Prior::None | Prior::Store(..) | Prior::Kept(..) => None,
    };
    // Appearance resolution (M4 PR 7) is a total post-pass over the
    // result DAG.
    walk.run
        .ends()
        .ends(left, |order, nodes| resolve_appearance(doc, order, nodes))
}

/// What stands for each of `nodes`, by id.
fn stands_of<T: topo::AtRestPolicy + Decide>(
    nodes: &results::Settled<T>,
) -> impl Iterator<Item = (RecipeNodeId, Result<Stand<'_, T>, NodeStanding>)> + '_ {
    nodes.iter().map(|(&id, result)| {
        (
            id,
            stand_in(Some(&**result), id, || {
                unreachable!("a held entry is never absent")
            }),
        )
    })
}

/// What the answers among `nodes` needed together
/// ([`Evaluation::work_need`]).
fn need_of<T: topo::AtRestPolicy + Decide>(nodes: &results::Settled<T>) -> geom_core::WorkNeed {
    stands_of(nodes)
        .filter_map(|(_, stand)| stand.ok())
        .map(Stand::need)
        .collect()
}

/// The results a run settled, whole or stopped.
fn settled_of<T: topo::AtRestPolicy + Decide>(ran: &underway::Ran<T>) -> &results::Settled<T> {
    match ran {
        Ok(whole) => &whole.nodes,
        Err(stopped) => stopped.settled(),
    }
}

/// `node` refused as `kind` before anything of it ran.
fn refused<T: topo::AtRestPolicy + Decide>(
    node: RecipeNodeId,
    kind: NodeErrorKind,
) -> NodeResult<T> {
    NodeResult::Failed(NodeError {
        node,
        kind,
        escalations: Arc::default(),
        verdicts: Arc::default(),
        marks: Arc::default(),
        sym: Arc::default(),
        keys: None,
    })
}

/// **What evaluation makes of a node's reach** ([`chains_of`]): the
/// indices it reaches, as [`crate::repetition::Reach`] reads them, or
/// the binder it stands in yielding nothing, which the evaluation
/// refuses and the reach itself never says.
#[derive(Debug, Clone)]
enum Chained {
    /// The reach as read.
    Reached(crate::repetition::Reached),
    /// The node stands in the binder, by its first index, which yields
    /// nothing and holds no assertion.
    YieldsNothing(crate::VarId),
}

impl Chained {
    /// The chain, `None` where the node is refused.
    fn chain(&self) -> Option<&[crate::VarId]> {
        match self {
            Self::Reached(reached) => reached.chain(),
            Self::YieldsNothing(_) => None,
        }
    }
}

/// **Which indices each node of `order` reaches**, read off `doc`'s
/// recipe: what a node is evaluated once per member of ([`members`]).
fn chains_of(doc: &Doc<ProfileProgram>, order: &[RecipeNodeId]) -> BTreeMap<RecipeNodeId, Chained> {
    if !doc.declares_index() {
        return BTreeMap::new();
    }
    let mut reach = crate::repetition::Reach::new(doc);
    let chains: BTreeMap<RecipeNodeId, crate::repetition::Reached> =
        order.iter().map(|&id| (id, reach.node(id))).collect();
    // A binder that yields nothing refuses what it holds, unless it
    // holds an assertion: an assertion is its own yield, a family of
    // verdicts.
    let binder_of = |reached: &crate::repetition::Reached| {
        reached
            .chain()
            .and_then(|chain| chain.first())
            .and_then(|&index| reach.binders().seat(index))
            .map(|(binder, _)| binder)
    };
    let asserting: std::collections::BTreeSet<crate::VarId> = chains
        .iter()
        .filter(|(id, _)| matches!(doc.node(**id), Some(crate::Node::Assertion(_))))
        .filter_map(|(_, reached)| binder_of(reached))
        .collect();
    chains
        .iter()
        .map(|(&id, reached)| match binder_of(reached) {
            Some(binder) if doc.yields(binder).is_empty() && !asserting.contains(&binder) => {
                (id, Chained::YieldsNothing(binder))
            }
            _ => (id, Chained::Reached(reached.clone())),
        })
        .collect()
}

/// **A part document's own listing steps**: its families', in its
/// schedule's order, over its nominal environment, as its run's
/// admission charges them ([`parts::PartStore::charge`]); `None` as soon
/// as they pass `remaining`.
fn own_steps(
    doc: &Doc<ProfileProgram>,
    remaining: u64,
    cancel: &CancelToken,
) -> Result<Option<u64>, Canceled> {
    let order = schedule::schedule(doc).order;
    let chains = chains_of(doc, &order);
    let nominal = doc.var_env::<f64>();
    let mut held = 0u64;
    for id in &order {
        if let Some(chain) = chains
            .get(id)
            .and_then(Chained::chain)
            .filter(|chain| !chain.is_empty())
        {
            match members::listing_steps(doc, &nominal, chain, remaining - held, cancel)? {
                Some(steps) => held += steps,
                None => return Ok(None),
            }
        }
    }
    Ok(Some(held))
}

/// **A run's member budget, charged at admission** in `order`, the
/// schedule's order, before any node runs: each node is charged its
/// listing steps, and the first whose charge passes what remains is
/// where the run runs out, the same node under either schedule.
struct Admission<'o> {
    order: &'o [RecipeNodeId],
    position: BTreeMap<RecipeNodeId, usize>,
    /// The steps charged to the nodes before the crossing one: all of
    /// them, where none crossed.
    held: u64,
    budget: u64,
    /// The position of the node whose charge passed what remained.
    crossed: Option<usize>,
}

impl<'o> Admission<'o> {
    fn new(order: &'o [RecipeNodeId], budget: u64) -> Self {
        Self {
            order,
            position: order.iter().enumerate().map(|(at, &id)| (id, at)).collect(),
            held: 0,
            budget,
            crossed: None,
        }
    }

    /// Charges every node in order, stopping at the first whose charge
    /// passes what remains; `charge` lists a node against the remainder
    /// and answers its steps, `None` where they pass it.
    fn admit(
        &mut self,
        mut charge: impl FnMut(RecipeNodeId, u64) -> Result<Option<u64>, Canceled>,
    ) -> Result<(), Canceled> {
        for (at, &id) in self.order.iter().enumerate() {
            match charge(id, self.budget - self.held)? {
                Some(steps) => self.held += steps,
                None => {
                    self.crossed = Some(at);
                    break;
                }
            }
        }
        Ok(())
    }

    /// Whether `id` stands before the node the budget ran out at.
    fn admits(&self, id: RecipeNodeId) -> bool {
        self.crossed.is_none_or(|crossed| {
            self.position
                .get(&id)
                .is_some_and(|&position| position < crossed)
        })
    }

    /// Whether `id` is the node the budget ran out at.
    fn crossed_at(&self, id: RecipeNodeId) -> bool {
        self.crossed
            .is_some_and(|crossed| self.order[crossed] == id)
    }

    fn exhausted(&self) -> Option<Halted> {
        self.crossed.map(|crossed| Halted::Exhausted {
            at: self.order[crossed],
            held: self.held,
            budget: self.budget,
        })
    }
}

/// **The operation an operand reads** — the node whose output `var`
/// is — or the reader's refusal: a read no live operation defines is
/// unresolved (D10), typed at `slot`.
pub(crate) fn read_at<P>(
    doc: &Doc<P>,
    slot: crate::OperandSlot,
    var: crate::VarId,
) -> Result<RecipeNodeId, NodeErrorKind> {
    doc.operation_of(var)
        .ok_or(NodeErrorKind::UnresolvedRead { slot, var })
}

/// The all-nodes ToleranceConflict refusal (spec D4 door).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the evaluation-service seam
fn refuse_tolerance_conflict<T>(
    doc: &Doc<ProfileProgram>,
    sched: schedule::Schedule,
    opts: &EvalOptions,
    prior_refused: Option<PriorRefusal>,
    tol: Tol,
) -> Evaluation<T>
where
    T: topo::AtRestPolicy + Decide + ContentBits + geom_core::Bounds + Send + Sync,
{
    let document_eps = doc.epsilon();
    let process_eps = tol.eps();
    refuse_every_node(doc, sched, opts, prior_refused, tol, move || {
        NodeErrorKind::ToleranceConflict {
            document_eps,
            process_eps,
        }
    })
}

/// The all-nodes parameter-box refusal: the box named a parameter the
/// document does not have, or this evaluation's scalar cannot carry a
/// widened axis. Loud on every node rather than narrowed to the
/// nominals — an `f64` run that silently ignored its box would report
/// the nominal build's answer for a question about a box.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the evaluation-service seam
fn refuse_param_box<T>(
    doc: &Doc<ProfileProgram>,
    sched: schedule::Schedule,
    opts: &EvalOptions,
    prior_refused: Option<PriorRefusal>,
    source: crate::analysis::ParamBoxError,
    tol: Tol,
) -> Evaluation<T>
where
    T: topo::AtRestPolicy + Decide + ContentBits + geom_core::Bounds + Send + Sync,
{
    refuse_every_node(doc, sched, opts, prior_refused, tol, move || {
        NodeErrorKind::ParamBox {
            source: source.clone(),
        }
    })
}

/// The all-nodes seed refusal: the seed named a parameter the document
/// does not have (or a `Count` one), or this evaluation's scalar
/// carries no tangent channel. Loud on every node for the
/// [`refuse_param_box`] reason — an evaluation that silently dropped
/// its seed would report a build's answer for a sensitivity question.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the evaluation-service seam
fn refuse_seed<T>(
    doc: &Doc<ProfileProgram>,
    sched: schedule::Schedule,
    opts: &EvalOptions,
    prior_refused: Option<PriorRefusal>,
    source: crate::analysis::SeedError,
    tol: Tol,
) -> Evaluation<T>
where
    T: topo::AtRestPolicy + Decide + ContentBits + geom_core::Bounds + Send + Sync,
{
    refuse_every_node(doc, sched, opts, prior_refused, tol, move || {
        NodeErrorKind::Seed {
            source: source.clone(),
        }
    })
}

/// A TOTAL evaluation in which every live node fails typed with the
/// same document-level cause, and the appearance store resolves against
/// all-failed states (typed losses, nothing silent).
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the evaluation-service seam
fn refuse_every_node<T>(
    doc: &Doc<ProfileProgram>,
    sched: schedule::Schedule,
    opts: &EvalOptions,
    prior_refused: Option<PriorRefusal>,
    tol: Tol,
    kind: impl Fn() -> NodeErrorKind,
) -> Evaluation<T>
where
    T: topo::AtRestPolicy + Decide + ContentBits + geom_core::Bounds + Send + Sync,
{
    let mut order = sched.order;
    order.extend(sched.unschedulable.iter().copied());
    let nodes: results::Settled<T> = order
        .iter()
        .map(|&id| (id, Arc::new(refused(id, kind()))))
        .collect();
    let resolved_appearance = resolve_appearance(doc, &order, &nodes);
    Evaluation {
        epoch: opts.epoch,
        document: doc.id(),
        pin: None,
        tolerance: tolerance_of(tol),
        lane: RunLane::of(opts),
        boolean_sweep: opts.boolean_sweep,
        allowance: opts.allowance,
        whole_refusal: true,
        prior_refused,
        order,
        nodes,
        written: BTreeMap::new(),
        unfinished: BTreeSet::new(),
        recomputed: 0,
        reused: 0,
        part_evaluations: 0,
        appearance: resolved_appearance,
        env: doc.var_env::<T>(),
        reads: Arc::new(OutputPorts::of(doc)),
        sourced: Arc::new(doc.source_ports()),
        spaces: Arc::new(doc.spaces()),
        parts_sym: Vec::new(),
        sym_table: geom_core::sym::table(),
        parts: Arc::new(parts::Carried::none()),
        rebuild: None,
        resolver: opts.resolver.clone().map(std::panic::AssertUnwindSafe),
    }
}

/// **Whether a profile of `doc` reads a face's trace**: what needs the
/// nominal document's bodies at a lane that is not its evaluation.
fn doc_reads_a_trace(doc: &Doc<ProfileProgram>) -> bool {
    doc.ids()
        .into_iter()
        .any(|id| matches!(doc.node(id), Some(crate::node::Node::Profile(p)) if p.reads_a_trace()))
}

/// Whether `doc` asserts a clearance ([`crate::Claim::Clearance`]).
fn doc_asserts_a_clearance(doc: &Doc<ProfileProgram>) -> bool {
    doc.ids()
        .into_iter()
        .any(|id| doc.node(id).is_some_and(reads_the_rebuild))
}

/// **Whether `node`'s op reads the `f64` rebuild at the run's box's
/// midpoint** ([`wire::Witnessing`], handed to the op as
/// `LaneEnv::witness`): a clearance assertion's verifier, the one reader
/// of it. The rebuild's point is the box's, and no lane key hashes it,
/// so whatever serves such a node across boxes keys it by the box
/// (`store::ReadSets`), and a run with no reader of it builds no
/// rebuild.
pub(crate) fn reads_the_rebuild(node: &crate::node::Node<ProfileProgram>) -> bool {
    matches!(
        node,
        crate::node::Node::Assertion(crate::measure::Claim::Clearance { .. })
    )
}

/// A program's resolution refusal as the node's.
fn resolve_refusal(fault: crate::program::ProgramResolveFault) -> NodeErrorKind {
    match fault {
        crate::program::ProgramResolveFault::Expr { slot, source } => {
            NodeErrorKind::Expr { slot, source }
        }
        crate::program::ProgramResolveFault::Trace(refusal) => NodeErrorKind::Trace(refusal),
        crate::program::ProgramResolveFault::Text { loop_, fault } => {
            NodeErrorKind::Text { loop_, fault }
        }
        // A block's count, refused as every reader's of its index is.
        crate::program::ProgramResolveFault::Members { fault, .. } => fault.node_error(),
        crate::program::ProgramResolveFault::Unlisted { .. } => {
            unreachable!("an evaluation lists a block's members from its document")
        }
    }
}

/// The tolerance `tol` witnesses, as the value an evaluation records.
fn tolerance_of(tol: Tol) -> geom_core::Tolerance {
    geom_core::Tolerance {
        eps: tol.eps(),
        k: tol.k(),
    }
}

/// The document's appearance store against one evaluation's results:
/// every node of `order` — which covers every live node — answers its
/// name table or its standing through [`usable_in`].
fn resolve_appearance<T: topo::AtRestPolicy + Decide>(
    doc: &Doc<ProfileProgram>,
    order: &[RecipeNodeId],
    nodes: &results::Settled<T>,
) -> AppearanceResolution {
    let states: BTreeMap<RecipeNodeId, appearance::NodeState<'_>> = order
        .iter()
        .map(|&id| {
            // A family's tables are the families of bodies its ports
            // gather, through the one door, as a value's are its outputs'.
            let result = nodes.get(&id).map(|result| &**result);
            if let Some(NodeResult::Members(family)) = result {
                let tables = family
                    .ports()
                    .iter()
                    .filter_map(|&port| {
                        let bodies = family.bodies(port).ok()?;
                        Some((port, bodies.table()))
                    })
                    .collect();
                return (id, Ok(tables));
            }
            let state = usable_in(result, id, || NodeStanding::NotInDocument { node: id });
            (
                id,
                state.map(|v| {
                    (0u8..)
                        .map_while(|port| v.output(port).map(|out| (port, out.table())))
                        .collect()
                }),
            )
        })
        .collect();
    let reads = appearance::Reads {
        ports: doc.output_ports(),
        feeds: doc.feeds(),
    };
    let index_of = |node: RecipeNodeId, port: u8, body: u32| {
        nodes
            .get(&node)
            .and_then(|held| held.output_index(port, body))
    };
    appearance::resolve(doc.appearance(), order, &states, &reads, &index_of)
}

/// **One node of the schedule, evaluated**, and whether it was a memo reuse
/// (for the D4 counters): as itself where it reaches
/// no index, once per member of the indices it reaches otherwise
/// ([`members::eval_family`]), and refused where it reaches two
/// indices neither of which is within the other.
///
/// **It runs beside other nodes, on any thread, in any order the reads
/// allow** ([`crew`]), so its answer is made of its arguments alone:
///
/// - another node's result only through `slots`, which refuses one that
///   this node does not declare that it reads;
/// - nothing that the calling thread holds, unless
///   [`geom_core::k_stats::Spawner`] carries it: a thread-local set around
///   the run is not set here;
/// - nothing written into a value that another node reads: what a value
///   works out late, for whoever asks first, says the same and is recorded
///   the same to every reader (`product::Census`);
/// - nothing recorded past the run's `aside`, and no count or order shared
///   between nodes: what must follow the document's order is joined where
///   the run ends. A count that a thread keeps of its own and that `aside`
///   does not hold (`topo::finishes_on_this_thread`) misses what ran on
///   another.
#[allow(clippy::too_many_arguments)] // eval_node's inputs, and the chains
fn eval_any<T>(
    doc: &Doc<ProfileProgram>,
    env: &crate::expr::VarEnv<T>,
    id: RecipeNodeId,
    chains: &BTreeMap<RecipeNodeId, Chained>,
    slots: &results::Slots<T>,
    prior: Prior<'_, T>,
    cancel: &CancelToken,
    (op_env, beside): (&wire::OpEnv<'_, T>, Option<&results::Results<'_, f64>>),
    tol: Tol,
) -> Result<NodeStep<T>, Unsettled>
where
    T: EvalScalar,
{
    // An instance node's keys name its part by `DocRef` alone, so its
    // prior value is reused only where this run reads the very part row
    // the prior carried: a row rebuilt here may be other content under
    // the same pin ([`parts::Reached::carried_from`]).
    // The node's scope, open over everything done on its behalf: a
    // family's listing and its value as well as each member's step,
    // which opens the member's own inside it.
    let _mints = node_mints(op_env.mints, id, &[]).enter();
    let results = &results::Results::read_by(slots, id);
    let kept = match prior {
        Prior::Kept(over, _) => Some(over),
        _ => None,
    };
    let mut held = match prior {
        Prior::Held(p, _) => Some(p)
            .filter(|p| {
                parts::instantiated(doc, id)
                    .is_none_or(|part| op_env.parts.carried_from(p.parts(), &part, tol))
            })
            .map(|p| p.remembered(id)),
        Prior::None | Prior::Store(..) | Prior::Kept(..) => None,
    }
    .into_iter()
    .flatten();
    let (prior, family_prior) = match prior {
        Prior::None => (NodePrior::None, FamilyPrior::None),
        Prior::Held(..) => {
            let (newer, older) = (held.next(), held.next());
            (
                NodePrior::either(
                    newer.and_then(NodeResult::value),
                    older.and_then(NodeResult::value),
                ),
                FamilyPrior::either(
                    newer.and_then(NodeResult::family),
                    older.and_then(NodeResult::family),
                ),
            )
        }
        // A part's run is entered in each replay, and the instance's
        // keys name the part by reference alone (`store`).
        Prior::Store(..) if parts::instantiated(doc, id).is_some() => {
            (NodePrior::None, FamilyPrior::None)
        }
        Prior::Store(store, box_) => (
            NodePrior::Store(store, box_),
            FamilyPrior::Store(store, box_),
        ),
        Prior::Kept(over, wake) => (NodePrior::Kept(over, wake), FamilyPrior::Kept(over, wake)),
    };
    let step = match chains.get(&id) {
        Some(Chained::Reached(crate::repetition::Reached::TwoBinders(a, b))) => NodeStep {
            result: NodeResult::Failed(NodeError {
                node: id,
                kind: NodeErrorKind::TwoBinders { a: *a, b: *b },
                escalations: Arc::new(Vec::new()),
                verdicts: Arc::default(),
                marks: Arc::default(),
                sym: Arc::default(),
                keys: None,
            }),
            reused: false,
            written: None,
        },
        Some(Chained::YieldsNothing(binder)) => NodeStep {
            result: NodeResult::Failed(NodeError {
                node: id,
                kind: NodeErrorKind::YieldsNothing { binder: *binder },
                escalations: Arc::new(Vec::new()),
                verdicts: Arc::default(),
                marks: Arc::default(),
                sym: Arc::default(),
                keys: None,
            }),
            reused: false,
            written: None,
        },
        Some(Chained::Reached(crate::repetition::Reached::Chain(chain))) if !chain.is_empty() => {
            // The family is a scope of its own, named by the node, and
            // its members' scopes open inside it: the family's record
            // holds what every member registered and decided, and what
            // the schedule decided between them, so a node that reads
            // the family whole receives all of it.
            let (family, record) = node_mints(op_env.mints, id, &[]).node([], || {
                members::eval_family(
                    doc,
                    env,
                    id,
                    chain,
                    (results, slots.beneath(id)),
                    family_prior,
                    cancel,
                    op_env,
                    // The nominal document's results hold the family, not
                    // this member: a member reading a trace off them
                    // resolves at the nominal lane alone.
                    |env, results, prior, op_env, at| {
                        let member =
                            eval_node(doc, env, id, results, prior, (op_env, None), at, tol)?;
                        #[cfg(debug_assertions)]
                        own_bodies(id, &member);
                        Ok(member)
                    },
                )
            });
            // The family's value is built here from its members, served
            // or run, so its record is this scope's either way.
            let mut family = family?;
            match &mut family.result {
                NodeResult::Ok(value) => value.sym = Arc::new(record),
                NodeResult::Members(family) => fresh(family).sym = Arc::new(record),
                NodeResult::Failed(error) => error.sym = Arc::new(record),
                NodeResult::Poisoned { .. } => {}
            }
            // Its record written, it may be shared.
            if let (Some(over), NodeResult::Members(made)) = (kept, &mut family.result) {
                *made = over.family(id, Arc::clone(made));
            }
            family
        }
        _ => eval_node(doc, env, id, results, prior, (op_env, beside), &[], tol)?,
    };
    // A cancel stops a refused node's search for what builds in its place
    // ([`EvalOptions::remedies`]), and a refusal that says less than the
    // whole search would is no result to keep.
    if matches!(step.result, NodeResult::Failed(_))
        && op_env.remedies.is_some_and(CancelToken::is_canceled)
    {
        return Err(Unsettled::Canceled);
    }
    #[cfg(debug_assertions)]
    own_bodies(id, &step);
    Ok(step)
}

/// The names' `OWN_BODIES` invariant over a step's result: a body's
/// tables seat rows at body 0 alone, a family's gathered table at each
/// of its ports below its count of places.
#[cfg(debug_assertions)]
fn own_bodies<T: topo::AtRestPolicy + Decide>(id: RecipeNodeId, step: &NodeStep<T>) {
    match &step.result {
        NodeResult::Ok(value) if matches!(value.payload.one_body(), Some(Some(_))) => {
            for names in value.outputs.iter() {
                crate::names::assert_own_bodies(names.table(), 1, id);
            }
        }
        NodeResult::Members(family) => {
            for &port in family.ports() {
                if let Ok(bodies) = family.bodies(port) {
                    crate::names::assert_own_bodies(bodies.table(), bodies.places.len(), id);
                }
            }
        }
        NodeResult::Ok(_) | NodeResult::Failed(_) | NodeResult::Poisoned { .. } => {}
    }
}

/// **The cancel token was observed set inside a node** — before one
/// of a family's members: the node holds no result, as one the walk
/// never reached holds none. Not `coincide::Canceled`, whose `Display`
/// says the coincidence door was canceled.
#[derive(Debug)]
pub(crate) struct Canceled;

/// **Why a step hands back no result.**
#[derive(Debug)]
pub(in crate::eval) enum Unsettled {
    /// It was a look ([`crew`]), and no memo holds the node.
    Works,
    /// The run was canceled first.
    Canceled,
    /// It waits for a step of another run, and is woken when it is worth
    /// running again ([`resident`]).
    Waits(kept::Working),
}

/// What a step that computes a result keeps it in.
enum KeepsIn<'a, T: topo::AtRestPolicy + Decide> {
    Store(store::Pending<'a, T>),
    Kept(resident::Start<T>),
}

struct NodeStep<T: topo::AtRestPolicy + Decide> {
    result: NodeResult<T>,
    reused: bool,
    /// What a failed profile wrote, kept beside its refusal in the
    /// evaluation's side table ([`Evaluation::written`]).
    written: Option<Arc<WrittenLoops>>,
}

/// **The mint scope of one node's evaluation**
/// ([`geom_core::sym::mint`]): inside the evaluation's scope, the node's
/// id and the member it is evaluated as. One node is one scope in every
/// replay of its document, so the k-th value it mints with no
/// expression in a session has one name in all of them; two members of
/// a family are two scopes, because a member can be served from a prior
/// while its siblings run, and their names must not depend on which.
///
/// The name is the node's ID, which content keys leave out
/// ([`NamingKey`]): a key that feeds such a value, a measured value
/// read into a later node's slot, hashes the id of the node that minted
/// it. Whole-value reuse already asks the naming key, which embeds
/// every upstream id, so no hit is lost that it would not refuse.
fn node_mints(
    inside: geom_core::sym::MintScope,
    id: RecipeNodeId,
    at: &[(crate::VarId, i64)],
) -> geom_core::sym::MintScope {
    let words: Vec<u64> = [u64::from(id.0.ordinal()), id.0.digest()]
        .into_iter()
        .chain(members::at_words(at))
        .collect();
    inside.child(&words)
}

/// **Whether `prior`'s values mean here what they meant where they were
/// built**: inside a symbolic session, only a prior built under the
/// same expression table (another leaf of the same drive is another
/// session and the same table). A value built under another table, or
/// under none, names nodes this table does not hold, and a result
/// reused from it would be read as unknowns. Such a prior is not read:
/// the evaluation builds as it does with none.
fn prior_under_this_table(prior: Option<u64>) -> bool {
    geom_core::sym::table().is_none_or(|table| prior == Some(table))
}

/// **The open node scope reads what `reads` see and what else
/// `stands`** ([`geom_core::sym::reads`]): the record of each value a
/// read sees ([`wire::SeenRead`]: the entry that stands, the family
/// whole, or the member its index picks), in field order, then the
/// record of each upstream operation no read is of (a measured value an
/// assertion reads), in node-id order. Each record brings the records
/// it was itself built over, so what reaches a node through another is
/// what that other's value read.
///
/// Called once the reads are known, which is after the node's slots are
/// evaluated: slot evaluation decides nothing.
fn read_records<T: topo::AtRestPolicy + Decide>(
    reads: &[wire::SeenRead<'_, T>],
    stands: &BTreeMap<RecipeNodeId, Stand<'_, T>>,
) {
    // No session, no record: every scalar but a symbolic one, and a
    // symbolic one outside a replay.
    if !geom_core::sym::session_installed() {
        return;
    }
    let read: std::collections::BTreeSet<RecipeNodeId> = reads.iter().map(|r| r.at).collect();
    geom_core::sym::reads(
        reads.iter().map(|r| r.value().sym()).chain(
            stands
                .iter()
                .filter(|(at, _)| !read.contains(at))
                .map(|(_, value)| value.sym()),
        ),
    );
}

/// Evaluates one node against the results so far ([`eval_node_in`]),
/// as the node its mint scope names: a value with no expression minted
/// on its behalf is named by the node and its place in the node's own
/// walk, and what it decides at a symbolic scalar reads the identities
/// its upstream nodes registered and no other node's. What the node
/// left in the session rides its result.
#[allow(clippy::too_many_arguments)] // `eval_node_in`'s
fn eval_node<T>(
    doc: &Doc<ProfileProgram>,
    env: &crate::expr::VarEnv<T>,
    id: RecipeNodeId,
    results: &results::Results<'_, T>,
    prior: NodePrior<'_, T>,
    (op_env, beside): (&wire::OpEnv<'_, T>, Option<&results::Results<'_, f64>>),
    at: &[(crate::VarId, i64)],
    tol: Tol,
) -> Result<NodeStep<T>, Unsettled>
where
    T: EvalScalar,
{
    // A node that instantiates a part reads the part's row: the
    // identities the part's run registered are among what it reads,
    // and ride its own record to whatever reads it. The part's counts
    // stay the part's (`Evaluation::parts_sym`).
    let part = geom_core::sym::session_installed()
        .then(|| parts::instantiated(doc, id))
        .flatten()
        .and_then(|doc_ref| op_env.parts.get(&doc_ref, tol).ok())
        .map(|row| Arc::new(row.sym.identities_alone()))
        .filter(|record| record.registrations() > 0);
    let mut claim = None;
    let (step, record) = node_mints(op_env.mints, id, at).node(part.as_deref(), || {
        eval_node_in(
            doc,
            env,
            id,
            results,
            prior,
            (op_env, beside),
            at,
            &mut claim,
            tol,
        )
    });
    let step = step?;
    let record = match &part {
        Some(part) => geom_core::sym::NodeRecord::gather([&**part, &record]),
        None => record,
    };
    let step = recorded(id, step, record);
    // A result this step computed for a store goes there with its record.
    match claim {
        Some(KeepsIn::Store(pending)) => pending.settle(&step.result),
        // Dropped, the claim lets a run that waits for the result work it
        // out itself.
        Some(KeepsIn::Kept(claim)) if lasts(&step.result, op_env) => claim.settle(&step.result),
        Some(KeepsIn::Kept(_)) => {}
        None => {}
    }
    Ok(step)
}

/// **Whether `result` may serve any run but the one that made it.** Not a
/// refusal whose search for what builds in its place was cut short
/// ([`EvalOptions::remedies`]), which says less than the whole search would;
/// and not a clearance whose verdict nothing holds to the rebuild that it read
/// ([`crate::clearance::RebuildHold::Unkeyed`]).
fn lasts<T: topo::AtRestPolicy + Decide>(
    result: &NodeResult<T>,
    op_env: &wire::OpEnv<'_, T>,
) -> bool {
    match result {
        NodeResult::Failed(_) => !op_env.remedies.is_some_and(CancelToken::is_canceled),
        NodeResult::Ok(value) => !matches!(
            rebuild_read(value),
            Some(crate::clearance::RebuildHold::Unkeyed)
        ),
        NodeResult::Members(_) | NodeResult::Poisoned { .. } => true,
    }
}

/// **A family its run has just built**, to write its record on: nothing
/// shares it before the run hands it on.
fn fresh<T: topo::AtRestPolicy + Decide>(
    family: &mut Arc<FamilyResult<T>>,
) -> &mut FamilyResult<T> {
    Arc::get_mut(family)
        .unwrap_or_else(|| unreachable!("a family is shared only once its run has handed it on"))
}

/// `step` with what its scope left in the symbolic session written on
/// the result it made. A served result keeps the record of the run that
/// made it, which is what its scope closed with (`geom_core::sym::serve`).
fn recorded<T: topo::AtRestPolicy + Decide>(
    id: RecipeNodeId,
    mut step: NodeStep<T>,
    record: geom_core::sym::NodeRecord,
) -> NodeStep<T> {
    if step.reused {
        return step;
    }
    // A door's census reads the record of the door's value, which the
    // op that set it ran inside and so could not hold. A family's
    // members are values, each handed its own record as it closed.
    match &mut step.result {
        NodeResult::Ok(value) => {
            value.sym = Arc::new(record);
            value.carry.door_closed(id, &value.sym);
            // A leaf the node made that is no door's: an image of one
            // (a mirror's), whose gate is its own.
            if let ValuePayload::Body(body) = &value.payload {
                body.holding().door_closed(&value.sym);
            }
        }
        NodeResult::Members(family) => fresh(family).sym = Arc::new(record),
        NodeResult::Failed(error) => error.sym = Arc::new(record),
        NodeResult::Poisoned { .. } => {}
    }
    step
}

/// **What stands in `results` for `at`**: one value, or a family that
/// is no one value ([`NodeResult::Members`]); any other standing, as
/// [`usable_in`] answers it. The one ladder from a result to what a read
/// can see of it: a node's upstream ([`upstream_stands`]) and a finished
/// evaluation ([`Evaluation::stand`]) are read through it.
pub(in crate::eval) fn stand_in<T: topo::AtRestPolicy + Decide>(
    found: Option<&NodeResult<T>>,
    at: RecipeNodeId,
    absent: impl FnOnce() -> NodeStanding,
) -> Result<Stand<'_, T>, NodeStanding> {
    match usable_in(found, at, absent) {
        Ok(v) => Ok(Stand::Value(v)),
        // A family that is no one value is read through a yield of its
        // binder (a split's half, `split_halves`), and keys by its
        // members' keys, which its own are over.
        Err(NodeStanding::Members { .. }) => Ok(Stand::Family(
            found
                .and_then(NodeResult::family)
                .unwrap_or_else(|| unreachable!("`usable_in` reads the family it names")),
        )),
        Err(standing) => Err(standing),
    }
}

/// **What stands in `results` for each operation `node` reads**
/// ([`Doc::upstream_of`]), by [`stand_in`]: what its reads are resolved
/// against, at its lane and, for a profile's first pass, at the
/// nominal. Every input the document has precedes the node in the order
/// and so has its result: an absent one is not in it.
///
/// # Errors
///
/// The standing of the first input that holds no value or family.
fn upstream_stands<'r, T: topo::AtRestPolicy + Decide>(
    doc: &Doc<ProfileProgram>,
    (id, node): (RecipeNodeId, &crate::node::Node<ProfileProgram>),
    results: &'r results::Results<'_, T>,
) -> Result<BTreeMap<RecipeNodeId, Stand<'r, T>>, NodeStanding> {
    doc.upstream_of(id, node)
        .into_iter()
        .map(|input| {
            stand_in(results.get(&input), input, || NodeStanding::NotInDocument {
                node: input,
            })
            .map(|stand| (input, stand))
        })
        .collect()
}

/// **A profile's reads of the nominal document's results**
/// ([`wire::seen_reads`] over them, at the nominal): what its first
/// pass reads its traces off, ahead of its keys, which hash the values
/// that pass resolves to.
///
/// # Errors
///
/// [`NodeErrorKind::MissingInput`] for an operation the profile reads
/// that holds no value at the nominal.
fn nominal_reads<'v, T: topo::AtRestPolicy + Decide>(
    (id, node): (RecipeNodeId, &crate::node::Node<ProfileProgram>),
    doc: &Doc<ProfileProgram>,
    nominal: &'v results::Results<'_, f64>,
    vals: &slots::SlotValues<f64>,
    op_env: &wire::OpEnv<'_, T>,
) -> Result<wire::Reads<'v, f64>, NodeErrorKind> {
    // The lane's gather, at the nominal: an input with no value there
    // refuses the profile as a missing input, as the lane's absent one
    // does (a failed one has no poison to carry at the nominal).
    let stands = upstream_stands(doc, (id, node), nominal).map_err(|standing| {
        NodeErrorKind::MissingInput {
            input: standing.node(),
        }
    })?;
    let beneath = |at| {
        stand_in(nominal.get(&at), at, || NodeStanding::NotInDocument {
            node: at,
        })
        .ok()
    };
    Ok(wire::seen_reads(
        id,
        node,
        doc,
        &stands,
        &beneath,
        vals,
        op_env.lane.nominal,
    ))
}

/// One node against the results so far: poison propagation, slot
/// evaluation with (node, slot) context, content key, memo lookup, and
/// the op wiring.
#[allow(clippy::too_many_arguments)] // the node, its inputs, and the member it is
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the loops a failed node draws for its refusal's payload are made aside; the refusal decided none of them"
)]
fn eval_node_in<'a, T>(
    doc: &Doc<ProfileProgram>,
    env: &crate::expr::VarEnv<T>,
    id: RecipeNodeId,
    results: &results::Results<'_, T>,
    prior: NodePrior<'a, T>,
    (op_env, beside): (&wire::OpEnv<'_, T>, Option<&results::Results<'_, f64>>),
    at: &[(crate::VarId, i64)],
    claim: &mut Option<KeepsIn<'a, T>>,
    tol: Tol,
) -> Result<NodeStep<T>, Unsettled>
where
    T: EvalScalar,
{
    // The verdict bracket (N5): one frame per node, open from before
    // the first thing that can decide on its behalf to after the op,
    // so the node's log is every decision made evaluating THIS node,
    // pre-key and op alike, in the order made, through the one
    // `k_stats` funnel. Before the key, only a Profile node decides,
    // and only in its replay and f64 validation (`prepare_profile`);
    // slot and program-expression evaluation reach the funnel through
    // `check_unlogged`, which lands in no frame. The guard is `!Send`, so the
    // frame closes on the worker that opened it (idiom-1 parallelism
    // runs whole nodes on one worker each); an op that evaluates
    // another document (an instantiated part) has that document's
    // nodes open and close their own frames ABOVE this one, so theirs
    // land on their own nodes and this frame receives only this node's.
    let bracket = geom_core::k_stats::Bracket::open();
    // A failure carries what the frame recorded on the way to it,
    // whether or not the op ran.
    let failed = |bracket: geom_core::k_stats::Bracket,
                  kind: NodeErrorKind,
                  written: Option<Arc<WrittenLoops>>| {
        let recorded = bracket.finish();
        Ok(NodeStep {
            result: NodeResult::Failed(NodeError {
                node: id,
                kind,
                escalations: Arc::new(recorded.escalations),
                verdicts: Arc::new(recorded.verdicts),
                marks: Arc::new(recorded.marks),
                sym: Arc::default(),
                keys: None,
            }),
            reused: false,
            written,
        })
    };
    let fail =
        |bracket: geom_core::k_stats::Bracket, kind: NodeErrorKind| failed(bracket, kind, None);
    let Some(node) = doc.node(id) else {
        // Unreachable: the schedule only lists live nodes.
        return fail(bracket, NodeErrorKind::MissingInput { input: id });
    };
    // Poison propagation (spec D2, GQ2): first blocking input in the
    // node's deterministic input order; `through` always names a
    // FAILED node (propagated through poisoned intermediaries).
    // A read no live operation defines is the reader's own refusal
    // (D10): a deleted operation leaves its readers unresolved, and a
    // selection's or a pose definition's readers when it was what they
    // read.
    if let Some((slot, read, gone)) = node
        .operand_rows()
        .into_iter()
        .find_map(|(slot, read)| Some((slot, read, doc.unresolved_read(read)?)))
    {
        let piece = doc.var(gone).and_then(|held| held.def().pose2()?.piece());
        // A named source whose body is gone is what a person wrote at
        // the seat, and the body has no name left to say it by.
        let named = |var: &crate::VarId| doc.source(*var).is_some() && doc.var_name(*var).is_some();
        let kind = match piece {
            Some(piece) => NodeErrorKind::AxisPiece {
                piece: piece.clone(),
            },
            None => NodeErrorKind::UnresolvedRead {
                slot,
                var: Some(read).filter(named).unwrap_or(gone),
            },
        };
        return fail(bracket, kind);
    }
    let stands = match upstream_stands(doc, (id, node), results) {
        Ok(stands) => stands,
        Err(NodeStanding::NotInDocument { node: input }) => {
            return fail(bracket, NodeErrorKind::MissingInput { input });
        }
        Err(NodeStanding::Failed { node: through } | NodeStanding::Poisoned { through, .. }) => {
            return Ok(NodeStep {
                result: NodeResult::Poisoned { through },
                reused: false,
                written: None,
            });
        }
        Err(NodeStanding::Members { .. }) => {
            unreachable!("`stand_in` reads a family as what stands")
        }
        Err(NodeStanding::NotAsked { .. }) => {
            unreachable!("a run schedules what each of its nodes reads")
        }
    };
    // Slot evaluation — the (node, slot) context door (PR 1's banked
    // NonFiniteResult obligation lands here). TWICE, through the one
    // door: at the evaluation scalar, which is what the op runs on,
    // and at the document's nominal, which is what the f64-pinned
    // readers decide from and therefore what the content key owes
    // them (`tag::slot`). A nominal that refuses refuses the NODE, in
    // the shape a lane refusal already has: no reader of that nominal
    // could have read it either.
    let slot_values = match slots::eval_slots(doc, node, env) {
        Ok(v) => v,
        Err((slot, source)) => return fail(bracket, NodeErrorKind::Expr { slot, source }),
    };
    let nominal_values = match slots::eval_slots(doc, node, op_env.lane.nominal) {
        Ok(v) => v,
        Err((slot, source)) => return fail(bracket, NodeErrorKind::Expr { slot, source }),
    };
    let pose_words = match wire::pose::key_words(doc, node, env, op_env.lane.nominal) {
        Ok(words) => words,
        Err(kind) => return fail(bracket, kind),
    };
    // A node whose reads lie in two spaces relates two coordinate
    // systems, which only a placement does (D10), and refuses before
    // it reads them: decided from the recipe, as the edit door decides
    // it.
    if let Some((a, b)) = doc.space_fault(id) {
        return fail(bracket, NodeErrorKind::SpaceMismatch { a, b });
    }

    // What the keys read of upstream: one entry per READ, in field
    // order, as the operation it reads and the port (D10; DR-59's
    // class: two outputs of one operation are two inputs, and a key
    // that saw only the operation would serve one half's body for the
    // other), each with the value the read sees of it
    // ([`wire::SeenRead`]), whose keys are the ones hashed. Every
    // operation here has its result (above).
    // The op reads through the same list and no results
    // ([`wire::View`]), so it reads nothing its keys do not hash.
    let beneath = |at| {
        stand_in(results.get(&at), at, || NodeStanding::NotInDocument {
            node: at,
        })
        .ok()
    };
    let reads = wire::seen_reads(id, node, doc, &stands, &beneath, &slot_values, env);

    // A program that does not resolve, each of its loops read on its own.
    // Made aside, as the replays of them are: a trace step's pen walk
    // decides, and the refusal decided none of these.
    let unresolved = |program: &crate::ProfileProgram,
                      traces: Option<&crate::trace::Traces<'_, f64>>,
                      kind: &NodeErrorKind| {
        let loops = geom_core::k_stats::sealed(|| {
            program.resolve_each_loop_with(op_env.lane.nominal, traces, doc)
        })
        .dropped_under("F83");
        wire::StepsRefused::unresolved(kind.clone(), loops, tol)
    };
    // What a refused path wrote, drawn in its place: it stands on no
    // frame.
    let path_written = |refused: wire::StepsRefused| {
        T::is_first_pass(op_env.lane.params, op_env.lane.nominal)
            .then(|| refused.written(None, tol, T::motion_f64).1)
            .flatten()
            .map(Arc::new)
    };

    // What the op reads beyond its inputs and slots, by the node's
    // kind ([`wire::OpInput`]), built here because each part of it
    // feeds the content key or decides ahead of it.
    let input = match node {
        // Profile-program resolution (LIB-SWITCH §4b): program Exprs
        // resolve at f64 because they feed C6 structure selection, which
        // must be lane-identical. Resolved ONCE here; the same values
        // feed the content key (resolved-value convention, §4e) and the
        // op. The lane's own resolution of the same program, at `T`, is
        // below.
        //
        // Then the profile F64 PRECOMPUTE (replay + f64 validation + the
        // naming anchor): C6 structure selection — the successor of the
        // stored f64 bits — made on this node's behalf, so its decisions
        // are the first entries of the node's log: the whole of it at
        // `f64`, whose lane is this pass (`ProfileLane`), and ahead of
        // the op's own replay and validation at every other scalar.
        crate::node::Node::Profile(program) => {
            // A profile drawn on a frame reads its frame and its traced
            // faces at the lane (`wire::trace`), and its first pass reads
            // the faces off the nominal document's evaluation. A step
            // lowering against the pen (`crate::trace`) reads the run's
            // tolerance and band whether the profile is drawn or not.
            let drawn =
                match wire::trace::drawn(doc, &wire::Seats::Reads(&reads), program, env, tol) {
                    Ok(drawn) => drawn,
                    Err(kind) => return fail(bracket, kind),
                };
            let band = match wire::band(tol) {
                Ok(band) => band,
                Err(kind) => return fail(bracket, kind),
            };
            // The first pass reads the nominal document's bodies: this
            // lane's own where it is that evaluation.
            let nominal = T::nominal_results(results, op_env.lane.params, op_env.lane.nominal)
                .or(beside)
                .filter(|_| program.reads_a_trace());
            let nominal_drawn = match nominal {
                Some(nominal) => {
                    let reads =
                        match nominal_reads((id, node), doc, nominal, &nominal_values, op_env) {
                            Ok(reads) => reads,
                            Err(kind) => return fail(bracket, kind),
                        };
                    let seats = wire::Seats::Reads(&reads);
                    match wire::trace::drawn(doc, &seats, program, op_env.lane.nominal, tol) {
                        Ok(drawn) => drawn,
                        Err(kind) => return fail(bracket, kind),
                    }
                }
                None => None,
            };
            let nominal_traces = crate::trace::Traces {
                faces: nominal_drawn.as_ref().map(|d| d.faces.as_slice()),
                records: None,
                tol,
                band,
            };
            let nominal_traces = program.runs_from_the_pen().then_some(nominal_traces);
            let first_pass = T::is_first_pass(op_env.lane.params, op_env.lane.nominal);
            let nominal = op_env.lane.nominal;
            let resolved =
                match program.resolve_with(nominal, nominal, nominal_traces.as_ref(), doc) {
                    Ok(r) => r,
                    Err(fault) => {
                        let kind = resolve_refusal(fault);
                        // The loops that read no failing expression are
                        // drawn in its place.
                        let written = first_pass
                            .then(|| {
                                let on = drawn.as_ref().map(|d| d.on.clone());
                                unresolved(program, nominal_traces.as_ref(), &kind)
                                    .written(on, tol, T::motion_f64)
                                    .1
                            })
                            .flatten();
                        return failed(bracket, kind, written.map(Arc::new));
                    }
                };
            let pre = match wire::prepare_profile(&resolved, &program.ids, tol) {
                Ok(pre) => pre,
                Err(refused) if first_pass => {
                    // What the refused program wrote is drawn in its
                    // place, on the frame it is drawn on.
                    let (kind, written) = refused.written(drawn.map(|d| d.on), tol, T::motion_f64);
                    return failed(bracket, kind, written.map(Arc::new));
                }
                Err(refused) => return fail(bracket, refused.kind),
            };
            // The lane's form: the first pass's validated form where the
            // `f64` lane IS the first pass (`ProfileLane`), and otherwise
            // the SAME program resolved at the lane scalar for the lift's
            // second pass (M10-P PP5), which the op replays and which
            // feeds the content key, so a seeded or widened profile
            // parameter moves the key the way a magnitude slot already
            // does: otherwise two evaluations differing only in a profile
            // seed would hit each other's memo.
            let form = match op_env.lane.pass_one(&pre) {
                Some((first, lines)) => wire::ProfileForm::FirstPass(first.clone(), lines.clone()),
                None => {
                    let lane_traces = crate::trace::Traces {
                        faces: drawn.as_ref().map(|d| d.faces.as_slice()),
                        records: Some(&pre.structure.replay),
                        tol,
                        band,
                    };
                    let lane_traces = program.runs_from_the_pen().then_some(lane_traces);
                    match program.resolve_with(env, nominal, lane_traces.as_ref(), doc) {
                        Ok(r) => wire::ProfileForm::Lane(r),
                        Err(fault) => return fail(bracket, resolve_refusal(fault)),
                    }
                }
            };
            wire::OpInput::Profile {
                program,
                resolved: resolved.loops,
                pre: Box::new(pre),
                form,
                frame: drawn.map(|d| d.on),
            }
        }
        // A path's program resolves and replays as a profile's does
        // (above), as one open chain and with no validation: at the
        // nominal for its structure, then at the lane, guided by that
        // record. It is drawn on no frame, so a step lowering against
        // the pen reads no face.
        crate::node::Node::Path(program) => {
            let band = match wire::band(tol) {
                Ok(band) => band,
                Err(kind) => return fail(bracket, kind),
            };
            let nominal_traces = program.runs_from_the_pen().then_some(crate::trace::Traces {
                faces: None,
                records: None,
                tol,
                band,
            });
            let nominal = op_env.lane.nominal;
            let resolved =
                match program.resolve_with(nominal, nominal, nominal_traces.as_ref(), doc) {
                    Ok(r) => r,
                    Err(fault) => {
                        let kind = resolve_refusal(fault);
                        let refused = unresolved(program, nominal_traces.as_ref(), &kind);
                        return failed(bracket, kind, path_written(refused));
                    }
                };
            let pre = match wire::prepare_path(&resolved, &program.ids, tol) {
                Ok(pre) => pre,
                Err(refused) => {
                    return failed(bracket, refused.kind.clone(), path_written(*refused));
                }
            };
            let form = match op_env.lane.path_pass_one(&pre) {
                Some(first) => wire::PathForm::FirstPass(first.clone()),
                None => {
                    let lane_traces = program.runs_from_the_pen().then_some(crate::trace::Traces {
                        faces: None,
                        records: Some(core::slice::from_ref(&pre.structure)),
                        tol,
                        band,
                    });
                    match program.resolve_with(env, nominal, lane_traces.as_ref(), doc) {
                        Ok(r) => wire::PathForm::Lane(r.loops),
                        Err(fault) => return fail(bracket, resolve_refusal(fault)),
                    }
                }
            };
            wire::OpInput::Path {
                resolved: resolved.loops,
                pre: Box::new(pre),
                form,
            }
        }
        // AN ASSERTION'S EXPRESSIONS (E10): a value claim's value, which
        // is payload, and either claim's bound slots, which
        // `slots::eval_slots` leaves to this arm. They are evaluated exactly once here, under the
        // discipline `slots` states and for the same reason: these
        // values feed BOTH the content key and the op, so a parameter
        // edit under a bound moves the key rather than serving a stale
        // memo. The value reads what the measures under it computed in
        // this run (`measure::observe`): it is the one read of a
        // measured value, and the environment every construction reads
        // holds none.
        crate::node::Node::Assertion(claim) => {
            let reads = crate::node::claim_reads(doc, claim);
            let mut values = Vec::with_capacity(reads.len());
            for (index, &(var, dim)) in reads.iter().enumerate() {
                let read = measure::observe(doc, env, results, var, dim).map_err(|refusal| {
                    match refusal {
                        // A bound is a slot, and is named so.
                        measure::ObservedRefusal::Expr(source) => match claim {
                            crate::measure::Claim::Clearance { bounds, .. } => {
                                let Some(&(slot, _)) = bounds.rows().get(index) else {
                                    unreachable!("one read per bound row, in row order")
                                };
                                NodeErrorKind::Expr { slot, source }
                            }
                            crate::measure::Claim::LeastDraft { .. } => NodeErrorKind::Expr {
                                slot: SlotId::LeastDraft,
                                source,
                            },
                            crate::measure::Claim::Releases { .. } => {
                                unreachable!("a release evaluates no expression")
                            }
                            crate::measure::Claim::Value { .. } if index == 0 => {
                                NodeErrorKind::PayloadExpr {
                                    what: "the assertion's value",
                                    source,
                                }
                            }
                            crate::measure::Claim::Value { .. } => NodeErrorKind::Expr {
                                slot: SlotId::Bound,
                                source,
                            },
                        },
                        // Every measure under the value is upstream of
                        // this node, and a failed one poisoned it above.
                        measure::ObservedRefusal::Measure(standing) => {
                            NodeErrorKind::MissingInput {
                                input: standing.node(),
                            }
                        }
                    }
                });
                match read {
                    Ok(value) => values.push(value),
                    Err(kind) => return fail(bracket, kind),
                }
            }
            let payload = Payload { values };
            match claim {
                crate::measure::Claim::Value { relation, .. } => {
                    let [(_, value_dim), (_, bound_dim)] = reads[..] else {
                        unreachable!("a value claim reads its value and its bound")
                    };
                    wire::OpInput::Assertion {
                        relation: *relation,
                        dims: (value_dim, bound_dim),
                        payload,
                    }
                }
                crate::measure::Claim::Clearance { .. } => {
                    wire::OpInput::Clearance { node, payload }
                }
                crate::measure::Claim::Releases { .. }
                | crate::measure::Claim::LeastDraft { .. } => {
                    wire::OpInput::Mould { node, payload }
                }
            }
        }
        _ => wire::OpInput::Other(node),
    };

    // The node's scope reads the records of what its reads see, before
    // anything below decides.
    read_records(reads.list(), &stands);
    let content_key = content_key(
        node,
        &crate::param_source::definitions_of(doc),
        &|var| doc.selection(var),
        &slot_values,
        &nominal_values,
        input.payload(),
        pose_words.as_deref(),
        input.resolved_program(),
        input.lane_program(),
        reads.list(),
        doc.witness(id),
        tol,
    );
    let content_key = members::member_key(content_key, at);
    let rows = wire::memberless_rows(doc, node, &reads, (&slot_values, env));
    let content_key = rows_key(content_key, &rows);
    let naming_key = naming_key(content_key, reads.list());
    // A clearance verdict that read the `f64` rebuild is this run's only
    // where this run's rebuild reads the same at its two sides
    // (`clearance::RebuildRead`): the lane's keys hold neither the
    // rebuild's point nor what it built there. One that read none is
    // served as any value. At the symbolic scalar a key already holds
    // the expression, so there this is a second hold; the drive's store
    // keys a clearance by its box (`store::ReadSets`).
    //
    // Memo (spec D4 + #95 disposition 2): a content-key match
    // certifies the GEOMETRY; whole-value reuse additionally requires
    // the naming key (names embed node ids the content key excludes).
    // On a content hit with a naming miss the op RE-RUNS whole: the
    // emission handoffs are dropped after naming, so the naming half
    // is not separably re-derivable — and D9 makes the re-run's
    // geometry bit-identical, so re-running IS "reuse the geometry,
    // re-derive the names", spelled honestly.
    //
    // `prior` is of THIS document: `evaluate_at_descent` drops a
    // foreign one before the schedule is built (DI3), so this lookup
    // cannot serve a coincidental id collision from another document.
    let stood = |v: &NodeValue<T>| match (&input, rebuild_read(v)) {
        (wire::OpInput::Clearance { .. }, Some(hold)) => match hold {
            crate::clearance::RebuildHold::Stood(read) => op_env
                .lane
                .witness
                .is_some_and(|w| w.read(read.sides).as_ref() == Some(read)),
            crate::clearance::RebuildHold::Unkeyed => false,
        },
        _ => true,
    };
    let held = match prior {
        NodePrior::None => None,
        NodePrior::Held(..) => prior
            .each()
            .filter(|v| stood(v))
            .find(|v| v.content_key == content_key && v.naming_key == naming_key)
            .map(|v| NodeResult::Ok(v.clone())),
        NodePrior::Store(store, box_) => match store.take(id, content_key, naming_key, box_) {
            store::Taken::Held(result) => Some(*result),
            store::Taken::Pending(pending) => {
                *claim = Some(KeepsIn::Store(pending));
                None
            }
        },
        NodePrior::Kept(over, wake) => {
            let part = (parts::instantiated(doc, id))
                .map(|part| op_env.parts.get(&part, tol).map(|row| row.refused))
                .transpose();
            match part {
                // Why a part does not stand is this run's resolver's word,
                // which no key holds.
                Err(_) => None,
                Ok(part) => {
                    let keys = (content_key, naming_key);
                    match over.ask((id, at), keys, part, stood, (op_env.looks, wake)) {
                        kept::Asked::Held(result) => Some(result),
                        kept::Asked::Start(starts) => {
                            *claim = starts.map(KeepsIn::Kept);
                            None
                        }
                        kept::Asked::Wait(on) => return Err(Unsettled::Waits(on)),
                    }
                }
            }
        }
    };
    if let Some(result) = held {
        // The profile's f64 precompute ran inside this frame, and the
        // served result's log opens with the same decisions. A
        // `Verdict` is (predicate, sign), and the inputs the content
        // key fixes — the resolved program and the tolerance — are
        // exactly what the precompute decides from, so D9 makes the two
        // sequences equal, at every scalar.
        // The served result IS the record, so the fresh frame is
        // finished and dropped rather than spliced in, and its scope
        // closes with the served record (`geom_core::sym::serve`). The
        // prefix identity is a kernel bug's re-derivation: no input
        // reaches it while the keys fix what the precompute decides
        // from.
        let fresh = bracket.finish();
        match &result {
            NodeResult::Ok(v) => {
                debug_assert!(
                    v.verdicts.starts_with(&fresh.verdicts)
                        && v.escalations.starts_with(&fresh.escalations)
                        && v.marks.starts_with(&fresh.marks),
                    "a memo hit's pre-key decisions differ from the reused log's prefix"
                );
                geom_core::sym::serve(&v.sym);
            }
            NodeResult::Failed(e) => {
                debug_assert!(
                    e.verdicts.starts_with(&fresh.verdicts)
                        && e.escalations.starts_with(&fresh.escalations)
                        && e.marks.starts_with(&fresh.marks),
                    "a served refusal's pre-key decisions differ from its record's prefix"
                );
                geom_core::sym::serve(&e.sym);
            }
            NodeResult::Members(_) | NodeResult::Poisoned { .. } => {
                unreachable!(
                    "a node's served result is a value or a refusal: a family is built in each run"
                )
            }
        }
        return Ok(NodeStep {
            result,
            reused: true,
            written: None,
        });
    }

    if op_env.looks {
        drop(bracket.finish());
        return Err(Unsettled::Works);
    }

    // The op's decisions — kernel predicates and N2 discriminators
    // alike, definite or escalated — follow the pre-key ones in the
    // frame opened above, which closes once the op returns.
    let op = wire::run_op(id, &input, doc, &reads, &slot_values, op_env, tol);
    let recorded = bracket.finish();
    let escalations = Arc::new(recorded.escalations);
    Ok(match op {
        Ok(out) => NodeStep {
            result: NodeResult::Ok({
                out.assert_cites_listed();
                NodeValue {
                    payload: out.payload,
                    outputs: out.outputs.into(),
                    carry: out.carry,
                    coincidences: out.coincidences,
                    unread: out.unread,
                    added: out.added,
                    motion: out.motion,
                    need: out.need,
                    family: None,
                    verdicts: Arc::new(recorded.verdicts),
                    escalations,
                    marks: Arc::new(recorded.marks),
                    witness: WitnessSlot {},
                    content_key,
                    naming_key,
                    sym: Arc::default(),
                    whole: Arc::default(),
                }
            }),
            reused: false,
            written: None,
        },
        // The failure carries what the op escalated on its way to it:
        // the frame is the node's whether or not the op built.
        Err(kind) => NodeStep {
            result: NodeResult::Failed(NodeError {
                node: id,
                kind,
                escalations,
                verdicts: Arc::new(recorded.verdicts),
                marks: Arc::new(recorded.marks),
                sym: Arc::default(),
                keys: Some((content_key, naming_key)),
            }),
            reused: false,
            written: None,
        },
    })
}

/// **The content key's structural tags, declared by vocabulary.**
///
/// A content key is a stream of `u64` words, and the memo serves an
/// entry to a node exactly when the two streams agree. A tag separates
/// alternatives only at the grammar position where it is read, so what
/// keeps a memo from serving another node's geometry is injectivity
/// WITHIN each vocabulary read at one position — never one number
/// space for the whole key. Node tag `5` (an extrude) and target tag
/// `5` (a point) are different words of different vocabularies; `43`
/// is retired in the target vocabulary and live in the blend payload's.
///
/// **The rule, stated once:** within a vocabulary an existing number
/// never changes meaning and a retired number is never reused; across
/// vocabularies numbers are unrelated. Keys are process-internal and
/// never persisted, so a number costs a memo invalidation and no
/// schema — the rule guards against a collision inside one run, never
/// a stored value.
///
/// Every vocabulary has one of three declared shapes, each with a
/// census that iterates its whole row set (`tag_vocabulary_tests`):
///
/// - a group below — named consts and an `ALL`, one per grammar
///   position, both projected from one `tag_groups!` declaration so
///   neither can fall behind the other, censused together over
///   `GROUPS`;
/// - a function of a closed enum — [`verb_content_tag`] over
///   `VerbKind::ALL`, [`verb_tag`] over `profile::Verb::ALL`,
///   [`arc_mode_tag`] over `ArcMode::ALL`, [`seg_content_tag`] over
///   `SegTag::ALL`, and
///   [`winding_tag`], [`side_tag`], [`target_tag`] over a local closed
///   list that an exhaustive match forces to name every variant (their
///   enums are `crates/profile`'s and carry no `ALL`) — each with its
///   own injectivity row;
/// - the node-kind match in [`content_key`], a function of `Node` with
///   no payload-free mirror to iterate, censused by source text between
///   its `NODE-KIND-VOCABULARY` sentinels
///   (`node_kind_vocabulary_is_injective`), and covering that match
///   alone.
///
/// **Disposition of the inline matches.** A few small vocabularies are
/// written as an exhaustive `match` that maps an enum's variants to
/// literals at the site — a constraint's kind and a value's coordinate
/// (`tag::constraint_kind`, `tag::value_coord`), a name's entity kind, a side verdict, a qualifier, a cap end, a meridian end and a
/// rim support (`names/role.rs`), a tube's window (`node.rs`), an
/// assertion's relation and a measure primitive (`measure.rs`), a
/// dimension (`expr.rs`). Each is total by exhaustiveness — a variant
/// the enum gains breaks the compile at the site — and its two-to-four
/// arms are read at one position under a word this file does census,
/// so a collision would have to be typed into the arms themselves. They
/// stay matches because their enums are DOCM's, M10's or unowned and
/// carry no `ALL` to iterate; the day one gains an `ALL`, its map
/// becomes a function with a row here, as `content_tag` has.
mod tag {
    /// Declares each group's words and its retired numbers, and
    /// projects the group's `ALL`, its `RETIRED` and the census roster
    /// `GROUPS` from the same declaration, so a word declared is a word
    /// censused and a number retired is a number no group can reclaim.
    macro_rules! tag_groups {
        ($( $(#[$gm:meta])* $group:ident $(retires [ $($ret:literal),* $(,)? ])? {
            $( $(#[$cm:meta])* $name:ident = $val:literal ),* $(,)?
        } )*) => {
            $(
                $(#[$gm])*
                pub(crate) mod $group {
                    $( $(#[$cm])* pub(crate) const $name: u8 = $val; )*
                    /// Every word of this group, in declaration order —
                    /// the row set its census iterates.
                    #[allow(dead_code, reason = "the census's row set, read by the test module")]
                    pub(crate) const ALL: &[u8] = &[$( $name ),*];
                    /// Every number this group has RETIRED: written by
                    /// some earlier version of the key with a meaning
                    /// this group no longer has, and therefore dead
                    /// here for good. Declared beside the live words so
                    /// the census reads both from one place.
                    #[allow(dead_code, reason = "the census's row set, read by the test module")]
                    pub(crate) const RETIRED: &[u8] = &[$( $( $ret ),* )?];
                }
            )*
            /// Every group, by name, with its live and its retired
            /// words, for the census — projected from the declarations,
            /// so a group declared is a group censused.
            #[allow(dead_code, reason = "the census's roster, read by the test module")]
            pub(crate) const GROUPS: &[(&str, &[u8], &[u8])] =
                &[$( (stringify!($group), $group::ALL, $group::RETIRED) ),*];
        };
    }

    tag_groups! {
        /// The first word of every content key: the key format
        /// version. It bumps whenever an existing node's stream would
        /// otherwise keep its bytes while its meaning moved — a channel
        /// an existing node kind writes into, or a change that could
        /// let two different nodes share a stream — so no memo entry
        /// from a pre-bump process is reused by a post-bump one. A
        /// channel no existing node reaches is additive and exempt.
        /// Keys are process-internal and never persisted, so a bump
        /// costs one whole-memo invalidation and no migration.
        format {
            /// v26: a mate writes whether it holds a sense, and a plane,
            /// axis or direction mate its sense before its orientation; a
            /// point or a frame mate writes no orientation.
            /// v25: a read's upstream key is the key of the value the
            /// read sees (`wire::seen_reads`): the member its index
            /// picks, or the family where it takes it whole, where it
            /// was the value standing in the reader's results; and a
            /// clearance writes, after each read's port, whether the
            /// read picks a member and that member's place.
            /// v24: an extrude's depth is signed, so a negative depth's
            /// stream is a pocket's tool where it was a refusal. v23: a
            /// slide beside a mate whose direction is oblique in
            /// the source's own coordinates runs along its carried axis's
            /// part in what the mate leaves, and a value may slide along
            /// the mated direction or a read direction, or spin about a
            /// read axis (`value_coord`'s `SLIDE`, `SLIDE_ALONG` and
            /// `SPIN_ABOUT`). v22: a mate writes its orientation, by where the copy's
            /// `x` and `z` lie, and a spin beside a mate fixing a
            /// direction is its own word (`value_coord::SPIN`), the turn
            /// about the target's own direction. v21: a placement copies
            /// one source, a read of one piece of a copy is a pick, keyed
            /// by its path, and the assemble is a node. v20: a mate
            /// writes no class, nor does an interface crossing. v19: a
            /// value names no mate, and a spin's word is the
            /// axis it turns about; a mate's `to` is a pose read, with
            /// no target word and no world read. v18: a placement reads the space it places into, which
            /// it does not key (its copy's value is its source moved by
            /// its bundle, whichever space names it), beside a bundle
            /// that pins it, and a construction defines its space
            /// beside its body. v17: a scalar writes the fraction of a turn its
            /// definition is (`slot`'s `TURNS`), and a value whether
            /// its number is written as the constant zero
            /// (`value_form`). v16: a value writes whether it names a mate before the
            /// mate's id, and a spin about the target's own axis is a
            /// coordinate. (v15: an extrude no longer writes a side, and
            /// a tube reads no frame. v14: a mate writes its class and its target's word, a
            /// world read its arms and roles; the solved pose and the
            /// parts a face frame resolves against are no longer keyed,
            /// the fold being a function of the keyed reads. v13: a
            /// pose read writes the role it reads through, a node's
            /// read of an output through one included. v12: a
            /// blend, a shell, a face frame and a measure write
            /// the names of the selections they read, the measure each
            /// reference's names (none for a whole body) where it wrote
            /// its sites' places. v11: a measure writes one primitive
            /// and the place of each reference's site among its
            /// upstream keys; an assertion's payload is its value and
            /// its bound. v10:
            /// each read feeds the port it reads beside its operation's
            /// key (D10), one entry per read rather than one per
            /// operation. v9: an extrude writes its side. v8: a mate
            /// frame writes its arm word before its payload, and a mate
            /// writes the parts its face frames resolve against.)
            VERSION = 26,
        }
        /// The first word of every naming key: the naming-key domain,
        /// which keeps a naming key's stream apart from a content key's.
        naming {
            DOMAIN = 3,
        }
        /// The word before an optional datum — a solved placement, a
        /// witness, an alignment length, a clocking angle, a profile's
        /// resolved program — so that a `None` cannot alias a `Some`
        /// whose payload happens to be empty (a witness with no bytes,
        /// a loop list of length zero): the payload's presence is a
        /// word of its own, read before the payload.
        presence {
            ABSENT = 0,
            PRESENT = 1,
        }
        /// **The words of the pose definitions a node reads** (D10),
        /// written after its payload expressions and only by a node
        /// reading one, so no other node's key moves. Per such operand:
        /// `READ` and the operand's place among the node's reads, the
        /// role it reads through ([`pose_role`]), then the read's tree
        /// — `OUTPUT` for an operation's output (whose key and port the
        /// upstream list carries), `SELECTION` and its names, or
        /// `DEFINITION`, the arm ([`pose_arm`]), a face's chart's
        /// orientation as two [`signed_axis`] words (where its `x` and
        /// `z` lie), each read's role and tree in field order, then each scalar's value and its
        /// nominal under [`slot`]'s `NOMINAL`; `SOURCE` for a source of a
        /// member ([`crate::VarDef::Source`]), its number of indices and
        /// each index's value, or for a read of a picked piece
        /// ([`crate::VarDef::Pick`]) no indices, its path's length and
        /// the path; `LINE` for a line of a profile, and its
        /// arm ([`line_arm`]).
        pose {
            READ = 1,
            OUTPUT = 2,
            SELECTION = 3,
            DEFINITION = 4,
            SOURCE = 5,
            LINE = 6,
        }
        /// The line of its profile a revolve turns about
        /// ([`crate::Pose2Def`]), after `LINE`: one of the profile's own
        /// axes moved, whose numbers are slots, or the line along a
        /// piece, with the piece's written loop and step, its role and
        /// its member; `GONE` for a piece whose step the profile no
        /// longer holds.
        line_arm {
            X = 1,
            Y = 2,
            ALONG = 3,
            GONE = 4,
        }
        /// A pose definition's arm ([`crate::pose::PoseDef`]).
        pose_arm retires [4, 8, 9] {
            PLANE = 1,
            AXIS = 2,
            POINT = 3,
            THROUGH = 5,
            FLIP = 7,
            CARRIED = 10,
            SLIDE = 11,
            SPIN = 12,
            FACE_CHART = 13,
            FLAG = 14,
            CUT = 15,
            PIVOT = 16,
            PIVOT_AT = 17,
        }
        /// The role a pose read reads through
        /// ([`crate::pose::PoseRole`]), a plain read's included.
        pose_role {
            PLAIN = 1,
            X = 2,
            Y = 3,
            Z = 4,
            ORIGIN = 5,
            XY = 6,
            YZ = 7,
            ZX = 8,
            NORMAL = 9,
            DIRECTION = 10,
            PIVOT_AXIS = 11,
            PIVOT_POINT = 12,
            FLAG_PLANE = 13,
            FLAG_LINE = 14,
        }
        /// A union's or an intersect's argument form: a family read
        /// whole, or reads spelled.
        bodies {
            FAMILY = 1,
            SPELLED = 2,
        }
        /// The word before a node's indexed reads ([`crate::BodyRead`]),
        /// written only by a node holding one, so a node of plain reads
        /// keeps its stream; then each indexed read's place among the
        /// node's body seats and its number of indices. The index
        /// values are slots, fed with the slot values. `LEFT_OUT` is the
        /// word before the keys its splices leave out
        /// ([`crate::Spell::left_out`]), as sparely: each splice's place,
        /// its number of keys and each key's number of indices. A splice
        /// that carries an index is a row of its family, which its number
        /// of indices says: fewer than the family's own.
        /// `ROWS` is the word before what the family's key cannot say of a
        /// row with no member in it ([`super::rows_key`]).
        index {
            READS = 1,
            LEFT_OUT = 2,
            ROWS = 3,
        }
        /// The word of an extrude that states a slide
        /// ([`super::slots::states_no_slide`]), written only by one: its
        /// walls are read for a lean, though the slide come to zero.
        slide {
            STATED = 1,
        }
        /// The mode of a shell's opening ([`topo::OpeningMode`]), written
        /// only by an opened one.
        opening_mode {
            FLAT = 1,
            SQUARE = 2,
            MITRED = 3,
        }
        /// A family's members ([`super::members`]): a member's key is
        /// its operation's at one value of its indices, then `AT` and
        /// each index and value; a family's is `FAMILY`, then each
        /// member's.
        member {
            AT = 1,
            FAMILY = 2,
        }
        /// What a constraint states: a mate or a value
        /// ([`crate::mate::ConstraintKind`]).
        constraint_kind {
            MATE = 1,
            VALUE = 2,
            // 3 was the retired world pin's.
        }
        /// Which freedom a value sets ([`crate::mate::Coord`]).
        value_coord {
            SLIDE_X = 1,
            SLIDE_Y = 2,
            SLIDE_Z = 3,
            // 4 was the retired spin about a named mate's direction.
            SPIN_X = 5,
            SPIN_Y = 6,
            SPIN_Z = 7,
            SPIN = 8,
            SLIDE = 9,
            SLIDE_ALONG = 10,
            SPIN_ABOUT = 11,
        }
        /// A mate's sense ([`crate::mate::MateSense`]).
        sense {
            SAME = 1,
            OPPOSED = 2,
        }
        /// Where an orientation puts one of the copy's axes
        /// ([`crate::mate::SignedAxis`]), written for its `x` and its
        /// `z`.
        signed_axis {
            PLUS_X = 1,
            MINUS_X = 2,
            PLUS_Y = 3,
            MINUS_Y = 4,
            PLUS_Z = 5,
            MINUS_Z = 6,
        }
        /// **The word before a slot's NOMINAL — the one home of why a
        /// key holds one, and of every exception.** It is written
        /// after that slot's bits at the evaluation scalar, and it
        /// carries the slot's expression evaluated at the evaluation's
        /// nominal environment — [`super::wire::LaneEnv::nominal`],
        /// whose doc says what that environment is.
        ///
        /// **Why the key owes it.** The nominal's readers are listed
        /// at [`super::wire::LaneEnv::nominal`], and each decides what
        /// a lane value IS: the frame read is what a profile's first
        /// pass is assembled on, and where a frame's refused direction
        /// refuses the profile, and the program resolutions are what
        /// the key already holds as a stream. A key that fixed only the
        /// lane bits would leave the frame read's input unfixed, and
        /// the memo would serve a profile built over another nominal's
        /// frame.
        ///
        /// **What the word means per lane.** At f64 under no box, or
        /// under a box whose axes are all zero-width and zero-offset,
        /// it repeats the lane bits; under a degenerate box at a
        /// NON-zero offset — the one f64 boxes admit — the lane value
        /// is `nominal + offset` and this word is the only thing that
        /// keys the nominal apart. At `Dual64` it repeats the value
        /// half, the seed riding the tangent. At `Interval` it is the
        /// input the bounds do not determine at all: a nominal edit
        /// under a compensating box moves the nominal while leaving
        /// `(lo, hi, dec)` equal.
        ///
        /// **The exceptions, all of them.**
        ///
        /// * A COUNT slot writes no nominal word. [`crate::expr::eval_count`]
        ///   reads the document's exact `Count` binding at every
        ///   scalar and [`crate::analysis::var_env_over`] widens
        ///   only `Continuous` parameters, so a count's lane word IS
        ///   its nominal.
        /// * A `Profile` node has no slots here at all — its program
        ///   expressions resolve in their own stage
        ///   ([`super::slots::eval_slots`] exempts the node) — and
        ///   needs none: the resolved stream it feeds is resolved in
        ///   this same environment, so the nominal is already in its
        ///   key.
        /// * The measurement vocabulary's PAYLOAD expressions
        ///   (`Measure`, `Assertion`), and a clearance's bound slots,
        ///   which the assertion's arm evaluates beside them
        ///   ([`super::slots::eval_slots`] exempts the node), write no
        ///   nominal word. They are
        ///   read only by their own node's op at the evaluation
        ///   scalar, so no f64-pinned reader has an input for the key
        ///   to owe. The day a pre-pass reads a measured bound at
        ///   f64, they join this rule.
        ///
        /// **There is no word for a refused nominal.** A slot whose
        /// expression does not evaluate at the nominal refuses the
        /// NODE, typed, at the same door its lane refusal goes
        /// through — no reader of that nominal could have read it
        /// either, so a value keyed on "the nominal is unreadable"
        /// would be a value no reader can produce.
        ///
        /// **`TURNS`**, written after the nominal of every scalar (a
        /// slot's, a pose definition's), then a [`presence`] word and,
        /// when present, the reduced fraction of a turn the scalar's
        /// definition is ([`crate::expr::VarEnv::turns`]). The rotations
        /// read their sine and cosine off that fraction, so two
        /// spellings of one angle's bits (`turn/4`, a typed `π/2 rad`)
        /// evaluate apart and key apart.
        slot {
            NOMINAL = 1,
            TURNS = 2,
        }
        /// Whether a value's number is written as the constant zero,
        /// which is what decides the identity bundle
        /// ([`crate::mate::solve::identity_bundle`]): a typed `0 mm`
        /// keys apart from the constant `0`.
        value_form {
            ZERO = 1,
            NUMBER = 2,
        }
        /// The words that structure a profile node's program payload,
        /// read where a loop or a stream may end. **Every LOOP list
        /// and every STEP list is length-prefixed**: the resolved
        /// stream is its presence word ([`presence`]) and, when
        /// present, the loop count, then per loop `LOOP_START`, the
        /// loop's step count and its steps; the step ids; where the
        /// kernel loops were written, when that is not each its own
        /// index drawn once, `WRITTEN`, the kernel loop count, then per
        /// kernel loop its written loop, its member's length and
        /// `(index, value)` pairs, and its steps' count and written
        /// steps; the lane stream, when the
        /// lift's second pass ran, is `LANE`, the loop count, then per
        /// loop `LOOP_START`, the loop's scalar count and its scalars,
        /// each under `LANE_SCALAR`; then, per authored radius of every
        /// loop in program order while the profile edge's radius is
        /// flow-bearing, `CARRIER_RADIUS` and the radius expression.
        ///
        /// The counts are what make a loop boundary a SINGLE
        /// vocabulary: a reader that has consumed a loop's declared
        /// step count is at a loop boundary or at the end of the list
        /// it counted, never at a word it must tell apart from the
        /// verb vocabulary ([`super::verb_tag`]). Three words of this
        /// group are live verb tags too, which is the class the counts
        /// cover: `LANE` and `Cusp` (`41`), `CARRIER_RADIUS` and
        /// `EllipseTo` (`45`), `WRITTEN` and `Ellipse` (`46`).
        /// `LANE_SCALAR` shares its `42` with a retired verb alone. At
        /// `LANE` the vocabulary is single a second way too,
        /// independently of the counts: a `Cusp` cannot end a loop, its tip being
        /// directed-incoming with no closing verb accepting it, so the
        /// word after a `Cusp` is always a verb tag and never
        /// `LOOP_START`.
        ///
        /// **The carrier-radius entries are a list with no count**, and
        /// they are the exception the sentence above is worded around.
        /// Each is `CARRIER_RADIUS` and then a lowered expression whose
        /// own bytes are length-prefixed
        /// ([`crate::param_source::feed_content_key`]), so a reader
        /// finishing one entry is at the next `CARRIER_RADIUS` or at
        /// the end of the payload — the same END position the optional
        /// `LANE` section stops at, where the next word is the
        /// upstream-key count, `1` for a profile since its plane is its
        /// one input, and neither `41` nor `45`.
        ///
        /// `0` is RETIRED here: it was this group's absent-program
        /// marker, and the resolved stream's presence is
        /// [`presence`]'s word now, so a loop count of `0` cannot
        /// alias it.
        program retires [0] {
            LOOP_START = 1,
            LANE = 41,
            LANE_SCALAR = 42,
            CARRIER_RADIUS = 45,
            WRITTEN = 46,
        }
        /// The word before one payload token inside a resolved step: a
        /// continuous argument's f64 bits under `FLOAT`, a structural
        /// count under `COUNT` — (tag, payload) throughout, so
        /// structure can never alias float data. Which coordinate a leg's
        /// end keeps is a word alone, before the coordinate's own `FLOAT`.
        step {
            FLOAT = 2,
            COUNT = 3,
            COORDINATE_X = 4,
            COORDINATE_Y = 5,
        }
        /// A step's target, where a verb carries one: the entry
        /// vertex, an authored point (followed by its coordinates), or
        /// the entry vertex with the seam's tangent joint declared.
        /// `43` held a retired second declaration and stays dead in
        /// this vocabulary (its `retired` list).
        target retires [43] {
            START = 4,
            POINT = 5,
            START_ARRIVING = 44,
        }
        /// A written direction, where a target carries one: an angle, or
        /// a ray by its components, each followed by its numbers; read
        /// through [`super::direction_tag`].
        direction {
            ANGLE = 1,
            TOWARD = 2,
        }
        /// An arc's winding, where an arc mode carries one; read
        /// through [`super::winding_tag`].
        winding {
            CCW = 6,
            CW = 7,
        }
        /// Which side a `fillet_one` leaves along, and which it arrives
        /// on, each before its data. Where the arrival ends is a
        /// [`target`] word.
        fillet_side {
            AHEAD = 1,
            ARC = 2,
            ALONG = 3,
            ENDS_AT = 4,
            CENTER = 5,
            RADIUS = 6,
            VIA = 7,
        }
        /// An arc's side, where an arc mode carries one; read through
        /// [`super::side_tag`].
        side {
            LEFT = 36,
            RIGHT = 37,
        }
        /// What may follow a one-scalar verb's name list (a blend's
        /// canonical selection, a shell's open faces): the lowered
        /// expression of its flow-bearing size slot, or nothing. One
        /// word for every verb `feed_scalar_join` feeds.
        scalar_join {
            FLOW_EXPR = 43,
        }
    }
}

/// **The content-key tag of a MIGRATED verb** — the memoization
/// commitment, held where memoization lives, matching on the kernel's
/// own name for the verb.
///
/// The kernel says nothing about content keys; this crate says nothing
/// about what a verb IS. What connects them is one exhaustive match
/// over [`verbs::VerbKind`], so a variant added to the vocabulary
/// breaks this file at compile rather than defaulting to a tag that
/// already means something else.
///
/// **`Option`, because a verb in the vocabulary need not be a verb the
/// document can author.** A content key is a function of a `Node`, so a
/// kernel-only verb has no tag — and the honest shape for that is a
/// declared `None` rather than a missing arm, which is what lets the
/// tag censuses stay exhaustive over the vocabulary while measuring
/// only the rows that are really in the node-kind vocabulary.
///
/// **The numbers are the ones that were already here** and they do not
/// move: they are the tags [`content_key`]'s match wrote inline before
/// the vocabulary had a home, and `verb_content_tags_are_the_committed
/// _numbers` pins each of them. Keys are process-internal and never
/// persist, so a tag costs a memo invalidation and no schema — but an
/// EXISTING tag must never be reused for a new meaning, which is the
/// rule every vocabulary in the key runs on ([`tag`]).
///
/// It takes the payload-free [`verbs::VerbKind`] rather than a verb
/// payload because a content key is computed BEFORE the node's
/// selection has resolved to arena keys or its slot to a scalar: at
/// this point in evaluation there is no verb value to match on, only
/// the verb's name — which is exactly what the tag is a function of.
/// The boolean's NAME carries its op (`VerbKind::Boolean(op)`): union,
/// intersect and subtract are three operations sharing one payload
/// shape, and the node-kind vocabulary has kept them apart since v1, so the
/// three rows below are three names — not payload leaking into the
/// tag, and not a new structural word in the key (the op feeds nothing
/// elsewhere, exactly as before).
fn verb_content_tag(kind: verbs::VerbKind) -> Option<u8> {
    match kind {
        verbs::VerbKind::Fillet => Some(17),
        verbs::VerbKind::Chamfer => Some(24),
        verbs::VerbKind::Extrude => Some(5),
        verbs::VerbKind::Revolve => Some(6),
        verbs::VerbKind::Boolean(topo::BooleanOp::Union) => Some(8),
        verbs::VerbKind::Boolean(topo::BooleanOp::Intersect) => Some(9),
        verbs::VerbKind::Boolean(topo::BooleanOp::Subtract) => Some(10),
        verbs::VerbKind::Split => Some(7),
        // Appended, never a reused tag: the shell took the next free
        // number after the projection node's pair (33/34) when its
        // document node landed. The `Option` stays although every verb
        // now declares a number: "no tag" remains an answer the
        // vocabulary can give for a kernel-only verb, and the censuses
        // below stay total over `VerbKind::ALL` by reading this row
        // rather than a list of their own.
        verbs::VerbKind::Shell => Some(35),
        verbs::VerbKind::Draft => Some(48),
    }
}

/// **[`verb_content_tag`] for a verb a `Node` really builds.**
///
/// Every call site is an arm of the node match below, and each names a
/// verb the document layer authors — all of which declare a tag. The
/// answer this cannot use is the kernel-only one, which is a WIRING
/// mistake rather than a value: a kernel-only verb given a node arm
/// must be loud here rather than keyed under a fallback number,
/// because a silently wrong content tag is how a memo serves another
/// node's geometry. An existing tag never gains a meaning and a
/// retired one is never reused — the rule every vocabulary in the key
/// runs on.
// The narrow `expect`: the alternative is a fallback tag, which is the
// one failure this space cannot survive.
#[allow(clippy::expect_used)]
fn document_verb_tag(kind: verbs::VerbKind) -> u8 {
    verb_content_tag(kind).expect("a verb a Node builds declares a content tag")
}

/// The content key (spec D4): op kind, structural params, evaluated
/// expression values AS BITS **and each of them again at the
/// document's nominal f64** (the rule at [`tag::slot`]), upstream keys
/// — plus the ambient
/// tolerance (ε, k), which parameterizes every decision the kernel
/// ops make, and a leading format version. M4 PR 4: the node's
/// recorded witness datum (if any) is an input too — `solution
/// (constraints, params, witness)` is pure in exactly those three
/// (W5), so a witness change must move the key (v1 evaluation does
/// not read the witness, so the recompute reproduces identical
/// results — W4's "semantically invisible", honestly re-derived
/// rather than assumed).
// The arguments past the node are all INPUTS to the key, which is the
// one thing a content key is allowed to grow: the environment every
// same slots at the document's nominal, the lift's lane-resolved
// program, and an assertion's payload-expression values — the same
// input the slot values are, arriving by a second route because an
// assertion's value and bound are not slots.
#[allow(clippy::too_many_arguments)]
fn content_key<'d, T>(
    node: &crate::node::Node<ProfileProgram>,
    defs: crate::param_source::Definitions<'_, '_>,
    selections: &dyn Fn(crate::VarId) -> Option<&'d crate::var::Select>,
    slot_values: &slots::SlotValues<T>,
    nominal_values: &slots::SlotValues<f64>,
    payload_values: Option<&Payload<T>>,
    pose_words: Option<&[wire::pose::PoseWord<T>]>,
    resolved_program: Option<wire::KeyedProgram<'_>>,
    lane_program: Option<&[Vec<profile::Step<T>>]>,
    reads: &[wire::SeenRead<'_, T>],
    witness: Option<&crate::witness::WitnessDatum>,
    tol: Tol,
) -> ContentKey
where
    T: Decide + ContentBits + topo::AtRestPolicy,
{
    use crate::node::Node;
    let mut h = KeyHasher::new();
    // The format version first — the rule for bumping it is at
    // `tag::format::VERSION`. It is written before the node
    // discriminant, so a bump moves every key in the document, which is
    // what a format version is for.
    h.write_tag(tag::format::VERSION);
    let tol = tol.get();
    h.write_f64_bits(tol.eps);
    h.write_f64_bits(tol.k);
    // NODE-KIND-VOCABULARY BEGIN — the sentinels
    // `node_kind_vocabulary_is_injective` reads. Every number between here and
    // the END sentinel is a word of the node-kind vocabulary, whether it
    // is written inline or comes back from `verb_content_tag`, and that
    // census covers this match and nothing else: every other vocabulary
    // in the key is declared in `tag` or as an enum function with its
    // own census (`tag`'s doc), so a tag written outside these lines is
    // a different vocabulary, not a gap. Do not move a node-kind tag out
    // of these lines without teaching that test where it went.
    let kind = match node {
        // 1, 2 and 3 are retired (`RETIRED_NODE_KIND_TAGS`).
        Node::Profile(_) => 4,
        // The numbers are not written here either, and they are the
        // ones that were: a migrated verb's tag is a function of the
        // KERNEL's name for it, so 5, 6 and 7 move to
        // `verb_content_tag` unchanged. A tag that MOVED would
        // invalidate nothing on disk (keys are process-internal) and
        // would still be wrong — an existing tag never gains a new
        // meaning, and never loses its old one either.
        Node::Extrude { .. } => document_verb_tag(verbs::VerbKind::Extrude),
        Node::Revolve { .. } => document_verb_tag(verbs::VerbKind::Revolve),
        Node::Split { .. } => document_verb_tag(verbs::VerbKind::Split),
        // The number is not written here: a migrated verb's tag is a
        // function of the KERNEL's name for it, the regularized
        // difference (`VerbKind::Boolean(Subtract)`).
        Node::Subtract { .. } => {
            document_verb_tag(verbs::VerbKind::Boolean(topo::BooleanOp::Subtract))
        }
        // 11, 12, 13, 14 and 19 are retired (`RETIRED_NODE_KIND_TAGS`).
        // New node kinds take fresh words — keys are process-internal
        // (never persisted), so growth is free, but an EXISTING tag
        // must never be reused for a new meaning.
        // 15 is retired (`RETIRED_NODE_KIND_TAGS`).
        Node::Loft { .. } => 41,
        // 16 is retired (`RETIRED_NODE_KIND_TAGS`) with the stationed
        // sweep it tagged.
        Node::Sweep { .. } => 46,
        // A fresh word: a path and a profile of one program are
        // different values.
        Node::Path(_) => 47,
        // The number is not written here: a migrated verb's tag is a
        // function of the KERNEL's name for it, so it comes out of
        // `verb_content_tag`.
        Node::Fillet { .. } => document_verb_tag(verbs::VerbKind::Fillet),
        Node::InstantiatePart { .. } => 18,
        // 20, 21 and 22 are retired (`RETIRED_NODE_KIND_TAGS`).
        // A chamfer and a fillet of the same size on the same edges are
        // different geometry, so they must not share a key. Same home
        // as the fillet's, for the same reason.
        Node::Chamfer { .. } => document_verb_tag(verbs::VerbKind::Chamfer),
        // Fresh words — an existing one must never be reused for a
        // new meaning, and 24 is the chamfer's.
        Node::Measure { .. } => 25,
        Node::Assertion(_) => 26,
        // 27 is retired (`RETIRED_NODE_KIND_TAGS`).
        // Two tags, not one: a solid tube and a hollow tube of the same
        // radii are different artifacts, and sharing a tag would let
        // one's memo serve the other.
        Node::Tube { .. } => 28,
        Node::HollowTube { .. } => 29,
        // 30 was the in-plane axis datum's, which a revolve's own
        // axis line replaced: a retired tag is never reused.
        // The union's tag, and the intersect's fresh word. The member
        // list itself is not written here — members are input EDGES,
        // and the inputs' own keys carry them in list order below,
        // which is the rule `Loft`'s profiles already run on; whether
        // the argument is a family or spelled is payload, fed below.
        Node::Union { .. } => 31,
        Node::Intersect { .. } => 38,
        // 32 and 34 are retired (`RETIRED_NODE_KIND_TAGS`); 33 with the
        // split-half selection it tagged, and not reused.
        // The shell's tag is the seat's, read off the verb vocabulary
        // as the blends' are. A shell and its target of the same slot
        // values are different bodies, so they must not share a key. A
        // new node kind is additive — it writes into no channel an
        // existing node kind reaches — so the format version does not
        // bump for it.
        Node::Shell { .. } => document_verb_tag(verbs::VerbKind::Shell),
        Node::Draft { .. } => document_verb_tag(verbs::VerbKind::Draft),
        // Fresh words: a placement's key is its shapes' upstream keys,
        // its bundle and the pose its bundle solved to; the world's is
        // its tag alone.
        Node::Place { .. } => 40,
        Node::World => 39,
        // A `new_space()` is evaluated nowhere; its word keeps the
        // vocabulary total.
        Node::Space => 42,
        // A fresh word: a mirror and its source are different bodies.
        Node::Mirror { .. } => 43,
        // A fresh word: the assemble keeps its members apart, so it
        // and a union of the same members are different bodies.
        Node::Assemble { .. } => 44,
        // A fresh word: a datum places a frame, no copy.
        Node::Datum { .. } => 45,
    };
    // NODE-KIND-VOCABULARY END
    h.write_tag(kind);
    // Structural payloads beyond the tag — everything a node carries
    // that its SLOTS do not express, and that two nodes of one tag can
    // differ in. The match is EXHAUSTIVE on purpose: a future variant
    // whose recipe payload lives outside its slots must be fed here or
    // the compile breaks. It cannot default to "tag plus slots" and
    // hash identically to a node that differs in that payload — a memo
    // hit would then serve another node's geometry, which is not
    // hypothetical (see S4: two steps once shared a content-key tag,
    // and a reviewer caught it rather than a type).
    // Every arm NAMES its variant's fields, with `_` for each one that
    // is a slot (fed below) or an input edge (carried by the upstream
    // keys), and no arm writes `{ .. }`: a rest pattern would let a
    // field added to a variant compile unfed, which is how an extrude's
    // side once stayed out of this key while the match still read as
    // exhaustive.
    // The tag match above is exhaustive for the same reason; the two
    // halves of one key had different answers to that until now.
    match node {
        // A path's program feeds as a profile's: it is the same payload,
        // resolved and replayed the same way.
        Node::Profile(program) | Node::Path(program) => {
            // LIB-SWITCH §4e: the program's structural payload feeds
            // as (tag, payload) tokens — per loop a LoopStart tag and
            // per RESOLVED step the verb
            // tag + structural tags + the resolved-at-f64 bit pattern
            // of each continuous arg (the same resolved-value
            // convention node slots use). Derived segment floats LEFT
            // the key (V3); display units never enter it (D7). Any
            // edit that can change segments changes the key: structure
            // via tags, Exprs and params via resolved bits, ε above.
            // The plane's twelve placement floats LEFT this key when
            // the plane became a node: it is an input now, so its own
            // content key is already folded in above with every other
            // upstream key, and writing it here too would be the same
            // fact hashed twice — with the two copies free to disagree
            // the day a frame's own key changes shape.
            // Present by eval_node's stage order (profiles resolve
            // before keying); the presence word keeps an (impossible)
            // absent-program key distinct from any real program's key
            // rather than aliasing an empty loop list, which the loop
            // count alone could not do. The structural words are the
            // profile-payload vocabulary's (`tag::program`), where the
            // length-prefixing rule is stated.
            match resolved_program.map(|(resolved, _)| resolved) {
                Some(resolved) => {
                    h.write_tag(tag::presence::PRESENT);
                    h.write_u64(resolved.len() as u64);
                    for steps in resolved {
                        h.write_tag(tag::program::LOOP_START);
                        h.write_u64(steps.len() as u64);
                        for step in steps {
                            feed_step(&mut h, step);
                        }
                    }
                }
                None => h.write_tag(tag::presence::ABSENT),
            }
            // The steps' minted ids: what every name a sweep over this
            // profile publishes spells (N1), so two programs that
            // replay alike but carry different ids — one step
            // re-authored in place of another — are two keys, and a
            // memo hit cannot serve one's names for the other's.
            h.write_u64(program.ids.len() as u64);
            for ids in &program.ids {
                h.write_u64(ids.len() as u64);
                for id in ids {
                    h.write_id(id.0);
                }
            }
            // Where each kernel loop was written, wherever that is not
            // the kernel loop's own index drawn once: two programs whose
            // blocks resolve to the same loops under the same ids in
            // another order (`each k {L1} L2` and `L1 each k {L2}`) name
            // their pieces apart, so they are two keys. `WRITTEN` opens
            // it, so a program with no block keys as it always has.
            if let Some((_, Some(written))) = resolved_program
                && !written.is_identity()
            {
                h.write_tag(tag::program::WRITTEN);
                h.write_u64(written.loops().len() as u64);
                for at in written.loops() {
                    h.write_u64(u64::from(at.loop_()));
                    h.write_u64(at.member().len() as u64);
                    for &(index, value) in at.member() {
                        h.write_id(index.0);
                        h.write_u64(u64::from(value));
                    }
                    h.write_u64(at.steps().len() as u64);
                    for &step in at.steps() {
                        h.write_u64(u64::from(step));
                    }
                    // What a letter's outline is named by.
                    if let Some((letter, segments)) = at.letter_sides() {
                        h.write_u64(letter.chars.len() as u64);
                        for id in &letter.chars {
                            h.write_id(id.0);
                        }
                        h.write_u64(u64::from(letter.glyph));
                        h.write_u64(u64::from(letter.contour));
                        for &segment in segments {
                            h.write_u64(u64::from(segment));
                        }
                    }
                }
            }
            // The f64 stream above IS the structure identity and stays
            // in the key unconditionally, lane-independent as ever.
            // What follows is the lane's own geometry, and only when
            // the second pass computed any: `LANE` opens it, so a
            // pinned evaluation's key is that one word away from what
            // it has always been and cannot alias a lifted one's.
            if let Some(lane) = lane_program {
                h.write_tag(tag::program::LANE);
                h.write_u64(lane.len() as u64);
                for steps in lane {
                    h.write_tag(tag::program::LOOP_START);
                    h.write_u64(steps.len() as u64);
                    for step in steps {
                        feed_lane_step(&mut h, step);
                    }
                }
            }
            // A profile edge's RADIUS EXPRESSION, when a migrated verb
            // declares that operand-carried scalar into a stored field
            // (SEAT-7, key format v5). The stream above carries the
            // radius's VALUE, at f64 bits, which is what the geometry
            // is a function of; what it cannot carry is the spelling,
            // and the spelling is now an input to the BODY a downstream
            // sweep mints — the wall's field source is the lowered
            // expression. So a value-preserving re-spelling (`r` for
            // `0.125`) must move this key, or the sweep's memo would
            // serve a body whose token names an expression the document
            // no longer holds. Exactly the blend's rule (`feed_scalar_join`,
            // v4) at the node that HOLDS the expression rather than the
            // node that attaches it: the sweep's key folds this one in
            // as an upstream key already, so writing it here covers
            // every consumer at once.
            //
            // The rule is read off the declaration, never per node: the
            // moment no verb declares the profile edge's radius into a
            // field, nothing is written and the keys are the v4 ones.
            //
            // **What is fed is the PROGRAM's answer, and the attach's
            // is a subset of it.** This feed has no record of the
            // evaluation in hand — it runs before one exists — so it
            // asks `LoopEntry::step_radii`, which reads the program
            // alone and answers EVERY radius argument it authors. The
            // attach asks `ProfileProgram::segment_radii`, which
            // additionally reads the replay's record of which segment
            // each of those radii drew, and answers only where an arc
            // was drawn. That inclusion is the whole
            // guard, and it is the direction that cannot go stale: a
            // spelling can be keyed and not attached, which costs a
            // memo hit and nothing else, and cannot be attached without
            // having been keyed, which is what would serve a wall whose
            // token names an expression the document no longer holds.
            // It stays true of a THIRD per-edge scalar someone adds
            // later only while that scalar's two doors keep the same
            // relation, which is why each says so at its own end.
            //
            // **How wide this is, stated rather than implied.** Three
            // separate breadths, none of which moves a VALUE — keys are
            // process-internal and never persisted (spec D3), so what
            // widens here is memo hit rate and nothing else.
            //
            // 1. The predicate is GLOBAL. `operand_flow_bearing` asks
            //    the whole vocabulary, not this document, so the word is
            //    written for every profile that authors a radius
            //    anywhere in every document — one that no sweep ever
            //    consumes included.
            // 2. Keys FOLD upstream keys, so a radius
            //    re-spelled invalidates the whole downstream subtree,
            //    not only its sweeps: a loft, a section or a boolean
            //    over that profile re-runs too, and none of them
            //    attaches anything.
            // 3. The format-version bump moves every key in the
            //    document, sweeps or not, once.
            //
            // A narrower guard is constructible — per document (does
            // any node consume this profile through a sweep?) or per
            // consumer (write the tag at the sweep instead of the
            // profile) — and is not worth its cost. Per consumer is the
            // one that would fix (2), and `content_key` has no document
            // handle with which to reach a sweep's operand payload, so
            // it means threading one through the whole key surface for
            // a hit-rate gain on a re-spelling edit, which is rare by
            // construction (a value-preserving edit is a deliberate
            // rewrite, not a drag). Per document costs a reachability
            // walk per profile node per key. Both trade a real
            // invariant — the rule read off the declaration alone — for
            // an unmeasured saving.
            if crate::param_source::operand_flow_bearing(verbs::FlowSource::ProfileEdge(
                verbs::EdgeScalar::Radius,
            )) {
                for lp in &program.loops {
                    // Every radius the loop authors, in program-step
                    // order: a carrier form's one, a chain's per
                    // radius-bearing ARGUMENT — a fused step's two or
                    // three all enter. The loop shapes are not
                    // distinguished here
                    // because the question is not per loop — it is
                    // "which spellings of this program can reach a
                    // stored field", and a chain's arc radii reach the
                    // walls its arcs sweep exactly as a carrier's does.
                    for (_, &var) in lp.step_radii() {
                        // Opened by its word in the profile-payload
                        // vocabulary (`tag::program`).
                        h.write_tag(tag::program::CARRIER_RADIUS);
                        crate::param_source::feed_var(&mut h, defs, var);
                    }
                }
            }
        }
        // ASM-2A D-1/D-2: WHICH document (id + pin — the pin IS the
        // referenced content, so nothing about the part needs hashing
        // here) and WHERE it sits. Where it sits is read off other
        // nodes — its constraints' targets, the parameters its
        // constraints read — which is exactly why it must feed the key:
        // a parameter driving a target moves this node's value and
        // nothing else about the node changes.
        // The INTERFACE RECORD feeds the
        // key too (ASM-R2b D-4 discharging ASM-4's hook obligation):
        // it is inhabited now, it is on-wire data, and evaluation
        // re-verifies the crossings it holds — so a crossing edit
        // must move this node's value rather than hit the memo on the
        // pre-edit answer.
        // A placement's target holds nothing: its copy is the same
        // value in any space, so the key does not read it.
        Node::InstantiatePart {
            doc_ref,
            interface,
            target: _,
            constraints,
        } => {
            feed_doc_ref(&mut h, doc_ref);
            // Its bundle: the fold is a function of what this feeds and
            // of the reads its upstream keys carry, so a constraint
            // edit, or a parameter a pose reads, moves the key.
            feed_bundle(&mut h, defs, constraints);
            h.write_u64(interface.crossings.len() as u64);
            for crossing in &interface.crossings {
                let crate::node::InterfaceCrossing::Mate { outer, inner } = crossing;
                feed_stable_name(&mut h, outer);
                feed_stable_name(&mut h, inner);
            }
        }
        // A placement's source is an input edge; its bundle feeds here.
        Node::Place {
            source: _,
            target: _,
            constraints,
        } => feed_bundle(&mut h, defs, constraints),
        Node::Datum {
            target: _,
            constraints,
        } => feed_bundle(&mut h, defs, constraints),
        Node::World | Node::Space => {}
        // The operands and the members are input edges; a list's shape
        // is not.
        Node::Subtract {
            from: _,
            tool: list,
        }
        | Node::Union { members: list }
        | Node::Intersect { members: list }
        | Node::Assemble { members: list } => {
            h.write_tag(match list {
                crate::Bodies::Family(_) => tag::bodies::FAMILY,
                crate::Bodies::Spelled(_) => tag::bodies::SPELLED,
            });
        }
        // A blend's SELECTION is recipe payload, not a slot: two
        // blends of the same size on different edges are different
        // nodes (M6-5). Canonical order (the construction doors) is
        // what makes this a set hash rather than an order hash.
        //
        // Its size slot's EXPRESSION is an input too, when the verb's
        // declared flow lands that parameter in a stored field: the
        // minted body then carries the expression's lowered identity
        // in its field rows, so two spellings of one value are two
        // different bodies and must not serve each other from the
        // memo (SEAT-6, key format v4). The fillet's radius is
        // flow-bearing; the chamfer's setback reaches no field and
        // feeds nothing — the rule is read off the declaration rather
        // than written per verb.
        Node::Fillet {
            radius: _,
            selection,
        } => {
            feed_scalar_join(
                &mut h,
                node,
                defs,
                selected(selections, *selection),
                crate::verbs::blend::FILLET_SLOTS,
            );
        }
        Node::Chamfer {
            distance: _,
            selection,
        } => {
            feed_scalar_join(
                &mut h,
                node,
                defs,
                selected(selections, *selection),
                crate::verbs::blend::CHAMFER_SLOTS,
            );
        }
        // A closed shell feeds no name, and an opened one its names, at
        // least one, and then its mode.
        //
        // The open list feeds IN ORDER, because the order is meaning:
        // the first designated face of a chart carries the rim, so two
        // shells naming the same faces in different orders mint
        // different names and must not serve each other from the memo.
        // The order feeds across DISTINCT charts too, where it carries
        // no rim — a harmless over-discrimination (two memo entries for
        // one body), accepted over a feed that would have to know
        // which faces share a chart. The thickness slot's expression
        // feeds only if the verb's declared flow lands it in a stored
        // field — read off the declaration, exactly as the blends'.
        Node::Shell { thickness: _, open } => {
            feed_scalar_join(
                &mut h,
                node,
                defs,
                open.opening()
                    .map_or(&[], |opening| selected(selections, opening.faces)),
                crate::verbs::shell::SHELL_SLOTS,
            );
            if let Some(opening) = open.opening() {
                h.write_tag(match opening.mode {
                    topo::OpeningMode::Flat => tag::opening_mode::FLAT,
                    topo::OpeningMode::Square => tag::opening_mode::SQUARE,
                    topo::OpeningMode::Mitred => tag::opening_mode::MITRED,
                });
            }
        }
        // The walls, as the shell's open faces; the plane and the pull
        // are pose reads, fed as a split's tool is.
        Node::Draft {
            walls,
            neutral: _,
            pull: _,
            angle: _,
        } => {
            feed_scalar_join(
                &mut h,
                node,
                defs,
                selected(selections, *walls),
                crate::verbs::draft::DRAFT_SLOTS,
            );
        }
        // A measure's PRIMITIVE is payload; its two references are
        // reads, whose bodies the upstream keys carry in argument order,
        // and a reference that is a selection feeds its name, as a
        // blend's selection does. No body is fed by id (D8): two
        // measures differing only in which of two equal bodies they read
        // are one content and two names, which the naming key tells
        // apart.
        Node::Measure { primitive } => {
            use crate::measure::MeasurePrimitive as P;
            h.write_tag(match primitive {
                P::Distance { .. } => 1,
                P::Angle { .. } => 2,
                P::Gap { .. } => 3,
                // Tag 4 was a retired primitive's: a content-key tag is
                // an identity, so it retired with it and is not reused.
                P::Solids { .. } => 5,
                P::Diameter { .. } => 6,
            });
            for &r in primitive.refs() {
                let names = selected(selections, r);
                h.write_u64(names.len() as u64);
                for name in names {
                    feed_stable_name(&mut h, name);
                }
            }
        }
        // The RELATION is payload. The value's and the bound's evaluated
        // values are fed below; the measures under the value are upstream, so their
        // own keys carry them.
        Node::Assertion(crate::measure::Claim::Value {
            value: _,
            bound: _,
            relation,
        }) => h.write_tag(match relation {
            crate::measure::AssertionRelation::AtLeast => 1,
            crate::measure::AssertionRelation::AtMost => 2,
            crate::measure::AssertionRelation::Equal => 3,
        }),
        // A clearance's BOUND SHAPE is payload, its bounds' values are
        // fed below, and its seats are reads, keyed as a measure's are:
        // by their bodies upstream and by the names a selection feeds.
        Node::Assertion(crate::measure::Claim::Clearance { a, b, bounds }) => {
            use crate::measure::ClearanceBounds as B;
            h.write_tag(match bounds {
                B::AtLeast(_) => 4,
                B::AtMost(_) => 5,
                B::Equal(_) => 6,
                B::Within { .. } => 7,
            });
            for r in [a, b] {
                let names = selected(selections, *r);
                h.write_u64(names.len() as u64);
                for name in names {
                    feed_stable_name(&mut h, name);
                }
            }
        }
        // A claim about a mould: its pull is keyed with the poses, its
        // angle's value is fed below, and its body is a read. A least
        // draft of a whole body and one of a selection are told apart
        // here, so that a selection of nothing is not every face.
        Node::Assertion(crate::measure::Claim::Releases { body: _, pull: _ }) => h.write_tag(8),
        Node::Assertion(crate::measure::Claim::LeastDraft {
            faces,
            pull: _,
            angle: _,
        }) => match selections(*faces) {
            None => h.write_tag(9),
            Some(select) => {
                h.write_tag(10);
                h.write_u64(select.names.len() as u64);
                for name in &select.names {
                    feed_stable_name(&mut h, name);
                }
            }
        },
        // A tube's WINDOW VARIANT is recipe payload, not a slot: which
        // variant it is decides whether the node has window slots at
        // all, so re-authoring a full ring into an arc must move the
        // key by more than the arrival of two slot values. Fed as a
        // tag for both kinds — the two share this payload exactly as
        // they share the slots it governs.
        Node::Tube {
            major_radius: _,
            window,
            minor_radius: _,
        }
        | Node::HollowTube {
            major_radius: _,
            window,
            minor_radius: _,
            wall: _,
        } => {
            h.write_tag(match window {
                crate::node::TubeWindow::Full => 0,
                crate::node::TubeWindow::Arc { t0: _, t1: _ } => 1,
            });
        }
        // A station's moves are slots, fed below; what each one moves
        // along or about is not, so it is written here.
        // The sections' minted ids: what the loft's names spell (N1),
        // so two lofts alike but for which sections are which are two
        // keys.
        Node::Loft {
            first: _,
            first_id,
            then,
            matching,
            v_degree: _,
        } => {
            // The match: its fractions are slots, fed below, and the pieces
            // its struts end on are not.
            match matching {
                crate::LoftMatch::InOrder => h.write_tag(0),
                crate::LoftMatch::Struts(struts) => {
                    h.write_tag(1);
                    h.write_u64(struts.len() as u64);
                    for strut in struts {
                        match strut.id {
                            Some(id) => {
                                h.write_tag(1);
                                h.write_id(id.0);
                            }
                            None => h.write_tag(0),
                        }
                        h.write_u64(strut.ends.len() as u64);
                        for end in &strut.ends {
                            h.write_tag(match end {
                                crate::LoftStrutEnd::Vertex { .. } => 0,
                                crate::LoftStrutEnd::Along { .. } => 1,
                            });
                            feed_drawn_piece(&mut h, end.piece());
                        }
                    }
                }
                crate::LoftMatch::Wrap => h.write_tag(2),
            }
            // Each section's id, `None` (an unminted section, which no
            // document holds) keyed apart from every id.
            let mut section_id = |id: &Option<crate::SectionId>| match id {
                Some(id) => {
                    h.write_tag(1);
                    h.write_id(id.0);
                }
                None => h.write_tag(0),
            };
            section_id(first_id);
            for section in then {
                section_id(&section.id);
            }
            h.write_u64(then.len() as u64);
            for section in then {
                h.write_u64(section.station.len() as u64);
                for m in &section.station {
                    let (tag, axis) = match m {
                        crate::node::StationMove::Slide { along, by: _ } => (0, along),
                        crate::node::StationMove::Spin { about, by: _ } => (1, about),
                    };
                    h.write_tag(tag);
                    h.write_tag(match axis {
                        crate::Axis3::X => 0,
                        crate::Axis3::Y => 1,
                        crate::Axis3::Z => 2,
                    });
                }
            }
        }
        // The form of the motion, how a screw's section stands to its axis
        // and what says how far it goes: which numbers the slots are.
        Node::Sweep { section: _, motion } => {
            use crate::node::{ScrewExtent, ScrewStance, SweepMotion};
            h.write_tag(match motion {
                SweepMotion::Path { .. } => 0,
                SweepMotion::Screw { stance, .. } => match stance {
                    ScrewStance::Beside { .. } => 1,
                    ScrewStance::Around { .. } => 2,
                    ScrewStance::Across { .. } => 3,
                },
            });
            if let SweepMotion::Screw { extent, .. } = motion {
                h.write_tag(match extent {
                    ScrewExtent::Turns(_) => 0,
                    ScrewExtent::Length(_) => 1,
                });
            }
        }
        // Fully expressed by tag plus slots: their whole recipe payload
        // is either an input edge (excluded from the key by design — the
        // inputs' own keys carry it) or a slot expression, fed below. The
        // line a revolve turns about is a pose word.
        Node::Extrude {
            profile: _,
            distance: _,
            slide,
        } => {
            let nominal = [crate::SketchAxis::X, crate::SketchAxis::Y]
                .map(|axis| slots::scalar(nominal_values, SlotId::Slide(axis)));
            if !slots::states_no_slide(slide, defs, nominal) {
                h.write_tag(tag::slide::STATED);
            }
        }
        Node::Revolve {
            profile: _,
            axis: _,
            angle: _,
        }
        | Node::Split { target: _, tool: _ }
        | Node::Mirror { body: _, plane: _ } => {}
    }
    // A picked read's path is among the pose words
    // (`wire::pose::key_words`), which go over every operand.
    let indexed: Vec<(usize, usize)> = node
        .body_reads()
        .into_iter()
        .enumerate()
        .filter(|(_, (_, read))| read.is_indexed())
        .map(|(place, (_, read))| (place, read.at.len()))
        .collect();
    if !indexed.is_empty() {
        h.write_tag(tag::index::READS);
        h.write_u64(indexed.len() as u64);
        for (place, rank) in indexed {
            h.write_u64(place as u64);
            h.write_u64(rank as u64);
        }
    }
    // Which reads leave members out, and how many of what rank: the keys
    // themselves are slot values, fed below.
    let less: Vec<(usize, &[Vec<crate::VarId>])> = node
        .body_reads()
        .into_iter()
        .enumerate()
        .filter_map(|(place, (seat, _))| Some((place, node.family_read(seat)?)))
        .filter(|(_, less)| !less.is_empty())
        .collect();
    if !less.is_empty() {
        h.write_tag(tag::index::LEFT_OUT);
        h.write_u64(less.len() as u64);
        for (place, keys) in less {
            h.write_u64(place as u64);
            h.write_u64(keys.len() as u64);
            for key in keys {
                h.write_u64(key.len() as u64);
            }
        }
    }
    // Evaluated slot values, in the node's deterministic slot order,
    // each followed by its NOMINAL — the rule, its exceptions and why
    // the key owes it are at [`tag::slot`]. The two lists come from
    // ONE door ([`slots::eval_slots`]) at two environments, so they
    // are the same slots in the same order and zip pairwise; the
    // slot id is carried into the loop so the pairing is asserted
    // rather than assumed.
    for (i, ((slot, val), (nominal_slot, nominal))) in
        slot_values.iter().zip(nominal_values.iter()).enumerate()
    {
        debug_assert_eq!(slot, nominal_slot, "the two slot lists are one order");
        h.write_u64(i as u64);
        match (val, nominal) {
            (slots::SlotVal::Scalar(v, turns), slots::SlotVal::Scalar(n, nominal_turns)) => {
                debug_assert_eq!(turns, nominal_turns, "one definition, one form");
                v.feed(&mut h);
                h.write_tag(tag::slot::NOMINAL);
                h.write_f64_bits(*n);
                feed_turns(&mut h, *turns);
            }
            // A count feeds no nominal ([`tag::slot`]).
            (slots::SlotVal::Count(c), slots::SlotVal::Count(_)) => h.write_i64(*c),
            (slots::SlotVal::Count(_), slots::SlotVal::Scalar(..))
            | (slots::SlotVal::Scalar(..), slots::SlotVal::Count(_)) => unreachable!(
                "slot {slot:?} evaluated as a count at one environment and a scalar at the \
                 other, though `slots::eval_rows` decides the kind off `SlotId::is_structural` \
                 alone"
            ),
        }
    }
    // An assertion's evaluated expressions, in `Claim::exprs`
    // order — resolved values, as the slots above are, so a parameter
    // under a measured bound moves the key exactly as one under an
    // extrude's distance does. No nominal rides them, and [`tag::slot`]
    // carries why. Absent (not empty) for every node kind that carries
    // none, so no existing document's key moves by a byte.
    if let Some(payload) = payload_values {
        h.write_u64(payload.values.len() as u64);
        for v in &payload.values {
            v.feed(&mut h);
        }
    }
    // The pose definitions the node reads ([`tag::pose`]): absent for
    // a node reading none, so no other node's key moves by a byte.
    if let Some(words) = pose_words {
        h.write_u64(words.len() as u64);
        for word in words {
            match word {
                wire::pose::PoseWord::Tag(t) => h.write_tag(*t),
                wire::pose::PoseWord::Count(n) => h.write_u64(*n),
                wire::pose::PoseWord::Name(name) => feed_stable_name(&mut h, name),
                wire::pose::PoseWord::Value(v, n, turns) => {
                    v.feed(&mut h);
                    h.write_tag(tag::slot::NOMINAL);
                    h.write_f64_bits(*n);
                    feed_turns(&mut h, *turns);
                }
            }
        }
    }
    // Upstream identity, by CONTENT (never by id — ids are stable
    // labels, content keys are the Merkle links): each read as its
    // operation's key and the port it reads.
    // A clearance reports each seat by its member's place among its
    // family's bodies (`wire::member_place`), which the member's own key
    // does not fix: it moves with the members before it. No other node
    // reads a place, so no other writes one.
    let places = matches!(
        node,
        Node::Assertion(crate::measure::Claim::Clearance { .. })
    );
    h.write_u64(reads.len() as u64);
    for read in reads {
        h.write_key(read.value().content_key());
        feed_port(&mut h, read.port);
        if places {
            match read.place() {
                None => h.write_tag(tag::presence::ABSENT),
                Some(place) => {
                    h.write_tag(tag::presence::PRESENT);
                    h.write_u64(u64::from(place));
                }
            }
        }
    }
    match witness {
        None => h.write_tag(tag::presence::ABSENT),
        Some(w) => {
            h.write_tag(tag::presence::PRESENT);
            h.write_u64(u64::from(w.schema));
            h.write_bytes(&w.bytes);
        }
    }
    h.finish()
}

/// `key`, with whether each row that the node names and no member stands in
/// is there ([`wire::memberless_rows`]); itself where there is no such row.
fn rows_key(key: ContentKey, rows: &[bool]) -> ContentKey {
    if rows.is_empty() {
        return key;
    }
    let mut h = KeyHasher::new();
    h.write_key(key);
    h.write_tag(tag::index::ROWS);
    h.write_u64(rows.len() as u64);
    for &there in rows {
        h.write_tag(if there {
            tag::presence::PRESENT
        } else {
            tag::presence::ABSENT
        });
    }
    h.finish()
}

/// **One read a node's keys feed** (D10): the operation `at` defining
/// the variable read, the port read, and that operation's key.
fn feed_port(h: &mut KeyHasher, port: u8) {
    h.write_tag(tag::presence::PRESENT);
    h.write_u64(u64::from(port));
}

/// The recursive naming key (issue #95 disposition 2; see
/// [`NamingKey`]): the node's own content key plus every read's
/// (operation id, port, naming key), in read order — ids INCLUDED,
/// which is exactly what the content key omits by design (D8).
fn naming_key<T: topo::AtRestPolicy + Decide>(
    content: ContentKey,
    reads: &[wire::SeenRead<'_, T>],
) -> NamingKey {
    let mut h = KeyHasher::new();
    h.write_tag(tag::naming::DOMAIN);
    h.write_key(content);
    h.write_u64(reads.len() as u64);
    for read in reads {
        h.write_id(read.read.0);
        h.write_id(read.at.0);
        feed_port(&mut h, read.port);
        let key = read.value().naming_key().0;
        h.write_u64(key as u64);
        h.write_u64((key >> 64) as u64);
    }
    NamingKey(h.finish().0)
}

/// **What a clearance's verdict read of the `f64` rebuild**, where
/// `value` is a clearance's and its verdict read it
/// ([`crate::clearance::RebuildHold`]).
fn rebuild_read<T: topo::AtRestPolicy + Decide>(
    value: &NodeValue<T>,
) -> Option<&crate::clearance::RebuildHold> {
    match &value.payload {
        ValuePayload::Assertion(crate::measure::AssertionVerdict::Clearance(report)) => {
            report.rebuild_read()
        }
        _ => None,
    }
}

/// The content-key tag of an authoring verb — the ONE place a verb's
/// key identity is chosen, keyed on [`profile::Verb`] rather than on a
/// [`profile::Step`] arm so the choice is a total function of the
/// transition table's own verb census and can be checked as one.
///
/// Two properties, and only one of them is load-bearing. **No two live
/// verbs may share a tag**: verb identity is structure, and a shared
/// tag aliases two programs' digests within a run. **Retired numbers
/// stay dead** — a cheap way to make a re-used number impossible
/// rather than merely unlikely, not a compatibility requirement: keys
/// are process-internal and never persist, so no stored value depends
/// on one. `verb_tags_are_injective` checks both over
/// [`profile::Verb::ALL`].
fn verb_tag(verb: profile::Verb) -> u8 {
    use profile::Verb as V;
    match verb {
        V::Start => 48,
        V::At => 10,
        V::Angle => 12,
        V::Toward => 13,
        V::Tangent => 14,
        V::Cusp => 41,
        V::Turn => 15,
        V::Line => 16,
        V::LineTo => 17,
        V::LineToCoordinate => 47,
        V::ArcTo => 18,
        V::EllipseTo => 45,
        V::ArcOnto => 43,
        V::Fillet => 22,
        V::FarEndTo => 23,
        V::CloseTo => 24,
        V::Circle => 26,
        V::CircleSplit => 27,
        V::FilletArc => 38,
        V::ArcFillet => 39,
        V::ArcFilletArc => 40,
        V::FilletOne => 49,
        V::Ellipse => 46,
        V::Rectangle => 44,
    }
}

/// The tag numbers [`verb_tag`] may not use: retired with the verbs
/// that held them, and dead for good.
#[cfg(test)]
const RETIRED_VERB_TAGS: &[(u8, &str)] = &[
    (11, "AtOn"),
    (19, "ArcVia"),
    (20, "ArcCenter"),
    (21, "TangentArcTo"),
    (25, "CloseToOn"),
    (28, "ArcContinue"),
    (29, "AtToward"),
    (42, "ContinueTo"),
];

/// The tag numbers [`content_key`]'s node-kind match may not use:
/// retired with the node kinds that held them, and dead for good.
#[cfg(test)]
const RETIRED_NODE_KIND_TAGS: &[(u8, &str)] = &[
    (1, "Datum plane"),
    (2, "Datum axis"),
    (3, "Datum point"),
    (11, "Transform"),
    (12, "Linear pattern"),
    (13, "Circular pattern"),
    (14, "Declare"),
    (15, "Loft over sections on datum frames"),
    (16, "Sweep over stations"),
    (19, "Explicit pattern"),
    (20, "Linear placed union"),
    (21, "Circular placed union"),
    (22, "Explicit placed union"),
    (23, "Mate"),
    (27, "Datum frame"),
    (32, "Datum face frame"),
    (34, "Part of a pattern"),
    (36, "Gauge"),
    (37, "PlaceInWorld"),
];

/// The content-key tag of an arc mode — the ONE place a mode's key
/// identity is chosen, keyed on [`profile::ArcMode`] rather than on an
/// [`profile::ArcData`] arm so the choice is a total function of the
/// mode set's own declaration and `arc_mode_tags_are_injective` can
/// check it over [`profile::ArcMode::ALL`]. No two modes may share a
/// tag: two arcs of one radius under different modes are different
/// geometry, and a shared word would alias their programs' digests.
fn arc_mode_tag(mode: profile::ArcMode) -> u8 {
    use profile::ArcMode as M;
    match mode {
        M::Radius => 30,
        M::Bulge => 31,
        M::Via => 32,
        M::Center => 33,
        M::Sweep => 34,
        M::ArcLen => 35,
        M::End => 36,
    }
}

/// The content-key tag of a step's target KIND, whether the target
/// carries a direction or not — the one place the choice is made so
/// `target_tags_are_injective` can check it over
/// `profile::TargetKind::ALL`, the form list projected from the same
/// declaration as the variants.
fn target_tag(kind: profile::TargetKind) -> u8 {
    use profile::TargetKind as K;
    match kind {
        K::Start => tag::target::START,
        K::StartArriving => tag::target::START_ARRIVING,
        K::Point => tag::target::POINT,
    }
}

/// The content-key tag of a direction's form, so that an angle and a ray
/// are not one direction to the key.
fn direction_tag<T: geom_core::Real>(d: &profile::Direction<T>) -> u8 {
    use profile::Direction;
    match d {
        Direction::Angle(_) => tag::direction::ANGLE,
        Direction::Toward { .. } => tag::direction::TOWARD,
    }
}

/// The content-key tag of an arc's winding, checked by
/// `winding_tags_are_injective` over a local closed list.
fn winding_tag(w: profile::ArcSweep) -> u8 {
    use profile::ArcSweep;
    match w {
        ArcSweep::Ccw => tag::winding::CCW,
        ArcSweep::Cw => tag::winding::CW,
    }
}

/// The content-key tag of an arc's side, checked by
/// `side_tags_are_injective` over a local closed list.
fn side_tag(s: profile::ArcSide) -> u8 {
    use profile::ArcSide;
    match s {
        ArcSide::Left => tag::side::LEFT,
        ArcSide::Right => tag::side::RIGHT,
    }
}

/// Feeds one RESOLVED program step into the content key (LIB-SWITCH
/// §4e): verb tag, structural tags (target kind, winding, the
/// `circle_split` count), and each continuous arg's resolved-f64 bits
/// under the float tag — (tag, payload) throughout, so structure can
/// never alias float data (the retired token stream's rule, kept).
///
/// The verb tag is written HERE, from [`verb_tag`]; the match below
/// feeds payloads only. Both are exhaustive over the transition
/// table's vocabulary, so a verb the table gains breaks this file at
/// compile — the loud half of the projection. That a verb the table
/// gains also reaches the DOCUMENT vocabulary is not compile-checked
/// and is a census: `tests/switch_program_vocabulary.rs`.
fn feed_step(h: &mut KeyHasher, step: &profile::Step<f64>) {
    use profile::{
        ArcArrival, ArcData, ArcSide, ArcSweep, DirectedTarget, Direction, FilletFrom, FilletTo,
        LineArrival, Step, Target,
    };
    fn f(h: &mut KeyHasher, v: f64) {
        h.write_tag(tag::step::FLOAT);
        h.write_u64(v.to_bits());
    }
    fn target(h: &mut KeyHasher, t: &Target<f64>) {
        h.write_tag(target_tag(t.kind()));
        if let Target::Point(p) = t {
            f(h, p.x);
            f(h, p.y);
        }
    }
    fn direction(h: &mut KeyHasher, d: Direction<f64>) {
        h.write_tag(direction_tag(&d));
        match d {
            Direction::Angle(theta) => f(h, theta),
            Direction::Toward { dx, dy } => {
                f(h, dx);
                f(h, dy);
            }
        }
    }
    fn winding(h: &mut KeyHasher, w: ArcSweep) {
        h.write_tag(winding_tag(w));
    }
    fn side(h: &mut KeyHasher, s: ArcSide) {
        h.write_tag(side_tag(s));
    }
    // The mode's word comes from `arc_mode_tag`; the match below feeds
    // payloads only, in the mode's field order.
    fn spec(h: &mut KeyHasher, s: &ArcData<f64>) {
        h.write_tag(arc_mode_tag(s.mode()));
        match s {
            ArcData::Radius { r, side: sd } => {
                f(h, *r);
                side(h, *sd);
            }
            ArcData::Bulge { target: t, b } => {
                target(h, t);
                f(h, *b);
            }
            ArcData::Via { q, target: t } => {
                f(h, q.x);
                f(h, q.y);
                target(h, t);
            }
            ArcData::Center {
                c,
                winding: w,
                target: t,
            } => {
                f(h, c.x);
                f(h, c.y);
                winding(h, *w);
                target(h, t);
            }
            ArcData::Sweep { r, side: sd, angle } => {
                f(h, *r);
                side(h, *sd);
                f(h, *angle);
            }
            ArcData::ArcLen { r, side: sd, len } => {
                f(h, *r);
                side(h, *sd);
                f(h, *len);
            }
            ArcData::End { target: t } => target(h, t),
        }
    }
    fn directed(h: &mut KeyHasher, t: &DirectedTarget<f64>) {
        h.write_tag(target_tag(t.kind()));
        if let DirectedTarget::Point { p, .. } = t {
            f(h, p.x);
            f(h, p.y);
        }
        if let Some(dir) = t.dir() {
            direction(h, dir);
        }
    }
    fn arrival(h: &mut KeyHasher, to: &FilletTo<f64>) {
        match to {
            FilletTo::Line(LineArrival::Along { p, dir }) => {
                h.write_tag(tag::fillet_side::ALONG);
                f(h, p.x);
                f(h, p.y);
                direction(h, *dir);
            }
            FilletTo::Line(LineArrival::EndsAt(end)) => {
                h.write_tag(tag::fillet_side::ENDS_AT);
                directed(h, end);
            }
            FilletTo::Arc(ArcArrival::Center {
                c,
                winding: w,
                target: t,
            }) => {
                h.write_tag(tag::fillet_side::CENTER);
                f(h, c.x);
                f(h, c.y);
                winding(h, *w);
                target(h, t);
            }
            FilletTo::Arc(ArcArrival::Radius {
                r,
                side: sd,
                p,
                dir,
            }) => {
                h.write_tag(tag::fillet_side::RADIUS);
                f(h, *r);
                side(h, *sd);
                f(h, p.x);
                f(h, p.y);
                direction(h, *dir);
            }
            FilletTo::Arc(ArcArrival::Via { q, end }) => {
                h.write_tag(tag::fillet_side::VIA);
                f(h, q.x);
                f(h, q.y);
                directed(h, end);
            }
        }
    }
    h.write_tag(verb_tag(step.verb()));
    match step {
        Step::FilletOne(fillet) => {
            match fillet.from() {
                FilletFrom::Ahead => h.write_tag(tag::fillet_side::AHEAD),
                FilletFrom::Arc(sp) => {
                    h.write_tag(tag::fillet_side::ARC);
                    spec(h, &sp);
                }
            }
            f(h, fillet.radius());
            // Which of the two kinds of round it is follows from the sides,
            // which are tagged.
            if let Some(turns) = fillet.turns() {
                side(h, turns);
            }
            arrival(h, &fillet.to());
        }
        Step::Start(p) | Step::At(p) | Step::FarEndTo(p) => {
            f(h, p.x);
            f(h, p.y);
        }
        Step::Angle(theta) => f(h, *theta),
        Step::Toward { dx, dy } => {
            f(h, *dx);
            f(h, *dy);
        }
        Step::Tangent | Step::Cusp | Step::CloseTo => {}
        Step::Turn(delta) => f(h, *delta),
        Step::Line(len) => f(h, *len),
        Step::LineTo(t) => target(h, t),
        Step::ArcOnto(t) => directed(h, t),
        Step::LineToCoordinate { axis, at } => {
            h.write_tag(match axis {
                profile::CoordinateAxis::X => tag::step::COORDINATE_X,
                profile::CoordinateAxis::Y => tag::step::COORDINATE_Y,
            });
            f(h, *at);
        }
        Step::ArcTo(data) => spec(h, data),
        Step::EllipseTo {
            c,
            along,
            factor,
            winding: w,
            target: t,
        } => {
            f(h, c.x);
            f(h, c.y);
            f(h, along.x);
            f(h, along.y);
            f(h, *factor);
            winding(h, *w);
            target(h, t);
        }
        Step::Fillet { radius } => f(h, *radius),
        Step::FilletArc { radius, spec: sp } => {
            f(h, *radius);
            spec(h, sp);
        }
        Step::ArcFillet { spec: sp, radius } => {
            spec(h, sp);
            f(h, *radius);
        }
        Step::ArcFilletArc {
            spec: sp,
            radius,
            spec2,
        } => {
            spec(h, sp);
            f(h, *radius);
            spec(h, spec2);
        }
        Step::Circle { centre, radius } => {
            f(h, centre.x);
            f(h, centre.y);
            f(h, *radius);
        }
        Step::CircleSplit {
            centre,
            radius,
            n,
            phase,
        } => {
            f(h, centre.x);
            f(h, centre.y);
            f(h, *radius);
            // A structural count under its own word — the (tag,
            // payload) discipline holds for every token.
            h.write_tag(tag::step::COUNT);
            h.write_u64(*n as u64);
            f(h, *phase);
        }
        Step::Ellipse {
            centre,
            along,
            a,
            b,
        } => {
            f(h, centre.x);
            f(h, centre.y);
            f(h, along.x);
            f(h, along.y);
            f(h, *a);
            f(h, *b);
        }
        Step::Rectangle {
            centre,
            width,
            height,
        } => {
            f(h, centre.x);
            f(h, centre.y);
            f(h, *width);
            f(h, *height);
        }
    }
}

/// Feeds one LANE-resolved program step's continuous arguments into
/// the content key, through [`ContentBits`] (M10-P PP5).
///
/// Structural tags are deliberately absent: the f64 stream that ran
/// just before this one already carries every verb tag, target kind and
/// winding, and structure is lane-independent by construction — so
/// repeating it here would hash the same facts twice and say nothing.
/// What this adds is exactly what the lane sees and the f64 pass does
/// not: the seed riding a `Dual`'s tangent channel, the width of an
/// `Interval` box. Both channels of a dual feed, which is what makes a
/// seeded memo entry sound rather than aliasing the unseeded one.
///
/// Exhaustive over the step vocabulary for the same reason
/// [`feed_step`] is: a verb the transition table gains must break this
/// file at compile rather than fall silently out of the key.
fn feed_lane_step<T: ContentBits>(h: &mut KeyHasher, step: &profile::Step<T>) {
    use profile::{
        ArcArrival, ArcData, DirectedTarget, Direction, FilletFrom, FilletTo, LineArrival, Step,
        Target,
    };
    fn f<T: ContentBits>(h: &mut KeyHasher, v: &T) {
        h.write_tag(tag::program::LANE_SCALAR);
        v.feed(h);
    }
    fn pt<T: ContentBits>(h: &mut KeyHasher, p: &geom_core::Point2<T>) {
        f(h, &p.x);
        f(h, &p.y);
    }
    fn target<T: ContentBits>(h: &mut KeyHasher, t: &Target<T>) {
        match t {
            // The Start/Point distinction is structural and rides the
            // f64 stream; only a Point's coordinates are lane data. A
            // declared arrival is structural for the same reason.
            Target::Start | Target::StartArriving => {}
            Target::Point(p) => pt(h, p),
        }
    }
    fn spec<T: ContentBits>(h: &mut KeyHasher, s: &ArcData<T>) {
        match s {
            ArcData::Radius { r, .. } => f(h, r),
            ArcData::Bulge { target: t, b } => {
                target(h, t);
                f(h, b);
            }
            ArcData::Via { q, target: t } => {
                pt(h, q);
                target(h, t);
            }
            ArcData::Center { c, target: t, .. } => {
                pt(h, c);
                target(h, t);
            }
            ArcData::Sweep { r, angle, .. } => {
                f(h, r);
                f(h, angle);
            }
            ArcData::ArcLen { r, len, .. } => {
                f(h, r);
                f(h, len);
            }
            ArcData::End { target: t } => target(h, t),
        }
    }
    fn direction<T: ContentBits>(h: &mut KeyHasher, dir: Direction<T>) {
        match dir {
            Direction::Angle(theta) => f(h, &theta),
            Direction::Toward { dx, dy } => {
                f(h, &dx);
                f(h, &dy);
            }
        }
    }
    // Which form a directed target has, and its direction, is structural
    // and rides the f64 stream.
    fn directed<T: ContentBits>(h: &mut KeyHasher, t: &DirectedTarget<T>) {
        if let DirectedTarget::Point { p, .. } = t {
            pt(h, p);
        }
        if let Some(dir) = t.dir() {
            direction(h, dir);
        }
    }
    match step {
        Step::FilletOne(fillet) => {
            if let FilletFrom::Arc(s) = fillet.from() {
                spec(h, &s);
            }
            f(h, &fillet.radius());
            match fillet.to() {
                FilletTo::Line(LineArrival::Along { p, dir }) => {
                    pt(h, &p);
                    direction(h, dir);
                }
                FilletTo::Line(LineArrival::EndsAt(end)) => directed(h, &end),
                FilletTo::Arc(ArcArrival::Center { c, target: t, .. }) => {
                    pt(h, &c);
                    target(h, &t);
                }
                FilletTo::Arc(ArcArrival::Radius { r, p, dir, .. }) => {
                    f(h, &r);
                    pt(h, &p);
                    direction(h, dir);
                }
                FilletTo::Arc(ArcArrival::Via { q, end }) => {
                    pt(h, &q);
                    directed(h, &end);
                }
            }
        }
        Step::Start(p) | Step::At(p) | Step::FarEndTo(p) => pt(h, p),
        Step::Angle(v) | Step::Turn(v) | Step::Line(v) | Step::LineToCoordinate { at: v, .. } => {
            f(h, v)
        }
        Step::Toward { dx, dy } => {
            f(h, dx);
            f(h, dy);
        }
        Step::Tangent | Step::Cusp | Step::CloseTo => {}
        Step::LineTo(t) => target(h, t),
        Step::ArcOnto(t) => directed(h, t),
        Step::ArcTo(s) => spec(h, s),
        Step::EllipseTo {
            c,
            along,
            factor,
            target: t,
            ..
        } => {
            pt(h, c);
            f(h, &along.x);
            f(h, &along.y);
            f(h, factor);
            target(h, t);
        }
        Step::Fillet { radius } => f(h, radius),
        Step::FilletArc { radius, spec: s } => {
            f(h, radius);
            spec(h, s);
        }
        Step::ArcFillet { spec: s, radius } => {
            spec(h, s);
            f(h, radius);
        }
        Step::ArcFilletArc {
            spec: s,
            radius,
            spec2,
        } => {
            spec(h, s);
            f(h, radius);
            spec(h, spec2);
        }
        Step::Circle { centre, radius } => {
            pt(h, centre);
            f(h, radius);
        }
        // `n` is a structural count and rides the f64 stream.
        Step::CircleSplit {
            centre,
            radius,
            phase,
            ..
        } => {
            pt(h, centre);
            f(h, radius);
            f(h, phase);
        }
        Step::Ellipse {
            centre,
            along,
            a,
            b,
        } => {
            pt(h, centre);
            f(h, &along.x);
            f(h, &along.y);
            f(h, a);
            f(h, b);
        }
        Step::Rectangle {
            centre,
            width,
            height,
        } => {
            pt(h, centre);
            f(h, width);
            f(h, height);
        }
    }
}

/// Feeds a document reference: the id's two words, then the content
/// pin's four — what an instantiate node keys its part by, and what a
/// mate's face-based side keys the part it resolves against by.
fn feed_doc_ref(h: &mut KeyHasher, doc_ref: &crate::ident::DocRef) {
    h.write_u64((doc_ref.id.0 >> 64) as u64);
    h.write_u64(doc_ref.id.0 as u64);
    for word in doc_ref.pin.words() {
        h.write_u64(word);
    }
}

/// A scalar's turn form, under [`tag::slot`]'s `TURNS`.
fn feed_turns(h: &mut KeyHasher, turns: Option<crate::expr::Ratio>) {
    h.write_tag(tag::slot::TURNS);
    match turns {
        Some(turns) => {
            h.write_tag(tag::presence::PRESENT);
            h.write_i64(turns.num());
            h.write_u64(turns.den());
        }
        None => h.write_tag(tag::presence::ABSENT),
    }
}

/// **A bundle's key**: each constraint's id and what it says that no
/// other channel keys — its kind, and a value's coordinate and form.
/// The poses it reads are reads, keyed by the node's pose words and its
/// upstream keys.
fn feed_bundle(
    h: &mut KeyHasher,
    defs: crate::param_source::Definitions<'_, '_>,
    constraints: &[crate::mate::Constraint],
) {
    h.write_u64(constraints.len() as u64);
    for c in constraints {
        h.write_u64(u64::from(c.id.0.ordinal()));
        h.write_u64(c.id.0.digest());
        match &c.kind {
            crate::mate::ConstraintKind::Mate(mate) => {
                h.write_tag(tag::constraint_kind::MATE);
                match mate.sensed {
                    None => h.write_tag(tag::presence::ABSENT),
                    Some(sensed) => {
                        h.write_tag(tag::presence::PRESENT);
                        h.write_tag(match sensed.sense {
                            crate::mate::MateSense::Same => tag::sense::SAME,
                            crate::mate::MateSense::Opposed => tag::sense::OPPOSED,
                        });
                        for word in orientation_words(sensed.orient) {
                            h.write_tag(word);
                        }
                    }
                }
            }
            crate::mate::ConstraintKind::Value(value) => {
                use crate::mate::{Coord, TargetAxis};
                h.write_tag(tag::constraint_kind::VALUE);
                h.write_tag(match value.coord {
                    Coord::Slide(None) => tag::value_coord::SLIDE,
                    Coord::Slide(Some(TargetAxis::X)) => tag::value_coord::SLIDE_X,
                    Coord::Slide(Some(TargetAxis::Y)) => tag::value_coord::SLIDE_Y,
                    Coord::Slide(Some(TargetAxis::Z)) => tag::value_coord::SLIDE_Z,
                    Coord::SlideAlong(_) => tag::value_coord::SLIDE_ALONG,
                    Coord::SpinAbout(_) => tag::value_coord::SPIN_ABOUT,
                    Coord::Spin(None) => tag::value_coord::SPIN,
                    Coord::Spin(Some(TargetAxis::X)) => tag::value_coord::SPIN_X,
                    Coord::Spin(Some(TargetAxis::Y)) => tag::value_coord::SPIN_Y,
                    Coord::Spin(Some(TargetAxis::Z)) => tag::value_coord::SPIN_Z,
                });
                h.write_tag(if crate::mate::solve::written_as_zero(defs, value.by) {
                    tag::value_form::ZERO
                } else {
                    tag::value_form::NUMBER
                });
            }
        }
    }
}

/// **An orientation as a content key's two words**: where the frame's
/// `x` and `z` lie, which fix it. A mate's and a face's chart's
/// orientation are keyed by it.
fn orientation_words(orient: crate::Orientation) -> [u8; 2] {
    [axis_word(orient.x()), axis_word(orient.z())]
}

/// A signed axis as a content key's word.
fn axis_word(axis: crate::mate::SignedAxis) -> u8 {
    use crate::mate::SignedAxis;
    match axis {
        SignedAxis::PlusX => tag::signed_axis::PLUS_X,
        SignedAxis::MinusX => tag::signed_axis::MINUS_X,
        SignedAxis::PlusY => tag::signed_axis::PLUS_Y,
        SignedAxis::MinusY => tag::signed_axis::MINUS_Y,
        SignedAxis::PlusZ => tag::signed_axis::PLUS_Z,
        SignedAxis::MinusZ => tag::signed_axis::MINUS_Z,
    }
}

/// The names the selection `var` holds, as a content key feeds them:
/// none for a read that is no selection.
fn selected<'d>(
    selections: &dyn Fn(crate::VarId) -> Option<&'d crate::var::Select>,
    var: crate::VarId,
) -> &'d [StableName] {
    selections(var).map_or(&[], |select| select.names.as_slice())
}

/// **A one-scalar verb's selection and its flow-bearing slot**, fed
/// as the blends and the shell all feed them: the names in the order
/// the selection holds them (sorted for edges, designation order for
/// faces), then the slot's EXPRESSION under `FLOW_EXPR` when the
/// verb's declared flow lands it in a stored field (`content_key`'s
/// arms).
fn feed_scalar_join(
    h: &mut KeyHasher,
    node: &crate::node::Node<ProfileProgram>,
    defs: crate::param_source::Definitions<'_, '_>,
    names: &[StableName],
    join: crate::verbs::SlotJoin,
) {
    h.write_u64(names.len() as u64);
    for n in names {
        feed_stable_name(h, n);
    }
    if crate::param_source::flow_bearing(join.size_param)
        && let Some(&var) = node.expr(join.size_slot)
    {
        h.write_tag(tag::scalar_join::FLOW_EXPR);
        crate::param_source::feed_var(h, defs, var);
    }
}

/// Feeds one stable name: its entity kind as a tag, its minting node,
/// then its role path segment by segment. Every field participates —
/// a name is an identity, and two names differing anywhere are two
/// different recipe payloads. Names are float-free by construction
/// (pure tags and integers), so nothing here is eps-dependent.
///
/// A name holds names as deep as its derivation runs, so the feed keeps
/// its own stack: each level's segments are fed into a [`SegFeed`],
/// which holds a name it meets in place, and the stream is then fed in
/// order, each held name fed where it stands.
fn feed_stable_name(h: &mut KeyHasher, name: &StableName) {
    use crate::names::EntityKind;
    let mut fed = vec![Fed::Name(name)];
    while let Some(item) = fed.pop() {
        match item {
            Fed::Tag(tag) => h.write_tag(tag),
            Fed::U64(x) => h.write_u64(x),
            Fed::Name(name) => {
                h.write_tag(match name.kind {
                    EntityKind::Body => 1,
                    EntityKind::Face => 2,
                    EntityKind::Edge => 3,
                    EntityKind::Vertex => 4,
                });
                h.write_id(name.node.0);
                h.write_u64(name.path.len() as u64);
                let mut level = SegFeed(Vec::new());
                for seg in &name.path {
                    feed_role_seg(&mut level, seg);
                }
                fed.extend(level.0.into_iter().rev());
            }
        }
    }
}

/// A piece an author drew, fed as a name's locator of it is.
fn feed_drawn_piece(h: &mut KeyHasher, piece: &crate::DrawnPiece) {
    let seg = crate::names::RoleSeg::Lateral(crate::names::PieceRun::one(piece.clone().into()));
    let mut level = SegFeed(Vec::new());
    feed_role_seg(&mut level, &seg);
    for item in level.0 {
        match item {
            Fed::Tag(tag) => h.write_tag(tag),
            Fed::U64(x) => h.write_u64(x),
            Fed::Name(name) => feed_stable_name(h, name),
        }
    }
}

/// One item of a name's content-key stream.
enum Fed<'a> {
    Tag(u8),
    U64(u64),
    /// A held name, fed whole where it stands.
    Name(&'a StableName),
}

/// One level of a name's content-key stream, in order.
struct SegFeed<'a>(Vec<Fed<'a>>);

impl<'a> SegFeed<'a> {
    fn write_tag(&mut self, tag: u8) {
        self.0.push(Fed::Tag(tag));
    }

    fn write_u64(&mut self, x: u64) {
        self.0.push(Fed::U64(x));
    }

    fn write_id(&mut self, id: crate::MintId) {
        self.write_u64(u64::from(id.ordinal()));
        self.write_u64(id.digest());
    }

    fn name(&mut self, name: &'a StableName) {
        self.0.push(Fed::Name(name));
    }
}

/// **Where a member stands in its family**, as a name's key feeds it
/// wherever a name holds one (a [`crate::names::RoleSeg::Member`], a piece's
/// member): the count, then each index's id and its value.
fn feed_member_at(h: &mut SegFeed<'_>, at: &crate::names::MemberAt) {
    h.write_u64(at.len() as u64);
    for &(index, value) in at {
        h.write_id(index.0);
        h.write_u64(u64::from(value));
    }
}

/// A crossing sense's key: its tag, and a `Through`'s things after it.
fn feed_sense<'a>(h: &mut SegFeed<'a>, sense: &'a crate::names::Sense) {
    use crate::names::Sense;
    h.write_tag(match sense {
        Sense::Enters => 1,
        Sense::Leaves => 2,
        Sense::Outside => 3,
        Sense::Inside => 4,
        Sense::Through { .. } => 5,
    });
    if let Sense::Through { entering } = sense {
        h.write_u64(entering.len() as u64);
        for n in entering {
            h.name(n);
        }
    }
}

/// The content-key tag of a role segment — the ONE place a segment's
/// key identity is chosen, keyed on the payload-free [`SegTag`] so the
/// choice is a total function of the role vocabulary's own mirror and
/// `seg_content_tags_are_injective` can check it over [`SegTag::ALL`].
/// No two segments may share a tag: two role segments hashing alike
/// make two different names hash alike, and a content key that collides
/// serves one node's cached geometry for another's.
fn seg_content_tag(tag: SegTag) -> u8 {
    use SegTag as S;
    match tag {
        S::OutputBody => 1,
        S::Cap => 2,
        S::Lateral => 3,
        S::RimEdge => 4,
        S::LateralEdge => 5,
        S::CapVertex => 6,
        S::LoftWall => 45,
        S::LoftSeam => 46,
        S::LoftSectionEdge => 55,
        S::LoftSectionVertex => 56,
        S::SubArc => 62,
        S::SubArcJoint => 61,
        S::AtStrut => 66,
        // 65 was a part past a listed strut's, retired for `Between`.
        S::Between => 67,
        S::AtFacing => 68,
        S::Leg => 63,
        S::LegJoint => 64,
        S::Band => 7,
        S::BandRim => 8,
        S::Meridian => 11,
        S::MeridianVertex => 12,
        S::RevolveCap => 13,
        S::Pole => 14,
        S::AxisEdge => 15,
        S::From => 52,
        S::Seam => 18,
        S::Crossing => 47,
        S::EdgeCrossing => 48,
        S::Merged => 19,
        S::Fragment => 20,
        S::SplitBody => 21,
        S::SectionFace => 22,
        S::SectionEdge => 23,
        S::SplitFragment => 24,
        S::CrossingVertex => 25,
        S::OnToolVertex => 27,
        S::BlendFace => 29,
        S::CornerFace => 30,
        S::TrimEdge => 31,
        S::FootVertex => 32,
        S::EndArc => 33,
        S::Mitre => 49,
        S::TurnFoot => 50,
        S::BandSection => 58,
        S::HostFoot => 59,
        S::ConventionalVertex => 60,
        S::OfPart => 69,
        S::Turn => 70,
        S::BandFace => 34,
        S::BandTrim => 35,
        S::BandFoot => 36,
        S::BandCross => 37,
        S::BandCut => 38,
        S::BandSlit => 39,
        S::Inner => 42,
        S::Rim => 43,
        S::HoleRim => 44,
        S::RimStrip => 75,
        S::RimCrossing => 76,
        S::WallEnd => 77,
        S::Member => 57,
        // 40 was a part's entity qualifier's and 51 a placed copy's,
        // retired with them: a copy's names are its source's; 26 was a
        // pattern instance's, retired with the pattern node.
    }
}

/// Feeds one role segment: its word from [`seg_content_tag`], then the
/// payload its variant carries.
fn feed_role_seg<'a>(h: &mut SegFeed<'a>, seg: &'a crate::names::RoleSeg) {
    use crate::names::{CapEnd, LoftFacing, LoftRim, MeridianEnd, PartEnd, Qualifier, RoleSeg};
    let cap = |c: CapEnd| match c {
        CapEnd::End => 1u8,
        CapEnd::Start => 2,
    };
    let mer = |m: MeridianEnd| match m {
        MeridianEnd::Start => 1u8,
        MeridianEnd::End => 2,
        MeridianEnd::Seam => 3,
    };
    let rim = |s: crate::names::RimSupport| match s {
        crate::names::RimSupport::Host => 1u8,
        crate::names::RimSupport::Mate => 2,
    };
    // A locator: its form's word, then the step's minted id or the
    // section's circle, then the role (its word, and a piece's index).
    let role = |h: &mut SegFeed<'a>, r: crate::names::PieceRole| {
        use crate::names::PieceRole;
        match r {
            PieceRole::Leg => h.write_tag(1),
            PieceRole::RunIn => h.write_tag(2),
            PieceRole::Arc => h.write_tag(3),
            PieceRole::RunOut => h.write_tag(4),
            PieceRole::Piece(k) => {
                h.write_tag(5);
                h.write_u64(u64::from(k));
            }
        }
    };
    let circle = |c: crate::names::SectionCircle| match c {
        crate::names::SectionCircle::Outer => 1u8,
        crate::names::SectionCircle::Bore => 2,
    };
    // A piece's member, where it has one: under a word no locator
    // starts with, so a piece outside any block digests as it did
    // before members existed.
    let member = |h: &mut SegFeed<'a>, at: &crate::names::MemberAt| {
        if !at.is_empty() {
            h.write_tag(4);
            feed_member_at(h, at);
        }
    };
    // An outline of a letter, under a tag that no other locator starts
    // with.
    let letter = |h: &mut SegFeed<'a>, step: crate::StepId, l: &crate::LetterRef| {
        h.write_tag(5);
        h.write_id(step.0);
        h.write_u64(l.chars.len() as u64);
        for id in &l.chars {
            h.write_id(id.0);
        }
        h.write_u64(u64::from(l.glyph));
        h.write_u64(u64::from(l.contour));
    };
    let pe = |h: &mut SegFeed<'a>, e: &crate::names::ProfileEdgeRef| match e {
        crate::names::ProfileEdgeRef::Letter {
            step,
            letter: l,
            segment,
        } => {
            letter(h, *step, l);
            h.write_u64(u64::from(*segment));
        }
        crate::names::ProfileEdgeRef::Piece {
            step,
            role: r,
            member: at,
        } => {
            member(h, at);
            h.write_tag(1);
            h.write_id(step.0);
            role(h, *r);
        }
        crate::names::ProfileEdgeRef::Section { circle: c, role: r } => {
            h.write_tag(2);
            h.write_tag(circle(*c));
            role(h, *r);
        }
    };
    let region = |h: &mut SegFeed<'a>, r: &crate::names::RegionRef| match r {
        crate::names::RegionRef::Drawn { step, member: at } => {
            member(h, at);
            h.write_tag(1);
            h.write_id(step.0);
        }
        crate::names::RegionRef::Letter { step, letter: l } => letter(h, *step, l),
        crate::names::RegionRef::Section => h.write_tag(2),
    };
    // A run of pieces: one piece feeds as that piece, so a one-piece
    // run digests as the bare locator did; several feed under a tag no
    // locator starts with, then the count and the pieces.
    let run = |h: &mut SegFeed<'a>, r: &crate::names::PieceRun| match r.pieces() {
        [e] => pe(h, e),
        pieces => {
            h.write_tag(3);
            h.write_u64(pieces.len() as u64);
            for e in pieces {
                pe(h, e);
            }
        }
    };
    let pv = |h: &mut SegFeed<'a>, v: &crate::names::ProfileVertexRef| match v {
        crate::names::ProfileVertexRef::Letter {
            step,
            letter: l,
            segment,
        } => {
            letter(h, *step, l);
            h.write_u64(u64::from(*segment));
        }
        crate::names::ProfileVertexRef::Piece {
            step,
            role: r,
            member: at,
        } => {
            member(h, at);
            h.write_tag(1);
            h.write_id(step.0);
            role(h, *r);
        }
        crate::names::ProfileVertexRef::Section { circle: c, role: r } => {
            h.write_tag(2);
            h.write_tag(circle(*c));
            role(h, *r);
        }
    };
    // What a wrapped loft's strut faces as: which, then its locator.
    let faces = |h: &mut SegFeed<'a>, at: &LoftFacing| match at {
        LoftFacing::Side(e) => {
            h.write_tag(0);
            pe(h, e);
        }
        LoftFacing::ArcStart(e) => {
            h.write_tag(1);
            pe(h, e);
        }
        LoftFacing::ArcEnd(e) => {
            h.write_tag(2);
            pe(h, e);
        }
        LoftFacing::Vertex(v) => {
            h.write_tag(3);
            pv(h, v);
        }
    };
    let qual = |h: &mut SegFeed<'a>, q: &'a Qualifier| {
        h.write_tag(match q {
            Qualifier::Borders(..) => 3,
            Qualifier::Keeps(..) => 4,
            Qualifier::Ends(..) => 5,
        });
        match q {
            Qualifier::Borders(walls) | Qualifier::Keeps(walls) | Qualifier::Ends(walls) => {
                h.write_u64(walls.len() as u64);
                for name in walls {
                    h.name(name);
                }
            }
        }
    };
    // The segment's word first, from `seg_content_tag`; the match
    // below feeds payloads only. The closures above (qualifier, cap
    // end, meridian end, split half, rim support) are
    // vocabularies of their own, each read under a segment word.
    h.write_tag(seg_content_tag(SegTag::of(seg)));
    match seg {
        RoleSeg::OutputBody => {}
        RoleSeg::Cap(c, r) => {
            h.write_tag(cap(*c));
            region(h, r);
        }
        RoleSeg::Lateral(r) => {
            run(h, r);
        }
        RoleSeg::RimEdge(c, r) => {
            h.write_tag(cap(*c));
            run(h, r);
        }
        RoleSeg::LateralEdge(v) => {
            pv(h, v);
        }
        RoleSeg::CapVertex(c, v) => {
            h.write_tag(cap(*c));
            pv(h, v);
        }
        RoleSeg::LoftWall(es) => {
            h.write_u64(es.len() as u64);
            for (s, rim) in es {
                h.write_id(s.0);
                match rim {
                    LoftRim::Side(e) => {
                        h.write_tag(0);
                        pe(h, e);
                    }
                    LoftRim::Corner(v) => {
                        h.write_tag(1);
                        pv(h, v);
                    }
                    LoftRim::Within(e) => {
                        h.write_tag(2);
                        pe(h, e);
                    }
                }
            }
        }
        RoleSeg::LoftSeam(vs) => {
            h.write_u64(vs.len() as u64);
            for (s, v) in vs {
                h.write_id(s.0);
                pv(h, v);
            }
        }
        RoleSeg::LoftSectionEdge(s, e) => {
            h.write_id(s.0);
            pe(h, e);
        }
        RoleSeg::LoftSectionVertex(s, v) => {
            h.write_id(s.0);
            pv(h, v);
        }
        RoleSeg::AtStrut(s) => {
            h.write_id(s.0);
        }
        RoleSeg::Between(from, to) => {
            for end in [from, to] {
                match end {
                    PartEnd::Vertex => h.write_tag(0),
                    PartEnd::Strut(s) => {
                        h.write_tag(1);
                        h.write_id(s.0);
                    }
                    PartEnd::Facing(s, at) => {
                        h.write_tag(2);
                        h.write_id(s.0);
                        faces(h, at);
                    }
                }
            }
        }
        RoleSeg::AtFacing(s, at) => {
            h.write_id(s.0);
            faces(h, at);
        }
        RoleSeg::Turn(to) => h.write_tag(match to {
            crate::names::EdgeTurnTo::Convex => 0,
            crate::names::EdgeTurnTo::Concave => 1,
        }),
        RoleSeg::SubArc(q) | RoleSeg::SubArcJoint(q) | RoleSeg::Leg(q) | RoleSeg::LegJoint(q) => {
            h.write_u64(u64::from(*q));
        }
        RoleSeg::Band(r) => {
            run(h, r);
        }
        RoleSeg::BandRim(v) => {
            pv(h, v);
        }
        RoleSeg::Meridian(m, r) => {
            h.write_tag(mer(*m));
            run(h, r);
        }
        RoleSeg::MeridianVertex(m, v) => {
            h.write_tag(mer(*m));
            pv(h, v);
        }
        RoleSeg::RevolveCap(m, r) => {
            h.write_tag(mer(*m));
            region(h, r);
        }
        RoleSeg::Pole(v) => {
            pv(h, v);
        }
        RoleSeg::AxisEdge(r) => {
            run(h, r);
        }
        // An entity carried in: BOTH halves feed. Two members of one
        // union can be placements of ONE body and then carry the same
        // inner name, so a key without the read would give their
        // entities one key — the memo hazard the segment vocabulary
        // exists to prevent.
        RoleSeg::From { read, of } => {
            h.write_id(read.0);
            h.name(of);
        }
        RoleSeg::Seam { a, b } => {
            h.name(a);
            h.name(b);
        }
        RoleSeg::Crossing { edge, face, sense } => {
            h.name(edge);
            h.name(face);
            feed_sense(h, sense);
        }
        RoleSeg::EdgeCrossing(run) => {
            h.write_u64(run.len() as u64);
            for l in run {
                h.name(&l.line);
                feed_sense(h, &l.sense);
            }
        }
        RoleSeg::Merged(names) => {
            h.write_u64(names.len() as u64);
            for n in names {
                h.name(n);
            }
        }
        RoleSeg::Fragment(q) => {
            qual(h, q);
        }
        RoleSeg::SplitBody => {}
        RoleSeg::SectionFace => {}
        RoleSeg::SectionEdge { face } => {
            h.name(face);
        }
        RoleSeg::SplitFragment { parent } => {
            h.name(parent);
        }
        RoleSeg::CrossingVertex { edge, sense } => {
            h.name(edge);
            feed_sense(h, sense);
        }
        RoleSeg::OnToolVertex { of } => {
            h.name(of);
        }
        RoleSeg::Member { at, of } => {
            feed_member_at(h, at);
            h.name(of);
        }
        RoleSeg::BlendFace(n) => {
            h.name(n);
        }
        RoleSeg::CornerFace(n) => {
            h.name(n);
        }
        RoleSeg::TrimEdge { edge, support } => {
            h.name(edge);
            h.name(support);
        }
        RoleSeg::FootVertex { vertex, support } => {
            h.name(vertex);
            h.name(support);
        }
        RoleSeg::EndArc { vertex, edge } | RoleSeg::HostFoot { vertex, edge } => {
            h.name(vertex);
            h.name(edge);
        }
        RoleSeg::Mitre { vertex }
        | RoleSeg::TurnFoot { vertex }
        | RoleSeg::BandSection { vertex } => {
            h.name(vertex);
        }
        RoleSeg::BandFace(names) | RoleSeg::RimStrip(names) | RoleSeg::WallEnd(names) => {
            h.write_u64(names.len() as u64);
            for n in names {
                h.name(n);
            }
        }
        RoleSeg::BandTrim { edge, support } => {
            h.name(edge);
            h.write_tag(rim(*support));
        }
        RoleSeg::BandFoot(n) | RoleSeg::ConventionalVertex(n) | RoleSeg::OfPart(n) => {
            h.name(n);
        }
        RoleSeg::BandCut(n) => {
            h.name(n);
        }
        RoleSeg::BandCross { edge, band, .. } | RoleSeg::BandSlit { edge, band } => {
            h.name(edge);
            h.write_u64(band.len() as u64);
            for n in band {
                h.name(n);
            }
            if let RoleSeg::BandCross { sense, .. } = seg {
                feed_sense(h, sense);
            }
        }
        // The shell's roles. Two wrap one source name; the hole
        // rim carries its pairing index beside it, the way `Instance`
        // carries `i`.
        RoleSeg::Inner(n) => h.name(n),
        RoleSeg::Rim(n) => h.name(n),
        RoleSeg::HoleRim { of, hole } => {
            h.write_u64(u64::from(*hole));
            h.name(of);
        }
        RoleSeg::RimCrossing {
            edge,
            hollow,
            enters,
        } => {
            h.name(edge);
            h.name(hollow);
            h.write_u64(u64::from(*enters));
        }
    }
}

#[cfg(test)]
mod arc_spec_arguments;
#[cfg(test)]
mod wrapped_rows;

#[cfg(test)]
#[allow(clippy::panic, clippy::expect_used)]
mod tag_vocabulary_tests {
    //! Every vocabulary of the content key is injective over its whole
    //! row set — the groups over `tag::GROUPS`, each enum function over
    //! its enum's `ALL` or a local closed list, the node-kind match by
    //! its source census — and the committed numbers are pinned where
    //! a swapped arm would otherwise stay green.

    use super::{
        KeyHasher, RETIRED_NODE_KIND_TAGS, RETIRED_VERB_TAGS, arc_mode_tag, feed_lane_step,
        feed_step, seg_content_tag, side_tag, tag, target_tag, verb_content_tag, verb_tag,
        winding_tag,
    };
    use crate::names::SegTag;

    /// **An `arc_onto`'s direction reaches both keys**: its form, each
    /// of its numbers and its target, so no two of these steps share one.
    #[test]
    fn a_target_s_direction_is_keyed_by_its_form_and_its_numbers() {
        use profile::{DirectedTarget, Direction, Step};
        let p = geom_core::Point2 { x: 1.0, y: 2.0 };
        let toward = |dx, dy| Direction::Toward { dx, dy };
        let steps: Vec<Step<f64>> = [
            DirectedTarget::Point {
                p,
                dir: Direction::Angle(1.0),
            },
            DirectedTarget::Point {
                p,
                dir: Direction::Angle(2.0),
            },
            DirectedTarget::Point {
                p,
                dir: toward(1.0, 2.0),
            },
            DirectedTarget::Point {
                p,
                dir: toward(1.0, 3.0),
            },
            DirectedTarget::Point {
                p,
                dir: toward(3.0, 2.0),
            },
            DirectedTarget::Start {
                dir: Direction::Angle(1.0),
            },
            DirectedTarget::Start {
                dir: toward(1.0, 2.0),
            },
            DirectedTarget::StartArriving,
        ]
        .into_iter()
        .map(Step::ArcOnto)
        .collect();
        for (i, a) in steps.iter().enumerate() {
            for b in &steps[i + 1..] {
                let whole = |step| {
                    let mut h = KeyHasher::new();
                    feed_step(&mut h, step);
                    h.finish()
                };
                assert_ne!(whole(a), whole(b), "{a:?} and {b:?}");
                // The lane reads a target's numbers alone, and the point
                // and the start differ there by the point's.
                let lane = |step| {
                    let mut h = KeyHasher::new();
                    feed_lane_step(&mut h, step);
                    h.finish()
                };
                assert_ne!(lane(a), lane(b), "{a:?} and {b:?}, by the lane");
            }
        }
        // The form is written into the key, and not told by the count of
        // numbers after it.
        for (dir, form, numbers) in [
            (Direction::Angle(1.0), 1, vec![1.0_f64]),
            (toward(1.0, 2.0), 2, vec![1.0, 2.0]),
        ] {
            let step = Step::ArcOnto(DirectedTarget::Start { dir });
            let mut fed = KeyHasher::new();
            feed_step(&mut fed, &step);
            let mut by_hand = KeyHasher::new();
            by_hand.write_tag(verb_tag(step.verb()));
            by_hand.write_tag(target_tag(profile::TargetKind::Start));
            by_hand.write_tag(form);
            for number in numbers {
                by_hand.write_tag(tag::step::FLOAT);
                by_hand.write_u64(number.to_bits());
            }
            assert_eq!(fed.finish(), by_hand.finish(), "{dir:?}");
        }
    }

    /// **The seam-arrival target tag is reachable and distinct.**
    /// `START_ARRIVING` is the third word of the target vocabulary
    /// (`tag::target`), beside `START` and `POINT`; `43`, the retired
    /// second declaration, stays dead there.
    ///
    /// This EXECUTES it. Both hashers are otherwise reached only by
    /// evaluating a document node that carries the new target, which
    /// nothing in the tree does, so without this row the arms are
    /// compiled and never run — and a declared seam sharing `Start`'s
    /// key would alias two different loops into one content key.
    #[test]
    fn the_seam_arrival_target_tag_is_distinct_and_executed() {
        use profile::{Step, Target};
        let key = |t: Target<f64>| {
            let mut h = KeyHasher::new();
            feed_step(&mut h, &Step::LineTo(t));
            h.finish()
        };
        let start = key(Target::Start);
        let declared = key(Target::StartArriving);
        assert_ne!(start, declared, "Start and a declared tangent seam joint");
        // The LANE hasher treats all three as structural — no lane data
        // rides them — so its keys agree, which is the property that
        // makes a bisecting lane's memo sound.
        let lane = |t: Target<f64>| {
            let mut h = KeyHasher::new();
            feed_lane_step(&mut h, &Step::LineTo(t));
            h.finish()
        };
        assert_eq!(lane(Target::Start), lane(Target::StartArriving));
    }

    /// **A leg's written coordinate keys by its number and by its axis.**
    /// The lane's hasher feeds the number alone: the axis is structure,
    /// which the `f64` stream holds.
    #[test]
    fn a_written_coordinate_keys_by_its_axis_and_its_number() {
        use profile::{CoordinateAxis, Step};
        let step = |axis, at| Step::LineToCoordinate { axis, at };
        let key = |axis, at: f64| {
            let mut h = KeyHasher::new();
            feed_step(&mut h, &step(axis, at));
            h.finish()
        };
        let lane = |axis, at: f64| {
            let mut h = KeyHasher::new();
            feed_lane_step(&mut h, &step(axis, at));
            h.finish()
        };
        let (x, y) = (CoordinateAxis::X, CoordinateAxis::Y);
        let (one, next) = (1.0_f64, 1.0_f64.next_up());
        assert_ne!(key(x, one), key(y, one), "the axis");
        assert_ne!(key(x, one), key(x, next), "x's number");
        assert_ne!(key(y, one), key(y, next), "y's number");
        assert_ne!(lane(x, one), lane(x, next), "the lane's number");
        assert_eq!(
            lane(x, one),
            lane(y, one),
            "the lane's axis is the stream's"
        );
    }

    /// [`verb_tag`]'s two properties, computed over the transition
    /// table's own census rather than reviewed: every live verb gets a
    /// distinct tag, and none re-uses a retired number. Anchored on
    /// [`profile::Verb::ALL`], so a verb the table gains is measured
    /// here the moment `verb_tag` grows an arm for it.
    #[test]
    fn verb_tags_are_injective() {
        let mut seen: Vec<(profile::Verb, u8)> = Vec::new();
        for verb in profile::Verb::ALL {
            let tag = verb_tag(*verb);
            if let Some((_, held_by)) = RETIRED_VERB_TAGS.iter().find(|(t, _)| *t == tag) {
                panic!("{verb:?} re-uses tag {tag}, retired with {held_by}");
            }
            if let Some((other, _)) = seen.iter().find(|(_, t)| *t == tag) {
                panic!("{verb:?} and {other:?} share content-key tag {tag}");
            }
            seen.push((*verb, tag));
        }
        assert_eq!(seen.len(), profile::Verb::ALL.len());
    }

    /// **The migrated verbs' content tags are the numbers the inline
    /// match already wrote**, pinned digit by digit.
    ///
    /// This is the load-bearing row of moving the match: a memo key is
    /// a function of the tag, so a tag that moved would silently
    /// re-key every document carrying that node — every blend
    /// document in the corpus recomputing where it used to hit, and,
    /// worse, no red anywhere to say so. The numbers below are read
    /// off the pre-change source, not off the function.
    #[test]
    fn verb_content_tags_are_the_committed_numbers() {
        assert_eq!(verb_content_tag(verbs::VerbKind::Fillet), Some(17));
        assert_eq!(verb_content_tag(verbs::VerbKind::Chamfer), Some(24));
        // The sweeps' two, read off the pre-change source the same
        // way: 5 and 6 were the tag match's inline numbers for the
        // extrude and the revolve, and moving the match must not move
        // them — a moved tag re-keys every document in the registry
        // that carries a sweep, which is nearly all of them, with no
        // red anywhere to say so.
        assert_eq!(verb_content_tag(verbs::VerbKind::Extrude), Some(5));
        assert_eq!(verb_content_tag(verbs::VerbKind::Revolve), Some(6));
        // The split's, read the same way: 7 was the tag match's inline
        // number for `Node::Split`, and every split-carrying document
        // in the registry keys on it.
        assert_eq!(verb_content_tag(verbs::VerbKind::Split), Some(7));
        assert_eq!(
            verb_content_tag(verbs::VerbKind::Boolean(topo::BooleanOp::Union)),
            Some(8)
        );
        assert_eq!(
            verb_content_tag(verbs::VerbKind::Boolean(topo::BooleanOp::Intersect)),
            Some(9)
        );
        assert_eq!(
            verb_content_tag(verbs::VerbKind::Boolean(topo::BooleanOp::Subtract)),
            Some(10)
        );
        // The shell's, read off the pre-change source the same way: 35
        // was the next free number in the node-tag space when
        // `Node::Shell` landed, and every shell-carrying document keys
        // on it.
        assert_eq!(verb_content_tag(verbs::VerbKind::Shell), Some(35));
        assert_eq!(verb_content_tag(verbs::VerbKind::Draft), Some(48));
    }

    /// No two verbs share a tag — the property `verb_tag`'s injectivity
    /// row asserts for the profile vocabulary, here for the node one,
    /// computed over `VerbKind::ALL` so a verb the vocabulary gains is
    /// measured the moment it has an arm.
    #[test]
    fn verb_content_tags_are_injective() {
        let mut seen: Vec<(verbs::VerbKind, u8)> = Vec::new();
        let mut kernel_only: Vec<verbs::VerbKind> = Vec::new();
        for kind in verbs::VerbKind::ALL {
            // A kernel-only verb is not in the vocabulary and is counted
            // rather than skipped: the two buckets together must be the
            // whole vocabulary, so a verb that fell out of both — the
            // failure a plain `continue` would hide — reds on the sum.
            let Some(tag) = verb_content_tag(*kind) else {
                kernel_only.push(*kind);
                continue;
            };
            assert!(
                !seen.iter().any(|(_, t)| *t == tag),
                "{kind:?} shares content tag {tag} with {:?}",
                seen.iter().find(|(_, t)| *t == tag).map(|(k, _)| *k)
            );
            seen.push((*kind, tag));
        }
        assert_eq!(
            seen.len() + kernel_only.len(),
            verbs::VerbKind::ALL.len(),
            "the tagged and the kernel-only rows are not the whole vocabulary"
        );
    }

    /// **The node-kind vocabulary is injective** — the migrated verbs'
    /// tags and every tag still written inline in `content_key`'s node
    /// match, checked as the one vocabulary they are — and none re-uses
    /// a number in [`RETIRED_NODE_KIND_TAGS`].
    ///
    /// The row above is not this row. It says no two VERBS collide, and
    /// it would stay green while a new inline node claimed 17 or 24 —
    /// which is precisely the accident that moving two tags out of the
    /// match created the room for, and precisely the accident the S4
    /// lesson (two steps sharing one content-key tag, caught by a
    /// reviewer rather than a type) says costs a memo hit serving
    /// another node's geometry.
    ///
    /// **It is a source census, and that is the honest shape here.** The
    /// tags live in a match over `&Node`, so enumerating them by calling
    /// `content_key` would mean constructing one of every node variant —
    /// a fixture larger than the property, and one that would go stale
    /// silently. Instead the sentinels bracketing that match delimit the
    /// text, every `=> <number>` inside it is read as an inline tag, and
    /// every `document_verb_tag(VerbKind::X)` is read as a migrated one
    /// and resolved through the real function. Nothing is hand-listed,
    /// so nothing drifts: a tag added inside the sentinels is measured
    /// the moment it is typed.
    ///
    /// A KERNEL-ONLY verb contributes nothing to the space and is
    /// exempted by its own declaration (`verb_content_tag` answering
    /// `None`), never by a list here — so a verb that later gains a
    /// node arm is measured the moment its declaration gains a number.
    ///
    /// **What it covers, exactly: the node-kind match and nothing
    /// else.** Every other vocabulary in the key — the structural
    /// groups in `tag`, the verb, arc-mode and segment functions — is
    /// declared elsewhere and censused by its own row (`tag`'s doc
    /// lists them), so a tag written outside the sentinels is a
    /// different vocabulary read at a different position, never a gap
    /// in this one. What it cannot see, stated: a node-kind tag whose
    /// arm computes rather than names a number. None exists.
    #[test]
    fn node_kind_vocabulary_is_injective() {
        const SOURCE: &str = include_str!("mod.rs");
        // The sentinel walk is `test_utils::source`'s, not this row's:
        // three sites had written it themselves, and the third was
        // nearly line-for-line the second.
        let region = &SOURCE[test_utils::source::sentinel_region(
            SOURCE,
            "eval/mod.rs",
            "NODE-KIND-VOCABULARY BEGIN",
            "NODE-KIND-VOCABULARY END",
        )];
        // Comments inside the region discuss tag numbers in prose ("24
        // is the chamfer's"), which are not arms — blanked through the
        // SHARED Rust reader rather than a `split("//")` this test rolled
        // itself, which would have mis-read a `//` inside a string.
        let code_only = test_utils::source::code_and_literals(region);
        let mut tags: Vec<(u8, String)> = Vec::new();
        for (n, code) in code_only.lines().enumerate() {
            if let Some(rest) = code.split_once("=> ") {
                let token: String = rest.1.chars().take_while(char::is_ascii_digit).collect();
                if let Ok(tag) = token.parse::<u8>() {
                    tags.push((tag, format!("inline arm at region line {n}")));
                    continue;
                }
            }
            // A vocabulary row is matched by its VARIANT token (the
            // name up to any payload parenthesis): the boolean's arm
            // is written `VerbKind::Boolean(*op)` and covers all three
            // op rows, so each of them is resolved through the real
            // function for that one source line.
            for kind in verbs::VerbKind::ALL {
                let name = format!("{kind:?}");
                let token = name.split('(').next().expect("split yields a first piece");
                // A kernel-only verb has no tag, so a node arm naming
                // one contributes nothing to the space — and cannot
                // exist, since the arms go through `document_verb_tag`.
                if code.contains(&format!("VerbKind::{token}"))
                    && let Some(tag) = verb_content_tag(*kind)
                {
                    tags.push((tag, name));
                }
            }
        }
        // A census that read nothing would pass vacuously.
        assert!(
            tags.len() >= 20,
            "the tag census found only {} tags — the sentinels or the scan have drifted from the \
             match they are supposed to read",
            tags.len()
        );
        for kind in verbs::VerbKind::ALL {
            // The kernel-only rows are exempt BY DECLARATION, read off
            // the same function the space is read off: a verb with no
            // tag has no node arm to be reachable from, and stating it
            // this way means the exemption follows the declaration
            // rather than a list here.
            let Some(want) = verb_content_tag(*kind) else {
                continue;
            };
            assert!(
                tags.iter().any(|(t, _)| *t == want),
                "{kind:?}'s migrated tag is not reachable from the node match — the census is \
                 measuring the wrong region"
            );
        }
        let mut seen: Vec<(u8, String)> = Vec::new();
        for (tag, who) in tags {
            if let Some((_, held_by)) = RETIRED_NODE_KIND_TAGS.iter().find(|(t, _)| *t == tag) {
                panic!("{who} re-uses node-kind tag {tag}, retired with {held_by}");
            }
            assert!(
                !seen.iter().any(|(t, _)| *t == tag),
                "content tag {tag} is claimed twice: by {who} and by {}",
                seen.iter()
                    .find(|(t, _)| *t == tag)
                    .map(|(_, w)| w.clone())
                    .unwrap_or_default()
            );
            seen.push((tag, who));
        }
    }

    /// Within every structural group, no two names share a number,
    /// and a retired number is not reused. Iterates `tag::GROUPS`,
    /// which `tag_groups!` projects from the declarations themselves,
    /// so a word declared is a word read here: a duplicate typed into
    /// any group reds, naming the group and both positions, and so
    /// does a live word that some earlier version of the key wrote
    /// with another meaning.
    ///
    /// The retired lists are per GROUP rather than one list beside the
    /// module, because a number is retired FROM a vocabulary and means
    /// nothing outside it — `43` is dead in `target` and live in
    /// `scalar_join`, `0` is dead in `program` and live in `presence`.
    /// Declaring them in the group they are dead in is what lets the
    /// roster carry both lists and the row read them together.
    #[test]
    fn structural_tag_groups_are_injective() {
        for (group, all, retired) in tag::GROUPS {
            assert!(!all.is_empty(), "group `{group}` declares no tag");
            for (i, a) in all.iter().enumerate() {
                if let Some(j) = all[..i].iter().position(|b| b == a) {
                    panic!("group `{group}` claims tag {a} twice: at positions {j} and {i}");
                }
            }
            for (i, r) in retired.iter().enumerate() {
                if let Some(j) = retired[..i].iter().position(|b| b == r) {
                    panic!("group `{group}` retires tag {r} twice: at positions {j} and {i}");
                }
                assert!(
                    !all.contains(r),
                    "group `{group}` claims tag {r}, which it retired"
                );
            }
        }
    }

    /// No two arc modes share a tag, computed over
    /// [`profile::ArcMode::ALL`] so a mode the set gains is measured the
    /// moment `arc_mode_tag` grows an arm for it.
    #[test]
    fn arc_mode_tags_are_injective() {
        let mut seen: Vec<(profile::ArcMode, u8)> = Vec::new();
        for mode in profile::ArcMode::ALL {
            let tag = arc_mode_tag(*mode);
            if let Some((other, _)) = seen.iter().find(|(_, t)| *t == tag) {
                panic!("{mode:?} and {other:?} share content-key tag {tag}");
            }
            seen.push((*mode, tag));
        }
        assert_eq!(seen.len(), profile::ArcMode::ALL.len());
    }

    /// No two role segments share a tag, computed over
    /// [`SegTag::ALL`]. It matters as a memo hazard of the widest
    /// class: `RoleSeg` is the widest enum in the crate, two segments
    /// sharing a tag make two different names hash alike, and a content
    /// key that collides serves one node's cached geometry for
    /// another's. The nested vocabularies a segment carries (qualifier,
    /// cap end, meridian end, split half, rim support) are
    /// each read under a segment word this row holds unique.
    #[test]
    fn seg_content_tags_are_injective() {
        let mut seen: Vec<(SegTag, u8)> = Vec::new();
        for seg in SegTag::ALL {
            let tag = seg_content_tag(*seg);
            if let Some((other, _)) = seen.iter().find(|(_, t)| *t == tag) {
                panic!("{seg:?} and {other:?} share content-key tag {tag}");
            }
            seen.push((*seg, tag));
        }
        assert_eq!(seen.len(), SegTag::ALL.len());
        // The carried-in read key and the shell's roles, pinned, read off
        // the source the numbers were committed in.
        for (seg, want) in [
            (SegTag::From, 52),
            (SegTag::Inner, 42),
            (SegTag::Rim, 43),
            (SegTag::HoleRim, 44),
            (SegTag::RimStrip, 75),
            (SegTag::RimCrossing, 76),
            (SegTag::WallEnd, 77),
        ] {
            assert_eq!(seg_content_tag(seg), want, "{seg:?}'s committed number");
        }
    }

    /// Builds the closed list of a payload-free `profile` enum's
    /// variants from the arms of an exhaustive `match`: the arms ARE
    /// the list, so a variant the enum gains has no arm, fails to
    /// compile here, and is in the list the moment it has one.
    macro_rules! closed_list {
        ($ty:ty; $($v:ident),+ $(,)?) => {{
            let _exhaustive = |x: $ty| match x {
                $(<$ty>::$v => ()),+
            };
            [$(<$ty>::$v),+]
        }};
    }

    /// Asserts a tag function injective over `all` and equal to the
    /// committed numbers in `pins` — so a swapped arm (`Cw => CCW`)
    /// reds on the pin and a duplicated one on the census.
    fn injective_and_pinned<V: core::fmt::Debug + Copy>(
        what: &str,
        all: &[V],
        tag: impl Fn(V) -> u8,
        pins: &[(V, u8)],
        same: impl Fn(V, V) -> bool,
    ) {
        let mut seen: Vec<(V, u8)> = Vec::new();
        for v in all {
            let t = tag(*v);
            if let Some((other, _)) = seen.iter().find(|(_, u)| *u == t) {
                panic!("{what}: {v:?} and {other:?} share content-key tag {t}");
            }
            seen.push((*v, t));
        }
        assert_eq!(seen.len(), all.len());
        assert_eq!(pins.len(), all.len(), "{what}: every variant is pinned");
        for (v, want) in pins {
            assert!(
                all.iter().any(|a| same(*a, *v)),
                "{what}: pinned {v:?} is in the list"
            );
            assert_eq!(tag(*v), *want, "{what}: {v:?}'s committed number");
        }
    }

    /// An arc's winding: two words, injective and pinned to the
    /// committed numbers, over the closed list the match forces.
    #[test]
    fn winding_tags_are_injective() {
        use profile::ArcSweep;
        let all = closed_list!(ArcSweep; Ccw, Cw);
        injective_and_pinned(
            "winding",
            &all,
            winding_tag,
            &[(ArcSweep::Ccw, 6), (ArcSweep::Cw, 7)],
            |a, b| {
                matches!(
                    (a, b),
                    (ArcSweep::Ccw, ArcSweep::Ccw) | (ArcSweep::Cw, ArcSweep::Cw)
                )
            },
        );
    }

    /// A direction's form: two words, injective and pinned, over the
    /// forms the match forces.
    #[test]
    fn direction_tags_are_injective() {
        use profile::Direction;
        let (angle, toward) = (
            Direction::Angle(1.0),
            Direction::Toward { dx: 1.0, dy: 2.0 },
        );
        let form = |d: Direction<f64>| match d {
            Direction::Angle(_) => 0,
            Direction::Toward { .. } => 1,
        };
        injective_and_pinned(
            "direction",
            &[angle, toward],
            |d| super::direction_tag(&d),
            &[(angle, 1), (toward, 2)],
            |a, b| form(a) == form(b),
        );
    }

    /// An arc's side: two words, injective and pinned, over the closed
    /// list the match forces.
    #[test]
    fn side_tags_are_injective() {
        use profile::ArcSide;
        let all = closed_list!(ArcSide; Left, Right);
        injective_and_pinned(
            "side",
            &all,
            side_tag,
            &[(ArcSide::Left, 36), (ArcSide::Right, 37)],
            |a, b| {
                matches!(
                    (a, b),
                    (ArcSide::Left, ArcSide::Left) | (ArcSide::Right, ArcSide::Right)
                )
            },
        );
    }

    /// A step's target KIND: three words, injective and pinned, over
    /// the form list `profile` projects from its own declaration.
    ///
    /// `closed_list!` cannot build the list here — `Target` carries a
    /// payload, so its members are values rather than words — but
    /// `TargetKind::ALL` is that list, and [`target_tag`] a match on it:
    /// a form the vocabulary gains has no arm, so it fails to compile
    /// rather than quietly going untagged, and
    /// [`injective_and_pinned`]'s pin-count clause then refuses it a
    /// missing committed number.
    #[test]
    fn target_tags_are_injective() {
        use profile::TargetKind;
        injective_and_pinned(
            "target",
            TargetKind::ALL,
            target_tag,
            &[
                (TargetKind::Start, 4),
                (TargetKind::StartArriving, 44),
                (TargetKind::Point, 5),
            ],
            |a, b| a == b,
        );
        for retired in tag::target::RETIRED {
            assert!(
                TargetKind::ALL
                    .iter()
                    .all(|&kind| target_tag(kind) != *retired)
            );
        }
    }
}

#[cfg(test)]
mod bundle_key {
    //! A bundle's shape reaches the content key: what each constraint
    //! states, and a value's freedom. Its numbers are slots, keyed with the
    //! slots. Dropping any of these from the feed would let two
    //! documents differing only there share a memo entry, and one be
    //! served the other's placement.

    use super::{KeyHasher, feed_bundle};
    use crate::mate::{Constraint, Coord, Mate, TargetAxis, Value};
    use crate::node::ConstraintId;

    const ON: crate::VarId = crate::VarId::new(1, 1);
    const TO: crate::VarId = crate::VarId::new(2, 2);
    const BY: crate::VarId = crate::VarId::new(3, 3);

    fn id(k: u32) -> ConstraintId {
        ConstraintId(crate::MintId::new(k, u64::from(k)))
    }

    fn mate(to: crate::VarId) -> Constraint {
        Constraint::of_mate(
            id(10),
            Mate {
                on: ON.into(),
                to: to.into(),
                sensed: None,
            },
        )
    }

    fn value(coord: Coord) -> Constraint {
        Constraint::of_value(id(11), Value { coord, by: BY })
    }

    fn key(bundle: &[Constraint]) -> crate::eval::ContentKey {
        key_over(&|_, _| crate::param_source::Known::Itself, bundle)
    }

    fn key_over(
        defs: crate::param_source::Definitions<'_, '_>,
        bundle: &[Constraint],
    ) -> crate::eval::ContentKey {
        let mut h = KeyHasher::new();
        feed_bundle(&mut h, defs, bundle);
        h.finish()
    }

    #[test]
    fn a_values_freedom_moves_the_key() {
        let with = |v: Constraint| key(&[mate(TO), v]);
        let keys = [
            key(&[mate(TO)]),
            with(value(Coord::SPIN)),
            with(value(Coord::Spin(Some(TargetAxis::X)))),
            with(value(Coord::slide(TargetAxis::X))),
            with(value(Coord::slide(TargetAxis::Y))),
        ];
        for (i, a) in keys.iter().enumerate() {
            for b in &keys[i + 1..] {
                assert_ne!(a, b, "each value keys distinctly");
            }
        }
    }

    /// A mate's sense keys: holding none, same and opposed are three
    /// placements of one copy.
    #[test]
    fn a_mates_sense_moves_the_key() {
        use crate::mate::{MateSense, Sensed};
        let sensed = |sensed| {
            key(&[Constraint::of_mate(
                id(10),
                Mate {
                    on: ON.into(),
                    to: TO.into(),
                    sensed,
                },
            )])
        };
        let keys = [
            sensed(None),
            sensed(Some(Sensed::new(MateSense::Same))),
            sensed(Some(Sensed::new(MateSense::Opposed))),
        ];
        for (i, a) in keys.iter().enumerate() {
            for b in &keys[i + 1..] {
                assert_ne!(a, b, "each sense keys distinctly");
            }
        }
    }

    /// A value's number written as the constant `0` keys apart from
    /// one with the same bits that is not: only the first makes the
    /// identity bundle.
    #[test]
    fn a_values_constant_zero_form_moves_the_key() {
        let zero = crate::expr::Expr::zero(crate::expr::Dimension::Angle);
        let defined = |var, _| match var == BY {
            true => crate::param_source::Known::By(&zero),
            false => crate::param_source::Known::Itself,
        };
        let bundle = [value(Coord::SPIN)];
        assert_ne!(
            key_over(&defined, &bundle),
            key(&bundle),
            "the constant zero and a free number key apart"
        );
    }
}

/// **A derived report's content key**: its tag, then its goldening
/// form verbatim.
///
/// One helper rather than one hasher per report, so every key in the
/// reporting lane is taken the same way over the same substrate — the
/// text that IS the report.
///
/// It lives HERE, beside [`KeyHasher`], rather than in
/// [`crate::report`] where its callers are, because
/// [`crate::mc`] needs it too, and that lane is the pure-`f64` advisory
/// estimator rather than a part of the certified reporting layer.
pub fn key_of(tag: u8, serialized: &str) -> ContentKey {
    let mut h = KeyHasher::new();
    h.write_tag(tag);
    h.write_str(serialized);
    h.finish()
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod name_feed_tests {
    //! A name's content-key feed keeps its own stack, and feeds the
    //! stream a descent level by level would.

    use super::memo::ContentKey;
    use super::{Fed, KeyHasher, SegFeed, feed_role_seg, feed_stable_name};
    use crate::names::{CapEnd, EntityKind, NameRef, Qualifier, RoleSeg, StableName};
    use crate::node::RecipeNodeId;

    fn key(name: &StableName) -> ContentKey {
        let mut h = KeyHasher::new();
        feed_stable_name(&mut h, name);
        h.finish()
    }

    /// The feed as a descent: each held name fed, whole, where its
    /// holder's segment meets it.
    fn descending(h: &mut KeyHasher, name: &StableName) {
        h.write_tag(match name.kind {
            EntityKind::Body => 1,
            EntityKind::Face => 2,
            EntityKind::Edge => 3,
            EntityKind::Vertex => 4,
        });
        h.write_id(name.node.0);
        h.write_u64(name.path.len() as u64);
        for seg in &name.path {
            let mut level = SegFeed(Vec::new());
            feed_role_seg(&mut level, seg);
            for item in level.0 {
                match item {
                    Fed::Tag(tag) => h.write_tag(tag),
                    Fed::U64(x) => h.write_u64(x),
                    Fed::Name(n) => descending(h, n),
                }
            }
        }
    }

    fn leaf(node: u64) -> StableName {
        StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, node),
            path: vec![RoleSeg::Cap(CapEnd::End, crate::RegionRef::Section)],
        }
    }

    /// **Caps over two regions key apart**, by the step that opens each
    /// and by its member. The key's other inputs are not enough to tell
    /// two selections of one body apart: only the ids that the naming
    /// key adds would, and an equal content key says equal content.
    #[test]
    fn a_caps_region_is_in_its_key() {
        use crate::RegionRef::{Drawn, Section};
        use crate::names::MeridianEnd;
        use crate::node::StepId;
        let step = |n| StepId::new(0, n);
        let k = crate::VarId::new(1, 9);
        let regions = [
            Section,
            Drawn {
                step: step(3),
                member: Vec::new(),
            },
            Drawn {
                step: step(4),
                member: Vec::new(),
            },
            Drawn {
                step: step(3),
                member: vec![(k, 0)],
            },
            Drawn {
                step: step(3),
                member: vec![(k, 1)],
            },
        ];
        let keys: std::collections::BTreeSet<ContentKey> = regions
            .iter()
            .flat_map(|r| {
                [
                    RoleSeg::Cap(CapEnd::End, r.clone()),
                    RoleSeg::RevolveCap(MeridianEnd::End, r.clone()),
                ]
            })
            .map(|seg| {
                key(&StableName {
                    path: vec![seg],
                    ..leaf(1)
                })
            })
            .collect();
        assert_eq!(keys.len(), 2 * regions.len());
    }

    /// **Each part of a letter's name is in its key**, for its wall, its
    /// corner and its cap: every character, the glyph and the contour.
    #[test]
    fn a_letters_name_is_in_its_key() {
        use crate::{CharId, LetterRef, ProfileEdgeRef, ProfileVertexRef, RegionRef};
        let step = crate::node::StepId::new(0, 3);
        let letter = |chars: &[u64], glyph, contour| LetterRef {
            chars: chars
                .iter()
                .map(|&n| CharId(crate::MintId::new(0, n)))
                .collect(),
            glyph,
            contour,
        };
        let letters = [
            letter(&[1], 0, 0),
            letter(&[2], 0, 0),
            letter(&[1, 2], 0, 0),
            letter(&[1], 1, 0),
            letter(&[1], 0, 1),
        ];
        let segs = |letter: &LetterRef| {
            let (letter, segment) = (letter.clone(), 0);
            let wall = ProfileEdgeRef::Letter {
                step,
                letter: letter.clone(),
                segment,
            };
            let corner = ProfileVertexRef::Letter {
                step,
                letter: letter.clone(),
                segment,
            };
            [
                RoleSeg::Lateral(wall.into()),
                RoleSeg::LateralEdge(corner),
                RoleSeg::Cap(CapEnd::End, RegionRef::Letter { step, letter }),
            ]
        };
        let keys: std::collections::BTreeSet<ContentKey> = (letters.iter())
            .flat_map(segs)
            .map(|seg| {
                key(&StableName {
                    path: vec![seg],
                    ..leaf(1)
                })
            })
            .collect();
        assert_eq!(keys.len(), 3 * letters.len());
    }

    /// `name` one level deeper, held in turn by each shape a segment
    /// holds a name in, beside payload the feed writes around it.
    fn wrap(name: StableName, level: usize) -> StableName {
        let r = NameRef::new(name.clone());
        let seg = match level % 5 {
            0 => RoleSeg::Member {
                at: vec![(crate::VarId::new(9, 9), 3)],
                of: r,
            },
            1 => RoleSeg::Fragment(Qualifier::Borders(vec![leaf(7), name])),
            2 => RoleSeg::BandCross {
                edge: NameRef::new(leaf(8)),
                band: vec![name],
                sense: crate::names::Sense::Enters,
            },
            3 => RoleSeg::SectionEdge { face: r },
            _ => RoleSeg::Seam {
                a: r,
                b: NameRef::new(leaf(9)),
            },
        };
        StableName {
            kind: EntityKind::Edge,
            node: RecipeNodeId::new(0, level as u64 + 10),
            path: vec![seg, RoleSeg::Fragment(Qualifier::Borders(Vec::new()))],
        }
    }

    /// **A piece outside any block keys as its bare locator did**; a
    /// member's piece keys apart from it and from every other member's.
    #[test]
    fn a_pieces_member_keys_only_where_it_has_one() {
        use crate::names::{PieceRole, ProfileEdgeRef};
        use crate::node::StepId;
        let step = StepId::new(0, 4);
        let wall = |member| StableName {
            kind: EntityKind::Face,
            node: RecipeNodeId::new(0, 1),
            path: vec![RoleSeg::Lateral(
                ProfileEdgeRef::Piece {
                    step,
                    role: PieceRole::Leg,
                    member,
                }
                .into(),
            )],
        };
        let bare = wall(Vec::new());
        let mut h = KeyHasher::new();
        h.write_tag(2);
        h.write_id(bare.node.0);
        h.write_u64(1);
        h.write_tag(super::seg_content_tag(super::SegTag::of(&bare.path[0])));
        h.write_tag(1);
        h.write_id(step.0);
        h.write_tag(1);
        assert_eq!(
            key(&bare),
            h.finish(),
            "no member, the bare locator's stream"
        );
        let index = crate::VarId::new(1, 9);
        let (zero, one) = (wall(vec![(index, 0)]), wall(vec![(index, 1)]));
        assert_ne!(key(&bare), key(&zero), "a member moves the key");
        assert_ne!(key(&zero), key(&one), "each member keys apart");
    }

    #[test]
    fn a_name_feeds_the_stream_a_descent_feeds() {
        let mut name = leaf(1);
        for level in 0..12 {
            name = wrap(name, level);
            let mut h = KeyHasher::new();
            descending(&mut h, &name);
            assert_eq!(key(&name), h.finish(), "at depth {level}");
        }
    }

    #[test]
    fn a_name_nested_past_every_stack_keys_on_the_smallest_stack() {
        test_utils::own_thread::on_the_smallest_stack(|| {
            let deep = |bottom| (0..20_000).fold(leaf(bottom), wrap);
            let (a, again, b) = (deep(1), deep(1), deep(2));
            assert_eq!(key(&a), key(&again), "one name, one key");
            assert_ne!(key(&a), key(&b), "a difference at the bottom moves the key");
        });
    }
}

/// **The scalar-generic test doors** ([`crate::test_support`] re-exports
/// them): here because they name [`EvalScalar`], which the evaluation
/// service's seam confines to this file and `parts.rs`.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod testing {
    use crate::test_support::evaluate_bound;

    /// **A drive's node store, outside a drive** (`super::store`): for
    /// runs of a document at the options it was made for, its entries
    /// read under the expression table `table` (`geom_core::sym::table`).
    pub struct Store<T: super::OwnRecord>(super::store::NodeStore<T>);

    impl<T: super::OwnRecord> Store<T> {
        /// An empty store for runs of `doc` at `opts`, under `table`.
        pub fn new(
            doc: &crate::Doc<crate::ProfileProgram>,
            opts: &crate::EvalOptions,
            table: Option<u64>,
        ) -> Self {
            Self(super::store::NodeStore::new(
                std::sync::Arc::new(super::store::ReadSets::of(doc)),
                super::PriorSeat::of(doc, opts, table),
            ))
        }

        /// A run of `doc` over `box_`, served from this store and
        /// filling it, at the default options.
        pub fn serve(
            &self,
            doc: &crate::Doc<crate::ProfileProgram>,
            box_: &crate::analysis::ParamBox,
            tol: geom_core::Tol,
        ) -> crate::Evaluation<T> {
            self.serve_at(doc, box_, &crate::EvalOptions::default(), tol)
        }

        /// [`Self::serve`] at the options `opts`.
        pub fn serve_at(
            &self,
            doc: &crate::Doc<crate::ProfileProgram>,
            box_: &crate::analysis::ParamBox,
            opts: &crate::EvalOptions,
            tol: geom_core::Tol,
        ) -> crate::Evaluation<T> {
            super::evaluate_served(
                doc,
                &self.0,
                &std::sync::Arc::new(box_.clone()),
                &crate::CancelToken::new(),
                opts,
                tol,
            )
            .unwrap_or_else(|run| crate::test_support::stopped(&run))
        }

        /// The results held.
        pub fn entries(&self) -> usize {
            self.0.size().entries
        }
    }

    /// **A drive with every held entry of its node store answered as a
    /// duplicate** (`crate::drive::Schedule::EveryHeldADuplicate`): a
    /// schedule a parallel drive can take at any node, forced at all of
    /// them. A debug build checks each duplicate against the held entry
    /// (`store::Duplicate::check`).
    ///
    /// # Errors
    ///
    /// As [`crate::drive::drive`].
    pub fn drive_forcing_duplicates(
        doc: &crate::Doc<crate::ProfileProgram>,
        analyzed: &crate::analysis::AnalyzedBox,
        config: &crate::drive::DriveConfig,
        stop: &crate::Stop,
        tol: geom_core::Tol,
    ) -> Result<crate::drive::ParamBoxVerdict, crate::drive::DriveRefusal> {
        crate::drive::drive_scheduled(
            doc,
            analyzed,
            config,
            crate::drive::Schedule::EveryHeldADuplicate,
            stop,
            tol,
        )
    }

    /// **A drive with about a third of its held entries answered as
    /// duplicates**, chosen by key and `seed`
    /// (`crate::drive::Schedule::SomeHeldDuplicates`):
    /// a leaf is served some nodes and computes others, so a node it
    /// computes is built over records other leaves built, and the debug
    /// check (`store::Duplicate::check`) compares such a node with the
    /// entry another leaf built over its own.
    ///
    /// # Errors
    ///
    /// As [`crate::drive::drive`].
    pub fn drive_forcing_some_duplicates(
        doc: &crate::Doc<crate::ProfileProgram>,
        analyzed: &crate::analysis::AnalyzedBox,
        config: &crate::drive::DriveConfig,
        seed: u64,
        stop: &crate::Stop,
        tol: geom_core::Tol,
    ) -> Result<crate::drive::ParamBoxVerdict, crate::drive::DriveRefusal> {
        crate::drive::drive_scheduled(
            doc,
            analyzed,
            config,
            crate::drive::Schedule::SomeHeldDuplicates(seed),
            stop,
            tol,
        )
    }

    /// **A scalar a test evaluates at, whichever door its runs take**: a
    /// scalar that is its own build of record through
    /// [`crate::evaluate`], a dual through [`evaluate_bound`]. What a test
    /// helper generic over its scalar is bounded on, since the two doors
    /// take different arguments and a dual has no record-free one.
    pub trait AnyEvaluate: crate::eval::EvalScalar {
        /// This scalar's evaluation of `doc`, through its own door.
        fn evaluate_here(
            doc: &crate::Doc<crate::ProfileProgram>,
            prior: Option<&crate::Evaluation<Self>>,
            cancel: &crate::CancelToken,
            opts: &crate::EvalOptions,
            tol: geom_core::Tol,
        ) -> crate::Evaluation<Self>;
    }

    // The scalars `topo::AtRestPolicy` is implemented for, each once:
    // the own-record ones through `evaluate`, the dual through
    // `evaluate_bound`. Not two blanket impls over `OwnRecord` and
    // `BoundToRecord`: coherence does not read the two `Finished` types
    // apart (rust-lang/rust#20400), so it takes them as overlapping. A
    // scalar missing from this list is a compile error at the first
    // helper that evaluates at it, not a run at the wrong door.
    macro_rules! own_record_evaluates {
        ($($t:ty),* $(,)?) => {$(
            impl AnyEvaluate for $t {
                fn evaluate_here(
                    doc: &crate::Doc<crate::ProfileProgram>,
                    prior: Option<&crate::Evaluation<Self>>,
                    cancel: &crate::CancelToken,
                    opts: &crate::EvalOptions,
                    tol: geom_core::Tol,
                ) -> crate::Evaluation<Self> {
                    crate::test_support::evaluate(doc, prior, cancel, opts, tol)
                }
            }
        )*};
    }

    own_record_evaluates!(f64, geom_core::Interval);
    #[cfg(feature = "probe")]
    own_record_evaluates!(geom_core::Probe);

    impl<B> AnyEvaluate for geom_core::Sym<B>
    where
        geom_core::Sym<B>: crate::eval::OwnRecord,
    {
        fn evaluate_here(
            doc: &crate::Doc<crate::ProfileProgram>,
            prior: Option<&crate::Evaluation<Self>>,
            cancel: &crate::CancelToken,
            opts: &crate::EvalOptions,
            tol: geom_core::Tol,
        ) -> crate::Evaluation<Self> {
            crate::test_support::evaluate(doc, prior, cancel, opts, tol)
        }
    }

    impl<B, D> AnyEvaluate for geom_core::Dual<B, D>
    where
        geom_core::Dual<B, D>: crate::eval::BoundToRecord,
    {
        fn evaluate_here(
            doc: &crate::Doc<crate::ProfileProgram>,
            prior: Option<&crate::Evaluation<Self>>,
            cancel: &crate::CancelToken,
            opts: &crate::EvalOptions,
            tol: geom_core::Tol,
        ) -> crate::Evaluation<Self> {
            evaluate_bound(doc, prior, cancel, opts, tol)
        }
    }

    /// [`AnyEvaluate::evaluate_here`] at `T`: the generic test helper's
    /// call.
    pub fn evaluate_any<T: AnyEvaluate>(
        doc: &crate::Doc<crate::ProfileProgram>,
        prior: Option<&crate::Evaluation<T>>,
        cancel: &crate::CancelToken,
        opts: &crate::EvalOptions,
        tol: geom_core::Tol,
    ) -> crate::Evaluation<T> {
        T::evaluate_here(doc, prior, cancel, opts, tol)
    }
}
