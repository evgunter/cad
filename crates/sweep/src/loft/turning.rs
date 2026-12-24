//! **Where a loft's walls turn from convex to concave along an edge they
//! share** (`crates/sweep/README.md`, "A seam that turns"): the edge
//! ends there where the walls lie flat, by `topo`'s one operation
//! ([`Construct::part_at_changes`]), and the loft refuses, in its own
//! words, where they do not.
//!
//! At v-degree 1 a wall leaves its strut, seen along the stack, in a
//! blend of the directions its two rims have there. So a wall whose two
//! rims run opposite ways passes near no direction at all between them,
//! and that is where a pinch or a fold comes from: the match is what
//! joined the two.

use geom_core::{Band, Decide, Real, Tol, Vec3};
use profile::SketchPlane;
use topo::construction::Construct;
use topo::{Body, EdgeKey, EdgeRun, PartingRefusal};

use super::{LoftError, WallsMeet};
use crate::strut::{LoftMatch, RimPiece};
use crate::swept::{SweptKind, SweptSeg};

/// The edge a loft hands to [`part`]: between which walls, and in which
/// pair of sections.
#[derive(Clone, Copy, Debug)]
pub(super) struct Along {
    pub(super) slab: usize,
    pub(super) loop_index: usize,
    pub(super) at: WallsMeet,
}

/// What a refusal reads of the sections: `[section][loop][wall]`, whole
/// walls, and where each section stands.
#[derive(Clone, Copy)]
pub(super) struct Sections<'a, T: Real> {
    pub(super) stretches: &'a [Vec<Vec<RimPiece<T>>>],
    pub(super) places: &'a [SketchPlane<T>],
    pub(super) matching: &'a LoftMatch<T>,
    /// How many slabs the body has: one where every wall spans every
    /// section.
    pub(super) slabs: usize,
}

/// **An edge of the loft, parted where its walls turn**: `edge`, stated
/// at rest already, as [`Construct::part_at_changes`] hands it back.
///
/// # Errors
///
/// [`LoftError::WallsFold`] where the walls do not lie flat at a turn,
/// [`LoftError::TurnUndecided`] where that is in the band, and the cut's
/// own refusal.
pub(super) fn part<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    along: Along,
    sections: Sections<'_, T>,
    (band, tol): (Band, Tol),
) -> Result<EdgeRun, LoftError> {
    let Along {
        slab,
        loop_index,
        at,
    } = along;
    body.part_at_changes(edge, band, tol)
        .map_err(|refusal| match refusal {
            PartingRefusal::NotFlat { kind, .. } => {
                let slab = sections.worst_pair(along);
                LoftError::WallsFold {
                    slab,
                    loop_index,
                    at,
                    pinched: kind == geom_brep::ChangeKind::Pinch,
                    opposed: sections.opposed(slab, along).map(|(sides, _)| sides),
                    join: sections.join(slab, loop_index),
                }
            }
            PartingRefusal::Undecided { escalation, .. } => LoftError::TurnUndecided {
                slab,
                loop_index,
                at,
                source: escalation.diag(),
            },
            PartingRefusal::Split(e) => LoftError::Euler(e),
        })
}

/// The direction `seg` is walked in at its start and at its end, in its
/// sketch.
fn ways<T: Real>(seg: &SweptSeg<T>) -> [[T; 2]; 2] {
    match seg.kind.get() {
        SweptKind::Line { stride } => {
            let d = stride.director().get();
            [[d.x, d.y]; 2]
        }
        SweptKind::Arc { turn, radials, .. } => radials.map(|r| {
            let r = r.get();
            match turn {
                geom_core::ArcSweep::Ccw => [-r.y, r.x],
                geom_core::ArcSweep::Cw => [r.y, -r.x],
            }
        }),
    }
}

