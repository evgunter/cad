//! **Certified separation** (GROUP-BOOLEAN-DESIGN, ratified A′): prove
//! that two solids cannot touch — or refuse honestly.
//!
//! Two doors, one box rule. [`Separation`] takes ONE prototype body and
//! N rigid placements of it and proves that no two placed copies can
//! touch, BEFORE a graft, in the prototype's frame. [`SolidSeparation`]
//! takes one body and proves that two of its solids cannot touch,
//! AFTER one, in the body's own frame. Both discharge the same
//! obligation for a different caller, and the second door's own header
//! says why it exists. Beside them, [`SolidOwners`] says which solid of
//! a body each face and vertex belongs to — a read of structure with no
//! box rule, for a caller holding entity-keyed records that it needs to
//! ask about at solid granularity.
//!
//! The recipe layer's union of one family (D10 `[repetition]`) reads N
//! rigid copies of one prototype, and the n-ary door
//! ([`crate::nary_boolean_apart`]) grafts the pairs this module
//! certifies apart without judging them, through the disjoint-graft door
//! ([`crate::graft_disjoint_all_keyed`]). That door asserts nothing about
//! its operands (its module docs spell out the gap: overlapping solids
//! pass the at-rest validator undetected, #382), so the caller must
//! establish disjointness. This module is that establishment, and it is
//! stronger than the graft's DECLARED-disjoint boundary: nothing is taken
//! on the author's word.
//!
//! # What is proved, and what is not
//!
//! The certificate is **sufficient, not necessary**. Both doors prove the
//! same thing of a pair (two placed copies, or two solids of one body):
//! **their materials are disjoint**, in two parts.
//!
//! 1. **The boundaries are apart.** Every face of the prototype gets a
//!    conservative axis-aligned box (the boolean sweep's own
//!    [`crate::boxes::face_box`], padded). Each face of one side is
//!    apart from each face of the other: either its box misses the
//!    other's box, or, behind a box overlap, the one face-pair reading
//!    parts the two faces ([`crate::census::faces_stand_apart`]: a gap along a
//!    direction that turns with the pair, the last of them read off the two
//!    faces' own supports, or in depth about an axis or centre either face
//!    proposes). Boxes are supersets of what they
//!    enclose, an affine image of a superset is a superset of the affine
//!    image, and each gap is read off covers that hold their faces, so
//!    either proves the two faces' loci disjoint.
//! 2. **Neither side lies in the other's material.** One boundary point
//!    of each shell of each side is decided `Out` of the other side's
//!    material ([`crate::point_in_solid_faces`]). With the boundaries
//!    disjoint, each shell lies wholly in or wholly out of the other
//!    side (it is connected and misses that side's boundary).
//!    Connectedness is what [`crate::validate`](mod@crate::validate) enforces at rest
//!    (`ShellDisconnected`); both doors take a bare body, so each checks
//!    every shell's connectedness itself when it is built
//!    (`validate::shell_connected`, one walk of the shell's faces), and
//!    a shell that is not one component certifies nothing. So the
//!    intersection of the two materials has no boundary point, and,
//!    being compact, is empty. A point on the boundary, a point in the
//!    material, or a placement the door refuses denies; it never
//!    certifies. Part 1 alone proves nothing of the materials: a rod in a
//!    tube's wall and a ball inside a cube have boundaries apart and
//!    materials nested.
//!
//! A pair whose hulls miss is certified on the hulls alone, since each
//! side's material lies in its boundary's hull. That world-box step
//! still certifies first, so a pair certifies at every pose where its
//! boxes happen to clear. Past it, every reading is of the pair's own
//! geometry: whether a pair certifies there does not depend on how the
//! copies are turned against each other or in the world (D10
//! `[placement.frame]`).
//!
//! **That premise is the box module's contract, and it holds on every
//! scalar**: the per-kind extents range over a bracketed description
//! rather than sampling one endpoint of it. This door is the one where
//! a box-level non-overlap is a GRANT rather than a prune, so it is
//! the door that would pay for any gap, and the sentence above may be
//! read as unconditional.
//!
//! **The other direction costs this door too, and costs it more
//! often.** A box that is too BIG cannot make a wrong certificate —
//! it can only withhold one — but withholding is this door's whole
//! output. What remains is the looseness the RULES themselves state —
//! a whole ball for a sphere face outside the chart-rectangle class, a
//! full turn for an arc — not slack in the code: each arm claims
//! exactly its construction, which the `boxes` module's ceiling rows
//! pin.
//!
//! **This door needs no surface-kind gate of its own.** It shares the one
//! reading of a face, [`crate::cover::face_cover`]; what differs is only what a
//! POISON box MEANS at each door, and that difference is what lets the
//! rule be shared. In the sweep, poison prunes nothing, so an unboxable
//! face reaches the exact predicates. Here, poison overlaps everything, so
//! an unboxable face makes every pair carrying it refuse typed and the
//! prototype is never certified. Both readings are the same box's
//! fail-loud direction, so this module does not care WHICH kinds are
//! boxable — only that an unboxable one is never silently claimed, which
//! the rule guarantees.
//!
//! # This door GRANTS, and it admits a `Dual` (D1, 2026-08-19)
//!
//! `Separation::of`, [`Separation::apart`] and `image` are
//! `T: Decide + Bounds` with **no** `geom_core::CertifiedEnclosure`, so
//! since the D1 ruling they are instantiable at `Dual64` and at
//! `Dual<Interval>`. Worth saying plainly because the direction is easy
//! to get backwards: box NON-overlap here is a **grant**, not a refusal —
//! a pair [`Separation::apart`] lists IS the certificate, and `crate::graft_disjoint_all_keyed`
//! re-checks nothing (#382), so this module is the whole establishment of
//! disjointness.
//!
//! What makes the dual instantiation sound is **delegation**, not the
//! refusal direction: every endpoint a `Dual<T>` box carries is its value
//! channel's, and the value channel of a `Dual<T>` build IS the plain-`T`
//! build bit-identically (D9). So a dual run's certificate is exactly the
//! base scalar's — the `f64` run's at `Dual<f64>`, the `Interval` run's
//! at `Dual<Interval>` — and there is no reading under which a dual gets
//! a certificate its base scalar would not. Whether this door should
//! nonetheless take `CertifiedEnclosure` is a **#643-completeness**
//! question (it grants, and the grant is believed), left open rather than
//! answered in passing; see `geom-core/src/real.rs`'s `Bounds` scope rule.
//!
//! The converse does not hold: two genuinely disjoint copies no reading
//! parts are REFUSED, not accepted. That is the fail-loud reading
//! of the design's "identical objects make non-overlap easier" — a refusal
//! that names the pair, refinable later by a sharper predicate, never a
//! silent maybe.
//!
//! # Why the prototype's tree, built once
//!
//! Every placement is the SAME body under a different rigid map, so there
//! is exactly one set of boxes to build and exactly one tree over them.
//! A pair `(i, j)` is tested in the prototype's OWN frame by mapping
//! placement `j`'s boxes back through `M_i⁻¹ ∘ M_j` and querying that one
//! tree — build once, `O(F log F)` per pair that survives the hull
//! prefilter, and most pairs do not survive it. A face pair whose boxes
//! meet is read on the prototype and on its copy moved through that
//! same motion (`transform_rigid`), built once per placement pair that
//! needs it: the reading between two copies goes through their relative
//! motion, as `[placement.frame]` has it.
//!
//! # Conservatism under both scalars
//!
//! Map coefficients enter as `[lo(), hi()]` brackets (the allowlisted
//! [`geom_core::Bounds`] spatial-index seam, ratified 2026-07-29 — same
//! standing as the C10 tree this module queries), so the Interval lane's
//! enclosure widens the image box rather than narrowing it, and the image
//! is evaluated at `Interval`, whose enclosure holds its own rounding.
//! Both are conservative in the SAME direction as the face pad: they can
//! only make a certificate harder to obtain, never wrongly grant one. A
//! poisoned (NaN) coordinate produces a poison box, which overlaps
//! everything, so poison refuses — it never certifies.

