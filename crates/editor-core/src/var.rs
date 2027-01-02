//! **A document variable** (`crates/editor-core/VARIABLES.md`, VR1–VR3): an
//! identity minted from the document's mint chain, a kind fixed at
//! minting, and a definition.
//!
//! The identity is a [`VarId`], minted by `DeclareVar`, by an edit's
//! lowering for an anonymous variable, or by `InsertNode` for its node's
//! outputs, and never reused. A variable's name ([`crate::VarName`]) is held beside it in
//! the document (`Doc::var_name`), unique within the document, and
//! is not part of the identity: two declares of one definition mint
//! two ids, and nothing that identifies a variable is text.

use crate::doc::FreeVar;
use crate::expr::{Dimension, Expr};

/// **A variable's identity** (VR1): minted from the document's mint
/// chain ([`crate::mint::Mint`]) by `DeclareVar`, a lowering or an insert's
/// outputs ([`crate::mint::Minted::Var`]), never reused (a deleted variable's
/// id stays in the mint log), ordered as minted ([`crate::MintId`]).
///
/// Its `Display` is `#` and the whole id (`#3:3fa9c1d2a0b1c3d4`), the
/// text a nameless reader unparses to; [`VarId::full`] gives the id
/// alone.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct VarId(pub crate::MintId);

impl VarId {
    /// **The world's space** (D10 `[placement.world]`): the one output
    /// of [`crate::Node::World`], which every document holds from its
    /// creation. Ordinal zero, which the mint never draws, so no minted
    /// variable can carry it.
    pub const WORLD: Self = Self::new(0, 0);

    /// The variable id with mint ordinal `ordinal` and digest head
    /// `digest` ([`crate::MintId::new`]).
    #[must_use]
    pub const fn new(ordinal: u32, digest: u64) -> Self {
        Self(crate::MintId::new(ordinal, digest))
    }
}

/// **What a variable holds** (VR3; D10's types), fixed at minting: a
/// new kind is a new variable.
///
/// The scalars are read by expressions at their dimension. The poses,
/// the shapes and the selections are reference kinds: no expression
/// reads one, and none has a unit or a distribution. A text and a font are
/// free ([`VarDef::Text`], [`VarDef::Font`]). Only an
/// operation defines a shape ([`VarDef::Output`]); a pose is an
/// operation's output or a pose definition ([`VarDef::Pose`]), never
/// free; a selection is defined by naming entities of one body
/// ([`VarDef::Select`]).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum VarKind {
    /// A length.
    Length,
    /// An angle.
    Angle,
    /// A dimensionless real.
    Scalar,
    /// An exact integer.
    Count,
    /// A point: a frame known up to rotation about it.
    Point,
    /// A direction: a frame known up to translation and spin about it.
    Direction,
    /// An axis: a frame known up to slide and spin along its line.
    Axis,
    /// A plane: a frame known up to in-plane motion.
    Plane,
    /// An axis with a point on it: a frame known up to spin about its
    /// line.
    Pivot,
    /// A plane, a line in it and the side of the line its face lies on:
    /// a frame known up to slide along its line.
    Flag,
    /// A frame.
    Frame,
    /// **A line of a profile** (DESIGN `[variables.poses]`), in its
    /// profile's own coordinates: a 2-D pose, which holds no place in a
    /// space ([`VarDef::Pose2`]).
    Axis2,
    /// One body.
    Body,
    /// An ordered list of bodies, whose length is a `Count`.
    Bodies,
    /// A profile.
    Profile,
    /// **A path**: a planar open chain of line, arc and ellipse arc legs,
    /// written in the PATHS steps with no closing step ([`crate::Node::Path`]).
    Path,
    /// One face of a body ([`VarDef::Select`]).
    Face,
    /// One edge of a body ([`VarDef::Select`]).
    Edge,
    /// One vertex of a body ([`VarDef::Select`]): a measure's point.
    Vertex,
    /// A set of faces of one body ([`VarDef::Select`]).
    Faces,
    /// A set of edges of one body ([`VarDef::Select`]).
    Edges,
    /// **A space** (D10 `[variables.kinds]`, `[placement.spaces]`): a
    /// coordinate system, holding nothing. Only minted, as an output:
    /// the world's ([`crate::Node::World`]), a `new_space()`'s
    /// ([`crate::Node::Space`]) or a construction's own. A placement's
    /// target is the one slot that reads one.
    Space,
    /// **A table of threads** (DESIGN `[variables.threads]`): free
    /// ([`VarDef::Threads`]).
    ThreadTable,
    /// **A thread's size**: a row of a table, or a diameter and a pitch
    /// ([`VarDef::Size`]). An expression reads its lengths
    /// ([`crate::ThreadLength`]) and never the size whole.
    ThreadSize,
    /// **A string**, and an identity for each of its characters
    /// ([`crate::Text`]).
    Text,
    /// **A font**: a font file and the version of the library that reads it
    /// ([`crate::Font`]).
    Font,
}

impl VarKind {
    /// The expression dimension a reader of this kind reads at, `None`
    /// for a reference kind, which no expression reads.
    #[must_use]
    pub fn dimension(self) -> Option<Dimension> {
        Some(match self {
            Self::Length => Dimension::Length,
            Self::Angle => Dimension::Angle,
            Self::Scalar => Dimension::Scalar,
            Self::Count => Dimension::Count,
            Self::Point
            | Self::Direction
            | Self::Axis
            | Self::Plane
            | Self::Pivot
            | Self::Flag
            | Self::Frame
            | Self::Axis2
            | Self::Body
            | Self::Bodies
            | Self::Profile
            | Self::Path
            | Self::Face
            | Self::Edge
            | Self::Vertex
            | Self::Faces
            | Self::Edges
            | Self::Space
            | Self::ThreadTable
            | Self::ThreadSize
            | Self::Text
            | Self::Font => return None,
        })
    }

