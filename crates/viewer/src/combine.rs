//! **The seated creation tools**: the modal layer-3 tools that turn
//! node picks into exactly one committed edit — the combining ones
//! (boolean, part), the ones that cut, copy or repeat one body (split,
//! mirror, pattern) and the loft, which skins picked profiles into a
//! body — and the lowering their ops go through (GAUTH-4, Phase B).
//!
//! # Shape
//!
//! One shape per tool here, on the shared seat machinery
//! [`crate::seats`] carries: single-select stays ruled (GQ7), so
//! each tool holds its picks in tool state and consumes the ordinary
//! selection stream — a graph click is a node pick directly, a viewport
//! face or edge pick reaches the node whose DRAWN body the ray met
//! (`Selection::seat_node`). Everything before the commit is tool
//! state; the document transition is one [`SessionOp`], committed
//! through the session's ordinary commit door as one action
//! ([`crate::tools`] says which actions take more than one edit).
//!
//! The seat vocabulary, the pick rule and the survival step are all
//! [`crate::seats`]'s, and are not restated here.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::AuthoredNode;
use pncad::document::say;
use pncad::document::{
    Dimension, Doc, DocEdit, Evaluation, Formula, FreeVar, HeldNodes, Node, NodeStanding, Operand,
    ProfileProgram, RecipeNodeId, Said, Say, Sentence, Speaker, SpokenNode, held_by,
};
use pncad::geom_core::{Tol, Vec3};
use pncad::select::SplitHalf;
use pncad::topo::{BooleanOp, OpenFaces, Opening};

use crate::nodes::HeldPick;
use crate::seats::{
    AssertedKind, FaceRole, PlaneRole, Port, Seat, SeatError, SeatEvent, Seated, Seats, pick_said,
    picks_line,
};
use crate::session::{
    AssertedClaim, AssertedSeat, BooleanSpec, FaceSelection, PartSelectSpec, PatternDirection,
    PatternRuleSpec, Relation, Repicked, Selection, SessionOp, ToolPlane,
};
use crate::shelltool::ShellTool;
use crate::vocab::vocabulary;
use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
use pncad::document::{SpokenVar, VarDecl, VarDef, VarId, VarKind, VarName};
use pncad::prelude::StableName;

/// **The boolean tool**: one operation choice and the body picks it
/// takes — any number for union and intersect, the body kept and any
/// number of tools for subtract — committing one
/// [`SessionOp::AddBoolean`].
///
/// **The operation is the tool's own state, not a form draft**, because
/// it decides what a pick DOES: a union or an intersect appends every
/// pick to its member list (a node picked twice is listed twice, which
/// glues), while a subtraction fills its role-typed seats — the body
/// KEPT, then each body REMOVED, every further pick appending a tool
/// (DM4: the cut is the fold over its tools). The operand order is DATA
/// for subtract's kept body only, so only subtract names its picks by
/// role.
///
/// **A family picked whole at a member or a tool seat (a `Bodies`) is
/// every member**, and the panel says so ([`crate::seats::pick_said`]).
/// A graph pick names the family whole at every seat; a click on one
/// drawn member reads it whole at each of those seats, and that member
/// at the body kept ([`Seat::takes_every`]). The panel's member row
/// chooses one member (`xs[i]`), or every member again.
///
/// **Changing the operation re-seats what is held**, in pick order: a
/// member list becomes the subtraction's body kept and its tools, and
/// the subtraction's picks become a member list. A clicked read is
/// decided again for its new seat, and the member row's choice is kept
/// ([`crate::seats::Port::reseated`]). Nothing is re-read
/// from the document, so a pick keeps the label it was spoken with
/// until the next respeak.
///
/// **A member or a tool drop closes up its list** (a member's place in
/// a union is its fold order, and the members after it keep theirs
/// relative to each other), where a drop of the body kept empties its
/// seat without promoting a tool ([`crate::seats`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BooleanTool {
    op: BooleanOp,
    held: BooleanPicks,
}

/// One pick of the boolean tool: its node as the document last spoke
/// it, and the port it reads.
type Pick = (SpokenNode, Port);

/// What the boolean tool holds, by the shape its operation takes. The
/// tool keeps the two in step: [`BooleanPicks::Cut`] exactly when its
/// operation is [`BooleanOp::Subtract`].
#[derive(Debug, Clone, PartialEq, Eq)]
enum BooleanPicks {
    /// A union's or an intersect's members, in pick order.
    Members(Vec<Pick>),
    /// A subtraction's body kept, and its tools in pick order. Pick `0`
    /// is the body kept and pick `k + 1` tool `k`.
    Cut {
        /// The body kept.
        from: Option<Pick>,
        /// The bodies removed.
        tools: Vec<Pick>,
    },
}

impl BooleanPicks {
    /// Every pick, by its place: a member, or for a subtraction the body
    /// kept (open or held) and then each tool.
    fn at(&self, i: usize) -> Option<&Pick> {
        match self {
            Self::Members(members) => members.get(i),
            Self::Cut { from, tools } => match i {
                0 => from.as_ref(),
                k => tools.get(k - 1),
            },
        }
    }

    /// [`Self::at`], writable.
    fn at_mut(&mut self, i: usize) -> Option<&mut Pick> {
        match self {
            Self::Members(members) => members.get_mut(i),
            Self::Cut { from, tools } => match i {
                0 => from.as_mut(),
                k => tools.get_mut(k - 1),
            },
        }
    }

    /// Every held pick with its place, in operand order.
    fn each(&self) -> Vec<(usize, &Pick)> {
        match self {
            Self::Members(members) => members.iter().enumerate().collect(),
            Self::Cut { from, tools } => from
                .iter()
                .map(|pick| (0, pick))
                .chain(tools.iter().enumerate().map(|(k, pick)| (k + 1, pick)))
                .collect(),
        }
    }

    /// Every pick's node, mutable, for a respeak.
    fn each_mut(&mut self) -> Vec<&mut Pick> {
        match self {
            Self::Members(members) => members.iter_mut().collect(),
            Self::Cut { from, tools } => from.iter_mut().chain(tools.iter_mut()).collect(),
        }
    }
}

impl Default for BooleanTool {
    fn default() -> Self {
        Self::new()
    }
}

impl BooleanTool {
    /// A union tool holding nothing.
    pub const fn new() -> Self {
        Self {
            op: BooleanOp::Union,
            held: BooleanPicks::Members(Vec::new()),
        }
    }

    /// The operation the tool commits.
    pub fn operation(&self) -> BooleanOp {
        self.op
    }

    /// **Choose the operation**, re-seating what is held (type docs).
    pub fn set_operation(&mut self, op: BooleanOp) {
        let held = core::mem::replace(&mut self.held, BooleanPicks::Members(Vec::new()));
        self.held = match (held, op) {
            (BooleanPicks::Members(members), BooleanOp::Subtract) => {
                let mut members = members.into_iter();
                BooleanPicks::Cut {
                    from: members.next(),
                    tools: members.collect(),
                }
            }
            (BooleanPicks::Cut { from, tools }, BooleanOp::Union | BooleanOp::Intersect) => {
                BooleanPicks::Members(from.into_iter().chain(tools).collect())
            }
            (held, _) => held,
        };
        self.op = op;
        let seats: Vec<(usize, Seat)> = self
            .held
            .each()
            .into_iter()
            .map(|(i, _)| (i, self.seat(i)))
            .collect();
        for (i, seat) in seats {
            if let Some((_, port)) = self.held.at_mut(i) {
                *port = core::mem::replace(port, Port::ALONE).reseated(seat);
            }
        }
    }

    /// **The seat pick `i` sits in**: a member, or for a subtraction the
    /// body kept (`0`) or a tool.
    fn seat(&self, i: usize) -> Seat {
        match (&self.held, i) {
            (BooleanPicks::Members(_), _) => Seat::Member,
            (BooleanPicks::Cut { .. }, 0) => Seat::SubtractFrom,
            (BooleanPicks::Cut { .. }, _) => Seat::SubtractTool,
        }
    }

    /// **Pick `i` as the panel line calls it**: a member by its place in
    /// the list, the body kept by its role, and a tool by its role, and
    /// by its place among several.
    pub fn pick_called(&self, i: usize) -> String {
        match &self.held {
            BooleanPicks::Members(_) => format!("{} {}", Seat::Member.name(), i + 1),
            BooleanPicks::Cut { .. } if i == 0 => Seat::SubtractFrom.name().to_owned(),
            BooleanPicks::Cut { tools, .. } if tools.len() <= 1 => {
                Seat::SubtractTool.name().to_owned()
            }
            BooleanPicks::Cut { .. } => format!("{} {i}", Seat::SubtractTool.name()),
        }
    }

    /// The held picks' nodes, in the node's operand order: the members,
    /// or the subtraction's body kept and then its tools.
    pub fn picks(&self) -> Vec<RecipeNodeId> {
        self.held
            .each()
            .into_iter()
            .map(|(_, (node, _))| node.id())
            .collect()
    }

    /// Whether anything is held.
    pub fn is_empty(&self) -> bool {
        self.held.each().is_empty()
    }

    /// **The panel's held-picks line**: a member list as `member 1`,
    /// `member 2`, … in pick order, a subtraction's picks by role, its
    /// two seats said open while empty — the same composition
    /// ([`crate::seats::picks_line`]), each pick said by `by` as a seat
    /// says one ([`crate::seats::pick_said`]).
    pub fn line(&self, by: Speaker<'_>) -> Sentence {
        picks_line(self.seated(by))
    }

    /// [`Self::line`] while the next click may still settle which pick is
    /// which ([`crate::tools::Tools::click_turns`]): what is held, and no
    /// role.
    pub fn line_without_roles(&self, by: Speaker<'_>) -> Sentence {
        let held = self.seated(by).into_iter().filter_map(|(_, held)| held);
        let mut line = Sentence::from("picked: ");
        line.append(Sentence::joined(held, " and "));
        line
    }

    /// The line's items: each pick by its role, an open seat's `None`.
    pub(crate) fn seated(&self, by: Speaker<'_>) -> Vec<Seated> {
        let said = |i: usize| {
            self.held
                .at(i)
                .map(|(node, port)| pick_said(by, node, port, self.seat(i)))
        };
        match &self.held {
            BooleanPicks::Members(members) => (0..members.len())
                .map(|i| (self.pick_called(i), said(i)))
                .collect(),
            BooleanPicks::Cut { tools, .. } => (0..=tools.len().max(1))
                .map(|i| (self.pick_called(i), said(i)))
                .collect(),
        }
    }

    /// **What a subtraction does with its picks, as a sentence**: the
    /// line names each body by its role, and a glance at it reads as a
    /// confirmation, whichever way round the two are. `None` for a member
    /// list, and until a body is held on each side.
    pub fn cut_said(&self, by: Speaker<'_>) -> Option<Sentence> {
        if !matches!(self.held, BooleanPicks::Cut { .. }) {
            return None;
        }
        let mut seated = self.seated(by).into_iter().map(|(_, held)| held);
        let kept = seated.next()??;
        let removed: Vec<Sentence> = seated.flatten().collect();
        if removed.is_empty() {
            return None;
        }
        let mut said = Sentence::from("this cuts ");
        said.append(Sentence::joined(removed, " and "));
        said.append(" out of ".into());
        said.append(kept);
        said.append(", which stays".into());
        Some(said)
    }

    /// Feed one node pick; `doc` routes it, and does not judge it. A
    /// pick on a copy seats the copy.
    pub fn pick(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) {
        self.pick_at(doc, node, None);
    }

    /// [`Self::pick`] of the output `body` a viewport pick hit: a
    /// split's half is read by its port, and a family's member, where
    /// the seat reads a click as the member, by its index values. A split
    /// picked in the graph waits for its half ([`Self::choose_half`]); a
    /// family picked there, or clicked at a member or a tool, is
    /// read whole until one member is chosen ([`Self::choose_member`]). A
    /// subtraction's pick fills the body kept while it is open, and
    /// appends a tool after.
    pub fn pick_at(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: Option<u32>) {
        // A pick is read as the drawn body it lands on
        // ([`crate::world::seat_read`]).
        let read = crate::world::seat_read(doc, node, body);
        let pick = |seat| {
            (
                doc.spoken(read.0),
                Port::at_seat(doc, node, read, body, seat),
            )
        };
        let member = self.seat(0);
        match &mut self.held {
            BooleanPicks::Members(members) => members.push(pick(member)),
            BooleanPicks::Cut { from, tools } => match from {
                None => *from = Some(pick(Seat::SubtractFrom)),
                Some(_) => tools.push(pick(Seat::SubtractTool)),
            },
        }
    }

    /// **The half pick `i` reads**, when it holds a split picked alone:
    /// member `i` of a union or an intersect, pick `i` of a subtraction.
    pub fn choose_half(&mut self, i: usize, half: SplitHalf) {
        if let Some((_, port)) = self.held.at_mut(i) {
            *port = core::mem::replace(port, Port::ALONE).chosen(half);
        }
    }

    /// **The member pick `i` reads**, by its index values
    /// ([`crate::world::members_of`]), where it reads a family, whole or
    /// one member: member `i` of a union or an
    /// intersect, pick `i` of a subtraction. A no-op on any other pick.
    pub fn choose_member(&mut self, i: usize, at: Vec<i64>) {
        self.choose_members(i, Some(at));
    }

    /// **Pick `i` reads every member again**, where it reads a family
    /// chosen down to one member: the member row's way back to the
    /// family whole. A no-op on any other pick.
    pub fn choose_every_member(&mut self, i: usize) {
        self.choose_members(i, None);
    }

    /// [`Self::choose_member`] (`Some`) or [`Self::choose_every_member`]:
    /// what the member row answers.
    pub fn choose_members(&mut self, i: usize, at: Option<Vec<i64>>) {
        if let Some((_, port)) = self.held.at_mut(i) {
            *port = core::mem::replace(port, Port::ALONE).chosen_member(at);
        }
    }

    /// **Whether pick `i` reads one member a seat taking every member
    /// could widen back to the family whole**: the member row offers
    /// "every member" on it.
    pub fn widens(&self, i: usize) -> bool {
        self.held
            .at(i)
            .is_some_and(|(_, port)| port.reads_one_member() && self.seat(i).takes_every())
    }

    /// The picks reading a family, whole or one member, in pick
    /// order: each pick's index and the family — the picks whose
    /// member a panel may choose.
    pub fn family_picks(&self) -> Vec<(usize, RecipeNodeId)> {
        self.held
            .each()
            .into_iter()
            .filter(|(_, (_, port))| port.reads_family())
            .map(|(i, (node, _))| (i, node.id()))
            .collect()
    }

    /// The indices of the picks still waiting for a half, in pick
    /// order.
    pub fn awaiting_half(&self) -> Vec<usize> {
        self.held
            .each()
            .into_iter()
            .filter(|(_, (_, port))| port.awaits_half())
            .map(|(i, _)| i)
            .collect()
    }

    /// `edit` made to the picks as one list, in pick order, the operation
    /// kept and what is left seated again ([`Self::set_operation`]).
    fn relist(&mut self, edit: impl FnOnce(&mut Vec<Pick>)) {
        let op = self.op;
        self.set_operation(BooleanOp::Union);
        if let BooleanPicks::Members(members) = &mut self.held {
            edit(members);
        }
        self.set_operation(op);
    }

    /// Drop the first pick that is `node`, the picks after it closing up.
    /// Answers whether one was.
    pub(crate) fn drop_pick(&mut self, node: RecipeNodeId) -> bool {
        let at = self.picks().iter().position(|&held| held == node);
        if let Some(at) = at {
            self.relist(|members| {
                members.remove(at);
            });
        }
        at.is_some()
    }

    /// **The body the tool's one pick stands on** ([`crate::world::stands_on`]),
    /// which the panel offers as the other pick; `None` while it holds no
    /// pick or several.
    pub fn stands_on(
        &self,
        doc: &Doc<ProfileProgram>,
        standing: &crate::world::RunStanding,
    ) -> Option<crate::nodes::DrawnBody> {
        match self.picks()[..] {
            [only] => crate::world::stands_on(doc, standing, only),
            _ => None,
        }
    }

    /// **The body the one pick stands on, picked ahead of it**: the first
    /// member, or a subtraction's body kept, the pick that stands on it
    /// being what is added to it or cut from it.
    pub fn pick_under(&mut self, doc: &Doc<ProfileProgram>, under: crate::nodes::DrawnBody) {
        let (node, body) = (under.node(), Some(under.body()));
        let read = crate::world::seat_read(doc, node, body);
        let port = Port::at_seat(doc, node, read, body, Seat::Member);
        self.relist(|members| members.insert(0, (doc.spoken(read.0), port)));
    }

    /// Drop every pick, keeping the operation.
    pub fn clear(&mut self) {
        match &mut self.held {
            BooleanPicks::Members(members) => members.clear(),
            BooleanPicks::Cut { from, tools } => {
                *from = None;
                tools.clear();
            }
        }
    }

    /// The survival step ([`crate::seats`]): a member or a tool whose
    /// node left the document leaves its list, and the body kept empties
    /// its seat.
    pub fn reconcile(&mut self, doc: &Doc<ProfileProgram>) -> Vec<SeatEvent> {
        let member = self.seat(0);
        let lost = |list: &mut Vec<Pick>, seat: Seat| {
            let (kept, gone): (Vec<_>, Vec<_>) = core::mem::take(list)
                .into_iter()
                .partition(|(node, _)| doc.node(node.id()).is_some());
            *list = kept;
            gone.into_iter()
                .map(|(node, _)| SeatEvent::PickLost { seat, node })
                .collect::<Vec<_>>()
        };
        match &mut self.held {
            BooleanPicks::Members(members) => lost(members, member),
            BooleanPicks::Cut { from, tools } => {
                let mut events = Vec::new();
                if from
                    .as_ref()
                    .is_some_and(|(node, _)| doc.node(node.id()).is_none())
                    && let Some((node, _)) = from.take()
                {
                    events.push(SeatEvent::PickLost {
                        seat: Seat::SubtractFrom,
                        node,
                    });
                }
                events.extend(lost(tools, Seat::SubtractTool));
                events
            }
        }
    }

    /// The held picks spoken again from `doc` ([`Seats::respeak`]).
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        for (node, _) in self.held.each_mut() {
            *node = node.respoken(doc);
        }
    }

    /// **What the tool would commit**: the operation over the held
    /// picks, in their order.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] naming [`Seat::Member`] while a union or an
    /// intersect holds no member, and naming the body kept, then the
    /// body removed, while a subtraction lacks one;
    /// [`SeatError::HalfUnchosen`] while a pick holds a split whose half
    /// is not chosen. Node kinds refuse at the session door.
    pub fn spec(&self) -> Result<BooleanSpec, SeatError> {
        let read = |i: usize| -> Result<_, SeatError> {
            let seat = self.seat(i);
            let (node, port) = self.held.at(i).ok_or(SeatError::Empty { seat })?;
            if port.awaits_half() {
                return Err(SeatError::HalfUnchosen { seat });
            }
            Ok(port.body_read(node.id()))
        };
        match &self.held {
            BooleanPicks::Members(members) if members.is_empty() => {
                Err(SeatError::Empty { seat: self.seat(0) })
            }
            BooleanPicks::Members(members) => {
                let members = (0..members.len()).map(read).collect::<Result<_, _>>()?;
                Ok(if self.op == BooleanOp::Intersect {
                    BooleanSpec::Intersect(members)
                } else {
                    BooleanSpec::Union(members)
                })
            }
            BooleanPicks::Cut { tools, .. } => {
                let from = read(0)?;
                let tool = (1..=tools.len().max(1))
                    .map(read)
                    .collect::<Result<_, _>>()?;
                Ok(BooleanSpec::Subtract { from, tool })
            }
        }
    }

    /// **The one committed edit** of operands that share a space: the
    /// session op that inserts the boolean node through the ordinary
    /// commit door, relating nothing. The panel's commit asks
    /// [`crate::session::DocSession::combine_offer`], which carries the
    /// placements its control names.
    ///
    /// # Errors
    ///
    /// [`BooleanTool::spec`]'s.
    pub fn op(&self) -> Result<SessionOp, SeatError> {
        Ok(SessionOp::AddBoolean {
            spec: self.spec()?,
            relates: Vec::new(),
        })
    }
}

/// **A body seat and the plane read beside it** — what the split and
/// the mirror tools hold, one value for both.
///
/// The plane is a FACE pick, held as the placement editor holds its picks and
/// marked as they are (`crate::marks::Held`): a face is a name, so it
/// survives by resolving against the landed evaluation
/// ([`PlaneSeat::reconcile`]) and is re-seated by a rename, where the
/// body seat survives as every seat does ([`Seats::reconcile`]). A plane
/// variable the document defines survives while the document holds it.
///
/// **The first face pick fills both**: the body it is on and its own
/// plane. A face pick fills only what is empty while no body is held,
/// so a face picked after a variable seats the body and keeps the
/// variable; once a body is held, a face pick re-picks the plane
/// alone. A graph pick re-picks the body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaneSeats {
    seats: Seats,
    /// The body seat's role, which names it in the line.
    seat: Seat,
    /// The plane read beside the body.
    plane: PlaneSeat,
}

/// **A held plane**.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeldPlane {
    /// A face, read as its plane.
    Face(HeldPick),
    /// A plane variable the document defines, read as it is, or a
    /// frame's, read through its `xy`.
    Defined {
        /// The variable, by the name the document last gave it.
        var: SpokenVar,
        /// The role it is read through: `xy` for a frame.
        through: Option<PoseRole>,
    },
}

/// **A held face's survival**, the one rule every tool that holds a face
/// asks of the landed pair: `None` while the face still resolves, else
/// the resolution machinery's verdict, which the drop says
/// ([`PlaneEvent::PlaneLost`], [`AssertionEvent::FaceLost`],
/// [`RepickEvent::FaceLost`]).
fn lost_face(
    doc: &Doc<ProfileProgram>,
    eval: &Evaluation<f64>,
    held: &HeldPick,
) -> Option<Box<pncad::select::Resolution>> {
    let face = held.face();
    let verdict = crate::nodes::pick_resolution(doc, eval, face.node, face.body, &face.name);
    (!crate::session::select::resolves(&verdict)).then(|| Box::new(verdict))
}