use bvh::{Aabb, Bvh};
use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::k_stats::{SearchSite, mark_search, screen_candidate};
use geom_core::{Band, Bounds, Decide, Interval, Point3, RigidMotion, Tol};

use crate::body::Body;
use crate::boolean::BooleanError;
use crate::boxes::{cover_box, sweep_pad};
use crate::census::{face_own_error, faces_stand_apart};
use crate::cover::face_cover;
use crate::entity::{FaceKey, ShellKey, SolidKey};
use crate::kept_reading::Kept;
use crate::live::BoundaryMember;
use crate::props::AtRestPolicy;
use crate::separating::every;
use crate::solid_contain::{
    BodyMaterial, PointInSolidError, SolidContainment, SolidFaces, point_in_solid_faces,
};

/// [`Separation::apart`]'s search.
const PLACED_COPIES: SearchSite = SearchSite::new(
    "separation_placed_copies",
    "the placed copies that may meet another",
);
/// [`SolidSeparation::certify`]'s search, of its one pair.
const SOLID_PAIR: SearchSite =
    SearchSite::new("separation_solid_pair", "the solids that may meet another");
/// [`Separation`]'s query, a placed instance's faces against another's.
const PLACED_FACES: SearchSite = SearchSite::new(
    "separation_placed_faces",
    "the prototype faces whose boxes meet another placement's face box",
);
/// [`SolidSeparation::certify`]'s query.
const SOLID_FACES: SearchSite = SearchSite::new(
    "separation_solid_faces",
    "the other solid's faces whose boxes meet a face's",
);
/// [`SolidSeparation::part_no_deeper`]'s query, for the directions it proposes.
const TOUCHING_FACES: geom_core::k_stats::QuerySite = geom_core::k_stats::QuerySite::new(
    "separation_touching_faces",
    "the other solid's faces whose carriers may touch a face's",
);

/// One boundary point of each of `shells`: the first vertex of the first
/// of its faces that has one. `None` where a shell has none, or is not
/// one component across its edges ([`crate::validate::shell_connected`]),
/// which the caller reads as "may meet": the containment argument holds
/// a shell's one point for the whole shell (module docs).
fn shell_points<T: Decide>(
    body: &Body<T>,
    shells: impl IntoIterator<Item = ShellKey>,
) -> Option<Vec<Point3<T>>> {
    shells
        .into_iter()
        .map(|shell| {
            if !crate::validate::shell_connected(body, shell) {
                return None;
            }
            body.get_shell(shell)?.faces.iter().find_map(|&f| {
                body.proven_face(f)
                    .boundary()
                    .next()
                    .map(|member| match member {
                        BoundaryMember::Isolated { point, .. } => point,
                        BoundaryMember::Edge { edge, .. } => crate::cover::edge_end_point(
                            body,
                            edge.key(),
                            edge.record().he_plus,
                            "he_plus",
                        ),
                    })
            })
        })
        .collect()
}

/// Whether every one of `points` lies definitely outside a material:
/// `outside_hull` holds of it, a box test the
/// caller reads off the hull of that material's boundary boxes (the
/// material lies in the hull of its boundary), or it is placed
/// by `place` and a point on the boundary or in the material answers no.
/// `None` at one that the door refuses.
fn all_out<T: Decide>(
    place: impl Fn(Point3<T>) -> Result<SolidContainment, PointInSolidError>,
    outside_hull: impl Fn(Point3<T>) -> bool,
    points: impl IntoIterator<Item = Point3<T>>,
) -> Option<bool> {
    every(points.into_iter().map(|p| {
        if outside_hull(p) {
            return Some(true);
        }
        Some(place(p).ok()? == SolidContainment::Out)
    }))
}

