//! The selector surface: structural patterns, geometric predicates,
//! and the vocabulary both are written in.
//!
//! # What crosses, and what stays behind
//!
//! Everything here is a VALUE built in Python and evaluated in Rust:
//! a [`Selector`] is role-path shape, a [`GeomPred`] is a geometric
//! atom, and `Evaluation.select` / `Evaluation.select_where` hand both
//! to `pncad::select`'s own materializers. No geometry is interrogated
//! on the Python side, and no second matcher exists to drift.
//!
//! The names that come back are the SAME opaque texts the whole-body
//! materializers answer with (`doc::name_text`) — the one alphabet
//! `Node.fillet` reads. The rule that keeps: narrowing
//! a set happens through these doors, never by reading inside a name.
//!
//! # The exact/decided split survives the crossing
//!
//! `GeomPred`'s Rust docs split the atoms into EXACT (tag reads —
//! total, no funnel, cannot refuse), DECIDED (the offsets, a
//! funnel site whose in-band candidates REFUSE) and KEPT (`edge_turn`,
//! `pncad::topo::query`'s module docs). The split crosses as
//! TYPED structure, not as a boolean: a decided in-band margin raises
//! `SelectRefusal` with `reason="in_band"`, a tied name whose
//! candidates disagree raises `reason="tied_disagrees"` — exactly the
//! honesty obligations `editor_core::names::SelectRefusal` documents,
//! never a silent include or drop.

use pyo3::prelude::*;
use pyo3::types::PyString;

use crate::errors::{ErrorClass, dimension_tag};
use crate::py::doc::{NodeId, Var, name_from_text, name_text};
use crate::py::expr::{Formula, lower_fault_err};
use crate::py::step::Piece;
use crate::py::typed_err;
use crate::tags::select_refusal_tag;
use pncad::prelude::SurfaceKind as KSurfaceKind;
use pncad::select as s;

// ---------------------------------------------------------------
// The enum vocabulary: fieldless mirrors of the kernel's own enums,
// crossing one-way (Python constructs, Rust evaluates). Each mirror
// has a match in `growth_tripwire` (end of file) over the KERNEL
// enum, EXHAUSTIVE with no wildcard arm, so a kernel variant this
// file does not know stops the build instead of silently not
// crossing.
// ---------------------------------------------------------------

/// Which entity kind a name denotes.
///
/// These four member names are a second Python-visible spelling of
/// this vocabulary, beside `crate::tags::entity_id_tag`'s words (a
/// census subject); this one reaches Python as an IDENTIFIER, with no literal for a
/// word census to read — what holds it is `tests/test_stubs.py`,
/// which compares this class's attributes against `pncad.pyi`'s
/// `Final` members name for name, in both directions. What no
/// instrument holds is the capitalisation between the two spellings.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::EntityKind` variant of the same name"
)]
pub(crate) enum EntityKind {
    Body,
    Face,
    Edge,
    Vertex,
}

impl EntityKind {
    fn to_kernel(self) -> s::EntityKind {
        match self {
            Self::Body => s::EntityKind::Body,
            Self::Face => s::EntityKind::Face,
            Self::Edge => s::EntityKind::Edge,
            Self::Vertex => s::EntityKind::Vertex,
        }
    }
}

/// Crossing helper: the kernel kind as the Python mirror.
///
/// Exhaustive over the KERNEL enum with no wildcard arm, so a kernel
/// kind this file does not mirror stops the build — the direction the
/// tripwire module at the foot of this file asserts for every other
/// mirrored enum, and which this one asserts by being called.
pub(crate) fn entity_kind(kind: s::EntityKind) -> EntityKind {
    match kind {
        s::EntityKind::Body => EntityKind::Body,
        s::EntityKind::Face => EntityKind::Face,
        s::EntityKind::Edge => EntityKind::Edge,
        s::EntityKind::Vertex => EntityKind::Vertex,
    }
}

/// Which role-segment variant a [`SegPat`] names — the fieldless
/// mirror of the role vocabulary, one tag per op-minted role.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::SegTag` variant of the same name"
)]
pub(crate) enum SegTag {
    // Shared
    OutputBody,
    From,
    // Extrude
    Cap,
    Lateral,
    RimEdge,
    LateralEdge,
    CapVertex,
    // Loft
    LoftWall,
    LoftSeam,
    LoftSectionEdge,
    LoftSectionVertex,
    AtStrut,
    Between,
    AtFacing,
    SubArc,
    SubArcJoint,
    Turn,
    // Path sweep
    Leg,
    LegJoint,
    // Revolve
    Band,
    BandRim,
    Meridian,
    MeridianVertex,
    RevolveCap,
    Pole,
    AxisEdge,
    // Boolean
    Seam,
    Crossing,
    EdgeCrossing,
    Merged,
    Fragment,
    // Split
    SplitBody,
    SectionFace,
    SectionEdge,
    SplitFragment,
    CrossingVertex,
    OnToolVertex,
    // Fillet
    BlendFace,
    CornerFace,
    TrimEdge,
    FootVertex,
    EndArc,
    Mitre,
    TurnFoot,
    BandFace,
    BandTrim,
    BandFoot,
    BandCross,
    BandCut,
    BandSection,
    BandSlit,
    // Shell
    Inner,
    Rim,
    HoleRim,
    // Repetition
    Member,
    // Blend, appended
    HostFoot,
    // Any op, appended
    ConventionalVertex,
    OfPart,
    // Shell, appended
    RimStrip,
    RimCrossing,
    WallEnd,
}

