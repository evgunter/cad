//! **Every face's certified box over one body, with one C10 tree** — a
//! candidate-pruning driver for a caller that meters a region against
//! the faces of a body and wants to touch only the faces that can reach
//! it.
//!
//! Each box is the face's cover's ([`crate::face_cover`]) at the sweep
//! pad: a genuine superset of the face's locus on every surface kind, so a face
//! whose box misses a query box cannot meet anything the query box
//! encloses. That is the only claim, and it runs in the conservative
//! direction (a box-level miss is a disjointness certificate; a box-level
//! meet says nothing): a caller prunes with it and decides with its own
//! exact predicates. A POISON box (a face with no cover) meets every
//! query, so an unboxable face is never pruned away.
//!
//! Every face of the body is boxed, in any shell of any solid: the faces
//! a region can reach are not confined to the shell its own faces lie in.
//!
//! **A finished body carries its own** (DESIGN `[operations.local]`):
//! [`HeldBoxes`] holds the one reading, made by the finish where a check of
//! its asks ([`Finishing`]) or when a search first does, and an operation
//! takes a body and its boxes as one value
//! ([`Indexed`]), so no search reads one body's boxes against another.

use std::sync::{Arc, OnceLock};

use bvh::{Aabb, Beam, Bvh};
use geom::cover::{BoxAxes, Cover, Extent, padded_box};
use geom_brep::ExtentBall;
use geom_core::k_stats::{Got, Replayable, replay_or_derive};
use geom_core::{Band, Bounds, Point3, Real};

use crate::body::Body;
use crate::boxes::sweep_pad;
use crate::cover::FaceCovered;
use crate::entity::FaceKey;
use crate::solid_contain::{BodyMaterial, PointInSolidError};

/// A face's certified box as two corners, `lo ≤ hi` per axis — NaN at
/// every coordinate for a poison box.
pub type FaceBox = ([f64; 3], [f64; 3]);

/// `derive`'s value, kept nowhere yet, and what it decided
/// ([`replay_or_derive`]).
fn derived<V: core::fmt::Debug>(derive: impl Fn() -> V) -> (V, Replayable) {
    match replay_or_derive(None::<((), _)>, derive) {
        Got::Derived(value, record) => (value, record),
        // unreachable-ok: nothing was handed in.
        Got::Held(()) => unreachable!("nothing is held yet"),
    }
}

/// The low and high corners of a box along the world's axes.
type WorldBox<T> = (Point3<T>, Point3<T>);

/// Every face of one body with its certified box, and the tree over
/// them (module docs).
#[derive(Debug, Clone)]
pub struct FaceBoxes {
    /// The faces, in the body's face-arena order (D9).
    faces: Vec<FaceKey>,
    /// `faces[i]`'s padded certified box.
    boxes: Vec<Aabb>,
    /// The tree over `boxes`.
    tree: Bvh,
    /// The band the boxes were read and padded at.
    band: Band,
    /// Each face of more than [`WALKED_RINGS`] rings, ascending, with its
    /// rings' boxes once a point has asked for them.
    ringed: Vec<(FaceKey, geom_core::work::OnceShared<RingBoxes>)>,
}

/// The most rings a planar face's region is read off without their
/// boxes: a tree's leaf, which tests as many.
// work-bound: construction — a face of more rings is asked through the tree of their boxes, another route to one answer
const WALKED_RINGS: usize = bvh::LEAF_SIZE;

/// **The boxes of a face's rings**, padded as the faces' are, each the
/// hull of its edges' covers' boxes: the tree's item `i` is ring `i` of
/// [`crate::entity::Face::rings`]. A planar ring bounds a region inside
/// the convex hull of its edges, so a point of the plane more than the
/// pad from the box is outside the ring and off its boundary. A ring that
/// is a point has a poison box.
#[derive(Debug, Clone)]
struct RingBoxes(Bvh);

impl RingBoxes {
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a box builder over the edges'
    // covers' boxes, for the tree a point's rings are asked of
    fn of<T: geom_brep::ScalarLanes + Bounds>(body: &Body<T>, face: FaceKey, band: Band) -> Self {
        let pad = sweep_pad(band);
        let view = body.proven_face(face);
        let mut boxes = vec![Aabb::poison(); view.record().rings.len()];
        // A face with no outline is refused before its rings are asked.
        if let Ok(area) = view.area_loops() {
            for (i, ring) in area.rings() {
                boxes[i] = ring
                    .cycle_loop()
                    .edges()
                    .into_iter()
                    // cover-reader: prunes — a ring's box is its edges': a looser one only has the point walk a ring it is outside
                    .map(|e| crate::boxes::edge_box(body, e.half.edge, pad))
                    .reduce(|a, b| a.hull(&b))
                    .unwrap_or_else(Aabb::poison);
            }
        }
        Self(Bvh::build(&boxes))
    }
}

/// A face pair a search of two bodies hands on, `(face of one, face of the
/// other)`, beside the two faces' places in their bodies' face-arena order.
pub(crate) type OfferedPair = ([usize; 2], (FaceKey, FaceKey));

impl FaceBoxes {
    /// Boxes every face of `body` under `band`, and builds the tree once.
    ///
    /// # Panics
    ///
    /// As [`crate::face_cover`], on a torn body.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment
    #[must_use]
    pub fn of<T: geom_brep::ScalarLanes + Bounds>(body: &Body<T>, band: Band) -> Self {
        Self::reading(body, band, |_, _, _| ())
    }

