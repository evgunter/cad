//! The node rows: the GQ2 result DAG, one row per recipe node, as the
//! recipe graph's boxes and a node's status draw it.
//!
//! # Failures are values, and this module invents none of them
//!
//! GQ2's ratified codomain is a per-node result — `Ok`, `Failed(e)`,
//! `Poisoned { through }` — and G4's ratified error rule is that a
//! failure is a typed value the GUI renders, never a string invented
//! at the interaction layer. So a failing row's message is the
//! kernel's own rendering of the `NodeError`, its node spoken from the
//! document the row is drawn over (`NodeError::spoken`), and nothing
//! here composes a sentence
//! about what went wrong. The two sentences this module writes ABOUT
//! A FAILURE are a downstream row's pointer ([`downstream_wording`])
//! and a failed row's link to the node to repair ([`link_wording`]),
//! and both say only WHERE to go. What it writes about an assertion's
//! verdict is what was asked and what was measured
//! ([`Asserted::asked`], [`Asserted::found`]), out of the kernel's own
//! relation and two computed values.
//!
//! A failure that CARRIES another node's refusal — a part whose product
//! failed or was poisoned, a mate whose pose did not evaluate — points at the
//! node that failed and never quotes it, so the carried refusal is
//! said under the failure's words as a line of its own, and so on down,
//! one line per document level ([`carried_lines`]). Each line is the kernel's
//! own rendering of that node's failure, byte for byte. What this
//! module adds is a label beside it, never inside it: WHICH document
//! the line's node number belongs to, by file name, since the kernel
//! knows a part only by its id.
//!
//! What it does write, and what the rule above does not reach, is what
//! a node IS: the document's spoken node (`Extrude 000000000003`, its
//! kind noun and tag, [`node_label`]), which part an instance is
//! ([`part_file`]), which body of a node's value a pick is on
//! ([`DrawnBody`]), and which face or edge a pick is ([`PickedName`]).
//! Those are readings of the node, not verdicts about a run. The node's
//! spelling is sited here because the graph's boxes and the creation
//! forms' pickers have to name a node the same way; a pick's, because the
//! panels, the property header and the notices that say a pick say the
//! node it is on in that same spelling.
//!
//! Because that is the other thing this module owns: the *shape* —
//! which rows exist, in which order, which of them the selection is
//! on, and which row a failure sends the eye to.
//!
//! **A row is read by two surfaces, and the words by one.** The
//! recipe graph's box (`crate::pane::graph`) draws a row's status as a
//! glyph at its tone; the node's status section at the top of the
//! Properties pane (`crate::pane::status`) draws the rest — the badge,
//! a failure's words, the refusals it carries, its site, the links it
//! points with, its offers — so a failure is said in words once
//! (GUI-DESIGN G4, G6).
//!
//! One thing a run said that is no failure rides the row as well: what
//! an `Ok` value says ([`Readout`]) — a measure's value, spelled when
//! drawn as the chrome spells any computed value, or the kernel's typed
//! reason it has none; what an assertion found of it ([`Asserted`]);
//! and that a boolean, or a side of a split, holds no material.
//!
//! A constraint is no node and has no row: the Properties pane lists a
//! placement's ([`ConstraintRow`]) while the placement, or a pick on
//! its copy, is selected.
//!
//! # A mate refusal poisons across the placement graph, not the DAG
//!
//! A constraint's reads say where a copy stands, not what it is made
//! of, so the placement solve is a computation the result DAG has no
//! edges for. When a placement's bundle refuses, the kernel records the
//! SAME typed fault against that placement and against every placement
//! chained to it, and each of those nodes reports it as its own
//! `Failed`. Read verbatim that draws several identical FAILED badges
//! and sends the eye nowhere.
//!
//! The fault itself resolves that wherever it names a constraint
//! (`blamed_mates` is the reading). So the placement holding a
//! constraint the fault BLAMES is the cause and keeps its `Failed`; a
//! row the same fault merely reached is [`RowStatus::Poisoned`] through
//! the blamed placement — the only thing read being which node the
//! kernel's own words point at.
//!
//! **This is the viewer's one answer to which row a node's failure
//! is.** Every other surface that says why a node has no value reads
//! it off [`cause_row`]: a picked face's verdict, a tool's refusal and
//! the pick index's tooltip hold the kernel's `NodeStanding` re-read by
//! [`standing_as_drawn`]. So no panel names a different row from the
//! graph's. Every kernel door under
//! `crates/viewer/src` that hands back a standing is censused by
//! `scripts/gates/viewer-rosters.sh` (`standing-read`).
//!
//! **The blamed node is the row that carries the fault's words.** This
//! is the one statement of why; [`blamed_mates`] points here. Every arm
//! that names a constraint blames the placement holding it: a mate
//! reads poses, and a pose that does not evaluate is
//! [`MateFault::SideUnevaluated`], which carries the evaluation layer's
//! own refusal — said in the placement's status as a carried line
//! ([`carried_lines`]), never as a link to another node to repair.
//!
//! # A failed row outside the solve links where its own error says
//!
//! Every other `NodeErrorKind` is asked the same question
//! (`repair_named`), and a link means one thing: **another node whose
//! own slot refused**. No kind names one: an input the failing node
//! chose, which evaluated to a legal value that choice does not fit,
//! refused nothing and gets no link; its number is in the words, and it
//! is the failing node's own input, so its row is beside this one.
//!
//! # Order
//!
//! Rows follow `Evaluation::order` — the evaluation's own
//! deterministic topological order, which is a pure function of the
//! DAG — so the rows read in the order the kernel evaluated in.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::say;
use pncad::document::{
    AssertionRelation, AssertionVerdict, BooleanValue, CarriedIn, Constraint, Coord, Doc,
    Evaluation, HeldNodes, Label, MateFault, MateRef, Node, NodeError, NodeErrorKind, NodeStanding,
    ProfileProgram, ReadIndex, RecipeNodeId, Say, Sentence, SiteSpeaker, Speaker, SplitSide,
    SpokenNode, Stand, ValuePayload, held_by, node_kind_noun,
};
use pncad::prelude::StableName;
use pncad::select::{
    InterrogateError, Resolution, ResolveIndeterminate, RunCtx, SplitHalf, leaf_role, resolve,
};

use crate::frame::Tone;
use crate::parts::PartFiles;
use crate::props::{Computed, Notation};
use crate::session::{EdgeSelection, FaceSelection, Selection};

/// **One level of a failure's traceback**, as its status says it: the
/// document the level's node is in, as a label of its own, and the
/// node's refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CarriedLine {
    /// The document, by file name ([`PartFiles::name`]), or
    /// [`THIS_DOCUMENT`] for the rows' own.
    pub document: String,
    /// The node's refusal exactly as its own document says it
    /// (`CarriedLevel::line_in`), its nodes mentioned in the document
    /// that holds them: a part's are not this document's, so they are
    /// no link on its screen.
    pub line: Sentence,
}

/// The label of a carried level whose node is in the document the rows
/// are drawn from.
pub const THIS_DOCUMENT: &str = "this document";

/// A node's status, as its row reads it: a glyph on its recipe graph
/// box, all of it in the node's status section (`crate::pane::status`).
#[derive(Clone, Debug, PartialEq)]
pub enum RowStatus {
    /// The node produced a value.
    Ok,
    /// **The node has no result yet**, and has been waited for long enough
    /// to say so ([`crate::session::DocSession::mark_awaited`]).
    Underway {
        /// Why it has none.
        owed: pncad::document::Owed,
        /// What it waits for, in words ([`owed_said`]).
        said: Option<Sentence>,
    },
    /// The node's own operation failed: the failure as one value, the
    /// refusals it carries, and where it stands.
    Failed {
        /// **The failure as one value** (`NodeError::failure`): what the
        /// Properties pane and the viewport's callout draw, in parts.
        failure: Box<pncad::document::Failure>,
        /// **The refusals the failure points at and does not quote**, one
        /// per level ([`carried_lines`]): another node's refusal, with
        /// its own recourse, said under this node's words exactly as
        /// that node's own document says it. Empty for a failure that carries
        /// none.
        carried: Vec<CarriedLine>,
        /// **Where the failure stands**, one line per entry of its site
        /// (`NodeErrorKind::site`, [`site_lines`]): every entry, the ones
        /// the viewport lights and the ones it cannot, each of those
        /// with why, so no entry is dropped (`crates/viewer/README.md`,
        /// *What the picture shows*). Empty for a failure that cites no
        /// entity.
        site: Vec<SiteSaid>,
    },
    /// **An outline that is only unfinished, and that nothing reads**
    /// (`Evaluation::unfinished`): `line` says what it still needs.
    Unfinished {
        /// What it still needs, in the profile editor's words
        /// ([`crate::sketch::replay_refusal`]).
        line: Sentence,
    },
    /// The failure this row shows is not its own: it is downstream of
    /// a failure at `through`.
    ///
    /// Two things arrive here: a DAG descendant of a failed node, which
    /// the evaluation itself reports as poisoned; and a node the
    /// placement solve left without a pose because the bundle of a
    /// placement it is chained to refused, which the evaluation reports
    /// as its own `Failed` (the module header's second section).
    Poisoned {
        /// The row to go and read: a node THESE ROWS badge `Failed`,
        /// so the walk is one hop as DRAWN and not merely as evaluated
        /// (`poisoned_through` pays for the difference).
        through: RecipeNodeId,
        /// The pointer at `through` — [`downstream_wording`], never
        /// the cause's own text. `None` only if the chain does not end
        /// at a failure at all: a broken invariant reported as absence
        /// rather than papered over with an invented cause.
        message: Option<String>,
    },
    /// The node has no entry in this evaluation: the document the run
    /// evaluated did not hold it.
    Unevaluated,
    /// **The node has no result to wear**: a `new_space()`
    /// ([`Node::is_new_space`]), which defines a space, holds
    /// nothing and is never evaluated, under a run or before one.
    NoResult,
}

impl RowStatus {
    /// A short badge label — the status axis alone, without the
    /// payload.
    pub fn badge(&self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Underway { owed, .. } => match owed {
                pncad::document::Owed::Running => "being worked out",
                pncad::document::Owed::Waiting { .. } | pncad::document::Owed::Queued => "waiting",
                pncad::document::Owed::Stopped => "not worked out",
            },
            Self::Failed { .. } => "FAILED",
            Self::Unfinished { .. } => "unfinished",
            Self::Poisoned { .. } => "POISONED",
            Self::Unevaluated => "—",
            Self::NoResult => "no result",
        }
    }

    /// **Whether this row is one a reader may need to act on** — the
    /// module header's *which row a failure sends the eye to*, as a
    /// value.
    ///
    /// Only a node whose OWN operation refused is
    /// [`Tone::Actionable`]. A row that was never run has nothing to
    /// act on yet, an unfinished outline is no fault, and a poisoned row shows someone else's failure and
    /// points at the row that owns it, so both stay
    /// [`Tone::Advisory`] and the eye goes to the one row a reader can
    /// do something about — a document with six rows downstream of one
    /// broken feature has one loud row, not seven. A mate refusal is
    /// actionable on the placements it blames ([`blamed_mates`]).
    ///
    /// **Total**, because an `Ok` row still has a
    /// [`badge`](RowStatus::badge) — a report, nothing to act on. Whether a given surface DRAWS that badge is the
    /// surface's own decision and not this axis: the node's status
    /// stays silent on a healthy row, and the end-to-end walk prints
    /// every row's badge including `ok`.
    pub fn tone(&self) -> Tone {
        match self {
            Self::Ok
            | Self::Underway { .. }
            | Self::Unfinished { .. }
            | Self::Unevaluated
            | Self::NoResult
            | Self::Poisoned { .. } => Tone::Advisory,
            Self::Failed { .. } => Tone::Actionable,
        }
    }
}

/// **One recipe node's row**: what a graph box and the node's status
/// read.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeRow {
    /// The recipe node this row is.
    pub id: RecipeNodeId,
    /// The node as a sentence speaks it: its kind noun, its label when
    /// it has one, and its tag.
    pub spoken: SpokenNode,
    /// What the viewer calls it ([`name_of`]).
    pub name: String,
    /// **Which one of its kind this node is**, when the node itself can
    /// say — an instance's part by its file name ([`part_file`]).
    /// `None` is a node kind that has no such sentence, not a sentence
    /// that came out empty.
    pub which: Option<String>,
    /// **The placements copying a body this node defines**, wherever
    /// they stand ([`pncad::document::ReadIndex::placements_of`]): the
    /// node's readers at the source seat, which its Properties lists,
    /// and the placed badge (A10) that counts them. A copy of one piece
    /// of a placement (a pick) reads it, and its Properties list it, but
    /// it is no copy of it and the badge does not count it.
    pub placements: Vec<RecipeNodeId>,
    /// What the evaluation said about it.
    pub status: RowStatus,
    /// **Another node whose own slot refused**, when a
    /// [`RowStatus::Failed`] row's error names one: whatever
    /// `repair_named` answers for the row's own error, never this row.
    /// That node's own row may read `Ok`.
    ///
    /// `None` on every row that is not `Failed`. A row's other links
    /// carry their own target: a `Poisoned` row's is its `through`,
    /// and an assertion's is its [`Asserted::measure`].
    pub repair_at: Option<Named>,
    /// **What this row's `Ok` value says** ([`Readout`]); `None` on a
    /// value that says nothing beyond `Ok`, and on every other row,
    /// whose status says why there is none.
    pub readout: Option<Readout>,
    /// **The acts this row offers**: a [`RowStatus::Failed`] row's own
    /// failure's ([`crate::recourse::offers`]), then an instance's
    /// standing's ([`crate::recourse::standing_offers`]), read off the
    /// landed run only while it is the committed document's
    /// (`DocSession::node_rows`). Empty on every other row.
    pub offers: Vec<crate::recourse::Offer>,
    /// **An instance row's standing** in the session's read of its
    /// folder ([`crate::parts::StoreRead::standing`]): `None` on every
    /// other row, on an instance whose part the read did not reach, and
    /// on one that failed for want of its part's file, whose failure says
    /// so.
    pub standing: Option<crate::parts::Standing>,
}

/// **An answer, and what it waits for**: a control draws it either way,
/// live only where it waits for nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settled<V> {
    /// The answer: this moment's, or the last there was.
    pub answer: V,
    /// What this moment's answer waits for; `None` where `answer` is it.
    pub waits: Option<Waits>,
}

/// **What an answer read off a run waits for.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Waits {
    /// The run: the one landed is of an earlier document.
    Run,
    /// A result that the document's run does not have yet, of those that
    /// the answer reads.
    Node {
        /// The node whose result it is.
        node: RecipeNodeId,
        /// Why there is none.
        owed: pncad::document::Owed,
    },
    /// The trial of the act, which is running or queued.
    Trial,
}

impl Waits {
    /// The words for [`Self::Run`].
    pub const RUN: &'static str = "the last change has not been evaluated yet";
    /// The words for [`Self::Trial`].
    pub const TRIAL: &'static str = "checking what this would do";

    /// **The words a greyed control says it in**, naming the node of `doc`
    /// that is worked out now, or that was not.
    pub fn said(self, doc: &Doc<ProfileProgram>) -> String {
        said_in(
            doc,
            &pncad::document::Said(&self, Speaker::of(doc)).sentence(),
        )
    }
}

/// The node waited for, named.
impl pncad::document::Say for Waits {
    fn say(&self, f: &mut Sentence, by: Speaker<'_>) -> core::fmt::Result {
        use pncad::document::Owed;
        let (node, owed) = match *self {
            Self::Run => return f.write_str(Self::RUN),
            Self::Trial => return f.write_str(Self::TRIAL),
            Self::Node { node, owed } => (node, owed),
        };
        let (node, rest) = match owed {
            Owed::Stopped => (node, "was not worked out: the evaluation was stopped"),
            Owed::Waiting { on } => (on, "is still being worked out"),
            Owed::Running => (node, "is still being worked out"),
            Owed::Queued => (node, "is still to be worked out"),
        };
        pncad::document::say!(f, by.node(node), " ", rest)
    }
}

/// Its words where no document is to hand.
impl core::fmt::Display for Waits {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints
        display_said(self, Speaker::TAG, f)
    }
}

/// **What a node with no result yet waits for**, where it waits for
/// another: a clause after "waiting", or after what is drawn meanwhile.
#[must_use]
pub fn owed_said(doc: &Doc<ProfileProgram>, owed: pncad::document::Owed) -> Option<Sentence> {
    match owed {
        pncad::document::Owed::Waiting { on } => Some(pncad::document::sentence!(
            "until ",
            Speaker::of(doc).node(on),
            " is worked out"
        )),
        pncad::document::Owed::Running
        | pncad::document::Owed::Queued
        | pncad::document::Owed::Stopped => None,
    }
}

/// **One constraint of a placement**: its address and what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstraintRow {
    /// The constraint's address: its placement and minted id.
    pub mate: MateRef,
    /// What the constraint is, in a few words ([`constraint_said`]).
    pub said: String,
    /// Whether it is a mate — the one kind `remove` is offered on,
    /// since a value's freedom is always set.
    pub is_mate: bool,
}

/// **What a constraint is, as the Properties pane lists it**: its 1-based
/// position in its bundle (`at`), then `mate` for a mate, and the
/// freedom a value sets — `constraint 1: mate`,
/// `constraint 2: spin about z value`. Never its minted id, which is an arena
/// key and no word a person reads.
pub fn constraint_said(at: usize, constraint: &Constraint) -> String {
    said_as(at, constraint.value().map(|value| &value.coord))
}

/// [`constraint_said`] of a constraint known by its kind: a mate where
/// `value` is `None`, else the value setting that freedom.
fn said_as<R>(at: usize, value: Option<&Coord<R>>) -> String {
    match value {
        None => format!("constraint {at}: mate"),
        Some(coord) => format!("constraint {at}: {}", coord.value_label()),
    }
}

impl ConstraintRow {
    /// **Constraint `at` of its bundle, addressed `mate`**: a mate
    /// where `value` is `None`, else the value setting that freedom.
    pub(crate) fn new<R>(mate: MateRef, at: usize, value: Option<&Coord<R>>) -> Self {
        Self {
            mate,
            said: said_as(at, value),
            is_mate: value.is_none(),
        }
    }
}

/// `node`'s constraints in bundle order, empty for a node that is no
/// placement.
pub fn constraint_rows(id: RecipeNodeId, node: &Node<ProfileProgram>) -> Vec<ConstraintRow> {
    numbered_constraints(node)
        .map(|(at, constraint)| {
            ConstraintRow::new(
                MateRef::new(id, constraint.id),
                at,
                constraint.value().map(|value| &value.coord),
            )
        })
        .collect()
}

/// **A constraint row for a pane's test**: constraint `at` of
/// `placement`'s bundle, minted `n`, a mate where `value` is `None`.
#[cfg(test)]
pub(crate) fn test_constraint_row(
    placement: RecipeNodeId,
    n: u64,
    at: usize,
    value: Option<Coord>,
) -> ConstraintRow {
    use pncad::document::{ConstraintId, MintId};
    let id = ConstraintId(MintId::new(0, test_utils::refusal::tagged(n)));
    ConstraintRow::new(MateRef::new(placement, id), at, value.as_ref())
}

