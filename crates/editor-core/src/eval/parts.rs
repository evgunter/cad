//! The instantiated parts an evaluation reads (ASM-2A D-3).
//!
//! A2 says evaluation MATERIALIZES: an instantiate node evaluates the
//! document it pins and takes that document's A10 product. N instances
//! of one part must not evaluate it N times, so each evaluation enters
//! every part it instantiates once, into one table its nodes read, and
//! carries the successful rows to the run that names it as its prior.
//!
//! # Three hash vocabularies, deliberately not unified
//!
//! The key here is `(DocRef, ambient ε)` — the reference's own pin plus
//! the tolerance every predicate below it decided at. It is NOT the
//! [`crate::eval::ContentKey`] memo key (a process-internal FNV digest
//! over resolved slot values, deliberately not collision-resistant),
//! and it is NOT the [`crate::ident::ContentPin`] itself (a SHA-256 of
//! authored canonical bytes, which says nothing about the tolerance an
//! evaluation ran at). Each answers a different question, and unifying
//! any two would answer one of them wrongly.
//!
//! # A part is entered before any instance of it evaluates
//!
//! At every depth, a node reads its parts from a [`Reached`] table, by
//! `&`: a place for each part, filled once, before any node that reads
//! it runs. Nothing evaluates a part on a miss; a miss is the typed
//! kernel defect [`PartFault::NotEntered`], an ask that escaped
//! [`instantiated`], the one census of the asks.
//!
//! At the top each distinct part is a step of the run beside its nodes
//! ([`PartStore::enter`]), read by every instance of it and so by
//! whatever reads one: a node that reads no instance does not wait for
//! it. In the serial order the parts stand ahead of every node, in the
//! order of their first instances, so their `probe` samples lead every
//! node's whatever was built first, and each is evaluated under a
//! shielding verdict bracket, so its decisions land on no node.
//!
//! The run's admission comes before any of it, and builds nothing: it
//! charges every instance the cost of building its part against the
//! run's member budget ([`super::EvalOptions::member_budget`],
//! [`PartStore::charge`]: the descent below, walked with nothing built,
//! charged at every build the descent makes), and only the parts of the
//! instances it admitted are entered. Each successful row is
//! carried on the [`super::Evaluation`] ([`Carried`]) and reused by the
//! run that names that evaluation as its prior — the node memo's
//! argument: the pin says which content (A4), and the same content at
//! the same ε evaluates to the same product (D9). So an unchanged
//! assembly, or one whose edit moved only a pose, evaluates no part. A
//! faulted row is not carried: the next run asks again.
//!
//! # The descent runs on the heap
//!
//! Below the top, the descent is bottom-up on an explicit stack
//! (`PartStore::resolve_and_evaluate`): a referenced document is
//! evaluated once every part it instantiates has its row, and its
//! table starts with those rows. So one nested evaluation is on the
//! thread's stack at a time, how deep an assembly nests costs heap and
//! never stack, and every depth either evaluates or refuses typed.
//!
//! **Below the top, every part a document instantiates is evaluated,
//! whether or not its instance asks** (at the top, every instance the
//! admission admitted). The instance that declines to ask is one whose
//! placement refused (a mate fault), or a memo hit; its part's row,
//! failed or not, reaches no node, product or refusal. What it does
//! reach is what counts or records work as it happens:
//! `part_evaluations` counts it, and a shape report, a symbolic
//! session's counts or a sample sink installed around the evaluation
//! sees its decisions — and sees every nested document's decisions
//! bottom-up, a part's before its instantiator's.
//!
//! # Cycles are decided, not waited out
//!
//! The descent also carries its CHAIN — the references each document
//! on it was reached through. A reference already in the chain is
//! a cycle by A4's own rule (same id, same pin ⇒ same content), so it
//! refuses immediately, NAMING the loop, and that check runs before
//! the depth check, so a loop that closes at [`MAX_DEPTH`] is still
//! named as a loop.

use crate::say;
use crate::sentence;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, OnceLock};

use geom_core::Decide;

use crate::ProfileDoc;
use crate::checks::at_rest::PartRow;
use crate::ident::DocRef;
use crate::names::NameTable;
use crate::node::RecipeNodeId;
use crate::part::{PartResolver, ResolveFault};
use crate::sentence::{PASS_A_RESOLVER, Recourse};
use crate::spoken::{HeldNodes, Say, Speaker};
use geom_core::Tol;

/// **How deep an assembly may nest**: a document `MAX_DEPTH` documents
/// below the top evaluates, and one more refuses with
/// [`PartFault::DepthExceeded`], whose sentence states this number and
/// whose recourse is to flatten the assembly.
///
/// An author reaches it with a file: any acyclic chain of references
/// that long. CYCLES are decided before it, structurally, by the
/// descent chain (see [`PartStore`]) — a revisited reference refuses
/// NAMING the cycle — so reaching the bound means the chain was long,
/// not that it looped.
pub(crate) const MAX_DEPTH: usize = 1024;

/// A resolved part: the referenced document's product body and its
/// part-local stable names, what that body carries
/// ([`super::Carry`]: its CONTACT RECORDS, ASM-R2b D-1, in the same keys
/// as its geometry, and its pieces), and the part's rows, which cross
/// the document seam routed through the instance copying it
/// ([`Self::carry_through`]).
///
/// Each row list (`interference`, `at_rest`, `door_rows`) is the
/// referenced document's OWN rows first, then what it carried up from
/// ITS parts, each as a [`PartRow`] that already holds the document's
/// nodes it names. Instantiation adds its own instance to the route;
/// nothing below is re-read.
pub(crate) struct PartValue<T: topo::AtRestPolicy + Decide> {
    /// The product body, in the frame the part's product computed in.
    pub body: super::Framed<T>,
    pub names: Arc<NameTable>,
    /// What the product body carries, its rows aside: the census that
    /// decided the meetings inside it is the part's.
    pub carry: super::Carry<T>,
    /// **The part's own at-rest census verdict**, its own rows first and
    /// then those it carried up: the overlaps between its copies,
    /// reported and never refused, as its own at-rest check reads them
    /// (`checks::at_rest::own_readings`).
    pub interference:
        Arc<Vec<PartRow<crate::checks::at_rest::Pinned<crate::checks::at_rest::DocInterference>>>>,
    /// What its at-rest check could not look at, its own first, each with
    /// what it is of.
    pub at_rest:
        Arc<Vec<PartRow<crate::checks::at_rest::Pinned<crate::checks::at_rest::CouldNotLook>>>>,
    /// **The rows its coincidence door owes an answer about**, its own
    /// first and then those it carried up, each with the document it is
    /// of: unproven, since the door's replay runs at rest, over that
    /// document, when a report asks (`checks::DoorJob`).
    pub door_rows:
        Arc<Vec<PartRow<crate::checks::at_rest::Pinned<crate::checks::at_rest::DocRows>>>>,
    /// **What the part's own evaluation refused**, at every depth: what
    /// a dual descent binds the same part's run to, read off the
    /// record's row (DUAL-DESIGN DL3, [`Refusals`]).
    pub refused: Arc<Refusals>,
    /// **The least work factor at which the part's run would have held
    /// every answer that it holds** ([`super::Evaluation::work_need`]),
    /// beside its product as well as under it: the findings above are
    /// read off the whole run. A node that no finding was read off counts
    /// too, so this can say too much, and never too little.
    pub need: geom_core::WorkNeed,
    /// What the part's run left in the symbolic session
    /// ([`geom_core::sym::NodeRecord`]): an instance node that reads
    /// this row receives its identities.
    pub sym: Arc<geom_core::sym::NodeRecord>,
}

impl<T: topo::AtRestPolicy + Decide> PartValue<T> {
    /// **Whether a run at `allowance` may read it in place of building the
    /// part**: a row holds the nodes the part refused beside its product,
    /// which may read none of them, so it crosses no allowance that they do
    /// not.
    pub(super) fn serves(&self, allowance: geom_core::WorkAllowance) -> bool {
        self.lasts()
            && (!self.refused.refused_any()
                || super::refusals_hold_at(self.refused.allowance, allowance))
    }

    /// Whether it may serve any run but the one that built it: not where a
    /// part below it was not found, which is the word of that run's resolver
    /// alone.
    pub(super) fn lasts(&self) -> bool {
        !self.refused.lacks_a_part()
    }
}

/// **A part's evaluation, as a build of record**: the nodes it refused
/// and, for each part it instantiates, the same of that part's, or the
/// fault its row holds. A dual descent binds each nested run to the
/// tree its record's row holds ([`super::RecordBinding::of_part`]), as
/// the top binds its own run to the record ([`super::evaluate_recorded`]).
/// Read only off a row that is carried, so off a run that completed:
/// a canceled run's row is not carried ([`PartStore::enter`]).
#[derive(Debug)]
pub(crate) struct Refusals {
    /// The document its evaluation read, which a run bound to it pairs
    /// with by content as well as by its row's key: a resolver may answer
    /// one pin with other content (A4's premise, which the key trusts).
    pub doc: Arc<ProfileDoc>,
    /// What its evaluation was allowed to spend, and every part's below
    /// it: a tree is of one run.
    pub allowance: geom_core::WorkAllowance<'static>,
    /// The part's nodes its evaluation refused.
    pub nodes: BTreeSet<RecipeNodeId>,
    /// Each part it instantiates, by its row's key.
    pub parts: Arc<PartRecords>,
}

/// Each part's [`Refusals`] by its row's key, or the fault its row
/// holds.
pub(crate) type PartRecords = BTreeMap<(DocRef, u64), Result<Arc<Refusals>, PartFault>>;

/// Whether any of `parts`, or a part one instantiates, refused a node or
/// holds a fault.
pub(crate) fn refused_any(parts: &PartRecords) -> bool {
    parts.values().any(|part| match part {
        Ok(tree) => tree.refused_any(),
        Err(_) => true,
    })
}