    /// [`Self::of`], each face's cover with what reading it decided, and its
    /// world box, neither bracketed nor padded, handed to `each` as it is
    /// boxed.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment
    fn reading<T: geom_brep::ScalarLanes + Bounds>(
        body: &Body<T>,
        band: Band,
        mut each: impl FnMut(FaceKey, (FaceCovered<T>, Replayable), Option<WorldBox<T>>),
    ) -> Self {
        let pad = sweep_pad(band);
        let mut faces = Vec::new();
        let mut boxes = Vec::new();
        for (face, _) in body.faces() {
            faces.push(face);
            let (cover, record) = derived(|| {
                // cover-reader: prunes — every face's box in one tree, for the blend's reach meter, the boolean's sweep and the point-in-solid door: loose only adds candidates, and cells until the blend's per-face cell budget refuses as uncertified
                crate::cover::off_the_cover_count(|| crate::cover::face_cover(body, face, band))
            });
            // As `cover_box` reads it: a face with no cover has the poison box.
            let world = cover.as_ref().ok().map(|c| c.box_in(&BoxAxes::World));
            boxes.push(world.map_or_else(Aabb::poison, |world| padded_box(world, pad)));
            each(face, (cover, record), world);
        }
        let tree = Bvh::build(&boxes);
        Self {
            faces,
            boxes,
            tree,
            band,
            ringed: body
                .faces()
                .filter(|(_, f)| f.rings.len() > WALKED_RINGS)
                .map(|(face, _)| (face, geom_core::work::OnceShared::new()))
                .collect(),
        }
    }

    /// The faces, in the body's face-arena order: `faces()[i]` is the
    /// tree's item `i`.
    pub(crate) fn faces(&self) -> &[FaceKey] {
        &self.faces
    }

    /// The tree over the faces' boxes.
    pub(crate) fn tree(&self) -> &Bvh {
        &self.tree
    }

    /// **The faces that can lie within the pad of a point of `at`**, in
    /// arena order. A face left out stands more than the pad from every
    /// point of it.
    pub(crate) fn holding(&self, at: &Aabb) -> Vec<FaceKey> {
        self.named(self.tree.overlapping(FACES_AT_A_POINT, at))
    }

    /// **The faces that can lie within the pad of a member of `beam`**,
    /// in arena order. A face left out stands more than the pad from
    /// every point of every member.
    pub(crate) fn along(&self, beam: &Beam) -> Vec<FaceKey> {
        self.named(self.tree.along(FACES_ON_A_RAY, beam))
    }

    /// **The cross pairs `(face, face of other)` that `keep` takes and
    /// whose boxes meet**, in arena order and in `other`'s within each:
    /// the candidates of the caller's search `site`. A pair left out has no
    /// point of one face within the pads of the other.
    pub(crate) fn meeting_pairs(
        &self,
        site: geom_core::k_stats::SearchSite,
        other: &Self,
        keep: impl Fn(FaceKey, FaceKey) -> bool,
    ) -> Vec<OfferedPair> {
        let named = |(i, j): (usize, usize)| (self.faces[i], other.faces[j]);
        self.tree
            .searched_pairs(site, &other.tree, |i, j| {
                let (f, g) = named((i, j));
                keep(f, g)
            })
            .into_iter()
            .map(|(i, j)| ([i, j], named((i, j))))
            .collect()
    }

    /// Where `face` stands in [`Self::faces`], which ascends.
    ///
    /// # Panics
    ///
    /// On a face the boxed body does not hold.
    fn at(&self, face: FaceKey) -> usize {
        self.faces
            .binary_search(&face)
            .unwrap_or_else(|_| unreachable!("a face asked of a body's boxes is the body's"))
    }

    fn named(&self, items: Vec<usize>) -> Vec<FaceKey> {
        items.into_iter().map(|i| self.faces[i]).collect()
    }

    /// How far every box reaches past its face's locus: a box's cells
    /// that lie outside the face lie within this of it.
    #[must_use]
    pub fn pad(band: Band) -> f64 {
        sweep_pad(band)
    }

    /// [`FaceBoxes::pad`] as the width a scalar enters it by.
    #[must_use]
    pub fn pad_width(band: Band) -> geom_core::BandWidth {
        crate::boxes::sweep_pad_width(band)
    }

    /// The faces whose box meets the closed box `[lo, hi]`, each with its
    /// place among the body's and its own box, in arena order: the
    /// candidates of the caller's search `site`, each to be read through
    /// [`geom_core::k_stats::read_candidate`]. A poison query box meets
    /// every face.
    #[must_use]
    pub fn meeting(
        &self,
        site: geom_core::k_stats::SearchSite,
        lo: [f64; 3],
        hi: [f64; 3],
    ) -> Vec<(usize, FaceKey, FaceBox)> {
        let query = Aabb {
            min_x: lo[0],
            min_y: lo[1],
            min_z: lo[2],
            max_x: hi[0],
            max_y: hi[1],
            max_z: hi[2],
        };
        let hits = self.tree.searched(site, &query);
        hits.into_iter()
            .map(|i| {
                let b = &self.boxes[i];
                (
                    i,
                    self.faces[i],
                    ([b.min_x, b.min_y, b.min_z], [b.max_x, b.max_y, b.max_z]),
                )
            })
            .collect()
    }
}

/// **What a body's searches start at**: its face boxes, the covers they
/// were read off, and the reach of all its faces, at the body's scalar.
#[derive(Debug)]
pub(crate) struct BodyBoxes<T: Real> {
    faces: FaceBoxes,
    /// `faces.faces()[i]`'s cover, the one its box was read off.
    covers: Vec<FaceCovered<T>>,
    /// The extent of the hull of every face's cover, taken in arena
    /// order: `None` where a face has none, or the body no face.
    extent: Option<Extent<T>>,
    /// The corners of the world box holding every face's cover, as one
    /// cover, or the first face with none, which nothing holds.
    reach: Result<Cover<T>, FaceKey>,
}

