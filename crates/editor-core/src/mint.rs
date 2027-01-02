//! **Where the ids of a document come from** (`names/README.md`, N1 and
//! "N1, the profile pieces", "The id."; VARIABLES-DESIGN VR1): the
//! document's mint, one chain and one log for every kind of id
//! ([`Minted`]).
//!
//! The chain is a SHA-256 digest the document carries. A minting edit
//! extends it by that edit's canonical bytes ([`MintingEdit`]); an
//! `InsertNode` then extends it once more for the node it mints, and
//! each step either edit mints extends it once more again. An id is a
//! [`MintId`]: its mint ordinal, the log's length when it was drawn
//! plus one, and the first 64 bits of the chain at the point that drew
//! it, big-endian. An edit that mints nothing leaves the chain alone.
//! So an id is a function of the minting edits that led to it: one
//! sequence mints one set of ids (D9), and two sequences that part from
//! one value mint different ids from there on — the same ordinals, and
//! different digests. A `DeclareVar` extends the chain by the
//! variable's kind and then once for the variable it mints; its name is
//! not in the preimage (VR2), so two declares of one kind mint two ids
//! only because the chain moved between them. Each anonymous variable an
//! edit's lowering mints extends it by its kind and what it holds
//! ([`MintingEdit::DeclareAnonymous`], [`Held`]: a value by its bits, a
//! definition with its literals canonical), so two sibling inserts that
//! differ only in a value they hold mint two nodes; a display unit is in
//! neither preimage (D6).
//!
//! Ids order by ordinal first, so they order as they were minted. The
//! log holds every id the document has minted, deleted nodes' and
//! dropped steps' included, each tagged with what it names
//! ([`Minted`]), in mint order: the entry at index `i` has ordinal
//! `i + 1`. So no two ids one document mints are equal. The doors that
//! write a name, and the load door, refuse a node or a step the log
//! does not hold as that; and the load door refuses a log whose
//! ordinals do not count up from one (`SnapshotError::MintLogOrder`),
//! the only log a mint writes.
//!
//! The preimage is not [`crate::persist::canonical_bytes`]: that is a
//! whole document's serde form, display units included, and answers
//! "which version"; this is one edit's statement, and answers "which
//! node" or "which step". An insert's statement is its node as the door
//! stores it, which holds its inputs', its names' and its slot
//! variables' ids but never its own, and so no float and no display
//! unit (D6); an import's states its file by the file's hash
//! ([`MintingEdit`]).

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};

use crate::import::{FileId, ImportFile, ImportUncertainty};
use crate::node::{Node, RecipeNodeId, SectionId, StepId, StrutId};
use crate::program::LoopEntry;
use crate::text::CharId;
use crate::var::{VarId, VarKind};

/// The document's mint: the chain the next minting edit extends and
/// the log of every id minted so far.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mint {
    /// The chain digest, as 64 lowercase hex digits on the wire.
    #[serde(with = "chain_hex")]
    chain: [u8; 32],
    /// Every id minted, in mint order. Read as written, so the load
    /// door can refuse a log out of order rather than repair it.
    log: Vec<Minted>,
}

/// **An id the mint draws** (`names/README.md`, N1, "The id."): the
/// pair of its mint ordinal — the mint log's length when it was
/// drawn, plus one — and the first 64 bits of the chain digest that
/// drew it. Ordered ordinal first, so of two ids one document minted
/// the lesser is the one minted first; the digest is what tells apart
/// two documents' ids at one ordinal.
///
/// [`crate::RecipeNodeId`], [`crate::StepId`] and [`crate::VarId`] each
/// wrap one. On the wire it is a string, its [`crate::FullId`]
/// spelling (`3:3fa9c1d2a0b1c3d4`), so a map keyed by ids is a JSON
/// object.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MintId {
    ordinal: u32,
    digest: u64,
}

impl MintId {
    /// The id with mint ordinal `ordinal` and digest head `digest`.
    #[must_use]
    pub const fn new(ordinal: u32, digest: u64) -> Self {
        Self { ordinal, digest }
    }

    /// Its mint ordinal: one more than the number of ids its document
    /// had minted before it. No mint draws ordinal 0.
    #[must_use]
    pub const fn ordinal(self) -> u32 {
        self.ordinal
    }

    /// The first 64 bits of the chain digest that drew it.
    #[must_use]
    pub const fn digest(self) -> u64 {
        self.digest
    }

    /// The id as [`crate::FullId`] spells it, read back: the ordinal in
    /// decimal with no leading zero, a colon, and the digest as 16
    /// lowercase hex digits. `None` for any other text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (ordinal, digest) = text.split_once(':')?;
        let decimal = !ordinal.is_empty()
            && ordinal.bytes().all(|b| b.is_ascii_digit())
            && (ordinal == "0" || !ordinal.starts_with('0'));
        let hex = digest.len() == 16
            && digest
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
        if !(decimal && hex) {
            return None;
        }
        Some(Self {
            ordinal: ordinal.parse().ok()?,
            digest: u64::from_str_radix(digest, 16).ok()?,
        })
    }
}

/// The id whole, as the wire spells it: the ordinal in decimal, a
/// colon, and the digest as 16 lowercase hex digits
/// (`3:3fa9c1d2a0b1c3d4`), [`crate::FullId`]'s spelling.
impl core::fmt::Display for MintId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}:{:016x}", self.ordinal, self.digest)
    }
}

impl Serialize for MintId {
    fn serialize<S: Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        ser.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for MintId {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct Spelled;
        impl serde::de::Visitor<'_> for Spelled {
            type Value = MintId;
            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(
                    "an id: its mint ordinal in decimal, a colon, and its digest as 16 \
                     lowercase hex digits (`3:3fa9c1d2a0b1c3d4`)",
                )
            }
            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<MintId, E> {
                MintId::parse(text)
                    .ok_or_else(|| E::invalid_value(serde::de::Unexpected::Str(text), &self))
            }
        }
        de.deserialize_str(Spelled)
    }
}

