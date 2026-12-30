//! **Mates** — the A3 declaration node and its constructive solve
//! (ASSEMBLY-DESIGN A3/A11; ASM-R2a spec D-1…D-5).
//!
//! A mate equates two poses of one kind (D10, FORK-S3M): `on`, a pose
//! read off the copied shapes' geometry in their own coordinates, and
//! `to`, a pose read off a body in the target space. A mate reads only
//! geometry: no space has roles it can read. The kind is the primitive: `Frame`–`Frame`
//! coincides, `Axis`–`Axis` is coaxial, `Plane`–`Plane` rests,
//! `Point`–`Point` is a ball, `Direction`–`Direction` is parallel,
//! `Pivot`–`Pivot` seats a rim on a rim and `Flag`–`Flag` lays two
//! faces in one plane with an edge of each on one line.
//! A plane, axis, pivot or direction mate holds its sense, same or
//! opposed, beside its orientation ([`Sensed`]); a point, a flag or a
//! frame mate holds neither, and a flag or a frame turned over is a
//! `Flip` on its side. A mate holds
//! no number: a standoff is a `Slide` on the target, and a freedom the
//! bundle leaves is a value's (spec §1). It places and never checks.
//!
//! A copy standing where its body stands is placed by the identity
//! bundle ([`stand`]): no mate, and the constant `0` on every freedom,
//! so its own coordinates are its target space's. Any other bundle is
//! the mates and moves its author wrote ([`Placed::of`]).
//!
//! # What a mate says, geometrically
//!
//! Each kind pins the copy's relative pose to a COSET of an SE(3)
//! subgroup, the target pose's own symmetry, carried onto the copy's
//! pose ([`mate_coset`]), and the mates of one placement fold by exact
//! coset intersection — [`coset`], whose table is the spec's binding
//! one. A mate declares no contact: where the copies it places touch
//! is the at-rest census's to record ([`mod@crate::checks::at_rest`]).

use crate::Said;
use crate::eval::NodeRefusal;
use crate::node::RecipeNodeId;
use crate::say;
use crate::sentence;

pub mod corner;
pub mod coset;
pub mod finer;
pub mod member;
pub mod orient;
pub mod pin;
pub mod reach;
pub mod seat;
pub mod solve;
pub mod turn;
pub mod unobservable;
pub(crate) mod value;

pub use corner::{PinRefusal, corner_frame, corner_frame_in};
pub use coset::{Coset, PoseSymmetry, Subgroup, SubgroupFamily};
pub use finer::{
    FinerOrder, Gap, NoFinerMate, Paired, finer_mate, finer_pose, finer_written, leans,
    one_direction, repeat_an_equation, said_apart, stand_alike, stands_apart,
};
pub use member::{Headed, Member, Placing, head_face, head_of, member_of, member_reading};
pub use orient::{Orientation, SignedAxis};
pub use pin::{FrameMove, Placed, moved_frame, stand};
pub use reach::{ReachRefusal, SurfaceKind, body_reach, part_reach, part_reach_from};
pub use solve::{
    Composing, PoseRefusal, SolveScalar, SolvedPoses, in_space, mate_coset, mate_holds,
    mate_implies, relative_freedom_components, solve_document, solve_document_at,
};
pub use turn::{least_turn_onto, slides_across, slides_left_along, turn_onto};
pub use unobservable::{Unobservable, unobservable};
pub use value::{
    ChainTurn, Charted, DatumFrame, MatedDirection, MatedHold, chain_turns, face_chart_slides,
    flipped, mated_direction, read_back, spin_as_chain_turn,
};

/// Which side of a mate a diagnostic is about.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum MateSide {
    /// The copy's pose.
    On,
    /// The pose it is equated with.
    To,
}

impl MateSide {
    /// The side's name, for messages.
    pub fn name(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::To => "to",
        }
    }

    /// The mate's other side.
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Self::On => Self::To,
            Self::To => Self::On,
        }
    }
}

/// **A mate's sense** (D10 `[placement.mates]`): whether the copy's
/// plane, axis, pivot or direction lies the target's way (`Same`) or against it
/// (`Opposed`): two faces resting on each other are a plane mate
/// `Opposed`, two laid flush `Same`.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum MateSense {
    /// The two directions run one way.
    Same,
    /// The two directions run against each other.
    Opposed,
}

impl MateSense {
    /// The other sense.
    #[must_use]
    pub fn reversed(self) -> Self {
        match self {
            Self::Same => Self::Opposed,
            Self::Opposed => Self::Same,
        }
    }

    /// Its word: `same`, `opposed`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Same => "same",
            Self::Opposed => "opposed",
        }
    }

    /// **The sense as a person is shown it on a mate of `kind`**: two
    /// planes the same way are `flush`, and every other sense is its
    /// [`Self::name`].
    #[must_use]
    pub fn said_of(self, kind: crate::VarKind) -> &'static str {
        match (self, kind) {
            (Self::Same, crate::VarKind::Plane) => "flush",
            _ => self.name(),
        }
    }

    /// **The target's pose as the mate equates the copy's with it**:
    /// `to` itself where `Same`, its plane, axis, pivot or direction reversed
    /// where `Opposed`.
    pub fn mated<T: geom_core::Real>(
        self,
        to: crate::pose::PoseValue<T>,
    ) -> crate::pose::PoseValue<T> {
        match self {
            Self::Same => to,
            Self::Opposed => to.sense_reversed().unwrap_or_else(|_| {
                unreachable!("the doors admit a sense on a mate fixing one direction alone")
            }),
        }
    }
}

impl core::fmt::Display for MateSense {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.name())
    }
}

/// **What a plane, axis, pivot or direction mate holds beside its two poses**
/// (D10 `[placement.mates]`, `[placement.values]`): its sense, and its
/// orientation. A frame has a sense a flip reverses
/// ([`crate::pose::PoseAdmits::Sensed`]), but no frame mate holds one:
/// a frame turned over is a flip on its side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sensed {
    /// The contact's sense.
    pub sense: MateSense,
    /// **The orientation** (D10 `[placement.values]`): where the copy's
    /// axes lie along the target space's, so where the copy's mated
    /// direction should point.
    pub orient: Orientation,
}

impl Sensed {
    /// `sense` under the identity orientation.
    #[must_use]
    pub fn new(sense: MateSense) -> Self {
        Self {
            sense,
            orient: Orientation::IDENTITY,
        }
    }
}

/// **Whether a mate of `kind` holds a sense and an orientation**: a
/// plane, an axis, a pivot and a direction, each fixing one direction; a
/// point, a flag and a frame hold neither.
#[must_use]
pub fn holds_sense(kind: crate::VarKind) -> bool {
    kind.symmetry()
        .is_some_and(SubgroupFamily::fixes_one_direction)
}

/// **A mate** (D10, FORK-S3M, `[placement.mates]`): two poses of one
/// kind, `on` read off the copied shapes' geometry and `to` off a body
/// in the target space, and for a plane, an axis, a pivot or a direction
/// its sense and orientation. A mate reads only geometry, holds no number,
/// declares no contact, and is a constraint of the placement that holds
/// it, never a node.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, bound = "")]
pub struct Mate<S: crate::Slot = crate::VarId> {
    /// The copy's pose, or a datum's own frame read through a role.
    pub on: crate::pose::RoleRead<S::Read>,
    /// The pose the copy's is equated with, defined by something placed
    /// or built in the target space, plainly or through a role.
    pub to: crate::pose::RoleRead<S::Read>,
    /// **Its sense and orientation**, held by a plane, an axis, a pivot
    /// or a direction mate and by no other ([`holds_sense`];
    /// [`MateFault::Unoriented`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sensed: Option<Sensed>,
}

impl<S: crate::Slot> Mate<S> {
    /// Bit-semantic equality (D7): a mate holds no scalar, so it is
    /// its reads' equality.
    #[must_use]
    pub fn bit_eq(&self, other: &Self) -> bool {
        self == other
    }

    /// **Its orientation**: the one it holds, the identity where it
    /// holds none.
    #[must_use]
    pub fn orient(&self) -> Orientation {
        self.sensed.map_or(Orientation::IDENTITY, |s| s.orient)
    }

    /// Its sense, where it holds one.
    #[must_use]
    pub fn sense(&self) -> Option<MateSense> {
        self.sensed.map(|s| s.sense)
    }

    /// **This mate in another slot form**: each pose read mapped by
    /// `read`, `on` first.
    ///
    /// # Errors
    ///
    /// The first refusal of `read`.
    pub fn try_map<S2: crate::Slot, E>(
        &self,
        mut read: impl FnMut(MateSide, &S::Read) -> Result<S2::Read, E>,
    ) -> Result<Mate<S2>, E> {
        Ok(Mate {
            on: self.on.try_map(|r| read(MateSide::On, r))?,
            to: self.to.try_map(|r| read(MateSide::To, r))?,
            sensed: self.sensed,
        })
    }
}

