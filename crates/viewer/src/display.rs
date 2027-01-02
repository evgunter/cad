//! Layer-3 display state: the author's **toggle** of a body — a show
//! or a hide over the default picture — the **hide** of a space, the
//! **free-move** fit probe (GUI-DESIGN G3), and the node the picture
//! **stands before** while the re-pick tool is open on one of its reads
//! ([`DisplayState::set_before`]), each with exactly one home.
//!
//! # What this state is, and what it is not
//!
//! Every fact here is about the PICTURE, never about the model. A
//! shown or hidden body, or a hidden space, stays in the document and in the recipe graph;
//! only the drawn scene and the pick index drop it. A free-move
//! transform is the G3 fit probe — a display frame composed over a shown
//! space's drawn bodies so a user can hold a part against another
//! BEFORE authoring the mate — and it involves no solver, enters no
//! history, and never enters the document: `save` writes the document
//! as it is, and keeps the committed frames beside it as viewer data
//! ([`crate::layout`]; DI5's display metadata), which an open restores
//! ([`DisplayState::restore`]). Hides and shows are not kept, and a
//! reopened session starts with them empty. DI5
//! (`crates/editor-core/IDENTITY.md`) states the rule over pictures:
//! a free-move moves one picture — a shown space other than the world,
//! or a free profile ([`crate::world::is_free_outline`]) — its release
//! writes nothing to the document, and the frame is keyed by that
//! picture ([`FrameKey`]: the space's `Space` variable, or the profile
//! node) and dropped by [`DisplayState::prune`] once the key stops
//! naming such a picture. Keeping a position means stating it, as a
//! placement's mates and typed values.
//!
//! # A body's toggle overrides the default picture; a space's hides
//!
//! The picture is drawn per drawn body ([`crate::world::drawn_bodies`]),
//! and that is only its default. Every body has one toggle, keyed by
//! the node building it, and read by one rule: it is on when some
//! drawing is of its body and no toggle turned off reaches that
//! drawing — its own, or a `⊔`'s it is a piece of ([`Toggles::body_on`]).
//! A click decides against what the toggle reads now
//! ([`DisplayState::set_body_on`]): turned off where it reads on, it is
//! a **hide**, which drops what draws the body — itself, or for a `⊔`
//! its pieces; turned on where it reads off (an operand a boolean took
//! over, a fillet's input, a piece of a hidden `⊔`), it is a **show**,
//! which draws the body whole where it stands
//! ([`crate::world::Picture::showing`]). A toggle turned back to what
//! the rest of the picture reads holds nothing, so the body follows it
//! again. A space's hide drops every body drawn in the space.
//!
//! A committed outline — a profile's loops or a datum's square
//! ([`crate::world::draws_an_outline`]) — has a toggle too, read by the
//! same key and the same rule: the picture draws every outline whose
//! value landed, and a failed profile as the loops it wrote, but for a
//! profile or path that a node with a value is built from
//! ([`crate::world::Picture::taken_outlines`]), as it leaves out a body
//! read as a body. Turned on where it reads off, it is a show; turned
//! off where it reads on, a hide, which drops its drawings from the
//! outline lane and from the pick ([`DisplayView::outline`]). A space's
//! hide drops the outlines drawn in it with its bodies. Each toggle is admitted on any live node the
//! picture draws something of, and each space's hide on any live space
//! ([`drawing_check`], [`space_hide_check`]), and the View pane lists
//! every toggle ([`DisplayState::toggles`]).
//!
//! # Free-move admits any shown space but the world's, and a free profile
//!
//! Free-move is opened on a node the picture draws, and moves the
//! picture it is drawn in, read off the recipe: a body's own space
//! ([`Doc::node_space`]), an outline's the one space it is drawn in
//! ([`crate::world::drawn_spaces`]). Every body and outline drawn in a
//! space moves with it, whatever kind of node drew it. A free profile
//! stands in no space, so it is a picture of its own, moved alone: a
//! move of it moves no body, and a move of a space its readers are in
//! leaves it. An outline drawn through copies in two spaces or more has
//! no one space ([`AdmissionFault::DrawnInSpaces`]). A node in the
//! world refuses ([`AdmissionFault::InTheWorld`]): the world is the
//! frame the other pictures move against. The test also asks an
//! evaluation that answers the document whether the body evaluated, and
//! refuses typed while none has landed ([`AdmissionFault::NotEvaluated`])
//! rather than waiting: a body with no value has no picture to move.
//!
//! # Supersession: the frame goes when its key stops naming a picture
//!
//! When an edit empties a free-moved space of drawn bodies (an operation
//! reads each as a body, or each is re-targeted out of it) or deletes the
//! space, its frame is **discarded** — removed outright, not zeroed and
//! kept — by [`DisplayState::prune`]; so is a free profile's when the
//! node is deleted or undone past, or an edit draws it on a frame in a
//! space, after which it moves with that space ([`frame_standing`]). Discard rather than zero because
//! the value's LEGALITY is derived from the document and the evaluation
//! that answers it: a frame for a space that no longer exists is
//! unrepresentable state, not a transform that happens to be identity.
//!
//! The session prunes twice for one edit. A frame is asked of the
//! document alone, at the edit: whether its space is still shown. A
//! gesture is asked again at the landing, whose evaluation says whether
//! its body still evaluates, and the session keeps what that landing
//! withdraws for the chrome to say
//! (`DocSession::take_landed_withdrawals`).
//!
//! # A toggle the document can no longer hold is DROPPED, and said
//!
//! The same reconciliation drops a show, a hide or a space's hide whose
//! body or space the document no longer holds. That is not a supersession: nothing
//! replaced the user's choice, it stopped being expressible.
//! [`DisplayState::prune`] therefore reports it beside the discarded
//! probes ([`PruneReport`]) rather than undoing a user's choice in
//! silence.
//!
//! # Which history holds a committed free-move: none
//!
//! The G1 preview/commit shape applies — a gesture streams preview
//! frames and lands exactly one committed value, and its three
//! transition rules are [`crate::g1::Slot`]'s, shared with the value
//! drag — but the commit replaces this state's entry and enters NO
//! history: the plan's undo note governs document state only, and no
//! layer-3 history exists in v1. Undo/redo therefore never change what is hidden or probed;
//! they can only DISCARD a probe by emptying its space, placing its
//! bodies into another, or removing it.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use std::collections::{BTreeMap, BTreeSet};

use crate::layout::{SavedFrame, SavedKey};
use crate::spaces::Stands;
use pncad::document::{Doc, Evaluation, OperandSlot, ProfileProgram, RecipeNodeId, VarId, VarKind};
use pncad::geom_core::Tol;

use crate::g1;
use crate::world::{Drawn, RunStanding, Shown};

/// **Why a body or a space cannot hold display state** — what the admission
/// tests answer, and the only cause a [`Withdrawn`] carries.
///
/// # Each arm names its subject through the spoken node
///
/// The rule over the whole enum, not a property of one arm: an arm
/// says its subject as [`SpokenNode`](pncad::document::SpokenNode) says it — its label and tag when
/// it has a label, its kind as the document holds it and tag when it has
/// none (`"shelf" (N)`, `InstantiatePart N`) — and never writes the
/// subject's kind in its own words. A frame's withdrawal names the
/// node whose probe moved it and its space, said as [`Stands`]
/// says it ([`AdmissionFault::NoSuchSpace`], [`AdmissionFault::NotShown`]),
/// and a space is said through the node minting it.
/// An id the document does not hold has no kind and reads **"node N"**
/// ([`AdmissionFault::NoSuchNode`]). The census in
/// `crates/viewer/tests/frame_policy.rs` holds the rule for the word
/// "instance"; the other kind words are held by review.
///
/// A caller rendering these must therefore not promise its reader one
/// vocabulary across all of them.
///
/// # No arm's sentence carries [`crate::frame::LIST_SEPARATOR`]
///
/// [`crate::frame::Withdrawal`] joins a withdrawal's causes with that
/// mark and joins them flat, so a cause whose own sentence writes one
/// reads as an item more than it is — the ambiguity-at-two
/// [`crate::frame::NOTICE_SEPARATOR`] answers one level out.
///
/// **What this type carries is the POPULATION, which is the half a
/// signature CAN hold.** "No cause writes the mark" is a claim about
/// strings and no signature carries it; what the join needs first is
/// to know which sentences it is a claim about. The admission tests
/// answer this enum rather than [`DisplayFault`], and [`Withdrawn`]
/// stores what they answer, so the sentences the claim ranges over
/// are these arms' and a new one cannot arrive without an arm here, or
/// a guard on one, each sampled by the census. The
/// claim itself is then a census over a closed set, held by
/// `a_withdrawn_cause_never_carries_the_list_mark` in
/// `crates/viewer/tests/frame_policy.rs`.
///
/// The faults beside it carry findings the kernel words
/// ([`DisplayFault::PastSessionBox`]), which no census here ranges over;
/// they are outside this enum, so the join cannot meet one.
#[derive(Debug, Clone, PartialEq)]
pub enum AdmissionFault {
    /// The document holds no node with this id at all — it was
    /// deleted, or an undo stepped back past the edit that made it.
    ///
    /// **Spelled apart from [`AdmissionFault::DrawsNothing`]** because
    /// the two are different news to a user holding display state on
    /// the id: a node the picture draws nothing of is a mis-aimed
    /// operation, and an absent one is the thing they were looking at being gone. The
    /// reconciliation in [`DisplayState::prune`] reports the fault it
    /// discards on, so the difference is the whole content of the
    /// sentence the status line then shows.
    ///
    /// **It is decided in [`drawing_check`]**, which every display
    /// OPERATION on a node runs first and not only the prune:
    /// [`DisplayState::set_body_on`] and the free-move admission
    /// ([`free_move_check`], and so [`DisplayState::begin_free_move`]).
    /// At those doors a user who aims a display operation at an id the
    /// document does not hold reads *node N is not in the document*
    /// where they would read *node N draws nothing* — the better
    /// sentence, because the id denotes nothing.
    ///
    /// **The properties panel runs the same test and renders neither
    /// arm, which is not a discard.** `PropertiesPane::display_ui`
    /// draws no display section for either refusal. For this arm
    /// the sentence is already on screen directly above it:
    /// `standing_ui` renders [`crate::session::Standing`]'s `Node`
    /// vanished arm from the SAME lookup on the SAME document in the
    /// same frame, and that type's rule is that a vanished reference
    /// is rendered there (its survival is ratified,
    /// `docs/SELECT-DESIGN.md` §4) *while the affordances that need a
    /// live entity switch off* (`Standing`'s own clause, in no design
    /// doc). The section switching off IS the second
    /// clause; a sentence at the affordance would be one fact spelled
    /// twice in one pane.
    NoSuchNode {
        /// The id named, said by its tag (`node <tag>`) and kept so
        /// when spoken again ([`AdmissionFault::respoken`]).
        node: crate::nodes::Named,
    },
    /// The picture draws nothing of the node — it builds no body and
    /// is no outline (a measure, a mate, a space) — so there is nothing
    /// of it to hide or move.
    DrawsNothing {
        /// The node named, as the document held it.
        node: crate::nodes::Named,
    },
    /// The variable named is no space of the document — it never was
    /// one, or the node minting it was deleted — so there is no picture
    /// of it to hide.
    NotASpace {
        /// The variable, as the document said it.
        space: Box<Stands>,
    },
    /// The node builds a body the picture does not draw: an operation
    /// reads it as a body, and draws it there. A free-move is opened on
    /// a body the picture draws, which stands for its space.
    NotDrawn {
        /// The node, as the document held it.
        node: crate::nodes::Named,
    },
    /// The node's body is in the world's space, the product's.
    /// Free-move moves the picture of another shown space (DI5) and the
    /// world is drawn where the document puts it, so the probe refuses.
    InTheWorld {
        /// The node, as the document held it.
        node: crate::nodes::Named,
    },
    /// No evaluation of the current document has landed, so whether the
    /// node's body evaluated, and has a picture to move, is not known
    /// yet (DI3: an evaluation names the document it answers, and an
    /// older one's values are not this one's).
    NotEvaluated {
        /// The node, as the document held it.
        node: crate::nodes::Named,
    },
    /// The node is an outline in a space the picture shows only through
    /// copies, into more than one space
    /// ([`crate::world::drawn_spaces`]), so no one space is the one its
    /// drawing stands in. A free-move opened on one of the copies moves
    /// that copy's space.
    DrawnInSpaces(crate::world::InSpaces),
    /// The node's value did not evaluate (it refused, or an input it
    /// reads failed), so it has no place of its own for a free-move to
    /// move. A failed profile drawn as the loops it wrote is among them:
    /// its drawing moves with the space it is drawn in.
    NoSpace {
        /// The node, as the document held it.
        node: crate::nodes::Named,
    },
    /// The node is in no picture a free-move moves: it is no free
    /// profile, and what it reads reaches no space ([`Doc::node_space`]:
    /// a body read off a body whose space is gone, a profile whose frame
    /// is read off nothing in a space).
    Stranded {
        /// The node, as the document held it.
        node: crate::nodes::Named,
    },
    /// A free profile's frame, or a gesture moving it, is held on a
    /// profile now drawn on a frame: it is no picture of its own, and
    /// moves with its frame's space (DI5). Raised by the prune's and a
    /// restore's tests alone.
    DrawnOnAFrame {
        /// The profile, as the document held it.
        node: crate::nodes::Named,
        /// The space it is drawn in now, as the document held it;
        /// `None` where its frame reaches no space.
        into: Option<Box<Stands>>,
    },
    /// The body a gesture was opened on is now in another space than the
    /// one the gesture moves: an edit re-targeted it. The gesture goes
    /// (DI5); the probe still admits the body, to the space it is in
    /// now. Raised by the prune's tests alone.
    MovedSpace {
        /// The node the gesture was opened on, as the document held it.
        node: crate::nodes::Named,
        /// The space its body is in now, as the document held it.
        into: Box<Stands>,
    },
    /// The space a frame was drawn for is gone from the document — the
    /// `new_space()` or the construction minting it was deleted, or an
    /// undo stepped back past it. Raised by the prune's tests alone.
    /// Nothing cascades from a deleted space to the placements into it
    /// (D10): they strand.
    NoSuchSpace {
        /// The node whose probe moved the space, as the document held
        /// it.
        node: crate::nodes::Named,
        /// The space, as the document that last held it said it.
        space: Box<Stands>,
    },
    /// The space a frame was drawn for, or a probe is asked of, is not
    /// shown ([`crate::world::shown_spaces`]): it holds no body the
    /// picture draws — every body in it is read as a body by an
    /// operation, which is where it is drawn.
    NotShown {
        /// The node whose probe moves, or moved, the space, as the
        /// document held it.
        node: crate::nodes::Named,
        /// The space, as the document held it.
        space: Box<Stands>,
    },
}

