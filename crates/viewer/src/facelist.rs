//! **A list of faces on one body**: what the shell tool opens
//! (`crate::shelltool`) and what the draft tool leans
//! (`crate::drafttool`), held one way and said by the seat of the body
//! ([`Seat::ShelledBody`], [`Seat::DraftedBody`], [`Seat::MouldedBody`]).
//!
//! The first face pick fixes the body, and a face picked on another body
//! is refused as a typed event ([`FaceListEvent::OtherTarget`]) rather
//! than ignored or allowed to clear the faces already held. Picking a
//! held face again REMOVES it. The faces keep the order they were picked
//! in, so one picked once more goes last.
//!
//! # A graph pick is the node, not one of its bodies
//!
//! A graph box names a feature, not a `(node, body)` pair, so a graph
//! pick holds the node WHOLE ([`FacesOn::Whole`]) rather than guessing
//! its first body: the commit reads it as the session reads any node
//! picked in the graph, and a node with several bodies (a split) is the
//! commit door's question, in its words. A face picked on that node
//! afterwards narrows the hold to the face's drawn body. A graph pick
//! while faces are held takes nothing and says why
//! ([`FaceListEvent::FacesHeld`]): the faces are of the body they were
//! picked on.
//!
//! # Survival
//!
//! The survival step is the blend tool's, for the same reason
//! (`crate::blend`, "What the survival step does"): a held face whose
//! name the target no longer has is dropped loudly
//! ([`FaceListEvent::FacesLost`]), and a target that left the document
//! takes every face with it ([`FaceListEvent::TargetLost`]).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::say;
use std::collections::BTreeSet;

use pncad::document::{
    Doc, Evaluation, HeldNodes, ProfileProgram, RecipeNodeId, Said, Say, Speaker, SpokenNode,
};
use pncad::prelude::StableName;

use crate::nodes::{DrawnBody, PickedName};
use crate::seats::{FaceRole, Seat, SeatError};
use crate::session::FaceSelection;

/// **The body the list is on**: a node picked whole in the graph, or the
/// drawn body a face was picked on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FacesOn {
    /// A node picked in the graph: no face is held, and no body of it is
    /// named (module docs).
    Whole(RecipeNodeId),
    /// The drawn body the held faces are on.
    Drawn(DrawnBody),
}

impl FacesOn {
    /// The node the commit reads.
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

impl Say for FacesOn {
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
pub enum FaceListEvent {
    /// A face pick landed on a body other than the held one. The pick
    /// is refused and the held faces are untouched.
    OtherTarget {
        /// What the held body is to the tool.
        seat: Seat,
        /// The body the tool holds.
        held: FacesOn,
        /// The refused pick.
        picked: FaceSelection,
    },
    /// A graph pick arrived while faces are held: it would hold a body
    /// with no face, and the faces are of the body they were picked on,
    /// so it is refused and the held faces are untouched.
    FacesHeld {
        /// The body the held faces are on.
        held: FacesOn,
        /// The node picked in the graph.
        picked: RecipeNodeId,
    },
    /// The held body's node is no longer in the document: the body and
    /// every held face are dropped at once.
    TargetLost {
        /// The body that was held.
        target: FacesOn,
        /// Its node by the last label the document gave it.
        node: SpokenNode,
        /// How many faces went with it.
        faces: usize,
    },
    /// The body survived an upstream edit but some held faces did not:
    /// those are dropped, the rest kept in their order.
    FacesLost {
        /// The body the faces are on.
        target: FacesOn,
        /// The names that stopped being faces of it, in held order.
        names: Vec<StableName>,
        /// How many faces are still held.
        kept: usize,
    },
}

impl Say for FaceListEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::OtherTarget { seat, held, picked } => say!(
                f,
                format_args!("the {} is ", seat.name()),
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
impl core::fmt::Display for FaceListEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

/// **One body, and faces of it in pick order** (module docs).
///
/// Every held face is on the held body: the faces are cleared whenever
/// the body is, a face pick on another body is refused, and a body held
/// [`FacesOn::Whole`] holds no face.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaceList {
    /// What the body is to the tool, which words the list.
    seat: Seat,
    target: Option<HeldTarget>,
    faces: Vec<FaceSelection>,
}

/// The body the tool holds, and its node as the document last spoke it
/// ([`FaceList::respeak`]).
#[derive(Debug, Clone, PartialEq, Eq)]
struct HeldTarget {
    at: FacesOn,
    node: SpokenNode,
}

impl FaceList {
    /// An empty list, of faces on the body in `seat`.
    pub const fn new(seat: Seat) -> Self {
        Self {
            seat,
            target: None,
            faces: Vec::new(),
        }
    }

    /// **The list holding the faces `names` of `target`**, in that order,
    /// as a stored selection reads them; the body whole where it names
    /// none.
    pub(crate) fn holding(
        seat: Seat,
        doc: &Doc<ProfileProgram>,
        target: DrawnBody,
        names: Vec<StableName>,
    ) -> Self {
        let mut tool = Self::new(seat);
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
                FacesOn::Whole(target.node())
            } else {
                FacesOn::Drawn(target)
            },
        );
        tool.faces = faces;
        tool.let_go_of_a_bare_body();
        tool
    }

    /// **Whether the body is held with no face**: a shell of one is the
    /// sealed hollow, and a draft of no wall is none, so there a body goes
    /// with its last face.
    fn stands_empty(&self) -> bool {
        self.seat == Seat::ShelledBody
    }

    /// Let go of a body whose last face is gone, unless it is held without
    /// one ([`Self::stands_empty`]).
    fn let_go_of_a_bare_body(&mut self) {
        if self.faces.is_empty() && !self.stands_empty() {
            self.target = None;
        }
    }

