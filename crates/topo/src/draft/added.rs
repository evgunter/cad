//! **What a draft adds to one solid, against the others** (`docs/DESIGN.md`
//! `[topology.tiers]`): material that overlaps another solid is a finding at
//! the draft and no refusal.
//!
//! What a draft adds to a solid is what the solid holds after it and did not
//! before. It is read against each other solid as the request leaves that
//! one, by parting the box the two share: a cell of it that a face enters is
//! parted by the face's plane, first by the faces of the drafted solid that
//! the draft changed, as they were and as they are, then by the other
//! solid's. Every changed face is flat, and they bound the added material, so
//! a cell that none of them enters is added whole or not at all, and one that
//! no face of the other solid enters either is in it whole or not at all. A
//! point of the cell says which. A face enters no cell that it only touches
//! ([`crate::FlatFace::no_deeper`]), and a cell thinner than the band's zero
//! width is dropped: where only such are left, the two touch at most, and the
//! gate's reading of the cells the draft made answers for that.
//!
//! A curved face of the other solid parts nothing. It is left out where it
//! is certified clear of the added material. Elsewhere a point that lies in
//! both is looked for, the cell halved some times over, and where none is
//! found the pair is said undecided.

use geom_core::interval::{certified_hi, certified_lo, middle_of};
use geom_core::k_stats::{TestSite, mark_outcome};
use geom_core::{Band, Point3, Real, Tol, Vec3};

use super::{Plan, point_at, vertices_of};
use crate::body::Body;
use crate::entity::{FaceKey, SolidKey};
use crate::flat_region::{FlatFace, FlatRegion, HalfSpace, Sheet};
use crate::{AddedMaterial, AddedPair, SolidContainment, SolidFaces};

const ENTERS: TestSite = TestSite::new(
    "draft::added::enters",
    "whether a face comes deeper than a touch into a part of the box that a drafted solid and \
     another share",
);

/// The parts read of one pair of solids: a recorded run dial, and past it
/// the pair is said undecided.
// work-bound: cap — says the pair undecided
const MAX_CELLS: usize = 8192;

/// A number the reading chose to look at.
fn place<T: Real>(at: [f64; 3]) -> Point3<T> {
    let [x, y, z] = at;
    Point3::new(T::from_place(x), T::from_place(y), T::from_place(z))
}

/// A face as the reading holds it.
enum Read<T: Real> {
    Flat(FlatFace<T>),
    /// With its cover, where it has one.
    Curved(Option<geom::cover::Cover<T>>),
}

/// Which solid a face is of: the drafted one before the draft or after it,
/// or the other.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Of {
    Was,
    Is,
    Other,
}

/// A face, the solid it is of, and what is read of it.
struct Held<T: Real> {
    face: FaceKey,
    of: Of,
    read: Read<T>,
}

/// One part of the box: its sides, and the faces that may enter it.
#[derive(Clone)]
struct Cell<T: Real> {
    sides: Vec<Sheet<T>>,
    faces: Vec<usize>,
    /// The last face of the other solid that parted it off.
    reached: Option<FaceKey>,
    /// How often it was halved for the curved faces in it.
    halved: u32,
}

/// What a point says of the pair, and the face of the other solid there.
struct Found {
    at: [f64; 3],
    reached: Option<FaceKey>,
    overlaps: bool,
}

/// The drafted solid as it was and as it is, and the other as it is.
struct Solids<'b, T: Real> {
    was: SolidFaces<'b, T>,
    is: SolidFaces<'b, T>,
    other: SolidFaces<'b, T>,
}

