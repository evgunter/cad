//! The advisory-check registry (DISCIPLINES-DESIGN DS6, grade 4) and
//! its four residents: the connectedness check (LONGTERM-IDEAS
//! I1(0b)), the unused check (D10 `[operations]`: what the person made
//! and nothing uses, read off the recipe, [`Doc::unused`]), the
//! unproven-coincidence check (D10: each coincidence a
//! node decided from values that the coincidence door,
//! [`crate::coincide::prove`], does not prove structural), and the
//! at-rest check (D10 `[assertions]`: what the census at each `⊔`
//! found between its arrivals, [`mod@at_rest`]).
//!
//! A check is a **pure analysis over a finished evaluation** producing
//! findings — no declaration vocabulary, no verify table, and by
//! construction no effect on any evaluated body: nothing here mutates
//! or rebuilds geometry, and no severity or configuration value
//! reaches evaluation (the DS3 invariant holds because there is no
//! path by which it could fail to).
//!
//! Postures, each load-bearing:
//!
//! - **[`run_checks_on`] reports, never gates** (the
//!   [`crate::mixed_pins`] posture), and so does [`run_checks`], the
//!   wrapper that derives a [`Subject`] for it: nothing calls either
//!   from `apply`, from the load door, or from evaluation. A document
//!   with findings is valid at every one of those doors.
//! - **[`enforce_checks`] is the ONLY refusing path**: it consumes a
//!   finished report and refuses on `Error`-severity findings; the
//!   CALLER chooses where (and whether) to gate.
//! - **`Off` checks are VISIBLY skipped** ([`ChecksReport::skipped`]):
//!   "checked and fine" and "not checked" are different answers.
//! - **`skipped` is CONFIGURATION, and a check that could not look
//!   says so as a FINDING.** The two are never folded. A resident
//!   whose subject put something out of its reach — a shell whose
//!   orientation would not read — reports that with its own typed evidence, because
//!   "the caller turned me off" and "the data would not let me look"
//!   are two answers and only the first is reversible by changing the
//!   configuration.
//! - **Deterministic order** (D9): the connectedness check's findings
//!   follow the bodies it counts, each `⊔`'s arrivals in document order and
//!   then the product; the unused check's are its operations
//!   then its variables, each in id order; the unproven-coincidence check's
//!   follow evaluation order, then each node's decision order; the
//!   at-rest check's follow the gathers' order, the product first and
//!   then each other `⊔` in document order, each `⊔`'s in the census's
//!   order of first mention with its carried findings after — a
//!   report that changes only when the document or its evaluation does.
//!
//! The check set is a CLOSED enum ([`CheckId`], the D3 philosophy): a
//! new check is a new variant, and the compiler enumerates every match
//! site that must learn about it. There is no dynamic registration.

use crate::say;
use crate::sentence;
use std::sync::Arc;

use core::fmt;

use geom_core::{BandError, CertifiedBounds, Decide, Tol};
use topo::{AtRestPolicy, ContactRecords, ShellClassifyError};

use crate::coincide::KeptProofs;
use crate::doc::Doc;
use crate::eval::{Evaluation, NodeStanding};
use crate::finding::Depth;
use crate::node::RecipeNodeId;
use crate::product;

pub mod at_rest;
mod pieces;
pub mod quieting;

/// The closed set of checks. A new check = a new variant; every match
/// over this enum is a site the compiler then walks you to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CheckId {
    /// The connectedness check (I1(0b)): an operation that leaves a `⊔`'s
    /// arrival or the product in more separate pieces than the document
    /// states. A piece is a solid, bounded by one `Outer` shell
    /// ([`topo::classify_shells`]); internal voids are boundary, not
    /// pieces, and are never counted. What the document states is read off
    /// the recipe (`mod@pieces`), never supplied to a run.
    Connectedness,
    /// The `unproven-coincidence` lint (D10): a coincidence an
    /// operation decided from values that the door
    /// ([`crate::coincide::prove`]) does not prove structural. It holds
    /// at the current values; whether it holds across the family the
    /// door has not shown. Read off every evaluated
    /// node's [`crate::eval::NodeValue::coincidences`]; it refuses
    /// nothing and changes no body.
    UnprovenCoincidence,
    /// The at-rest check (D10 `[assertions]`, ASSEMBLY A5): at each
    /// `⊔`, the overlaps the census found between two arrivals
    /// ([`CheckEvidence::Interference`], and a part's,
    /// [`CheckEvidence::CarriedInterference`]), and each pair it could
    /// not look at ([`CheckEvidence::AtRest`]). A contact is the
    /// `unproven-coincidence` check's, never this one's.
    AtRest,
    /// The `unused` check (D10 `[operations]` "The product"): what the
    /// person made and nothing uses, at the tip of each dead chain
    /// ([`Doc::unused`]). Read off the recipe; nothing evaluated.
    Unused,
}

impl CheckId {
    /// The honesty label (DS6): whether this check's finding is a
    /// theorem or a judgment. `Connectedness` is certified — the count
    /// is exact and combinatorial; the one decided predicate under it
    /// is the named shell-orientation read, whose in-band outcomes
    /// surface as their own typed findings rather than moving the
    /// count.
    pub fn kind(self) -> CheckKind {
        match self {
            Self::Connectedness => CheckKind::Certified,
            // Certified: an overlap is the census's decided verdict,
            // bounded by the kernel's own intersection, and a pair it
            // could not decide is reported as exactly that.
            Self::AtRest => CheckKind::Certified,
            // Certified in the direction it stays SILENT: a row it does
            // not report is one the door proved structural. What it
            // reports is the absence of that proof, which is exactly
            // what the finding says — never "this holds only at these
            // values", which a later rung may refute.
            Self::UnprovenCoincidence => CheckKind::Certified,
            // Certified: whether anything reads a variable is a fact of
            // the recipe, decided by no value.
            Self::Unused => CheckKind::Certified,
        }
    }
}

impl CheckId {
    /// Every check, in the order [`run_checks_on`] runs them (D9).
    ///
    /// A new variant that is not here fails
    /// `dsc_checks::the_registry_order_is_every_check`, whose match is
    /// the compiler's own walk of the closed set.
    /// The residents that read no subject come FIRST, so their own
    /// refusals ([`ChecksError::Placement`]) are the ones reported before
    /// [`run_checks_on`] can refuse [`ChecksError::Product`] on one that
    /// does. Order decides only which refusal is reported: a refusal
    /// discards the whole report, every resident's findings with it.
    pub const ALL: [Self; 4] = [
        Self::Connectedness,
        Self::Unused,
        Self::UnprovenCoincidence,
        Self::AtRest,
    ];

    /// Whether this resident reads the registry's [`Subject`].
    ///
    /// The one definition of that, and the reason the registry can
    /// decide whether to gather AT ALL before it does: connectedness
    /// reads the evaluation and needs no gathered product, so a run
    /// with only connectedness enabled has nothing to gather for.
    pub fn reads_subject(self) -> bool {
        match self {
            Self::Connectedness => false,
            // Each census rides the gathered product.
            Self::AtRest => true,
            // The rows ride each node's value, and the at-rest census's
            // ride the gathered product.
            Self::UnprovenCoincidence => true,
            Self::Unused => false,
        }
    }
}

impl fmt::Display for CheckId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Connectedness => f.write_str("connectedness"),
            Self::AtRest => f.write_str("at-rest"),
            Self::UnprovenCoincidence => f.write_str("unproven-coincidence"),
            Self::Unused => f.write_str("unused"),
        }
    }
}

/// The certified/heuristic split (DS6): honesty of language and a
/// default level, not a force cap. A certified finding is a theorem
/// about the evaluated geometry; a heuristic finding is a judgment
/// that can be wrong in both directions and must never be dressed as
/// the former.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CheckKind {
    /// The finding is a theorem (the connectedness count).
    Certified,
    /// The finding is a labeled judgment (no resident yet).
    Heuristic,
}

/// A check's severity knob (DS6's check shape: off / warn / error).
/// Legal under DS3 because no position ever changes an evaluated
/// body — positions differ only in what is *accepted*: `Off` skips
/// visibly, `Warn` and `Error` produce identical findings, and `Error`
/// additionally refuses at [`enforce_checks`] (nowhere else).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Severity {
    /// The check does not run; it is listed in
    /// [`ChecksReport::skipped`].
    Off,
    /// Findings are reported; nothing refuses.
    Warn,
    /// Findings are reported AND refuse at [`enforce_checks`].
    Error,
}

/// A severity knob for a resident that may not refuse — [`Severity`]
/// minus `Error`.
///
/// DS6 gives it to a check that ships no way to quiet every finding it
/// reports, and to one that reports by design (the connectedness count).
/// Such a resident needs a knob whose refusing
/// position does not exist, rather than a full [`Severity`] and a
/// comment asking callers not to use it: the check registry is a
/// public API, and "cannot be spelled" is the only form of that rule
/// a caller cannot get wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Advisory {
    /// The check does not run; it is listed in
    /// [`ChecksReport::skipped`].
    Off,
    /// Findings are reported; nothing refuses.
    Warn,
}

impl Advisory {
    /// This knob as a [`Severity`] — the widening the registry's one
    /// severity match goes through. Total and injective, and it never
    /// produces `Error`, which is the whole point.
    pub fn severity(self) -> Severity {
        match self {
            Self::Off => Severity::Off,
            Self::Warn => Severity::Warn,
        }
    }
}

/// Per-run check configuration (the [`crate::EvalOptions`] mold: a
/// plain argument to the door, no ambient state, nothing persisted).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChecksConfig {
    /// [`CheckId::Connectedness`]'s severity — [`Advisory`], default
    /// `Warn`: the check reports and never refuses (DS6). A count that is
    /// meant, or that must hold, is said in the document,
    /// `assert(solids(x) = n)`, which quiets the finding.
    pub connectedness: Advisory,
    /// [`CheckId::UnprovenCoincidence`]'s severity — [`Advisory`], so
    /// `Error` is unrepresentable. An assertion quiets a row, an
    /// operation's or an at-rest one, under [`mod@at_rest`]'s contact rule,
    /// and a row none could quiet never refuses
    /// ([`CheckEvidence::never_refuses`]). A per-run choice and never a
    /// document's: turning it off removes reports, never changes a body
    /// (DS3).
    pub unproven_coincidence: Advisory,
    /// [`CheckId::AtRest`]'s severity — a full [`Severity`], default
    /// `Warn`. `Error` is legal because a finding refuses only where an
    /// assertion could have quieted it (DS3, DS6): at `Error`,
    /// [`enforce_checks`] refuses a loud interference finding some
    /// assertion the quieting rule accepts could quiet, and nothing else
    /// this check reports ([`CheckEvidence::never_refuses`]): not an
    /// overlap the kernel could not intersect, not one no such assertion
    /// could be written over, and not a pair the census could not look
    /// at.
    pub at_rest: Severity,
    /// [`CheckId::Unused`]'s severity — [`Advisory`], default `Warn`:
    /// nothing quiets an unused thing but using it or deleting it.
    pub unused: Advisory,
}

impl Default for ChecksConfig {
    fn default() -> Self {
        Self {
            connectedness: Advisory::Warn,
            unproven_coincidence: Advisory::Warn,
            at_rest: Severity::Warn,
            unused: Advisory::Warn,
        }
    }
}

impl ChecksConfig {
    /// The configured severity of `check` (the one match site the
    /// closed enum walks a new check to).
    pub fn severity(&self, check: CheckId) -> Severity {
        match check {
            CheckId::Connectedness => self.connectedness.severity(),
            CheckId::AtRest => self.at_rest,
            CheckId::UnprovenCoincidence => self.unproven_coincidence.severity(),
            CheckId::Unused => self.unused.severity(),
        }
    }

    /// Whether a run under this configuration needs a [`Subject`] at
    /// all: true iff some resident that reads one is not `Off`
    /// ([`CheckId::reads_subject`], [`CheckId::ALL`]).
    ///
    /// The ONE definition of that question, and what lets
    /// [`run_checks`] decide BEFORE it gathers. A configuration whose
    /// enabled residents all read the evaluation has nothing to gather
    /// FOR — which is what the registry did when each resident owned
    /// its own gather, and is the difference between an advisory pass
    /// and the most expensive call in a landing.
    #[must_use]
    pub fn needs_a_subject(&self) -> bool {
        CheckId::ALL
            .into_iter()
            .any(|check| check.reads_subject() && self.severity(check) != Severity::Off)
    }
}

