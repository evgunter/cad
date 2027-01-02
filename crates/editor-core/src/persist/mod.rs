//! Persistence: the ratified text format of M4 PR 6.
//!
//! # No schema version, on purpose
//!
//! This format carries NO hand-maintained schema version, no migration
//! chain and no bump-coordination convention. Schema breaks are not at
//! all a problem, because this is not released yet: no document exists
//! outside this repository, and every checked-in document is a
//! regenerable artifact (the tour writes the corpus; the fixtures
//! re-bless from their authoring functions). A format change therefore
//! needs no version, no migration and no coordination — regenerate the
//! corpus and move on. Versioning returns as Band-4 work the day a
//! document ships to someone (`docs/DESIGN.md`, the Band 4 roadmap
//! line).
//!
//! What stays is one door for the VOCABULARY question: a file this
//! build cannot read refuses TYPED ([`PersistError::Unreadable`]) with
//! [`REGENERATE_RECOURSE`], carried by the deserializer's own
//! rejection of unknown or missing vocabulary — serde_json names the
//! variant or field it could not place, and the refusal forwards that
//! name. (It is one of two doors a body's typed rejection can take:
//! the other is [`PersistError::Dimension`], for the one rejection
//! that is not about vocabulary at all — see below.) Both directions
//! of growth follow from that one door. An OLDER document lacking
//! vocabulary this build has since grown (a new node arm, a new
//! optional field) never names it, so it loads — additive growth
//! invalidates nothing. Growth that adds a rule every document must
//! meet is a break instead, and refuses at the structural walk that
//! states the rule rather than at this door: a document written before
//! each operation defined its outputs holds none of them, and refuses
//! [`SnapshotError::OutputSignature`] with the same recourse. A NEWER document carrying a field this build
//! lacks refuses **where the wire type owning the field carries
//! `deny_unknown_fields`**: a stale reader must not silently drop
//! data. The precondition is the ATTRIBUTE and not the field — a
//! declaration with a named field and no attribute takes the stray key
//! and drops it — and this format does not carry the attribute
//! everywhere its own rule needs one
//! (`work/bind/census-sees-an-inert-attribute-but-not-a-missing-one.md`
//! is the class, and holds the question of what would detect the next
//! one — a tracker path deleted at its program's close is recoverable
//! in git history),
//! so the rule above is what this format means by a stale reader and
//! not a property its types enforce everywhere it is asserted. Where a
//! declaration has no named field ANYWHERE the attribute is inert: a
//! unit or tuple-variant enum refuses an unknown VARIANT
//! unconditionally, with it or without it. A BREAKING change — a field
//! made required, a spelling retired — refuses naming the field or the
//! variant, and owes the attribute nothing: a field this build
//! requires and does not find refuses under its own name. The recourse
//! is the one sentence it always was, and it is also on
//! [`PersistError::HeaderId`], because a document from before the
//! `id:` line is a file this build cannot read too.
//!
//! Which arm a refusal lands on is decided by serde_json's own
//! classification of its failure and, for the `Data` class alone, by
//! whether a rebuild recorded a typed refusal on its way out — the one
//! statement of that seam, with its executed edges, is on
//! [`parse_err`], and how the typed value travels is
//! [`refusal`]'s subject. No message is inspected either way.
//!
//! That second input is what splits the `Data` class in two.
//! [`PersistError::Dimension`] is the arm for a body the reader
//! accepted and the DIMENSION checker refused, and it is deliberately
//! not [`PersistError::Unreadable`]: nothing about it is vocabulary
//! this build lacks, so [`REGENERATE_RECOURSE`] would be advice that
//! reproduces the refusal. Every route to it is a rebuild through the
//! same smart constructors an author calls — [`crate::expr::Expr`]'s
//! and [`crate::expr::UnitSym`]'s closed-table
//! lookup — so the refusal
//! a file earns is the one its authoring would have earned.
//!
//! # Format (spec D1)
//!
//! A save is TEXT: an `id: <32 lowercase hex>` header line naming the
//! document's identity (ASM-1 D-6 — the workspace scan reads it
//! without parsing the body), then a JSON body `{ "snapshot": <Doc> }`
//! — the document's current state. Beside the snapshot stands `"files"`,
//! where it names any: each file that the document holds, a font's or an
//! import's, in base64 under the SHA-256 of its bytes, once however many
//! hold it. The snapshot spells a file by its hash, so its canonical bytes and
//! its pin do too, and whoever keeps those bytes keeps the files beside
//! them ([`Version`]). (One known hatch, pinned rather
//! than closed: serde's derived struct visitor also accepts the field
//! POSITIONALLY, so a body spelled `[<snapshot>]` loads. No writer
//! produces it, the loaded document still walks every validator, and
//! closing it would mean a hand-written visitor for a struct that
//! exists only to be derived —
//! `tests/bool13_r1_probes.rs::a_positional_array_body_loads` is the
//! pin.) JSON via
//! `serde_json` is the ratified shape's PR-spec aesthetic choice
//! (REPORTED): floats serialize through ryu (shortest round-trip —
//! exactly D2's contract), parse errors carry line/column (typed
//! position info), map keys with integer newtypes work natively, and
//! the format is universally diffable/greppable. Structural map keys
//! (the appearance store's [`crate::StableName`]s) serialize as pair
//! LISTS ([`pairs`]) — structural, not stringified.
//!
//! # What persists (spec D3)
//!
//! A save file holds the document's STATE (GQ3,
//! `crates/viewer/GUI-DESIGN.md`): the document id, nodes, parameters,
//! expressions, witness bytes (hex, bit-exact), the appearance store
//! (records incl. D7 metadata), node labels and recorded ε. No edit
//! history is in it: the folder's store keeps the document's history
//! apart from its file (`crates/editor-core/ASSEMBLY.md` AQ1).
//! Deliberately NOT persisted: evaluations, name tables,
//! memo/content/naming keys, arena anything — and the profile
//! programs' REPLAYED SEGMENTS (vertices/bulges/joints are replay
//! products of the stored programs; V3: caches live in the evaluation
//! memo, never on disk) — all of it re-derives on evaluation, and the
//! save/load/replay-identity CI row pins that the re-derivation is
//! bit-identical.
//!
//! # Doors (fail loud, D2; DESIGN engineering convention 2)
//!
//! Every direction-independent document check lives in ONE shared
//! validator ([`check`]'s `validate_document`: non-finite floats
//! ([`NonFiniteSite`]), profile-program structure faults
//! ([`PersistError::ProfileProgram`]), the structural document invariants
//! ([`SnapshotError`])), invoked by BOTH doors — a document that
//! would refuse to load cannot be saved, by construction rather than
//! by mirrored sweeps.
//!
//! - Save runs the shared validator on the in-memory document —
//!   everything the LOAD side would refuse, refused before a byte is
//!   written (never an unloadable file); `-0.0` is data and
//!   round-trips.
//! - Load walks the header → typed deserialize (expression REBUILD
//!   through the dimension-checking constructors and the wire-only
//!   canonical-set rule, [`wire`]) → the shared validator → ε
//!   reconciliation (D4). No silent best-effort loads, ever. A rebuild refusal keeps
//!   its STRUCTURE across the deserializer, which gives it nowhere to
//!   put one ([`refusal`]), and refuses as
//!   [`PersistError::Dimension`] carrying the document layer's own
//!   [`crate::expr::DimensionError`].
//!
//! # ε wiring (spec D4)
//!
//! The document records its ε, and one process has one ε. Whoever calls
//! [`load`] holds the run's [`Tol`], so the run has committed its ε
//! already, and a bit-different recorded ε refuses loudly
//! ([`PersistError::ToleranceConflict`]). A program that means to run at
//! a document's ε commits it first ([`Tolerance::init_document_eps`]).
//! [`crate::eval::evaluate`] enforces the same invariant per run.