/// **A placement's constraints, each with the number a person finds it
/// by**: its 1-based position in the bundle, the number it and its
/// seats are said by in the Properties. None for a node that
/// holds no bundle.
pub fn numbered_constraints(
    node: &Node<ProfileProgram>,
) -> impl Iterator<Item = (usize, &Constraint)> {
    let bundle = node.bundle().unwrap_or(&[]);
    bundle.iter().enumerate().map(|(at, held)| (at + 1, held))
}

impl NodeRow {
    /// **How loud this row is drawn**: its status's tone
    /// ([`RowStatus::tone`]), except on a requirement's row, which is
    /// `Ok` and as loud as where the requirement stands
    /// ([`Judged::tone`]).
    pub fn tone(&self) -> Tone {
        self.requirement()
            .map_or_else(|| self.status.tone(), |held| held.judged().tone())
    }

    /// **The requirement this row is**, where it has an answer or is
    /// owed one ([`Requirement`]). `None` for a node that is no
    /// requirement, and for a requirement whose own inputs failed: that
    /// one has no answer, its row is poisoned or failed, and the
    /// toolbar's `failed:` badge names the node to repair
    /// ([`crate::frame::failed_badge`]).
    pub fn requirement(&self) -> Option<Requirement<'_>> {
        self.readout.as_ref()?.requirement()
    }

    /// **What a screen reader is told of this row**, in a word: where a
    /// requirement stands, or the node's status.
    pub fn status_word(&self) -> &'static str {
        match (self.requirement(), &self.status) {
            (Some(held), _) => held.judged().word(),
            (None, RowStatus::Unevaluated) => "not evaluated",
            (None, other) => other.badge(),
        }
    }
}

/// **Where a requirement stands**: the one word for it, and how loud it
/// is, which the toolbar's `checks:` badge, the Checks window, the
/// recipe graph's box, the node's Properties and the callout on the
/// picture all read (GUI-DESIGN G6). In the order a reader needs them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Judged {
    /// The geometry does not meet it.
    Broken,
    /// It was asked and has no answer ([`Requirement::why`] says why).
    Undecided,
    /// Its answer is owed: it is being certified, or will be when an
    /// evaluation lands.
    Pending,
    /// The geometry meets it.
    Holds,
}

impl Judged {
    /// The word every surface says it in.
    pub fn word(self) -> &'static str {
        match self {
            Self::Broken => "broken",
            Self::Undecided => "undecided",
            Self::Pending => "pending",
            Self::Holds => "holds",
        }
    }

    /// **How loud it is said**: a broken requirement is one the author
    /// recorded and the part does not meet, so it is one to act on.
    /// Every other state is a report.
    pub fn tone(self) -> Tone {
        match self {
            Self::Broken => Tone::Actionable,
            Self::Undecided | Self::Pending | Self::Holds => Tone::Advisory,
        }
    }
}

/// **A requirement as every surface says it**: where it stands, what was
/// asked, what was found, and why it has no answer. Read off a row's
/// readout, so no surface words any of the four.
#[derive(Clone, Copy, Debug)]
pub enum Requirement<'r> {
    /// A bound on a value.
    Value(&'r Asserted),
    /// A clearance.
    Clearance(&'r Cleared),
    /// A claim about a mould.
    Mould(&'r Moulded),
}

/// **Which answer a requirement has, for telling whether it is still the
/// same one**: where it stands and the number it was decided on, and no
/// name, so renaming what it reads changes nothing here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    judged: Judged,
    /// What a clearance's answer is of: a pair, shared material, a body
    /// crossing itself. The value's own verdict is `judged` whole.
    kind: Option<core::mem::Discriminant<pncad::analysis::ClearanceOutcome>>,
    /// The measured number's bits.
    measured: Option<u64>,
    /// How many of a pattern's members stand there.
    members: Option<Members>,
}

impl Requirement<'_> {
    /// Which answer it has ([`Answer`]).
    pub fn answer(&self) -> Answer {
        let judged = self.judged();
        match self {
            Self::Value(asserted) => Answer {
                judged,
                kind: None,
                measured: match &asserted.verdict {
                    AssertionVerdict::Holds { measured, .. }
                    | AssertionVerdict::Violated { measured, .. } => {
                        Some(measured.canonical.to_bits())
                    }
                    AssertionVerdict::Unevaluated { .. }
                    | AssertionVerdict::Clearance(_)
                    | AssertionVerdict::Releases(_)
                    | AssertionVerdict::LeastDraft(_) => None,
                },
                members: asserted.members,
            },
            Self::Clearance(cleared) => Answer {
                judged,
                kind: match &cleared.answer {
                    Certified::Answered(answer) => Some(core::mem::discriminant(answer)),
                    Certified::Certifying
                    | Certified::Stopped
                    | Certified::NotRun
                    | Certified::OutOfBudget { .. } => None,
                },
                measured: cleared.pair().map(|pair| pair.distance.to_bits()),
                members: None,
            },
            Self::Mould(moulded) => Answer {
                judged,
                kind: None,
                measured: moulded.number().map(f64::to_bits),
                members: moulded.members,
            },
        }
    }

    /// Where it stands.
    pub fn judged(&self) -> Judged {
        match self {
            Self::Value(asserted) => asserted.judged(),
            Self::Clearance(cleared) => cleared.judged(),
            Self::Mould(moulded) => moulded.judged(),
        }
    }

    /// **What was asked and what was found**, in `notation`: `asked
    /// distance ≥ 1.9 mm, measured 1 mm`, or what was asked alone where
    /// nothing was found to say.
    pub fn said(&self, notation: Notation) -> String {
        let (asked, found) = match self {
            Self::Value(asserted) => (asserted.asked(notation), asserted.found(notation)),
            Self::Clearance(cleared) => (cleared.equation(notation), cleared.found(notation)),
            Self::Mould(moulded) => (moulded.asked(notation), moulded.found(notation)),
        };
        match found {
            Some(found) => format!("asked {asked}, {found}"),
            None => format!("asked {asked}"),
        }
    }

    /// **Why it has no answer**, with its recourse, where it has none.
    pub fn why(&self) -> Option<Sentence> {
        match self {
            Self::Value(asserted) => asserted.why(),
            Self::Clearance(cleared) => cleared.sentence(),
            Self::Mould(moulded) => moulded.why(),
        }
    }
}

/// **What an `Ok` value says**, on its own row: a measure's value or
/// the kernel's reason it has none, an assertion's verdict over that
/// value, a value that holds no material where the node could have
/// made some, and what a mate did in the solve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Readout {
    /// The value, as a quantity: spelled when the row is DRAWN
    /// ([`Computed::spelled`]), in the working notation in force then,
    /// so a notation changed after the run re-spells it.
    Value(Computed),
    /// How near two axes pass, at a place beside neither part, and how far
    /// off both of them it is ([`ValuePayload::Measure`]).
    Passes {
        /// The value.
        value: Computed,
        /// How far off.
        off: Computed,
    },
    /// An assertion's verdict.
    Asserted(Asserted),
    /// A clearance requirement, as its equation and its answer.
    Clearance(Cleared),
    /// A requirement that a body releases, or that faces have a draft.
    Mould(Moulded),
    /// A boolean's typed empty result, or a split with a side that
    /// holds no material: ∅, a legal value every body seat reads by its
    /// algebra and only a read of its cells refuses, so the row it came
    /// from says so.
    Empty(Emptiness),
}

impl Readout {
    /// This requirement with its answer still to come; `None` for the
    /// readout of anything else.
    pub(crate) fn pending(self) -> Option<Self> {
        match self {
            Self::Asserted(asserted) => Some(Self::Asserted(Asserted {
                owed: true,
                ..asserted
            })),
            Self::Clearance(cleared) => Some(Self::Clearance(Cleared {
                answer: Certified::Certifying,
                ..cleared
            })),
            Self::Mould(moulded) => Some(Self::Mould(Moulded {
                owed: true,
                ..moulded
            })),
            Self::Value(_) | Self::Passes { .. } | Self::Empty(_) => None,
        }
    }

    /// The requirement this readout answers, where it is one's.
    fn requirement(&self) -> Option<Requirement<'_>> {
        match self {
            Self::Asserted(asserted) => Some(Requirement::Value(asserted)),
            Self::Clearance(cleared) => Some(Requirement::Clearance(cleared)),
            Self::Mould(moulded) => Some(Requirement::Mould(moulded)),
            Self::Value(_) | Self::Passes { .. } | Self::Empty(_) => None,
        }
    }
}

/// **Which part of a value holds no material**, and its phrase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Emptiness {
    /// The whole value, at a node that did not decide it: a copy or a
    /// feature of an empty body, a split with neither side.
    Whole,
    /// The whole value of a boolean, and why.
    Because(EmptyWhy),
    /// One side of a split.
    Half(SplitHalf),
}

/// **Why a body holds no material**, read off its operation and what
/// its operands hold: no failure, and nothing a check finds. An operand
/// that was empty already is the reason, at every operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmptyWhy {
    /// An intersect whose operands each have material: no point is in
    /// every one.
    NothingShared,
    /// An intersect an operand of which is itself empty.
    OperandEmpty,
    /// A subtract whose kept body has material: the tool holds all of
    /// it, or several tools do between them.
    AllRemoved {
        /// Whether its tools are more than one body.
        several: bool,
    },
    /// A subtract whose kept body is itself empty.
    NothingKept,
    /// A union: every operand is empty, or it has none.
    NothingJoined,
    /// Any other body made from one that is itself empty: a copy, a
    /// row, a mirror image.
    MadeOfNothing,
}

impl Emptiness {
    /// **The emptiness in a word or two**, where there is no room for
    /// why: a recipe graph box.
    pub fn short(self) -> &'static str {
        match self {
            Self::Whole | Self::Because(_) => "empty",
            Self::Half(SplitHalf::Above) => "above half empty",
            Self::Half(SplitHalf::Below) => "below half empty",
        }
    }
}

impl std::fmt::Display for Emptiness {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Whole | Self::Half(_) => f.write_str(self.short()),
            Self::Because(why) => {
                let why = match why {
                    EmptyWhy::NothingShared => "its operands share no material",
                    EmptyWhy::OperandEmpty => "one of its operands is empty",
                    EmptyWhy::AllRemoved { several: false } => "the tool removes all of it",
                    EmptyWhy::AllRemoved { several: true } => "the tools remove all of it",
                    EmptyWhy::NothingKept => "the body it cuts is empty",
                    EmptyWhy::NothingJoined => "its operands hold no material",
                    EmptyWhy::MadeOfNothing => "the body it is made from is empty",
                };
                write!(f, "{}: {why}", self.short())
            }
        }
    }
}

/// **An assertion's verdict, as its row says it**: the kernel's
/// verdict with both numbers carried as the measure's own value is
/// ([`Computed`], in the measure's dimension, spelled when drawn), the
/// relation it states to the bound, and which measure that is.
#[derive(Clone, Debug, PartialEq)]
pub struct Asserted {
    /// The landed verdict.
    pub verdict: AssertionVerdict<Computed>,
    /// How the value must relate to the bound.
    pub relation: AssertionRelation,
    /// What the value is called ([`measured_said`]).
    pub what: String,
    /// The bound, as the author wrote it.
    pub bound: Bound,
    /// The measure under the value the assertion bounds, or `None` for a
    /// value no measure is under.
    pub measure: Option<SpokenNode>,
    /// Where it is asked of each member of a pattern, how many of them
    /// stand where [`Self::verdict`], the worst member's, does.
    pub members: Option<Members>,
    /// Whether [`Self::verdict`] is the run before's, and this one's is
    /// still to come: the requirement is then pending, and says nothing of
    /// what was found.
    pub owed: bool,
}

/// **How many of a pattern's members stand where the worst does.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Members {
    /// Those that stand there.
    pub count: usize,
    /// All of them.
    pub of: usize,
}

// `AssertionVerdict` derives `PartialEq` alone, for its scalar's sake;
// over bitwise-compared numbers and an `Eq` reason it is an equivalence.
impl Eq for Asserted {}

impl Asserted {
    /// Where the requirement stands.
    pub fn judged(&self) -> Judged {
        if self.owed {
            return Judged::Pending;
        }
        judged_of(&self.verdict)
    }

    /// **What is asked**, in `notation`: `distance ≥ 1.9 mm`, or
    /// `distance ≥ wall = 1.9 mm` where the bound is a named variable.
    pub fn asked(&self, notation: Notation) -> String {
        let relation = match self.relation {
            AssertionRelation::AtLeast => "≥",
            AssertionRelation::AtMost => "≤",
            AssertionRelation::Equal => "=",
        };
        format!("{} {relation} {}", self.what, self.bound.spelled(notation))
    }

    /// **What was measured**, in `notation`, or `None` where the verdict
    /// has no numbers. A broken requirement whose two numbers read alike
    /// at the digits shown says how far apart they are. One asked of each
    /// member of a pattern says how many of them stand there, and where it
    /// is broken the number is the one farthest off: `measured 5 mm at
    /// worst, broken on 2 of 3 members`.
    pub fn found(&self, notation: Notation) -> Option<String> {
        if self.owed {
            return None;
        }
        let Some(Members { count, of }) = self.members else {
            return self.measured(notation);
        };
        let judged = self.judged();
        let shared = format!("{} on {count} of {of} members", judged.word());
        Some(
            match self.measured(notation).filter(|_| judged == Judged::Broken) {
                Some(measured) => format!("{measured} at worst, {shared}"),
                None => shared,
            },
        )
    }

    /// The verdict's measured number, as [`Self::found`] says it.
    fn measured(&self, notation: Notation) -> Option<String> {
        match &self.verdict {
            AssertionVerdict::Holds { measured, .. } => {
                Some(format!("measured {}", measured.spelled(notation)))
            }
            AssertionVerdict::Violated { measured, bound } => {
                let said = measured.spelled(notation);
                Some(if said == bound.spelled(notation) {
                    let off = Computed {
                        canonical: (measured.canonical - bound.canonical).abs(),
                        ..*measured
                    };
                    format!("measured {said}, off by {}", off.spelled(notation))
                } else {
                    format!("measured {said}")
                })
            }
            AssertionVerdict::Unevaluated { .. }
            | AssertionVerdict::Clearance(_)
            | AssertionVerdict::Releases(_)
            | AssertionVerdict::LeastDraft(_) => None,
        }
    }

    /// Why there is no verdict, with the recourse.
    fn why(&self) -> Option<Sentence> {
        if self.owed {
            return None;
        }
        match &self.verdict {
            AssertionVerdict::Unevaluated { reason } => {
                // reads-at: at_rest — an assertion's measurement is read at rest
                let said = reason.render(pncad::geom_brep::recourse::Reading::AtRest);
                Some(said.to_string().into())
            }
            AssertionVerdict::Holds { .. }
            | AssertionVerdict::Violated { .. }
            | AssertionVerdict::Clearance(_)
            | AssertionVerdict::Releases(_)
            | AssertionVerdict::LeastDraft(_) => None,
        }
    }
}

/// **A clearance requirement, as its row says it**: the claim read as
/// an equation — `clearance(<a>, <b>) ≥ 2 mm` — with both seats and
/// every bound in the document's own words, and the answer the run in
/// hand gave it.
#[derive(Clone, Debug, PartialEq)]
pub struct Cleared {
    /// The first seat, as the document says it.
    pub a: String,
    /// The second seat.
    pub b: String,
    /// The bounds, each the length it evaluates to where it does.
    pub bounds: pncad::document::ClearanceBounds<Bound>,
    /// What the run in hand said.
    pub answer: Certified,
}

// `ClearanceOutcome` derives `PartialEq` alone, over a witness pair's
// raw `f64`s. Value equality is an equivalence over finite numbers, and
// a pair's numbers are finite: they are points the `f64` verifier placed
// on two faces and the distance between them (`clearance::closest_pair`).
impl Eq for Cleared {}

/// **A requirement about a mould, as its row says it**: that a body
/// releases along a pull, or that faces lean from it by an angle. Its
/// verdict is the kernel's own, and what is not decided is said undecided.
#[derive(Clone, Debug, PartialEq)]
pub struct Moulded {
    /// What it is of, as the document says it.
    pub of: String,
    /// The angle asked, for a draft; `None` for a release.
    pub angle: Option<Bound>,
    /// Along what the part is pulled ([`pull_said`]).
    pull: String,
    /// The verdict, of a pattern's members the worst.
    pub verdict: MouldVerdict,
    /// The names of the faces that break it, as the body's own table spells
    /// them: a pattern's member's as its family's, which say the member.
    faces: Vec<StableName>,
    /// The faces that break it, in the document's words.
    told: String,
    /// Why it was not decided.
    why: Option<Sentence>,
    /// How many of a pattern's members stand where `verdict` does.
    pub members: Option<Members>,
    /// Whether its answer is still to come.
    owed: bool,
}

// Its numbers are the finite ones of a verdict's evidence, as a
// clearance's are.
impl Eq for Moulded {}

/// The kernel's verdict on a requirement about a mould.
#[derive(Clone, Debug, PartialEq)]
pub enum MouldVerdict {
    /// Whether a body releases.
    Releases(pncad::document::ReleaseVerdict),
    /// Whether faces have a draft.
    Draft(pncad::document::DraftVerdict),
}

impl MouldVerdict {
    /// The verdict of a claim about a mould; `None` for any other's.
    fn of(verdict: AssertionVerdict<f64>) -> Option<Self> {
        match verdict {
            AssertionVerdict::Releases(verdict) => Some(Self::Releases(*verdict)),
            AssertionVerdict::LeastDraft(verdict) => Some(Self::Draft(*verdict)),
            AssertionVerdict::Holds { .. }
            | AssertionVerdict::Violated { .. }
            | AssertionVerdict::Unevaluated { .. }
            | AssertionVerdict::Clearance(_) => None,
        }
    }

    fn judged(&self) -> Judged {
        let holds = match self {
            Self::Releases(verdict) => verdict.holds(),
            Self::Draft(verdict) => verdict.holds(),
        };
        match holds {
            Some(false) => Judged::Broken,
            Some(true) => Judged::Holds,
            None => Judged::Undecided,
        }
    }

    /// How far it misses by, in metres: an undercut's gap, or how far a
    /// face falls behind.
    fn number(&self) -> Option<f64> {
        use pncad::document::{DraftVerdict, ReleaseVerdict};
        match self {
            Self::Releases(ReleaseVerdict::Undercut(line)) => Some(line.gap),
            Self::Draft(DraftVerdict::Short(short)) => Some(short.behind.below),
            Self::Releases(
                ReleaseVerdict::Releases
                | ReleaseVerdict::NotDecided { .. }
                | ReleaseVerdict::NeedsCertifyingLane { .. },
            )
            | Self::Draft(DraftVerdict::Drafted | DraftVerdict::NotDecided { .. }) => None,
        }
    }

    /// The faces the verdict names: an undercut's two, or the short one.
    fn faces(&self) -> Vec<&pncad::document::ClaimedFace> {
        use pncad::document::{DraftVerdict, ReleaseVerdict};
        match self {
            Self::Releases(ReleaseVerdict::Undercut(line)) => vec![&line.leaves, &line.enters],
            Self::Draft(DraftVerdict::Short(short)) => vec![&short.face],
            Self::Releases(
                ReleaseVerdict::Releases
                | ReleaseVerdict::NotDecided { .. }
                | ReleaseVerdict::NeedsCertifyingLane { .. },
            )
            | Self::Draft(DraftVerdict::Drafted | DraftVerdict::NotDecided { .. }) => Vec::new(),
        }
    }
}

