//! **Where a live editor's draft stands with the document** — the one
//! state machine the profile editor (`crate::drafts::ProfileEdit`) and
//! the placement editor ([`crate::placement::PlacementEditor`]) hold their draft
//! in (`crates/viewer/README.md`, *A create gesture commits the node*).
//! Each change is offered to the document's door; taken, it lands as one
//! op, and the changes made while it lands wait on it; refused, the
//! draft is held with its reason until a later change makes it pass.
//!
//! The editors differ in what a change is (`C`), why a draft is held
//! (`P`), and what a landed op wrote (`W`); the transitions are these.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use crate::session::SessionOp;

/// **One state**, so no two flags can disagree about it.
#[derive(Debug, Clone, PartialEq)]
pub enum Offer<P, C, W> {
    /// Nothing to offer: the draft is as loaded, or its last offer
    /// formed nothing (held back, or nothing moved).
    Quiet,
    /// Changed since it was last offered ([`Self::changed`]); the
    /// refusal of the offer before, if there was one, still said.
    Unsettled(Option<P>),
    /// Offered and refused: the draft is *pending*.
    Pending(P),
    /// Offered and taken: `op` formed and is still to land, and the
    /// changes made meanwhile wait on it ([`Self::defer`]).
    Landing {
        /// The op that lands the draft.
        op: Box<SessionOp>,
        /// The changes that wait on it.
        deferred: Vec<C>,
    },
    /// `op` landed, writing `written`: a reload over what it wrote makes
    /// the waiting changes, and over anything else drops them, said.
    Landed {
        /// What the op wrote.
        written: W,
        /// The changes that wait on it.
        deferred: Vec<C>,
    },
    /// Changes made over the document as it now is, still to be made
    /// ([`Self::take_deferred`]).
    Deferred(Vec<C>),
}

impl<P, C, W> Offer<P, C, W> {
    /// **A change was made to the draft**: it waits to be offered,
    /// still saying the refusal it was made over.
    pub fn changed(&mut self) {
        let was = core::mem::replace(self, Self::Quiet);
        *self = Self::Unsettled(match was {
            Self::Pending(refused) | Self::Unsettled(Some(refused)) => Some(refused),
            _ => None,
        });
    }

    /// **`change` waits on the op landing**, to be made over what it
    /// writes. Answers `change` back when no op is landing: it is the
    /// caller's to make now.
    #[must_use = "a change no op waits for is the caller's to make"]
    pub fn defer(&mut self, change: C) -> Option<C> {
        match self {
            Self::Landing { deferred, .. } => {
                deferred.push(change);
                None
            }
            _ => Some(change),
        }
    }

    /// The changes that waited on an op which has landed, to be made
    /// now; taken.
    pub fn take_deferred(&mut self) -> Vec<C> {
        match core::mem::replace(self, Self::Quiet) {
            Self::Deferred(deferred) => deferred,
            other => {
                *self = other;
                Vec::new()
            }
        }
    }

    /// **Why the draft is held**: the refusal of its last offer, while
    /// a change made over it is still to be offered or it was refused.
    pub fn refused(&self) -> Option<&P> {
        match self {
            Self::Pending(refused) | Self::Unsettled(Some(refused)) => Some(refused),
            _ => None,
        }
    }

    /// The op the draft waits on to land, if one formed and has not
    /// been answered.
    pub fn landing(&self) -> Option<&SessionOp> {
        match self {
            Self::Landing { op, .. } => Some(op),
            _ => None,
        }
    }

    /// **Whether letting the draft go loses anything** the document
    /// does not hold, `differs` saying whether the draft itself differs
    /// from what it was loaded from: an op still landing, changes
    /// waiting, or a changed draft.
    pub fn holds_changes(&self, differs: bool) -> bool {
        match self {
            Self::Landing { .. } => true,
            Self::Landed { deferred, .. } => !deferred.is_empty(),
            Self::Deferred(deferred) => !deferred.is_empty() || differs,
            Self::Quiet | Self::Unsettled(_) | Self::Pending(_) => differs,
        }
    }