impl SegTag {
    fn to_kernel(self) -> s::SegTag {
        match self {
            Self::OutputBody => s::SegTag::OutputBody,
            Self::From => s::SegTag::From,
            Self::Cap => s::SegTag::Cap,
            Self::Lateral => s::SegTag::Lateral,
            Self::RimEdge => s::SegTag::RimEdge,
            Self::LateralEdge => s::SegTag::LateralEdge,
            Self::CapVertex => s::SegTag::CapVertex,
            Self::LoftWall => s::SegTag::LoftWall,
            Self::LoftSeam => s::SegTag::LoftSeam,
            Self::LoftSectionEdge => s::SegTag::LoftSectionEdge,
            Self::LoftSectionVertex => s::SegTag::LoftSectionVertex,
            Self::AtStrut => s::SegTag::AtStrut,
            Self::Between => s::SegTag::Between,
            Self::AtFacing => s::SegTag::AtFacing,
            Self::SubArc => s::SegTag::SubArc,
            Self::SubArcJoint => s::SegTag::SubArcJoint,
            Self::Turn => s::SegTag::Turn,
            Self::Leg => s::SegTag::Leg,
            Self::LegJoint => s::SegTag::LegJoint,
            Self::Band => s::SegTag::Band,
            Self::BandRim => s::SegTag::BandRim,
            Self::Meridian => s::SegTag::Meridian,
            Self::MeridianVertex => s::SegTag::MeridianVertex,
            Self::RevolveCap => s::SegTag::RevolveCap,
            Self::Pole => s::SegTag::Pole,
            Self::AxisEdge => s::SegTag::AxisEdge,
            Self::Seam => s::SegTag::Seam,
            Self::Crossing => s::SegTag::Crossing,
            Self::EdgeCrossing => s::SegTag::EdgeCrossing,
            Self::Merged => s::SegTag::Merged,
            Self::Fragment => s::SegTag::Fragment,
            Self::SplitBody => s::SegTag::SplitBody,
            Self::SectionFace => s::SegTag::SectionFace,
            Self::SectionEdge => s::SegTag::SectionEdge,
            Self::SplitFragment => s::SegTag::SplitFragment,
            Self::CrossingVertex => s::SegTag::CrossingVertex,
            Self::OnToolVertex => s::SegTag::OnToolVertex,
            Self::BlendFace => s::SegTag::BlendFace,
            Self::CornerFace => s::SegTag::CornerFace,
            Self::TrimEdge => s::SegTag::TrimEdge,
            Self::FootVertex => s::SegTag::FootVertex,
            Self::EndArc => s::SegTag::EndArc,
            Self::Mitre => s::SegTag::Mitre,
            Self::TurnFoot => s::SegTag::TurnFoot,
            Self::BandSection => s::SegTag::BandSection,
            Self::HostFoot => s::SegTag::HostFoot,
            Self::BandFace => s::SegTag::BandFace,
            Self::BandTrim => s::SegTag::BandTrim,
            Self::BandFoot => s::SegTag::BandFoot,
            Self::BandCross => s::SegTag::BandCross,
            Self::BandCut => s::SegTag::BandCut,
            Self::BandSlit => s::SegTag::BandSlit,
            Self::Inner => s::SegTag::Inner,
            Self::Rim => s::SegTag::Rim,
            Self::HoleRim => s::SegTag::HoleRim,
            Self::Member => s::SegTag::Member,
            Self::ConventionalVertex => s::SegTag::ConventionalVertex,
            Self::OfPart => s::SegTag::OfPart,
            Self::RimStrip => s::SegTag::RimStrip,
            Self::RimCrossing => s::SegTag::RimCrossing,
            Self::WallEnd => s::SegTag::WallEnd,
        }
    }
}

/// The op group a role segment belongs to (`SegPat.group`'s argument).
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::OpGroup` variant of the same name"
)]
pub(crate) enum OpGroup {
    Shared,
    Extrude,
    Revolve,
    Boolean,
    Split,
    Fillet,
    Repetition,
    Shell,
}

impl OpGroup {
    fn to_kernel(self) -> s::OpGroup {
        match self {
            Self::Shared => s::OpGroup::Shared,
            Self::Extrude => s::OpGroup::Extrude,
            Self::Revolve => s::OpGroup::Revolve,
            Self::Boolean => s::OpGroup::Boolean,
            Self::Split => s::OpGroup::Split,
            Self::Fillet => s::OpGroup::Fillet,
            Self::Shell => s::OpGroup::Shell,
            Self::Repetition => s::OpGroup::Repetition,
        }
    }
}

/// Which end of the sweep vector a cap face closes (`SegPat.side`'s
/// extrude spelling).
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::CapEnd` variant of the same name"
)]
pub(crate) enum CapEnd {
    End,
    Start,
}

/// A revolve meridian end.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::MeridianEnd` variant of the same name"
)]
pub(crate) enum MeridianEnd {
    Start,
    End,
    Seam,
}

impl MeridianEnd {
    /// The kernel end this mirrors.
    ///
    /// ONE mapping, two callers: the side vocabulary a selector
    /// pattern takes, and the end [`meridian_vertex`] mints a name at.
    /// A second copy would be a second answer to "which end is Seam".
    fn to_kernel(self) -> s::MeridianEnd {
        match self {
            Self::Start => s::MeridianEnd::Start,
            Self::End => s::MeridianEnd::End,
            Self::Seam => s::MeridianEnd::Seam,
        }
    }
}

/// Which support of a rim blend.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::RimSupport` variant of the same name"
)]
pub(crate) enum RimSupport {
    Host,
    Mate,
}

/// The end/side argument `SegPat.side` accepts: any one of the three
/// closed side vocabularies, exactly as Rust's `side(impl Into<Side>)`
/// accepts them. The union is the BOUNDARY's typed extraction, not a
/// Python-side `isinstance` ladder — the same overloading Rust spells
/// with `From` impls.
#[derive(FromPyObject)]
pub(crate) enum SideArg {
    /// `CapEnd`.
    Cap(CapEnd),
    /// `MeridianEnd`.
    Meridian(MeridianEnd),
    /// `RimSupport`.
    Rim(RimSupport),
}

impl SideArg {
    fn to_kernel(&self) -> s::Side {
        match self {
            Self::Cap(CapEnd::End) => s::Side::Cap(s::CapEnd::End),
            Self::Cap(CapEnd::Start) => s::Side::Cap(s::CapEnd::Start),
            Self::Meridian(end) => s::Side::Meridian(end.to_kernel()),
            Self::Rim(RimSupport::Host) => s::Side::Rim(s::RimSupport::Host),
            Self::Rim(RimSupport::Mate) => s::Side::Rim(s::RimSupport::Mate),
        }
    }
}

/// Which curve variant an edge's certified carrier is — the EXACT
/// atom `GeomPred.curve_kind` matches on.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `geom::CurveKind` variant of the same name"
)]
pub(crate) enum CurveKind {
    Line,
    Circle,
    Ellipse,
    Spiric,
    Nurbs,
}

impl CurveKind {
    fn to_kernel(self) -> s::CurveKind {
        match self {
            Self::Line => s::CurveKind::Line,
            Self::Circle => s::CurveKind::Circle,
            Self::Ellipse => s::CurveKind::Ellipse,
            Self::Spiric => s::CurveKind::Spiric,
            Self::Nurbs => s::CurveKind::Nurbs,
        }
    }
}

