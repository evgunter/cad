//! **The modal tools, and the rule that only one of them is open.**
//!
//! Every modal tool here holds picks in tool state and commits exactly
//! one ACTION — one history state, one undo (G1's preview-vs-commit
//! rule; the mate tool, the Place tool's forerunner, set the shape and the creation tools took it).
//! For most tools that action is one `DocEdit`; a declaring boolean's
//! is two, recorded as one. The placement editor is the exception that
//! stays open: it places a body, then commits each change live
//! (`crate::placement`). They all consume the SAME
//! selection stream, which is what makes the one-at-a-time rule a rule
//! rather than a preference: with two open, one click fills a seat in
//! each, and the picks a user believes they are making are not the
//! picks the tools hold.
//!
//! So the set of tools is ONE value with one door in: [`Tools`] holds
//! an `Option<OpenTool>`, one variant per kind, so "two tools open" is
//! not a state the door has to avoid but a state that cannot be
//! written down. A tool added to the set cannot be forgotten by an
//! exclusivity rule that no longer exists.
//!
//! The Properties pane would be a second reader of the same click, were
//! it to edit the selection a tool's pick moves, so what it edits is one
//! value here too: [`Edited`], the open tool or else the selection.
//!
//! **The four per-tool rules here are policy and name every tool** —
//! the pick routing, the survival step, the cursor narrowing, the
//! close-on-commit edit. The READ door is not one of them: each typed
//! accessor on [`Tools`] matches its own variant and answers `None` to
//! every other, which is identity rather than policy, so a new
//! tool that never gets an accessor compiles clean. [`ToolKind::ALL`]
//! is not a list a compiler has to be asked to force either: it is
//! projected from the enum's own declaration by the crate's
//! `vocabulary!` macro, so a new kind reaches it by construction.
//! Nothing outside the test suites reads it.
//!
//! The value is renderer-free on purpose: the pick routing, the
//! survival step and the exclusivity are all properties a headless row
//! asserts, and only the widgets that open and read the tools need a
//! window.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{Doc, Evaluation, ProfileProgram, RecipeNodeId, Said, Say, Speaker};
use pncad::select::SplitHalf;

use crate::axispick::{AxisEvent, AxisTool};
use crate::blend::{BlendEvent, BlendTool};
use crate::combine::{
    AssertionEvent, AssertionTool, BooleanTool, LoftTool, MirrorTool, PartTool, PatternTool,
    PlaneEvent, PlaneSeats, RepickEvent, RepickTool, SplitTool, SweepTool,
};
use crate::drafttool::{DraftEvent, DraftTool};
use crate::facelist::{FaceList, FaceListEvent};
use crate::offer::{DropWhy, Dropped, Editor, Lost, LostPick};
use crate::onface::{OnFaceEvent, OnFaceTool};
use crate::pickcache::NotIndexed;
use crate::pickindex::{PickIndex, PickKinds};
use crate::placement::{PlacementEditor, PlacementEvent};
use crate::seats::SeatEvent;
use crate::session::{PlaceTarget, Selection, SessionOp};
use crate::shelltool::ShellTool;
use crate::vocab::vocabulary;

vocabulary! {
    /// Which modal tool — the vocabulary the open/close door and every
    /// notice are addressed in.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum ToolKind {
        /// The Place tool: the placement editor
        /// ([`PlacementEditor`]). A pick places a body, or opens a
        /// copy's placement; its mates are then added in it.
        Place,
        /// The boolean tool: any number of bodies for union and
        /// intersect, two for subtract.
        Boolean,
        /// The split tool: a body and its cutting plane's numbers.
        Split,
        /// The pattern tool: a body and its rule's numbers.
        Pattern,
        /// The blend tool: one body and a SET of its edges.
        Blend,
        /// The projection tool (it authors a placement of one member of
        /// a family, `xs[k]`): one pattern, and which body of it.
        Part,
        /// The mirror tool: a body and the plane it is reflected across.
        Mirror,
        /// The assertion tool: a claim's two seats, a body or a face
        /// each, and the measure it bounds.
        Assertion,
        /// The loft tool: two or more profiles, in skin order.
        Loft,
        /// The sweep tool: a profile and the path it is carried along.
        Sweep,
        /// The shell tool: one body and an ordered list of its faces.
        Shell,
        /// The draft tool: a neutral plane and the walls to lean from it.
        Draft,
        /// The re-pick tool: what one operand slot of a live node is to
        /// read ([`RepickTool`]). It is opened on the slot from the slot's
        /// reads row ([`Tools::open_repick`]), never by kind.
        Repick,
        /// The axis tool: the line of a profile that a new revolve, or
        /// one there is, turns about ([`AxisTool`]). It is opened on the
        /// profile or the revolve ([`Tools::open_axis`]), never by kind.
        RevolveAxis,
        /// The same tool, for the line that a screw climbs about: a new
        /// one of a profile or an open outline, or one there is.
        ScrewAxis,
        /// The profile-on-a-face tool: what a new profile is drawn on, a
        /// face or a datum, and optionally a face it traces.
        ProfileOnFace,
    }

    /// Every kind, for the test suites that sweep them — which are
    /// its only readers. No production code reads it: the chrome names
    /// each kind it offers literally, and which tool is open is a value
    /// ([`OpenTool`]), not a scan over this list.
    ///
    /// It stays `pub` and stays here rather than moving into the suite
    /// that reads it, because those are integration tests and see only
    /// this crate's public surface — a suite-local list would be a
    /// hand-written one again, with nothing forcing it, which is the
    /// defect this array no longer has.
    pub const ALL;
}

impl ToolKind {
    /// **The tool's name, and its one home**: the bare noun its
    /// sentences ([`Self::says`]), its activation button
    /// ([`Self::button`]) and its commit button ([`Self::commit`]) are
    /// composed from.
    pub fn label(self) -> &'static str {
        match self {
            Self::Place => "place",
            Self::Boolean => "boolean",
            Self::Split => "split",
            Self::Pattern => "pattern",
            Self::Blend => "blend",
            Self::Part => "projection",
            Self::Mirror => "mirror",
            Self::Assertion => "assertion",
            Self::Loft => "loft",
            Self::Sweep => "sweep",
            Self::Shell => "shell",
            Self::Draft => "draft",
            Self::Repick => "re-pick",
            Self::RevolveAxis => "revolve",
            Self::ScrewAxis => "screw",
            Self::ProfileOnFace => "profile on a face",
        }
    }

    /// **A tool's sentence**: its name, then what it has to say — a
    /// panel's prompt, or a tool event's words ([`ToolNotice`]). A
    /// refusal at its commit button is [`ToolKind::refuses`], composed
    /// by the same function, so the prefix has one spelling.
    pub fn says(self, what: &impl crate::nodes::Plain) -> String {
        compose(&Panel::Tool(self).name(), what)
    }

    /// [`Self::says`], into a sentence: `what` keeps its mentions.
    fn says_into(
        self,
        out: &mut editor_core::Sentence,
        what: impl pncad::document::Put,
    ) -> core::fmt::Result {
        compose_into(&Panel::Tool(self).name(), out, what)
    }

    /// **This tool's panel refusing its commit**, as the value
    /// [`crate::frame::tool_news`] takes.
    pub fn refuses(self, why: &impl crate::nodes::Plain) -> PanelRefusal {
        PanelRefusal::new(Panel::Tool(self), why)
    }

    /// **The tool's spoken name**, the one its button and its sentences
    /// say: its noun as a tool, but the Place, the Revolve and the Screw
    /// tool's are the word alone,
    /// capitalised as on its button ("Place"), named for the gesture as
    /// the `edit placement` link is, and the profile-on-a-face tool's is
    /// what it makes.
    pub fn name(self) -> String {
        match self {
            Self::Place | Self::RevolveAxis | Self::ScrewAxis => capitalised(self.label()),
            Self::ProfileOnFace => self.label().to_owned(),
            _ => format!("{} tool", self.label()),
        }
    }

    /// **The words on the button that opens this tool**: its
    /// [name](Self::name), capitalised, with the ellipsis of a button
    /// that opens a panel rather than acting; the profile-on-a-face
    /// tool's is its commit's words, `New profile` beside it being the
    /// same creation without a face.
    pub fn button(self) -> String {
        match self {
            Self::ProfileOnFace => format!("{}…", self.commit()),
            _ => format!("{}…", capitalised(&self.name())),
        }
    }

    /// What [`Self::button`] says on hover, for a tool whose name does not
    /// say what is made in it: mates are made in the placement editor, and
    /// a person looks for them by that word.
    pub fn hover(self) -> Option<&'static str> {
        match self {
            Self::Place => Some(
                "place a copy of a body, and set where it stands: mates to other parts, \
                 offsets and turns",
            ),
            _ => None,
        }
    }

    /// The words on the button that commits this tool's edit. The
    /// placement editor has none, since it commits each change as it is
    /// made, and the axis tool has none, since its click commits.
    pub fn commit(self) -> String {
        match self {
            Self::ProfileOnFace => format!("New {}", self.label()),
            _ => format!("Commit {}", self.label()),
        }
    }

    /// **What the cursor may pick while this tool is open** — an open
    /// tool narrows the priority rule, it does not re-decide it.
    ///
    /// The Place tool's rule is its panel's chosen kind's
    /// ([`Tools::pick_kinds_choosing`]); its own is a plane's, the kind
    /// the panel opens on. A plane takes faces, and on a real part whole faces sit
    /// within the edge radius of their own boundary — a narrow shelf, a
    /// small hole's wall — so with edges always winning those faces
    /// were unpickable for as long as the tool was open. The blend tool
    /// is the mirror case: it takes EDGES and nothing else, so a cursor
    /// no edge wins answers NOTHING rather than re-selecting the wall
    /// behind the edge the user was aiming at. Every other tool holds
    /// NODE picks, which a face and an edge answer equally well
    /// ([`Selection::seat_node`] reaches the drawn body either way); a
    /// profile's outline answers only a tool whose seat reads a profile,
    /// so a body tool is never handed a node it cannot seat. The loft
    /// tool's sections read profiles, so its rule is the bare cursor's
    /// ([`PickKinds::Any`]): no rule picks profiles alone, so a face or
    /// an edge still lands a body as a section, which its commit door
    /// refuses by kind (`Refusal::WrongNodeKind`) rather than the pick.
    pub fn pick_kinds(self) -> PickKinds {
        match self {
            // The mirror's and the split's plane is a face or a datum's
            // xy plane, and their body is picked by a face or in the
            // graph; the placement editor's far side may be a datum too.
            // A profile is drawn on a face or a datum, and a draft's walls
            // and its neutral plane are faces, or that plane a datum.
            Self::Place | Self::Mirror | Self::Split | Self::ProfileOnFace | Self::Draft => {
                PickKinds::FacesAndDatums
            }
            // The assertion tool's face seats are faces, and its body
            // seats are picked in the graph.
            Self::Assertion => PickKinds::FacesOnly,
            Self::Blend => PickKinds::EdgesOnly,
            // Its sections are profiles, picked by their drawn outlines
            // (or in the graph), which only the bare cursor's rule offers.
            Self::Loft => PickKinds::Any,
            // Both its seats are filled by an outline, and nothing else a
            // cursor meets fills either.
            Self::Sweep => PickKinds::OutlinesOnly,
            // It takes FACES, and its body is the one they are on, or a
            // graph pick for the sealed hollow.
            Self::Shell => PickKinds::FacesOnly,
            // Its rule is its slot's (`RepickTool::pick_kinds`), which
            // `Tools::pick_kinds` reads off the open tool; with no slot
            // in hand, the bare cursor's.
            Self::Repick => PickKinds::Any,
            // Its lines are its own to measure (`crate::axispick::under`);
            // nothing the index holds is one.
            Self::RevolveAxis | Self::ScrewAxis => PickKinds::Any,
            // Their seats read bodies, picked through a face or an
            // edge; none reads a profile, so none is offered one.
            Self::Boolean | Self::Pattern | Self::Part => PickKinds::FacesAndEdges,
        }
    }

    /// **Whether this tool's form holds a label field.** A tool under
    /// the create rule's "a creation proposes no label"
    /// (`crates/viewer/README.md`, "A create gesture commits the
    /// node") holds none: its insert stores `Kind N` on the node its
    /// noun names, and the node's label row renames it. A tool brought
    /// under the rule joins the list here.
    pub fn offers_label(self) -> bool {
        match self {
            // A re-pick creates no node.
            Self::Mirror
            | Self::Loft
            | Self::Sweep
            | Self::Shell
            | Self::Draft
            | Self::Repick
            | Self::RevolveAxis
            | Self::ScrewAxis
            | Self::ProfileOnFace => false,
            Self::Place
            | Self::Boolean
            | Self::Split
            | Self::Pattern
            | Self::Blend
            | Self::Part
            | Self::Assertion => true,
        }
    }

    /// **Whether this operation is this tool's one committed edit** —
    /// the rule that closes the tool that authored it, once the edit
    /// has actually landed. Which op belongs to which tool is
    /// `committed_by`'s; whether a tool closes on its op at all is
    /// this match's.
    pub fn commits(self, op: &SessionOp) -> bool {
        match self {
            Self::Place
            | Self::Boolean
            | Self::Split
            | Self::Pattern
            | Self::Blend
            | Self::Part
            | Self::Mirror
            | Self::Assertion
            | Self::Loft
            | Self::Sweep
            | Self::Shell
            | Self::Draft
            | Self::Repick
            | Self::RevolveAxis
            | Self::ProfileOnFace => committed_by(op) == Some(self),
            // An axis is re-pointed by one op, whatever turns about it.
            Self::ScrewAxis => committed_by(op) == Some(self) || repoints_an_axis(op),
        }
    }
}

/// Whether `op` re-points the line that a node turns about.
fn repoints_an_axis(op: &SessionOp) -> bool {
    matches!(
        op,
        SessionOp::Repick {
            slot: pncad::document::OperandSlot::AxisLine,
            ..
        }
    )
}