/// The typed evidence of one finding.
#[derive(Clone, Debug, PartialEq)]
pub enum CheckEvidence {
    /// An operation built more separate pieces than its inputs state.
    /// Exact: a count of solids against a count, no ε in the comparison.
    Connectedness {
        /// The pieces it built (voids never counted).
        actual: u32,
        /// The pieces its inputs state, always fewer.
        expected: u32,
        /// How the document would say the count is meant.
        answer: PiecesAnswer,
    },
    /// A shell's orientation could not be read (an in-band or zero
    /// signed volume, or a volume bracket straddling zero): this
    /// subject's pieces cannot be counted, which is a finding, never a
    /// silent skip (F6).
    Escalated {
        /// The typed refusal from the shell door.
        source: ShellClassifyError,
    },
    /// A face of this subject is outside the flux inventory (the
    /// props lane's typed refusal, inherited from tier-3 check 7's
    /// machinery): the count cannot be computed, and says so.
    Unsupported {
        /// The typed refusal from the shell door.
        source: ShellClassifyError,
    },
    /// The subject is not a finished body: tier 3 refuses it where the
    /// shell door takes it (at the box scalars, a sweep's leaf, the
    /// switch at `topo::AtRestPolicy::leaf`), so its shells are not
    /// classified and its pieces are not counted. A finding, never
    /// a silent skip (F6), and the walk goes on to the other outputs.
    NotAtRest {
        /// The finish's findings on the subject, verbatim.
        errors: Vec<topo::ValidationError>,
    },
    /// A coincidence the finding's node decided from values that the
    /// door does not prove structural ([`crate::coincide::prove`]).
    UnprovenCoincidence {
        /// The row, its cells named in the node's inputs' tables.
        row: Box<crate::coincide::NamedCoincidence>,
        /// What separates the cells' constructions.
        residual: Box<crate::coincide::Residual>,
        /// What would make it structural.
        recourse: crate::coincide::Recourse,
        /// The node's unproven fold-step rows reported under this
        /// judged row (DM4), each with what separates its cells and its
        /// recourse: each names a member vertex this row names, so the
        /// two are decided at that vertex
        /// ([`crate::coincide::NamedCoincidence::at_one_vertex`]). A
        /// fold row decided at several judged rows' vertex goes under
        /// the least of them by cells, relation and site; one at no
        /// judged row's vertex is its own finding.
        restated: Vec<(
            crate::coincide::NamedCoincidence,
            crate::coincide::Residual,
            crate::coincide::Recourse,
        )>,
        /// The assertion that would quiet the row
        /// ([`at_rest::quieting`]): some measure says what it decided,
        /// and that measure over its two cells reads zero. A row with
        /// none never refuses ([`Self::never_refuses`]), and its
        /// recourse offers no assertion.
        quieting: Option<quieting::Quieting>,
    },
    /// An overlap of two arrivals' material at rest, quiet or loud
    /// ([`at_rest::InterferenceFinding`]).
    Interference {
        /// The finding.
        finding: Box<at_rest::InterferenceFinding>,
    },
    /// An overlap a document below this one reported between two of
    /// its own arrivals, quiet or loud as the part's assertions judged
    /// it ([`at_rest::CarriedInterference`]).
    CarriedInterference {
        /// The carried finding.
        finding: Box<at_rest::CarriedInterference>,
    },
    /// A coincidence a document below this one leaves unproven, as its
    /// own door judged it, quiet only as its own assertions quiet it
    /// ([`at_rest::CarriedCoincidence`]).
    CarriedCoincidence {
        /// The carried finding.
        finding: Box<at_rest::CarriedCoincidence>,
    },
    /// A pair the at-rest census could not look at
    /// ([`at_rest::AtRestEvidence`]): loud, unquietable, and refusing at
    /// no severity (DS6).
    AtRest {
        /// Why.
        evidence: at_rest::AtRestEvidence,
    },
    /// The subject is used by nothing: not the product, not an
    /// assertion, and nothing reads it.
    Unused {
        /// An operation's outputs the person named, which are reported
        /// with it rather than each on its own; empty for a variable.
        named: Vec<crate::VarId>,
    },
}

/// **How the document would say that a body's count of pieces is
/// meant**: one body has one count, so a failing one already written is
/// changed, never written beside.
#[derive(Clone, Debug, PartialEq)]
pub enum PiecesAnswer {
    /// By an assertion it does not hold yet, `solids(x) = actual`.
    Assert(quieting::Quieting),
    /// By another number in the failing assertion that counts this very
    /// body.
    Change(quieting::Recount),
    /// By an edit of that failing assertion no one press makes: its number
    /// is computed or named, it is no equality, or another fails beside it.
    Failing(RecipeNodeId),
    /// By a count for each member in place of that failing assertion, which
    /// counts a family whose members come out in different numbers.
    Each(RecipeNodeId),
    /// By none, as the document stands: a member of a family no binder
    /// yields, whose members count differently, so that no read names it
    /// and one claim over them all would fail. A finding an assertion
    /// already answers is this too.
    None,
}

impl CheckEvidence {
    /// Whether this is a finding the check could not judge (DS6): loud,
    /// never quietable, and never refused by [`enforce_checks`].
    #[must_use]
    pub fn could_not_look(&self) -> bool {
        matches!(self, Self::AtRest { .. })
    }

    /// **Whether this finding is outside what the document can yet say**
    /// (CHECKS DS6): a pair the census could not look at
    /// ([`Self::could_not_look`]), a count of pieces no assertion could
    /// say ([`PiecesAnswer::None`]), an overlap no assertion could quiet
    /// ([`at_rest::InterferenceFinding::quieting`]): one the kernel
    /// could not intersect, or one whose bounding faces offer no pair an
    /// assertion the quieting rule accepts could be written over; or a
    /// coincidence no assertion could quiet
    /// ([`at_rest::quieting`]). Loud, and refused by
    /// [`enforce_checks`] at no severity: a refusal there would have no
    /// recourse but changing geometry.
    #[must_use]
    pub fn never_refuses(&self) -> bool {
        match self {
            Self::UnprovenCoincidence { quieting, .. } => quieting.is_none(),
            Self::Connectedness { answer, .. } => *answer == PiecesAnswer::None,
            Self::Interference { finding } => finding.quieting.is_none(),
            Self::CarriedInterference { finding } => finding.finding.quieting.is_none(),
            Self::CarriedCoincidence { finding } => finding.finding.evidence.never_refuses(),
            other => other.could_not_look(),
        }
    }
}

/// One finding of one check on one subject ([`FindingSubject`]).
#[derive(Clone, Debug, PartialEq)]
pub struct CheckFinding {
    /// The check that fired.
    pub check: CheckId,
    /// What the finding is about.
    pub subject: FindingSubject,
    /// What was found.
    pub evidence: CheckEvidence,
    /// The assertion that quiets it, or `None` when it is loud. A quiet
    /// finding is listed, naming its assertion, so "checked and
    /// intended" stays distinct from "not checked"; [`enforce_checks`]
    /// never refuses it. A part's carried finding names the part's own
    /// assertion, in the part's ids.
    pub quiet: Option<RecipeNodeId>,
}

/// **What a finding is about.** The connectedness check's subject is a
/// body of an operation's value; the unproven-coincidence check's is the
/// node that decided the row, placement or not, which denotes no one body;
/// the unused check's is an operation or a named variable.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum FindingSubject {
    /// A body an operation builds, which [`subject_body`] resolves.
    Output {
        /// The variable that holds it: the operation's output, one of a
        /// split's two.
        read: crate::VarId,
        /// Which member of the family `read` holds, by its index values;
        /// empty where it holds one body.
        member: Vec<u32>,
    },
    /// A node of the document, placement or not.
    Node(RecipeNodeId),
    /// The body a census at rest was taken over, by the read it is: a
    /// `⊔`'s output, or the body the product slot reads.
    Census {
        /// The read.
        read: crate::VarId,
    },
    /// Two copies of the product, earlier in gather order first: an
    /// at-rest contact between them that no mate speaks for.
    Copies {
        /// The earlier copy.
        a: crate::checks::at_rest::CopyRef,
        /// The other copy.
        b: crate::checks::at_rest::CopyRef,
    },
    /// A variable of the document, said by its name.
    Var(crate::VarId),
}

impl FindingSubject {
    /// **The instance a row between a part's pieces entered through**
    /// ([`crate::checks::at_rest::CopyRef::pair_through`]); `None` for
    /// any other subject.
    #[must_use]
    pub fn through_a_part(&self) -> Option<RecipeNodeId> {
        match *self {
            Self::Copies { a, b } => crate::checks::at_rest::CopyRef::pair_through(a, b),
            _ => None,
        }
    }
}

/// A copy as a finding's whole says it ([`crate::spoken::Speaker::read`]),
/// and its member where the placement defines several.
fn copy_said(
    copy: crate::checks::at_rest::CopyRef,
    by: crate::spoken::Speaker<'_>,
) -> crate::Sentence {
    match copy.member {
        0 => by.read(copy.var),
        member => sentence!(by.read(copy.var), format_args!(" member {member}")),
    }
}

/// **Two copies as a headline says them, told apart as they are shown**
/// ([`crate::names::words::beside`]): by their names, a placement with neither a
/// name nor a label as a copy of its body; as two pieces of the instance
/// they entered through, as two members of one family, and, where they
/// would read alike, as two copies of the one body, or one body and
/// another.
fn copies_apart(
    a: at_rest::CopyRef,
    b: at_rest::CopyRef,
    by: crate::spoken::Speaker<'_>,
) -> crate::Sentence {
    if let Some(instance) = at_rest::CopyRef::pair_through(a, b) {
        return sentence!("two pieces of ", by.node(instance));
    }
    if a.var == b.var && a.member != b.member {
        return sentence!(
            format_args!("members {} and {} of ", a.member, b.member),
            copy_apart(a.var, "", by)
        );
    }
    let said = |copy: at_rest::CopyRef, which: &'static str| match copy.member {
        0 => copy_apart(copy.var, which, by),
        member => sentence!(
            format_args!("member {member} of "),
            copy_apart(copy.var, which, by)
        ),
    };
    let (one, other) = (said(a, ""), said(b, ""));
    if one.shown() != other.shown() {
        return sentence!(one, " and ", other);
    }
    match (by.copied(a.var), by.copied(b.var)) {
        (Some(body), Some(theirs)) if body == theirs => {
            let of = by.read(if by.tells(a.var) { a.var } else { body });
            sentence!("two copies of ", of)
        }
        _ => sentence!(said(a, "one "), " and ", said(b, "another ")),
    }
}

/// The body `read` holds, as a headline says it: a placement with neither
/// a name nor a label as a copy of the body it copies, any other as
/// [`crate::spoken::Speaker::read`] says it, `which` before the body's
/// name.
fn copy_apart(
    read: crate::var::VarId,
    which: &'static str,
    by: crate::spoken::Speaker<'_>,
) -> crate::Sentence {
    match by.copied(read).filter(|_| !by.tells(read)) {
        Some(body) => sentence!("a copy of ", which, by.read(body)),
        None => sentence!(which, by.read(read)),
    }
}

// One story, one recourse, in one place, through the document layer's
// one sink ([`crate::finding`]), each placement said by the speaker the
// finding is said by, at the depth it is asked at
// ([`crate::finding::Depth`]). The subject is the finding's (node,
// output) attribution, left out of the headline where the story names
// what it is about. Where the finding forwards a refusal that carries
// its own recourse (a shell door's, a validation finding's, a gather's),
// the whole ends in it, so `recourse` answers "" ("already told") there,
// and the headline takes that refusal's ending alone
// ([`crate::finding::ending`]). A quiet finding, a count, an
// interference or a coincidence, carried or not, offers nothing: an
// assertion already says it.
impl crate::finding::Finding for SaidFinding<'_> {
    fn subject(&self, f: &mut crate::Sentence) -> fmt::Result {
        if self.depth.whole() {
            write!(f, "check {}: ", self.finding.check)?;
        } else if self.names_its_subject() {
            return Ok(());
        }
        self.about(f)
    }

    fn story(&self, f: &mut crate::Sentence) -> fmt::Result {
        self.evidence_story(f)?;
        match (self.finding.quiet, &self.finding.evidence) {
            (None, _) => Ok(()),
            // A part's finding is quieted by the part's own assertion, in
            // its ids: said from the part's document where it is carried.
            (Some(_), CheckEvidence::CarriedInterference { .. }) => {
                f.write_str("; quiet: an assertion of the part's says so")
            }
            (Some(assertion), CheckEvidence::CarriedCoincidence { finding }) => say!(
                f,
                "; quiet: the part's ",
                crate::spoken::Speaker::of(&**finding.doc.get()).node_as(assertion, "assertion"),
                " says so"
            ),
            (Some(assertion), _) => say!(
                f,
                "; quiet: ",
                self.by.node_as(assertion, "assertion"),
                " says so"
            ),
        }
    }

    fn recourse(&self) -> crate::Sentence {
        self.recourse_words()
    }
}