impl Refusals {
    /// Whether a part below it was not found.
    fn lacks_a_part(&self) -> bool {
        (self.parts.values()).any(|part| match part {
            Ok(tree) => tree.lacks_a_part(),
            Err(fault) => fault.lacks_a_part(),
        })
    }

    /// Whether it refused a node, or a part below it did or is a fault.
    fn refused_any(&self) -> bool {
        !self.nodes.is_empty() || refused_any(&self.parts)
    }
}

impl<T: topo::AtRestPolicy + Decide> PartValue<T> {
    /// **What the copy instance `through` defines carries**: the
    /// product body's carry, and the part's rows, each the part's,
    /// routed through `through` ([`PartRow::through`]). The door rows
    /// ride unjudged: they are the part's, named in its document, and
    /// judged over it where a report asks.
    pub(crate) fn carry_through(&self, through: RecipeNodeId) -> super::Carry<T> {
        use crate::checks::at_rest as a;
        let findings = a::CarriedFindings {
            interference: self
                .interference
                .iter()
                .map(|row| {
                    let (route, pinned, _) = row.through(through);
                    a::CarriedInterference {
                        route,
                        pin: pinned.pin,
                        read: pinned.finding.read,
                        finding: pinned.finding.finding,
                        doc: pinned.finding.doc,
                    }
                })
                .collect(),
            at_rest: self
                .at_rest
                .iter()
                .map(|row| {
                    let (route, pinned, held) = row.through(through);
                    a::CarriedAtRestFinding {
                        route,
                        pin: pinned.pin,
                        read: pinned.finding.read,
                        finding: pinned.finding.evidence,
                        held,
                    }
                })
                .collect(),
            coincidences: self
                .door_rows
                .iter()
                .map(|row| {
                    let (route, pinned, _) = row.through(through);
                    (route, pinned).into()
                })
                .collect(),
        };
        super::Carry {
            findings: Arc::new(findings),
            ..self.carry.through_part(through)
        }
    }
}

impl<T: topo::AtRestPolicy + Decide> Clone for PartValue<T> {
    fn clone(&self) -> Self {
        Self {
            sym: Arc::clone(&self.sym),
            need: self.need,
            body: self.body.clone(),
            names: Arc::clone(&self.names),
            carry: self.carry.clone(),
            interference: Arc::clone(&self.interference),
            at_rest: Arc::clone(&self.at_rest),
            door_rows: Arc::clone(&self.door_rows),
            refused: Arc::clone(&self.refused),
        }
    }
}

/// Why an instantiation could not produce a part body. Cloneable and
/// self-contained: the table holds one of these per reference, so
/// every instance of a broken part reports the same typed cause.
///
/// An arm that names the part's nodes keeps them as the pinned part
/// holds them (`held`), so every frame says them with the part's labels
/// (DESIGN.md Band 1, "Node labels"). Equality compares those labels
/// too, deliberately: two faults with equal ids from parts labelled apart
/// (two pins, since a label is in the pin) are unequal, here and in the
/// refusals that hold a `PartFault` (`ReachRefusal`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PartFault {
    /// The evaluation carries no resolver, so the document seam cannot
    /// be crossed at all (D-3).
    NoResolver,
    /// The resolver refused, with its own classification (A2's ε seam
    /// and A4's pin gate among them).
    Unresolved {
        /// Which seam rule failed.
        fault: ResolveFault,
        /// The resolver's diagnosis, each node it names mentioned in the
        /// part's document.
        message: crate::Sentence,
    },
    /// The referenced document evaluated, but a node its PRODUCT reads
    /// failed — the ordinary "my part is broken, why?" path.
    ///
    /// The nested [`super::Evaluation`] dies with the resolution that
    /// produced it, so a caller can never be sent to look at it: the
    /// node's own refusal travels here instead, typed and unaltered. A
    /// node that is itself an instantiate node carries
    /// [`super::NodeErrorKind::Part`] in turn, so a part inside a part
    /// is a chain of these however many documents deep, and every
    /// level keeps the reference it crossed.
    ///
    /// The sentence is the instance's own and never renders `refusal`:
    /// that is another node's refusal, in another document, with its
    /// own recourse, and it is drawn as its own line (the exception
    /// written over [`super::NodeErrorKind`]'s `Display`).
    PartProductFailed {
        /// The failing node, in the REFERENCED document's id space.
        node: RecipeNodeId,
        /// That node's own refusal.
        refusal: super::NodeRefusal,
        /// The part's nodes this fault names, as the pinned part holds
        /// them ([`PartFault::held`]).
        held: Arc<HeldNodes>,
    },
    /// The referenced document evaluated, but a node its PRODUCT reads
    /// never ran: a node upstream of it inside the part failed. The
    /// part's typical broken shape — a transform or a boolean over the
    /// node that failed.
    ///
    /// `through` is the node the author repairs, so its refusal is the
    /// one carried, as [`Self::PartProductFailed`] carries a failed
    /// node's; `node` says which node the part's product reads it cost.
    PartProductPoisoned {
        /// The poisoned node, in the REFERENCED document's id space.
        node: RecipeNodeId,
        /// Its nearest failed ancestor, in the same id space.
        through: RecipeNodeId,
        /// That ancestor's own refusal.
        refusal: super::NodeRefusal,
        /// The part's nodes this fault names, as the pinned part holds
        /// them ([`PartFault::held`]).
        held: Arc<HeldNodes>,
    },
    /// The product door named a node as failed — a failed node, or a
    /// poisoned node's failed ancestor — and the evaluation it read
    /// holds no failure there. The two disagree about one node, so this
    /// is a kernel bug, reported typed rather than as a failure with no
    /// cause.
    PartProductFailureUnrecorded {
        /// The node the product door named as failed, in the
        /// REFERENCED document's id space.
        node: RecipeNodeId,
        /// The part's nodes this fault names, as the pinned part holds
        /// them ([`PartFault::held`]).
        held: Arc<HeldNodes>,
    },
    /// The referenced document has no product for a reason that is not
    /// a failed or poisoned node (a product with no body, an invalid
    /// gather, a name collision).
    ///
    /// The gather's refusal crosses whole, its ids the part's: its
    /// class ([`crate::ProductRefusal::kind`]) is what a consumer
    /// branches on.
    PartProduct {
        /// The product door's refusal, in the REFERENCED document's id
        /// space.
        refusal: crate::product::ProductRefusal,
        /// The part's nodes this fault names, as the pinned part holds
        /// them ([`PartFault::held`]).
        held: Arc<HeldNodes>,
    },
    /// The reference CHAIN returned to a document it had already
    /// entered — the same (id, pin), so the same content: descending
    /// further would repeat forever.
    ///
    /// A4 makes this unconstructible through an honest store (a
    /// document would have to contain its own hash), so the fault names
    /// a resolver that checks no pins. Every shipped resolver checks
    /// them, so it renders as a kernel defect. It carries the loop
    /// itself, first repeated reference through last, because the loop
    /// is the diagnosis.
    ReferenceCycle {
        /// The cycle, starting and ending at the repeated reference.
        cycle: Vec<DocRef>,
    },
    /// Instantiation nested past [`MAX_DEPTH`] without repeating a
    /// reference: the assembly nests deeper than the bound allows.
    DepthExceeded,
    /// An evaluation asked for a part that was not entered before it
    /// evaluated. Every evaluation's parts are entered from
    /// [`instantiated`]'s census, which names every reference an
    /// evaluation can ask for, so this is a kernel defect: an ask that
    /// escaped that census.
    NotEntered,
}

impl PartFault {
    /// Whether the resolver did not answer for the part, or for one that its
    /// product needs.
    fn lacks_a_part(&self) -> bool {
        match self {
            Self::NoResolver | Self::Unresolved { .. } => true,
            Self::PartProductFailed { refusal, .. } | Self::PartProductPoisoned { refusal, .. } => {
                let mut kind = refusal.kind();
                while let super::NodeErrorKind::MemberRefused { source, .. } = kind {
                    kind = source;
                }
                matches!(kind, super::NodeErrorKind::Part { fault, .. } if fault.lacks_a_part())
            }
            _ => false,
        }
    }

    /// **The refusal this fault carries, when it carries one**: a
    /// failed node, or a poisoned node's failed ancestor, and that
    /// node's own refusal, in the referenced document's id space ([`super::NodeErrorKind::carried`]). Exhaustive, for the
    /// reason [`crate::MateFault::carried`] states.
    #[must_use]
    pub fn carried(&self) -> Option<(RecipeNodeId, &super::NodeRefusal)> {
        self.carried_held()
            .map(|(node, refusal, _)| (node, refusal))
    }

    /// [`PartFault::carried`], with the part's nodes the fault holds.
    pub(crate) fn carried_held(&self) -> Option<(RecipeNodeId, &super::NodeRefusal, &HeldNodes)> {
        match self {
            Self::PartProductFailed {
                node,
                refusal,
                held,
            } => Some((*node, refusal, &**held)),
            Self::PartProductPoisoned {
                through,
                refusal,
                held,
                ..
            } => Some((*through, refusal, &**held)),
            Self::NoResolver
            | Self::Unresolved { .. }
            | Self::PartProductFailureUnrecorded { .. }
            | Self::PartProduct { .. }
            | Self::ReferenceCycle { .. }
            | Self::DepthExceeded
            | Self::NotEntered => None,
        }
    }
}

impl PartFault {
    /// **The part's nodes this fault names**, as the version its
    /// reference pins holds them: the nodes of its own sentence and of
    /// each level it carries in the part ([`super::CarriedLevel`]).
    /// `None` for an arm that names no node of the part.
    #[must_use]
    pub fn held(&self) -> Option<&HeldNodes> {
        match self {
            Self::PartProductFailed { held, .. }
            | Self::PartProductPoisoned { held, .. }
            | Self::PartProductFailureUnrecorded { held, .. }
            | Self::PartProduct { held, .. } => Some(&**held),
            Self::NoResolver
            | Self::Unresolved { .. }
            | Self::ReferenceCycle { .. }
            | Self::DepthExceeded
            | Self::NotEntered => None,
        }
    }