    /// **The entity kind a selection of this kind names**, and how
    /// many names it holds ([`Select`]): `None` for a kind that is not
    /// a selection.
    #[must_use]
    pub fn selection(self) -> Option<(crate::names::EntityKind, SelectionCount)> {
        use crate::names::EntityKind;
        use SelectionCount::{AtLeastOne, One};
        match self {
            Self::Face => Some((EntityKind::Face, One)),
            Self::Edge => Some((EntityKind::Edge, One)),
            Self::Vertex => Some((EntityKind::Vertex, One)),
            Self::Faces => Some((EntityKind::Face, AtLeastOne)),
            Self::Edges => Some((EntityKind::Edge, AtLeastOne)),
            Self::Length
            | Self::Angle
            | Self::Scalar
            | Self::Count
            | Self::Point
            | Self::Direction
            | Self::Axis
            | Self::Plane
            | Self::Pivot
            | Self::Flag
            | Self::Frame
            | Self::Axis2
            | Self::Body
            | Self::Bodies
            | Self::Profile
            | Self::Path
            | Self::Space
            | Self::ThreadTable
            | Self::ThreadSize
            | Self::Text
            | Self::Font => None,
        }
    }

    /// **A pose kind's symmetry** (D10, A11 (1)): the family of the
    /// subgroup of rigid motions a value of this kind is a frame known
    /// up to, the one the mates fold. `None` for a kind that is not a
    /// pose of a space, a line of a profile among them. A pose value states the subgroup itself
    /// ([`crate::PoseValue`]'s [`crate::PoseSymmetry`]), and the pose
    /// evaluator asserts the two agree for every value it binds.
    #[must_use]
    pub fn symmetry(self) -> Option<crate::mate::SubgroupFamily> {
        use crate::mate::SubgroupFamily;
        match self {
            Self::Frame => Some(SubgroupFamily::Trivial),
            Self::Plane => Some(SubgroupFamily::Planar),
            Self::Pivot => Some(SubgroupFamily::Revolute),
            Self::Flag => Some(SubgroupFamily::Prismatic),
            Self::Axis => Some(SubgroupFamily::Cylindrical),
            Self::Direction => Some(SubgroupFamily::Parallel),
            Self::Point => Some(SubgroupFamily::Spherical),
            Self::Length
            | Self::Angle
            | Self::Scalar
            | Self::Count
            | Self::Axis2
            | Self::Body
            | Self::Bodies
            | Self::Profile
            | Self::Path
            | Self::Face
            | Self::Edge
            | Self::Vertex
            | Self::Faces
            | Self::Edges
            | Self::Space
            | Self::ThreadTable
            | Self::ThreadSize
            | Self::Text
            | Self::Font => None,
        }
    }
}

impl VarKind {
    /// The kind as a sentence says what a variable is: a number's by its
    /// dimension's word, and any other's with its article.
    pub(crate) fn described(self) -> String {
        let word = self.to_string();
        match self.dimension() {
            Some(_) => word,
            None => format!("{} {word}", crate::sentence::article(&word)),
        }
    }
}

impl From<Dimension> for VarKind {
    fn from(dim: Dimension) -> Self {
        match dim {
            Dimension::Length => Self::Length,
            Dimension::Angle => Self::Angle,
            Dimension::Scalar => Self::Scalar,
            Dimension::Count => Self::Count,
        }
    }
}

/// The kind as prose reads it: a scalar's dimension word, otherwise
/// the kind's own.
impl core::fmt::Display for VarKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self.dimension() {
            Some(dim) => write!(f, "{dim}"),
            None => f.write_str(match self {
                Self::Point => "point",
                Self::Direction => "direction",
                Self::Axis => "axis",
                Self::Plane => "plane",
                Self::Pivot => "pivot",
                Self::Flag => "flag",
                Self::Frame => "frame",
                Self::Axis2 => "line of a profile",
                Self::Body => "body",
                Self::Bodies => "list of bodies",
                Self::Profile => "profile",
                Self::Path => "path",
                Self::Face => "face",
                Self::Edge => "edge",
                Self::Vertex => "vertex",
                Self::Faces => "set of faces",
                Self::Edges => "set of edges",
                Self::Space => "space",
                Self::ThreadTable => "table of threads",
                Self::ThreadSize => "thread's size",
                Self::Text => "text",
                Self::Font => "font",
                Self::Length | Self::Angle | Self::Scalar | Self::Count => {
                    unreachable!("a scalar kind reads at a dimension")
                }
            }),
        }
    }
}

/// **A variable's definition** (VR3; D10), one arm for each thing that a
/// variable can be: a value that its author chose, or what the document
/// derives it from.
///
/// The stored form: a definition reads variables by id alone, as the edit
/// door wrote it. [`VarDecl`] is what an edit writes, and has an arm for
/// each definition that is declared. The others are minted where they are
/// used: an output by its operation's insert, and a selection, a pose or a
/// pick by the seat that it is written at.
///
/// It serializes and does not deserialize: a document spells a font by its
/// hashes, and the load that reads that puts the font's bytes in
/// ([`crate::persist::load`]).
///
/// ```compile_fail,E0277
/// let _: editor_core::VarDef = serde_json::from_str("{}").unwrap();
/// ```
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub enum VarDef {
    /// A free variable.
    Free(FreeVar),
    /// A variable defined by an expression over other variables. It
    /// holds no distribution: its uncertainty is the pushforward of
    /// its inputs'.
    Defined(Expr),
    /// **Port `port` of the operation `node`** ([`crate::Node::outputs`]):
    /// the variable lives exactly as long as its node, and its kind is
    /// the port's.
    Output {
        /// The defining operation.
        node: crate::RecipeNodeId,
        /// Its port, the index into its signature.
        port: u8,
    },
    /// **A selection** (D10): entities of the body `body` reads, named
    /// by `StableName`. The kind is the variable's (a `Face`, an
    /// `Edge`, or a set of either); a singleton holds one name.
    Select(Select),
    /// **A pose definition** (D10): a pose read off geometry, written
    /// in a frame, or constructed from other poses
    /// ([`crate::pose::PoseDef`]). The kind is the definition's, or for
    /// a flip its read's.
    Pose(crate::pose::PoseDef),
    /// **A 2-D pose definition** (DESIGN `[variables.poses]`): a line of
    /// a profile, an `Axis2` ([`crate::pose2::Pose2Def`]).
    Pose2(crate::pose2::Pose2Def),
    /// **A pick** (D10 `[placement.placement]`): one piece of a copy,
    /// a `Body`.
    Pick(Pick),
    /// **A source** (D10 `[placement.placement]`, VR4): a `Body` read of
    /// one body — a plain body, a member `xs[k]`, a pick or another
    /// source — which a placement's source slot reads. It evaluates as
    /// that body and adds no name segment, so a copy's names are the
    /// body's. Redefining it re-points every placement reading it.
    Source(crate::BodyRead<VarId>),
    /// **An index** (D10 `[repetition]`): a `Count` over `0..count`,
    /// minted by its binder. Inside the binder, a definition or
    /// operation whose reads reach it is evaluated once per value, and
    /// the binder's yields are families.
    Index(Index),
    /// **A sketched number** (DESIGN `[variables]`, `[sketches.drawn]`): a
    /// `Length`, an `Angle` or a `Scalar` that one profile's steps read,
    /// drawn there and not meant.
    Sketched(Sketched),
    /// **A table of threads** (DESIGN `[variables.threads]`), a
    /// `ThreadTable`: its rows, held by the document as they were
    /// written. A definition that reads nothing.
    Threads(crate::threads::ThreadTable),
    /// **A thread's size**, a `ThreadSize`: a row of a table by its name,
    /// or a diameter and a pitch as expressions. It holds none of a
    /// row's lengths: a reader takes them from the table in the run, and
    /// a name that the table does not have refuses there
    /// ([`crate::EvalError::NoThread`]).
    Size(crate::threads::SizeDef),
    /// **A text**, free.
    Text(crate::Text),
    /// **A font**, free. Spelled by its hashes alone, so a document spelled
    /// is its canonical bytes.
    Font(crate::Font),
}