impl core::fmt::Display for AdmissionFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoSuchNode { node } => {
                write!(f, "{node} is not in the document")
            }
            Self::DrawsNothing { node } => {
                write!(
                    f,
                    "{node} builds no body and is no outline, so the picture draws nothing \
                     of it"
                )
            }
            Self::NotASpace { space } => {
                write!(f, "{space} is not a space of the document")
            }
            Self::NotDrawn { node } => write!(
                f,
                "{node} is not drawn: an operation reads it as a body, so it has no picture of \
                 its own to move"
            ),
            Self::InTheWorld { node } => write!(
                f,
                "{node} is {}, so the free-move probe refuses. Free-move moves another shown \
                 space",
                crate::spaces::IN_THE_WORLD
            ),
            Self::NotEvaluated { node } => write!(
                f,
                "{node} has no picture yet: no evaluation of the current document has \
                 landed"
            ),
            Self::DrawnInSpaces(in_spaces) => in_spaces.fmt(f),
            Self::Stranded { node } => write!(
                f,
                "{node} stands in no space: what it reads reaches none, so there is no \
                 picture of it to move"
            ),
            Self::NoSpace { node } => write!(
                f,
                "{node} did not evaluate, so it has no place of its own for a free-move to \
                 move"
            ),
            Self::DrawnOnAFrame {
                node,
                into: Some(into),
            } => write!(
                f,
                "{node} is now drawn on a frame in {into}, so its own free-move is gone. It \
                 moves with {into} now"
            ),
            Self::DrawnOnAFrame { node, into: None } => write!(
                f,
                "{node} is now drawn on a frame, so its own free-move is gone",
            ),
            Self::MovedSpace { node, into } => write!(
                f,
                "{node} is now in {into}, not the space the free-move was drawn for, so \
                 that free-move is gone. A free-move of {node} moves the space it is in now"
            ),
            Self::NoSuchSpace { node, space } => write!(
                f,
                "{node} was free-moved in {space}, which is not in the document, so that \
                 free-move is gone"
            ),
            Self::NotShown { node, space } => write!(
                f,
                "{node}'s free-move moves {space}, which is not shown — every body in it is \
                 read by an operation and drawn there — so there is no picture of it to move"
            ),
        }
    }
}

impl core::error::Error for AdmissionFault {}

impl AdmissionFault {
    /// This fault with its nodes spoken from `doc`, a later version of
    /// the document it was raised in
    /// ([`crate::session::Refusal::respoken`]).
    #[must_use]
    pub fn respoken(self, doc: &Doc<ProfileProgram>) -> Self {
        let again = |node: crate::nodes::Named| node.respoken(doc);
        match self {
            // Its sentence is that the node or the space is not there:
            // said from a version that holds it again, it would
            // contradict itself.
            unspoken @ (Self::NoSuchNode { .. } | Self::NotASpace { .. }) => unspoken,
            Self::DrawsNothing { node } => Self::DrawsNothing { node: again(node) },
            Self::NotDrawn { node } => Self::NotDrawn { node: again(node) },
            Self::InTheWorld { node } => Self::InTheWorld { node: again(node) },
            Self::NotEvaluated { node } => Self::NotEvaluated { node: again(node) },
            Self::DrawnInSpaces(in_spaces) => Self::DrawnInSpaces(in_spaces.respoken(doc)),
            Self::NoSpace { node } => Self::NoSpace { node: again(node) },
            Self::Stranded { node } => Self::Stranded { node: again(node) },
            Self::DrawnOnAFrame { node, into } => Self::DrawnOnAFrame {
                node: again(node),
                into: into.map(|into| Box::new(Stands::at(doc, into.id()))),
            },
            Self::MovedSpace { node, into } => Self::MovedSpace {
                node: again(node),
                into: Box::new(Stands::at(doc, into.id())),
            },
            // The space is said as the document that last held it said
            // it.
            Self::NoSuchSpace { node, space } => Self::NoSuchSpace {
                node: again(node),
                space,
            },
            Self::NotShown { node, space } => Self::NotShown {
                node: again(node),
                space: Box::new(Stands::at(doc, space.id())),
            },
        }
    }
}

impl DisplayFault {
    /// This fault with its nodes spoken from `doc`
    /// ([`AdmissionFault::respoken`]).
    #[must_use]
    pub fn respoken(self, doc: &Doc<ProfileProgram>) -> Self {
        match self {
            Self::Admission(fault) => Self::Admission(fault.respoken(doc)),
            unspoken @ (Self::FrameNotFinite { .. }
            | Self::PastSessionBox { .. }
            | Self::UnmovablePicture { .. }
            | Self::NonFinitePlacement
            | Self::OutlineUnread
            | Self::NoFreeMove
            | Self::FreeMoveInFlight
            | Self::WrongFreeMove) => unspoken,
        }
    }
}

impl From<AdmissionFault> for DisplayFault {
    fn from(fault: AdmissionFault) -> Self {
        Self::Admission(fault)
    }
}

/// A typed display-state refusal (closed enum, D4 ¶3). Every arm names
/// its subject; none is a message composed about another layer's
/// failure.
///
/// # Two families, and the split is a type
///
/// [`DisplayFault::Admission`] carries the faults that say a node
/// cannot hold display state — the answers of the tests
/// [`drawing_check`], [`space_hide_check`], [`free_move_check`] and
/// [`frame_check`], each
/// naming the id it is about. The four arms beside it are about a
/// gesture or a frame and name no id at all.
///
/// The families are apart because one of them is joined into a list
/// and the other is not: [`DisplayState::prune`] fills every
/// [`Withdrawn`] from [`drawing_check`], [`space_hide_check`],
/// [`frame_check`] and the
/// gesture's own check, so a
/// withdrawal's cause is an [`AdmissionFault`] by signature rather than
/// by a property of those functions' error sets, and
/// [`AdmissionFault`]'s own docs carry what the join then needs of its
/// sentences.
///
/// A caller rendering these must not promise its reader one
/// vocabulary across all of them.
#[derive(Debug, Clone, PartialEq)]
pub enum DisplayFault {
    /// A body or a space the document cannot admit a display operation on.
    ///
    /// The whole of [`AdmissionFault`], forwarded: every door here
    /// runs one of the admission tests, and the fault it raises is
    /// the test's own answer rather than a re-wording of it.
    Admission(AdmissionFault),
    /// The previewed frame was written with a number that is not finite,
    /// so there is no frame to draw under.
    FrameNotFinite {
        /// What the frame's construction refused.
        error: pncad::geom_core::RigidMotionError,
    },
    /// The session box refuses the previewed frame (IDENTITY DI5:
    /// nothing is free-moved outside it): a body or outline under it
    /// reaches past the box, or the box cannot show a body inside it (its
    /// faces' covers reach past the box while no point read on it does,
    /// or a face has no cover).
    /// The box's own findings ([`pncad::topo::session_box_at`] of each
    /// body drawn in it, [`pncad::topo::points_in_session_box`] of each
    /// outline), each saying which, refused rather than clamped.
    PastSessionBox {
        /// What the box found.
        findings: pncad::topo::NotFinished,
    },
    /// A body drawn in the picture has data the move's map refuses
    /// ([`pncad::topo::MoveError::Map`]), so where the frame would draw
    /// it cannot be asked.
    UnmovablePicture {
        /// The map's refusal, as findings.
        findings: pncad::topo::NotFinished,
    },
    /// A body drawn in the picture would stand at a placement that is no
    /// number under the previewed frame.
    NonFinitePlacement,
    /// A profile outline drawn in the picture has no profile value to
    /// read its arcs from, so how far it reaches is not known.
    OutlineUnread,
    /// A free-move gesture operation arrived with no gesture in
    /// flight.
    NoFreeMove,
    /// A free-move gesture is already in flight.
    FreeMoveInFlight,
    /// A free-move operation named a node whose body is not in the
    /// space being probed — a preview or a commit for another space
    /// than the one the open probe moves.
    ///
    /// [`crate::session::Refusal::WrongGesture`]'s twin on this drag,
    /// and separate from [`DisplayFault::FreeMoveInFlight`] for its
    /// reason: that fault answers a second BEGIN, this one answers a
    /// driving operation whose subject is not the probe it reaches.
    WrongFreeMove,
}

impl DisplayFault {
    /// The fault's words, a finding's ending read at `at`
    /// ([`pncad::topo::NotFinished`] reads its own at rest).
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<pncad::geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Admission(fault) => write!(f, "{fault}"),
            Self::FrameNotFinite { error } => write!(
                f,
                "the free-move is written to no place a body can be drawn at: {error}"
            ),
            Self::PastSessionBox { findings } => write!(
                f,
                "the session box refuses the free-move, since nothing is moved outside it: \
                 {}",
                pncad::geom_brep::recourse::read_at(findings, at)
            ),
            Self::UnmovablePicture { findings } => write!(
                f,
                "the free-move cannot be asked where it would draw the picture: {}",
                pncad::geom_brep::recourse::read_at(findings, at)
            ),
            Self::NonFinitePlacement => write!(
                f,
                "the free-move would draw a body of the picture at a placement past the range \
                 of a number"
            ),
            Self::OutlineUnread => write!(
                f,
                "the free-move cannot read an outline drawn in the picture, so whether it would \
                 stay in the session box is not known"
            ),
            Self::NoFreeMove => write!(f, "no free-move is in progress"),
            Self::FreeMoveInFlight => write!(f, "finish the free-move first"),
            Self::WrongFreeMove => write!(f, "that is not the free-move in progress"),
        }
    }
}

pncad::geom_brep::ended_by_write!(DisplayFault);

impl core::error::Error for DisplayFault {}

/// **`node` is a live node the picture draws something of** — a body
/// or an outline ([`crate::world::draws_something`]) — or the typed
/// refusal that says which of the two ways it is not: the admission a
/// toggle asks ([`DisplayState::set_body_on`]) and the first half of
/// the free-move's ([`free_move_check`]).
///
/// Any body is admitted, drawn or not: the toggle shows a body the
/// default picture leaves out (an operand a boolean took over) as it
/// hides one it draws.
///
/// **The two refusals are spelled apart** for
/// [`AdmissionFault::NoSuchNode`]'s reason: an absent id and a node
/// that draws nothing are different news at the doors that ANSWER a
/// user's operation.
///
/// # Errors
///
/// [`AdmissionFault::NoSuchNode`], [`AdmissionFault::DrawsNothing`].
pub fn drawing_check(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Result<(), AdmissionFault> {
    match doc.node(node) {
        Some(built) if crate::world::draws_something(built) => Ok(()),
        Some(_) => Err(AdmissionFault::DrawsNothing {
            node: crate::nodes::Named::of(doc, node),
        }),
        None => Err(AdmissionFault::NoSuchNode {
            node: crate::nodes::Named::of(doc, node),
        }),
    }
}

/// **`space` is a live space of the document** — the admission a
/// space's hide asks ([`DisplayState::set_space_hidden`]). Any space is
/// admitted, shown or not, for [`drawing_check`]'s reason.
///
/// # Errors
///
/// [`AdmissionFault::NotASpace`].
pub fn space_hide_check(doc: &Doc<ProfileProgram>, space: VarId) -> Result<(), AdmissionFault> {
    match doc.var(space).map(pncad::document::Var::kind) {
        Some(VarKind::Space) => Ok(()),
        _ => Err(AdmissionFault::NotASpace {
            space: Box::new(Stands::at(doc, space)),
        }),
    }
}

/// Every node in `node`'s consuming-edge ancestry, `node` itself
/// included — "which nodes' work went into this drawn thing".
fn ancestry(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> BTreeSet<RecipeNodeId> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![node];
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        stack.extend(geometry_upstream(doc, id));
    }
    seen
}

/// `node`'s upstream ([`Doc::upstream`]) less the nodes it reaches only
/// through a constraint's side: a constraint reads where another copy
/// stands, not material, so a copy mated to an instance draws none of
/// that instance's geometry.
fn geometry_upstream(doc: &Doc<ProfileProgram>, id: RecipeNodeId) -> Vec<RecipeNodeId> {
    let Some(node) = doc.node(id) else {
        return Vec::new();
    };
    let (sides, material): (Vec<_>, Vec<_>) = node
        .operand_rows()
        .into_iter()
        .partition(|(seat, _)| matches!(seat, OperandSlot::Side { .. }));
    let reached = |rows: Vec<(OperandSlot, VarId)>| -> BTreeSet<RecipeNodeId> {
        rows.into_iter()
            .flat_map(|(_, var)| doc.read_ports(var))
            .map(|(at, _)| at)
            .collect()
    };
    let through_sides = reached(sides);
    let through_material = reached(material);
    doc.upstream(id)
        .into_iter()
        .filter(|at| !through_sides.contains(at) || through_material.contains(at))
        .collect()
}

/// **Whether `node`'s geometry derives from `source`** — `source` in
/// `node`'s consuming-edge ancestry, `node` itself included.
///
/// [`drawn_deriving_from`]'s question asked of ONE pair, over the same
/// walk. What it is for: an entity minted at `source` and carried
/// upward reaches `node`'s output, so a node whose op leaves no trace
/// in a name — one that contributes no role segment — can still be
/// told which drawn entities passed through it.
pub fn derives_from(doc: &Doc<ProfileProgram>, node: RecipeNodeId, source: RecipeNodeId) -> bool {
    ancestry(doc, node).contains(&source)
}

