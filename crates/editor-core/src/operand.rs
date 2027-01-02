//! **An operand is a read** (D10, "reading is the only dependency"):
//! every operand field of a node holds the [`VarId`] of the variable it
//! reads — an operation's output ([`crate::VarDef::Output`]) — and is
//! addressed by the field it is ([`OperandSlot`], one arm of
//! [`crate::SlotId`]), typed by the kinds the field admits
//! ([`SlotKind`]).
//!
//! What a caller writes is an [`Operand`]: a node, which is sugar for
//! that node's one output (`Operand::Node`), a port spelled out, or a
//! variable by id or by name. The slot door
//! ([`crate::DocEdit::SetParam`] with a [`crate::SlotValue::Read`])
//! lowers it to the id the document stores. A read at a seat is an
//! operand and, where the seat takes one, a role or a member's indices
//! ([`SeatRead`]).

use crate::doc::VarName;
use crate::node::RecipeNodeId;
use crate::var::{VarId, VarKind};

/// **An operand as an author writes it**: what the edit door lowers to
/// the read a node stores.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Operand {
    /// A node, read through its one output (spec Q5): at a space seat
    /// its one `Space` output (`a.space`), at any other seat its one
    /// output that is no space, so a construction read whole is its
    /// body. A node with several such outputs — a revolve's body and
    /// axis, a split's two halves — refuses this spelling
    /// ([`crate::EditError::AmbiguousOutput`], naming its ports): the
    /// read names its port ([`Operand::Output`]).
    Node(RecipeNodeId),
    /// Port `port` of `node`'s signature.
    Output {
        /// The operation.
        node: RecipeNodeId,
        /// The port, an index into its signature.
        port: u8,
    },
    /// A variable, by id.
    Var(VarId),
    /// A variable, by name.
    Name(VarName),
    /// **A selection authored at this seat** (D10): the entities `names`
    /// names of the body `body` reads — a body, or one member of a
    /// family, `xs[i]`, whose names are the member's own. The door
    /// mints one anonymous selection variable of the seat's kind
    /// ([`crate::VarDef::Select`]) and the seat reads it, so a selection
    /// authored at two seats is two variables; a seat shares one by
    /// reading it by id or name.
    Select {
        /// The body read.
        body: Box<BodyRead<crate::Formula>>,
        /// The entities, by name.
        names: Vec<crate::names::StableName>,
    },
    /// **A pose defined at this seat** (D10): the door lowers its reads
    /// and formulas, mints one anonymous pose variable of the
    /// definition's kind ([`crate::VarDef::Pose`]) and the seat reads
    /// it, as a selection authored at a seat is minted there.
    Pose(Box<crate::pose::PoseDef<Operand, crate::Formula>>),
    /// **A line of the profile defined at this seat**, minted there as a
    /// pose is ([`crate::VarDef::Pose2`]): what a revolve turns about.
    Pose2(Box<crate::pose2::Pose2Def<crate::Formula>>),
    /// **A pick authored at this seat** (D10 `[placement.placement]`):
    /// one piece of the copy `placement` reads, by the path `of` to the
    /// piece's variable in the source ([`crate::var::Pick`]). The door
    /// mints one anonymous pick variable, as it mints a selection, so a
    /// pick authored at two seats is two variables.
    Pick {
        /// The copy read: a placement's or an instance's output.
        placement: Box<Operand>,
        /// The path to the piece, outermost first.
        of: Vec<VarId>,
    },
    /// **A source authored at this seat** (D10 `[placement.placement]`,
    /// VARIABLES VR4): a read of the body `body` reads — a body, a member
    /// `xs[k]`, a pick or another source. The door mints one anonymous
    /// source variable ([`crate::VarDef::Source`]) and the seat reads it,
    /// so a body placed at two seats this way is two sources; two
    /// placements share one by reading it by id or name.
    Source(Box<BodyRead<crate::Formula>>),
}

impl From<RecipeNodeId> for Operand {
    fn from(node: RecipeNodeId) -> Self {
        Self::Node(node)
    }
}

impl From<VarId> for Operand {
    fn from(var: VarId) -> Self {
        Self::Var(var)
    }
}

impl From<crate::pose2::Pose2Def<crate::Formula>> for Operand {
    fn from(def: crate::pose2::Pose2Def<crate::Formula>) -> Self {
        Self::Pose2(Box::new(def))
    }
}

impl From<&RecipeNodeId> for Operand {
    fn from(node: &RecipeNodeId) -> Self {
        Self::Node(*node)
    }
}

impl Operand {
    /// Port `port` of `node`.
    #[must_use]
    pub fn output(node: RecipeNodeId, port: u8) -> Self {
        Self::Output { node, port }
    }

    /// The names this operand authors a selection of, its body's
    /// included, each with the body it is read in.
    #[must_use]
    pub fn selected_names(
        &self,
    ) -> Vec<(&crate::BodyRead<crate::Formula>, &crate::names::StableName)> {
        match self {
            Self::Select { body, names } => {
                let mut held = body.read.selected_names();
                held.extend(names.iter().map(|name| (&**body, name)));
                held
            }
            Self::Pose(def) => def
                .reads()
                .into_iter()
                .flat_map(|(_, read, _, _)| read.selected_names())
                .collect(),
            Self::Pick { placement, .. } => placement.selected_names(),
            Self::Source(body) => body.read.selected_names(),
            Self::Pose2(_) | Self::Node(_) | Self::Output { .. } | Self::Var(_) | Self::Name(_) => {
                Vec::new()
            }
        }
    }

    /// **This operand with every name `scope` lowers lowered in a line's
    /// numbers** ([`crate::Formula::lower_held`]), any other operand as it
    /// is.
    pub(crate) fn lower_held(
        &self,
        scope: &impl Fn(&crate::VarName) -> Option<(VarId, crate::VarKind)>,
    ) -> Self {
        let Self::Pose2(def) = self else {
            return self.clone();
        };
        let Ok(held) = def.try_map(&mut |_, formula| {
            Ok::<_, core::convert::Infallible>(formula.lower_held(scope))
        });
        Self::Pose2(Box::new(held))
    }

    /// The pick of the piece `of` names in the copy `placement` reads.
    #[must_use]
    pub fn pick(placement: impl Into<Operand>, of: Vec<VarId>) -> Self {
        Self::Pick {
            placement: Box::new(placement.into()),
            of,
        }
    }

    /// A source reading the body `body` reads: a plain read, or one
    /// member of a family ([`BodyRead::indexed`]).
    #[must_use]
    pub fn source(body: impl Into<BodyRead<crate::Formula>>) -> Self {
        Self::Source(Box::new(body.into()))
    }

    /// The selection of `names` in the body `body` reads: a plain read,
    /// or one member of a family ([`BodyRead::indexed`]).
    #[must_use]
    pub fn select(
        body: impl Into<BodyRead<crate::Formula>>,
        names: Vec<crate::names::StableName>,
    ) -> Self {
        Self::Select {
            body: Box::new(body.into()),
            names,
        }
    }
}

impl core::fmt::Display for Operand {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Node(node) => write!(f, "node {node}"),
            Self::Output { node, port } => write!(f, "port {port} of node {node}"),
            Self::Var(var) => write!(f, "{var}"),
            Self::Name(name) => write!(f, "{name}"),
            Self::Select { body, names } => match body.at.len() {
                0 => write!(f, "the selection of {} names in {}", names.len(), body.read),
                _ => write!(
                    f,
                    "the selection of {} names in a member of {}",
                    names.len(),
                    body.read
                ),
            },
            Self::Pick { placement, of } => match of.as_slice() {
                [piece] => write!(f, "the pick of {piece} in {placement}"),
                _ => write!(f, "the pick of a {}-step path in {placement}", of.len()),
            },
            Self::Source(body) => match body.at.len() {
                0 => write!(f, "a source of {}", body.read),
                _ => write!(f, "a source of a member of {}", body.read),
            },
            Self::Pose2(def) => write!(f, "a {} defined here", def.kind()),
            Self::Pose(def) => match def.kind() {
                Some(kind) => write!(
                    f,
                    "{} {kind} defined here",
                    crate::sentence::article(&kind.to_string())
                ),
                None if matches!(def.as_ref(), crate::pose::PoseDef::Carried { .. }) => {
                    f.write_str("a carried pose defined here")
                }
                None if matches!(def.as_ref(), crate::pose::PoseDef::Cut { .. }) => {
                    f.write_str("a cut pose defined here")
                }
                None => f.write_str("a flipped pose defined here"),
            },
        }
    }
}

