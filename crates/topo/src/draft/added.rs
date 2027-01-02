//! **What a draft adds to one solid, against the others** (`docs/DESIGN.md`
//! `[topology.tiers]`): material that overlaps another solid is a finding at
//! the draft and no refusal.
//!
//! What a draft adds to a solid is what the solid holds after it and did not
//! before. It is read against each other solid as the request leaves that
//! one, by parting the box the two share into cells along the planes of the
//! faces that enter them. A cell that no face the draft changed enters is
//! added whole or not at all, and one that no face of the other solid enters
//! is in that solid whole or not at all, so a place in the cell says which.
//! A curved face parts nothing. One of the other solid's is left out of a cell
//! that is added whole where it is certified clear of the added material. Any
//! other, and a changed one of the drafted solid, whose boundary a wall moved,
//! leaves the cell to be halved, some times over, for a place in both.
//!
//! Where nothing certain is read the pair is said undecided. A cell that only
//! touches is no overlap: the gate's reading of the cells the draft made
//! answers for it.

use geom_core::interval::{certified_lo, middle_of};
use geom_core::k_stats::{TestSite, mark_outcome};
use geom_core::{Band, Point3, Real, Tol, Vec3};

use super::{Plan, Wall, point_at, vertices_of};
use crate::body::Body;
use crate::entity::{FaceKey, SolidKey};
use crate::flat_region::{FlatFace, FlatRegion, HalfSpace, Sheet, middle};
use crate::{AddedMaterial, AddedPair, SolidContainment, SolidFaces};

const ENTERS: TestSite = TestSite::new(
    "draft::added::enters",
    "whether a face comes deeper than a touch into a part of the box that a drafted solid and \
     another share",
);

/// A place that the reading chose to look at.
fn place<T: Real>(at: [f64; 3]) -> Point3<T> {
    let [x, y, z] = at;
    Point3::new(T::from_place(x), T::from_place(y), T::from_place(z))
}

/// A solid of the drafted body, and what the draft changed of it.
struct Piece<'r, T: Real> {
    solid: SolidKey,
    faces: Vec<FaceKey>,
    /// The box of its faces as they are.
    boxed: bvh::Aabb,
    changed: Vec<FaceKey>,
    /// The box of the changed faces as they were and as they are; `None`
    /// where there are none.
    swept: Option<bvh::Aabb>,
    /// Its drafted walls, each with a face of it.
    walls: Vec<(FaceKey, &'r Wall<T>)>,
}

/// **What the draft of `before` that made `after` adds to each solid, against
/// each other one.**
// bounds: at-rest — 2026-12-23, the certified at-rest validator: the draft door's reading of what it
// built, at the door's own bound
pub(super) fn added_material<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    (before, after): (&Body<T>, &Body<T>),
    plan: &Plan<T>,
    band: Band,
    tol: Tol,
) -> AddedMaterial {
    let solids: Vec<SolidKey> = after.solids().map(|(solid, _)| solid).collect();
    if solids.len() < 2 {
        return AddedMaterial::reaching(after, []);
    }
    let pieces: Vec<Piece<'_, T>> = solids
        .into_iter()
        .filter_map(|solid| {
            let boxed = |body: &Body<T>, faces: &[FaceKey]| {
                // cover-reader: prunes — two solids whose faces' boxes are apart share no box to read; a bigger box is only read further
                faces
                    .iter()
                    .map(|&f| crate::boxes::face_box(body, f, 0.0, band))
                    .reduce(|a, b| a.hull(&b))
            };
            let of = |face: &FaceKey| after.solid_of_face(*face) == Some(solid);
            let faces = after.faces_of_solid(solid)?;
            let changed: Vec<FaceKey> = plan.changed.iter().copied().filter(of).collect();
            let swept = boxed(before, &changed).zip(boxed(after, &changed));
            let walls = plan.walls.iter();
            Some(Piece {
                solid,
                boxed: boxed(after, &faces)?,
                faces,
                swept: swept.map(|(a, b)| a.hull(&b)),
                changed,
                walls: walls
                    .filter_map(|wall| Some((wall.faces.iter().copied().find(of)?, wall)))
                    .collect(),
            })
        })
        .collect();
    let pairs = pieces.iter().flat_map(|own| {
        let others = pieces.iter().filter(|other| other.solid != own.solid);
        others.map(move |other| (own, other))
    });
    let found = pairs.filter_map(|(own, other)| {
        let swept = own.swept.as_ref().filter(|b| b.overlaps(&other.boxed))?;
        let pair = Pair {
            bodies: (before, after),
            own,
            other,
            solids: Solids::of((before, after), (own.solid, other.solid), (band, tol)),
            band,
        };
        let (at, overlaps) = pair.place_shared(swept)?;
        let said = AddedPair {
            added: pair.wall_at(at),
            reached: pair.face_near(at),
        };
        Some((said, overlaps))
    });
    AddedMaterial::reaching(after, found)
}