pub mod base64;
mod canon;
pub(crate) mod check;
pub mod hexbytes;
pub(crate) mod jsontext;
pub(crate) mod nesting;
pub(crate) mod pairs;
/// The refusal channel. `pub(crate)` for its `record` alone: the
/// display-unit door that records into it is `crate::expr`'s, outside
/// this module, and the module's own docs name every recorder.
pub(crate) mod refusal;
pub(crate) mod strict;
mod vars;
mod version;
pub(crate) mod wire;

use crate::Said;
use crate::say;
use std::collections::BTreeMap;

use geom_core::tolerance::{EpsFloor, Tolerance, ToleranceError};

use crate::file::{File, FileHash};
use crate::ident::DocumentId;
use crate::node::{Node, RecipeNodeId};
use crate::program::{ProfileDoc, ProfileProgram};
use crate::sentence::{Labelled, Labels, Staged};
use crate::var::{Var, VarId};
use geom_core::Tol;

pub use canon::{canonical_bytes, content_pin};
pub use check::{
    FileIdBreak, IndexSeatFault, NonFiniteSite, OutputFault, SectionIdBreak, SelectionBodyFault,
    SnapshotError, StrutIdBreak,
};
pub use version::{Version, files_named};

/// The serialized body under the header (D1).
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct FileBody {
    /// The document snapshot, as parsed: a [`ProfileDoc`] only once
    /// [`load`] has run the shared validator over it.
    snapshot: SnapshotWire,
    /// The bytes of each file that the snapshot spells by its hash.
    #[serde(default, with = "strict::files")]
    files: BTreeMap<FileHash, File>,
}

impl FileBody {
    /// The document with its files in it, which no check has judged yet.
    fn into_unchecked(self) -> Result<ProfileDoc, PersistError> {
        self.snapshot.into_unchecked(&self.files)
    }
}

