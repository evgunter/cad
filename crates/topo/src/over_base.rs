//! **A dual's finished body and leaf: the base's own, with the dual body
//! beside it** (DUAL-DESIGN DL1, DL3).
//!
//! No body at a dual is finished. A finish at a dual completes the dual
//! body's rows, copies its base values out as a body at the base scalar
//! ([`crate::copy_out::copied_out`]) and runs the base scalar's own finish
//! on that copy; what it keeps is the pair: the base's finished body (or
//! leaf), and the dual body it was copied from, never itself checked. A
//! door computes on the dual body ([`OverBase`] derefs to it); every
//! verdict, fact, certificate and record a reader takes is the base's
//! ([`OverBase::base`]).
//!
//! At an `f64` base the base's leaf is its finished body; at an `Interval`
//! base it is the base's leaf, which its taker finishes
//! ([`crate::AtRestPolicy::take`]).
//!
//! # A tier-3 premise at a dual
//!
//! A reader that states its premise as tier 3's ("tier 3 refuses it
//! first", "tier 3 places each edge on its carriers", "the operand is a
//! finished body") holds it at a dual too: the dual body's base values
//! are the body its base finished, so every premise tier 3 holds of the
//! base body holds of the dual body's value channel.

use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

use geom_core::{Real, Tol};

use crate::body::Body;
// engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
use crate::ContactRecords;
use crate::finish::{FinishedBody, KeptVerdict, KernelOnly, LeafBody, MoveError, NotFinished};
use crate::props::AtRestPolicy;

/// **A dual body with its base scalar's finished body or leaf beside it**:
/// `S` is the dual scalar, `B` the base's [`AtRestPolicy::Finished`] (a dual's finished body)
/// or its [`AtRestPolicy::Leaf`] (a dual's leaf). Made only by a dual's
/// finish, leaf and take, from the base's own over the copy of `dual`.
pub struct OverBase<S: Real, B> {
    dual: Arc<Body<S>>,
    base: Arc<B>,
}

impl<S: Real, B> Clone for OverBase<S, B> {
    fn clone(&self) -> Self {
        Self {
            dual: Arc::clone(&self.dual),
            base: Arc::clone(&self.base),
        }
    }
}

impl<S: Real, B: fmt::Debug> fmt::Debug for OverBase<S, B> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OverBase")
            .field("dual", &self.dual)
            .field("base", &self.base)
            .finish()
    }
}

impl<S: Real, B> OverBase<S, B> {
    pub(crate) fn new(dual: Arc<Body<S>>, base: Arc<B>) -> Self {
        Self { dual, base }
    }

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

    pub(crate) fn base_arc(&self) -> &Arc<B> {
        &self.base
    }

    pub(crate) fn dual_arc(&self) -> &Arc<Body<S>> {
        &self.dual
    }
}

impl<S: Real, B> Deref for OverBase<S, B> {
    type Target = Body<S>;

    fn deref(&self) -> &Body<S> {
        &self.dual
    }
}

/// `body`'s base values as a body at `T`, or the finding the base's
/// validator spells for the record the copy stopped on.
pub(crate) fn copied<S>(body: &Body<S>, tol: Tol) -> Result<Body<S::Value>, NotFinished>
where
    S: AtRestPolicy,
    S::Value: AtRestPolicy,
{
    geom_core::k_stats::checking(|| crate::copy_out::copied_out(body, tol))
        .map_err(|error| NotFinished::new(vec![error.finding(body, <S::Value as Real>::NAME)]))
}

/// A dual graft's body, beside the graft at its base scalar.
type CopiedGraft<S> = (Arc<Body<S>>, crate::Assembled<<S as Real>::Value>);

/// A dual graft's body copied out, its records and arrivals carried to
/// the base's graft; no kept verdict is carried, so the base's gate
/// derives every arrival.
pub(crate) fn copied_assembled<S>(
    assembled: crate::CompletedAssembled<S>,
    tol: Tol,
) -> Result<CopiedGraft<S>, NotFinished>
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
                kept: None,
            },
        },
    ))
}

/// The dual body moved by `iso`, its rows completed where the map
/// dropped them, and nothing asked of it: the base's move asks.
pub(crate) fn moved_dual<S: AtRestPolicy>(
    dual: &Body<S>,
    iso: &crate::Isometry<S>,
    tol: Tol,
) -> Result<Body<S>, MoveError> {
    let (mut body, owed) = crate::finish::moved_body(dual, iso).map_err(MoveError::Map)?;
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
pub(crate) fn base_isometry<S: Real>(iso: &crate::Isometry<S>) -> crate::Isometry<S::Value> {
    use geom_core::scalar_map::MapScalar;
    let lift = geom_core::lift::ValueChannel;
    match iso {
        crate::Isometry::Proper(motion) => crate::Isometry::Proper(motion.crossed_to(&lift)),
        crate::Isometry::Improper(reflection) => {
            crate::Isometry::Improper(reflection.crossed_to(&lift))
        }
    }
}

impl<S, B> FinishedBody for OverBase<S, B>
where
    B: FinishedBody,
    S: AtRestPolicy<Finished = Self, Value = B::Scalar>,
{
    type Scalar = S;
    const MOVE_LOGS_ITS_ASK: bool = B::MOVE_LOGS_ITS_ASK;

    fn into_body(self) -> Body<S> {
        Arc::unwrap_or_clone(self.dual)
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

    fn moved_by(&self, iso: &crate::Isometry<S>, tol: Tol) -> Result<Self, MoveError> {
        let base = self.base.moved_by(&base_isometry(iso), tol)?;
        let dual = moved_dual(&self.dual, iso, tol)?;
        Ok(Self::new(Arc::new(dual), Arc::new(base)))
    }
}

impl<S, B> LeafBody for OverBase<S, B>
where
    B: LeafBody,
    S: AtRestPolicy<Leaf = Self, Value = B::Scalar>,
{
    type Scalar = S;
    const MOVE_LOGS_ITS_ASK: bool = B::MOVE_LOGS_ITS_ASK;

    fn into_body(self) -> Body<S> {
        Arc::unwrap_or_clone(self.dual)
    }

    // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
    fn records(&self) -> &ContactRecords {
        self.base.records()
    }

    fn moved_by(&self, iso: &crate::Isometry<S>, tol: Tol) -> Result<Self, MoveError> {
        let base = self.base.moved_by(&base_isometry(iso), tol)?;
        let dual = moved_dual(&self.dual, iso, tol)?;
        Ok(Self::new(Arc::new(dual), Arc::new(base)))
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod rows {
    //! **A dual's finish refuses where its base's refuses, finding for
    //! finding**: on bodies the base's gate refuses and a tier-2 finish
    //! would admit (a split rim, an inside-out brick, a brick outside the
    //! session box), and on an edge the dual's edge door builds and the
    //! base's door refuses at its checks 3 to 6.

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
}
