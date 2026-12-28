//! **A dual's finished body and leaf: the base's own, with the dual body
//! beside it** (DUAL-DESIGN DL1, DL3).
//!
//! No body at a dual is finished. A finish at a dual completes the dual
//! body's rows, copies its base values out as a body at the base scalar
//! ([`crate::copy_out::copied_out`]) and runs the base scalar's own finish
//! on that copy; what it keeps is the pair: the base's finished body (or
//! leaf), and the dual body it was copied from, never itself checked.
//!
//! **What a reader reads off which half.** A door's arithmetic and
//! structure read the dual body, through [`OverBase`]'s `Deref` (the
//! supertrait every scalar's finished body and leaf share,
//! [`FinishedBody`], [`LeafBody`]). Every verdict, fact and record is the
//! base's, and these are held by type:
//!
//! - [`FinishedBody::kept_verdict`] is `None` at the pair; its records,
//!   its recital, its census and its flush are the base's.
//! - The session box a placement or a graft asks of a finished body or a
//!   leaf goes through [`FinishedBody::asked_at`] and
//!   [`FinishedBody::placed_image`] (and their [`LeafBody`] twins), which
//!   have no default: the pair answers from its base. The box's pub door
//!   ([`crate::session_box_at`]) is bounded on a scalar that carries no
//!   tangent (`Decide<Value = T>`), so a dual body off the pair's `Deref`
//!   cannot be handed to it. By convention only: its crate-internal body
//!   and the move-and-ask, whose callers are `AtRestBody`'s and `Replay`'s
//!   own impls (neither held by a dual), where the bound cannot be
//!   spelled on their generic impls.
//! - The edge door's box decision reads the value of its reach
//!   (`geom_brep::session_box::past_the_box_as`), at a dual the base's.
//! - Its move is the base's move.
//! - The dual body holds no certificate: an edge's and a chart row's are
//!   empty by type at a dual ([`geom_core::Real::Carries`]).
//!
//! No row tells the base's ask from one asked of the dual body: both
//! decide on the value channel, so no fixture makes them differ. What
//! keeps the ask the base's is the type above, not a row.
//!
//! **Decided on the dual body, before any copy**: tiers 1 and 2 (closed,
//! referentially whole), which read topology the copy keeps key for key,
//! and the completion of its chart rows, whose doors at a dual run their
//! checks on the value channel and refuse where the base's refuse
//! (`geom_brep::PcurveCache::through_the_door`). A move completes the
//! rows it dropped the same way.
//!
//! **What a refused copy says.** The copy stops on the first record its
//! base does not earn, and reads that refusal as the finding the base's
//! validator makes of that record ([`crate::copy_out::CopyOutError`]'s
//! `finding`). The base's own gate never runs, so a dual's finish names
//! one finding where its base's names every finding of the same defect:
//! on a brick with one corner lifted, one edge where the base names three
//! edges and a face; on a body past the session box, the copy's edge door
//! (`EdgeCertification` holding `OutsideSessionBox`) where the base names
//! the walls (`OutsideSessionBox`).
//!
//! At an `f64` base the base's leaf is its finished body; at an `Interval`
//! base it is the base's leaf, tier 2 alone, which its taker finishes
//! ([`crate::AtRestPolicy::take`]).
//!
//! # A tier-3 premise at a dual
//!
//! A reader that states its premise as tier 3's ("tier 3 refuses it
//! first", "tier 3 places each edge on its carriers", "the operand is a
//! finished body") holds it at a dual of a finished pair (a dual's
//! [`AtRestPolicy::Finished`], and its leaf at an `f64` base): the dual
//! body's base values are the body its base finished, so every premise
//! tier 3 holds of the base body holds of the dual body's value channel.
//! A leaf pair over an `Interval` base holds tier 2's alone, as its base
//! does, until its taker finishes it.

use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

use geom_core::{Real, RigidMotion, Tol};

use crate::body::Body;
// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
use crate::ContactRecords;
use crate::face_boxes::HeldBoxes;
use crate::finish::{FinishedBody, KeptVerdict, KernelOnly, LeafBody, MoveError, NotFinished};
use crate::props::AtRestPolicy;