/// The drafted solid as it was and as it is, and the other as it is.
struct Solids<'b, T: Real> {
    was: SolidFaces<'b, T>,
    is: SolidFaces<'b, T>,
    other: SolidFaces<'b, T>,
    band: Band,
    tol: Tol,
}

impl<'b, T: crate::props::CertifiedPolicy> Solids<'b, T> {
    fn of(
        (before, after): (&'b Body<T>, &'b Body<T>),
        (own, other): (SolidKey, SolidKey),
        (band, tol): (Band, Tol),
    ) -> Self {
        let select = |body, solid| {
            SolidFaces::of(body, solid)
                .unwrap_or_else(|e| unreachable!("{solid:?} is of a gated body: {e:?}"))
        };
        Self {
            was: select(before, own),
            is: select(after, own),
            other: select(after, other),
            band,
            tol,
        }
    }

    /// Whether `solid`, one of these, holds the place: `None` where it is on
    /// the boundary, or does not read.
    fn holds(&self, solid: &SolidFaces<'_, T>, at: [f64; 3]) -> Option<bool> {
        if !at.iter().all(|x| x.is_finite()) {
            return None;
        }
        match crate::point_in_solid_faces(solid, place(at), self.band, self.tol).ok()? {
            SolidContainment::In => Some(true),
            SolidContainment::Out => Some(false),
            SolidContainment::OnBoundary => None,
        }
    }

    /// Whether the draft put material at the place: the drafted solid holds
    /// it now and did not before. `None` where that is not certain.
    fn adds(&self, at: [f64; 3]) -> Option<bool> {
        let is = self.holds(&self.is, at);
        if is == Some(false) {
            return is;
        }
        match self.holds(&self.was, at) {
            Some(true) => Some(false),
            was => is.zip(was).map(|_| true),
        }
    }
}

/// One drafted solid against one other.
struct Pair<'r, T: Real> {
    bodies: (&'r Body<T>, &'r Body<T>),
    own: &'r Piece<'r, T>,
    other: &'r Piece<'r, T>,
    solids: Solids<'r, T>,
    band: Band,
}

/// A curved face that may enter a cell.
struct Round<T: Real> {
    cover: Option<geom::cover::Cover<T>>,
    /// Whether it is the other solid's, and certified clear of the added
    /// material. It may still run through the rest of a cell.
    clear: bool,
}

/// The faces that may part the box, or be entered by it.
struct Faces<T: Real> {
    /// The changed faces as they were, then as they are.
    own: Vec<FlatFace<T>>,
    /// How many of `own` are as they were.
    were: usize,
    /// The changed faces that are curved, as they were and as they are.
    own_round: Vec<Round<T>>,
    other: Vec<FlatFace<T>>,
    round: Vec<Round<T>>,
}

/// One cell of the box: its sides, and which of the [`Faces`] may enter it.
#[derive(Clone)]
struct Cell<T: Real> {
    sides: Vec<Sheet<T>>,
    own: Vec<usize>,
    own_round: Vec<usize>,
    other: Vec<usize>,
    round: Vec<usize>,
    /// How often it was halved for the curved faces in it.
    halved: u32,
}

/// What a cell says ([`Pair::read`]).
enum Read<T: Real> {
    /// The two share none of it, or touch there at most.
    Clear,
    /// A place in it that both certainly hold.
    Shared([f64; 3]),
    /// Nothing certain, about the place.
    Undecided([f64; 3]),
    Parted(Box<[Cell<T>; 2]>),
}

