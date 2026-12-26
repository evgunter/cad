//! **The placement editor**: a modal layer-3 tool whose draft is one
//! placement's whole bundle — its mates, and the values beneath them on
//! the freedoms they leave — each change committed live as one edit
//! (GUI-4; `crates/viewer/README.md`, *A create gesture commits the
//! node*).
//!
//! # Place, then edit
//!
//! The editor is the **Place tool** ([`crate::tools::ToolKind::Place`]).
//! It edits a placement ([`PlaceDoor`]), opened from its node row, its
//! constraint rows, a held target change, a new datum, or a pick on its
//! copy in the picture or in the graph, each by one rule ([`door_on`]): a
//! pattern's member opens the pattern's placement, and a split picked
//! whole asks which half is the body ([`PlacementEditor::awaiting_half`]).
//! A pick on a body picked as itself — one nothing places, or one the
//! View pane shows again beside its copies — is **Place**
//! ([`PlacementEditor::take_place`]): [`SessionOp::Place`] inserts a
//! placement of the body where it stands, no mate and every slide and
//! spin at zero, and the editor opens on it ([`PlacementEditor::placed`]).
//! Every mate is then added in the editor.
//!
//! **The opening pick only chooses the placement**: it seats nothing,
//! and no row is focused when the editor opens. With no row focused, a
//! pick starts a new mate row; a loaded mate is re-seated by focusing
//! its row first ([`PlacementEditor::focus`]).
//!
//! # The target
//!
//! The draft's first row is the placement's target, `into: <space>`
//! ([`PlacementEditor::target`]). A placement's target is its own property and
//! no mate changes it: re-seating the row ([`PlacementEditor::set_target`], a
//! body picked after [`PlacementEditor::pick_target`], the world, a new space,
//! or back where it is) is the one edit that changes it, a live change
//! like any other. A target change keeps every value's number, now on the
//! new target's axes, and every mate as written: a live row whose `to`
//! reads another space than the target ([`PlacementEditor::off_target`]) holds
//! the draft at the door, said on its row, until it is re-picked, removed
//! ([`PlacementEditor::strike_reading`]), or the target is set to its space.
//!
//! # Live commits
//!
//! Each change to the draft — a pick seated, a kind or a sense chosen, a
//! row added or removed, an offset set or cleared, a value typed — is offered
//! to the document's door once it is made ([`PlacementEditor::offer`]), and taken, it is one
//! [`SessionOp::SetBundle`] keeping the id of every row loaded from the
//! bundle: one undo step. A draft the door refuses, or one that writes
//! no bundle yet (a loaded mate's seat emptied), is **held** over the document
//! with its reason ([`PlacementEditor::pending`]) until a later change makes
//! the whole of it pass, or [`PlacementEditor::discard`] drops it. A draft over
//! a bundle the document has since changed (an undo, a redo, an edit
//! from elsewhere) reloads ([`PlacementEvent::Reloaded`]), as the profile
//! editor's does: what it held is said to be gone, and a reload that
//! loses nothing is not said, since the change was the person's own.
//!
//! # The draft
//!
//! A **mate row** ([`MateRow`]) holds a kind (any of [`MATE_KINDS`]), a
//! sense ([`senses`]) and its seats, and may be removed. A new row
//! with a seat still empty is **incomplete** ([`PlacementEditor::incomplete`]):
//! no part of the placement yet, it is left out of the bundle, so the
//! rest of the draft — a typed value — commits without it. A loaded
//! mate whose pick was lost is never left out: its empty seat holds the
//! draft ([`PlacementError::SeatEmpty`]). A plane's, a
//! flag's, a pivot's or a frame's row also holds an **offset** ([`PlacementEditor::set_offset`]): a
//! length, a number or a formula, its `to` slid by along the outward
//! normal of the face it is read off, a frame's `z` ([`offset_side`]) — the standoff DESIGN `[placement.mates]` makes a
//! construction on the target, never a value, so the copy follows the
//! face as the face moves. The **value
//! rows** are derived, never held: exactly the freedoms the live mates
//! leave, by the kernel's own rule ([`Placed::freedoms`]), each prefilled
//! where the copy stands seated on the mates ([`editor_core::mate::seat`]), its
//! number read back through the chart that will place it
//! ([`editor_core::mate::read_back`]). A number the person typed on a
//! freedom that survives is kept, and so is a value loaded from the
//! bundle that reads a named variable or an expression, or that the mate
//! fixing a direction — the chart it is read on — still reads as loaded,
//! whose slides are then the loaded ones. Only a constant (a number, or
//! the anonymous variable a typed field mints) whose chart changed is
//! measured again ([`editor_core::mate::seat::keeps_as_written`], the
//! rule [`pncad::document::Recording::constrain`] keeps). A loaded turn whose freedom goes is carried onto the
//! new freedom's turn only where the kernel states the two one rotation
//! about one line ([`editor_core::mate::spin_as_chain_turn`]), with its
//! sign and the exact quarter turns between their zeros, so `pa` on the
//! spin about a rest's normal is read as `-pa` on the chain's turn about
//! `z`. Every other value the person wrote whose freedom goes is said
//! dropped in the draft ([`PlacementProposal::dropped`]), with its formula,
//! as it lands, and the constants the new mates fix are said once
//! ([`PlacementProposal::retired`]) — none is dropped silently, and none is
//! written over with a measured number.
//!
//! "A mate in place of a slide or a spin" is [`PlacementEditor::add_mate`]:
//! the value rows shrink to what the admitted mates leave.
//!
//! # Seats, routed by body
//!
//! A pick on the draft's copy fills an `on` seat of the focused row; a
//! pick anywhere else fills a `to` seat. Order carries nothing. Each
//! kind names its seats ([`MateSeat`]): one for a plane, an axis, a point
//! or a direction, read off one entity ([`MateReading::of`]); two for a
//! frame, an axis seat an edge fills and a point seat a vertex fills,
//! written [`pose::PoseDef::Through`]; two for a flag, a plane seat a flat
//! face fills and a line seat an edge of it or a second flat face does,
//! written [`pose::PoseDef::Flag`] or [`pose::PoseDef::Cut`]; and for a
//! pivot a rim alone, or a flat face and one of its corners, written
//! [`pose::PoseDef::Pivot`] or [`pose::PoseDef::PivotAt`]. Of a flag's two
//! faces the first given is the plane; a face picked on a side that has
//! both starts it again. A pick on a placement's copy
//! authors `on` as the entity of the shape the placement copies
//! ([`crate::world::copy_source`]); a pick on an instance as its own
//! output's; a pick on a member of an instance is read through A11's
//! member walk ([`pncad::document::member_of`]).
//!
//! # Survival
//!
//! Tool state survives a picked reference vanishing (GQ7's recorded
//! constraint): [`PlacementEditor::reconcile`] re-reads each held pick against
//! the landed pair and **empties the seat of each lost pick**, typed
//! ([`PlacementEvent::PickLost`]) — the seated tools' rule
//! ([`crate::seats`]). No pick moves between seats.
//!
//! **`reconcile` is the consumer's obligation**: the application calls
//! it once per frame (`sync_scene`); a headless consumer that forgets
//! sees a stale pick refused at its next offer, typed but late.
//!
//! # The door
//!
//! The editor derives its bundle ([`PlacementEditor::proposal`]), and the
//! session judges it as `SetBundle` would land it
//! ([`crate::session::DocSession::bundle_door`]): mates repeating an
//! equation, a freedom left unpinned, two spaces, a side off the copy, a
//! pick its kind cannot read. A refused draft stays held, and the panel
//! says why.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use editor_core::mate::pin::chart_mate;
use editor_core::mate::seat::{self, written_constant};
use editor_core::mate::{holds_sense, repeat_an_equation, said_apart};
use pncad::document::pose::RoleRead;
use pncad::document::say;
use pncad::document::{
    Constraint, ConstraintId, ConstraintKind, Dimension, Doc, Evaluation, Formula, Maintenance,
    Mate, MateRef, MateSense, MateSide, Mating, Node, Operand, Orientation, Placed, ProfileProgram,
    RecipeNodeId, Said, Say, Sensed, Sentence, SitedRef, SlideAxes, SlotKind, Speaker, SpokenNode,
    Value, VarId, VarKind, member_of, pose, sentence,
};
use pncad::geom_core::Tol;
use pncad::prelude::StableName;
use std::collections::VecDeque;
use std::sync::Arc;

/// A freedom as the tool writes it: its read, where it reads one, as
/// authored.
type Coord = pncad::document::Coord<Operand>;
use pncad::select::{EntityKind, Resolution};

use crate::marks::{Gives, PairRole, Paired, Referent};
use crate::nodes::{DrawnBody, HeldPick, Named, PickedEntity};
use crate::one_mate::Asked;
use crate::pickindex::{PickKinds, PickedKind};
use crate::session::select::resolves;
use crate::session::{EdgeSelection, FaceSelection, Hovered, Refusal, SessionOp, VertexSelection};
use crate::session::{PlaceTarget, PlacementBase};
use crate::vocab::partial_mirror;

/// **The kinds a mate's picks are read as**, with their labels: a plane
/// off a face, an axis off a face's carrier or an edge's line, a point
/// off a vertex or a carrier's or a circle's centre, a direction off a
/// face's normal or an edge's line, a flag off a flat face and one of its
/// edges or a second flat face, a pivot off a rim, or off a flat face and
/// one of its corners, and a frame through an edge's axis and a vertex.
/// Two planes rest, two axes are coaxial, two points are a ball, two
/// directions are parallel, two flags rest with a line of each on one
/// line, two pivots are coaxial at one height, two frames coincide.
///
/// **Deliberately partial**: the `partial_mirror!` invocation below
/// forces every [`VarKind`] variant to be offered here or named as
/// deliberately absent, with the reason.
pub const MATE_KINDS: [(VarKind, &str); 7] = [
    (VarKind::Plane, "plane"),
    (VarKind::Axis, "axis"),
    (VarKind::Point, "point"),
    (VarKind::Direction, "direction"),
    (VarKind::Flag, "flag"),
    (VarKind::Pivot, "pivot"),
    (VarKind::Frame, "frame"),
];

partial_mirror! {
    VarKind, labelled MATE_KINDS,
    offered [Plane, Axis, Point, Direction, Flag, Pivot, Frame],
    absent [
        Length => "a number, never a pose",
        Angle => "a number, never a pose",
        Scalar => "a number, never a pose",
        Count => "a number, never a pose",
        Body => "a value, never a pose",
        Bodies => "a value, never a pose",
        Profile => "a value, never a pose",
        Path => "a value, never a pose",
        Axis2 => "a line of a profile, never a 3-D pose",
        Face => "a pick, which the pose is read off",
        Edge => "a pick, which the pose is read off",
        Vertex => "a pick, which the pose is read off",
        Faces => "a reference, never a pose",
        Edges => "a reference, never a pose",
        Space => "a placement's target, never a pose: a mate reads geometry",
    ],
}

/// **What the cursor may pick while the editor's active row reads
/// `kind`**: of every rule ([`PickKinds::ALL`]) admitting each entity
/// the kind reads ([`reads`]), the one admitting fewest — so a kind that
/// reads faces alone picks faces alone, no kind is offered a profile
/// (none reads one), and a narrow shelf or a small
/// hole's wall stays pickable however near its own boundary the cursor
/// is. A pick already held that the kind chosen since does not read is
/// named by the verdict ([`PlacementError::KindDoesNotRead`]).
#[must_use]
pub fn pick_kinds(kind: VarKind) -> PickKinds {
    // A datum picked whole serves every kind its frame has a role of.
    let datum = datum_role(kind).map(|_| PickedKind::Datum);
    let read: Vec<PickedKind> = reads(kind)
        .into_iter()
        .filter_map(PickedKind::of)
        .chain(datum)
        .collect();
    pick_kinds_of(&read)
}

/// The rule admitting each of `read` and the fewest others.
fn pick_kinds_of(read: &[PickedKind]) -> PickKinds {
    PickKinds::ALL
        .into_iter()
        .filter(|rule| read.iter().all(|&picked| rule.admits(picked)))
        .min_by_key(|rule| {
            PickedKind::ALL
                .iter()
                .filter(|&&picked| rule.admits(picked))
                .count()
        })
        .unwrap_or_default()
}

/// **A mate pick**: the face, edge or vertex picked in the viewport, by
/// the selection vocabulary it was picked in. What it reads as is its
/// name's entity kind ([`MatePick::entity`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MatePick {
    /// A face pick.
    Face(FaceSelection),
    /// An edge pick.
    Edge(EdgeSelection),
    /// A vertex pick.
    Vertex(VertexSelection),
}

/// A mate pick follows as the selection it was picked in does.
impl crate::session::select::Follows for MatePick {
    fn node(&self) -> RecipeNodeId {
        match self {
            Self::Face(face) => face.node(),
            Self::Edge(edge) => edge.node(),
            Self::Vertex(vertex) => vertex.node(),
        }
    }

    fn follow(&mut self, moved: &pncad::document::Moved, doc: &Doc<ProfileProgram>) {
        match self {
            Self::Face(face) => face.follow(moved, doc),
            Self::Edge(edge) => edge.follow(moved, doc),
            Self::Vertex(vertex) => vertex.follow(moved, doc),
        }
    }
}

impl MatePick {
    /// The entity kind the pick's name names.
    #[must_use]
    pub fn entity(&self) -> EntityKind {
        self.name().kind
    }

    /// The node whose drawn body was picked.
    #[must_use]
    pub fn node(&self) -> RecipeNodeId {
        self.on().node()
    }

    /// The picked face, when the pick is one — what the viewport marks
    /// as a held face.
    #[must_use]
    pub fn face(&self) -> Option<&FaceSelection> {
        match self {
            Self::Face(face) => Some(face),
            Self::Edge(_) | Self::Vertex(_) => None,
        }
    }
}

impl PickedEntity for MatePick {
    fn name(&self) -> &StableName {
        match self {
            Self::Face(face) => &face.name,
            Self::Edge(edge) => &edge.name,
            Self::Vertex(vertex) => &vertex.name,
        }
    }

    fn on(&self) -> DrawnBody {
        match self {
            Self::Face(face) => face.on(),
            Self::Edge(edge) => edge.on(),
            Self::Vertex(vertex) => vertex.on(),
        }
    }
}

impl From<FaceSelection> for MatePick {
    fn from(face: FaceSelection) -> Self {
        Self::Face(face)
    }
}

impl From<EdgeSelection> for MatePick {
    fn from(edge: EdgeSelection) -> Self {
        Self::Edge(edge)
    }
}

impl From<VertexSelection> for MatePick {
    fn from(vertex: VertexSelection) -> Self {
        Self::Vertex(vertex)
    }
}

/// **How a pick of one entity kind is read as a pose**: the pose
/// definition its one read sits in, and the role a direction is read
/// through. A plane, an axis and a point are the pose itself; a
/// direction is a face's plane read through its normal, or a round
/// face's or an edge's axis read through its direction. A flag's and a
/// pivot's two reads are each read as the pose the entity gives alone
/// ([`composed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MateReading {
    /// The pose the pick is read as.
    pub pose: ReadPose,
    /// The role a direction is read through, `None` for the pose
    /// itself.
    pub role: Option<pose::PoseRole>,
}

/// **A pose read off one entity**: the pose definitions whose one read is
/// a pick, and a flag's line, read beside its face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadPose {
    /// A face's plane ([`pose::PoseDef::Plane`]).
    Plane,
    /// A carrier's or an edge's axis ([`pose::PoseDef::Axis`]).
    Axis,
    /// A vertex, or a carrier's or a circle's centre
    /// ([`pose::PoseDef::Point`]).
    Point,
    /// A circle's, a cone's or a ring's axis with the point on it
    /// ([`pose::PoseDef::Pivot`]).
    Pivot,
    /// A straight edge as the line of the flag of the face beside it
    /// ([`pose::PoseDef::Flag`]).
    Line,
}

impl ReadPose {
    /// The kind of the pose it reads, whose carriers it is read off
    /// ([`pose::Carrier::has`]).
    fn kind(self) -> VarKind {
        match self {
            Self::Plane => VarKind::Plane,
            Self::Axis => VarKind::Axis,
            Self::Point => VarKind::Point,
            Self::Pivot => VarKind::Pivot,
            Self::Line => VarKind::Flag,
        }
    }
}

/// **What one click names**: an entity of a drawn body, or a datum whole.
#[derive(Clone, Debug)]
enum Clicked {
    /// An entity, and what it is as a pose's read meets it.
    Entity(MatePick, Shape),
    Datum(RecipeNodeId),
}

impl Clicked {
    /// `pick`, its carrier read off the landed pair as the row it fills
    /// reads it ([`MateRow::read_carriers`]).
    fn entity(pick: MatePick, landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>) -> Self {
        let shape = Shape {
            entity: pick.entity(),
            carrier: landed.and_then(|(doc, ev)| {
                let (_, read) = to_read(doc, Some(ev), &pick)?;
                carrier_of(doc, ev, &read)
            }),
        };
        Self::Entity(pick, shape)
    }

    /// What the cursor on `over` names, `None` for a profile, which no
    /// mate reads.
    fn of(
        over: &Hovered,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    ) -> Option<Self> {
        let pick: MatePick = match over {
            Hovered::Face(face) => face.clone().into(),
            Hovered::Edge(edge) => edge.clone().into(),
            Hovered::Vertex(vertex) => vertex.clone().into(),
            Hovered::Datum(node) => return Some(Self::Datum(*node)),
            Hovered::Outline(_) => return None,
        };
        Some(Self::entity(pick, landed))
    }

    /// **How a mate of `kind` reads it**: the seat a click on it fills on
    /// `side`, what the row it goes to holds there and whether that is
    /// refused ([`MateSideView::takes`]), or on a side given nothing, and what that takes of it; `None` where the kind does not
    /// read it.
    fn read_as(
        &self,
        kind: VarKind,
        side: Option<(MateSideView<'_>, bool)>,
    ) -> Option<(MateSeat, Option<Gives>)> {
        match self {
            Self::Datum(_) => {
                datum_role(kind).map(|through| (MateSeat::One, through.map(Gives::Role)))
            }
            Self::Entity(pick, shape) => {
                let seat = side.map_or_else(
                    || MateSeat::filled_by(kind, shape.entity),
                    |(side, misfit)| side.takes(pick, misfit),
                );
                shape.reading(kind, seat).map(|how| (seat, how.gives()))
            }
        }
    }

    /// **The kind of the row a click on it starts**: `chosen`, the kind
    /// the person last chose, where that reads it; else the kind it is
    /// itself, a flat face's plane, an edge's or a round face's axis, a
    /// vertex's or a ball's point, a datum's frame.
    fn starts(&self, chosen: Option<VarKind>) -> VarKind {
        let own: &[VarKind] = match self {
            Self::Datum(_) => &[VarKind::Frame],
            Self::Entity(..) => &[VarKind::Plane, VarKind::Axis, VarKind::Point],
        };
        chosen
            .into_iter()
            .chain(own.iter().copied())
            .find(|&kind| self.read_as(kind, None).is_some())
            .or(chosen)
            .unwrap_or(VarKind::Plane)
    }

    /// The mark's name for it.
    fn referent(&self) -> Referent {
        match self {
            Self::Entity(pick, _) => Referent::Entity(pick.name().clone(), pick.on()),
            Self::Datum(node) => Referent::Datum(*node),
        }
    }
}

/// **What a click where the pointer is would do**
/// ([`PlacementEditor::offered`]).
#[derive(Debug, Clone, PartialEq)]
pub enum Offered {
    /// It seats this, which gives what the role takes; `None` for a datum
    /// taken whole.
    Seats(Paired),
    /// It seats an entity the row's kind reads nothing off: what to pick
    /// instead.
    Unread(String),
}

impl MateReading {
    /// **The reading of a pick of `entity` at `seat` of a mate of
    /// `kind`**, `None` where none reads it. Whether a pose's read
    /// admits the entity is the kernel's seat
    /// ([`SlotKind::selection_kind`] of the pose's own read), never a
    /// table here; a frame's axis seat takes an edge, its point seat and a
    /// pivot's a vertex, and a flag's line seat an edge or a second face.
    #[must_use]
    pub fn of(kind: VarKind, seat: MateSeat, entity: EntityKind) -> Option<Self> {
        Self::admitted(kind, seat, entity).first().copied()
    }

    /// The readings of `entity` at `seat` of a mate of `kind` whose
    /// seat admits it, in preference order.
    fn admitted(kind: VarKind, seat: MateSeat, entity: EntityKind) -> Vec<Self> {
        let reading = |pose, role| Self { pose, role };
        let candidates: &[Self] = match (kind, seat) {
            (VarKind::Plane, MateSeat::One) => &[reading(ReadPose::Plane, None)],
            (VarKind::Axis, MateSeat::One) => &[reading(ReadPose::Axis, None)],
            (VarKind::Point, MateSeat::One) => &[reading(ReadPose::Point, None)],
            (VarKind::Direction, MateSeat::One) => &[
                reading(ReadPose::Plane, Some(pose::PoseRole::Normal)),
                reading(ReadPose::Axis, Some(pose::PoseRole::Direction)),
            ],
            (VarKind::Frame, MateSeat::Axis) if entity == EntityKind::Edge => {
                &[reading(ReadPose::Axis, None)]
            }
            (VarKind::Frame | VarKind::Pivot, MateSeat::Point) if entity == EntityKind::Vertex => {
                &[reading(ReadPose::Point, None)]
            }
            (VarKind::Flag, MateSeat::Line) if entity == EntityKind::Edge => {
                &[reading(ReadPose::Line, None)]
            }
            (VarKind::Flag, MateSeat::Plane | MateSeat::Line) => &[reading(ReadPose::Plane, None)],
            (VarKind::Pivot, MateSeat::Axis) => &[
                reading(ReadPose::Plane, None),
                reading(ReadPose::Pivot, None),
            ],
            _ => &[],
        };
        candidates
            .iter()
            .copied()
            .filter(|reading| reading.seat().selection_kind(entity).is_some())
            .collect()
    }

    /// The pose definition this reading puts `read` in.
    fn def(self, read: Operand) -> pose::PoseDef<Operand, Formula> {
        match self.pose {
            ReadPose::Plane => pose::PoseDef::Plane { face: read },
            ReadPose::Axis | ReadPose::Line => pose::PoseDef::Axis { of: read },
            ReadPose::Point => pose::PoseDef::Point { of: read },
            ReadPose::Pivot => pose::PoseDef::Pivot { of: read },
        }
    }

    /// What the reading takes of the entity; `None` for a role its pose
    /// does not offer, and for a flag's line, which only the face beside it
    /// gives a direction ([`Gives::Beside`]).
    fn gives(self) -> Option<Gives> {
        match (self.pose, self.role) {
            (ReadPose::Plane, None) => Some(Gives::Plane),
            (ReadPose::Axis, None) => Some(Gives::Axis),
            (ReadPose::Point, None) => Some(Gives::Point),
            (ReadPose::Pivot, None) => Some(Gives::Pivot),
            (ReadPose::Pivot, Some(pose::PoseRole::Axis)) => Some(Gives::Axis),
            (ReadPose::Pivot, Some(pose::PoseRole::Point)) => Some(Gives::Point),
            (ReadPose::Line, None) => None,
            (ReadPose::Plane, Some(pose::PoseRole::Normal))
            | (ReadPose::Axis, Some(pose::PoseRole::Direction)) => Some(Gives::Direction),
            (_, Some(_)) => None,
        }
    }

    /// The seat the pose's one read sits at, as the kernel states it.
    fn seat(self) -> SlotKind {
        match self.def(Operand::Var(VarId::WORLD)).reads().first() {
            Some(&(_, _, _, seat)) => seat,
            None => unreachable!("each of these poses reads one entity"),
        }
    }

    /// **`read` as this reading's side**: the pose itself, or a
    /// direction read through its role.
    fn side(self, read: Operand) -> RoleRead<Operand> {
        RoleRead {
            read: Operand::Pose(Box::new(self.def(read))),
            role: self.role,
        }
    }
}

/// **The entity a pose read off one entity reads**, `None` for a pose
/// read any other way.
fn entity_read(side: &RoleRead<Operand>) -> Option<&Operand> {
    let Operand::Pose(def) = &side.read else {
        return None;
    };
    match &**def {
        pose::PoseDef::Plane { face: read }
        | pose::PoseDef::Axis { of: read }
        | pose::PoseDef::Point { of: read }
        | pose::PoseDef::Pivot { of: read } => Some(read),
        _ => None,
    }
}

/// **The side of a mate of `kind` its seats' `reads` make**, in the order
/// of its seats: the one read itself, or, of two, a frame through an axis
/// and a point, a flag off a face and its edge or of a plane cut by a
/// second, and a pivot off a face and its corner. The inverse is
/// [`parts_of`].
fn composed(kind: VarKind, reads: Vec<RoleRead<Operand>>) -> RoleRead<Operand> {
    let entity = |read: &RoleRead<Operand>| {
        entity_read(read).cloned().unwrap_or_else(|| {
            unreachable!("a flag's and a pivot's seats each read one entity ([`parts_of`])")
        })
    };
    let mut reads = reads.into_iter();
    let (first, second) = match (reads.next(), reads.next(), reads.next()) {
        (Some(one), None, None) => return one,
        (Some(first), Some(second), None) => (first, second),
        _ => unreachable!("a side reads one pick a seat, of one or two seats"),
    };
    let def = match kind {
        VarKind::Flag if reads_a_plane(&second) => pose::PoseDef::Cut {
            pose: first,
            by: second,
        },
        VarKind::Flag => pose::PoseDef::Flag {
            face: entity(&first),
            edge: entity(&second),
        },
        VarKind::Pivot => pose::PoseDef::PivotAt {
            face: entity(&first),
            vertex: entity(&second),
        },
        _ => pose::PoseDef::Through {
            axis: first,
            point: second,
        },
    };
    RoleRead::plain(Operand::Pose(Box::new(def)))
}

/// Whether `side` is a face read as its plane.
fn reads_a_plane(side: &RoleRead<Operand>) -> bool {
    side.role.is_none()
        && matches!(&side.read, Operand::Pose(def) if matches!(**def, pose::PoseDef::Plane { .. }))
}

/// **What each seat of a side built as `def` reads**, where `def` is the
/// editor's own form for a kind of more than one seat ([`composed`]);
/// `None` for any other.
fn parts_of(
    doc: &Doc<ProfileProgram>,
    def: &pose::PoseDef<Operand, Formula>,
) -> Option<Vec<(RoleRead<Operand>, MateSeat)>> {
    let read = |def| RoleRead::plain(Operand::Pose(Box::new(def)));
    let plane = |face: &Operand| read(pose::PoseDef::Plane { face: face.clone() });
    Some(match def {
        pose::PoseDef::Through { axis, point } => vec![
            (axis.clone(), MateSeat::Axis),
            (point.clone(), MateSeat::Point),
        ],
        pose::PoseDef::Flag { face, edge } => vec![
            (plane(face), MateSeat::Plane),
            (
                read(pose::PoseDef::Axis { of: edge.clone() }),
                MateSeat::Line,
            ),
        ],
        pose::PoseDef::Cut { pose: cut, by } => {
            let written = |side: &RoleRead<Operand>| RoleRead {
                read: written_side(doc, &side.read),
                role: side.role,
            };
            let (cut, by) = (written(cut), written(by));
            if !reads_a_plane(&cut) || !reads_a_plane(&by) {
                return None;
            }
            vec![(cut, MateSeat::Plane), (by, MateSeat::Line)]
        }
        pose::PoseDef::Pivot { of } => vec![(
            read(pose::PoseDef::Pivot { of: of.clone() }),
            MateSeat::Axis,
        )],
        pose::PoseDef::PivotAt { face, vertex } => vec![
            (plane(face), MateSeat::Axis),
            (
                read(pose::PoseDef::Point { of: vertex.clone() }),
                MateSeat::Point,
            ),
        ],
        _ => return None,
    })
}

/// `pose` turned round: its [`pose::PoseDef::Flip`].
fn turned(pose: Operand) -> Operand {
    Operand::Pose(Box::new(pose::PoseDef::Flip {
        pose: pose::RoleRead::plain(pose),
    }))
}

/// **A frame's side turned over the other way** (DESIGN
/// `[placement.mates]`: a frame turned over is a `Flip` on its side): a
/// plain flip taken off, or one put on.
fn toggled(side: Operand) -> Operand {
    match side {
        Operand::Pose(def) => match *def {
            pose::PoseDef::Flip {
                pose: pose::RoleRead { read, role: None },
            } => read,
            other => turned(Operand::Pose(Box::new(other))),
        },
        other => turned(other),
    }
}

/// **A datum's own side of a mate of `kind`** (D10 `[placement.datums]`):
/// its frame's xy plane, z axis or origin, or the frame itself; `None`
/// for a direction, a flag or a pivot, which its frame offers no role of.
fn datum_side(datum: RecipeNodeId, kind: VarKind) -> Option<RoleRead<Operand>> {
    let own = Operand::Output {
        node: datum,
        port: 0,
    };
    Some(RoleRead {
        read: own,
        role: datum_role(kind)?,
    })
}

/// **The role of a datum's frame a mate of `kind` reads** — the one map
/// from a row's kind to a datum's side: a plane its xy plane, an axis
/// its z axis, a point its origin, a frame the frame itself (`Some(None)`);
/// `None` for a direction, a flag or a pivot, which its frame offers no
/// role of.
fn datum_role(kind: VarKind) -> Option<Option<pose::PoseRole>> {
    match kind {
        VarKind::Plane => Some(Some(pose::PoseRole::Xy)),
        VarKind::Axis => Some(Some(pose::PoseRole::Z)),
        VarKind::Point => Some(Some(pose::PoseRole::Origin)),
        VarKind::Frame => Some(None),
        _ => None,
    }
}

/// **A datum's side of a mate of `kind`, as the editor's line says it**:
/// the role's own words ([`pose::PoseRole::label`]), or its frame.
fn datum_side_said(kind: VarKind) -> String {
    match datum_role(kind) {
        Some(Some(role)) => format!("the datum's {}", role.label()),
        Some(None) => "the datum's frame".to_owned(),
        None => "no role of the datum's".to_owned(),
    }
}

/// [`toggled`] of a frame's side, as a mate holds it: a frame is read
/// through no role.
fn turned_over(side: RoleRead<Operand>) -> RoleRead<Operand> {
    RoleRead {
        read: toggled(side.read),
        role: side.role,
    }
}

/// **The role a mate of `kind`'s far side is slid along by its
/// offset**: a plane's normal, a flag's plane, for that plane's normal, a
/// pivot's axis, a frame's `z`; `None` for a kind whose far side no slide along its own
/// direction moves in a way its equation reads — an axis slid along itself is the same axis, and a
/// point and a direction have no direction of their own to stand off
/// along. A number the kind's own equation fixes is a construction on
/// the target, never a value (DESIGN `[placement.mates]`), so this is
/// the one way such a row stands its copy off its target.
#[must_use]
pub fn offset_role(kind: VarKind) -> Option<pose::PoseRole> {
    match kind {
        VarKind::Plane => Some(pose::PoseRole::Normal),
        VarKind::Flag => Some(pose::PoseRole::Plane),
        VarKind::Pivot => Some(pose::PoseRole::Axis),
        VarKind::Frame => Some(pose::PoseRole::Z),
        _ => None,
    }
}

/// **The direction a side read off `face` ([`face_pose`]) is stood off
/// along by `role`** ([`offset_role`]): a flag's plane has no direction of
/// its own to name, so it is the normal of the plane the flag is read off.
/// `None` where that is read through nothing that can be named in one
/// step: a flag that is a variable, or one cut from another variable's
/// plane.
fn outward(face: &Operand, role: pose::PoseRole) -> Option<RoleRead<Operand>> {
    if role != pose::PoseRole::Plane {
        return Some(RoleRead::through(face.clone(), role));
    }
    let Operand::Pose(def) = face else {
        return None;
    };
    match &**def {
        pose::PoseDef::Flag { face, .. } => Some(RoleRead::through(
            plane_of(face.clone()),
            pose::PoseRole::Normal,
        )),
        pose::PoseDef::Cut { pose: plane, .. } => stands_off_along(plane, pose::PoseRole::Normal),
        _ => None,
    }
}

/// **The direction `side` is stood off along by `role`**, every plain flip
/// and slide on it seen past ([`outward`]): a frame's coordinate plane's
/// own normal axis, a flag's plane's normal. `None` where it has none that
/// can be named.
fn stands_off_along(side: &RoleRead<Operand>, role: pose::PoseRole) -> Option<RoleRead<Operand>> {
    match side.role {
        None => outward(face_pose(&side.read), role),
        Some(pose::PoseRole::Plane) => outward(face_pose(&side.read), pose::PoseRole::Plane),
        Some(plane) => Some(RoleRead::through(side.read.clone(), plane.normal_axis()?)),
    }
}

/// **`side` stood off by `by`**: one slide ([`pose::PoseDef::Slide`])
/// along the outward `role` of the pose the side is read off
/// ([`face_pose`]: a face's own plane, a frame through its picks),
/// never along the side's own `role`, so the offset runs out of the face
/// however the side is spelled: a plain flip it carries (a frame turned
/// over; a sensed mate's side carries none) stays outermost, and a slide
/// written elsewhere (the API's slide along another read's direction)
/// stays beneath, as written. The editor's slide is one layer: one
/// `side` already carries ([`side_offset`]) is replaced, never stacked.
#[must_use]
pub fn offset_side(side: Operand, role: pose::PoseRole, by: Formula) -> Operand {
    fn wrap(side: Operand, role: pose::PoseRole, by: Formula) -> Operand {
        match side {
            Operand::Pose(def) => match *def {
                pose::PoseDef::Flip {
                    pose: pose::RoleRead { read, role: None },
                } => turned(wrap(read, role, by)),
                other => slid(Operand::Pose(Box::new(other)), role, by),
            },
            other => slid(other, role, by),
        }
    }
    wrap(side_offset(&side, role).0, role, by)
}

/// **[`offset_side`] of a side read through a role**: a plain side as
/// [`offset_side`] stands it off; a frame's coordinate plane slid along
/// the frame's own axis normal to it ([`pose::PoseRole::normal_axis`]),
/// as a face stands off along its outward normal; any other role is
/// kept, since no slide along it is an offset. The inverse is
/// [`read_offset`].
fn offset_read(side: RoleRead<Operand>, role: pose::PoseRole, by: Formula) -> RoleRead<Operand> {
    match (side.role, stands_off_along(&side, role)) {
        (None, _) => RoleRead::plain(offset_side(side.read, role, by)),
        (Some(_), Some(along)) => RoleRead::plain(Operand::Pose(Box::new(pose::PoseDef::Slide {
            pose: side,
            along,
            by,
        }))),
        (Some(_), None) => side,
    }
}

/// **`side` with the editor's offset taken off, and the offset**: the
/// inverse of [`offset_read`]. A frame's coordinate plane slid along its
/// own normal axis is the editor's; any other side is read by
/// [`side_offset`]. `side` is read as written.
#[must_use]
pub fn read_offset(
    side: &RoleRead<Operand>,
    role: pose::PoseRole,
) -> (RoleRead<Operand>, Option<Formula>) {
    if side.role.is_some() {
        return (side.clone(), None);
    }
    if let Operand::Pose(def) = &side.read
        && let pose::PoseDef::Slide {
            pose: plane,
            along,
            by,
        } = &**def
        && role == pose::PoseRole::Normal
        && plane.role.is_some()
        && stands_off_along(plane, role).as_ref() == Some(along)
    {
        return (plane.clone(), Some(by.clone()));
    }
    let (unslid, by) = side_offset(&side.read, role);
    (RoleRead::plain(unslid), by)
}

/// `pose` slid `by` along the outward `role` of the pose it is read off;
/// `pose` itself where that has none ([`outward`]), which is offered no
/// offset ([`MateRow::offset_role`]).
fn slid(pose: Operand, role: pose::PoseRole, by: Formula) -> Operand {
    let Some(along) = outward(face_pose(&pose), role) else {
        return pose;
    };
    Operand::Pose(Box::new(pose::PoseDef::Slide {
        pose: pose::RoleRead::plain(pose),
        along,
        by,
    }))
}

/// **The pose `side` is read off**: `side` with every plain flip and
/// every slide it is built by taken off — a face's plane, whose normal
/// is the face's outward one, or a frame through its picks.
#[must_use]
pub fn face_pose(side: &Operand) -> &Operand {
    let mut at = side;
    while let Operand::Pose(def) = at {
        match &**def {
            pose::PoseDef::Flip {
                pose: pose::RoleRead { read, role: None },
            }
            | pose::PoseDef::Slide {
                pose: pose::RoleRead { read, role: None },
                ..
            } => at = read,
            _ => break,
        }
    }
    at
}

/// **`side` with the editor's offset taken off, and the offset**: the
/// inverse of [`offset_side`] — the slide outermost but for a plain
/// flip, along the outward `role` of the pose the side is read off
/// ([`face_pose`]). Any other slide (along a flipped plane's normal, or
/// another role) is not the editor's: no offset, and the side as
/// written. `side` is read as written, an anonymous pose as its
/// definition ([`written_side`]).
#[must_use]
pub fn side_offset(side: &Operand, role: pose::PoseRole) -> (Operand, Option<Formula>) {
    let unslid = |side: &Operand| match side {
        Operand::Pose(def) => match &**def {
            pose::PoseDef::Slide {
                pose: pose::RoleRead { read, role: None },
                along,
                by,
            } if Some(along) == outward(face_pose(read), role).as_ref() => {
                Some((read.clone(), by.clone()))
            }
            _ => None,
        },
        _ => None,
    };
    let found = match side {
        Operand::Pose(def) => match &**def {
            pose::PoseDef::Flip {
                pose: pose::RoleRead { read, role: None },
            } => unslid(read).map(|(inner, by)| (turned(inner), by)),
            _ => unslid(side),
        },
        _ => None,
    };
    match found {
        Some((side, by)) => (side, Some(by)),
        None => (side.clone(), None),
    }
}

/// **`side` as written** in `doc`: an anonymous pose variable as its
/// definition, each read within written the same way and each scalar as
/// the formula it was written as ([`Doc::written_operand`]) — the form
/// [`side_offset`] reads.
#[must_use]
pub fn written_side(doc: &Doc<ProfileProgram>, side: &Operand) -> Operand {
    match side {
        Operand::Var(var) => doc.written_operand(*var),
        other => other.clone(),
    }
}

/// `mate` with each side as written ([`written_side`]).
pub(crate) fn as_mating(doc: &Doc<ProfileProgram>, mate: &Mate<Formula>) -> Mating {
    let side = |side: &RoleRead<Operand>| RoleRead {
        read: written_side(doc, &side.read),
        role: side.role,
    };
    Mating::from(Mate {
        on: side(&mate.on),
        to: side(&mate.to),
        sensed: mate.sensed,
    })
}

/// **The entity kinds a mate of `kind` reads**, at any of its seats, in
/// the order a reader lists them.
#[must_use]
pub fn reads(kind: VarKind) -> Vec<EntityKind> {
    [EntityKind::Face, EntityKind::Edge, EntityKind::Vertex]
        .into_iter()
        .filter(|&entity| {
            MateSeat::of(kind)
                .iter()
                .any(|&seat| MateReading::of(kind, seat, entity).is_some())
        })
        .collect()
}

/// **The two senses a mate of `kind` may be read in**, as the editor
/// words them, the default first, each with whether it turns `to` round:
/// a plane, an axis, a pivot or a direction mate's sense
/// ([`editor_core::MateSense::Opposed`] where turned), and a flag or a
/// frame turned over, a flip on its `to` (DESIGN `[placement.mates]`); `None` for a
/// kind with no sense (a point, [`pose::PoseAdmits::Sensed`]).
///
/// A plane opens `opposed`, two faces resting together, and `flush`
/// lays them level, normals the same way; so does a flag, whose faces
/// would else stand one part inside the other. An axis, a pivot and a
/// direction open `same`, the two running one way, but a pivot read at a
/// flat face on each side, which sets the two against each other
/// ([`MateRow::flip`]); and a frame
/// opens `same`, its axes on the target's: turned, an edge mated to an
/// edge would stand its copy upside down.
#[must_use]
pub fn senses(kind: VarKind) -> Option<[(&'static str, bool); 2]> {
    if !pose::PoseAdmits::Sensed.kinds().contains(&kind) {
        return None;
    }
    let (same, opposed) = (MateSense::Same, MateSense::Opposed);
    Some(match kind {
        VarKind::Plane | VarKind::Flag => [
            (opposed.said_of(VarKind::Plane), true),
            (same.said_of(VarKind::Plane), false),
        ],
        VarKind::Frame => [("same", false), ("turned over", true)],
        _ => [(same.said_of(kind), false), (opposed.said_of(kind), true)],
    })
}

/// **What a sense of [`senses`] does to the copy**, `turned` or not, for
/// its radio's hover.
pub(crate) fn sense_does(kind: VarKind, turned: bool) -> &'static str {
    match (kind, turned) {
        (VarKind::Plane | VarKind::Flag, true) => {
            "Rests one face against the other: for parts that touch."
        }
        (VarKind::Plane | VarKind::Flag, false) => "Lays the two faces level, facing the same way.",
        (VarKind::Frame, false) => "Stands the copy the same way up as what it is mated to.",
        (VarKind::Frame, true) => "Turns the copy upside down against what it is mated to.",
        (_, false) => "Points the two the same way.",
        (_, true) => "Points the two opposite ways, which turns the copy end for end.",
    }
}

/// Whether a mate of `kind` opens turned round: its default sense.
fn opens_turned(kind: VarKind) -> bool {
    senses(kind).is_some_and(|[(_, turned), _]| turned)
}

/// The entity kinds `kinds`, said as a list: `a face, an edge or a
/// vertex`.
pub(crate) fn said_entities(kinds: &[EntityKind]) -> String {
    let word = |kind: &EntityKind| match kind {
        EntityKind::Edge => "an edge",
        EntityKind::Vertex => "a vertex",
        EntityKind::Body => "a body",
        EntityKind::Face => "a face",
    };
    match kinds {
        [] => "nothing".to_owned(),
        [one] => word(one).to_owned(),
        [init @ .., last] => format!(
            "{} or {}",
            init.iter().map(word).collect::<Vec<_>>().join(", "),
            word(last)
        ),
    }
}

/// **What is picked on one part for a side of a mate of `kind`**, said
/// whole: one entity, or the two a flag or a pivot is picked by.
fn picks_said(kind: VarKind) -> String {
    match kind {
        VarKind::Flag => "a flat face and then an edge of it or a second flat face".to_owned(),
        VarKind::Pivot => "a round edge, or a flat face and then its corner".to_owned(),
        _ => said_entities(&reads(kind)),
    }
}

/// **A seat of a mate's side**: the one entity a plane, an axis, a
/// point or a direction is read off, or one of the two a flag, a pivot or
/// a frame is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MateSeat {
    /// The one seat of a one-pick kind.
    One,
    /// A frame's axis: an edge. A pivot's: a flat face, whose normal it
    /// is, or a rim, a cone or a ring, which gives its point too.
    Axis,
    /// A frame's or a pivot's point: a vertex.
    Point,
    /// A flag's plane: a flat face.
    Plane,
    /// A flag's line: an edge of that face, or a second flat face, which
    /// cuts it there.
    Line,
}

