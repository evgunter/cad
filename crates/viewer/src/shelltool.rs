//! **Shell authoring**: the modal layer-3 tool that turns a body and an
//! ORDERED list of its face picks into exactly one committed
//! [`SessionOp::AddShell`].
//!
//! # The blend tool's shape, over faces
//!
//! A shell reads one body and one `Faces` selection of it, as a fillet
//! reads one body and one `Edges` selection (`crate::blend`). So the
//! tool holds one [`DrawnBody`] and its faces under it: the first face
//! pick fixes the body, and a face picked on another body is refused
//! as a typed event ([`ShellEvent::OtherTarget`]) rather than ignored
//! or allowed to clear the faces already held. Picking a held face
//! again REMOVES it.
//!
//! Two things differ from the blend tool, and both are the node's:
//!
//! - **The faces are a LIST, not a set.** `Node::Shell` opens its faces
//!   in designation order (a chart's rim is its first designated face),
//!   so the pick order is that order, as the loft tool's pick order is
//!   its skin order. A face cannot be held twice.
//! - **No face is a shell too**: the sealed hollow. So the body can be
//!   held with no face, picked in the tree ([`ShellTool::pick_body`]),
//!   and un-picking the last face keeps it. What the commit waits for
//!   is the body alone ([`SeatError::Empty`] naming
//!   [`Seat::ShelledBody`]).
//!
//! # The selection freezes (#217)
//!
//! As a fillet's edges do: the stored faces are a commitment that no
//! upstream edit extends, so the panel says so before the commit
//! ([`FREEZE_NOTE`]). The survival step is the blend tool's, for the
//! same reason (`crate::blend`, "What the survival step does"): a held
//! face whose name the target no longer has is dropped loudly
//! ([`ShellEvent::FacesLost`]), and a target that left the document
//! takes every face with it ([`ShellEvent::TargetLost`]).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::say;
use std::collections::BTreeSet;

use pncad::document::{
    Doc, Evaluation, Formula, HeldNodes, ProfileProgram, RecipeNodeId, Said, Say, Speaker,
    SpokenNode,
};
use pncad::prelude::StableName;

use crate::seats::{Seat, SeatError};
use crate::session::{FaceSelection, SessionOp};
use crate::tree::{DrawnBody, PickedName};

/// **What the tool's panel says about the freeze** (#217), while the
/// faces are being chosen.
pub const FREEZE_NOTE: &str = "the picked faces freeze at commit: an upstream edit that adds a face does not open it, \
     and one that removes a picked face refuses on the node rather than closing it \
     (only a deliberate rebind rewrites a stored selection)";

/// A typed tool event the chrome renders: a refused pick, or a drop the
/// survival step made.
#[derive(Debug, PartialEq, Eq)]
pub enum ShellEvent {
    /// A face pick landed on a body other than the held one. The pick
    /// is refused and the held faces are untouched.
    OtherTarget {
        /// The body the tool holds.
        held: DrawnBody,
        /// The refused pick.
        picked: FaceSelection,
    },
    /// The held body's node is no longer in the document: the body and
    /// every held face are dropped at once.
    TargetLost {
        /// The body that was held.
        target: DrawnBody,
        /// Its node by the last label the document gave it.
        node: SpokenNode,
        /// How many faces went with it.
        faces: usize,
    },
    /// The body survived an upstream edit but some held faces did not:
    /// those are dropped, the rest kept in their order.
    FacesLost {
        /// The body the faces are on.
        target: DrawnBody,
        /// The names that stopped being faces of it, in held order.
        names: Vec<StableName>,
        /// How many faces are still held.
        kept: usize,
    },
}

impl Say for ShellEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::OtherTarget { held, picked } => say!(
                f,
                "the shelled body is ",
                Said(held, by),
                ", so ",
                Said(&PickedName::face(picked), by),
                " was not taken; cancel to start on another body"
            ),
            Self::TargetLost {
                target,
                node,
                faces,
            } => {
                // The node is gone, so it is said as the tool kept it.
                let kept = HeldNodes::of_nodes(by.document(), [node.clone()]);
                say!(
                    f,
                    Said(target, Speaker::held(&kept)),
                    format_args!(
                        " is no longer in the document; the tool dropped it and its {faces} \
                         picked faces"
                    )
                )
            }
            Self::FacesLost {
                target,
                names,
                kept,
            } => say!(
                f,
                format_args!("an edit removed {} of the picked faces from ", names.len()),
                Said(target, by),
                format_args!("; the tool dropped them and still holds {kept}")
            ),
        }
    }
}

/// The sentence where no document is at hand: each node by its tag.
impl core::fmt::Display for ShellEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        pncad::document::display_said(self, Speaker::TAG, f)
    }
}

/// **The shell tool**: one body, the faces of it to open in designation
/// order, and one committed shell edit (module docs).
///
/// Every held face is on the held body: the faces are cleared whenever
/// the body is, and a face pick on another body is refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellTool {
    target: Option<HeldTarget>,
    faces: Vec<FaceSelection>,
}

