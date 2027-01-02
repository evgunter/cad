//! **What a failure offers** — the one map from a failure to the acts
//! its recourse names that this viewer can take (DESIGN
//! `[one-way.places]`, "A refusal's recourse"): [`offers`].
//!
//! A failure's acts come in three kinds:
//! - an [`Offer`] drawn beside it: a [`Commit`] (one click, one undo, its
//!   op filled from what the failure carries as data), a [`Lead`] (opens
//!   the form that act is authored in, pre-filled with what the failure
//!   determines, the rest left to the person), or an act it types that
//!   no door of this viewer takes, said in plain words with no control
//!   ([`Unoffered`]), covering only its own clause;
//! - a [`Heard`] lead, taken as the refusal that makes it is heard: the
//!   form opens at once, so it is never in a drawn list.
//!
//! **Staleness.** An offer is drawn when what it was read from
//! describes what its op acts on. A document-editing offer is read off
//! a landed run only through a [`Ran`], which only [`Current`] hands
//! out, and only while that run is the committed document's
//! ([`crate::session::DocSession::whole_run`]); words answer the failure
//! and are read off any run ([`node_words`]); a refusal's acts answer
//! the batch that was refused; re-evaluating is always current. No
//! offer carries a generation to its door: each door keeps its own
//! check, and an offer taken in a frame an earlier op of which moved the
//! document is dropped (`ViewerApp::perform_batch`).
//!
//! Every match below is exhaustive, so a failure kind added to the
//! kernel or the session fails to compile here until it is answered; a
//! catch-all arm is a lint error in this module, so none can be added.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

#![deny(clippy::wildcard_enum_match_arm)]

use pncad::document::{
    CarriedAssertion, CheckEvidence, CheckFinding, DocumentId, FailureLever, LeverRefusal,
    MateFault, NodeError, NodeErrorKind, OpposedPair, ParseError, PathSweepRefusal, ProductError,
    ProductErrorKind, RecipeNodeId, ResolveFault, SlotId, StoodBy, VarName, pose,
};
use pncad::workspace::WorkspaceError;

use crate::nodes::{Settled, Waits};
use crate::parts::Standing;
use crate::session::{AnywayChoice, Current, HeadChoice, Refusal, SaveChoice, SessionOp};

/// **One act drawn beside a failure.**
#[derive(Debug, Clone, PartialEq)]
pub enum Offer {
    /// One click, one undo.
    Commit(Box<Commit>),
    /// Opens the act's form, pre-filled.
    Lead(Lead),
    /// An act whose trial has not answered: its label, greyed.
    Checking(String),
    /// An act the failure names that this viewer has no door for.
    Unoffered(Unoffered),
    /// What the last run's trial left in words, while this run's has not
    /// answered: greyed, as a button is.
    LastSaid(Unoffered),
}

/// **An act taken in one click**: the op, and the label of its control.
#[derive(Debug, Clone, PartialEq)]
pub struct Commit {
    /// The control's label: the act, as the recourse names it.
    pub label: String,
    /// What the control says on hover, where the act does more than its
    /// label says.
    pub hover: Option<&'static str>,
    /// What the click performs.
    pub op: SessionOp,
}

/// **A form a drawn offer opens**, with what the failure determines
/// filled in.
#[derive(Debug, Clone, PartialEq)]
pub enum Lead {
    /// The assertion tool, a `Gap` bounded from above, its two seats
    /// the faces an interference's quieting `Gap` is written over
    /// ([`crate::combine::AssertionTool::led`]). How far below zero is
    /// the person's.
    AssertGap {
        /// The two faces, as the kernel minted their references.
        pair: Box<OpposedPair>,
        /// The control's label.
        label: String,
    },
    /// The placement editor on a placement whose bundle the mate solve
    /// refused, overconstrained or leaving a freedom unwritten: the
    /// edit its recourse names (strike a constraint, write a freedom)
    /// is the editor's.
    EditPlacement {
        /// The placement.
        placement: RecipeNodeId,
        /// The control's label.
        label: String,
    },
    /// **A slot's field, for a failure whose lever it is**: the node
    /// selected and the field focused, a value the failing decision's
    /// door built stated beside it. The value is the
    /// person's: a bound is not a value anyone would keep.
    Slot {
        /// The node.
        node: RecipeNodeId,
        /// The slot.
        slot: SlotId,
        /// A value the decision's door built, where it built one.
        builds: Option<pncad::geom_core::Told>,
        /// The units the failure is told in, the field's written unit
        /// first ([`pncad::document::Failure::notation`]), which the
        /// bound is said in.
        written: pncad::document::WrittenUnits,
        /// The control's label.
        label: String,
    },
}

impl Lead {
    /// The way out of the open tool that taking it is
    /// (`Drafts::take_lead`).
    pub(crate) fn way(&self) -> crate::tools::Way {
        use crate::tools::{ToolKind, Way};
        match self {
            Self::AssertGap { .. } => Way::Open(ToolKind::Assertion),
            Self::EditPlacement { .. } => Way::Open(ToolKind::Place),
            Self::Slot { .. } => Way::Leave,
        }
    }
}

/// **A form a refusal opens as it is heard**, filled with what the
/// refusal determines.
#[derive(Debug, Clone, PartialEq)]
pub enum Heard {
    /// The add-variable form, its name the one a refused expression
    /// read; the variable's dimension is the person's, since the
    /// expression's context does not determine it.
    CreateVariable {
        /// The name to create.
        name: VarName,
    },
    /// The placement editor on a copy whose target change a door held
    /// over the copy's own constraints, its target set to the door's,
    /// so the rows reading the old space are marked and the strike
    /// offered.
    HoldTarget {
        /// The copy's placement.
        placement: RecipeNodeId,
        /// The target the door was asked for.
        target: crate::session::PlaceTarget,
    },
}

/// **An act a failure types that this viewer has no door for**, said
/// in plain words instead of drawn as a control.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unoffered {
    /// The tolerance: no door of this viewer edits it, and a session's
    /// ε is fixed when it is opened.
    Tolerance,
    /// The frame a sweep's profile is drawn on, where that frame is no
    /// one datum's (a face's chart, a frame built from poses): edited on
    /// the profile's node.
    ProfileFrame,
    /// A sweep's lift along its profile's `z`: edited on the sweep's
    /// node.
    Lift,
    /// A mirror's plane: edited on the mirror's node.
    Reflection,
    /// Copies too far apart to combine in one operation: no one value
    /// brings them together, and no frame is chosen that would.
    FarApart,
    /// A failure's lever no door of this viewer takes, in the words the
    /// evaluation layer gives it ([`FailureLever::Words`]).
    Said(&'static str),
    /// The product reads a body outside the world, and no one press
    /// brings it in without raising another failure.
    NoPressIntoTheWorld,
    /// The steps an act's own refusal names, where no one press answers
    /// the failure.
    Steps(String),
}

impl Unoffered {
    /// The words, covering this act alone.
    pub fn words(&self) -> &str {
        match self {
            Self::Tolerance => {
                "this viewer cannot change the tolerance: a session's tolerance is fixed when \
                 the document is opened"
            }
            // The kernel's own recourse for each, one spelling for the
            // refusal's sentence and these words.
            Self::ProfileFrame => StoodBy::ProfileFrame { datum: None }.recourse(),
            Self::Lift => StoodBy::Lift.recourse(),
            Self::Reflection => StoodBy::Reflection.recourse(),
            Self::FarApart => StoodBy::ComputingFrame { operands: None }.recourse(),
            Self::Said(words) => words,
            Self::NoPressIntoTheWorld => {
                "no one press brings what the product reads into the world: take the body outside \
                 it out of the product, answer the failures it has there, then add it again"
            }
            Self::Steps(steps) => steps,
        }
    }
}

impl Offer {
    /// The commit of `op`, its control labelled `label`.
    pub fn commit(label: impl Into<String>, op: SessionOp) -> Self {
        Self::Commit(Box::new(Commit {
            label: label.into(),
            hover: None,
            op,
        }))
    }