impl Moulded {
    /// Where the requirement stands.
    pub fn judged(&self) -> Judged {
        if self.owed {
            return Judged::Pending;
        }
        self.verdict.judged()
    }

    /// The number its answer was decided on ([`MouldVerdict::number`]).
    fn number(&self) -> Option<f64> {
        self.verdict.number()
    }

    /// **What is asked**, in `notation`: `<body> releases along <pull>`, or
    /// `draft of <faces> ≥ 2° along <pull>`.
    pub fn asked(&self, notation: Notation) -> String {
        let Self { of, pull, .. } = self;
        match &self.angle {
            None => format!("{of} releases {pull}"),
            Some(angle) => format!("draft of {of} ≥ {} {pull}", angle.spelled(notation)),
        }
    }

    /// **What was found**, in `notation`: the undercut or the short face
    /// that breaks it, and how many of a pattern's members stand there.
    pub fn found(&self, notation: Notation) -> Option<String> {
        use pncad::document::Dimension;
        use pncad::document::{DraftVerdict, ReleaseVerdict};
        if self.owed {
            return None;
        }
        let said = |canonical: f64, dimension| {
            Computed {
                canonical,
                dimension,
            }
            .spelled(notation)
        };
        let found = match &self.verdict {
            MouldVerdict::Releases(ReleaseVerdict::Undercut(line)) => Some(format!(
                "found an undercut of at least {} between {}, and one on every line within {}",
                said(line.gap, Dimension::Length),
                self.told,
                said(line.reach, Dimension::Length)
            )),
            MouldVerdict::Draft(DraftVerdict::Short(short)) => Some(format!(
                "found {} leaning {}, which falls {} behind",
                self.told,
                said(short.lean, Dimension::Angle),
                said(short.behind.below, Dimension::Length)
            )),
            MouldVerdict::Releases(
                ReleaseVerdict::Releases
                | ReleaseVerdict::NotDecided { .. }
                | ReleaseVerdict::NeedsCertifyingLane { .. },
            )
            | MouldVerdict::Draft(DraftVerdict::Drafted | DraftVerdict::NotDecided { .. }) => None,
        };
        let shared = self.members.map(|Members { count, of }| {
            format!("{} on {count} of {of} members", self.judged().word())
        });
        match (found, shared) {
            (Some(found), Some(shared)) => Some(format!("{found} at worst, {shared}")),
            (found, shared) => found.or(shared),
        }
    }

    /// **Why it was not decided**, in the kernel's reasons.
    pub fn why(&self) -> Option<Sentence> {
        if self.owed { None } else { self.why.clone() }
    }

    /// The names of the faces that break it.
    pub fn faces(&self) -> &[StableName] {
        &self.faces
    }
}

/// **What a claim about a mould fails on**: an undercut's line, by its two
/// ends, or the point where a face that is short of its draft leans the
/// least.
#[derive(Clone, Debug)]
pub struct MouldFailure {
    /// The output whose body the claim is of.
    pub output: (RecipeNodeId, u8),
    /// The space that body is in, whose coordinates [`Self::points`] are.
    pub space: Option<pncad::document::VarId>,
    /// The faces: the two an undercut runs between, or the short one.
    pub faces: Vec<StableName>,
    /// The line's two ends, or the one point.
    pub points: Vec<pncad::geom_core::Point3<f64>>,
}

/// [`MouldFailure`] of the requirement `id`, off `evaluation`; `None` for
/// one that is about no mould, or did not fail there.
pub(crate) fn mould_failure(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    id: RecipeNodeId,
) -> Option<MouldFailure> {
    use pncad::document::{DraftVerdict, ReleaseVerdict};
    let Some(Readout::Mould(moulded)) = readout_of(doc, id, doc.node(id)?, evaluation) else {
        return None;
    };
    let points = match &moulded.verdict {
        MouldVerdict::Releases(ReleaseVerdict::Undercut(line)) => vec![line.from, line.to],
        MouldVerdict::Draft(DraftVerdict::Short(short)) => vec![short.at],
        MouldVerdict::Releases(
            ReleaseVerdict::Releases
            | ReleaseVerdict::NotDecided { .. }
            | ReleaseVerdict::NeedsCertifyingLane { .. },
        )
        | MouldVerdict::Draft(DraftVerdict::Drafted | DraftVerdict::NotDecided { .. }) => {
            return None;
        }
    };
    let body = moulded_body(doc, id)?.read;
    Some(MouldFailure {
        output: evaluation.read_port(body)?,
        space: doc.operand_space(&pncad::document::Operand::Var(body)),
        faces: moulded.faces,
        points: (points.into_iter())
            .map(|[x, y, z]| pncad::geom_core::Point3::new(x, y, z))
            .collect(),
    })
}

/// **The body that the claim `id` about a mould is of**, through the source
/// that reads it: a body whole, or a pattern's member at its indices. `None`
/// for a node that claims nothing of a mould.
pub(crate) fn moulded_body(
    doc: &Doc<ProfileProgram>,
    id: RecipeNodeId,
) -> Option<pncad::document::BodyRead<pncad::document::VarId>> {
    let of = match doc.node(id)? {
        Node::Assertion(editor_core::Claim::Releases { body: of, .. })
        | Node::Assertion(editor_core::Claim::LeastDraft { faces: of, .. }) => *of,
        _ => return None,
    };
    Some(match doc.selection(of) {
        Some(select) => doc.selected_body(select),
        None => doc.through_sources(of),
    })
}

/// **Along what a part is pulled, said**: `along the normal of <face>`, or
/// `against` it where the pull is the flip of one, so that two claims of one
/// part are told apart by their pulls.
fn pull_said(
    doc: &Doc<ProfileProgram>,
    by: Speaker<'_>,
    pull: &pncad::document::pose::RoleRead<pncad::document::VarId>,
) -> String {
    use pncad::document::VarDef;
    use pncad::document::pose::PoseDef;
    // A pull with a name is said by it; one written in place, by what it is
    // read off.
    let in_place = |var| match doc.var(var)?.def() {
        VarDef::Pose(def) if doc.var_name(var).is_none() => Some(def),
        _ => None,
    };
    let (way, pull) = match in_place(pull.read) {
        Some(PoseDef::Flip { pose }) if pull.role.is_none() => ("against", pose),
        _ => ("along", pull),
    };
    let of = match in_place(pull.read) {
        Some(PoseDef::Plane { face }) => seat_said(doc, by, *face),
        _ => seat_said(doc, by, pull.read),
    };
    match pull.role {
        Some(role) => format!("{way} the {role} of {of}"),
        None => format!("{way} {of}"),
    }
}

/// **The name of a claim's face in its body's own table.** A claim asked of
/// each member of a pattern names a face as the member does, which is every
/// member's name for it: `at` is the body read and the claim's own member,
/// whose family's name it is answered as.
fn face_in_table(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    id: RecipeNodeId,
    (body, member): (
        &pncad::document::BodyRead<pncad::document::VarId>,
        Option<usize>,
    ),
    name: &StableName,
) -> StableName {
    let own = || {
        let family = doc.operation_of(body.read)?;
        let read = crate::world::members_read(doc, id, family, &body.at)?;
        let at = usize::try_from(*read.get(member?)?).ok()?;
        let key = crate::world::members_of(doc, family)?.into_iter().nth(at)?;
        let key = (key.into_iter())
            .map(|value| u32::try_from(value).ok())
            .collect::<Option<Vec<_>>>()?;
        pncad::select::family_entity(evaluation, body.read, &key, name)
    };
    own().unwrap_or_else(|| name.clone())
}

/// **The row of the claim `id` about a mould**: of `of`, along `pull`, at
/// `angle` for a draft, its verdicts one per member of the pattern it reads,
/// or one. `None` only where a pattern has no member to ask it of.
fn moulded(
    (doc, evaluation, by): (&Doc<ProfileProgram>, &Evaluation<f64>, Speaker<'_>),
    id: RecipeNodeId,
    (of, pull, angle): (
        pncad::document::VarId,
        &pncad::document::pose::RoleRead<pncad::document::VarId>,
        Option<pncad::document::VarId>,
    ),
    verdicts: Vec<MouldVerdict>,
    family: bool,
) -> Option<Moulded> {
    let (member, worst) = (verdicts.iter().enumerate()).min_by(|(_, a), (_, b)| {
        let off = |v: &MouldVerdict| v.number().unwrap_or(0.0);
        a.judged().cmp(&b.judged()).then(off(b).total_cmp(&off(a)))
    })?;
    let worst = worst.clone();
    let members = family.then(|| Members {
        count: (verdicts.iter())
            .filter(|verdict| verdict.judged() == worst.judged())
            .count(),
        of: verdicts.len(),
    });
    let body = moulded_body(doc, id)?;
    let (mut faces, mut told) = (Vec::new(), Vec::new());
    for face in worst.faces() {
        let mut face = face.clone();
        if let pncad::document::SiteName::Named(name) = &mut face.cited {
            let at = (&body, family.then_some(member));
            *name = face_in_table(doc, evaluation, id, at, name);
            faces.push(name.clone());
        }
        told.push(said_in(doc, &pncad::document::Said(&face, by).sentence()));
    }
    let why = (worst.judged() == Judged::Undecided).then(|| match &worst {
        MouldVerdict::Releases(verdict) => pncad::document::Said(verdict, by).sentence(),
        MouldVerdict::Draft(verdict) => pncad::document::Said(verdict, by).sentence(),
    });
    Some(Moulded {
        of: seat_said(doc, by, of),
        angle: angle.map(|var| bound_said(doc, var, pncad::document::Dimension::Angle)),
        pull: pull_said(doc, by, pull),
        verdict: worst,
        faces,
        told: told.join(" and "),
        why,
        members,
        owed: false,
    })
}

/// **One bound of a requirement, said**: its length, spelled when the
/// row is drawn, with its variable's name and definition where the
/// author wrote them, or the formula as the document writes it where
/// it has no value to say (a bound over a measured output, where the
/// verdict carries none).
#[derive(Clone, Debug, PartialEq)]
pub enum Bound {
    /// The bound's value, a length.
    Value {
        /// The length.
        value: Computed,
        /// Its variable, as written.
        written: crate::props::Written,
    },
    /// The bound as written.
    Written(String),
}

impl Bound {
    /// The bound `var` as `doc` writes it, where it has no value to say.
    fn written(doc: &Doc<ProfileProgram>, var: pncad::document::VarId) -> Self {
        Self::Written(said_in(
            doc,
            &pncad::document::sentence!(Speaker::of(doc).read(var)),
        ))
    }

    /// The bound in `notation` ([`crate::props::Written::said`]).
    pub fn spelled(&self, notation: Notation) -> String {
        match self {
            Self::Value { value, written } => written.said(value.spelled(notation)),
            Self::Written(written) => written.clone(),
        }
    }
}

/// **What a clearance row's run said**: the certifying scalar's answer,
/// that it is still owed, or that nothing is certifying it.
#[derive(Clone, Debug, PartialEq)]
pub enum Certified {
    /// The landing owes the certifying scalar's answer, which runs at
    /// rest (`crate::session::DocSession::certifying`).
    Certifying,
    /// The next request stopped the certify job before it answered, and
    /// nothing certifies this landing: it is certified again when a
    /// landing answers, which a cancelled request never does.
    Stopped,
    /// The landing is of an evaluation that was stopped, and nothing
    /// certifies it.
    NotRun,
    /// The certify job ran out of its member budget before it answered:
    /// `sentence` says so, with the recourse.
    OutOfBudget {
        /// What the row says under it.
        sentence: pncad::document::Sentence,
    },
    /// The answer, in plain numbers. At `f64` it is the third state,
    /// naming the lane that certifies.
    Answered(pncad::analysis::ClearanceOutcome),
}

/// What a row whose certify job was stopped says under it, its word
/// being [`Judged::Pending`]'s.
pub const CERTIFY_STOPPED: &str = "pending until the next evaluation lands: a newer one was asked \
     for before this requirement was certified. Recourse: Re-evaluate if that evaluation was \
     cancelled";

/// What a row says under it that nothing certifies, because the evaluation
/// it is of was stopped.
pub const CERTIFY_NOT_RUN: &str = "not certified: the evaluation was stopped. Recourse: \
     Re-evaluate";

/// **The pair a clearance answer drew on**, where it has one: the pair
/// that proves an upper bound (`Within`) or violates a lower one
/// (`Violated`). The one reading the row and the witness mark share
/// (`crate::session::DocSession::witness`).
pub fn witness_pair(
    answer: &pncad::analysis::ClearanceOutcome,
) -> Option<&pncad::analysis::PairOfPoints> {
    use pncad::analysis::ClearanceOutcome as O;
    match answer {
        O::Within(evidence) | O::Violated(evidence) => evidence.pair(),
        O::Holds
        | O::Exceeded
        | O::Crosses(_)
        | O::Refused { .. }
        | O::OverMembers { .. }
        | O::Unanswered { .. } => None,
    }
}

impl Cleared {
    /// **The claim as an equation**, its bounds spelled in `notation`:
    /// `clearance(a, b) ≥ 2 mm`, `≤`, `=`, or the band
    /// `1 mm ≤ clearance(a, b) ≤ 3 mm` — the kernel's own spelling
    /// ([`pncad::document::ClearanceBounds::equation`]).
    pub fn equation(&self, notation: Notation) -> String {
        self.bounds
            .equation(&self.a, &self.b, |bound| bound.spelled(notation))
    }

    /// **Where the requirement stands**: broken where a pair is too
    /// close, every pair too far, or the body crosses itself; undecided
    /// where the kernel refused it; pending while its answer is owed.
    pub fn judged(&self) -> Judged {
        use pncad::analysis::ClearanceOutcome as O;
        match &self.answer {
            Certified::Certifying | Certified::Stopped => Judged::Pending,
            Certified::NotRun | Certified::OutOfBudget { .. } => Judged::Undecided,
            Certified::Answered(answer) => match answer {
                O::Holds | O::Within(_) => Judged::Holds,
                O::Violated(_) | O::Crosses(_) | O::Exceeded => Judged::Broken,
                O::Refused { .. } | O::OverMembers { .. } | O::Unanswered { .. } => {
                    Judged::Undecided
                }
            },
        }
    }

    /// **What was found**, in `notation`: the pair that decided it —
    /// "found a pair 1.84 mm apart" — the material the two share, or
    /// that every pair is too far apart. `None` where nothing was.
    pub fn found(&self, notation: Notation) -> Option<String> {
        use pncad::analysis::ClearanceEvidence as E;
        use pncad::analysis::ClearanceOutcome as O;
        let apart = |distance: f64| {
            Computed {
                canonical: distance,
                dimension: pncad::document::Dimension::Length,
            }
            .spelled(notation)
        };
        match &self.answer {
            Certified::Answered(O::Violated(E::Pair(pair)) | O::Within(E::Pair(pair))) => {
                Some(format!("found a pair {} apart", apart(pair.distance)))
            }
            Certified::Answered(O::Violated(E::Buried(_)) | O::Within(E::Buried(_))) => {
                Some("found the two sharing material, 0 apart".to_owned())
            }
            Certified::Answered(O::Exceeded) => {
                // A band has two bounds, and this answer is about one.
                let than = match self.bounds {
                    pncad::document::ClearanceBounds::Within { .. } => "the upper bound",
                    pncad::document::ClearanceBounds::AtLeast(_)
                    | pncad::document::ClearanceBounds::AtMost(_)
                    | pncad::document::ClearanceBounds::Equal(_) => "that",
                };
                Some(format!("found every pair farther apart than {than}"))
            }
            Certified::Answered(O::Crosses(_)) => {
                Some("found the body crossing itself: a face passes through another".to_owned())
            }
            Certified::Certifying
            | Certified::Stopped
            | Certified::NotRun
            | Certified::OutOfBudget { .. }
            | Certified::Answered(
                O::Holds | O::Refused { .. } | O::OverMembers { .. } | O::Unanswered { .. },
            ) => None,
        }
    }

    /// **The sentence the status says**: a refusal said with its
    /// recourse, why the assertion did not evaluate, or that nothing is
    /// certifying it.
    pub fn sentence(&self) -> Option<pncad::document::Sentence> {
        use pncad::analysis::ClearanceOutcome as O;
        match &self.answer {
            Certified::Answered(
                O::Refused { sentence, .. }
                | O::OverMembers { sentence }
                | O::Unanswered { sentence },
            ) => Some(sentence.clone()),
            Certified::Stopped => Some(CERTIFY_STOPPED.into()),
            Certified::NotRun => Some(CERTIFY_NOT_RUN.into()),
            Certified::OutOfBudget { sentence } => Some(sentence.clone()),
            Certified::Certifying
            | Certified::Answered(
                O::Holds | O::Within(_) | O::Violated(_) | O::Crosses(_) | O::Exceeded,
            ) => None,
        }
    }

    /// **The faces the answer names**, each with the body it is of: the
    /// pair that decided it, the face whose corner is in the other's
    /// material, or the two that cross. Empty where it names none.
    pub fn faces(&self) -> Vec<((RecipeNodeId, u32), pncad::topo::FaceKey)> {
        use pncad::analysis::ClearanceEvidence as E;
        use pncad::analysis::ClearanceOutcome as O;
        match &self.answer {
            Certified::Answered(O::Violated(E::Pair(pair)) | O::Within(E::Pair(pair))) => {
                vec![(pair.bodies[0], pair.face_a), (pair.bodies[1], pair.face_b)]
            }
            Certified::Answered(O::Violated(E::Buried(at)) | O::Within(E::Buried(at))) => {
                let [first, second] = at.bodies;
                let of = match at.seat {
                    pncad::analysis::Which::First => first,
                    pncad::analysis::Which::Second => second,
                };
                vec![(of, at.face)]
            }
            Certified::Answered(O::Crosses(change)) => {
                change.bodies.into_iter().zip(change.faces).collect()
            }
            Certified::Certifying
            | Certified::Stopped
            | Certified::NotRun
            | Certified::OutOfBudget { .. }
            | Certified::Answered(
                O::Holds
                | O::Exceeded
                | O::Refused { .. }
                | O::OverMembers { .. }
                | O::Unanswered { .. },
            ) => Vec::new(),
        }
    }

    /// **The witness pair the answer drew on**, where it has one
    /// ([`witness_pair`]).
    pub fn pair(&self) -> Option<&pncad::analysis::PairOfPoints> {
        match &self.answer {
            Certified::Answered(answer) => witness_pair(answer),
            Certified::Certifying
            | Certified::Stopped
            | Certified::NotRun
            | Certified::OutOfBudget { .. } => None,
        }
    }
}

/// The bound `var` holds, a `dimension`, as the document writes it.
fn bound_said(
    doc: &Doc<ProfileProgram>,
    var: pncad::document::VarId,
    dimension: pncad::document::Dimension,
) -> Bound {
    match crate::props::variable_value(doc, var) {
        Some(crate::props::SlotValue::Continuous(canonical)) => Bound::Value {
            value: Computed {
                canonical,
                dimension,
            },
            written: crate::props::Written::of(doc, var),
        },
        Some(crate::props::SlotValue::Count(_)) | None => Bound::written(doc, var),
    }
}

/// **What a claim's seat reads, said**: a selection its faces; a body its
/// read — a copy's as the body it places ([`crate::world::copy_source`]),
/// the part the author picked, and a pattern's member by its indices.
fn seat_said(doc: &Doc<ProfileProgram>, by: Speaker<'_>, var: pncad::document::VarId) -> String {
    match doc.selection(var) {
        Some(selection) if !selection.names.is_empty() => said_in(
            doc,
            &entities_said(&selection.names, None, by.through(selection.body.read)),
        ),
        // A member read in place has no name of its own.
        _ if doc.var_name(var).is_none() && doc.source(var).is_some() => {
            let read = doc.through_sources(var);
            let at: Vec<String> = (read.at.iter())
                .map(|&at| {
                    said_in(
                        doc,
                        &pncad::document::sentence!(by.formula(&doc.written(
                            &editor_core::Expr::var(at, pncad::document::Dimension::Count)
                        ),)),
                    )
                })
                .collect();
            let of = said_in(doc, &pncad::document::sentence!(by.read(read.read)));
            if at.is_empty() {
                of
            } else {
                format!("{of}[{}]", at.join(", "))
            }
        }
        _ => said_in(
            doc,
            &pncad::document::sentence!(
                by.read(
                    doc.defined_by(var)
                        .and_then(|(node, _)| crate::world::copy_source(doc, node, 0))
                        .filter(|source| !source.member)
                        .map_or(var, |source| source.body_var),
                )
            ),
        ),
    }
}

/// **A clearance claim's row**, its answer the run's own: `answer`,
/// its seats said by `by`, the speaker for the run's names.
fn cleared(
    doc: &Doc<ProfileProgram>,
    by: Speaker<'_>,
    [a, b]: [pncad::document::VarId; 2],
    bounds: &pncad::document::ClearanceBounds<pncad::document::VarId>,
    answer: pncad::analysis::ClearanceOutcome,
) -> Cleared {
    let bound = |var| bound_said(doc, var, pncad::document::Dimension::Length);
    let seat = |var| seat_said(doc, by, var);
    Cleared {
        a: seat(a),
        b: seat(b),
        bounds: match bounds.try_map(|&var| Ok::<_, core::convert::Infallible>(bound(var))) {
            Ok(bounds) => bounds,
            Err(never) => match never {},
        },
        answer: Certified::Answered(answer),
    }
}

/// **How the chrome names one node**: the node as the document speaks
/// it ([`SpokenNode`]), and what the node itself says about which one
/// of its kind it is (an instance's part file, [`part_file`]).
///
/// The one spelling a graph box, a picker entry and a properties heading
/// share ([`named`]): the spoken node is what every refusal calls a
/// node by, and the part file is the half that tells two instances
/// apart.
pub fn node_label(doc: &Doc<ProfileProgram>, id: RecipeNodeId, files: &PartFiles) -> String {
    let which = doc.node(id).and_then(|node| part_file(node, files));
    named(name_of(doc, id), which.as_deref())
}

/// **A spoken variable as the viewer names it**: its name, or, with
/// none, [`UNNAMED_VARIABLE`] — never its id, which its hover gives
/// ([`var_hover`]) as a node's tag is (G4). Where the document is at
/// hand, an unnamed variable reads as its reader
/// ([`crate::props::variable_label`], VR2).
pub fn spelled_var(var: &pncad::document::SpokenVar) -> String {
    match var.name() {
        Some(name) => name.to_string(),
        None => UNNAMED_VARIABLE.to_owned(),
    }
}

/// What a variable with no name is called where no reader says it.
pub const UNNAMED_VARIABLE: &str = "an unnamed variable";

/// **What a variable's name says on hover**: its id, which tells two
/// variables apart.
pub fn var_hover(var: &pncad::document::SpokenVar) -> String {
    format!("variable {}", var.id())
}

/// **A spoken node as the viewer names it where no document is at hand**
/// (GUI-DESIGN G4): its label alone, or its kind when it has none; never
/// its tag, which its hover gives ([`node_hover`]). Over a document
/// [`called`] says more.
pub fn spelled(node: &SpokenNode) -> String {
    match node.label() {
        Some(label) => label.as_str().to_owned(),
        None => node.kind().unwrap_or(UNKNOWN_KIND).to_owned(),
    }
}

/// **A spoken node as the viewer names it over the document on screen**
/// (GUI-DESIGN G4): its label, or, where it has none, a placement by
/// what it copies ([`the_copy`]), a `new_space()` by what stands in it
/// ([`crate::spaces::name_of`]), and any other node by its kind.
pub fn called(doc: &Doc<ProfileProgram>, node: &SpokenNode) -> String {
    called_past(doc, node, &mut Vec::new())
}

/// [`called`], for a node reached down the copies `past`: a copy of one
/// of them is said by its kind, so placements copying each other in a
/// ring, which no door admits, are still said.
fn called_past(
    doc: &Doc<ProfileProgram>,
    node: &SpokenNode,
    past: &mut Vec<RecipeNodeId>,
) -> String {
    match doc.copy_index().get(node.id()) {
        Some(copy) if node.label().is_none() && !past.contains(&node.id()) => {
            past.push(node.id());
            the_copy(doc, copy, past)
        }
        _ => match doc.node(node.id()) {
            Some(Node::Space) if node.label().is_none() => {
                let space = doc.outputs(node.id()).first().copied();
                space.map_or_else(|| spelled(node), |space| space_said(doc, space))
            }
            _ => spelled(node),
        },
    }
}

/// A `new_space()` with no label, by its name, or by what stands in it
/// ([`crate::spaces::name_of`]).
fn space_said(doc: &Doc<ProfileProgram>, space: pncad::document::VarId) -> String {
    match doc.var_name(space) {
        Some(name) => name.to_string(),
        None => said_in(doc, &crate::spaces::name_of(doc, space)),
    }
}

/// **A node a value speaks of, with the name its document gave it**
/// ([`called`]): what a fault whose own `Display` says a node holds, so
/// its sentence names the node as every other surface does. Boxed, since
/// faults are returned by value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named(Box<(SpokenNode, String)>);

impl Named {
    /// The node `id`, as `doc` holds it.
    #[must_use]
    pub fn of(doc: &Doc<ProfileProgram>, id: RecipeNodeId) -> Self {
        Self::spoken(doc, doc.spoken(id))
    }

    /// `node`, named over `doc`.
    #[must_use]
    pub fn spoken(doc: &Doc<ProfileProgram>, node: SpokenNode) -> Self {
        let name = called(doc, &node);
        Self(Box::new((node, name)))
    }

    /// The node, as its document spoke it.
    #[must_use]
    pub fn node(&self) -> &SpokenNode {
        &self.0.0
    }

    /// The node named.
    #[must_use]
    pub fn id(&self) -> RecipeNodeId {
        self.0.0.id()
    }

    /// This node named again from `doc`, a later version of the document
    /// it was named from, or as it was where `doc` does not hold it
    /// ([`SpokenNode::respoken`]).
    #[must_use]
    pub fn respoken(self, doc: &Doc<ProfileProgram>) -> Self {
        if doc.node(self.id()).is_none() {
            return self;
        }
        Self::spoken(doc, self.0.0.respoken(doc))
    }
}

/// A node no document at hand holds, for a fixture that builds a fault
/// by hand: named by [`spelled`].
#[cfg(any(test, feature = "test-support"))]
impl From<SpokenNode> for Named {
    fn from(node: SpokenNode) -> Self {
        let name = spelled(&node);
        Self(Box::new((node, name)))
    }
}

impl core::fmt::Display for Named {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0.1)
    }
}