/// Which surface variant a face is — `GeomPred.surface_kind` and both
/// sides of `GeomPred.adjacent_kinds` match on it.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `geom::SurfaceKind` variant of the same name"
)]
pub(crate) enum SurfaceKind {
    Plane,
    Cylinder,
    EllipticCylinder,
    Cone,
    Sphere,
    Spheroid,
    Torus,
    Spindle,
    Nurbs,
    Approx,
}

/// Crossing helper: the kernel kind as the Python mirror.
///
/// Exhaustive over the KERNEL enum with no wildcard arm, so a kernel
/// kind this file does not mirror stops the build — the direction the
/// tripwire module at the foot of this file asserts for every other
/// mirrored enum, and which this one asserts by being called, exactly
/// as [`entity_kind`] does.
pub(crate) fn surface_kind(kind: KSurfaceKind) -> SurfaceKind {
    match kind {
        KSurfaceKind::Plane => SurfaceKind::Plane,
        KSurfaceKind::Cylinder => SurfaceKind::Cylinder,
        KSurfaceKind::Cone => SurfaceKind::Cone,
        KSurfaceKind::Sphere => SurfaceKind::Sphere,
        KSurfaceKind::EllipticCylinder => SurfaceKind::EllipticCylinder,
        KSurfaceKind::Spheroid => SurfaceKind::Spheroid,
        KSurfaceKind::Torus => SurfaceKind::Torus,
        KSurfaceKind::Spindle => SurfaceKind::Spindle,
        KSurfaceKind::Nurbs => SurfaceKind::Nurbs,
        KSurfaceKind::Approx => SurfaceKind::Approx,
    }
}

impl SurfaceKind {
    fn to_kernel(self) -> KSurfaceKind {
        match self {
            Self::Plane => KSurfaceKind::Plane,
            Self::Cylinder => KSurfaceKind::Cylinder,
            Self::Cone => KSurfaceKind::Cone,
            Self::Sphere => KSurfaceKind::Sphere,
            Self::EllipticCylinder => KSurfaceKind::EllipticCylinder,
            Self::Spheroid => KSurfaceKind::Spheroid,
            Self::Torus => KSurfaceKind::Torus,
            Self::Spindle => KSurfaceKind::Spindle,
            Self::Nurbs => KSurfaceKind::Nurbs,
            Self::Approx => KSurfaceKind::Approx,
        }
    }
}