    /// **The value a lead states beside its control** — "49.9 mm
    /// builds" beside a radius whose door built 49.9 mm in the refused
    /// one's place — told in the failure's notation for a reader working
    /// in `notation`; `None` for any other offer.
    pub fn bound(&self, notation: crate::props::Notation) -> Option<String> {
        use pncad::geom_core::Tell as _;
        let Self::Lead(Lead::Slot {
            builds: Some(size),
            written,
            ..
        }) = self
        else {
            return None;
        };
        Some(format!("{} builds", size.told_in(written.over(notation))))
    }

    /// **The act alone, for a control beside a finding that has just said
    /// what it is of**: what the assertion it writes would make of that.
    /// `None` for an act whose label names no more than it.
    pub fn act(&self) -> Option<&'static str> {
        use pncad::document::MeasureVerb;
        match self {
            Self::Commit(commit) => {
                if let SessionOp::AssertQuieting { quieting } = &commit.op {
                    return Some(match quieting.measure() {
                        MeasureVerb::Solids => "Assert this many pieces",
                        MeasureVerb::Distance
                        | MeasureVerb::Angle
                        | MeasureVerb::Gap
                        | MeasureVerb::Diameter => "Assert that this holds",
                    });
                }
                matches!(commit.op, SessionOp::Recount { .. })
                    .then_some("Change the asserted number")
            }
            Self::Lead(Lead::AssertGap { .. }) => Some("Assert a negative Gap…"),
            Self::Lead(Lead::EditPlacement { .. } | Lead::Slot { .. })
            | Self::Checking(_)
            | Self::Unoffered(_)
            | Self::LastSaid(_) => None,
        }
    }

    /// The control's label, `None` for words.
    pub fn label(&self) -> Option<&str> {
        match self {
            Self::Commit(commit) => Some(&commit.label),
            Self::Lead(
                Lead::AssertGap { label, .. }
                | Lead::EditPlacement { label, .. }
                | Lead::Slot { label, .. },
            ) => Some(label),
            Self::Checking(label) => Some(label),
            Self::Unoffered(_) | Self::LastSaid(_) => None,
        }
    }

    /// Its words, where it is no control.
    pub fn words(&self) -> Option<&str> {
        match self {
            Self::Unoffered(act) | Self::LastSaid(act) => Some(act.words()),
            Self::Commit(_) | Self::Lead(_) | Self::Checking(_) => None,
        }
    }
}

/// **What a failure offers**: the acts drawn beside it, and the leads
/// taken as it is heard.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Offers {
    /// Drawn beside the failure.
    pub drawn: Vec<Offer>,
    /// Taken as the failure is heard.
    pub heard: Vec<Heard>,
}

impl Offers {
    fn drawn(drawn: Vec<Offer>) -> Self {
        Self {
            drawn,
            heard: Vec::new(),
        }
    }
}

/// **A failure the viewer can be asked what it offers.**
#[derive(Clone, Copy)]
pub enum Failure<'a> {
    /// A failure the landed run reports, while it is the committed
    /// document's run.
    Run(Ran<'a>),
    /// A batch the session refused.
    Refused(&'a Refusal),
    /// The run was cancelled and the picture shows an older document.
    Canceled,
}

/// **A failure a current run reports**, as only [`Current`] hands one
/// out ([`Current::finding`], [`Current::gather_refusal`], [`Current::node`]):
/// what it was read from is the run whose document its offers act on.
#[derive(Clone, Copy)]
pub struct Ran<'a> {
    current: Current<'a>,
    what: What<'a>,
}

/// What a [`Ran`] is.
#[derive(Clone, Copy)]
enum What<'a> {
    Finding(&'a CheckFinding),
    Product(&'a ProductError),
    Node(&'a NodeError),
}

impl<'a> Ran<'a> {
    /// `finding`, of `current`'s report.
    pub(crate) fn finding(current: Current<'a>, finding: &'a CheckFinding) -> Self {
        Self {
            current,
            what: What::Finding(finding),
        }
    }

    /// `fault`, `current`'s gather refusal.
    pub(crate) fn gather_refusal(current: Current<'a>, fault: &'a ProductError) -> Self {
        Self {
            current,
            what: What::Product(fault),
        }
    }

    /// A node's own failure `error`, in `current`'s evaluation.
    pub(crate) fn node(current: Current<'a>, error: &'a NodeError) -> Self {
        Self {
            current,
            what: What::Node(error),
        }
    }
}

/// The label of the control that adds a body to the product.
pub const ADD_TO_THE_PRODUCT: &str = "Add to the product";

/// The label of the control that brings the product into the world, while
/// what it brings is being read.
const BRING_INTO_THE_WORLD: &str = "Bring into the world";

/// **The name the pin's recourse gives the accept**
/// (`pncad::workspace::NOT_HELD_RECOURSE`, "record the \"accept
/// updated version\" edit"), which the control's label begins with, so
/// the failure and the control name one act.
pub const ACCEPT_UPDATED_VERSION: &str = "Accept updated version";

/// **The label of the control that writes a creation once per member**
/// of the family its seat for one body was handed
/// ([`SessionOp::EachMember`]), which the refusal's own words name.
pub const EACH_MEMBER: &str = "Each member";

/// The label of the control that puts a bend where an arc of a swept path
/// makes its one corner ([`crate::sketch::corner_arcs`]).
pub const BEND_HERE: &str = "bend smoothly there";

/// What [`BEND_HERE`] says on hover.
const BEND_MOVES_THE_END: &str = "Each arc leaves along the leg before it and keeps its turn, so its end moves. A \
     later step that ends at a point, an arc that is not bent too, keeps the point and changes \
     shape.";

/// The label of the control that re-evaluates after a cancel.
pub const REEVALUATE: &str = "Re-evaluate";

/// The label of the control that opens a refused bundle's placement
/// editor.
pub const EDIT_THE_PLACEMENT: &str = "Edit the placement";

/// **The offers `failure` makes**, in the order its recourse names them.
pub fn offers(failure: Failure<'_>) -> Offers {
    match failure {
        Failure::Run(Ran { current, what }) => Offers::drawn(match what {
            What::Finding(finding) => finding_offers(current, finding),
            What::Product(fault) => product_offers(current, fault),
            What::Node(error) => node_offers(current, error),
        }),
        Failure::Refused(refusal) => refusal_offers(refusal),
        // A cancel stops the run of the document as it stands, so the
        // same document re-evaluates whatever it is now.
        Failure::Canceled => Offers::drawn(vec![Offer::commit(REEVALUATE, SessionOp::Reevaluate)]),
    }
}

/// A check finding's offers: the assertion it carries, new or changed
/// ([`CheckFinding::carried_assertion`], the one source of whether it
/// offers one), and an unused body's product door.
fn finding_offers(current: Current<'_>, finding: &CheckFinding) -> Vec<Offer> {
    let doc = current.doc();
    let by = current.speaker();
    // The assertion the kernel minted by the rule that quiets the row,
    // authored as it is: never seats built from the finding's cell
    // names, which are keyed by the `⊔` that gathered them.
    let assertion = finding
        .carried_assertion()
        .and_then(|carried| match carried {
            CarriedAssertion::Claim(quieting) => landing(
                current,
                format!("Assert {}", crate::nodes::said_in(doc, &quieting.said(by))),
                SessionOp::AssertQuieting {
                    quieting: quieting.clone(),
                },
            ),
            CarriedAssertion::Recount(recount) => landing(
                current,
                format!("Change {}", crate::nodes::said_in(doc, &recount.said(by))),
                SessionOp::Recount {
                    recount: recount.clone(),
                },
            ),
            CarriedAssertion::Pair(pair) => Some(Offer::Lead(Lead::AssertGap {
                label: format!(
                    "Assert a negative Gap between {}…",
                    crate::nodes::said_in(doc, &pair.said(by))
                ),
                pair: Box::new(pair.clone()),
            })),
        });
    // The body is offered to the product where the finding's node has
    // one to add ([`crate::world::has_a_body_to_add`]).
    let product = match &finding.evidence {
        CheckEvidence::Unused { .. } => crate::frame::finding_node(finding, doc)
            .filter(|&node| {
                crate::world::has_a_body_to_add(doc, current.run_standing(), node, None)
            })
            .and_then(|node| {
                let Settled { answer, waits } = current.product_act(node);
                added(current, Answers::Unused(node), (answer?.label, waits), node)
            }),
        // Each names an edit no one door makes (the geometry, a kernel
        // capability), is answered in a part's
        // document, or is the assertion above.
        CheckEvidence::Connectedness { .. }
        | CheckEvidence::NotAtRest { .. }
        | CheckEvidence::UnprovenCoincidence { .. }
        | CheckEvidence::Interference { .. }
        | CheckEvidence::CarriedInterference { .. }
        | CheckEvidence::CarriedCoincidence { .. }
        | CheckEvidence::AtRest { .. } => None,
    };
    assertion.into_iter().chain(product).collect()
}

/// **A failure an act answers**, as [`crate::session::DocSession::clears`] looks for it
/// after the act.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answers {
    /// The product makes no body.
    Product,
    /// The node failed.
    Node(RecipeNodeId),
    /// Nothing uses the node's body.
    Unused(RecipeNodeId),
    /// The body stands where the free-move probe moves nothing.
    Probe,
}

/// **The product door on one body**, as its controls say it.
#[derive(Debug, Clone, PartialEq)]
pub struct ProductAct {
    /// The label where the body is the pane's subject: a lone body in the
    /// world already needs no name, and every other act names what it
    /// puts there.
    pub label: String,
    /// The label where the control stands apart from the body: every
    /// body the act brings named, a lone one too.
    pub named: String,
    /// Whether it brings more to a body the product has: to a group that
    /// has its `⊔`, or to the copy of a body others are mated to since.
    pub joins: bool,
    /// Why the act does not land, in the words of its own refusal.
    pub held: Option<String>,
}

/// The output body of a node, by its port where the node draws several.
pub type BodyAsked = (RecipeNodeId, Option<u32>);

/// An act, and the failure it is offered for: `None` asks only whether it
/// lands.
pub type ActAsked = (Box<SessionOp>, Option<Answers>);

/// The sweep and the drawn leg before its refused corner, and the units
/// that a bend there is written in.
pub type BendAsked = (RecipeNodeId, usize, crate::props::Notation);

/// **The bend that a press at a swept path's corner writes.**
#[derive(Debug, Clone, PartialEq)]
pub struct Bend {
    /// What its control is called ([`bend_label`]).
    pub label: String,
    /// The edit.
    pub op: SessionOp,
}

/// **What a bend leaves its sweep refused at.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BendLeaves {
    /// A corner that was refused before the press.
    Corner,
    /// This drawn leg, or the corner into it: a corner that was clear as
    /// drawn, or an arc that the press does not bend and that is too tight,
    /// as drawn or since.
    Leg(usize),
}