/// **Which tool an operation is the committed edit of**, or `None` for
/// an operation no tool closes on. The placement editor closes on none:
/// its [`SessionOp::Place`] opens it on the placement made, and each
/// [`SessionOp::SetBundle`] is one live change ([`Tools::answered`]).
/// `AddMate` is nobody's: it is the API spelling of a mate added to a
/// bundle.
fn committed_by(op: &SessionOp) -> Option<ToolKind> {
    match op {
        SessionOp::AddBoolean { .. } => Some(ToolKind::Boolean),
        SessionOp::AddSplit { .. } => Some(ToolKind::Split),
        SessionOp::AddMirror { .. } => Some(ToolKind::Mirror),
        // Each member is the refused commit's creation, written per member.
        SessionOp::EachMember(each) => committed_by(&each.op()),
        SessionOp::AddAssertion { .. }
        | SessionOp::AssertSolids { .. }
        | SessionOp::AssertMould { .. } => Some(ToolKind::Assertion),
        SessionOp::AddLoft { .. } | SessionOp::SetLoftMatch { .. } => Some(ToolKind::Loft),
        SessionOp::AddSweep { .. } => Some(ToolKind::Sweep),
        SessionOp::AddShell { .. } => Some(ToolKind::Shell),
        SessionOp::AddDraft { .. } => Some(ToolKind::Draft),
        // Two ops, one tool: the output choice picks the door, and
        // either one landing is this tool's edit committed. The blend
        // tool's kind choice does the same.
        SessionOp::AddPattern { .. } | SessionOp::AddFusedPattern { .. } => Some(ToolKind::Pattern),
        SessionOp::AddFillet { .. } | SessionOp::AddChamfer { .. } => Some(ToolKind::Blend),
        // ONE op for both selectors: the two doors mint the same op with
        // different payloads, so a landed `AddPart` is this tool's edit
        // whichever selector authored it.
        SessionOp::AddPart { .. } => Some(ToolKind::Part),
        // A revolve's axis is a line of its profile, picked by the tool
        // that picks it for a new one.
        SessionOp::AddRevolve { .. } => Some(ToolKind::RevolveAxis),
        SessionOp::AddScrew { .. } => Some(ToolKind::ScrewAxis),
        op if repoints_an_axis(op) => Some(ToolKind::RevolveAxis),
        SessionOp::Repick { .. } => Some(ToolKind::Repick),
        // What it is drawn on picks the op, a face or a datum.
        SessionOp::DrawOnFace { .. } | SessionOp::DrawOnDatum { .. } => {
            Some(ToolKind::ProfileOnFace)
        }
        // A labelled creation is its creation's commit, labelled.
        SessionOp::CreateLabelled { creation, .. } => committed_by(creation.op()),
        SessionOp::SetLabel { .. }
        | SessionOp::SetBoundShape { .. }
        | SessionOp::DrawFree { .. }
        | SessionOp::SetOpeningMode { .. }
        | SessionOp::SetProduct { .. }
        | SessionOp::AddToProduct { .. }
        | SessionOp::ProductIntoWorld
        | SessionOp::TakeFromProduct { .. }
        | SessionOp::RepointPlacements { .. }
        | SessionOp::AddMate { .. }
        | SessionOp::Place { .. }
        | SessionOp::SetBundle { .. }
        | SessionOp::PlaceAndSetBundle { .. }
        // select-pick: admitted — the tool table's arm, and `Tools::feed` reading picks
        | SessionOp::Select(_)
        | SessionOp::Follow(_)
        | SessionOp::Hover(_)
        | SessionOp::DeleteNode { .. }
        | SessionOp::RemoveConstraint { .. }
        | SessionOp::IntoOwnSpace { .. }
        | SessionOp::SetSlot { .. }
        | SessionOp::SetSlotVariable { .. }
        | SessionOp::DeclineOffer { .. }
        | SessionOp::ProveRange { .. }
        | SessionOp::SetSlotUnit { .. }
        | SessionOp::SetSlotExpression { .. }
        | SessionOp::NegateSlot { .. }
        | SessionOp::SetVariable { .. }
        | SessionOp::Recount { .. }
        | SessionOp::SetVariableUnit { .. }
        | SessionOp::SetVariableText { .. }
        | SessionOp::DeclareVar { .. }
        | SessionOp::DeclareInto { .. }
        | SessionOp::RenameVar { .. }
        | SessionOp::DeleteVar { .. }
        | SessionOp::BeginGesture { .. }
        | SessionOp::BeginVariableGesture { .. }
        | SessionOp::PreviewGesture { .. }
        | SessionOp::CommitGesture { .. }
        | SessionOp::PreviewVariableGesture { .. }
        | SessionOp::CommitVariableGesture { .. }
        | SessionOp::CancelGesture
        | SessionOp::Undo
        | SessionOp::Redo
        | SessionOp::CancelEvaluation
        | SessionOp::StopRange
        | SessionOp::Reevaluate
        | SessionOp::ReadFolder
        | SessionOp::Open(_)
        | SessionOp::OpenHanded(_)
        | SessionOp::Save(_)
        | SessionOp::Overwrite(_)
        | SessionOp::SaveAsNewDocument(_)
        | SessionOp::SaveAnyway(..)
        | SessionOp::SetBodyOn { .. }
        | SessionOp::ShowBefore { .. }
        | SessionOp::SetSpaceHidden { .. }
        | SessionOp::BeginFreeMove { .. }
        | SessionOp::PreviewFreeMove { .. }
        | SessionOp::CommitFreeMove { .. }
        | SessionOp::CancelFreeMove
        | SessionOp::NewDocument { .. }
        | SessionOp::AddProfile { .. }
        | SessionOp::AddPath { .. }
        | SessionOp::AddDatum { .. }
        | SessionOp::EditSteps { .. }
        | SessionOp::AddExtrude { .. }
        | SessionOp::AddTube { .. }
        | SessionOp::AddHollowTube { .. }
        | SessionOp::AddInstance { .. }
        | SessionOp::AcceptPartVersion { .. }
        // A finding's offer, drawn beside the finding, not a tool's edit.
        | SessionOp::AssertQuieting { .. } => None,
    }
}

/// Something a tool did on its own — a survival drop, or a pick it
/// declined — carrying which tool it was about, so the sentence a
/// chrome shows is composed once ([`ToolKind::says`]) rather than at
/// each call site.
///
/// **Not a [`PanelRefusal`], and not merged with one**: each arm
/// answers [`crate::frame::Retold`] for itself, and a survival drop
/// answers `Never` ([`crate::frame::tool_notice`]), where a panel's
/// refusal is uniformly `Again`. One type would put both answers
/// behind one door that could not tell them apart.
#[derive(Debug)]
pub enum ToolNotice {
    /// The placement editor lost a pick, or a pick opened nothing —
    /// its own event vocabulary, which degrades by STEP rather than by
    /// seat.
    Place(PlacementEvent),
    /// The blend tool has something to say about a pick or its
    /// target — its own event vocabulary, which is about a SET rather
    /// than about seats.
    Blend(BlendEvent),
    /// The shell tool has something to say about a face pick or its
    /// body: its own vocabulary, a list beside a body.
    Shell(FaceListEvent),
    /// The draft tool lost or declined its neutral plane or a wall.
    Draft(DraftEvent),
    /// The mirror tool lost its plane, a face or a variable, or
    /// declined a variable that is no plane.
    Mirror(PlaneEvent),
    /// The split tool lost its plane, a face or a variable, or declined
    /// a variable that is no plane.
    Split(PlaneEvent),
    /// The assertion tool lost a face seat.
    Assertion(AssertionEvent),
    /// The re-pick tool dropped or declined a pick, in its holder's
    /// words, said under the tool's name
    /// ([`crate::combine::RepickTool::name`]: **Draw on** at a frame).
    Repick(RepickEvent, String),
    /// The axis tool's node is gone, or a click picked no line.
    Axis(crate::axispick::By, AxisEvent),
    /// The profile-on-a-face tool let something it was drawn on go.
    OnFace(OnFaceEvent),
    /// A seated tool lost a pick.
    Seated {
        /// Which tool.
        tool: ToolKind,
        /// What it lost.
        event: SeatEvent,
    },
    /// A viewport click aimed at the open tool met nothing of the kinds
    /// it picks ([`Tools::pick_kinds_choosing`]), so the tool took no
    /// pick.
    Missed {
        /// The open tool.
        tool: ToolKind,
        /// The kinds the cursor could pick.
        kinds: PickKinds,
    },
}

/// The seated arm says the node its event carries (`SpokenNode`, kept
/// by [`Tools::respeak`]); the blend arm's event holds bare ids, and a
/// dropped face pick is said by the speaker, a node it does not hold as
/// the tool kept it.
impl Say for ToolNotice {
    fn say(&self, f: &mut editor_core::Sentence, by: Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Place(event) => ToolKind::Place.says_into(f, Said(event, by)),
            Self::Blend(event) => ToolKind::Blend.says_into(f, Said(event, by)),
            Self::Shell(event) => ToolKind::Shell.says_into(f, Said(event, by)),
            Self::Draft(event) => ToolKind::Draft.says_into(f, Said(event, by)),
            Self::Mirror(event) => ToolKind::Mirror.says_into(f, Said(event, by)),
            Self::Split(event) => ToolKind::Split.says_into(f, Said(event, by)),
            Self::Assertion(event) => ToolKind::Assertion.says_into(f, Said(event, by)),
            Self::Repick(event, tool) => compose_into(tool, f, Said(event, by)),
            Self::Axis(by_, event) => by_.tool().says_into(f, Said(event, by)),
            Self::OnFace(event) => ToolKind::ProfileOnFace.says_into(f, Said(event, by)),
            Self::Seated { tool, event } => tool.says_into(f, Said(event, by)),
            Self::Missed { tool, kinds } => tool.says_into(
                f,
                format_args!("{} under the cursor — no pick taken", kinds.nothing()),
            ),
        }
    }
}

/// The sentence a panel speaks: its name, then what it has to say.
/// **`text` with its first letter capitalised**, as a label that opens
/// a line reads.
pub(crate) fn capitalised(text: &str) -> String {
    let (first, rest) = text.split_at(text.chars().next().map_or(0, char::len_utf8));
    format!("{}{rest}", first.to_uppercase())
}

pub(crate) fn compose(name: &str, what: &impl crate::nodes::Plain) -> String {
    format!("{name}: {what}")
}

/// [`compose`], into a sentence: `what` keeps its mentions.
fn compose_into(
    name: &str,
    out: &mut editor_core::Sentence,
    what: impl pncad::document::Put,
) -> core::fmt::Result {
    pncad::document::say!(out, format_args!("{name}: "), what)
}

vocabulary! {
    /// **A panel or field that commits and is not one of the modal
    /// tools** ([`ToolKind`]), named by what it does: the extrude and
    /// revolve buttons
    /// beside a selected profile, the profile editor, and the label
    /// field a create form and the properties pane each carry.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub enum FormKind {
        /// The extrude button beside a selected profile.
        Extrude,
        /// The revolve button beside a selected profile.
        Revolve,
        /// The New tube buttons.
        Tube,
        /// The profile editor.
        EditSteps,
        /// A node's label field, on a create form or in the properties
        /// pane.
        Label,
    }

    /// Every form, for the suites that sweep them.
    pub const ALL;
}

impl FormKind {
    /// The form's name, as its sentences open.
    pub fn label(self) -> &'static str {
        match self {
            Self::Extrude => "extrude",
            Self::Revolve => "revolve",
            Self::Tube => "tube",
            Self::EditSteps => "edit profile",
            Self::Label => "label",
        }
    }

    /// **This form's button refusing**, as the value
    /// [`crate::frame::tool_news`] takes.
    pub fn refuses(self, why: &impl crate::nodes::Plain) -> PanelRefusal {
        PanelRefusal::new(Panel::Form(self), why)
    }
}

/// Which panel refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Panel {
    Tool(ToolKind),
    Form(FormKind),
}

impl Panel {
    /// The name its sentences open with: a tool's noun, as a tool; a
    /// form's name as it is.
    fn name(self) -> String {
        match self {
            Self::Tool(kind) => kind.name(),
            Self::Form(form) => form.label().to_owned(),
        }
    }
}

/// **What a panel's button refused, and which panel's it was** — the
/// value [`crate::frame::tool_news`] takes. Built only by
/// [`ToolKind::refuses`] and [`FormKind::refuses`].
///
/// **What the type pins**: the sentence opens with a panel's name, and
/// the door it reaches answers [`crate::frame::Subject::Document`] and
/// [`crate::frame::Retold::Again`]. **What it does not**: the words
/// after the name — `refuses` takes any `Display`, so whether they are
/// the panel's own refusal is the call site's.
///
/// **Not a [`ToolNotice`]**, and not merged with one: a panel's refusal
/// is uniformly `Again` — the same click says it again — where a tool
/// event answers [`crate::frame::Retold`] per arm and a survival drop
/// answers `Never`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelRefusal {
    panel: Panel,
    why: String,
}

impl PanelRefusal {
    fn new(panel: Panel, why: &impl crate::nodes::Plain) -> Self {
        Self {
            panel,
            why: why.to_string(),
        }
    }
}

impl core::fmt::Display for PanelRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self { panel, why } = self;
        f.write_str(&compose(&panel.name(), why))
    }
}

/// The sentence where no document is at hand, as the viewer writes
/// plain text ([`crate::nodes::display_said`]): a node no document says
/// is words, its tag never shown.
impl core::fmt::Display for ToolNotice {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // docless-speaker: admitted — a type's `Display` (`display_said(self, Speaker::TAG, f)`):
        // its spelling with no document, which no pane paints; a painted surface says the value by
        // its document (`Said`), and the painted-run check reads what it paints
        crate::nodes::display_said(self, Speaker::TAG, f)
    }
}

