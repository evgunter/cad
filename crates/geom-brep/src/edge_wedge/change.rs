//! **Where the way an edge's two faces meet changes, and how the faces
//! stand there** (C7, "A crease changes sign at a vertex"): the reading
//! that decides, before an edge is cut, whether it may be.

use geom_core::k_stats::Magnitude;
use geom_core::scalar_map::MapScalar;
use geom_core::{Band, Lever, Margin};

use super::{WedgeEscalation, WedgeRung, WedgeWalk};
use crate::contact::{
    ChangeThere, Contact, ContactArms, ContactRead, HeldImage, LazyArm, NormalThere, at_vertex,
    changes_over, faces_at_end, place_at, reach_past,
};
use crate::dihedral::{decide_magnitude, decide_nonzero, smooth_pairing};
use crate::enters::OutwardNormal;
use crate::{Convexity, MaterialPairing, ScalarLanes};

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
    /// The end of the edge, if one, that it is closer to than check 4 reads
    /// a sign: the piece between the two may stand as no crease of its own.
    pub beside: Option<EdgeEnd>,
}

/// An end of an edge, the way its carrier runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeEnd {
    /// Where the edge starts.
    Start,
    /// Where it ends.
    Finish,
}

/// **How a crease's two faces stand at an end of its edge**
/// ([`WedgeWalk::end_stands`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndStands {
    /// They cross there with the crease's own sign, past the band: the
    /// corner is a corner up to the vertex.
    Open,
    /// They close there, as at a place where a crease changes sign.
    Closed(ChangeKind),
}