/// **A mate as a gesture takes it** (D10 `[placement.values]`): its two
/// poses, and its sense where it is a plane, an axis, a pivot or a
/// direction mate, with the orientation its author wrote beside it. An orientation
/// is written only beside a sense, so a gesture holding one without the
/// other cannot be spelled. An unwritten orientation is the one the
/// gesture writes, nearest where the copy stands ([`seat::seated`]); a
/// raw edit, which reads no geometry, writes the identity
/// ([`Self::oriented`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Mating {
    /// The copy's pose ([`Mate::on`]).
    pub on: crate::pose::RoleRead<crate::Operand>,
    /// The pose it is equated with ([`Mate::to`]).
    pub to: crate::pose::RoleRead<crate::Operand>,
    /// The sense, and the orientation written beside it; `None` for a
    /// point or a frame mate.
    pub sensed: Option<SenseWritten>,
}

/// **A gesture's sense, and the orientation written beside it**
/// ([`Mating::sensed`]): [`Sensed`] with its orientation left for the
/// gesture to read where `orient` is `None`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SenseWritten {
    /// The sense ([`Sensed::sense`]).
    pub sense: MateSense,
    /// The orientation as written; `None` where none is.
    pub orient: Option<Orientation>,
}

impl SenseWritten {
    /// `sense`, its orientation unwritten.
    #[must_use]
    pub fn new(sense: MateSense) -> Self {
        Self {
            sense,
            orient: None,
        }
    }
}

impl Mating {
    /// The pose of `side`.
    #[must_use]
    pub fn side(&self, side: MateSide) -> &crate::pose::RoleRead<crate::Operand> {
        match side {
            MateSide::On => &self.on,
            MateSide::To => &self.to,
        }
    }

    /// The orientation written beside its sense, where one is.
    #[must_use]
    pub fn orient(&self) -> Option<Orientation> {
        self.sensed.and_then(|s| s.orient)
    }

    /// **The mate it writes**: its sense, and beside it its own
    /// orientation where one is written, `orient` where none is.
    #[must_use]
    pub fn oriented(self, orient: Orientation) -> Mate<crate::Formula> {
        Mate {
            on: self.on,
            to: self.to,
            sensed: self.sensed.map(|s| Sensed {
                sense: s.sense,
                orient: s.orient.unwrap_or(orient),
            }),
        }
    }
}

/// A mate as written: its sense and orientation written.
impl From<Mate<crate::Formula>> for Mating {
    fn from(mate: Mate<crate::Formula>) -> Self {
        Self {
            on: mate.on,
            to: mate.to,
            sensed: mate.sensed.map(|s| SenseWritten {
                sense: s.sense,
                orient: Some(s.orient),
            }),
        }
    }
}

/// [`pin::side_kind`] of a stored side.
pub(crate) fn side_kind<P>(
    doc: &crate::doc::Doc<P>,
    side: crate::pose::RoleRead<crate::VarId>,
) -> Option<crate::VarKind> {
    pin::side_kind(doc, &side.map(|&var| crate::Operand::Var(var)))
}

/// **The two faces a mate rests**, when it equates two faces' planes:
/// each side a face read as its plane, through any number of plain
/// flips — the face–face contact a `Rest` declares (A5), `on`'s face
/// first. `None` for a mate of another kind, and for a plane constructed
/// off a face (a standoff): such a mate places, and declares no contact.
pub(crate) fn rested_faces<P>(
    doc: &crate::doc::Doc<P>,
    mate: &Mate,
) -> Option<(crate::VarId, crate::VarId)> {
    let (on, to, _) = poses_equated(doc, mate);
    let face = |read: crate::pose::RoleRead<crate::VarId>| match read.role {
        None => match doc.var(read.read).map(crate::Var::def)? {
            crate::var::VarDef::Pose(crate::pose::PoseDef::Plane { face }) => Some(*face),
            _ => None,
        },
        Some(_) => None,
    };
    Some((face(on)?, face(to)?))
}

/// **The two poses a mate equates, and whether it equates them
/// opposed**: each side unwound through any number of flips of a pose
/// read plainly, to the pose it flips (read plainly or through a role),
/// `on`'s first; and whether the mate's sense ([`Mate::sense`]) and the
/// flips unwound, together, turn one against the other. A frame turned
/// over is a flip on its side; a side of a sensed mate the doors admit
/// counts an even number of the flips that reverse what it reads
/// ([`reversed_side`]), so for a sensed mate the opposition is its
/// sense, and the flips unwound here cancel. A mate of every kind equates
/// the two (`[coincidence.structural]`: "a mate is that rung's
/// statement"), where its bundle is admitted ([`solve::admits`]): this
/// reads the mate alone, never whether it stands.
pub(crate) fn poses_equated<P>(
    doc: &crate::doc::Doc<P>,
    mate: &Mate,
) -> (
    crate::pose::RoleRead<crate::VarId>,
    crate::pose::RoleRead<crate::VarId>,
    bool,
) {
    let (on, on_flipped) = unwound(doc, mate.on);
    let (to, to_flipped) = unwound(doc, mate.to);
    let opposed = mate.sense() == Some(MateSense::Opposed);
    (on, to, opposed != (on_flipped != to_flipped))
}

/// **`read` unwound through the flips of a pose read plainly**, and
/// whether they turn over what it reads. A flip is unwound under any read
/// with a sense, the role carried down onto the pose flipped where that
/// pose is read plainly; it turns the read over where it reverses what is
/// read ([`crate::pose::RoleRead::flip_reverses`]).
pub(crate) fn unwound<P>(
    doc: &crate::doc::Doc<P>,
    mut read: crate::pose::RoleRead<crate::VarId>,
) -> (crate::pose::RoleRead<crate::VarId>, bool) {
    let mut flipped = false;
    while let Some(reverses) = read.flip_reverses()
        && let Some(crate::var::VarDef::Pose(crate::pose::PoseDef::Flip { pose })) =
            doc.var(read.read).map(crate::Var::def)
        && (read.role.is_none() || pose.role.is_none())
    {
        flipped ^= reverses;
        read = read.through_kept(pose);
    }
    (read, flipped)
}

/// **The flips a sensed mate's side is refused for** ([`Reversal`]), of
/// which one or the other is odd.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefusedFlips {
    /// Along its definition, up to a copy's carried pose.
    pub outside: bool,
    /// Inside a carried pose, of the plane a line is cut by or of the axis
    /// a frame is built through.
    pub beside: bool,
}

impl RefusedFlips {
    /// Whether the side turns over once they are taken out: one outside a
    /// carried pose and one inside it leave it the way it reads.
    fn turns(self) -> bool {
        self.outside != self.beside
    }
}

/// **The sides of a sensed mate that read their plane, axis, pivot or
/// direction reversed** (D10 `[placement.mates]`), and what to write
/// instead ([`reversed_side`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reversal {
    /// The first such side.
    pub side: MateSide,
    /// Its flips.
    pub flips: RefusedFlips,
    /// The other side's, where it is reversed too.
    pub other: Option<RefusedFlips>,
    /// The sense to write once each flip refused is taken out.
    pub write: MateSense,
    /// Whether a copy that this mate already stood, before every flip was
    /// counted, keeps its place only with its spin, and its slide along the
    /// mate's own direction, negated: they are measured along the target's
    /// direction with no flip.
    pub negate: bool,
}

/// **How a sensed mate reads its sides reversed** ([`Reversal`]): an odd
/// count of the flips that reverse what a side reads, along its definition
/// in this document, up to a copy's carried pose, and two inside one
/// ([`value::reversed_here`]). Any other flip inside a carried pose is that
/// pose's own. `None` for a mate that holds no sense, and for one whose
/// sides each read their own sense.
#[must_use]
pub fn reversed_side<P>(doc: &crate::doc::Doc<P>, mate: &Mate) -> Option<Reversal> {
    let sense = mate.sense()?;
    let on = value::reversed_here(doc, mate.on);
    let to = value::reversed_here(doc, mate.to);
    let (side, flips, other) = match (on, to) {
        (Some(on), to) => (MateSide::On, on, to),
        (None, Some(to)) => (MateSide::To, to, None),
        (None, None) => return None,
    };
    let write = if flips.turns() != other.is_some_and(RefusedFlips::turns) {
        sense.reversed()
    } else {
        sense
    };
    Some(Reversal {
        side,
        flips,
        other,
        write,
        negate: value::turned_the_other_way(doc, mate),
    })
}

/// **How a placement copies the body a selection reads**
/// ([`copies_of`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Copying {
    /// The body is the placement's own output: the selection reads the
    /// copy itself.
    Own,
    /// A `Place` reads the body.
    Whole,
    /// A `Place` reads one member of the family `body` is
    /// (`xs[i]`, [`crate::BodyRead`]).
    Member,
}

/// **Every placement copying the body `body`**, in document order, and
/// how: the placement whose output it is, and each `Place` reading it,
/// whole or one member of it.
pub(crate) fn copies_of<P>(
    doc: &crate::doc::Doc<P>,
    body: crate::VarId,
) -> Vec<(RecipeNodeId, Copying)> {
    let own = doc.operation_of(body);
    let mut out = Vec::new();
    for p in doc.copies() {
        if own == Some(p) {
            out.push((p, Copying::Own));
            continue;
        }
        let Some(crate::Node::Place { source, .. }) = doc.node(p) else {
            continue;
        };
        let read = doc.through_sources(source.read);
        if read.read == body {
            out.push((
                p,
                if source.is_indexed() || read.is_indexed() {
                    Copying::Member
                } else {
                    Copying::Whole
                },
            ));
        }
    }
    out
}