/// **A question about an act not yet pressed**, answered by trying it on
/// a scratch copy of the landed document
/// ([`crate::evalseam::TrialService`]).
#[derive(Debug, Clone, PartialEq)]
pub enum Question {
    /// What the product door on a body says.
    Door(BodyAsked),
    /// Why a copy has no "Into a space of its own".
    OwnSpace(RecipeNodeId),
    /// What the one act that brings the product into the world is called.
    IntoWorld,
    /// Whether an act lands, and answers its failure.
    Act(ActAsked),
    /// Whether the loft an op makes, or matches again, builds.
    Loft(Box<SessionOp>),
    /// What a press bends at a swept path's corner.
    Bend(BendAsked),
}

/// **A [`Question`]'s answer**, with the key it was asked under.
#[derive(Debug, Clone)]
pub enum Answered {
    /// `None` for a node with no body.
    Door(BodyAsked, Option<ProductAct>),
    /// `None` where one press gives the copy one.
    OwnSpace(RecipeNodeId, Option<std::borrow::Cow<'static, str>>),
    /// The label, or the steps in words where no one press does it.
    IntoWorld(Result<String, String>),
    /// Whether it does.
    Act(ActAsked, bool),
    /// Where its sections stand, and why it does not build.
    Loft(Box<SessionOp>, crate::loftmatch::Tried),
    /// `None` where no press clears that corner.
    Bend(BendAsked, Option<Bend>),
}

/// **What a trial found of an act**, as an offer is drawn off it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Found {
    /// One press does it.
    Does,
    /// No press of it does.
    DoesNot,
    /// No press of it did on the last run, and not known of this one yet.
    DidNot,
    /// Not known yet.
    Checking,
}

/// **The act `op` as the answer to `answers`**: a button only where one
/// press lands, clears that failure and raises no other
/// ([`crate::session::DocSession::clears`]). Every act this module
/// commits for a run's failure is drawn through this or [`landing`], and
/// greyed until its trial answers.
fn cleared(
    current: Current<'_>,
    answers: Answers,
    label: impl Into<String>,
    op: SessionOp,
) -> Option<Offer> {
    found(current.clears(answers, &op), label, op)
}

/// **The act `op` where it lands**: for an act whose effect on its own
/// failure is fixed by the kernel that offers it (an assertion minted by
/// the rule that quiets its finding, the version a reference is behind),
/// and whose outcome would take a whole check of the product, or a part
/// evaluated, to see.
fn landing(current: Current<'_>, label: impl Into<String>, op: SessionOp) -> Option<Offer> {
    found(current.lands(&op), label, op)
}

/// `found` of an act whose label waits for `waits`: no press is live
/// under a label the last run gave.
fn settled(found: Found, waits: Option<Waits>) -> Found {
    match (found, waits) {
        (Found::Does, Some(_)) => Found::Checking,
        (found, _) => found,
    }
}

/// **The product door on `node`'s body as the answer to `answers`**
/// ([`cleared`]), under the door's label and what that waits for.
fn added(
    current: Current<'_>,
    answers: Answers,
    (label, waits): (String, Option<Waits>),
    node: RecipeNodeId,
) -> Option<Offer> {
    let op = SessionOp::AddToProduct { node, body: None };
    found(settled(current.clears(answers, &op), waits), label, op)
}

/// `op` as an offer, `found` what its trial says.
fn found(found: Found, label: impl Into<String>, op: SessionOp) -> Option<Offer> {
    match found {
        Found::Does => Some(Offer::commit(label, op)),
        Found::DoesNot | Found::DidNot => None,
        Found::Checking => Some(Offer::Checking(label.into())),
    }
}

/// **A product fault's offers** (D10 `[operations]`): for a slot
/// reading a body that is gone, **Add to the product** on each body
/// the picture draws outside the product that has one to add
/// ([`crate::world::has_a_body_to_add`]: a failed node has none), bodies
/// mated together offered once; for a product reading bodies outside
/// the world, the one act that answers it ([`into_the_world`]).
fn product_offers(current: Current<'_>, fault: &ProductError) -> Vec<Offer> {
    let doc = current.doc();
    match fault.kind() {
        ProductErrorKind::StrandedProduct => {
            let picture = crate::world::Picture::of(doc, current.run_standing());
            let mut offers: Vec<Offer> = Vec::new();
            for node in picture.nodes() {
                if picture.product.iter().any(|piece| piece.node == node)
                    || !crate::world::has_a_body_to_add(doc, current.run_standing(), node, None)
                {
                    continue;
                }
                let Settled { answer, waits } = current.product_act(node);
                let Some(label) = answer.map(|act| act.named) else {
                    continue;
                };
                // Any member of a group brings the whole of it.
                if offers.iter().any(|held| held.label() == Some(&label)) {
                    continue;
                }
                offers.extend(added(current, Answers::Product, (label, waits), node));
            }
            offers
        }
        ProductErrorKind::ProductOutsideWorld => vec![into_the_world(current)],
        // The product's own `⊔` lists a body outside the world after one
        // in it: the same fault, found by the `⊔` rather than the slot.
        ProductErrorKind::ReadFailed | ProductErrorKind::ReadPoisoned => {
            strays_in_the_list(current)
        }
        // A slot that reads nothing is no fault (`frame::badge_site`):
        // it draws no badge for offers to stand beside, and the bodies a
        // new document has made are offered to the product in the
        // Checks window and their own Properties.
        ProductErrorKind::EmptyProduct => Vec::new(),
        // Each is the kernel's or a piece's to answer, in its own
        // sentence: no door of the product's makes it.
        ProductErrorKind::EvaluationOfAnotherDocument
        | ProductErrorKind::UnknownNode
        | ProductErrorKind::ReadRefused
        | ProductErrorKind::Frame
        | ProductErrorKind::Graft
        | ProductErrorKind::ProductInvalid
        | ProductErrorKind::ContactLineage => Vec::new(),
    }
}