/// **Every drawn body whose geometry derives from `node`**
/// ([`crate::world::drawn_bodies`]) — the node itself when it is drawn,
/// and every drawn body that reaches it through consuming edges
/// otherwise.
///
/// The answer to "if I am looking at this recipe node, what in the
/// picture is it responsible for". A node that draws nothing on its
/// own — a profile — has a non-empty answer here, which is exactly the
/// case that makes the question worth asking: the profile IS the shape
/// of the walls the extrude above it drew. A body fusing several
/// nodes' geometry is listed for each of them.
pub fn drawn_deriving_from(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    node: RecipeNodeId,
) -> BTreeSet<RecipeNodeId> {
    crate::world::drawn_bodies(doc, standing)
        .into_iter()
        .map(|drawn| drawn.node)
        .filter(|&drawn| ancestry(doc, drawn).contains(&node))
        .collect()
}

/// **What a free-move frame is keyed by**: the picture it was drawn for
/// (DI5) — a shown space other than the world, by its `Space` variable,
/// or a free outline ([`crate::world::is_free_outline`]), by its node.
///
/// A free outline stands in no space: each construction that reads it
/// lifts it into coordinates of its own, so it is one picture drawn on
/// its own, and a frame of it moves that drawing and no body. Every
/// held frame, a gesture in flight and a saved one are keyed by this,
/// and asked whether they still stand by one rule ([`frame_standing`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FrameKey {
    /// A shown space's picture.
    Space(VarId),
    /// A free outline's picture.
    Outline(RecipeNodeId),
}

/// A space's key: what every reader holding a space asks by.
impl From<VarId> for FrameKey {
    fn from(space: VarId) -> Self {
        Self::Space(space)
    }
}

impl FrameKey {
    /// **The key of a drawing of `node` in `space`**, the space a
    /// showing puts it in ([`crate::world::Showing::space`]): that
    /// space's, or, where it is drawn in no space — which only a free
    /// profile is — `node`'s own.
    pub fn drawn(space: Option<VarId>, node: RecipeNodeId) -> Self {
        space.map_or(Self::Outline(node), Self::Space)
    }

    /// The space this keys, `None` for a free outline's picture, which
    /// is in none.
    pub fn space(self) -> Option<VarId> {
        match self {
            Self::Space(space) => Some(space),
            Self::Outline(_) => None,
        }
    }
}

/// **The free-move admission test** (DI5): the picture `node` is drawn
/// in, keyed as its frame is ([`FrameKey`]) — any shown space but the
/// world's, or a free profile's own.
///
/// A free-move moves one picture, so the test reads it off the recipe
/// ([`handle_key`]): a body's own space ([`Doc::node_space`]), every
/// body drawn in it moving as one whatever kind of node drew it; an
/// outline's the one space it is drawn in; a free profile's its own,
/// which moves it alone. A body in the world refuses
/// ([`AdmissionFault::InTheWorld`]): the world is the frame the other
/// pictures move against, drawn where the document puts it, and a frame
/// on it would be the camera a second time.
///
/// The node is a handle on its picture: a body the picture does not
/// draw (one an operation reads as a body) is no handle on anything
/// drawn, and refuses ([`AdmissionFault::NotDrawn`]) even where its
/// space is shown by other bodies. An outline is a handle on the
/// picture it is drawn in, also where the default leaves it out for
/// what is built from it, since its toggle draws it there.
///
/// What has no value has no picture to move, so the test also asks
/// an evaluation (DI3) — a failed profile drawn as the loops it wrote
/// among them: it is moved with the space it is drawn in, never alone
/// ([`AdmissionFault::NoSpace`]) — `eval` answers `doc`, the session's
/// [`crate::session::DocSession::space_evaluation`], or is `None` when
/// none has landed that does ([`AdmissionFault::NotEvaluated`]). What
/// the picture draws is read under the landed run's `standing`.
///
/// # Errors
///
/// [`AdmissionFault::NoSuchNode`], [`AdmissionFault::DrawsNothing`],
/// [`AdmissionFault::NotDrawn`], [`AdmissionFault::NotEvaluated`],
/// [`AdmissionFault::DrawnInSpaces`], [`AdmissionFault::NoSpace`],
/// [`AdmissionFault::InTheWorld`], [`AdmissionFault::NotShown`].
pub fn free_move_check(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    eval: Option<&Evaluation<f64>>,
    node: RecipeNodeId,
) -> Result<FrameKey, AdmissionFault> {
    drawing_check(doc, node)?;
    let picture = crate::world::Picture::of(doc, standing);
    let outline = doc.node(node).is_some_and(crate::world::draws_an_outline);
    if !outline && !picture.is_drawn(node) {
        return Err(AdmissionFault::NotDrawn {
            node: crate::nodes::Named::of(doc, node),
        });
    }
    let eval = eval.ok_or_else(|| AdmissionFault::NotEvaluated {
        node: crate::nodes::Named::of(doc, node),
    })?;
    match probe_key_of(doc, standing, Some(eval), node) {
        // A space no picture shows has nothing to move.
        Ok(key) => held_check(doc, &picture.shown_spaces(doc), key, node).map(|()| key),
        Err(Unplaced::Copies(in_spaces)) => Err(AdmissionFault::DrawnInSpaces(in_spaces)),
        Err(Unplaced::Refused) => Err(AdmissionFault::NoSpace {
            node: crate::nodes::Named::of(doc, node),
        }),
        Err(Unplaced::Nowhere) => Err(AdmissionFault::Stranded {
            node: crate::nodes::Named::of(doc, node),
        }),
        Err(Unplaced::World) => Err(AdmissionFault::InTheWorld {
            node: crate::nodes::Named::of(doc, node),
        }),
    }
}

/// **Whether a frame keyed by `key` still names its picture** — the
/// test a held frame is re-asked when the document moves
/// ([`DisplayState::prune`]), `node` the one whose probe moves it. The
/// answer is [`frame_standing`]'s, a space's shown under the landed
/// run's `standing`.
///
/// # Errors
///
/// [`AdmissionFault::NoSuchSpace`], [`AdmissionFault::NotShown`],
/// [`AdmissionFault::NoSuchNode`], [`AdmissionFault::DrawnOnAFrame`].
pub fn frame_check(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    key: FrameKey,
    node: RecipeNodeId,
) -> Result<(), AdmissionFault> {
    held_check(doc, &crate::world::shown_spaces(doc, standing), key, node)
}

/// [`frame_check`] against the shown spaces `shown`, read once by a
/// caller asking it of several frames.
fn held_check(
    doc: &Doc<ProfileProgram>,
    shown: &BTreeSet<VarId>,
    key: FrameKey,
    node: RecipeNodeId,
) -> Result<(), AdmissionFault> {
    frame_standing(doc, shown, key).map_err(|unstanding| {
        let node = crate::nodes::Named::of(doc, node);
        match (unstanding, key) {
            (Unstanding::Gone, FrameKey::Space(space)) => AdmissionFault::NoSuchSpace {
                node,
                space: Box::new(Stands::at(doc, space)),
            },
            (Unstanding::NotShown, FrameKey::Space(space)) => AdmissionFault::NotShown {
                node,
                space: Box::new(Stands::at(doc, space)),
            },
            // A profile's frame is held on the profile itself.
            (Unstanding::Gone | Unstanding::NotShown, FrameKey::Outline(profile)) => {
                AdmissionFault::NoSuchNode {
                    node: crate::nodes::Named::of(doc, profile),
                }
            }
            (Unstanding::Framed(into), _) => AdmissionFault::DrawnOnAFrame {
                node,
                into: into.map(|into| Box::new(Stands::at(doc, into))),
            },
        }
    })
}

/// **Whether a frame keyed by `key` still belongs to its picture** —
/// the ONE rule a held frame is asked by, at a prune ([`held_check`]),
/// at a restore ([`DisplayState::restore`]) and of a gesture in flight
/// ([`gesture_check`]) (DI5): a space's while it is in `doc` and among
/// the spaces `shown`; a free profile's while the node is live and still
/// drawn on no frame ([`crate::world::is_free_outline`]) — one drawn on a
/// frame is part of its frame's space's picture.
fn frame_standing(
    doc: &Doc<ProfileProgram>,
    shown: &BTreeSet<VarId>,
    key: FrameKey,
) -> Result<(), Unstanding> {
    match key {
        FrameKey::Space(space) if doc.var(space).is_none() => Err(Unstanding::Gone),
        FrameKey::Space(space) if shown.contains(&space) => Ok(()),
        FrameKey::Space(_) => Err(Unstanding::NotShown),
        FrameKey::Outline(node) if doc.node(node).is_none() => Err(Unstanding::Gone),
        FrameKey::Outline(node) if crate::world::is_free_outline(doc, node) => Ok(()),
        FrameKey::Outline(node) => Err(Unstanding::Framed(doc.node_space(node))),
    }
}

/// Why a frame no longer stands for its picture ([`frame_standing`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unstanding {
    /// The space, or the profile node, is not in the document.
    Gone,
    /// The space holds no body the picture draws.
    NotShown,
    /// The profile is drawn on a frame now, in this space if any.
    Framed(Option<VarId>),
}

/// **Why a saved frame was not restored** ([`DisplayState::restore`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unheld {
    /// The space, or the profile, is not in the opened document.
    Gone,
    /// The space holds no body the opened document's picture draws.
    NotShown,
    /// The node that stood in the space when the layout was saved does
    /// not stand in it now, so the id names another space than the one
    /// the frame was drawn for (one minted again after an undo).
    Replaced {
        /// The witness, as the saving document said it.
        witness: String,
    },
    /// The profile is drawn on a frame in the opened document, so it
    /// moves with its frame's space's picture.
    Framed {
        /// The space, as the opened document says it; `None` where the
        /// frame reaches no space.
        into: Option<String>,
    },
    /// The node is no profile of the opened document.
    NotAnOutline,
}

impl Unheld {
    /// `unstanding` said of the opened document `doc`.
    fn of(doc: &Doc<ProfileProgram>, unstanding: Unstanding) -> Self {
        match unstanding {
            Unstanding::Gone => Self::Gone,
            Unstanding::NotShown => Self::NotShown,
            Unstanding::Framed(into) => Self::Framed {
                into: into.map(|into| Stands::at(doc, into).name()),
            },
        }
    }
}

/// **A saved frame an open did not restore**: its key, said as the
/// document that saved the layout said it — the last document known to
/// hold it, so a space, a profile or a witness gone is still said by
/// name — and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unrestored {
    /// The key the frame was saved under.
    pub key: FrameKey,
    /// The space or the profile as the saving document said it.
    pub said: String,
    /// Why it was not restored.
    pub why: Unheld,
}

impl core::fmt::Display for Unrestored {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { key, said, why } = self;
        let what = match key {
            FrameKey::Space(_) => "space",
            FrameKey::Outline(_) => "outline",
        };
        match why {
            Unheld::Gone => write!(
                f,
                "the saved placement of {said} was not restored: the opened document has no \
                 such {what}"
            ),
            Unheld::NotShown => write!(
                f,
                "the saved placement of {said} was not restored: the opened document draws no \
                 body in it"
            ),
            Unheld::Replaced { witness } => write!(
                f,
                "the saved placement of {said} was not restored: {witness}, which stood in it \
                 when the layout was saved, does not stand in it now, so the space is another"
            ),
            Unheld::Framed { into: Some(into) } => write!(
                f,
                "the saved placement of {said} was not restored: the opened document draws it \
                 on a frame in {into}, so it moves with {into}"
            ),
            Unheld::Framed { into: None } => write!(
                f,
                "the saved placement of {said} was not restored: the opened document draws it \
                 on a frame"
            ),
            Unheld::NotAnOutline => write!(
                f,
                "the saved placement of {said} was not restored: the opened document holds it \
                 as no outline"
            ),
        }
    }
}

/// **Whether a held gesture still moves the picture what its node draws
/// is in** ([`handle_key`]) — the in-flight half of
/// [`DisplayState::prune`]. The gesture names its node and moves its
/// picture, so both are asked: the node is still in the document and
/// its drawing still in that picture, the picture still stands
/// ([`frame_check`]), and, with an evaluation, the node still
/// evaluates.
fn gesture_check(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    eval: Option<&Evaluation<f64>>,
    shown: &BTreeSet<VarId>,
    probe: Probe,
    answers: Answers,
) -> Result<(), AdmissionFault> {
    let Probe { key, node } = probe;
    if doc.node(node).is_none() {
        return Err(AdmissionFault::NoSuchNode {
            node: crate::nodes::Named::of(doc, node),
        });
    }
    held_check(doc, shown, key, node)?;
    match probe_key_of(doc, standing, eval, node) {
        Ok(found) if found == key => Ok(()),
        Ok(FrameKey::Space(found)) => Err(AdmissionFault::MovedSpace {
            node: crate::nodes::Named::of(doc, node),
            into: Box::new(Stands::at(doc, found)),
        }),
        // Whether a profile is free is fixed at its insert (its
        // `ProfileProgram::on`, which no edit writes), so only a
        // gesture opened on a free profile finds a profile's key, and it
        // is that gesture's own key, matched above.
        Ok(FrameKey::Outline(_)) => Ok(()),
        Err(Unplaced::World) => Err(AdmissionFault::MovedSpace {
            node: crate::nodes::Named::of(doc, node),
            into: Box::new(Stands::at(doc, VarId::WORLD)),
        }),
        Err(Unplaced::Copies(in_spaces)) => Err(AdmissionFault::DrawnInSpaces(in_spaces)),
        Err(Unplaced::Refused) if answers == Answers::Structural => Ok(()),
        Err(Unplaced::Refused) => Err(AdmissionFault::NoSpace {
            node: crate::nodes::Named::of(doc, node),
        }),
        Err(Unplaced::Nowhere) => Err(AdmissionFault::Stranded {
            node: crate::nodes::Named::of(doc, node),
        }),
    }
}

