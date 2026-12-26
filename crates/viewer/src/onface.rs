//! **The profile-on-a-face tool**: the modal layer-3 tool that turns a
//! picked face or datum, and optionally a second face to trace, into
//! exactly one committed profile ([`SessionOp::DrawOnFace`](crate::session::SessionOp::DrawOnFace),
//! [`SessionOp::DrawOnDatum`](crate::session::SessionOp::DrawOnDatum)).
//!
//! It holds the picks and nothing else: the trace's branches are a form
//! field, and the trace as last read is a view of the picks; both live
//! with the other forms' (`crate::drafts`).
//!
//! **A face is held as it is picked and judged by a run**: a profile is
//! drawn on a flat face, and only an evaluation says a face is flat, so
//! a curved face picked in the viewport is let go of again at the next
//! survival step ([`OnFaceTool::reconcile`]), before a frame draws it.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    Doc, Evaluation, Node, ProfileProgram, RecipeNodeId, Said, Say, Speaker, SpokenNode, say,
};

use crate::nodes::HeldPick;
use crate::seats::FaceRole;
use crate::session::{FaceSelection, Selection};

/// **What the profile is drawn on**: at most one of the two is held.
#[derive(Clone, Debug, PartialEq, Eq)]
enum DrawnOn {
    /// A face, on its chart.
    Face(HeldPick),
    /// A datum, on its frame: a node, as the document last spoke it.
    Datum(SpokenNode),
}

/// The profile-on-a-face tool's picks.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OnFaceTool {
    /// What the profile is drawn on.
    on: Option<DrawnOn>,
    /// What `on` held before the last face picked re-pointed it: picking
    /// a face to latch it as the face to trace re-points `on` first, and
    /// the trace's button puts it back ([`Self::latch_trace`]).
    before: Option<Option<DrawnOn>>,
    /// Whether the face `on` holds was picked and no run has said yet
    /// that it is flat ([`Self::reconcile`]).
    unjudged: bool,
    /// The face the profile traces: an optional pick, without which it
    /// traces nothing.
    trace: Option<HeldPick>,
    /// The last face picked that the tool did not latch, being curved:
    /// what the panel says while that face stays the selection.
    curved: Option<FaceSelection>,
}

/// Something the tool did on its own.
#[derive(Debug)]
pub enum OnFaceEvent {
    /// A datum picked took the place of the faces held, which are let
    /// go: a profile drawn on a datum traces nothing.
    DatumOver(Vec<HeldPick>),
    /// The datum drawn on is no longer in the document as a datum, and
    /// is let go; said as it was last spoken.
    DatumGone(SpokenNode),
}

impl Say for OnFaceEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::DatumOver(let_go) => {
                say!(f, "drawing on the selected datum; let go: ")?;
                for (i, held) in let_go.iter().enumerate() {
                    if i > 0 {
                        say!(f, ", ")?;
                    }
                    say!(f, Said(held, by))?;
                }
                Ok(())
            }
            Self::DatumGone(datum) => say!(
                f,
                format_args!("the {} (", FaceRole::DrawnOn.name()),
                by.mention(datum),
                ") is no longer in the document as a datum; the form let it go"
            ),
        }
    }
}

/// `face` held, its nodes as `doc` speaks them now. The face already
/// held is kept as held, so its labels stay the ones it kept while the
/// selection stays on it (a later edit may have taken a node `doc` no
/// longer speaks).
fn latched(
    held: Option<HeldPick>,
    doc: &Doc<ProfileProgram>,
    face: &FaceSelection,
) -> Option<HeldPick> {
    held.filter(|held| held.face() == face)
        .or_else(|| Some(HeldPick::new(doc, face.clone())))
}

impl OnFaceTool {
    /// The face the profile is drawn on.
    pub fn face(&self) -> Option<&HeldPick> {
        match &self.on {
            Some(DrawnOn::Face(face)) => Some(face),
            Some(DrawnOn::Datum(_)) | None => None,
        }
    }

    /// The datum the profile is drawn on, in place of a face.
    pub fn datum(&self) -> Option<&SpokenNode> {
        match &self.on {
            Some(DrawnOn::Datum(datum)) => Some(datum),
            Some(DrawnOn::Face(_)) | None => None,
        }
    }

