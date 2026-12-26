//! **The pieces of the body that a request leaves apart, and what its bands do
//! to each other's**: which solids are one piece, what of a piece the request
//! leaves as it is, and the one [`Neighbour`] kept for each pair of pieces.
//! [`super`] reads the bands against the pieces' faces.

use std::collections::BTreeMap;

use geom_brep::Convexity;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::{Bounds, Decide, Point3, Real};
use topo::{Body, FaceKey, SolidKey};

use super::{Corners, Stretch, station};
use crate::blend::BlendError;
use crate::blend::battery::carrier_of;
use crate::blend::chain::{Chain, ContactLink, Meet};

/// **What the material a concave band adds does to another piece of the
/// body**, where it is not certified clear of it: the band, by where its
/// supports meet, and a face of the other piece. There is one for each pair
/// of pieces ([`Neighbours`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Neighbour {
    pub(crate) band: Meet,
    /// The other solid.
    pub(crate) solid: SolidKey,
    /// A face of it as the request finds it: one that reaches into the band's
    /// material, or any where that solid holds the material whole.
    pub(crate) face: FaceKey,
    /// Whether the two materials certainly overlap; otherwise whether they do
    /// was not decided.
    pub(crate) overlaps: bool,
}

/// **The pieces a request leaves the body in**: its solids, those that a band
/// on both fuses being one, named by one of them.
pub(super) struct Pieces {
    fused: BTreeMap<SolidKey, SolidKey>,
    /// Per chain, a contact's among them, the solid and face of a support.
    supports: Vec<(SolidKey, FaceKey)>,
}

impl Pieces {
    /// The pieces that `chains` and `contacts` leave.
    pub(super) fn left_by<T: Real>(
        body: &Body<T>,
        (chains, contacts): (&[Chain<T>], &[[ContactLink<T>; 2]]),
    ) -> Self {
        let faces = |ci: usize| match chains.get(ci) {
            Some(chain) => [chain.first().face_a, chain.first().face_b],
            None => {
                let link = &contacts[ci - chains.len()][0];
                [link.face_a, link.face_b]
            }
        };
        let mut all = Self {
            fused: BTreeMap::new(),
            supports: Vec::new(),
        };
        for ci in 0..chains.len() + contacts.len() {
            let [a, b] = faces(ci).map(|face| {
                let solid = body
                    .solid_of_face(face)
                    .unwrap_or_else(|| unreachable!("{face:?}, a band's support, is a live face"));
                (solid, face)
            });
            let (into, from) = (all.of(a.0), all.of(b.0));
            for (_, piece) in all.fused.iter_mut().filter(|(_, piece)| **piece == from) {
                *piece = into;
            }
            all.fused.insert(from, into);
            all.supports.push(a);
        }
        all
    }

    /// The piece `solid` is of.
    pub(super) fn of(&self, solid: SolidKey) -> SolidKey {
        self.fused.get(&solid).copied().unwrap_or(solid)
    }

    /// The piece that chain `ci` blends.
    pub(super) fn own(&self, ci: usize) -> SolidKey {
        self.of(self.supports[ci].0)
    }

    /// A support of chain `ci`, and the solid it is of.
    pub(super) fn support(&self, ci: usize) -> (SolidKey, FaceKey) {
        self.supports[ci]
    }
}

/// A request's reaches, and the pieces they are on.
pub(super) struct AmongPieces<'a, T: Real> {
    pub(super) pieces: &'a Pieces,
    pub(super) reaches: &'a [Stretch<T>],
}

impl<T: Real> Clone for AmongPieces<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Real> Copy for AmongPieces<'_, T> {}

// sole-bounds: selection — `leaves` reads the certified ends of two boxes, which say whether they may
// meet; one that may costs a certain overlap its certainty, never the other way
impl<T: Bounds> AmongPieces<'_, T> {
    /// **Whether the request leaves what `solid` has in the box `at` as it
    /// is**: a band changes its own piece within its reach alone, so nothing
    /// that no reach on that piece comes to is changed, whichever of the
    /// piece's faces and features it is of.
    pub(super) fn leaves(&self, solid: SolidKey, (lo, hi): &Corners) -> bool {
        let piece = self.pieces.of(solid);
        let on_it = |r: &&Stretch<T>| self.pieces.own(r.chain) == piece;
        !self.reaches.iter().filter(on_it).any(|r| {
            let (rlo, rhi) = (r.lo.to_array(), r.hi.to_array());
            (0..3).all(|k| !(hi[k] < certified_lo(rlo[k]) || certified_hi(rhi[k]) < lo[k]))
        })
    }
}

/// Each [`Neighbour`] found, by the band's piece and the other one.
#[derive(Default)]
pub(super) struct Neighbours(pub(super) BTreeMap<(SolidKey, SolidKey), Neighbour>);

impl Neighbours {
    /// Whether one is held of chain `ci`'s piece and `solid`'s.
    pub(super) fn hold(&self, pieces: &Pieces, ci: usize, solid: SolidKey) -> bool {
        self.0.contains_key(&(pieces.own(ci), pieces.of(solid)))
    }

    /// `more`, of a band of chain `ci`, kept: one for each pair of pieces, an
    /// overlap in place of a reading that was not decided.
    pub(super) fn note(&mut self, pieces: &Pieces, ci: usize, more: Neighbour) {
        let held = self
            .0
            .entry((pieces.own(ci), pieces.of(more.solid)))
            .or_insert(more);
        if more.overlaps && !held.overlaps {
            *held = more;
        }
    }
}

/// A chain, its band by where its supports meet, and a point of what it adds
/// ([`added_points`]).
pub(super) type AddedPoint<T> = (usize, Meet, Point3<T>);

/// **A point of the material each concave band adds**, by its chain: one
/// inside the section at the middle of its first link ([`Station::within`]). No face of a piece
/// that holds a band's material whole meets the band, so no reading of faces
/// finds it. The reaches hold all that a band adds (module docs of
/// [`super`]). So a face of another piece whose box meets none of theirs has
/// no point of the material, as one that is read clear has none, and where
/// each of a piece's faces is one or the other the piece holds all of the
/// material or none.
pub(super) fn added_points<T: Decide>(
    body: &Body<T>,
    (chains, contacts): (&[Chain<T>], &[[ContactLink<T>; 2]]),
) -> Result<Vec<AddedPoint<T>>, BlendError> {
    let mut points = Vec::new();
    for (ci, chain) in chains.iter().enumerate() {
        let link = chain.first();
        if link.convexity == Convexity::Concave {
            let (carrier, t0, t1) = carrier_of(body, link.edge())?;
            let at = station(link, carrier.eval(geom::mid_param(t0, t1)))?;
            points.push((ci, link.meet(), at.within()));
        }
    }
    for (k, [link, _]) in contacts.iter().enumerate() {
        let [e0, e1] = link.site.ends;
        let at = station(link, e0.point.mid(e1.point))?;
        points.push((chains.len() + k, link.meet(), at.within()));
    }
    Ok(points)
}
