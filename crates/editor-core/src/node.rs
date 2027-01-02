//! The recipe-node vocabulary AS DATA (ratified F4; spec D3). No node
//! here evaluates anything — the evaluation service interprets this
//! data against the kernel ops.

use std::collections::BTreeMap;

use crate::expr::{Dimension, Slot};
use crate::mate::BundleRows as _;
use crate::operand::Bodies;
use crate::pose2::DrawnPiece;
use crate::var::VarId;
// The contact vocabulary is the KERNEL's (CONTACT-DESIGN C4, M9-1
// PR-1). Imported, never redefined: the boolean's own refusals must
// carry the same words this node authors, and `crate::names::flush`
// owns the single upward re-export.

/// The [`Node`] variants whose payload REFERENCES no [`StableName`], as
/// a PATTERN.
///
/// [`Node::payload_names`] and [`Node::rebind_payload_names`] must name
/// the same variants — the read and the rewrite are one answer read two
/// ways, and a variant one of them treats as nameless while the other
/// rewrites it is a name that survives a `Rebind`.
/// Both matches stay exhaustive: a new [`Node`] variant absent
/// from this list breaks both builds, and adding it to this list is one
/// decision at one site.
///
/// [`Node::payload_read_sites`] is a THIRD reader, and of a weaker
/// claim: a variant that references no name references nothing to
/// have a read site FOR, so this pattern is the no-site answer's
/// bulk. The variants it does not cover — the named ones whose
/// references are read at their own mints — are spelled beside it
/// there, so that match is exhaustive too.
macro_rules! name_free_node {
    () => {
        $crate::node::Node::Profile(_)
            | $crate::node::Node::Path(_)
            | $crate::node::Node::Extrude { .. }
            | $crate::node::Node::Revolve { .. }
            | $crate::node::Node::Tube { .. }
            | $crate::node::Node::HollowTube { .. }
            | $crate::node::Node::Import { .. }
            | $crate::node::Node::Loft { .. }
            | $crate::node::Node::Sweep { .. }
            | $crate::node::Node::Fillet { .. }
            | $crate::node::Node::Chamfer { .. }
            | $crate::node::Node::Shell { .. }
            | $crate::node::Node::Draft { .. }
            | $crate::node::Node::Split { .. }
            | $crate::node::Node::Mirror { .. }
            | $crate::node::Node::Subtract { .. }
            | $crate::node::Node::Union { .. }
            | $crate::node::Node::Intersect { .. }
            | $crate::node::Node::Assemble { .. }
            | $crate::node::Node::Place { .. }
            | $crate::node::Node::Datum { .. }
            | $crate::node::Node::World
            | $crate::node::Node::Space
            | $crate::node::Node::Measure { .. }
            | $crate::node::Node::Assertion(_)
    };
}

/// A stable recipe-node identity (spec D3, NAMING-DESIGN N1's
/// substrate): minted from the document's mint chain ([`crate::mint::Mint`])
/// at insertion, never reused (deletion does not free it). Of two
/// nodes one document holds, the one inserted first has the lesser id
/// ([`MintId`]). Its stability is a contract, pinned by test.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct RecipeNodeId(pub MintId);

/// **A profile program step's identity** (`names/README.md`, "N1, the
/// profile pieces"): minted from the document's mint chain
/// ([`crate::mint::Mint`]) when the step is authored — by `InsertNode`
/// or `SetProgram` — never reused, never positional, and unique across
/// the document, ordered as minted ([`MintId`]). A profile piece's name
/// spells it ([`crate::names::ProfileEdgeRef`]).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct StepId(pub MintId);

/// **A loft section's identity** (`names/README.md`, N1): minted from
/// the document's mint chain ([`crate::mint::Mint`]) when the section is
/// authored — by `InsertNode`, or by `SetLoftSections` for a section
/// it adds — never reused, never positional, and unique across the
/// document. A loft's walls, seams and interior rings are named by the
/// ids of the sections they lie at, so a section inserted or dropped
/// elsewhere renames none of them.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct SectionId(pub MintId);

impl SectionId {
    /// The section id with mint ordinal `ordinal` and digest head
    /// `digest` ([`MintId::new`]).
    #[must_use]
    pub const fn new(ordinal: u32, digest: u64) -> Self {
        Self(MintId::new(ordinal, digest))
    }
}

/// **The identity of one strut of a loft's match**
/// ([`LoftMatch::Struts`]; `names/README.md`, N1): minted as a
/// [`SectionId`] is, by `InsertNode`, or by `SetLoftSections` for a strut
/// it adds, and never reused. What a loft has at a strut that ends part
/// way along a side is named by it, so a strut listed, dropped or moved
/// along its side renames nothing at another.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct StrutId(pub MintId);

impl StrutId {
    /// The strut id with mint ordinal `ordinal` and digest head
    /// `digest` ([`MintId::new`]).
    #[must_use]
    pub const fn new(ordinal: u32, digest: u64) -> Self {
        Self(MintId::new(ordinal, digest))
    }
}

/// **Why an edit door refused the ids of a loft's struts**, as
/// [`SectionIdFault`] says it of its sections'.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrutIdFault {
    /// A loft entering the document by `InsertNode` already carries
    /// ids: they are minted by the door, never supplied.
    Preminted,
    /// A strut `SetLoftSections` was given keeps an id that is not a
    /// strut of the loft the node holds.
    NotThisLofts {
        /// The id.
        strut: StrutId,
    },
    /// `SetLoftSections` keeps one id on two struts.
    Repeated {
        /// The id.
        strut: StrutId,
    },
}

impl crate::Say for StrutIdFault {
    fn say(&self, f: &mut crate::Sentence, _by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Preminted => f.write_str(
                "the loft's struts already carry ids; a loft entering the document carries \
                 none, and the insert mints them",
            ),
            Self::NotThisLofts { strut } => crate::say!(
                f,
                crate::ByTag::Strut(*strut),
                " is not a strut of the loft this node holds, so there is nothing for its id \
                 to keep; a new strut carries no id"
            ),
            Self::Repeated { strut } => crate::say!(
                f,
                crate::ByTag::Strut(*strut),
                "'s id stands for two struts"
            ),
        }
    }
}

/// Its sentence, each id by its tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for StrutIdFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl core::error::Error for StrutIdFault {}

/// **Why an edit door refused a loft's section ids**
/// (`names/README.md`, N1): `Preminted` at `InsertNode`, the others at
/// `SetLoftSections`. The load door's refusal is
/// `SnapshotError::SectionIds`, with its own faults: a save's ids are
/// no edit's to correct.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionIdFault {
    /// A loft entering the document by `InsertNode` already carries
    /// ids: they are minted by the door, never supplied.
    Preminted,
    /// A section `SetLoftSections` was given keeps an id that is not a
    /// section of the loft the node holds.
    NotThisLofts {
        /// The id.
        section: SectionId,
    },
    /// `SetLoftSections` keeps one id on two sections.
    Repeated {
        /// The id.
        section: SectionId,
    },
}

impl crate::Say for SectionIdFault {
    fn say(&self, f: &mut crate::Sentence, _by: crate::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Preminted => f.write_str(
                "the loft already carries section ids; a loft entering the document carries \
                 none, and the insert mints them",
            ),
            Self::NotThisLofts { section } => crate::say!(
                f,
                crate::ByTag::Section(*section),
                " is not a section of the loft this node holds, so there is nothing for its id \
                 to keep; a new section carries no id"
            ),
            Self::Repeated { section } => crate::say!(
                f,
                crate::ByTag::Section(*section),
                "'s id stands for two sections"
            ),
        }
    }
}

/// Its sentence, each id by its tag ([`crate::Speaker::TAG`]).
impl core::fmt::Display for SectionIdFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::Speaker::TAG, f)
    }
}

impl core::error::Error for SectionIdFault {}

/// **A constraint's identity** (D10, FORK-S3M): minted from the
/// document's mint chain ([`crate::mint::Mint`]) by the edit that adds it to
/// a placement ([`crate::DocEdit::AddConstraint`]), never reused and
/// never positional. A constraint is addressed by its placement and
/// this id.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct ConstraintId(pub MintId);

impl ConstraintId {
    /// **The `i`-th id of a bundle as written**: the id an authored
    /// bundle holds until the edit writing it mints its own, so a value
    /// names a mate written beside it by the mate's placeholder
    /// ([`crate::mate::Constraint::numbered`]). Digest zero, which no
    /// mint draws.
    #[must_use]
    pub const fn placeholder(i: u32) -> Self {
        Self(MintId::new(i, 0))
    }
}

/// A constraint id is spoken by its ordinal, `#<ordinal>`: the mint
/// never draws one twice, and a sentence always names the placement it
/// is of, so the digest would add length and no information. Where the
/// document is at hand, a constraint is spoken by its position in its
/// bundle instead ([`crate::spoken::Speaker::mate`]).
impl core::fmt::Display for ConstraintId {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "#{}", self.0.ordinal())
    }
}

impl RecipeNodeId {
    /// **The world's id** (D10): every document holds its world here,
    /// from its creation. Ordinal zero, which the mint never draws, so
    /// no inserted node can carry it.
    pub const WORLD: Self = Self::new(0, 0);

    /// The node id with mint ordinal `ordinal` and digest head
    /// `digest` ([`MintId::new`]).
    #[must_use]
    pub const fn new(ordinal: u32, digest: u64) -> Self {
        Self(MintId::new(ordinal, digest))
    }
}

impl StepId {
    /// The step id with mint ordinal `ordinal` and digest head
    /// `digest` ([`MintId::new`]).
    #[must_use]
    pub const fn new(ordinal: u32, digest: u64) -> Self {
        Self(MintId::new(ordinal, digest))
    }
}

pub use crate::mint::MintId;
pub use crate::names::{EntityKind, FaceName, RoleSeg, StableName};

/// A coordinate axis, naming vector components in slot identities
/// (spec D5: slots are NAMED, never positional indices).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum Axis3 {
    /// The x component.
    X,
    /// The y component.
    Y,
    /// The z component.
    Z,
}

/// A profile-program step's ARGUMENT ROLE — the closed per-verb enum
/// that, with a loop and step index, addresses one expression inside a
/// [`crate::ProfileProgram`] (LIB-SWITCH §4c, VQ3). Roles are named by
/// what the argument IS in the verb's own vocabulary, never by
/// position; [`StepArg::dimension`] carries V2's dimension table.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum StepArg {
    /// An authored on-path point's x (`start`, `at`, an arc spec's anchor, the
    /// far-end `to`).
    PointX,
    /// That point's y.
    PointY,
    /// A leg target's x (`line_to`, `arc_to`'s modes with an endpoint,
    /// `ellipse_to`, `arc_onto` — the `Point` target
    /// form).
    TargetX,
    /// That target's y.
    TargetY,
    /// A `Via` mode's through-point x.
    ViaX,
    /// That through-point's y.
    ViaY,
    /// A carrier centre's x (the `Center` mode, `circle`,
    /// `circle_split`), an ellipse's, or a `rectangle`'s centre's.
    CenterX,
    /// That centre's y.
    CenterY,
    /// A `toward` director's x component (Scalar — ratio only), or
    /// another written direction's, the same: `ellipse_to`'s `along`,
    /// `ellipse`'s, or the one `arc_onto`'s target arrives along.
    DirX,
    /// That director's y component.
    DirY,
    /// The `angle(θ)` director, or the angle `arc_onto`'s target arrives
    /// along.
    AngleVal,
    /// The `turn(δ)` rotation.
    TurnVal,
    /// A `line(len)` length.
    Length,
    /// A radius (`fillet`, `circle`, `circle_split`).
    Radius,
    /// An `arc_to` bulge (authored data, Scalar).
    Bulge,
    /// A `circle_split` first-vertex phase (Angle).
    Phase,
    /// **§2c** an arc spec's carrier radius (`Radius`/`Sweep`/`ArcLen`).
    CarrierRadius,
    /// **§2c** a `Sweep` spec's swept central angle.
    SweepVal,
    /// **§2c** an `ArcLen` spec's arc length.
    ArcLenVal,
    /// **§2c** a fused step's ARRIVAL-spec carrier centre x (the spec₂
    /// role twin — a fused step carries two specs, so the arrival's
    /// roles are distinct).
    Center2X,
    /// That centre's y.
    Center2Y,
    /// The arrival spec's through-point x.
    Via2X,
    /// That through-point's y.
    Via2Y,
    /// The arrival spec's target x.
    Target2X,
    /// That target's y.
    Target2Y,
    /// The arrival spec's carrier radius.
    CarrierRadius2,
    /// The arrival spec's swept central angle.
    ///
    /// **This role and the two below it exist for HAND-BUILT
    /// programs.** No recording surface can put a `Sweep`, `ArcLen` or
    /// `Bulge` in a fused step's arrival position — `profile`'s
    /// `family::ArrivalSpec` is implemented for `Center`, `Via` and
    /// `Radius` alone — and the replay refuses the shape, so a program
    /// carrying one has no value. A document holds it all the same:
    /// [`crate::ProgramStep`]'s fields are public data by design (the
    /// node-slot pattern), and the document doors judge no step's
    /// order. Slot addressing
    /// is total over the data type, so the arrival spec's argument
    /// gets its own role rather than sharing the incoming spec's.
    SweepVal2,
    /// The arrival spec's arc length.
    ArcLenVal2,
    /// The arrival spec's bulge.
    Bulge2,
    /// An `ellipse_to`'s stretch factor (Scalar).
    Stretch,
    /// An `ellipse`'s semi-axis along its direction.
    SemiAlong,
    /// An `ellipse`'s semi-axis across its direction.
    SemiAcross,
    /// A `rectangle`'s extent along x.
    Width,
    /// A `rectangle`'s extent along y.
    Height,
    /// A block's index ([`crate::LoopEntry::Each`]): the count of
    /// copies it draws, read as the index it repeats over.
    Index,
}

impl StepArg {
    /// A prose label — the one spelling a user-facing rendering uses,
    /// so a step argument never reaches a reader as `Debug`.
    ///
    /// Named by what the argument IS in the verb's vocabulary, as the
    /// variants are: a coordinate reads as its point plus its axis
    /// (`centre x`), so a panel can put a 2-D point's two roles beside
    /// each other and a reader can see that is what they are. The
    /// arrival-spec twins of a fused step say so rather than carrying a
    /// bare `2`.
    pub fn label(self) -> &'static str {
        match self {
            Self::PointX => "point x",
            Self::PointY => "point y",
            Self::TargetX => "target x",
            Self::TargetY => "target y",
            Self::ViaX => "via x",
            Self::ViaY => "via y",
            Self::CenterX => "centre x",
            Self::CenterY => "centre y",
            Self::DirX => "direction x",
            Self::DirY => "direction y",
            Self::AngleVal => "angle",
            Self::TurnVal => "turn",
            Self::Length => "length",
            Self::Radius => "radius",
            Self::Bulge => "bulge",
            Self::Phase => "phase",
            Self::CarrierRadius => "carrier radius",
            Self::SweepVal => "sweep",
            Self::ArcLenVal => "arc length",
            Self::Center2X => "arrival centre x",
            Self::Center2Y => "arrival centre y",
            Self::Via2X => "arrival via x",
            Self::Via2Y => "arrival via y",
            Self::Target2X => "arrival target x",
            Self::Target2Y => "arrival target y",
            Self::CarrierRadius2 => "arrival carrier radius",
            Self::SweepVal2 => "arrival sweep",
            Self::ArcLenVal2 => "arrival arc length",
            Self::Bulge2 => "arrival bulge",
            Self::Stretch => "stretch",
            Self::SemiAlong => "semi-axis along",
            Self::SemiAcross => "semi-axis across",
            Self::Width => "width",
            Self::Height => "height",
            Self::Index => "index",
        }
    }

    /// The dimension an expression in this role must have (V2's table:
    /// coordinates/lengths/radii Length; angle/turn/phase Angle;
    /// bulge, director components and stretch Scalar — ratio only).
    pub fn dimension(self) -> Dimension {
        match self {
            Self::PointX
            | Self::PointY
            | Self::TargetX
            | Self::TargetY
            | Self::ViaX
            | Self::ViaY
            | Self::CenterX
            | Self::CenterY
            | Self::Length
            | Self::Radius
            | Self::CarrierRadius
            | Self::ArcLenVal
            | Self::Center2X
            | Self::Center2Y
            | Self::Via2X
            | Self::Via2Y
            | Self::Target2X
            | Self::Target2Y
            | Self::CarrierRadius2
            | Self::ArcLenVal2
            | Self::SemiAlong
            | Self::SemiAcross
            | Self::Width
            | Self::Height => Dimension::Length,
            Self::AngleVal | Self::TurnVal | Self::Phase | Self::SweepVal | Self::SweepVal2 => {
                Dimension::Angle
            }
            Self::DirX | Self::DirY | Self::Bulge | Self::Bulge2 | Self::Stretch => {
                Dimension::Scalar
            }
            Self::Index => Dimension::Count,
        }
    }

    /// **Whether an expression in this role is a RADIUS** — the length
    /// an arc is drawn at, as against a coordinate or a distance
    /// travelled.
    ///
    /// The distinction is the vocabulary's own and belongs beside
    /// [`StepArg::dimension`], which cannot make it: every radius is a
    /// `Length` and so is every coordinate. A consumer asking "which of
    /// this step's arguments could name the radius of an edge it drew"
    /// asks here rather than keeping a list of variant names, so a role
    /// added to this enum is answered by the author of that role and
    /// not silently missed.
    ///
    /// The match is exhaustive and takes no wildcard arm: a new role
    /// fails to compile until it is dispositioned.
    #[must_use]
    pub fn is_radius(self) -> bool {
        match self {
            Self::Radius | Self::CarrierRadius | Self::CarrierRadius2 => true,
            Self::PointX
            | Self::PointY
            | Self::TargetX
            | Self::TargetY
            | Self::ViaX
            | Self::ViaY
            | Self::CenterX
            | Self::CenterY
            | Self::DirX
            | Self::DirY
            | Self::AngleVal
            | Self::TurnVal
            | Self::Length
            | Self::Bulge
            | Self::Phase
            | Self::SweepVal
            | Self::ArcLenVal
            | Self::Center2X
            | Self::Center2Y
            | Self::Via2X
            | Self::Via2Y
            | Self::Target2X
            | Self::Target2Y
            | Self::SweepVal2
            | Self::ArcLenVal2
            | Self::Bulge2
            | Self::Stretch
            | Self::SemiAlong
            | Self::SemiAcross
            | Self::Width
            | Self::Height
            | Self::Index => false,
        }
    }
}

/// The NAMED expression-slot identities (spec D5: a per-node-type
/// named enum, never an index). Each variant carries its required
/// dimension ([`SlotId::dimension`]) and structural flag
/// ([`SlotId::is_structural`]).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub enum SlotId {
    /// An extrude's distance (Length).
    Distance,
    /// How far an extrude's far end stands sideways of its profile along
    /// one of the profile's own axes (Length), `0` along both for a
    /// straight extrude.
    Slide(crate::SketchAxis),
    /// A fillet's constant blend radius (Length).
    Radius,
    /// A chamfer's setback along both supports (Length). Named apart
    /// from [`SlotId::Radius`] because it is a different quantity: a
    /// radius is a rolling ball's, a setback is a distance measured
    /// along each support face from the source edge, and a panel that
    /// spelled both "radius" would be lying about one of them.
    ChamferDistance,
    /// A shell's wall thickness (Length) — the magnitude every boundary
    /// face is offset inward by. Named apart from [`SlotId::Radius`]
    /// and [`SlotId::ChamferDistance`] for the reason those two are
    /// named apart from each other: a wall thickness is neither a
    /// rolling ball's radius nor a setback along a support, and a
    /// panel that spelled it as either would be lying about it.
    ShellThickness,
    /// The angle a draft leaves each wall at with the pull (Angle):
    /// positive turns the wall's outward normal toward the pull.
    DraftAngle,
    /// The least angle a claim asks faces to lean from the pull by
    /// ([`crate::Claim::LeastDraft`], Angle): the quantity
    /// [`SlotId::DraftAngle`] sets, so one variable can serve both.
    LeastDraft,
    /// A revolve's sweep angle (Angle).
    RevolveAngle,
    /// A move of the line a revolve turns about, where that is one of
    /// its profile's axes moved ([`crate::Pose2Def::Moved`]). The number
    /// is the line's own, held by the variable the revolve reads, and
    /// addressed at the revolve reading it ([`crate::Doc::slots`]).
    AxisLine(crate::pose2::LineMove),
    /// A tube's MAJOR radius — the spine circle's radius, from the
    /// spine centre to the tube's own centreline (Length).
    ///
    /// Both tube kinds carry it: hollowness is spelled by node kind,
    /// so the parameters the two artifacts share have one slot each.
    TubeMajorRadius,
    /// A tube's MINOR radius — the tube's own cross-sectional radius
    /// (Length). On [`crate::Node::HollowTube`] this is the OUTER
    /// minor radius, exactly as the kernel door reads it.
    ///
    /// Named apart from [`SlotId::Radius`] for the reason
    /// [`SlotId::ChamferDistance`] is: a blend radius is a rolling
    /// ball's, and a panel that spelled both "radius" would be lying
    /// about one of them.
    TubeMinorRadius,
    /// A tube window's start angle about the spine axis, measured from
    /// the reference direction (Angle). Present only on an
    /// [`TubeWindow::Arc`] window — a full ring carries no window
    /// slot, because there is no angle to drive.
    TubeWindowStart,
    /// A tube window's end angle, same frame and units
    /// ([`SlotId::TubeWindowStart`]).
    TubeWindowEnd,
    /// A hollow tube's wall thickness (Length) — the one slot
    /// [`crate::Node::Tube`] does not carry, because a solid tube has
    /// no wall to drive.
    TubeWall,
    /// The coincidence distance an import reads its file at (Length),
    /// where one is written ([`crate::ImportUncertainty::Written`]).
    ImportUncertainty,
    /// A slide of a loft section's station ([`StationMove::Slide`]):
    /// the `step`th move of section `section`'s station, sections
    /// counted in skin order from the first, which has none.
    StationSlide {
        /// Which section, in skin order.
        section: usize,
        /// The move's place in the station.
        step: usize,
    },
    /// A spin of a loft section's station ([`StationMove::Spin`]),
    /// addressed as [`SlotId::StationSlide`] is.
    StationSpin {
        /// Which section, in skin order.
        section: usize,
        /// The move's place in the station.
        step: usize,
    },
    /// **How far along its side a strut of a loft ends**
    /// ([`LoftStrutEnd::Along`]): a part of the side's length, from the
    /// start of the piece as drawn.
    StrutFraction {
        /// The strut's place in the match's list.
        strut: usize,
        /// Which section, in skin order.
        section: usize,
    },
    /// A slide value's length ([`crate::mate::Value`]).
    ValueSlide {
        /// Which constraint of the placement: the value.
        constraint: ConstraintId,
    },
    /// A spin value's angle ([`crate::mate::Value`]).
    ValueSpin {
        /// Which constraint of the placement: the value.
        constraint: ConstraintId,
    },
    /// One end of a clearance assertion's band (Length): `≥ c` and
    /// `= c` hold the low end, `≤ c` the high end, a band both
    /// ([`crate::measure::ClearanceBounds`]).
    ClearanceBound(crate::measure::BoundEnd),
    /// The bound of an assertion over a value
    /// ([`crate::Claim::Value`]), at the dimension of the value it
    /// bounds. That is the document's to say and not the address's
    /// ([`crate::Doc::slot_dimension`]), so [`SlotId::dimension`] has
    /// none for it.
    Bound,
    /// A loft's v-direction interpolation degree (Book §10.3) —
    /// STRUCTURAL: changing it changes the produced surface's knot
    /// vector, so it is Count-typed like every other
    /// structure-selecting slot (spec D3/A8).
    VDegree,
    /// A path sweep's heading: the direction in the profile's plane,
    /// from the profile's x axis about its normal, of the path's left,
    /// the side a counterclockwise turn bends toward (Angle).
    Heading,
    /// A screw's climb: how far its section rises along the axis in one
    /// turn (Length). Its sign is the hand, positive right-handed.
    Climb,
    /// How many turns a screw makes (Scalar): any positive number, whole
    /// or not ([`ScrewExtent::Turns`]).
    Turns,
    /// How long a screw's body is along its axis (Length), positive
    /// ([`ScrewExtent::Length`]).
    ScrewLength,
    /// Where a screw's axis crosses the plane of a section drawn across
    /// it, along the section's x ([`ScrewStance::Across`], Length).
    AcrossX,
    /// [`SlotId::AcrossX`] along the section's y (Length).
    AcrossY,
    /// An OPERAND field (D10: an operand is a read): the slot holds a
    /// read of a variable of [`crate::OperandSlot::kind`]'s kind, written
    /// through the same door as an expression slot
    /// ([`crate::DocEdit::SetParam`] with a [`crate::SlotValue::Read`]).
    /// It has a kind and no dimension ([`SlotId::kind`],
    /// [`SlotId::dimension`]).
    Operand(crate::OperandSlot),
    /// Index `k` of the indexed read at body seat `seat`
    /// ([`crate::BodyRead`], REFERENCES DM3): a `Count`, so STRUCTURAL
    /// (which member is read is structure). A plain read carries no
    /// index slot.
    Index {
        /// The body seat whose read it indexes.
        seat: crate::OperandSlot,
        /// Which of the family's indices, from 0.
        k: usize,
    },
    /// Index `k` of the `key`th member that entry `entry` of the node's
    /// list leaves out of its family ([`crate::Spell::All`], `…xs less
    /// xs[k]`): a `Count`, as a member read's index is, so STRUCTURAL.
    LeftOut {
        /// Which entry of the node's one list, from 0.
        entry: u32,
        /// Which of the members it leaves out, from 0.
        key: u32,
        /// Which of the family's indices, from 0.
        k: u32,
    },
    /// One expression inside a profile PROGRAM (LIB-SWITCH §4c): loop
    /// index, step index, argument role. The LOOP coordinate is a VQ3
    /// sharpening of the design's `(step, arg)` sketch — a profile is
    /// plane + several loops, so the address needs it. Step indices are
    /// stable under every slot edit because program STRUCTURE changes
    /// only by [`crate::DocEdit::SetProgram`], which keeps every kept
    /// step's names as they are spelled and reports every name on a
    /// piece the new program does not draw and the old one drew, or
    /// could not be replayed to say (V2, `crates/profile/README.md`);
    /// for the carrier loop forms (`circle`/`circle_split`) `step` is 0.
    Profile {
        /// The loop's index in the program (description order).
        loop_: u32,
        /// The step's index within the loop's chain (0 for carrier
        /// forms).
        step: u32,
        /// Which of the step's arguments.
        arg: StepArg,
    },
}