/// **Whether a mate side's face, read in the copy `copy` of its body,
/// stands where the mate's statement puts it** (`[coincidence.structural]`):
/// the rule the coincidence door reads a mate side's copy by.
///
/// A side's pose is read off the body its selection reads, where that
/// body stands (`eval::wire::pose`). The mate's placement `placement`
/// moves its `on` side, so that side's statement holds in the
/// placement's copy of the body, or, where the selection already reads
/// the placement's own output, in that output. The `to` side is not
/// moved, so its statement holds where the body stands: in the body
/// itself where it is a placement's output, and in a copy a `Place`
/// stands by the identity bundle, decided off the recipe
/// ([`solve::identity_bundle`]), never off a value. A copy any other
/// bundle moves holds the face where the mate does not read it.
pub(crate) fn reads_in<P>(
    doc: &crate::doc::Doc<P>,
    placement: RecipeNodeId,
    side: MateSide,
    body: crate::VarId,
    (copy, how): (RecipeNodeId, Copying),
) -> bool {
    let moved_by = match side {
        MateSide::On if doc.operation_of(body) != Some(placement) => Some(placement),
        MateSide::On | MateSide::To => None,
    };
    match moved_by {
        Some(by) => copy == by && how != Copying::Own,
        None => {
            how == Copying::Own
                || doc
                    .node(copy)
                    .and_then(solve::bundle_of)
                    .is_some_and(|bundle| solve::identity_bundle(doc, bundle))
        }
    }
}

/// **A bundle's slots**: each value's number
/// ([`crate::SlotId::ValueSlide`], [`crate::SlotId::ValueSpin`]); a
/// mate holds none. A trait over the bundle so the node's slot table
/// reads it through the borrow it holds.
pub(crate) trait BundleRows<S> {
    /// The rows, shared.
    fn rows(&self) -> Vec<(crate::SlotId, &S)>;
    /// The same rows, exclusive, in the same order.
    fn rows_mut(&mut self) -> Vec<(crate::SlotId, &mut S)>;
}

impl<S: crate::Slot> BundleRows<S> for Vec<Constraint<S>> {
    fn rows(&self) -> Vec<(crate::SlotId, &S)> {
        self.iter()
            .filter_map(|c| c.value().map(|v| (value_slot(c.id, &v.coord), &v.by)))
            .collect()
    }

    fn rows_mut(&mut self) -> Vec<(crate::SlotId, &mut S)> {
        let mut out = Vec::new();
        for c in self {
            let id = c.id;
            if let ConstraintKind::Value(v) = &mut c.kind {
                out.push((value_slot(id, &v.coord), &mut v.by));
            }
        }
        out
    }
}

/// The slot of a value's number.
fn value_slot<R>(constraint: crate::node::ConstraintId, coord: &Coord<R>) -> crate::SlotId {
    if coord.is_slide() {
        crate::SlotId::ValueSlide { constraint }
    } else {
        crate::SlotId::ValueSpin { constraint }
    }
}

/// **A constraint's address** (FORK-S3M): the placement that holds it
/// and the id minted with it. What a fault about one mate names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MateRef {
    /// The placement holding the constraint.
    pub placement: RecipeNodeId,
    /// The constraint's minted id.
    pub id: crate::node::ConstraintId,
}

impl MateRef {
    /// The constraint `id` of `placement`.
    #[must_use]
    pub const fn new(placement: RecipeNodeId, id: crate::node::ConstraintId) -> Self {
        Self { placement, id }
    }
}

/// **A constraint of a placement** (D10, FORK-S3M): addressed by its
/// placement and the id minted with it, never by its position. A
/// constraint is a mate or a value.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, bound = "")]
pub struct Constraint<S: crate::Slot = crate::VarId> {
    /// The id minted with it.
    pub id: crate::node::ConstraintId,
    /// What it states.
    pub kind: ConstraintKind<S>,
}

/// **What a constraint states**: two poses equated, or one freedom a
/// mate leaves set to a number.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case", bound = "")]
pub enum ConstraintKind<S: crate::Slot = crate::VarId> {
    /// A mate.
    Mate(Mate<S>),
    /// A value.
    Value(Value<S>),
}

impl<S: crate::Slot> Constraint<S> {
    /// **A bundle as written**: each of `kinds`, in order, under its
    /// placeholder id ([`crate::node::ConstraintId::placeholder`]), the
    /// first `1`: the id it holds until the edit writing the bundle
    /// mints its own.
    #[must_use]
    pub fn numbered(kinds: impl IntoIterator<Item = ConstraintKind<S>>) -> Vec<Self> {
        (1..)
            .zip(kinds)
            .map(|(i, kind)| Self {
                id: crate::node::ConstraintId::placeholder(i),
                kind,
            })
            .collect()
    }

    /// A mate, under `id`.
    #[must_use]
    pub fn of_mate(id: crate::node::ConstraintId, mate: Mate<S>) -> Self {
        Self {
            id,
            kind: ConstraintKind::Mate(mate),
        }
    }

    /// A value, under `id`.
    #[must_use]
    pub fn of_value(id: crate::node::ConstraintId, value: Value<S>) -> Self {
        Self {
            id,
            kind: ConstraintKind::Value(value),
        }
    }

    /// The mate it states, `None` for a value.
    #[must_use]
    pub fn mate(&self) -> Option<&Mate<S>> {
        match &self.kind {
            ConstraintKind::Mate(mate) => Some(mate),
            ConstraintKind::Value(_) => None,
        }
    }

    /// [`Self::mate`], writable.
    pub fn mate_mut(&mut self) -> Option<&mut Mate<S>> {
        match &mut self.kind {
            ConstraintKind::Mate(mate) => Some(mate),
            ConstraintKind::Value(_) => None,
        }
    }

    /// The value it states, `None` for a mate.
    #[must_use]
    pub fn value(&self) -> Option<&Value<S>> {
        match &self.kind {
            ConstraintKind::Value(value) => Some(value),
            ConstraintKind::Mate(_) => None,
        }
    }

    /// Bit-semantic equality (D7).
    #[must_use]
    pub fn bit_eq(&self, other: &Self) -> bool {
        self.id == other.id
            && match (&self.kind, &other.kind) {
                (ConstraintKind::Mate(a), ConstraintKind::Mate(b)) => a.bit_eq(b),
                (ConstraintKind::Value(a), ConstraintKind::Value(b)) => {
                    a.coord == b.coord && a.by.bit_eq(&b.by)
                }
                _ => false,
            }
    }

    /// **Its pose reads, each at its seat**: a mate's `on` and `to`
    /// ([`crate::OperandSlot::Side`]), a value's direction or axis
    /// ([`crate::OperandSlot::Along`], [`crate::OperandSlot::About`]).
    /// The one reading every walk of a bundle's reads takes.
    #[must_use]
    pub fn reads(&self) -> Vec<(crate::OperandSlot, &S::Read)> {
        let id = self.id;
        match &self.kind {
            ConstraintKind::Mate(mate) => vec![
                (
                    crate::OperandSlot::Side {
                        constraint: id,
                        side: MateSide::On,
                    },
                    &mate.on.read,
                ),
                (
                    crate::OperandSlot::Side {
                        constraint: id,
                        side: MateSide::To,
                    },
                    &mate.to.read,
                ),
            ],
            ConstraintKind::Value(value) => value
                .coord
                .read()
                .map(|r| (value.coord.seat(id), &r.read))
                .into_iter()
                .collect(),
        }
    }

    /// **Its reads of the target space**: a mate's `to`, a value's
    /// direction or axis — what the space walk asks and a re-target
    /// would strand. A mate's `on` reads the copy.
    #[must_use]
    pub fn target_reads(&self) -> Vec<&S::Read> {
        self.reads()
            .into_iter()
            .filter(|(seat, _)| {
                !matches!(
                    seat,
                    crate::OperandSlot::Side {
                        side: MateSide::On,
                        ..
                    }
                )
            })
            .map(|(_, read)| read)
            .collect()
    }

    /// **This constraint in another slot form**: each pose read mapped
    /// by `read` at its seat (a mate's sides, a value's direction or
    /// axis), a value's scalar by `slot`, its id kept.
    ///
    /// # Errors
    ///
    /// The first refusal of either.
    pub fn try_map<S2: crate::Slot, E>(
        &self,
        mut read: impl FnMut(crate::OperandSlot, &S::Read) -> Result<S2::Read, E>,
        slot: &mut impl FnMut(&S) -> Result<S2, E>,
    ) -> Result<Constraint<S2>, E> {
        let id = self.id;
        Ok(Constraint {
            id,
            kind: match &self.kind {
                ConstraintKind::Mate(mate) => ConstraintKind::Mate(mate.try_map(|side, r| {
                    read(
                        crate::OperandSlot::Side {
                            constraint: id,
                            side,
                        },
                        r,
                    )
                })?),
                ConstraintKind::Value(value) => ConstraintKind::Value(Value {
                    coord: value.coord.try_map(|r| read(value.coord.seat(id), r))?,
                    by: slot(&value.by)?,
                }),
            },
        })
    }
}