/// Whether `p`'s box misses `hull`.
// sole-bounds: payload — a point's bracket becomes an f64 `Aabb` through `Aabb::from_points` and is
// tested against the f64 hull of the prototype's padded face boxes; the endpoints stop in that box,
// as the `bvh` constructor's do
fn misses<T: Bounds>(hull: &Aabb, p: Point3<T>) -> bool {
    Aabb::from_points([p]).is_some_and(|at| !hull.overlaps(&at))
}

/// The prototype's separation certificate machinery: its padded face
/// boxes, their hull, and the one tree over them, beside the prototype
/// they were read off.
///
/// Built ONCE per prototype ([`Separation::of`]) and queried per placement
/// pair ([`Separation::apart`]).
#[derive(Debug, Clone)]
pub struct Separation<'b, T: geom_core::Real> {
    /// The prototype, whose faces a pair the boxes do not part is read on.
    proto: &'b Body<T>,
    /// The band the boxes and the face reads take.
    band: Band,
    /// The tolerance the containment read takes.
    tol: Tol,
    /// The prototype's whole material, for the containment read; `None`
    /// where the selection refuses, which no pair certifies past.
    material: Option<BodyMaterial<'b, T>>,
    /// One boundary point of each of the prototype's shells; `None` where
    /// a shell has none.
    points: Option<Vec<Point3<T>>>,
    /// The padded per-face boxes, in the prototype's face-arena order —
    /// the tree's input order, so a query's item index indexes here.
    boxes: Vec<Aabb>,
    /// Each box's face, in `boxes`' order.
    faces: Vec<FaceKey>,
    /// The hull of every box: the whole prototype's conservative box.
    hull: Aabb,
    /// Each face's own box ([`near_pad`]), in `boxes`' order: two copies' that
    /// miss show their faces apart.
    near: Vec<Option<Aabb>>,
    /// The hull of every own box; `None` where a face has none.
    near_hull: Option<Aabb>,
    /// The tree over `boxes`.
    tree: Bvh,
}

// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: Separation::of, apart and may_meet,
// reading the prototype's face boxes through image; none reads a bracket of its own
impl<'b, T: Decide + Bounds + AtRestPolicy> Separation<'b, T> {
    /// Builds the prototype's boxes and tree.
    ///
    /// **PRECONDITION: `proto` passes tier 3's local checks**, on the run's ε, as
    /// [`SolidSeparation::of`] says of its body, with what holds where it does
    /// not.
    ///
    /// # Errors
    ///
    /// [`BooleanError`] — the box builder's own corruption refusals (a
    /// face whose loop is unwalkable is not a body), and
    /// `ClassificationInvariant` when the ambient band is unusable.
    pub fn of(proto: &'b Body<T>, tol: Tol) -> Result<Self, BooleanError> {
        let band = Band::linear(tol).map_err(|_| BooleanError::ClassificationInvariant {
            what: "placement separation: the ambient tolerance band is unusable",
        })?;
        let pad = sweep_pad(band);
        let mut boxes = Vec::new();
        let mut near = Vec::new();
        let mut faces = Vec::new();
        for (f, _) in proto.faces() {
            // cover-reader: refuses — both separation certificates grant on box non-overlap: a loose box withholds a certificate it should have given, never manufactures one
            let cover = face_cover(proto, f, band);
            // cover-reader: refuses — the sweep's box, which the cut's own readings of a hull and the tree take: a loose box withholds a certificate, never manufactures one
            boxes.push(cover_box(&cover, pad));
            // cover-reader: refuses — the face's own box, which certifies where two miss: a loose box withholds a certificate, never manufactures one
            near.push(near_pad(proto, f, band).map(|pad| cover_box(&cover, pad)));
            faces.push(f);
        }
        // A face-less prototype encloses nothing; the hull of nothing is
        // the poison box, which overlaps everything — so a face-less
        // prototype can never be certified, and the caller's own
        // "graft source holds no solid" refusal is what actually fires.
        let hull = boxes
            .iter()
            .copied()
            .reduce(|a, b| a.hull(&b))
            .unwrap_or_else(Aabb::poison);
        let near_hull = hull_of_near(&near);
        let tree = Bvh::build(&boxes);
        let points = shell_points(
            proto,
            proto
                .solids()
                .flat_map(|(_, solid)| solid.shells.iter().copied()),
        );
        Ok(Self {
            proto,
            band,
            tol,
            material: BodyMaterial::of(proto).ok(),
            points,
            boxes,
            faces,
            hull,
            near,
            near_hull,
            tree,
        })
    }

    /// The hull of every padded face box: a conservative box of the
    /// whole body, in its own frame. Two bodies whose hulls do not
    /// [`Aabb::overlaps`] cannot touch, by the box rule the module docs
    /// state; a body with an unboxable face, or with none, has the
    /// poison hull, which overlaps everything.
    pub fn hull(&self) -> Aabb {
        self.hull
    }

    /// **Every pair of `maps`'s placed copies certified apart**, as
    /// ascending `(i, j)`: the pairs no face of one copy can meet any
    /// face of the other's, each on its own, so one pair that cannot be
    /// parted leaves every other pair's certificate standing. A pair
    /// left out is NOT a claim that the copies overlap (module docs:
    /// sufficient, not necessary).
    pub fn apart(&self, maps: &[RigidMotion<T>]) -> Vec<(usize, usize)> {
        let hull = |m| {
            let near = self.near_hull.map(|b| image(&b, m));
            (image(&self.hull, m), near)
        };
        let hulls: Vec<_> = maps.iter().map(hull).collect();
        mark_search(PLACED_COPIES);
        (1..maps.len())
            .flat_map(|j| (0..j).map(move |i| (i, j)))
            .filter(|&(i, j)| {
                screen_candidate(PLACED_COPIES, [j, i], || {
                    let apart = self.copies_apart(&hulls, maps, i, j);
                    (apart, apart == Some(true))
                })
            })
            .collect()
    }

