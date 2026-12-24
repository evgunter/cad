//! **How a blend's band meets a support, read from its description**
//! (C7). A ball rolling on a support touches it along the foot; a chamfer
//! crosses it there. The band's description says which, so along the row
//! where the two faces meet ([`crate::BandRow`]) the class is known in
//! advance, and measuring it would read the fit instead: the fit stands
//! within ε of the band and promises nothing of its normals, so a fillet's
//! faces measure as a shallow crease.
//!
//! **It holds while the face across lies on the surface the description
//! names**, and [`DescribedContact::read`] is the one place that is asked.
//! Lying on it is having its numbers ([`Surface::same_values`]): a copy of
//! it, a rigid move of both and a split of either face keep it, and a
//! surface within ε of it that is another surface does not.
//!
//! What the description does not say is read as it is anywhere: which way
//! a chamfer turns, and which side of each face its material lies on.

use geom::{BlendForm, NormalSide, Surface};
use geom_core::{Band, Decide, Indeterminate, MarginDiag, Real, Sign};

use crate::description::BandRow;
use crate::dihedral::{MaterialPairing, MixedStations};
use crate::dihedral_side::{WedgeChartRead, unread};
use crate::edge_wedge::{Bend, StationRead, WedgeVerdict, WedgeWalk};
use crate::implicit::{SurfaceSide, min_radius_of_curvature_toward};
use crate::keys::SurfaceKey;
use crate::{WedgeEnd, WedgeEscalation, WedgeRung};

/// **An edge's contact, as its band's description states it**
/// ([module docs](self)). It exists only while the description answers
/// for the edge ([`Self::read`]).
#[derive(Clone, Copy, Debug)]
pub struct DescribedContact<T: Real> {
    row: BandRow,
    form: BlendForm,
    side: NormalSide,
    length: T,
    /// Which of the faces read, by place, lies on the support.
    support: usize,
}

impl<T: Real> DescribedContact<T> {
    /// **What the band's description says of the edge along `row` between
    /// `faces`**, each face's surface beside its key, in the order a walk
    /// of the edge takes them. `None` where it says
    /// nothing: no face wears the band, the band is no blend's, or the
    /// face across lies on another surface than the one named. The edge is
    /// then read as any other.
    #[must_use]
    pub fn read(row: BandRow, faces: [(SurfaceKey, &Surface<T>); 2]) -> Option<Self> {
        let [(ka, a), (kb, b)] = faces;
        let (band, across, support) = match row.band() {
            k if k == ka && k != kb => (a, b, 1),
            k if k == kb && k != ka => (b, a, 0),
            _ => return None,
        };
        let blend = band.blend()?;
        let named = &blend.supports[row.foot().index()];
        (crate::rev_fault("always")
            || named.surface.same_values(across, T::same_value) && !crate::rev_fault("never"))
        .then_some(Self {
            row,
            form: blend.form,
            side: named.side,
            length: blend.length,
            support,
        })
    }

    /// Whether a band is certified against `support`'s kind: a plane, a
    /// cylinder or a sphere, each bending the same at every point.
    #[must_use]
    pub fn serves(support: &Surface<T>) -> bool {
        use geom::SurfaceKind::{Cylinder, Plane, Sphere};
        matches!(support.kind(), Plane | Cylinder | Sphere)
    }

    /// The row the edge is, which outlives any one reading of its class.
    #[must_use]
    pub fn row(&self) -> BandRow {
        self.row
    }

    /// Whether the faces cross along the edge, as a chamfer's do; else
    /// they touch, as a fillet's do.
    #[must_use]
    pub fn crosses(&self) -> bool {
        match self.form {
            BlendForm::Chamfer => true,
            BlendForm::Ball => false,
        }
    }
}