/// **A number drawn in a profile** ([`VarDef::Sketched`]): which profile,
/// where it was drawn, and whether it is held there.
///
/// It names its profile, so a second profile cannot sketch it: one that
/// reads it reads a value of the first. A drawn number that is held says
/// that the number is what the drawing says, so it is one flag on the
/// number and holds no copy of the value: a redraw moves both.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sketched {
    /// The profile it is drawn in.
    pub profile: crate::RecipeNodeId,
    /// Where the person last left it, in kernel units: its part of the
    /// profile's drawing ([`crate::Drawing`]).
    pub drawn: f64,
    /// The unit it is written in, which measures its kind: no unit
    /// measures a count, so no count is sketched.
    pub unit: crate::expr::UnitSym,
    /// Whether it is held where it was drawn (DESIGN `[sketches.fixed]`).
    pub held: bool,
}

impl Sketched {
    /// The dimension it is read at, its unit's.
    #[must_use]
    pub fn dim(&self) -> Dimension {
        self.unit.measures()
    }

    /// Bit-semantic equality. The unit is presentation, as a free
    /// variable's is ([`FreeVar::bit_eq`]): what it measures is compared.
    #[must_use]
    pub fn bit_eq(&self, other: &Self) -> bool {
        let Self {
            profile,
            drawn,
            unit: _,
            held,
        } = *self;
        profile == other.profile
            && drawn.to_bits() == other.drawn.to_bits()
            && held == other.held
            && self.dim() == other.dim()
    }
}

/// **How a variable is computed from others** ([`VarDef::computed`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Computed {
    /// By formulas, in the environment of a run, and again for each member
    /// of a family: a defined variable, and a thread's size.
    ByFormula,
    /// An index, whose count is a formula and whose value is a member's.
    ByCount,
    /// A pose or a line, from the poses and the numbers that it reads.
    AsPose,
}

/// **What an index ranges over** ([`VarDef::Index`]): `0..count`, the
/// count any `Count` expression, and its seat in its binder.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Index {
    /// How many values it takes.
    pub count: Expr,
    /// Where it sits in its binder.
    pub seat: IndexSeat,
}

/// An index read as a file spells it. An index with no seat, bare or
/// nested `within` another, was written before binders and refuses typed
/// ([`crate::persist::PersistError::IndexBeforeBinders`]).
impl<'de> serde::Deserialize<'de> for Index {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Written {
            count: Expr,
            seat: Option<IndexSeat>,
            /// The nested index of before binders, `index(N) within k`.
            within: Option<serde::de::IgnoredAny>,
        }
        let Written {
            count,
            seat,
            within,
        } = Written::deserialize(de)?;
        match (seat, within) {
            (Some(seat), None) => Ok(Self { count, seat }),
            _ => {
                crate::persist::refusal::record_index_before_binders();
                Err(serde::de::Error::custom(
                    "an index written before binders has no seat",
                ))
            }
        }
    }
}

impl Index {
    /// Bit-semantic equality.
    #[must_use]
    pub fn bit_eq(&self, other: &Self) -> bool {
        self.seat == other.seat && self.count.bit_eq(&other.count)
    }

    /// The index before it in its binder, `None` for a binder's first.
    #[must_use]
    pub fn after(&self) -> Option<VarId> {
        match self.seat {
            IndexSeat::Binder { .. } => None,
            IndexSeat::After(before) => Some(before),
        }
    }
}

/// **An index's seat in its binder** (D10 `[repetition]`). A binder
/// `{i in 0..R, j in 0..C(i): …}` is its first index, which holds the
/// names it yields, then each further index after the one before it,
/// outermost first; a later index's count may read an earlier one.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum IndexSeat {
    /// The binder's first index, and the names the binder yields: each
    /// a family to every reader, one member per value of the binder's
    /// indices.
    Binder {
        /// The yields, in the order written.
        yields: Vec<VarId>,
    },
    /// A further index of the binder, after the index named.
    After(VarId),
}

/// **What a pick names** ([`VarDef::Pick`]): one piece of a placement's
/// copy, by the piece's variable in the source, through the
/// placements inside the source down to the first variable it reaches.
///
/// `placement` is the copy read (a placement's or an instance's one
/// output). `of` walks the copy's source: each step is one operand of
/// the `⊔` the walk reaches through the placements before it, so a
/// pick of the bolt in a copy of `bolt ⊔ plate` is `of: [bolt]`, and
/// in a copy of a copy of `(bolt ⊔ plate) ⊔ frame` is `of: [s, bolt]`,
/// `s` the inner `⊔`'s output. The variables are the source's, which
/// for an instance are its part's. Like a selection, a pick authored
/// at two sites is two variables, and a pick whose piece the source no
/// longer has is unresolved at evaluation, never re-pointed.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    /// The copy read.
    pub placement: VarId,
    /// The path to the piece, outermost first; never empty.
    pub of: Vec<VarId>,
}