pub(crate) use geom_core::ordinal;

/// **An operand field's address** (spec Q7: named by field, never by
/// position): the operand half of a node's slot vocabulary, addressed
/// as [`crate::SlotId::Operand`].
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum OperandSlot {
    /// The profile an extrude, revolve or sweep reads.
    Profile,
    /// Section `i` of a loft.
    Section(usize),
    /// The path a sweep reads.
    Path,
    /// The open outline a screw closes about its axis
    /// ([`crate::ScrewStance::Around`]).
    Outline,
    /// The axis a circular rule turns about.
    Axis,
    /// The line, in its section's coordinates, that a revolve or a screw
    /// turns about.
    AxisLine,
    /// The frame a tube is built in or a profile is drawn on: the one
    /// operand kind a field of each reads, so one slot.
    Frame,
    /// The body a split cuts, or a closed shell hollows.
    Target,
    /// The edges a fillet or a chamfer blends.
    Selection,
    /// The faces a shell opens into rims.
    Open,
    /// The walls a draft turns.
    Walls,
    /// A draft's neutral plane.
    Neutral,
    /// The direction a draft's part is pulled in, or a release or a least
    /// draft is claimed along.
    Pull,
    /// The face a face frame is read off.
    Face,
    /// Traced face `i` of a profile drawn on a frame
    /// ([`crate::program::DrawnOn::faces`]).
    Traced(usize),
    /// The edge that picks out the hole written loop `i` of a profile is
    /// ([`crate::FaceLoop::Hole`]).
    HoleEdge(usize),
    /// One side of a placement's constraint: the face it is read off.
    Side {
        /// The constraint.
        constraint: crate::node::ConstraintId,
        /// Which side.
        side: crate::mate::MateSide,
    },
    /// The direction a placement's slide value runs along, read in its
    /// target space.
    Along {
        /// The value.
        constraint: crate::node::ConstraintId,
    },
    /// The axis a placement's spin value turns about, read in its target
    /// space.
    About {
        /// The value.
        constraint: crate::node::ConstraintId,
    },
    /// The body a placement copies.
    Source,
    /// Reference `i` of a measure, in argument order, under its
    /// primitive (which decides what the reference admits).
    Measured(crate::MeasureVerb, u8),
    /// Seat `i` of a clearance assertion ([`crate::Claim::Clearance`]):
    /// a body, or one face.
    Cleared(u8),
    /// The body a release is claimed of ([`crate::Claim::Releases`]),
    /// which the claim reads and does not build from.
    Released,
    /// The faces of a least draft claim ([`crate::Claim::LeastDraft`]): a
    /// selection, or a body for all of its faces.
    Leaning,
    /// A split's plane.
    Tool,
    /// The body a subtract cuts.
    From,
    /// Tool `i` of a subtract's spelled tool list.
    Cut(usize),
    /// The family a subtract's tool reads whole.
    Cuts,
    /// Member `i` of a union's or an intersect's spelled list.
    Member(usize),
    /// The family a union or an intersect reads whole.
    Members,
    /// What an assertion's value reads: a slot variable or an operand.
    Input,
    /// The copies a part projection picks one of.
    Of,
    /// The body a mirror reflects.
    Body,
    /// A mirror's plane.
    Plane,
    /// The space a placement places into, its target.
    Space,
}

impl OperandSlot {
    /// **Name `reference` of the selection read at this seat, as a
    /// person reads it**: `edge 2`, `open face 0`, `face`, `reference
    /// 1`, `3 side a`; `None` for a seat that reads no selection.
    #[must_use]
    pub(crate) fn selection_entry(self, reference: usize) -> Option<String> {
        match self {
            Self::Selection => Some(format!("edge {reference}")),
            Self::Open => Some(format!("open face {reference}")),
            Self::Walls => Some(format!("wall {reference}")),
            Self::Leaning => Some(format!("face {reference}")),
            Self::Face => Some("face".to_owned()),
            Self::Traced(i) => Some(format!("traced face {i}")),
            Self::HoleEdge(i) => Some(format!("hole edge of loop {i}")),
            Self::Measured(_, i) | Self::Cleared(i) => Some(format!("reference {i}")),
            Self::Side { constraint, side } => Some(format!("{constraint} side {}", side.name())),
            _ => None,
        }
    }

    /// The field as a reader says it.
    #[must_use]
    pub fn label(self) -> String {
        match self {
            Self::Profile => "profile".to_owned(),
            Self::Section(i) => format!("section {}", ordinal(i)),
            Self::Path => "path".to_owned(),
            Self::Outline => "outline".to_owned(),
            Self::Axis | Self::AxisLine => "axis".to_owned(),
            Self::Frame => "frame".to_owned(),
            Self::Target => "target".to_owned(),
            Self::Selection => "selection".to_owned(),
            Self::Open => "open faces".to_owned(),
            Self::Walls => "walls".to_owned(),
            Self::Neutral => "neutral plane".to_owned(),
            Self::Pull => "pull".to_owned(),
            Self::Face => "face".to_owned(),
            Self::Traced(i) => format!("traced face {}", ordinal(i)),
            Self::HoleEdge(i) => format!("hole edge of loop {}", ordinal(i)),
            Self::Side { constraint, side } => {
                format!("constraint {constraint} side {}", side.name())
            }
            Self::Along { constraint } => format!("constraint {constraint} direction"),
            Self::About { constraint } => format!("constraint {constraint} axis"),
            Self::Source => "source".to_owned(),
            Self::Measured(_, i) | Self::Cleared(i) => format!("reference {}", u16::from(i) + 1),
            Self::Released => "body".to_owned(),
            Self::Leaning => "faces".to_owned(),
            Self::Tool => "tool".to_owned(),
            Self::From => "from".to_owned(),
            Self::Cut(i) => format!("tool {}", ordinal(i)),
            Self::Cuts => "tools".to_owned(),
            Self::Member(i) => format!("member {}", ordinal(i)),
            Self::Members => "members".to_owned(),
            Self::Input => "input".to_owned(),
            Self::Of => "source".to_owned(),
            Self::Body => "body".to_owned(),
            Self::Plane => "plane".to_owned(),
            Self::Space => "target space".to_owned(),
        }
    }

    /// The kinds this field admits.
    #[must_use]
    pub fn kind(self) -> SlotKind {
        match self {
            Self::Profile | Self::Section(_) => SlotKind::Is(VarKind::Profile),
            Self::Path | Self::Outline => SlotKind::Is(VarKind::Path),
            Self::Axis => SlotKind::Is(VarKind::Axis),
            Self::AxisLine => SlotKind::Is(VarKind::Axis2),
            Self::Frame => SlotKind::Is(VarKind::Frame),
            Self::Tool | Self::Plane | Self::Neutral => SlotKind::Is(VarKind::Plane),
            Self::Target
            | Self::From
            | Self::Cut(_)
            | Self::Member(_)
            | Self::Body
            | Self::Released => SlotKind::Is(VarKind::Body),
            Self::Members | Self::Cuts | Self::Of => SlotKind::Is(VarKind::Bodies),
            Self::Space => SlotKind::Is(VarKind::Space),
            Self::Selection => SlotKind::Is(VarKind::Edges),
            Self::Open | Self::Walls => SlotKind::Is(VarKind::Faces),
            Self::Face | Self::Traced(_) => SlotKind::Is(VarKind::Face),
            Self::HoleEdge(_) => SlotKind::Is(VarKind::Edge),
            // A mate's pose, of whichever kind; the door asks that its
            // two sides agree (`MateFault::KindsDiffer`).
            Self::Side { .. } => SlotKind::Pose(crate::pose::PoseAdmits::Any),
            Self::Along { .. } | Self::Pull => SlotKind::Pose(crate::pose::PoseAdmits::Heading),
            Self::About { .. } => SlotKind::Is(VarKind::Axis),
            Self::Measured(verb, _) => SlotKind::Measured(verb),
            Self::Cleared(_) => SlotKind::Cleared,
            Self::Leaning => SlotKind::Leaning,
            // A placement copies one body (D10 `[repetition]`): a family
            // is placed member by member, `{k in xs: place(xs[k])}`.
            Self::Source => SlotKind::Is(VarKind::Body),
            Self::Input => SlotKind::Placeable,
        }
    }
}