/// **What the draft of `before` that made `after` adds to each solid, against
/// each other one.** Each pair is said once: that it overlaps, where a point
/// certainly in both is found, or that it is undecided.
// bounds: at-rest — 2026-12-23, the certified at-rest validator: the draft door's reading of what it
// built, at the door's own bound
pub(super) fn added_material<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds>(
    (before, after): (&Body<T>, &Body<T>),
    plan: &Plan<T>,
    band: Band,
    tol: Tol,
) -> AddedMaterial {
    let solids: Vec<SolidKey> = after.solids().map(|(solid, _)| solid).collect();
    let boxed = |body: &Body<T>, faces: &mut dyn Iterator<Item = FaceKey>| {
        // cover-reader: prunes — two solids whose faces' boxes are apart share no box to read; a bigger box is only read further
        faces
            .map(|f| crate::boxes::face_box(body, f, 0.0, band))
            .reduce(|a, b| a.hull(&b))
    };
    let (mut overlaps, mut undecided) = (Vec::new(), Vec::new());
    for &solid in &solids {
        let changed: Vec<FaceKey> = plan
            .changed
            .iter()
            .copied()
            .filter(|&f| after.solid_of_face(f) == Some(solid))
            .collect();
        let of = |body| boxed(body, &mut changed.iter().copied());
        let Some(own) = of(before).zip(of(after)).map(|(a, b)| a.hull(&b)) else {
            continue;
        };
        for &other in solids.iter().filter(|&&other| other != solid) {
            let faces = after.faces_of_solid(other).unwrap_or_default();
            let Some(theirs) = boxed(after, &mut faces.iter().copied()) else {
                continue;
            };
            if !own.overlaps(&theirs) {
                continue;
            }
            let pair = Pair {
                bodies: (before, after),
                plan,
                solid,
                changed: &changed,
                faces: &faces,
                band,
                tol,
            };
            let Some(found) = pair.found(other, (&own, &theirs)) else {
                continue;
            };
            let said = AddedPair {
                added: pair.wall_at(found.at),
                reached: found.reached.unwrap_or(faces[0]),
            };
            if found.overlaps {
                overlaps.push(said);
            } else {
                undecided.push(said);
            }
        }
    }
    AddedMaterial::Reaching {
        overlaps,
        undecided,
    }
}

/// One drafted solid against one other.
struct Pair<'r, T: Real> {
    bodies: (&'r Body<T>, &'r Body<T>),
    plan: &'r Plan<T>,
    /// The drafted solid, and the faces of it that the draft changed.
    solid: SolidKey,
    changed: &'r [FaceKey],
    /// The other solid's faces.
    faces: &'r [FaceKey],
    band: Band,
    tol: Tol,
}

