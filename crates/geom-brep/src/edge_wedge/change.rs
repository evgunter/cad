//! **Where the way an edge's two faces meet changes, and how the faces
//! stand there** (C7, "A crease changes sign at a vertex"): the reading
//! that decides, before an edge is cut, whether it may be.

use geom_core::k_stats::Magnitude;
use geom_core::{Band, Decide, Margin};

use super::{WedgeEscalation, WedgeRung, WedgeWalk};
use crate::contact::{ChangeThere, ContactArms, ContactRead, LazyArm};
use crate::dihedral::{decide_magnitude, smooth_pairing};
use crate::enters::OutwardNormal;
use crate::{Convexity, MaterialPairing};

/// **How two faces stand where a crease of one sign meets a crease of
/// the other along their edge.** The dihedral's sine is zero there in
/// each, and each side of the place is by itself a crease that closes
/// toward its end, so nothing read of the two sides alone tells them
/// apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    /// Tangent and side by side: the place is a vertex of the body.
    Flat,
    /// Tangent and folded back on each other: past the place the faces
    /// pass through each other.
    Fold,
    /// A face has no normal there: where, as the shape moves, flat turns
    /// to fold.
    Pinch,
}

/// One place where a crease changes sign ([`WedgeWalk::changes`]).
#[derive(Clone, Copy, Debug)]
pub struct Change<T> {
    /// The carrier's parameter there.
    pub t: T,
    /// How the faces stand there.
    pub kind: ChangeKind,
    /// The crease past the place, the way the carrier runs: before it,
    /// the other.
    pub to: Convexity,
}

impl<T: Decide> WedgeWalk<'_, T> {
    /// **Every place where the walk's crease changes from convex to
    /// concave or back, in the carrier's order**, each with how the faces
    /// stand there; none where it keeps one sign, a crease that goes flat
    /// and returns to its own side among them. `None` where no reader
    /// follows the sign along the edge: between two analytic faces, or
    /// where the edge is no row of its spline faces' charts.
    ///
    /// A face has a normal where its chart leaves the edge by more than
    /// the band ([`ContactRead::ChangeNormal`]), and two that both have
    /// one lie flat or folded as their outward normals agree
    /// ([`WedgeRung::Pairing`]).
    ///
    /// # Errors
    ///
    /// [`WedgeRung::Span`] where the cover reads no place for a change,
    /// [`WedgeRung::Normal`] where whether a face has a normal there is in
    /// the band, and [`WedgeRung::Pairing`] where the pairing is.
    pub fn changes(
        &self,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Option<Result<Vec<Change<T>>, WedgeEscalation>> {
        // The reach alone, with no chart's curvature arm: a dual has no
        // lane to read one, and the place must be one at every scalar.
        let arm = reach.below();
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: reach,
        };
        let image = |k: usize| {
            self.images[k]
                .as_ref()
                .and_then(super::SideImage::on_carrier)
        };
        let read = crate::contact::changes_over(
            [
                (self.plus.surface, image(0)),
                (self.minus.surface, image(1)),
            ],
            self.carrier,
            self.span,
            arms,
            band,
        )?;
        let span = |cause| WedgeEscalation::at(WedgeRung::Span, cause);
        Some(read.map_err(span).and_then(|changes| {
            changes
                .iter()
                .map(|change| {
                    Ok(Change {
                        t: change.t,
                        kind: self.stand(change, arm, band)?,
                        to: self.convexity_of(change.past),
                    })
                })
                .collect()
        }))
    }

    /// How the faces stand at `change`.
    fn stand(
        &self,
        change: &ChangeThere<T>,
        arm: geom_core::Lever<T>,
        band: Band,
    ) -> Result<ChangeKind, WedgeEscalation> {
        for run in change.faces.iter().filter_map(|face| face.run) {
            let run = decide_magnitude(ContactRead::ChangeNormal, Margin::of(run), band)
                .map_err(|e| WedgeEscalation::at(WedgeRung::Normal, e.erased()))?;
            if run == Magnitude::Zero {
                return Ok(ChangeKind::Pinch);
            }
        }
        let [plus, minus] = change.faces.map(|face| face.normal);
        let pairing = smooth_pairing(
            OutwardNormal::from_chart(plus, self.plus.sense),
            OutwardNormal::from_chart(minus, self.minus.sense),
            arm,
            band,
        )
        .map_err(|diag| WedgeEscalation::at(WedgeRung::Pairing, diag))?;
        Ok(match pairing {
            MaterialPairing::Aligned => ChangeKind::Flat,
            MaterialPairing::Opposed => ChangeKind::Fold,
        })
    }
}