/// **What a selection names** ([`VarDef::Select`]): one body read, and
/// the names of its entities, frozen at authoring and resolved through
/// that body's name table under the N5 ladder at evaluation, the one
/// place a name in a slot is resolved.
///
/// The body read is a body seat's ([`crate::BodyRead`], REFERENCES
/// DM3): a body, or one member of a family, `xs[i]`, whose indices are
/// `Count` variables of this definition, as a pose definition's
/// scalars are its own. The names are that body's own: a member's are
/// the member's, never the family's for it.
///
/// The names are stored in the order the kind reads them: an `Edges`
/// set sorted and deduplicated, so two selections of the same edges are
/// equal; a `Faces` set in designation order, first occurrence kept
/// (a shell's rim inherits its first designated face, so the order is
/// authored data); a singleton holds exactly one. A set holds at least
/// one name, since no reader gives an empty one a meaning: a closed shell
/// reads its body and no selection ([`crate::ShellOpen::Closed`]).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Select {
    /// The body the names are read in.
    pub body: crate::BodyRead<VarId>,
    /// The entities, by name.
    pub names: Vec<crate::names::StableName>,
}

impl Select {
    /// **Why `names` is not a stored selection of `kind`**, or `None`:
    /// a kind that is not a selection, a count of names the kind does
    /// not hold ([`SelectionCount`]), a name of another entity kind
    /// than the selection's, or a set out of its stored order
    /// ([`Select`]).
    ///
    /// What a name denotes is its own `kind`: the name table's seating
    /// doors refuse a row whose entity is of another kind
    /// ([`crate::names::SeatingRefusal::KindMismatch`]), so a selection
    /// this passes resolves only to entities of its kind.
    #[must_use]
    pub fn fault(kind: VarKind, names: &[crate::names::StableName]) -> Option<SelectionFault> {
        let Some((entity, holds)) = kind.selection() else {
            return Some(SelectionFault::NotASelection { kind });
        };
        if !holds.admits(names.len()) {
            return Some(SelectionFault::Count {
                kind,
                count: names.len(),
            });
        }
        if let Some((at, name)) = names.iter().enumerate().find(|(_, n)| n.kind != entity) {
            return Some(SelectionFault::Kind {
                at,
                found: name.kind,
                expected: entity,
            });
        }
        if entity == crate::names::EntityKind::Edge {
            names
                .windows(2)
                .position(|w| w[0] >= w[1])
                .map(|at| SelectionFault::NotCanonical { at })
        } else {
            names.iter().enumerate().find_map(|(again, name)| {
                names[..again]
                    .iter()
                    .position(|n| n == name)
                    .map(|first| SelectionFault::Repeated { first, again })
            })
        }
    }

    /// `names` in the stored order of a `kind` selection
    /// ([`Select`]): sorted and deduplicated for edges, first
    /// occurrence kept for faces.
    #[must_use]
    pub fn canonical(
        kind: VarKind,
        mut names: Vec<crate::names::StableName>,
    ) -> Vec<crate::names::StableName> {
        if kind
            .selection()
            .is_some_and(|(e, _)| e == crate::names::EntityKind::Edge)
        {
            names.sort();
            names.dedup();
        } else {
            let mut kept: Vec<crate::names::StableName> = Vec::with_capacity(names.len());
            for n in names {
                if !kept.contains(&n) {
                    kept.push(n);
                }
            }
            names = kept;
        }
        names
    }
}

/// **How many names a selection of a kind holds**
/// ([`VarKind::selection`], [`Select`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionCount {
    /// A singleton: exactly one.
    One,
    /// An `Edges` or a `Faces` set: at least one.
    AtLeastOne,
}

impl SelectionCount {
    /// Whether a selection of this count holds `count` names.
    #[must_use]
    pub fn admits(self, count: usize) -> bool {
        match self {
            Self::One => count == 1,
            Self::AtLeastOne => count >= 1,
        }
    }
}

/// The count as prose reads it: "exactly one", "at least one".
impl core::fmt::Display for SelectionCount {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::One => "exactly one",
            Self::AtLeastOne => "at least one",
        })
    }
}

/// **Why a list of names is not a stored selection** ([`Select::fault`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectionFault {
    /// The kind is not a selection kind.
    NotASelection {
        /// The kind.
        kind: VarKind,
    },
    /// The seat reads no selection of this entity kind, at a seat that
    /// admits several and takes the kind from the names (a pose read
    /// off geometry admitting only some kinds; a whole body is read as
    /// the body). At a seat of one selection kind (a blend's edges, a
    /// shell's faces) a name of another kind is that name's own refusal,
    /// [`Self::Kind`], which the edit door speaks as
    /// [`crate::EditError::SelectionNameKind`].
    ///
    /// This arm and [`Self::OtherBody`] are the edit door's, which
    /// knows the seat and the read; [`Select::fault`] answers the
    /// rest, of a stored selection's form.
    Seat {
        /// The entity kind the names name.
        entity: crate::names::EntityKind,
    },
    /// A selection holding a count of names its kind does not hold
    /// ([`VarKind::selection`]).
    Count {
        /// The selection's kind.
        kind: VarKind,
        /// How many names it holds.
        count: usize,
    },
    /// An edge set not strictly increasing at `at`: a swap or a repeat
    /// (sorted and deduplicated is one rule).
    NotCanonical {
        /// The first index of the out-of-order pair.
        at: usize,
    },
    /// A name denoting another entity kind than the selection holds (a
    /// face in an edge set).
    Kind {
        /// The name's place.
        at: usize,
        /// What it denotes.
        found: crate::names::EntityKind,
        /// What the selection holds.
        expected: crate::names::EntityKind,
    },
    /// A face set naming one face twice.
    Repeated {
        /// The first occurrence.
        first: usize,
        /// The repeat.
        again: usize,
    },
    /// A whole body named at a measure seat whose read is not that
    /// body: the name's node is neither the read's operation nor
    /// upstream of it.
    OtherBody,
    /// A body read by index carrying other than one index per index
    /// of the family it reads: a node seat's indexed read's fault
    /// ([`crate::node::InputFault::IndexRank`]), at a selection's body,
    /// boxed: its seat would otherwise size every error carrying a
    /// selection fault.
    Input(Box<crate::node::InputFault>),
    /// An index of a mate side's body read that is no written count:
    /// the mate's member walk reads the member from the document, never
    /// from an evaluated value.
    SideIndex {
        /// The index's place, outermost first.
        k: usize,
    },
}