impl ToolNotice {
    /// **The sentence the line shows**: each bare id said from the
    /// landed document the tool's picks and loads were read off, each
    /// name within its table in that document's evaluation
    /// ([`Speaker::within`]); with nothing landed, a node is words
    /// ([`crate::nodes::by_tag_text`]), never its tag.
    pub fn said(&self, landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>) -> String {
        crate::nodes::said_landed(
            landed.map(|(doc, _)| doc),
            &Said(self, crate::frame::landed_speaker(landed)).sentence(),
        )
    }
}

/// **Which tool is open, and its state** — one variant per kind, so
/// the open tool is a single value rather than one optional value per
/// tool, and "two tools open" has no spelling.
#[derive(Debug, Clone, PartialEq)]
pub enum OpenTool {
    /// The Place tool: the placement editor.
    Place(PlacementEditor),
    /// The boolean tool.
    Boolean(BooleanTool),
    /// The split tool.
    Split(SplitTool),
    /// The pattern tool.
    Pattern(PatternTool),
    /// The blend tool.
    Blend(BlendTool),
    /// The part tool.
    Part(PartTool),
    /// The mirror tool.
    Mirror(MirrorTool),
    /// The assertion tool.
    Assertion(AssertionTool),
    /// The loft tool.
    Loft(LoftTool),
    /// The sweep tool.
    Sweep(SweepTool),
    /// The shell tool, open.
    Shell(ShellTool),
    /// The draft tool.
    Draft(DraftTool),
    /// The re-pick tool, opened on one slot of a live node.
    Repick(RepickTool),
    /// The axis tool, opened on a profile, an outline, a revolve or a screw.
    Axis(AxisTool),
    /// The profile-on-a-face tool.
    ProfileOnFace(OnFaceTool),
}

/// **A way out of the open tool**, which decides whether the boolean
/// tool waiting behind the placement editor
/// ([`Tools::edit_in_the_way`]) goes too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// [`Tools::close`]: the waiting tool opens again.
    Close,
    /// Another tool of this kind opens. The waiting tool waits on behind
    /// a placement editor, and is what a boolean tool opens as.
    Open(ToolKind),
    /// [`Tools::leave`].
    Leave,
}

/// **What was let go of and is not yet said.**
#[derive(Debug)]
enum Left {
    /// A tool left holding picks, said by the document on screen as they
    /// are said ([`Tools::take_dropped`]).
    Picks(Box<OpenTool>),
    /// Changes, as their editor said them.
    Changes(Lost),
}

/// The changes the placement editor holds on `said`.
fn placement_changes(said: &crate::nodes::Named) -> Lost {
    Lost::Changes {
        said: said.to_string(),
        editor: Editor::Placement,
    }
}

/// The landed document and its evaluation, which picks are said over;
/// `None` for picks said as their tool kept them.
type Landed<'a> = Option<(&'a Doc<ProfileProgram>, &'a Evaluation<f64>)>;

impl OpenTool {
    /// **What leaving this tool for `why` lets go of**, said over `landed`:
    /// the one answer, read by each way out before and after. The
    /// placement editor's is a change the document does not hold
    /// ([`PlacementEditor::closing_loses`]); every other tool's is its
    /// picks, nothing having been made of them. `None` where it holds
    /// nothing, or keeps it: the profile-on-a-face tool keeps what it was
    /// drawn on for its next opening ([`OnFaceTool::at_rest`]), but over
    /// another document.
    fn leaving_loses(&self, why: DropWhy, landed: Landed<'_>) -> Option<Lost> {
        let by = crate::frame::landed_speaker(landed);
        let said = |sentence: &pncad::document::Sentence| {
            crate::nodes::said_landed(landed.map(|(doc, _)| doc), sentence)
        };
        let each = |seated: Vec<crate::seats::Seated>| {
            seated
                .into_iter()
                .filter_map(|(role, held)| {
                    Some(LostPick {
                        count: 1,
                        said: format!("{role} ({})", said(&held?)),
                    })
                })
                .collect::<Vec<_>>()
        };
        let counted = |count: usize, noun: &str| {
            let s = if count == 1 { "" } else { "s" };
            format!("{count} {noun}{s}")
        };
        let body = |node| {
            said(&crate::seats::pick_said(
                by,
                node,
                &crate::seats::Port::ALONE,
                crate::seats::Seat::ShelledBody,
            ))
        };
        let mut name = self.kind().name();
        let picks = match self {
            // Its click commits.
            Self::Axis(_) => return None,
            Self::Place(tool) => {
                return tool.closing_loses().map(placement_changes);
            }
            Self::Boolean(tool) => each(tool.seated(by)),
            Self::Split(tool) => each(tool.seated(by)),
            Self::Mirror(tool) => each(tool.seated(by)),
            Self::Pattern(tool) => each(crate::seats::seated(tool.seats(), by)),
            Self::Part(tool) => each(crate::seats::seated(tool.seats(), by)),
            Self::Sweep(tool) => each(crate::seats::seated(tool.seats(), by)),
            Self::Assertion(tool) => {
                let mut picks = each(tool.seated(by));
                if let Some(mould) = tool.mould()
                    && let Some(faces) =
                        (picks.last_mut()).filter(|_| !mould.faces().picks().is_empty())
                {
                    faces.count = mould.faces().picks().len();
                }
                picks
            }
            Self::Loft(tool) => {
                let mut picks = match tool.loft() {
                    Some(_) => Vec::new(),
                    None => each(tool.seated(by)),
                };
                picks.extend(tool.match_made(by).map(|(count, made)| LostPick {
                    count,
                    said: said(&made),
                }));
                picks
            }
            Self::Blend(tool) => tool
                .spoken_target()
                .map(|target| LostPick {
                    count: tool.count(),
                    said: format!("{} on {}", counted(tool.count(), "edge"), body(target)),
                })
                .into_iter()
                .collect(),
            Self::Shell(ShellTool { faces: tool, .. }) => tool
                .spoken_target()
                .map(|target| {
                    let body = body(target);
                    let faces = tool.faces().len();
                    LostPick {
                        count: tool.count(),
                        said: match faces {
                            0 => format!("{} ({body})", crate::seats::Seat::ShelledBody.name()),
                            _ => format!("{} on {body}", counted(faces, "face")),
                        },
                    }
                })
                .into_iter()
                .collect(),
            Self::Draft(tool) => {
                let mut picks = each(tool.seated(by));
                if let Some(walls) = picks.last_mut().filter(|_| tool.walls().target().is_some()) {
                    walls.count = tool.walls().picks().len();
                }
                picks
            }
            Self::Repick(tool) => {
                name = tool.name();
                let mut picks = each(vec![tool.seated(by)]);
                for pick in &mut picks {
                    pick.count = tool.count();
                }
                picks
            }
            Self::ProfileOnFace(tool) => {
                let held = |role: &str, said: String| LostPick {
                    count: 1,
                    said: format!("{role} ({said})"),
                };
                let on = (why == DropWhy::DocumentMoved)
                    .then(|| {
                        let on = match (tool.face(), tool.datum()) {
                            (Some(face), _) => Said(face, by).sentence(),
                            (None, Some(datum)) => pncad::document::sentence!(by.mention(datum)),
                            (None, None) => return None,
                        };
                        Some(held(crate::seats::FaceRole::DrawnOn.name(), said(&on)))
                    })
                    .flatten();
                let trace = tool
                    .trace()
                    .map(|face| held("face to trace", said(&Said(face, by).sentence())));
                on.into_iter().chain(trace).collect()
            }
        };
        (!picks.is_empty()).then_some(Lost::Picks { tool: name, picks })
    }

    /// The tool of `kind`, holding nothing; `None` for the re-pick tool,
    /// which is opened on a slot ([`Tools::open_repick`]), and the axis
    /// tool, opened on a node ([`Tools::open_axis`]): neither has a state
    /// of its own without one.
    fn fresh(kind: ToolKind) -> Option<Self> {
        Some(match kind {
            ToolKind::Place => Self::Place(PlacementEditor::new()),
            ToolKind::Boolean => Self::Boolean(BooleanTool::new()),
            ToolKind::Split => Self::Split(SplitTool::new()),
            ToolKind::Pattern => Self::Pattern(PatternTool::new()),
            ToolKind::Blend => Self::Blend(BlendTool::new()),
            ToolKind::Part => Self::Part(PartTool::new()),
            ToolKind::Mirror => Self::Mirror(MirrorTool::new()),
            ToolKind::Assertion => Self::Assertion(AssertionTool::new()),
            ToolKind::Loft => Self::Loft(LoftTool::default()),
            ToolKind::Sweep => Self::Sweep(SweepTool::default()),
            ToolKind::Shell => Self::Shell(ShellTool::new()),
            ToolKind::Draft => Self::Draft(DraftTool::default()),
            ToolKind::ProfileOnFace => Self::ProfileOnFace(OnFaceTool::default()),
            ToolKind::Repick | ToolKind::RevolveAxis | ToolKind::ScrewAxis => return None,
        })
    }

    /// **Whether this tool has a use for what `selection` picks**: what
    /// [`Tools::open_on`] opens on. Narrower than what a click seats: a
    /// profile clicked is seated as a boolean's member, for the commit to
    /// refuse in words, while a tool opened with that profile left selected
    /// opens empty. It is asked by the kind a seat wants
    /// ([`crate::seats::Seat::wants`]), and of nothing the person picks.
    ///
    /// The re-pick tool and the profile-on-a-face tool answer `false`:
    /// each opens on what it was opened for ([`Tools::open_repick`], and
    /// the create bar's own latch).
    fn has_a_use_for(&self, doc: &Doc<ProfileProgram>, selection: &Selection) -> bool {
        use crate::seats::{Seat, has_a_use};
        let seats = |seat: Seat| has_a_use(doc, selection, seat.wants());
        let plane = || match selection {
            Selection::Face(_) => true,
            Selection::Variable(var) => doc.var(*var).is_some_and(|var| {
                matches!(
                    var.kind(),
                    pncad::document::VarKind::Plane | pncad::document::VarKind::Frame
                )
            }),
            Selection::Node(node) => datum_frame(doc, *node).is_some(),
            Selection::None | Selection::Body(_) | Selection::Edge(_) | Selection::Vertex(_) => {
                false
            }
        };
        match self {
            Self::Place(_) => PlacementEditor::opens_on(doc, selection),
            Self::Boolean(_) => seats(Seat::Member),
            Self::Pattern(_) => seats(Seat::PatternBody),
            Self::Part(_) => seats(Seat::PartInstance),
            Self::Loft(_) => seats(Seat::LoftSection),
            Self::Sweep(_) => seats(Seat::Profile) || seats(Seat::Path),
            Self::Split(_) => plane() || seats(Seat::SplitTarget),
            Self::Mirror(_) => plane() || seats(Seat::MirrorBody),
            Self::Assertion(_) => seats(Seat::AssertedFirst),
            Self::Blend(_) => selection.edge().is_some(),
            // Its first pick is the neutral plane.
            Self::Draft(_) => plane(),
            Self::Shell(_) => match selection {
                Selection::Face(_) => true,
                Selection::Node(_) => seats(Seat::ShelledBody),
                // The insert reads one body of several by its open faces'
                // names, and with none open reads the first.
                Selection::Body(_)
                | Selection::None
                | Selection::Edge(_)
                | Selection::Vertex(_)
                | Selection::Variable(_) => false,
            },
            Self::Repick(_) | Self::Axis(_) | Self::ProfileOnFace(_) => false,
        }
    }

    /// **The pick the tool opened on, let go of where `pick` is the same
    /// thing**, the picks after it closed up, so that feeding `pick` next
    /// seats it once, where the person picked it. Answers whether it was.
    /// Only a tool whose picks add up needs it: every other replaces what
    /// a seat held, or takes an entity picked again as let go of.
    fn repicks(&mut self, opened_on: &Selection, pick: &Selection) -> bool {
        let Some(node) = opened_on.seat_node().filter(|_| same_body(opened_on, pick)) else {
            return false;
        };
        match self {
            Self::Boolean(tool) => tool.drop_pick(node),
            Self::Loft(tool) => tool.drop_pick(node),
            // Two faces of one body are two things to measure between.
            // A claim about a mould lets go of what is picked again.
            Self::Assertion(tool) if tool.mould().is_some() => false,
            Self::Assertion(tool) => {
                (opened_on == pick || opened_on.face().is_none()) && tool.drop_pick(node)
            }
            Self::Place(_)
            | Self::Split(_)
            | Self::Mirror(_)
            | Self::Pattern(_)
            | Self::Part(_)
            | Self::Sweep(_)
            | Self::Blend(_)
            | Self::Shell(_)
            | Self::Draft(_)
            | Self::Repick(_)
            | Self::Axis(_)
            | Self::ProfileOnFace(_) => false,
        }
    }

    /// **The set of edges or faces it holds**, each as the pick of it, which
    /// a second click lets go of; empty for a tool that holds no set.
    fn set(&self) -> Vec<Selection> {
        let edges = |tool: &BlendTool| {
            let held = tool.held_edges();
            (held.iter())
                .flat_map(|held| {
                    held.names.iter().map(|name| {
                        Selection::Edge(crate::session::EdgeSelection {
                            name: name.clone(),
                            node: held.node,
                            body: held.body,
                        })
                    })
                })
                .collect()
        };
        let faces = |tool: &crate::facelist::FaceList| {
            (tool.picks().iter().cloned())
                .map(Selection::Face)
                .collect()
        };
        match self {
            Self::Blend(tool) => edges(tool),
            Self::Shell(tool) => faces(&tool.faces),
            Self::Draft(tool) => {
                let mut held = faces(tool.walls());
                held.extend(tool.neutral_face().cloned().map(Selection::Face));
                held
            }
            Self::Assertion(tool) => tool.mould().map_or_else(Vec::new, |mould| {
                let mut held = faces(mould.faces());
                held.extend(mould.pull_face().cloned().map(Selection::Face));
                held
            }),
            Self::Repick(tool) => (tool.edges().map(edges))
                .or(tool.faces().map(faces))
                .unwrap_or_default(),
            Self::Place(_)
            | Self::Boolean(_)
            | Self::Split(_)
            | Self::Pattern(_)
            | Self::Part(_)
            | Self::Mirror(_)
            | Self::Loft(_)
            | Self::Sweep(_)
            | Self::Axis(_)
            | Self::ProfileOnFace(_) => Vec::new(),
        }
    }