/// **The reading half of [`crate::Doc`]'s wire**, and the one
/// deserializer that reaches a document: `Doc` derives `Serialize`
/// alone, so a document built from bytes is one [`load`] has judged.
/// Field for field `Doc`'s, under the same names and `with` modules,
/// so the two halves spell one format. [`Self::into_unchecked`] names
/// every field of both, so neither gains a FIELD the other lacks; the
/// field attributes (`with`, `default` here, `skip_serializing_if` on
/// `Doc`) are kept in step by hand. A refusal says the type the file
/// spells (`expected struct Doc`), as it did when `Doc` read itself.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields, expecting = "struct Doc")]
struct SnapshotWire {
    id: DocumentId,
    mint: crate::mint::Mint,
    #[serde(with = "strict::nodes")]
    nodes: BTreeMap<RecipeNodeId, Node<ProfileProgram, VarId, FileHash>>,
    #[serde(with = "strict::vars")]
    vars: BTreeMap<VarId, vars::SavedVar>,
    #[serde(default, with = "strict::var_names")]
    var_names: BTreeMap<VarId, crate::doc::VarName>,
    epsilon: f64,
    #[serde(with = "strict::witnesses")]
    witnesses: BTreeMap<RecipeNodeId, crate::witness::WitnessDatum>,
    #[serde(with = "strict::doc_metadata")]
    metadata: BTreeMap<String, String>,
    #[serde(with = "pairs")]
    appearance: crate::appearance::AppearanceMap,
    #[serde(default, with = "strict::labels")]
    labels: BTreeMap<RecipeNodeId, crate::Label>,
    #[serde(default)]
    product: Option<VarId>,
}

impl SnapshotWire {
    /// The parsed fields, and the files that they name from `files`, as a
    /// document no check has judged yet: [`load`]'s and
    /// [`Version::load`]'s, which validate it before anything else sees
    /// it, [`load_refusal_said`]'s, which only looks ids up, and
    /// [`snapshot_unchecked`]'s, the test fixture's.
    ///
    /// # Errors
    ///
    /// [`PersistError::FileMissing`] for a file that `files` lacks, and
    /// [`PersistError::FileUnnamed`] for one that the fields do not name.
    fn into_unchecked(self, files: &BTreeMap<FileHash, File>) -> Result<ProfileDoc, PersistError> {
        let Self {
            id,
            mint,
            nodes,
            vars,
            var_names,
            epsilon,
            witnesses,
            metadata,
            appearance,
            labels,
            product,
        } = self;
        let named: std::collections::BTreeSet<_> = (vars.values())
            .filter_map(vars::SavedVar::file)
            .chain(nodes.values().filter_map(|node| node.file().copied()))
            .collect();
        let missing = |file| PersistError::FileMissing { file };
        let mut vars = (vars.into_iter())
            .map(|(id, var)| Ok((id, var.with(files)?)))
            .collect::<Result<BTreeMap<VarId, Var>, _>>()
            .map_err(missing)?;
        let nodes = (nodes.iter())
            .map(|(&id, node)| {
                let held = |file: &FileHash| files.get(file).cloned().ok_or(*file);
                Ok((id, node.try_map_file(ProfileProgram::clone, held)?))
            })
            .collect::<Result<BTreeMap<RecipeNodeId, Node<ProfileProgram>>, _>>()
            .map_err(missing)?;
        if let Some(&file) = files.keys().find(|file| !named.contains(file)) {
            return Err(PersistError::FileUnnamed { file });
        }
        // The file leaves the world out ([`strict::vars`]).
        vars.insert(VarId::WORLD, Var::world());
        Ok(crate::Doc {
            id,
            mint,
            nodes: nodes.into(),
            vars: vars.into(),
            var_names: var_names.into(),
            epsilon,
            witnesses,
            metadata,
            appearance,
            labels: labels.into(),
            product,
            kept: crate::kept::Kept::default(),
        })
    }
}