/// **A dual body with its base scalar's finished body or leaf beside it**:
/// `S` is the dual scalar, `B` the base's [`AtRestPolicy::Finished`] (a
/// dual's finished body) or its [`AtRestPolicy::Leaf`] (a dual's leaf).
/// No pair is formed outside this module: from a dual body by
/// [`OverBase::over_copy`] (its base the base's own over its copy), from
/// a pair by a step of the pair's own base ([`OverBase::stepped`], and
/// the census's and the move's literals, each over the pair's own dual
/// body), and from a dual graft by the base's gate over its copy, each
/// pair over the graft's one dual body. So no pair holds two unrelated
/// halves.
pub struct OverBase<S: Real, B> {
    dual: Arc<Body<S>>,
    base: Arc<B>,
    /// The dual body's face boxes, once a search has asked: its keys are
    /// its own, not the base copy's.
    boxes: HeldBoxes<S>,
}

impl<S: Real, B> Clone for OverBase<S, B> {
    fn clone(&self) -> Self {
        Self {
            dual: Arc::clone(&self.dual),
            base: Arc::clone(&self.base),
            boxes: self.boxes.clone(),
        }
    }
}

impl<S: Real, B: fmt::Debug> fmt::Debug for OverBase<S, B> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            dual,
            base,
            boxes: _,
        } = self;
        f.debug_struct("OverBase")
            .field("dual", dual)
            .field("base", base)
            .finish()
    }
}

impl<S: Real, B> OverBase<S, B> {
    /// The base scalar's own finished body or leaf, over the copy of
    /// this dual body: where every verdict and record is read.
    #[must_use]
    pub fn base(&self) -> &B {
        &self.base
    }

    /// The dual body, construction state again; the base is given up.
    #[must_use]
    pub fn into_body(self) -> Body<S> {
        Arc::unwrap_or_clone(self.dual)
    }

    /// **This pair's dual body beside a base `step` makes of this pair's
    /// base**: a take, a census or a move.
    pub(crate) fn stepped<C, E>(
        &self,
        step: impl FnOnce(&Arc<B>) -> Result<Arc<C>, E>,
    ) -> Result<OverBase<S, C>, E> {
        Ok(OverBase {
            dual: Arc::clone(&self.dual),
            base: step(&self.base)?,
            boxes: self.boxes.clone(),
        })
    }
}

impl<S: Real, B> Deref for OverBase<S, B> {
    type Target = Body<S>;

    fn deref(&self) -> &Body<S> {
        &self.dual
    }
}

impl<S, B> OverBase<S, B>
where
    S: AtRestPolicy,
    S::Value: AtRestPolicy,
{
    /// **The one maker of a pair from a dual body**: `dual` copied out,
    /// and `base` (the base scalar's own finish or leaf) run on the copy.
    ///
    /// # Errors
    ///
    /// The copy's refusal ([`copied`]), or the base's.
    pub(crate) fn over_copy(
        dual: Body<S>,
        tol: Tol,
        base: impl FnOnce(Body<S::Value>) -> Result<B, NotFinished>,
    ) -> Result<Self, NotFinished> {
        let copy = copied(&dual, tol)?;
        Ok(Self {
            base: Arc::new(base(copy)?),
            dual: Arc::new(dual),
            boxes: HeldBoxes::default(),
        })
    }
}

/// A dual's finished body: the base's finish over the copy.
type FinishedOver<S> = OverBase<S, <<S as Real>::Value as AtRestPolicy>::Finished>;

/// A dual's leaf: the base's leaf over the copy.
type LeafOver<S> = OverBase<S, <<S as Real>::Value as AtRestPolicy>::Leaf>;

/// **A dual's finish** ([`AtRestPolicy::finish_completed`]): the base's
/// finish of the completed body's copy, handed the records.
///
/// # Errors
///
/// The copy's refusal ([`copied`]), or the base's finish's.
pub(crate) fn finish_completed<S>(
    body: crate::Completed<S>,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    records: ContactRecords,
    tol: Tol,
) -> Result<FinishedOver<S>, NotFinished>
where
    S: AtRestPolicy,
    S::Value: AtRestPolicy,
{
    OverBase::over_copy(body.into_body(), tol, |copy| {
        <S::Value as AtRestPolicy>::finish(crate::Built::of(copy).recording(records), tol)
    })
}