/// **One plane, held as a pick**: a face read as its plane, or a plane
/// variable the document defines — what [`PlaneSeats`] holds beside its
/// body seat, what the draft tool holds as its neutral plane, and what the
/// re-pick tool holds at a live node's plane ([`RepickTool`]). A face is a name, so it survives by
/// resolving against the landed evaluation ([`Self::reconcile`]); a
/// variable survives while the document holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaneSeat {
    /// The plane's role, which names it in the line and in a drop.
    role: PlaneRole,
    /// The plane, said as it was picked ([`HeldPick::new`]), its nodes
    /// as the document last spoke them ([`Self::respeak`]), so a drop
    /// says what the line said.
    plane: Option<HeldPlane>,
}

impl PlaneSeat {
    /// No plane, the plane named `role`.
    pub(crate) const fn new(role: PlaneRole) -> Self {
        Self { role, plane: None }
    }

    /// The held plane's face, where the plane is a face.
    pub(crate) fn face(&self) -> Option<&FaceSelection> {
        match &self.plane {
            Some(HeldPlane::Face(held)) => Some(held.face()),
            Some(HeldPlane::Defined { .. }) | None => None,
        }
    }

    /// Hold `face` as the plane.
    fn hold_face(&mut self, doc: &Doc<ProfileProgram>, face: FaceSelection) {
        self.plane = Some(HeldPlane::Face(HeldPick::new(doc, face)));
    }

    /// **Feed one variable pick**: the plane, where `var` is one — a
    /// `Plane` variable read as it is, a `Frame` read through its
    /// `xy`. A variable of any other kind is no plane: the pick is not
    /// taken, and the declining is said ([`PlaneEvent::NotAPlane`]).
    fn pick_defined(&mut self, doc: &Doc<ProfileProgram>, var: VarId) -> Option<PlaneEvent> {
        let through = match doc.var(var).map(pncad::document::Var::kind) {
            Some(VarKind::Plane) => None,
            Some(VarKind::Frame) => Some(PoseRole::Xy),
            _ => {
                return Some(PlaneEvent::NotAPlane {
                    role: self.role,
                    var: doc.spoken_var(var),
                });
            }
        };
        self.plane = Some(HeldPlane::Defined {
            var: doc.spoken_var(var),
            through,
        });
        None
    }

    /// **Feed one selection that can only be a plane**: a face, a
    /// variable, or a datum picked whole, read as its frame through its
    /// xy plane; `None` with nothing taken for any other pick.
    pub(crate) fn feed(
        &mut self,
        doc: &Doc<ProfileProgram>,
        selection: &Selection,
    ) -> Option<PlaneEvent> {
        match selection {
            Selection::Face(face) => {
                self.hold_face(doc, face.clone());
                None
            }
            Selection::Variable(var) => self.pick_defined(doc, *var),
            Selection::Node(node) => crate::tools::datum_frame(doc, *node)
                .and_then(|frame| self.pick_defined(doc, frame)),
            Selection::None | Selection::Body(_) | Selection::Edge(_) | Selection::Vertex(_) => {
                None
            }
        }
    }

    /// **Feed one selection, a plane held already let go of by a second
    /// pick of it**: [`Self::feed`], for a tool whose picks are.
    pub(crate) fn toggle(
        &mut self,
        doc: &Doc<ProfileProgram>,
        selection: &Selection,
    ) -> Option<PlaneEvent> {
        let mut picked = Self::new(self.role);
        let event = picked.feed(doc, selection);
        if picked.plane.is_none() {
            return event;
        }
        if picked.tool_plane() == self.tool_plane() {
            self.clear();
        } else {
            *self = picked;
        }
        event
    }

    /// **The plane the commit reads**: a held face as itself, a held
    /// variable as its read (a frame's through its role).
    ///
    /// # Errors
    ///
    /// [`SeatError::NoPlane`], naming the plane's role, until one is
    /// held.
    pub(crate) fn tool_plane(&self) -> Result<ToolPlane, SeatError> {
        match &self.plane {
            Some(HeldPlane::Face(held)) => Ok(ToolPlane::Face(held.face().clone())),
            Some(HeldPlane::Defined { var, through }) => {
                let read = Operand::Var(var.id());
                Ok(ToolPlane::Read(match through {
                    Some(role) => RoleRead::through(read, *role),
                    None => RoleRead::plain(read),
                }))
            }
            None => Err(SeatError::NoPlane { role: self.role }),
        }
    }

    /// The plane, unless it is a face that `eval` reads as curved. The panel
    /// waits for a face that `eval` has no body for
    /// (`ViewerBehavior::read_flat`).
    ///
    /// # Errors
    ///
    /// [`SeatError::CurvedPlane`] for one.
    pub(crate) fn require_flat(&self, eval: Option<&Evaluation<f64>>) -> Result<(), SeatError> {
        match (self.face(), eval) {
            (Some(face), Some(eval)) if crate::onface::is_flat(face, eval) == Some(false) => {
                Err(SeatError::CurvedPlane { role: self.role })
            }
            _ => Ok(()),
        }
    }

    /// **The plane's survival step**: a held face re-read against the
    /// landed pair, as the placement editor re-reads its picks, and a held
    /// variable looked up in the landed document; each dropped when it
    /// no longer resolves.
    pub(crate) fn reconcile(
        &mut self,
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
    ) -> Option<PlaneEvent> {
        let role = self.role;
        // Each arm hands the plane back where it still resolves, or
        // turns it into its drop: the plane goes nowhere else. A lost
        // face is said by the words kept at the pick, not read again,
        // since a deleted copy would answer its own node, which the
        // line never said.
        match self.plane.take()? {
            HeldPlane::Face(plane) => {
                let Some(resolution) = lost_face(doc, eval, &plane) else {
                    self.plane = Some(HeldPlane::Face(plane));
                    return None;
                };
                Some(PlaneEvent::PlaneLost {
                    role,
                    plane,
                    resolution,
                })
            }
            HeldPlane::Defined { var, through } => {
                if doc.var(var.id()).is_some() {
                    self.plane = Some(HeldPlane::Defined { var, through });
                    return None;
                }
                Some(PlaneEvent::DefinedLost { role, var })
            }
        }
    }

    /// Let go of the plane.
    pub(crate) fn clear(&mut self) {
        self.plane = None;
    }

    /// The held plane spoken again from `doc` ([`Seats::respeak`]).
    pub(crate) fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        match &mut self.plane {
            Some(HeldPlane::Face(plane)) => *plane = plane.respoken(doc),
            Some(HeldPlane::Defined { var, .. }) => *var = var.respoken(doc),
            None => {}
        }
    }

    /// **The face held** ([`crate::session::Holds`]).
    pub(crate) fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        match &mut self.plane {
            Some(HeldPlane::Face(held)) => vec![crate::session::select::Held::One(held)],
            Some(HeldPlane::Defined { .. }) | None => Vec::new(),
        }
    }

    /// The plane as the panel line says it, by `by`: on the copy it was
    /// clicked on, or as the variable it is; `None` while none is held.
    pub(crate) fn said(&self, by: Speaker<'_>) -> Option<Sentence> {
        self.plane.as_ref().map(|plane| match plane {
            HeldPlane::Face(held) => Said(held, by).sentence(),
            HeldPlane::Defined { var, .. } => pncad::document::sentence!(by.var(var)),
        })
    }
}

impl PlaneSeats {
    /// A body seat `seat` and no plane, the plane named `role`.
    const fn new(seat: Seat, role: PlaneRole) -> Self {
        Self {
            seats: Seats::one(seat),
            seat,
            plane: PlaneSeat::new(role),
        }
    }

    /// **Feed one face pick** ([`PlaneSeats`]' first-pick rule): the
    /// body it is on while none is held, and the plane unless that same
    /// pick seated the body beside a plane already held.
    fn pick_plane(&mut self, doc: &Doc<ProfileProgram>, face: FaceSelection) {
        let seated = self.seats.is_empty();
        if seated {
            self.seats.pick_at(doc, face.node, Some(face.body));
        }
        if !(seated && self.plane.plane.is_some()) {
            self.plane.hold_face(doc, face);
        }
    }

    /// **Feed one selection**: a face is the plane ([`Self::pick_plane`]),
    /// a variable the plane where it is one ([`PlaneSeat::pick_defined`]), a
    /// datum picked whole its frame through its xy plane, and any other
    /// pick of a node ([`Selection::seat_node`]) the body.
    fn feed(&mut self, doc: &Doc<ProfileProgram>, selection: &Selection) -> Option<PlaneEvent> {
        match selection {
            Selection::Face(face) => self.pick_plane(doc, face.clone()),
            Selection::Variable(_) => return self.plane.feed(doc, selection),
            // A datum picked whole is its frame, read through its xy plane.
            Selection::Node(node) if crate::tools::datum_frame(doc, *node).is_some() => {
                return self.plane.feed(doc, selection);
            }
            _ => {
                if let Some(node) = selection.seat_node() {
                    self.seats.pick_at(doc, node, selection.seat_body());
                }
            }
        }
        None
    }

    /// Empty the seat and the plane.
    fn clear(&mut self) {
        self.seats.clear();
        self.plane.clear();
    }

    /// The held plane's face, where the plane is a face.
    pub fn face(&self) -> Option<&FaceSelection> {
        self.plane.face()
    }

    /// The held body: its node, and the read of it the commit writes.
    pub fn body(&self) -> Option<(RecipeNodeId, Operand)> {
        Some((self.seats.held(0)?, self.seats.read(0)?))
    }

    /// **The plane the commit reads** ([`PlaneSeat::tool_plane`]), `None`
    /// until one is held.
    pub fn taken(&self) -> Option<ToolPlane> {
        self.plane.tool_plane().ok()
    }

    /// **What a click that picks `selection` would leave held**, by the
    /// click's own rule ([`Self::feed`]).
    #[must_use]
    pub fn clicked(&self, doc: &Doc<ProfileProgram>, selection: &Selection) -> Self {
        let mut seats = self.clone();
        // A pick that is declined leaves them as they are, and the click
        // says so.
        let _ = seats.feed(doc, selection);
        seats
    }

    /// The held picks spoken again from `doc` ([`Seats::respeak`]).
    fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        self.seats.respeak(doc);
        self.plane.respeak(doc);
    }

    /// **The panel's held-picks line, by item**: the body seat and the plane,
    /// each said by `by` — the body seat's node (the body a click on a
    /// copy seats), the plane on the copy it was clicked on, or as the
    /// variable it is. A node `by` does not hold is said as the tool
    /// kept it.
    fn seated(&self, by: Speaker<'_>) -> Vec<Seated> {
        vec![
            (self.seat.name().to_owned(), self.seats.said(by, 0)),
            (self.plane.role.name().to_owned(), self.plane.said(by)),
        ]
    }
}

/// **What a plane tool commits**: the split's and the mirror's own
/// facts — the body seat, the plane's role, and the one edit — beside
/// the seats both hold ([`PlaneTool`]).
pub trait PlaneEdit {
    /// The body seat.
    const SEAT: Seat;
    /// The plane's role.
    const ROLE: PlaneRole;
    /// The one committed edit over the held body and plane.
    fn op(body: Operand, plane: ToolPlane) -> SessionOp;
}

/// The split's edit: the body cut along the plane
/// ([`SessionOp::AddSplit`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cut;

impl PlaneEdit for Cut {
    const SEAT: Seat = Seat::SplitTarget;
    const ROLE: PlaneRole = PlaneRole::Split;
    fn op(target: Operand, plane: ToolPlane) -> SessionOp {
        SessionOp::AddSplit { target, plane }
    }
}

/// The mirror's edit: the body reflected across the plane
/// ([`SessionOp::AddMirror`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reflect;

impl PlaneEdit for Reflect {
    const SEAT: Seat = Seat::MirrorBody;
    const ROLE: PlaneRole = PlaneRole::Mirror;
    fn op(body: Operand, plane: ToolPlane) -> SessionOp {
        SessionOp::AddMirror { body, plane }
    }
}

/// **A plane tool**: a body seat and the plane read beside it
/// ([`PlaneSeats`]), committing `E`'s one edit. A plane the document
/// already defines, a `Plane` variable or a `Frame` read through its
/// `xy`, is taken when the selection names the variable
/// (`Selection::Variable`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaneTool<E> {
    held: PlaneSeats,
    edit: core::marker::PhantomData<E>,
}

/// **The split tool**: a target and the plane it is cut along.
pub type SplitTool = PlaneTool<Cut>;

/// **The mirror tool**: a body and the plane it is reflected across.
/// The first face pick fills both: a body mirrored across one of its
/// own faces is the symmetric part's case, and a body is mirrored
/// across another body's face by picking that face second.
pub type MirrorTool = PlaneTool<Reflect>;

impl<E: PlaneEdit> Default for PlaneTool<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: PlaneEdit> PlaneTool<E> {
    /// A tool holding nothing.
    pub const fn new() -> Self {
        Self {
            held: PlaneSeats::new(E::SEAT, E::ROLE),
            edit: core::marker::PhantomData,
        }
    }

    /// The seats, roles and picks together — what the panel's line is
    /// composed from ([`crate::seats::seat_line`]).
    pub fn seats(&self) -> &Seats {
        &self.held.seats
    }

    /// **All it holds**: the body seat and the plane beside it.
    pub fn body_and_plane(&self) -> &PlaneSeats {
        &self.held
    }

    /// The held body.
    pub fn body(&self) -> Option<RecipeNodeId> {
        self.held.seats.held(0)
    }

    /// The held plane.
    pub fn plane(&self) -> Option<&HeldPlane> {
        self.held.plane.plane.as_ref()
    }

    /// The held plane's face, where the plane is a face.
    pub fn face(&self) -> Option<&FaceSelection> {
        self.held.plane.face()
    }

    /// Feed one node pick: it REPLACES the body. A pick on a copy
    /// seats the copy.
    pub fn pick(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) {
        self.held.seats.pick(doc, node);
    }

    /// **Feed one face pick** ([`PlaneSeats`]).
    pub fn pick_plane(&mut self, doc: &Doc<ProfileProgram>, face: FaceSelection) {
        self.held.pick_plane(doc, face);
    }

    /// **Feed one variable pick** ([`PlaneSeats`]): a variable that is
    /// no plane is declined, said.
    pub fn pick_defined(&mut self, doc: &Doc<ProfileProgram>, var: VarId) -> Option<PlaneEvent> {
        self.held.plane.pick_defined(doc, var)
    }

    /// **Feed one selection** ([`PlaneSeats`]): a face or a variable
    /// the plane, a node the body; a variable that is no plane is
    /// declined, said.
    pub fn feed(&mut self, doc: &Doc<ProfileProgram>, selection: &Selection) -> Option<PlaneEvent> {
        self.held.feed(doc, selection)
    }

    /// The half the body seat reads, when it holds a split picked
    /// alone ([`Seats::choose_half`]).
    pub fn choose_half(&mut self, i: usize, half: SplitHalf) {
        self.held.seats.choose_half(i, half);
    }

    /// Empty the seat and the plane.
    pub fn clear(&mut self) {
        self.held.clear();
    }

    /// The body seat's survival step ([`crate::seats`]).
    pub fn reconcile(&mut self, doc: &Doc<ProfileProgram>) -> Vec<SeatEvent> {
        self.held.seats.reconcile(doc)
    }

    /// The plane's survival step ([`PlaneSeats`]).
    pub fn reconcile_plane(
        &mut self,
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
    ) -> Option<PlaneEvent> {
        self.held.plane.reconcile(doc, eval)
    }

    /// The held picks spoken again from `doc` ([`Seats::respeak`]).
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        self.held.respeak(doc);
    }

    /// **The face the tool holds** ([`crate::session::Holds`]).
    pub(crate) fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        self.held.plane.held()
    }

    /// **The panel's held-picks line** ([`PlaneSeats`]).
    pub fn line(&self, by: Speaker<'_>) -> Sentence {
        picks_line(self.seated(by))
    }

    /// The line's items ([`PlaneSeats`]).
    pub(crate) fn seated(&self, by: Speaker<'_>) -> Vec<Seated> {
        self.held.seated(by)
    }

    /// **The one committed edit**: `E`'s, over the held body and
    /// plane.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] until a body is picked, and
    /// [`SeatError::NoPlane`] until a plane is.
    pub fn op(&self) -> Result<SessionOp, SeatError> {
        let body = self.held.seats.require_read(0)?;
        let plane = self.held.plane.tool_plane()?;
        Ok(E::op(body, plane))
    }

    /// **The edit as the panel's commit makes it**: [`Self::op`], waiting
    /// too while the plane is a face that has none.
    ///
    /// # Errors
    ///
    /// [`Self::op`]'s, and [`SeatError::CurvedPlane`].
    pub fn offered(&self, eval: Option<&Evaluation<f64>>) -> Result<SessionOp, SeatError> {
        let op = self.op()?;
        self.held.plane.require_flat(eval)?;
        Ok(op)
    }
}

/// A typed event of a held plane ([`PlaneSeats`]) the chrome renders:
/// the plane's drop. The body seat's drop is a [`SeatEvent`].
#[derive(Debug)]
pub enum PlaneEvent {
    /// The held plane face no longer resolves against the landed
    /// evaluation; the tool dropped it.
    PlaneLost {
        /// The plane's role.
        role: PlaneRole,
        /// The plane that was held, said as the panel line said it.
        plane: HeldPick,
        /// The resolution machinery's own verdict.
        resolution: Box<pncad::select::Resolution>,
    },
    /// The held plane variable is no longer in the document; the tool
    /// dropped it.
    DefinedLost {
        /// The plane's role.
        role: PlaneRole,
        /// The variable, by the last name the document gave it.
        var: SpokenVar,
    },
    /// A variable pick that is no plane — neither a `Plane` nor a
    /// `Frame` — was declined; the held plane is unchanged.
    NotAPlane {
        /// The plane's role.
        role: PlaneRole,
        /// The variable picked.
        var: SpokenVar,
    },
}

/// A node `by` does not hold is said as the tool kept it.
impl Say for PlaneEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::PlaneLost { role, plane, .. } => {
                crate::placement::pick_lost(f, role.name(), plane, by)
            }
            Self::DefinedLost { role, var } => crate::seats::pick_gone(f, role.name(), by.var(var)),
            Self::NotAPlane { role, var } => say!(
                f,
                by.var(var),
                format_args!(
                    " is neither a plane nor a frame, so it is not taken as the {}",
                    role.name()
                )
            ),
        }
    }
}

/// The sentence where no document is at hand: each node as the tool
/// kept it.
impl core::fmt::Display for PlaneEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::PlaneLost { plane, .. } => {
                crate::nodes::display_said(self, Speaker::held(plane.said()), f)
            }
            Self::DefinedLost { .. } | Self::NotAPlane { .. } => {
                // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG,
                // f)`): its spelling with no document, which no pane paints; a painted surface says
                // the value by its document (`Said`), and the painted-run check reads what it
                // paints
                crate::nodes::display_said(self, Speaker::TAG, f)
            }
        }
    }
}

/// **The re-pick tool**: a pick held for one operand slot of a live
/// node, committing one write ([`SessionOp::Repick`]): the slot door's
/// `DocEdit::SetParam` with a read (DM6,
/// `crates/editor-core/REFERENCES.md`), or, at the frame of a free
/// profile, `DocEdit::SetDrawnOn` ([`draw_on_write`]); at a profile's
/// frame it is **Draw on**, and opened on a free profile too. It is
/// opened on the slot, from
/// the slot's reads row ([`Self::aimed`]), and holds what that slot
/// reads the way the tool that inserts the node holds it
/// ([`Repicking`]): so a split's plane re-picks as the split tool
/// picks it, and a fillet's edges as the blend tool picks them.
///
/// A boolean's members are not its slots: `SetMembers` writes them,
/// whole. A placement's seats are not either: the placement editor
/// writes its bundle and target, and a source's body field its source.
#[derive(Debug, Clone, PartialEq)]
pub struct RepickTool {
    /// The node whose read is re-picked, as the document last spoke it.
    node: SpokenNode,
    /// The slot.
    slot: pncad::document::OperandSlot,
    /// What is held for it.
    held: Repicking,
    /// What the slot read when the document was last looked at
    /// ([`Self::follow`]), in the pick that writes it; `None` where no
    /// pick does. It tells what is held because the slot reads it from
    /// what a person picked. What the slot reads NOW is asked of the
    /// document ([`Self::reads`]).
    followed: Option<Repicked>,
    /// The drawn body the slot's entities are on: what `Select all edges`
    /// is about with none held, and at a pull the body that is pulled.
    set_on: Option<crate::nodes::DrawnBody>,
    /// The session's tolerance, which a pick's dry run of the write
    /// enters the door with ([`Self::feed`]).
    tol: Tol,
}

/// The name of the re-pick tool at the frame a profile is drawn on.
pub const DRAW_ON: &str = "Draw on";

/// **What moves with a profile put on another frame, or taken off
/// one**: every node that reads it, directly or through another reader
/// ([`Doc::readers`] over [`Doc::upstream`], the edges the picture stood
/// before a node leaves out, `world::at_and_after`), in document order.
/// A space read by name is left out, as the picture leaves it out; a
/// copy mated to a moved face reads that face, so it is listed. A
/// measure or an assertion moves nothing, so none is listed.
pub fn moved_with(doc: &Doc<ProfileProgram>, profile: RecipeNodeId) -> Vec<RecipeNodeId> {
    let readers = doc.readers(profile, false);
    doc.ids()
        .iter()
        .copied()
        .filter(|id| readers.contains(id))
        .filter(|&id| {
            !matches!(
                doc.node(id),
                Some(Node::Measure { .. } | Node::Assertion(_))
            )
        })
        .collect()
}

/// **The line saying what moves** ([`moved_with`]): each reader, as the
/// chrome names a node of `doc` ([`crate::nodes::name_of`]).
pub fn moves_line(moves: &[RecipeNodeId], doc: &Doc<ProfileProgram>) -> String {
    if moves.is_empty() {
        return "nothing reads it, so it moves alone".to_owned();
    }
    let readers: Vec<String> = moves
        .iter()
        .map(|&node| crate::nodes::name_of(doc, node))
        .collect();
    format!("moves with it: {}", readers.join(", "))
}