/// **The one act that brings what the product reads into the world**
/// ([`SessionOp::ProductIntoWorld`]), or, where no one press does, the
/// steps in words.
fn into_the_world(current: Current<'_>) -> Offer {
    let Settled { answer, waits } = current.into_world_label();
    let label = match answer {
        None => return Offer::Checking(BRING_INTO_THE_WORLD.to_owned()),
        Some(Err(steps)) if waits.is_some() => return Offer::LastSaid(Unoffered::Steps(steps)),
        Some(Err(steps)) => return Offer::Unoffered(Unoffered::Steps(steps)),
        Some(Ok(label)) => label,
    };
    let op = SessionOp::ProductIntoWorld;
    match settled(current.clears(Answers::Product, &op), waits) {
        Found::Does => Offer::commit(label, op),
        Found::Checking => Offer::Checking(label),
        Found::DoesNot => Offer::Unoffered(Unoffered::NoPressIntoTheWorld),
        Found::DidNot => Offer::LastSaid(Unoffered::NoPressIntoTheWorld),
    }
}

/// [`into_the_world`]'s offer where the product's own `⊔` reads a body
/// outside the world; nothing where it reads none.
fn strays_in_the_list(current: Current<'_>) -> Vec<Offer> {
    if crate::world::strays(current.doc()).is_empty() {
        return Vec::new();
    }
    vec![into_the_world(current)]
}

/// **What a node's own failure's recourse names**, as acts: one
/// exhaustive match over the failure itself.
enum NodeAct {
    /// Nothing this viewer offers.
    None,
    /// The placement editor on the placement, for its bundle.
    EditPlacement(RecipeNodeId),
    /// The placement editor on the placement, and an act with no door
    /// here.
    EditPlacementOr(RecipeNodeId, Unoffered),
    /// An act with no door here.
    Unoffered(Unoffered),
}

/// **The act a turn's lever refusal names, with no placement in hand**:
/// the tolerance's, where no orientation clears it; nothing otherwise.
fn lever_act(refusal: &LeverRefusal) -> NodeAct {
    match refusal {
        LeverRefusal::BelowZeroBand { .. } | LeverRefusal::PastRoundingReach { .. } => {
            NodeAct::Unoffered(Unoffered::Tolerance)
        }
        LeverRefusal::Reach { .. }
        | LeverRefusal::Shape { .. }
        | LeverRefusal::Carried { .. }
        | LeverRefusal::OutOfRange { .. } => NodeAct::None,
    }
}

/// **The act a box refusal's recourse names**: the placement editor on
/// the placement or the datum that stood the body there, words naming
/// any other value that did.
fn stood_act(stood: StoodBy) -> NodeAct {
    match stood {
        StoodBy::Placement { placement }
        | StoodBy::ProfileFrame {
            datum: Some(placement),
        } => NodeAct::EditPlacement(placement),
        StoodBy::ProfileFrame { datum: None } => NodeAct::Unoffered(Unoffered::ProfileFrame),
        StoodBy::Lift => NodeAct::Unoffered(Unoffered::Lift),
        StoodBy::Reflection => NodeAct::Unoffered(Unoffered::Reflection),
        StoodBy::ComputingFrame { .. } => NodeAct::Unoffered(Unoffered::FarApart),
    }
}

/// **The act `kind`'s recourse names**: the refusal's own, where `kind`
/// quotes one ([`NodeErrorKind::raised`]), so a pattern's member the box
/// refused offers the pattern's placement.
fn node_act(kind: &NodeErrorKind) -> NodeAct {
    use NodeErrorKind as K;
    let kind = kind.raised();
    match kind {
        K::PastSessionBox { stood, .. } => stood_act(*stood),
        // Never raised: each quotes the refusal read here.
        K::MemberRefused { .. } | K::FoldStep { .. } => NodeAct::None,
        // The accept is offered off the reference's standing
        // ([`standing_offers`]), which a pin that no longer holds is
        // behind in.
        K::Part { .. } if kind.fails_on_its_pin() => NodeAct::None,
        K::Part { .. } => match kind.unresolved_reference() {
            // The part records another ε: its recourse is the
            // tolerance's edit.
            Some((_, ResolveFault::EpsilonSeam)) => NodeAct::Unoffered(Unoffered::Tolerance),
            // The part's file cannot be read here (a pin that does not
            // hold is read above).
            Some((_, ResolveFault::Unresolved | ResolveFault::NotHeld)) => NodeAct::None,
            // The reference resolved, or was never tried: the pin is not
            // what failed. A part whose product fails on a version of
            // its OWN references is repaired in that part, not here.
            None => NodeAct::None,
        },
        K::Mate(fault) => match &**fault {
            // Strike a constraint, or write the freedoms left: the
            // placement editor's edits.
            MateFault::Overconstrained { placement, .. }
            | MateFault::Unpinned { placement, .. } => NodeAct::EditPlacement(*placement),
            // No orientation to write clears either: what the turn
            // carries is smaller than the tolerance can see (commit a
            // finer one), or reaches past its rounding (bring it nearer
            // the origin in the placement editor, or commit a coarser one).
            MateFault::Unleverable { mate, refusal } => match &**refusal {
                LeverRefusal::PastRoundingReach { .. } => {
                    NodeAct::EditPlacementOr(mate.placement, Unoffered::Tolerance)
                }
                LeverRefusal::BelowZeroBand { .. }
                | LeverRefusal::Reach { .. }
                | LeverRefusal::Shape { .. }
                | LeverRefusal::Carried { .. }
                | LeverRefusal::OutOfRange { .. } => lever_act(refusal),
            },
            MateFault::PosesOfAnotherDocument { .. }
            | MateFault::NotOnTheCopy { .. }
            | MateFault::NotTheDatumsOwn { .. }
            | MateFault::KindsDiffer { .. }
            | MateFault::NoChart { .. }
            | MateFault::Backwards { .. }
            | MateFault::Unoriented { .. }
            | MateFault::Reversed { .. }
            | MateFault::SideUnevaluated { .. }
            | MateFault::ReadUnevaluated { .. } => NodeAct::None,
        },
        // A face's chart's turn, unlevered as a mate's is; with no
        // placement to edit, the tolerance's words alone.
        K::PoseDegenerate {
            construction: pose::PoseConstruction::FaceChartUnleverable { refusal },
        } => lever_act(refusal),
        // The document's recorded ε is not the process's: its repair is
        // replaying it in a process whose ε matches, the tolerance's act.
        K::ToleranceConflict { .. } => NodeAct::Unoffered(Unoffered::Tolerance),
        // Each names the geometry, an input, a kernel capability or
        // another document's node, which no one door here makes.
        K::Expr { .. }
        | K::Profile { .. }
        | K::RepeatedProfile { .. }
        | K::ProfileReplay { .. }
        | K::ProfileLaneReplay { .. }
        | K::Trace { .. }
        | K::Extrude { .. }
        | K::Revolve { .. }
        | K::Tube { .. }
        | K::Split { .. }
        | K::ContactCarry { .. }
        | K::Blend { .. }
        | K::Boolean { .. }
        | K::Transform { .. }
        | K::Mirror { .. }
        | K::Motion { .. }
        | K::Skin { .. }
        | K::Loft { .. }
        | K::PathSweep { .. }
        | K::ScrewSweep { .. }
        | K::MissingInput { .. }
        | K::UnresolvedRead { .. }
        | K::AxisPiece { .. }
        | K::LoftStrut { .. }
        | K::SelectResolve { .. }
        | K::ParamBox { .. }
        | K::Seed { .. }
        | K::RecordRefused
        | K::RecordMispaired { .. }
        | K::WrongOperand { .. }
        | K::EmptyOperand { .. }
        | K::NotFinished { .. }
        | K::UnfinishedLeaf { .. }
        | K::MemberOutOfRange { .. }
        | K::MemberLeftOut { .. }
        | K::TwoBinders { .. }
        | K::YieldsNothing { .. }
        | K::IndexCount { .. }
        | K::IndexCountOutOfRange { .. }
        | K::NoSuchPiece { .. }
        | K::PieceShape { .. }
        | K::DegenerateDirection { .. }
        | K::NonFiniteDirection { .. }
        | K::UnderflowedDirection { .. }
        | K::Band { .. }
        | K::MissingSlot { .. }
        | K::Escalated { .. }
        | K::MeasureEscalated { .. }
        | K::PlacementAxisEscalated { .. }
        | K::PoseDirectionEscalated { .. }
        | K::PoseRead { .. }
        | K::PoseDegenerate { .. }
        | K::PoseScalar { .. }
        | K::CountOutOfRange { .. }
        | K::UnschedulableCycle
        | K::Naming { .. }
        | K::Shell { .. }
        | K::ShellLaneUnsupported { .. }
        | K::Draft { .. }
        | K::DraftLaneUnsupported { .. }
        | K::LeastDraft { .. }
        | K::WitnessBifurcation { .. }
        | K::SpaceMismatch { .. }
        | K::CrossingUnverified { .. }
        | K::MeasureRefUnreadable { .. }
        | K::MeasureNonFinite { .. }
        | K::MeasureNotParallel { .. }
        | K::MeasureUnsupported { .. }
        | K::PayloadExpr { .. }
        | K::AssertionDimension { .. }
        // *Not yet*: an act that puts another file in
        // (`work/export/the-viewer-cannot-place-a-step-file.md`).
        | K::Import { .. }
        | K::ImportNotOneSolid { .. }
        | K::ImportLaneUnsupported { .. } => NodeAct::None,
    }
}

