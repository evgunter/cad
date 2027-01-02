//! **The seats of a claim about a mould** (`docs/DRAFT-DESIGN.md` DR6):
//! what the assertion tool ([`crate::combine::AssertionTool`]) holds while
//! its form asks that a body releases, or that faces have a least draft.
//!
//! # The pull first, then the faces
//!
//! Both are faces, so the order says which is which, as it does in the
//! draft tool ([`crate::drafttool`]): the first face picked is the plane
//! that the pull is square to, and every later one a face the claim is of.
//! A second click on either lets go of it. A datum or a plane variable is
//! no face of a part, so it is the pull whenever it is picked.
//!
//! **Which way the pull runs is not asked.** Whether either claim is true
//! is the same along `−p` as along `p`. Whether a release is decided can
//! differ between the two, and its re-picked pull is no flip of itself, so
//! one that is left undecided is not asked the other way here.
//!
//! # What the claim is of
//!
//! A least draft is of the faces picked, and one of no face is withheld. A
//! release is of a whole body: the one that the picked faces are on, and
//! until one is picked the pull's own.
//!
//! A curved face has no plane, so it is not taken as the pull. It is taken
//! as a face to claim, since a curved face has a lean at every point.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{Doc, Evaluation, Formula, ProfileProgram, Said, Say, Speaker, say};

use crate::combine::{PlaneEvent, PlaneSeat};
use crate::facelist::{FaceList, FaceListEvent};
use crate::nodes::{DrawnBody, PickedEntity, PickedName};
use crate::seats::{FaceRole, PlaneRole, Seat, SeatError, Seated};
use crate::session::{FaceSelection, MouldClaim, Selection, SessionOp, ToolPlane};

/// **What the panel says about the freeze** (#217): the draft tool's, of
/// faces that are claimed.
pub const FREEZE_NOTE: &str = "the picked faces freeze at commit: a face that an upstream edit adds \
     is not claimed, and one that it removes fails the requirement rather than being left out \
     (only a deliberate rebind rewrites a stored selection)";

/// Something the seats did on their own, or a pick they declined.
#[derive(Debug)]
pub enum MouldEvent {
    /// The pull's event.
    Pull(PlaneEvent),
    /// The pull was dropped while faces are held: the next face picked
    /// takes its place.
    PullLost(PlaneEvent),
    /// The faces' event.
    Faces(FaceListEvent),
    /// A curved face was not taken as the pull.
    Curved(FaceSelection),
}

impl Say for MouldEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Pull(event) => event.say(f, by),
            Self::Faces(event) => event.say(f, by),
            Self::PullLost(event) => {
                event.say(f, by)?;
                f.write_str(
                    ". The faces are still held: pick the plane that the pull is square to again \
                     before any other face",
                )
            }
            Self::Curved(face) => say!(
                f,
                Said(&PickedName::face(face), by),
                " is curved, and the pull is square to a flat face, so it was not taken"
            ),
        }
    }
}

/// **The pull and the faces of a claim about a mould** (module docs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MouldSeats {
    pull: PlaneSeat,
    faces: FaceList,
    /// Whether the claim is of a whole body, as a release is, which reads
    /// the faces for the body that they are on alone.
    of_a_body: bool,
}

impl Default for MouldSeats {
    fn default() -> Self {
        Self {
            pull: PlaneSeat::new(PlaneRole::Pull),
            faces: FaceList::new(Seat::MouldedBody),
            of_a_body: false,
        }
    }
}

impl MouldSeats {
    /// The claim is of a whole body from here on, or of faces.
    pub(crate) fn claims_a_body(&mut self, of_a_body: bool) {
        self.of_a_body = of_a_body;
    }

    /// The faces held.
    pub fn faces(&self) -> &FaceList {
        &self.faces
    }

    /// The plane the pull is square to, once one is held.
    pub fn pull(&self) -> Option<ToolPlane> {
        self.pull.tool_plane().ok()
    }

    /// That plane's face, where it is a face.
    pub fn pull_face(&self) -> Option<&FaceSelection> {
        self.pull.face()
    }

    /// **A picked face on the body the claim is of**: the first held, and
    /// the pull's own until one is.
    fn on_face(&self) -> Option<&FaceSelection> {
        self.faces.picks().first().or(self.pull_face())
    }

    /// The body the claim is of.
    pub fn on(&self) -> Option<DrawnBody> {
        self.on_face().map(PickedEntity::on)
    }