impl OperandSlot {
    /// The word that agrees with the field's label ([`Self::label`]) as a
    /// sentence's subject: `one` for a label that names one thing, `many`
    /// for one that names several.
    #[must_use]
    pub fn agree(self, one: &'static str, many: &'static str) -> &'static str {
        match self {
            Self::Open | Self::Walls | Self::Leaning | Self::Cuts | Self::Members => many,
            _ => one,
        }
    }
}

impl core::fmt::Display for OperandSlot {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.label())
    }
}

/// **The kinds a slot admits** ([`crate::SlotId::kind`], total over
/// every slot): what a read in the slot may read, and what an
/// expression in a scalar slot lowers to a read of.
///
/// A scalar slot and an operand seat that holds one kind are
/// [`SlotKind::Is`]. One operand seat admits a set of kinds:
/// [`SlotKind::Placeable`] is exactly `{Body, Bodies}` (a placer places
/// one body or a list of them), and [`SlotKind::Measured`] the kinds
/// its primitive admits ([`crate::MeasureVerb::admits`]: one entity),
/// [`SlotKind::Cleared`] a body or a face, and [`SlotKind::Leaning`] a
/// body or a selection of faces. One scalar slot admits
/// every scalar kind by its address, [`SlotKind::Number`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum SlotKind {
    /// Exactly this kind: a seat's own, or a scalar slot's dimension.
    Is(VarKind),
    /// `Body` or `Bodies`.
    Placeable,
    /// What a reference of this primitive admits
    /// ([`crate::MeasureVerb::admits`]).
    Measured(crate::MeasureVerb),
    /// A clearance seat's: a `Body` (all of its faces) or a `Face`.
    Cleared,
    /// A least draft's faces: a `Body` (all of its faces) or a `Faces`.
    Leaning,
    /// Any kind an expression reads: a value claim's bound, whose kind
    /// is its value's ([`crate::SlotId::Bound`]).
    Number,
    /// What a pose definition's read admits beyond one kind
    /// ([`crate::pose::PoseAdmits::kinds`]).
    Pose(crate::pose::PoseAdmits),
}

impl SlotKind {
    /// Whether `var` may sit here, by its kind.
    #[must_use]
    pub fn admits(self, var: &crate::Var) -> bool {
        let kind = var.kind();
        match self {
            Self::Is(is) => kind == is,
            Self::Placeable => matches!(kind, VarKind::Body | VarKind::Bodies),
            Self::Measured(verb) => verb.admits(kind),
            Self::Cleared => matches!(kind, VarKind::Body | VarKind::Face),
            Self::Leaning => matches!(kind, VarKind::Body | VarKind::Faces),
            Self::Number => kind.dimension().is_some(),
            Self::Pose(admits) => admits.kinds().contains(&kind),
        }
    }

    /// **The kind a selection authored at this seat is minted at**
    /// ([`Operand::Select`]), given the entity kind its names name:
    /// the seat's own selection kind where it holds that entity, or at a
    /// seat admitting several, the singleton of that entity kind. `None`
    /// where the seat holds no selection of it.
    #[must_use]
    pub fn selection_kind(self, entity: crate::names::EntityKind) -> Option<VarKind> {
        use crate::names::EntityKind as E;
        match self {
            Self::Is(kind) => kind
                .selection()
                .is_some_and(|(held, _)| held == entity)
                .then_some(kind),
            // The singleton of the names' entity kind, whether or not
            // the primitive admits it: the door mints it and the read's
            // kind check refuses it as any seat's would.
            Self::Measured(_) | Self::Cleared => match entity {
                E::Face => Some(VarKind::Face),
                E::Edge => Some(VarKind::Edge),
                E::Vertex => Some(VarKind::Vertex),
                E::Body => None,
            },
            Self::Leaning => (entity == E::Face).then_some(VarKind::Faces),
            Self::Placeable | Self::Number => None,
            Self::Pose(admits) => {
                let kind = match entity {
                    E::Face => VarKind::Face,
                    E::Edge => VarKind::Edge,
                    E::Vertex => VarKind::Vertex,
                    E::Body => return None,
                };
                admits.kinds().contains(&kind).then_some(kind)
            }
        }
    }
}

impl core::fmt::Display for SlotKind {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Is(kind) => write!(f, "{} {kind}", crate::sentence::article(&kind.to_string())),
            Self::Placeable => f.write_str("a body or a list of bodies"),
            Self::Measured(verb) => f.write_str(&verb.admitted()),
            Self::Cleared => f.write_str("a body or a face"),
            Self::Leaning => f.write_str("a body or faces"),
            Self::Number => f.write_str("a number"),
            Self::Pose(admits) => {
                let said: Vec<String> = admits
                    .kinds()
                    .iter()
                    .map(|kind| {
                        let word = kind.to_string();
                        format!("{} {word}", crate::sentence::article(&word))
                    })
                    .collect();
                match said.as_slice() {
                    [init @ .., last] if !init.is_empty() => {
                        write!(f, "{} or {last}", init.join(", "))
                    }
                    _ => f.write_str(&said.concat()),
                }
            }
        }
    }
}

/// A mate side as its seat reads it: the `Face` selection of its name
/// in `at`'s body, or in the member of it the side reads
/// ([`BodyRead::member`]).
impl From<crate::SitedFace> for Operand {
    fn from(r: crate::SitedFace) -> Self {
        Self::select(BodyRead::member(r.at, &r.member), vec![r.name.into_name()])
    }
}

/// **A `Bodies` argument** (REFERENCES DM4; D10): the one argument a
/// union, an intersect and an assemble take, and a subtract's tool,
/// defined by index or by enumeration.
/// Every reader of a `Bodies` takes either form. A family inside a
/// spelled list is written as a splice, `[a, …xs]`, less any members it
/// leaves out, `[a, …xs less xs[k]]` ([`Spell::All`]); a family read in
/// a member's place is ill-typed at the door (`SlotVarKind`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(bound(serialize = "", deserialize = ""))]
pub enum Bodies<S: crate::expr::Slot> {
    /// A family, read whole: its members in index order, each named by
    /// its index under the one read.
    Family(BodyRead<S>),
    /// Reads spelled at the slot, in the order written, each member
    /// named by its own read.
    Spelled(Vec<Spell<S>>),
}

impl<S: crate::expr::Slot + Eq> Eq for Bodies<S> where S::Read: Eq {}

/// **One count of a key, and the index it is a count of** (DESIGN
/// `[repetition.keys]`). A key says which member of a family is meant,
/// and the family's indices can be nested, dropped or put in another
/// order without its reader being touched. So each count holds its index,
/// and the key names a member only where its indices are the family's, or
/// a row where they are the outermost of them ([`crate::Doc::key_fits`]).
///
/// A person writes a key by position, `xs[2]`, and the door that writes
/// the read fills each index in.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(bound(serialize = "", deserialize = ""), deny_unknown_fields)]
pub struct KeyCount<S: crate::expr::Slot> {
    /// The index: its id, or as authored `None` for the family's index at
    /// this count's place.
    pub of: S::Index,
    /// The count.
    pub count: S,
}

impl<S: crate::expr::Slot + Eq> Eq for KeyCount<S> {}

/// A count as a person writes it, by its place.
impl From<crate::Formula> for KeyCount<crate::Formula> {
    fn from(count: crate::Formula) -> Self {
        Self { of: None, count }
    }
}