/// **Which of an evaluation's answers a prune acts on.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answers {
    /// Every one: a landing of the committed document.
    All,
    /// Every one but a refused body: a landing of a value gesture's
    /// scratch, which shares the committed graph but not its values
    /// ([`DisplayState::prune_structural`]). Which space a body is in
    /// is the graph's, so the scratch answers it for the committed
    /// document too. A refusal may be a value's, and the
    /// evaluation does not say which decided it, so every refusal waits
    /// for a committed landing — a graph-decided one too (two mates
    /// that over-constrain a copy), which is then said at the drag's
    /// end rather than mid-drag.
    Structural,
}

/// Why what is drawn of a node is in no picture a free-move moves.
enum Unplaced {
    /// It is in the world's space.
    World,
    /// It is no free profile and is in no space ([`Doc::node_space`]):
    /// its reads reach no space, so there is no picture of it to move.
    Nowhere,
    /// It is an outline drawn through copies in two spaces or more.
    Copies(crate::world::InSpaces),
    /// `eval` gave it no value, so it has no picture.
    Refused,
}

/// **The picture what is drawn of `node` stands in** — the one a
/// free-move opened on it moves, read off the recipe: a body's own space
/// ([`Doc::node_space`]; a copy is the handle on the space it shows a
/// body in), an outline's the one space it is drawn in
/// ([`crate::world::drawn_spaces`]), which is its own where the picture
/// shows that, and a free profile's its own ([`FrameKey::Outline`]).
fn handle_key(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    node: RecipeNodeId,
) -> Result<FrameKey, Unplaced> {
    if !doc.node(node).is_some_and(crate::world::draws_an_outline) {
        return doc
            .node_space(node)
            .map(FrameKey::Space)
            .ok_or(Unplaced::Nowhere);
    }
    match crate::world::drawn_space(doc, &crate::world::shown_spaces(doc, standing), node) {
        Ok(space) => Ok(FrameKey::Space(space)),
        Err(crate::world::DrawnSpaceFault::NoSpace) if crate::world::is_free_outline(doc, node) => {
            Ok(FrameKey::Outline(node))
        }
        Err(crate::world::DrawnSpaceFault::NoSpace) => Err(Unplaced::Nowhere),
        Err(crate::world::DrawnSpaceFault::InSpaces(in_spaces)) => Err(Unplaced::Copies(in_spaces)),
    }
}

/// **The picture a free-move opened on `node` moves**
/// ([`handle_key`]), the world's refused, and, with `eval`, a node the
/// evaluation gave no value refused.
fn probe_key_of(
    doc: &Doc<ProfileProgram>,
    standing: &RunStanding,
    eval: Option<&Evaluation<f64>>,
    node: RecipeNodeId,
) -> Result<FrameKey, Unplaced> {
    let key = handle_key(doc, standing, node)?;
    // A node that built stands, a family as its members do
    // (`Evaluation::built`, as `box_check` asks); one that did not is
    // refused.
    // standing-read: admitted — the session box skips a drawn node that built nothing: it has no
    // body to bound, and its row draws its own standing
    if eval.is_some_and(|eval| eval.built(node).is_err()) {
        return Err(Unplaced::Refused);
    }
    if key == FrameKey::Space(VarId::WORLD) {
        Err(Unplaced::World)
    } else {
        Ok(key)
    }
}

/// **The chord an outline is flattened at for the session box**,
/// metres: as coarse as the flattener takes, since the reach it reads
/// does not rest on the flattening ([`outline_reach_points`]).
const BOX_FLATTENING: f64 = pncad::tolerance::SESSION_BOX_EXTENT;

/// **Why the session box refuses a picture under a frame**
/// ([`box_check`]), each arm a [`DisplayFault`] of its own.
enum BoxRefusal {
    /// The box's findings: the picture reaches past it.
    Past(pncad::topo::NotFinished),
    /// A body's data the move's map refuses
    /// ([`pncad::topo::MoveError::Map`]), as findings.
    Unmovable(pncad::topo::NotFinished),
    /// A body's placement under the frame is no number.
    NonFinite,
    /// A drawn profile's outline whose node holds no profile value, so
    /// its arcs cannot be read.
    OutlineUnread,
}

impl From<BoxRefusal> for DisplayFault {
    fn from(refusal: BoxRefusal) -> Self {
        match refusal {
            BoxRefusal::Past(findings) => Self::PastSessionBox { findings },
            BoxRefusal::Unmovable(findings) => Self::UnmovablePicture { findings },
            BoxRefusal::NonFinite => Self::NonFinitePlacement,
            BoxRefusal::OutlineUnread => Self::OutlineUnread,
        }
    }
}

/// **The session box asked of the picture `key` under the display frame
/// `frame`** (IDENTITY DI5: nothing is free-moved outside it). `eval`
/// answers `doc`.
///
/// - Each body `shown` leaves drawn in a space's picture, where it
///   stands in its space ([`crate::pickindex::composed_map`]) and then
///   under `frame`, by the door a move of a body asks
///   ([`pncad::topo::session_box_at`]). That door reads each face's
///   region: its cover bounds the face from outside, and points read on
///   it bound the body from inside. A point past the box refuses the move
///   as past it; a cover reaching past the box where no read point does
///   refuses it as the box's limit, the body inside the box or past it;
///   a face with no cover refuses it by that face.
/// - Each outline drawn in the picture, a free profile's its only one,
///   carried by `frame`, by the box's decision over points
///   ([`pncad::topo::points_in_session_box`]) at a reach bounded from
///   above ([`outline_reach_points`]).
///
/// A body that evaluated to no value, or to no body at an index the
/// recipe counts (an empty half or an empty family member), draws
/// nothing, so there is nothing of it to ask; a failed profile drawn
/// as the loops it wrote is asked as it is drawn.
fn box_check(
    doc: &Doc<ProfileProgram>,
    eval: &Evaluation<f64>,
    shown: &Shown,
    key: FrameKey,
    frame: &pncad::geom_core::RigidMotion<f64>,
    tol: Tol,
) -> Result<(), BoxRefusal> {
    if let FrameKey::Space(space) = key {
        for drawn in crate::world::Picture::showing(doc, &RunStanding::of(eval), shown).drawn {
            if doc.node_space(drawn.node) != Some(space) {
                continue;
            }
            // standing-read: admitted — `probe_key_of` refuses a free move on a node that built
            // nothing (`Unplaced::Refused`) and draws nothing; the node's row draws its own
            // standing
            if eval.built(drawn.node).is_err() {
                continue;
            }
            // A count the recipe cannot read refuses the node at
            // evaluation, which then has no value, above.
            let count = crate::world::body_count(doc, drawn.node).unwrap_or(0);
            for index in (0..count).filter(|&index| drawn.covers.covers(index)) {
                // A value's output body, or a family's member at its place
                // (`Evaluation::read_body`, through the one door).
                let Some(framed) = eval
                    .body_read_of(drawn.node, index)
                    .and_then(|(var, at)| eval.read_body(var, at).ok()?.ok())
                else {
                    continue;
                };
                let drawn_at = crate::pickindex::composed_map(framed)
                    .map_or(Ok(*frame), |placed| frame.compose(placed))
                    .map_err(|_| BoxRefusal::NonFinite)?;
                framed
                    .holding()
                    .asked_at(&drawn_at, tol)
                    .map_err(|refused| match refused {
                        pncad::topo::MoveError::NotFinished(findings) => BoxRefusal::Past(findings),
                        map @ pncad::topo::MoveError::Map(_) => {
                            BoxRefusal::Unmovable(map.under_a_motion())
                        }
                    })?;
            }
        }
    }
    let mut points = Vec::new();
    for drawing in crate::sketch::committed(doc, eval, BOX_FLATTENING, None).drawn {
        if drawing.frame == key {
            points.extend(outline_reach_points(eval, &drawing, frame)?);
        }
    }
    pncad::topo::points_in_session_box(points, 0.0, tol).map_err(BoxRefusal::Past)
}

/// **Points whose largest `|coordinate|` bounds a drawn outline's from
/// above**, under `map`: every point of its polylines — each a vertex or
/// a point on an arc, and a straight leg reaches no further than its
/// ends — and, for each arc of a profile, its centre offset by its
/// radius along each world axis, since every point of the arc lies in
/// that cube. A datum is its origin alone.
///
/// A validated profile's arcs are read from its profile value, so a
/// drawing whose node holds none is refused
/// ([`BoxRefusal::OutlineUnread`]) rather than read without its arcs; a
/// failed profile standing in as the loops it wrote carries their arcs
/// ([`crate::sketch::StandIn::arcs`]).
fn outline_reach_points(
    eval: &Evaluation<f64>,
    drawing: &crate::sketch::CommittedOutline,
    map: &pncad::geom_core::RigidMotion<f64>,
) -> Result<Vec<pncad::geom_core::Point3<f64>>, BoxRefusal> {
    use crate::sketch::OutlineDrawing;
    use pncad::geom_core::{Point3, Vec3};
    // Each arc's circle, or a circle that holds it: its centre and radius.
    let circles: Vec<(pncad::geom_core::Point2<f64>, f64)> = match &drawing.kind {
        // A datum's square is sized on screen, not in the document
        // ([`crate::sketch::ShownDatum`]): only its origin is a place.
        OutlineDrawing::Datum => {
            return Ok(vec![map.transform_point(drawing.plane.frame().origin())]);
        }
        OutlineDrawing::StandIn(mark) | OutlineDrawing::Unfinished(mark) => (mark.arcs.iter())
            .map(|curve| (curve.centre(), curve.reach()))
            .collect(),
        OutlineDrawing::Whole(crate::sketch::ReadAs::Path) => {
            let Some(pncad::document::ValuePayload::Path(path)) =
                eval.value(drawing.node).map(|value| &value.payload)
            else {
                return Err(BoxRefusal::OutlineUnread);
            };
            (path.chain.legs())
                .filter_map(|leg| match leg.segment {
                    pncad::profile::ConstructedSegment::Arc { arc, .. } => {
                        Some((arc.centre, arc.radius))
                    }
                    pncad::profile::ConstructedSegment::Ellipse { ellipse, .. } => {
                        Some((ellipse.centre, ellipse.semi_max()))
                    }
                    pncad::profile::ConstructedSegment::Line { .. } => None,
                })
                .collect()
        }
        OutlineDrawing::Whole(crate::sketch::ReadAs::Loops) => {
            let Some(pncad::document::ValuePayload::Profile(profile)) =
                eval.value(drawing.node).map(|value| &value.payload)
            else {
                return Err(BoxRefusal::OutlineUnread);
            };
            (profile.validated.loops())
                .flat_map(|lp| lp.segments())
                .filter_map(|segment| match segment.kind {
                    pncad::profile::SegmentKind::Arc { arc, .. } => Some((arc.centre, arc.radius)),
                    pncad::profile::SegmentKind::Ellipse { ellipse, .. } => {
                        Some((ellipse.centre, ellipse.semi_max()))
                    }
                    pncad::profile::SegmentKind::Line { .. } => None,
                })
                .collect()
        }
    };
    let lit = match &drawing.kind {
        OutlineDrawing::StandIn(mark) | OutlineDrawing::Unfinished(mark) => mark.points().collect(),
        OutlineDrawing::Whole(_) | OutlineDrawing::Datum => Vec::new(),
    };
    let mut points: Vec<Point3<f64>> = (drawing.loops.iter())
        .flat_map(|lp| lp.drawn_on(&drawing.plane))
        .chain(
            (lit.into_iter())
                .map(|[x, y]| drawing.plane.to_world(pncad::geom_core::Point2::new(x, y))),
        )
        .map(|p| map.transform_point(p))
        .collect();
    let plane = drawing.plane.frame();
    for (centre, r) in circles {
        let centre =
            map.transform_point(plane.transform_point(Point3::new(centre.x, centre.y, 0.0)));
        for axis in [
            Vec3::new(r, 0.0, 0.0),
            Vec3::new(0.0, r, 0.0),
            Vec3::new(0.0, 0.0, r),
        ] {
            points.push(centre + axis);
            points.push(centre - axis);
        }
    }
    Ok(points)
}

/// **The probe's words for the three G1 states**, declared once and
/// handed to [`g1::Slot`] at every door.
///
/// The machine is shared with the value drag and the vocabularies are
/// not: these three sentences are about a space's probe, and the
/// value drag's three are about a field's drag
/// ([`crate::session::refuse::Refusal`]).
fn free_move_words() -> g1::Refusals<DisplayFault> {
    g1::Refusals {
        none: DisplayFault::NoFreeMove,
        in_flight: DisplayFault::FreeMoveInFlight,
        wrong: DisplayFault::WrongFreeMove,
    }
}

