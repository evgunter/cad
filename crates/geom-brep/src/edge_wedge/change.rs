//! **Where the way an edge's two faces meet changes, and how the faces
//! stand there** (C7, "A crease changes sign at a vertex"): the reading
//! that decides, before an edge is cut, whether it may be.

use geom::{Curve3, Surface};
use geom_core::k_stats::Magnitude;
use geom_core::scalar_map::MapScalar;
use geom_core::{Band, Lever, Margin, Real};

use super::{WedgeEscalation, WedgeRung, WedgeWalk};
use crate::contact::{
    ChangeThere, Contact, ContactArms, ContactRead, HeldImage, LazyArm, NormalThere, at_vertex,
    changes_over, crossing_beside, faces_at_end, place_at, reach_past,
};
use crate::dihedral::{decide_magnitude, smooth_pairing};
use crate::enters::OutwardNormal;
use crate::{Convexity, MaterialPairing, Pcurve, ScalarLanes};

/// **How two faces stand where a crease of one sign meets a crease of
/// the other along their edge.** The dihedral's sine is zero there in
/// each, and each side of the place is by itself a crease that closes
/// toward its end, so no class of the two sides tells them apart: the
/// faces' normals at the place do.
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

/// The changes along one edge (`C`), each with its own answer, or why none
/// of them is read ([`WedgeWalk::each_change`]).
pub type EachChange<C, E> = Result<Vec<Result<C, E>>, E>;

/// An end of an edge, the way its carrier runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeEnd {
    /// Where the edge starts.
    Start,
    /// Where it ends.
    Finish,
}

/// The edge on its scalar's value channel, where its changes are read.
struct OnValues<T: Real> {
    /// The two faces, plus's first, each with its image where a certificate
    /// holds one and is decided.
    surfaces: [(Surface<T>, Option<Pcurve<T>>); 2],
    carrier: Curve3<T>,
    span: (T, T),
}