/// The comparison `GeomPred.min_offset` and `GeomPred.max_offset` make:
/// the SIGN trilean
/// (within the ε-band / definitely greater / definitely less), never a
/// bare float equality. A candidate whose margin lands INSIDE the band
/// answers neither strict arm and REFUSES (`SelectRefusal`,
/// `reason="in_band"`).
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::Cmp` variant of the same name"
)]
pub(crate) enum Cmp {
    Approx,
    Greater,
    Less,
}

impl Cmp {
    fn to_kernel(self) -> s::Cmp {
        match self {
            Self::Approx => s::Cmp::Approx,
            Self::Greater => s::Cmp::Greater,
            Self::Less => s::Cmp::Less,
        }
    }
}

/// How a face leans against `GeomPred.face_lean`'s pull, by the normal
/// pointing out of the material: every face it reads is exactly one of
/// these.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `editor_core::Lean` variant of the same name"
)]
pub(crate) enum Lean {
    With,
    Against,
    Parallel,
    Both,
}

impl Lean {
    fn to_kernel(self) -> s::Lean {
        match self {
            Self::With => s::Lean::With,
            Self::Against => s::Lean::Against,
            Self::Parallel => s::Lean::Parallel,
            Self::Both => s::Lean::Both,
        }
    }
}

/// Which way an edge turns, by the angle its material fills there:
/// `GeomPred.edge_turn` matches on it.
#[pyclass(eq, eq_int, frozen, hash, module = "pncad", from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[allow(
    missing_docs,
    reason = "each variant mirrors the documented `topo::EdgeTurn` variant of the same name"
)]
pub(crate) enum EdgeTurn {
    Convex,
    Smooth,
    Concave,
}

impl EdgeTurn {
    fn to_kernel(self) -> s::EdgeTurn {
        match self {
            Self::Convex => s::EdgeTurn::Convex,
            Self::Smooth => s::EdgeTurn::Smooth,
            Self::Concave => s::EdgeTurn::Concave,
        }
    }
}

/// A set-of-kinds argument: one kind, or a list of them. Mirrors the
/// Rust pair `CurveKindSet::just` / `CurveKindSet::of` as one door —
/// the SET semantics is the kernel's (an empty list matches nothing).
#[derive(FromPyObject)]
pub(crate) enum CurveKinds {
    /// The singleton set — the common case.
    One(CurveKind),
    /// The set of exactly these kinds.
    Many(Vec<CurveKind>),
}

impl CurveKinds {
    fn to_kernel(&self) -> s::CurveKindSet {
        match self {
            Self::One(k) => s::CurveKindSet::just(k.to_kernel()),
            Self::Many(ks) => s::CurveKindSet::of(ks.iter().map(|k| k.to_kernel())),
        }
    }
}

/// [`CurveKinds`]'s face-side twin.
#[derive(FromPyObject)]
pub(crate) enum SurfaceKinds {
    /// The singleton set — the common case.
    One(SurfaceKind),
    /// The set of exactly these kinds.
    Many(Vec<SurfaceKind>),
}

impl SurfaceKinds {
    fn to_kernel(&self) -> s::SurfaceKindSet {
        match self {
            Self::One(k) => s::SurfaceKindSet::just(k.to_kernel()),
            Self::Many(ks) => s::SurfaceKindSet::of(ks.iter().map(|k| k.to_kernel())),
        }
    }
}

/// A set-of-leans argument: one lean, or a list of them, as
/// [`CurveKinds`] takes kinds.
#[derive(FromPyObject)]
pub(crate) enum Leans {
    /// The set of one lean.
    One(Lean),
    /// The set of exactly these leans.
    Many(Vec<Lean>),
}

impl Leans {
    fn to_kernel(&self) -> s::LeanSet {
        match self {
            Self::One(k) => s::LeanSet::just(k.to_kernel()),
            Self::Many(ks) => s::LeanSet::of(ks.iter().map(|k| k.to_kernel())),
        }
    }
}

/// A set-of-turns argument: one turn, or a list of them, as
/// [`CurveKinds`] takes kinds.
#[derive(FromPyObject)]
pub(crate) enum EdgeTurns {
    /// The set of one turn.
    One(EdgeTurn),
    /// The set of exactly these turns.
    Many(Vec<EdgeTurn>),
}

impl EdgeTurns {
    fn to_kernel(&self) -> s::EdgeTurnSet {
        match self {
            Self::One(k) => s::EdgeTurnSet::just(k.to_kernel()),
            Self::Many(ks) => s::EdgeTurnSet::of(ks.iter().map(|k| k.to_kernel())),
        }
    }
}

// ---------------------------------------------------------------
// The structural pattern classes. Each wraps the kernel value and the
// builder verbs return NEW frozen values (Rust's consuming builders,
// crossed as Python's immutable ones). Matching happens in Rust —
// `matches` parses the opaque name text at the boundary and asks the
// kernel's own matcher, so no second matcher exists to drift.
// ---------------------------------------------------------------

/// A pattern over ONE role segment: which variant, which side, what
/// its sub-name arguments look like — the three axes a segment has.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct SegPat(pub(crate) s::SegPat);

#[pymethods]
impl SegPat {
    /// The wildcard segment pattern.
    #[staticmethod]
    fn any() -> Self {
        Self(s::SegPat::any())
    }

    /// Segments of this variant.
    #[staticmethod]
    fn tag(tag: SegTag) -> Self {
        Self(s::SegPat::tag(tag.to_kernel()))
    }

    /// Segments minted by this op.
    #[staticmethod]
    fn group(group: OpGroup) -> Self {
        Self(s::SegPat::group(group.to_kernel()))
    }

    /// Constrains the end/side tag (`.side(CapEnd.End)`). Accepts any
    /// of the three side vocabularies: `CapEnd`, `MeridianEnd`,
    /// `RimSupport`.
    fn side(&self, side: SideArg) -> Self {
        Self(self.0.clone().side(side.to_kernel()))
    }

    /// Constrains the segment's sub-name arguments: the slotted ones
    /// as a PREFIX (`[p]` on a `Crossing` constrains its edge only),
    /// then each pattern past them a DISTINCT member of the segment's
    /// set, in any order (a seam's sides, `Merged` constituents, an
    /// `EdgeCrossing`'s lines, a band's chain).
    fn of(&self, args: Vec<NamePat>) -> Self {
        Self(self.0.clone().of(args.into_iter().map(|p| p.0)))
    }

    fn __repr__(&self) -> String {
        format!("{:?}", self.0)
    }
}

/// A pattern over a whole stable name: entity kind, minting node, and
/// the shape of the role path.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct NamePat(pub(crate) s::NamePat);

#[pymethods]
impl NamePat {
    /// The wildcard: matches every name.
    #[staticmethod]
    fn any() -> Self {
        Self(s::NamePat::any())
    }

    /// Names of this entity kind.
    #[staticmethod]
    fn of_kind(kind: EntityKind) -> Self {
        Self(s::NamePat::of_kind(kind.to_kernel()))
    }

    /// Constrains the minting node.
    fn node(&self, node: &NodeId) -> Self {
        Self(self.0.clone().node(node.0))
    }

    /// Constrains the role path, segment for segment. Which piece of a
    /// thing a name is may be left out: `[LoftWall]` matches every piece
    /// of a loft's wall, and `[LoftWall, SubArc]` the pieces of the cut
    /// arcs alone. So may which stretch of a seam, or of a set of flush
    /// edges: `[Seam]` matches each of them. A rim or a loft's seam cut
    /// where its crease turns is not covered yet
    /// (`work/refs/a-pattern-of-a-loft-edge-misses-its-pieces-where-it-turns.md`).
    /// A seam junction's lines, a set, come in any order.
    fn path(&self, path: Vec<SegPat>) -> Self {
        Self(self.0.clone().path(path.into_iter().map(|p| p.0)))
    }

    /// Constrains the role path to ONE segment, or to the pieces of what
    /// that segment names.
    fn seg(&self, seg: &SegPat) -> Self {
        Self(self.0.clone().seg(seg.0.clone()))
    }

    /// Whether a materialized name matches this pattern.
    ///
    /// `name` is the opaque text a materializer answered with; the
    /// BINDING reads it (the one licensed reader), your code never
    /// does. Text that is not a name at all is a `ValueError`.
    fn matches(&self, name: &str) -> PyResult<bool> {
        Ok(self.0.matches(&name_from_text(name)?))
    }

    fn __repr__(&self) -> String {
        format!("{:?}", self.0)
    }
}

/// A selector: a UNION of name patterns, matched on name shape alone.
///
/// This is the STRUCTURAL half of the selector language (which op
/// minted the entity, which role it plays, which side). It narrows a
/// name table by SHAPE; geometry is `Evaluation.select_where`'s
/// second stage, never a pattern field.
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct Selector(pub(crate) s::Selector);

#[pymethods]
impl Selector {
    /// The selector of exactly one pattern.
    #[staticmethod]
    fn of(pat: &NamePat) -> Self {
        Self(s::Selector::of(pat.0.clone()))
    }

    /// The union of these patterns. An EMPTY selector matches nothing.
    #[staticmethod]
    fn any_of(pats: Vec<NamePat>) -> Self {
        Self(s::Selector::any_of(pats.into_iter().map(|p| p.0)))
    }

    /// The union with one more pattern — Rust's `.or`; the trailing
    /// underscore is the `inch` precedent (`or` is a Python keyword).
    fn or_(&self, pat: &NamePat) -> Self {
        Self(self.0.clone().or(pat.0.clone()))
    }

    /// Whether a materialized name matches — see `NamePat.matches`
    /// for the one-licensed-reader contract on `name`.
    fn matches(&self, name: &str) -> PyResult<bool> {
        Ok(self.0.matches(&name_from_text(name)?))
    }

    fn __repr__(&self) -> String {
        format!("{:?}", self.0)
    }
}

/// One geometric atom; a `list[GeomPred]` is their CONJUNCTION (run
/// `select_where` twice and concatenate for a union — the same
/// additive algebra as the structural union).
///
/// The atoms split EXACT/DECIDED, and the split is the whole design
/// (module docs above): `curve_kind` / `surface_kind` /
/// `adjacent_kinds` read the carrier's enum tag — total, no funnel,
/// cannot refuse. The offsets and `face_lean` are real length
/// comparisons — `k_stats` funnel sites whose in-band candidates refuse
/// typed. `edge_turn` is neither (KEPT).
#[pyclass(frozen, module = "pncad", from_py_object)]
#[derive(Clone)]
pub(crate) struct GeomPred(pub(crate) s::GeomPred);

#[pymethods]
impl GeomPred {
    /// EXACT: the edge's certified carrier is one of these kinds.
    /// Non-edge names never match; an uncertified carrier is an
    /// honest no, not a refusal.
    #[staticmethod]
    fn curve_kind(kinds: CurveKinds) -> Self {
        Self(s::GeomPred::CurveKind(kinds.to_kernel()))
    }

    /// EXACT: the face's surface is one of these kinds. Non-face
    /// names never match.
    #[staticmethod]
    fn surface_kind(kinds: SurfaceKinds) -> Self {
        Self(s::GeomPred::SurfaceKind(kinds.to_kernel()))
    }

    /// EXACT: the two faces across an EDGE have kinds drawn one from
    /// each set — UNORDERED, so `(Plane, Sphere)` matches a rim
    /// whichever side carries which. Non-edge names never match.
    #[staticmethod]
    fn adjacent_kinds(a: SurfaceKinds, b: SurfaceKinds) -> Self {
        Self(s::GeomPred::AdjacentKinds(a.to_kernel(), b.to_kernel()))
    }

    /// DECIDED: every point of the entity is offset by `value` from the
    /// plane of one of the selected body's own planar faces, along its
    /// outward normal. A wall that reaches the length and runs past it
    /// does not match: `min_offset` and `max_offset` ask of the ends.
    ///
    /// `face` is one of the opaque texts `Evaluation.all_faces` / `select`
    /// answered with, handed back unread; it names a face of the body
    /// selected from, which is what keeps the rule equivariant: the face
    /// moves with the body and the selection commutes. A face that is not
    /// planar refuses at `select_where` (`not_a_plane`), and so does one
    /// the body does not hold (`face_unresolved`).
    ///
    /// The value is not a node slot, so there is no slot dimension to
    /// check it against here: a value of any other dimension is the
    /// kernel's own refusal at `select_where`
    /// (`SelectRefusal::NotALength`, reaching Python as
    /// `SelectRefusal` with reason `not_a_length`), where the
    /// predicate is prepared.
    ///
    /// Nor is there a document to read a name against, so a formula
    /// that writes a name refuses here, `EvalError` with variant
    /// `unlowered_name`.
    #[staticmethod]
    fn offset(py: Python<'_>, face: &str, value: &Formula) -> PyResult<Self> {
        offset_atom(py, face, value, s::OffsetIs::At)
    }

    /// DECIDED: the least offset of the entity's points, measured as
    /// `offset` does, compares so against `value`. `Cmp.Greater` is
    /// "all of it is past there".
    #[staticmethod]
    fn min_offset(py: Python<'_>, face: &str, cmp: Cmp, value: &Formula) -> PyResult<Self> {
        offset_atom(py, face, value, |v| s::OffsetIs::Min(cmp.to_kernel(), v))
    }

    /// DECIDED: the greatest offset of the entity's points, measured as
    /// `offset` does, compares so against `value`. `Cmp.Less` is "all of
    /// it is short of there".
    #[staticmethod]
    fn max_offset(py: Python<'_>, face: &str, cmp: Cmp, value: &Formula) -> PyResult<Self> {
        offset_atom(py, face, value, |v| s::OffsetIs::Max(cmp.to_kernel(), v))
    }

    /// DECIDED: how the face leans against a pull direction is one of
    /// these leans. The pull is the way `pull` faces: the outward normal
    /// of one of the selected body's own planar faces, named as
    /// `offset`'s `face` is and refusing as it does. Non-face
    /// names never match.
    ///
    /// A face leans one way where one of its steepest lines moves more
    /// than ε sideways as it leans that way. It refuses wherever the
    /// answer could change whether the face is in the set: `in_band`
    /// between ε and K·ε, and on a face whose run is bounded too
    /// loosely to say, and `lean_unread` on a spline or a spindle face.
    #[staticmethod]
    fn face_lean(pull: &str, leans: Leans) -> PyResult<Self> {
        Ok(Self(s::GeomPred::FaceLean {
            pull: super::doc::name_from_text(pull)?,
            leans: leans.to_kernel(),
        }))
    }

    /// KEPT: the edge turns one of these ways (`GeomPred::EdgeTurn`).
    #[staticmethod]
    fn edge_turn(turns: EdgeTurns) -> Self {
        Self(s::GeomPred::EdgeTurn(turns.to_kernel()))
    }

    fn __repr__(&self) -> String {
        format!("{:?}", self.0)
    }
}

/// The atom that asks `is` of an entity's offsets from `face`'s plane.
fn offset_atom(
    py: Python<'_>,
    face: &str,
    value: &Formula,
    is: impl FnOnce(pncad::document::Formula) -> s::OffsetIs,
) -> PyResult<GeomPred> {
    let from = super::doc::name_from_text(face)?;
    if let Some(fault) = value.0.unresolvable() {
        return Err(lower_fault_err(py, &fault));
    }
    Ok(GeomPred(s::GeomPred::Offset {
        from,
        is: is(value.0.clone()),
    }))
}

/// **The `SelectRefusal` class's whole attribute shape**, with
/// `reason` filled and every payload attribute present and `None`.
///
/// One declaration for the two doors that raise this class, so the
/// house every-attribute-always-present rule cannot hold at one of
/// them and not the other: a caller that reads `err.name` after
/// catching a `SelectRefusal` gets `None`, never an `AttributeError`,
/// whichever door refused. A door whose arm carries a payload
/// overwrites its own entries through [`fill`], by NAME; the
/// contact-class crossing in `crate::py::contact` carries none and takes
/// the list as it stands.
pub(crate) fn refusal_fields(py: Python<'_>, reason: &str) -> Vec<(&'static str, Py<PyAny>)> {
    let none = || py.None().into_any();
    vec![
        ("reason", PyString::new(py, reason).unbind().into_any()),
        ("name", none()),
        ("predicate", none()),
        ("matched", none()),
        ("candidates", none()),
        ("face", none()),
        ("dim", none()),
    ]
}

/// Fill one of [`refusal_fields`]' entries with the payload an arm
/// carries.
///
/// **By name, and the failure it forecloses is specific.** The order
/// of that list is not a contract and its MEMBERSHIP is: a door that
/// wrote `fields[1]` would not mis-name an attribute if the list were
/// reordered, it would overwrite a different one and DROP the entry
/// that used to sit there — reinstating, for one attribute, the
/// `AttributeError` the shared list exists to remove. So an attribute
/// the list does not declare is a panic here rather than a silent
/// push: the argument is a literal in this file, so an attribute the
/// list does not declare is a binding bug the code can observe, which
/// is what `unreachable!` is for here (D9's D2 addendum) rather than
/// an input-reachable failure.
fn fill(fields: &mut [(&'static str, Py<PyAny>)], attribute: &str, payload: Py<PyAny>) {
    let Some(slot) = fields.iter_mut().find(|(name, _)| *name == attribute) else {
        unreachable!(
            "`{attribute}` is not one of the SelectRefusal attributes \
             `refusal_fields` declares, so writing it here would drop \
             one that is"
        )
    };
    slot.1 = payload;
}

/// Raise `SelectRefusal` mirroring the kernel's refusal: `reason` is
/// the arm's stable tag (`crate::tags::select_refusal_tag`), and the
/// per-arm payload rides as attributes that are ALWAYS present —
/// `None` where inapplicable — so stub-guided reads cannot
/// `AttributeError` (the house rule from `ExportError`).
///
/// The fields spell a candidate through `name_text` — the `StableName`
/// alphabet Python speaks. The in-band arms' message is the kernel's
/// sentence, spoken from the evaluated document and within its
/// evaluation, which says each name in words and the band once; so are
/// the arms this binding does not mirror. The other arms' messages are
/// written here. The fields are the contract; the message is prose.
pub(crate) fn select_refusal(
    py: Python<'_>,
    err: &s::SelectRefusal,
    doc: &pncad::document::ProfileDoc,
    evaluation: &dyn pncad::document::NameTables,
) -> PyErr {
    use s::SelectRefusal as R;
    let text = |v: &str| PyString::new(py, v).unbind().into_any();
    // `name` renders through `name_text` — the same alphabet every
    // other door speaks. A serialization failure surfaces as its own
    // raise rather than being swallowed.
    let mut fields = refusal_fields(py, select_refusal_tag(err));
    let message = match err {
        R::InBand { name, read, .. } => {
            let name = match crate::py::doc::name_text(py, name) {
                Ok(t) => t,
                Err(failed) => return failed,
            };
            fill(&mut fields, "name", text(&name));
            fill(&mut fields, "predicate", text(read.key()));
            err.spoken(doc, evaluation).to_string()
        }
        R::TiedDisagrees {
            name,
            matched,
            candidates,
        } => {
            let name = match crate::py::doc::name_text(py, name) {
                Ok(t) => t,
                Err(failed) => return failed,
            };
            fill(&mut fields, "name", text(&name));
            // `usize` → Python int is infallible: the error type is
            // `Infallible`, discharged by matching the empty enum.
            let int_obj = |v: usize| -> Py<PyAny> {
                match v.into_pyobject(py) {
                    Ok(bound) => bound.unbind().into_any(),
                    Err(never) => match never {},
                }
            };
            fill(&mut fields, "matched", int_obj(*matched));
            fill(&mut fields, "candidates", int_obj(*candidates));
            format!(
                "a tied name's candidates disagree under the filter \
                 ({matched} of {candidates} match) — a name cannot be \
                 half-selected, so the query refuses"
            )
        }
        R::Unreadable { name, error } => {
            let name = match crate::py::doc::name_text(py, name) {
                Ok(t) => t,
                Err(failed) => return failed,
            };
            fill(&mut fields, "name", text(&name));
            format!(
                "a decided atom could not read a candidate's position \
                 (the read-back refusal, surfaced rather than swallowed): \
                 {}",
                error.spoken(doc)
            )
        }
        R::Frame { name, .. }
        | R::OffsetUnread { name, .. }
        | R::LeanUnread { name, .. }
        | R::TurnUnread { name, .. }
        | R::Unmarked { name, .. } => {
            let name = match crate::py::doc::name_text(py, name) {
                Ok(t) => t,
                Err(failed) => return failed,
            };
            fill(&mut fields, "name", text(&name));
            err.spoken(doc, evaluation).to_string()
        }
        R::NotAPlane { face } => {
            let face = match crate::py::doc::name_text(py, face) {
                Ok(t) => t,
                Err(failed) => return failed,
            };
            fill(&mut fields, "face", text(&face));
            "the face the query measures from is not planar; point it at a \
             planar face"
                .to_string()
        }
        R::FaceUnresolved { face } => {
            let face = match crate::py::doc::name_text(py, face) {
                Ok(t) => t,
                Err(failed) => return failed,
            };
            fill(&mut fields, "face", text(&face));
            "the face the query measures from names no readable face of the body \
             selected from"
                .to_string()
        }
        R::NoTurnAsked => err.spoken(doc, evaluation).to_string(),
        R::NotALength { dim } => {
            fill(&mut fields, "dim", text(dimension_tag(*dim)));
            "the comparand of a distance must be a length".to_string()
        }
        R::BadValue(inner) => format!("the stated value did not evaluate: {inner}"),
        R::NoMember { member, .. } => {
            let member: Vec<String> = member.iter().map(u32::to_string).collect();
            format!(
                "the read holds no member at [{}]: read a member the family has, one value \
                 per index",
                member.join(", ")
            )
        }
        R::Family { .. } => "a selection reads one body, and this read is a family read \
                              whole: select from one member of it, `xs[i]`"
            .to_string(),
        R::Band(error) => format!(
            "the ambiguity band itself could not be built from the ambient \
             tolerance: {error}"
        ),
        // `SelectRefusal` is `#[non_exhaustive]`: a kernel arm this
        // binding does not know crosses with the kernel's own prose
        // and the `unclassified` tag rather than being dropped. That
        // typed crossing is the whole guard — no compile-time alarm is
        // possible here, and the tag pin in `src/tests.rs` enumerates
        // the arms this binding speaks without being able to fail on a
        // new one.
        other => other.spoken(doc, evaluation).to_string(),
    };
    typed_err(py, ErrorClass::Select, message, &fields)
}