/// Typed persistence refusal (spec D2 — never a silent best-effort
/// load, never a stringly error at the API).
#[derive(Debug, Clone, PartialEq)]
pub enum PersistError {
    /// A non-finite float in the document, naming the
    /// site (D2: the kernel never legitimately produces NaN/inf —
    /// this is a surfaced bug, not data). Shared-validator check; in
    /// practice a save-door refusal, since JSON's lack of non-finite
    /// tokens makes it unreachable post-parse.
    NonFinite {
        /// Where the non-finite value sits.
        site: NonFiniteSite,
    },
    /// A profile PROGRAM structure fault (LIB-SWITCH §4h; the retired
    /// stored-joint refusal's successor): what no edit can be on the way
    /// to, which the edit door refuses too. The payload is `pub`, so
    /// an in-crate bug can build one without passing an edit door, and
    /// a parsed file can carry the same corruption. Shared-validator
    /// check: save refuses before a byte is written, load refuses with
    /// the SAME diagnostics.
    ///
    /// The order of a chain's steps, geometry refusals, resolve failures
    /// and validate refusals (a bowtie loop, even one drawn in literals)
    /// deliberately PASS this door: they are legal at rest, surfaced as typed node
    /// errors at evaluation (the validate class as
    /// [`crate::NodeErrorKind::Profile`]).
    ProfileProgram {
        /// The profile node carrying the fault, spoken from the
        /// document the validator judges.
        node: crate::SpokenNode,
        /// The edit door's own refusal of it
        /// ([`crate::ProfileProgram::door_fault`],
        /// [`crate::program::ProfilePayload::path_fault`]).
        refusal: Box<crate::ProgramRefusal>,
    },
    /// A document parameter's distribution breaks an E2 invariant
    /// (ERROR-DESIGN E2; finiteness is [`Self::NonFinite`]'s half).
    /// Shared-validator check, by the same `Distribution::check` the
    /// edit door runs: save refuses before a byte is written, and a
    /// hand-written file refuses at LOAD with the same diagnostics —
    /// never a best-effort load.
    Distribution {
        /// The parameter carrying the fault.
        var: crate::spoken::SpokenVar,
        /// The invariant that failed.
        fault: crate::distribution::DistributionFault,
    },
    /// A document parameter's authored display unit does not MEASURE
    /// the dimension it was declared with — `mm` on an `Angle`
    /// parameter (LIB-SWITCH §4g's `DisplayUnitMismatch`, at the
    /// document-parameter carrier rather than at a literal).
    ///
    /// Reachable two ways, which is why it is a validator walk and not
    /// a door check: the `FreeVar` payload is `pub`, and a file can
    /// pair any dimension with any table symbol. The AUTHORING doors
    /// ([`crate::FreeVar::written_length`] /
    /// [`crate::FreeVar::written_angle`]) cannot produce one — they
    /// take a typed carrier whose unit already agrees. Shared-validator
    /// check, so save refuses before a byte is written and load refuses
    /// with the same diagnostics.
    ///
    /// An OFF-TABLE symbol is a different fault and refuses earlier, at
    /// the token, in `UnitSym`'s `Deserialize` — this walk sees only
    /// units that are rows of the table.
    DisplayUnit {
        /// The parameter carrying the fault.
        var: crate::spoken::SpokenVar,
        /// The dimension the unit measures.
        unit: crate::expr::Dimension,
        /// The dimension the parameter was declared with.
        declared: crate::expr::Dimension,
    },
    /// The serializer itself failed (I/O-free here, so effectively
    /// unreachable; surfaced rather than swallowed).
    Serialize {
        /// The serializer's message.
        message: String,
    },
    /// The file has no parseable `id: <32 lowercase hex>` header line
    /// (the workspace scan reads identity from the header without
    /// parsing the body; canonical spelling only). Carries
    /// [`REGENERATE_RECOURSE`]: a document written before the `id:`
    /// line existed lands here, and it is a file this build cannot
    /// read exactly as an [`Self::Unreadable`] body is.
    HeaderId {
        /// What the id line looked like (truncated).
        found: String,
    },
    /// The header's `id:` line and the snapshot's own id field
    /// disagree — a tampered or hand-assembled file (the save door
    /// writes the snapshot's id, so the two agree by construction).
    IdMismatch {
        /// The id the header line names.
        header: DocumentId,
        /// The id the snapshot carries.
        snapshot: DocumentId,
    },
    /// The document names a file whose bytes are not with it: not in the
    /// saved file, or not in the store that keeps the version.
    FileMissing {
        /// The file.
        file: FileHash,
    },
    /// The bytes given for a file are not the ones that its name is the hash
    /// of. Nothing is saved with them, so no good file is written over.
    FileMismatched {
        /// The file.
        file: FileHash,
    },
    /// A saved file carries a file that its document does not name, which no
    /// save writes.
    FileUnnamed {
        /// The file.
        file: FileHash,
    },
    /// The body was rejected by the JSON reader BEFORE this build's
    /// types were consulted — serde_json's `Syntax`/`Eof` classes: a
    /// syntax error, a truncated file, a non-finite token, a numeric
    /// literal outside `f64` (see [`parse_err`] for the executed edges).
    /// Position only, no recourse: these bytes are not a stale
    /// document, and "regenerate" is not the diagnosis. Position is
    /// serde_json's (1-based line/column into the BODY, i.e. after the
    /// header line).
    Parse {
        /// Line within the body.
        line: usize,
        /// Column within the line.
        column: usize,
        /// The parser's message.
        message: String,
    },
    /// The body passed the JSON reader and this build's TYPES rejected
    /// it — serde_json's `Data` class (the seam is stated once, on
    /// [`parse_err`]): a variant or field this build has no name for,
    /// a required field it lacks, a wrong type, a duplicate key.
    /// `detail` is the deserializer's own words and the offending name
    /// is in there. A DIMENSION refusal is the one `Data` failure that
    /// does not land here: it has a typed value to carry and carries it
    /// ([`Self::Dimension`]). Both directions of growth meet this arm
    /// or none (module docs): an OLDER document that merely lacks
    /// vocabulary
    /// grown since does NOT land here — it loads; an OLDER document
    /// missing a field since made required lands here naming it; a
    /// NEWER document carrying a field this build lacks lands here
    /// naming it **where the owning wire type carries
    /// `deny_unknown_fields`**, and is silently dropped where it does
    /// not — the module docs state the rule, the hole in it and the
    /// row that tracks the hole. The recourse is
    /// [`REGENERATE_RECOURSE`].
    Unreadable {
        /// Line within the body (serde_json's 1-based position).
        line: usize,
        /// Column within the line.
        column: usize,
        /// The deserializer's message, naming the vocabulary it could
        /// not place.
        detail: String,
    },
    /// The body parsed and the document layer's dimension checker
    /// refused one of its values on rebuild.
    ///
    /// **Three routes, one arm**, because they are one fault:
    /// [`wire::WireExpr::rebuild`] and its measurement twin re-run the
    /// authoring constructors (so a file cannot carry a tree the
    /// authoring API refuses), and [`crate::expr::UnitSym`]'s
    /// `Deserialize` runs the same closed-table lookup for a display
    /// unit stored beside a document PARAMETER. An off-table symbol is
    /// the same `UnknownDisplayUnit` wherever it sits, and answering
    /// it differently by route would be one fault crossing one door
    /// under two classes with contradictory recourse.
    ///
    /// The refusal crosses whole, not as prose: this is the load
    /// door's half of the bindings' never-strings contract, and the
    /// structure is what lets a caller branch on WHICH check failed
    /// rather than read a sentence. How a typed value leaves a
    /// `Deserialize` impl at all is [`refusal`]'s subject.
    ///
    /// Not [`Self::Unreadable`], although serde_json classes both as
    /// `Data` (see [`parse_err`]): these bytes are not a document this
    /// build has lost the vocabulary for, so [`REGENERATE_RECOURSE`] is
    /// the wrong advice — regenerating a file whose expression is
    /// dimensionally wrong produces the same refusal. What is wrong is
    /// the expression.
    Dimension {
        /// Line within the body (serde_json's 1-based position).
        line: usize,
        /// Column within the line.
        column: usize,
        /// The document layer's own refusal.
        error: crate::expr::DimensionError,
    },
    /// The body holds an index written before binders: `index(N)` with
    /// no seat in a binder (D10 `[repetition]`). A free index outside a
    /// binder retired with them, so the file is no document this build
    /// reads, and regenerating it cannot help: its pattern is rewritten
    /// as a binder that yields what reads the index.
    IndexBeforeBinders {
        /// Line within the body (serde_json's 1-based position).
        line: usize,
        /// Column within the line.
        column: usize,
    },
    /// The snapshot violates a document invariant — a parsed one on
    /// load, or an in-memory one at save (which would have written an
    /// unloadable file; shared-validator check).
    Snapshot(SnapshotError),
    /// The document's recorded ε conflicts with the ε this process
    /// already committed (D4: one process = one ε; refuse loudly).
    ToleranceConflict {
        /// The process's committed ε.
        process: f64,
        /// The document's recorded ε.
        document: f64,
    },
    /// The document's recorded ε is not a valid tolerance.
    ToleranceInvalid {
        /// The recorded value.
        value: f64,
        /// The run's K, which it was asked at.
        k: f64,
    },
}