// bounds: at-rest — 2026-12-23, the certified at-rest validator: the draft door's reading of what it
// built, at the door's own bound
impl<T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds> Pair<'_, T> {
    /// What is found of the pair in the box they share, `own` holding what
    /// the draft changed and `theirs` the other solid; `None` where the added
    /// material is clear of the other solid, or touches it at most.
    fn found(&self, other: SolidKey, (own, theirs): (&bvh::Aabb, &bvh::Aabb)) -> Option<Found> {
        let (before, after) = self.bodies;
        // A box that is not bounded leaves the other's end.
        let ends = |axis| {
            (
                own.min(axis).max(theirs.min(axis)),
                own.max(axis).min(theirs.max(axis)),
            )
        };
        let [(x0, x1), (y0, y1), (z0, z1)] = [bvh::Axis::X, bvh::Axis::Y, bvh::Axis::Z].map(ends);
        let (lo, hi) = (place([x0, y0, z0]), place([x1, y1, z1]));
        let unread = |at: Point3<T>, reached| Found {
            at: middle(at),
            reached,
            overlaps: false,
        };
        let selected = (|| {
            Ok::<_, crate::PointInSolidError>(Solids {
                was: SolidFaces::of(before, self.solid)?,
                is: SolidFaces::of(after, self.solid)?,
                other: SolidFaces::of(after, other)?,
            })
        })();
        let Ok(solids) = selected else {
            return Some(unread(lo.mid(hi), None));
        };

        let mut held = Vec::new();
        for (of, body) in [(Of::Was, before), (Of::Is, after)] {
            held.extend(self.changed.iter().map(|&face| Held {
                face,
                of,
                read: self.read(body, face),
            }));
        }
        for &face in self.faces {
            let read = self.read(after, face);
            if matches!(read, Read::Curved(_)) && self.clear_of_the_added(face) {
                let at = middle(point_at(after, vertices_of(after, face)[0]));
                match solids.adds(at, self.band, self.tol) {
                    Adds::Yes => {
                        return Some(Found {
                            at,
                            reached: Some(face),
                            overlaps: true,
                        });
                    }
                    Adds::No | Adds::OnTheSkin => continue,
                    Adds::Unread => {}
                }
            }
            let of = Of::Other;
            held.push(Held { face, of, read });
        }

        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let wall = |at, normal, axes| Sheet { at, normal, axes };
        let whole = Cell {
            sides: vec![
                wall(hi, x, [y, z]),
                wall(lo, -x, [y, z]),
                wall(hi, y, [z, x]),
                wall(lo, -y, [z, x]),
                wall(hi, z, [x, y]),
                wall(lo, -z, [x, y]),
            ],
            faces: (0..held.len()).collect(),
            reached: None,
            halved: 0,
        };
        let mut open = vec![whole];
        let mut undecided = None;
        let mut read = 0;
        while let Some(cell) = open.pop() {
            read += 1;
            if read > MAX_CELLS {
                return undecided.or_else(|| Some(unread(lo.mid(hi), cell.reached)));
            }
            match self.part(cell, &held, &solids, (lo, hi)) {
                Part::Clear => {}
                Part::Two(parts) => open.extend(parts),
                Part::Found(found) if found.overlaps => return Some(found),
                Part::Found(found) => {
                    undecided.get_or_insert(found);
                }
            }
        }
        undecided
    }

    fn read(&self, body: &Body<T>, face: FaceKey) -> Read<T> {
        // cover-reader: prunes — a curved face whose cover is past a side of a cell is not looked for in it; a bigger cover leaves the pair undecided, never clear
        FlatFace::of(body, face).map_or_else(
            || Read::Curved(crate::cover::face_cover(body, face, self.band).ok()),
            Read::Flat,
        )
    }

    /// Whether `face`, a curved one of the other solid, is certified apart
    /// from every face that bounds what the draft added.
    fn clear_of_the_added(&self, face: FaceKey) -> bool {
        let (before, after) = self.bodies;
        let pad = crate::boxes::sweep_pad(self.band);
        [before, after].into_iter().all(|body| {
            self.changed.iter().all(|&own| {
                crate::census::faces_apart((body, own), (after, face), &[], pad, self.band)
            })
        })
    }

    /// What one cell says, or the two it is parted into.
    fn part(
        &self,
        cell: Cell<T>,
        held: &[Held<T>],
        solids: &Solids<'_, T>,
        (lo, hi): (Point3<T>, Point3<T>),
    ) -> Part<T> {
        let zero = self.band.zero_width().at::<T>();
        let half_spaces = cell.sides.iter().map(|side| HalfSpace {
            at: side.at,
            out: side.normal,
        });
        let region = FlatRegion {
            sides: half_spaces.collect(),
            hollows: Vec::new(),
            lo,
            hi,
        };
        // The corners, from each side's section by the others.
        let corners: Vec<Point3<T>> = (0..cell.sides.len())
            .flat_map(|i| {
                let mut others = region.clone();
                others.sides.remove(i);
                others.section(&cell.sides[i], zero)
            })
            .collect();
        if corners.is_empty() {
            return Part::Clear;
        }
        let enters = |&k: &usize| {
            let Held { of, read, .. } = &held[k];
            let sel = match of {
                Of::Was => &solids.was,
                Of::Is => &solids.is,
                Of::Other => &solids.other,
            };
            let outside = |x: Point3<T>| {
                stands(sel, middle(x), self.band, self.tol) == Some(SolidContainment::Out)
            };
            let misses = match read {
                Read::Flat(flat) => flat.no_deeper(&region, zero, outside),
                Read::Curved(None) => false,
                Read::Curved(Some(cover)) => region
                    .sides
                    .iter()
                    .any(|side| certified_lo(cover.range_along(side.at, side.out).0 + zero) >= 0.0),
            };
            mark_outcome(ENTERS, !misses)
        };
        let (own, theirs): (Vec<usize>, Vec<usize>) =
            cell.faces.iter().partition(|&&k| held[k].of != Of::Other);
        let own: Vec<usize> = own.into_iter().filter(enters).collect();
        // Parted by `sheet`, both parts read with `faces`.
        let two = |sheet: Sheet<T>, faces: Vec<usize>, reached, halved| {
            let side = |normal| {
                let mut part = Cell {
                    sides: cell.sides.clone(),
                    faces: faces.clone(),
                    reached,
                    halved,
                };
                part.sides.push(Sheet { normal, ..sheet });
                part
            };
            Part::Two([side(sheet.normal), side(-sheet.normal)])
        };
        let sheet = |k: usize| match &held[k].read {
            Read::Flat(flat) => flat.sheet,
            Read::Curved(_) => unreachable!("a cell is parted by a flat face"),
        };
        if !own.is_empty() {
            let rest = own[1..].iter().chain(&theirs).copied().collect();
            return two(sheet(own[0]), rest, cell.reached, cell.halved);
        }

        let at = centre(&corners);
        let theirs: Vec<usize> = theirs.into_iter().filter(enters).collect();
        let (flat, curved): (Vec<usize>, Vec<usize>) = theirs
            .into_iter()
            .partition(|&k| matches!(held[k].read, Read::Flat(_)));
        let added = solids.adds(at, self.band, self.tol);
        // A place off every side of the cell that is on a face of the solid is
        // on one that the draft left, which bounds nothing it added.
        let off = |side: &HalfSpace<T>| certified_hi(side.past(place(at))) < -self.band.escalate();
        match added {
            Adds::No => return Part::Clear,
            Adds::OnTheSkin if region.sides.iter().all(off) => return Part::Clear,
            Adds::Yes | Adds::OnTheSkin | Adds::Unread => {}
        }
        let inside = |at| stands(&solids.other, at, self.band, self.tol);
        let reached = flat.first().or(curved.first()).map(|&k| held[k].face);
        let found = |at, overlaps| {
            Part::Found(Found {
                at,
                reached: reached.or(cell.reached),
                overlaps,
            })
        };
        let there = inside(at);
        if added == Adds::Yes && there == Some(SolidContainment::In) {
            return found(at, true);
        }
        if let Some(&first) = flat.first() {
            let rest: Vec<usize> = flat[1..].iter().chain(&curved).copied().collect();
            return two(sheet(first), rest, Some(held[first].face), cell.halved);
        }
        if !curved.is_empty() {
            let both = |at: &[f64; 3]| {
                solids.adds(*at, self.band, self.tol) == Adds::Yes
                    && inside(*at) == Some(SolidContainment::In)
            };
            let looked = || {
                let near = toward(&corners, at).into_iter();
                near.chain(self.places_of(&curved, held, at)).find(both)
            };
            return if let Some(at) = (cell.halved == 0).then(looked).flatten() {
                found(at, true)
            } else if cell.halved < HALVINGS {
                two(halving(&corners, at), curved, reached, cell.halved + 1)
            } else {
                found(at, false)
            };
        }
        if there == Some(SolidContainment::Out) {
            Part::Clear
        } else {
            found(at, false)
        }
    }

    /// Places just inside the other solid at its curved `faces`: by each
    /// face's vertices, the middles of its edges and its crests, a little
    /// toward `at`, a place in the cell, and a little away from it.
    fn places_of(&self, faces: &[usize], held: &[Held<T>], at: [f64; 3]) -> Vec<[f64; 3]> {
        let (_, after) = self.bodies;
        let mut on = Vec::new();
        for &k in faces {
            let face = held[k].face;
            on.extend(
                vertices_of(after, face)
                    .into_iter()
                    .map(|v| point_at(after, v)),
            );
            // cover-reader: examines — the crests are places to look at, each decided where it is read
            on.extend(crate::cover::face_extreme_points(after, face, self.band));
            for (_, cycle) in after.proven_face(face).cycles() {
                for he in cycle {
                    let edge = after.get_half_edge(he).map(|h| h.edge);
                    if let Some(curve) = edge.and_then(|e| after.stored_curve(e).ok()) {
                        let (t0, t1) = curve.params();
                        on.push(curve.carrier().eval(geom::mid_param(t0, t1)));
                    }
                }
            }
        }
        on.into_iter()
            .map(middle)
            .flat_map(|x| {
                ALONG
                    .map(|s| [s, -s])
                    .concat()
                    .into_iter()
                    .map(move |s| (x, s))
            })
            .map(|(x, s)| between(x, at, s))
            .collect()
    }

    /// The drafted wall that put material at `at`: the one that turned over
    /// it, or one whose two planes it is between, or the first of the solid.
    fn wall_at(&self, at: [f64; 3]) -> FaceKey {
        let (before, after) = self.bodies;
        let x = place(at);
        let of = |face: &FaceKey| after.solid_of_face(*face) == Some(self.solid);
        let own = |wall: &super::Wall<T>| wall.faces.iter().copied().find(of);
        let walls = || self.plan.walls.iter();
        let turned = walls()
            .filter_map(|wall| wall.turned_over(before, after, x, self.band).ok()?)
            .find(of);
        let astride = |wall: &&super::Wall<T>| {
            let from = x - wall.pivot;
            certified_lo(from.dot(wall.was)) > 0.0
                && certified_hi(from.dot(wall.outward.get())) < 0.0
        };
        turned
            .or_else(|| walls().filter(astride).find_map(own))
            .or_else(|| walls().find_map(own))
            .unwrap_or(self.changed[0])
    }
}