/// **What a body's finish alone reads of its covers** ([`Finishing`]),
/// beside the boxes that the finished body holds.
#[derive(Debug)]
struct FinishReads<T: Real> {
    /// `faces.faces()[i]`'s cover's extent, of the [`BodyBoxes`] made with
    /// these.
    extents: Vec<Option<Extent<T>>>,
    /// What reading that cover decided.
    records: Vec<Replayable>,
    /// The world box holding every face's cover, `None` where a face has
    /// none, or the body no face.
    world: Option<WorldBox<T>>,
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the box builder over a
// body's faces, and the hull of their covers beside it
impl<T: geom_brep::ScalarLanes + Bounds> BodyBoxes<T> {
    fn of(body: &Body<T>, band: Band) -> (Self, FinishReads<T>) {
        let mut coverless = None;
        let mut hull: Option<WorldBox<T>> = None;
        let (mut covers, mut extents, mut records) = (Vec::new(), Vec::new(), Vec::new());
        let faces = FaceBoxes::reading(body, band, |face, (covered, record), world| {
            extents.push(covered.as_ref().ok().map(Cover::extent));
            covers.push(covered);
            records.push(record);
            let Some((lo, hi)) = world else {
                coverless = coverless.or(Some(face));
                return;
            };
            hull = Some(hull.map_or((lo, hi), |(a, b)| {
                (
                    Point3::new(a.x.min(lo.x), a.y.min(lo.y), a.z.min(lo.z)),
                    Point3::new(b.x.max(hi.x), b.y.max(hi.y), b.z.max(hi.z)),
                )
            }));
        });
        let corners = |(lo, hi): WorldBox<T>| {
            let at = |x| [lo.y, hi.y].map(|y| [lo.z, hi.z].map(|z| Point3::new(x, y, z)));
            Cover::points([lo.x, hi.x].map(at).concat().concat())
        };
        let reach = match coverless {
            Some(face) => Err(face),
            // A body with no face, or a corner that is no number, names
            // the first face it has: nothing asks a faceless body.
            None => hull
                .and_then(corners)
                .ok_or_else(|| faces.faces.first().copied().unwrap_or_default()),
        };
        let boxes = Self {
            // cover-reader: two-sided — the hull of a body's covers is an operand's half of the operation's region (`BodyBoxes::region`, which states what the region levers): a longer one decides sooner, a shorter one misses section points
            extent: crate::cover::hull_extent(&extents),
            faces,
            covers,
            reach,
        };
        let reads = FinishReads {
            extents,
            records,
            world: hull.filter(|_| coverless.is_none()),
        };
        (boxes, reads)
    }
}

impl<T: Real> BodyBoxes<T> {
    /// The faces' boxes.
    pub(crate) fn faces(&self) -> &FaceBoxes {
        &self.faces
    }

    /// `face`'s cover and its box, both read once with the rest.
    ///
    /// # Panics
    ///
    /// On a face the boxed body does not hold.
    pub(crate) fn of_face(&self, face: FaceKey) -> (&FaceCovered<T>, &Aabb) {
        let at = self.faces.at(face);
        (&self.covers[at], &self.faces.boxes[at])
    }

    /// **An operation's region over two operands** (C5): where their covers
    /// meet, each the hull of its faces' covers, within the band's sweep
    /// tolerance ([`crate::cover::meet_within`]), which holds every section
    /// point the operation can use. `None` where their boxes do not
    /// overlap, so that no face pair's does.
    pub(crate) fn region(&self, other: &Self, band: Band) -> Option<geom_brep::ExtentBall<T>> {
        let (own, theirs) = (self.faces.tree.hull()?, other.faces.tree.hull()?);
        own.overlaps(theirs).then(|| {
            // cover-reader: two-sided — the operands' hulls meet within the band as the operation's region, which bounds the section's trace and levers its pose decisions (parallel or coaxial on Zero, transverse on nonzero, both read): Margin::levered is x times the arm, so a longer arm leaves Zero sooner and decides nonzero sooner; a narrower region misses section points
            crate::cover::extents_meet_within(
                self.extent,
                other.extent,
                crate::boxes::sweep_pad_width(band),
            )
        })
    }

    /// **The hull of every face's cover**, a refusal absorbing it
    /// ([`crate::cover::hull_of_covers`]), as a cover: the region whose
    /// extent [`Self::region`] reads. `None` for a body with no face.
    pub(crate) fn covers_hull(&self) -> Option<FaceCovered<T>> {
        // cover-reader: two-sided — the hull of a body's covers is an operand's half of the operation's region (`BodyBoxes::region`, which states what the region levers): a longer one decides sooner, a shorter one misses section points
        crate::cover::hull_of_covers(self.covers.iter().cloned())
    }