/// The node `id` of `doc` as the viewer names it ([`called`]).
pub fn name_of(doc: &Doc<ProfileProgram>, id: RecipeNodeId) -> String {
    called(doc, &doc.spoken(id))
}

/// **What `id` copies, where it is named by it** ([`called`]): a
/// placement with no label. `None` for any other node.
#[must_use]
pub fn named_as_copy(
    doc: &Doc<ProfileProgram>,
    id: RecipeNodeId,
) -> Option<&pncad::document::CopyOf> {
    doc.copy_index().get(id).filter(|_| doc.label(id).is_none())
}

/// **A placement with no label, by what it copies**: `the copy of
/// Extrude 1`, or `copy 2 of Extrude 1` where others copy it too; and a
/// pattern as the one thing it is, `the pattern of Extrude 1`, counted
/// apart from the single copies. A split's halves are two things, each
/// said as the half it is.
fn the_copy(
    doc: &Doc<ProfileProgram>,
    copy: &pncad::document::CopyOf,
    past: &mut Vec<RecipeNodeId>,
) -> String {
    let copied = copy.copied;
    let of = called_past(doc, &doc.spoken(copied.node), past);
    let half = matches!(doc.node(copied.node), Some(Node::Split { .. }))
        .then_some(copied.port)
        .flatten()
        .and_then(|port| SplitHalf::of_output_body(u32::from(port)));
    let of = match half {
        _ if copied.is_piece() => format!("a piece of {of}"),
        Some(half) => half_of(half, &of),
        None => of,
    };
    let noun = if copy.pattern { "pattern" } else { "copy" };
    if copy.among == 1 {
        format!("the {noun} of {of}")
    } else {
        format!("{noun} {} of {of}", copy.nth)
    }
}

/// `half` of the split named `split`, in the Place tool's own words for
/// the two ([`SplitHalf::name`]).
fn half_of(half: SplitHalf, split: &str) -> String {
    format!("the {} half of {split}", half.name())
}

/// **Several things said as one list**: "a, b and c".
pub fn listed(said: &[String]) -> String {
    match said.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => said.concat(),
    }
}

/// [`listed`], of sentences.
pub fn listed_sentences(mut said: Vec<pncad::document::Sentence>) -> pncad::document::Sentence {
    use pncad::document::Sentence;
    let last = said.pop();
    let rest = !said.is_empty();
    let mut list = Sentence::joined(said, ", ");
    if let Some(last) = last {
        if rest {
            list.append(" and ".into());
        }
        list.append(last);
    }
    list
}

/// **A body of `node` as the viewer names it**, `body` its index: a
/// split's by its half, whichever member's it is, any other as the node
/// ([`called`]).
pub fn spelled_body(doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: u32) -> String {
    let name = name_of(doc, node);
    if matches!(doc.node(node), Some(Node::Split { .. })) {
        half_of(SplitHalf::of_member_body(body).1, &name)
    } else {
        name
    }
}

/// What a node with no kind is called: one the document no longer
/// holds, spoken from nothing.
const UNKNOWN_KIND: &str = "node";

/// **What a node's name says on hover** (G4): its kind and its tag,
/// which tell two nodes of one name apart.
pub fn node_hover(node: &SpokenNode) -> String {
    format!("{} {}", node.kind().unwrap_or(UNKNOWN_KIND), node.id())
}

/// **The one `Display` of a viewer value that says a sentence**: its
/// sentence as `by` says it, written as the viewer writes plain text
/// ([`said`]) — so a node is its label or its kind, never its tag
/// (GUI-DESIGN G4). The kernel's own `display_said` spells the tag;
/// every viewer `Display` over a `Say` value is this line instead, and
/// `plain_text_tests` refuses the kernel's in this crate's source.
///
/// # Errors
///
/// The formatter's.
pub fn display_said<T: pncad::document::Say + ?Sized>(
    value: &T,
    by: pncad::document::Speaker<'_>,
    f: &mut core::fmt::Formatter<'_>,
) -> core::fmt::Result {
    f.write_str(&said(&pncad::document::Said(value, by).sentence()))
}

/// **Text the viewer writes as it is** (G4): a value whose `Display`
/// spells no kernel sentence, so no node's tag. Words are plain; a
/// viewer type is plain when its `Display` says its sentence through
/// [`display_said`] or spells nothing of the kernel's. A kernel
/// [`pncad::document::Sentence`] is not, and neither is a kernel value
/// whose `Display` is the kernel's: a helper that writes what it is
/// handed into plain text takes `impl Plain`, so a sentence passed to
/// one directly does not compile. It is a hint, not a guard:
/// `fmt::Arguments` is `Plain` by fiat, so `format_args!` and
/// `format!` take a sentence in, and so do `.to_string()` and
/// `String::from`. What guards plain text is two doors and a scan. The
/// painted-run check (`app::drive::tags_in_plain_view`) sees the runs a
/// tested frame paints: it fails any driven or headless frame that paints
/// a tag outside a tooltip's layer, and sees nothing no test paints. The
/// source census (`docless-speaker`, in `scripts/gates/viewer-rosters.sh`)
/// sees the source: every production `Speaker::TAG` is marked with why
/// no document says it, so a sentence
/// that names a held node or a named variable speaks by its document
/// whether a test paints it or not. The source scan (`plain_text_tests`)
/// holds the spellings it names.
pub trait Plain: core::fmt::Display {}

impl Plain for str {}
impl Plain for String {}
impl Plain for core::fmt::Arguments<'_> {}
impl<T: Plain + ?Sized> Plain for &T {}

// The kernel's refusals whose `Display` is words and numbers alone: no
// node, variable or space of a document is in them to spell.
impl Plain for pncad::document::DimensionError {}
impl Plain for pncad::document::RecordedProgramError {}
impl Plain for pncad::document::LabelFault {}

/// **A sentence as the viewer writes it as plain text**, where it
/// cannot be drawn ([`crate::widgets::sentence`]): its words, each node
/// it mentions by [`spelled`], each variable by [`spelled_var`], and
/// each thing it can say only by its tag in words ([`by_tag_text`]).
pub fn said(sentence: &pncad::document::Sentence) -> String {
    said_by(sentence, &mention_text)
}

/// **[`said`] over the document on screen**: each node it mentions by
/// [`called`] and each variable as [`mention_in`] says it, which is how
/// a drawn sentence says them.
pub fn said_in(doc: &Doc<ProfileProgram>, sentence: &pncad::document::Sentence) -> String {
    said_by(sentence, &|mention| mention_in(doc, mention))
}

/// [`said_in`] where a document has landed, else [`said`].
pub(crate) fn said_landed(
    landed: Option<&Doc<ProfileProgram>>,
    sentence: &pncad::document::Sentence,
) -> String {
    landed.map_or_else(|| said(sentence), |doc| said_in(doc, sentence))
}

/// `sentence` as plain text, each mention as `mentioned` says it.
fn said_by(
    sentence: &pncad::document::Sentence,
    mentioned: &dyn Fn(&pncad::document::Mention) -> String,
) -> String {
    use pncad::document::Run;
    sentence
        .runs()
        .iter()
        .map(|run| match run {
            Run::Words(words) => words.clone(),
            Run::Mention(mention) => mentioned(mention),
            Run::ByTag(tagged) => by_tag_text(tagged),
            // No reader's notation reaches plain text: a told run is said
            // as the sentence's own `Display` says it.
            Run::Told(told) => told.in_notation(pncad::geom_core::Notation::CANONICAL),
        })
        .collect()
}

/// **A thing the kernel can say only by its tag, in words** (G4): a
/// node the speaking document did not hold is `a <noun> not in this
/// document` — deleted, or another document's — a space with no name
/// and no defining node `an unnamed space`, a variable read with no
/// document to say it [`UNNAMED_VARIABLE`], the read a name's carry came
/// through `a read`, a profile step, loft section or loft strut no document
/// places `a step`, `a loft section` or `a loft strut not in this
/// document`, a variable
/// called by a noun `an unnamed <noun>`, and an id given as an aside
/// nothing at all. Its
/// tag is [`by_tag_hover`]'s.
pub fn by_tag_text(tagged: &pncad::document::ByTag) -> String {
    match tagged {
        pncad::document::ByTag::Absent(noun, _) => {
            format!("{} {noun} not in this document", article(noun))
        }
        pncad::document::ByTag::Space(_) => "an unnamed space".to_owned(),
        pncad::document::ByTag::Read(_) | pncad::document::ByTag::Body(_) => {
            UNNAMED_VARIABLE.to_owned()
        }
        pncad::document::ByTag::Carry(_) => "a read".to_owned(),
        pncad::document::ByTag::Aside(_) => String::new(),
        pncad::document::ByTag::Step(_) => "a step not in this document".to_owned(),
        pncad::document::ByTag::Section(_) => "a loft section not in this document".to_owned(),
        pncad::document::ByTag::Strut(_) => "a loft strut not in this document".to_owned(),
        pncad::document::ByTag::Var(noun, _) => format!("an unnamed {noun}"),
    }
}

/// `a` or `an`, as `noun`'s first letter is said.
fn article(noun: &str) -> &'static str {
    if noun.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// **What a thing said only by its tag says on hover**: which one it
/// is, by its tag (the kernel's spelling of it).
pub fn by_tag_hover(tagged: &pncad::document::ByTag) -> String {
    tagged.to_string()
}

/// **A mention as the viewer writes it**: a node by [`spelled`], a
/// variable by [`spelled_var`] — the one spelling [`said`] and a drawn
/// sentence (`widgets::sentence_drawn`) share.
pub fn mention_text(mention: &pncad::document::Mention) -> String {
    match mention.mentioned() {
        pncad::document::Mentioned::Node(node) => spelled(node),
        pncad::document::Mentioned::Var(var) => spelled_var(var),
    }
}

/// [`mention_text`] over the document on screen: a node by [`called`]
/// where the mention is of that document, and an unnamed variable `doc`
/// holds by its reader ([`crate::props::variable_label`], VR2), as the
/// button that offers it says it.
pub fn mention_in(doc: &Doc<ProfileProgram>, mention: &pncad::document::Mention) -> String {
    match mention.mentioned() {
        pncad::document::Mentioned::Node(node) if mention.document() == Some(doc.id()) => {
            called(doc, node)
        }
        pncad::document::Mentioned::Var(var)
            if var.name().is_none() && doc.var(var.id()).is_some() =>
        {
            crate::props::variable_label(doc, var.id())
        }
        _ => mention_text(mention),
    }
}

/// A node's name and which one of its kind it is, as [`node_label`]
/// draws them: `Instance — bracket.pncad`, or `left —
/// bracket.pncad` when the node is labelled.
pub fn named(name: String, which: Option<&str>) -> String {
    match which {
        Some(which) => format!("{name} — {which}"),
        None => name,
    }
}

/// **A node's headline**, in its two voices: `lead`, what the node
/// reads as, and `muted` beside it, quieter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Headline {
    /// What the row reads as.
    pub lead: String,
    /// What it says beside that, in a muted voice — `None` when the
    /// lead already says everything.
    pub muted: Option<String>,
}

/// **What a node's headline says** (DESIGN.md Band 1,
/// "Node labels"): the node as the viewer names it ([`called`]),
/// `base plate` or `Extrude`, with which
/// one of its kind it is (an instance's part file) muted beside it, as
/// [`named`] joins them (`— bracket.pncad`).
#[must_use]
pub fn headline(name: String, which: Option<&str>) -> Headline {
    Headline {
        lead: name,
        muted: which.map(|which| format!("— {which}")),
    }
}

