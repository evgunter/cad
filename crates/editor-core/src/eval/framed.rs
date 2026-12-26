//! **A body value and the frame it computes in** (D10
//! `[placement.frame]`).
//!
//! A body value is [`Framed`]: the body in its own coordinates, shared
//! by `Arc`, and one map from them into its space's coordinates. A copy
//! keeps its source's `Arc` under the composed map and is never
//! rebuilt.
//!
//! **The computing frame is a conditioning choice.** `[placement.frame]`
//! has an operation over operands in one space compute in a frame
//! "chosen so its arithmetic is well conditioned", the first operand's
//! "where conditioning does not decide". The choice here is
//! [`Framed::computing_among`]: the first operand in its space's
//! coordinates ([`Frame::Own`], read through no map, so the others are
//! read through their own placements and not through a widened
//! rotation's inverse on an enclosure lane), else the first operand. The
//! choice reads the frames' structure and no value, so the `f64` witness
//! and every lane over a box decide in one frame. A reading within an
//! operand that asks it about another's point
//! ([`topo::Seat::into_own`]) does send that point through the inverse.
//! Every operation over operands of one space takes it — the gathers
//! (the `⊔`, a distribute's assembly, the product), the booleans' fold
//! and subtract, measure, clearance and its witness rebuild, the
//! coincidence replay's carrier verdict — and reads the other through
//! [`Framed::relative`], the one door between two operands of a space;
//! its result is in the frame it computed in. Copies more than the
//! session box apart stand past it in either one's frame, so an
//! operation over them refuses where each stands inside it
//! (`work/onehome/an-operation-over-far-apart-copies-has-no-conditioned-computing-frame.md`).
//!
//! **A reading moves no operand.** A reader that relates two operands
//! (measure, clearance and its witness, the replay's carrier verdict,
//! the at-rest quieting rule) takes the other through
//! [`Framed::seat`]: its body as it stands and the relative motion each
//! datum it takes off it goes through ([`topo::Seat`]). An operation
//! that builds one body out of its operands hands them to the kernel's
//! door where they stand, and the door moves each one not in its
//! computing frame: the Boolean pair, the n-ary fold and the at-rest
//! intersection through a placed operand ([`topo::Placed`],
//! `topo::boolean_placed`, `topo::nary_placed`), each gather of copies
//! into one aggregate (the `⊔`, a distribute's assembly, the product)
//! through [`Framed::graft_into`], which moves the copy's data into the
//! aggregate's and asks the session box of the image. Every such motion
//! is counted once, at [`Framed::moving_into`].
//!
//! A construction computes in its own coordinates ([`Frame::Own`]). A
//! one-input construction over a body — blend, shell, split, mirror —
//! computes in that body's frame, there being no second operand to
//! condition against.
//!
//! **Where a body stands is asked by the door that puts it there**
//! ([`Framed::asked_where_it_stands`]). The box is a cube about the
//! space's origin, so it holds the convex hull of any body it holds, and
//! a result that lies within its operand's hull stands where the box
//! already admitted its operand. The doors that ask are those whose
//! result need not lie within that hull:
//! - a copy's placement and a profile's sketch frame, which stand a body
//!   by a map;
//! - a sweep lifted along its profile's `z`, which stands it by the lift;
//! - the mirror, whose reflection can carry the image off the operand's
//!   hull and past the box while its source stands inside it.
//!
//! Every other one-input operation's result lies within its operand's
//! hull. A blend or chamfer removes material at a convex edge and adds it
//! at a concave one, and what it adds lies between the two faces it joins,
//! inside their hull. A split keeps pieces of the operand. A shell is the
//! operand less its inward offset. The twist moves its body whole and
//! asks as a move does, and a tube is built in the world and finished
//! there. A gather builds one body out of its operands, each grafted
//! into its computing frame ([`Framed::graft_into`]), which asks the box
//! of each image there, and its finish asks of the whole.
//!
//! Nothing here composes a body into its space's coordinates for a
//! reader outside the model: that is `crate::mate::in_space`'s, and only
//! export, the façade's read-outs (`pncad::export`) and the viewer's
//! picture call it.

use std::sync::Arc;

use geom_core::{Real, RigidMotion, RigidMotionError, Tol};
use topo::Body;