/// **What dimension a node's slot takes in a document**
/// ([`crate::Doc::slot_dimension`], which says which slot answers what).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotDimension {
    /// Exactly this one.
    Is(Dimension),
    /// Any: a number written there is taken in its own dimension, since
    /// nothing the document holds says one.
    Unfixed,
    /// None: an operand holds a read, and no number.
    Operand,
    /// The document holds no such node, or the node no such slot.
    Absent,
}

impl SlotDimension {
    /// The one dimension the slot takes, where there is one.
    pub fn dimension(self) -> Option<Dimension> {
        match self {
            Self::Is(dim) => Some(dim),
            Self::Unfixed | Self::Operand | Self::Absent => None,
        }
    }

    /// **The dimension a variable the document does not hold is read
    /// at** in the slot, so that the slot can still be written out:
    /// a plain number's where nothing says one. `None` where the slot
    /// holds no number.
    pub(crate) fn read_at(self) -> Option<Dimension> {
        match self {
            Self::Is(dim) => Some(dim),
            Self::Unfixed => Some(Dimension::Scalar),
            Self::Operand | Self::Absent => None,
        }
    }
}

impl SlotId {
    /// **The kinds a value in this slot may have** — total over the
    /// vocabulary: a scalar slot holds exactly its dimension's kind
    /// ([`SlotKind::Is`]), an operand its field's
    /// ([`crate::OperandSlot::kind`]), and [`SlotId::Bound`] a number,
    /// of the kind the document fixes. Every door that writes a slot
    /// asks this of what the write reads.
    ///
    /// [`SlotKind::Is`]: crate::SlotKind::Is
    pub fn kind(self) -> crate::SlotKind {
        match (self, self.dimension()) {
            (Self::Operand(operand), _) => operand.kind(),
            (Self::Bound, _) => crate::SlotKind::Number,
            (_, Some(dim)) => crate::SlotKind::Is(crate::VarKind::from(dim)),
            (_, None) => unreachable!("every other slot's address fixes its dimension"),
        }
    }

    /// The dimension this ADDRESS fixes for an expression in the slot
    /// (checked by `apply` on insert and on every expression edit, spec
    /// D6): `None` for an operand, which holds a read and no expression,
    /// and for [`SlotId::Bound`], whose dimension is read from the value
    /// it bounds. [`crate::Doc::slot_dimension`] answers a held node's
    /// slot, that one included.
    pub fn dimension(self) -> Option<Dimension> {
        Some(match self {
            Self::Distance
            | Self::Slide(_)
            | Self::Radius
            | Self::ChamferDistance
            | Self::ShellThickness
            | Self::TubeMajorRadius
            | Self::TubeMinorRadius
            | Self::TubeWall
            | Self::ImportUncertainty
            | Self::Climb
            | Self::ScrewLength
            | Self::AcrossX
            | Self::AcrossY => Dimension::Length,
            Self::Turns => Dimension::Scalar,
            Self::RevolveAngle
            | Self::DraftAngle
            | Self::LeastDraft
            | Self::Heading
            | Self::TubeWindowStart
            | Self::TubeWindowEnd => Dimension::Angle,
            Self::AxisLine(moved) => moved.dimension(),
            Self::VDegree | Self::Index { .. } | Self::LeftOut { .. } => Dimension::Count,
            Self::StationSlide { .. } => Dimension::Length,
            Self::StationSpin { .. } => Dimension::Angle,
            Self::StrutFraction { .. } => Dimension::Scalar,
            Self::ValueSlide { .. } | Self::ClearanceBound(_) => Dimension::Length,
            Self::ValueSpin { .. } => Dimension::Angle,
            // Profile-program roles carry V2's per-role table. One is
            // Count, a block's index, which is structural as every
            // count slot is: which index a block repeats over is how
            // many copies it draws. Every other is not: program
            // structure is otherwise the STEP LIST, which no slot
            // addresses — it changes by `DocEdit::SetProgram`, which
            // rewrites no name and reports every one whose piece the
            // new program does not draw, unless the old one under the
            // current values did not draw it either (DM7).
            Self::Profile { arg, .. } => arg.dimension(),
            Self::Operand(_) | Self::Bound => return None,
        })
    }

    /// [`Self::dimension`] of an address known to fix one: a slot the
    /// caller names, as a constructor's argument or a profile step's.
    /// It panics at an operand and at [`SlotId::Bound`], so a caller
    /// holding any slot of a node asks [`crate::Doc::slot_dimension`].
    pub fn expr_dimension(self) -> Dimension {
        self.dimension()
            .unwrap_or_else(|| unreachable!("{self:?} is a slot whose address fixes no dimension"))
    }

    /// **Spec D6's slot rule over ONE address and one candidate
    /// expression**: the comparison itself, with nowhere else to write
    /// it down. `None` at a [`SlotId::Bound`], whose dimension no
    /// address fixes: [`Node::assertion_bound_fault`] is its rule.
    ///
    /// Every door that decides whether an expression may sit in a slot
    /// asks this — [`Node::formula_dimension_fault`] per slot of an
    /// authored node, and `edit`'s `set_slot` of a formula the node
    /// does not hold yet, which is why the subject is a `(slot, expr)`
    /// pair rather than a node.
    pub(crate) fn dimension_fault<L: crate::expr::LeafSet>(
        self,
        read: profile::ReadAs,
        expr: &crate::expr::ExprTree<L>,
    ) -> Option<SlotDimensionFault> {
        // A lone `0` stands at every slot's dimension (VR6).
        let refused = self != Self::Bound && self.dimension() != Some(expr.dim());
        (refused && !expr.is_zero()).then(|| SlotDimensionFault {
            slot: self,
            read,
            expected: self.kind(),
            found: expr.dim(),
        })
    }

    /// Whether this slot is a STRUCTURAL parameter (spec D3: the
    /// structural/continuous distinction is typed, not emergent —
    /// structural slots are exactly those whose address fixes a Count).
    /// [`SlotId::Bound`] is none: a count's bound shapes nothing.
    pub fn is_structural(self) -> bool {
        self.dimension() == Some(Dimension::Count)
    }

    /// A prose label — the one spelling a user-facing rendering uses,
    /// so a slot never reaches a reader as `Debug`.
    ///
    /// It exists for the same reason [`Axis3::label`] does: a profile
    /// slot reads as its address plus its role. A panel that spelled these
    /// itself would be a second naming of the vocabulary, drifting from
    /// it silently.
    ///
    /// A step's argument is said as one of a program read as `read`: a
    /// path's by its step alone. [`Node::slot_label`] says it as its node
    /// does.
    pub fn label(self, read: profile::ReadAs) -> String {
        match self {
            Self::Distance => "distance".to_owned(),
            Self::Slide(crate::SketchAxis::X) => "slide x".to_owned(),
            Self::Slide(crate::SketchAxis::Y) => "slide y".to_owned(),
            Self::Radius => "radius".to_owned(),
            Self::ChamferDistance => "chamfer distance".to_owned(),
            Self::ShellThickness => "shell thickness".to_owned(),
            Self::DraftAngle => "draft angle".to_owned(),
            Self::LeastDraft => "least draft".to_owned(),
            Self::RevolveAngle => "revolve angle".to_owned(),
            Self::AxisLine(moved) => moved.label().to_owned(),
            Self::TubeMajorRadius => "tube major radius".to_owned(),
            Self::TubeMinorRadius => "tube minor radius".to_owned(),
            Self::TubeWindowStart => "tube window start".to_owned(),
            Self::TubeWindowEnd => "tube window end".to_owned(),
            Self::TubeWall => "tube wall".to_owned(),
            Self::ImportUncertainty => "uncertainty".to_owned(),
            Self::VDegree => "degree between sections".to_owned(),
            Self::Heading => "heading".to_owned(),
            Self::Climb => "climb".to_owned(),
            Self::Turns => "turns".to_owned(),
            Self::ScrewLength => "length".to_owned(),
            Self::AcrossX => "across x".to_owned(),
            Self::AcrossY => "across y".to_owned(),
            Self::Operand(operand) => operand.label(),
            Self::Index { seat, k: 0 } => format!("{} index", seat.label()),
            Self::Index { seat, k } => {
                format!("{} index {}", seat.label(), crate::operand::ordinal(k))
            }
            Self::LeftOut { entry, key, k } => {
                let nth = |n: u32| u64::from(n) + 1;
                let mut label = format!("entry {}'s left-out member", nth(entry));
                if key > 0 {
                    label += &format!(" ({})", nth(key));
                }
                if k > 0 {
                    label += &format!(", index {}", nth(k));
                }
                label
            }
            Self::Profile { loop_, step, arg } => {
                format!("{} · {}", read.step_at(loop_, step), arg.label())
            }
            Self::StationSlide { section, step } => station_move("slide", section, step),
            Self::StationSpin { section, step } => station_move("spin", section, step),
            Self::StrutFraction { strut, section } => format!(
                "strut {} fraction on section {}",
                crate::operand::ordinal(strut),
                crate::operand::ordinal(section)
            ),
            Self::ValueSlide { .. } => String::from("slide value"),
            Self::ValueSpin { .. } => String::from("spin value"),
            Self::ClearanceBound(end) => format!("{} bound", end.label()),
            Self::Bound => String::from("bound"),
        }
    }

    /// Whether this slot addresses a value's number — an address only a
    /// value carries.
    pub fn is_value(self) -> bool {
        matches!(self, Self::ValueSlide { .. } | Self::ValueSpin { .. })
    }
}

impl SlotId {
    /// The word that agrees with the slot's label as a sentence's subject
    /// ([`crate::OperandSlot::agree`]).
    #[must_use]
    pub fn agree(self, one: &'static str, many: &'static str) -> &'static str {
        match self {
            Self::Operand(seat) => seat.agree(one, many),
            _ => one,
        }
    }
}

/// One declaration crossing a split seam (ASM-4 D-2; ASSEMBLY-DESIGN
/// A4: "the seam is the crossing declarations" — each entry is a
/// (wrapped name, declaration) pair against the pinned document).
///
/// **INHABITED as of ASM-R2b D-4** — the hook ASM-4 named is taken up
/// by its one intended inhabitant, the crossing MATE EDGE. The
/// obligation ASM-4 recorded here is discharged with it: the record
/// now feeds the instantiate node's content key and is file data.
///
/// An enum with a single variant, not a struct, for the reason ASM-4
/// gave: a crossing is whatever KIND of edge crossed, and mates are
/// the only kind of edge that can cross today. A second kind extends
/// this enum rather than retrofitting a shape onto the first.
///
/// **A crossing's two references are FACE names** ([`FaceName`]), the
/// kind fixed by the type as a mate side's selection is. A crossing is
/// written out of the two sides of a mate (`Face` selections), so the
/// fields are face names by construction, and this is the record SAYING what the
/// split guarantees rather than the readers re-asking it. The wire
/// asks the question once, in `FaceName`'s `Deserialize`, so a file
/// whose crossing names an edge refuses at the load door's parse; the
/// split's own re-wrap is one call at this boundary rather than one
/// per reader.
///
/// **A crossing cannot be built from a bare name**, which is the whole
/// claim, pinned where a claim about types belongs:
///
/// ```compile_fail,E0308
/// let _ = editor_core::InterfaceCrossing::Mate {
///     outer: named(editor_core::EntityKind::Edge),
///     inner: named(editor_core::EntityKind::Edge),
/// };
///
/// fn named(kind: editor_core::EntityKind) -> editor_core::StableName {
///     editor_core::StableName {
///         kind,
///         node: editor_core::RecipeNodeId::new(0, 0),
///         path: Vec::new(),
///     }
/// }
/// ```
///
/// The RUNNING twin below — the same body, differing only in that the
/// two references are made through [`FaceName::new`] — is why that
/// block proves anything.
///
/// ```
/// let face = || {
///     editor_core::FaceName::new(named(editor_core::EntityKind::Face))
///         .expect("a face name is a face")
/// };
///
/// let _ = editor_core::InterfaceCrossing::Mate {
///     outer: face(),
///     inner: face(),
/// };
///
/// fn named(kind: editor_core::EntityKind) -> editor_core::StableName {
///     editor_core::StableName {
///         kind,
///         node: editor_core::RecipeNodeId::new(0, 0),
///         path: Vec::new(),
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum InterfaceCrossing {
    /// A mate whose two ends landed on OPPOSITE SIDES of the split cut
    /// (A4: "every mate edge crossing the cut becomes the interface
    /// record in the remainder").
    ///
    /// `outer` is the reference that stayed in the remainder; `inner`
    /// is the reference that moved into the part, spelled in the
    /// PART's own names — unwrapped, because that is what the part's
    /// product answers to and re-verification resolves against. The
    /// remainder's mate reads that name under the instance's mark, and
    /// storing the host spelling too would be storing a derivable fact.
    ///
    /// **No provenance.** A crossing carries what the seam needs and
    /// nothing about where it came from: the mate the split observed
    /// is not a field, because no door resolves it, nothing
    /// recomputes from it, and an id the record cannot keep honest —
    /// a later delete of the mate is not reported — is a reference
    /// with no reader to protect.
    Mate {
        /// The remainder-side reference — the one the mate keeps.
        outer: FaceName,
        /// The part-side reference, in the part's own names — the one
        /// that moved, remapped into the part's node numbering.
        inner: FaceName,
    },
}

/// The interface record of an instantiate seam (ASM-4 D-2): the
/// declarations that crossed the cut when the referenced document was
/// split out. Ordinary node data — recorded by the split that minted
/// the instance, carried by every instantiate node (empty when nothing
/// crossed or the instance was authored directly).
///
/// An ABSENT record on the wire is the empty record (the A11
/// placement-registry precedent: a missing entry is the identity, not
/// a hole), so the empty state costs no bytes and moves no pin.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterfaceRecord {
    /// The crossing declarations, in the deterministic order the split
    /// collected them (the pre-split document's mate order). Empty for
    /// a directly-authored instance, and for a split that no mate
    /// crossed.
    pub crossings: Vec<InterfaceCrossing>,
}

impl InterfaceRecord {
    /// Whether the record carries no crossings — the wire-presence
    /// test (an empty record serializes as nothing at all).
    pub fn is_empty(&self) -> bool {
        self.crossings.is_empty()
    }
}

/// The traversed window of a tube's spine arc, as RECIPE DATA — the
/// document's spelling of [`sweep::TubeWindow`].
///
/// Two spellings, not one with an optional pair: an exactly full ring
/// must SAY [`TubeWindow::Full`], which is the kernel door's own
/// contract (a window reaching one period refuses
/// `FullRangeWindow`). Carrying `Full` as a distinguished variant is
/// what makes that contract expressible in the recipe rather than
/// re-derived from two angles at every reader.
///
/// The variant is STRUCTURAL: it decides whether the node has window
/// slots at all, so it changes by re-authoring the node, never through
/// a slot edit. An `Arc`'s two angles are ordinary continuous slots
/// ([`SlotId::TubeWindowStart`] / [`SlotId::TubeWindowEnd`]).
///
/// **Not canonicalized.** `t1 ≤ t0` is a REVERSED window, which the
/// kernel refuses typed (`DegenerateWindow`); swapping the two here
/// would silently author a different tube than the caller asked for.
///
/// **And so neither tube kind gets a canonicalizing construction
/// door**, which the spec asked for and which is satisfied VACUOUSLY
/// here — measured, not skipped. A canonicalizing door exists where a
/// payload is SET-SHAPED and two spellings denote one artifact:
/// [`Node::fillet`]/[`Node::chamfer`] sort and dedupe a selection.
/// Every field either tube kind
/// carries is a scalar, a bare direction, a node id, or this
/// two-variant window — nothing set-shaped, nothing with a second
/// spelling to fold — so a door could only re-wrap the struct
/// literal. The one place canonicalization could have applied is the
/// window's angle pair, and the paragraph above is why it must not.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum TubeWindow<S = crate::VarId> {
    /// The full ring — the donut.
    Full,
    /// The arc from `t0` to `t1`, radians about the spine axis from the
    /// reference direction, right-handed. Wedge caps close the ends.
    Arc {
        /// The window's start angle ([`SlotId::TubeWindowStart`]).
        t0: S,
        /// The window's end angle ([`SlotId::TubeWindowEnd`]).
        t1: S,
    },
}

/// **One move of a loft section's station**: a slide along, or a spin
/// about, one of the first section's own axes through its origin, by one
/// `Length` or one `Angle` (FORK-MOVE: no slot holds a component).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum StationMove<S = crate::VarId> {
    /// Slid along the axis by a length ([`SlotId::StationSlide`]).
    Slide {
        /// The first section's axis it slides along.
        along: Axis3,
        /// How far (Length).
        by: S,
    },
    /// Spun about the axis by an angle, right-handed
    /// ([`SlotId::StationSpin`]).
    Spin {
        /// The first section's axis it spins about.
        about: Axis3,
        /// How far (Angle).
        by: S,
    },
}

/// **A loft section after the first**: its profile, drawn in its own
/// plane, and its station, the moves that carry that plane from the
/// first section's, applied in the order written.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound(
    serialize = "R: serde::Serialize, S: serde::Serialize",
    deserialize = "R: serde::Deserialize<'de>, S: serde::Deserialize<'de>"
))]
pub struct LoftSection<R = crate::VarId, S = crate::VarId> {
    /// The section's profile node.
    pub profile: R,
    /// The moves from the first section's plane to this one's.
    pub station: Vec<StationMove<S>>,
    /// The section's minted id ([`SectionId`]): the id it keeps
    /// through an edit, or `None` where none is minted yet — a section
    /// an `InsertNode` or a `SetLoftSections` adds, which that door
    /// mints. Every section of a loft the document holds carries one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<SectionId>,
}

/// **Which point of one section of a loft joins which point of the
/// next** (`crates/sweep/README.md`, "A loft's correspondence is written
/// on the loft"). The sections do not say, so every loft carries one, and
/// it is the rule that is stored and not the points it gives: an edit to
/// a profile moves them.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LoftMatch<S = crate::VarId> {
    /// Vertex `k` of every section's loop on one strut, counted from each
    /// loop's written start. Every section needs as many.
    InOrder,
    /// The author's own struts, in any order. Every vertex of every
    /// section needs one.
    Struts(Vec<LoftStrut<S>>),
    /// Two points correspond where the sections face the same way: one
    /// plane touches both with both on one side of it. Every outline has
    /// to be convex and every section parallel to the first. A wall that
    /// comes to a corner needs v-degree 1, and only there are holes held to
    /// keep clear of each other.
    Wrap,
}

/// **One strut of [`LoftMatch::Struts`]**: a seam of the loft, through
/// one point of every section.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoftStrut<S = crate::VarId> {
    /// Where it meets each section, first to last.
    pub ends: Vec<LoftStrutEnd<S>>,
    /// The strut's minted id, as [`LoftSection::id`] is a section's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<StrutId>,
}

/// **Where a strut meets one section**, by the piece of its profile that
/// the author drew, so the point goes where the piece goes.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum LoftStrutEnd<S = crate::VarId> {
    /// The vertex, or the station, where `piece` starts. An edit that puts
    /// a corner inside the piece leaves the end where the piece that keeps
    /// the name starts.
    Vertex {
        /// The piece.
        piece: DrawnPiece,
    },
    /// Part way along `piece`.
    Along {
        /// The piece.
        piece: DrawnPiece,
        /// How far, by arc length from where the piece starts as drawn,
        /// as a part of its whole length ([`SlotId::StrutFraction`]).
        fraction: S,
    },
}

impl<S> LoftStrutEnd<S> {
    /// The piece it is on.
    #[must_use]
    pub fn piece(&self) -> &DrawnPiece {
        match self {
            Self::Vertex { piece } | Self::Along { piece, .. } => piece,
        }
    }

    /// The piece it is on, to re-point.
    pub(crate) fn piece_mut(&mut self) -> &mut DrawnPiece {
        match self {
            Self::Vertex { piece } | Self::Along { piece, .. } => piece,
        }
    }
}

macro_rules! strut_rows {
    ($matching:expr, $out:expr) => {{
        if let LoftMatch::Struts(struts) = $matching {
            for (strut, listed) in struts.into_iter().enumerate() {
                let LoftStrut { ends, id: _ } = listed;
                for (section, end) in ends.into_iter().enumerate() {
                    if let LoftStrutEnd::Along { piece: _, fraction } = end {
                        $out.push((SlotId::StrutFraction { strut, section }, fraction));
                    }
                }
            }
        }
    }};
}

impl<S> LoftMatch<S> {
    /// The struts listed, none where the match lists none.
    #[must_use]
    pub fn struts(&self) -> &[LoftStrut<S>] {
        match self {
            Self::InOrder | Self::Wrap => &[],
            Self::Struts(struts) => struts,
        }
    }

    /// The struts listed, to write.
    pub(crate) fn struts_mut(&mut self) -> &mut [LoftStrut<S>] {
        match self {
            Self::InOrder | Self::Wrap => &mut [],
            Self::Struts(struts) => struts,
        }
    }

    /// The fraction rows, shared.
    pub(crate) fn rows(&self) -> Vec<(SlotId, &S)> {
        let mut out = Vec::new();
        strut_rows!(self, out);
        out
    }

    /// The fraction rows, exclusive.
    pub(crate) fn rows_mut(&mut self) -> Vec<(SlotId, &mut S)> {
        let mut out = Vec::new();
        strut_rows!(self, out);
        out
    }

    /// **This match in another slot form** ([`Node::try_map_slots`]'s
    /// rule).
    ///
    /// # Errors
    ///
    /// The first refusal of `f`.
    pub fn try_map<S2, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
    ) -> Result<LoftMatch<S2>, E> {
        Ok(match self {
            Self::InOrder => LoftMatch::InOrder,
            Self::Wrap => LoftMatch::Wrap,
            Self::Struts(struts) => LoftMatch::Struts(
                struts
                    .iter()
                    .map(|LoftStrut { ends, id }| {
                        Ok(LoftStrut {
                            ends: ends
                                .iter()
                                .map(|end| {
                                    Ok(match end {
                                        LoftStrutEnd::Vertex { piece } => LoftStrutEnd::Vertex {
                                            piece: piece.clone(),
                                        },
                                        LoftStrutEnd::Along { piece, fraction } => {
                                            LoftStrutEnd::Along {
                                                piece: piece.clone(),
                                                fraction: f(fraction)?,
                                            }
                                        }
                                    })
                                })
                                .collect::<Result<_, E>>()?,
                            id: *id,
                        })
                    })
                    .collect::<Result<_, E>>()?,
            ),
        })
    }
}

macro_rules! station_rows {
    ($section:expr, $station:expr, $out:expr) => {{
        for (step, m) in $station.into_iter().enumerate() {
            match m {
                StationMove::Slide { along: _, by } => {
                    $out.push((
                        SlotId::StationSlide {
                            section: $section,
                            step,
                        },
                        by,
                    ));
                }
                StationMove::Spin { about: _, by } => {
                    $out.push((
                        SlotId::StationSpin {
                            section: $section,
                            step,
                        },
                        by,
                    ));
                }
            }
        }
    }};
}

impl<R, S> LoftSection<R, S> {
    /// The rows of this section's station, as section `section` of its
    /// loft, shared.
    pub(crate) fn rows(&self, section: usize) -> Vec<(SlotId, &S)> {
        let mut out = Vec::new();
        station_rows!(section, &self.station, out);
        out
    }

    /// The rows of this section's station, exclusive.
    pub(crate) fn rows_mut(&mut self, section: usize) -> Vec<(SlotId, &mut S)> {
        let mut out = Vec::new();
        station_rows!(section, &mut self.station, out);
        out
    }

    /// **This section in another read and slot form**
    /// ([`Node::try_map_slots`]'s rule).
    ///
    /// # Errors
    ///
    /// The first refusal of `read` or `f`.
    pub fn try_map<R2, S2, E>(
        &self,
        read: impl FnOnce(&R) -> Result<R2, E>,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
    ) -> Result<LoftSection<R2, S2>, E> {
        Ok(LoftSection {
            id: self.id,
            profile: read(&self.profile)?,
            station: self
                .station
                .iter()
                .map(|m| {
                    Ok(match m {
                        StationMove::Slide { along, by } => StationMove::Slide {
                            along: *along,
                            by: f(by)?,
                        },
                        StationMove::Spin { about, by } => StationMove::Spin {
                            about: *about,
                            by: f(by)?,
                        },
                    })
                })
                .collect::<Result<_, E>>()?,
        })
    }
}