/// **A drawn body**: the node whose value holds it, and which of that
/// value's bodies — the scope a pick is on, a blend's edges belong to
/// and the pick index walks. One pair, said one way wherever the chrome
/// says it: the node as every sentence calls a node (its spoken node),
/// and, past the node's first body, which body: `Place 3218`,
/// `body 1 of Split 77c1`. A node's first body is the one its graph box
/// stands for, so it is said as the node.
///
/// **Which part an instance is stays on the node's own label**
/// ([`node_label`]: a graph box, a picker entry), not in this sentence.
/// The values that say a drawn body are said by a [`Speaker`] alone,
/// with no part files at hand (a pick index's refusal, a blend's), and
/// a spoken node already tells two instances apart by its tag, so the
/// sentence that every site can say is the spoken node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawnBody {
    node: RecipeNodeId,
    body: u32,
}

impl DrawnBody {
    /// Body `body` of `node`'s value.
    pub const fn new(node: RecipeNodeId, body: u32) -> Self {
        Self { node, body }
    }

    /// The node whose value holds the body.
    pub const fn node(self) -> RecipeNodeId {
        self.node
    }

    /// The body's index in that value, from zero.
    pub const fn body(self) -> u32 {
        self.body
    }

    /// **The drawn body a selection is a pick on**, when it is one.
    ///
    /// A face pick and an edge pick both carry `(node, body)` — they
    /// name something DRAWN, which is the only kind of selection that
    /// can say which body. `Selection::Node` is a feature picked as a
    /// node and names no body at all; answering `body: 0` for it would
    /// be a guess, and precisely on the multi-body nodes where the
    /// narrowing matters it would be the wrong one. So it answers
    /// `None`; an affordance that needs a body asks the pick index
    /// whether the node draws only one, or says what it wants.
    pub fn of_selection(selection: &Selection) -> Option<Self> {
        match selection {
            Selection::Body(body) => Some(*body),
            Selection::Edge(EdgeSelection { node, body, .. })
            | Selection::Face(FaceSelection { node, body, .. })
            | Selection::Vertex(crate::session::VertexSelection { node, body, .. }) => {
                Some(Self::new(*node, *body))
            }
            Selection::None | Selection::Node(_) | Selection::Variable(_) => None,
        }
    }
}

/// **Destructured rather than field-read**, so a field added to
/// [`DrawnBody`] is E0027 here: the pair is the scope a blend's
/// accumulator opens on and the scope a refusal names, and a body that
/// grew a third component while the sentence still named two would
/// name the wrong scope.
impl Say for DrawnBody {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        let Self { node, body } = *self;
        if body != 0 {
            write!(f, "body {body} of ")?;
        }
        say!(f, by.node(node))
    }
}

/// The sentence where no document is at hand: the node by its tag.
impl core::fmt::Display for DrawnBody {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

/// **The feature an entity is**: the node of `doc` its name's words say
/// made it, read at the drawn node `on`
/// ([`pncad::select::LeafRole::feature`]). An entity of a part is the
/// instance's that brought it in, whatever this document holds at the
/// ids the part spelled it with, and an entity nothing places is `None`.
/// The one rule for it — what the graph
/// highlights for a
/// pick ([`FaceSelection::feature`]), what the viewport focuses
/// (`crate::marks::focus`) and what the property header's Delete deletes
/// — so each is the node the pick's sentence names, a name the
/// attribution walk cannot classify included (said as its own node's).
pub fn feature_of(
    name: &StableName,
    on: RecipeNodeId,
    doc: &Doc<ProfileProgram>,
) -> Option<RecipeNodeId> {
    leaf_role(name).feature(Speaker::of(doc).at(on))
}

/// **The entities of a selection, said**: each as a pick of it on `on`
/// is said ([`PickedName`]) where the body it reads is known, else by its
/// name alone, read where `by` is; several joined with `and`.
pub fn entities_said(
    names: &[StableName],
    on: Option<DrawnBody>,
    by: SiteSpeaker<'_>,
) -> pncad::document::Sentence {
    pncad::document::Sentence::joined(
        names.iter().map(|name| match on {
            Some(on) => pncad::document::Said(&PickedName::new(name, on), *by).sentence(),
            None => pncad::document::sentence!(by.name(name)),
        }),
        " and ",
    )
}

/// **A picked entity in a sentence**: its name in the leaf role's words
/// ([`pncad::document::SiteSpeaker::name`]), which say the feature that minted it and each
/// node a join carried it in at, then the drawn body it was picked on
/// ([`DrawnBody`]) where the words have not already said that node
/// ([`pncad::select::LeafRole::nodes`]), or it is not the node's first
/// body: `the end cap of Extrude`, `the end cap of Extrude, on Place`,
/// `…, on body 1 of Split` — each node by its label or kind, its tag on
/// hover (G4).
///
/// The one spelling of a face or edge pick wherever the chrome says
/// one: a held pick's row, a tool's panel line and its drop notice, a
/// blend's refused edge, the property header, the Checks window's cells
/// and the id cross-check. Said by a speaker holding the landed
/// evaluation ([`crate::frame::landed_speaker`]), so each name reads
/// apart from the others in its table and a name the evaluation does
/// not hold is said in full.
#[derive(Clone, Copy, Debug)]
pub struct PickedName<'a> {
    name: &'a StableName,
    on: DrawnBody,
}

impl<'a> PickedName<'a> {
    /// `name`, picked on the drawn body `on`.
    pub const fn new(name: &'a StableName, on: DrawnBody) -> Self {
        Self { name, on }
    }

    /// A face pick, on the body its ray met.
    pub fn face(face: &'a FaceSelection) -> Self {
        let FaceSelection { name, node, body } = face;
        Self::new(name, DrawnBody::new(*node, *body))
    }

    /// An edge pick, on the body its ray met.
    pub fn edge(edge: &'a EdgeSelection) -> Self {
        let EdgeSelection { name, node, body } = edge;
        Self::new(name, DrawnBody::new(*node, *body))
    }

    /// A vertex pick, on the body its ray met.
    pub fn vertex(vertex: &'a crate::session::VertexSelection) -> Self {
        let crate::session::VertexSelection { name, node, body } = vertex;
        Self::new(name, DrawnBody::new(*node, *body))
    }

    /// The feature this pick is of, as `by` says it ([`feature_of`]).
    pub fn feature(&self, by: Speaker<'_>) -> Option<RecipeNodeId> {
        leaf_role(self.name).feature(by.at(self.on.node()))
    }
}

impl Say for PickedName<'_> {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        let Self { name, on } = *self;
        let read = by.at(on.node());
        say!(f, read.name(name))?;
        if on.body != 0 || !leaf_role(name).nodes(read).contains(&on.node) {
            say!(f, ", on ", pncad::document::Said(&on, by))?;
        }
        Ok(())
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for PickedName<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

/// **A viewport pick of one drawn entity**: its stable name and the
/// drawn body it was picked on — what a held pick reads of the
/// selection it holds, whichever kind of entity that is.
pub trait PickedEntity: Clone + core::fmt::Debug + PartialEq + Eq {
    /// The entity's stable name.
    fn name(&self) -> &StableName;
    /// The drawn body the pick was made on.
    fn on(&self) -> DrawnBody;
}

impl PickedEntity for FaceSelection {
    fn name(&self) -> &StableName {
        &self.name
    }
    fn on(&self) -> DrawnBody {
        DrawnBody::new(self.node, self.body)
    }
}

impl PickedEntity for EdgeSelection {
    fn name(&self) -> &StableName {
        &self.name
    }
    fn on(&self) -> DrawnBody {
        DrawnBody::new(self.node, self.body)
    }
}

impl PickedEntity for crate::session::VertexSelection {
    fn name(&self) -> &StableName {
        &self.name
    }
    fn on(&self) -> DrawnBody {
        DrawnBody::new(self.node, self.body)
    }
}

/// **A pick a tool or a form holds**: the entity it commits (a face
/// unless said otherwise), the body it is said on — read once, at the
/// pick — and every node and fact its words name as the document held
/// them then ([`held_by`]), spoken again after each operation
/// ([`HeldPick::respoken`]). The one shape for a held pick: the mate
/// tool's two, the mirror's plane, and the profile-on-a-face form's two
/// latches. Its row, its panel line and its drop notice all
/// say it from here ([`Say`]), so a drop says what the line said,
/// whatever the document lost in between.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeldPick<P = FaceSelection> {
    pick: P,
    on: DrawnBody,
    said: HeldNodes,
}

impl<P: PickedEntity> HeldPick<P> {
    /// `pick`, its nodes as `doc` speaks them now, said on the drawn
    /// body the click met — the copy the user clicked, never the body it
    /// places — so two copies of one body read apart wherever a held
    /// pick is said (a mate seats on a copy, and which copy is the
    /// point), and a pick says what was clicked.
    pub fn new(doc: &Doc<ProfileProgram>, pick: P) -> Self {
        let on = pick.on();
        let said = held_by(&PickedName::new(pick.name(), on), doc);
        Self { pick, on, said }
    }

    /// This pick with its nodes spoken again from `doc`, a later version
    /// of the document ([`HeldNodes::respoken`]); the entity and its body
    /// stay as picked.
    #[must_use]
    pub fn respoken(&self, doc: &Doc<ProfileProgram>) -> Self {
        Self {
            said: self.said.respoken(doc),
            ..self.clone()
        }
    }

    /// The entity the pick commits.
    pub fn pick(&self) -> &P {
        &self.pick
    }

    /// The nodes the pick's words name, as kept: what a refusal about
    /// the pick says a node by once the document no longer holds it.
    pub fn said(&self) -> &HeldNodes {
        &self.said
    }
}

impl HeldPick {
    /// The face the pick commits.
    pub fn face(&self) -> &FaceSelection {
        &self.pick
    }
}

/// **A held pick follows a takeover by its entity**: the entity on
/// the name the takeover moved it to, and the pick's words spoken again
/// from `doc` where it moved; itself where the takeover moved nothing it
/// names.
impl<P: PickedEntity + crate::session::select::Follows> crate::session::select::Follows
    for HeldPick<P>
{
    fn node(&self) -> RecipeNodeId {
        self.pick.node()
    }

    fn follow(&mut self, moved: &pncad::document::Moved, doc: &Doc<ProfileProgram>) {
        let mut pick = self.pick.clone();
        pick.follow(moved, doc);
        if pick != self.pick {
            *self = Self::new(doc, pick);
        }
    }
}

/// The pick as the chrome says one ([`PickedName`]), on the body kept at
/// the pick; a node `by` does not hold, as the pick kept it.
impl<P: PickedEntity> Say for HeldPick<P> {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        PickedName::new(self.pick.name(), self.on).say(f, by.or_held(&self.said))
    }
}

/// The sentence where no document is at hand: each node as kept.
impl<P: PickedEntity> core::fmt::Display for HeldPick<P> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::nodes::display_said(self, Speaker::held(&self.said), f)
    }
}

/// **The label a create form proposes** for a new node of kind `noun`
/// ([`node_kind_noun`]'s word): `Kind N`, where N counts the live nodes
/// of that kind at this moment, plus one — three extrudes, labelled or
/// not, propose `Extrude 4` — stepping past any N whose `Kind N` a node
/// of the document already carries ([`counted_label`]). Only a
/// proposal: the kernel mints no label, and this is stored only if the
/// person commits it. `None` for a `noun` no label can hold (one with a
/// control character).
#[must_use]
pub fn proposed_label(doc: &Doc<ProfileProgram>, noun: &str) -> Option<Label> {
    let of_kind = doc
        .ids()
        .into_iter()
        .filter(|&id| {
            doc.node(id)
                .is_some_and(|node| node_kind_noun(node) == noun)
        })
        .count();
    counted_label(doc, noun, of_kind)
}

/// **The label an instance of the part `part` is given at its pick**:
/// `stem N`, `stem` the part's file name without its extension, counted
/// as [`proposed_label`] counts a kind, the part being the instances'
/// kind — `pin 1`, `pin 2` ([`counted_label`]). `None` for a stem no
/// label can hold.
#[must_use]
pub fn proposed_instance_label(
    doc: &Doc<ProfileProgram>,
    part: pncad::document::DocumentId,
    stem: &str,
) -> Option<Label> {
    let of_part = doc
        .ids()
        .into_iter()
        .filter(|&id| {
            matches!(
                doc.node(id),
                Some(Node::InstantiatePart { doc_ref, .. }) if doc_ref.id == part
            )
        })
        .count();
    counted_label(doc, stem, of_part)
}

/// **The one count-and-step of a proposed label**: `stem N` for the
/// first N from `counted + 1` whose text no node of `doc` carries. A
/// stem is a person's word (a part's file name, or a kind word), so it
/// can meet a label of any kind: every label the document holds is
/// stepped past, not only its own kind's.
fn counted_label(doc: &Doc<ProfileProgram>, stem: &str, counted: usize) -> Option<Label> {
    let taken: std::collections::BTreeSet<&str> = doc
        .ids()
        .into_iter()
        .filter_map(|id| doc.label(id))
        .map(Label::as_str)
        .collect();
    let text = (counted + 1..)
        .map(|n| format!("{stem} {n}"))
        .find(|text| !taken.contains(text.as_str()))?;
    Label::new(text).ok()
}

/// Every node's row for a document under an evaluation.
///
/// `evaluation` is optional because a session shows its rows before its
/// first result lands: every row is then [`RowStatus::Unevaluated`],
/// which is the honest reading rather than an optimistic `ok`.
///
/// `files` names the parts the document instantiates: an instance row
/// and a part's carried lines name their document by file name.
pub fn rows(
    doc: &Doc<ProfileProgram>,
    evaluation: Option<&Evaluation<f64>>,
    files: &PartFiles,
) -> Vec<NodeRow> {
    let index = doc.read_index();
    row_nodes(doc, evaluation)
        .map(|(id, node)| row(doc, index, id, node, evaluation, files))
        .collect()
}

/// **The row of the node `node` at `id`**, as [`rows`] draws it, with
/// `index` the document's [`Doc::read_index`].
pub(crate) fn row(
    doc: &Doc<ProfileProgram>,
    index: &ReadIndex,
    id: RecipeNodeId,
    node: &Node<ProfileProgram>,
    evaluation: Option<&Evaluation<f64>>,
    files: &PartFiles,
) -> NodeRow {
    let status = status_of(doc, id, evaluation, files);
    let (repair_at, readout) = match status {
        // failure-read: admitted — the reading itself: builds the row's status from the run and
        // asks which node a failure is
        RowStatus::Failed { .. } => (
            evaluation.and_then(|ev| repair_of(id, ev).map(|at| Named::of(doc, at))),
            None,
        ),
        RowStatus::Ok => (
            None,
            evaluation.and_then(|ev| readout_of(doc, id, node, ev)),
        ),
        RowStatus::Poisoned { .. }
        | RowStatus::Unfinished { .. }
        | RowStatus::Underway { .. }
        | RowStatus::Unevaluated
        | RowStatus::NoResult => (None, None),
    };
    NodeRow {
        id,
        spoken: doc.spoken(id),
        name: name_of(doc, id),
        which: part_file(node, files),
        placements: index.placements_of(id).to_vec(),
        status,
        repair_at,
        readout,
        offers: Vec::new(),
        standing: None,
    }
}

/// **What `id`'s value says in `evaluation`** — asked only of a row
/// [`rows`] has read `Ok`, so this decides which payload, never
/// whether there is one. `None` for a payload whose `Ok` is the whole
/// of it: a body, a profile, a family's members (its count is
/// authored, and the words of any refusal state it), a
/// placement's copy, the world.
fn readout_of(
    doc: &Doc<ProfileProgram>,
    id: RecipeNodeId,
    node: &Node<ProfileProgram>,
    evaluation: &Evaluation<f64>,
) -> Option<Readout> {
    let stand = evaluation.stand(id).ok()?;
    if let Node::Assertion(claim) = node {
        return requirement_readout(doc, evaluation, id, claim, stand);
    }
    let value = match stand {
        Stand::Value(value) => value,
        // A node evaluated once per member is one row: a family of bodies
        // all empty says so, and any other's row is its `Ok` alone.
        Stand::Family(family) => {
            let members = &family.members.members;
            let empty = !members.is_empty()
                && members.iter().all(|(_, value)| {
                    matches!(value.payload, ValuePayload::Boolean(BooleanValue::Empty))
                });
            return empty.then(|| Readout::Empty(emptiness(doc, id, node, evaluation)));
        }
    };
    match &value.payload {
        ValuePayload::Measure { value, dim, off } => {
            let said = |canonical| Computed {
                canonical,
                dimension: *dim,
            };
            Some(match off {
                Some(off) if *off > 0.0 => Readout::Passes {
                    value: said(*value),
                    off: said(*off),
                },
                _ => Readout::Value(said(*value)),
            })
        }
        ValuePayload::Boolean(BooleanValue::Empty) => {
            Some(Readout::Empty(emptiness(doc, id, node, evaluation)))
        }
        ValuePayload::Split { above, below } => split_emptiness(above, below).map(Readout::Empty),
        ValuePayload::Body(_)
        | ValuePayload::Boolean(BooleanValue::Body { .. })
        | ValuePayload::Profile(_)
        | ValuePayload::Path(_)
        | ValuePayload::Datum(_) => None,
        ValuePayload::Assertion(_) => {
            unreachable!("only an assertion evaluates to a verdict, and it was read above")
        }
    }
}

/// **What the requirement `id` stands at**, for each claim over each
/// shape its result takes: one verdict, or one per member of the pattern
/// it reads. `None` only where a pattern has no member to ask it of.
fn requirement_readout(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    id: RecipeNodeId,
    claim: &editor_core::Claim<pncad::document::VarId>,
    stand: Stand<'_, f64>,
) -> Option<Readout> {
    use editor_core::Claim;
    let verdict = |value: &'_ pncad::document::NodeValue<f64>| match &value.payload {
        ValuePayload::Assertion(verdict) => verdict.clone(),
        other => unreachable!("an assertion evaluated to {}", other.kind_name()),
    };
    let by = Speaker::of(doc).within(evaluation);
    match (claim, stand) {
        (Claim::Clearance { a, b, bounds }, stand) => {
            let answer = match stand {
                Stand::Value(value) => match verdict(value) {
                    AssertionVerdict::Clearance(report) => {
                        pncad::analysis::ClearanceOutcome::of(report.verdict(), by)
                    }
                    AssertionVerdict::Holds { .. }
                    | AssertionVerdict::Violated { .. }
                    | AssertionVerdict::Unevaluated { .. }
                    | AssertionVerdict::Releases(_)
                    | AssertionVerdict::LeastDraft(_) => {
                        unreachable!("a clearance is answered by its report")
                    }
                },
                // A clearance over a pattern's members is certified at
                // none of them, in the certifying door's words.
                Stand::Family(_) => pncad::analysis::ClearanceOutcome::over_members(doc, id),
            };
            Some(Readout::Clearance(cleared(
                doc,
                by,
                [*a, *b],
                bounds,
                answer,
            )))
        }
        (Claim::Releases { .. } | Claim::LeastDraft { .. }, stand) => {
            let of = match claim {
                Claim::LeastDraft { faces, pull, angle } => (*faces, pull, Some(*angle)),
                Claim::Releases { body, pull } => (*body, pull, None),
                Claim::Value { .. } | Claim::Clearance { .. } => {
                    unreachable!("the arm is a claim about a mould")
                }
            };
            let told = |value: &_| {
                MouldVerdict::of(verdict(value))
                    .unwrap_or_else(|| unreachable!("a claim is answered in its own verdict"))
            };
            let (verdicts, family) = match stand {
                Stand::Value(value) => (vec![told(value)], false),
                Stand::Family(family) => (
                    (family.members.members.iter())
                        .map(|(_, value)| told(value))
                        .collect(),
                    true,
                ),
            };
            moulded((doc, evaluation, by), id, of, verdicts, family).map(Readout::Mould)
        }
        (
            Claim::Value {
                value: asked,
                relation,
                bound,
            },
            stand,
        ) => {
            let asked = (*asked, *relation, *bound);
            match stand {
                Stand::Value(value) => Some(Readout::Asserted(asserted(
                    doc,
                    asked,
                    &verdict(value),
                    None,
                ))),
                Stand::Family(family) => {
                    let verdicts: Vec<AssertionVerdict<f64>> = family
                        .members
                        .members
                        .iter()
                        .map(|(_, value)| verdict(value))
                        .collect();
                    let worst = verdicts.iter().min_by(|a, b| {
                        judged_of(a)
                            .cmp(&judged_of(b))
                            .then(off_by(b).total_cmp(&off_by(a)))
                    })?;
                    let members = Members {
                        count: verdicts
                            .iter()
                            .filter(|verdict| judged_of(verdict) == judged_of(worst))
                            .count(),
                        of: verdicts.len(),
                    };
                    Some(Readout::Asserted(asserted(
                        doc,
                        asked,
                        worst,
                        Some(members),
                    )))
                }
            }
        }
    }
}