// bounds: at-rest — 2026-12-23, the certified at-rest validator: the draft door's reading of what it
// built, at the door's own bound
impl<'r, T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds> Pair<'r, T> {
    /// A place that the added material and the other solid share, and whether
    /// they certainly do; `None` where they are clear of each other, or touch
    /// at most. `swept` holds what the draft changed.
    fn place_shared(&self, swept: &bvh::Aabb) -> Option<([f64; 3], bool)> {
        // A box that is not bounded leaves the other's end.
        let theirs = &self.other.boxed;
        let axes = [bvh::Axis::X, bvh::Axis::Y, bvh::Axis::Z];
        let lo = place(axes.map(|k| swept.min(k).max(theirs.min(k))));
        let hi = place(axes.map(|k| swept.max(k).min(theirs.max(k))));
        let faces = self.faces();
        let mut open = vec![Cell::whole((lo, hi), &faces)];
        let mut undecided = None;
        while let Some(cell) = open.pop() {
            match self.read(cell, &faces, (lo, hi)) {
                Read::Clear => {}
                Read::Shared(at) => return Some((at, true)),
                Read::Undecided(at) => {
                    undecided.get_or_insert((at, false));
                }
                Read::Parted(parts) => open.extend(*parts),
            }
        }
        undecided
    }