    /// **Who says this fault's nodes**: the part's, as it holds them
    /// ([`Speaker::held`]). Its ids are numbered in the part, so no
    /// other document says them.
    pub(crate) fn speaker(&self) -> Speaker<'_> {
        self.held().map_or(Speaker::TAG, Speaker::held)
    }

    /// The sentence, each of the part's nodes said by `by`: the fault's
    /// [`speaker`](Self::speaker), or the part itself while
    /// [`product_fault`] records them.
    fn say_by(&self, f: &mut crate::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            // Raised only at an API door, each of which takes a
            // resolver; the viewer always carries one of its own.
            Self::NoResolver => write!(
                f,
                "no part resolver was given, so a referenced document cannot be reached. {}",
                Recourse(PASS_A_RESOLVER)
            ),
            // The resolver knows what went wrong in its store, so its
            // message states the recourse of a lookup. A version not
            // held and the ε seam have one recourse whatever the store,
            // said here after the resolver's diagnosis.
            Self::Unresolved { fault, message } => match fault {
                ResolveFault::NotHeld => say!(
                    f,
                    "the referenced version is not held: ",
                    message,
                    format_args!(". {}", Recourse(crate::part::NOT_HELD_RECOURSE))
                ),
                ResolveFault::EpsilonSeam => say!(
                    f,
                    "the referenced document's recorded tolerance disagrees with this process's: ",
                    message,
                    format_args!(". {}", Recourse(crate::part::EPSILON_SEAM_RECOURSE))
                ),
                ResolveFault::Unresolved => say!(f, "the reference did not resolve: ", message),
            },
            Self::PartProductFailed { node, .. } => say!(
                f,
                "the part's ",
                by.node(*node),
                " failed, so the part has no body. ",
                InThePart(sentence!("repair ", by.node(*node)))
            ),
            Self::PartProductPoisoned { node, through, .. } => say!(
                f,
                "the part's ",
                by.node(*through),
                " failed and poisoned ",
                by.node(*node),
                ", which its product reads, so the part has no body. ",
                InThePart(sentence!("repair ", by.node(*through)))
            ),
            Self::PartProductFailureUnrecorded { node, .. } => say!(
                f,
                "the part's product names its ",
                by.node(*node),
                " as failed and the part's evaluation holds no failure there; the two \
                 disagree, so this is a kernel bug. ",
                InThePart(sentence!(
                    "see ",
                    by.node(*node),
                    " as it evaluates, then report it with the part's file"
                ))
            ),
            Self::PartProduct { refusal, .. } => {
                let error = refusal.error();
                let kind = refusal.kind();
                match product_recourse(kind) {
                    // The part's own sentence would only restate the
                    // header.
                    ProductRecourse::InThePart(act) if kind.means_no_body() => {
                        say!(f, "the part has no product. ", InThePart(act))
                    }
                    ProductRecourse::InThePart(act) => say!(
                        f,
                        "the part has no product: ",
                        crate::Said(&error.problem_said(by), by),
                        ". ",
                        InThePart(act)
                    ),
                    ProductRecourse::SaidInThePart => {
                        let mut said = crate::Sentence::new();
                        say!(&mut said, crate::Said(&error.bare_said(by), by))?;
                        say!(f, "the part has no product: ", without_its_acts(&said))
                    }
                    ProductRecourse::KernelDefect => say!(
                        f,
                        "the part has no product: ",
                        crate::Said(&error.bare_said(by), by),
                        format_args!(". {}", geom_core::KERNEL_DEFECT_ENDING)
                    ),
                }
            }
            Self::ReferenceCycle { cycle } => {
                write!(
                    f,
                    "the reference chain returns to a document it already entered: "
                )?;
                for (i, r) in cycle.iter().enumerate() {
                    if i > 0 {
                        write!(f, " -> ")?;
                    }
                    write!(f, "{r}")?;
                }
                // A pin is its document's hash, so a store that checks
                // pins cannot hold a loop: every door resolves through
                // one, and a loop is a resolver's defect.
                write!(f, ". {}", geom_core::KERNEL_DEFECT_ENDING)
            }
            Self::DepthExceeded => write!(
                f,
                "instantiation nested deeper than {MAX_DEPTH} documents without repeating a \
                 reference. {}",
                Recourse("flatten the assembly so its parts nest fewer documents deep")
            ),
            Self::NotEntered => write!(
                f,
                "the part was asked for by a document that evaluated before entering it, so \
                 the part has no body. {}",
                geom_core::KERNEL_DEFECT_ENDING
            ),
        }
    }
}

/// The fault, each of the part's nodes as the pinned part holds it and
/// mentioned in the part: its ids are numbered there, so the speaker of
/// the sentence it is written into is not asked.
impl Say for PartFault {
    fn say(&self, f: &mut crate::Sentence, _: Speaker<'_>) -> core::fmt::Result {
        self.say_by(f, self.speaker())
    }
}

/// The fault, each of the part's nodes as the pinned part holds it.
impl core::fmt::Display for PartFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, Speaker::TAG, f)
    }
}

/// **Every sentence a fault says in its part**: its own, then each
/// carried level in the part — the levels [`product_fault`] records the
/// nodes of. A level in a part below is that part's, and its own fault
/// holds its nodes.
struct InPart<'a>(&'a PartFault);

impl Say for InPart<'_> {
    fn say(&self, f: &mut crate::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        self.0.say_by(f, by)?;
        let levels =
            super::CarriedChain::from_first(self.0.carried(), super::CarriedIn::ThisDocument);
        for level in
            levels.take_while(|level| matches!(level.document, super::CarriedIn::ThisDocument))
        {
            say!(f, "\n", level.refusal.line_at(level.node, by))?;
        }
        Ok(())
    }
}

/// The recourse of a repair the author makes inside the part: open it,
/// and act there.
struct InThePart<A>(A);

impl<A: crate::Put> crate::Put for InThePart<A> {
    fn put(self, out: &mut crate::Sentence) {
        crate::Put::put(Recourse(sentence!("open the part and ", self.0)), out);
    }
}

/// What a part with no product states after the gather's own sentence.
enum ProductRecourse {
    /// The act that repairs the product, which is made in the part: the
    /// gather's own recourse would read, in the host, as the host's.
    InThePart(&'static str),
    /// The gather's sentence ends in an act, or one per finding, written
    /// for the part's author in the part's terms: the host says what is
    /// wrong and that the way out is in the part, and the act stays
    /// there ([`without_its_acts`]).
    SaidInThePart,
    /// A class a nested evaluation cannot reach.
    KernelDefect,
}

/// **A part's sentence as the host says it**: each line up to its own
/// act ("Recourse: …"), which is written for the part's author and stays
/// in the part, then the host's one recourse, [`OPEN_THE_PART`]. A line
/// ending in a defect ending ("There is no way through … report it") is
/// kept whole; where that is the only ending left, the host adds none.
///
/// Cutting at "Recourse: " is work on the sentence's words, because the
/// part's refusals hold no account apart from their ending
/// (`work/doctail/a-part-product-read-refusal-carries-the-parts-recourse-unframed.md`).
fn without_its_acts(said: &crate::Sentence) -> crate::Sentence {
    let mut out = crate::Sentence::new();
    let mut cut = false;
    let mut defect = false;
    let lines = said.lines();
    for (at, line) in lines.iter().enumerate() {
        if at > 0 {
            let _ = out.write_str("\n");
        }
        match line.split_last("Recourse: ") {
            Some((account, _)) => {
                cut = true;
                out.append(account);
            }
            None => {
                defect |= line.words_hold("There is no way through");
                out.append(line.clone());
            }
        }
    }
    if cut || !defect {
        let _ = write!(
            out,
            "{}{}",
            if lines.len() > 1 { "\n" } else { ". " },
            Recourse(OPEN_THE_PART)
        );
    }
    out
}

/// The host's recourse for a fault in a part's product whose act is
/// written in the part.
const OPEN_THE_PART: &str = "open the part, which says what to do";

/// [`ProductRecourse`] by the gather's class. A nested evaluation runs
/// its own document to completion, and the failed and poisoned nodes
/// cross as their own arms, so the classes it cannot reach end in the
/// kernel-defect recourse.
fn product_recourse(kind: crate::product::ProductErrorKind) -> ProductRecourse {
    use crate::product::ProductErrorKind as K;
    match kind {
        K::EmptyProduct => ProductRecourse::InThePart("add a body to its product"),
        K::StrandedProduct => ProductRecourse::InThePart("set its product to a live body"),
        K::ProductOutsideWorld => {
            ProductRecourse::InThePart("set its product to a body in the world")
        }
        K::ProductInvalid
        | K::Graft
        // The part's product reads a yielded half one of whose members'
        // halves is empty, or a family that is no one value: the part
        // document's own to repair.
        | K::ReadRefused => ProductRecourse::SaidInThePart,
        K::ContactLineage
        | K::Frame
        | K::EvaluationOfAnotherDocument
        | K::UnknownNode
        | K::ReadFailed
        | K::ReadPoisoned => ProductRecourse::KernelDefect,
    }
}

/// What an instance reads of its part: the part's value, or why it has
/// none.
type Answered<T> = Result<PartValue<T>, PartFault>;

/// One cache row: the resolved part, or the typed reason there is
/// none. Keyed by `(DocRef, ambient ε bits)` — the module docs' key.
type Rows<T> = BTreeMap<(DocRef, u64), Answered<T>>;

/// **What the top builds its parts from**: the resolver, the options its
/// parts inherit, and the charges its admission counts
/// ([`Self::admit`]). Once admission is over nothing changes it, and each
/// part is entered over it by `&` ([`Self::enter`]), on any thread.
pub(crate) struct PartStore<'a, T: topo::AtRestPolicy + Decide> {
    resolver: Option<&'a Arc<dyn PartResolver>>,
    /// The ambient ε these rows were produced at, by bits — half the
    /// key, hoisted because it is constant within one store.
    eps_bits: u64,
    /// The candidate-generation strategy the CALLER chose. Inherited
    /// across the seam so a differential run exercises the parts'
    /// booleans too — the strategy is a property of the run, not of
    /// the document, and results are bit-identical either way.
    boolean_sweep: topo::SweepStrategy,
    /// Whether the run binds every variable a symbol
    /// ([`super::EvalOptions::symbols`]), inherited for the same reason.
    symbols: bool,
    /// What the run lets each question spend
    /// ([`super::EvalOptions::allowance`]), inherited: a part's
    /// questions are asked by the same call.
    allowance: geom_core::WorkAllowance<'static>,
    /// The second computing frame ([`super::EvalOptions::computing_twist`]),
    /// inherited so a part's constructions turn too (each by its own
    /// node's [`super::ComputingTwist::for_node`]).
    #[cfg(any(test, feature = "test-support"))]
    twist: Option<super::ComputingTwist>,
    /// **The build of record's parts, where the run is a dual's**
    /// ([`Self::with_record`]): each part is entered only where the
    /// record holds a build of it, and its run is bound to that build.
    record: Option<Arc<PartRecords>>,
    /// Each part's charge, as far as one is known: carried from the
    /// prior, and every part [`Self::charge`] has counted through.
    costs: Costs,
    /// Each part that the charge did not find, and why. The build says the
    /// same and does not look again ([`Self::enters`]): a part found between
    /// the two would be built uncharged.
    absent: BTreeMap<(DocRef, u64), PartFault>,
    /// The parts the top has charged an instance for: its own builds,
    /// which its instances share.
    charged: std::collections::BTreeSet<(DocRef, u64)>,
    scalar: std::marker::PhantomData<fn() -> T>,
}