/// **A value** (FORK-S3M; D10 `[placement.values]`): one freedom of a
/// placement's motion that its mates leave — a slide or a spin — set
/// to a `Length` or an `Angle`, naming the direction it runs along or
/// the axis it turns about ([`Coord`]). A value names no mate: its
/// bundle holds at most one mate fixing a direction, so its values have
/// one chart.
///
/// Beside a mate fixing a direction `d`, the mate's orientation `O`
/// puts the copy's mated direction `d_c` at `n = O·d_c`, and the least
/// turn `S` carries `n` onto `d`; the copy's turn is `rot(d, θ)·S·O`,
/// the one [`Coord::Spin`] with no axis `θ`. Where no direction is fixed
/// (no mate, or a lone point mate), a spin is one link of a chain,
/// taken in the order the bundle lists them. Either way the copy stands
/// where its mates and spins seat it plus the sum of its slides, each
/// its value along its direction (`mate::value::settle`).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields, bound = "")]
pub struct Value<S: crate::Slot = crate::VarId> {
    /// Which freedom, and the direction or axis it reads.
    pub coord: Coord<S::Read>,
    /// The number: a `Length` for a slide, an `Angle` for a spin.
    pub by: S,
}

/// **Which freedom a value sets, and the direction it runs along or
/// the axis it turns about** (D10 `[placement.values]`).
///
/// The freedoms each bundle's mates leave: a plane mate two slides and
/// the spin; an axis mate one slide and the spin; a direction mate the
/// three slides and the spin; a point mate its rotation, a chain of
/// spins; a pivot mate the spin about its axis; a flag mate one slide,
/// along its line; a frame mate nothing. A slide runs along the mated
/// direction ([`Self::Slide`] with no axis), along a target axis as the
/// least turn carries it, or along a `Direction` or `Axis` read off a
/// body in the target space ([`Self::SlideAlong`]). A flag mate fixes
/// every turn, so it carries no target axis; its slide runs along the
/// target's own line, with the face on its left. Where no mate fixes a
/// direction a spin is one link of the chain, about a target axis or
/// about an `Axis` read in the target space ([`Self::SpinAbout`]).
/// `R` is the read's form: the stored [`crate::VarId`] or the authored
/// [`crate::Operand`].
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Coord<R = crate::VarId> {
    /// A slide: with no axis, along the mated direction itself, beside a
    /// mate fixing one that leaves a translation along it, or along a
    /// flag mate's line; along a target space's axis otherwise, carried
    /// by the least turn beside a mate.
    Slide(Option<TargetAxis>),
    /// A spin: with no axis, the turn about the target's own direction
    /// left after the least turn, beside a mate fixing a direction; about
    /// an axis, one link of a written chain of turns where none is fixed.
    Spin(Option<TargetAxis>),
    /// A slide along a `Direction`, or an `Axis` for its direction, read
    /// off a body in the target space that does not read this placement.
    SlideAlong(crate::pose::RoleRead<R>),
    /// One link of the chain where no mate fixes a direction: a spin
    /// about an `Axis` read off a body in the target space, about that
    /// line (about its direction through the mated point, beside a lone
    /// point mate).
    SpinAbout(crate::pose::RoleRead<R>),
}

/// **An axis of the target space**: its own where no mate fixes a
/// direction, carried by the least turn where one does.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum TargetAxis {
    /// The `x`.
    X,
    /// The `y`.
    Y,
    /// The `z`.
    Z,
}

impl TargetAxis {
    /// The three, in order.
    pub const ALL: [Self; 3] = [Self::X, Self::Y, Self::Z];

    /// The axis as a unit direction of its frame.
    #[must_use]
    pub fn unit<T: geom_core::Real>(self) -> geom_core::UnitVec3<T> {
        match self {
            Self::X => geom_core::UnitVec3::exact_x(),
            Self::Y => geom_core::UnitVec3::exact_y(),
            Self::Z => geom_core::UnitVec3::exact_z(),
        }
    }

    /// Which axis, `0` for `x`.
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::X => 0,
            Self::Y => 1,
            Self::Z => 2,
        }
    }

    /// The axis of `index`.
    #[must_use]
    pub fn of_index(index: usize) -> Self {
        Self::ALL[index % 3]
    }
}

/// **A set of slides, by the target axes they run along**: the slides
/// a mate leaves ([`turn::slides_left_along`]), and the ones a refusal
/// names to write ([`NoChartWhy::SlidesDoNotSpan`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct SlideAxes([bool; 3]);

impl SlideAxes {
    /// The set of `axes`.
    #[must_use]
    pub fn of(axes: impl IntoIterator<Item = TargetAxis>) -> Self {
        let mut set = [false; 3];
        for axis in axes {
            set[axis.index()] = true;
        }
        Self(set)
    }

    /// Whether the set holds the slide along `axis`.
    #[must_use]
    pub fn contains(self, axis: TargetAxis) -> bool {
        self.0[axis.index()]
    }

    /// The axes, in order.
    pub fn axes(self) -> impl Iterator<Item = TargetAxis> {
        TargetAxis::ALL
            .into_iter()
            .filter(move |&a| self.contains(a))
    }

    /// How many.
    #[must_use]
    pub fn len(self) -> usize {
        self.axes().count()
    }

    /// Whether the set is empty.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.len() == 0
    }
}

impl core::fmt::Display for SlideAxes {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let names: Vec<&str> = self.axes().map(axis_name).collect();
        match names.as_slice() {
            [] => f.write_str("none"),
            [one] => f.write_str(one),
            [rest @ .., last] => write!(f, "{} and {last}", rest.join(", ")),
        }
    }
}

impl<R> Coord<R> {
    /// The spin about the target's own direction.
    pub const SPIN: Self = Self::Spin(None);

    /// The slide along the mated direction.
    pub const SLIDE: Self = Self::Slide(None);

    /// The slide along the target space's axis `axis`.
    #[must_use]
    pub const fn slide(axis: TargetAxis) -> Self {
        Self::Slide(Some(axis))
    }

    /// The spin about the target space's axis `axis`, a link of a chain.
    #[must_use]
    pub const fn spin(axis: TargetAxis) -> Self {
        Self::Spin(Some(axis))
    }

    /// Whether it is a slide, of any form.
    #[must_use]
    pub fn is_slide(&self) -> bool {
        matches!(self, Self::Slide(_) | Self::SlideAlong(_))
    }

    /// The direction or axis it reads, where it reads one.
    #[must_use]
    pub fn read(&self) -> Option<&crate::pose::RoleRead<R>> {
        match self {
            Self::SlideAlong(read) | Self::SpinAbout(read) => Some(read),
            Self::Slide(_) | Self::Spin(_) => None,
        }
    }

    /// The seat its read is addressed at, for the value `constraint`:
    /// a slide's direction, or a spin's axis.
    #[must_use]
    pub fn seat(&self, constraint: crate::node::ConstraintId) -> crate::OperandSlot {
        if self.is_slide() {
            crate::OperandSlot::Along { constraint }
        } else {
            crate::OperandSlot::About { constraint }
        }
    }

    /// The direction or axis it reads, writable.
    pub fn read_mut(&mut self) -> Option<&mut crate::pose::RoleRead<R>> {
        match self {
            Self::SlideAlong(read) | Self::SpinAbout(read) => Some(read),
            Self::Slide(_) | Self::Spin(_) => None,
        }
    }

    /// **This freedom with its read in another form**, its role kept.
    ///
    /// # Errors
    ///
    /// `f`'s.
    pub fn try_map<R2, E>(&self, f: impl FnOnce(&R) -> Result<R2, E>) -> Result<Coord<R2>, E> {
        Ok(match self {
            Self::Slide(axis) => Coord::Slide(*axis),
            Self::Spin(axis) => Coord::Spin(*axis),
            Self::SlideAlong(read) => Coord::SlideAlong(read.try_map(f)?),
            Self::SpinAbout(read) => Coord::SpinAbout(read.try_map(f)?),
        })
    }

    /// The dimension of the number that sets it.
    #[must_use]
    pub fn dimension(&self) -> crate::expr::Dimension {
        if self.is_slide() {
            crate::expr::Dimension::Length
        } else {
            crate::expr::Dimension::Angle
        }
    }

    /// Its name, for messages.
    #[must_use]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Slide(None) => "slide along the mated direction",
            Self::Slide(Some(TargetAxis::X)) => "slide along x",
            Self::Slide(Some(TargetAxis::Y)) => "slide along y",
            Self::Slide(Some(TargetAxis::Z)) => "slide along z",
            Self::SlideAlong(_) => "slide along a read direction",
            Self::Spin(None) => "spin",
            Self::Spin(Some(TargetAxis::X)) => "spin about x",
            Self::Spin(Some(TargetAxis::Y)) => "spin about y",
            Self::Spin(Some(TargetAxis::Z)) => "spin about z",
            Self::SpinAbout(_) => "spin about a read axis",
        }
    }

    /// The name of the number that sets it: `slide along z value`.
    #[must_use]
    pub fn value_label(&self) -> String {
        format!("{} value", self.name())
    }
}

