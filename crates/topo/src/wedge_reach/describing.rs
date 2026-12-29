//! **A pass that describes edges** ([`Describing`]): the body and what
//! has been read of its faces' boundaries, held together.

use std::rc::Rc;

use geom_brep::EdgeCurveSpec;
use geom_core::{Decide, Tol};

use super::{FacePoints, Walked};
use crate::attach::StoredOver;
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId};
use crate::euler::{EdgeSubject, EulerOpError};
use crate::geometry::CurveKey;
use crate::live::{Arg, require_key};

/// **A body whose edges are being described, one after another, each
/// face's boundary walked once for all of them.** An edge's description
/// is levered at how far its two faces run
/// ([`fn@crate::wedge_reach`]), so a pass over a face's edges would
/// otherwise walk the face's whole boundary for each.
///
/// **What it holds is never stale.** It borrows the body for as long as it
/// holds the walks, and lends it only to be read. The writes are its own,
/// and each replaces an edge's curve and its faces' pcurve rows: a walk
/// reads the loops and their vertices' points, which neither is. A
/// caller that changes a boundary has to end the pass first, and the
/// next one walks again. The faces' covers are read off the carriers and
/// log what they decide, so none is held here: each edge reads its own
/// ([`FacePoints::wedge_reach`]).
pub(crate) struct Describing<'b, T: Decide> {
    body: &'b mut Body<T>,
    walked: Rc<Walked<T>>,
}

impl<T: Decide> core::ops::Deref for Describing<'_, T> {
    type Target = Body<T>;
    fn deref(&self) -> &Body<T> {
        self.body
    }
}

impl<'b, T: Decide> Describing<'b, T> {
    /// A pass over `body`, no face walked yet.
    pub(crate) fn of(body: &'b mut Body<T>) -> Self {
        Self {
            body,
            walked: Rc::default(),
        }
    }

    /// The faces' points as the body stands, each walked once a pass.
    pub(crate) fn points(&self) -> FacePoints<'_, T> {
        FacePoints {
            body: self.body,
            walked: Rc::clone(&self.walked),
        }
    }
}

impl<T: crate::props::AtRestPolicy> Describing<'_, T> {
    /// [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve), `curve` being the caller's.
    pub(crate) fn set_edge_curve(
        &mut self,
        edge: EdgeKey,
        curve: EdgeCurveSpec<T>,
        tol: Tol,
    ) -> Result<CurveKey, EulerOpError> {
        let origin = crate::policy_lane::Origin::Callers;
        self.certifying(origin, StoredOver::Replaced, edge, curve, tol)
    }

    /// **The kernel's restatement of a stored edge**: `edge` re-described
    /// as `description` on its own stored carrier and interval
    /// ([`Body::restatement`]), through [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve)'s gate,
    /// certified as `site`'s. No caller states the carrier, so a span
    /// refusal is the stored edge's.
    ///
    /// # Errors
    ///
    /// [`BadArgument::Stale`](crate::euler::BadArgument::Stale) if `edge`
    /// does not resolve; [`EulerOpError::NoCarrierCurve`] on an edge
    /// with no certified curve; then [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve)'s.
    ///
    /// # Panics
    ///
    /// On a kernel bug: a stored edge whose own span or winding reads
    /// certainly refused at the run's band.
    pub(crate) fn restate_edge(
        &mut self,
        site: crate::policy_lane::KernelSite,
        edge: EdgeKey,
        description: geom_brep::EdgeDescriptionSpec<T>,
        tol: Tol,
    ) -> Result<CurveKey, EulerOpError> {
        let spec = self.body.restatement(edge, description, Arg("edge"))?;
        let origin = crate::policy_lane::Origin::Kernels(site);
        self.certifying(origin, StoredOver::Kept, edge, spec, tol)
    }

    /// **An edge whose curve the kernel held off the body, put back** as
    /// `curve`, certified as `site`'s ([`Body::settle_withheld`]). It has no
    /// stored carrier to restate ([`Self::restate_edge`]).
    ///
    /// # Errors
    ///
    /// [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve)'s.
    pub(crate) fn settle_edge(
        &mut self,
        site: crate::policy_lane::KernelSite,
        edge: EdgeKey,
        curve: EdgeCurveSpec<T>,
        tol: Tol,
    ) -> Result<CurveKey, EulerOpError> {
        let origin = crate::policy_lane::Origin::Kernels(site);
        self.certifying(origin, StoredOver::Replaced, edge, curve, tol)
    }

    /// **A transverse edge described as its faces' `Intersection`**: a
    /// draft that kept the edge's own carrier restates it
    /// ([`Self::restate_edge`] at `site`); a chord is a spec of the
    /// caller's ([`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve)).
    ///
    /// # Errors
    ///
    /// [`Self::restate_edge`]'s or [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve)'s.
    ///
    /// # Panics
    ///
    /// As [`Self::restate_edge`], on a kept draft.
    pub(crate) fn describe_intersection(
        &mut self,
        site: crate::policy_lane::KernelSite,
        edge: EdgeKey,
        drafted: geom_brep::DraftedIntersection<T>,
        tol: Tol,
    ) -> Result<CurveKey, EulerOpError> {
        match drafted {
            geom_brep::DraftedIntersection::Kept(description) => {
                self.restate_edge(site, edge, description, tol)
            }
            geom_brep::DraftedIntersection::Chord(spec) => self.set_edge_curve(edge, spec, tol),
        }
    }

    /// [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve) certifying `curve` as `origin`'s;
    /// `stored` says whether it is the edge's own carrier and interval.
    fn certifying(
        &mut self,
        origin: crate::policy_lane::Origin,
        stored: StoredOver,
        edge: EdgeKey,
        curve: EdgeCurveSpec<T>,
        tol: Tol,
    ) -> Result<CurveKey, EulerOpError> {
        require_key(&self.body.edges, edge, EntityId::Edge, Arg("edge"))?;
        let (p_start, p_end) = self.body.edge_endpoints(edge);
        self.body
            .check_description_adjacent(edge, &curve.description)?;

        let faces = crate::edge_faces(self.body, edge);
        let certified = Body::certify_edge_spec(
            &self.points(),
            origin,
            EdgeSubject::Keyed(edge),
            Some(edge),
            &[],
            curve,
            p_start,
            p_end,
            faces,
            tol,
        )?;
        let rows =
            self.body
                .description_rows(&[(edge, &certified)], None, |_| Ok(Vec::new()), tol)?;

        // ---- Mutation (infallible from here on): the edge's curve and
        // its faces' pcurve rows, neither of which a walk reads. ----
        let new = self.body.replace_edge_curve(edge, certified, stored);
        crate::pcurves::apply_site_rows(self.body, rows, None);

        #[cfg(debug_assertions)]
        self.body.assert_tier1_postcondition("set_edge_curve");
        Ok(new)
    }
}