/// The kinds of id, written once: the log's entry and the list of them.
macro_rules! minted {
    ($($(#[$doc:meta])* $kind:ident($id:path),)*) => {
        /// **One entry of the mint log**: an id, and what it was minted for.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "snake_case")]
        pub enum Minted {
            $($(#[$doc])* $kind($id),)*
        }

        impl Minted {
            /// Every kind, as what makes an entry of it.
            pub(crate) const KINDS: &[fn(MintId) -> Self] =
                &[$(|id| Self::$kind($id(id)),)*];
        }
    };
}

minted! {
    /// A node's id, minted by `InsertNode`.
    Node(RecipeNodeId),
    /// A profile step's id, minted by `InsertNode` or `SetProgram`.
    Step(StepId),
    /// A variable's id, minted by `DeclareVar`, by an edit's lowering
    /// for an anonymous one, or by `InsertNode` for its node's outputs.
    Var(VarId),
    /// A constraint's id, minted by `AddConstraint`.
    Constraint(crate::node::ConstraintId),
    /// A loft section's id, minted by `InsertNode` or `SetLoftSections`.
    Section(SectionId),
    /// The id of a strut of a loft's match, minted by the same two.
    Strut(StrutId),
    /// The id of a character of a text, minted by the edit that writes it.
    Char(CharId),
    /// The id of an import's file, minted by `InsertNode` or
    /// `ReplaceImportFile`.
    File(FileId),
}

impl Minted {
    /// The id, whatever it names.
    #[must_use]
    pub fn id(self) -> MintId {
        match self {
            Self::Node(id) => id.0,
            Self::Step(step) => step.0,
            Self::Var(var) => var.0,
            Self::Constraint(c) => c.0,
            Self::Section(section) => section.0,
            Self::Strut(strut) => strut.0,
            Self::Char(id) => id.0,
            Self::File(file) => file.0,
        }
    }
}

/// `node <tag>`, `step <tag>` or `variable <tag>`: the entry as a
/// sentence reads it.
impl core::fmt::Display for Minted {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Node(id) => write!(f, "node {id}"),
            Self::Step(step) => write!(f, "step {step}"),
            Self::Var(var) => write!(f, "variable {var}"),
            Self::Constraint(c) => write!(f, "constraint {c}"),
            Self::Section(section) => write!(f, "section {section}"),
            Self::Strut(strut) => write!(f, "strut {strut}"),
            Self::Char(id) => write!(f, "character {id}"),
            Self::File(file) => write!(f, "file {file}"),
        }
    }
}

/// **A minting edit**, as the mint reads it: the node an `InsertNode`
/// inserts, as stored; what a `SetProgram` states about the steps it
/// authors — its node, the new loops and, per step, the id it keeps or
/// `None` for one to mint; or the kind a variable is minted at.
///
/// Its canonical bytes are the serde form of that statement.
#[derive(Serialize)]
#[serde(bound(serialize = "P: Serialize, Node<P, S>: Serialize"))]
pub(crate) enum MintingEdit<'a, P, S: crate::Slot = crate::VarId> {
    /// A node inserted, as the edit states it.
    InsertNode {
        /// The node.
        node: Box<Node<P, S>>,
    },
    /// An import inserted, its file by its hash: what the node states, in
    /// bytes that do not grow with the file.
    InsertImport {
        /// The file's SHA-256.
        file: [u8; 32],
        /// How it is read.
        uncertainty: ImportUncertainty<S>,
    },
    /// An import given another file, by its hash.
    ReplaceImportFile {
        /// The import.
        node: RecipeNodeId,
        /// The file's SHA-256.
        file: [u8; 32],
    },
    /// A profile's program replaced.
    SetProgram {
        /// The profile.
        node: RecipeNodeId,
        /// The new loops.
        loops: Vec<LoopEntry<S>>,
        /// The kept ids.
        ids: &'a [Vec<Option<StepId>>],
    },
    /// A loft's sections and their match written whole: the loft, and the
    /// loft as the edit lowered it, each section and each strut with the
    /// id it keeps or none.
    SetLoftSections {
        /// The loft.
        node: RecipeNodeId,
        /// The loft as rewritten, kept ids and all.
        loft: Box<Node<P, S>>,
    },
    /// A variable declared: its KIND, and nothing else. Not its name
    /// (VR2: a name is a label, in neither an id's mint nor a content
    /// key), and not its definition: a nominal or an annotation in the
    /// preimage would make every id minted after the declare, and every
    /// verdict keyed by one, move with a value — and a distribution
    /// enters no evaluation, no content key and no predicate. Two
    /// declares of one kind still mint two ids, because the chain
    /// extends.
    DeclareVar {
        /// The kind.
        kind: VarKind,
    },
    /// An anonymous variable minted by the edit door for a value or a
    /// formula written at a slot, or for a fresh-table entry: its kind
    /// and what it holds. Unlike a declare's, the value is in the
    /// preimage: an anonymous variable IS the value a slot was written
    /// as, so two inserts applied to one base that write different
    /// values mint two variables, and so two nodes
    /// (`work/emit/sibling-branches-mint-one-node-id-for-different-nodes.md`),
    /// as they did when the value sat in the node's own bytes. Not its
    /// distribution or its notation, which enter no evaluation. A value
    /// edit afterwards mints nothing: the identity drawn here stays.
    DeclareAnonymous {
        /// The kind.
        kind: VarKind,
        /// What it holds.
        held: Held,
    },
    /// A constraint added to a placement: the placement and the
    /// constraint as stored, its id aside.
    AddConstraint {
        /// The placement.
        placement: RecipeNodeId,
        /// What it states.
        constraint: crate::mate::ConstraintKind,
    },
    /// The characters of a text written: the variable, the string, and the
    /// identities that it keeps.
    WriteText {
        /// The text's variable.
        var: VarId,
        /// The string.
        chars: &'a str,
        /// The kept ids.
        ids: &'a [Option<CharId>],
    },
}

/// **What an anonymous variable holds, as its mint reads it**
/// ([`MintingEdit::DeclareAnonymous`]): a continuous value's bits, a
/// count, or a definition. A display unit is never in it (D6): a
/// value's carries none, and a definition holds no float, its written
/// quantities being variables minted before it.
#[derive(Serialize)]
pub(crate) enum Held {
    /// A continuous value, by its bits.
    Value(u64),
    /// A count.
    Count(i64),
    /// A definition.
    Defined(crate::Expr),
    /// A selection: the body read and the names, in stored order.
    Select {
        /// The body.
        body: crate::BodyRead<VarId>,
        /// The names.
        names: Vec<crate::names::StableName>,
    },
    /// A pose definition, by its reads and scalars.
    Pose(crate::pose::PoseDef),
    /// A 2-D pose definition, by its axis or its piece and its scalars.
    Pose2(crate::pose2::Pose2Def),
    /// A pick: the copy read and the path.
    Pick(crate::var::Pick),
    /// A source: the body read.
    Source(crate::BodyRead<crate::var::VarId>),
    /// An index: its count and what it is within.
    Index(crate::var::Index),
    /// A table of threads: its source and its rows.
    Threads(crate::threads::ThreadTable),
    /// A thread's size: its table and what it names or writes.
    Size(crate::threads::SizeDef),
    /// A string.
    Text(String),
    /// A font, by its hashes.
    Font(crate::Font),
}

impl Held {
    /// What `def` holds.
    pub(crate) fn of(def: &crate::var::WrittenDef) -> Self {
        use crate::var::WrittenDef;
        match def {
            WrittenDef::Free(crate::doc::FreeVar::Continuous { value, .. }) => {
                Self::Value(value.to_bits())
            }
            WrittenDef::Free(crate::doc::FreeVar::Count { value }) => Self::Count(*value),
            WrittenDef::Defined(expr) => Self::Defined(expr.clone()),
            WrittenDef::Select(_, select) => Self::Select {
                body: select.body.clone(),
                names: select.names.clone(),
            },
            WrittenDef::Pose(_, def) => Self::Pose(def.clone()),
            WrittenDef::Pose2(def) => Self::Pose2(def.clone()),
            WrittenDef::Pick(pick) => Self::Pick(pick.clone()),
            WrittenDef::Source(read) => Self::Source(read.clone()),
            WrittenDef::Index(index) => Self::Index(index.clone()),
            WrittenDef::Threads(table) => Self::Threads(table.clone()),
            WrittenDef::Size(size) => Self::Size(size.clone()),
            WrittenDef::Text(text) => Self::Text(text.as_str().to_owned()),
            WrittenDef::Font(font) => Self::Font(font.clone()),
        }
    }
}

impl<'a, P: Serialize + Clone + crate::program::SlotPayload<S>, S: crate::Slot>
    MintingEdit<'a, P, S>
{
    /// The insert of `node`.
    fn insert(node: &Node<P, S>) -> Self {
        match node {
            Node::Import {
                file,
                uncertainty,
                // `None`: the insert mints it.
                id: _,
            } => Self::InsertImport {
                file: file.hash(),
                uncertainty: uncertainty.clone(),
            },
            _ => Self::InsertNode {
                node: Box::new(node.clone()),
            },
        }
    }
}

impl<'a> MintingEdit<'a, crate::program::ProfileProgram> {
    /// The `SetProgram` of `loops` on `node`.
    fn set_program(
        node: RecipeNodeId,
        loops: &[LoopEntry],
        ids: &'a [Vec<Option<StepId>>],
    ) -> Self {
        Self::SetProgram {
            node,
            loops: loops.to_vec(),
            ids,
        }
    }
}

impl<P: Serialize, S: crate::Slot> MintingEdit<'_, P, S>
where
    Node<P, S>: Serialize,
{
    /// The bytes the chain is extended by: this statement's serde form.
    fn canonical_bytes(&self) -> Vec<u8> {
        // Every field is a derived-`Serialize` struct, enum, integer,
        // finite float or string, and no map is keyed by anything but a
        // string, so serde_json has no error to return here. Written in
        // the names' writing door, so a name nested any depth costs the
        // stack one level.
        crate::names::write_door(|| serde_json::to_vec(self))
            .unwrap_or_else(|e| unreachable!("a mint preimage always encodes: {e}"))
    }
}

/// **Which half of the minted-id rule an id breaks** ([`admit_ids`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IdFault<I> {
    /// The id is not one the door admits here.
    Unknown(I),
    /// The id already stands for another entry.
    Repeated(I),
}