impl<S: crate::expr::Slot> KeyCount<S> {
    /// This count in another slot form, its index by `index`.
    ///
    /// # Errors
    ///
    /// `f`'s.
    fn try_map<S2: crate::expr::Slot, E>(
        &self,
        index: S2::Index,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
    ) -> Result<KeyCount<S2>, E> {
        Ok(KeyCount {
            of: index,
            count: f(&self.count)?,
        })
    }
}

impl<S: crate::expr::Slot> KeyCount<S> {
    /// The index that the count is of; `None` where it is written by place.
    #[must_use]
    pub fn index(&self) -> Option<VarId> {
        self.of.into()
    }
}

/// **Whether counts of the indices `of`, in order, are a key of a family
/// over the indices `over`** (DESIGN `[repetition.keys]`): they are its
/// indices, or where a `row` may be read the outermost of them. A count of
/// no stated index is of the one at its place, and no counts are the key of
/// the family whole.
///
/// The one statement of the rule: the evaluation, the edit doors and every
/// reader of the document ask it.
#[must_use]
pub fn is_key_of(of: impl IntoIterator<Item = Option<VarId>>, over: &[VarId], row: bool) -> bool {
    let mut places = over.iter();
    let of_its = (of.into_iter())
        .all(|of| (places.next()).is_some_and(|&index| of.is_none_or(|of| of == index)));
    of_its && (row || places.len() == 0 || places.len() == over.len())
}

/// **Where a key stands in a node** ([`crate::Node::try_map_slots`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct KeySeat {
    /// The body seat.
    pub seat: OperandSlot,
    /// Which key the splice there leaves out, from 0; `None` for the key
    /// of what is read.
    pub left_out: Option<usize>,
}

impl core::fmt::Display for KeySeat {
    /// What is read by the key, as a sentence's subject.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let seat = self.seat;
        match self.left_out {
            Some(k) => write!(f, "left-out member {} at its {seat}", ordinal(k)),
            None => write!(f, "the read at its {seat}"),
        }
    }
}

impl BodyRead<VarId> {
    /// **Whether this reads a member at `indices` themselves**, `xs[k]` with
    /// `k` the family's index: each count one of them, in their order, and of
    /// that index.
    #[must_use]
    pub(crate) fn is_at(&self, indices: &[VarId]) -> bool {
        self.at.len() == indices.len()
            && (self.at.iter().zip(indices)).all(|(at, &index)| (at.of, at.count) == (index, index))
    }
}

/// `key` in another slot form: the indices of its counts by `keys`, handed
/// its seat and the read, mapped, that it is a key of, and then each count by `f`.
fn try_map_key<S: crate::expr::Slot, S2: crate::expr::Slot, E>(
    at: KeySeat,
    read: &S2::Read,
    key: &[KeyCount<S>],
    f: &mut impl FnMut(&S) -> Result<S2, E>,
    keys: &mut impl FnMut(KeySeat, &S2::Read, &[KeyCount<S>]) -> Result<Vec<S2::Index>, E>,
) -> Result<Vec<KeyCount<S2>>, E> {
    if key.is_empty() {
        return Ok(Vec::new());
    }
    let indices = keys(at, read, key)?;
    assert_eq!(
        indices.len(),
        key.len(),
        "one index for each count of a key"
    );
    (key.iter().zip(indices))
        .map(|(count, index)| count.try_map(index, f))
        .collect()
}

/// **Whether the key `key` covers the key `other` of one family**: it is a
/// prefix of it, outermost index first (D10 `[repetition]`: "`xs[i, j]` of a
/// grid, while `xs[i]` is row `i`"). So a member's key covers that member
/// alone, a shorter key every member and every row under it, and the empty
/// key all of the family. `same` says when two indices are one.
///
/// The one statement of the rule: every reader of a key asks it, by the
/// values it knows the indices by.
pub fn key_covers<A, B>(key: &[A], other: &[B], same: impl Fn(&A, &B) -> bool) -> bool {
    key.len() <= other.len() && key.iter().zip(other).all(|(a, b)| same(a, b))
}

/// Whether two keys of one family name a member in common: one of them
/// covers the other ([`key_covers`]).
pub(crate) fn keys_meet<A>(a: &[A], b: &[A], same: impl Fn(&A, &A) -> bool) -> bool {
    key_covers(a, b, &same) || key_covers(b, a, &same)
}

/// **One entry of a spelled list** ([`Bodies::Spelled`]): one body, or
/// a family spliced in, `…xs` (D10 `[repetition]`), its members in index
/// order at the splice's place, less those it leaves out by key,
/// `…xs less xs[k]`.
///
/// **A key shorter than the family's is a row** (D10 `[repetition]`:
/// "`xs[i, j]` of a grid, while `xs[i]` is row `i`"): a prefix, outermost
/// index first, that names every member under it. So `…g[i]` splices one
/// row of a grid in, `…g less g[i]` all but one, and both follow the inner
/// count. A row the outer indices reach is there with no member in it.
///
/// Serialized and debug-printed as the bare read for one body, and as
/// `{"All": …}` (debug `…read`) for a splice, with the keys it leaves
/// out beside it (`"less": [[…], …]`) where there are any, so a list of
/// single bodies is spelled as a list of reads.
#[derive(Clone, PartialEq)]
pub enum Spell<S: crate::expr::Slot> {
    /// One body.
    One(BodyRead<S>),
    /// A family's every member but those at the keys of `less`.
    All {
        /// The family, or by a key shorter than its members' a row of
        /// it.
        family: BodyRead<S>,
        /// The keys left out, each a member's, one `Count` per index of
        /// the family, outermost first, as a member read's is
        /// ([`BodyRead::at`]), or a row's, fewer: none for `…xs`. A key is
        /// the family's own, in a row too, so the members that stay keep
        /// their keys and names, and a key that names no member and no row
        /// of what is spliced leaves the reader unresolved. No key is
        /// written twice, by itself or within a row
        /// ([`crate::InputFault::LeftOutTwice`]).
        less: Vec<Vec<KeyCount<S>>>,
    },
}

impl<S: crate::expr::Slot + Eq> Eq for Spell<S> where S::Read: Eq {}

impl<S: crate::expr::Slot> Spell<S> {
    /// A family's every member, `…family`.
    #[must_use]
    pub fn all(family: impl Into<BodyRead<S>>) -> Self {
        Self::All {
            family: family.into(),
            less: Vec::new(),
        }
    }

    /// **The entry for `read`**: the splice `…read` where `splice`, the
    /// read itself otherwise. The one spelling of "a yield is spliced,
    /// anything else is read" ([`crate::Doc::spell`] decides `splice`).
    pub fn of(read: BodyRead<S>, splice: bool) -> Self {
        if splice {
            Self::all(read)
        } else {
            Self::One(read)
        }
    }

    /// The read, whichever entry it is.
    pub fn read(&self) -> &BodyRead<S> {
        match self {
            Self::One(read) | Self::All { family: read, .. } => read,
        }
    }

    /// [`Self::read`], writable.
    pub fn read_mut(&mut self) -> &mut BodyRead<S> {
        match self {
            Self::One(read) | Self::All { family: read, .. } => read,
        }
    }

    /// Whether this entry splices a family in.
    #[must_use]
    pub fn is_splice(&self) -> bool {
        matches!(self, Self::All { .. })
    }

    /// The keys of the members a splice leaves out; none for one body.
    #[must_use]
    pub fn left_out(&self) -> &[Vec<KeyCount<S>>] {
        match self {
            Self::One(_) => &[],
            Self::All { less, .. } => less,
        }
    }