/// **The map from a body's coordinates into its space's.**
#[derive(Debug, Clone)]
pub(crate) enum Frame<T: Real> {
    /// The identity: the body is in its space's coordinates. A
    /// construction's frame, and a copy's under the identity bundle as
    /// written.
    Own,
    /// A rigid map, shared: every value computed in one frame holds the
    /// same `Arc`, so two such values relate by the identity without
    /// arithmetic.
    Map(Arc<RigidMotion<T>>),
}

impl<T: Real> Frame<T> {
    /// **Whether the two are one frame**: both `Own`, or one shared map.
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Own, Self::Own) => true,
            (Self::Map(a), Self::Map(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }

    /// The map, `None` for [`Frame::Own`].
    pub(crate) fn map(&self) -> Option<&RigidMotion<T>> {
        match self {
            Self::Own => None,
            Self::Map(m) => Some(m),
        }
    }

    /// **This frame moved by `motion`**: `motion ∘ self`.
    ///
    /// # Errors
    ///
    /// The composition's overflow.
    pub(crate) fn moved(&self, motion: &RigidMotion<T>) -> Result<Self, RigidMotionError> {
        Ok(Self::Map(Arc::new(match self {
            Self::Own => *motion,
            Self::Map(inner) => motion.compose(**inner)?,
        })))
    }

    /// **`self⁻¹ ∘ other`**: the map from `other`'s coordinates into
    /// `self`'s ([`RigidMotion::relative`]), `None` where the two are one
    /// frame, a map they share included.
    ///
    /// # Errors
    ///
    /// The inverse's or the composition's overflow.
    pub(crate) fn relative(
        &self,
        other: &Self,
    ) -> Result<Option<RigidMotion<T>>, RigidMotionError> {
        if self.same(other) {
            return Ok(None);
        }
        RigidMotion::relative(self.map(), other.map())
    }
}

/// **The body a value holds**: a finished body, or its scalar's leaf
/// ([`topo::AtRestPolicy::Leaf`]) where a sweep door, a placement's
/// image or an assemble's graft built it. Read as a body through
/// [`Deref`](core::ops::Deref); a consumer that takes a finished body
/// takes it through [`Held::finished`], the evaluator's one taker door.
///
/// At `f64` and `Probe` both arms hold a finished body. At the box
/// scalars a leaf is tier 2 alone (the switch at
/// [`topo::AtRestPolicy::leaf`]), and a finished body stays finished:
/// its taker does not run tier 3 again, at either lane.
#[derive(Debug)]
pub enum Held<T: topo::AtRestPolicy> {
    /// A finished body: what a verb that finishes its result hands back
    /// (a Boolean's, a split's, a shell's, a draft's, a blend's).
    Finished(Arc<T::Finished>),
    /// The scalar's leaf.
    Leaf(Arc<T::Leaf>),
}

impl<T: topo::AtRestPolicy> Clone for Held<T> {
    fn clone(&self) -> Self {
        match self {
            Self::Finished(body) => Self::Finished(Arc::clone(body)),
            Self::Leaf(body) => Self::Leaf(Arc::clone(body)),
        }
    }
}

impl<T: topo::AtRestPolicy> core::ops::Deref for Held<T> {
    type Target = Body<T>;

    fn deref(&self) -> &Body<T> {
        match self {
            Self::Finished(body) => body,
            Self::Leaf(body) => body,
        }
    }
}

impl<T: topo::AtRestPolicy> Held<T> {
    /// **The finished body**, as a door that takes finished operands
    /// takes it: the held one, or the leaf through the one taker door
    /// ([`topo::take`]: its finish record relogged at `f64` and `Probe`;
    /// at the box scalars a sweep's leaf finished and logged, a `⊔`'s gate
    /// run once per value and its record relogged at every take).
    ///
    /// # Errors
    ///
    /// The finish's findings, at the box scalars; an evaluator node
    /// reads them as [`super::NodeErrorKind::UnfinishedLeaf`].
    pub fn finished(&self, tol: Tol) -> Result<Arc<T::Finished>, topo::NotFinished> {
        match self {
            Self::Finished(body) => Ok(Arc::clone(body)),
            Self::Leaf(leaf) => topo::take::<T>(leaf, tol),
        }
    }