/// The body the tool holds, and its node as the document last spoke it
/// ([`ShellTool::respeak`]).
#[derive(Debug, Clone, PartialEq, Eq)]
struct HeldTarget {
    at: DrawnBody,
    node: SpokenNode,
}

impl ShellTool {
    /// A tool holding nothing.
    pub const fn new() -> Self {
        Self {
            target: None,
            faces: Vec::new(),
        }
    }

    /// The held body, once a pick has fixed it.
    pub fn target(&self) -> Option<DrawnBody> {
        self.target.as_ref().map(|held| held.at)
    }

    /// The held faces' names, in designation order: what the commit
    /// opens.
    pub fn faces(&self) -> Vec<StableName> {
        self.faces.iter().map(|face| face.name.clone()).collect()
    }

    /// **Feed one face pick**: open it after the held ones, or REMOVE it
    /// when it is already held. The first pick fixes the body; a pick on
    /// another body is refused ([`ShellEvent::OtherTarget`]) and changes
    /// nothing.
    pub fn pick(&mut self, doc: &Doc<ProfileProgram>, face: &FaceSelection) -> Option<ShellEvent> {
        let picked = DrawnBody::new(face.node, face.body);
        match self.target() {
            Some(held) if held != picked => {
                return Some(ShellEvent::OtherTarget {
                    held,
                    picked: face.clone(),
                });
            }
            Some(_) => {}
            None => self.fix(doc, picked),
        }
        match self.faces.iter().position(|held| held.name == face.name) {
            Some(at) => {
                self.faces.remove(at);
            }
            None => self.faces.push(face.clone()),
        }
        None
    }

    /// **Feed one tree pick**: the body to shell, with no face open yet,
    /// for the sealed hollow. A tree pick names a feature and not one of
    /// its bodies, so it is read as the node's first body. It replaces a
    /// held body only while no face is held: the faces are of the body
    /// they were picked on.
    pub fn pick_body(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) {
        if self.faces.is_empty() {
            self.fix(doc, DrawnBody::new(node, 0));
        }
    }

    /// Fix the target, with its node as `doc` says it.
    fn fix(&mut self, doc: &Doc<ProfileProgram>, target: DrawnBody) {
        self.target = Some(HeldTarget {
            at: target,
            node: doc.spoken(target.node()),
        });
    }

    /// The held body's node, spoken again from `doc`
    /// (`SpokenNode::respoken`), so a lost body is named by the last
    /// label it had.
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        if let Some(held) = &mut self.target {
            held.node = held.node.respoken(doc);
        }
    }

    /// **The faces the tool holds** ([`crate::session::Holds`]), each
    /// following a takeover by name.
    pub(crate) fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        self.faces
            .iter_mut()
            .map(|face| crate::session::select::Held::One(face))
            .collect()
    }

    /// Drop the body and every face: the panel's `Clear picks`.
    /// Destructured, so a field added to the tool is E0027 here.
    pub fn clear(&mut self) {
        let Self { target, faces } = self;
        *target = None;
        faces.clear();
    }

    /// **The survival step**, once per frame, the blend tool's two
    /// questions ([`crate::blend::BlendTool::reconcile`]): the body's
    /// node left the document (from the document), or some held faces
    /// are no longer faces of it (from the LANDED evaluation, and not
    /// asked while nothing is landed or the body has no value there).
    pub fn reconcile(
        &mut self,
        doc: &Doc<ProfileProgram>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    ) -> Vec<ShellEvent> {
        let Some(HeldTarget { at: target, node }) = self.target.clone() else {
            return Vec::new();
        };
        if doc.node(target.node()).is_none() {
            let faces = self.faces.len();
            self.clear();
            return vec![ShellEvent::TargetLost {
                target,
                node,
                faces,
            }];
        }
        let Some((_, eval)) = landed else {
            return Vec::new();
        };
        if eval.usable(target.node()).is_err() {
            return Vec::new();
        }
        let live: BTreeSet<StableName> = pncad::select::all_faces(eval, target.node())
            .into_iter()
            .collect();
        let (kept, gone): (Vec<_>, Vec<_>) = core::mem::take(&mut self.faces)
            .into_iter()
            .partition(|face| live.contains(&face.name));
        self.faces = kept;
        if gone.is_empty() {
            return Vec::new();
        }
        vec![ShellEvent::FacesLost {
            target,
            names: gone.into_iter().map(|face| face.name).collect(),
            kept: self.faces.len(),
        }]
    }

    /// **The one committed edit**: the shell of the held body at
    /// `thickness`, opening the held faces in their order.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] naming [`Seat::ShelledBody`] while no body
    /// is held. The body's kind refuses at the session door; a face it
    /// no longer has, or a wall it cannot take, at evaluation.
    pub fn op(&self, thickness: Formula) -> Result<SessionOp, SeatError> {
        let target = self.target().ok_or(SeatError::Empty {
            seat: Seat::ShelledBody,
        })?;
        Ok(SessionOp::AddShell {
            target: target.node(),
            thickness,
            open: self.faces(),
        })
    }
}