    /// A cover holding every face.
    ///
    /// # Errors
    ///
    /// A face no cover holds.
    pub(crate) fn reach(&self) -> Result<&Cover<T>, FaceKey> {
        self.reach.as_ref().map_err(|&face| face)
    }
}

/// **The face pairs a search of two bodies reads, and their region**, as
/// text, since a poison ball equals nothing.
#[cfg(any(test, feature = "test-support"))]
pub type Searched = (Vec<(FaceKey, FaceKey)>, Option<String>);

/// What a search of `a` and `b` for the pairs of kinds `keep` takes reads,
/// twice: off every face of each, boxed again and tried against every
/// other, and off the boxes an operand holds, in that order. The first is
/// the second's reference.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: two bodies' boxes, read with and
// without their trees
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn searched_both_ways<T: geom_brep::ScalarLanes + Bounds>(
    a: &Body<T>,
    b: &Body<T>,
    keep: impl Fn(geom::SurfaceKind, geom::SurfaceKind) -> bool,
    band: Band,
) -> (Searched, Searched) {
    let kind = |body: &Body<T>, f| body.proven_face(f).expect_described().kind();
    let keep = |f, g| keep(kind(a, f), kind(b, g));
    let boxed = |body: &Body<T>| -> Vec<(FaceKey, Aabb)> {
        let faces = body.faces();
        // cover-reader: prunes — the reference scan's own reading of the boxes
        let of = |f| crate::boxes::face_box(body, f, sweep_pad(band), band);
        faces.map(|(f, _)| (f, of(f))).collect()
    };
    let hull = |body: &Body<T>| {
        let faces = body.faces();
        // cover-reader: two-sided — the reference region, of the covers whole
        crate::cover::hull_of_covers(faces.map(|(f, _)| crate::cover::face_cover(body, f, band)))
    };
    let (of_a, of_b) = (boxed(a), boxed(b));
    let every = of_a
        .iter()
        .flat_map(|x| of_b.iter().map(move |y| (x, y)))
        .filter(|&(&(f, x), &(g, y))| x.overlaps(&y) && keep(f, g))
        .map(|(x, y)| (x.0, y.0))
        .collect();
    let whole = |of: &[(FaceKey, Aabb)]| of.iter().map(|x| x.1).reduce(|h, x| h.hull(&x));
    let meet = whole(&of_a)
        .zip(whole(&of_b))
        .is_some_and(|(x, y)| x.overlaps(&y));
    let region = hull(a).zip(hull(b)).filter(|_| meet).map(|(x, y)| {
        // cover-reader: two-sided — the reference region, of the covers whole
        let region = crate::cover::meet_within(&x, &y, crate::boxes::sweep_pad_width(band));
        format!("{region:?}")
    });
    let (a, b) = (Indexed::fresh(a, band), Indexed::fresh(b, band));
    let (a, b) = (a.boxes(), b.boxes());
    const PAIRS: geom_core::k_stats::SearchSite =
        geom_core::k_stats::SearchSite::new("test_pairs", "a test's face pairs whose boxes meet");
    let held = a.faces.meeting_pairs(PAIRS, &b.faces, keep);
    let held = held.into_iter().map(|(_, pair)| pair).collect();
    let held_region = a.region(b, band).map(|r| format!("{r:?}"));
    ((every, region), (held, held_region))
}

/// [`FaceBoxes::holding`]'s query.
const FACES_AT_A_POINT: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "solid_faces_at_a_point",
    "the faces whose boxes hold a point asked of a solid",
);
/// [`Near::rings_at`]'s query.
const RINGS_AT_A_POINT: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "face_rings_at_a_point",
    "the rings of a face whose boxes hold a point asked of it",
);
/// [`FaceBoxes::along`]'s query.
const FACES_ON_A_RAY: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "solid_faces_on_a_ray",
    "the faces whose boxes a ray cast at a solid meets",
);

/// The reading of a body's faces' boxes at a band ([`BodyBoxes::of`]).
type ReadFaces<T> = fn(&Body<T>, Band) -> (BodyBoxes<T>, FinishReads<T>);

/// **How a scalar's values enter a box query**: the brackets of a body's
/// faces, of a point and of a ray, each read into `f64` boxes that prune
/// and stop there.
///
/// The bracket bound is stated where the reads are taken, at
/// [`BoxReads::held`], and the reads travel as a value from there. The
/// doors that ask through them ([`crate::point_in_solid_faces`],
/// [`crate::side_reader::side_at_infinity`]) serve validation, the
/// census, the draft and the clearance as well, whose selections hold no
/// boxes: a bound on the doors would put a bracket bound on every one of
/// those callers, none of which reads a bracket.
#[derive(Debug)]
pub(crate) struct BoxReads<T: Real> {
    faces: ReadFaces<T>,
    rings: fn(&Body<T>, FaceKey, Band) -> RingBoxes,
    point: fn(Point3<T>) -> Aabb,
    ray: fn(&geom::Ray<T>) -> Beam,
}

impl<T: Real> Clone for BoxReads<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Real> Copy for BoxReads<T> {}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: a body's faces and rings, a
// point and a ray, each read into an f64 box or beam that prunes, and stop
impl<T: geom_brep::ScalarLanes + Bounds> BoxReads<T> {
    /// This scalar's reads.
    pub(crate) fn held() -> Self {
        Self {
            faces: BodyBoxes::<T>::of,
            rings: RingBoxes::of::<T>,
            point: |p| Aabb::from_points([p]).unwrap_or_else(Aabb::poison),
            ray: |r| Beam::of(r.line().origin, r.line().dir.get(), r.start()),
        }
    }
}

/// **A finished body's face boxes, made when its finish or a search first
/// asks for them** and shared by every clone of the body. A body edited or moved
/// starts with none: the holder is the finished body's, and neither is
/// that body.
///
/// The reading is kept with what it decided
/// ([`geom_core::k_stats::replay_or_derive`]), so an operation's record
/// does not say whether an earlier one had asked.
#[derive(Clone, Debug)]
// kept-result: charged — by the record beside the boxes, which a read replays
pub struct HeldBoxes<T: Real>(Arc<OnceLock<(Arc<BodyBoxes<T>>, geom_core::k_stats::Replayable)>>);

impl<T: Real> Default for HeldBoxes<T> {
    fn default() -> Self {
        Self(Arc::default())
    }
}

/// One reading of a body's boxes, with what its finish alone reads beside
/// them. **Its text is the boxes'**, which a kept reading is compared with a
/// later one by: the finished body does not hold the rest. It leaves out the
/// rings' boxes, which are made as they are asked for, so one reading may
/// hold more of them.
struct Read<T: Real>(Arc<BodyBoxes<T>>, FinishReads<T>);

impl<T: Real> Read<T> {
    fn of(faces: ReadFaces<T>, body: &Body<T>, band: Band) -> Self {
        let (boxes, reads) = faces(body, band);
        Self(Arc::new(boxes), reads)
    }
}

impl<T: Real> core::fmt::Debug for Read<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Held(&self.0).fmt(f)
    }
}

/// The boxes of a [`Read`], kept, with its text.
struct Held<'b, T: Real>(&'b Arc<BodyBoxes<T>>);