    /// Whether a change was made since the last offer.
    pub fn unsettled(&self) -> bool {
        matches!(self, Self::Unsettled(_))
    }
}

/// **A draft a live editor let go of**, and why — said on the status
/// line, so no path drops one silently: each editor's one leaving rule
/// records it (`Drafts::let_go`, [`crate::tools::Tools`]'s own).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dropped {
    /// What it held.
    pub lost: Lost,
    /// Why it went.
    pub why: DropWhy,
}

/// **What leaving an editor loses**, whichever editor and whichever way
/// it is left: said before, on the hover of each control that leaves it
/// ([`Lost::goes`]), and after, on the line ([`Dropped`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lost {
    /// Changes the document does not hold, pending in a live editor.
    Changes {
        /// The node they are of, as the document the draft was made over
        /// spoke it.
        said: String,
        /// Which editor holds them.
        editor: Editor,
    },
    /// Picks a tool holds that nothing was made of.
    Picks {
        /// The tool, by its name.
        tool: String,
        /// Each pick, or each set picked on one body.
        picks: Vec<LostPick>,
    },
}

/// One pick a tool lets go of, or one set of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LostPick {
    /// How many were picked.
    pub count: usize,
    /// Its role and what it is, or how many on what.
    pub said: String,
}

/// How many picks the words name; more are counted.
const PICKS_NAMED: usize = 2;

impl Lost {
    /// **Before it goes**: the hover of a control that leaves the editor.
    pub fn goes(&self) -> String {
        format!("{self} will be discarded")
    }

    /// [`Self::goes`] of each of `lost`, a line each; `None` of none.
    pub fn all_go(lost: &[Self]) -> Option<String> {
        let said: Vec<String> = lost.iter().map(Self::goes).collect();
        (!said.is_empty()).then(|| said.join("\n"))
    }

    /// Whether it is one thing, for the verb.
    fn is_one(&self) -> bool {
        match self {
            Self::Changes { .. } => false,
            Self::Picks { picks, .. } => picks.iter().map(|pick| pick.count).sum::<usize>() == 1,
        }
    }
}

impl std::fmt::Display for Lost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Changes { said, editor } => {
                write!(f, "{said}: the changes pending in the {editor}")
            }
            Self::Picks { tool, picks } if picks.len() > PICKS_NAMED => {
                let count: usize = picks.iter().map(|pick| pick.count).sum();
                write!(f, "{tool}: {count} picks")
            }
            Self::Picks { tool, picks } => {
                let said: Vec<&str> = picks.iter().map(|pick| pick.said.as_str()).collect();
                write!(f, "{tool}: {}", said.join(" and "))
            }
        }
    }
}

/// **Why a door that acts on the profile `said` itself waits** while its
/// editor holds changes: it would let go of them.
pub(crate) fn waits_for_the_outline(said: &str) -> String {
    format!(
        "{said} has changes pending in the {}: finish them, or discard them, first",
        Editor::Profile
    )
}

/// **A creation that left the selection where it was**, since moving it
/// would have dropped a draft: what was made is not what the pane shows,
/// so the line says it was made and what stays open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stayed {
    /// The node made, as the document speaks it.
    pub made: String,
    /// The node the draft edits.
    pub said: String,
    /// Which editor holds it.
    pub editor: Editor,
}

impl Stayed {
    /// **As the line carries it**. [`crate::frame::Retold::Never`]:
    /// nothing else says the press did something.
    pub fn notice(&self) -> crate::frame::Message {
        crate::frame::Message::new(
            crate::frame::Subject::Document,
            self.to_string(),
            crate::frame::Retold::Never,
        )
    }
}

impl std::fmt::Display for Stayed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} made; the changes pending in the {} stay open on {}",
            self.made, self.editor, self.said
        )
    }
}

/// **The live editor a draft is held in**: both drop a draft alike, and
/// the notice names which.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Editor {
    /// The profile editor.
    Profile,
    /// The placement editor (`crate::placement::PlacementEditor`).
    Placement,
}

impl std::fmt::Display for Editor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Profile => "profile editor",
            Self::Placement => "placement editor",
        })
    }
}