impl MateSeat {
    /// The seats a side of a mate of `kind` has. A pivot's side whose axis
    /// gives its point too has that one alone ([`MateSideView::seats`]).
    #[must_use]
    pub fn of(kind: VarKind) -> &'static [Self] {
        match kind {
            VarKind::Frame | VarKind::Pivot => &[Self::Axis, Self::Point],
            VarKind::Flag => &[Self::Plane, Self::Line],
            _ => &[Self::One],
        }
    }

    /// The seat a pick of `entity` fills on a side of a mate of `kind`
    /// given nothing yet: a frame's or a pivot's point for a vertex, its
    /// axis for anything else; a flag's plane for a face, its line for
    /// anything else; the one seat otherwise.
    #[must_use]
    pub fn filled_by(kind: VarKind, entity: EntityKind) -> Self {
        match (kind, entity) {
            (VarKind::Frame | VarKind::Pivot, EntityKind::Vertex) => Self::Point,
            (VarKind::Frame | VarKind::Pivot, _) => Self::Axis,
            (VarKind::Flag, EntityKind::Face) => Self::Plane,
            (VarKind::Flag, _) => Self::Line,
            _ => Self::One,
        }
    }

    /// The seat's word: `axis`, `point`, `plane`, `line`, or none for the
    /// one seat.
    #[must_use]
    pub fn name(self) -> Option<&'static str> {
        match self {
            Self::One => None,
            Self::Axis => Some("axis"),
            Self::Point => Some("point"),
            Self::Plane => Some("plane"),
            Self::Line => Some("line"),
        }
    }
}

/// **A seat as the panel's row says it** ([`PlacementEditor::seats`]).
#[derive(Debug, Clone, PartialEq)]
pub struct SeatSaid {
    /// The side it is on.
    pub side: MateSide,
    /// What the side reads there: a frame's `axis` or `point`, else the
    /// kind's own word ([`MATE_KINDS`]); `None` for a side said whole.
    pub word: Option<&'static str>,
    /// What it holds.
    pub holds: SeatHolds,
    /// The body it is on, where it reads entities of one body.
    pub body: Option<Sentence>,
}

/// **What a [`SeatSaid`] holds**.
#[derive(Debug, Clone, PartialEq)]
pub enum SeatHolds {
    /// Nothing yet, and what fills it.
    Nothing(String),
    /// What it reads: its address, and what the picture lights for it
    /// while the row is focused, where it draws it — empty for a read with
    /// no entity to light (a variable, a form the panel has no words for),
    /// which the address alone says.
    This(Sentence, Vec<Paired>),
}

/// **What a pick at `seat` of a mate of `kind` is made on**, as an empty
/// seat asks for it: every entity kind the seat admits, by what its
/// readings there read of it ([`MateReading::admitted`]), a point's
/// corner first.
fn seat_asks(kind: VarKind, seat: MateSeat) -> String {
    match (kind, seat) {
        (VarKind::Flag, MateSeat::Line) => {
            return "pick an edge of it, or a second flat face to set level".to_owned();
        }
        (VarKind::Pivot, MateSeat::Axis) => {
            return "pick a round edge, a cone or a ring, or a flat face and then its corner"
                .to_owned();
        }
        (VarKind::Pivot, MateSeat::Point) => return "pick a corner of that face".to_owned(),
        _ => {}
    }
    let asks = |entity| {
        let poses: Vec<ReadPose> = MateReading::admitted(kind, seat, entity)
            .into_iter()
            .map(|reading| reading.pose)
            .collect();
        match (entity, poses.as_slice()) {
            (_, []) | (EntityKind::Body, _) => None,
            (EntityKind::Vertex, _) if seat == MateSeat::Point => {
                Some("a corner, or the joint on a round rim")
            }
            (EntityKind::Vertex, _) => Some("a corner"),
            (EntityKind::Edge, [ReadPose::Point]) => Some("a round edge"),
            (EntityKind::Edge, _) => Some("an edge"),
            (EntityKind::Face, [ReadPose::Point]) => Some("a face with a centre"),
            (EntityKind::Face, [ReadPose::Axis]) => Some("a round face"),
            (EntityKind::Face, [ReadPose::Plane]) => Some("a flat face"),
            (EntityKind::Face, _) => Some("a face"),
        }
    };
    let mut kinds = [EntityKind::Face, EntityKind::Edge, EntityKind::Vertex];
    if asks(EntityKind::Vertex).is_some() {
        kinds.reverse();
    }
    let all: Vec<&str> = kinds.into_iter().filter_map(asks).collect();
    match all.split_last() {
        None => String::new(),
        Some((only, [])) => format!("pick {only}"),
        Some((last, rest)) => format!("pick {} or {last}", rest.join(", ")),
    }
}

/// **What a mate of `kind` does to the two things it joins**, as the
/// kind's button says it on hover; `None` for a kind that is no mate's.
#[must_use]
pub fn kind_does(kind: VarKind) -> Option<&'static str> {
    Some(match kind {
        VarKind::Plane => {
            "faces flush, or face to face: the part still slides and turns in that plane"
        }
        VarKind::Axis => {
            "same axis, as a tube on a rod: the part still slides along it and turns about it"
        }
        VarKind::Point => "two points together, as a ball in a socket: the part still turns freely",
        VarKind::Direction => {
            "two directions lined up: the part still slides anywhere and turns about them"
        }
        VarKind::Flag => {
            "two faces together with a line of each on one line, as a block flush with a plate's edge: \
             the part still slides along that line. Pick each part's face, then an edge of it, or a \
             second face to set level with the other part's. Level faces look the same way: to stand \
             a part against a wall, pick edges"
        }
        VarKind::Pivot => {
            "same axis, and a point on it together, as a bolt in its hole: the part still turns \
             about it. Pick each part's rim, or a flat face and then a corner of it"
        }
        VarKind::Frame => {
            "same axis, and a point off it, as two tubes butted end to end: pick each end's rim, then a \
             corner of it, or the joint on a round one. Nothing is left to move; where the two face the same way, turn it over"
        }
        _ => return None,
    })
}

/// The role what `seat` of a mate of `kind` reads fills on the picture:
/// a point the second, any other read the first.
fn seat_pair(kind: VarKind, seat: MateSeat) -> PairRole {
    match (kind, seat) {
        (_, MateSeat::Point | MateSeat::Line) | (VarKind::Point, _) => PairRole::Second,
        _ => PairRole::First,
    }
}

/// **A side as the bundle wrote it, taken down to what the row's one sense
/// and one offset are put on**: what the side is written over from once
/// either changes, or its seats are picked again.
#[derive(Debug, Clone, PartialEq)]
pub struct Base {
    /// The side with the outermost plain flip taken off, for a kind whose
    /// sense is a flip on a side, and, of a `to`, the editor's offset
    /// ([`read_offset`]).
    side: RoleRead<Operand>,
    /// That offset.
    offset: Option<Formula>,
    /// Whether a flip was taken off.
    flipped: bool,
    /// Whether `side` still reads turned over: an odd count of flips inside
    /// its definition ([`editor_core::mate::flipped`]).
    turned: bool,
}

impl Base {
    /// `side` of a mate of `kind`, read in `doc`, its offset along `role`.
    fn of(
        doc: &Doc<ProfileProgram>,
        kind: VarKind,
        side: &RoleRead<Operand>,
        role: Option<pose::PoseRole>,
    ) -> Self {
        let as_flip = senses(kind).is_some() && !holds_sense(kind);
        let odd = match &side.read {
            Operand::Var(read) if as_flip => {
                let read = RoleRead {
                    read: *read,
                    role: side.role,
                };
                Some(editor_core::mate::flipped(doc, read))
            }
            _ => None,
        };
        let mut read = RoleRead {
            read: written_side(doc, &side.read),
            role: side.role,
        };
        let mut flipped = false;
        if let (true, None, Operand::Pose(def)) = (as_flip, read.role, &read.read)
            && let pose::PoseDef::Flip { pose: inner } = &**def
            && inner.role.is_none()
        {
            read = RoleRead::plain(written_side(doc, &inner.read));
            flipped = true;
        }
        let (side, offset) = match role {
            Some(role) => read_offset(&read, role),
            None => (read, None),
        };
        Self {
            side,
            offset,
            flipped,
            turned: odd.is_some_and(|odd| odd != flipped),
        }
    }

    /// Whether the side reads turned over as it was written.
    fn odd(&self) -> bool {
        self.flipped != self.turned
    }
}

/// **What a side of a mate row was given**, one thing at a time: the
/// side as the bundle wrote it, while no seat of it has been picked
/// again; the entities picked for it; or a datum picked whole. What it
/// was given is never rewritten for the row's kind: how a mate of a kind
/// reads it is derived ([`MateSideView`]).
///
/// Nothing a reader calls changes which of these a side is: the one
/// door that does is `PlacementEditor::apply`'s taking of a pick, a
/// gesture's.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum MateSideDraft {
    /// Nothing given yet.
    #[default]
    Empty,
    /// **The side as loaded from the bundle**, in its loaded sense.
    Written {
        /// The kind of the mate it was written in: a mate of this kind
        /// reads it as written.
        kind: VarKind,
        /// The side as written.
        read: RoleRead<Operand>,
        /// What the side is written over from once the row's sense or
        /// offset changes. Boxed: a written side is the widest a side is.
        base: Box<Base>,
        /// What the side reads, by its pose's own structure.
        reads: WrittenReads,
        /// The datum the side reads whole, as it is said: what a mate of
        /// another kind is given.
        datum: Option<(RecipeNodeId, SpokenNode)>,
    },
    /// **The entities given it**, in the order given: each a pick, or
    /// one kept as the bundle wrote it while another seat of the side
    /// was picked again.
    Given(Vec<SeatHold>),
    /// **A datum picked whole**, as it was said when picked: the side
    /// reads its frame through the role of the row's kind
    /// ([`datum_side`]).
    Datum(RecipeNodeId, SpokenNode),
}

/// **One entity a side was given**.
#[derive(Debug, Clone, PartialEq)]
pub enum SeatHold {
    /// A pick, and the kind and the seat it was given at: under another
    /// kind it is seated by what it is ([`MateSeat::filled_by`]).
    Picked(HeldPick<MatePick>, (VarKind, MateSeat)),
    /// A seat as the bundle wrote it: the read it sits in the side with,
    /// what that reads, and the kind and the seat it was written at,
    /// where it is read as written.
    Written(RoleRead<Operand>, SeatReads, (VarKind, MateSeat)),
}

impl SeatHold {
    /// **The one entity given**, by its kind; `None` for a seat written
    /// over anything else.
    fn entity(&self) -> Option<EntityKind> {
        match self {
            Self::Picked(held, _) => Some(held.pick().entity()),
            Self::Written(_, SeatReads::Entities(names, ..), _) => match &names[..] {
                [name] => self.written_entity().map(|_| name.kind),
                _ => None,
            },
            Self::Written(..) => None,
        }
    }

    /// The read naming the entity of a seat as written, inside the pose
    /// it is read as.
    fn written_entity(&self) -> Option<&Operand> {
        match self {
            Self::Written(read, ..) => entity_read(read),
            Self::Picked(..) => None,
        }
    }

    /// The one entity given, by name, and the drawn body it is on, where
    /// that is known.
    fn drawn(&self) -> Option<(&StableName, DrawnBody)> {
        match self {
            Self::Picked(held, _) => Some((held.pick().name(), held.pick().on())),
            Self::Written(_, SeatReads::Entities(names, SeatOn::Body(on), _), _) => {
                match &names[..] {
                    [name] => Some((name, *on)),
                    _ => None,
                }
            }
            Self::Written(..) => None,
        }
    }

    /// Whether it was given as a flag's line.
    fn is_a_flags_line(&self) -> bool {
        let (Self::Picked(_, given) | Self::Written(.., given)) = self;
        *given == (VarKind::Flag, MateSeat::Line)
    }

    /// The seat of a mate of `kind` it is at: the one it was given at in a
    /// mate of that kind, else the one its entity fills.
    fn seat_in(&self, kind: VarKind, entity: EntityKind) -> MateSeat {
        let (Self::Picked(_, (of, seat)) | Self::Written(.., (of, seat))) = self;
        if *of == kind {
            *seat
        } else {
            MateSeat::filled_by(kind, entity)
        }
    }

    /// **The read a mate names the entity by**, `on` or `to` as `side`
    /// says, with the site a pick is on; `None` for a family no
    /// evaluation finds the member of, and for no one entity.
    fn read_by(
        &self,
        doc: &Doc<ProfileProgram>,
        ev: Option<&Evaluation<f64>>,
        side: MateSide,
    ) -> Option<(Option<SitedRef>, Operand)> {
        match (self, side) {
            (Self::Picked(held, _), MateSide::On) => on_read(doc, ev, held.pick()),
            (Self::Picked(held, _), MateSide::To) => to_read(doc, ev, held.pick()),
            (Self::Written(..), _) => {
                return self.written_entity().map(|read| (None, read.clone()));
            }
        }
        .map(|(site, read)| (Some(site), read))
    }

    /// Whether the two were given the same entity, the same way.
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Picked(a, _), Self::Picked(b, _)) => a.pick() == b.pick(),
            (Self::Written(a, ..), Self::Written(b, ..)) => a == b,
            _ => false,
        }
    }
}

/// **The carriers a row's entities lie on**, as the landed evaluation
/// last held them: an entity with none here has none it is known by, as
/// while its body does not evaluate. Read again as each run lands
/// ([`PlacementEditor::reconcile`]), and kept from an earlier one only while
/// its body is still to be worked out ([`MateRow::read_carriers`]).
#[derive(Debug, Clone, Default)]
struct Carriers {
    on: Vec<(SeatHold, pose::Carrier)>,
    /// Of each rim that bounds one flat face, whether that face's outward
    /// normal runs with the rim's axis ([`pncad::select::edge_facing`]).
    facing: Vec<(SeatHold, bool)>,
}

/// The run's, not the row's: two rows given the same are one row,
/// whichever run each was last read off.
impl PartialEq for Carriers {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Carriers {
    fn of(&self, held: &SeatHold) -> Option<pose::Carrier> {
        self.on
            .iter()
            .find(|(each, _)| each.same(held))
            .map(|(_, carrier)| *carrier)
    }

    fn facing(&self, held: &SeatHold) -> Option<bool> {
        self.facing
            .iter()
            .find(|(each, _)| each.same(held))
            .map(|(_, with)| *with)
    }
}

/// Whether the flat face the round edge `name` of the drawn body `on`
/// bounds faces the way the edge's axis runs; `None` where it bounds none,
/// or two.
fn rim_faces(ev: &Evaluation<f64>, (name, on): (&StableName, DrawnBody)) -> Option<bool> {
    if name.kind != EntityKind::Edge {
        return None;
    }
    let at = crate::marks::named_at(ev, on)?;
    let normal = pncad::select::edge_facing(ev, at, name).ok()??;
    let axis = pncad::select::edge_frame(ev, at, name).ok()?.axis;
    Some(normal.dot(axis) > 0.0)
}

/// The carrier of the entity `name` names in the body `var` holds, or
/// why `ev` says none; `None` for a vertex or a body, which has none.
fn carrier_in(
    ev: &Evaluation<f64>,
    var: VarId,
    name: &StableName,
) -> Option<Result<pose::Carrier, pncad::select::InterrogateError>> {
    use pose::Carrier::{Curve, Surface};
    let carrier = match name.kind {
        // standing-read: admitted — `carrier_in` asks only what a mate's entity lies on, to say how
        // a kind reads it; where none is known the draft is held until it is, or, where the kind
        // reads it one way only, the placement the mate is committed into states its own refusal
        EntityKind::Face => pncad::select::face_carrier_kind(ev, var, name).map(Surface),
        EntityKind::Edge => pncad::select::edge_carrier_kind(ev, var, name).map(Curve),
        EntityKind::Vertex | EntityKind::Body => return None,
    };
    Some(carrier)
}

/// **The node whose failure leaves the body `read` selects in with no
/// value in `ev`**, where that is why its entity has no known carrier.
fn failed_under(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    read: &Operand,
) -> Option<RecipeNodeId> {
    use pncad::document::NodeStanding;
    let Operand::Select { body, names } = read else {
        return None;
    };
    let var = crate::world::read_var(doc, &body.read)?;
    match carrier_in(ev, var, names.first()?)?.err()? {
        pncad::select::InterrogateError::Standing(
            NodeStanding::Failed { node } | NodeStanding::Poisoned { through: node, .. },
        ) => Some(node),
        _ => None,
    }
}

/// **The carrier of the entity `read` selects**, on the body it reads
/// it in: a member of a family in that member, whose piece can lie on
/// another carrier than the rest of it. `None` for a vertex, which has
/// none, and where `ev` holds none there.
fn carrier_of(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    read: &Operand,
) -> Option<pose::Carrier> {
    let Operand::Select { body, names } = read else {
        return None;
    };
    let [name] = &names[..] else {
        return None;
    };
    let var = crate::world::read_var(doc, &body.read)?;
    let on = |name| carrier_in(ev, var, name)?.ok();
    let member = if body.is_indexed() {
        body.at
            .iter()
            .map(|index| {
                let index = doc.resolve(index).ok()?;
                let at = pncad::document::eval_count(&index, doc.nominal_env()).ok()?;
                u32::try_from(at).ok()
            })
            .collect::<Option<Vec<u32>>>()?
    } else if let Some(carrier) = on(name) {
        return Some(carrier);
    } else {
        // A family read plainly, by a member's own name: each member's.
        let (family, _) = doc.defined_by(var)?;
        let members = crate::world::members_of(doc, family)?;
        members
            .first()?
            .iter()
            .map(|&at| u32::try_from(at).ok())
            .collect::<Option<_>>()?
    };
    on(&pncad::select::family_entity(ev, var, &member, name)?)
}

/// **How a mate reads an entity it was given at one of its seats.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HowRead {
    /// As the bundle wrote it.
    AsWritten,
    /// As this pose.
    As(MateReading),
    /// One way or another by its carrier, which is not known: a direction,
    /// a face's normal or its axis.
    Unknown,
}

impl HowRead {
    /// What is taken of the entity; `None` for one read as written, whose
    /// read says it ([`SeatReads::pairs`]).
    fn gives(self) -> Option<Gives> {
        match self {
            Self::AsWritten => None,
            Self::As(reading) => reading.gives(),
            Self::Unknown => Some(Gives::Direction),
        }
    }
}

/// **A side of a mate row as its kind reads it**: what the side was
/// given, at the seats a mate of the row's kind has. Changing a row's
/// kind is as if the same things were picked again under the new one, so
/// this is the one place an entity is seated and its reading chosen,
/// picked or as written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MateSideView<'r> {
    given: &'r MateSideDraft,
    kind: VarKind,
    carriers: &'r Carriers,
}

impl<'r> MateSideView<'r> {
    /// What the side was given, whatever the row's kind.
    #[must_use]
    pub fn given(self) -> &'r MateSideDraft {
        self.given
    }

    /// The side as the bundle wrote it, and what it is written over from,
    /// where the row's kind reads it so.
    fn written(self) -> Option<(&'r RoleRead<Operand>, &'r Base)> {
        match self.given {
            MateSideDraft::Written {
                kind, read, base, ..
            } if *kind == self.kind => Some((read, base)),
            _ => None,
        }
    }

    /// Whether the side is read as the bundle wrote it.
    #[must_use]
    pub fn is_written(self) -> bool {
        self.written().is_some()
    }

    /// The datum the side was given, as it is said, where its frame is
    /// what a mate of the row's kind reads.
    fn datum_given(self) -> Option<(RecipeNodeId, &'r SpokenNode)> {
        match self.given {
            MateSideDraft::Datum(datum, said) => Some((*datum, said)),
            MateSideDraft::Written {
                datum: Some((datum, said)),
                ..
            } if !self.is_written() => Some((*datum, said)),
            _ => None,
        }
    }

    /// The datum the side was given, where its frame is what a mate of
    /// the row's kind reads: none for a side as written.
    #[must_use]
    pub fn datum(self) -> Option<RecipeNodeId> {
        self.datum_given().map(|(datum, _)| datum)
    }

    /// The entities given, in the order given.
    fn holds(self) -> &'r [SeatHold] {
        match self.given {
            MateSideDraft::Given(holds)
            | MateSideDraft::Written {
                reads: WrittenReads::Seats(holds),
                ..
            } if self.datum_given().is_none() => holds,
            _ => &[],
        }
    }

    /// **How the seat `held` fills reads it**, and that seat; `None`
    /// where the row's kind does not read it. The first of the readings
    /// its entity kind admits whose pose its carrier has.
    fn reading(self, held: &SeatHold) -> Option<(MateSeat, HowRead)> {
        if let SeatHold::Written(.., (kind, seat)) = held
            && *kind == self.kind
        {
            return Some((*seat, HowRead::AsWritten));
        }
        let shape = Shape {
            entity: held.entity()?,
            carrier: self.carriers.of(held),
        };
        let seat = held.seat_in(self.kind, shape.entity);
        shape.reading(self.kind, seat).map(|how| (seat, how))
    }

    /// **The seats the side has**: its kind's ([`MateSeat::of`]), but a
    /// pivot's point only beside a flat face, or once it is given. What else
    /// a pivot's axis is read off gives the point too, and while nothing is
    /// given it is not known which it will be.
    #[must_use]
    pub fn seats(self) -> &'static [MateSeat] {
        let whole = match self.pivot_axis() {
            Some(ReadPose::Pivot) => true,
            Some(_) => false,
            None => {
                self.kind == VarKind::Pivot
                    && self.filled(MateSeat::Axis).is_none()
                    && self.filled(MateSeat::Point).is_none()
            }
        };
        if whole {
            &[MateSeat::Axis]
        } else {
            MateSeat::of(self.kind)
        }
    }

    /// What a pivot's axis seat reads: a flat face's plane, for its normal,
    /// or a whole pivot. `None` for another kind, an empty seat and a side
    /// as written in no form of the editor's.
    fn pivot_axis(self) -> Option<ReadPose> {
        if self.kind != VarKind::Pivot {
            return None;
        }
        match self.filled(MateSeat::Axis)? {
            (_, HowRead::As(reading)) => Some(reading.pose),
            (SeatHold::Written(read, ..), HowRead::AsWritten) if reads_a_plane(read) => {
                Some(ReadPose::Plane)
            }
            (_, HowRead::AsWritten) => Some(ReadPose::Pivot),
            (_, HowRead::Unknown) => None,
        }
    }

    /// Whether the flat face a pivot's side is read at looks the way the
    /// side's axis runs: always, for a face read for its normal; as the rim
    /// has it, for the face it bounds.
    fn pivot_faces(self) -> Option<bool> {
        match self.pivot_axis()? {
            ReadPose::Plane => Some(true),
            _ => self.carriers.facing(self.seat(MateSeat::Axis)?),
        }
    }

    /// **The seat a click on `pick` fills**: the one its entity does
    /// ([`MateSeat::filled_by`]), but a flag's line for a second face,
    /// where the plane is held and the line is not, or is an edge the plane
    /// was refused beside (`misfit`), whose refusal asks for a face. Two
    /// faces refused beside each other may have the wrong one first, so a
    /// third starts the side again.
    fn takes(self, pick: &MatePick, misfit: bool) -> MateSeat {
        let own = MateSeat::filled_by(self.kind, pick.entity());
        let again = self
            .pick(MateSeat::Plane)
            .is_some_and(|held| held.pick() == pick);
        if own == MateSeat::Plane
            && !again
            && self.filled(MateSeat::Plane).is_some()
            && (self.filled(MateSeat::Line).is_none() || (misfit && self.line_is_an_edge()))
        {
            MateSeat::Line
        } else {
            own
        }
    }

    /// **Why the two entities a flag's or a pivot's side holds make no such
    /// pose together**, as the evaluator says it
    /// ([`pncad::select::entity_pose_beside`]); `None` where they make one,
    /// where the side is not two entities, and for a refusal that is not
    /// about the pair, which is the door's to say.
    fn none_beside(
        self,
        (ev, tol): (&Evaluation<f64>, Tol),
    ) -> Option<Box<pncad::document::NodeErrorKind>> {
        use pncad::document::NodeErrorKind as Why;
        let &[first, second] = self.seats() else {
            return None;
        };
        let drawn = |seat| {
            let (name, on) = self.seat(seat)?.drawn()?;
            Some((crate::marks::named_at(ev, on)?, name))
        };
        let read = [drawn(first)?, drawn(second)?];
        match pncad::select::entity_pose_beside(ev, read, self.kind, tol) {
            Ok(Err(why @ (Why::PoseRead { .. } | Why::PoseDegenerate { .. }))) => {
                Some(Box::new(why))
            }
            _ => None,
        }
    }

    /// Whether a flag's line is held as an edge.
    fn line_is_an_edge(self) -> bool {
        self.seat(MateSeat::Line)
            .is_some_and(|held| held.entity() == Some(EntityKind::Edge))
    }

    /// **What of the side stays as `seat` is filled**: what its other seats
    /// hold. A flag's line goes with the face it was given beside, and a
    /// rim that stands for a whole pivot with the corner picked in its
    /// place.
    fn kept_beside(self, seat: MateSeat) -> Vec<SeatHold> {
        let starts_over = (seat == MateSeat::Plane && self.filled(seat).is_some())
            || !self.seats().contains(&seat);
        if starts_over {
            return Vec::new();
        }
        self.seats()
            .iter()
            .filter(|&&other| other != seat)
            .filter_map(|&other| self.seat(other).cloned())
            .collect()
    }

    /// **What fills `seat`, and how it is read**: the last given of what
    /// the seat reads, a face given as a flag's line only where nothing
    /// else does, so of a flag's two faces another kind reads the one that
    /// rests.
    fn filled(self, seat: MateSeat) -> Option<(&'r SeatHold, HowRead)> {
        let fills = |lines: bool| {
            let given = self.holds().iter().rev();
            given
                .filter(|held| held.is_a_flags_line() == lines)
                .find_map(|held| match self.reading(held) {
                    Some((at, how)) if at == seat => Some((held, how)),
                    _ => None,
                })
        };
        fills(false).or_else(|| fills(true))
    }

    /// What a seat holds.
    #[must_use]
    pub fn seat(self, seat: MateSeat) -> Option<&'r SeatHold> {
        self.filled(seat).map(|(held, _)| held)
    }

    /// The pick a seat holds.
    #[must_use]
    pub fn pick(self, seat: MateSeat) -> Option<&'r HeldPick<MatePick>> {
        match self.seat(seat)? {
            SeatHold::Picked(held, _) => Some(held),
            SeatHold::Written(..) => None,
        }
    }

    /// **What the side was given that its kind does not read**, where the
    /// seat it would fill is empty for it: what the row's sentence names.
    fn unread(self) -> Vec<LetGo> {
        if self.is_written() {
            return Vec::new();
        }
        if self.datum_given().is_some() {
            return match datum_role(self.kind) {
                Some(_) => Vec::new(),
                None => vec![LetGo::Datum],
            };
        }
        if let MateSideDraft::Written {
            reads: WrittenReads::Whole(_),
            ..
        } = self.given
        {
            return vec![LetGo::AsWritten];
        }
        let empty = |seat| self.filled(seat).is_none();
        self.holds()
            .iter()
            .filter(|held| self.reading(held).is_none())
            .filter_map(|held| match held.entity() {
                Some(entity) => {
                    let seat = held.seat_in(self.kind, entity);
                    let carrier = self.carriers.of(held);
                    empty(seat).then_some(LetGo::Unread(Shape { entity, carrier }, seat))
                }
                None => MateSeat::of(self.kind)
                    .iter()
                    .all(|&seat| empty(seat))
                    .then_some(LetGo::AsWritten),
            })
            .collect()
    }

    /// **The seats nothing given fills**: none for a side as written, or
    /// a datum the kind reads a role of.
    fn empty_seats(self) -> Vec<MateSeat> {
        if self.is_written() || (self.datum().is_some() && datum_role(self.kind).is_some()) {
            return Vec::new();
        }
        self.seats()
            .iter()
            .copied()
            .filter(|&seat| self.filled(seat).is_none())
            .collect()
    }

    /// **The nodes the side reads, as they were said when given**: each
    /// pick's node, or the datum picked whole — what a deletion of one is
    /// said gone by.
    fn held_nodes(self) -> Vec<(RecipeNodeId, SpokenNode)> {
        if let Some((datum, said)) = self.datum_given() {
            return vec![(datum, said.clone())];
        }
        self.given
            .picks()
            .map(|held| (held.pick().node(), held.said().spoken(held.pick().node())))
            .collect()
    }

    /// **The space the side reads**, whatever the kind makes of what it
    /// was given: the one it was written in, the one the first body given
    /// (`read` a pick's read) is in, or the one the datum's frame is in;
    /// `None` while it was given nothing.
    fn space(
        self,
        doc: &Doc<ProfileProgram>,
        read: impl FnOnce(&MatePick) -> Option<Operand>,
    ) -> Option<VarId> {
        match self.given {
            MateSideDraft::Written { read, .. } => doc.operand_space(&read.read),
            MateSideDraft::Given(holds) => match holds.first()? {
                SeatHold::Picked(held, _) => doc.operand_space(&read(held.pick())?),
                SeatHold::Written(written, ..) => doc.operand_space(&written.read),
            },
            MateSideDraft::Datum(datum, _) => doc.node_space(*datum),
            MateSideDraft::Empty => None,
        }
    }
}

/// **Something a side was given that the row's kind does not read**, as
/// [`PlacementEditor::let_go`] says it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LetGo {
    /// An entity the seat it is at does not read.
    Unread(Shape, MateSeat),
    /// A datum, whose frame has no role of the kind.
    Datum,
    /// A read the bundle wrote that is no one entity the editor can read
    /// again: a variable, or a pose built of others.
    AsWritten,
}

/// **An entity as a pose's read meets it**: its kind, and its carrier
/// where it is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Shape {
    entity: EntityKind,
    carrier: Option<pose::Carrier>,
}

impl Shape {
    /// **How `seat` of a mate of `kind` reads the entity**: the first of
    /// the readings its entity kind admits whose pose its carrier has
    /// ([`pose::Carrier::has`]); `None` where none does. Where the
    /// carrier is not known, the one reading there is, or none told yet.
    fn reading(self, kind: VarKind, seat: MateSeat) -> Option<HowRead> {
        let admitted = MateReading::admitted(kind, seat, self.entity);
        match (self.carrier, &admitted[..]) {
            (None, [_, _, ..]) => Some(HowRead::Unknown),
            (None, readings) => readings.first().copied().map(HowRead::As),
            (Some(carrier), readings) => readings
                .iter()
                .find(|reading| carrier.has(reading.pose.kind()))
                .copied()
                .map(HowRead::As),
        }
    }

    /// The entity in a person's words: an adjective for its carrier,
    /// where it is known, and its noun. One word covers carriers every
    /// pose reads alike, so what is said of the word holds for each.
    fn words(self) -> (Option<&'static str>, &'static str) {
        use pncad::geom::{CurveKind as C, SurfaceKind as S};
        let adjective = self.carrier.map(|carrier| match carrier {
            pose::Carrier::Surface(kind) => match kind {
                S::Plane => "flat",
                S::Cylinder => "cylindrical",
                S::Cone => "conical",
                S::Sphere => "spherical",
                S::Torus | S::Spindle => "ring-shaped",
                S::Nurbs | S::Approx => "freeform",
            },
            pose::Carrier::Curve(kind) => match kind {
                C::Line => "straight",
                C::Circle => "round",
                C::Ellipse => "elliptical",
                C::Spiric | C::Nurbs | C::Periodic => "freeform",
            },
        });
        let noun = match self.entity {
            EntityKind::Face => "face",
            EntityKind::Edge => "edge",
            EntityKind::Vertex => "vertex",
            EntityKind::Body => "body",
        };
        (adjective, noun)
    }

    /// [`Self::words`], as one phrase.
    fn said(self) -> String {
        match self.words() {
            (Some(adjective), noun) => format!("{adjective} {noun}"),
            (None, noun) => noun.to_owned(),
        }
    }

    /// Every shape a pick can have, its carrier known.
    fn all() -> impl Iterator<Item = Self> {
        use pncad::geom::{CurveKind, SurfaceKind};
        let shape = |entity, carrier| Self { entity, carrier };
        SurfaceKind::ALL
            .into_iter()
            .map(move |kind| shape(EntityKind::Face, Some(pose::Carrier::Surface(kind))))
            .chain(
                CurveKind::ALL
                    .into_iter()
                    .map(move |kind| shape(EntityKind::Edge, Some(pose::Carrier::Curve(kind)))),
            )
            .chain([shape(EntityKind::Vertex, None)])
    }
}

/// `items` as a list ending in `last`: `a, b or c`.
fn listed(items: &[&str], last: &str) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [init @ .., end] => format!("{} {last} {end}", init.join(", ")),
    }
}

/// **What `seat` of a mate of `kind` reads, to pick**: `a flat face`,
/// `a straight or round edge`, the words of every [`Shape`] it reads.
fn pickable(kind: VarKind, seat: MateSeat) -> String {
    let mut nouns: Vec<(&str, Vec<&str>)> = Vec::new();
    for shape in Shape::all().filter(|shape| shape.reading(kind, seat).is_some()) {
        let (adjective, noun) = shape.words();
        let at = nouns.iter().position(|(held, _)| *held == noun);
        let at = at.unwrap_or_else(|| {
            nouns.push((noun, Vec::new()));
            nouns.len() - 1
        });
        let adjectives = &mut nouns[at].1;
        if let Some(adjective) = adjective
            && !adjectives.contains(&adjective)
        {
            adjectives.push(adjective);
        }
    }
    let phrases: Vec<String> = nouns
        .iter()
        .map(|(noun, adjectives)| match &adjectives[..] {
            [] => format!("a {noun}"),
            adjectives => format!("a {} {noun}", listed(adjectives, "or")),
        })
        .collect();
    phrases.join(", or ")
}