    fn faces(&self) -> Faces<T> {
        let (before, after) = self.bodies;
        let flat = |body, face| {
            FlatFace::of(body, face)
                .unwrap_or_else(|cell| unreachable!("{cell:?} is of a gated body"))
        };
        // A draft turns planes alone, so a face is flat on both bodies or on
        // neither.
        let changed = |body| self.own.changed.iter().filter_map(move |&f| flat(body, f));
        let own: Vec<_> = changed(before).collect();
        let (were, own) = (own.len(), own.into_iter().chain(changed(after)).collect());
        let curved = |body: &'r Body<T>| {
            let curved = self
                .own
                .changed
                .iter()
                .filter(move |&&f| flat(body, f).is_none());
            curved.map(move |&face| Round {
                // cover-reader: prunes — a curved face whose cover is past a side of a cell is not looked for in it; a bigger cover leaves the pair undecided, never clear
                cover: crate::cover::face_cover(body, face, self.band).ok(),
                clear: false,
            })
        };
        let own_round = curved(before).chain(curved(after)).collect();
        let (mut other, mut round) = (Vec::new(), Vec::new());
        for &face in &self.other.faces {
            match flat(after, face) {
                Some(flat) => other.push(flat),
                None => {
                    // cover-reader: prunes — a curved face whose cover is past a side of a cell is not looked for in it; a bigger cover leaves the pair undecided, never clear
                    let cover = crate::cover::face_cover(after, face, self.band);
                    round.push(Round {
                        cover: cover.ok(),
                        clear: self.clear_of_the_added(face),
                    });
                }
            }
        }
        Faces {
            were,
            own,
            own_round,
            other,
            round,
        }
    }

    /// Whether `face`, a curved one of the other solid, is certified clear of
    /// what the draft added: apart from every face that bounds it, so in it
    /// whole or not at all, with a vertex that is certainly not.
    fn clear_of_the_added(&self, face: FaceKey) -> bool {
        let (before, after) = self.bodies;
        let pad = crate::boxes::sweep_pad(self.band);
        let mut corners = vertices_of(after, face).into_iter();
        [before, after].into_iter().all(|body| {
            self.own.changed.iter().all(|&own| {
                crate::census::faces_apart((body, own), (after, face), &[], pad, self.band)
            })
        }) && corners.any(|v| self.solids.adds(middle(point_at(after, v))) == Some(false))
    }

    /// What one cell says.
    fn read(&self, cell: Cell<T>, faces: &Faces<T>, (lo, hi): (Point3<T>, Point3<T>)) -> Read<T> {
        let zero = self.band.zero_width().at::<T>();
        let region = cell.region((lo, hi));
        let corners = cell.corners(&region, zero);
        if corners.is_empty() {
            return Read::Clear;
        }
        let at = centre(&corners);
        // Whole on one side of a solid, the cell is where any place of it that
        // reads is: the middle, or one between it and a corner where the middle
        // is on a face that bounds nothing in the cell.
        let whole = |first: Option<bool>, holds: &dyn Fn([f64; 3]) -> Option<bool>| {
            let mut between = corners.iter().map(|&x| {
                let x = middle(x);
                core::array::from_fn(|k| 0.5 * (x[k] + at[k]))
            });
            first.or_else(|| between.find_map(holds))
        };
        let solids = &self.solids;
        let enters = |flat: &FlatFace<T>, solid| {
            let out = |x| solids.holds(solid, middle(x)) == Some(false);
            mark_outcome(ENTERS, !flat.no_deeper(&region, zero, out))
        };

        let mut cell = cell;
        cell.other
            .retain(|&k| enters(&faces.other[k], &solids.other));
        cell.round
            .retain(|&k| mark_outcome(ENTERS, faces.round[k].enters(&region, zero)));
        let in_other = |x| solids.holds(&solids.other, x);
        let there = in_other(at);
        let out_of_other = |cell: &Cell<T>| {
            cell.other.is_empty() && cell.round.is_empty() && whole(there, &in_other) == Some(false)
        };
        if out_of_other(&cell) {
            return Read::Clear;
        }
        cell.own.retain(|&k| {
            let solid = if k < faces.were {
                &solids.was
            } else {
                &solids.is
            };
            enters(&faces.own[k], solid)
        });
        let adds = |x| solids.adds(x);
        cell.own_round
            .retain(|&k| mark_outcome(ENTERS, faces.own_round[k].enters(&region, zero)) && !crate::review_hooks::mutant("a-round"));
        let added = adds(at);
        if cell.own.is_empty() && cell.own_round.is_empty() {
            if whole(added, &adds) == Some(false) {
                return Read::Clear;
            }
            // The cell is added whole, so none of these is in it.
            cell.round.retain(|&k| !faces.round[k].clear);
            if out_of_other(&cell) {
                return Read::Clear;
            }
        }
        if there == Some(true) && added == Some(true) {
            return Read::Shared(at);
        }
        if let Some(sheet) = cell.parting(faces) {
            Read::Parted(Box::new(cell.cut(sheet)))
        } else if !(cell.round.is_empty() && cell.own_round.is_empty()) && cell.halved < HALVINGS {
            // The blend looks along the straight edges of a flat face for a
            // place in a round band. Here the material is flat and the other
            // face round, with no such edge, so the cell is halved instead.
            cell.halved += 1;
            Read::Parted(Box::new(cell.cut(halving(&corners, at))))
        } else {
            Read::Undecided(at)
        }
    }

    /// The drafted wall that put material at `at`: the one that turned over
    /// it, or, where none is known to have, the one whose two planes it is
    /// most nearly between.
    fn wall_at(&self, at: [f64; 3]) -> FaceKey {
        let (before, after) = self.bodies;
        let x = place(at);
        let walls = || self.own.walls.iter();
        let turned = walls().find_map(|&(own, wall)| {
            let over = wall.turned_over(before, after, x, self.band).ok()??;
            Some(if after.solid_of_face(over) == Some(self.own.solid) {
                over
            } else {
                own
            })
        });
        let off = |wall: &Wall<T>| {
            let from = x - wall.pivot;
            middle_of(from.dot(wall.outward.get())).max(-middle_of(from.dot(wall.was)))
        };
        turned
            .or_else(|| {
                walls()
                    .map(|&(face, wall)| (face, off(wall)))
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .map(|(face, _)| face)
            })
            .unwrap_or_else(|| unreachable!("a solid that the draft changes has a drafted wall"))
    }

    /// The face of the other solid nearest `at`, by the faces' boxes: the
    /// first of those as near as can be told.
    fn face_near(&self, at: [f64; 3]) -> FaceKey {
        let (_, after) = self.bodies;
        let axes = [bvh::Axis::X, bvh::Axis::Y, bvh::Axis::Z];
        let mut nearest = (f64::INFINITY, self.other.faces[0]);
        for &face in &self.other.faces {
            // cover-reader: prunes — which face is named, and nothing of what is found
            let b = crate::boxes::face_box(after, face, 0.0, self.band);
            let off = axes
                .iter()
                .zip(at)
                .map(|(&k, x)| (b.min(k) - x).max(x - b.max(k)).max(0.0));
            let off = off.map(|d| d.powi(2)).sum::<f64>().sqrt();
            if off + self.band.escalate() < nearest.0 {
                nearest = (off, face);
            }
        }
        nearest.1
    }
}

impl<T: Real> Cell<T> {
    /// The box from `lo` to `hi`, which any of `faces` may enter.
    fn whole((lo, hi): (Point3<T>, Point3<T>), faces: &Faces<T>) -> Self {
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let side = |at, normal, axes| Sheet { at, normal, axes };
        Self {
            sides: vec![
                side(hi, x, [y, z]),
                side(lo, -x, [y, z]),
                side(hi, y, [z, x]),
                side(lo, -y, [z, x]),
                side(hi, z, [x, y]),
                side(lo, -z, [x, y]),
            ],
            own: (0..faces.own.len()).collect(),
            own_round: (0..faces.own_round.len()).collect(),
            other: (0..faces.other.len()).collect(),
            round: (0..faces.round.len()).collect(),
            halved: 0,
        }
    }