/// Where a value's verdict stands.
fn judged_of<T>(verdict: &AssertionVerdict<T>) -> Judged {
    match verdict.holds() {
        Some(false) => Judged::Broken,
        Some(true) => Judged::Holds,
        None => Judged::Undecided,
    }
}

/// How far a verdict's number is from its bound, zero where it has none.
fn off_by(verdict: &AssertionVerdict<f64>) -> f64 {
    match verdict {
        AssertionVerdict::Holds { measured, bound }
        | AssertionVerdict::Violated { measured, bound } => (measured - bound).abs(),
        AssertionVerdict::Unevaluated { .. }
        | AssertionVerdict::Clearance(_)
        | AssertionVerdict::Releases(_)
        | AssertionVerdict::LeastDraft(_) => 0.0,
    }
}

/// **Why `id`'s empty value is empty** ([`EmptyWhy`]), from what each
/// body it takes holds: the one place that decides it.
fn emptiness(
    doc: &Doc<ProfileProgram>,
    id: RecipeNodeId,
    node: &Node<ProfileProgram>,
    evaluation: &Evaluation<f64>,
) -> Emptiness {
    // Per operand, whether each body it takes is empty.
    let taken: Vec<(RecipeNodeId, Vec<(u32, bool)>)> = crate::world::takes(doc, id)
        .into_iter()
        .map(|(read, covers)| {
            let bodies = (0u32..)
                .zip(empty_bodies(evaluation, read))
                .filter(|&(body, _)| covers.covers(body))
                .collect();
            (read, bodies)
        })
        .collect();
    let empty =
        |bodies: &[(u32, bool)]| !bodies.is_empty() && bodies.iter().all(|&(_, empty)| empty);
    let every = !taken.is_empty() && taken.iter().all(|(_, bodies)| empty(bodies));
    Emptiness::Because(match node {
        Node::Intersect { .. } => {
            if taken
                .iter()
                .any(|(_, bodies)| bodies.iter().any(|&(_, empty)| empty))
            {
                EmptyWhy::OperandEmpty
            } else {
                EmptyWhy::NothingShared
            }
        }
        Node::Union { .. } => EmptyWhy::NothingJoined,
        // The body kept is the first it takes.
        Node::Subtract { .. } if taken.first().is_some_and(|(_, bodies)| empty(bodies)) => {
            EmptyWhy::NothingKept
        }
        Node::Subtract { .. } => {
            let tools: std::collections::BTreeSet<(RecipeNodeId, u32)> = taken
                .iter()
                .skip(1)
                .flat_map(|(read, bodies)| bodies.iter().map(move |&(body, _)| (*read, body)))
                .collect();
            EmptyWhy::AllRemoved {
                several: tools.len() > 1,
            }
        }
        _ if every => EmptyWhy::MadeOfNothing,
        _ => return Emptiness::Whole,
    })
}

/// **Whether each body of `node`'s value is empty**, by the index the
/// value holds it at ([`crate::world::Covers`]); none for a node with no
/// value.
fn empty_bodies(evaluation: &Evaluation<f64>, node: RecipeNodeId) -> Vec<bool> {
    match evaluation.stand(node) {
        Ok(Stand::Value(value)) => empty_payload(&value.payload),
        Ok(Stand::Family(family)) => family
            .members
            .members
            .iter()
            .flat_map(|(_, value)| empty_payload(&value.payload))
            .collect(),
        // Asks only which bodies a value has; a node with none is said
        // on its own row.
        Err(_) => Vec::new(),
    }
}

/// Whether each body `payload` holds is empty, a split's two halves in
/// their order.
fn empty_payload(payload: &ValuePayload<f64>) -> Vec<bool> {
    match payload {
        ValuePayload::Split { above, below } => [above, below]
            .map(|side| matches!(side, SplitSide::Empty))
            .to_vec(),
        payload => vec![matches!(
            payload,
            ValuePayload::Boolean(BooleanValue::Empty)
        )],
    }
}

/// **Which part of a split's value holds no material**, if any: the
/// row's readout ([`Emptiness`]).
fn split_emptiness(above: &SplitSide<f64>, below: &SplitSide<f64>) -> Option<Emptiness> {
    match (above, below) {
        (SplitSide::Empty, SplitSide::Empty) => Some(Emptiness::Whole),
        (SplitSide::Empty, SplitSide::Body(_)) => Some(Emptiness::Half(SplitHalf::Above)),
        (SplitSide::Body(_), SplitSide::Empty) => Some(Emptiness::Half(SplitHalf::Below)),
        (SplitSide::Body(_), SplitSide::Body(_)) => None,
    }
}

/// **What the requirement `id` is asked of**: a clearance's two seats, the
/// body or the faces of a claim about a mould, or what the measures under a
/// bounded value read. Empty for a node that is no requirement.
pub(crate) fn asked_of(doc: &Doc<ProfileProgram>, id: RecipeNodeId) -> Vec<pncad::document::VarId> {
    match doc.node(id) {
        Some(Node::Assertion(editor_core::Claim::Clearance { a, b, .. })) => vec![*a, *b],
        Some(Node::Assertion(editor_core::Claim::Releases { body: of, .. }))
        | Some(Node::Assertion(editor_core::Claim::LeastDraft { faces: of, .. })) => vec![*of],
        Some(Node::Assertion(editor_core::Claim::Value { value, .. })) => {
            measures_under(doc, *value)
                .into_iter()
                .flat_map(|(_, primitive)| match primitive.reads() {
                    editor_core::MeasureReads::Pair { refs, .. } => {
                        refs.into_iter().copied().collect()
                    }
                    // The axis projected onto is the part's own.
                    editor_core::MeasureReads::Stretch { of, from, .. } => vec![*of, *from],
                    editor_core::MeasureReads::Solids { of }
                    | editor_core::MeasureReads::Diameter { of } => vec![*of],
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// **What `value` is called where a requirement on it is said**: its
/// name, else the measure whose output it is (`distance`), else the
/// formula over measures it is defined by.
fn measured_said(
    doc: &Doc<ProfileProgram>,
    value: pncad::document::VarId,
    measures: &[(
        RecipeNodeId,
        &editor_core::MeasurePrimitive<pncad::document::VarId>,
    )],
) -> String {
    let written = crate::props::Written::of(doc, value);
    if let Some(name) = written.name {
        return name;
    }
    match measures.first() {
        Some((measure, primitive)) if doc.operation_of(value) == Some(*measure) => {
            primitive.verb().to_owned()
        }
        _ => written
            .expression
            .unwrap_or_else(|| crate::props::variable_label(doc, value)),
    }
}

/// **The measures under `value`** ([`Doc::observed_outputs`]), in
/// first-read order, each with what it measures.
fn measures_under(
    doc: &Doc<ProfileProgram>,
    value: pncad::document::VarId,
) -> Vec<(
    RecipeNodeId,
    &editor_core::MeasurePrimitive<pncad::document::VarId>,
)> {
    doc.observed_outputs(value)
        .into_iter()
        .filter_map(|output| {
            let measure = doc.operation_of(output)?;
            match doc.node(measure)? {
                Node::Measure { primitive } => Some((measure, primitive)),
                _ => None,
            }
        })
        .collect()
}

/// **A value assertion's verdict, its numbers carried in its value's
/// dimension.** A value claim's value is a scalar variable, and its
/// kind's dimension is the one both numbers are in.
fn asserted(
    doc: &Doc<ProfileProgram>,
    (value, relation, bound): (
        pncad::document::VarId,
        AssertionRelation,
        pncad::document::VarId,
    ),
    verdict: &AssertionVerdict<f64>,
    members: Option<Members>,
) -> Asserted {
    let map = |verdict: &AssertionVerdict<f64>, dim| {
        verdict.clone().map(|number| Computed {
            canonical: number,
            dimension: dim,
        })
    };
    let dim = match doc.var(value).and_then(|var| var.kind().dimension()) {
        Some(dim) => dim,
        None => {
            unreachable!("an assertion's value is a scalar variable the document holds")
        }
    };
    let verdict = map(verdict, dim);
    // The number the verdict compared with, or, where it kept
    // none, the one the document writes.
    let compared = match &verdict {
        AssertionVerdict::Holds { bound, .. } | AssertionVerdict::Violated { bound, .. } => {
            Some(*bound)
        }
        AssertionVerdict::Unevaluated { .. }
        | AssertionVerdict::Clearance(_)
        | AssertionVerdict::Releases(_)
        | AssertionVerdict::LeastDraft(_) => {
            crate::props::variable_value(doc, bound).map(|value| Computed {
                canonical: value.as_f64(),
                dimension: dim,
            })
        }
    };
    let measures = measures_under(doc, value);
    Asserted {
        verdict,
        relation,
        what: measured_said(doc, value, &measures),
        bound: match compared {
            Some(value) => Bound::Value {
                value,
                written: crate::props::Written::of(doc, bound),
            },
            None => Bound::written(doc, bound),
        },
        measure: measures.first().map(|(measure, _)| doc.spoken(*measure)),
        members,
        owed: false,
    }
}

/// **Which part an instance row is**: the file its reference names, by
/// file name, or what `files` knows instead ([`PartFiles::name`]) —
/// never the id. `None` for every node that is not an instance.
pub fn part_file(node: &Node<ProfileProgram>, files: &PartFiles) -> Option<String> {
    match node {
        Node::InstantiatePart { doc_ref, .. } => Some(files.name(doc_ref.id).to_owned()),
        _ => None,
    }
}

/// **The levels a failure draws under its own**: the kernel's carried
/// chain ([`NodeErrorKind::carried_chain`]), one level per carried
/// refusal — a part inside a part reads one level per document, and
/// the last is the failing node's own refusal.
///
/// Each line is that node's refusal exactly as its own document says it,
/// a node of the document on screen by `by` and a part's node as the pinned part
/// holds it ([`pncad::document::CarriedLevel::line_in`]); the document
/// it is in is its label ([`CarriedLine::document`]).
pub fn carried_lines(by: Speaker<'_>, kind: &NodeErrorKind, files: &PartFiles) -> Vec<CarriedLine> {
    kind.carried_chain()
        .map(|level| CarriedLine {
            document: match level.document {
                CarriedIn::ThisDocument => THIS_DOCUMENT.to_owned(),
                CarriedIn::Part { doc_ref, .. } => files.name(doc_ref.id).to_owned(),
            },
            line: level.line_in(by),
        })
        .collect()
}

/// **The site of `node`'s failure in words** (`NodeErrorKind::site`): one sentence
/// per entry, in citing order. A named entity is said by its name and
/// the read it lies in; one with no name says why it has none and where
/// it lies, so the reader is told of every entry whether or not the
/// viewport can light it.
pub fn site_lines(
    doc: &Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    node: RecipeNodeId,
    kind: &NodeErrorKind,
) -> Vec<Sentence> {
    kind.site()
        .iter()
        .map(|entry| {
            // A name says the node that made it; the operand that node's
            // output is said again only where it is another node's.
            let said_by_its_name = match (&entry.on, &entry.cited) {
                (pncad::document::SiteOn::Operand(at), pncad::document::SiteName::Named(name)) => {
                    doc.operation_of(at.read).is_some_and(|on| name.node == on)
                }
                _ => false,
            };
            // Said within the run's name tables: at the detail that tells
            // it apart from the minter's other names, not its full address.
            pncad::document::Said(
                &SiteLine(entry, said_by_its_name),
                Speaker::of(doc).within(evaluation).at(node).nested(),
            )
            .sentence()
        })
        .collect()
}

/// **One site entry as the failed row says it**: its line
/// ([`site_lines`]), and, for a named entry the picture lights nothing
/// of, why (`crate::marks::Unlit::words`) — which only the frame's
/// picture knows, so the row leaves it `None` and the node's status
/// fills it from the frame's `marks::SiteMark`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteSaid {
    /// The entry, said.
    pub line: Sentence,
    /// Why it lights nothing, where it is named and does not.
    pub unlit: Option<&'static str>,
}

/// One site entry, said ([`site_lines`]), and whether its name already
/// says the operand it is on.
struct SiteLine<'e>(&'e pncad::document::SiteEntry, bool);

impl Say for SiteLine<'_> {
    fn say(&self, f: &mut pncad::document::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        use pncad::document::{NotNamed, SiteName, SiteOn};
        let entry = self.0;
        match &entry.cited {
            SiteName::Named(name) => {
                let by = match entry.on {
                    SiteOn::Operand(at) => by.through(at.read),
                    // A body the failed operation was making.
                    SiteOn::Accumulated { .. } | SiteOn::Built => by.here(),
                };
                say!(f, "at ", by.name(name))?;
            }
            SiteName::NotNamed { key, why } => {
                let why = match why {
                    NotNamed::Minted => "the operation made, which its input does not hold",
                    NotNamed::NullKey => "that is several of the tool's cells, or none",
                    NotNamed::Unwalked => "whose edges or faces could not be read off it",
                    NotNamed::Unnamed => "its input's names do not name",
                    NotNamed::Built => "of a body the operation was building",
                    NotNamed::FoldName => "whose name in the fold does not read back to a member",
                };
                say!(f, format_args!("at a {} {why}", entity_word(*key)))?;
            }
        }
        match entry.on {
            SiteOn::Operand(_) if self.1 => {}
            SiteOn::Operand(at) => say!(f, ", on ", by.read(at.read))?,
            SiteOn::Accumulated { before } => say!(
                f,
                format_args!(", on the members folded before member {before}")
            )?,
            SiteOn::Built => {}
        }
        if let Some(p) = entry.point {
            say!(f, format_args!(", near ({}, {}, {})", p.x, p.y, p.z))?;
        }
        Ok(())
    }
}

/// What to call a cited entity's kind in a sentence.
fn entity_word(key: pncad::topo::EntityId) -> &'static str {
    use pncad::topo::EntityId;
    match key {
        EntityId::Solid(_) => "solid",
        EntityId::Shell(_) => "shell",
        EntityId::Face(_) => "face",
        EntityId::Loop(_) => "loop",
        EntityId::HalfEdge(_) => "half-edge",
        EntityId::Edge(_) => "edge",
        EntityId::Vertex(_) => "vertex",
    }
}

/// **Where a row stands**, before anything is drawn of it: the
/// structural fact, whose words are drawn only where they are shown
/// ([`status_of`]).
enum Standing<'e> {
    /// No evaluation, or one of the document before the node was in it
    /// ([`NodeStanding::NotInDocument`]). Neither is the node's fault,
    /// and either row wears no result ([`RowStatus::Unevaluated`]).
    Unevaluated,
    /// A usable value.
    Ok,
    /// An outline that is only unfinished, and that nothing reads: why
    /// it has no value, or `None` for a profile with no loops, whose
    /// value is the empty region.
    Unfinished(Option<&'e NodeError>),
    /// The row's own failure, and the evaluation that raised it.
    Failed(&'e NodeError, &'e Evaluation<f64>),
    /// Drawn downstream of `through`; `cause_known` is whether the
    /// chain ends at a failure, which is what earns the row its
    /// pointer ([`downstream_wording`]).
    Downstream {
        through: RecipeNodeId,
        cause_known: bool,
    },
}

fn standing(id: RecipeNodeId, evaluation: Option<&Evaluation<f64>>) -> Standing<'_> {
    let Some(ev) = evaluation else {
        return Standing::Unevaluated;
    };
    if ev.unfinished(id) {
        // failure-read: admitted — the reading itself: builds the row's status from the run and
        // asks which node a failure is
        return Standing::Unfinished(ev.node_error(id));
    }
    // standing-read: admitted — the reading itself: the row's status is drawn from the standing
    // this reads, which every row of the tree wears
    match ev.usable(id) {
        // A family evaluated once per member ran, as a value did.
        Ok(_) | Err(NodeStanding::Members { .. }) => Standing::Ok,
        Err(NodeStanding::NotInDocument { .. } | NodeStanding::NotAsked { .. }) => {
            Standing::Unevaluated
        }
        Err(NodeStanding::Failed { node }) => {
            // failure-read: admitted — the reading itself: builds the row's status from the run and
            // asks which node a failure is
            let error = ev
                .node_error(node)
                .unwrap_or_else(|| unreachable!("a failed node answers its own error"));
            downstream_of_mate(id, error).unwrap_or(Standing::Failed(error, ev))
        }
        Err(NodeStanding::Poisoned { through, .. }) => poisoned_through(through, ev),
    }
}

/// One node's status, read out of the result DAG.
fn status_of(
    doc: &Doc<ProfileProgram>,
    id: RecipeNodeId,
    evaluation: Option<&Evaluation<f64>>,
    files: &PartFiles,
) -> RowStatus {
    if doc
        .node(id)
        .is_some_and(pncad::document::Node::is_new_space)
    {
        return RowStatus::NoResult;
    }
    match standing(id, evaluation) {
        Standing::Unevaluated => RowStatus::Unevaluated,
        Standing::Ok => RowStatus::Ok,
        Standing::Unfinished(None) => RowStatus::Unfinished {
            line: Sentence::from(crate::sketch::NO_LOOPS.to_owned()),
        },
        Standing::Unfinished(Some(error)) => RowStatus::Unfinished {
            line: error.failure(doc, Speaker::of(doc)).headline,
        },
        Standing::Downstream {
            through,
            cause_known,
        } => RowStatus::Poisoned {
            through,
            message: cause_known.then(|| downstream_wording(&name_of(doc, through))),
        },
        // failure-read: admitted — the reading itself: builds the row's status from the run and
        // asks which node a failure is
        Standing::Failed(error, evaluation) => RowStatus::Failed {
            failure: Box::new(error.failure(doc, Speaker::of(doc).within(evaluation))),
            carried: carried_lines(Speaker::of(doc).within(evaluation), &error.kind, files),
            site: site_lines(doc, evaluation, error.node, &error.kind)
                .into_iter()
                .map(|line| SiteSaid { line, unlit: None })
                .collect(),
        },
    }
}

