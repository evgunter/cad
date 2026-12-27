//! **Draft authoring** (`docs/DRAFT-DESIGN.md`): the modal layer-3 tool
//! that turns a neutral plane and the walls of one body into exactly one
//! committed [`SessionOp::AddDraft`].
//!
//! # The neutral plane first, then the walls
//!
//! Both are faces, so the order says which is which, as it does for the
//! body a subtraction keeps: the first face picked is the neutral plane,
//! and every later one a wall. A second click on either lets go of it. A
//! datum or a plane variable is no wall, so it is the neutral plane
//! whenever it is picked. A neutral plane lost to an edit leaves the walls
//! held and the next face picked takes its place, which the tool says
//! ([`DraftEvent::NeutralLost`]).
//!
//! # The pull follows from the neutral plane
//!
//! It runs square to the plane, so no pick asks for it ([`PullSense`]). From
//! a face of the body that is drafted it runs **into** the body, so that
//! the part narrows away from the face; along the face's outward normal
//! it would widen. From any other plane it runs along the normal.
//! The picture draws the plane with an arrow along the pull, and the
//! panel says what happens along it ([`LEANS`]). A negative
//! angle leans them the other way, and the pull is a read of the node.
//!
//! # A face that cannot serve is declined at the pick
//!
//! A flat wall drafts and so does a cylinder (DR1), and only a flat face
//! has a plane. The landed evaluation knows each kind, so any other curved
//! face is not taken and the tool says so ([`DraftEvent::Curved`]). What the
//! kernel alone can judge, such as a wall that runs into a fillet or an edge
//! that would turn, is the node's failure, drawn where it stands as every
//! node's is.
//!
//! The walls freeze as a fillet's edges do (#217, [`FREEZE_NOTE`]).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    DimensionError, Doc, Evaluation, Formula, ProfileProgram, Said, Say, Speaker, say,
};
use pncad::quantity::AngleUnit;

use crate::combine::{PlaneEvent, PlaneSeat};
use crate::facelist::{FaceList, FaceListEvent};
use crate::nodes::{DrawnBody, PickedEntity, PickedName};
use crate::seats::{FaceRole, PlaneRole, Seat, SeatError, Seated};
use crate::session::{FaceSelection, PullSense, Selection, SessionOp, ToolPlane};

/// **What the tool's panel says about the freeze** (#217).
pub const FREEZE_NOTE: &str = "the picked walls freeze at commit: an upstream edit that adds a wall does not lean it, \
     and one that removes a picked wall refuses on the node rather than leaving it out \
     (only a deliberate rebind rewrites a stored selection)";

/// **Which way the walls lean**, said while a neutral plane is held: the
/// arrow is the pull the picture draws on it.
pub const LEANS: &str = "the solid narrows the way the arrow points, and a pocket widens that way; a \
     negative angle does the opposite. So a pocket leaned from the face that its mouth is in wants \
     the angle negative, or it is wider inside than at its mouth";

/// **What the angle is measured from**, on the row that edits it: DR's
/// angle is the wall's own.
pub const FROM_THE_PULL: &str = "the angle is each wall's own, measured from the pull, whatever it \
     leaned by before: a wall that already leans more is stood up to it";

/// **The angle a draft is inserted at**: two degrees, a usual draft for a
/// moulded part, rounded to one figure of `unit`. So it is `2 deg` in
/// degrees, `0.03 rad` in radians, and `0.01 pi rad` in half-turns, which
/// is 1.8 degrees.
///
/// # Errors
///
/// An angle whose figure is not finite in `unit`.
pub fn default_angle(unit: AngleUnit) -> Result<Formula, DimensionError> {
    const USUAL: f64 = core::f64::consts::PI / 90.0;
    crate::props::one_figure_angle(USUAL, unit, crate::props::Rounding::Nearest)
}

/// Something the tool did on its own, or a pick it declined.
#[derive(Debug)]
pub enum DraftEvent {
    /// The neutral plane's event.
    Neutral(PlaneEvent),
    /// The neutral plane was dropped while walls are held: the next face
    /// picked takes its place.
    NeutralLost(PlaneEvent),
    /// The walls' event.
    Walls(FaceListEvent),
    /// A curved face was not taken: any as the neutral plane, and any but
    /// a cylinder as a wall.
    Curved {
        /// What it was picked as.
        picked_as: PickedAs,
        /// The face.
        face: FaceSelection,
    },
}

/// **What a face is picked as**, by the pick order (module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PickedAs {
    /// The neutral plane.
    Neutral,
    /// A wall.
    Wall,
}

impl Say for DraftEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Neutral(event) => event.say(f, by),
            Self::Walls(event) => event.say(f, by),
            Self::NeutralLost(event) => {
                event.say(f, by)?;
                f.write_str(
                    ". The walls are still held: pick the neutral plane again before any other wall",
                )
            }
            Self::Curved { picked_as, face } => say!(
                f,
                Said(&PickedName::face(face), by),
                match picked_as {
                    PickedAs::Neutral => {
                        " is curved, and only a flat face can be the neutral plane, so it was not \
                         taken"
                    }
                    PickedAs::Wall => {
                        " is curved, and only a flat or a cylindrical wall can be drafted, so it was \
                         not taken"
                    }
                }
            ),
        }
    }
}

/// **The draft tool**: a neutral plane and the walls to draft (module
/// docs).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftTool {
    neutral: PlaneSeat,
    walls: FaceList,
}