    fn region(&self, (lo, hi): (Point3<T>, Point3<T>)) -> FlatRegion<T> {
        let half_spaces = self.sides.iter().map(|side| HalfSpace {
            at: side.at,
            out: side.normal,
        });
        FlatRegion {
            sides: half_spaces.collect(),
            hollows: Vec::new(),
            lo,
            hi,
        }
    }

    /// The plane to part the cell by, off the flat faces that enter it: the
    /// middle one of the solid with the fewer, so that a solid of many faces
    /// is not parted by them where the other solid leaves most of its box
    /// alone. That face enters neither part.
    fn parting(&mut self, faces: &Faces<T>) -> Option<Sheet<T>> {
        let theirs =
            self.own.is_empty() || !self.other.is_empty() && self.other.len() < self.own.len();
        let (list, of) = if theirs {
            (&mut self.other, &faces.other)
        } else {
            (&mut self.own, &faces.own)
        };
        if list.is_empty() {
            return None;
        }
        let by = list.remove(list.len() / 2);
        Some(of[by].sheet)
    }

    /// The two parts of the cell on either side of `sheet`.
    fn cut(self, sheet: Sheet<T>) -> [Self; 2] {
        let mut parts = [self.clone(), self];
        for (part, normal) in parts.iter_mut().zip([sheet.normal, -sheet.normal]) {
            part.sides.push(Sheet { normal, ..sheet });
        }
        parts
    }
}

// sole-bounds: selection — `FlatRegion::section`'s own reading, side by side
impl<T: geom_core::Bounds> Cell<T> {
    /// The corners of `region`, the cell's own, each side cut in by `set`:
    /// none where the cell is thinner.
    fn corners(&self, region: &FlatRegion<T>, set: T) -> Vec<Point3<T>> {
        (0..self.sides.len())
            .flat_map(|i| {
                let mut others = region.clone();
                others.sides.remove(i);
                others.section(&self.sides[i], set)
            })
            .collect()
    }
}

// sole-bounds: selection — whether a cover is certainly past a side; one that is not is looked for
impl<T: geom_core::Bounds> Round<T> {
    /// Whether the face may come deeper than `set` into `region`.
    fn enters(&self, region: &FlatRegion<T>, set: T) -> bool {
        self.cover.as_ref().is_none_or(|cover| {
            region
                .sides
                .iter()
                .all(|side| certified_lo(cover.range_along(side.at, side.out).0 + set) < 0.0)
        })
    }
}

/// How often a cell that curved faces enter is halved in search of a place in
/// both solids: a recorded run dial, and past it the cell is said undecided.
// work-bound: cap — says the pair undecided
const HALVINGS: u32 = 9;

/// The plane through `at` across the longest side of the box of `corners`.
// sole-bounds: selection — which side of a cell is the longest, which picks where it is parted
fn halving<T: geom_core::Bounds>(corners: &[Point3<T>], at: [f64; 3]) -> Sheet<T> {
    let places = || corners.iter().map(|&x| middle(x));
    let long = [0, 1, 2].map(|k| {
        let (lo, hi) = places().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
            (lo.min(x[k]), hi.max(x[k]))
        });
        hi - lo
    });
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let (normal, axes) = if long[0] >= long[1] && long[0] >= long[2] {
        (x, [y, z])
    } else if long[1] >= long[2] {
        (y, [z, x])
    } else {
        (z, [x, y])
    };
    Sheet {
        at: place(at),
        normal,
        axes,
    }
}

/// The mean of the corners' places, which is inside their hull.
// sole-bounds: selection — a place in the cell to look at, decided where it is read
fn centre<T: geom_core::Bounds>(corners: &[Point3<T>]) -> [f64; 3] {
    let places: Vec<[f64; 3]> = corners.iter().map(|&x| middle(x)).collect();
    let first = places[0];
    let share = 1.0 / f64::from(u32::try_from(places.len()).unwrap_or(u32::MAX));
    // From the first, so that no sum is far from the corners.
    core::array::from_fn(|k| {
        first[k]
            + places
                .iter()
                .map(|p| (p[k] - first[k]) * share)
                .sum::<f64>()
    })
}