impl From<Coord> for Coord<crate::Operand> {
    fn from(stored: Coord) -> Self {
        Self::authored(stored)
    }
}

impl Coord<crate::Operand> {
    /// **The authored form of a stored freedom**: its read by id.
    #[must_use]
    pub fn authored(stored: Coord) -> Self {
        match stored.try_map(|&var| Ok::<_, core::convert::Infallible>(crate::Operand::Var(var))) {
            Ok(coord) => coord,
            Err(never) => match never {},
        }
    }
}

/// **Why a value's freedom has no chart** ([`MateFault::NoChart`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoChartWhy {
    /// A slide beside a ball mate and a direction mate: the ball fixes
    /// every translation, so the slide could only fix the ball's turn
    /// through the copy's lever, a circle meeting a plane at two points
    /// or none, which the solve's structural settle does not choose
    /// between.
    SlideTurnsABall,
    /// The written slides do not span the plane (or line) the mate
    /// leaves: the source's mated direction, where the orientation puts
    /// it, lies across the one slide a plane mate leaves unwritten, or
    /// across the one an axis mate leaves written. Decided once from the
    /// source's geometry.
    SlidesDoNotSpan {
        /// The slide the least turn carries onto the mated direction,
        /// where the source's mated direction lies on a target axis
        /// exactly: the one a plane mate fixes and an axis mate leaves.
        along: Option<TargetAxis>,
        /// The slides to write, which span what the mate leaves
        /// ([`turn::slides_left_along`]).
        write: SlideAxes,
    },
    /// The written slides, one or more along a direction read off a
    /// body, do not span what the mates leave where they evaluate: a
    /// read slide's stand-off, the length its value would leave the copy
    /// off the plane or the line the mates leave (the value times the
    /// direction's tilt out of it), is not within the band, or a read
    /// direction runs along another slide. Decided at evaluation, since
    /// a read direction moves with its body.
    ReadSlidesDoNotSpan,
    /// A slide along a target axis beside a flag mate, with no other
    /// slide: the mate fixes every turn, so no least turn carries the
    /// target's axes, and the one slide it leaves runs along its line.
    /// Decided off the bundle's kinds alone.
    NoCarriedAxis,
}

/// **The recourse a [`MateFault::Overconstrained`] ends on**: what an
/// author does about a mate the rest of its bundle already fixes.
pub const OVERCONSTRAINED_RECOURSE: &str = "delete one of the named constraints, and write what \
     it held that the rest leave as a value (an axis mate with a spin is a prismatic joint); where \
     the two copies also meet, an assertion says so";

/// **The one mate an overconstrained bundle's mates say together**, as its
/// recourse begins: what each side of it reads, each mate by `one`'s
/// numeral.
fn finer_order_said(
    finer: &FinerOrder,
    one: impl Fn(crate::node::ConstraintId) -> String,
) -> String {
    use crate::VarKind as K;
    use crate::pose::{PoseDef, RoleRead};
    let FinerOrder { kind, order } = finer;
    let said = |&(id, kind): &(_, K)| format!("constraint {}'s {kind}", one(id));
    let [held, by @ ..] = order.as_slice() else {
        return String::new();
    };
    let mut sides = said(held);
    let mut so_far = held.1;
    let mut through = false;
    for (cuts, next) in by.iter().enumerate() {
        let made: Option<PoseDef<K, ()>> =
            finer_pose(&RoleRead::plain(so_far), &RoleRead::plain(next.1), |read| {
                Some(read.read)
            });
        through = matches!(made, Some(PoseDef::Through { .. }));
        let by = said(next);
        sides = match (through, cuts) {
            (true, _) => format!("the frame through {sides} and {by}"),
            (false, 0) => format!("{sides} cut by {by}"),
            (false, _) => format!("{sides}, then by {by}"),
        };
        so_far = made
            .and_then(|made| made.kind_over(|&kind| Some(kind)))
            .unwrap_or(so_far);
    }
    let (holds, leaves) = match kind {
        K::Pivot => (
            "where the axis is square to the plane",
            ", and write the spin it leaves as a value",
        ),
        _ if through => ("where the point is off the axis", ""),
        K::Flag => (
            "where they cross",
            ", and write the slide it leaves as a value",
        ),
        _ => ("where they cross", ""),
    };
    let sense = if holds_sense(*kind) {
        format!("in constraint {}'s sense", one(held.0))
    } else {
        "a pose of `to` flipped where its mate is opposed".to_string()
    };
    format!(
        "{holds}, write one {kind} mate in their place, each side {sides} ({sense}; \
         `Doc.finer_mate` writes it){leaves}; or "
    )
}

/// **The recourse a [`MateFault::Unpinned`] ends on**: what an author
/// writes for a bundle that leaves a freedom unwritten.
pub const UNPINNED_RECOURSE: &str = "write each freedom the mates leave as a value, the constant 0 \
     where the two spaces agree — with no mate, a slide along each of the target's x, y and z and \
     a chain of three spins about its axes, no two in a row about one axis; beside a flag mate, \
     the slide with no axis, along its line; beside a pivot mate, the spin with no axis — or mate \
     the copy";

/// Why a lever could not be formed for a mate: one of its parts' reach
/// is not in hand, the member stands on no
/// instance, or the lever the two parts form is out of the format's
/// range.
#[derive(Debug, Clone, PartialEq)]
pub enum LeverRefusal {
    /// **The reach's own refusal**, named against the instance the
    /// solve was asking for and the part it stands on: the reach's
    /// vocabulary has its one home in [`ReachRefusal`], and the lever
    /// adds only its subject.
    Reach {
        /// The instance.
        instance: RecipeNodeId,
        /// Its part.
        part: crate::ident::DocRef,
        /// Why the part's reach is not in hand.
        refusal: ReachRefusal,
    },
    /// **A copied shape's reach**, refused: the body a placement
    /// copies has no finite extent to lever an angle over.
    Shape {
        /// The node whose body it is.
        shape: RecipeNodeId,
        /// Why its reach is not in hand.
        refusal: ReachRefusal,
    },
    /// **A carriage's reach**, refused: what a reader of a frame's turn
    /// carries through it (a profile's loops or sweep on a face's chart
    /// or a datum's frame; a mirror's, a split's or a measure's body
    /// through a datum's) has no finite extent to lever the turn over.
    Carried {
        /// The node whose body it is.
        shape: RecipeNodeId,
        /// Why its reach is not in hand.
        refusal: ReachRefusal,
    },
    /// Both parts' reach is in hand, but the lever they form with the
    /// datum's own terms is a length the format cannot decide a tilt
    /// over ([`coset::Arm::of`]): each half is finite where it is
    /// read, and their sum, or its square, overflows.
    OutOfRange {
        /// The two parts' reach, summed.
        parts: f64,
        /// The poses' own distances from their origins.
        datum: f64,
    },
    /// The lever is formed, but it is no longer than the band's zero
    /// threshold, so every tilt levered over it reads zero and no
    /// angle can be decided ([`coset::Arm::decides_over`]): what the
    /// turn carries is smaller than the tolerance can see.
    BelowZeroBand {
        /// The lever, in metres.
        arm: f64,
        /// The band's zero threshold, in metres.
        zero: f64,
    },
    /// **The turn's lever on its own two directions passes the run's
    /// rounding reach under every orientation** (`[placement.values]`;
    /// the geom-core README, "Float rounding"): twice the arm over the
    /// chord from the pole, at the orientation that puts the copy's
    /// mated direction nearest the target's, is longer than the run's
    /// rounding can hold, or cannot be decided shorter. What the turn
    /// carries reaches too far for this `ε`; no orientation to write
    /// clears it.
    PastRoundingReach {
        /// The lever at the nearest orientation, in metres, read for the
        /// report.
        lever: f64,
        /// The run's rounding reach, in metres.
        reach: f64,
    },
    /// **A direction that ends a turn runs too nearly along its axis for
    /// what the turn carries** (`crate::pose::CutOf::is_by_a_direction`):
    /// the arm over the sine of the angle between them is longer than the
    /// run's rounding can hold, or cannot be decided shorter. Of a direction
    /// or an axis read off such a turn before it, the sine is the product of
    /// the two.
    AlongItsAxis {
        /// The sine, read for the report.
        across: f64,
        /// How many turns in a row it is the product of, `1` for a direction
        /// and an axis read off none.
        turns: usize,
        /// The least that holds what the turn carries: its arm over the
        /// run's rounding reach.
        least: f64,
    },
}