/// **A resolve the Rust door refuses, raised typed** — the select
/// door's class and fields, the tag [`crate::tags::resolve_refusal_tag`]'s, the
/// message the kernel's sentence as the document speaks it.
pub(crate) fn resolve_refusal(
    py: Python<'_>,
    err: &pncad::select::ResolveRefusal,
    doc: &pncad::document::ProfileDoc,
) -> PyErr {
    let fields = refusal_fields(py, crate::tags::resolve_refusal_tag(err));
    typed_err(py, ErrorClass::Select, err.spoken(doc), &fields)
}

/// **Kernel-growth tripwires**: one function per mirrored enum,
/// matching the KERNEL type with NO wildcard arm — so a kernel
/// variant this file does not mirror stops the `python`-feature build
/// here instead of silently never crossing. Never called; the
/// exhaustiveness IS the assertion (the `SegTag::of` precedent,
/// `editor-core/src/names/select.rs`).
///
/// **What it does not catch**, for the next widener: the tripwire sees
/// the KERNEL enum and this file's mirror, not `pncad.pyi`. A variant
/// RENAMED on both sides leaves the stub's attribute names stale with
/// nothing failing — the census compares top-level names, not an
/// enum's attributes. Issue #1309 owns that gap; until it closes, a
/// rename here is a manual edit of the stub.
#[allow(
    dead_code,
    reason = "compile-time exhaustiveness tripwires; the match is the check, no caller needed"
)]
mod growth_tripwire {
    use super::{
        CapEnd, Cmp, CurveKind, EdgeTurn, Lean, MeridianEnd, OpGroup, RimSupport, SegTag, SideArg,
        s,
    };

