//! **The line a revolve turns about, picked in the picture**: the lines
//! a profile offers, which of them the kernel will turn it about, the
//! one under the cursor, and the modal tool that takes the click
//! ([`AxisTool`]).
//!
//! A profile's lines are its pieces and its x and y axes. A straight
//! piece is read as the line along it ([`Pose2Def::along`]), so the axis
//! follows the piece when the profile is edited; an axis as itself,
//! moved by nothing ([`Pose2Def::moved`]). An arc has no line along it,
//! and a side of a loop the profile holds of its face has none that an
//! axis can read: each is offered only to say so.
//!
//! **One tool makes a revolve and re-points one** ([`AxisTarget`]): the
//! click is the whole gesture either way, so the tool holds no pick and
//! has no commit button.
//!
//! **Which lines it can turn about is the kernel's answer**
//! ([`pncad::sweep::revolve_admits`]), asked of every line when the pick
//! opens, kept, and asked again when the profile's value or the angle is
//! another (`DocSession::axis_lines`). Asking classifies each piece of the
//! profile against the line and builds nothing, so all of a profile's
//! lines cost its pieces squared. Between an edit of the profile and its
//! run there is no answer, and nothing is on offer ([`same_drawing`]).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    Dimension, Doc, DrawnPiece, Formula, Node, NodeValue, OperandSlot, Pose2Def, ProfileProgram,
    RecipeNodeId, Say, SketchAxis, SlotId, Speaker, SpokenNode, ValuePayload,
};
use pncad::geom_core::{Point2, Point3, Tol, Vec2};
use pncad::select::ProfileEdgeRef;
use pncad::sweep::{Revolution, RevolveAxis, RevolveError};

use crate::camera::Camera;
use crate::input::ViewportSize;
use crate::nodes::Waits;
use crate::pickindex::EDGE_PICK_RADIUS_PX;
use crate::session::{Repicked, SessionOp};

/// **One line of a profile**, as a pick names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileLine {
    /// The line along a piece.
    Along(DrawnPiece),
    /// The profile's own axis.
    Axis(SketchAxis),
}

impl ProfileLine {
    /// The line as a revolve reads it.
    #[must_use]
    pub fn def(&self) -> Pose2Def<Formula> {
        match self {
            Self::Along(piece) => Pose2Def::along(piece.clone()),
            Self::Axis(axis) => Pose2Def::moved(
                *axis,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::zero(Dimension::Angle),
            ),
        }
    }

    /// **The line in words**, of `profile`: `along step 4 of Profile 1`,
    /// `the y axis of Profile 1`.
    #[must_use]
    pub fn said(&self, doc: &Doc<ProfileProgram>, profile: RecipeNodeId) -> String {
        match self {
            Self::Along(piece) => format!("along {}", piece_said(doc, piece, profile)),
            Self::Axis(axis) => format!(
                "the {} of {}",
                axis.label(),
                crate::nodes::name_of(doc, profile)
            ),
        }
    }
}

/// **A piece in words**: its step by the number the profile pane gives
/// it, with its loop where the profile has several, and the profile that
/// draws it; `profile` is the one said for a step no profile holds.
fn piece_said(doc: &Doc<ProfileProgram>, piece: &DrawnPiece, profile: RecipeNodeId) -> String {
    match piece_in(doc, piece) {
        Some((id, piece)) => format!("{piece} of {}", crate::nodes::name_of(doc, id)),
        None => format!(
            "a step that {} no longer has",
            crate::nodes::name_of(doc, profile)
        ),
    }
}

/// **The profile that draws `piece`, and the piece in words within it**
/// ([`piece_said`], the profile left to the caller); `None` for a step
/// that no profile holds.
pub(crate) fn piece_in(
    doc: &Doc<ProfileProgram>,
    piece: &DrawnPiece,
) -> Option<(RecipeNodeId, String)> {
    let (id, loop_, step) = doc.ids().into_iter().find_map(|id| {
        let Some(Node::Profile(program)) = doc.node(id) else {
            return None;
        };
        program.ids.iter().enumerate().find_map(|(loop_, steps)| {
            let step = steps.iter().position(|step| *step == piece.step)?;
            Some((id, (program.ids.len() > 1).then_some(loop_), step))
        })
    })?;
    let loop_ = loop_.map_or_else(String::new, |loop_| format!("loop {loop_} "));
    let step = format!("{loop_}step {step}");
    let piece_of = match piece.role {
        pncad::profile::PieceRole::Leg => step,
        role @ pncad::profile::PieceRole::Piece(_) => format!("{role} of {step}"),
        role => format!("the {role} of {step}"),
    };
    let values: Vec<String> = (piece.member.iter())
        .map(|(_, value)| value.to_string())
        .collect();
    let said = match values.as_slice() {
        [] => piece_of,
        [value] => format!("member {value}'s {piece_of}"),
        values => format!("member ({})'s {piece_of}", values.join(", ")),
    };
    Some((id, said))
}