/// **THE slot table of a tube window: which [`SlotId`] each of its
/// expressions carries, in enumeration order** — none for a full ring,
/// the two angles for an arc. Both tube kinds read it through
/// `tube_rows`, so neither can come to disagree with the other about
/// which angle is which.
macro_rules! window_rows {
    ($window:expr, $out:expr) => {{
        match $window {
            TubeWindow::Full => {}
            TubeWindow::Arc { t0, t1 } => {
                $out.push((SlotId::TubeWindowStart, t0));
                $out.push((SlotId::TubeWindowEnd, t1));
            }
        }
    }};
}

/// **The shared and exclusive readers of one borrow-generic row
/// table**: `rows` and `rows_mut`, each running `$table!` over `self`
/// under its own borrow. The table is one text and match ergonomics
/// bind `&S` or `&mut S` from it, so the two readers list the
/// same rows in the same order. The table is also handed the reader's
/// own name, so a table that holds another value's table reads it
/// through the same borrow.
macro_rules! row_readers {
    ($vis:vis $table:ident -> $key:ty, $slot:ty) => {
        /// The rows of this value's slot table, shared.
        $vis fn rows(&self) -> Vec<($key, &$slot)> {
            let mut out = Vec::new();
            $table!(self, rows, out);
            out
        }

        /// The rows of this value's slot table, exclusive.
        $vis fn rows_mut(&mut self) -> Vec<($key, &mut $slot)> {
            let mut out = Vec::new();
            $table!(self, rows_mut, out);
            out
        }
    };
}
pub(crate) use row_readers;

/// The expression a slot table's rows pair with `key`, `None` when no
/// row names it — the one lookup every slot and role table is read
/// through, for either borrow.
pub(crate) fn find_row<K: PartialEq, E>(rows: Vec<(K, E)>, key: K) -> Option<E> {
    rows.into_iter()
        .find(|(k, _)| *k == key)
        .map(|(_, expr)| expr)
}

/// **How a sweep's section moves** (`crates/sweep/README.md`
/// `[sweep.screw]`): one motion, stated in one of its forms, and kept in
/// the form it was written in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SweepMotion<R = crate::VarId, S = crate::VarId> {
    /// Carried rigidly along a path, without turning about it (DESIGN
    /// `[variables.kinds]`). The path's start frame stands on the
    /// profile: its start at the profile's origin, its start tangent
    /// along the profile's +z, and its left (the side a counterclockwise
    /// turn bends toward) along `heading`, so a clockwise turn bends away
    /// from it.
    Path {
        /// The path it is carried along ([`crate::VarKind::Path`]).
        path: R,
        /// The direction in the profile's plane, from its x axis about
        /// its normal, of the path's left: the side its counterclockwise
        /// turns bend toward (Angle, [`SlotId::Heading`]): `0` is along
        /// x and `turn/4` along y.
        heading: S,
    },
    /// Turned about an axis as it rises along it.
    Screw {
        /// The axis, and how the section stands to it.
        stance: ScrewStance<R, S>,
        /// The rise for each turn, whose sign is the hand
        /// ([`SlotId::Climb`]).
        climb: S,
        /// How far it goes.
        extent: ScrewExtent<S>,
    },
}

/// **How far a screw goes** ([`sweep::ScrewExtent`]), kept in the form it
/// was written in: neither number is worked out from the other in the
/// document, so an edit of the climb keeps the one that was written. Which
/// it is changes by writing the node again, as a screw's stance does.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ScrewExtent<S = crate::VarId> {
    /// How many turns it makes ([`SlotId::Turns`]).
    Turns(S),
    /// How long its body is along the axis ([`SlotId::ScrewLength`]).
    Length(S),
}

/// **How a screw's section stands to its axis**, one datum with the axis
/// ([`sweep::ScrewSection`]): which it is decides what kind of section
/// the sweep reads ([`SweepMotion::section_seat`]), so it changes by
/// writing the node again and never by a slot edit.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ScrewStance<R = crate::VarId, S = crate::VarId> {
    /// A closed profile beside the axis, in a plane that holds it: a
    /// spring's wire.
    Beside {
        /// The axis, a line in the profile's coordinates that is no piece
        /// of the profile ([`crate::OperandSlot::AxisLine`],
        /// [`crate::LineFault::OwnPiece`]).
        axis: R,
    },
    /// An open outline, a [`crate::VarKind::Path`], in a plane that holds
    /// the axis, whose end is its start moved along the axis by one
    /// climb. The screw closes it about the axis: a threaded rod.
    Around {
        /// The axis, the outline's own x or y axis, moved
        /// ([`crate::OperandSlot::AxisLine`]): a piece of the outline
        /// would lie on it ([`crate::LineFault::OwnPiece`]).
        axis: R,
    },
    /// A closed profile in the plane square to the axis, which crosses
    /// it: a twisted bar.
    Across {
        /// Where the axis crosses the profile's plane, along its x and y
        /// ([`SlotId::AcrossX`], [`SlotId::AcrossY`]).
        at: [S; 2],
    },
}

/// **THE slot table of a sweep's motion**, in field order.
macro_rules! motion_rows {
    ($motion:expr, $rows:ident, $out:expr) => {{
        match $motion {
            SweepMotion::Path { path: _, heading } => $out.push((SlotId::Heading, heading)),
            SweepMotion::Screw {
                stance,
                climb,
                extent,
            } => {
                match stance {
                    ScrewStance::Beside { axis: _ } | ScrewStance::Around { axis: _ } => {}
                    ScrewStance::Across { at: [x, y] } => {
                        $out.push((SlotId::AcrossX, x));
                        $out.push((SlotId::AcrossY, y));
                    }
                }
                $out.push((SlotId::Climb, climb));
                $out.push(match extent {
                    ScrewExtent::Turns(turns) => (SlotId::Turns, turns),
                    ScrewExtent::Length(length) => (SlotId::ScrewLength, length),
                });
            }
        }
    }};
}

/// **THE operand of a sweep's motion**, by its seat, for either borrow:
/// the path, or the line a screw turns about.
macro_rules! motion_read {
    ($motion:expr) => {
        match $motion {
            SweepMotion::Path { path, heading: _ } => Some((crate::OperandSlot::Path, path)),
            SweepMotion::Screw {
                stance: ScrewStance::Beside { axis } | ScrewStance::Around { axis },
                ..
            } => Some((crate::OperandSlot::AxisLine, axis)),
            SweepMotion::Screw {
                stance: ScrewStance::Across { at: _ },
                ..
            } => None,
        }
    };
}

impl<R, S> SweepMotion<R, S> {
    row_readers!(pub(crate) motion_rows -> SlotId, S);

    /// The operand the motion reads, shared.
    pub(crate) fn read(&self) -> Option<(crate::OperandSlot, &R)> {
        motion_read!(self)
    }

    /// The operand the motion reads, exclusive.
    pub(crate) fn read_mut(&mut self) -> Option<(crate::OperandSlot, &mut R)> {
        motion_read!(self)
    }

    /// **The seat the section is read at**, which says its kind: an
    /// outline for a screw it stands around, a profile for any other
    /// motion.
    #[must_use]
    pub fn section_seat(&self) -> crate::OperandSlot {
        match self {
            Self::Screw {
                stance: ScrewStance::Around { .. },
                ..
            } => crate::OperandSlot::Outline,
            Self::Path { .. }
            | Self::Screw {
                stance: ScrewStance::Beside { .. } | ScrewStance::Across { .. },
                ..
            } => crate::OperandSlot::Profile,
        }
    }

    /// **This motion in another read and slot form**
    /// ([`Node::try_map_slots`]'s rule).
    ///
    /// # Errors
    ///
    /// The first refusal of `read` or `f`.
    pub fn try_map<R2, S2, E>(
        &self,
        read: &mut impl FnMut(crate::OperandSlot, &R) -> Result<R2, E>,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
    ) -> Result<SweepMotion<R2, S2>, E> {
        use crate::OperandSlot as O;
        Ok(match self {
            Self::Path { path, heading } => SweepMotion::Path {
                path: read(O::Path, path)?,
                heading: f(heading)?,
            },
            Self::Screw {
                stance,
                climb,
                extent,
            } => SweepMotion::Screw {
                stance: match stance {
                    ScrewStance::Beside { axis } => ScrewStance::Beside {
                        axis: read(O::AxisLine, axis)?,
                    },
                    ScrewStance::Around { axis } => ScrewStance::Around {
                        axis: read(O::AxisLine, axis)?,
                    },
                    ScrewStance::Across { at: [x, y] } => {
                        ScrewStance::Across { at: [f(x)?, f(y)?] }
                    }
                },
                climb: f(climb)?,
                extent: match extent {
                    ScrewExtent::Turns(turns) => ScrewExtent::Turns(f(turns)?),
                    ScrewExtent::Length(length) => ScrewExtent::Length(f(length)?),
                },
            },
        })
    }
}

/// **The expression a node carries OUTSIDE its slots** — `None` for a
/// node that carries none, which is every node but a value
/// [`Node::Assertion`].
///
/// The slot vocabulary is the ordinary home for a node's expressions,
/// and it stays so. The one expression outside it is a value claim's
/// value, which says what is claimed about, and may be of any
/// dimension. The bound beside it is a slot ([`SlotId::Bound`]), as a
/// clearance's are ([`SlotId::ClearanceBound`]).
pub fn payload_expr<P, S: Slot>(node: &Node<P, S>) -> Option<&S> {
    expr_table!(node, payload, core::convert::identity, _rows => None)
}

/// **THE expression table of a node, borrow-generic**: the payload
/// carrier's expressions, read by `$exprs` of its claim, passed through
/// `$wrap`, and every other node bound to `$rest` and answered by
/// `$other` (its slot rows, or nothing). One text, so the
/// readers [`payload_expr`], [`Node::own_exprs`] and [`Node::own_exprs_mut`] cannot
/// come to disagree about which node carries an expression outside its
/// slots.
macro_rules! expr_table {
    ($node:expr, $exprs:ident, $wrap:expr, $rest:ident => $other:expr) => {{
        match $node {
            Node::Assertion(claim @ crate::measure::Claim::Value { .. }) => $wrap(claim.$exprs()),
            $rest @ (Node::Profile(_)
            | Node::Path(_)
            | Node::Extrude { .. }
            | Node::Revolve { .. }
            | Node::Tube { .. }
            | Node::HollowTube { .. }
            | Node::Import { .. }
            | Node::Loft { .. }
            | Node::Sweep { .. }
            | Node::Fillet { .. }
            | Node::Chamfer { .. }
            | Node::Shell { .. }
            | Node::Draft { .. }
            | Node::Split { .. }
            | Node::Mirror { .. }
            | Node::Subtract { .. }
            | Node::Union { .. }
            | Node::Intersect { .. }
            | Node::Assemble { .. }
            | Node::Place { .. }
            | Node::Datum { .. }
            | Node::World
            | Node::Space
            | Node::InstantiatePart { .. }
            | Node::Measure { .. }
            | Node::Assertion(
                crate::measure::Claim::Clearance { .. }
                | crate::measure::Claim::Releases { .. }
                | crate::measure::Claim::LeastDraft { .. },
            )) => $other,
        }
    }};
}
use expr_table;

/// **An entity reference: a name, and the node it is read at.**
///
/// Both halves are load-bearing and they are not the same node.
/// `name` says WHICH entity (N1: the name embeds the node that minted
/// it); `at` says which node's geometry that entity is being spoken
/// about. They coincide for a reference to a body's own minting node
/// and diverge the moment anything PLACES that body — a transform is
/// identity-preserving, so it mints no name of its own and a name
/// resolved through it still points at the minting node while the
/// geometry has moved.
///
/// **A measure is authored in it, and stores a read.** A measure's
/// reference is written as a `SitedRef` and lowers
/// (`impl From<SitedRef> for Operand`) to the read the node stores: a
/// whole body's name to a read of `at`'s output, any other name to a
/// one-name selection of that output (`Operand::Select`), which the
/// door mints as a `Face`, `Edge` or `Vertex` variable. The selection's
/// body read is an ordinary DAG edge ([`crate::Doc::upstream`]) and its
/// name resolves against `at`'s own evaluated name table, through the
/// N5 ladder every other authored name takes. `name` is a bare
/// [`StableName`] because a measure reads a LENGTH between entities of
/// any kind: a face, an edge, a vertex, a whole body.
///
/// A mate's side is authored in its own type, [`SitedFace`], which
/// fixes the name's kind to a face and lowers the same way. A
/// reference to one member of a family is written as the read it is,
/// `Operand::select(BodyRead::indexed(xs, [i]), [name])`, by the
/// member's own name (REFERENCES DM3).
///
/// There is no `Option` on `at`: "as authored" is spelled
/// [`SitedRef::at_mint`].
///
/// **`Rebind` never moves a reference's `at`.** `at` is a DAG edge
/// the author chose, and an edit that rewrote it would be re-pointing
/// a dependency behind the author's back; only the NAME is repaired
/// (through its selection, `DocEdit::Rebind` with the selection's
/// body).
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub struct SitedRef<At = RecipeNodeId> {
    /// Where the carrier is read: a measure's node, whose evaluated
    /// value is the PLACED geometry when that node placed it.
    pub at: At,
    /// The entity's stable name, resolved against `at`'s table.
    pub name: StableName,
}

impl<At> SitedRef<At> {
    /// A reference read at `at`.
    pub fn new(at: At, name: StableName) -> Self {
        Self { at, name }
    }
}

impl SitedRef {
    /// A reference read at the node that minted the name — the
    /// degenerate case, and the honest spelling of "as authored".
    pub fn at_mint(name: StableName) -> Self {
        Self {
            at: name.node,
            name,
        }
    }
}

/// **A face as an author writes it for a mate: a FACE name, and the
/// node it is read at.**
///
/// [`SitedRef`]'s shape with the name's kind fixed by the type. It
/// lowers (`impl From<SitedFace> for Operand`) to a one-name selection
/// of `at`'s output — or, for a side on one member of the family `at`
/// defines, of that member, `xs[i]` at the values `member` (REFERENCES
/// DM3), by the member's own name — which the door mints as a `Face`
/// variable, so the selection's body read is an ordinary DAG edge and
/// the name resolves against the body's own evaluated table through
/// the N5 ladder every other authored name takes. A mate reads it
/// inside a pose — the plane of the face
/// ([`crate::pose::PoseDef::Plane`]).
///
/// The mate's member walk reads a side's head off its stored selection
/// ([`crate::mate::head_of`]): for a member read, the family's name for
/// the member's entity, derived and never authored.
///
/// Where a face name comes from is [`FaceName`]'s own doc: the three
/// boundaries that turn DATA into one, and the single in-crate door
/// that re-derives one without re-asking the kind.
///
/// ```
/// use editor_core::pose::PoseDef;
/// use editor_core::{
///     EntityKind, FaceName, Formula, Mate, Operand, RecipeNodeId, MateSense, Sensed, SitedFace,
///     StableName,
/// };
/// let face = FaceName::new(StableName {
///     kind: EntityKind::Face,
///     node: RecipeNodeId::new(0, 0),
///     path: Vec::new(),
/// })
/// .expect("a face name is a face");
/// let plane = |face: FaceName| {
///     Operand::Pose(Box::new(PoseDef::Plane {
///         face: SitedFace::at_mint(face).into(),
///     }))
/// };
/// let _: Mate<Formula> = Mate {
///     on: plane(face.clone()).into(),
///     to: plane(face).into(),
///     sensed: Some(Sensed::new(MateSense::Opposed)),
/// };
/// ```
///
/// The constructor's other answer is a typed refusal, never a face
/// name that is not one:
///
/// ```
/// use editor_core::{EntityKind, FaceName, RecipeNodeId, StableName};
/// let edge = StableName {
///     kind: EntityKind::Edge,
///     node: RecipeNodeId::new(0, 0),
///     path: Vec::new(),
/// };
/// assert_eq!(FaceName::new(edge).unwrap_err().found, EntityKind::Edge);
/// ```
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub struct SitedFace {
    /// The node whose output the face is read in — the PLACED
    /// geometry, when that node placed it.
    pub at: RecipeNodeId,
    /// The member of the family `at` defines the face is read in, by
    /// its index values, outermost first; empty for `at`'s own body.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub member: Vec<u32>,
    /// The face's stable name: the member's own, for a member.
    pub name: FaceName,
}

impl SitedFace {
    /// A side read at the node that minted the name — the degenerate
    /// case, and the honest spelling of "as authored".
    pub fn at_mint(name: FaceName) -> Self {
        Self::new(name.node, name)
    }

    /// A side read at `at`.
    pub fn new(at: RecipeNodeId, name: FaceName) -> Self {
        Self {
            at,
            member: Vec::new(),
            name,
        }
    }

    /// A side read in one member of the family `at` defines, `xs[i]` at
    /// the index values `member`, by the member's own name.
    pub fn in_member(at: RecipeNodeId, member: Vec<u32>, name: FaceName) -> Self {
        Self { at, member, name }
    }
}

/// **What makes a node's structural content invalid**
/// ([`Node::input_fault`]) — one vocabulary for the two edit doors and
/// the load door's re-check, so each rule has one definition and three
/// callers rather than three copies.
///
/// It covers the indexed reads at a node's body seats
/// ([`crate::BodyRead`]): a structural form that only a hand-built
/// variant or a corrupt file can arrive without, refused at every door
/// that ADMITS a node rather than repaired at one. A selection's
/// designation form is the selection's own
/// ([`crate::SelectionFault`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputFault {
    /// A union's or an intersect's family argument, or a subtract's
    /// tools read as a family, carries an index ([`crate::BodyRead`]):
    /// the argument reads the family whole, and one member read by index
    /// is a `Body`, spelled in a list.
    IndexedFamily,
    /// An indexed read carries a number of indices other than its
    /// family's rank: a family is keyed by the indices its definer
    /// reaches (D10 `[repetition]`), and `xs[i, j]` writes one value per
    /// index, outer first. A body that is no family has rank zero.
    IndexRank {
        /// The body seat whose read it is.
        seat: crate::OperandSlot,
        /// How many indices it carries.
        found: usize,
        /// How many indices the family it reads is keyed by.
        rank: usize,
    },
    /// A key a family's splice leaves out carries more indices than the
    /// family's rank ([`Self::IndexRank`], of a left-out key), or none.
    /// Fewer is a row's ([`crate::Spell`]).
    LeftOutRank {
        /// The list seat the family is spliced in at.
        seat: crate::OperandSlot,
        /// Which of its left-out keys, from 0.
        key: usize,
        /// How many indices the key carries.
        found: usize,
        /// How many indices the family is keyed by.
        rank: usize,
    },
    /// A family's splice writes one key among those it leaves out twice
    /// (`…xs less xs[1], xs[1]`), or one in a row it leaves out
    /// (`…g less g[1], g[1, 0]`): the two say one thing, so one of them
    /// is a mistake. It is read off what is written, two reads of one
    /// variable or two equal number literals; two keys whose values only
    /// come to agree refuse at evaluation
    /// ([`crate::NodeErrorKind::MemberLeftOut`]).
    LeftOutTwice {
        /// The list seat the family is spliced in at.
        seat: crate::OperandSlot,
        /// Which of its left-out keys is written again, from 0.
        key: usize,
    },
    /// **A splice whose key names one member** (`…g[1, 0]`): a splice reads
    /// a family or a row of it, and one member is read as itself, `g[1, 0]`.
    /// Refused where an entry is written; a document that holds one opens,
    /// and reads that member.
    SplicedMember {
        /// The list seat it is spliced in at.
        seat: crate::OperandSlot,
    },
    /// **A row read and left out by one entry** (`…g[1] less g[1]`), which
    /// lists nothing at any count. Refused where an entry is written.
    LeftOutRow {
        /// The list seat the row is spliced in at.
        seat: crate::OperandSlot,
        /// Which of its left-out keys covers the row, from 0.
        key: usize,
    },
}

impl InputFault {
    /// What the edit could not do with the member, as a door's sentence
    /// opens, and what to do instead.
    pub(crate) fn refused_and_recourse(&self) -> (&'static str, &'static str) {
        match self {
            Self::IndexedFamily | Self::IndexRank { .. } => (
                "cannot read that member",
                "read the family whole, or spell its members in a list with one index each",
            ),
            Self::LeftOutRank { .. } => (
                "cannot leave that member out",
                "name the member left out by one value per index of its family, outer first, or a \
                 row of them by fewer",
            ),
            Self::LeftOutTwice { .. } => (
                "cannot leave that member out",
                "name each member left out once",
            ),
            Self::SplicedMember { .. } => (
                "cannot splice that member in",
                "write it as one member of the list",
            ),
            Self::LeftOutRow { .. } => (
                "cannot leave that row out",
                "take the entry out of the list, or leave out members of its row",
            ),
        }
    }
}

// The ONE prose vocabulary for this fault, forwarded by every door
// that renders it rather than restated.
impl core::fmt::Display for InputFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::IndexedFamily => f.write_str(
                "the family argument carries an index — a family argument reads every member, \
                 and one member read by index is a body, spelled in a list",
            ),
            Self::IndexRank { seat, found, rank } => write!(
                f,
                "the read at its {seat} carries {found} indices, and the family it reads is \
                 keyed by {rank} — a member is read by one value per index, outer first"
            ),
            Self::LeftOutRank {
                seat,
                key,
                found,
                rank,
            } => write!(
                f,
                "left-out member {} of the family at its {seat} carries {found} indices, and the \
                 family is keyed by {rank}",
                crate::operand::ordinal(*key)
            ),
            Self::LeftOutTwice { seat, key } => write!(
                f,
                "the family at its {seat} leaves one member out twice, the second time as left-out \
                 member {}",
                crate::operand::ordinal(*key)
            ),
            Self::SplicedMember { seat } => write!(
                f,
                "the splice at its {seat} carries an index for every one of its family's, so it \
                 names one member and no row"
            ),
            Self::LeftOutRow { seat, key } => write!(
                f,
                "the entry at its {seat} reads one row and leaves all of it out, by left-out \
                 member {}",
                crate::operand::ordinal(*key)
            ),
        }
    }
}

/// **An [`InputFault`] as the load door holds it**: each arm is
/// [`InputFault`]'s namesake, and so is the sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListFault {
    /// [`InputFault::IndexedFamily`].
    IndexedFamily,
    /// [`InputFault::IndexRank`].
    IndexRank {
        /// The body seat whose read it is.
        seat: crate::OperandSlot,
        /// How many indices it carries.
        found: usize,
        /// How many indices the family it reads is keyed by.
        rank: usize,
    },
    /// [`InputFault::LeftOutRank`].
    LeftOutRank {
        /// The list seat the family is spliced in at.
        seat: crate::OperandSlot,
        /// Which of its left-out keys, from 0.
        key: usize,
        /// How many indices the key carries.
        found: usize,
        /// How many indices the family is keyed by.
        rank: usize,
    },
    /// [`InputFault::LeftOutTwice`].
    LeftOutTwice {
        /// The list seat the family is spliced in at.
        seat: crate::OperandSlot,
        /// Which of its left-out keys is written again, from 0.
        key: usize,
    },
    /// [`InputFault::SplicedMember`].
    SplicedMember {
        /// The list seat it is spliced in at.
        seat: crate::OperandSlot,
    },
    /// [`InputFault::LeftOutRow`].
    LeftOutRow {
        /// The list seat the row is spliced in at.
        seat: crate::OperandSlot,
        /// Which of its left-out keys covers the row, from 0.
        key: usize,
    },
}

impl InputFault {
    /// This fault as a [`ListFault`].
    #[must_use]
    pub fn list_fault(self) -> ListFault {
        match self {
            Self::IndexedFamily => ListFault::IndexedFamily,
            Self::IndexRank { seat, found, rank } => ListFault::IndexRank { seat, found, rank },
            Self::LeftOutRank {
                seat,
                key,
                found,
                rank,
            } => ListFault::LeftOutRank {
                seat,
                key,
                found,
                rank,
            },
            Self::LeftOutTwice { seat, key } => ListFault::LeftOutTwice { seat, key },
            Self::SplicedMember { seat } => ListFault::SplicedMember { seat },
            Self::LeftOutRow { seat, key } => ListFault::LeftOutRow { seat, key },
        }
    }
}

impl From<ListFault> for InputFault {
    fn from(fault: ListFault) -> Self {
        match fault {
            ListFault::IndexedFamily => Self::IndexedFamily,
            ListFault::IndexRank { seat, found, rank } => Self::IndexRank { seat, found, rank },
            ListFault::LeftOutRank {
                seat,
                key,
                found,
                rank,
            } => Self::LeftOutRank {
                seat,
                key,
                found,
                rank,
            },
            ListFault::LeftOutTwice { seat, key } => Self::LeftOutTwice { seat, key },
            ListFault::SplicedMember { seat } => Self::SplicedMember { seat },
            ListFault::LeftOutRow { seat, key } => Self::LeftOutRow { seat, key },
        }
    }
}

// [`InputFault`]'s prose, forwarded rather than restated.
impl core::fmt::Display for ListFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", InputFault::from(*self))
    }
}