impl<'a, T: topo::AtRestPolicy + Decide> PartStore<'a, T> {
    pub(crate) fn new(
        resolver: Option<&'a Arc<dyn PartResolver>>,
        boolean_sweep: topo::SweepStrategy,
        tol: Tol,
    ) -> Self {
        Self {
            resolver,
            eps_bits: tol.eps().to_bits(),
            boolean_sweep,
            symbols: false,
            allowance: geom_core::WorkAllowance::ONE,
            #[cfg(any(test, feature = "test-support"))]
            twist: None,
            record: None,
            costs: Costs::new(),
            absent: BTreeMap::new(),
            charged: std::collections::BTreeSet::new(),
            scalar: std::marker::PhantomData,
        }
    }

    /// This store, its descents binding every variable a symbol where
    /// `symbols`.
    pub(crate) fn with_symbols(self, symbols: bool) -> Self {
        Self { symbols, ..self }
    }

    /// This store, its descents allowed what `allowance` allows.
    pub(crate) fn with_allowance(self, allowance: geom_core::WorkAllowance<'static>) -> Self {
        Self { allowance, ..self }
    }

    /// The store, knowing the charges `prior` carried, but for those that
    /// lack a part: it may be found now.
    pub(crate) fn with_costs(self, prior: Option<&Carried<T>>) -> Self {
        let costs = prior.into_iter().flat_map(|prior| &prior.costs);
        Self {
            costs: (costs.filter(|(_, charge)| !charge.lacks))
                .map(|(&key, &charge)| (key, charge))
                .collect(),
            ..self
        }
    }

    /// The store, each part bound to the build `record` holds of it
    /// (DUAL-DESIGN DL3): a dual's, from [`super::RecordBinding`].
    pub(crate) fn with_record(self, record: Option<Arc<PartRecords>>) -> Self {
        Self { record, ..self }
    }

    /// The store, its parts evaluated in the run's second computing
    /// frame ([`super::EvalOptions::computing_twist`]).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn with_twist(self, twist: Option<super::ComputingTwist>) -> Self {
        Self { twist, ..self }
    }
}

/// A row a run carries for the next, under its key.
pub(super) type Row<T> = ((DocRef, u64), PartValue<T>);

/// **One part, entered** ([`PartStore::enter`]).
pub(crate) struct EnteredPart<T: topo::AtRestPolicy + Decide> {
    /// What the instances of the part read; [`super::Canceled`] where the
    /// run was canceled before it was built.
    pub(super) row: Result<Answered<T>, super::Canceled>,
    /// Whether the run after this one may take the row up: a faulted one
    /// is asked again.
    pub(super) carried: bool,
    /// The record of each document the build evaluated, at every depth,
    /// under its reference, in the order run: the crossings of the
    /// document seam this part made.
    pub(super) built: super::underway::Built,
}

impl<T: topo::AtRestPolicy + Decide> EnteredPart<T> {
    /// A build that was there already.
    pub(super) fn held(row: PartValue<T>) -> Self {
        Self {
            row: Ok(Ok(row)),
            carried: true,
            built: Vec::new(),
        }
    }
}