/// **What to do about an overlap of two arrivals**, in the document
/// whose arrivals they are, rendered from the pair an assertion would
/// quiet it over ([`quieting::OpposedPair`]): the assertion is offered
/// only where the finding carries them, its two faces said by `faces`,
/// or left out where that is `None`.
fn interference_recourse(
    pair: Option<&quieting::OpposedPair>,
    faces: Option<crate::spoken::Speaker<'_>>,
) -> crate::Sentence {
    match pair {
        Some(pair) => {
            let edit = crate::Sentence::from(
                "Recourse: move the two apart, combine them with a boolean if they are one body, \
                 or, for a fit meant to interfere, assert a negative Gap",
            );
            match faces {
                Some(by) => sentence!(edit, " between ", pair.said(by)),
                None => edit,
            }
        }
        None => crate::Sentence::from(
            "Recourse: move the two apart, or combine them with a boolean if they are one body",
        ),
    }
}

/// **What to do about an operation that comes out in more than `expected`
/// pieces**: the edit, and how the document would say the count is meant,
/// where it can.
fn pieces_recourse(
    expected: u32,
    answer: &PiecesAnswer,
    by: crate::spoken::Speaker<'_>,
    depth: Depth,
) -> crate::Sentence {
    let whole = match expected {
        1 => crate::Sentence::from("one piece"),
        n => sentence!(format_args!("{n} pieces")),
    };
    let edit = sentence!(
        "Recourse: change it, or a body it is made from, so that it comes out in ",
        whole
    );
    let meant = match answer {
        PiecesAnswer::Assert(claim) => sentence!("assert ", claim.said(by)),
        PiecesAnswer::Change(recount) => sentence!("change ", recount.said(by)),
        PiecesAnswer::Failing(assertion) => sentence!(
            "change ",
            by.node_as(*assertion, "assertion"),
            ", which counts them and fails"
        ),
        PiecesAnswer::Each(assertion) => sentence!(
            "count each member by itself in place of ",
            by.node_as(*assertion, "assertion"),
            if depth.whole() {
                ", since they come out in different numbers"
            } else {
                ""
            }
        ),
        PiecesAnswer::None => return edit,
    };
    sentence!(edit, ", or, if the pieces are meant, ", meant)
}

impl<'a> SaidFinding<'a> {
    /// `finding`, whole.
    fn whole(finding: &'a CheckFinding, by: crate::spoken::Speaker<'a>) -> Self {
        Self {
            finding,
            by,
            depth: Depth::Whole,
            beside: false,
        }
    }

    /// Whether the headline's story says what the finding is about, so
    /// that no subject opens it: a coincidence says its cells, and whether
    /// two bodies hold them; an overlap its two copies, and that they are
    /// two; a part's finding the instance it came through.
    fn names_its_subject(&self) -> bool {
        match self.finding.evidence {
            CheckEvidence::UnprovenCoincidence { .. }
            | CheckEvidence::Interference { .. }
            | CheckEvidence::CarriedInterference { .. }
            | CheckEvidence::CarriedCoincidence { .. } => true,
            CheckEvidence::Connectedness { .. }
            | CheckEvidence::Escalated { .. }
            | CheckEvidence::Unsupported { .. }
            | CheckEvidence::NotAtRest { .. }
            | CheckEvidence::AtRest { .. }
            | CheckEvidence::Unused { .. } => false,
        }
    }

    /// What the finding is about, by the speaker.
    fn about(&self, f: &mut crate::Sentence) -> fmt::Result {
        let by = self.by;
        match self.finding.subject {
            FindingSubject::Node(node) => say!(f, by.node_as(node, "node")),
            FindingSubject::Output { read, ref member } => say!(f, by.body(read, member)),
            FindingSubject::Census { read } | FindingSubject::Var(read) => {
                say!(f, by.read(read))
            }
            FindingSubject::Copies { a, b } => {
                say!(f, copy_said(a, by), " and ", copy_said(b, by))
            }
        }
    }

    /// What the evidence says was found.
    fn evidence_story(&self, f: &mut crate::Sentence) -> fmt::Result {
        let Self { finding, by, .. } = *self;
        let whole = self.depth.whole();
        match &finding.evidence {
            CheckEvidence::Connectedness { actual, .. } => {
                write!(f, "comes out in {actual} separate pieces")?;
                match finding.quiet {
                    // The assertion that says it should is named next.
                    None if whole => f.write_str(", and nothing in the document says it should"),
                    None | Some(_) => Ok(()),
                }
            }
            CheckEvidence::Escalated { source } => {
                f.write_str(UNCOUNTED)?;
                if whole {
                    write!(f, ": {}", source.payload())?;
                }
                Ok(())
            }
            CheckEvidence::Unsupported { source } => {
                f.write_str(UNCOUNTED)?;
                if whole {
                    write!(f, ": {}", unsupported(source))?;
                }
                Ok(())
            }
            CheckEvidence::NotAtRest { errors } => {
                f.write_str("its pieces are not counted: the body does not pass validation")?;
                match errors.as_slice() {
                    [first, rest @ ..] if whole => {
                        write!(f, ": {}", not_at_rest(first))?;
                        match rest.len() {
                            0 => Ok(()),
                            more => write!(f, " (and {more} more)"),
                        }
                    }
                    _ => Ok(()),
                }
            }
            CheckEvidence::UnprovenCoincidence {
                row,
                residual,
                recourse,
                restated,
                ..
            } => {
                let part = finding.subject.through_a_part();
                let statement = if whole {
                    crate::coincide::statement_words(row, part, by)
                } else {
                    crate::coincide::headline_words(row, part, by)
                };
                say!(
                    f,
                    statement,
                    " at the current values; not proven for others"
                )?;
                if !whole {
                    return Ok(());
                }
                say!(
                    f,
                    format_args!(
                        ": decided from values ({}, margin {:e}), and ",
                        crate::coincide::site_words(row.site),
                        row.margin,
                    ),
                    crate::Said(&**residual, by)
                )?;
                if let Some(axes) = &residual.axes {
                    axes_words(f, (axes, recourse), by)?;
                }
                for untried in &residual.untried {
                    say!(f, "; ", untried.words(by))?;
                }
                match restated.len() {
                    0 => Ok(()),
                    1 => f.write_str("; a fold step's row at its cells is reported with it"),
                    n => write!(
                        f,
                        "; {n} fold steps' rows at its cells are reported with it"
                    ),
                }
            }
            CheckEvidence::Interference { finding } => {
                interference_words(f, finding, by, self.depth, self.beside)
            }
            CheckEvidence::CarriedInterference { finding } => {
                finding.route.say_at(f, by, self.depth)?;
                f.write_str(if whole {
                    " reports an overlap of its own: "
                } else {
                    IN_ITS_PART
                })?;
                interference_words(
                    f,
                    &finding.finding,
                    by.in_part(finding.doc.get()),
                    self.depth,
                    false,
                )
            }
            CheckEvidence::CarriedCoincidence { finding } => {
                let part = self.of_the_part(finding);
                finding.route.say_at(f, by, self.depth)?;
                if whole {
                    f.write_str(" leaves a coincidence of its own unproven, at ")?;
                    part.about(f)?;
                    f.write_str(": ")?;
                } else {
                    f.write_str(IN_ITS_PART)?;
                }
                part.evidence_story(f)
            }
            CheckEvidence::AtRest { evidence } => {
                if whole {
                    return say!(
                        f,
                        "the census could not look: ",
                        crate::spoken::Said(evidence, by)
                    );
                }
                if let at_rest::AtRestEvidence::Carried(row) = evidence {
                    row.route.say_at(f, by, self.depth)?;
                    f.write_str(": ")?;
                }
                f.write_str(evidence.unread())
            }
            CheckEvidence::Unused { named } => {
                f.write_str("used by nothing")?;
                if !whole {
                    return Ok(());
                }
                if !named.is_empty() {
                    let names =
                        crate::Sentence::joined(named.iter().map(|&var| by.read(var)), ", ");
                    say!(f, ", its outputs named ", names, " with it")?;
                }
                f.write_str(": not the product, not an assertion, and nothing reads it")
            }
        }
    }

    /// A part's own finding as this one says it: from the part's
    /// document, at this depth.
    fn of_the_part<'b>(&self, carried: &'b at_rest::CarriedCoincidence) -> SaidFinding<'b>
    where
        'a: 'b,
    {
        SaidFinding {
            finding: &carried.finding,
            by: self.by.in_part(carried.doc.get()),
            depth: self.depth,
            beside: false,
        }
    }

    /// What to do in the part a carried finding is of, `act` its recourse
    /// there.
    fn act_in_the_part(&self, route: &at_rest::Route, act: crate::Sentence) -> crate::Sentence {
        let document = if self.depth.whole() {
            format!(", document {}", route.of)
        } else {
            String::new()
        };
        sentence!("act in the part", document.as_str(), ": ", act)
    }

    /// What a forwarded refusal says to do, as `refusal` says it: the
    /// whole has said it with the refusal.
    fn forwarded_recourse(&self, refusal: impl FnOnce() -> crate::Sentence) -> crate::Sentence {
        if self.depth.whole() {
            return crate::Sentence::new();
        }
        crate::finding::ending(&refusal()).unwrap_or_default()
    }

    fn recourse_words(&self) -> crate::Sentence {
        let Self { finding, by, .. } = *self;
        match &finding.evidence {
            // A quiet finding is one an assertion already says: it
            // offers nothing.
            CheckEvidence::Connectedness { .. }
            | CheckEvidence::Interference { .. }
            | CheckEvidence::UnprovenCoincidence { .. }
            | CheckEvidence::CarriedInterference { .. }
            | CheckEvidence::CarriedCoincidence { .. }
                if !finding.is_loud() =>
            {
                crate::Sentence::new()
            }
            CheckEvidence::Connectedness {
                expected, answer, ..
            } => {
                let answer = if self.beside {
                    &PiecesAnswer::None
                } else {
                    answer
                };
                pieces_recourse(*expected, answer, by, self.depth)
            }
            CheckEvidence::Interference { finding } => {
                let whole = self.depth.whole();
                let pair = finding.quieting.as_ref().filter(|_| whole || !self.beside);
                interference_recourse(pair, (whole && !self.beside).then_some(by))
            }
            CheckEvidence::Unused { .. } => crate::Sentence::from("Recourse: use it, or delete it"),
            CheckEvidence::UnprovenCoincidence {
                row,
                recourse,
                quieting,
                ..
            } => {
                let claim = match quieting {
                    None => crate::coincide::Claim::None,
                    Some(_) if self.beside => crate::coincide::Claim::Beside,
                    Some(quieting) => crate::coincide::Claim::Said(quieting),
                };
                recourse.words_at(
                    (row, finding.subject.through_a_part()),
                    claim,
                    by,
                    self.depth,
                )
            }
            // A part's finding is acted on in the part.
            CheckEvidence::CarriedInterference { finding } => self.act_in_the_part(
                &finding.route,
                interference_recourse(
                    finding.finding.quieting.as_ref(),
                    self.depth.whole().then(|| by.in_part(finding.doc.get())),
                ),
            ),
            CheckEvidence::CarriedCoincidence { finding } => {
                self.act_in_the_part(&finding.route, self.of_the_part(finding).recourse_words())
            }
            // reads-at: at_rest — the connectedness check reads its escalation at rest
            CheckEvidence::Escalated { source } => match source
                .recourse(geom_brep::recourse::Reading::AtRest)
            {
                Some(recourse) => crate::Sentence::from(recourse.as_str()),
                // A band's refusal states its own.
                None => self.forwarded_recourse(|| sentence!(format_args!("{}", source.payload()))),
            },
            // reads-at: build — the shell door's refusal, read at the build the check ran
            CheckEvidence::Unsupported { source } => match source
                .recourse(geom_brep::recourse::Reading::Build)
            {
                Some(recourse) if !self.depth.whole() => crate::Sentence::from(recourse.as_str()),
                _ => {
                    self.forwarded_recourse(|| crate::Sentence::from(unsupported(source).as_str()))
                }
            },
            CheckEvidence::NotAtRest { errors } => self.forwarded_recourse(|| {
                errors.first().map_or_else(crate::Sentence::new, |first| {
                    crate::Sentence::from(not_at_rest(first).as_str())
                })
            }),
            CheckEvidence::AtRest { evidence } => {
                self.forwarded_recourse(|| crate::spoken::Said(evidence, by).sentence())
            }
        }
    }
}