    /// Which kind this is — the vocabulary the rules that do not need
    /// the tool's own state are addressed in.
    pub fn kind(&self) -> ToolKind {
        match self {
            Self::Place(_) => ToolKind::Place,
            Self::Boolean(_) => ToolKind::Boolean,
            Self::Split(_) => ToolKind::Split,
            Self::Pattern(_) => ToolKind::Pattern,
            Self::Blend(_) => ToolKind::Blend,
            Self::Part(_) => ToolKind::Part,
            Self::Mirror(_) => ToolKind::Mirror,
            Self::Assertion(_) => ToolKind::Assertion,
            Self::Loft(_) => ToolKind::Loft,
            Self::Sweep(_) => ToolKind::Sweep,
            Self::Shell(_) => ToolKind::Shell,
            Self::Draft(_) => ToolKind::Draft,
            Self::Repick(_) => ToolKind::Repick,
            Self::Axis(tool) => tool.by().tool(),
            Self::ProfileOnFace(_) => ToolKind::ProfileOnFace,
        }
    }
}

/// Whether two selections are on one body: one whose body is not said, as
/// a node picked in the graph, is on any of its node's.
fn same_body(a: &Selection, b: &Selection) -> bool {
    a.seat_node().is_some()
        && a.seat_node() == b.seat_node()
        && match (a.seat_body(), b.seat_body()) {
            (Some(a), Some(b)) => a == b,
            (None, _) | (_, None) => true,
        }
}

/// **The one guard every seated tool's pick shares.** A seated tool
/// takes [`Selection::seat_node`] and nothing else — a graph click
/// directly, a face or edge pick as the node whose DRAWN body the ray
/// met — so a selection carrying no node is a click that tool does not
/// see. The arms of [`Tools::feed`] that hold seats name the tool and
/// share this; none of them re-spells it.
///
/// **Not [`Selection::node`]**, which is the recipe graph's question —
/// the feature that MADE the face. On a moved copy or a filleted body
/// that is a node upstream of what was clicked, and a seat fed it
/// authors against geometry the user did not pick.
fn on_node_pick(selection: &Selection, pick: impl FnOnce(RecipeNodeId)) {
    if let Some(node) = selection.seat_node() {
        pick(node);
    }
}

/// [`on_node_pick`] with the output body a viewport pick hit, which a
/// body seat reads by port when the node defines several.
fn on_body_pick(selection: &Selection, pick: impl FnOnce(RecipeNodeId, Option<u32>)) {
    if let Some(node) = selection.seat_node() {
        pick(node, selection.seat_body());
    }
}

/// The modal tools as one value: at most one is open, and the open one
/// is the only one the selection stream reaches.
///
/// **The read door hands a tool back by value iff that tool is
/// `Copy`.** The seated tools are small `Copy` values and answer by
/// value; the placement editor holds picked faces and the blend tool holds a
/// SET of edges, so those two answer by reference. That is the whole
/// rule, and the accessors below name which side of it they are on
/// rather than each re-arguing it.
///
/// **One leaving rule** (`Tools::put`): `open` has one writer, so what a
/// tool held as it closed is said whichever way it was closed, but for
/// its own commit ([`Tools::committed`]), which lets go of nothing.
#[derive(Debug, Default)]
pub struct Tools {
    /// The open tool; written by `Self::swap` alone.
    open: Option<OpenTool>,
    /// What the open tool was opened on ([`Self::open_on`]), `None` for
    /// one opened holding nothing or for what it was opened for.
    opened_on: Option<OpenedOn>,
    /// The boolean tool the open placement editor was opened from
    /// ([`Self::edit_in_the_way`]), its picks and operation with it: open
    /// again when the editor closes.
    aside: Option<BooleanTool>,
    /// What the profile-on-a-face tool holds while it is closed
    /// ([`OnFaceTool::at_rest`]): empty while it is open.
    on_face_rest: OnFaceTool,
    /// The tools left holding what goes with them, and why, not yet said
    /// ([`Self::take_dropped`]).
    left: Vec<(Left, DropWhy)>,
    /// The picks last fed that a row of the open placement editor took
    /// ([`Self::take_answered`]).
    answered: Vec<Selection>,
    /// The edges and faces of a set just let go of
    /// ([`Self::take_let_go`]).
    let_go: Vec<Selection>,
    /// The kind of the mate row a datum being made opens its editor with
    /// ([`Self::awaiting_datum`]).
    datum_kind: Option<pncad::document::VarKind>,
    /// The face selected when it was asked for, which that row reads on
    /// its far side ([`Self::awaiting_datum`]).
    datum_face: Option<crate::session::FaceSelection>,
    /// Whether a person asked for what the pane edits since the last frame
    /// ([`Self::show`]).
    asked: bool,
}

/// **What a tool was opened on** ([`Tools::open_on`]).
#[derive(Clone, Debug, PartialEq)]
struct OpenedOn {
    /// The selection as the tool opened.
    selection: Selection,
    /// How far it has got.
    stage: Stage,
}

/// How far what a tool was opened on has got ([`OpenedOn`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stage {
    /// Not fed yet: [`Tools::feed_drawn`] feeds it first.
    Waiting,
    /// Offered rather than fed, since the pick would write to the
    /// document ([`Tools::place_offered`]): the tool holds nothing.
    Offered,
    /// Fed, and nothing picked since: what the tool holds is the
    /// selection, which stays, so no work of the person's goes with it.
    Alone,
    /// The person has picked since.
    PickedSince,
}

/// **What the Properties pane edits**: one thing, so a click has one
/// reader. Derived from the open tool and the selection
/// ([`Tools::edited`]) and held by nothing that outlives a frame, but
/// for the pane's hold, which compares it with the last frame's.
#[derive(Clone, Debug, PartialEq)]
pub enum Edited {
    /// The open tool, whatever is selected: a click is its pick.
    Tool(ToolKind),
    /// With no tool open, the selection.
    Selection(Selection),
}

impl Default for Edited {
    fn default() -> Self {
        Self::Selection(Selection::None)
    }
}

impl Edited {
    /// The node whose own values the pane edits: the selection's, and
    /// none under a tool.
    pub fn node(
        &self,
        doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ) -> Option<RecipeNodeId> {
        match self {
            Self::Tool(_) => None,
            Self::Selection(selection) => selection.node(doc),
        }
    }
}

impl Tools {
    /// No tool open.
    pub fn new() -> Self {
        Self::default()
    }

    /// **Open one tool, closing whatever was open.**
    ///
    /// Opening the tool that is already open starts it over: the value
    /// is replaced, so its held picks go, said as any others are. Its
    /// entry in the create bar's menus does that. The FORM fields (an
    /// angle, a count) are drafts living outside the tool and are
    /// untouched either way.
    ///
    /// The re-pick tool is opened on its slot ([`Self::open_repick`]):
    /// opened by kind it has no slot to hold a pick for, so this closes
    /// what was open and opens nothing. The profile-on-a-face tool opens
    /// on what it was last drawn on ([`OnFaceTool::at_rest`]), and a
    /// boolean tool waiting behind the placement editor
    /// ([`Self::edit_in_the_way`]) as it was.
    pub fn open(&mut self, kind: ToolKind) {
        self.show();
        let waiting = match kind {
            ToolKind::Boolean => self.aside.take(),
            _ => None,
        };
        self.put(
            waiting.map_or_else(
                || OpenTool::fresh(kind),
                |tool| Some(OpenTool::Boolean(tool)),
            ),
            DropWhy::ToolOpened,
        );
    }

    /// **Open one tool on what is selected**: [`Self::open`], and
    /// `selection` is its first pick where it has a use for it
    /// ([`OpenTool::has_a_use_for`]). It is fed as a click on it is, by the
    /// next [`Self::feed_drawn`] and ahead of that frame's own picks, and
    /// where it is not taken the tool is as [`Self::open`] leaves it.
    ///
    /// Every tool opened by its kind opens so, whichever kind. A tool
    /// opened for something keeps that instead: a boolean tool that was
    /// waiting comes back as it was, and [`Self::open_repick`],
    /// [`Self::open_placement`] and [`Self::open_assertion`] hand over
    /// what they hold.
    ///
    /// **Opening a tool writes nothing to the document.** The Place tool's
    /// first pick of a body is its commit as well, so a body it is opened
    /// on is offered on a press instead ([`Self::place_offered`]).
    ///
    /// **What it was opened on is not a pick the person made**: closing
    /// the tool with that alone held loses nothing (`Self::lost`), and a
    /// later click on the same thing in a tool whose picks add up seats it
    /// once, where that click would have (`OpenTool::repicks`). In a tool
    /// where a second click lets go of what a first took (a blend's edge, a
    /// shell's face), a click on what it opened on lets go of it: the panel
    /// and the picture show it held.
    pub fn open_on(&mut self, kind: ToolKind, selection: &Selection) {
        let waiting = kind == ToolKind::Boolean && self.aside.is_some();
        self.open(kind);
        if !waiting && self.open.is_some() && *selection != Selection::None {
            self.opened_on = Some(OpenedOn {
                selection: selection.clone(),
                stage: Stage::Waiting,
            });
        }
    }

    /// Whether the open tool was opened on a selection it has not been
    /// fed yet, which the next [`Self::feed_drawn`] does.
    pub fn opening(&self) -> bool {
        self.opened_on
            .as_ref()
            .is_some_and(|on| on.stage == Stage::Waiting)
    }

    /// **What the open tool was opened on is not fed to it** where `lacks`
    /// names a node whose body it is drawn in the place of, as a click on it
    /// would not be: that node.
    pub fn refuse_opening(
        &mut self,
        lacks: impl FnOnce(&Selection) -> Option<RecipeNodeId>,
    ) -> Option<RecipeNodeId> {
        let node = (self.opened_on.as_ref())
            .filter(|on| on.stage == Stage::Waiting)
            .and_then(|on| lacks(&on.selection))?;
        self.opened_on = None;
        Some(node)
    }

    /// Whether the open tool holds only what it was opened on, or, for the
    /// re-pick tool, what its slot reads, however it came to hold that.
    fn untouched(&self) -> bool {
        if let Some(tool) = self.repick() {
            return tool.holds_its_read();
        }
        self.opened_on
            .as_ref()
            .is_some_and(|on| on.stage != Stage::PickedSince)
    }

    /// **Every pick of the open tool dropped**, and with them what it was
    /// opened on: what is picked next is picked as in a tool opened empty.
    /// Only a tool holding a list has a way to; for another it does nothing.
    pub fn clear_picks(&mut self) {
        let before = self.open.clone();
        match &mut self.open {
            Some(OpenTool::Boolean(tool)) => tool.clear(),
            Some(OpenTool::Loft(tool)) => tool.clear(),
            Some(OpenTool::Blend(tool)) => tool.clear(),
            Some(OpenTool::Shell(tool)) => tool.faces.clear(),
            Some(OpenTool::Draft(tool)) => tool.clear(),
            // Its two seats are replaced by the next picks.
            Some(OpenTool::Assertion(tool)) => match tool.mould_mut() {
                Some(mould) => *mould = crate::mouldtool::MouldSeats::default(),
                None => return,
            },
            Some(OpenTool::Repick(tool)) => {
                if !tool.clear() {
                    return;
                }
            }
            None
            | Some(
                OpenTool::Place(_)
                | OpenTool::Part(_)
                | OpenTool::Split(_)
                | OpenTool::Pattern(_)
                | OpenTool::Mirror(_)
                | OpenTool::Sweep(_)
                | OpenTool::Axis(_)
                | OpenTool::ProfileOnFace(_),
            ) => return,
        }
        self.lets_go_of(before.as_ref());
        self.opened_on = None;
    }

    /// Notes what the open tool's set holds no more of what `before` held.
    fn lets_go_of(&mut self, before: Option<&OpenTool>) {
        let held = self.open.as_ref().map(OpenTool::set).unwrap_or_default();
        let before = before.map(OpenTool::set).unwrap_or_default();
        self.let_go
            .extend(before.into_iter().filter(|pick| !held.contains(pick)));
    }

    /// **The edges and faces a second click, or `Clear picks`, let go of
    /// since last asked**, handed over: one that is the selection too gives
    /// way to its body, or its mark would pass for a held one's.
    pub(crate) fn take_let_go(&mut self) -> Vec<Selection> {
        core::mem::take(&mut self.let_go)
    }

    /// The person made a choice of the open tool's picks.
    fn picked(&mut self) {
        if let Some(on) = &mut self.opened_on {
            on.stage = Stage::PickedSince;
        }
    }

    /// **What leaving `tool` for `why` loses the person**: what it lets
    /// go of ([`OpenTool::leaving_loses`]), but for the picks of a tool
    /// that is `untouched` ([`Self::open_on`]), which nobody made. A
    /// change made from there is the person's.
    fn lost(tool: &OpenTool, untouched: bool, why: DropWhy, landed: Landed<'_>) -> Option<Lost> {
        tool.leaving_loses(why, landed)
            .filter(|lost| !untouched || matches!(lost, Lost::Changes { .. }))
    }

    /// **What the open tool holds**, said as it kept it: the same for as
    /// long as it holds the same, whatever lands meanwhile.
    pub fn holding(&self) -> Option<Lost> {
        self.open.as_ref()?.leaving_loses(DropWhy::Closed, None)
    }