/// **The rule every door that writes a list of minted ids holds it
/// to** — a profile's step ids, a loft's section ids: each id is
/// `known`, and none stands twice within `seen`. Each id admitted joins
/// `seen`; the first that is not is the fault.
///
/// The doors differ only in what they pass: an edit door (`SetProgram`,
/// `SetLoftSections`) knows the ids its node holds now and starts
/// `seen` empty per edit, since a kept id is one of its node's own; the
/// load door knows the mint log's ids of that kind and shares one
/// `seen` across the document, since no id stands for two entries
/// anywhere in it.
pub(crate) fn admit_ids<I: Ord + Copy>(
    ids: impl IntoIterator<Item = I>,
    known: impl Fn(I) -> bool,
    seen: &mut std::collections::BTreeSet<I>,
) -> Result<(), IdFault<I>> {
    for id in ids {
        if !known(id) {
            return Err(IdFault::Unknown(id));
        }
        if !seen.insert(id) {
            return Err(IdFault::Repeated(id));
        }
    }
    Ok(())
}

const EDIT_TAG: &[u8] = b"mint/edit\0";
const NODE_TAG: &[u8] = b"mint/node\0";
const STEP_TAG: &[u8] = b"mint/step\0";
const VAR_TAG: &[u8] = b"mint/var\0";
const OUTPUT_TAG: &[u8] = b"mint/output\0";
const CONSTRAINT_TAG: &[u8] = b"mint/constraint\0";
const SECTION_TAG: &[u8] = b"mint/section\0";
const STRUT_TAG: &[u8] = b"mint/strut\0";
const CHAR_TAG: &[u8] = b"mint/char\0";
const FILE_TAG: &[u8] = b"mint/file\0";

impl Mint {
    /// A document's mint before anything is inserted: the zero chain
    /// and an empty log.
    #[must_use]
    pub fn empty() -> Self {
        Self {
            chain: [0; 32],
            log: Vec::new(),
        }
    }

    /// **A mint that has minted `held` and no more**, for a document cut
    /// out of another ([`crate::coincide`]), whose own history is no part
    /// of it: the zero chain, each id at its ordinal, and at an ordinal
    /// between them a node of digest zero, which no document names. An id
    /// drawn from it orders after every one of `held`.
    pub(crate) fn holding(held: impl IntoIterator<Item = Minted>) -> Self {
        let mut mint = Self::empty();
        for entry in held {
            let ordinal = entry.id().ordinal();
            // The world's ids are of no mint.
            let Some(at) = (ordinal as usize).checked_sub(1) else {
                continue;
            };
            while mint.log.len() <= at {
                let next = u32::try_from(mint.log.len()).map_or(u32::MAX, |minted| minted + 1);
                mint.log
                    .push(Minted::Node(RecipeNodeId(MintId::new(next, 0))));
            }
            mint.log[at] = entry;
        }
        mint
    }