    /// **Why it holds no finished body**: `None` for a finished one, whose
    /// solids a reader may count as its pieces ([`crate::checks`]'s
    /// `pieces` says why). A box scalar's leaf holds no verdict, so its
    /// finish is asked here.
    ///
    /// Not [`Held::finished`]`(tol).err()`, which answers the same: that
    /// door takes an `f64` or `Probe` leaf, and a take relogs the leaf's
    /// finish record. This one asks only whether the body is finished, so
    /// where the leaf is it returns before the take and logs nothing.
    pub(crate) fn unfinished(&self, tol: Tol) -> Option<topo::NotFinished> {
        match self {
            Self::Leaf(leaf) if T::leaf_as_finished(leaf).is_none() => {
                topo::take::<T>(leaf, tol).err()
            }
            Self::Finished(_) | Self::Leaf(_) => None,
        }
    }

    /// **The node whose value holds this has closed with `record`**
    /// ([`topo::AtRestPolicy::leaf_door_closed`]).
    pub(crate) fn door_closed(&self, record: &Arc<geom_core::sym::NodeRecord>) {
        if let Self::Leaf(leaf) = self {
            T::leaf_door_closed(leaf, record);
        }
    }

    /// **What it holds under an isometry**, of the same kind
    /// ([`topo::FinishedBody::moved_by`], [`topo::LeafBody::moved_by`]):
    /// the verdict carried and the session box asked again.
    ///
    /// # Errors
    ///
    /// [`topo::MoveError::Map`] where the data map refuses;
    /// [`topo::MoveError::NotFinished`] where the image reaches past the
    /// session box, a row the move derives again refuses (under a
    /// reflection, any row; under a motion, a stretched line's net row),
    /// or a leaf's image does not finish.
    pub fn moved_by(&self, iso: &topo::Isometry<T>, tol: Tol) -> Result<Self, topo::MoveError> {
        use topo::{FinishedBody, LeafBody};
        Ok(match self {
            Self::Finished(body) => {
                Self::Finished(Arc::new(FinishedBody::moved_by(&**body, iso, tol)?))
            }
            Self::Leaf(body) => Self::Leaf(Arc::new(LeafBody::moved_by(&**body, iso, tol)?)),
        })
    }

    /// **What it holds under a rigid motion** ([`Self::moved_by`]).
    ///
    /// # Errors
    ///
    /// The move's [`topo::NotFinished`] ([`topo::MoveError::under_a_motion`]):
    /// the image reaches past the session box, a row the move derives
    /// again refuses (a stretched line's net row), the map cannot move
    /// or restate the body, or, where it holds a leaf, the leaf's image
    /// does not finish (at `f64` and `Probe`, where a leaf is finished on
    /// its image while the box-scalar switch lives).
    pub fn moved(&self, motion: &RigidMotion<T>, tol: Tol) -> Result<Self, topo::NotFinished> {
        self.moved_by(&topo::Isometry::Proper(*motion), tol)
            .map_err(topo::MoveError::under_a_motion)
    }

    /// **Whether it is in the session box standing under `motion`**
    /// ([`topo::FinishedBody::asked_at`], [`topo::LeafBody::asked_at`]):
    /// asked of the body that holds its verdict, at a dual its base's.
    ///
    /// # Errors
    ///
    /// As [`topo::session_box_at`].
    pub fn asked_at(&self, motion: &RigidMotion<T>, tol: Tol) -> Result<(), topo::MoveError> {
        match self {
            Self::Finished(body) => topo::FinishedBody::asked_at(&**body, motion, tol),
            Self::Leaf(body) => topo::LeafBody::asked_at(&**body, motion, tol),
        }
    }

    /// **The contact records its body holds**
    /// ([`topo::FinishedBody::records`], [`topo::LeafBody::records`]).
    #[must_use]
    pub fn records(&self) -> &topo::ContactRecords {
        match self {
            Self::Finished(body) => topo::FinishedBody::records(&**body),
            Self::Leaf(body) => topo::LeafBody::records(&**body),
        }
    }

    /// Whether the two hold one body, by `Arc`.
    #[must_use]
    pub fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Finished(a), Self::Finished(b)) => Arc::ptr_eq(a, b),
            (Self::Leaf(a), Self::Leaf(b)) => Arc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl Held<f64> {
    /// **The finished body at `f64`**, where both arms hold one: read as
    /// it is, for an `f64`-only reader that is no taker (no relog).
    #[must_use]
    pub fn at_f64(&self) -> &topo::AtRestBody<f64> {
        self.arc()
    }

    /// [`Self::at_f64`]'s `Arc`: what two values are compared by.
    #[must_use]
    pub fn arc(&self) -> &Arc<topo::AtRestBody<f64>> {
        match self {
            Self::Finished(body) | Self::Leaf(body) => body,
        }
    }
}