    /// **`next` open in place of what was: the one leaving rule.** Every
    /// way a tool closes with its work undone goes through here, so what
    /// it holds is let go of, for `why`, in one place, and kept to be
    /// said ([`OpenTool::leaving_loses`]). A boolean tool waiting behind
    /// the placement editor waits on while `next` is a placement editor
    /// too, and is let go of with it where it is not.
    fn put(&mut self, next: Option<OpenTool>, why: DropWhy) {
        let waiting = match next {
            Some(OpenTool::Place(_)) => None,
            _ => self.aside.take(),
        };
        let untouched = self.untouched();
        let open = self.swap(next).map(|tool| (tool, untouched));
        let waiting = waiting.map(|tool| (OpenTool::Boolean(tool), false));
        for (tool, untouched) in open.into_iter().chain(waiting) {
            match Self::lost(&tool, untouched, why, None) {
                Some(Lost::Picks { .. }) => self.left.push((Left::Picks(Box::new(tool)), why)),
                Some(changes @ Lost::Changes { .. }) => {
                    self.left.push((Left::Changes(changes), why));
                }
                None => {}
            }
        }
    }

    /// `next` open in place of what was, which is handed back.
    fn swap(&mut self, next: Option<OpenTool>) -> Option<OpenTool> {
        self.opened_on = None;
        let was = core::mem::replace(&mut self.open, next);
        if let Some(OpenTool::ProfileOnFace(tool)) = &was {
            self.on_face_rest = tool.clone().at_rest();
        }
        if let Some(OpenTool::ProfileOnFace(tool)) = &mut self.open {
            *tool = core::mem::take(&mut self.on_face_rest);
        }
        was
    }

    /// **The open tool's edit committed**: it closes, and what it held is
    /// in the document, so nothing is let go of. A boolean tool waiting
    /// behind the placement editor opens again, as in [`Self::close`].
    pub fn committed(&mut self) {
        let waiting = self.aside.take();
        self.swap(waiting.map(OpenTool::Boolean));
    }

    /// **What leaving the open tool by `way` would let go of**, said over
    /// `landed`: what the hover of every control that leaves it says
    /// beforehand. The waiting boolean tool's picks are among it where
    /// `way` does not bring it back or leave it waiting.
    pub fn leaving_loses(&self, way: Way, landed: Landed<'_>) -> Vec<Lost> {
        let open = self
            .open
            .as_ref()
            .and_then(|tool| Self::lost(tool, self.untouched(), DropWhy::Closed, landed));
        let waiting = match way {
            Way::Close | Way::Open(ToolKind::Boolean | ToolKind::Place) => None,
            Way::Open(_) | Way::Leave => self
                .aside
                .clone()
                .and_then(|tool| OpenTool::Boolean(tool).leaving_loses(DropWhy::Closed, landed)),
        };
        open.into_iter().chain(waiting).collect()
    }

    /// **The placement in a combine's way opened in its editor** by
    /// `open`, the boolean tool waiting behind it: what is picked is not
    /// lost to the edit that lets it land. Answers `open`'s news; where
    /// `open` opened nothing the boolean tool is open as it was.
    pub fn edit_in_the_way(
        &mut self,
        open: impl FnOnce(&mut Self) -> Option<crate::frame::Message>,
    ) -> Option<crate::frame::Message> {
        if let Some(OpenTool::Boolean(tool)) = &self.open {
            self.aside = Some(tool.clone());
            self.swap(None);
        }
        let news = open(self);
        if self.open.is_none() {
            self.committed();
        }
        news
    }

    /// The boolean tool waiting behind the placement editor
    /// ([`Self::edit_in_the_way`]).
    pub(crate) fn waiting(&self) -> Option<&BooleanTool> {
        self.aside.as_ref()
    }

    /// Whether something let go of is waiting to be said.
    pub fn has_dropped(&self) -> bool {
        !self.left.is_empty()
    }

    /// **What the tools left let go of since last asked**, for the status
    /// line, said over `landed`; or as the tool kept it where the document
    /// it was picked in is no longer that one.
    #[must_use = "what was let go of is only reported if it is said"]
    pub fn take_dropped(&mut self, landed: Landed<'_>) -> Vec<Dropped> {
        core::mem::take(&mut self.left)
            .into_iter()
            .filter_map(|(left, why)| {
                let landed = landed.filter(|_| why != DropWhy::DocumentMoved);
                let lost = match left {
                    Left::Picks(tool) => tool.leaving_loses(why, landed)?,
                    Left::Changes(lost) => lost,
                };
                Some(Dropped { lost, why })
            })
            .collect()
    }

    /// The open profile-on-a-face tool, by reference (the read-door
    /// rule on [`Tools`]).
    pub fn on_face(&self) -> Option<&OnFaceTool> {
        match &self.open {
            Some(OpenTool::ProfileOnFace(tool)) => Some(tool),
            _ => None,
        }
    }

    /// The open profile-on-a-face tool, mutably: the door its latch
    /// buttons are made through, tool-state operations.
    pub fn on_face_mut(&mut self) -> Option<&mut OnFaceTool> {
        match &mut self.open {
            Some(OpenTool::ProfileOnFace(tool)) => Some(tool),
            _ => None,
        }
    }

    /// **Open the re-pick tool on `tool`'s slot**, closing whatever was
    /// open: the reads row's `re-pick` button. What it holds as it opens
    /// is what the slot reads ([`RepickTool::reading`]), which nobody
    /// picked here: closing it loses nothing while it holds that.
    pub fn open_repick(&mut self, tool: RepickTool) {
        self.show();
        self.put(Some(OpenTool::Repick(tool)), DropWhy::ToolOpened);
    }

    /// The open re-pick tool, by reference.
    pub fn repick(&self) -> Option<&RepickTool> {
        match &self.open {
            Some(OpenTool::Repick(tool)) => Some(tool),
            _ => None,
        }
    }

    /// **Open the axis tool on what `tool` names**, closing whatever was
    /// open: the Revolve or the Screw button on a profile, the Screw button on
    /// an outline, or the axis row of a revolve or a screw.
    pub fn open_axis(&mut self, tool: AxisTool) {
        self.show();
        self.put(Some(OpenTool::Axis(tool)), DropWhy::ToolOpened);
    }

    /// **Open the loft tool on what `tool` holds**, closing whatever was
    /// open: the match row of a loft.
    pub fn open_loft(&mut self, tool: LoftTool) {
        self.show();
        self.put(Some(OpenTool::Loft(tool)), DropWhy::ToolOpened);
    }

    /// The open loft tool, to change the match it drafts.
    pub fn loft_mut(&mut self) -> Option<&mut LoftTool> {
        match &mut self.open {
            Some(OpenTool::Loft(tool)) => Some(tool),
            _ => None,
        }
    }

    /// The open axis tool, by reference.
    pub fn axis(&self) -> Option<&AxisTool> {
        match &self.open {
            Some(OpenTool::Axis(tool)) => Some(tool),
            _ => None,
        }
    }

    /// The open axis tool, to form its op.
    pub fn axis_mut(&mut self) -> Option<&mut AxisTool> {
        match &mut self.open {
            Some(OpenTool::Axis(tool)) => Some(tool),
            _ => None,
        }
    }

    /// **A node was made beside the open tool, and is selected**: the axis
    /// tool closes, since it holds nothing a person picked and its panel is
    /// where that node's values go. A tool that holds picks stays open.
    pub fn made_beside(&mut self) {
        if self.axis().is_some() {
            self.close();
        }
    }

    /// **The display op that stands the picture where the open tool
    /// wants it**, given where it stands (`stood`,
    /// [`crate::display::DisplayState::before`]): before the node the
    /// re-pick tool is open on, at the document's end with any other
    /// tool or none ([`SessionOp::ShowBefore`]); `None` where it stands
    /// there already. The axis tool open on a revolve or a screw stands it before
    /// that too: the body is not in the way of the lines it turned about,
    /// nor a loft of the points its match is picked at.
    /// The application puts it first in each frame's
    /// batch, so the tool opening or closing — by its button, a commit,
    /// a node undone away — is what moves the picture.
    ///
    /// The placement editor open on a copy placed `⊔`s hide stands it
    /// before them all ([`crate::world::hiding_groups`]): the copy is
    /// drawn in its own space beside what it is mated to, and each group's
    /// placed copy, another drawing of the same bodies, is left out. `doc`
    /// is the committed document.
    pub fn standing(
        &self,
        doc: &Doc<ProfileProgram>,
        stood: &std::collections::BTreeSet<RecipeNodeId>,
    ) -> Option<SessionOp> {
        let before = (self.repick().map(RepickTool::node))
            .or_else(|| self.axis().and_then(AxisTool::turned))
            .or_else(|| self.loft().and_then(LoftTool::loft));
        let nodes = match (before, self.placement().and_then(PlacementEditor::door)) {
            (Some(node), _) => std::collections::BTreeSet::from([node]),
            (None, Some(door)) => crate::world::hiding_groups(doc, door.placement),
            (None, None) => std::collections::BTreeSet::new(),
        };
        (*stood != nodes).then_some(SessionOp::ShowBefore { nodes })
    }

    /// Close whatever is open (the Cancel door): the boolean tool waiting behind the placement editor
    /// opens again ([`Self::edit_in_the_way`]).
    pub fn close(&mut self) {
        let waiting = self.aside.take();
        self.put(waiting.map(OpenTool::Boolean), DropWhy::Closed);
    }

    /// **Leave every tool**, the waiting one too, for the node's own
    /// rows, which an open tool stands in place of.
    pub fn leave(&mut self) {
        self.put(None, DropWhy::Closed);
    }

    /// Which tool is open, if any.
    pub fn open_kind(&self) -> Option<ToolKind> {
        self.open.as_ref().map(OpenTool::kind)
    }

    /// **What the Properties pane edits**, with `selection` selected.
    pub fn edited(&self, selection: &Selection) -> Edited {
        match self.open_kind() {
            Some(kind) => Edited::Tool(kind),
            None => Edited::Selection(selection.clone()),
        }
    }

    /// **The node the open tool edits**, where it edits one: a placement,
    /// or the node whose read is re-picked. Every other tool makes one.
    pub fn edited_node(&self) -> Option<RecipeNodeId> {
        match self.open.as_ref()? {
            OpenTool::Place(tool) => tool.door().map(|door| door.placement),
            OpenTool::Repick(tool) => Some(tool.node()),
            OpenTool::Axis(tool) => tool.turned(),
            OpenTool::Loft(tool) => tool.loft(),
            _ => None,
        }
    }

    /// The open placement editor, by reference (the read-door rule on
    /// [`Tools`]).
    pub fn placement(&self) -> Option<&PlacementEditor> {
        match &self.open {
            Some(OpenTool::Place(tool)) => Some(tool),
            _ => None,
        }
    }

    /// The open placement editor, to change its draft.
    pub fn placement_mut(&mut self) -> Option<&mut PlacementEditor> {
        match &mut self.open {
            Some(OpenTool::Place(tool)) => Some(tool),
            _ => None,
        }
    }

    /// **Open the placement editor holding `tool`** — a door opened on a
    /// placement or a body rather than by a first pick (the Properties'
    /// `edit placement` and `remove`, a finding's lead), closing
    /// whatever was open.
    pub fn open_placement(&mut self, mut tool: PlacementEditor) {
        self.show();
        if let Some(open) = self.placement() {
            tool.take_over(open);
        }
        let on = |tool: &PlacementEditor| tool.door().map(|door| door.placement);
        let why = match self.placement() {
            Some(open) if on(open) == on(&tool) => DropWhy::Reopened,
            Some(_) => DropWhy::OtherPlacement,
            None => DropWhy::ToolOpened,
        };
        self.put(Some(OpenTool::Place(tool)), why);
    }

    /// **The placement editor a door opened, open**
    /// ([`Self::open_placement`]), or the news of why the door refused it:
    /// `None` when it opened.
    pub fn open_placement_or_news(
        &mut self,
        opened: Result<PlacementEditor, crate::placement::PlacementError>,
    ) -> Option<crate::frame::Message> {
        match opened {
            Ok(tool) => {
                self.open_placement(tool);
                None
            }
            Err(error) => Some(crate::frame::tool_news(&ToolKind::Place.refuses(&error))),
        }
    }

    /// Open the assertion tool holding `tool`'s seats: the one a
    /// finding's lead fills ([`AssertionTool::led`]).
    pub fn open_assertion(&mut self, tool: AssertionTool) {
        self.show();
        self.put(Some(OpenTool::Assertion(tool)), DropWhy::ToolOpened);
    }

    /// The open boolean tool.
    pub fn boolean(&self) -> Option<BooleanTool> {
        match &self.open {
            Some(OpenTool::Boolean(tool)) => Some(tool.clone()),
            _ => None,
        }
    }

    /// The open boolean tool, mutably — the door its operation choice
    /// is made through, that being tool state (it decides what a pick
    /// does) and not a document edit.
    pub fn boolean_mut(&mut self) -> Option<&mut BooleanTool> {
        match &mut self.open {
            Some(OpenTool::Boolean(tool)) => Some(tool),
            _ => None,
        }
    }

    /// The open split tool.
    pub fn split(&self) -> Option<&SplitTool> {
        match &self.open {
            Some(OpenTool::Split(tool)) => Some(tool),
            _ => None,
        }
    }