impl<T: Real> core::fmt::Debug for Held<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let BodyBoxes {
            faces:
                FaceBoxes {
                    faces,
                    boxes,
                    // Built of the boxes.
                    tree: _,
                    band,
                    ringed: _,
                },
            covers,
            extent,
            reach,
        } = &**self.0;
        write!(
            f,
            "{faces:?} {boxes:?} {band:?} {covers:?} {extent:?} {reach:?}"
        )
    }
}

impl<T: Real> HeldBoxes<T> {
    /// `body`'s boxes at `band`. A reading at another band is not kept.
    fn get(&self, body: &Body<T>, band: Band, reads: BoxReads<T>) -> Arc<BodyBoxes<T>> {
        let held = self
            .0
            .get()
            .filter(|(boxes, _)| boxes.faces.band == band)
            .map(|(boxes, record)| (Held(boxes), record));
        match replay_or_derive(held, || Read::of(reads.faces, body, band)) {
            Got::Held(Held(boxes)) => Arc::clone(boxes),
            Got::Derived(Read(boxes, _), record) => {
                let _ = self.0.set((Arc::clone(&boxes), record));
                boxes
            }
        }
    }
}

/// **The boxes a finish makes of the body it is finishing**, for its own
/// questions and for the finished body to hold ([`Finishing::into_boxes`]):
/// made when a check first asks, on a body whose structure has passed.
///
/// A finish's checks run in a check scope, and a record taken there does
/// not stand for a reading an operation takes as a choice
/// ([`geom_core::k_stats::Replayable::here`]), so the boxes are read as
/// the finish's caller reads. The verdicts and marks of that reading are off
/// the finish's record (ledger row F94), and whoever decides by a cover logs
/// them for itself, replayed: the session box ([`Finishing::world`]), check
/// 12 ([`Finishing::ball`]), and the operation that asks the finished body
/// for its boxes. Check 7 decides nothing by them, and what they left
/// undecided stands where it reads them ([`Finishing::boxes`]), as it does
/// where a query reads the covers itself.
///
/// [`Indexed`] is the other holder of a body's boxes: an operand's, whose
/// making is on the operation's record like any reading of it. A selection
/// queries through one of the two (`SelectionBoxes`).
pub(crate) struct Finishing<'f, T: Real> {
    body: &'f Body<T>,
    reads: BoxReads<T>,
    caller: geom_core::k_stats::Spawner,
    made: geom_core::work::OnceShared<Made<T>>,
}

/// The boxes a finish made ([`Finishing`]).
#[derive(Debug)]
struct Made<T: Real> {
    boxes: Arc<BodyBoxes<T>>,
    /// What the finish reads beside them, which goes with it.
    reads: FinishReads<T>,
    /// What making them decided.
    record: Replayable,
    /// What of it was left undecided.
    undecided: Option<geom_core::k_stats::Undecided>,
}

impl<T: Real> core::fmt::Debug for Finishing<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            body: _,
            reads: _,
            caller: _,
            made,
        } = self;
        f.debug_tuple("Finishing").field(made).finish()
    }
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: takes the box reads and reads no
// bracket of its own
impl<'f, T: geom_brep::ScalarLanes + Bounds> Finishing<'f, T> {
    /// `body`'s boxes, read in the scope this is made in.
    pub(crate) fn of(body: &'f Body<T>) -> Self {
        Self {
            body,
            reads: BoxReads::held(),
            caller: geom_core::k_stats::Spawner::here(),
            made: geom_core::work::OnceShared::new(),
        }
    }
}

impl<T: Real> Finishing<'_, T> {
    /// The body being finished.
    pub(crate) fn body(&self) -> &Body<T> {
        self.body
    }

    /// **What the body holds once it is finished**: the boxes made of it,
    /// or none where no check asked.
    pub(crate) fn into_boxes(self) -> HeldBoxes<T> {
        let held = self.made.into_inner().map(|made| (made.boxes, made.record));
        HeldBoxes(Arc::new(held.map_or_else(OnceLock::new, OnceLock::from)))
    }

    /// The boxes, made where nothing has asked for them yet.
    ///
    /// # Panics
    ///
    /// Where asked at two bands: a finish reads its body at the run's one.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F94): a check that decides by a cover logs what reading it decided, replayed (`world`, `ball`), and so does the operation that reads the boxes off the finished body; what their making left undecided stands where check 7 sizes a ray by them (`boxes`)"
    )]
    fn made(&self, band: Band) -> &Made<T> {
        use geom_core::k_stats::{undecided_in, unlogged};
        let made = self.made.get_or_init(|| {
            let read = || derived(|| Read::of(self.reads.faces, self.body, band));
            let ((Read(boxes, reads), record), undecided) =
                self.caller.run(|| unlogged("F94", || undecided_in(read)));
            Made {
                boxes,
                reads,
                record,
                undecided,
            }
        });
        assert!(
            made.boxes.faces.band == band,
            "a finish asked for its boxes at two bands"
        );
        made
    }

    /// The body's boxes at `band`, for a reader that decides nothing by
    /// them.
    pub(crate) fn boxes(&self, band: Band) -> &BodyBoxes<T> {
        let made = self.made(band);
        // The reading that made them may have been set aside, and its
        // escalations with it.
        if let Some(undecided) = &made.undecided {
            undecided.stand();
        }
        &made.boxes
    }

    /// **The world box holding every face's cover**, for a reader that
    /// decides by it: what reading the covers decided is left on its log.
    /// `None` where a face has no cover.
    pub(crate) fn world(&self, band: Band) -> Option<WorldBox<T>> {
        let made = self.made(band);
        let held = (Held(&made.boxes), &made.record);
        match replay_or_derive(Some(held), || Read::of(self.reads.faces, self.body, band)) {
            Got::Held(_) => made.reads.world,
            Got::Derived(Read(_, reads), _) => reads.world,
        }
    }

    /// **`face`'s ball** ([`crate::face_balls::face_ball`]), what reading its
    /// cover decided left on the log of the reader, which decides by it.
    ///
    /// # Panics
    ///
    /// On a face the body does not hold.
    pub(crate) fn ball(&self, face: FaceKey, band: Band) -> Option<ExtentBall<T>>
    where
        T: geom_brep::ScalarLanes,
    {
        let Made { boxes, reads, .. } = self.made(band);
        let at = boxes.faces.at(face);
        let held = (&boxes.covers[at], &reads.records[at]);
        // cover-reader: two-sided — the face's ball, which `face_balls::face_ball` states
        let derive = || crate::cover::face_cover(self.body, face, band);
        let extent = match replay_or_derive(Some(held), derive) {
            Got::Held(_) => reads.extents[at],
            Got::Derived(cover, _) => cover.ok().map(|cover| cover.extent()),
        };
        ExtentBall::of_extent(extent?).readable()
    }
}