/// **The write that draws profile `node` on `frame`**: a free profile is
/// put on it whole, tracing nothing (`DocEdit::SetDrawnOn`); a profile
/// on a frame has it re-pointed by the slot door ([`repick_write`]),
/// which keeps the faces it traces. The one place a free profile is told
/// apart, for the commit ([`SessionOp::Repick`]) and the dry run
/// ([`RepickTool::feed`]) alike.
pub fn draw_on_write(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
    frame: Operand,
) -> pncad::document::DocEdit<ProfileProgram> {
    match doc.node(node) {
        Some(Node::Profile(ProfileProgram { on: None, .. })) => {
            pncad::document::DocEdit::SetDrawnOn {
                node,
                on: Some(pncad::document::DrawnOn {
                    frame,
                    faces: Vec::new(),
                }),
            }
        }
        _ => repick_write(node, pncad::document::OperandSlot::Frame, frame),
    }
}

/// **The write a re-pick commits** for `slot` of `node` reading
/// `read` ([`SessionOp::Repick`]): the slot door's `DocEdit::SetParam`
/// with a read whole, its role or its member's indices in it, which the
/// session commits and the tool dry-runs a defined plane's pick through
/// ([`RepickTool::feed`]); a profile's frame is written by
/// [`draw_on_write`].
pub fn repick_write(
    node: RecipeNodeId,
    slot: pncad::document::OperandSlot,
    read: impl Into<pncad::document::SeatRead>,
) -> pncad::document::DocEdit<ProfileProgram> {
    pncad::document::DocEdit::SetParam {
        node,
        slot: pncad::document::SlotId::Operand(slot),
        value: pncad::document::SlotValue::Read(read.into()),
        fresh: Vec::new(),
    }
}

/// **What the re-pick tool holds**, by what its slot reads: the value
/// the inserting tool holds that read in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Repicking {
    /// A body or a profile, in one seat ([`Seats::one`]): a split's
    /// target, a mirror's body, a subtraction's body kept; an extrude's,
    /// a revolve's or a sweep's profile, a loft's section, a sweep's path.
    Seat(Seats),
    /// A plane ([`PlaneSeat`]): a split's, a mirror's or a draft's
    /// neutral one.
    Plane(PlaneSeat),
    /// A draft's pull: the plane it is square to, and which way it runs.
    /// One picked runs as the draft tool's does
    /// ([`crate::session::PullSense::off`]); one read runs as it is
    /// written.
    Pull {
        /// The plane.
        plane: PlaneSeat,
        /// Which way along its normal.
        sense: crate::session::PullSense,
    },
    /// A face, or a body read whole ([`Self::Reference`]'s `body`): a
    /// face a profile traces, a clearance's or a measure's reference.
    Reference {
        /// The face's role, which names it in the line.
        role: FaceRole,
        /// The face, where one is held.
        face: Option<HeldPick>,
        /// The body, where one is held instead ([`Seat::Referenced`]).
        body: Seats,
    },
    /// **The frame a profile is drawn on**: a face, read as its chart,
    /// or a frame the document defines (a datum's), read as it is;
    /// `None` until one is picked. A free profile is put on it whole
    /// (`DocEdit::SetDrawnOn`), a framed one re-pointed.
    Frame(Option<HeldFrame>),
    /// A set of edges on one body, held as the blend tool holds them: a
    /// fillet's or a chamfer's.
    Edges(crate::blend::BlendTool),
    /// A list of faces on one body: a draft's walls.
    Faces(crate::facelist::FaceList),
    /// What a shell opens, held as the shell tool holds it.
    Opening(ShellTool),
}

/// **A frame held for a profile to be drawn on** ([`Repicking::Frame`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeldFrame {
    /// A face, read as its chart.
    Face(HeldPick),
    /// A datum, read as its frame: the node as the document last spoke
    /// it, and its frame.
    Datum(SpokenNode, VarId),
    /// A frame variable picked as itself, by the name the document last
    /// gave it.
    Defined(SpokenVar),
}

impl Repicking {
    /// **What a pick for `slot` is held in**; `None` for a slot no
    /// re-pick writes (the struct's docs).
    fn of(slot: pncad::document::OperandSlot) -> Option<Self> {
        use pncad::document::OperandSlot as O;
        let seat = |seat| Some(Self::Seat(Seats::one(seat)));
        let reference = |role| {
            Some(Self::Reference {
                role,
                face: None,
                body: Seats::one(Seat::Referenced),
            })
        };
        match slot {
            O::Target => seat(Seat::SplitTarget),
            O::Body => seat(Seat::MirrorBody),
            O::From => seat(Seat::SubtractFrom),
            O::Profile | O::Section(_) => seat(Seat::Profile),
            O::Path | O::Outline => seat(Seat::Path),
            O::Tool => Some(Self::Plane(PlaneSeat::new(PlaneRole::Split))),
            O::Plane => Some(Self::Plane(PlaneSeat::new(PlaneRole::Mirror))),
            O::Neutral => Some(Self::Plane(PlaneSeat::new(PlaneRole::Neutral))),
            O::Pull => Some(Self::Pull {
                plane: PlaneSeat::new(PlaneRole::Pull),
                sense: crate::session::PullSense::AlongTheNormal,
            }),
            O::Frame => Some(Self::Frame(None)),
            O::Traced(_) | O::Cleared(_) | O::Measured(..) => reference(FaceRole::Referenced),
            // The tool that asserts a claim about a mould writes its body
            // and its faces.
            O::Released | O::Leaning => None,
            O::Selection => Some(Self::Edges(crate::blend::BlendTool::new())),
            O::Open => Some(Self::Opening(ShellTool::new())),
            O::Walls => Some(Self::Faces(crate::facelist::FaceList::new(
                Seat::DraftedBody,
            ))),
            // `SetMembers` writes a boolean's list whole.
            O::Member(_) | O::Members | O::Cut(_) | O::Cuts => None,
            // The placement editor writes a placement's bundle, and its
            // source (`Source`, the body a `Place` places) by its
            // re-target.
            O::Side { .. } | O::Along { .. } | O::About { .. } | O::Space | O::Source => None,
            // A revolve's line is picked by the tool that picks it for a
            // new one (`crate::axispick::AxisTool`).
            O::AxisLine => None,
            // No node's operand rows hold these.
            O::Input | O::Of | O::Axis | O::Face => None,
        }
    }
}

impl RepickTool {
    /// **The tool opened on `slot` of `node`**, holding nothing; `None`
    /// where `doc` holds no such node, the node has no such slot, or the
    /// slot is one no re-pick writes ([`Repicking`]). `tol` is the
    /// session's, which a pick's dry run enters the door with.
    pub fn aimed(
        doc: &Doc<ProfileProgram>,
        node: RecipeNodeId,
        slot: pncad::document::OperandSlot,
        tol: Tol,
    ) -> Option<Self> {
        let held = doc.node(node)?;
        // A free profile reads no frame, and is put on one all the same.
        let drawn = slot == pncad::document::OperandSlot::Frame
            && matches!(held, pncad::document::Node::Profile(_));
        // A shell's faces are picked on the body it reads, whichever of the
        // two it holds: the faces it opens, or the body of a closed one.
        let slot = match held {
            pncad::document::Node::Shell { open, .. } => match open.opening() {
                Some(_) => pncad::document::OperandSlot::Open,
                None => pncad::document::OperandSlot::Target,
            },
            _ => slot,
        };
        if !drawn && !held.operand_rows().iter().any(|(at, _)| *at == slot) {
            return None;
        }
        let held = match held {
            pncad::document::Node::Shell { .. } => {
                Repicking::of(pncad::document::OperandSlot::Open)
            }
            _ => Repicking::of(slot),
        }?;
        Some(Self {
            node: doc.spoken(node),
            slot,
            held,
            followed: None,
            set_on: None,
            tol,
        })
    }

    /// **The tool holding what its slot reads now**, as if each part of it
    /// had been picked: what a click on **Re-pick…** opens ([`Self::aimed`]
    /// alone draws the button). `eval` is the landed evaluation, which
    /// says the names a family's member gives its entities.
    ///
    /// It holds nothing where no pick writes what the slot reads: a
    /// selection every member of a family reads, a plane or a frame that
    /// is a pose moved off a face.
    pub fn reading(mut self, doc: &Doc<ProfileProgram>, eval: Option<&Evaluation<f64>>) -> Self {
        let Some(node) = doc.node(self.node.id()) else {
            return self;
        };
        let read = node
            .operand_rows()
            .into_iter()
            .find_map(|(at, var)| (at == self.slot).then_some(var));
        let Some(var) = read else {
            return self;
        };
        let reader = self.node.id();
        // The pose the slot reads in place; one read by a name is the
        // variable it is.
        let pose = match (doc.written_operand(var), doc.var(var).map(|var| var.def())) {
            (Operand::Pose(_), Some(VarDef::Pose(def))) => Some(def),
            _ => None,
        };
        // The one face a selection reads.
        let face = |read: VarId| {
            let (body, names) = crate::session::read_selection(doc, eval, reader, read)?;
            let [name] = <[_; 1]>::try_from(names).ok()?;
            Some(FaceSelection {
                name,
                node: body.node(),
                body: body.body(),
            })
        };
        match &mut self.held {
            Repicking::Seat(seats) => match node.body_read(self.slot) {
                Some(read) if read.is_indexed() => {
                    if let Some(at) = drawn_member(doc, reader, var, &read.at) {
                        seats.pick_at(doc, at.node(), Some(at.body()));
                    }
                }
                _ => {
                    if let Some(at) = crate::world::read_body(doc, var) {
                        seats.pick_at(doc, at.node(), Some(at.body()));
                    }
                }
            },
            Repicking::Pull { plane, sense } => {
                // The read of the plane, and which way along its normal:
                // a pull is one of its axes, or the flip of one
                // (`crate::session`'s `pull_of`).
                let (read, role) = match pose {
                    Some(PoseDef::Flip { pose }) => {
                        *sense = crate::session::PullSense::AgainstTheNormal;
                        (pose.read, pose.role)
                    }
                    _ => (var, node.seat_role(self.slot)),
                };
                let in_place = matches!(doc.written_operand(read), Operand::Pose(_));
                match (role, doc.var(read).map(|var| var.def())) {
                    (Some(PoseRole::Normal), Some(VarDef::Pose(PoseDef::Plane { face: read })))
                        if in_place =>
                    {
                        if let Some(face) = face(*read) {
                            plane.hold_face(doc, face);
                        }
                    }
                    // A plane by its name; or a frame picked, which is read
                    // through its `xy`, whose normal is its `z`.
                    (Some(PoseRole::Normal | PoseRole::Z), Some(_)) if !in_place => {
                        // A variable of no plane's kind holds nothing.
                        let _declined = plane.pick_defined(doc, read);
                    }
                    _ => {}
                }
                // The body pulled: the one drafted, or the one a claim is of,
                // which reads faces of it or the body itself.
                use pncad::document::OperandSlot as O;
                self.set_on = (node.operand_rows().into_iter())
                    .find(|(at, _)| matches!(at, O::Walls | O::Leaning | O::Released))
                    .and_then(|(_, of)| match doc.selection(of) {
                        Some(_) => crate::session::read_selection(doc, eval, reader, of)
                            .map(|(body, _)| body),
                        None => match doc.through_sources(of) {
                            read if read.is_indexed() => {
                                drawn_member(doc, reader, read.read, &read.at)
                            }
                            read => crate::world::read_body(doc, read.read),
                        },
                    });
            }
            Repicking::Plane(plane) => {
                let role = node.seat_role(self.slot);
                match pose {
                    Some(PoseDef::Plane { face: read }) => {
                        if let Some(face) = face(*read) {
                            plane.hold_face(doc, face);
                        }
                    }
                    Some(_) => {}
                    // A frame picked is read through its `xy` alone.
                    None if matches!(role, None | Some(PoseRole::Xy)) => {
                        // A variable of no plane's kind holds nothing.
                        let _declined = plane.pick_defined(doc, var);
                    }
                    None => {}
                }
            }
            Repicking::Reference {
                face: held, body, ..
            } => {
                if let Some(face) = face(var) {
                    *held = Some(HeldPick::new(doc, face));
                } else if let Some(at) = crate::world::read_body(doc, var) {
                    body.pick_at(doc, at.node(), Some(at.body()));
                }
            }
            Repicking::Frame(held) => {
                *held = match pose {
                    Some(PoseDef::FaceChart { face: read, .. }) => {
                        face(*read).map(|face| HeldFrame::Face(HeldPick::new(doc, face)))
                    }
                    Some(_) => None,
                    None => match doc.defined_by(var) {
                        Some((at, _)) if crate::tools::datum_frame(doc, at) == Some(var) => {
                            Some(HeldFrame::Datum(doc.spoken(at), var))
                        }
                        _ => Some(HeldFrame::Defined(doc.spoken_var(var))),
                    },
                };
            }
            Repicking::Edges(tool) => {
                if let Some((body, names)) = crate::session::read_selection(doc, eval, reader, var)
                {
                    *tool = crate::blend::BlendTool::holding(doc, body, names);
                    self.set_on = Some(body);
                }
            }
            Repicking::Faces(tool) => {
                if let Some((body, names)) = crate::session::read_selection(doc, eval, reader, var)
                {
                    *tool = crate::facelist::FaceList::holding(tool.seat(), doc, body, names);
                    self.set_on = Some(body);
                }
            }
            Repicking::Opening(tool) => {
                let read = match self.slot {
                    // A closed shell's body, with no face of it.
                    pncad::document::OperandSlot::Target => match node.body_read(self.slot) {
                        Some(read) if read.is_indexed() => drawn_member(doc, reader, var, &read.at),
                        _ => crate::world::read_body(doc, var),
                    }
                    .map(|body| (body, Vec::new())),
                    _ => crate::session::read_selection(doc, eval, reader, var),
                };
                if let Some((body, names)) = read {
                    tool.faces =
                        crate::facelist::FaceList::holding(tool.faces.seat(), doc, body, names);
                    self.set_on = Some(body);
                }
                if let pncad::document::Node::Shell { open, .. } = node
                    && let Some(open) = open.opening()
                {
                    tool.mode = open.mode;
                }
            }
        }
        self.followed = self.pick().ok();
        self
    }

    /// The tool as it would open on its slot now.
    fn afresh(&self, doc: &Doc<ProfileProgram>, eval: Option<&Evaluation<f64>>) -> Option<Self> {
        Some(Self::aimed(doc, self.node.id(), self.slot, self.tol)?.reading(doc, eval))
    }

    /// **What the slot reads in `doc`**, in the pick that writes it;
    /// `None` where no pick does ([`Self::reading`]).
    pub fn reads(
        &self,
        doc: &Doc<ProfileProgram>,
        eval: Option<&Evaluation<f64>>,
    ) -> Option<Repicked> {
        self.afresh(doc, eval)?.followed
    }

    /// **Whether what is held is what the slot reads**, as of the last
    /// [`Self::follow`]: then closing the tool loses nothing.
    pub(crate) fn holds_its_read(&self) -> bool {
        match &self.followed {
            Some(read) => self.pick().is_ok_and(|pick| same_read(&pick, read)),
            None => match &self.held {
                Repicking::Faces(tool) => *tool == crate::facelist::FaceList::new(tool.seat()),
                Repicking::Opening(tool) => *tool == ShellTool::new(),
                held => Repicking::of(self.slot).as_ref() == Some(held),
            },
        }
    }

    /// **Follow the document**, which an Undo may have moved under the
    /// open tool: one that holds what its slot read holds what it reads
    /// now, and one that a person has changed keeps their picks.
    fn follow(&mut self, doc: &Doc<ProfileProgram>, eval: &Evaluation<f64>) {
        let Some(now) = self.afresh(doc, Some(eval)) else {
            return;
        };
        if now.followed == self.followed {
            return;
        }
        if self.holds_its_read() {
            *self = now;
        } else {
            self.slot = now.slot;
            self.followed = now.followed;
            self.set_on = now.set_on;
        }
    }

    /// The edges held, at a slot that reads a set of them.
    pub fn edges(&self) -> Option<&crate::blend::BlendTool> {
        match &self.held {
            Repicking::Edges(tool) => Some(tool),
            _ => None,
        }
    }

    /// [`Self::edges`], for a tool-state operation.
    pub(crate) fn edges_mut(&mut self) -> Option<&mut crate::blend::BlendTool> {
        match &mut self.held {
            Repicking::Edges(tool) => Some(tool),
            _ => None,
        }
    }

    /// The faces held, at a slot that reads a list of them.
    pub fn faces(&self) -> Option<&crate::facelist::FaceList> {
        match &self.held {
            Repicking::Faces(tool) => Some(tool),
            Repicking::Opening(tool) => Some(&tool.faces),
            _ => None,
        }
    }

    /// What a shell opens, held at the slot that says it.
    pub fn opening(&self) -> Option<&ShellTool> {
        match &self.held {
            Repicking::Opening(tool) => Some(tool),
            _ => None,
        }
    }

    /// [`Self::opening`], for the panel's choice of how the walls end.
    pub(crate) fn opening_mut(&mut self) -> Option<&mut ShellTool> {
        match &mut self.held {
            Repicking::Opening(tool) => Some(tool),
            _ => None,
        }
    }

    /// The one face held, at a slot that reads one thing.
    pub fn face(&self) -> Option<&FaceSelection> {
        match &self.held {
            Repicking::Plane(plane) | Repicking::Pull { plane, .. } => plane.face(),
            Repicking::Reference { face, .. } => face.as_ref().map(HeldPick::face),
            Repicking::Frame(Some(HeldFrame::Face(held))) => Some(held.face()),
            Repicking::Frame(_)
            | Repicking::Seat(_)
            | Repicking::Edges(_)
            | Repicking::Faces(_)
            | Repicking::Opening(_) => None,
        }
    }

    /// The drawn body the slot's entities are on, whatever is held; at a
    /// draft's pull, the body drafted.
    pub fn set_on(&self) -> Option<crate::nodes::DrawnBody> {
        self.set_on
    }

    /// Drop every pick of a set, answering whether the slot reads one.
    pub(crate) fn clear(&mut self) -> bool {
        match &mut self.held {
            Repicking::Edges(tool) => tool.clear(),
            Repicking::Faces(tool) | Repicking::Opening(ShellTool { faces: tool, .. }) => {
                tool.clear();
            }
            Repicking::Seat(_)
            | Repicking::Plane(_)
            | Repicking::Pull { .. }
            | Repicking::Reference { .. }
            | Repicking::Frame(_) => return false,
        }
        true
    }

    /// The node whose read is re-picked.
    pub fn node(&self) -> RecipeNodeId {
        self.node.id()
    }

    /// Whether the tool draws a profile on a frame: open at its
    /// `Frame` slot, where it is **Draw on**.
    pub fn draws_on(&self) -> bool {
        self.slot == pncad::document::OperandSlot::Frame
    }

    /// **The tool's name, and the words on its commit button**: **Draw
    /// on** at the frame a profile is drawn on, else the re-pick tool's.
    fn words(&self) -> (String, String) {
        if self.draws_on() {
            (DRAW_ON.to_owned(), DRAW_ON.to_owned())
        } else {
            let kind = crate::tools::ToolKind::Repick;
            (kind.name(), kind.commit())
        }
    }

    /// The tool's name ([`Self::words`]).
    pub fn name(&self) -> String {
        self.words().0
    }

    /// The button that opens it, on its slot's row.
    pub fn button(&self) -> String {
        format!("{}…", crate::tools::capitalised(&self.name()))
    }

    /// **What its opening button says on hover**: what a click lets the
    /// person do.
    pub fn hover(&self) -> String {
        if self.draws_on() {
            "put it on a face or a datum: everything that reads it moves with it".to_owned()
        } else {
            format!("pick what the {} reads from now on", self.slot.label())
        }
    }

    /// The button that commits it.
    pub fn commit(&self) -> String {
        self.words().1
    }

    /// **The tool's sentence**: its name, then what it has to say, as
    /// [`crate::tools::ToolKind::says`] composes a tool's.
    pub fn says(&self, what: &impl crate::nodes::Plain) -> String {
        crate::tools::compose(&self.name(), what)
    }

    /// The slot.
    pub fn slot(&self) -> pncad::document::OperandSlot {
        self.slot
    }

    /// What is held.
    pub fn held_picks(&self) -> &Repicking {
        &self.held
    }

    /// **What the cursor may pick**: a plane's faces and datums, a
    /// reference's faces, a set's edges or faces, and a seat's bodies
    /// through a face or an edge — or, for a profile, the bare cursor's
    /// rule, which alone picks a profile's drawn outline
    /// (`crate::tools::ToolKind::pick_kinds`).
    pub fn pick_kinds(&self) -> crate::pickindex::PickKinds {
        use crate::pickindex::PickKinds;
        match &self.held {
            Repicking::Seat(seats) if matches!(seats.role(0), Seat::Profile | Seat::Path) => {
                PickKinds::Any
            }
            Repicking::Seat(_) => PickKinds::FacesAndEdges,
            Repicking::Frame(_) | Repicking::Plane(_) | Repicking::Pull { .. } => {
                PickKinds::FacesAndDatums
            }
            Repicking::Reference { .. } | Repicking::Faces(_) | Repicking::Opening(_) => {
                PickKinds::FacesOnly
            }
            Repicking::Edges(_) => PickKinds::EdgesOnly,
        }
    }