    /// **The body the commit reads.**
    ///
    /// # Errors
    ///
    /// What the list waits for: the body where that is enough
    /// ([`SeatError::Empty`]), else a face ([`SeatError::NoFace`]).
    pub(crate) fn require_target(&self) -> Result<FacesOn, SeatError> {
        self.target().ok_or(if self.stands_empty() {
            SeatError::Empty { seat: self.seat }
        } else {
            SeatError::NoFace {
                role: match self.seat {
                    Seat::MouldedBody => FaceRole::Moulded,
                    _ => FaceRole::Drafted,
                },
            }
        })
    }

    /// What the held body is to the tool.
    pub fn seat(&self) -> Seat {
        self.seat
    }

    /// The held faces as picks, in pick order: what the picture lights.
    pub fn picks(&self) -> &[FaceSelection] {
        &self.faces
    }

    /// The held body, once a pick has fixed it.
    pub fn target(&self) -> Option<FacesOn> {
        self.target.as_ref().map(|held| held.at)
    }

    /// Its node, as the document last spoke it.
    pub(crate) fn spoken_target(&self) -> Option<&SpokenNode> {
        self.target.as_ref().map(|held| &held.node)
    }

    /// The held faces' names, in pick order: what the commit reads.
    pub fn faces(&self) -> Vec<StableName> {
        self.faces.iter().map(|face| face.name.clone()).collect()
    }

    /// How many picks `Clear picks` drops: the body, and each face.
    pub fn count(&self) -> usize {
        usize::from(self.target.is_some()) + self.faces.len()
    }

    /// **The panel's held-picks line**: the faces, each said by `by` as
    /// the chrome says a pick, and the body they are on. A shell's are
    /// numbered, since it opens them in their order; with none it is the
    /// sealed hollow.
    pub fn line(&self, by: Speaker<'_>) -> pncad::document::Sentence {
        use pncad::document::{Sentence, sentence};
        let Some(target) = self.target() else {
            return Sentence::from(crate::seats::open_pick(self.seat.name()));
        };
        // A shell opens its faces in order; a draft's walls are a set.
        let opens = self.seat == Seat::ShelledBody;
        let body = Said(&target, by).sentence();
        if self.faces.is_empty() {
            return sentence!("a sealed hollow of ", body, ": no face picked to open");
        }
        let faces = Sentence::joined(
            self.faces.iter().enumerate().map(|(i, face)| {
                let face = Said(&PickedName::face(face), by).sentence();
                if opens {
                    sentence!(format_args!("{}. ", i + 1), face)
                } else {
                    face
                }
            }),
            "; ",
        );
        let count = faces_said(self.faces.len());
        if opens {
            sentence!(
                format_args!("{count} to open on "),
                body,
                ", in this order: ",
                faces
            )
        } else {
            sentence!(format_args!("{count} on "), body, ": ", faces)
        }
    }

    /// **Feed one face pick**: hold it after the held ones, or REMOVE it
    /// when it is already held. The first pick fixes the body (a node
    /// held whole narrows to the face's body); a pick on another body is
    /// refused ([`FaceListEvent::OtherTarget`]) and changes nothing.
    pub fn pick(
        &mut self,
        doc: &Doc<ProfileProgram>,
        face: &FaceSelection,
    ) -> Option<FaceListEvent> {
        let picked = DrawnBody::new(face.node, face.body);
        match self.target() {
            Some(held @ FacesOn::Drawn(body)) if body != picked => {
                return Some(FaceListEvent::OtherTarget {
                    seat: self.seat,
                    held,
                    picked: face.clone(),
                });
            }
            Some(held @ FacesOn::Whole(node)) if node != picked.node() => {
                return Some(FaceListEvent::OtherTarget {
                    seat: self.seat,
                    held,
                    picked: face.clone(),
                });
            }
            Some(FacesOn::Drawn(_)) => {}
            Some(FacesOn::Whole(_)) | None => self.fix(doc, FacesOn::Drawn(picked)),
        }
        match self.faces.iter().position(|held| held.name == face.name) {
            Some(at) => {
                self.faces.remove(at);
            }
            None => self.faces.push(face.clone()),
        }
        self.let_go_of_a_bare_body();
        None
    }

    /// **Feed one graph pick**: the node to shell WHOLE, with no face
    /// open yet, for the sealed hollow (module docs). With faces held it
    /// takes nothing and says why ([`FaceListEvent::FacesHeld`]), and a
    /// list that needs a face takes no body alone.
    pub fn pick_body(
        &mut self,
        doc: &Doc<ProfileProgram>,
        node: RecipeNodeId,
    ) -> Option<FaceListEvent> {
        if !self.stands_empty() {
            return None;
        }
        match self.target() {
            Some(held) if !self.faces.is_empty() => {
                Some(FaceListEvent::FacesHeld { held, picked: node })
            }
            _ => {
                self.fix(doc, FacesOn::Whole(node));
                None
            }
        }
    }

    /// Fix the target, with its node as `doc` says it.
    fn fix(&mut self, doc: &Doc<ProfileProgram>, target: FacesOn) {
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
        let Self {
            seat: _,
            target,
            faces,
        } = self;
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
    ) -> Vec<FaceListEvent> {
        let Some(HeldTarget { at: target, node }) = self.target.clone() else {
            return Vec::new();
        };
        if doc.node(target.node()).is_none() {
            let faces = self.faces.len();
            self.clear();
            return vec![FaceListEvent::TargetLost {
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
        self.let_go_of_a_bare_body();
        if gone.is_empty() {
            return Vec::new();
        }
        vec![FaceListEvent::FacesLost {
            target,
            names: gone.into_iter().map(|face| face.name).collect(),
            kept: self.faces.len(),
        }]
    }
}