impl<T: Real> OnValues<T> {
    fn faces(&self) -> [(&Surface<T>, Option<HeldImage<'_, T>>); 2] {
        self.surfaces
            .each_ref()
            .map(|(surface, image)| (surface, image.as_ref().map(HeldImage::on_values)))
    }
}

impl<T: ScalarLanes> WedgeWalk<'_, T> {
    /// The two faces, plus's first, each with the image that a certificate
    /// holds of the edge on its chart.
    fn held_faces(&self) -> [(&Surface<T>, Option<HeldImage<'_, T>>); 2] {
        let image = |k: usize| self.images[k].as_ref().and_then(super::SideImage::held);
        [(self.plus.surface, 0), (self.minus.surface, 1)]
            .map(|(surface, k)| (surface, image(k).map(HeldImage::of)))
    }

    /// The edge as its changes are read.
    fn on_values(&self) -> OnValues<T::Value> {
        let image = |k: usize| self.images[k].as_ref().and_then(super::SideImage::held);
        OnValues {
            surfaces: [(self.plus.surface, 0), (self.minus.surface, 1)]
                .map(|(surface, k)| (surface.projected(), image(k).and_then(HeldImage::values))),
            carrier: self.carrier.projected(),
            span: (self.span.0.without_tangent(), self.span.1.without_tangent()),
        }
    }

    /// **Which way the corner turns beside an end of the edge**, past what
    /// lies within the band of that end: for an edge whose whole length has
    /// no one class. `None` where nothing decides it, where a stretch between
    /// the end and what does may hide a turn, or where no reader follows the
    /// crease along the edge ([`Self::changes`]).
    pub fn turn_beside(
        &self,
        end: EdgeEnd,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Option<Convexity> {
        let on = self.on_values();
        let extent = reach.below().projected();
        let arms = ContactArms {
            crossing: LazyArm::known(extent),
            touching: crate::ReachBounds::exact(extent),
        };
        crossing_beside(on.faces(), &on.carrier, on.span, arms, end, band)?
            .map(|sign| self.convexity_of(sign))
    }

    /// **How the two faces stand at an end of the edge**, read as
    /// [`Self::changes`] reads them at a change: for a vertex past which the
    /// same two faces meet along another edge, their corner turned the other
    /// way. A face has one normal on both sides of such a vertex, so the
    /// corner that turns there closes there. It is asked of such a vertex
    /// alone: at any other the two normals say how wide the corner is. `None`
    /// where no reader forms both faces' normals: a spline face whose chart
    /// does not run along the edge as a certified row.
    ///
    /// # Errors
    ///
    /// As [`Self::changes`].
    pub fn stands_at(
        &self,
        end: EdgeEnd,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Option<Result<ChangeKind, WedgeEscalation>> {
        let on = self.on_values();
        let mut surfaces = on.surfaces.iter();
        let there = if surfaces.all(|(surface, _)| surface.spline_chart().is_none()) {
            let point = on.carrier.eval(match end {
                EdgeEnd::Start => on.span.0,
                EdgeEnd::Finish => on.span.1,
            });
            on.surfaces.each_ref().map(|(surface, _)| NormalThere {
                normal: crate::implicit_gradient(surface, point).normalize(),
                run: None,
            })
        } else {
            match faces_at_end(on.faces(), &on.carrier, on.span, end, band)? {
                Ok(there) => there,
                Err(cause) => return Some(Err(WedgeEscalation::at(WedgeRung::Span, cause))),
            }
        };
        Some(self.stand(&there, reach.below().projected(), band))
    }

    /// **Every place where the walk's crease changes from convex to
    /// concave or back, in the carrier's order**, each with how the faces
    /// stand there; none where it keeps one sign, a crease that goes flat
    /// and returns to its own side among them. `None`
    /// where no reader follows the sign along the edge: where it is no row
    /// of its spline faces' charts, or on a spiric or a periodic
    /// spline between two analytic faces.
    ///
    /// The edge is first asked for the one class check 4 reads, by its
    /// reader and at its arm ([`crate::contact`]; `reach` folded with each
    /// spline chart's curvature arm): where it has one it has no change,
    /// though its faces lean the other way somewhere by less than C7's
    /// band. That arm is the least along the edge, so where a wall narrows
    /// it leaves the edge undecided, and the changes are then looked for at
    /// `reach` alone: the pieces are what check 4 is asked next. A face has a
    /// normal where its chart, at its rate from the edge over its whole
    /// width, would leave it by more than the band
    /// ([`ContactRead::ChangeNormal`]), and two that both have one lie flat
    /// or folded as their outward normals agree ([`WedgeRung::Pairing`]).
    /// All of it is read on the value channel, and each place formed at `T`.
    ///
    /// **A stretch where the crease turns and turns back is found however
    /// short a part of the edge it is, and what may be one is left out only
    /// where it is decided to be within the band**, by one of two lengths: its
    /// own along the edge ([`ContactRead::RowSpan`]), or how far the faces
    /// part there ([`ContactRead::ChangePast`]), which is their lean over the
    /// crease's reach or, where that is less, over the narrower face's width
    /// beside it. What is undecided by both, and cannot be told, refuses. Two
    /// changes within the band of each other along the edge are none.
    ///
    /// *Not yet*: a spline face's width is read only where its chart runs along
    /// the edge in one straight span, as a loft's slab wall does, and an
    /// analytic one's only along a ruling, or where the face is bounded. Any
    /// other face is asked at the crease's reach alone
    /// (`work/loftmatch/a-wall-of-several-spans-has-no-width-read-beside-a-turn.md`).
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
    /// [`WedgeRung::Span`] where the cover reads no place for a change, or a
    /// stretch may hide one, [`WedgeRung::Normal`] where whether a face has a
    /// normal there is in the band, and [`WedgeRung::Pairing`] where the
    /// pairing is: the first of them along the edge ([`Self::each_change`]).
    pub fn changes(
        &self,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Option<Result<Vec<Change<T>>, WedgeEscalation>> {
        let each = self.each_change(reach, band)?;
        Some(each.and_then(|changes| changes.into_iter().collect()))
    }

    /// **[`Self::changes`], each with its own answer**: for a reader that a
    /// decided fold is enough for, whatever is undecided elsewhere on the
    /// edge.
    ///
    /// # Errors
    ///
    /// The cover's own escalation, where nothing is read of any change; and
    /// each change's, as [`Self::changes`].
    pub fn each_change(
        &self,
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Option<EachChange<Change<T>, WedgeEscalation>> {
        let on = self.on_values();
        let (carrier, span) = (&on.carrier, on.span);
        let extent = reach.below().projected();
        let on_values = super::EdgeContact {
            faces: on.faces(),
            carrier,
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
        let read = changes_over(on_values.faces, carrier, span, arms, band)?;
        let unread = |cause| WedgeEscalation::at(WedgeRung::Span, cause);
        Some(read.map_err(unread).map(|changes| {
            let place = |change: &ChangeThere<T::Value>| {
                place_at(on_values.faces, carrier, span, change.place, band).and_then(Result::ok)
            };
            let at_an_end = |change: &ChangeThere<T::Value>| {
                place(change).is_some_and(|t| at_vertex(carrier, span, t, band))
            };
            let ends_within = |change: &ChangeThere<T::Value>| {
                let past = place(change).zip(change.beside);
                past.is_some_and(|past| {
                    on_values.faces.into_iter().any(|face| {
                        reach_past(face, (carrier, span), past, band).is_some_and(|far| {
                            let read =
                                decide_magnitude(ContactRead::ChangePast, Margin::of(far), band);
                            matches!(read, Ok(Magnitude::Zero))
                        })
                    })
                })
            };
            let answer = |change: &ChangeThere<T::Value>| {
                if at_an_end(change) {
                    return None;
                }
                let kind = self.stand(&change.faces, extent, band);
                let told = matches!(kind, Ok(ChangeKind::Flat | ChangeKind::Fold));
                (told || !ends_within(change)).then_some(kind)
            };
            let at_scalar = |change: &ChangeThere<T::Value>, kind| {
                let t = place_at(
                    self.held_faces(),
                    self.carrier,
                    self.span,
                    change.place,
                    band,
                )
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
            };
            let each = changes.iter().filter_map(|change| match change {
                Err(cause) => Some(Err(unread(*cause))),
                Ok(change) => Some(answer(change)?.and_then(|kind| at_scalar(change, kind))),
            });
            each.collect()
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