    /// **Feed one selection**, as the inserting tool takes it: a seat a
    /// node pick (a viewport pick its drawn body), a plane a face or a
    /// plane variable, a reference a face or a node, a set an edge or a
    /// face. A pick the holder declines is said.
    #[must_use = "a declined pick is only reported if its notice is shown"]
    pub fn feed(
        &mut self,
        doc: &Doc<ProfileProgram>,
        selection: &Selection,
        index: Result<&crate::pickindex::PickIndex, crate::pickcache::NotIndexed>,
    ) -> Option<RepickEvent> {
        match &mut self.held {
            Repicking::Pull { .. } => self.feed_pull(doc, selection),
            Repicking::Seat(seats) => {
                if let Some(node) = selection.seat_node() {
                    seats.pick_at(doc, node, selection.seat_body());
                }
                None
            }
            Repicking::Plane(plane) => {
                let held = plane.clone();
                let event = plane.feed(doc, selection);
                let taken = (*plane != held).then(|| plane.tool_plane());
                if let Some(Ok(ToolPlane::Read(read))) = taken
                    && let Some(declined) = self.declined(doc, read)
                {
                    self.held = Repicking::Plane(held);
                    return Some(declined);
                }
                event.map(RepickEvent::Plane)
            }
            Repicking::Reference { face, body, .. } => {
                match selection {
                    Selection::Face(picked) => {
                        *face = Some(HeldPick::new(doc, picked.clone()));
                        body.clear();
                    }
                    _ => {
                        if let Some(node) = selection.seat_node() {
                            body.pick_at(doc, node, selection.seat_body());
                            *face = None;
                        }
                    }
                }
                None
            }
            Repicking::Frame(held) => {
                let picked = match selection {
                    Selection::Face(face) => {
                        // A face's chart is read off the landed evaluation
                        // (its orientation the one nearest the face), so
                        // the write is not dry-run here and what only the
                        // chart decides is the commit's to refuse. Whether
                        // reading the face's body closes a loop needs no
                        // chart: the door's own classification is asked
                        // of the read the commit adds, so a face so built
                        // is declined in the refusal the commit would give.
                        // The commit's frame selects the face on the body
                        // of the node `world::seat_read` seats, the read
                        // asked here (`session::picked_body`); the face's
                        // name is a name in that body, no read, and its
                        // node is that body's or one it reads, so it
                        // closes no loop the body does not.
                        let (seated, _) = crate::world::seat_read(doc, face.node, Some(face.body));
                        if let Some(refusal) =
                            pncad::document::reading_refusal(doc, self.node.id(), seated)
                        {
                            return Some(RepickEvent::Refused(Box::new(refusal)));
                        }
                        *held = Some(HeldFrame::Face(HeldPick::new(doc, face.clone())));
                        return None;
                    }
                    Selection::Node(node) => {
                        let spoken = doc.spoken(*node);
                        let Some(frame) = crate::tools::datum_frame(doc, *node) else {
                            return Some(RepickEvent::NotAFrame(Mentioned::Node(spoken)));
                        };
                        (frame, HeldFrame::Datum(spoken, frame))
                    }
                    Selection::Variable(var) => {
                        if doc.var(*var).map(pncad::document::Var::kind) != Some(VarKind::Frame) {
                            return Some(RepickEvent::NotAFrame(Mentioned::Var(
                                doc.spoken_var(*var),
                            )));
                        }
                        (*var, HeldFrame::Defined(doc.spoken_var(*var)))
                    }
                    Selection::None
                    | Selection::Body(_)
                    | Selection::Edge(_)
                    | Selection::Vertex(_) => return None,
                };
                // A frame defined is read with no evaluation, so its
                // write is dry-run through the door here, and a pick the
                // door would refuse (a datum that reads the profile, or
                // one in another space than the faces it traces) is
                // declined in the door's own words, as the plane holder
                // declines one. A face's chart is read off the landed
                // evaluation at the commit.
                let (frame, holding) = picked;
                let write = draw_on_write(doc, self.node.id(), Operand::Var(frame));
                if let Err(refusal) = pncad::document::apply(doc, &write, self.tol) {
                    return Some(RepickEvent::Refused(Box::new(refusal)));
                }
                *held = Some(holding);
                None
            }
            Repicking::Edges(tool) => selection
                .edge()
                .and_then(|edge| tool.pick(doc, edge, index))
                .map(RepickEvent::Blend),
            Repicking::Faces(tool) | Repicking::Opening(ShellTool { faces: tool, .. }) => {
                match selection {
                    Selection::Face(face) => tool.pick(doc, face).map(RepickEvent::Faces),
                    Selection::Node(node) => tool.pick_body(doc, *node).map(RepickEvent::Faces),
                    Selection::Body(_)
                    | Selection::Edge(_)
                    | Selection::Vertex(_)
                    | Selection::None
                    | Selection::Variable(_) => None,
                }
            }
        }
    }

    /// **The refusal the commit of `read` would get**, `None` where the
    /// door writes it. A plane picked as a variable or a datum whole is
    /// read with no evaluation, so its write is dry-run through the door at
    /// the pick, and one the door would refuse (a datum that reads the
    /// node) is declined in the door's own words rather than held for a
    /// commit that could only be refused. A face's plane is read off the
    /// landed evaluation at the commit (`crate::session::tool_plane`).
    fn declined(&self, doc: &Doc<ProfileProgram>, read: RoleRead<Operand>) -> Option<RepickEvent> {
        let write = repick_write(self.node.id(), self.slot, read);
        let refusal = pncad::document::apply(doc, &write, self.tol).err()?;
        Some(RepickEvent::Refused(Box::new(refusal)))
    }

    /// **Feed a pull one selection**: the plane picked, run as the tool that
    /// writes the node runs it. A draft's runs into the body off a face of
    /// it, and a claim's along the normal.
    fn feed_pull(
        &mut self,
        doc: &Doc<ProfileProgram>,
        selection: &Selection,
    ) -> Option<RepickEvent> {
        use crate::nodes::PickedEntity;
        use crate::session::PullSense;
        let before = self.held.clone();
        let drafts = matches!(doc.node(self.node.id()), Some(Node::Draft { .. }));
        let drafted = self.set_on.filter(|_| drafts);
        let Repicking::Pull { plane, sense } = &mut self.held else {
            return None;
        };
        let held = plane.clone();
        let event = plane.feed(doc, selection);
        if *plane != held {
            *sense = PullSense::off(plane.face().map(PickedEntity::on), drafted);
            let sense = *sense;
            if let Ok(ToolPlane::Read(read)) = plane.tool_plane()
                && let Some(declined) = self.declined(doc, crate::session::pull_of(read, sense))
            {
                self.held = before;
                return Some(declined);
            }
        }
        event.map(RepickEvent::Plane)
    }

    /// **The pull of the draft or the claim whose pull, or whose neutral
    /// plane, is re-picked**, in the landed `doc`: the plane it is square to,
    /// which way it runs, and the body pulled. As held at the pull, and as
    /// the draft reads it
    /// at the neutral plane, which a re-pick moves alone. `None` at any
    /// other slot, and where no pick writes the pull.
    pub(crate) fn pull(
        &self,
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
    ) -> Option<(
        ToolPlane,
        crate::session::PullSense,
        Option<crate::nodes::DrawnBody>,
    )> {
        use pncad::document::OperandSlot;
        if self.slot == OperandSlot::Neutral {
            return Self::aimed(doc, self.node.id(), OperandSlot::Pull, self.tol)?
                .reading(doc, Some(eval))
                .pull(doc, eval);
        }
        let Repicking::Pull { plane, sense } = &self.held else {
            return None;
        };
        Some((plane.tool_plane().ok()?, *sense, self.set_on))
    }

    /// The half a seat holding a split reads ([`Seats::choose_half`]).
    pub fn choose_half(&mut self, half: SplitHalf) {
        if let Repicking::Seat(seats) | Repicking::Reference { body: seats, .. } = &mut self.held {
            seats.choose_half(0, half);
        }
    }

    /// Whether the seat holds a split whose half is still to choose.
    pub fn awaits_half(&self) -> bool {
        matches!(
            &self.held,
            Repicking::Seat(seats) | Repicking::Reference { body: seats, .. }
                if seats.awaits_half(0)
        )
    }

    /// **The survival step**: the node re-picked gone from `doc`, which
    /// closes the tool ([`RepickEvent::NodeGone`]); else what the slot
    /// reads now taken up ([`Self::follow`]), then a held node the
    /// document no longer holds, a held face or edge the landed pair no
    /// longer resolves, each dropped and said, as the inserting tool
    /// drops it.
    pub fn reconcile(
        &mut self,
        doc: &Doc<ProfileProgram>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    ) -> Vec<RepickEvent> {
        // The node whose read is re-picked is gone (an undo took it): no
        // commit could land, so the tool has nothing left to hold.
        if doc.node(self.node.id()).is_none() {
            return vec![RepickEvent::NodeGone {
                node: self.node.clone(),
                slot: self.slot,
            }];
        }
        // A member's entities are named by a run that answers `doc`.
        if let Some((_, eval)) = landed {
            self.follow(doc, eval);
        }
        match &mut self.held {
            Repicking::Seat(seats) => seats
                .reconcile(doc)
                .into_iter()
                .map(RepickEvent::Seat)
                .collect(),
            Repicking::Plane(plane) | Repicking::Pull { plane, .. } => landed
                .and_then(|(landed_doc, eval)| plane.reconcile(landed_doc, eval))
                .map(RepickEvent::Plane)
                .into_iter()
                .collect(),
            Repicking::Reference { role, face, body } => {
                let mut events: Vec<RepickEvent> = body
                    .reconcile(doc)
                    .into_iter()
                    .map(RepickEvent::Seat)
                    .collect();
                if let (Some((landed_doc, eval)), Some(held)) = (landed, face.as_ref())
                    && let Some(resolution) = lost_face(landed_doc, eval, held)
                    && let Some(face) = face.take()
                {
                    events.push(RepickEvent::FaceLost {
                        role: *role,
                        face,
                        resolution,
                    });
                }
                events
            }
            Repicking::Frame(held) => match held.take() {
                Some(HeldFrame::Face(face)) => {
                    match landed.and_then(|(landed_doc, eval)| lost_face(landed_doc, eval, &face)) {
                        Some(resolution) => vec![RepickEvent::FaceLost {
                            role: FaceRole::DrawnOn,
                            face,
                            resolution,
                        }],
                        None => {
                            *held = Some(HeldFrame::Face(face));
                            Vec::new()
                        }
                    }
                }
                Some(HeldFrame::Datum(node, _)) if doc.node(node.id()).is_none() => {
                    vec![RepickEvent::FrameGone(Mentioned::Node(node))]
                }
                Some(HeldFrame::Defined(var)) if doc.var(var.id()).is_none() => {
                    vec![RepickEvent::FrameGone(Mentioned::Var(var))]
                }
                kept => {
                    *held = kept;
                    Vec::new()
                }
            },
            Repicking::Edges(tool) => tool
                .reconcile(doc, landed)
                .into_iter()
                .map(RepickEvent::Blend)
                .collect(),
            Repicking::Faces(tool) | Repicking::Opening(ShellTool { faces: tool, .. }) => tool
                .reconcile(doc, landed)
                .into_iter()
                .map(RepickEvent::Faces)
                .collect(),
        }
    }

    /// The node and the held picks spoken again from `doc`
    /// ([`Seats::respeak`]).
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        self.node = self.node.respoken(doc);
        match &mut self.held {
            Repicking::Seat(seats) => seats.respeak(doc),
            Repicking::Plane(plane) | Repicking::Pull { plane, .. } => plane.respeak(doc),
            Repicking::Reference { face, body, .. } => {
                body.respeak(doc);
                if let Some(held) = face {
                    *held = held.respoken(doc);
                }
            }
            Repicking::Frame(Some(HeldFrame::Face(held))) => *held = held.respoken(doc),
            Repicking::Frame(Some(HeldFrame::Datum(node, _))) => *node = node.respoken(doc),
            Repicking::Frame(Some(HeldFrame::Defined(var))) => *var = var.respoken(doc),
            Repicking::Frame(None) => {}
            Repicking::Edges(tool) => tool.respeak(doc),
            Repicking::Faces(tool) | Repicking::Opening(ShellTool { faces: tool, .. }) => {
                tool.respeak(doc)
            }
        }
    }

    /// **The picks the tool holds** ([`crate::session::Holds`]).
    pub(crate) fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        match &mut self.held {
            Repicking::Seat(_) => Vec::new(),
            Repicking::Plane(plane) | Repicking::Pull { plane, .. } => plane.held(),
            Repicking::Reference { face, .. } => face
                .iter_mut()
                .map(|held| crate::session::select::Held::One(held))
                .collect(),
            Repicking::Frame(Some(HeldFrame::Face(held))) => {
                vec![crate::session::select::Held::One(held)]
            }
            Repicking::Frame(_) => Vec::new(),
            Repicking::Edges(tool) => tool.held(),
            Repicking::Faces(tool) | Repicking::Opening(ShellTool { faces: tool, .. }) => {
                tool.held()
            }
        }
    }

    /// **The panel's held-picks line**: the slot, by its label, and
    /// what it is to read, said by `by`.
    pub fn line(&self, by: Speaker<'_>) -> Sentence {
        picks_line([self.seated(by)])
    }

    /// How many picks are held: a set's each.
    pub(crate) fn count(&self) -> usize {
        match &self.held {
            Repicking::Edges(tool) => tool.count(),
            Repicking::Faces(tool) | Repicking::Opening(ShellTool { faces: tool, .. }) => {
                tool.faces().len()
            }
            Repicking::Seat(_)
            | Repicking::Plane(_)
            | Repicking::Pull { .. }
            | Repicking::Reference { .. }
            | Repicking::Frame(_) => 1,
        }
    }

    /// The line's one item.
    pub(crate) fn seated(&self, by: Speaker<'_>) -> Seated {
        let label = self.slot.label();
        let said = match &self.held {
            Repicking::Seat(seats) => seats.said(by, 0),
            Repicking::Plane(plane) | Repicking::Pull { plane, .. } => plane.said(by),
            Repicking::Reference { face, body, .. } => face
                .as_ref()
                .map(|held| Said(held, by).sentence())
                .or_else(|| body.said(by, 0)),
            Repicking::Frame(held) => held.as_ref().map(|held| match held {
                HeldFrame::Face(held) => Said(held, by).sentence(),
                HeldFrame::Datum(node, _) => pncad::document::sentence!(by.mention(node)),
                HeldFrame::Defined(var) => by.read(var.id()),
            }),
            Repicking::Edges(tool) => tool.target().map(|target| {
                pncad::document::sentence!(
                    format_args!("{} on ", crate::blend::edges_said(tool.count())),
                    Said(&target, by).sentence()
                )
            }),
            Repicking::Faces(tool) | Repicking::Opening(ShellTool { faces: tool, .. }) => {
                tool.target().map(|_| tool.line(by))
            }
        };
        (label, said)
    }

    /// **The one committed edit**: the slot written with what is held
    /// ([`SessionOp::Repick`]).
    ///
    /// # Errors
    ///
    /// The holder's own, naming the pick still to make: an empty seat
    /// or a split's half unchosen ([`Seats::require_read`]), no plane
    /// ([`SeatError::NoPlane`]), no face or no wall
    /// ([`SeatError::NoFace`]), no edge ([`SeatError::NoEdges`]), no
    /// shelled body
    /// ([`SeatError::Empty`]); [`SeatError::AsRead`] where what is
    /// held is what the slot reads in `doc` ([`Self::reads`]); and
    /// [`SeatError::CurvedPlane`] for a plane's face that has none.
    pub fn op(
        &self,
        doc: &Doc<ProfileProgram>,
        eval: Option<&Evaluation<f64>>,
    ) -> Result<SessionOp, SeatError> {
        let pick = self.pick()?;
        if (self.reads(doc, eval)).is_some_and(|read| same_read(&pick, &read)) {
            return Err(SeatError::AsRead);
        }
        if let Repicking::Plane(plane) | Repicking::Pull { plane, .. } = &self.held {
            plane.require_flat(eval)?;
        }
        Ok(SessionOp::Repick {
            node: self.node.id(),
            slot: self.slot,
            pick,
        })
    }

    /// The face held for a plane, which [`Self::op`] reads.
    pub fn plane_face(&self) -> Option<&FaceSelection> {
        match &self.held {
            Repicking::Plane(plane) | Repicking::Pull { plane, .. } => plane.face(),
            _ => None,
        }
    }

    /// What is held, as the slot is written with it ([`Self::op`]).
    fn pick(&self) -> Result<Repicked, SeatError> {
        Ok(match &self.held {
            Repicking::Seat(seats) => Repicked::Read(seats.require_body_read(0)?),
            Repicking::Plane(plane) => Repicked::Plane(plane.tool_plane()?),
            Repicking::Pull { plane, sense } => Repicked::Pull {
                plane: plane.tool_plane()?,
                sense: *sense,
            },
            Repicking::Reference { role, face, body } => Repicked::Seat(match face {
                Some(held) => AssertedSeat::Face(held.face().clone()),
                None => AssertedSeat::Body(body.require_read(0).map_err(|error| match error {
                    SeatError::HalfUnchosen { .. } => error,
                    _ => SeatError::NoFace { role: *role },
                })?),
            }),
            Repicking::Frame(held) => match held {
                Some(HeldFrame::Face(face)) => {
                    Repicked::Seat(AssertedSeat::Face(face.face().clone()))
                }
                Some(HeldFrame::Datum(_, frame)) => Repicked::Frame(*frame),
                Some(HeldFrame::Defined(var)) => Repicked::Frame(var.id()),
                None => {
                    return Err(SeatError::NoFace {
                        role: FaceRole::DrawnOn,
                    });
                }
            },
            Repicking::Edges(tool) => Repicked::Entities {
                target: tool.require_target()?,
                names: tool.selection(),
            },
            Repicking::Faces(tool) => Repicked::Entities {
                target: tool.require_target()?.node(),
                names: tool.faces(),
            },
            Repicking::Opening(tool) => Repicked::Opening {
                target: tool.faces.require_target()?.node(),
                open: tool.opens(),
            },
        })
    }
}

/// Whether two picks write one read. A set's entities are one set in
/// whatever order they were clicked.
fn same_read(one: &Repicked, other: &Repicked) -> bool {
    let set = |names: &[StableName]| -> std::collections::BTreeSet<StableName> {
        names.iter().cloned().collect()
    };
    match (one, other) {
        (
            Repicked::Entities { target, names },
            Repicked::Entities {
                target: on,
                names: others,
            },
        ) => target == on && set(names) == set(others),
        (
            Repicked::Opening { target, open },
            Repicked::Opening {
                target: on,
                open: other,
            },
        ) => {
            let read = |open: &Option<Opening<OpenFaces<StableName>>>| {
                (open.as_ref()).map(|open| (set(&open.faces), open.mode))
            };
            target == on && read(open) == read(other)
        }
        _ => one == other,
    }
}

/// The one member of the family `family` that `reader` reads at the
/// indices `at`, as the body it is drawn as: the family's node, and the
/// index of the member's body there, a split's of the half read. `None` where `reader` is itself read once per
/// member and reads a different one in each.
pub(crate) fn drawn_member(
    doc: &Doc<ProfileProgram>,
    reader: RecipeNodeId,
    family: VarId,
    at: &[VarId],
) -> Option<crate::nodes::DrawnBody> {
    let shown = crate::world::shown_by(doc, reader, family, at)?;
    let crate::world::Covers::Only(bodies) = &shown.covers else {
        return None;
    };
    let mut bodies = bodies.iter();
    let (body, None) = (*bodies.next()?, bodies.next()) else {
        return None;
    };
    Some(crate::nodes::DrawnBody::new(shown.node, body))
}

/// A typed event of the re-pick tool the chrome renders: a pick it
/// dropped, or one it declined — the event of the holder that took it —
/// or the node it was opened on gone, which closes it.
#[derive(Debug)]
pub enum RepickEvent {
    /// The node whose read the tool re-picks is gone from the document:
    /// the tool closes ([`crate::tools::Tools::reconcile`]).
    NodeGone {
        /// The node, as the document last spoke it.
        node: SpokenNode,
        /// The slot the tool was open on.
        slot: pncad::document::OperandSlot,
    },
    /// A pick the slot door would refuse, declined at the pick in the
    /// door's own words: a datum that reads the node re-picked.
    Refused(Box<pncad::document::EditError>),
    /// A held body or profile left the document.
    Seat(SeatEvent),
    /// The held plane was dropped, or a variable that is no plane
    /// declined.
    Plane(PlaneEvent),
    /// The held face no longer resolves against the landed evaluation.
    FaceLost {
        /// The face's role.
        role: FaceRole,
        /// The face that was held, said as the panel line said it.
        face: HeldPick,
        /// The resolution machinery's own verdict.
        resolution: Box<pncad::select::Resolution>,
    },
    /// A pick that is no frame, at the frame a profile is drawn on: a
    /// node that is no datum, or a variable that is no `Frame`.
    NotAFrame(Mentioned),
    /// The held datum's frame is no longer in the document; the tool
    /// dropped it.
    FrameGone(Mentioned),
    /// The held edges' event.
    Blend(crate::blend::BlendEvent),
    /// The held faces' event.
    Faces(crate::facelist::FaceListEvent),
}

/// **What a declined pick was**, as a sentence mentions it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mentioned {
    /// A node.
    Node(SpokenNode),
    /// A variable.
    Var(SpokenVar),
}

impl Say for Mentioned {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Node(node) => say!(f, by.mention(node)),
            Self::Var(var) => say!(f, by.var(var)),
        }
    }
}

/// Each holder's own sentence.
impl Say for RepickEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::NodeGone { node, slot } => say!(
                f,
                by.mention(node),
                format_args!(
                    " is gone, so its {} has nothing to write: the tool closed",
                    slot.label()
                )
            ),
            Self::Refused(refusal) => refusal.say(f, by),
            Self::Seat(event) => event.say(f, by),
            Self::Plane(event) => event.say(f, by),
            Self::FaceLost { role, face, .. } => {
                crate::placement::pick_lost(f, role.name(), face, by)
            }
            Self::NotAFrame(picked) => {
                picked.say(f, by)?;
                f.write_str(" is no face or datum, so the profile is not drawn on it")
            }
            Self::FrameGone(Mentioned::Node(node)) => {
                crate::seats::pick_gone(f, FaceRole::DrawnOn.name(), by.mention(node))
            }
            Self::FrameGone(Mentioned::Var(var)) => {
                crate::seats::pick_gone(f, FaceRole::DrawnOn.name(), by.var(var))
            }
            Self::Blend(event) => event.say(f, by),
            Self::Faces(event) => event.say(f, by),
        }
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for RepickEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

/// **The bound shape row's choices** ([`BoundShape`]), in the row's
/// order, each with its label: from below, from above, at one value, or
/// a band, which only a clearance's bounds have
/// ([`shape_choices`]).
///
/// [`BoundShape`]: pncad::document::BoundShape
pub const BOUND_SHAPES: [(pncad::document::BoundShape, &str); 4] = {
    use pncad::document::BoundShape as S;
    [
        (S::AtLeast, "at least"),
        (S::AtMost, "at most"),
        (S::Equal, "exactly"),
        (S::Within, "between"),
    ]
};

/// **The shapes `claim` can take**, as the row offers them: every
/// shape for a clearance, and for a claim over a value every one but
/// the band. None for a release or a least draft.
pub fn shape_choices(
    claim: &pncad::document::Claim,
) -> &'static [(pncad::document::BoundShape, &'static str)] {
    match claim {
        pncad::document::Claim::Clearance { .. } => &BOUND_SHAPES,
        pncad::document::Claim::Value { .. } => &BOUND_SHAPES[..3],
        // Neither has a choice of bound.
        pncad::document::Claim::Releases { .. } | pncad::document::Claim::LeastDraft { .. } => &[],
    }
}