impl SelectionFault {
    /// **What a count fault's kind holds**: its entity kind and how many
    /// names, `None` for a fault that is not about the count.
    #[must_use]
    pub fn count_bound(&self) -> Option<(crate::names::EntityKind, SelectionCount)> {
        match self {
            Self::Count { kind, .. } => kind.selection(),
            Self::NotASelection { .. }
            | Self::Seat { .. }
            | Self::NotCanonical { .. }
            | Self::Kind { .. }
            | Self::Repeated { .. }
            | Self::OtherBody
            | Self::Input(_)
            | Self::SideIndex { .. } => None,
        }
    }
}

impl core::fmt::Display for SelectionFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotASelection { kind } => write!(f, "a {kind} is not a selection"),
            Self::Seat { entity } => {
                write!(
                    f,
                    "the seat reads no selection of {} {}",
                    entity.article(),
                    entity.noun()
                )
            }
            Self::Count { kind, count } => match kind.selection() {
                // A singleton's kind is its entity's noun ("an edge"); a
                // set's is "set of …".
                Some((entity, holds @ SelectionCount::One)) => write!(
                    f,
                    "{} {kind} holds {holds} name, not {count}",
                    entity.article()
                ),
                Some((_, holds)) => write!(f, "a {kind} holds {holds} name, not {count}"),
                None => write!(f, "a {kind} is not a selection"),
            },
            Self::OtherBody => f.write_str("the body named is not the body read"),
            Self::NotCanonical { at } => write!(
                f,
                "the edges are not sorted and deduplicated (names {at} and {} are out of order)",
                at + 1
            ),
            Self::Kind {
                at,
                found,
                expected,
            } => write!(
                f,
                "name {at} is {} {}, not {} {}",
                found.article(),
                found.noun(),
                expected.article(),
                expected.noun()
            ),
            Self::Repeated { first, again } => write!(f, "name {again} repeats name {first}"),
            Self::Input(fault) => write!(f, "{fault}"),
            Self::SideIndex { k } => write!(
                f,
                "index {k} of the side's body read is no written count — a mate side reads \
                 its member at a count written in the document"
            ),
        }
    }
}

impl VarDef {
    /// The kind this definition holds, `None` for an output, whose kind
    /// is its port's.
    #[must_use]
    pub fn kind(&self) -> Option<VarKind> {
        match self {
            Self::Free(free) => Some(VarKind::from(free.dim())),
            Self::Defined(expr) => Some(VarKind::from(expr.dim())),
            Self::Pose(def) => def.kind(),
            Self::Pose2(def) => Some(def.kind()),
            Self::Output { .. } | Self::Select(_) => None,
            Self::Pick(_) | Self::Source(_) => Some(VarKind::Body),
            Self::Index(_) => Some(VarKind::Count),
            Self::Sketched(sketched) => Some(VarKind::from(sketched.dim())),
            Self::Threads(_) => Some(VarKind::ThreadTable),
            Self::Size(_) => Some(VarKind::ThreadSize),
            Self::Text(_) => Some(VarKind::Text),
            Self::Font(_) => Some(VarKind::Font),
        }
    }

    /// The text, when the definition is one.
    #[must_use]
    pub fn text(&self) -> Option<&crate::Text> {
        match self {
            Self::Text(text) => Some(text),
            _ => None,
        }
    }

    /// The font, when the definition is one.
    #[must_use]
    pub fn font(&self) -> Option<&crate::Font> {
        match self {
            Self::Font(font) => Some(font),
            _ => None,
        }
    }

    /// The file that the definition holds.
    pub(crate) fn file(&self) -> Option<&crate::File> {
        match self {
            Self::Font(font) => Some(&font.file),
            Self::Free(_)
            | Self::Defined(_)
            | Self::Output { .. }
            | Self::Select(_)
            | Self::Pose(_)
            | Self::Pose2(_)
            | Self::Pick(_)
            | Self::Source(_)
            | Self::Index(_)
            | Self::Sketched(_)
            | Self::Threads(_)
            | Self::Size(_)
            | Self::Text(_) => None,
        }
    }

    /// **The expressions that define the variable**: a defined one's, an
    /// index's count, or the lengths of a written size.
    #[must_use]
    pub fn exprs(&self) -> Vec<&Expr> {
        match self {
            Self::Defined(expr) => vec![expr],
            Self::Index(index) => vec![&index.count],
            Self::Size(def) => crate::ThreadLength::ALL
                .into_iter()
                .filter_map(|which| def.size().written(which))
                .collect(),
            Self::Free(_)
            | Self::Output { .. }
            | Self::Select(_)
            | Self::Pose(_)
            | Self::Pose2(_)
            | Self::Pick(_)
            | Self::Source(_)
            | Self::Threads(_)
            | Self::Text(_)
            | Self::Font(_)
            | Self::Sketched(_) => Vec::new(),
        }
    }

    /// **How the variable is computed from others**; `None` where it is
    /// not: a free or a sketched one, an operation's output, a table, a text or
    /// a font, which read nothing, and a read of a body, which is that body.
    ///
    /// Every walk that follows a value through definitions asks here, so a
    /// new kind of definition is followed by all of them.
    pub(crate) fn computed(&self) -> Option<Computed> {
        match self {
            Self::Defined(_) | Self::Size(_) => Some(Computed::ByFormula),
            Self::Index(_) => Some(Computed::ByCount),
            Self::Pose(_) | Self::Pose2(_) => Some(Computed::AsPose),
            Self::Free(_)
            | Self::Output { .. }
            | Self::Threads(_)
            | Self::Text(_)
            | Self::Font(_)
            | Self::Sketched(_)
            | Self::Select(_)
            | Self::Pick(_)
            | Self::Source(_) => None,
        }
    }