// The part's own refusal is numbered in the part, so it is said by its
// own speaker (the part's hold), written as a piece; the instance and the
// node are this document's.
impl crate::spoken::Say for LeverRefusal {
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        match self {
            Self::Reach {
                instance, refusal, ..
            } => say!(
                f,
                by.node_as(*instance, "instance"),
                sentence!("'s part ", Said(&refusal, by))
            ),
            Self::Shape { shape, refusal } => {
                say!(
                    f,
                    "the body ",
                    by.node(*shape),
                    sentence!(" copies ", Said(&refusal, by))
                )
            }
            Self::Carried { shape, refusal } => {
                say!(
                    f,
                    "the body ",
                    by.node(*shape),
                    sentence!(", carried through a frame's turn, ", Said(&refusal, by))
                )
            }
            Self::OutOfRange { parts, datum } => {
                // A half that is not finite has no metre figure to print.
                let length = |f: &mut crate::Sentence, x: f64, of: &str| {
                    if x.is_finite() {
                        write!(f, "{x} m of {of}")
                    } else {
                        write!(f, "a length of {of} that is not finite")
                    }
                };
                f.write_str("its lever, ")?;
                length(f, *parts, "its parts' reach")?;
                f.write_str(" plus ")?;
                length(f, *datum, "its datum")?;
                write!(
                    f,
                    ", is too long for a tilt to be decided over it. {}",
                    geom_core::RANGE_ENDING
                )
            }
            Self::BelowZeroBand { arm, zero } => write!(
                f,
                "its lever, {arm} m, is no longer than the tolerance's zero threshold, {zero} m, \
                 so no tilt can be decided over it: what the turn carries is smaller than the \
                 tolerance can see. Recourse: commit a tolerance finer than what it carries"
            ),
            Self::PastRoundingReach { lever, reach } => write!(
                f,
                "its turn's lever, {lever} m at the orientation nearest the target, passes, or \
                 cannot be decided within, the run's rounding reach, {reach} m, so no \
                 orientation decides the turn: what it \
                 carries reaches too far from its origin for this tolerance's rounding. \
                 Recourse: bring what the turn carries nearer its origin, or commit a coarser \
                 tolerance"
            ),
            // No angle in the document is the product's.
            Self::AlongItsAxis {
                turns: turns @ 2.., ..
            } => write!(
                f,
                "its turn is read off a pose that was itself turned so, {turns} turns in a row: \
                 what rounding leaves of the first is multiplied by those after it, and would \
                 leave the copy turned wrong by more than the tolerance. Recourse: end the \
                 earliest of those turns by a face or an edge that stands further across the \
                 axis it turns about, read this turn off the parts' own faces and edges, or \
                 commit a coarser tolerance"
            ),
            Self::AlongItsAxis { across, least, .. } => {
                use geom_core::{Dimension, Notation, Tell as _, Told};
                let degrees = |sine: &f64| {
                    let off =
                        Told::computed(&geom_core::Real::asin(sine.min(1.0)), Dimension::Angle);
                    off.told_in(Notation {
                        angle: geom_core::quantity::DEG,
                        ..Notation::CANONICAL
                    })
                    .to_string()
                };
                write!(
                    f,
                    "what is to end its turn about its axis runs almost along that axis, {} off \
                     it, so rounding would leave the copy turned wrong by more than the \
                     tolerance: a copy of this size needs {} or more. Recourse: read a face or an \
                     edge that stands further across the axis, or commit a coarser tolerance",
                    degrees(across),
                    degrees(least)
                )
            }
        }
    }
}

/// The refusal where no document is at hand: each node by its tag.
impl core::fmt::Display for LeverRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

/// A typed mate refusal (D9: fail loud, never a guess). Every arm names
/// its subject — the mate, the pair, the predicate, the residual, or
/// the two documents a mispaired read named.
///
/// **Which mate an arm is about is read per arm by its two consumers,
/// `viewer::nodes::blamed_mates` and `pncad_py::MateFaultPayload`.**
/// [`Self::PosesOfAnotherDocument`] names no mate and reaches no row,
/// being raised by [`SolvedPoses::placement`] and never inserted in a
/// fault map.
#[derive(Debug, Clone, PartialEq)]
pub enum MateFault {
    /// The solve is a solve of ANOTHER document (DI3). Names no mate
    /// and reaches no row.
    PosesOfAnotherDocument {
        /// The document whose placement was asked for.
        expected: crate::ident::DocumentId,
        /// The document the solve is of.
        found: crate::ident::DocumentId,
    },

    /// **A constraint any of whose equations the rest of its bundle
    /// already fixes** (D10; FORK-S3O): a mate places and never checks,
    /// so none is verified and kept. Decided by subgroup algebra over
    /// the families the bundle's definitions name, measuring nothing,
    /// pinned or not: the edit doors refuse the constraint being
    /// written, and the solve, for a state no door saw (a load, a
    /// rebind), names every constraint whose equations the others
    /// already fix. Constraints have no order, so none of them is "the
    /// later one".
    Overconstrained {
        /// The placement.
        placement: RecipeNodeId,
        /// Every constraint an equation of which the rest of the bundle
        /// already fixes.
        constraints: Vec<crate::node::ConstraintId>,
        /// The one mate that says what they say together, where their
        /// poses cross; `None` where no one mate does, or a value is among
        /// them.
        finer: Option<FinerOrder>,
        /// How many of the copy's six freedoms the whole bundle leaves.
        free: u8,
    },
    /// **A bundle leaves a freedom unwritten** (D10
    /// `[placement.placement]`): its mates and values together set every
    /// freedom of the copy, so a bundle that leaves one unset, an empty
    /// one included, is refused at the door, and an unwritten freedom
    /// cannot be represented.
    Unpinned {
        /// The placement.
        placement: RecipeNodeId,
        /// How many of the copy's six freedoms the bundle leaves.
        free: u8,
    },
    /// **A mate's `on` does not read the copy** (D10): its pose reads
    /// geometry other than the placement's shapes (or, for an instance,
    /// its own output), so it pins nothing of that placement.
    NotOnTheCopy {
        /// The mate.
        mate: MateRef,
    },

    /// A datum's mate whose `on` is not the datum's own frame read
    /// plainly or through its xy plane, its z axis or its origin
    /// (D10 `[placement.datums]`).
    NotTheDatumsOwn {
        /// The mate.
        mate: MateRef,
    },

    /// The mate's lever could not be formed: the copy's reach is not in
    /// hand, so no verdict over its extent can be levered.
    Unleverable {
        /// The mate.
        mate: MateRef,
        /// Why — boxed: the refusal carries the shape and the reach's
        /// own refusal,
        /// and the fault's every other arm stays the size it is.
        refusal: Box<LeverRefusal>,
    },

    /// **A mate equates poses of two kinds** (FORK-S3M): the kind is
    /// the primitive, so a plane mated to an axis is no mate.
    KindsDiffer {
        /// The mate.
        mate: MateRef,
        /// The kind `on` reads.
        on: crate::VarKind,
        /// The kind `to` reads.
        to: crate::VarKind,
    },
    /// **A value's freedom has no chart**: a slide beside a ball,
    /// which leaves it no translation to measure.
    NoChart {
        /// The value.
        value: MateRef,
        /// Why.
        why: NoChartWhy,
    },
    /// **A mate's orientation is written backwards** (D10
    /// `[placement.values]`): the mated direction lies opposite to where
    /// the orientation puts the copy's, within the band about that one
    /// pole, where the least turn has no answer. Decided at evaluation.
    Backwards {
        /// The mate.
        mate: MateRef,
        /// The orientation written.
        orient: Orientation,
        /// The orientation nearest it that puts the copy's mated
        /// direction nearest the mated one: the one to write.
        write: Orientation,
    },
    /// **A mate holding a sense and an orientation against its kind**
    /// (D10 `[placement.mates]`): a plane, an axis, a pivot or a
    /// direction mate holding none, or a point, a flag or a frame mate
    /// holding them, beside which there is no sense and no orientation ([`holds_sense`]).
    Unoriented {
        /// The mate.
        mate: MateRef,
        /// The kind its poses read.
        kind: crate::VarKind,
    },
    /// **A side of a sensed mate reading its plane, axis, pivot or
    /// direction reversed** (D10 `[placement.mates]`): an odd count of flips along
    /// its definition in this document, up to a copy's carried pose
    /// ([`reversed_side`]). The mate holds the sense; refused at the
    /// edit door that writes the mate, and at evaluation where a
    /// definition was rewritten under it.
    Reversed {
        /// The mate.
        mate: MateRef,
        /// The variable the first reversed side reads.
        var: crate::VarId,
        /// Which sides, by what flips, and what to write.
        how: Reversal,
    },
    /// **A mate's pose did not evaluate**, in the evaluation layer's
    /// own words: the face it reads is gone or has no plane, a
    /// construction is degenerate, a scalar refused.
    SideUnevaluated {
        /// The mate.
        mate: MateRef,
        /// Which pose.
        side: MateSide,
        /// The evaluation layer's refusal.
        refusal: Box<NodeRefusal>,
    },
    /// **The direction or axis a value reads did not evaluate**, in the
    /// evaluation layer's own words.
    ReadUnevaluated {
        /// The value.
        value: MateRef,
        /// The evaluation layer's refusal.
        refusal: Box<NodeRefusal>,
    },
}