/// `a` or `an`, whichever `word` takes.
fn article(word: &str) -> &'static str {
    if word.starts_with(['a', 'e', 'i', 'o', 'u']) {
        "an"
    } else {
        "a"
    }
}

/// **The sentence [`PlacementEditor::let_go`] says** of a mate of
/// `kind`: `waiting` is each side that waits, with what it was given and
/// does not read. What to pick is its empty seats' to say ([`seat_asks`]).
fn said_let_go(kind: VarKind, waiting: &[(MateSide, Vec<LetGo>)]) -> String {
    let word = kind.to_string();
    let article = article(&word);
    let said = |let_go: &LetGo| match let_go {
        LetGo::Unread(shape, _) => Some(shape.said()),
        LetGo::Datum => Some("datum".to_owned()),
        LetGo::AsWritten => None,
    };
    let unread: Vec<(MateSide, Vec<String>)> = waiting
        .iter()
        .map(|(side, let_go)| (*side, let_go.iter().filter_map(said).collect()))
        .filter(|(_, words): &(_, Vec<String>)| !words.is_empty())
        .collect();
    let mut clauses = Vec::new();
    match &unread[..] {
        [] => {}
        [(_, on), (_, to)] if on == to => {
            let words: Vec<String> = on
                .iter()
                .map(|word| format!("the two {}", plural(word)))
                .collect();
            clauses.push(format!(
                "{article} {word} mate cannot read {} it held",
                words.join(" and ")
            ));
        }
        sides => {
            let sides: Vec<String> = sides
                .iter()
                .map(|(side, words)| {
                    let words: Vec<String> =
                        words.iter().map(|word| format!("the {word}")).collect();
                    format!("{} `{}` held", words.join(" and "), side.name())
                })
                .collect();
            clauses.push(format!(
                "{article} {word} mate cannot read {}",
                sides.join(" or ")
            ));
        }
    }
    let written: Vec<String> = waiting
        .iter()
        .filter(|(_, let_go)| let_go.contains(&LetGo::AsWritten))
        .map(|(side, ..)| format!("`{}`", side.name()))
        .collect();
    if !written.is_empty() {
        clauses.push(format!(
            "what {} held as written does not carry over to {article} {word} mate",
            written.join(" and ")
        ));
    }
    clauses.join("; ")
}

/// The plural of a [`Shape`]'s words, or of a datum.
fn plural(word: &str) -> String {
    match word.strip_suffix("vertex") {
        Some(head) => format!("{head}vertices"),
        None => format!("{word}s"),
    }
}

/// **What a side as written reads**: each seat's read, where the side
/// is the editor's own form for its kind (one seat's pose, or a
/// frame's `Through` of an axis and a point, under the sense's flip and
/// the editor's offset); else the side whole.
#[derive(Debug, Clone, PartialEq)]
pub enum WrittenReads {
    /// One [`SeatHold::Written`] per seat, in [`MateSeat::of`]'s order.
    Seats(Vec<SeatHold>),
    /// The side read whole: a form no seat's read can be taken from.
    Whole(SeatReads),
}

/// **Where a written selection's names are read.**
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatOn {
    /// On the drawn body the document says.
    Body(DrawnBody),
    /// Through this variable, which no one drawn body is: a piece of a
    /// copy ([`crate::world::read_body`]).
    Read(VarId),
    /// Nowhere said: the body is written as no variable.
    Unsaid,
}

/// **What a read as written reads**, resolved against the document it
/// was loaded from and said by [`SeatReads::said`]: what the panel says
/// of a seat a mate holds as written.
#[derive(Debug, Clone, PartialEq)]
pub enum SeatReads {
    /// Entities selected, by name; where they were read; and what is
    /// taken of them.
    Entities(Vec<StableName>, SeatOn, Option<Gives>),
    /// A node, and the role its frame is read through; `None` for one
    /// read whole.
    Node(RecipeNodeId, Option<pose::PoseRole>),
    /// A variable read by id.
    Var(VarId),
    /// A pose built of other reads.
    Built(Built, Vec<SeatReads>),
    /// This role of what the read reads: a flag's line, a frame's plane.
    Role(pose::PoseRole, Box<SeatReads>),
    /// A read the panel has no words for.
    Unsaid,
}

/// **How a [`SeatReads::Built`] pose is built of its reads**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Built {
    /// `Through`: the frame through an axis and a point.
    Through,
    /// `Flag`: the flag of a face along its edge.
    Flag,
    /// `Cut`: a pose cut by one that crosses it.
    Cut,
    /// `PivotAt`: the pivot of a face at its vertex.
    PivotAt,
    /// `Slide`: a pose slid along a direction.
    Slid,
    /// `Spin`: a pose spun about an axis.
    Spun,
    /// `Flip`: a pose turned over.
    Turned,
}

impl SeatReads {
    /// **`side` as written in `doc`, resolved**: a pose by its own
    /// structure, a plane, an axis or a point as the entity it is read
    /// off; a selection's entities on the body it reads — `on` where
    /// that is the draft's own copy, else the body the selection's read
    /// is an output of. Each read keeps the pose and the role it is read
    /// as, which is what is taken of it.
    fn of(doc: &Doc<ProfileProgram>, side: &RoleRead<Operand>, on: Option<DrawnBody>) -> Self {
        Self::read(doc, &side.read, None, side.role, on)
    }

    /// [`Self::of`] `read` as `pose`, where it is what one is read off,
    /// through `role`.
    fn read(
        doc: &Doc<ProfileProgram>,
        read: &Operand,
        pose: Option<ReadPose>,
        role: Option<pose::PoseRole>,
        on: Option<DrawnBody>,
    ) -> Self {
        // A part of a frame through an axis and a point, or of a cut, gives
        // what it is read as. A part of any other construction, or of a frame read
        // through a role, gives nothing of its own: the pose is none of
        // theirs.
        let part = |read: &RoleRead<Operand>| Self::of(doc, read, on);
        let built = |built, a, b: Option<_>| {
            let parts = core::iter::once(a)
                .chain(b)
                .map(|read| part(read).ungiven());
            Self::Built(built, parts.collect())
        };
        match read {
            Operand::Var(var) => match (doc.defined_by(*var), doc.written_operand(*var)) {
                (Some((node, _)), _) => Self::Node(node, role),
                (None, Operand::Var(var)) => Self::Var(var).through(role),
                (None, written) => Self::read(doc, &written, pose, role, on),
            },
            Operand::Node(node) | Operand::Output { node, .. } => Self::Node(*node, role),
            // A selection as written reads its body by variable.
            Operand::Select { body, names } => {
                let at = match (on, &body.read) {
                    (Some(on), _) => SeatOn::Body(on),
                    (None, Operand::Var(var)) => {
                        crate::world::read_body(doc, *var).map_or(SeatOn::Read(*var), SeatOn::Body)
                    }
                    (None, _) => SeatOn::Unsaid,
                };
                let gives = pose.and_then(|pose| MateReading { pose, role }.gives());
                Self::Entities(names.clone(), at, gives)
            }
            Operand::Pose(def) => match &**def {
                pose::PoseDef::Plane { face: read } => {
                    Self::read(doc, read, Some(ReadPose::Plane), role, on)
                }
                pose::PoseDef::Axis { of: read } => {
                    Self::read(doc, read, Some(ReadPose::Axis), role, on)
                }
                pose::PoseDef::Point { of: read } => {
                    Self::read(doc, read, Some(ReadPose::Point), role, on)
                }
                pose::PoseDef::Pivot { of: read } => {
                    let rim = Self::read(doc, read, Some(ReadPose::Pivot), role, on);
                    match role {
                        Some(role) => Self::Role(role, Box::new(rim)),
                        None => rim,
                    }
                }
                pose::PoseDef::Flag { face, edge } => {
                    let part = |read, pose| Self::read(doc, read, Some(pose), None, on);
                    let parts = vec![part(face, ReadPose::Plane), part(edge, ReadPose::Line)];
                    Self::Built(Built::Flag, parts).through(role)
                }
                pose::PoseDef::PivotAt { face, vertex } => {
                    let part = |read, pose| Self::read(doc, read, Some(pose), None, on);
                    let parts = vec![part(face, ReadPose::Plane), part(vertex, ReadPose::Point)];
                    Self::Built(Built::PivotAt, parts).through(role)
                }
                pose::PoseDef::Cut { pose, by } => {
                    Self::Built(Built::Cut, vec![part(pose), part(by)]).through(role)
                }
                pose::PoseDef::Through { axis, point } => {
                    Self::Built(Built::Through, vec![part(axis), part(point)]).through(role)
                }
                pose::PoseDef::Slide { pose, along, .. } => {
                    built(Built::Slid, pose, Some(along)).through(role)
                }
                pose::PoseDef::Spin { pose, about, .. } => {
                    built(Built::Spun, pose, Some(about)).through(role)
                }
                pose::PoseDef::Flip { pose } => built(Built::Turned, pose, None).through(role),
                _ => Self::Unsaid,
            },
            Operand::Name(_) | Operand::Pick { .. } | Operand::Source(_) | Operand::Pose2(_) => {
                Self::Unsaid
            }
        }
    }

    /// The read through `role`: said as that role of it, and its parts then
    /// give nothing of their own.
    fn through(self, role: Option<pose::PoseRole>) -> Self {
        match role {
            Some(role) => Self::Role(role, Box::new(self.ungiven())),
            None => self,
        }
    }

    /// The read as a part of a pose that takes nothing of it alone.
    fn ungiven(self) -> Self {
        match self {
            Self::Entities(names, on, _) => Self::Entities(names, on, None),
            Self::Node(node, _) => Self::Node(node, None),
            Self::Built(built, parts) => {
                Self::Built(built, parts.into_iter().map(Self::ungiven).collect())
            }
            Self::Role(role, of) => Self::Role(role, Box::new(of.ungiven())),
            Self::Var(_) | Self::Unsaid => self,
        }
    }

    /// **What the picture lights for the read, in `role`**: each entity on
    /// its body and each datum, each giving what is taken of it; of a frame
    /// through an axis and a point, and of a cut, each in its own role.
    fn pairs(&self, role: PairRole, out: &mut Vec<Paired>) {
        match self {
            Self::Entities(names, SeatOn::Body(on), gives) => {
                out.extend(names.iter().map(|name| Paired {
                    role,
                    what: Referent::Entity(name.clone(), *on),
                    gives: gives.clone(),
                }));
            }
            Self::Node(node, through) => out.push(Paired {
                role,
                what: Referent::Datum(*node),
                gives: through.map(Gives::Role),
            }),
            Self::Built(built, parts) => {
                let from = out.len();
                for (at, part) in parts.iter().enumerate() {
                    let role = match (built, at) {
                        (Built::Through | Built::Flag | Built::Cut | Built::PivotAt, 1) => {
                            PairRole::Second
                        }
                        _ => role,
                    };
                    part.pairs(role, out);
                }
                let [first, second] = &mut out[from..] else {
                    return;
                };
                match built {
                    Built::Flag => second.beside(VarKind::Flag, first),
                    Built::PivotAt => second.beside(VarKind::Pivot, first),
                    // Two faces, each read as its plane.
                    Built::Cut if [&first.gives, &second.gives] == [&Some(Gives::Plane); 2] => {
                        second.beside(VarKind::Flag, first);
                    }
                    _ => {}
                }
            }
            Self::Role(_, of) => of.pairs(role, out),
            Self::Entities(_, SeatOn::Read(_) | SeatOn::Unsaid, _)
            | Self::Var(_)
            | Self::Unsaid => {}
        }
    }

    /// **What the panel says the read reads**, as a sentence: a
    /// selection's entities as [`crate::nodes::entities_said`] says them (as
    /// picks where the body is known), a node and a variable by the
    /// speaker, a built pose by what it is built of, a built part in
    /// parentheses, and a role of any of them as that role of it.
    #[must_use]
    pub fn said(&self, by: Speaker<'_>) -> Sentence {
        match self {
            Self::Entities(names, on, _) => {
                let (on, by) = match *on {
                    SeatOn::Body(on) => (Some(on), by.at(on.node())),
                    SeatOn::Read(var) => (None, by.through(var)),
                    SeatOn::Unsaid => (None, by.unread()),
                };
                crate::nodes::entities_said(names, on, by)
            }
            Self::Node(node, _) => sentence!(by.node(*node)),
            Self::Var(var) => by.read(*var),
            Self::Built(built, parts) => {
                let part = |at: usize| match parts.get(at) {
                    Some(nested @ (Self::Built(..) | Self::Role(..))) => {
                        let mut wrapped = Sentence::from("(");
                        wrapped.append(nested.said(by));
                        wrapped.append(Sentence::from(")"));
                        wrapped
                    }
                    Some(part) => part.said(by),
                    None => Sentence::new(),
                };
                let mut said = Sentence::new();
                match built {
                    Built::Through => {
                        said.append(Sentence::from("the frame through "));
                        said.append(part(0));
                        said.append(Sentence::from(" and "));
                        said.append(part(1));
                    }
                    Built::Flag => {
                        said.append(Sentence::from("the flag of "));
                        said.append(part(0));
                        said.append(Sentence::from(" along "));
                        said.append(part(1));
                    }
                    Built::Cut => {
                        said.append(part(0));
                        said.append(Sentence::from(" cut by "));
                        said.append(part(1));
                    }
                    Built::PivotAt => {
                        said.append(Sentence::from("the pivot of "));
                        said.append(part(0));
                        said.append(Sentence::from(" at "));
                        said.append(part(1));
                    }
                    Built::Slid | Built::Spun => {
                        said.append(part(0));
                        said.append(Sentence::from(if *built == Built::Slid {
                            " slid along "
                        } else {
                            " spun about "
                        }));
                        said.append(part(1));
                    }
                    Built::Turned => {
                        said.append(part(0));
                        said.append(Sentence::from(" turned over"));
                    }
                }
                said
            }
            Self::Role(role, of) => {
                let mut said = Sentence::from(format!("the {} of ", role.label()));
                said.append(of.said(by));
                said
            }
            Self::Unsaid => Sentence::from("as written"),
        }
    }
}

impl WrittenReads {
    /// **A side as written, read whole**: its flip and any slide but the
    /// editor's offset said with it.
    fn whole(doc: &Doc<ProfileProgram>, side: &RoleRead<Operand>, on: Option<DrawnBody>) -> Self {
        Self::Whole(SeatReads::of(doc, side, on))
    }

    /// **A side as written, read seat by seat**: `side`, a [`Base`]'s, so
    /// with the row's sense and offset taken off, is one seat's read
    /// for a one-seat kind, and each seat's where it is the editor's own
    /// form for a kind of two ([`parts_of`]); any other form is read whole.
    fn seats(
        doc: &Doc<ProfileProgram>,
        kind: VarKind,
        side: &RoleRead<Operand>,
        on: Option<DrawnBody>,
    ) -> Self {
        let seat = |read: &RoleRead<Operand>, seat: MateSeat| {
            let read = RoleRead {
                read: written_side(doc, &read.read),
                role: read.role,
            };
            let reads = SeatReads::of(doc, &read, on);
            SeatHold::Written(read, reads, (kind, seat))
        };
        let parts = |read: &Operand| match (side.role, read) {
            (None, Operand::Pose(def)) => {
                let parts = parts_of(doc, def)?;
                Some(parts.iter().map(|(read, at)| seat(read, *at)).collect())
            }
            _ => None,
        };
        let split = match MateSeat::of(kind) {
            [one] => Some(vec![seat(side, *one)]),
            [_, _] => parts(&side.read),
            _ => None,
        };
        split.map_or_else(|| Self::whole(doc, side, on), Self::Seats)
    }
}

impl WrittenReads {
    /// The datum the side reads whole, as `doc` says it.
    fn datum(&self, doc: &Doc<ProfileProgram>) -> Option<(RecipeNodeId, SpokenNode)> {
        let read = match self {
            Self::Whole(read) => read,
            Self::Seats(seats) => match &seats[..] {
                [SeatHold::Written(_, read, _)] => read,
                _ => return None,
            },
        };
        match read {
            SeatReads::Node(node, _) if doc.node(*node).is_some_and(Node::is_datum) => {
                Some((*node, doc.spoken(*node)))
            }
            _ => None,
        }
    }
}

impl MateSideDraft {
    /// Whether the side was given nothing, or nothing it was given is
    /// left.
    fn holds_nothing(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Given(holds) => holds.is_empty(),
            Self::Written { .. } | Self::Datum(..) => false,
        }
    }

    /// Every pick given, whether the row's kind reads it or not.
    fn picks(&self) -> impl Iterator<Item = &HeldPick<MatePick>> {
        let holds: &[SeatHold] = match self {
            Self::Given(holds) => holds,
            Self::Empty | Self::Written { .. } | Self::Datum(..) => &[],
        };
        holds.iter().filter_map(|held| match held {
            SeatHold::Picked(pick, _) => Some(pick),
            SeatHold::Written(..) => None,
        })
    }

    fn picks_mut(&mut self) -> impl Iterator<Item = &mut HeldPick<MatePick>> {
        let holds: &mut [SeatHold] = match self {
            Self::Given(holds) => holds,
            Self::Empty | Self::Written { .. } | Self::Datum(..) => &mut [],
        };
        holds.iter_mut().filter_map(|held| match held {
            SeatHold::Picked(pick, _) => Some(pick),
            SeatHold::Written(..) => None,
        })
    }

    /// Every entity given, whatever the row's kind.
    fn entities(&self) -> &[SeatHold] {
        match self {
            Self::Given(holds)
            | Self::Written {
                reads: WrittenReads::Seats(holds),
                ..
            } => holds,
            Self::Empty | Self::Written { .. } | Self::Datum(..) => &[],
        }
    }
}

/// **One mate of the draft**: its kind, and what the person or the
/// bundle gave it — its two sides, its sense and its offset — whether it
/// is struck out, and the constraint it was loaded from. What each seat
/// holds, what waits for a pick and what is said of either are read off
/// those under the kind ([`Self::side`], [`Self::flip`],
/// [`Self::offset`]), never kept: changing the kind changes the kind
/// alone, and back again it reads as it did.
#[derive(Debug, Clone, PartialEq)]
pub struct MateRow {
    kind: VarKind,
    unread: bool,
    /// The sense given: whether `to` is turned round. `None` while none
    /// was, and the row reads as it opened ([`Self::opens`]).
    flip: Option<bool>,
    /// **The sides the sense was given over**, `on` and `to`, where one has
    /// been seated anew since. Two rims' axes may run opposite ways where
    /// their faces look one way, so the sense is kept as how those faces
    /// look at each other ([`Self::flip`]).
    over: Option<Box<[MateSideDraft; 2]>>,
    /// **The sense a row given none opened in**: the one agreeing with a
    /// direction the mates before it fix ([`opening_senses`]). It stands
    /// when those mates leave, so removing one turns no copy over, until
    /// the row is given another entity or kind. `None` where nothing
    /// before it fixed its direction: the kind's own.
    opens: Option<bool>,
    on: MateSideDraft,
    to: MateSideDraft,
    /// The offset given: how far `to` stands off along its own direction.
    offset: Option<Formula>,
    struck: bool,
    loaded: Option<LoadedMate>,
    /// Which pair of its mate it is, where the mate says several.
    pair: Option<PairOf>,
    /// How the bundle wrote it, `None` for a row the person started.
    written: Option<WrittenAs>,
    /// Which of the editor's new rows it is ([`PlaceDraft::add`]); zero
    /// for a loaded one.
    made: usize,
    /// Whether the row is a datum's: its `on` is the datum's own frame.
    datum: bool,
    carriers: Carriers,
}

/// [`MateRow::key`]: a loaded row's constraint and which of the pairs the
/// constraint says it is, or which of the editor's new rows.
pub type RowKey = Result<(ConstraintId, usize), usize>;

/// A loaded row's constraint: its id and its orientation.
#[derive(Debug, Clone, Copy, PartialEq)]
struct LoadedMate {
    id: ConstraintId,
    orient: Orientation,
}

/// **A row that is one pair of a mate that says several**
/// ([`said_apart`]): the mate's rows stand together, in its order, the
/// pair it holds whole first.
#[derive(Debug, Clone, PartialEq)]
struct PairOf {
    /// Which of the mate's pairs, from zero.
    nth: usize,
    /// How many it says.
    count: usize,
    /// The mate's own kind.
    kind: VarKind,
    /// The offset the whole mate stands off by, beside any of a pair's own:
    /// the same on each of its rows.
    offset: Option<Formula>,
    /// That offset as the bundle wrote it.
    written: Option<Formula>,
}

/// **A row as the panel numbers it**: the mate it is, or is a pair of,
/// and which pair, each counted from one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowAt {
    /// Its place among [`PlacementEditor::rows`], from zero.
    pub row: usize,
    /// Its mate.
    pub mate: usize,
    /// Its pair, where its mate says several.
    pub pair: Option<usize>,
}

impl RowAt {
    fn of(rows: &[MateRow], row: usize) -> Self {
        let pairs = rows
            .windows(2)
            .take(row)
            .filter(|two| two[1].pairs_with(&two[0]))
            .count();
        Self {
            row,
            mate: row - pairs + 1,
            pair: rows
                .get(row)
                .and_then(|row| row.pair.as_ref())
                .map(|pair| pair.nth + 1),
        }
    }
}

impl core::fmt::Display for RowAt {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.pair {
            Some(pair) => write!(f, "mate {} pair {pair}", self.mate),
            None => write!(f, "mate {}", self.mate),
        }
    }
}

/// Its numbers alone.
impl crate::nodes::Plain for RowAt {}

/// **The sense and the offset a mate was written with**: while the row
/// holds both sides and these, it writes the sides as they were.
#[derive(Debug, Clone, PartialEq)]
struct WrittenAs {
    flip: bool,
    offset: Option<Formula>,
    /// The side a turn is written on ([`MateRow::turned_side`]): the one
    /// that held a plain flip, `on` where it did, else `to`.
    turns: MateSide,
}

impl MateRow {
    /// A fresh row of `kind`, at its default sense, no seat picked.
    fn fresh(kind: VarKind, datum: bool) -> Self {
        Self {
            kind,
            unread: false,
            flip: None,
            over: None,
            opens: None,
            on: MateSideDraft::default(),
            to: MateSideDraft::default(),
            offset: None,
            struck: false,
            loaded: None,
            pair: None,
            written: None,
            made: 0,
            datum,
            carriers: Carriers::default(),
        }
    }

    /// **A row holding `mate` as written**, read in `doc`: its kind its
    /// `on`'s, its sense the mate's, and a flag or a frame turned over
    /// where one of its sides, and not both, reads turned over, wherever in
    /// its definition the flip is.
    fn written(
        doc: &Doc<ProfileProgram>,
        placement: RecipeNodeId,
        loaded: Option<ConstraintId>,
        mate: &Mate<Formula>,
    ) -> Self {
        let read = editor_core::mate::pin::side_kind(doc, &mate.on);
        let kind = read.unwrap_or(VarKind::Plane);
        let on = Base::of(doc, kind, &mate.on, None);
        let to = Base::of(doc, kind, &mate.to, read.and_then(offset_role));
        let as_written = WrittenAs {
            flip: match mate.sense() {
                Some(sense) => sense == MateSense::Opposed,
                None => on.odd() != to.odd(),
            },
            offset: to.offset.clone(),
            turns: if on.flipped {
                MateSide::On
            } else {
                MateSide::To
            },
        };
        let written = |side: &RoleRead<Operand>, base: Base, on| {
            let reads = WrittenReads::seats(doc, kind, &base.side, on);
            MateSideDraft::Written {
                kind,
                read: side.clone(),
                datum: reads.datum(doc),
                base: Box::new(base),
                reads,
            }
        };
        Self {
            // A kind that does not resolve is said, never guessed: the
            // row keeps its sides as written and its bundle refuses
            // (`PlacementError::KindUnread`) until it is struck out.
            kind,
            unread: read.is_none(),
            flip: senses(kind).map(|_| as_written.flip),
            over: None,
            opens: None,
            on: written(&mate.on, on, Some(DrawnBody::new(placement, 0))),
            to: written(&mate.to, to, None),
            offset: as_written.offset.clone(),
            struck: false,
            datum: doc.node(placement).is_some_and(Node::is_datum),
            carriers: Carriers::default(),
            made: 0,
            loaded: loaded.map(|id| LoadedMate {
                id,
                orient: mate.orient(),
            }),
            pair: None,
            written: Some(as_written),
        }
    }

    /// **The rows of the bundle's mate `id`**: one for each pair it says
    /// ([`said_apart`]), or the one of a mate that says no several. What a
    /// pivot or a frame stands off by as a whole is put beside its pairs. A
    /// pair whose sense the mate does not read is given none.
    fn loaded_rows(
        doc: &Doc<ProfileProgram>,
        placement: RecipeNodeId,
        id: ConstraintId,
        mate: &Mate<Formula>,
    ) -> Vec<Self> {
        let whole = || vec![Self::written(doc, placement, Some(id), mate)];
        let Some(kind) = editor_core::mate::pin::side_kind(doc, &mate.on) else {
            return whole();
        };
        let mut said = as_mating(doc, mate);
        let mut offset = None;
        if let (VarKind::Pivot | VarKind::Frame, Some(role)) = (kind, offset_role(kind)) {
            (said.to, offset) = read_offset(&said.to, role);
        }
        let parts = said_apart(doc, &said);
        if parts.len() < 2 {
            return whole();
        }
        let count = parts.len();
        parts
            .into_iter()
            .enumerate()
            .map(|(nth, part)| {
                let sensed = part.sensed.is_some();
                let mut row =
                    Self::written(doc, placement, Some(id), &part.oriented(mate.orient()));
                if holds_sense(row.kind) && !sensed {
                    row.flip = None;
                }
                row.pair = Some(PairOf {
                    nth,
                    count,
                    kind,
                    offset: offset.clone(),
                    written: offset.clone(),
                });
                row
            })
            .collect()
    }

    /// The kind of what the row's first picks say alone, where its second
    /// ones finish it and both sides hold both.
    #[must_use]
    pub fn coarser(&self) -> Option<VarKind> {
        let (kind, seat) = match self.kind {
            VarKind::Flag => (VarKind::Plane, MateSeat::Line),
            VarKind::Frame => (VarKind::Axis, MateSeat::Point),
            _ => return None,
        };
        let holds = |side| self.side(side).seat(seat).is_some();
        (holds(MateSide::On) && holds(MateSide::To)).then_some(kind)
    }

    /// What the row's second picks give, where they can go alone
    /// ([`Self::coarser`]): a `line`, a `point`.
    pub(crate) fn second(&self) -> Option<&'static str> {
        self.coarser()?;
        MateSeat::of(self.kind).get(1)?.name()
    }

    /// What its first ones give: a `plane`, an `axis`.
    pub(crate) fn first(&self) -> &'static str {
        MateSeat::of(self.kind)[0].name().unwrap_or_default()
    }

    /// The kind of the mate the row is one pair of several of.
    #[must_use]
    pub fn mate_kind(&self) -> Option<VarKind> {
        self.pair.as_ref().map(|pair| pair.kind)
    }

    /// Whether the two are pairs of one mate.
    fn pairs_with(&self, other: &Self) -> bool {
        self.pair.is_some() && other.pair.is_some() && self.loaded() == other.loaded()
    }

    /// Whether the row is a pair whose mate, whole, does not read its sense:
    /// which way round it is follows from the pairs before it.
    fn sense_follows(&self) -> bool {
        self.pair.is_some() && self.flip.is_none() && holds_sense(self.kind)
    }

    /// Whether every pair of the row's mate stands among `rows`, none struck.
    fn mate_is_whole(&self, rows: &[Self]) -> bool {
        let live = rows
            .iter()
            .filter(|row| row.pairs_with(self) && !row.struck);
        (self.pair.as_ref()).is_some_and(|pair| live.count() == pair.count)
    }

    /// Whether the row turns as it was written to.
    fn turned_as_written(&self) -> bool {
        self.written
            .as_ref()
            .is_some_and(|as_| self.sense_follows() || as_.flip == self.flip())
    }

    /// **Whether `side` is written turned over**, for a kind whose sense is
    /// a flip on a side: the row's one sense, put on one side, less what a
    /// side read as written still holds inside its definition.
    fn turned_side(&self, side: MateSide) -> bool {
        if holds_sense(self.kind) {
            return false;
        }
        let turns = self.written.as_ref().map_or(MateSide::To, |as_| as_.turns);
        let inside = [MateSide::On, MateSide::To]
            .into_iter()
            .filter_map(|side| self.side(side).written())
            .fold(false, |odd, (_, base)| odd ^ base.turned);
        side == turns && self.flip() != inside
    }

    /// **`side` as the row writes it over**, where the row's kind reads it
    /// as the bundle wrote it: as it was written while nothing of the row's
    /// that is on it has changed, and otherwise its [`Base`] with the
    /// offset put on, along the side's own outward direction, and then the
    /// sense.
    fn written_over(&self, side: MateSide) -> Option<RoleRead<Operand>> {
        let (read, base) = self.side(side).written()?;
        let stands = side == MateSide::On || base.offset.as_ref() == self.offset();
        let turned = self.turned_side(side);
        if self.as_written() || (stands && turned == base.flipped) {
            return Some(read.clone());
        }
        let read = match (side, self.offset(), offset_role(self.kind)) {
            (MateSide::To, Some(by), Some(role)) => {
                offset_read(base.side.clone(), role, by.clone())
            }
            _ => base.side.clone(),
        };
        Some(if turned { turned_over(read) } else { read })
    }

    /// Whether the row holds both sides as written, in the sense and at the
    /// offset it was written with.
    fn as_written(&self) -> bool {
        self.turned_as_written()
            && (self.written.as_ref()).is_some_and(|as_| as_.offset.as_ref() == self.offset())
            && self.side(MateSide::On).is_written()
            && self.side(MateSide::To).is_written()
    }

    /// **The role the row's offset runs along** ([`offset_role`]); `None`
    /// where its kind has none, and where its `to` as written is stood off
    /// along nothing that can be named ([`outward`]).
    #[must_use]
    pub fn offset_role(&self) -> Option<pose::PoseRole> {
        let role = offset_role(self.kind)?;
        self.side(MateSide::To)
            .written()
            .is_none_or(|(_, base)| stands_off_along(&base.side, role).is_some())
            .then_some(role)
    }

    /// The row's kind.
    #[must_use]
    pub fn kind(&self) -> VarKind {
        self.kind
    }

    /// **Whether the row turns `to` round**: the sense given, or, while
    /// none was, the one it opened in, its kind's own where the mates
    /// before it say nothing of it, and, of a pivot, the one that sets the
    /// flat faces its sides are read at against each other
    /// ([`Self::faces_meet`]); never for a kind with no sense. A sense given
    /// stands for how the faces look at each other, where both sides have
    /// one, and for the turn itself elsewhere.
    #[must_use]
    pub fn flip(&self) -> bool {
        if senses(self.kind).is_none() {
            return false;
        }
        let turn = self.faces_meet([&self.on, &self.to]);
        let Some(given) = self.flip else {
            return self
                .opens
                .unwrap_or_else(|| !self.datum && turn.unwrap_or(opens_turned(self.kind)));
        };
        let over = self.over.as_deref();
        let was = over.and_then(|[on, to]| self.faces_meet([on, to]));
        match (was, turn) {
            (Some(was), Some(turn)) => given == (was == turn),
            _ => given,
        }
    }

    /// **Whether a pivot is turned round for its sides' flat faces to meet**,
    /// outward normal against outward normal, where each side is read at one
    /// flat face: the face itself, or the one its rim bounds. `None` where a
    /// side is read at none, or a rim bounds two.
    fn faces_meet(&self, [on, to]: [&MateSideDraft; 2]) -> Option<bool> {
        let with = |given| self.reads(given).pivot_faces();
        // Each says whether its face looks along the axis it gives; the
        // axes mated the same way, the faces look opposite ways where the
        // two differ.
        Some(with(on)? == with(to)?)
    }

    /// How far the row's `to` stands off along its own direction, `None`
    /// where it does not, or where the mate has no offset
    /// ([`Self::offset_role`]).
    #[must_use]
    pub fn offset(&self) -> Option<&Formula> {
        self.offset
            .as_ref()
            .filter(|_| self.offset_role().is_some())
    }

    /// Whether the row is struck out.
    #[must_use]
    pub fn struck(&self) -> bool {
        self.struck
    }

    /// The row's side, as its kind reads it.
    #[must_use]
    pub fn side(&self, side: MateSide) -> MateSideView<'_> {
        self.reads(match side {
            MateSide::On => &self.on,
            MateSide::To => &self.to,
        })
    }

    /// `given`, as the row's kind reads it.
    fn reads<'r>(&'r self, given: &'r MateSideDraft) -> MateSideView<'r> {
        MateSideView {
            given,
            kind: self.kind,
            carriers: &self.carriers,
        }
    }

    /// The sides the person seats: a datum's own frame is its `on`,
    /// whatever the kind.
    fn seated_sides(&self) -> &'static [MateSide] {
        if self.datum {
            &[MateSide::To]
        } else {
            &[MateSide::On, MateSide::To]
        }
    }

    /// **`held` given to `side`**: beside what the side's other seats
    /// hold, and in place of everything else it was given.
    fn give(&mut self, side: MateSide, held: HeldPick<MatePick>, misfit: bool) {
        let view = self.side(side);
        let seat = view.takes(held.pick(), misfit);
        let mut holds = view.kept_beside(seat);
        holds.push(SeatHold::Picked(held, (self.kind, seat)));
        self.seat(side, MateSideDraft::Given(holds));
    }

    /// `side` holding `given`: the sense given kept over what the sides
    /// held ([`Self::over`]), and the one the row opens in read again.
    fn seat(&mut self, side: MateSide, given: MateSideDraft) {
        // The sides as they are, unless they say less than those held.
        let known = self.faces_meet([&self.on, &self.to]).is_some();
        let bare = |over: &[MateSideDraft; 2]| over.iter().any(MateSideDraft::holds_nothing);
        if self.flip.is_some() && (known || self.over.as_deref().is_none_or(bare)) {
            self.flip = Some(self.flip());
            self.over = Some(Box::new([self.on.clone(), self.to.clone()]));
        }
        *self.side_mut(side) = given;
        self.opens = None;
    }

    /// **The carriers of what the row was given, read off `ev`** — what
    /// it knew before is dropped, so nothing outlives the run that held
    /// it, but for an entity of a body that `ev` has not got to: that is
    /// known as it was until it has. Answers whether any is another than
    /// before.
    fn read_carriers(&mut self, doc: &Doc<ProfileProgram>, ev: &Evaluation<f64>) -> bool {
        let mut read = Carriers::default();
        let over = self.over.iter().flat_map(|over| {
            let [on, to] = &**over;
            [(MateSide::On, on), (MateSide::To, to)]
        });
        let now = [(MateSide::On, &self.on), (MateSide::To, &self.to)];
        for (side, given) in now.into_iter().chain(over) {
            for held in given.entities() {
                let Some((_, entity)) = held.read_by(doc, Some(ev), side) else {
                    continue;
                };
                let drawn = held.drawn();
                let owed = drawn.is_some_and(|(_, on)| crate::world::is_owed(ev, on.node()));
                let before = owed.then_some(&self.carriers);
                if let Some(carrier) = carrier_of(doc, ev, &entity).or_else(|| before?.of(held)) {
                    read.on.push((held.clone(), carrier));
                }
                if let Some(with) = drawn
                    .and_then(|drawn| rim_faces(ev, drawn))
                    .or_else(|| before?.facing(held))
                {
                    read.facing.push((held.clone(), with));
                }
            }
        }
        let moved = self.carriers.on != read.on || self.carriers.facing != read.facing;
        self.carriers = read;
        moved
    }

    /// **Given `flip` and `offset`, which the bundle has no place for on
    /// a mate of its kind**: a kind with a sense, or with an offset, has
    /// the bundle's word on it, none among them.
    fn given_beside(&mut self, flip: Option<bool>, offset: Option<&Formula>) {
        if senses(self.kind).is_none() {
            self.flip = flip;
        }
        if offset_role(self.kind).is_none() {
            self.offset = offset.cloned();
        }
    }

    /// **What names the row wherever it stands in its draft**: the
    /// constraint it was loaded from and which pair of it, or, for a new
    /// one, which it is.
    pub fn key(&self) -> RowKey {
        let nth = self.pair.as_ref().map_or(0, |pair| pair.nth);
        self.loaded().map(|id| (id, nth)).ok_or(self.made)
    }

    /// The offset of the whole mate the row is a pair of, where the bundle
    /// wrote one.
    #[must_use]
    pub fn whole_offset(&self) -> Option<&Formula> {
        self.pair.as_ref()?.offset.as_ref()
    }

    /// Whether the row's mate was written with an offset of its whole.
    #[must_use]
    pub fn has_whole_offset(&self) -> bool {
        self.pair
            .as_ref()
            .is_some_and(|pair| pair.written.is_some())
    }

    /// The constraint the row was loaded from, if it was.
    #[must_use]
    pub fn loaded(&self) -> Option<ConstraintId> {
        self.loaded.map(|loaded| loaded.id)
    }

    /// **Whether the row is new and a seat of it still waits to be
    /// given an entity**: no part of the
    /// placement yet, so the bundle leaves it out and the rest of the
    /// draft commits without it. One given an entity its kind does not
    /// read is refused ([`PlacementError::KindDoesNotRead`]), and so is one
    /// given two on a side that make no pose
    /// ([`PlacementError::NoneBeside`]). A loaded row whose pick was lost is
    /// never incomplete: it is a mate of the bundle, and leaving it out
    /// would delete it, so its empty seat holds the draft
    /// ([`PlacementError::SeatEmpty`]).
    fn incomplete(&self) -> bool {
        self.loaded.is_none()
            && self.seated_sides().iter().any(|&side| {
                let side = self.side(side);
                let unread = side.unread();
                side.empty_seats().into_iter().any(|seat| {
                    !unread.iter().any(|unread| match unread {
                        LetGo::Unread(_, at) => *at == seat,
                        LetGo::Datum | LetGo::AsWritten => true,
                    })
                })
            })
    }

    /// **Whether the row is new and holds nothing**: given no entity, read
    /// by its kind or not, and no offset, or removed before it was
    /// finished.
    pub fn untouched(&self) -> bool {
        self.loaded.is_none()
            && (self.struck
                || (self.offset.is_none() && self.on.holds_nothing() && self.to.holds_nothing()))
    }

    /// **The space the row's `to` reads**, or `None` while it was given
    /// nothing.
    #[must_use]
    pub fn to_space(&self, doc: &Doc<ProfileProgram>, ev: &Evaluation<f64>) -> Option<VarId> {
        self.side(MateSide::To).space(doc, |pick| {
            to_read(doc, Some(ev), pick).map(|(_, read)| read)
        })
    }

    fn side_mut(&mut self, side: MateSide) -> &mut MateSideDraft {
        match side {
            MateSide::On => &mut self.on,
            MateSide::To => &mut self.to,
        }
    }

    /// **Whether the row reads as it was loaded**: both sides as
    /// written, in the loaded sense — so a chart on it is the bundle's.
    fn as_loaded(&self) -> bool {
        self.loaded.is_some()
            && self.turned_as_written()
            && self.side(MateSide::On).is_written()
            && self.side(MateSide::To).is_written()
    }
}