/// The one recourse sentence a [`PersistError::Unreadable`] and a
/// [`PersistError::HeaderId`] end on — composed EXACTLY once per
/// message (the shared-recourse-carrier discipline, D4 ¶1 addendum).
/// Public so callers can assert on it without restating prose.
pub const REGENERATE_RECOURSE: &str = "regenerate the file from its source recipe with a current build \
     (every saved document replays from source; this kernel is \
     unreleased and writes no old-format files)";

impl core::fmt::Display for PersistError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", Labelled(self, Labels::Kept))
    }
}

// The stage word is this door's only label: a carrier that names the
// stage itself (a store's "refused to load") renders the sentence alone.
impl Staged for PersistError {
    const STAGE: &'static str = "persist";

    fn say_labelled(
        &self,
        f: &mut crate::Sentence,
        _: Labels,
        by: crate::Speaker<'_>,
    ) -> core::fmt::Result {
        self.fmt_said(f, by)
    }
}

/// The refusal under its stage word, each node it captured mentioned in
/// the speaker's document.
impl crate::Say for PersistError {
    fn say(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        crate::sentence::Labelled::<Self>::open(f, Labels::Kept)?;
        self.fmt_said(f, by)
    }
}

impl PersistError {
    /// The sentence after the stage word, each node mentioned by `by`.
    fn fmt_said(&self, f: &mut crate::Sentence, by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::NonFinite { site } => say!(f, "non-finite float at ", Said(&site, by)),
            Self::ProfileProgram { node, refusal } => {
                say!(f, by.mention(node), "'s program: ", Said(refusal, by))
            }
            Self::Distribution { var, fault } => {
                say!(f, by.var(var), format_args!(": {fault}"))
            }
            Self::DisplayUnit {
                var,
                unit,
                declared,
            } => say!(
                f,
                by.var(var),
                format_args!(
                    " is declared {declared} but its display \
                 unit measures {unit}"
                )
            ),
            Self::Serialize { message } => write!(f, "serializer failed: {message}"),
            Self::HeaderId { found } => {
                write!(
                    f,
                    "no `id: <32 lowercase hex>` header line (found: {found:?}) — \
                     {REGENERATE_RECOURSE}"
                )
            }
            Self::IdMismatch { header, snapshot } => write!(
                f,
                "header id {header} disagrees with the snapshot's id {snapshot} — \
                 tampered or hand-assembled file"
            ),
            Self::Parse {
                line,
                column,
                message,
            } => write!(f, "body line {line} column {column}: {message}"),
            Self::Unreadable {
                line,
                column,
                detail,
            } => write!(
                f,
                "this build cannot read the document (body line {line} column \
                 {column}: {detail}) — {REGENERATE_RECOURSE}"
            ),
            Self::Dimension {
                line,
                column,
                error,
            } => write!(
                f,
                "body line {line} column {column}: refused by the document \
                 layer's dimension checker: {error}"
            ),
            Self::IndexBeforeBinders { line, column } => write!(
                f,
                "body line {line} column {column}: an index written before binders \
                 (`index(N)` with no seat): a free index outside a binder is retired. {}",
                crate::sentence::Recourse(
                    "rewrite its pattern as a binder `{k in 0..N: …}` that yields what reads `k`"
                )
            ),
            Self::Snapshot(e) => say!(f, "invalid snapshot: ", Said(&e, by)),
            Self::FileMissing { file } => write!(
                f,
                "the document names the file {file}, and its bytes are not with the document. {}",
                crate::sentence::Recourse(
                    "take the document again, whole, from where it was saved"
                )
            ),
            Self::FileMismatched { file } => write!(
                f,
                "the bytes of the file {file} are not the ones that it is named by. {}",
                crate::sentence::Recourse(
                    "take the file again from where it came, and put it in again"
                )
            ),
            Self::FileUnnamed { file } => write!(
                f,
                "the saved document carries the bytes of {file}, which it does not name. {}",
                crate::sentence::Recourse(
                    "take the document again, whole, from where it was saved"
                )
            ),
            Self::ToleranceConflict { process, document } => write!(
                f,
                "document ε {document:e} conflicts with the process ε {process:e} \
                 (one process, one ε)"
            ),
            Self::ToleranceInvalid { value, k } => {
                let floor = EpsFloor { k: *k };
                write!(f, "recorded ε {value:e} is not admissible: {floor}")
            }
        }
    }
}