impl<T: super::EvalScalar> PartStore<'_, T> {
    /// **What an instance of `doc_ref` at the top charges**, against
    /// `remaining` of the run's member budget: nothing where the top has
    /// charged that part already (its instances share one build), and otherwise the part's charge
    /// ([`Self::charge`]). `None` where it passes `remaining`.
    pub(crate) fn admit(
        &mut self,
        doc_ref: DocRef,
        remaining: u64,
        cancel: &super::CancelToken,
        tol: Tol,
        own: &mut OwnSteps<'_>,
    ) -> Result<Option<u64>, super::Canceled> {
        if !self.charged.insert((doc_ref, self.eps_bits)) {
            return Ok(Some(0));
        }
        self.charge(doc_ref, remaining, cancel, tol, own)
    }

    /// **A part's charge**: the listing steps of building it, which is
    /// the descent [`Self::resolve_and_evaluate`] runs, walked here
    /// with nothing built. Each document the build would evaluate is
    /// charged its own families' listing steps (`own`, over its nominal
    /// environment); the parts below it
    /// are charged where the build builds them — once per document that
    /// instantiates them, as the descent shares a row within a document
    /// and not across two. The descent's own refusals (a cycle, a depth
    /// past [`MAX_DEPTH`], a reference that does not resolve) build, and
    /// so charge, nothing; a document at another ε builds and lists no
    /// family. Where every part below was found it is a function of the
    /// pinned content, so it is kept per key across runs ([`Carried`]) and a
    /// known part is not resolved again.
    /// `None` as soon as the charge passes `remaining`.
    fn charge(
        &mut self,
        doc_ref: DocRef,
        remaining: u64,
        cancel: &super::CancelToken,
        tol: Tol,
        own: &mut OwnSteps<'_>,
    ) -> Result<Option<u64>, super::Canceled> {
        let eps_bits = self.eps_bits;
        let known = |costs: &Costs, r: DocRef, room: u64| {
            costs
                .get(&(r, eps_bits))
                .map(|&charge| (charge.steps <= room).then_some(charge))
        };
        if let Some(known) = known(&self.costs, doc_ref, remaining) {
            return Ok(known.map(|charge| charge.steps));
        }
        let Some(resolver) = self.resolver else {
            return Ok(Some(0));
        };
        // Resolving decides nothing of this run, as the build's own
        // resolution does not ([`Self::enter`]).
        let _shield = geom_core::k_stats::Bracket::open();
        if cancel.is_canceled() {
            return Err(super::Canceled);
        }
        let mut path = Vec::new();
        let mut current = match self.enters(resolver, &path, &doc_ref, tol) {
            Ok(entered) => entered,
            Err(fault) => {
                self.lacks(doc_ref, fault);
                return Ok(Some(0));
            }
        };
        path.push(doc_ref);
        let mut held = 0u64;
        // Each document waiting on its parts, with the steps held when
        // it was entered: its charge is what is held when it is done,
        // less that.
        let mut start = 0u64;
        let mut waiting: Vec<(Entered<T>, u64)> = Vec::new();
        loop {
            if let Some(child) = current.next_unreached(eps_bits) {
                current.seen.insert((child, eps_bits));
                if let Some(known) = known(&self.costs, child, remaining - held) {
                    let Some(known) = known else {
                        return Ok(None);
                    };
                    held += known.steps;
                    current.lacks |= known.lacks;
                    continue;
                }
                if cancel.is_canceled() {
                    return Err(super::Canceled);
                }
                match self.enters(resolver, &path, &child, tol) {
                    Ok(entered) => {
                        path.push(child);
                        waiting.push((core::mem::replace(&mut current, entered), start));
                        start = held;
                    }
                    Err(fault) => current.lacks |= self.lacks(child, fault),
                }
                continue;
            }
            let listed = if super::recorded_at_process_eps(&current.doc, tol) {
                own(&current.doc, remaining - held)?
            } else {
                Some(0)
            };
            let Some(listed) = listed else {
                return Ok(None);
            };
            held += listed;
            let lacks = current.lacks;
            let steps = held - start;
            (self.costs).insert((current.doc_ref, eps_bits), Charge { steps, lacks });
            path.pop();
            match waiting.pop() {
                Some((parent, parent_start)) => {
                    current = parent;
                    current.lacks |= lacks;
                    start = parent_start;
                }
                None => return Ok(Some(held)),
            }
        }
    }

    /// Whether `fault` says that `doc_ref` was not found, which the build then
    /// says too.
    fn lacks(&mut self, doc_ref: DocRef, fault: PartFault) -> bool {
        let lacks = fault.lacks_a_part();
        if lacks {
            self.absent.insert((doc_ref, self.eps_bits), fault);
        }
        lacks
    }

    /// Enters `doc_ref`, absent where the charge has not found it: one run
    /// has one answer.
    fn enters(
        &self,
        resolver: &Arc<dyn PartResolver>,
        path: &[DocRef],
        doc_ref: &DocRef,
        tol: Tol,
    ) -> Result<Entered<T>, PartFault> {
        match self.absent.get(&(*doc_ref, self.eps_bits)) {
            Some(fault) => Err(fault.clone()),
            None => Entered::enter(resolver, path, doc_ref, tol),
        }
    }

    /// **A part the top instantiates, entered**: its row, from `prior`'s
    /// carried rows, or evaluated here. Admission has charged the whole
    /// run before the first is entered ([`super::evaluate`]), so building
    /// a part decides nothing about the budget. A row evaluated while
    /// `cancel` fired is no row: no node of a canceled run asks for it.
    ///
    /// **The evaluation runs inside a shielding verdict bracket.** An
    /// instantiate node's log is the decisions its op made about its
    /// own content, the same whether or not its part was evaluated in
    /// this run (same content key ⇒ same decisions, D9), so the part's
    /// unbracketed decisions (its mate solve, its profile pre-passes,
    /// the gather of its product) must land on no instance. Its
    /// `probe` samples go to whatever sink the caller installed.
    pub(crate) fn enter(
        &self,
        doc_ref: DocRef,
        prior: Option<&Carried<T>>,
        cancel: &super::CancelToken,
        tol: Tol,
    ) -> EnteredPart<T> {
        let key = (doc_ref, self.eps_bits);
        let entered = |row, carried| EnteredPart {
            row: Ok(row),
            carried,
            built: Vec::new(),
        };
        // A dual enters only a part its record holds a build of, bound to
        // that build. Where the record holds none, every instance of the
        // part is refused before it runs ([`super::RecordBinding`]), so
        // nothing reads the row.
        let record = match &self.record {
            None => None,
            Some(records) => match records.get(&key) {
                Some(Ok(tree)) => Some(Arc::clone(tree)),
                Some(Err(_)) | None => return entered(Err(PartFault::NotEntered), false),
            },
        };
        // A prior's row is reused as the record's build of the part only
        // where it read the content the record's build did: a resolver
        // that answered the pin otherwise would hand the record and the
        // prior two documents under one key.
        let paired = |value: &PartValue<T>| {
            record.as_ref().is_none_or(|tree| {
                super::content_pairing(&tree.doc, &value.refused.doc, tol).is_ok()
            })
        };
        if let Some(value) = prior
            .and_then(|p| p.rows.get(&key))
            .filter(|value| paired(value) && value.serves(self.allowance))
        {
            return entered(Ok(value.clone()), true);
        }
        let mut built = Vec::new();
        let row = {
            let _shield = geom_core::k_stats::Bracket::open();
            self.resolve_and_evaluate(&doc_ref, tol, cancel, record, &mut built)
        };
        let row = row.and_then(|row| {
            if cancel.is_canceled() {
                Err(super::Canceled)
            } else {
                Ok(row)
            }
        });
        EnteredPart {
            carried: matches!(row, Ok(Ok(_))),
            row,
            built,
        }
    }

    /// The row of `doc_ref` that `prior` carries, entered without building
    /// anything; `None` where there is none that [`Self::enter`] would take.
    pub(super) fn carried(
        &self,
        doc_ref: DocRef,
        prior: Option<&Carried<T>>,
        tol: Tol,
    ) -> Option<EnteredPart<T>> {
        let row = prior?.rows.get(&(doc_ref, self.eps_bits))?;
        (self.record.is_none() && row.serves(self.allowance))
            .then(|| self.enter(doc_ref, prior, &super::CancelToken::new(), tol))
    }

    /// The charges, for the runs after this one, and no row yet.
    pub(super) fn charges(&self) -> Carried<T> {
        Carried {
            rows: BTreeMap::new(),
            costs: self.costs.clone(),
        }
    }

    /// The descent below `doc_ref`, run BOTTOM-UP on an explicit stack.
    ///
    /// Every document on the way down is resolved and entered before
    /// any is evaluated, and each is evaluated once every part it
    /// instantiates has its row, which its evaluation then finds in its
    /// own cache (a [`Reached`]) instead of descending for. So the
    /// thread's stack holds one nested evaluation however deep the
    /// assembly nests, and [`MAX_DEPTH`] is the one bound on nesting.
    ///
    /// A document's rows are [`instantiated`]'s census of it, each
    /// decided against that document's own chain. So every row is the
    /// one a descent at the ask would produce: the same cycle and depth
    /// decisions, the same sharing within a document and none across
    /// two. Rows no instance asks for are evaluated too (the module
    /// docs say what that reaches).
    ///
    /// Bound to `record` (a dual's run, [`Self::enter`]), each document on
    /// the way down is bound to the record's build of it, read off its
    /// parent's: a part the record built is entered bound to that build,
    /// and one it holds a fault for takes that fault without being
    /// resolved, its instances refused by the binding before they run.
    fn resolve_and_evaluate(
        &self,
        doc_ref: &DocRef,
        tol: Tol,
        cancel: &super::CancelToken,
        record: Option<Arc<Refusals>>,
        built: &mut super::underway::Built,
    ) -> Result<Answered<T>, super::Canceled> {
        let Some(resolver) = self.resolver else {
            return Ok(Err(PartFault::NoResolver));
        };
        let mut path = Vec::new();
        let mut current = match self.enters(resolver, &path, doc_ref, tol) {
            Ok(entered) => entered,
            Err(fault) => return Ok(Err(fault)),
        };
        let mut current_record = record;
        path.push(*doc_ref);
        let mut waiting: Vec<(Entered<T>, Option<Arc<Refusals>>)> = Vec::new();
        loop {
            if let Some(child) = current.next_unreached(self.eps_bits) {
                let key = (child, self.eps_bits);
                let child_record = match &current_record {
                    None => None,
                    Some(tree) => match tree.parts.get(&key) {
                        Some(Ok(built)) => Some(Arc::clone(built)),
                        Some(Err(fault)) => {
                            current.reached.insert(key, Err(fault.clone()));
                            continue;
                        }
                        // The record's census of a document of this
                        // content is this run's, so it entered every part
                        // this run does. A miss is either the kernel
                        // defect `NotEntered` names, or a document of
                        // other content under the same pin, whose every
                        // node the binding refuses as mispaired before any
                        // reads this row (`RecordBinding::of_part`).
                        None => {
                            current.reached.insert(key, Err(PartFault::NotEntered));
                            continue;
                        }
                    },
                };
                match self.enters(resolver, &path, &child, tol) {
                    Ok(entered) => {
                        path.push(child);
                        let parent = core::mem::replace(&mut current, entered);
                        let parent_record = core::mem::replace(&mut current_record, child_record);
                        waiting.push((parent, parent_record));
                    }
                    Err(fault) => {
                        current.reached.insert(key, Err(fault));
                    }
                }
                continue;
            }
            let reached = core::mem::take(&mut current.reached);
            // A part's run is a scope of its own in the symbolic
            // session, opened over no identity: what its nodes and its
            // product decide and register is the part's, rides its
            // row, and is counted once in the replay however many
            // instance nodes read the row.
            let (value, record) = geom_core::sym::apart(|| {
                self.evaluate_entered(
                    &current.doc,
                    current.doc_ref,
                    reached,
                    cancel,
                    tol,
                    current_record.as_deref(),
                )
            });
            let record = Arc::new(record);
            built.push((current.doc_ref, Arc::clone(&record)));
            let value = value?.map(|mut value| {
                value.sym = record;
                value
            });
            path.pop();
            let Some((parent, parent_record)) = waiting.pop() else {
                return Ok(value);
            };
            let done = core::mem::replace(&mut current, parent);
            current_record = parent_record;
            current.reached.insert((done.doc_ref, self.eps_bits), value);
        }
    }

    /// One entered document's evaluation, over the parts it
    /// instantiates, reached.
    ///
    /// The rows its value hands up hold the nodes they name in `doc`
    /// ([`PartRow`]): this is the one place the version `doc_ref` pins
    /// is in hand, and the pin is in every instance's key, so no later
    /// label reaches them.
    ///
    /// Bound to `record`, the build of record's evaluation of the same
    /// document, the run refuses every node that one refused before it
    /// runs ([`super::RecordBinding::of_part`]).
    ///
    /// # Errors
    ///
    /// [`super::Canceled`] where `cancel` stopped the run: a run that did
    /// not finish has no product.
    fn evaluate_entered(
        &self,
        doc: &Arc<ProfileDoc>,
        doc_ref: DocRef,
        reached: Rows<T>,
        cancel: &super::CancelToken,
        tol: Tol,
        record: Option<&Refusals>,
    ) -> Result<Answered<T>, super::Canceled> {
        let charged = self
            .costs
            .get(&(doc_ref, self.eps_bits))
            .map(|charge| charge.steps)
            .unwrap_or_else(|| {
                unreachable!(
                    "a part is built only once admission has charged it, and so its descent"
                )
            });
        // AQ4: the referenced document evaluates at its OWN parameters
        // — v1 instantiation takes no arguments. Sequentially, with a
        // fresh epoch: this run's identity is its own.
        let opts = super::EvalOptions {
            epoch: super::Epoch::mint(),
            parallel: false,
            // A schedule a test sets is the top run's alone.
            #[cfg(any(test, feature = "test-support"))]
            rehearsal: None,
            boolean_sweep: self.boolean_sweep,
            resolver: self.resolver.map(Arc::clone),
            // NOT inherited, unlike the two rows above: a parameter box
            // is keyed by THIS document's variable ids, and a referenced
            // document is a different document with its own variables
            // (AQ4 — v1 instantiation takes no arguments). A box that
            // crossed the seam could name one of them by chance: an id is
            // its place in its own document's edits.
            param_box: None,
            // NOT inherited, by the same argument: a seed is one of THIS
            // document's variable ids. A part's geometry is constant
            // with respect to them (AQ4 — v1 instantiation takes no
            // arguments), which the unseeded nested run states exactly:
            // every tangent it carries is zero.
            seeding: crate::analysis::Seeding::default(),
            // Inherited, unlike the box and the seed: a symbolic run
            // binds EVERY variable a symbol (D10), a part's too, each
            // keyed by its own document as well as its id
            // (`analysis::var_env_symbolic`), so two documents' ids never
            // name one symbol.
            symbols: self.symbols,
            // The reference's own pin already says which version this is.
            pin: false,
            // Inherited: a part's constructions compute in frames of
            // their own too, each its node's variation of the twist
            // (`ComputingTwist::for_node`), so its product is gathered
            // over operands turned apart.
            #[cfg(any(test, feature = "test-support"))]
            computing_twist: self.twist,
            // Exactly what the instancing run's admission charged for
            // this build ([`Self::charge`]), which proved it fits.
            member_budget: charged,
            // Inherited: one call, one allowance.
            allowance: self.allowance,
            // The size that builds is offered on a slot of the part's own
            // document, where that is open; here the refusal is the
            // instance's, and no lever of this document edits it.
            remedies: false,
        };
        let binding = record.map(|tree| super::RecordBinding::of_part(doc, tree, tol));
        let part_records: PartRecords = reached
            .iter()
            .map(|(&key, row)| {
                let tree = match row {
                    Ok(value) => Ok(Arc::clone(&value.refused)),
                    Err(fault) => Err(fault.clone()),
                };
                (key, tree)
            })
            .collect();
        let evaluation = super::evaluate_nested::<T>(
            doc,
            cancel,
            &opts,
            Reached::of(reached),
            binding.as_ref().map(Result::as_ref),
            &doc_ref.pin,
            tol,
        );
        let evaluation = match evaluation {
            Ok(evaluation) => evaluation,
            Err(stopped) => match stopped.halted() {
                Some(super::Halted::Exhausted { at, held, budget }) => unreachable!(
                    "a part's build ran out of the {budget} listing steps admission charged it, \
                     at {at:?} with {held} held: admission charged this build its own families' \
                     steps and its parts', and it lists only its own, so only a charge that \
                     walked the descent apart from the build can run out"
                ),
                Some(super::Halted::Canceled) | None => return Err(super::Canceled),
            },
        };
        let refused = Arc::new(Refusals {
            doc: Arc::clone(doc),
            allowance: self.allowance,
            nodes: evaluation
                .nodes
                .iter()
                .filter(|(_, r)| matches!(***r, super::NodeResult::Failed(_)))
                .map(|(&id, _)| id)
                .collect(),
            parts: Arc::new(part_records),
        });
        // A2's uniformity: what a document MEANS is its product, one
        // rule everywhere. A failed node inside the part surfaces
        // through the product door's own typed refusal — and its
        // refusal travels with it, because the evaluation holding it
        // does not outlive this call.
        // A part is its PRODUCT, however many solids that product
        // holds. The count is not consulted here at all — the
        // placing path maps all N as one body and the gather grafts
        // them as N, so a narrower rule at this door would be a second
        // truth about what instantiating a document means.
        let product = match crate::product::product_recorded(doc, &evaluation, tol) {
            Ok(product) => product,
            Err(e) => return Ok(Err(product_fault(e, evaluation, doc))),
        };
        // The whole product crosses the seam, not a slice of it: what
        // a document MEANS is its product, and its mates' identity and
        // mint health are as much part of that as its records are. The
        // `Arc`s are the row's, so every instance of one part shares
        // one row set.
        let parts = product.parts;
        let pieces = product.pieces.clone();
        // What crosses the seam with the product is the part's report of
        // itself: its own rows, quiet as its own assertions quiet them
        // and read as its own checks read them, then those its parts
        // carried up. The coincidence rows are proven where a report
        // asks.
        use crate::checks::at_rest as a;
        let pinned_doc = || a::PinnedDoc::new(Arc::clone(doc));
        let own = crate::checks::door_rows(
            &**doc,
            &evaluation,
            &crate::checks::Subject::Product(&product),
            tol,
        );
        let mut door_rows = Vec::new();
        if !own.is_empty() {
            let rows = a::DocRows {
                doc: pinned_doc(),
                sets: own.into(),
            };
            door_rows.push(PartRow::unspoken(
                doc_ref.id,
                a::Pinned {
                    pin: doc_ref.pin,
                    finding: rows,
                },
            ));
        }
        let mut interference = Vec::new();
        let mut at_rest = Vec::new();
        for (read, reading) in
            a::own_readings(&**doc, &evaluation, Some(&product), &product.assembles, tol)
        {
            interference.extend(reading.interference.into_iter().map(|finding| {
                PartRow::unspoken(
                    doc_ref.id,
                    a::Pinned {
                        pin: doc_ref.pin,
                        finding: a::DocInterference {
                            doc: pinned_doc(),
                            read,
                            finding,
                        },
                    },
                )
            }));
            at_rest.extend(reading.could_not_look.into_iter().map(|evidence| {
                PartRow::own(
                    &**doc,
                    doc_ref.id,
                    a::Pinned {
                        pin: doc_ref.pin,
                        finding: a::CouldNotLook { read, evidence },
                    },
                )
            }));
        }
        at_rest.extend(
            a::cap_readings(&**doc, &evaluation)
                .into_iter()
                .map(|finding| {
                    PartRow::own(
                        &**doc,
                        doc_ref.id,
                        a::Pinned {
                            pin: doc_ref.pin,
                            finding,
                        },
                    )
                }),
        );
        let a::CarriedFindings {
            interference: carried_interference,
            at_rest: carried_at_rest,
            coincidences,
        } = a::carried_findings(&evaluation);
        interference.extend(carried_interference.into_iter().map(|row| {
            let body = a::Pinned {
                pin: row.pin,
                finding: a::DocInterference {
                    doc: row.doc,
                    read: row.read,
                    finding: row.finding,
                },
            };
            PartRow::below(&**doc, row.route, body, Arc::default())
        }));
        at_rest.extend(carried_at_rest.into_iter().map(|row| {
            let body = a::Pinned {
                pin: row.pin,
                finding: a::CouldNotLook {
                    read: row.read,
                    evidence: row.finding,
                },
            };
            PartRow::below(&**doc, row.route, body, row.held)
        }));
        door_rows.extend(coincidences.into_iter().map(|row| {
            let body = a::Pinned {
                pin: row.pin,
                finding: row.rows,
            };
            PartRow::below(&**doc, row.route, body, Arc::default())
        }));
        Ok(Ok(PartValue {
            sym: Arc::default(),
            need: evaluation.work_need(),
            interference: Arc::new(interference),
            at_rest: Arc::new(at_rest),
            door_rows: Arc::new(door_rows),
            refused,
            body: super::Framed::in_frame(Arc::new(product.body), product.frame),
            names: Arc::new(product.names),
            carry: super::Carry {
                parts,
                pieces,
                censused: true,
                ..super::Carry::default()
            },
        }))
    }
}