/// **The pairing predicate's finding, in this door's vocabulary.**
///
/// A2a's rule is one predicate (`ident::mispaired`) and one arm per
/// error type over it. The projection lives HERE, at the type that
/// owns the arm, so a door that runs the predicate writes `?` or
/// `m.into()` and no site re-spells which field goes where.
impl From<crate::ident::Mispaired> for MateFault {
    fn from(m: crate::ident::Mispaired) -> Self {
        Self::PosesOfAnotherDocument {
            expected: m.expected,
            found: m.found,
        }
    }
}

impl MateFault {
    /// **The refusal this fault carries, when it carries one**: the
    /// node that raised it and the refusal, which the sentence points
    /// at and never renders ([`crate::NodeErrorKind::carried_chain`]).
    ///
    /// Exhaustive, so an arm that comes to carry another node's
    /// refusal says so here rather than being drawn as though it did
    /// not.
    #[must_use]
    pub fn carried(&self) -> Option<(RecipeNodeId, &NodeRefusal)> {
        match self {
            Self::SideUnevaluated { refusal, mate, .. } => Some((mate.placement, refusal)),
            Self::ReadUnevaluated { refusal, value } => Some((value.placement, refusal)),
            Self::PosesOfAnotherDocument { .. }
            | Self::Overconstrained { .. }
            | Self::Unpinned { .. }
            | Self::NotOnTheCopy { .. }
            | Self::NotTheDatumsOwn { .. }
            | Self::Unleverable { .. }
            | Self::KindsDiffer { .. }
            | Self::NoChart { .. }
            | Self::Backwards { .. }
            | Self::Unoriented { .. }
            | Self::Reversed { .. } => None,
        }
    }

    /// **Every refusal this fault carries, outermost first**, each with
    /// the document its node is in — the mate's own at the first level
    /// ([`crate::NodeErrorKind::carried_chain`]).
    pub fn carried_chain(&self) -> crate::CarriedChain<'_> {
        crate::CarriedChain::from_first(self.carried(), crate::CarriedIn::ThisDocument)
    }
}

/// **What the mate solve's predicates decide, in words** (the lookup is
/// `decision::words`): each is decided where a placement's bundle is
/// solved (`coset`, and the chart its values are read on), so a flip
/// between two runs of a placement reads what turned.
pub(crate) const DECISION_WORDS: &[(geom_core::Predicate, &str)] = &[
    (
        MateRead::AxesParallel.erased(),
        "whether a mate's two axes are parallel",
    ),
    (
        MateRead::AxisNormalPerpendicular.erased(),
        "whether a mate's axis lies across its plane's normal",
    ),
    (
        MateRead::AxisPointOffset.erased(),
        "whether a mate's point lies on its axis",
    ),
    (
        MateRead::PointHeld.erased(),
        "whether a pose the copy could stand at leaves a mated point where the mate holds it",
    ),
    (
        MateRead::ChartPole.erased(),
        "whether the mated direction lies opposite to where the orientation puts the copy's",
    ),
    (
        MateRead::ChartNearest.erased(),
        "whether the mated direction lies opposite to where the orientation nearest the target puts the copy's",
    ),
    (
        geom_core::LeastTurn::Conditioning.erased(),
        "whether a chart's least turn is determined at the tolerance by the two directions it turns between",
    ),
    (
        MateRead::FaceSelectionPole.erased(),
        "whether a face's chart's least turn has an answer over the session box, before what it carries is read",
    ),
    (
        MateRead::DatumSelectionPole.erased(),
        "whether a datum's least turn has an answer over the session box, before its readers decide it",
    ),
    (
        MateRead::ReadSlideWithin.erased(),
        "whether a placement's slide along a read direction stands off what its mates leave by no more than the tolerance",
    ),
    (
        MateRead::SlidesIndependent.erased(),
        "whether a placement's slides, along the directions they name, are independent",
    ),
    (
        MateRead::TurnAcross.erased(),
        "whether the direction that ends a copy's turn runs far enough across its axis to say it over the copy",
    ),
];

geom_core::decisions! {
    /// **What the mate solve decides**, and what the doors a gesture
    /// seats a copy through decide beside it.
    pub enum MateRead {
        /// Whether two axes are parallel.
        AxesParallel,
        /// Whether an axis lies across a plane's normal.
        AxisNormalPerpendicular,
        /// Whether a point lies on an axis.
        AxisPointOffset,
        /// A pose a copy could stand at leaves a mated point where the
        /// mate holds it.
        PointHeld,
        /// A placement's chart's least turn: its pole verdict.
        ChartPole,
        /// The least turn an unoriented placement is read against, from
        /// the orientation nearest its target.
        ChartNearest,
        /// A face's chart's least turn where it is selected before the
        /// extent it is consumed over exists (`value::Chart::selected`):
        /// its pole verdict over the session box.
        FaceSelectionPole,
        /// A datum's least turn where it mints it (`value::DatumChart`):
        /// its pole verdict over the session box.
        DatumSelectionPole,
        /// Whether a read slide's stand-off is within the band: the
        /// length its value would leave the copy off what the mates
        /// leave, its value times its direction's tilt out of it.
        ReadSlideWithin,
        /// Whether a bundle's slides, along the directions they name,
        /// are independent.
        SlidesIndependent,
        /// Whether a direction that ends a turn runs far enough across its
        /// axis for the copy it turns: the run's rounding reach times the
        /// sine of the angle between them, less the copy's arm.
        TurnAcross,
        /// The snap's least turn ([`turn_onto`]).
        SnapTurn,
        /// A seat's direction, carried back into the copy's own
        /// coordinates.
        SeatUnplaced,
        /// Which side of the chart's cut a spin's azimuth lies.
        SpinCutSide,
    }
}