/// **A body as a check reads it**: with the boxes of the finish that is
/// finishing it, where one is. The two are one value, so no check reads one
/// body's faces by another's boxes; an edited copy of the body is another
/// body, and has none.
#[derive(Debug)]
pub(crate) struct Subject<'b, T: Real> {
    body: &'b Body<T>,
    finishing: Option<&'b Finishing<'b, T>>,
}

impl<T: Real> Clone for Subject<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Real> Copy for Subject<'_, T> {}

/// The body alone: each check reads the covers it asks.
impl<'b, T: Real> From<&'b Body<T>> for Subject<'b, T> {
    fn from(body: &'b Body<T>) -> Self {
        Self {
            body,
            finishing: None,
        }
    }
}

/// The body being finished.
impl<'b, T: Real> From<&'b Finishing<'b, T>> for Subject<'b, T> {
    fn from(finishing: &'b Finishing<'b, T>) -> Self {
        Self {
            body: finishing.body,
            finishing: Some(finishing),
        }
    }
}

impl<'b, T: Real> Subject<'b, T> {
    /// The body.
    pub(crate) fn body(self) -> &'b Body<T> {
        self.body
    }

    /// Its finish's boxes, where it is being finished.
    pub(crate) fn finishing(self) -> Option<&'b Finishing<'b, T>> {
        self.finishing
    }
}

/// **A selection's face boxes with how a query enters them**
/// ([`crate::SolidFaces`]'s `near`).
#[derive(Clone, Debug)]
pub(crate) struct Near<T: Real> {
    boxes: Arc<BodyBoxes<T>>,
    reads: BoxReads<T>,
}

impl<T: Real> Near<T> {
    /// The boxes.
    pub(crate) fn boxes(&self) -> &BodyBoxes<T> {
        &self.boxes
    }

    /// The faces that can hold `q`, or hold it in band
    /// ([`FaceBoxes::holding`]).
    pub(crate) fn holding(&self, q: Point3<T>) -> Vec<FaceKey> {
        self.boxes.faces.holding(&(self.reads.point)(q))
    }

    /// **The rings of planar `face`, a face of `body`, that can hold `p`
    /// or pass in band of it** ([`RingBoxes`]), as indices into
    /// [`crate::entity::Face::rings`]; `None` where the face has too few
    /// to ask. Building a face's ring boxes decides nothing.
    pub(crate) fn rings_at(
        &self,
        body: &Body<T>,
        face: FaceKey,
        p: Point3<T>,
    ) -> Option<Vec<usize>> {
        let ringed = &self.boxes.faces.ringed;
        let at = ringed.binary_search_by_key(&face, |&(f, _)| f).ok()?;
        let rings = ringed[at]
            .1
            .get_or_init(|| (self.reads.rings)(body, face, self.boxes.faces.band));
        Some(
            rings
                .0
                .overlapping(RINGS_AT_A_POINT, &(self.reads.point)(p)),
        )
    }

    /// The faces `ray` can meet, or pass in band ([`FaceBoxes::along`]).
    pub(crate) fn along(&self, ray: &geom::Ray<T>) -> Vec<FaceKey> {
        self.boxes.faces.along(&(self.reads.ray)(ray))
    }
}

/// **An operand as an operation reads it**: its body, that body's face
/// boxes, and its solids selected for point queries, each read once an
/// operation, when first asked. It derefs to the body.
#[derive(Debug)]
pub(crate) struct Indexed<'a, T: Real> {
    body: &'a Body<T>,
    band: Band,
    held: HeldBoxes<T>,
    /// The side at infinity, where a finish has shown it.
    role: Option<crate::props::ShellRole>,
    reads: BoxReads<T>,
    boxes: geom_core::work::OnceShared<Arc<BodyBoxes<T>>>,
    material: geom_core::work::OnceShared<Result<BodyMaterial<'a, T>, PointInSolidError>>,
}

impl<T: Real> core::ops::Deref for Indexed<'_, T> {
    type Target = Body<T>;
    fn deref(&self) -> &Body<T> {
        self.body
    }
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: the operand's constructors,
// which take the box reads and read no bracket of their own
impl<'a, T: geom_brep::ScalarLanes + Bounds> Indexed<'a, T> {
    /// `body`, whose boxes no one holds yet.
    pub(crate) fn fresh(body: &'a Body<T>, band: Band) -> Self {
        Self::with(body, HeldBoxes::default(), None, band)
    }

