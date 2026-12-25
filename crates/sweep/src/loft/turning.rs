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

use geom_brep::EdgeDescriptionSpec;
use geom_core::period::Period;
use geom_core::{Band, Decide, Real, Tol, Vec3};
use profile::SketchPlane;
use topo::construction::Construct;
use topo::{Body, EdgeKey, PartingRefusal};

use super::{Assembled, LoftError, Lofted, OneWall, Seam, state_junction};
use crate::skin::SkinError;
use crate::strut::{LoftMatch, MatchError, RimPiece, WallsMeet};
use crate::swept::{SweptKind, SweptSeg};

/// **An edge of the loft stated whole**, along which its two faces may
/// turn: every wall's rim on a cap, and every junction of two walls held
/// on one of them. One stated in both walls is one crease or one tangency
/// along all of it, which its certificate read.
pub(super) struct Stated<T: Real> {
    pub(super) edge: EdgeKey,
    pub(super) along: Along,
    /// The row of both walls the junction is, for its pieces to be stated
    /// as; `None` where their nets hold none, and at a cap.
    pub(super) row: Option<EdgeDescriptionSpec<T>>,
}

/// Where an edge of the loft is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Along {
    pub(super) slab: usize,
    pub(super) loop_index: usize,
    pub(super) at: WallsMeet,
}

/// What a refusal reads of the sections: `[section][loop][wall]`, whole
/// walls, and where each section stands.
#[derive(Clone, Copy)]
struct Sections<'a, T: Real> {
    stretches: &'a [Vec<Vec<RimPiece<T>>>],
    places: &'a [SketchPlane<T>],
    matching: &'a LoftMatch<T>,
    /// How many slabs the body has: one where every wall spans every
    /// section.
    slabs: usize,
}

impl<T: Decide + topo::AtRestPolicy> Assembled<T> {
    /// **The loft with every edge ended where its faces turn from convex
    /// to concave** ([`Construct::part_at_changes`]): the runs of its
    /// seams, joints and rims, and each piece of a parted junction stated
    /// as the row of both walls the whole is, or left on the one wall that
    /// holds it, with why.
    ///
    /// # Errors
    ///
    /// [`MatchError::WallsFold`] where the walls do not lie flat at a
    /// turn, [`LoftError::TurnUndecided`] where that is in the band, and a
    /// cut's own refusal.
    pub(super) fn parted(
        self,
        places: &[SketchPlane<T>],
        matching: &LoftMatch<T>,
        tol: Tol,
    ) -> Result<Lofted<T, Body<T>>, LoftError> {
        let Self {
            mut lofted,
            stated,
            stretches,
            slabs,
        } = self;
        let band = Band::linear(tol).map_err(LoftError::Band)?;
        let sections = Sections {
            stretches: &stretches,
            places,
            matching,
            slabs,
        };
        for Stated { edge, along, row } in stated {
            let body = &mut lofted.body;
            let run = body
                .part_at_changes(edge, band, tol)
                .map_err(|refusal| sections.refused(refusal, along))?;
            if !run.is_parted() {
                continue;
            }
            if let Some(place) = lofted.one_wall_junctions.iter().position(|j| j.0 == edge) {
                let (_, why) = lofted.one_wall_junctions.remove(place);
                for piece in run.pieces() {
                    let held = rest_piece(body, piece, row.clone().ok_or(why), tol)?;
                    lofted
                        .one_wall_junctions
                        .extend(held.map(|why| (piece, why)));
                }
            }
            let joints = lofted.joint_edges.iter_mut().flatten().flatten();
            let seams = lofted.seam_edges.iter_mut().flatten().chain(joints);
            let own = seams.flatten().filter_map(|seam| match seam {
                Seam::Edge(run) => Some(run),
                Seam::Shared(_) | Seam::Pinned => None,
            });
            let rims = lofted.rim_edges.iter_mut().flatten().flatten().flatten();
            own.chain(rims.flatten())
                .filter(|whole| whole.first() == edge)
                .for_each(|whole| *whole = run.clone());
        }
        Ok(lofted)
    }
}

/// `piece` of a parted junction stated as `row`, or left as it is: why
/// it is held on one wall.
fn rest_piece<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    piece: EdgeKey,
    row: Result<EdgeDescriptionSpec<T>, OneWall>,
    tol: Tol,
) -> Result<Option<OneWall>, LoftError> {
    let Some(curve) = body.edge(piece).and_then(topo::EdgeView::certified) else {
        unreachable!("a parted junction's piece {piece:?} is a certified edge")
    };
    let alone = curve.restated_spec().description;
    Ok(state_junction(row, alone, |description| {
        body.restate_stored_edge(piece, description, tol).map(drop)
    })?)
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
    /// The loft's refusal of an edge it could not part.
    fn refused(&self, refusal: PartingRefusal, along: Along) -> LoftError {
        let Along {
            slab,
            loop_index,
            at,
        } = along;
        match refusal {
            PartingRefusal::NotFlat { kind, .. } => {
                let pair = self.worst_pair(along);
                LoftError::Skin(SkinError::Match(MatchError::WallsFold {
                    sections: [pair, pair + 1],
                    loop_index,
                    at,
                    pinched: kind == geom_brep::ChangeKind::Pinch,
                    opposed: self.opposed(pair, along).map(|(sides, _)| sides),
                    join: self.join(pair, loop_index),
                }))
            }
            PartingRefusal::Undecided { escalation, .. } => LoftError::TurnUndecided {
                slab,
                loop_index,
                at,
                source: escalation.diag(),
            },
            PartingRefusal::Split(e) => LoftError::Euler(e),
        }
    }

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

    /// Whether section `i` gives wall `wall` one point.
    fn is_corner(&self, i: usize, l: usize, wall: usize) -> bool {
        self.stretches[i][l][wall].side().is_none()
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
            WallsMeet::Strut { strut } => {
                // A wall that both sections give one point is nothing here:
                // the wall before it ends on this strut.
                let nothing = |wall: &usize| (pair..=pair + 1).all(|i| self.is_corner(i, l, *wall));
                let before = (1..n)
                    .map(|back| (strut + n - back) % n)
                    .find(|wall| !nothing(wall))
                    .unwrap_or(strut);
                vec![(before, 1), (strut, 0)]
            }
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
        // Turns are read about the near section's own axis.
        let (zero, one) = (T::zero(), T::one());
        let axis = self
            .world(pair, [one, zero])?
            .cross(self.world(pair, [zero, one])?);
        let turned = |from: Vec3<f64>, to: Vec3<f64>| {
            // atan2: turn — the angle between two directions, atan2(cross, dot)
            Real::atan2(axis.dot(from.cross(to)), from.dot(to))
        };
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
                    .map(|way| turned(near[k][0], way));
                    ways.sort_by(f64::total_cmp);
                    let round = Period::<f64>::angle().length() + ways[0] - ways[3];
                    ways.windows(2)
                        .map(|two| two[1] - two[0])
                        .fold(round, f64::max)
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