impl core::error::Error for PersistError {}

/// Serializes `doc` into the current text format.
///
/// # Errors
///
/// Every arm of the shared validator (module docs — the same checks
/// load runs): [`PersistError::NonFinite`] naming the site of any
/// NaN/inf in the document (D2), [`PersistError::ProfileProgram`], and
/// [`PersistError::Snapshot`] for a document whose structural
/// invariants are broken (an unloadable file, refused before it
/// exists). Plus [`PersistError::FileMismatched`] for a file whose bytes
/// are not its own, and [`PersistError::Serialize`] if the JSON writer
/// itself fails.
pub fn save(doc: &ProfileDoc, tol: Tol) -> Result<String, PersistError> {
    check::validate_document(doc, tol)?;
    let body = SerBody {
        snapshot: doc,
        files: whole_files(doc.files())?,
    };
    // Written compact inside the writing door, so a stable name of any
    // depth writes one level at a time (`names::nest`), then laid out
    // as `to_string_pretty` lays it out, compact past the load door's
    // nesting limit (`jsontext::pretty`).
    let json = crate::names::write_door(|| serde_json::to_string(&body)).map_err(|e| {
        PersistError::Serialize {
            message: e.to_string(),
        }
    })?;
    let json = jsontext::pretty(&json);
    // The `id:` header line duplicates the snapshot's id (ASM-1 D-6)
    // so a workspace scan reads identity without parsing the body;
    // load verifies the two agree.
    Ok(format!("id: {}\n{json}\n", doc.id()))
}

/// `files`, each of which is the bytes that its name is the hash of.
fn whole_files(files: BTreeMap<FileHash, File>) -> Result<BTreeMap<FileHash, File>, PersistError> {
    match (files.iter()).find(|(name, file)| FileHash::of_bytes(file.bytes()) != **name) {
        Some((&file, _)) => Err(PersistError::FileMismatched { file }),
        None => Ok(files),
    }
}

