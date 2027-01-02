//! **The line a revolve turns about, or a screw climbs about, picked in
//! the picture**: the lines a profile or an open outline offers, which of
//! them the kernel will take, the one under the cursor, and the modal tool
//! that takes the click ([`AxisTool`]).
//!
//! A profile's lines are its pieces and its x and y axes. A straight
//! piece is read as the line along it ([`Pose2Def::along`]), so the axis
//! follows the piece when the profile is edited; an axis as itself,
//! moved by nothing ([`Pose2Def::moved`]). An arc has no line along it,
//! and is offered only to say so. A screw's section is clear of its axis,
//! so none of its own pieces is one, and each is offered only to say that.
//!
//! **One tool makes a revolve or a screw ([`By`]) and re-points one**
//! ([`AxisTarget`]): the click is the whole gesture either way, so the tool
//! holds no pick and has no commit button. How a screw's section stands to
//! the line is not asked: a profile stands beside it, and an open outline
//! goes around it.
//!
//! **Which lines it can turn about is the kernel's answer**
//! ([`pncad::sweep::revolve_admits`], [`pncad::sweep::screw_admits`]),
//! asked of every line when the pick
//! opens, kept, and asked again when the profile's value or the angle is
//! another (`DocSession::axis_lines`). Asking classifies each piece of the
//! profile against the line and builds nothing, so all of a profile's
//! lines cost its pieces squared. Between an edit of the profile and its
//! run there is no answer, and nothing is on offer ([`same_drawing`]).
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{
    Dimension, Doc, DrawnPiece, Formula, LineMove, Node, NodeValue, OperandSlot, Pose2Def,
    ProfileProgram, RecipeNodeId, Say, ScrewStance, SketchAxis, SlotId, Speaker, SpokenNode,
    SweepMotion, ValuePayload, VarId,
};
use pncad::geom_core::{Point2, Point3, Tol, Vec2};
use pncad::sweep::{Revolution, RevolveAxis, RevolveError, ScrewSection, ScrewSweepError};

use crate::camera::Camera;
use crate::input::ViewportSize;
use crate::nodes::Waits;
use crate::pickindex::EDGE_PICK_RADIUS_PX;
use crate::session::{Repicked, ScrewAbout, SessionOp};
use crate::tools::ToolKind;

/// **One line of a profile**, as a pick names it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileLine {
    /// The line along a piece.
    Along(DrawnPiece),
    /// The profile's own axis.
    Axis(SketchAxis),
}

impl ProfileLine {
    /// The line as a revolve or a screw reads it.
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

/// **Why a profile or an outline cannot turn about one of its lines**, or
/// about any.
#[derive(Clone, Debug, PartialEq)]
pub enum NoTurn {
    /// The piece is an arc.
    Arc,
    /// The profile is on both sides of the line.
    Crosses,
    /// The profile touches the line at a point, where a full turn would
    /// pinch.
    Pinches,
    /// Any other refusal of a revolve's.
    Kernel(Box<RevolveError>),
    /// The piece is a side of the section that a screw would carry.
    Own,
    /// The section that a screw would carry touches or crosses the line.
    Meets,
    /// The outline ends where it started along the line, so a screw of it
    /// would not climb.
    Flat,
    /// The outline ends nearer to the line than it started, or further.
    Leans,
    /// The section is none that a screw is built of, whatever the line, as
    /// the kernel says it.
    Section(String),
    /// Any other refusal of a screw's, as the kernel says it.
    Screw(String),
    /// The value is no section of what was asked.
    NoSection,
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

impl From<ScrewSweepError> for NoTurn {
    fn from(refused: ScrewSweepError) -> Self {
        match refused {
            ScrewSweepError::MeetsAxis => Self::Meets,
            // The climb asked about is the outline's own rise along the line.
            ScrewSweepError::NoClimb => Self::Flat,
            ScrewSweepError::OutlineOpen => Self::Leans,
            section @ (ScrewSweepError::EmptyProfile
            | ScrewSweepError::SeveralRegions { .. }
            | ScrewSweepError::EllipseUnbuilt { .. }
            | ScrewSweepError::DegenerateArc { .. }) => Self::Section(crate::shown(&section)),
            other => Self::Screw(crate::shown(&other)),
        }
    }
}

impl NoTurn {
    /// The reason, of a line of the profile named `profile`.
    pub(crate) fn said(&self, profile: &str) -> String {
        match self {
            Self::Arc => "it is an arc, and an axis is a straight line".to_owned(),
            Self::Crosses => format!("{profile} is on both sides of it"),
            Self::Pinches => {
                format!("{profile} touches it at a point, where a full turn would pinch")
            }
            Self::Kernel(refused) => refused.to_string(),
            Self::Own => {
                format!("it is a side of {profile}, which a screw keeps clear of its axis")
            }
            Self::Meets => {
                format!("{profile} touches or crosses it, and a screw climbs clear of it")
            }
            Self::Flat => format!("{profile} ends no further along it than it starts"),
            Self::Leans => format!(
                "{profile} ends nearer to it or further from it than it starts, so one turn \
                 would not close onto the next"
            ),
            Self::Section(refused) | Self::Screw(refused) => refused.clone(),
            Self::NoSection => format!("{profile} is no section to turn about it"),
        }
    }
}

/// **A line on offer**, and whether the profile can turn about it.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    /// The line.
    pub line: ProfileLine,
    /// The kernel's refusal of it.
    pub refused: Option<NoTurn>,
}

impl Candidate {
    /// **What the pointer over it says**: the line a click takes, or the
    /// line and why a click takes nothing.
    #[must_use]
    pub fn said(&self, doc: &Doc<ProfileProgram>, profile: RecipeNodeId) -> String {
        match (&self.refused, &self.line) {
            (None, line) => line.said(doc, profile),
            (Some(why), ProfileLine::Along(piece)) => format!(
                "not along {}: {}",
                piece_said(doc, piece, profile),
                why.said(&crate::nodes::name_of(doc, profile))
            ),
            (Some(why), line @ ProfileLine::Axis(_)) => format!(
                "not {}: {}",
                line.said(doc, profile),
                why.said(&crate::nodes::name_of(doc, profile))
            ),
        }
    }
}

crate::vocab::vocabulary! {
    /// **What is made about the line picked.** What is said and done
    /// otherwise for the one than for the other is asked of this, by a match
    /// that a third would not pass.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum By {
        /// A revolve.
        Revolve,
        /// A sweep along a screw.
        Screw,
    }

