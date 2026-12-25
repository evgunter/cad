//! **A node's failure as one value** (GUI-DESIGN G6): what happened,
//! where, how far, and what to change, each written once, so every
//! surface that shows the failure draws this value and no words of its
//! own.
//!
//! - **What**: the decision's headline and account, written in the
//!   kernel ([`geom_core::Story`]), kept here as told text.
//! - **Where**: the site the refusal carries ([`NodeErrorKind::site`]),
//!   which the viewer lights and the site lines say; the headline says
//!   "this face" and spells no address of its own. A profile refusal
//!   cites no entity yet: its junction is said by the lever that edits
//!   it ([`FailureLever::DeclareCusp`]'s step).
//! - **How far**: the told quantities, said in [`Failure::notation`]
//!   (geom-core README, "A number told to a person").
//! - **What to change**: the decision's levers resolved to what they
//!   edit in this document ([`FailureLever`]).

use geom_core::Notation;
use quantity::{UnitDef, UnitQuantity};

use super::{NodeError, NodeErrorKind, member_at};
use crate::node::{RecipeNodeId, SlotId};
use crate::spoken::{Said, Speaker, ToldText};
use crate::{Doc, Sentence, program::ProfilePayload};

/// **What a person changes to answer a failure**, resolved to this
/// document: a lever as data, which each door offers its own way.
#[derive(Debug, Clone, PartialEq)]
pub enum FailureLever {
    /// A slot's value: the field it is typed in, with a value the
    /// decision's door built stated beside it where it built one. A
    /// lead, never a value typed for the person.
    Slot {
        /// The node.
        node: RecipeNodeId,
        /// Its slot.
        slot: SlotId,
        /// What the node calls it, as its field is labelled.
        label: String,
        /// A value that builds, where the door built one: that value,
        /// and nothing of the values under it.
        builds: Option<geom_core::Told>,
    },
    /// A cusp declared at a profile loop's junction: an act the failure
    /// determines whole.
    DeclareCusp {
        /// The profile node.
        profile: RecipeNodeId,
        /// The loop, in program order.
        loop_: u32,
        /// The step the reversing junction opens, in the loop's program.
        step: usize,
    },
    /// An act no door of this document's own takes, in words.
    Words(&'static str),
}

impl FailureLever {
    /// **The act in words**: the control's label, or the plain words a
    /// door with no control says.
    #[must_use]
    pub fn words(&self) -> String {
        match self {
            Self::Slot { label, .. } => label.clone(),
            Self::DeclareCusp { .. } => DECLARE_A_CUSP.to_owned(),
            Self::Words(words) => (*words).to_owned(),
        }
    }
}

/// The words of the act that declares a cusp a failure names
/// ([`FailureLever::DeclareCusp`]): its control's label, and what a
/// door with no control says.
pub const DECLARE_A_CUSP: &str = "declare a cusp here";

/// **A node's failure, whole** ([`NodeError::failure`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Failure {
    /// The node that failed.
    pub node: RecipeNodeId,
    /// The failure as one line: the node, and its headline.
    pub line: Sentence,
    /// The failure's title, where its headline is drawn under it: the
    /// node, failed.
    pub title: Sentence,
    /// The decision's headline where its story is written, else the
    /// whole refusal.
    pub headline: Sentence,
    /// The mechanism, where the decision writes it apart.
    pub account: Option<Sentence>,
    /// What to change, the headline's lever first.
    pub levers: Vec<FailureLever>,
    /// The units the unit rule chose from what was written, per
    /// dimension ([`failure_notation`]); the reader's working notation
    /// stands where it chose none ([`Failure::notation`]).
    pub written: WrittenUnits,
}

/// **The units a failure's author wrote**, by dimension: the first of
/// the lever slot's written unit and the unit the failing node's own
/// written values share, `None` where neither names one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WrittenUnits {
    /// The length unit.
    pub length: Option<UnitDef>,
    /// The angle unit.
    pub angle: Option<UnitDef>,
}