/// **A shape's label** ([`BOUND_SHAPES`]).
pub fn shape_label(shape: pncad::document::BoundShape) -> &'static str {
    BOUND_SHAPES
        .iter()
        .find(|(at, _)| *at == shape)
        .map_or_else(
            || unreachable!("every shape has a label"),
            |(_, label)| label,
        )
}

vocabulary! {
    /// **What an assertion measures** — the assertion form's choice of
    /// claim, in the form's order: a clearance, or the value of one of
    /// the kernel's measures ([`Self::verb`]).
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum AssertionMeasure {
        /// `clearance(a, b)`.
        #[default]
        Clearance,
        /// The signed `Gap(a, b)`.
        Gap,
        /// The `Distance(a, b)`.
        Distance,
        /// How far the second face's axis stands from the first's, beside
        /// the second ([`SeatMeasure::AxesApart`]).
        AxesApart,
        /// `solids(a)`, the count of a body's solids: `≥ 1` states that
        /// the body exists.
        Solids,
        /// That a body releases along a pull (`docs/DRAFT-DESIGN.md` DR6).
        Releases,
        /// The least draft that faces have against a pull.
        LeastDraft,
    }

    /// Every choice — the form's radio row.
    pub const ALL;
}

impl AssertionMeasure {
    /// **The kernel's measure this choice names**, `None` for a
    /// clearance and a claim about a mould, which are claims of their own
    /// and no measure's value.
    pub fn verb(self) -> Option<pncad::document::MeasureVerb> {
        use pncad::document::MeasureVerb as V;
        match self {
            Self::Clearance | Self::Releases | Self::LeastDraft => None,
            Self::Gap => Some(V::Gap),
            Self::Distance => Some(V::Distance),
            Self::AxesApart => Some(V::OffsetOfProjection),
            Self::Solids => Some(V::Solids),
        }
    }

    /// **Whether the choice is a claim about a mould**, which reads a pull
    /// and faces ([`crate::mouldtool::MouldSeats`]) and no seat of two.
    pub fn is_of_a_mould(self) -> bool {
        match self {
            Self::Releases | Self::LeastDraft => true,
            Self::Clearance | Self::Gap | Self::Distance | Self::AxesApart | Self::Solids => false,
        }
    }

    /// **Whether a seat of this choice reads a pick of `held`**: the
    /// kinds its measure admits, and for a clearance a body or a face.
    pub fn reads(self, held: AssertedKind) -> bool {
        use pncad::document::VarKind;
        let kind = match held {
            AssertedKind::Face => VarKind::Face,
            AssertedKind::Body => VarKind::Body,
            AssertedKind::Family => VarKind::Bodies,
            AssertedKind::Other => return false,
        };
        match self.verb() {
            // Both axes are read off the picked faces themselves.
            Some(_) if self == Self::AxesApart => kind == VarKind::Face,
            Some(verb) => verb.admits(0, kind),
            None if self.is_of_a_mould() => false,
            None => matches!(kind, VarKind::Body | VarKind::Face),
        }
    }

    /// **How many seats this choice reads**: one body for a count of
    /// solids, none for a claim about a mould, two for every other.
    pub fn seats(self) -> usize {
        match self {
            Self::Solids => 1,
            Self::Releases | Self::LeastDraft => 0,
            Self::Clearance | Self::Gap | Self::Distance | Self::AxesApart => 2,
        }
    }

    /// **The bound the form inserts**: contact (`0`, a length) for a
    /// clearance or a measure between two seats, and existence (`1`, a
    /// count) for a count of solids. Each is then a slot row of the
    /// assertion. A least draft's is `draft`, an angle, and a release has
    /// none: [`Self::claim`] drops what is given for it.
    pub fn at(self, contact: Formula, draft: Formula) -> Formula {
        match self {
            Self::Solids => Formula::count(1),
            Self::LeastDraft => draft,
            Self::Clearance | Self::Gap | Self::Distance | Self::AxesApart | Self::Releases => {
                contact
            }
        }
    }

    /// The choice's word: the kernel's name for its measure, and what the
    /// form's two faces are read as where that is not the faces.
    pub fn label(self) -> &'static str {
        match self {
            Self::Releases => "releases",
            Self::LeastDraft => "least draft",
            Self::AxesApart => "offset of axes",
            Self::Clearance | Self::Gap | Self::Distance | Self::Solids => self
                .verb()
                .map_or("clearance", pncad::document::MeasureVerb::verb),
        }
    }

    /// **What the choice measures and what a person would use it for**,
    /// in one sentence: its hover in the form's row.
    pub fn meaning(self) -> &'static str {
        match self {
            Self::Clearance => {
                "The shortest distance between two bodies or faces, checked all over them: \
                 for parts that must never come too close."
            }
            Self::Gap => {
                "The space between two faces, negative where it is filled by material: \
                 for the play in a fit, which reads 2 mm where a 2 mm wall reads -2 mm."
            }
            Self::Distance => {
                "How far apart two flat faces are, never negative, whatever is between them: \
                 for the thickness of a wall or the width of a slot."
            }
            Self::AxesApart => {
                "How far the axis of the second round face is from the axis of the first, \
                 measured beside the second: for the spacing of two holes or two pins."
            }
            Self::Solids => {
                "How many separate pieces a body is made of: \
                 for a part that must stay in one piece."
            }
            Self::Releases => {
                "Whether a mould in two halves can open along the pull, which it cannot where \
                 the part overhangs itself: for a part that is moulded or cast."
            }
            Self::LeastDraft => {
                "How far the picked faces lean from the pull where they lean the least: \
                 for walls that must slide out of a mould."
            }
        }
    }

    /// **The claim this choice writes**, its bound at `at` and related
    /// to it as `relation` relates: a clearance bounded so, a measure
    /// between the two seats, a count of the first seat's solids, or a
    /// claim about a mould, which no relation shapes.
    /// The insert writes contact (`0`), or existence for a count
    /// ([`Self::at`]); the bound is then a slot row of the assertion,
    /// and its shape the assertion's bound shape row.
    pub fn claim(self, relation: pncad::document::AssertionRelation, at: Formula) -> Asserting {
        use SeatMeasure as S;
        use pncad::document::{ClearanceBounds as B, PairMeasure as P};
        let between = |measure| AssertedClaim::Value {
            measure,
            relation,
            bound: at.clone(),
        };
        match self {
            Self::Clearance => Asserting::Between(AssertedClaim::Clearance(B::from_ends(
                relation.into(),
                |_| at.clone(),
            ))),
            Self::Gap => Asserting::Between(between(S::Cells(P::Gap))),
            Self::Distance => Asserting::Between(between(S::Cells(P::Distance))),
            Self::AxesApart => Asserting::Between(between(S::AxesApart)),
            Self::Solids => Asserting::Solids {
                relation,
                bound: at,
            },
            Self::Releases => Asserting::Releases,
            Self::LeastDraft => Asserting::LeastDraft { angle: at },
        }
    }
}

/// **What a value claim measures between its two seats**: one of the
/// kernel's measures of the two cells themselves, or how far apart their
/// axes stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeatMeasure {
    /// A measure of the two cells, in the seats' order.
    Cells(pncad::document::PairMeasure),
    /// The offset of the second seat's stretch of its own axis from the
    /// first seat's axis ([`pncad::document::MeasurePrimitive::axes_apart`]).
    /// The first is what the second is measured from, as a gap's is.
    AxesApart,
}

impl SeatMeasure {
    /// The primitive this measures `a` and `b` by.
    pub(crate) fn over(self, a: Operand, b: Operand) -> pncad::document::MeasurePrimitive<Operand> {
        match self {
            Self::Cells(measure) => measure.over(a, b),
            Self::AxesApart => pncad::document::MeasurePrimitive::axes_apart(b, a),
        }
    }
}

impl From<pncad::document::PairMeasure> for SeatMeasure {
    fn from(measure: pncad::document::PairMeasure) -> Self {
        Self::Cells(measure)
    }
}

/// **One seat of an assertion, as the tool holds it**: a
/// body (all of its faces), picked in the graph, or a face, picked in
/// the picture.
///
/// **Held where it is drawn, not where it is built.** A requirement
/// between two parts is about the parts as they stand, so a seat is
/// read where it is drawn, as every seated tool reads a pick
/// ([`Seats::pick`]); the commit door also reads a graph pick of a
/// construction on its world copy (`DocSession`'s `AddAssertion` arm).
///
/// That redirect is why the seat is not a [`Seats`]: for a construction
/// the world copies ONCE, a `Seats`-held body would land on the same
/// copy, but a construction copied several times names no one copy —
/// which part the author means is not in the pick — so the tool refuses
/// such a pick itself ([`AssertionEvent::SeveralCopies`]) and asks for
/// the copy in the picture, where `Seats` would seat the construction
/// and leave the insert door to refuse two seats in different spaces.
#[derive(Debug, Clone, PartialEq, Eq)]
enum AssertedPick {
    /// A node picked in the graph, as the document last spoke it, and
    /// what it is there: one body, a family of them, or neither.
    Body(SpokenNode, AssertedKind),
    /// A face, held as the mirror tool holds its plane.
    Face(HeldPick),
    /// A reference a check's finding carries, seated by the offer that
    /// leads to the tool ([`AssertionTool::led`]).
    Minted(pncad::document::QuietingRef),
}

/// **The assertion tool**: a claim's two seats, a body or a face each,
/// committing one [`SessionOp::AddAssertion`] with the claim the form
/// holds: a clearance, or a measure between the two.
///
/// A pick fills the first open seat; with both full it replaces the
/// second, the seats' pick rule ([`Seats::pick`]). A face picked in the
/// picture seats that face, on the body the picture draws it on; a node
/// picked in the graph seats its body.
///
/// **The tool inserts at least** ([`Self::relation`]): how the claim
/// bounds is the assertion's own row once it is inserted, and only a
/// finding's lead says otherwise ([`Self::led`]).
///
/// **A claim about a mould has seats of its own**, a pull and faces
/// ([`crate::mouldtool`]), and the picks go to those while the form asks
/// for one ([`Self::asks`]). Both sets stay held when the form's choice
/// moves from one to the other.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssertionTool {
    picks: [Option<AssertedPick>; 2],
    relation: pncad::document::AssertionRelation,
    mould: crate::mouldtool::MouldSeats,
    /// Whether the form asks for a claim about a mould.
    of_a_mould: bool,
}

impl Default for AssertionTool {
    fn default() -> Self {
        Self::new()
    }
}

/// **What `node` is as an assertion's body seat reads it**
/// ([`crate::session::as_body`]).
fn node_kind(doc: &Doc<ProfileProgram>, node: RecipeNodeId) -> AssertedKind {
    use crate::session::{NodeKindWanted as K, admits_read, as_body};
    let read = as_body(doc, Operand::Node(node));
    if admits_read(doc, &read, K::Body) {
        AssertedKind::Body
    } else if admits_read(doc, &read, K::Instances) {
        AssertedKind::Family
    } else {
        AssertedKind::Other
    }
}

/// **Seat `i`'s role**, as a body and as a face: the first seat, then
/// the second.
fn asserted(i: usize) -> (Seat, FaceRole) {
    if i == 0 {
        (Seat::AssertedFirst, FaceRole::AssertedFirst)
    } else {
        (Seat::AssertedSecond, FaceRole::AssertedSecond)
    }
}

impl AssertionTool {
    /// A tool holding nothing, inserting at least.
    pub fn new() -> Self {
        Self {
            picks: [None, None],
            relation: pncad::document::AssertionRelation::AtLeast,
            mould: crate::mouldtool::MouldSeats::default(),
            of_a_mould: false,
        }
    }

    /// **Take the picks the form's choice reads from here on**: `measure`'s
    /// two seats, or the pull and the faces of a claim about a mould. A
    /// face already in the first seat is the pull of a mould that holds
    /// nothing, as the first face picked for one is, and a curved one is no
    /// more taken than it is when picked. `eval` is the landed evaluation.
    pub fn asks(
        &mut self,
        doc: &Doc<ProfileProgram>,
        measure: AssertionMeasure,
        eval: Option<&Evaluation<f64>>,
    ) {
        self.mould
            .claims_a_body(measure == AssertionMeasure::Releases);
        let turned = measure.is_of_a_mould() && !self.of_a_mould;
        self.of_a_mould = measure.is_of_a_mould();
        if turned
            && self.mould.is_empty()
            && let Some(face) = self.face(0).cloned()
        {
            // An empty seat takes a flat face and has nothing to say of it.
            // A curved one stays where it was picked.
            let _ = self.mould.feed(doc, &Selection::Face(face), eval);
        }
    }

    /// The seats of a claim about a mould, while the form asks for one.
    pub fn mould(&self) -> Option<&crate::mouldtool::MouldSeats> {
        self.of_a_mould.then_some(&self.mould)
    }

    /// [`Self::mould`], to feed.
    pub(crate) fn mould_mut(&mut self) -> Option<&mut crate::mouldtool::MouldSeats> {
        self.of_a_mould.then_some(&mut self.mould)
    }

    /// **The tool a finding's opposed pair leads to**
    /// ([`crate::recourse::Lead::AssertGap`]): its two references
    /// seated, outer then inner, as the kernel minted them for the
    /// `Gap` that would quiet the overlap, which bounds it from above.
    /// The bound's value is the person's.
    pub fn led(pair: &pncad::document::OpposedPair) -> Self {
        let [outer, inner] = pair.references.clone();
        Self {
            picks: [
                Some(AssertedPick::Minted(outer)),
                Some(AssertedPick::Minted(inner)),
            ],
            relation: pncad::document::AssertionRelation::AtMost,
            ..Self::new()
        }
    }

    /// **How the inserted claim relates its measure to its bound**: at
    /// least, or at most where a finding's lead opened the tool.
    pub fn relation(&self) -> pncad::document::AssertionRelation {
        self.relation
    }

    /// The seat the next pick lands in.
    fn next(&self) -> usize {
        usize::from(self.picks[0].is_some())
    }

    /// **Feed one node pick**: its body, in the next seat — or, for a
    /// body the world draws more than once, the refusal that names no
    /// one copy ([`AssertionEvent::SeveralCopies`]), the seat untouched.
    #[must_use = "a declined pick is only reported if its notice is shown"]
    pub fn seat_body(
        &mut self,
        doc: &Doc<ProfileProgram>,
        node: RecipeNodeId,
    ) -> Option<AssertionEvent> {
        let copies = crate::world::world_copies_of_read(doc, &Operand::Node(node)).len();
        if copies > 1 {
            return Some(AssertionEvent::SeveralCopies {
                node: doc.spoken(node),
                copies,
            });
        }
        let i = self.next();
        self.picks[i] = Some(AssertedPick::Body(doc.spoken(node), node_kind(doc, node)));
        None
    }

    /// **Feed one face pick**: the face, in the next seat.
    pub fn seat_face(&mut self, doc: &Doc<ProfileProgram>, face: FaceSelection) {
        let i = self.next();
        self.picks[i] = Some(AssertedPick::Face(HeldPick::new(doc, face)));
    }

    /// Drop the first pick on `node`, a second taking its seat. Answers
    /// whether one was.
    pub(crate) fn drop_pick(&mut self, node: RecipeNodeId) -> bool {
        let at = (0..self.picks.len()).find(|&i| {
            self.body(i) == Some(node) || self.face(i).is_some_and(|face| face.node == node)
        });
        if let Some(at) = at {
            self.picks[at] = None;
            if at == 0 {
                self.picks.swap(0, 1);
            }
        }
        at.is_some()
    }

    /// The face seat `i` holds, if it holds one.
    pub fn face(&self, i: usize) -> Option<&FaceSelection> {
        match self.picks.get(i)? {
            Some(AssertedPick::Face(held)) => Some(held.face()),
            Some(AssertedPick::Body(..) | AssertedPick::Minted(_)) | None => None,
        }
    }

    /// The node seat `i` holds as a body, if it holds one.
    pub fn body(&self, i: usize) -> Option<RecipeNodeId> {
        match self.picks.get(i)? {
            Some(AssertedPick::Body(node, _)) => Some(node.id()),
            Some(AssertedPick::Face(_) | AssertedPick::Minted(_)) | None => None,
        }
    }

    /// Empty both seats, and insert at least again: a lead's at most
    /// belonged to the seats it led to.
    pub fn clear(&mut self) {
        *self = Self::new();
    }

    /// **At least again once no seat is held**: a lead's relation is
    /// its seats', and the form has no row to change it by.
    fn settle(&mut self) {
        if self.picks.iter().all(Option::is_none) {
            self.relation = Self::new().relation;
        }
    }

    /// **The body seats' survival step** ([`crate::seats`]): a seat
    /// whose node the document no longer holds is dropped, said by the
    /// last label it had. A minted seat whose read the document no
    /// longer holds is dropped with it: the finding it came from is
    /// gone.
    pub fn reconcile(&mut self, doc: &Doc<ProfileProgram>) -> Vec<SeatEvent> {
        let mut events = Vec::new();
        for pick in &mut self.picks {
            if let Some(AssertedPick::Minted(reference)) = pick
                && doc.var(reference.read()).is_none()
            {
                *pick = None;
            }
        }
        for (i, pick) in self.picks.iter_mut().enumerate() {
            let (seat, _) = asserted(i);
            if let Some(AssertedPick::Body(node, _)) = pick
                && doc.node(node.id()).is_none()
                && let Some(AssertedPick::Body(node, _)) = pick.take()
            {
                events.push(SeatEvent::PickLost { seat, node });
            }
        }
        self.settle();
        events
    }

    /// **The face seats' survival step**: each held face re-read
    /// against the landed pair, and dropped when it no longer resolves
    /// — the mirror tool's plane's rule.
    pub fn reconcile_faces(
        &mut self,
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
    ) -> Vec<AssertionEvent> {
        let mut events = Vec::new();
        for (i, pick) in self.picks.iter_mut().enumerate() {
            let (_, role) = asserted(i);
            let Some(AssertedPick::Face(held)) = pick else {
                continue;
            };
            let Some(resolution) = lost_face(doc, eval, held) else {
                continue;
            };
            let Some(AssertedPick::Face(face)) = pick.take() else {
                unreachable!("the seat was just read as a face")
            };
            events.push(AssertionEvent::FaceLost {
                role,
                face,
                resolution,
            });
        }
        self.settle();
        events
    }

    /// **The survival step of a mould's seats**
    /// ([`crate::mouldtool::MouldSeats::reconcile`]), asked for or not.
    pub fn reconcile_mould(
        &mut self,
        doc: &Doc<ProfileProgram>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    ) -> Vec<AssertionEvent> {
        (self.mould.reconcile(doc, landed).into_iter())
            .map(AssertionEvent::Mould)
            .collect()
    }

    /// The held picks spoken again from `doc` ([`Seats::respeak`]), and
    /// a node still held there taken as what it is now.
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        for pick in self.picks.iter_mut().flatten() {
            match pick {
                AssertedPick::Body(node, kind) => {
                    *node = node.respoken(doc);
                    if doc.node(node.id()).is_some() {
                        *kind = node_kind(doc, node.id());
                    }
                }
                AssertedPick::Face(held) => *held = held.respoken(doc),
                AssertedPick::Minted(_) => {}
            }
        }
        self.mould.respeak(doc);
    }

    /// **The faces the tool holds** ([`crate::session::Holds`]).
    pub(crate) fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        self.picks
            .iter_mut()
            .filter_map(|pick| match pick {
                Some(AssertedPick::Face(held)) => Some(crate::session::select::Held::One(held)),
                Some(AssertedPick::Body(..) | AssertedPick::Minted(_)) | None => None,
            })
            .chain(self.mould.held())
            .collect()
    }

    /// **The panel's held-picks line**: each seat said by `by` — a body
    /// as a seat says its node, a face as the chrome says a held pick.
    pub fn line(&self, by: Speaker<'_>) -> Sentence {
        picks_line(self.seated(by))
    }

    /// The line's items.
    pub(crate) fn seated(&self, by: Speaker<'_>) -> Vec<Seated> {
        if let Some(mould) = self.mould() {
            return mould.seated(by);
        }
        let said = |i: usize| match &self.picks[i] {
            Some(AssertedPick::Body(node, _)) => {
                Some(pick_said(by, node, &Port::ALONE, asserted(i).0))
            }
            Some(AssertedPick::Face(held)) => Some(Said(held, by).sentence()),
            Some(AssertedPick::Minted(reference)) => Some(minted_said(reference, by)),
            None => None,
        };
        (0..2)
            .map(|i| (asserted(i).1.name().to_owned(), said(i)))
            .collect()
    }

    /// **The two faces the seats hold**, as one pair ([`face_pair`]);
    /// `None` unless both hold one.
    pub(crate) fn faces(&self, doc: &Doc<ProfileProgram>) -> Option<FacePair> {
        let face = |pick: &Option<AssertedPick>| match pick.as_ref()? {
            AssertedPick::Face(held) => {
                let face = held.face();
                let body = crate::nodes::DrawnBody::new(face.node, face.body);
                Some((FaceOn::Drawn(body), face.name.clone()))
            }
            // Off a finding, which reads faces and no pose of one.
            AssertedPick::Minted(reference) if reference.pose().is_none() => {
                Some((FaceOn::Read(reference.read()), reference.name()?.clone()))
            }
            AssertedPick::Minted(_) | AssertedPick::Body(..) => None,
        };
        let [a, b] = &self.picks;
        face_pair(doc, [face(a)?, face(b)?])
    }

    /// **Why `measure` is not taken over the seats as picked**, `reads`
    /// being what the kernel reads over their faces
    /// ([`crate::session::DocSession::pair_reads`]): a pick of the wrong
    /// kind ([`Self::unread`]), then a pair the measure refuses, or one
    /// the picture does not answer for yet. The form greys the choice and
    /// withholds the commit over the one answer.
    pub fn unmeasured(&self, measure: AssertionMeasure, reads: &PairReads) -> Option<Unmeasured> {
        if let Some(kind) = self.unread(measure) {
            return Some(Unmeasured::Kind(kind));
        }
        match (measure, reads) {
            (
                AssertionMeasure::Clearance
                | AssertionMeasure::Solids
                | AssertionMeasure::Releases
                | AssertionMeasure::LeastDraft,
                _,
            )
            | (_, PairReads::Unasked) => None,
            (_, PairReads::Waits(waits)) => Some(Unmeasured::Waits(*waits)),
            (_, PairReads::Read(read)) => read
                .refused(measure)
                .map(|why| Unmeasured::Refused(why.to_owned())),
        }
    }

    /// **Why the seats as picked cannot be measured by `measure`**, if
    /// they cannot: the first seat it reads that holds a pick of the
    /// wrong kind. An empty seat rules nothing out. The form greys the
    /// choice over it ([`Self::unmeasured`]), and [`Self::op`] refuses the
    /// commit over it, so a person reads one reason at both.
    pub fn unread(&self, measure: AssertionMeasure) -> Option<SeatError> {
        (0..measure.seats()).find_map(|i| {
            let held = match self.picks[i].as_ref()? {
                AssertedPick::Body(_, kind) => *kind,
                // A finding's pair is of faces, or of the planes they
                // lie in, and never a body.
                AssertedPick::Face(_) | AssertedPick::Minted(_) => AssertedKind::Face,
            };
            (!measure.reads(held)).then_some(SeatError::Unread {
                seat: asserted(i).0,
                measure,
                held,
            })
        })
    }

    /// **The one committed edit**: `claim` between the two seats, or a
    /// count of solids over the first ([`SessionOp::AssertSolids`]).
    /// A count reads the first seat alone: a second seat still held,
    /// picked before the form chose a count, is not read, and stays
    /// held for a measure between two seats chosen again.
    ///
    /// # Errors
    ///
    /// [`SeatError::Unread`] of a pick the claim's measure cannot read
    /// ([`Self::unread`]), then [`SeatError::Empty`] naming the first
    /// seat still open that the claim reads. A claim about a mould refuses
    /// as its own seats do ([`crate::mouldtool::MouldSeats::op`]).
    pub fn op(&self, claim: impl Into<Asserting>) -> Result<SessionOp, SeatError> {
        self.op_over(claim, None)
    }

    /// [`Self::op`], `eval` being the landed evaluation, which says whether
    /// a pull's face is flat.
    ///
    /// # Errors
    ///
    /// [`Self::op`]'s, and a pull's face that is curved.
    pub fn op_over(
        &self,
        claim: impl Into<Asserting>,
        eval: Option<&Evaluation<f64>>,
    ) -> Result<SessionOp, SeatError> {
        let claim = claim.into();
        if let Some(unread) = claim.measure().and_then(|measure| self.unread(measure)) {
            return Err(unread);
        }
        let seat = |i: usize| match &self.picks[i] {
            Some(AssertedPick::Body(node, _)) => Ok(AssertedSeat::Body(Operand::Node(node.id()))),
            Some(AssertedPick::Face(held)) => Ok(AssertedSeat::Face(held.face().clone())),
            Some(AssertedPick::Minted(reference)) => Ok(AssertedSeat::Minted(reference.clone())),
            None => Err(SeatError::Empty {
                seat: asserted(i).0,
            }),
        };
        Ok(match claim {
            Asserting::Solids { relation, bound } => SessionOp::AssertSolids {
                of: seat(0)?,
                relation,
                bound,
            },
            Asserting::Between(claim) => SessionOp::AddAssertion {
                a: seat(0)?,
                b: seat(1)?,
                claim,
            },
            Asserting::Releases => self.mould.op(None, eval)?,
            Asserting::LeastDraft { angle } => self.mould.op(Some(angle), eval)?,
        })
    }
}