/// **Why a profile cannot turn about one of its lines.**
#[derive(Clone, Debug, PartialEq)]
pub enum NoTurn {
    /// The piece is an arc.
    Arc,
    /// The profile is on both sides of the line.
    Crosses,
    /// The profile touches the line at a point, where a full turn would
    /// pinch.
    Pinches,
    /// Any other refusal of the kernel's.
    Kernel(Box<RevolveError>),
}

impl From<RevolveError> for NoTurn {
    fn from(refused: RevolveError) -> Self {
        match refused {
            RevolveError::VertexCrossesAxis { .. } | RevolveError::ArcCrossesAxis { .. } => {
                Self::Crosses
            }
            RevolveError::NonManifoldAxisContact { .. } => Self::Pinches,
            other => Self::Kernel(Box::new(other)),
        }
    }
}

impl NoTurn {
    /// The reason, of a line of the profile named `profile`.
    fn said(&self, profile: &str) -> String {
        match self {
            Self::Arc => "it is an arc, and a revolve turns about a straight line".to_owned(),
            Self::Crosses => format!("{profile} is on both sides of it"),
            Self::Pinches => {
                format!("{profile} touches it at a point, where a full turn would pinch")
            }
            Self::Kernel(refused) => refused.to_string(),
        }
    }
}

/// **A line on offer**, and whether the profile can turn about it.
#[derive(Clone, Debug, PartialEq)]
pub enum Candidate {
    /// A line the profile can turn about.
    Free(ProfileLine),
    /// A line that the kernel does not turn it about.
    Refused(ProfileLine, NoTurn),
    /// A side of a loop of the face the profile is drawn on, which the
    /// profile drew no step of, so that no axis can name it.
    OfFace,
}

impl Candidate {
    /// The line, whether or not the profile can turn about it; `None` for
    /// one that no axis can name.
    #[must_use]
    pub fn line(&self) -> Option<&ProfileLine> {
        match self {
            Self::Free(line) | Self::Refused(line, _) => Some(line),
            Self::OfFace => None,
        }
    }

    /// The line that a click takes.
    #[must_use]
    pub fn free(&self) -> Option<&ProfileLine> {
        match self {
            Self::Free(line) => Some(line),
            Self::Refused(..) | Self::OfFace => None,
        }
    }

    /// **What the pointer over it says**: the line a click takes, or the
    /// line and why a click takes nothing.
    #[must_use]
    pub fn said(&self, doc: &Doc<ProfileProgram>, profile: RecipeNodeId) -> String {
        let name = crate::nodes::name_of(doc, profile);
        match self {
            Self::Free(line) => line.said(doc, profile),
            Self::Refused(line, why) => {
                let line = match line {
                    ProfileLine::Along(piece) => {
                        format!("along {}", piece_said(doc, piece, profile))
                    }
                    ProfileLine::Axis(_) => line.said(doc, profile),
                };
                format!("not {line}: {}", why.said(&name))
            }
            Self::OfFace => format!(
                "not along a side of {name}: it is a side of the face's loop, and an axis reads \
                 only a side that the profile draws"
            ),
        }
    }
}

/// **How far a profile is to turn about the line picked.**
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Turn {
    /// The whole way round: a new revolve's.
    Whole,
    /// By a revolve's own angle, radians.
    By(f64),
    /// By a revolve's own angle, which has no one value.
    Unvalued,
}

impl Turn {
    /// The turn as the kernel is asked about it. An angle with no value is
    /// asked about as a half turn, whose refusals are any angle's: only a
    /// whole turn has one of its own.
    fn revolution(self, tol: Tol) -> Revolution<f64> {
        // period: angle — a slot's angle against a whole turn at f64, where
        // Period::angle() would read the same τ
        let whole = core::f64::consts::TAU;
        match self {
            Self::Whole => Revolution::Full,
            // The evaluator's own rule for a full turn (`turns_off`):
            // within the tolerance of one, either way round.
            Self::By(angle) if (angle.abs() - whole).abs() <= tol.eps() => Revolution::Full,
            Self::By(angle) => Revolution::Partial(angle),
            Self::Unvalued => Revolution::Partial(core::f64::consts::PI),
        }
    }
}