/// The body as save writes it, borrowing; [`FileBody`] is the body as
/// load reads it.
#[derive(serde::Serialize)]
struct SerBody<'a> {
    snapshot: &'a ProfileDoc,
    #[serde(skip_serializing_if = "BTreeMap::is_empty", with = "strict::files")]
    files: BTreeMap<FileHash, File>,
}

/// Parses, validates and ε-reconciles a saved document. See the module
/// docs for the door sequence; every failure is a typed
/// [`PersistError`].
///
/// # Errors
///
/// Every arm of [`PersistError`] except `Serialize` (`NonFinite` is
/// guarded by the shared validator but unreachable post-parse — JSON
/// carries no non-finite tokens, so those bytes refuse as `Parse`).
pub fn load(text: &str, tol: Tol) -> Result<ProfileDoc, PersistError> {
    // The header carries the document's id (ASM-1 D-6); it is parsed
    // before the body so a malformed header refuses in header terms,
    // then verified against the snapshot below.
    let (header_id, body_text) = parse_id_line(text)?;
    let doc = parse_body(body_text)?.into_unchecked()?;
    loaded(header_id, doc, tol)
}

/// The checks of [`load`] after the parse, of the document `doc` in a file
/// or a store that names it `header_id`.
fn loaded(header_id: DocumentId, doc: ProfileDoc, tol: Tol) -> Result<ProfileDoc, PersistError> {
    // Header/snapshot id agreement (ASM-1 D-6): the save door writes
    // the snapshot's own id, so disagreement is tampering, refused.
    if header_id != doc.id() {
        return Err(PersistError::IdMismatch {
            header: header_id,
            snapshot: doc.id(),
        });
    }
    // The ONE shared validator — the same call the save door makes
    // (convention 2): a parsed document passes exactly the checks an
    // in-memory document must pass to be saved.
    check::validate_document(&doc, tol)?;
    reconcile_epsilon(doc.epsilon(), tol)?;
    Ok(doc)
}

/// The snapshot `text` spells, parsed and NOT validated — the test
/// fixture [`crate::test_support::past_the_load_door`]'s, and nothing
/// else's.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn snapshot_unchecked(text: &str) -> Result<ProfileDoc, PersistError> {
    let (_header_id, body_text) = parse_id_line(text)?;
    parse_body(body_text)?.into_unchecked()
}

/// D4's ε wiring: the document's recorded ε is the one the run has
/// committed.
fn reconcile_epsilon(eps: f64, tol: Tol) -> Result<(), PersistError> {
    match Tolerance::init_document_eps(eps) {
        Ok(()) => Ok(()),
        Err(ToleranceError::AlreadyInitialized { current, .. }) => {
            if current.eps.to_bits() == eps.to_bits() {
                Ok(())
            } else {
                Err(PersistError::ToleranceConflict {
                    process: current.eps,
                    document: eps,
                })
            }
        }
        // Unreachable past the snapshot check, which asks the same rule at
        // the same K (`geom_core::tolerance::eps_admissible`) and refuses an
        // inadmissible ε as `SnapshotError::EpsilonInvalid` first.
        Err(_) => Err(PersistError::ToleranceInvalid {
            value: eps,
            k: tol.get().k,
        }),
    }
}

/// Splits the `id: <32 lowercase hex>` header line from the body.
/// Canonical spelling ONLY: exactly `id: ` then exactly 32 lowercase
/// hex digits — no other whitespace, case or width. The write side
/// emits exactly this; any other spelling is a tampered or foreign
/// file and refuses typed.
fn parse_id_line(text: &str) -> Result<(DocumentId, &str), PersistError> {
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    let found = || first.chars().take(80).collect::<String>();
    let Some(id_text) = first.strip_prefix("id: ") else {
        return Err(PersistError::HeaderId { found: found() });
    };
    let Some(id) = DocumentId::parse_hex(id_text) else {
        return Err(PersistError::HeaderId { found: found() });
    };
    Ok((id, rest))
}

/// The document id named by a save's header line, WITHOUT parsing the
/// body — the workspace scan's cheap read (ASM-1 D-5/D-6). The same
/// door as [`load`]'s header phase.
///
/// # Errors
///
/// [`PersistError::HeaderId`].
pub fn header_document_id(text: &str) -> Result<DocumentId, PersistError> {
    let (id, _body) = parse_id_line(text)?;
    Ok(id)
}