    /// The sketched number, when the definition is one.
    #[must_use]
    pub fn sketched(&self) -> Option<&Sketched> {
        match self {
            Self::Sketched(sketched) => Some(sketched),
            _ => None,
        }
    }

    /// The table of threads, when the definition is one.
    #[must_use]
    pub fn threads(&self) -> Option<&crate::threads::ThreadTable> {
        match self {
            Self::Threads(table) => Some(table),
            _ => None,
        }
    }

    /// The thread's size, when the definition is one.
    #[must_use]
    pub fn size(&self) -> Option<&crate::threads::SizeDef> {
        match self {
            Self::Size(size) => Some(size),
            _ => None,
        }
    }

    /// The free variable, when the definition is one.
    #[must_use]
    pub fn free(&self) -> Option<&FreeVar> {
        match self {
            Self::Free(free) => Some(free),
            _ => None,
        }
    }

    /// The defining expression, when the definition is one.
    #[must_use]
    pub fn defined(&self) -> Option<&Expr> {
        match self {
            Self::Defined(expr) => Some(expr),
            _ => None,
        }
    }

    /// The selection, when the definition is one.
    #[must_use]
    pub fn select(&self) -> Option<&Select> {
        match self {
            Self::Select(select) => Some(select),
            _ => None,
        }
    }

    /// The pose definition, when the definition is one.
    #[must_use]
    pub fn pose(&self) -> Option<&crate::pose::PoseDef> {
        match self {
            Self::Pose(def) => Some(def),
            _ => None,
        }
    }

    /// The 2-D pose definition, when the definition is one.
    #[must_use]
    pub fn pose2(&self) -> Option<&crate::pose2::Pose2Def> {
        match self {
            Self::Pose2(def) => Some(def),
            _ => None,
        }
    }

    /// The index, when the definition is one.
    #[must_use]
    pub fn index(&self) -> Option<&Index> {
        match self {
            Self::Index(index) => Some(index),
            _ => None,
        }
    }

    /// The pick, when the definition is one.
    #[must_use]
    pub fn pick(&self) -> Option<&Pick> {
        match self {
            Self::Pick(pick) => Some(pick),
            _ => None,
        }
    }

    /// The body read, when the definition is a source.
    #[must_use]
    pub fn source(&self) -> Option<&crate::BodyRead<VarId>> {
        match self {
            Self::Source(read) => Some(read),
            _ => None,
        }
    }

    /// The operation and port, when the definition is an output.
    #[must_use]
    pub fn output(&self) -> Option<(crate::RecipeNodeId, u8)> {
        match *self {
            Self::Output { node, port } => Some((node, port)),
            Self::Free(_)
            | Self::Defined(_)
            | Self::Select(_)
            | Self::Pose(_)
            | Self::Pose2(_)
            | Self::Pick(_)
            | Self::Source(_)
            | Self::Index(_)
            | Self::Sketched(_)
            | Self::Threads(_)
            | Self::Size(_)
            | Self::Text(_)
            | Self::Font(_) => None,
        }
    }

    /// Bit-semantic equality: every float by its bits.
    #[must_use]
    pub fn bit_eq(&self, other: &VarDef) -> bool {
        match (self, other) {
            (Self::Free(a), Self::Free(b)) => a.bit_eq(b),
            (Self::Defined(a), Self::Defined(b)) => a.bit_eq(b),
            (Self::Index(a), Self::Index(b)) => a.bit_eq(b),
            (Self::Sketched(a), Self::Sketched(b)) => a.bit_eq(b),
            (Self::Size(a), Self::Size(b)) => a.bit_eq(b),
            (Self::Output { .. }, Self::Output { .. })
            | (Self::Select(_), Self::Select(_))
            | (Self::Pose(_), Self::Pose(_))
            | (Self::Pose2(_), Self::Pose2(_))
            | (Self::Pick(_), Self::Pick(_))
            | (Self::Source(_), Self::Source(_))
            | (Self::Text(_), Self::Text(_))
            | (Self::Font(_), Self::Font(_))
            // A table's lengths are positive numbers, so equal ones have
            // equal bits.
            | (Self::Threads(_), Self::Threads(_)) => self == other,
            (
                Self::Free(_)
                | Self::Defined(_)
                | Self::Output { .. }
                | Self::Select(_)
                | Self::Pose(_)
                | Self::Pose2(_)
                | Self::Pick(_)
                | Self::Source(_)
                | Self::Index(_)
                | Self::Sketched(_)
                | Self::Threads(_)
                | Self::Size(_)
                | Self::Text(_)
                | Self::Font(_),
                _,
            ) => false,
        }
    }
}

/// **A written definition**: free or defined by an expression — what a
/// declaration or an edit's lowering writes, and every variable's
/// definition but an operation's output, whose kind is its port's. Its
/// kind is its own, so [`Var::written`] pairs it with no other.
#[derive(Debug, Clone, PartialEq)]
pub enum WrittenDef {
    /// A free variable.
    Free(FreeVar),
    /// A variable defined by an expression over other variables.
    Defined(Expr),
    /// A selection of the stated kind.
    Select(VarKind, Select),
    /// A pose definition of the stated kind (a flip's is its read's).
    Pose(VarKind, crate::pose::PoseDef),
    /// A 2-D pose definition.
    Pose2(crate::pose2::Pose2Def),
    /// A pick, a `Body`.
    Pick(Pick),
    /// A source, a `Body`.
    Source(crate::BodyRead<VarId>),
    /// An index, a `Count`.
    Index(Index),
    /// A sketched number.
    Sketched(Sketched),
    /// A table of threads.
    Threads(crate::threads::ThreadTable),
    /// A thread's size.
    Size(crate::threads::SizeDef),
    /// A text.
    Text(crate::Text),
    /// A font.
    Font(crate::Font),
}