    /// **Whether this entry lists the member at the index values
    /// `member`** of the family it reads: the one a member read names, and
    /// every one of a family, or of a row of it, but those left out
    /// ([`key_covers`]). `value` answers a key's index values, as its reader
    /// knows them: evaluated, at a document's nominal, or as written, and
    /// none for a key that names no member of the family
    /// ([`crate::Doc::key_fits`]). `None` where a key that has none decides
    /// it.
    ///
    /// The one answer to "which members does this entry list", for the
    /// at-rest checks, the walk of a mate's names and the viewer.
    /// Evaluation, which refuses a key that names no member, removes the
    /// places it has found (`eval::wire`).
    pub fn lists<V: PartialEq>(
        &self,
        member: &[V],
        value: impl Fn(&[KeyCount<S>]) -> Option<Vec<V>>,
    ) -> Option<bool> {
        match self {
            Self::One(read) if read.is_indexed() => value(&read.at).map(|at| at == member),
            Self::One(_) => Some(true),
            Self::All { family, less } => {
                let under = |key: &[KeyCount<S>]| {
                    value(key).map(|at| key_covers(&at, member, |a, b| a == b))
                };
                let row = under(&family.at);
                let out: Vec<Option<bool>> = less.iter().map(|key| under(key)).collect();
                if row == Some(false) || out.contains(&Some(true)) {
                    Some(false)
                } else {
                    (row.is_some() && !out.contains(&None)).then_some(true)
                }
            }
        }
    }

    /// **This entry over another read**, the members it leaves out kept.
    #[must_use]
    pub fn reading(mut self, read: BodyRead<S>) -> Self {
        *self.read_mut() = read;
        self
    }

    /// **The `Count` slots of entry `entry`, at `seat`**: its read's
    /// indices ([`crate::SlotId::Index`]), then each left-out key's
    /// ([`crate::SlotId::LeftOut`]).
    fn rows(&self, (entry, seat): (u32, OperandSlot)) -> Vec<(crate::SlotId, &S)> {
        let less = (0u32..).zip(self.left_out()).flat_map(|(key, at)| {
            (0u32..)
                .zip(at)
                .map(move |(k, e)| (crate::SlotId::LeftOut { entry, key, k }, &e.count))
        });
        (self.read().rows().into_iter())
            .map(|(k, e)| (crate::SlotId::Index { seat, k }, e))
            .chain(less)
            .collect()
    }

    /// [`Self::rows`], writable.
    fn rows_mut(&mut self, (entry, seat): (u32, OperandSlot)) -> Vec<(crate::SlotId, &mut S)> {
        let (read, less) = match self {
            Self::One(read) => (read, &mut [][..]),
            Self::All { family, less } => (family, less.as_mut_slice()),
        };
        let less = (0u32..).zip(less).flat_map(|(key, at)| {
            (0u32..)
                .zip(at)
                .map(move |(k, e)| (crate::SlotId::LeftOut { entry, key, k }, &mut e.count))
        });
        (read.rows_mut().into_iter())
            .map(|(k, e)| (crate::SlotId::Index { seat, k }, e))
            .chain(less)
            .collect()
    }

    /// This entry in another slot form, by [`BodyRead::try_map`]'s rule:
    /// its read's variable by `read`, then each index and each left-out
    /// key's by `f`, in [`Self::rows`]' order, the index that each is a
    /// count of by `keys`.
    ///
    /// # Errors
    ///
    /// The first refusal of `read`, `f` or `keys`.
    pub fn try_map_slots<S2: crate::expr::Slot, E>(
        &self,
        seat: OperandSlot,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(OperandSlot, &S::Read) -> Result<S2::Read, E>,
        keys: &mut impl FnMut(KeySeat, &S2::Read, &[KeyCount<S>]) -> Result<Vec<S2::Index>, E>,
    ) -> Result<Spell<S2>, E> {
        Ok(match self {
            Self::One(one) => Spell::One(one.try_map(seat, f, read, keys)?),
            Self::All { family, less } => {
                let family = family.try_map(seat, f, read, keys)?;
                let less = less
                    .iter()
                    .enumerate()
                    .map(|(i, key)| {
                        let left_out = Some(i);
                        try_map_key(KeySeat { seat, left_out }, &family.read, key, f, keys)
                    })
                    .collect::<Result<_, _>>()?;
                Spell::All { family, less }
            }
        })
    }
}

impl<S: crate::expr::Slot> core::fmt::Debug for Spell<S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::One(read) => read.fmt(f),
            Self::All { family, less } if less.is_empty() => write!(f, "…{family:?}"),
            Self::All { family, less } => write!(f, "…{family:?} less {less:?}"),
        }
    }
}

/// The keys of a splice's map, in the order written.
const SPLICE: [&str; 2] = ["All", "less"];

impl<S: crate::expr::Slot> serde::Serialize for Spell<S> {
    fn serialize<Z: serde::Serializer>(&self, ser: Z) -> Result<Z::Ok, Z::Error> {
        use serde::ser::SerializeMap as _;
        match self {
            Self::One(read) => read.serialize(ser),
            Self::All { family, less } => {
                let [all, left_out] = SPLICE;
                let mut map = ser.serialize_map(Some(1 + usize::from(!less.is_empty())))?;
                map.serialize_entry(all, family)?;
                if !less.is_empty() {
                    map.serialize_entry(left_out, less)?;
                }
                map.end()
            }
        }
    }
}

/// One forward pass, no retry (`persist::refusal`'s premise): a string
/// is the bare read, handed whole to the read's own deserializer; a map
/// whose first key is `All` is a splice, its value the family, and
/// `less` after it the keys it leaves out; any other map is the bare
/// read spelled out, handed on whole with its first key ([`Prepended`]).
impl<'de, S: crate::expr::Slot> serde::Deserialize<'de> for Spell<S> {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        use serde::de::value::MapAccessDeserializer;
        use serde::de::{Error as _, MapAccess, Visitor};

        struct Entry<S>(core::marker::PhantomData<S>);

        impl<'de, S: crate::expr::Slot> Visitor<'de> for Entry<S> {
            type Value = Spell<S>;
            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str(
                    "a read, or a splice of one (`{\"All\": …}`, with `\"less\"` or without)",
                )
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                <BodyRead<S> as serde::Deserialize>::deserialize(Spelled::<E>(
                    v,
                    core::marker::PhantomData,
                ))
                .map(Spell::One)
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let [all, left_out] = SPLICE;
                let Some(first) = map.next_key::<String>()? else {
                    return <BodyRead<S> as serde::Deserialize>::deserialize(
                        MapAccessDeserializer::new(map),
                    )
                    .map(Spell::One);
                };
                if first != all {
                    let rest = Prepended {
                        first: Some(first),
                        rest: map,
                    };
                    return <BodyRead<S> as serde::Deserialize>::deserialize(
                        MapAccessDeserializer::new(rest),
                    )
                    .map(Spell::One);
                }
                let family = map.next_value::<BodyRead<S>>()?;
                let mut less = None;
                while let Some(key) = map.next_key::<String>()? {
                    if key != left_out {
                        return Err(A::Error::unknown_field(&key, &SPLICE));
                    }
                    if less
                        .replace(map.next_value::<Vec<Vec<KeyCount<S>>>>()?)
                        .is_some()
                    {
                        return Err(A::Error::duplicate_field(left_out));
                    }
                }
                Ok(Spell::All {
                    family,
                    less: less.unwrap_or_default(),
                })
            }
        }

        de.deserialize_any(Entry(core::marker::PhantomData))
    }
}

impl<S: crate::expr::Slot> From<BodyRead<S>> for Spell<S> {
    fn from(read: BodyRead<S>) -> Self {
        Self::One(read)
    }
}

/// **The seats a [`Bodies`] argument's reads sit in**: the one a family
/// read whole sits in, and the one spelled read `i` sits in. A union's,
/// an intersect's and an assemble's are [`Self::MEMBERS`]; a subtract's
/// tool's are [`Self::CUTS`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct Seats {
    whole: OperandSlot,
    each: fn(usize) -> OperandSlot,
}

impl Seats {
    /// A union's, an intersect's and an assemble's members.
    pub(crate) const MEMBERS: Self = Self {
        whole: OperandSlot::Members,
        each: OperandSlot::Member,
    };
    /// A subtract's tools.
    pub(crate) const CUTS: Self = Self {
        whole: OperandSlot::Cuts,
        each: OperandSlot::Cut,
    };

    /// The seat under `self` of the read [`Self::MEMBERS`] seats at
    /// `member`.
    pub(crate) fn of(self, member: OperandSlot) -> OperandSlot {
        match member {
            OperandSlot::Member(i) => (self.each)(i),
            _ => self.whole,
        }
    }
}