/// Joins the instance a part's finding came through to what was found in
/// the part, in the headline.
const IN_ITS_PART: &str = ": in its part, ";

/// A body the connectedness check could not count.
const UNCOUNTED: &str = "its pieces cannot be counted";

/// The shell door's refusal, as the connectedness check reads it.
fn unsupported(source: &ShellClassifyError) -> String {
    // reads-at: build — the shell door's refusal, read at the build the check ran
    source.render(geom_brep::recourse::Reading::Build)
}

/// The at-rest gate's finding, as the connectedness check reads it.
fn not_at_rest(error: &topo::ValidationError) -> String {
    // reads-at: at_rest — the at-rest gate's finding, read at its own door
    error.render(geom_brep::recourse::Reading::AtRest)
}

/// **An unproven row's axes, in words** ([`crate::coincide::Axes`]):
/// each cell's axis as the pose its mates reach, the component not
/// established, and the construction that would establish it alone,
/// where the row's `recourse` names no mate that does; a radius never
/// read is said so.
fn axes_words(
    f: &mut crate::Sentence,
    (axes, recourse): (&crate::coincide::Axes, &crate::coincide::Recourse),
    by: crate::spoken::Speaker<'_>,
) -> fmt::Result {
    use crate::coincide::{Component, Recourse};
    let one = |f: &mut crate::Sentence| match axes.reached {
        [Some(a), Some(b)] if a == b => {
            say!(f, "; the axes are one, both reading ", by.read(a))
        }
        _ => f.write_str("; the axes are one"),
    };
    match axes.left {
        Component::Axis => {
            let axis = |i: usize| match axes.reached[i] {
                Some(pose) => sentence!("reads ", by.read(pose)),
                None => crate::Sentence::from("is its own"),
            };
            say!(
                f,
                "; the axes are two: the first cell's ",
                axis(0),
                ", the second's ",
                axis(1)
            )?;
            match recourse {
                Recourse::Mate(_) => Ok(()),
                _ => f.write_str(". Edit, for the axis: read both cells' axes from one Axis"),
            }
        }
        Component::Radius => {
            one(f)?;
            f.write_str(
                "; the radii are equal only at the current values. Edit, for the radius: read \
                 one Length for both radii, at both ends of each wall",
            )
        }
        Component::RadiusUnread => {
            one(f)?;
            f.write_str("; the radii were not read")
        }
        Component::Sense => f.write_str(
            "; the axes and the radii are one; the senses are not the ones the row decided",
        ),
    }
}

/// An interference finding's story: the two arrivals and, whole, where
/// they overlap.
fn interference_words(
    f: &mut crate::Sentence,
    finding: &at_rest::InterferenceFinding,
    by: crate::spoken::Speaker<'_>,
    depth: Depth,
    beside: bool,
) -> fmt::Result {
    if !depth.whole() {
        return say!(f, copies_apart(finding.a, finding.b, by), " overlap");
    }
    say!(
        f,
        copy_said(finding.a, by),
        " and ",
        copy_said(finding.b, by),
        " overlap"
    )?;
    match &finding.overlap {
        at_rest::Overlap::Bounded { .. } if beside => f.write_str(", bounded by the faces below"),
        at_rest::Overlap::Bounded { faces } => {
            let names = faces
                .iter()
                .map(|s| sentence!(s.copy.said_by(by).name(&s.face)));
            let names = crate::Sentence::joined(names, ", ");
            say!(f, ", bounded by ", names)
        }
        at_rest::Overlap::Unlocalized(why) => {
            f.write_str(", and the kernel could not bound the overlap: ")?;
            match why {
                at_rest::Unlocalized::Refused { refusal }
                | at_rest::Unlocalized::Containment { refusal } => f.write_str(refusal),
                at_rest::Unlocalized::Empty => {
                    f.write_str("it is thinner than the boolean's tolerance")
                }
                at_rest::Unlocalized::Unnamed => {
                    f.write_str("a face of it descends from no named face")
                }
                at_rest::Unlocalized::Lane => {
                    f.write_str("this evaluation's scalar has no lane to intersect them")
                }
            }
        }
    }
}

/// A finding, the speaker its placements are said by, and how much of it
/// is said: the one shape the sink composes.
#[derive(Clone, Copy)]
struct SaidFinding<'a> {
    finding: &'a CheckFinding,
    by: crate::spoken::Speaker<'a>,
    depth: Depth,
    /// Whether controls stand beside the words: one that authors the
    /// assertion the finding carries, so that the headline's recourse
    /// leaves that act out, and one for each face that bounds an overlap,
    /// so that the whole does not name them.
    beside: bool,
}

impl crate::spoken::Say for CheckFinding {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> fmt::Result {
        crate::finding::compose(f, &SaidFinding::whole(self, by))
    }
}

/// **The assertion a loud finding carries** ([`CheckFinding::carried_assertion`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarriedAssertion<'a> {
    /// An unproven coincidence's or a count of pieces' claim, authored
    /// whole.
    Claim(&'a quieting::Quieting),
    /// The number a failing count of pieces is to say, written in it.
    Recount(&'a quieting::Recount),
    /// An interference's opposed pair, a `Gap` over which, its bound
    /// the author's, quiets it.
    Pair(&'a quieting::OpposedPair),
}

impl CheckFinding {
    /// Whether no assertion quiets it ([`Self::quiet`]).
    #[must_use]
    pub fn is_loud(&self) -> bool {
        self.quiet.is_none()
    }

    /// **The assertion this finding carries**, the one source of
    /// whether it offers one: a loud unproven coincidence's claim, a loud
    /// count of pieces' or a loud interference's pair. `None` for a quiet finding (an
    /// assertion already says it), for one that carries none, and for a
    /// part's carried finding, which is answered in the part.
    #[must_use]
    pub fn carried_assertion(&self) -> Option<CarriedAssertion<'_>> {
        if !self.is_loud() {
            return None;
        }
        match &self.evidence {
            CheckEvidence::UnprovenCoincidence { quieting, .. } => {
                quieting.as_ref().map(CarriedAssertion::Claim)
            }
            CheckEvidence::Connectedness { answer, .. } => match answer {
                PiecesAnswer::Assert(claim) => Some(CarriedAssertion::Claim(claim)),
                PiecesAnswer::Change(recount) => Some(CarriedAssertion::Recount(recount)),
                PiecesAnswer::Failing(_) | PiecesAnswer::Each(_) | PiecesAnswer::None => None,
            },
            CheckEvidence::Interference { finding } => {
                finding.quieting.as_ref().map(CarriedAssertion::Pair)
            }
            CheckEvidence::Escalated { .. }
            | CheckEvidence::Unsupported { .. }
            | CheckEvidence::NotAtRest { .. }
            | CheckEvidence::CarriedInterference { .. }
            | CheckEvidence::CarriedCoincidence { .. }
            | CheckEvidence::AtRest { .. }
            | CheckEvidence::Unused { .. } => None,
        }
    }

    /// **What a person acts on, in one line**, said by `by`: what was
    /// found, of which cells or bodies, and what to do. What it stands on
    /// (the margin, the census's reading, what the door's replay made of
    /// it, the overlap's bounding faces, a forwarded refusal's cause) is
    /// the whole sentence's, which the finding's [`crate::spoken::Say`]
    /// says: both are one writer's, at two depths.
    #[must_use]
    pub fn headline(&self, by: crate::spoken::Speaker<'_>) -> crate::Sentence {
        self.said_at(by, Depth::Headline, false)
    }

    /// **The headline beside a control that authors the assertion the
    /// finding carries** ([`Self::carried_assertion`]): its recourse names
    /// every act but that one, which the control is. A finding that
    /// carries none has the one headline.
    #[must_use]
    pub fn headline_beside_its_assertion(&self, by: crate::spoken::Speaker<'_>) -> crate::Sentence {
        self.said_at(by, Depth::Headline, self.carried_assertion().is_some())
    }

    /// **The whole finding above controls that name an overlap's bounding
    /// faces**: what its [`crate::spoken::Say`] says, those faces left to
    /// the controls. Any other finding has the one whole.
    #[must_use]
    pub fn whole_above_its_faces(&self, by: crate::spoken::Speaker<'_>) -> crate::Sentence {
        let beside = matches!(self.evidence, CheckEvidence::Interference { .. });
        self.said_at(by, Depth::Whole, beside)
    }

    fn said_at(
        &self,
        by: crate::spoken::Speaker<'_>,
        depth: Depth,
        beside: bool,
    ) -> crate::Sentence {
        let said = SaidFinding {
            finding: self,
            by,
            depth,
            beside,
        };
        crate::Sentence::written(|f| crate::finding::compose(f, &said))
    }
}

/// The sentence where no document is at hand: each placement by its tag.
impl fmt::Display for CheckFinding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

/// The findings, each said by `by`, one per line ([`crate::finding::render_list`]).
fn say_findings(
    f: &mut crate::Sentence,
    findings: &[CheckFinding],
    by: crate::spoken::Speaker<'_>,
) -> fmt::Result {
    let said: Vec<SaidFinding<'_>> = findings.iter().map(|x| SaidFinding::whole(x, by)).collect();
    crate::finding::render_list(f, &said)
}

/// The result of one [`run_checks`] run: findings in deterministic
/// order, and the checks that were configured `Off` — visibly skipped,
/// because "checked and fine" and "not checked" are different answers.
#[derive(Clone, Debug, PartialEq)]
pub struct ChecksReport {
    /// The document the checks were run over: its placements' ids are
    /// spelled in it, so it is the one document the report's human
    /// form speaks from ([`ChecksReport::spoken`]).
    pub document: crate::DocumentId,
    /// Findings in deterministic order (D9): each resident's own
    /// findings in the order it reads its subjects, residents in
    /// registry order. NOT one global sort — a late operation's
    /// connectedness finding precedes an early one's at-rest finding,
    /// because each
    /// resident appends its own pass in sequence, and the coincidence
    /// door's are settled into the place its pass holds
    /// ([`ChecksReport::settle`]).
    pub findings: Vec<CheckFinding>,
    /// Checks that did not run because their severity is `Off`.
    pub skipped: Vec<CheckId>,
    /// **Checks whose answer a job at rest still owes** ([`DoorJob`]):
    /// a state of the report, not a finding.
    /// [`run_checks_at_rest_on`] leaves the coincidence door here, until
    /// its job's findings are settled in ([`ChecksReport::settle`]); a
    /// synchronous run's report has none. A caller that runs the registry
    /// itself off its draw path names every check here until it answers.
    pub pending: Vec<CheckId>,
}

impl crate::spoken::Say for ChecksReport {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> fmt::Result {
        if self.findings.is_empty() {
            write!(f, "checks: no findings")?;
        } else {
            write!(f, "checks: {} finding(s)", self.findings.len())?;
            say_findings(f, &self.findings, by)?;
        }
        if !self.skipped.is_empty() {
            write!(f, "\nchecks skipped (severity Off):")?;
            for check in &self.skipped {
                write!(f, " {check}")?;
            }
        }
        if !self.pending.is_empty() {
            write!(f, "\nchecks pending (running at rest):")?;
            for check in &self.pending {
                write!(f, " {check}")?;
            }
        }
        Ok(())
    }
}

/// The sentence where no document is at hand: each placement by its tag.
impl fmt::Display for ChecksReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl ChecksReport {
    /// **Settles a job's findings into the report it was split from**:
    /// they take the place in [`ChecksReport::findings`] the
    /// synchronous run gives them, and that of the kept ones that stood
    /// there meanwhile ([`DoorJob::settle_kept`]), which are among them;
    /// and the check is no longer pending.
    ///
    /// # Panics
    ///
    /// When `door` is not the answer to a job this report is pending
    /// on: another document's, or a report that pends on no door.
    pub fn settle(&mut self, door: DoorFindings) {
        self.pends_on(door.document);
        self.pending.retain(|c| *c != CheckId::UnprovenCoincidence);
        self.findings
            .splice(door.at..door.at + door.standing, door.findings);
    }

    /// Asserts that this report pends on a door job of `document`.
    fn pends_on(&self, document: crate::DocumentId) {
        assert_eq!(
            document, self.document,
            "a door job's findings settle only into its own document's report"
        );
        assert!(
            self.pending.contains(&CheckId::UnprovenCoincidence),
            "the report is not pending on the coincidence door"
        );
    }

    /// **The speaker for this report's placements**: each as `doc` holds it
    /// now. A frame that draws the findings one at a time says each
    /// through it ([`crate::spoken::Said`]).
    ///
    /// The guard is the [`crate::DocumentId`], which survives every
    /// edit: it refuses another document, and cannot tell one version
    /// of the checked document from another. Which version — the one
    /// the checks ran over — is the caller's to hand in.
    ///
    /// # Panics
    ///
    /// When `doc` is not the document the checks were run over.
    #[must_use]
    pub fn speaker<'a, P: crate::program::ProfilePayload>(
        &self,
        doc: &'a Doc<P>,
    ) -> crate::spoken::Speaker<'a> {
        crate::spoken::assert_taken_of("this checks report", self.document, doc);
        crate::spoken::Speaker::of(doc)
    }

    /// **The report as the frame holding the checked document says
    /// it**: each placement as `doc` holds it now.
    ///
    /// # Panics
    ///
    /// When `doc` is not the document the checks were run over.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(&self, doc: &Doc<P>) -> crate::Sentence {
        crate::spoken::Said(self, self.speaker(doc)).sentence()
    }
}