/// **What makes a formula unusable at a slot**
/// ([`Node::formula_dimension_fault`]; spec D6) — the rule "a slot's
/// formula carries the dimension the slot address fixes", asked by the
/// edit doors before they lower. A stored slot holds a variable, and a
/// variable of another kind is the read walks' fault (VR4).
///
/// The domain is [`Node::own_slots`], which is EVERY node kind: a profile
/// program's step arguments, an extrude's distance, a value's number
/// and a pattern's count are the same question asked of
/// different addresses.
/// ONE fact, so a struct: the dimensions disagree. A slot
/// [`Node::own_slots`] names and [`Node::expr`] cannot answer for is not a
/// property of the document at all — it is a disagreement between two
/// matches in this module, which [`Node::formula_dimension_fault`]
/// asserts against at the site rather than routing to a door as a
/// refusal.
///
/// Its [`Display`](core::fmt::Display) is the refusal's one CLAUSE,
/// which each door forwards into its own subject. The sentence is
/// written here and reaches a reader as
/// "slot radius needs …" from the edit door.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SlotDimensionFault {
    /// The offending slot.
    pub slot: SlotId,
    /// What the node's steps are read as, which the slot is said by.
    pub read: profile::ReadAs,
    /// The kind the address fixes: a scalar slot's dimension, or an
    /// operand's kind, which no expression has.
    pub expected: crate::SlotKind,
    /// The expression's dimension.
    pub found: Dimension,
}

impl core::fmt::Display for SlotDimensionFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            slot,
            read,
            expected,
            found,
        } = self;
        match expected {
            crate::SlotKind::Is(kind) if let Some(dim) = kind.dimension() => write!(
                f,
                "slot {} needs {} {dim} expression, got {} {found}",
                slot.label(*read),
                dim.article(),
                found.article()
            ),
            _ => write!(
                f,
                "slot {} reads {expected}, not {} {found} expression",
                slot.label(*read),
                found.article()
            ),
        }
    }
}

/// What makes a [`Node::Assertion`]'s bound unusable
/// ([`Node::assertion_bound_fault`]) — one vocabulary for the edit
/// door, the load door's re-check and evaluation's backstop: an
/// assertion compares one quantity, so the bound's dimension is the
/// value's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct AssertionBoundFault {
    /// The value's dimension.
    pub measured: Dimension,
    /// The bound's dimension.
    pub bound: Dimension,
}

impl AssertionBoundFault {
    /// **E10's agreement itself, stated once.**
    pub(crate) fn against(measured: Dimension, bound: Dimension) -> Option<Self> {
        (measured != bound).then_some(Self { measured, bound })
    }
}

/// The v1 feature-node payload (ratified F4; spec D3) — pure data.
///
/// `P` is the OPAQUE profile description: the existing profile crate's
/// type is carried as a value without this crate depending on it
/// (spec D1's geom-core-only boundary + D3's "wrap, don't re-model",
/// reconciled by genericity; PR 2 instantiates `P`).
///
/// `F` is how an import's file stands in it: the file, in every node that a
/// document or an edit holds. A saved document spells it by its hash and an
/// edit by its bytes, and those are this enum at another `F`, so the two
/// wires have every arm that a node has ([`Self::try_map_parts`]).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(bound(
    serialize = "P: serde::Serialize, F: serde::Serialize",
    deserialize = "P: serde::Deserialize<'de>, F: serde::Deserialize<'de>"
))]
pub enum Node<P, S: Slot = crate::VarId, F = crate::File> {
    /// A programmatic sketch, carried opaquely (F4; never re-modeled).
    Profile(P),
    /// **A path** (D10 `[variables.kinds]`, `Path`): a planar open
    /// chain of line, arc and ellipse arc legs, written in the PATHS
    /// steps with no closing step, its numbers read only against each other. It
    /// holds the profile's payload, held to one chain drawn on no frame
    /// ([`crate::program::ProfilePayload::path_fault`]), and replays it as a
    /// path (`profile::replay_open`).
    Path(P),
    /// Extrude an upstream profile by a signed Length depth `d` along
    /// its own `z`, in the profile's coordinates: its material lies
    /// between the profile's plane and `d` along `z`. A `+` depth is a
    /// boss, its start cap the profile's plane and its end cap `d` up
    /// `z`; a `−` depth is a pocket's tool, the sweep of `|d|` whose
    /// start cap sits `d` along `z` and whose end cap is the profile's
    /// plane. The end off the profile's plane stands `slide` sideways of
    /// the profile, on either side of it, so the extrude leans; the
    /// slide moves neither end plane.
    ///
    /// The depth and the slide are the form its author wrote, and every
    /// reader takes the translation they come to
    /// ([`crate::extrude_translation`]), never the two slots.
    Extrude {
        /// The profile node extruded.
        profile: S::Read,
        /// Extrusion depth ([`SlotId::Distance`]), signed: a depth
        /// that is zero, or that the band cannot sign, refuses
        /// (`sweep::Extrusion::Distance`).
        distance: S,
        /// How far the far end stands sideways of the profile along the
        /// profile's x and its y — Length, [`SlotId::Slide`]`(X | Y)`:
        /// [`straight`] for an extrude along the profile's normal.
        slide: [S; 2],
    },
    /// Revolve an upstream profile about an axis in its own plane.
    ///
    /// # The axis is a line of the profile
    ///
    /// The revolve turns its profile about one line of it, an `Axis2`
    /// read: the line along one of its straight pieces, which follows
    /// the piece, or its x or y axis moved ([`crate::Pose2Def`]). Its
    /// lift to 3-D is the node's `axis` output. A revolve's axis has to
    /// lie in the profile's plane, and a 3-D axis would make that a
    /// coincidence the evaluator checks, a tolerance decision on a
    /// direction residual that classifies a tilt in-plane at one model
    /// scale and not another (the audit's F15 row). A line of the
    /// profile cannot leave the plane and has no zero direction: both
    /// errors are unrepresentable rather than checked.
    ///
    /// The revolve holds no number for its axis. The angle is signed, so
    /// the way it turns is stored once: a negative angle turns the other
    /// way.
    Revolve {
        /// The profile node revolved.
        profile: S::Read,
        /// The line it turns about, a line of `profile`
        /// ([`crate::OperandSlot::AxisLine`]).
        axis: S::Read,
        /// Sweep angle ([`SlotId::RevolveAngle`]).
        angle: S,
    },
    /// **A solid tube** — a ring torus, or an elbow of it, from its
    /// INTENT parameters (RECIPE-DOORS D4 as revised): the op is
    /// [`sweep::tube_along_arc`], whose whole reason to exist is that
    /// the numbers the caller gives are the numbers the body stores.
    ///
    /// # Why this is not a revolve of a circle
    ///
    /// It could be authored that way, and the result would be a
    /// different body: a revolve reconstructs its minor radius through
    /// profile→bulge→radius arithmetic, which is where the review
    /// donut's 56 ulps came from. This node reaches the door that
    /// stores the intent verbatim, so a caller recovers
    /// `minor_radius` bit for bit from the body it authored.
    ///
    /// # Its own coordinates
    ///
    /// A tube is built about its own `z` axis, its spine centred on its
    /// own origin and its window's angles measured from its own `x`; it
    /// reads no frame, and a placement says where it stands.
    Tube {
        /// The spine circle's radius ([`SlotId::TubeMajorRadius`]).
        major_radius: S,
        /// The traversed window — a full ring or an arc.
        window: TubeWindow<S>,
        /// The tube's cross-sectional radius
        /// ([`SlotId::TubeMinorRadius`]).
        minor_radius: S,
    },
    /// **A hollow tube** — [`Node::Tube`]'s sibling with a WALL: the op
    /// is [`sweep::tube_along_arc_hollow`], and `minor_radius` is the
    /// OUTER minor radius.
    ///
    /// # Why a second kind rather than an optional wall
    ///
    /// A solid tube and a hollow one are different artifacts — a
    /// full-disc cross-section against an annular one — and the
    /// vocabulary says so where callers read (RECIPE-DOORS D4 as
    /// revised by the #1205 ruling). `Option` never appears in the
    /// recipe vocabulary: hollowness is spelled by node kind, which is
    /// the distinction the artifacts already have. The kernel's PUBLIC
    /// DOORS split the same way; that the two share a private
    /// implementation is implementation.
    ///
    /// # The wall is validated KERNEL-SIDE, entirely
    ///
    /// Three separate verdicts stand between a wall and a body — the
    /// thickness is positive, `minor_radius − wall` is a bore, and the
    /// REALIZED gap between the two stored radii is positive — and
    /// none of them is re-derived here. They are decided before
    /// anything is minted and they are what the full ring's cavity
    /// insertion carries as its containment evidence, so a recipe-side
    /// pre-check could only be a second, weaker opinion. Every one of
    /// them crosses as [`crate::eval::NodeErrorKind::Tube`].
    HollowTube {
        /// The spine circle's radius ([`SlotId::TubeMajorRadius`]).
        major_radius: S,
        /// The traversed window — a full ring (a torus shell, whose
        /// cavity is a void) or an arc (an open elbow of annular
        /// section).
        window: TubeWindow<S>,
        /// The OUTER cross-sectional radius
        /// ([`SlotId::TubeMinorRadius`]).
        minor_radius: S,
        /// The wall thickness ([`SlotId::TubeWall`]). REQUIRED: the
        /// inner wall stores `minor_radius − wall`, one IEEE
        /// subtraction of the caller's own two numbers.
        wall: S,
    },
    /// **The body of a file** (DESIGN `[import.document]`): the one solid
    /// that a STEP file states, read by [`step_import::import_step`], in a
    /// space of its own whose coordinates are the file's.
    ///
    /// The node states the file's content and how to read it, and the body
    /// is built from them at every evaluation, as a profile is from its
    /// program: nothing looks for a file outside the document. What the
    /// import refuses, the node refuses
    /// ([`crate::eval::NodeErrorKind::Import`]).
    ///
    /// Its cells are named by the entities that state them, under `id`
    /// ([`crate::RoleSeg::Imported`]).
    Import {
        /// The file, byte for byte.
        file: F,
        /// The coincidence distance the file is read at.
        uncertainty: crate::ImportUncertainty<S>,
        /// Which file it is: `None` on an authored node, and minted by the
        /// edit that puts the file in the document.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        id: Option<crate::FileId>,
    },
    /// **Loft** — a skinned solid through two or more section
    /// profiles (The NURBS Book §10.3; C11, M5 PR 10). An ORDINARY op
    /// in this vocabulary: named slots per D5, the
    /// structural/continuous divide preserved, input refs resolving to
    /// existing nodes only.
    ///
    /// # Q8: the produced NURBS **is** the definition
    ///
    /// The walls this node evaluates to are not approximations of some
    /// truer surface implied by the sections — the skin the recipe
    /// selects IS the shape. The recipe (these profiles, this degree)
    /// is PROVENANCE: it records how the surface was chosen and lets an
    /// edit re-choose it. There is NO residual obligation to a
    /// reference locus and NO approximating-surface machinery anywhere
    /// downstream. Only DERIVED items — intersections with these walls,
    /// pcurves of non-iso edges — carry certificates, because only they
    /// claim something about a locus other than themselves.
    ///
    /// Every section is a 2-D profile. The first is the loft's own
    /// plane; each after it stands at its station, slides and spins in
    /// the first section's own axes (D10 `[variables.kinds]`), so the
    /// loft computes in the first section's coordinates and reads no
    /// frame.
    Loft {
        /// The first section's profile node.
        first: S::Read,
        /// The first section's minted id, as [`LoftSection::id`] is
        /// each later section's.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        first_id: Option<SectionId>,
        /// The sections after the first, in skin order (≥ 1). Order is
        /// data: reversing it reverses the produced surface's
        /// v-direction.
        then: Vec<LoftSection<S::Read, S>>,
        /// Which points of the sections join.
        matching: LoftMatch<S>,
        /// The v-direction interpolation degree ([`SlotId::VDegree`]);
        /// must satisfy `1 ≤ degree ≤ sections − 1`, checked at
        /// evaluation against the resolved value.
        v_degree: S,
    },
    /// **A sweep** (D10 `[variables.kinds]`, `crates/sweep/README.md`
    /// `[sweep.screw]`): the solid a section covers as a motion carries
    /// it. The body lies in the section's coordinates. A screw's axis,
    /// lifted out of the section's plane, is the node's `axis` output; a
    /// path has none.
    Sweep {
        /// The section swept, of the kind the motion reads
        /// ([`SweepMotion::section_seat`]).
        section: S::Read,
        /// How it moves.
        motion: SweepMotion<S::Read, S>,
    },
    /// Constant-radius rolling-ball fillets on a selection of one body's
    /// edges.
    ///
    /// The op is [`sweep::blend::build::fillet_edges`] over the
    /// resolved selection; anything outside its two assembly front
    /// doors is a typed refusal
    /// ([`crate::eval::NodeErrorKind::Blend`]), never a silent
    /// pass-through of the input body.
    ///
    /// # The selection freezes (ruled, #217)
    ///
    /// `selection` reads one `Edges` variable ([`crate::VarDef::Select`]),
    /// which states the body once and names its edges by stable name and
    /// nothing else — there is no "every edge" variant. A click-selection
    /// is a commitment: an upstream edit that adds edges does not extend
    /// it, and an upstream edit that removes a selected edge is a typed
    /// refusal at the selection, not a silent shrink. To select
    /// everything as of now, call [`all_edges`](crate::all_edges) and
    /// store what it returns.
    ///
    /// [`crate::DocEdit::Rebind`] is the repair: a 1:1 `from → to`
    /// rewrite of the selections of one body, which can swap a name or,
    /// when `to` is already selected, shrink the set by one, and cannot
    /// grow it. Adding an edge means authoring a new selection.
    Fillet {
        /// The constant blend radius ([`SlotId::Radius`]).
        radius: S,
        /// The edges blended: one `Edges` read
        /// ([`crate::OperandSlot::Selection`]).
        selection: S::Read,
    },
    /// Equal-setback flat chamfers on a selection of one body's edges —
    /// [`Node::Fillet`]'s twin.
    ///
    /// The op is [`sweep::blend::build::chamfer_edges`], which is
    /// `fillet_edges` modulo the size's meaning: `distance` is the
    /// setback measured along each support from the source edge, not a
    /// rolling ball's radius. Everything else is the fillet's: the same
    /// two assembly front doors, the same typed refusal on anything
    /// outside them ([`crate::eval::NodeErrorKind::Blend`] carrying
    /// [`sweep::blend::BlendKind::Chamfer`]), and the same frozen
    /// selection.
    ///
    /// # Why this is a separate variant and not a flag on `Fillet`
    ///
    /// The two carry different quantities in their size slot
    /// ([`SlotId::Radius`] vs [`SlotId::ChamferDistance`]); separate
    /// variants make the size's meaning readable off the node kind, and
    /// make the naming discrimination structural: the minting node is
    /// what tells a chamfer's blend from a fillet's at every selector
    /// (RECIPE-DOORS D3).
    Chamfer {
        /// The setback along both supports
        /// ([`SlotId::ChamferDistance`]).
        distance: S,
        /// The edges chamfered: one `Edges` read
        /// ([`crate::OperandSlot::Selection`]).
        selection: S::Read,
    },
    /// **Hollow a body into a thin solid** of wall `thickness`, with the
    /// faces `open` holds, if any, re-authored as annular rims.
    ///
    /// The op is the verb seat's `verbs::Shell` over `topo::shell` and
    /// `topo::shell_open`:
    /// every boundary face is replaced by its inward offset and the
    /// offset boundary inserted as a cavity, then each designated chart
    /// is lifted into a rim. Every check is the kernel's, carried
    /// unaltered as [`crate::eval::NodeErrorKind::Shell`]; the node
    /// never passes its input body through.
    ///
    /// An opened shell reads one `Faces` variable
    /// ([`crate::VarDef::Select`]), whose body is the one hollowed. Its
    /// faces are in designation order, because the kernel's
    /// `RimNaming::sources` preserves it and a chart's rim is its first
    /// designated face. It holds its mode beside them, and a closed one
    /// reads its body and has none ([`crate::ShellOpen`]).
    /// [`crate::DocEdit::SetShellOpen`] writes either whole.
    Shell {
        /// The wall thickness — a magnitude
        /// ([`SlotId::ShellThickness`], Length).
        thickness: S,
        /// The faces opened into rims and how the walls end beside them,
        /// or the body of a closed shell.
        open: crate::ShellOpen<S>,
    },
    /// **Tilt plane walls of a body away from a pull direction**
    /// (`docs/DRAFT-DESIGN.md`): each wall turns about the line it meets
    /// the neutral plane in, to `angle` with the pull.
    ///
    /// The op is the verb seat's `verbs::Draft` over
    /// `topo::draft_faces`. The angle is the wall's own with the pull
    /// afterwards, whatever lean it had. Every check is the kernel's,
    /// carried unaltered as [`crate::eval::NodeErrorKind::Draft`], but for
    /// an empty selection, which the insert refuses; the node never passes
    /// its input body through.
    ///
    /// `walls` reads one `Faces` variable, whose body is the one
    /// drafted. The neutral plane and the pull are read in that body's
    /// space, as a split's tool is. Every face, edge and vertex keeps its
    /// name (DR5): the draft moves cells and makes none.
    Draft {
        /// The walls turned: one `Faces` read
        /// ([`crate::OperandSlot::Walls`]).
        walls: S::Read,
        /// The plane whose section of the part stays fixed: a `Plane`
        /// read, or a frame's coordinate plane read through its role.
        /// Its normal may point either way.
        neutral: crate::pose::RoleRead<S::Read>,
        /// The direction the part is pulled out of its mould in: a
        /// `Direction` or an `Axis` read, or a plane's normal or a
        /// frame's axis read through its role.
        pull: crate::pose::RoleRead<S::Read>,
        /// The angle each wall makes with the pull
        /// ([`SlotId::DraftAngle`], Angle).
        angle: S,
    },
    /// Split a target body by a tool.
    Split {
        /// The body split.
        target: crate::BodyRead<S>,
        /// The splitting tool: a `Plane` read, or a frame's coordinate
        /// plane read through its role.
        tool: crate::pose::RoleRead<S::Read>,
    },
    /// **The mirror image of a body** (D10 `[repetition]`,
    /// `docs/MIRROR-DESIGN.md` P4): a construction defining a new `Body`
    /// in its source's space, the source reflected across `plane`
    /// (`topo::mirror_body`). A reflection is not a pose, so no
    /// placement mirrors and every pose is proper. Its plane reads only
    /// geometry of that space, as a split's tool does. Its cells keep
    /// their names in the source, as a copy's do.
    Mirror {
        /// The body reflected.
        body: crate::BodyRead<S>,
        /// The mirror plane: a `Plane` read, or a frame's coordinate
        /// plane read through its role.
        plane: crate::pose::RoleRead<S::Read>,
    },
    /// **The union** (`crates/editor-core/REFERENCES.md` DM4): one
    /// argument of kind `Bodies` ([`Bodies`]), ONE body out, the fold of
    /// the kernel's pair verb in member order.
    ///
    /// A member's entities are named by the read they came through
    /// ([`crate::RoleSeg::From`]), one wrapper whatever the fold's
    /// depth, so a member's names depend on neither its position in the
    /// list nor how many members precede it, and
    /// [`crate::DocEdit::SetMembers`] can drop one without disturbing
    /// the rest. A union of one body builds that body with no boolean
    /// run, and of none the typed empty body.
    ///
    /// # Contact
    ///
    /// Contact is judged pairwise, before the fold: every two members
    /// whose boxes meet are evaluated as the two-member union of just
    /// those two, so two members that touch glue or refuse exactly as a
    /// pair boolean's operands do, in every member order, and for a
    /// contact a third member covers too. The fold reads each carrier
    /// pair's verdict from that judgement, through its faces' member
    /// lineage, and decides none of its own.
    Union {
        /// The members, in fold order (D9: the order is the list's, and
        /// the list is data).
        members: Bodies<S>,
    },
    /// **The intersect** (DM4): the material in every member, over the
    /// kernel's intersection verb, judged and folded as [`Node::Union`]
    /// is. An empty fold step is the typed empty result. A member that
    /// holds pieces (a [`Node::Assemble`], or a copy of one) is met
    /// piece by piece, and the result holds each piece's meet as a
    /// piece.
    Intersect {
        /// The members, in fold order.
        members: Bodies<S>,
    },
    /// **The subtract** (DM4): `from` cut by every tool, its two seats
    /// named, since difference neither commutes nor associates. The cut
    /// is the fold `from − t₁ − … − tₙ`, which fuses no tool with
    /// another; two or more tools are judged and folded as a union's
    /// members are, so the result and its names are the same in every
    /// order of the tools. A tool list of none is `from`.
    /// A tool that is a family read whole is its every member (D10
    /// `[repetition]`), as a union's member is. A `from` that
    /// holds pieces (a [`Node::Assemble`], or a copy of one) is cut
    /// piece by piece, and the result holds each piece's cut as a
    /// piece; a piece the cut empties drops out.
    Subtract {
        /// The body cut.
        from: crate::BodyRead<S>,
        /// The bodies cut away, read as a union's members are, each at
        /// a [`crate::OperandSlot::Cut`] seat, or a family read whole at
        /// [`crate::OperandSlot::Cuts`].
        tool: crate::Bodies<S>,
    },
    /// **The assemble** (`⊔`, D10 `[operations.operators]`): its
    /// members side by side as the pieces of one body, each a separate
    /// solid set, none re-decided against another. Its door runs the
    /// at-rest census over the pieces, one arrival per member, carrying
    /// every member's own records, so a meeting inside a member is that
    /// member's; the verdict is kept on its value
    /// ([`crate::product::Census`]), which a copy or a pick of it
    /// carries, and every reader reads that one verdict. Its result is
    /// an ordinary operand: a subtract or an intersect reading it acts
    /// on each piece and keeps what it made as pieces
    /// (`(p ⊔ q) − t = (p − t) ⊔ (q − t)`), and a union fuses its other
    /// members with the pieces they meet, carrying the `⊔`'s records.
    Assemble {
        /// The members, in graft order.
        members: Bodies<S>,
    },
    /// **A placement** (D10 `[placement.placement]`): one copy of its
    /// `source` under the one rigid motion its constraints pin, defining
    /// one output, the copy, whose names are the source's. Two
    /// placements of one body are two copies.
    ///
    /// Its copy is in its `target`, the space it places into, and its
    /// bundle pins it there: its constraints set every freedom. They
    /// are addressed by their minted ids, never by position. Which copy
    /// a constraint pins is which placement holds it, so a constraint
    /// has no role.
    Place {
        /// The body copied.
        source: crate::BodyRead<S>,
        /// The space the copy is placed into: a `Space` read.
        target: S::Read,
        /// The bundle, in the order written.
        constraints: Vec<crate::mate::Constraint<S>>,
    },
    /// **A datum** (D10 `[placement.datums]`): a placement whose source
    /// is nothing. What it places is a bare frame, its one output, in
    /// its `target`, where its bundle pins it as a [`Node::Place`]'s
    /// pins its copy. Each mate's `on` is that frame's own, read plainly
    /// or through its xy plane, its z axis or its origin; its values
    /// chart the rest on the target space's axes. Readers take a plane
    /// or an axis off it through a role.
    Datum {
        /// The space the frame is placed into: a `Space` read.
        target: S::Read,
        /// The bundle, in the order written.
        constraints: Vec<crate::mate::Constraint<S>>,
    },
    /// **The world** (D10 `[placement.world]`): one undeletable node
    /// every document holds from its creation, at
    /// [`RecipeNodeId::WORLD`], defining the world's space
    /// ([`VarId::WORLD`]). It is not on the wire: every document has it.
    World,
    /// **A new space** (D10 `[variables.kinds]`, `new_space()`): reads
    /// nothing and defines one `Space`, a coordinate system no
    /// construction is written in, which placements place into.
    Space,
    /// An instance of another document's product (ASSEMBLY-DESIGN
    /// A2/A3, ASM-2A D-1): a LEAF — its material crosses the document
    /// seam rather than arriving from an upstream node, so it reads
    /// no operand and the DAG has nothing to schedule ahead of it.
    ///
    /// **An instance is a placement** (D10): its copy is in its
    /// `target`, where its constraints pin it.
    InstantiatePart {
        /// Which document, at which version (A4: the id answers "which
        /// part", the pin "which version of it"). Cargo.lock semantics
        /// — an edit to the referenced document never retargets this
        /// reference; moving the pin is its own recorded edit.
        doc_ref: crate::ident::DocRef,
        /// The split seam's interface record (ASM-4 D-2; inhabited by
        /// ASM-R2b D-4): the declarations that crossed the cut this
        /// instance was minted by. Empty for directly-authored
        /// instances, and absent from the wire while empty — so an
        /// instance that no mate crosses still costs no bytes and
        /// moves no pin. A NON-empty record is on-wire data and feeds
        /// the node's content key.
        #[serde(default, skip_serializing_if = "InterfaceRecord::is_empty")]
        interface: InterfaceRecord,
        /// The space the copy is placed into: a `Space` read.
        target: S::Read,
        /// The bundle that pins the instance's copy (D10: an
        /// instance of a part is a placement), addressed by minted id,
        /// as a [`Node::Place`]'s is. Its copy side reads a face of the
        /// instance's own output: the copied shape in the part's own
        /// coordinates, which the solve reads off the part, never off
        /// the copy (`mate::solve`'s `copy_side`).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        constraints: Vec<crate::mate::Constraint<S>>,
    },
    /// **A measurement** (ERROR-DESIGN E3): an operation holding one
    /// [`crate::MeasurePrimitive`], a closed form over two sited
    /// references or the count of one body's solids, defining one
    /// scalar output of the primitive's
    /// dimension. That output is **observed** (D10): a function of the
    /// built geometry, read only by an [`Node::Assertion`], directly or
    /// through a definition. Arithmetic over measured values is a
    /// defined variable over the measures' outputs.
    ///
    /// # What a reference denotes: the carrier in the body it reads
    ///
    /// Each reference reads a variable: a `Body` (a whole body), or a
    /// `Face` or `Edge` selection, whose body
    /// read is what makes a measure report placed geometry: a selection
    /// of a transform's output names the moved carrier, since a rigid
    /// transform hands its input's names through unchanged. Deleting the
    /// body leaves the reference unresolved, reported at the delete
    /// (`Maintenance::Strand`); a name that stops resolving is the
    /// selection's typed refusal, repaired by `Rebind`.
    Measure {
        /// The measurement, over its references in argument order:
        /// each a `Body`, `Face` or `Edge` read
        /// ([`crate::OperandSlot::Measured`]).
        primitive: crate::measure::MeasurePrimitive<S::Read>,
    },
    /// **A recorded tolerance requirement** (ERROR-DESIGN E10): design
    /// intent as document data — "this web is at least 0.5 mm" lives
    /// in the versioned, diffable recipe, not in a script beside it.
    ///
    /// **Report-only, structurally.** The node's value is a verdict
    /// ([`crate::AssertionVerdict`]) and no op in the vocabulary
    /// accepts a verdict as an operand, so a `Violated` assertion
    /// cannot reach any downstream outcome even by mistake: it denotes
    /// no body, the product gather skips it as it skips a
    /// declaration, and `build()` never consults it: an assertion
    /// checks and never places (D10).
    ///
    /// What it claims is its [`Claim`](crate::measure::Claim), whose own
    /// fields are the node's on the wire, read in one pass by which keys
    /// are present (`ClaimWire`).
    Assertion(crate::measure::Claim<S>),
}