/// **A node's own failure's offers**, its failure value built here
/// ([`failure_offers`]).
fn node_offers(current: Current<'_>, error: &NodeError) -> Vec<Offer> {
    let doc = current.doc();
    failure_offers(
        Some(current),
        &error.failure(doc, current.speaker()),
        &error.kind,
    )
}

/// **A node's own failure's offers, from its failure value**: its levers
/// as data, in the order its decision names them
/// ([`pncad::document::Failure::levers`]); the placement editor a
/// refused bundle's recourse names; and the words for an act no door
/// here takes. Read off a run that is not `current`, an act that edits
/// the document is said in words, and a lead, which opens a field and
/// edits nothing, is still offered.
pub fn failure_offers(
    current: Option<Current<'_>>,
    failure: &pncad::document::Failure,
    kind: &NodeErrorKind,
) -> Vec<Offer> {
    let mut offers: Vec<Offer> = failure
        .levers
        .iter()
        .map(|lever| lever_offer(current, failure.node, lever, failure.written))
        .collect();
    match current {
        Some(current) => {
            // The product's own `⊔` failing over a body outside the world
            // is the product's fault, answered as the product answers it.
            if matches!(kind, NodeErrorKind::SpaceMismatch { .. })
                && crate::world::products_own_list(current.doc()) == Some(failure.node)
            {
                offers.extend(strays_in_the_list(current));
            }
            offers.extend(count_set(current, failure.node, kind));
            if let NodeErrorKind::PathSweep(PathSweepRefusal::Corner { after, .. }) = kind {
                offers.extend(bend_offer(current, (failure.node, *after)));
            }
            offers.extend(kind_offers(kind));
        }
        None => offers.extend(node_words(kind).into_iter().map(Offer::Unoffered)),
    }
    offers
}

/// **The bend offered where an arc of a swept path makes the corner that
/// refuses the sweep**: the one its trial found
/// ([`crate::session::DocSession`]'s `bend`), and until the first has
/// answered, the act alone, where the arc is one that can be bent.
fn bend_offer(current: Current<'_>, corner: (RecipeNodeId, usize)) -> Option<Offer> {
    let Settled { answer, waits } = current.bend(corner);
    match (answer, waits) {
        (Some(bend), None) => bend.map(|bend| {
            Offer::Commit(Box::new(Commit {
                label: bend.label,
                hover: Some(BEND_MOVES_THE_END),
                op: bend.op,
            }))
        }),
        (Some(bend), Some(_)) => bend.map(|bend| Offer::Checking(bend.label)),
        (None, _) => (current.bends_there(corner)).then(|| Offer::Checking(BEND_HERE.to_owned())),
    }
}

/// **What a press that bends `corners` corners is called**, `wider` of them
/// at the radius `wide` in place of their own, and what is `left` refused.
pub(crate) fn bend_label(
    corners: usize,
    (wider, wide): (usize, &str),
    left: Option<BendLeaves>,
) -> String {
    use crate::nodes::number_word;
    let act = match (corners, left) {
        (1, _) => BEND_HERE.to_owned(),
        (2, None) => "bend both corners smoothly".to_owned(),
        (more, None) => format!("bend all {} corners smoothly", number_word(more)),
        (more, Some(_)) => format!("bend {} corners smoothly", number_word(more)),
    };
    let act = match wider {
        0 => act,
        _ if wider == corners => format!("{act} at a radius of {wide}"),
        _ => format!("{act}, {} at a radius of {wide}", number_word(wider)),
    };
    match left {
        None => act,
        Some(BendLeaves::Corner) => format!("{act}: another stays refused"),
        Some(BendLeaves::Leg(leg)) => format!("{act}: leg {} is refused next", leg + 1),
    }
}

/// **A failure's lever as this viewer offers it**: a slot's field
/// opened, its bound stated beside it; a cusp declared in one click,
/// since the failure determines it whole, where the run is current;
/// plain words for the rest.
fn lever_offer(
    current: Option<Current<'_>>,
    failed: RecipeNodeId,
    lever: &FailureLever,
    written: pncad::document::WrittenUnits,
) -> Offer {
    match lever {
        FailureLever::Slot {
            node, slot, builds, ..
        } => Offer::Lead(Lead::Slot {
            written,
            label: format!("{}…", lever.words()),
            node: *node,
            slot: *slot,
            builds: builds.clone(),
        }),
        FailureLever::DeclareCusp {
            profile,
            loop_,
            step,
        } => current
            .and_then(|current| {
                let op = crate::sketch::declare_cusp(current.doc(), *profile, *loop_, *step)?;
                cleared(current, Answers::Node(failed), lever.words(), op)
            })
            .unwrap_or(Offer::Unoffered(Unoffered::Said(
                pncad::document::DECLARE_A_CUSP,
            ))),
        FailureLever::Words(words) => Offer::Unoffered(Unoffered::Said(words)),
    }
}

/// **The count that a pattern of a pattern reads, set to the number of
/// copies there are**, where the placement `node` reads a member that the
/// pattern `kind` names does not have: the pattern's own count was typed
/// over and is smaller than the one the grid reads
/// ([`crate::combine::KeyBinder`]).
fn count_set(current: Current<'_>, node: RecipeNodeId, kind: &NodeErrorKind) -> Option<Offer> {
    let doc = current.doc();
    let NodeErrorKind::MemberOutOfRange { input, at } = kind.raised() else {
        return None;
    };
    let Some(pncad::document::Node::Place { source, .. }) = doc.node(node) else {
        return None;
    };
    let members = crate::world::members_of(doc, *input)?;
    (source.at.iter().zip(at))
        .enumerate()
        .find_map(|(place, (&index, &read))| {
            // The copies there are along this index.
            let last = members.iter().filter_map(|member| member.get(place)).max();
            let there = last.map_or(0, |last| last + 1);
            if read < there {
                return None;
            }
            let count = &doc.var(index)?.def().index()?.count;
            // One variable that the count is, or the index's own number.
            let var = match count.as_var() {
                Some(var) => var,
                None => count.as_integer().map(|_| index)?,
            };
            let called = crate::nodes::spelled_var(&doc.spoken_var(var));
            let of = if var == index { "the count of " } else { "" };
            cleared(
                current,
                Answers::Node(node),
                format!("Set {of}{called} to {there}"),
                SessionOp::SetVariable {
                    var,
                    value: crate::props::SlotValue::Count(there),
                },
            )
        })
}