    // `EntityKind`'s and `SurfaceKind`'s tripwires are
    // `super::entity_kind` and `super::surface_kind`, which are the
    // same exhaustive matches with a caller — a mirror that CROSSES
    // needs no dead twin to assert what the crossing already asserts.

    fn seg_tag(k: s::SegTag) -> SegTag {
        match k {
            s::SegTag::OutputBody => SegTag::OutputBody,
            s::SegTag::From => SegTag::From,
            s::SegTag::Cap => SegTag::Cap,
            s::SegTag::Lateral => SegTag::Lateral,
            s::SegTag::RimEdge => SegTag::RimEdge,
            s::SegTag::LateralEdge => SegTag::LateralEdge,
            s::SegTag::CapVertex => SegTag::CapVertex,
            s::SegTag::LoftWall => SegTag::LoftWall,
            s::SegTag::LoftSeam => SegTag::LoftSeam,
            s::SegTag::LoftSectionEdge => SegTag::LoftSectionEdge,
            s::SegTag::LoftSectionVertex => SegTag::LoftSectionVertex,
            s::SegTag::AtStrut => SegTag::AtStrut,
            s::SegTag::Between => SegTag::Between,
            s::SegTag::AtFacing => SegTag::AtFacing,
            s::SegTag::SubArc => SegTag::SubArc,
            s::SegTag::SubArcJoint => SegTag::SubArcJoint,
            s::SegTag::Turn => SegTag::Turn,
            s::SegTag::Leg => SegTag::Leg,
            s::SegTag::LegJoint => SegTag::LegJoint,
            s::SegTag::Band => SegTag::Band,
            s::SegTag::BandRim => SegTag::BandRim,
            s::SegTag::Meridian => SegTag::Meridian,
            s::SegTag::MeridianVertex => SegTag::MeridianVertex,
            s::SegTag::RevolveCap => SegTag::RevolveCap,
            s::SegTag::Pole => SegTag::Pole,
            s::SegTag::AxisEdge => SegTag::AxisEdge,
            s::SegTag::Seam => SegTag::Seam,
            s::SegTag::Crossing => SegTag::Crossing,
            s::SegTag::EdgeCrossing => SegTag::EdgeCrossing,
            s::SegTag::Merged => SegTag::Merged,
            s::SegTag::Fragment => SegTag::Fragment,
            s::SegTag::SplitBody => SegTag::SplitBody,
            s::SegTag::SectionFace => SegTag::SectionFace,
            s::SegTag::SectionEdge => SegTag::SectionEdge,
            s::SegTag::SplitFragment => SegTag::SplitFragment,
            s::SegTag::CrossingVertex => SegTag::CrossingVertex,
            s::SegTag::OnToolVertex => SegTag::OnToolVertex,
            s::SegTag::BlendFace => SegTag::BlendFace,
            s::SegTag::CornerFace => SegTag::CornerFace,
            s::SegTag::TrimEdge => SegTag::TrimEdge,
            s::SegTag::FootVertex => SegTag::FootVertex,
            s::SegTag::EndArc => SegTag::EndArc,
            s::SegTag::Mitre => SegTag::Mitre,
            s::SegTag::TurnFoot => SegTag::TurnFoot,
            s::SegTag::BandSection => SegTag::BandSection,
            s::SegTag::HostFoot => SegTag::HostFoot,
            s::SegTag::BandFace => SegTag::BandFace,
            s::SegTag::BandTrim => SegTag::BandTrim,
            s::SegTag::BandFoot => SegTag::BandFoot,
            s::SegTag::BandCross => SegTag::BandCross,
            s::SegTag::BandCut => SegTag::BandCut,
            s::SegTag::BandSlit => SegTag::BandSlit,
            s::SegTag::Inner => SegTag::Inner,
            s::SegTag::Rim => SegTag::Rim,
            s::SegTag::HoleRim => SegTag::HoleRim,
            s::SegTag::Member => SegTag::Member,
            s::SegTag::ConventionalVertex => SegTag::ConventionalVertex,
            s::SegTag::OfPart => SegTag::OfPart,
            s::SegTag::RimStrip => SegTag::RimStrip,
            s::SegTag::RimCrossing => SegTag::RimCrossing,
            s::SegTag::WallEnd => SegTag::WallEnd,
        }
    }

