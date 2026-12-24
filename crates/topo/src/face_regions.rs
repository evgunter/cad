//! **A ball enclosing a face** ([`face_ball`]), which the readers that lever
//! a carrier's data take, and a body's face regions, each read once
//! ([`FaceRegions`]), which the face-pair door holds each face against the
//! other's carrier over.

use std::collections::BTreeMap;
use std::sync::Arc;

use geom_brep::{ExtentBall, Reach, ScalarLanes};
use geom_core::Band;

use crate::body::Body;
use crate::entity::FaceKey;
pub(crate) use crate::face_reach::FaceRegionUnread;

geom_core::decisions! {
    /// What the face-pair door decides of a face against the other face's
    /// carrier.
    pub enum CarrierPairRead {
        /// Every point of the face lies on the carrier.
        EveryPoint,
        /// Every point of the face stands clear of the carrier.
        EveryFloor,
        /// A point known on the face stands clear of the carrier.
        SomePoint,
        /// A point looked for inside a plane face lies on the face's plane.
        InsidePoint,
    }
}

/// **A face's consumed extent**: a ball enclosing every point of it, the
/// region over which a verdict about its carrier is consumed: its
/// cover's ball ([`crate::cover::face_cover`]), the carrier's met with
/// what its trim proves. `None` where `face`, the caller's key, does not
/// resolve, where the face has no cover, or where the ball does not
/// read. The face's surface is a link, and its miss panics (on an
/// at-rest operand by tier 1, mid-operation by
/// [`crate::live::OPERATORS_KEEP_LINKS`]).
pub(crate) fn face_ball<T: ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Option<ExtentBall<T>> {
    body.face(face)?;
    // cover-reader: two-sided — the face's cover ball is the consumed extent the carrier doors lever their tilts over, and they grant on either sign (one carrier on Zero, distinct on nonzero): Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner; no cover refuses the pair; the class reading (one_record::region_bound) only raises its bound on a bigger ball
    let cover = crate::cover::face_cover(body, face, band).ok()?;
    ExtentBall::of_cover(&cover).readable()
}

/// **A body's face regions ([`crate::face_reach::face_region`]) at one
/// band, each read, and what its reading decides logged, once**, when it is
/// first needed, for a sweep that meets a face in many pairs. `pub` for the
/// engine doors that take it ([`crate::boolean::held_pair_decided`];
/// `[topo.homes]`), and made only in this crate.
#[derive(Debug)]
pub struct FaceRegions<'b, T: ScalarLanes> {
    body: &'b Body<T>,
    band: Band,
    read: BTreeMap<FaceKey, Result<Arc<Reach<T>>, FaceRegionUnread>>,
}

impl<'b, T: ScalarLanes> FaceRegions<'b, T> {
    /// The regions of `body`'s faces at `band`, none read yet.
    #[must_use]
    pub(crate) fn of(body: &'b Body<T>, band: Band) -> Self {
        Self {
            body,
            band,
            read: BTreeMap::new(),
        }
    }

    /// The body whose faces' regions these are.
    pub(crate) fn body(&self) -> &'b Body<T> {
        self.body
    }

    /// The band they are read at.
    pub(crate) fn band(&self) -> Band {
        self.band
    }

    /// [`crate::face_reach::face_region`] of `face`, a face of the body.
    ///
    /// # Errors
    ///
    /// As [`crate::face_reach::face_region`].
    pub(crate) fn region(&mut self, face: FaceKey) -> Result<Arc<Reach<T>>, FaceRegionUnread> {
        self.read
            .entry(face)
            .or_insert_with(|| crate::face_reach::face_region(self.body, face, self.band))
            .clone()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::test_support_fixtures::cone_cap;
    use geom_core::Tol;
    use geom_core::k_stats::Bracket;

    /// The predicates `work` decides, in order.
    fn decided<R>(work: impl FnOnce() -> R) -> Vec<geom_core::Predicate> {
        let bracket = Bracket::open();
        work();
        let recorded = bracket.finish();
        recorded.verdicts.iter().map(|v| v.predicate).collect()
    }

    /// **Check 12 and the merge scan read a face's region once, however
    /// many edges it has.** A cone cap meets its rim plane along two
    /// edges. The readings are counted by the first predicate that one
    /// decides, the nappe a rim edge is read on, so the test relies on
    /// neither sweep deciding that one elsewhere.
    #[test]
    fn a_sweep_reads_a_faces_region_once() {
        let tol = Tol::witness();
        let (mut body, cap) = cone_cap(0.5, 1.0, tol);
        let band = Band::linear(tol).unwrap();
        assert_eq!(body.proven_face(cap).half_edges().len(), 2);
        let region = decided(|| crate::face_reach::face_region(&body, cap, band));
        let shows = *region.first().expect("the premise: a reading shows");
        let count = |log: &[geom_core::Predicate]| log.iter().filter(|&&p| p == shows).count();
        let check = decided(|| crate::merge_faces::unmerged_pairs(&body, band, tol));
        let scan = decided(|| body.merge_coplanar_faces_unjoined(tol).unwrap());
        for (what, sweep) in [("check 12", check), ("the merge scan", scan)] {
            assert_eq!(count(&sweep), count(&region), "{what}");
        }
    }
}