/// **Text typed in a field and not in the document**, gone with the
/// field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextGone {
    /// What the field was of, as the document that held it spoke it.
    pub said: String,
    /// What was typed.
    pub text: String,
    /// What took its field away.
    pub why: TextWent,
}

/// **What took a field and its text away.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextWent {
    /// The document holds what it was of, and holds it otherwise.
    Changed,
    /// The document holds what it was of no more.
    Deleted,
    /// The form or the editor asks for it no more: a pick, a row or a
    /// loop of its own went, and the document may be as it was.
    Unasked,
}

impl TextGone {
    /// **As the line carries it**, [`crate::frame::Retold::Never`] as
    /// [`Dropped::notice`] is.
    pub fn notice(&self) -> crate::frame::Message {
        crate::frame::Message::new(
            crate::frame::Subject::Document,
            self.to_string(),
            crate::frame::Retold::Never,
        )
    }
}

impl std::fmt::Display for TextGone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let why = match self.why {
            TextWent::Changed => "the document changed under it",
            TextWent::Deleted => "it is no longer in the document",
            TextWent::Unasked => "nothing asks for it now",
        };
        write!(
            f,
            "{}: “{}”, typed in a field, was discarded — {why}",
            self.said, self.text
        )
    }
}

/// **Text that was to be entered once its variable was declared, whose
/// field was not there to take it.**
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotEntered {
    /// What was typed.
    pub text: String,
}

impl NotEntered {
    /// **As the line carries it**, as [`TextGone::notice`] is.
    pub fn notice(&self) -> crate::frame::Message {
        crate::frame::Message::new(
            crate::frame::Subject::Document,
            self.to_string(),
            crate::frame::Retold::Never,
        )
    }
}

impl std::fmt::Display for NotEntered {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "“{}” was not entered: the field it was typed in is not shown now — open it and type it again",
            self.text
        )
    }
}

/// Why a pending draft was let go of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropWhy {
    /// Undo took it back before stepping the history.
    Undo,
    /// The editor was closed by its own button.
    Closed,
    /// A tool was opened in the editor's place.
    ToolOpened,
    /// The editor was opened on another placement.
    OtherPlacement,
    /// The editor was opened afresh on the placement it was on.
    Reopened,
    /// The selection left the profile.
    SelectionLeft,
    /// The profile's program or the placement's bundle moved under it
    /// — an undo or redo, an edit made elsewhere — or another document replaced this one.
    DocumentMoved,
    /// The node it was a draft of is no longer in the document.
    NodeGone,
    /// It was made over a change that did not land, or over a program
    /// that moved before it could be made.
    NotLanded,
}

impl Dropped {
    /// **As the line carries it**: the changes it held are gone from
    /// the editor, and the person is told which and why.
    /// [`crate::frame::Retold::Never`]: the draft is gone, and nothing
    /// will drop it again.
    pub fn notice(&self) -> crate::frame::Message {
        crate::frame::Message::new(
            crate::frame::Subject::Document,
            self.to_string(),
            crate::frame::Retold::Never,
        )
    }
}

impl std::fmt::Display for Dropped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let picks = matches!(self.lost, Lost::Picks { .. });
        let why = match self.why {
            DropWhy::Closed if picks => "the tool was closed",
            DropWhy::ToolOpened if picks => "another tool was opened",
            DropWhy::DocumentMoved if picks => "another document took this one's place",
            DropWhy::NodeGone if picks => "the node it was opened on is no longer in the document",
            DropWhy::Undo => "undo took them back first; undo again to step the history",
            DropWhy::Closed => "the editor was closed",
            DropWhy::ToolOpened => "a tool was opened",
            DropWhy::OtherPlacement => "the editor was opened on another placement",
            DropWhy::Reopened => "the editor was opened again",
            DropWhy::SelectionLeft => "the selection left the profile",
            DropWhy::DocumentMoved => "the document changed under them",
            DropWhy::NodeGone => "it is no longer in the document",
            DropWhy::NotLanded => "the change they were made over did not land",
        };
        let were = if self.lost.is_one() { "was" } else { "were" };
        write!(f, "{} {were} discarded — {why}", self.lost)
    }
}