/// **The placement the editor edits**, and the bundle its draft was
/// loaded from.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaceDoor {
    /// The placement.
    pub placement: RecipeNodeId,
    /// Its target and bundle as authored when the draft was loaded —
    /// what tells the editor the document has moved under it.
    pub base: PlacementBase,
}

/// **A value row**: a freedom the live mates leave, its number, and
/// where the number came from.
#[derive(Debug, Clone, PartialEq)]
pub struct ValueRow {
    /// The freedom.
    pub coord: Coord,
    /// Its number, as the bundle writes it.
    pub by: Formula,
    /// Where it came from.
    pub from: ValueFrom,
}

impl PlacementProposal {
    /// **`row`'s freedom, as the panel names it**: a flag's slide runs along
    /// its line, and any other as the document names it.
    #[must_use]
    pub fn freedom_said(&self, doc: &Doc<ProfileProgram>, row: &ValueRow) -> &'static str {
        let along_a_flag = self.mates.iter().any(|proposed| {
            editor_core::mate::pin::side_kind(doc, &proposed.mate.on) == Some(VarKind::Flag)
        });
        freedom_name(&row.coord, along_a_flag)
    }
}

/// `coord` as the panel names it, beside a flag mate or not.
fn freedom_name(coord: &Coord, along_a_flag: bool) -> &'static str {
    match coord {
        Coord::Slide(None) if along_a_flag => "slide along the line",
        _ => coord.name(),
    }
}

/// Where a value row's number came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValueFrom {
    /// The bundle, under this id.
    Loaded(ConstraintId),
    /// The person, in this draft.
    Typed,
    /// Where the copy stands, seated on the mates.
    Measured,
    /// Nowhere: the mates' poses do not evaluate where the copy stands,
    /// so the freedom reads no number, and the bundle holds the kernel's
    /// fill (the constant `0`, [`Placed::of`]) until a number is typed.
    Unmeasured,
}

/// **The person's choice for the active row** — its kind, its sense —
/// and the numbers they type, as one value ([`PlacementEditor::chosen`]).
#[derive(Debug, Clone, PartialEq)]
pub struct PlacementChoice {
    /// The active row's kind ([`MATE_KINDS`]).
    pub kind: VarKind,
    /// Whether the active row's `to` is read in its opposite sense
    /// ([`senses`]).
    pub flip: bool,
    /// Numbers typed on freedoms: a `Length` for a slide, an `Angle`
    /// for a spin.
    pub values: Vec<(Coord, Formula)>,
}

/// The draft: its door, its mate rows, what the person set, the rows
/// it was loaded with, and where its last change stands against the
/// document.
#[derive(Debug, Clone, PartialEq)]
struct PlaceDraft {
    door: PlaceDoor,
    /// **The placement as the editor last saw it spoken**: respoken
    /// while the document holds it, kept once it does not, so a notice
    /// about a placement deleted under the editor says the label it had
    /// (a holder speaks what it held, never a tag).
    said: Named,
    rows: Vec<MateRow>,
    /// The rows as the bundle loaded them: what the draft differs from.
    loaded_rows: Vec<MateRow>,
    typed: Vec<(Coord, Formula)>,
    /// The row picks go to: none when the editor opens, so a pick starts
    /// a new row; a row the person touches, or the new row a pick or
    /// `add a mate` started. Never a struck one.
    active: Option<usize>,
    /// Whether `active` was clicked while a change landed: the landing
    /// keeps that focus where its row survives ([`PlacementEditor::landed`]).
    focused_while_landing: bool,
    /// The row the last landing wrote and took the focus off
    /// ([`PlacementEditor::lit_row`]).
    just_landed: Option<usize>,
    /// The space the copy is placed into: the loaded target until the
    /// first row is re-seated.
    target: PlaceTarget,
    /// The target the placement held when the draft was loaded.
    loaded_target: PlaceTarget,
    /// The loaded values struck out for reading another space than the
    /// target ([`PlacementEditor::strike_reading`]): their freedoms are measured
    /// afresh.
    struck_values: Vec<ConstraintId>,
    offer: Offer,
    /// The rows of each mate that the last offer wrote, in the bundle's
    /// order ([`ProposedMate::rows`]): what [`PlacementEditor::landed`]
    /// follows the rows by.
    wrote: Vec<Vec<usize>>,
    /// Whether the door is a datum's: its rows' `on` is its own frame,
    /// and a fresh row opens flush, its frame's `z` along the far side's
    /// sense rather than turned to face it.
    datum: bool,
}

impl PlaceDraft {
    /// Whether the draft is held because the two entities on row `at`'s
    /// `side` make no pose together ([`PlacementError::NoneBeside`]).
    fn misfit(&self, at: usize, side: MateSide) -> bool {
        matches!(
            self.offer.refused().map(Held::refusal),
            Some(Refusal::Draft(error)) if matches!(
                &**error,
                PlacementError::NoneBeside { row, side: of, .. } if (row.row, *of) == (at, side)
            )
        )
    }

    /// **The row a pick fills**: the focused one, or, with none
    /// focused, a new row of `kind`, focused.
    fn active_row(&mut self, made: &mut usize, kind: VarKind) -> &mut MateRow {
        let at = match self.active.filter(|&at| at < self.rows.len()) {
            Some(at) => at,
            None => {
                self.add(made, MateRow::fresh(kind, self.datum));
                self.rows.len() - 1
            }
        };
        self.active = Some(at);
        &mut self.rows[at]
    }

    /// A new row, last and focused, numbered next after `made`, the
    /// editor's count of them.
    fn add(&mut self, made: &mut usize, row: MateRow) {
        *made += 1;
        self.rows.push(MateRow { made: *made, ..row });
        self.active = Some(self.rows.len() - 1);
    }

    /// **Row `at` struck out, or put back**: a new one struck leaves, and
    /// the rows after it move up one. No row is focused, or lit as the one
    /// that landed, where that one is struck.
    fn strike(&mut self, at: usize, struck: bool) {
        if self.leaves_when_struck(at) && struck {
            self.rows.remove(at);
            for lit in [&mut self.active, &mut self.just_landed] {
                *lit = lit.and_then(|row| after_leaving(at, row));
            }
            return;
        }
        if let Some(row) = self.rows.get_mut(at) {
            row.struck = struck;
        }
        for lit in [&mut self.active, &mut self.just_landed] {
            *lit = lit.filter(|&at| self.rows.get(at).is_some_and(|row| !row.struck));
        }
    }

    /// Whether row `at` is new, so the document holds nothing of it.
    fn leaves_when_struck(&self, at: usize) -> bool {
        self.rows.get(at).is_some_and(|row| row.loaded.is_none())
    }
}

/// Where row `row` stands once the row at `left` has left the list.
fn after_leaving(left: usize, row: usize) -> Option<usize> {
    match row.cmp(&left) {
        core::cmp::Ordering::Less => Some(row),
        core::cmp::Ordering::Equal => None,
        core::cmp::Ordering::Greater => Some(row - 1),
    }
}

/// **The one body, no copy, a draft's `to` picks are on in another
/// space** ([`PlacementEditor::off_target_body`]).
#[derive(Debug, Clone, PartialEq)]
pub struct OffTargetBody {
    /// The node picked.
    pub node: RecipeNodeId,
    /// The body as a placement of it reads it.
    pub read: Operand,
    /// The space it stands in.
    pub space: VarId,
}

/// **What reads a space in the draft**: a live mate row's `to`, or a
/// loaded value along a direction or about an axis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reading {
    /// The mate row at this index.
    Mate(usize),
    /// The loaded value of this constraint.
    Value(ConstraintId),
}

/// **Where the placement editor's draft stands with the document**
/// ([`PlacementEditor::draft_standing`]): what the panel says of it, and what
/// the picture draws of the draft. Where the draft draws nothing, the
/// picture draws the document, which may be a committed change still
/// landing (`DocSession::bundle_landing`).
#[derive(Debug, Clone)]
pub enum HeldDraft {
    /// Nothing to say: the draft is its bundle; or the picture answers
    /// the document, so the panel offers the draft as it is made; or it
    /// waits and writes what the placement holds already.
    Quiet,
    /// The door refuses the draft — its last offer, or, while it waits,
    /// the door's judgement of it — said as one refusal. The draft
    /// draws nothing.
    Refused(Arc<Refusal>),
    /// It waits for the picture and derives no bundle yet (a seat
    /// empty, said as it is derived). The draft draws nothing.
    WaitsUnwritten,
    /// It waits for the picture, and the door's scratch solve stands
    /// every copy as this says: the picture draws them there.
    Waits(Arc<crate::session::Stood>),
}

/// **Why a draft is held**: a refusal, one value however often it is
/// said — two held drafts are the same state when they hold the same
/// refusal, not two equal ones.
#[derive(Debug, Clone)]
pub struct Held(Arc<Refusal>);

impl Held {
    /// `refusal`, held.
    #[must_use]
    pub fn new(refusal: Refusal) -> Self {
        Self(Arc::new(refusal))
    }

    /// The refusal.
    #[must_use]
    pub fn refusal(&self) -> &Refusal {
        &self.0
    }
}

impl PartialEq for Held {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// **One change to the draft**, as the person makes it: made now, or,
/// while the last change lands, made over the bundle it writes
/// ([`crate::offer::Offer::defer`]).
#[derive(Debug, Clone, PartialEq)]
enum Change {
    Pick(MatePick, VarKind),
    /// A datum picked whole: the active row's far side.
    PickDatum(RecipeNodeId, SpokenNode, VarKind),
    AddMate(VarKind),
    AddWritten(Mate<Formula>),
    ChooseKind(usize, VarKind),
    Sense(usize, bool),
    Offset(usize, Option<Formula>),
    /// The offset of the whole mate a row is a pair of.
    WholeOffset(usize, Option<Formula>),
    Strike(usize, bool),
    StrikeReading(Vec<Reading>),
    Type(Coord, Formula),
    Target(PlaceTarget),
}

impl Change {
    /// The change made at the row `at` says a row it named moved to;
    /// `gone` hears each row it named that a landing dropped, and the
    /// change is `None` when nothing of it is left to make.
    fn moved(self, at: impl Fn(usize) -> Option<usize>, gone: &mut Vec<usize>) -> Option<Self> {
        let mut to = |row: usize| {
            let now = at(row);
            if now.is_none() {
                gone.push(row);
            }
            now
        };
        Some(match self {
            Self::ChooseKind(row, kind) => Self::ChooseKind(to(row)?, kind),
            Self::Sense(row, flip) => Self::Sense(to(row)?, flip),
            Self::Offset(row, by) => Self::Offset(to(row)?, by),
            Self::WholeOffset(row, by) => Self::WholeOffset(to(row)?, by),
            Self::Strike(row, struck) => Self::Strike(to(row)?, struck),
            Self::StrikeReading(reading) => {
                let reading: Vec<Reading> = reading
                    .into_iter()
                    .filter_map(|reading| match reading {
                        Reading::Mate(row) => to(row).map(Reading::Mate),
                        value @ Reading::Value(_) => Some(value),
                    })
                    .collect();
                if reading.is_empty() {
                    return None;
                }
                Self::StrikeReading(reading)
            }
            other => other,
        })
    }
}

/// **What a landing did to one row** ([`PlacementEditor::landed`]).
enum Landed {
    /// The bundle wrote it.
    Written {
        /// The mate it is written in, by its place in the bundle, which row
        /// of that mate it is, and of how many.
        of: (usize, usize, usize),
        /// The sense and the offset it was given
        /// ([`MateRow::given_beside`]).
        beside: (Option<bool>, Option<Formula>),
        /// Its key before.
        was: RowKey,
    },
    /// Left out of the bundle, as an incomplete one is: kept as it stood.
    Kept(Box<MateRow>),
    /// Struck: the bundle dropped it.
    Gone,
}

/// **Where the draft stands with the document** — the live editors' one
/// state machine ([`crate::offer::Offer`]). A landed change reloads the
/// draft at once ([`PlacementEditor::landed`]), so `Landed` is not held here.
type Offer = crate::offer::Offer<Held, Change, ()>;

/// **The placement editor.** A value: the chrome holds one while the
/// tool is open, a test constructs one and drives the same methods.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacementEditor {
    draft: Option<PlaceDraft>,
    /// The body a pick asked to place and the space it stands in, until
    /// the Place is taken ([`Self::take_place`]).
    placing: Option<(Operand, VarId)>,
    /// What the opening pick asks the person first ([`PlaceAsk`]).
    asking: Option<PlaceAsk>,
    /// The kind the person last chose for a row, `None` until they do.
    chosen: Option<VarKind>,
    /// Whether the next pick names the target's space rather than
    /// seating a mate ([`Self::pick_target`]).
    picking_target: bool,
    /// A split picked whole with nothing open, waiting for the half
    /// that is the body ([`Self::choose_half`]).
    /// Boxed: the editor is the widest open tool.
    awaiting_half: Option<Box<SpokenNode>>,
    /// How many new rows it has been given: what numbers the next
    /// ([`MateRow::key`]), so none it ever held share a number, whatever
    /// draft each was on.
    made: usize,
    /// Each row the last landing wrote: its key before, and after
    /// ([`Self::take_landed_as`]).
    landed_as: Vec<(RowKey, RowKey)>,
}

impl Default for PlacementEditor {
    fn default() -> Self {
        Self::new()
    }
}

/// **What the editor asks before it opens**: the source a new placement
/// shares is the person's to name or to choose (VARIABLES VR4), and so is
/// which placement a piece of a placed `⊔` is edited by.
#[derive(Debug, Clone, PartialEq)]
pub enum PlaceAsk {
    /// The body's one source is anonymous and already read: the new
    /// placement shares it once the person names it (VR2), in the field
    /// opened empty, since nothing proposes a name.
    Name {
        /// The body to place.
        body: Operand,
        /// The space it stands in.
        space: VarId,
        /// The source it shares.
        source: VarId,
        /// The name typed so far.
        text: String,
    },
    /// Several sources read the body: each is offered as the body to
    /// place.
    Source {
        /// The body to place.
        body: Operand,
        /// The space the body stands in.
        space: VarId,
        /// The sources, in id order.
        sources: Vec<VarId>,
    },
    /// The piece picked stands through several placements, its own in a
    /// group's space and the group's: each is offered as the one to edit
    /// ([`crate::world::placements_through`]).
    Placement(Vec<RecipeNodeId>),
}

/// A typed editor refusal (closed enum, D4 ¶3).
#[derive(Debug, Clone)]
pub enum PlacementError {
    /// No pick has opened a door yet.
    NoDoor,
    /// A seat of a live mate row holds no pick.
    SeatEmpty {
        /// The row.
        row: RowAt,
        /// Which side.
        side: MateSide,
        /// Which seat.
        seat: MateSeat,
    },
    /// A pick names an entity its seat does not read
    /// ([`MateReading::of`]) — a pick taken under one kind and applied
    /// under another.
    KindDoesNotRead {
        /// The row.
        row: RowAt,
        /// Which side.
        side: MateSide,
        /// The row's kind.
        kind: VarKind,
        /// The entity the pick names.
        entity: EntityKind,
        /// What it lies on, where the landed evaluation says.
        carrier: Option<pose::Carrier>,
    },
    /// An entity a mate of the kind reads one way or another by what it
    /// lies on, which the landed evaluation does not say in the body the
    /// mate reads it in: the mate is not written until it does.
    EntityUnknown {
        /// The row.
        row: RowAt,
        /// Its side.
        side: MateSide,
        /// The mate's kind.
        kind: VarKind,
        /// The node whose failure leaves the body with no value, where
        /// that is why.
        failed: Option<crate::nodes::Named>,
    },
    /// The two entities given a flag's or a pivot's side make no such pose
    /// together, as the evaluator refuses it: an edge or a corner that is
    /// none of the face's, or two parallel faces.
    NoneBeside {
        /// The row.
        row: RowAt,
        /// Which side.
        side: MateSide,
        /// The evaluator's refusal.
        why: Box<pncad::document::NodeErrorKind>,
    },
    /// A pick is on a node the document no longer holds: the survival
    /// step ([`PlacementEditor::reconcile`]) has not emptied its seat yet.
    PickGone {
        /// Which side.
        side: MateSide,
        /// The node, by the label the tool kept.
        node: Named,
    },
    /// A pick on a drawn family is read in no one member of it: a side
    /// reads one body (REFERENCES DM3), and the landed evaluation finds
    /// no member the pick lies in.
    MemberUnread {
        /// Which side.
        side: MateSide,
        /// The family.
        node: Named,
    },
    /// A node the editor was asked to open on is no placement.
    NotAPlacement {
        /// The node.
        node: Named,
    },
    /// The constraint a `remove` asked to strike is no mate of
    /// its placement's bundle.
    NotAMate {
        /// The constraint.
        mate: MateRef,
    },
    /// The chosen kind is none the editor reads ([`MATE_KINDS`]).
    KindNotOffered {
        /// The kind asked for.
        kind: VarKind,
    },
    /// The choice turns a mate round, and no row is focused: the
    /// next row starts unturned, so the turn is refused rather than
    /// dropped.
    NoRowToTurn,
    /// The choice turns round a mate whose kind has no sense
    /// ([`senses`]): a point.
    NoSense {
        /// The kind chosen.
        kind: VarKind,
    },
    /// A freedom's measured number is no literal a value can hold.
    Unwritable {
        /// The freedom.
        coord: Coord,
        /// The number.
        by: f64,
    },
    /// A loaded mate row's kind does not resolve.
    KindUnread {
        /// The row.
        row: RowAt,
    },
    /// A datum's mate of a kind its frame offers no role of (a
    /// direction, a flag or a pivot).
    DatumKind {
        /// The row.
        row: RowAt,
        /// The row's kind.
        kind: VarKind,
    },
}

impl core::fmt::Display for PlacementError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoDoor => crate::seats::unpicked_yet(f, "body or copy", ""),
            Self::SeatEmpty { row, side, seat } => {
                crate::seats::unpicked_yet(f, format_args!("{row} {}", seat_role(*side, *seat)), "")
            }
            Self::KindDoesNotRead {
                row,
                side,
                kind,
                entity,
                carrier,
            } => {
                let word = kind.to_string();
                let article = article(&word);
                let side = side.name();
                if carrier.is_some() && reads(*kind).contains(entity) {
                    let shape = Shape {
                        entity: *entity,
                        carrier: *carrier,
                    };
                    let seat = MateSeat::filled_by(*kind, *entity);
                    return write!(
                        f,
                        "{row}'s {side} pick is a {}, and {article} {word} mate reads {}",
                        shape.said(),
                        pickable(*kind, seat),
                    );
                }
                write!(
                    f,
                    "{row}'s {side} pick is {}, and {article} {word} mate reads {}",
                    said_entities(&[*entity]),
                    said_entities(&reads(*kind)),
                )
            }
            Self::EntityUnknown {
                row,
                side,
                kind,
                failed,
            } => {
                let word = kind.to_string();
                write!(
                    f,
                    "{row}'s {} pick can't be read in its body yet, so how {} {word} mate \
                     reads it is not known",
                    side.name(),
                    article(&word),
                )?;
                match failed {
                    Some(node) => write!(f, ": {node} failed"),
                    None => Ok(()),
                }
            }
            Self::NoneBeside { row, side, why } => {
                write!(f, "{row}'s {}: {why}", side.name())
            }
            Self::PickGone { side, node } => write!(
                f,
                "the {} pick is on {node}, which the document no longer holds",
                side.name()
            ),
            Self::MemberUnread { side, node } => write!(
                f,
                "the {} pick is on {node}, a family, and a side reads one body: pick on one \
                 drawn member of it, once the document has landed",
                side.name()
            ),
            Self::NotAPlacement { node } => write!(f, "{node} is no placement"),
            Self::NotAMate { .. } => {
                f.write_str("the constraint is no mate of its placement's bundle")
            }
            Self::KindNotOffered { kind } => write!(
                f,
                "the editor reads a {}, not a {kind}",
                MATE_KINDS
                    .iter()
                    .map(|(_, label)| *label)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::NoSense { kind } => write!(f, "a {kind} has no sense to turn round"),
            Self::NoRowToTurn => write!(f, "no mate is focused to turn round"),
            Self::Unwritable { coord, by } => {
                write!(
                    f,
                    "the {} measures {by}, which no value holds",
                    coord.name()
                )
            }
            Self::KindUnread { row } => write!(
                f,
                "{row}'s kind does not resolve; remove it or pick it again"
            ),
            Self::DatumKind { row, kind } => write!(
                f,
                "{row} is a {kind}, and a datum's mate reads its plane, its axis, its \
                 origin or its frame"
            ),
        }
    }
}

/// Its nodes are said by [`crate::nodes::spelled`].
impl crate::nodes::Plain for PlacementError {}

impl core::error::Error for PlacementError {}

impl PlacementError {
    /// This refusal with its nodes spoken from `doc`, a later version of
    /// the document the tool read ([`crate::session::Refusal::respoken`]).
    #[must_use]
    pub fn respoken(self, doc: &Doc<ProfileProgram>) -> Self {
        match self {
            Self::PickGone { side, node } => Self::PickGone {
                side,
                node: node.respoken(doc),
            },
            Self::MemberUnread { side, node } => Self::MemberUnread {
                side,
                node: node.respoken(doc),
            },
            Self::NotAPlacement { node } => Self::NotAPlacement {
                node: node.respoken(doc),
            },
            Self::EntityUnknown {
                row,
                side,
                kind,
                failed,
            } => Self::EntityUnknown {
                row,
                side,
                kind,
                failed: failed.map(|node| node.respoken(doc)),
            },
            unspoken @ (Self::NoDoor
            | Self::SeatEmpty { .. }
            | Self::KindDoesNotRead { .. }
            | Self::NoneBeside { .. }
            | Self::NotAMate { .. }
            | Self::KindNotOffered { .. }
            | Self::NoSense { .. }
            | Self::NoRowToTurn
            | Self::Unwritable { .. }
            | Self::KindUnread { .. }
            | Self::DatumKind { .. }) => unspoken,
        }
    }
}

/// **What one seat of a row reads** ([`PlacementEditor::seat_reads`]):
/// the one walk the panel's words and the picture's marks are both taken
/// from.
enum SeatRead<'a> {
    /// Nothing yet.
    Nothing,
    /// The datum being placed: its own frame, through the kind's role.
    OwnFrame,
    /// A datum picked whole.
    Datum(RecipeNodeId, &'a SpokenNode),
    /// A pick, and how the row's kind reads it.
    Picked(&'a HeldPick<MatePick>, HowRead),
    /// The seat, or the whole side, the bundle wrote, and how the row's
    /// kind reads it.
    Written(&'a SeatReads, HowRead),
}

/// **A seat as a notice names it** ([`PlacementEvent::PickLost`]):
/// its side, and the seat's word where the kind has two (`to axis`).
fn seat_role(side: MateSide, seat: MateSeat) -> String {
    match seat.name() {
        Some(word) => format!("{} {word}", side.name()),
        None => side.name().to_owned(),
    }
}

/// **What the Place tool's panel says with nothing open**: what a pick
/// does there.
pub const NOTHING_OPEN: &str = "pick a body to place it, or a copy to edit its placement";

/// **The sentence a dropped pick is said in**: its role, and the pick
/// as its panel line said it ([`HeldPick`]) — the editor's drop and the
/// mirror tool's (`crate::combine::PlaneEvent`).
pub(crate) fn pick_lost<P: PickedEntity>(
    f: &mut pncad::document::Sentence,
    role: impl crate::nodes::Plain,
    pick: &HeldPick<P>,
    by: Speaker<'_>,
) -> core::fmt::Result {
    say!(
        f,
        format_args!("the {role} pick ("),
        Said(pick, by),
        ") no longer resolves; the tool dropped it"
    )
}

/// A typed tool event the chrome renders — every state change that was
/// not the direct echo of an op.
#[derive(Debug)]
pub enum PlacementEvent {
    /// A held pick's reference no longer resolves against the landed
    /// evaluation; its seat is empty.
    PickLost {
        /// The row.
        row: RowAt,
        /// Which side.
        side: MateSide,
        /// Which seat.
        seat: MateSeat,
        /// The pick that was held, with the last labels the tool kept
        /// for its nodes ([`PlacementEditor::respeak`]).
        pick: HeldPick<MatePick>,
        /// The resolution machinery's own verdict
        /// ([`crate::nodes::resolution_as_drawn`]); boxed for width.
        resolution: Box<Resolution>,
    },
    /// The bundle the editor loaded is not the one the placement
    /// holds now (an undo, a redo, an edit from elsewhere): the draft
    /// was loaded again, and what it held is gone. It has no words of
    /// its own: `Tools` says what the draft lost, and nothing where it
    /// held nothing.
    Reloaded {
        /// The placement.
        placement: SpokenNode,
    },
    /// The placement the editor was on is gone: it holds no
    /// draft.
    PlacementGone {
        /// The placement.
        placement: SpokenNode,
    },
    /// A pick opened no door: it is on no copy and no body.
    NotPlaceable {
        /// The node the pick's body belongs to.
        node: SpokenNode,
    },
    /// A change made to a mate row while an earlier change landed was
    /// not made: the landing dropped the row (it was struck, or the
    /// bundle no longer holds it).
    ChangeDropped {
        /// The row, as it was numbered when the change was made.
        row: RowAt,
    },
    /// A pick is on the placement edited or on what reads it, which can
    /// be no far side of its mates ([`PlacementEditor::pick`]).
    MovesWithTheCopy {
        /// The node picked.
        node: SpokenNode,
    },
    /// A graph pick while a placement is open is on no datum: the graph
    /// seats only a datum, as a mate's far side.
    NotADatum {
        /// The node picked.
        node: SpokenNode,
    },
}

impl Say for PlacementEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::PickLost {
                row,
                side,
                seat,
                pick,
                ..
            } => pick_lost(
                f,
                format_args!("{row} {}", seat_role(*side, *seat)),
                pick,
                by,
            ),
            // Nothing: `Tools` says what a reload lost, and one that
            // lost nothing is not said.
            Self::Reloaded { .. } => Ok(()),
            Self::PlacementGone { placement } => {
                say!(
                    f,
                    by.mention(placement),
                    " is gone; the editor holds nothing"
                )
            }
            Self::NotPlaceable { node } => say!(
                f,
                "the pick is on ",
                by.mention(node),
                ", which is no copy and no body to place"
            ),
            Self::MovesWithTheCopy { node } => say!(
                f,
                by.mention(node),
                " moves with the placement being edited, so no mate of it can meet it"
            ),
            Self::ChangeDropped { row } => say!(
                f,
                format_args!(
                    "a change to {row} made while the last one landed was not made: \
                     the landing dropped it"
                )
            ),
            Self::NotADatum { node } => say!(
                f,
                by.mention(node),
                " is no datum: with a placement open, a box picked in the graph seats only a datum; \
                 pick its faces or edges in the picture"
            ),
        }
    }
}

impl core::fmt::Display for PlacementEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::PickLost { pick, .. } => {
                crate::nodes::display_said(self, Speaker::held(pick.said()), f)
            }
            Self::Reloaded { .. }
            | Self::PlacementGone { .. }
            | Self::NotPlaceable { .. }
            | Self::MovesWithTheCopy { .. }
            | Self::ChangeDropped { .. }
            // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG,
            // f)`): its spelling with no document, which no pane paints; a painted surface says the
            // value by its document (`Said`), and the painted-run check reads what it paints
            | Self::NotADatum { .. } => crate::nodes::display_said(self, Speaker::TAG, f),
        }
    }
}

/// **One mate of the draft's bundle**: the mate, and the entities its seats were
/// picked on.
#[derive(Debug, Clone, PartialEq)]
pub struct ProposedMate {
    /// The mate as the bundle writes it.
    pub mate: Mate<Formula>,
    /// The rows it says together, in its own order: one, or its pairs, the
    /// one it holds whole first.
    pub rows: Vec<usize>,
    /// The `on` seats' picked entities, read off the copy's shapes: one
    /// per seat a pick holds, none for a seat or a side as the bundle
    /// wrote it, or a datum.
    pub on: Vec<SitedRef>,
    /// The `to` seats' picked entities, read where they were picked: one
    /// per seat a pick holds, none for a seat or a side as the bundle
    /// wrote it, or a datum.
    pub to: Vec<SitedRef>,
}

/// **The editor's bundle, derived**: the door, the live mates, and the
/// bundle with its value rows.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacementProposal {
    /// The door: the placement the bundle is written into, and the
    /// bundle the draft was loaded from.
    pub door: PlaceDoor,
    /// The live mates, in row order.
    pub mates: Vec<ProposedMate>,
    /// The value rows.
    pub values: Vec<ValueRow>,
    /// **The values the bundle drops that the person wrote**: each
    /// loaded value reading a variable or an expression, and each typed
    /// number, on a freedom the live mates do not leave and carried onto
    /// none, with its formula — said prominently in the draft, never
    /// dropped silently.
    pub dropped: Vec<ValueRow>,
    /// **The constants the bundle drops**: numbers on freedoms the live
    /// mates now fix, said once, quietly.
    pub retired: Vec<ValueRow>,
    /// **The offsets of a whole mate that go with the pairs they ran
    /// along**, which no row left takes.
    pub offsets_gone: Vec<Formula>,
    /// **The pairs that do not meet where their mate stands the copy**, by
    /// their rows, and the angle they stand apart by, in radians: a mate
    /// holds its first pair whole, and a later edit may turn the bodies'
    /// own faces. Measured for the panel's words alone.
    pub apart: Vec<(usize, f64)>,
    /// The target the copy is placed into.
    pub target: PlaceTarget,
    /// The bundle written: the mates, then the values.
    pub bundle: Vec<Constraint<Formula>>,
    /// **The sense each row given none opens in**, by its place, where
    /// the mates before it fix its direction: what the bundle is written
    /// in, and what the editor keeps ([`PlacementEditor::open_senses`]).
    pub opens: Vec<(usize, bool)>,
}

impl PlacementProposal {
    /// The rows of each mate it writes ([`ProposedMate::rows`]).
    #[must_use]
    pub fn wrote(&self) -> Vec<Vec<usize>> {
        self.mates.iter().map(|mate| mate.rows.clone()).collect()
    }

    /// **The numbers and the formulas the bundle lets go of**, each with the
    /// name of what it set, but for the zeros: what the panel says as the
    /// change lands. Empty where nothing a person would miss goes. A number
    /// goes unsaid where the mates leave the copy as many freedoms as
    /// before: it is measured again on those, where the copy stands.
    #[must_use]
    pub fn lets_go(&self, doc: &Doc<ProfileProgram>) -> Vec<(&'static str, &Formula)> {
        let base = &self.door.base.constraints;
        let held = base.iter().filter(|c| c.value().is_some()).count();
        let along_a_flag = base
            .iter()
            .filter_map(Constraint::mate)
            .any(|mate| editor_core::mate::pin::side_kind(doc, &mate.on) == Some(VarKind::Flag));
        let fixed = self.retired.iter().filter(|_| self.values.len() < held);
        // A measured zero that rounding left is no number of a person's.
        let rounding =
            |by: &Formula| typed_number(doc, by).is_some_and(|(_, value)| value.abs() < 1e-12);
        (self.dropped.iter().chain(fixed))
            .map(|row| (freedom_name(&row.coord, along_a_flag), &row.by))
            .chain(self.offsets_gone.iter().map(|by| ("offset", by)))
            .filter(|(_, by)| !(constant_zero(doc, by) || rounding(by)))
            .collect()
    }

    /// **The one committed action**: the target and the bundle written
    /// whole ([`SessionOp::SetBundle`]). A mate whose `to` reads outside
    /// the target is refused there, naming both spaces.
    #[must_use]
    pub fn op(&self) -> SessionOp {
        SessionOp::SetBundle {
            placement: self.door.placement,
            base: self.door.base.clone(),
            target: self.target.clone(),
            constraints: self.bundle.clone(),
        }
    }
}

/// **A draft's bundle derived once and shared** by every reader of one
/// draft state ([`crate::session::DocSession::placement_proposal`]).
pub type Proposed = Arc<Result<PlacementProposal, PlacementError>>;

/// **A proposal with the landed document it was derived against**: one
/// value, so an offer cannot judge it against another document.
#[derive(Debug, Clone)]
pub struct LandedProposal<'d> {
    /// The landed document.
    pub doc: &'d Doc<ProfileProgram>,
    /// The draft's bundle derived against it.
    pub proposed: Proposed,
}

/// **What [`PlacementEditor::proposal`] reads of the tool**, and all it reads:
/// the proposal is derived from this value alone, so a memo keyed by it
/// (`DocSession::placement_proposal`) cannot miss an input.
#[derive(Debug, Clone, PartialEq)]
pub struct ProposalInputs(Option<DraftInputs>);

impl ProposalInputs {
    /// The placement the draft is of, `None` with none open.
    pub(crate) fn placement(&self) -> Option<RecipeNodeId> {
        self.0.as_ref().map(|draft| draft.door.placement)
    }
}

/// The draft's part of [`ProposalInputs`].
#[derive(Debug, Clone, PartialEq)]
struct DraftInputs {
    door: PlaceDoor,
    rows: Vec<MateRow>,
    typed: Vec<(Coord, Formula)>,
    target: PlaceTarget,
    struck_values: Vec<ConstraintId>,
    /// Whether the door is a datum's: its near sides are its own.
    datum: bool,
}

/// **A target as the editor's first row says it**: the space, and that
/// it is not the world where it is not ([`crate::spaces::Stands::target`]),
/// or "a new space".
#[must_use]
pub fn said_target(doc: &Doc<ProfileProgram>, target: &PlaceTarget) -> String {
    match target {
        PlaceTarget::NewSpace => "a new space".to_owned(),
        PlaceTarget::Space(space) => {
            crate::nodes::said_in(doc, &crate::spaces::Stands::at(doc, *space).target())
        }
    }
}

/// How many of the things one line names are said by name before the
/// rest are counted.
const NAMED: usize = 3;

/// `names` as one list, those past [`NAMED`] counted as `one` or `more`.
fn said_few(mut names: Vec<String>, one: &str, more: &str) -> String {
    let rest = names.split_off(names.len().min(NAMED));
    match rest.len() {
        0 => {}
        1 => names.push(format!("1 other {one}")),
        count => names.push(format!("{count} other {more}")),
    }
    crate::nodes::listed(&names)
}

/// **The body `read` reads, by name**: a split's by its half
/// ([`crate::nodes::spelled_body`]).
#[must_use]
pub fn said_body(doc: &Doc<ProfileProgram>, node: RecipeNodeId, read: &Operand) -> String {
    match crate::world::read_output(doc, read) {
        Some((at, Some(port))) => crate::nodes::spelled_body(doc, at, u32::from(port)),
        _ => crate::nodes::name_of(doc, node),
    }
}

/// **What an act leaves behind in `space`**, read off `after`, the
/// document it makes, whose run stands as `standing`: the bodies drawn
/// there still, each by its name. `None` where it leaves nothing.
#[must_use]
pub(crate) fn said_left(
    after: &Doc<ProfileProgram>,
    standing: &crate::world::RunStanding,
    space: VarId,
) -> Option<String> {
    let picture = crate::world::Picture::of(after, standing);
    let left: Vec<String> = picture
        .nodes()
        .into_iter()
        .filter(|&node| after.node_space(node) == Some(space))
        .map(|node| {
            let halves: Vec<u32> = pncad::select::SplitHalf::ALL
                .into_iter()
                .map(pncad::select::SplitHalf::output_body)
                .filter(|&half| picture.drawn.iter().any(|drawn| drawn.draws(node, half)))
                .collect();
            match halves[..] {
                [half] => crate::nodes::spelled_body(after, node, half),
                _ => crate::nodes::name_of(after, node),
            }
        })
        .collect();
    (!left.is_empty()).then(|| {
        format!(
            "leaves {} {}",
            said_few(left, "body", "bodies"),
            crate::nodes::said_in(after, &crate::spaces::Stands::at(after, space).within())
        )
    })
}

/// **The failures a person sees that an act raises**: what
/// [`said_broken`] says.
#[derive(Debug, Default)]
pub(crate) struct Raised {
    /// The nodes failing of themselves that did not.
    pub(crate) nodes: Vec<RecipeNodeId>,
    /// Whether the product fails, or fails otherwise than it did.
    pub(crate) product: bool,
    /// The bodies nothing uses that something did.
    pub(crate) unused: Vec<RecipeNodeId>,
}

impl Raised {
    /// Whether it raises none.
    pub(crate) fn is_empty(&self) -> bool {
        self.nodes.is_empty() && !self.product && self.unused.is_empty()
    }
}

/// **What an act breaks**, `raised` the failures of `after`, the document
/// it makes, that were not there before it: each node that `maintenance`
/// says it strands between two spaces, each other one no stranded one
/// explains, the product, and each body left unused.
#[must_use]
pub(crate) fn said_broken(
    after: &Doc<ProfileProgram>,
    maintenance: &[Maintenance],
    raised: &Raised,
) -> String {
    let stranded: Vec<RecipeNodeId> = maintenance
        .iter()
        .filter_map(|report| match report {
            Maintenance::StrandedSpace { node, .. } => Some(node.id()),
            _ => None,
        })
        .filter(|node| raised.nodes.contains(node))
        .collect();
    let explained = crate::world::at_and_after(after, &stranded);
    let named = |nodes: Vec<RecipeNodeId>, what: &str| {
        let mut names: Vec<String> = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for node in nodes.into_iter().filter(|&node| seen.insert(node)) {
            names.push(crate::nodes::name_of(after, node));
        }
        (!names.is_empty()).then(|| format!("leaves {} {what}", said_few(names, "node", "nodes")))
    };
    let failing: Vec<RecipeNodeId> = raised
        .nodes
        .iter()
        .copied()
        .filter(|node| !explained.contains(node))
        .collect();
    let parts: Vec<String> = named(stranded, "reading two spaces")
        .into_iter()
        .chain(named(failing, "failing"))
        .chain(raised.product.then(|| {
            let outside = maintenance
                .iter()
                .any(|report| matches!(report, Maintenance::ProductOutsideWorld { .. }));
            if outside {
                "leaves the product reading a body outside the world".to_owned()
            } else {
                "leaves the product failing".to_owned()
            }
        }))
        .chain(named(raised.unused.clone(), "used by nothing"))
        .collect();
    crate::nodes::listed(&parts)
}