/// What the scene and pick paths read: the display state snapshotted
/// as a value, resolved onto the drawings ([`crate::world::Picture`])
/// the scene and the pick index are built from. A body's toggle turned
/// off reaches the drawings it is — the body itself, or for a `⊔` its
/// pieces — and a space's hide and frame every drawing in that space.
/// A body two drawings cover is dropped only when both are off. What a
/// toggle reads is [`Toggles`], not this.
///
/// Owned rather than borrowed so a caller can hold one across the
/// mutation that would invalidate a borrow, and because the maps are
/// a handful of entries.
#[derive(Debug, Clone, Default)]
pub struct DisplayView {
    /// Picture → the display frame composed over what is drawn in it: a
    /// space's over its drawn bodies and outlines, a free profile's over
    /// its outline. An in-flight preview overrides that picture's
    /// committed value.
    pub moved: BTreeMap<FrameKey, pncad::geom_core::RigidMotion<f64>>,
    /// The drawings a toggle turned off or a space's hide reaches.
    pub hidden_drawn: Vec<crate::world::Drawn>,
    /// The drawings nothing turned off reaches: a body one of them covers stays
    /// in the picture ([`DisplayView::hides`]).
    pub shown_drawn: Vec<crate::world::Drawn>,
    /// Drawn node → the display frame of the space it is drawn in, a
    /// committed one or a free-move probe — what the scene displaces and
    /// marks. Where the placement editor previews a copy in another
    /// space, that space's frame governs it instead
    /// ([`DisplayView::space_frame`]); every reader of where a node is
    /// drawn reads [`DisplayView::display_map`].
    pub moved_nodes: BTreeMap<RecipeNodeId, pncad::geom_core::RigidMotion<f64>>,
    /// The outline nodes that are not drawn
    /// ([`crate::world::draws_an_outline`]): a toggle turned off, or a
    /// profile the picture leaves out and no show draws.
    pub hidden_outlines: BTreeSet<RecipeNodeId>,
    /// The profiles and paths drawn in place of a node built from them
    /// that has no value, each with those nodes
    /// ([`crate::world::Picture::outline_stand_ins`]): the outline lane
    /// draws one in the stand-in mark where one of them failed.
    pub outline_stand_ins: BTreeMap<RecipeNodeId, Vec<RecipeNodeId>>,
    /// The spaces the author hid: what draws in one is dropped
    /// ([`DisplayView::outline`]; a body's drawings are in
    /// [`DisplayView::hidden_drawn`]).
    pub hidden_spaces: BTreeSet<VarId>,
    /// **The committed profile drawn by its edit preview instead**
    /// ([`DisplayView::previewing`]): the committed-profile lane leaves
    /// its committed outline out, and the pick and the selection marks
    /// read the preview's outline as that node's
    /// ([`crate::pickindex::PickIndex::drawn_outline`]), so a cursor
    /// meets what is drawn. `None` from [`DisplayState::view`], which
    /// knows no editor.
    pub previewed_profile: Option<PreviewedProfile>,
    /// **The copies the placement editor draws where its draft stands
    /// them** ([`DisplayView::placing`]). `None` from
    /// [`DisplayState::view`], which knows no editor.
    pub previewed_placement: Option<PreviewedPlacement>,
    /// **The view the picture is seen through**, which sizes what is
    /// drawn at a size on screen rather than in the document (a datum:
    /// [`crate::sketch::ShownDatum::sized`]). The viewport sets it once
    /// a frame, through [`DisplayView::seen_through`], on a snapshot it
    /// binds once its camera settles. `None` from [`DisplayState::view`],
    /// which knows no camera, and for a reader with none: what is sized
    /// on screen is then drawn at a stated size in metres
    /// ([`crate::sketch::DATUM_HALF_UNSEEN`]).
    pub screen: Option<crate::screen::View>,
}

/// The part of a [`DisplayView`] that bodies are drawn by
/// ([`DisplayView::of_bodies`]), its fields as they are there.
#[derive(Debug, Clone)]
pub struct BodiesView {
    moved: BTreeMap<FrameKey, pncad::geom_core::RigidMotion<f64>>,
    moved_nodes: BTreeMap<RecipeNodeId, pncad::geom_core::RigidMotion<f64>>,
    hidden_drawn: Vec<crate::world::Drawn>,
    shown_drawn: Vec<crate::world::Drawn>,
    previewed_placement: Option<PreviewedPlacement>,
}

/// Two are one where they draw the same bodies, each moved by the same
/// frame bit for bit.
impl PartialEq for BodiesView {
    fn eq(&self, other: &Self) -> bool {
        fn alike<K: PartialEq>(
            a: &BTreeMap<K, pncad::geom_core::RigidMotion<f64>>,
            b: &BTreeMap<K, pncad::geom_core::RigidMotion<f64>>,
        ) -> bool {
            a.len() == b.len() && a.iter().zip(b).all(|(p, q)| p.0 == q.0 && p.1.bit_eq(q.1))
        }
        let Self {
            moved,
            moved_nodes,
            hidden_drawn,
            shown_drawn,
            previewed_placement,
        } = self;
        alike(moved, &other.moved)
            && alike(moved_nodes, &other.moved_nodes)
            && *hidden_drawn == other.hidden_drawn
            && *shown_drawn == other.shown_drawn
            && *previewed_placement == other.previewed_placement
    }
}

/// **The copies drawn where the placement editor's draft stands them**,
/// in place of where the drawn evaluation stands them: every copy the
/// draft's scratch solve stands elsewhere, the one it edits, every
/// copy mated to it and every copy placed from one of those, each a
/// copy of one body ([`crate::pickindex::preview_copies`]).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PreviewedPlacement {
    /// Placement → where its copy is drawn and where the draft stands it.
    pub copies: BTreeMap<RecipeNodeId, PreviewedCopy>,
}

/// **One copy as the placement editor previews it**: the space the
/// draft stands it in and its body's frame there, beside its frame in
/// the space the drawn evaluation stands it in
/// ([`crate::pickindex::preview_copies`]).
#[derive(Debug, Clone, Copy)]
pub struct PreviewedCopy {
    /// The space the draft stands the copy in, whose display frame it
    /// is drawn under.
    pub space: VarId,
    /// The map from the copy's body's frame as the drawn evaluation
    /// stands it to its frame as the draft stands it, beneath `space`'s
    /// display frame.
    carry: pncad::geom_core::RigidMotion<f64>,
}

impl PreviewedCopy {
    /// A copy drawn at `drawn` in its space, which the draft's scratch
    /// solve stands at `stands` in `space`. `None` for a copy drawn so far
    /// out that no finite map carries it back.
    #[must_use]
    pub fn of(
        space: VarId,
        drawn: pncad::geom_core::RigidMotion<f64>,
        stands: pncad::geom_core::RigidMotion<f64>,
    ) -> Option<Self> {
        let carry = stands.compose(drawn.inverse().ok()?).ok()?;
        Some(Self { space, carry })
    }

    /// The map from the copy's frame as drawn to its frame as the draft
    /// stands it, beneath its space's display frame.
    #[must_use]
    pub fn carry(&self) -> pncad::geom_core::RigidMotion<f64> {
        self.carry
    }
}

/// Two previews of a copy are one where it is drawn in one space by one
/// carry, bit for bit.
impl PartialEq for PreviewedCopy {
    fn eq(&self, other: &Self) -> bool {
        let Self { space, carry } = self;
        *space == other.space && carry.bit_eq(&other.carry)
    }
}

/// **Whether two display frames draw a picture in one place**, their
/// numbers equal, `0` and `-0` one; `None` a picture nobody moved.
pub(crate) fn drawn_alike(
    a: Option<&pncad::geom_core::RigidMotion<f64>>,
    b: Option<&pncad::geom_core::RigidMotion<f64>>,
) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.signed_zeros_folded().bit_eq(&b.signed_zeros_folded()),
        _ => false,
    }
}

/// **A committed profile as its edit preview draws it**: the node, and
/// the world polyline of each loop the preview draws
/// ([`crate::sketch::PreviewLoop::drawn_on`]). No loop where the preview
/// has nothing to draw, and the node is then drawn, and picked, by
/// nothing.
#[derive(Debug, Clone)]
pub struct PreviewedProfile {
    /// The profile node the edit door holds.
    pub node: RecipeNodeId,
    /// One world polyline per drawn loop, in authoring order.
    pub outline: Vec<Vec<pncad::geom_core::Point3<f64>>>,
}

impl PreviewedProfile {
    /// `node` drawn by `preview`, the one the frame's preview lane draws.
    pub fn of(node: RecipeNodeId, preview: Option<&crate::sketch::ProfilePreview>) -> Self {
        let outline = preview.map_or_else(Vec::new, |preview| {
            preview
                .loops
                .iter()
                .map(|lp| lp.drawn_on(&preview.plane))
                .collect()
        });
        Self { node, outline }
    }
}

impl DisplayView {
    /// The view that hides nothing and moves nothing — what every
    /// non-assembly consumer reads.
    pub fn none() -> Self {
        Self::default()
    }

    /// This view with a committed profile drawn by its edit preview
    /// instead ([`DisplayView::previewed_profile`]).
    #[must_use]
    pub fn previewing(self, profile: Option<PreviewedProfile>) -> Self {
        Self {
            previewed_profile: profile,
            ..self
        }
    }

    /// This view seen through `screen` ([`DisplayView::screen`]).
    #[must_use]
    pub fn seen_through(self, screen: Option<crate::screen::View>) -> Self {
        Self { screen, ..self }
    }

    /// This view with the copies drawn where the placement editor's
    /// draft stands them ([`DisplayView::previewed_placement`]).
    #[must_use]
    pub fn placing(self, placement: Option<PreviewedPlacement>) -> Self {
        Self {
            previewed_placement: placement,
            ..self
        }
    }

    /// **The placement editor's carry of `node`'s copy**, if it
    /// previews it ([`PreviewedCopy::carry`]).
    pub fn preview_carry(&self, node: RecipeNodeId) -> Option<pncad::geom_core::RigidMotion<f64>> {
        self.previewed(node).map(PreviewedCopy::carry)
    }

    /// **The display frame of the space `node` is drawn in**: the space
    /// the placement editor's draft stands its copy in where it previews
    /// it, else the node's own space's ([`DisplayView::moved_nodes`]).
    pub fn space_frame(&self, node: RecipeNodeId) -> Option<pncad::geom_core::RigidMotion<f64>> {
        match self.previewed(node) {
            Some(copy) => self.moved.get(&FrameKey::Space(copy.space)).copied(),
            None => self.moved_nodes.get(&node).copied(),
        }
    }

    /// **The display map `node`'s drawing is carried by**, in its
    /// space's coordinates: the placement editor's carry, then the
    /// display frame of the space it is drawn in. `None` where it is
    /// under neither.
    pub fn display_map(&self, node: RecipeNodeId) -> Option<pncad::geom_core::RigidMotion<f64>> {
        crate::scene::composed(self.space_frame(node), self.preview_carry(node))
    }

    fn previewed(&self, node: RecipeNodeId) -> Option<&PreviewedCopy> {
        self.previewed_placement.as_ref()?.copies.get(&node)
    }

    /// The node [`DisplayView::previewed_profile`] draws by its preview.
    pub fn previewed_node(&self) -> Option<RecipeNodeId> {
        self.previewed_profile.as_ref().map(|profile| profile.node)
    }

    /// **A committed outline of `node` as the picture draws it**, from
    /// its world polylines: `None` where it is hidden — its toggle off,
    /// or the space whose picture it is drawn in hidden — else each
    /// polyline under the display map its drawing is carried by
    /// ([`DisplayView::outline_map`]). The one rule the outline lane
    /// draws by and the pick index measures by, so an outline is picked
    /// where it is drawn and nowhere it is not.
    pub fn outline<'a>(
        &self,
        node: RecipeNodeId,
        key: FrameKey,
        copy: Option<RecipeNodeId>,
        loops: &'a [Vec<pncad::geom_core::Point3<f64>>],
    ) -> Option<std::borrow::Cow<'a, [Vec<pncad::geom_core::Point3<f64>>]>> {
        if self.hidden_outlines.contains(&node) {
            return None;
        }
        self.with_outline(key, copy, loops)
    }

    /// **Points drawn with an outline's picture `key`, whether or not the
    /// outline is drawn** — a mark that goes with its node rather than
    /// with its lines, as a revolve's axis goes with the revolve: `None`
    /// where the space the picture is drawn in is hidden, else each
    /// polyline under [`DisplayView::outline_map`].
    pub fn with_outline<'a>(
        &self,
        key: FrameKey,
        copy: Option<RecipeNodeId>,
        loops: &'a [Vec<pncad::geom_core::Point3<f64>>],
    ) -> Option<std::borrow::Cow<'a, [Vec<pncad::geom_core::Point3<f64>>]>> {
        let hidden_space = match key {
            FrameKey::Space(space) => self.hidden_spaces.contains(&space),
            FrameKey::Outline(_) => false,
        };
        if hidden_space {
            return None;
        }
        Some(match self.outline_map(key, copy) {
            None => std::borrow::Cow::Borrowed(loops),
            Some(map) => std::borrow::Cow::Owned(
                loops
                    .iter()
                    .map(|lp| lp.iter().map(|&p| map.transform_point(p)).collect())
                    .collect(),
            ),
        })
    }

    /// **The display map an outline drawn in the picture `key` is
    /// carried by** — `key` a committed drawing's
    /// ([`crate::sketch::CommittedOutline::frame`]) or an edit preview's
    /// ([`crate::sketch::edited_frame`]): the map `copy`'s body is
    /// carried by ([`DisplayView::display_map`]: the placement editor's
    /// carry of the copy, then the frame of the space it is drawn in)
    /// where a copy carries the drawing
    /// ([`crate::sketch::CommittedOutline::copy`]), else `key`'s display
    /// frame. `None` where it is under neither.
    pub fn outline_map(
        &self,
        key: FrameKey,
        copy: Option<RecipeNodeId>,
    ) -> Option<pncad::geom_core::RigidMotion<f64>> {
        let previewed = copy.and_then(|copy| self.previewed(copy));
        let frame = match previewed {
            Some(previewed) => self.moved.get(&FrameKey::Space(previewed.space)),
            None => self.moved.get(&key),
        };
        crate::scene::composed(frame.copied(), previewed.map(PreviewedCopy::carry))
    }

    /// **What of the view says where a body is drawn, and whether it is**:
    /// what a mark measured off drawn bodies stands for
    /// ([`DisplayView::display_map`], [`DisplayView::hides`]).
    pub fn of_bodies(&self) -> BodiesView {
        BodiesView {
            moved: self.moved.clone(),
            moved_nodes: self.moved_nodes.clone(),
            hidden_drawn: self.hidden_drawn.clone(),
            shown_drawn: self.shown_drawn.clone(),
            previewed_placement: self.previewed_placement.clone(),
        }
    }

    /// Whether the picture drops body `body` of `node`: a hidden
    /// drawing covers it and no shown one does.
    pub fn hides(&self, node: RecipeNodeId, body: u32) -> bool {
        self.hidden_drawn
            .iter()
            .any(|drawn| drawn.draws(node, body))
            && !self.shown_drawn.iter().any(|drawn| drawn.draws(node, body))
    }
}