impl Axis3 {
    /// All three axes, component order (x, y, z).
    pub const ALL: [Axis3; 3] = [Axis3::X, Axis3::Y, Axis3::Z];

    /// The axis as a one-letter label — the one spelling a user-facing
    /// rendering uses, so a component never reaches a reader as
    /// `Debug`.
    pub fn label(self) -> &'static str {
        match self {
            Axis3::X => "x",
            Axis3::Y => "y",
            Axis3::Z => "z",
        }
    }

    /// This axis's position in [`Axis3::ALL`] — the component order
    /// every 3-vector in the recipe is stored and shown in.
    ///
    /// Public because a consumer laying three components out (the
    /// property panel's vector row) needs the same order the recipe
    /// uses, and deriving it by searching `ALL` is both slower and a
    /// second definition of the same fact.
    pub const fn index(self) -> usize {
        match self {
            Axis3::X => 0,
            Axis3::Y => 1,
            Axis3::Z => 2,
        }
    }
}

/// The rows both tube kinds share: the reference direction, the two
/// radii, then whatever the window carries ([`window_rows`]). The
/// hollow kind appends its wall after them.
macro_rules! tube_rows {
    ($major:expr, $minor:expr, $window:expr, $out:expr) => {{
        $out.push((SlotId::TubeMajorRadius, $major));
        $out.push((SlotId::TubeMinorRadius, $minor));
        window_rows!($window, $out);
    }};
}

/// A station's move by its address alone ([`SlotId::label`]): the first
/// move of a station unnumbered, as a read's first index is.
fn station_move(kind: &str, section: usize, step: usize) -> String {
    let section = crate::operand::ordinal(section);
    match step {
        0 => format!("section {section} {kind}"),
        step => format!("section {section} {kind} {}", crate::operand::ordinal(step)),
    }
}

/// **What a person calls one move of a loft's station**
/// ([`Node::slot_label`]), `None` where `then` holds no such move: the
/// slide along the first section's `z` is the `height` the section
/// stands at, where no spin of the station tips it off that axis, and
/// any other move is said by its axis. The section is named where the
/// loft has more than one after the first, and the move's place where
/// its station holds another of the same name.
fn station_label<R, S>(then: &[LoftSection<R, S>], section: usize, step: usize) -> Option<String> {
    let station = &then.get(section.checked_sub(1)?)?.station;
    let tips = station.iter().any(|m| {
        matches!(
            m,
            StationMove::Spin {
                about: Axis3::X | Axis3::Y,
                ..
            }
        )
    });
    let name = |m: &StationMove<S>| match m {
        StationMove::Slide {
            along: Axis3::Z, ..
        } if !tips => "height".to_owned(),
        StationMove::Slide { along, .. } => format!("slide along {}", along.label()),
        StationMove::Spin { about, .. } => format!("spin about {}", about.label()),
    };
    let mut label = name(station.get(step)?);
    if station.iter().filter(|m| name(m) == label).count() > 1 {
        label = format!("{label}, move {}", crate::operand::ordinal(step));
    }
    Some(match then.len() {
        1 => label,
        _ => format!("section {} {label}", crate::operand::ordinal(section)),
    })
}

/// **THE slot table of a node: which [`SlotId`] each of its
/// expressions carries, in enumeration order** — the node's own field
/// order, deterministic.
///
/// The one declaration [`Node::own_slots`], [`Node::expr`] and
/// [`Node::expr_mut`] read, through [`row_readers`], so a slot the
/// enumeration lists is a slot the addressing answers for, and the
/// shared and exclusive borrows reach the same field. `$rows` names the
/// reader of the borrow in hand, which the profile arm asks of its
/// payload.
///
/// Exhaustive on the node vocabulary, so a new node kind is classified
/// here or the compile breaks — and on FIELDS: every arm names its
/// variant's fields, with `_` for the ones that are not slots (input
/// edges, recipe payload the content key feeds by hand), so a field
/// added to a node does not compile until it is stated a slot or not.
/// **The index slots of one body seat's read** ([`SlotId::Index`]),
/// in index order: none for a plain read.
macro_rules! index_rows {
    ($seat:expr, $read:expr, $rows:ident, $out:expr) => {{
        let seat = $seat;
        for (k, e) in $read.$rows() {
            $out.push((SlotId::Index { seat, k }, e));
        }
    }};
}

macro_rules! node_rows {
    ($node:expr, $rows:ident, $out:expr) => {{
        use crate::OperandSlot as O;
        use SlotId as S;
        match $node {
            // A profile's slots are its program's. The payload keys its
            // rows by program address, so it answers `S::Profile` and
            // no other slot.
            Node::Profile(p) | Node::Path(p) => {
                for ((loop_, step, arg), e) in p.$rows() {
                    $out.push((S::Profile { loop_, step, arg }, e));
                }
            }
            Node::Extrude {
                profile: _,
                distance,
                slide,
            } => {
                $out.push((S::Distance, distance));
                let axes = [crate::SketchAxis::X, crate::SketchAxis::Y];
                $out.extend(axes.map(S::Slide).into_iter().zip(slide));
            }
            Node::Fillet {
                radius,
                selection: _,
            } => $out.push((S::Radius, radius)),
            Node::Chamfer {
                distance,
                selection: _,
            } => $out.push((S::ChamferDistance, distance)),
            Node::Shell { thickness, open } => {
                $out.push((S::ShellThickness, thickness));
                if let crate::ShellOpen::Closed { target } = open {
                    index_rows!(O::Target, target, $rows, $out);
                }
            }
            Node::Draft {
                walls: _,
                neutral: _,
                pull: _,
                angle,
            } => $out.push((S::DraftAngle, angle)),
            // A moved axis's numbers are the line's, not the node's
            // (`Doc::slots`).
            Node::Revolve {
                profile: _,
                axis: _,
                angle,
            } => $out.push((S::RevolveAngle, angle)),
            Node::Tube {
                major_radius,
                minor_radius,
                window,
            } => tube_rows!(major_radius, minor_radius, window, $out),
            Node::HollowTube {
                major_radius,
                minor_radius,
                window,
                wall,
            } => {
                tube_rows!(major_radius, minor_radius, window, $out);
                $out.push((S::TubeWall, wall));
            }
            Node::Import {
                file: _,
                uncertainty,
                id: _,
            } => match uncertainty {
                crate::ImportUncertainty::Declared => {}
                crate::ImportUncertainty::Written(length) => {
                    $out.push((S::ImportUncertainty, length));
                }
            },
            Node::Loft {
                first: _,
                first_id: _,
                then,
                matching,
                v_degree,
            } => {
                for (k, section) in then.into_iter().enumerate() {
                    $out.extend(section.$rows(k + 1));
                }
                $out.extend(matching.$rows());
                $out.push((S::VDegree, v_degree));
            }
            Node::Sweep { section: _, motion } => $out.extend(motion.$rows()),
            // A placement's slots are its shapes' indices, then each
            // constraint's: a world read's scalars and a value's number,
            // addressed by the constraint.
            Node::Place {
                source,
                target: _,
                constraints,
            } => {
                index_rows!(O::Source, source, $rows, $out);
                $out.extend(constraints.$rows());
            }
            // The reference itself takes no arguments (AQ4 — the
            // referenced document evaluates at its OWN parameters).
            Node::InstantiatePart {
                doc_ref: _,
                interface: _,
                target: _,
                constraints,
            } => $out.extend(constraints.$rows()),
            Node::Datum {
                target: _,
                constraints,
            } => $out.extend(constraints.$rows()),
            Node::World | Node::Space => {}
            Node::Split { target, tool: _ } => index_rows!(O::Target, target, $rows, $out),
            Node::Mirror { body, plane: _ } => index_rows!(O::Body, body, $rows, $out),
            Node::Subtract { from, tool } => {
                index_rows!(O::From, from, $rows, $out);
                $out.extend(tool.$rows(crate::operand::Seats::CUTS));
            }
            Node::Union { members } | Node::Intersect { members } | Node::Assemble { members } => {
                $out.extend(members.$rows(crate::operand::Seats::MEMBERS));
            }
            // A clearance's bounds are lengths, one slot per end of its
            // band.
            Node::Assertion(crate::measure::Claim::Clearance { a: _, b: _, bounds }) => {
                $out.extend(bounds.$rows())
            }
            Node::Assertion(crate::measure::Claim::Releases { body: _, pull: _ }) => {}
            Node::Assertion(crate::measure::Claim::LeastDraft {
                faces: _,
                pull: _,
                angle,
            }) => $out.push((S::LeastDraft, angle)),
            // The value is payload ([`payload_expr`]).
            Node::Assertion(crate::measure::Claim::Value {
                value: _,
                bound,
                relation: _,
            }) => $out.push((S::Bound, bound)),
            // A measure reads names.
            Node::Measure { primitive: _ } => {}
        }
    }};
}

/// **A node with the bytes of its file**, as an edit spells it: the
/// document that the edit is applied to may not hold the file.
pub(crate) mod whole {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use super::{Node, Slot};
    use crate::file::Whole;

    pub(crate) fn serialize<P, S, W>(node: &Node<P, S>, ser: W) -> Result<W::Ok, W::Error>
    where
        P: Serialize,
        S: Slot,
        W: Serializer,
    {
        let Ok(node) = node.try_map_file(
            |payload| payload,
            |file| Ok::<_, core::convert::Infallible>(Whole(file.clone())),
        );
        node.serialize(ser)
    }

    pub(crate) fn deserialize<'de, P, S, D>(de: D) -> Result<Box<Node<P, S>>, D::Error>
    where
        P: Deserialize<'de> + Clone,
        S: Slot,
        D: Deserializer<'de>,
    {
        let node = Node::<P, S, Whole>::deserialize(de)?;
        let Ok(node) = node.try_map_file(P::clone, |Whole(file)| {
            Ok::<_, core::convert::Infallible>(file.clone())
        });
        Ok(Box::new(node))
    }
}

impl<P: crate::program::SlotPayload<S>, S: Slot> Node<P, S> {
    row_readers!(node_rows -> SlotId, S);

    /// **The slot rows of this node's own fields.** Partial for a
    /// revolve, whose line holds its numbers in a variable's definition:
    /// what a live node carries is [`crate::Doc::slots`]'s to answer.
    pub(crate) fn own_rows(&self) -> Vec<(SlotId, &S)> {
        self.rows()
    }

    /// [`Self::own_rows`], exclusive.
    pub(crate) fn own_rows_mut(&mut self) -> Vec<(SlotId, &mut S)> {
        self.rows_mut()
    }

    /// The expression slots of this node's own fields, deterministic
    /// order — the domain of [`Node::expr`]. Partial for a live node,
    /// whose slots [`crate::Doc::slots`] lists: a revolve's line holds
    /// its numbers in a variable's definition. Profile nodes enumerate
    /// their PROGRAM's slots (LIB-SWITCH §4c behavior delta 3: the
    /// formerly slot-free payload now carries one slot per continuous
    /// step argument), through the payload's own [`crate::program::ProfilePayload`]
    /// rows.
    pub fn own_slots(&self) -> Vec<SlotId> {
        self.rows().into_iter().map(|(slot, _)| slot).collect()
    }

    /// **What this node's steps are read as**, `None` for a node that is
    /// written in none: the one place that says which nodes are.
    pub fn read_as(&self) -> Option<profile::ReadAs> {
        match self {
            Node::Profile(_) => Some(profile::ReadAs::Loops),
            Node::Path(_) => Some(profile::ReadAs::Path),
            _ => None,
        }
    }

    /// **A slot's name on this node**: [`SlotId::label`], except where
    /// the address does not carry what a person calls it: a value's
    /// number is named by the freedom it sets
    /// ([`crate::mate::Coord::value_label`]), and a loft station's by
    /// its move ([`station_label`]). A path's step is of no loop
    /// ([`SlotId::label`]).
    pub fn slot_label(&self, slot: SlotId) -> String {
        if let (
            SlotId::StationSlide { section, step } | SlotId::StationSpin { section, step },
            Node::Loft { then, .. },
        ) = (slot, self)
            && let Some(label) = station_label(then, section, step)
        {
            return label;
        }
        // One bound alone is no end of a band: a clearance's is called
        // what a value claim's is.
        if let (
            SlotId::ClearanceBound(_),
            Node::Assertion(crate::measure::Claim::Clearance { bounds, .. }),
        ) = (slot, self)
            && bounds.shape() != crate::measure::BoundShape::Within
        {
            return SlotId::Bound.label(profile::ReadAs::default());
        }
        let value = match slot {
            SlotId::ValueSlide { constraint } | SlotId::ValueSpin { constraint } => {
                crate::mate::solve::bundle_of(self)
                    .into_iter()
                    .flatten()
                    .find(|c| c.id == constraint)
                    .and_then(crate::mate::Constraint::value)
            }
            _ => None,
        };
        let read = self.read_as().unwrap_or_default();
        value.map_or_else(|| slot.label(read), |value| value.coord.value_label())
    }

    /// The expression in a named slot, `None` if this node type does
    /// not carry that slot (named access only, spec D5).
    pub fn expr(&self, slot: SlotId) -> Option<&S> {
        find_row(self.rows(), slot)
    }

    /// Mutable access to a named slot's expression (the edit layer's
    /// substrate; all validation lives in `apply`, spec D6).
    pub fn expr_mut(&mut self, slot: SlotId) -> Option<&mut S> {
        find_row(self.rows_mut(), slot)
    }

    /// **Every expression this node's own fields carry**: its slot rows, and a
    /// payload carrier's payload ahead of them ([`payload_expr`]) — the one walk
    /// the edit door lowers and checks, a document's read queries ask,
    /// and a split or an inline re-points readers through. The numbers of
    /// a pose or a line it reads are not among them: a reader of the
    /// document asks [`crate::Doc::node_exprs`].
    pub(crate) fn own_exprs(&self) -> Vec<&S> {
        expr_table!(self, exprs, core::convert::identity, rest => rest
            .rows()
            .into_iter()
            .map(|(_, e)| e)
            .collect())
    }

    /// [`Node::own_exprs`], exclusive: the same expressions in the same
    /// order.
    pub(crate) fn own_exprs_mut(&mut self) -> Vec<&mut S> {
        expr_table!(self, exprs_mut, core::convert::identity, rest => rest
            .rows_mut()
            .into_iter()
            .map(|(_, e)| e)
            .collect())
    }
}

impl<P> Node<P> {
    /// **The operands this node reads**, each at its address, in field
    /// order — the reads `crate::Doc::reads` lists first and
    /// [`crate::Doc::upstream`] expands to the operations that define
    /// them, the one dependency relation the schedule, the content key,
    /// acyclicity and the cascade read.
    ///
    /// Every arm names its variant's fields, with `_` for the ones that
    /// are not operands, so a reference added to a node does not
    /// compile until it is stated an operand or not. The body seats
    /// come first at every kind, read off [`Self::body_reads`], so a body
    /// read is an operand by construction.
    pub fn operand_rows(&self) -> Vec<(crate::OperandSlot, VarId)>
    where
        P: crate::program::ProfilePayload,
    {
        use crate::OperandSlot as O;
        let bodies = self.body_reads().into_iter();
        let mut rows: Vec<_> = bodies.map(|(seat, body)| (seat, body.read)).collect();
        rows.extend(match self {
            // Each constraint's pose reads, in bundle order, `on` before
            // a pose `to`; a world read reads no variable.
            Node::InstantiatePart {
                doc_ref: _,
                interface: _,
                target,
                constraints,
            }
            | Node::Datum {
                target,
                constraints,
            } => {
                let mut v = vec![(O::Space, *target)];
                v.extend(side_rows(constraints));
                v
            }
            Node::Place {
                source: _,
                target,
                constraints,
            } => {
                let mut v = vec![(O::Space, *target)];
                v.extend(side_rows(constraints));
                v
            }
            | Node::World
            | Node::Space
            // An assertion's value is a payload expression
            // ([`payload_expr`]), not an operand.
            | Node::Assertion(crate::measure::Claim::Value { .. }) => Vec::new(),
            // A clearance's two seats are operands; its bounds are
            // payload.
            Node::Assertion(crate::measure::Claim::Clearance { a, b, .. }) => vec![(O::Cleared(0), *a), (O::Cleared(1), *b)],
            Node::Assertion(crate::measure::Claim::Releases { body, pull }) => {
                vec![(O::Released, *body), (O::Pull, pull.read)]
            }
            Node::Assertion(crate::measure::Claim::LeastDraft {
                faces,
                pull,
                angle: _,
            }) => vec![(O::Leaning, *faces), (O::Pull, pull.read)],
            Node::Profile(p) | Node::Path(p) => {
                p.read_rows().into_iter().map(|(o, &r)| (o, r)).collect()
            }
            Node::Extrude {
                profile,
                distance: _,
                slide: _,
            } => vec![(O::Profile, *profile)],
            Node::Revolve {
                profile,
                axis,
                angle: _,
            } => vec![(O::Profile, *profile), (O::AxisLine, *axis)],
            Node::Tube { .. } | Node::HollowTube { .. } | Node::Import { .. } => Vec::new(),
            Node::Loft {
                first,
                first_id: _,
                then,
                matching: _,
                v_degree: _,
            } => core::iter::once(*first)
                .chain(then.iter().map(|section| section.profile))
                .enumerate()
                .map(|(i, r)| (O::Section(i), r))
                .collect(),
            Node::Sweep { section, motion } => {
                core::iter::once((motion.section_seat(), *section))
                    .chain(motion.read().map(|(seat, read)| (seat, *read)))
                    .collect()
            }
            Node::Fillet {
                radius: _,
                selection,
            }
            | Node::Chamfer {
                distance: _,
                selection,
            } => vec![(O::Selection, *selection)],
            Node::Shell { thickness: _, open } => {
                (open.opening().into_iter().map(|opening| (O::Open, opening.faces))).collect()
            }
            Node::Draft {
                walls,
                neutral,
                pull,
                angle: _,
            } => vec![
                (O::Walls, *walls),
                (O::Neutral, neutral.read),
                (O::Pull, pull.read),
            ],
            Node::Measure { primitive } => {
                let verb = primitive.kind();
                (0u8..)
                    .zip(primitive.refs())
                    .map(|(i, r)| (O::Measured(verb, i), *r))
                    .collect()
            }
            Node::Split { target: _, tool } => vec![(O::Tool, tool.read)],
            Node::Mirror { body: _, plane } => vec![(O::Plane, plane.read)],
            // Body seats alone, in LIST ORDER: the order is the fold's (D9).
            Node::Subtract { from: _, tool: _ }
            | Node::Union { members: _ }
            | Node::Intersect { members: _ }
            | Node::Assemble { members: _ } => Vec::new(),
        });
        rows
    }

    /// **The section this node turns about a line of its own
    /// coordinates, and the line**: a revolve's, and a screw's whose axis
    /// is in its section's plane ([`ScrewStance`]).
    pub(crate) fn turned(&self) -> Option<(VarId, VarId)> {
        let line = *self.turned_line()?;
        let (_, &section) = self.axis_section()?;
        Some((section, line))
    }

    /// [`Self::operand_rows`], writable, in the same order: the reads a
    /// re-point rewrites.
    pub(crate) fn operand_rows_mut(&mut self) -> Vec<(crate::OperandSlot, &mut VarId)>
    where
        P: crate::program::ProfilePayload,
    {
        use crate::OperandSlot as O;
        // Every field named, as `operand_rows` names it: a field added
        // to a node does not compile until it is stated here too, so
        // the writable twin cannot fall behind the reading one.
        match self {
            Node::InstantiatePart {
                doc_ref: _,
                interface: _,
                target,
                constraints,
            }
            | Node::Datum {
                target,
                constraints,
            } => {
                let mut v = vec![(O::Space, target)];
                v.extend(side_rows_mut(constraints));
                v
            }
            Node::Place {
                source,
                target,
                constraints,
            } => {
                let mut v: Vec<(O, &mut VarId)> = vec![(O::Source, &mut source.read)];
                v.push((O::Space, target));
                v.extend(side_rows_mut(constraints));
                v
            }
            Node::World | Node::Space | Node::Assertion(crate::measure::Claim::Value { .. }) => {
                Vec::new()
            }
            Node::Assertion(crate::measure::Claim::Clearance { a, b, .. }) => {
                vec![(O::Cleared(0), a), (O::Cleared(1), b)]
            }
            Node::Assertion(crate::measure::Claim::Releases { body, pull }) => {
                vec![(O::Released, body), (O::Pull, &mut pull.read)]
            }
            Node::Assertion(crate::measure::Claim::LeastDraft {
                faces,
                pull,
                angle: _,
            }) => vec![(O::Leaning, faces), (O::Pull, &mut pull.read)],
            Node::Profile(p) | Node::Path(p) => p.read_rows_mut(),
            Node::Extrude {
                profile,
                distance: _,
                slide: _,
            } => vec![(O::Profile, profile)],
            Node::Revolve {
                profile,
                axis,
                angle: _,
            } => vec![(O::Profile, profile), (O::AxisLine, axis)],
            Node::Tube { .. } | Node::HollowTube { .. } | Node::Import { .. } => Vec::new(),
            Node::Loft {
                first,
                first_id: _,
                then,
                matching: _,
                v_degree: _,
            } => core::iter::once(first)
                .chain(then.iter_mut().map(|section| &mut section.profile))
                .enumerate()
                .map(|(i, r)| (O::Section(i), r))
                .collect(),
            Node::Sweep { section, motion } => core::iter::once((motion.section_seat(), section))
                .chain(motion.read_mut())
                .collect(),
            Node::Fillet {
                radius: _,
                selection,
            }
            | Node::Chamfer {
                distance: _,
                selection,
            } => vec![(O::Selection, selection)],
            Node::Shell { thickness: _, open } => match open {
                crate::ShellOpen::Closed { target } => vec![(O::Target, &mut target.read)],
                crate::ShellOpen::Faces(opening) => vec![(O::Open, &mut opening.faces)],
            },
            Node::Draft {
                walls,
                neutral,
                pull,
                angle: _,
            } => vec![
                (O::Walls, walls),
                (O::Neutral, &mut neutral.read),
                (O::Pull, &mut pull.read),
            ],
            Node::Measure { primitive } => {
                let verb = primitive.kind();
                (0u8..)
                    .zip(primitive.refs_mut())
                    .map(|(i, r)| (O::Measured(verb, i), r))
                    .collect()
            }
            Node::Split { target, tool } => {
                vec![(O::Target, &mut target.read), (O::Tool, &mut tool.read)]
            }
            Node::Mirror { body, plane } => {
                vec![(O::Body, &mut body.read), (O::Plane, &mut plane.read)]
            }
            Node::Subtract { from, tool } => core::iter::once((O::From, &mut from.read))
                .chain(
                    tool.seated_mut_in(crate::operand::Seats::CUTS)
                        .into_iter()
                        .map(|(o, r)| (o, &mut r.read)),
                )
                .collect(),
            Node::Union { members } | Node::Intersect { members } | Node::Assemble { members } => {
                members
                    .seated_mut_in(crate::operand::Seats::MEMBERS)
                    .into_iter()
                    .map(|(o, r)| (o, &mut r.read))
                    .collect()
            }
        }
    }

    /// **E10, stated once**: whether this assertion's bound is
    /// dimensioned differently from its value. `None` for every node
    /// that is not a [`Node::Assertion`], and for one reading a variable
    /// `doc` does not hold (the read walks' fault).
    ///
    /// The edit door renders the answer as
    /// [`crate::EditError::AssertionDimension`] and the load door as
    /// `SnapshotError::AssertionBound`: a refusal names the door it came
    /// from, and the rule is asked in one place so the two cannot drift.
    pub(crate) fn assertion_bound_fault(
        &self,
        doc: &crate::doc::Doc<P>,
    ) -> Option<AssertionBoundFault> {
        match self {
            Node::Assertion(crate::measure::Claim::Value { value, bound, .. }) => {
                AssertionBoundFault::against(
                    scalar_dimension(doc, *value)?,
                    scalar_dimension(doc, *bound)?,
                )
            }
            _ => None,
        }
    }