/// **A body's solids, grouped by what its doors decided between them**:
/// every meeting between two solids of different groups is decided, and
/// one between two of a group is not known to be.
pub(crate) type SolidGroups = std::collections::BTreeMap<topo::SolidKey, u32>;

/// **Which meetings between two solids of a value its doors decided.** The
/// one reader of the two places a value says so: its carry, where a door
/// decided them all ([`super::Carry::censused`]), and its body's groups
/// ([`Framed::groups`]).
#[derive(Clone, Debug)]
pub(crate) enum DecidedPairs {
    /// None.
    Nothing,
    /// Those between two solids of different groups.
    Between(Arc<SolidGroups>),
    /// Every one, inside one solid too.
    Everything,
}

impl DecidedPairs {
    /// What the doors of `body` decided, `censused` on its carry.
    pub(crate) fn of<T: topo::AtRestPolicy>(censused: bool, body: &Framed<T>) -> Self {
        match body.groups() {
            _ if censused => Self::Everything,
            Some(groups) => Self::Between(Arc::clone(groups)),
            None => Self::Nothing,
        }
    }

    /// Whether what solids `a` and `b` do to each other is decided. A solid
    /// its groups do not hold is decided against none.
    pub(crate) fn between(&self, a: topo::SolidKey, b: topo::SolidKey) -> bool {
        match self {
            Self::Nothing => false,
            Self::Between(groups) => {
                matches!((groups.get(&a), groups.get(&b)), (Some(x), Some(y)) if x != y)
            }
            Self::Everything => true,
        }
    }
}

/// **The groups of a door's result**, of a door that reads the cells it
/// made against its operand's other pieces: from `descent`, the operand
/// solids each solid of the result descends from, and `decided`, what the
/// operand's own doors decided.
///
/// Two solids are in different groups where every solid one descends from
/// was decided against every solid the other does: a pair of carried cells
/// by the operand's doors, any other by this one. Two that share a solid of
/// the operand, or descend from two whose meeting nobody decided, are in
/// one, since no door read their carried cells; so are two that a third
/// joins. `None`, nothing decided, where a solid's descent does not read.
pub(crate) fn groups_past(
    descent: &topo::SolidDescent,
    decided: &DecidedPairs,
) -> Option<SolidGroups> {
    if descent.values().any(std::collections::BTreeSet::is_empty) {
        return None;
    }
    let apart = |a: &std::collections::BTreeSet<topo::SolidKey>,
                 b: &std::collections::BTreeSet<topo::SolidKey>| {
        a.iter()
            .all(|&x| b.iter().all(|&y| x != y && decided.between(x, y)))
    };
    let mut groups: Vec<Vec<(topo::SolidKey, &std::collections::BTreeSet<topo::SolidKey>)>> =
        Vec::new();
    for (&solid, from) in descent {
        // Every group this solid is not apart from is one with it.
        let (clear, mut joined): (Vec<_>, Vec<_>) = groups
            .into_iter()
            .partition(|group| group.iter().all(|(_, other)| apart(from, other)));
        joined.push(vec![(solid, from)]);
        groups = clear;
        groups.push(joined.concat());
    }
    let numbered = groups.into_iter().zip(0..);
    Some(
        numbered
            .flat_map(|(group, k)| group.into_iter().map(move |(solid, _)| (solid, k)))
            .collect(),
    )
}

/// **A body value** (the copies ruling): the body in its own
/// coordinates ([`Held`]) and the map from them into its space's.
#[derive(Debug, Clone)]
pub struct Framed<T: topo::AtRestPolicy> {
    body: Held<T>,
    frame: Frame<T>,
    /// Which of its solids' meetings its doors decided ([`Self::groups`]).
    groups: Option<Arc<SolidGroups>>,
}

impl<T: topo::AtRestPolicy> Framed<T> {
    /// A finished body in its space's coordinates: a construction's,
    /// computed in its own.
    #[must_use]
    pub fn own(body: Arc<T::Finished>) -> Self {
        Self::held(Held::Finished(body), Frame::Own)
    }