impl<T: Decide> DescribedContact<T> {
    /// **The wedge of a band that touches its support** along `walk`: a
    /// tangency at every point, with no class measured.
    ///
    /// The stations read only which way the faces' outward normals stand.
    /// A fit within ε of the band can still fold where it meets the
    /// support, where its normal could stand either way; the edge's
    /// certificate is what rules that out, whose carrier runs forward the
    /// whole way at a speed bounded from zero, and the normal's own
    /// reading at each station ([`WedgeRung::Normal`]). Stations that
    /// disagree all the same are mixed. Aligned, the wedge is the π seam.
    /// Opposed, it is an end: the ball stands on one side of the support,
    /// so the sliver between the faces is material where that is the
    /// support's material side (a cusp), and void otherwise (a slit).
    ///
    /// The faces part at second order. Square to the row their relative
    /// curvature is at least `1/r − 1/ρ`, with `r` the ball's radius and
    /// `ρ` the least radius at which the support bends toward the ball:
    /// the ball's own circle bends at `1/r` and leaves the row at some
    /// angle, whose sine only raises the quotient. Where that bound decides
    /// positive the bend is determinate over the whole edge. Where it does
    /// not, a seam is a seam all the same and its bend is
    /// [`Bend::UnderDetermined`], and an end, which the bend tells from a
    /// lamina, is not decided.
    pub(crate) fn touch(
        &self,
        walk: &WedgeWalk<'_, T>,
        stations: &[StationRead<'_, T>],
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> WedgeVerdict {
        let faces = walk.sides();
        let senses = faces.map(|f| f.sense);
        let mut pairings = Vec::with_capacity(stations.len());
        for &(sample, station, jets) in stations {
            match crate::dihedral::faces_pairing(jets, senses, station.point(), reach, band) {
                Ok(pairing) => pairings.push((sample, pairing)),
                Err(e) => return WedgeVerdict::InBand(e.at_station(sample)),
            }
        }
        if let Some(mixed) = MixedStations::pairing(&pairings) {
            return WedgeVerdict::Mixed(mixed);
        }
        let support = faces[self.support];
        let parts = self.parts(support.surface, stations, reach, band);
        if matches!(pairings.first(), Some((_, MaterialPairing::Aligned))) {
            return WedgeVerdict::Seam {
                bend: match parts {
                    Ok(Some(_)) => Bend::Determinate,
                    Ok(None) => Bend::UnderDetermined,
                    Err(e) if crate::rev_fault("inband") => {
                        return WedgeVerdict::InBand(WedgeEscalation::at(WedgeRung::Bend, e));
                    }
                    Err(_) => Bend::UnderDetermined,
                },
                margin: None,
            };
        }
        match parts {
            Ok(Some(margin)) => {
                let outside = (self.side == NormalSide::Along) == support.sense.same_sense();
                WedgeVerdict::End {
                    end: if outside {
                        WedgeEnd::Slit
                    } else {
                        WedgeEnd::Cusp
                    },
                    bend: Bend::Determinate,
                    margin,
                }
            }
            Ok(None) => WedgeVerdict::InBand(WedgeEscalation::at(
                WedgeRung::Span,
                unread(WedgeChartRead::Span, band),
            )),
            Err(cause) => WedgeVerdict::InBand(WedgeEscalation::at(WedgeRung::Bend, cause)),
        }
    }

    /// The margin the faces part on at second order over the whole edge
    /// ([`Self::touch`]); `None` where the bound shows no parting, and
    /// beside a support no band is certified against ([`Self::serves`]).
    ///
    /// # Errors
    ///
    /// The bound's own escalation, in the band.
    fn parts(
        &self,
        support: &Surface<T>,
        stations: &[StationRead<'_, T>],
        reach: crate::ReachBounds<'_, T>,
        band: Band,
    ) -> Result<Option<MarginDiag>, Indeterminate> {
        let toward = match self.side {
            NormalSide::Along => SurfaceSide::Outer,
            NormalSide::Against => SurfaceSide::Inner,
        };
        let arm = stations
            .iter()
            .map(|&(_, station, [f1, f2])| {
                let p = station.point();
                reach.folded(f1.arm(p)).folded(f2.arm(p))
            })
            .reduce(crate::ReachBounds::least);
        let (Some(arm), Some((_, station, _)), true) =
            (arm, stations.first(), Self::serves(support))
        else {
            return Ok(None);
        };
        // The same at every point of a support that is served.
        let radius = min_radius_of_curvature_toward(support, station.point(), toward);
        let bend = T::one() / self.length - T::one() / radius;
        let decided = crate::dihedral::tube_separation(bend, T::zero(), arm, band)?;
        Ok((decided.sign == Sign::Positive).then_some(decided.margin))
    }
}