/// Typed refusal of [`run_checks`] itself (closed enum, D4 ¶3) —
/// distinct from a finding: these mean the checks could not be RUN,
/// not that a check fired.
#[derive(Clone, Debug, PartialEq)]
pub enum ChecksError {
    /// A body the connectedness check counts, a `⊔`'s arrival or the
    /// product, has no value in this evaluation, and its standing says why
    /// and where the repair is — the [`crate::product()`] posture: a report
    /// over a partial evaluation would claim more than was checked.
    Placement(NodeStanding),
    /// The run's tolerance cannot form a band.
    Band {
        /// The band construction failure.
        error: BandError,
    },
    /// The evaluation, or the subject, is of ANOTHER document (DI3).
    ///
    /// Mirrors [`crate::ProductError::EvaluationOfAnotherDocument`],
    /// and for its reason: node ids are minted per document, so a
    /// foreign evaluation can answer every lookup a resident makes and
    /// produce a finding about the wrong geometry without one lookup
    /// missing. Raised before any resident runs.
    EvaluationOfAnotherDocument {
        /// The document the checks were asked for.
        expected: crate::ident::DocumentId,
        /// The document the handed evaluation or subject is of.
        found: crate::ident::DocumentId,
    },
    /// The document's product did not gather, so a
    /// resident that reads the subject has none. The gather's own
    /// refusal, forwarded — this layer has no second opinion about
    /// what a product is.
    ///
    /// Raised by the door, from [`Subject::Unavailable`], and only
    /// when an enabled resident actually reads the subject: residents
    /// that read the evaluation have answered before it.
    Product {
        /// The gather's refusal, whole: its class
        /// ([`product::ProductRefusal::kind`]) is what a consumer
        /// branches on, and its sentence is said by the frame holding
        /// the checked document ([`ChecksError::spoken`]). `None` when
        /// nothing refused: the caller handed a subject that was never
        /// taken ([`Subject::Unavailable`]).
        refusal: Option<product::ProductRefusal>,
    },
    /// The coincidence door was canceled before it decided every row:
    /// the token of the `stop` handed to [`run_checks_on`].
    Canceled(crate::coincide::Canceled),
}

/// **The pairing predicate's finding, in this door's vocabulary.**
///
/// A2a's rule is one predicate (`ident::mispaired`) and one arm per
/// error type over it. The projection lives HERE, at the type that
/// owns the arm, so a door that runs the predicate writes `?` or
/// `m.into()` and no site re-spells which field goes where.
impl From<crate::ident::Mispaired> for ChecksError {
    fn from(m: crate::ident::Mispaired) -> Self {
        Self::EvaluationOfAnotherDocument {
            expected: m.expected,
            found: m.found,
        }
    }
}

impl crate::spoken::Say for ChecksError {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> fmt::Result {
        match self {
            Self::Placement(standing) => {
                say!(
                    f,
                    "checks: ",
                    crate::spoken::Said(&standing.of_counted(), by)
                )
            }
            Self::Band { error } => write!(f, "checks: {error}"),
            Self::EvaluationOfAnotherDocument { expected, found } => write!(
                f,
                "checks: the evaluation is of document {found}, not of \
                 document {expected}",
            ),
            Self::Product {
                refusal: Some(refusal),
            } => say!(f, "checks: ", crate::spoken::Said(refusal, by)),
            Self::Product { refusal: None } => write!(
                f,
                "checks: an enabled check reads the document's product, and none was taken. {}",
                crate::sentence::Recourse("pass the gathered product as the subject")
            ),
            Self::Canceled(canceled) => write!(f, "checks: {canceled}"),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl fmt::Display for ChecksError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl ChecksError {
    /// **The refusal as the frame holding the checked document says
    /// it**: each node, a placement's or the gather's, as `doc` holds it now
    /// ([`crate::Doc::spoken`]).
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::Doc<P>,
    ) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

impl core::error::Error for ChecksError {}

/// Refusal from [`enforce_checks`]: the report carries findings whose
/// check is configured at `Error`.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckRefusal {
    /// The document of the report refused ([`ChecksReport::document`]),
    /// the one its human form speaks from ([`CheckRefusal::spoken`]).
    pub document: crate::DocumentId,
    /// The refusing findings (every `Error`-severity finding of the
    /// report, in report order).
    pub findings: Vec<CheckFinding>,
}

impl crate::spoken::Say for CheckRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> fmt::Result {
        write!(
            f,
            "{} check finding(s) at Error severity:",
            self.findings.len()
        )?;
        say_findings(f, &self.findings, by)
    }
}

/// The sentence where no document is at hand: each placement by its tag.
impl fmt::Display for CheckRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl CheckRefusal {
    /// **The refusal as the frame holding the checked document says
    /// it**: each placement as `doc` holds it now.
    ///
    /// # Panics
    ///
    /// When `doc` is not the document the refused report was run over.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(&self, doc: &Doc<P>) -> crate::Sentence {
        crate::spoken::Said(self, self.speaker(doc)).sentence()
    }

    /// **The speaker for this refusal's placements**: each as `doc` holds it
    /// now, under the guard [`ChecksReport::speaker`] states.
    ///
    /// # Panics
    ///
    /// When `doc` is not the document the refused report was run over.
    #[must_use]
    pub fn speaker<'a, P: crate::program::ProfilePayload>(
        &self,
        doc: &'a Doc<P>,
    ) -> crate::spoken::Speaker<'a> {
        crate::spoken::assert_taken_of("this check refusal", self.document, doc);
        crate::spoken::Speaker::of(doc)
    }
}

impl core::error::Error for CheckRefusal {}

/// What the registry runs its residents over: the document's product,
/// gathered ONCE by whoever calls the registry.
///
/// A resident does not derive its own subject. Two residents deriving
/// the same subject differently would be two answers to "what is this
/// document's product", and a caller that already holds the product
/// would pay for it again.
///
/// The three arms are three different facts, and no arm ever stands in
/// for another:
///
/// - [`Subject::Product`] — the gather succeeded and this is it. It
///   must be a product OF THE PAIR the door is handed
///   ([`run_checks_on`] refuses otherwise).
/// - [`Subject::EmptyProduct`] — nothing is placed in the world, the
///   reading [`product::ProductErrorKind::means_no_body`] states and
///   this arm carries ([`Subject::refused`] routes a gather refusal
///   of that class here). A resident that needs a body has no
///   subject here and contributes no finding; a resident that does not
///   (connectedness reads the evaluation) runs exactly as it would
///   otherwise.
/// - [`Subject::Unavailable`] — there is no subject and the reason is
///   carried. Either the gather REFUSED for a cause that is not the
///   absence above, or no enabled resident reads
///   a subject and none was taken
///   ([`ChecksConfig::needs_a_subject`]). A
///   subject-reading resident that is enabled and meets this arm makes
///   the door refuse [`ChecksError::Product`] carrying the refusal;
///   residents that read no subject have already answered by then, so
///   their own refusals still come first.
#[derive(Debug)]
pub enum Subject<'a, T: topo::AtRestPolicy + Decide> {
    /// The gathered product, borrowed for the run.
    Product(&'a product::Product<T>),
    /// Nothing is placed in the world, so there is no product to be
    /// had.
    EmptyProduct,
    /// There is no subject, and this is why.
    Unavailable {
        /// The gather's refusal. `None` when nothing refused: no
        /// enabled resident asked for a subject, so none was taken.
        refusal: Option<product::ProductRefusal>,
    },
}

impl<T: topo::AtRestPolicy + Decide> Subject<'_, T> {
    /// The subject a gather REFUSAL is — and which of two arms it is
    /// is decided HERE, on [`product::ProductErrorKind::means_no_body`].
    ///
    /// **A gather refusal is two different facts, and this is where
    /// they part.** The one class that predicate reads as an ABSENCE
    /// rather than a fault becomes [`Subject::EmptyProduct`]: a merely
    /// empty document is checkable, and routing it to
    /// [`Subject::Unavailable`] would make a subject-reading resident
    /// refuse [`ChecksError::Product`] over it — the outcome that arm
    /// exists to prevent. Every other class is a refusal and becomes
    /// `Unavailable`. Because the routing lives here, a caller holding
    /// a gather error hands it over whole rather than re-deriving a
    /// classification that has one home.
    ///
    /// The `Unavailable` it builds carries the refusal whole, its ids
    /// bare, so the door's refusal is said by the frame holding the
    /// document ([`ChecksError::spoken`]).
    #[must_use]
    pub fn refused(source: product::ProductError) -> Self {
        if source.kind().means_no_body() {
            return Self::EmptyProduct;
        }
        Self::Unavailable {
            refusal: Some(source.into()),
        }
    }

    /// The arm a run that needs no subject is handed
    /// ([`ChecksConfig::needs_a_subject`]). No refusal is behind this
    /// absence, so there is no class to carry.
    fn not_needed() -> Self {
        Self::Unavailable { refusal: None }
    }
}

/// Runs every configured check over `doc`'s evaluated placements and
/// returns the report. **Reports, never gates** (the
/// [`crate::mixed_pins`] posture): nothing calls this from `apply`,
/// from the load door, or from evaluation, and running it changes
/// nothing — the evaluation is read, never rebuilt (DS3 by
/// construction).
///
/// The connectedness check counts each `⊔`'s arrivals and the product: a
/// piece is a solid, and an internal void is boundary, not a piece, at
/// every tolerance row. Each is compared EXACTLY against what the document
/// states of it, and the finding sits at the earliest operation that builds
/// more. A count that is meant is said in the document,
/// `assert(solids(x) = n)`, and its finding is then quiet, naming the
/// assertion ([`CheckFinding::quiet`]). A body with a shell the door cannot
/// classify is its own typed finding ([`CheckEvidence::Escalated`] /
/// [`CheckEvidence::Unsupported`]), never a silent skip.
///
/// # Errors
///
/// [`ChecksError`] — an evaluation of another document, a counted body
/// without a value in `ev`, a band the tolerance cannot form, or a document
/// whose placements do not gather into a product for a resident that reads
/// one. These mean the checks could not run at all; a check that ran
/// and disagreed is a FINDING, not an error. [`ChecksError::Canceled`]
/// once `stop`'s token cancels the coincidence door, which `stop` holds
/// to its member budget.
// bounds: checks — 2026-08-29, the advisory-check registry: one registry body at one bound, its
// doors reading at_rest::LocalizeLane
pub fn run_checks<
    P: crate::program::ProfilePayload,
    T: at_rest::LocalizeLane + CertifiedBounds + topo::CertifiedPolicy,
>(
    doc: &Doc<P>,
    ev: &Evaluation<T>,
    cfg: &ChecksConfig,
    stop: &crate::Stop,
    tol: Tol,
) -> Result<ChecksReport, ChecksError> {
    // LAZY, and the laziness is the point: the gather is by far the
    // most expensive thing this door can do, and a configuration whose
    // enabled residents all read the evaluation has nothing to gather
    // FOR. Asking `needed_by` before gathering is also what keeps a
    // gather refusal from reaching a run no resident would have shown
    // it to.
    if !cfg.needs_a_subject() {
        return run_checks_on(doc, ev, Subject::not_needed(), cfg, stop, tol);
    }
    let subject = match product::product_recorded(doc, ev, tol) {
        Ok(ref gathered) => {
            return run_checks_on(doc, ev, Subject::Product(gathered), cfg, stop, tol);
        }
        Err(source) => Subject::refused(source),
    };
    run_checks_on(doc, ev, subject, cfg, stop, tol)
}