/// **The parts an evaluation instantiates**: what its nodes read, by
/// `&`, from any thread. A place for each, filled once, by the step that
/// enters the part, before any instance of it runs.
pub(crate) struct Reached<T: topo::AtRestPolicy + Decide>(
    BTreeMap<(DocRef, u64), OnceLock<Answered<T>>>,
);

impl<T: topo::AtRestPolicy + Decide> Reached<T> {
    /// Every part entered already.
    fn of(rows: Rows<T>) -> Self {
        Self(
            (rows.into_iter())
                .map(|(key, row)| (key, OnceLock::from(row)))
                .collect(),
        )
    }

    /// A place for each of `parts`, none entered.
    pub(super) fn awaiting(parts: impl IntoIterator<Item = DocRef>, tol: Tol) -> Self {
        let bits = tol.eps().to_bits();
        Self(
            (parts.into_iter())
                .map(|part| ((part, bits), OnceLock::new()))
                .collect(),
        )
    }

    /// `doc_ref` is entered, as `row`.
    pub(super) fn fill(&self, doc_ref: DocRef, tol: Tol, row: Answered<T>) {
        let place = self.0.get(&(doc_ref, tol.eps().to_bits()));
        let filled = place.map(|place| place.set(row).is_ok());
        assert_eq!(filled, Some(true), "a part is entered once: {doc_ref:?}");
    }

    /// The row `doc_ref` has at `tol`'s ε. A reference with no place was
    /// not to be entered: [`PartFault::NotEntered`].
    ///
    /// # Panics
    ///
    /// Where the part has a place and is not entered yet: the reader has
    /// no instance of it upstream, and would read what the schedule
    /// happened to have reached.
    pub(crate) fn get(&self, doc_ref: &DocRef, tol: Tol) -> Answered<T> {
        self.row(&(*doc_ref, tol.eps().to_bits()))
            .cloned()
            .unwrap_or(Err(PartFault::NotEntered))
    }

    fn row(&self, key: &(DocRef, u64)) -> Option<&Answered<T>> {
        let place = self.0.get(key)?;
        assert!(
            place.get().is_some(),
            "a part is read before it is entered: {:?}",
            key.0
        );
        place.get()
    }

    /// Whether this run's row for `doc_ref` at `tol`'s ε is the one
    /// `prior` carried: [`PartStore::enter`] takes a reused row from the
    /// prior by clone, so the two share their [`Refusals`]. A row built
    /// here, or faulted, is not.
    pub(crate) fn carried_from(&self, prior: &Carried<T>, doc_ref: &DocRef, tol: Tol) -> bool {
        let key = (*doc_ref, tol.eps().to_bits());
        match (self.row(&key), prior.rows.get(&key)) {
            (Some(Ok(ours)), Some(theirs)) => Arc::ptr_eq(&ours.refused, &theirs.refused),
            _ => false,
        }
    }
}

/// **The successful rows an evaluation carries for the next**
/// ([`PartStore::enter`]): the next run that names it as its
/// prior takes each row its own census names from here instead of
/// evaluating the part again.
pub(crate) struct Carried<T: topo::AtRestPolicy + Decide> {
    rows: BTreeMap<(DocRef, u64), PartValue<T>>,
    /// Each part's charge ([`PartStore::charge`]), a function of the
    /// pinned content alone, so a later run charges a part it knows
    /// without resolving it again.
    costs: Costs,
}