/// **Whether `profile` is drawn the same in both documents**: the same
/// program, every number of it reading the same value. What one's run
/// says of the profile's lines is then true of the other's.
#[must_use]
pub fn same_drawing(
    a: &Doc<ProfileProgram>,
    b: &Doc<ProfileProgram>,
    profile: RecipeNodeId,
) -> bool {
    let (Some(node), Some(other)) = (a.node(profile), b.node(profile)) else {
        return false;
    };
    #[cfg(test)]
    COMPARED.with(|compared| compared.set(compared.get() + 1));
    if node != other {
        return false;
    }
    let reads = a.slot_reads(profile);
    let (was, is) = (a.nominal_env(), b.nominal_env());
    reads == b.slot_reads(profile)
        && (reads.iter()).all(|(_, var)| {
            let value = was.binding(*var);
            value.is_ok() && value == is.binding(*var)
        })
}

#[cfg(test)]
thread_local! {
    /// How many profiles [`same_drawing`] compared on this thread.
    pub(crate) static COMPARED: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// **The lines of a profile whose value is `value`**: each piece in the
/// value's canonical order, loop by loop, then the x and the y axis —
/// the order [`crate::sketch::profile_lines`] draws them in. Each is
/// refused where the kernel would not turn the profile by `turn` about
/// it. `None` for a value that is no profile's.
#[must_use]
pub fn candidates(value: &NodeValue<f64>, turn: Turn, tol: Tol) -> Option<Vec<Candidate>> {
    let ValuePayload::Profile(value) = &value.payload else {
        return None;
    };
    let turn = turn.revolution(tol);
    let refusal = |origin: Point2<f64>, dir: Vec2<f64>| {
        pncad::sweep::revolve_admits(&value.validated, RevolveAxis { origin, dir }, turn, tol)
            .err()
            .map(NoTurn::from)
    };
    let judged = |line, refused: Option<NoTurn>| match refused {
        None => Candidate::Free(line),
        Some(why) => Candidate::Refused(line, why),
    };
    let mut out = Vec::new();
    for (l, lp) in value.validated.loops().enumerate() {
        for k in 0..lp.segments().len() {
            let edge = value.pieces.edge(l, k)?;
            if let ProfileEdgeRef::Edge { .. } = edge {
                out.push(Candidate::OfFace);
                continue;
            }
            let piece = edge.drawn()?;
            let refused = match value.line_along(&piece) {
                None => Some(NoTurn::Arc),
                Some((origin, dir)) => refusal(origin, dir.get()),
            };
            out.push(judged(ProfileLine::Along(piece), refused));
        }
    }
    for (axis, dir) in [
        (SketchAxis::X, Vec2::new(1.0, 0.0)),
        (SketchAxis::Y, Vec2::new(0.0, 1.0)),
    ] {
        let refused = refusal(Point2::new(0.0, 0.0), dir);
        out.push(judged(ProfileLine::Axis(axis), refused));
    }
    Some(out)
}

/// Whether the line at `at` of a profile's `lines` is one of its axes,
/// which are the last two.
#[must_use]
pub fn is_axis(at: usize, lines: usize) -> bool {
    at + 2 >= lines
}

/// How much nearer an axis has to be than a piece to be the line under
/// the cursor, in pixels: a piece that lies along an axis is drawn on
/// it, and is the one meant.
const PIECE_FIRST_PX: f64 = 1.0;

/// **The line under the cursor**, by its place in the profile's lines:
/// the nearest within [`EDGE_PICK_RADIUS_PX`] of it on screen, whether or
/// not a body is in front — the lines are drawn through the solid while
/// they are on offer. `places` is where each is drawn, by place and then
/// in the order [`candidates`] lists them, the two axes last
/// ([`crate::sketch::profile_lines`]).
#[must_use]
pub fn under(
    places: &[Vec<Vec<Point3<f64>>>],
    camera: &Camera,
    viewport: ViewportSize,
    cursor: [f64; 2],
) -> Option<usize> {
    let projector = camera.projector(viewport.aspect()?).ok()?;
    let pixel = |point: Point3<f64>| {
        let ndc = projector.project(point).ok()??;
        viewport.cursor_of([ndc[0], ndc[1]])
    };
    let mut best: Option<(f64, usize)> = None;
    for drawn in places {
        for (at, polyline) in drawn.iter().enumerate() {
            let pixels: Vec<Option<[f64; 2]>> = polyline.iter().map(|&p| pixel(p)).collect();
            for pair in pixels.windows(2) {
                let (Some(a), Some(b)) = (pair[0], pair[1]) else {
                    continue;
                };
                let (distance, _) = crate::pickindex::segment_distance_px(cursor, a, b);
                if distance > EDGE_PICK_RADIUS_PX || distance.is_nan() {
                    continue;
                }
                let rank = if is_axis(at, drawn.len()) {
                    distance + PIECE_FIRST_PX
                } else {
                    distance
                };
                if best.is_none_or(|(held, _)| rank < held) {
                    best = Some((rank, at));
                }
            }
        }
    }
    best.map(|(_, at)| at)
}

/// **What the picked line is for.**
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AxisTarget {
    /// A new revolve of the profile.
    New,
    /// The revolve re-pointed.
    Of(SpokenNode),
}

/// **The axis tool**: the pick of the line a profile turns about, for a
/// new revolve or for one there is. The click commits, so it holds
/// nothing a person picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AxisTool {
    profile: SpokenNode,
    target: AxisTarget,
    /// The last op it formed is about a line of its own
    /// ([`Self::about_a_new_line`]).
    new_line: bool,
}

