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
//! whenever it is picked.
//!
//! # The pull follows from the neutral plane
//!
//! It runs square to the plane, so no pick asks for it ([`PullSense`]). From
//! a face of the body that is drafted it runs **into** the body, so that
//! the part narrows away from the face; along the face's outward normal
//! it would widen. From any other plane it runs along the normal.
//! The picture draws the plane with an arrow along the pull, and the
//! panel says that the walls turn to face it ([`LEANS`]). A negative
//! angle leans them the other way, and the pull is a read of the node.
//!
//! # A curved wall is declined at the pick
//!
//! Only a flat wall drafts (DR1), and the landed evaluation knows a flat
//! one, so a curved face is not taken and the tool says so
//! ([`DraftEvent::CurvedWall`]). What the kernel alone can judge, such as
//! a wall beside a curved face or an edge that would turn, is the node's
//! failure, drawn where it stands as every node's is.
//!
//! The walls freeze as a fillet's edges do (#217, [`FREEZE_NOTE`]).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    DimensionError, Doc, Evaluation, Formula, ProfileProgram, Said, Say, Speaker, say,
};
use pncad::quantity::{AngleUnit, WrittenAngle};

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
pub const LEANS: &str = "the walls turn to face the way the arrow points, so the part narrows that \
     way and a pocket opens; a negative angle leans them the other way";

/// **The angle a draft is inserted at**: two degrees, a usual draft for a
/// moulded part, at one figure of `unit`.
///
/// # Errors
///
/// An angle whose figure is not finite in `unit`.
pub fn default_angle(unit: AngleUnit) -> Result<Formula, DimensionError> {
    const USUAL: f64 = core::f64::consts::PI / 90.0;
    let row = unit.def();
    let figure = row.decimal(USUAL, 1, crate::props::Rounding::Nearest);
    Formula::written_angle(WrittenAngle::canonical_in(row.canonical(&figure), unit))
}

/// Something the tool did on its own, or a pick it declined.
#[derive(Debug)]
pub enum DraftEvent {
    /// The neutral plane's event.
    Neutral(PlaneEvent),
    /// The walls' event.
    Walls(FaceListEvent),
    /// A curved face picked as a wall was not taken.
    CurvedWall(FaceSelection),
}

impl Say for DraftEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Neutral(event) => event.say(f, by),
            Self::Walls(event) => event.say(f, by),
            Self::CurvedWall(face) => say!(
                f,
                Said(&PickedName::face(face), by),
                " is curved, and only a flat wall can be drafted, so it was not taken"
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
        match self.neutral_face() {
            Some(face) if self.on() == Some(face.on()) => PullSense::IntoTheFace,
            Some(_) | None => PullSense::AlongTheNormal,
        }
    }

    /// **What a click that picks `selection` would leave held**, by the
    /// click's own rule ([`Self::feed`]).
    #[must_use]
    pub fn clicked(&self, doc: &Doc<ProfileProgram>, selection: &Selection) -> Self {
        let mut tool = self.clone();
        // A pick that is declined leaves it as it is, and the click says so.
        let _ = tool.feed(doc, selection, None);
        tool
    }

    /// How many picks are held.
    pub fn count(&self) -> usize {
        usize::from(self.neutral().is_some()) + self.walls.picks().len()
    }

    /// **Feed one selection**, by the pick order (module docs). `eval` is
    /// the landed evaluation, which says whether a wall is flat; with none
    /// it is taken, and the node says why it cannot be drafted.
    pub fn feed(
        &mut self,
        doc: &Doc<ProfileProgram>,
        selection: &Selection,
        eval: Option<&Evaluation<f64>>,
    ) -> Option<DraftEvent> {
        let Selection::Face(face) = selection else {
            return self.neutral.feed(doc, selection).map(DraftEvent::Neutral);
        };
        if self.neutral_face() == Some(face) {
            self.neutral.clear();
            return None;
        }
        let held = self.walls.picks().contains(face);
        if self.neutral().is_none() && !held {
            return self.neutral.feed(doc, selection).map(DraftEvent::Neutral);
        }
        if !held && eval.is_some_and(|eval| !crate::onface::is_flat(face, eval)) {
            return Some(DraftEvent::CurvedWall(face.clone()));
        }
        let event = self.walls.pick(doc, face);
        self.let_go_of_a_bare_body();
        event.map(DraftEvent::Walls)
    }

    /// A body no wall is held on is not held: the next wall picked fixes
    /// one.
    fn let_go_of_a_bare_body(&mut self) {
        if self.walls.picks().is_empty() {
            self.walls.clear();
        }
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
        self.let_go_of_a_bare_body();
        neutral
            .map(DraftEvent::Neutral)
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
        let target = self.walls.target().ok_or(SeatError::NoFace {
            role: FaceRole::Drafted,
        })?;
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