    /// A leaf in its space's coordinates ([`topo::AtRestPolicy::leaf`]).
    #[must_use]
    pub fn own_leaf(body: Arc<T::Leaf>) -> Self {
        Self::held(Held::Leaf(body), Frame::Own)
    }

    /// A finished `body` in `frame`: an operation's result, computed in
    /// the frame of the operand it computed in.
    pub(crate) fn in_frame(body: Arc<T::Finished>, frame: Frame<T>) -> Self {
        Self::held(Held::Finished(body), frame)
    }

    /// A leaf `body` in `frame`.
    pub(crate) fn in_frame_leaf(body: Arc<T::Leaf>, frame: Frame<T>) -> Self {
        Self::held(Held::Leaf(body), frame)
    }

    /// `body` in `frame`.
    pub(crate) fn held(body: Held<T>, frame: Frame<T>) -> Self {
        Self {
            body,
            frame,
            groups: None,
        }
    }

    /// This, its solids' meetings decided as `groups` says.
    pub(crate) fn grouped(self, groups: Option<Arc<SolidGroups>>) -> Self {
        Self { groups, ..self }
    }

    /// **Which meetings between two of its solids its doors decided**
    /// ([`SolidGroups`]): a split's side's and a shell's, whose door read
    /// what it made against the operand's other pieces (`docs/DESIGN.md`
    /// `[topology.tiers]`, "An op answers only for what it made"). `None`
    /// where no door said. [`DecidedPairs`] reads it.
    pub(crate) fn groups(&self) -> Option<&Arc<SolidGroups>> {
        self.groups.as_ref()
    }

    /// **The body, in its own coordinates.** A reader that relates it to
    /// another body of its space reads that one through
    /// [`Self::relative`].
    #[must_use]
    pub fn body(&self) -> &Body<T> {
        &self.body
    }

    /// What it holds ([`Held`]); [`Held::finished`] is the taker door.
    #[must_use]
    pub fn holding(&self) -> &Held<T> {
        &self.body
    }

    /// The frame it is in.
    pub(crate) fn frame(&self) -> &Frame<T> {
        &self.frame
    }

    /// **Its space's origin, in the body's coordinates**: where a reach
    /// in the space is measured from.
    ///
    /// # Errors
    ///
    /// The inverse's overflow.
    pub(crate) fn space_origin(&self) -> Result<geom_core::Point3<T>, RigidMotionError> {
        self.point_in_body(geom_core::Point3::origin())
    }

    /// **A point of its space, in the body's coordinates**: where a reach
    /// about that point is measured from.
    ///
    /// # Errors
    ///
    /// The inverse's overflow.
    pub(crate) fn point_in_body(
        &self,
        p: geom_core::Point3<T>,
    ) -> Result<geom_core::Point3<T>, RigidMotionError> {
        Ok(match self.frame.map() {
            None => p,
            Some(map) => map.inverse()?.transform_point(p),
        })
    }

    /// **A point of the body, in its space's coordinates**: what a
    /// reader that states a position in the space compares against.
    pub(crate) fn point_in_space(&self, p: geom_core::Point3<T>) -> geom_core::Point3<T> {
        self.frame.map().map_or(p, |map| map.transform_point(p))
    }

    /// **A direction of the body, in its space's coordinates.**
    pub(crate) fn vec_in_space(&self, v: geom_core::Vec3<T>) -> geom_core::Vec3<T> {
        self.frame.map().map_or(v, |map| map.transform_vec(v))
    }

    /// **A unit direction of the body, in its space's coordinates**
    /// ([`RigidMotion::turn`]).
    pub(crate) fn dir_in_space(&self, d: geom_core::UnitVec3<T>) -> geom_core::UnitVec3<T> {
        self.frame.map().map_or(d, |map| map.turn(d))
    }

    /// **A heading stated in its space, in the body's coordinates**: what
    /// a reader measuring the body along a direction of the space (the
    /// step that clears it) measures it along, computing in the body's
    /// frame.
    ///
    /// # Errors
    ///
    /// The inverse's overflow.
    pub fn heading_in_own(
        &self,
        v: geom_core::Vec3<T>,
    ) -> Result<geom_core::Vec3<T>, RigidMotionError> {
        Ok(match self.frame.map() {
            None => v,
            Some(map) => map.inverse()?.transform_vec(v),
        })
    }