/// The registry over a subject the CALLER derived — the door
/// [`run_checks`] wraps, and the one a caller with a product in hand
/// uses so the document is gathered once.
///
/// Everything [`run_checks`] documents about what is checked, in what
/// order, and what a finding means holds here verbatim; the only
/// difference is where the subject came from.
///
/// **The pairing is checked HERE** (DI3), not inherited from a gather
/// this door does not run: `ev` must be an evaluation of `doc`, and a
/// [`Subject::Product`] must have been gathered from that same
/// document. Both go through [`crate::ident::mispaired`], the one
/// predicate that spells the comparison, before any resident runs —
/// because a resident reading `doc` against a foreign `ev` finds a value
/// for every node and reports about the wrong geometry.
///
/// # Errors
///
/// [`ChecksError::EvaluationOfAnotherDocument`] for a mispaired
/// argument; [`ChecksError::Placement`] and [`ChecksError::Band`], the
/// registry's own preconditions; and [`ChecksError::Product`] when an
/// enabled resident reads the subject and finds
/// [`Subject::Unavailable`] — after the residents that read no subject
/// have answered, so their refusals still come first; and
/// [`ChecksError::Canceled`] once `stop`'s token cancels the
/// coincidence door.
// bounds: checks — 2026-08-29, the advisory-check registry: one registry body at one bound, its
// doors reading at_rest::LocalizeLane
pub fn run_checks_on<
    P: crate::program::ProfilePayload,
    T: at_rest::LocalizeLane + CertifiedBounds + topo::CertifiedPolicy,
>(
    doc: &Doc<P>,
    ev: &Evaluation<T>,
    subject: Subject<'_, T>,
    cfg: &ChecksConfig,
    stop: &crate::Stop,
    tol: Tol,
) -> Result<ChecksReport, ChecksError> {
    let (mut report, door) = run_checks_at_rest_on(doc, ev, subject, cfg, tol)?;
    if let Some(job) = door {
        let kept = KeptProofs::default();
        report.settle(job.run(doc, stop, &kept).map_err(ChecksError::Canceled)?);
    }
    Ok(report)
}

/// **The registry with the coincidence door left to run at rest**:
/// what [`run_checks_on`] answers, except that the
/// `unproven-coincidence` check is [`ChecksReport::pending`] and its
/// door is handed back as a [`DoorJob`] for the caller to run off its
/// draw path. [`run_checks_on`] is this with the job run at once. A
/// frame that redraws on every edit takes this one: the door's replay
/// costs seconds on a filleted document, and the next edit cancels the
/// job ([`DoorJob::run`]). Where no row asks for the door, there is no
/// job and nothing is pending.
///
/// # Errors
///
/// As [`run_checks_on`].
// bounds: checks — 2026-08-29, the advisory-check registry: one registry body at one bound, its
// doors reading at_rest::LocalizeLane
pub fn run_checks_at_rest_on<
    P: crate::program::ProfilePayload,
    T: at_rest::LocalizeLane + CertifiedBounds + topo::CertifiedPolicy,
>(
    doc: &Doc<P>,
    ev: &Evaluation<T>,
    subject: Subject<'_, T>,
    cfg: &ChecksConfig,
    tol: Tol,
) -> Result<(ChecksReport, Option<DoorJob>), ChecksError> {
    let pairing = |found| crate::ident::mispaired(doc.id(), found).map(ChecksError::from);
    if let Some(refusal) = pairing(ev.document) {
        return Err(refusal);
    }
    if let Subject::Product(gathered) = &subject
        && let Some(refusal) = pairing(gathered.document)
    {
        return Err(refusal);
    }
    let mut report = ChecksReport {
        document: doc.id(),
        findings: Vec::new(),
        skipped: Vec::new(),
        pending: Vec::new(),
    };
    if cfg.severity(CheckId::Connectedness) == Severity::Off {
        report.skipped.push(CheckId::Connectedness);
    } else {
        report.findings.extend(pieces::connectedness(doc, ev, tol)?);
    }
    if cfg.severity(CheckId::Unused) == Severity::Off {
        report.skipped.push(CheckId::Unused);
    } else {
        unused(doc, &mut report);
    }
    let mut door = None;
    if cfg.severity(CheckId::UnprovenCoincidence) == Severity::Off {
        report.skipped.push(CheckId::UnprovenCoincidence);
    } else if let Subject::Unavailable { refusal } = &subject {
        // The at-rest rows ride the product: a mated pair's, and every
        // contact between two copies, so a document whose product did
        // not gather has rows nobody can read.
        return Err(ChecksError::Product {
            refusal: refusal.clone(),
        });
    } else {
        let rows = door_rows(doc, ev, &subject, tol);
        let carried = carried_coincidences(ev);
        if !rows.is_empty() || !carried.is_empty() {
            report.pending.push(CheckId::UnprovenCoincidence);
            door = Some(DoorJob {
                document: doc.id(),
                rows,
                carried,
                resolver: ev.parts_as_read(),
                tol,
                at: report.findings.len(),
                standing: 0,
            });
        }
    }
    if cfg.severity(CheckId::AtRest) == Severity::Off {
        report.skipped.push(CheckId::AtRest);
    } else if let Subject::Unavailable { refusal } = &subject {
        // The resident is on and there is no subject: the registry
        // could not run, and the refusal carried here is the one it
        // could not run over.
        return Err(ChecksError::Product {
            refusal: refusal.clone(),
        });
    } else {
        at_rest(doc, ev, &subject, tol, &mut report);
    }
    Ok((report, door))
}

/// **The coincidence door, split off a report to run at rest**
/// ([`run_checks_at_rest_on`]): the rows it owes an answer about, named
/// in the document the report was taken of, and those its parts owe
/// their own doors, each named in its part's ids and judged over that
/// part's pinned document.
#[derive(Clone, Debug)]
pub struct DoorJob {
    document: crate::DocumentId,
    rows: Vec<DoorRows>,
    /// The rows its parts owe their own doors, each once per part row,
    /// in its part's ids.
    carried: Vec<at_rest::CarriedCoincidenceRows>,
    /// The parts the report's evaluation read
    /// ([`Evaluation::parts_as_read`]), so the replay builds the same
    /// ones whatever has become of their files.
    resolver: Option<std::sync::Arc<dyn crate::part::PartResolver>>,
    tol: Tol,
    /// Where its findings go among the report's.
    at: usize,
    /// How many of its findings stand there already
    /// ([`Self::settle_kept`]).
    standing: usize,
}

impl DoorJob {
    /// **Settles into `report`, the one the job was split from, every row
    /// set `kept` answers whole**, proving nothing, and answers whether
    /// that is every one: the check then pends no more, and there is
    /// nothing to run. Otherwise it goes on pending beside the findings
    /// that stand, and [`Self::run`]'s answer takes their place.
    ///
    /// A finding names a row set's unproven rows together, so a set with a
    /// row still to prove says nothing yet. `stop` is the one the job
    /// would be run under: an answer is kept for its member budget.
    ///
    /// # Panics
    ///
    /// When `doc` is not the document the report was taken of, or the
    /// report does not pend on the job.
    pub fn settle_kept<P: crate::program::ProfilePayload>(
        &mut self,
        doc: &Doc<P>,
        stop: &crate::Stop,
        kept: &KeptProofs,
        report: &mut ChecksReport,
    ) -> bool {
        crate::spoken::assert_taken_of("this door job", self.document, doc);
        report.pends_on(self.document);
        let mut whole = true;
        let findings = self
            .findings(doc, |ask| {
                let kept = ask.already(self.tol, stop, kept);
                whole &= kept.iter().flatten().all(Option::is_some);
                Ok(kept
                    .into_iter()
                    .map(|proofs| proofs.into_iter().collect())
                    .collect())
            })
            .unwrap_or_else(|crate::coincide::Canceled| {
                unreachable!("what is kept is read and not canceled")
            });
        let now = findings.len();
        report
            .findings
            .splice(self.at..self.at + self.standing, findings);
        self.standing = now;
        if whole {
            report
                .pending
                .retain(|check| *check != CheckId::UnprovenCoincidence);
        }
        whole
    }

    /// **Runs the door** over the job's rows in `doc`: the findings to
    /// settle into the report it was split from
    /// ([`ChecksReport::settle`]). Each answer `kept` holds is given
    /// again, and each one proved is kept there
    /// ([`crate::coincide::prove_keeping`]); an empty store answers the
    /// same.
    ///
    /// # Errors
    ///
    /// [`crate::coincide::Canceled`] once `stop`'s token is canceled:
    /// the replay checks it between nodes and a family's members, and
    /// the door between the margins it discharges. What was answered
    /// before is kept. Each row's replay is held to `stop`'s member
    /// budget.
    ///
    /// # Panics
    ///
    /// When `doc` is not the document the report was taken of.
    pub fn run<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
        stop: &crate::Stop,
        kept: &KeptProofs,
    ) -> Result<DoorFindings, crate::coincide::Canceled> {
        crate::spoken::assert_taken_of("this door job", self.document, doc);
        let findings = self.findings(doc, |ask| {
            let proofs = ask.prove(self.tol, stop, kept)?;
            Ok(proofs.into_iter().map(Some).collect())
        })?;
        Ok(DoorFindings {
            document: self.document,
            at: self.at,
            standing: self.standing,
            findings,
        })
    }

    /// The findings of the job's row sets, in `doc` and then in its parts,
    /// each set's rows answered by `answer`: `None` for a set not answered
    /// whole, which has none yet.
    fn findings<P: crate::program::ProfilePayload>(
        &self,
        doc: &Doc<P>,
        mut answer: impl FnMut(&dyn AskDoor) -> Result<Answered, crate::coincide::Canceled>,
    ) -> Result<Vec<CheckFinding>, crate::coincide::Canceled> {
        let resolver = self.resolver.as_ref();
        let mut findings = door_findings(doc, &self.rows, resolver, &mut answer)?;
        for part in &self.carried {
            let own = door_findings(
                &**part.rows.doc.get(),
                &part.rows.sets,
                resolver,
                &mut answer,
            )?;
            findings.extend(own.into_iter().map(|finding| CheckFinding {
                check: CheckId::UnprovenCoincidence,
                subject: FindingSubject::Node(part.route.through),
                quiet: finding.quiet,
                evidence: CheckEvidence::CarriedCoincidence {
                    finding: Box::new(at_rest::CarriedCoincidence {
                        route: part.route.clone(),
                        pin: part.pin,
                        finding,
                        doc: part.rows.doc.clone(),
                    }),
                },
            }));
        }
        Ok(findings)
    }
}

/// Each row set's proofs, in its rows' order, `None` for one not answered
/// whole.
type Answered = Vec<Option<Vec<crate::coincide::Proof>>>;

/// **One document's rows, put to the door**: the job's own document's, or
/// a part's, whose payload is another type.
trait AskDoor {
    /// [`crate::coincide::prove_keeping`].
    fn prove(
        &self,
        tol: Tol,
        stop: &crate::Stop,
        kept: &KeptProofs,
    ) -> Result<Vec<Vec<crate::coincide::Proof>>, crate::coincide::Canceled>;

    /// [`crate::coincide::proved_already`].
    fn already(
        &self,
        tol: Tol,
        stop: &crate::Stop,
        kept: &KeptProofs,
    ) -> Vec<Vec<Option<crate::coincide::Proof>>>;
}

/// The rows of `doc` the door is asked about ([`AskDoor`]).
struct Asked<'a, P> {
    doc: &'a Doc<P>,
    nodes: Vec<(RecipeNodeId, &'a [crate::coincide::NamedCoincidence])>,
    resolver: Option<&'a std::sync::Arc<dyn crate::part::PartResolver>>,
}

impl<P: crate::program::ProfilePayload> AskDoor for Asked<'_, P> {
    fn prove(
        &self,
        tol: Tol,
        stop: &crate::Stop,
        kept: &KeptProofs,
    ) -> Result<Vec<Vec<crate::coincide::Proof>>, crate::coincide::Canceled> {
        crate::coincide::prove_keeping(self.doc, &self.nodes, self.resolver, tol, stop, kept)
    }

    fn already(
        &self,
        tol: Tol,
        stop: &crate::Stop,
        kept: &KeptProofs,
    ) -> Vec<Vec<Option<crate::coincide::Proof>>> {
        crate::coincide::proved_already(self.doc, &self.nodes, self.resolver, tol, stop, kept)
    }
}