impl<T: Decide> Sections<'_, T> {
    /// The direction `way` of section `i`'s sketch in the world, as a
    /// report reads it.
    fn world(&self, i: usize, [a, b]: [T; 2]) -> Option<Vec3<f64>> {
        let v = Vec3::new(a, b, T::zero());
        let w = self.places[i].placement().transform_vec(v);
        Some(Vec3::new(
            w.x.point_value()?,
            w.y.point_value()?,
            w.z.point_value()?,
        ))
    }

    /// The two ways wall `wall`'s rim on section `i` runs, at its start
    /// and at its end, in the world, as a report reads them; `None` where
    /// the section gives the wall a corner, or they are no one number.
    fn runs(&self, i: usize, l: usize, wall: usize) -> Option<[Vec3<f64>; 2]> {
        let seg = self.stretches[i][l][wall].side()?;
        let [start, end] = ways(seg).map(|way| self.world(i, way));
        Some([start?, end?])
    }

    /// The pairs of sections the edge's slab runs through.
    fn pairs(&self, slab: usize) -> core::ops::Range<usize> {
        if self.slabs == 1 {
            0..self.places.len() - 1
        } else {
            slab..slab + 1
        }
    }

    /// The pair of sections, of those the edge's walls run through, that
    /// joins two sides running most nearly opposite ways.
    fn worst_pair(&self, along: Along) -> usize {
        self.pairs(along.slab)
            .filter_map(|pair| Some((pair, self.opposed(pair, along)?.1)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(along.slab, |(pair, _)| pair)
    }

    /// **The side of section `pair` that runs opposite to the side of the
    /// next that a wall beside the edge joins it to**, as the two sides'
    /// numbers, with the cosine between them: of the walls beside the
    /// edge, the one whose sides run most nearly opposite there. `None`
    /// where neither wall's do.
    fn opposed(&self, pair: usize, along: Along) -> Option<([usize; 2], f64)> {
        let l = along.loop_index;
        let n = self.stretches[pair][l].len();
        // Each wall beside the edge, with the end of its rims to read.
        let beside: Vec<(usize, usize)> = match along.at {
            WallsMeet::Strut { strut } => vec![((strut + n - 1) % n, 1), (strut, 0)],
            WallsMeet::Joint { wall, .. }
            | WallsMeet::Section { wall, .. }
            | WallsMeet::Cap { wall, .. } => vec![(wall, 0), (wall, 1)],
        };
        beside
            .into_iter()
            .filter_map(|(wall, end)| {
                let near = self.runs(pair, l, wall)?[end];
                let far = self.runs(pair + 1, l, wall)?[end];
                let side = |i: usize| {
                    self.stretches[i][l][wall]
                        .side()
                        .map(|seg| seg.canonical_segment)
                };
                Some(([side(pair)?, side(pair + 1)?], near.dot(far)))
            })
            .filter(|&(_, cosine)| cosine < 0.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// **A match in order that joins no two sides running apart**, over
    /// sections `pair` and the next: the vertex of the next section's loop
    /// that vertex 0 of this one's is joined to, the rest following in
    /// order. Offered where the match is in order, and where at every
    /// strut the four ways its walls leave it fit within a half turn, so
    /// that no blend of them is opposed or vanishes. `None` where no such
    /// match is.
    fn join(&self, pair: usize, l: usize) -> Option<usize> {
        if !matches!(self.matching, LoftMatch::InOrder) {
            return None;
        }
        let n = self.stretches[pair][l].len();
        let walk = |i: usize| -> Option<Vec<[Vec3<f64>; 2]>> {
            (0..n).map(|wall| self.runs(i, l, wall)).collect()
        };
        let (near, far) = (walk(pair)?, walk(pair + 1)?);
        // Each way as an angle about the near section's own axis.
        let (zero, one) = (T::zero(), T::one());
        let (x, y) = (
            self.world(pair, [one, zero])?,
            self.world(pair, [zero, one])?,
        );
        let angle = |v: Vec3<f64>| v.dot(y).atan2(v.dot(x));
        // The widest gap between the ways round a strut, past a half turn.
        let room = |shift: usize| {
            (0..n)
                .map(|k| {
                    let j = (k + shift) % n;
                    let mut ways = [
                        near[(k + n - 1) % n][1],
                        near[k][0],
                        far[(j + n - 1) % n][1],
                        far[j][0],
                    ]
                    .map(angle);
                    ways.sort_by(f64::total_cmp);
                    let turn = 2.0 * core::f64::consts::PI;
                    (0..4)
                        .map(|i| (ways[(i + 1) % 4] - ways[i]).rem_euclid(turn))
                        .fold(0.0, f64::max)
                        - core::f64::consts::PI
                })
                .fold(f64::INFINITY, f64::min)
        };
        (1..n)
            .map(|shift| (shift, room(shift)))
            .filter(|&(_, room)| room > ROOM)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(shift, _)| shift)
    }
}

/// The least room, in radians, that [`Sections::join`] offers a match on:
/// a match on the edge of folding is no advice.
const ROOM: f64 = 0.05;