    /// **The same body, its frame moved by `motion`**: a placement's
    /// copy, sharing its source's `Arc`.
    ///
    /// # Errors
    ///
    /// The composition's overflow.
    pub(crate) fn moved(&self, motion: &RigidMotion<T>) -> Result<Self, RigidMotionError> {
        Ok(Self {
            body: self.body.clone(),
            frame: self.frame.moved(motion)?,
            groups: self.groups.clone(),
        })
    }

    /// **This value, its placement asked the session box** (D4 ¶4,
    /// `[placement.frame]`): where it stands in its space under a map,
    /// the box asked of it there with no body moved
    /// ([`Held::asked_at`], the question a move asks of its image, read
    /// off the same data, of the body that holds the verdict). A copy's placement is asked by the door
    /// that places it, not by the readers that read it: a placement
    /// ([`super::wire`]'s `place`), a profile's sketch frame
    /// ([`super::ProfileValue::framed`]) and a mirror of a placed copy
    /// (`wire_mirror`: its image stands, under the copy's frame, where
    /// the reflection carried it) each call this; a value in its space's own
    /// coordinates was asked by its own finish. Which one-input
    /// operations need it, and why the rest stand inside their operand,
    /// is the module's account.
    ///
    /// `stood` is what put it there, which the box's refusal names.
    ///
    /// # Errors
    ///
    /// [`super::NodeErrorKind::PastSessionBox`] holding the session box's
    /// finding; [`super::NodeErrorKind::NotFinished`] where a face has no
    /// cover or the map does not map a carrier
    /// ([`topo::MoveError::under_a_motion`]).
    pub(crate) fn asked_where_it_stands(
        self,
        stood: super::StoodBy,
        tol: Tol,
    ) -> Result<Self, super::NodeErrorKind>
    where
        T: geom_core::Decide,
    {
        if let Some(map) = self.frame.map() {
            self.holding()
                .asked_at(map, tol)
                .map_err(|e| super::NodeErrorKind::stood(stood)(e.under_a_motion()))?;
        }
        Ok(self)
    }

    /// **Whether it is in its space's coordinates** ([`Frame::Own`]): a
    /// construction, or a copy under no map. Structural, so every scalar
    /// lane answers it alike.
    pub(crate) fn in_own_frame(&self) -> bool {
        matches!(self.frame, Frame::Own)
    }

    /// **The operand an operation over `operands` computes in**
    /// (`[placement.frame]`, conditioning): the first that is in its
    /// space's coordinates, so no such operand is read through another's
    /// map (a widened rotation's, on an enclosure lane); the first where
    /// none is. The choice reads the frames' structure and no value, so
    /// the `f64` witness and every lane over a box compute in one frame
    /// and take one set of decisions.
    pub fn computing_among<'a>(
        operands: impl IntoIterator<Item = &'a Self> + Clone,
    ) -> Option<&'a Self>
    where
        T: 'a,
    {
        operands
            .clone()
            .into_iter()
            .find(|f| f.in_own_frame())
            .or_else(|| operands.into_iter().next())
    }

    /// **The map between two operands of one space**: from `other`'s
    /// body coordinates into this one's (`self.frame⁻¹ ∘ other.frame`,
    /// [`RigidMotion::relative`]), `None` where the two are in one frame
    /// and the map is the identity.
    ///
    /// # Errors
    ///
    /// The inverse's or the composition's overflow.
    pub fn relative(&self, other: &Self) -> Result<Option<RigidMotion<T>>, RigidMotionError> {
        self.frame.relative(&other.frame)
    }

    /// **`other` as a reader in this one's frame reads it** ([`topo::Seat`]):
    /// its body as it stands, and the relative motion
    /// ([`Self::relative`]) each datum the reader takes off it is mapped
    /// through.
    ///
    /// # Errors
    ///
    /// The relative map's overflow.
    pub(crate) fn seat<'b>(&self, other: &'b Self) -> Result<topo::Seat<'b, T>, RigidMotionError> {
        Ok(topo::Seat::from_motion(other.body(), self.relative(other)?))
    }
}