    /// The face the profile traces.
    pub fn trace(&self) -> Option<&HeldPick> {
        self.trace.as_ref()
    }

    /// The last face picked that was not latched, being curved.
    pub fn curved(&self) -> Option<&FaceSelection> {
        self.curved.as_ref()
    }

    /// **A pick**: a face is the face drawn on, latched over what the
    /// tool held, and a datum the datum drawn on. Anything else seats
    /// nothing; the panel says what was picked instead.
    pub fn pick(
        &mut self,
        doc: &Doc<ProfileProgram>,
        selection: &Selection,
    ) -> Option<OnFaceEvent> {
        match selection {
            Selection::Face(face) => {
                self.hold_unjudged(face, doc);
                None
            }
            Selection::Node(node) => {
                let let_go: Vec<HeldPick> = [self.face(), self.trace()]
                    .into_iter()
                    .flatten()
                    .cloned()
                    .collect();
                (self.latch_datum(*node, doc) && !let_go.is_empty())
                    .then_some(OnFaceEvent::DatumOver(let_go))
            }
            Selection::Body(_)
            | Selection::Edge(_)
            | Selection::Vertex(_)
            | Selection::Variable(_)
            | Selection::None => None,
        }
    }

    fn hold_face(&mut self, face: &FaceSelection, doc: &Doc<ProfileProgram>) {
        let held = match self.on.take() {
            Some(DrawnOn::Face(held)) => Some(held),
            Some(DrawnOn::Datum(_)) | None => None,
        };
        self.on = latched(held, doc, face).map(DrawnOn::Face);
        self.curved = None;
        self.before = None;
        self.unjudged = false;
    }

    /// `face` held until a run says whether it is flat, and what was held
    /// before it kept, to go back to.
    fn hold_unjudged(&mut self, face: &FaceSelection, doc: &Doc<ProfileProgram>) {
        let before = self.on.clone();
        self.hold_face(face, doc);
        self.before = Some(before);
        self.unjudged = true;
    }

    /// **`face` latched as the face drawn on**, where it is flat in
    /// `evaluation`; a curved face is remembered instead
    /// ([`Self::curved`]). One that `evaluation` has no body for yet is
    /// latched as a pick is, and judged once it has ([`Self::reconcile`]).
    /// A face whose carrier does not read, or with no evaluation to read it
    /// in, is latched: the panel's own read of it says why. Whether it
    /// latched.
    pub fn latch_face(
        &mut self,
        face: &FaceSelection,
        doc: &Doc<ProfileProgram>,
        evaluation: Option<&Evaluation<f64>>,
    ) -> bool {
        match evaluation.map(|evaluation| is_flat(face, evaluation)) {
            Some(Some(false)) => {
                self.curved = Some(face.clone());
                return false;
            }
            Some(None) => self.hold_unjudged(face, doc),
            Some(Some(true)) | None => self.hold_face(face, doc),
        }
        true
    }

    /// **`node` latched as the datum drawn on**, where it is one, in
    /// place of a face; a profile on a datum traces nothing, so a face
    /// to trace goes. Whether it latched.
    pub fn latch_datum(&mut self, node: RecipeNodeId, doc: &Doc<ProfileProgram>) -> bool {
        if !doc.node(node).is_some_and(Node::is_datum) {
            return false;
        }
        *self = Self {
            on: Some(DrawnOn::Datum(doc.spoken(node))),
            ..Self::default()
        };
        true
    }

    /// **`face` latched as the face to trace**, by its button: the pick
    /// that selected it re-pointed the face drawn on ([`Self::pick`]),
    /// which gets back what it held. A datum let go by that pick stays
    /// let go, since a profile on a datum traces nothing.
    pub fn latch_trace(&mut self, face: &FaceSelection, doc: &Doc<ProfileProgram>) {
        if self.face().is_some_and(|held| held.face() == face)
            && let Some(before) = self.before.take()
        {
            self.on = before.filter(|on| matches!(on, DrawnOn::Face(_)));
            self.unjudged = false;
        }
        if self.curved.as_ref() == Some(face) {
            self.curved = None;
        }
        self.trace = latched(self.trace.take(), doc, face);
    }