    fn op_group(k: s::OpGroup) -> OpGroup {
        match k {
            s::OpGroup::Shared => OpGroup::Shared,
            s::OpGroup::Extrude => OpGroup::Extrude,
            s::OpGroup::Revolve => OpGroup::Revolve,
            s::OpGroup::Boolean => OpGroup::Boolean,
            s::OpGroup::Split => OpGroup::Split,
            s::OpGroup::Fillet => OpGroup::Fillet,
            s::OpGroup::Shell => OpGroup::Shell,
            s::OpGroup::Repetition => OpGroup::Repetition,
        }
    }

    fn side(k: s::Side) -> SideArg {
        match k {
            s::Side::Cap(s::CapEnd::End) => SideArg::Cap(CapEnd::End),
            s::Side::Cap(s::CapEnd::Start) => SideArg::Cap(CapEnd::Start),
            s::Side::Meridian(s::MeridianEnd::Start) => SideArg::Meridian(MeridianEnd::Start),
            s::Side::Meridian(s::MeridianEnd::End) => SideArg::Meridian(MeridianEnd::End),
            s::Side::Meridian(s::MeridianEnd::Seam) => SideArg::Meridian(MeridianEnd::Seam),
            s::Side::Rim(s::RimSupport::Host) => SideArg::Rim(RimSupport::Host),
            s::Side::Rim(s::RimSupport::Mate) => SideArg::Rim(RimSupport::Mate),
        }
    }

