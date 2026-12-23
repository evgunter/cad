//! **A ball enclosing a face**, the region a verdict about its carrier is
//! consumed over ([`face_ball`]), and a body's, each read once
//! ([`FaceBalls`]).

use std::collections::BTreeMap;

use geom_brep::{ExtentBall, ScalarLanes};
use geom_core::Band;

use crate::body::Body;
use crate::entity::FaceKey;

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
    // cover-reader: two-sided — the face's cover ball is the consumed extent the carrier doors lever their tilts over, and they grant on either sign (one carrier on Zero, distinct on nonzero): Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner; no cover refuses the pair
    let cover = crate::cover::face_cover(body, face, band).ok()?;
    ExtentBall::of_cover(&cover).readable()
}

/// **A body's face balls ([`face_ball`]) at one band, each read once**,
/// when it is first needed, for a sweep that meets a face in many pairs
/// ([`crate::boolean::held_pair_decided`]). A ball that does not read is
/// held as such, and refuses each pair its face stands in.
///
/// It borrows the body, so the body cannot change while it is held, and
/// it is asked by face key alone, so no ball of another body, seat or
/// band is one it hands out. What a ball's reading decides is logged
/// once, where the ball is read.
#[derive(Debug)]
pub struct FaceBalls<'b, T: ScalarLanes> {
    body: &'b Body<T>,
    band: Band,
    read: BTreeMap<FaceKey, Option<ExtentBall<T>>>,
}

impl<'b, T: ScalarLanes> FaceBalls<'b, T> {
    /// The balls of `body`'s faces at `band`, none read yet.
    #[must_use]
    pub fn of(body: &'b Body<T>, band: Band) -> Self {
        Self {
            body,
            band,
            read: BTreeMap::new(),
        }
    }

    /// The body whose faces' balls these are.
    pub(crate) fn body(&self) -> &'b Body<T> {
        self.body
    }

    /// The band they are read at.
    pub(crate) fn band(&self) -> Band {
        self.band
    }

    /// [`face_ball`] of `face`.
    pub(crate) fn ball(&mut self, face: FaceKey) -> Option<ExtentBall<T>> {
        *self
            .read
            .entry(face)
            .or_insert_with(|| face_ball(self.body, face, self.band))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::test_support_fixtures::sphere_cap;
    use geom_core::Tol;
    use geom_core::k_stats::{Bracket, Verdict};

    /// How many times `work` decides a sphere's chart axis.
    fn axis_reads<R>(work: impl FnOnce() -> R) -> usize {
        let bracket = Bracket::open();
        work();
        let recorded = bracket.finish();
        let axis = |v: &&Verdict| v.predicate == crate::cover::SPHERE_AXIS;
        recorded.verdicts.iter().filter(axis).count()
    }

    /// **Check 12 reads a face's ball once, however many edges it
    /// has.** A sphere cap meets its rim plane along two edges, and the
    /// cap's ball decides its chart's axis each time it is read.
    #[test]
    fn check_twelve_reads_a_faces_ball_once() {
        let (body, cap) = sphere_cap(0.3, Tol::witness());
        let band = Band::linear(Tol::witness()).unwrap();
        assert_eq!(body.proven_face(cap).half_edges().len(), 2);
        let ball = axis_reads(|| face_ball(&body, cap, band));
        assert_eq!(ball, 1, "the premise: one decision a reading");
        let sweep = axis_reads(|| crate::merge_faces::unmerged_pairs(&body, band, Tol::witness()));
        assert_eq!(sweep, 1);
    }
}