/// **The offers a node's failure `kind` makes** apart from its levers.
fn kind_offers(kind: &NodeErrorKind) -> Vec<Offer> {
    match node_act(kind) {
        NodeAct::None => Vec::new(),
        NodeAct::EditPlacement(placement) => vec![Offer::Lead(Lead::EditPlacement {
            placement,
            label: EDIT_THE_PLACEMENT.to_owned(),
        })],
        NodeAct::EditPlacementOr(placement, act) => vec![
            Offer::Lead(Lead::EditPlacement {
                placement,
                label: EDIT_THE_PLACEMENT.to_owned(),
            }),
            Offer::Unoffered(act),
        ],
        NodeAct::Unoffered(act) => vec![Offer::Unoffered(act)],
    }
}

/// **The words a node's own failure says of an act no door here
/// takes**: they answer the failure, not the document's state, so they
/// are read off any run that reports it.
pub fn node_words(kind: &NodeErrorKind) -> Vec<Unoffered> {
    match node_act(kind) {
        NodeAct::Unoffered(act) | NodeAct::EditPlacementOr(_, act) => vec![act],
        NodeAct::None | NodeAct::EditPlacement(_) => Vec::new(),
    }
}

/// **What an instance's standing offers**: the accept of the head the
/// session's read of the folder holds for `part`, where the reference is
/// behind it, whether the instance is drawn from what it pins or
/// refuses it; nothing where it is current or its file holds no version
/// to accept. Read off a [`Current`] run,
/// since the accept edits the document that run answers.
pub fn standing_offers(current: Current<'_>, part: DocumentId, standing: Standing) -> Vec<Offer> {
    match standing {
        Standing::Behind => accept(current, part).into_iter().collect(),
        Standing::Current | Standing::Gone | Standing::GoneOrDamaged | Standing::Damaged => {
            Vec::new()
        }
    }
}

/// The accept of `part`'s updated version, its file named by `files`.
fn accept(current: Current<'_>, part: DocumentId) -> Option<Offer> {
    landing(
        current,
        format!(
            "{ACCEPT_UPDATED_VERSION} of {}, at every instance of it",
            current.files().name(part)
        ),
        SessionOp::AcceptPartVersion { id: part },
    )
}

/// **A refused batch's offers**: the two saves a save that would give
/// the document a second file in one folder offers, and the creation
/// once per member a seat for one body handed a family offers, drawn;
/// the variable
/// an expression named and no document declares, and the placement
/// editor a door's held target change opens, heard.
fn refusal_offers(refusal: &Refusal) -> Offers {
    match refusal {
        Refusal::Parse(error) => Offers {
            drawn: Vec::new(),
            heard: parse_heard(error),
        },
        Refusal::Workspace(error) => Offers::drawn(workspace_offers(error)),
        Refusal::SaveNotHeld { act, path, .. } => {
            let choice = AnywayChoice::new(*act, path.clone());
            Offers::drawn(vec![Offer::commit(choice.label(), choice.save_anyway())])
        }
        Refusal::WrongNodeKind {
            each: Some(each), ..
        } => Offers::drawn(vec![Offer::commit(
            each.label.clone(),
            SessionOp::EachMember(each.creation.clone()),
        )]),
        // The editor on the placement as it stands: a target set there
        // that nothing of its own holds lands at once, and what reads
        // the copy is the person's to see to first.
        Refusal::SpaceStillRead {
            placement: Some(placement),
            ..
        }
        | Refusal::DrawnElsewhere {
            placement: Some(placement),
            ..
        } => Offers::drawn(vec![Offer::Lead(Lead::EditPlacement {
            placement: *placement,
            label: EDIT_THE_PLACEMENT.to_owned(),
        })]),
        Refusal::TargetHeld {
            placement, target, ..
        } => Offers {
            drawn: Vec::new(),
            heard: vec![Heard::HoldTarget {
                placement: *placement,
                target: target.clone(),
            }],
        },
        Refusal::DrivenByExpression { .. }
        | Refusal::NoSuchSlot { .. }
        | Refusal::NoSteps { .. }
        | Refusal::NoSuchVariable(_)
        | Refusal::NotOffered(_)
        | Refusal::OfferIsNamed(_)
        | Refusal::ConstantRefused { .. }
        | Refusal::EmptyName
        | Refusal::NotAFileName(_)
        | Refusal::WrongNodeKind { each: None, .. }
        | Refusal::NotABodyRead { .. }
        | Refusal::PickedMember { .. }
        | Refusal::NothingOpened { .. }
        | Refusal::SeveralBodies { .. }
        | Refusal::StepClear(_)
        | Refusal::Frame(_)
        | Refusal::Edit(_)
        | Refusal::Dimension(_)
        | Refusal::EntryReadsNoVariable { .. }
        | Refusal::NoGesture
        | Refusal::GestureInFlight
        | Refusal::WrongGesture
        | Refusal::Io(_)
        | Refusal::NothingToDo { .. }
        | Refusal::Display(_)
        | Refusal::SlotUnit(_)
        | Refusal::Range(_)
        | Refusal::NoDocumentDirectory(_)
        | Refusal::SelfInstance { .. }
        | Refusal::PartHasNoProduct { .. }
        | Refusal::StepsEditStale { .. }
        | Refusal::BundleStale { .. }
        | Refusal::PlaceOnACopy { .. }
        | Refusal::SeveralSources { .. }
        | Refusal::ListedInOperand { .. }
        | Refusal::OperandInAnotherSpace { .. }
        | Refusal::SpaceStillRead {
            placement: None, ..
        }
        | Refusal::DrawnElsewhere {
            placement: None, ..
        }
        | Refusal::SourceIsNamed { .. }
        | Refusal::Unspliced { .. }
        | Refusal::ValueNotRemoved { .. }
        | Refusal::Draft(_)
        | Refusal::PlacementFails { .. }
        | Refusal::Stopped(_)
        | Refusal::StrandedPick { .. }
        | Refusal::InTheProduct { .. }
        | Refusal::UsedUp(_)
        | Refusal::NotInTheProduct { .. }
        | Refusal::PieceRead { .. }
        | Refusal::GroupApart { .. }
        | Refusal::WhichCopy { .. }
        | Refusal::WhichBody { .. }
        | Refusal::CopiesAnEarlierBody { .. }
        | Refusal::NotBroughtIn { .. }
        | Refusal::NoValue { .. }
        | Refusal::ClaimHeld { .. } => Offers::default(),
    }
}

/// **The variable a parse refusal opens the add-variable form on.** The
/// parse door's unknown-variable refusal is deliberate typo-safety —
/// text naming an undeclared variable never creates one — so the act is
/// a lead, the form with the name filled. The parse error carries the
/// identifier as text the lexer read, so the name constructor admits
/// it; its answer is folded rather than trusted.
fn parse_heard(error: &ParseError) -> Vec<Heard> {
    match error {
        ParseError::UnknownParam { name, .. } => VarName::new(name.as_str())
            .ok()
            .map(|name| Heard::CreateVariable { name })
            .into_iter()
            .collect(),
        ParseError::UnexpectedChar { .. }
        | ParseError::UnexpectedEnd { .. }
        | ParseError::UnexpectedToken { .. }
        | ParseError::TrailingInput { .. }
        | ParseError::MalformedNumber { .. }
        | ParseError::IntegerOverflow { .. }
        | ParseError::RatioPartNotInteger { .. }
        | ParseError::UnknownUnit { .. }
        | ParseError::UnknownFunction { .. }
        | ParseError::WrongArity { .. }
        | ParseError::UnknownSizeLength { .. }
        | ParseError::NoNumber { .. }
        | ParseError::Dimension { .. } => Vec::new(),
    }
}