/// **Two faces a measure reads**, each the read that holds its body and
/// the face's name in that read's table: a member of a family is the
/// family's read and the family's name for the face ([`face_pair`]).
pub type FacePair = [(VarId, pncad::prelude::StableName); 2];

/// **What a face is on**, before it is one of a [`FacePair`].
pub(crate) enum FaceOn {
    /// A drawn body, as a pick names it: its place among a family's
    /// members too.
    Drawn(crate::nodes::DrawnBody),
    /// The one body a variable holds.
    Read(VarId),
}

/// **The pair two faces are**, the one spelling of it: a tool asks of the
/// faces it holds ([`AssertionTool::faces`]) and a committed measure of
/// the faces it reads ([`crate::session::read_faces`]), and the same two
/// faces are the same pair. `None` where a drawn body has no read, and
/// where the two are in two spaces, which a measure's two references are
/// not.
pub(crate) fn face_pair(
    doc: &Doc<ProfileProgram>,
    faces: [(FaceOn, pncad::prelude::StableName); 2],
) -> Option<FacePair> {
    let [a, b] = faces.map(|(on, name)| {
        let read = match on {
            FaceOn::Drawn(body) => doc.read_of_body(body.node(), body.body())?,
            FaceOn::Read(var) => var,
        };
        Some((read, name))
    });
    let (a, b) = (a?, b?);
    (doc.space_of(a.0)? == doc.space_of(b.0)?).then_some([a, b])
}

/// **What the measures of a pair of faces read**, asked of the kernel's own
/// doors ([`pncad::select::entity_measure`],
/// [`pncad::select::entity_axes_apart`]): the answer the measure's node
/// would have, before there is one.
#[derive(Debug, Clone, PartialEq)]
pub struct PairRead {
    /// The gap, first face to second.
    gap: Result<f64, String>,
    /// The distance.
    distance: Result<f64, String>,
    /// The offset of the second's axis from the first's.
    axes: Result<f64, String>,
    /// Whether the two look away from each other ([`look_away`]).
    away: bool,
}

impl PairRead {
    /// The measures over `pair`, bodies of one space, as `eval`
    /// answers them for `doc`; `None` where it does not hold both faces.
    pub(crate) fn of(
        doc: &Doc<ProfileProgram>,
        eval: &Evaluation<f64>,
        pair: &FacePair,
        tol: Tol,
    ) -> Option<Self> {
        let read = |measure| {
            let read = pair_measured(eval, measure, [&pair[0], &pair[1]], tol)?;
            Some(read.map_err(|kind| {
                let said = pncad::document::Said(&kind, Speaker::of(doc).within(eval)).sentence();
                crate::nodes::said_in(doc, &said)
            }))
        };
        Some(Self {
            gap: read(pncad::document::PairMeasure::Gap.into())?,
            distance: read(pncad::document::PairMeasure::Distance.into())?,
            axes: read(SeatMeasure::AxesApart)?,
            away: look_away(eval, pair, tol),
        })
    }

    /// The refusal `measure` meets over the pair, if it meets one.
    fn refused(&self, measure: AssertionMeasure) -> Option<&str> {
        let read = match measure {
            AssertionMeasure::Gap => &self.gap,
            AssertionMeasure::Distance => &self.distance,
            AssertionMeasure::AxesApart => &self.axes,
            // None is a closed form of two faces.
            AssertionMeasure::Clearance
            | AssertionMeasure::Solids
            | AssertionMeasure::Releases
            | AssertionMeasure::LeastDraft => return None,
        };
        read.as_ref().err().map(String::as_str)
    }
}

/// `measure` over `a` then `b` in `eval`: its number or the refusal its
/// node would fail with, `None` where a name does not read. No person
/// meets that `None`: a pick is of a face the landed run drew, and a face
/// that a later run lost leaves its seat as that run lands
/// ([`AssertionTool::reconcile_faces`]).
fn pair_measured(
    eval: &Evaluation<f64>,
    measure: SeatMeasure,
    [a, b]: [&(VarId, pncad::prelude::StableName); 2],
    tol: Tol,
) -> Option<Result<f64, pncad::document::NodeErrorKind>> {
    let at = |(read, name)| (pncad::select::At::Read(read), name);
    let (a, b) = (at((a.0, &a.1)), at((b.0, &b.1)));
    match measure {
        SeatMeasure::Cells(measure) => pncad::select::entity_measure(eval, measure, [a, b], tol),
        SeatMeasure::AxesApart => pncad::select::entity_axes_apart(eval, [b, a], tol),
    }
    .ok()
}

/// **Whether `pair` is two faces of one body that look away from each
/// other**, as the two outer sides of a block do, with a distance that is
/// their gap unsigned. Such a pair reads the same negative gap from
/// either side, and two that look the same way read it with its sign
/// turned ([`pncad::document::MeasurePrimitive::Gap`]). Nothing is asked
/// of what lies between them, material or air.
///
/// Two bodies that overlap also read a negative gap, and there the
/// number is the overlap. Two round faces have no distance.
pub(crate) fn look_away(eval: &Evaluation<f64>, pair: &FacePair, tol: Tol) -> bool {
    use pncad::document::PairMeasure as P;
    let [a, b] = pair;
    let member = |(read, name): &(VarId, pncad::prelude::StableName)| {
        pncad::select::member_entity(eval, *read, name).map(|(member, _)| member)
    };
    if a.0 != b.0 || member(a) != member(b) {
        return false;
    }
    let read =
        |measure: P, pair| pair_measured(eval, measure.into(), pair, tol).and_then(Result::ok);
    let (Some(gap), Some(back), Some(distance)) = (
        read(P::Gap, [a, b]),
        read(P::Gap, [b, a]),
        read(P::Distance, [a, b]),
    ) else {
        return false;
    };
    gap < -tol.eps() && back < -tol.eps() && (distance + gap).abs() <= tol.eps()
}

/// **Why a gap over two faces that look away from each other is negative,
/// and which measure to use instead**: said where the measure is chosen
/// and where the number is read ([`look_away`]).
pub const LOOK_AWAY: &str = "This gap is negative because the two faces look away from each other. \
     A distance says how far apart they are.";

/// **What a pair of faces' measures read, as the picture knows it**
/// ([`crate::session::DocSession::pair_reads`]).
#[derive(Debug, Clone, PartialEq)]
pub enum PairReads {
    /// Nothing to read, or nothing that answers: fewer than two faces
    /// held, two in different spaces, which the commit refuses, or a face
    /// the picture has no value for.
    Unasked,
    /// The run landed is of an earlier document, so whether the two can
    /// be measured is not known yet.
    Waits(crate::nodes::Waits),
    /// What each measure reads.
    Read(PairRead),
}

impl PairReads {
    /// **What a person choosing `gap` over two faces that look away from
    /// each other is told** ([`LOOK_AWAY`]); `None` for any other choice
    /// or pair.
    pub fn note(&self, measure: AssertionMeasure) -> Option<&'static str> {
        match self {
            Self::Read(read) if read.away && measure == AssertionMeasure::Gap => Some(LOOK_AWAY),
            Self::Read(_) | Self::Waits(_) | Self::Unasked => None,
        }
    }
}

/// **Why a measure is not offered over what the seats hold**
/// ([`AssertionTool::unmeasured`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unmeasured {
    /// A seat holds a pick of a kind the measure does not read.
    Kind(SeatError),
    /// The measure has no value over the two faces, in the words its node
    /// would fail with.
    Refused(String),
    /// Not known until the run lands: the choice stays open, and the
    /// commit waits.
    Waits(crate::nodes::Waits),
}

impl Unmeasured {
    /// Whether the choice is ruled out, and not only waited for.
    pub fn rules_out(&self) -> bool {
        match self {
            Self::Kind(_) | Self::Refused(_) => true,
            Self::Waits(_) => false,
        }
    }
}

impl core::fmt::Display for Unmeasured {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Kind(error) => error.fmt(f),
            Self::Refused(why) => f.write_str(why),
            Self::Waits(waits) => waits.fmt(f),
        }
    }
}

/// **What the assertion form commits** ([`AssertionMeasure::claim`]):
/// a claim between its two seats, or a count of its first seat's
/// solids, each the session op that reads that many seats.
#[derive(Debug, Clone, PartialEq)]
pub enum Asserting {
    /// A clearance or a measure between the two seats
    /// ([`SessionOp::AddAssertion`]).
    Between(AssertedClaim),
    /// `solids(first seat)` related to the bound
    /// ([`SessionOp::AssertSolids`]).
    Solids {
        /// How the count must relate to the bound.
        relation: pncad::document::AssertionRelation,
        /// The bound, a count.
        bound: Formula,
    },
    /// That a body releases ([`SessionOp::AssertMould`]).
    Releases,
    /// The least draft that faces have ([`SessionOp::AssertMould`]).
    LeastDraft {
        /// The angle asked.
        angle: Formula,
    },
}

impl Asserting {
    /// The form's choice this claim is of; `None` for a measure the
    /// form does not offer.
    fn measure(&self) -> Option<AssertionMeasure> {
        use pncad::document::PairMeasure as P;
        match self {
            Self::Solids { .. } => Some(AssertionMeasure::Solids),
            Self::Releases => Some(AssertionMeasure::Releases),
            Self::LeastDraft { .. } => Some(AssertionMeasure::LeastDraft),
            Self::Between(AssertedClaim::Clearance(_)) => Some(AssertionMeasure::Clearance),
            Self::Between(AssertedClaim::Value { measure, .. }) => match measure {
                SeatMeasure::AxesApart => Some(AssertionMeasure::AxesApart),
                SeatMeasure::Cells(P::Gap) => Some(AssertionMeasure::Gap),
                SeatMeasure::Cells(P::Distance) => Some(AssertionMeasure::Distance),
                SeatMeasure::Cells(P::Angle | P::Offset | P::MinDistance) => None,
            },
        }
    }
}

impl From<AssertedClaim> for Asserting {
    fn from(claim: AssertedClaim) -> Self {
        Self::Between(claim)
    }
}

/// A minted seat as the panel says it: its cell by its name, or the
/// variable as `by` reads it.
fn minted_said(reference: &pncad::document::QuietingRef, by: Speaker<'_>) -> Sentence {
    match reference.name() {
        Some(name) => pncad::document::sentence!(by.through(reference.read()).name(name)),
        None => by.read(reference.read()),
    }
}

/// A typed assertion-tool event the chrome renders: a face seat's drop.
/// A body seat's drop is a [`SeatEvent`].
#[derive(Debug)]
pub enum AssertionEvent {
    /// A held face no longer resolves against the landed evaluation;
    /// the tool dropped it and the seat is open.
    FaceLost {
        /// Which seat.
        role: FaceRole,
        /// The face that was held, by the last labels the tool kept.
        face: HeldPick,
        /// The resolution machinery's own verdict.
        resolution: Box<pncad::select::Resolution>,
    },
    /// A graph pick of a body the world draws more than once: the pick
    /// names no one copy, so the tool took nothing.
    SeveralCopies {
        /// The body picked.
        node: SpokenNode,
        /// How many world copies draw it.
        copies: usize,
    },
    /// An event of the seats of a claim about a mould.
    Mould(crate::mouldtool::MouldEvent),
}

/// A node `by` does not hold is said as the tool kept it.
impl Say for AssertionEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::FaceLost { role, face, .. } => {
                crate::placement::pick_lost(f, role.name(), face, by)
            }
            Self::SeveralCopies { node, copies } => {
                let held = HeldNodes::of_nodes(by.document(), [node.clone()]);
                say!(
                    f,
                    by.or_held(&held).node(node.id()),
                    format_args!(
                        " stands {} {copies} times, so it names no one part — pick a face of \
                         the copy you mean in the picture",
                        crate::spaces::IN_THE_WORLD
                    )
                )
            }
            Self::Mould(event) => event.say(f, by),
        }
    }
}

/// The sentence where no document is at hand: each node as the tool
/// kept it.
impl core::fmt::Display for AssertionEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::FaceLost { face, .. } => {
                crate::nodes::display_said(self, Speaker::held(face.said()), f)
            }
            Self::SeveralCopies { node, .. } => {
                let held = HeldNodes::of_nodes(None, [node.clone()]);
                crate::nodes::display_said(self, Speaker::held(&held), f)
            }
            // docless-speaker: admitted — a type's `Display`, as every tool event's: its spelling
            // with no document, which no pane paints
            Self::Mould(_) => crate::nodes::display_said(self, Speaker::TAG, f),
        }
    }
}

vocabulary! {
    /// **What a pattern's members come out as** — the pattern form's
    /// output choice (D10 `[repetition]`).
    ///
    /// A pattern is one placement whose values read an index: its copy
    /// is a family of members, which stay separate bodies, or which one
    /// union reading the family whole fuses into ONE body. The union's
    /// members are rigid images of one body, so it holds every pair its
    /// separation certificate separates apart unjudged, and judges the
    /// rest (DM4's pairwise pass): the choice is between two honest
    /// answers, not between a strict door and a lax one.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub enum PatternOutputChoice {
        /// N separate bodies, the family itself.
        #[default]
        Instances = "instances",
        /// ONE body, a union reading the family whole.
        Fused = "fused",
    }

    /// Both choices with their button labels — the chrome's radio row
    /// and a test that sweeps them.
    pub const ALL;
}

impl PatternOutputChoice {
    /// **What the choice makes and what a person would use it for**, in
    /// one sentence: its hover in the form's row.
    pub fn meaning(self) -> &'static str {
        match self {
            Self::Instances => {
                "Each copy stays a body of its own, to pick, place or cut with alone: \
                 for repeated parts, such as bolts."
            }
            Self::Fused => {
                "The copies are joined into one body, whose edges can be rounded where they \
                 meet: for repeated features of one part, such as ribs or teeth."
            }
        }
    }
}

/// **The pattern tool**: a body pick, committing one
/// [`SessionOp::AddPattern`] or one [`SessionOp::AddFusedPattern`] (a
/// family, or the union of one).
///
/// **One tool, two ops**: the output choice ([`PatternOutputChoice`])
/// picks which op each door mints, because everything the tool holds,
/// its one prototype seat, is the same either way.
///
/// **Two commit doors rather than one taking a rule value**: each rule
/// has values the other lacks. The chrome's rule choice picks the door,
/// and the panel hands it the defaults below; the pattern's rows edit
/// them afterwards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatternTool {
    seats: Seats,
}

/// **How many copies a pattern inserts with**, either rule: a ring of
/// four at [`RING_STEP`] closes the circle. The index's count row edits
/// it afterwards.
pub const PATTERN_COUNT: i64 = 4;

/// **The spacing a row inserts with**: `clears` metres, the step that
/// clears the body ([`step_clear_of`]), rounded UP to one significant
/// figure in `unit` ([`crate::props::one_figure_length`]), so the copies
/// still clear and the row's slide reads a round number in the unit the
/// person works in (`60 mm` for a 51.8 mm step).
///
/// # Errors
///
/// [`RowSpacingFault::NotPositive`] for a step that is not a positive
/// finite length, and the literal door's refusal for a figure that is
/// not finite.
pub fn row_spacing(
    clears: f64,
    unit: pncad::quantity::LengthUnit,
) -> Result<Formula, RowSpacingFault> {
    if !(clears.is_finite() && clears > 0.0) {
        return Err(RowSpacingFault::NotPositive { clears });
    }
    crate::props::one_figure_length(clears, unit, crate::props::Rounding::Up)
        .map_err(RowSpacingFault::Dimension)
}

/// **Why a row has no default spacing** ([`row_spacing`]).
#[derive(Debug)]
pub enum RowSpacingFault {
    /// The step that clears the body is no positive finite length.
    NotPositive {
        /// The step, metres.
        clears: f64,
    },
    /// The literal door refused the figure.
    Dimension(pncad::document::DimensionError),
}

impl core::fmt::Display for RowSpacingFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotPositive { clears } => write!(
                f,
                "the step that clears the body is {clears} m, not a positive length to space a \
                 row by"
            ),
            Self::Dimension(error) => write!(f, "{error}"),
        }
    }
}

impl core::error::Error for RowSpacingFault {}

/// **The axis a ring inserts about**: the target's `z`.
pub const RING_ABOUT: pncad::document::TargetAxis = pncad::document::TargetAxis::Z;

/// **The angle a ring steps by**, radians: a quarter turn.
pub const RING_STEP: f64 = core::f64::consts::FRAC_PI_2;

// The ring a pattern inserts closes: its count of steps is one turn.
// period: angle — an angle by construction at f64, where Period::angle() would read the same τ
const _: () = assert!(PATTERN_COUNT as f64 * RING_STEP == core::f64::consts::TAU);

impl Default for PatternTool {
    fn default() -> Self {
        Self::new()
    }
}

impl PatternTool {
    /// A tool holding nothing.
    pub const fn new() -> Self {
        Self {
            seats: Seats::one(Seat::PatternBody),
        }
    }

    /// **The body read the seat holds**, what the panel measures the
    /// row's spacing off.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] with no body picked.
    pub fn read(&self) -> Result<Operand, SeatError> {
        self.seats.require_read(0)
    }

    /// The seats, roles and picks together — what the panel's line is
    /// composed from ([`crate::seats::seat_line`]).
    pub fn seats(&self) -> &Seats {
        &self.seats
    }

    /// The held body.
    pub fn input(&self) -> Option<RecipeNodeId> {
        self.seats.held(0)
    }

    /// Feed one node pick; `doc` routes it, and does not judge it. A
    /// pick on a copy seats the copy.
    pub fn pick(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) {
        self.seats.pick(doc, node);
    }

    /// [`Self::pick`] of the output `body` a viewport pick hit.
    pub fn pick_at(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: Option<u32>) {
        self.seats.pick_at(doc, node, body);
    }

    /// The half seat `i` reads, when it holds a split picked alone
    /// ([`Seats::choose_half`]).
    pub fn choose_half(&mut self, i: usize, half: SplitHalf) {
        self.seats.choose_half(i, half);
    }

    /// Empty the seat.
    pub fn clear(&mut self) {
        self.seats.clear();
    }

    /// The survival step ([`crate::seats`]).
    pub fn reconcile(&mut self, doc: &Doc<ProfileProgram>) -> Vec<SeatEvent> {
        self.seats.reconcile(doc)
    }

    /// The held picks spoken again from `doc` ([`Seats::respeak`]).
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        self.seats.respeak(doc);
    }

    /// **The one committed edit**, stepping `spacing` along
    /// `direction`.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] with no body picked. A count of zero is NOT
    /// judged here: it is the index's, and an index of no value is a
    /// family of no member.
    pub fn linear_op(
        &self,
        output: PatternOutputChoice,
        count: i64,
        direction: PatternDirection,
        spacing: Formula,
    ) -> Result<SessionOp, SeatError> {
        Ok(pattern_op(
            output,
            self.seats.require_read(0)?,
            count,
            PatternRuleSpec::Linear { direction, spacing },
        ))
    }

    /// **The one committed edit**, stepping `step` around `axis`.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] with no body picked.
    pub fn circular_op(
        &self,
        output: PatternOutputChoice,
        count: i64,
        axis: PatternDirection,
        step: Formula,
    ) -> Result<SessionOp, SeatError> {
        let input = self.seats.require_read(0)?;
        Ok(pattern_op(
            output,
            input,
            count,
            PatternRuleSpec::Circular { axis, step },
        ))
    }
}