impl WrittenDef {
    /// The kind this definition holds.
    #[must_use]
    pub fn kind(&self) -> VarKind {
        match self {
            Self::Free(free) => VarKind::from(free.dim()),
            Self::Defined(expr) => VarKind::from(expr.dim()),
            Self::Select(kind, _) | Self::Pose(kind, _) => *kind,
            Self::Pose2(def) => def.kind(),
            Self::Pick(_) | Self::Source(_) => VarKind::Body,
            Self::Index(_) => VarKind::Count,
            Self::Sketched(sketched) => VarKind::from(sketched.dim()),
            Self::Threads(_) => VarKind::ThreadTable,
            Self::Size(_) => VarKind::ThreadSize,
            Self::Text(_) => VarKind::Text,
            Self::Font(_) => VarKind::Font,
        }
    }
}

impl From<WrittenDef> for VarDef {
    fn from(def: WrittenDef) -> Self {
        match def {
            WrittenDef::Free(free) => Self::Free(free),
            WrittenDef::Defined(expr) => Self::Defined(expr),
            WrittenDef::Select(_, select) => Self::Select(select),
            WrittenDef::Pose(_, def) => Self::Pose(def),
            WrittenDef::Pose2(def) => Self::Pose2(def),
            WrittenDef::Pick(pick) => Self::Pick(pick),
            WrittenDef::Source(read) => Self::Source(read),
            WrittenDef::Index(index) => Self::Index(index),
            WrittenDef::Sketched(sketched) => Self::Sketched(sketched),
            WrittenDef::Threads(table) => Self::Threads(table),
            WrittenDef::Size(size) => Self::Size(size),
            WrittenDef::Text(text) => Self::Text(text),
            WrittenDef::Font(font) => Self::Font(font),
        }
    }
}

/// **A variable's definition as an edit carries it** — the authored
/// twin of [`VarDef`]. A defining expression may read variables by
/// name; the edit door lowers each name to the variable it names and
/// stores the [`VarDef`].
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum VarDecl {
    /// A free variable.
    Free(FreeVar),
    /// A variable defined by an expression over other variables.
    Defined(crate::Formula),
    /// **An index** over `0..count` ([`VarDef::Index`]): a new binder's
    /// first index, or with `after` a further index of the binder that
    /// index is in, after it. A binder's yields are written by
    /// [`crate::DocEdit::SetYields`].
    Index {
        /// How many values it takes, a `Count`.
        count: crate::Formula,
        /// The index of the same binder it comes after, read as a lone
        /// variable.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        after: Option<crate::Formula>,
    },
    /// **A source** ([`VarDef::Source`]): a read of one body.
    Source(crate::BodyRead<crate::Formula>),
    /// **A table of threads** ([`VarDef::Threads`]).
    Threads(crate::threads::ThreadTable),
    /// **A thread's size** ([`VarDef::Size`]).
    Size {
        /// The table that it is a size of.
        table: VarRef,
        /// The size.
        size: Box<crate::threads::ThreadSize<crate::Formula>>,
    },
    /// **A text** ([`VarDef::Text`]).
    Text(crate::TextDecl),
    /// **A font** ([`VarDef::Font`]), its file's bytes included.
    Font(#[serde(with = "crate::text::whole")] crate::Font),
}

impl VarDecl {
    /// A variable defined by `expr`.
    #[must_use]
    pub fn defined(expr: crate::Formula) -> Self {
        Self::Defined(expr)
    }

    /// A source reading `body`.
    #[must_use]
    pub fn source(body: impl Into<crate::BodyRead<crate::Formula>>) -> Self {
        Self::Source(body.into())
    }

    /// The text `text`.
    #[must_use]
    pub fn text(text: impl Into<crate::TextDecl>) -> Self {
        Self::Text(text.into())
    }

    /// The size `size` in the table `table`.
    #[must_use]
    pub fn size(
        table: impl Into<VarRef>,
        size: crate::threads::ThreadSize<crate::Formula>,
    ) -> Self {
        Self::Size {
            table: table.into(),
            size: Box::new(size),
        }
    }

    /// The kind this definition holds.
    #[must_use]
    pub fn kind(&self) -> VarKind {
        match self {
            Self::Free(free) => VarKind::from(free.dim()),
            Self::Defined(expr) => VarKind::from(expr.dim()),
            Self::Index { .. } => VarKind::Count,
            Self::Source(_) => VarKind::Body,
            Self::Threads(_) => VarKind::ThreadTable,
            Self::Size { .. } => VarKind::ThreadSize,
            Self::Text(_) => VarKind::Text,
            Self::Font(_) => VarKind::Font,
        }
    }

    /// The dimension this definition holds; `None` for one that is no
    /// scalar.
    #[must_use]
    pub fn dim(&self) -> Option<Dimension> {
        self.kind().dimension()
    }
}

/// **An entry of an edit's fresh table** (VR6): a variable the edit
/// mints for its formulas to read as [`crate::Formula::fresh`], and the
/// name it is minted under, if any. An entry two readers share is named
/// (VR2): an unnamed variable has exactly one reader.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreshEntry {
    /// The name, unique within the document; none for an entry one
    /// reader reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<crate::VarName>,
    /// The definition.
    pub decl: VarDecl,
}

impl FreshEntry {
    /// An entry minted under `name`.
    #[must_use]
    pub fn named(name: crate::VarName, decl: impl Into<VarDecl>) -> Self {
        Self {
            name: Some(name),
            decl: decl.into(),
        }
    }
}

impl From<VarDecl> for FreshEntry {
    fn from(decl: VarDecl) -> Self {
        Self { name: None, decl }
    }
}

impl From<FreeVar> for FreshEntry {
    fn from(free: FreeVar) -> Self {
        VarDecl::Free(free).into()
    }
}

impl From<FreeVar> for VarDecl {
    fn from(free: FreeVar) -> Self {
        Self::Free(free)
    }
}