impl WrittenUnits {
    /// **The notation they make for a reader working in `working`**:
    /// each written unit, `working`'s where none was written.
    #[must_use]
    pub fn over(self, working: Notation) -> Notation {
        [self.length, self.angle]
            .into_iter()
            .flatten()
            .fold(working, Notation::with)
    }
}

impl Failure {
    /// **A failure known only by its line**, for a suite that draws one
    /// by hand: the line is its headline too, with no account, no levers
    /// and nothing written.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn said(node: RecipeNodeId, line: Sentence) -> Self {
        Self {
            node,
            headline: line.clone(),
            title: crate::sentence!(Speaker::TAG.node(node), " failed"),
            line,
            account: None,
            levers: Vec::new(),
            written: WrittenUnits::default(),
        }
    }

    /// The line, told for a reader working in `working`.
    #[must_use]
    pub fn line(&self, working: Notation) -> Sentence {
        self.line.told_in(self.notation(working))
    }

    /// **The notation it is told in**, for a reader working in
    /// `working` ([`WrittenUnits::over`]).
    #[must_use]
    pub fn notation(&self, working: Notation) -> Notation {
        self.written.over(working)
    }

    /// The headline, told for a reader working in `working`.
    #[must_use]
    pub fn headline(&self, working: Notation) -> Sentence {
        self.headline.told_in(self.notation(working))
    }

    /// The account, told for a reader working in `working`.
    #[must_use]
    pub fn account(&self, working: Notation) -> Option<Sentence> {
        let notation = self.notation(working);
        self.account.as_ref().map(|a| a.told_in(notation))
    }
}

impl NodeError {
    /// **This failure as one value** ([`Failure`]), its nodes said by
    /// `by` and the units its author wrote read off `doc`
    /// ([`failure_notation`]).
    #[must_use]
    pub fn failure<P: ProfilePayload>(&self, doc: &Doc<P>, by: Speaker<'_>) -> Failure {
        let (headline, account, levers) = told(self.node, &self.kind, by);
        let lever_slot = levers.iter().find_map(|lever| match lever {
            FailureLever::Slot { node, slot, .. } => Some((*node, *slot)),
            FailureLever::DeclareCusp { .. } | FailureLever::Words(_) => None,
        });
        Failure {
            node: self.node,
            line: crate::sentence!(by.node(self.node), " failed: ", &headline),
            title: crate::sentence!(by.node(self.node), " failed"),
            headline,
            account,
            levers,
            written: failure_notation(doc, self.node, lever_slot),
        }
    }
}

/// **What `kind` says of `node`**: its headline, its account where the
/// decision writes one apart, and its levers in this document.
fn told(
    node: RecipeNodeId,
    kind: &NodeErrorKind,
    by: Speaker<'_>,
) -> (Sentence, Option<Sentence>, Vec<FailureLever>) {
    match kind {
        NodeErrorKind::Blend { verb, error, .. } => match error.story() {
            Some(story) => (
                crate::sentence!(ToldText::new(story.headline)),
                Some(crate::sentence!(ToldText::new(story.account))),
                story
                    .levers
                    .into_iter()
                    .map(|lever| blend_lever(node, by, *verb, lever))
                    .collect(),
            ),
            // Its site is drawn on lines of its own beside the value,
            // so the headline spells none.
            None => (
                crate::sentence!(
                    format_args!("the {verb} op refused: "),
                    // reads-at: build — a node's refusal is read at the build that ran it
                    ToldText::new(error.told_at(geom_brep::recourse::Reading::Build))
                ),
                None,
                Vec::new(),
            ),
        },
        // A blend refused at one member is answered as the blend is: its
        // size is the node's own slot, whatever the member.
        NodeErrorKind::MemberRefused { at, source }
            if matches!(**source, NodeErrorKind::Blend { .. }) =>
        {
            let (headline, account, levers) = told(node, source, by);
            let member = member_at(at, by);
            (
                crate::sentence!("the member at ", &member, " refused: ", &headline),
                account,
                levers,
            )
        }
        NodeErrorKind::ProfileReplay {
            loop_,
            member,
            error,
        } => match error.story() {
            Some(story) => (
                crate::sentence!(ToldText::new(story.headline)),
                Some(crate::sentence!(ToldText::new(story.account))),
                story
                    .levers
                    .into_iter()
                    .map(|lever| match lever {
                        // A block's member is not a junction of the
                        // written loop: its cusp is written once for
                        // every member, so the one-click act is not
                        // this one, and it is said in words.
                        profile::PathLever::DeclareCusp if !member.is_empty() => {
                            FailureLever::Words(
                                "declare the cusp in the block's loop, which writes it for \
                                 every member",
                            )
                        }
                        profile::PathLever::DeclareCusp => FailureLever::DeclareCusp {
                            profile: node,
                            loop_: *loop_,
                            step: error.step(),
                        },
                        profile::PathLever::Geometry => {
                            FailureLever::Words(geom_core::move_lever!(
                                "so the path turns at the junction rather than reversing"
                            ))
                        }
                    })
                    .collect(),
            ),
            None => whole(kind, by, node),
        },
        kind => whole(kind, by, node),
    }
}