    /// The chain digest the next minting edit extends.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn chain(&self) -> [u8; 32] {
        self.chain
    }

    /// Every id the document has minted, in mint order.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn log(&self) -> &[Minted] {
        &self.log
    }

    /// Every step id the document has minted, ascending.
    pub fn steps(&self) -> impl Iterator<Item = StepId> + '_ {
        self.log.iter().filter_map(|entry| match *entry {
            Minted::Step(step) => Some(step),
            Minted::Node(_)
            | Minted::Var(_)
            | Minted::Constraint(_)
            | Minted::Section(_)
            | Minted::Strut(_)
            | Minted::Char(_)
            | Minted::File(_) => None,
        })
    }

    /// Every loft section id the document has minted, ascending.
    pub fn sections(&self) -> impl Iterator<Item = SectionId> + '_ {
        self.log.iter().filter_map(|entry| match *entry {
            Minted::Section(section) => Some(section),
            Minted::Node(_)
            | Minted::Step(_)
            | Minted::Var(_)
            | Minted::Constraint(_)
            | Minted::Strut(_)
            | Minted::Char(_)
            | Minted::File(_) => None,
        })
    }

    /// Every node id the document has minted, ascending.
    #[cfg(test)]
    pub(crate) fn nodes(&self) -> impl Iterator<Item = RecipeNodeId> + '_ {
        self.log.iter().filter_map(|entry| match *entry {
            Minted::Node(id) => Some(id),
            Minted::Step(_)
            | Minted::Var(_)
            | Minted::Constraint(_)
            | Minted::Section(_)
            | Minted::Strut(_)
            | Minted::Char(_)
            | Minted::File(_) => None,
        })
    }

    /// Whether the log holds `entry`: the entry at its ordinal's index
    /// is it.
    fn holds(&self, entry: Minted) -> bool {
        let at = (entry.id().ordinal() as usize).checked_sub(1);
        at.and_then(|at| self.log.get(at)) == Some(&entry)
    }

    /// Whether the document minted `id` as a node's id: what
    /// [`crate::Doc::has_minted`] answers.
    #[must_use]
    pub(crate) fn has_node(&self, id: RecipeNodeId) -> bool {
        self.holds(Minted::Node(id))
    }

    /// Whether the document minted `id` as a constraint's id.
    #[must_use]
    pub fn has_constraint(&self, id: crate::node::ConstraintId) -> bool {
        self.holds(Minted::Constraint(id))
    }

    /// **The id an add of `constraint` to `placement` mints**: the
    /// chain extended by the add's canonical bytes, then once for the
    /// constraint.
    pub(crate) fn add_constraint(
        &mut self,
        placement: RecipeNodeId,
        constraint: &crate::mate::ConstraintKind,
    ) -> crate::node::ConstraintId {
        let edit = self.extended(&MintingEdit::<'_, ()>::AddConstraint {
            placement,
            constraint: constraint.clone(),
        });
        let (chain, id) = Self::draw(CONSTRAINT_TAG, edit, &self.log);
        let id = crate::node::ConstraintId(id);
        self.chain = chain;
        self.log.push(Minted::Constraint(id));
        id
    }

    /// Whether the document minted `step` as a step's id.
    #[must_use]
    pub fn has_step(&self, step: StepId) -> bool {
        self.holds(Minted::Step(step))
    }

    /// Whether the document minted `strut` as the id of a loft's strut.
    #[must_use]
    pub fn has_strut(&self, strut: StrutId) -> bool {
        self.holds(Minted::Strut(strut))
    }

    /// Whether the document minted `file` as the id of an import's file.
    #[must_use]
    pub fn has_file(&self, file: FileId) -> bool {
        self.holds(Minted::File(file))
    }

    /// Whether the document minted `id` as a character's.
    #[must_use]
    pub fn has_char(&self, id: CharId) -> bool {
        self.holds(Minted::Char(id))
    }

    /// **The ids for the characters of `chars`, written as the text
    /// `var`**: each that `ids` keeps, and one minted for each that it does
    /// not, along the chain extended by the write. Where every one is kept
    /// nothing moves.
    pub(crate) fn write_text(
        &mut self,
        var: VarId,
        chars: &str,
        ids: &[Option<CharId>],
    ) -> Vec<CharId> {
        self.keep_or_fill(
            |mint| mint.extended(&MintingEdit::<'_, ()>::WriteText { var, chars, ids }),
            ids,
        )
    }

    /// Whether the document minted `section` as a loft section's id.
    #[must_use]
    pub fn has_section(&self, section: SectionId) -> bool {
        self.holds(Minted::Section(section))
    }

    /// Whether the document minted `var` as a variable's id.
    #[must_use]
    pub fn has_var(&self, var: VarId) -> bool {
        self.holds(Minted::Var(var))
    }

    /// Every variable id the document has minted, ascending.
    pub fn vars(&self) -> impl Iterator<Item = VarId> + '_ {
        self.log.iter().filter_map(|entry| match *entry {
            Minted::Var(var) => Some(var),
            Minted::Node(_)
            | Minted::Step(_)
            | Minted::Constraint(_)
            | Minted::Section(_)
            | Minted::Strut(_)
            | Minted::Char(_)
            | Minted::File(_) => None,
        })
    }

    /// **The id a declare of a `kind` variable draws here**, and the
    /// chain it leaves: the chain extended by the declare's canonical
    /// bytes (its kind alone, [`MintingEdit::DeclareVar`]), then once
    /// for the variable. Reads; mints nothing.
    fn draw_var(&self, kind: VarKind) -> ([u8; 32], VarId) {
        self.draw_var_of(&MintingEdit::<()>::DeclareVar { kind })
    }

    /// The id the minting statement `edit` draws for its variable here,
    /// and the chain it leaves.
    fn draw_var_of(&self, edit: &MintingEdit<'_, ()>) -> ([u8; 32], VarId) {
        let (chain, id) = Self::draw(VAR_TAG, self.extended(edit), &self.log);
        (chain, VarId(id))
    }

    /// **The id an anonymous variable holding `def` draws here**: the
    /// chain extended by its kind and what it holds
    /// ([`MintingEdit::DeclareAnonymous`]), then once for the variable.
    fn draw_anonymous(&self, def: &crate::var::WrittenDef) -> ([u8; 32], VarId) {
        self.draw_var_of(&MintingEdit::DeclareAnonymous {
            kind: def.kind(),
            held: Held::of(def),
        })
    }

    /// The id an anonymous variable holding `def` would mint here —
    /// what a refusal of it speaks. Reads; mints nothing.
    #[must_use]
    pub(crate) fn would_declare_anonymous(&self, def: &crate::var::WrittenDef) -> VarId {
        self.draw_anonymous(def).1
    }

    /// **Mint the id of an anonymous variable holding `def`**
    /// ([`Self::draw_anonymous`]).
    pub(crate) fn declare_anonymous(&mut self, def: &crate::var::WrittenDef) -> VarId {
        let (chain, id) = self.draw_anonymous(def);
        self.chain = chain;
        self.log.push(Minted::Var(id));
        id
    }

    /// The id a declare of a `kind` variable would mint here — what a
    /// refused declare's refusal speaks. Reads; mints nothing.
    #[must_use]
    pub(crate) fn would_declare(&self, kind: VarKind) -> VarId {
        self.draw_var(kind).1
    }

    /// **Mint the id of a declared `kind` variable** ([`Self::draw_var`]).
    pub(crate) fn declare(&mut self, kind: VarKind) -> VarId {
        let (chain, id) = self.draw_var(kind);
        self.chain = chain;
        self.log.push(Minted::Var(id));
        id
    }

    /// The first log entry whose ordinal is not its place in the log —
    /// a repeat, a gap or a step down — `None` for a log whose ordinals
    /// count up from one, the only log a mint writes.
    pub(crate) fn out_of_order(&self) -> Option<Minted> {
        self.log
            .iter()
            .zip(1u64..)
            .find(|&(entry, ordinal)| u64::from(entry.id().ordinal()) != ordinal)
            .map(|(&entry, _)| entry)
    }

    /// The chain extended by `edit`'s canonical bytes.
    fn extended<P: Serialize, S: crate::Slot>(&self, edit: &MintingEdit<'_, P, S>) -> [u8; 32]
    where
        Node<P, S>: Serialize,
    {
        Sha256::new()
            .chain_update(EDIT_TAG)
            .chain_update(self.chain)
            .chain_update(edit.canonical_bytes())
            .finalize()
            .into()
    }

    /// The next digest along `chain` under `tag`, and the id it gives
    /// as the next entry of `log`.
    fn draw(tag: &[u8], chain: [u8; 32], log: &[Minted]) -> ([u8; 32], MintId) {
        let chain: [u8; 32] = Sha256::new()
            .chain_update(tag)
            .chain_update(chain)
            .finalize()
            .into();
        let mut head = [0u8; 8];
        head.copy_from_slice(&chain[..8]);
        let Some(ordinal) = u32::try_from(log.len())
            .ok()
            .and_then(|minted| minted.checked_add(1))
        else {
            // One mint per edit's node, step or variable: a document
            // reaches 2^32 of them only by more edits than a process
            // applies in its lifetime.
            unreachable!(
                "a document has minted {} ids, the most a mint ordinal counts",
                log.len()
            )
        };
        (chain, MintId::new(ordinal, u64::from_be_bytes(head)))
    }

    /// **The id an insert of `node` mints**: the chain extended by the
    /// node's canonical bytes, then once for the node. The steps the
    /// node's profile authors, if any, are minted next, by
    /// [`Self::steps_of_insert`].
    pub(crate) fn insert<P: Serialize + Clone + crate::program::SlotPayload<S>, S: crate::Slot>(
        &mut self,
        node: &Node<P, S>,
    ) -> RecipeNodeId
    where
        Node<P, S>: Serialize,
    {
        let edit = self.extended(&MintingEdit::insert(node));
        let (chain, id) = Self::draw(NODE_TAG, edit, &self.log);
        let id = RecipeNodeId(id);
        self.chain = chain;
        self.log.push(Minted::Node(id));
        id
    }

    /// **The ids for the steps of the profile [`Self::insert`] just
    /// minted a node for**: one per authored step, in loop then step
    /// order, each extending the chain once.
    pub(crate) fn steps_of_insert(&mut self, shape: &[Vec<Option<StepId>>]) -> Vec<Vec<StepId>> {
        let flat: Vec<Option<StepId>> = shape.iter().flatten().copied().collect();
        let ids = self.fill(self.chain, &flat);
        into_loops(shape, ids)
    }

    /// **The ids for the sections of the loft [`Self::insert`] just
    /// minted a node for**: one per section, `count` in all, first to
    /// last, each extending the chain once.
    pub(crate) fn sections_of_insert(&mut self, count: usize) -> Vec<SectionId> {
        self.fill(self.chain, &vec![None; count])
    }

    /// **The ids for the struts of that loft's match**, `count` in all, in
    /// list order, minted after its sections'.
    pub(crate) fn struts_of_insert(&mut self, count: usize) -> Vec<StrutId> {
        self.fill(self.chain, &vec![None; count])
    }

    /// **The id for the file of the import [`Self::insert`] just minted a
    /// node for.**
    pub(crate) fn file_of_insert(&mut self) -> FileId {
        self.draw_file(self.chain)
    }

    /// **The id for the `file` a `ReplaceImportFile` puts in `node`**: the
    /// chain extended by the edit's bytes, then once for the file. A file
    /// is given a new id whatever its bytes.
    pub(crate) fn replace_import_file(&mut self, node: RecipeNodeId, file: &ImportFile) -> FileId {
        let edit = self.extended(&MintingEdit::<'_, ()>::ReplaceImportFile {
            node,
            file: file.hash(),
        });
        self.draw_file(edit)
    }

    /// The next file id along `chain`.
    fn draw_file(&mut self, chain: [u8; 32]) -> FileId {
        let (chain, id) = Self::draw(FILE_TAG, chain, &self.log);
        let id = FileId(id);
        self.chain = chain;
        self.log.push(Minted::File(id));
        id
    }

    /// **The ids for a `SetLoftSections`' sections and for its match's
    /// struts**: `loft` is the loft as the edit lowered it, each section
    /// and each strut carrying the id it keeps or `None` for one to mint.
    /// The chain is extended by the edit's bytes (`node` and `loft`, the
    /// kept ids with it), and each `None` is minted from it, the sections
    /// in skin order and then the struts in list order; with no `None`
    /// nothing moves.
    pub(crate) fn set_loft_sections<P: Serialize + Clone, S: crate::Slot>(
        &mut self,
        node: RecipeNodeId,
        loft: &Node<P, S>,
    ) -> (Vec<SectionId>, Vec<StrutId>)
    where
        Node<P, S>: Serialize,
    {
        let (Some(sections), Some(struts)) = (loft.loft_section_ids(), loft.loft_strut_ids())
        else {
            unreachable!("SetLoftSections mints for the loft it rewrote, never another node")
        };
        let edit = |mint: &Self| {
            mint.extended(&MintingEdit::SetLoftSections {
                node,
                loft: Box::new(loft.clone()),
            })
        };
        let before = self.chain;
        let sections = self.keep_or_fill(edit, &sections);
        // One edit extends the chain once.
        let struts = if self.chain == before {
            self.keep_or_fill(edit, &struts)
        } else {
            self.fill(self.chain, &struts)
        };
        (sections, struts)
    }

    /// `shape` as given when it mints nothing; otherwise each `None`
    /// minted along the chain `edit` extends — what a re-keeping edit
    /// (`SetProgram`, `SetLoftSections`) mints. `edit` runs only when
    /// there is something to mint, so an edit that keeps every id
    /// leaves the chain where it was.
    fn keep_or_fill<I: MintedKind>(
        &mut self,
        edit: impl FnOnce(&Self) -> [u8; 32],
        shape: &[Option<I>],
    ) -> Vec<I> {
        if shape.iter().all(Option::is_some) {
            return shape.iter().flatten().copied().collect();
        }
        let chain = edit(self);
        self.fill(chain, shape)
    }

    /// **Mints each `None` of `shape` along `chain`**, in order, under
    /// `I`'s tag, extending the log; a `Some` passes through. Leaves
    /// the chain at the last draw. Every id kind an edit keeps or mints
    /// — a profile's steps, a loft's sections, its match's struts — mints
    /// through here.
    fn fill<I: MintedKind>(&mut self, mut chain: [u8; 32], shape: &[Option<I>]) -> Vec<I> {
        let ids = shape
            .iter()
            .map(|kept| match *kept {
                Some(id) => id,
                None => {
                    let (next, id) = Self::draw(I::TAG, chain, &self.log);
                    chain = next;
                    let id = I::from_mint(id);
                    self.log.push(id.minted());
                    id
                }
            })
            .collect();
        self.chain = chain;
        ids
    }

    /// **The ids of the outputs of the node [`Self::insert`] just
    /// minted** (its steps', if any, minted before them): one per port
    /// of its signature, `ports` in all, in port order, each extending
    /// the chain once under the output tag and its port.
    pub(crate) fn outputs_of_insert(&mut self, ports: u8) -> Vec<VarId> {
        (0..ports)
            .map(|port| {
                let indexed: [u8; 32] = Sha256::new()
                    .chain_update(OUTPUT_TAG)
                    .chain_update([port])
                    .chain_update(self.chain)
                    .finalize()
                    .into();
                let (chain, id) = Self::draw(OUTPUT_TAG, indexed, &self.log);
                let var = VarId(id);
                self.chain = chain;
                self.log.push(Minted::Var(var));
                var
            })
            .collect()
    }

    /// **The ids for a `SetProgram`'s steps**: `shape` is one list per
    /// loop, one entry per authored step, the id a step keeps or `None`
    /// for one to mint. The chain is extended by `edit`'s bytes, and
    /// each `None` is minted from it in loop then step order; with no
    /// `None` nothing moves.
    pub(crate) fn set_program(
        &mut self,
        node: RecipeNodeId,
        loops: &[LoopEntry],
        shape: &[Vec<Option<StepId>>],
    ) -> Vec<Vec<StepId>> {
        let flat: Vec<Option<StepId>> = shape.iter().flatten().copied().collect();
        let ids = self.keep_or_fill(
            |mint| mint.extended(&MintingEdit::set_program(node, loops, shape)),
            &flat,
        );
        into_loops(shape, ids)
    }
}