/// **A face read as its plane**: `face`, a one-name face selection,
/// read plainly as the plane of that face — a plane mate's side, and
/// the plane a split or a mirror reads off a picked face
/// (`crate::session::ToolPlane::Face`).
pub(crate) fn plane_of(face: Operand) -> Operand {
    Operand::Pose(Box::new(pose::PoseDef::Plane { face }))
}

/// **What a pick opens the placement editor on**: a placement's
/// editor, Place on a body, or the wait for a split's half.
#[derive(Debug, Clone, PartialEq)]
enum Opening {
    /// The placement whose bundle the editor writes.
    Edit(RecipeNodeId),
    /// The body a Place inserts a placement of, and the space it stands
    /// in.
    Place(Operand, VarId),
    /// A split picked whole: two bodies, so the editor asks which half
    /// is the one placed ([`PlacementEditor::awaiting_half`]).
    Half(SpokenNode),
    /// A piece of a placed `⊔` that is a copy of its own: its placement
    /// and the group's, the piece's own first ([`PlaceAsk::Placement`]).
    Which(Vec<RecipeNodeId>),
}

/// Who asks which door a pick opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Purpose {
    /// A pick with nothing open, from any door.
    Opening,
    /// Which side a pick fills once the editor is open: the same route,
    /// ungated, since a pick that could open nothing is still read as on
    /// the copy or off it.
    Siding,
}

/// [`door_on`] of a drawn body no entity of which is picked.
fn body_door(
    doc: &Doc<ProfileProgram>,
    body: crate::nodes::DrawnBody,
) -> Result<Opening, Box<PlacementEvent>> {
    door_on(doc, body.node(), Some(body.body()), None, Purpose::Opening)
}

/// **The one rule for what a pick on `node` opens** (`body` the output a
/// viewport pick hit, `name` the entity it named), shared by every door
/// that opens the editor by a pick — the viewport and the graph — and by
/// its `on`/`to` routing:
///
/// - a placement or an instance, or a member A11's walk reaches through
///   `name` ([`member_of`]): its editor — a pick that lands on a copy
///   edits that copy's placement, and one on a pattern's member edits
///   the pattern's placement, which the panel names as the pattern
///   ([`PlacementEditor::prompt`]). An opening pick on a piece of a placed
///   `⊔` that stands through several placements asks which
///   ([`Opening::Which`]);
/// - a body picked as itself: Place, whether nothing places it yet or
///   the View pane shows it again beside its copies, so a second
///   placement is made the way the first one is;
/// - a split picked whole: the wait for its half ([`Opening::Half`]);
///   anything else that is no body: [`PlacementEvent::NotPlaceable`].
fn door_on(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    body: Option<u32>,
    name: Option<&StableName>,
    purpose: Purpose,
) -> Result<Opening, Box<PlacementEvent>> {
    let refused = |event| Err(Box::new(event));
    let gated = purpose != Purpose::Siding;
    match doc.node(node) {
        None if gated => {
            return refused(PlacementEvent::NotPlaceable {
                node: doc.spoken(node),
            });
        }
        Some(placement) if placement.bundle().is_some() => {
            let through = crate::world::placements_through(doc, node, name);
            return Ok(if gated && through.len() > 1 {
                Opening::Which(through)
            } else {
                Opening::Edit(node)
            });
        }
        Some(Node::Split { .. }) if gated && body.is_none() => {
            return Ok(Opening::Half(doc.spoken(node)));
        }
        _ => {}
    }
    // The walk's head may be a construction, which is no placement.
    if let Some(instance) = name
        .and_then(|name| member_of(doc, &SitedRef::new(node, name.clone())))
        .map(|member| member.instance)
        .filter(|&at| doc.node(at).is_some_and(Node::makes_a_copy))
    {
        return Ok(Opening::Edit(instance));
    }
    let read = seated_read(doc, node, body);
    let space = doc.operand_space(&read);
    match space {
        Some(space)
            if !gated
                || crate::session::admits_read(
                    doc,
                    &read,
                    crate::session::NodeKindWanted::Body,
                ) =>
        {
            Ok(Opening::Place(read, space))
        }
        _ => refused(PlacementEvent::NotPlaceable {
            node: doc.spoken(node),
        }),
    }
}

/// **The body a pick on `node` reads** (`body` the output a viewport
/// pick hit): the output the seat reads, as a body — what Place places
/// and whose space the target row's pick names.
fn seated_read(doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: Option<u32>) -> Operand {
    let (at, port) = crate::world::seat_read(doc, node, body);
    crate::session::as_body(doc, crate::seats::Output::named(port).read(at))
}

/// [`door_on`] of an entity pick.
fn door_picked(
    doc: &Doc<ProfileProgram>,
    pick: &MatePick,
    purpose: Purpose,
) -> Result<Opening, Box<PlacementEvent>> {
    door_on(
        doc,
        pick.node(),
        Some(pick.on().body()),
        Some(pick.name()),
        purpose,
    )
}

/// **The entity `pick` names as an `on` side reads it**: in the source a
/// `Place` reads (VARIABLES VR4), by the shape's own name for it (a copy
/// and a source carry the body's names), in the member of the source's
/// family it copies where it copies one ([`crate::world::copy_source`]);
/// an instance's or a body's own read otherwise, and a copy whose body
/// does not resolve as itself.
fn on_read(
    doc: &Doc<ProfileProgram>,
    ev: Option<&pncad::document::Evaluation<f64>>,
    pick: &MatePick,
) -> Option<(SitedRef, Operand)> {
    let picked = SitedRef::new(pick.node(), pick.name().clone());
    match doc.node(pick.node()) {
        Some(Node::Place { .. }) => {
            let copied = crate::world::copy_source(doc, pick.node(), pick.on().body());
            let (at, port) = copied.map_or((pick.node(), pick.on().body()), |copied| {
                (copied.operation, copied.body)
            });
            let (at, port) = crate::world::seat_read(doc, at, Some(port));
            // The `on` side selects in the source the placement reads
            // (`bracket.top`, VARIABLES VR4), a member of a family's source
            // in that member, so a redefinition of the source moves no
            // side's body.
            let body = match copied {
                Some(copied) => Operand::Var(copied.var),
                None => crate::seats::Output::named(port).read(at),
            };
            Some((
                SitedRef::new(at, pick.name().clone()),
                picked_read(doc, ev, body, pick)?,
            ))
        }
        Some(Node::InstantiatePart { .. }) => {
            let read = picked_read(doc, ev, Operand::Node(pick.node()), pick)?;
            Some((picked, read))
        }
        _ => Some((picked, crate::session::pick_read(doc, ev, pick)?)),
    }
}

/// **The entity `pick` names as a `to` side reads it**: on a copy, the
/// copy itself; on a drawn operation, the output picked
/// ([`crate::session::pick_read`]). Each reads one body
/// ([`crate::session::picked_selection`]): `None` where the pick is on a
/// family whose member no evaluation finds.
fn to_read(
    doc: &Doc<ProfileProgram>,
    ev: Option<&pncad::document::Evaluation<f64>>,
    pick: &MatePick,
) -> Option<(SitedRef, Operand)> {
    let picked = SitedRef::new(pick.node(), pick.name().clone());
    let read = match doc.node(pick.node()) {
        Some(copy) if copy.makes_a_copy() => {
            picked_read(doc, ev, Operand::Node(pick.node()), pick)?
        }
        _ => crate::session::pick_read(doc, ev, pick)?,
    };
    Some((picked, read))
}

/// The one-name selection of `pick`'s entity in `body`, read as one
/// body ([`crate::session::picked_selection`]).
fn picked_read(
    doc: &Doc<ProfileProgram>,
    ev: Option<&pncad::document::Evaluation<f64>>,
    body: Operand,
    pick: &MatePick,
) -> Option<Operand> {
    let (body, names) = crate::session::picked_selection(doc, ev, body, vec![pick.name().clone()])?;
    Some(Operand::select(body, names))
}

/// **The loaded turn carried onto the turn freedom `coord`**, where the
/// kernel states the two one rotation about one line
/// ([`editor_core::mate::spin_as_chain_turn`]): the spin about a loaded
/// chart's direction onto the new chain's `z`, or a loaded chain's `z`
/// onto the new chart's spin. The value is written `s·v + q·¼`, `s` the
/// sign and `q` the exact quarter turns between the two freedoms' zeros;
/// onto a chart, only where the loaded chain's other turns are the
/// chart's own, exactly, so the copy stands where the seat stands it.
/// `None` where no loaded value carries; a constant never does, it is
/// measured again.
///
/// # Errors
///
/// [`PlacementError::Unwritable`] where the quarter turns write no value.
#[allow(clippy::too_many_arguments)]
fn carried_turn(
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    tol: Tol,
    coord: Coord,
    coords: &[Coord],
    loaded: &[(ConstraintId, &Value<Formula>)],
    landed: &[ConstraintId],
    seated: Option<&seat::Seat>,
    placement: RecipeNodeId,
    base_chart: Option<ConstraintId>,
    orient: Option<Orientation>,
) -> Option<Result<(ConstraintId, Formula), PlacementError>> {
    let free = |id: &ConstraintId, v: &Value<Formula>| {
        !landed.contains(id) && !coords.contains(&v.coord) && !written_constant(doc, placement, *id)
    };
    let (id, v, turn, onto_chart) = match coord {
        // A spin about a loaded chart's direction onto the new chain.
        Coord::Spin(Some(axis)) => {
            let (id, v) = loaded
                .iter()
                .find(|(id, v)| v.coord == Coord::SPIN && free(id, v))?;
            let turn = seat::loaded_chain_turn(doc, ev, placement, base_chart?, coords, tol)?;
            (turn.axis == axis).then_some((*id, *v, turn, false))?
        }
        // A loaded chain's last turn onto the new chart's spin.
        Coord::Spin(None) => {
            let chain: Vec<Coord> = loaded.iter().map(|(_, v)| v.coord.clone()).collect();
            let turn = seated?.chain_turn(orient, &chain)?;
            let (id, v) = loaded
                .iter()
                .find(|(id, v)| v.coord == Coord::Spin(Some(turn.axis)) && free(id, v))?;
            // The chain's other turns must be the chart's own, exactly.
            let inner = [
                (TargetAxisX, turn.quarters[0]),
                (TargetAxisY, turn.quarters[1]),
            ];
            let exact = inner.iter().all(|&(axis, q)| {
                loaded
                    .iter()
                    .find(|(_, w)| w.coord == Coord::Spin(Some(axis)))
                    .and_then(|(_, w)| {
                        let held = doc.resolve(&w.by).ok()?;
                        pncad::document::eval::<f64>(&held, doc.nominal_env()).ok()
                    })
                    .is_some_and(|at| at == quarter_angle(q))
            });
            exact.then_some((*id, *v, turn, true))?
        }
        Coord::Slide(_) | Coord::SlideAlong(_) | Coord::SpinAbout(_) => return None,
    };
    let signed = if turn.sign > 0 {
        Some(v.by.clone())
    } else {
        Formula::neg(v.by.clone()).ok()
    };
    // Onto the chain: `γ = s·θ + q_z`; onto the chart: `θ = s·(γ − q_z)`.
    let q = if onto_chart {
        -turn.sign * turn.quarters[2]
    } else {
        turn.quarters[2]
    };
    let carried = signed.and_then(|signed| match quarter_turns(q) {
        None => Some(signed),
        Some(offset) => Formula::add(signed, offset.ok()?).ok(),
    });
    Some(
        carried
            .map(|by| (id, by))
            .ok_or(PlacementError::Unwritable {
                coord,
                by: quarter_angle(q),
            }),
    )
}

use pncad::document::TargetAxis::{X as TargetAxisX, Y as TargetAxisY};

/// `q` quarter turns as an angle, exactly as the chain read writes it.
fn quarter_angle(q: i32) -> f64 {
    match q.rem_euclid(4) {
        0 => 0.0,
        1 => core::f64::consts::FRAC_PI_2,
        2 => core::f64::consts::PI,
        _ => -core::f64::consts::FRAC_PI_2,
    }
}

/// **`q` quarter turns as a value**, written exactly (`turn/4`, `turn/2`,
/// `-turn/4`); `None` for none.
fn quarter_turns(q: i32) -> Option<Result<Formula, pncad::document::DimensionError>> {
    let turn = |den| Formula::turn_over(den);
    match q.rem_euclid(4) {
        0 => None,
        1 => Some(turn(4)),
        2 => Some(turn(2)),
        _ => Some(turn(4).and_then(Formula::neg)),
    }
}

/// **A value row's formula as the person reads it**: a named variable
/// by its name, a typed number as the number and unit it was typed in,
/// an expression as written ([`Doc::unparse`]) — never a variable's raw
/// id. What the panel's field shows and a typed edit starts from.
///
/// A typed number is the field's own number, so it is spelled as every
/// editable field spells its value ([`crate::props::FieldNumber::text`]):
/// exactly, positionally at every magnitude, so `0.00004 mm` re-opens as
/// `0.00004 mm` and not `4e-5 mm`. A number with a distribution written
/// on it, and every other formula, is its source as written.
#[must_use]
pub fn value_text(doc: &Doc<ProfileProgram>, by: &Formula) -> String {
    if let Some(number) = typed_number(doc, by)
        .and_then(|(unit, value)| crate::props::shown_value(Some(unit), value).ok())
    {
        return format!(
            "{} {}",
            number.seed(),
            number.unit().map_or("", |unit| unit.symbol())
        );
    }
    // A variable `doc` does not hold yet, for a change still landing,
    // reads as a value still to come.
    match by.as_var() {
        Some(var) if doc.var_name(var).is_none() && doc.var(var).is_none() => {
            VALUE_TO_COME.to_owned()
        }
        _ => doc.unparse(by),
    }
}

/// **Whether a formula is the constant `0`**: as written, or read from a
/// variable of its own that is defined as it, which is what a bundle
/// holds of a freedom nobody has set.
pub(crate) fn constant_zero(doc: &Doc<ProfileProgram>, by: &Formula) -> bool {
    by.is_zero()
        || by
            .as_var()
            .filter(|&var| doc.var_name(var).is_none())
            .and_then(|var| doc.var(var)?.def().defined())
            .is_some_and(pncad::document::Expr::is_zero)
}

/// **The number a formula is, where it is one alone**: the unit it was
/// typed in and its value, canonical. A value read from a variable of
/// its own (VR2: one reader, no name) is that variable's number; its id
/// is the formula text's, never a person's. `None` for an expression, a
/// named variable, a number with a distribution written on it, and the
/// constant `0`.
pub(crate) fn typed_number(
    doc: &Doc<ProfileProgram>,
    by: &Formula,
) -> Option<(pncad::quantity::UnitDef, f64)> {
    let in_a_unit = |(unit, value): (pncad::quantity::UnitDef, f64)| {
        (unit.as_length().is_some() || unit.as_angle().is_some()).then_some((unit, value))
    };
    if let Some(quantity) = by.as_quantity() {
        return quantity
            .distribution()
            .is_none()
            .then(|| (quantity.unit(), quantity.value()))
            .and_then(in_a_unit);
    }
    let var = by.as_var().filter(|&var| doc.var_name(var).is_none())?;
    match doc.var(var)?.def().free()? {
        pncad::document::FreeVar::Continuous {
            value,
            display_unit,
            distribution: None,
            ..
        } => in_a_unit((display_unit.def(), *value)),
        _ => None,
    }
}

/// What a value field shows for a value whose variable the document
/// does not hold yet: a change that writes it is still landing.
pub(crate) const VALUE_TO_COME: &str = "…";

/// **What a person typed in `coord`'s field, as its value**: the text
/// read by the one parse every text door runs
/// (`crate::session::parse_text`), at the freedom's dimension.
///
/// # Errors
///
/// [`TypedValueError`]: text that does not parse, or a quantity of
/// another dimension.
pub fn typed_value(
    doc: &Doc<ProfileProgram>,
    coord: Coord,
    text: &str,
) -> Result<Formula, TypedValueError> {
    typed_at(doc, text, coord.dimension())?
        .map_err(|found| TypedValueError::Dimension { coord, found })
}

/// **What a person typed in a mate row's offset field, as its offset**
/// ([`PlacementEditor::set_offset`]): `None` for a field left empty, which
/// takes the offset off; otherwise the text read as [`typed_value`]
/// reads it, a `Length`.
///
/// # Errors
///
/// [`TypedValueError`]: text that does not parse, or a quantity of
/// another dimension than a length.
pub fn typed_offset(
    doc: &Doc<ProfileProgram>,
    text: &str,
) -> Result<Option<Formula>, TypedValueError> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    typed_at(doc, text, Dimension::Length)?
        .map(Some)
        .map_err(|found| TypedValueError::OffsetDimension { found })
}

/// `text` read at `wanted`, or the dimension it read at instead.
fn typed_at(
    doc: &Doc<ProfileProgram>,
    text: &str,
    wanted: Dimension,
) -> Result<Result<Formula, Dimension>, TypedValueError> {
    let by = crate::session::parse_text(doc, text).map_err(TypedValueError::Parse)?;
    // A lone `0` is every dimension's zero (`Formula::is_zero`): the
    // text a zero value's field shows ([`value_text`]) reads back as that
    // zero.
    if by.dim() != wanted && by.is_zero() {
        return Ok(Ok(Formula::zero(wanted)));
    }
    Ok(if by.dim() == wanted {
        Ok(by)
    } else {
        Err(by.dim())
    })
}

/// Why a value field takes nothing from what was typed or dragged in it
/// (closed enum, D4 ¶3).
#[derive(Debug)]
pub enum TypedValueError {
    /// The text does not parse, said as the slot door says it.
    Parse(crate::session::ParseRefusal),
    /// The text is a quantity of another dimension than the freedom's.
    Dimension {
        /// The freedom.
        coord: Coord,
        /// The dimension typed.
        found: Dimension,
    },
    /// The text of an offset field is a quantity of another dimension
    /// than a length.
    OffsetDimension {
        /// The dimension typed.
        found: Dimension,
    },
    /// The field was dragged, and an expression drives its number.
    Driven {
        /// What the number is of.
        name: &'static str,
        /// The expression, as written.
        written: String,
    },
}

impl core::fmt::Display for TypedValueError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let other =
            |f: &mut core::fmt::Formatter<'_>, what: &str, wanted: Dimension, found: Dimension| {
                let [wants, reads] = [wanted, found].map(|dimension| {
                    let word = dimension.to_string();
                    format!("{} {word}", article(&word))
                });
                write!(f, "the {what} is {wants}, and the text is {reads}")
            };
        match self {
            Self::Parse(refusal) => write!(f, "{refusal}"),
            Self::Dimension { coord, found } => other(f, coord.name(), coord.dimension(), *found),
            Self::OffsetDimension { found } => other(f, "offset", Dimension::Length, *found),
            Self::Driven { name, written } => write!(
                f,
                "the {name} is driven by `{written}`, so it is not dragged: type over it instead"
            ),
        }
    }
}

impl crate::nodes::Plain for TypedValueError {}

impl core::error::Error for TypedValueError {}

impl PlacementEditor {
    /// An editor holding nothing: the first pick opens it.
    #[must_use]
    pub fn new() -> Self {
        Self {
            draft: None,
            placing: None,
            asking: None,
            chosen: None,
            picking_target: false,
            awaiting_half: None,
            made: 0,
            landed_as: Vec::new(),
        }
    }

    /// **The editor on `placement`**, its bundle loaded as authored:
    /// one row per mate, each as written.
    ///
    /// # Errors
    ///
    /// [`PlacementError::NotAPlacement`] for a node that is none.
    pub fn edit(
        doc: &Doc<ProfileProgram>,
        placement: RecipeNodeId,
    ) -> Result<Self, PlacementError> {
        let Some(_) = doc.node(placement).and_then(Node::bundle) else {
            return Err(PlacementError::NotAPlacement {
                node: crate::nodes::Named::of(doc, placement),
            });
        };
        Ok(Self::loaded(doc, placement))
    }

    /// **[`Self::edit`] with picks going to its first mate row**, whose
    /// `kind` a row added next takes too.
    ///
    /// # Errors
    ///
    /// [`Self::edit`]'s.
    pub fn edit_first_mate(
        doc: &Doc<ProfileProgram>,
        placement: RecipeNodeId,
        kind: VarKind,
    ) -> Result<Self, PlacementError> {
        let mut tool = Self::edit(doc, placement)?;
        tool.chosen = Some(kind);
        tool.focus(0);
        Ok(tool)
    }

    /// The editor on `placement`, a node [`Self::edit`] has checked is
    /// one.
    fn loaded(doc: &Doc<ProfileProgram>, placement: RecipeNodeId) -> Self {
        let Some(base) = crate::session::held_placement(doc, placement) else {
            unreachable!("`Self::edit` checked the node is a placement")
        };
        let rows: Vec<MateRow> = base
            .constraints
            .iter()
            .filter_map(|c| Some((c.id, c.mate()?)))
            .flat_map(|(id, mate)| MateRow::loaded_rows(doc, placement, id, mate))
            .collect();
        let Some(space) = doc.node_space(placement) else {
            unreachable!("an admitted placement's target reads a space")
        };
        Self {
            draft: Some(PlaceDraft {
                target: PlaceTarget::Space(space),
                loaded_target: PlaceTarget::Space(space),
                door: PlaceDoor { placement, base },
                said: Named::of(doc, placement),
                loaded_rows: rows.clone(),
                rows,
                typed: Vec::new(),
                active: None,
                focused_while_landing: false,
                just_landed: None,
                struck_values: Vec::new(),
                offer: Offer::Quiet,
                wrote: Vec::new(),
                datum: doc.node(placement).is_some_and(Node::is_datum),
            }),
            ..Self::new()
        }
    }

    /// **What `opening` names, open**: the editor on a placement, a
    /// Place waiting to be taken, or the wait for a split's half. The
    /// opening seats nothing: it only chooses the placement.
    fn open(&mut self, doc: &Doc<ProfileProgram>, opening: Opening) {
        self.awaiting_half = None;
        self.asking = None;
        match opening {
            Opening::Edit(placement) => {
                self.reload(doc, placement);
            }
            Opening::Place(body, space) => self.placing = Some((body, space)),
            Opening::Half(split) => {
                self.draft = None;
                self.awaiting_half = Some(Box::new(split));
            }
            Opening::Which(placements) => self.asking = Some(PlaceAsk::Placement(placements)),
        }
    }

    /// **A node picked whole**, in the graph. With nothing open it opens
    /// the editor by [`door_on`]'s rule, as a pick in the picture does:
    /// a copy's placement, a pattern's for a member of it, Place on a
    /// body, the wait for a half on a split. With the editor open, a
    /// datum picked whole is a far side ([`Self::pick_datum`]) and any
    /// other node is no pick of it.
    pub fn pick_node(
        &mut self,
        doc: &Doc<ProfileProgram>,
        node: RecipeNodeId,
    ) -> Option<PlacementEvent> {
        if self.draft.is_some() {
            if !doc.node(node).is_some_and(Node::is_datum) {
                return Some(PlacementEvent::NotADatum {
                    node: doc.spoken(node),
                });
            }
            return self.pick_datum(doc, node);
        }
        self.opened(doc, door_on(doc, node, None, None, Purpose::Opening))
    }

    /// **One body of a node that draws several, selected**: with nothing
    /// open it opens as a pick on that body does; open, it is no pick.
    pub(crate) fn pick_body(
        &mut self,
        doc: &Doc<ProfileProgram>,
        body: crate::nodes::DrawnBody,
    ) -> Option<PlacementEvent> {
        if self.draft.is_some() {
            return None;
        }
        self.opened(doc, body_door(doc, body))
    }

    /// **Whether a pick of `selection` opens the editor on something**,
    /// with nothing open: [`door_on`]'s rule, by the pick each kind of
    /// selection is ([`Self::pick`], [`Self::pick_node`]).
    pub(crate) fn opens_on(
        doc: &Doc<ProfileProgram>,
        selection: &crate::session::Selection,
    ) -> bool {
        Self::opening_of(doc, selection).is_some()
    }

    /// What a pick of `selection` opens with nothing open, if anything.
    fn opening_of(
        doc: &Doc<ProfileProgram>,
        selection: &crate::session::Selection,
    ) -> Option<Opening> {
        use crate::session::Selection;
        let picked = |pick: MatePick| door_picked(doc, &pick, Purpose::Opening);
        match selection {
            Selection::Face(face) => picked(face.clone().into()).ok(),
            Selection::Edge(edge) => picked(edge.clone().into()).ok(),
            Selection::Vertex(vertex) => picked(vertex.clone().into()).ok(),
            Selection::Node(node) => door_on(doc, *node, None, None, Purpose::Opening).ok(),
            Selection::Body(body) => body_door(doc, *body).ok(),
            Selection::None | Selection::Variable(_) => None,
        }
    }

    /// **The Place a pick of `selection` asks for**: the body and the
    /// space it goes into, where the pick places one rather than opening
    /// an editor or a question.
    pub(crate) fn places(
        doc: &Doc<ProfileProgram>,
        selection: &crate::session::Selection,
    ) -> Option<(Operand, VarId)> {
        match Self::opening_of(doc, selection)? {
            Opening::Place(body, space) => Some((body, space)),
            Opening::Edit(_) | Opening::Half(_) | Opening::Which(_) => None,
        }
    }

    /// **The Place of [`Self::places`], asked for**, as the pick asks for
    /// it: [`Self::take_place`] answers it.
    pub(crate) fn place_picked(
        &mut self,
        doc: &Doc<ProfileProgram>,
        selection: &crate::session::Selection,
    ) {
        if let Some((body, space)) = Self::places(doc, selection) {
            self.open(doc, Opening::Place(body, space));
        }
    }

    /// The editor opened by what [`door_on`] found, or what it said
    /// instead.
    fn opened(
        &mut self,
        doc: &Doc<ProfileProgram>,
        found: Result<Opening, Box<PlacementEvent>>,
    ) -> Option<PlacementEvent> {
        match found {
            Ok(opening) => {
                self.open(doc, opening);
                None
            }
            Err(event) => Some(*event),
        }
    }

    /// **The split picked whole that waits for its half**, if one does.
    #[must_use]
    pub fn awaiting_half(&self) -> Option<&SpokenNode> {
        self.awaiting_half.as_deref()
    }

    /// **The half the waiting split is placed as**: the editor opens on
    /// it by [`door_on`]'s rule, a Place of a half nothing places yet.
    /// Answers what it says instead where the half opens nothing.
    pub fn choose_half(
        &mut self,
        doc: &Doc<ProfileProgram>,
        half: pncad::select::SplitHalf,
    ) -> Option<PlacementEvent> {
        let split = self.awaiting_half.as_ref()?.id();
        let found = door_on(
            doc,
            split,
            Some(u32::from(half.port())),
            None,
            Purpose::Opening,
        );
        self.opened(doc, found)
    }

    /// **The Place a pick asked for**, taken: one placement of the body
    /// into the space it stands in ([`SessionOp::Place`]), through the
    /// source it shares ([`crate::world::source_to_place`]). Where that
    /// source is anonymous and read already, or several sources read the
    /// body, the Place waits on the person instead ([`Self::asking`]). The
    /// editor opens on the placement it makes ([`Self::placed`]).
    pub fn take_place(&mut self, doc: &Doc<ProfileProgram>) -> Option<SessionOp> {
        let (body, space) = self.placing.take()?;
        match crate::world::place_asks(doc, &body) {
            crate::world::PlaceAsks::Source(sources) => {
                self.asking = Some(PlaceAsk::Source {
                    body,
                    space,
                    sources,
                });
                None
            }
            crate::world::PlaceAsks::Name(source) => {
                self.asking = Some(PlaceAsk::Name {
                    body,
                    space,
                    source,
                    text: String::new(),
                });
                None
            }
            crate::world::PlaceAsks::Nothing => Some(SessionOp::Place {
                body,
                target: Operand::Var(space),
                name: None,
            }),
        }
    }

    /// **What the Place waits on**, if anything ([`PlaceAsk`]).
    #[must_use]
    pub fn asking(&self) -> Option<&PlaceAsk> {
        self.asking.as_ref()
    }

    /// The name field's text, where the Place asks for a name.
    pub fn name_text_mut(&mut self) -> Option<&mut String> {
        match &mut self.asking {
            Some(PlaceAsk::Name { text, .. }) => Some(text),
            _ => None,
        }
    }

    /// **The Place named `name`**: the asked Place, sharing the source
    /// under the name the person typed.
    pub fn place_named(&mut self, name: pncad::document::VarName) -> Option<SessionOp> {
        match self.asking.take() {
            Some(PlaceAsk::Name { body, space, .. }) => Some(SessionOp::Place {
                body,
                target: Operand::Var(space),
                name: Some(name),
            }),
            other => {
                self.asking = other;
                None
            }
        }
    }

    /// **The Place of the source the person chose** among several: placed
    /// through it, asking for its name where it is anonymous.
    pub fn place_through(&mut self, doc: &Doc<ProfileProgram>, source: VarId) -> Option<SessionOp> {
        let Some(PlaceAsk::Source { space, .. }) = self.asking.take() else {
            return None;
        };
        self.placing = Some((Operand::Var(source), space));
        self.take_place(doc)
    }

    /// **The placement the person chose** among those the picked piece
    /// stands through ([`PlaceAsk::Placement`]): the editor opens on it.
    pub fn edit_chosen(&mut self, doc: &Doc<ProfileProgram>, placement: RecipeNodeId) {
        let asked = matches!(
            &self.asking,
            Some(PlaceAsk::Placement(placements)) if placements.contains(&placement)
        );
        if asked {
            self.open(doc, Opening::Edit(placement));
        }
    }

    /// The question abandoned.
    pub fn cancel_ask(&mut self) {
        self.asking = None;
    }

    /// **A Place landed**: the editor opens on `placement`, the
    /// placement it made, with no mate row — every mate is added here.
    pub fn placed(&mut self, doc: &Doc<ProfileProgram>, placement: RecipeNodeId) {
        self.reload(doc, placement);
    }

    /// **The editor on `placement` loaded afresh from `doc`**, keeping
    /// the kind the person last chose — every reload's one spelling. The
    /// focused row stays focused where the bundle still holds its mate,
    /// so the next pick goes where it would have gone; else none is.
    /// Each mate still there keeps what it was given beside the bundle
    /// ([`MateRow::given_beside`]). Answers whether `placement` is one;
    /// the editor holds nothing when it is not.
    fn reload(&mut self, doc: &Doc<ProfileProgram>, placement: RecipeNodeId) -> bool {
        let chosen = self.chosen;
        let focused = self
            .active()
            .and_then(|at| self.rows().get(at))
            .map(MateRow::key)
            .filter(Result::is_ok);
        // As loaded, not as drafted: a reload drops the draft's changes.
        let given = self
            .draft
            .take()
            .map(|draft| draft.loaded_rows)
            .unwrap_or_default();
        match Self::edit(doc, placement) {
            Ok(mut reloaded) => {
                if let Some(draft) = &mut reloaded.draft {
                    draft.active =
                        focused.and_then(|key| draft.rows.iter().position(|row| row.key() == key));
                    for row in draft.rows.iter_mut().chain(&mut draft.loaded_rows) {
                        if let Some(was) = given.iter().find(|was| was.key() == row.key()) {
                            row.given_beside(was.flip, was.offset.as_ref());
                        }
                    }
                }
                *self = Self {
                    chosen,
                    made: self.made,
                    ..reloaded
                };
                true
            }
            Err(_) => false,
        }
    }

    /// **The editor on `mate`'s placement, that mate struck out** —
    /// the Properties pane's `remove` on a mate, a change offered as every
    /// other is: the freed values are measured where the copy stands.
    ///
    /// # Errors
    ///
    /// As [`Self::edit`]'s, and [`PlacementError::NotAMate`] for a
    /// constraint that is no mate of the bundle.
    pub fn edit_striking(doc: &Doc<ProfileProgram>, mate: MateRef) -> Result<Self, PlacementError> {
        let mut tool = Self::edit(doc, mate.placement)?;
        let Some(draft) = tool.draft.as_mut() else {
            unreachable!("the editor holds a draft")
        };
        let mut found = false;
        for row in &mut draft.rows {
            if row.loaded() == Some(mate.id) {
                (row.struck, found) = (true, true);
            }
        }
        if !found {
            return Err(PlacementError::NotAMate { mate });
        }
        draft.offer.changed();
        Ok(tool)
    }

    /// **A row holding `mate` as written**, made the active one — a
    /// mate an API caller states rather than picks
    /// ([`SessionOp::AddMate`]).
    pub fn add_written(&mut self, doc: &Doc<ProfileProgram>, mate: &Mate<Formula>) {
        self.make(Some(doc), Change::AddWritten(mate.clone()));
    }

    /// The door the draft is on, `None` before the first pick.
    #[must_use]
    pub fn door(&self) -> Option<&PlaceDoor> {
        self.draft.as_ref().map(|draft| &draft.door)
    }

    /// The mate rows, in order.
    #[must_use]
    pub fn rows(&self) -> &[MateRow] {
        self.draft.as_ref().map_or(&[], |draft| &draft.rows)
    }

    /// Where the row `key` stands among [`Self::rows`], while it is there
    /// and not struck out.
    pub(crate) fn live_row(&self, key: RowKey) -> Option<usize> {
        self.rows()
            .iter()
            .position(|row| row.key() == key && !row.struck())
    }

    /// The row picks go to, `None` while none is focused: the next pick
    /// starts a new row.
    #[must_use]
    pub fn active(&self) -> Option<usize> {
        self.draft.as_ref().and_then(|draft| draft.active)
    }

    /// **Whether row `row` is new and a seat of it still empty**: marked
    /// incomplete, and no part of the placement yet
    /// ([`MateRow`]'s rule).
    #[must_use]
    pub fn incomplete(&self, row: usize) -> bool {
        self.draft
            .as_ref()
            .is_some_and(|draft| draft.rows.get(row).is_some_and(|mate| mate.incomplete()))
    }

    /// The kind the active row reads, or, with none focused, the one a
    /// row added empty opens with: the last the person chose, else a
    /// plane.
    #[must_use]
    pub fn active_kind(&self) -> VarKind {
        self.active()
            .and_then(|at| self.rows().get(at))
            .map_or(self.chosen.unwrap_or(VarKind::Plane), MateRow::kind)
    }

    /// **What the picture lights for row `row`** ([`crate::marks::Held::pairs`]):
    /// what each seat of each side reads, in the seat's role.
    #[must_use]
    pub fn pairs(&self, row: usize) -> Vec<Paired> {
        self.seat_lights(row)
            .into_iter()
            .flat_map(|(.., lights)| lights)
            .collect()
    }