/// What a cell says ([`Pair::part`]).
enum Part<T: Real> {
    Clear,
    Two([Cell<T>; 2]),
    Found(Found),
}

/// How often a cell that curved faces enter is halved in search of a place in
/// both solids: a recorded run dial, and past it the cell is said undecided.
// work-bound: cap — says the pair undecided
const HALVINGS: u32 = 6;

/// The plane through `at` across the longest side of the box of `corners`.
fn halving<T: geom_core::SpanLocate>(corners: &[Point3<T>], at: [f64; 3]) -> Sheet<T> {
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

/// How far from a place on a boundary toward the inside of a cell the places
/// looked at stand, of the whole way.
const ALONG: [f64; 3] = [1.0 / 1024.0, 1.0 / 32.0, 0.25];

/// The place `s` of the way from `a` to `b`.
fn between(a: [f64; 3], b: [f64; 3], s: f64) -> [f64; 3] {
    core::array::from_fn(|k| a[k] + (b[k] - a[k]) * s)
}

/// Places from each corner of a cell toward `at`, a place inside it.
fn toward<T: geom_core::SpanLocate>(corners: &[Point3<T>], at: [f64; 3]) -> Vec<[f64; 3]> {
    corners
        .iter()
        .flat_map(|&corner| ALONG.map(|s| between(middle(corner), at, s)))
        .collect()
}

/// The place at the middle of `x`'s brackets.
fn middle<T: geom_core::SpanLocate>(x: Point3<T>) -> [f64; 3] {
    x.to_array().map(middle_of)
}

/// The mean of the corners' places, which is inside their hull.
fn centre<T: geom_core::SpanLocate>(corners: &[Point3<T>]) -> [f64; 3] {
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

/// How `at` stands to a solid; `None` where it does not read.
fn stands<T: crate::props::CertifiedPolicy>(
    solid: &SolidFaces<'_, T>,
    at: [f64; 3],
    band: Band,
    tol: Tol,
) -> Option<SolidContainment> {
    if !at.iter().all(|x| x.is_finite()) {
        return None;
    }
    crate::point_in_solid_faces(solid, place(at), band, tol).ok()
}

impl<T: crate::props::CertifiedPolicy> Solids<'_, T> {
    /// Whether the draft put material at `at`: in the drafted solid now and
    /// out of it before.
    fn adds(&self, at: [f64; 3], band: Band, tol: Tol) -> Adds {
        use SolidContainment::{In, OnBoundary, Out};
        match stands(&self.is, at, band, tol) {
            Some(In) => {}
            Some(Out) => return Adds::No,
            Some(OnBoundary) => return Adds::OnTheSkin,
            None => return Adds::Unread,
        }
        match stands(&self.was, at, band, tol) {
            Some(Out) => Adds::Yes,
            Some(In) => Adds::No,
            Some(OnBoundary) | None => Adds::Unread,
        }
    }
}

/// Whether the draft put material at a place ([`Solids::adds`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Adds {
    Yes,
    No,
    /// The place is on the boundary of the drafted solid as it is.
    OnTheSkin,
    Unread,
}