/// **Whether `node` has a row**: every node but the world, which is no
/// feature — it is in every document, is never deleted, and only a
/// placement's target reads it. The one spelling of the rows'
/// membership, which [`row_nodes`], `DocSession::node_row` and the
/// recipe graph's boxes ([`crate::graph`]) read.
#[must_use]
pub fn has_row(node: &Node<ProfileProgram>) -> bool {
    !matches!(node, Node::World)
}

/// **The nodes that have a row** ([`has_row`]), in the rows' order:
/// the run's order where there is a run, then the nodes it schedules
/// nowhere (a `new_space()`) in the document's; the document's where
/// there is none.
fn row_nodes<'d>(
    doc: &'d Doc<ProfileProgram>,
    evaluation: Option<&Evaluation<f64>>,
) -> impl Iterator<Item = (RecipeNodeId, &'d Node<ProfileProgram>)> {
    let order: Vec<RecipeNodeId> = match evaluation {
        Some(ev) => {
            let ordered: std::collections::BTreeSet<RecipeNodeId> =
                ev.order.iter().copied().collect();
            let unordered = doc.ids().into_iter().filter(|id| !ordered.contains(id));
            ev.order.iter().copied().chain(unordered).collect()
        }
        None => doc.ids().to_vec(),
    };
    order.into_iter().filter_map(|id| {
        doc.node(id)
            .filter(|node| has_row(node))
            .map(|node| (id, node))
    })
}

/// **The rows drawn `Failed`**, in the rows' order: each node whose
/// own operation refused ([`own_error`], off the same [`standing`] as
/// [`status_of`]), and no row a failure merely reached. What the
/// toolbar's failed-nodes badge names (`frame::failed_badge`).
pub fn failed_rows(doc: &Doc<ProfileProgram>, evaluation: &Evaluation<f64>) -> Vec<RecipeNodeId> {
    row_nodes(doc, Some(evaluation))
        .map(|(id, _)| id)
        // failure-read: admitted — the reading itself: builds the row's status from the run and
        // asks which node a failure is
        .filter(|id| own_error(*id, evaluation).is_some())
        .collect()
}

/// **The row a reader is sent to for `id`'s failure**: `id`
/// itself when its row is `Failed`, the row it points at when it is
/// `Poisoned`, and `None` when it is `Ok` or never ran.
///
/// Read off the same [`standing`] as [`status_of`], so a surface
/// reporting a CONSEQUENCE of a node's failure names the same row the
/// rows badge `Failed` — blame through a poisoning and through a mate refusal included —
/// rather than re-deriving the blame from the evaluation and drawing
/// it differently.
///
/// **Every `Some` is a row drawn `Failed`.** A `Poisoned` row
/// carries its pointer only when its chain ends at a failure
/// ([`poisoned_through`]); the `message: None` arm is the broken
/// invariant reported as absence, and it answers `None` here too, so a
/// caller that says "node N, which failed" cannot be handed an `N`
/// no row badges failed. That arm is not expected to be
/// reachable — the evaluation names a failed ancestor as `through` —
/// and it is refused rather than assumed for the same reason the rows
/// report it as absence.
pub fn cause_row(id: RecipeNodeId, evaluation: &Evaluation<f64>) -> Option<RecipeNodeId> {
    match standing(id, Some(evaluation)) {
        Standing::Failed(..) => Some(id),
        Standing::Downstream {
            through,
            cause_known: true,
        } => Some(through),
        Standing::Downstream {
            cause_known: false, ..
        }
        | Standing::Ok
        | Standing::Unfinished(_)
        | Standing::Unevaluated => None,
    }
}

/// **A count in a sentence**: a word up to ten, digits past it.
pub(crate) fn number_word(count: usize) -> String {
    const WORDS: [&str; 11] = [
        "no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    WORDS
        .get(count)
        .map_or_else(|| count.to_string(), |word| (*word).to_owned())
}

/// **`id`'s own failure, as its row reads it**: `Some` exactly when
/// its row is drawn from its own error, off the same [`standing`] as
/// [`status_of`]. A poisoned node answers `None` — its cause is an
/// ancestor's, and so is the row a reader is sent to.
// failure-read: admitted — the reading itself: builds the row's status from the run and asks which
// node a failure is
pub fn own_error(id: RecipeNodeId, evaluation: &Evaluation<f64>) -> Option<&NodeError> {
    match standing(id, Some(evaluation)) {
        Standing::Failed(error, _) => Some(error),
        Standing::Ok
        | Standing::Unfinished(_)
        | Standing::Unevaluated
        | Standing::Downstream { .. } => None,
    }
}

/// **A kernel standing, re-read as its row draws its node** (the
/// module header's second section).
///
/// The kernel reports a placement a bundle refusal reached as its own
/// `Failed`, and a node poisoned through such a node as poisoned
/// through it; the rows draw both as downstream of the placement the
/// fault blames. Answered off [`cause_row`]: a node whose cause is another
/// row reads `Poisoned` through that row, a node that is its own cause
/// reads `Failed`. A standing [`cause_row`] has no row for — no
/// evaluation entry, not in the document, a chain that ends at no
/// failure — is the kernel's, unchanged.
///
/// **The `Poisoned` this answers is not the kernel's contract.**
/// `NodeStanding::Poisoned`'s `through` is documented as the nearest
/// failed DAG ancestor; here it may be a mate, which is no node's
/// ancestor, and its `Display` then calls the repair "upstream". The
/// kernel question is
/// `work/wire/kernel-standing-names-a-cluster-refused-node-as-its-own-failure`.
pub fn standing_as_drawn(standing: NodeStanding, evaluation: &Evaluation<f64>) -> NodeStanding {
    match standing {
        NodeStanding::Failed { node } | NodeStanding::Poisoned { node, .. } => {
            match cause_row(node, evaluation) {
                Some(cause) if cause == node => NodeStanding::Failed { node },
                Some(through) => NodeStanding::Poisoned { node, through },
                None => standing,
            }
        }
        NodeStanding::NotInDocument { .. }
        | NodeStanding::NotAsked { .. }
        | NodeStanding::Members { .. } => standing,
    }
}

/// **A picked name's [`Resolution`], as drawn** ([`resolution_as_drawn`]):
/// read in the read holding the body the pick met (NAMES N1: resolution
/// names the read; `Doc::read_of_body`). A pick whose node the document
/// no longer holds is stranded with it where the name was minted there
/// (`stranded_at`), and is otherwise not in the document; one whose
/// node defines no such read answers the node's standing.
pub fn pick_resolution(
    doc: &pncad::document::Doc<ProfileProgram>,
    evaluation: &Evaluation<f64>,
    node: RecipeNodeId,
    body: u32,
    name: &pncad::prelude::StableName,
) -> Resolution {
    match pncad::select::stranded_at(doc, node, name) {
        Some(Ok(gone)) => return gone,
        // The node took its reads with it, and a pick keeps no read.
        Some(Err(_)) => {
            return Resolution::Indeterminate(ResolveIndeterminate {
                standing: NodeStanding::NotInDocument { node },
            });
        }
        None => {}
    }
    match doc.read_of_body(node, body) {
        Some(read) => resolution_as_drawn(
            resolve(
                RunCtx {
                    doc,
                    eval: evaluation,
                },
                read,
                name,
            )
            .unwrap_or_else(|refusal| {
                unreachable!("a pick met a body, read in a body output: {refusal}")
            }),
            evaluation,
        ),
        None => Resolution::Indeterminate(ResolveIndeterminate {
            standing: standing_as_drawn(
                evaluation
                    .usable(node)
                    .err()
                    .unwrap_or(NodeStanding::NotInDocument { node }),
                evaluation,
            ),
        }),
    }
}

/// A name's [`Resolution`], its indeterminate standing re-read by
/// [`standing_as_drawn`]; every other verdict is the resolution
/// machinery's, unchanged.
pub fn resolution_as_drawn(resolution: Resolution, evaluation: &Evaluation<f64>) -> Resolution {
    match resolution {
        Resolution::Indeterminate(ResolveIndeterminate { standing }) => {
            Resolution::Indeterminate(ResolveIndeterminate {
                standing: standing_as_drawn(standing, evaluation),
            })
        }
        Resolution::Resolved(_) | Resolution::Failed(_) => resolution,
    }
}

/// An interrogation refusal, its standing re-read by
/// [`standing_as_drawn`]; every other refusal is the door's,
/// unchanged.
pub fn interrogation_as_drawn(
    error: InterrogateError,
    evaluation: &Evaluation<f64>,
) -> InterrogateError {
    match error {
        InterrogateError::Standing(standing) => {
            InterrogateError::Standing(standing_as_drawn(standing, evaluation))
        }
        InterrogateError::NoSuchName
        | InterrogateError::Ambiguous { .. }
        | InterrogateError::WrongKind { .. }
        | InterrogateError::WholeBody
        | InterrogateError::NoBodies { .. }
        | InterrogateError::NoSuchBody { .. }
        | InterrogateError::SeveralOutputs { .. }
        | InterrogateError::Readback(_) => error,
    }
}

/// What a downstream row says: WHERE the failure is, never what it
/// was.
///
/// Named rather than composed inside a render pass, so the wording has
/// one home and can be asserted on. Honest for BOTH of [`RowStatus::Poisoned`]'s producers
/// because both point at a row these same rows badge `Failed`, where
/// the payload's own words are read once instead of once per row the
/// failure reached.
///
/// The row pointed at is named as the document speaks it
/// ([`SpokenNode`]): this sentence is chrome, drawn in the node's status.
pub fn downstream_wording(through: &str) -> String {
    format!("upstream failure at {through} — its status says why")
}

/// **What a link to a node says**: the node as the document speaks it,
/// and nothing about why — the why is drawn elsewhere, so this names
/// only WHERE to go.
pub fn link_wording(at: &Named) -> String {
    format!("see {at}")
}

/// Another node whose own slot refused, when a `Failed` row's error
/// names one.
fn repair_of(id: RecipeNodeId, ev: &Evaluation<f64>) -> Option<RecipeNodeId> {
    // failure-read: admitted — the reading itself: which node a `Failed` row's own error names for
    // repair; an error naming another node is an ancestor's, not this row's
    let own = ev.node_error(id).filter(|e| e.node == id)?;
    repair_named(&own.kind).filter(|at| *at != id)
}

/// **Which node an evaluation error names whose own slot refused**,
/// as against a node the words mention as evidence or as the input
/// the failing node chose. No kind names one: each arm says why.
///
/// Read off the refusal itself ([`NodeErrorKind::raised`]): a member's
/// names what that member's own refusal names, and a fold step's what
/// the step's does.
fn repair_named(kind: &NodeErrorKind) -> Option<RecipeNodeId> {
    match kind.raised() {
        // A mate refusal is the placement's: the pose that did not
        // evaluate is carried in its own node's words (module header).
        NodeErrorKind::Mate(_) => None,
        // Never raised: each quotes the refusal read here.
        NodeErrorKind::MemberRefused { .. } | NodeErrorKind::FoldStep { .. } => None,
        // The named input evaluated to a legal value that the failing
        // node's own choice does not fit — a family the operand does
        // not take, an empty body or split side, an index outside the
        // family's members — and nothing on it refused.
        NodeErrorKind::WrongOperand { .. }
        // An operand reads an output its operation no longer defines:
        // the repair is a re-point at the reading node itself.
        | NodeErrorKind::UnresolvedRead { .. }
        // The revolve's axis names a piece no profile draws: the repair
        // is another line at the revolve itself.
        | NodeErrorKind::AxisPiece { .. }
        | NodeErrorKind::LoftStrut { .. }
        | NodeErrorKind::EmptyOperand { .. }
        | NodeErrorKind::MemberOutOfRange { .. }
        | NodeErrorKind::MemberLeftOut { .. } => None,
        // Names an id no live node holds, so there is no row to go to.
        NodeErrorKind::MissingInput { .. } => None,
        // The input's door shipped a body that does not finish: a
        // kernel defect, and no author's slot refused.
        NodeErrorKind::NotFinished { .. } => None,
        // A door stood a body past the session box: what stood it is a
        // value the person chose, and no slot refused.
        NodeErrorKind::PastSessionBox { .. } => None,
        // A sweep door's leaf the consuming node could not finish (the
        // box scalars' switch): no author's slot refused.
        NodeErrorKind::UnfinishedLeaf { .. } => None,
        // Names the failing instance itself.
        NodeErrorKind::CrossingUnverified { .. } => None,
        // Names the two spaces the operands live in, as evidence: the
        // repair is the reading node's own operands, or a placement's
        // target, and one link would pick for the reader.
        NodeErrorKind::SpaceMismatch { .. } => None,
        // A pick's path that reaches no piece of the copy, or a piece
        // of the wrong shape: the pick's own path is the repair.
        NodeErrorKind::NoSuchPiece { .. } | NodeErrorKind::PieceShape { .. } => None,
        // A payload that names a node does so as evidence: a name's
        // minting node, where the repair is the referring node's own
        // reference; an upstream table the naming pass found missing;
        // or a node in ANOTHER document's id space (`PartFault`), which
        // no row here is.
        NodeErrorKind::Part { .. }
        | NodeErrorKind::SelectResolve { .. }
        | NodeErrorKind::MeasureRefUnreadable { .. }
        | NodeErrorKind::Naming(_) => None,
        // Name no node beside the failing one.
        NodeErrorKind::Expr { .. }
        | NodeErrorKind::PoseRead { .. }
        | NodeErrorKind::PoseDegenerate { .. }
        | NodeErrorKind::PoseScalar { .. }
        | NodeErrorKind::Profile(_)
        | NodeErrorKind::RepeatedProfile { .. }
        | NodeErrorKind::ProfileReplay { .. }
        | NodeErrorKind::ProfileLaneReplay { .. }
        | NodeErrorKind::Trace(_)
        | NodeErrorKind::Extrude(_)
        | NodeErrorKind::Revolve(_)
        | NodeErrorKind::Tube(_)
        | NodeErrorKind::Split(_)
        | NodeErrorKind::ContactCarry { .. }
        | NodeErrorKind::Blend { .. }
        | NodeErrorKind::Boolean { .. }
        | NodeErrorKind::Transform(_)
        | NodeErrorKind::Mirror(_)
        | NodeErrorKind::Motion(_)
        | NodeErrorKind::Skin { .. }
        | NodeErrorKind::Loft(_)
        | NodeErrorKind::PathSweep(_)
        | NodeErrorKind::ScrewSweep(_)
        | NodeErrorKind::ToleranceConflict { .. }
        | NodeErrorKind::ParamBox { .. }
        | NodeErrorKind::Seed { .. }
        | NodeErrorKind::RecordRefused
        | NodeErrorKind::RecordMispaired(_)
        | NodeErrorKind::DegenerateDirection { .. }
        | NodeErrorKind::NonFiniteDirection { .. }
        | NodeErrorKind::UnderflowedDirection { .. }
        | NodeErrorKind::Band(_)
        | NodeErrorKind::MissingSlot { .. }
        | NodeErrorKind::Escalated { .. }
        | NodeErrorKind::MeasureEscalated { .. }
        | NodeErrorKind::PlacementAxisEscalated { .. }
        | NodeErrorKind::PoseDirectionEscalated { .. }
        | NodeErrorKind::CountOutOfRange { .. }
        | NodeErrorKind::TwoBinders { .. }
        | NodeErrorKind::YieldsNothing { .. }
        | NodeErrorKind::IndexCount { .. }
        | NodeErrorKind::IndexCountOutOfRange { .. }
        | NodeErrorKind::UnschedulableCycle
        | NodeErrorKind::Shell { .. }
        | NodeErrorKind::ShellLaneUnsupported { .. }
        | NodeErrorKind::Draft { .. }
        | NodeErrorKind::DraftLaneUnsupported { .. }
        | NodeErrorKind::LeastDraft { .. }
        | NodeErrorKind::WitnessBifurcation(_)
        | NodeErrorKind::MeasureNonFinite { .. }
        | NodeErrorKind::MeasureNotParallel { .. }
        | NodeErrorKind::MeasurePassesTooFar { .. }
        | NodeErrorKind::MeasureUnsupported(_)
        | NodeErrorKind::PayloadExpr { .. }
        | NodeErrorKind::AssertionDimension { .. } => None,
    }
}

/// The status of a row the EVALUATION poisoned, given the nearest
/// failed ancestor it named.
///
/// That ancestor is `Failed` in the run, but the rows may redraw its
/// row as downstream itself — reachably: a union over the copy of an
/// instance chained to a bundle that then refuses is poisoned through
/// that instance, whose own row now points at the refused placement.
/// Two hops, one of them a row with nothing to act on, so this carries
/// the same cause that row does. One step settles it: the placement of
/// a constraint the fault names keeps its own `Failed`.
fn poisoned_through(through: RecipeNodeId, ev: &Evaluation<f64>) -> Standing<'_> {
    // failure-read: admitted — the reading itself: whether the node a poisoned row names failed
    // earns the row its pointer; an error naming another node is a chain that does not end there
    let Some(error) = ev.node_error(through).filter(|e| e.node == through) else {
        // The chain does not end at a failure: report the absence.
        return Standing::Downstream {
            through,
            cause_known: false,
        };
    };
    downstream_of_mate(through, error).unwrap_or(Standing::Downstream {
        through,
        cause_known: true,
    })
}

/// The placements a solve refusal BLAMES — the placements holding the
/// constraints the fault's own words point the user at. A constraint
/// is no node, so its fault and its row are its placement's.
///
/// Every arm that names a constraint blames its placement, whatever
/// else it names; why that holds for an arm naming a node an author
/// may repair is stated once, in the module header's second section.
///
/// One arm names none: the mispairing, which reaches no row.
fn blamed_mates(fault: &MateFault) -> Vec<RecipeNodeId> {
    match fault {
        MateFault::NotOnTheCopy { mate }
        | MateFault::NotTheDatumsOwn { mate }
        | MateFault::Unleverable { mate, .. }
        | MateFault::KindsDiffer { mate, .. }
        | MateFault::Backwards { mate, .. }
        | MateFault::Unoriented { mate, .. }
        | MateFault::Reversed { mate, .. }
        | MateFault::SideUnevaluated { mate, .. } => vec![mate.placement],
        MateFault::NoChart { value, .. } | MateFault::ReadUnevaluated { value, .. } => {
            vec![value.placement]
        }
        // A claim about one bundle: its placement is the row.
        MateFault::Overconstrained { placement, .. } | MateFault::Unpinned { placement, .. } => {
            vec![*placement]
        }
        // Names no mate and reaches NO row (`MateFault`'s doc says
        // why); the empty answer here is unreachable, not a reading.
        MateFault::PosesOfAnotherDocument { .. } => Vec::new(),
    }
}

/// The downstream reading of a node's own `Failed`, when a mate
/// refusal reached it without naming it.
///
/// `None` — the row keeps its own `Failed` — when the failure is not
/// a mate refusal, when the fault names this very node, and when it
/// names no mate at all.
///
/// **The blame is read directly**, and [`RowStatus::Poisoned`]'s
/// walkable-in-one-hop invariant holds because the kernel's answer is
/// consistent: a placement's content key carries the solve's answer, so
/// the placement of a constraint the fault names is `Failed` in the
/// evaluation carrying that fault — never `Ok` off a stale memo. A row here that pointed at a green row would
/// be that inconsistency surfacing, not a case to absorb.
fn downstream_of_mate(id: RecipeNodeId, error: &NodeError) -> Option<Standing<'static>> {
    let NodeErrorKind::Mate(fault) = &error.kind else {
        return None;
    };
    let blamed = blamed_mates(fault);
    if blamed.contains(&id) {
        return None;
    }
    // The first placement the fault names, in the fault's own order.
    let through = blamed.into_iter().next()?;
    Some(Standing::Downstream {
        through,
        cause_known: true,
    })
}