    /// The finished `body`, with the boxes it holds. Its finish refused
    /// every solid that holds infinity (check 7,
    /// [`crate::ValidationError::NegativeVolume`]), so its side at
    /// infinity is outside, and no query reads it again.
    pub(crate) fn finished(body: &'a T::Finished, band: Band) -> Self
    where
        T: crate::props::AtRestPolicy,
    {
        use crate::FinishedBody;
        let held = body.held_boxes(crate::KernelOnly(())).clone();
        Self::with(body, held, Some(crate::props::ShellRole::Outer), band)
    }

    fn with(
        body: &'a Body<T>,
        held: HeldBoxes<T>,
        role: Option<crate::props::ShellRole>,
        band: Band,
    ) -> Self {
        Self {
            body,
            band,
            held,
            role,
            reads: BoxReads::held(),
            boxes: geom_core::work::OnceShared::new(),
            material: geom_core::work::OnceShared::new(),
        }
    }
}

impl<'a, T: geom_brep::ScalarLanes> Indexed<'a, T> {
    /// The body.
    pub(crate) fn body(&self) -> &'a Body<T> {
        self.body
    }

    /// Its face boxes.
    pub(crate) fn boxes(&self) -> &Arc<BodyBoxes<T>> {
        self.boxes
            .get_or_init(|| self.held.get(self.body, self.band, self.reads))
    }

    /// Its face boxes with how a query enters them.
    pub(crate) fn near(&self) -> Near<T> {
        Near {
            boxes: Arc::clone(self.boxes()),
            reads: self.reads,
        }
    }