/// Which op a filled pattern form commits — the output choice's one
/// consequence, spelled once so the two rule doors cannot disagree
/// about it.
fn pattern_op(
    output: PatternOutputChoice,
    input: Operand,
    count: i64,
    rule: PatternRuleSpec,
) -> SessionOp {
    match output {
        PatternOutputChoice::Instances => SessionOp::AddPattern { input, count, rule },
        PatternOutputChoice::Fused => SessionOp::AddFusedPattern { input, count, rule },
    }
}

/// **The names `doc` has free of `stem`, `stem1`, `stem2`, …**, in order.
fn free_names<'d>(
    doc: &'d Doc<ProfileProgram>,
    stem: &'static str,
) -> impl Iterator<Item = VarName> + 'd {
    core::iter::once(stem.to_owned())
        .chain((1..).map(move |n| format!("{stem}{n}")))
        .filter(|name| doc.var_named(name).is_none())
        .filter_map(|name| VarName::new(&name).ok())
}

/// **A fresh index name for `doc`**: `k`, else the first `k1`, `k2`,
/// … it does not name.
///
/// # Panics
///
/// Never: the names are infinitely many.
pub fn fresh_index(doc: &Doc<ProfileProgram>) -> VarName {
    free_names(doc, "k")
        .next()
        .unwrap_or_else(|| unreachable!("an unnamed index"))
}

/// **A binder over the keys of a family** (D10 `[repetition]`), of its own:
/// what a pattern of a pattern repeats in, `{i in 0..N, k in 0..M: …}`, so
/// that the family keeps its keys, and what reads it keeps what it read.
#[derive(Debug, Clone)]
pub struct KeyBinder {
    /// The edits that declare the indices, and name each count that was
    /// written out.
    pub edits: Vec<DocEdit<ProfileProgram>>,
    /// Its indices, one for each of the family's, outermost first.
    pub indices: Vec<VarName>,
    /// The name of the pattern's own index, which comes after them.
    pub next: VarName,
    /// The family's indices whose counts were written out, each with the
    /// variable that it and the new binder both read from now on.
    pub shared: Vec<(VarId, VarName)>,
}

impl KeyBinder {
    /// The binder over the keys of the family whose own binder's indices
    /// are `of`, outermost first; no index and no edit for none.
    ///
    /// # Errors
    ///
    /// A count that nests past the bound.
    pub fn family(
        doc: &Doc<ProfileProgram>,
        of: &[VarId],
    ) -> Result<Self, pncad::document::DimensionError> {
        let never = || unreachable!("the free names never end");
        let read = |name: &VarName| Formula::named(name.clone(), Dimension::Count);
        let mut names = free_names(doc, "k");
        let mut counts = free_names(doc, "copies");
        let (mut edits, mut shared) = (Vec::new(), Vec::new());
        let mut own: Vec<(VarId, VarName)> = Vec::new();
        for &index in of {
            let held = doc.var(index).and_then(|var| var.def().index());
            let held = held.unwrap_or_else(|| unreachable!("a binder's {index:?} is an index"));
            let mut count = doc.written(&held.count);
            let mut reads = Vec::new();
            count.var_reads(&mut reads);
            if reads.is_empty() {
                let name = counts.next().unwrap_or_else(never);
                // A number is the variable's value; anything else that was
                // typed is its definition, as it was typed.
                let def = match count.as_integer() {
                    Some(value) => VarDecl::Free(FreeVar::Count { value }),
                    None => VarDecl::defined(count),
                };
                count = read(&name);
                edits.push(DocEdit::DeclareVar {
                    name: name.clone(),
                    def,
                });
                edits.extend(crate::props::index_count_edit(doc, index, count.clone()));
                shared.push((index, name));
            }
            let count = count.substitute_vars(&mut |held| {
                let mine = own.iter().find(|(theirs, _)| *theirs == held.var);
                mine.map(|(_, name)| read(name))
            })?;
            let name = names.next().unwrap_or_else(never);
            let after = own.last().map(|(_, name)| name);
            edits.push(pncad::pattern::index_decl(name.clone(), count, after));
            own.push((index, name));
        }
        Ok(Self {
            edits,
            indices: own.into_iter().map(|(_, name)| name).collect(),
            next: names.next().unwrap_or_else(never),
            shared,
        })
    }

    /// **What the press does to the family's own counts**, said before it:
    /// `None` where it writes none.
    pub fn said(&self, doc: &Doc<ProfileProgram>) -> Option<String> {
        let each: Vec<String> = (self.shared.iter())
            .map(|(index, name)| {
                let index = crate::nodes::spelled_var(&doc.spoken_var(*index));
                format!(
                    "The count of {index} becomes the variable {name}, which both patterns read."
                )
            })
            .collect();
        (!each.is_empty()).then(|| each.join(" "))
    }
}

/// **The part tool**: one pick of a family, committing one
/// [`SessionOp::AddPart`] of one of its members. A split's halves need
/// no tool: each is an output of the split, which a body seat reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartTool {
    seats: Seats,
}

impl Default for PartTool {
    fn default() -> Self {
        Self::new()
    }
}

impl PartTool {
    /// A tool holding nothing.
    pub const fn new() -> Self {
        Self {
            seats: Seats::one(Seat::PartInstance),
        }
    }

    /// The seats, roles and picks together — what the panel's line is
    /// composed from ([`crate::seats::seat_line`]).
    pub fn seats(&self) -> &Seats {
        &self.seats
    }

    /// The held pattern, if one was picked.
    pub fn pattern(&self) -> Option<RecipeNodeId> {
        self.seats.held(0)
    }

    /// Feed one node pick; `doc` routes it, and does not judge it. A
    /// pick on a copy seats the copy.
    pub fn pick(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) {
        self.seats.pick(doc, node);
    }

    /// [`Self::pick`] of the output `body` a viewport pick hit.
    pub fn pick_at(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId, body: Option<u32>) {
        self.seats.pick_at(doc, node, body);
    }

    /// Empty the seat.
    pub fn clear(&mut self) {
        self.seats.clear();
    }

    /// The survival step ([`crate::seats`]).
    pub fn reconcile(&mut self, doc: &Doc<ProfileProgram>) -> Vec<SeatEvent> {
        self.seats.reconcile(doc)
    }

    /// The held picks spoken again from `doc` ([`Seats::respeak`]).
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        self.seats.respeak(doc);
    }

    /// **The one committed edit**, reading one member of a family.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] until a family is picked. An index outside
    /// the family's members is NOT judged here: it is a fact about the
    /// family's VALUE, and one past the end refuses typed at evaluation
    /// on the reader's own badge (`NodeErrorKind::MemberOutOfRange`).
    pub fn instance_op(&self, index: i64) -> Result<SessionOp, SeatError> {
        Ok(SessionOp::AddPart {
            of: self.seats.require(0)?,
            select: PartSelectSpec::Instance(index),
        })
    }
}

/// **The axis a step clear goes along by default**: the `x` of the
/// space the body is in. A pattern's row inserts along it, spaced by the
/// step that clears the body ([`step_clear_of`]), so the copies clear,
/// and an inserted part is drawn clear of what is drawn along it
/// ([`crate::pickindex::clear_of_drawn`]).
pub const STEP_ALONG: pncad::document::TargetAxis = pncad::document::TargetAxis::X;

/// [`STEP_ALONG`] as components, unnormalized as every direction slot
/// in this vocabulary is: what [`step_clear_of`] measures along.
pub const STEP_DIRECTION: [f64; 3] = match STEP_ALONG {
    pncad::document::TargetAxis::X => [1.0, 0.0, 0.0],
    pncad::document::TargetAxis::Y => [0.0, 1.0, 0.0],
    pncad::document::TargetAxis::Z => [0.0, 0.0, 1.0],
};

/// **How much clear space a step clear leaves AT LEAST**, as a fraction
/// of the stepped body's own width along [`STEP_DIRECTION`]: its near
/// side lands at least this far past the far side of what it clears,
/// and further for a body thin along the step ([`step_clear_of`] says
/// why).
///
/// A fraction rather than a length, so the gap scales with the part —
/// a millimetre gap beside a metre-long beam is invisible, and beside
/// a millimetre pin it is the whole view.
pub const STEP_GAP: f64 = 0.25;

/// The measuring tessellation's chord, as a fraction of the body's
/// FLOOR-mesh extent (`crate::scene::SCALE_PROBE_DELTA`'s mesh).
///
/// Fine enough that the conservative inflation it costs — twice the
/// chord, on the width — stays well under [`STEP_GAP`] for a body
/// about as wide along the step as it is across; coarse enough that
/// measuring a body is one cheap tessellation rather than a picture's
/// worth. For a body thin along the step the inflation is NOT small
/// against the width, and the step is longer than the gap alone would
/// make it ([`step_clear_of`]).
///
/// Public for [`crate::scene::SCALE_PROBE_DELTA`]'s reason: a row that
/// asserts a landed step against a body's closed form has to run the
/// rule at this number, and a literal copy in a suite goes stale
/// without the build noticing.
pub const MEASURE_CHORD: f64 = 1.0 / 64.0;

/// **Why the step that clears a body could not be measured** — every
/// way the landed body can fail to be one thing with a width.
#[derive(Debug)]
pub enum StepClearFault {
    /// There is no run of the current document to measure off: none has
    /// landed, or the one that has is of an earlier document. The landed
    /// value of an edited node is its value BEFORE the edit, so a step
    /// measured off it could be the old width.
    Waits(crate::nodes::Waits),
    /// The picture on screen — which answers the current document —
    /// holds no value for the input, and the input's standing, as the
    /// rows draw it ([`crate::nodes::standing_as_drawn`]), says
    /// why and where the repair is.
    ///
    /// Its `through` may be a mate, which is not the DAG ancestor
    /// `NodeStanding` documents
    /// (`work/wire/kernel-standing-names-a-cluster-refused-node-as-its-own-failure`).
    NoValue {
        /// The input's standing, as its row draws it.
        standing: NodeStanding,
        /// The nodes `standing` names, as the landed document held them
        /// ([`held_by`]).
        held: HeldNodes,
    },
    /// The input's VALUE is several bodies and no family of one each: a
    /// split read whole.
    ///
    /// The body seat refuses a read of several bodies by its kind, so
    /// this is the value's own answer behind it: the door asks the
    /// value, which is the evaluator's own question.
    NotOneBody {
        /// The node picked, as the landed document held it.
        input: crate::nodes::Named,
    },
    /// The input is ∅, the empty value: a body of no solids, with no
    /// material to step a copy clear of.
    Empty {
        /// The node picked, as the landed document held it.
        input: crate::nodes::Named,
    },
    /// The input reads a split's half that holds no material: the
    /// split's plane misses the body on that side.
    EmptyHalf {
        /// The split, as the landed document held it.
        input: crate::nodes::Named,
        /// The half read.
        half: SplitHalf,
    },
    /// The measuring tessellation refused.
    Unmeasured {
        /// The node picked, as the landed document held it.
        input: crate::nodes::Named,
        /// The tessellator's own refusal.
        error: pncad::mesh::TessellateError,
    },
    /// The body's mesh has no extent to step by.
    NoExtent {
        /// The node picked, as the landed document held it.
        input: crate::nodes::Named,
    },
}

impl StepClearFault {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<pncad::geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Waits(waits) => core::fmt::Display::fmt(waits, f),
            Self::NoValue { standing, held } => write!(
                f,
                "there is no body to copy: {}",
                crate::nodes::said(&Said(standing, Speaker::held(held)).sentence())
            ),
            Self::NotOneBody { input } => write!(
                f,
                "{input}'s value is several bodies; a step clears ONE — project the one you \
                 mean first"
            ),
            Self::Empty { input } => write!(
                f,
                "{input} is the empty value, which holds no material to step a copy clear of"
            ),
            Self::EmptyHalf { input, half } => write!(
                f,
                "{input}'s {} half holds no material: its plane misses the body on that side",
                half.name()
            ),
            Self::Unmeasured { input, error } => write!(
                f,
                "{input}'s body could not be measured for the copy's step: {}",
                pncad::geom_brep::recourse::read_at(error, at)
            ),
            Self::NoExtent { input } => {
                write!(f, "{input}'s body has no width to step a copy by")
            }
        }
    }
}

pncad::geom_brep::ended_by_write!(StepClearFault);

impl core::error::Error for StepClearFault {}

/// **The step that clears a body**, or a family's members together: in metres along [`STEP_DIRECTION`],
/// the step that puts a copy's near side AT LEAST [`STEP_GAP`] of
/// the body's width past the body's far side — so the two never touch,
/// whatever the body's size. A pattern's row is spaced by it
/// ([`row_spacing`]).
///
/// **Read off `eval`, which the caller must hand in CURRENT** — an
/// evaluation of the document the step will be committed to. The
/// session door refuses [`StepClearFault::Waits`] before calling this; a stale evaluation
/// would hand back an edited node's OLD value, and nothing here could
/// tell.
///
/// **Conservative, and why.** The width is measured on a tessellation
/// at chord δ. The step needs every point of the exact surfaces to lie
/// within a known distance of the mesh, and `pncad::mesh`'s crate docs
/// state the promise the other way round — each triangle within δ of
/// the surface — with an honest bound of δ + ε (+ rounding), ε being
/// the kernel tolerance its boundary vertices sit within. The direction
/// this needs holds too, and rests on the same facts: the mesh vertices
/// lie on the surfaces (within ε), and each face kind's certificate
/// bounds the gap between the surface and the linear interpolant
/// through them over the triangle's own parameter cell, which runs both
/// ways, while the cells cover the face. So the true width is at most
/// the mesh's plus 2(δ + ε), and the step adds that before the gap;
/// rounding is left to the gap, which exceeds it by many orders.
///
/// **So the gap is a floor, not the step's exact share.** δ is
/// [`MEASURE_CHORD`] of the body's floor-mesh DIAGONAL, which sets the
/// scale before any width is known; for a body thin along
/// [`STEP_DIRECTION`] the 2(δ + ε) margin can be several times the
/// width, and the step is longer than a quarter-width past it. Never
/// shorter.
///
/// # Errors
///
/// [`StepClearFault::NoValue`], [`StepClearFault::NotOneBody`],
/// [`StepClearFault::Empty`], [`StepClearFault::EmptyHalf`],
/// [`StepClearFault::Unmeasured`], [`StepClearFault::NoExtent`].
pub fn step_clear_of(
    doc: &Doc<ProfileProgram>,
    eval: &Evaluation<f64>,
    input: &Operand,
    tol: Tol,
) -> Result<f64, StepClearFault> {
    // The session door's kind gate ran first and refused a read naming
    // no output.
    let (node, port) = crate::world::read_output(doc, input)
        .unwrap_or_else(|| unreachable!("a body read the session admitted names an output"));
    eval.built(node).map_err(|standing| {
        let standing = crate::nodes::standing_as_drawn(standing, eval);
        let held = held_by(&standing, doc);
        StepClearFault::NoValue { standing, held }
    })?;
    let spoken = || crate::nodes::Named::of(doc, node);
    let bodies = match eval
        .stand(node)
        .ok()
        .and_then(pncad::document::Stand::family)
    {
        Some(family) => {
            let mut bodies = Vec::new();
            for (_, member) in &family.members.members {
                match body_to_clear(member, port, spoken) {
                    Ok(body) => bodies.push(body),
                    // A member of no material is in nobody's way.
                    Err(StepClearFault::Empty { .. } | StepClearFault::EmptyHalf { .. }) => {}
                    Err(fault) => return Err(fault),
                }
            }
            bodies
        }
        // standing-read: admitted — `step_clear_of` reads the standing through `built` above, re-read
        // as drawn; a family is read just above, and this reads one value
        None => match eval.usable(node) {
            Ok(value) => vec![body_to_clear(value, port, spoken)?],
            Err(_) => return Err(StepClearFault::NotOneBody { input: spoken() }),
        },
    };
    if bodies.is_empty() {
        return Err(StepClearFault::Empty { input: spoken() });
    }
    let measured = |chord: f64| {
        let meshes = bodies.iter().map(|body| {
            pncad::mesh::tessellate(body.holding().at_f64(), chord, tol).map_err(|error| {
                StepClearFault::Unmeasured {
                    input: spoken(),
                    error,
                }
            })
        });
        meshes.collect::<Result<Vec<_>, _>>()
    };
    let points = |meshes: &Vec<pncad::mesh::Mesh>| {
        let points = meshes
            .iter()
            .flat_map(|mesh| mesh.positions.iter().copied());
        points.collect()
    };
    let no_extent = || StepClearFault::NoExtent { input: spoken() };
    let (meshes, chord) = measured_at_scale(measured, points)?.ok_or_else(no_extent)?;
    // The step is stated in the bodies' space. Each is measured in its own
    // frame, along that heading read into it, and stands where its origin
    // does along it in the first's.
    let direction = Vec3::from_array(STEP_DIRECTION);
    let first = bodies[0]
        .heading_in_own(direction)
        .map_err(|_| no_extent())?;
    let mut span: Option<(f64, f64)> = None;
    for (body, mesh) in bodies.iter().zip(&meshes) {
        let heading = body.heading_in_own(direction).map_err(|_| no_extent())?;
        let (lo, hi) = spread_along(&mesh.positions, heading.to_array()).ok_or_else(no_extent)?;
        let apart = bodies[0].relative(body).map_err(|_| no_extent())?;
        let at = apart.map_or(0.0, |map| {
            let origin = map.transform_point(pncad::geom_core::Point3::origin());
            Vec3::new(origin.x, origin.y, origin.z).dot(first)
        });
        let (from, to) = span.unwrap_or((lo + at, hi + at));
        span = Some((from.min(lo + at), to.max(hi + at)));
    }
    let width = span
        .map(|(lo, hi)| hi - lo)
        .filter(|w| w.is_finite() && *w > 0.0)
        .ok_or_else(no_extent)?;
    Ok(clearance(width, width, chord, tol))
}

/// The one body that `value`, read at `port`, holds for a step to clear.
fn body_to_clear(
    value: &pncad::document::NodeValue<f64>,
    port: Option<u8>,
    spoken: impl Fn() -> crate::nodes::Named,
) -> Result<&pncad::document::Framed<f64>, StepClearFault> {
    let body = match port {
        Some(port) => match value.payload.output_body(u32::from(port)) {
            Ok(body) => Some(body),
            Err(_) if value.payload.is_empty() => {
                return Err(StepClearFault::Empty { input: spoken() });
            }
            // A port the value holds no body at is a split's empty half.
            Err(_) => match (&value.payload, SplitHalf::of_output_body(u32::from(port))) {
                (pncad::document::ValuePayload::Split { .. }, Some(half)) => {
                    return Err(StepClearFault::EmptyHalf {
                        input: spoken(),
                        half,
                    });
                }
                _ => None,
            },
        },
        None if value.payload.is_empty() => {
            return Err(StepClearFault::Empty { input: spoken() });
        }
        None => value.payload.one_body().flatten(),
    };
    body.ok_or_else(|| StepClearFault::NotOneBody { input: spoken() })
}

/// **Something measured off meshes cut fine for its own size**: `at`
/// at [`crate::scene::SCALE_PROBE_DELTA`] reads its size — the diagonal
/// of the box around the probe's `points` — and `at` again at
/// [`MEASURE_CHORD`] of that size is the measure, answered with the
/// chord it was cut at. `Ok(None)` where the probe has no extent. The
/// one measurement the step that clears a body ([`step_clear_of`]) and
/// an inserted part's frame ([`crate::pickindex::clear_of_drawn`]) take.
///
/// # Errors
///
/// `at`'s.
pub fn measured_at_scale<M, E>(
    mut at: impl FnMut(f64) -> Result<M, E>,
    points: impl Fn(&M) -> Vec<pncad::geom_core::Point3<f64>>,
) -> Result<Option<(M, f64)>, E> {
    let probe = points(&at(crate::scene::SCALE_PROBE_DELTA)?);
    let scale = Vec3::from_array(
        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
            .map(|axis| width_along(&probe, axis).unwrap_or(0.0)),
    )
    .checked_nonzero_length();
    let Ok(scale) = scale else {
        return Ok(None);
    };
    let chord = scale * MEASURE_CHORD;
    Ok(Some((at(chord)?, chord)))
}

/// **How far to step a body whose near side is `span` behind the far
/// side of what it must clear**, measured off meshes at `chord`: `span`
/// widened by the meshes' sag on both sides, 2(δ + ε) — the true extent
/// is at most the mesh's plus that ([`step_clear_of`] carries the
/// argument) — then [`STEP_GAP`] of the stepped body's own `width`,
/// widened the same way, on top. A row's step clears its body
/// (`span` = `width`); an inserted part clears everything drawn
/// ([`crate::pickindex::clear_of_drawn`]).
pub fn clearance(span: f64, width: f64, chord: f64, tol: Tol) -> f64 {
    let sag = 2.0 * (chord + tol.eps());
    span + sag + (width + sag) * STEP_GAP
}

impl StepClearFault {
    /// This fault with its nodes spoken from `doc`, a later version of
    /// the document it was raised in
    /// ([`crate::session::Refusal::respoken`]).
    #[must_use]
    pub fn respoken(self, doc: &Doc<ProfileProgram>) -> Self {
        let again = |node: crate::nodes::Named| node.respoken(doc);
        match self {
            Self::NoValue { standing, held } => Self::NoValue {
                standing,
                held: held.respoken(doc),
            },
            Self::NotOneBody { input } => Self::NotOneBody {
                input: again(input),
            },
            Self::Empty { input } => Self::Empty {
                input: again(input),
            },
            Self::EmptyHalf { input, half } => Self::EmptyHalf {
                input: again(input),
                half,
            },
            Self::Unmeasured { input, error } => Self::Unmeasured {
                input: again(input),
                error,
            },
            Self::NoExtent { input } => Self::NoExtent {
                input: again(input),
            },
            Self::Waits(waits) => Self::Waits(waits),
        }
    }
}

/// How far `points` spread along `direction` ([`spread_along`]).
fn width_along(points: &[pncad::geom_core::Point3<f64>], direction: [f64; 3]) -> Option<f64> {
    spread_along(points, direction).map(|(lo, hi)| hi - lo)
}

