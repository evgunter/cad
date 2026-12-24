//! **Shell authoring**: the modal layer-3 tool that turns a body and an
//! ORDERED list of its face picks into exactly one committed
//! [`SessionOp::AddShell`].
//!
//! # The blend tool's shape, over faces
//!
//! A shell reads one body and one `Faces` selection of it, as a fillet
//! reads one body and one `Edges` selection (`crate::blend`). So the
//! tool holds one body and its faces under it: the first face pick
//! fixes the body, and a face picked on another body is refused as a
//! typed event ([`ShellEvent::OtherTarget`]) rather than ignored or
//! allowed to clear the faces already held. Picking a held face again
//! REMOVES it.
//!
//! Two things differ from the blend tool, and both are the node's:
//!
//! - **The faces are a LIST, not a set.** `Node::Shell` opens its faces
//!   in designation order (a chart's rim is its first designated face),
//!   so the pick order is that order, as the loft tool's pick order is
//!   its skin order. A face cannot be held twice: picked again it
//!   closes, and picked once more it opens LAST, since the pick order
//!   is the only order the tool knows.
//! - **No face is a shell too**: the sealed hollow. So the body can be
//!   held with no face, picked in the graph ([`ShellTool::pick_body`]),
//!   and un-picking the last face keeps it. What the commit waits for
//!   is the body alone ([`SeatError::Empty`] naming
//!   [`Seat::ShelledBody`]).
//!
//! # A graph pick is the node, not one of its bodies
//!
//! A graph box names a feature, not a `(node, body)` pair, so a graph
//! pick holds the node WHOLE ([`Shelled::Whole`]) rather than guessing
//! its first body: the commit reads it as the session reads any node
//! picked in the graph, and a node with several bodies (a split) is the
//! commit door's question, in its words. A face picked on that node
//! afterwards narrows the hold to the face's drawn body. A graph pick
//! while faces are held takes nothing and says why
//! ([`ShellEvent::FacesHeld`]): the faces are of the body they were
//! picked on.
//!
//! # The selection freezes (#217)
//!
//! As a fillet's edges do: the stored faces are a commitment that no
//! upstream edit extends, so the panel says so before the commit, in a
//! fold ([`FREEZE_NOTE`]). The survival step is the blend tool's, for the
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
    DimensionError, Doc, Evaluation, Formula, HeldNodes, ProfileProgram, RecipeNodeId, Said, Say,
    Speaker, SpokenNode,
};
use pncad::prelude::StableName;
use pncad::quantity::LengthUnit;

use crate::nodes::{DrawnBody, PickedName};
use crate::seats::{Seat, SeatError};
use crate::session::{FaceSelection, SessionOp};

/// **What the tool's panel says about the freeze** (#217), while the
/// faces are being chosen.
pub const FREEZE_NOTE: &str = "the picked faces freeze at commit: an upstream edit that adds a face does not open it, \
     and one that removes a picked face refuses on the node rather than closing it \
     (only a deliberate rebind rewrites a stored selection)";

/// **The wall a shell is inserted at**: a tenth of the shortest edge of
/// the body it hollows (`shortest`, metres), at one figure of `unit`
/// rounded down; a millimetre where no edge is to hand. Thinner than a
/// blend's size ([`crate::blend::default_size`]), since a wall is taken
/// off every face, and a bore can leave a web much thinner than any
/// edge is long. An edge says nothing of such a web, nor of a thin
/// wedge or a tight curve: a wall the body cannot take is the node's
/// refusal, on its badge, and the row is where it is changed.
///
/// # Errors
///
/// A wall whose figure is not finite in `unit`.
pub fn default_thickness(
    unit: LengthUnit,
    shortest: Option<f64>,
) -> Result<Formula, DimensionError> {
    const WALL_SHARE: f64 = 0.1;
    crate::blend::share_of_edge(WALL_SHARE, unit, shortest)
}

/// **The body the tool holds**: a node picked whole in the graph, or the
/// drawn body a face was picked on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shelled {
    /// A node picked in the graph: no face is held, and no body of it is
    /// named (module docs).
    Whole(RecipeNodeId),
    /// The drawn body the held faces are on.
    Drawn(DrawnBody),
}