impl<S: crate::expr::Slot> Bodies<S> {
    /// **A list of single bodies**, spelled in the order given.
    #[must_use]
    pub fn spelled(reads: Vec<BodyRead<S>>) -> Self {
        Self::Spelled(reads.into_iter().map(Spell::One).collect())
    }

    /// One body spelled on its own; a family is spliced with
    /// [`Spell::all`].
    #[must_use]
    pub fn one(read: BodyRead<S>) -> Self {
        Self::Spelled(vec![Spell::One(read)])
    }

    /// **The entries of the list**: as spelled, and a family read whole
    /// as its one splice, `…xs`, which it reads alike.
    #[must_use]
    pub fn entries(&self) -> std::borrow::Cow<'_, [Spell<S>]> {
        match self {
            Self::Family(read) => vec![Spell::all(read.clone())].into(),
            Self::Spelled(entries) => entries.into(),
        }
    }

    /// The reads, with the operand slot each sits in, in list order,
    /// at a union's, an intersect's or an assemble's member seats.
    pub fn seated(&self) -> Vec<(OperandSlot, &BodyRead<S>)> {
        self.seated_in(Seats::MEMBERS)
    }

    /// The reads, with the operand slot each sits in under `seats`, in
    /// list order.
    pub(crate) fn seated_in(&self, seats: Seats) -> Vec<(OperandSlot, &BodyRead<S>)> {
        match self {
            Self::Family(read) => vec![(seats.whole, read)],
            Self::Spelled(entries) => entries
                .iter()
                .enumerate()
                .map(|(i, entry)| ((seats.each)(i), entry.read()))
                .collect(),
        }
    }

    /// [`Self::seated_in`], writable.
    pub(crate) fn seated_mut_in(&mut self, seats: Seats) -> Vec<(OperandSlot, &mut BodyRead<S>)> {
        match self {
            Self::Family(read) => vec![(seats.whole, read)],
            Self::Spelled(entries) => entries
                .iter_mut()
                .enumerate()
                .map(|(i, entry)| ((seats.each)(i), entry.read_mut()))
                .collect(),
        }
    }

    /// The spelled entry at `seat` under `seats`, `None` where none sits
    /// there.
    pub(crate) fn entry_in(&self, seats: Seats, seat: OperandSlot) -> Option<&Spell<S>> {
        let (Self::Spelled(entries), OperandSlot::Member(i) | OperandSlot::Cut(i)) = (self, seat)
        else {
            return None;
        };
        entries.get(i).filter(|_| (seats.each)(i) == seat)
    }

    /// The read at `seat` under `seats`, `None` where no read sits there.
    pub(crate) fn read_in(&self, seats: Seats, seat: OperandSlot) -> Option<&BodyRead<S>> {
        match self {
            Self::Family(read) => (seat == seats.whole).then_some(read),
            Self::Spelled(_) => self.entry_in(seats, seat).map(Spell::read),
        }
    }

    /// **The members the family read at `seat` under `seats` leaves
    /// out**, by key: `Some` where a family is read there, as the whole
    /// argument or spliced in, and `None` where one body is.
    pub(crate) fn family_in(&self, seats: Seats, seat: OperandSlot) -> Option<&[Vec<KeyCount<S>>]> {
        match self {
            Self::Family(_) => (seat == seats.whole).then_some(&[][..]),
            Self::Spelled(_) => self
                .entry_in(seats, seat)
                .filter(|entry| entry.is_splice())
                .map(Spell::left_out),
        }
    }

    /// **The list's `Count` slots under `seats`**, entry by entry
    /// ([`Spell::rows`]).
    pub(crate) fn rows(&self, seats: Seats) -> Vec<(crate::SlotId, &S)> {
        match self {
            Self::Family(read) => (read.rows().into_iter())
                .map(|(k, e)| {
                    let seat = seats.whole;
                    (crate::SlotId::Index { seat, k }, e)
                })
                .collect(),
            Self::Spelled(entries) => ((0u32..).zip(entries).enumerate())
                .flat_map(|(i, (at, entry))| entry.rows((at, (seats.each)(i))))
                .collect(),
        }
    }

    /// [`Self::rows`], writable.
    pub(crate) fn rows_mut(&mut self, seats: Seats) -> Vec<(crate::SlotId, &mut S)> {
        match self {
            Self::Family(read) => (read.rows_mut().into_iter())
                .map(|(k, e)| {
                    let seat = seats.whole;
                    (crate::SlotId::Index { seat, k }, e)
                })
                .collect(),
            Self::Spelled(entries) => ((0u32..).zip(entries).enumerate())
                .flat_map(|(i, (at, entry))| entry.rows_mut((at, (seats.each)(i))))
                .collect(),
        }
    }

    /// The reads, in list order.
    pub fn reads(&self) -> impl Iterator<Item = &BodyRead<S>> {
        let (family, spelled) = match self {
            Self::Family(read) => (Some(read), &[][..]),
            Self::Spelled(entries) => (None, entries.as_slice()),
        };
        family.into_iter().chain(spelled.iter().map(Spell::read))
    }

    /// The same argument, each read mapped through `f` with its seat
    /// under `seats`, in list order, and the members a splice leaves out
    /// kept; the first error stops it.
    ///
    /// # Errors
    ///
    /// Whatever `f` refuses first.
    pub(crate) fn try_map_reads<E>(
        &self,
        seats: Seats,
        mut f: impl FnMut(OperandSlot, &BodyRead<S>) -> Result<BodyRead<S>, E>,
    ) -> Result<Self, E> {
        let mut mapped = self.clone();
        for (seat, read) in mapped.seated_mut_in(seats) {
            *read = f(seat, read)?;
        }
        Ok(mapped)
    }

    /// This argument in another slot form, entry by entry
    /// ([`Spell::try_map_slots`]), each at its seat under `seats`.
    ///
    /// # Errors
    ///
    /// The first refusal of `read`, `f` or `keys`.
    pub(crate) fn try_map_slots<S2: crate::expr::Slot, E>(
        &self,
        seats: Seats,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(OperandSlot, &S::Read) -> Result<S2::Read, E>,
        keys: &mut impl FnMut(KeySeat, &S2::Read, &[KeyCount<S>]) -> Result<Vec<S2::Index>, E>,
    ) -> Result<Bodies<S2>, E> {
        Ok(match self {
            Self::Family(family) => Bodies::Family(family.try_map(seats.whole, f, read, keys)?),
            Self::Spelled(entries) => Bodies::Spelled(
                entries
                    .iter()
                    .enumerate()
                    .map(|(i, entry)| entry.try_map_slots((seats.each)(i), f, read, keys))
                    .collect::<Result<_, _>>()?,
            ),
        })
    }
}

/// **A read at a body seat** (REFERENCES DM3): the variable read, and
/// one `Count` per index of the family it reads (VR4), each with the index
/// it is for ([`KeyCount`]), when the read picks one member: `xs[i]`.
/// A plain read carries no index. An indexed read is not a variable:
/// it reads the family `xs`, and an operation keys the member's names
/// by `xs` (DM4).
///
/// `S` is the node's slot form, so the stored read holds the family's
/// [`VarId`] and each index's variable, and the authored one an
/// [`Operand`] and each index's [`crate::Formula`]. Each index is a
/// slot of its node ([`crate::SlotId::Index`]).
///
/// Serialized as the bare read when it carries no index, and as
/// `{"read": …, "at": [...]}` otherwise, and debug-printed the same
/// way: a plain read as its read.
#[derive(Clone, PartialEq)]
pub struct BodyRead<S: crate::expr::Slot> {
    /// The variable read: a body, or for an indexed read the family.
    pub read: S::Read,
    /// One `Count` per index of the family, outermost first, empty for a
    /// plain read.
    pub at: Vec<KeyCount<S>>,
}

impl<S: crate::expr::Slot> BodyRead<S> {
    /// A plain read of `read`.
    #[must_use]
    pub fn plain(read: impl Into<S::Read>) -> Self {
        Self {
            read: read.into(),
            at: Vec::new(),
        }
    }