/// The smallest and the largest projection of `points` on `direction`
/// (normalized here). `None` for no points or a zero direction.
fn spread_along(
    points: &[pncad::geom_core::Point3<f64>],
    direction: [f64; 3],
) -> Option<(f64, f64)> {
    let direction = Vec3::from_array(direction);
    let norm = direction.checked_nonzero_length().ok()?;
    let mut along = points
        .iter()
        .map(|p| Vec3::new(p.x, p.y, p.z).dot(direction) / norm);
    let first = along.next()?;
    Some(along.fold((first, first), |(lo, hi), r| (lo.min(r), hi.max(r))))
}

/// **One member of the family `of`, read alone** (D10 `[repetition]`):
/// a copy of `of[index]` standing in the family's space at the
/// identity, its index the STRUCTURAL count `Formula::count` mints — an
/// exact integer, the structural/continuous split being typed rather
/// than emergent (spec D3).
///
/// `None` for a family in no space. Whether the index suits the family
/// it reads is evaluation's question, asked of authored and hand-written
/// documents alike.
pub fn part_node(
    doc: &Doc<ProfileProgram>,
    of: RecipeNodeId,
    select: PartSelectSpec,
) -> Option<AuthoredNode> {
    let PartSelectSpec::Instance(index) = select;
    let target = doc.node_space(of)?;
    Some(Node::place(
        member_read(of, &[index]),
        Operand::Var(target),
        pncad::document::stand().bundle(),
    ))
}

/// The word for one of the kernel's operations, on its button and in a
/// combine's commit. A match, not a table, so an operation the kernel
/// adds has no word until this gives it one.
pub(crate) fn boolean_op_label(op: BooleanOp) -> &'static str {
    match op {
        BooleanOp::Union => "union",
        BooleanOp::Intersect => "intersect",
        BooleanOp::Subtract => "subtract",
    }
}

/// **What one of the kernel's operations does and what a person would
/// use it for**, in one sentence: its hover in the boolean form's row.
pub(crate) fn boolean_op_meaning(op: BooleanOp) -> &'static str {
    match op {
        BooleanOp::Union => "Joins the bodies into one: for adding material to a part.",
        BooleanOp::Intersect => {
            "Keeps only what the bodies share: for trimming one shape to the outline of another."
        }
        BooleanOp::Subtract => {
            "Takes the other bodies out of the first: for a hole, a slot or a pocket."
        }
    }
}

/// **A body a combine reads, as its control names it**: its node, the
/// member read where the read picks one (`Pattern 1[1]`), and the half
/// read of a split.
pub(crate) fn operand_said(
    doc: &Doc<ProfileProgram>,
    read: &pncad::document::BodyRead<Formula>,
) -> Sentence {
    let Some((node, port)) = crate::world::read_output(doc, &read.read) else {
        // A piece of a copy is no output, and is said as the read it is.
        return match &read.read {
            Operand::Var(var) if doc.var(*var).is_some() => {
                pncad::document::sentence!(Speaker::of(doc).read(*var))
            }
            _ => Sentence::from("a body"),
        };
    };
    // An index is an integer at every read a tool writes; the
    // per-member creation's own index names no one member.
    let at: Vec<i64> = read.at.iter().filter_map(Formula::as_integer).collect();
    let member = if at.is_empty() {
        String::new()
    } else {
        crate::seats::member_said(&at)
    };
    let half = port
        .filter(|_| matches!(doc.node(node), Some(Node::Split { .. })))
        .and_then(|port| pncad::select::SplitHalf::of_output_body(u32::from(port)))
        .map_or_else(String::new, |half| format!("the {} half of ", half.name()));
    pncad::document::sentence!(half, Speaker::of(doc).node(node), member)
}

/// **That a combine's operands are in several spaces**, each operand
/// named once: "Extrude 1 and Pattern 1 are in two spaces".
pub(crate) fn in_spaces(
    doc: &Doc<ProfileProgram>,
    operands: &[pncad::document::BodyRead<Formula>],
    spaces: usize,
) -> Sentence {
    let mut named: Vec<Sentence> = Vec::new();
    for operand in operands {
        let said = operand_said(doc, operand);
        if !named.contains(&said) {
            named.push(said);
        }
    }
    let last = named.pop();
    let mut said = Sentence::joined(named, ", ");
    if let Some(last) = last {
        said.append(" and ".into());
        said.append(last);
    }
    let count = crate::nodes::number_word(spaces);
    said.append(format!(" are in {count} spaces").into());
    said
}

/// **What a combine writes to bring its operands together, as the
/// control that presses it says it**: "Move Pattern 1 and place Extrude
/// 2 into the space of Extrude 1 and subtract", every relation named. `None`
/// where it writes none.
pub fn relating_words(
    doc: &Doc<ProfileProgram>,
    op: BooleanOp,
    relates: &[Relation],
) -> Option<String> {
    (!relates.is_empty()).then(|| into_words(doc, relates, boolean_op_label(op)))
}

/// **The relations `relates` writes, and then the act `then`, as one
/// control says them** ([`relating_words`]'s sentence, for every press
/// that may write a placement and then does something): `then` alone
/// where it writes none.
pub(crate) fn into_words(doc: &Doc<ProfileProgram>, relates: &[Relation], then: &str) -> String {
    let named = |body: &pncad::document::BodyRead<Formula>| {
        crate::nodes::said_in(doc, &operand_said(doc, body))
    };
    into_words_naming(doc, relates, then, &named)
}

/// [`into_words`], each body placed named by `named`.
pub(crate) fn into_words_naming(
    doc: &Doc<ProfileProgram>,
    relates: &[Relation],
    then: &str,
    named: &dyn Fn(&pncad::document::BodyRead<Formula>) -> String,
) -> String {
    let (mut moved, mut placed) = (Vec::new(), Vec::new());
    let mut home = None;
    for relation in relates {
        let into = match relation {
            Relation::Move { placement, into } => {
                moved.push(crate::nodes::name_of(doc, *placement));
                into
            }
            Relation::Place { body, into } => {
                placed.push(named(body));
                into
            }
        };
        home = Some(*into);
    }
    let acts = [("move", moved), ("place", placed)]
        .into_iter()
        .filter(|(_, named)| !named.is_empty())
        .map(|(verb, named)| format!("{verb} {}", listed(&named)))
        .collect::<Vec<_>>()
        .join(" and ");
    let mut words = home.map_or_else(
        || then.to_owned(),
        |home| {
            let home = crate::spaces::Stands::at(doc, home).name();
            format!("{acts} into {home} and {then}")
        },
    );
    if let Some(first) = words.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    words
}

/// `A`, `A and B`, `A, B and C`.
fn listed(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

/// **One member of the family `read` reads**, at the index values
/// `at`, each an exact `Count` literal (spec D3: an index is never a
/// continuous expression) — the one lowering of a picked member, the
/// part form's and a boolean seat's (`seats::Port::body_read`).
pub fn member_read(read: impl Into<Operand>, at: &[i64]) -> pncad::document::BodyRead<Formula> {
    pncad::document::BodyRead::indexed(read, at.iter().map(|&i| Formula::count(i)).collect())
}

/// **The loft tool**: the profiles a loft skins, in skin order,
/// committing one [`SessionOp::AddLoft`].
///
/// A pick appends a section, so the pick order IS the skin order (a
/// node picked twice is a section twice, which the loft's evaluation
/// judges). The tool routes picks and does not judge them: a pick that
/// is no profile, or loops that do not correspond, are the commit
/// door's and the evaluation's refusals, as the boolean tool leaves a
/// member's kind to its door.
///
/// **Each later section stands one step further along the first's own
/// `z`** ([`loft_step`] times its place), its station a single
/// slide the Properties slot rows then edit, and the v degree is 1,
/// which every count of sections admits. A station's SHAPE (which
/// moves, along which axes) is not edited here: only
/// `DocEdit::SetLoftSections` re-writes it.
///
/// **It holds the match too** ([`crate::loftmatch::MatchDraft`]), and is
/// opened on a loft there is to edit that ([`Self::of`]): the sections are
/// the loft's then, and a pick changes none of them.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LoftTool {
    sections: Vec<SpokenNode>,
    matching: crate::loftmatch::MatchDraft,
    /// The loft whose match is edited, and the match it had as the tool
    /// opened; `None` while one is made.
    of: Option<(SpokenNode, crate::loftmatch::MatchDraft)>,
}

/// **How far each later loft section stands from the one before it**,
/// along the first section's own `z`, as the loft tool commits it,
/// metres: a quarter ([`crate::sketch::SCALED_SHARE`]) of the sections'
/// `longest` side at one figure of `unit`, as deep as an extrude of it
/// is inserted, and [`crate::sketch::NOTHING_DRAWN`] where no side is to
/// hand.
pub fn loft_step(longest: Option<f64>, unit: pncad::quantity::LengthUnit) -> f64 {
    let step = longest.map_or(crate::sketch::NOTHING_DRAWN, |side| {
        crate::sketch::SCALED_SHARE * side
    });
    crate::props::one_figure(step, unit, crate::props::Rounding::Nearest)
}

impl LoftTool {
    /// **The tool that edits the match of `loft`**; `None` for a node that
    /// is no loft of profiles `doc` holds.
    #[must_use]
    pub fn of(doc: &Doc<ProfileProgram>, loft: RecipeNodeId) -> Option<Self> {
        let Node::Loft { first, then, .. } = doc.node(loft)? else {
            return None;
        };
        let sections = core::iter::once(first)
            .chain(then.iter().map(|section| &section.profile))
            .map(|&profile| Some(doc.spoken(doc.defined_by(profile)?.0)))
            .collect::<Option<_>>()?;
        let matching = crate::loftmatch::MatchDraft::of(doc, loft)?;
        Some(Self {
            sections,
            of: Some((doc.spoken(loft), matching.clone())),
            matching,
        })
    }

    /// **The tool as `doc` leaves it, where its loft changed under it**: the
    /// one opened on the loft again, or none for a loft that is gone.
    /// `None` where the loft is as it was, or one is being made.
    #[must_use]
    pub(crate) fn reopened(&self, doc: &Doc<ProfileProgram>) -> Option<Option<Self>> {
        let (_, was) = self.of.as_ref()?;
        let now = Self::of(doc, self.loft()?);
        let stands = now.as_ref().is_some_and(|now| {
            now.picks() == self.picks()
                && (now.of.as_ref()).is_some_and(|(_, now)| now.stated(None) == was.stated(None))
        });
        (!stands).then_some(now)
    }

    /// **What of the match a person made here, said for what closing the
    /// tool loses**: the struts of a loft being made, and that the match of
    /// one there is would be written otherwise.
    pub(crate) fn match_made(&self, by: Speaker<'_>) -> Option<(usize, Sentence)> {
        match &self.of {
            Some((loft, was)) => (was.stated(None) != self.matching.stated(None)).then(|| {
                (
                    1,
                    pncad::document::sentence!("the match of ", by.mention(loft)),
                )
            }),
            None => {
                let struts = self.matching.struts().len();
                let s = if struts == 1 { "" } else { "s" };
                (struts > 0).then(|| (struts, format!("{struts} strut{s}").into()))
            }
        }
    }

    /// The loft whose match is edited, where the tool is open on one.
    pub fn loft(&self) -> Option<RecipeNodeId> {
        self.of.as_ref().map(|(loft, _)| loft.id())
    }

    /// The match drafted.
    pub fn matching(&self) -> &crate::loftmatch::MatchDraft {
        &self.matching
    }

    /// The match drafted, to change it.
    pub fn matching_mut(&mut self) -> &mut crate::loftmatch::MatchDraft {
        &mut self.matching
    }

    /// Feed one node pick: the next section, in skin order. The sections
    /// of a loft there is stay as they are.
    pub fn pick(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) {
        if self.of.is_none() {
            self.sections.push(doc.spoken(node));
            self.matching.section_added();
        }
    }

    /// Drop the first section that is `node`. Answers whether one was.
    pub(crate) fn drop_pick(&mut self, node: RecipeNodeId) -> bool {
        let at = self.sections.iter().position(|held| held.id() == node);
        if let Some(at) = at {
            self.sections.remove(at);
            self.matching.section_dropped(at);
        }
        at.is_some()
    }

    /// The held sections' nodes, in skin order.
    pub fn picks(&self) -> Vec<RecipeNodeId> {
        self.sections.iter().map(SpokenNode::id).collect()
    }

    /// Drop every section, and the match of them.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// **The panel's held-picks line**: `section 1`, `section 2`, … in
    /// skin order, one more said open while fewer than two are held,
    /// each said by `by` as a seat says its pick.
    pub fn line(&self, by: Speaker<'_>) -> Sentence {
        picks_line(self.seated(by))
    }

    /// The line's items.
    pub(crate) fn seated(&self, by: Speaker<'_>) -> Vec<Seated> {
        (0..self.sections.len().max(2))
            .map(|i| {
                (
                    pncad::document::OperandSlot::Section(i).label(),
                    self.sections
                        .get(i)
                        .map(|node| pick_said(by, node, &Port::ALONE, Seat::LoftSection)),
                )
            })
            .collect()
    }

    /// The survival step ([`crate::seats`]): a section whose node left
    /// the document leaves the list, and the sections after it close up.
    pub fn reconcile(&mut self, doc: &Doc<ProfileProgram>) -> Vec<SeatEvent> {
        let mut gone = Vec::new();
        while let Some(at) = (self.sections.iter()).position(|node| doc.node(node.id()).is_none()) {
            gone.push(SeatEvent::PickLost {
                seat: Seat::LoftSection,
                node: self.sections.remove(at),
            });
            self.matching.section_dropped(at);
        }
        gone
    }

    /// The held sections spoken again from `doc` ([`Seats::respeak`]).
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        let of = self.of.as_mut().map(|(loft, _)| loft);
        for node in self.sections.iter_mut().chain(of) {
            *node = node.respoken(doc);
        }
    }

    /// **The sections the commit skins**: the first, and the later ones
    /// in skin order.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] naming [`Seat::LoftSection`] while none is
    /// held, and [`SeatError::OnlyOne`] while one is. Node kinds refuse
    /// at the session door.
    pub fn sections(&self) -> Result<(RecipeNodeId, Vec<RecipeNodeId>), SeatError> {
        let seat = Seat::LoftSection;
        match &self.sections[..] {
            [] => Err(SeatError::Empty { seat }),
            [_] => Err(SeatError::OnlyOne { seat }),
            [first, then @ ..] => Ok((first.id(), then.iter().map(SpokenNode::id).collect())),
        }
    }
}

/// **The loft the loft tool commits** ([`SessionOp::AddLoft`]): through
/// `first` and then `then` in skin order, each later section slid
/// [`loft_step`] further along the first's own `z` than the one before
/// (the sections' `longest` side, metres), written in `notation`'s length
/// unit, at v degree 1, matched by `matching`.
///
/// # Errors
///
/// The notation's [`pncad::document::DimensionError`] where it cannot
/// write a station.
pub fn loft_op(
    first: RecipeNodeId,
    then: &[RecipeNodeId],
    longest: Option<f64>,
    matching: pncad::document::LoftMatch<Formula>,
    notation: crate::props::Notation,
) -> Result<SessionOp, pncad::document::DimensionError> {
    use crate::props::WorkingNotation as _;
    let unit = notation.length.def();
    // Counted in the figure's own power of ten: a float times a place is
    // not the decimal a person would write.
    let step = unit.quotient(loft_step(longest, notation.length));
    #[allow(clippy::cast_possible_truncation)]
    let figure = libm::log10(step).floor() as i32;
    let then = then
        .iter()
        .zip(1_u32..)
        .map(|(&node, place)| {
            let by = crate::props::round_at(step * f64::from(place), figure);
            let by = notation.length_literal(crate::props::from_written(by, unit))?;
            Ok((
                node,
                vec![pncad::document::StationMove::Slide {
                    along: pncad::document::Axis3::Z,
                    by,
                }],
            ))
        })
        .collect::<Result<_, pncad::document::DimensionError>>()?;
    Ok(SessionOp::AddLoft {
        first,
        then,
        matching,
        v_degree: Formula::count(1),
    })
}

/// **The sweep tool**: a profile and the path it is carried along,
/// committing one [`SessionOp::AddSweep`].
///
/// Its two seats want nodes of two kinds, so [`Seats::pick`] routes each
/// pick to the one it can fill, and neither order is asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SweepTool {
    seats: Seats,
}

impl Default for SweepTool {
    fn default() -> Self {
        Self {
            seats: Seats::new([Seat::Profile, Seat::Path]),
        }
    }
}

impl SweepTool {
    /// Feed one node pick, to the seat whose kind it is.
    pub fn pick(&mut self, doc: &Doc<ProfileProgram>, node: RecipeNodeId) {
        self.seats.pick(doc, node);
    }

    /// The seats, roles and picks together.
    pub fn seats(&self) -> &Seats {
        &self.seats
    }

    /// The survival step ([`crate::seats`]).
    pub fn reconcile(&mut self, doc: &Doc<ProfileProgram>) -> Vec<SeatEvent> {
        self.seats.reconcile(doc)
    }

    /// The held picks spoken again from `doc` ([`Seats::respeak`]).
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        self.seats.respeak(doc);
    }

    /// **The one committed edit**, its path's left along `heading` in the
    /// profile's plane.
    ///
    /// # Errors
    ///
    /// [`SeatError::Empty`] naming the seat still open, the profile's
    /// first.
    pub fn op(&self, heading: Formula) -> Result<SessionOp, SeatError> {
        Ok(SessionOp::AddSweep {
            profile: self.seats.require(0)?,
            path: self.seats.require(1)?,
            heading,
        })
    }
}

#[cfg(test)]
mod look_away_tests {
    #![allow(clippy::expect_used)]

    use super::look_away;
    use crate::test_support::{inserted, inserted_and_evaluated, len_mm, tube_section};
    use pncad::document::{AuthoredNode, LoopProgram, Node, ProfileProgram};
    use pncad::prelude::{EntityKind, StableName};
    use pncad::select::{NamePat, Selector};

    /// The pairs of faces of `section` extruded that look away from each
    /// other, each pair once.
    fn away(section: AuthoredNode) -> Vec<[StableName; 2]> {
        let tol = pncad::tolerance::witness();
        let doc = pncad::document::Doc::empty_derived("away", tol);
        let (doc, profile) = inserted(&doc, section, tol);
        let extrude = Node::Extrude {
            profile: profile.into(),
            distance: len_mm(0.01),
            slide: pncad::document::straight(),
        };
        let (doc, eval, body) = inserted_and_evaluated(&doc, extrude, tol);
        let read = doc.read_of_body(body, 0).expect("one body");
        let faces = editor_core::test_support::selected(
            &eval,
            body,
            &Selector::of(NamePat::of_kind(EntityKind::Face)),
        );
        let mut away = Vec::new();
        for (i, a) in faces.iter().enumerate() {
            for b in &faces[i + 1..] {
                let pair = [(read, a.clone()), (read, b.clone())];
                if look_away(&eval, &pair, tol) {
                    away.push([a.clone(), b.clone()]);
                }
            }
        }
        away
    }

    /// **Five pairs of a stepped block's faces look away from each other**:
    /// its two caps, and in each direction of the section the outer face
    /// and each of the two across from it. The two sides of a step look
    /// the same way.
    ///
    /// Red at 7 where the two sides of a step are taken for such a pair.
    #[test]
    fn the_two_sides_of_a_step_do_not_look_away() {
        let corners = [
            (0.0, 0.0),
            (0.02, 0.0),
            (0.02, 0.005),
            (0.008, 0.005),
            (0.008, 0.02),
            (0.0, 0.02),
        ];
        let stepped = Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon(corners)
                    .expect("finite corners")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        });
        let away = away(stepped);
        assert_eq!(away.len(), 5, "{away:?}");
    }

    /// **A tube's two round faces are not pointed at a distance**, which
    /// reads between their axes: only its caps are.
    #[test]
    fn two_round_faces_are_not_pointed_at_a_distance() {
        let away = away(tube_section([0.0, 0.0]));
        assert_eq!(away.len(), 1, "{away:?}");
    }
}

#[cfg(test)]
mod split_half_tests {
    #![allow(clippy::expect_used)]

    use super::*;
    use crate::nodes::DrawnBody;

    /// A block split across its height, and the split.
    fn split_block(label: &str, tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId) {
        let (doc, block, _) = crate::test_support::boss_on_block(label, tol);
        let tool = editor_core::test_support::plane_on(
            &doc,
            block,
            [0.0, 0.0, 0.001],
            [0.0, 0.0, 1.0],
            tol,
        );
        crate::test_support::inserted(
            &doc,
            Node::Split {
                target: block.into(),
                tool,
            },
            tol,
        )
    }

    /// **A split tool fed one drawn half holds that half**, not the
    /// split with its half still to choose.
    #[test]
    fn a_split_tool_fed_a_drawn_half_holds_it() {
        let (doc, split) = split_block("split-fed-half", Tol::witness());
        for half in [SplitHalf::Above, SplitHalf::Below] {
            let mut tool = SplitTool::new();
            let drawn = DrawnBody::new(split, crate::world::half_body(0, half.port()));
            assert!(tool.feed(&doc, &Selection::Body(drawn)).is_none());
            assert!(!tool.seats().awaits_half(0), "{half:?} was clicked");
            assert_eq!(
                tool.seats().require_read(0),
                Ok(Operand::output(split, half.port()))
            );
        }
    }

    /// **A re-picked reference holding a split picked in the graph waits
    /// for its half**, says so, and reads the half chosen.
    #[test]
    fn a_repicked_reference_waits_for_a_splits_half() {
        let tol = Tol::witness();
        let (doc, split) = split_block("reference-half", tol);
        let slot = pncad::document::OperandSlot::Cleared(0);
        let mut tool = RepickTool {
            node: doc.spoken(split),
            slot,
            held: Repicking::of(slot).expect("a reference is re-picked"),
            followed: None,
            set_on: None,
            tol,
        };
        let Repicking::Reference { body, .. } = &mut tool.held else {
            unreachable!("a cleared slot is a reference")
        };
        body.pick(&doc, split);
        assert!(tool.awaits_half());
        assert_eq!(
            tool.pick(),
            Err(SeatError::HalfUnchosen {
                seat: Seat::Referenced
            })
        );
        tool.choose_half(SplitHalf::Below);
        assert!(!tool.awaits_half());
        assert_eq!(
            tool.pick(),
            Ok(Repicked::Seat(AssertedSeat::Body(Operand::output(
                split,
                SplitHalf::Below.port()
            ))))
        );
    }
}