    /// Whether nothing is held.
    pub fn is_empty(&self) -> bool {
        self.pull().is_none() && self.faces.picks().is_empty()
    }

    /// **What a click that picks `selection` would leave held**, by the
    /// click's own rule ([`Self::feed`]).
    #[must_use]
    pub fn clicked(
        &self,
        doc: &Doc<ProfileProgram>,
        selection: &Selection,
        eval: Option<&Evaluation<f64>>,
    ) -> Self {
        let mut seats = self.clone();
        // A pick that is declined leaves it as it is, and the click says so.
        let _ = seats.feed(doc, selection, eval);
        seats
    }

    /// **Feed one selection**, by the pick order (module docs). `eval` is
    /// the landed evaluation, which says whether a face is flat; with none
    /// it is taken, and the commit says why it will not do.
    pub fn feed(
        &mut self,
        doc: &Doc<ProfileProgram>,
        selection: &Selection,
        eval: Option<&Evaluation<f64>>,
    ) -> Option<MouldEvent> {
        let Selection::Face(face) = selection else {
            return self.pull.toggle(doc, selection).map(MouldEvent::Pull);
        };
        let claimed = self.faces.picks().contains(face);
        if self.pull_face() != Some(face) && (claimed || self.pull().is_some()) {
            return self.faces.pick(doc, face).map(MouldEvent::Faces);
        }
        if self.pull_face() != Some(face)
            && eval.is_some_and(|eval| crate::onface::is_flat(face, eval) == Some(false))
        {
            return Some(MouldEvent::Curved(face.clone()));
        }
        self.pull.toggle(doc, selection).map(MouldEvent::Pull)
    }

    /// The held picks spoken again from `doc`.
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        let Self { pull, faces, .. } = self;
        pull.respeak(doc);
        faces.respeak(doc);
    }

    /// **The faces held** ([`crate::session::Holds`]).
    pub(crate) fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        let Self { pull, faces, .. } = self;
        let mut held = pull.held();
        held.extend(faces.held());
        held
    }

    /// **The survival step**: the pull's plane as a split's survives, the
    /// faces as a shell's do.
    pub fn reconcile(
        &mut self,
        doc: &Doc<ProfileProgram>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    ) -> Vec<MouldEvent> {
        let pull = landed.and_then(|(doc, eval)| self.pull.reconcile(doc, eval));
        let faces = self.faces.reconcile(doc, landed);
        let held = !self.faces.picks().is_empty();
        pull.map(|event| {
            if held {
                MouldEvent::PullLost(event)
            } else {
                MouldEvent::Pull(event)
            }
        })
        .into_iter()
        .chain(faces.into_iter().map(MouldEvent::Faces))
        .collect()
    }

    /// The panel's held-picks line's items: the pull, and the body or the
    /// faces that the claim is of.
    pub(crate) fn seated(&self, by: Speaker<'_>) -> Vec<Seated> {
        let of = if self.of_a_body {
            let body = self.on().map(|on| Said(&on, by).sentence());
            (Seat::MouldedBody.name().to_owned(), body)
        } else {
            let faces = self.faces.target().map(|_| self.faces.line(by));
            (FaceRole::Moulded.name().to_owned(), faces)
        };
        vec![(PlaneRole::Pull.name().to_owned(), self.pull.said(by)), of]
    }

    /// **The one committed edit**: that the body releases, or with `angle`
    /// that the faces have it as their least draft. `eval` is the landed
    /// evaluation.
    ///
    /// # Errors
    ///
    /// The pick still to make ([`SeatError::NoPlane`], then
    /// [`SeatError::NoFace`]: for a release only where the pull is of no
    /// face either), and [`SeatError::CurvedPlane`] for a pull's face that
    /// has no plane.
    pub fn op(
        &self,
        angle: Option<Formula>,
        eval: Option<&Evaluation<f64>>,
    ) -> Result<SessionOp, SeatError> {
        let pull = self.pull.tool_plane()?;
        let unpicked = SeatError::NoFace {
            role: FaceRole::Moulded,
        };
        let on = self.on_face().ok_or(unpicked)?;
        let claim = match angle {
            None => MouldClaim::Releases {
                on: on.name.clone(),
            },
            Some(_) if self.faces.picks().is_empty() => return Err(unpicked),
            Some(angle) => MouldClaim::LeastDraft {
                faces: self.faces.faces(),
                angle,
            },
        };
        self.pull.require_flat(eval)?;
        Ok(SessionOp::AssertMould {
            of: on.node,
            pull,
            claim,
        })
    }
}