    /// One member of the family `read`, at one count per index of the
    /// family, each with its index.
    #[must_use]
    pub fn keyed(read: impl Into<S::Read>, at: Vec<KeyCount<S>>) -> Self {
        Self {
            read: read.into(),
            at,
        }
    }

    /// Whether the read picks one member of a family.
    #[must_use]
    pub fn is_indexed(&self) -> bool {
        !self.at.is_empty()
    }

    /// Whether the read picks one member of a family: a read of a
    /// member, not of the variable whole.
    #[must_use]
    pub fn is_member(&self) -> bool {
        self.is_indexed()
    }

    /// The kinds the variable read may have at `seat`: the seat's own
    /// for a plain read, a family for an indexed one.
    #[must_use]
    pub fn kind(&self, seat: OperandSlot) -> SlotKind {
        if self.is_member() {
            SlotKind::Is(VarKind::Bodies)
        } else {
            seat.kind()
        }
    }

    /// The indices, each with its position, shared.
    pub fn rows(&self) -> Vec<(usize, &S)> {
        self.at.iter().map(|at| &at.count).enumerate().collect()
    }

    /// The indices, each with its position, exclusive.
    pub fn rows_mut(&mut self) -> Vec<(usize, &mut S)> {
        (self.at.iter_mut().map(|at| &mut at.count))
            .enumerate()
            .collect()
    }

    /// This read in another slot form: the read by `read` (handed its
    /// seat), each count by `f` and the index that it is for by `keys`.
    ///
    /// # Errors
    ///
    /// The first refusal of `read`, `f` or `keys`.
    pub fn try_map<S2: crate::expr::Slot, E>(
        &self,
        seat: OperandSlot,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(OperandSlot, &S::Read) -> Result<S2::Read, E>,
        keys: &mut impl FnMut(KeySeat, &S2::Read, &[KeyCount<S>]) -> Result<Vec<S2::Index>, E>,
    ) -> Result<BodyRead<S2>, E> {
        let left_out = None;
        let read = read(seat, &self.read)?;
        let at = try_map_key(KeySeat { seat, left_out }, &read, &self.at, f, keys)?;
        Ok(BodyRead { read, at })
    }
}

impl Spell<crate::Formula> {
    /// **A family less the members at `less`**, `…xs less xs[k]`, each
    /// key one `Count` per index of the family, or fewer for a row, as a
    /// person writes it: by position.
    #[must_use]
    pub fn less(
        family: impl Into<BodyRead<crate::Formula>>,
        less: Vec<Vec<crate::Formula>>,
    ) -> Self {
        let written = |key: Vec<crate::Formula>| key.into_iter().map(KeyCount::from).collect();
        Self::All {
            family: family.into(),
            less: less.into_iter().map(written).collect(),
        }
    }
}

impl BodyRead<crate::Formula> {
    /// One member of the family `read`, at one index per index of the
    /// family, as a person writes it, by position: `xs[i]` is
    /// `BodyRead::indexed(xs, vec![i])`.
    #[must_use]
    pub fn indexed(read: impl Into<Operand>, at: Vec<crate::Formula>) -> Self {
        Self::keyed(read, at.into_iter().map(KeyCount::from).collect())
    }

    /// **This read as a placement reads it** (VARIABLES VR4): through a
    /// source, written in place unless it is one already. The index of a
    /// member read stays the placement's own.
    #[must_use]
    pub fn sourced(self) -> Self {
        Self {
            read: match self.read {
                read @ Operand::Source(_) => read,
                read => Operand::source(Self::plain(read)),
            },
            at: self.at,
        }
    }

    /// **One member of the family `read`, at the index values `member`**
    /// written as counts (`xs[i]`); the plain read where `member` is
    /// empty. The one spelling of a member read at known values.
    #[must_use]
    pub fn member(read: impl Into<Operand>, member: &[u32]) -> Self {
        Self::indexed(
            read,
            member
                .iter()
                .map(|&value| crate::Formula::count(i64::from(value)))
                .collect(),
        )
    }

    /// **The index values this read writes as counts `doc` holds**, one
    /// per index: `Some(vec![])` for a plain read, `None` where an index
    /// is an expression an evaluation would value, or a count no `u32`
    /// holds. One rule with a stored read's ([`crate::edit::written_index`]):
    /// a count literal, or a read of a free count. `None` too for a key of
    /// other indices than those of what is read ([`is_key_of`]).
    #[must_use]
    pub fn written_member<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
    ) -> Option<Vec<u32>> {
        let by_place = self.at.iter().all(|at| at.index().is_none());
        let fits = |read| doc.key_fits(read, &self.at, false);
        if !by_place && !doc.authored_var(&self.read).is_some_and(fits) {
            return None;
        }
        self.at
            .iter()
            .map(|at| crate::edit::written_index(doc, &at.count))
            .collect()
    }
}

impl<S: crate::expr::Slot + Eq> Eq for BodyRead<S> where S::Read: Eq {}

impl<S: crate::expr::Slot> core::fmt::Debug for BodyRead<S> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // A plain read dumps as the bare read, as it serializes.
        let Self { read, at } = self;
        if at.is_empty() {
            return read.fmt(f);
        }
        f.debug_struct("BodyRead")
            .field("read", read)
            .field("at", at)
            .finish()
    }
}

/// **One read is a `Bodies` of it spelled alone** ([`Bodies::one`]): a
/// body, or a family read whole as its every member.
impl<S: crate::expr::Slot> From<BodyRead<S>> for Bodies<S> {
    fn from(read: BodyRead<S>) -> Self {
        Self::one(read)
    }
}

/// A node, a variable or an operand read plainly, spelled alone
/// ([`Bodies::one`]).
impl<S: crate::expr::Slot> From<&RecipeNodeId> for Bodies<S>
where
    S::Read: From<RecipeNodeId>,
{
    fn from(node: &RecipeNodeId) -> Self {
        Self::one(node.into())
    }
}

macro_rules! one_read {
    ($($t:ty),*) => {$(
        impl<S: crate::expr::Slot> From<$t> for Bodies<S>
        where
            BodyRead<S>: From<$t>,
        {
            fn from(read: $t) -> Self {
                Self::one(read.into())
            }
        }
    )*};
}
one_read!(VarId, RecipeNodeId, Operand);

impl<S: crate::expr::Slot> From<VarId> for BodyRead<S>
where
    S::Read: From<VarId>,
{
    fn from(var: VarId) -> Self {
        Self::plain(var)
    }
}

impl<S: crate::expr::Slot> From<RecipeNodeId> for BodyRead<S>
where
    S::Read: From<RecipeNodeId>,
{
    fn from(node: RecipeNodeId) -> Self {
        Self::plain(node)
    }
}

impl<S: crate::expr::Slot> From<&RecipeNodeId> for BodyRead<S>
where
    S::Read: From<RecipeNodeId>,
{
    fn from(node: &RecipeNodeId) -> Self {
        Self::plain(*node)
    }
}

impl<S: crate::expr::Slot> From<Operand> for BodyRead<S>
where
    S::Read: From<Operand>,
{
    fn from(read: Operand) -> Self {
        Self::plain(read)
    }
}

impl<S: crate::expr::Slot> serde::Serialize for BodyRead<S> {
    fn serialize<Z: serde::Serializer>(&self, ser: Z) -> Result<Z::Ok, Z::Error> {
        use serde::ser::SerializeStruct as _;
        if !self.is_member() {
            return self.read.serialize(ser);
        }
        let mut st = ser.serialize_struct("BodyRead", 2)?;
        st.serialize_field("read", &self.read)?;
        st.serialize_field("at", &self.at)?;
        st.end()
    }
}

/// A map whose first key was read to tell a bare read from its
/// spelled-out form, handed on whole to the bare read's own
/// deserializer: one forward pass, no retry (`persist::refusal`'s
/// premise). [`BodyRead`] and [`crate::pose::RoleRead`] read through it.
pub(crate) struct Prepended<A> {
    pub(crate) first: Option<String>,
    pub(crate) rest: A,
}