/// `ids`, one per entry of `shape` in loop then step order, cut back
/// into `shape`'s loops.
fn into_loops<T>(shape: &[Vec<Option<StepId>>], ids: Vec<T>) -> Vec<Vec<T>> {
    let mut ids = ids.into_iter();
    shape
        .iter()
        .map(|lp| ids.by_ref().take(lp.len()).collect())
        .collect()
}

/// **An id kind a re-keeping edit mints** ([`Mint::fill`]): its tag on
/// the chain and its entry in the log.
trait MintedKind: Copy {
    /// The tag a draw of this kind hashes under.
    const TAG: &'static [u8];
    /// The id a draw gives.
    fn from_mint(id: MintId) -> Self;
    /// The log's entry for it.
    fn minted(self) -> Minted;
}

impl MintedKind for StepId {
    const TAG: &'static [u8] = STEP_TAG;
    fn from_mint(id: MintId) -> Self {
        Self(id)
    }
    fn minted(self) -> Minted {
        Minted::Step(self)
    }
}

impl MintedKind for SectionId {
    const TAG: &'static [u8] = SECTION_TAG;
    fn from_mint(id: MintId) -> Self {
        Self(id)
    }
    fn minted(self) -> Minted {
        Minted::Section(self)
    }
}

impl MintedKind for StrutId {
    const TAG: &'static [u8] = STRUT_TAG;
    fn from_mint(id: MintId) -> Self {
        Self(id)
    }
    fn minted(self) -> Minted {
        Minted::Strut(self)
    }
}