/// Whether any of `rows` reports a failure or a poisoning.
///
/// **A test oracle, not a chrome surface.** No `src/` caller reads
/// this: what a chrome actually shows as "this document is not
/// building" is decided per row by its graph box's indicator and its
/// status's badge and, for the product, by
/// [`crate::frame::product_badge`]. Every caller is an assertion —
/// `!has_faults(…)` is the "this evaluates clean" gate at fifteen of
/// the twenty-two sites, across seven suites and
/// `examples/r1_e2e.rs`. That is what a wrong answer here costs: an
/// oracle silent about a state lets every one of those gates keep
/// passing on documents broken in the new way.
///
/// **Every arm is this chrome's own policy, and none of it is read off
/// the kernel.** A [`RowStatus`] is already a viewer reading of an
/// evaluation, so there is no upstream rule to cite here the way
/// `frame::badge_site` cites `ProductErrorKind::means_no_body`: what a
/// chrome shows as "not building" is decided here, one state at a
/// time.
///
/// - [`RowStatus::Failed`] and [`RowStatus::Poisoned`] are faults. A
///   poisoned row's failure is someone else's, but the document it
///   belongs to is no more building for that.
/// - [`RowStatus::Unevaluated`] is **not** a fault: an absent
///   measurement is not a bad one, and rows read before the first
///   result would otherwise report every document as broken. That is
///   the reading the tests pin, not recovered intent — the function
///   is as old as the crate and its history settles nothing;
///   `review_gui3_r2::a_document_with_no_result_yet_reads_unevaluated_and_reports_no_faults`
///   is the reading held executably.
/// - [`RowStatus::Unfinished`] is not a fault: nothing is wrong with an
///   outline still being written.
/// - [`RowStatus::NoResult`] is not a fault: a `new_space()` has no
///   result to be bad.
/// - [`RowStatus::Ok`] is not a fault, and needs no reason beyond
///   that: it is the state the others are named against.
///
/// **A different axis from [`RowStatus::tone`]**, which is why it is a
/// second reading and not a call to that one: `tone` asks what a
/// reader can ACT on and leaves a poisoned row [`Tone::Advisory`],
/// pointing at the row that owns the failure. This asks whether the
/// document is building, and a poisoned row says it is not. Collapsing
/// the two would make a document whose only fault is downstream report
/// clean.
pub fn has_faults(rows: &[NodeRow]) -> bool {
    rows.iter().any(|row| match row.status {
        // failure-read: admitted — the reading itself: builds the row's status from the run and
        // asks which node a failure is
        RowStatus::Failed { .. } | RowStatus::Poisoned { .. } => true,
        RowStatus::Underway { .. } | RowStatus::Unevaluated | RowStatus::NoResult => false,
        RowStatus::Ok | RowStatus::Unfinished { .. } => false,
    })
}

#[cfg(test)]
mod picked_name {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use pncad::document::{
        AuthoredNode, Bodies, BodyRead, Doc, Node, Operand, ProfileProgram, RecipeNodeId, Said,
        Speaker,
    };
    use pncad::prelude::{CapEnd, EntityKind, NameRef, RoleSeg, StableName};

    use super::{DrawnBody, PickedName};

    fn evaluated(doc: &Doc<ProfileProgram>) -> pncad::document::Evaluation<f64> {
        editor_core::test_support::evaluate(
            doc,
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            pncad::tolerance::witness(),
        )
    }

    fn insert(
        doc: &Doc<ProfileProgram>,
        node: AuthoredNode,
    ) -> (Doc<ProfileProgram>, RecipeNodeId) {
        crate::test_support::inserted(doc, node, pncad::tolerance::witness())
    }

    /// **The boss-on-block scene's boss caps, said as picks**: each in
    /// its leaf role's words with the feature that minted it, so the two
    /// caps of one body read apart; then the body the click met — said
    /// for a click on the boss's placed copy, unsaid for one on the
    /// boss's own body, said by its index for a body past the node's
    /// first. A cap carried into a union is said joined at the union,
    /// so a click on the union's body says it once; one carried through
    /// a subtract's `from` is said in the extrude's words alone, so a
    /// click on the subtract's body says the subtract.
    #[test]
    fn a_pick_says_its_face_by_role_and_the_body_it_was_picked_on() {
        let tol = pncad::tolerance::witness();
        let (doc, _, boss) = crate::test_support::boss_on_block("picked-name", tol);
        // The two world copies, block's then boss's: one space, so they
        // join.
        let [.., block_copy, place] = crate::test_support::authored_ids(&doc)[..] else {
            panic!("the scene ends with its two placements");
        };
        let read = |node| BodyRead::plain(Operand::from(node));
        let (doc, union) = insert(
            &doc,
            Node::Union {
                members: Bodies::spelled(vec![read(block_copy), read(place)]),
            },
        );
        let (doc, subtract) = insert(
            &doc,
            Node::Subtract {
                from: read(place),
                tool: read(block_copy).into(),
            },
        );
        let evaluation = evaluated(&doc);
        let by = crate::frame::landed_speaker(Some((&doc, &evaluation)));
        let cap = |end| StableName {
            kind: EntityKind::Face,
            node: boss,
            path: vec![editor_core::test_support::cap_role(
                &doc,
                boss,
                end,
                geom_core::Tol::witness(),
            )],
        };
        // A copy carries its body's names, so the boss's cap is read
        // through the copy's output.
        let copy_out = doc.outputs(place)[0];
        let carried = |at| StableName {
            kind: EntityKind::Face,
            node: at,
            path: vec![RoleSeg::From {
                read: copy_out,
                of: NameRef::new(cap(CapEnd::End)),
            }],
        };
        let said = |name: &StableName, node, body| {
            Said(&PickedName::new(name, DrawnBody::new(node, body)), by)
                .sentence()
                .to_string()
        };
        let tag = |id: RecipeNodeId| test_utils::refusal::tag(id.0.digest());
        let (b, p, u, s) = (tag(boss), tag(place), tag(union), tag(subtract));
        assert_eq!(
            [
                said(&cap(CapEnd::Start), place, 0),
                said(&cap(CapEnd::End), place, 0),
                said(&cap(CapEnd::End), boss, 0),
                said(&cap(CapEnd::End), boss, 1),
                said(&carried(union), union, 0),
                said(&cap(CapEnd::End), subtract, 0),
            ],
            [
                format!("the start cap of Extrude {b}, on Place {p}"),
                format!("the end cap of Extrude {b}, on Place {p}"),
                format!("the end cap of Extrude {b}"),
                format!("the end cap of Extrude {b}, on body 1 of Extrude {b}"),
                format!("the end cap of Extrude {b}, joined at Union {u} from Place {p}"),
                format!("the end cap of Extrude {b}, on Subtract {s}"),
            ],
        );
        let end = cap(CapEnd::End);
        let on_copy = PickedName::new(&end, DrawnBody::new(place, 0));
        assert_eq!(
            on_copy.to_string(),
            crate::nodes::said(&Said(&on_copy, Speaker::TAG).sentence()),
            "with no document at hand, each node in words, its tag on hover"
        );
        assert_eq!(
            [
                DrawnBody::new(place, 0).to_string(),
                DrawnBody::new(place, 2).to_string(),
            ],
            [
                "a node not in this document",
                "body 2 of a node not in this document"
            ],
            "a drawn body names its node, and its index past the first"
        );
    }

    /// **The mirror and the mate say a face clicked on a copy alike,
    /// naming that copy**: the boss's end cap clicked on the boss's
    /// placed copy is said on that copy by both lines (`HeldPick`'s one
    /// rule).
    #[test]
    fn a_face_on_a_copy_is_said_alike_by_the_mirror_and_the_placement_editor() {
        let tol = pncad::tolerance::witness();
        let (doc, _, boss) = crate::test_support::boss_on_block("held-alike", tol);
        let place = *crate::test_support::authored_ids(&doc)
            .last()
            .expect("the boss's placement is the last node");
        let (doc, second) = crate::test_support::placed(&doc, boss, tol);
        let cap_on = |node| crate::session::FaceSelection {
            name: StableName {
                kind: EntityKind::Face,
                node: boss,
                path: vec![editor_core::test_support::cap_role(
                    &doc,
                    boss,
                    CapEnd::End,
                    geom_core::Tol::witness(),
                )],
            },
            node,
            body: 0,
        };
        let evaluation = evaluated(&doc);
        let by = crate::frame::landed_speaker(Some((&doc, &evaluation)));
        // Each copy by which copy it is (GUI-DESIGN G4).
        let which = [place, second];
        let cap = |copy: RecipeNodeId| {
            let at = which.iter().position(|&held| held == copy).expect("a copy") + 1;
            format!("the end cap of Extrude, on copy {at} of Extrude")
        };
        let mut mirror = crate::combine::MirrorTool::new();
        mirror.pick_plane(&doc, cap_on(place));
        let mut editor = crate::placement::PlacementEditor::new();
        // The first pick opens the copy's placement; the next starts
        // the mate.
        editor.pick(&doc, cap_on(place));
        editor.pick(&doc, cap_on(place));
        editor.pick(&doc, cap_on(second));
        let plane = crate::nodes::said_in(&doc, &mirror.line(by));
        assert!(
            plane.ends_with(&format!("mirror plane: {}", cap(place))),
            "the mirror says the cap on the copy clicked: {plane}"
        );
        assert_eq!(
            crate::nodes::said_in(
                &doc,
                &crate::test_support::mate_line(
                    &editor,
                    editor.active().expect("the pick started a row"),
                    by
                )
            ),
            format!("on: {}; to: {}", cap(place), cap(second)),
            "the placement editor says it alike"
        );
    }
}

#[cfg(test)]
mod written_bounds {
    use pncad::document::{AssertionRelation, AssertionVerdict, Dimension};

    use super::{Asserted, Bound};
    use crate::props::{Computed, Notation, Written};

    fn length(canonical: f64) -> Computed {
        Computed {
            canonical,
            dimension: Dimension::Length,
        }
    }

    fn written(name: Option<&str>, expression: Option<&str>) -> Written {
        Written {
            name: name.map(str::to_owned),
            expression: expression.map(str::to_owned),
        }
    }

    /// **A requirement's bound reads as the author wrote it** — its
    /// variable's name and definition, then its value — through the
    /// one shape ([`crate::props::Equation`]), on a value's bound and a
    /// clearance's alike; an anonymous value
    /// reads as its value alone.
    ///
    /// Red if either row drops the bound's name or expression, or says
    /// an anonymous value with a name it does not have.
    #[test]
    fn a_requirements_bound_reads_as_its_author_wrote_it() {
        let asserted = |bound| Asserted {
            owed: false,
            members: None,
            verdict: AssertionVerdict::Holds {
                measured: length(0.0125),
                bound: length(0.01),
            },
            relation: AssertionRelation::AtLeast,
            what: "distance".to_owned(),
            bound: Bound::Value {
                value: length(0.01),
                written: bound,
            },
            measure: None,
        };
        for (bound, said) in [
            (written(None, None), "distance ≥ 0.01 m"),
            (written(Some("gap"), None), "distance ≥ gap = 0.01 m"),
            (
                written(Some("gap"), Some("2 * t")),
                "distance ≥ gap = 2 * t = 0.01 m",
            ),
            (written(None, Some("2 * t")), "distance ≥ 2 * t = 0.01 m"),
        ] {
            assert_eq!(asserted(bound).asked(Notation::DEFAULT), said);
        }
        let bound = Bound::Value {
            value: length(0.002),
            written: written(Some("gap"), Some("t / 10")),
        };
        assert_eq!(
            bound.spelled(Notation::DEFAULT),
            "gap = t / 10 = 0.002 m",
            "a clearance's bound"
        );
    }

    /// **A broken requirement never reads as if it held**: where its two
    /// numbers read alike at the digits shown, it says how far apart
    /// they are.
    ///
    /// Red if `found` says the measured number alone: `asked distance ≥
    /// 0.01 m, measured 0.01 m`.
    #[test]
    fn a_requirement_broken_past_the_digits_shown_says_by_how_much() {
        let broken = |measured: f64| Asserted {
            owed: false,
            members: None,
            verdict: AssertionVerdict::Violated {
                measured: length(measured),
                bound: length(0.01),
            },
            relation: AssertionRelation::AtLeast,
            what: "distance".to_owned(),
            bound: Bound::Value {
                value: length(0.01),
                written: written(None, None),
            },
            measure: None,
        };
        let near = broken(0.01 - 1e-13).found(Notation::DEFAULT);
        assert!(
            near.as_deref()
                .is_some_and(|said| said.starts_with("measured 0.01 m, off by ")),
            "the two read alike, so the difference is said: {near:?}"
        );
        assert_eq!(
            broken(0.005).found(Notation::DEFAULT).as_deref(),
            Some("measured 0.005 m")
        );
    }
}

/// **The viewer writes a sentence as plain text through one door**
/// ([`said`], [`display_said`]): the kernel's spellings, which say a
/// node's tag, are refused in this crate's production code outside
/// this module (GUI-DESIGN G4).
#[cfg(test)]
mod plain_text_tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::panic)]

    /// The kernel's doors from a sentence to text: its `display_said`,
    /// and `to_string` straight off a sentence.
    const REFUSED: [&str; 3] = [
        "document::display_said(",
        ".sentence().to_string()",
        ".sentence()).to_string()",
    ];

    /// Each file's production code: comments and literals blanked, and
    /// every `#[cfg(test)] mod` cut out, wherever in the file it sits.
    fn production(text: &str) -> String {
        let mut code = test_utils::source::code_only(text);
        let mut from = 0;
        while let Some(found) = code[from..].find("#[cfg(test)]") {
            let at = from + found;
            let after = code[at..].trim_start_matches("#[cfg(test)]").trim_start();
            let Some(open) = after
                .starts_with("mod ")
                .then(|| after.find('{'))
                .flatten()
                .map(|open| code.len() - after.len() + open)
            else {
                from = at + "#[cfg(test)]".len();
                continue;
            };
            let close = braced(&code, open).unwrap_or(code.len() - 1);
            code.replace_range(at..=close, "");
            from = at;
        }
        code
    }

    /// The closing brace matching the one at `open`.
    fn braced(code: &str, open: usize) -> Option<usize> {
        let mut depth = 0usize;
        for (i, ch) in code[open..].char_indices() {
            match ch {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(open + i);
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// The kernel's calls that answer a sentence: `sentence!`, a
    /// value spoken by a document, and a read said.
    const SENTENCE_CALLS: [&str; 4] = ["sentence!(", "spoken_by(", "spoken_within(", ".read("];

    /// A sentence-answering call ([`SENTENCE_CALLS`]) immediately
    /// followed by `.to_string()`, its parentheses matched.
    fn sentence_to_string(code: &str) -> usize {
        let mut found = 0;
        for call in SENTENCE_CALLS {
            for (at, _) in code.match_indices(call) {
                let Some(close) = matched(code, at + call.len() - 1) else {
                    continue;
                };
                if code[close + 1..]
                    .split_whitespace()
                    .collect::<String>()
                    .starts_with(".to_string()")
                {
                    found += 1;
                }
            }
        }
        found
    }

    /// The closing parenthesis matching the one at `open`.
    fn matched(code: &str, open: usize) -> Option<usize> {
        let mut depth = 0usize;
        for (i, ch) in code[open..].char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(open + i);
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// **A sentence handed to a formatting macro as it is** — its
    /// `Display` is the kernel's — once every call of [`said`],
    /// [`said_in`] and [`said_landed`] in it is cut out: one per call, over code with its whitespace squeezed
    /// out. A sentence bound to a name first and formatted by the name
    /// is not seen.
    fn formatted_sentences(code: &str) -> usize {
        let mut found = 0;
        for name in ["format!(", "format_args!(", "write!(", "writeln!("] {
            for (at, _) in code.match_indices(name) {
                let open = at + name.len() - 1;
                let Some(close) = matched(code, open) else {
                    continue;
                };
                let mut body = code[open..=close].to_owned();
                for (door, name) in [("said(&", 4), ("said_in(", 7), ("said_landed(", 11)] {
                    while let Some(start) = body.find(door) {
                        let Some(end) = matched(&body, start + name) else {
                            break;
                        };
                        body.replace_range(start..=end, "");
                    }
                }
                if body.contains("sentence!(") || body.contains(".sentence()") {
                    found += 1;
                }
            }
        }
        found
    }

    #[test]
    fn no_production_code_spells_a_sentence_by_the_kernels_door() {
        let src = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut sites: Vec<String> = Vec::new();
        for path in test_utils::source::rust_sources(&src) {
            if path.ends_with("nodes.rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("a readable source {}: {e}", path.display()));
            let code = production(&text);
            let squeezed: String = code.split_whitespace().collect();
            for refused in REFUSED {
                if squeezed.contains(refused) {
                    sites.push(format!("{}: {refused}", path.display()));
                }
            }
            if sentence_to_string(&code) > 0 {
                sites.push(format!("{}: sentence!(…).to_string()", path.display()));
            }
            if formatted_sentences(&squeezed) > 0 {
                sites.push(format!("{}: a sentence formatted as it is", path.display()));
            }
        }
        assert!(
            sites.is_empty(),
            "write a sentence as text through `nodes::said` / `nodes::display_said`: {sites:#?}"
        );
    }

    /// The scan reads what it refuses: each spelling, planted.
    #[test]
    fn the_scan_finds_each_refused_spelling() {
        let planted = "fn f() { let a = pncad::document::display_said(x, by, f); \
                       let b = Said(x, by).sentence().to_string(); \
                       let c = sentence!(by.node(n)) .to_string(); }";
        let code = production(planted);
        let squeezed: String = code.split_whitespace().collect();
        assert!(squeezed.contains(REFUSED[0]) && squeezed.contains(REFUSED[1]));
        assert_eq!(sentence_to_string(&code), 1);
        let formatted = production(
            "fn g() { format!(\"{}\", Said(x, by).sentence()); \
             format!(\"{}\", crate::nodes::said(&sentence!(by.node(n)))); }",
        );
        assert_eq!(
            formatted_sentences(&formatted),
            1,
            "the bare one, not the said one"
        );
        assert_eq!(
            sentence_to_string(&production(
                "fn h() { by.read(var).to_string(); spoken_by(&v, doc).to_string(); }"
            )),
            2,
            "a read said and a value spoken by a document"
        );
    }

    /// Production code after a test module is read; the test module is
    /// not.
    #[test]
    fn the_scan_reads_past_every_test_module() {
        let code = production(
            "fn a() {}\n#[cfg(test)]\nmod tests { fn t() { by.read(v).to_string(); } }\n\
             fn b() { by.read(v).to_string(); }\n#[cfg(test)]\nmod more { fn u() {} }\n",
        );
        assert_eq!(sentence_to_string(&code), 1, "{code}");
        assert!(code.contains("fn b()") && !code.contains("fn t()") && !code.contains("fn u()"));
    }
}