impl Shelled {
    /// The node the commit shells.
    pub fn node(self) -> RecipeNodeId {
        match self {
            Self::Whole(node) => node,
            Self::Drawn(body) => body.node(),
        }
    }

    /// Which of the node's bodies: a node picked whole names none, and is
    /// read at its first.
    pub fn body(self) -> u32 {
        match self {
            Self::Whole(_) => 0,
            Self::Drawn(body) => body.body(),
        }
    }
}

impl Say for Shelled {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Whole(node) => say!(f, by.node(*node)),
            Self::Drawn(body) => say!(f, Said(body, by)),
        }
    }
}

/// A typed tool event the chrome renders: a refused pick, or a drop the
/// survival step made.
#[derive(Debug, PartialEq, Eq)]
pub enum ShellEvent {
    /// A face pick landed on a body other than the held one. The pick
    /// is refused and the held faces are untouched.
    OtherTarget {
        /// The body the tool holds.
        held: Shelled,
        /// The refused pick.
        picked: FaceSelection,
    },
    /// A graph pick arrived while faces are held: it would hold a body
    /// with no face, and the faces are of the body they were picked on,
    /// so it is refused and the held faces are untouched.
    FacesHeld {
        /// The body the held faces are on.
        held: Shelled,
        /// The node picked in the graph.
        picked: RecipeNodeId,
    },
    /// The held body's node is no longer in the document: the body and
    /// every held face are dropped at once.
    TargetLost {
        /// The body that was held.
        target: Shelled,
        /// Its node by the last label the document gave it.
        node: SpokenNode,
        /// How many faces went with it.
        faces: usize,
    },
    /// The body survived an upstream edit but some held faces did not:
    /// those are dropped, the rest kept in their order.
    FacesLost {
        /// The body the faces are on.
        target: Shelled,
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
            Self::FacesHeld { held, picked } => say!(
                f,
                "the picked faces are on ",
                Said(held, by),
                ", so ",
                by.node(*picked),
                " was not taken: a box picked in the graph holds a body with no face open; clear the \
                 picks to start on it"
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
                        " is no longer in the document; the tool dropped it and its {}",
                        faces_said(*faces)
                    )
                )
            }
            Self::FacesLost {
                target,
                names,
                kept,
            } => say!(
                f,
                format_args!("an edit removed {} from ", faces_said(names.len())),
                Said(target, by),
                format_args!("; the tool dropped them and still holds {kept}")
            ),
        }
    }
}

/// `count` picked faces in words: "1 picked face", "2 picked faces".
fn faces_said(count: usize) -> String {
    let noun = if count == 1 { "face" } else { "faces" };
    format!("{count} picked {noun}")
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for ShellEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

/// **The shell tool**: one body, the faces of it to open in designation
/// order, and one committed shell edit (module docs).
///
/// Every held face is on the held body: the faces are cleared whenever
/// the body is, a face pick on another body is refused, and a body held
/// [`Shelled::Whole`] holds no face.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShellTool {
    target: Option<HeldTarget>,
    faces: Vec<FaceSelection>,
}

/// The body the tool holds, and its node as the document last spoke it
/// ([`ShellTool::respeak`]).
#[derive(Debug, Clone, PartialEq, Eq)]
struct HeldTarget {
    at: Shelled,
    node: SpokenNode,
}

impl ShellTool {
    /// **A tool holding `target` with the faces `names` of it open**, in
    /// that order, as a stored shell reads them; the body whole where it
    /// opens none.
    pub(crate) fn holding(
        doc: &Doc<ProfileProgram>,
        target: DrawnBody,
        names: Vec<StableName>,
    ) -> Self {
        let mut tool = Self::default();
        let faces: Vec<FaceSelection> = names
            .into_iter()
            .map(|name| FaceSelection {
                name,
                node: target.node(),
                body: target.body(),
            })
            .collect();
        tool.fix(
            doc,
            if faces.is_empty() {
                Shelled::Whole(target.node())
            } else {
                Shelled::Drawn(target)
            },
        );
        tool.faces = faces;
        tool
    }