/// **The parts one run read, answered again**
/// ([`super::Evaluation::parts_as_read`]): the document that run read for
/// each reference it built, and its own resolver for any other. It holds
/// the documents and not the run.
#[derive(Debug)]
pub(crate) struct AsRead {
    pub(crate) read: BTreeMap<DocRef, Arc<ProfileDoc>>,
    pub(crate) beside: Arc<dyn PartResolver>,
}

impl PartResolver for AsRead {
    fn resolve(
        &self,
        doc_ref: &DocRef,
        tol: Tol,
    ) -> Result<ProfileDoc, crate::part::ResolveFailure> {
        match self.read.get(doc_ref) {
            Some(doc) => Ok(ProfileDoc::clone(doc)),
            None => self.beside.resolve(doc_ref, tol),
        }
    }
}

/// A document's own families' listing steps against a remainder, `None`
/// past it ([`super::evaluate`]'s, over the document's nominal
/// environment): what [`PartStore::charge`] charges each build.
pub(crate) type OwnSteps<'o> =
    dyn FnMut(&ProfileDoc, u64) -> Result<Option<u64>, super::Canceled> + 'o;

/// A part's charge by its row's key: the listing steps of building it,
/// its own families' and every build below it ([`PartStore::charge`]).
type Costs = BTreeMap<(DocRef, u64), Charge>;

/// What building one part lists.
#[derive(Clone, Copy)]
struct Charge {
    steps: u64,
    /// Whether a part below was not found, and so is not counted.
    lacks: bool,
}

impl<T: topo::AtRestPolicy + Decide> Clone for Carried<T> {
    fn clone(&self) -> Self {
        Self {
            rows: self.rows.clone(),
            costs: self.costs.clone(),
        }
    }
}

impl<T: topo::AtRestPolicy + Decide> Carried<T> {
    /// No row carried: a nested evaluation, or one that entered none.
    pub(crate) fn none() -> Self {
        Self {
            rows: BTreeMap::new(),
            costs: Costs::new(),
        }
    }

    /// The charges `ran` knows beside these.
    pub(super) fn charged(&mut self, ran: &Self) {
        self.costs.extend(&ran.costs);
    }

    /// `row`, for the run after this one.
    pub(super) fn carry(&mut self, (key, row): Row<T>) {
        self.rows.insert(key, row);
    }

    /// **These rows and those `prior` holds beside them**, each with its
    /// charges: `None` where the two hold different builds of one part.
    pub(crate) fn beside(&self, prior: &Self) -> Option<Self> {
        let one = |(key, ours): (&(DocRef, u64), &PartValue<T>)| {
            prior
                .rows
                .get(key)
                .is_none_or(|theirs| Arc::ptr_eq(&ours.refused, &theirs.refused))
        };
        self.rows.iter().all(one).then(|| {
            let (mut rows, mut costs) = (prior.rows.clone(), prior.costs.clone());
            rows.extend(self.rows.iter().map(|(&key, row)| (key, row.clone())));
            costs.extend(&self.costs);
            Self { rows, costs }
        })
    }

    /// The carried rows' keys, in order.
    pub(crate) fn keys(&self) -> impl Iterator<Item = (DocRef, u64)> + '_ {
        self.rows.keys().copied()
    }

    /// The document the carried rows' builds read for each reference: a
    /// carried row's own, and every one its build entered at any depth
    /// below it ([`Refusals::parts`]).
    pub(crate) fn documents(&self) -> BTreeMap<DocRef, Arc<ProfileDoc>> {
        let mut read = BTreeMap::new();
        let mut seen = BTreeSet::new();
        let mut stack: Vec<((DocRef, u64), &Refusals)> = self
            .rows
            .iter()
            .map(|(&key, value)| (key, value.refused.as_ref()))
            .collect();
        while let Some((key, refused)) = stack.pop() {
            if seen.insert(key) {
                read.entry(key.0)
                    .or_insert_with(|| Arc::clone(&refused.doc));
                stack.extend(refused.parts.iter().filter_map(|(&key, row)| {
                    row.as_ref().ok().map(|refused| (key, refused.as_ref()))
                }));
            }
        }
        read
    }

    /// The document a carried row's build read for `part`, at any depth
    /// ([`Self::documents`]'s, for one reference); `None` where none did.
    pub(crate) fn document(&self, part: &DocRef) -> Option<&Arc<ProfileDoc>> {
        let mut seen = BTreeSet::new();
        let mut level: Vec<(&(DocRef, u64), &Refusals)> = self
            .rows
            .iter()
            .map(|(key, value)| (key, value.refused.as_ref()))
            .collect();
        while !level.is_empty() {
            if let Some((_, held)) = level.iter().find(|(key, _)| key.0 == *part) {
                return Some(&held.doc);
            }
            level = level
                .into_iter()
                .filter(|(key, _)| seen.insert(**key))
                .collect::<Vec<_>>()
                .into_iter()
                .flat_map(|(_, held)| held.parts.iter())
                .filter_map(|(key, row)| row.as_ref().ok().map(|held| (key, held.as_ref())))
                .collect();
        }
        None
    }

    /// `node` of the part `key` names, refused in this row's build of
    /// record ([`super::Evaluation::plant_part_refusal`]); `false` where
    /// no row is carried for it.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn plant_refusal(&mut self, key: (DocRef, u64), node: RecipeNodeId) -> bool {
        let Some(row) = self.rows.get_mut(&key) else {
            return false;
        };
        let mut nodes = row.refused.nodes.clone();
        nodes.insert(node);
        row.refused = Arc::new(Refusals {
            doc: Arc::clone(&row.refused.doc),
            allowance: row.refused.allowance,
            nodes,
            parts: Arc::clone(&row.refused.parts),
        });
        true
    }

    /// The row `key` names, no longer carried
    /// ([`super::Evaluation::forget_part`]); `false` where none was.
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn forget(&mut self, key: (DocRef, u64)) -> bool {
        self.rows.remove(&key).is_some()
    }

    /// **Each carried row's evaluation, as a build of record**: what a
    /// dual bound to the evaluation carrying these rows binds each part
    /// to ([`PartStore::with_record`]). Only rows that built are
    /// carried, so a part whose row faulted has no entry.
    pub(crate) fn records(&self) -> PartRecords {
        self.rows
            .iter()
            .map(|(&key, value)| (key, Ok(Arc::clone(&value.refused))))
            .collect()
    }
}

impl<T: topo::AtRestPolicy + Decide> core::fmt::Debug for Carried<T> {
    /// The carried rows' document references; the charges are not
    /// dumped.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { rows, costs: _ } = self;
        f.debug_set()
            .entries(rows.keys().map(|(r, _)| r))
            .finish_non_exhaustive()
    }
}

/// **The one census of what a document's evaluation can ask its part
/// table for**: the reference `id` instantiates, when `id` is an
/// instantiate node. Both askers read it: the instantiate node's own op
/// (`wire::wire_instantiate_part`) and the mate solve's reach over a
/// member's instance (`mate::solve`'s `part_of`, which the lever's
/// `pair_reach` and a face-based side's face pose both ask through).
/// Every reference it names is entered before the document evaluates,
/// and the table refuses any other ask ([`PartFault::NotEntered`]).
pub(crate) fn instantiated<P>(doc: &crate::Doc<P>, id: RecipeNodeId) -> Option<DocRef> {
    match doc.node(id) {
        Some(crate::node::Node::InstantiatePart { doc_ref, .. }) => Some(*doc_ref),
        _ => None,
    }
}

/// A document on the descent stack: resolved, and waiting for the
/// parts it instantiates.
struct Entered<T: topo::AtRestPolicy + Decide> {
    doc_ref: DocRef,
    doc: Arc<ProfileDoc>,
    /// Its `InstantiatePart` references in document order, repeats
    /// included; `next` is how far the descent has read them.
    refs: Vec<DocRef>,
    next: usize,
    reached: Rows<T>,
    /// The references the charge counted below this document, which,
    /// like the rows the build entered, it counts once.
    seen: std::collections::BTreeSet<(DocRef, u64)>,
    /// Whether the charge did not find a part below.
    lacks: bool,
}

impl<T: topo::AtRestPolicy + Decide> Entered<T> {
    /// Enters `doc_ref` from the document at the end of `path`, or says
    /// why it cannot be entered.
    fn enter(
        resolver: &Arc<dyn PartResolver>,
        path: &[DocRef],
        doc_ref: &DocRef,
        tol: Tol,
    ) -> Result<Self, PartFault> {
        // The cycle, decided structurally and named: the loop runs from
        // the reference's earlier appearance to this repeat of it.
        if let Some(at) = path.iter().position(|r| r == doc_ref) {
            let mut cycle = path[at..].to_vec();
            cycle.push(*doc_ref);
            return Err(PartFault::ReferenceCycle { cycle });
        }
        if path.len() >= MAX_DEPTH {
            return Err(PartFault::DepthExceeded);
        }
        let doc = resolver
            .resolve(doc_ref, tol)
            .map_err(|e| PartFault::Unresolved {
                fault: e.fault,
                message: e.message,
            })?;
        let refs = if super::recorded_at_process_eps(&doc, tol) {
            doc.ids()
                .iter()
                .filter_map(|&id| instantiated(&doc, id))
                .collect()
        } else {
            Vec::new()
        };
        Ok(Self {
            doc_ref: *doc_ref,
            doc: Arc::new(doc),
            refs,
            next: 0,
            reached: BTreeMap::new(),
            seen: std::collections::BTreeSet::new(),
            lacks: false,
        })
    }

    /// The next reference this document instantiates that has no row
    /// yet, nor a charge.
    fn next_unreached(&mut self, eps_bits: u64) -> Option<DocRef> {
        while let Some(r) = self.refs.get(self.next).copied() {
            self.next += 1;
            let key = (r, eps_bits);
            if !self.reached.contains_key(&key) && !self.seen.contains(&key) {
                return Some(r);
            }
        }
        None
    }
}