/// **A workspace refusal's offers**: a save that would give the
/// document a second file in one folder offers to save over the file
/// that holds it, or to save at the chosen name as a new document;
/// a save whose file another writer saved since offers to overwrite
/// it, to save as a new document beside it, or to reopen it
/// ([`HeadChoice`]). Dismissing is the further answer and emits
/// nothing.
fn workspace_offers(error: &WorkspaceError) -> Vec<Offer> {
    match error {
        WorkspaceError::HeadMoved { path, .. } => {
            let choice = HeadChoice::new(path.clone());
            vec![
                Offer::commit(choice.overwrite_label(), choice.overwrite()),
                Offer::commit(choice.fork_label(), choice.fork()),
                Offer::commit(choice.reopen_label(), choice.reopen()),
            ]
        }
        WorkspaceError::SaveWouldDuplicateId {
            existing,
            requested,
            ..
        } => {
            let choice = SaveChoice::new(existing.clone(), requested.clone());
            vec![
                Offer::commit(choice.over_label(), choice.over()),
                Offer::commit(choice.fork_label(), choice.fork()),
            ]
        }
        WorkspaceError::Io { .. }
        | WorkspaceError::DuplicateId { .. }
        | WorkspaceError::Header { .. }
        | WorkspaceError::UnknownId { .. }
        | WorkspaceError::Load { .. }
        | WorkspaceError::Pin { .. }
        | WorkspaceError::NotHeld { .. }
        | WorkspaceError::VersionHash { .. }
        | WorkspaceError::StoreFormat { .. }
        | WorkspaceError::WouldDropHead { .. }
        | WorkspaceError::Save { .. }
        | WorkspaceError::SaveWouldReplaceDocument { .. }
        | WorkspaceError::SaveTargetNotInStore { .. }
        | WorkspaceError::RandomnessUnavailable { .. }
        | WorkspaceError::Update { .. } => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::panic)]

    use pncad::document::{PartFault, ProductError, RecipeNodeId, ResolveFault};
    use pncad::workspace::NOT_HELD_RECOURSE;

    use super::*;

    /// **The accept control and the store's recourse name one act**: the
    /// label begins with the edit's name the recourse quotes. Red if
    /// either is re-worded without the other.
    #[test]
    fn the_accept_control_is_the_edit_the_not_held_recourse_quotes() {
        let quoted = format!("\"{}\"", ACCEPT_UPDATED_VERSION.to_lowercase());
        assert!(
            NOT_HELD_RECOURSE.contains(&quoted),
            "{quoted} in: {NOT_HELD_RECOURSE}"
        );
    }

    /// **Which arm of [`PartFault`] a census witness stands for** — an
    /// exhaustive match, so a new arm does not compile until it has an
    /// index here and a witness below.
    fn part_fault_arm(fault: &PartFault) -> usize {
        match fault {
            PartFault::NoResolver => 0,
            PartFault::Unresolved { fault, .. } => match fault {
                ResolveFault::NotHeld => 1,
                ResolveFault::EpsilonSeam => 2,
                ResolveFault::Unresolved => 3,
            },
            PartFault::PartProductFailed { .. } => 4,
            PartFault::PartProductPoisoned { .. } => 5,
            PartFault::PartProductFailureUnrecorded { .. } => 6,
            PartFault::PartProduct { .. } => 7,
            PartFault::ReferenceCycle { .. } => 8,
            PartFault::DepthExceeded => 9,
            PartFault::NotEntered => 10,
        }
    }

    /// **A part's failure offers only the ε seam's words**, over one
    /// witness of every [`PartFault`] arm: the accept of a newer version
    /// is the reference's standing's to offer ([`standing_offers`]), so a
    /// version not held offers nothing of its own, and the part-product
    /// arms carry a NESTED refusal, repaired in the part. Red if any arm but the ε seam offers.
    #[test]
    fn a_part_failure_offers_only_the_epsilon_seams_words() {
        use pncad::document::NodeRefusal;

        use crate::test_support::part_refused;
        let unresolved = |fault| PartFault::Unresolved {
            fault,
            message: "the store's own words".into(),
        };
        let (not_held, _) = part_refused(unresolved(ResolveFault::NotHeld));
        let NodeErrorKind::Part { doc_ref, .. } = &not_held else {
            unreachable!("the fixture is a part refusal")
        };
        let nested = || NodeRefusal::from(part_refused(unresolved(ResolveFault::NotHeld)).0);
        let witnesses = [
            PartFault::NoResolver,
            unresolved(ResolveFault::NotHeld),
            unresolved(ResolveFault::EpsilonSeam),
            unresolved(ResolveFault::Unresolved),
            PartFault::PartProductFailed {
                held: Default::default(),
                node: RecipeNodeId::new(0, test_utils::refusal::tagged(7)),
                refusal: nested(),
            },
            PartFault::PartProductPoisoned {
                held: Default::default(),
                node: RecipeNodeId::new(0, test_utils::refusal::tagged(8)),
                through: RecipeNodeId::new(0, test_utils::refusal::tagged(7)),
                refusal: nested(),
            },
            PartFault::PartProductFailureUnrecorded {
                held: Default::default(),
                node: RecipeNodeId::new(0, test_utils::refusal::tagged(7)),
            },
            PartFault::PartProduct {
                held: Default::default(),
                refusal: ProductError::EmptyProduct.into(),
            },
            PartFault::ReferenceCycle {
                cycle: vec![*doc_ref],
            },
            PartFault::DepthExceeded,
            PartFault::NotEntered,
        ];
        let mut seen = [false; 11];
        for fault in witnesses {
            let arm = part_fault_arm(&fault);
            assert!(!seen[arm], "two witnesses for arm {arm}: {fault:?}");
            seen[arm] = true;
            let (kind, _) = part_refused(fault);
            let made = kind_offers(&kind);
            if arm == part_fault_arm(&unresolved(ResolveFault::EpsilonSeam)) {
                assert_eq!(
                    made,
                    [Offer::Unoffered(Unoffered::Tolerance)],
                    "the ε seam's act is the tolerance, which no door here takes"
                );
            } else {
                assert!(made.is_empty(), "only the ε seam offers: {kind:?}");
            }
        }
        assert!(seen.iter().all(|&s| s), "arms with no witness: {seen:?}");
    }

    /// **What every node failure class offers, pinned per class** — the
    /// kernel's census of one witness per class
    /// (`editor_core::test_support::node_error_witnesses`) run through
    /// [`node_offers`]: the ε seam
    /// and the tolerance conflict say the tolerance's words, an
    /// overconstrained or unpinned bundle leads to its placement editor,
    /// and every other class offers nothing. A lever below the zero band
    /// is the tolerance too; one past the rounding reach leads to its
    /// placement's editor and says the tolerance's words, and a face's
    /// chart refusing either says the tolerance's; the census's lever
    /// witness (an unread reach) offers nothing.
    ///
    /// Red if any class offers other than this table says, including a
    /// class added to the kernel and not answered here.
    #[test]
    // The census's last arm is the table's "every other class": a class
    // added to the kernel lands there and is held to offering nothing.
    #[allow(clippy::wildcard_enum_match_arm)]
    fn every_node_failure_class_offers_what_its_recourse_names() {
        use pncad::document::NodeErrorClass as C;
        let mut seen = 0;
        for (class, kind) in
            editor_core::test_support::node_error_witnesses(pncad::geom_core::Tol::witness())
        {
            let made = kind_offers(&kind);
            match class {
                C::PartEpsilonSeam | C::ToleranceConflict => assert_eq!(
                    made,
                    [Offer::Unoffered(Unoffered::Tolerance)],
                    "{class:?}: the tolerance's words"
                ),
                C::MateOverconstrained | C::MateUnpinned => assert!(
                    matches!(&made[..], [Offer::Lead(Lead::EditPlacement { label, .. })]
                        if label == EDIT_THE_PLACEMENT),
                    "{class:?}: the placement editor: {made:?}"
                ),
                C::MateUnleverable => {
                    assert!(made.is_empty(), "{class:?}: an unread reach: {made:?}");
                    let NodeErrorKind::Mate(fault) = &kind else {
                        panic!("a mate's witness is a mate fault")
                    };
                    let MateFault::Unleverable { mate, .. } = &**fault else {
                        panic!("the lever's witness is unleverable")
                    };
                    let below = NodeErrorKind::Mate(Box::new(MateFault::Unleverable {
                        mate: *mate,
                        refusal: Box::new(LeverRefusal::BelowZeroBand {
                            arm: 1.0e-12,
                            zero: 1.0e-9,
                        }),
                    }));
                    assert_eq!(
                        kind_offers(&below),
                        [Offer::Unoffered(Unoffered::Tolerance)],
                        "a lever below the zero band: the tolerance's words"
                    );
                    let past = NodeErrorKind::Mate(Box::new(MateFault::Unleverable {
                        mate: *mate,
                        refusal: Box::new(LeverRefusal::PastRoundingReach {
                            lever: 6.0e3,
                            reach: 5.0e3,
                        }),
                    }));
                    assert!(
                        matches!(&kind_offers(&past)[..], [
                            Offer::Lead(Lead::EditPlacement { placement, label }),
                            Offer::Unoffered(Unoffered::Tolerance),
                        ] if *placement == mate.placement && label == EDIT_THE_PLACEMENT),
                        "a lever past the rounding reach: its placement's editor and the \
                         tolerance's words, no orientation: {:?}",
                        kind_offers(&past)
                    );
                    assert_eq!(
                        node_words(&past),
                        [Unoffered::Tolerance],
                        "a lever past the rounding reach: the tolerance's words"
                    );
                    // A face's chart says the same words, with no
                    // placement to edit.
                    for refusal in [
                        LeverRefusal::PastRoundingReach {
                            lever: 6.0e3,
                            reach: 5.0e3,
                        },
                        LeverRefusal::BelowZeroBand {
                            arm: 1.0e-12,
                            zero: 1.0e-9,
                        },
                    ] {
                        let chart = NodeErrorKind::PoseDegenerate {
                            construction: pose::PoseConstruction::FaceChartUnleverable {
                                refusal: Box::new(refusal),
                            },
                        };
                        assert_eq!(
                            kind_offers(&chart),
                            [Offer::Unoffered(Unoffered::Tolerance)],
                            "a face's chart unleverable: the tolerance's words: {chart:?}"
                        );
                    }
                }
                // A placement, or the datum a profile is drawn on, that
                // stood a body past the box: the placement editor on it,
                // and through a pattern's member, the pattern's.
                C::PastSessionBoxPlacement | C::PastSessionBoxProfileFrame => {
                    let NodeErrorKind::PastSessionBox {
                        stood:
                            StoodBy::Placement { placement }
                            | StoodBy::ProfileFrame {
                                datum: Some(placement),
                            },
                        ..
                    } = &kind
                    else {
                        panic!("{class:?}: the witness names a placement: {kind:?}")
                    };
                    let edits = |made: &[Offer]| {
                        matches!(made, [Offer::Lead(Lead::EditPlacement { placement: at, label })]
                            if at == placement && label == EDIT_THE_PLACEMENT)
                    };
                    assert!(edits(&made), "{class:?}: the placement editor: {made:?}");
                    let member = NodeErrorKind::MemberRefused {
                        at: Vec::new(),
                        source: Box::new(kind.clone()),
                    };
                    assert!(
                        edits(&kind_offers(&member)),
                        "{class:?} at a pattern's member: the pattern's placement: {:?}",
                        kind_offers(&member)
                    );
                }
                C::PastSessionBoxLift => {
                    assert_eq!(made, [Offer::Unoffered(Unoffered::Lift)], "{class:?}");
                    // A frame on no one datum (a face's chart, a frame
                    // built from poses): its words, no control.
                    let NodeErrorKind::PastSessionBox { found, .. } = &kind else {
                        panic!("{class:?}: the witness is a box refusal: {kind:?}")
                    };
                    let on_a_face = NodeErrorKind::PastSessionBox {
                        stood: StoodBy::ProfileFrame { datum: None },
                        found: found.clone(),
                    };
                    assert_eq!(
                        kind_offers(&on_a_face),
                        [Offer::Unoffered(Unoffered::ProfileFrame)],
                        "a profile frame on a face"
                    );
                    assert_eq!(
                        Unoffered::Lift.words(),
                        StoodBy::Lift.recourse(),
                        "the viewer's words are the kernel's recourse"
                    );
                    assert!(
                        format!("{kind}").contains(StoodBy::Lift.recourse()),
                        "the refusal states the same recourse: {kind}"
                    );
                }
                C::PastSessionBoxReflection => {
                    assert_eq!(made, [Offer::Unoffered(Unoffered::Reflection)], "{class:?}");
                }
                // Copies too far apart: words, no control, and nothing
                // that says the origin.
                C::PastSessionBoxComputingFrame => {
                    assert_eq!(made, [Offer::Unoffered(Unoffered::FarApart)], "{class:?}");
                    let said = format!("{} {kind}", Unoffered::FarApart.words());
                    assert!(
                        !said.contains("origin"),
                        "{class:?}: the copies are too far apart, not too far out: {said}"
                    );
                }
                _ => assert!(made.is_empty(), "{class:?} offers nothing: {made:?}"),
            }
            // A pattern's member refused for this class offers what the
            // class offers: a member's mate fault, say, leads to the
            // pattern's placement, as a box refusal at the member does.
            let member = NodeErrorKind::MemberRefused {
                at: Vec::new(),
                source: Box::new(kind.clone()),
            };
            assert_eq!(
                kind_offers(&member),
                made,
                "{class:?} at a pattern's member offers what its source does"
            );
            assert_eq!(
                node_words(&kind),
                made.iter()
                    .filter_map(|offer| match offer {
                        Offer::Unoffered(act) => Some(act.clone()),
                        Offer::Commit(_)
                        | Offer::Lead(_)
                        | Offer::Checking(_)
                        | Offer::LastSaid(_) => None,
                    })
                    .collect::<Vec<_>>(),
                "{class:?}: the words are the offers' words"
            );
            seen += 1;
        }
        assert!(seen > 80, "the census is every class: {seen}");
    }

    /// **The parse door's only offer is the unknown name's**: every other
    /// parse error opens nothing. Red if, say, an unknown function were
    /// read as a variable to create.
    #[test]
    fn only_an_unknown_name_opens_the_add_variable_form() {
        use crate::session::Refusal;
        let doc = pncad::document::Doc::<pncad::document::ProfileProgram>::empty_derived(
            "parse",
            pncad::geom_core::Tol::witness(),
        );
        let heard = |text: &str| {
            let refused = crate::session::parse_text(&doc, text)
                .err()
                .unwrap_or_else(|| panic!("{text:?} does not parse"));
            offers(Failure::Refused(&Refusal::from(refused)))
        };
        assert_eq!(
            heard("margin * 2").heard,
            [Heard::CreateVariable {
                name: VarName::from_static("margin")
            }]
        );
        let frob = crate::session::parse_text(&doc, "frob(1)").err();
        assert!(
            matches!(
                frob.as_ref().map(|r| &*r.0),
                Some(ParseError::UnknownFunction { .. })
            ),
            "the premise: an unknown function: {frob:?}"
        );
        for text in ["frob(1)", "1 +", "1 2", "2 ^^ 3", "1 parsec"] {
            assert_eq!(heard(text), Offers::default(), "{text:?} opens nothing");
        }
    }
}