    /// The held faces as picks, in designation order: what the picture
    /// lights.
    pub fn picks(&self) -> &[FaceSelection] {
        &self.faces
    }

    /// The held body, once a pick has fixed it.
    pub fn target(&self) -> Option<Shelled> {
        self.target.as_ref().map(|held| held.at)
    }

    /// Its node, as the document last spoke it.
    pub(crate) fn spoken_target(&self) -> Option<&SpokenNode> {
        self.target.as_ref().map(|held| &held.node)
    }

    /// The held faces' names, in designation order: what the commit
    /// opens.
    pub fn faces(&self) -> Vec<StableName> {
        self.faces.iter().map(|face| face.name.clone()).collect()
    }

    /// How many picks `Clear picks` drops: the body, and each face.
    pub fn count(&self) -> usize {
        usize::from(self.target.is_some()) + self.faces.len()
    }

    /// **The panel's held-picks line**: the body, then the faces it
    /// opens in their order, each said by `by` as the chrome says a
    /// pick; with no face, that the shell is the sealed hollow.
    pub fn line(&self, by: Speaker<'_>) -> pncad::document::Sentence {
        use pncad::document::{Sentence, sentence};
        let Some(target) = self.target() else {
            return Sentence::from(crate::seats::open_pick(Seat::ShelledBody.name()));
        };
        let body = Said(&target, by).sentence();
        if self.faces.is_empty() {
            return sentence!("a sealed hollow of ", body, ": no face picked to open");
        }
        let faces = Sentence::joined(
            self.faces.iter().enumerate().map(|(i, face)| {
                sentence!(
                    format_args!("{}. ", i + 1),
                    Said(&PickedName::face(face), by).sentence()
                )
            }),
            "; ",
        );
        sentence!(
            format_args!("{} to open on ", faces_said(self.faces.len())),
            body,
            ", in this order: ",
            faces
        )
    }

    /// **Feed one face pick**: open it after the held ones, or REMOVE it
    /// when it is already held. The first pick fixes the body (a node
    /// held whole narrows to the face's body); a pick on another body is
    /// refused ([`ShellEvent::OtherTarget`]) and changes nothing.
    pub fn pick(&mut self, doc: &Doc<ProfileProgram>, face: &FaceSelection) -> Option<ShellEvent> {
        let picked = DrawnBody::new(face.node, face.body);
        match self.target() {
            Some(held @ Shelled::Drawn(body)) if body != picked => {
                return Some(ShellEvent::OtherTarget {
                    held,
                    picked: face.clone(),
                });
            }
            Some(held @ Shelled::Whole(node)) if node != picked.node() => {
                return Some(ShellEvent::OtherTarget {
                    held,
                    picked: face.clone(),
                });
            }
            Some(Shelled::Drawn(_)) => {}
            Some(Shelled::Whole(_)) | None => self.fix(doc, Shelled::Drawn(picked)),
        }
        match self.faces.iter().position(|held| held.name == face.name) {
            Some(at) => {
                self.faces.remove(at);
            }
            None => self.faces.push(face.clone()),
        }
        None
    }

    /// **Feed one graph pick**: the node to shell WHOLE, with no face
    /// open yet, for the sealed hollow (module docs). With faces held it
    /// takes nothing and says why ([`ShellEvent::FacesHeld`]).
    pub fn pick_body(
        &mut self,
        doc: &Doc<ProfileProgram>,
        node: RecipeNodeId,
    ) -> Option<ShellEvent> {
        match self.target() {
            Some(held) if !self.faces.is_empty() => {
                Some(ShellEvent::FacesHeld { held, picked: node })
            }
            _ => {
                self.fix(doc, Shelled::Whole(node));
                None
            }
        }
    }

    /// Fix the target, with its node as `doc` says it.
    fn fix(&mut self, doc: &Doc<ProfileProgram>, target: Shelled) {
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
        if self.faces.is_empty() {
            return Vec::new();
        }
        let Some((_, eval)) = landed else {
            return Vec::new();
        };
        // standing-read: admitted — asks only `is_err()` and draws nothing, the blend tool's
        // survival step over faces; the node's row carries it
        if eval.built(target.node()).is_err() {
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