impl VarDecl {
    /// A stored definition re-authored: what the door stored, which
    /// lowers to itself. `None` for an output, which no edit declares,
    /// a selection, which a seat authors, and a sketched number, which
    /// [`crate::DocEdit::Sketch`] writes.
    #[must_use]
    pub fn authored(def: VarDef) -> Option<Self> {
        match def {
            VarDef::Free(free) => Some(Self::Free(free)),
            VarDef::Defined(expr) => Some(Self::Defined(crate::Formula::from(expr))),
            VarDef::Index(index) => Some(Self::Index {
                after: index
                    .after()
                    .map(|before| crate::Formula::var(before, Dimension::Count)),
                count: crate::Formula::from(index.count),
            }),
            VarDef::Source(body) => Some(Self::Source(crate::BodyRead {
                read: crate::Operand::Var(body.read),
                at: body
                    .at
                    .into_iter()
                    .map(|at| crate::Formula::var(at, Dimension::Count))
                    .collect(),
            })),
            VarDef::Threads(table) => Some(Self::Threads(table)),
            VarDef::Size(def) => {
                let authored =
                    |expr: &Expr| Ok::<_, core::convert::Infallible>(crate::Formula::from(expr));
                let Ok(size) = def.size().try_map(authored);
                Some(Self::size(def.table(), size))
            }
            // Written over the text it was, it keeps every identity.
            VarDef::Text(text) => Some(Self::text(text.as_str())),
            VarDef::Font(font) => Some(Self::Font(font)),
            VarDef::Output { .. }
            | VarDef::Select(_)
            | VarDef::Pose(_)
            | VarDef::Pose2(_)
            | VarDef::Pick(_)
            | VarDef::Sketched(_) => None,
        }
    }
}

/// **A variable**: its kind and its definition. A free or defined
/// variable's kind is its definition's ([`Var::written`] pairs them, and
/// the load door re-checks a file's pairing); an output's is its
/// port's ([`Var::output`], checked at load against the operation's
/// signature).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct Var {
    kind: VarKind,
    def: VarDef,
}

impl Var {
    /// The variable `def` defines, of `def`'s own kind.
    #[must_use]
    pub fn written(def: WrittenDef) -> Self {
        Self {
            kind: def.kind(),
            def: def.into(),
        }
    }

    /// **The world's space** ([`VarId::WORLD`]): the one output of the
    /// world, which every document holds from its creation.
    #[must_use]
    pub fn world() -> Self {
        Self::output(VarKind::Space, crate::RecipeNodeId::WORLD, 0)
    }

    /// **Port `port` of `node`**, of the port's kind `kind`.
    #[must_use]
    pub fn output(kind: VarKind, node: crate::RecipeNodeId, port: u8) -> Self {
        Self {
            kind,
            def: VarDef::Output { node, port },
        }
    }

    /// The kind, fixed at minting.
    #[must_use]
    pub fn kind(&self) -> VarKind {
        self.kind
    }

    /// The definition.
    #[must_use]
    pub fn def(&self) -> &VarDef {
        &self.def
    }

    /// The free variable, when the definition is one.
    #[must_use]
    pub fn free(&self) -> Option<&FreeVar> {
        self.def.free()
    }

    /// The selection, writable, when the definition is one: its kind
    /// stays.
    pub(crate) fn select_mut(&mut self) -> Option<&mut Select> {
        match &mut self.def {
            VarDef::Select(select) => Some(select),
            VarDef::Free(_)
            | VarDef::Defined(_)
            | VarDef::Output { .. }
            | VarDef::Pose(_)
            | VarDef::Pose2(_)
            | VarDef::Pick(_)
            | VarDef::Source(_)
            | VarDef::Index(_)
            | VarDef::Sketched(_)
            | VarDef::Threads(_)
            | VarDef::Size(_)
            | VarDef::Text(_)
            | VarDef::Font(_) => None,
        }
    }

    /// The variable of kind `kind` that `def` defines, as a file pairs
    /// them: the load door judges the pairing.
    pub(crate) fn saved(kind: VarKind, def: VarDef) -> Self {
        Self { kind, def }
    }

    /// **A binder's yields, those `held` alone** ([`IndexSeat::Binder`]),
    /// or its first where it holds none: a binder that yields nothing
    /// refuses what stands in it. No other definition has any.
    pub(crate) fn keep_yields(&mut self, held: impl Fn(VarId) -> bool) {
        if let VarDef::Index(Index {
            seat: IndexSeat::Binder { yields },
            ..
        }) = &mut self.def
        {
            if yields.iter().any(|&var| held(var)) {
                yields.retain(|&var| held(var));
            } else {
                yields.truncate(1);
            }
        }
    }

    /// The 2-D pose definition, writable, when the definition is one:
    /// its kind stays.
    pub(crate) fn pose2_mut(&mut self) -> Option<&mut crate::pose2::Pose2Def> {
        match &mut self.def {
            VarDef::Pose2(def) => Some(def),
            _ => None,
        }
    }

    /// Whether the stored kind is the definition's, which a file can
    /// break and no door can. An output's kind is its port's, which the
    /// load door's `OutputSignature` walk checks.
    pub(crate) fn kind_holds(&self) -> bool {
        self.def.kind().is_none_or(|kind| kind == self.kind)
    }

    /// Bit-semantic equality.
    #[must_use]
    pub fn bit_eq(&self, other: &Var) -> bool {
        self.kind == other.kind && self.def.bit_eq(&other.def)
    }
}

/// **A variable as an edit addresses it**: by id, or by the name the
/// document holds for it. The edit door resolves it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum VarRef {
    /// By identity.
    Id(VarId),
    /// By name.
    Name(crate::VarName),
}

impl From<VarId> for VarRef {
    fn from(id: VarId) -> Self {
        Self::Id(id)
    }
}

impl From<crate::VarName> for VarRef {
    fn from(name: crate::VarName) -> Self {
        Self::Name(name)
    }
}

/// The address as written: the name, or `variable <tag>`.
impl core::fmt::Display for VarRef {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Id(id) => write!(f, "variable {id}"),
            Self::Name(name) => write!(f, "{name}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{VarDef, VarKind};
    use crate::doc::FreeVar;
    use crate::expr::Dimension;

    #[test]
    fn a_kind_reads_at_the_dimension_it_came_from() {
        for dim in [
            Dimension::Length,
            Dimension::Angle,
            Dimension::Scalar,
            Dimension::Count,
        ] {
            assert_eq!(VarKind::from(dim).dimension(), Some(dim), "{dim}");
        }
        assert_eq!(
            VarDef::Free(FreeVar::Count { value: 3 }).kind(),
            Some(VarKind::Count)
        );
    }
}