/// **A [`DoorJob`]'s answer**, to settle into its report
/// ([`ChecksReport::settle`]).
#[derive(Clone, Debug, PartialEq)]
pub struct DoorFindings {
    document: crate::DocumentId,
    at: usize,
    /// How many of the report's findings they take the place of.
    standing: usize,
    findings: Vec<CheckFinding>,
}

/// One row set: the subject its findings are reported against, the
/// node whose decision the door proves it at, and its rows in decision
/// order.
pub(crate) type DoorRows = (FindingSubject, RecipeNodeId, Vec<DoorRow>);

/// **One row the door is asked about**, with what the row half of
/// the quieting rule says of it in the evaluation that decided it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DoorRow {
    /// The row.
    pub row: crate::coincide::NamedCoincidence,
    /// The assertion that quiets it ([`at_rest::quiet_row`]), if one
    /// does.
    pub quiet: Option<RecipeNodeId>,
    /// The assertion that would ([`at_rest::quieting`]).
    pub quieting: Option<quieting::Quieting>,
}

/// **The rows the `unproven-coincidence` resident asks the door
/// about** (D10): every evaluated node's rows but a door's census's,
/// in evaluation order then decision order, then the at-rest census's
/// rows (a door's among them, read off its value) on the gathered
/// product and on each other `⊔` it carries
/// ([`crate::Product::assembles`]), in their order; each
/// under the subject it is reported against — the node that decided it,
/// or the two copies the census found in contact, asked at the first
/// copy's [`at_rest::CopyRef::node`]. Every row of this document's
/// cells, a node's or an at-rest one, is quiet under the row half of
/// the quieting rule ([`at_rest::quiet_row`]), read here, where the
/// evaluation that decided it is in hand. A row between a part's pieces
/// ([`FindingSubject::through_a_part`]) is spelled in the part's document, where no
/// assertion of this one reads its cells: nothing quiets it, and no
/// assertion is offered.
pub(crate) fn door_rows<
    P: crate::program::ProfilePayload,
    T: crate::mate::SolveScalar + AtRestPolicy,
>(
    doc: &Doc<P>,
    ev: &Evaluation<T>,
    subject: &Subject<'_, T>,
    tol: Tol,
) -> Vec<DoorRows> {
    // The rows of the `⊔`s the at-rest check reads (`at_rest`): the
    // product's and each other `⊔`'s, or, with no world product, every
    // `⊔`'s, gathered here as the at-rest check gathers them, so the two
    // residents read one census.
    let elsewhere;
    let (world, assembles): (&[at_rest::AtRestRow], &[product::AssembleGather<T>]) = match subject {
        Subject::Product(gathered) => (&gathered.coincidences, &gathered.assembles),
        Subject::EmptyProduct => {
            elsewhere = product::assemble_gathers(doc, ev, tol, None);
            (&[], &elsewhere)
        }
        Subject::Unavailable { .. } => (&[], &[]),
    };
    let at_rest: Vec<&at_rest::AtRestRow> = world
        .iter()
        .chain(
            assembles
                .iter()
                .filter_map(|assemble| assemble.gather.as_ref().ok())
                .flat_map(|assemble| assemble.coincidences.iter()),
        )
        .collect();
    let judged = |row: &crate::coincide::NamedCoincidence| DoorRow {
        row: row.clone(),
        quiet: at_rest::quiet_row(doc, ev, row, tol),
        quieting: at_rest::quieting(doc, ev, row, tol),
    };
    // A door's census rows are on its value too; they are asked once,
    // against their two copies, off the gather that reads them there.
    let own =
        |row: &&crate::coincide::NamedCoincidence| row.site != topo::DecisionSite::CensusAtRest;
    ev.order
        .iter()
        .filter_map(|&node| {
            ev.stand(node)
                .ok()
                .map(crate::eval::Stand::coincidences)
                .map(|coincidences| {
                    (
                        node,
                        coincidences
                            .iter()
                            .filter(own)
                            .map(judged)
                            .collect::<Vec<_>>(),
                    )
                })
        })
        .filter(|(_, rows)| !rows.is_empty())
        .map(|(node, rows)| (FindingSubject::Node(node), node, rows))
        .chain(at_rest.into_iter().map(|r| {
            let (a, b) = r.copies;
            let subject = FindingSubject::Copies { a, b };
            let asked = match subject.through_a_part() {
                Some(_) => DoorRow {
                    row: r.row.clone(),
                    quiet: None,
                    quieting: None,
                },
                None => judged(&r.row),
            };
            (subject, a.node, vec![asked])
        }))
        .collect()
}

/// **A row between a part's pieces, as the door leaves it**: its cells
/// are spelled in the part's document, which neither the walk nor the
/// replay enters, so it is unproven through the part
/// ([`crate::coincide::Unreplayed::ThroughAPart`]).
fn left_in_a_part(
    row: &crate::coincide::NamedCoincidence,
    instance: RecipeNodeId,
) -> crate::coincide::Proof {
    crate::coincide::Proof::Unproven {
        residual: crate::coincide::Residual {
            constructions: row
                .cells
                .iter()
                .map(|_| Err(crate::coincide::Unwalked::InAPart(instance)))
                .collect(),
            replay: crate::coincide::Unreplayed::ThroughAPart,
            axes: None,
            untried: Vec::new(),
        },
        recourse: crate::coincide::Recourse::Assert,
    }
}

/// **The rows `ev`'s parts owe their own doors**: every evaluated
/// value's carried rows, in evaluation order, each once per part row
/// ([`at_rest::once_per_part_row`]), so a part placed twice, or an
/// instance and its placements, ask once, by the first route.
pub(crate) fn carried_coincidences<T: topo::AtRestPolicy + Decide>(
    ev: &Evaluation<T>,
) -> Vec<at_rest::CarriedCoincidenceRows> {
    let mut rows = Vec::new();
    for carry in ev
        .order
        .iter()
        .filter_map(|&node| ev.stand(node).ok().map(crate::eval::Stand::carry))
    {
        at_rest::once_per_part_row(&mut rows, carry.findings.coincidences.iter().cloned());
    }
    rows
}

/// The `unproven-coincidence` resident's findings: each row the door
/// leaves unproven, reported against its row set's subject; none of a set
/// `answer` does not answer whole.
fn door_findings<P: crate::program::ProfilePayload>(
    doc: &Doc<P>,
    rows: &[DoorRows],
    resolver: Option<&std::sync::Arc<dyn crate::part::PartResolver>>,
    answer: &mut impl FnMut(&dyn AskDoor) -> Result<Answered, crate::coincide::Canceled>,
) -> Result<Vec<CheckFinding>, crate::coincide::Canceled> {
    let named: Vec<Vec<crate::coincide::NamedCoincidence>> = rows
        .iter()
        .map(|(_, _, rows)| rows.iter().map(|asked| asked.row.clone()).collect())
        .collect();
    // A part's rows are left as they stand; the door proves the rest.
    let nodes: Vec<(RecipeNodeId, &[crate::coincide::NamedCoincidence])> = rows
        .iter()
        .zip(&named)
        .filter(|((subject, _, _), _)| subject.through_a_part().is_none())
        .map(|((_, node, _), rows)| (*node, &rows[..]))
        .collect();
    let asked = Asked {
        doc,
        nodes,
        resolver,
    };
    let mut proved = answer(&asked)?.into_iter();
    let proofs: Answered = rows
        .iter()
        .map(|(subject, _, rows)| match subject.through_a_part() {
            Some(instance) => Some(
                rows.iter()
                    .map(|asked| left_in_a_part(&asked.row, instance))
                    .collect(),
            ),
            None => proved
                .next()
                .unwrap_or_else(|| unreachable!("the door answers each row set it is handed")),
        })
        .collect();
    let mut findings: Vec<CheckFinding> = Vec::new();
    for ((subject, _, rows), proofs) in rows.iter().zip(proofs) {
        let Some(proofs) = proofs else { continue };
        let unproven: Vec<_> = rows
            .iter()
            .zip(proofs)
            .filter_map(|(asked, proof)| match proof {
                crate::coincide::Proof::Unproven { residual, recourse } => {
                    Some((&asked.row, residual, recourse, asked))
                }
                crate::coincide::Proof::Structural(_) => None,
            })
            .collect();
        // Each fold row's parent: of the unproven judged rows decided at
        // its point, the least by statement, so the choice does not
        // follow the order the rows were decided in.
        fn statement(
            r: &crate::coincide::NamedCoincidence,
        ) -> (
            Vec<&crate::coincide::NamedCell>,
            topo::Relation,
            topo::DecisionSite,
        ) {
            let mut cells: Vec<&crate::coincide::NamedCell> = r.cells.iter().collect();
            cells.sort();
            (cells, r.relation, r.site)
        }
        let parent = |row: &crate::coincide::NamedCoincidence| {
            unproven
                .iter()
                .enumerate()
                .filter(|(_, (j, _, _, _))| {
                    matches!(j.origin, crate::coincide::RowOrigin::Judged { .. })
                        && j.at_one_vertex(row)
                })
                .min_by(|(i, (a, _, _, _)), (k, (b, _, _, _))| {
                    statement(a).cmp(&statement(b)).then(i.cmp(k))
                })
                .map(|(i, _)| i)
        };
        let parents: Vec<Option<usize>> = unproven
            .iter()
            .map(|(row, _, _, _)| match row.origin {
                crate::coincide::RowOrigin::Fold { .. } => parent(row),
                _ => None,
            })
            .collect();
        let mut at: Vec<Option<usize>> = vec![None; unproven.len()];
        for (i, (row, residual, recourse, asked)) in unproven.iter().enumerate() {
            if parents[i].is_some() {
                continue;
            }
            at[i] = Some(findings.len());
            findings.push(CheckFinding {
                check: CheckId::UnprovenCoincidence,
                subject: subject.clone(),
                evidence: CheckEvidence::UnprovenCoincidence {
                    row: Box::new((*row).clone()),
                    residual: Box::new(residual.clone()),
                    recourse: recourse.clone(),
                    restated: Vec::new(),
                    quieting: asked.quieting.clone(),
                },
                quiet: asked.quiet,
            });
        }
        for (i, (row, residual, recourse, _)) in unproven.iter().enumerate() {
            let Some(p) = parents[i] else { continue };
            let Some(CheckEvidence::UnprovenCoincidence { restated, .. }) = at[p]
                .and_then(|f| findings.get_mut(f))
                .map(|f| &mut f.evidence)
            else {
                unreachable!("a fold row's parent is a judged row reported as its own finding")
            };
            restated.push(((*row).clone(), residual.clone(), recourse.clone()));
        }
    }
    Ok(findings)
}

/// The `unused` check: [`Doc::unused`]'s tips, its operations then its
/// variables, each operation with the outputs the person named, which
/// its finding speaks for. A part's are the part's, and none is
/// carried here.
fn unused<P: crate::program::ProfilePayload>(doc: &Doc<P>, report: &mut ChecksReport) {
    let tips = doc.unused();
    let operations = tips.operations.into_iter().map(|node| {
        let named = doc
            .outputs(node)
            .into_iter()
            .filter(|var| doc.var_name(*var).is_some())
            .collect();
        (FindingSubject::Node(node), named)
    });
    let vars = (tips.vars.into_iter()).map(|var| (FindingSubject::Var(var), Vec::new()));
    report
        .findings
        .extend(operations.chain(vars).map(|(subject, named)| CheckFinding {
            check: CheckId::Unused,
            subject,
            evidence: CheckEvidence::Unused { named },
            quiet: None,
        }));
}