    /// The face to trace let go, by its button.
    pub fn trace_nothing(&mut self) {
        self.trace = None;
    }

    /// **What stays held once the tool closes**: what the profile was
    /// drawn on, so the next opening starts there; the face to trace is
    /// kept for one profile. A face no run has judged yet is judged when
    /// the tool opens again.
    #[must_use]
    pub fn at_rest(self) -> Self {
        Self {
            on: self.on,
            before: self.before.filter(|_| self.unjudged),
            unjudged: self.unjudged,
            ..Self::default()
        }
    }

    /// **The survival step**: a datum `doc`, the committed document, no
    /// longer holds as one is let go, said; and a face picked since the
    /// last run was read is judged by `evaluation`, a curved one let go
    /// for what was held before it ([`Self::curved`] says so). A held
    /// face is a name, judged where the panel reads it.
    pub fn reconcile(
        &mut self,
        doc: &Doc<ProfileProgram>,
        evaluation: Option<&Evaluation<f64>>,
    ) -> Option<OnFaceEvent> {
        if self.unjudged
            && let (Some(evaluation), Some(face)) = (evaluation, self.face())
        {
            let face = face.face().clone();
            let flat = is_flat(&face, evaluation);
            self.unjudged = flat.is_none();
            if flat == Some(false) {
                self.on = self.before.take().flatten();
                self.curved = Some(face);
            }
        }
        if self
            .datum()
            .is_some_and(|datum| !doc.node(datum.id()).is_some_and(Node::is_datum))
            && let Some(DrawnOn::Datum(datum)) = self.on.take()
        {
            return Some(OnFaceEvent::DatumGone(datum));
        }
        None
    }

    /// The faces held, the one list of them: what a takeover moves
    /// ([`Self::held`]) and an operation speaks again ([`Self::respeak`]).
    fn faces_mut(&mut self) -> impl Iterator<Item = &mut HeldPick> {
        [
            self.on.as_mut(),
            self.before.as_mut().and_then(Option::as_mut),
        ]
        .into_iter()
        .flatten()
        .filter_map(|on| match on {
            DrawnOn::Face(face) => Some(face),
            DrawnOn::Datum(_) => None,
        })
        .chain(self.trace.as_mut())
    }

    /// **The picks the tool holds** ([`crate::session::Holds`]). The
    /// datum is a node, not a pick, so no takeover moves it.
    pub(crate) fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        self.faces_mut()
            .map(|held| crate::session::select::Held::One(held))
            .collect()
    }

    /// **The held picks' nodes, spoken again from `doc`**
    /// (`SpokenNode::respoken`'s rule).
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        for face in self.faces_mut() {
            *face = face.respoken(doc);
        }
        for on in [
            self.on.as_mut(),
            self.before.as_mut().and_then(Option::as_mut),
        ]
        .into_iter()
        .flatten()
        {
            if let DrawnOn::Datum(datum) = on {
                *datum = datum.respoken(doc);
            }
        }
    }
}

/// Whether `face` is flat in `evaluation`, `None` while that has no body
/// for it yet; one that does not read counts as flat, and the read that
/// takes it as a plane says why it does not.
pub(crate) fn is_flat(face: &FaceSelection, evaluation: &Evaluation<f64>) -> Option<bool> {
    is_of(face, evaluation, &[pncad::prelude::SurfaceKind::Plane])
}

/// Whether `face`'s surface is of one of `kinds` in `evaluation`, as
/// [`is_flat`] answers.
pub(crate) fn is_of(
    face: &FaceSelection,
    evaluation: &Evaluation<f64>,
    kinds: &[pncad::prelude::SurfaceKind],
) -> Option<bool> {
    if crate::world::is_owed(evaluation, face.node) {
        return None;
    }
    // standing-read: admitted — asks only what kind a picked face is, for the tool that
    // takes it as a plane or a wall; one that does not read is taken, and the tool's own read of it says why
    let kind = crate::marks::named_at(evaluation, crate::nodes::PickedEntity::on(face))
        .and_then(|at| pncad::select::face_carrier_kind(evaluation, at, &face.name).ok());
    Some(kind.is_none_or(|kind| kinds.contains(&kind)))
}