    /// Both.
    pub const ALL;
}

impl By {
    /// The noun of the node made, which its proposed label counts by.
    #[must_use]
    pub fn noun(self) -> &'static str {
        match self {
            Self::Revolve => "Revolve",
            Self::Screw => "Screw",
        }
    }

    /// What the section does about the line.
    #[must_use]
    pub fn verb(self) -> &'static str {
        match self {
            Self::Revolve => "turn",
            Self::Screw => "climb",
        }
    }

    /// How many of a section's widths a new line of its own is clear of it:
    /// a revolve's ring by one, and a spring's wire by more, since a screw
    /// as near its axis as its wire is thick is steep there.
    #[must_use]
    pub fn clearance(self) -> f64 {
        match self {
            Self::Revolve => 1.0,
            Self::Screw => 3.0,
        }
    }

    /// The number that says which way round it goes by its sign.
    #[must_use]
    pub fn sense_slot(self) -> SlotId {
        match self {
            Self::Revolve => SlotId::RevolveAngle,
            Self::Screw => SlotId::Climb,
        }
    }

    /// What the button that negates [`Self::sense_slot`] does.
    #[must_use]
    pub fn flip_hover(self) -> &'static str {
        match self {
            Self::Revolve => "turn the other way about the same line: the angle is negated",
            Self::Screw => {
                "make it of the other hand: the climb is negated, and a climb above zero is a \
                 right-handed screw"
            }
        }
    }

    /// **Whether a closed profile can also be made one in place**, about a
    /// line square to it.
    #[must_use]
    pub fn goes_across(self) -> bool {
        match self {
            Self::Revolve => false,
            Self::Screw => true,
        }
    }

    /// **The prompt for `section` with none of its `lines` on offer**;
    /// `outline` says that it is open. A section that no line would do for
    /// says that alone.
    fn none_of(self, section: &str, outline: bool, lines: &[Candidate]) -> String {
        if let Some(NoTurn::Section(why)) = lines.last().and_then(|line| line.refused.as_ref()) {
            return format!("{section} is no section for a screw about any line: {why}");
        }
        match self {
            Self::Revolve => format!(
                "{section} can turn about none of its lines, and a line's hover says why: turn it \
                 about a new line, or draw it to one side of its x or y axis"
            ),
            Self::Screw if outline => format!(
                "{section} can climb about neither of its axes, and a line's hover says why: a \
                 rod's outline is one turn of it, and ends straight up its axis from where it \
                 starts, clear of the axis"
            ),
            Self::Screw => format!(
                "{section} can climb about none of its lines, and a line's hover says why: climb \
                 about a new line, or draw it clear of its x or y axis"
            ),
        }
    }

    /// **The prompt of an open pick**: what to click, or that none of
    /// `section`'s `lines` will do. `lines` is `None` while they are still to
    /// be read. `turned` is the node re-pointed, or `section` for a new one.
    #[must_use]
    pub fn prompt(
        self,
        (section, outline): (&str, bool),
        turned: Option<&str>,
        lines: Option<&[Candidate]>,
    ) -> String {
        if let Some(lines) = lines.filter(|lines| lines.iter().all(|line| line.refused.is_some())) {
            return self.none_of(section, outline, lines);
        }
        let it = turned.unwrap_or(section);
        match self {
            Self::Revolve => {
                let whose = turned.map_or("it", |_| section);
                format!(
                    "click the line {it} turns about: a straight side of {whose}, or its x or y \
                     axis"
                )
            }
            Self::Screw => {
                let offered = |from_last: usize| {
                    lines.is_none_or(|lines| {
                        (lines.iter().rev().nth(from_last))
                            .is_some_and(|line| line.refused.is_none())
                    })
                };
                let axes = match (offered(1), offered(0)) {
                    (true, false) => "x",
                    (false, true) => "y",
                    _ => "x or y",
                };
                format!("click the line {it} climbs about: the {axes} axis of {section}")
            }
        }
    }

    /// The tool it is picked by.
    #[must_use]
    pub const fn tool(self) -> ToolKind {
        match self {
            Self::Revolve => ToolKind::RevolveAxis,
            Self::Screw => ToolKind::ScrewAxis,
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
    /// Along a screw. Which lines can be its axis turns on neither how far
    /// it goes nor how much it climbs: an outline says its climb itself.
    Climbs,
}

impl Turn {
    /// The turn as the kernel is asked about it. An angle with no value is
    /// asked about as a half turn, whose refusals are any angle's: only a
    /// whole turn has one of its own. `None` for a screw, which is no turn
    /// in one plane.
    fn revolution(self, tol: Tol) -> Option<Revolution<f64>> {
        // period: angle — a slot's angle against a whole turn at f64, where
        // Period::angle() would read the same τ
        let whole = core::f64::consts::TAU;
        Some(match self {
            Self::Climbs => return None,
            Self::Whole => Revolution::Full,
            // The evaluator's own rule for a full turn (`turns_off`):
            // within the tolerance of one, either way round.
            Self::By(angle) if (angle.abs() - whole).abs() <= tol.eps() => Revolution::Full,
            Self::By(angle) => Revolution::Partial(angle),
            Self::Unvalued => Revolution::Partial(core::f64::consts::PI),
        })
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

/// **Where a section stands to what it turns about.**
#[derive(Clone, Copy, Debug)]
pub enum Stance {
    /// About a line of its own plane.
    Line(RevolveAxis<f64>),
    /// About the line square to its plane at this point.
    Across(Point2<f64>),
}

impl Stance {
    /// About the line along `axis` through `at`.
    #[must_use]
    pub fn along(axis: SketchAxis, at: [f64; 2]) -> Self {
        Self::Line(RevolveAxis {
            origin: Point2::from_array(at),
            dir: match axis {
                SketchAxis::X => Vec2::new(1.0, 0.0),
                SketchAxis::Y => Vec2::new(0.0, 1.0),
            },
        })
    }
}

/// **Whether the kernel would turn the section whose value is `value` by
/// `turn` at `stance`**: the one question, asked for every line on offer,
/// for a new line and for a bar that twists. It builds nothing.
///
/// # Errors
///
/// Why it would not.
pub fn admits(value: &NodeValue<f64>, stance: Stance, turn: Turn, tol: Tol) -> Result<(), NoTurn> {
    let (section, climb) = match (&value.payload, turn.revolution(tol), stance) {
        (ValuePayload::Profile(value), Some(turn), Stance::Line(axis)) => {
            return Ok(pncad::sweep::revolve_admits(
                &value.validated,
                axis,
                turn,
                tol,
            )?);
        }
        // A profile is asked of no climb.
        (ValuePayload::Profile(value), None, stance) => {
            let profile = &value.validated;
            let section = match stance {
                Stance::Line(axis) => ScrewSection::Beside { profile, axis },
                Stance::Across(at) => ScrewSection::Across { profile, at },
            };
            (section, 1.0)
        }
        (ValuePayload::Path(value), None, Stance::Line(axis)) => {
            let outline = &value.chain;
            let section = ScrewSection::Around {
                outline,
                plane: pncad::profile::SketchPlane::xy(),
                axis,
            };
            (
                section,
                (outline.end() - outline.start()).dot(axis.dir).abs(),
            )
        }
        _ => return Err(NoTurn::NoSection),
    };
    Ok(pncad::sweep::screw_admits(&section, climb, tol)?)
}

/// **The lines of a profile or an outline whose value is `value`**: each
/// piece in the value's canonical order, loop by loop, then the x and the
/// y axis — the order [`crate::sketch::profile_lines`] draws them in. Each
/// is refused where the kernel would not turn the profile by `turn` about
/// it. `None` for a value that is no profile's, and for an outline's
/// unless it climbs.
#[must_use]
pub fn candidates(value: &NodeValue<f64>, turn: Turn, tol: Tol) -> Option<Vec<Candidate>> {
    let along = |piece: DrawnPiece, refused| Candidate {
        line: ProfileLine::Along(piece),
        refused,
    };
    let refusal = |stance| admits(value, stance, turn, tol).err();
    let climbs = turn.revolution(tol).is_none();
    let mut out = Vec::new();
    match &value.payload {
        ValuePayload::Profile(profile) => {
            for (l, lp) in profile.validated.loops().enumerate() {
                for k in 0..lp.segments().len() {
                    let piece = profile.pieces.edge(l, k).and_then(|edge| edge.drawn())?;
                    let refused = match profile.line_along(&piece) {
                        _ if climbs => Some(NoTurn::Own),
                        None => Some(NoTurn::Arc),
                        Some((origin, dir)) => refusal(Stance::Line(RevolveAxis {
                            origin,
                            dir: dir.get(),
                        })),
                    };
                    out.push(along(piece, refused));
                }
            }
        }
        ValuePayload::Path(path) if climbs => {
            for k in 0..path.chain.legs().count() {
                let piece = path.pieces.edge(0, k).and_then(|edge| edge.drawn())?;
                out.push(along(piece, Some(NoTurn::Own)));
            }
        }
        _ => return None,
    }
    for axis in [SketchAxis::X, SketchAxis::Y] {
        out.push(Candidate {
            line: ProfileLine::Axis(axis),
            refused: refusal(Stance::along(axis, [0.0, 0.0])),
        });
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
    /// A new revolve or screw of the section.
    New,
    /// The revolve or screw re-pointed.
    Of(SpokenNode),
}

/// **What a new node about the line starts at**, which is typed over once
/// it is made.
#[derive(Clone, Debug, PartialEq)]
pub enum Started {
    /// A revolve, by this angle.
    Revolve(Formula),
    /// A screw.
    Screw(crate::climb::Start),
}

/// **The axis tool**: the pick of the line that a section, a profile or an
/// open outline, turns or climbs about, for a new revolve or screw or for one there is. The click
/// commits, so it holds nothing a person picked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AxisTool {
    profile: SpokenNode,
    by: By,
    target: AxisTarget,
    /// The slide of a line of its own that the last op it formed is about
    /// ([`Self::about_a_new_line`]).
    new_line: Option<LineMove>,
}

impl AxisTool {
    /// The tool that makes `by` of `profile` about the line clicked: a
    /// closed profile for a revolve, and that or an open outline for a
    /// screw.
    #[must_use]
    pub fn making(doc: &Doc<ProfileProgram>, by: By, profile: RecipeNodeId) -> Self {
        Self {
            profile: doc.spoken(profile),
            by,
            target: AxisTarget::New,
            new_line: None,
        }
    }

    /// The tool that revolves `profile` about the line clicked.
    #[must_use]
    pub fn revolving(doc: &Doc<ProfileProgram>, profile: RecipeNodeId) -> Self {
        Self::making(doc, By::Revolve, profile)
    }

    /// The tool that re-points the axis of `turned`, a revolve or a screw;
    /// `None` for a node with no such line, or of no section `doc` holds.
    #[must_use]
    pub fn of(doc: &Doc<ProfileProgram>, turned: RecipeNodeId) -> Option<Self> {
        let node = doc.node(turned)?;
        doc.axis_line(node)?;
        let (by, section) = turned_by(node)?;
        let (profile, _) = doc.defined_by(section)?;
        Some(Self {
            profile: doc.spoken(profile),
            by,
            target: AxisTarget::Of(doc.spoken(turned)),
            new_line: None,
        })
    }

    /// The profile or the outline whose lines are on offer.
    #[must_use]
    pub fn profile(&self) -> RecipeNodeId {
        self.profile.id()
    }

    /// What it makes, or re-points.
    #[must_use]
    pub fn by(&self) -> By {
        self.by
    }

    /// The revolve or screw re-pointed, where the tool is open on one.
    #[must_use]
    pub fn turned(&self) -> Option<RecipeNodeId> {
        match &self.target {
            AxisTarget::New => None,
            AxisTarget::Of(turned) => Some(turned.id()),
        }
    }

    /// Whether what it re-points turns about `line` already, so that a
    /// click on it changes nothing.
    #[must_use]
    pub fn reads(&self, doc: &Doc<ProfileProgram>, line: &ProfileLine) -> bool {
        (self.turned()).is_some_and(|turned| reads(doc, turned, line))
    }

    /// **The op that a pick of `axis` commits**: the axis of the node there
    /// is, or the new one that starts at `started`. `slide` is the slide of
    /// a line that is none of the section's, which is the next to type
    /// ([`Self::typed_next`]).
    ///
    /// # Errors
    ///
    /// `started`'s, asked for a new node alone.
    pub fn op<E>(
        &mut self,
        axis: Pose2Def<Formula>,
        slide: Option<LineMove>,
        started: impl FnOnce() -> Result<Started, E>,
    ) -> Result<SessionOp, E> {
        let op = match &self.target {
            AxisTarget::New => match started()? {
                Started::Revolve(angle) => SessionOp::AddRevolve {
                    profile: self.profile(),
                    axis,
                    angle,
                },
                Started::Screw(crate::climb::Start { climb, extent, .. }) => SessionOp::AddScrew {
                    section: self.profile(),
                    about: ScrewAbout::Line(axis),
                    climb,
                    extent,
                },
            },
            AxisTarget::Of(turned) => SessionOp::Repick {
                node: turned.id(),
                slot: OperandSlot::AxisLine,
                pick: Repicked::Line(axis),
            },
        };
        self.new_line = slide;
        Ok(op)
    }

    /// **The value to type once its op has landed**, having made `made`:
    /// the slide of a new axis line, whose place was only a start.
    #[must_use]
    pub fn typed_next(&self, made: Option<RecipeNodeId>) -> Option<(RecipeNodeId, SlotId)> {
        Some((self.turned().or(made)?, SlotId::AxisLine(self.new_line?)))
    }

    /// What it was opened on, spoken again from `doc`.
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        self.profile = self.profile.respoken(doc);
        if let AxisTarget::Of(turned) = &mut self.target {
            *turned = turned.respoken(doc);
        }
    }

    /// **What it was opened on that `doc` no longer holds**: no click
    /// could commit, so the tool closes.
    #[must_use]
    pub fn gone(&self, doc: &Doc<ProfileProgram>) -> Option<AxisEvent> {
        let held = match &self.target {
            AxisTarget::New => &self.profile,
            AxisTarget::Of(turned) => turned,
        };
        doc.node(held.id())
            .is_none()
            .then(|| AxisEvent::Gone(held.clone()))
    }
}

/// What `node` is made by about a line, and the section it turns; `None`
/// for a node that turns none about a line of its plane.
#[must_use]
pub fn turned_by(node: &Node<ProfileProgram>) -> Option<(By, VarId)> {
    match node {
        Node::Revolve { profile, .. } => Some((By::Revolve, *profile)),
        Node::Sweep {
            section,
            motion: SweepMotion::Screw { .. },
        } => Some((By::Screw, *section)),
        _ => None,
    }
}

/// Whether `turned` turns about `line` already.
fn reads(doc: &Doc<ProfileProgram>, turned: RecipeNodeId, line: &ProfileLine) -> bool {
    let Some((_, now)) = doc.node(turned).and_then(|node| doc.axis_line(node)) else {
        return false;
    };
    match (now, line) {
        (Pose2Def::Along { piece }, ProfileLine::Along(picked)) => piece == picked,
        (Pose2Def::Moved { axis, .. }, ProfileLine::Axis(picked)) => {
            axis == picked && !moved(doc, turned)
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
/// its spin moves it; `square to Profile 1` for a screw across its section.
/// `None` for a node that turns about no line.
#[must_use]
pub fn axis_said(doc: &Doc<ProfileProgram>, turning: RecipeNodeId) -> Option<String> {
    let node = doc.node(turning)?;
    let (_, section) = turned_by(node)?;
    let (profile, _) = doc.defined_by(section)?;
    if let Node::Sweep {
        motion:
            SweepMotion::Screw {
                stance: ScrewStance::Across { .. },
                ..
            },
        ..
    } = node
    {
        return Some(format!("square to {}", crate::nodes::name_of(doc, profile)));
    }
    let (_, line) = doc.axis_line(node)?;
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