    /// Whether copies `i` and `j` are certified apart: their hulls `hulls`,
    /// each the wide one and its own, do not meet, or every face of `j`, carried into `i`'s frame, whose box
    /// meets a face box of `i` is apart from that face ([`faces_stand_apart`]),
    /// and a point of each shell of either copy is decided outside the
    /// other's material (module docs: boundaries apart is not material
    /// apart). `None` where that was not read: a prototype with no face
    /// boxes, a motion that does not compose or carry the prototype, or a
    /// reading refused.
    fn copies_apart(
        &self,
        hulls: &[(Aabb, Option<Aabb>)],
        maps: &[RigidMotion<T>],
        i: usize,
        j: usize,
    ) -> Option<bool> {
        let ((wide_i, near_i), (wide_j, near_j)) = (hulls[i], hulls[j]);
        if !wide_i.overlaps(&wide_j) || near_miss(near_i, near_j) {
            return Some(true);
        }
        // A prototype with no face boxes has nothing to descend to, and its
        // hull is poison, which overlaps everything.
        if self.boxes.is_empty() {
            return None;
        }
        // The hulls meet, so descend to faces — in the PROTOTYPE's frame,
        // where the one tree lives: carry j's boxes back through
        // `M_i⁻¹ ∘ M_j` and query.
        let rel = relative(&maps[i], &maps[j])?;
        // Copy `j` in `i`'s frame, made only where a box pair meets.
        let moved = Kept::new();
        let faces = self.boxes.iter().zip(&self.faces).enumerate();
        let faces_apart = every(faces.flat_map(|(j, (b, fj))| {
            let hits = self
                .tree
                .searched(PLACED_FACES, &image(b, &rel))
                .into_iter();
            // The tree holds the wider boxes; two faces whose own miss are
            // apart.
            let own = self.near[j].map(|b| image(&b, &rel));
            let hits = hits.filter(move |&k| !near_miss(own, self.near[k]));
            let (moved, rel) = (&moved, &rel);
            hits.map(move |k| {
                screen_candidate(PLACED_FACES, [j, k], || {
                    let moved =
                        moved.get(|| crate::transform::transform_rigid(self.proto, rel).ok());
                    let apart = moved.as_ref().and_then(|moved| {
                        let (x, y) = ((self.proto, self.faces[k]), (moved, *fj));
                        faces_stand_apart(x, y, &[], self.band)
                    });
                    (apart, apart)
                })
            })
        }));
        if faces_apart != Some(true) {
            return faces_apart;
        }
        self.contained_neither(&rel, &maps[j], &maps[i])
    }

    /// With the two copies' boundaries apart, whether neither copy lies in
    /// the other's material: each shell's point of copy `j`, read into
    /// `i`'s frame through `rel`, and of copy `i`, read into `j`'s through
    /// `M_j⁻¹ ∘ M_i`, decided outside the prototype's material. `None` where
    /// one was not read.
    fn contained_neither(
        &self,
        rel: &RigidMotion<T>,
        mj: &RigidMotion<T>,
        mi: &RigidMotion<T>,
    ) -> Option<bool> {
        let (material, points) = (self.material.as_ref()?, self.points.as_ref()?);
        let back = relative(mj, mi)?;
        every([rel, &back].into_iter().map(|m| {
            all_out(
                |p| material.place(p, self.band, self.tol),
                |p| misses(&self.hull, p),
                points.iter().map(|&p| m.transform_point(p)),
            )
        }))
    }
}

/// `M_i⁻¹ ∘ M_j` — placement `j` expressed in placement `i`'s frame
/// ([`RigidMotion::relative`]). `None` where either does not hold a
/// finite motion.
fn relative<T: Decide>(mi: &RigidMotion<T>, mj: &RigidMotion<T>) -> Option<RigidMotion<T>> {
    RigidMotion::relative(Some(mi), Some(mj)).ok().flatten()
}

/// The conservative axis-aligned image of `b` under `m`: a box CONTAINING
/// `m(b)`, hence containing `m(x)` for every `x` the box contained.
///
/// The eight corners are mapped at `Interval`, each coefficient its
/// `[lo, hi]` bracket (the Interval lane widens, never narrows), and the
/// enclosures hulled. Non-finite input yields the poison box, which
/// overlaps everything.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: image, a seam the ledger entry
// enumerates
fn image<T: Decide + Bounds>(b: &Aabb, m: &RigidMotion<T>) -> Aabb {
    let m = m.to_affine();
    let br = |v: T| Interval::from_bounds(certified_lo(v), certified_hi(v));
    // The linear part's columns, bracketed entry by entry.
    let cols = m.linear.cols().map(|c| c.to_array().map(br));
    // Row r of the linear part: column j's r-th component.
    let row = |r: usize| cols.map(|c| c[r]);
    let trans = m.translation.to_array().map(br);
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    let mut certified = true;
    for x in [b.min_x, b.max_x] {
        for y in [b.min_y, b.max_y] {
            for z in [b.min_z, b.max_z] {
                let p = [x, y, z].map(|c| Interval::from_bounds(c, c));
                for r in 0..3 {
                    let a = row(r);
                    let image = (0..3).fold(trans[r], |acc, k| acc + a[k] * p[k]);
                    certified &= image.is_certified();
                    lo[r] = min_bound(lo[r], certified_lo(image));
                    hi[r] = max_bound(hi[r], certified_hi(image));
                }
            }
        }
    }
    if !certified {
        return Aabb::poison();
    }
    if !lo.iter().chain(hi.iter()).all(|v| v.is_finite()) {
        return Aabb::poison();
    }
    Aabb {
        min_x: lo[0],
        min_y: lo[1],
        min_z: lo[2],
        max_x: hi[0],
        max_y: hi[1],
        max_z: hi[2],
    }
}