impl<T: ScalarLanes> WedgeWalk<'_, T> {
    /// **How the two faces of a crease that reads `convexity` stand at an
    /// end of its edge**, read as [`Self::changes`] reads them at a change:
    /// for a vertex where the faces' next edge turns the other way. `None`
    /// where no reader forms both faces' normals there: a spline face whose
    /// chart does not run along the edge as a certified row, or one beside
    /// an analytic face that is no plane.
    ///
    /// A face whose own surface bends sharply at the vertex may turn a
    /// corner there with nothing tangent, so the faces are first asked
    /// whether they cross at the vertex with the crease's own sign
    /// ([`ContactRead::ChangeEnd`]). A crease cut within a band of the place
    /// it turns at crosses there with the other sign, or none, and is read
    /// as one that closes.
    ///
    /// # Errors
    ///
    /// As [`Self::changes`].
    pub fn end_stands(
        &self,
        end: EdgeEnd,
        convexity: Convexity,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Option<Result<EndStands, WedgeEscalation>> {
        let image = |k: usize| self.images[k].as_ref().and_then(super::SideImage::held);
        let faces = [
            (self.plus.surface, image(0)),
            (self.minus.surface, image(1)),
        ];
        let values =
            faces.map(|(surface, row)| (surface.projected(), row.and_then(HeldImage::values)));
        let carrier = self.carrier.projected();
        let span = (self.span.0.without_tangent(), self.span.1.without_tangent());
        let t = match end {
            EdgeEnd::Start => span.0,
            EdgeEnd::Finish => span.1,
        };
        let (point, along) = carrier.ders1(t);
        let analytic = values
            .iter()
            .all(|(surface, _)| surface.spline_chart().is_none());
        let there = if analytic {
            values.each_ref().map(|(surface, _)| NormalThere {
                normal: crate::implicit_gradient(surface, point).normalize(),
                run: None,
            })
        } else {
            let on_values = values
                .each_ref()
                .map(|(surface, image)| (surface, image.as_ref().map(HeldImage::on_values)));
            match faces_at_end(on_values, &carrier, span, end, band)? {
                Ok(there) => there,
                Err(cause) => return Some(Err(WedgeEscalation::at(WedgeRung::Span, cause))),
            }
        };
        let extent = reach.below().projected();
        let closed = self.stand(&there, extent, band).map(EndStands::Closed);
        // Where a face has no normal, whether they cross is no question.
        if closed == Ok(EndStands::Closed(ChangeKind::Pinch)) {
            return Some(closed);
        }
        let [plus, minus] = there.map(|face| face.normal);
        let sine = plus.cross(minus).dot(along.normalize());
        let crosses = decide_nonzero(ContactRead::ChangeEnd, Margin::levered(sine, extent), band);
        Some(match crosses {
            Ok(sign) if self.convexity_of(sign) == convexity => Ok(EndStands::Open),
            _ => closed,
        })
    }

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
    /// normal where its chart leaves the edge by more than the band
    /// ([`ContactRead::ChangeNormal`]), and two that both have one lie flat
    /// or folded as their outward normals agree ([`WedgeRung::Pairing`]).
    /// All of it is read on the value channel, and each place formed at `T`.
    ///
    /// The piece at each end is halved on toward the vertex, where a face
    /// may come to a point ([`Change::beside`]). **A change there is left out
    /// only where nothing past it is larger than the band.** It is the
    /// vertex's, however the faces stand, where it is decided to lie within
    /// the band of the vertex along the edge ([`ContactRead::RowSpan`]). And
    /// one that is not decided flat or a fold is left out where a face is
    /// decided to lie, from there to the vertex, within the band of the
    /// edge ([`ContactRead::ChangePast`]).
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
        let extent = reach.below().projected();
        let on_values = super::EdgeContact {
            faces: values
                .each_ref()
                .map(|(surface, image)| (surface, image.as_ref().map(HeldImage::on_values))),
            carrier: &carrier,
            span,
            arm_reader: Some(T::arm_reader()),
        };
        let one_way = matches!(
            on_values.read(crate::ReachBounds::exact(extent), band),
            Some(Ok(Contact::Crossing(_) | Contact::Touching))
        );
        if one_way {
            return Some(Ok(Vec::new()));
        }
        let arms = ContactArms {
            crossing: LazyArm::known(extent),
            touching: crate::ReachBounds::exact(extent),
        };
        let read = changes_over(on_values.faces, &carrier, span, arms, band)?;
        let unread = |cause| WedgeEscalation::at(WedgeRung::Span, cause);
        Some(read.map_err(unread).and_then(|changes| {
            let place = |change: &ChangeThere<T::Value>| {
                place_at(on_values.faces, &carrier, span, change.place, band).and_then(Result::ok)
            };
            let on_edge = changes.iter().filter(|change| {
                !place(change).is_some_and(|t| at_vertex(&carrier, span, t, band))
            });
            let read = on_edge.map(|change| (change, self.stand(&change.faces, extent, band)));
            let ends_within = |change: &ChangeThere<T::Value>| {
                let past = place(change).zip(change.beside);
                past.is_some_and(|past| {
                    on_values.faces.into_iter().any(|face| {
                        reach_past(face, span, past, band).is_some_and(|far| {
                            let read =
                                decide_magnitude(ContactRead::ChangePast, Margin::of(far), band);
                            matches!(read, Ok(Magnitude::Zero))
                        })
                    })
                })
            };
            read.filter(|(change, kind)| {
                matches!(kind, Ok(ChangeKind::Flat | ChangeKind::Fold)) || !ends_within(change)
            })
            .map(|(change, kind)| {
                let kind = kind?;
                let t = place_at(faces, self.carrier, self.span, change.place, band)
                    .unwrap_or_else(|| {
                        unreachable!("the cover at a scalar is its value channel's, cut for cut")
                    })
                    .map_err(unread)?;
                Ok(Change {
                    t,
                    kind,
                    to: self.convexity_of(change.past),
                    beside: change.beside,
                })
            })
            .collect()
        }))
    }

    /// How `faces`, at one place of the edge where they close, stand there.
    fn stand(
        &self,
        faces: &[NormalThere<T::Value>; 2],
        arm: Lever<T::Value>,
        band: Band,
    ) -> Result<ChangeKind, WedgeEscalation> {
        // Both are read before either is left undecided: one face without a
        // normal settles it, whatever the other's reading.
        let runs = faces.map(|face| {
            face.run.map(|run| {
                decide_magnitude(ContactRead::ChangeNormal, Margin::of(run), band)
                    .map_err(|e| WedgeEscalation::at(WedgeRung::Normal, e.erased()))
            })
        });
        if runs.contains(&Some(Ok(Magnitude::Zero))) {
            return Ok(ChangeKind::Pinch);
        }
        if let Some(escalation) = runs.into_iter().flatten().find_map(Result::err) {
            return Err(escalation);
        }
        let [plus, minus] = faces.map(|face| face.normal);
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