impl AxisTool {
    /// The tool that revolves `profile` about the line clicked.
    #[must_use]
    pub fn revolving(doc: &Doc<ProfileProgram>, profile: RecipeNodeId) -> Self {
        Self {
            profile: doc.spoken(profile),
            target: AxisTarget::New,
            new_line: false,
        }
    }

    /// The tool that re-points `revolve`'s axis; `None` for a node that
    /// is no revolve of a profile `doc` holds.
    #[must_use]
    pub fn of(doc: &Doc<ProfileProgram>, revolve: RecipeNodeId) -> Option<Self> {
        let Node::Revolve { profile, .. } = doc.node(revolve)? else {
            return None;
        };
        let (profile, _) = doc.defined_by(*profile)?;
        Some(Self {
            profile: doc.spoken(profile),
            target: AxisTarget::Of(doc.spoken(revolve)),
            new_line: false,
        })
    }

    /// The profile whose lines are on offer.
    #[must_use]
    pub fn profile(&self) -> RecipeNodeId {
        self.profile.id()
    }

    /// The revolve re-pointed, where the tool is open on one.
    #[must_use]
    pub fn revolve(&self) -> Option<RecipeNodeId> {
        match &self.target {
            AxisTarget::New => None,
            AxisTarget::Of(revolve) => Some(revolve.id()),
        }
    }

    /// **The op a click on `line` commits**, `full` a whole turn: the new
    /// revolve, or the axis of the one there is; `None` where that one
    /// turns about `line` already.
    #[must_use]
    pub fn op(
        &mut self,
        doc: &Doc<ProfileProgram>,
        line: &ProfileLine,
        full: Formula,
    ) -> Option<SessionOp> {
        self.new_line = false;
        let read = (self.revolve()).is_some_and(|revolve| reads(doc, revolve, line));
        (!read).then(|| self.about(line.def(), full))
    }

    /// **The op New axis line commits**: about `axis`, a line that is none
    /// of the profile's, whose numbers are the next to type
    /// ([`Self::typed_next`]).
    #[must_use]
    pub fn about_a_new_line(&mut self, axis: Pose2Def<Formula>, full: Formula) -> SessionOp {
        self.new_line = true;
        self.about(axis, full)
    }

    /// The op that turns what the tool is open on about `axis`.
    fn about(&self, axis: Pose2Def<Formula>, full: Formula) -> SessionOp {
        match &self.target {
            AxisTarget::New => SessionOp::AddRevolve {
                profile: self.profile(),
                axis,
                angle: full,
            },
            AxisTarget::Of(revolve) => SessionOp::Repick {
                node: revolve.id(),
                slot: OperandSlot::AxisLine,
                pick: Repicked::Line(axis),
            },
        }
    }

    /// **The value to type once its op has landed**, having made `made`:
    /// the first slide of a new axis line, whose place was only a start.
    #[must_use]
    pub fn typed_next(&self, made: Option<RecipeNodeId>) -> Option<(RecipeNodeId, SlotId)> {
        let slide = SlotId::AxisLine(pncad::document::LineMove::SlideX);
        let revolve = self.revolve().or(made).filter(|_| self.new_line)?;
        Some((revolve, slide))
    }