/// **A dual's gate of what its door made**
/// ([`AtRestPolicy::finish_made_completed`]): the base's over the
/// completed body's copy, which keeps every key.
///
/// # Errors
///
/// The copy's refusal ([`copied`]), or the base's gate's.
pub(crate) fn finish_made_completed<S>(
    body: crate::Completed<S>,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    records: ContactRecords,
    made: &crate::Made,
    tol: Tol,
) -> Result<crate::FinishedMade<S>, NotFinished>
where
    S: AtRestPolicy<Finished = FinishedOver<S>>,
    S::Value: AtRestPolicy,
{
    let mut read = crate::MadeRead::default();
    let body = OverBase::over_copy(body.into_body(), tol, |copy| {
        let built = crate::Built::of(copy).recording(records);
        let base = <S::Value as AtRestPolicy>::finish_made(built, made, tol)?;
        read = base.read;
        Ok(base.body)
    })?;
    Ok(crate::FinishedMade { body, read })
}

/// **A dual's leaf** ([`AtRestPolicy::leaf_completed`]): the base's leaf
/// of the completed body's copy, handed the records.
///
/// # Errors
///
/// The copy's refusal ([`copied`]), or the base's leaf's.
pub(crate) fn leaf_completed<S>(
    body: crate::Completed<S>,
    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    records: ContactRecords,
    tol: Tol,
) -> Result<LeafOver<S>, NotFinished>
where
    S: AtRestPolicy,
    S::Value: AtRestPolicy,
{
    OverBase::over_copy(body.into_body(), tol, |copy| {
        <S::Value as AtRestPolicy>::leaf(crate::Built::of(copy).recording(records), tol)
    })
}

/// A dual graft's body beside its copy as a graft at the base scalar.
type GraftCopy<S> = (Arc<Body<S>>, crate::Assembled<<S as Real>::Value>);

/// A dual graft's body, and its copy as a graft at the base scalar: its
/// records and arrivals carried, no kept verdict, so the base's gate
/// derives every arrival.
fn graft_copied<S>(
    assembled: crate::CompletedAssembled<S>,
    tol: Tol,
) -> Result<GraftCopy<S>, NotFinished>
where
    S: AtRestPolicy,
    S::Value: AtRestPolicy,
{
    let crate::Assembled {
        body,
        carried,
        arrivals,
    } = assembled.into_assembled();
    let base = copied(&body, tol)?;
    Ok((
        Arc::new(body),
        crate::Assembled {
            body: base,
            carried,
            arrivals: crate::finish::Arrivals {
                by_solid: arrivals.by_solid,
                parts: arrivals.parts.at_the_base(),
                kept: crate::finish::KeptArrivals::Derived,
                // No arrival is read whole at the copy: the base's gate
                // asks every pair, as it derives every arrival.
                whole: std::collections::BTreeSet::new(),
            },
        },
    ))
}

/// **A dual `⊔`'s gate** ([`AtRestPolicy::finish_assembled_completed`]):
/// the base's gate over the graft's copy.
///
/// # Errors
///
/// The copy's refusal ([`copied`]), or the base's gate's.
pub(crate) fn finish_assembled_completed<S>(
    assembled: crate::CompletedAssembled<S>,
    tol: Tol,
) -> Result<crate::Censused<S>, NotFinished>
where
    S: AtRestPolicy<Finished = FinishedOver<S>>,
    S::Value: AtRestPolicy,
{
    let (dual, base) = graft_copied(assembled, tol)?;
    let censused = <S::Value as AtRestPolicy>::finish_assembled(base, tol)?;
    Ok(crate::Censused {
        body: OverBase {
            dual,
            base: Arc::new(censused.body),
            boxes: HeldBoxes::default(),
        },
        rows: censused.rows,
        findings: censused.findings,
    })
}