/// **One space's toggle and its bodies'** — a group of the View
/// pane's list ([`Toggles`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpaceToggles {
    /// The space, or `None` for the bodies in no space, which have no
    /// space toggle.
    pub space: Option<VarId>,
    /// Whether the space's toggle is on: the author did not hide it.
    pub on: bool,
    /// Every body in the space, in document order.
    pub bodies: Vec<BodyToggle>,
}

/// **One body's toggle** in the View pane's list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BodyToggle {
    /// The node building the body.
    pub node: RecipeNodeId,
    /// Whether its toggle is on ([`Toggles::body_on`]).
    pub on: bool,
    /// Whether the default picture draws it: `false` for a body an
    /// operation reads as a body, which the pane says.
    pub drawn_by_default: bool,
}

/// **Every toggle the chrome draws**, read once over one document
/// ([`DisplayState::toggles`]): the View pane's list, and the state
/// the Properties pane's checkbox reads
/// ([`Toggles::body_on`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Toggles {
    /// The world first, then every other space that holds a body or an
    /// outline, in the document order of its first, each with every
    /// body of the document in it and every outline drawn in it; then
    /// what is in no space, if any. An outline drawn in two spaces has
    /// a row in each, the one toggle.
    pub groups: Vec<SpaceToggles>,
}

impl Toggles {
    /// `node`'s toggle, if it builds a body.
    pub fn body(&self, node: RecipeNodeId) -> Option<&BodyToggle> {
        self.groups
            .iter()
            .flat_map(|group| &group.bodies)
            .find(|body| body.node == node)
    }

    /// **Whether `node`'s toggle is on** — the one reading every pane
    /// draws: some drawing is of its body (the default's, or a show)
    /// and no toggle turned off reaches it; for an outline, its own
    /// toggle is not off. A body whose space is
    /// hidden keeps its own toggle on.
    pub fn body_on(&self, node: RecipeNodeId) -> bool {
        self.body(node).is_some_and(|body| body.on)
    }
}

/// **What a display fact was held on**: a body, by the node building
/// it, or a space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Held {
    /// A body's toggle, or the node a free-move was opened on.
    Node(RecipeNodeId),
    /// A space's hide.
    Space(VarId),
}

/// **One display fact the document withdrew**, and the typed fault
/// that says why it can no longer hold.
///
/// [`DisplayState::prune`] decides what to drop by asking a display
/// predicate, and the predicate answers an [`AdmissionFault`] whose
/// `Display` already names the cause and the remedy. Carrying the
/// answer instead of testing it with `is_ok` is what lets the chrome
/// render the fault through its own `Display` rather than compose
/// prose about it: the cause is the whole content of the sentence, and
/// it exists exactly once, here.
#[derive(Debug, Clone, PartialEq)]
pub struct Withdrawn {
    /// What the display fact was taken on: the body or the space
    /// hidden, the node a killed gesture was opened on, and, for a
    /// discarded frame — which is keyed by its picture — the node whose
    /// gesture committed it last.
    pub held: Held,
    /// Why the document no longer admits it.
    ///
    /// **[`AdmissionFault`] and not [`DisplayFault`]**, because the
    /// causes a prune can withdraw on are exactly what its tests
    /// ([`drawing_check`], [`space_hide_check`], [`frame_check`] and the
    /// gesture's, which asks its own body the same space question)
    /// answer — and because [`crate::frame::Withdrawal`] joins several
    /// of these into one sentence with
    /// [`crate::frame::LIST_SEPARATOR`], which is a claim about what
    /// those sentences can say.
    pub cause: AdmissionFault,
}

/// **What a [`DisplayState::prune`] withdrew**, per kind of display
/// fact — the report a caller turns into what the user reads.
///
/// # Three facts, not one
///
/// A discarded probe, a dropped hide and a killed gesture are all
/// display state the document stopped admitting, and they are NOT the
/// same news:
///
/// - A **supersession** is a substitution. The user's hand placement
///   was an answer to "where does this part go", and the pin that
///   landed is a better answer to the same question — the document now
///   says where the part goes, and the probe steps aside for it. The
///   picture loses the probe treatment and keeps the part.
/// - A **dropped hide** (or show) is not superseded by anything. The user asked
///   for a body or a space not to be drawn, and the document did not
///   answer that question differently; it made the question unaskable —
///   the body or the space is gone, and nothing takes the hide's place.
/// - A **killed gesture** is neither. It is the drag the user's hand
///   is still on, and nothing substituted for it: the placement it
///   would have landed was never asked of the document, so there is no
///   better answer to step aside for. The picture loses a preview the
///   user was steering. It is also the only one of the three that can
///   happen at most once, because at most one free-move gesture is in
///   flight.
///
/// So they are ranked together and worded apart. Nothing here composes
/// any of the three sentences: the fields carry the faults, and the
/// chrome renders each one through its own `Display`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PruneReport {
    /// Pictures whose COMMITTED free-move frame was discarded, each by
    /// the node whose gesture committed it, with the [`frame_check`]
    /// fault that discarded it — the space no longer shown or gone, the
    /// free profile gone or drawn on a frame in a space.
    ///
    /// **Only committed probes.** A gesture in flight when the
    /// transition lands dies too; it is `killed_gesture`, because it
    /// is not a supersession.
    pub superseded: Vec<Withdrawn>,
    /// Bodies and spaces whose HIDE was dropped, each with the
    /// [`drawing_check`] or [`space_hide_check`] fault that dropped it:
    /// the document no longer holds what was hidden.
    pub dropped_hides: Vec<Withdrawn>,
    /// Bodies whose SHOW was dropped, each with the [`drawing_check`]
    /// fault that dropped it: the document no longer holds what was
    /// shown. Apart from the hides because the two are different news:
    /// a hide dropped is a body the author put away gone, a show
    /// dropped one they brought out.
    pub dropped_shows: Vec<Withdrawn>,
    /// The in-flight free-move gesture this prune killed, by the
    /// node it was opened on, with the fault that killed it — the
    /// node gone, or its body no longer in the space the gesture moves — or
    /// `None`, which is
    /// both "no gesture was in flight" and "the one in flight still
    /// holds". The two are the same news to a reader: nothing was
    /// taken.
    ///
    /// **`Option` rather than a `Vec`**, because a [`DisplayState`]
    /// holds one free-move gesture and a prune can kill at most that
    /// one. A collection here would carry a plural no caller could
    /// produce and every reader would have to word.
    pub killed_gesture: Option<Withdrawn>,
}

impl PruneReport {
    /// Whether the prune withdrew nothing at all — the ordinary case,
    /// and the one a caller reports nothing for.
    ///
    /// Crate-private: [`DisplayState::prune`] reads it deciding whether
    /// the revision moved, and `DocSession::land` deciding whether a
    /// landing's prune is news to keep. The two types themselves are `pub`
    /// structurally rather than by choice — this is `prune`'s return
    /// type and [`Withdrawn`] is the element type of three public
    /// [`crate::session::OpOutcome`] fields, so neither could be
    /// narrower and both are re-exported to keep those fields
    /// nameable.
    ///
    /// **Destructured rather than field-read**, so a fourth kind of
    /// withdrawal is E0027 here rather than a withdrawal that leaves
    /// the revision where it was — which is the chrome not rebuilding
    /// a picture that changed.
    pub(crate) fn is_empty(&self) -> bool {
        let Self {
            superseded,
            dropped_hides,
            dropped_shows,
            killed_gesture,
        } = self;
        superseded.is_empty()
            && dropped_hides.is_empty()
            && dropped_shows.is_empty()
            && killed_gesture.is_none()
    }
}

/// **The author's toggles set apart**, by the node building each body:
/// `true` a show, `false` a hide ([`DisplayState::set_body_on`]).
type Toggled = BTreeMap<RecipeNodeId, bool>;

/// The bodies `toggled` shows.
fn shown_of(toggled: &Toggled) -> Shown {
    Shown::of(
        toggled
            .iter()
            .filter(|&(_, &on)| on)
            .map(|(&node, _)| node)
            .collect(),
    )
}

/// **Whether a toggle turned off reaches `drawn`**: its body's own, or
/// a `⊔`'s it is a piece of.
fn drawing_off(toggled: &Toggled, drawn: &Drawn) -> bool {
    core::iter::once(&drawn.node)
        .chain(&drawn.within)
        .any(|node| toggled.get(node) == Some(&false))
}

/// **Whether `node`'s toggle reads on under `toggled`**, over the
/// picture it shows — the one home every toggle is read from, in two
/// arms. A body's: some drawing is of its body and no toggle turned off
/// reaches it. An outline's: its own toggle is the only one that reaches
/// it, and without it, it reads as the picture takes it
/// ([`crate::world::Picture::taken_outlines`]).
fn on_in(
    doc: &Doc<ProfileProgram>,
    toggled: &Toggled,
    picture: &crate::world::Picture,
    node: RecipeNodeId,
) -> bool {
    if doc.node(node).is_some_and(crate::world::draws_an_outline) {
        return (toggled.get(&node).copied()).unwrap_or(!picture.taken_outlines.contains(&node));
    }
    picture
        .drawn
        .iter()
        .any(|drawn| drawn.of_node(node) && !drawing_off(toggled, drawn))
}

/// **What a free-move gesture holds**: the picture it moves, and the
/// node whose drawing the gesture was opened on, which the preview and
/// the commit name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Probe {
    key: FrameKey,
    node: RecipeNodeId,
}

/// **A committed free-move frame**, the node whose gesture committed it,
/// which a withdrawal names, and who wrote it.
#[derive(Debug, Clone, Copy)]
struct Moved {
    frame: pncad::geom_core::RigidMotion<f64>,
    node: RecipeNodeId,
    by: MovedBy,
}

/// **Who wrote a display frame.** One that goes is news where a person's
/// work goes with it, and nothing where an insert set the part down clear
/// of the rest and nobody has moved it since.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovedBy {
    /// An "Add part…" gesture.
    Insert,
    /// A person's free-move.
    Person,
}

/// **The one home** for hide and free-move state (the seam-friction
/// inventory discipline: no per-widget shadows). Owned by the session;
/// every mutation is a typed operation routed through it.
#[derive(Debug, Clone, Default)]
pub struct DisplayState {
    /// **Each body's toggle the author set apart from what it would
    /// read without them**, by the node building it: `true` a show,
    /// `false` a hide (module docs). A body absent reads as the rest
    /// of the picture leaves it.
    toggled: Toggled,
    /// The spaces the author hid.
    hidden_spaces: BTreeSet<VarId>,
    /// **The nodes the picture stands before**, none at the document's
    /// end ([`DisplayState::set_before`]): drawn and picked as
    /// [`crate::world::Picture::before`] them — the bodies they and
    /// their readers took over shown, and their own drawings hidden —
    /// while a tool is open that asks it ([`crate::tools::Tools::standing`]).
    /// Not the author's toggles, which it neither reads nor writes.
    before: BTreeSet<RecipeNodeId>,
    /// The committed free-move frames, keyed by the picture each was
    /// drawn for (DI5).
    moves: BTreeMap<FrameKey, Moved>,
    /// The free-move gesture in flight, if any.
    ///
    /// **Not spelled `gesture`.** [`crate::session::DocSession`] holds
    /// a `gesture` of its own — the VALUE drag a slot or parameter
    /// field opens — and the two are independent drags that can be
    /// open at once, so one field name must not stand for both. Why
    /// that overlap is sound, the identity it rests on, and why DI5
    /// keeps it so (a release writes nothing to the document) are
    /// stated at
    /// [`crate::session::SessionOp::permitted_during_value_gesture`].
    free_move: g1::Slot<Probe, pncad::geom_core::RigidMotion<f64>>,
    /// Bumped on every visible change — the chrome's cheap "does the
    /// drawn scene need rebuilding" key, beside the evaluation
    /// generation and δ.
    revision: u64,
}

impl DisplayState {
    /// Empty display state: nothing hidden, nothing probed.
    pub fn new() -> Self {
        Self::default()
    }

    /// The revision counter (see the field docs).
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Whether `space` is hidden.
    pub fn is_space_hidden(&self, space: VarId) -> bool {
        self.hidden_spaces.contains(&space)
    }

    /// The toggles the author set apart, by the node building each
    /// body: `true` a show, `false` a hide.
    pub fn toggled(&self) -> &BTreeMap<RecipeNodeId, bool> {
        &self.toggled
    }

    /// The hidden spaces.
    pub fn hidden_spaces(&self) -> &BTreeSet<VarId> {
        &self.hidden_spaces
    }

    /// The bodies the toggles show ([`crate::world::Picture::showing`]).
    pub fn shown(&self) -> Shown {
        shown_of(&self.toggled)
    }

    /// **The nodes the picture stands before**
    /// ([`DisplayState::set_before`]).
    pub fn before(&self) -> &BTreeSet<RecipeNodeId> {
        &self.before
    }

    /// **Stand the picture before each of `nodes`, or again at the
    /// document's end** (none): the picture drawn and picked is then
    /// [`crate::world::Picture::before`] them, the toggles' shows and
    /// hides kept over it. What the re-pick tool opens on
    /// ([`crate::combine::RepickTool`]), so that a pick on the drawn
    /// picture names only what stands upstream of the node whose read
    /// it re-points.
    ///
    /// # Errors
    ///
    /// [`AdmissionFault::NoSuchNode`] for a node `doc` does not hold.
    pub fn set_before(
        &mut self,
        doc: &Doc<ProfileProgram>,
        nodes: BTreeSet<RecipeNodeId>,
    ) -> Result<(), DisplayFault> {
        if let Some(&node) = nodes.iter().find(|&&node| doc.node(node).is_none()) {
            return Err(AdmissionFault::NoSuchNode {
                node: crate::nodes::Named::of(doc, node),
            }
            .into());
        }
        if self.before != nodes {
            self.before = nodes;
            self.revision += 1;
        }
        Ok(())
    }