/// **Why a copy did not graft into an aggregate** ([`Framed::graft_into`]):
/// it did not read into the aggregate's frame, or the graft refused.
#[derive(Debug)]
pub(crate) enum GraftIn {
    /// The relative motion overflowed.
    Motion(RigidMotionError),
    /// The copy's image refused its move
    /// ([`topo::MoveError::under_a_motion`]): it reaches past the session
    /// box, a row the move derives again refuses, or the map cannot move
    /// or restate it.
    Moved(topo::NotFinished),
    /// The graft's own refusal.
    Graft(Box<topo::BooleanError>),
    /// A record the copy holds has no image through the graft's key
    /// bridge ([`topo::AssembleError::Carry`]): the bridge's defect.
    Carry(topo::CarryRefusal),
}

impl GraftIn {
    /// Which kind of cell a [`GraftIn::Carry`] lost, as the refusals
    /// that report it name it.
    pub(crate) fn lost(refusal: &topo::CarryRefusal) -> &'static str {
        use topo::Cell;
        match refusal {
            topo::CarryRefusal::Unmapped {
                cell: Cell::Vertex(_),
                ..
            }
            | topo::CarryRefusal::DivisionUnread {
                cell: Cell::Vertex(_),
                ..
            } => "vertex",
            topo::CarryRefusal::Unmapped {
                cell: Cell::Edge(_),
                ..
            }
            | topo::CarryRefusal::DivisionUnread {
                cell: Cell::Edge(_),
                ..
            } => "edge",
            topo::CarryRefusal::Unmapped {
                cell: Cell::Face(_),
                ..
            }
            | topo::CarryRefusal::DivisionUnread {
                cell: Cell::Face(_),
                ..
            } => "face",
            topo::CarryRefusal::Pair { .. }
            | topo::CarryRefusal::Parted { .. }
            | topo::CarryRefusal::Unread { .. }
            | topo::CarryRefusal::Stale { .. }
            | topo::CarryRefusal::MintedMeeting { .. } => "cell pair",
        }
    }
}

impl GraftIn {
    /// **The refusal as an operation that grafts `copy` raises it**: a
    /// graft's site is read with its operand A the aggregate being built
    /// and its B the copy.
    pub(crate) fn refused<T: geom_core::Real>(
        self,
        copy: super::site::Side<'_, T>,
    ) -> super::NodeErrorKind {
        match self {
            Self::Motion(e) => super::NodeErrorKind::Motion(e),
            Self::Moved(findings) => {
                super::NodeErrorKind::stood(super::StoodBy::ComputingFrame { operands: None })(
                    findings,
                )
            }
            Self::Graft(error) => super::NodeErrorKind::Boolean {
                site: super::Site::of(super::site::of_pair(&error, super::site::Side::Built, copy)),
                error,
            },
            Self::Carry(refusal) => {
                super::NodeErrorKind::Naming(crate::names::NamingError::Emission {
                    what: Self::lost(&refusal),
                })
            }
        }
    }
}

impl<T: topo::AtRestPolicy> Framed<T> {
    /// **The motion that moves this body into `frame`'s coordinates**,
    /// `None` where the two are one frame, counted as the one rigid map
    /// it costs where it is a motion (`counters::rigid_map`): the one
    /// home of that count. It counts each placement the evaluator makes
    /// ([`Self::graft_into`], [`Self::placed_in`]), once per operand and
    /// operation, not each move a kernel door makes of it: the at-rest
    /// localization places a copy once and hands it to every pair it is
    /// in, whose door moves it per pair.
    ///
    /// # Errors
    ///
    /// The relative map's overflow.
    pub(crate) fn moving_into(
        &self,
        frame: &Frame<T>,
    ) -> Result<Option<RigidMotion<T>>, RigidMotionError> {
        let motion = frame.relative(&self.frame)?;
        if motion.is_some() {
            super::counters::rigid_map();
        }
        Ok(motion)
    }
}

impl<T: topo::AtRestPolicy> Framed<T> {
    /// **`held`, this value's body finished, placed in `frame`**
    /// ([`topo::Placed`]): under the motion into `frame` ([`Self::moving_into`],
    /// where that motion is counted), or alone where the two are one frame.
    /// The door it is handed to moves it.
    ///
    /// # Errors
    ///
    /// The relative map's overflow.
    pub(crate) fn placed_in<'a>(
        &self,
        frame: &Frame<T>,
        held: &'a T::Finished,
    ) -> Result<topo::Placed<'a, T::Finished>, RigidMotionError> {
        Ok(topo::Placed::new(held, self.moving_into(frame)?))
    }
}