impl MintedKind for CharId {
    const TAG: &'static [u8] = CHAR_TAG;
    fn from_mint(id: MintId) -> Self {
        Self(id)
    }
    fn minted(self) -> Minted {
        Minted::Char(self)
    }
}

mod chain_hex {
    use super::{Deserialize, Deserializer, Serializer};
    use serde::de::Error as _;

    pub(super) fn serialize<S: Serializer>(chain: &[u8; 32], ser: S) -> Result<S::Ok, S::Error> {
        crate::persist::hexbytes::serialize(chain, ser)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(de: D) -> Result<[u8; 32], D::Error> {
        let text = String::deserialize(de)?;
        let refuse = || {
            D::Error::custom(format!(
                "a mint chain is exactly 64 lowercase hex digits, got {text:?}"
            ))
        };
        let digit = |b: u8| match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            _ => None,
        };
        if text.len() != 64 {
            return Err(refuse());
        }
        let mut chain = [0u8; 32];
        for (byte, pair) in chain.iter_mut().zip(text.as_bytes().chunks_exact(2)) {
            let (Some(hi), Some(lo)) = (digit(pair[0]), digit(pair[1])) else {
                return Err(refuse());
            };
            *byte = (hi << 4) | lo;
        }
        Ok(chain)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::{Mint, MintId, Minted};
    use crate::node::{Node, RecipeNodeId, SectionId, StepId};
    use crate::program::{LoopProgram, ProfileProgram};
    use crate::var::{VarId, VarKind};

    fn extrude(profile: u64, distance: f64) -> Node<ProfileProgram> {
        Node::Extrude {
            profile: VarId::new(0, profile),
            distance: VarId::new(0, distance.to_bits()),
            slide: [VarId::new(0, 0); 2],
        }
    }

    fn new(count: usize) -> Vec<Vec<Option<StepId>>> {
        vec![vec![None; count]]
    }

    fn flat(ids: Vec<Vec<StepId>>) -> Vec<StepId> {
        ids.into_iter().flatten().collect()
    }

    /// **What a text's ids are, as saved files hold them for ever**: their
    /// spelling, their tag, and what they are drawn from, which is the
    /// variable, the string and the ids kept. A later version that draws or
    /// spells them otherwise gives one letter two names.
    #[test]
    fn the_ids_of_a_text_are_pinned() {
        let mut m = Mint::empty();
        let var = m.declare(VarKind::Text);
        let ab = m.write_text(var, "AB", &[None, None]);
        m.write_text(var, "ACB", &[Some(ab[0]), None, Some(ab[1])]);
        assert_eq!(
            serde_json::to_string(m.log()).unwrap(),
            r#"[{"var":"1:df9b1c4b3ba2eb32"},{"char":"2:9e01b41de8fc0816"},{"char":"3:c6ce5c4a3cda0432"},{"char":"4:e1ba2eb773bf7cd1"}]"#
        );
    }

    #[test]
    fn one_sequence_mints_one_set_of_ids_and_two_sequences_part() {
        let mut a = Mint::empty();
        let mut b = Mint::empty();
        let first_a = a.insert(&extrude(1, 2.0));
        let first_b = b.insert(&extrude(1, 2.0));
        assert_eq!(first_a, first_b, "one edit from one mint mints one id");
        assert_eq!(a, b, "and leaves one mint");
        let second_a = a.insert(&extrude(1, 3.0));
        let second_b = b.insert(&extrude(1, 4.0));
        assert_eq!(
            second_a.0.ordinal(),
            second_b.0.ordinal(),
            "two edits from one mint draw one ordinal"
        );
        assert_ne!(second_a, second_b, "and different ids: the digests part");
        let again = a.insert(&extrude(1, 3.0));
        assert_ne!(
            again.0.digest(),
            second_a.0.digest(),
            "one edit twice draws two digests: the chain moved"
        );
    }

    /// **Ids order as they were minted**, whatever their digests: every
    /// draw, node, step or variable, takes the next ordinal, so the log
    /// reads in mint order and each id is greater than every id drawn
    /// before it.
    #[test]
    fn ids_order_as_minted_across_every_tag() {
        let mut m = Mint::empty();
        let node = m.insert(&extrude(1, 2.0));
        let steps = flat(m.steps_of_insert(&new(2)));
        let var = m.declare(VarKind::Length);
        let later = m.insert(&extrude(1, 3.0));
        let drawn = [node.0, steps[0].0, steps[1].0, var.0, later.0];
        assert_eq!(
            drawn.map(MintId::ordinal),
            [1, 2, 3, 4, 5],
            "each draw takes the log's length plus one"
        );
        assert!(
            drawn.windows(2).all(|pair| pair[0] < pair[1]),
            "so each id is greater than the one drawn before it: {drawn:?}"
        );
        assert_eq!(m.log().iter().map(|e| e.id()).collect::<Vec<_>>(), drawn);
        assert_eq!(m.out_of_order(), None);
        assert!(
            RecipeNodeId::new(1, u64::MAX) < RecipeNodeId::new(2, 0),
            "the ordinal decides before the digest"
        );
    }

    /// The display unit a slot is written in enters neither the
    /// anonymous variable's preimage (its kind and what it holds, a
    /// value by its bits and a definition with its literals canonical:
    /// [`Held`]) nor the node's (its variables' ids). So one tube's
    /// radii written in millimetres and in metres mint one id, and so do
    /// radii written `w + 125 mm` and `w + 0.125 m` (D6).
    #[test]
    fn the_display_unit_is_not_part_of_what_an_insert_hashes() {
        let base = || {
            crate::edit::apply(
                &crate::ProfileDoc::empty_derived("mint_units", geom_core::Tol::witness()),
                &crate::DocEdit::DeclareVar {
                    name: crate::VarName::from_static("w"),
                    def: crate::VarDecl::Free(crate::FreeVar::continuous(
                        crate::Dimension::Length,
                        1.0,
                    )),
                },
                geom_core::Tol::witness(),
            )
            .unwrap()
            .doc
        };
        let point = |position: [crate::Formula; 3]| -> RecipeNodeId {
            let doc = base();
            let [major_radius, minor_radius, _] = position;
            let applied = crate::edit::apply(
                &doc,
                &crate::DocEdit::InsertNode {
                    node: Box::new(Node::Tube {
                        major_radius,
                        window: crate::node::TubeWindow::Full,
                        minor_radius,
                    }),
                    fresh: Vec::new(),
                },
                geom_core::Tol::witness(),
            )
            .unwrap();
            applied.record.minted.unwrap()
        };
        let mm = [2.0, 3.0, 4.0].map(|v| crate::Formula::length_in(v, quantity::MM).unwrap());
        let m = [2.0, 3.0, 4.0].map(|v| crate::test_support::len(v / 1000.0));
        assert_eq!(
            point(mm),
            point(m),
            "one tube in two units mints one id (D6)"
        );
        let w =
            || crate::Formula::named(crate::VarName::from_static("w"), crate::Dimension::Length);
        let plus = |offset: crate::Formula| {
            let x = crate::Formula::add(w(), offset).unwrap();
            [
                x,
                crate::test_support::len(0.0),
                crate::test_support::len(0.0),
            ]
        };
        assert_eq!(
            point(plus(
                crate::Formula::length_in(125.0, quantity::MM).unwrap()
            )),
            point(plus(crate::test_support::len(0.125))),
            "one definition in two units mints one id (D6)"
        );
    }

    #[test]
    fn a_profile_insert_mints_its_node_then_its_steps_on_one_chain() {
        let mut m = Mint::empty();
        let node = m.insert(&extrude(1, 2.0));
        let ids = flat(m.steps_of_insert(&new(2)));
        assert_eq!(m.log().len(), 3, "the node and its two steps");
        assert!(m.has_node(node) && !m.has_step(StepId(node.0)));
        assert!(
            ids.iter()
                .all(|s| m.has_step(*s) && !m.has_node(RecipeNodeId(s.0)))
        );
        assert_eq!(m.nodes().collect::<Vec<_>>(), vec![node]);
    }

    #[test]
    fn kept_ids_pass_through_and_only_new_steps_mint() {
        let mut m = Mint::empty();
        let kept = StepId::new(0, 7);
        let shape = vec![vec![Some(kept), None], vec![None]];
        let ids = m.set_program(RecipeNodeId::new(0, 1), &[], &shape);
        assert_eq!(ids[0][0], kept, "a kept id is handed back where it stood");
        assert_eq!(
            m.log().len(),
            2,
            "the two new steps, and only they, are logged"
        );
        assert!(m.has_step(ids[0][1]) && m.has_step(ids[1][0]));
    }

    /// A loft whose one later section slides by the variable `by`.
    fn loft(by: u64, first_id: Option<SectionId>) -> Node<ProfileProgram> {
        Node::Loft {
            first: VarId::new(0, 1),
            first_id,
            then: vec![crate::node::LoftSection {
                profile: VarId::new(0, 2),
                station: vec![crate::node::StationMove::Slide {
                    along: crate::node::Axis3::Z,
                    by: VarId::new(0, by),
                }],
                id: None,
            }],
            matching: crate::node::LoftMatch::InOrder,
            v_degree: VarId::new(0, 9),
        }
    }

    /// **A re-keeping edit mints from the chain extended by its own
    /// bytes**: from one mint, two `SetProgram`s on different nodes, and
    /// two `SetLoftSections` whose lofts differ only in a station, mint
    /// different ids, and a kept section's id is handed back where it
    /// stood. Broken by a re-keeping edit that mints straight off the
    /// chain (every such edit from one state would mint the same ids, so
    /// two documents' histories would collide).
    #[test]
    fn a_re_keeping_edit_mints_from_its_own_bytes() {
        let program =
            |node| flat(Mint::empty().set_program(RecipeNodeId::new(0, node), &[], &new(2)));
        assert_ne!(program(1), program(2), "SetProgram's node is in its bytes");
        let sections =
            |by, first| Mint::empty().set_loft_sections(RecipeNodeId::new(0, 5), &loft(by, first));
        assert_ne!(
            sections(3, None),
            sections(4, None),
            "a station is in the bytes"
        );
        let kept = SectionId::new(0, 77);
        let mut m = Mint::empty();
        let (ids, _) = m.set_loft_sections(RecipeNodeId::new(0, 5), &loft(3, Some(kept)));
        assert_eq!(ids[0], kept, "a kept id is handed back where it stood");
        assert_eq!(
            m.sections().collect::<Vec<_>>(),
            vec![ids[1]],
            "only the new one is logged"
        );
        assert_ne!(
            ids[1],
            sections(3, None).0[1],
            "the kept id is in the bytes too"
        );
    }

    #[test]
    fn a_set_program_that_mints_nothing_leaves_the_chain() {
        let mut m = Mint::empty();
        let kept = vec![vec![Some(StepId::new(0, 3))]];
        assert_eq!(
            flat(m.set_program(RecipeNodeId::new(0, 1), &[], &kept)),
            vec![StepId::new(0, 3)]
        );
        assert_eq!(m, Mint::empty());
    }

    /// **The mint's bytes are frozen**: one fixture edit — a unit
    /// square on its own plane, inserted into the empty document — mints this
    /// node id and these first and last of its five step ids, and leaves
    /// this chain. A change to the preimage's shape, its serde form,
    /// the tags or the id's form re-mints every id every saved log
    /// replays to, and goes red here first.
    #[test]
    fn the_mint_of_one_fixture_edit_is_pinned() {
        let square =
            LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).unwrap();
        let steps = square.authored_steps();
        let node = Node::Profile(ProfileProgram {
            loops: vec![square.into()],
            ids: Vec::new(),
            on: None,
        });
        let mut m = Mint::empty();
        let id = m.insert(&node);
        let ids = flat(m.steps_of_insert(&new(steps)));
        let hex: String = m.chain().iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(ids.len(), 5, "the start, three corners, the close");
        assert_eq!(
            (
                crate::FullId(id.0).to_string(),
                crate::FullId(ids[0].0).to_string(),
                crate::FullId(ids[4].0).to_string(),
                hex.as_str()
            ),
            (
                PIN_NODE.to_owned(),
                PIN_FIRST.to_owned(),
                PIN_LAST.to_owned(),
                PIN_CHAIN
            )
        );
    }