/// **A load refusal, said by the document the file spells**: `error`,
/// which [`load`] answered for `text`, its nodes and variables named as
/// the file's own snapshot holds them where the body parses, by their
/// tags where it does not (a refusal of the header, of the body's syntax or
/// of its files, which names none). The snapshot is read as written, unchecked:
/// a speaker only looks its ids up, so a snapshot the validator refuses
/// still names what it holds. Drawn at `labels`, as [`crate::Staged`]
/// says.
#[must_use]
pub fn load_refusal_said(
    text: &str,
    error: &PersistError,
    labels: crate::sentence::Labels,
) -> crate::Sentence {
    let spelled = parse_id_line(text)
        .ok()
        .and_then(|(_, body)| parse_body(body).ok())
        .and_then(|body| body.into_unchecked().ok());
    let by = spelled
        .as_ref()
        .map_or(crate::Speaker::TAG, crate::Speaker::of);
    crate::sentence!(crate::sentence::LabelledBy(error, labels, by))
}

fn parse_body(body_text: &str) -> Result<FileBody, PersistError> {
    // The refusal frame is the read's own (`nesting::read` opens one
    // around the read that answers, `refusal`).
    let (parsed, refused) = nesting::read(body_text);
    parsed.map_err(|e| match e {
        nesting::Refused::Json(e) => {
            parse_err(e.classify(), e.line(), e.column(), e.to_string(), refused)
        }
        // A name's text refused where it is written: the reader's own
        // class and words, placed in the body.
        nesting::Refused::Name {
            line,
            column,
            category,
            message,
        } => parse_err(
            category,
            line,
            column,
            format!("{message} at line {line} column {column}"),
            refused,
        ),
        // The reader's class (`parse_err`): the body is refused before
        // any type is consulted.
        nesting::Refused::TooDeep(at) => PersistError::Parse {
            line: at.line,
            column: at.column,
            message: at.to_string(),
        },
    })
}

/// THE seam, stated once (the variant docs and the module header point
/// here): which arm a body refusal lands on is serde_json's own
/// classification of its failure — [`serde_json::error::Category`] —
/// and nothing else. No message is inspected.
///
/// `Data` → [`PersistError::Unreadable`] with the recourse: the JSON
/// reader accepted the bytes and this build's TYPES rejected them.
/// `Syntax` / `Eof` → [`PersistError::Parse`] without it: the reader
/// rejected the bytes before any type was consulted. `Io` cannot arise
/// from a `&str` source and is grouped with the reader's classes
/// rather than left to a wildcard.
///
/// **One refusal inside `Data` is told apart from the rest, and not by
/// its message**: an expression the document layer's dimension checker
/// refused on rebuild arrives here with its TYPED value beside it
/// ([`refusal`]), and that is what routes it to
/// [`PersistError::Dimension`]. Nothing is sniffed — the structured
/// value is either in hand or it is not. A `Syntax`/`Eof` failure with
/// a refusal recorded is a refusal that did not decide the parse, and
/// the reader's class still wins.
///
/// The executed edges, so nobody has to guess where the line falls
/// (`tests/bool13_r1_probes.rs`, `tests/bool13r2_probes.rs`):
/// unknown variant, unknown field, missing field, duplicate field, a
/// wrong type at any depth, a body that is `null` / `5` / `[]` / a
/// string, a nesting bomb within the door's nesting limit (the typed
/// visitor fails at depth three), and the crate's own rebuild
/// refusals (duplicate strict-map key, ill-dimensioned expression,
/// unknown display unit) are all `Data` → `Unreadable`. A syntax error,
/// truncation, an empty body, trailing bytes after the value, a body
/// nested past the door's nesting limit (`nesting`, refused by the
/// door's own scan before the reader runs, so it never reaches this
/// function), a `NaN` or `Infinity` token, and a decimal literal
/// outside `f64` (`1e999`,
/// "number out of range" — serde_json rejects it at the TOKEN, so it is
/// `Syntax` although the bytes are grammatical JSON) are all
/// → `Parse`. That last edge is the one place the two descriptions
/// "not JSON" and "reader-rejected" part company, and the reader's
/// class is the one this door follows. The two rebuild refusals named
/// above have MOVED off `Unreadable` since: an ill-dimensioned
/// expression and an unknown display unit are the document layer's
/// `DimensionError` and land on [`PersistError::Dimension`], while a
/// duplicate strict-map key is the format's own rule and stays here.
fn parse_err(
    category: serde_json::error::Category,
    line: usize,
    column: usize,
    words: String,
    refused: Option<refusal::Recorded>,
) -> PersistError {
    use serde_json::error::Category;
    // The reporter's words are rendered per arm rather than up front:
    // the `Dimension` arm carries a structured refusal and needs no
    // sentence, which is the whole point of it.
    match category {
        Category::Data => match refused {
            Some(refusal::Recorded::Dimension(error)) => PersistError::Dimension {
                line,
                column,
                error,
            },
            Some(refusal::Recorded::IndexBeforeBinders) => {
                PersistError::IndexBeforeBinders { line, column }
            }
            None => PersistError::Unreadable {
                line,
                column,
                detail: words,
            },
        },
        Category::Syntax | Category::Eof | Category::Io => PersistError::Parse {
            line,
            column,
            message: words,
        },
    }
}
