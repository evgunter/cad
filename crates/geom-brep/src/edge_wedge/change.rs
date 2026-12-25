//! **Where the way an edge's two faces meet changes, and how the faces
//! stand there** (C7, "A crease changes sign at a vertex"): the reading
//! that decides, before an edge is cut, whether it may be.

use geom_core::k_stats::Magnitude;
use geom_core::scalar_map::MapScalar;
use geom_core::{Band, Lever, Margin};

use super::{WedgeEscalation, WedgeRung, WedgeWalk};
use crate::contact::{
    ChangeThere, Contact, ContactArms, ContactRead, HeldImage, LazyArm, changes_over, contact_held,
    place_at,
};
use crate::dihedral::{decide_magnitude, smooth_pairing};
use crate::enters::OutwardNormal;
use crate::{CellResolution, Convexity, MaterialPairing, ScalarLanes};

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

impl<T: ScalarLanes> WedgeWalk<'_, T> {
    /// **Every place where the walk's crease changes from convex to
    /// concave or back, in the carrier's order**, each with how the faces
    /// stand there; none where it keeps one sign, a crease that goes flat
    /// and returns to its own side among them, and none beside a stretch
    /// that no sign is decided on, which gives no place for one. `None`
    /// where no reader follows the sign along the edge: between two analytic
    /// faces, or where the edge is no row of its spline faces' charts.
    ///
    /// The edge is first asked for the one class check 4 reads, by its
    /// reader and at its arm ([`crate::contact`]; `reach` folded with each
    /// spline chart's curvature arm): where it has one it has no change,
    /// though its faces lean the other way somewhere by less than C7's
    /// band. That arm is the least along the edge, so where a wall narrows
    /// it leaves the edge undecided, and the changes are then looked for at
    /// `reach` alone: the pieces are what check 4 is asked next. A face has a
    /// normal where its chart leaves the edge by more than the band ([`ContactRead::ChangeNormal`]), and two that both have one lie
    /// flat or folded as their outward normals agree
    /// ([`WedgeRung::Pairing`]). All of it is read on the value channel,
    /// and each place formed at `T`.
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
        let image = |k: usize| self.images[k].as_ref().and_then(super::SideImage::held);
        let faces = [
            (self.plus.surface, image(0)),
            (self.minus.surface, image(1)),
        ];
        let values =
            faces.map(|(surface, row)| (surface.projected(), row.and_then(HeldImage::values)));
        let faces = faces.map(|(surface, row)| (surface, row.map(HeldImage::of)));
        let carrier = self.carrier.projected();
        let span = (self.span.0.without_tangent(), self.span.1.without_tangent());
        let read_at = values
            .each_ref()
            .map(|(surface, image)| (surface, image.as_ref().map(HeldImage::on_values)));
        let extent = reach.below().projected();
        let arms = |arm| ContactArms {
            crossing: arm,
            touching: crate::ReachBounds::exact(extent),
        };
        // The arm check 4 reads the edge at, and the next cut to read it at.
        let arm_at = |cut: CellResolution| {
            let mut finer = None;
            let arm = values
                .iter()
                .filter_map(|(surface, _)| surface.spline_chart())
                .try_fold(extent.held_read(), |arm, chart| {
                    let read = T::chart_arm_over((chart, cut), &carrier, span, extent);
                    finer = finer.or(read.finer);
                    read.arm.map(|own| arm.min(own.held_bound()))
                });
            (arm, finer)
        };
        let mut cut = Some(CellResolution::Span);
        let one_way = core::iter::from_fn(|| {
            let (arm, finer) = arm_at(cut?);
            cut = finer;
            Some(arm)
        })
        .flatten()
        .any(|arm| {
            matches!(
                contact_held(read_at, &carrier, span, arms(LazyArm::Known(arm)), band),
                Some(Ok(Contact::Crossing(_) | Contact::Touching))
            )
        });
        if one_way && !std::env::var("CAD_FAULT").is_ok_and(|f| f == "one_way") {
            return Some(Ok(Vec::new()));
        }
        let read = changes_over(read_at, &carrier, span, arms(LazyArm::known(extent)), band)?;
        let unread = |cause| WedgeEscalation::at(WedgeRung::Span, cause);
        Some(read.map_err(unread).and_then(|changes| {
            changes
                .iter()
                .map(|change| {
                    let kind = self.stand(change, extent, band)?;
                    let t = place_at(faces, self.carrier, self.span, change.place, band)
                        .unwrap_or_else(|| {
                            unreachable!(
                                "the cover at a scalar is its value channel's, cut for cut"
                            )
                        })
                        .map_err(unread)?;
                    Ok(Change {
                        t,
                        kind,
                        to: self.convexity_of(change.past),
                    })
                })
                .collect()
        }))
    }

    /// How the faces stand at `change`.
    fn stand(
        &self,
        change: &ChangeThere<T::Value>,
        arm: Lever<T::Value>,
        band: Band,
    ) -> Result<ChangeKind, WedgeEscalation> {
        // Both are read before either is left undecided: one face without a
        // normal settles it, whatever the other's reading.
        let runs = change.faces.map(|face| {
            face.run.map(|run| {
                decide_magnitude(ContactRead::ChangeNormal, Margin::of(run), band)
                    .map_err(|e| WedgeEscalation::at(WedgeRung::Normal, e.erased()))
            })
        });
        if runs.contains(&Some(Ok(Magnitude::Zero)))
            && !std::env::var("CAD_FAULT").is_ok_and(|f| f == "no_pinch")
        {
            return Ok(ChangeKind::Pinch);
        }
        if let Some(escalation) = runs.into_iter().flatten().find_map(Result::err) {
            return Err(escalation);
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
            MaterialPairing::Opposed
                if std::env::var("CAD_FAULT").is_ok_and(|f| f == "fold_flat") =>
            {
                ChangeKind::Flat
            }
            MaterialPairing::Opposed => ChangeKind::Fold,
        })
    }
}