    /// **The half the placement editor's waiting split is placed as**:
    /// the editor opened on that half ([`PlacementEditor::choose_half`]),
    /// or what it says instead.
    #[must_use = "a refused half is only reported if its notice is shown"]
    pub fn place_half(&mut self, doc: &Doc<ProfileProgram>, half: SplitHalf) -> Vec<ToolNotice> {
        match &mut self.open {
            Some(OpenTool::Place(tool)) => tool
                .choose_half(doc, half)
                .map(ToolNotice::Place)
                .into_iter()
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The open pattern tool.
    pub fn pattern(&self) -> Option<PatternTool> {
        match &self.open {
            Some(OpenTool::Pattern(tool)) => Some(tool.clone()),
            _ => None,
        }
    }

    /// The open part tool.
    pub fn part(&self) -> Option<PartTool> {
        match &self.open {
            Some(OpenTool::Part(tool)) => Some(tool.clone()),
            _ => None,
        }
    }

    /// **The body and the plane the open split or mirror tool holds**.
    pub fn plane_seats(&self) -> Option<&PlaneSeats> {
        match &self.open {
            Some(OpenTool::Split(tool)) => Some(tool.body_and_plane()),
            Some(OpenTool::Mirror(tool)) => Some(tool.body_and_plane()),
            _ => None,
        }
    }

    /// The open mirror tool, by reference (the read-door rule on
    /// [`Tools`]).
    pub fn mirror(&self) -> Option<&MirrorTool> {
        match &self.open {
            Some(OpenTool::Mirror(tool)) => Some(tool),
            _ => None,
        }
    }

    /// The seats of a claim about a mould, while the open assertion tool
    /// asks for one.
    pub fn mould(&self) -> Option<&crate::mouldtool::MouldSeats> {
        self.assertion()?.mould()
    }

    /// **The open assertion tool takes the picks that `measure` reads**
    /// ([`AssertionTool::asks`]); a no-op for any other tool.
    pub fn asks(
        &mut self,
        doc: &Doc<ProfileProgram>,
        measure: crate::combine::AssertionMeasure,
        eval: Option<&Evaluation<f64>>,
    ) {
        if let Some(OpenTool::Assertion(tool)) = &mut self.open {
            tool.asks(doc, measure, eval);
        }
    }

    /// The open assertion tool, by reference (the read-door rule on
    /// [`Tools`]).
    pub fn assertion(&self) -> Option<&AssertionTool> {
        match &self.open {
            Some(OpenTool::Assertion(tool)) => Some(tool),
            _ => None,
        }
    }

    /// The open blend tool, by reference (the read-door rule on
    /// [`Tools`]).
    pub fn blend(&self) -> Option<&BlendTool> {
        match &self.open {
            Some(OpenTool::Blend(tool)) => Some(tool),
            _ => None,
        }
    }

    /// **The set of edges the open tool holds**: the blend tool's, or the
    /// re-pick tool's at a blend's edges. The picture lights it, and
    /// `Select all edges` loads it, whichever it is.
    pub fn edges(&self) -> Option<&BlendTool> {
        match &self.open {
            Some(OpenTool::Blend(tool)) => Some(tool),
            Some(OpenTool::Repick(tool)) => tool.edges(),
            _ => None,
        }
    }

    /// [`Self::edges`], mutably — the door the all-edges affordance loads
    /// its set through, that being a tool-state operation and not a
    /// document edit.
    pub fn edges_mut(&mut self) -> Option<&mut BlendTool> {
        self.picked();
        match &mut self.open {
            Some(OpenTool::Blend(tool)) => Some(tool),
            Some(OpenTool::Repick(tool)) => tool.edges_mut(),
            _ => None,
        }
    }

    /// The list of faces the open tool holds: the shell tool's, the draft
    /// tool's walls, those of a claim about a mould, or the re-pick tool's
    /// at a slot that reads a list.
    pub fn faces(&self) -> Option<&FaceList> {
        self.shell()
            .map(|tool| &tool.faces)
            .or_else(|| self.draft().map(DraftTool::walls))
            .or_else(|| Some(self.mould()?.faces()))
            .or_else(|| self.repick().and_then(RepickTool::faces))
    }

    /// **A notice of the edges the open tool holds**
    /// ([`Self::edges_mut`]), as the tool that holds them says it.
    pub fn edges_notice(&self, event: crate::blend::BlendEvent) -> ToolNotice {
        match self.repick() {
            Some(tool) => {
                ToolNotice::Repick(crate::combine::RepickEvent::Blend(event), tool.name())
            }
            None => ToolNotice::Blend(event),
        }
    }

    /// The open shell tool, by reference (the read-door rule on
    /// [`Tools`]: it holds a list).
    pub fn shell(&self) -> Option<&ShellTool> {
        match &self.open {
            Some(OpenTool::Shell(tool)) => Some(tool),
            _ => None,
        }
    }

    /// **How the walls end that the open tool opens** (the shell tool, or a
    /// shell's re-pick): `mode`, as its panel was told.
    pub(crate) fn end_walls(&mut self, mode: pncad::topo::OpeningMode) {
        let held = match &mut self.open {
            Some(OpenTool::Shell(tool)) => Some(tool),
            Some(OpenTool::Repick(tool)) => tool.opening_mut(),
            _ => None,
        };
        if let Some(held) = held {
            held.mode = mode;
        }
    }

    /// The open draft tool, by reference (the read-door rule on
    /// [`Tools`]: it holds a list).
    pub fn draft(&self) -> Option<&DraftTool> {
        match &self.open {
            Some(OpenTool::Draft(tool)) => Some(tool),
            _ => None,
        }
    }

    /// The open loft tool, by reference (the read-door rule on
    /// [`Tools`]: it holds a list).
    pub fn loft(&self) -> Option<&LoftTool> {
        match &self.open {
            Some(OpenTool::Loft(tool)) => Some(tool),
            _ => None,
        }
    }

    /// The open sweep tool, by reference.
    pub fn sweep(&self) -> Option<&SweepTool> {
        match &self.open {
            Some(OpenTool::Sweep(tool)) => Some(tool),
            _ => None,
        }
    }

    /// **What the cursor may pick right now** ([`ToolKind::pick_kinds`]
    /// carries the rule); the bare cursor's rule with nothing open.
    pub fn pick_kinds(&self) -> PickKinds {
        match &self.open {
            Some(OpenTool::Place(tool)) => tool.pick_kinds(),
            Some(OpenTool::Repick(tool)) => tool.pick_kinds(),
            _ => self
                .open_kind()
                .map_or(PickKinds::Any, ToolKind::pick_kinds),
        }
    }

    /// [`Tools::pick_kinds`] with the placement panel's chosen kind
    /// `mate` narrowing the Place tool's rule ([`crate::placement::pick_kinds`]):
    /// what the viewport's cursor picks with.
    pub fn pick_kinds_choosing(&self, mate: pncad::document::VarKind) -> PickKinds {
        match self.open_kind() {
            Some(ToolKind::Place) => crate::placement::pick_kinds(mate),
            _ => self.pick_kinds(),
        }
    }

    /// **Whether an operation is the open tool's one committed edit**,
    /// which is what closes it. Answered against the OPEN tool rather
    /// than against the op alone, so an op that no tool authored — or
    /// one authored while a different tool is open — never closes
    /// anything.
    pub fn commits_open_tool(&self, op: &SessionOp) -> bool {
        self.open_kind().is_some_and(|kind| kind.commits(op))
    }

    /// **The Place the open placement editor's pick asked for**, taken
    /// ([`PlacementEditor::take_place`]): queued in the batch of the pick that
    /// asked for it.
    pub fn take_place(&mut self, doc: &Doc<ProfileProgram>) -> Option<SessionOp> {
        match &mut self.open {
            Some(OpenTool::Place(tool)) => tool.take_place(doc),
            _ => None,
        }
    }

    /// **The op the open placement editor's change waits on to land**,
    /// if one formed this frame and has not been performed: an undo in
    /// the same batch takes it back before it lands, as the profile
    /// editor's (`ViewerApp::perform_batch`).
    pub fn placement_landing(&self) -> Option<&SessionOp> {
        match &self.open {
            Some(OpenTool::Place(tool)) => tool.landing(),
            _ => None,
        }
    }

    /// **Undo takes back the placement editor's held draft first**, as
    /// the profile editor's (`Drafts::undo_pending`): when the open
    /// editor holds changes the document does not — one still landing,
    /// or what closing would lose ([`PlacementEditor::closing_loses`]) —
    /// they are dropped: the editor shows the bundle as `doc`, the
    /// committed document, holds it, and the undo is spent on them, said
    /// ([`Self::take_dropped`]). Answers whether it was.
    pub fn undo_pending(&mut self, doc: &Doc<ProfileProgram>) -> bool {
        let Some(lost) = self.undo_loses(doc) else {
            return false;
        };
        if let Some(OpenTool::Place(tool)) = &mut self.open {
            tool.discard(doc);
        }
        self.left.push((Left::Changes(lost), DropWhy::Undo));
        true
    }

    /// **What an undo now lets go of** ([`Self::undo_pending`]), for its
    /// button's hover.
    pub fn undo_loses(&self, doc: &Doc<ProfileProgram>) -> Option<Lost> {
        let tool = self.placement()?;
        if tool.landing().is_none() && tool.closing_loses().is_none() {
            return None;
        }
        let placement = tool.door()?.placement;
        Some(placement_changes(&crate::nodes::Named::of(doc, placement)))
    }

    /// **The session answered `op`**, which made `made` and `committed`
    /// or was refused, leaving `doc` the committed document: a landed
    /// [`SessionOp::Place`] opens the placement editor on the placement
    /// it made, and the editor's own [`SessionOp::SetBundle`] landing or
    /// refused settles its draft ([`PlacementEditor::landed`],
    /// [`PlacementEditor::refused`]), answering what a landing could not
    /// make. A landed [`SessionOp::AddDatum`] opens the editor on the
    /// datum it made, with one mate row of the kind its button named
    /// ([`Self::awaiting_datum`]). Any other op, and an op the editor did
    /// not form, leaves the tools alone. A hook that follows an op's
    /// answer goes here; one that follows a refusal's lead goes in
    /// `Drafts::take_heard`.
    #[must_use = "a change the landing could not make is said by its notice"]
    pub fn answered(
        &mut self,
        op: &SessionOp,
        made: Option<RecipeNodeId>,
        committed: bool,
        doc: &Doc<ProfileProgram>,
    ) -> Vec<ToolNotice> {
        if let SessionOp::AddDatum { .. } | SessionOp::CreateLabelled { .. } = op {
            self.datum_made(op, made.filter(|_| committed), doc);
            return Vec::new();
        }
        let Some(OpenTool::Place(tool)) = &mut self.open else {
            return Vec::new();
        };
        match (op, made) {
            (SessionOp::Place { .. }, Some(placement)) if committed && tool.door().is_none() => {
                tool.placed(doc, placement);
                Vec::new()
            }
            (SessionOp::SetBundle { .. } | SessionOp::PlaceAndSetBundle { .. }, _)
                if tool.landing() == Some(op) =>
            {
                if committed {
                    tool.landed(doc)
                        .into_iter()
                        .map(ToolNotice::Place)
                        .collect()
                } else {
                    tool.refused(doc);
                    Vec::new()
                }
            }
            _ => Vec::new(),
        }
    }

    /// **A New plane, New axis or New frame button clicked**: the kind
    /// of the mate row the placement editor opens the datum with once it
    /// is made ([`Self::answered`]) — the tool's state, not the op's —
    /// and the face selected then, which that row reads on its far side.
    pub fn awaiting_datum(
        &mut self,
        kind: pncad::document::VarKind,
        face: Option<crate::session::FaceSelection>,
    ) {
        self.datum_kind = Some(kind);
        self.datum_face = face;
    }

    /// **A datum made** ([`SessionOp::AddDatum`], committed): the
    /// placement editor opens on it with one mate row of the kind its
    /// button named ([`Self::awaiting_datum`]), so every pick fills that
    /// row's far side (create, then edit); with none named, a plane's.
    /// A datum made seated ([`SessionOp::AddDatum`]'s `seat`) holds that
    /// row already. A seat that did not land is the row's first pick, as
    /// if clicked, and the editor's own panel says why. An `AddDatum`
    /// that made nothing forgets what was awaited.
    fn datum_made(
        &mut self,
        op: &SessionOp,
        made: Option<RecipeNodeId>,
        doc: &Doc<ProfileProgram>,
    ) {
        let op = match op {
            SessionOp::CreateLabelled { creation, .. } => creation.op(),
            op => op,
        };
        let SessionOp::AddDatum { .. } = op else {
            return;
        };
        let Some(datum) = made else {
            self.datum_kind = None;
            self.datum_face = None;
            return;
        };
        let kind = self
            .datum_kind
            .take()
            .unwrap_or(pncad::document::VarKind::Plane);
        // The datum was just made a placement: an editor refusing it is
        // a broken invariant, not a person's mistake.
        let Ok(mut tool) = PlacementEditor::edit_first_mate(doc, datum, kind) else {
            unreachable!("a datum just made is a placement")
        };
        let face = self.datum_face.take();
        if tool.rows().is_empty() {
            tool.add_mate(kind);
        }
        if let Some(face) = face.filter(|_| tool.rows()[0].loaded().is_none()) {
            // A pick on a draft the editor holds open is a change made to
            // it, which answers nothing: what it reads is the panel's.
            let _ = tool.pick(doc, face);
        }
        self.open_placement(tool);
    }

    /// **A door's target change held** ([`crate::session::Refusal::TargetHeld`]'s
    /// lead, [`crate::recourse::Heard::HoldTarget`]): the placement editor
    /// opens on `placement` with `target` set, so the change is held
    /// there as the editor holds one — the rows reading the old space
    /// marked, and the strike offered. Answers the news of why it did
    /// not open ([`Self::open_placement_or_news`]).
    #[must_use = "a refused door is only reported if its news is shown"]
    pub fn hold_target(
        &mut self,
        placement: RecipeNodeId,
        target: PlaceTarget,
        doc: &Doc<ProfileProgram>,
    ) -> Option<crate::frame::Message> {
        let opened = PlacementEditor::edit(doc, placement).map(|mut tool| {
            tool.set_target(target);
            tool
        });
        self.open_placement_or_news(opened)
    }

    /// **A document replaced this one**: the open tool starts over,
    /// open, holding nothing ([`Tools::open`]). Its picks are ids of the
    /// document they were made in, and the next document may hold a
    /// node of the same id (`SpokenNode::respoken`'s premise).
    ///
    /// The tool's value is rebuilt whole, so a pick a tool adds goes
    /// with it. Sorted as `Drafts::document_replaced` sorts: a field
    /// added to [`Tools`] does not compile here until it is named and
    /// rebuilt below (kept), or written `_` and left to
    /// `..Self::default()` (dropped).
    pub fn document_replaced(&mut self) {
        let kind = self.open_kind();
        self.put(None, DropWhy::DocumentMoved);
        let Self {
            open: _,
            opened_on: _,
            aside: _,
            answered: _,
            let_go: _,
            on_face_rest: _,
            left,
            datum_kind: _,
            datum_face: _,
            // Asked of the document before.
            asked: _,
        } = core::mem::take(self);
        *self = Self {
            // A drop is said over the document that follows it.
            left,
            // A datum awaited was to be made in the document replaced.
            ..Self::default()
        };
        // Which tool is open is chrome; what it holds is not. A
        // re-pick's slot is the replaced document's: it closes.
        self.put(kind.and_then(OpenTool::fresh), DropWhy::DocumentMoved);
    }

    /// **A person asked for what the pane edits**: a tool, whether or not
    /// it was open already, or a new node's own rows. The window brings the
    /// pane to the front of its tabs ([`Self::take_asked`]). A pick asks
    /// for nothing, and neither does a tool that opens again by itself.
    pub fn show(&mut self) {
        self.asked = true;
    }

    /// Whether [`Self::show`] was called since this was last asked. The
    /// person may put another tab over the pane afterwards.
    pub fn take_asked(&mut self) -> bool {
        core::mem::take(&mut self.asked)
    }

    /// **Feed one frame's operations to the open tool.**
    ///
    /// A selection is the only op a tool consumes, and the two
    /// vocabularies are the ones the tools were written against: the
    /// placement editor takes the FACE (its poses are read off the picked
    /// faces, so an edge pick is not one of its picks), the
    /// blend tool takes the EDGE (it blends edges, and its target is
    /// the drawn body the edge was picked on rather than the feature
    /// that minted it), the split and mirror tools take a face or a
    /// plane variable as their plane and a graph click as their body
    /// (`SplitTool::feed`, `MirrorTool::feed`), and every
    /// seated tool takes [`Selection::seat_node`] — a graph click directly, a face or edge
    /// pick as the node whose drawn body the ray met.
    ///
    /// **Feeding answers**, because a pick can be DECLINED: the blend
    /// tool refuses an edge on a second body rather than taking it or
    /// dropping it silently, and the split and mirror tools decline a
    /// variable that is no plane (`PlaneEvent::NotAPlane`). The returned notices are the same values
    /// [`Tools::reconcile`] answers with and are shown the same way; a
    /// frame in which every pick landed answers with none.
    ///
    /// **`index` is what an edge pick means** — the whole drawn edge it
    /// is part of ([`PickIndex::whole_edge`]), so a click on a circle
    /// the body holds as two arcs reaches the blend tool as the circle.
    /// It is the index the pick was made through, or why there is none
    /// ([`NotIndexed`]); the blend tool refuses a new edge pick without
    /// one rather than hold what may be half a circle.
    ///
    /// **Only a pick feeds it**: [`SessionOp::Select`], a viewport pick
    /// or a recipe graph box clicked. A followed link
    /// ([`SessionOp::Follow`]) moves the selection and is passed over,
    /// so naming a node in a sentence never seats it.
    ///
    /// **`doc` is what routes a seated tool's pick**, not what
    /// judges it: a seat asks the document what KIND of node was
    /// picked so a pick that only one of two seats can hold lands in
    /// that one (`crate::seats`). The commit door still owns the
    /// verdict.
    ///
    /// **What the tool was opened on comes first** ([`Self::open_on`]),
    /// as if clicked, where the tool takes it. A pick of the body that
    /// one stands on goes ahead of it (`Self::stood_on`).
    ///
    /// `#[must_use]`: the notices ARE the refusal — dropping them is
    /// how a declined pick becomes a click that silently did nothing,
    /// which is the bug this return value exists to prevent.
    #[must_use = "a declined pick is only reported if its notice is shown"]
    pub fn feed(
        &mut self,
        doc: &Doc<ProfileProgram>,
        index: Result<&PickIndex, NotIndexed>,
        ops: &[SessionOp],
    ) -> Vec<ToolNotice> {
        self.feed_drawn(doc, index, None, ops)
    }

    /// **[`Tools::feed`] off the picture `landed` draws**, which says what
    /// a pick that starts a mate row is read as
    /// ([`PlacementEditor::pick_drawn`]); without it, the picked entity's
    /// kind alone does.
    #[must_use = "a declined pick is only reported if its notice is shown"]
    pub fn feed_drawn(
        &mut self,
        doc: &Doc<ProfileProgram>,
        index: Result<&PickIndex, NotIndexed>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
        ops: &[SessionOp],
    ) -> Vec<ToolNotice> {
        let mut notices = Vec::new();
        self.answered.clear();
        // What a re-picked blend read came as names: its circles are read
        // off the first picture that draws its body, before a pick is.
        if let (Ok(index), Some(OpenTool::Repick(tool))) = (index, &mut self.open)
            && let Some(edges) = tool.edges_mut()
        {
            edges.group(index);
        }
        if self.opening()
            && let Some(OpenedOn { selection, .. }) = self.opened_on.take()
            && self
                .open
                .as_ref()
                .is_some_and(|tool| tool.has_a_use_for(doc, &selection))
        {
            let offered =
                self.placement().is_some() && PlacementEditor::places(doc, &selection).is_some();
            let (taken, said) = if offered {
                (true, Vec::new())
            } else {
                self.feed_pick(doc, index, landed, &selection)
            };
            if taken {
                notices.extend(said);
                let stage = if offered {
                    Stage::Offered
                } else {
                    Stage::Alone
                };
                self.opened_on = Some(OpenedOn { selection, stage });
            }
        }
        for op in ops {
            // select-pick: admitted — the tool table's arm, and `Tools::feed` reading picks
            let SessionOp::Select(selection) = op else {
                continue;
            };
            if let Some(under) = self.stood_on(doc, landed, selection) {
                self.pick_under(doc, under);
                continue;
            }
            let before = self.open.clone();
            let again = match (&self.opened_on, &mut self.open) {
                (Some(on), Some(tool)) => tool.repicks(&on.selection, selection),
                _ => false,
            };
            let edited = self.placement().is_some_and(|tool| tool.door().is_some());
            let (taken, said) = self.feed_pick(doc, index, landed, selection);
            notices.extend(said);
            self.lets_go_of(before.as_ref());
            if taken && edited {
                self.answered.push(selection.clone());
            }
            match (taken, again) {
                (true, true) => self.opened_on = None,
                (true, false) => self.picked(),
                (false, true) => self.open = before,
                // Picked again where a pick replaces what a seat held: the
                // same is held, and now the person picked it.
                (false, false) => {
                    if (self.opened_on.as_ref()).is_some_and(|on| {
                        on.selection == *selection || same_body(&on.selection, selection)
                    }) {
                        self.picked();
                    }
                }
            }
        }
        notices
    }

    /// **The picks last fed that a row of the open placement editor
    /// took** ([`Self::feed_drawn`]), handed over: each answers its row,
    /// and leaves the selection as it is.
    pub(crate) fn take_answered(&mut self) -> Vec<Selection> {
        core::mem::take(&mut self.answered)
    }

    /// One pick fed to the open tool ([`Self::feed_drawn`]): whether the
    /// tool took it, which is whether it holds something else than it did,
    /// and what it says.
    fn feed_pick(
        &mut self,
        doc: &Doc<ProfileProgram>,
        index: Result<&PickIndex, NotIndexed>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
        selection: &Selection,
    ) -> (bool, Vec<ToolNotice>) {
        let before = self.open.clone();
        let mut notices = Vec::new();
        match &mut self.open {
            None => {}
            Some(OpenTool::Place(tool)) => {
                let event = match selection {
                    Selection::Face(face) => tool.pick_drawn(doc, landed, face.clone()),
                    Selection::Edge(edge) => tool.pick_drawn(doc, landed, edge.clone()),
                    Selection::Vertex(vertex) => tool.pick_drawn(doc, landed, vertex.clone()),
                    // A graph pick opens the editor; once it is open,
                    // a datum picked whole is a far side.
                    Selection::Node(node) => tool.pick_node(doc, *node),
                    Selection::Body(body) => tool.pick_body(doc, *body),
                    Selection::None | Selection::Variable(_) => None,
                };
                notices.extend(event.map(ToolNotice::Place));
            }
            Some(OpenTool::Blend(tool)) => {
                if let Some(edge) = selection.edge() {
                    notices.extend(tool.pick(doc, edge, index).map(ToolNotice::Blend));
                }
            }
            Some(OpenTool::Boolean(tool)) => {
                on_body_pick(selection, |node, body| tool.pick_at(doc, node, body));
            }
            Some(OpenTool::Split(tool)) => {
                notices.extend(tool.feed(doc, selection).map(ToolNotice::Split));
            }
            Some(OpenTool::Pattern(tool)) => {
                on_body_pick(selection, |node, body| tool.pick_at(doc, node, body));
            }
            Some(OpenTool::Part(tool)) => {
                on_body_pick(selection, |node, body| tool.pick_at(doc, node, body));
            }
            Some(OpenTool::Mirror(tool)) => {
                notices.extend(tool.feed(doc, selection).map(ToolNotice::Mirror));
            }
            Some(OpenTool::Loft(tool)) => {
                on_node_pick(selection, |node| tool.pick(doc, node));
            }
            Some(OpenTool::Sweep(tool)) => {
                on_node_pick(selection, |node| tool.pick(doc, node));
            }
            // A face opens; a graph pick is the body alone, for the
            // sealed hollow.
            Some(OpenTool::Shell(ShellTool { faces: tool, .. })) => match selection {
                Selection::Face(face) => {
                    notices.extend(tool.pick(doc, face).map(ToolNotice::Shell));
                }
                Selection::Node(node) => {
                    notices.extend(tool.pick_body(doc, *node).map(ToolNotice::Shell));
                }
                Selection::Body(_)
                | Selection::Edge(_)
                | Selection::Vertex(_)
                | Selection::None
                | Selection::Variable(_) => {}
            },
            Some(OpenTool::Draft(tool)) => {
                let eval = landed.map(|(_, eval)| eval);
                notices.extend(tool.feed(doc, selection, eval).map(ToolNotice::Draft));
            }
            Some(OpenTool::Repick(tool)) => {
                let name = tool.name();
                notices.extend(
                    tool.feed(doc, selection, index)
                        .map(|event| ToolNotice::Repick(event, name)),
                );
            }
            // The viewport measures its lines itself and commits, so what
            // reaches here was picked in the graph or a list.
            Some(OpenTool::Axis(tool)) => {
                if !matches!(selection, Selection::None) {
                    notices.push(ToolNotice::Axis(tool.by(), tool.not_a_line()));
                }
            }
            Some(OpenTool::ProfileOnFace(tool)) => {
                notices.extend(tool.pick(doc, selection).map(ToolNotice::OnFace));
            }
            Some(OpenTool::Assertion(tool)) => match (tool.mould_mut(), selection.face()) {
                (Some(mould), _) => {
                    let eval = landed.map(|(_, eval)| eval);
                    let said = mould.feed(doc, selection, eval);
                    notices.extend(
                        said.map(crate::combine::AssertionEvent::Mould)
                            .map(ToolNotice::Assertion),
                    );
                }
                (None, Some(face)) => tool.seat_face(doc, face.clone()),
                (None, None) => on_node_pick(selection, |node| {
                    notices.extend(tool.seat_body(doc, node).map(ToolNotice::Assertion));
                }),
            },
        }
        (self.open != before, notices)
    }

    /// **The open tool's held nodes, spoken again from `doc`**, the
    /// shown document after an operation (`SpokenNode::respoken`'s
    /// rule): a held node `doc` holds takes its label now, and one it
    /// no longer holds keeps the last it had, so a drop or a refusal
    /// about it says that label.
    pub fn respeak(&mut self, doc: &Doc<ProfileProgram>) {
        if let Some(waiting) = &mut self.aside {
            waiting.respeak(doc);
        }
        self.on_face_rest.respeak(doc);
        match &mut self.open {
            None => {}
            Some(OpenTool::Place(tool)) => tool.respeak(doc),
            Some(OpenTool::Blend(tool)) => tool.respeak(doc),
            Some(OpenTool::Boolean(tool)) => tool.respeak(doc),
            Some(OpenTool::Split(tool)) => tool.respeak(doc),
            Some(OpenTool::Pattern(tool)) => tool.respeak(doc),
            Some(OpenTool::Part(tool)) => tool.respeak(doc),
            Some(OpenTool::Mirror(tool)) => tool.respeak(doc),
            Some(OpenTool::Assertion(tool)) => tool.respeak(doc),
            Some(OpenTool::Loft(tool)) => tool.respeak(doc),
            Some(OpenTool::Sweep(tool)) => tool.respeak(doc),
            Some(OpenTool::Shell(tool)) => tool.faces.respeak(doc),
            Some(OpenTool::Draft(tool)) => tool.respeak(doc),
            Some(OpenTool::Repick(tool)) => tool.respeak(doc),
            Some(OpenTool::Axis(tool)) => tool.respeak(doc),
            Some(OpenTool::ProfileOnFace(tool)) => tool.respeak(doc),
        }
    }

    /// **The picks the open tool holds** ([`crate::session::Holds`]):
    /// the placement editor's faces, the mirror's plane and the blend's edges;
    /// the seated tools hold bodies, whose reads a takeover keeps. The
    /// face the profile-on-a-face tool rests on while closed is held too.
    pub fn held(&mut self) -> Vec<crate::session::select::Held<'_>> {
        let mut held = self.on_face_rest.held();
        held.extend(match &mut self.open {
            Some(OpenTool::Place(tool)) => tool.held(),
            Some(OpenTool::Blend(tool)) => tool.held(),
            Some(OpenTool::Mirror(tool)) => tool.held(),
            Some(OpenTool::Split(tool)) => tool.held(),
            Some(OpenTool::Assertion(tool)) => tool.held(),
            Some(OpenTool::Shell(tool)) => tool.faces.held(),
            Some(OpenTool::Draft(tool)) => tool.held(),
            Some(OpenTool::Repick(tool)) => tool.held(),
            Some(OpenTool::ProfileOnFace(tool)) => tool.held(),
            None
            | Some(
                OpenTool::Boolean(_)
                | OpenTool::Pattern(_)
                | OpenTool::Part(_)
                | OpenTool::Loft(_)
                | OpenTool::Sweep(_)
                | OpenTool::Axis(_),
            ) => Vec::new(),
        });
        held
    }

    /// **The half seat `seat` of the open tool reads**, when it holds a
    /// split picked alone ([`crate::seats::Seats::choose_half`]); a
    /// no-op for a tool without body seats.
    pub fn choose_half(&mut self, seat: usize, half: SplitHalf) {
        self.picked();
        match &mut self.open {
            None
            | Some(
                OpenTool::Place(_)
                | OpenTool::Blend(_)
                | OpenTool::Part(_)
                | OpenTool::Assertion(_)
                | OpenTool::Loft(_)
                | OpenTool::Sweep(_)
                | OpenTool::Shell(_)
                | OpenTool::Draft(_)
                | OpenTool::Axis(_)
                | OpenTool::ProfileOnFace(_),
            ) => {}
            Some(OpenTool::Boolean(tool)) => tool.choose_half(seat, half),
            Some(OpenTool::Split(tool)) => tool.choose_half(seat, half),
            Some(OpenTool::Pattern(tool)) => tool.choose_half(seat, half),
            Some(OpenTool::Mirror(tool)) => tool.choose_half(seat, half),
            // Its one seat.
            Some(OpenTool::Repick(tool)) => tool.choose_half(half),
        }
    }

    /// **The Place of the body the Place tool was opened on**, offered as
    /// a press until something is picked: the body, and the space it goes
    /// into.
    pub fn place_offered(
        &self,
        doc: &Doc<ProfileProgram>,
    ) -> Option<(pncad::document::Operand, pncad::document::VarId)> {
        let on = self.opened_on.as_ref()?;
        (on.stage == Stage::Offered && self.placement().is_some())
            .then(|| PlacementEditor::places(doc, &on.selection))
            .flatten()
    }

    /// The offer of [`Self::place_offered`] taken, as a pick of the body:
    /// [`Self::take_place`] answers its op.
    pub fn take_place_offered(&mut self, doc: &Doc<ProfileProgram>) {
        if self.place_offered(doc).is_none() {
            return;
        }
        if let (Some(on), Some(OpenTool::Place(tool))) = (&self.opened_on, &mut self.open) {
            tool.place_picked(doc, &on.selection);
        }
        self.picked();
    }

    /// **What the open boolean tool's one pick stands on**, offered as the
    /// other ([`BooleanTool::stands_on`]).
    pub fn stands_on(
        &self,
        doc: &Doc<ProfileProgram>,
        standing: &crate::world::RunStanding,
    ) -> Option<crate::nodes::DrawnBody> {
        self.boolean()?.stands_on(doc, standing)
    }

    /// **Whether the one pick held is the tool's own**: what it opened on
    /// ([`Self::open_on`]), and nothing picked since.
    pub fn holds_its_own_pick(&self) -> bool {
        self.opened_on
            .as_ref()
            .is_some_and(|on| on.stage == Stage::Alone)
    }

    /// **Whether a click on the body offered would make a subtraction's
    /// one pick the body removed** ([`Self::stood_on`]): until then the
    /// pick, the tool's own, has no role, since a click on any other body
    /// keeps it.
    pub fn click_turns(
        &self,
        doc: &Doc<ProfileProgram>,
        standing: &crate::world::RunStanding,
    ) -> bool {
        self.holds_its_own_pick()
            && (self.boolean())
                .is_some_and(|tool| tool.operation() == pncad::topo::BooleanOp::Subtract)
            && self.stands_on(doc, standing).is_some()
    }

    /// **The body the boolean tool's own pick stands on, where `selection`
    /// picks it**: a click on it is the offer of [`Self::stands_on`] taken,
    /// so the two ways of picking that body seat it alike. `None` once the
    /// person has picked: their order is what they said.
    fn stood_on(
        &self,
        doc: &Doc<ProfileProgram>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
        selection: &Selection,
    ) -> Option<crate::nodes::DrawnBody> {
        if !self.holds_its_own_pick() {
            return None;
        }
        let node = selection.seat_node()?;
        let standing = landed.map_or_else(crate::world::RunStanding::healthy, |(_, run)| {
            crate::world::RunStanding::of(run)
        });
        self.stands_on(doc, &standing).filter(|under| {
            under.node() == node
                && selection
                    .seat_body()
                    .is_none_or(|body| body == under.body())
        })
    }

    /// The offer of [`Self::stands_on`] taken ([`BooleanTool::pick_under`]).
    pub fn pick_under(&mut self, doc: &Doc<ProfileProgram>, under: crate::nodes::DrawnBody) {
        self.picked();
        if let Some(OpenTool::Boolean(tool)) = &mut self.open {
            tool.pick_under(doc, under);
        }
    }

    /// **The members pick `seat` of the open boolean tool reads**: one
    /// member by its index values (`Some`), or every member again
    /// (`None`), where it reads a family nothing copies
    /// ([`crate::combine::BooleanTool::choose_members`]) — the member
    /// row's one door. A no-op for every other tool, whose seats read a
    /// family whole.
    pub fn choose_members(&mut self, seat: usize, at: Option<Vec<i64>>) {
        self.picked();
        match &mut self.open {
            None
            | Some(
                OpenTool::Place(_)
                | OpenTool::Blend(_)
                | OpenTool::Part(_)
                | OpenTool::Assertion(_)
                | OpenTool::Split(_)
                | OpenTool::Pattern(_)
                | OpenTool::Mirror(_)
                | OpenTool::Loft(_)
                | OpenTool::Sweep(_)
                | OpenTool::Shell(_)
                | OpenTool::Draft(_)
                | OpenTool::Repick(_)
                | OpenTool::Axis(_)
                | OpenTool::ProfileOnFace(_),
            ) => {}
            Some(OpenTool::Boolean(tool)) => tool.choose_members(seat, at),
        }
    }

    /// **The survival step, once per frame** — the consumer obligation
    /// every tool's module docs state, discharged in one place.
    ///
    /// `doc` is the committed document. The seated tools answer from it
    /// alone (a held node is there or it is not); the placement editor needs the
    /// landed PAIR, because a face pick's survival is a question about a
    /// name and an evaluation together, and judges its draft's bundle
    /// against `doc`, which its live changes are committed to. A session
    /// with nothing landed yet therefore reconciles the seated tools and
    /// leaves the placement editor alone, which is the honest answer: "we
    /// cannot tell" is not "it is gone".
    ///
    /// The blend tool needs BOTH: the document says whether its target
    /// still exists, and the landed evaluation says which edges that
    /// target still has — two questions, two answers, one per event
    /// arm (`crate::blend::BlendTool::reconcile`).
    #[must_use = "a dropped pick is only reported if its notice is shown"]
    pub fn reconcile(
        &mut self,
        doc: &Doc<ProfileProgram>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    ) -> Vec<ToolNotice> {
        // What waits behind the open tool, or rests closed, loses what
        // the document no longer holds, and says so as it would open.
        let waiting: Vec<ToolNotice> = self
            .aside
            .iter_mut()
            .flat_map(|tool| tool.reconcile(doc))
            .map(|event| ToolNotice::Seated {
                tool: ToolKind::Boolean,
                event,
            })
            .collect();
        let rested = self
            .on_face_rest
            .reconcile(doc, None)
            .map(ToolNotice::OnFace);
        // What a tool was opened on is no pick lost ([`Self::lost`]). What
        // the placement editor says is of the draft, not of a pick. What
        // the re-pick tool opened on is what a node reads, so a part of it
        // that is gone is news.
        let seed = self.untouched() && self.placement().is_none() && self.repick().is_none();
        let mut notices = self.reconcile_open(doc, landed);
        if seed {
            notices.clear();
        }
        notices.extend(waiting);
        notices.extend(rested);
        notices
    }

    /// [`Self::reconcile`], of the open tool.
    fn reconcile_open(
        &mut self,
        doc: &Doc<ProfileProgram>,
        landed: Option<(&Doc<ProfileProgram>, &Evaluation<f64>)>,
    ) -> Vec<ToolNotice> {
        let Some(open) = self.open.as_mut() else {
            return Vec::new();
        };
        let kind = open.kind();
        let dropped = match open {
            OpenTool::Place(tool) => {
                let Some(landed) = landed else {
                    return Vec::new();
                };
                // The draft goes with a placement that changed or went:
                // where that loses something, the loss is what is said of
                // it. A placement that changed with nothing held is read
                // again and nothing said: every change to the document is
                // the person's own, and the editor shows it.
                let held = tool.closing_loses().cloned();
                let mut events = tool.reconcile(doc, landed);
                events.retain(|event| {
                    let why = match event {
                        PlacementEvent::Reloaded { .. } => DropWhy::DocumentMoved,
                        PlacementEvent::PlacementGone { .. } => DropWhy::NodeGone,
                        _ => return true,
                    };
                    if let Some(said) = &held {
                        self.left
                            .push((Left::Changes(placement_changes(said)), why));
                        return false;
                    }
                    !matches!(event, PlacementEvent::Reloaded { .. })
                });
                return events.into_iter().map(ToolNotice::Place).collect();
            }
            OpenTool::Boolean(tool) => tool.reconcile(doc),
            // The target seat answers from the document; the plane from
            // the landed pair, as the mirror's does.
            OpenTool::Split(tool) => {
                let seat = tool
                    .reconcile(doc)
                    .into_iter()
                    .map(|event| ToolNotice::Seated {
                        tool: ToolKind::Split,
                        event,
                    });
                let plane = landed
                    .and_then(|(landed_doc, eval)| tool.reconcile_plane(landed_doc, eval))
                    .map(ToolNotice::Split);
                return seat.chain(plane).collect();
            }
            OpenTool::Pattern(tool) => tool.reconcile(doc),
            OpenTool::Part(tool) => tool.reconcile(doc),
            OpenTool::Loft(tool) => {
                if let Some(now) = tool.reopened(doc) {
                    let why = match now {
                        Some(_) => DropWhy::DocumentMoved,
                        None => DropWhy::NodeGone,
                    };
                    self.put(now.map(OpenTool::Loft), why);
                    return Vec::new();
                }
                tool.reconcile(doc)
            }
            OpenTool::Sweep(tool) => tool.reconcile(doc),
            // The body seat answers from the document; the plane, a
            // face, from the landed pair, as the placement editor's picks do.
            OpenTool::Mirror(tool) => {
                let seat = tool
                    .reconcile(doc)
                    .into_iter()
                    .map(|event| ToolNotice::Seated {
                        tool: ToolKind::Mirror,
                        event,
                    });
                let plane = landed
                    .and_then(|(landed_doc, eval)| tool.reconcile_plane(landed_doc, eval))
                    .map(ToolNotice::Mirror);
                return seat.chain(plane).collect();
            }
            // The body seats answer from the document; the face seats
            // from the landed pair, as the mirror's plane does.
            OpenTool::Assertion(tool) => {
                let seats = tool
                    .reconcile(doc)
                    .into_iter()
                    .map(|event| ToolNotice::Seated {
                        tool: ToolKind::Assertion,
                        event,
                    });
                let faces = landed
                    .map(|(landed_doc, eval)| tool.reconcile_faces(landed_doc, eval))
                    .unwrap_or_default()
                    .into_iter()
                    .map(ToolNotice::Assertion);
                let seats: Vec<ToolNotice> = seats.chain(faces).collect();
                let mould = tool.reconcile_mould(doc, landed);
                return seats
                    .into_iter()
                    .chain(mould.into_iter().map(ToolNotice::Assertion))
                    .collect();
            }
            OpenTool::Blend(tool) => {
                return tool
                    .reconcile(doc, landed)
                    .into_iter()
                    .map(ToolNotice::Blend)
                    .collect();
            }
            OpenTool::Shell(tool) => {
                return tool
                    .faces
                    .reconcile(doc, landed)
                    .into_iter()
                    .map(ToolNotice::Shell)
                    .collect();
            }
            OpenTool::Draft(tool) => {
                return tool
                    .reconcile(doc, landed)
                    .into_iter()
                    .map(ToolNotice::Draft)
                    .collect();
            }
            // The datum answers from the document, whether a face is flat
            // from the landed run.
            OpenTool::ProfileOnFace(tool) => {
                return tool
                    .reconcile(doc, landed.map(|(_, eval)| eval))
                    .into_iter()
                    .map(ToolNotice::OnFace)
                    .collect();
            }
            OpenTool::Axis(tool) => {
                let gone = tool.gone(doc).map(|gone| ToolNotice::Axis(tool.by(), gone));
                if gone.is_some() {
                    self.put(None, DropWhy::NodeGone);
                }
                return gone.into_iter().collect();
            }
            // The node it was opened on gone, the tool closes: no
            // commit of it could land. Where that loses a pick, the loss
            // is what is said of it.
            OpenTool::Repick(tool) => {
                let mut events = tool.reconcile(doc, landed);
                let name = tool.name();
                if events
                    .iter()
                    .any(|event| matches!(event, crate::combine::RepickEvent::NodeGone { .. }))
                {
                    let before = self.left.len();
                    self.put(None, DropWhy::NodeGone);
                    if self.left.len() > before {
                        events.clear();
                    }
                }
                return events
                    .into_iter()
                    .map(|event| ToolNotice::Repick(event, name.clone()))
                    .collect();
            }
        };
        dropped
            .into_iter()
            .map(|event| ToolNotice::Seated { tool: kind, event })
            .collect()
    }
}

/// **The frame a datum defines** (D10 `[placement.datums]`), `None` for
/// a node that is no datum: what a plane seat reads a datum picked whole
/// through.
pub(crate) fn datum_frame(
    doc: &Doc<ProfileProgram>,
    node: RecipeNodeId,
) -> Option<pncad::document::VarId> {
    doc.node(node)
        .is_some_and(pncad::document::Node::is_datum)
        .then(|| doc.output(node, 0))
        .flatten()
}
