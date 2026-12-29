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
use crate::strut::{LoftMatch, LoftSlab, MatchError, RimPiece, Stops, Strut, StrutEnd, WallsMeet};
use crate::swept::{SweptKind, SweptSeg};

/// **An edge of the loft stated whole**, along which its two faces may
/// turn: every edge that a wall shares, but for one whose certificate read
/// one crease or one tangency along all of it ([`one_class`]). A dual runs
/// no certificate, so there every edge is asked, by the reading its value's
/// build takes.
pub(super) struct Stated<T: Real> {
    pub(super) edge: EdgeKey,
    pub(super) place: Place,
    /// The row of both walls the junction is, for its pieces to be stated
    /// as where it is held on one; `None` where their nets hold none, and
    /// at a cap.
    pub(super) row: Option<EdgeDescriptionSpec<T>>,
}

/// Whether an edge stated as the row of both its walls (`held` on neither
/// alone) is one class along all of it by its certificate, which a scalar
/// that certifies has run.
pub(super) fn one_class<T: topo::AtRestPolicy>(held: Option<OneWall>) -> bool {
    held.is_none() && T::nurbs_lane().is_some()
}

/// Where an edge of the loft is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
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
    /// What the walls pass through.
    stops: Stops,
    /// How many slabs the body has: one where every wall spans every
    /// section.
    slabs: usize,
}

/// Why a loft's edges were not ended where their faces turn.
struct Unparted {
    error: Box<LoftError>,
    /// The matches in order that may build where the one that folds does
    /// not ([`Sections::shifts`]), the likeliest first.
    shifts: Vec<usize>,
}

impl Unparted {
    fn of(error: LoftError) -> Self {
        Self {
            error: Box::new(error),
            shifts: Vec::new(),
        }
    }
}

/// **`build`'s loft with every edge ended where its faces turn**
/// ([`Assembled::parted`]). Where the walls fold under a match in order,
/// the refusal names another that builds: each that may is built, finished
/// and all, and the first that does is named. `sections` counts each
/// section's vertices, `[section][loop]`; empty where the match is not the
/// caller's to change, as a path sweep's is not.
///
/// # Errors
///
/// `build`'s, and [`Assembled::parted`]'s.
pub(super) fn parted_or_offer<T: Decide + topo::AtRestPolicy>(
    build: impl Fn(&LoftMatch<T>) -> Result<Assembled<T>, LoftError>,
    places: &[SketchPlane<T>],
    matching: &LoftMatch<T>,
    offers: bool,
    tol: Tol,
) -> Result<Lofted<T, Body<T>>, LoftError> {
    let assembled = build(matching)?;
    let rounds: Vec<usize> = assembled.stretches[0].iter().map(Vec::len).collect();
    let Unparted { mut error, shifts } = match assembled.parted(places, matching, tol) {
        Ok(lofted) => return Ok(lofted),
        Err(unparted) => unparted,
    };
    if let LoftError::Skin(SkinError::Match(MatchError::WallsFold {
        slab: LoftSlab::Sections(near),
        loop_index,
        join,
        ..
    })) = &mut *error
        && offers
    {
        let builds = |shift: &usize| {
            let offer = shifted(&rounds, places.len(), (*loop_index, *near), *shift);
            build(&offer).is_ok_and(|built| {
                (built.parted(places, &offer, tol)).is_ok_and(|lofted| lofted.leaf(tol).is_ok())
            })
        };
        *join = shifts.into_iter().find(builds);
    }
    Err(*error)
}