    fn curve_kind(k: s::CurveKind) -> CurveKind {
        match k {
            s::CurveKind::Line => CurveKind::Line,
            s::CurveKind::Circle => CurveKind::Circle,
            s::CurveKind::Ellipse => CurveKind::Ellipse,
            s::CurveKind::Spiric => CurveKind::Spiric,
            // An edge on a periodic spline reads as its clamped view, a
            // spline: the kind a selection sees.
            s::CurveKind::Nurbs | s::CurveKind::Periodic => CurveKind::Nurbs,
        }
    }

    fn lean(k: s::Lean) -> Lean {
        match k {
            s::Lean::With => Lean::With,
            s::Lean::Against => Lean::Against,
            s::Lean::Parallel => Lean::Parallel,
            s::Lean::Both => Lean::Both,
        }
    }

    fn edge_turn(k: s::EdgeTurn) -> EdgeTurn {
        match k {
            s::EdgeTurn::Convex => EdgeTurn::Convex,
            s::EdgeTurn::Smooth => EdgeTurn::Smooth,
            s::EdgeTurn::Concave => EdgeTurn::Concave,
        }
    }

    fn cmp(k: s::Cmp) -> Cmp {
        match k {
            s::Cmp::Approx => Cmp::Approx,
            s::Cmp::Greater => Cmp::Greater,
            s::Cmp::Less => Cmp::Less,
        }
    }
}

// ---------------------------------------------------------------
// Minting a revolve's role name: the six doors that ANSWER a name
// rather than selecting one.
//
// `Evaluation.select` and the whole-body materializers answer names
// FROM an evaluation. A selection that is AUTHORED — `Node.fillet`'s
// frozen selection, `Node.shell`'s open list — is written before any
// evaluation of the minting node exists, so its names are spelled;
// these six spell them. Each mints the kernel's own `StableName`
// through `pncad::select`'s builder and hands back `name_text`'s
// output, so the answer is BYTE-IDENTICAL to what a materializer
// would answer for the same entity: one alphabet, minted on either
// side of the boundary.
//
// The text stays opaque either way. A caller composes a name by
// naming a ROLE — the op's own vocabulary — and the profile `Piece`
// it sweeps, which `Doc.piece` spells from an authored step's handle,
// never by assembling the serialization, which is the
// representation-dependence `name_text`'s contract refuses.
// ---------------------------------------------------------------

/// **The `[0, pi)` band face swept from the profile piece `piece`** on
/// the revolve at `node`, as the name TEXT the selections take.
///
/// `piece` is a `Piece`, from `Doc.piece`. The kind is fixed at
/// the role's own — a face — which is the field a hand-written name
/// gets wrong silently until emission refuses it.
#[pyfunction]
pub(crate) fn band(py: Python<'_>, node: &NodeId, piece: &Piece) -> PyResult<String> {
    name_text(py, &s::band(node.0, piece.edge()))
}

/// **The latitude rim at the vertex the profile piece `piece` starts
/// at** — the edge between the band of the piece ending there and the
/// piece's own. An edge.
#[pyfunction]
pub(crate) fn band_rim(py: Python<'_>, node: &NodeId, piece: &Piece) -> PyResult<String> {
    name_text(py, &s::band_rim(node.0, piece.drawn().start()))
}

/// **The meridian vertex at `end`**: the copy of the vertex the
/// profile piece `piece` starts at, on a wedge cap plane
/// (`MeridianEnd.Start`, `MeridianEnd.End`) on a partial revolve, or
/// the surviving meridian vertex (`MeridianEnd.Seam`) on a full one. A
/// vertex.
#[pyfunction]
pub(crate) fn meridian_vertex(
    py: Python<'_>,
    end: MeridianEnd,
    node: &NodeId,
    piece: &Piece,
) -> PyResult<String> {
    name_text(
        py,
        &s::meridian_vertex(end.to_kernel(), node.0, piece.drawn().start()),
    )
}

/// **The name an entity takes at `node`, an operation that gathers
/// bodies** (a union, an intersection, an assemble, or a cut for its
/// tools): the name `inner` it had in the table of `read`, the read that
/// `node` takes its body in through, wrapped. What a cut, a blend or a
/// shell keeps of the body it changes keeps its name, unwrapped.
///
/// `inner` is a name TEXT like any other, and the kind is its own: it is
/// the same entity, so the wrapper renames it without re-kinding it. Text
/// that is not a name at all refuses here, the boundary `ValueError` every
/// door reading a name raises.
#[pyfunction]
pub(crate) fn carried(py: Python<'_>, node: &NodeId, read: &Var, inner: &str) -> PyResult<String> {
    name_text(py, &s::carried(node.0, read.0, name_from_text(inner)?))
}

/// Register the selector surface on the module.
pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<EntityKind>()?;
    m.add_class::<SegTag>()?;
    m.add_class::<OpGroup>()?;
    m.add_class::<CapEnd>()?;
    m.add_class::<MeridianEnd>()?;
    m.add_class::<RimSupport>()?;
    m.add_class::<CurveKind>()?;
    m.add_class::<SurfaceKind>()?;
    m.add_class::<Cmp>()?;
    m.add_class::<Lean>()?;
    m.add_class::<EdgeTurn>()?;
    m.add_class::<SegPat>()?;
    m.add_class::<NamePat>()?;
    m.add_class::<Selector>()?;
    m.add_class::<GeomPred>()?;
    m.add_function(wrap_pyfunction!(band, m)?)?;
    m.add_function(wrap_pyfunction!(band_rim, m)?)?;
    m.add_function(wrap_pyfunction!(meridian_vertex, m)?)?;
    m.add_function(wrap_pyfunction!(carried, m)?)?;
    Ok(())
}