    /// **What is wrong with this node's indexed reads**, if anything:
    /// an index at a family argument, a read carrying other than its
    /// family's rank of indices, a splice's or a left-out key carrying more
    /// or a left-out one none ([`crate::Spell`]: fewer is a row), or a key
    /// left out twice.
    ///
    /// ONE definition with two callers: the edit doors' per-node checks
    /// and the load door's `validate_document`, each rendering it in its
    /// own vocabulary. A repeated read is not a fault (REFERENCES DM5:
    /// the operation answers it), a list's length is evaluation's, and a
    /// selection's designation form is the selection's own
    /// ([`crate::SelectionFault`]).
    pub fn input_fault(&self, doc: &crate::doc::Doc<P>) -> Option<InputFault>
    where
        P: crate::program::ProfilePayload,
    {
        // An indexed read carries its family's rank of indices, and a
        // family argument none: at every list seat alike.
        if let Node::Union { members, .. }
        | Node::Intersect { members, .. }
        | Node::Assemble { members, .. }
        | Node::Subtract { tool: members, .. } = self
            && let crate::Bodies::Family(read) = members
            && read.is_member()
        {
            return Some(InputFault::IndexedFamily);
        }
        // A read whose body is gone is a strand (VR7): it refuses at
        // evaluation, and its family's rank is no longer there to ask.
        self.body_reads().into_iter().find_map(|(seat, read)| {
            let less = self.family_read(seat);
            // A splice reads a family, or by a shorter key a row of it.
            let row = |rank| less.is_some() && read.at.len() < rank;
            if let Some(rank) = doc
                .member_rank_fault(read.read, read.at.len())
                .filter(|&rank| !row(rank))
            {
                return Some(InputFault::IndexRank {
                    seat,
                    found: read.at.len(),
                    rank,
                });
            }
            let less = less.filter(|less| !less.is_empty())?;
            let rank = doc.member_rank(read.read);
            let ranked = less.iter().enumerate().find_map(|(key, at)| {
                let found = at.len();
                rank.filter(|&rank| found == 0 || rank < found).map(|rank| {
                    InputFault::LeftOutRank {
                        seat,
                        key,
                        found,
                        rank,
                    }
                })
            });
            ranked.or_else(|| left_out_twice(doc, seat, less))
        })
    }

    /// **An entry that this node's list is written with and that no list
    /// needs**: a splice of one member, or of a row that it leaves out. One
    /// that `held`, the node as it stood, has already is passed over, so
    /// that an edit of a list beside one is not refused for it.
    pub(crate) fn written_splice_fault(
        &self,
        doc: &crate::doc::Doc<P>,
        held: Option<&Self>,
    ) -> Option<InputFault>
    where
        P: crate::program::ProfilePayload,
    {
        fn splices<P>(node: &Node<P>) -> Vec<Splice<'_>> {
            let spliced = |(seat, read)| Some((seat, read, node.family_read(seat)?));
            node.body_reads().into_iter().filter_map(spliced).collect()
        }
        let had = held.map(splices).unwrap_or_default();
        let one = same_index(doc);
        splices(self).into_iter().find_map(|(seat, read, less)| {
            let known = |(_, at, out): &Splice<'_>| (*at, *out) == (read, less);
            if !read.is_indexed() || had.iter().any(known) {
                return None;
            }
            if doc.member_rank(read.read) == Some(read.at.len()) {
                return Some(InputFault::SplicedMember { seat });
            }
            let all = |key: &Vec<VarId>| crate::key_covers(key, &read.at, &one);
            let key = less.iter().position(all)?;
            Some(InputFault::LeftOutRow { seat, key })
        })
    }

    /// Rewrites every payload reference EXACTLY equal to `from` into
    /// `to`, returning how many it rewrote — `Rebind`'s reach into the
    /// names a node still carries (an instance's crossings); a
    /// selection's names are the document's
    /// ([`crate::Doc::rewrite_selection_names`]).
    ///
    /// [`Node::rewrite_payload_names`] under the one-pair map; that
    /// walk is the one home for which payloads are rewritten and how
    /// each re-canonicalizes.
    pub(crate) fn rebind_payload_names(&mut self, from: &StableName, to: &StableName) -> usize {
        self.rewrite_payload_names(&mut |name| (name == from).then(|| to.clone()))
    }

    /// **Rewrites every payload name through `map`, all at once**,
    /// returning how many it rewrote: `map` answers the name a site
    /// now holds, or `None` to leave it. The substrate of both name
    /// rewrites the edit vocabulary has — [`crate::DocEdit::Rebind`]'s
    /// one pair ([`Node::rebind_payload_names`]) and the whole-program
    /// edit's per-segment map, which moves several names of one
    /// payload in one pass.
    ///
    /// ONE pass rather than one pair at a time, because a pair at a
    /// time is wrong for a permutation: rewriting `1 → 2` and then
    /// `2 → 3` over a selection holding both collapses the first onto
    /// the second at the re-canonicalization between them and then
    /// moves the merged name, so a name is lost. Every site is mapped
    /// from what it held BEFORE the pass, and the payload
    /// re-canonicalizes once, after.
    ///
    /// The variants named here and in [`Node::payload_names`] are the
    /// same variants; [`name_free_node`] is where that agreement is
    /// held.
    pub(crate) fn rewrite_payload_names(
        &mut self,
        map: &mut dyn FnMut(&StableName) -> Option<StableName>,
    ) -> usize {
        /// A FACE-typed payload name rewritten through `map`, or
        /// `None` where the map leaves it — the re-derivation an
        /// instance's crossing `outer`s use.
        ///
        /// A face name's kind is the TYPE's, not this rewrite's:
        /// [`crate::DocEdit::Rebind`] refuses a cross-kind pair at
        /// its own door and the segment map moves a name's locators
        /// only, so what the mapped name contributes is its
        /// DERIVATION, and `FaceName::map_derivation` is the one
        /// in-crate door for that. It cannot change a kind, so there
        /// is no arm to assert away and `Infallible` is the whole of
        /// what can go wrong.
        fn rewrite_face(
            name: &FaceName,
            map: &mut dyn FnMut(&StableName) -> Option<StableName>,
        ) -> Option<FaceName> {
            let to = map(name.as_ref())?;
            let Ok(next) = name.map_derivation(|_, _| {
                Ok::<_, core::convert::Infallible>((to.node, to.path.clone()))
            });
            Some(next)
        }
        let mut hits = 0usize;
        match self {
            // An instance's crossing `outer`s — the reading twin's
            // list, rewritten. No re-canonicalization: a record is
            // ordered by the split's collection order and each
            // crossing is keyed by its own mate, so a rebind can make
            // two `outer`s equal but never two CROSSINGS equal, and
            // there is no set to collapse. An `inner` is not a name in
            // this document (the reading twin says why) and is not
            // rewritten.
            Node::InstantiatePart { interface, .. } => {
                for crossing in interface.crossings.iter_mut() {
                    let InterfaceCrossing::Mate { outer, .. } = crossing;
                    let Some(next) = rewrite_face(outer, map) else {
                        continue;
                    };
                    *outer = next;
                    hits += 1;
                }
            }
            name_free_node!() => {}
        }
        hits
    }
}

impl<P, L> Node<P, crate::expr::ExprTree<L>>
where
    P: crate::program::SlotPayload<crate::expr::ExprTree<L>>,
    L: crate::expr::LeafSet,
    crate::expr::ExprTree<L>: Slot,
{
    /// **The slot-dimension rule, asked of an authored node**: every
    /// formula the slot table pairs with a slot carries the dimension
    /// [`SlotId::dimension`] fixes for that address — the edit doors'
    /// question before they lower the node.
    pub(crate) fn formula_dimension_fault(&self) -> Option<SlotDimensionFault> {
        self.rows()
            .into_iter()
            .find_map(|(slot, expr)| slot.dimension_fault(self.read_as().unwrap_or_default(), expr))
    }
}

/// A splice that a node reads: its seat, what it reads, and what it leaves
/// out.
type Splice<'n> = (
    crate::OperandSlot,
    &'n crate::BodyRead<VarId>,
    &'n [Vec<VarId>],
);

/// Whether two indices are one as they are written: one variable, or two
/// literals of one number.
fn same_index<P>(doc: &crate::doc::Doc<P>) -> impl Fn(&VarId, &VarId) -> bool + '_ {
    let literal = |index: VarId| {
        doc.var_name(index)
            .is_none()
            .then(|| crate::edit::written_count(doc, index))
            .flatten()
    };
    move |&a, &b| a == b || literal(a).is_some_and(|n| literal(b) == Some(n))
}

/// **The first key of `less`, a splice's at `seat`, that names a member
/// which one before it names too** ([`InputFault::LeftOutTwice`]): the same
/// key, or a row and a member of it.
fn left_out_twice<P>(
    doc: &crate::doc::Doc<P>,
    seat: crate::OperandSlot,
    less: &[Vec<VarId>],
) -> Option<InputFault> {
    let one = same_index(doc);
    let twice = |(at, key): (usize, &Vec<VarId>)| {
        let mut before = less[..at].iter();
        before.any(|before| crate::operand::keys_meet(before, key, &one))
    };
    let key = less.iter().enumerate().position(twice)?;
    Some(InputFault::LeftOutTwice { seat, key })
}

/// `f` over each of `a`'s values, in order: the arrays a slot table
/// holds, in another slot form.
pub(crate) fn map_array<S, S2, E, const N: usize>(
    a: &[S; N],
    f: &mut impl FnMut(&S) -> Result<S2, E>,
) -> Result<[S2; N], E> {
    let mut out = Vec::with_capacity(N);
    for value in a {
        out.push(f(value)?);
    }
    match out.try_into() {
        Ok(mapped) => Ok(mapped),
        Err(_) => unreachable!("{N} values in, {N} out"),
    }
}

impl<S> TubeWindow<S> {
    /// **This window in another slot form** ([`Node::try_map_slots`]'s
    /// rule).
    ///
    /// # Errors
    ///
    /// `f`'s first.
    pub fn try_map_slots<S2, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
    ) -> Result<TubeWindow<S2>, E> {
        Ok(match self {
            TubeWindow::Full => TubeWindow::Full,
            TubeWindow::Arc { t0, t1 } => TubeWindow::Arc {
                t0: f(t0)?,
                t1: f(t1)?,
            },
        })
    }
}

/// **One port of an operation's output signature** (D10, Operations):
/// the variable the operation defines there ([`crate::VarDef::Output`]),
/// named and typed by the variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputPort {
    /// The port's name, unique in its signature.
    pub name: &'static str,
    /// What decides its kind.
    pub kind: PortKind,
}

/// **What decides a port's kind**: the variant alone, or, for a placer
/// of its operand's shape, the operand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortKind {
    /// This kind.
    Of(crate::VarKind),
    /// A [`Node::Place`]'s value, which has its one shape's shape
    /// (`Bodies` over a `Bodies`, `Body` otherwise), and is `Bodies`
    /// over several (their copies, keyed by read).
    ///
    /// Read off the operand once, at the insert that mints the output;
    /// from then on the output's stored kind is the fact (VR3: a kind
    /// is fixed at minting), and the load door only checks the two
    /// still agree. Re-pointing the operand at the other shape refuses
    /// at the slot door.
    Placed,
}

impl OutputPort {
    const fn of(name: &'static str, kind: crate::VarKind) -> Self {
        Self {
            name,
            kind: PortKind::Of(kind),
        }
    }
}

impl<P, S: Slot> Node<P, S> {
    /// **Whether this is a datum** (D10 `[placement.datums]`): a
    /// placement whose source is nothing, placing a bare frame.
    #[must_use]
    pub fn is_datum(&self) -> bool {
        matches!(self, Self::Datum { .. })
    }

    /// **The bundle this node holds as a placement** (D10
    /// `[placement.datums]`: a placement's source is a body or nothing):
    /// a `Place`'s, an instance's or a datum's constraints, `None` for a
    /// node that is no placement. The one reading of "is a placement".
    #[must_use]
    pub fn bundle(&self) -> Option<&[crate::mate::Constraint<S>]> {
        match self {
            Self::Place { constraints, .. }
            | Self::InstantiatePart { constraints, .. }
            | Self::Datum { constraints, .. } => Some(constraints),
            _ => None,
        }
    }

    /// [`Self::bundle`], writable.
    pub fn bundle_mut(&mut self) -> Option<&mut Vec<crate::mate::Constraint<S>>> {
        match self {
            Self::Place { constraints, .. }
            | Self::InstantiatePart { constraints, .. }
            | Self::Datum { constraints, .. } => Some(constraints),
            _ => None,
        }
    }

    /// **The space a placement places into**, `None` for a node that is
    /// no placement ([`Self::bundle`]).
    #[must_use]
    pub fn placement_target(&self) -> Option<&S::Read> {
        match self {
            Self::Place { target, .. }
            | Self::InstantiatePart { target, .. }
            | Self::Datum { target, .. } => Some(target),
            _ => None,
        }
    }

    /// **Whether this placement makes a copy**: a `Place` or an instance,
    /// whose output is a body; a datum places a bare frame
    /// ([`crate::Doc::copies`]).
    #[must_use]
    pub fn makes_a_copy(&self) -> bool {
        matches!(self, Self::Place { .. } | Self::InstantiatePart { .. })
    }

    /// **A loft's section ids**, first to last, each `None` where the
    /// section carries none yet; `None` for a node that is not a loft.
    #[must_use]
    pub fn loft_section_ids(&self) -> Option<Vec<Option<SectionId>>> {
        match self {
            Self::Loft { first_id, then, .. } => Some(
                core::iter::once(*first_id)
                    .chain(then.iter().map(|section| section.id))
                    .collect(),
            ),
            _ => None,
        }
    }

    /// **Writes a door's minted `ids` onto a loft's sections**, first to
    /// last, one per section; a node that is not a loft is untouched.
    pub(crate) fn set_loft_section_ids(&mut self, ids: Vec<SectionId>) {
        if let Self::Loft { first_id, then, .. } = self {
            let mut ids = ids.into_iter();
            for id in core::iter::once(first_id).chain(then.iter_mut().map(|s| &mut s.id)) {
                *id = ids.next();
            }
        }
    }

    /// **Which file an import holds**, the inner `None` where it carries no
    /// id yet; `None` for a node that is no import.
    #[must_use]
    pub fn import_file_id(&self) -> Option<Option<crate::FileId>> {
        match self {
            Self::Import { id, .. } => Some(*id),
            _ => None,
        }
    }

    /// **What a loft's sections join by**; `None` for a node that is not
    /// a loft.
    #[must_use]
    pub fn loft_match(&self) -> Option<&LoftMatch<S>> {
        match self {
            Self::Loft { matching, .. } => Some(matching),
            _ => None,
        }
    }

    /// [`Self::loft_match`], to write.
    pub(crate) fn loft_match_mut(&mut self) -> Option<&mut LoftMatch<S>> {
        match self {
            Self::Loft { matching, .. } => Some(matching),
            _ => None,
        }
    }

    /// **The ids of the struts a loft's match lists**, in list order, each
    /// `None` where the strut carries none yet; `None` for a node that is
    /// not a loft.
    #[must_use]
    pub fn loft_strut_ids(&self) -> Option<Vec<Option<StrutId>>> {
        Some(self.loft_match()?.struts().iter().map(|s| s.id).collect())
    }

    /// **Writes a door's minted `ids` onto the struts of a loft's match**,
    /// in list order, one per strut; a node that is not a loft is
    /// untouched.
    pub(crate) fn set_loft_strut_ids(&mut self, ids: Vec<StrutId>) {
        if let Some(matching) = self.loft_match_mut() {
            for (strut, id) in matching.struts_mut().iter_mut().zip(ids) {
                strut.id = Some(id);
            }
        }
    }

    /// **The operation's output signature** (D10, Operations): the
    /// fixed list of named, typed ports its variant defines, in port
    /// order, possibly none. The insert door mints one variable per
    /// port ([`crate::Doc::output`]).
    ///
    /// A [`Node::Place`]'s one port has its one shape's shape: `Bodies`
    /// over a `Bodies`, `Body` otherwise ([`PortKind::Placed`]). An
    /// instance defines one `copy`, a `Body`: the copy of its part's
    /// product. No port count depends on a list.
    ///
    /// Exhaustive over the variants, so one added does not compile
    /// until it states what it defines.
    #[must_use]
    pub fn outputs(&self) -> Vec<OutputPort> {
        use crate::VarKind;
        const BODY: OutputPort = OutputPort::of("body", VarKind::Body);
        const AXIS: OutputPort = OutputPort::of("axis", VarKind::Axis);
        const SPACE: OutputPort = OutputPort::of("space", VarKind::Space);
        match self {
            Self::Profile(_) => vec![OutputPort::of("profile", VarKind::Profile)],
            Self::Path(_) => vec![OutputPort::of("path", VarKind::Path)],
            // A construction's body is born in a space of its own,
            // its last port (D10 `[variables.kinds]`: `a.space`).
            // What turns its section about a line defines that line too.
            Self::Revolve { .. }
            | Self::Sweep {
                motion: SweepMotion::Screw { .. },
                ..
            } => vec![BODY, AXIS, SPACE],
            Self::Extrude { .. }
            | Self::Tube { .. }
            | Self::HollowTube { .. }
            | Self::Import { .. }
            | Self::Loft { .. }
            | Self::Sweep {
                motion: SweepMotion::Path { .. },
                ..
            } => vec![BODY, SPACE],
            Self::World | Self::Space => vec![SPACE],
            Self::Split { .. } => vec![
                OutputPort::of("above", VarKind::Body),
                OutputPort::of("below", VarKind::Body),
            ],
            // One copy, of its source's shape.
            Self::Place { .. } => vec![OutputPort {
                name: "copy",
                kind: PortKind::Placed,
            }],
            // One copy of the part's product.
            Self::InstantiatePart { .. } => vec![OutputPort::of("copy", VarKind::Body)],
            Self::Datum { .. } => vec![OutputPort::of("frame", VarKind::Frame)],
            Self::Measure { primitive } => {
                vec![OutputPort::of("value", VarKind::from(primitive.dim()))]
            }
            Self::Fillet { .. }
            | Self::Chamfer { .. }
            | Self::Shell { .. }
            | Self::Draft { .. }
            | Self::Mirror { .. }
            | Self::Subtract { .. }
            | Self::Union { .. }
            | Self::Intersect { .. }
            | Self::Assemble { .. } => vec![BODY],
            Self::Assertion { .. } => Vec::new(),
        }
    }
}

/// **The slide of a straight extrude** ([`Node::Extrude`]): the constant
/// `0` along each of the profile's axes, the far end standing square over
/// the profile.
#[must_use]
pub fn straight() -> [crate::Formula; 2] {
    [
        crate::Formula::zero(Dimension::Length),
        crate::Formula::zero(Dimension::Length),
    ]
}

impl<P, S: Slot> Node<P, S> {
    /// The line a section is turned about ([`Node::turned`]).
    pub(crate) fn turned_line(&self) -> Option<&S::Read> {
        match self {
            Self::Revolve { axis, .. } => Some(axis),
            Self::Sweep { motion, .. } => match motion.read()? {
                (crate::OperandSlot::AxisLine, axis) => Some(axis),
                _ => None,
            },
            _ => None,
        }
    }

    /// **The port that is the line this node turns its section about**,
    /// read off [`Self::outputs`]: a revolve's or a screw's `axis`. `None`
    /// for a node that defines none.
    pub(crate) fn axis_port(&self) -> Option<u8> {
        (0..)
            .zip(self.outputs())
            .find(|(_, port)| port.kind == PortKind::Of(crate::VarKind::Axis))
            .map(|(at, _)| at)
    }

    /// **The section whose coordinates this node's `axis` output is
    /// written in**, and the seat it is read at: what a revolve or a
    /// screw turns. `None` for a node that defines no axis
    /// ([`Self::axis_port`]).
    pub(crate) fn axis_section(&self) -> Option<(crate::OperandSlot, &S::Read)> {
        match self {
            Self::Revolve { profile, .. } => Some((crate::OperandSlot::Profile, profile)),
            Self::Sweep {
                section,
                motion: motion @ SweepMotion::Screw { .. },
            } => Some((motion.section_seat(), section)),
            _ => None,
        }
    }

    /// How this node turns its section about [`Self::turned_line`].
    pub(crate) fn line_reader(&self) -> Option<crate::LineReader> {
        use crate::LineReader as L;
        match self {
            Self::Revolve { .. } => Some(L::Revolve),
            Self::Sweep {
                motion: SweepMotion::Screw { stance, .. },
                ..
            } => match stance {
                ScrewStance::Beside { .. } => Some(L::ScrewBeside),
                ScrewStance::Around { .. } => Some(L::ScrewAround),
                ScrewStance::Across { .. } => None,
            },
            _ => None,
        }
    }

    /// [`Self::turned_line`], exclusive.
    pub(crate) fn turned_line_mut(&mut self) -> Option<&mut S::Read> {
        match self {
            Self::Revolve { axis, .. } => Some(axis),
            Self::Sweep { motion, .. } => match motion.read_mut()? {
                (crate::OperandSlot::AxisLine, axis) => Some(axis),
                _ => None,
            },
            _ => None,
        }
    }