impl<'de, A: serde::de::MapAccess<'de>> serde::de::MapAccess<'de> for Prepended<A> {
    type Error = A::Error;
    fn next_key_seed<K: serde::de::DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, A::Error> {
        match self.first.take() {
            Some(key) => seed
                .deserialize(serde::de::value::StringDeserializer::<A::Error>::new(key))
                .map(Some),
            None => self.rest.next_key_seed(seed),
        }
    }
    fn next_value_seed<V: serde::de::DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, A::Error> {
        self.rest.next_value_seed(seed)
    }
}

/// A bare read spelled as a string, handed on to the read's own
/// deserializer: a newtype around a string (a [`VarId`]) reads
/// through it as the string.
pub(crate) struct Spelled<'a, E>(pub(crate) &'a str, pub(crate) core::marker::PhantomData<E>);

impl<'de, E: serde::de::Error> serde::Deserializer<'de> for Spelled<'_, E> {
    type Error = E;
    fn deserialize_any<V: serde::de::Visitor<'de>>(self, visitor: V) -> Result<V::Value, E> {
        visitor.visit_str(self.0)
    }
    fn deserialize_newtype_struct<V: serde::de::Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, E> {
        visitor.visit_newtype_struct(self)
    }
    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}

impl<'de, S: crate::expr::Slot> serde::Deserialize<'de> for BodyRead<S> {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        use serde::de::value::MapAccessDeserializer;
        use serde::de::{Error as _, MapAccess, Visitor};

        struct Either<S>(core::marker::PhantomData<S>);

        impl<'de, S: crate::expr::Slot> Visitor<'de> for Either<S> {
            type Value = BodyRead<S>;
            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("a read, or a read and its indices (`{\"read\": …, \"at\": [...]}`)")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Ok(BodyRead {
                    read: <S::Read as serde::Deserialize<'de>>::deserialize(Spelled::<E>(
                        v,
                        core::marker::PhantomData,
                    ))?,
                    at: Vec::new(),
                })
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let Some(first) = map.next_key::<String>()? else {
                    return Ok(BodyRead {
                        read: <S::Read as serde::Deserialize<'de>>::deserialize(
                            MapAccessDeserializer::new(map),
                        )?,
                        at: Vec::new(),
                    });
                };
                if first != "read" && first != "at" {
                    let rest = Prepended {
                        first: Some(first),
                        rest: map,
                    };
                    return Ok(BodyRead {
                        read: <S::Read as serde::Deserialize<'de>>::deserialize(
                            MapAccessDeserializer::new(rest),
                        )?,
                        at: Vec::new(),
                    });
                }
                let (mut read, mut at) = (None, None);
                let mut next = Some(first);
                while let Some(k) = next {
                    match k.as_str() {
                        "read" if read.is_none() => read = Some(map.next_value::<S::Read>()?),
                        "at" if at.is_none() => at = Some(map.next_value::<Vec<KeyCount<S>>>()?),
                        "read" | "at" => {
                            return Err(A::Error::duplicate_field("read or at"));
                        }
                        other => {
                            return Err(A::Error::unknown_field(other, &["read", "at"]));
                        }
                    }
                    next = map.next_key::<String>()?;
                }
                let read = read.ok_or_else(|| A::Error::missing_field("read"))?;
                let at: Vec<KeyCount<S>> = at.ok_or_else(|| A::Error::missing_field("at"))?;
                if at.is_empty() {
                    return Err(A::Error::invalid_length(
                        0,
                        &"at least one index (a plain read is written bare)",
                    ));
                }
                Ok(BodyRead { read, at })
            }
        }

        de.deserialize_any(Either(core::marker::PhantomData))
    }
}

/// A sited reference as a measure seat reads it: the selection of its
/// name in `at`'s body. The door reads a whole body's name as that body
/// itself, once it has checked the name is the body's
/// ([`crate::var::SelectionFault::OtherBody`]).
impl From<crate::SitedRef> for Operand {
    fn from(r: crate::SitedRef) -> Self {
        Self::select(r.at, vec![r.name])
    }
}

/// **A read as an author writes it at one operand seat, whole**, in the
/// form that an insert writes it in there: what the slot door takes
/// ([`crate::SlotValue::Read`]). A list's splice is an entry and no read
/// ([`Spell`]); [`crate::DocEdit::SetMembers`] writes one.
///
/// Serialized as the form it holds.
#[derive(Debug, Clone, PartialEq)]
pub enum SeatRead {
    /// All of what is read.
    Whole(Operand),
    /// A pose, through a role.
    Pose(crate::pose::RoleRead<Operand>),
    /// One member of a family, or at a splice a row of it, at its indices.
    Body(BodyRead<crate::Formula>),
}

impl SeatRead {
    /// **This read re-pointed to `read`**, its role or its key kept: how
    /// an edit that follows a read to where it went writes it. Each count
    /// stays of the index that it says, so a key of none of `read`'s
    /// members is not made one's by this.
    #[must_use]
    pub fn over(self, read: Operand) -> Self {
        match self {
            Self::Whole(_) => Self::Whole(read),
            Self::Pose(held) => Self::Pose(crate::pose::RoleRead { read, ..held }),
            Self::Body(held) => Self::Body(BodyRead { read, ..held }),
        }
    }

    /// What is read, the role it is read through, and the key of the member
    /// or the row that is read of it.
    #[must_use]
    pub fn parts(
        &self,
    ) -> (
        &Operand,
        Option<crate::pose::PoseRole>,
        &[KeyCount<crate::Formula>],
    ) {
        match self {
            Self::Whole(read) => (read, None, &[]),
            Self::Pose(held) => (&held.read, held.role, &[]),
            Self::Body(held) => (&held.read, None, &held.at),
        }
    }
}

impl<R: Into<Operand>> From<R> for SeatRead {
    fn from(read: R) -> Self {
        Self::Whole(read.into())
    }
}

impl From<crate::pose::RoleRead<Operand>> for SeatRead {
    fn from(read: crate::pose::RoleRead<Operand>) -> Self {
        match read.role {
            Some(_) => Self::Pose(read),
            None => Self::Whole(read.read),
        }
    }
}

impl From<BodyRead<crate::Formula>> for SeatRead {
    fn from(read: BodyRead<crate::Formula>) -> Self {
        if read.is_indexed() {
            Self::Body(read)
        } else {
            Self::Whole(read.read)
        }
    }
}

impl serde::Serialize for SeatRead {
    fn serialize<Z: serde::Serializer>(&self, ser: Z) -> Result<Z::Ok, Z::Error> {
        match self {
            Self::Whole(read) => read.serialize(ser),
            Self::Pose(read) => read.serialize(ser),
            Self::Body(read) => read.serialize(ser),
        }
    }
}

/// One forward pass, no retry (`persist::refusal`'s premise): a map whose
/// first key is `read`, `role` or `at` is a read in parts, and any other
/// is the bare read, handed on whole ([`Prepended`]). No [`Operand`] has a
/// key of those names.
impl<'de> serde::Deserialize<'de> for SeatRead {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        use serde::de::value::MapAccessDeserializer;
        use serde::de::{Error as _, MapAccess, Visitor};

        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Parts {
            read: Operand,
            role: Option<crate::pose::PoseRole>,
            at: Option<Vec<KeyCount<crate::Formula>>>,
        }

        struct Written;

        impl<'de> Visitor<'de> for Written {
            type Value = SeatRead;
            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("a read, alone or with its `role` or its indices `at`")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<SeatRead, A::Error> {
                let first = map.next_key::<String>()?;
                let in_parts = matches!(first.as_deref(), Some("read" | "role" | "at"));
                let map = MapAccessDeserializer::new(Prepended { first, rest: map });
                if !in_parts {
                    return <Operand as serde::Deserialize>::deserialize(map).map(SeatRead::Whole);
                }
                let Parts { read, role, at } = serde::Deserialize::deserialize(map)?;
                match (role, at) {
                    (Some(role), None) => Ok(crate::pose::RoleRead::through(read, role).into()),
                    (None, Some(at)) if !at.is_empty() => Ok(BodyRead::keyed(read, at).into()),
                    _ => Err(A::Error::custom(
                        "a read in parts has a role, or at least one index, and not both",
                    )),
                }
            }
        }

        de.deserialize_any(Written)
    }
}