    /// What it was opened on, spoken again from `doc`.
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        self.profile = self.profile.respoken(doc);
        if let AxisTarget::Of(revolve) = &mut self.target {
            *revolve = revolve.respoken(doc);
        }
    }

    /// **What it was opened on that `doc` no longer holds**: no click
    /// could commit, so the tool closes.
    #[must_use]
    pub fn gone(&self, doc: &Doc<ProfileProgram>) -> Option<AxisEvent> {
        let held = match &self.target {
            AxisTarget::New => &self.profile,
            AxisTarget::Of(revolve) => revolve,
        };
        doc.node(held.id())
            .is_none()
            .then(|| AxisEvent::Gone(held.clone()))
    }
}

/// Whether `revolve` turns about `line` already.
fn reads(doc: &Doc<ProfileProgram>, revolve: RecipeNodeId, line: &ProfileLine) -> bool {
    let Some((_, now)) = doc.node(revolve).and_then(|node| doc.axis_line(node)) else {
        return false;
    };
    match (now, line) {
        (Pose2Def::Along { piece }, ProfileLine::Along(picked)) => piece == picked,
        (Pose2Def::Moved { axis, .. }, ProfileLine::Axis(picked)) => {
            axis == picked && !moved(doc, revolve)
        }
        _ => false,
    }
}

/// Whether the axis `turning` turns about is moved: a slide or its spin
/// is written as other than nothing.
fn moved(doc: &Doc<ProfileProgram>, turning: RecipeNodeId) -> bool {
    pncad::document::LineMove::ALL.iter().any(|&at| {
        doc.slot_expansion(turning, SlotId::AxisLine(at))
            .is_some_and(|written| !written.is_zero())
    })
}

/// **The axis `turning` turns about, in words**: `along step 4 of
/// Profile 1`, `the y axis of Profile 1`, and `, moved` where a slide or
/// its spin moves it. `None` for a node with no such line: a revolve and a
/// screw whose axis is in its section's plane have one.
#[must_use]
pub fn axis_said(doc: &Doc<ProfileProgram>, turning: RecipeNodeId) -> Option<String> {
    let node = doc.node(turning)?;
    let (_, line) = doc.axis_line(node)?;
    let (Node::Revolve {
        profile: section, ..
    }
    | Node::Sweep { section, .. }) = node
    else {
        return None;
    };
    let (profile, _) = doc.defined_by(*section)?;
    Some(match line {
        Pose2Def::Along { piece } => ProfileLine::Along(piece.clone()).said(doc, profile),
        Pose2Def::Moved { axis, .. } => {
            let said = ProfileLine::Axis(*axis).said(doc, profile);
            if moved(doc, turning) {
                format!("{said}, moved")
            } else {
                said
            }
        }
    })
}

/// **What the axis tool says of itself.**
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AxisEvent {
    /// The node it was opened on is gone, so it closed.
    Gone(SpokenNode),
    /// A click met no line.
    Missed(SpokenNode),
    /// A click met a line the profile cannot turn about: that line and
    /// why, as its hover says it.
    Refused(String),
    /// A pick made elsewhere is no line of the profile.
    NotALine(SpokenNode),
    /// A click came before the profile's last change was evaluated.
    Waits(Waits),
}

impl AxisTool {
    /// A click that met no line.
    #[must_use]
    pub fn missed(&self) -> AxisEvent {
        AxisEvent::Missed(self.profile.clone())
    }

    /// A pick made outside the picture's lines.
    #[must_use]
    pub fn not_a_line(&self) -> AxisEvent {
        AxisEvent::NotALine(self.profile.clone())
    }
}

/// A node the document does not hold is said as the tool kept it.
impl Say for AxisEvent {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        use pncad::document::say;
        match self {
            Self::Gone(node) => say!(f, by.mention(node), " is gone, so there is no axis to pick"),
            Self::Missed(profile) => say!(
                f,
                "no line of ",
                by.mention(profile),
                " under the cursor — nothing picked"
            ),
            Self::Refused(said) => f.write_str(said),
            Self::Waits(waits) => say!(f, pncad::document::Said(waits, by), " — nothing picked"),
            Self::NotALine(profile) => say!(
                f,
                "it turns about a line of ",
                by.mention(profile),
                ": click one in the picture"
            ),
        }
    }
}

impl core::fmt::Display for AxisEvent {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display`: its spelling with no document, which no
        // pane paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}