    /// **How the drawn and picked picture differs from the document's
    /// default**, which the pick index's key carries
    /// ([`crate::pickindex::PictureKey`]): the toggles' shows, and the
    /// nodes the picture stands before ([`DisplayState::set_before`]),
    /// whose [`crate::world::Picture::before`] — covers and all — is
    /// what [`crate::world::Picture::showing`] then draws.
    pub fn picture_shown(&self) -> Shown {
        self.shown().standing_before(self.before.clone())
    }

    /// The nodes the picture standing before others leaves undrawn
    /// ([`crate::world::at_and_after`]); empty while it stands at the
    /// document's end.
    fn left_out(&self, doc: &Doc<ProfileProgram>) -> BTreeSet<RecipeNodeId> {
        crate::world::at_and_after(doc, &self.before)
    }

    /// **Every toggle, over `doc`** ([`Toggles`]): the world first,
    /// then every other space holding a body or an outline, each with every
    /// body of `doc` in it and every outline drawn in it
    /// ([`crate::world::drawn_spaces`]), then what is in no space.
    pub fn toggles(&self, doc: &Doc<ProfileProgram>, standing: &RunStanding) -> Toggles {
        let default = crate::world::Picture::of(doc, standing);
        let picture = crate::world::Picture::showing(doc, standing, &self.shown());
        let space_on = |space: VarId| !self.hidden_spaces.contains(&space);
        let mut groups = vec![SpaceToggles {
            space: Some(VarId::WORLD),
            on: space_on(VarId::WORLD),
            bodies: Vec::new(),
        }];
        let shown = default.shown_spaces(doc);
        for node in doc.ids() {
            let Some(built) = doc
                .node(node)
                .filter(|built| crate::world::draws_something(built))
            else {
                continue;
            };
            let outline = crate::world::draws_an_outline(built);
            let drawn_by_default = if outline {
                !default.taken_outlines.contains(&node)
            } else {
                default.draws_node(node)
            };
            let body = BodyToggle {
                node,
                on: on_in(doc, &self.toggled, &picture, node),
                drawn_by_default,
            };
            // A body's row is in its own space; an outline's in each
            // space it is drawn in, whose hide drops it.
            let spaces = if outline {
                crate::world::drawn_spaces(doc, &shown, node)
            } else {
                BTreeSet::from([doc.node_space(node)])
            };
            for space in spaces {
                match groups.iter_mut().find(|group| group.space == space) {
                    Some(group) => group.bodies.push(body),
                    None => groups.push(SpaceToggles {
                        space,
                        on: space.is_none_or(space_on),
                        bodies: vec![body],
                    }),
                }
            }
        }
        // The bodies in no space last.
        groups.sort_by_key(|group| group.space.is_none());
        Toggles { groups }
    }

    /// The committed free-move frame of the picture `key`, if any. The
    /// in-flight preview is NOT reported here — [`DisplayState::view`]
    /// is the door that composes both.
    pub fn free_move_of(
        &self,
        key: impl Into<FrameKey>,
    ) -> Option<&pncad::geom_core::RigidMotion<f64>> {
        self.moves.get(&key.into()).map(|moved| &moved.frame)
    }

    /// The node a free-move gesture is currently probing, if one is in
    /// flight.
    pub fn probing(&self) -> Option<RecipeNodeId> {
        self.free_move.held().map(|probe| probe.node)
    }

    /// The snapshot the scene and pick paths consume, resolved onto the
    /// drawings of `doc`'s picture under `standing`
    /// ([`crate::world::Picture`]): a body's hide onto the drawings it
    /// is — the body, or for a `⊔` with a value its pieces — a space's
    /// hide and frame onto every drawing in the space
    /// ([`Doc::node_space`]), and a free profile's frame onto its
    /// outline ([`DisplayView::outline`]).
    pub fn view(&self, doc: &Doc<ProfileProgram>, standing: &RunStanding) -> DisplayView {
        let mut moved: BTreeMap<FrameKey, pncad::geom_core::RigidMotion<f64>> = self
            .moves
            .iter()
            .map(|(&key, held)| (key, held.frame))
            .collect();
        if let Some((probe, &frame)) = self.free_move.previewing() {
            moved.insert(probe.key, frame);
        }
        let mut hidden_drawn = Vec::new();
        let mut shown_drawn = Vec::new();
        let mut moved_nodes = BTreeMap::new();
        let left_out = self.left_out(doc);
        let picture = crate::world::Picture::showing(doc, standing, &self.picture_shown());
        let taken = (picture.taken_outlines.iter())
            .filter(|node| self.toggled.get(node) != Some(&true))
            .copied();
        let hidden_outlines: BTreeSet<RecipeNodeId> = self
            .toggled
            .iter()
            .filter(|&(&node, &on)| {
                !on && doc.node(node).is_some_and(crate::world::draws_an_outline)
            })
            .map(|(&node, _)| node)
            .chain(
                left_out
                    .iter()
                    .copied()
                    .filter(|&node| doc.node(node).is_some_and(crate::world::draws_an_outline)),
            )
            .chain(taken)
            .collect();
        let outline_stand_ins = (picture.outline_stand_ins.iter())
            .filter(|(node, _)| !hidden_outlines.contains(node))
            .map(|(&node, readers)| (node, readers.clone()))
            .collect();
        for drawn in picture.drawn {
            let space = doc.node_space(drawn.node);
            if let Some(&frame) = space.and_then(|space| moved.get(&FrameKey::Space(space))) {
                moved_nodes.insert(drawn.node, frame);
            }
            let hidden = drawing_off(&self.toggled, &drawn)
                || space.is_some_and(|space| self.hidden_spaces.contains(&space));
            if hidden {
                hidden_drawn.push(drawn);
            } else {
                shown_drawn.push(drawn);
            }
        }
        DisplayView {
            moved,
            hidden_drawn,
            shown_drawn,
            moved_nodes,
            hidden_outlines,
            outline_stand_ins,
            hidden_spaces: self.hidden_spaces.clone(),
            previewed_profile: None,
            previewed_placement: None,
            screen: None,
        }
    }

    /// **The frame an "Add part…" gesture writes for `space`**,
    /// holding `node`: display metadata of the kind a free-move commits
    /// (IDENTITY DI5), written by the session where its gesture's
    /// history step puts it ([`crate::session::DocSession`]).
    pub(crate) fn place_space(
        &mut self,
        space: VarId,
        node: RecipeNodeId,
        frame: pncad::geom_core::RigidMotion<f64>,
    ) {
        self.moves.insert(
            FrameKey::Space(space),
            Moved {
                frame,
                node,
                by: MovedBy::Insert,
            },
        );
        self.revision += 1;
    }

    /// **The frame of `space` taken back with the gesture that wrote
    /// it**: an undo of an insert takes the frame the insert wrote, which
    /// is no withdrawal — nobody's frame is lost.
    pub(crate) fn take_space_frame(
        &mut self,
        space: VarId,
        frame: pncad::geom_core::RigidMotion<f64>,
    ) {
        let key = FrameKey::Space(space);
        if self
            .moves
            .get(&key)
            .is_some_and(|held| held.frame.bit_eq(&frame))
        {
            self.moves.remove(&key);
            self.revision += 1;
        }
    }

    /// Whether any committed frame draws a picture away from where the
    /// document has it.
    #[must_use]
    pub fn holds_frames(&self) -> bool {
        !self.moves.is_empty()
    }

    /// **The committed frames, as a save keeps them** beside the
    /// document ([`crate::layout`]), in key order, each with how `doc`
    /// says its space or profile. A space's frame carries a witness — a
    /// node `doc` draws in the space now, the one whose gesture wrote
    /// the frame where it still is one — and how `doc` says it. A frame
    /// is the space's (DI5) whichever node wrote it, so a writer since
    /// deleted or moved away does not lose it: the witness is whatever
    /// stands in the space at the save. A free profile's frame needs
    /// none: a node id names one authored node across history (DI1). A
    /// gesture in flight is not committed and is not among them.
    pub fn saved_frames(
        &self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
    ) -> Vec<SavedFrame> {
        let drawn = crate::world::Picture::of(doc, standing).nodes();
        self.moves
            .iter()
            .map(|(&key, held)| {
                let (key, said) = match key {
                    FrameKey::Space(space) => {
                        let stands = |node: &RecipeNodeId| doc.node_space(*node) == Some(space);
                        let witness = Some(held.node)
                            .filter(|node| drawn.contains(node) && stands(node))
                            .or_else(|| drawn.iter().copied().find(stands))
                            .unwrap_or(held.node);
                        let said = Stands::at(doc, space).name();
                        let witness_said = crate::nodes::name_of(doc, witness);
                        (
                            SavedKey::Space {
                                space,
                                witness,
                                witness_said,
                            },
                            said,
                        )
                    }
                    FrameKey::Outline(node) => {
                        (SavedKey::Outline(node), crate::nodes::name_of(doc, node))
                    }
                };
                SavedFrame {
                    key,
                    frame: held.frame,
                    said,
                    by: held.by,
                }
            })
            .collect()
    }

    /// **Restore the frames a layout saved** over the document just
    /// opened, and answer the ones it cannot hold, each with why: one a
    /// person moved, since an insert's own is no work ([`MovedBy`]).
    ///
    /// A frame belongs to its picture while its key still names one —
    /// the one rule every held frame is asked by ([`frame_standing`];
    /// DI5) — so that is asked here as the prune asks it. What a restore
    /// adds is not a second rule about belonging but the check that the
    /// key names the picture the frame was drawn for: a space's witness
    /// still stands in it ([`Unheld::Replaced`]), and a profile's node is
    /// a profile ([`Unheld::NotAnOutline`]; its id needs no witness, DI1).
    /// Both stand beside the one rule rather than in it because only a
    /// key read from a file can fail them: the session keys a frame by
    /// what [`free_move_check`] read off the document it holds, which is
    /// a profile and, for a space, its own. Whether a space is shown is
    /// the picture's under `standing`, the run the session restores at
    /// (the first landing that answers the opened document); the rest is
    /// the recipe's.
    pub fn restore(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        frames: &[SavedFrame],
    ) -> Vec<Unrestored> {
        let shown = crate::world::shown_spaces(doc, standing);
        let mut dropped = Vec::new();
        for saved in frames {
            let key = saved.key.frame_key();
            let is_profile = |node: RecipeNodeId| {
                doc.node(node).is_none_or(|built| {
                    crate::world::outline_kind(built) == Some(crate::world::OutlineKind::Steps)
                })
            };
            let held = match &saved.key {
                SavedKey::Outline(node) if !is_profile(*node) => Err(Unheld::NotAnOutline),
                _ => Ok(()),
            }
            .and_then(|()| frame_standing(doc, &shown, key).map_err(|why| Unheld::of(doc, why)))
            .and_then(|()| match &saved.key {
                SavedKey::Space {
                    space,
                    witness,
                    witness_said,
                } => {
                    if doc.node_space(*witness) == Some(*space) {
                        Ok(*witness)
                    } else {
                        Err(Unheld::Replaced {
                            witness: witness_said.clone(),
                        })
                    }
                }
                SavedKey::Outline(node) => Ok(*node),
            });
            match held {
                Ok(node) => {
                    self.moves.insert(
                        key,
                        Moved {
                            frame: saved.frame,
                            node,
                            by: saved.by,
                        },
                    );
                    self.revision += 1;
                }
                Err(_) if saved.by == MovedBy::Insert => {}
                Err(why) => dropped.push(Unrestored {
                    key,
                    said: saved.said.clone(),
                    why,
                }),
            }
        }
        dropped
    }

    /// **Turn the toggle of the body `node` builds `on` or off**, over
    /// what it reads now (module docs): a toggle that would read `on`
    /// without the author's own setting of it holds nothing, and one
    /// that would not holds `on` — a show where the rest of the picture
    /// leaves the body out, a hide where it draws it.
    ///
    /// # Errors
    ///
    /// [`drawing_check`]'s: [`AdmissionFault::NoSuchNode`] and
    /// [`AdmissionFault::DrawsNothing`].
    pub fn set_body_on(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        node: RecipeNodeId,
        on: bool,
    ) -> Result<(), DisplayFault> {
        drawing_check(doc, node)?;
        let mut without = self.toggled.clone();
        without.remove(&node);
        let picture = crate::world::Picture::showing(doc, standing, &shown_of(&without));
        let changed = if on_in(doc, &without, &picture, node) == on {
            self.toggled.remove(&node).is_some()
        } else {
            self.toggled.insert(node, on) != Some(on)
        };
        if changed {
            self.revision += 1;
        }
        Ok(())
    }

    /// Hide or show `space`, every body drawn in it.
    ///
    /// # Errors
    ///
    /// [`space_hide_check`]'s: [`AdmissionFault::NotASpace`].
    pub fn set_space_hidden(
        &mut self,
        doc: &Doc<ProfileProgram>,
        space: VarId,
        hidden: bool,
    ) -> Result<(), DisplayFault> {
        space_hide_check(doc, space)?;
        let changed = if hidden {
            self.hidden_spaces.insert(space)
        } else {
            self.hidden_spaces.remove(&space)
        };
        if changed {
            self.revision += 1;
        }
        Ok(())
    }

    /// Open a free-move gesture on the picture `node` is drawn in (DI5),
    /// as [`free_move_check`] reads it: its space's, or a free profile's
    /// own.
    ///
    /// The in-flight refusal and the order — admission checked only
    /// once the probe slot is known free — are [`g1::Slot::begin`]'s,
    /// held there for both gestures.
    ///
    /// # Errors
    ///
    /// [`DisplayFault::FreeMoveInFlight`], and [`free_move_check`]'s
    /// refusals.
    pub fn begin_free_move(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        eval: Option<&Evaluation<f64>>,
        node: RecipeNodeId,
    ) -> Result<(), DisplayFault> {
        self.free_move.begin(free_move_words(), || {
            let key = free_move_check(doc, standing, eval, node)?;
            Ok(Probe { key, node })
        })
    }