/// A failure whose decision writes no story apart: its whole sentence,
/// and no levers as data.
fn whole(
    kind: &NodeErrorKind,
    by: Speaker<'_>,
    node: RecipeNodeId,
) -> (Sentence, Option<Sentence>, Vec<FailureLever>) {
    (
        crate::sentence!(Said(kind, by.about(node))),
        None,
        Vec::new(),
    )
}

/// A blend decision's lever in this document: the size is the node's
/// own slot.
fn blend_lever(
    node: RecipeNodeId,
    by: Speaker<'_>,
    verb: sweep::blend::BlendKind,
    lever: sweep::blend::BlendLever,
) -> FailureLever {
    use sweep::blend::{BlendKind, BlendLever};
    match lever {
        BlendLever::Size { builds } => {
            let slot = match verb {
                BlendKind::Fillet => SlotId::Radius,
                BlendKind::Chamfer => SlotId::ChamferDistance,
            };
            FailureLever::Slot {
                node,
                slot,
                label: by.slot(node, slot),
                builds,
            }
        }
        lever => FailureLever::Words(lever.words()),
    }
}

/// **The units a failure is told in** (geom-core README, "A number
/// told to a person"): per dimension, the written unit of the slot its
/// lever edits, else the unit the failing node's own written values of
/// that dimension share; the reader's working notation stands for the
/// rest ([`Failure::notation`]). A slot that reads a variable is written
/// in the unit that variable's value is; one that is an expression is
/// written in none ([`Doc::slot_value`]).
#[must_use]
pub fn failure_notation<P: ProfilePayload>(
    doc: &Doc<P>,
    node: RecipeNodeId,
    lever: Option<(RecipeNodeId, SlotId)>,
) -> WrittenUnits {
    let written = |(node, slot): (RecipeNodeId, SlotId)| -> Option<UnitDef> {
        Some(doc.slot_value(node, slot)?.1)
    };
    debug_assert!(
        doc.node(node).is_some(),
        "a failure's units were asked of a document that does not hold its node {node:?}"
    );
    let own: Vec<UnitDef> = doc
        .slots(node)
        .into_iter()
        .filter_map(|slot| written((node, slot)))
        .collect();
    let chosen = |quantity: UnitQuantity| {
        let from_lever = lever
            .and_then(written)
            .filter(|unit| unit.quantity() == quantity);
        let mut of_node = own.iter().filter(|unit| unit.quantity() == quantity);
        let shared = of_node
            .next()
            .copied()
            .filter(|first| of_node.all(|unit| unit == first));
        from_lever.or(shared)
    };
    WrittenUnits {
        length: chosen(UnitQuantity::Length),
        angle: chosen(UnitQuantity::Angle),
    }
}