// ---------------------------------------------------------------------
// The SOLID-PAIR door
// ---------------------------------------------------------------------

/// A pair of SOLIDS the certificate could not separate: some face of
/// one meets a face box of the other and the census cannot read the two
/// apart ([`crate::census::faces_stand_apart`]), so this body is not provably a
/// disjoint union of those two solids.
///
/// Keys are the body's own, and a producer of these orders them by the
/// body's solid-arena order (D9) so a report does not depend on
/// iteration luck.
///
/// **Not a claim that the solids overlap.** Like a pair
/// [`Separation::apart`] leaves out, this is the failure of a SUFFICIENT test: two solids that merely
/// touch, and two that interpenetrate, both land here, and so does a
/// disjoint pair no reading parts. What it denies
/// is the certificate, and denying the certificate is the honest
/// output — the module's opening contract, read at solid granularity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolidsMeet {
    /// The earlier solid in arena order.
    pub a: SolidKey,
    /// The later solid in arena order.
    pub b: SolidKey,
}

/// **What a face's box is widened by for two that miss to show their faces
/// apart**, where the error of both is derived: the face's own error, and half
/// of the width that a gap must be past. A box asks no question of the band, so
/// its pad is the one place where the band is counted: two boxes that miss stand
/// their two errors and a whole band apart. `None` where the face's error is not
/// derived: a pair with such a face is read at the sweep's pad on both.
///
/// **A rigid motion keeps that.** A box reads one coordinate at a time, so each
/// coordinate of a point of the face is within the face's own error of the box
/// before its pad ([`face_own_error`]). Past that error the pad has half the
/// band's width left, so the padded box holds the cube of that half-width about
/// every point of the face, and with it the ball. A motion takes the ball to one
/// of the same radius, and [`image`] holds the image of the whole box. So two
/// boxes that miss, each carried by any motion, show their faces a whole band
/// apart.
fn near_pad<T: geom_brep::ScalarLanes>(body: &Body<T>, face: FaceKey, band: Band) -> Option<f64> {
    let own = face_own_error(body, face, band)?;
    Some((band.escalate_width().times(geom_core::lit!(0.5)) + own).get())
}

/// The hull of a body's boxes padded by [`near_pad`]; `None` where a face has
/// none, and for no face.
fn hull_of_near(near: &[Option<Aabb>]) -> Option<Aabb> {
    let boxes = near.iter().copied();
    boxes.reduce(|a, b| Some(a?.hull(&b?))).flatten()
}

/// Whether two boxes padded by [`near_pad`] miss; `false` where either is not
/// read.
fn near_miss(a: Option<Aabb>, b: Option<Aabb>) -> bool {
    a.zip(b).is_some_and(|(a, b)| !a.overlaps(&b))
}

/// One solid's separation machinery: its padded face boxes, their hull,
/// and the tree over them.
#[derive(Debug, Clone)]
struct SolidBoxes<'b, T: geom_core::Real> {
    /// The padded per-face boxes, in this solid's own face order.
    boxes: Vec<Aabb>,
    /// Each box's face, in `boxes`' order.
    faces: Vec<FaceKey>,
    /// The hull of every box.
    hull: Aabb,
    /// Each face's own box ([`near_pad`]), in `boxes`' order: two that miss
    /// show their faces apart.
    near: Vec<Option<Aabb>>,
    /// The hull of every own box; `None` where a face has none.
    near_hull: Option<Aabb>,
    /// The tree over `boxes`.
    tree: Bvh,
    /// The solid's material, for the containment read; `None` where the
    /// selection refuses, which no pair certifies past.
    material: Option<SolidFaces<'b, T>>,
    /// One boundary point of each of the solid's shells; `None` where a
    /// shell has none.
    points: Option<Vec<Point3<T>>>,
}

/// **Certified separation of the solids of ONE body** — the
/// multi-solid sibling of [`Separation`], for a gather that has
/// already happened.
///
/// [`Separation`] answers "can these N placements of one prototype
/// touch", before a graft, in the prototype's frame. This answers "can
/// these two solids of one body touch", after it, in the body's own
/// frame — so there is no affine image step and no `Bounds` bracketing
/// to be conservative about: the boxes are compared where they were
/// built. The rest is the same door, and deliberately so — the
/// same [`crate::boxes::face_box`] rule, the same reading of a poison
/// box (overlaps everything, so it refuses rather than certifies), the
/// same sufficient-not-necessary contract.
///
/// Both take off a gap the two faces' own error and hold the rest past the
/// band (`docs/DESIGN.md` `[verdicts.apart]`; `census/face_pair.rs`,
/// `face_own_error`).
///
/// # What it inherits from [`Separation`], said rather than implied
///
/// The bound is `T: Decide + Bounds` with no
/// [`geom_core::CertifiedEnclosure`], which is the sibling door's
/// signature verbatim and carries the sibling's ratified answer with
/// it: `geom-core/src/real.rs`'s `Bounds` scope rule settled that
/// question for `separation` as **NO — the caller decides it, not the
/// door**. `editor_core::eval::wire` keeps [`Separation`]'s loose lane
/// (it is beneath `evaluate<T>`, which a tighter bound would reach by
/// propagation).
///
/// So it admits a `Dual` exactly as [`Separation`] does, and for the
/// same reason: a `SolidsMeet` is a pair of arena keys, not a value in
/// `T`, and a box's non-overlap at a dual is its value channel's,
/// which is the base scalar's (D9).
///
/// # Why this exists
///
/// [`crate::graft_disjoint_all_keyed`] asserts nothing about its
/// operands, so every caller owes an establishment of disjointness.
/// The recipe layer's group boolean discharges it with [`Separation`].
/// The document layer's product gather — which grafts one body per
/// product ROOT — had no establishment at all, so a document whose
/// roots denote overlapping solids gathered them into a product that
/// counted the same material twice and said nothing. This is that
/// layer's establishment, which no door of that layer reads yet. A cut
/// reads it of its tool's solids, to judge for an overlap only those it
/// does not certify apart (`boolean::nary`).
#[derive(Debug, Clone)]
pub struct SolidSeparation<'b, T: geom_core::Real> {
    /// The body, whose faces a pair the boxes do not part is read on.
    body: &'b Body<T>,
    /// The band the boxes and the face reads take.
    band: Band,
    /// Per-solid machinery, in the body's solid-arena order.
    solids: Vec<(SolidKey, SolidBoxes<'b, T>)>,
    /// The tolerance the containment read takes.
    tol: Tol,
    /// Position in `solids` for each key, so a pair query is a lookup
    /// rather than a scan.
    index: slotmap::SecondaryMap<SolidKey, usize>,
}