    /// **What each seat of row `row` reads, and what the picture lights for
    /// it** ([`Self::seat_reads`]): the second of a flag's or a pivot's two
    /// drawn as the pose it makes beside the first ([`Paired::beside`]).
    #[allow(clippy::type_complexity)]
    fn seat_lights(
        &self,
        row: usize,
    ) -> Vec<(MateSide, Option<MateSeat>, SeatRead<'_>, Vec<Paired>)> {
        let Some(kind) = self.rows().get(row).map(MateRow::kind) else {
            return Vec::new();
        };
        let mut out: Vec<(MateSide, Option<MateSeat>, SeatRead<'_>, Vec<Paired>)> = Vec::new();
        for (side, seat, read) in self.seat_reads(row) {
            let mut lights = self.lights(row, seat, &read);
            if let (Some((of, Some(_), _, first)), [second]) = (out.last(), &mut lights[..])
                && let ([first], true) = (first.as_slice(), *of == side && seat.is_some())
            {
                second.beside(kind, first);
            }
            out.push((side, seat, read, lights));
        }
        out
    }

    /// **What the cursor may pick**: with a placement open and no row
    /// focused, what any kind of mate reads, since the pick says the kind
    /// of the row it starts; else what the row's kind reads
    /// ([`pick_kinds`]), a pick that opens the editor or chooses the
    /// target seating nothing.
    #[must_use]
    pub fn pick_kinds(&self) -> PickKinds {
        if self.draft.is_none() || self.picking_target || self.active().is_some() {
            return pick_kinds(self.active_kind());
        }
        pick_kinds_of(&[
            PickedKind::Face,
            PickedKind::Edge,
            PickedKind::Vertex,
            PickedKind::Datum,
        ])
    }

    /// **The row the picture lights**: the focused one, or, with none
    /// focused, the one that last landed, so what was brought together
    /// stays marked where it stands until the next pick.
    #[must_use]
    pub fn lit_row(&self) -> Option<usize> {
        let draft = self.draft.as_ref()?;
        draft
            .active
            .or(draft.just_landed)
            .filter(|&at| at < draft.rows.len())
    }

    /// **Whether the picture lights row `row`**: the one it lights
    /// ([`Self::lit_row`]), and with it, where that one just landed, every
    /// pair of its mate.
    #[must_use]
    pub fn lights_row(&self, row: usize) -> bool {
        let rows = self.rows();
        let (Some(lit), Some(of)) = (self.lit_row(), rows.get(row)) else {
            return false;
        };
        row == lit || (self.active().is_none() && of.pairs_with(&rows[lit]))
    }

    /// What the picture lights for the rows it does ([`Self::lights_row`]).
    #[must_use]
    pub fn lit_pairs(&self) -> Vec<Paired> {
        (0..self.rows().len())
            .filter(|&row| self.lights_row(row))
            .flat_map(|row| self.pairs(row))
            .collect()
    }

    /// **What a click on `over` would do to a seat**, by the seat
    /// ([`MateSeat::filled_by`]) and the kind the click itself goes by:
    /// the focused row's, or, with none focused, the one a new row takes
    /// ([`Self::pick_drawn`]). `None` where the click fills no seat: no
    /// placement is open, the pick chooses the target, a profile, which no
    /// mate reads, or what is hovered moves with the copy
    /// ([`Self::no_far_side`]).
    #[must_use]
    pub fn offered(
        &self,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
        over: &Hovered,
    ) -> Option<Offered> {
        let draft = self.draft.as_ref().filter(|_| !self.picking_target)?;
        let clicked = Clicked::of(over, landed)?;
        if landed.is_some_and(|(doc, _)| self.declines(doc, &clicked)) {
            return None;
        }
        let row = draft.active.and_then(|at| Some((at, draft.rows.get(at)?)));
        let kind = row.map_or_else(|| clicked.starts(self.chosen), |(_, row)| row.kind());
        let side = match (&clicked, landed) {
            (Clicked::Entity(pick, _), Some((doc, _))) if self.is_on_copy(doc, pick) => {
                MateSide::On
            }
            _ => MateSide::To,
        };
        let holds = row.map(|(at, row)| (row.side(side), draft.misfit(at, side)));
        let Some((seat, gives)) = clicked.read_as(kind, holds) else {
            let word = MATE_KINDS
                .iter()
                .find(|(of, _)| *of == kind)
                .map_or("", |&(_, word)| word);
            let asks: Vec<String> = MateSeat::of(kind)
                .iter()
                .map(|&seat| match seat.name() {
                    Some(name) => format!("{name}: {}", seat_asks(kind, seat)),
                    None => seat_asks(kind, seat),
                })
                .collect();
            let whose = match row {
                Some((at, _)) => format!("{}, {word},", self.numbered(at)),
                None => format!("a new {word} mate"),
            };
            return Some(Offered::Unread(format!(
                "{whose} reads nothing here: {}",
                asks.join("; ")
            )));
        };
        let mut pair = Paired {
            role: seat_pair(kind, seat),
            what: clicked.referent(),
            gives,
        };
        // Drawn as it will be once seated, beside what the side holds.
        let reads = row.map_or_else(Vec::new, |(at, _)| self.seat_lights(at));
        let held = reads.iter().find_map(|(of, at, _, lights)| {
            let first = MateSeat::of(kind).first().copied();
            (*of == side && *at == first && first != Some(seat)).then_some(lights.as_slice())
        });
        if let Some([first]) = held {
            pair.beside(kind, first);
        }
        Some(Offered::Seats(pair))
    }

    /// **The drawn vertices the focused row's empty point seats could
    /// take**: of `vertices`, those on a side with a seat that holds
    /// nothing and reads a vertex ([`MateReading::of`]), and none that
    /// can be no far side ([`Self::no_far_side`]); beside a pivot's face,
    /// that face's own corners alone, as `ev`, the evaluation they are
    /// drawn from, has them, and none while it cannot say them. None while
    /// no row is focused, or while a pick chooses the target.
    #[must_use]
    pub fn point_candidates(
        &self,
        doc: &Doc<ProfileProgram>,
        ev: Option<&Evaluation<f64>>,
        vertices: impl Iterator<Item = VertexSelection>,
    ) -> Vec<VertexSelection> {
        let Some((draft, row)) = self
            .draft
            .as_ref()
            .and_then(|draft| Some((draft, draft.rows.get(draft.active?)?)))
            .filter(|_| !self.picking_target)
        else {
            return Vec::new();
        };
        let asks = |side: MateSide| {
            let empty = row.side(side).empty_seats();
            MateSeat::of(row.kind).iter().any(|&seat| {
                empty.contains(&seat)
                    && MateReading::of(row.kind, seat, EntityKind::Vertex).is_some()
            })
        };
        let (on, to) = (!draft.datum && asks(MateSide::On), asks(MateSide::To));
        if !on && !to {
            return Vec::new();
        }
        let moves = self.moves_with_the_copy(doc);
        let faces = [MateSide::On, MateSide::To].map(|side| self.pivot_corners(side, ev?));
        let of_its_face = |face: &Option<(DrawnBody, Vec<StableName>)>,
                           vertex: &VertexSelection| {
            face.as_ref()
                .is_none_or(|(on, corners)| *on == vertex.on() && corners.contains(&vertex.name))
        };
        vertices
            .filter(|vertex| {
                let [on_face, to_face] = &faces;
                if self.is_on_copy(doc, &MatePick::from(vertex.clone())) {
                    on && of_its_face(on_face, vertex)
                } else {
                    to && !moves.contains(&vertex.node) && of_its_face(to_face, vertex)
                }
            })
            .collect()
    }

    /// The drawn body of the flat face the focused row's `side` reads a
    /// pivot's axis off, and that face's corners in `ev`, none where it has
    /// none there, as while its body is worked out; `None` where the side
    /// reads no such face.
    fn pivot_corners(
        &self,
        side: MateSide,
        ev: &Evaluation<f64>,
    ) -> Option<(DrawnBody, Vec<StableName>)> {
        let at = self.active()?;
        let axis = self.rows()[at].side(side).pivot_axis();
        axis.filter(|&axis| axis == ReadPose::Plane)?;
        let lights = self.seat_lights(at).into_iter().find_map(|read| {
            let (of, seat, _, lights) = read;
            ((of, seat) == (side, Some(MateSeat::Axis))).then_some(lights)
        })?;
        let [
            Paired {
                what: Referent::Entity(face, on),
                ..
            },
        ] = &lights[..]
        else {
            return None;
        };
        let boundary = crate::marks::named_at(ev, *on)
            .and_then(|at| pncad::select::boundary_corners(ev, at, &[], face).ok())
            .unwrap_or_default();
        let corners = boundary.into_iter().flat_map(|edge| edge.ends);
        Some((*on, corners.map(|(name, _)| name).collect()))
    }

    /// **The edges the focused row's sides have for an axis while their
    /// point seat is empty**: a rim with no corner on it has only its
    /// joints to fill that ([`crate::pickindex::PickIndex::rim_joints`]).
    /// None while no row is focused, or while a pick chooses the target.
    #[must_use]
    pub fn rims_without_a_point(&self) -> Vec<EdgeSelection> {
        let Some(at) = self.active().filter(|_| !self.picking_target) else {
            return Vec::new();
        };
        let reads = self.seat_reads(at);
        let waits = |side| {
            reads.iter().any(|(of, seat, read)| {
                (*of, *seat) == (side, Some(MateSeat::Point)) && matches!(read, SeatRead::Nothing)
            })
        };
        reads
            .iter()
            .filter(|(side, seat, _)| *seat == Some(MateSeat::Axis) && waits(*side))
            .flat_map(|(_, seat, read)| self.lights(at, *seat, read))
            .filter_map(|pair| match pair.what {
                Referent::Entity(name, on) if name.kind == EntityKind::Edge => {
                    Some(EdgeSelection {
                        name,
                        node: on.node(),
                        body: on.body(),
                    })
                }
                _ => None,
            })
            .collect()
    }

    /// The numbers the person typed.
    #[must_use]
    pub fn typed(&self) -> &[(Coord, Formula)] {
        self.draft.as_ref().map_or(&[], |draft| &draft.typed)
    }

    /// **The draft's target**: the space the copy is placed into, the
    /// editor's first row.
    #[must_use]
    pub fn target(&self) -> Option<&PlaceTarget> {
        self.draft.as_ref().map(|draft| &draft.target)
    }

    /// **Re-seat the first row**: the copy placed into `target`, one
    /// change offered as every other is. Each value keeps its number and
    /// each mate is kept as written.
    pub fn set_target(&mut self, target: PlaceTarget) {
        self.picking_target = false;
        self.make(None, Change::Target(target));
    }

    /// **The next pick names the target**: the space of the body it lands
    /// on, rather than a mate's seat ([`Self::pick`]).
    pub fn pick_target(&mut self) {
        self.picking_target = self.draft.is_some();
    }

    /// Whether the next pick names the target ([`Self::pick_target`]).
    #[must_use]
    pub fn picking_target(&self) -> bool {
        self.picking_target
    }

    /// **The space `target` names**: `None` for a new space, which no
    /// read is in yet.
    #[must_use]
    pub fn target_space(target: &PlaceTarget) -> Option<VarId> {
        match target {
            PlaceTarget::Space(space) => Some(*space),
            PlaceTarget::NewSpace => None,
        }
    }

    /// The target the placement held when the draft was loaded.
    #[must_use]
    pub fn loaded_target(&self) -> Option<&PlaceTarget> {
        self.draft.as_ref().map(|draft| &draft.loaded_target)
    }

    /// **The nodes of `doc` whose results the draft is worked out from**:
    /// its placement, the bodies its picks met, and what the placement
    /// would read once the draft's bundle is written, by the document's own
    /// rule ([`Doc::upstream`]).
    ///
    /// # Errors
    ///
    /// The document's refusal of the bundle as it is written. A draft may
    /// still make one over a whole run, so a reader that cannot use the
    /// refusal waits for every node ([`Self::reads`]).
    pub(crate) fn staged_reads(
        &self,
        doc: &Doc<ProfileProgram>,
        tol: Tol,
    ) -> Result<Vec<RecipeNodeId>, pncad::document::EditError> {
        let Some(draft) = self.draft.as_ref() else {
            return Ok(Vec::new());
        };
        let placement = draft.door.placement;
        let given = draft.rows.iter().flat_map(|row| {
            [MateSide::On, MateSide::To]
                .into_iter()
                .flat_map(|side| row.side(side).held_nodes())
                .map(|(node, _)| node)
        });
        let mut reads: Vec<RecipeNodeId> = (core::iter::once(placement).chain(given))
            .filter(|&node| doc.node(node).is_some())
            .collect();
        // A row that is no mate without a run is read through what it was
        // given, above.
        let mates = (draft.rows.iter().enumerate())
            .filter(|(_, row)| !row.struck && !row.unread && !row.incomplete())
            .filter_map(|(at, row)| {
                let live = (RowAt::of(&draft.rows, at), row);
                Self::row_mate(doc, None, live, placement, draft.datum).ok()
            })
            .map(|row| row.mate)
            .collect();
        let written = Placed::of(doc, mates, draft.typed.clone());
        reads.extend(crate::session::staged_reads(
            doc,
            placement,
            &draft.target,
            written.bundle(),
            tol,
        )?);
        reads.sort_unstable();
        reads.dedup();
        Ok(reads)
    }

    /// [`Self::staged_reads`], or every node of `doc` where the document
    /// refuses the bundle as it is written.
    pub(crate) fn reads(&self, doc: &Doc<ProfileProgram>, tol: Tol) -> Vec<RecipeNodeId> {
        self.staged_reads(doc, tol)
            .unwrap_or_else(|_| doc.ids().into_iter().collect())
    }

    /// **What in the draft reads another space than its target**, each
    /// with that space: a live mate row whose `to` does (a `to` picked in
    /// another space, or a mate a target change left reading the old
    /// one), and a loaded value along a direction or about an axis read
    /// off a body there ([`crate::session::read_spaces`]). A mate is a
    /// constraint of one placement and reads its `to` in that placement's
    /// target, and a value reads its direction there too, so each holds
    /// the draft at the door.
    #[must_use]
    pub fn off_target(
        &self,
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
    ) -> Vec<(Reading, VarId)> {
        let Some(draft) = self.draft.as_ref() else {
            return Vec::new();
        };
        let target = Self::target_space(&draft.target);
        let mates = draft
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| !row.struck && !row.incomplete())
            .filter_map(|(at, row)| Some((Reading::Mate(at), row.to_space(doc, ev)?)));
        let values = draft
            .door
            .base
            .constraints
            .iter()
            .filter(|c| c.value().is_some() && !draft.struck_values.contains(&c.id))
            .flat_map(|c| {
                crate::session::read_spaces(doc, c)
                    .into_iter()
                    .map(|space| (Reading::Value(c.id), space))
            });
        mates
            .chain(values)
            .filter(|&(_, space)| Some(space) != target)
            .collect()
    }

    /// **The one body, no copy, whose picks hold the draft off its
    /// target**, as its placement would read it, and the space it stands
    /// in: every reading of another space ([`Self::off_target`]) is a mate
    /// row whose `to` seats are all picks on that body. `None` where a
    /// value or a side as written reads another space, a pick is on a
    /// copy, or two bodies are picked: no one placement relates them.
    #[must_use]
    pub fn off_target_body(
        &self,
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
    ) -> Option<OffTargetBody> {
        let mut found: Option<OffTargetBody> = None;
        for (reading, space) in self.off_target(doc, ev) {
            let Reading::Mate(at) = reading else {
                return None;
            };
            let row = self.rows().get(at)?;
            let to = row.side(MateSide::To);
            for &seat in to.seats() {
                let SeatHold::Picked(held, _) = to.seat(seat)? else {
                    return None;
                };
                let Ok(Opening::Place(read, _)) = door_picked(doc, held.pick(), Purpose::Siding)
                else {
                    return None;
                };
                let body = OffTargetBody {
                    node: held.pick().node(),
                    read,
                    space,
                };
                if found.as_ref().is_some_and(|found| *found != body) {
                    return None;
                }
                found = Some(body);
            }
        }
        found
    }

    /// **This draft with every `to` picked on `body` picked on `copy`**, a
    /// placement of it in `doc`, which `ev` answers: a copy carries its body's names as they
    /// are, so each pick names the same entity there. A row's seats as
    /// the bundle wrote them are left as they are.
    #[must_use]
    pub fn seated_on_copy(
        mut self,
        (doc, ev): (&Doc<ProfileProgram>, &Evaluation<f64>),
        body: RecipeNodeId,
        copy: RecipeNodeId,
    ) -> Self {
        for row in self.draft.iter_mut().flat_map(|draft| &mut draft.rows) {
            for held in row.to.picks_mut() {
                if held.pick().node() != body {
                    continue;
                }
                let pick: MatePick = match held.pick().clone() {
                    MatePick::Face(face) => FaceSelection { node: copy, ..face }.into(),
                    MatePick::Edge(edge) => EdgeSelection { node: copy, ..edge }.into(),
                    MatePick::Vertex(vertex) => VertexSelection {
                        node: copy,
                        ..vertex
                    }
                    .into(),
                };
                *held = HeldPick::new(doc, pick);
            }
            row.read_carriers(doc, ev);
        }
        self
    }

    /// **The draft waits on `op`**, a
    /// [`SessionOp::PlaceAndSetBundle`] that writes the whole of it with
    /// the placement its mate needs ([`crate::session::PlaceHere`]): it
    /// settles as the draft's own change does ([`Self::landed`],
    /// [`Self::refused`]). `wrote` is the rows each of its mates says
    /// ([`PlacementProposal::wrote`]).
    pub fn land(&mut self, op: SessionOp, wrote: Vec<Vec<usize>>) {
        if let Some(draft) = self.draft.as_mut() {
            draft.wrote = wrote;
            draft.offer = Offer::Landing {
                op: Box::new(op),
                deferred: Vec::new(),
            };
        }
    }

    /// **Strike everything in the draft that reads `space`**, as one
    /// change (`remove the N that read <space>`): each mate row struck
    /// out, and each loaded value read off `space` struck so its freedom
    /// is measured afresh; the freed values are measured where the copy
    /// stands, as `remove` measures them.
    pub fn strike_reading(
        &mut self,
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        space: VarId,
    ) {
        let mut reading: Vec<Reading> = Vec::new();
        for (at, read) in self.off_target(doc, ev) {
            if read == space && !reading.contains(&at) {
                reading.push(at);
            }
        }
        if !reading.is_empty() {
            self.make(None, Change::StrikeReading(reading));
        }
    }

    /// The loaded values struck out for reading another space.
    #[must_use]
    pub fn struck_values(&self) -> &[ConstraintId] {
        self.draft
            .as_ref()
            .map_or(&[], |draft| &draft.struck_values)
    }

    /// **Feed one pick**, consumed into tool state. With nothing open,
    /// a pick on a copy opens the editor on its placement (a pattern's
    /// for a member of it) and seats nothing: the opening pick only
    /// chooses the placement. A pick on a body picked as itself asks for
    /// Place ([`Self::take_place`]). With the editor open, a pick on the
    /// draft's copy fills an `on` seat of the focused row and any other
    /// pick a `to` seat ([`MateSeat::filled_by`]), replacing what the
    /// seat held; with no row focused it starts a new row. A pick that
    /// opens nothing is said ([`PlacementEvent::NotPlaceable`]).
    ///
    /// With no evaluation of the picture in hand: a new row's kind is
    /// taken off the entity's kind alone ([`Self::pick_drawn`]).
    pub fn pick(
        &mut self,
        doc: &Doc<ProfileProgram>,
        pick: impl Into<MatePick>,
    ) -> Option<PlacementEvent> {
        self.pick_drawn(doc, None, pick)
    }

    /// **[`Self::pick`] off the picture `landed` draws**: a new row takes
    /// the kind the person last chose where that kind reads the pick, and
    /// otherwise the pick's own (a round wall's axis).
    pub fn pick_drawn(
        &mut self,
        doc: &Doc<ProfileProgram>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
        pick: impl Into<MatePick>,
    ) -> Option<PlacementEvent> {
        let pick = pick.into();
        if self.picking_target && self.draft.is_some() {
            let read = seated_read(doc, pick.node(), Some(pick.on().body()));
            let Some(space) = doc.operand_space(&read) else {
                self.picking_target = false;
                return Some(PlacementEvent::NotPlaceable {
                    node: doc.spoken(pick.node()),
                });
            };
            self.set_target(PlaceTarget::space(space));
            return None;
        }
        if self.draft.is_none() {
            let found = door_picked(doc, &pick, Purpose::Opening);
            return self.opened(doc, found);
        }
        let clicked = Clicked::entity(pick.clone(), landed);
        if self.declines(doc, &clicked) {
            return self.no_far_side(doc, pick.node());
        }
        let kind = clicked.starts(self.chosen);
        self.make(Some(doc), Change::Pick(pick, kind));
        if let Some((doc, ev)) = landed {
            self.read_carriers(doc, ev);
        }
        None
    }

    /// **Why `node` can be no far side of the draft's mates**: it is the
    /// placement edited, or reads it (a group its copy is in, a copy or a
    /// datum mated to one), so what it stands on would move with it. The
    /// one rule for a body and a datum, from the picture and the graph;
    /// `None` where it may be one.
    fn no_far_side(&self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> Option<PlacementEvent> {
        self.moves_with_the_copy(doc)
            .contains(&node)
            .then(|| PlacementEvent::MovesWithTheCopy {
                node: doc.spoken(node),
            })
    }

    /// The placement edited and everything that reads it.
    fn moves_with_the_copy(
        &self,
        doc: &Doc<ProfileProgram>,
    ) -> std::collections::BTreeSet<RecipeNodeId> {
        crate::world::at_and_after(doc, self.door().map(|door| &door.placement))
    }

    /// Whether a click on `clicked` is declined as no far side.
    fn declines(&self, doc: &Doc<ProfileProgram>, clicked: &Clicked) -> bool {
        let node = match clicked {
            Clicked::Entity(pick, _) if self.is_on_copy(doc, pick) => return false,
            Clicked::Entity(pick, _) => pick.node(),
            Clicked::Datum(node) => *node,
        };
        self.no_far_side(doc, node).is_some()
    }

    /// **A datum picked whole** (D10 `[placement.datums]`, in the graph or
    /// on its drawing): the open draft's active row reads it on its far
    /// side, through the role of the row's kind — its xy plane for a
    /// plane mate, its z axis for an axis, its origin for a point, its
    /// frame for a frame. With no draft open it opens nothing: a datum
    /// is opened by a graph pick ([`Self::pick_node`]). One that can be no
    /// far side ([`Self::no_far_side`]) is said, and seats nothing.
    pub fn pick_datum(
        &mut self,
        doc: &Doc<ProfileProgram>,
        datum: RecipeNodeId,
    ) -> Option<PlacementEvent> {
        if self.draft.is_none() || !doc.node(datum).is_some_and(Node::is_datum) {
            return None;
        }
        let declined = self.no_far_side(doc, datum);
        if declined.is_none() {
            let kind = Clicked::Datum(datum).starts(self.chosen);
            self.make(Some(doc), Change::PickDatum(datum, doc.spoken(datum), kind));
        }
        declined
    }

    /// Whether `pick` is on the draft's copy. A datum has no copy: its
    /// `on` is its own frame, so every pick is a far side.
    fn is_on_copy(&self, doc: &Doc<ProfileProgram>, pick: &MatePick) -> bool {
        if self
            .door()
            .is_some_and(|door| doc.node(door.placement).is_some_and(Node::is_datum))
        {
            return false;
        }
        let Ok(opens) = door_picked(doc, pick, Purpose::Siding) else {
            return false;
        };
        self.door()
            .is_some_and(|door| opens == Opening::Edit(door.placement))
    }

    /// **A fresh mate row of `kind`**, made the active one: a mate in
    /// place of the slides and the spin the earlier ones leave.
    pub fn add_mate(&mut self, kind: VarKind) {
        self.make(None, Change::AddMate(kind));
    }

    /// Make row `row` the one picks go to: re-seating a loaded mate
    /// starts here. A row struck out takes no pick, so it is never
    /// focused.
    pub fn focus(&mut self, row: usize) {
        if let Some(draft) = self.draft.as_mut()
            && draft.rows.get(row).is_some_and(|mate| !mate.struck)
        {
            draft.active = Some(row);
            draft.focused_while_landing = draft.offer.landing().is_some();
        }
    }

    /// **Choose row `row`'s kind**, as if everything given it were given
    /// again under the new one: each side reads what the kind reads of
    /// its picks, the sense and the offset stand where the kind has one,
    /// and what it does not read or has no place for is kept and said
    /// ([`Self::let_go`], [`Self::unused_offset`]). Which of a kind's
    /// readings a face or an edge has is its carrier's to say, read off
    /// `landed`, the landed pair.
    pub fn choose_kind(
        &mut self,
        row: usize,
        kind: VarKind,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    ) {
        self.chosen = Some(kind);
        self.make(landed.map(|(doc, _)| doc), Change::ChooseKind(row, kind));
        if let Some((doc, ev)) = landed {
            self.read_carriers(doc, ev);
        }
    }

    /// Every row's entities read again off the landed pair
    /// ([`MateRow::read_carriers`]); answers whether any reads another
    /// way than before.
    fn read_carriers(&mut self, doc: &Doc<ProfileProgram>, ev: &Evaluation<f64>) -> bool {
        self.draft
            .iter_mut()
            .flat_map(|draft| draft.rows.iter_mut().chain(&mut draft.loaded_rows))
            .fold(false, |moved, row| row.read_carriers(doc, ev) | moved)
    }

    /// **What row `row` was given that its kind does not read**, while a
    /// side waits for a pick over it; `None` where no side does. What to
    /// pick is the empty seats' to say ([`Self::seats`]).
    #[must_use]
    pub fn let_go(&self, row: usize) -> Option<String> {
        let mate = self.rows().get(row)?;
        let waiting: Vec<(MateSide, Vec<LetGo>)> = mate
            .seated_sides()
            .iter()
            .map(|&side| (side, mate.side(side).unread()))
            .filter(|(_, unread)| !unread.is_empty())
            .collect();
        if waiting.is_empty() {
            return None;
        }
        Some(said_let_go(mate.kind, &waiting))
    }

    /// **That row `row` was given an offset its kind has no place for**,
    /// said; `None` where it was given none, or its kind takes one. The
    /// offset is kept, and stands again under a kind that takes one.
    #[must_use]
    pub fn unused_offset(&self, row: usize) -> Option<String> {
        let mate = self.rows().get(row)?;
        (mate.offset.is_some() && mate.offset().is_none()).then(|| {
            let kind = mate.kind.to_string();
            format!(
                "{} {kind} mate {}has no offset: the one this mate was given is not used",
                article(&kind),
                if offset_role(mate.kind).is_some() {
                    "of what `to` reads "
                } else {
                    ""
                }
            )
        })
    }

    /// Set row `row`'s sense: whether its `to` is turned round. A kind
    /// with no sense keeps none.
    pub fn set_sense(&mut self, row: usize, flip: bool) {
        self.make(None, Change::Sense(row, flip));
    }

    /// **Stand row `row`'s `to` off by `by`** along its own direction
    /// ([`offset_side`]), or, with `None`, take the offset off: a
    /// written `0` is an offset of zero, kept as written, so a formula
    /// that comes to read zero keeps its slide. A kind with no offset
    /// ([`offset_role`]) takes none.
    pub fn set_offset(&mut self, row: usize, by: Option<Formula>) {
        self.make(None, Change::Offset(row, by));
    }

    /// **Stand the whole mate row `row` is a pair of off by `by`**, where the
    /// bundle wrote it with such an offset.
    pub fn set_whole_offset(&mut self, row: usize, by: Option<Formula>) {
        self.make(None, Change::WholeOffset(row, by));
    }

    /// **The second pick of row `row`'s sides taken out** and what the
    /// first picks say kept ([`MateRow::coarser`]): a flag's faces rest without their
    /// line, a frame's axes without their point.
    pub fn take_second(&mut self, row: usize) {
        if let Some(kind) = self.rows().get(row).and_then(MateRow::coarser) {
            self.make(None, Change::ChooseKind(row, kind));
        }
    }

    /// **The number the panel gives row `row`**.
    #[must_use]
    pub fn numbered(&self, row: usize) -> RowAt {
        RowAt::of(self.rows(), row)
    }

    /// **Whether row `row` shows a sense to choose**: its kind has one, and
    /// its mate reads it.
    #[must_use]
    pub fn chooses_sense(&self, row: usize) -> bool {
        let rows = self.rows();
        rows.get(row).is_some_and(|mate| {
            senses(mate.kind).is_some() && !(mate.sense_follows() && mate.mate_is_whole(rows))
        })
    }

    /// **Strike row `row` out, or put it back.** Struck, it takes no
    /// pick: where it was the focused row, none is, and the next pick
    /// starts a mate. Put back, it is the focused row, as any row the
    /// person touches is. A new row struck out leaves the draft at once:
    /// the document holds nothing of it for a landing to take out.
    pub fn strike(&mut self, row: usize, struck: bool) {
        self.make(None, Change::Strike(row, struck));
    }

    /// **Type `by` on `coord`**: the number the bundle writes on that
    /// freedom while the mates leave it, whatever it held.
    pub fn type_value(&mut self, coord: Coord, by: Formula) {
        self.make(None, Change::Type(coord, by));
    }

    /// **`change`, made to the draft**: now, and then waiting to be
    /// offered — or, while the last change lands, held to be made over
    /// the bundle it writes ([`Self::landed`]). `doc` is the document a
    /// pick or a written mate is read in; with none, such a change waits.
    fn make(&mut self, doc: Option<&Doc<ProfileProgram>>, change: Change) {
        let Some(draft) = self.draft.as_mut() else {
            return;
        };
        let Some(change) = draft.offer.defer(change) else {
            return;
        };
        if self.apply(doc, change)
            && let Some(draft) = self.draft.as_mut()
        {
            draft.offer.changed();
        }
    }

    /// `change` made to the open draft; answers whether it moved it.
    fn apply(&mut self, doc: Option<&Doc<ProfileProgram>>, change: Change) -> bool {
        let side = match (&change, doc) {
            (Change::Pick(pick, _), Some(doc)) => Some(if self.is_on_copy(doc, pick) {
                MateSide::On
            } else {
                MateSide::To
            }),
            _ => None,
        };
        let Some(draft) = self.draft.as_mut() else {
            return false;
        };
        match change {
            Change::Pick(pick, kind) => {
                let (Some(doc), Some(side)) = (doc, side) else {
                    return false;
                };
                let misfit = draft.active.is_some_and(|at| draft.misfit(at, side));
                draft
                    .active_row(&mut self.made, kind)
                    .give(side, HeldPick::new(doc, pick), misfit);
            }
            Change::PickDatum(datum, said, kind) => {
                draft
                    .active_row(&mut self.made, kind)
                    .seat(MateSide::To, MateSideDraft::Datum(datum, said));
            }
            Change::AddMate(kind) => {
                draft.add(&mut self.made, MateRow::fresh(kind, draft.datum));
            }
            Change::AddWritten(mate) => {
                let Some(doc) = doc else {
                    return false;
                };
                draft.add(
                    &mut self.made,
                    MateRow::written(doc, draft.door.placement, None, &mate),
                );
            }
            Change::ChooseKind(at, kind) => {
                let Some(row) = draft.rows.get_mut(at) else {
                    return false;
                };
                if row.kind == kind {
                    return false;
                }
                row.flip = row.flip.map(|_| row.flip());
                row.over = None;
                row.kind = kind;
                row.opens = None;
            }
            Change::Sense(at, flip) => {
                let Some(row) = draft.rows.get_mut(at) else {
                    return false;
                };
                if senses(row.kind).is_none() {
                    return false;
                }
                row.flip = Some(flip);
                row.over = None;
            }
            Change::Offset(at, by) => {
                let Some(row) = draft.rows.get_mut(at) else {
                    return false;
                };
                if row.offset_role().is_none() || row.offset == by {
                    return false;
                }
                row.offset = by;
            }
            Change::WholeOffset(at, by) => {
                let mut moved = false;
                let of = draft.rows.get(at).cloned();
                for row in &mut draft.rows {
                    if of.as_ref().is_some_and(|of| row.pairs_with(of))
                        && let Some(pair) = &mut row.pair
                        && pair.offset != by
                    {
                        pair.offset.clone_from(&by);
                        moved = true;
                    }
                }
                return moved;
            }
            Change::Strike(at, struck) => {
                if draft.rows.get(at).is_none() {
                    return false;
                }
                draft.strike(at, struck);
                if !struck {
                    draft.active = Some(at);
                }
            }
            Change::StrikeReading(mut reading) => {
                // The last row first, so a new one leaving moves none
                // still to be struck.
                reading.sort_by_key(|at| match at {
                    Reading::Mate(at) => core::cmp::Reverse(*at),
                    Reading::Value(_) => core::cmp::Reverse(0),
                });
                for at in reading {
                    match at {
                        Reading::Mate(at) => draft.strike(at, true),
                        Reading::Value(id) if !draft.struck_values.contains(&id) => {
                            draft.struck_values.push(id);
                        }
                        Reading::Value(_) => {}
                    }
                }
            }
            Change::Type(coord, by) => {
                draft.typed.retain(|(c, _)| *c != coord);
                draft.typed.push((coord, by));
            }
            Change::Target(target) => {
                if draft.target == target {
                    return false;
                }
                draft.target = target;
            }
        }
        true
    }

    /// **The changes still to be made after `change`, at the rows they
    /// named**: where making it takes a new row out, a later one names a
    /// row that has moved up, and one on the row that left is not made.
    /// Asked before `change` is.
    fn follow_leaving(&self, change: &Change, after: &mut VecDeque<Change>) {
        let Some(draft) = self.draft.as_ref() else {
            return;
        };
        let mut leaving: Vec<usize> = match change {
            Change::Strike(at, true) => vec![*at],
            Change::StrikeReading(reading) => reading
                .iter()
                .filter_map(|at| match at {
                    Reading::Mate(at) => Some(*at),
                    Reading::Value(_) => None,
                })
                .collect(),
            _ => return,
        };
        leaving.retain(|&at| draft.leaves_when_struck(at));
        leaving.sort_unstable();
        for at in leaving.into_iter().rev() {
            *after = core::mem::take(after)
                .into_iter()
                .filter_map(|later| later.moved(|row| after_leaving(at, row), &mut Vec::new()))
                .collect();
        }
    }

    /// This draft with nothing typed — what its mates alone propose.
    #[must_use]
    pub fn untyped(mut self) -> Self {
        if let Some(draft) = self.draft.as_mut() {
            draft.typed.clear();
        }
        self
    }

    /// **The focused row chosen as `choice` says**, and its numbers typed
    /// — the panel's state as one value. With no row focused, its kind is
    /// the one a new row opens with, and only its numbers are typed.
    ///
    /// # Errors
    ///
    /// [`PlacementError::KindNotOffered`] and [`PlacementError::NoSense`];
    /// a turn with no row focused is [`PlacementError::NoRowToTurn`].
    pub fn chosen(mut self, choice: PlacementChoice) -> Result<Self, PlacementError> {
        if !MATE_KINDS.iter().any(|(kind, _)| *kind == choice.kind) {
            return Err(PlacementError::KindNotOffered { kind: choice.kind });
        }
        if choice.flip && senses(choice.kind).is_none() {
            return Err(PlacementError::NoSense { kind: choice.kind });
        }
        match self.active() {
            Some(active) => {
                self.choose_kind(active, choice.kind, None);
                self.set_sense(active, choice.flip);
            }
            // With nothing open there is no row to turn either: the
            // proposal says `NoDoor`.
            None if choice.flip && self.draft.is_some() => {
                return Err(PlacementError::NoRowToTurn);
            }
            None => self.chosen = Some(choice.kind),
        }
        for (coord, by) in choice.values {
            self.type_value(coord, by);
        }
        Ok(self)
    }

    /// **What the last landing renamed**, once: a new row takes its
    /// constraint's key ([`MateRow::key`]) as it lands, and a pair another
    /// one's where the pairs before it change, so what is held by the old
    /// one follows.
    pub(crate) fn take_landed_as(&mut self) -> Vec<(RowKey, RowKey)> {
        core::mem::take(&mut self.landed_as)
    }

    /// **The placement edited**: its door, and the placement as it was
    /// last spoken.
    #[must_use]
    pub(crate) fn editing(&self) -> Option<(&PlaceDoor, &Named)> {
        let draft = self.draft.as_ref()?;
        Some((&draft.door, &draft.said))
    }

    /// **The placement whose changes closing the editor loses**, as it
    /// was last spoken; `None` where closing loses nothing. The one
    /// answer to whether the draft holds anything: what **Discard**
    /// drops and what an undo takes back first (`Tools::undo_pending`,
    /// which asks for a change landing beside it).
    ///
    /// A change landing lands with the editor closed, a mate started
    /// (a seat picked) is lost though the draft around it landed, and a
    /// row nothing was picked for holds nothing.
    #[must_use]
    pub fn closing_loses(&self) -> Option<&Named> {
        let draft = self.draft.as_ref()?;
        let holds = |row: &&MateRow| !row.untouched();
        let started = || draft.rows.iter().filter(holds).any(|row| row.incomplete());
        let changed = || {
            !draft.rows.iter().filter(holds).eq(&draft.loaded_rows)
                || !draft.typed.is_empty()
                || !draft.struck_values.is_empty()
                || draft.target != draft.loaded_target
        };
        let loses = match &draft.offer {
            Offer::Quiet => started(),
            Offer::Landing { deferred, .. } | Offer::Landed { deferred, .. } => {
                started() || !deferred.is_empty()
            }
            Offer::Deferred(deferred) => !deferred.is_empty() || changed(),
            Offer::Unsettled(_) | Offer::Pending(_) => changed(),
        };
        loses.then_some(&draft.said)
    }

    /// **Offer the draft to the document**, once a change was made since
    /// the last offer: its bundle ([`Self::proposal`] against the landed
    /// pair `doc`, `ev`) judged by `door`, the document's door
    /// (`DocSession::bundle_door`). Answers the one
    /// [`SessionOp::SetBundle`] that writes the whole draft when the door
    /// takes it, which the draft then waits on ([`Self::landed`]). A
    /// draft that writes no bundle yet, or that the door refuses, is held
    /// with its reason ([`Self::pending`]); one that writes nothing
    /// (`crate::session::bundle_writes_nothing`) answers nothing.
    pub fn offer(
        &mut self,
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        tol: Tol,
        door: impl FnOnce(&SessionOp) -> Result<(), Refusal>,
    ) -> Option<SessionOp> {
        self.offer_proposed(
            |tool| {
                Some(LandedProposal {
                    doc,
                    proposed: Arc::new(tool.proposal(doc, ev, tol)),
                })
            },
            door,
        )
    }

    /// [`Self::offer`], with the draft's bundle and the landed document
    /// it was derived against answered by `propose` (the session's memo,
    /// `DocSession::placement_proposal`); a draft `propose` cannot answer is
    /// not offered yet.
    pub fn offer_proposed<'d>(
        &mut self,
        propose: impl FnOnce(&Self) -> Option<LandedProposal<'d>>,
        door: impl FnOnce(&SessionOp) -> Result<(), Refusal>,
    ) -> Option<SessionOp> {
        if !self
            .draft
            .as_ref()
            .is_some_and(|draft| draft.offer.unsettled())
        {
            return None;
        }
        let LandedProposal { doc, proposed } = propose(self)?;
        let placement = self.door().map(|door| door.placement);
        let formed = (*proposed)
            .as_ref()
            .map_err(|error| Refusal::Draft(Box::new(error.clone())))
            .map(|proposal| {
                let Some(draft) = self.draft.as_ref() else {
                    unreachable!("an unsettled draft is open")
                };
                let nothing = placement.is_some_and(|placement| {
                    crate::session::bundle_writes_nothing(
                        doc,
                        placement,
                        &draft.door.base,
                        &proposal.target,
                        &proposal.bundle,
                    )
                });
                (!nothing).then(|| (proposal.op(), proposal.wrote()))
            })
            .and_then(|op| match op {
                Some((op, wrote)) => door(&op).map(|()| Some((op, wrote))),
                None => Ok(None),
            });
        let Some(draft) = self.draft.as_mut() else {
            unreachable!("an unsettled draft is open")
        };
        match formed {
            Ok(Some((op, wrote))) => {
                draft.wrote = wrote;
                draft.offer = Offer::Landing {
                    op: Box::new(op.clone()),
                    deferred: Vec::new(),
                };
                Some(op)
            }
            Ok(None) => {
                draft.offer = Offer::Quiet;
                None
            }
            Err(refusal) => {
                draft.offer = Offer::Pending(Held(Arc::new(refusal)));
                None
            }
        }
    }

    /// **Why the draft is held over the document**: the refusal of its
    /// last offer, while it still holds what was refused.
    #[must_use]
    pub fn pending(&self) -> Option<&Refusal> {
        self.draft
            .as_ref()
            .and_then(|draft| draft.offer.refused())
            .filter(|_| self.closing_loses().is_some())
            .map(|held| &*held.0)
    }

    /// Whether the draft holds a change the document does not, one still
    /// landing among them.
    #[must_use]
    pub fn holds_changes(&self) -> bool {
        self.closing_loses().is_some()
            || self
                .draft
                .as_ref()
                .is_some_and(|draft| draft.offer.landing().is_some())
    }

    /// **Where the draft stands with the document** — the one value the
    /// panel's line and the picture's drawing of the draft both read,
    /// asked with the session's busy state, so they cannot disagree.
    /// A refusal of its last offer holds it, said (a draft that writes
    /// no bundle yet is said as it is derived, not here). Otherwise a
    /// draft that differs from its bundle while the picture is `busy`
    /// answering an older document waits, not yet offered: its bundle,
    /// derived against the landed pair as the panel's rows are, is
    /// judged by `judge` (`DocSession::bundle_judgement`, which keeps
    /// the judgement the offer then reads). `propose` derives the bundle
    /// against the landed pair (`DocSession::placement_proposal`).
    pub fn draft_standing(
        &self,
        busy: bool,
        propose: impl FnOnce(&Self) -> Option<Proposed>,
        judge: impl FnOnce(&SessionOp) -> crate::session::BundleJudgement,
    ) -> HeldDraft {
        let refused = self
            .draft
            .as_ref()
            .and_then(|draft| draft.offer.refused())
            .filter(|held| !matches!(*held.0, Refusal::Draft(_)));
        if let Some(held) = refused.filter(|_| self.closing_loses().is_some()) {
            return HeldDraft::Refused(Arc::clone(&held.0));
        }
        if !(busy && self.closing_loses().is_some()) {
            return HeldDraft::Quiet;
        }
        let Some(op) =
            propose(self).and_then(|proposed| (*proposed).as_ref().ok().map(PlacementProposal::op))
        else {
            return HeldDraft::WaitsUnwritten;
        };
        match judge(&op) {
            Ok(Some(stood)) => HeldDraft::Waits(stood),
            Ok(None) => HeldDraft::Quiet,
            Err(refusal) => HeldDraft::Refused(Arc::new(refusal.into())),
        }
    }