impl Default for DraftTool {
    fn default() -> Self {
        Self {
            neutral: PlaneSeat::new(PlaneRole::Neutral),
            walls: FaceList::new(Seat::DraftedBody),
        }
    }
}

impl DraftTool {
    /// The walls held.
    pub fn walls(&self) -> &FaceList {
        &self.walls
    }

    /// The neutral plane, once one is held.
    pub fn neutral(&self) -> Option<ToolPlane> {
        self.neutral.tool_plane().ok()
    }

    /// The neutral plane's face, where it is a face.
    pub fn neutral_face(&self) -> Option<&FaceSelection> {
        self.neutral.face()
    }

    /// **The body drafted**: the walls', and the neutral face's until a
    /// wall says otherwise.
    pub fn on(&self) -> Option<DrawnBody> {
        (self.walls.picks().first())
            .or(self.neutral_face())
            .map(PickedEntity::on)
    }

    /// **Which way along the neutral plane's normal the pull runs**
    /// (module docs).
    pub fn sense(&self) -> PullSense {
        PullSense::off(self.neutral_face().map(PickedEntity::on), self.on())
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
        let mut tool = self.clone();
        // A pick that is declined leaves it as it is, and the click says so.
        let _ = tool.feed(doc, selection, eval);
        tool
    }

    /// How many picks are held.
    pub fn count(&self) -> usize {
        usize::from(self.neutral().is_some()) + self.walls.picks().len()
    }

    /// **Feed one selection**, by the pick order (module docs). `eval` is
    /// the landed evaluation, which says what kind a face is; with none
    /// it is taken, and the commit or the node says why it will not do.
    pub fn feed(
        &mut self,
        doc: &Doc<ProfileProgram>,
        selection: &Selection,
        eval: Option<&Evaluation<f64>>,
    ) -> Option<DraftEvent> {
        let wall = match selection {
            Selection::Face(face)
                if self.neutral_face() != Some(face)
                    && (self.neutral().is_some() || self.walls.picks().contains(face)) =>
            {
                Some(face)
            }
            _ => None,
        };
        use pncad::prelude::SurfaceKind::{Cylinder, Plane};
        let kinds: &[_] = match wall {
            Some(_) => &[Plane, Cylinder],
            None => &[Plane],
        };
        if let Selection::Face(face) = selection
            && !self.holds(face)
            && eval.is_some_and(|eval| crate::onface::is_of(face, eval, kinds) == Some(false))
        {
            return Some(DraftEvent::Curved {
                picked_as: wall.map_or(PickedAs::Neutral, |_| PickedAs::Wall),
                face: face.clone(),
            });
        }
        match wall {
            Some(face) => self.walls.pick(doc, face).map(DraftEvent::Walls),
            None => self.neutral.toggle(doc, selection).map(DraftEvent::Neutral),
        }
    }

    /// Whether `face` is held, as the neutral plane or as a wall.
    fn holds(&self, face: &FaceSelection) -> bool {
        self.neutral_face() == Some(face) || self.walls.picks().contains(face)
    }

    /// Drop every pick: the panel's `Clear picks`.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// The held picks spoken again from `doc`.
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        let Self { neutral, walls } = self;
        neutral.respeak(doc);
        walls.respeak(doc);
    }

    /// **The faces the tool holds** ([`crate::session::Holds`]).
    pub(crate) fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        let Self { neutral, walls } = self;
        let mut held = neutral.held();
        held.extend(walls.held());
        held
    }

    /// **The survival step**: the neutral plane as a split's survives, the
    /// walls as a shell's faces do.
    pub fn reconcile(
        &mut self,
        doc: &Doc<ProfileProgram>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    ) -> Vec<DraftEvent> {
        let neutral = landed.and_then(|(doc, eval)| self.neutral.reconcile(doc, eval));
        let walls = self.walls.reconcile(doc, landed);
        let held = !self.walls.picks().is_empty();
        neutral
            .map(|event| {
                if held {
                    DraftEvent::NeutralLost(event)
                } else {
                    DraftEvent::Neutral(event)
                }
            })
            .into_iter()
            .chain(walls.into_iter().map(DraftEvent::Walls))
            .collect()
    }

    /// **The panel's held-picks line**.
    pub fn line(&self, by: Speaker<'_>) -> pncad::document::Sentence {
        crate::seats::picks_line(self.seated(by))
    }

    /// The line's items.
    pub(crate) fn seated(&self, by: Speaker<'_>) -> Vec<Seated> {
        vec![
            (PlaneRole::Neutral.name().to_owned(), self.neutral.said(by)),
            (
                FaceRole::Drafted.name().to_owned(),
                self.walls.target().map(|_| self.walls.line(by)),
            ),
        ]
    }

    /// **The one committed edit**: the walls drafted to `angle`. `eval` is
    /// the landed evaluation.
    ///
    /// # Errors
    ///
    /// The pick still to make ([`SeatError::NoPlane`], then
    /// [`SeatError::NoFace`]), and [`SeatError::CurvedPlane`] for a
    /// neutral face that has no plane.
    pub fn op(
        &self,
        angle: Formula,
        eval: Option<&Evaluation<f64>>,
    ) -> Result<SessionOp, SeatError> {
        let neutral = self.neutral.tool_plane()?;
        let target = self.walls.require_target()?;
        self.neutral.require_flat(eval)?;
        Ok(SessionOp::AddDraft {
            target: target.node(),
            walls: self.walls.faces(),
            neutral,
            pull: self.sense(),
            angle,
        })
    }
}