impl<T: topo::AtRestPolicy + geom_core::Decide> Framed<T> {
    /// **`other` grafted into `dst`, an aggregate computed in `frame`**
    /// ([`Self::computing_among`], [`topo::Assembled::graft_finished`]):
    /// its body as it stands where `other` is in that frame, else its
    /// data moved through its placement into it and the image asked the
    /// session box, as a move of what `other` holds asks and logs it. The
    /// image is the aggregate's data, so this door, which places it,
    /// asks. The records `other`'s body holds ride in with it, the
    /// kernel's carry. The aggregate's own finish decides the rest.
    ///
    /// # Errors
    ///
    /// [`GraftIn::Motion`]: the motion's overflow;
    /// [`GraftIn::Moved`]: the image refused its move;
    /// [`GraftIn::Graft`]: the graft's; [`GraftIn::Carry`]: the carry's.
    pub(crate) fn graft_into(
        frame: &Frame<T>,
        dst: &mut topo::Assembling<T>,
        other: &Self,
        tol: Tol,
    ) -> Result<topo::GraftKeys, GraftIn> {
        let motion = other.moving_into(frame).map_err(GraftIn::Motion)?;
        let grafted = match other.holding() {
            Held::Finished(body) => dst.graft_finished(body, motion, tol),
            Held::Leaf(body) => dst.graft_leaf(body, motion, tol),
        };
        grafted.map_err(|e| match e {
            topo::AssembleError::Graft(topo::boolean::PlacedGraftError::Move(e)) => {
                GraftIn::Moved(topo::MoveError::under_a_motion(e))
            }
            topo::AssembleError::Graft(topo::boolean::PlacedGraftError::Graft(e)) => {
                GraftIn::Graft(Box::new(e))
            }
            topo::AssembleError::Carry(refusal) => GraftIn::Carry(refusal),
        })
    }
}

#[cfg(test)]
mod groups_past_rows {
    #![allow(clippy::unwrap_used)]
    use super::{DecidedPairs, groups_past};
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::Arc;
    use topo::SolidKey;

    /// `n` solid keys.
    fn keys(n: usize) -> Vec<SolidKey> {
        let mut arena = slotmap::SlotMap::<SolidKey, ()>::with_key();
        (0..n).map(|_| arena.insert(())).collect()
    }

    /// **Only solids that descend from different decided pieces are told
    /// apart.** `p` and `q` are a `⊔`'s; a door parts `p` in two and keeps
    /// `q`. The parts of `p` share a group, since no door read `p`'s cells
    /// against each other, and `q` has its own. Where nobody decided `p`
    /// against `q`, or where `p` is missing from what was decided, the three
    /// are one group. A solid that joins two pieces joins their groups, and
    /// one of no descent leaves nothing decided.
    #[test]
    fn the_parts_of_one_piece_and_of_undecided_pieces_stay_together() {
        let k = keys(3);
        let (p, q) = (k[0], k[1]);
        let from = |sets: &[&[SolidKey]]| -> BTreeMap<_, BTreeSet<_>> {
            k.iter()
                .copied()
                .zip(sets.iter().map(|s| s.iter().copied().collect()))
                .collect()
        };
        let parts = from(&[&[p], &[p], &[q]]);
        let between = |held: &[(SolidKey, u32)]| {
            DecidedPairs::Between(Arc::new(held.iter().copied().collect()))
        };
        for decided in [DecidedPairs::Everything, between(&[(p, 4), (q, 7)])] {
            let parted = groups_past(&parts, &decided).unwrap();
            assert_eq!(parted[&k[0]], parted[&k[1]], "the two parts of p");
            assert_ne!(parted[&k[0]], parted[&k[2]], "p's part and q");
            let joined = groups_past(&from(&[&[p], &[p, q], &[q]]), &decided).unwrap();
            assert_eq!(joined[&k[0]], joined[&k[2]], "one solid joins p and q");
            assert_eq!(groups_past(&from(&[&[p], &[], &[q]]), &decided), None);
        }
        for undecided in [
            DecidedPairs::Nothing,
            between(&[(p, 4), (q, 4)]),
            between(&[(q, 0)]),
        ] {
            let one = groups_past(&parts, &undecided).unwrap();
            assert_eq!(one[&k[0]], one[&k[2]], "nobody read p against q");
        }
    }
}