    /// The op the draft's last change formed, while it is landing.
    #[must_use]
    pub fn landing(&self) -> Option<&SessionOp> {
        self.draft.as_ref().and_then(|draft| draft.offer.landing())
    }

    /// **Drop the held draft**: the editor shows the placement's bundle
    /// as `doc` holds it.
    pub fn discard(&mut self, doc: &Doc<ProfileProgram>) {
        if let Some(placement) = self.door().map(|door| door.placement) {
            self.reload(doc, placement);
        }
    }

    /// **The draft's change landed**: the editor loads the bundle `doc`
    /// now holds, each incomplete row the bundle left out kept in its
    /// place among the loaded mates and each struck row gone (the rows
    /// after it move up one), and every change made while it landed is
    /// made over it at the row it named. A change on a row the landing
    /// dropped is not made, and is said: the answer.
    ///
    /// A new row the landing wrote is a loaded mate now and is not
    /// focused, so the next pick starts a row. A focused row stays
    /// focused where it was a loaded mate already (the person clicked
    /// it, to change it), is incomplete, or was focused while the change
    /// landed, as does a datum's row, every pick of which fills its far
    /// side.
    #[must_use = "a change the landing could not make is said by its event"]
    pub fn landed(&mut self, doc: &Doc<ProfileProgram>) -> Vec<PlacementEvent> {
        let Some(draft) = self.draft.as_mut() else {
            return Vec::new();
        };
        let deferred = match core::mem::replace(&mut draft.offer, Offer::Quiet) {
            Offer::Landing { deferred, .. } => deferred,
            _ => Vec::new(),
        };
        let datum = draft.datum;
        let numbers: Vec<RowAt> = (0..draft.rows.len())
            .map(|at| RowAt::of(&draft.rows, at))
            .collect();
        let wrote = core::mem::take(&mut draft.wrote);
        let slots: Vec<Landed> = (draft.rows.iter().enumerate())
            .map(|(at, row)| {
                if row.struck {
                    return Landed::Gone;
                }
                let of = wrote.iter().enumerate().find_map(|(mate, rows)| {
                    let nth = rows.iter().position(|&row| row == at)?;
                    Some((mate, nth, rows.len()))
                });
                match of {
                    Some(of) => Landed::Written {
                        of,
                        beside: (row.flip, row.offset.clone()),
                        was: row.key(),
                    },
                    None => Landed::Kept(Box::new(row.clone())),
                }
            })
            .collect();
        let focused = draft.active;
        let lit = draft.active.or(draft.just_landed);
        let was_loaded = focused
            .and_then(|at| draft.rows.get(at))
            .is_some_and(|row| row.loaded.is_some());
        let kept_focus = datum || draft.focused_while_landing || was_loaded;
        let placement = draft.door.placement;
        if !self.reload(doc, placement) {
            return Vec::new();
        }
        let Some(draft) = self.draft.as_mut() else {
            return Vec::new();
        };
        // The rows the bundle's mates load as, a mate's together, with the
        // same rows as loaded.
        let mut loaded: Vec<Vec<[MateRow; 2]>> = Vec::new();
        for two in core::mem::take(&mut draft.rows)
            .into_iter()
            .zip(core::mem::take(&mut draft.loaded_rows))
        {
            let two = [two.0, two.1];
            match loaded.last_mut() {
                Some(mate) if two[0].pairs_with(&mate[0][0]) => mate.push(two),
                _ => loaded.push(vec![two]),
            }
        }
        let mut loaded: Vec<Option<Vec<[MateRow; 2]>>> = loaded.into_iter().map(Some).collect();
        let mut starts = vec![None; loaded.len()];
        let mut moved = Vec::with_capacity(slots.len());
        let mut landed_as = Vec::new();
        for slot in slots {
            moved.push(match slot {
                // A mate's rows come up where the first of them stood.
                Landed::Written {
                    of: (mate, nth, rows),
                    beside,
                    was,
                } => {
                    if let Some(mate_rows) = loaded.get_mut(mate).and_then(Option::take) {
                        starts[mate] = Some((draft.rows.len(), mate_rows.len()));
                        for [row, as_loaded] in mate_rows {
                            draft.rows.push(row);
                            draft.loaded_rows.push(as_loaded);
                        }
                    }
                    starts.get(mate).copied().flatten().map(|(from, count)| {
                        // One that says its pairs in another form is where it
                        // starts.
                        let at = from + if count == rows { nth } else { 0 };
                        if count == rows {
                            draft.rows[at].given_beside(beside.0, beside.1.as_ref());
                            let key = draft.rows[at].key();
                            landed_as.push((was, key));
                            for row in &mut draft.loaded_rows {
                                if row.key() == key {
                                    row.given_beside(beside.0, beside.1.as_ref());
                                }
                            }
                        }
                        at
                    })
                }
                Landed::Kept(row) => {
                    draft.rows.push(*row);
                    Some(draft.rows.len() - 1)
                }
                Landed::Gone => None,
            });
        }
        self.landed_as = landed_as;
        // A bundle that holds more mates than the draft wrote (it moved
        // under the landing) keeps them after.
        for [row, as_loaded] in loaded.into_iter().flatten().flatten() {
            draft.rows.push(row);
            draft.loaded_rows.push(as_loaded);
        }
        // A row a deferred change adds comes after the landed ones.
        let (was, now) = (moved.len(), draft.rows.len());
        let at = |old: usize| match moved.get(old) {
            Some(&row) => row,
            None => Some(now + (old - was)),
        };
        draft.active = focused
            .and_then(at)
            .filter(|&now| kept_focus || draft.rows[now].incomplete());
        draft.just_landed = lit.and_then(at).filter(|&now| now < draft.rows.len());
        let mut gone = Vec::new();
        let deferred = deferred
            .into_iter()
            .filter_map(|change| change.moved(at, &mut gone))
            .collect();
        draft.offer = Offer::Deferred(deferred);
        self.make_deferred(doc);
        gone.sort_unstable();
        gone.dedup();
        gone.into_iter()
            .filter_map(|row| numbers.get(row))
            .map(|&row| PlacementEvent::ChangeDropped { row })
            .collect()
    }

    /// **The draft's change was refused where it landed** (the document
    /// moved under it in the same batch, which the batch says): the
    /// changes made while it landed are made, and the draft waits to be
    /// offered again, so the door says its refusal over the document as
    /// it now is.
    pub fn refused(&mut self, doc: &Doc<ProfileProgram>) {
        let Some(draft) = self.draft.as_mut() else {
            return;
        };
        let deferred = match core::mem::replace(&mut draft.offer, Offer::Quiet) {
            Offer::Landing { deferred, .. } => deferred,
            _ => Vec::new(),
        };
        draft.offer = Offer::Deferred(deferred);
        self.make_deferred(doc);
        if let Some(draft) = self.draft.as_mut() {
            draft.offer.changed();
        }
    }

    /// The changes that waited on a landing, made now over `doc`.
    fn make_deferred(&mut self, doc: &Doc<ProfileProgram>) {
        let deferred = self
            .draft
            .as_mut()
            .map(|draft| draft.offer.take_deferred())
            .unwrap_or_default();
        let mut deferred: VecDeque<Change> = deferred.into();
        while let Some(change) = deferred.pop_front() {
            self.follow_leaving(&change, &mut deferred);
            self.make(Some(doc), change);
        }
    }

    /// **The held picks' nodes, spoken again from `doc`**
    /// ([`SpokenNode::respoken`]'s rule), and the split waiting for its
    /// half.
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        self.awaiting_half = self
            .awaiting_half
            .take()
            .map(|split| Box::new(split.respoken(doc)));
        for row in self.draft.iter_mut().flat_map(|d| d.rows.iter_mut()) {
            for side in [&mut row.on, &mut row.to] {
                for held in side.picks_mut() {
                    *held = held.respoken(doc);
                }
            }
        }
    }

    /// **The picks the tool holds** ([`crate::session::Holds`]): every
    /// seat's pick, row by row, `on` then `to`.
    pub(crate) fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        self.draft
            .iter_mut()
            .flat_map(|draft| draft.rows.iter_mut())
            .flat_map(|row| [&mut row.on, &mut row.to])
            .flat_map(MateSideDraft::picks_mut)
            .map(|pick| crate::session::select::Held::One(pick))
            .collect()
    }

    /// **What the panel says the editor is doing**, its nodes said from
    /// `doc`: what a pick does with nothing open, the split waiting for
    /// its half, or the placement it edits — a pattern's named as the
    /// pattern, with its members and the indices its values read, from
    /// whichever door opened it — and where the next pick goes: with no
    /// row focused it starts a mate, and a focused row's seats are
    /// re-seated.
    #[must_use]
    pub fn prompt(&self, doc: &Doc<ProfileProgram>) -> String {
        if let Some(split) = &self.awaiting_half {
            return format!(
                "{} is two bodies: choose the half to place",
                crate::nodes::called(doc, split)
            );
        }
        let Some(door) = self.door() else {
            return NOTHING_OPEN.to_owned();
        };
        let placement = door.placement;
        let said = crate::nodes::name_of(doc, placement);
        // A placement with no label is said as the copy or the pattern
        // it is, which says its kind.
        let as_copy = crate::nodes::named_as_copy(doc, placement).is_some();
        let kind = |noun: &str| {
            let noun = if as_copy { "" } else { noun };
            format!("{noun}{said}")
        };
        let entities = match self.active() {
            Some(_) => picks_said(self.active_kind()),
            None => said_entities(&[EntityKind::Face, EntityKind::Edge, EntityKind::Vertex]),
        };
        let datum = doc.node(placement).is_some_and(Node::is_datum);
        let editing = if datum {
            format!("editing the datum {said}")
        } else if crate::world::repeats(doc, placement) {
            let members = crate::world::members_of(doc, placement)
                .map_or_else(String::new, |members| {
                    format!(": {} members", members.len())
                });
            let indices: Vec<String> = crate::props::indices_read(doc, placement)
                .into_iter()
                .map(|index| crate::nodes::spelled_var(&doc.spoken_var(index)))
                .collect();
            let read = if indices.is_empty() {
                String::new()
            } else {
                format!(", its values read {}", indices.join(", "))
            };
            format!("editing {}{members}{read}", kind("the pattern "))
        } else {
            format!("editing {}", kind("the placement "))
        };
        let far = if datum {
            format!("what it meets, each {entities}, or a datum")
        } else {
            format!("on the copy, then on what it meets, each {entities}")
        };
        match self.active() {
            None => format!("{editing}. Pick {far} to add a mate; click a mate to re-seat it"),
            Some(at) => format!("{editing}. Picks fill {}: {far}", self.numbered(at)),
        }
    }

    /// **Row `row`'s seats, `on`'s then `to`'s, as the panel says them**:
    /// a pick is said as the chrome says a pick; a seat as the bundle
    /// wrote it, by what its read reads ([`SeatReads::said`]); a side the
    /// bundle wrote in a form no seat's read can be taken from, whole,
    /// under the side's name. Every address is a sentence, so each node
    /// it names is a mention.
    #[must_use]
    pub fn seats(&self, row: usize, by: Speaker<'_>) -> Vec<SeatSaid> {
        let Some(kind) = self.rows().get(row).map(MateRow::kind) else {
            return Vec::new();
        };
        let kind_word = MATE_KINDS
            .iter()
            .find(|(of, _)| *of == kind)
            .map(|&(_, word)| word);
        self.seat_lights(row)
            .into_iter()
            .map(|(side, seat, read, lights)| {
                let said = match &read {
                    SeatRead::Nothing => None,
                    SeatRead::OwnFrame => Some(Sentence::from(datum_side_said(kind))),
                    SeatRead::Datum(_, said) => Some(sentence!(by.mention(said))),
                    SeatRead::Picked(pick, _) => Some(Said(*pick, by).sentence()),
                    SeatRead::Written(reads, _) => Some(reads.said(by)),
                };
                // A rim that is a whole pivot is said as one.
                let whole = self.rows()[row].side(side).seats().len() == 1;
                let mut on: Vec<RecipeNodeId> = lights
                    .iter()
                    .filter_map(|pair| match &pair.what {
                        Referent::Entity(_, on) => Some(on.node()),
                        Referent::Datum(_) => None,
                    })
                    .collect();
                on.dedup();
                SeatSaid {
                    side,
                    word: seat.and_then(|seat| seat.name().filter(|_| !whole).or(kind_word)),
                    body: match on.as_slice() {
                        &[node] => Some(sentence!(by.node(node))),
                        _ => None,
                    },
                    holds: match said {
                        Some(said) => SeatHolds::This(said, lights),
                        None => SeatHolds::Nothing(seat_asks(kind, seat.unwrap_or(MateSeat::One))),
                    },
                }
            })
            .collect()
    }

    /// **What each seat of row `row` reads**, `on`'s then `to`'s: a side
    /// read whole has no seat.
    fn seat_reads(&self, row: usize) -> Vec<(MateSide, Option<MateSeat>, SeatRead<'_>)> {
        let Some(mate) = self.rows().get(row) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for side in [MateSide::On, MateSide::To] {
            let drafted = mate.side(side);
            if let Some((node, said)) = drafted
                .datum_given()
                .filter(|_| datum_role(mate.kind).is_some())
            {
                out.push((side, None, SeatRead::Datum(node, said)));
                continue;
            }
            if side == MateSide::On && mate.datum {
                out.push((side, None, SeatRead::OwnFrame));
                continue;
            }
            if let (
                true,
                MateSideDraft::Written {
                    reads: WrittenReads::Whole(whole),
                    ..
                },
            ) = (drafted.is_written(), drafted.given())
            {
                out.push((side, None, SeatRead::Written(whole, HowRead::AsWritten)));
                continue;
            }
            for &seat in drafted.seats() {
                let read = match drafted.filled(seat) {
                    Some((SeatHold::Picked(pick, _), how)) => SeatRead::Picked(pick, how),
                    Some((SeatHold::Written(_, reads, _), how)) => SeatRead::Written(reads, how),
                    None => SeatRead::Nothing,
                };
                out.push((side, Some(seat), read));
            }
        }
        out
    }

    /// What the picture lights for `read`, at `seat` of row `row`.
    fn lights(&self, row: usize, seat: Option<MateSeat>, read: &SeatRead<'_>) -> Vec<Paired> {
        let Some(mate) = self.rows().get(row) else {
            return Vec::new();
        };
        let kind = mate.kind();
        // Lit together, the pair a mate holds whole is told from the rest.
        let role = match &mate.pair {
            Some(pair) if pair.nth > 0 => PairRole::Second,
            _ => seat_pair(kind, seat.unwrap_or(MateSeat::One)),
        };
        let datum = |node| {
            vec![Paired {
                role,
                what: Referent::Datum(node),
                gives: datum_role(kind).flatten().map(Gives::Role),
            }]
        };
        match read {
            SeatRead::Nothing => Vec::new(),
            SeatRead::OwnFrame => self
                .door()
                .map_or_else(Vec::new, |door| datum(door.placement)),
            SeatRead::Datum(node, _) => datum(*node),
            SeatRead::Picked(pick, how) => {
                let pick = pick.pick();
                vec![Paired {
                    role,
                    what: Referent::Entity(pick.name().clone(), pick.on()),
                    gives: how.gives(),
                }]
            }
            SeatRead::Written(reads, how) => {
                let mut out = Vec::new();
                reads.pairs(role, &mut out);
                // Of a kind it was not written for, the row's kind says
                // what is taken, not the read.
                if *how != HowRead::AsWritten {
                    for pair in &mut out {
                        pair.gives = how.gives();
                    }
                }
                out
            }
        }
    }

    /// **A held pick's node as a refusal says it**: by the label the
    /// tool kept; as `doc` holds it only when nothing named was kept.
    fn spoken(
        doc: &Doc<ProfileProgram>,
        pick: &HeldPick<MatePick>,
        node: RecipeNodeId,
    ) -> SpokenNode {
        match pick.said().spoken(node) {
            kept if kept.kind().is_some() => kept,
            _ => doc.spoken(node),
        }
    }

    /// **Bring the draft up to the landed pair**: each held pick whose
    /// reference no longer resolves against the landed pair `doc`,
    /// `eval` empties its seat, and then a draft over a bundle its
    /// placement no longer holds in `committed`, the document the
    /// history is on, is loaded again (or dropped, with its placement):
    /// the landed pair may answer an older document while an edit
    /// evaluates, and the draft's bundle is the committed one's. What
    /// each row's entities lie on is read off the landed pair again, and
    /// a draft held over what it read before is offered again. Returns
    /// the typed events, the drops first.
    pub fn reconcile(
        &mut self,
        committed: &Doc<ProfileProgram>,
        (doc, eval): (&Doc<ProfileProgram>, &Evaluation<f64>),
    ) -> Vec<PlacementEvent> {
        let events = self.follow(committed, (doc, eval));
        if self.read_carriers(doc, eval)
            && let Some(draft) = self.draft.as_mut()
            && draft.offer.refused().is_some()
        {
            draft.offer.changed();
        }
        events
    }

    /// [`Self::reconcile`]'s drops and its reload.
    fn follow(
        &mut self,
        committed: &Doc<ProfileProgram>,
        (doc, eval): (&Doc<ProfileProgram>, &Evaluation<f64>),
    ) -> Vec<PlacementEvent> {
        // A split `committed` no longer holds stops waiting for its half.
        if self
            .awaiting_half
            .as_ref()
            .is_some_and(|split| committed.node(split.id()).is_none())
        {
            self.awaiting_half = None;
        }
        // A question goes with what it is about: the body to place, or a
        // placement to choose, gone. A Place that waits on a source is
        // asked again: the sources offered are those that read the body
        // now, one left is nothing to choose, and an anonymous source no
        // placement reads any more needs no name.
        let moot = match &mut self.asking {
            None => false,
            Some(PlaceAsk::Name { body, source, .. }) => {
                committed.unresolved_read(*source).is_some()
                    || crate::world::place_asks(committed, body)
                        != crate::world::PlaceAsks::Name(*source)
            }
            Some(PlaceAsk::Source { body, sources, .. }) => {
                match crate::world::place_asks(committed, body) {
                    crate::world::PlaceAsks::Source(now)
                        if now
                            .iter()
                            .all(|&source| committed.unresolved_read(source).is_none()) =>
                    {
                        *sources = now;
                        false
                    }
                    _ => true,
                }
            }
            Some(PlaceAsk::Placement(placements)) => {
                placements.iter().any(|&at| committed.node(at).is_none())
            }
        };
        if moot {
            self.asking = None;
        }
        let mut events = Vec::new();
        let numbers: Vec<RowAt> = (0..self.rows().len()).map(|at| self.numbered(at)).collect();
        let rows = self.draft.iter_mut().flat_map(|d| d.rows.iter_mut());
        for (&at, row) in numbers.iter().zip(rows) {
            for side in [MateSide::On, MateSide::To] {
                let resolution = |pick: &MatePick| {
                    let on = pick.on();
                    crate::nodes::pick_resolution(doc, eval, on.node(), on.body(), pick.name())
                };
                // Of the picks lost, those at a seat, or that a seat
                // waits over: one another pick stands in for is not said.
                let view = row.side(side);
                let lost: Vec<(HeldPick<MatePick>, Option<MateSeat>)> = view
                    .given()
                    .entities()
                    .iter()
                    .filter_map(|given| match given {
                        SeatHold::Picked(held, _) if !resolves(&resolution(held.pick())) => {
                            Some((given, held))
                        }
                        _ => None,
                    })
                    .map(|(given, held)| {
                        let seat = given.seat_in(row.kind, held.pick().entity());
                        let stood_in = !view.seats().contains(&seat)
                            || view
                                .pick(seat)
                                .is_some_and(|seated| seated.pick() != held.pick());
                        (held.clone(), (!stood_in).then_some(seat))
                    })
                    .collect();
                if lost.is_empty() {
                    continue;
                }
                if let MateSideDraft::Given(holds) = row.side_mut(side) {
                    holds.retain(|held| match held {
                        SeatHold::Picked(held, _) => {
                            !lost.iter().any(|(lost, _)| lost.pick() == held.pick())
                        }
                        SeatHold::Written(..) => true,
                    });
                }
                for (pick, seat) in lost {
                    let Some(seat) = seat else {
                        continue;
                    };
                    let resolution = Box::new(resolution(pick.pick()));
                    events.push(PlacementEvent::PickLost {
                        row: at,
                        side,
                        seat,
                        pick,
                        resolution,
                    });
                }
            }
        }
        if !events.is_empty()
            && let Some(draft) = self.draft.as_mut()
            && draft.offer.landing().is_none()
        {
            draft.offer.changed();
        }
        // The placement as the document speaks it now, while it holds it:
        // what a notice says of it once it is gone.
        if let Some(draft) = self.draft.as_mut()
            && committed.node(draft.door.placement).is_some()
        {
            draft.said = Named::of(committed, draft.door.placement);
        }
        // A change landing is judged when it has landed (`Self::landed`).
        if let Some(PlaceDoor { placement, base }) =
            self.door().filter(|_| self.landing().is_none())
        {
            let placement = *placement;
            let doc = committed;
            let held = crate::session::held_placement(doc, placement);
            match held {
                None => {
                    let said = self.draft.take().map(|draft| draft.said.node().clone());
                    events.push(PlacementEvent::PlacementGone {
                        placement: said.unwrap_or_else(|| doc.spoken(placement)),
                    });
                    return events;
                }
                Some(held) if held != *base => {
                    self.reload(doc, placement);
                    events.push(PlacementEvent::Reloaded {
                        placement: doc.spoken(placement),
                    });
                }
                Some(_) => {}
            }
        }
        events
    }

    /// **Row `at`'s mate**, its sides read off its picks or as the
    /// bundle wrote them, `to` in the row's sense.
    fn row_mate(
        doc: &Doc<ProfileProgram>,
        ev: Option<&Evaluation<f64>>,
        (at, row): (RowAt, &MateRow),
        placement: RecipeNodeId,
        datum: bool,
    ) -> Result<ProposedMate, PlacementError> {
        let sided = |side: MateSide| -> Result<(RoleRead<Operand>, Vec<SitedRef>), PlacementError> {
            let drafted = row.side(side);
            if let Some(read) = row.written_over(side) {
                return Ok((read, Vec::new()));
            }
            let turned = row.turned_side(side);
            if let Some(datum) = drafted.datum() {
                if doc.node(datum).is_none() {
                    let gone = drafted.held_nodes();
                    let said = gone
                        .into_iter()
                        .next()
                        .map_or_else(|| doc.spoken(datum), |(_, said)| said);
                    return Err(PlacementError::PickGone {
                        side,
                        node: crate::nodes::Named::spoken(doc, said),
                    });
                }
                let read = datum_side(datum, row.kind).ok_or(PlacementError::DatumKind {
                    row: at,
                    kind: row.kind,
                })?;
                // The offset first, along the datum's own normal axis,
                // then a frame turned over: the offset runs out of the
                // datum whatever sense the row reads it in.
                let read = match (side, row.offset(), offset_role(row.kind)) {
                    (MateSide::To, Some(by), Some(role)) => offset_read(read, role, by.clone()),
                    _ => read,
                };
                let read = if turned { turned_over(read) } else { read };
                return Ok((read, Vec::new()));
            }
            if side == MateSide::On && datum {
                return datum_side(placement, row.kind)
                    .map(|own| if turned { turned_over(own) } else { own })
                    .map(|own| (own, Vec::new()))
                    .ok_or(PlacementError::DatumKind {
                        row: at,
                        kind: row.kind,
                    });
            }
            let mut reads = Vec::new();
            let mut sites = Vec::new();
            let unread = drafted.unread();
            for &seat in drafted.seats() {
                let Some((held, how)) = drafted.filled(seat) else {
                    // What was given for the seat, and is not read at it.
                    let given = unread.iter().rev().find_map(|unread| match unread {
                        LetGo::Unread(shape, at) if *at == seat => Some(*shape),
                        _ => None,
                    });
                    return Err(match given {
                        Some(shape) => PlacementError::KindDoesNotRead {
                            row: at,
                            side,
                            kind: row.kind,
                            entity: shape.entity,
                            carrier: shape.carrier,
                        },
                        None => PlacementError::SeatEmpty {
                            row: at,
                            side,
                            seat,
                        },
                    });
                };
                let reading = match (held, how) {
                    (SeatHold::Written(read, ..), HowRead::AsWritten) => {
                        reads.push(read.clone());
                        continue;
                    }
                    (_, HowRead::As(reading)) => Some(reading),
                    (_, HowRead::Unknown | HowRead::AsWritten) => None,
                };
                if let SeatHold::Picked(held, _) = held
                    && doc.node(held.pick().node()).is_none()
                {
                    return Err(PlacementError::PickGone {
                        side,
                        node: crate::nodes::Named::spoken(
                            doc,
                            Self::spoken(doc, held, held.pick().node()),
                        ),
                    });
                }
                let (site, read) = match (held.read_by(doc, ev, side), held) {
                    (Some(read), _) => read,
                    (None, SeatHold::Picked(held, _)) => {
                        return Err(PlacementError::MemberUnread {
                            side,
                            node: crate::nodes::Named::spoken(
                                doc,
                                Self::spoken(doc, held, held.pick().node()),
                            ),
                        });
                    }
                    (None, SeatHold::Written(..)) => {
                        unreachable!("a seat as written is read again by its one entity")
                    }
                };
                let Some(reading) = reading else {
                    return Err(PlacementError::EntityUnknown {
                        row: at,
                        side,
                        kind: row.kind,
                        failed: ev
                            .and_then(|ev| failed_under(doc, ev, &read))
                            .map(|node| crate::nodes::Named::of(doc, node)),
                    });
                };
                sites.extend(site);
                reads.push(reading.side(read));
            }
            let read = composed(row.kind, reads);
            let read = if turned { turned_over(read) } else { read };
            let read = match (side, row.offset(), offset_role(row.kind)) {
                (MateSide::To, Some(by), Some(role)) => offset_read(read, role, by.clone()),
                _ => read,
            };
            Ok((read, sites))
        };
        let (on, on_sites) = sided(MateSide::On)?;
        let (to, to_sites) = sided(MateSide::To)?;
        let sense = if row.flip() {
            MateSense::Opposed
        } else {
            MateSense::Same
        };
        Ok(ProposedMate {
            rows: vec![at.row],
            mate: Mate {
                on,
                to,
                sensed: holds_sense(row.kind).then(|| Sensed {
                    sense,
                    orient: row
                        .loaded
                        .map_or(Orientation::IDENTITY, |loaded| loaded.orient),
                }),
            },
            on: on_sites,
            to: to_sites,
        })
    }

    /// **What [`Self::proposal`] reads of the tool** ([`ProposalInputs`]).
    /// Every field of the draft is named here, so a new one is either
    /// read or set aside on purpose.
    #[must_use]
    pub fn proposal_inputs(&self) -> ProposalInputs {
        ProposalInputs(self.draft.as_ref().map(|draft| {
            let PlaceDraft {
                door,
                said: _,
                rows,
                loaded_rows: _,
                typed,
                active: _,
                focused_while_landing: _,
                just_landed: _,
                target,
                loaded_target: _,
                struck_values,
                offer: _,
                wrote: _,
                datum,
            } = draft;
            DraftInputs {
                door: door.clone(),
                rows: rows.clone(),
                typed: typed.clone(),
                target: target.clone(),
                struck_values: struck_values.clone(),
                datum: *datum,
            }
        }))
    }

    /// **The editor's bundle, derived from the draft** against the landed
    /// pair `doc`, `ev`: each live row's mate, and the value rows on the
    /// freedoms they leave — typed, loaded, or measured where the copy
    /// stands seated on the mates (module docs).
    ///
    /// # Errors
    ///
    /// Every arm of [`PlacementError`] a draft can carry — see each.
    pub fn proposal(
        &self,
        doc: &Doc<ProfileProgram>,
        ev: &Evaluation<f64>,
        tol: Tol,
    ) -> Result<PlacementProposal, PlacementError> {
        let ProposalInputs(Some(mut draft)) = self.proposal_inputs() else {
            return Err(PlacementError::NoDoor);
        };
        // Each entity is read as `ev` holds it.
        for row in &mut draft.rows {
            row.read_carriers(doc, ev);
        }
        // Two that make no pose are refused as they are picked, before the
        // row's other side is.
        for (at, mate) in draft.rows.iter().enumerate().filter(|(_, m)| !m.struck) {
            for side in [MateSide::On, MateSide::To] {
                let view = mate.side(side);
                if !view.is_written()
                    && let Some(why) = view.none_beside((ev, tol))
                {
                    let row = RowAt::of(&draft.rows, at);
                    return Err(PlacementError::NoneBeside { row, side, why });
                }
            }
        }
        let opens = opening_senses(&mut draft, doc, ev, tol);
        // A new row with a seat still empty is no part of the placement
        // yet: the bundle leaves it out.
        let live: Vec<usize> = (0..draft.rows.len())
            .filter(|&at| !draft.rows[at].struck && !draft.rows[at].incomplete())
            .collect();
        if let Some(&at) = live.iter().find(|&&at| draft.rows[at].unread) {
            return Err(PlacementError::KindUnread {
                row: RowAt::of(&draft.rows, at),
            });
        }
        let Together {
            mut mates,
            opens,
            offsets_gone,
        } = together(&mut draft, (doc, ev, tol), &live, opens)?;
        let as_loaded = |mate: &ProposedMate| {
            let rows: Vec<&MateRow> = mate.rows.iter().map(|&at| &draft.rows[at]).collect();
            whole_as_loaded(&rows).then(|| rows[0].loaded()).flatten()
        };
        // A loaded value struck for reading another space is no longer
        // loaded: its freedom is measured afresh.
        let base: &[Constraint<Formula>] = &draft
            .door
            .base
            .constraints
            .iter()
            .filter(|c| !draft.struck_values.contains(&c.id))
            .cloned()
            .collect::<Vec<_>>();
        // The chart: the first live mate fixing a direction. While it is
        // the bundle's own, as loaded, its orientation, its slides and its
        // values keep their meaning; otherwise its orientation is the
        // seat's, and its constants are measured again.
        let chart = chart_mate(doc, mates.iter().map(|m| &m.mate));
        let base_mates: Vec<(ConstraintId, &Mate<Formula>)> = base
            .iter()
            .filter_map(|c| c.mate().map(|m| (c.id, m)))
            .collect();
        let base_chart =
            chart_mate(doc, base_mates.iter().map(|&(_, m)| m)).map(|k| base_mates[k].0);
        let chart_kept = match chart {
            Some(k) => as_loaded(&mates[k]).is_some_and(|id| Some(id) == base_chart),
            None => base_chart.is_none(),
        };
        let placement = draft.door.placement;
        let written: Vec<Mate<Formula>> = mates.iter().map(|m| m.mate.clone()).collect();
        let seated = seat::seat_after(doc, ev, placement, &written, tol, |run| {
            crate::session::retarget(run, placement, &draft.target)
        });
        if let (Some(k), Some(orient)) = (chart, seated.as_ref().and_then(|s| s.orient))
            && !chart_kept
            && let Some(sensed) = &mut mates[k].mate.sensed
        {
            sensed.orient = orient;
        }
        let written: Vec<Mate<Formula>> = mates.iter().map(|m| m.mate.clone()).collect();
        let loaded_slides = || {
            SlideAxes::of(base.iter().filter_map(|c| match c.value()?.coord {
                Coord::Slide(Some(axis)) => Some(axis),
                _ => None,
            }))
        };
        let along = if chart.is_some() && chart_kept {
            Some(loaded_slides())
        } else {
            seated
                .as_ref()
                .and_then(|s| s.along(chart.map(|k| written[k].orient())))
        };
        // A loaded freedom that names its direction stays itself while
        // the mates leave it ([`Placed::freedoms_keeping`]).
        let loaded_coords: Vec<Coord> = base
            .iter()
            .filter_map(|c| c.value().map(|v| v.coord.clone()))
            .collect();
        let coords = Placed::freedoms_keeping(doc, &written, along, &loaded_coords);
        let measured = seated.as_ref().map_or_else(
            || vec![None; coords.len()],
            |seated| seated.read(chart.map(|k| written[k].orient()), &coords, tol),
        );
        // Every value the draft held, typed or loaded: each lands on a
        // freedom the mates leave, or is said dropped.
        let loaded: Vec<(ConstraintId, &Value<Formula>)> = base
            .iter()
            .filter_map(|c| c.value().map(|v| (c.id, v)))
            .collect();
        let mut values = Vec::new();
        let mut landed: Vec<ConstraintId> = Vec::new();
        for (coord, measured) in coords.iter().zip(&measured) {
            if let Some((_, by)) = draft.typed.iter().find(|(c, _)| c == coord) {
                values.push(ValueRow {
                    coord: coord.clone(),
                    by: by.clone(),
                    from: ValueFrom::Typed,
                });
                continue;
            }
            let same = loaded
                .iter()
                .find(|(id, v)| v.coord == *coord && !landed.contains(id));
            if let Some(&(id, v)) = same
                && (measured.is_none() || seat::keeps_as_written(doc, placement, id, chart_kept))
            {
                landed.push(id);
                values.push(ValueRow {
                    coord: coord.clone(),
                    by: v.by.clone(),
                    from: ValueFrom::Loaded(id),
                });
                continue;
            }
            if let Some(same) = same {
                // A constant whose chart changed is measured again in its
                // own place.
                landed.push(same.0);
            }
            let Some(by) = *measured else {
                // The mates' poses do not evaluate where the copy stands,
                // so this freedom reads no number: it is said, written by
                // the kernel's fill rule (the constant `0`,
                // [`Placed::of`]), and the verdict names the mate's fault.
                values.push(ValueRow {
                    coord: coord.clone(),
                    by: Formula::zero(coord.dimension()),
                    from: ValueFrom::Unmeasured,
                });
                continue;
            };
            // A loaded turn whose freedom goes is carried onto this one
            // only where the kernel states the two one rotation about one
            // line ([`editor_core::mate::spin_as_chain_turn`]), with the
            // exact quarter turns between their zeros.
            if let Some((id, carried)) = carried_turn(
                doc,
                ev,
                tol,
                coord.clone(),
                &coords,
                &loaded,
                &landed,
                seated.as_ref(),
                placement,
                base_chart,
                chart.map(|k| written[k].orient()),
            )
            .transpose()?
            {
                landed.push(id);
                values.push(ValueRow {
                    coord: coord.clone(),
                    by: carried,
                    from: ValueFrom::Loaded(id),
                });
                continue;
            }
            values.push(ValueRow {
                coord: coord.clone(),
                by: seat::number(by, coord.dimension()).ok_or_else(|| {
                    PlacementError::Unwritable {
                        coord: coord.clone(),
                        by,
                    }
                })?,
                from: ValueFrom::Measured,
            });
        }
        let gone = loaded
            .iter()
            .filter(|(id, _)| !landed.contains(id))
            .filter(|(_, v)| !coords.contains(&v.coord));
        let (retired, read): (Vec<_>, Vec<_>) =
            gone.partition(|(id, _)| written_constant(doc, placement, *id));
        let row = |&(id, v): &(ConstraintId, &Value<Formula>)| ValueRow {
            coord: v.coord.clone(),
            by: v.by.clone(),
            from: ValueFrom::Loaded(id),
        };
        let retired: Vec<ValueRow> = retired.iter().map(row).collect();
        let typed_gone = draft.typed.iter().filter(|(c, _)| !coords.contains(c));
        let dropped: Vec<ValueRow> = read
            .iter()
            .map(row)
            .chain(typed_gone.map(|(coord, by)| ValueRow {
                coord: coord.clone(),
                by: by.clone(),
                from: ValueFrom::Typed,
            }))
            .collect();
        // A loaded row keeps its id, a value carried or measured on a
        // freedom keeps the id of the value it replaces; every other
        // constraint is minted where the bundle lands.
        let mut minted = 0;
        let mut fresh = || {
            minted += 1;
            ConstraintId::placeholder(minted)
        };
        let mut used: Vec<ConstraintId> = Vec::new();
        let mut bundle: Vec<Constraint<Formula>> = Vec::new();
        for proposed in &mates {
            let held = (proposed.rows.iter())
                .find_map(|&at| draft.rows[at].loaded())
                .filter(|id| !used.contains(id));
            used.extend(held);
            bundle.push(Constraint {
                id: held.unwrap_or_else(&mut fresh),
                kind: ConstraintKind::Mate(proposed.mate.clone()),
            });
        }
        for row in &values {
            let id = match row.from {
                ValueFrom::Loaded(id) => Some(id),
                ValueFrom::Typed | ValueFrom::Measured | ValueFrom::Unmeasured => loaded
                    .iter()
                    .find(|(id, v)| v.coord == row.coord && !used.contains(id))
                    .map(|(id, _)| *id),
            }
            .filter(|id| !used.contains(id))
            .unwrap_or_else(&mut fresh);
            used.push(id);
            bundle.push(Constraint::of_value(
                id,
                Value {
                    coord: row.coord.clone(),
                    by: row.by.clone(),
                },
            ));
        }
        let apart = pairs_apart(&draft, (doc, ev, tol), &mates);
        Ok(PlacementProposal {
            door: draft.door.clone(),
            offsets_gone,
            apart,
            mates,
            values,
            dropped,
            retired,
            target: draft.target.clone(),
            bundle,
            opens,
        })
    }

    /// **Each row keeps the sense `proposal` opened it in**
    /// ([`PlacementProposal::opens`]), which is what its controls then
    /// show. The draft writes the bundle it wrote before, so nothing is
    /// offered again.
    pub fn open_senses(&mut self, proposal: &PlacementProposal) {
        let Some(draft) = self.draft.as_mut() else {
            return;
        };
        for &(at, flip) in &proposal.opens {
            if let Some(row) = draft.rows.get_mut(at) {
                row.opens = Some(flip);
            }
        }
    }
}