    const PIN_NODE: &str = "1:6d4a823c71e3c902";
    const PIN_FIRST: &str = "2:d2c06da492f1ce1f";
    const PIN_LAST: &str = "6:71121e4a45855d73";
    const PIN_CHAIN: &str = "71121e4a45855d739720852564fe6fb6089f23d28e38108b52e7a943e84601f7";

    const LEN: VarKind = VarKind::Length;

    /// INTENT-VARS-1 §4 row 4 and ruling Q5: the chain extends, so two
    /// declares of one kind mint two ids, both logged as variables' —
    /// equal values are not one variable.
    #[test]
    fn two_declares_of_one_kind_mint_two_ids() {
        let mut m = Mint::empty();
        let a = m.declare(LEN);
        let b = m.declare(LEN);
        assert_ne!(
            a.0.digest(),
            b.0.digest(),
            "the second declare extends a different chain"
        );
        assert!(a < b, "and is the later id");
        assert_eq!(m.vars().collect::<Vec<_>>(), vec![a, b]);
        assert!(m.has_var(a) && m.has_var(b));
        assert!(
            !m.has_node(RecipeNodeId(a.0)) && !m.has_step(StepId(a.0)),
            "logged under the variable tag, not another"
        );
    }

    /// The declare's preimage is the kind (the orchestrator's ruling on
    /// spec §1): kinds part, and `would_declare` reads the id `declare`
    /// mints without minting it.
    #[test]
    fn a_declare_hashes_its_kind_and_would_declare_agrees() {
        let id = Mint::empty().declare(LEN);
        for other in [VarKind::Angle, VarKind::Scalar, VarKind::Count] {
            assert_ne!(Mint::empty().declare(other), id, "{other:?}");
        }
        let m = Mint::empty();
        assert_eq!(m.would_declare(LEN), id);
        assert_eq!(m, Mint::empty(), "a read mints nothing");
    }