    /// **This node in another slot form** — the one conversion between
    /// the authored and the stored node: every slot and every payload
    /// expression rewritten by `f`, every operand by `read` (handed its
    /// address), the profile's payload by `payload` (handed both for
    /// its own slots and reads), and every other field kept. Lowering is this with the
    /// door's lowerings; re-authoring is this with
    /// [`crate::Formula::from`] and [`crate::Operand::Var`].
    ///
    /// # Errors
    ///
    /// The first refusal of `f`, `read` or `payload`.
    #[allow(clippy::type_complexity)]
    pub fn try_map_slots<P2, S2: Slot, E>(
        &self,
        payload: impl FnOnce(
            &P,
            &mut dyn FnMut(&S) -> Result<S2, E>,
            &mut dyn FnMut(crate::OperandSlot, &S::Read) -> Result<S2::Read, E>,
        ) -> Result<P2, E>,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(crate::OperandSlot, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<Node<P2, S2>, E> {
        self.try_map_parts(payload, |file| Ok(file.clone()), f, read)
    }
}

impl<P, S: Slot, F> Node<P, S, F> {
    /// The file that it holds: an import's.
    pub(crate) fn file(&self) -> Option<&F> {
        match self {
            Self::Import { file, .. } => Some(file),
            _ => None,
        }
    }

    /// **This node with its file spelled another way**, by `file`, and
    /// everything else as it is.
    ///
    /// # Errors
    ///
    /// `file`'s refusal.
    pub(crate) fn try_map_file<'a, P2, F2, E>(
        &'a self,
        payload: impl FnOnce(&'a P) -> P2,
        file: impl FnOnce(&'a F) -> Result<F2, E>,
    ) -> Result<Node<P2, S, F2>, E> {
        self.try_map_parts(
            |p, _, _| Ok(payload(p)),
            file,
            &mut |slot| Ok(slot.clone()),
            &mut |_, read| Ok(read.clone()),
        )
    }

    /// [`Self::try_map_slots`], with an import's file rewritten by `file`.
    #[allow(clippy::type_complexity)]
    fn try_map_parts<'a, P2, S2: Slot, F2, E>(
        &'a self,
        payload: impl FnOnce(
            &'a P,
            &mut dyn FnMut(&S) -> Result<S2, E>,
            &mut dyn FnMut(crate::OperandSlot, &S::Read) -> Result<S2::Read, E>,
        ) -> Result<P2, E>,
        file: impl FnOnce(&'a F) -> Result<F2, E>,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(crate::OperandSlot, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<Node<P2, S2, F2>, E> {
        use crate::OperandSlot as O;
        Ok(match self {
            Node::Profile(p) => Node::Profile(payload(p, f, read)?),
            Node::Path(p) => Node::Path(payload(p, f, read)?),
            Node::Extrude {
                profile,
                distance,
                slide,
            } => Node::Extrude {
                profile: read(O::Profile, profile)?,
                distance: f(distance)?,
                slide: map_array(slide, f)?,
            },
            Node::Revolve {
                profile,
                axis,
                angle,
            } => Node::Revolve {
                profile: read(O::Profile, profile)?,
                axis: read(O::AxisLine, axis)?,
                angle: f(angle)?,
            },
            Node::Tube {
                major_radius,
                window,
                minor_radius,
            } => Node::Tube {
                major_radius: f(major_radius)?,
                window: window.try_map_slots(f)?,
                minor_radius: f(minor_radius)?,
            },
            Node::HollowTube {
                major_radius,
                window,
                minor_radius,
                wall,
            } => Node::HollowTube {
                major_radius: f(major_radius)?,
                window: window.try_map_slots(f)?,
                minor_radius: f(minor_radius)?,
                wall: f(wall)?,
            },
            Node::Import {
                file: held,
                uncertainty,
                id,
            } => Node::Import {
                file: file(held)?,
                uncertainty: uncertainty.try_map_slots(f)?,
                id: *id,
            },
            Node::Loft {
                first,
                first_id,
                then,
                matching,
                v_degree,
            } => Node::Loft {
                first: read(O::Section(0), first)?,
                first_id: *first_id,
                then: then
                    .iter()
                    .enumerate()
                    .map(|(k, section)| section.try_map(|r| read(O::Section(k + 1), r), f))
                    .collect::<Result<_, E>>()?,
                matching: matching.try_map(f)?,
                v_degree: f(v_degree)?,
            },
            Node::Sweep { section, motion } => Node::Sweep {
                section: read(motion.section_seat(), section)?,
                motion: motion.try_map(read, f)?,
            },
            Node::Fillet { radius, selection } => Node::Fillet {
                radius: f(radius)?,
                selection: read(O::Selection, selection)?,
            },
            Node::Chamfer {
                distance,
                selection,
            } => Node::Chamfer {
                distance: f(distance)?,
                selection: read(O::Selection, selection)?,
            },
            Node::Shell { thickness, open } => Node::Shell {
                thickness: f(thickness)?,
                open: open.try_map(f, read)?,
            },
            Node::Draft {
                walls,
                neutral,
                pull,
                angle,
            } => Node::Draft {
                walls: read(O::Walls, walls)?,
                neutral: neutral.try_map(|neutral| read(O::Neutral, neutral))?,
                pull: pull.try_map(|pull| read(O::Pull, pull))?,
                angle: f(angle)?,
            },
            Node::Split { target, tool } => Node::Split {
                target: target.try_map(O::Target, f, read)?,
                tool: tool.try_map(|tool| read(O::Tool, tool))?,
            },
            Node::Mirror { body, plane } => Node::Mirror {
                body: body.try_map(O::Body, f, read)?,
                plane: plane.try_map(|plane| read(O::Plane, plane))?,
            },
            Node::Subtract { from, tool } => Node::Subtract {
                from: from.try_map(O::From, f, read)?,
                tool: tool.try_map_slots(crate::operand::Seats::CUTS, f, read)?,
            },
            Node::Union { members } => Node::Union {
                members: members.try_map_slots(crate::operand::Seats::MEMBERS, f, read)?,
            },
            Node::Intersect { members } => Node::Intersect {
                members: members.try_map_slots(crate::operand::Seats::MEMBERS, f, read)?,
            },
            Node::Assemble { members } => Node::Assemble {
                members: members.try_map_slots(crate::operand::Seats::MEMBERS, f, read)?,
            },
            Node::Place {
                source,
                target,
                constraints,
            } => Node::Place {
                source: source.try_map(O::Source, f, read)?,
                target: read(O::Space, target)?,
                constraints: map_constraints(constraints, f, read)?,
            },
            Node::Datum {
                target,
                constraints,
            } => Node::Datum {
                target: read(O::Space, target)?,
                constraints: map_constraints(constraints, f, read)?,
            },
            Node::World => Node::World,
            Node::Space => Node::Space,
            Node::InstantiatePart {
                doc_ref,
                interface,
                target,
                constraints,
            } => Node::InstantiatePart {
                doc_ref: *doc_ref,
                interface: interface.clone(),
                target: read(O::Space, target)?,
                constraints: map_constraints(constraints, f, read)?,
            },
            Node::Measure { primitive } => {
                let verb = primitive.kind();
                let mut i = 0u8;
                Node::Measure {
                    primitive: primitive.try_map(|r| {
                        let slot = O::Measured(verb, i);
                        i += 1;
                        read(slot, r)
                    })?,
                }
            }
            Node::Assertion(claim) => Node::Assertion(claim.try_map(&mut *f, &mut *read)?),
        })
    }
}

impl<P, S: Slot> Node<P, S> {
    /// **The reads at this node's body seats** (REFERENCES DM3), each
    /// at its address, in field order: the seats a read may index
    /// ([`crate::BodyRead`]), and no other operand.
    pub fn body_reads(&self) -> Vec<(crate::OperandSlot, &crate::BodyRead<S>)> {
        use crate::OperandSlot as O;
        match self {
            Node::Split { target, .. } => vec![(O::Target, target)],
            Node::Shell { open, .. } => {
                (open.target().into_iter().map(|target| (O::Target, target))).collect()
            }
            Node::Mirror { body, .. } => vec![(O::Body, body)],
            Node::Subtract { from, tool, .. } => core::iter::once((O::From, from))
                .chain(tool.seated_in(crate::operand::Seats::CUTS))
                .collect(),
            Node::Union { members, .. }
            | Node::Intersect { members, .. }
            | Node::Assemble { members, .. } => members.seated(),
            Node::Place { source, .. } => vec![(O::Source, source)],
            Node::Profile(_)
            | Node::Path(_)
            | Node::Extrude { .. }
            | Node::Revolve { .. }
            | Node::Tube { .. }
            | Node::HollowTube { .. }
            | Node::Import { .. }
            | Node::Loft { .. }
            | Node::Sweep { .. }
            | Node::Fillet { .. }
            | Node::Chamfer { .. }
            | Node::Draft { .. }
            | Node::InstantiatePart { .. }
            | Node::Datum { .. }
            | Node::World
            | Node::Space
            | Node::Measure { .. }
            | Node::Assertion(_) => Vec::new(),
        }
    }

    /// The read at body seat `seat`, `None` where the node has no such
    /// body seat.
    pub fn body_read(&self, seat: crate::OperandSlot) -> Option<&crate::BodyRead<S>> {
        use crate::operand::Seats;
        match self {
            Node::Union { members, .. }
            | Node::Intersect { members, .. }
            | Node::Assemble { members, .. } => members.read_in(Seats::MEMBERS, seat),
            Node::Subtract { from, tool, .. } => match seat {
                crate::OperandSlot::From => Some(from),
                _ => tool.read_in(Seats::CUTS, seat),
            },
            _ => find_row(self.body_reads(), seat),
        }
    }

    /// **The members a family read at list seat `seat` leaves out**, by
    /// key: `Some` where the seat reads a family, spliced into the list
    /// (`…xs`, `…xs less xs[k]`) or as the whole argument, `None` where
    /// it reads one body or is no list seat.
    pub fn family_read(&self, seat: crate::OperandSlot) -> Option<&[Vec<S>]> {
        use crate::operand::Seats;
        match self {
            Node::Union { members } | Node::Intersect { members } | Node::Assemble { members } => {
                members.family_in(Seats::MEMBERS, seat)
            }
            Node::Subtract { tool, .. } => tool.family_in(Seats::CUTS, seat),
            _ => None,
        }
    }

    /// [`Self::body_read`], exclusive.
    pub fn body_read_mut(&mut self, seat: crate::OperandSlot) -> Option<&mut crate::BodyRead<S>> {
        use crate::OperandSlot as O;
        match (self, seat) {
            (
                Node::Split { target, .. }
                | Node::Shell {
                    open: crate::ShellOpen::Closed { target },
                    ..
                },
                O::Target,
            ) => Some(target),
            (Node::Mirror { body, .. }, O::Body) => Some(body),
            (Node::Subtract { from, .. }, O::From) => Some(from),
            (Node::Subtract { tool, .. }, _) => tool
                .seated_mut_in(crate::operand::Seats::CUTS)
                .into_iter()
                .find_map(|(at, read)| (at == seat).then_some(read)),
            (
                Node::Union { members, .. }
                | Node::Intersect { members, .. }
                | Node::Assemble { members, .. },
                _,
            ) => members
                .seated_mut_in(crate::operand::Seats::MEMBERS)
                .into_iter()
                .find_map(|(at, read)| (at == seat).then_some(read)),
            (Node::Place { source, .. }, O::Source) => Some(source),
            _ => None,
        }
    }

    /// **The kinds the variable read at operand `seat` may have**: the
    /// seat's own ([`crate::OperandSlot::kind`]), except at a body seat
    /// whose read is indexed, where the variable read is the family
    /// ([`crate::BodyRead::kind`]). Every door that writes or loads a
    /// read asks this.
    pub fn seat_kind(&self, seat: crate::OperandSlot) -> crate::SlotKind {
        if let Some(role) = self.seat_role(seat) {
            return crate::SlotKind::Is(role.of());
        }
        // A splice, `…xs`, reads a family (D10 `[repetition]`): in a
        // boolean's members or a subtract's tools alike.
        if self.family_read(seat).is_some() {
            return crate::SlotKind::Is(crate::VarKind::Bodies);
        }
        self.body_read(seat)
            .map_or_else(|| seat.kind(), |read| read.kind(seat))
    }

    /// **The first seat whose read's role yields a kind the seat does
    /// not admit** (a frame's x axis at a split's tool), with the kind it
    /// yields: what both doors refuse as the seat's kind fault.
    #[must_use]
    pub fn seat_role_fault(&self) -> Option<(crate::OperandSlot, crate::VarKind)> {
        self.role_seats().into_iter().find_map(|(seat, role)| {
            let role = role?;
            crate::pose::role_kind(role.of(), role, seat.kind())
                .is_none()
                .then_some((seat, role.kind()))
        })
    }

    /// **The role the read at `seat` reads through** (D10), `None` for
    /// a plain read or a seat that reads no pose: a split's tool or a
    /// ring's axis read off a frame.
    #[must_use]
    pub fn seat_role(&self, seat: crate::OperandSlot) -> Option<crate::pose::PoseRole> {
        self.role_seats()
            .into_iter()
            .find_map(|(at, role)| (at == seat).then_some(role).flatten())
    }

    /// **Every seat whose read carries a role**, with the role it reads
    /// through: the one list both [`Self::seat_role`] and
    /// [`Self::seat_role_fault`] read.
    fn role_seats(&self) -> Vec<(crate::OperandSlot, Option<crate::pose::PoseRole>)> {
        use crate::OperandSlot as O;
        match self {
            Node::Split { tool, .. } => vec![(O::Tool, tool.role)],
            Node::Mirror { plane, .. } => vec![(O::Plane, plane.role)],
            Node::Draft { neutral, pull, .. } => {
                vec![(O::Neutral, neutral.role), (O::Pull, pull.role)]
            }
            Node::Assertion(
                crate::measure::Claim::Releases { pull, .. }
                | crate::measure::Claim::LeastDraft { pull, .. },
            ) => vec![(O::Pull, pull.role)],
            node if let Some(constraints) = node.bundle() => constraints
                .iter()
                .flat_map(|c| match &c.kind {
                    crate::mate::ConstraintKind::Mate(m) => {
                        let side = |side| O::Side {
                            constraint: c.id,
                            side,
                        };
                        vec![
                            (side(crate::mate::MateSide::On), m.on.role),
                            (side(crate::mate::MateSide::To), m.to.role),
                        ]
                    }
                    crate::mate::ConstraintKind::Value(v) => v
                        .coord
                        .read()
                        .map(|read| (v.coord.seat(c.id), read.role))
                        .into_iter()
                        .collect(),
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The role of the read at `seat`, writable; `None` where the seat
    /// takes none.
    pub(crate) fn seat_role_mut(
        &mut self,
        seat: crate::OperandSlot,
    ) -> Option<&mut Option<crate::pose::PoseRole>> {
        use crate::OperandSlot as O;
        match (self, seat) {
            (Node::Split { tool, .. }, O::Tool) => Some(&mut tool.role),
            (Node::Mirror { plane, .. }, O::Plane) => Some(&mut plane.role),
            (Node::Draft { neutral, .. }, O::Neutral) => Some(&mut neutral.role),
            (
                Node::Draft { pull, .. }
                | Node::Assertion(
                    crate::measure::Claim::Releases { pull, .. }
                    | crate::measure::Claim::LeastDraft { pull, .. },
                ),
                O::Pull,
            ) => Some(&mut pull.role),
            (
                node,
                O::Along { constraint } | O::About { constraint } | O::Side { constraint, .. },
            ) => node
                .bundle_mut()?
                .iter_mut()
                .find(|c| c.id == constraint)
                .and_then(|c| match (&mut c.kind, seat) {
                    (crate::mate::ConstraintKind::Value(v), O::Along { .. } | O::About { .. }) => {
                        v.coord.read_mut()
                    }
                    (crate::mate::ConstraintKind::Mate(m), O::Side { side, .. }) => {
                        Some(match side {
                            crate::mate::MateSide::On => &mut m.on,
                            crate::mate::MateSide::To => &mut m.to,
                        })
                    }
                    _ => None,
                })
                .map(|read| &mut read.role),
            _ => None,
        }
    }
}

/// **A node as an edit carries it**: its slots hold authored formulas,
/// and its profile, if it is one, the authored program. The edit door
/// lowers it to the [`Node`] a document stores.
pub type AuthoredNode<P = crate::ProfileProgram> =
    Node<<P as crate::program::ProfilePayload>::Authored, crate::Formula>;

impl<P: crate::program::ProfilePayload> Node<P> {
    /// **The read at `seat` as the document holds it**, written back
    /// unchanged: its variable and each of its indices by itself, as
    /// [`Self::authored`] writes them, and its role. `None` where the
    /// node has no such seat. An edit that sends the read elsewhere
    /// writes [`crate::SeatRead::over`] of it, which keeps the part the
    /// seat takes.
    #[must_use]
    pub fn seat_read(&self, seat: crate::OperandSlot) -> Option<crate::SeatRead> {
        let (_, var) = (self.operand_rows().into_iter()).find(|&(at, _)| at == seat)?;
        let read = crate::Operand::Var(var);
        if let Some(role) = self.seat_role(seat) {
            return Some(crate::pose::RoleRead::through(read, role).into());
        }
        let at = self.body_read(seat).map_or(&[][..], |body| &body.at);
        let count = |&index: &VarId| crate::Formula::var(index, Dimension::Count);
        Some(crate::BodyRead::indexed(read, at.iter().map(count).collect()).into())
    }

    /// **This node re-authored**: every slot a formula reading its
    /// variable by id ([`crate::Formula::var`]), at the dimension the
    /// slot's address reads it at, its profile's payload re-authored
    /// the same way ([`crate::program::ProfilePayload::authored_with`]). The edit door lowers it
    /// back to this node, bit for bit: a lone variable lowers to
    /// itself, so every unchanged argument keeps its variable and
    /// that variable's distribution.
    ///
    /// `doc` answers what no address fixes: an assertion's value and
    /// bound are read at their variables' dimensions.
    #[must_use]
    pub fn authored(&self, doc: &crate::Doc<P>) -> Node<P::Authored, crate::Formula> {
        self.authored_with(doc, &mut crate::Formula::var, &mut |var| {
            crate::Operand::Var(var)
        })
    }

    /// **This node as it was written**: each slot the formula its
    /// variable was written as ([`crate::Doc::written`]) — an anonymous
    /// variable's value or definition, a named one's reader. Inserting
    /// it mints its anonymous variables afresh, as the insert that
    /// wrote it did. RE-MINTS: where identity must survive, re-author
    /// with [`Self::authored`].
    ///
    /// A document rebuilt by re-inserting its nodes in order is the
    /// document, ids included, ONLY where no anonymous variable is read
    /// more than once or carries a distribution
    /// ([`crate::Doc::written_would_not_reproduce`]) and none was
    /// value-edited after its insert (its mint read the old value). A
    /// caller rebuilding a document checks the first and compares the
    /// ids for the second. An anonymous selection or pose an operand
    /// reads is written as the definition it is
    /// ([`crate::Operand::Select`], [`crate::Operand::Pose`],
    /// [`crate::Operand::Pose2`]).
    #[must_use]
    pub fn written(&self, doc: &crate::Doc<P>) -> Node<P::Authored, crate::Formula> {
        self.authored_with(
            doc,
            &mut |var, dim| crate::Formula::from(doc.written(&crate::Expr::var(var, dim))),
            &mut |var| doc.written_operand(var),
        )
    }

    /// [`Self::authored`], each slot's variable written by `reader`
    /// (handed the variable and the dimension the slot reads it at),
    /// and each operand's read by `operand`. A profile's arguments are
    /// written by the same `reader`.
    pub(crate) fn authored_with(
        &self,
        doc: &crate::Doc<P>,
        reader: &mut dyn FnMut(VarId, Dimension) -> crate::Formula,
        operand: &mut dyn FnMut(VarId) -> crate::Operand,
    ) -> Node<P::Authored, crate::Formula> {
        let dims: BTreeMap<VarId, Dimension> = self
            .slot_reads(doc)
            .into_iter()
            .map(|(_, var, dim)| (var, dim))
            .chain(self.payload_read(doc))
            .collect();
        let mut payload = None;
        if let Node::Profile(p) | Node::Path(p) = self {
            payload = Some(p.authored_with(reader, operand));
        }
        let mut read = |var: &VarId| {
            let Some(&dim) = dims.get(var) else {
                unreachable!(
                    "every slot of a stored node has an address or an assertion's \
                     variable to read {var:?} at"
                )
            };
            Ok::<_, core::convert::Infallible>(reader(*var, dim))
        };
        let reauthored = self.try_map_slots(
            |_, _, _| {
                Ok(payload
                    .take()
                    .unwrap_or_else(|| unreachable!("a profile's payload is re-authored once")))
            },
            &mut read,
            &mut |_, var| Ok(operand(*var)),
        );
        let Ok(authored) = reauthored;
        authored
    }
}

impl<P: crate::program::ProfilePayload> Node<P> {
    /// **The variable each slot reads**, in slot order, with the
    /// dimension it is read at: the address's ([`SlotId::dimension`]),
    /// and at [`SlotId::Bound`] the bound's own kind, as
    /// [`value_claim_reads`] reads it. That it is the value's too is
    /// [`Self::assertion_bound_fault`]'s to ask.
    pub(crate) fn slot_reads(&self, doc: &crate::Doc<P>) -> Vec<(SlotId, VarId, Dimension)> {
        if let Node::Assertion(crate::measure::Claim::Value { value, bound, .. }) = self {
            let [_, (bound, dim)] = value_claim_reads(doc, *value, *bound);
            return vec![(SlotId::Bound, bound, dim)];
        }
        self.rows()
            .into_iter()
            .map(|(slot, &var)| (slot, var, slot.expr_dimension()))
            .collect()
    }

    /// **The variable the expression no slot addresses reads**
    /// ([`payload_expr`]), with the dimension it is read at: a value
    /// claim's value at its variable's kind — or, where `doc` no longer
    /// holds it, at the bound's. `None` for a slot-only node.
    pub(crate) fn payload_read(&self, doc: &crate::Doc<P>) -> Option<(VarId, Dimension)> {
        let Node::Assertion(crate::measure::Claim::Value { value, bound, .. }) = self else {
            return None;
        };
        let [value, _] = value_claim_reads(doc, *value, *bound);
        Some(value)
    }
}

/// The dimension of the scalar `var` holds; `None` where `doc` does not
/// hold it, or it is no scalar.
fn scalar_dimension<P>(doc: &crate::Doc<P>, var: VarId) -> Option<Dimension> {
    doc.vars.get(&var)?.kind().dimension()
}

/// **What a value claim's bound takes** ([`crate::Doc::slot_dimension`]),
/// decided here alone: its value's dimension, or its own where the value
/// is no longer held.
///
/// [`SlotDimension::Unfixed`] where neither is held. A bound written
/// there is taken in its own dimension, and the two still cannot
/// disagree: no edit writes a claim's value, and a deleted variable's id
/// is never minted again, so the value stays unheld for as long as the
/// assertion lives.
pub(crate) fn bound_dimension<P>(doc: &crate::Doc<P>, value: VarId, bound: VarId) -> SlotDimension {
    scalar_dimension(doc, value)
        .or_else(|| scalar_dimension(doc, bound))
        .map_or(SlotDimension::Unfixed, SlotDimension::Is)
}

/// **A value claim's two reads**, its value then its bound, each at its
/// variable's own kind, so that a pair that disagrees is refused as one
/// ([`Node::assertion_bound_fault`]) and not as a misread variable; a
/// variable `doc` does not hold at what [`bound_dimension`] answers.
fn value_claim_reads<P>(
    doc: &crate::Doc<P>,
    value: VarId,
    bound: VarId,
) -> [(VarId, Dimension); 2] {
    let unheld = bound_dimension(doc, value, bound)
        .read_at()
        .unwrap_or(Dimension::Scalar);
    [value, bound].map(|var| (var, scalar_dimension(doc, var).unwrap_or(unheld)))
}

/// **The variables an assertion's claim evaluates**, each with the
/// dimension it is read at: a value claim's value and bound at their
/// variables' kinds, or, where `doc` no longer holds one, at the
/// other's; a clearance's bounds as lengths; and a least draft's angle.
/// The evaluator reads each with the measured values bound, since only an
/// assertion may read one.
pub(crate) fn claim_reads<P>(
    doc: &crate::Doc<P>,
    claim: &crate::measure::Claim,
) -> Vec<(VarId, Dimension)> {
    match claim {
        crate::measure::Claim::Value { value, bound, .. } => {
            value_claim_reads(doc, *value, *bound).to_vec()
        }
        crate::measure::Claim::Clearance { bounds, .. } => bounds
            .exprs()
            .into_iter()
            .map(|&var| (var, Dimension::Length))
            .collect(),
        crate::measure::Claim::Releases { .. } => Vec::new(),
        crate::measure::Claim::LeastDraft { angle, .. } => vec![(*angle, Dimension::Angle)],
    }
}

/// The construction doors, in either slot form: a node built from
/// authored formulas is what an edit carries, and the door lowers it.
impl<P, S: Slot> Node<P, S> {
    /// The [`StableName`]s this payload REFERENCES — an instance's
    /// interface crossings' `outer`s; a
    /// name read through a slot is a selection's
    /// ([`crate::VarDef::Select`]), not a payload's. Document data, never DAG
    /// edges ([`crate::Doc::upstream`] excludes them): the edit door checks at
    /// insertion that each one names a live node, and a later delete may
    /// strand it, which is NAMING-DESIGN N5's dangling-reference
    /// semantics with `Rebind` as the one repair.
    ///
    /// The single answer to "which payloads carry a name": every reader
    /// reads this rather than its own copy of the list. The negative
    /// half is [`name_free_node`], shared with the rewriting twin.
    ///
    /// **The list has TWO prose homes and no others**: this doc, beside
    /// the match that enforces it, and `REFERENCES.md` §0's `Carriers:`
    /// clause, which a reader without the code reads. A new carrier is
    /// therefore two edits. Every other site says what it DOES with the
    /// list and points here for what is in it, so a site that spells
    /// variant names is a third home to delete rather than maintain.
    ///
    /// The question is asked IN THIS DOCUMENT'S NAME SPACE, which is
    /// the space every reader of the answer reasons in — the insert
    /// door's liveness check, `Rebind`, DM7's strand walk through
    /// `Doc::name_carriers` (which `split`'s
    /// `PartNameReachesRemainder` precondition reads too), the insert
    /// census in `crate::resolve`. A reference a payload holds in
    /// ANOTHER document's id space is therefore not a name here: an
    /// instance's crossing `inner` is the one such reference, and the
    /// arm below is the ONE home for the reason it is out of scope
    /// rather than absent — every other site says "not a name of this
    /// document" and points here.
    pub fn payload_names(&self) -> Vec<&StableName> {
        match self {
            // An instance's interface record: each crossing's `outer`,
            // in record order.
            //
            // An `outer` is a REMAINDER name — it denotes a face in
            // THIS document, on a node this document can delete and
            // under a name this document can rebind — so it is a
            // payload name, and the same FOUR
            // doors reach it: the insert door's liveness check,
            // `DocEdit::Rebind`, DM7's strand report, and `split`'s
            // `PartNameReachesRemainder` precondition, which refuses
            // a cut that TAKES an instance whose record names a kept
            // node — a part cannot name the remainder.
            //
            // An `inner` is NOT listed, and the reason is the id space
            // it is spelled in: the PART's. Its `node` is a part-side
            // id, which this document may not hold or may hold as an
            // unrelated node, so the insert door's liveness check over
            // it would be a wrong check and `Rebind` a wrong repair.
            // Its life is the pinned product's, re-verified at every
            // evaluation ([`crate::eval::NodeErrorKind::CrossingUnverified`],
            // ASSEMBLY A4). That is what makes this list's "single
            // answer" claim TRUE BY SCOPE: it lists the names in THIS
            // document's name space, which is the space every reader
            // of it reasons in.
            Node::InstantiatePart { interface, .. } => interface
                .crossings
                .iter()
                .map(|crossing| {
                    let InterfaceCrossing::Mate { outer, .. } = crossing;
                    outer.as_ref()
                })
                .collect(),
            name_free_node!() => Vec::new(),
        }
    }

    /// **The nodes a payload's references are READ AT that are not
    /// also DAG inputs** — none of today's payloads has one.
    ///
    /// The insert door checks these are live exactly as it checks a
    /// payload name's head, and for the same reason: a never-existed
    /// id is a typo, and a later delete stranding one is N5's
    /// dangling case, refused at evaluation rather than at the edit.
    pub fn payload_read_sites(&self) -> Vec<RecipeNodeId> {
        match self {
            // EXHAUSTIVE, with no wildcard, so a new [`Node`] variant
            // is classified here or does not compile. The name-free
            // variants reference nothing that could have a read site
            // ([`name_free_node`]), and an instance's interface record
            // holds no node id at all ([`InterfaceCrossing::Mate`]
            // argues why): a crossing's `outer` is a payload name,
            // checked as one by the reading twin's list, and its
            // `inner` is spelled in the part's id space.
            name_free_node!() | Node::InstantiatePart { .. } => Vec::new(),
        }
    }

    /// The node ids [`Node::payload_names`] reaches: the heads whose
    /// existence the insert door checks.
    pub fn named_nodes(&self) -> Vec<RecipeNodeId> {
        self.payload_names().iter().map(|name| name.node).collect()
    }

    /// **Where name `reference` of the selection this node reads at
    /// `slot` sits, as a person reads it**: the node's own noun and the
    /// place — `("fillet", "edge 2")`, `("frame", "face")` — for a
    /// refusal that says a name that stopped resolving by where it sits
    /// rather than by its words. `None` for a seat that reads no
    /// selection.
    pub(crate) fn selection_slot(
        &self,
        slot: crate::OperandSlot,
        reference: usize,
    ) -> Option<(&'static str, String)> {
        use crate::OperandSlot as O;
        let owner = match (self, slot) {
            (Node::Fillet { .. }, O::Selection) => "fillet",
            (Node::Chamfer { .. }, O::Selection) => "chamfer",
            (Node::Shell { .. }, O::Open) => "shell",
            (Node::Draft { .. }, O::Walls) => "draft",
            (Node::Measure { .. }, O::Measured(..)) => "measure",
            (Node::Assertion(_), O::Cleared(..)) => "clearance",
            (Node::Assertion(_), O::Leaning) => "least draft",
            (node, O::Side { .. }) if node.bundle().is_some() => "constraint",
            _ => return None,
        };
        Some((owner, slot.selection_entry(reference)?))
    }

    /// **Whether this node is a space and nothing else** (the world, or
    /// a `new_space()`): it holds nothing, so nothing evaluates it.
    #[must_use]
    pub fn is_space(&self) -> bool {
        matches!(self, Node::World | Node::Space)
    }

    /// **Whether this node is a `new_space()`**: the one space a person
    /// authors. Not [`Self::is_space`], which holds of the world too.
    #[must_use]
    pub fn is_new_space(&self) -> bool {
        matches!(self, Node::Space)
    }

    /// Builds a [`Node::InstantiatePart`] with the EMPTY interface
    /// record, placed into `target` by `constraints`, which pin it
    /// there ([`crate::mate::pin::Placed::bundle`]). A mate reads poses
    /// off geometry and there is no part frame to read (FORK-S3M), so
    /// no constructor can pin an instance where its part's world is;
    /// the façade's "place part" writes the mates.
    pub fn instantiate_part(
        doc_ref: crate::ident::DocRef,
        target: impl Into<S::Read>,
        constraints: Vec<crate::mate::Constraint<S>>,
    ) -> Self {
        Self::instantiate_part_with(doc_ref, InterfaceRecord::default(), target, constraints)
    }

    /// Builds a [`Node::InstantiatePart`] carrying a SEAM record
    /// (ASM-R2b D-4): the split's door, since only a split knows what
    /// crossed its cut.
    pub fn instantiate_part_with(
        doc_ref: crate::ident::DocRef,
        interface: InterfaceRecord,
        target: impl Into<S::Read>,
        constraints: Vec<crate::mate::Constraint<S>>,
    ) -> Self {
        Node::InstantiatePart {
            doc_ref,
            interface,
            target: target.into(),
            constraints,
        }
    }
}

impl<P> Node<P, crate::Formula> {
    /// Builds a [`Node::Place`] copying `source` into `target` under
    /// `constraints`, the whole bundle: a value naming a mate of it
    /// names the mate's id as written, which the insert mints
    /// ([`crate::mate::pin::Placed::bundle`]).
    ///
    /// A placement reads its body through a source (VARIABLES VR4):
    /// `source`'s read is written as a source authored at the seat
    /// ([`crate::Operand::Source`]), which the door answers by the one rule
    /// every placement goes through — a body (a node, a port, an output's
    /// variable, a pick) mints an anonymous source for this placement, as
    /// a written `5 mm` mints a variable, and a source is shared. A member
    /// read `xs[k]` reads member `k` of a source of the family, so its
    /// index stays this placement's slot.
    pub fn place(
        source: impl Into<crate::BodyRead<crate::Formula>>,
        target: impl Into<crate::Operand>,
        constraints: Vec<crate::mate::Constraint<crate::Formula>>,
    ) -> Self {
        Node::Place {
            source: source.into().sourced(),
            target: target.into(),
            constraints,
        }
    }

    /// Builds a [`Node::Datum`] placed into `target` under `constraints`,
    /// the whole bundle, as [`Self::place`] builds a placement. A datum
    /// at its space's origin is [`crate::mate::pin::stand`]'s bundle; a
    /// mate names the datum's own frame, so it is written once the datum
    /// is.
    pub fn datum(
        target: impl Into<crate::Operand>,
        constraints: Vec<crate::mate::Constraint<crate::Formula>>,
    ) -> Self {
        Node::Datum {
            target: target.into(),
            constraints,
        }
    }

    /// A [`Node::Measure`] over `primitive`, each reference authored as
    /// the read it lowers to ([`crate::Operand`]: a body, or a sited name
    /// as the selection of it in the body it is read at).
    pub fn measure<R: Clone + Into<crate::Operand>>(
        primitive: &crate::measure::MeasurePrimitive<R>,
    ) -> Self {
        Node::Measure {
            primitive: primitive.map(|r| r.clone().into()),
        }
    }

    /// **An assertion that `clearance(a, b)` lies within `bounds`**, each
    /// seat authored as the read it lowers to: a body (all of its
    /// faces), or a sited face name as the selection of it.
    pub fn clearance(
        a: impl Into<crate::Operand>,
        b: impl Into<crate::Operand>,
        bounds: crate::measure::ClearanceBounds<crate::Formula>,
    ) -> Self {
        Node::Assertion(crate::measure::Claim::Clearance {
            a: a.into(),
            b: b.into(),
            bounds,
        })
    }

    /// **An assertion that the body `body` reads releases along `pull`**
    /// ([`crate::Claim::Releases`]).
    pub fn releases(
        body: impl Into<crate::BodyRead<crate::Formula>>,
        pull: impl Into<crate::pose::RoleRead<crate::Operand>>,
    ) -> Self {
        Node::Assertion(crate::measure::Claim::Releases {
            body: whole(body.into()),
            pull: pull.into(),
        })
    }

    /// **An assertion that `faces` of the body `target` reads lean from
    /// `pull` by at least `angle`** ([`crate::Claim::LeastDraft`]): the
    /// faces named, each name's first occurrence kept
    /// ([`crate::var::Select::canonical`]), or `None` for every face the
    /// body has.
    pub fn least_draft(
        target: impl Into<crate::BodyRead<crate::Formula>>,
        faces: Option<Vec<StableName>>,
        pull: impl Into<crate::pose::RoleRead<crate::Operand>>,
        angle: crate::Formula,
    ) -> Self {
        Node::Assertion(crate::measure::Claim::LeastDraft {
            faces: match faces {
                Some(names) => crate::Operand::select(
                    target,
                    crate::var::Select::canonical(crate::VarKind::Faces, names),
                ),
                None => whole(target.into()),
            },
            pull: pull.into(),
            angle,
        })
    }

    /// **The names this authored node's selection seats author**
    /// ([`crate::Operand::Select`]): what the edit door mints selections
    /// of, in seat order, each with the body it is read in.
    pub fn selected_names(&self) -> Vec<(&crate::BodyRead<crate::Formula>, &StableName)>
    where
        P: crate::program::SlotPayload<crate::Formula>,
    {
        let seats: Vec<&crate::Operand> = match self {
            Node::Fillet { selection, .. } | Node::Chamfer { selection, .. } => vec![selection],
            Node::Shell { open, .. } => {
                (open.opening().into_iter().map(|opening| &opening.faces)).collect()
            }
            Node::Draft { walls, .. } => vec![walls],
            Node::Measure { primitive } => primitive.refs(),
            Node::Assertion(crate::measure::Claim::Clearance { a, b, .. }) => vec![a, b],
            Node::Assertion(crate::measure::Claim::LeastDraft { faces, .. }) => vec![faces],
            // A drawn profile's traced faces.
            Node::Profile(p) | Node::Path(p) => {
                p.read_rows().into_iter().map(|(_, read)| read).collect()
            }
            Node::Extrude { .. }
            | Node::Revolve { .. }
            | Node::Tube { .. }
            | Node::HollowTube { .. }
            | Node::Import { .. }
            | Node::Loft { .. }
            | Node::Sweep { .. }
            | Node::Split { .. }
            | Node::Mirror { .. }
            | Node::Subtract { .. }
            | Node::Union { .. }
            | Node::Intersect { .. }
            | Node::Assemble { .. }
            | Node::World
            | Node::Space
            | Node::Place { .. }
            | Node::Datum { .. }
            | Node::InstantiatePart { .. }
            | Node::Assertion(
                crate::measure::Claim::Value { .. } | crate::measure::Claim::Releases { .. },
            ) => Vec::new(),
        };
        seats
            .into_iter()
            .flat_map(crate::Operand::selected_names)
            .collect()
    }

    /// Builds a [`Node::Fillet`] over the selection of `selection` in
    /// the body `target` reads, the names in their stored order (sorted,
    /// deduplicated, [`crate::var::Select::canonical`]), so a recipe's
    /// bits do not depend on the order a user clicked in. The door mints
    /// the selection.
    pub fn fillet(
        target: impl Into<crate::BodyRead<crate::Formula>>,
        radius: crate::Formula,
        selection: Vec<StableName>,
    ) -> Self {
        Node::Fillet {
            radius,
            selection: edges_of(target, selection),
        }
    }

    /// Builds a [`Node::Chamfer`] over the selection of `selection` in
    /// the body `target` reads, as [`Node::fillet`] does.
    pub fn chamfer(
        target: impl Into<crate::BodyRead<crate::Formula>>,
        distance: crate::Formula,
        selection: Vec<StableName>,
    ) -> Self {
        Node::Chamfer {
            distance,
            selection: edges_of(target, selection),
        }
    }

    /// Builds a [`Node::Shell`] of the body `target` reads: closed, or with
    /// the faces `open` names opened in its mode, in designation order with
    /// each name's first occurrence kept
    /// ([`crate::var::Select::canonical`]): the first designated face of a
    /// chart carries the rim's identity, so the order is authored data.
    pub fn shell(
        target: impl Into<crate::BodyRead<crate::Formula>>,
        thickness: crate::Formula,
        open: Option<topo::Opening<topo::OpenFaces<StableName>>>,
    ) -> Self {
        Node::Shell {
            thickness,
            open: crate::ShellOpen::authored(target, open),
        }
    }

    /// Builds a [`Node::Draft`] over the selection of `walls` in the body
    /// `target` reads, each name's first occurrence kept
    /// ([`crate::var::Select::canonical`]).
    pub fn draft(
        target: impl Into<crate::BodyRead<crate::Formula>>,
        walls: Vec<StableName>,
        neutral: impl Into<crate::pose::RoleRead<crate::Operand>>,
        pull: impl Into<crate::pose::RoleRead<crate::Operand>>,
        angle: crate::Formula,
    ) -> Self {
        Node::Draft {
            walls: crate::Operand::select(
                target,
                crate::var::Select::canonical(crate::VarKind::Faces, walls),
            ),
            neutral: neutral.into(),
            pull: pull.into(),
            angle,
        }
    }

    /// Builds a [`Node::Mirror`]: the body `body` reads, reflected across
    /// the plane `plane` reads. A symmetric part is the union of a body
    /// and its mirror across one of its own faces.
    pub fn mirror(
        body: impl Into<crate::Operand>,
        plane: impl Into<crate::pose::RoleRead<crate::Operand>>,
    ) -> Self {
        Node::Mirror {
            body: body.into().into(),
            plane: plane.into(),
        }
    }
}

/// The body `body` reads, as an operand: itself for a plain read, and a
/// source for one member of a family.
fn whole(body: crate::BodyRead<crate::Formula>) -> crate::Operand {
    if body.is_indexed() {
        crate::Operand::source(body)
    } else {
        body.read
    }
}

/// The `Edges` selection of `names` in the body `target` reads, in
/// stored order.
fn edges_of(
    target: impl Into<crate::BodyRead<crate::Formula>>,
    names: Vec<StableName>,
) -> crate::Operand {
    crate::Operand::select(
        target,
        crate::var::Select::canonical(crate::VarKind::Edges, names),
    )
}

/// **What a node holds beside its reads and its expressions**
/// ([`Node::own_exprs`]), as [`Node::beside`] says it.
struct Beside<'a, P, S: Slot> {
    /// A profile's or a path's program.
    program: Option<&'a P>,
    /// A placement's bundle.
    constraints: &'a [crate::mate::Constraint<S>],
    /// A loft's sections, by their ids.
    sections: Vec<SectionId>,
    /// The struts of a loft's match, by their ids. Where each ends is read
    /// off the node's own equality, a fraction being an expression.
    struts: Vec<StrutId>,
    /// An import's file, by its id: an id is given to one file and to no
    /// other.
    file: Option<crate::FileId>,
}

impl<P, S: Slot> Node<P, S> {
    /// What the node holds beside its reads and its expressions. Every kind and
    /// every field is named, so that one added compiles only once it is
    /// said here whether it is such a thing.
    fn beside(&self) -> Beside<'_, P, S> {
        let nothing = Beside {
            program: None,
            constraints: &[],
            sections: Vec::new(),
            struts: Vec::new(),
            file: None,
        };
        match self {
            Node::Profile(program) | Node::Path(program) => Beside {
                program: Some(program),
                ..nothing
            },
            Node::Place {
                source: _,
                target: _,
                constraints,
            }
            | Node::Datum {
                target: _,
                constraints,
            }
            | Node::InstantiatePart {
                doc_ref: _,
                interface: _,
                target: _,
                constraints,
            } => Beside {
                constraints,
                ..nothing
            },
            Node::Loft {
                first: _,
                first_id: _,
                then: _,
                matching: _,
                v_degree: _,
            } => Beside {
                sections: (self.loft_section_ids().into_iter().flatten().flatten()).collect(),
                struts: (self.loft_strut_ids().into_iter().flatten().flatten()).collect(),
                ..nothing
            },
            Node::Import {
                file: _,
                uncertainty: _,
                id,
            } => Beside {
                file: *id,
                ..nothing
            },
            Node::Extrude {
                profile: _,
                distance: _,
                slide: _,
            }
            | Node::Revolve {
                profile: _,
                axis: _,
                angle: _,
            }
            | Node::Tube {
                major_radius: _,
                window: _,
                minor_radius: _,
            }
            | Node::HollowTube {
                major_radius: _,
                window: _,
                minor_radius: _,
                wall: _,
            }
            | Node::Sweep {
                section: _,
                motion: _,
            }
            | Node::Fillet {
                radius: _,
                selection: _,
            }
            | Node::Chamfer {
                distance: _,
                selection: _,
            }
            | Node::Shell {
                thickness: _,
                open: _,
            }
            | Node::Draft {
                walls: _,
                neutral: _,
                pull: _,
                angle: _,
            }
            | Node::Split { target: _, tool: _ }
            | Node::Mirror { body: _, plane: _ }
            | Node::Union { members: _ }
            | Node::Intersect { members: _ }
            | Node::Assemble { members: _ }
            | Node::Subtract { from: _, tool: _ }
            | Node::World
            | Node::Space
            | Node::Measure { primitive: _ }
            | Node::Assertion(_) => nothing,
        }
    }
}

impl<P: crate::program::ProfilePayload> Node<P> {
    /// **Every id minted for something the node holds**: its constraints',
    /// its sections', its struts', its file's and its program's steps'.
    pub(crate) fn mints(&self) -> Vec<crate::mint::Minted> {
        use crate::mint::Minted;
        let Beside {
            program,
            constraints,
            sections,
            struts,
            file,
        } = self.beside();
        (constraints.iter().map(|c| Minted::Constraint(c.id)))
            .chain(sections.into_iter().map(Minted::Section))
            .chain(struts.into_iter().map(Minted::Strut))
            .chain(file.map(Minted::File))
            .chain(
                (program
                    .and_then(P::step_ids)
                    .into_iter()
                    .flatten()
                    .flatten())
                .map(|&step| Minted::Step(step)),
            )
            .collect()
    }
}

impl<P, S> Node<P, S>
where
    P: PartialEq + crate::program::SlotPayload<S>,
    S: Slot,
{
    /// Bit-semantic payload equality (spec D7's comparison substrate):
    /// `PartialEq` for structure plus BIT comparison of every slot
    /// expression's float literals — `0.0` vs `-0.0` differ here. The
    /// opaque profile payload `P` is compared by its own `PartialEq`
    /// (its float semantics are PR 2's contract when `P` is
    /// instantiated).
    pub fn bit_eq(&self, other: &Self) -> bool {
        if self != other {
            return false;
        }
        // That compares floats by their value, so what holds one is compared
        // again by its bits: otherwise a `0.0` and a `-0.0` would be one
        // node to every D7 comparator.
        let Beside {
            // By its own equality, above.
            program: _,
            constraints,
            // Ids.
            sections: _,
            struts: _,
            file: _,
        } = self.beside();
        let theirs = other.beside().constraints;
        // Equal nodes hold as many expressions, in one order.
        let exprs = (self.own_exprs().into_iter()).zip(other.own_exprs());
        constraints.len() == theirs.len()
            && (constraints.iter().zip(theirs)).all(|(a, b)| a.bit_eq(b))
            && exprs.into_iter().all(|(a, b)| a.bit_eq(b))
    }
}

/// **A bundle's pose reads**, each at its seat
/// ([`crate::OperandSlot::Side`], [`crate::OperandSlot::Along`],
/// [`crate::OperandSlot::About`]), in bundle order, a mate's `on` before
/// its `to`.
fn side_rows<S: Slot>(
    constraints: &[crate::mate::Constraint<S>],
) -> Vec<(crate::OperandSlot, S::Read)>
where
    S::Read: Clone,
{
    constraints
        .iter()
        .flat_map(crate::mate::Constraint::reads)
        .map(|(seat, read)| (seat, read.clone()))
        .collect()
}

/// [`side_rows`], writable, in the same order.
fn side_rows_mut<S: Slot>(
    constraints: &mut [crate::mate::Constraint<S>],
) -> Vec<(crate::OperandSlot, &mut S::Read)> {
    let mut out = Vec::new();
    for c in constraints {
        let id = c.id;
        let seat = |side| crate::OperandSlot::Side {
            constraint: id,
            side,
        };
        match &mut c.kind {
            crate::mate::ConstraintKind::Mate(crate::mate::Mate { on, to, .. }) => {
                out.push((seat(crate::mate::MateSide::On), &mut on.read));
                out.push((seat(crate::mate::MateSide::To), &mut to.read));
            }
            crate::mate::ConstraintKind::Value(value) => {
                let at = value.coord.seat(id);
                if let Some(read) = value.coord.read_mut() {
                    out.push((at, &mut read.read));
                }
            }
        }
    }
    out
}

/// **A bundle in another slot form**: each constraint's face reads by
/// `read`, at its seat, and its offsets' steps by `f`, its id kept.
fn map_constraints<S: Slot, S2: Slot, E>(
    constraints: &[crate::mate::Constraint<S>],
    f: &mut impl FnMut(&S) -> Result<S2, E>,
    read: &mut impl FnMut(crate::OperandSlot, &S::Read) -> Result<S2::Read, E>,
) -> Result<Vec<crate::mate::Constraint<S2>>, E> {
    constraints
        .iter()
        .map(|c| c.try_map(&mut *read, f))
        .collect()
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod bits {
    use crate::test_support::len;
    use crate::{
        BodyRead, Coord, LoopProgram, Node, Operand, Placed, ProfileDoc, ProfileProgram,
        RecipeNodeId, TargetAxis,
    };
    use geom_core::Tol;

    /// **Every expression of a node's own, turned to the other zero alone,
    /// makes another node of it**, for kinds of node that hold one each
    /// way, and no two of a node's have one address.
    #[test]
    fn each_number_of_each_kind_of_node_is_compared_by_its_bits() {
        use crate::{
            AssertionRelation, AuthoredNode, Axis3, Claim, LoftSection, ProgramStep, ProgramTarget,
            StationMove, TubeWindow, VarId,
        };
        let zero = || len(0.0);
        let read = || Operand::Var(VarId::WORLD);
        let section = |station| LoftSection {
            profile: read(),
            station,
            id: None,
        };
        let slide = || StationMove::Slide {
            along: Axis3::Z,
            by: zero(),
        };
        let strut = crate::LoftStrut {
            ends: vec![crate::LoftStrutEnd::Along {
                piece: crate::DrawnPiece {
                    step: crate::StepId::new(0, 1),
                    role: crate::PieceRole::Leg,
                    member: Vec::new(),
                },
                fraction: zero(),
            }],
            id: None,
        };
        let program = || ProfileProgram {
            loops: vec![
                LoopProgram::Chain(vec![
                    ProgramStep::Start([zero(), zero()]),
                    ProgramStep::Line(zero()),
                    ProgramStep::LineTo(ProgramTarget::Point([zero(), zero()])),
                    ProgramStep::Turn(zero()),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ])
                .into(),
                LoopProgram::Circle {
                    centre: [zero(), zero()],
                    radius: zero(),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        };
        let doc = ProfileDoc::empty_derived("r-delta-bits", Tol::witness());
        let values = || {
            let by = vec![
                (Coord::slide(TargetAxis::X), zero()),
                (Coord::slide(TargetAxis::Y), zero()),
                (Coord::SPIN, zero()),
            ];
            Placed::of(&doc, Vec::new(), by).bundle()
        };
        let clearance = |bounds| {
            Node::Assertion(Claim::Clearance {
                a: read(),
                b: read(),
                bounds,
            })
        };
        let value = |value: f64| {
            Node::Assertion(Claim::Value {
                value: len(value),
                bound: zero(),
                relation: AssertionRelation::AtMost,
            })
        };
        let nodes: Vec<(&str, usize, AuthoredNode)> = vec![
            ("profile", 9, Node::Profile(program())),
            ("path", 9, Node::Path(program())),
            (
                "tube",
                5,
                Node::HollowTube {
                    major_radius: zero(),
                    minor_radius: zero(),
                    window: TubeWindow::Arc {
                        t0: zero(),
                        t1: zero(),
                    },
                    wall: zero(),
                },
            ),
            (
                "loft",
                5,
                Node::Loft {
                    first: read(),
                    first_id: None,
                    then: vec![section(vec![slide(), slide()]), section(vec![slide()])],
                    matching: crate::LoftMatch::Struts(vec![strut]),
                    v_degree: zero(),
                },
            ),
            (
                "indexed place",
                // Its two indices, then a value for each of six freedoms.
                8,
                Node::place(
                    BodyRead::indexed(RecipeNodeId::WORLD, vec![zero(), zero()]),
                    read(),
                    values(),
                ),
            ),
            ("datum", 6, Node::datum(read(), values())),
            ("value", 1, value(0.0)),
            (
                "band",
                2,
                clearance(crate::ClearanceBounds::Within {
                    lo: zero(),
                    hi: zero(),
                }),
            ),
        ];
        for (kind, count, node) in &nodes {
            let slots = node.own_slots();
            let unlike: std::collections::BTreeSet<_> =
                slots.iter().map(|slot| format!("{slot:?}")).collect();
            assert_eq!((slots.len(), unlike.len()), (*count, *count), "{kind}");
            assert!(node.bit_eq(&node.clone()), "{kind}");
            for slot in slots {
                let mut other = node.clone();
                *other.expr_mut(slot).expect("its own slot") = len(-0.0);
                assert!(!node.bit_eq(&other), "{kind}: {slot:?}");
                assert!(!other.bit_eq(node), "{kind}: {slot:?}, turned about");
            }
        }
        // What is claimed about has no slot.
        assert_eq!(value(0.0), value(-0.0), "the premise, by value");
        assert!(!value(0.0).bit_eq(&value(-0.0)));
    }
}

#[cfg(test)]
mod station_labels {
    use super::{Axis3, LoftSection, StationMove, station_label};

    fn slide(along: Axis3) -> StationMove<()> {
        StationMove::Slide { along, by: () }
    }

    fn spin(about: Axis3) -> StationMove<()> {
        StationMove::Spin { about, by: () }
    }

    fn labels(stations: Vec<Vec<StationMove<()>>>) -> Vec<String> {
        let then: Vec<LoftSection<(), ()>> = stations
            .into_iter()
            .map(|station| LoftSection {
                profile: (),
                station,
                id: None,
            })
            .collect();
        then.iter()
            .enumerate()
            .flat_map(|(k, section)| (0..section.station.len()).map(move |step| (k + 1, step)))
            .filter_map(|(section, step)| station_label(&then, section, step))
            .collect()
    }

    /// Two sections: the slide along the normal is the height, whatever
    /// moves stay in the section's plane. Red if the section is named
    /// where there is one, or a slide in the plane is called a height.
    #[test]
    fn one_later_sections_slide_along_z_is_the_height() {
        assert_eq!(labels(vec![vec![slide(Axis3::Z)]]), ["height"]);
        assert_eq!(
            labels(vec![vec![slide(Axis3::X), slide(Axis3::Z), spin(Axis3::Z)]]),
            ["slide along x", "height", "spin about z"]
        );
    }

    /// More sections: each row names its section, counted from the
    /// first. Red on two rows of one name.
    #[test]
    fn a_row_names_its_section_where_there_are_several() {
        assert_eq!(
            labels(vec![vec![slide(Axis3::Z)], vec![slide(Axis3::Z)]]),
            ["section 2 height", "section 3 height"]
        );
    }

    /// A slide along `z` in a station that a spin tips is no height, and
    /// two moves of one name are told apart by their places.
    #[test]
    fn a_tipped_station_has_no_height_and_twins_say_their_place() {
        assert_eq!(
            labels(vec![vec![slide(Axis3::Z), spin(Axis3::X)]]),
            ["slide along z", "spin about x"]
        );
        assert_eq!(
            labels(vec![vec![slide(Axis3::Z), slide(Axis3::Z)]]),
            ["height, move 1", "height, move 2"]
        );
    }
}