/// **A dual `⊔`'s leaf** ([`AtRestPolicy::leaf_assembled_completed`]):
/// the base's over the graft's copy, each pair over the graft's one dual
/// body.
///
/// # Errors
///
/// The copy's refusal ([`copied`]), or the base's.
pub(crate) fn leaf_assembled_completed<S>(
    assembled: crate::CompletedAssembled<S>,
    tol: Tol,
) -> Result<crate::CensusedLeaf<S>, NotFinished>
where
    S: AtRestPolicy<Finished = FinishedOver<S>, Leaf = LeafOver<S>>,
    S::Value: AtRestPolicy,
{
    let (dual, base) = graft_copied(assembled, tol)?;
    let over = |base| OverBase {
        dual: Arc::clone(&dual),
        base,
        boxes: HeldBoxes::default(),
    };
    Ok(
        match <S::Value as AtRestPolicy>::leaf_assembled(base, tol)? {
            crate::CensusedLeaf::Finished {
                leaf,
                body,
                rows,
                findings,
            } => crate::CensusedLeaf::Finished {
                leaf: Arc::new(over(leaf)),
                body: Arc::new(OverBase {
                    dual: Arc::clone(&dual),
                    base: body,
                    boxes: HeldBoxes::default(),
                }),
                rows,
                findings,
            },
            crate::CensusedLeaf::AtItsGate(leaf) => {
                crate::CensusedLeaf::AtItsGate(Arc::new(over(leaf)))
            }
        },
    )
}

/// **A dual's taker** ([`AtRestPolicy::take`]): the base's taker on the
/// leaf's base, beside the same dual body.
///
/// # Errors
///
/// The base's taker's.
pub(crate) fn take<S>(leaf: &LeafOver<S>, tol: Tol) -> Result<Arc<FinishedOver<S>>, NotFinished>
where
    S: AtRestPolicy,
    S::Value: AtRestPolicy,
{
    leaf.stepped(|base| <S::Value as AtRestPolicy>::take(base, tol))
        .map(Arc::new)
}

/// **A dual `⊔`'s door has closed** ([`AtRestPolicy::leaf_door_closed`]):
/// told to the base's leaf, whose gate it is.
pub(crate) fn leaf_door_closed<S>(leaf: &LeafOver<S>, record: &Arc<geom_core::sym::NodeRecord>)
where
    S: AtRestPolicy,
    S::Value: AtRestPolicy,
{
    <S::Value as AtRestPolicy>::leaf_door_closed(&leaf.base, record);
}

/// **What a dual `⊔`'s leaf census decided** ([`AtRestPolicy::leaf_census`]):
/// the base's, its body beside the same dual body.
pub(crate) fn leaf_census<S>(
    leaf: &LeafOver<S>,
    tol: Tol,
) -> Option<Result<crate::LeafCensus<S>, NotFinished>>
where
    S: AtRestPolicy<Finished = FinishedOver<S>, Leaf = LeafOver<S>>,
    S::Value: AtRestPolicy,
{
    let census = <S::Value as AtRestPolicy>::leaf_census(&leaf.base, tol)?;
    Some(census.map(|census| crate::LeafCensus {
        body: Arc::new(OverBase {
            dual: Arc::clone(&leaf.dual),
            base: census.body,
            boxes: leaf.boxes.clone(),
        }),
        rows: census.rows,
        findings: census.findings,
    }))
}

/// `body`'s base values as a body at its base scalar, or the finding the
/// base's validator spells for the record the copy stopped on: the first
/// such record, one of the findings the base's own gate would name
/// (module docs, "What a refused copy says").
pub(crate) fn copied<S>(body: &Body<S>, tol: Tol) -> Result<Body<S::Value>, NotFinished>
where
    S: AtRestPolicy,
    S::Value: AtRestPolicy,
{
    geom_core::k_stats::checking(|| crate::copy_out::copied_out(body, tol))
        .map_err(|error| NotFinished::new(vec![error.finding(body, <S::Value as Real>::NAME)]))
}