// bounds: unledgered — rests on SolidSeparation's own doc (INHERITANCE from Separation, a
// dual-admission argument, not the necessity standard) and OWES a ledger row
impl<'b, T: Decide + Bounds + AtRestPolicy> SolidSeparation<'b, T> {
    /// Builds every solid's boxes and tree, once.
    ///
    /// **PRECONDITION: `body` passes tier 3's local checks**
    /// ([`crate::validate_geometric`]; the census is no part of it), on the
    /// run's ε that `tol` names. The certificate takes off each face the error that such a body's
    /// certificates admit (`census/face_pair.rs`, `face_own_error`). This door
    /// takes a bare [`Body`] and does not check it. An edge's own certificate
    /// alone reads a circle or an ellipse that is described only as lying on two
    /// analytic surfaces at nine points of its span. Between them such a carrier
    /// can stand up to about 1.41ε off its face, not ε (computed for a plane, a
    /// cylinder and a sphere;
    /// `work/pcert/a-closed-conics-and-a-spline-nets-incidence-on-an-analytic-chart-is-sampled.md`).
    /// Two solids certified on such a body are then still more than 9ε apart.
    /// Of a body whose geometry carries no certificate this door says nothing.
    ///
    /// # Errors
    ///
    /// [`BooleanError`] — the box builder's own corruption refusals (a
    /// face whose loop is unwalkable is not a body), a shell or face
    /// the body cannot resolve, and `ClassificationInvariant` when the
    /// ambient band is unusable.
    pub fn of(body: &'b Body<T>, tol: Tol) -> Result<Self, BooleanError> {
        let band = Band::linear(tol).map_err(|_| BooleanError::ClassificationInvariant {
            what: "solid separation: the ambient tolerance band is unusable",
        })?;
        let pad = sweep_pad(band);
        let mut solids = Vec::new();
        let mut index = slotmap::SecondaryMap::new();
        for (key, solid) in body.solids() {
            let mut boxes = Vec::new();
            let mut near = Vec::new();
            let mut faces = Vec::new();
            for &shell_key in &solid.shells {
                let shell =
                    body.get_shell(shell_key)
                        .ok_or(BooleanError::ClassificationInvariant {
                            what: "solid separation: a solid names a shell the body lost",
                        })?;
                for &face in &shell.faces {
                    // cover-reader: refuses — both separation certificates grant on box non-overlap: a loose box withholds a certificate it should have given, never manufactures one
                    let cover = face_cover(body, face, band);
                    // cover-reader: refuses — the sweep's box, which the cut's own readings of a hull and the tree take: a loose box withholds a certificate, never manufactures one
                    boxes.push(cover_box(&cover, pad));
                    // cover-reader: refuses — the face's own box, which certifies where two miss: a loose box withholds a certificate, never manufactures one
                    near.push(near_pad(body, face, band).map(|pad| cover_box(&cover, pad)));
                    faces.push(face);
                }
            }
            // A face-less solid encloses nothing, and the hull of
            // nothing is poison — which overlaps everything, so such a
            // solid is never certified against anything. That is the
            // fail-loud direction: a solid the box rule cannot describe
            // must not read as separated from its neighbours.
            let hull = boxes
                .iter()
                .copied()
                .reduce(|a, b| a.hull(&b))
                .unwrap_or_else(Aabb::poison);
            let near_hull = hull_of_near(&near);
            let tree = Bvh::build(&boxes);
            index.insert(key, solids.len());
            solids.push((
                key,
                SolidBoxes {
                    boxes,
                    faces,
                    hull,
                    near,
                    near_hull,
                    tree,
                    material: SolidFaces::of(body, key).ok(),
                    points: shell_points(body, solid.shells.iter().copied()),
                },
            ));
        }
        Ok(Self {
            body,
            band,
            solids,
            tol,
            index,
        })
    }

