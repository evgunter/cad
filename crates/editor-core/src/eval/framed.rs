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

/// **A body value** (the copies ruling): the finished body in its own
/// coordinates and the map from them into its space's.
#[derive(Debug, Clone)]
pub struct Framed<T: topo::AtRestPolicy> {
    body: Arc<T::Finished>,
    frame: Frame<T>,
    /// Whether the held body's pieces can be counted, once asked
    /// ([`Self::countable`]). It is about the body in its own
    /// coordinates, so every copy of the body shares it.
    countable: Countable,
}

/// **Whether a body's pieces can be counted, as first read off it**
/// ([`Framed::countable`]). A cache, no part of the value: its `Debug`
/// says nothing of what it holds.
#[derive(Clone, Default)]
struct Countable(Arc<std::sync::OnceLock<Result<(), Uncountable>>>);

impl core::fmt::Debug for Countable {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Countable")
    }
}

/// **Why a body's pieces cannot be counted.**
#[derive(Clone, Debug)]
pub(crate) enum Uncountable {
    /// A shell of it reads no role.
    Shells(topo::ShellClassifyError),
}

impl<T: topo::AtRestPolicy> Framed<T> {
    /// A finished body in its space's coordinates: a construction's,
    /// computed in its own.
    #[must_use]
    pub fn own(body: Arc<T::Finished>) -> Self {
        Self::in_frame(body, Frame::Own)
    }

    /// A finished `body` in `frame`: an operation's result, computed in
    /// the frame of the operand it computed in.
    pub(crate) fn in_frame(body: Arc<T::Finished>, frame: Frame<T>) -> Self {
        Self {
            body,
            frame,
            countable: Countable::default(),
        }
    }

    /// **Whether every shell of the body it holds reads a role**
    /// ([`topo::classify_shells`]), so that its solids are its pieces:
    /// asked of the body the first time, and kept with it. It reads the
    /// body and `tol`, the run's one committed tolerance. Under a symbolic
    /// session or a shape report, which are written as a decision is
    /// taken, it is asked each time.
    ///
    /// # Errors
    ///
    /// Why they cannot be counted.
    // bounds: checks — 2026-08-29, the advisory-check registry: connectedness, the check the
    // registry's doors run
    pub(crate) fn countable(&self, tol: Tol) -> Result<(), Uncountable>
    where
        T: topo::CertifiedPolicy + geom_core::CertifiedBounds,
    {
        let ask = || {
            let classes = topo::classify_shells(&**self.finished(), tol).map_err(Uncountable::Shells)?;
            debug_assert_eq!(
                classes
                    .iter()
                    .filter(|c| c.role == topo::ShellRole::Outer)
                    .count(),
                self.body().solids().count(),
                "a solid is one piece, bounded by one outer shell"
            );
            Ok(())
        };
        if !geom_core::sym::decisions_are_thread_portable() {
            return ask();
        }
        if let Some(kept) = self.countable.0.get() {
            return kept.clone();
        }
        // Asked before the cell is taken, so no asker waits on another
        // that may hold work of its own to share out (`eval/store.rs`,
        // *Why no leaf waits*): two at once may both ask, to one answer.
        let asked = ask();
        self.countable.0.get_or_init(|| asked).clone()
    }

    /// **The body, in its own coordinates.** A reader that relates it to
    /// another body of its space reads that one through
    /// [`Self::relative`].
    #[must_use]
    pub fn body(&self) -> &Body<T> {
        &self.body
    }

    /// **The finished body it holds**, in its own coordinates, shared: what
    /// a door that takes finished bodies takes.
    #[must_use]
    pub fn finished(&self) -> &Arc<T::Finished> {
        &self.body
    }

    /// **The contact records its body holds**
    /// ([`topo::FinishedBody::records`]).
    #[must_use]
    pub fn records(&self) -> &topo::ContactRecords {
        topo::FinishedBody::records(&*self.body)
    }

    /// **Another body in this one's frame** (`test-support`): for rows
    /// that write a value by hand where an evaluation put one.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn with_body(&self, body: Arc<T::Finished>) -> Self {
        Self {
            body,
            frame: self.frame.clone(),
            countable: Countable::default(),
        }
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
            body: Arc::clone(&self.body),
            frame: self.frame.moved(motion)?,
            countable: self.countable.clone(),
        })
    }

    /// **This value, its placement asked the session box** (D4 ¶4,
    /// `[placement.frame]`): where it stands in its space under a map,
    /// the box asked of it there with no body moved
    /// ([`topo::FinishedBody::asked_at`], the question a move asks of its
    /// image, read off the same data, of the body that holds the verdict).
    /// A copy's placement is asked by the door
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
            topo::FinishedBody::asked_at(&*self.body, map, tol)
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
            } => "vertex",
            topo::CarryRefusal::Unmapped {
                cell: Cell::Edge(_),
                ..
            } => "edge",
            topo::CarryRefusal::Unmapped {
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
    /// **This value's body placed in `frame`** ([`topo::Placed`]): under the motion into `frame` ([`Self::moving_into`],
    /// where that motion is counted), or alone where the two are one frame.
    /// The door it is handed to moves it.
    ///
    /// # Errors
    ///
    /// The relative map's overflow.
    pub(crate) fn placed_in(
        &self,
        frame: &Frame<T>,
    ) -> Result<topo::Placed<'_, T::Finished>, RigidMotionError> {
        Ok(topo::Placed::new(&*self.body, self.moving_into(frame)?))
    }
}

impl<T: topo::AtRestPolicy + geom_core::Decide> Framed<T> {
    /// **`other` grafted into `dst`, an aggregate computed in `frame`**
    /// ([`Self::computing_among`], [`topo::Assembled::graft_finished`]):
    /// its body as it stands where `other` is in that frame, else its
    /// data moved through its placement into it and the image asked the
    /// session box, as a move of `other`'s body asks and logs it. The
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
        dst: &mut topo::Assembled<T>,
        other: &Self,
        tol: Tol,
    ) -> Result<topo::GraftKeys, GraftIn> {
        let motion = other.moving_into(frame).map_err(GraftIn::Motion)?;
        dst.graft_finished(&other.body, motion, tol)
            .map_err(|e| match e {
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