/// The dual body moved by `iso`, its rows completed where the map
/// dropped them, and nothing asked of it: the base's move asks.
fn moved_dual<S: AtRestPolicy>(
    dual: &Body<S>,
    iso: &crate::Isometry<S>,
    tol: Tol,
) -> Result<Body<S>, MoveError> {
    let (mut body, owed) = crate::finish::moved_body(dual, iso, tol).map_err(MoveError::Map)?;
    let refused = match owed {
        crate::finish::Owed::Nothing => Vec::new(),
        crate::finish::Owed::Faces(faces) => {
            crate::finish::refusals(crate::pcurves::complete_faces(&mut body, &faces, tol))
        }
        crate::finish::Owed::Whole => {
            crate::finish::complete_in_place(&mut body, tol).map_err(MoveError::NotFinished)?
        }
    };
    if refused.is_empty() {
        Ok(body)
    } else {
        Err(MoveError::NotFinished(NotFinished::new(refused)))
    }
}

/// `iso` read at the base scalar, by the value channel.
fn base_isometry<S: Real>(iso: &crate::Isometry<S>) -> crate::Isometry<S::Value> {
    use geom_core::scalar_map::MapScalar;
    match iso {
        crate::Isometry::Proper(motion) => crate::Isometry::Proper(motion.projected()),
        crate::Isometry::Improper(reflection) => crate::Isometry::Improper(reflection.projected()),
    }
}

/// `motion` read at the base scalar, by the value channel.
fn base_motion<S: Real>(motion: &RigidMotion<S>) -> RigidMotion<S::Value> {
    use geom_core::scalar_map::MapScalar;
    motion.projected()
}

/// The pair moved: the base by its own move (which carries its verdict and
/// asks the session box), the dual body mapped beside it.
fn moved_pair<S: AtRestPolicy, B>(
    pair: &OverBase<S, B>,
    iso: &crate::Isometry<S>,
    tol: Tol,
    base_moved: impl FnOnce(&B, &crate::Isometry<S::Value>) -> Result<B, MoveError>,
) -> Result<OverBase<S, B>, MoveError> {
    let base = base_moved(&pair.base, &base_isometry(iso))?;
    let dual = moved_dual(&pair.dual, iso, tol)?;
    Ok(OverBase {
        dual: Arc::new(dual),
        base: Arc::new(base),
        boxes: HeldBoxes::default(),
    })
}

/// The image a graft places: the session box asked of the base standing
/// under the motion (no base image built), its record relogged as the
/// base's placed image would relog it (`logged`, or a refusal), and the
/// dual body mapped beside it.
fn placed_dual<S: AtRestPolicy, B>(
    pair: &OverBase<S, B>,
    motion: &RigidMotion<S>,
    logged: bool,
    tol: Tol,
    base_asked: impl FnOnce(&B, &RigidMotion<S::Value>) -> Result<(), MoveError>,
) -> Result<Body<S>, MoveError> {
    let scope = geom_core::k_stats::Bracket::open();
    let asked = base_asked(&pair.base, &base_motion(motion));
    let record = scope.finish();
    if asked.is_err() || logged {
        geom_core::k_stats::relog(&record);
    }
    asked?;
    moved_dual(&pair.dual, &crate::Isometry::Proper(*motion), tol)
}

impl<S, B> FinishedBody for OverBase<S, B>
where
    B: FinishedBody,
    S: AtRestPolicy<Finished = Self, Value = B::Scalar>,
{
    type Scalar = S;
    const MOVE_LOGS_ITS_ASK: bool = B::MOVE_LOGS_ITS_ASK;

    fn into_body(self) -> Body<S> {
        Self::into_body(self)
    }

    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    fn records(&self) -> &ContactRecords {
        self.base.records()
    }

    fn try_recite<E>(
        &mut self,
        kernel: KernelOnly,
        f: impl FnMut(crate::Backing) -> Result<Vec<crate::Backing>, E>,
        uncited: impl FnOnce(usize) -> E,
    ) -> Result<(), E> {
        Arc::make_mut(&mut self.base).try_recite(kernel, f, uncited)
    }

    fn kept_verdict(&self, _: KernelOnly) -> Option<KeptVerdict<S>> {
        None
    }

    /// None at the pair: the base's embedding facts are at the base
    /// scalar, so the gate over a dual asks every pair of its solids, as
    /// it keeps no verdict of the pair.
    fn operand(&self) -> Option<crate::FinishedOperand<S>> {
        None
    }

    fn edge_class(&self, edge: crate::EdgeKey) -> Option<crate::EdgeClass> {
        self.base.edge_class(edge)
    }

    fn held_boxes(&self, _: KernelOnly) -> &HeldBoxes<S> {
        &self.boxes
    }

    fn moved_by(&self, iso: &crate::Isometry<S>, tol: Tol) -> Result<Self, MoveError> {
        moved_pair(self, iso, tol, |base, iso| base.moved_by(iso, tol))
    }

    fn asked_at(&self, motion: &RigidMotion<S>, tol: Tol) -> Result<(), MoveError> {
        self.base.asked_at(&base_motion(motion), tol)
    }

    fn placed_image(
        &self,
        motion: &RigidMotion<S>,
        logged: bool,
        tol: Tol,
    ) -> Result<Body<S>, MoveError> {
        placed_dual(self, motion, logged, tol, |base, at| base.asked_at(at, tol))
    }
}