    /// **The declare's bytes are frozen**, as the insert's are: one
    /// fixture declare — a length, into the empty document — mints this
    /// id and leaves this chain.
    #[test]
    fn the_mint_of_one_fixture_declare_is_pinned() {
        let mut m = Mint::empty();
        let id = m.declare(LEN);
        let hex: String = m.chain().iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!((id, hex.as_str()), (VarId::new(1, PIN_VAR), PIN_VAR_CHAIN));
    }

    const PIN_VAR: u64 = 16_300_829_493_895_992_422;
    const PIN_VAR_CHAIN: &str = "e2382e0f27e19466322b51bf83cd48ccace92c81be7625e6fe836050c144b25f";

    #[test]
    fn the_wire_round_trips_and_refuses_a_short_chain() {
        let mut m = Mint::empty();
        m.insert(&extrude(1, 2.0));
        m.steps_of_insert(&new(2));
        let text = serde_json::to_string(&m).unwrap();
        assert_eq!(
            serde_json::from_str::<Mint>(&text).unwrap(),
            m,
            "round trip"
        );
        let short = "{\"chain\":\"00\",\"log\":[]}";
        let err = serde_json::from_str::<Mint>(short).unwrap_err();
        assert!(err.to_string().contains("64 lowercase hex"), "{err}");
        let upper = format!("{{\"chain\":\"{}\",\"log\":[]}}", "A".repeat(64));
        assert!(
            serde_json::from_str::<Mint>(&upper).is_err(),
            "lowercase only"
        );
    }

    /// **An id's wire spelling is its whole id**, and only the one
    /// spelling reads back: a leading zero, an uppercase digit, a short
    /// digest or a missing half is refused rather than read.
    #[test]
    fn an_id_reads_back_only_from_its_one_spelling() {
        let id = MintId::new(12, 0x3fa9_c1d2_a0b1_c3d4);
        let text = serde_json::to_string(&id).unwrap();
        assert_eq!(text, "\"12:3fa9c1d2a0b1c3d4\"");
        assert_eq!(serde_json::from_str::<MintId>(&text).unwrap(), id);
        assert_eq!(MintId::parse("0:0000000000000000"), Some(MintId::new(0, 0)));
        for bad in [
            "012:3fa9c1d2a0b1c3d4",
            "12:3FA9C1D2A0B1C3D4",
            "12:3fa9c1d2a0b1c3d",
            "12:3fa9c1d2a0b1c3d4f",
            ":3fa9c1d2a0b1c3d4",
            "12",
            "4294967296:3fa9c1d2a0b1c3d4",
            "-1:3fa9c1d2a0b1c3d4",
        ] {
            assert_eq!(MintId::parse(bad), None, "{bad}");
            assert!(
                serde_json::from_str::<MintId>(&format!("\"{bad}\"")).is_err(),
                "{bad}"
            );
        }
        assert!(
            serde_json::from_str::<MintId>("12").is_err(),
            "a bare integer is no id"
        );
    }

    #[test]
    fn a_log_out_of_order_is_found() {
        let mut m = Mint::empty();
        m.insert(&extrude(1, 2.0));
        m.steps_of_insert(&new(1));
        assert_eq!(m.out_of_order(), None, "a mint counts the log up from one");
        let (a, b) = (m.log[0], m.log[1]);
        m.log = vec![b, a];
        assert_eq!(m.out_of_order(), Some(b), "a step down");
        m.log = vec![a, a];
        assert_eq!(m.out_of_order(), Some(a), "one id twice");
        m.log = vec![b];
        assert_eq!(m.out_of_order(), Some(b), "a gap");
        let twin = Minted::Step(StepId(a.id()));
        m.log = vec![a, twin];
        assert_eq!(
            m.out_of_order(),
            Some(twin),
            "one ordinal twice, under either tag"
        );
    }
}
#[cfg(test)]
mod zz_ord_sizes {
    use crate::*;
    #[test]
    fn zz_ord_sizes() {
        use core::mem::size_of as s;
        eprintln!(
            "ORDSIZES edit={} persist={} split={} snapshot={} inline={} mate={}",
            s::<EditError>(),
            s::<PersistError>(),
            s::<SplitError>(),
            s::<SnapshotError>(),
            s::<InlineError>(),
            s::<MateFault>()
        );
    }
}