    /// The solids this was built over, in arena order — the order a
    /// caller should enumerate pairs in to keep its report
    /// deterministic (D9).
    pub fn keys(&self) -> impl Iterator<Item = SolidKey> + '_ {
        self.solids.iter().map(|(k, _)| *k)
    }

    /// The conservative box of solid `a`, as [`Separation::hull`] is a
    /// body's; `None` for a key this was not built over.
    pub(crate) fn hull(&self, a: SolidKey) -> Option<Aabb> {
        self.index.get(a).map(|&i| self.solids[i].1.hull)
    }

    /// **Whether solids `a` and `b` share no point past the band** along some
    /// direction they could touch along ([`crate::separating::part_no_deeper`]): each
    /// planar face's normal, and for two faces whose boxes meet the
    /// directions their curved carriers touch along
    /// ([`crate::separating::touching_axes`]). `true` proves that they hold no
    /// material in common; `false` says nothing.
    pub(crate) fn part_no_deeper(&self, a: SolidKey, b: SolidKey) -> bool {
        use crate::separating::{self, Item};
        let (Some(&ia), Some(&ib)) = (self.index.get(a), self.index.get(b)) else {
            return false;
        };
        let (x, y) = (&self.solids[ia].1, &self.solids[ib].1);
        let (body, band) = (self.body, self.band);
        let items = |s: &SolidBoxes<T>| s.faces.iter().map(|&f| Item::Face(f)).collect::<Vec<_>>();
        let frame = |f| body.face(f)?.surface().ok()?.frame();
        let faces = x.faces.iter().chain(&y.faces).map(|&f| (body, f));
        let mut axes = separating::face_axes(faces, band);
        for (b, &fx) in x.boxes.iter().zip(&x.faces) {
            for k in y.tree.overlapping(TOUCHING_FACES, b) {
                if let (Some(p), Some(q)) = (frame(fx), frame(y.faces[k])) {
                    axes.extend(separating::touching_axes(p, q, band));
                }
            }
        }
        let from = x
            .points
            .as_ref()
            .and_then(|points| points.first().copied())
            .unwrap_or_else(Point3::origin);
        separating::part_no_deeper((body, &items(x)), (body, &items(y)), &axes, from, band)
    }

    /// Certifies that solids `a` and `b` cannot touch.
    ///
    /// `Ok(())` is the certificate. `Err(SolidsMeet)` is the typed
    /// denial — see [`SolidsMeet`] for what it does and does not claim.
    /// The returned pair is ordered by arena position, so it does not
    /// depend on the order the arguments were passed in.
    ///
    /// A solid compared against itself denies — a solid is not disjoint
    /// from itself, and answering `Ok` there would let a caller's
    /// self-pair silently read as a certificate.
    ///
    /// **PRECONDITION: both keys are `body`'s.** This is the caller's
    /// obligation and the type system does not carry it — the graft
    /// door's arity rule, one dimension over. A key the index cannot
    /// resolve denies, but do not read that as detection: the index is
    /// a `SecondaryMap`, which resolves any key whose slot and version
    /// are live, and a key from a DIFFERENT body of the same shape has
    /// live slots here. Such a key silently addresses whichever solid
    /// occupies that slot, and the answer is about that solid, not
    /// about the caller's. The door cannot tell the difference and
    /// does not claim to; only a key past the end of this body's arena
    /// reliably lands in the denying arm.
    ///
    /// # Errors
    ///
    /// [`SolidsMeet`] — see above.
    pub fn certify(&self, a: SolidKey, b: SolidKey) -> Result<(), SolidsMeet> {
        let (Some(&ia), Some(&ib)) = (self.index.get(a), self.index.get(b)) else {
            return Err(SolidsMeet { a, b });
        };
        let (lo, hi) = if ia <= ib { (ia, ib) } else { (ib, ia) };
        let pair = SolidsMeet {
            a: self.solids[lo].0,
            b: self.solids[hi].0,
        };
        if lo == hi {
            return Err(pair);
        }
        mark_search(SOLID_PAIR);
        screen_candidate(SOLID_PAIR, [lo, hi], || {
            let certified = self.certified(lo, hi);
            let denied = certified != Some(true);
            (certified, if denied { Err(pair) } else { Ok(()) })
        })
    }

    /// Whether the solids at `lo` and `hi`, two of them, are certified
    /// disjoint ([`Self::certify`]), `None` where a reading refused.
    fn certified(&self, lo: usize, hi: usize) -> Option<bool> {
        let (x, y) = (&self.solids[lo].1, &self.solids[hi].1);
        if !x.hull.overlaps(&y.hull) || near_miss(x.near_hull, y.near_hull) {
            return Some(true);
        }
        // The hulls meet, so descend to faces. An empty box list makes
        // the hull poison, which the prefilter above could not have
        // cleared — so reaching here with no boxes is the poison case
        // and it denies, rather than falling through the loop as a
        // vacuous certificate.
        if x.boxes.is_empty() || y.boxes.is_empty() {
            return None;
        }
        // A face pair whose boxes meet denies unless the two faces are
        // certainly apart ([`faces_stand_apart`]).
        let body = self.body;
        let boxed = x.boxes.iter().zip(&x.faces).enumerate();
        let faces_apart = every(boxed.flat_map(|(i, (b, fx))| {
            let own = x.near[i];
            let hits = y.tree.searched(SOLID_FACES, b).into_iter();
            // The tree holds the wider boxes; two faces whose own miss are
            // apart.
            let hits = hits.filter(move |&k| !near_miss(own, y.near[k]));
            hits.map(move |k| {
                screen_candidate(SOLID_FACES, [i, k], || {
                    let (x, y) = ((body, *fx), (body, y.faces[k]));
                    let apart = faces_stand_apart(x, y, &[], self.band);
                    (apart, apart)
                })
            })
        }));
        if faces_apart != Some(true) {
            return faces_apart;
        }
        // Boundaries apart, the two are disjoint unless one lies in the
        // other's material (module docs).
        let out_of = |p: &SolidBoxes<T>, m: &SolidBoxes<T>| {
            let (points, material) = (p.points.as_ref()?, m.material.as_ref()?);
            all_out(
                |p| point_in_solid_faces(material, p, self.band, self.tol),
                |p| misses(&m.hull, p),
                points.iter().copied(),
            )
        };
        every([(x, y), (y, x)].into_iter().map(|(p, m)| out_of(p, m)))
    }
}