// Every node the fault names is in the mate's own document; a part's
// face and refusal are numbered in the part and said by their own
// speaker, written as pieces. The mate is said by what it is, so a frame that has already
// named it ([`crate::spoken::Speaker::about`]) reads `this mate`.
impl crate::spoken::Say for MateFault {
    #[allow(clippy::too_many_lines)] // one arm per variant, each short
    fn say(&self, f: &mut crate::Sentence, by: crate::spoken::Speaker<'_>) -> core::fmt::Result {
        use crate::spoken::Said;
        let mate_ = |m: MateRef| by.mate(m);
        // What a placement places, as its sentence says it: the datum
        // itself, any other placement its copy.
        let placed = |placement: RecipeNodeId| {
            if by.spoken(placement).kind() == Some("Datum") {
                "datum"
            } else {
                "copy"
            }
        };
        let ids = |placement: RecipeNodeId, ids: &[crate::node::ConstraintId]| {
            ids.iter()
                .map(|&id| by.constraint_numeral(MateRef { placement, id }))
                .collect::<Vec<_>>()
                .join(", ")
        };
        match self {
            // The two ids ride the payload; the sentence names the roles.
            Self::PosesOfAnotherDocument { .. } => f.write_str(
                "a placement was asked of a solve of another document than the one it was \
                 asked for, so no frame is read. Recourse: solve the document whose placement \
                 is asked for, and read it off that solve",
            ),
            Self::Overconstrained {
                placement,
                constraints,
                finer,
                free,
            } => {
                let one = |id| {
                    by.constraint_numeral(MateRef {
                        placement: *placement,
                        id,
                    })
                };
                let pivot = finer
                    .as_ref()
                    .is_some_and(|one| one.kind == crate::VarKind::Pivot);
                let finer = finer
                    .as_ref()
                    .map_or(String::new(), |finer| finer_order_said(finer, one));
                let which = match constraints.as_slice() {
                    [_] => "constraint",
                    _ => "each of constraints",
                };
                let it = placed(*placement);
                let left = match free {
                    // The kinds count an axis and a plane as they stand
                    // to each other at large.
                    0 if pivot => format!(
                        "the bundle pins its {it}, unless the axis is square to the plane, where \
                         it leaves a spin"
                    ),
                    0 => format!("the bundle pins its {it}"),
                    1 => format!("the bundle leaves its {it} one freedom"),
                    n => format!("the bundle leaves its {it} {n} freedoms"),
                };
                say!(
                    f,
                    by.node(*placement),
                    format_args!(
                        "'s {which} {} fixes an equation the rest of its bundle already fixes \
                     ({left}). Recourse: {finer}{OVERCONSTRAINED_RECOURSE}",
                        ids(*placement, constraints)
                    )
                )
            }
            Self::Unpinned { placement, free } => {
                let left = match free {
                    1 => "one freedom".to_string(),
                    n => format!("{n} freedoms"),
                };
                let it = placed(*placement);
                say!(
                    f,
                    by.node(*placement),
                    format_args!(
                        "'s bundle leaves {left} of its {it} unwritten, and every bundle pins its \
                     {it}. Recourse: {UNPINNED_RECOURSE}"
                    )
                )
            }
            Self::NotOnTheCopy { mate } => say!(
                f,
                mate_(*mate),
                "'s `on` pose reads geometry other than the copy its placement defines, so \
                 it pins nothing of it. Recourse: read `on` off the placement's shapes, or move \
                 the constraint to the placement it pins"
            ),
            Self::NotTheDatumsOwn { mate } => say!(
                f,
                mate_(*mate),
                "'s `on` pose is not its datum's own frame. Recourse: read `on` as the datum's \
                 frame, its xy plane, its z axis or its origin"
            ),
            Self::Unleverable { mate, refusal } => {
                say!(f, mate_(*mate), ": ", Said(&**refusal, by))
            }
            Self::KindsDiffer { mate, on, to } => {
                say!(f, mate_(*mate), kinds_differ_said(*on, *to))
            }
            Self::NoChart {
                value,
                why: NoChartWhy::SlideTurnsABall,
            } => say!(
                f,
                mate_(*value),
                format_args!(
                    " sets a slide beside a ball mate, which fixes every translation, so the \
                 slide could only turn the {} about the ball. Recourse: set the turn as a \
                 spin value, or pin it by a frame mate and its values",
                    placed(value.placement)
                )
            ),
            Self::NoChart {
                value,
                why: NoChartWhy::SlidesDoNotSpan { along, write },
            } => {
                let along = match along {
                    Some(axis) => format!(
                        ": the mate's direction lands on the slide along {}, which a plane \
                         mate fixes and an axis mate leaves",
                        axis_name(*axis)
                    ),
                    None => String::new(),
                };
                say!(
                    f,
                    mate_(*value),
                    format_args!(
                        "'s slides do not span what its mate leaves{along}. Recourse: write the \
                     slides along {write} instead, or an orientation that puts the {}'s mated \
                     direction where the slides written meet it",
                        placed(value.placement)
                    )
                )
            }
            Self::NoChart {
                value,
                why: NoChartWhy::ReadSlidesDoNotSpan,
            } => say!(
                f,
                mate_(*value),
                "'s slides do not span what its mates leave where they evaluate: a slide along \
                 a direction read off a body would stand the copy off the plane or the line the \
                 mates leave by more than the tolerance (its value times the direction's tilt \
                 out of it), or runs along another slide. Recourse: write a shorter slide, read \
                 a direction that lies in what the mates leave, or slide along the line of an \
                 axis or a flag mate, or beside any other along a target axis"
            ),
            Self::NoChart {
                value,
                why: NoChartWhy::NoCarriedAxis,
            } => say!(
                f,
                mate_(*value),
                "'s slide runs along a target axis, and a flag mate fixes every turn and leaves \
                 one slide, along its line. Recourse: write that one slide with no axis \
                 (`Coord.slide()`), or along a direction read there that runs along the line"
            ),
            Self::Backwards {
                mate,
                orient,
                write,
            } => say!(
                f,
                mate_(*mate),
                format_args!(
                    "'s orientation ({orient}) puts the {}'s mated direction opposite to the \
                 mated one, where no least turn is decided. Recourse: write the orientation \
                 {write}",
                    placed(mate.placement)
                )
            ),
            Self::Unoriented { mate, kind } => say!(f, mate_(*mate), unoriented_said(*kind)),
            Self::Reversed { mate, var, how } => say!(
                f,
                mate_(*mate),
                format_args!("'s `{}` side reads ", how.side.name()),
                by.read(*var),
                reversed_said(how)
            ),
            // The refusal is the pose's own, drawn on the carried line.
            Self::SideUnevaluated { mate, side, .. } => say!(
                f,
                mate_(*mate),
                format_args!(
                    "'s `{}` pose did not evaluate, so the bundle is not folded. Recourse: \
                 repair the pose's definition, or what it reads",
                    side.name()
                )
            ),
            Self::ReadUnevaluated { value, .. } => say!(
                f,
                "the direction or axis ",
                mate_(*value),
                " reads did not evaluate, so the bundle is not folded. \
                 Recourse: repair the pose's definition, or what it reads"
            ),
        }
    }
}

/// What a mate of two kinds is refused for ([`MateFault::KindsDiffer`]),
/// after the mate's name.
fn kinds_differ_said(on: crate::VarKind, to: crate::VarKind) -> String {
    format!(
        " equates an `on` pose of kind {on} with a `to` pose of kind {to}; a mate's two poses are \
         of one kind, which is its primitive. Recourse: read both poses as one kind, through a \
         role where one is finer"
    )
}

/// What a mate holding a sense against its kind is refused for
/// ([`MateFault::Unoriented`]), after the mate's name.
fn unoriented_said(kind: crate::VarKind) -> String {
    let a = article(kind);
    if holds_sense(kind) {
        format!(
            " holds no sense, and {a} {kind} mate holds its sense, same or opposed, beside its \
             orientation. Recourse: write its sense"
        )
    } else {
        format!(
            " holds a sense, and {a} {kind} mate fixes no one direction, so it holds no sense and \
             no orientation. Recourse: write neither, a rotation it leaves as spin values, and a \
             flag or a frame turned over as a flip on its side"
        )
    }
}

/// What a sensed mate reading a side reversed is refused for
/// ([`MateFault::Reversed`]), after what the side reads.
fn reversed_said(how: &Reversal) -> String {
    const CUTTER: &str = "the plane its line is cut by, or of the axis its frame is built through";
    let by = |flips: RefusedFlips| {
        let outside = "by an odd count of flips along its definition";
        match (flips.outside, flips.beside) {
            (_, false) => outside.to_string(),
            (false, true) => format!("by a flip, inside a copy's carried pose, of {CUTTER}"),
            (true, true) => {
                format!("{outside}, and by one more, inside a copy's carried pose, of {CUTTER}")
            }
        }
    };
    let out = |flips: RefusedFlips| match (flips.outside, flips.beside) {
        (_, false) => "read it unflipped",
        (false, true) => "take out that flip and no other",
        (true, true) => "take out both, and no other flip inside the carried pose",
    };
    let (reversed, take_out) = match how.other {
        None => (by(how.flips), out(how.flips).to_string()),
        Some(other) if other == how.flips && !other.beside => (
            format!(
                "and so does its `{}` side, each {}",
                how.side.other().name(),
                by(other)
            ),
            "read both unflipped".to_string(),
        ),
        Some(other) => {
            let (side, second) = (how.side.name(), how.side.other().name());
            (
                format!(
                    "{}, and so does its `{second}` side, {}",
                    by(how.flips),
                    by(other)
                ),
                format!(
                    "for `{side}`, {}; for `{second}`, {}",
                    out(how.flips),
                    out(other)
                ),
            )
        }
    };
    let negate = if how.negate {
        ". Where a document already stood a copy by this mate, negate its spin too, and its slide \
         along the mate's own direction, or the copy moves"
    } else {
        ""
    };
    let write = if how.flips.turns() == how.other.is_some_and(RefusedFlips::turns) {
        "keep"
    } else {
        "write"
    };
    format!(
        " reversed, {reversed}, and the mate holds the sense. Recourse: {take_out}, and {write} \
         the sense {}{negate}",
        how.write
    )
}

/// The article before a pose kind's word.
fn article(kind: crate::VarKind) -> &'static str {
    match kind {
        crate::VarKind::Axis => "an",
        _ => "a",
    }
}

/// An axis's letter.
fn axis_name(axis: TargetAxis) -> &'static str {
    match axis {
        TargetAxis::X => "x",
        TargetAxis::Y => "y",
        TargetAxis::Z => "z",
    }
}

/// The fault where no document is at hand: each node by its tag.
impl core::fmt::Display for MateFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        crate::spoken::display_said(self, crate::spoken::Speaker::TAG, f)
    }
}

impl MateFault {
    /// **The fault as the frame holding the mate's document says it**:
    /// each node as `doc` holds it now ([`crate::Doc::spoken`]). A fault
    /// is memoized with the solve and the evaluation, so it holds ids,
    /// never a label.
    #[must_use]
    pub fn spoken<P: crate::program::ProfilePayload>(
        &self,
        doc: &crate::doc::Doc<P>,
    ) -> crate::Sentence {
        crate::spoken::spoken_by(self, doc)
    }
}

impl core::error::Error for MateFault {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::ConstraintId;

    /// [`Constraint::numbered`] keeps the kinds in the order written,
    /// mates and values interleaved, each under the placeholder of its
    /// position from `1`.
    #[test]
    fn numbered_holds_each_kind_in_order_under_its_placeholder() {
        let var = |i| crate::VarId::new(i, 0);
        let mate: Mate = Mate {
            on: crate::pose::RoleRead::plain(var(1)),
            to: crate::pose::RoleRead::plain(var(2)),
            sensed: None,
        };
        let value = |axis| {
            ConstraintKind::Value(Value {
                coord: Coord::slide(axis),
                by: var(3),
            })
        };
        let kinds = vec![
            value(TargetAxis::X),
            ConstraintKind::Mate(mate),
            value(TargetAxis::Y),
        ];
        let numbered = Constraint::numbered(kinds.clone());
        assert_eq!(
            numbered.iter().map(|c| c.id).collect::<Vec<_>>(),
            (1..=3).map(ConstraintId::placeholder).collect::<Vec<_>>(),
            "each kind under the placeholder of its position, from 1"
        );
        assert_eq!(
            numbered.into_iter().map(|c| c.kind).collect::<Vec<_>>(),
            kinds,
            "the kinds in the order written"
        );
    }
}