/// **A match in order, but that loop `l` past section `near` is counted
/// from vertex `shift`**: a strut from every vertex of each of the loops,
/// which have `rounds` of them, through `sections` sections.
fn shifted<T: Real>(
    rounds: &[usize],
    sections: usize,
    (l, near): (usize, usize),
    shift: usize,
) -> LoftMatch<T> {
    let strut = |loop_index: usize, k: usize| Strut {
        loop_index,
        ends: (0..sections)
            .map(|section| {
                let past = loop_index == l && section > near;
                let from = if past { shift } else { 0 };
                StrutEnd::Vertex((k + from) % rounds[loop_index])
            })
            .collect(),
    };
    let loops = rounds.iter().enumerate();
    LoftMatch::Struts(
        loops
            .flat_map(|(l, &n)| (0..n).map(move |k| (l, k)))
            .map(|(l, k)| strut(l, k))
            .collect(),
    )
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
    /// turn, with the matches that may build in its place;
    /// [`LoftError::TurnUndecided`] where that is in the band; and a cut's
    /// own refusal.
    fn parted(
        self,
        places: &[SketchPlane<T>],
        matching: &LoftMatch<T>,
        tol: Tol,
    ) -> Result<Lofted<T, Body<T>>, Unparted> {
        let Self {
            mut lofted,
            stated,
            stretches,
            stops,
            slabs,
        } = self;
        let band = Band::linear(tol).map_err(|e| Unparted::of(LoftError::Band(e)))?;
        let sections = Sections {
            stretches: &stretches,
            places,
            matching,
            stops,
            slabs,
        };
        for Stated { edge, place, row } in stated {
            let body = &mut lofted.body;
            let run = body
                .part_at_changes(edge, band, tol)
                .map_err(|stopped| sections.refused(*stopped.refusal, place))?;
            if !run.is_parted() {
                continue;
            }
            let junctions = &mut lofted.one_wall_junctions;
            if let Some(at) = junctions.iter().position(|j| j.0 == edge) {
                let (_, why) = junctions[at];
                let mut held = Vec::new();
                for piece in run.pieces() {
                    let why = rest_piece(body, piece, row.clone().ok_or(why), tol)
                        .map_err(Unparted::of)?;
                    held.extend(why.map(|why| (piece, why)));
                }
                junctions.splice(at..=at, held);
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
    fn refused(&self, refusal: PartingRefusal, place: Place) -> Unparted {
        let Place {
            slab,
            loop_index,
            at,
        } = place;
        let error = match refusal {
            PartingRefusal::NotFlat { kind, .. } => {
                let slab = self.worst_slab(place);
                let pair = match slab {
                    LoftSlab::Sections(pair) => Some(pair),
                    LoftSlab::Point { .. } => None,
                };
                // Through a cap a wall folds by the section's tilt, which no
                // match changes.
                let matched = pair.filter(|_| !matches!(at, WallsMeet::Cap { .. }));
                let opposed = matched.and_then(|pair| self.opposed(pair, place));
                let fold = LoftError::Skin(SkinError::Match(MatchError::WallsFold {
                    slab,
                    loop_index,
                    at,
                    pinched: kind == geom_brep::ChangeKind::Pinch,
                    opposed: opposed.map(|(sides, _)| sides),
                    join: None,
                }));
                return Unparted {
                    error: Box::new(fold),
                    shifts: matched.map_or_else(Vec::new, |pair| self.shifts(pair, loop_index)),
                };
            }
            PartingRefusal::Undecided { escalation, .. } => LoftError::TurnUndecided {
                slab: self.stops.slab(slab),
                loop_index,
                at,
                source: escalation.diag(),
            },
            PartingRefusal::Split(e) => LoftError::Euler(e),
        };
        Unparted::of(error)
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

    /// The stretches between two stops the edge's slab runs through.
    fn within(&self, slab: usize) -> impl Iterator<Item = LoftSlab> {
        let slabs = if self.slabs == 1 {
            0..self.stops.len() - 1
        } else {
            slab..slab + 1
        };
        let stops = self.stops;
        slabs.map(move |s| stops.slab(s))
    }

    /// The pair of sections, of those the edge's walls run through, that
    /// joins two sides running most nearly opposite ways; where none does,
    /// the first pair, or the slab beside a point where there is no pair.
    fn worst_slab(&self, place: Place) -> LoftSlab {
        let pair = |slab: &LoftSlab| match *slab {
            LoftSlab::Sections(pair) => Some(pair),
            LoftSlab::Point { .. } => None,
        };
        self.within(place.slab)
            .filter_map(|slab| Some((slab, self.opposed(pair(&slab)?, place)?.1)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(slab, _)| slab)
            .or_else(|| self.within(place.slab).find(|slab| pair(slab).is_some()))
            .unwrap_or_else(|| self.stops.slab(place.slab))
    }

    /// **The side of section `pair` that runs opposite to the side of the
    /// next that a wall beside the edge joins it to**, as the two sides'
    /// numbers, with the cosine between them: of the walls beside the
    /// edge, the one whose sides run most nearly opposite there. `None`
    /// where neither wall's do.
    fn opposed(&self, pair: usize, place: Place) -> Option<([usize; 2], f64)> {
        let l = place.loop_index;
        let n = self.stretches[pair][l].len();
        // Each wall beside the edge, with the end of its rims to read.
        let beside: Vec<(usize, usize)> = match place.at {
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

    /// **The matches in order that join no two sides running apart**, over
    /// sections `pair` and the next: each the vertex of the next section's
    /// loop that vertex 0 of this one's is joined to, the rest following in
    /// order. Those where at every strut the four ways its walls leave it
    /// fit within a half turn, so that no blend of them is opposed or
    /// vanishes, the one with the most room to spare first. None where the
    /// match was not in order.
    fn shifts(&self, pair: usize, l: usize) -> Vec<usize> {
        if !matches!(self.matching, LoftMatch::InOrder) {
            return Vec::new();
        }
        let n = self.stretches[pair][l].len();
        let walk = |i: usize| -> Option<Vec<[Vec3<f64>; 2]>> {
            (0..n).map(|wall| self.runs(i, l, wall)).collect()
        };
        let (Some(near), Some(far)) = (walk(pair), walk(pair + 1)) else {
            return Vec::new();
        };
        // Turns are read about the near section's own axis.
        let (zero, one) = (T::zero(), T::one());
        let ends = [[one, zero], [zero, one]].map(|way| self.world(pair, way));
        let [Some(x), Some(y)] = ends else {
            return Vec::new();
        };
        let axis = x.cross(y);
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
        let mut shifts: Vec<(usize, f64)> = (1..n)
            .map(|shift| (shift, room(shift)))
            .filter(|&(_, room)| room > 0.0)
            .collect();
        shifts.sort_by(|a, b| b.1.total_cmp(&a.1));
        shifts.into_iter().map(|(shift, _)| shift).collect()
    }
}