/// Turns the referenced document's product refusal into a fault that
/// still NAMES its cause.
///
/// A failed node, and a poisoned node's failed ancestor, hold their
/// refusal in the nested evaluation, which is local to the resolution
/// and cannot be reached from the caller. So the evaluation is taken
/// here by value and the failure is moved out of it: the fault carries
/// the very refusal the part's evaluation raised, a seam fault any
/// number of documents down included.
///
/// Every OTHER refusal crosses whole ([`PartFault::PartProduct`]).
///
/// `part` is the document evaluated, at the version its reference pins:
/// the fault keeps the nodes it names as `part` holds them
/// ([`PartFault::held`]), the one place the pinned part is in hand.
fn product_fault<T: topo::AtRestPolicy + Decide>(
    error: crate::product::ProductError,
    mut evaluation: super::Evaluation<T>,
    part: &ProfileDoc,
) -> PartFault {
    use super::NodeStanding;
    // Each arm is built from its held nodes: once to say its sentence
    // over `part`, recording what it names, and once holding them.
    type Arm = Box<dyn Fn(Arc<HeldNodes>) -> PartFault>;
    let unrecorded = |node: RecipeNodeId| -> Arm {
        Box::new(move |held| PartFault::PartProductFailureUnrecorded { node, held })
    };
    let mut refusal_at = |failed: RecipeNodeId| match evaluation.nodes.remove(&failed) {
        // Taken out of the evaluation, which nothing else holds.
        Some(result) => match Arc::unwrap_or_clone(result) {
            super::NodeResult::Failed(failure) => Ok(super::NodeRefusal::from(failure.kind)),
            _ => Err(failed),
        },
        None => Err(failed),
    };
    let arm: Arm = match error {
        crate::product::ProductError::Read(NodeStanding::Failed { node }) => {
            match refusal_at(node) {
                Ok(refusal) => Box::new(move |held| PartFault::PartProductFailed {
                    node,
                    refusal: refusal.clone(),
                    held,
                }),
                Err(failed) => unrecorded(failed),
            }
        }
        crate::product::ProductError::Read(NodeStanding::Poisoned { node, through }) => {
            match refusal_at(through) {
                Ok(refusal) => Box::new(move |held| PartFault::PartProductPoisoned {
                    node,
                    through,
                    refusal: refusal.clone(),
                    held,
                }),
                Err(failed) => unrecorded(failed),
            }
        }
        _ => {
            let refusal: crate::product::ProductRefusal = error.into();
            Box::new(move |held| PartFault::PartProduct {
                refusal: refusal.clone(),
                held,
            })
        }
    };
    let held = crate::spoken::held_within(&InPart(&arm(Arc::default())), part, &evaluation);
    arm(Arc::new(held))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{PartFault, PartStore, Reached};
    use crate::ProfileDoc;
    use crate::ident::{ContentPin, DocRef, DocumentId};
    use crate::part::{PartResolver, ResolveFailure, ResolveFault};
    use geom_core::Tol;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A resolver that counts its calls and resolves nothing.
    #[derive(Debug, Default)]
    struct Counting(AtomicUsize);

    impl PartResolver for Counting {
        fn resolve(&self, _: &DocRef, _: Tol) -> Result<ProfileDoc, ResolveFailure> {
            self.0.fetch_add(1, Ordering::Relaxed);
            Err(ResolveFailure {
                fault: ResolveFault::Unresolved,
                message: "the counting resolver holds no document".into(),
            })
        }
    }

    fn doc_ref(seed: &str) -> DocRef {
        DocRef {
            id: DocumentId::derive(seed),
            pin: ContentPin([1; 32]),
        }
    }

    /// **A fault in the part's product is said in the host as the
    /// part's**: every class whose act is the part author's ends in
    /// "open the part and …", and none carries the part's own recourse,
    /// which in the host's window reads as the host's. Goes red if an
    /// arm forwards the gather's own recourse again, or drops the part.
    #[test]
    fn a_product_fault_points_at_the_part_for_every_class_whose_act_is_the_parts() {
        use crate::product::{ProductError, ProductRefusal};
        let said = |error: ProductError| {
            PartFault::PartProduct {
                refusal: ProductRefusal::from(error),
                held: Arc::default(),
            }
            .to_string()
        };
        assert_eq!(
            said(ProductError::EmptyProduct),
            "the part has no product. Recourse: open the part and add a body to its product",
            "the empty slot"
        );
        assert_eq!(
            said(ProductError::StrandedProduct {
                read: crate::VarId::WORLD
            }),
            "the part has no product: the product reads a body that is gone. Recourse: open \
             the part and set its product to a live body",
            "the stranded read"
        );
        assert_eq!(
            said(ProductError::ProductOutsideWorld {
                read: crate::VarId::WORLD
            }),
            "the part has no product: the product reads a body outside the world. Recourse: \
             open the part and set its product to a body in the world",
            "the read outside the world"
        );
        // A finding whose ending is a defect keeps it, and the host adds
        // no recourse of its own beside it.
        let finding = topo::ValidationError::ScaffoldAtRest {
            edge: topo::EdgeKey::default(),
        };
        let invalid = said(ProductError::ProductInvalid {
            findings: topo::NotFinished::for_tests(vec![finding]),
        });
        assert!(
            invalid.starts_with("the part has no product: the product does not finish:\n  ")
                && invalid.contains("There is no way through")
                && !invalid.contains("Recourse:"),
            "the finding with its defect ending, and no recourse added: {invalid}"
        );
    }

    /// **A gate finding whose recourse is an authoring act sends the
    /// host to the part** (reviewer row, PR 9272): a part whose product
    /// reaches past the session box is refused by the gate with "place
    /// the geometry nearer the origin, or model it at a smaller size",
    /// the part author's to do in the part's frame. The host says the
    /// box is passed and that the way out is in the part; the act stays
    /// in the part, where moving the instance would not repair it.
    #[test]
    fn a_product_past_the_session_box_points_at_the_part() {
        use crate::product::{ProductError, ProductRefusal};
        let walls = topo::PastWalls::new(vec![topo::PastWall {
            wall: topo::BoxWall::ALL[0],
            margin: geom_core::MarginDiag::value(-1.0),
        }])
        .expect("one wall");
        let finding = topo::ValidationError::OutsideSessionBox { walls };
        let own = finding.render(geom_brep::recourse::Reading::AtRest);
        assert!(
            own.contains("Recourse: place the geometry nearer the origin"),
            "the premise: in the part, the finding's act is an authoring act: {own}"
        );
        let said = PartFault::PartProduct {
            refusal: ProductRefusal::from(ProductError::ProductInvalid {
                findings: topo::NotFinished::for_tests(vec![finding]),
            }),
            held: Arc::default(),
        }
        .to_string();
        assert!(
            said.contains("session box") && !said.contains("place the geometry"),
            "the host says what is wrong and not the part's act: {said}"
        );
        assert!(
            said.ends_with("Recourse: open the part, which says what to do"),
            "the way out is in the part: {said}"
        );
    }

    /// **Over every finding the gate can refuse a part's product with,
    /// the host's sentence states exactly one ending, and it is the
    /// host's own** (the reviewer's row, PR 9272 round 2, turned to the
    /// rule): either "open the part, which says what to do", or the
    /// finding's defect ending, kept as it is. No act written for the
    /// part's author is said in the host, so none can read as the
    /// host's, or as nonsense spliced after "open the part and".
    #[test]
    fn every_gate_finding_is_said_in_the_host_with_one_ending_its_own() {
        use crate::product::{ProductError, ProductRefusal};
        let host = format!("Recourse: {}", super::OPEN_THE_PART);
        for (label, finding) in topo::test_support::validation_error_samples() {
            let said = PartFault::PartProduct {
                refusal: ProductRefusal::from(ProductError::ProductInvalid {
                    findings: topo::NotFinished::for_tests(vec![finding]),
                }),
                held: Arc::default(),
            }
            .to_string();
            let acts = said.matches("Recourse: ").count();
            let defects = said.matches("There is no way through").count();
            assert_eq!(acts + defects, 1, "{label}: one ending: {said}");
            assert!(
                acts == 0 || said.ends_with(&host),
                "{label}: the act said is the host's own: {said}"
            );
        }
    }

    /// A table with no place for a reference answers the typed kernel
    /// defect; a place answers the row it was filled with. A reference
    /// the resolver refuses is asked of it once, evaluates nothing, and
    /// is not carried for the next run.
    #[test]
    fn a_table_miss_refuses_not_entered_and_a_refused_part_evaluates_nothing() {
        let counting = Arc::new(Counting::default());
        let resolver: Arc<dyn PartResolver> = counting.clone();
        let (asked, tol) = (doc_ref("parts-unit-asked"), Tol::witness());

        let table = Reached::<f64>::awaiting([asked], tol);
        assert!(
            matches!(
                table.get(&doc_ref("parts-unit-other"), tol),
                Err(PartFault::NotEntered)
            ),
            "a table's miss is the kernel defect"
        );

        let defaults = super::super::EvalOptions::default();
        let store = PartStore::<f64>::new(Some(&resolver), defaults.boolean_sweep, tol);
        let entered = store.enter(asked, None, &super::super::CancelToken::new(), tol);
        assert_eq!(counting.0.load(Ordering::Relaxed), 1);
        assert!(entered.built.is_empty() && !entered.carried);
        let Ok(row) = entered.row else {
            panic!("nothing canceled the run");
        };
        table.fill(asked, tol, row);
        assert!(
            matches!(table.get(&asked, tol), Err(PartFault::Unresolved { .. })),
            "this resolver refuses the reference"
        );
    }

    /// **A part read before it is entered is a defect of the schedule**,
    /// and never an answer.
    #[test]
    #[should_panic(expected = "a part is read before it is entered")]
    fn a_part_read_before_it_is_entered_panics() {
        let (asked, tol) = (doc_ref("parts-unit-asked"), Tol::witness());
        let _ = Reached::<f64>::awaiting([asked], tol).get(&asked, tol);
    }
}