/// **The sense each row of `draft` given none opens in**, written into
/// it and answered by the row's place: where a live mate before the row
/// fixes the row's direction, the sense that agrees; each is asked in
/// turn, and the first that fixes it answers. A landed mate struck out
/// is asked after them: it is what stands the copy as it is, and the row
/// that replaces it turns no copy over. What a mate fixes
/// is the solve's to say ([`crate::one_mate::Asked::agreeing`]), whatever
/// the kinds of the two. A row no mate before it says anything of keeps
/// the sense it has.
fn opening_senses(
    draft: &mut DraftInputs,
    doc: &Doc<ProfileProgram>,
    ev: &Evaluation<f64>,
    tol: Tol,
) -> Vec<(usize, bool)> {
    let live = |row: &MateRow| !row.struck && !row.unread && !row.incomplete();
    let mut opens = Vec::new();
    for at in 1..draft.rows.len() {
        let row = &draft.rows[at];
        // Where a pair of it leaves, its mate may read the sense it did not.
        let follows = row.sense_follows() && row.mate_is_whole(&draft.rows);
        if row.flip.is_some() || senses(row.kind).is_none() || !live(row) || follows {
            continue;
        }
        let read = |at: usize, row: &MateRow| {
            let mate = PlacementEditor::row_mate(
                doc,
                Some(ev),
                (RowAt::of(&draft.rows, at), row),
                draft.door.placement,
                draft.datum,
            )
            .ok()?
            .mate;
            Asked::read(doc, ev, tol, (draft.door.placement, &draft.target), mate)
        };
        let plain = MateRow {
            flip: Some(false),
            ..row.clone()
        };
        let Some(asked) = read(at, &plain) else {
            continue;
        };
        let standing = (0..at).filter(|&before| live(&draft.rows[before]));
        let leaving = (0..at).filter(|&before| {
            let row = &draft.rows[before];
            row.struck && !row.unread && !row.incomplete()
        });
        // The mate it was a pair of, whole, where the pairs before it leave.
        let was = row.pair.as_ref().and_then(|_| {
            let held = draft.door.base.constraints.iter();
            let mate = held.clone().find(|c| Some(c.id) == row.loaded())?.mate()?;
            let onto = (draft.door.placement, &draft.target);
            Asked::read(doc, ev, tol, onto, mate.clone())?.agreeing(&asked, tol)
        });
        let agreeing = was.or_else(|| {
            standing
                .chain(leaving)
                .find_map(|before| read(before, &draft.rows[before])?.agreeing(&asked, tol))
        });
        if let Some(turned) = agreeing {
            draft.rows[at].opens = Some(turned);
            opens.push((at, turned));
        }
    }
    opens
}

/// What [`together`] makes of a draft's rows.
struct Together {
    mates: Vec<ProposedMate>,
    /// The sense each row given none opens in, by its place.
    opens: Vec<(usize, bool)>,
    /// [`PlacementProposal::offsets_gone`].
    offsets_gone: Vec<Formula>,
}

/// Whether `rows` are the whole of one mate seated as the bundle holds it:
/// what they are stood off by aside, so a chart on it is the bundle's.
fn whole_as_loaded(rows: &[&MateRow]) -> bool {
    rows.iter().all(|row| {
        row.as_loaded() && (row.pair.as_ref()).is_none_or(|pair| pair.count == rows.len())
    })
}

/// **The mates `draft`'s `live` rows write.** The pairs of a mate that says
/// several are made one again, and a row that repeats an equation of a mate
/// before it makes that mate finer, where the kernel has one mate for the
/// two ([`crate::one_mate::joined`]). A row that joins none is a mate of its
/// own, and the door says why it may not be.
///
/// A mate whose pairs all stand as loaded is written as the bundle holds it.
/// A pair given another entity or another sense is asked whether the one
/// mate still holds it; one that only its offset or a removal beside it
/// touches is not, so that a mate whose bodies' angles have parted since
/// can still be edited.
fn together(
    draft: &mut DraftInputs,
    read: (&Doc<ProfileProgram>, &Evaluation<f64>, Tol),
    live: &[usize],
    mut opens: Vec<(usize, bool)>,
) -> Result<Together, PlacementError> {
    use crate::one_mate::{joined, joined_as_written, opened_beside};
    let (doc, ev, _) = read;
    let placement = draft.door.placement;
    let row_mate = |draft: &DraftInputs, at: usize| {
        let row = (RowAt::of(&draft.rows, at), &draft.rows[at]);
        PlacementEditor::row_mate(doc, Some(ev), row, placement, draft.datum)
    };
    let kind = |mate: &ProposedMate| editor_core::mate::pin::side_kind(doc, &mate.mate.on);
    let mut mates: Vec<ProposedMate> = Vec::new();
    let mut offsets_gone = Vec::new();
    let mut rest = live;
    while let Some(&first) = rest.first() {
        let pairs = rest
            .iter()
            .take_while(|&&at| at == first || draft.rows[at].pairs_with(&draft.rows[first]))
            .count();
        let (pairs, later) = rest.split_at(pairs);
        rest = later;
        let rows: Vec<&MateRow> = pairs.iter().map(|&at| &draft.rows[at]).collect();
        if let Some(pair) = rows[0].pair.clone() {
            let held = (draft.door.base.constraints.iter())
                .find(|c| Some(c.id) == rows[0].loaded())
                .and_then(Constraint::mate);
            let as_held = whole_as_loaded(&rows)
                && pair.offset == pair.written
                && rows.iter().all(|row| row.as_written());
            if let (Some(mate), true) = (held, as_held) {
                mates.push(ProposedMate {
                    mate: mate.clone(),
                    rows: pairs.to_vec(),
                    on: Vec::new(),
                    to: Vec::new(),
                });
                continue;
            }
            let mut one = row_mate(draft, first)?;
            let mut stray = Vec::new();
            for &at in &pairs[1..] {
                let mut next = row_mate(draft, at)?;
                let settled = (one.rows.iter().chain([&at])).all(|&at| draft.rows[at].as_loaded());
                let mut made = if settled {
                    joined_as_written(doc, &one, &next)
                } else {
                    joined(read, &one, &next).ok().flatten()
                };
                let row = &draft.rows[at];
                if made.is_none() && row.sense_follows() {
                    // Its sense is no one's choice: the other way round.
                    draft.rows[at].opens = Some(!row.flip());
                    let turned = row_mate(draft, at)?;
                    made = joined(read, &one, &turned).ok().flatten();
                    if made.is_some() {
                        next = turned;
                    }
                }
                match made {
                    Some(made) => one = made,
                    None => stray.push(next),
                }
            }
            if let Some(by) = &pair.offset
                && !stand_off_whole(draft, read, &mut one, (first, &pair), by)
            {
                offsets_gone.push(by.clone());
            }
            mates.push(one);
            mates.extend(stray);
            continue;
        }
        let mut next = row_mate(draft, first)?;
        let repeats = |mates: &[&ProposedMate], next: &ProposedMate| {
            let kinds: Vec<VarKind> = (mates.iter().copied().chain([next]))
                .filter_map(kind)
                .collect();
            repeat_an_equation(&kinds)
        };
        let mut made = None;
        for (nth, mate) in mates.iter().enumerate() {
            let settled = (mate.rows.iter().chain([&first])).all(|&at| draft.rows[at].as_loaded());
            // A datum's near side is a role of its own frame, and no cut.
            if draft.datum || settled || !repeats(&[mate], &next) {
                continue;
            }
            // Which way round a row given no sense is, where no mate before
            // it says: as it stands with that mate in place.
            let agreed = opens.iter().any(|&(at, _)| at == first);
            let row = &draft.rows[first];
            let senses = if row.flip.is_none() && !agreed && senses(row.kind).is_some() {
                let plain = MateRow {
                    flip: Some(false),
                    ..row.clone()
                };
                let numbered = RowAt::of(&draft.rows, first);
                let plain = PlacementEditor::row_mate(
                    doc,
                    Some(ev),
                    (numbered, &plain),
                    placement,
                    draft.datum,
                )?;
                opened_beside(read, (placement, &draft.target), mate, &plain)
            } else {
                Vec::new()
            };
            for turned in senses
                .iter()
                .copied()
                .map(Some)
                .chain(senses.is_empty().then_some(None))
            {
                if let Some(turned) = turned {
                    draft.rows[first].opens = Some(turned);
                    next = row_mate(draft, first)?;
                }
                if let Ok(Some(one)) = joined(read, mate, &next) {
                    made = Some((nth, one));
                    break;
                }
            }
            if made.is_none()
                && let Some(&turned) = senses.first()
            {
                draft.rows[first].opens = Some(turned);
                next = row_mate(draft, first)?;
            }
            if !senses.is_empty()
                && let Some(turned) = draft.rows[first].opens
            {
                opens.push((first, turned));
            }
            break;
        }
        match made {
            Some((nth, one)) => mates[nth] = one,
            None => mates.push(next),
        }
    }
    Ok(Together {
        mates,
        opens,
        offsets_gone,
    })
}

/// `by` the other way: a number as the number, in its unit, and any other
/// formula negated as it is written.
fn negated(by: &Formula) -> Result<Formula, pncad::document::DimensionError> {
    match by
        .as_quantity()
        .filter(|number| number.distribution().is_none())
    {
        Some(number) => Formula::literal_with_unit(-number.value(), by.dim(), number.unit()),
        None => Formula::neg(by.clone()),
    }
}

/// **`mate`, what is left of the mate `pair` was of, stood off by `by`** as
/// the whole was: along its own direction, the way the whole's ran. Answers
/// whether it is: not where no row left runs along it. `first` is its first
/// row.
fn stand_off_whole(
    draft: &DraftInputs,
    read: (&Doc<ProfileProgram>, &Evaluation<f64>, Tol),
    mate: &mut ProposedMate,
    (first, pair): (usize, &PairOf),
    by: &Formula,
) -> bool {
    let (doc, ev, tol) = read;
    let Some(kind) = editor_core::mate::pin::side_kind(doc, &mate.mate.on) else {
        return false;
    };
    let Some(role) = offset_role(kind) else {
        return false;
    };
    let head = &draft.rows[first];
    let runs_on = if kind == pair.kind {
        Some(true)
    } else if head.pair.as_ref().is_some_and(|pair| pair.nth == 0) {
        // A frame's `z` is its held plane's normal, turned as that is; a
        // pivot's axis is its held plane's own.
        Some(pair.kind != VarKind::Frame || !head.flip())
    } else if pair.kind == VarKind::Pivot {
        // The plane a pivot's axis was cut by: along the axis or against it.
        let axis = (draft.rows[..first].iter().enumerate()).rfind(|(_, row)| row.pairs_with(head));
        axis.and_then(|(at, axis)| {
            let plain = MateRow {
                flip: Some(false),
                ..axis.clone()
            };
            let at = (RowAt::of(&draft.rows, at), &plain);
            let axis =
                PlacementEditor::row_mate(doc, Some(ev), at, draft.door.placement, draft.datum)
                    .ok()?
                    .mate;
            let onto = (draft.door.placement, &draft.target);
            let axis = Asked::read(doc, ev, tol, onto, axis)?;
            let plane = Asked::read(doc, ev, tol, onto, mate.mate.clone())?;
            let along = axis.heads()?.1.get().dot(plane.heads()?.1.get());
            Some((along > 0.0) != head.flip())
        })
    } else {
        None
    };
    let signed = match runs_on {
        Some(true) => by.clone(),
        Some(false) => match negated(by) {
            Ok(by) => by,
            Err(_) => return false,
        },
        None => return false,
    };
    let to = as_mating(doc, &mate.mate).to;
    let (bare, own) = read_offset(&to, role);
    let by = match own {
        Some(own) => match Formula::add(own, signed) {
            Ok(by) => by,
            Err(_) => return false,
        },
        None => signed,
    };
    mate.mate.to = offset_read(bare, role, by);
    true
}

/// [`PlacementProposal::apart`] of `mates`.
fn pairs_apart(
    draft: &DraftInputs,
    (doc, ev, tol): (&Doc<ProfileProgram>, &Evaluation<f64>, Tol),
    mates: &[ProposedMate],
) -> Vec<(usize, f64)> {
    let onto = (draft.door.placement, &draft.target);
    let asked = |mate: Mate<Formula>| Asked::read(doc, ev, tol, onto, mate);
    let mut apart = Vec::new();
    for mate in mates.iter().filter(|mate| mate.rows.len() > 1) {
        let Some(whole) = asked(mate.mate.clone()) else {
            continue;
        };
        for &at in &mate.rows[1..] {
            let row = (RowAt::of(&draft.rows, at), &draft.rows[at]);
            let pair =
                PlacementEditor::row_mate(doc, Some(ev), row, draft.door.placement, draft.datum)
                    .ok()
                    .and_then(|pair| asked(pair.mate));
            if let Some(angle) =
                pair.and_then(|pair| whole.leaves_apart(&pair, row.1.sense_follows(), tol))
            {
                apart.push((at, angle));
            }
        }
    }
    apart
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod side_tests {
    use super::*;

    fn own() -> Operand {
        Operand::Output {
            node: RecipeNodeId::WORLD,
            port: 0,
        }
    }

    /// **The lines a landed row leaves stay on that row**: with a new row
    /// before it removed they move up with it, and with it removed they go.
    ///
    /// *Red if* the row that landed is kept by its place alone.
    #[test]
    fn the_landed_rows_lines_follow_it_when_a_row_before_it_leaves() {
        let (doc, _, copies) = crate::test_support::two_blocks_apart(pncad::tolerance::witness());
        let mut tool = PlacementEditor::edit(&doc, copies[1]).expect("a placement");
        tool.add_mate(VarKind::Axis);
        tool.add_mate(VarKind::Plane);
        let draft = tool.draft.as_mut().expect("open");
        (draft.active, draft.just_landed) = (None, Some(1));
        tool.strike(0, true);
        assert_eq!((tool.rows().len(), tool.lit_row()), (1, Some(0)));
        tool.strike(0, true);
        assert_eq!(tool.lit_row(), None);
    }

    /// A direction picked on a face is the face's plane read through its
    /// normal, with no flip: the mate holds the sense, so a side carries
    /// none.
    #[test]
    fn a_directions_side_is_its_role_read() {
        let reading = MateReading {
            pose: ReadPose::Plane,
            role: Some(pose::PoseRole::Normal),
        };
        assert_eq!(
            reading.side(own()),
            RoleRead::through(
                Operand::Pose(Box::new(pose::PoseDef::Plane { face: own() })),
                pose::PoseRole::Normal
            )
        );
    }

    use crate::test_support::len;

    /// **A mate field's typed number re-opens positionally**: an offset
    /// typed `0.00004 mm` shows `0.00004 mm`, not the source's
    /// `4e-5 mm`, and types back through the field's own door
    /// ([`typed_offset`]) to the value; a value far past 1e16 of its unit
    /// is its digits too.
    #[test]
    fn a_mate_fields_number_reopens_positionally_and_types_back() {
        let doc = Doc::<ProfileProgram>::empty_derived(
            "mate-value-text",
            pncad::geom_core::Tol::witness(),
        );
        for (metres, text) in [
            (4.0e-8, "0.00004 mm"),
            (0.025, "25 mm"),
            (1.0e17, "100000000000000000000 mm"),
        ] {
            let by = crate::test_support::len_mm(metres);
            let shown = value_text(&doc, &by);
            assert_eq!(shown, text, "{metres} m");
            let back = typed_offset(&doc, &shown)
                .expect("the field's text types back")
                .expect("a nonempty offset");
            assert_eq!(back.literal_value(), Some(metres), "{shown}");
        }
    }

    /// **The zero rule at a length seat, spelling by spelling**
    /// (`Formula::is_zero`): each bare spelling of zero parses to the
    /// lone constant and is the seat's zero; a zero written in a unit is
    /// not the lone constant — a length's stays the length written, an
    /// angle's is refused as an angle.
    #[test]
    fn the_zero_rule_at_a_length_seat() {
        let doc =
            Doc::<ProfileProgram>::empty_derived("zero-rule", pncad::geom_core::Tol::witness());
        for text in ["0", "0.0", "0.", "0e0", "-0", "00", "-0.0", "0.00"] {
            let parsed = crate::session::parse_text(&doc, text);
            assert!(
                parsed.as_ref().is_ok_and(Formula::is_zero),
                "{text:?} parses to the lone zero: {parsed:?}"
            );
            let typed = typed_offset(&doc, text);
            assert!(
                matches!(&typed, Ok(Some(zero)) if *zero == Formula::zero(Dimension::Length)),
                "{text:?} is the length seat's constant zero: {typed:?}"
            );
        }
        for text in ["0 mm", "0 m", "0.0 mm"] {
            let parsed = crate::session::parse_text(&doc, text);
            assert!(
                parsed.as_ref().is_ok_and(|formula| !formula.is_zero()),
                "{text:?} is a length written, not the lone zero: {parsed:?}"
            );
            let typed = typed_offset(&doc, text);
            assert!(
                matches!(&typed, Ok(Some(written)) if *written != Formula::zero(Dimension::Length)),
                "{text:?} stays the length written: {typed:?}"
            );
        }
        for text in ["0 deg", "0 rad", "0.0 deg"] {
            let parsed = crate::session::parse_text(&doc, text);
            let typed = typed_offset(&doc, text);
            assert!(
                matches!(
                    &typed,
                    Err(TypedValueError::OffsetDimension {
                        found: Dimension::Angle
                    })
                ),
                "{text:?} is an angle, refused at a length seat: {typed:?} (parsed {parsed:?})"
            );
        }
        // Not lone: a product or a sum that happens to be zero.
        for text in ["0 * 2", "1 - 1"] {
            let typed = typed_offset(&doc, text);
            assert!(
                !matches!(&typed, Ok(Some(zero)) if *zero == Formula::zero(Dimension::Length)),
                "{text:?} is no lone zero: {typed:?}"
            );
        }
    }

    /// A body's frame row, flipped, offset, re-read and offset again: the
    /// second offset replaces the first, never stacks, and the slide runs
    /// along the frame's own `z` (review A, 7535: `offset_read`'s frame
    /// arm once caught a body frame's restood side).
    #[test]
    fn a_body_frames_offset_re_edited_does_not_stack() {
        let through = Operand::Pose(Box::new(pose::PoseDef::Through {
            axis: RoleRead::plain(own()),
            point: RoleRead::plain(own()),
        }));
        let side = RoleRead::plain(turned(through.clone()));
        let role = offset_role(VarKind::Frame).expect("a frame takes an offset");
        let once = offset_read(side.clone(), role, len(0.005));
        assert_eq!(read_offset(&once, role), (side.clone(), Some(len(0.005))));
        let (base, _) = read_offset(&once, role);
        let twice = offset_read(base, role, len(0.002));
        assert_eq!(read_offset(&twice, role), (side, Some(len(0.002))));
        assert_eq!(
            face_pose(&twice.read),
            &through,
            "one slide, under the flip"
        );
    }

    /// **A frame turned over on either side reads turned, and its turn
    /// toggles where it was written** (D10 `[placement.mates]`: a frame
    /// turned over is a flip on its side): a plain flip on `on` alone is
    /// a turn, as one on `to` alone is, one on each is none, and a
    /// loaded row toggles the side that held it, so a turn taken back
    /// takes that flip off rather than adding a second.
    #[test]
    fn a_frame_turned_on_either_side_reads_turned_and_toggles_there() {
        let doc =
            Doc::<ProfileProgram>::empty_derived("frame-turn", pncad::geom_core::Tol::witness());
        let through = Operand::Pose(Box::new(pose::PoseDef::Through {
            axis: RoleRead::plain(own()),
            point: RoleRead::plain(own()),
        }));
        let id = ConstraintId(pncad::document::MintId::new(1, 1));
        let mate = |on: Operand, to: Operand| Mate {
            on: RoleRead::plain(on),
            to: RoleRead::plain(to),
            sensed: None,
        };
        for (what, on, to, flip, turns) in [
            (
                "on turned",
                turned(through.clone()),
                through.clone(),
                true,
                MateSide::On,
            ),
            (
                "to turned",
                through.clone(),
                turned(through.clone()),
                true,
                MateSide::To,
            ),
            (
                "both turned",
                turned(through.clone()),
                turned(through.clone()),
                false,
                MateSide::On,
            ),
            (
                "neither",
                through.clone(),
                through.clone(),
                false,
                MateSide::To,
            ),
        ] {
            let row = MateRow::written(&doc, RecipeNodeId::WORLD, Some(id), &mate(on, to));
            assert_eq!(row.flip(), flip, "{what}");
            assert_eq!(row.written.map(|as_| as_.turns), Some(turns), "{what}");
        }
    }

    /// A datum's xy plane offset reads back as the plane and its
    /// offset; the slide is along the datum's own `z`.
    #[test]
    fn a_datum_planes_offset_reads_back() {
        let xy = RoleRead::through(own(), pose::PoseRole::Xy);
        let role = offset_role(VarKind::Plane).expect("a plane takes an offset");
        let offset = offset_read(xy.clone(), role, len(0.005));
        assert_eq!(read_offset(&offset, role), (xy, Some(len(0.005))));
    }

    /// **How every kind reads every entity a side can be given, and what
    /// the row says of the rest, on either side or both**: the entities a
    /// kind refuses, one whose body has no value, and two members of one
    /// family, whose pieces lie on other carriers than each other.
    ///
    /// The tables here are written out, not read off the editor's, and
    /// the editor's own are held to them.
    #[allow(clippy::panic)]
    mod kind_changes {
        use super::super::*;
        use pncad::geom::{CurveKind as C, SurfaceKind as S};
        use pncad::prelude::RoleSeg;

        /// What a side was given: entities, or a thing no seat holds.
        #[derive(Clone, Debug, PartialEq)]
        enum Held {
            Nothing,
            Shapes(Vec<Shape>),
            Datum,
            Built,
        }

        fn face(kind: S) -> Shape {
            Shape {
                entity: EntityKind::Face,
                carrier: Some(pose::Carrier::Surface(kind)),
            }
        }

        fn edge(kind: C) -> Shape {
            Shape {
                entity: EntityKind::Edge,
                carrier: Some(pose::Carrier::Curve(kind)),
            }
        }

        const VERTEX: Shape = Shape {
            entity: EntityKind::Vertex,
            carrier: None,
        };

        /// A face and an edge whose body has no value.
        const FACE: Shape = Shape {
            entity: EntityKind::Face,
            carrier: None,
        };
        const EDGE: Shape = Shape {
            entity: EntityKind::Edge,
            carrier: None,
        };

        /// Every entity a side can be given.
        fn shapes() -> impl Iterator<Item = Shape> {
            Shape::all().chain([FACE, EDGE])
        }

        /// How a mate of `kind` reads `shape`, `None` where it does not.
        fn reads(kind: VarKind, shape: Shape) -> Option<HowRead> {
            let turned = [S::Cylinder, S::Cone, S::Torus, S::Spindle]
                .map(face)
                .contains(&shape);
            let centred = [S::Cone, S::Sphere, S::Torus, S::Spindle]
                .map(face)
                .contains(&shape);
            let ringed = turned && shape != face(S::Cylinder);
            let circle = shape == edge(C::Circle);
            let round = circle || shape == edge(C::Ellipse);
            let lined = round || shape == edge(C::Line) || shape == EDGE;
            let flat = shape == face(S::Plane);
            let as_role = |pose, role| Some(HowRead::As(MateReading { pose, role }));
            let normal = pose::PoseRole::Normal;
            let direction = pose::PoseRole::Direction;
            match kind {
                VarKind::Plane if flat || shape == FACE => as_role(ReadPose::Plane, None),
                VarKind::Axis if turned || lined || shape == FACE => as_role(ReadPose::Axis, None),
                VarKind::Point if centred || round || [VERTEX, FACE, EDGE].contains(&shape) => {
                    as_role(ReadPose::Point, None)
                }
                VarKind::Direction if shape == FACE => Some(HowRead::Unknown),
                VarKind::Direction if flat => as_role(ReadPose::Plane, Some(normal)),
                VarKind::Direction if turned || lined => as_role(ReadPose::Axis, Some(direction)),
                VarKind::Flag if flat || shape == FACE => as_role(ReadPose::Plane, None),
                VarKind::Flag if [edge(C::Line), EDGE].contains(&shape) => {
                    as_role(ReadPose::Line, None)
                }
                VarKind::Pivot if shape == FACE => Some(HowRead::Unknown),
                VarKind::Pivot if flat => as_role(ReadPose::Plane, None),
                VarKind::Pivot if ringed || circle || shape == EDGE => {
                    as_role(ReadPose::Pivot, None)
                }
                VarKind::Frame if lined => as_role(ReadPose::Axis, None),
                VarKind::Frame | VarKind::Pivot if shape == VERTEX => {
                    as_role(ReadPose::Point, None)
                }
                VarKind::Plane
                | VarKind::Axis
                | VarKind::Point
                | VarKind::Direction
                | VarKind::Flag
                | VarKind::Pivot
                | VarKind::Frame => None,
                other => panic!("no mate is {other}"),
            }
        }

        /// What a mate of `kind` asks for, every seat empty.
        fn pick(kind: VarKind) -> &'static str {
            match kind {
                VarKind::Plane => "a flat face",
                VarKind::Axis => {
                    "a cylindrical, conical or ring-shaped face, or a straight, round or \
                     elliptical edge"
                }
                VarKind::Point => {
                    "a conical, spherical or ring-shaped face, or a round or elliptical edge, or a \
                     vertex"
                }
                VarKind::Direction => {
                    "a flat, cylindrical, conical or ring-shaped face, or a straight, round or \
                     elliptical edge"
                }
                VarKind::Flag => "a flat face, and a flat face, or a straight edge",
                VarKind::Pivot => {
                    "a flat, conical or ring-shaped face, or a round edge, and a vertex"
                }
                VarKind::Frame => "a straight, round or elliptical edge, and a vertex",
                other => panic!("no mate is {other}"),
            }
        }

        fn words(shape: Shape) -> (&'static str, &'static str) {
            use pose::Carrier::{Curve, Surface};
            match shape.carrier {
                None if shape == FACE => ("face", "faces"),
                None if shape == EDGE => ("edge", "edges"),
                None => ("vertex", "vertices"),
                Some(Surface(S::Plane)) => ("flat face", "flat faces"),
                Some(Surface(S::Cylinder)) => ("cylindrical face", "cylindrical faces"),
                Some(Surface(S::Cone)) => ("conical face", "conical faces"),
                Some(Surface(S::Sphere)) => ("spherical face", "spherical faces"),
                Some(Surface(S::Torus | S::Spindle)) => ("ring-shaped face", "ring-shaped faces"),
                Some(Surface(S::Nurbs | S::Approx)) => ("freeform face", "freeform faces"),
                Some(Curve(C::Line)) => ("straight edge", "straight edges"),
                Some(Curve(C::Circle)) => ("round edge", "round edges"),
                Some(Curve(C::Ellipse)) => ("elliptical edge", "elliptical edges"),
                Some(Curve(C::Spiric | C::Nurbs | C::Periodic)) => {
                    ("freeform edge", "freeform edges")
                }
            }
        }

        /// Every side a mate can be given: each entity alone, an edge with
        /// a vertex, and what no seat holds.
        fn every() -> Vec<Held> {
            let mut every: Vec<Held> = shapes().map(|shape| Held::Shapes(vec![shape])).collect();
            every.extend(
                shapes()
                    .filter(|shape| shape.entity == EntityKind::Edge)
                    .map(|shape| Held::Shapes(vec![shape, VERTEX])),
            );
            every.extend([Held::Nothing, Held::Built, Held::Datum]);
            every
        }

        /// `shape`, given to a side of a mate of `kind`: as the bundle
        /// wrote it where the kind reads it, else a pick. Every entity of
        /// one kind has one name, read in the member `member` of a family.
        fn hold(doc: &Doc<ProfileProgram>, kind: VarKind, shape: Shape, member: u32) -> SeatHold {
            let name = StableName {
                kind: shape.entity,
                node: RecipeNodeId::WORLD,
                path: vec![RoleSeg::SubArc(0)],
            };
            let seat = MateSeat::filled_by(kind, shape.entity);
            if let Some(HowRead::As(reading)) = reads(kind, shape) {
                let body = pncad::document::BodyRead::member(RecipeNodeId::WORLD, &[member]);
                return SeatHold::Written(
                    reading.side(Operand::select(body, vec![name.clone()])),
                    SeatReads::Entities(
                        vec![name],
                        SeatOn::Body(DrawnBody::new(RecipeNodeId::WORLD, member)),
                        reading.gives(),
                    ),
                    (kind, seat),
                );
            }
            let (node, body) = (RecipeNodeId::WORLD, member);
            let pick = match shape.entity {
                EntityKind::Face => MatePick::Face(FaceSelection { name, node, body }),
                EntityKind::Edge => MatePick::Edge(EdgeSelection { name, node, body }),
                _ => MatePick::Vertex(VertexSelection { name, node, body }),
            };
            SeatHold::Picked(HeldPick::new(doc, pick), (kind, seat))
        }

        /// The side given `held`, and the carriers of its entities.
        fn side(
            doc: &Doc<ProfileProgram>,
            kind: VarKind,
            held: &Held,
            member: u32,
        ) -> (MateSideDraft, Vec<(SeatHold, pose::Carrier)>) {
            let given = match held {
                Held::Nothing => MateSideDraft::Empty,
                Held::Datum => {
                    MateSideDraft::Datum(RecipeNodeId::WORLD, doc.spoken(RecipeNodeId::WORLD))
                }
                Held::Built => MateSideDraft::Given(vec![SeatHold::Written(
                    RoleRead::plain(Operand::Var(VarId::WORLD)),
                    SeatReads::Unsaid,
                    // No kind the editor offers.
                    (VarKind::Body, MateSeat::One),
                )]),
                Held::Shapes(shapes) => {
                    let (holds, carriers) = shapes
                        .iter()
                        .map(|&shape| {
                            let held = hold(doc, kind, shape, member);
                            (held.clone(), shape.carrier.map(|carrier| (held, carrier)))
                        })
                        .unzip::<_, _, Vec<_>, Vec<_>>();
                    return (
                        MateSideDraft::Given(holds),
                        carriers.into_iter().flatten().collect(),
                    );
                }
            };
            (given, Vec::new())
        }

        /// What a side of a mate of `kind` was given that it does not
        /// read, as the sentence names it, singular and plural; `None` for a side that waits for nothing
        /// it was given.
        fn unread(kind: VarKind, held: &Held) -> Option<Vec<(&'static str, &'static str)>> {
            match held {
                Held::Nothing => None,
                Held::Datum => [VarKind::Direction, VarKind::Flag, VarKind::Pivot]
                    .contains(&kind)
                    .then(|| vec![("datum", "datums")]),
                Held::Built => Some(Vec::new()),
                Held::Shapes(shapes) => {
                    let read = |shape: &Shape| reads(kind, *shape).is_some();
                    let beside = [VarKind::Frame, VarKind::Pivot].contains(&kind);
                    if shapes.iter().all(read) || (!beside && shapes.iter().any(read)) {
                        return None;
                    }
                    let unread = shapes.iter().filter(|&shape| !read(shape));
                    Some(unread.map(|&shape| words(shape)).collect())
                }
            }
        }

        /// The sentence a mate of `kind` given `on` and `to` owes.
        fn owed(kind: VarKind, on: &Held, to: &Held) -> Option<String> {
            let mate = match kind {
                VarKind::Axis => "an axis mate".to_owned(),
                other => format!("a {other} mate"),
            };
            let the = |held: &[(&str, &str)]| {
                let things: Vec<String> = held.iter().map(|(w, _)| format!("the {w}")).collect();
                things.join(" and ")
            };
            let one = |name: &str, held: &[(&str, &str)]| match held {
                [] => format!("what `{name}` held as written does not carry over to {mate}"),
                held => format!("{mate} cannot read {} `{name}` held", the(held)),
            };
            Some(match (unread(kind, on), unread(kind, to)) {
                (None, None) => return None,
                (Some(on), None) => one("on", &on),
                (None, Some(to)) => one("to", &to),
                (Some(on), Some(to)) => match (&on[..], &to[..]) {
                    ([], []) => {
                        format!("what `on` and `to` held as written does not carry over to {mate}")
                    }
                    ([], to) => format!("{}; {}", one("to", to), one("on", &[])),
                    (on, []) => format!("{}; {}", one("on", on), one("to", &[])),
                    (on, to) if on == to => {
                        let things: Vec<String> =
                            on.iter().map(|(_, w)| format!("the two {w}")).collect();
                        format!("{mate} cannot read {} it held", things.join(" and "))
                    }
                    (on, to) => format!("{} or {} `to` held", one("on", on), the(to)),
                },
            })
        }

        /// **What a refusal says to pick is what the kind reads**, in the
        /// words of the carriers its seats admit.
        #[test]
        fn a_refusal_asks_for_what_the_kind_reads() {
            for (kind, _) in MATE_KINDS {
                let asks: Vec<String> = MateSeat::of(kind)
                    .iter()
                    .map(|&seat| pickable(kind, seat))
                    .collect();
                assert_eq!(asks.join(", and "), pick(kind), "{kind}");
            }
        }

        /// **Chosen under any kind, a mate reads what it was given as if
        /// it were given under that one**, and back again it is the row
        /// it was.
        #[test]
        fn every_kind_reads_what_it_was_given_and_says_the_rest() {
            let (doc, _, copies) =
                crate::test_support::two_blocks_apart(pncad::tolerance::witness());
            let opened = PlacementEditor::edit(&doc, copies[1]).expect("a placement");
            let (mut said, mut silent, mut drawn) = (0, 0, 0);
            for (from, _) in MATE_KINDS {
                let sides = |member| {
                    every()
                        .into_iter()
                        .map(|held| {
                            let given = side(&doc, from, &held, member);
                            (held, given)
                        })
                        .collect::<Vec<_>>()
                };
                let (ons, tos) = (sides(0), sides(1));
                let mut tool = opened.clone();
                tool.add_mate(from);
                for (on, (on_given, on_carriers)) in &ons {
                    for (to, (to_given, to_carriers)) in &tos {
                        let row = &mut tool.draft.as_mut().expect("a draft").rows[0];
                        row.on = on_given.clone();
                        row.to = to_given.clone();
                        row.carriers = Carriers {
                            on: [&on_carriers[..], &to_carriers[..]].concat(),
                            facing: Vec::new(),
                        };
                        let given = row.clone();
                        for (kind, _) in MATE_KINDS {
                            tool.make(Some(&doc), Change::ChooseKind(0, kind));
                            let cell = format!("{from} to {kind}, {on:?} and {to:?}");
                            let owed = owed(kind, on, to);
                            assert_eq!(tool.let_go(0), owed, "{cell}");
                            // What is drawn of each is what this kind takes,
                            // whichever kind it was written for.
                            for pair in tool.pairs(0) {
                                let Referent::Entity(name, _) = &pair.what else {
                                    continue;
                                };
                                let takes: &[Option<Gives>] = match (kind, name.kind) {
                                    // The line is drawn beside its face.
                                    (VarKind::Flag, EntityKind::Edge) => &[None],
                                    (VarKind::Plane | VarKind::Flag, _) => &[Some(Gives::Plane)],
                                    (VarKind::Direction, _) => &[Some(Gives::Direction)],
                                    // A flat face, a round one, and one not
                                    // known to be either.
                                    (VarKind::Pivot, EntityKind::Face) => &[
                                        Some(Gives::Plane),
                                        Some(Gives::Pivot),
                                        Some(Gives::Direction),
                                    ],
                                    (VarKind::Pivot, EntityKind::Edge) => &[Some(Gives::Pivot)],
                                    (VarKind::Axis, _) | (VarKind::Frame, EntityKind::Edge) => {
                                        &[Some(Gives::Axis)]
                                    }
                                    _ => &[Some(Gives::Point)],
                                };
                                assert!(takes.contains(&pair.gives), "{cell}: {:?}", pair.gives);
                                drawn += 1;
                            }
                            // Its seats are empty where what it was
                            // given is not read, and hold it where it is.
                            let line = tool.seats(0, Speaker::of(&doc));
                            for (held, side) in [(on, MateSide::On), (to, MateSide::To)] {
                                let waiting = line
                                    .iter()
                                    .filter(|seat| {
                                        seat.side == side
                                            && matches!(seat.holds, SeatHolds::Nothing(_))
                                    })
                                    .count();
                                // A rim, a cone or a ring is a pivot whole.
                                let whole = |shape: &Shape| {
                                    let how = reads(VarKind::Pivot, *shape);
                                    matches!(
                                        how,
                                        Some(HowRead::As(MateReading {
                                            pose: ReadPose::Pivot,
                                            ..
                                        }))
                                    )
                                };
                                let alone = kind == VarKind::Pivot
                                    && matches!(held, Held::Shapes(of) if of.iter().any(whole));
                                let empty = MateSeat::of(kind)
                                    .iter()
                                    .filter(|_| !alone)
                                    .filter(|&&seat| match held {
                                        Held::Nothing | Held::Built => true,
                                        Held::Datum => unread(kind, held).is_some(),
                                        Held::Shapes(shapes) => !shapes.iter().any(|&shape| {
                                            MateSeat::filled_by(kind, shape.entity) == seat
                                                && reads(kind, shape).is_some()
                                        }),
                                    })
                                    .count();
                                // A pivot asks for a corner once it has a
                                // flat face, or the corner.
                                let empty = if kind == VarKind::Pivot {
                                    empty.min(1)
                                } else {
                                    empty
                                };
                                assert_eq!(waiting, empty, "{cell}: {side:?} in {line:?}");
                            }
                            if owed.is_some() {
                                said += 1
                            } else {
                                silent += 1
                            }
                        }
                        tool.make(Some(&doc), Change::ChooseKind(0, from));
                        assert!(tool.rows()[0] == given, "{from}, {on:?} and {to:?}: back");
                    }
                }
            }
            assert!(said > 1000 && silent > 1000, "{said} said, {silent} silent");
            assert!(drawn > 1000, "{drawn} drawn");
        }

        /// The editor's reading and word for each entity are the tables',
        /// and each word it uses holds of every entity it covers: a kind
        /// reads all one word names, or none.
        #[test]
        fn the_editors_reading_and_words_of_each_entity() {
            for a in shapes() {
                let (one, _) = words(a);
                assert_eq!(a.said(), one, "{a:?}");
                for (kind, _) in MATE_KINDS {
                    let read =
                        |shape: Shape| shape.reading(kind, MateSeat::filled_by(kind, shape.entity));
                    assert_eq!(read(a), reads(kind, a), "{kind}: {a:?}");
                    for b in shapes().filter(|b| b.said() == a.said()) {
                        assert_eq!(read(a), read(b), "{kind}: {a:?} and {b:?}");
                    }
                }
            }
        }
    }
}