    /// Stream one preview frame into the in-flight gesture, replacing
    /// the last: the composed display value is `frame`, never an
    /// accumulation of deltas. The replacement and the two refusals are
    /// [`g1::Slot::preview`]'s; what is this door's own is that the
    /// frame was written with finite numbers, and the session box asked of the picture
    /// under `frame` ([`box_check`]; DI5: nothing is free-moved outside
    /// it), which reads `eval`, an evaluation answering `doc`.
    ///
    /// **It names a node, and the probe is its picture's**: the name is
    /// checked before the frame is, as the picture what `node` draws is
    /// in in `doc` ([`handle_key`]: a body's own space, an outline's the
    /// one it is drawn in, a free profile's own), so a drag on any body
    /// or outline drawn in the probed space drives the one probe, and a
    /// drag on one of another picture cannot compose its frame onto it.
    /// [`DisplayFault::WrongFreeMove`] carries the argument.
    ///
    /// # Errors
    ///
    /// [`DisplayFault::NoFreeMove`], [`DisplayFault::WrongFreeMove`],
    /// [`DisplayFault::FrameNotFinite`], [`DisplayFault::PastSessionBox`],
    /// and [`AdmissionFault::NotEvaluated`] with no evaluation to ask
    /// the box of.
    pub fn preview_free_move(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        eval: Option<&Evaluation<f64>>,
        node: RecipeNodeId,
        frame: crate::session::ProbeFrame,
        tol: Tol,
    ) -> Result<(), DisplayFault> {
        let key = handle_key(doc, standing, node).ok();
        let shown = self.shown();
        self.free_move.preview(
            free_move_words(),
            |probed| Some(probed.key) == key,
            |probed| {
                let frame = frame
                    .motion()
                    .map_err(|error| DisplayFault::FrameNotFinite { error })?;
                let eval = eval.ok_or_else(|| AdmissionFault::NotEvaluated {
                    node: crate::nodes::Named::of(doc, node),
                })?;
                box_check(doc, eval, &shown, probed.key, &frame, tol)?;
                Ok((frame, ()))
            },
        )?;
        self.revision += 1;
        Ok(())
    }

    /// Land the gesture: its last previewed frame becomes the committed
    /// frame of the picture it moves, keyed by it ([`FrameKey`]). It
    /// writes nothing to the document (DI5). The no-move rule — a gesture
    /// that never previewed lands nothing — and the name check that
    /// leaves a probe this commit does not name in flight are
    /// [`g1::Slot::commit`]'s, which is where they are held for both
    /// gestures; this door lands what it hands back.
    ///
    /// A bit-exact identity commit REMOVES the entry: "probed to
    /// exactly where the document draws it" is the same picture as
    /// "not probed", and the distinctness treatment must not mark a
    /// part that is not displaced.
    ///
    /// Names its node, read as its picture, for
    /// [`DisplayState::preview_free_move`]'s reason.
    ///
    /// **The session box is asked again here** ([`box_check`]), of the
    /// document as it stands now with `eval` answering it: an edit may
    /// land while the gesture is held
    /// ([`crate::session::SessionOp::permitted_during_free_move`]) and
    /// grow the picture under a frame its preview was admitted for. A
    /// refusal leaves the gesture in flight, to be previewed again or
    /// cancelled.
    ///
    /// # Errors
    ///
    /// [`DisplayFault::NoFreeMove`], [`DisplayFault::WrongFreeMove`],
    /// the box's refusals, and [`AdmissionFault::NotEvaluated`] with no
    /// evaluation answering `doc` to ask the box of.
    pub fn commit_free_move(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        eval: Option<&Evaluation<f64>>,
        node: RecipeNodeId,
        tol: Tol,
    ) -> Result<(), DisplayFault> {
        let key = handle_key(doc, standing, node).ok();
        if let Some((probed, frame)) = self.free_move.previewing()
            && Some(probed.key) == key
            && !frame.is_identity_bits()
        {
            let eval = eval.ok_or_else(|| AdmissionFault::NotEvaluated {
                node: crate::nodes::Named::of(doc, node),
            })?;
            box_check(doc, eval, &self.shown(), probed.key, frame, tol)?;
        }
        let landed = self
            .free_move
            .commit(free_move_words(), |probed| Some(probed.key) == key)?;
        if let Some((probed, frame)) = landed {
            if frame.is_identity_bits() {
                self.moves.remove(&probed.key);
            } else {
                self.moves.insert(
                    probed.key,
                    Moved {
                        frame,
                        node: probed.node,
                        by: MovedBy::Person,
                    },
                );
            }
            self.revision += 1;
        }
        Ok(())
    }

    /// Abandon the gesture, restoring the committed picture. The
    /// revision moves only for a probe that had previewed, which is
    /// what [`g1::Slot::cancel`] answers: one that never moved put
    /// nothing on screen to take off it.
    ///
    /// # Errors
    ///
    /// [`DisplayFault::NoFreeMove`].
    pub fn cancel_free_move(&mut self) -> Result<(), DisplayFault> {
        if self.free_move.cancel(free_move_words())? {
            self.revision += 1;
        }
        Ok(())
    }

    /// Reconcile this state with a document: DISCARD every committed
    /// frame whose key no longer names its picture (a space no longer
    /// shown or gone, a free profile gone or drawn on a frame in a space;
    /// DI5), drop hidden entries whose body or space is gone, and kill
    /// an in-flight gesture whose node is gone or whose drawing is no
    /// longer in the picture it moves.
    ///
    /// `eval` is an evaluation of `doc` itself, or `None`. The session
    /// prunes twice: when the document changes, with no evaluation,
    /// which withdraws what the document alone says — every frame
    /// ([`frame_check`]), and a gesture whose copy is gone or placed
    /// elsewhere — and when the evaluation answering it lands, which
    /// withdraws a gesture whose copy no longer evaluates. A landing of
    /// a value gesture's scratch prunes through
    /// [`DisplayState::prune_structural`] instead.
    ///
    /// **Returns the [`PruneReport`]** — every withdrawn display fact
    /// that a person set (a frame an insert wrote is dropped unsaid,
    /// [`MovedBy`]),
    /// each carrying the fault that withdrew it, so a caller reports
    /// what happened and why rather than inferring either. The faults
    /// come from the same predicates that decide: the decision and its
    /// explanation are one value, and there is no second place for
    /// them to disagree.
    ///
    /// A killed in-flight gesture is in neither LIST, because it
    /// committed nothing and there can be only one of it; it is the
    /// report's [`PruneReport::killed_gesture`], carrying the same
    /// kind of fault as the other two.
    pub fn prune(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        eval: Option<&Evaluation<f64>>,
    ) -> PruneReport {
        self.prune_with(doc, standing, eval, Answers::All)
    }

    /// [`DisplayState::prune`] against a value gesture's scratch and the
    /// evaluation of it that landed, acting on what the node graph
    /// decides — a re-target, a node gone — and not on a
    /// refused placement: the scratch shares the committed graph, so its
    /// landing answers the committed document's structure, and a
    /// preview the user may still cancel discards no committed display
    /// state over a value. A refusal is not told apart by what decided
    /// it, so a graph-decided one waits too ([`Answers::Structural`]).
    ///
    /// The session runs it when a scratch landing overtakes a committed
    /// edit's own landing (a pin committed, then a drag previewed before
    /// the pin landed), so the pin takes effect mid-drag rather than
    /// after the drag ends.
    pub fn prune_structural(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        eval: &Evaluation<f64>,
    ) -> PruneReport {
        self.prune_with(doc, standing, Some(eval), Answers::Structural)
    }

    /// [`DisplayState::prune`]'s body, over which answers it acts on.
    fn prune_with(
        &mut self,
        doc: &Doc<ProfileProgram>,
        standing: &RunStanding,
        eval: Option<&Evaluation<f64>>,
        answers: Answers,
    ) -> PruneReport {
        let shown = crate::world::shown_spaces(doc, standing);
        let mut superseded = Vec::new();
        let stood = self.moves.len();
        self.moves
            .retain(|&key, held| match held_check(doc, &shown, key, held.node) {
                Ok(()) => true,
                Err(cause) => {
                    if held.by == MovedBy::Person {
                        superseded.push(Withdrawn {
                            held: Held::Node(held.node),
                            cause,
                        });
                    }
                    false
                }
            });
        // A frame an insert wrote goes with nothing said, and the picture
        // is drawn again without it.
        if self.moves.len() != stood {
            self.revision += 1;
        }
        let dropped_toggle = |on: bool| {
            self.toggled
                .iter()
                .filter(move |&(_, &held)| held == on)
                .filter_map(|(&node, _)| {
                    drawing_check(doc, node).err().map(|cause| Withdrawn {
                        held: Held::Node(node),
                        cause,
                    })
                })
        };
        let dropped_shows: Vec<Withdrawn> = dropped_toggle(true).collect();
        let dropped_hides: Vec<Withdrawn> = dropped_toggle(false)
            .chain(self.hidden_spaces.iter().filter_map(|&space| {
                space_hide_check(doc, space).err().map(|cause| Withdrawn {
                    held: Held::Space(space),
                    cause,
                })
            }))
            .collect();
        for dropped in dropped_hides.iter().chain(&dropped_shows) {
            match dropped.held {
                Held::Node(node) => self.toggled.remove(&node).is_some(),
                Held::Space(space) => self.hidden_spaces.remove(&space),
            };
        }
        // A picture stands before no node the document no longer holds,
        // and at its end again where that was the last. Not a withdrawal it reports: the
        // re-pick tool that stood it there closes on the same loss and
        // says so ([`crate::combine::RepickEvent::NodeGone`]).
        let stood = self.before.len();
        self.before.retain(|&node| doc.node(node).is_some());
        if self.before.len() != stood {
            self.revision += 1;
        }
        // The fault is CARRIED, not tested: `is_err()` here would
        // throw away the one value that says why the drag under the
        // user's hand stopped, at the instant it is computed.
        let killed_gesture = self.free_move.held().and_then(|probe| {
            gesture_check(doc, standing, eval, &shown, *probe, answers)
                .err()
                .map(|cause| Withdrawn {
                    held: Held::Node(probe.node),
                    cause,
                })
        });
        if killed_gesture.is_some() {
            self.free_move.discard();
        }
        let report = PruneReport {
            superseded,
            dropped_hides,
            dropped_shows,
            killed_gesture,
        };
        if !report.is_empty() {
            self.revision += 1;
        }
        report
    }

    /// Forget everything — what opening a different document does.
    ///
    /// **Destructured rather than field-cleared**, so a field added to
    /// [`DisplayState`] is E0027 here rather than silently surviving
    /// the door that opens a different document.
    ///
    /// `revision` is the field the walk does not forget, and the one
    /// the pattern exists to keep visible: it is the chrome's rebuild
    /// key, so it is bumped when the reset was visible and never reset
    /// itself — a counter that went backwards would name a picture the
    /// chrome has already drawn.
    ///
    /// # Why this door returns no [`PruneReport`], and its sibling does
    ///
    /// This takes MORE than [`DisplayState::prune`] ever does — every
    /// hide and every placement, unconditionally — and says nothing
    /// about any of it. That asymmetry is decided here rather than
    /// left to be read as an oversight, and it turns on the two doors
    /// withdrawing display state for different reasons.
    ///
    /// **A prune's withdrawals are a SIDE EFFECT of an act about
    /// something else.** The user mated two parts, or undid a step;
    /// losing a hand placement was no part of what they asked for, so
    /// the loss is news and its cause is the whole content of the
    /// sentence. **A replacement is the act itself.** `Open` and
    /// `NewDocument` change what the session is about; display state
    /// is state of a session over ONE document (G3 — it never enters
    /// the document; the frames an open restores from the document's
    /// saved layout are put back AFTER this, by
    /// [`DisplayState::restore`], over the incoming document), so a
    /// user who replaces the document has
    /// asked for exactly this. A per-body notice would report the
    /// act back to the person who performed it.
    ///
    /// **And a truthful [`Withdrawn`] cannot be built here at all**,
    /// which is what makes this a typing fact rather than a taste in
    /// wording. A `Withdrawn` carries an [`AdmissionFault`] about a
    /// document, and the only document left to ask is the replacement
    /// — where these ids mean something else. A [`RecipeNodeId`] is
    /// minted from a counter the `Doc` owns, so the outgoing
    /// document's id 3 and the incoming document's id 3 are unrelated
    /// nodes. Asking [`frame_check`] about them would answer `Ok(())`
    /// wherever the incoming document happens to show a space at that
    /// id — a report that says nothing was withdrawn
    /// while everything was — and [`AdmissionFault::NoSuchNode`]
    /// otherwise, which is a true sentence about the incoming document
    /// and a false explanation of where the placement went.
    ///
    /// **The in-flight gesture is answered the other way, and not
    /// here.** A drag dissolved under the pointer is the half-acted
    /// state a REFUSAL at the door exists to prevent, which is what
    /// the value gesture already got; the argument above is why a
    /// report could not have been the answer for it either. So the two
    /// doors that reach this one refuse while a free move is in flight
    /// ([`crate::session::SessionOp::permitted_during_free_move`]),
    /// so a session reaches this with `free_move` already `None`. It
    /// is still cleared below, unconditionally: this is a `pub` door
    /// on a `pub` value and its promise is to forget EVERYTHING, which
    /// a caller holding a [`DisplayState`] of its own is entitled to
    /// without a session in front of it.
    pub fn clear(&mut self) {
        let Self {
            toggled,
            hidden_spaces,
            before,
            moves,
            free_move,
            revision,
        } = self;
        if !toggled.is_empty()
            || !hidden_spaces.is_empty()
            || !before.is_empty()
            || !moves.is_empty()
            || free_move.held().is_some()
        {
            *revision += 1;
        }
        toggled.clear();
        hidden_spaces.clear();
        before.clear();
        moves.clear();
        free_move.discard();
    }
}