/// **The at-rest resident's pass** (D10 `[assertions]`): each census at
/// rest as the gather kept it, the product's first and then each `⊔` the
/// product does not read ([`crate::Product::assembles`]), in document
/// order. Each reports, under its `⊔`, its interference findings and
/// what it could not look at ([`at_rest::reading`]), then the findings
/// its parts carried up, each part row once across the whole report. A
/// `⊔` whose operands did not gather is one could-not-look finding. A
/// world with no body reports every `⊔` beside it all the same.
///
/// It runs no census and no predicate of its own: the census ran once,
/// in the gather, and this reads it.
fn at_rest<P: crate::program::ProfilePayload, T: at_rest::LocalizeLane>(
    doc: &Doc<P>,
    ev: &Evaluation<T>,
    subject: &Subject<'_, T>,
    tol: Tol,
    report: &mut ChecksReport,
) {
    let elsewhere;
    let (world, assembles) = match subject {
        Subject::Product(gathered) => (
            doc.product().map(|read| (read, &**gathered)),
            &gathered.assembles[..],
        ),
        Subject::EmptyProduct => {
            elsewhere = product::assemble_gathers(doc, ev, tol, None);
            (None, &elsewhere[..])
        }
        Subject::Unavailable { .. } => return,
    };
    let mut carried_interference: Vec<at_rest::CarriedInterference> = Vec::new();
    let mut carried_at_rest: Vec<at_rest::CarriedAtRestFinding> = Vec::new();
    let finding = |read, evidence, quiet| CheckFinding {
        check: CheckId::AtRest,
        subject: FindingSubject::Census { read },
        evidence,
        quiet,
    };
    let gathers = world
        .map(|(read, product)| (read, Ok(product)))
        .into_iter()
        .chain(
            assembles
                .iter()
                .map(|a| (a.var, a.gather.as_ref().map(|p| &**p))),
        );
    for (read, gather) in gathers {
        let product = match gather {
            Ok(product) => product,
            Err(refusal) if refusal.kind().means_no_body() => continue,
            Err(refusal) => {
                let evidence = at_rest::AtRestEvidence::NotGathered(refusal.clone());
                report
                    .findings
                    .push(finding(read, CheckEvidence::AtRest { evidence }, None));
                continue;
            }
        };
        let reading = at_rest::reading(doc, product, tol);
        for interference in reading.interference {
            let quiet = interference.quiet;
            let evidence = CheckEvidence::Interference {
                finding: Box::new(interference),
            };
            report.findings.push(finding(read, evidence, quiet));
        }
        for evidence in reading.could_not_look {
            report
                .findings
                .push(finding(read, CheckEvidence::AtRest { evidence }, None));
        }
        let earlier = carried_interference.len();
        at_rest::once_per_part_row(
            &mut carried_interference,
            product.carried_interference.iter().cloned(),
        );
        for row in &carried_interference[earlier..] {
            let quiet = row.finding.quiet;
            let evidence = CheckEvidence::CarriedInterference {
                finding: Box::new(row.clone()),
            };
            report.findings.push(finding(read, evidence, quiet));
        }
        let earlier = carried_at_rest.len();
        at_rest::once_per_part_row(
            &mut carried_at_rest,
            product.carried_at_rest.iter().cloned(),
        );
        for row in &carried_at_rest[earlier..] {
            let evidence = at_rest::AtRestEvidence::Carried(Box::new(row.clone()));
            report
                .findings
                .push(finding(read, CheckEvidence::AtRest { evidence }, None));
        }
    }
}

/// **The body a finding is about** ([`FindingSubject::Output`]): what the
/// operation's output `read` holds in this evaluation of `doc`, the
/// member `member` of it where that is a family, AND the declared contact
/// records that body carries. `None` where the operation has no value,
/// or holds no body there.
///
/// The two halves travel TOGETHER because a body without its
/// declarations is a different subject from the one the check flagged.
/// A body's records ride its value's carry ([`crate::Carry::contacts`]):
/// a boolean's own, an instance's carried D-1 declarations, each member's
/// of a family its own; [`product::sources_of`] builds the pair, and
/// this door hands the whole pair on rather than dropping half of it.
/// Splitting them again downstream re-opens the failure
/// this signature closes: a subject that IS a declared boolean result
/// reporting its own certified seam as an UNRECORDED contact under the
/// tier-3′ gate, while the identical body read through its value
/// passes. (That direction fails loud, never silently — an absent
/// record set can only make the gate refuse — but a loud wrong answer
/// is still a wrong answer.)
///
/// A caller wanting only the body says so with a `.map(|(body, _)| …)`
/// at its own site, where dropping the records is a visible decision
/// rather than this door's silent narrowing.
pub fn subject_body<P, T: topo::AtRestPolicy + Decide>(
    doc: &Doc<P>,
    ev: &Evaluation<T>,
    read: crate::VarId,
    member: &[u32],
) -> Option<(crate::eval::Framed<T>, Arc<ContactRecords>)> {
    let (node, port) = doc.defined_by(read)?;
    let value = match ev.stand(node).ok()? {
        crate::eval::Stand::Family(family) => family.members.at(member)?,
        crate::eval::Stand::Value(value) if member.is_empty() => value,
        crate::eval::Stand::Value(_) => return None,
    };
    product::sources_of(value)?
        .into_iter()
        .find(|(ix, _, _, _)| *ix == u32::from(port))
        .map(|(_, body, contacts, _)| (body, contacts))
}

/// The ONE refusing path of the registry: refuses iff `report` carries
/// a loud finding whose check `cfg` sets to [`Severity::Error`]. The
/// caller chooses where to gate — this module never does. A quiet
/// finding ([`CheckFinding::quiet`]) never refuses, and neither does a
/// finding outside what the document can yet say
/// ([`CheckEvidence::never_refuses`]), at any severity (DS6).
///
/// Consumes a FINISHED report (DS3: enforcement is a read over
/// findings; it evaluates nothing and can change nothing). `Warn`
/// findings pass; a report whose findings are all `Warn`-severity is
/// `Ok(())` with the findings still in the report for the caller to
/// render.
///
/// # Errors
///
/// [`CheckRefusal`], carrying every refusing finding in report order.
pub fn enforce_checks(report: &ChecksReport, cfg: &ChecksConfig) -> Result<(), CheckRefusal> {
    let findings: Vec<CheckFinding> = report
        .findings
        .iter()
        .filter(|finding| {
            cfg.severity(finding.check) == Severity::Error
                && finding.is_loud()
                && !finding.evidence.never_refuses()
        })
        .cloned()
        .collect();
    if findings.is_empty() {
        Ok(())
    } else {
        Err(CheckRefusal {
            document: report.document,
            findings,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{CheckEvidence, RecipeNodeId, Subject};

    /// A stand-in finding, told apart by its count.
    fn finding(check: super::CheckId, count: u32) -> super::CheckFinding {
        super::CheckFinding {
            check,
            subject: super::FindingSubject::Node(RecipeNodeId::new(0, 7)),
            evidence: CheckEvidence::Connectedness {
                actual: count + 1,
                expected: count,
                answer: super::PiecesAnswer::Assert(super::quieting::Quieting::pieces(
                    super::quieting::CountedBody {
                        read: crate::VarId::WORLD,
                        member: Vec::new(),
                    },
                    count + 1,
                )),
            },
            quiet: None,
        }
    }

    /// INVARIANT: a door job's findings settle where the synchronous
    /// run puts them, after the residents before the door and before
    /// those after it, and the check stops pending. Reds if `settle`
    /// appends rather than splices.
    #[test]
    fn a_door_job_settles_its_findings_in_the_doors_place() {
        use super::CheckId::{AtRest, Connectedness, UnprovenCoincidence};
        let document = crate::DocumentId(1);
        let mut report = super::ChecksReport {
            document,
            findings: vec![finding(Connectedness, 1), finding(AtRest, 3)],
            skipped: Vec::new(),
            pending: vec![UnprovenCoincidence],
        };
        report.settle(super::DoorFindings {
            document,
            standing: 0,
            at: 1,
            findings: vec![finding(UnprovenCoincidence, 2)],
        });
        assert!(report.pending.is_empty());
        assert_eq!(
            report.findings,
            [
                finding(Connectedness, 1),
                finding(UnprovenCoincidence, 2),
                finding(AtRest, 3)
            ]
        );
    }

    /// The variant name `Debug` opens with.
    fn variant_of(debug: &str) -> String {
        debug
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect()
    }

    /// INVARIANT: the subject door's unavailable arm carries the gather
    /// refusal it was handed, whole, so the checks door can forward it
    /// for the frame holding the document to say.
    ///
    /// The refusal below is reachable: a product whose body was
    /// deleted gathers into `ProductError::StrandedProduct`.
    #[test]
    fn the_subject_door_carries_the_gather_refusal_it_saw() {
        let refusal = || crate::ProductError::StrandedProduct {
            read: crate::VarId::new(0, 7),
        };
        let subject: Subject<'_, f64> = Subject::refused(refusal());
        let Subject::Unavailable {
            refusal: Some(carried),
        } = &subject
        else {
            panic!("the arm this row is about: {subject:?}");
        };
        assert_eq!(
            format!("{:?}", carried.error()),
            format!("{:?}", refusal()),
            "the refusal crosses whole"
        );
        assert_eq!(
            format!("{:?}", carried.kind()),
            variant_of(&format!("{:?}", refusal())),
            "and its class is the arm the error is"
        );
    }

    /// A door handed a subject that was never taken, with a check on
    /// that reads one, says so and says what to pass.
    #[test]
    fn a_subject_never_taken_refuses_in_its_own_words() {
        assert_eq!(
            super::ChecksError::Product { refusal: None }.to_string(),
            "checks: an enabled check reads the document's product, and none was taken. \
             Recourse: pass the gathered product as the subject"
        );
    }

    /// INVARIANT: the subject door ROUTES the refusal it is handed.
    /// The one class [`product::ProductErrorKind::means_no_body`]
    /// reads as an ABSENCE — `ProductError::EmptyProduct`, a document
    /// whose world holds nothing — becomes [`Subject::EmptyProduct`];
    /// every other class becomes [`Subject::Unavailable`].
    ///
    /// That arm is the one refusal that must not go through the
    /// unavailable door: a merely empty document routed there makes
    /// every enabled subject-reading resident refuse
    /// [`ChecksError::Product`] over a document where nothing has gone
    /// wrong. The routing lives in the door precisely so no caller
    /// has to remember it.
    ///
    /// **Which arm is which is not written down on the left.** The arm
    /// the door picks is compared against what the CLASSIFICATION says
    /// of the same error, so a door that stopped reading it reds here
    /// while a re-classification moves both sides together — and the
    /// set of classes that read as an absence is pinned where it is
    /// stated, at `product`'s `exactly_one_arm_reads_as_no_body`.
    #[test]
    fn the_subject_door_routes_an_absence_away_from_the_unavailable_arm() {
        for refusal in [
            crate::ProductError::EmptyProduct,
            crate::ProductError::Read(crate::NodeStanding::Poisoned {
                node: RecipeNodeId::new(0, 7),
                through: RecipeNodeId::new(0, 2),
            }),
        ] {
            let absence = refusal.kind().means_no_body();
            let shown = format!("{refusal:?}");
            let subject: Subject<'_, f64> = Subject::refused(refusal);
            assert_eq!(
                matches!(subject, Subject::EmptyProduct),
                absence,
                "{shown}: the door's arm must follow the classification"
            );
            assert_eq!(
                matches!(subject, Subject::Unavailable { .. }),
                !absence,
                "{shown}: and the arm it is NOT is the refusing one"
            );
        }
    }

    /// INVARIANT: a subject that is absent because nothing ASKED for
    /// one carries no class — `None` is the honest answer where there
    /// is no refusal, never a kind minted to fill the field.
    #[test]
    fn a_subject_no_resident_asked_for_carries_no_refusal_class() {
        let subject: Subject<'_, f64> = Subject::not_needed();
        assert!(
            matches!(subject, Subject::Unavailable { refusal: None }),
            "{subject:?}"
        );
    }

    /// INVARIANT: a could-not-look finding never refuses, at any
    /// severity, and a quiet finding never refuses either; a loud one at
    /// `Error` does. Reds if `enforce_checks` reads severity alone.
    #[test]
    fn only_a_loud_judged_finding_refuses() {
        let document = crate::DocumentId(1);
        let at = |evidence, quiet| super::CheckFinding {
            check: super::CheckId::AtRest,
            subject: super::FindingSubject::Census {
                read: crate::VarId::WORLD,
            },
            evidence,
            quiet,
        };
        let malformed = || CheckEvidence::AtRest {
            evidence: super::at_rest::AtRestEvidence::Malformed(
                topo::ValidationError::UncertifiableSurface {
                    face: topo::FaceKey::default(),
                },
            ),
        };
        let report = |findings| super::ChecksReport {
            document,
            findings,
            skipped: Vec::new(),
            pending: Vec::new(),
        };
        let error = super::ChecksConfig {
            at_rest: super::Severity::Error,
            ..super::ChecksConfig::default()
        };
        let could_not_look = report(vec![at(malformed(), None)]);
        assert!(super::enforce_checks(&could_not_look, &error).is_ok());
        let loud = report(vec![finding(super::CheckId::AtRest, 2)]);
        assert!(super::enforce_checks(&loud, &error).is_err());
        let mut quiet = finding(super::CheckId::AtRest, 2);
        quiet.quiet = Some(RecipeNodeId::new(0, 1));
        assert!(super::enforce_checks(&report(vec![quiet]), &error).is_ok());
    }
}