/// Which solid each face and each vertex of a body belongs to.
///
/// The multi-solid companion to [`SolidSeparation`]: that door decides
/// whether two solids can touch, this one says which solid an entity
/// is part of, so a caller holding entity-keyed records (contact
/// records, a picked face) can ask its question at solid
/// granularity.
///
/// Built from STORED structure by one forward walk of the ownership
/// lists — [`Solid::shells`](crate::entity::Solid::shells), then
/// [`Shell::faces`](crate::entity::Shell::faces), then each face's
/// outer loop and rings — placing a loop's vertices in the solid it
/// was reached from: the start of every half-edge of a cycle, or the
/// lone vertex of an
/// [`LoopBoundary::Empty`](crate::entity::LoopBoundary::Empty) loop.
/// This is a read of structure and never a geometric decision: no
/// tolerance enters.
///
/// **A body that passes tier 1 has a total map.** Every face lies in
/// a shell some solid lists and every loop in a face's outer-or-rings
/// list, and every vertex is anchored by incident half-edges — each
/// the member of some loop's cycle — or by exactly one empty loop, so
/// the walk places every face and every vertex, the lone vertex of a
/// bare [`Body::mvfs`](crate::construction::Construct::mvfs) seed included.
#[derive(Debug, Clone, Default)]
pub struct SolidOwners {
    faces: slotmap::SecondaryMap<crate::entity::FaceKey, SolidKey>,
    vertices: slotmap::SecondaryMap<crate::entity::VertexKey, SolidKey>,
}

impl SolidOwners {
    /// Builds the map in one walk of the solids' ownership lists, the
    /// offset doors' scope walk over every solid. The map is a lookup,
    /// and a caller that gets `None` learns that this body does not
    /// place the entity, which is a fact it can act on.
    ///
    /// # Panics
    ///
    /// Where a record on the walk does not resolve or a loop's walk does
    /// not close (D2 row 4): every hop is a link of the record before it,
    /// and every public door keeps the body tier-1-valid.
    #[track_caller]
    pub fn of<T: geom_core::Real>(body: &Body<T>) -> Self {
        let (faces, vertices) = crate::offset_together::Scope::whole(body).into_owners();
        Self { faces, vertices }
    }

    /// The solid this face belongs to.
    pub fn face(&self, face: crate::entity::FaceKey) -> Option<SolidKey> {
        self.faces.get(face).copied()
    }

    /// The solid this vertex belongs to.
    pub fn vertex(&self, vertex: crate::entity::VertexKey) -> Option<SolidKey> {
        self.vertices.get(vertex).copied()
    }
}

#[cfg(test)]
mod owner_index {
    //! [`SolidOwners`], the offset scope's walk over every solid
    //! ([`crate::offset_together::Scope::whole`]), against the scope of
    //! each solid alone. The walk runs solids → shells → faces → loops;
    //! a lone vertex is the entity a walk that reached vertices through
    //! half-edges alone would miss, since it has none.

    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::SolidOwners;
    use crate::body::Body;
    use crate::entity::{LoopBoundary, SolidKey, VertexKey};
    use crate::euler::MevSite;
    use crate::offset_together::Scope;
    use crate::test_support_fixtures::UNIT_SQUARE;
    use crate::test_support_fixtures::quad_prism;
    use geom_core::{Point3, Tol};

    /// Three solids of one tier-1-valid body: a unit box; a bare `mvfs`
    /// seed, whose lone vertex sits in its face's empty OUTER loop; and
    /// a seed grown by a segment and a killed strut, whose far vertex
    /// sits in an empty RING of a face that also bounds a cycle.
    /// Returns the body, the three solids, and the two lone vertices.
    fn lone_vertices() -> (Body<f64>, [SolidKey; 3], [VertexKey; 2]) {
        let tol = Tol::witness();
        let mut body = quad_prism(&UNIT_SQUARE, 1.0, tol);
        let brick = body.solids().next().expect("the box's solid").0;

        let bare = body
            .mvfs(Point3::new(5.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();

        let grown = body
            .mvfs(Point3::new(9.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let seg = body
            .mev_line(
                MevSite::Lone {
                    r#loop: grown.r#loop,
                },
                Point3::new(10.0, 0.0, 0.0),
                tol,
            )
            .unwrap();
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: seg.he_minus,
                    he2: seg.he_minus,
                },
                Point3::new(11.0, 0.0, 0.0),
                tol,
            )
            .unwrap();
        let ring = body.kemr(strut.he_plus, strut.he_minus).unwrap().ring;
        assert_eq!(
            body.get_loop(ring).unwrap().boundary,
            LoopBoundary::Empty {
                vertex: strut.vertex
            },
            "the killed strut strands its far vertex as an empty ring"
        );
        assert_eq!(crate::validate(&body), Ok(()), "the body is tier-1 valid");
        (
            body,
            [brick, bare.solid, grown.solid],
            [bare.vertex, strut.vertex],
        )
    }

    /// **The whole body's owner index and each solid's scope agree
    /// about every face and every vertex of a tier-1-valid body, lone
    /// vertices included, and the index is total on it.** Agreement
    /// alone would pass two walks that both dropped a lone vertex, so
    /// totality is asserted separately.
    #[test]
    fn solid_owners_and_the_scope_walk_place_every_entity_alike() {
        let (body, solids, lone) = lone_vertices();
        let owners = SolidOwners::of(&body);
        let each: Vec<Scope> = solids
            .iter()
            .map(|&s| Scope::of_solids(&body, &[s]))
            .collect();

        assert_eq!(
            owners.vertex(lone[0]),
            Some(solids[1]),
            "an empty outer loop's vertex"
        );
        assert_eq!(
            owners.vertex(lone[1]),
            Some(solids[2]),
            "an empty ring's vertex"
        );

        for (face, _) in body.faces() {
            let placed = owners.face(face);
            assert!(placed.is_some(), "SolidOwners places every face: {face:?}");
            for (scope, &solid) in each.iter().zip(&solids) {
                assert_eq!(
                    placed == Some(solid),
                    scope.holds_face(face),
                    "face {face:?} against the scope of {solid:?}"
                );
            }
        }
        for (vertex, _) in body.vertices() {
            let placed = owners.vertex(vertex);
            assert!(
                placed.is_some(),
                "SolidOwners places every vertex: {vertex:?}"
            );
            for (scope, &solid) in each.iter().zip(&solids) {
                assert_eq!(
                    placed == Some(solid),
                    scope.holds_vertex(vertex),
                    "vertex {vertex:?} against the scope of {solid:?}"
                );
            }
        }
    }
}