/// The leaf's twin of the finished pair's impl above: `B` is the base's
/// leaf here, whose methods are [`LeafBody`]'s and not
/// [`FinishedBody`]'s, so each delegation is spelled once per trait over
/// the shared helpers (`moved_pair`, `placed_dual`, `base_motion`).
impl<S, B> LeafBody for OverBase<S, B>
where
    B: LeafBody,
    S: AtRestPolicy<Leaf = Self, Value = B::Scalar>,
{
    type Scalar = S;
    const MOVE_LOGS_ITS_ASK: bool = B::MOVE_LOGS_ITS_ASK;

    fn into_body(self) -> Body<S> {
        Self::into_body(self)
    }

    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    fn records(&self) -> &ContactRecords {
        self.base.records()
    }

    /// None at the pair, as [`FinishedBody::operand`] is there.
    fn operand(&self) -> Option<crate::FinishedOperand<S>> {
        None
    }

    fn moved_by(&self, iso: &crate::Isometry<S>, tol: Tol) -> Result<Self, MoveError> {
        moved_pair(self, iso, tol, |base, iso| base.moved_by(iso, tol))
    }

    fn asked_at(&self, motion: &RigidMotion<S>, tol: Tol) -> Result<(), MoveError> {
        self.base.asked_at(&base_motion(motion), tol)
    }

    fn placed_image(
        &self,
        motion: &RigidMotion<S>,
        logged: bool,
        tol: Tol,
    ) -> Result<Body<S>, MoveError> {
        placed_dual(self, motion, logged, tol, |base, at| base.asked_at(at, tol))
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod rows {
    //! **A dual's finish refuses where its base's refuses**: finding for
    //! finding where the base's gate runs (a split rim, an inside-out
    //! brick, a brick moved past the session box), and as one of the
    //! base's findings where the copy stops first (an edge the dual's edge
    //! door builds and the base's door refuses at its checks 3 to 6); and a
    //! placement and a graft at a dual ask the session box of the base.

    use geom_core::{Decide, Dual64, DualInterval, Interval, Point3, Tol};

    use crate::body::Body;
    use crate::entity::EdgeKey;
    use crate::props::AtRestPolicy;
    use crate::test_support_fixtures::{brick, prism_z};
    use crate::validate::ValidationError;

    fn tol() -> Tol {
        Tol::witness()
    }

    fn refused<T: AtRestPolicy>(body: Body<T>) -> Vec<ValidationError> {
        crate::finish::finish(crate::Built::of(body), tol())
            .map(drop)
            .expect_err("the body is refused")
            .into_findings()
    }

    /// The top-front rim of a 2³ brick: both ends at y = 0, z = 2.
    fn top_front(body: &Body<f64>) -> EdgeKey {
        let at = |he| {
            body.half_edge_start_point(he)
                .expect("a half-edge resolves")
        };
        body.edges()
            .find(|&(_, e)| {
                [at(e.he_plus), at(e.he_minus)]
                    .iter()
                    .all(|p| p.y == 0.0 && p.z == 2.0)
            })
            .map(|(k, _)| k)
            .expect("the brick has a top-front rim")
    }

    fn mid_param(body: &Body<f64>, edge: EdgeKey) -> f64 {
        let curve = body.get_edge(edge).unwrap().curve;
        let (t0, t1) = body
            .get_curve_geom(curve)
            .unwrap()
            .certified()
            .unwrap()
            .params();
        0.5f64.mul_add(t1 - t0, t0)
    }

    /// The rim split at its midpoint, left unjoined (the raw Euler step).
    fn split_brick<T: Decide + AtRestPolicy>() -> Body<T> {
        let plain = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), tol());
        let (edge, t) = (top_front(&plain), mid_param(&plain, top_front(&plain)));
        let mut body = brick::<T>((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), tol());
        body.split_edge(edge, T::from_f64(t), tol())
            .expect("the split builds");
        body
    }

    /// The brick over a clockwise profile: closed, faces pointing in.
    fn inside_out<T: Decide + AtRestPolicy>() -> Body<T> {
        prism_z::<T>(
            &[(0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (2.0, 0.0)],
            0.0,
            2.0,
            tol(),
        )
        .body
    }

    #[test]
    fn a_dual_finish_refuses_as_its_base_on_the_split_rim_and_the_inside_out_brick() {
        for (what, base, dual, interval, dual_interval) in [
            (
                "the split rim",
                refused(split_brick::<f64>()),
                refused(split_brick::<Dual64>()),
                refused(split_brick::<Interval>()),
                refused(split_brick::<DualInterval>()),
            ),
            (
                "the inside-out brick",
                refused(inside_out::<f64>()),
                refused(inside_out::<Dual64>()),
                refused(inside_out::<Interval>()),
                refused(inside_out::<DualInterval>()),
            ),
        ] {
            assert_eq!(dual, base, "{what}: Dual64 refuses as f64");
            assert_eq!(
                dual_interval, interval,
                "{what}: Dual<Interval> refuses as Interval"
            );
        }
        assert!(
            matches!(
                &refused(split_brick::<Dual64>())[..],
                [ValidationError::JoinableVertexAtRest { .. }]
            ),
            "the split rim is check 11's"
        );
        assert!(
            matches!(
                &refused(inside_out::<Dual64>())[..],
                [ValidationError::NegativeVolume { .. }]
            ),
            "the inside-out brick is check 7's"
        );
    }

    /// A finished brick moved to z = 1e30: every edge door refuses a
    /// brick built there, at a dual too, so the far brick is reached by a
    /// move, and a dual's move keeps the base's verdict, asking the
    /// session box through the base's own move and nothing more.
    fn moved_far<T: Decide + AtRestPolicy>() -> Vec<ValidationError> {
        let finished = crate::finish::finish(
            crate::Built::of(brick::<T>((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), tol())),
            tol(),
        )
        .expect("the brick finishes");
        let up = geom_core::RigidMotion::translation(geom_core::Vec3::new(
            T::zero(),
            T::zero(),
            T::from_f64(1e30),
        ))
        .expect("a translation");
        crate::FinishedBody::moved(&finished, &up, tol())
            .map(drop)
            .expect_err("the moved brick is outside the session box")
            .into_findings()
    }

    #[test]
    fn a_far_brick_reached_by_a_move_refuses_as_its_base() {
        assert_eq!(moved_far::<Dual64>(), moved_far::<f64>(), "Dual64");
        assert_eq!(
            moved_far::<DualInterval>(),
            moved_far::<Interval>(),
            "Dual<Interval>"
        );
        assert!(
            moved_far::<Dual64>()
                .iter()
                .any(|e| matches!(e, ValidationError::OutsideSessionBox { .. })),
            "the far brick is outside the session box"
        );
    }

    /// The rim split with its new vertex 1e-3 off the carrier: the base's
    /// edge door refuses both children at endpoint pinning; a dual's door
    /// mints them, and its finish refuses them as the base's
    /// re-certification of the copy.
    fn split_off_carrier<T: Decide + AtRestPolicy>() -> Result<Body<T>, crate::euler::EulerOpError>
    {
        let plain = brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), tol());
        let edge = top_front(&plain);
        let t = mid_param(&plain, edge);
        let mut body = brick::<T>((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), tol());
        let at = Point3::new(T::from_f64(1.0), T::from_f64(-1e-3), T::from_f64(2.0));
        body.split_edge_at(edge, T::from_f64(t), at, tol())?;
        Ok(body)
    }

    #[test]
    fn an_edge_the_base_refuses_at_checks_three_to_six_refuses_at_a_duals_finish() {
        assert!(
            split_off_carrier::<f64>().is_err(),
            "the base's door refuses the off-carrier split"
        );
        for (what, findings) in [
            (
                "Dual64",
                refused(split_off_carrier::<Dual64>().expect("a dual's door mints it")),
            ),
            (
                "Dual<Interval>",
                refused(split_off_carrier::<DualInterval>().expect("a dual's door mints it")),
            ),
        ] {
            assert!(
                matches!(&findings[..], [ValidationError::EdgeCertification { .. }]),
                "{what}: the finish refuses the edge as its base's re-certification: \
                 {findings:?}"
            );
        }
    }

    /// At an `Interval` base the leaf is the base's leaf, and the taker
    /// finishes it: a refusing body leafs and refuses at its take.
    #[test]
    fn at_an_interval_base_the_taker_finishes() {
        let leaf = <DualInterval as AtRestPolicy>::leaf(
            crate::Built::of(inside_out::<DualInterval>()),
            tol(),
        )
        .expect("the leaf is tier 2 at its base");
        let taken = crate::take::<DualInterval>(&std::sync::Arc::new(leaf), tol())
            .map(drop)
            .expect_err("the taker finishes at the base")
            .into_findings();
        assert_eq!(taken, refused(inside_out::<Interval>()));
    }

    /// A finished 2³ brick at `T`, and a translation 2 km along x.
    fn brick_and_far<T: Decide + AtRestPolicy>() -> (T::Finished, geom_core::RigidMotion<T>) {
        let finished = crate::finish::finish(
            crate::Built::of(brick::<T>((0.0, 2.0), (0.0, 2.0), (0.0, 2.0), tol())),
            tol(),
        )
        .expect("the brick finishes");
        let far = geom_core::RigidMotion::translation(geom_core::Vec3::new(
            T::from_f64(2000.0),
            T::zero(),
            T::zero(),
        ))
        .expect("a translation");
        (finished, far)
    }

    /// The session box's answer for a brick placed 2 km off, asked by a
    /// placement ([`crate::FinishedBody::asked_at`]) and by a graft
    /// ([`crate::Assembled::graft_finished`]), as findings.
    fn placed_far<T: Decide + AtRestPolicy>() -> (Vec<ValidationError>, Vec<ValidationError>) {
        let (finished, far) = brick_and_far::<T>();
        let asked = match crate::FinishedBody::asked_at(&finished, &far, tol()) {
            Err(crate::MoveError::NotFinished(found)) => found.into_findings(),
            other => panic!("the placement refuses in the box: {other:?}"),
        };
        let mut gather = crate::Assembled::<T>::new();
        let grafted = match gather.graft_finished(&finished, Some(far), tol()) {
            // engine-leaves: row work/ciw/census-engine-items-are-private-to-their-engine
            Err(crate::AssembleError::Graft(crate::boolean::PlacedGraftError::Move(
                crate::MoveError::NotFinished(found),
            ))) => found.into_findings(),
            other => panic!("the graft refuses in the box: {:?}", other.map(drop)),
        };
        (asked, grafted)
    }

    /// **A placement and a graft at a dual refuse past the session box as
    /// the base's own asks do**, finding for finding. Red with a dual's ask
    /// switched off (`OverBase::asked_at` or `placed_image` asking
    /// nothing): the dual then places the brick 2 km off. It does not tell
    /// the base's ask from one asked of the dual body, which decides alike
    /// on the value channel; that the ask is the base's is held by type
    /// (the module docs).
    #[test]
    fn a_placement_and_a_graft_at_a_dual_ask_the_box_of_the_base() {
        assert_eq!(placed_far::<Dual64>(), placed_far::<f64>(), "Dual64");
        assert_eq!(
            placed_far::<DualInterval>(),
            placed_far::<Interval>(),
            "Dual<Interval>"
        );
        let (asked, grafted) = placed_far::<Dual64>();
        for (what, found) in [("placement", asked), ("graft", grafted)] {
            assert!(
                found
                    .iter()
                    .any(|e| matches!(e, ValidationError::OutsideSessionBox { .. })),
                "the {what} refuses past the box: {found:?}"
            );
        }
    }
}