    /// Its material, each solid selected for point queries that read what
    /// is near ([`BodyMaterial::near`]).
    ///
    /// # Errors
    ///
    /// [`PointInSolidError::CorruptFace`] for a face whose chart does not
    /// group.
    pub(crate) fn material(&self) -> Result<&BodyMaterial<'a, T>, PointInSolidError> {
        self.material
            .get_or_init(|| Ok(BodyMaterial::as_given(self.body)?.near(self.near(), self.role)))
            .as_ref()
            .map_err(Clone::clone)
    }

    /// Its one solid's faces, as [`Self::material`] selects them: a row's
    /// fixture.
    #[cfg(test)]
    pub(crate) fn faces(&self) -> Result<&crate::SolidFaces<'a, T>, PointInSolidError> {
        self.material().map(|material| {
            let mut solids = material.solids();
            match (solids.next(), solids.next()) {
                (Some((_, one)), None) => one,
                _ => unreachable!("the fixture holds one solid"),
            }
        })
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    const SITE: geom_core::k_stats::SearchSite =
        geom_core::k_stats::SearchSite::new("face_boxes_test", "the test's query");
    use geom_core::Tol;

    /// **What a finish's boxes left undecided is on the record of every
    /// reading of them**, the first set aside or not, and their verdicts on
    /// none (ledger row F94).
    #[test]
    fn a_finishs_boxes_leave_their_escalations_and_no_verdict() {
        use geom_core::k_stats::Bracket;
        fn undecided(body: &Body<f64>, band: Band) -> (BodyBoxes<f64>, FinishReads<f64>) {
            let read = |x: f64| {
                let margin = geom_core::Margin::of(x);
                geom_core::k_stats::decide(crate::census::CensusRead::EdgeFace, margin, band)
            };
            assert!(read(0.5 * (band.zero() + band.escalate())).is_err());
            assert!(read(1.0).is_ok());
            BodyBoxes::of(body, band)
        }
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let body: Body<f64> = crate::test_support::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let mut finishing = Finishing::of(&body);
        finishing.reads.faces = undecided;
        for _ in 0..2 {
            let scope = Bracket::open();
            let _ = finishing.boxes(band);
            let left = scope.finish();
            assert_eq!((left.verdicts.len(), left.escalations.len()), (0, 1));
            assert_eq!(left.marks.len(), 0);
        }
    }

    /// **A face with no cover is searched as a scan of every pair does**,
    /// against a body near or far, one with such a face too, and one with
    /// no face. Nothing holds its body, so the region is the other's alone,
    /// and the reach names the face.
    #[test]
    fn a_face_with_no_cover_is_searched_with_every_face() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let brick = |x: f64| -> Body<f64> {
            crate::test_support::brick((x, x + 1.0), (0.0, 1.0), (0.0, 1.0), tol)
        };
        let mut two = brick(0.0);
        crate::graft_disjoint(&mut two, &brick(3.0)).expect("two bricks apart");
        let faces: Vec<FaceKey> = two.faces().map(|(face, _)| face).collect();
        for &face in &faces {
            let mut bad = two.clone();
            let key = bad.proven_face(face).record().surface;
            *bad.surface_mut(key).expect("its surface") = crate::fixtures::poisoned_net(|_| true);
            assert!(crate::cover::face_cover(&bad, face, band).is_err());
            let (boxes, _) = BodyBoxes::of(&bad, band);
            assert_eq!(boxes.reach().err(), Some(face));
            let others = [
                brick(0.5),
                brick(9.0),
                two.clone(),
                bad.clone(),
                Body::new(),
            ];
            for other in &others {
                for (a, b) in [(&bad, other), (other, &bad)] {
                    let (every, held) = searched_both_ways(a, b, |_, _| true, band);
                    assert_eq!(held, every, "{face:?}");
                }
            }
        }
    }

    /// A query near one face of a brick meets that face and the four
    /// that share its edges, never the face opposite; a poison query
    /// prunes nothing.
    #[test]
    fn a_query_meets_the_faces_whose_boxes_it_meets_and_poison_meets_all() {
        let tol = Tol::witness();
        let body: Body<f64> = crate::test_support::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let band = Band::linear(tol).expect("the witness band");
        let boxes = FaceBoxes::of(&body, band);
        let near_top = boxes.meeting(SITE, [0.4, 0.4, 0.9], [0.6, 0.6, 1.1]);
        assert_eq!(
            near_top.len(),
            1,
            "only the top face reaches the top's middle"
        );
        let top_edge = boxes.meeting(SITE, [0.4, -0.1, 0.9], [0.6, 0.1, 1.1]);
        assert_eq!(
            top_edge.len(),
            2,
            "the top and the front meet along their edge"
        );
        let all = boxes.meeting(SITE, [f64::NAN; 3], [f64::NAN; 3]);
        assert_eq!(all.len(), 6, "a poison query prunes nothing");
    }

    /// **The world box a finish holds is the least one about every face's**,
    /// read here again of each, and none where a face has no cover. *Breaks
    /// if* a face is left out of it.
    #[test]
    fn a_finishs_world_box_is_the_least_about_every_face() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let mut two: Body<f64> =
            crate::test_support::brick((0.0, 1.0), (2.0, 3.0), (-1.0, 1.0), tol);
        let far = crate::test_support::brick((3.0, 5.0), (0.0, 1.0), (0.0, 4.0), tol);
        crate::graft_disjoint(&mut two, &far).expect("two bricks apart");
        let ends: Vec<_> = (two.faces())
            // cover-reader: examines — each face's box, for the test's own hull
            .map(|(face, _)| crate::cover::face_cover(&two, face, band))
            .map(|cover| cover.expect("a plane face's cover").box_in(&BoxAxes::World))
            .collect();
        let of = |at: fn(Point3<f64>) -> f64| {
            let low = ends.iter().map(|b| at(b.0)).fold(f64::INFINITY, f64::min);
            let high = ends.iter().map(|b| at(b.1));
            (low, high.fold(f64::NEG_INFINITY, f64::max))
        };
        let (lo, hi) = Finishing::of(&two).world(band).expect("a world box");
        assert_eq!(
            [(lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z)],
            [of(|p| p.x), of(|p| p.y), of(|p| p.z)]
        );
    }

    /// **A finish makes the boxes** its checks read, a solid's or two
    /// solids' together, and the first operation on the body finds them
    /// made.
    #[test]
    fn a_finish_hands_its_boxes_to_the_next_operation() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let brick = |x: f64| -> Body<f64> {
            crate::test_support::brick((x, x + 1.0), (0.0, 1.0), (0.0, 1.0), tol)
        };
        let mut two = brick(0.0);
        crate::graft_disjoint(&mut two, &brick(3.0)).expect("two bricks apart");
        for body in [brick(0.0), two] {
            let (body, log) = geom_core::k_stats::detached(|| {
                crate::finish(crate::Built::of(body), tol).expect("the body finishes")
            });
            assert!(
                log.recorded()
                    .verdicts
                    .iter()
                    .all(|v| v.role == geom_core::k_stats::Role::Check)
            );
            let held = body.held_boxes();
            let (made, _) = held.0.get().expect("the session box asked for them");
            assert!(Arc::ptr_eq(
                made,
                Indexed::<f64>::finished(&body, band).boxes()
            ));
        }
    }

    /// **A finished body's boxes are read once**, for every operation on it
    /// and on its clones; a moved image reads its own.
    #[test]
    fn a_finished_bodys_boxes_are_made_once() {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let body: Body<f64> = crate::test_support::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let body = crate::finish(crate::Built::of(body), tol).expect("a brick finishes");
        let boxes = |of: &crate::AtRestBody<f64>| Arc::clone(Indexed::finished(of, band).boxes());
        let first = boxes(&body);
        assert!(Arc::ptr_eq(&first, &boxes(&body)));
        assert!(Arc::ptr_eq(&first, &boxes(&body.clone())));
        let moved = crate::FinishedBody::moved(
            &body,
            &geom_core::RigidMotion::translation(geom_core::Vec3::new(5.0, 0.0, 0.0))
                .expect("a finite shift"),
            tol,
        )
        .expect("the brick moves");
        let least_x = |boxes: &BodyBoxes<f64>| {
            let reach = boxes.reach().expect("every face has a cover");
            reach.box_in(&BoxAxes::World).0.x
        };
        assert!((least_x(&first)).abs() < 1e-9);
        assert!((least_x(&boxes(&moved)) - 5.0).abs() < 1e-9);
    }

    /// **A dual's boxes are its own body's too**: its moved image reads its
    /// own.
    #[test]
    fn a_moved_dual_reads_its_own_boxes() {
        use geom_core::Dual64;
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let body = crate::test_support::brick::<Dual64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let body = crate::finish(crate::Built::of(body), tol).expect("a brick finishes");
        let least_x = |of: &<Dual64 as crate::AtRestPolicy>::Finished| {
            let indexed = Indexed::<Dual64>::finished(of, band);
            indexed
                .boxes()
                .faces()
                .boxes
                .iter()
                .fold(f64::INFINITY, |x, b| x.min(b.min_x))
        };
        // A box is padded by the band, which reaches 1e-6; the shift is 5.
        let near = 1e-3;
        assert!(least_x(&body).abs() < near);
        let shift = geom_core::Vec3::new(5.0, 0.0, 0.0).map(Dual64::from_f64);
        let motion = geom_core::RigidMotion::translation(shift).expect("a finite shift");
        let moved = crate::FinishedBody::moved(&body, &motion, tol).expect("the brick moves");
        assert!((least_x(&moved) - 5.0).abs() < near);
    }

    /// **Boxes are the band's they were padded at**: asked at a wider band,
    /// a body that holds a narrower one's reads its faces again.
    #[test]
    fn boxes_are_read_at_the_band_asked() {
        let tol = Tol::witness();
        let bands =
            [tol.eps(), 100.0 * tol.eps()].map(|eps| Band::linear_at(tol, eps).expect("a band"));
        let body: Body<f64> = crate::test_support::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let body = crate::finish(crate::Built::of(body), tol).expect("a brick finishes");
        let [narrow, wide] =
            bands.map(|band| Arc::clone(Indexed::<f64>::finished(&body, band).boxes()));
        let fresh = Indexed::fresh(&body, bands[1]);
        assert!(
            narrow.faces.boxes[0] != fresh.boxes().faces.boxes[0],
            "the premise"
        );
        assert_eq!(wide.faces.boxes, fresh.boxes().faces.boxes);
    }
}
